//! frame layout reservation — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

impl Elaborator<'_> {
    /// Mint one FuncId, filling EVERY table indexed by it.
    ///
    /// ⚠️ A FuncId is `funcs.len()`, and FOUR other `Vec`s are addressed by it:
    /// `func_metas`, `frame_func_names` (`%m`), `frame_keys` (the R2 route census)
    /// and `frame_decl_locs` (the R2 ⓒ declaration site). Alignment used to be a
    /// convention across three producers, and one of them —
    /// `reserve_class_method` — pushed three of the four then-existing. Class
    /// methods are reserved FIRST, so every module subroutine's FuncId was
    /// shifted by the class-method count and `note_frame_call` read another
    /// routine's key: measured as two `sites` counts SWAPPED (a hot routine
    /// reported `0` = "declared and never called", the dead one reported its
    /// caller's 3), and as both dropped in silence when the shifted index ran
    /// off the end into the `else { return }`. A reporting rail that lies is a
    /// silent-wrong like any other.
    ///
    /// Fixing it at the reader (a bounds tweak in `note_frame_call`) would have
    /// left a fourth producer free to desync the next table added here, so the
    /// mint is the funnel: a FuncId cannot exist without every entry. The
    /// `debug_assert`s below are the checked statement of that set — when a table
    /// is added, one more assert is added with it, so this doc cannot silently
    /// fall behind the code again.
    ///
    /// `key: None` = this FuncId owns no route-census row (class methods are
    /// deliberately uncounted — see [`tables::SubroutineRoutes`]). It still gets
    /// a slot; the slot is the alignment.
    pub(crate) fn push_func(
        &mut self,
        def: ir::FuncDef,
        meta: FuncMeta,
        m_path: Shown,
        key: Option<RtnKey>,
        decl: Option<ast::Span>,
    ) -> u32 {
        debug_assert_eq!(
            self.funcs.len(),
            self.func_metas.len(),
            "FuncId tables desynced before push (func_metas)"
        );
        debug_assert_eq!(
            self.funcs.len(),
            self.frame_func_names.len(),
            "FuncId tables desynced before push (frame_func_names)"
        );
        debug_assert_eq!(
            self.funcs.len(),
            self.frame_keys.len(),
            "FuncId tables desynced before push (frame_keys)"
        );
        debug_assert_eq!(
            self.funcs.len(),
            self.frame_decl_locs.len(),
            "FuncId tables desynced before push (frame_decl_locs)"
        );
        let loc = decl.and_then(|sp| self.decl_loc(sp));
        let fid = self.funcs.len() as u32;
        self.funcs.push(def);
        self.func_metas.push(meta);
        self.frame_func_names.push(m_path);
        self.frame_keys.push(key);
        self.frame_decl_locs.push(loc);
        fid
    }

    /// R2 ⓒ: resolve a DECLARATION span to `file:line:col`.
    ///
    /// `None` without a `SpanResolver`, which is what keeps the AST-only and
    /// unit-test paths byte-identical — the same contract `record_stmt_loc`
    /// carries for statements.
    pub(crate) fn decl_loc(&self, sp: ast::Span) -> Option<DeclLoc> {
        let loc = self.span_resolver?.resolve(sp.lo, sp.hi);
        Some(DeclLoc {
            file: loc.file,
            line: loc.line,
            col: loc.col,
        })
    }

    /// DUP (round-5): collect every `automatic` block-local declaration
    /// (name → declaring `Stmt::Block` span `(lo, hi)`) from a procedural statement
    /// tree. Only `Stmt::Block` carries a scopeable per-block namespace; `Stmt::Fork`
    /// locals keep the pre-existing flatten (concurrent — different semantics), so
    /// its `decls` are skipped (recursed into only to find nested Blocks). STATIC
    /// (non-`automatic`) block-locals are intentionally OMITTED — they safely
    /// coalesce onto one net when two sequential blocks reuse a temp name (see
    /// `hoist_block_local_nets`), so they need no separate scope — but that holds
    /// only for an INITIALIZER-FREE one. A static declarator carrying an
    /// INITIALIZER is admitted (ROADMAP §3.b `blocal-flatten`): its write happens
    /// once at t0, not on block entry, so on a shared flattened net only the LAST
    /// initializer of the name ever runs and every sharer reads that value. Each
    /// such declaration owns storage the flatten cannot share, so it earns a
    /// `$blk$` scope like the three kinds below. The candidacy filters in
    /// `compute_scoped_block_locals` take the exemption only when EVERY declaring
    /// span of the name is such a declaration, which is why adding this rule
    /// cannot SUBTRACT scoping from a name that also has an `automatic`, a
    /// dynamic-storage or a shadow span.
    /// `module_names` is [`Self::gather_local_decl_names`]'s set — the module's own
    /// ports, params and nets. A block-local of one of those names SHADOWS it, and a
    /// shadow cannot be answered by the flatten at all: the flattened net IS the
    /// shadowed one, so the local's width, signedness and lifetime are the module
    /// net's and its writes land on the module net. That was silent-wrong in 22
    /// measured shapes, so a shadow earns a `$blk$` scope for the same reason
    /// `automatic` and dynamic storage do — it owns storage the flatten cannot share.
    /// `admit_static_plain` is the OPT-IN fifth rule (§2 Scoping): a STATIC
    /// declarator carrying NO initializer. It is passed `true` ONLY by
    /// `compute_scoped_block_locals`'s `for_each_subroutine_body` feed and `false`
    /// by every module-process feed, because the module-process path answers this
    /// shape with the R18-X1 read-before-assign LOUD (`block_local/hoist.rs`
    /// `hoist_one_block_local`), and admitting it there would be an unmeasured loud → value
    /// move. See
    /// [`AdmitReason::static_plain`] for the 2-oracle measurement.
    pub(crate) fn gather_auto_block_locals(
        s: &ast::Stmt,
        module_names: &std::collections::BTreeSet<String>,
        admit_static_plain: bool,
        out: &mut BTreeMap<String, Vec<(u32, u32, AdmitReason)>>,
    ) {
        // A `fork`'s own declarations are not admitted (the Logic phase warns them
        // away, W3056); only its statements are entered, below.
        if let ast::Stmt::Block { decls, span, .. } = s {
            for d in decls {
                // §4.5.250 (review F1): the no-initializer exclusion below must be a
                // property of the whole DECLARATION, not of one name. `$blk$` scoping
                // is applied per-DECL (see `block_local_scope_seg`'s deliberate ANY
                // rule), so in `byte m[], n = g;` a qualifying `m` drags its
                // init-bearing sibling `n` onto the scoped arm — which returns before
                // the decl-init collector, and `n` comes up 0 at exit 0.
                let decl_has_init = d.names.iter().any(|n| n.init.is_some());
                for n in &d.names {
                    // `automatic` earns a `$blk$` scope because the per-entry
                    // storage demands it. §4.5.249 adds one more kind: a
                    // DYNAMIC-STORAGE local (a `Dim::Dyn`/`Dim::Queue`/`Dim::Assoc`
                    // unpacked dim). Two same-named dynamic locals in disjoint
                    // blocks are two distinct variables in IEEE and CANNOT share a
                    // flattened handle — the first block's elements leak into the
                    // second — which is why the pair is loud today whenever either
                    // side is static. Scoping them is therefore a pure loud → support
                    // move: every shape it newly reaches was rejected before.
                    //
                    // §4.5.251: a scalar `string` joins them, and an INITIALIZER no
                    // longer disqualifies either. Both exclusions existed for ONE
                    // reason — the scoped path returned before the decl-init collector,
                    // so a scoped `byte m[] = '{…}` / `string s = "a"` came up EMPTY,
                    // trading the loud for a silent zero. The scoped path now records
                    // its initializers under its own prefix and replays them there
                    // (`collect_block_local_decl_inits` + `flush_pending_blk_inits`),
                    // so the reason is gone and with it both exclusions.
                    // §4.5.255: a `string` local of ANY unpacked shape. Review S1 had cut
                    // this back to SCALAR because a scoped `string s[2]` came up length 0
                    // — its element storage is registered under the DECLARING prefix while
                    // the pre-size and the element writes were resolved in the module one.
                    // That asymmetry is gone (the collector runs inside the scope and the
                    // pre-size is recorded there), so the whole kind qualifies: every
                    // string local owns per-name storage that cannot be shared by a
                    // flatten.
                    let string_local = matches!(d.dtype.net(), ast::NetVarKind::String)
                        && d.dtype.range.is_none()
                        && d.dtype.packed_dims().is_empty();
                    let dyn_storage = string_local
                        || n.unpacked.iter().any(|dim| {
                            matches!(dim, ast::Dim::Dyn | ast::Dim::Queue(_) | ast::Dim::Assoc(_))
                        });
                    // The third field records WHY the span was admitted.
                    // `compute_scoped_block_locals` needs the distinction twice over:
                    // a WIDENED span (§4.5.249, i.e. not `automatic`) that ENCLOSES
                    // another declaring span of the same name must not withdraw the
                    // scoping the automatic-only set already granted (review S3 — it
                    // turned a working inner/sibling pair loud); but a SHADOW span
                    // must not be dropped for enclosing one either, because its
                    // flatten target is the shadowed module net, not a fresh one.
                    // It used to be a single bool carrying only the first of those,
                    // which is why a static shadow was dropped like a widening.
                    let shadows_module = module_names.contains(respell::source_name(&n.name.name));
                    // The fourth rule (ROADMAP §3.b `blocal-flatten`): a STATIC
                    // declarator carrying an initializer. Decl-ANY, not per-name,
                    // because `block_local_scope_seg` applies scoping per-DECL with a
                    // deliberate ANY rule — a per-NAME term would put `byte m, n = g;`'s
                    // two names on different arms (the §4.5.250 F1 trap above).
                    let static_init = d.lifetime != Some(true) && decl_has_init;
                    // The fifth rule (§2 Scoping), OPT-IN via `admit_static_plain`
                    // and therefore SUBROUTINE-BODY ONLY: a STATIC declarator with
                    // NO initializer. Decl-ANY for the same §4.5.250 F1 reason as
                    // `static_init` — it is the exact complement of it under the
                    // same `d.lifetime != Some(true)` guard, so `int m, n = g;` puts
                    // both names on the `static_init` arm and never splits.
                    let static_plain =
                        admit_static_plain && d.lifetime != Some(true) && !decl_has_init;
                    if d.lifetime == Some(true)
                        || dyn_storage
                        || shadows_module
                        || static_init
                        || static_plain
                    {
                        out.entry(n.name.name.clone()).or_default().push((
                            span.lo,
                            span.hi,
                            AdmitReason {
                                widened: d.lifetime != Some(true),
                                shadows_module,
                                static_init,
                                static_plain,
                            },
                        ));
                    }
                }
            }
        }
        // §5.2 row 72: the descent the hoist and the census take — a timing control's
        // body included, which this walk used to skip, so a shadowing block-local under
        // `#d` / `@(e)` / `wait (c)` was never given its `$blk$` scope.
        crate::block_local::for_each_nested_stmt(s, |st, _| {
            Self::gather_auto_block_locals(st, module_names, admit_static_plain, out)
        });
    }

    /// `int tmp;`. Returns the `automatic`-override bits for the freshly reserved
    /// slots. The slot index is read from the live net count so it stays aligned
    /// with the frame's flat slot order even when some decls coalesce.
    /// A multi-dim PACKED frame-local decl (`logic [1:0][7:0] p`) is a flat
    /// `product(packed widths)`-bit vector — return its full `(width, msb, packed
    /// extents)` (else `None` ⇒ use the outer-dim-only `range_to_dims`). The extents are
    /// computed ONCE here (`packed_extents` emits an error for a non-const bound, so it
    /// must not run twice) and handed to [`Self::register_frame_packed`]. Together these
    /// mirror the module-scope decl so an element read `p[i]` is an element-width
    /// part-select, not a 1-bit bit-select on a truncated net.
    #[allow(clippy::type_complexity)]
    pub(crate) fn frame_packed_width(
        &mut self,
        d: &ast::NetVarDecl,
    ) -> Option<(u32, u32, Vec<(i64, u32, bool)>)> {
        if d.dtype.packed_dims().is_empty() {
            return None;
        }
        let ext = self.packed_extents(d.dtype.range.as_ref(), d.dtype.packed_dims());
        let w = hdl_ast::range_rules::dims_width_sat(ext.iter().map(|&(_, pw, _)| pw));
        Some((w, w.saturating_sub(1), ext))
    }

    /// After reserving a frame-local `net`, register a multi-dim PACKED array's
    /// `packed_dims` (element-select, from the precomputed `ext`) + `dim_desc`
    /// (`$bits`/`$size`/`$dimensions`/`$left`/`$right`) — mirroring the module-scope
    /// decl. Uses `compute_dim_desc` (NOT `record_dim_desc`) to avoid the unconditional
    /// `intro_kind` side effect; the caller keeps its own 2-state `intro_kind` gate.
    pub(crate) fn register_frame_packed(
        &mut self,
        net: u32,
        d: &ast::NetVarDecl,
        unpacked: &[ast::Dim],
        ext: Vec<(i64, u32, bool)>,
    ) {
        self.packed_dims.insert(net, ext);
        let dd = self.compute_dim_desc(
            self.shape_kind(d.dtype.net(), &d.shape_param),
            d.dtype.range.as_ref(),
            d.dtype.packed_dims(),
            unpacked,
        );
        self.dim_desc.insert(net, dd);
    }

    /// Reserve ONE frame-local variable `name` (declared by `d`, with the per-name
    /// unpacked dims `unpacked`) and return its net id. Three cases:
    /// - a SUPPORTED single-dim unpacked array (§13.3 slice, `classify_unpacked_array`
    ///   ⇒ `Ok`): an md-packed `[count][elem_w]` frame slot — the SAME representation
    ///   as an array FORMAL, so `arr[k]` read/write reuses the packed part-select
    ///   machinery (`lower_packed_read` / `frame_write_lvalue`) and per-activity window
    ///   isolation. Registered in `frame_arr_formal_meta` (signed-element `$signed`
    ///   re-stamp + whole-array-slice reject) — NOT in `frame_array_local`, so a
    ///   suspendable-task guard (`frame_task_has_unsafe_construct`) lets it lift.
    /// - an UNSUPPORTED unpacked array (`Err`, e.g. multi-dim / non-zero-based /
    ///   dynamic / non-simple element): a 1-elem net marked `frame_array_local` so
    ///   `mem[k]` element access stays loud (correct-or-loud), as before.
    /// - a scalar / multi-dim PACKED local: the widen + `register_frame_packed` path.
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn reserve_frame_local_decl(
        &mut self,
        name: &str,
        decl: &Decl<'_>,
        d: &ast::NetVarDecl,
        unpacked: &[ast::Dim],
    ) -> u32 {
        if !unpacked.is_empty() {
            // V5: a frame-local single-dim DYNAMIC array (`int loc[]`) of a simple
            // bit-vector element gets a real `DynArray` heap handle (like a module
            // dyn-array), so `loc = new[n]` / `loc[i]` / `loc.size()` route to the heap.
            // The per-net heap slot (`dyn_heap[net]`) holds the CURRENT activation's
            // array; the engine frees it at frame exit and fatal-louds on recursive /
            // concurrent reentry (correct-or-loud; a full per-activation stash is a
            // follow-on). Multi-dim / packed / non-bit-vector-element dynamic arrays
            // stay loud (`frame_array_local`).
            // T1-7: a `string` ELEMENT joins the bit-vector ones. The container is the
            // same `DynArray` heap handle; only the element storage differs, and
            // `string_elem_dyn_nets` is what tells the engine to hold these elements as
            // byte strings (and fill `new[]` with ""). Note this is the element type —
            // a frame-local SCALAR `string` is a different thing entirely (a slab-stored
            // `NetKind::String`, §4.5.167) and never reaches here, because it has no
            // unpacked dimension.
            let str_elem = matches!(d.dtype.net(), ast::NetVarKind::String);
            if unpacked.len() == 1
                && matches!(unpacked[0], ast::Dim::Dyn)
                && d.dtype.packed_dims().is_empty()
                && (ast_kind_is_bit_vector(d.dtype.net()) || str_elem)
            {
                let (w, msb, lsb, signed) = self.range_to_dims(
                    self.shape_kind(d.dtype.net(), &d.shape_param),
                    d.dtype.range.as_ref(),
                    self.shape_signed(d.dtype.signed, &d.shape_param),
                );
                let net = self.nets.len() as u32;
                self.add_net_decl(
                    name,
                    decl,
                    ir::NetVar {
                        kind: ir::NetKind::DynArray,
                        // A string element has no packed width; the handle carries 0 so
                        // `coerce_dyn_elem` / `resize_keep_sign` take their `is_str`
                        // paths instead of truncating the byte string.
                        width: if str_elem { 0 } else { w.max(1) },
                        msb: if str_elem { 0 } else { msb },
                        lsb: if str_elem { 0 } else { lsb },
                        signed: signed && !str_elem,
                        array_len: 0, // heap handle — elements live in the engine heap
                        dir: ir::PortDir::Internal,
                        init: default_init(
                            self.shape_kind(d.dtype.net(), &d.shape_param),
                            w.max(1),
                        ),
                    },
                );
                if str_elem {
                    self.string_elem_dyn_nets.insert(net);
                }
                // IEEE §7.5.2: a 2-state element defaults to 0 (not X) on `new[]` fill.
                if net_kind_is_two_state(self.shape_kind(d.dtype.net(), &d.shape_param)) {
                    self.two_state_heap_handles.insert(net);
                }
                return net;
            }
            // T1-7: a FIXED frame-local string array (`string s[2]` in a task body) takes
            // the same heap handle, pre-sized at frame ENTRY by `emit_frame_local_inits`
            // (the module-scope twin rides the t0 var-init flush, which a frame local
            // never reaches). Registering it in `fixed_string_dyn` is what makes it
            // behave as FIXED storage: `new[]` on it stays loud, a multi-dim declaration
            // flattens row-major through the same chain walk, and a partial index is
            // rejected — one shared set, so the frame-local and module-scope forms cannot
            // drift apart.
            if str_elem && d.dtype.packed_dims().is_empty() {
                if let Some(geom) = self.fixed_string_geom(unpacked) {
                    let net = self.nets.len() as u32;
                    self.add_net_decl(
                        name,
                        decl,
                        ir::NetVar {
                            kind: ir::NetKind::DynArray,
                            width: 0,
                            msb: 0,
                            lsb: 0,
                            signed: false,
                            array_len: 0,
                            dir: ir::PortDir::Internal,
                            init: default_init(ast::NetVarKind::Reg, 1),
                        },
                    );
                    self.string_elem_dyn_nets.insert(net);
                    self.fixed_string_dyn.insert(net, geom);
                    return net;
                }
            }
            if let Some(Ok(af)) = self.classify_unpacked_array(
                unpacked,
                d.dtype.range.as_ref(),
                d.dtype.packed_dims(),
                self.shape_signed(d.dtype.signed, &d.shape_param),
                self.shape_kind(d.dtype.net(), &d.shape_param),
            ) {
                let (count, elem_w) = (af.count, af.elem_w);
                // §4.5.199: `count` = product of every unpacked dim, and `ext` gets one
                // packed entry per dim (via `af.dims`) so a multi-dim frame-LOCAL array
                // `int m[2][2]` reads/writes `m[i][j]` through the existing N-D packed
                // chain. A single-dim array is byte-identical to `array_formal_ext`.
                let ext = Self::array_formal_ext_dims(&af.dims, elem_w);
                let w = count.saturating_mul(elem_w).max(1);
                let net = self.nets.len() as u32;
                self.add_net_decl(
                    name,
                    decl,
                    ir::NetVar {
                        // Whole md-packed slot is unsigned (`signed:false`); the element's
                        // signedness lives in `frame_arr_formal_meta` (`$signed` re-stamp).
                        // A 2-state element defaults to 0 via `default_init(self.shape_kind(d.dtype.net(), &d.shape_param), w)`
                        // (an unpacked array of `int` inits to 0, of `logic` to X).
                        kind: frame_local_net_kind(self.shape_kind(d.dtype.net(), &d.shape_param)),
                        width: w,
                        msb: w.saturating_sub(1),
                        lsb: 0,
                        signed: false,
                        array_len: 1,
                        dir: ir::PortDir::Internal,
                        init: default_init(self.shape_kind(d.dtype.net(), &d.shape_param), w),
                    },
                );
                self.packed_dims.insert(net, ext);
                let dd = self.compute_dim_desc(
                    self.shape_kind(d.dtype.net(), &d.shape_param),
                    d.dtype.range.as_ref(),
                    &[],
                    unpacked,
                );
                self.dim_desc.insert(net, dd);
                self.frame_arr_formal_meta.insert(net, af);
                if net_kind_is_two_state(self.shape_kind(d.dtype.net(), &d.shape_param)) {
                    self.intro_kind
                        .insert(net, self.shape_kind(d.dtype.net(), &d.shape_param));
                }
                return net;
            }
            // `classify_unpacked_array` returned `Some(Err(..))` — fall through to the
            // loud 1-elem + `frame_array_local` path below.
        }
        let pinfo = self.frame_packed_width(d);
        // §7.4.2 / §4.5.359: a subprogram LOCAL with a negative bound is sized like any
        // other net. Opt-in and record are one unit (see `record_declared_bounds_for`).
        let odd_bound = self.declared_odd_bound(d.dtype.range.as_ref()).is_some();
        let (mut w, mut msb, lsb, signed) = self.range_to_dims_opt(
            self.shape_kind(d.dtype.net(), &d.shape_param),
            d.dtype.range.as_ref(),
            self.shape_signed(d.dtype.signed, &d.shape_param),
            odd_bound,
        );
        if let Some((pw, pmsb, _)) = &pinfo {
            w = *pw;
            msb = *pmsb;
        }
        let net = self.nets.len() as u32;
        self.record_declared_bounds_for(net, d.dtype.range.as_ref());
        self.add_net_decl(
            name,
            decl,
            ir::NetVar {
                kind: frame_local_net_kind(self.shape_kind(d.dtype.net(), &d.shape_param)),
                width: w,
                msb,
                lsb,
                signed,
                array_len: 1,
                dir: ir::PortDir::Internal,
                init: default_init(self.shape_kind(d.dtype.net(), &d.shape_param), w),
            },
        );
        if let Some((_, _, ext)) = pinfo {
            self.register_frame_packed(net, d, unpacked, ext);
        }
        // EXT2-H guard: an UNSUPPORTED unpacked-array local (1-elem net) — mark it so
        // its `mem[k]` select write stays loud, not mis-lowered as a bit-select.
        if !unpacked.is_empty() {
            self.frame_array_local.insert(net, name.to_string());
        }
        if net_kind_is_two_state(self.shape_kind(d.dtype.net(), &d.shape_param)) {
            self.intro_kind
                .insert(net, self.shape_kind(d.dtype.net(), &d.shape_param));
        }
        net
    }

    /// Reserve one FRAME-LOCAL counter per `repeat` in this body whose count the
    /// unroller will not consume.
    ///
    /// `lower_repeat` desugars such a count to `cnt = <count>; while (cnt > 0) { … }`,
    /// and its counter was a MODULE net — which concurrent activations of a suspendable
    /// task would share, so `ast_has_repeat_with_timing` had to refuse the whole task.
    /// A frame-local counter is per-activation, which removes the hazard rather than
    /// diagnosing it.
    ///
    /// ⚠️ It has to be reserved HERE, not where the desugar runs: a frame's locals are
    /// the contiguous net-id range `[base_net, base_net + locals_len)`, closed at the
    /// end of this pass, so a net added later would land outside the window and the
    /// engine would read a module slot.
    ///
    /// ⚠️ The handoff is keyed by the `repeat`'s SOURCE SPAN, not by visitation order.
    /// This walk and `lower_repeat` are two walks of the same tree, and "the Nth repeat
    /// in each" is precisely the kind of agreement that drifts silently — the defect
    /// slice 1 of this round fixed between the unroll classifier and the lowering. The
    /// unroll question itself is asked with that same single spelling.
    /// Reserve ONE frame-local flag net per frame that owns at least one STATIC
    /// declarator with an initializer, top-level or inside a nested block.
    ///
    /// §6.21/§13.4.1: a static declarator's initializer runs once. The frame's static
    /// slab already retains across calls (`frame_slot_auto`), so the once-ness is a
    /// guard the body tests on entry (an inlined task's run before any process starts,
    /// `rtn_store.rs`). The flag is a STATIC slot itself (no `automatic` override bit), so
    /// it survives between calls, and it starts at the 4-state default X, which the
    /// prologue's `=== 1` test reads as "not yet run".
    ///
    /// ⚠️ Reserved HERE, for the same reason as the repeat counters and case temps: a
    /// frame's locals are the contiguous range `[base_net, base_net + locals_len)`,
    /// closed at the end of this pass. Appended LAST so no existing slot index — and so
    /// no `auto_override` bit — moves.
    ///
    /// The admission here is deliberately WIDER than the lowering's: it asks only
    /// "static declarator with an initializer", while `emit_frame_static_prologue`
    /// additionally requires the initializer to be t0-safe. An unused reserved flag
    /// costs one slot; a missing one would have no place to record once-ness.
    pub(crate) fn reserve_frame_static_guard(
        &mut self,
        body_decls: &[ast::NetVarDecl],
        body: &ast::Stmt,
        owner: u32,
        default_auto: bool,
    ) {
        let has_static_init = |d: &ast::NetVarDecl| {
            !d.lifetime.unwrap_or(default_auto) && d.names.iter().any(|n| n.init.is_some())
        };
        let mut nested = Vec::new();
        crate::block_local::collect_block_local_decls_spanned(body, &mut Vec::new(), &mut nested);
        if !body_decls.iter().any(&has_static_init)
            && !nested.iter().any(|(_, d)| has_static_init(d))
        {
            return;
        }
        let name = format!("$sinit${}", self.nets.len());
        let nv = ir::NetVar {
            kind: ir::NetKind::Reg,
            width: 1,
            msb: 0,
            lsb: 0,
            signed: false,
            array_len: 1,
            dir: ir::PortDir::Internal,
            init: default_init(ast::NetVarKind::Reg, 1),
        };
        self.add_net(&name, nv);
        let net = (self.nets.len() - 1) as u32;
        self.frame_static_guard.insert(owner, net);
    }

    pub(crate) fn reserve_frame_repeat_counters(&mut self, body: &ast::Stmt, owner: u32) {
        let mut spans = Vec::new();
        Self::collect_runtime_repeat_spans(self, body, &mut spans);
        for sp in spans {
            let name = format!("$repeat_cnt${}", self.nets.len());
            let nv = ir::NetVar {
                kind: ir::NetKind::Integer,
                width: 32,
                msb: 31,
                lsb: 0,
                signed: true,
                array_len: 1,
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Integer, 32),
            };
            self.add_net(&name, nv);
            let net = (self.nets.len() - 1) as u32;
            self.frame_repeat_cnt
                .entry(sp)
                .or_default()
                .insert(owner, net);
        }
    }

    /// Reserve one FRAME-LOCAL capture net per `case` in this body, for the §12.5
    /// scrutinee hoist.
    ///
    /// The module-scope hoist writes a `$ia_tmp$` MODULE net; a frame body cannot
    /// — `frame_write_lvalue` is `&self` and reaches only the activation window —
    /// so the capture must be one of the frame's own slots. Same handoff shape as
    /// `reserve_frame_repeat_counters` above, and the same two reasons for it:
    ///
    /// ⚠️ It has to be reserved HERE. A frame's locals are the contiguous net-id
    /// range `[base_net, base_net + locals_len)`, closed at the end of this pass,
    /// so a net minted during lowering would land outside the window and the
    /// engine would read a module slot instead.
    ///
    /// ⚠️ Keyed by SOURCE SPAN, not visitation order — this walk and `lower_case`
    /// are two walks of the same tree.
    ///
    /// ⚠️⚠️ The net is reserved at a PLACEHOLDER width and the lowering patches it.
    /// This pass runs over the AST, before any expression has an IR width or a
    /// signedness, and both matter to the capture: the cascade sizes every
    /// `CaseEq(scrutinee, label)` pair from it. Computing the width here would be
    /// a second spelling of the width rules; patching keeps one. Only the SLOT
    /// COUNT is fixed by this pass — widening a reserved net later cannot move the
    /// window, because the window is a range of net IDs.
    ///
    /// ⚠️ Every `case` gets a slot, including the ones the lowering then declines
    /// (a real or string scrutinee, a bare constant). The alternative is asking
    /// IR-level questions from an AST walk, which is exactly the drift this
    /// span-keyed handoff exists to avoid; the cost is one unused slot per
    /// declined case.
    pub(crate) fn reserve_frame_case_tmps(&mut self, body: &ast::Stmt, owner: u32) {
        let mut spans = Vec::new();
        Self::collect_case_spans(body, &mut spans);
        for sp in spans {
            let name = format!("$ia_tmp${}", self.nets.len());
            let nv = ir::NetVar {
                kind: ir::NetKind::Reg,
                width: 1,
                msb: 0,
                lsb: 0,
                signed: false,
                array_len: 1,
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Reg, 1),
            };
            self.add_net(&name, nv);
            let net = (self.nets.len() - 1) as u32;
            self.frame_case_tmp
                .entry(sp)
                .or_default()
                .insert(owner, net);
        }
    }

    /// Spans of every `case` in `s`, at any depth.
    ///
    /// `_`-free over the statement variants that can CONTAIN one: a variant added
    /// later must be classified here rather than defaulting to "holds no case",
    /// which would silently leave its scrutinee re-evaluated per arm inside a
    /// frame while the module-scope twin was fixed.
    fn collect_case_spans(s: &ast::Stmt, out: &mut Vec<(u32, u32)>) {
        use ast::Stmt as S;
        match s {
            S::Case { items, span, .. } => {
                out.push((span.lo, span.hi));
                for it in items {
                    let (ast::CaseItem::Match { body, .. } | ast::CaseItem::Default { body, .. }) =
                        it;
                    Self::collect_case_spans(body, out);
                }
            }
            S::Block { stmts, .. } | S::Fork { stmts, .. } => {
                for st in stmts {
                    Self::collect_case_spans(st, out);
                }
            }
            S::If { then_s, else_s, .. } => {
                Self::collect_case_spans(then_s, out);
                if let Some(e) = else_s {
                    Self::collect_case_spans(e, out);
                }
            }
            S::For { body, .. }
            | S::While { body, .. }
            | S::Repeat { body, .. }
            | S::Forever { body, .. } => Self::collect_case_spans(body, out),
            S::DelayCtrl { body, .. } | S::EventCtrl { body, .. } | S::Wait { body, .. } => {
                if let Some(b) = body {
                    Self::collect_case_spans(b, out);
                }
            }
            _ => {}
        }
    }

    /// Spans of every `repeat` in `s` that will need a runtime counter, innermost-first
    /// order irrelevant (the map is span-keyed).
    fn collect_runtime_repeat_spans(&self, s: &ast::Stmt, out: &mut Vec<(u32, u32)>) {
        use ast::Stmt as S;
        match s {
            S::Repeat { count, body, span } => {
                if self.repeat_unroll_count(count).is_none() {
                    out.push((span.lo, span.hi));
                }
                self.collect_runtime_repeat_spans(body, out);
            }
            S::Block { stmts, .. } | S::Fork { stmts, .. } => {
                for st in stmts {
                    self.collect_runtime_repeat_spans(st, out);
                }
            }
            S::If { then_s, else_s, .. } => {
                self.collect_runtime_repeat_spans(then_s, out);
                if let Some(e) = else_s.as_deref() {
                    self.collect_runtime_repeat_spans(e, out);
                }
            }
            S::For { body, .. } | S::While { body, .. } | S::Forever { body, .. } => {
                self.collect_runtime_repeat_spans(body, out)
            }
            S::DelayCtrl { body, .. } | S::EventCtrl { body, .. } | S::Wait { body, .. } => {
                if let Some(b) = body.as_deref() {
                    self.collect_runtime_repeat_spans(b, out);
                }
            }
            S::Case { items, .. } => {
                for it in items {
                    self.collect_runtime_repeat_spans(case_item_body(it), out);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn reserve_frame_func(&mut self, name: &RtnKey, func: &ast::FunctionDef) {
        let fid = self.funcs.len() as u32;
        let base_net = self.nets.len() as u32;
        let n_params = func.ports.len() as u32;
        // ENG-2 B2: the `ref` / `const ref` formals (`read_set.rs`).
        self.note_ref_formals(fid, &func.ports);
        self.note_hier_func(name, func, fid);
        // v7: per-formal `string` bitmask — a `string` formal lowers to a 1-bit
        // Wire slot, so the engine needs this to bind a string LITERAL actual as a
        // heap string rather than truncating it (see `FuncMeta.str_params`).
        let mut str_params: u64 = 0;
        for (i, p) in func.ports.iter().enumerate() {
            if matches!(
                self.shape_kind(
                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                    &p.shape_param
                ),
                ast::NetVarKind::String
            ) {
                if i < 64 {
                    str_params |= 1u64 << i;
                } else {
                    // The `string`-formal mask is 64-wide; a `string` formal beyond
                    // index 63 could not be marked → its literal actual would
                    // silently truncate to the 1-bit slot. Loud-reject instead
                    // (correct-or-loud); a 65+-param frame function is pathological.
                    self.error_unsupported(
                        p.span,
                        "a `string` formal beyond parameter index 63 is unsupported \
                         (the frame-call string-argument mask is 64 wide)",
                    );
                }
            }
        }
        // §7.4.2 / §4.5.359: the function's RETURN net, same unit as the formals below.
        // §4.5.589: the return range, the formals' and the locals' ranges are the
        // routine's own text; the package that declares it binds them (`decl_scope.rs`).
        let hdr_win = self.decl_win(
            self.rtn_key_pkg(name).as_deref(),
            &func.name.name,
            decl_scope::RtnKind::Func,
        );
        let armed = self.decl_enter(&hdr_win, true);
        let ret_odd_bound = self.declared_odd_bound(func.dtype.range.as_ref()).is_some();
        let (ret_width, ret_signed) = self.func_return_dims_opt(func, ret_odd_bound);
        self.decl_exit(armed);
        let ret_is_real = matches!(
            func.ret_type,
            ast::ParamType::Real | ast::ParamType::Realtime
        );

        // The return var is named by the FUNCTION's own name, not the frame-table key
        // — the body assigns / reads it by that name (`f = E;` / `return f`). These are
        // equal for every module frame func (the table key IS the function name), so this
        // is byte-identical there; they DIFFER only for a package-scoped call, whose key
        // is `pkg::name` (distinct scope, to avoid colliding with a same-named module
        // function) while the body still says `name` (round-7).
        let ret_name = func.name.name.clone();
        let auto_override = self.with_func_scope(name, |s| {
            // §4.5.589: armed through the block-locals; the repeat counters, case
            // temporaries and static guard below are vita's own slots, not its text.
            let armed = s.decl_enter(&hdr_win, true);
            // [0..n_params): input formals, port order.
            for p in &func.ports {
                // §4.5.177: an `input` DYNAMIC-array formal (`int c[]`) in a FRAMED
                // (automatic/recursive, control-flow-body) function is a per-activation
                // `DynArray` heap net — the caller's array is snapshotted into it at the
                // call site (`emit_frame_call` + a `handle_copy` marker). A framed
                // function's `&self` executor can never mutate a dyn-array (`new[]` /
                // element write both need `&mut` heap), so the snapshot is a safe
                // pass-by-value/alias. Reads route to the heap (`read_net` dyn branch) and
                // §4.5.176 makes `foreach(c[i])` / `c.first(k)` work inside the body. A
                // STRAIGHT-LINE dyn-formal function still takes the R2 inline alias path.
                if s.is_input_dyn_array_formal(p) {
                    let kind = s.shape_kind(
                        p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                        &p.shape_param,
                    );
                    let (w, msb, lsb, signed) = s.range_to_dims(
                        s.shape_kind(kind, &p.shape_param),
                        p.dtype.range.as_ref(),
                        s.shape_signed(p.dtype.signed, &p.shape_param),
                    );
                    let net = s.nets.len() as u32;
                    s.add_net_decl(
                        &p.name.name,
                        &Decl::of(&p.name),
                        ir::NetVar {
                            kind: ir::NetKind::DynArray,
                            width: w.max(1),
                            msb,
                            lsb,
                            signed,
                            array_len: 0, // heap handle — elements live in the engine heap
                            dir: ir::PortDir::Internal,
                            init: default_init(kind, w.max(1)),
                        },
                    );
                    if net_kind_is_two_state(kind) {
                        s.two_state_heap_handles.insert(net);
                    }
                    continue;
                }
                // §13.3 UARR: an unpacked-array formal lowers to an md-packed
                // `[count][elem_w]` frame slot so `arr[i]` reuses the md-packed
                // element read/write machinery; the call site packs the actual
                // whole-array into a `count*elem_w` concat. Outside the slice, the
                // call site loud-rejects — reserve a sane scalar so the (then
                // unreachable) body lowering does not panic, keeping 1 slot / formal.
                if let Some(cls) = s.classify_array_formal(p) {
                    match cls {
                        Ok(af) => {
                            let (count, elem_w) = (af.count, af.elem_w);
                            // §4.5.202: N-D packed_dims (one position-indexed entry per
                            // unpacked dim + the elem_w entry). Byte-identical to
                            // `array_formal_ext(count, elem_w)` for a 1-D formal.
                            let ext = Self::array_formal_ext_dims(&af.dims, elem_w);
                            let w = count.saturating_mul(elem_w).max(1);
                            let net = s.nets.len() as u32;
                            s.add_net_decl(
                                &p.name.name,
                                &Decl::of(&p.name),
                                ir::NetVar {
                                    kind: ir::NetKind::Reg,
                                    width: w,
                                    msb: w.saturating_sub(1),
                                    lsb: 0,
                                    signed: false,
                                    array_len: 1,
                                    dir: ir::PortDir::Internal,
                                    init: default_init(ast::NetVarKind::Reg, w),
                                },
                            );
                            s.packed_dims.insert(net, ext);
                            let dd = s.compute_dim_desc(
                                s.shape_kind(
                                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                                    &p.shape_param,
                                ),
                                p.dtype.range.as_ref(),
                                &[],
                                &p.unpacked,
                            );
                            s.dim_desc.insert(net, dd);
                            s.frame_arr_formal_meta.insert(net, af);
                            // A 2-state ELEMENT (`int unsigned`/`byte unsigned`/`bit`/…)
                            // can never hold X/Z (§6.11.3): register the whole md-packed
                            // slot as 2-state so the frame arg-binding coerces X/Z→0. The
                            // coercion is whole-value, which is correct for a uniform
                            // 2-state element array; a 4-state `logic`/`reg` element keeps
                            // X/Z (not registered).
                            let ekind = s.shape_kind(
                                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                                &p.shape_param,
                            );
                            if net_kind_is_two_state(ekind) {
                                s.intro_kind.insert(net, ekind);
                            }
                        }
                        Err(_) => {
                            let (w, msb, lsb, signed) = s.range_to_dims(
                                s.shape_kind(ast::NetVarKind::Reg, &p.shape_param),
                                p.dtype.range.as_ref(),
                                s.shape_signed(p.dtype.signed, &p.shape_param),
                            );
                            s.add_net_decl(
                                &p.name.name,
                                &Decl::of(&p.name),
                                ir::NetVar {
                                    kind: ir::NetKind::Reg,
                                    width: w,
                                    msb,
                                    lsb,
                                    signed,
                                    array_len: 1,
                                    dir: ir::PortDir::Internal,
                                    init: default_init(ast::NetVarKind::Reg, w),
                                },
                            );
                        }
                    }
                    continue;
                }
                let kind = s.shape_kind(
                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                    &p.shape_param,
                );
                // §7.4.2 / §4.5.359, same unit as the local above.
                let odd_bound = s.declared_odd_bound(p.dtype.range.as_ref()).is_some();
                let (w, msb, lsb, signed) = s.range_to_dims_opt(
                    s.shape_kind(kind, &p.shape_param),
                    p.dtype.range.as_ref(),
                    s.shape_signed(p.dtype.signed, &p.shape_param),
                    odd_bound,
                );
                let net = s.nets.len() as u32;
                s.record_declared_bounds_for(net, p.dtype.range.as_ref());
                s.add_net_decl(
                    &p.name.name,
                    &Decl::of(&p.name),
                    ir::NetVar {
                        // R5-B: an output/inout `string` formal needs a real assignable
                        // `NetKind::String` slot (mirrors reserve_frame_task). For an
                        // INPUT formal `formal_net_kind` delegates to
                        // `map_net_kind_or_wire`, so an input-only function is
                        // byte-identical.
                        kind: formal_net_kind(kind, p.dir),
                        width: w,
                        msb,
                        lsb,
                        signed,
                        array_len: 1,
                        dir: ir::PortDir::Internal,
                        init: default_init(kind, w),
                    },
                );
                // A 2-state formal (byte/int/shortint/longint/bit) can never hold
                // X/Z — register it so the engine coerces frame slot writes (§6.11.3).
                if net_kind_is_two_state(kind) {
                    s.intro_kind.insert(net, kind);
                }
            }
            // [n_params]: the function-named RETURN var (declared range/sign).
            let ret_net = s.nets.len() as u32;
            s.record_declared_bounds_for(ret_net, func.dtype.range.as_ref());
            s.add_net_decl(
                &ret_name,
                &Decl::implicit(func.name.id, &ret_name),
                ir::NetVar {
                    // R4: a `string` return uses a heap-backed `NetKind::String` slot
                    // (procedurally assignable, the frame body writes it and the copy-out
                    // reads the string Value); `ret_width` stays the Implicit-Reg width 1
                    // (a string bypasses width via `resize_keep_sign`, which keeps is_str).
                    kind: if func.ret_string {
                        ir::NetKind::String
                    } else if ret_is_real {
                        // A `real` / `realtime` return is a REAL net, like a `real`
                        // body local or formal already is (`frame_local_net_kind` /
                        // `formal_net_kind`). As a `Reg` it lent its 64-bit STORAGE
                        // width to every `fname = e` / `return e` in the body — the
                        // engine's real-target guard (`width::lvalue_targets_real`)
                        // keys on the kind and never saw it — so `function automatic
                        // real f; f = a8 * b8;` with `a8 = b8 = 8'hFF` printed
                        // `65025.000000` where both oracles print `1.000000`; and the
                        // realness table (`func_ret_is_real` reads THIS kind) called
                        // every such call integral, so `f() / 2` divided as integers.
                        ir::NetKind::Real
                    } else if ret_width == 32 && ret_signed {
                        ir::NetKind::Integer
                    } else {
                        ir::NetKind::Reg
                    },
                    width: ret_width,
                    msb: ret_width.saturating_sub(1),
                    lsb: 0,
                    signed: ret_signed,
                    array_len: 1,
                    dir: ir::PortDir::Internal,
                    init: default_init(
                        if ret_is_real {
                            ast::NetVarKind::Real
                        } else if func.ret_two_state {
                            // Table 6-7: a 2-state variable starts as 0, not X.
                            ast::NetVarKind::Bit
                        } else {
                            ast::NetVarKind::Reg
                        },
                        ret_width,
                    ),
                },
            );
            // A 2-state return type can never hold X/Z — register the return slot
            // so `frame_slot_write` coerces the return assignment (§6.11.3). The
            // specific 2-state kind is immaterial to coercion; pick one by width.
            if func.ret_two_state {
                let k = match ret_width {
                    0..=8 => ast::NetVarKind::Byte,
                    9..=16 => ast::NetVarKind::Shortint,
                    17..=32 => ast::NetVarKind::Int,
                    _ => ast::NetVarKind::Longint,
                };
                s.intro_kind.insert(ret_net, k);
            }
            // [n_params+1..]: body_decls, source order (scalars only — a frame-
            // local array/dyn/string is outside the B1 cut and lowers as a 1-elem
            // net here; the body validator rejects any select/array lvalue use).
            // B4: a body_decl declared `automatic` sets its slot's override bit.
            let mut auto_override: u64 = 0;
            let mut slot = n_params + 1; // formals + return var
            for d in &func.body_decls {
                for decl in &d.names {
                    s.reserve_frame_local_decl(
                        &decl.name.name,
                        &Decl::of(&decl.name),
                        d,
                        &decl.unpacked,
                    );
                    if d.lifetime == Some(true) && slot < 64 {
                        auto_override |= 1u64 << slot;
                    }
                    slot += 1;
                }
            }
            // Block-locals declared inside a `begin … end` in the body (after the
            // top-level body_decls in the flat slot order).
            let view = crate::block_local::RoutineView {
                name: &func.name.name,
                body: &func.body,
            };
            auto_override |= s.reserve_frame_block_locals(&view, base_net, func.automatic);
            s.decl_exit(armed);
            s.reserve_frame_repeat_counters(&func.body, base_net);
            s.reserve_frame_case_tmps(&func.body, base_net);
            s.reserve_frame_concat_tmps(&func.body, base_net);
            s.reserve_frame_static_guard(&func.body_decls, &func.body, base_net, func.automatic);
            auto_override
        });
        let locals_len = self.nets.len() as u32 - base_net;
        self.frame_idx.insert(name.clone(), fid);
        if !func.automatic {
            let home = self.func_home(name);
            self.keep_home_frame(home, fid);
        }
        let fp = self.disp_frame_path_of(name, &func.name.name); // %m
        let pushed = self.push_func(
            ir::FuncDef {
                entry: 0, // filled by lower_frame_func_body
                n_params,
                locals_len,
                is_task: false,
            },
            FuncMeta {
                base_net,
                n_params,
                return_slot: n_params, // convention: return var right after the formals
                locals_len,
                is_automatic: func.automatic,
                ret_width,
                ret_signed,
                auto_override,
                str_params,
                has_hier_call: false,
                contains_shared_fork: false,
            },
            fp,
            Some(name.clone()),   // R2 route census
            Some(func.name.span), // R2 ⓒ declaration site
        );
        debug_assert_eq!(pushed, fid, "FuncId reserved above is not the one minted");
    }

    /// Run `f` where the routine filed under `name` is declared: with the genvars of its declaration
    /// ([`Self::with_genvars_of`]) and, for a routine of a generate block, in that block. A routine of
    /// the module stays in the current scope.
    ///
    /// Reserve and lower MUST use the same prefix — the formals are added under
    /// `<cur_prefix>.$func$<key>` at reserve time and resolved under the same scope segment at lower
    /// time.
    pub(crate) fn with_rtn_decl_scope<R>(
        &mut self,
        name: &RtnKey,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let Some(scope) = self.rtn_decl_scope.get(name).cloned() else {
            return self.with_genvars_of(name, f);
        };
        let saved = self.lex.scope_swap(&scope);
        let r = self.with_genvars_of(name, f);
        self.lex.scope_restore(saved);
        r
    }

    /// Run `f` with the genvars of the loops around the declaration of the routine filed under `name`,
    /// and of no other loop that its text can reach. A genvar is a name of its loop (IEEE 1800-2017
    /// 27.4), but it stands at the key of the scope around the loop: a loop around the call alone
    /// would answer for the module's constant. The routine's own loops are closed when its body is
    /// lowered after the generate walk. A loop that no name of the text reaches stays as it is, and
    /// so do all when the others are the routine's own.
    fn with_genvars_of<R>(&mut self, name: &RtnKey, f: impl FnOnce(&mut Self) -> R) -> R {
        // The loops in reach are the innermost ones: this instance's, and those of instances in it.
        let reached = |k: &NewKey| self.lex.rtn_text_reaches(k);
        let kept = (self.gen_genvars.iter())
            .rposition(|g| !reached(&g.key))
            .map_or(0, |i| i + 1);
        let own = (self.rtn_decl_genvars.get(name).into_iter().flatten()).filter(|g| reached(&g.0));
        let mut open = self.gen_genvars[kept..].iter();
        if (own.clone())
            .all(|(k, v)| (open.next()).is_some_and(|g| g.key.is_key(k) && g.value == *v))
            && open.next().is_none()
        {
            return f(self);
        }
        let own: Vec<_> = own.cloned().collect();
        let mut callers = Vec::new();
        while self.gen_genvars.len() > kept {
            callers.extend(self.close_genvar());
        }
        for (k, v) in own {
            self.open_genvar(k, v);
        }
        let r = f(self);
        while self.gen_genvars.len() > kept {
            self.close_genvar();
        }
        for (k, v) in callers.into_iter().rev() {
            self.open_genvar(k, v);
        }
        r
    }

    /// A generate loop opens: its genvar stands at `key`, over what the key held.
    pub(crate) fn open_genvar(&mut self, key: NewKey, value: i64) {
        let under = self.take_const_at(&key);
        self.put_const_at(&key, under.genvar_over(value));
        // The text of a function of the module finds there what the genvar covers (`const_text_at`).
        let covered = key.covered();
        if let Some(net) = self.symbols.get_new(&key).copied() {
            self.symbols.insert_new(covered.clone(), net);
        }
        if let Some(of) = self.pkg_var_aliases.get_new(&key).cloned() {
            self.pkg_var_aliases.insert_new(covered.clone(), of);
        }
        self.put_const_at(&covered, under.clone());
        self.gen_genvars.push(OpenGenvar { key, value, under });
    }

    /// The innermost open loop goes to its next iteration.
    pub(crate) fn step_genvar(&mut self, value: i64) {
        if let Some(g) = self.gen_genvars.last_mut() {
            g.value = value;
            let key = g.key.clone();
            self.bind_param_value(key.clone(), value);
            self.bind_param_range(&key, Some(GENVAR_RANGE));
        }
    }

    /// The innermost open loop closes: what its genvar covered stands again. Returns the genvar.
    pub(crate) fn close_genvar(&mut self) -> Option<(NewKey, i64)> {
        let g = self.gen_genvars.pop()?;
        self.take_const_at(&g.key);
        let covered = g.key.covered();
        self.symbols.remove_new(&covered);
        self.pkg_var_aliases.remove_new(&covered);
        self.take_const_at(&covered);
        self.put_const_at(&g.key, g.under);
        Some((g.key, g.value))
    }

    /// The genvars of the open loops, outermost first: what a routine declared here captures.
    pub(crate) fn open_genvars(&self) -> Vec<(NewKey, i64)> {
        (self.gen_genvars.iter())
            .map(|g| (g.key.clone(), g.value))
            .collect()
    }

    /// B2: reserve a frame TASK — allocate its formal nets (input + output, in
    /// declared order) then body_decls under a `$func$<name>` scope; push a
    /// `FuncDef{is_task:true}` + `FuncMeta` (no return var) and the name→FuncId
    /// task divert.
    pub(crate) fn reserve_frame_task(&mut self, name: &RtnKey, task: &ast::TaskDef) {
        let fid = self.funcs.len() as u32;
        let base_net = self.nets.len() as u32;
        let n_params = task.ports.len() as u32;
        // ENG-2 B2: the `ref` / `const ref` formals (`read_set.rs`).
        self.note_ref_formals(fid, &task.ports);
        self.note_hier_task(name, task, fid);
        // v7: per-formal `string` bitmask (mirror of reserve_frame_func) — a
        // `string` formal lowers to a 1-bit Wire slot, so the `run_task` copy-in
        // needs this to bind a string LITERAL actual as a heap string rather than
        // truncating it (the copy-in only consults INPUT slots; marking an output
        // formal is harmless). See `FuncMeta.str_params`.
        let mut str_params: u64 = 0;
        for (i, p) in task.ports.iter().enumerate() {
            if matches!(
                self.shape_kind(
                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                    &p.shape_param
                ),
                ast::NetVarKind::String
            ) {
                if i < 64 {
                    str_params |= 1u64 << i;
                } else {
                    self.error_unsupported(
                        p.span,
                        "a `string` formal beyond parameter index 63 is unsupported \
                         (the frame-call string-argument mask is 64 wide)",
                    );
                }
            }
        }

        // §4.5.589: the formals' and locals' ranges are the task's own text (the
        // function twin above says why the window ends before the repeat counters).
        let hdr_win = self.decl_win(
            self.rtn_key_pkg(name).as_deref(),
            &task.name.name,
            decl_scope::RtnKind::Task,
        );
        let auto_override = self.with_func_scope(name, |s| {
            let armed = s.decl_enter(&hdr_win, true);
            // [0..n_params): formals (input AND output, declared order).
            for p in &task.ports {
                let kind = s.shape_kind(
                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                    &p.shape_param,
                );
                let (w, msb, lsb, signed) = s.range_to_dims(
                    s.shape_kind(kind, &p.shape_param),
                    p.dtype.range.as_ref(),
                    s.shape_signed(p.dtype.signed, &p.shape_param),
                );
                let net = s.nets.len() as u32;
                // V2A-frame (§4.5.173): an `input` DYNAMIC-array formal (`byte b[]`) is a
                // per-activation `DynArray` heap handle — the caller's array is DEEP-COPIED
                // into it at frame entry (pass-by-VALUE, IEEE §13.5.1; `enter` snapshot in
                // exec.rs). Reserved exactly like a frame-local dyn-array LOCAL (§4.5.171),
                // so V5's net-range lifecycle (`func_has_dyn_local` → reentry guard +
                // free-at-exit) covers it automatically and `b[i]`/`b.size()` route to the
                // heap (`read_net` frame_local dyn branch). V2B (§4.5.194): an OUTPUT/INOUT
                // dyn formal reserves the SAME `DynArray` net — the body writes it and the
                // engine deep-copies it out to the caller at exit (INOUT also copies in).
                if s.is_input_dyn_array_formal(p) || s.is_output_or_inout_dyn_array_formal(p) {
                    s.add_net_decl(
                        &p.name.name,
                        &Decl::of(&p.name),
                        ir::NetVar {
                            kind: ir::NetKind::DynArray,
                            width: w.max(1),
                            msb,
                            lsb,
                            signed,
                            array_len: 0, // heap handle — elements live in the engine heap
                            dir: ir::PortDir::Internal,
                            init: default_init(kind, w.max(1)),
                        },
                    );
                    // IEEE §7.5.2: a 2-state element defaults to 0 (not X) on the copy-in.
                    if net_kind_is_two_state(kind) {
                        s.two_state_heap_handles.insert(net);
                    }
                    continue;
                }
                // §13.3 UARR (§4.5.188/193): an `input` OR `output` unpacked-FIXED
                // array formal (`byte b[4]`, `logic [63:0] w[80]`) lowers to an
                // md-packed `[count][elem_w]` frame slot — IDENTICAL to the FUNCTION
                // path (`reserve_frame_func`), so `b[i]` reuses the md-packed element
                // read/write machinery. INPUT: the caller packs the whole-array actual
                // into the slot value. OUTPUT (§4.5.193): the body WRITES the slot; the
                // caller copies the whole slot to a packed temp at exit and unpacks it
                // into the caller array elements after the call (`emit_frame_task_call`).
                // The value slot works on BOTH the suspendable-frame and the synchronous
                // `run_task_call` path (no heap). INOUT (r17) reserves the SAME md-packed
                // slot — the caller packs the actual IN at entry and unpacks OUT at exit.
                if matches!(
                    p.dir,
                    ast::PortDir::Input | ast::PortDir::Output | ast::PortDir::Inout
                ) {
                    if let Some(Ok(af)) = s.classify_array_formal(p) {
                        let (count, elem_w) = (af.count, af.elem_w);
                        // §4.5.202: N-D packed_dims for a multi-dim ascending formal
                        // (`int m[2][2]`); byte-identical to `array_formal_ext` for 1-D.
                        let ext = Self::array_formal_ext_dims(&af.dims, elem_w);
                        let w = count.saturating_mul(elem_w).max(1);
                        s.add_net_decl(
                            &p.name.name,
                            &Decl::of(&p.name),
                            ir::NetVar {
                                kind: ir::NetKind::Reg,
                                width: w,
                                msb: w.saturating_sub(1),
                                lsb: 0,
                                signed: false,
                                array_len: 1,
                                dir: ir::PortDir::Internal,
                                init: default_init(ast::NetVarKind::Reg, w),
                            },
                        );
                        s.packed_dims.insert(net, ext);
                        let dd = s.compute_dim_desc(
                            s.shape_kind(
                                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                                &p.shape_param,
                            ),
                            p.dtype.range.as_ref(),
                            &[],
                            &p.unpacked,
                        );
                        s.dim_desc.insert(net, dd);
                        s.frame_arr_formal_meta.insert(net, af);
                        let ekind = s.shape_kind(
                            p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                            &p.shape_param,
                        );
                        if net_kind_is_two_state(ekind) {
                            s.intro_kind.insert(net, ekind);
                        }
                        continue;
                    }
                }
                // N1: a `string` OUTPUT/INOUT formal is a real `NetKind::String` slot
                // (procedurally assignable) instead of the input-only 1-bit Wire — the
                // body writes it and the frame copy-out moves the string to the actual.
                s.add_net_decl(
                    &p.name.name,
                    &Decl::of(&p.name),
                    ir::NetVar {
                        kind: formal_net_kind(kind, p.dir),
                        width: w,
                        msb,
                        lsb,
                        signed,
                        array_len: 1,
                        dir: ir::PortDir::Internal,
                        init: default_init(kind, w),
                    },
                );
                if net_kind_is_two_state(kind) {
                    s.intro_kind.insert(net, kind);
                }
            }
            // [n_params..): body_decls, source order (scalars). B4: a body_decl
            // declared `automatic` sets its slot's override bit.
            let mut auto_override: u64 = 0;
            let mut slot = n_params; // tasks have no return var
            for d in &task.body_decls {
                for decl in &d.names {
                    s.reserve_frame_local_decl(
                        &decl.name.name,
                        &Decl::of(&decl.name),
                        d,
                        &decl.unpacked,
                    );
                    if d.lifetime == Some(true) && slot < 64 {
                        auto_override |= 1u64 << slot;
                    }
                    slot += 1;
                }
            }
            // Block-locals declared inside a `begin … end` in the body.
            let view = crate::block_local::RoutineView {
                name: &task.name.name,
                body: &task.body,
            };
            auto_override |= s.reserve_frame_block_locals(&view, base_net, task.automatic);
            s.decl_exit(armed);
            s.reserve_frame_repeat_counters(&task.body, base_net);
            s.reserve_frame_case_tmps(&task.body, base_net);
            s.reserve_frame_concat_tmps(&task.body, base_net);
            if task.automatic && !task.is_void_fn {
                s.reserve_frame_captures(&task.body, base_net, name, task);
            }
            s.reserve_frame_static_guard(&task.body_decls, &task.body, base_net, task.automatic);
            auto_override
        });
        let locals_len = self.nets.len() as u32 - base_net;
        self.task_frame_idx.insert(name.clone(), fid);
        if !task.automatic {
            let home = self.task_frame_home(name);
            self.keep_home_frame(home, fid);
        }
        if task.is_void_fn {
            // ENG-2: a framed void function's body is walked like a function's (R2.1).
            self.rs.void_fids.insert(fid);
        }
        let fp = self.disp_frame_path_of(name, &task.name.name); // %m
        let pushed = self.push_func(
            ir::FuncDef {
                entry: 0, // filled by lower_frame_task_body
                n_params,
                locals_len,
                is_task: true,
            },
            FuncMeta {
                base_net,
                n_params,
                return_slot: 0, // unused for tasks (no func-named return var)
                locals_len,
                is_automatic: task.automatic,
                ret_width: 1,
                ret_signed: false,
                auto_override,
                str_params,
                has_hier_call: false,
                contains_shared_fork: false,
            },
            fp,
            Some(name.clone()),   // R2 route census
            Some(task.name.span), // R2 ⓒ declaration site
        );
        debug_assert_eq!(pushed, fid, "FuncId reserved above is not the one minted");
    }

    /// The frame `fid` answers a hierarchical call of the function filed under `name`, if such a
    /// call can name it.
    pub(crate) fn note_hier_func(&mut self, name: &RtnKey, func: &ast::FunctionDef, fid: u32) {
        // Family D (r17): register this per-instance FuncId for a hierarchical call
        // `u1.f(x)` IF the function is HIER-CALLABLE — a plain module function (no
        // `::`), input-only SCALAR formals, non-`string` formals, and a non-`string`
        // return. `cur_prefix` is the current instance path, so the key is the full
        // `<inst>.<fname>` that `hier_resolve` reconstructs from the call's segments. A
        // non-callable function (output/inout/array/string formal or string return) gets
        // NO entry → a hier call to it stays loud at resolution (correct-or-loud).
        let is_pkg = lexscope::is_pkg_scoped(name);
        self.dual_seen(
            crate::DualQ::RtnIsPkg,
            || is_pkg,
            |r| self.rtn_rec_is_pkg(name, r),
        );
        let is_gen = lexscope::is_gen_scoped(name);
        self.dual_seen(
            crate::DualQ::RtnIsGen,
            || is_gen,
            |r| self.rtn_rec_is_gen(name, r),
        );
        if !is_pkg
            // §27.3: a GENERATE-scoped key (`g[0]$f`) is not a name `hier_resolve`
            // can ever reconstruct — it rebuilds `<inst>.<fname>` from the call's
            // own segments (`u`, `g`, `f`). Composing an entry from this key would
            // register `t.u.g[0].g[0]$f`, which nothing looks up, so a hierarchical
            // `u.g.f(x)` stays LOUD at resolution. Same rule as the non-callable
            // function below: no entry rather than a wrong one.
            && !is_gen
            && !func.ret_string
            && func.ports.iter().all(|p| {
                matches!(p.dir, ast::PortDir::Input)
                    && p.unpacked.is_empty()
                    && !matches!(
                        self.shape_kind(p.dtype.port().unwrap_or(ast::NetVarKind::Reg), &p.shape_param),
                        ast::NetVarKind::String
                    )
            })
        {
            let key = self.mint_key_of_rtn(name, &Decl::of(&func.name));
            self.hier_funcs.insert_new(key, fid);
        }
    }

    /// The frame `fid` answers a hierarchical enable of the task filed under `name`, if such an
    /// enable can name it.
    pub(crate) fn note_hier_task(&mut self, name: &RtnKey, task: &ast::TaskDef, fid: u32) {
        // Family D (r18): register this per-instance FuncId for a hierarchical enable
        // `u1.tk(x)` IF the task is HIER-CALLABLE — a plain module task (no `::`) with
        // SCALAR non-`string`, non-array formals of ANY direction (§4.5.201: input/output/
        // inout). An input/inout formal copies IN by value; an output/inout formal copies
        // OUT to the caller lvalue at the task's exit — both via the standard `TaskCallInfo`
        // in/out binds the engine already applies. An array/string formal gets NO entry → a
        // hier enable to it stays loud at resolution (correct-or-loud). `cur_prefix` is the
        // current instance path, so the key is the full `<inst>.<tname>` that `hier_resolve`
        // reconstructs from the enable's segments; `hier_task_port_dirs` records the
        // directions so the resolver can route each arg without the callee def in scope.
        let is_pkg = lexscope::is_pkg_scoped(name);
        self.dual_seen(
            crate::DualQ::RtnIsPkg,
            || is_pkg,
            |r| self.rtn_rec_is_pkg(name, r),
        );
        let is_gen = lexscope::is_gen_scoped(name);
        self.dual_seen(
            crate::DualQ::RtnIsGen,
            || is_gen,
            |r| self.rtn_rec_is_gen(name, r),
        );
        if !is_pkg
            // §27.3: see the function half — a generate-scoped key is not hier-callable.
            && !is_gen
            && task.ports.iter().all(|p| {
                // A SCALAR non-`string` formal of any direction is hier-callable (§4.5.201
                // in/out/inout binds).
                let scalar_ok = p.unpacked.is_empty()
                    && !matches!(
                        self.shape_kind(p.dtype.port().unwrap_or(ast::NetVarKind::Reg), &p.shape_param),
                        ast::NetVarKind::String
                    );
                // §4.5.207 / item 1: a FIXED unpacked-array formal of ANY direction is
                // hier-callable. INPUT packs the actual array into the md-packed slot at
                // resolution; OUTPUT/INOUT additionally UNPACKS the slot back into the caller
                // array at the enable's ret block (deferred copy-out, §13.5.2). A string/dyn
                // formal is still NOT hier-callable, so a task carrying one stays loud. An
                // unsupported array SHAPE (descending non-zero-base, …) gets no
                // `frame_arr_formal_meta` entry → the resolver treats it as a scalar and the
                // whole-array actual is loud there (correct-or-loud).
                let fixed_array_ok = self.is_fixed_unpacked_array_formal(p);
                scalar_ok || fixed_array_ok
            })
        {
            let key = self.mint_key_of_rtn(name, &Decl::of(&task.name));
            self.hier_tasks.insert_new(key, fid);
            self.hier_task_port_dirs
                .insert(fid, task.ports.iter().map(|p| p.dir).collect());
        }
    }
}
