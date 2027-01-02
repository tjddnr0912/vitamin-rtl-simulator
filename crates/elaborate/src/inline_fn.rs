//! inline function expansion — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// What an inlined function body may write, and at what shape: `dims` is the declared
/// width/sign of each local (absent for `string`/`class`/`event`, which must NOT be
/// bit-resized), `writable` is every name the body OWNS — its formals, its locals and
/// its own name. The two answer different questions and only `writable` is an
/// ownership claim, which is why absence from `dims` cannot stand in for it.
pub(crate) struct InlineScope<'a> {
    pub dims: &'a BTreeMap<String, (u32, bool)>,
    pub writable: &'a std::collections::BTreeSet<String>,
    /// Every target this body writes whose declared type is NOT a bit vector — a
    /// `real`/`realtime` local, and the function's own name when the RETURN is
    /// `real`/`realtime`. Such a target is not a §11.6.1 width context at all
    /// (§11.8.1: the integral rhs is self-determined and its RESULT converts), so
    /// `lower_inline_assign_rhs` must not open one: `function real rmul; rmul =
    /// a8 * b8;` with `a8 = b8 = 8'hFF` is `1.000000` in both oracles — the
    /// product folded at 8 bits, THEN converted — and `65025.000000` if the
    /// declared width is taken as a context. `dims` cannot answer this: a real
    /// local IS in it (it carries a width for `resize_inline_assign`, which
    /// stands down on a real rhs of its own accord), and `string`/handle targets
    /// are the ones `dims` omits.
    pub non_bv: &'a std::collections::BTreeSet<String>,
    /// Every body/block local in `dims` whose declared kind is 2-state (`bit`,
    /// `byte`, `shortint`, `int`, `longint`, IEEE §6.11.1). The frame path's local
    /// is a net whose store drops x/z; the inline fold has no net, so
    /// `fold_straight_line` applies the store rule itself for these targets.
    /// Measured: `bit [7:0] b; b = x; f = b;` with `x = 8'bx0000111` returned `X7`
    /// where both oracles give `07`.
    pub two_state: &'a std::collections::BTreeSet<String>,
    /// Set by the `writable` refusal so the caller's generic "control flow" message
    /// does not overwrite a reason that was already given.
    ///
    /// ⚠️ It is a FLAG and not `self.error_count`, which is what this was first. A
    /// global counter answers "did anything error since the fold began", and review
    /// measured that swallowing: a nested callee's own refusal, a package-scoped
    /// callee's, and an `E3010 undeclared name` that has nothing to do with functions
    /// all suppressed the caller's reason. The question here is only ever "did THIS
    /// fold refuse for a reason it stated".
    pub named_a_reason: std::cell::Cell<bool>,
    /// The return variable's folded range, for a select write of it
    /// (`inline_ret_select.rs`); `None` where such a write is refused.
    pub ret_sel: Option<inline_ret_select::RetSelGeom>,
    /// The body writes a select of its return variable, so every value it
    /// assigns must be repeatable (`inline_ret_select.rs`).
    pub sel_body: bool,
}

/// A function's declared RETURN bit-vector width. `None` = a `real`/`realtime`
/// return (handled by the caller: NOT a bit-width context) OR an unfoldable
/// (param-width) integral return (the caller treats that as unknown-width ⇒ route).
pub(crate) fn ast_func_return_width(f: &ast::FunctionDef) -> Option<u32> {
    match f.ret_type {
        ast::ParamType::Integer => Some(32),
        ast::ParamType::Time => Some(64),
        ast::ParamType::Real | ast::ParamType::Realtime => None,
        ast::ParamType::Implicit => {
            ast_kind_range_width(ast::NetVarKind::Reg, f.dtype.range.as_ref())
        }
    }
}

/// Does a STATIC function's inline lowering miscompute a widening context-sensitive
/// assignment? If so `build_frame_set` routes it to the correct frame path (㊁).
/// `func_widths` maps a callee name to its return width (a call operand's self-width).
pub(crate) fn body_needs_context_width(
    f: &ast::FunctionDef,
    func_widths: &lexscope::RtnSpelledMap<u32>,
) -> bool {
    let mut widths: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut unknown_bv: std::collections::HashSet<String> = std::collections::HashSet::new();
    // A bit-vector target with a foldable width → `widths` (precise check); with an
    // unfoldable (param-width) width → `unknown_bv` (fail-closed route). A non-bit-
    // vector (`real`/`string`/handle) target is in NEITHER set (never routed on).
    let mut classify = |name: &str, kind: ast::NetVarKind, range: Option<&ast::Range>| {
        if !ast_kind_is_bit_vector(kind) {
            return;
        }
        match ast_kind_range_width(kind, range) {
            Some(w) => {
                widths.insert(name.to_string(), w);
            }
            None => {
                unknown_bv.insert(name.to_string());
            }
        }
    };
    for p in &f.ports {
        classify(
            &p.name.name,
            p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
            p.dtype.range.as_ref(),
        );
    }
    let mut decls = f.body_decls.clone();
    collect_block_local_decls(&f.body, &mut decls);
    for d in &decls {
        for n in &d.names {
            classify(&n.name.name, d.dtype.net(), d.dtype.range.as_ref());
        }
    }
    // The return var: `real`/`realtime` is not a bit-width context (skip); an integral
    // return with a foldable width → `widths`, an unfoldable (param-width) one →
    // `unknown_bv` (fail-closed).
    match f.ret_type {
        ast::ParamType::Real | ast::ParamType::Realtime => {}
        _ => match ast_func_return_width(f) {
            Some(w) => {
                widths.insert(f.name.name.clone(), w);
            }
            None => {
                unknown_bv.insert(f.name.name.clone());
            }
        },
    }
    assign_needs_context_width(&f.body, &widths, &unknown_bv, func_widths)
}

impl Elaborator<'_> {
    /// The declared return `(width, signed)` of a const function, or None if the
    /// return type is outside the integer domain (real/realtime/string).
    pub(crate) fn const_fn_ret_wsign(&self, f: &ast::FunctionDef) -> Option<(u32, bool)> {
        if f.ret_string || matches!(f.ret_type, ast::ParamType::Real | ast::ParamType::Realtime) {
            return None;
        }
        if let Some(r) = &f.dtype.range {
            let rf = self.range_facts(r).ok()?;
            return Some((
                hdl_ast::range_rules::Lane::FnReturn.count_u32(rf.msb, rf.lsb)?,
                f.dtype.signed,
            ));
        }
        match f.ret_type {
            ast::ParamType::Integer => Some((32, true)), // `int`/`integer` are 32-bit signed
            ast::ParamType::Time => Some((64, false)),
            ast::ParamType::Implicit => Some((1, false)), // a bare `function f;` is 1-bit
            _ => None,
        }
    }

    pub(crate) fn inline_function(&mut self, name: &ast::HierPath, args: &[ast::Expr]) -> u32 {
        // v5 ⑥: `handle.method(args)` — a 2-segment call whose head is a dyn
        // handle is a METHOD, not a hierarchical call.
        if name.segments.len() == 2 {
            // §25.5/§3.13: `w.mp(…)` where `mp` is a MODPORT of the interface `w`
            // instantiates. Detection first, ahead of every receiver arm below: an
            // interface instance is none of them, and the name must not reach the
            // imported-routine table that answered it with a value (census p22_b).
            if self.modport_call_refused(name) {
                return self.placeholder_expr();
            }
            // N5: covergroup method in expression position (`c.get_coverage()`).
            if self.cover_inst(&name.segments[0].name).is_some() {
                return self
                    .synth_cover_method_expr(&name.segments[0].name, &name.segments[1].name);
            }
            // R2: `dyn_handle_read` so a read-only `input` dyn-array formal (aliased
            // to the caller net via `dyn_subst`) resolves `b.size()` / `b.num()`.
            if let Some((net, kind)) =
                self.dyn_handle_read(&crate::lexscope::Use::of(&name.segments[0]), name.span)
            {
                return self.lower_dyn_method_expr(net, kind, &name.segments[1].name, args);
            }
            // V34-4: the BARE (`with`-less) §7.12.3 reductions on a fixed-size
            // unpacked array. Checked ONLY for those five method names, so every
            // other `a.f()` keeps whatever diagnostic it had — the pre-slice one
            // for `a.sum()` was "unsupported hierarchical function call `a.sum`",
            // which names the wrong thing entirely (`a` is an array, not an
            // instance path). A non-array receiver falls through untouched.
            if matches!(
                name.segments[1].name.as_str(),
                "sum" | "product" | "and" | "or" | "xor"
            ) {
                match self
                    .static_array_recv(&crate::lexscope::Use::of(&name.segments[0]), name.span)
                {
                    StaticArrayRecv::Integral(net, _) => {
                        return self.lower_static_array_reduction(
                            net,
                            &name.segments[1].name,
                            args,
                        );
                    }
                    StaticArrayRecv::Unsupported(msg) => {
                        self.error(MsgCode::ElabUnsupported, msg);
                        return self.placeholder_expr();
                    }
                    StaticArrayRecv::No => {}
                }
            }
            // v7 P2-C: string methods. A frame-local string slot is also a
            // `NetKind::String` net now (round-14 V1); its receiver handle reads via
            // the engine's frame-aware `str_bytes` (mirrors `read_net`), so this
            // dispatch is correct for both module-scope and frame-local strings.
            if let Some(net) = self.string_handle(&name.segments[0].name, name.span) {
                return self.lower_string_method_expr(net, &name.segments[1].name, args);
            }
            // §2 🆕 O: the receiver binds a `string` CONSTANT (`bare_ident_route`'s
            // `Str` route) — `localparam string V = "ab"`, whether or not it shadows a
            // `string V` net. `lower_string_method_expr_handle` already documents "or a
            // literal string `Const`" as one of its handle shapes, so the method reads
            // the constant the whole-name `%s` in the same `$display` already prints.
            // Strictly additive: the only names this arm answers for are the ones the
            // `string_handle` walk above cannot reach, and they were a silent-wrong
            // (the shadowed spelling answered the OUTER net's `L=5` for `L=2`) or a
            // false loud (the unshadowed one reported an "unsupported hierarchical
            // function call `S.len`" where both oracles print 2).
            if matches!(
                self.bare_ident_route(&crate::lexscope::Use::of(&name.segments[0]), name.span),
                BareIdentRoute::Str(_)
            ) {
                let base = ast::Expr {
                    kind: ast::ExprKind::Ident(ast::HierPath {
                        segments: vec![name.segments[0].clone()],
                        span: name.segments[0].span,
                    }),
                    span: name.segments[0].span,
                };
                let h = self.lower_expr(&base);
                if self.handle_is_str_readable(h) {
                    return self.lower_string_method_expr_handle(h, &name.segments[1].name, args);
                }
            }
            // G1: a string method on a string-domain FORMAL / inline LOCAL. A frame
            // string formal is a 1-bit wire slot and an inline string local is a subst
            // value — neither is a bare `NetKind::String` net, so `string_handle` above
            // misses them and the call would fall to the misleading "hierarchical
            // function call (deferred)" error. But the receiver IS string-domain
            // (`expr_is_string_ast`), and when its lowered handle is byte-readable
            // (frame-slot `Signal` / literal `Const`, exactly what `string_index_read`
            // routes `s[i]` through), dispatch the method on it — `.len()`, `.getc()`,
            // `.atoi()`, … all read via the engine's `handle_str_bytes`.
            {
                let base = ast::Expr {
                    kind: ast::ExprKind::Ident(ast::HierPath {
                        segments: vec![name.segments[0].clone()],
                        span: name.segments[0].span,
                    }),
                    span: name.segments[0].span,
                };
                if self.expr_is_string_ast(&base) {
                    let h = self.lower_expr(&base);
                    if self.handle_is_str_readable(h) {
                        return self.lower_string_method_expr_handle(
                            h,
                            &name.segments[1].name,
                            args,
                        );
                    }
                }
            }
            // IEEE §26.3 (round-7): a package-scoped function call `pkg::name(args)`.
            // Reached only when the head is not a handle / cover / class object above
            // (the object-method and package-scope namespaces are disjoint here), and
            // the head names a known package. Resolve the callee in that package.
            if self.pkg_funcs.contains_key(&name.segments[0].name) {
                let pkg = name.segments[0].name.clone();
                let fname = name.segments[1].name.clone();
                return self.inline_pkg_function(&pkg, &fname, args);
            }
            // §2 🆕 O: every method receiver above declined, and the head binds a
            // CONSTANT that shadows a net of the same name — the call is a method on a
            // constant, which neither oracle accepts (iverilog "Object top.g.V has no
            // method size(...)", verilator "Member call on object 'VARREF 'V''").
            // Named here instead of falling through to "unsupported hierarchical
            // function call `V.size`", which describes an instance path that does not
            // exist. Gated on the SHADOW, so a constant with no same-named net keeps
            // its old diagnostic byte-identically.
            if self.bare_const_shadows_net(&name.segments[0].name, name.span) {
                let recv = name.segments[0].name.clone();
                self.error_const_shadows_net(&recv, "a constant has no method of that name");
                return self.placeholder_expr();
            }
        }
        if name.segments.len() >= 2 {
            // Family D (r17): DEFER a hierarchical function call `u1.f(x)`. The callee
            // lives in a child instance not yet elaborated at pass 7 (its FuncId does not
            // exist yet), so — mirroring the hier-NET read defer (`DeferredHier`) — lower
            // the args in the CALLER scope now and patch the placeholder
            // `Expr::Call{func:POISON_FID}` to the callee's per-instance FuncId in
            // `resolve_deferred_hier_call` after every instance exists. A target that is
            // not a HIER-CALLABLE framed function (see `reserve_frame_func`) resolves to
            // no `hier_funcs` entry → loud there (correct-or-loud). Args lower
            // positionally; a `.named(v)` actual can't be reordered without the callee's
            // formals here, so it falls through to the loud reject below.
            if args
                .iter()
                .all(|a| !matches!(a.kind, ast::ExprKind::NamedArg { .. }))
            {
                let arg_ids: Vec<u32> = args.iter().map(|a| self.lower_expr(a)).collect();
                let argc = arg_ids.len();
                let eid = self.push_expr(ir::Expr::Call {
                    func: POISON_FID,
                    args: arg_ids,
                });
                self.record_hier_call_shape(eid, name);
                self.deferred_hier_calls.push(DeferredHierCall {
                    eid,
                    prefix: self.lex.scope_carry(),
                    path: name.segments.iter().map(|s| s.name.clone()).collect(),
                    argc,
                    span: name.span,
                });
                return eid;
            }
            self.error(
                MsgCode::ElabUnsupported,
                "hierarchical function call with named arguments (deferred)",
            );
            return self.placeholder_expr();
        }
        if name.segments.is_empty() {
            self.error(MsgCode::ElabUnsupported, "empty function call name");
            return self.placeholder_expr();
        }
        let bare = name.segments[0].name.clone();
        // Inside a package routine's body a bare callee names that package's own
        // sibling (`pkg::n`) when there is one — see `resolve_rtn_key`.
        let fname = self.resolve_rtn_key(&bare);

        // Clone the def out of the table so we can mutate `self` while lowering.
        let func = match self
            .func_table
            .get(&fname)
            .map(crate::lexscope::RtnEntry::filed)
        {
            Some(f) => f.clone(),
            None => {
                self.error(
                    MsgCode::ElabUnresolvedName,
                    &format!("call to undeclared function `{bare}`"),
                );
                return self.placeholder_expr();
            }
        };

        // G10: reorder named args (`.formal(v)` / `.formal()`) to positional using the
        // callee's formals (if any named arg is present), so the frame and inline paths
        // below both see a plain positional list.
        let reordered_args;
        let args: &[ast::Expr] = if args
            .iter()
            .any(|a| matches!(a.kind, ast::ExprKind::NamedArg { .. }))
        {
            match self.resolve_named_args(&bare, Some(&fname), &func.ports, args) {
                Some(v) => {
                    reordered_args = v;
                    &reordered_args
                }
                None => return self.placeholder_expr(),
            }
        } else {
            args
        };

        // R4: a `string` return type (IEEE §6.16) is materialized through the FRAME
        // path — a `NetKind::String` return slot the body writes (`return $sformatf(...)`
        // renders via the engine's `frame_rhs_value`) and `run_frame_call` copies out as
        // a string Value; the call reads as a string operand (`ir_expr_is_string`).
        // `build_frame_set` forces every string-returning function into the frame set, so
        // `frame_idx` is populated below. A missing `fid` (defensive) stays loud.
        if func.ret_string {
            if let Some(&fid) = self.frame_idx.get(&fname) {
                return self.emit_frame_call(fid, &func, args);
            }
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "function `{fname}`: a `string` return type is not yet supported \
                     (return the text via a `string` output/ref formal instead)",
                    fname = scope_out(lexscope::rtn_show(&fname))
                ),
            );
            return self.placeholder_expr();
        }
        // B1 frame-call: a function in the frame set (automatic OR on a recursion
        // cycle) is LOWERED to the func arena (reserved in step 6.5), not inlined.
        // Emit an `Expr::Call` to its FuncId — the args are lowered in the CALLER
        // scope (they read caller nets / outer subst, never the callee formals).
        if let Some(&fid) = self.frame_idx.get(&fname) {
            return self.emit_frame_call(fid, &func, args);
        }
        // A non-framed recursive function reaching here means the recursion cycle
        // was missed by `build_frame_set` (it should have been framed) — the inline
        // path's `inline_stack` guard still catches it loud (in `inline_resolved_func`).
        //
        // ⭐ The package this function was DECLARED in travels with it. IEEE §26.3 says
        // a routine's body resolves in its declaring scope, and `resolve_rtn_key` is
        // how vita spells that — but only the FRAME path ever pushed `cur_rtn_pkg`, so
        // a STATIC package function could not see its own sibling: `import p::gmul;`
        // made `gmul`'s body's call to `xtime` an undeclared-function error, while
        // spelling the same function `automatic` worked, and so did importing `xtime`
        // as well (which is the caller's business, not the callee's).
        // R2 intermediate: everything above returned on a FRAME route (and recorded
        // itself inside the emitter); reaching here is the INLINE decision, so this is
        // the one place that has to say so. A hierarchical `u1.f(x)` returned much
        // earlier and is uncounted by design — its target is not bound until the
        // deferred-hier resolve, after this pass.
        // The resolved definition is in hand, so its own name span is the
        // declaration site — the same span the seed resolves.
        let decl = self.decl_loc(func.name.span);
        self.note_subroutine_route(&fname, false, false, decl);
        let pk = self.rtn_key_pkg(&fname);
        self.inline_resolved_func_in_pkg(&fname, &func, args, pk)
    }

    /// Inline an ALREADY-RESOLVED function definition as a straight-line fold, formals
    /// bound to actuals. Does NOT consult the frame set — the caller decides frame vs
    /// inline. The `inline_stack` guard still catches any missed recursion cycle loud.
    ///
    /// `pkg` is the callee's DECLARING PACKAGE, so its body resolves bare sibling calls
    /// the way IEEE §26.3 requires.
    ///
    /// ⚠️ The package is pushed around the BODY reduction ONLY, never around the
    /// ACTUAL-argument lowering above it. The actuals belong to the CALLER's scope: a
    /// module that declares its own `xtime` and writes `gmul(xtime(3))` must get the
    /// module's, and pushing earlier would silently hand it the package's.
    pub(crate) fn inline_resolved_func_in_pkg(
        &mut self,
        key: &RtnKey,
        func: &ast::FunctionDef,
        args: &[ast::Expr],
        pkg: Option<String>,
    ) -> u32 {
        let fname = func.name.name.clone();
        if self.inline_stack.iter().any(|n| n.matches_spelling(&fname)) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "recursive function `{fname}` (frame-call deferred; cycle: {} -> {fname})",
                    self.inline_stack
                        .iter()
                        .map(InlineEntry::shown)
                        .collect::<Vec<_>>()
                        .join(" -> ")
                ),
            );
            return self.placeholder_expr();
        }
        // Functions take INPUT formals only; an output/inout formal is illegal.
        if func
            .ports
            .iter()
            .any(|p| !matches!(p.dir, ast::PortDir::Input))
        {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("function `{fname}` has output/inout formal (illegal)"),
            );
            return self.placeholder_expr();
        }
        let inputs: &[ast::TfPort] = &func.ports;
        let Some(eff_args) = self.fill_default_args(&fname, Some(key), inputs, args) else {
            return self.placeholder_expr();
        };

        // (1) Lower each ACTUAL arg in the CALLER scope (a filled default: at the routine's home)
        //     FIRST (before pushing the substitution frame) so args see the caller's
        //     nets and any OUTER substitution (nested inlining), never the function's
        //     own formals. §11.6: an arg is in the context of its FORMAL's width, so a
        //     fill grows to that width (non-fill ⇒ byte-identical via lower_expr).
        let mut actual_ids: Vec<u32> = Vec::with_capacity(eff_args.len());
        let mut dyn_binds: Vec<(String, u32)> = Vec::new();
        let hdr_win = self.decl_win(pkg.as_deref(), &func.name.name, decl_scope::RtnKind::Func);
        // The (width, signedness) of each formal ; of a dynamic array none is asked (it is an alias).
        let mut formal_dims: Vec<(u32, bool)> = vec![(0, false); inputs.len()];
        for (i, &a) in eff_args.iter().enumerate() {
            let p = &inputs[i];
            // R2: a read-only `input` dyn-array formal ALIASES the caller's DynArray
            // net (no value copy) so `b.size()`/`b[i]` read the caller's heap. The
            // alias rides `dyn_subst` (read-only); the actual_id slot is a placeholder
            // (never read — `b` is only used via the dyn read paths). A non-bare /
            // mismatched actual is loud (correct-or-loud).
            if self.is_input_dyn_array_formal(p) {
                match self.dyn_array_actual_net(key, a, p) {
                    Some(net) => dyn_binds.push((p.name.name.clone(), net)),
                    None => self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "function `{fname}`: dynamic-array formal `{}` needs a bare \
                             matching dynamic-array actual",
                            p.name.name
                        ),
                    ),
                }
                actual_ids.push(self.placeholder_expr());
                continue;
            }
            let kind = self.shape_kind(
                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                &p.shape_param,
            );
            // The formal's range is the callee's own text (`decl_scope.rs`), looked up where it is
            // declared ; the actual itself stays the caller's.
            let armed = self.decl_enter(&hdr_win, true);
            formal_dims[i] = self.formal_dims_at(key, p);
            self.decl_exit(armed);
            let (w, _) = formal_dims[i];
            // §13.5.3 / §11.6.1: the actual is ASSIGNED to the formal, so the formal's
            // declared width is the actual's context — the same opt-in a body
            // assignment takes (§4.5.491), with the same real-target / real-operand
            // guards. `lower_ctx_or_plain` alone took the context walk only for a
            // fill, so `idw(u8 * b8)` into `input [31:0]` folded the product at 8 bits
            // (`00000009` for both oracles' `0000f609`) while the `automatic` twin,
            // whose formal is a net the engine sizes against, was right. A default
            // actual of a PACKAGE routine is lowered in the package's scope
            // (§13.5.4, `with_default_arg_scope`).
            let id =
                self.with_default_arg_scope(&fname, key, decl_scope::RtnKind::Func, p, a, |s| {
                    s.lower_inline_assign_rhs(a, w, ast_kind_is_bit_vector(kind))
                });
            actual_ids.push(id);
        }

        // (2) Reduce the straight-line body → an ExprId, formals bound to actuals. The
        //     R2 dyn aliases are pushed for the body's read paths and popped after.
        let has_dyn = !dyn_binds.is_empty();
        let dyn_nets: Vec<u32> = dyn_binds.iter().map(|&(_, n)| n).collect();
        let outer_dyn = std::mem::replace(&mut self.dyn_subst, lexscope::NameStack::fr_new());
        self.dyn_subst.fr_bind_all(dyn_binds);
        self.inline_stack.push(InlineEntry::Text(fname));
        let in_pkg = pkg.is_some();
        if let Some(p) = pkg {
            let declared = pkg_body_scope::rtn_declared_names(
                &func.ports,
                &func.body_decls,
                &func.body_enums,
                &func.body,
                Some(&func.name.name),
            );
            self.push_rtn_pkg_scope(p, &func.name.name, decl_scope::RtnKind::Func, declared);
        }
        // ENG-2 (`read_set.rs`): the reduced body is marked — an `@*` reads the call's
        // arguments, not the body (§9.4.2.2) — and the arguments are recorded against the
        // result, read even where the body ignores its formal.
        let result = self.with_read_mark(read_set::MARK_FN_INLINE, |s| {
            s.reduce_function_body(
                func,
                key,
                (inputs, &formal_dims),
                &actual_ids,
                &eff_args,
                &hdr_win,
            )
        });
        self.rs
            .inline_args
            .entry(result)
            .or_default()
            .extend(actual_ids.iter().copied());
        if !dyn_nets.is_empty() {
            // An aliased dynamic-array actual has no expression of its own (its slot is a
            // placeholder): the net is the argument read, under the call's own mark.
            let mark = self.rs.cur;
            self.rs
                .inline_arg_nets
                .entry(result)
                .or_default()
                .extend(dyn_nets.into_iter().map(|n| (mark, n)));
        }
        if in_pkg {
            self.pop_rtn_pkg_scope();
        }
        self.inline_stack.pop();
        self.dyn_subst = outer_dyn;
        // R2 / §6.11.3: a 2-state return (`int`/`byte`/`bit`/…) must coerce X/Z→0. The
        // frame RETURN SLOT does this, but the R2 carve-out forced this (`ret_two_state`)
        // function onto the INLINE path, which has no slot — so a 4-state-element read
        // (`return b[i]` on `logic b[]`) or an OOB read would leak X/Z. Coerce the folded
        // return value here. GATED on an R2 call (`n_dyn > 0`), so every non-R2 inline
        // function stays byte-identical (they were the only `ret_two_state` inline path).
        // ⚠️ This coercion is NOT the target-vs-operand-width asymmetry the formal
        // bind and `lower_prim_cast` carry, and must not be "fixed" the same way:
        // there is no resize in front of it, so `rw` is doing the WIDENING as well as
        // the coercion. `coerce_two_state` reads bit `i` of a narrower `result` out of
        // range, which is X, which `=== 1'b1` turns into 0 — i.e. the declared return
        // width here zero-extends, and narrowing it to the folded body's own width
        // would change the VALUE, not just the cost.
        if has_dyn && func.ret_two_state {
            let rw = ast_func_return_width(func).unwrap_or(32).max(1);
            self.coerce_two_state(result, rw)
        } else {
            result
        }
    }

    /// IEEE §26.3 (round-7): resolve + frame-lower a package-scoped function call
    /// `pkg::name(args)`. Supported only for a SELF-CONTAINED, straight-line function
    /// — one whose body has no control flow and references only its own formals /
    /// locals (plus literals, operators, `$sys` calls, and unambiguous package-scoped
    /// `pkg::CONST` reads). Such a function computes purely from its actuals, so lowering
    /// it in the CALLER's module scope can never mis-resolve a bare name or collide with
    /// a module net (provably correct-or-loud, whether or not the package is imported).
    /// It is routed through the FRAME path (not the inline fold) so the return
    /// expression gets its IEEE §11.6.1 assignment-context width — byte-for-byte the same
    /// result as calling the function by its bare imported name. A stateful /
    /// control-flow / externally-referencing package function is loud: the workaround is
    /// to `import pkg::*` and call by the bare name (which brings the whole package scope
    /// into the module, so the ordinary inline / frame path resolves the body).
    pub(crate) fn inline_pkg_function(&mut self, pkg: &str, name: &str, args: &[ast::Expr]) -> u32 {
        let func = match self.pkg_funcs.get(pkg).and_then(|m| m.get(name)) {
            Some(f) => f.clone(),
            None => {
                self.error(
                    MsgCode::ElabUnresolvedName,
                    &format!("package `{pkg}` has no function `{name}`"),
                );
                return self.placeholder_expr();
            }
        };
        // G4: same loud guard as the module-function path (`inline_function`) — a
        // `string` return needs frame heap String-slot storage the engine does not yet
        // provide (a frame return slot is a bit-vector; a String return reads back empty
        // = silent-wrong). Reject the CALL rather than silently return an empty string.
        if func.ret_string {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "function `{pkg}::{name}`: a `string` return type is not yet supported \
                     (return the text via a `string` output/ref formal instead)"
                ),
            );
            return self.placeholder_expr();
        }
        // Round-9 PKG2: same-package constants (enum labels + localparams) are
        // readable in the body — the frame-body lowering injects them under the
        // `$func$pkg::name` scope. `pkg_consts[pkg]` already holds params +
        // localparams + enum labels (see `elaborate_package`).
        let (pkg_const_names, pkg_var_names) = self.pkg_scope_names(pkg);
        // Same-package ROUTINES the body may call. The body is lowered with its own
        // package pushed (`resolve_rtn_key`), so a nested call resolves to the
        // package's sibling — which is why a call is no longer disqualifying.
        let pkg_rtn_names: std::collections::BTreeSet<String> = self
            .pkg_funcs
            .get(pkg)
            .map(|m| m.keys().cloned().collect::<std::collections::BTreeSet<_>>())
            .unwrap_or_default()
            .union(
                &self
                    .pkg_tasks
                    .get(pkg)
                    .map(|m| m.keys().cloned().collect::<std::collections::BTreeSet<_>>())
                    .unwrap_or_default(),
            )
            .cloned()
            .collect();
        self.dual_seen(
            crate::DualQ::B15PkgFunc,
            || (),
            |_| crate::lexscope::BodyDecls::of_function(&func).flat_exact_routine(),
        );
        if !pkg_func_self_contained(&func, &pkg_const_names, &pkg_var_names, &pkg_rtn_names) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "package-scoped call `{pkg}::{name}(...)` needs a body that references \
                     only its own formals/locals, same-package constants, variables and \
                     subroutines — this one names something else (a name the package does \
                     not declare, or a construct outside the subset); `import {pkg}::*` and \
                     call `{name}` by its bare name instead",
                ),
            );
            return self.placeholder_expr();
        }
        // The body may call same-package siblings, so those must be reachable under
        // their scoped keys before it is lowered — the same injection an explicit
        // `import pkg::f;` performs. A sibling that is not itself free-name closed is
        // REFUSED there (it would bind its free name to a caller net); say so, rather
        // than letting the call site report a bare "undeclared function".
        let refused = self.inject_pkg_callees(pkg, name);
        if let Some(bad) = refused.first() {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "package-scoped call `{pkg}::{name}(...)` reaches `{pkg}::{bad}`, whose \
                     body names something outside its own formals/locals, same-package \
                     constants, variables and subroutines — lowering it here would \
                     resolve that name in the CALLING module; `import {pkg}::*` and call \
                     `{name}` by its bare name instead"
                ),
            );
            return self.placeholder_expr();
        }
        // Route through the FRAME path, NOT the inline fold. The inline fold
        // (`fold_straight_line`) evaluates the return expression in its SELF-determined
        // operand width and only THEN resizes to the return type — silently dropping an
        // overflowing top-level operator's carry/high bits (8-bit `a + b` bound to a
        // 16-bit return keeps only 8 bits, `255+255` → 254 not 510). The frame path
        // lowers the body to real return-slot assignments, so the ENGINE applies the
        // IEEE §11.6.1 assignment-context width — identical to calling the same function
        // by its bare imported name, which `build_frame_set` already frames. Reserve +
        // lower the frame on first use, keyed as `pkg::name` (distinct from any
        // module-local bare name), then divert the call to it. The root is not alone:
        // `inject_pkg_callees` above put its TRANSITIVE same-package callees into
        // `func_table` too, after the step-6.5 barrier that would have framed them, so
        // `frame_scoped_pkg_routines` classifies them with that barrier's own predicate
        // (`build_frame_set`) and reserves every one of them — callees and root —
        // before any body is lowered. That ordering is what makes a mutual recursion
        // among them resolve.
        let key = lexscope::rtn_key_scoped(pkg, name);
        let fid = match self.frame_idx.get(&key) {
            Some(&fid) => fid,
            // Made in the middle of a call: the caller's formals are not the routine's names.
            // Its body stays also where this call is only read for a width.
            None => self.without_formals(|s| {
                s.outside_probe(|s| s.frame_scoped_pkg_routines(pkg, &key, &func))
            }),
        };
        self.emit_frame_call(fid, &func, args)
    }

    /// The declared width and signedness of the formal `p`, its range read at the current scope.
    pub(crate) fn formal_dims(&mut self, p: &ast::TfPort) -> (u32, bool) {
        let kind = self.shape_kind(
            p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
            &p.shape_param,
        );
        let (w, _, _, signed) = self.range_to_dims(
            self.shape_kind(kind, &p.shape_param),
            p.dtype.range.as_ref(),
            self.shape_signed(p.dtype.signed, &p.shape_param),
        );
        (w, signed)
    }

    /// [`Self::formal_dims`] of a formal of the routine filed under `key`, in the text that declares it.
    /// A formal with no range and no shape parameter names nothing: there is no scope to read it at.
    pub(crate) fn formal_dims_at(&mut self, key: &RtnKey, p: &ast::TfPort) -> (u32, bool) {
        if p.dtype.range.is_none() && p.shape_param.is_none() {
            return self.formal_dims(p);
        }
        self.at_header_text(key, |s| s.formal_dims(p))
    }

    /// After an inlined function's body: the caller's inputs are bound again. `idle`: the caller had
    /// none, and the body used its stack.
    fn leave_inputs(&mut self, outer: lexscope::NameStack<u32>, idle: Option<lexscope::FrDepth>) {
        match idle {
            Some(empty) => self.subst.fr_unwind(empty),
            None => self.subst = outer,
        }
    }

    pub(crate) fn reduce_function_body(
        &mut self,
        func: &ast::FunctionDef,
        key: &RtnKey,
        // The formals, and the (width, signedness) of each.
        (inputs, formal_dims): (&[ast::TfPort], &[(u32, bool)]),
        actual_ids: &[u32],
        // The AST actuals, index-aligned with `actual_ids` (the caller builds both
        // from `eff_args`, after named-argument reordering and default fill). Needed
        // ONLY so the bind can ask `cast_operand_is_real`, whose AST half sees a
        // real-returning user function that the IR half cannot.
        ast_actuals: &[&ast::Expr],
        // §4.5.589: the routine's window when its package declares it — its formal,
        // return and local ranges are its own text (`decl_scope.rs`).
        hdr_win: &Option<std::rc::Rc<decl_scope::DeclWin>>,
    ) -> u32 {
        self.respell.lowered(&func.name, None);
        // A multi-dim packed local element-select (`p[k]`) folds as a BIT-select on
        // the inline subst value (which carries no packed dims) — silently wrong.
        // A SELF-CONTAINED such function was routed to the (correct) frame path by
        // `build_frame_set`, so reaching the inline path here means the body reads a
        // NON-local (not routable without dropping that read from an `always_comb`
        // sensitivity list) — loud-reject rather than fold the wrong element.
        self.dual_seen(
            crate::DualQ::B13Reduce,
            || (),
            |_| {
                crate::lexscope::BodyDecls::of(&func.body).flat_exact_rtn(
                    &func.ports,
                    &func.body_decls,
                    &func.body_enums,
                    Some(&func.name),
                )
            },
        );
        if body_selects_mdpacked_local(func) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "function `{}`: a multi-dim packed local element-select in a \
                     non-`automatic` function that also reads a non-local signal is \
                     unsupported (declare the function `automatic`)",
                    func.name.name
                ),
            );
            return self.placeholder_expr();
        }
        // ⚠️ Three index-parallel slices, and a short or misaligned `ast_actuals`
        // does not fail — `.get(i)` yields `None` and the bind silently falls back
        // to the weaker IR-only real test, which is a silent-wrong (a `real` actual
        // then reaches the 2-state coercion). The caller builds all three from
        // `eff_args`, so they are equal by construction; say so out loud.
        debug_assert_eq!(
            ast_actuals.len(),
            actual_ids.len(),
            "inline bind: AST actuals must be index-parallel with lowered actuals"
        );
        // Bound for the body only. A call that stands in no routine finds an idle stack: its room is
        // used again, so such a call allocates none.
        let mut binds = lexscope::NameStack::fr_new();
        let idle = self.subst.fr_is_idle().then(|| self.subst.fr_depth());
        if idle.is_some() {
            std::mem::swap(&mut binds, &mut self.subst);
        }
        // The `string` formals only: with no outer name in sight, a name that is not there is none.
        let mut str_binds: Vec<(String, bool)> = Vec::new();
        // (a) bind each input formal NAME → actual ExprId, as the ASSIGNMENT it is
        // (§13.5.3/§11.6.2) — see `bind_formal_actual`.
        for (i, (p, &eid)) in inputs.iter().zip(actual_ids).enumerate() {
            // R2: a dyn-array formal is aliased via `dyn_subst` (read paths), NOT bound
            // in `subst` — so a stray WHOLE-array read of `b` misses `subst` and falls
            // to its normal (loud) resolution instead of the placeholder ExprId.
            if self.is_input_dyn_array_formal(p) {
                continue;
            }
            let kind = self.shape_kind(
                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                &p.shape_param,
            );
            let (w, formal_signed) = formal_dims[i];
            let bound = if matches!(kind, ast::NetVarKind::String) {
                self.bind_as_string(eid)
            } else {
                let a = ast_actuals.get(i).copied();
                let bind = |s: &mut Self| s.bind_formal_actual(eid, a, kind, w, formal_signed);
                match a {
                    Some(a) if self.is_default_of_home(key, p, a) => self.at_header_text(key, bind),
                    _ => bind(self),
                }
            };
            binds.fr_bind(p.name.name.clone(), bound);
            if matches!(kind, ast::NetVarKind::String) {
                str_binds.push((p.name.name.clone(), true));
            }
        }
        // The arguments are the caller's text, and the last that asks them is above. The body is
        // lowered where the function is declared: a name it does not declare is that scope's (23.9).
        self.with_function_scope(key, |s| {
            s.reduce_bound_body(func, binds, idle, str_binds, hdr_win)
        })
    }

    /// [`Self::reduce_function_body`] from where its formals are bound (`binds`, the `string` ones
    /// `str_binds` ; `idle`: see [`Self::leave_inputs`]).
    fn reduce_bound_body(
        &mut self,
        func: &ast::FunctionDef,
        binds: lexscope::NameStack<u32>,
        idle: Option<lexscope::FrDepth>,
        str_binds: Vec<(String, bool)>,
        hdr_win: &Option<std::rc::Rc<decl_scope::DeclWin>>,
    ) -> u32 {
        // The body sees its own formals only: those of a routine this call stands in are another
        // scope's names (23.9), and are bound again after it.
        let outer_in = std::mem::replace(&mut self.subst, binds);
        let outer_out = std::mem::replace(&mut self.out_subst, lexscope::NameStack::fr_new());
        let outer_str = std::mem::replace(&mut self.formal_str, lexscope::NameStack::fr_new());
        let outer_body = self.body_formals.take();
        self.formal_str.fr_bind_all(str_binds);
        // §11.6 + §10.7: width/sign context for each body assignment — the return
        // var (return-type width/sign) and each declared body/block local. Used to
        // size fill literals AND to resize the assigned value to the LHS-declared
        // (width, sign), which the inline SSA path otherwise misses (see
        // `resize_inline_assign`).
        let armed = self.decl_enter(hdr_win, true);
        let (ret_w, ret_signed) = self.func_return_dims(func);
        // §5.2 row 25: only a body that writes a select of its return variable
        // folds its range, so every other body's arena is untouched.
        let sel_body = inline_ret_select::body_writes_ret_select(&func.body, &func.name.name);
        self.dual_seen(
            crate::DualQ::B08RetSel,
            || (),
            |_| crate::lexscope::BodyDecls::of(&func.body).guard_pre(&func.name.name),
        );
        // An owned package routine's declaration ranges fold in its package's window,
        // so they may name that package's own constants; elsewhere they fold where
        // the call is and must be literal (`inline_ret_select::body_binding_hazard`).
        let decl_consts: std::collections::HashSet<String> = match hdr_win {
            Some(w) if sel_body => self
                .pkg_consts
                .get(&w.pkg)
                .map(|m| m.keys().cloned().collect())
                .unwrap_or_default(),
            _ => std::collections::HashSet::new(),
        };
        let ret_sel = if sel_body {
            self.inline_ret_sel_geom(func, ret_w, &decl_consts)
        } else {
            None
        };
        self.decl_exit(armed);
        // Sibling-block same-name string/handle collision (INLINE path): two
        // block-local decls sharing a NAME but differing in string/handle-ness
        // flatten into one name-keyed `formal_str`/`subst` binding (innermost-wins),
        // so one block's local silently adopts the other's classification (its
        // `s[i]` folds as a byte where the other wants a bit, or vice versa). v1 has
        // no per-block-scope inline namespace — loud-reject (rename one) rather than
        // miscompute. Only BLOCK locals are compared (a block local shadowing a
        // function-TOP-level local is separately caught by the block-scope-leak
        // E3009). Packed-WIDTH-only collisions are a separate deferred axis;
        // identical-typed reuse (`for` temps etc.) is safe and unaffected.
        {
            let mut block_locals: Vec<ast::NetVarDecl> = Vec::new();
            collect_block_local_decls(&func.body, &mut block_locals);
            let mut seen: BTreeMap<String, bool> = BTreeMap::new();
            for d in &block_locals {
                let is_str = matches!(d.dtype.net(), ast::NetVarKind::String);
                for n in &d.names {
                    match seen.get(&n.name.name) {
                        Some(&prev) if prev != is_str => {
                            self.error(
                                MsgCode::ElabUnsupported,
                                &format!(
                                    "block-local `{}` in function `{}` is declared \
                                     `string` in one block and non-`string` in another \
                                     — vita flattens inline block-locals to one binding \
                                     (no per-block scope); rename one",
                                    n.name.name, func.name.name
                                ),
                            );
                            self.leave_inputs(outer_in, idle);
                            self.out_subst = outer_out;
                            self.formal_str = outer_str;
                            self.body_formals = outer_body;
                            return self.placeholder_expr();
                        }
                        _ => {
                            seen.insert(n.name.name.clone(), is_str);
                        }
                    }
                }
            }
        }
        let mut local_dims: BTreeMap<String, (u32, bool)> = BTreeMap::new();
        let mut two_state: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut decls = func.body_decls.clone();
        collect_block_local_decls(&func.body, &mut decls);
        for d in &decls {
            // v7 P2-C: a `string`/handle (`class`/`event`) LOCAL must NOT be bit-resized
            // — omitting it from `local_dims` makes `fold_straight_line` take its
            // `ctx_w == 0` path (`lower_expr` + no `resize_inline_assign`), preserving the
            // heap value (a resize to the 1-bit `range_to_dims(String)` width corrupts it,
            // so `s < t` on two string locals compared as 1-bit packed = silent-wrong).
            let is_handle = matches!(
                d.dtype.net(),
                ast::NetVarKind::String | ast::NetVarKind::ClassHandle | ast::NetVarKind::Event
            );
            let armed = self.decl_enter(hdr_win, true);
            let (mut w, _, _, signed) = self.range_to_dims(
                self.shape_kind(d.dtype.net(), &d.shape_param),
                d.dtype.range.as_ref(),
                self.shape_signed(d.dtype.signed, &d.shape_param),
            );
            let packed_w = self.frame_packed_width(d);
            self.decl_exit(armed);
            // A multi-dim PACKED local (`logic [1:0][7:0] p`) has its FULL flat width
            // = product of all packed dims; `range_to_dims` returns only the OUTER dim
            // (`[1:0]` ⇒ 2), so a whole-value assign (`p = 16'hABCD`) would truncate to
            // 2 bits (silent-wrong). Use the full packed width. (An element-select of
            // such a local is separately routed to the frame path / loud-rejected.)
            if let Some((pw, _, _)) = packed_w {
                w = pw;
            }
            // The RESOLVED kind (a type parameter names its kind through
            // `shape_param`), the same one `range_to_dims` sized the local with.
            let local_two_state =
                net_kind_is_two_state(self.shape_kind(d.dtype.net(), &d.shape_param));
            for n in &d.names {
                if !is_handle {
                    local_dims.insert(n.name.name.clone(), (w, signed));
                    // Innermost-wins, like `local_dims`: a later same-named 4-state
                    // declaration must clear an earlier 2-state entry.
                    if local_two_state {
                        two_state.insert(n.name.name.clone());
                    } else {
                        two_state.remove(&n.name.name);
                    }
                }
                // Record each local's declared `string`-ness (innermost-wins, so a local
                // shadowing a formal resolves to the local) so a `string` relational
                // compare (`s < t`) on two string LOCALS routes to `StrCmp` (§4.5.81).
                self.formal_str.fr_bind(
                    n.name.name.clone(),
                    matches!(d.dtype.net(), ast::NetVarKind::String),
                );
            }
        }
        // ⭐ EVERY name this body may assign: its own formals, its own locals (block
        // locals included) and the function name. `local_dims` cannot serve — it
        // deliberately OMITS `string`/`class`/`event` locals so they skip the resize,
        // so "absent from local_dims" does not mean "not a local".
        //
        // ⚠️⚠️ Without this the fold treated an assignment to a MODULE NET as an
        // assignment to a local: `function f(); seq = seq + 7; f = 4'h3; endfunction`
        // pushed `seq` onto the substitution stack, nothing ever wrote the net, and the
        // call returned the right 3 with `seq` still 0 at exit 0 — where both oracles
        // give 7. The `automatic` spelling of the SAME body is honestly loud (it takes
        // the frame path, whose subset check names exactly this), so one rule had two
        // answers depending on a keyword. Refusing here routes the static spelling to
        // that same diagnostic. ⚠️ Refusing is the LADDER move, not the destination:
        // supporting the write means emitting a statement from an expression-position
        // fold, which is `hoist/`'s machinery — ROADMAP §2.
        let mut writable: std::collections::BTreeSet<String> = decls
            .iter()
            .flat_map(|d| d.names.iter())
            .map(|n| n.name.name.clone())
            .collect();
        writable.extend(func.ports.iter().map(|p| p.name.name.clone()));
        writable.insert(func.name.name.clone());
        // See `InlineScope::non_bv`. `ast_kind_is_bit_vector` is the same predicate
        // `body_needs_context_width` classifies targets with, and
        // `ast_func_return_width` already answers `None` for a real/realtime return.
        let mut non_bv: std::collections::BTreeSet<String> = decls
            .iter()
            .filter(|d| !ast_kind_is_bit_vector(d.dtype.net()))
            .flat_map(|d| d.names.iter())
            .map(|n| n.name.name.clone())
            .collect();
        if matches!(
            func.ret_type,
            ast::ParamType::Real | ast::ParamType::Realtime
        ) {
            non_bv.insert(func.name.name.clone());
        }
        // (b) walk the straight-line body, recording the return-var assignment.
        let fname = func.name.name.clone();
        let mut ret: Option<u32> = None;
        // Gap B: body-local enum labels → constants under the caller prefix, bounded
        // to this reduction (restored below) so a body `= A` folds without leaking.
        let saved_labels = self.push_body_enum_labels(&func.body_enums, &func.body);
        // The fold's refusals are not all the same refusal: the `writable` arm names its
        // own cause, so the generic message below must not overwrite it with "control
        // flow" — which was the wrong reason for a body that has none.
        let scope = InlineScope {
            dims: &local_dims,
            writable: &writable,
            non_bv: &non_bv,
            two_state: &two_state,
            named_a_reason: std::cell::Cell::new(false),
            ret_sel,
            sel_body,
        };
        let hazard = if sel_body {
            inline_ret_select::body_binding_hazard(func, &decl_consts)
        } else {
            None
        };
        let ok = if let Some(why) = hazard {
            self.refuse_ret_select(&fname, why, &scope)
        } else {
            self.fold_straight_line(&func.body, &fname, ret_w, ret_signed, &scope, &mut ret)
        };
        self.put_consts_back(saved_labels);
        self.leave_inputs(outer_in, idle);
        self.out_subst = outer_out;
        self.formal_str = outer_str;
        self.body_formals = outer_body;

        if !ok {
            if !scope.named_a_reason.get() {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "function `{fname}` body is not reducible to an expression (control flow)"
                    ),
                );
            }
            return self.placeholder_expr();
        }
        match ret {
            Some(eid) => eid,
            None => {
                // body never assigned the return var → X (the function's default).
                if !func.ret_two_state {
                    self.respell.not_sure(); // the placeholder is a 0
                }
                self.warn(&format!(
                    "function `{fname}` never assigns its return value; X approximated"
                ));
                self.placeholder_expr()
            }
        }
    }

    /// R2: can `f` be routed to the INLINE path with a read-only dyn-array-input alias
    /// (bypassing the frame forces)? Requires ≥1 `input` dyn-array formal, ALL formals
    /// `input`, and a STRAIGHT-LINE body (Null/Block/Blocking/Return only) that never
    /// WRITES a dyn-array formal. A recursive such function is caught by the inline
    /// path's `inline_stack` (loud), so no recursion check is needed here. Any function
    /// outside this exact shape stays FRAMED → loud at `classify_array_formal`
    /// (correct-or-loud).
    pub(crate) fn func_r2_inlinable(&self, f: &ast::FunctionDef) -> bool {
        f.ports.iter().any(|p| self.is_input_dyn_array_formal(p))
            && f.ports.iter().all(|p| matches!(p.dir, ast::PortDir::Input))
            && {
                self.dual_seen(
                    crate::DualQ::B10DynRo,
                    || (),
                    |_| {
                        f.ports
                            .iter()
                            .filter(|p| self.is_input_dyn_array_formal(p))
                            .try_for_each(|p| {
                                crate::lexscope::BodyDecls::of(&f.body).guard_pre(&p.name.name)
                            })
                    },
                );
                self.body_readonly_dyn_ok(&f.body, f)
            }
    }
}
