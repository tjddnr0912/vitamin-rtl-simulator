//! module map / root picking — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// module-name → (decl, declaration index), and the declaration order the index
/// counts in. `BTreeMap` so any iteration over the map is deterministic; the decl
/// index is the tie-break for top selection. Q-NAMERES S1: the instantiation reads
/// take a module from `order` by the record's answer (`lexscope::Bindings::module`) ; `by_name` keeps the text reads that are not S1's (the interface and
/// package collision checks, the bind loop, the `--top` pick, a root's canonical
/// decl).
pub(crate) struct ModuleMap<'a> {
    pub(crate) by_name: BTreeMap<&'a str, (&'a ast::ModuleDecl, usize)>,
    pub(crate) order: Vec<&'a ast::ModuleDecl>,
}

/// How to find each child-port's connection expr, resolved in the PARENT scope.
/// Borrows directly from the `ast::ModuleInstance` so no per-port allocation.
pub(crate) enum PortBinding<'a> {
    None,                                // the top instance — no incoming bindings
    Named(&'a [ast::PortConn], bool),    // .p(expr); the bool is the `.*` wildcard
    Positional(&'a [Option<ast::Expr>]), // (expr, expr, …) with skip slots
}

/// A parameter override resolved to a value IN THE PARENT SCOPE before it is
/// pushed into the child. `name` is `Some` for `.W(v)` (named) / `None` for a
/// positional `#(v)` (bound to the child's i-th param by position). `value` is
/// `None` when the override expr did not const-fold (caller warns; child keeps
/// its default). Resolving here — not in `bind_params` — is what lets
/// `child #(.W(PARENT_W))` see the parent's `PARENT_W` (Fix 1 / Finding M1).
#[derive(Clone)]
pub(crate) struct ResolvedOverride {
    pub(crate) name: Option<String>,
    /// Q-NAMERES S3: the `#(.P(v))` formal's occurrence ; `None` for an override with
    /// none (positional, `defparam`, `-G`), which `resolve_param_overrides` reads by text.
    pub(crate) formal: Option<ast::UseId>,
    pub(crate) value: Option<i64>,
    /// §3 ⑤ ⓒ: the override folded as a whole ARRAY in the parent scope — an
    /// assignment pattern of constants, or a constant array parameter named
    /// bare / `pkg::`-scoped (see `const_array_override_vals`). Applied only to a
    /// header ARRAY parameter (`bind_array_param`); every scalar channel of such an
    /// override is `None`, and a scalar target ignores this one.
    pub(crate) array: Option<Vec<i64>>,
    /// §3 ⑤ ⓔ: the override expression is a SELECT of an array-parameter element
    /// (`A[0][3:0]`, `A[0][7]`, `p::A[1][7-:4]`). An UNTYPED, unranged target takes
    /// its meta from the DEFAULT literal (§2 row 25 — the override's own width channel
    /// is not consulted), so such an override would bind the right value at the wrong
    /// width (`$bits` 32 for 4, `{P,P}` wrong); the scalar spelling `.P(W[3:0])` is
    /// that pre-existing silent-wrong, and the element spelling was LOUD before this
    /// slice — `bind_one_param` keeps it loud (review A F1).
    pub(crate) elem_select: bool,
    /// The override expression reads a cast to an enum with a keyword base: it brings its own
    /// type to an untyped target (§6.20.2), not the range the default's expression states.
    pub(crate) enum_cast: bool,
    /// The override's own type and value as the folds over such a cast read them, in the parent's
    /// scope ([`Elaborator::typed_given`]).
    pub(crate) typed: Option<value::enum_cast::TypedGiven>,
    pub(crate) is_named: bool,
    /// Set when the override expression IS an unsized fill literal (`'1`/`'0`/…).
    /// Its width is the CHILD param's declared width — unknown here in the parent
    /// — so resolution defers sizing to `bind_params`, which re-folds the fill at
    /// the param width (else `#(.P('1))` would silently truncate to 32 bits).
    pub(crate) fill: Option<(ast::IntLitKind, String)>,
    /// r19: an override EXPRESSION was written (as opposed to `.W()`, which legally
    /// means "keep the default"). With `value: None` that marks an override that was
    /// meant to apply but did not fold — a real-typed target must reject rather than
    /// silently run with its declared default.
    pub(crate) had_value: bool,
    /// The override's STRING text, when the expression is a string literal. A
    /// `parameter string` has no i64 value, so `value` is `None` for it and the
    /// numeric machinery would drop the override and keep the declared default at
    /// exit 0 — the silent risk the aes_top report named. `bind_params` applies
    /// this alongside `fill`.
    pub(crate) str: Option<String>,
    /// The override folded in the WIDE bit domain, carrying its VALUE **and its
    /// WIDTH**.
    ///
    /// ⭐ Two separate reports pointed here. `-G K=128'hdead…` and `#(.K(128'h…))`
    /// could not be applied at all — the i64 `value` channel has nowhere to put a
    /// 128-bit constant, and the diagnostic (correctly) refused rather than install a
    /// truncated one. And an override that DOES fit i64 still lost its width: §6.20.2
    /// gives an untyped parameter the range of its FINAL override value, but `value`
    /// carries no range, so the child re-derived one from the magnitude —
    /// `#(.M_ISSUE(M_ISSUE))` forwarding `{2{32'd4}}` arrived as 35 bits where both
    /// the parent and every other tool have 64, and `M_ISSUE[32 +: 32]` then selected
    /// past the end.
    ///
    /// Folded at the expression's OWN width, which is what §6.20.2 asks for.
    pub(crate) bits: Option<ir::ConstVal>,
    /// Is the override EXPRESSION signed (§11.8.1)? `None` = the channel does not
    /// know (a `defparam`, whose collector folds to i64 before the record exists).
    ///
    /// ⚠️⚠️ This is not derivable from the i64 in `value`, and the difference is a
    /// silent-wrong. Overriding a `parameter logic [127:0]`, all three of
    /// `64'hFFFF_FFFF_FFFF_FFFF + 64'd0`, `-(64'sd1)` and `32'd0 - 32'd1` fold to the
    /// SAME i64, and both oracles extend the first with zeros and the other two with
    /// ones. Only the expression's signedness separates them, and `bits` cannot carry
    /// it because `override_bits` declines every context-determined top whose
    /// self-determined width is at most 64 bits (the only widths the i64 in `value`
    /// can hold).
    ///
    /// Consumed by `bind_one_param` and ONLY for an extension past the i64 lane —
    /// `None` there means "stay on the route you took before".
    pub(crate) signed: Option<bool>,
    /// The override expression's OWN `(width, signed)` from Table 11-21, for the
    /// operator-topped shapes `bits` declines — ROADMAP §2 row 25's operator half.
    ///
    /// `bits` carries a width only for a SELF-DETERMINED top, so `#(.P(~8'h5A))` and
    /// `#(.P(-(|4'b1010)))` arrived with no type at all and `bind_one_param` fell
    /// through to the DEFAULT declaration's. This is the missing half of the same
    /// question and is filled by [`Elaborator::override_self_meta`], whose doc carries
    /// the accept set and the measurements.
    ///
    /// ⚠️ Read ONLY on the `Implicit && range.is_none()` lane, and only AFTER `bits`.
    /// Both restrictions are load-bearing: a DECLARED type survives an override
    /// (§6.20.2), and the wide channel's answer is what every design that binds
    /// through it reads today, so consulting this first would move them.
    pub(crate) self_meta: Option<(u32, bool)>,
    /// The override expression's value RE-FOLDED at `self_meta`'s width and sign — see
    /// [`Elaborator::override_self_value`] for why the width cannot travel alone.
    /// Always `None` when `self_meta` is `None`, and read on exactly the same lane.
    pub(crate) self_val: Option<i64>,
    /// The override's value in the REAL domain, when its RESULT is real by construction
    /// (§11.8.1) — see [`Elaborator::override_real`]. An untyped target takes that type
    /// from its final value (§6.20.2), and `by_name` cannot say so: a real parameter
    /// with an exactly integral value (`localparam real X = 5`) folds to an i64 too, so
    /// `#(.P(X))` bound `parameter P = 3` as the INTEGER 5 (`P/4` 1 where both oracles
    /// say 1.25). Nor is the i64 this value: `X / 2` folds to the integer 2 there.
    pub(crate) real: Option<f64>,
}

impl ResolvedOverride {
    /// True when NO channel carries this override — the only case in which the
    /// child really does keep its declared default.
    ///
    /// ⚠️ An override travels on THREE channels (`value` i64, `fill` unsized
    /// literal, `str` string text) and `bind_params` applies all three. The
    /// "not a constant; default kept" warning used to ask about `value` alone,
    /// so `#(.MODE("Y"))` on a `parameter string` — which has no i64 value by
    /// construction — warned that the default was kept while the override was
    /// being applied through `str`. A diagnostic that states the opposite of
    /// what happened is worse than none: the reader either writes a workaround
    /// for a problem that does not exist, or distrusts a correct result.
    /// `params.rs` asks exactly this conjunction before recording `unfoldable`;
    /// one spelling means the warning and the escalation cannot disagree.
    pub(crate) fn keeps_default(&self) -> bool {
        Self::keeps_default_of(
            self.value,
            self.fill.as_ref(),
            self.str.as_ref(),
            self.bits.as_ref(),
        ) && self.array.is_none()
    }

    /// [`Self::keeps_default`] on the three channels before the record exists —
    /// the named-connection arm decides inside a closure that PRODUCES `value`,
    /// so it cannot ask the record. Sharing the conjunction is the point: split
    /// across two `if`s in two files it is four places to forget a channel.
    /// ⚠️ FOUR channels, not three. `bits` became an applying channel when the wide
    /// override landed, and leaving it out of this conjunction is what made
    /// `#(.K(128'hdead…))` warn *"not a constant; default kept"* and then error, about
    /// an override that is a constant and is now applied. One spelling is the point —
    /// `params.rs`'s `has_applied_override` asks the same four.
    pub(crate) fn keeps_default_of(
        value: Option<i64>,
        fill: Option<&(ast::IntLitKind, String)>,
        text: Option<&String>,
        bits: Option<&ir::ConstVal>,
    ) -> bool {
        value.is_none() && fill.is_none() && text.is_none() && bits.is_none()
    }
}

/// Build the module-name map + the declaration-ordered list. First decl wins on a
/// duplicate name (caller warns). Deterministic: single pass over `unit.items`.
pub(crate) fn build_module_map(unit: &ast::SourceUnit) -> (ModuleMap<'_>, Vec<&ast::ModuleDecl>) {
    let mut map = ModuleMap {
        by_name: BTreeMap::new(),
        order: Vec::new(),
    };
    for it in &unit.items {
        if let ast::TopItem::Module(m) = it {
            let idx = map.order.len();
            map.by_name.entry(m.name.name.as_str()).or_insert((m, idx));
            map.order.push(m);
        }
    }
    let order = map.order.clone();
    (map, order)
}

/// Collect every module name instantiated ANYWHERE in `order` — directly in a
/// module body OR nested inside a `generate` construct — restricted to names that
/// resolve to a known module (an unknown name is an instantiation error surfaced
/// later in the recursion). The set of modules NOT in here is the ROOT set.
/// Descending generates is load-bearing: a module instantiated ONLY inside a
/// `generate` is still instantiated, so it must not also be elaborated as a
/// spurious extra root (which would double-lower its body). Deterministic
/// (declaration-order walk into a `BTreeSet`).
pub(crate) fn collect_instantiated<'a>(
    map: &ModuleMap<'a>,
    order: &[&'a ast::ModuleDecl],
    nr: &lexscope::Bindings,
) -> std::collections::BTreeSet<&'a str> {
    fn from_item<'a>(
        item: &'a ast::ModuleItem,
        map: &ModuleMap<'a>,
        nr: &lexscope::Bindings,
        set: &mut std::collections::BTreeSet<&'a str>,
    ) {
        match item {
            ast::ModuleItem::Instance(inst) => {
                // Q-NAMERES S1: the module the record says this name instantiates.
                if let Some(m) = nr.module(inst.module_name.id, &map.order) {
                    set.insert(m.name.name.as_str());
                }
            }
            ast::ModuleItem::Generate(g) => {
                for gi in &g.items {
                    from_genitem(gi, map, nr, set);
                }
            }
            _ => {}
        }
    }
    fn from_genitem<'a>(
        gi: &'a ast::GenItem,
        map: &ModuleMap<'a>,
        nr: &lexscope::Bindings,
        set: &mut std::collections::BTreeSet<&'a str>,
    ) {
        match gi {
            ast::GenItem::Item(boxed) => from_item(boxed, map, nr, set),
            ast::GenItem::For { body, .. } => {
                for g in body {
                    from_genitem(g, map, nr, set);
                }
            }
            ast::GenItem::Block { items, .. } => {
                for g in items {
                    from_genitem(g, map, nr, set);
                }
            }
            ast::GenItem::If { then_b, else_b, .. } => {
                for g in then_b.iter().chain(else_b) {
                    from_genitem(g, map, nr, set);
                }
            }
            ast::GenItem::Case { items, .. } => {
                for ci in items {
                    let body = match ci {
                        ast::GenCaseItem::Match { body, .. } => body,
                        ast::GenCaseItem::Default { body, .. } => body,
                    };
                    for g in body {
                        from_genitem(g, map, nr, set);
                    }
                }
            }
        }
    }
    let mut set = std::collections::BTreeSet::new();
    for m in order {
        for item in &m.body {
            from_item(item, map, nr, &mut set);
        }
    }
    set
}

/// Collect every design-unit name instantiated anywhere in `unit` — directly in
/// a module body or nested inside `generate` — WITHOUT resolving against a
/// module map (unresolved names are exactly what a worklib closure walk needs:
/// they may live in another compilation unit). Interface instances surface here
/// too (they parse as `ModuleItem::Instance`). Deterministic (decl-order walk
/// into a `BTreeSet`).
pub fn instantiated_names(unit: &ast::SourceUnit) -> std::collections::BTreeSet<String> {
    fn from_item(item: &ast::ModuleItem, set: &mut std::collections::BTreeSet<String>) {
        match item {
            ast::ModuleItem::Instance(inst) => {
                set.insert(inst.module_name.name.clone());
            }
            ast::ModuleItem::Generate(g) => {
                for gi in &g.items {
                    from_genitem(gi, set);
                }
            }
            _ => {}
        }
    }
    fn from_genitem(gi: &ast::GenItem, set: &mut std::collections::BTreeSet<String>) {
        match gi {
            ast::GenItem::Item(boxed) => from_item(boxed, set),
            ast::GenItem::For { body, .. } => {
                for g in body {
                    from_genitem(g, set);
                }
            }
            ast::GenItem::Block { items, .. } => {
                for g in items {
                    from_genitem(g, set);
                }
            }
            ast::GenItem::If { then_b, else_b, .. } => {
                for g in then_b.iter().chain(else_b) {
                    from_genitem(g, set);
                }
            }
            ast::GenItem::Case { items, .. } => {
                for ci in items {
                    let body = match ci {
                        ast::GenCaseItem::Match { body, .. } => body,
                        ast::GenCaseItem::Default { body, .. } => body,
                    };
                    for g in body {
                        from_genitem(g, set);
                    }
                }
            }
        }
    }
    let mut set = std::collections::BTreeSet::new();
    for it in &unit.items {
        let body = match it {
            ast::TopItem::Module(m) => &m.body,
            ast::TopItem::Interface(m) => &m.body,
            _ => continue,
        };
        for item in body {
            from_item(item, &mut set);
        }
    }
    set
}

/// Pick ALL TOP (root) modules: every module never instantiated by another, in
/// DECLARATION order (deterministic flat-IR layout). IEEE 1364 / iverilog
/// elaborate every uninstantiated module as an independent root, so two
/// independent top modules both simulate — the old single-pick dropped all but
/// the last-declared. A duplicate module name yields at most one root, resolved
/// to its canonical (first-declared) decl via `map` so a root never diverges from
/// how the same name is instantiated elsewhere. Degenerate (every module
/// instantiated — a cycle or a pure library, so the set is empty): fall back to
/// the last-declared single module so `run` still produces IR. Deterministic.
pub(crate) fn pick_roots<'a>(
    map: &ModuleMap<'a>,
    order: &[&'a ast::ModuleDecl],
    bind_checkers: &std::collections::BTreeSet<String>,
    nr: &lexscope::Bindings,
) -> Vec<&'a ast::ModuleDecl> {
    let instantiated = collect_instantiated(map, order, nr);
    let canon = |name: &str, fallback: &'a ast::ModuleDecl| -> &'a ast::ModuleDecl {
        map.by_name.get(name).map(|(d, _)| *d).unwrap_or(fallback)
    };
    let mut roots: Vec<&ast::ModuleDecl> = Vec::new();
    let mut added: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for m in order {
        let name = m.name.name.as_str();
        // Round-9: a module attached ONLY via `bind` is not instantiated in any
        // body, so it would otherwise be picked as a spurious extra root (a
        // second, floating-port `$scope`). Exclude the bind-checker names.
        if instantiated.contains(name) || bind_checkers.contains(name) || !added.insert(name) {
            continue;
        }
        roots.push(canon(name, m));
    }
    if roots.is_empty() {
        if let Some(m) = order.last() {
            roots.push(canon(m.name.name.as_str(), m));
        }
    }
    roots
}
