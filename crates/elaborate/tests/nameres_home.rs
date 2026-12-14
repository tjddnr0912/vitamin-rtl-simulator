//! Q-NAMERES S1, the home test of the record's first reads, by `syn` over the production
//! files of `crates/elaborate/src` (a file under `src/tests/`, a `tests.rs` / `*_tests.rs`
//! and an item under `#[cfg(test)]` are test code, not counted):
//!
//! - N1 FORGED: the nodes elaborate builds itself carry `UseId::FORGED` (or come from
//!   `Ident::forged`): their sites are counted, `== 42` (PREMISE b9-n1 P5: 42 sites in 18
//!   files at 24271146, none building a module name) — a new forged site is a unit's
//!   decision, not a silent addition (the plan's `<= 44` left two slots unseen).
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
//!
//! Each rule has a planted control (`controls_*`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

const FORGED_SITES: usize = 42;

/// N3: (file, fn, method) -> count.
const READS: &[(&str, &str, &str, usize)] = &[
    (
        "instance.rs",
        "elaborate_child_instances_inner",
        "is_iface",
        1,
    ),
    (
        "instance.rs",
        "elaborate_child_instances_inner",
        "module",
        1,
    ),
    ("instance.rs", "elaborate_instance", "is_iface", 1),
    ("net_util.rs", "declare_implicit_nets", "is_iface", 1),
    ("toplevel.rs", "from_item", "module", 1),
];

/// N4: (file, fn) -> count of `<e>.module_name.name`.
const TEXT_READS: &[(&str, &str, usize)] = &[
    ("driver.rs", "run", 2),
    ("expr_size_hier.rs", "module_facts", 1),
    ("iface_inst.rs", "elaborate_iface_instances", 1),
    ("instance.rs", "elaborate_child_instances_inner", 1),
    ("lexscope/bind.rs", "instance", 1),
    ("toplevel.rs", "from_item", 1),
];

#[derive(Default)]
struct Census {
    forged: Vec<String>,
    raw_ids: Vec<String>,
    reads: BTreeMap<(String, String, String), usize>,
    text: BTreeMap<(String, String), usize>,
}

struct V<'c> {
    file: String,
    fns: Vec<String>,
    c: &'c mut Census,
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
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
        let name = m.method.to_string();
        if (name == "module" || name == "is_iface")
            && m.args.first().and_then(module_name_member).as_deref() == Some("id")
        {
            let k = (
                self.file.clone(),
                self.fns.last().cloned().unwrap_or_default(),
                name,
            );
            *self.c.reads.entry(k).or_default() += 1;
        }
        visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_field(&mut self, f: &'a syn::ExprField) {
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

fn src_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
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

/// The violations of N1-N4 over `files`.
fn check(files: &[(String, String)]) -> Vec<String> {
    let c = census(files);
    let mut msgs = Vec::new();
    if c.forged.len() != FORGED_SITES {
        msgs.push(format!(
            "N1 FORGED sites {} (want {FORGED_SITES}): {:?}",
            c.forged.len(),
            c.forged
        ));
    }
    if !c.raw_ids.is_empty() {
        msgs.push(format!("N2 raw UseId(..) in production: {:?}", c.raw_ids));
    }
    let want: BTreeMap<(String, String, String), usize> = READS
        .iter()
        .map(|(f, g, m, n)| ((f.to_string(), g.to_string(), m.to_string()), *n))
        .collect();
    if c.reads != want {
        msgs.push(format!("N3 READS now {:?}", c.reads));
    }
    let want: BTreeMap<(String, String), usize> = TEXT_READS
        .iter()
        .map(|(f, g, n)| ((f.to_string(), g.to_string()), *n))
        .collect();
    if c.text != want {
        msgs.push(format!("N4 TEXT now {:?}", c.text));
    }
    msgs
}

#[test]
fn nameres_s1_reads_and_forged_sites_are_pinned() {
    let m = check(&files());
    assert!(m.is_empty(), "{}", m.join("\n"));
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
    // N1: one more forged site
    let p = planted(
        &fs,
        "toplevel.rs",
        "pub(crate) fn collect_instantiated",
        "fn _f() { let _ = hdl_ast::UseId::FORGED; }\npub(crate) fn collect_instantiated",
    );
    assert!(check(&p)
        .iter()
        .any(|m| m.starts_with("N1 FORGED sites 43")));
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
    let m = check(&p);
    assert!(m.iter().any(|m| m.starts_with("N3 READS")), "{m:?}");
    assert!(m.iter().any(|m| m.starts_with("N4 TEXT")), "{m:?}");
    // N3: the module pick on text
    let p = planted(
        &fs,
        "instance.rs",
        "self.nr.module(mi.module_name.id, &map.order)",
        "map.by_name.get(mi.module_name.name.as_str()).map(|(d, _)| *d)",
    );
    let m = check(&p);
    assert!(m.iter().any(|m| m.starts_with("N3 READS")), "{m:?}");
    assert!(m.iter().any(|m| m.starts_with("N4 TEXT")), "{m:?}");
}
