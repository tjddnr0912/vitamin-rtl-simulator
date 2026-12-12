//! PreTag ratchet (Q-SHAPE): pins, from the source, the set of named reads of a
//! value's width and realness and the one module that answers them. A change to
//! any pinned set fails until `tests/pretag_ratchet.baseline` says the same in
//! the same commit — a rise and a fall alike.
//!
//! | rule | holds when |
//! |---|---|
//! | R1 | every baseline `tag` is used exactly once in production code (`PreTag::<V>` outside `sim-ir/src/pretag.rs`), and no other variant is used |
//! | R2 | the variants `enum PreTag` declares in `sim-ir/src/pretag.rs` are exactly the baseline's `tag` lines |
//! | R3 | inside `elaborate/src/value_shape.rs` every call of the five private bodies is either one of the baseline's `inbody` lines (caller body, callee, ordinal) or the single body call of an exit (a fn taking a `PreTag`) |
//! | R4 | `value_shape.rs` declares no `mod` item |
//! | R5 | the five private bodies exist once each and carry no visibility; the functions still named `expr_is_real`, `cast_operand_is_real`, `ir_bits_of`, `trusted_self_width` or `canonical_self_width` in production code are exactly the baseline's `delegation` lines |
//! | R6 | `WidthTable` (`sim-engine/src/width.rs`) has no method `is_real` and has `real_pre`; its `real` field is read once, inside `real_pre` (assignments to it are writes) |
//!
//! Production code is every `crates/*/src` file that is not a test module (a file
//! under `src/tests/`, or one a `#[cfg(test)] mod` declaration names, and every
//! file below it) and, inside a file, every item not under `#[cfg(test)]`. The
//! scanner parses with `syn` (full syntax), so a tag in a comment or a string is
//! not code and does not count; a macro's tokens are scanned for `PreTag::<V>`.
//! A `use` that imports through `PreTag` (`use …::PreTag::*`) fails: a tag must
//! be spelled `PreTag::<V>` where it is used. The self-tests at the bottom plant
//! one failing source per rule and the comment / string / `#[cfg(test)]`
//! negatives.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use syn::visit::Visit;

const BASELINE: &str = "tests/pretag_ratchet.baseline";
const PRETAG_FILE: &str = "crates/sim-ir/src/pretag.rs";
const VALUE_SHAPE: &str = "crates/elaborate/src/value_shape.rs";
const WIDTH: &str = "crates/sim-engine/src/width.rs";
const OLD_NAMES: [&str; 5] = [
    "expr_is_real",
    "cast_operand_is_real",
    "ir_bits_of",
    "trusted_self_width",
    "canonical_self_width",
];
const BODIES: [&str; 5] = [
    "pre_expr_is_real",
    "pre_cast_operand_is_real",
    "pre_irbits",
    "pre_trusted_self_width",
    "pre_canonical_self_width_answer",
];

// ───────────────────────── baseline ─────────────────────────

#[derive(Debug, Default, PartialEq)]
struct Baseline {
    tags: BTreeSet<String>,
    inbody: BTreeSet<(String, String, usize)>,
    delegations: BTreeSet<String>,
}

fn parse_baseline(text: &str) -> Baseline {
    let mut b = Baseline::default();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let fresh = match w.as_slice() {
            ["tag", v] => b.tags.insert((*v).to_string()),
            ["inbody", caller, callee, ord] => {
                let ord = ord
                    .parse()
                    .unwrap_or_else(|_| panic!("baseline line {}: ordinal `{ord}`", n + 1));
                b.inbody
                    .insert(((*caller).to_string(), (*callee).to_string(), ord))
            }
            ["delegation", name] => b.delegations.insert((*name).to_string()),
            _ => panic!("baseline line {}: cannot read `{line}`", n + 1),
        };
        assert!(fresh, "baseline line {}: `{line}` repeated", n + 1);
    }
    b
}

// ───────────────────────── test-module filter ─────────────────────────

/// `#[cfg(test)]`, or `#[cfg(all(.., test, ..))]`: an item only a test build has.
fn is_test_cfg(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        if !a.path().is_ident("cfg") {
            return false;
        }
        let Ok(meta) = a.parse_args::<syn::Meta>() else {
            return false;
        };
        match &meta {
            syn::Meta::Path(p) => p.is_ident("test"),
            syn::Meta::List(l) if l.path.is_ident("all") => l
                .parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                )
                .is_ok_and(|ms| ms.iter().any(|m| m.path().is_ident("test"))),
            _ => false,
        }
    })
}

fn item_attrs(it: &syn::Item) -> &[syn::Attribute] {
    match it {
        syn::Item::Const(i) => &i.attrs,
        syn::Item::Enum(i) => &i.attrs,
        syn::Item::ExternCrate(i) => &i.attrs,
        syn::Item::Fn(i) => &i.attrs,
        syn::Item::ForeignMod(i) => &i.attrs,
        syn::Item::Impl(i) => &i.attrs,
        syn::Item::Macro(i) => &i.attrs,
        syn::Item::Mod(i) => &i.attrs,
        syn::Item::Static(i) => &i.attrs,
        syn::Item::Struct(i) => &i.attrs,
        syn::Item::Trait(i) => &i.attrs,
        syn::Item::TraitAlias(i) => &i.attrs,
        syn::Item::Type(i) => &i.attrs,
        syn::Item::Union(i) => &i.attrs,
        syn::Item::Use(i) => &i.attrs,
        _ => &[],
    }
}

fn impl_item_attrs(it: &syn::ImplItem) -> &[syn::Attribute] {
    match it {
        syn::ImplItem::Const(i) => &i.attrs,
        syn::ImplItem::Fn(i) => &i.attrs,
        syn::ImplItem::Type(i) => &i.attrs,
        syn::ImplItem::Macro(i) => &i.attrs,
        _ => &[],
    }
}

/// Files a `#[cfg(test)] mod name;` names, and the directories below them, for
/// one parsed file at `rel` (a `/`-separated path).
fn test_module_paths(rel: &str, file: &syn::File, files: &mut Vec<String>, dirs: &mut Vec<String>) {
    let (parent, stem) = match rel.rsplit_once('/') {
        Some((p, f)) => (p, f.trim_end_matches(".rs")),
        None => ("", rel.trim_end_matches(".rs")),
    };
    let base = if matches!(stem, "lib" | "main" | "mod") {
        parent.to_string()
    } else {
        format!("{parent}/{stem}")
    };
    for it in &file.items {
        if let syn::Item::Mod(m) = it {
            if m.content.is_none() && is_test_cfg(&m.attrs) {
                let n = m.ident.to_string();
                files.push(format!("{base}/{n}.rs"));
                files.push(format!("{base}/{n}/mod.rs"));
                dirs.push(format!("{base}/{n}/"));
            }
        }
    }
}

/// Keep the production files of `(rel, source)`: drop `src/tests/` and every file
/// a `#[cfg(test)] mod` declaration reaches.
fn production(sources: Vec<(String, String)>) -> Vec<(String, syn::File)> {
    let parsed: Vec<(String, syn::File)> = sources
        .into_iter()
        .map(|(rel, src)| {
            let f = syn::parse_file(&src).unwrap_or_else(|e| panic!("syn cannot parse {rel}: {e}"));
            (rel, f)
        })
        .collect();
    let (mut tfiles, mut tdirs) = (Vec::new(), Vec::new());
    for (rel, f) in &parsed {
        test_module_paths(rel, f, &mut tfiles, &mut tdirs);
    }
    parsed
        .into_iter()
        .filter(|(rel, _)| {
            !rel.contains("/src/tests/")
                && !tfiles.iter().any(|t| t == rel)
                && !tdirs.iter().any(|d| rel.starts_with(d.as_str()))
        })
        .collect()
}

// ───────────────────────── R1: tag uses ─────────────────────────

#[derive(Default)]
struct TagUses {
    uses: BTreeMap<String, Vec<String>>,
    imports: Vec<String>,
    fn_names: Vec<(String, String)>,
    file: String,
}

impl TagUses {
    fn record(&mut self, v: String) {
        self.uses.entry(v).or_default().push(self.file.clone());
    }
}

fn path_tag(p: &syn::Path) -> Option<String> {
    let n = p.segments.len();
    (n >= 2 && p.segments[n - 2].ident == "PreTag").then(|| p.segments[n - 1].ident.to_string())
}

/// `PreTag :: V` in raw tokens (macro bodies), at any depth.
fn scan_tokens(ts: proc_macro2::TokenStream, out: &mut Vec<String>) {
    let toks: Vec<proc_macro2::TokenTree> = ts.into_iter().collect();
    for (i, t) in toks.iter().enumerate() {
        match t {
            proc_macro2::TokenTree::Group(g) => scan_tokens(g.stream(), out),
            proc_macro2::TokenTree::Ident(id) if id == "PreTag" => {
                if let (
                    Some(proc_macro2::TokenTree::Punct(a)),
                    Some(proc_macro2::TokenTree::Punct(b)),
                    Some(proc_macro2::TokenTree::Ident(v)),
                ) = (toks.get(i + 1), toks.get(i + 2), toks.get(i + 3))
                {
                    if a.as_char() == ':' && b.as_char() == ':' {
                        out.push(v.to_string());
                    }
                }
            }
            _ => {}
        }
    }
}

fn use_through_pretag(t: &syn::UseTree, after_pretag: bool) -> bool {
    match t {
        syn::UseTree::Path(p) => use_through_pretag(&p.tree, p.ident == "PreTag"),
        syn::UseTree::Group(g) => g.items.iter().any(|i| use_through_pretag(i, after_pretag)),
        syn::UseTree::Name(_) | syn::UseTree::Rename(_) | syn::UseTree::Glob(_) => after_pretag,
    }
}

impl<'ast> Visit<'ast> for TagUses {
    fn visit_item(&mut self, it: &'ast syn::Item) {
        if !is_test_cfg(item_attrs(it)) {
            syn::visit::visit_item(self, it);
        }
    }
    fn visit_impl_item(&mut self, it: &'ast syn::ImplItem) {
        if !is_test_cfg(impl_item_attrs(it)) {
            syn::visit::visit_impl_item(self, it);
        }
    }
    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        if use_through_pretag(&u.tree, false) {
            self.imports.push(self.file.clone());
        }
    }
    fn visit_path(&mut self, p: &'ast syn::Path) {
        if let Some(v) = path_tag(p) {
            self.record(v);
        }
        syn::visit::visit_path(self, p);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let mut found = Vec::new();
        scan_tokens(m.tokens.clone(), &mut found);
        for v in found {
            self.record(v);
        }
        syn::visit::visit_macro(self, m);
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.fn_names
            .push((self.file.clone(), f.sig.ident.to_string()));
        syn::visit::visit_item_fn(self, f);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.fn_names
            .push((self.file.clone(), f.sig.ident.to_string()));
        syn::visit::visit_impl_item_fn(self, f);
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        self.fn_names
            .push((self.file.clone(), f.sig.ident.to_string()));
        syn::visit::visit_trait_item_fn(self, f);
    }
}

// ───────────────────────── R3 / R4 / R5: value_shape.rs ─────────────────────────

/// One fn of value_shape.rs: its name, whether it takes a `PreTag`, its
/// visibility, and every occurrence of a body name in it (calls, paths, macro
/// tokens), in source order.
struct VsFn {
    name: String,
    takes_tag: bool,
    inherited: bool,
    body_refs: Vec<String>,
}

#[derive(Default)]
struct VsScan {
    fns: Vec<VsFn>,
    stray: Vec<String>,
    mods: Vec<String>,
}

impl VsScan {
    fn note(&mut self, name: String) {
        if BODIES.contains(&name.as_str()) {
            match self.fns.last_mut() {
                Some(f) => f.body_refs.push(name),
                None => self.stray.push(name),
            }
        }
    }
}

fn takes_pretag(sig: &syn::Signature) -> bool {
    sig.inputs.iter().any(|a| match a {
        syn::FnArg::Typed(t) => match &*t.ty {
            syn::Type::Path(p) => p.path.segments.last().is_some_and(|s| s.ident == "PreTag"),
            _ => false,
        },
        syn::FnArg::Receiver(_) => false,
    })
}

impl<'ast> Visit<'ast> for VsScan {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        self.mods.push(m.ident.to_string());
        syn::visit::visit_item_mod(self, m);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.fns.push(VsFn {
            name: f.sig.ident.to_string(),
            takes_tag: takes_pretag(&f.sig),
            inherited: matches!(f.vis, syn::Visibility::Inherited),
            body_refs: Vec::new(),
        });
        syn::visit::visit_impl_item_fn(self, f);
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.fns.push(VsFn {
            name: f.sig.ident.to_string(),
            takes_tag: takes_pretag(&f.sig),
            inherited: matches!(f.vis, syn::Visibility::Inherited),
            body_refs: Vec::new(),
        });
        syn::visit::visit_item_fn(self, f);
    }
    fn visit_expr_method_call(&mut self, c: &'ast syn::ExprMethodCall) {
        self.note(c.method.to_string());
        syn::visit::visit_expr_method_call(self, c);
    }
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        if let Some(s) = p.path.segments.last() {
            self.note(s.ident.to_string());
        }
        syn::visit::visit_expr_path(self, p);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        fn idents(ts: proc_macro2::TokenStream, out: &mut Vec<String>) {
            for t in ts {
                match t {
                    proc_macro2::TokenTree::Group(g) => idents(g.stream(), out),
                    proc_macro2::TokenTree::Ident(i) => out.push(i.to_string()),
                    _ => {}
                }
            }
        }
        let mut ids = Vec::new();
        idents(m.tokens.clone(), &mut ids);
        for i in ids {
            self.note(i);
        }
        syn::visit::visit_macro(self, m);
    }
}

// ───────────────────────── R6: width.rs ─────────────────────────

#[derive(Default)]
struct WidthScan {
    methods: Vec<String>,
    fn_stack: Vec<String>,
    /// `real` field reads: the enclosing fn of each.
    reads: Vec<String>,
}

impl<'ast> Visit<'ast> for WidthScan {
    fn visit_item(&mut self, it: &'ast syn::Item) {
        if !is_test_cfg(item_attrs(it)) {
            syn::visit::visit_item(self, it);
        }
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let is_wt = matches!(&*i.self_ty, syn::Type::Path(p)
            if p.path.segments.last().is_some_and(|s| s.ident == "WidthTable"));
        if is_wt {
            for it in &i.items {
                if let syn::ImplItem::Fn(f) = it {
                    if !is_test_cfg(&f.attrs) {
                        self.methods.push(f.sig.ident.to_string());
                    }
                }
            }
        }
        syn::visit::visit_item_impl(self, i);
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if is_test_cfg(&f.attrs) {
            return;
        }
        self.fn_stack.push(f.sig.ident.to_string());
        syn::visit::visit_impl_item_fn(self, f);
        self.fn_stack.pop();
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.fn_stack.push(f.sig.ident.to_string());
        syn::visit::visit_item_fn(self, f);
        self.fn_stack.pop();
    }
    fn visit_expr(&mut self, e: &'ast syn::Expr) {
        match e {
            // `x.real = …` is a write: visit only the receiver and the value
            syn::Expr::Assign(a) => {
                if let syn::Expr::Field(f) = &*a.left {
                    if matches!(&f.member, syn::Member::Named(n) if n == "real") {
                        self.visit_expr(&f.base);
                        self.visit_expr(&a.right);
                        return;
                    }
                }
                syn::visit::visit_expr(self, e);
            }
            syn::Expr::Field(f) => {
                if matches!(&f.member, syn::Member::Named(n) if n == "real") {
                    self.reads
                        .push(self.fn_stack.last().cloned().unwrap_or_default());
                }
                syn::visit::visit_expr(self, e);
            }
            _ => syn::visit::visit_expr(self, e),
        }
    }
}

// ───────────────────────── the check ─────────────────────────

/// Every rule over a set of `(workspace-relative path, source)`, which must hold
/// `PRETAG_FILE`, `VALUE_SHAPE` and `WIDTH`. Returns the failures (empty = PASS)
/// and the number of production tag uses.
fn check(sources: Vec<(String, String)>, b: &Baseline) -> (Vec<String>, usize) {
    let mut fails = Vec::new();
    let prod = production(sources);
    let get = |rel: &str| {
        prod.iter()
            .find(|(r, _)| r == rel)
            .map(|(_, f)| f)
            .unwrap_or_else(|| panic!("{rel} missing from the scanned sources"))
    };

    // R2: the declared variants
    let mut declared = BTreeSet::new();
    for it in &get(PRETAG_FILE).items {
        if let syn::Item::Enum(e) = it {
            if e.ident == "PreTag" {
                declared.extend(e.variants.iter().map(|v| v.ident.to_string()));
            }
        }
    }
    for v in declared.difference(&b.tags) {
        fails.push(format!(
            "R2 variant PreTag::{v} is declared but not in the baseline"
        ));
    }
    for v in b.tags.difference(&declared) {
        fails.push(format!(
            "R2 baseline tag {v} is not declared in {PRETAG_FILE}"
        ));
    }

    // R1: one production use per tag ; R5b: old-name fns
    let mut tu = TagUses::default();
    for (rel, f) in &prod {
        if rel == PRETAG_FILE {
            continue;
        }
        tu.file = rel.clone();
        tu.visit_file(f);
    }
    for file in &tu.imports {
        fails.push(format!(
            "R1 {file} imports through PreTag (spell `PreTag::<V>` at each use)"
        ));
    }
    for t in &b.tags {
        let n = tu.uses.get(t).map_or(0, Vec::len);
        if n != 1 {
            fails.push(format!(
                "R1 tag {t} used {n} times in production code (want 1): {:?}",
                tu.uses.get(t).cloned().unwrap_or_default()
            ));
        }
    }
    for (t, at) in &tu.uses {
        if !b.tags.contains(t) {
            fails.push(format!("R1 tag {t} used but not in the baseline: {at:?}"));
        }
    }
    let used: usize = tu.uses.values().map(Vec::len).sum();
    let mut olds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (file, name) in &tu.fn_names {
        if OLD_NAMES.contains(&name.as_str()) {
            olds.entry(name.clone()).or_default().push(file.clone());
        }
    }
    for (name, at) in &olds {
        if !b.delegations.contains(name) {
            fails.push(format!(
                "R5 fn {name} exists but is not a baseline delegation: {at:?}"
            ));
        } else if at.len() != 1 {
            fails.push(format!("R5 fn {name} defined {} times: {at:?}", at.len()));
        }
    }
    for d in &b.delegations {
        if !olds.contains_key(d) {
            fails.push(format!(
                "R5 baseline delegation {d} no longer exists: remove its line"
            ));
        }
    }

    // R3 / R4 / R5a: value_shape.rs
    let mut vs = VsScan::default();
    vs.visit_file(get(VALUE_SHAPE));
    for m in &vs.mods {
        fails.push(format!("R4 {VALUE_SHAPE} declares `mod {m}`"));
    }
    for s in &vs.stray {
        fails.push(format!("R3 {s} named outside any fn in {VALUE_SHAPE}"));
    }
    for body in BODIES {
        let defs: Vec<&VsFn> = vs.fns.iter().filter(|f| f.name == body).collect();
        match defs.as_slice() {
            [f] if f.inherited => {}
            [_] => fails.push(format!("R5 body {body} carries a visibility")),
            _ => fails.push(format!(
                "R5 body {body} defined {} times in {VALUE_SHAPE}",
                defs.len()
            )),
        }
    }
    let mut inbody = BTreeSet::new();
    for f in &vs.fns {
        if BODIES.contains(&f.name.as_str()) {
            let mut ord: BTreeMap<&str, usize> = BTreeMap::new();
            for callee in &f.body_refs {
                let k = ord.entry(callee.as_str()).or_insert(0);
                *k += 1;
                inbody.insert((f.name.clone(), callee.clone(), *k));
            }
        } else if f.takes_tag {
            if f.body_refs.len() != 1 {
                fails.push(format!(
                    "R3 exit {} names {} bodies (want exactly 1): {:?}",
                    f.name,
                    f.body_refs.len(),
                    f.body_refs
                ));
            }
        } else if !f.body_refs.is_empty() {
            fails.push(format!(
                "R3 fn {} calls a body without a tag: {:?}",
                f.name, f.body_refs
            ));
        }
    }
    for (c, e, o) in inbody.difference(&b.inbody) {
        fails.push(format!(
            "R3 in-body call {c} -> {e} #{o} is not in the baseline"
        ));
    }
    for (c, e, o) in b.inbody.difference(&inbody) {
        fails.push(format!("R3 baseline in-body call {c} -> {e} #{o} is gone"));
    }

    // R6: width.rs
    let mut ws = WidthScan::default();
    ws.visit_file(get(WIDTH));
    if ws.methods.iter().any(|m| m == "is_real") {
        fails.push("R6 WidthTable has a method is_real".to_string());
    }
    if !ws.methods.iter().any(|m| m == "real_pre") {
        fails.push("R6 WidthTable has no method real_pre".to_string());
    }
    let inside = ws.reads.iter().filter(|f| *f == "real_pre").count();
    let outside: Vec<&String> = ws.reads.iter().filter(|f| *f != "real_pre").collect();
    if inside != 1 || !outside.is_empty() {
        fails.push(format!(
            "R6 the `real` field is read {inside} times in real_pre (want 1) and in {outside:?} (want none)"
        ));
    }
    (fails, used)
}

// ───────────────────────── the workspace run ─────────────────────────

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn pretag_ratchet() {
    let root = workspace_root();
    let mut files = Vec::new();
    let mut crates: Vec<PathBuf> = std::fs::read_dir(root.join("crates"))
        .expect("crates dir")
        .map(|e| e.expect("dir entry").path().join("src"))
        .filter(|p| p.is_dir())
        .collect();
    crates.sort();
    for c in &crates {
        rs_files(c, &mut files);
    }
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(&root).unwrap_or(p).display().to_string();
            (rel, std::fs::read_to_string(p).expect("read source"))
        })
        .collect();
    let base = parse_baseline(
        &std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(BASELINE))
            .expect("read baseline"),
    );
    let (fails, used) = check(sources, &base);
    println!(
        "PRETAG_RATCHET tags_used={used} baseline_tags={} inbody={} delegations={}",
        base.tags.len(),
        base.inbody.len(),
        base.delegations.len()
    );
    assert!(
        fails.is_empty(),
        "pretag ratchet ({BASELINE}):\n  {}",
        fails.join("\n  ")
    );
}

// ───────────────────────── self-tests (planted sources) ─────────────────────────

const P_VS: &str = r#"
use super::*;
pub(crate) struct R<'e> { el: &'e E, eid: u32 }
impl R<'_> {
    pub(crate) fn pre(self, _tag: PreTag) -> bool { self.el.pre_expr_is_real(self.eid) }
}
impl E {
    pub(crate) fn value_shape(&self, eid: u32) -> R<'_> { R { el: self, eid } }
    fn pre_expr_is_real(&self, eid: u32) -> bool { eid > 0 && self.pre_expr_is_real(eid - 1) }
    fn pre_cast_operand_is_real(&self, eid: u32) -> bool { self.pre_expr_is_real(eid) }
    fn pre_irbits(&self, eid: u32) -> Option<u32> { Some(eid) }
    fn pre_trusted_self_width(&mut self, e: u32) -> Option<u32> {
        let k = self.pre_irbits(e)?;
        self.pre_canonical_self_width_answer(e).map(|c| c.min(k))
    }
    fn pre_canonical_self_width_answer(&mut self, eid: u32) -> Option<u32> { Some(eid) }
}
"#;
const P_WIDTH: &str = r#"
pub(crate) struct WidthTable { real: Vec<bool> }
impl WidthTable {
    pub(crate) fn real_pre(&self, eid: u32, _tag: PreTag) -> bool { self.real[eid as usize] }
    pub(crate) fn build(n: usize) -> WidthTable {
        let mut t = WidthTable { real: Vec::new() };
        t.real = vec![false; n];
        t
    }
}
"#;
const P_USER: &str = r#"
// PreTag::A in a comment does not count
fn reads(w: &WidthTable, el: &E) -> bool {
    let _s = "PreTag::A in a string does not count";
    w.real_pre(0, PreTag::A) && el.value_shape(1).real.pre(PreTag::B)
}
pub(crate) fn expr_is_real(el: &E) -> bool { el.value_shape(0).pre(PreTag::Zz) }
#[cfg(test)]
fn t() { let _ = PreTag::A; }
#[cfg(test)]
mod more;
"#;
const P_BASE: &str = "tag A\ntag B\ntag Zz\n\
    inbody pre_expr_is_real pre_expr_is_real 1\n\
    inbody pre_cast_operand_is_real pre_expr_is_real 1\n\
    inbody pre_trusted_self_width pre_irbits 1\n\
    inbody pre_trusted_self_width pre_canonical_self_width_answer 1\n\
    delegation expr_is_real\n";

/// The planted workspace, with `edit(path, source)` applied to each file.
fn planted(edit: impl Fn(&str, String) -> String) -> Vec<(String, String)> {
    let pretag = "pub enum PreTag { A, B, Zz }".to_string();
    let files = [
        (PRETAG_FILE, pretag),
        (VALUE_SHAPE, P_VS.to_string()),
        (WIDTH, P_WIDTH.to_string()),
        ("crates/x/src/lib.rs", P_USER.to_string()),
        // a test module's file: its tags never count
        (
            "crates/x/src/more.rs",
            "fn m() { let _ = PreTag::B; }".to_string(),
        ),
        (
            "crates/elaborate/src/tests/y.rs",
            "fn n() { let _ = PreTag::B; }".to_string(),
        ),
    ];
    files
        .into_iter()
        .map(|(p, s)| (p.to_string(), edit(p, s)))
        .collect()
}

fn run(edit: impl Fn(&str, String) -> String) -> Vec<String> {
    check(planted(edit), &parse_baseline(P_BASE)).0
}

fn only(fails: &[String], rule: &str) {
    assert!(!fails.is_empty(), "{rule}: the planted source must fail");
    assert!(
        fails.iter().all(|f| f.starts_with(rule)),
        "{rule}: unexpected failures {fails:#?}"
    );
}

#[test]
fn selftest_clean_planted_source_passes() {
    let fails = run(|_, s| s);
    assert!(fails.is_empty(), "{fails:#?}");
    let (_, used) = check(planted(|_, s| s), &parse_baseline(P_BASE));
    assert_eq!(
        used, 3,
        "comment, string, cfg(test) and test-module tags are not counted"
    );
}

#[test]
fn selftest_r1_duplicated_tag_fails() {
    only(
        &run(|p, s| {
            if p == "crates/x/src/lib.rs" {
                s + "fn again(w: &WidthTable) -> bool { w.real_pre(1, PreTag::A) }\n"
            } else {
                s
            }
        }),
        "R1",
    );
}

#[test]
fn selftest_r1_tag_in_a_macro_counts() {
    only(
        &run(|p, s| {
            if p == "crates/x/src/lib.rs" {
                s + "fn m(w: &WidthTable) { assert!(w.real_pre(1, PreTag::A)); }\n"
            } else {
                s
            }
        }),
        "R1",
    );
}

#[test]
fn selftest_r1_unused_tag_fails() {
    only(
        &run(|p, s| {
            if p == "crates/x/src/lib.rs" {
                s.replace("pre(PreTag::B)", "pre_untagged()")
            } else {
                s
            }
        }),
        "R1",
    );
}

#[test]
fn selftest_r1_import_through_pretag_fails() {
    only(
        &run(|p, s| {
            if p == "crates/x/src/lib.rs" {
                s + "use sim_ir::pretag::PreTag::*;\n"
            } else {
                s
            }
        }),
        "R1",
    );
}

#[test]
fn selftest_r2_unbaselined_variant_fails() {
    only(
        &run(|p, s| {
            if p == PRETAG_FILE {
                "pub enum PreTag { A, B, Zz, New }".to_string()
            } else {
                s
            }
        }),
        "R2",
    );
}

#[test]
fn selftest_r2_removed_variant_fails() {
    let fails = run(|p, s| {
        if p == PRETAG_FILE {
            "pub enum PreTag { A, B }".to_string()
        } else if p == "crates/x/src/lib.rs" {
            s.replace("pre(PreTag::Zz)", "pre_gone()")
        } else {
            s
        }
    });
    assert!(fails.iter().any(|f| f.starts_with("R2")), "{fails:#?}");
}

#[test]
fn selftest_r3_untagged_body_call_fails() {
    only(
        &run(|p, s| {
            if p == VALUE_SHAPE {
                s.replace(
                    "impl E {",
                    "impl E {\n    pub(crate) fn door(&self) -> bool { self.pre_expr_is_real(3) }",
                )
            } else {
                s
            }
        }),
        "R3",
    );
}

#[test]
fn selftest_r3_new_in_body_call_fails() {
    only(
        &run(|p, s| {
            if p == VALUE_SHAPE {
                s.replace(
                    "{ Some(eid) }\n    fn pre_trusted",
                    "{ self.pre_expr_is_real(eid).then_some(eid) }\n    fn pre_trusted",
                )
            } else {
                s
            }
        }),
        "R3",
    );
}

#[test]
fn selftest_r3_exit_with_two_bodies_fails() {
    only(
        &run(|p, s| {
            if p == VALUE_SHAPE {
                s.replace(
                    "{ self.el.pre_expr_is_real(self.eid) }",
                    "{ self.el.pre_expr_is_real(self.eid) || self.el.pre_cast_operand_is_real(self.eid) }",
                )
            } else {
                s
            }
        }),
        "R3",
    );
}

#[test]
fn selftest_r4_child_module_fails() {
    only(
        &run(|p, s| if p == VALUE_SHAPE { s + "mod x;\n" } else { s }),
        "R4",
    );
}

#[test]
fn selftest_r5_visible_body_fails() {
    only(
        &run(|p, s| {
            if p == VALUE_SHAPE {
                s.replace("    fn pre_irbits", "    pub(crate) fn pre_irbits")
            } else {
                s
            }
        }),
        "R5",
    );
}

#[test]
fn selftest_r5_unbaselined_old_name_fails() {
    only(
        &run(|p, s| {
            if p == "crates/x/src/lib.rs" {
                s + "fn ir_bits_of() {}\n"
            } else {
                s
            }
        }),
        "R5",
    );
}

#[test]
fn selftest_r6_second_real_read_fails() {
    only(
        &run(|p, s| {
            if p == WIDTH {
                s.replace(
                    "        t\n    }",
                    "        let _peek = t.real[0];\n        t\n    }",
                )
            } else {
                s
            }
        }),
        "R6",
    );
}

#[test]
fn selftest_r6_is_real_method_fails() {
    only(
        &run(|p, s| {
            if p == WIDTH {
                s.replace(
                    "impl WidthTable {",
                    "impl WidthTable {\n    pub(crate) fn is_real(&self) -> bool { false }",
                )
            } else {
                s
            }
        }),
        "R6",
    );
}

#[test]
fn selftest_baseline_reads_every_line_kind() {
    let b = parse_baseline("# c\ntag A\ninbody f g 2\ndelegation h\n");
    assert_eq!(b.tags, BTreeSet::from(["A".to_string()]));
    assert_eq!(
        b.inbody,
        BTreeSet::from([("f".to_string(), "g".to_string(), 2)])
    );
    assert_eq!(b.delegations, BTreeSet::from(["h".to_string()]));
}
