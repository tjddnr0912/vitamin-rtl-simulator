//! dynamic arrays / queues / assoc — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// The element list of a queue / dynamic-array decl-init that rides the var-init
/// flush: either a `'{e0,…}` assignment pattern OR a `{e0,…}` unpacked-array
/// concatenation (IEEE §10.10 — a legal queue/dyn-array initializer too, e.g.
/// `int q[$] = {1,2,3};`). For a scalar-element target both spell the SAME element
/// list; the two forms differ only when an element is itself an unpacked array
/// (concat flattens, pattern is positional), and that case has no scalar surface so
/// `dyn_decl_init_stmts` stays loud either way — routing a `{…}` concat through the
/// same expansion as `'{…}` is therefore correct-or-loud. `{n{x}}` is a distinct
/// `Replicate` node (never `Concat`), so replication never slips in here.
pub(crate) fn dyn_pattern_elems(init: &ast::Expr) -> Option<&[ast::Expr]> {
    match &init.kind {
        ast::ExprKind::AssignPattern(parts) | ast::ExprKind::Concat { parts } => {
            Some(parts.as_slice())
        }
        _ => None,
    }
}

/// Is `e` the index variable the parser makes for a `foreach`?
fn is_foreach_index(e: &ast::Expr) -> bool {
    matches!(&e.kind, ast::ExprKind::Ident(p)
        if p.segments.len() == 1 && p.segments[0].name.starts_with("__foreach_"))
}

/// Is `lhs` the status variable the parser makes for a `foreach`? In the body of a loop
/// over `k` the user's own `r = pkg::e.next(k)` (the enum method, IEEE 1800-2017 §6.19.5)
/// has the index too ; only the variable on the left tells it from a step of the walk.
/// An index whose name begins with `st` has this prefix too, and never stands on the left:
/// a loop variable is read-only (§12.7.3).
fn is_foreach_status(lhs: &ast::Lvalue) -> bool {
    matches!(lhs, ast::Lvalue::Ident(p)
        if p.segments.len() == 1 && p.segments[0].name.starts_with("__foreach_st"))
}

/// The net name of the copy that an `input` dynamic-array formal of an inlined task holds.
fn dyn_snapshot_name(snap: u32) -> String {
    format!("__dynsnap_{snap}")
}

impl Elaborator<'_> {
    /// Expand a queue / dynamic-array `'{e0,…,eN}` decl-init into runtime statements
    /// (called from the var-init flush, in declaration order). A QUEUE pushes each
    /// element (`q.push_back(e)`); a DYNAMIC ARRAY allocates `d = new[N]` then writes
    /// each element (`d[i] = e`). Reuses the existing runtime ops — no new engine
    /// path. (Assoc / non-pattern inits do not reach here; they stay loud at the
    /// declaration.)
    pub(crate) fn dyn_decl_init_stmts(
        &self,
        name: &ast::Ident,
        kind: ir::NetKind,
        elems: &[ast::Expr],
    ) -> Vec<ast::Stmt> {
        let mut out: Vec<ast::Stmt> = Vec::new();
        let span = name.span;
        let dec = |n: usize| ast::Expr {
            kind: ast::ExprKind::IntLit {
                kind: ast::IntLitKind::Decimal,
                raw: n.to_string(),
                origin: LitOrigin::Elab,
            },
            span,
        };
        let ident_lv = |id: &ast::Ident| {
            ast::Lvalue::Ident(ast::HierPath {
                segments: vec![id.clone()],
                span: id.span,
            })
        };
        match kind {
            ir::NetKind::Queue => {
                for e in elems {
                    out.push(ast::Stmt::UserTaskCall {
                        name: ast::HierPath {
                            segments: vec![
                                name.clone(),
                                ast::Ident {
                                    id: hdl_ast::UseId::FORGED,
                                    name: "push_back".to_string(),
                                    span,
                                },
                            ],
                            span,
                        },
                        args: vec![e.clone()],
                        span,
                    });
                }
            }
            ir::NetKind::DynArray => {
                // d = new[N]
                out.push(ast::Stmt::Blocking {
                    lhs: ident_lv(name),
                    delay: None,
                    event: None,
                    rhs: ast::Expr {
                        kind: ast::ExprKind::New {
                            size: Box::new(dec(elems.len())),
                            src: None,
                        },
                        span,
                    },
                    span,
                });
                // d[i] = e
                for (i, e) in elems.iter().enumerate() {
                    out.push(ast::Stmt::Blocking {
                        lhs: ast::Lvalue::BitSelect {
                            base: Box::new(ident_lv(name)),
                            index: Box::new(dec(i)),
                            span,
                        },
                        delay: None,
                        event: None,
                        rhs: e.clone(),
                        span,
                    });
                }
            }
            _ => {}
        }
        out
    }

    /// A fresh `DynArray` net for materializing a `'{…}` actual (`$dyn_tmp$<n>` — the
    /// leading `$` keeps it collision-proof against user identifiers). Returns the
    /// registered NAME so a synthetic `Ident` can reference it, mirroring
    /// [`Self::fresh_string_temp`].
    pub(crate) fn fresh_dyn_temp_named(&mut self, elem_w: u32, elem_signed: bool) -> String {
        let name = format!("$dyn_tmp${}", self.nets.len());
        self.add_net(
            &name,
            ir::NetVar {
                kind: ir::NetKind::DynArray,
                width: elem_w,
                msb: elem_w.max(1) - 1,
                lsb: 0,
                signed: elem_signed,
                array_len: 0, // heap handle
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Reg, elem_w.max(1)),
            },
        );
        name
    }

    /// [`Self::fresh_dyn_temp_named`] returning the NetId (the empty-`'{}` case needs no
    /// name — nothing is ever written to it).
    pub(crate) fn fresh_dyn_temp(&mut self, elem_w: u32, elem_signed: bool) -> u32 {
        let name = self.fresh_dyn_temp_named(elem_w, elem_signed);
        self.lookup_net_scoped(&crate::lexscope::Use::spelt(&name))
            .unwrap_or(0)
    }

    /// §10.9.2: rewrite a call's `'{e0,…}` actuals that land on `input` DYNAMIC-ARRAY
    /// formals into freshly materialized temps, emitting `tmp = new[N]; tmp[i] = e;`
    /// into `b` first. Returns the rewritten actual list, or `None` when nothing
    /// matched (so every ordinary call keeps its byte-identical path).
    ///
    /// Statement-level on purpose: the elements must be WRITTEN, which needs a
    /// statement sink that expression lowering does not have — the same reason the
    /// `$sformatf` hoist lives at statement level. The empty pattern needs no writes and
    /// is handled inside `dyn_array_actual_net`, so it works in expression contexts too.
    ///
    /// Actuals are materialized in ARGUMENT ORDER, which is the order the call itself
    /// evaluates them; only `input` formals qualify, so no copy-out is lost.
    pub(crate) fn hoist_dyn_pattern_actuals(
        &mut self,
        b: &mut ProcessBuilder,
        callee: &ast::HierPath,
        args: &[ast::Expr],
    ) -> Option<Vec<ast::Expr>> {
        if callee.segments.len() != 1
            || !args.iter().any(|a| {
                matches!(&a.kind,
                    ast::ExprKind::AssignPattern(parts) | ast::ExprKind::Concat { parts }
                        if !parts.is_empty())
            })
        {
            return None;
        }
        let nm = callee.segments[0].name.as_str();
        let ports: Vec<ast::TfPort> = match self.lookup_task(nm) {
            Some(t) => t.ports.clone(),
            None => self.lookup_func(nm)?.ports.clone(),
        };
        let mut out: Vec<ast::Expr> = Vec::with_capacity(args.len());
        let mut changed = false;
        for (i, a) in args.iter().enumerate() {
            let elems = match (&a.kind, ports.get(i)) {
                (
                    ast::ExprKind::AssignPattern(parts) | ast::ExprKind::Concat { parts },
                    Some(p),
                ) if !parts.is_empty()
                    && matches!(p.dir, ast::PortDir::Input)
                    && self.is_input_dyn_array_formal(p) =>
                {
                    parts.clone()
                }
                _ => {
                    out.push(a.clone());
                    continue;
                }
            };
            let p = &ports[i];
            let kind = self.shape_kind(
                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                &p.shape_param,
            );
            let (fw, _, _, fs) = self.range_to_dims(
                self.shape_kind(kind, &p.shape_param),
                p.dtype.range.as_ref(),
                self.shape_signed(p.dtype.signed, &p.shape_param),
            );
            let tmp = self.fresh_dyn_temp_named(fw, fs);
            let id = ast::Ident {
                id: hdl_ast::UseId::FORGED,
                name: tmp,
                span: a.span,
            };
            for st in &self.dyn_decl_init_stmts(&id, ir::NetKind::DynArray, &elems) {
                self.lower_stmt(b, st);
            }
            out.push(ast::Expr {
                kind: ast::ExprKind::Ident(ast::HierPath {
                    segments: vec![id],
                    span: a.span,
                }),
                span: a.span,
            });
            changed = true;
        }
        changed.then_some(out)
    }

    /// R2: a read-only `input` dyn-array formal aliased to a caller DynArray net.
    pub(crate) fn dyn_subst_lookup(&self, name: &str) -> Option<u32> {
        let net = self.dyn_subst.fr_innermost(name).copied()?;
        (!self.formal_is_hidden(name)).then_some(net)
    }
    // ── v5 ⑥: dynamic-storage front-end (decl/index/method lowering) ─────────

    /// v6 ③ / T1-6: the declared bound of a `[$:N]` queue dimension — `Ok(Some(N))` for
    /// a bounded queue, `Ok(None)` for any other dim (including `[$]`), and `Err(())`
    /// when the bound is present but not a non-negative constant (diagnostic already
    /// emitted; the caller abandons the declaration).
    ///
    /// ONE derivation for every element type. The bound is enforced entirely in the
    /// engine (`enforce_queue_bound`, keyed on the net) and never looks at what the
    /// elements are, so a `string q[$:3]` needs exactly this and nothing else — the
    /// string-specific work is the element STORAGE, which `string_elem_dyn_nets`
    /// already carries. Re-deriving it per element type is how the two drift.
    pub(crate) fn queue_dim_bound(&mut self, dim: &ast::Dim) -> Result<Option<u32>, ()> {
        let ast::Dim::Queue(Some(be)) = dim else {
            return Ok(None);
        };
        match self.const_eval_in_scope(be) {
            Some(v) if (0..=i64::from(u32::MAX)).contains(&v) => Ok(Some(v as u32)),
            _ => {
                self.error(
                    MsgCode::ElabUnsupported,
                    "a queue bound must be a non-negative constant expression",
                );
                Err(())
            }
        }
    }

    /// The handle NetKind when `dims` declares dynamic storage.
    pub(crate) fn dyn_dim_kind(&self, dims: &[ast::Dim]) -> Option<ir::NetKind> {
        dims.iter().find_map(|d| match d {
            ast::Dim::Dyn => Some(ir::NetKind::DynArray),
            ast::Dim::Queue(_) => Some(ir::NetKind::Queue),
            ast::Dim::Assoc(ast::AssocKey::Str) => Some(ir::NetKind::AssocStr),
            ast::Dim::Assoc(_) => Some(ir::NetKind::Assoc),
            _ => None,
        })
    }

    /// `name` (single segment, read at `at`) as a dyn HANDLE net + its kind.
    ///
    /// §2 🆕 O: the net walk is [`Self::lookup_net_unshadowed`], so a name whose
    /// innermost binding is a CONSTANT is not a handle. Without the span-carrying
    /// walk, `V.size()` / `V.push_back(5)` under `generate begin : g localparam int V
    /// = 99;` read and MUTATED the outer `int V[$]` at exit 0, where both oracles
    /// reject ("Object top.g.V has no method size(...)" / "Enable of unknown task
    /// V.push_back").
    pub(crate) fn dyn_handle(
        &self,
        u: &crate::lexscope::Use<'_>,
        at: ast::Span,
    ) -> Option<(u32, ir::NetKind)> {
        let name = u.spelling();
        // T1: a ROUTED fixed string array is registered under a MANGLED net name, so it
        // resolves through its side map, and that map is consulted with the SAME
        // shadow-aware walk (`walk_scopes_key_shadowed`) and in the SAME order as the
        // per-element-net form it replaces — side map first, symbol table second.
        //
        // The order is not interchangeable. v1 flattens a block-local onto a module net
        // by BARE NAME, so a block-local `logic [7:0] sa` and a module `string sa[2]`
        // both want `top.sa`; consulting `symbols` first hands the array's own name to
        // the block-local and the array's `new[]` pre-size then fails to find a handle.
        // `walk_scopes_key_shadowed` is precisely the walk that resolves this the way
        // the element-net path already did: it tests the side map at each scope level
        // BEFORE the net binding at that level, and stops at a net binding only in an
        // OUTER scope.
        //
        // Zero cost for a design that routes none: the map is empty, so the closure can
        // never hit and the walk is one `BTreeMap` miss.
        let n = match self
            .walk_shadowed_fixed_string_dyn(u)
            .and_then(|k| self.fixed_string_dyn_key.get_found(&k))
        {
            Some(&n) => n,
            None => self.lookup_net_unshadowed(name, at)?,
        };
        let k = self.nets.get(n as usize)?.kind;
        matches!(
            k,
            ir::NetKind::DynArray | ir::NetKind::Queue | ir::NetKind::Assoc | ir::NetKind::AssocStr
        )
        .then_some((n, k))
    }

    /// R2: dyn handle for a READ position — `dyn_handle` first, then a `dyn_subst`
    /// alias (a read-only `input` dyn-array formal → caller net). WRITE paths call
    /// the plain `dyn_handle` (no alias) so a write to such a formal misses `symbols`
    /// and stays loud — the read-only asymmetry is exactly this call-site choice.
    pub(crate) fn dyn_handle_read(
        &self,
        u: &crate::lexscope::Use<'_>,
        at: ast::Span,
    ) -> Option<(u32, ir::NetKind)> {
        let name = u.spelling();
        // The `dyn_subst` ALIAS is checked FIRST: while an R2 body is being lowered, a
        // dyn-array formal must SHADOW any outer same-named net (a module-level `int
        // b[]`/`b[$]` sharing the formal's name must NOT win — that would read the
        // wrong array). Outside an R2 body `dyn_subst` is empty, so this is exactly
        // `dyn_handle` for every other read (byte-identical).
        if let Some(net) = self.dyn_subst_lookup(name) {
            if let Some(nv) = self.nets.get(net as usize) {
                return Some((net, nv.kind));
            }
        }
        self.dyn_handle(u, at)
    }

    /// V2A: allocate a fresh `DynArray` temp net MIRRORING the element type of
    /// `caller_net` (an existing dyn-array handle) — width/msb/lsb/sign + 2-state
    /// membership — so the whole-handle deep-copy (`handle_copy_stmts`) accepts it (its
    /// guard louds on any element-type mismatch) and `b[i]` reads coerce X/Z→0 for a
    /// 2-state element. Holds the pass-by-value copy of an `input` dyn-array TASK formal;
    /// no source text has the synthetic name (the body reads the formal, aliased to this net id
    /// via `dyn_subst`, and writes it by [`Self::dyn_snapshot_var`]).
    pub(crate) fn alloc_dyn_snapshot(&mut self, caller_net: u32) -> u32 {
        let (width, msb, lsb, signed) = {
            let nv = &self.nets[caller_net as usize];
            (nv.width, nv.msb, nv.lsb, nv.signed)
        };
        let two_state = self.two_state_heap_handles.contains(&caller_net);
        let snap = self.nets.len() as u32;
        self.add_net(
            &dyn_snapshot_name(snap),
            ir::NetVar {
                kind: ir::NetKind::DynArray,
                width,
                msb,
                lsb,
                signed,
                array_len: 0, // heap handle — elements live in the engine heap
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Reg, width.max(1)),
            },
        );
        if two_state {
            self.two_state_heap_handles.insert(snap);
        }
        snap
    }

    /// The snapshot `snap`, made in the current scope, as the variable of its formal.
    pub(crate) fn dyn_snapshot_var(&self, snap: u32) -> lexscope::FormalVar {
        self.formal_var(snap, &dyn_snapshot_name(snap))
    }

    /// R2: the caller's DynArray NetId for a dyn-array actual — a BARE single-seg
    /// Ident resolving to a `NetKind::DynArray` net whose element width matches the
    /// formal's. `None` (→ loud) for a select / queue / assoc / non-dyn / mismatched
    /// element (correct-or-loud: the alias only shares storage of the same shape).
    pub(crate) fn dyn_array_actual_net(&mut self, a: &ast::Expr, p: &ast::TfPort) -> Option<u32> {
        // §10.9.2: an EMPTY `'{}` actual — `run_scenario('{}, msg, exp)`, the standard
        // way to say "no key" for an optional dyn-array argument. A fresh DynArray net
        // that is never allocated IS the empty array (`size()` 0, `foreach` iterates
        // zero times), which is why the documented workaround — declaring a module-scope
        // `byte no_key [];` and passing that — already worked. This gives the pattern
        // the same net without the boilerplate, and needs no statements, so it is
        // available in EVERY calling context including a function-call expression.
        //
        // A NON-empty pattern needs its elements written at the call site and is hoisted
        // to a temp by `hoist_dyn_pattern_actuals` before lowering ever reaches here.
        // INPUT only (review F3). §13.5.2 requires an `output`/`inout` actual to be an
        // lvalue, which `'{}` is not — accepting it there silently discarded the
        // copy-out, and because one temp net is minted per CALL SITE, a call in a loop
        // then observed the PREVIOUS activation's write (`size=0,1,2`).
        if matches!(p.dir, ast::PortDir::Input)
            && matches!(&a.kind,
                ast::ExprKind::AssignPattern(parts) | ast::ExprKind::Concat { parts } if parts.is_empty())
        {
            let kind = self.shape_kind(
                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                &p.shape_param,
            );
            let (fw, _, _, fs) = self.range_to_dims(
                self.shape_kind(kind, &p.shape_param),
                p.dtype.range.as_ref(),
                self.shape_signed(p.dtype.signed, &p.shape_param),
            );
            return Some(self.fresh_dyn_temp(fw, fs));
        }
        let ast::ExprKind::Ident(path) = &a.kind else {
            return None;
        };
        if path.segments.len() != 1 {
            return None;
        }
        // Re-forwarding: while an R2 body is lowered, a dyn-array FORMAL name is a
        // `dyn_subst` alias to the caller's DynArray net (not a real net in `symbols`).
        // Consult it FIRST so `outer(input b[])` can pass `b` on to a nested
        // `inner(b)` (transitive read-only aliasing) — mirroring `dyn_handle_read`.
        // Outside an R2 body `dyn_subst` is empty ⇒ byte-identical to the plain lookup.
        let name = &path.segments[0].name;
        let net = self
            .dyn_subst_lookup(name)
            .or_else(|| self.lookup_net_scoped(&crate::lexscope::Use::of(&path.segments[0])))?;
        let (nw, ns) = {
            let nv = self.nets.get(net as usize)?;
            if nv.kind != ir::NetKind::DynArray {
                return None;
            }
            (nv.width, nv.signed)
        };
        let kind = self.shape_kind(
            p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
            &p.shape_param,
        );
        let (fw, _, _, fs) = self.range_to_dims(
            self.shape_kind(kind, &p.shape_param),
            p.dtype.range.as_ref(),
            self.shape_signed(p.dtype.signed, &p.shape_param),
        );
        // Element WIDTH *and* SIGNEDNESS must match: the alias reads the caller net's
        // own storage, so `b[i]` takes the CALLER's signedness — if that differs from
        // the formal's (`byte b[]` ← `byte unsigned a[]`), a signed element would read
        // as unsigned (0xFF → 255 vs the IEEE-correct -1). Loud on any mismatch rather
        // than silently read with the wrong sign (correct-or-loud).
        (nw == fw && ns == fs).then_some(net)
    }

    /// R2: is `s` a straight-line body (Null/Block/Blocking/Return) that never WRITES a
    /// dyn-array formal of `f`? Any control-flow statement, timing, or a dyn-formal
    /// element/whole write returns `false` → the function stays framed → loud.
    pub(crate) fn body_readonly_dyn_ok(&self, s: &ast::Stmt, f: &ast::FunctionDef) -> bool {
        use ast::Stmt as S;
        match s {
            S::Null(_) => true,
            S::Block { stmts, .. } => stmts.iter().all(|x| self.body_readonly_dyn_ok(x, f)),
            S::Return { .. } => true,
            S::Blocking {
                lhs, delay, event, ..
            } => delay.is_none() && event.is_none() && !self.lval_is_dyn_formal(lhs, f),
            _ => false,
        }
    }

    /// Is `net` (already resolved) a dyn handle? Whole-handle value surfaces
    /// (reads, whole assigns, event controls) are loud-rejected on these.
    pub(crate) fn is_dyn_handle_net(&self, net: u32) -> bool {
        matches!(
            self.nets.get(net as usize).map(|n| n.kind),
            Some(
                ir::NetKind::DynArray
                    | ir::NetKind::Queue
                    | ir::NetKind::Assoc
                    | ir::NetKind::AssocStr
            )
        )
    }

    /// Lower a dyn ELEMENT index. For a QUEUE the bare `$` substitutes
    /// `size(handle)-1` (IEEE §7.10.1: `q[$]` = the last element), scoped to
    /// THIS index by save/restore so nested selects bind `$` to their own
    /// queue. An assoc key is converted to the handle's declared key type
    /// (§5.2 row 20, `assoc_key.rs`); a handle with no typed key (`[time]`,
    /// `[string]`) lowers it plain.
    pub(crate) fn lower_dyn_index(
        &mut self,
        net: u32,
        kind: ir::NetKind,
        index: &ast::Expr,
    ) -> u32 {
        if kind == ir::NetKind::Assoc {
            let key = self.lower_index_expr(index);
            return self.assoc_key_convert(net, key);
        }
        if kind != ir::NetKind::Queue {
            return self.lower_index_expr(index);
        }
        let handle = self.push_expr(ir::Expr::Signal { net, word: None });
        let size = self.push_expr(ir::Expr::SysFunc {
            which: ir::SysFuncId::DynSize,
            args: vec![handle],
        });
        let one = self.const_u32_expr(1, 32);
        let last = self.push_expr(ir::Expr::Binary {
            op: ir::BinOp::Sub,
            lhs: size,
            rhs: one,
        });
        let saved = self.dollar_subst.replace(last);
        let idx = self.lower_index_expr(index);
        self.dollar_subst = saved;
        idx
    }

    /// Read-side `handle[idx]` interception — `None` for non-handles so the
    /// caller's array/packed/scalar logic runs unchanged.
    pub(crate) fn dyn_select_read(&mut self, base: &ast::Expr, index: &ast::Expr) -> Option<u32> {
        // T1: a routed string array maps its DECLARED index space onto the flat
        // container, so every full-index access goes through the one funnel — including
        // the 1-D case, which stays byte-identical on a plain `string s[N]` (`lo == 0`
        // and stride 1 emit neither a `Sub` nor a `Mul`). Tried first because a
        // multi-dim access nests (`s[i][j]`) and the Ident arm below cannot match it.
        if let Some((net, word)) = self.routed_string_elem(base, index) {
            return Some(self.push_expr(ir::Expr::Signal {
                net,
                word: Some(word),
            }));
        }
        let ast::ExprKind::Ident(p) = &base.kind else {
            return None;
        };
        if p.segments.len() != 1 {
            return None;
        }
        // R2: `dyn_handle_read` so `b[i]` on a read-only aliased input dyn-array formal
        // reads the caller's `dyn_heap[a]`.
        let (net, kind) =
            self.dyn_handle_read(&crate::lexscope::Use::of(&p.segments[0]), p.span)?;
        // A single index on a routed MULTI-dim array is a partial index; the flat
        // container would read the row number as an element number.
        self.reject_partial_md_string_index(net);
        let word = self.lower_dyn_index(net, kind, index);
        Some(self.push_expr(ir::Expr::Signal {
            net,
            word: Some(word),
        }))
    }

    /// The element (width, signed) of a dyn handle net, for sizing a `with`
    /// iterator's `item`.
    pub(crate) fn handle_elem_type(&self, net: u32) -> Option<(u32, bool)> {
        self.nets
            .get(net as usize)
            .map(|nv| (nv.width.max(1), nv.signed))
    }

    /// The dimension a `foreach` step call `a.first/next(idx, dim)` walks; the first one
    /// where the call has no tag.
    fn foreach_dim(&self, args: &[ast::Expr]) -> u32 {
        args.get(1)
            .and_then(|d| self.const_eval_in_scope(d))
            .map_or(1, |d| d.max(1) as u32)
    }

    /// One step of `foreach (pkg::A[k])` (IEEE 1800-2017 §12.7.3, A.6.8). The array is
    /// the package's own variable, whatever the scope of the loop calls `A`; the walk is
    /// the one a bare name gets for the same kind of storage.
    fn lower_pkg_foreach_step(
        &mut self,
        b: &mut ProcessBuilder,
        lhs: &ast::Lvalue,
        delay: Option<&ast::Delay>,
        recv: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> bool {
        // A package holds no string array and no dynamic storage, so a static array is
        // the only thing to walk.
        let net = self
            .pkg_scoped_var_net(recv)
            .filter(|&net| self.net_is_static_array(net));
        if let (Some(net), None) = (net, delay) {
            let dim = self.foreach_dim(args);
            return self.lower_fixed_foreach_step(b, lhs, net, method, &args[0], dim);
        }
        // One diagnostic for the loop, not one for each of its two steps.
        if method == "first" {
            self.error(
                MsgCode::ElabUnsupported,
                "`foreach (pkg::name[index])` needs `name` to be a fixed-size unpacked \
                 array declared in package `pkg`",
            );
        }
        true
    }

    /// `d = new[n] [(src)]`, `x = q.pop_*()`, and whole-handle copy
    /// `dst = src` — the BLOCKING-assign special forms (v5 ⑥ + §7.10 copy).
    /// True ⇒ fully lowered here.
    pub(crate) fn dyn_blocking_special(
        &mut self,
        b: &mut ProcessBuilder,
        lhs: &ast::Lvalue,
        delay: Option<&ast::Delay>,
        rhs: &ast::Expr,
    ) -> bool {
        match &rhs.kind {
            // §7.4.5/§10.9.2: a whole-value `'{e0,…}` (or `{e0,…}`, §10.10) assignment
            // to a queue / dynamic array — `exp = '{8'h0a, 8'h0b};`. This is the SAME
            // element list the DECLARATION initializer already accepts, expanded by the
            // same `dyn_decl_init_stmts`; only the statement spelling was missing, so
            // `byte e[] = '{…};` worked while `byte e[]; e = '{…};` was doubly loud.
            //
            // A queue is CLEARED first: `dyn_decl_init_stmts` push_backs, which appends,
            // and an assignment REPLACES. A dyn array needs no clear — its `new[N]`
            // reallocates. `'{}` is the empty list: `new[0]` / clear-only, which is
            // exactly "assign an empty value".
            ast::ExprKind::AssignPattern(_) | ast::ExprKind::Concat { .. } => {
                let ast::Lvalue::Ident(p) = lhs else {
                    return false;
                };
                if p.segments.len() != 1 {
                    return false;
                }
                let Some((net_of, kind @ (ir::NetKind::Queue | ir::NetKind::DynArray))) =
                    self.dyn_handle(&crate::lexscope::Use::of(&p.segments[0]), p.span)
                else {
                    return false; // not a dyn handle → the plain (packed/array) path
                };
                if delay.is_some() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a delayed whole-value pattern assignment to a dynamic-storage \
                         handle is outside the MVP",
                    );
                    return true;
                }
                let Some(elems) = dyn_pattern_elems(rhs) else {
                    return false;
                };
                let mut elems: Vec<ast::Expr> = elems.to_vec();
                let id = p.segments[0].clone();
                if kind == ir::NetKind::Queue {
                    // Review F7: the expansion CLEARS the queue first (an assignment
                    // replaces, and push_back appends), so an element that reads the
                    // TARGET — `q = '{q[0], 9}` / `q = '{q.size(), 9}` — would read the
                    // emptied queue and come back X / 0. Snapshot every element into a
                    // scalar temp BEFORE the clear, in source order, and push the temps.
                    // Only when the pattern actually names the target: an ordinary
                    // `q = '{1,2}` keeps its byte-identical two-statement expansion.
                    let target = id.name.clone();
                    if elems.iter().any(|e| !expr_no_ref(e, &target)) {
                        let ew = self.handle_elem_type(net_of).map_or(32, |(w, _)| w.max(1));
                        // ENG-1b: each snapshot takes the queue ELEMENT's type (a string
                        // queue's `'{q[0], "x"}` held "" in an integral temp).
                        let held = self.held_of_storage(net_of, true);
                        let mut snap: Vec<ast::Expr> = Vec::with_capacity(elems.len());
                        for e in &elems {
                            let t = match held {
                                h @ (Held::Real | Held::String) => {
                                    let name = format!("$ia_tmp${}", self.nets.len());
                                    self.add_typed_holder(&name, h).unwrap_or(POISON_NET)
                                }
                                // A local queue's element: never `NoHolder` / `Deferred`.
                                Held::Integral | Held::NoHolder(_) | Held::Deferred => {
                                    self.fresh_ia_tmp(ew)
                                }
                            };
                            let tid = self.bare_name_of_net(t).unwrap_or_default();
                            let tname = ast::Ident {
                                id: hdl_ast::UseId::FORGED,
                                name: tid,
                                span: e.span,
                            };
                            let cap = ast::Stmt::Blocking {
                                lhs: ast::Lvalue::Ident(ast::HierPath {
                                    segments: vec![tname.clone()],
                                    span: e.span,
                                }),
                                delay: None,
                                event: None,
                                rhs: e.clone(),
                                span: e.span,
                            };
                            self.lower_stmt(b, &cap);
                            snap.push(ast::Expr {
                                kind: ast::ExprKind::Ident(ast::HierPath {
                                    segments: vec![tname],
                                    span: e.span,
                                }),
                                span: e.span,
                            });
                        }
                        elems = snap;
                    }
                    let clear = ast::Stmt::UserTaskCall {
                        name: ast::HierPath {
                            segments: vec![
                                id.clone(),
                                ast::Ident {
                                    id: hdl_ast::UseId::FORGED,
                                    name: "delete".to_string(),
                                    span: id.span,
                                },
                            ],
                            span: id.span,
                        },
                        args: vec![],
                        span: rhs.span,
                    };
                    self.lower_stmt(b, &clear);
                }
                for st in &self.dyn_decl_init_stmts(&id, kind, &elems) {
                    self.lower_stmt(b, st);
                }
                true
            }
            // §7.5.1/§7.9/§7.10: whole-handle copy `dst = src` — VALUE
            // semantics (a DEEP copy: later writes to either side never show
            // through, iverilog-pinned for dyn/queue; assoc = hand-IEEE, no
            // oracle). Lowered as a no-op Display + `handle_copy_stmts`
            // marker (the timeformat pattern) — the engine deep-clones the
            // src heap object into dst.
            ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                let Some((src_net, src_kind)) =
                    self.dyn_handle(&crate::lexscope::Use::of(&p.segments[0]), p.span)
                else {
                    return false; // rhs is not a handle → the plain path
                };
                let dst = match lhs {
                    ast::Lvalue::Ident(dp) if dp.segments.len() == 1 => {
                        self.dyn_handle(&crate::lexscope::Use::of(&dp.segments[0]), dp.span)
                    }
                    _ => None,
                };
                let Some((dst_net, dst_kind)) = dst else {
                    // handle READ into a non-handle target (`x = q`) keeps its
                    // existing loud "no whole-value surface" on the plain path.
                    return false;
                };
                if delay.is_some() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a delayed whole-handle copy is outside the MVP",
                    );
                    return true;
                }
                if self.cur_defer.is_some() {
                    // The §16.4 push_stmt hook would capture the marker into
                    // defer_acts and try_defer would preempt the copy (the
                    // timeformat-Q1 pattern) — loud-reject the combination.
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a whole-handle copy as a deferred-assertion action is \
                         unsupported — call it as a plain statement",
                    );
                    return true;
                }
                if dst_kind != src_kind {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "whole-handle copy needs the SAME dynamic-storage kind \
                         on both sides (queue=queue, dynamic=dynamic, assoc=assoc)",
                    );
                    return true;
                }
                if dst_kind == ir::NetKind::Assoc && self.assoc_copy_refused(dst_net, src_net) {
                    return true;
                }
                // §7.6 assignment compatibility: equivalent ELEMENT types only
                // (a deep clone never coerces element values, so a differing
                // width/sign/2-state elem would silently carry wrong bits).
                let elem_ty = |el: &Self, net: u32| {
                    let nv = &el.nets[net as usize];
                    (
                        nv.width,
                        nv.signed,
                        el.two_state_heap_handles.contains(&net),
                    )
                };
                if elem_ty(self, dst_net) != elem_ty(self, src_net) {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "whole-handle copy needs matching element types on \
                         both sides (width/sign/state)",
                    );
                    return true;
                }
                if dst_net == src_net {
                    return true; // self-copy `q = q;` — a no-op
                }
                let sid = self.push_stmt(ir::Stmt::SysTask {
                    which: ir::SysTaskId::Display,
                    fmt: None,
                    args: Vec::new(),
                });
                self.handle_copy_stmts.insert(sid, (dst_net, src_net));
                b.push_stmt_id(sid);
                true
            }
            // §7.10.1 queue SLICE read `dst = src[a:b]` — a new queue holding
            // the in-range elements (hand-IEEE: Icarus parses this form but
            // silently ignores the bounds, so the pin is the LRM + the
            // vita-internal equivalence `q[a:b] ≡ element loop`). `$` in a
            // bound is the last index (the q[$] dollar_subst machinery).
            // Bounds are RUNTIME expressions, evaluated by the engine:
            // partial out-of-range clamps, reversed/fully-out/x-z ⇒ empty.
            ast::ExprKind::PartSelect { base, msb, lsb } => {
                let src = match &base.kind {
                    ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                        self.dyn_handle(&crate::lexscope::Use::of(&p.segments[0]), p.span)
                    }
                    _ => None,
                };
                let Some((src_net, ir::NetKind::Queue)) = src else {
                    return false; // not a queue slice → the plain path louds
                };
                let dst = match lhs {
                    ast::Lvalue::Ident(dp) if dp.segments.len() == 1 => {
                        self.dyn_handle(&crate::lexscope::Use::of(&dp.segments[0]), dp.span)
                    }
                    _ => None,
                };
                let Some((dst_net, ir::NetKind::Queue)) = dst else {
                    return false; // slice read into a non-queue → plain-path loud
                };
                if delay.is_some() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a delayed queue-slice assignment is outside the MVP",
                    );
                    return true;
                }
                if self.cur_defer.is_some() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a queue slice as a deferred-assertion action is \
                         unsupported — call it as a plain statement",
                    );
                    return true;
                }
                let elem_ty = |el: &Self, net: u32| {
                    let nv = &el.nets[net as usize];
                    (
                        nv.width,
                        nv.signed,
                        el.two_state_heap_handles.contains(&net),
                    )
                };
                if elem_ty(self, dst_net) != elem_ty(self, src_net) {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "queue slice needs matching element types on both sides \
                         (width/sign/state)",
                    );
                    return true;
                }
                let dst_h = self.push_expr(ir::Expr::Signal {
                    net: dst_net,
                    word: None,
                });
                let src_h = self.push_expr(ir::Expr::Signal {
                    net: src_net,
                    word: None,
                });
                // `$` inside a bound = src.size()-1 (the q[$] machinery).
                let a_eid = self.lower_dyn_index(src_net, ir::NetKind::Queue, msb);
                let b_eid = self.lower_dyn_index(src_net, ir::NetKind::Queue, lsb);
                let sid = self.push_stmt(ir::Stmt::SysTask {
                    which: ir::SysTaskId::Display,
                    fmt: None,
                    args: vec![dst_h, src_h, a_eid, b_eid],
                });
                self.queue_slice_stmts.insert(sid);
                b.push_stmt_id(sid);
                true
            }
            ast::ExprKind::New { size, src } => {
                // V2005 compat: a net actually named `new` → not the
                // allocation form; the plain path re-lowers it as a read.
                if self
                    .lookup_net_scoped(&crate::lexscope::Use::spelt("new"))
                    .is_some()
                {
                    return false;
                }
                let handle = match lhs {
                    ast::Lvalue::Ident(p) if p.segments.len() == 1 => {
                        self.dyn_handle(&crate::lexscope::Use::of(&p.segments[0]), p.span)
                    }
                    _ => None,
                };
                let Some((net, ir::NetKind::DynArray)) = handle else {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "`new[n]` assigns only to a dynamic-ARRAY handle (`integer d[]; d = new[n];`)",
                    );
                    return true;
                };
                // T1: a FIXED string array routed to the dyn representation is
                // fixed-SIZE storage that merely happens to be dyn-backed, so it is not
                // resizable — `string s[2]; s = new[5];` stays the honest reject it was
                // before the routing (iverilog does not accept it either; it crashes on
                // an internal assertion). Without this the routing would silently turn a
                // loud reject into a resize, which is a descent down the ladder.
                //
                // The pre-size the declaration itself synthesizes is exempt: it runs
                // inside the t0 var-init flush, which sets `lowering_decl_init` — user
                // code cannot reach that flush, so the exemption cannot be borrowed.
                if !self.lowering_decl_init && self.is_fixed_string_dyn(net) {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "`new[n]` resizes only a DYNAMIC array (`string s[];`); this name \
                         is a fixed-size string array and cannot be resized",
                    );
                    return true;
                }
                if delay.is_some() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a delayed `new[]` assignment is outside the MVP",
                    );
                    return true;
                }
                let h = self.push_expr(ir::Expr::Signal { net, word: None });
                let n_eid = self.lower_index_expr(size);
                let mut args = vec![h, n_eid];
                if let Some(s) = src {
                    let src_handle = match &s.kind {
                        ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                            self.dyn_handle(&crate::lexscope::Use::of(&p.segments[0]), p.span)
                        }
                        _ => None,
                    };
                    let Some((src_net, ir::NetKind::DynArray)) = src_handle else {
                        self.error(
                            MsgCode::ElabUnsupported,
                            "`new[n](src)` copy source must be a dynamic-array handle",
                        );
                        return true;
                    };
                    args.push(self.push_expr(ir::Expr::Signal {
                        net: src_net,
                        word: None,
                    }));
                }
                let sid = self.push_stmt(ir::Stmt::SysTask {
                    which: ir::SysTaskId::DynNew,
                    fmt: None,
                    args,
                });
                b.push_stmt_id(sid);
                true
            }
            // N7-REST B-CRV final: `r = obj.randomize() with {…};` — per-call inline
            // constraints. Handled before the plain Call arm.
            ast::ExprKind::RandomizeWith(rw) if rw.name.segments.len() == 2 => {
                self.try_emit_randomize(b, &rw.name, &rw.args, Some(&rw.constraints), Some(lhs))
            }
            // ⓑ-breadth (v17): `dst = src.find() with (pred)` — a queue-returning
            // locator. A reduction-with (`s = q.sum() with (…)`) is a SCALAR rhs →
            // fall through (return false) to the normal expr-rhs path.
            ast::ExprKind::ArrayMethodWith(amw) => {
                if matches!(
                    amw.method.name.as_str(),
                    "sum" | "product" | "and" | "or" | "xor"
                ) {
                    return false;
                }
                if amw.recv.segments.len() != 1 {
                    return false;
                }
                let Some((net, kind)) = self.dyn_handle(
                    &crate::lexscope::Use::of(&amw.recv.segments[0]),
                    amw.recv.span,
                ) else {
                    return false;
                };
                let method = amw.method.name.clone();
                self.lower_locator_special(b, lhs, delay, net, kind, &method, Some(amw))
            }
            // The step of `foreach (pkg::A[k])`: `__st = pkg::A.first/next(__foreach_k)`.
            ast::ExprKind::MethodCall { recv, method, args }
                if matches!(method.name.as_str(), "first" | "next")
                    && matches!(recv.kind, ast::ExprKind::PkgScoped { .. })
                    && args.first().is_some_and(is_foreach_index)
                    && is_foreach_status(lhs) =>
            {
                self.lower_pkg_foreach_step(b, lhs, delay, recv, &method.name, args)
            }
            ast::ExprKind::Call { name, args } if name.segments.len() == 2 => {
                let m = name.segments[1].name.as_str();
                // N7-REST: `r = obj.randomize();` — draw the rand fields and assign
                // the success result to `lhs`.
                if m == "randomize" && self.try_emit_randomize(b, name, args, None, Some(lhs)) {
                    return true;
                }
                // A2: fixed-size unpacked array `foreach`. The parser desugars
                // `foreach (a[i])` uniformly to `__st = a.first/next(__foreach_i)`;
                // a STATIC array has no dyn handle and no `.first/.next`, so walk a
                // plain index over the first dim `[lo, lo+size)` instead. Gated to
                // the synthetic `__foreach_*` index (the user surface stays
                // assoc-only). Must precede the `dyn_handle` early-return below.
                // A multi-dim `foreach (a[i,j])` desugars to `a.first/next(idx, DIM)`
                // (2-arg, the dimension tag); a single-index `foreach (a[i])` stays the
                // 1-arg form. Both walk a plain index over the named dimension's
                // declared bounds (a static array has no `.first/.next`). Gated to the
                // synthetic `__foreach_*` index. Multi-dim on a non-fixed array is loud
                // (only fixed-size unpacked arrays carry per-dimension bounds here).
                if matches!(m, "first" | "next")
                    && delay.is_none()
                    && args.first().is_some_and(is_foreach_index)
                {
                    // T1-1/2/3/5: a ROUTED fixed string array walks its DECLARED bounds,
                    // not the container's `0..size-1`. It is dyn-BACKED but fixed-SIZE
                    // storage with a real index space (`string s[1:3]` yields 1,2,3;
                    // `string s[3:1]` yields 3,2,1; `string s[2][2]` takes a dimension
                    // tag), which is exactly what `lower_fixed_foreach_step` walks — so
                    // it is dispatched by STORAGE CLASS here rather than by NetKind.
                    // Checked before both arms below because `dyn_handle_read` succeeds
                    // on it (it is a `DynArray` net) and `lookup_net_scoped` does not
                    // (it lives under a mangled name).
                    let routed = self
                        .dyn_handle_read(&crate::lexscope::Use::of(&name.segments[0]), name.span)
                        .map(|(n, _)| n)
                        .filter(|&n| self.is_fixed_string_dyn(n));
                    if let Some(arr) = routed {
                        let dim = self.foreach_dim(args);
                        return self.lower_fixed_foreach_step(b, lhs, arr, m, &args[0], dim);
                    }
                    if args.len() == 2 {
                        if let Some(arr) =
                            self.lookup_net_scoped(&crate::lexscope::Use::of(&name.segments[0]))
                        {
                            if self.net_is_static_array(arr) {
                                let dim = self.foreach_dim(args);
                                return self
                                    .lower_fixed_foreach_step(b, lhs, arr, m, &args[0], dim);
                            }
                        }
                        self.error(
                            MsgCode::ElabUnsupported,
                            "multi-dimension foreach is supported only on fixed-size unpacked arrays",
                        );
                        return true;
                    }
                    if args.len() == 1
                        && self
                            .dyn_handle_read(
                                &crate::lexscope::Use::of(&name.segments[0]),
                                name.span,
                            )
                            .is_none()
                    {
                        if let Some(arr) =
                            self.lookup_net_scoped(&crate::lexscope::Use::of(&name.segments[0]))
                        {
                            if self.net_is_static_array(arr) {
                                return self.lower_fixed_foreach_step(b, lhs, arr, m, &args[0], 1);
                            }
                        }
                    }
                }
                // §4.5.174: a `foreach` READS the array — resolve via `dyn_handle_read`
                // so a read-only `input` dyn-array FORMAL (a `dyn_subst` alias, not a real
                // net) routes through the same dense dyn/queue walk a module dyn-array uses.
                // The plain `dyn_handle` misses the alias → the desugared `b.first(__i)`
                // fell through to the generic method path → E3009 (inline static-task gap,
                // §4.5.170; the frame/automatic path already worked). `dyn_subst` is empty
                // outside an inline dyn-formal body ⇒ byte-identical for every other array.
                let Some((net, kind)) =
                    self.dyn_handle_read(&crate::lexscope::Use::of(&name.segments[0]), name.span)
                else {
                    return false;
                };
                // v6: iteration methods — `st = h.first(k);` (ref key arg).
                if matches!(m, "first" | "next" | "last" | "prev") {
                    return self.lower_iter_special(b, lhs, delay, net, kind, m, args);
                }
                // ⓑ-breadth (v17): no-predicate locators returning a queue
                // (`r = q.min();`). The find* family needs a `with` clause and so
                // arrives via the `ArrayMethodWith` arm, never as a plain Call.
                if matches!(m, "min" | "max" | "unique" | "unique_index") && args.is_empty() {
                    return self.lower_locator_special(b, lhs, delay, net, kind, m, None);
                }
                if m != "pop_back" && m != "pop_front" {
                    return false; // size()/exists() etc. ride the normal expr path
                }
                if kind != ir::NetKind::Queue {
                    return false; // normal expr path louds the kind mismatch
                }
                if delay.is_some() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a delayed queue-pop assignment is outside the MVP",
                    );
                    return true;
                }
                if !args.is_empty() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "pop_back()/pop_front() take no arguments",
                    );
                    return true;
                }
                let handle = self.push_expr(ir::Expr::Signal { net, word: None });
                let pop = self.push_expr(ir::Expr::SysFunc {
                    which: if m == "pop_front" {
                        ir::SysFuncId::QPopFront
                    } else {
                        ir::SysFuncId::QPopBack
                    },
                    args: vec![handle],
                });
                let lv = self.lower_lvalue(lhs);
                self.check_lvalue_kind(&lv, true);
                let sid = self.push_stmt(ir::Stmt::BlockingAssign { lhs: lv, rhs: pop });
                b.push_stmt_id(sid);
                true
            }
            _ => false,
        }
    }
}
