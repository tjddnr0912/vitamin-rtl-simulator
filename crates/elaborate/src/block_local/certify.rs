//! §5.2 Q-LEXWALK's debug-only certifies: for every process and subroutine body of an instance's
//! module (enumerated by production's own `for_each_proc` / `for_each_subroutine_body`), the record
//! `lexscope::BodyDecls` is built and
//!   C-COLL x4 — each of the four lexical collectors, called here with arguments under which it
//!     keeps every declaration its descent meets, returns a view of the record, in order and by
//!     value ;
//!   C-DECLS — the record holds the declarators and carriers a derive-serde count of the same body
//!     (`decl_count`) meets.
//! A `false` is a panic with a constant message and the label (certify, enumerator, body ordinal,
//! body span). The driver takes no `self`: it reads no Elaborator state and writes none. Called
//! only under `cfg!(debug_assertions) && !self.had_error` (instance.rs, iface_inst.rs).
//!
//! §5.2 Q-SCOPEBIND B1-0 adds the same certifies on the package bodies a compute call is given
//! (`extra`) and on the body the on-demand feed adds (`fed`), and PA on the scoped set each compute
//! call returns (`certify_scoped_set`, labelled by its call site). On the use side of the record:
//!   C-USES, C-KINDS — on every root form (a bare body, a process, a routine definition) the record's
//!     identifier rows and declared-name rows equal the widened derive-serde count of the same root
//!     (`decl_count::count_names`) ;
//!   C-RTN — on each routine definition of the module, the declared names the record classes IN (by
//!     `rtn_class`, a fn of (kind, in_descent) alone) are the set `rtn_declared_names` builds ;
//!   C-ENUM — the definitions `routine_defs` returns are, in order, the bodies
//!     `for_each_subroutine_body` yields.

use super::*;
use crate::block_local_class::{for_each_proc, for_each_subroutine_body};
use crate::lexscope::BodyDecls;
use crate::pkg_body_scope::rtn_declared_names;
use hdl_ast::walk::NameKind;

/// A routine definition of a module.
enum RoutineRef<'a> {
    Function(&'a ast::FunctionDef),
    Task(&'a ast::TaskDef),
}

/// The routine definitions of `items`, in the order `for_each_subroutine_body` yields their bodies:
/// the items in order, a `generate` construct's items entered in place (C-ENUM's first operand).
fn routine_defs<'a>(items: &'a [ast::ModuleItem]) -> Vec<RoutineRef<'a>> {
    let mut out = Vec::new();
    let mut work: Vec<&'a ast::ModuleItem> = items.iter().rev().collect();
    while let Some(item) = work.pop() {
        match item {
            ast::ModuleItem::Task(t) => out.push(RoutineRef::Task(t)),
            ast::ModuleItem::Func(f) => out.push(RoutineRef::Function(f)),
            ast::ModuleItem::Generate(g) => {
                let mut flat = Vec::new();
                gen_flat(&g.items, &mut flat);
                work.extend(flat.into_iter().rev());
            }
            _ => {}
        }
    }
    out
}

/// The module items below generate items, in order.
fn gen_flat<'a>(items: &'a [ast::GenItem], out: &mut Vec<&'a ast::ModuleItem>) {
    for it in items {
        match it {
            ast::GenItem::For { body, .. } | ast::GenItem::Block { items: body, .. } => {
                gen_flat(body, out)
            }
            ast::GenItem::If { then_b, else_b, .. } => {
                gen_flat(then_b, out);
                gen_flat(else_b, out);
            }
            ast::GenItem::Case { items, .. } => {
                for ci in items {
                    match ci {
                        ast::GenCaseItem::Match { body, .. }
                        | ast::GenCaseItem::Default { body, .. } => gen_flat(body, out),
                    }
                }
            }
            ast::GenItem::Item(mi) => out.push(mi),
        }
    }
}

/// C-RTN's classes: a declared name the routine's scope holds (IN), or one of the classes it does not.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RtnClass {
    In,
    /// a block declaration below a skipped route
    O1,
    /// an SVA local
    O2,
    /// a `with` iterator, written or implicit
    O3,
    /// a typedef name
    O4,
    /// a task's own name
    O5,
    /// a block / fork label
    O6,
    /// a struct member
    O7,
}

/// THE PROJECTION: the class of a declared-name row, from its kind and `in_descent` alone.
fn rtn_class(kind: NameKind, in_descent: bool) -> RtnClass {
    match (kind, in_descent) {
        (NameKind::TfPort, true | false) => RtnClass::In,
        (NameKind::EnumLabel, true | false) => RtnClass::In,
        (NameKind::DeclRoot, true | false) => RtnClass::In,
        (NameKind::DeclStmt, true) => RtnClass::In,
        (NameKind::DeclStmt, false) => RtnClass::O1,
        (NameKind::FunctionName, true | false) => RtnClass::In,
        (NameKind::SvaLocal, true | false) => RtnClass::O2,
        (NameKind::WithIter, true | false) => RtnClass::O3,
        (NameKind::TypedefName, true | false) => RtnClass::O4,
        (NameKind::TaskName, true | false) => RtnClass::O5,
        (NameKind::BlockLabel, true | false) => RtnClass::O6,
        (NameKind::ForkLabel, true | false) => RtnClass::O6,
        (NameKind::StructMember, true | false) => RtnClass::O7,
    }
}

/// Every kind: C-RTN's table runs the projection over each, with both `in_descent` values. A kind
/// missing here leaves its rows with no cell, which `agrees_rtn` reports as a mismatch.
const KINDS: [NameKind; 12] = [
    NameKind::WithIter,
    NameKind::DeclRoot,
    NameKind::DeclStmt,
    NameKind::EnumLabel,
    NameKind::FunctionName,
    NameKind::BlockLabel,
    NameKind::ForkLabel,
    NameKind::StructMember,
    NameKind::SvaLocal,
    NameKind::TaskName,
    NameKind::TfPort,
    NameKind::TypedefName,
];

/// The projection's table: (kind, in_descent, IN) for every kind and both `in_descent` values.
fn rtn_table() -> Vec<(NameKind, bool, bool)> {
    let mut t = Vec::new();
    for k in KINDS {
        for d in [true, false] {
            t.push((k, d, rtn_class(k, d) == RtnClass::In));
        }
    }
    t
}

/// HT-COVER / HT-ROUTE (tests): whether the record's declared-name rows of the cell (the kind whose
/// key is `key`, `in_descent`) are spelled exactly `want` — asked through C-RTN's own compare, with
/// a table that classes that one cell IN.
#[cfg(test)]
fn holds(
    rec: &BodyDecls<'_>,
    key: &str,
    in_descent: bool,
    want: &std::collections::BTreeSet<String>,
) -> bool {
    let mut t = Vec::new();
    for k in KINDS {
        for d in [true, false] {
            t.push((k, d, k.key() == key && d == in_descent));
        }
    }
    rec.agrees_rtn(&t, want)
}

/// What the serde counter observed over a root (HT-COVER v1-v4, HT-ROUTE): its position rows, its
/// DECL / LABEL rows as (kind key, spelling), its implicit `item` count, and each `Stmt::Block` /
/// `Stmt::Fork` frame's route with its span.
#[cfg(test)]
#[allow(clippy::type_complexity)] // four lists, tests only ; an alias would hide the `String` from H7's census
fn seen_of(
    counted: (
        Vec<(
            String,
            u32,
            u32,
            Vec<(&'static str, u32, u32)>,
            (&'static str, &'static str, String),
            Option<(u32, u32)>,
        )>,
        Vec<(
            &'static str,
            &'static str,
            &'static str,
            &'static str,
            String,
            u32,
            u32,
        )>,
        usize,
        Vec<(String, u32, u32)>,
    ),
) -> (
    std::collections::BTreeSet<(&'static str, &'static str, String)>,
    Vec<(String, String)>,
    usize,
    Vec<(String, u32, u32)>,
) {
    let (uses, kinds, implicit, routes) = counted;
    let rows = uses.into_iter().map(|u| u.4).collect();
    let mut keys = Vec::new();
    for (ty, variant, field, class, spelling, _, _) in kinds {
        let mut k = String::from(ty);
        if !variant.is_empty() {
            k.push_str("::");
            k.push_str(variant);
        }
        k.push('.');
        k.push_str(field);
        k.push('@');
        k.push_str(class);
        keys.push((k, spelling));
    }
    (rows, keys, implicit, routes)
}

impl Elaborator<'_> {
    /// Certify every process and subroutine body of `module`, every process and every routine
    /// definition as a root, and the definition enumerator (see the module doc).
    pub(crate) fn certify_body_decls(module: &ast::ModuleDecl) {
        let mut ordinal = 0usize;
        for_each_proc(&module.body, &mut |p, _| {
            Self::certify_body(&p.body, "proc", ordinal);
            Self::certify_proc(p, ordinal);
            ordinal += 1;
        });
        let mut ordinal = 0usize;
        let mut bodies: Vec<(u32, u32)> = Vec::new();
        for_each_subroutine_body(&module.body, &mut |body, _| {
            Self::certify_body(body, "subroutine", ordinal);
            let sp = body.span();
            bodies.push((sp.lo, sp.hi));
            ordinal += 1;
        });
        let defs = routine_defs(&module.body);
        let mut spans: Vec<(u32, u32)> = Vec::new();
        for d in &defs {
            let sp = match d {
                RoutineRef::Function(f) => f.body.span(),
                RoutineRef::Task(t) => t.body.span(),
            };
            spans.push((sp.lo, sp.hi));
        }
        assert!(
            spans == bodies,
            "Q-SCOPEBIND certify failed: C-ENUM (module span {}..{}: {} definitions, {} bodies)",
            module.span.lo,
            module.span.hi,
            spans.len(),
            bodies.len()
        );
        for (ordinal, d) in defs.iter().enumerate() {
            match d {
                RoutineRef::Function(f) => Self::certify_function(f, ordinal),
                RoutineRef::Task(t) => Self::certify_task(t, ordinal),
            }
        }
    }

    /// PA: every name the scoped set `map` gives a carrier (keyed by the carrier's span lo) has a
    /// row of that lo in the gather the same compute call returned (PA-C), and for each such row
    /// (lo, hi) a body the call was given declares the name on a carrier of that span (PA-R). The
    /// bodies are enumerated as the gather's feed enumerates them: the module's processes, its
    /// subroutines, then `refs`. `site` names the call site in the panic ; an empty map needs no row.
    pub(crate) fn certify_scoped_set(
        module: &ast::ModuleDecl,
        refs: &[&ast::Stmt],
        map: &BTreeMap<u32, std::collections::BTreeSet<String>>,
        gather: &ScopedGather,
        site: &str,
    ) {
        if map.is_empty() {
            return;
        }
        let mut need: Vec<(&str, u32, u32, bool)> = Vec::new();
        for (lo, names) in map {
            for name in names {
                let before = need.len();
                for row in gather.per_name.get(name).into_iter().flatten() {
                    if row.0 == *lo {
                        need.push((name.as_str(), row.0, row.1, false));
                    }
                }
                assert!(
                    need.len() > before,
                    "Q-SCOPEBIND certify failed: PA-C ({site}: scoped carrier at {lo}: a name with no gather row)"
                );
            }
        }
        let mut mark = |body: &ast::Stmt| {
            let rec = BodyDecls::of(body);
            for n in need.iter_mut().filter(|n| !n.3) {
                n.3 = rec.declares_on(n.0, n.1, n.2);
            }
        };
        for_each_proc(&module.body, &mut |p, _| mark(&p.body));
        for_each_subroutine_body(&module.body, &mut |body, _| mark(body));
        for body in refs {
            mark(body);
        }
        for (_, lo, hi, met) in &need {
            assert!(
                *met,
                "Q-SCOPEBIND certify failed: PA-R ({site}: scoped carrier {lo}..{hi}: no body declares the name there)"
            );
        }
    }

    /// The five certifies on one body, and C-USES, C-KINDS on it as a root (R-BODY).
    pub(crate) fn certify_body(body: &ast::Stmt, enumerator: &str, ordinal: usize) {
        let rec = BodyDecls::of(body);
        let label = |certify: &str| {
            let sp = body.span();
            format!(
                "{certify} ({enumerator} body #{ordinal}, span {}..{})",
                sp.lo, sp.hi
            )
        };
        let mut spanned = Vec::new();
        collect_block_local_decls_spanned(body, &mut Vec::new(), &mut spanned);
        let mut nested = Vec::new();
        gather_nested_block_locals(body, false, &mut nested);
        let empty: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut auto = BTreeMap::new();
        Self::gather_auto_block_locals(body, &empty, true, &mut auto);
        let auto_rows: Vec<(&str, u32, u32)> = auto
            .iter()
            .flat_map(|(n, v)| v.iter().map(move |(lo, hi, _)| (n.as_str(), *lo, *hi)))
            .collect();
        let mut scopes = Vec::new();
        crate::pkg_scoped_frames::decl_scopes(body, &mut scopes);
        let (rows, carriers) = decl_count::count_decls(body);
        let (uses, kinds, implicit, _) = decl_count::count_names(body);
        assert!(
            rec.agrees_spanned(&spanned),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL spanned")
        );
        assert!(
            rec.agrees_nested(&nested),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL nested")
        );
        assert!(
            rec.agrees_auto(&auto_rows),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL auto")
        );
        assert!(
            rec.agrees_scopes(&scopes),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL scopes")
        );
        assert!(
            rec.agrees_total(&rows, &carriers),
            "Q-LEXWALK certify failed: {}",
            label("C-DECLS")
        );
        assert!(
            rec.agrees_uses(&uses),
            "Q-SCOPEBIND certify failed: {}",
            label("C-USES")
        );
        assert!(
            rec.agrees_kinds(&kinds, implicit),
            "Q-SCOPEBIND certify failed: {}",
            label("C-KINDS")
        );
    }

    /// C-USES and C-KINDS on a process as the root (R-PROC).
    pub(crate) fn certify_proc(p: &ast::ProceduralBlock, ordinal: usize) {
        let rec = BodyDecls::of_proc(p);
        let (uses, kinds, implicit, _) = decl_count::count_names(p);
        assert!(
            rec.agrees_uses(&uses),
            "Q-SCOPEBIND certify failed: C-USES (proc root #{ordinal}, span {}..{})",
            p.span.lo,
            p.span.hi
        );
        assert!(
            rec.agrees_kinds(&kinds, implicit),
            "Q-SCOPEBIND certify failed: C-KINDS (proc root #{ordinal}, span {}..{})",
            p.span.lo,
            p.span.hi
        );
    }

    /// C-USES, C-KINDS and C-RTN on a function definition as the root (R-RTN).
    pub(crate) fn certify_function(d: &ast::FunctionDef, ordinal: usize) {
        let rec = BodyDecls::of_function(d);
        let (uses, kinds, implicit, _) = decl_count::count_names(d);
        assert!(
            rec.agrees_uses(&uses),
            "Q-SCOPEBIND certify failed: C-USES (function root #{ordinal}, span {}..{})",
            d.span.lo,
            d.span.hi
        );
        assert!(
            rec.agrees_kinds(&kinds, implicit),
            "Q-SCOPEBIND certify failed: C-KINDS (function root #{ordinal}, span {}..{})",
            d.span.lo,
            d.span.hi
        );
        let want = rtn_declared_names(
            &d.ports,
            &d.body_decls,
            &d.body_enums,
            &d.body,
            Some(d.name.name.as_str()),
        );
        assert!(
            rec.agrees_rtn(&rtn_table(), &want),
            "Q-SCOPEBIND certify failed: C-RTN (function root #{ordinal}, span {}..{})",
            d.span.lo,
            d.span.hi
        );
    }

    /// C-USES, C-KINDS and C-RTN on a task definition as the root (R-RTN).
    pub(crate) fn certify_task(d: &ast::TaskDef, ordinal: usize) {
        let rec = BodyDecls::of_task(d);
        let (uses, kinds, implicit, _) = decl_count::count_names(d);
        assert!(
            rec.agrees_uses(&uses),
            "Q-SCOPEBIND certify failed: C-USES (task root #{ordinal}, span {}..{})",
            d.span.lo,
            d.span.hi
        );
        assert!(
            rec.agrees_kinds(&kinds, implicit),
            "Q-SCOPEBIND certify failed: C-KINDS (task root #{ordinal}, span {}..{})",
            d.span.lo,
            d.span.hi
        );
        let want = rtn_declared_names(&d.ports, &d.body_decls, &d.body_enums, &d.body, None);
        assert!(
            rec.agrees_rtn(&rtn_table(), &want),
            "Q-SCOPEBIND certify failed: C-RTN (task root #{ordinal}, span {}..{})",
            d.span.lo,
            d.span.hi
        );
    }

    /// HT-COVER / HT-ROUTE (tests): what the serde counter observed over a process root.
    #[cfg(test)]
    #[allow(clippy::type_complexity)] // tests only ; an alias would hide the `String` from H7's census
    pub(crate) fn sb_seen_proc(
        r: &ast::ProceduralBlock,
    ) -> (
        std::collections::BTreeSet<(&'static str, &'static str, String)>,
        Vec<(String, String)>,
        usize,
        Vec<(String, u32, u32)>,
    ) {
        seen_of(decl_count::count_names(r))
    }

    /// HT-COVER / HT-ROUTE (tests): whether the cell (`key`, `in_descent`) of a process root's
    /// record is spelled exactly `want`.
    #[cfg(test)]
    pub(crate) fn sb_holds_proc(
        r: &ast::ProceduralBlock,
        key: &str,
        in_descent: bool,
        want: &std::collections::BTreeSet<String>,
    ) -> bool {
        holds(&BodyDecls::of_proc(r), key, in_descent, want)
    }

    /// HT-COVER / HT-ROUTE (tests): what the serde counter observed over a function root.
    #[cfg(test)]
    #[allow(clippy::type_complexity)] // tests only ; an alias would hide the `String` from H7's census
    pub(crate) fn sb_seen_function(
        r: &ast::FunctionDef,
    ) -> (
        std::collections::BTreeSet<(&'static str, &'static str, String)>,
        Vec<(String, String)>,
        usize,
        Vec<(String, u32, u32)>,
    ) {
        seen_of(decl_count::count_names(r))
    }

    /// HT-COVER / HT-ROUTE (tests): whether the cell (`key`, `in_descent`) of a function root's
    /// record is spelled exactly `want`.
    #[cfg(test)]
    pub(crate) fn sb_holds_function(
        r: &ast::FunctionDef,
        key: &str,
        in_descent: bool,
        want: &std::collections::BTreeSet<String>,
    ) -> bool {
        holds(&BodyDecls::of_function(r), key, in_descent, want)
    }

    /// HT-COVER / HT-ROUTE (tests): what the serde counter observed over a task root.
    #[cfg(test)]
    #[allow(clippy::type_complexity)] // tests only ; an alias would hide the `String` from H7's census
    pub(crate) fn sb_seen_task(
        r: &ast::TaskDef,
    ) -> (
        std::collections::BTreeSet<(&'static str, &'static str, String)>,
        Vec<(String, String)>,
        usize,
        Vec<(String, u32, u32)>,
    ) {
        seen_of(decl_count::count_names(r))
    }

    /// HT-COVER / HT-ROUTE (tests): whether the cell (`key`, `in_descent`) of a task root's
    /// record is spelled exactly `want`.
    #[cfg(test)]
    pub(crate) fn sb_holds_task(
        r: &ast::TaskDef,
        key: &str,
        in_descent: bool,
        want: &std::collections::BTreeSet<String>,
    ) -> bool {
        holds(&BodyDecls::of_task(r), key, in_descent, want)
    }

    /// HT-COVER / HT-ROUTE (tests): what the serde counter observed over a bare body root.
    #[cfg(test)]
    #[allow(clippy::type_complexity)] // tests only ; an alias would hide the `String` from H7's census
    pub(crate) fn sb_seen_body(
        r: &ast::Stmt,
    ) -> (
        std::collections::BTreeSet<(&'static str, &'static str, String)>,
        Vec<(String, String)>,
        usize,
        Vec<(String, u32, u32)>,
    ) {
        seen_of(decl_count::count_names(r))
    }

    /// HT-COVER / HT-ROUTE (tests): whether the cell (`key`, `in_descent`) of a bare body root's
    /// record is spelled exactly `want`.
    #[cfg(test)]
    pub(crate) fn sb_holds_body(
        r: &ast::Stmt,
        key: &str,
        in_descent: bool,
        want: &std::collections::BTreeSet<String>,
    ) -> bool {
        holds(&BodyDecls::of(r), key, in_descent, want)
    }
}
