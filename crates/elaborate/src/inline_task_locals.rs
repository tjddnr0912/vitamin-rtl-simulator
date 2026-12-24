//! The inline-task lane's BODY-LOCAL reservation — split out of `inline_task.rs` at
//! the repo's 1000-line policy.
//!
//! One unit because the three functions are one decision: which nets a static task's
//! body-locals get (`hoist_inline_task_locals`), how each declaration is reserved
//! (`hoist_one_inline_local`), and when their initializers run (`emit_inline_local_inits`).
//! The §3.13 per-SV-scope duplicate test lives with them for the same reason.

use super::*;

impl Elaborator<'_> {
    /// Reserve an inline-task's body-local declarations as nets under the current
    /// (unique per-call) scope and run their declaration initializers at entry. A name
    /// already bound in this scope is skipped; 2-state locals register for X/Z→0
    /// coercion, mirroring the formal-local path.
    pub(crate) fn hoist_inline_task_locals(
        &mut self,
        b: &mut ProcessBuilder,
        home: &lexscope::RtnHome,
        tname: &RtnKey,
        task: &ast::TaskDef,
        decls: &[(Vec<ast::Span>, ast::NetVarDecl)],
    ) {
        let view = &crate::block_local::RoutineView {
            name: &task.name.name,
            body: &task.body,
        };
        // §5.2 row 72: a declaration under a timing control is refused
        // (`block_local/timed_task.rs`); it is still hoisted, so its uses resolve and the
        // refusal is the one diagnostic.
        let timed = crate::block_local::timing_nested_decls(view.body);
        // A static local belongs to the task's home (`rtn_store.rs`): its net is made there, once,
        // and its initializer runs once, before any process starts. The others (declared
        // `automatic`, a loop variable) are the calling scope's ([`Self::with_call_scope`]): a second
        // call from that scope finds them bound, and `first_call` gates their initializers.
        let mut first_call = false;
        let mut statics: Vec<(Vec<String>, &ast::NetVarDecl)> = Vec::new();
        // §3.13: the names THIS inlining hoisted, keyed by the SV SCOPE that declared them
        // — the `chain` of enclosing `begin…end`/`fork` spans, empty for a body-top
        // declarator. The skip below makes a static task's local ONE net across N call sites
        // (§6.21) and swallowed a SECOND DECLARATOR of one declaration list with it
        // (`int x = 1; int x = 3;` answered `x=43`, both oracles reject — p26_f / p26_t).
        // ⚠️ The key is the CHAIN, never the flattened net name: `block_local_scope_prefix`
        // returns `None` for a task-body declarator AND for a nested block's declarator that
        // earns no `$blk$` segment, so both landed on one `$itask$<name>$L.x` key and a LEGAL
        // nested shadow (`task tk; integer x; begin integer x; … end endtask`) read as a
        // duplicate — rc=1 where both oracles print `inner x=3`.
        let mut hoisted_here: BTreeSet<(Vec<u32>, String)> = BTreeSet::new();
        for (chain, d) in decls {
            let scope_key: Vec<u32> = chain.iter().map(|sp| sp.lo).collect();
            // §2 Scoping (subroutine block-locals): reserve the decl under the same
            // `$blk$…` prefix the Logic-phase `Stmt::Block` arm lowers its block body in,
            // so two same-named sibling block-locals get two nets instead of sharing one
            // under `$itask$<name>$L`. `None` = the pre-existing path. Taken BEFORE the
            // duplicate report so the reported key is the one the net actually lives
            // under: reporting from the outer prefix printed `…$L.x` for a declarator
            // whose net is `…$L.$blk$<lo>.x` — a key no lookup can reach.
            let seg = self.block_local_scope_prefix(chain, d);
            // One report per declaration; the declaration is then skipped, exactly as
            // `add_net`'s guard skips a redeclared net. Span-keyed: N sites, one report.
            let dup = d
                .names
                .iter()
                .find(|n| !hoisted_here.insert((scope_key.clone(), n.name.name.clone())));
            if let Some(n) = dup {
                let sp = n.name.span;
                if self.reported_decl_collisions.insert((sp.lo, sp.hi)) {
                    // Reported from INSIDE the declaring block's scope, so the key and
                    // the `[in …]` frame both name where the net lives.
                    let nm = n.name.name.clone();
                    let report = |s: &mut Self| {
                        let m = format!(
                            "net/variable `{}` redeclared (duplicate declaration)",
                            scope_out(s.lex.show_miss(&nm))
                        );
                        s.error_at(MsgCode::ElabUnsupported, sp, &m);
                    };
                    match &seg {
                        Some(sg) => {
                            let sg = sg.clone();
                            self.with_scope_chain(&sg, report)
                        }
                        None => report(self),
                    }
                }
                continue;
            }
            let segs = seg.unwrap_or_default();
            if rtn_store::is_static_item(d) {
                let bound = self.with_scope_chain(&segs, |s| {
                    s.refuse_timing_block_local_hazard(view, &timed, d);
                    s.home_locals_are_bound(d)
                });
                if !bound {
                    statics.push((segs, d));
                }
                continue;
            }
            first_call |= self.with_scope_chain(&segs, |s| {
                s.refuse_timing_block_local_hazard(view, &timed, d);
                s.hoist_one_inline_local(d)
            });
        }
        if !statics.is_empty() {
            self.make_home_locals(home, tname, task, &statics);
        }
        for (segs, d) in &statics {
            self.bind_home_locals(home, segs, d);
        }
        if first_call {
            // The inline route owns its own once-gating (`first_call`) for these and needs no
            // guard against the frame prologue's skip: that skip is membership in
            // `frame_hoisted_decls`, keyed by the DECLARATOR's own source offset, and an
            // inlined task's only declarators there are its static ones.
            self.emit_inline_local_inits(b, decls);
        }
    }

    /// One inline-task local DECLARATION, reserved under the CURRENT prefix.
    /// `true` when it allocated at least one net — the caller gates the once-only
    /// initializer emission on it.
    pub(crate) fn hoist_one_inline_local(&mut self, d: &ast::NetVarDecl) -> bool {
        let mut allocated = false;
        for decl in &d.names {
            let key = self.lex.at_cur(&decl.name.name);
            if self.symbols.contains_at(&key) {
                self.frame_coalesce(&Decl::of(&decl.name));
                continue;
            }
            // An UNPACKED-ARRAY body-local (`int arr [0:1];`) gets real element
            // storage, mirroring a module-level array (`array_len` + the
            // addressing sidecars below) — a static-lifetime local for a
            // non-automatic task, so it persists across calls.
            let dim_extents = self.array_dim_extents(&decl.unpacked);
            let array_len =
                hdl_ast::range_rules::dims_width_sat(dim_extents.iter().map(|&(_, n)| n));
            if (array_len as u64) > MAX_ARRAY_LEN {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "unpacked-array local `{}` has {} elements (cap {MAX_ARRAY_LEN})",
                        decl.name.name, array_len
                    ),
                );
                continue;
            }
            allocated = true;
            // §7.4.2 / §4.5.359: the STATIC task's body-local, the twin of the
            // framed one in `frames_reserve`. Opt-in and record are one unit.
            let odd_bound = self.declared_odd_bound(d.dtype.range.as_ref()).is_some();
            let (mut w, mut msb, lsb, signed) = self.range_to_dims_opt(
                self.shape_kind(d.dtype.net(), &d.shape_param),
                d.dtype.range.as_ref(),
                self.shape_signed(d.dtype.signed, &d.shape_param),
                odd_bound,
            );
            // A MULTI-DIM PACKED local (`logic [3:0][7:0] x`, a typedef of one, or the
            // element of `logic [1:0][3:0] a [0:1]`) is the product of its packed dims
            // wide, with its extents registered below — the frame lane's
            // `reserve_frame_local_decl` twin, which this collector never had: the net was
            // the OUTER range wide (4 bits for `[3:0][7:0]`) with no extents, so `x[1]`
            // read bit 1 and `$bits(x[1])` was 1 (iverilog, sv2v → iverilog `56`, `8`),
            // with no timing control anywhere (found by §5.2 row 72's grounding).
            let pinfo = self.frame_packed_width(d);
            if let Some((pw, pmsb, _)) = &pinfo {
                w = *pw;
                msb = *pmsb;
            }
            let odd_net = self.nets.len() as u32;
            if odd_bound {
                self.record_declared_bounds_for(odd_net, d.dtype.range.as_ref());
            }
            self.add_net_decl(
                &decl.name.name,
                &Decl::of(&decl.name),
                ir::NetVar {
                    // R22: `frame_local_net_kind`, NOT `map_net_kind_or_wire` — a body-local
                    // `string` is WRITTEN by the body, so it needs a heap-backed
                    // `NetKind::String` slot; `map_net_kind_or_wire` has no String arm and
                    // dropped it to `_ => Wire`. This is the THIRD collector for the same
                    // concept (module scope, frame body-locals, inline/static task
                    // body-locals) and it was the one that never got the String arm, so a
                    // `string` local was correct in a `task automatic` and broken in the
                    // otherwise-identical static `task`. Two failure modes came out of the
                    // one Wire: a plain `s = "hi"` was loud (E3018 procedural assignment to
                    // a net), while `$fgets(s, fd)` — whose destination write does not go
                    // through the lvalue check that raises E3018 — was SILENT, returning 0
                    // and leaving `s` untouched at exit 0.
                    kind: frame_local_net_kind(self.shape_kind(d.dtype.net(), &d.shape_param)),
                    width: w,
                    msb,
                    lsb,
                    signed,
                    array_len,
                    dir: ir::PortDir::Internal,
                    init: default_init(self.shape_kind(d.dtype.net(), &d.shape_param), w),
                },
            );
            let Some(&id) = self.symbols.get_at(&key) else {
                continue;
            };
            if let Some((_, _, ext)) = pinfo {
                self.register_frame_packed(id, d, &decl.unpacked, ext);
            }
            if net_kind_is_two_state(self.shape_kind(d.dtype.net(), &d.shape_param)) {
                self.intro_kind
                    .insert(id, self.shape_kind(d.dtype.net(), &d.shape_param));
            }
            // Element-addressing sidecars (only for an actual unpacked array),
            // mirroring the module-level decl path so `arr[i]` resolves.
            if !decl.unpacked.is_empty() {
                if dim_extents.len() >= 2 || dim_extents.iter().any(|&(lo, _)| lo != 0) {
                    self.array_dims.insert(id, dim_extents);
                }
                let desc: Vec<bool> = decl
                    .unpacked
                    .iter()
                    .map(|dm| match dm {
                        ast::Dim::Range(r) => self.range_facts_pair(r).is_ok_and(|f| f.desc()),
                        _ => false,
                    })
                    .collect();
                if desc.iter().any(|&x| x) {
                    self.array_dim_desc.insert(id, desc);
                }
                self.record_dim_desc(
                    id,
                    self.shape_kind(d.dtype.net(), &d.shape_param),
                    d.dtype.range.as_ref(),
                    d.dtype.packed_dims(),
                    &decl.unpacked,
                );
                self.unpacked_array_nets.insert(id);
            }
        }
        allocated
    }

    /// The declaration initializers of an inline task's locals that are not static, each emitted under the
    /// `$blk$…` prefix its own declaring block was reserved in. Without the wrap the
    /// initializer would resolve the bare name in the TASK prefix while the net lives
    /// in the block one — the write on the new slot, the read on the old.
    fn emit_inline_local_inits(
        &mut self,
        b: &mut ProcessBuilder,
        decls: &[(Vec<ast::Span>, ast::NetVarDecl)],
    ) {
        for (chain, d) in decls {
            if rtn_store::is_static_item(d) {
                continue;
            }
            match self.block_local_scope_prefix(chain, d) {
                Some(seg) => self.with_scope_chain(&seg, |s| {
                    s.emit_frame_local_inits(b, std::slice::from_ref(d))
                }),
                None => self.emit_frame_local_inits(b, std::slice::from_ref(d)),
            }
        }
    }
}
