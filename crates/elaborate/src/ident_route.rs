//! The ONE decision of how a bare single-segment name in an expression binds —
//! shared by the lowering (`lower_expr`'s `Ident` arm) and by the size-cast
//! classifier / self-width walk (`expr_size_ctx.rs`), so the classifier can
//! never answer a sign or width for a binding the lowering does not take.
//!
//! It had to be one function, not a mirror: the first cut of ROADMAP §2 row 29
//! re-derived the walk in the classifier and got the ORDER wrong twice — an
//! inline function/task formal (`subst_lookup`) binds before any net or
//! constant, and the combined innermost-wins key binds an inner generate-scope
//! `localparam` before an outer module NET — so `8'(pa >>> 4)` inside an inline
//! function whose formal `pa` shadows a module parameter answered the
//! parameter's sign (`0f` for the oracles' `ff`), and `8'(P >> 4)` under
//! `generate begin:g localparam logic signed [7:0] P` took the outer 64-bit
//! net's width (`ff` for `0f`). Both routes are decided here now.

use super::*;

/// Where a bare `NAME` binds, in the lowering's order. `Other` is everything the
/// lowering decides FURTHER DOWN its arm (a `let`, a class field, a plain net via
/// `resolve_net`, an undeclared name) — the classifier answers that tail with
/// `lookup_net_scoped`, exactly as it did before this type existed.
pub(crate) enum BareIdentRoute {
    /// the iterator of an array-method `with` clause
    ArrayItem {
        width: u32,
        signed: bool,
    },
    /// an inline function/task INPUT formal or body local: the actual's ExprId
    Subst(u32),
    /// an inline task OUTPUT/INOUT formal: the caller's net
    OutSubst(u32),
    /// a `string` parameter (no bit width)
    Str(String),
    /// a parameter wider than the i64 constant domain
    Wide(ir::ConstVal),
    /// a `real` parameter (no bit width)
    Real(f64),
    /// a numeric parameter / localparam / genvar / enum label, with its declared
    /// meta — `const_param_expr_w(v, meta)` is how it materializes. `guessed`:
    /// that meta is not a fact (`param_type_guessed`) — the lowering still builds
    /// with it, a classifier must not extend by it.
    Param {
        v: i64,
        meta: Option<(u32, bool)>,
        guessed: bool,
    },
    Other,
}

/// What is known of a constant beside its value and its recorded type (`param_type_guessed`).
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct TypeMark {
    /// The recorded type is a guess: a size cast must not extend by its sign.
    pub(crate) guess: bool,
    /// The type and the value that the folds over a cast to a keyword-based enum read
    /// ([`Elaborator::typed_const`]).
    pub(crate) typed: Option<const_wide::WideBits>,
    /// Those folds have no type for it: it has none of its own, and the recorded one is not its type.
    pub(crate) typeless: bool,
}

impl Elaborator<'_> {
    /// Decide [`BareIdentRoute`] for the use `u` read at `at`. Pure: no diagnostics,
    /// no IR. The order is the lowering's and is load-bearing at every step:
    ///
    /// 1. the `with`-clause iterator name;
    /// 2. inline substitution (`subst_lookup`, innermost wins) — no IR node,
    ///    exactly like `Paren` unwrapping;
    /// 3. an output/inout task formal (`out_subst_lookup`);
    /// 4. (3½) a package routine body's own package constant or variable
    ///    (`pkg_body_scope.rs`), for a name the routine does not declare;
    /// 5. the INNERMOST key over the COMBINED binding set (string / wide / real /
    ///    numeric params and symbols): a string, wide or real parameter is
    ///    answered only when that exact key is the parameter (an independent
    ///    `walk_scopes_key` over one side map would match an OUTER binding even when
    ///    an inner net / numeric param / frame-local shadows it — IEEE §6.21
    ///    innermost-wins). When the innermost key is a hoisted block-local NET
    ///    that covers the reader (or was declared at it), the net wins over a
    ///    constant on the same key (the v1 flatten publishes a module-level
    ///    block-local under the BARE name, landing on the key the constant
    ///    already occupies; a reader inside the declaring block must see the
    ///    net, one outside must still see the constant);
    /// 6. a numeric constant in this or an enclosing generate scope
    ///    (`lookup_scoped`) — resolved before `resolve_net` so a param never
    ///    errors as an undeclared net.
    pub(crate) fn bare_ident_route(
        &self,
        u: &crate::lexscope::Use<'_>,
        at: ast::Span,
    ) -> BareIdentRoute {
        let ans = self.bare_ident_route_pre(u, at);
        self.name_wrap_seen(crate::lexscope::Want::Bare, u);
        ans
    }

    fn bare_ident_route_pre(&self, u: &crate::lexscope::Use<'_>, at: ast::Span) -> BareIdentRoute {
        let seg = u.spelling();
        if self.array_iter.fr_is(seg) {
            let (width, signed) = self.array_iter_elem.unwrap_or((32, true));
            return BareIdentRoute::ArrayItem { width, signed };
        }
        if let Some(eid) = self.subst_lookup(seg) {
            return BareIdentRoute::Subst(eid);
        }
        if let Some(net) = self.out_subst_lookup(seg) {
            return BareIdentRoute::OutSubst(net);
        }
        // 3½. §26.3: inside a PACKAGE ROUTINE's body, a name the routine does not
        //    declare itself binds to the package's constant or variable before the
        //    caller module's scope walk below (`pkg_body_scope.rs`). A frame formal
        //    or local is excluded by the routine's declared set (it is a net under
        //    the body's own `$func$` scope and must keep winning); an inline formal
        //    or local returned at step 2. `Other` for a variable sends the lowering
        //    to `resolve_net`, whose first step is the same hook.
        if let Some(r) = self.pkg_body_const_route(seg) {
            return r;
        }
        if self.pkg_body_var(seg).is_some() {
            return BareIdentRoute::Other;
        }
        self.name_walks(crate::lexscope::Want::Bare);
        let mut local_shadows_param = false;
        if let Some(key) = self.walk_key_any_const_or_net(u) {
            if let Some(raw) = self.str_param_raw.get_found(&key) {
                return BareIdentRoute::Str(raw.clone());
            }
            if let Some(cv) = self.wide_param_bits.get_found(&key) {
                return BareIdentRoute::Wide(cv.clone());
            }
            if let Some(&v) = self.real_param_val.get_found(&key) {
                return BareIdentRoute::Real(v);
            }
            if self.symbols.contains_found(&key)
                && (self.block_local_declared_at(&key, at)
                    || (!self.params.contains_found(&key) && self.block_local_covers(&key, at)))
            {
                local_shadows_param = true;
            }
            // else: an inner numeric param wins — fall through to `lookup_scoped`,
            // which resolves that innermost binding.
        }
        if !local_shadows_param {
            if let Some(v) = self.lookup_scoped(u) {
                let meta = self.name_meta(u);
                let guessed = self
                    .walk_key_value(u)
                    .and_then(|k| self.param_type_guessed.get_found(&k))
                    .is_some_and(|m| m.guess);
                return BareIdentRoute::Param { v, meta, guessed };
            }
        }
        BareIdentRoute::Other
    }

    /// Does the bare single-segment `name`, read at `at`, bind to a CONSTANT?
    ///
    /// The array / packed index CHAINS (`expr_array_chain`, `lval_array_chain`,
    /// `expr_packed_chain`, `lval_packed_chain`) resolve their base with
    /// `lookup_net_scoped`, which walks `symbols` ALONE — so a generate-scope
    /// `localparam` / `parameter` / genvar shadowing an outer ARRAY does not stop
    /// the walk, and `ROTA[1]` under `generate if (1) begin : g localparam int ROTA
    /// = 99;` read the OUTER array's element (`20`) where both oracles read bit 1
    /// of the inner constant (`1`) — while the WHOLE-name read in the same
    /// `$display` was right, because the lowering routes THAT through
    /// [`Self::bare_ident_route`]. The write twins were worse: they stored into the
    /// outer array at exit 0 where both oracles reject the program.
    ///
    /// So the chains ask the same question the lowering asks, with the same
    /// function: a constant binding declines the chain, and the base then lowers
    /// as the constant it is.
    ///
    /// ⚠️ `Subst` / `OutSubst` / `ArrayItem` deliberately do NOT decline — those are
    /// the inline-formal lanes the chains legitimately serve (an array passed to an
    /// inlined function is read through the chain by design).
    ///
    /// ⚠️ Do not hand-roll this as `params.contains_key(key)`: the v1 flatten
    /// publishes a hoisted block-local NET under the module's bare name, so a
    /// module `localparam` and that net collide on ONE key, and only
    /// `bare_ident_route`'s `block_local_declared_at` / `block_local_covers`
    /// tie-break gets the reader-position rule right.
    pub(crate) fn bare_name_binds_constant(&self, name: &str, at: ast::Span) -> bool {
        matches!(
            self.bare_ident_route(&crate::lexscope::Use::spelt(name), at),
            BareIdentRoute::Param { .. }
                | BareIdentRoute::Str(_)
                | BareIdentRoute::Wide(_)
                | BareIdentRoute::Real(_)
        )
    }

    /// [`Self::lookup_net_scoped`] for a reader that must honour IEEE §6.21
    /// innermost-wins: `None` when the bare single-segment `name`, read at `at`,
    /// binds to a CONSTANT, whatever net that walk would otherwise find.
    ///
    /// ROADMAP §2 🆕 O. `lookup_net_scoped` walks `symbols` ALONE, so a
    /// generate-scope `localparam` / `parameter` / genvar / enum label shadowing an
    /// outer NET does not stop it and every reader built on it answered for the
    /// outer object while the whole-name read (which routes through
    /// [`Self::bare_ident_route`]) answered for the constant — one name, two objects,
    /// in one design. This is the ONE funnel those readers share; a site that has a
    /// constant path takes it below the decline, and a site that has none refuses
    /// through [`Self::error_const_shadows_net`].
    ///
    /// ⚠️ Not for the net RESOLVER itself (`resolve_net`, `lookup_net_scoped`): those
    /// also serve positions where a constant is a legal operand, where over-reporting
    /// would be a loud regression rather than a refusal.
    pub(crate) fn lookup_net_unshadowed(&self, name: &str, at: ast::Span) -> Option<u32> {
        if self.bare_name_binds_constant(name, at) {
            return None;
        }
        self.lookup_net_scoped(&crate::lexscope::Use::spelt(name))
    }

    /// Does the bare single-segment name at the ROOT of `lv` bind to a constant —
    /// i.e. would lowering `lv` as a write target raise the
    /// [`Self::error_const_shadows_net`] refusal? A `Concat` answers for any part.
    ///
    /// Used where an lvalue is built SPECULATIVELY, before the site knows whether the
    /// value is written at all (`inline_task`'s deferred hierarchical enable lowers
    /// every actual as a candidate copy-OUT target). `_`-free so a new `Lvalue`
    /// variant is a compile error rather than a silent `false`.
    pub(crate) fn lvalue_binds_constant(&self, lv: &ast::Lvalue) -> bool {
        match lv {
            ast::Lvalue::Ident(p) => match p.segments.as_slice() {
                [seg] => self.bare_name_binds_constant(&seg.name, p.span),
                _ => false,
            },
            ast::Lvalue::BitSelect { base, .. }
            | ast::Lvalue::PartSelect { base, .. }
            | ast::Lvalue::IndexedPart { base, .. } => self.lvalue_binds_constant(base),
            ast::Lvalue::Concat { parts, .. } => {
                parts.iter().any(|p| self.lvalue_binds_constant(p))
            }
            ast::Lvalue::Error(_) => false,
        }
    }

    /// Does the READ expression `e` never change because its HEAD binds a constant —
    /// under parentheses and through a chain of bit / part / indexed-part selects —
    /// with NO index that is provably live ([`Self::index_provably_live`])? The read
    /// twin of [`Self::lvalue_binds_constant`], asking the same question of the same
    /// funnel. An index that is neither provably live nor provably constant
    /// (`K[$size(arr)-1]`) keeps the answer this predicate gave before indices were
    /// asked about at all: `true`.
    ///
    /// A `pkg::name` head binds a constant when `name` is in any of the package's
    /// four constant value maps — real, string, wide, numeric (parameter /
    /// localparam / enum label) — the maps `lower_expr`'s `PkgScoped` arm answers
    /// as a constant before it looks for a package variable. A package ARRAY
    /// parameter is a net in `pkg_vars` and answers `false`, like a bare array
    /// parameter does (`BareIdentRoute` has no array variant).
    ///
    /// ⚠️ Polarity: STAND-DOWN only. `event_term_never_wakes` reads `true` to drop a
    /// term that can never wake (the in-body lane and the header EDGE lane), so a
    /// false `false` leaves the term live, on the net path. A caller that ADMITS on
    /// `true` uses [`Self::expr_head_binds_constant_strict`].
    pub(crate) fn expr_head_binds_constant(&self, e: &ast::Expr) -> bool {
        self.expr_head_is_constant(e)
            && !Self::select_indices_any(e, &|x| self.index_provably_live(x))
    }

    /// [`Self::expr_head_binds_constant`] for a caller that ADMITS on `true` — the
    /// time-0 lane (`header_const_level_t0`) and the header level lane's hold-aside
    /// (`header_level_term_is_const`): the head binds a constant AND every index is
    /// provably constant ([`Self::index_provably_constant`]). An unknown index answers
    /// `false`, which keeps the term on the header lane's net path (loud for a level
    /// select, as before).
    pub(crate) fn expr_head_binds_constant_strict(&self, e: &ast::Expr) -> bool {
        self.expr_head_is_constant(e)
            && !Self::select_indices_any(e, &|x| !self.index_provably_constant(x))
    }

    /// Is `e` a select of a constant head with an index that is provably live — the
    /// term `sens_event_net` refuses (`K[i]` changes when `i` does)?
    pub(crate) fn const_select_with_live_index(&self, e: &ast::Expr) -> bool {
        self.expr_head_is_constant(e)
            && Self::select_indices_any(e, &|x| self.index_provably_live(x))
    }

    /// The head of `e`, under parentheses and selects, binds a constant.
    pub(crate) fn expr_head_is_constant(&self, e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::Paren { inner } => self.expr_head_is_constant(inner),
            ast::ExprKind::BitSelect { base, .. }
            | ast::ExprKind::PartSelect { base, .. }
            | ast::ExprKind::IndexedPart { base, .. } => self.expr_head_is_constant(base),
            ast::ExprKind::Ident(path) => match path.segments.as_slice() {
                [seg] => self.bare_name_binds_constant(&seg.name, path.span),
                _ => false,
            },
            ast::ExprKind::PkgScoped { .. } => self.pkg_scoped_binds_constant(e),
            _ => false,
        }
    }

    /// Does any index / msb / lsb / offset / width of the select chain at `e`'s head
    /// satisfy `f`?
    fn select_indices_any(e: &ast::Expr, f: &dyn Fn(&ast::Expr) -> bool) -> bool {
        match &e.kind {
            ast::ExprKind::Paren { inner } => Self::select_indices_any(inner, f),
            ast::ExprKind::BitSelect { base, index } => {
                f(index) || Self::select_indices_any(base, f)
            }
            ast::ExprKind::PartSelect { base, msb, lsb } => {
                f(msb) || f(lsb) || Self::select_indices_any(base, f)
            }
            ast::ExprKind::IndexedPart {
                base,
                offset,
                width,
                ..
            } => f(offset) || f(width) || Self::select_indices_any(base, f),
            _ => false,
        }
    }

    /// `pkg::name` names one of the package's constants (the four value maps
    /// `lower_expr`'s `PkgScoped` arm answers before a package variable).
    fn pkg_scoped_binds_constant(&self, e: &ast::Expr) -> bool {
        let ast::ExprKind::PkgScoped { pkg, name } = &e.kind else {
            return false;
        };
        let (p, n) = (pkg.name.as_str(), name.name.as_str());
        self.nr.pkg_get(&self.pkg_real_val, p, n).is_some()
            || self.nr.pkg_get(&self.pkg_str_raw, p, n).is_some()
            || self.nr.pkg_get(&self.pkg_wide_bits, p, n).is_some()
            || self.nr.pkg_get(&self.pkg_consts, p, n).is_some()
    }

    /// Is the index expression `e` PROVABLY constant, by its leaves alone: literals,
    /// and names that bind a constant through the lowering's own funnel
    /// ([`Self::bare_name_binds_constant`], the package constant maps), combined by
    /// unary / binary / ternary operators and parentheses. Nothing else — no call,
    /// no system function, no concatenation — so a leaf this cannot see answers
    /// `false`. No constant FOLD is asked: a fold resolves names through the
    /// parameter walk alone, which a generate-scope net of the same name does not
    /// stop (`localparam int i` outside, `reg i` inside, `K[i]` reads the net).
    pub(crate) fn index_provably_constant(&self, e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::IntLit { .. } => true,
            ast::ExprKind::Paren { inner } => self.index_provably_constant(inner),
            ast::ExprKind::Unary { operand, .. } => self.index_provably_constant(operand),
            ast::ExprKind::Binary { lhs, rhs, .. } => {
                self.index_provably_constant(lhs) && self.index_provably_constant(rhs)
            }
            ast::ExprKind::Ternary {
                cond,
                then_e,
                else_e,
            } => {
                self.index_provably_constant(cond)
                    && self.index_provably_constant(then_e)
                    && self.index_provably_constant(else_e)
            }
            ast::ExprKind::Ident(path) => match path.segments.as_slice() {
                [seg] => self.bare_name_binds_constant(&seg.name, path.span),
                _ => false,
            },
            ast::ExprKind::PkgScoped { .. } => self.pkg_scoped_binds_constant(e),
            _ => false,
        }
    }

    /// Is some LEAF of the index expression `e` a name that can change: a name that
    /// resolves to a NET which is not a constant parameter (`const_param_nets`, an
    /// unpacked array parameter) — a bare name through `lookup_net_unshadowed` (no
    /// net when it binds a constant), a dotted one through the event-control
    /// resolver's own `lookup_dotted_net` — or a `pkg::name` that is not a package
    /// constant? A name that resolves to no such net is UNKNOWN, neither live nor
    /// constant, so the stand-down keeps its drop. The walk descends every
    /// operand and a user function's arguments, but NOT a system function's
    /// (`$size(arr)` names a net and is still a constant).
    pub(crate) fn index_provably_live(&self, e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::Ident(path) => {
                let net = match path.segments.as_slice() {
                    [seg] => self.lookup_net_unshadowed(&seg.name, path.span),
                    _ => self.lookup_dotted_net(path),
                };
                net.is_some_and(|n| !self.const_param_nets.contains_key(&n))
            }
            ast::ExprKind::PkgScoped { .. } => !self.pkg_scoped_binds_constant(e),
            ast::ExprKind::SysCall { .. } => false,
            _ => Self::const_fold_children(e)
                .into_iter()
                .any(|c| self.index_provably_live(c)),
        }
    }

    /// Is `name`, read at `at`, the §2 🆕 O SHADOW shape — a bare name that binds a
    /// constant WHILE a net of the same name is in scope? The extra term is what
    /// makes [`Self::error_const_shadows_net`]'s sentence true: a constant with no
    /// same-named net is an ordinary constant, and a site that cannot use one there
    /// keeps whatever diagnostic it already had.
    pub(crate) fn bare_const_shadows_net(&self, name: &str, at: ast::Span) -> bool {
        self.bare_name_binds_constant(name, at)
            && self
                .lookup_net_scoped(&crate::lexscope::Use::spelt(name))
                .is_some()
    }

    /// The ONE §2 🆕 O refusal. `why` completes the sentence for the site: every
    /// caller is a position that has no constant path, so the reference cannot be
    /// lowered as either object.
    pub(crate) fn error_const_shadows_net(&mut self, name: &str, why: &str) {
        self.error(
            MsgCode::ElabUnsupported,
            &format!(
                "`{name}` here resolves to a constant (parameter / localparam / \
                 genvar / enum label), which shadows the net of the same name \
                 — {why} (rename one of them to disambiguate)"
            ),
        );
    }

    /// Does `e` read (by bare name, anywhere in its tree) a constant whose type is
    /// a guess? A body parameter / localparam initialized from one inherits the
    /// guess: its value was folded from the guessed binding and its own meta is
    /// inferred from that value. Kinds this walk does not descend are literals
    /// and names it cannot bind — never a guess by themselves.
    pub(crate) fn ast_reads_guessed_param(&self, e: &ast::Expr) -> bool {
        if self.param_type_guessed.has_no_key() {
            return false;
        }
        if let ast::ExprKind::Ident(p) = &e.kind {
            if let [seg] = p.segments.as_slice() {
                return self
                    .walk_key_value(&crate::lexscope::Use::of(seg))
                    .and_then(|k| self.param_type_guessed.get_found(&k))
                    .is_some_and(|m| m.guess);
            }
        }
        Self::const_fold_children(e)
            .iter()
            .any(|c| self.ast_reads_guessed_param(c))
    }

    /// The mark of the constant that `path` reads.
    pub(crate) fn type_mark_of(&self, path: &ast::HierPath) -> Option<&TypeMark> {
        let [seg] = path.segments.as_slice() else {
            return None;
        };
        let n = &seg.name;
        // As in `narrow_param_bits`: a formal or a local of a routine hides the constant.
        if self.param_type_guessed.has_no_key()
            || self.subst_lookup(n).is_some()
            || self.out_subst_lookup(n).is_some()
        {
            return None;
        }
        let key = self.walk_key_wide_value_or_net(&crate::lexscope::Use::of(seg))?;
        // A mark may outlive the constant of an import that another made ambiguous.
        if !self.params.contains_found(&key) && !self.wide_param_bits.contains_found(&key) {
            return None;
        }
        self.param_type_guessed.get_found(&key)
    }
}
