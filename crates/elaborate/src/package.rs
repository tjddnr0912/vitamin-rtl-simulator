//! packages / imports — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;
use pkg_body_scope::rtn_declared_names;

/// IEEE §26.3: is `func` FREE-NAME CLOSED — safe to frame-lower for a package-scoped
/// call `pkg::f(args)`? True iff every bare identifier it reads is one of its own
/// formals or body-locals or a same-package CONSTANT, every name it writes is a formal
/// or body-local, and every call it makes is to a same-package SUBROUTINE.
///
/// ⚠️ This used to say "SELF-CONTAINED, straight-line … its body has no control flow",
/// and both halves are now false. The no-control-flow clause was never a
/// name-resolution property — the frame path this routes through lowers arbitrary
/// CFGs, exactly as it does for a bare-name imported function — and the nested-call
/// clause fell once a package routine's body began resolving in its own package
/// (`resolve_rtn_key`). What survives is the free-name closure, which is the whole
/// reason the check exists: a free name would be resolved in the CALLER's module scope.
///
/// Applied to the ROOT is not enough — `inject_pkg_callees` walks the TRANSITIVE
/// callee set, so it applies this to every callee it injects and refuses the ones that
/// fail (a sibling with a free name bound that name to a caller net, silently).
pub(crate) fn pkg_task_self_contained(
    task: &ast::TaskDef,
    pkg_const_names: &std::collections::BTreeSet<String>,
    pkg_var_names: &std::collections::BTreeSet<String>,
    pkg_rtn_names: &std::collections::BTreeSet<String>,
) -> bool {
    Elaborator::task_self_contained_impl(task, pkg_const_names, pkg_var_names, pkg_rtn_names)
}

pub(crate) fn pkg_func_self_contained(
    func: &ast::FunctionDef,
    pkg_const_names: &std::collections::BTreeSet<String>,
    pkg_var_names: &std::collections::BTreeSet<String>,
    pkg_rtn_names: &std::collections::BTreeSet<String>,
) -> bool {
    // WRITE set: names a statement may assign to — the function's own
    // formals / locals plus its return-by-name (`rtn_declared_names`, the one
    // construction of that set), PLUS the package's own VARIABLES: the body
    // resolves those in the package's scope now (`pkg_body_scope.rs`), and what a
    // write to one does is the frame lane's own rule (a frame FUNCTION refuses a
    // write outside its frame, a task performs it), the same rule the bare
    // imported spelling gets. A package const / enum label is NOT writable, so it
    // stays out of this set (writing one is loud).
    let names: std::collections::BTreeSet<String> = rtn_declared_names(
        &func.ports,
        &func.body_decls,
        &func.body_enums,
        &func.body,
        Some(&func.name.name),
    )
    .union(pkg_var_names)
    .cloned()
    .collect();
    // READ set: the write set PLUS same-package constants (enum labels +
    // localparams). Round-9 PKG2: a body may READ a bare `C`/`D` that is an
    // enum label of the SAME package as the function (frame-body lowering
    // injects those consts under the `$func$pkg::name` scope so the bare name
    // resolves to the package version — see `push_pkg_consts_scoped`). A local
    // that shadows a same-name pkg const still wins (it is in `names`).
    let read_names: std::collections::BTreeSet<String> =
        names.union(pkg_const_names).cloned().collect();
    pkg_decls_pure(&func.body_decls, &read_names, pkg_rtn_names)
        && pkg_stmt_pure_with(&func.body, &names, &read_names, pkg_rtn_names)
}

/// Free-name-closed check over a DECLARATION LIST's initializers — a `begin` block's
/// `decls` and a routine's own `body_decls`.
///
/// An initializer is an ordinary READ expression: `int y = zz + 1;` names `zz` exactly
/// as `y = zz + 1;` does, and admitting the first while refusing the second is how a
/// free name reaches the frame body and binds to the CALLING module's net. The
/// statement walk never saw a declaration, so this is the half that was missing.
pub(crate) fn pkg_decls_pure(
    decls: &[ast::NetVarDecl],
    read: &std::collections::BTreeSet<String>,
    rtns: &std::collections::BTreeSet<String>,
) -> bool {
    decls.iter().all(|d| {
        d.names.iter().all(|n| {
            n.init
                .as_ref()
                .is_none_or(|e| pkg_expr_pure_with(e, read, rtns))
        })
    })
}

/// Free-name-closed check for one statement (see `pkg_func_self_contained`).
/// `write` = assignable names; `read` = readable names (write set ∪ same-package
/// consts).
/// Free-name-closed check over the FULL statement set, plus the same-package routines a
/// nested call may target.
///
/// ⚠️ The straight-line restriction this replaces was never about name resolution.
/// It read "no control flow", and the message told users to `import pkg::*` instead
/// — but the frame path this routes through lowers arbitrary CFGs (it is the same
/// path a bare-name imported function takes, `if`/`for` and all). What actually
/// mattered was the FREE-NAME closure, and that is checked here as before.
pub(crate) fn pkg_stmt_pure_with(
    s: &ast::Stmt,
    write: &std::collections::BTreeSet<String>,
    read: &std::collections::BTreeSet<String>,
    rtns: &std::collections::BTreeSet<String>,
) -> bool {
    let ep = |e: &ast::Expr| pkg_expr_pure_with(e, read, rtns);
    let sp = |st: &ast::Stmt| pkg_stmt_pure_with(st, write, read, rtns);
    use ast::Stmt as S;
    match s {
        S::If {
            cond,
            then_s,
            else_s,
            ..
        } => ep(cond) && sp(then_s) && else_s.as_ref().is_none_or(|e| sp(e)),
        S::Case {
            scrutinee, items, ..
        } => {
            ep(scrutinee)
                && items.iter().all(|it| match it {
                    ast::CaseItem::Match { labels, body, .. } => labels.iter().all(&ep) && sp(body),
                    ast::CaseItem::Default { body, .. } => sp(body),
                })
        }
        S::For {
            init,
            cond,
            step,
            body,
            ..
        } => sp(init) && ep(cond) && sp(step) && sp(body),
        S::While { cond, body, .. } => ep(cond) && sp(body),
        S::Repeat { count, body, .. } => ep(count) && sp(body),
        S::UserTaskCall { name, args, .. } => {
            name.segments.len() == 1
                && rtns.contains(&name.segments[0].name)
                && args.iter().all(&ep)
        }
        // Everything else keeps the conservative original rule (a `Block`, a
        // `Return`, a blocking `=`, and nothing more).
        _ => pkg_stmt_pure_orig(s, write, read, rtns),
    }
}

fn pkg_stmt_pure_orig(
    s: &ast::Stmt,
    write: &std::collections::BTreeSet<String>,
    read: &std::collections::BTreeSet<String>,
    rtns: &std::collections::BTreeSet<String>,
) -> bool {
    let pkg_expr_pure =
        |e: &ast::Expr, n: &std::collections::BTreeSet<String>| pkg_expr_pure_with(e, n, rtns);
    let pkg_stmt_pure =
        |st: &ast::Stmt,
         w: &std::collections::BTreeSet<String>,
         r: &std::collections::BTreeSet<String>| { pkg_stmt_pure_with(st, w, r, rtns) };
    use ast::Stmt::*;
    match s {
        // The block's own `decls` initializers are READ expressions under the same
        // sets — see [`pkg_decls_pure`].
        Block { decls, stmts, .. } => {
            pkg_decls_pure(decls, read, rtns)
                && stmts.iter().all(|st| pkg_stmt_pure(st, write, read))
        }
        Return { value: Some(e), .. } => pkg_expr_pure(e, read),
        Return { value: None, .. } => true,
        // Only a BLOCKING `=` (a local / function-name assignment) is foldable; a
        // non-blocking `<=` in a function is illegal, and delay / intra-event is not
        // straight-line.
        Blocking {
            lhs,
            rhs,
            delay,
            event,
            ..
        } => {
            delay.is_none()
                && event.is_none()
                && pkg_lvalue_pure(lhs, write, read)
                && pkg_expr_pure(rhs, read)
        }
        // Control flow, `<=`, task calls, timing, force / assert, etc. → NOT
        // pure-inlinable (conservative: a construct not listed here is loud).
        _ => false,
    }
}

/// Free-name-closed check for an expression (see `pkg_func_self_contained`). A bare
/// name must be a formal / body-local; nested USER calls and exotic nodes are rejected.
pub(crate) fn pkg_expr_pure(e: &ast::Expr, names: &std::collections::BTreeSet<String>) -> bool {
    pkg_expr_pure_with(e, names, &std::collections::BTreeSet::new())
}

/// [`pkg_expr_pure`], plus a set of same-package ROUTINE names a nested call may
/// target. A call used to be rejected outright because the callee would have been
/// resolved in the CALLER's module scope; `resolve_rtn_key` now resolves it in the
/// package, so a nested same-package call is as safe as a bare-name one.
pub(crate) fn pkg_expr_pure_with(
    e: &ast::Expr,
    names: &std::collections::BTreeSet<String>,
    rtns: &std::collections::BTreeSet<String>,
) -> bool {
    if let ast::ExprKind::Call { name, args } = &e.kind {
        return name.segments.len() == 1
            && rtns.contains(&name.segments[0].name)
            && args.iter().all(|a| pkg_expr_pure_with(a, names, rtns));
    }
    pkg_expr_pure_inner(e, names, rtns)
}

fn pkg_expr_pure_inner(
    e: &ast::Expr,
    names: &std::collections::BTreeSet<String>,
    rtns: &std::collections::BTreeSet<String>,
) -> bool {
    let pkg_expr_pure = |e: &ast::Expr, names: &std::collections::BTreeSet<String>| {
        pkg_expr_pure_with(e, names, rtns)
    };
    use ast::ExprKind::*;
    match &e.kind {
        IntLit { .. } | RealLit { .. } | StrLit { .. } => true,
        // A package-scoped `pkg::CONST` / `pkg::var` read resolves to a single global
        // net — unambiguous and collision-free in any caller scope.
        PkgScoped { .. } => true,
        Ident(p) => p.segments.len() == 1 && names.contains(&p.segments[0].name),
        Unary { operand, .. } => pkg_expr_pure(operand, names),
        Binary { lhs, rhs, .. } => pkg_expr_pure(lhs, names) && pkg_expr_pure(rhs, names),
        Ternary {
            cond,
            then_e,
            else_e,
        } => {
            pkg_expr_pure(cond, names)
                && pkg_expr_pure(then_e, names)
                && pkg_expr_pure(else_e, names)
        }
        BitSelect { base, index } => pkg_expr_pure(base, names) && pkg_expr_pure(index, names),
        PartSelect { base, msb, lsb } => {
            pkg_expr_pure(base, names) && pkg_expr_pure(msb, names) && pkg_expr_pure(lsb, names)
        }
        IndexedPart {
            base,
            offset,
            width,
            ..
        } => {
            pkg_expr_pure(base, names)
                && pkg_expr_pure(offset, names)
                && pkg_expr_pure(width, names)
        }
        Concat { parts } => parts.iter().all(|p| pkg_expr_pure(p, names)),
        Replicate { count, value } => {
            pkg_expr_pure(count, names) && value.iter().all(|v| pkg_expr_pure(v, names))
        }
        Paren { inner } => pkg_expr_pure(inner, names),
        MinTypMax { typ, .. } => pkg_expr_pure(typ, names),
        Cast { expr, .. } => pkg_expr_pure(expr, names),
        // A `$sys` call ($signed/$clog2/$bits/…) is a pure function of its args.
        SysCall { args, .. } => args.iter().all(|a| pkg_expr_pure(a, names)),
        // A nested USER call, `new`, randomize, dist, `$`-in-queue, etc. make the
        // function non-self-contained (or need a frame) → NOT pure-inlinable.
        _ => false,
    }
}

/// Free-name-closed check for an assignment target (see `pkg_func_self_contained`).
/// The write TARGET (base ident) must be a formal/local (`write`); index /
/// select sub-expressions are ordinary reads (`read` = write ∪ same-pkg consts,
/// so e.g. `arr[C] = ..` with `C` a package const is allowed).
pub(crate) fn pkg_lvalue_pure(
    lv: &ast::Lvalue,
    write: &std::collections::BTreeSet<String>,
    read: &std::collections::BTreeSet<String>,
) -> bool {
    match lv {
        ast::Lvalue::Ident(p) => p.segments.len() == 1 && write.contains(&p.segments[0].name),
        ast::Lvalue::BitSelect { base, index, .. } => {
            pkg_lvalue_pure(base, write, read) && pkg_expr_pure(index, read)
        }
        ast::Lvalue::PartSelect { base, msb, lsb, .. } => {
            pkg_lvalue_pure(base, write, read)
                && pkg_expr_pure(msb, read)
                && pkg_expr_pure(lsb, read)
        }
        ast::Lvalue::IndexedPart {
            base,
            offset,
            width,
            ..
        } => {
            pkg_lvalue_pure(base, write, read)
                && pkg_expr_pure(offset, read)
                && pkg_expr_pure(width, read)
        }
        ast::Lvalue::Concat { .. } | ast::Lvalue::Error(_) => false,
    }
}

/// An import scope's explicitly imported names: key → (package, written in this
/// scope rather than `$unit`). See [`Elaborator::apply_import_consts`].
pub(crate) type ExplicitImports = Keyed<(String, bool)>;

/// An import scope's wildcard-bound names: key → (origin package, the binding
/// import's position segment). The package is `""` once two wildcards of different
/// packages offered the name (ambiguous). The segment is [`ImportSite::seg`] (`None`
/// for a `$unit` import). See [`Elaborator::apply_import_consts`].
pub(crate) type WildcardOrigins = Keyed<(String, Option<usize>)>;

/// Where an import is written, for [`Elaborator::apply_import_consts`].
#[derive(Clone, Copy)]
pub(crate) enum ImportSite {
    /// A compilation-unit import: an OUTER scope of the importing one (a local
    /// declaration shadows it — explicit or wildcard — with no error, both oracles;
    /// §26.3's collision rule is for one scope).
    Unit,
    /// Written in a module or interface (its header, its body, or a bare `generate`
    /// region), at this position segment ([`import_segment`]).
    Module(usize),
    /// Written in a package body, at this position segment.
    Package(usize),
}

impl ImportSite {
    fn seg(self) -> Option<usize> {
        match self {
            ImportSite::Unit => None,
            ImportSite::Module(g) | ImportSite::Package(g) => Some(g),
        }
    }
}

/// What a wildcard import finds already recorded for a key ([`wildcard_prior`]).
enum WildcardPrior {
    /// Nothing: the import binds the name.
    Fresh,
    /// Already ambiguous: the name stays unbound.
    Ambiguous,
    /// The same package (a re-import): idempotent.
    SamePackage,
    /// Another package's wildcard bound it: ambiguous from here on. `adjacent` =
    /// no item of the scope lies between the two imports ([`imports_adjacent`]).
    Other { adjacent: bool },
}

/// IEEE 1800 §26.3 gives an import a POSITION: a name referenced between two wildcard
/// imports is bound by the first one, and the later import no longer makes it
/// ambiguous. Two imports in the same position segment (no item of the scope between
/// them) are told apart from two with an item between; a `$unit` import has no
/// segment and counts as adjacent (its spans are not compared, see
/// [`scope_item_starts`]).
fn imports_adjacent(first: Option<usize>, second: Option<usize>) -> bool {
    !matches!((first, second), (Some(a), Some(b)) if a != b)
}

/// The wildcard state a wildcard import of package `pkg` at `site` meets at `key`.
/// In a PACKAGE body an earlier wildcard across an item counts as `Fresh`: the package
/// kept one state per import before §2 🆕 U, so the second import bound the name over
/// the first, and across an item that is kept exactly — the LATER package wins, right
/// only where the values agree (`import pa::*; localparam int A = P; import pb::*;
/// localparam int B = P;`: both `P = 3` gives `A=3 B=3` as PRE and all three oracles;
/// `pb::P = 5` gives `B=5` where all three oracles print `B=3`). A module keeps its
/// per-instance state and the first package's binding, see
/// [`Elaborator::apply_import_consts`].
fn wildcard_prior(
    wc_origin: &WildcardOrigins,
    key: &NewKey,
    pkg: &str,
    site: ImportSite,
) -> WildcardPrior {
    let Some((prev, prev_seg)) = wc_origin.get_new(key) else {
        return WildcardPrior::Fresh;
    };
    let adjacent = imports_adjacent(*prev_seg, site.seg());
    if !adjacent && matches!(site, ImportSite::Package(_)) {
        WildcardPrior::Fresh
    } else if prev.is_empty() {
        WildcardPrior::Ambiguous
    } else if prev == pkg {
        WildcardPrior::SamePackage
    } else {
        WildcardPrior::Other { adjacent }
    }
}

/// The start offset of one module item, for [`scope_item_starts`].
fn module_item_lo(it: &ast::ModuleItem) -> u32 {
    use ast::ModuleItem as M;
    match it {
        M::NetVar(d) => d.span.lo,
        M::Param(p) => p.span.lo,
        M::PortDecl(d) => d.span.lo,
        M::ContAssign(c) => c.span.lo,
        M::Proc(p) => p.span.lo,
        M::Instance(i) => i.span.lo,
        M::Generate(g) => g.span.lo,
        M::Genvar { span, .. } => span.lo,
        M::Func(f) => f.span.lo,
        M::Task(t) => t.span.lo,
        M::Defparam(d) => d.span.lo,
        M::Typedef(t) => t.span.lo,
        M::Import(i) => i.span.lo,
        M::Modport(m) => m.span.lo,
        M::SequenceDecl(d) => d.span.lo,
        M::PropertyDecl(d) => d.span.lo,
        M::Covergroup(c) => c.span.lo,
        M::CoverInstance(c) => c.span.lo,
        M::Class(c) => c.span.lo,
        M::LetDecl(l) => l.span.lo,
        M::DefaultDisableIff(e) => e.span.lo,
        M::Clocking(c) => c.span.lo,
        M::Error(span) => span.lo,
    }
}

/// §2 🆕 U, §26.3 position: the sorted start offsets of a scope's OWN non-import
/// items — its header parameters, its ports, its body items, and the direct items of
/// a bare `generate … endgenerate` region (not a scope, §27.3; its imports are the
/// scope's). An import's position segment is the number of these that start before
/// it. An item the parser copied in from the compilation unit (`inject_cu_items`)
/// lies outside the declaration's span and is left out, so every offset compared
/// comes from the one preprocessed buffer that holds this declaration.
pub(crate) fn scope_item_starts(decl: &ast::ModuleDecl) -> Vec<u32> {
    let mut v: Vec<u32> = decl.params.iter().map(|p| p.span.lo).collect();
    match &decl.ports {
        ast::PortList::Ansi(ps) => v.extend(ps.iter().map(|p| p.span.lo)),
        ast::PortList::NonAnsi(ns) => v.extend(ns.iter().map(|n| n.span.lo)),
        ast::PortList::None => {}
    }
    for it in &decl.body {
        match it {
            ast::ModuleItem::Import(_) => {}
            ast::ModuleItem::Generate(g) => {
                for gi in &g.items {
                    match gi {
                        ast::GenItem::Item(b) => {
                            if !matches!(**b, ast::ModuleItem::Import(_)) {
                                v.push(module_item_lo(b));
                            }
                        }
                        ast::GenItem::For { span, .. }
                        | ast::GenItem::If { span, .. }
                        | ast::GenItem::Case { span, .. }
                        | ast::GenItem::Block { span, .. } => v.push(span.lo),
                    }
                }
            }
            other => v.push(module_item_lo(other)),
        }
    }
    v.retain(|&lo| lo >= decl.span.lo && lo < decl.span.hi);
    v.sort_unstable();
    v
}

/// The position segment of an import written in a scope whose
/// [`scope_item_starts`] are `starts`.
pub(crate) fn import_segment(starts: &[u32], imp: &ast::ImportDecl) -> usize {
    starts.partition_point(|&lo| lo < imp.span.lo)
}

/// What `push_pkg_consts_*` hands back for the unwind: the previous `params` and
/// `param_meta` entries of every constant it injected, newest last.
type SavedPkgConsts = (
    Vec<(NewKey, Option<i64>)>,
    Vec<(NewKey, Option<(u32, bool)>)>,
);

impl Elaborator<'_> {
    /// Round-9 PKG2: register a package's constants (enum labels + localparams)
    /// as params under the CURRENT scope so a frame-lowered `pkg::fn` body can
    /// READ a bare same-package name (`C`, `D`) that resolves to `pkg::C` /
    /// `pkg::D`. Mirrors `push_body_enum_labels` (scoped registration +
    /// `restore_params` unwind) and `apply_import_consts` (also seeds
    /// `param_meta` for the declared width, so the framed body matches the
    /// bare-import call byte-for-byte). Skips any name that is one of the
    /// function's own formals / locals / return-name: a formal is a NET,
    /// resolved AFTER params, so an injected same-name const would shadow it —
    /// skipping keeps the local winning. Returns (param save-list, param_meta
    /// save-list) for the caller to unwind in reverse.
    #[allow(clippy::type_complexity)]
    pub(crate) fn push_pkg_consts_scoped(
        &mut self,
        pkg: &str,
        func: &ast::FunctionDef,
    ) -> SavedPkgConsts {
        // Skip-set = formals + body-local decls + the function's own name (return by
        // name) — `rtn_declared_names`, the same set `pkg_func_self_contained` uses.
        let skip = rtn_declared_names(
            &func.ports,
            &func.body_decls,
            &func.body_enums,
            &func.body,
            Some(&func.name.name),
        );
        self.push_pkg_consts_skipping(pkg, &skip)
    }

    /// [`Self::push_pkg_consts_scoped`] for a TASK — a task has no return-by-name, so
    /// its own name is not in the skip set.
    pub(crate) fn push_pkg_consts_task(
        &mut self,
        pkg: &str,
        task: &ast::TaskDef,
    ) -> SavedPkgConsts {
        let skip = rtn_declared_names(
            &task.ports,
            &task.body_decls,
            &task.body_enums,
            &task.body,
            None,
        );
        self.push_pkg_consts_skipping(pkg, &skip)
    }

    fn push_pkg_consts_skipping(
        &mut self,
        pkg: &str,
        skip: &std::collections::BTreeSet<String>,
    ) -> SavedPkgConsts {
        let mut saved_p = Vec::new();
        let mut saved_m = Vec::new();
        let consts = match self.pkg_consts.get(pkg) {
            Some(c) => c.clone(),
            None => return (saved_p, saved_m),
        };
        let metas = self.pkg_const_meta.get(pkg).cloned().unwrap_or_default();
        for (cname, &v) in &consts {
            if skip.contains(cname) {
                continue;
            }
            let key = self.lex.new_key(&Decl::alias(cname));
            saved_p.push((key.clone(), self.bind_param_value(key.clone(), v)));
            if let Some(&m) = metas.get(cname) {
                saved_m.push((key.clone(), self.set_meta(key, m)));
            }
        }
        // The wide side map gets the same scoped registration. `wide_param_bits` is
        // FQ-keyed and a package function's prefix is its own, so no unwind list is
        // needed — but the skip set still applies: a formal of the same name is a NET
        // and must keep winning.
        let wides: Vec<(String, ir::ConstVal)> = self
            .pkg_wide_bits
            .get(pkg)
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        for (cname, cv) in wides {
            if skip.contains(&cname) {
                continue;
            }
            let key = self.lex.new_key(&Decl::alias(&cname));
            self.set_wide_raw(key, cv);
        }
        (saved_p, saved_m)
    }

    /// A2b-prereq (adversarial diff F2): true iff a DOTTED (multi-segment)
    /// name's symbols hit lands on a package-variable IMPORT alias. An import
    /// is a lexical binding for the BARE name only (IEEE §26.3) — a dotted
    /// path resolving through one (possible only at the outermost bare-key
    /// candidate of the scope walk) is an illegal hierarchical access and
    /// must be treated as a MISS by the dotted-name consumers, so the
    /// reference stays loud. Single-segment lookups never call this.
    pub(crate) fn dotted_hit_is_pkg_alias(&self, joined: &str) -> bool {
        !self.pkg_var_aliases.has_no_key()
            && self
                .walk_key_net(&crate::lexscope::Use::spelt(joined))
                .is_some_and(|k| self.pkg_var_aliases.contains_found(&k))
    }

    /// A2b-prereq (adversarial sound S1/S2): true iff a BARE name's innermost
    /// symbols hit is a package-variable import alias that a local CONSTANT
    /// shadows — a param/localparam/enum label (live `params` binding) or a
    /// declared genvar (persistent record; its `params` binding is
    /// unroll-transient). Such a name must never resolve to the package net:
    /// reads see the constant, so a write/array-view resolving the alias
    /// would be a SILENT divergence. Callers turn a `true` into a loud path.
    pub(crate) fn bare_hit_is_shadowed_pkg_alias(&self, u: &crate::lexscope::Use<'_>) -> bool {
        !self.pkg_var_aliases.has_no_key()
            && self
                .walk_key_net(u)
                .is_some_and(|k| self.pkg_var_aliases.contains_found(&k))
            && (self.lookup_scoped(u).is_some() || self.walk_key_genvar(u).is_some())
    }

    /// Does `base` (a part/indexed-select base) peel through ≥1 array-element
    /// `BitSelect` to an explicit `pkg::name` root? Such a package array-element
    /// SUB-select (`pkg::mem[i][m:l]`) has offset-normalization edge cases —
    /// nested non-zero-LSB packed dims resolve against the whole-net range, not
    /// the residual element range — that v1 does not handle correctly. It is LOUD
    /// (exactly as on the base before package array elements could lower at all),
    /// never silently mis-normalized. A DIRECT `pkg::vec[m:l]` (0 peels) or a
    /// LOCAL base yields false and lowers normally.
    pub(crate) fn is_pkg_array_elem_subselect(&self, base: &ast::Expr) -> bool {
        let mut cur = base;
        let mut peeled = false;
        loop {
            match &cur.kind {
                ast::ExprKind::Paren { inner } => cur = inner,
                ast::ExprKind::BitSelect { base, .. } => {
                    peeled = true;
                    cur = base;
                }
                ast::ExprKind::PkgScoped { .. } => {
                    return peeled && self.pkg_scoped_var_net(cur).is_some();
                }
                _ => return false,
            }
        }
    }

    /// Resolve an explicitly package-scoped base `pkg::name` to its package-level
    /// VARIABLE net, if it names one. Mirrors the const-vs-var precedence of the
    /// `PkgScoped` expr arm (`lower_expr`): a package CONSTANT (param/enum-label)
    /// is a value, not a net, so it is NOT resolved here (returns `None` → the
    /// select chain bails and the scalar lane const-folds it). Explicit `::`
    /// qualification carries no shadowing ambiguity, so — unlike the bare/dotted
    /// `Ident` arms — there is no alias guard. Read-only: `pkg::arr[i]` is a legal
    /// rvalue select (iverilog-pinned), while writing a package variable
    /// (`pkg::arr[i] = …`) is rejected at parse (matches iverilog).
    pub(crate) fn pkg_scoped_var_net(&self, e: &ast::Expr) -> Option<u32> {
        let ast::ExprKind::PkgScoped { pkg, name } = &e.kind else {
            return None;
        };
        if self
            .nr
            .pkg_get(&self.pkg_consts, &pkg.name, &name.name)
            .is_some()
        {
            return None;
        }
        self.nr
            .pkg_get(&self.pkg_vars, &pkg.name, &name.name)
            .copied()
    }

    // ── v7 P2-D packages (IR-0 — elaborate-side symbol flattening) ──
    /// Fold one package body: params/localparams + enum labels (decl order,
    /// package-local visibility) into `pkg_consts`; clone funcs/tasks into
    /// `pkg_funcs`/`pkg_tasks`; lower VARIABLE declarations (incl. desugared
    /// array parameters) to nets under the reserved `$pkg$<pkg>` scope and
    /// flush their collected decl-inits as the package's own §6.8 pre-sweep
    /// `initial` (A2b — see `elaborate_pkg_netvar`). Anything else
    /// (cont-assigns / procs / package-internal imports) is loud.
    pub(crate) fn elaborate_package(&mut self, pm: &ast::ModuleDecl) {
        let pkg = pm.name.name.clone();
        // fold under a synthetic scope so the package's own params resolve
        // while folding later ones (`localparam L2 = W * 2`).
        let saved_prefix = self.lex.scope_swap_pkg(&pkg);
        let mut saved: Vec<(NewKey, Option<i64>)> = Vec::new();
        // Parallel to `saved`: param_meta entries for THIS package's params, made
        // live during the fold so an intra-package alias/expression resolves a
        // sibling param's (width, signed), then restored (no cross-scope pollution).
        let mut saved_meta: Vec<(NewKey, Option<(u32, bool)>)> = Vec::new();
        // §3 ⑨: the string / real twins of `saved`+`consts`. Same two jobs — made LIVE
        // during this package's fold so an intra-package sibling reference resolves
        // (`parameter real R2 = R*2.0;`, `parameter SI = (S=="AUTO") ? "RED" : S;`), then
        // restored so a module-scope name of the same spelling is untouched; and
        // collected for the flush into the per-package maps the readers consult.
        let mut saved_real: Vec<(NewKey, Option<RealConst>)> = Vec::new();
        let mut saved_str: Vec<(NewKey, Option<String>)> = Vec::new();
        let mut saved_wide: Vec<(NewKey, Option<ir::ConstVal>)> = Vec::new();
        let mut consts: BTreeMap<String, i64> = BTreeMap::new();
        let mut real_vals: BTreeMap<String, RealConst> = BTreeMap::new();
        let mut str_vals: BTreeMap<String, String> = BTreeMap::new();
        let mut wide_vals: BTreeMap<String, ir::ConstVal> = BTreeMap::new();
        // Every parameter name in this body, whatever domain it folded into — see
        // `elaborate_pkg_netvar`. Kept beside the three value maps rather than derived
        // from them, so a future fourth domain has one obvious place to register.
        let mut param_names: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        // V33-3 (DIAGNOSTIC ONLY): which of this package's consts are enum LABELS, and
        // which enum declared each — flushed to `pkg_enum_labels` so the `pk::LA.name()`
        // message can say what the author actually wrote (and name the type to declare)
        // instead of describing a chained string method.
        let mut enum_labels: BTreeMap<String, String> = BTreeMap::new();
        // Declared `(width, signed)` per PARAM const (flushed to
        // `pkg_const_meta`) so a `pkg::x` / bare-imported read gets its true
        // self-width in a concat/replication (see the field doc).
        let mut const_meta: BTreeMap<String, (u32, bool)> = BTreeMap::new();
        // The DECLARED range per PARAM const (flushed to `pkg_const_range`), so a
        // select of this constant — in any scope, by any spelling — can normalize
        // against the declaration instead of reading raw internal bits.
        let mut const_range: BTreeMap<String, DeclRange> = BTreeMap::new();
        // …and made LIVE during this package's own fold, exactly as `param_meta` is
        // above, so an intra-package sibling (`parameter Q = W[7:0];`) folds. Same
        // save/restore discipline: a module-scope name of the same spelling must not
        // inherit this package's declared range.
        let mut saved_range: Vec<(NewKey, Option<DeclRange>)> = Vec::new();
        let mut vars: BTreeMap<String, u32> = BTreeMap::new();
        // GAP-G: const array-parameter element values for this package (name →
        // elements), the package-scope twin of `array_const_vals`. Flushed into
        // `pkg_array_const_vals` below so an element read `p::ROT[i]` (or a bare
        // `ROT[i]` from `import p::*`) folds in a constant context.
        let mut array_vals: BTreeMap<String, Vec<i64>> = BTreeMap::new();
        let mut array_meta: BTreeMap<String, ArrayConstMeta> = BTreeMap::new();
        let mut funcs: BTreeMap<String, ast::FunctionDef> = BTreeMap::new();
        let mut tasks: BTreeMap<String, ast::TaskDef> = BTreeMap::new();
        let mut types: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        // §4.5.415 (review B F2): the package's OWN declarations, for the two §26.3
        // gates in `apply_import_consts` — a wildcard import never binds a name the
        // package declares (`parameter int K = 9; import q::*;` read q's `K`, both
        // oracles 9) and an explicit import of one is loud. Gathered up front, like
        // the module scope's `gather_local_decl_names`, so declaration order does not
        // decide.
        let pkg_local_names: std::collections::BTreeSet<String> = pm
            .body
            .iter()
            .flat_map(|it| match it {
                ast::ModuleItem::Param(p) => vec![p.name.name.clone()],
                ast::ModuleItem::NetVar(d) => d.names.iter().map(|n| n.name.name.clone()).collect(),
                ast::ModuleItem::Typedef(td) => vec![td.name.name.clone()],
                ast::ModuleItem::Func(f) => vec![f.name.name.clone()],
                ast::ModuleItem::Task(t) => vec![t.name.name.clone()],
                _ => Vec::new(),
            })
            .collect();
        // §2 🆕 U: …plus the package's own enum LABELS, for the explicit-import
        // conflict only (see `apply_import_consts`' `conflict_names`).
        let pkg_conflict_names: std::collections::BTreeSet<String> = pkg_local_names
            .iter()
            .cloned()
            .chain(decl_collide::own_region_enum_labels(pm, UnitKind::Package))
            .collect();
        // §2 🆕 U: ONE wildcard-origin / explicit-import state per package body, as the
        // module scope keeps one per instance (`instance.rs`). Per-import state made
        // every import its own scope: `import pa::*; import pb::*;` never saw the
        // ambiguity, so `localparam int Z = P;` read the second package's `P` (`Z=5`)
        // where iverilog says "Ambiguous use of 'P'. It is exported by both 'pa' and
        // by 'pb'." and sv2v "identifier "P" ambiguously refers to the definitions in
        // any of pa, pb". `pkg_seg` is each import's position segment (the package
        // items before it). The adjacency test is the module's, but the arm for two
        // wildcards with an item between is not: a package falls back to PRE's
        // per-import binding there (`wildcard_prior`), so the LATER package's name
        // wins — wrong wherever the two values differ (`import pa::*; localparam int A
        // = P; import pb::*; localparam int B = P;`: `pr A=3 B=5`, all three oracles
        // `B=3`), where a module keeps the first package's binding. The module's arm
        // is not used here because it unbinds two narrow constants, which turned the
        // same shape with equal values (`n03 A=3 B=3`, PRE and all three oracles) loud.
        let mut wc_origin: WildcardOrigins = Keyed::default();
        let mut explicit: ExplicitImports = Keyed::default();
        let mut pkg_seg: usize = 0;
        // ROADMAP §2 🆕 L ⓢ, package half: the package body is ONE declarative
        // region, so a parameter name is declared in it once — the same walk the
        // module/interface scope uses (`param_dup.rs`). The loop's own guard below
        // is parameter-vs-VARIABLE only; two `parameter P` declarations bound the
        // second and answered it at exit 0 where both oracles reject the file.
        self.check_duplicate_param_decls_in(
            &Self::item_param_decls(&pm.body),
            "a package body is ONE declarative scope (IEEE 1800-2017 §26.2), so a name \
             is declared there once",
            &Self::transparent_region_rule("package"),
        );
        for item in &pm.body {
            // §26.3 position (see `pkg_seg` above).
            if !matches!(item, ast::ModuleItem::Import(_)) {
                pkg_seg += 1;
            }
            match item {
                ast::ModuleItem::Param(p) => {
                    self.check_param_decl_range(p);
                    // A2b-prereq: params and variables share the package's single
                    // name space (IEEE §26.3) — a duplicate is loud, never a
                    // silent double-binding (`add_net` only guards net-vs-net).
                    // Hoisted above the fold so it fires for every domain, not just
                    // the integer one the fold used to be.
                    if vars.contains_key(&p.name.name) {
                        self.error(
                            MsgCode::DupUnit,
                            &format!(
                                "package symbol `{}` declared more than once (a \
                                 parameter and a variable share one name space)",
                                p.name.name
                            ),
                        );
                    }
                    let key = self.mint_key(&Decl::of(&p.name));
                    param_names.insert(p.name.name.clone());
                    // §3 ⑨: this was the FOURTH copy of the parameter-declaration fold
                    // and the only one that never learned the string / real domains, so
                    // the same source text folded differently inside and outside a
                    // package — `parameter S = "RED";` was loud on its own bare LITERAL,
                    // and `parameter real PR = 3;` folded into the integer domain and
                    // made `P::PR / 2` answer 1 where both oracles say 1.5 (silent, at
                    // exit 0). The three arms below mirror the GENERATE copy verbatim,
                    // which is the right reference because it shares the property that
                    // decides the shape: a package constant, like a generate-scope one,
                    // HAS NO OVERRIDE CHANNEL, so its declared default is always what
                    // binds and the width may be taken from the declaration.
                    //
                    // Order is real → string → integer, and the first two FALL THROUGH
                    // rather than return-or-error: `param_real_value` applies §11.8.1
                    // (a real operand puts the expression in the real domain) and hands
                    // back an i64 twin only when the initializer was wholly integral,
                    // which is what keeps `localparam real R = 4;` usable where an
                    // integer is wanted. Reversing the two is a measured silent-wrong
                    // (§4.5.364).
                    if let Some((rv, exact)) = self.param_real_value(p) {
                        // Live for the rest of THIS package's fold, so a sibling
                        // `parameter real R2 = R*2.0;` resolves; restored below with the
                        // integer and meta entries so nothing leaks into module scope.
                        saved_real
                            .push((key.clone(), self.set_real(key.clone(), &p.name.name, rv)));
                        real_vals.insert(p.name.name.clone(), rv);
                        if let Some(i) = exact {
                            saved.push((key.clone(), self.bind_param_value(key.clone(), i)));
                            consts.insert(p.name.name.clone(), i);
                        }
                        continue;
                    }
                    if let Some(raw) = self.param_str_or_folded(p, false) {
                        saved_str.push((key.clone(), self.set_str(key.clone(), raw.clone())));
                        str_vals.insert(p.name.name.clone(), raw);
                        continue;
                    }
                    // Branch parity with the module-body and generate twins: a
                    // declared-integral package parameter whose initializer mentions a
                    // real converts at the declaration (§6.24.1). The meta is
                    // recomputed a few lines below for `const_meta`; asking twice is
                    // cheaper than reordering a block whose restore list is positional.
                    let pmeta = self.param_decl_width_unoverridden(p);
                    let folded = self.param_decl_fold(p, pmeta, true);
                    // The FOURTH domain, and the one the package fold never grew: a
                    // value too wide for i64. Reached only after the numeric fold
                    // declined, exactly like the module-body twin, so a wide
                    // DECLARATION whose value happens to fit keeps its integer
                    // identity and stays usable as a width and a bound.
                    {
                        if let Some(cv) = self.wide_disagreeing_value(&p.value, pmeta, folded) {
                            saved_wide
                                .push((key.clone(), self.set_wide_raw(key.clone(), cv.clone())));
                            wide_vals.insert(p.name.name.clone(), cv);
                            if let Some(r) = self.param_decl_range_opt(p, true) {
                                const_range.insert(p.name.name.clone(), r);
                            }
                            if let Some(m) = pmeta {
                                const_meta.insert(p.name.name.clone(), m);
                                saved_meta.push((key.clone(), self.set_meta(key, m)));
                            }
                            continue;
                        }
                    }
                    let v = folded.unwrap_or_else(|| {
                        // §5.2 Q-XFALLBACK: a value the binder refused as `x` says so after
                        // the pinned prefix.
                        let x = self
                            .param_x_reason(&p.value, pmeta)
                            .map(|r| format!(": its value is `x`: {r}"))
                            .unwrap_or_default();
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "package parameter `{}` value is not a foldable constant{x}",
                                p.name.name
                            ),
                        );
                        0
                    });
                    // Canonical at the DECLARED width, like the module-body and
                    // generate twins (`coerce_param_value_with`) and this package's own
                    // enum labels below. Without it the i64 fold's unlimited value
                    // bound here — `localparam logic [3:0] P = 5'h1F;` read 15 from a
                    // module but a sibling `localparam W = P + 1;` in the same package
                    // folded 32 where both oracles say 16 (silent, at exit 0).
                    let v = self.coerce_param_value_with(v, pmeta);
                    saved.push((key.clone(), self.bind_param_value(key.clone(), v)));
                    consts.insert(p.name.name.clone(), v);
                    // A package constant has no override channel.
                    if let Some(r) = self.param_decl_range_opt(p, true) {
                        const_range.insert(p.name.name.clone(), r);
                        saved_range.push((key.clone(), self.set_range_raw(key.clone(), r)));
                    } else {
                        // Set-or-CLEAR, the same discipline `param_meta` follows two
                        // lines down: a stale same-name entry from another scope must
                        // not answer for this declaration.
                        saved_range.push((key.clone(), self.clear_range_raw(&key)));
                    }
                    if let Some(m) = self.param_decl_width_unoverridden(p) {
                        const_meta.insert(p.name.name.clone(), m);
                        // Make this param's meta visible to a LATER intra-package
                        // alias/expression (the ident/`const_expr_signed` arms read
                        // `param_meta`). Set-or-CLEAR so a stale same-name entry from
                        // another scope can't leak in on the no-meta path.
                        saved_meta.push((key.clone(), self.set_meta(key, m)));
                    } else {
                        saved_meta.push((key.clone(), self.clear_meta(&key)));
                    }
                }
                ast::ModuleItem::Typedef(td) => {
                    // Every typedef name is a package TYPE (the parser resolves the type
                    // itself; this only lets an `import p::<name>` be recognized as a
                    // legal type import rather than an unknown symbol).
                    types.insert(td.name.name.clone());
                    #[allow(irrefutable_let_patterns)]
                    if let ast::TypedefKind::Enum {
                        base,
                        signed,
                        labels,
                    } = &td.kind
                    {
                        // Base width so an imported / `pkg::`-read label carries its
                        // self-width in a concat (twin of the module path); the enum's
                        // DECLARED sign so a positive label of a signed enum stays signed
                        // in a comparison — §4.5.158. ⚠️ DECLARED sign only; the old
                        // `|| v < 0` is gone, and `instance.rs` records what both oracles
                        // say instead.
                        // §4.5.158: a base-less `enum {…}` is `int` (32-bit) — give its labels
                        // an explicit 32-bit `param_meta` so the sign fix below reaches them too
                        // (`enum_base_width` returns None for a rangeless base). An unfoldable
                        // range stays None (unknown width, value-inferred as before).
                        let base_w = self
                            .enum_base_width(base)
                            .or_else(|| base.is_none().then_some(32u32));
                        let base_range = self.enum_base_range(base);
                        let mut next: i64 = 0;
                        for l in labels {
                            let v = match &l.value {
                                Some(e) => self.const_eval_in_scope(e).unwrap_or_else(|| {
                                    self.error(
                                        MsgCode::ElabUnsupported,
                                        &format!(
                                            "enum label `{}` value is not a foldable constant",
                                            l.name.name
                                        ),
                                    );
                                    0
                                }),
                                None => next,
                            };

                            // A2b-prereq: same single-name-space rule as params.
                            if vars.contains_key(&l.name.name) {
                                self.error(
                                    MsgCode::DupUnit,
                                    &format!(
                                        "package symbol `{}` declared more than \
                                         once (an enum label and a variable share \
                                         one name space)",
                                        l.name.name
                                    ),
                                );
                            }
                            // §6.19 on the value as WRITTEN — see `instance.rs`.
                            self.check_enum_label_fits(
                                base,
                                *signed,
                                &l.name.name,
                                v,
                                l.value.is_some(),
                            );
                            // ⭐ Canonical at the declared width — see `instance.rs`.
                            let v = match base_w {
                                Some(w) => Self::const_mask(v, w, *signed),
                                None => v,
                            };
                            // ⚠️ AFTER the mask, exactly as the module-scope and
                            // body-local twins do it. It used to be taken from the RAW
                            // fold, immediately after `const_eval_in_scope`, and that one
                            // line made the twins disagree: with
                            // `enum logic [7:0] { PA = -8'sd1, PB }` the module scope
                            // auto-increments 255 → 256 and is correctly rejected, while
                            // the package auto-incremented −1 → 0 and accepted a design
                            // both oracles reject. Found by a review lens reading the
                            // three "see `instance.rs`" comments and checking they were
                            // true.
                            // wrapping: an explicit label at i64::MAX must not panic the
                            // auto-increment (twin of the module-scope and body-local
                            // enum loops).
                            next = v.wrapping_add(1);
                            let key = self.mint_key(&Decl::of(&l.name));
                            // Capture the prior range BEFORE binding — `bind_param_value`
                            // clears it, so this is the only moment it can be saved, and
                            // the restore list must hold the prior state and not a blanket
                            // "remove" (the same discipline as the parameter arm above).
                            let prev_range = self.param_range.get_new(&key).copied();
                            let prev = self.bind_param_value(key.clone(), v);
                            // The declared range travels with the label the way it
                            // travels with a package parameter, so `pk::EA[7:0]` and the
                            // bare-imported `EA[7:0]` fold through the same table.
                            self.bind_param_range(&key, base_range);
                            saved_range.push((key.clone(), prev_range));
                            consts.insert(l.name.name.clone(), v);
                            enum_labels.insert(l.name.name.clone(), td.name.name.clone());
                            if let Some(w) = base_w {
                                const_meta.insert(l.name.name.clone(), (w, *signed));
                                // …and make it LIVE for the rest of this package body,
                                // exactly as the parameter arm above does ("Make this
                                // param's meta visible to a LATER intra-package alias /
                                // expression"). Without it a label had a declared width
                                // for every consumer OUTSIDE the package and none inside
                                // it, so `localparam logic [15:0] WIDE = {A, B};` in the
                                // same package folded the concat at the wrong width —
                                // `0003`, losing the high label, where both oracles give
                                // `fe03`. Save/restore like every other entry here, so
                                // nothing leaks past the package.
                                saved_meta
                                    .push((key.clone(), self.set_meta(key.clone(), (w, *signed))));
                            }
                            saved.push((key, prev));
                            if let Some(r) = base_range {
                                const_range.insert(l.name.name.clone(), r);
                            }
                        }
                    }
                    // Alias/Struct typedefs ride the parser's unit-global
                    // typedef map (type NAMES are parse-resolved) — no
                    // elaborate-side symbol needed.
                }
                ast::ModuleItem::Func(f) => {
                    funcs.insert(f.name.name.clone(), f.clone());
                    self.pkg_own_funcs
                        .entry(pkg.clone())
                        .or_default()
                        .insert(f.name.name.clone());
                }
                ast::ModuleItem::Task(t) => {
                    tasks.insert(t.name.name.clone(), t.clone());
                    self.pkg_own_tasks
                        .entry(pkg.clone())
                        .or_default()
                        .insert(t.name.name.clone());
                }
                ast::ModuleItem::Import(imp) => {
                    // Family D (r17): apply an imported package's CONSTANTS into this
                    // package's fold scope (`base` is already fully elaborated — packages
                    // elaborate in declaration order — so `pkg_consts[base]` exists). TYPES
                    // are already resolved by the parser's unit-global typedef map, which is
                    // why a `base::byte8_t`-typed decl in `derived` parses. The
                    // wildcard-origin maps are package-body-wide; imported consts ride
                    // `saved` for restore at the package's end. A package-INTERNAL call to
                    // an imported ROUTINE stays a follow-on (routine resolution runs at the
                    // external call site, not here) → loud (correct-or-loud); imported types
                    // + consts now work.
                    self.apply_import_consts(
                        imp,
                        &mut saved,
                        &mut wc_origin,
                        &mut explicit,
                        &pkg_local_names,
                        &pkg_conflict_names,
                        ImportSite::Package(pkg_seg),
                    );
                    // §4.5.440 (review B G1 e5): the imported package's FUNCTIONS join this
                    // package's own set, so a package function calling an imported one
                    // folds (`const_fn_def` resolves a bare name inside a package body in
                    // that package only). `or_insert`: a same-named local definition wins
                    // wherever it is declared (an earlier one is kept; a later `Func` arm
                    // overwrites).
                    if let Some(q) = self.pkg_funcs.get(imp.pkg.name.as_str()).cloned() {
                        for (n, f) in q
                            .into_iter()
                            .filter(|(n, _)| imp.item.as_ref().is_none_or(|it| it.name == *n))
                        {
                            if let std::collections::btree_map::Entry::Vacant(e) = funcs.entry(n) {
                                let from = (imp.pkg.name.clone(), e.key().clone());
                                let home = self.pkg_func_home.get(&from).cloned();
                                self.pkg_func_home
                                    .insert((pkg.clone(), from.1), home.unwrap_or(from.0));
                                e.insert(f);
                            }
                        }
                    }
                }
                // A2b-prereq/A2b: package-level VARIABLE declaration — one
                // storage instance per elaboration (IEEE §26), lowered as an
                // ordinary net under the reserved `$pkg$<pkg>` prefix
                // (`cur_prefix` is already synthetic here). Plain vector
                // variable kinds only in v1. A const-foldable init rides the
                // NetVar `init` field; any other init (array `'{…}`,
                // non-constant scalar) is collected and flushed below as the
                // package's own §6.8 pre-sweep `initial` (before-t0 for every
                // module process — module parity, iverilog-pinned).
                ast::ModuleItem::NetVar(d) => {
                    self.elaborate_pkg_netvar(d, &param_names, &mut vars);
                    // GAP-G: capture a const array param's foldable element values
                    // (same shape rules as the module-scope `capture_const_array_vals`)
                    // keyed by the package-local name, for `p::ROT[i]` const folds.
                    if d.const_param {
                        for decl in &d.names {
                            if let Some(vals) = self.const_array_elem_vals(d, decl) {
                                let meta = self.const_array_elem_meta(d, decl);
                                array_meta.insert(decl.name.name.clone(), meta);
                                array_vals.insert(decl.name.name.clone(), vals);
                            }
                        }
                    }
                }
                _ => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "only parameters/typedefs/functions/tasks/variables are \
                         supported in a package body (v7/A2b-prereq)",
                    );
                }
            }
        }
        // A2b: emit this package's collected decl-inits (array `'{…}`,
        // non-constant scalars) as the package's own §6.8 pre-sweep `initial`
        // — INSIDE the `$pkg$<pkg>` scope (lvalues/RHS resolve against the
        // package nets and still-live package params) and BEFORE the param
        // restore. Empty collection = no-op (flush early-returns), so init-free
        // packages stay byte-identical.
        //
        // §4.5.259: RANKED, like every other initializer. "Packages elaborate before any
        // instance, so this process's ProcId precedes every module process" stopped being
        // enough the moment initialization became a pre-arm PHASE — an unranked process
        // is not in that phase at all, so it ran after every module's initializers (a
        // module `int m = p::pv + 100;` read 0) and its writes produced events an
        // `always @(p::pv)` could see. `RANK_PACKAGE` sorts below every root instance.
        self.flush_ranked(Self::RANK_PACKAGE);
        // §4.5.589: this package's own bindings stay reachable under its synthetic
        // prefix for the declaring-scope window (`decl_scope.rs`) — snapshot here,
        // re-installed after the unwind below.
        let kept = self.decl_keep_snapshot(
            saved
                .iter()
                .map(|(k, _)| k)
                .chain(saved_meta.iter().map(|(k, _)| k))
                .chain(saved_real.iter().map(|(k, _)| k))
                .chain(saved_str.iter().map(|(k, _)| k))
                .chain(saved_wide.iter().map(|(k, _)| k))
                .chain(saved_range.iter().map(|(k, _)| k))
                .collect::<Vec<_>>(),
        );
        for (k, prev) in saved.into_iter().rev() {
            match prev {
                Some(v) => {
                    self.bind_param_value(k, v);
                }
                None => {
                    self.unbind_param(&k);
                }
            }
        }
        // §3 ⑨: same unwind for the string / real side maps, in reverse push order and
        // set-or-REMOVE, so a package param can never outlive its package under a bare
        // key that a module-scope read would walk into.
        for (k, prev) in saved_real.into_iter().rev() {
            self.put_back_real(k, prev);
        }
        for (k, prev) in saved_str.into_iter().rev() {
            self.put_back_str(k, prev);
        }
        // Restore param_meta — the package's params were made live only for
        // intra-package alias resolution above; module-scope reads use
        // `pkg_const_meta` (persisted below), so these entries must not linger.
        for (k, prev) in saved_meta.into_iter().rev() {
            self.put_back_meta(k, prev);
        }
        for (k, prev) in saved_range.into_iter().rev() {
            self.put_back_range_raw(k, prev);
        }
        // The wide entries were made live for intra-package siblings (`localparam
        // [127:0] M = ~K;`) exactly as the string and real ones are; module-scope
        // reads go through `pkg_wide_bits`, so these must not linger either.
        for (k, prev) in saved_wide.into_iter().rev() {
            self.put_back_wide(k, prev);
        }
        self.lex.scope_restore(saved_prefix);
        self.decl_keep_restore(kept);
        self.pkg_consts.insert(pkg.clone(), consts);
        if !types.is_empty() {
            self.pkg_types.insert(pkg.clone(), types);
        }
        if !enum_labels.is_empty() {
            self.pkg_enum_labels.insert(pkg.clone(), enum_labels);
        }
        if !const_meta.is_empty() {
            self.pkg_const_meta.insert(pkg.clone(), const_meta);
        }
        if !const_range.is_empty() {
            self.pkg_const_range.insert(pkg.clone(), const_range);
        }
        if !real_vals.is_empty() {
            self.any_converting = true;
            for name in real_vals.keys() {
                self.converting |= crate::value::convert::name_bit(name);
            }
            self.pkg_real_val.insert(pkg.clone(), real_vals);
        }
        if !str_vals.is_empty() {
            self.pkg_str_raw.insert(pkg.clone(), str_vals);
        }
        if !wide_vals.is_empty() {
            self.pkg_wide_bits.insert(pkg.clone(), wide_vals);
        }
        self.pkg_vars.insert(pkg.clone(), vars);
        if !array_vals.is_empty() {
            self.pkg_array_const_vals.insert(pkg.clone(), array_vals);
            self.pkg_array_const_meta.insert(pkg.clone(), array_meta);
        }
        self.pkg_funcs.insert(pkg.clone(), funcs);
        self.pkg_tasks.insert(pkg, tasks);
    }

    /// A2b-prereq/A2b: lower ONE package-body variable declaration. v1 subset:
    /// plain vector VARIABLE kinds (`reg`/`logic`/`integer`/`time`/2-state
    /// atoms) with optional unpacked array dims — including a desugared array
    /// PARAMETER (`const_param`, A2a mechanism: the net registers into
    /// `const_param_nets`, so every write path stays loud). A const-foldable
    /// init rides `NetVar.init`; any other init (array `'{…}`, non-constant
    /// scalar — iverilog-supported) is COLLECTED for the package's own §6.8
    /// pre-sweep initial, flushed by `elaborate_package` (its ProcId precedes
    /// every module process, so module code sees the values at t0). Loud line:
    /// wire kinds are not package items (IEEE §26.2); event/string/real/
    /// class/dynamic storage are an unverified scope in v1 (scope-gate, §3).
    /// `param_names` is the package's PARAMETER NAME SPACE — every name declared as a
    /// parameter in this body, in ANY domain. ⚠️ It used to be the i64 `consts` map, which
    /// was the same set only while the package fold was integer-only: once §3 ⑨ routed
    /// string and real parameters out of `consts`, a `parameter S = "RED"; int S;`
    /// collision stopped being reported and ran at exit 0 (both oracles reject it), while
    /// the integer twin stayed loud. The check is about the NAME SPACE (IEEE §26.3), so
    /// it takes the name space.
    pub(crate) fn elaborate_pkg_netvar(
        &mut self,
        d: &ast::NetVarDecl,
        param_names: &std::collections::BTreeSet<String>,
        vars: &mut BTreeMap<String, u32>,
    ) {
        if d.dtype.net().is_net() {
            self.error(
                MsgCode::ElabUnsupported,
                "a net declaration is not a package item (IEEE §26.2: a package \
                 holds variables — use a variable kind)",
            );
            return;
        }
        if !matches!(
            d.dtype.net(),
            ast::NetVarKind::Reg
                | ast::NetVarKind::Logic
                | ast::NetVarKind::Integer
                | ast::NetVarKind::Time
                | ast::NetVarKind::Bit
                | ast::NetVarKind::Byte
                | ast::NetVarKind::Shortint
                | ast::NetVarKind::Int
                | ast::NetVarKind::Longint
        ) {
            self.error(
                MsgCode::ElabUnsupported,
                "this variable kind in a package body is outside the v1 subset \
                 (plain vector variables only — event/string/real/class/virtual \
                 are a follow-on)",
            );
            return;
        }
        for decl in &d.names {
            if self.dyn_dim_kind(&decl.unpacked).is_some() {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "package variable `{}`: dynamic storage (queue/dynamic/\
                         associative) in a package body is outside the v1 subset",
                        decl.name.name
                    ),
                );
                return;
            }
            if param_names.contains(&decl.name.name) {
                self.error(
                    MsgCode::DupUnit,
                    &format!(
                        "package symbol `{}` declared more than once (a parameter \
                         and a variable share one name space)",
                        decl.name.name
                    ),
                );
            }
        }
        // The shared decl path registers width/sign/2-state/array/const-param
        // sidecars exactly like a module-body variable; PortList::None + empty
        // body ⇒ every name is `Internal`. A non-foldable init defaults inside
        // and is collected below for the package pre-sweep (module parity).
        self.elaborate_netvar_decl(
            d,
            &ast::PortList::None,
            &[],
            false,
            wext::DeclScope::Package,
        );
        self.collect_var_init_drivers(d);
        for decl in &d.names {
            if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&decl.name.name)) {
                vars.insert(decl.name.name.clone(), id);
            }
        }
    }

    /// §3 ⑤ ⓕ: is the `i`-th entry of a scope's import list (compilation-unit
    /// imports first, then the body's in order) visible to the ANSI header's own
    /// parameter defaults and ranges? A compilation-unit import precedes the whole
    /// declaration; a HEADER import (`module m import p::*; #(…)`, IEEE §A.1.2) is
    /// one the parser led the body with, recognised by a span that precedes the
    /// first header parameter's. A body import is not (oracle split — iverilog
    /// rejects a header default naming what a body import brings in, verilator
    /// folds it), so the caller applies it only after the header is bound.
    pub(crate) fn import_precedes_header(
        decl: &ast::ModuleDecl,
        n_cu: usize,
        i: usize,
        imp: &ast::ImportDecl,
    ) -> bool {
        i < n_cu || decl.params.first().is_some_and(|p| imp.span.lo < p.span.lo)
    }

    /// Bind one import's CONST symbols into the current module scope.
    ///
    /// `local_names` = the bare names the importing scope DECLARES itself
    /// (`gather_local_decl_names`: header params, ports, body nets/vars, body
    /// params). A WILDCARD import never binds one of those (IEEE §26.3: a local
    /// declaration shadows `import p::*`); before this the wildcard bound the
    /// package constant under the module key, the later net declaration did not
    /// unbind it, and every read of a local VARIABLE `P` answered the package's
    /// `P` at exit 0 (measured: 35 where both oracles print 42 — a local
    /// localparam was already right only because its own later bind overwrote
    /// the import's). An EXPLICIT import of a locally declared name stays the
    /// conflict it is (loud in `add_net`).
    ///
    /// `conflict_names` = `local_names` plus the enum LABELS the scope declares in its
    /// own region ([`decl_collide::own_region_enum_labels`]) — read ONLY by the
    /// explicit-import conflict below, never by the wildcard skip. A wildcard that
    /// skipped a label would take a >64-bit or string constant off a key the label
    /// then answers narrow (§2 🆕 U's held half: the corrected value reaches the
    /// constant interpreter where the wide one was refused — §2 🆕 AE).
    ///
    /// `site` = where the import is written ([`ImportSite`]); `same_scope` below = it
    /// is written IN the importing scope (a module/interface body or header, a package
    /// body), not in the compilation unit.
    ///
    /// `explicit_imports` = key → (package, `same_scope`) of every name an explicit
    /// import bound in this import scope: membership makes a wildcard skip the name,
    /// and the package is what tells a second explicit import of the same name from
    /// another package (§26.3 conflict, loud) from a repeated one (idempotent).
    ///
    /// One current binding per key (§2 🆕 U, ER §5.5): an arm that unbinds or replaces
    /// a wildcard's binding clears it from EVERY map it can live in (`params` with its
    /// range, `wide_param_bits`, the variable alias), where the survivor is the wider
    /// binding or none. The arm that would replace a >64-bit binding by a NARROW one
    /// (an explicit narrow import over a wildcard wide) still leaves the wide entry —
    /// held behind §2 🆕 AE. The AMBIGUITY arms clear every map only for two wildcard
    /// imports with no item of the scope between them ([`imports_adjacent`]): with an
    /// item between, a reference there bound the first package's name (§26.3), which
    /// every oracle then answers, so the arm keeps what it did before §2 🆕 U — in a
    /// module the clearing of its own map only, in a package a fresh binding
    /// ([`wildcard_prior`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn apply_import_consts(
        &mut self,
        imp: &ast::ImportDecl,
        saved_params: &mut Vec<(NewKey, Option<i64>)>,
        wc_origin: &mut WildcardOrigins,
        explicit_imports: &mut ExplicitImports,
        local_names: &std::collections::BTreeSet<String>,
        conflict_names: &std::collections::BTreeSet<String>,
        site: ImportSite,
    ) {
        let same_scope = !matches!(site, ImportSite::Unit);
        let scope_seg = site.seg();
        let pkg = imp.pkg.name.as_str();
        let Some(consts) = self.pkg_consts.get(pkg) else {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("import from unknown package `{pkg}`"),
            );
            return;
        };
        // V33-3 (DIAGNOSTIC ONLY): which of the imported names are enum LABELS, and of
        // which enum. Cloned up front because both binding arms below need it while
        // `self` is borrowed mutably; empty for every package without a `typedef enum`.
        let pkg_labels: BTreeMap<String, String> =
            self.pkg_enum_labels.get(pkg).cloned().unwrap_or_default();
        // A real parameter's value (§6.20.2: it stays real through an import). Every
        // integral position reads it as an integer constant (`value/convert.rs`).
        let mut reals = self.pkg_real_val.get(pkg).cloned().unwrap_or_default();
        for r in reals.values_mut() {
            r.converts = true;
        }
        match &imp.item {
            None => {
                // Carry each const's declared `(width, signed)` alongside its
                // value so a bare-imported read materializes at the right width
                // (the pkg twin of a local param's `param_meta` entry).
                let real_alone = reals.keys().filter(|k| !consts.contains_key(*k));
                let all = consts
                    .iter()
                    .map(|(k, &v)| (k, Some(v)))
                    .chain(real_alone.map(|k| (k, None)))
                    .map(|(k, v)| {
                        let m = self
                            .pkg_const_meta
                            .get(pkg)
                            .and_then(|mm| mm.get(k))
                            .copied();
                        let r = self
                            .pkg_const_range
                            .get(pkg)
                            .and_then(|mm| mm.get(k))
                            .copied();
                        (k.clone(), v, m, r)
                    })
                    .collect::<Vec<_>>();
                for (name, v, meta, rng) in all {
                    // A local declaration shadows the wildcard (see the doc above).
                    if local_names.contains(&name) {
                        continue;
                    }
                    let key = self.lex.new_key(&Decl::import(&name));
                    // An explicit import of this name always wins — skip the wildcard.
                    if explicit_imports.contains_new(&key) {
                        continue;
                    }
                    match wildcard_prior(wc_origin, &key, pkg, site) {
                        // "" sentinel = already ambiguous: stays unbound.
                        WildcardPrior::Ambiguous => continue,
                        // A different package already wildcard-bound this name ⇒
                        // ambiguous. Unbind it (save the prior value for restore) so a
                        // reference is loud-undefined, and mark it ambiguous.
                        // A2b-prereq: `wc_origin` is shared by the CONST and the
                        // VARIABLE namespaces (§26.8 ambiguity is per NAME) — the
                        // prior binding may live in either map; unbind both sides
                        // (the alias-guarded symbols removal never touches a real
                        // net: only keys this import machinery inserted).
                        // §2 🆕 U: …and the >64-bit map. An earlier wildcard WIDE `P`
                        // stayed in `wide_param_bits` here, and the readers that ask
                        // that map first (`bare_ident_route`, `wide_name_bits`)
                        // answered the first package's `P` where iverilog and sv2v
                        // refuse the ambiguous name. Only for ADJACENT imports: with
                        // an item between (`import pb::*; localparam [64:0] A = P;
                        // import pa::*;`) the first package's wide `P` is the binding
                        // every oracle answers (`A=18446744073709551625`).
                        WildcardPrior::Other { adjacent } => {
                            let prev_val = self.unbind_param(&key);
                            self.clear_real(&key);
                            saved_params.push((key.clone(), prev_val));
                            if self.pkg_var_aliases.remove_new(&key).is_some() {
                                self.symbols.remove_new(&key);
                            }
                            if adjacent {
                                self.clear_wide_raw(&key);
                            }
                            wc_origin.insert_new(key, (String::new(), scope_seg));
                        }
                        // Same package re-import: idempotent, keep the binding.
                        WildcardPrior::SamePackage => {}
                        WildcardPrior::Fresh => {
                            // An enum label of the scope takes the key after the imports
                            // and binds the integer view alone: no real under it.
                            match reals.get(&name) {
                                _ if !self.conv_name(&name) => {}
                                Some(&r) if !conflict_names.contains(&name) => {
                                    self.set_real(key.clone(), &name, r);
                                }
                                // Another package's real, from an earlier import.
                                _ => {
                                    self.clear_real(&key);
                                }
                            }
                            let Some(v) = v else {
                                wc_origin.insert_new(key, (pkg.to_string(), scope_seg));
                                continue;
                            };
                            saved_params.push((key.clone(), self.bind_param_value(key.clone(), v)));
                            if let Some(m) = meta {
                                self.set_meta(key.clone(), m);
                            }
                            // The DECLARED range travels with the value, so a select
                            // of the bare-imported name normalizes against the
                            // package's declaration exactly as `pkg::W[m:l]` does.
                            // Set-or-CLEAR: a name with no declared-range entry must
                            // not inherit a stale one from another binding of the
                            // same key.
                            self.bind_param_range(&key, rng);
                            if let Some(ty) = pkg_labels.get(&name) {
                                self.enum_label_types.insert_new(key.clone(), ty.clone());
                            }
                            wc_origin.insert_new(key, (pkg.to_string(), scope_seg));
                        }
                    }
                }
                // The WIDE consts ride the same wildcard, from their own side map:
                // they are not in `consts` (no i64 value), so without this pass a
                // `import p::*;` bound every narrow parameter of the package and
                // silently skipped the 128-bit ones.
                let wides: Vec<(String, ir::ConstVal)> = self
                    .pkg_wide_bits
                    .get(pkg)
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                    .unwrap_or_default();
                for (name, cv) in wides {
                    if local_names.contains(&name) {
                        continue;
                    }
                    let key = self.lex.new_key(&Decl::import(&name));
                    if explicit_imports.contains_new(&key) {
                        continue;
                    }
                    match wildcard_prior(wc_origin, &key, pkg, site) {
                        WildcardPrior::Ambiguous => continue,
                        // Ambiguous: unbind the prior package's binding in every map
                        // it can live in (§2 🆕 U) — a NARROW `P` of the first
                        // package stayed in `params` here, which every reader
                        // answered (`aa P=3`) while the name was ambiguous. Only for
                        // ADJACENT imports: with an item between (`import pa::*;
                        // localparam int A = P; import pb::*;`) the first package's
                        // `P` is the binding every oracle answers (`rp A=3 P=3`).
                        WildcardPrior::Other { adjacent } => {
                            self.clear_wide_raw(&key);
                            if adjacent {
                                let prev_val = self.unbind_param(&key);
                                self.clear_real(&key);
                                saved_params.push((key.clone(), prev_val));
                                if self.pkg_var_aliases.remove_new(&key).is_some() {
                                    self.symbols.remove_new(&key);
                                }
                            }
                            wc_origin.insert_new(key, (String::new(), scope_seg));
                        }
                        WildcardPrior::SamePackage => {}
                        WildcardPrior::Fresh => {
                            self.set_wide_raw(key.clone(), cv);
                            if let Some(m) = self
                                .pkg_const_meta
                                .get(pkg)
                                .and_then(|mm| mm.get(&name))
                                .copied()
                            {
                                self.set_meta(key.clone(), m);
                            }
                            wc_origin.insert_new(key, (pkg.to_string(), scope_seg));
                        }
                    }
                }
                // A2b-prereq: wildcard-bind the package's VARIABLES as symbol
                // aliases (interface-alias precedent — one insertion covers
                // every read/write name→net funnel). Same origin/ambiguity
                // rules as the consts above, shared `wc_origin`.
                let vars: Vec<(String, u32)> = self
                    .pkg_vars
                    .get(pkg)
                    .map(|m| m.iter().map(|(k, &n)| (k.clone(), n)).collect())
                    .unwrap_or_default();
                for (name, net) in vars {
                    if local_names.contains(&name) {
                        continue;
                    }
                    let key = self.lex.new_key(&Decl::import(&name));
                    if explicit_imports.contains_new(&key) {
                        continue;
                    }
                    match wildcard_prior(wc_origin, &key, pkg, site) {
                        WildcardPrior::Ambiguous => continue,
                        // Ambiguous: every map, the >64-bit one included (§2 🆕 U),
                        // for ADJACENT imports only (see the constant loop above).
                        WildcardPrior::Other { adjacent } => {
                            let prev_val = self.unbind_param(&key);
                            self.clear_real(&key);
                            saved_params.push((key.clone(), prev_val));
                            if self.pkg_var_aliases.remove_new(&key).is_some() {
                                self.symbols.remove_new(&key);
                            }
                            if adjacent {
                                self.clear_wide_raw(&key);
                            }
                            wc_origin.insert_new(key, (String::new(), scope_seg));
                        }
                        WildcardPrior::SamePackage => {}
                        WildcardPrior::Fresh => {
                            // Never clobber a symbols entry this machinery did
                            // not create (e.g. an interface-port alias): the
                            // existing binding wins, like a local declaration.
                            // A HEADER parameter is in `local_names` (the header
                            // is bound between the two import passes since
                            // §4.5.415, so it may not be in `params` yet): local
                            // constant wins the wildcard (iverilog local-wins pin).
                            if self.params.contains_new(&key)
                                || (self.symbols.contains_new(&key)
                                    && !self.pkg_var_aliases.contains_new(&key))
                            {
                                continue;
                            }
                            self.symbols.insert_new(key.clone(), net);
                            self.pkg_var_aliases
                                .insert_new(key.clone(), (pkg.to_string(), false));
                            wc_origin.insert_new(key, (pkg.to_string(), scope_seg));
                        }
                    }
                }
            }
            Some(sym) => {
                // IEEE §26.3: an explicit import of a name the importing scope
                // declares itself is an error (iverilog refuses it; verilator answers
                // the local). Before this a CONSTANT collision silently answered the
                // package's value wherever the local declaration had not been bound
                // yet — a header parameter default naming an explicitly imported
                // `W` that a body `localparam W` redeclares read the package's `W`
                // at exit 0 once header imports became visible to the header
                // (§4.5.415 census `ex_shadowbody`; the header-parameter twin was
                // §2 🆕 L ⓘ). A package importing a package passes an empty set.
                // A VARIABLE collision was already loud below; one funnel now.
                // (review A F1: a compilation-unit explicit import is shadowed by the
                // local declaration in silence, like a wildcard — both oracles.)
                // §2 🆕 U: the scope's own enum LABELS are local declarations too
                // (§6.19 declares them in the scope holding the typedef), but only for
                // this error — `conflict_names` — never for the wildcard skip above:
                // `import pk::E1; typedef enum {E0, E1} e_t;` bound both and answered
                // the import's value (`E1=18446744073709551616`) where iverilog says
                // "'E1' has already been imported into this scope from package 'pk'."
                // and sv2v "declaration of E1 conflicts with prior import of pk::E1".
                if local_names.contains(&sym.name)
                    || (same_scope && conflict_names.contains(&sym.name))
                {
                    if same_scope {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "`{}` has already been imported into this scope (explicit \
                                 import from package `{pkg}`) and is also declared locally \
                                 — IEEE 1800 §26.3 forbids both",
                                sym.name
                            ),
                        );
                    }
                    return;
                }
                // §2 🆕 U: two explicit imports of one name from two packages, in ONE
                // scope, are the same §26.3 conflict. Both bound — the narrow into
                // `params`, the >64-bit one into `wide_param_bits` — and each reader
                // answered whichever map it asks first (`import pa::P; import pb::P;`
                // printed `P=18446744073709551625 b=32`), where iverilog says "'P' has
                // already been imported into this scope from package 'pa'." and sv2v
                // "import of pb::P conflicts with prior import of pa::P". The same
                // package twice stays idempotent (all three tools run it), and a
                // `$unit` import is an outer scope this one's import replaces, never a
                // collision (the recorded `same_scope` flag).
                let key = self.lex.new_key(&Decl::import(&sym.name));
                let offers_value = self
                    .pkg_wide_bits
                    .get(pkg)
                    .is_some_and(|m| m.contains_key(&sym.name))
                    || consts.contains_key(&sym.name)
                    || reals.contains_key(&sym.name)
                    || self
                        .pkg_vars
                        .get(pkg)
                        .is_some_and(|m| m.contains_key(&sym.name));
                if same_scope && offers_value {
                    if let Some((prev, true)) = explicit_imports.get_new(&key) {
                        if prev != pkg {
                            let prev = prev.clone();
                            self.error(
                                MsgCode::ElabUnsupported,
                                &format!(
                                    "`{}` has already been imported into this scope from \
                                     package `{prev}` (explicit import from package \
                                     `{pkg}`) — IEEE 1800 §26.3 forbids two explicit \
                                     imports of one name",
                                    sym.name
                                ),
                            );
                            return;
                        }
                    }
                }
                if let Some(cv) = self
                    .pkg_wide_bits
                    .get(pkg)
                    .and_then(|m| m.get(&sym.name))
                    .cloned()
                {
                    // §2 🆕 U: the explicit import WINS a wildcard (§26.3) and
                    // replaces a `$unit` explicit import (an outer scope), so the
                    // loser's NARROW binding leaves `params` with it. It stayed, and
                    // the readers that ask `params` first (the generate-if/-case
                    // condition, a declared range) answered it beside this >64-bit
                    // value (`import pa::*; import pb::P;`: `gif small`, iverilog and
                    // sv2v `gif big`). The key's `params` entry is an import's when
                    // a wildcard offered the name — bound, ambiguous and then re-bound
                    // by a later `$unit` explicit import (`$unit` `import pa::*;
                    // import pb::*; import pn::P;` under a module `import pw::P;`
                    // answered pn's `P = 3`: `m13 small b=4`, all three oracles `m13
                    // big b=10`), or left by an ambiguity with an item between — or
                    // when a `$unit` explicit import bound it (`$unit` `import pn::P;`
                    // alone: the same `small b=4`, all three oracles `big b=10`). A
                    // local declaration of the name never reaches here (the
                    // `local_names` conflict above). Read before this import records
                    // itself.
                    let import_bound = wc_origin.contains_new(&key)
                        || explicit_imports
                            .get_new(&key)
                            .is_some_and(|(_, same)| !*same);
                    explicit_imports.insert_new(key.clone(), (pkg.to_string(), same_scope));
                    if self.pkg_var_aliases.remove_new(&key).is_some() {
                        self.symbols.remove_new(&key);
                    }
                    if import_bound {
                        self.clear_real(&key);
                    }
                    if import_bound && self.params.contains_new(&key) {
                        let prev = self.unbind_param(&key);
                        saved_params.push((key.clone(), prev));
                    }
                    if let Some(m) = self
                        .pkg_const_meta
                        .get(pkg)
                        .and_then(|mm| mm.get(&sym.name))
                        .copied()
                    {
                        self.set_meta(key.clone(), m);
                    }
                    self.set_wide_raw(key, cv);
                } else if let (v, true) = (
                    consts.get(&sym.name).copied(),
                    consts.contains_key(&sym.name) || reals.contains_key(&sym.name),
                ) {
                    explicit_imports.insert_new(key.clone(), (pkg.to_string(), same_scope));
                    // A2b-prereq S4 (symmetric): an explicit CONST import wins
                    // over a prior wildcard VARIABLE binding (§26.8) — drop the
                    // now-dead alias so no write path can still reach it.
                    if self.pkg_var_aliases.remove_new(&key).is_some() {
                        self.symbols.remove_new(&key);
                    }
                    // Bare-imported read materializes at the declared width (the
                    // pkg twin of a local param's `param_meta` entry).
                    if let Some(m) = self
                        .pkg_const_meta
                        .get(pkg)
                        .and_then(|mm| mm.get(&sym.name))
                        .copied()
                    {
                        self.set_meta(key.clone(), m);
                    }
                    // Same pairing as the wildcard arm: the declared range binds with
                    // the value it describes, or the key is cleared.
                    let rng = self
                        .pkg_const_range
                        .get(pkg)
                        .and_then(|mm| mm.get(&sym.name))
                        .copied();
                    match reals.get(&sym.name) {
                        Some(&r) => self.set_real(key.clone(), &sym.name, r),
                        None => self.clear_real(&key),
                    };
                    let Some(v) = v else {
                        // The integer a wildcard bound here belongs to another package.
                        let prev = self.unbind_param(&key);
                        saved_params.push((key, prev));
                        return;
                    };
                    let prev = self.bind_param_value(key.clone(), v);
                    self.bind_param_range(&key, rng);
                    if let Some(ty) = pkg_labels.get(&sym.name) {
                        self.enum_label_types.insert_new(key.clone(), ty.clone());
                    }
                    saved_params.push((key, prev));
                } else if let Some(&net) = self.pkg_vars.get(pkg).and_then(|m| m.get(&sym.name)) {
                    // A2b-prereq: explicit VARIABLE import — bind the alias and
                    // mark it explicit (a later local declaration of this name
                    // is a loud conflict in `add_net`, iverilog-pinned). A name
                    // ALREADY locally bound (header param / earlier net) is the
                    // same conflict, just discovered in the other order — but a
                    // prior WILDCARD binding (const or var, S4) is not a local
                    // declaration: the explicit import wins (§26.8).
                    let wildcard_bound =
                        wc_origin.get_new(&key).is_some_and(|(p, _)| !p.is_empty());
                    if (self.params.contains_new(&key) && !wildcard_bound)
                        || (self.symbols.contains_new(&key)
                            && !self.pkg_var_aliases.contains_new(&key))
                    {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "explicit import of `{}` from package `{pkg}` \
                                 conflicts with a local declaration of the same \
                                 name",
                                sym.name
                            ),
                        );
                    } else {
                        if wildcard_bound {
                            // unbind the losing wildcard (every namespace: §2 🆕 U
                            // added the >64-bit one, whose value the readers that
                            // ask `wide_param_bits` first answered over this
                            // variable — `W=18446744073709551625 b=8` where iverilog
                            // and sv2v print the variable's `W=5 b=8`).
                            let prev = self.unbind_param(&key);
                            self.clear_real(&key);
                            saved_params.push((key.clone(), prev));
                            self.pkg_var_aliases.remove_new(&key);
                            self.clear_wide_raw(&key);
                        }
                        explicit_imports.insert_new(key.clone(), (pkg.to_string(), same_scope));
                        self.symbols.insert_new(key.clone(), net);
                        self.pkg_var_aliases
                            .insert_new(key, (pkg.to_string(), true));
                    }
                } else if !self
                    .pkg_funcs
                    .get(pkg)
                    .is_some_and(|f| f.contains_key(&sym.name))
                    && !self
                        .pkg_tasks
                        .get(pkg)
                        .is_some_and(|t| t.contains_key(&sym.name))
                    && !self
                        .pkg_types
                        .get(pkg)
                        .is_some_and(|t| t.contains(&sym.name))
                {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!("package `{pkg}` has no symbol `{}`", sym.name),
                    );
                }
                // A type import (`import p::my_t`) binds nothing in elaborate — the
                // parser already copied the scoped type twin to the bare name.
            }
        }
    }

    /// The `func_table` entry a BARE callee name names here, generate scopes included.
    ///
    /// ONE funnel for every membership predicate that used to index `func_table`
    /// directly with a bare name (the let-vs-callable route, the statement-position
    /// call route, the hoists, the block-local gates, the dyn-array formal probe, …).
    /// Each of those bare lookups is a question about the SAME name the call site will
    /// resolve, so answering it with a different rule is how a generate-scoped routine
    /// gets classified as "not a routine" by one pass and called by the next.
    pub(crate) fn lookup_func(&self, bare: &str) -> Option<&ast::FunctionDef> {
        self.func_table
            .get(&self.resolve_rtn_key(bare))
            .map(crate::lexscope::RtnEntry::filed)
    }

    /// [`Self::lookup_func`] for tasks.
    pub(crate) fn lookup_task(&self, bare: &str) -> Option<&ast::TaskDef> {
        self.task_table
            .get(&self.resolve_rtn_key(bare))
            .map(crate::lexscope::RtnEntry::filed)
    }

    /// Does a BARE callee name a function visible here? — [`Self::lookup_func`] as a
    /// predicate.
    pub(crate) fn has_func(&self, bare: &str) -> bool {
        self.lookup_func(bare).is_some()
    }

    /// Does a BARE callee name a task visible here? — [`Self::lookup_task`] as a
    /// predicate.
    pub(crate) fn has_task(&self, bare: &str) -> bool {
        self.lookup_task(bare).is_some()
    }

    /// The package a routine KEY belongs to: `pkg::name` carries it in the key, an
    /// explicitly imported bare name carries it in `rtn_pkg`, everything else is a
    /// plain module routine.
    pub(crate) fn rtn_key_pkg(&self, key: &RtnKey) -> Option<String> {
        let out = match lexscope::rtn_scoped_pkg(key) {
            Some(pkg) => Some(pkg.to_string()),
            None => self.rtn_pkg.get(key).cloned(),
        };
        self.dual_seen(
            crate::DualQ::RtnPkg,
            || lexscope::pkg_ans(out.as_deref()),
            |r| self.rtn_pkg_rec(key, r),
        );
        out
    }

    /// Make every same-package routine that `root` transitively CALLS reachable
    /// under its scoped key `pkg::name`.
    ///
    /// A routine's body resolves in its own declaring scope (IEEE 1800 §26.3), but
    /// vita lowers every body with the caller module's flat tables live. Scoped keys
    /// are how the body still finds its own siblings: `resolve_rtn_key` prefers
    /// `pkg::n` while that body is being lowered, and nothing else can see the key,
    /// so a module-local `n` is untouched and two packages can never collide.
    ///
    /// Shared by both entry points — an explicit `import pkg::f;` and a scoped
    /// `pkg::f()` call — because they need exactly the same thing.
    pub(crate) fn inject_pkg_callees(&mut self, pkg: &str, root: &str) -> Vec<String> {
        let (funcs, tasks) = match (self.pkg_funcs.get(pkg), self.pkg_tasks.get(pkg)) {
            (Some(f), Some(t)) => (f.clone(), t.clone()),
            _ => return Vec::new(),
        };
        // ⚠️ Every injected callee must be FREE-NAME CLOSED, not just the root.
        // The admission (`pkg_func_self_contained`) ran on the root only while this
        // walk is TRANSITIVE, so a sibling whose body names something free was
        // injected anyway and then lowered with the caller module's tables live —
        // binding that free name to the CALLER's net, silently:
        //   package p; function h(x); return x + zz; endfunction   // zz free
        //              function g(m); return h(m);   endfunction
        //   module t; int zz; … p::g(1) → 101, iverilog: "Unable to bind zz in p.h"
        // A callee that fails the check is NOT injected and its name is returned, so
        // the caller can say why instead of leaving a bare "undeclared function".
        let (const_names, var_names) = self.pkg_scope_names(pkg);
        let rtn_names: std::collections::BTreeSet<String> =
            funcs.keys().chain(tasks.keys()).cloned().collect();
        let mut refused: Vec<String> = Vec::new();
        let pkg = pkg.to_string();
        let mut want: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        // A routine's callees live in its BODY and in its formals' DEFAULT values
        // (`input [31:0] a = h() + 1`): §13.5.4 evaluates a default in the declaring
        // scope, so a same-package `h` there must be reachable under its scoped key
        // too, or the default's call binds to a same-named MODULE routine (measured:
        // `GH2=64` for both oracles' `8`).
        if let Some(f) = funcs.get(root) {
            collect_callee_func(f, &mut want);
        }
        if let Some(t) = tasks.get(root) {
            collect_callee_task(t, &mut want);
        }
        let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        seen.insert(root.to_string());
        while let Some(n) = want.iter().next().cloned() {
            want.remove(&n);
            if !seen.insert(n.clone()) {
                continue;
            }
            let f = funcs.get(&n).cloned();
            let t = tasks.get(&n).cloned();
            if f.is_none() && t.is_none() {
                continue; // not this package's — a local, or another import
            }
            let key = lexscope::rtn_key_scoped(&pkg, &n);
            if let Some(f) = f {
                collect_callee_func(&f, &mut want);
                self.dual_seen(
                    crate::DualQ::B15PkgFunc,
                    || (),
                    |_| crate::lexscope::BodyDecls::of_function(&f).flat_exact_routine(),
                );
                if pkg_func_self_contained(&f, &const_names, &var_names, &rtn_names) {
                    self.rtn_birth_func(
                        key.clone(),
                        f,
                        lexscope::BirthMode::KeepExisting,
                        lexscope::RtnOrigin::Pkg,
                        Some(&pkg),
                    );
                } else {
                    refused.push(n.clone());
                }
            }
            if let Some(t) = t {
                collect_callee_task(&t, &mut want);
                self.dual_seen(
                    crate::DualQ::B16PkgTask,
                    || (),
                    |_| crate::lexscope::BodyDecls::of_task(&t).flat_exact_routine(),
                );
                if pkg_task_self_contained(&t, &const_names, &var_names, &rtn_names) {
                    self.rtn_birth_task(
                        key,
                        t,
                        lexscope::BirthMode::KeepExisting,
                        lexscope::RtnOrigin::Pkg,
                        Some(&pkg),
                    );
                } else {
                    refused.push(n.clone());
                }
            }
        }
        refused
    }

    /// [`pkg_func_self_contained`] for a TASK — same write/read sets, same walk.
    /// A task has no return-by-name, so its own name is not writable.
    fn task_self_contained_impl(
        task: &ast::TaskDef,
        pkg_const_names: &std::collections::BTreeSet<String>,
        pkg_var_names: &std::collections::BTreeSet<String>,
        pkg_rtn_names: &std::collections::BTreeSet<String>,
    ) -> bool {
        let names: std::collections::BTreeSet<String> = rtn_declared_names(
            &task.ports,
            &task.body_decls,
            &task.body_enums,
            &task.body,
            None,
        )
        .union(pkg_var_names)
        .cloned()
        .collect();
        let read_names: std::collections::BTreeSet<String> =
            names.union(pkg_const_names).cloned().collect();
        pkg_decls_pure(&task.body_decls, &read_names, pkg_rtn_names)
            && pkg_stmt_pure_with(&task.body, &names, &read_names, pkg_rtn_names)
    }

    /// §2 🆕 L ⓦ: the constant-interpreter half of [`Self::apply_import_routines`] —
    /// the imported package's FUNCTIONS join `const_func_table`, so a constant
    /// context (a header default, a `localparam`, a range bound) folds `dbl(W)`
    /// through the package's body, under the same §26.3 rules as the runtime table:
    /// an explicit import wins, a local definition wins a wildcard, two wildcards of
    /// one name are ambiguous (unbound — the use site stays loud). `const_fn_pkg`
    /// records the package so the body folds in ITS constant scope.
    /// `is_cu`: this import came from the COMPILATION UNIT (`$unit`), not from the
    /// scope's own text. Both lanes chain `cu_imports` in front of the scope's own
    /// imports, so the index against `cu_imports.len()` is the only thing that tells
    /// the two apart — and §26.3's "an explicit import of a name the scope declares
    /// itself is an error" is about an import IN THAT SCOPE. A `$unit` import is an
    /// OUTER scope, which §26.4 simply lets the local declaration shadow.
    pub(crate) fn apply_import_const_funcs(
        &mut self,
        imp: &ast::ImportDecl,
        local_funcs: &std::collections::BTreeSet<String>,
        wc_fn: &mut BTreeMap<String, String>,
        explicit_fn: &mut std::collections::BTreeSet<String>,
        is_cu: bool,
    ) {
        let pkg = imp.pkg.name.to_string();
        let Some(funcs) = self.pkg_funcs.get(&pkg).cloned() else {
            return; // unknown package already diagnosed in the const pass
        };
        match &imp.item {
            None => {
                for (n, f) in funcs {
                    if explicit_fn.contains(&n) || local_funcs.contains(&n) {
                        continue;
                    }
                    match wc_fn.get(&n).map(String::as_str) {
                        Some("") => {} // already ambiguous: stay unbound
                        Some(prev) if prev != pkg => {
                            self.const_func_table.remove(&n);
                            self.const_fn_pkg.remove(&n);
                            wc_fn.insert(n, String::new());
                        }
                        Some(_) => {} // same package, idempotent
                        None => {
                            self.const_func_table.insert(n.clone(), f);
                            self.const_fn_pkg.insert(n.clone(), pkg.clone());
                            wc_fn.insert(n, pkg.clone());
                        }
                    }
                }
            }
            Some(item) => {
                let n = item.name.to_string();
                let Some(f) = funcs.get(&n) else { return };
                // IEEE §26.3: an explicit import of a name the importing scope declares
                // itself is an error (iverilog refuses it; verilator answers the local).
                // The constant table used to answer the package's function here where
                // the runtime table answered the local's (review A S1-D1: `X=8` beside
                // `r=40`, a value no oracle prints) — one loud funnel, like the
                // constant collision in `apply_import_consts`.
                if local_funcs.contains(&n) {
                    // Round-3 R2-1: …but only when the import is in the SAME scope.
                    // A `$unit` import is an outer scope the local declaration
                    // shadows (§26.4), which is what both oracles do: `import pk::g;`
                    // at file scope beside a module's own `function g` prints 1040 in
                    // iverilog AND verilator, where this arm refused the design (d2/r02
                    // — false-loud on a legal design, here since `iface-pkg-routine`).
                    // Either way the local WINS, so the insert is skipped in both.
                    if !is_cu {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "explicit import of `{n}` from package `{pkg}` conflicts with a \
                                 local declaration of the same name"
                            ),
                        );
                    }
                    return;
                }
                self.const_func_table.insert(n.clone(), f.clone());
                self.const_fn_pkg.insert(n.clone(), pkg);
                explicit_fn.insert(n);
            }
        }
    }

    /// `is_cu`: see [`Self::apply_import_const_funcs`] — a COMPILATION-UNIT import,
    /// which a scope-local declaration shadows rather than collides with.
    pub(crate) fn apply_import_routines(
        &mut self,
        imp: &ast::ImportDecl,
        wc_rtn: &mut BTreeMap<String, String>,
        explicit_rtn: &mut std::collections::BTreeSet<String>,
        is_cu: bool,
    ) {
        // Same-package siblings a WILDCARD-imported routine needs; injected after the
        // loop below (the borrow of `funcs` ends there).
        let mut wildcard_roots: Vec<String> = Vec::new();
        let pkg = imp.pkg.name.to_string();
        let (funcs, tasks) = match (self.pkg_funcs.get(&pkg), self.pkg_tasks.get(&pkg)) {
            (Some(f), Some(t)) => (f.clone(), t.clone()),
            _ => return, // unknown package already diagnosed in the const pass
        };
        match &imp.item {
            None => {
                for (n, f) in funcs {
                    if explicit_rtn.contains(&n) {
                        continue; // explicit import wins
                    }
                    // a LOCAL definition (present, not from a wildcard import) wins.
                    let k = lexscope::rtn_key_bound(&n);
                    if self.func_table.contains_key(&k) && !wc_rtn.contains_key(&n) {
                        continue;
                    }
                    match wc_rtn.get(&n).map(String::as_str) {
                        Some("") => {
                            self.func_table.remove(&k); // already ambiguous: stay unbound
                        }
                        Some(prev) if prev != pkg => {
                            self.func_table.remove(&k); // two wildcard imports ⇒ ambiguous
                            wc_rtn.insert(n, String::new());
                        }
                        Some(_) => {} // same package, idempotent
                        None => {
                            self.rtn_birth_func(
                                k.clone(),
                                f,
                                lexscope::BirthMode::Insert,
                                lexscope::RtnOrigin::Import,
                                Some(&pkg),
                            );
                            self.rtn_pkg.insert(k.clone(), pkg.clone());
                            // ★ The wildcard arm needs the SCOPED injection too. It
                            // looked like it did not — a wildcard puts every sibling in
                            // under its bare name — but a module-local routine of the
                            // same name wins that bare slot, and the imported body then
                            // called the MODULE's version: 1002 where iverilog says 4,
                            // silently, on PRE and POST alike. Only the explicit-import
                            // spelling of the same design was fixed.
                            wildcard_roots.push(n.clone());
                            wc_rtn.insert(n, pkg.clone());
                        }
                    }
                }
                for (n, t) in tasks {
                    if explicit_rtn.contains(&n) {
                        continue;
                    }
                    let k = lexscope::rtn_key_bound(&n);
                    if self.task_table.contains_key(&k) && !wc_rtn.contains_key(&n) {
                        continue;
                    }
                    match wc_rtn.get(&n).map(String::as_str) {
                        Some("") => {
                            self.task_table.remove(&k);
                        }
                        Some(prev) if prev != pkg => {
                            self.task_table.remove(&k);
                            wc_rtn.insert(n, String::new());
                        }
                        Some(_) => {}
                        None => {
                            self.rtn_birth_task(
                                k.clone(),
                                t,
                                lexscope::BirthMode::Insert,
                                lexscope::RtnOrigin::Import,
                                Some(&pkg),
                            );
                            self.rtn_pkg.insert(k.clone(), pkg.clone());
                            wildcard_roots.push(n.clone());
                            wc_rtn.insert(n, pkg.clone());
                        }
                    }
                }
            }
            Some(sym) => {
                // IEEE §26.3: an explicit import of a name the importing scope DECLARES
                // itself is an error (iverilog refuses the design; verilator answers the
                // local). The constant-function lane above has always said so; this arm
                // inserted unconditionally, so `import pk::t;` beside a declared
                // `task t` silently displaced the declaration and answered the
                // PACKAGE's body — `R=44`, a value neither oracle prints (verilator
                // `R=1040`, iverilog rejects). The module lane carried the same
                // silent-wrong before row `iface-subr` made the shape reachable in an
                // interface; one guard closes both.
                //
                // BOTH namespaces in ONE test: IEEE §3.13 puts tasks and functions in a
                // single name space, so a declared `task g` collides with an imported
                // FUNCTION `g` too (and vice versa). Those two spellings used to reach
                // the frame reserver as two routines of one name and report an internal
                // `top.i.$func$g.a redeclared` instead of the conflict the user wrote.
                //
                // `rtn_pkg` is what separates a LOCAL declaration from a name an earlier
                // import bound: every import arm records the package there, and only
                // step (3.5) / the interface window's `register_declared_routine` writes
                // a table row without one. So a repeated `import pk::t;` and a
                // wildcard-then-explicit sequence stay idempotent, as before.
                //
                // Gated on the package actually HAVING a routine of that name, mirroring
                // the constant lane's `let Some(f) = … else { return }`: an
                // `import pk::X` of a CONSTANT is `apply_import_consts`'s collision to
                // report, not this one's.
                let n = &sym.name;
                let k = lexscope::rtn_key_bound(n);
                if (funcs.contains_key(n) || tasks.contains_key(n))
                    && (self.func_table.contains_key(&k) || self.task_table.contains_key(&k))
                    && !self.rtn_pkg.contains_key(&k)
                {
                    // Round-3 R2-1 (`is_cu`) and differential R2-2 (the duplicate):
                    // the local declaration wins in every branch below, so the insert
                    // is always skipped; the only question is who SAYS so.
                    //
                    // * `is_cu` — nobody. A `$unit` import is an outer scope the local
                    //   shadows (§26.4); both oracles run d2/r01 and print `R=1040`.
                    // * the local is a FUNCTION and the package has a FUNCTION of that
                    //   name — the CONSTANT lane, which has already reported it by the
                    //   time this runs. Both lanes fill `local_const_funcs` from every
                    //   `ModuleItem::Func` of the scope, and both tables start empty
                    //   per scope, so "a scope-local function is in `func_table`
                    //   without an `rtn_pkg` entry" and "it is in `local_const_funcs`"
                    //   are the same set; the extra `funcs.contains_key` term is what
                    //   the constant lane's own early return (`funcs.get(&n) else
                    //   return`) adds. Without this the line printed TWICE and
                    //   `errors=1` became `errors=2` in BOTH lanes (d2/m03, d2/a09).
                    // * otherwise — here. That is every cross-namespace spelling the
                    //   constant lane structurally cannot see: a declared TASK (s26),
                    //   an imported FUNCTION onto a declared TASK (s28), and an
                    //   imported TASK onto a declared FUNCTION (s30, where the package
                    //   has no function of the name at all).
                    let const_lane_reported =
                        funcs.contains_key(n) && self.func_table.contains_key(&k);
                    if !is_cu && !const_lane_reported {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "explicit import of `{n}` from package `{pkg}` conflicts with a \
                                 local declaration of the same name"
                            ),
                        );
                    }
                    return;
                }
                // explicit import always wins (override + protect from wildcards).
                explicit_rtn.insert(sym.name.clone());
                if let Some(f) = funcs.get(&sym.name) {
                    self.rtn_birth_func(
                        k.clone(),
                        f.clone(),
                        lexscope::BirthMode::Overwrite,
                        lexscope::RtnOrigin::Import,
                        Some(&pkg),
                    );
                    self.rtn_pkg.insert(k.clone(), pkg.clone());
                }
                if let Some(t) = tasks.get(&sym.name) {
                    self.rtn_birth_task(
                        k.clone(),
                        t.clone(),
                        lexscope::BirthMode::Overwrite,
                        lexscope::RtnOrigin::Import,
                        Some(&pkg),
                    );
                    self.rtn_pkg.insert(k.clone(), pkg.clone());
                }
                // ★ A routine's body resolves in ITS OWN declaring scope (IEEE 1800
                // §26.3: an import controls what the IMPORTING scope may name, not how
                // the imported item's already-declared body resolves). vita lowers every
                // body with the caller module's flat `func_table` live, so
                // `import p::f2;` used to leave `f2`'s own call to same-package `f1`
                // unresolvable (E3010) while `import p::*` worked BY ACCIDENT — it
                // happens to put every sibling in the table under its bare name.
                //
                // Pull in the same-package routines the imported one actually needs
                // (transitive callees) under the SCOPED key `pkg::name` only. Scoped
                // keys are an existing shape (`inline_pkg_function` builds them for
                // `p::f()` calls), and keying this way is both simpler and MORE
                // conformant than injecting bare names: the module still cannot call
                // `f1` by its bare name, a module-local `f1` is untouched, and two
                // packages can never collide — so no ambiguity bookkeeping is needed.
                // `resolve_rtn_key` is the lookup half: while a package routine's body
                // is being lowered, a bare callee tries `pkg::name` first.
                // A sibling that is not free-name closed stays out (it would bind its
                // free name to a caller net); the call site is then loud, which is the
                // pre-existing behaviour for that shape. Not escalated here because an
                // import is not a use — the module may never call it.
                let _ = self.inject_pkg_callees(&pkg, &sym.name);
            }
        }
        for r in wildcard_roots {
            let _ = self.inject_pkg_callees(&pkg, &r);
        }
    }
}
