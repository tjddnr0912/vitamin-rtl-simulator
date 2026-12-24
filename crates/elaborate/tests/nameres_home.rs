//! Q-NAMERES S1, the home test of the record's first reads, by `syn` over the production
//! files of `crates/elaborate/src` (a file under `src/tests/`, a `tests.rs` / `*_tests.rs`
//! and an item under `#[cfg(test)]` are test code, not counted):
//!
//! - N1 FORGED: the nodes elaborate builds itself carry `UseId::FORGED` (or come from
//!   `Ident::forged`): their sites are counted, `== 44` (PREMISE b9-n1 P5: 42 sites in 18
//!   files at 24271146, none building a module name ; Q-NAMERES S4.4a's generate.rs FORGED
//!   compare the 43rd, S5.3c's Use::is_forged the 44th) — a new forged site is a unit's
//!   decision, not a silent addition.
//! - N2 no raw id: no production `UseId(..)` construction (the ids are `number_walk`'s
//!   alone).
//! - N3 READS: the five instantiation reads ask the record — `Bindings::module` /
//!   `Bindings::is_iface` with an instantiation name's id, per (file, fn) — and nothing else
//!   asks it.
//! - N4 TEXT: every production read of an instantiation name's TEXT (`<e>.module_name.name`)
//!   per (file, fn): the five reads' sites hold none but the unknown-module message ; a new
//!   text read of the name fails here (the reads S1 leaves on text are listed: the bind
//!   loop, the interface instance's own lookup, the hierarchical size facts, the worklib
//!   closure walk, the binder itself).
//! - N5 ONE NUMBERING POINT: over the production files of every `crates/*/src`, the
//!   `number_walk` calls are exactly one, in `elaborate/src/driver.rs` `run` (a second
//!   numbering pass would renumber the ids the binder keyed its record on).
//! - N6 IN PLACE (the S1 cost fix): `Elaborator::run`'s `unit` input is `&mut
//!   ast::SourceUnit`, its `number_walk` call's argument is that parameter's path `unit`,
//!   and nothing in `run` clones `unit` (`unit.clone()` / `clone(unit)` / `to_owned`). S1
//!   numbered a clone of the whole unit (+65..72 % of its elaboration instruction rise, a
//!   second AST in memory: COSTATTR Q3) ; this fails on that shape.
//! - N7 FORMALS (S3): the named-association reads ask the record — `<e>.nr.is_formal` /
//!   `<e>.nr.formal`, and `Elaborator::conn_is_port` (ports.rs, the record's port question),
//!   per (file, fn): params.rs `resolve_param_overrides`, ports.rs `conn_is_port` and
//!   `wire_ports` (the `.*` explicit check and the connection find through `conn_is_port`,
//!   the unknown-connection check directly), instance_array.rs `elaborate_instance_array`. A
//!   reader that reverts to its text is output-equal by construction (PREMISE b9-n3 P5: 0 of
//!   37 cells per site drop) ; this rule is what sees it.
//! - N8 PKG READS (S2): every `<e>.nr.pkg_get(&self.<table>, ..)` per (file, fn, table), 64 in
//!   22 files (W/batch9/n2/neutral Q6: 30 of them reached by no pin) — a site reverted to
//!   its own table's text drops a count here.
//! - N9 PKG ARMS (S2): inside a `PkgScoped` region (a match arm, an `if let`, the rest of a
//!   block after a `let .. else` whose pattern names `PkgScoped`) no package value table is
//!   read other than as `pkg_get`'s table argument (the want is empty).
//! - N10 DEBUG-FILLED (S5.4): what lexscope holds for a debug build alone is made and read in
//!   debug code alone (HDBG keeps `debug_assertions` out of lexscope, so no type there says so).
//!   Two kinds, both derived. (a) A profile flag: a parameter of a lexscope fn that some call
//!   passes `cfg!(debug_assertions)`. Every call passes it so ; it is read as an `if` condition
//!   alone ; the fns called under it run nowhere else ; a lexscope fn of another type that reads
//!   a field they alone touch is called in debug code only. (b) A free fn a file of `DEBUG_FILES`
//!   shows outside itself is called in debug code only. Debug code is a `debug_assert*!`'s arguments, the
//!   first branch of `if cfg!(debug_assertions)`, and what a `#[cfg(debug_assertions)]` or
//!   `#[cfg(test)]` (an item, a method, a `let`, a block) switches off ; an `else` and a `!`
//!   are release code. Not seen: a fn taken as a value under another name, and a field read through
//!   a method of the filler's own type.
//!
//! Each rule has a planted control (`controls_*`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

mod pinform;

/// The rows of a section of nameres_home.tables (PLAN-pinform C5: the pins this file held as consts until C5, each read
/// back here through the role file ; cells trimmed, the header left out).
fn nr_data(section: &str) -> Vec<Vec<String>> {
    pinform::data_rows("nameres_home.tables", section, "nameres_home")
}

/// a row's count cell
fn nr_count(section: &str, r: &[String], i: usize) -> usize {
    r.get(i).and_then(|c| c.parse().ok()).unwrap_or_else(|| {
        panic!("nameres_home.tables#{section}: row {r:?} has no count in column {i}")
    })
}

/// a (file, fn, x, count) section
fn nr_data3(section: &str) -> Vec<(String, String, String, usize)> {
    nr_data(section)
        .iter()
        .map(|r| {
            assert_eq!(r.len(), 4, "nameres_home.tables#{section}: row {r:?}");
            (
                r[0].clone(),
                r[1].clone(),
                r[2].clone(),
                nr_count(section, r, 3),
            )
        })
        .collect()
}

/// N1: the forged sites' count (nameres_home.tables#FORGED_SITES, RULED). Q-NAMERES S4.4a (2026-12-18): 42 -> 43,
/// generate.rs's unnamed-label test `l.id == UseId::FORGED` (the label id of an unnamed generate construct is
/// DeclId::Construct(span lo), PLAN-s4 3.2 C2)
fn forged_sites() -> usize {
    let r = nr_data("FORGED_SITES");
    assert!(
        r.len() == 1 && r[0].len() == 1,
        "nameres_home.tables#FORGED_SITES is one count, not {r:?}"
    );
    r[0][0]
        .parse()
        .unwrap_or_else(|e| panic!("FORGED_SITES {r:?}: {e}"))
}

/// N3: (file, fn, method) -> count (nameres_home.tables#READS).
fn reads() -> Vec<(String, String, String, usize)> {
    nr_data3("READS")
}

/// N7: (file, fn, method) -> count (PREMISE b9-n3 C4 / E1.8: the five reads, through the
/// record ; `conn_is_port` holds two of them) (nameres_home.tables#FORMAL_READS).
fn formal_reads() -> Vec<(String, String, String, usize)> {
    nr_data3("FORMAL_READS")
}

/// N8: (file, fn, table) -> count ; 64 rows of 1 (S2's rewritten package reads) (nameres_home.tables#PKG_READS).
fn pkg_reads() -> Vec<(String, String, String, usize)> {
    nr_data3("PKG_READS")
}

/// N9: (file, fn, table) -> count ; none (nameres_home.tables#PKG_DIRECT).
fn pkg_direct() -> Vec<(String, String, String, usize)> {
    nr_data3("PKG_DIRECT")
}

/// N4: (file, fn) -> count of `<e>.module_name.name` (nameres_home.tables#TEXT_READS).
fn text_reads() -> Vec<(String, String, usize)> {
    nr_data("TEXT_READS")
        .iter()
        .map(|r| {
            assert_eq!(r.len(), 3, "nameres_home.tables#TEXT_READS: row {r:?}");
            (r[0].clone(), r[1].clone(), nr_count("TEXT_READS", r, 2))
        })
        .collect()
}

#[derive(Default)]
struct Census {
    forged: Vec<String>,
    raw_ids: Vec<String>,
    reads: BTreeMap<(String, String, String), usize>,
    /// N7: (file, fn, method) -> count of the S3 formal reads.
    formals: BTreeMap<(String, String, String), usize>,
    /// N8: (file, fn, table) -> count of `<e>.nr.pkg_get(&self.<table>, ..)`.
    pkg_reads: BTreeMap<(String, String, String), usize>,
    /// N9: (file, fn, table) -> count of a package value table read in a `PkgScoped` region
    /// other than as `pkg_get`'s table argument.
    pkg_direct: BTreeMap<(String, String, String), usize>,
    text: BTreeMap<(String, String), usize>,
    /// N5 / N6: every `number_walk` call, (`file · fn`, its argument).
    numbering: Vec<(String, String)>,
    /// N6: `run`'s `unit` input type, as written (`None`: no such input).
    run_unit: Option<String>,
    /// N6: clones of `unit` inside `run`.
    run_unit_clones: Vec<String>,
}

/// N6: `run`'s file in the census's relative paths.
const RUN_FILE: &str = "driver.rs";

/// `e` with its parentheses, references and derefs peeled.
fn peel(e: &syn::Expr) -> &syn::Expr {
    match e {
        syn::Expr::Paren(p) => peel(&p.expr),
        syn::Expr::Reference(r) => peel(&r.expr),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => peel(&u.expr),
        _ => e,
    }
}

fn path_text(p: &syn::Path) -> String {
    p.segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

/// A short text of a call argument (the forms N6 tells apart).
fn arg_text(e: &syn::Expr) -> String {
    match e {
        syn::Expr::Path(p) => path_text(&p.path),
        syn::Expr::Reference(r) => format!(
            "&{}{}",
            if r.mutability.is_some() { "mut " } else { "" },
            arg_text(&r.expr)
        ),
        syn::Expr::Paren(p) => format!("({})", arg_text(&p.expr)),
        syn::Expr::MethodCall(m) => format!("{}.{}()", arg_text(&m.receiver), m.method),
        _ => "<expr>".to_string(),
    }
}

fn type_text(t: &syn::Type) -> String {
    match t {
        syn::Type::Reference(r) => format!(
            "&{}{}",
            if r.mutability.is_some() { "mut " } else { "" },
            type_text(&r.elem)
        ),
        syn::Type::Path(p) => path_text(&p.path),
        _ => "<type>".to_string(),
    }
}

fn is_unit(e: &syn::Expr) -> bool {
    matches!(peel(e), syn::Expr::Path(p) if p.path.is_ident("unit"))
}

struct V<'c> {
    file: String,
    fns: Vec<String>,
    c: &'c mut Census,
    /// N9: how many `PkgScoped` regions enclose the node visited.
    pkg_depth: usize,
}

/// N9: the package value tables S2's record reads are asked for (`Elaborator` fields, each
/// package name -> its own names -> a value).
const PKG_TABLES: &[&str] = &[
    "pkg_array_const_meta",
    "pkg_array_const_vals",
    "pkg_consts",
    "pkg_const_meta",
    "pkg_const_range",
    "pkg_enum_labels",
    "pkg_real_val",
    "pkg_str_raw",
    "pkg_vars",
    "pkg_wide_bits",
];

/// N9: whether pattern `p` names the `PkgScoped` variant (a match arm, an `if let`, a
/// `let .. else` whose body reads a package-scoped name).
fn pat_is_pkg(p: &syn::Pat) -> bool {
    struct H(bool);
    impl<'a> Visit<'a> for H {
        fn visit_path(&mut self, p: &'a syn::Path) {
            if p.segments.iter().any(|s| s.ident == "PkgScoped") {
                self.0 = true;
            }
            visit::visit_path(self, p);
        }
    }
    let mut h = H(false);
    h.visit_pat(p);
    h.0
}

/// N9: whether an `if` condition binds a `PkgScoped` pattern (`if let` / a `&&` chain).
fn cond_is_pkg(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::Let(l) => pat_is_pkg(&l.pat),
        syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => {
            cond_is_pkg(&b.left) || cond_is_pkg(&b.right)
        }
        syn::Expr::Paren(p) => cond_is_pkg(&p.expr),
        _ => false,
    }
}

/// `e` is `<x>.nr` (the record's receiver).
fn is_nr(e: &syn::Expr) -> bool {
    matches!(peel(e), syn::Expr::Field(f) if matches!(&f.member, syn::Member::Named(n) if n == "nr"))
}

/// The field name of `self.<field>` (references peeled), when `e` is one.
fn self_field(e: &syn::Expr) -> Option<String> {
    if let syn::Expr::Field(f) = peel(e) {
        if let (syn::Member::Named(m), syn::Expr::Path(b)) = (&f.member, &*f.base) {
            if b.path.is_ident("self") {
                return Some(m.to_string());
            }
        }
    }
    None
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("test")
            || (a.path().is_ident("cfg")
                && a.meta.require_list().is_ok_and(|l| {
                    l.tokens
                        .to_string()
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|w| w == "test")
                }))
    })
}

fn last2(p: &syn::Path) -> (String, String) {
    let n = p.segments.len();
    let a = if n >= 2 {
        p.segments[n - 2].ident.to_string()
    } else {
        String::new()
    };
    let b = p
        .segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default();
    (a, b)
}

/// `<e>.module_name.id` / `<e>.module_name.name`'s last member, when `e` ends so.
fn module_name_member(e: &syn::Expr) -> Option<String> {
    if let syn::Expr::Field(f) = e {
        if let (syn::Member::Named(m), syn::Expr::Field(inner)) = (&f.member, &*f.base) {
            if matches!(&inner.member, syn::Member::Named(n) if n == "module_name") {
                return Some(m.to_string());
            }
        }
    }
    None
}

/// A macro's tokens flattened (an ident, a punct char, `(` / `)` for a parenthesized group's
/// edges, groups recursed): `syn::visit` does not parse a macro body, so the sites inside
/// `vec![..]` / `format!(..)` are read from here.
fn flat(ts: proc_macro2::TokenStream, out: &mut Vec<String>) {
    for t in ts {
        match t {
            proc_macro2::TokenTree::Ident(i) => out.push(i.to_string()),
            proc_macro2::TokenTree::Punct(p) => out.push(p.as_char().to_string()),
            proc_macro2::TokenTree::Literal(_) => out.push("<lit>".to_string()),
            proc_macro2::TokenTree::Group(g) => {
                let paren = g.delimiter() == proc_macro2::Delimiter::Parenthesis;
                if paren {
                    out.push("(".to_string());
                }
                flat(g.stream(), out);
                if paren {
                    out.push(")".to_string());
                }
            }
        }
    }
}

impl V<'_> {
    fn at(&self) -> String {
        format!(
            "{} · {}",
            self.file,
            self.fns.last().map(String::as_str).unwrap_or("-")
        )
    }
    fn in_run(&self) -> bool {
        self.file == RUN_FILE && self.fns.last().map(String::as_str) == Some("run")
    }
}

impl<'a> Visit<'a> for V<'_> {
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        if is_cfg_test(&f.attrs) {
            return;
        }
        self.fns.push(f.sig.ident.to_string());
        visit::visit_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if is_cfg_test(&f.attrs) {
            return;
        }
        self.fns.push(f.sig.ident.to_string());
        if self.in_run() {
            for i in &f.sig.inputs {
                if let syn::FnArg::Typed(t) = i {
                    if matches!(&*t.pat, syn::Pat::Ident(p) if p.ident == "unit") {
                        self.c.run_unit = Some(type_text(&t.ty));
                    }
                }
            }
        }
        visit::visit_impl_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
        if !is_cfg_test(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }
    fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
        if !is_cfg_test(&i.attrs) {
            visit::visit_item_impl(self, i);
        }
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        let mut t = Vec::new();
        flat(m.tokens.clone(), &mut t);
        let w = |i: usize, s: &[&str]| {
            t.len() >= i + s.len() && s.iter().enumerate().all(|(k, x)| t[i + k] == *x)
        };
        for i in 0..t.len() {
            if w(i, &["UseId", ":", ":", "FORGED"]) || w(i, &["Ident", ":", ":", "forged"]) {
                let at = self.at();
                self.c.forged.push(at);
            }
            if w(i, &["UseId", "("]) {
                let at = self.at();
                self.c.raw_ids.push(at);
            }
            if w(i, &["number_walk", "("]) {
                let at = self.at();
                self.c.numbering.push((at, "<macro>".to_string()));
            }
            if w(i, &["module_name", ".", "name"]) {
                let k = (
                    self.file.clone(),
                    self.fns.last().cloned().unwrap_or_default(),
                );
                *self.c.text.entry(k).or_default() += 1;
            }
        }
        visit::visit_macro(self, m);
    }
    fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
        if last2(&p.path) == ("UseId".to_string(), "FORGED".to_string()) {
            let at = self.at();
            self.c.forged.push(at);
        }
        visit::visit_expr_path(self, p);
    }
    fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            let (a, b) = last2(&p.path);
            if a == "Ident" && b == "forged" {
                let at = self.at();
                self.c.forged.push(at);
            }
            if b == "UseId" {
                let at = self.at();
                self.c.raw_ids.push(at);
            }
            if b == "number_walk" {
                let at = self.at();
                let arg = c.args.iter().map(arg_text).collect::<Vec<_>>().join(", ");
                self.c.numbering.push((at, arg));
            }
            if b == "clone" && self.in_run() && c.args.first().is_some_and(is_unit) {
                let at = format!("{}({})", path_text(&p.path), arg_text(&c.args[0]));
                self.c.run_unit_clones.push(at);
            }
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
        let name = m.method.to_string();
        if (name == "clone" || name == "to_owned") && self.in_run() && is_unit(&m.receiver) {
            let at = arg_text(&syn::Expr::MethodCall(m.clone()));
            self.c.run_unit_clones.push(at);
        }
        if (name == "module" || name == "is_iface")
            && m.args.first().and_then(module_name_member).as_deref() == Some("id")
        {
            let k = (
                self.file.clone(),
                self.fns.last().cloned().unwrap_or_default(),
                name.clone(),
            );
            *self.c.reads.entry(k).or_default() += 1;
        }
        let here = |s: &Self, what: String| {
            (
                s.file.clone(),
                s.fns.last().cloned().unwrap_or_default(),
                what,
            )
        };
        if ((name == "is_formal" || name == "formal") && is_nr(&m.receiver))
            || name == "conn_is_port"
        {
            let k = here(self, name.clone());
            *self.c.formals.entry(k).or_default() += 1;
        }
        if name == "pkg_get" && is_nr(&m.receiver) {
            let table = m
                .args
                .first()
                .and_then(self_field)
                .unwrap_or_else(|| "<expr>".to_string());
            let k = here(self, table);
            *self.c.pkg_reads.entry(k).or_default() += 1;
            // the table argument is the record's read, not a direct one (N9)
            self.visit_expr(&m.receiver);
            for (i, a) in m.args.iter().enumerate() {
                if i > 0 || self_field(a).is_none() {
                    self.visit_expr(a);
                }
            }
            return;
        }
        visit::visit_expr_method_call(self, m);
    }
    fn visit_arm(&mut self, a: &'a syn::Arm) {
        let pkg = pat_is_pkg(&a.pat);
        self.pkg_depth += usize::from(pkg);
        visit::visit_arm(self, a);
        self.pkg_depth -= usize::from(pkg);
    }
    fn visit_expr_if(&mut self, e: &'a syn::ExprIf) {
        if !cond_is_pkg(&e.cond) {
            visit::visit_expr_if(self, e);
            return;
        }
        self.visit_expr(&e.cond);
        self.pkg_depth += 1;
        self.visit_block(&e.then_branch);
        self.pkg_depth -= 1;
        if let Some((_, el)) = &e.else_branch {
            self.visit_expr(el);
        }
    }
    fn visit_block(&mut self, b: &'a syn::Block) {
        let mut opened = 0;
        for st in &b.stmts {
            self.visit_stmt(st);
            if let syn::Stmt::Local(l) = st {
                if pat_is_pkg(&l.pat) {
                    // `let K::PkgScoped { .. } = e else { .. };`: the rest of the block
                    opened += 1;
                    self.pkg_depth += 1;
                }
            }
        }
        self.pkg_depth -= opened;
    }
    fn visit_expr_field(&mut self, f: &'a syn::ExprField) {
        if self.pkg_depth > 0 {
            if let Some(t) = self_field(&syn::Expr::Field(f.clone())) {
                if PKG_TABLES.contains(&t.as_str()) {
                    let k = (
                        self.file.clone(),
                        self.fns.last().cloned().unwrap_or_default(),
                        t,
                    );
                    *self.c.pkg_direct.entry(k).or_default() += 1;
                }
            }
        }
        if module_name_member(&syn::Expr::Field(f.clone())).as_deref() == Some("name") {
            let k = (
                self.file.clone(),
                self.fns.last().cloned().unwrap_or_default(),
            );
            *self.c.text.entry(k).or_default() += 1;
        }
        visit::visit_expr_field(self, f);
    }
}

/// The census root (`PIN_SRC`, the PIN1 gate's pass 2, else this crate's `src`).
fn src_root() -> PathBuf {
    pinform::src_root()
}

fn production(dir: &Path, rel: &str, out: &mut Vec<(String, String)>) {
    let mut es: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let r = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if p.is_dir() {
            if name != "tests" {
                production(&p, &r, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
            out.push((r, std::fs::read_to_string(&p).unwrap()));
        }
    }
}

fn census(files: &[(String, String)]) -> Census {
    let mut c = Census::default();
    for (rel, text) in files {
        let f = syn::parse_file(text).unwrap_or_else(|e| panic!("syn cannot parse {rel}: {e}"));
        let mut v = V {
            file: rel.clone(),
            fns: Vec::new(),
            pkg_depth: 0,
            c: &mut c,
        };
        v.visit_file(&f);
    }
    c
}

fn files() -> Vec<(String, String)> {
    let mut v = Vec::new();
    production(&src_root(), "", &mut v);
    assert!(
        v.len() > 100,
        "read {} files: the source root is wrong",
        v.len()
    );
    v
}

/// The production files of every `crates/*/src`, relative as `<crate>/src/<path>`.
fn workspace_files() -> Vec<(String, String)> {
    let crates = pinform::workspace_root().join("crates");
    let mut ds: Vec<PathBuf> = std::fs::read_dir(&crates)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    ds.sort();
    let mut v = Vec::new();
    for d in ds {
        let src = d.join("src");
        if src.is_dir() {
            let name = d.file_name().unwrap().to_string_lossy().to_string();
            production(&src, &format!("{name}/src"), &mut v);
        }
    }
    assert!(
        v.iter().any(|(r, _)| r == "hdl-ast/src/number.rs") && v.len() > 300,
        "read {} files: the crates root is wrong",
        v.len()
    );
    v
}

/// N5's want: the one numbering point (nameres_home.tables#NUMBERING_AT: its two cells, `<file> · <fn>` as the census
/// writes it).
fn numbering_at() -> String {
    let r = nr_data("NUMBERING_AT");
    assert_eq!(
        r.len(),
        1,
        "nameres_home.tables#NUMBERING_AT is one point, not {r:?}"
    );
    r[0].join(" · ")
}

/// The violations of N5 over the workspace's `files`.
fn check_numbering(files: &[(String, String)]) -> Vec<String> {
    let c = census(files);
    let at: Vec<&str> = c.numbering.iter().map(|(a, _)| a.as_str()).collect();
    let numbering_at = numbering_at();
    if at == [numbering_at.as_str()] {
        Vec::new()
    } else {
        vec![format!(
            "N5 NUMBERING points {} (want 1, {numbering_at}): {:?}",
            at.len(),
            c.numbering
        )]
    }
}

/// The violations of N1-N4 and N6 over `files`.
fn check(files: &[(String, String)]) -> Vec<String> {
    let c = census(files);
    let mut msgs = Vec::new();
    let forged_sites = forged_sites();
    if c.forged.len() != forged_sites {
        msgs.push(format!(
            "N1 FORGED sites {} (want {forged_sites}): {:?}",
            c.forged.len(),
            c.forged
        ));
    }
    if !c.raw_ids.is_empty() {
        msgs.push(format!("N2 raw UseId(..) in production: {:?}", c.raw_ids));
    }
    let want: BTreeMap<(String, String, String), usize> = reads()
        .into_iter()
        .map(|(f, g, m, n)| ((f, g, m), n))
        .collect();
    if c.reads != want {
        msgs.push(format!("N3 READS now {:?}", c.reads));
    }
    let want: BTreeMap<(String, String), usize> = text_reads()
        .into_iter()
        .map(|(f, g, n)| ((f, g), n))
        .collect();
    if c.text != want {
        msgs.push(format!("N4 TEXT now {:?}", c.text));
    }
    let want3 =
        |t: Vec<(String, String, String, usize)>| -> BTreeMap<(String, String, String), usize> {
            t.into_iter().map(|(f, g, m, n)| ((f, g, m), n)).collect()
        };
    if c.formals != want3(formal_reads()) {
        msgs.push(format!("N7 FORMALS now {:?}", c.formals));
    }
    if c.pkg_reads != want3(pkg_reads()) {
        msgs.push(format!("N8 PKG READS now {:?}", c.pkg_reads));
    }
    if c.pkg_direct != want3(pkg_direct()) {
        msgs.push(format!("N9 PKG ARMS now {:?}", c.pkg_direct));
    }
    if c.run_unit.as_deref() != Some("&mut ast::SourceUnit") {
        msgs.push(format!(
            "N6 IN PLACE run's unit input is {:?} (want &mut ast::SourceUnit)",
            c.run_unit
        ));
    }
    let run_at = format!("{RUN_FILE} · run");
    let in_run: Vec<&str> = c
        .numbering
        .iter()
        .filter(|(a, _)| *a == run_at)
        .map(|(_, g)| g.as_str())
        .collect();
    if in_run != ["unit"] {
        msgs.push(format!(
            "N6 IN PLACE run's number_walk arguments {in_run:?} (want [\"unit\"])"
        ));
    }
    if !c.run_unit_clones.is_empty() {
        msgs.push(format!(
            "N6 IN PLACE run clones unit: {:?}",
            c.run_unit_clones
        ));
    }
    msgs
}

// =====================================================================================
// PIN1 (PLAN-pinform C4 PF-REST): every check of this file in the one form of tests/pinform/mod.rs. N1 is one DERIVED line
// per forged site that moved (the census on the parent's src, PIN_PRE_SRC, against this one) and its count's AGG line ; a
// row of READS (N3) / TEXT_READS (N4) / FORMAL_READS (N7) / PKG_READS (N8) / PKG_DIRECT (N9) a TABLE line (its (file, fn)
// and the counter's typed evidence) ; N2 / N5 / N6 CODE. The controls judge what their plant ADDS (`nr_rel`). Since
// PLAN-pinform C5 the pins are sections of nameres_home.tables and a line's rows name the section's row (`<section>:<key>` ;
// N1's lines keyless: FORGED_SITES is one count, RULED).
// =====================================================================================

/// a key's typed evidence tokens (POS, token)
type PfItems = Vec<(String, String)>;

/// a predicate's failure: one CODE line (its rule = the message's first word)
fn nr_code(m: &str) -> String {
    pinform::line(
        "nameres_home",
        m.split_whitespace().next().unwrap_or("N"),
        "CODE",
        "FAIL",
        "-",
        "-",
        "-",
        "-",
        &format!("msg:{m}"),
    )
}

/// one per-(file, fn[, x]) table against its const: a TABLE line per moved key ; `ev` = the typed tokens of a key
fn nr_table(
    rule: &str,
    cnst: &str,
    got: &BTreeMap<Vec<String>, usize>,
    want: &BTreeMap<Vec<String>, usize>,
    ev: &dyn Fn(&[String]) -> PfItems,
) -> Vec<String> {
    let mut keys: Vec<&Vec<String>> = got.keys().chain(want.keys()).collect();
    keys.sort();
    keys.dedup();
    let src = src_root();
    let mut out = Vec::new();
    for k in keys {
        let (n, w) = (got.get(k).copied(), want.get(k).copied());
        if n == w {
            continue;
        }
        let kind = match (w, n) {
            (None, _) => "NEW",
            (_, None) => "GONE",
            _ => "CHANGED",
        };
        let items = ev(k);
        let items: Vec<(&str, &str)> = items
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let s = |x: Option<usize>| x.map_or_else(|| "-".to_string(), |v| v.to_string());
        out.push(pinform::line(
            "nameres_home",
            rule,
            "TABLE",
            kind,
            &format!("src:{}::{}", k[0], k[1]),
            &pinform::evidence(&src, &k[0], Some(&k[1]), &items),
            &s(w),
            &s(n),
            &format!("nameres_home.tables#{cnst}:{}", k.join(" · ")),
        ));
    }
    out
}

/// a key's third column as the call it counts
fn nr_call2(k: &[String]) -> PfItems {
    vec![("CALL".to_string(), k[2].clone())]
}

fn nr_keys3(m: &BTreeMap<(String, String, String), usize>) -> BTreeMap<Vec<String>, usize> {
    m.iter()
        .map(|((a, b, c), n)| (vec![a.clone(), b.clone(), c.clone()], *n))
        .collect()
}

fn nr_rows3(t: Vec<(String, String, String, usize)>) -> BTreeMap<Vec<String>, usize> {
    t.into_iter()
        .map(|(a, b, c, n)| (vec![a, b, c], n))
        .collect()
}

/// N1: the forged sites of the parent's src (PIN_PRE_SRC) and of this one, per site
fn nr_forged_lines(now: &[String], post: &[String]) -> Vec<String> {
    let pre = match pinform::pre_root() {
        Some(r) => {
            let mut v = Vec::new();
            production(&r, "", &mut v);
            census(&v).forged
        }
        None => Vec::new(),
    };
    let mut d: BTreeMap<String, i64> = BTreeMap::new();
    for s in post {
        *d.entry(s.clone()).or_default() += 1;
    }
    for s in &pre {
        *d.entry(s.clone()).or_default() -= 1;
    }
    let mut out = Vec::new();
    for (site, n) in d {
        if n == 0 {
            continue;
        }
        let (f, func) = site.split_once(" · ").unwrap_or((site.as_str(), ""));
        let kind = if n > 0 { "NEW" } else { "GONE" };
        let ev = pinform::evidence(
            &src_root(),
            f,
            Some(func),
            &[("CALL", "forged"), ("WORD", "FORGED")],
        );
        out.push(pinform::line(
            "nameres_home",
            "N1",
            "DERIVED",
            kind,
            &format!("src:{f}::{func}"),
            &ev,
            "-",
            &format!("{n:+}"),
            "nameres_home.tables#FORGED_SITES",
        ));
    }
    out.push(pinform::line(
        "nameres_home",
        "N1 COUNT",
        "AGG",
        "CHANGED",
        "-",
        "ROWS:N1",
        &forged_sites().to_string(),
        now.first().map_or("?", |s| s.as_str()),
        "nameres_home.tables#FORGED_SITES",
    ));
    out
}

/// every message of `check` as PIN1 lines (a table message that no key explains stays a CODE line)
fn nr_pin_lines(msgs: &[String], fs: &[(String, String)]) -> Vec<String> {
    if msgs.is_empty() {
        return Vec::new();
    }
    let c = census(fs);
    let mut out = Vec::new();
    for m in msgs {
        let rule = m.split_whitespace().next().unwrap_or("");
        let lines = match rule {
            "N1" => {
                let now: Vec<String> = m
                    .strip_prefix("N1 FORGED sites ")
                    .and_then(|r| r.split_whitespace().next())
                    .map(|s| vec![s.to_string()])
                    .unwrap_or_default();
                nr_forged_lines(&now, &c.forged)
            }
            "N3" => nr_table(
                "N3",
                "READS",
                &nr_keys3(&c.reads),
                &nr_rows3(reads()),
                &nr_call2,
            ),
            "N4" => {
                let got = c
                    .text
                    .iter()
                    .map(|((a, b), n)| (vec![a.clone(), b.clone()], *n))
                    .collect();
                let want = text_reads()
                    .into_iter()
                    .map(|(a, b, n)| (vec![a, b], n))
                    .collect();
                nr_table("N4", "TEXT_READS", &got, &want, &|_| {
                    vec![("FIELD".to_string(), "module_name".to_string())]
                })
            }
            "N7" => nr_table(
                "N7",
                "FORMAL_READS",
                &nr_keys3(&c.formals),
                &nr_rows3(formal_reads()),
                &nr_call2,
            ),
            "N8" => nr_table(
                "N8",
                "PKG_READS",
                &nr_keys3(&c.pkg_reads),
                &nr_rows3(pkg_reads()),
                &|k| {
                    vec![
                        ("CALL".to_string(), "pkg_get".to_string()),
                        ("FIELD".to_string(), k[2].clone()),
                    ]
                },
            ),
            "N9" => nr_table(
                "N9",
                "PKG_DIRECT",
                &nr_keys3(&c.pkg_direct),
                &nr_rows3(pkg_direct()),
                &|k| vec![("FIELD".to_string(), k[2].clone())],
            ),
            _ => Vec::new(),
        };
        if lines.is_empty() {
            out.push(nr_code(m));
        } else {
            out.extend(lines);
        }
    }
    out
}

/// A control judges what its plant ADDS: a message the unplanted tree's check already prints WORD FOR WORD is left out
/// (F-NRREL, main's ruling on build round 3: whole messages, not a rule's first two words -- a plant that moves a rule
/// the tree already fails changes that rule's message and is still seen, so a control holds on a tree that fails a rule
/// itself without going blind to the rule its own plant moves).
fn nr_rel(m: Vec<String>, base: &[String]) -> Vec<String> {
    m.into_iter().filter(|s| !base.contains(s)).collect()
}

// ── N10 DEBUG-FILLED ──

/// The lexscope files that are a debug build's as a whole (nameres_home.tables#DEBUG_FILES, RULED).
fn debug_files() -> Vec<String> {
    let r = nr_data("DEBUG_FILES");
    assert!(
        !r.is_empty() && r.iter().all(|c| c.len() == 1),
        "nameres_home.tables#DEBUG_FILES is a file a row, not {r:?}"
    );
    r.concat()
}

/// `cfg!(debug_assertions)`, spelled so.
fn df_flag(e: &syn::Expr) -> bool {
    matches!(e, syn::Expr::Macro(m)
        if m.mac.path.is_ident("cfg") && m.mac.tokens.to_string() == "debug_assertions")
}

/// Whether `attrs` keep the code out of a release build: `cfg(debug_assertions)` or `cfg(test)`, spelled so.
fn df_off(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("test")
            || (a.path().is_ident("cfg")
                && a.meta.require_list().is_ok_and(|l| {
                    let t = l.tokens.to_string();
                    t == "debug_assertions" || t == "test"
                }))
    })
}

/// One name a file calls or reads.
struct DfUse {
    name: String,
    /// the fn it stands in
    at: String,
    /// a release build compiles it
    release: bool,
    /// written alone, with no path or receiver before it
    bare: bool,
}

/// Every name of a file used as `.name`, as a path's last segment, as a pattern's field or in a macro ; and every call's
/// arguments (the callee, which of them are [`df_flag`]).
#[derive(Default)]
struct DfUses {
    fns: Vec<String>,
    off: usize,
    out: Vec<DfUse>,
    calls: Vec<(String, Vec<bool>)>,
}

impl DfUses {
    fn hit(&mut self, name: String, bare: bool) {
        let at = self.fns.last().cloned().unwrap_or_else(|| "-".to_string());
        let release = self.off == 0;
        self.out.push(DfUse {
            name,
            at,
            release,
            bare,
        });
    }
    fn under(&mut self, off: bool, f: impl FnOnce(&mut Self)) {
        self.off += usize::from(off);
        f(self);
        self.off -= usize::from(off);
    }
}

impl<'a> Visit<'a> for DfUses {
    fn visit_item(&mut self, i: &'a syn::Item) {
        let attrs: &[syn::Attribute] = match i {
            syn::Item::Fn(x) => &x.attrs,
            syn::Item::Impl(x) => &x.attrs,
            syn::Item::Mod(x) => &x.attrs,
            syn::Item::Use(_) => return,
            _ => &[],
        };
        self.under(df_off(attrs), |v| visit::visit_item(v, i));
    }
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        self.fns.push(f.sig.ident.to_string());
        visit::visit_item_fn(self, f);
        self.fns.pop();
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        self.fns.push(f.sig.ident.to_string());
        self.under(df_off(&f.attrs), |v| visit::visit_impl_item_fn(v, f));
        self.fns.pop();
    }
    fn visit_local(&mut self, l: &'a syn::Local) {
        self.under(df_off(&l.attrs), |v| visit::visit_local(v, l));
    }
    fn visit_expr_block(&mut self, b: &'a syn::ExprBlock) {
        self.under(df_off(&b.attrs), |v| visit::visit_expr_block(v, b));
    }
    fn visit_expr_if(&mut self, e: &'a syn::ExprIf) {
        self.visit_expr(&e.cond);
        self.under(df_flag(&e.cond), |v| v.visit_block(&e.then_branch));
        if let Some((_, x)) = &e.else_branch {
            self.visit_expr(x);
        }
    }
    fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
        if let syn::Expr::Path(p) = &*c.func {
            let flags = c.args.iter().map(df_flag).collect();
            self.calls.push((last2(&p.path).1, flags));
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
        // the receiver is a method's first input
        let flags = std::iter::once(false).chain(m.args.iter().map(df_flag));
        self.calls.push((m.method.to_string(), flags.collect()));
        self.hit(m.method.to_string(), false);
        visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_field(&mut self, f: &'a syn::ExprField) {
        if let syn::Member::Named(n) = &f.member {
            self.hit(n.to_string(), false);
        }
        visit::visit_expr_field(self, f);
    }
    fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
        self.hit(last2(&p.path).1, p.path.segments.len() == 1);
    }
    fn visit_field_pat(&mut self, f: &'a syn::FieldPat) {
        if let syn::Member::Named(n) = &f.member {
            self.hit(n.to_string(), false);
        }
        visit::visit_field_pat(self, f);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        let dbg = m.path.segments.last();
        let dbg = dbg.is_some_and(|l| l.ident.to_string().starts_with("debug_assert"));
        let mut t = Vec::new();
        flat(m.tokens.clone(), &mut t);
        self.under(dbg, |v| {
            let mut before = String::new();
            for w in t {
                v.hit(w.clone(), before != "." && before != ":");
                before = w;
            }
        });
    }
}

/// A fn of lexscope, with the type of its impl (`-`: a free fn).
struct DfFn {
    file: String,
    of: String,
    /// more than its own file may call it
    open: bool,
    sig: syn::Signature,
    body: syn::Block,
}

/// The names the calls of `b` name, in order.
fn df_calls(b: &syn::Block) -> Vec<String> {
    let mut u = DfUses::default();
    u.visit_block(b);
    u.calls.into_iter().map(|c| c.0).collect()
}

/// The fields of `self` a body names.
fn df_self_fields(b: &syn::Block) -> std::collections::BTreeSet<String> {
    struct F(std::collections::BTreeSet<String>);
    impl<'a> Visit<'a> for F {
        fn visit_expr_field(&mut self, f: &'a syn::ExprField) {
            if let Some(n) = self_field(&syn::Expr::Field(f.clone())) {
                self.0.insert(n);
            }
            visit::visit_expr_field(self, f);
        }
    }
    let mut f = F(Default::default());
    f.visit_block(b);
    f.0
}

/// How a body reads its parameter `name`: the blocks it runs `if name { .. }`, and every mention.
fn df_ifs(name: &str, body: &syn::Block) -> (Vec<syn::Block>, usize) {
    struct Ifs<'n>(&'n str, Vec<syn::Block>, usize);
    impl<'a> Visit<'a> for Ifs<'_> {
        fn visit_expr_if(&mut self, e: &'a syn::ExprIf) {
            if matches!(&*e.cond, syn::Expr::Path(p) if p.path.is_ident(self.0)) {
                self.1.push(e.then_branch.clone());
            }
            visit::visit_expr_if(self, e);
        }
        fn visit_ident(&mut self, i: &'a proc_macro2::Ident) {
            self.2 += usize::from(i == self.0);
        }
    }
    let mut i = Ifs(name, Vec::new(), 0);
    i.visit_block(body);
    (i.1, i.2)
}

/// The violations of N10 over `files`.
fn check_debug_filled(files: &[(String, String)], debug: &[String]) -> Vec<String> {
    let mut fns: Vec<DfFn> = Vec::new();
    let mut uses: Vec<(String, DfUse)> = Vec::new();
    let mut calls: Vec<(String, Vec<bool>)> = Vec::new();
    for (rel, text) in files {
        let f = syn::parse_file(text).unwrap_or_else(|e| panic!("syn cannot parse {rel}: {e}"));
        let mut u = DfUses::default();
        u.visit_file(&f);
        uses.extend(u.out.into_iter().map(|x| (rel.clone(), x)));
        calls.extend(u.calls);
        for i in f.items.iter().filter(|_| rel.starts_with("lexscope/")) {
            let mut take = |of: &str, vis, sig: &syn::Signature, body: &syn::Block| {
                fns.push(DfFn {
                    file: rel.clone(),
                    of: of.to_string(),
                    open: !matches!(vis, &syn::Visibility::Inherited),
                    sig: sig.clone(),
                    body: body.clone(),
                })
            };
            match i {
                syn::Item::Fn(x) if !df_off(&x.attrs) => take("-", &x.vis, &x.sig, &x.block),
                syn::Item::Impl(im) => {
                    let of = type_text(&im.self_ty);
                    for x in &im.items {
                        if let syn::ImplItem::Fn(m) = x {
                            if !df_off(&m.attrs) {
                                take(&of, &m.vis, &m.sig, &m.block);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut msgs = Vec::new();
    let mut readers: Vec<(String, String)> = Vec::new();
    let mut flags = 0;
    for f in &fns {
        let name = f.sig.ident.to_string();
        let of_it: Vec<&Vec<bool>> = calls.iter().filter(|c| c.0 == name).map(|c| &c.1).collect();
        for (i, p) in f.sig.inputs.iter().enumerate() {
            let n = of_it.iter().filter(|c| c.get(i) == Some(&true)).count();
            if n == 0 {
                continue;
            }
            flags += 1;
            if n != of_it.len() {
                msgs.push(format!(
                    "N10 DEBUG-FILLED {name}: {} call(s) pass its profile flag another value than cfg!(debug_assertions)",
                    of_it.len() - n
                ));
            }
            let flag = match p {
                syn::FnArg::Typed(t) => match &*t.pat {
                    syn::Pat::Ident(p) => p.ident.to_string(),
                    _ => String::new(),
                },
                syn::FnArg::Receiver(_) => String::new(),
            };
            let (blocks, reads) = df_ifs(&flag, &f.body);
            if blocks.is_empty() || reads != blocks.len() {
                msgs.push(format!(
                    "N10 DEBUG-FILLED {name}: its profile flag `{flag}` is read {reads} time(s), {} as an `if` condition",
                    blocks.len()
                ));
            }
            let under: Vec<String> = blocks.iter().flat_map(df_calls).collect();
            for g in &under {
                let inside = under.iter().filter(|x| *x == g).count();
                let all = calls.iter().filter(|c| c.0 == *g).count();
                if all != inside {
                    msgs.push(format!(
                        "N10 DEBUG-FILLED {g}: a filler of `{flag}` run {} time(s) outside its `if`",
                        all.abs_diff(inside)
                    ));
                }
                let Some(d) = fns.iter().find(|x| x.sig.ident == g) else {
                    msgs.push(format!("N10 DEBUG-FILLED {g}: a filler of no lexscope fn"));
                    continue;
                };
                let mut own = df_self_fields(&d.body);
                for o in fns.iter().filter(|x| x.of == d.of && x.sig.ident != g) {
                    for x in df_self_fields(&o.body) {
                        own.remove(&x);
                    }
                }
                if own.is_empty() {
                    msgs.push(format!(
                        "N10 DEBUG-FILLED {g}: no field of its own is filled"
                    ));
                }
                for x in own {
                    for m in fns.iter().filter(|m| m.of != d.of) {
                        if df_self_fields(&m.body).contains(&x) {
                            readers.push((
                                m.sig.ident.to_string(),
                                format!("it reads the filled field `{x}`"),
                            ));
                        }
                    }
                }
            }
        }
    }
    if flags == 0 {
        msgs.push("N10 DEBUG-FILLED: no profile-flag parameter found in lexscope".to_string());
    }
    if readers.is_empty() {
        msgs.push("N10 DEBUG-FILLED: no reader found of what the flag fills".to_string());
    }
    readers.sort();
    readers.dedup();
    let of_file = |f: &&DfFn| f.of == "-" && f.open && debug.contains(&f.file);
    for f in fns.iter().filter(of_file) {
        readers.push((f.sig.ident.to_string(), format!("a fn of {}", f.file)));
    }
    for (n, what) in &readers {
        let mine = |f: &String| debug.contains(f);
        let free = what.starts_with("a fn of ");
        for (file, u) in &uses {
            if u.name == *n && u.release && !mine(file) && (free || !u.bare) {
                msgs.push(format!(
                    "N10 DEBUG-FILLED {file} {}: a release build compiles `{n}` ({what})",
                    u.at
                ));
            }
        }
    }
    msgs
}

/// the failing test's message: its header and exactly its PIN1 lines
fn nr_finish(name: &str, lines: &[String]) {
    assert!(
        lines.is_empty(),
        "{name}: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

#[test]
fn nameres_s1_reads_and_forged_sites_are_pinned() {
    let fs = files();
    let m = check(&fs);
    nr_finish("nameres_s1", &nr_pin_lines(&m, &fs));
}

#[test]
fn nameres_s1_one_numbering_point() {
    let m = check_numbering(&workspace_files());
    nr_finish(
        "nameres_n5",
        &m.iter().map(|s| nr_code(s)).collect::<Vec<_>>(),
    );
}

#[test]
fn nameres_s5_debug_filled_records_stay_in_debug_code() {
    let m = check_debug_filled(&files(), &debug_files());
    nr_finish(
        "nameres_n10",
        &m.iter().map(|s| nr_code(s)).collect::<Vec<_>>(),
    );
}

fn planted(files: &[(String, String)], file: &str, from: &str, to: &str) -> Vec<(String, String)> {
    let mut v = files.to_vec();
    let e = v.iter_mut().find(|(r, _)| r == file).expect(file);
    assert!(e.1.contains(from), "{file} lacks {from:?}");
    e.1 = e.1.replacen(from, to, 1);
    v
}

#[test]
fn controls_nameres_s1_planted_defects_fail() {
    let fs = files();
    let base = check(&fs);
    // N1: one more forged site ; two where one would meet the row (the parent's, in a commit that removes one)
    let n = census(&fs).forged.len();
    let k = 1 + usize::from(n + 1 == forged_sites());
    let p = planted(
        &fs,
        "toplevel.rs",
        "pub(crate) fn collect_instantiated",
        &format!(
            "fn _f() {{ {} }}\npub(crate) fn collect_instantiated",
            "let _ = hdl_ast::UseId::FORGED;".repeat(k)
        ),
    );
    let want = format!("N1 FORGED sites {} ", n + k);
    assert!(check(&p).iter().any(|m| m.starts_with(&want)));
    // N2: a raw id
    let p = planted(
        &fs,
        "toplevel.rs",
        "pub(crate) fn collect_instantiated",
        "fn _g() { let _ = hdl_ast::UseId(3); }\npub(crate) fn collect_instantiated",
    );
    assert!(check(&p).iter().any(|m| m.starts_with("N2 raw")));
    // N3 + N4: net_util.rs's read back on the interface map's text key
    let p = planted(
        &fs,
        "net_util.rs",
        "self.nr.is_iface(mi.module_name.id)",
        "self.ifaces.contains_key(mi.module_name.name.as_str())",
    );
    let m = nr_rel(check(&p), &base);
    assert!(m.iter().any(|m| m.starts_with("N3 READS")), "{m:?}");
    assert!(m.iter().any(|m| m.starts_with("N4 TEXT")), "{m:?}");
    // N3: the module pick on text
    let p = planted(
        &fs,
        "instance.rs",
        "self.nr.module(mi.module_name.id, &map.order)",
        "map.by_name.get(mi.module_name.name.as_str()).map(|(d, _)| *d)",
    );
    let m = nr_rel(check(&p), &base);
    assert!(m.iter().any(|m| m.starts_with("N3 READS")), "{m:?}");
    assert!(m.iter().any(|m| m.starts_with("N4 TEXT")), "{m:?}");
    // N6: S1's shape, a numbered clone of the unit (signature kept `&mut`)
    let p = planted(
        &fs,
        RUN_FILE,
        "let n = hdl_ast::number::number_walk(unit);",
        "let mut numbered = unit.clone();\n        let n = hdl_ast::number::number_walk(&mut numbered);",
    );
    let p = planted(
        &p,
        RUN_FILE,
        "lexscope::bind_unit(unit, n",
        "lexscope::bind_unit(&numbered, n",
    );
    let p = planted(
        &p,
        RUN_FILE,
        "let unit: &ast::SourceUnit = unit;",
        "let unit = &numbered;",
    );
    let m = nr_rel(check(&p), &base);
    assert_eq!(
        m,
        [
            "N6 IN PLACE run's number_walk arguments [\"&mut numbered\"] (want [\"unit\"])",
            "N6 IN PLACE run clones unit: [\"unit.clone()\"]",
        ],
        "{m:?}"
    );
    // N6: a clone through a path call, argument kept
    let p = planted(
        &fs,
        RUN_FILE,
        "let n = hdl_ast::number::number_walk(unit);",
        "let _c = ast::SourceUnit::clone(unit);\n        let n = hdl_ast::number::number_walk(unit);",
    );
    let m = nr_rel(check(&p), &base);
    assert_eq!(
        m,
        ["N6 IN PLACE run clones unit: [\"ast::SourceUnit::clone(unit)\"]"],
        "{m:?}"
    );
    // N6: S1's signature, a shared borrow
    let p = planted(
        &fs,
        RUN_FILE,
        "pub(crate) fn run(&mut self, unit: &mut ast::SourceUnit)",
        "pub(crate) fn run(&mut self, unit: &ast::SourceUnit)",
    );
    let m = nr_rel(check(&p), &base);
    assert_eq!(
        m,
        ["N6 IN PLACE run's unit input is Some(\"&ast::SourceUnit\") (want &mut ast::SourceUnit)"],
        "{m:?}"
    );
}

#[test]
fn controls_nameres_s3_formal_and_pkg_reads_planted_defects_fail() {
    let fs = files();
    let base = check(&fs);
    // N7 (S3): the `.*` explicit check reverted to the connection's text
    let p = planted(
        &fs,
        "ports.rs",
        ".any(|c| self.conn_is_port(c, pname, &ports))",
        ".any(|c| &c.name.name == pname)",
    );
    let m = nr_rel(check(&p), &base);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("N7 FORMALS"), "{m:?}");
    // N7 (S3): the parameter override's target lookup reverted to the text
    let p = planted(
        &fs,
        "params.rs",
        "Some(id) if self.nr.is_formal(id) => self\n                        .nr\n                        .formal(id, &ports)\n                        .and_then(|d| ports.iter().find(|p| p.name.name == d.name.name)),",
        "Some(_) => ports.iter().find(|p| p.name.name == n),",
    );
    let m = nr_rel(check(&p), &base);
    assert_eq!(m.len(), 1, "{m:?}");
    assert!(m[0].starts_with("N7 FORMALS"), "{m:?}");
    // N8 + N9 (S2): expr_main.rs's `pkg_consts` read reverted to the table's own text
    let p = planted(
        &fs,
        "expr_main.rs",
        "match self.nr.pkg_get(&self.pkg_consts, &pkg.name, &name.name) {",
        "match self.pkg_consts.get(&pkg.name).and_then(|t| t.get(&name.name)) {",
    );
    let m = nr_rel(check(&p), &base);
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(m[0].starts_with("N8 PKG READS"), "{m:?}");
    assert!(
        m[1].starts_with("N9 PKG ARMS")
            && m[1].contains("(\"expr_main.rs\", \"lower_expr_ungated\", \"pkg_consts\"): 1"),
        "{m:?}"
    );
}

#[test]
fn controls_nameres_s1_numbering_point_planted_defects_fail() {
    let ws = workspace_files();
    // the plant's count relative to the unplanted tree's (a control judges what its plant adds)
    let at = census(&ws).numbering.len();
    // N5: a second numbering pass at run's caller
    let p = planted(
        &ws,
        "elaborate/src/api.rs",
        "    el.run(unit);\n",
        "    hdl_ast::number::number_walk(unit);\n    el.run(unit);\n",
    );
    let m = check_numbering(&p);
    assert!(
        m.len() == 1 && m[0].starts_with(&format!("N5 NUMBERING points {} ", at + 1)),
        "{m:?}"
    );
    // N5: the numbering point moved out of run (to its caller)
    let p = planted(
        &ws,
        "elaborate/src/driver.rs",
        "let n = hdl_ast::number::number_walk(unit);",
        "let n = 0;",
    );
    let p = planted(
        &p,
        "elaborate/src/api.rs",
        "    el.run(unit);\n",
        "    hdl_ast::number::number_walk(unit);\n    el.run(unit);\n",
    );
    let m = check_numbering(&p);
    assert!(
        m.len() == 1 && m[0].starts_with(&format!("N5 NUMBERING points {at} ")),
        "{m:?}"
    );
    // N5: a call inside a macro counts
    let p = planted(
        &ws,
        "cli/src/staged.rs",
        "use ",
        "fn _n(u: &mut hdl_ast::SourceUnit) { debug_assert!(hdl_ast::number::number_walk(u).uses > 0); }\nuse ",
    );
    let m = check_numbering(&p);
    assert!(
        m.len() == 1 && m[0].starts_with(&format!("N5 NUMBERING points {} ", at + 1)),
        "{m:?}"
    );
}

/// N10 on a small tree of its own: the tree passes ; each plant is one line.
#[test]
fn controls_nameres_s5_debug_filled_planted_defects_fail() {
    let tree: Vec<(String, String)> = [
        (
            "lexscope/bind.rs",
            "struct Binder { defs: Vec<u32>, pkgs: Vec<u32> }
impl Binder { fn definitions(&mut self) { self.defs.push(1); } fn packages(&mut self) { self.pkgs.push(1); } }
pub(crate) struct Rec { defs: Vec<u32>, pkgs: Vec<u32> }
impl Rec { pub(crate) fn def(&self) -> u32 { self.defs[0] } pub(crate) fn filed(&self) -> bool { self.pkgs.is_empty() } }
pub(crate) fn bind_unit(n: u32, file_pkgs: bool) -> Rec {
    let mut b = Binder { defs: vec![n], pkgs: Vec::new() }; b.definitions();
    if file_pkgs { b.packages(); }
    Rec { defs: b.defs, pkgs: b.pkgs } }",
        ),
        (
            "lexscope/names.rs",
            "pub(crate) fn bind_names(n: u32) -> Vec<u32> { row(n) } fn row(n: u32) -> Vec<u32> { vec![n] }",
        ),
        (
            "driver.rs",
            "impl E {
fn run(&mut self) { self.nr = lexscope::bind_unit(1, cfg!(debug_assertions)); if cfg!(debug_assertions) { self.keep(lexscope::bind_names(1)); } }
fn get(&self) -> u32 { debug_assert!(self.nr.filed()); self.nr.def() + self.row }
#[cfg(debug_assertions)] fn see(&self) -> bool { self.nr.filed() }
}",
        ),
    ]
    .iter()
    .map(|(f, t)| (f.to_string(), t.to_string()))
    .collect();
    let none: Vec<String> = Vec::new();
    let ask = |t: &[(String, String)]| check_debug_filled(t, &["lexscope/names.rs".to_string()]);
    assert_eq!(ask(&tree), none, "the small tree");
    let end = "#[cfg(debug_assertions)] fn see";
    let release = |of: &str, n: &str, what: &str| {
        format!("N10 DEBUG-FILLED driver.rs {of}: a release build compiles `{n}` ({what})")
    };
    let (field, file) = (
        "it reads the filled field `pkgs`",
        "a fn of lexscope/names.rs",
    );
    for (rel, from, to, want) in [
        // NB-1: a release caller of the filing check
        (
            "driver.rs",
            end,
            "fn p(&self) -> bool { self.nr.filed() } #[cfg(debug_assertions)] fn see",
            release("p", "filed", field),
        ),
        // NB-2: a release build binds the simple names
        (
            "driver.rs",
            end,
            "fn q(&self) { lexscope::bind_names(1); } #[cfg(debug_assertions)] fn see",
            release("q", "bind_names", file),
        ),
        (
            "driver.rs",
            end,
            "fn r(&self) { if cfg!(debug_assertions) {} else { bind_names(1); } } #[cfg(debug_assertions)] fn see",
            release("r", "bind_names", file),
        ),
        (
            "driver.rs",
            end,
            "fn s(&self) { m!(bind_names(1)); } #[cfg(debug_assertions)] fn see",
            release("s", "bind_names", file),
        ),
        (
            "lexscope/bind.rs",
            "b.definitions();",
            "b.definitions(); b.packages();",
            "N10 DEBUG-FILLED packages: a filler of `file_pkgs` run 1 time(s) outside its `if`"
                .to_string(),
        ),
        (
            "lexscope/bind.rs",
            "if file_pkgs {",
            "if file_pkgs { b.packages(); } if file_pkgs || n == 0 {",
            "N10 DEBUG-FILLED bind_unit: its profile flag `file_pkgs` is read 2 time(s), 1 as an `if` condition"
                .to_string(),
        ),
        (
            "driver.rs",
            end,
            "fn t() { lexscope::bind_unit(1, true); } #[cfg(debug_assertions)] fn see",
            "N10 DEBUG-FILLED bind_unit: 1 call(s) pass its profile flag another value than cfg!(debug_assertions)"
                .to_string(),
        ),
    ] {
        let m = ask(&planted(&tree, rel, from, to));
        assert!(m.contains(&want), "{to}: {m:?}");
        assert!(m.len() <= 2, "{to}: {m:?}");
    }
    let m = ask(&planted(
        &tree,
        "driver.rs",
        "cfg!(debug_assertions));",
        "true);",
    ));
    assert!(
        m.iter()
            .any(|x| x.ends_with("no profile-flag parameter found in lexscope")),
        "{m:?}"
    );
}

/// PLAN-pinform C5: nameres_home.tables (the pins moved out of this file's code) -- with $PIN_OLD set, the rows of its INPUT /
/// RULED sections this commit changed and a file or section the parent lacks (PF_NEWFILE / PF_NEWSECTION) ; none unset.
#[test]
fn pin_inputs_nameres_home() {
    let mut lines = pinform::input_lines(
        "nameres_home",
        "nameres_home.tables",
        "nameres_home",
        &src_root(),
    );
    lines.extend(pinform::newsection_fallback_lines(
        "nameres_home",
        "nameres_home.tables",
        "nameres_home",
    ));
    assert!(
        lines.is_empty(),
        "pin_inputs nameres_home.tables: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}
