//! The home test of §5.2 Q-ESCATOM EA1 (the typed records beside PRE's text, and the dual that logs
//! where they disagree), computed by `syn` over the source on every build of the tests:
//!
//! - HB8a H-BIRTH8 B-a: every `func_table` / `task_table` WRITE (a method `insert`, `entry`,
//!   `get_mut`, `append`, `extend`, `retain`, `clear` or `or_insert*` on a receiver whose last field
//!   is one of the two tables) in `elaborate/src` is 0 — an entry is born only in the door
//!   (`lexscope/rtn.rs`: `rtn_birth_func` / `rtn_birth_task`, whose shared body writes through
//!   parameters) ; the moves (`remove`, `mem::take` / `mem::swap` / `mem::replace` of a table) are
//!   listed (`HB8_MOVES`), not writes. Each `rtn_birth_*` call's mode and origin per (file, fn) is the
//!   table `HB8_BIRTHS` (the 13 births). B-c: a fn holding a `Pkg` birth calls `rtn_key_scoped`.
//! - HDP H-DUALPURE: every closure passed to `dual_seen`, and the body of every record-answer fn of
//!   lexscope (`rec_*`, `*_rec`, `pre_*`, `pkg_ans`, `name_ans`, `of_key`, `read_node`, `read_rtn`),
//!   holds no `& mut self`, no `?`, `return`, `panic!`, `unwrap`, `expect`, index expression, no
//!   read of `.sink`, no read of a field of `HDP_CELL_FIELDS` (the Elaborator's interior-mutable
//!   fields ; `dual` only inside `escatom.rs`), and no call of `HDP_CALLS` ; a record fn's `loop` /
//!   `while` that follows `.parent` names `ScopeId(0)`. `HDP_CELL_FIELDS` equals the fields of
//!   `struct Elaborator` whose type reaches a `Cell` / `RefCell` / `OnceCell` / `UnsafeCell`,
//!   directly or through a struct / enum of the crate (derived on every run). The word
//!   `debug_assertions` (an identifier, or text inside a literal or a doc comment) occurs twice in
//!   `escatom.rs` and 0 times in `lexscope/` ; its other files' counts are T's (`HDP_DBG_OTHER`, a
//!   ratchet: the clause "only in escatom.rs" is false on T ; two of T's 14 are doc text).
//! - HSR the syn ratchet: text cuts with a separator literal (`'.'`, `'['`, `']'`, `'$'`, `"::"`,
//!   `'@'`, char or one-char string) by `split` / `rsplit` / `split_once` / `rsplit_once` / `splitn`
//!   / `rsplitn` / `find` / `rfind` / `strip_prefix` / `strip_suffix`, counted per (crate, file, fn)
//!   over `elaborate/src` and `hdl-parser/src` against `escatom_home.baseline` ; a count that rises,
//!   or a (crate, file, fn) not in the baseline, fails ; a count that falls fails until the baseline
//!   row is lowered (or removed at 0) in the same commit: the baseline is the measured state.
//!
//! NOT-PROMISED (what the token shapes do not see): a cut or a write inside a macro's tokens ; a
//! table reached through a local reference or a parameter ; a closure bound to a name and passed
//! later ; a cell field read through a method ; a separator held in a `const` or a variable.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::visit::Visit;

const BASELINE: &str = "tests/escatom_home.baseline";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut es: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .collect();
    es.sort();
    for p in es {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// (path relative to the crate's `src`, parsed file) of one crate.
fn crate_files(krate: &str) -> Vec<(String, syn::File)> {
    let src = root().join("crates").join(krate).join("src");
    let mut ps = Vec::new();
    rs_files(&src, &mut ps);
    ps.into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&src)
                .expect("under src")
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(&p).expect("read");
            let f = syn::parse_file(&text).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
            (rel, f)
        })
        .collect()
}

/// A visitor that knows the innermost fn it is in.
trait InFn {
    fn set_fn(&mut self, name: Option<String>) -> Option<String>;
}

macro_rules! fn_scoped {
    () => {
        fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
            let old = self.set_fn(Some(i.sig.ident.to_string()));
            syn::visit::visit_item_fn(self, i);
            self.set_fn(old);
        }
        fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
            let old = self.set_fn(Some(i.sig.ident.to_string()));
            syn::visit::visit_impl_item_fn(self, i);
            self.set_fn(old);
        }
        fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
            let old = self.set_fn(Some(i.sig.ident.to_string()));
            syn::visit::visit_trait_item_fn(self, i);
            self.set_fn(old);
        }
    };
}

fn last_field_is(e: &syn::Expr, names: &[&str]) -> Option<String> {
    let e = match e {
        syn::Expr::Reference(r) => &*r.expr,
        syn::Expr::Paren(p) => &*p.expr,
        e => e,
    };
    match e {
        syn::Expr::Field(f) => match &f.member {
            syn::Member::Named(i) if names.iter().any(|n| i == n) => Some(i.to_string()),
            _ => None,
        },
        _ => None,
    }
}

fn path_last(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

const TABLES: [&str; 2] = ["func_table", "task_table"];
const WRITE_VERBS: [&str; 10] = [
    "insert",
    "entry",
    "get_mut",
    "append",
    "extend",
    "retain",
    "clear",
    "or_insert",
    "or_insert_with",
    "or_default",
];

#[derive(Default)]
struct Hb8 {
    file: String,
    cur: Option<String>,
    writes: BTreeMap<String, usize>,
    moves: BTreeMap<String, usize>,
    births: BTreeMap<String, usize>,
    scoped_calls: BTreeMap<String, usize>,
}

impl InFn for Hb8 {
    fn set_fn(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.cur, name)
    }
}

impl Hb8 {
    fn key(&self) -> String {
        format!("{}\t{}", self.file, self.cur.clone().unwrap_or_default())
    }
}

impl<'ast> Visit<'ast> for Hb8 {
    fn_scoped!();
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let verb = m.method.to_string();
        if let Some(t) = last_field_is(&m.receiver, &TABLES) {
            if WRITE_VERBS.contains(&verb.as_str()) {
                *self
                    .writes
                    .entry(format!("{}\t{t}.{verb}", self.key()))
                    .or_default() += 1;
            } else if verb == "remove" {
                *self
                    .moves
                    .entry(format!("{}\t{t}.{verb}", self.key()))
                    .or_default() += 1;
            }
        }
        if verb == "rtn_birth_func" || verb == "rtn_birth_task" {
            let mode = m.args.iter().nth(2).and_then(path_last).unwrap_or_default();
            let origin = m.args.iter().nth(3).and_then(path_last).unwrap_or_default();
            *self
                .births
                .entry(format!("{}\t{verb}\t{mode}\t{origin}", self.key()))
                .or_default() += 1;
        }
        if verb == "rtn_key_scoped" {
            *self.scoped_calls.entry(self.key()).or_default() += 1;
        }
        syn::visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        let callee = path_last(&c.func).unwrap_or_default();
        if ["take", "swap", "replace"].contains(&callee.as_str()) {
            for a in &c.args {
                if let Some(t) = last_field_is(a, &TABLES) {
                    *self
                        .moves
                        .entry(format!("{}\t{t}.mem::{callee}", self.key()))
                        .or_default() += 1;
                }
            }
        }
        if callee == "rtn_key_scoped" {
            *self.scoped_calls.entry(self.key()).or_default() += 1;
        }
        syn::visit::visit_expr_call(self, c);
    }
}

fn hb8_census(files: &[(String, syn::File)]) -> Hb8 {
    let mut v = Hb8::default();
    for (rel, f) in files {
        v.file = rel.clone();
        v.visit_file(f);
    }
    v
}

/// The 13 births: (file, fn, door, mode, origin) and their count.
const HB8_BIRTHS: &[(&str, usize)] = &[
    (
        "generate.rs\tregister_gen_func\trtn_birth_func\tInsert\tBound",
        1,
    ),
    (
        "generate.rs\tregister_gen_func\trtn_birth_func\tInsert\tGen",
        1,
    ),
    (
        "generate.rs\tregister_gen_task\trtn_birth_task\tInsert\tBound",
        1,
    ),
    (
        "generate.rs\tregister_gen_task\trtn_birth_task\tInsert\tGen",
        1,
    ),
    (
        "package.rs\tapply_import_routines\trtn_birth_func\tInsert\tImport",
        1,
    ),
    (
        "package.rs\tapply_import_routines\trtn_birth_func\tOverwrite\tImport",
        1,
    ),
    (
        "package.rs\tapply_import_routines\trtn_birth_task\tInsert\tImport",
        1,
    ),
    (
        "package.rs\tapply_import_routines\trtn_birth_task\tOverwrite\tImport",
        1,
    ),
    (
        "package.rs\tinject_pkg_callees\trtn_birth_func\tKeepExisting\tPkg",
        1,
    ),
    (
        "package.rs\tinject_pkg_callees\trtn_birth_task\tKeepExisting\tPkg",
        1,
    ),
    (
        "pkg_scoped_frames.rs\tframe_scoped_pkg_routines\trtn_birth_func\tKeepExisting\tPkg",
        1,
    ),
    (
        "rtn_decl.rs\tregister_declared_routine\trtn_birth_func\tInsert\tBound",
        1,
    ),
    (
        "rtn_decl.rs\tregister_declared_routine\trtn_birth_task\tInsert\tBound",
        1,
    ),
];

/// The table moves (not writes), listed.
/// §5.2 Q-ESCATOM EA1 (probe P1'): B-c's shape on T — a Pkg birth whose key is a parameter, built by
/// its one caller with `lexscope::rtn_key_scoped` (inline_fn.rs:679 -> :682). (birth fn, caller fn).
const HB8C_KEY_PARAM: &[(&str, &str)] = &[(
    "pkg_scoped_frames.rs\tframe_scoped_pkg_routines",
    "inline_fn.rs\tinline_pkg_function",
)];
const HB8_MOVES: &[(&str, usize)] = &[
    (
        "iface_rtn_scope.rs\ttake_routine_scope\tfunc_table.mem::take",
        1,
    ),
    (
        "iface_rtn_scope.rs\ttake_routine_scope\ttask_table.mem::take",
        1,
    ),
    ("instance.rs\telaborate_instance\tfunc_table.mem::swap", 2),
    ("instance.rs\telaborate_instance\tfunc_table.mem::take", 1),
    ("instance.rs\telaborate_instance\ttask_table.mem::swap", 2),
    ("instance.rs\telaborate_instance\ttask_table.mem::take", 1),
    ("package.rs\tapply_import_routines\tfunc_table.remove", 2),
    ("package.rs\tapply_import_routines\ttask_table.remove", 2),
];

fn diff(name: &str, got: &BTreeMap<String, usize>, want: &[(&str, usize)]) -> Vec<String> {
    let want: BTreeMap<String, usize> = want.iter().map(|(k, n)| (k.to_string(), *n)).collect();
    let mut msgs = Vec::new();
    for (k, n) in got {
        match want.get(k) {
            None => msgs.push(format!("{name} new row: {k}\t{n}")),
            Some(w) if w != n => msgs.push(format!("{name} moved: {k}\t{w} -> {n}")),
            _ => {}
        }
    }
    for (k, w) in &want {
        if !got.contains_key(k) {
            msgs.push(format!("{name} stale row: {k}\t{w}"));
        }
    }
    msgs
}

#[test]
fn hb8_a_table_entry_is_born_only_in_the_door() {
    let files = crate_files("elaborate");
    let v = hb8_census(&files);
    let mut msgs: Vec<String> = v
        .writes
        .iter()
        .map(|(k, n)| format!("HB8a a write of a routine table outside the door: {k}\t{n}"))
        .collect();
    msgs.extend(diff("HB8_BIRTHS", &v.births, HB8_BIRTHS));
    msgs.extend(diff("HB8_MOVES", &v.moves, HB8_MOVES));
    // B-c: a Pkg birth's fn calls rtn_key_scoped — or, a row of HB8C_KEY_PARAM, takes its key as a
    // parameter from a named caller that does (the caller is checked).
    for (birth, caller) in HB8C_KEY_PARAM {
        if !v.scoped_calls.contains_key(*caller) {
            msgs.push(format!(
                "HB8c HB8C_KEY_PARAM's caller calls no rtn_key_scoped: {birth} <- {caller}"
            ));
        }
    }
    for k in v.births.keys() {
        if k.ends_with("\tPkg") {
            let f = k.split('\t').take(2).collect::<Vec<_>>().join("\t");
            if !v.scoped_calls.contains_key(&f) && !HB8C_KEY_PARAM.iter().any(|(b, _)| *b == f) {
                msgs.push(format!(
                    "HB8c a Pkg birth's fn calls no rtn_key_scoped: {f}"
                ));
            }
        }
    }
    assert!(msgs.is_empty(), "{}", msgs.join("\n"));
}

#[test]
fn hb8_negative_control() {
    let f: syn::File = syn::parse_str(
        "impl E { fn bad(&mut self) { self.func_table.insert(k, v); self.task_table.entry(k).or_insert(v); \
         std::mem::take(&mut self.func_table); self.rtn_birth_func(k, d, BirthMode::Insert, RtnOrigin::Pkg, None); } }",
    )
    .expect("fixture");
    let v = hb8_census(&[("x.rs".to_string(), f)]);
    assert_eq!(v.writes.len(), 2, "{:?}", v.writes);
    assert_eq!(v.moves.len(), 1, "{:?}", v.moves);
    assert_eq!(v.births.len(), 1, "{:?}", v.births);
    assert!(v.scoped_calls.is_empty());
}

// ── HDP ──

const HDP_CELL_FIELDS: [&str; 12] = [
    "const_call_fn",
    "const_unwritten",
    "const_unwritten_base",
    "const_unwritten_live",
    "const_seed_reads",
    "const_call_pkg",
    "decl_arm",
    "decl_phase",
    "decl_hdr",
    "decl_reentered",
    "decl_wins",
    "dual",
];

const HDP_CALLS: [&str; 30] = [
    "add_net",
    "push_expr",
    "push_stmt",
    "push_stmt_id",
    "new_block",
    "alloc_dyn_snapshot",
    "intern_const",
    "intern_str_literal",
    "str_const_from_bytes",
    "intern",
    "scope_enter",
    "scope_enter_chain",
    "scope_child",
    "scope_child_idx",
    "scope_swap_def",
    "scope_swap_pkg",
    "scope_swap_text",
    "scope_reenter_init",
    "with_scope",
    "with_gen_loop_scope",
    "with_gen_singleton_scope",
    "error",
    "error_at",
    "note_at",
    "warn",
    "warn_code",
    "warn_code_at",
    "emit",
    "scope_enter_seg",
    "swap_to",
];

/// The cell types a field can reach (interior mutability).
const CELL_ROOTS: [&str; 4] = ["Cell", "RefCell", "OnceCell", "UnsafeCell"];

/// Every identifier of a type.
#[derive(Default)]
struct Idents(std::collections::BTreeSet<String>);

impl<'ast> Visit<'ast> for Idents {
    fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
        self.0.insert(i.to_string());
    }
}

/// struct / enum name -> the identifiers of its fields' types (every file of the crate ; a name
/// declared twice is the union of both).
#[derive(Default)]
struct TypeDefs(BTreeMap<String, std::collections::BTreeSet<String>>);

impl<'ast> Visit<'ast> for TypeDefs {
    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        let mut v = Idents::default();
        for f in &i.fields {
            v.visit_type(&f.ty);
        }
        self.0.entry(i.ident.to_string()).or_default().extend(v.0);
        syn::visit::visit_item_struct(self, i);
    }
    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        let mut v = Idents::default();
        for var in &i.variants {
            for f in &var.fields {
                v.visit_type(&f.ty);
            }
        }
        self.0.entry(i.ident.to_string()).or_default().extend(v.0);
        syn::visit::visit_item_enum(self, i);
    }
}

/// HDP's field list FOLLOWS FIELD TYPES (gem_prem9 F3-B09 / F5-5): the fields of `struct Elaborator`
/// (lib.rs) whose type reaches a [`CELL_ROOTS`] type, directly or through a struct / enum of the crate.
fn derived_cell_fields(files: &[(String, syn::File)]) -> std::collections::BTreeSet<String> {
    let mut defs = TypeDefs::default();
    for (_, f) in files {
        defs.visit_file(f);
    }
    let mut reach: std::collections::BTreeSet<String> =
        CELL_ROOTS.iter().map(|s| s.to_string()).collect();
    loop {
        let more: Vec<String> = defs
            .0
            .iter()
            .filter(|(n, ids)| !reach.contains(*n) && ids.iter().any(|i| reach.contains(i)))
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        reach.extend(more);
    }
    let mut out = std::collections::BTreeSet::new();
    for (rel, f) in files {
        if rel != "lib.rs" {
            continue;
        }
        for it in &f.items {
            let syn::Item::Struct(st) = it else { continue };
            if st.ident != "Elaborator" {
                continue;
            }
            for fl in &st.fields {
                let mut v = Idents::default();
                v.visit_type(&fl.ty);
                if v.0.iter().any(|i| reach.contains(i)) {
                    if let Some(n) = &fl.ident {
                        out.insert(n.to_string());
                    }
                }
            }
        }
    }
    out
}

/// HDP's outward-walk rule (DELTA-EA9 F1-2): a `loop` / `while` of a record-answer fn that follows
/// a `.parent` link names `ScopeId(0)` (the empty scope, whose parent is itself) in the loop.
#[derive(Default)]
struct WalkStop {
    parent: bool,
    zero: bool,
}

impl<'ast> Visit<'ast> for WalkStop {
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if matches!(&f.member, syn::Member::Named(i) if i == "parent") {
            self.parent = true;
        }
        syn::visit::visit_expr_field(self, f);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        let zero = c.args.len() == 1
            && matches!(c.args.first(), Some(syn::Expr::Lit(l))
                if matches!(&l.lit, syn::Lit::Int(n) if n.base10_digits() == "0"));
        if zero && path_last(&c.func).as_deref() == Some("ScopeId") {
            self.zero = true;
        }
        syn::visit::visit_expr_call(self, c);
    }
}

/// The loops of one fn body that follow `.parent` without naming `ScopeId(0)`.
#[derive(Default)]
struct Loops(usize);

impl<'ast> Visit<'ast> for Loops {
    fn visit_expr_loop(&mut self, e: &'ast syn::ExprLoop) {
        let mut w = WalkStop::default();
        w.visit_expr_loop(e);
        self.0 += usize::from(w.parent && !w.zero);
        syn::visit::visit_expr_loop(self, e);
    }
    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        let mut w = WalkStop::default();
        w.visit_expr_while(e);
        self.0 += usize::from(w.parent && !w.zero);
        syn::visit::visit_expr_while(self, e);
    }
}

fn is_record_fn(name: &str) -> bool {
    name.starts_with("rec_")
        || name.ends_with("_rec")
        || name.starts_with("pre_")
        || ["pkg_ans", "name_ans", "of_key", "read_node", "read_rtn"].contains(&name)
}

/// The impurities of one closure or fn body.
#[derive(Default)]
struct Impure {
    in_escatom: bool,
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for Impure {
    fn visit_expr_try(&mut self, e: &'ast syn::ExprTry) {
        self.found.push("?".into());
        syn::visit::visit_expr_try(self, e);
    }
    fn visit_expr_return(&mut self, e: &'ast syn::ExprReturn) {
        self.found.push("return".into());
        syn::visit::visit_expr_return(self, e);
    }
    fn visit_expr_index(&mut self, e: &'ast syn::ExprIndex) {
        self.found.push("index".into());
        syn::visit::visit_expr_index(self, e);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if m.path.segments.last().is_some_and(|s| s.ident == "panic") {
            self.found.push("panic!".into());
        }
        let toks: Vec<String> = m
            .tokens
            .clone()
            .into_iter()
            .map(|t| t.to_string())
            .collect();
        if toks
            .windows(3)
            .any(|w| w[0] == "&" && w[1] == "mut" && w[2] == "self")
        {
            self.found.push("&mut self".into());
        }
    }
    fn visit_expr_reference(&mut self, r: &'ast syn::ExprReference) {
        if r.mutability.is_some()
            && matches!(&*r.expr, syn::Expr::Path(p) if p.path.is_ident("self"))
        {
            self.found.push("&mut self".into());
        }
        syn::visit::visit_expr_reference(self, r);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let n = m.method.to_string();
        if n == "unwrap" || n == "expect" {
            self.found.push(n.clone());
        }
        if HDP_CALLS.contains(&n.as_str()) {
            self.found.push(format!("call {n}"));
        }
        syn::visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let Some(n) = path_last(&c.func) {
            if HDP_CALLS.contains(&n.as_str()) {
                self.found.push(format!("call {n}"));
            }
        }
        syn::visit::visit_expr_call(self, c);
    }
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if let syn::Member::Named(i) = &f.member {
            let n = i.to_string();
            if n == "sink" {
                self.found.push(".sink".into());
            }
            if HDP_CELL_FIELDS.contains(&n.as_str()) && !(n == "dual" && self.in_escatom) {
                self.found.push(format!("cell field {n}"));
            }
        }
        syn::visit::visit_expr_field(self, f);
    }
}

fn impure(e: &dyn Fn(&mut Impure), in_escatom: bool) -> Vec<String> {
    let mut v = Impure {
        in_escatom,
        found: Vec::new(),
    };
    e(&mut v);
    v.found
}

#[derive(Default)]
struct Hdp {
    file: String,
    cur: Option<String>,
    rows: Vec<String>,
    hooks: usize,
    rec_fns: usize,
}

impl InFn for Hdp {
    fn set_fn(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.cur, name)
    }
}

impl Hdp {
    fn judge_fn(&mut self, name: &str, receiver_mut: bool, body: &syn::Block) {
        if self.file.starts_with("lexscope/") && is_record_fn(name) {
            self.rec_fns += 1;
            let mut found = impure(&|v: &mut Impure| v.visit_block(body), false);
            let mut lp = Loops::default();
            lp.visit_block(body);
            if lp.0 > 0 {
                found.push(format!("{} parent walk(s) without ScopeId(0)", lp.0));
            }
            // the ReadSet helpers mutate the ReadSet they are lent (their receiver), nothing else
            if receiver_mut && !["read_node", "read_rtn"].contains(&name) {
                found.push("&mut self receiver".into());
            }
            for x in found {
                self.rows.push(format!("{}\t{name}\t{x}", self.file));
            }
        }
    }
}

impl<'ast> Visit<'ast> for Hdp {
    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        let n = i.sig.ident.to_string();
        let m = i
            .sig
            .receiver()
            .is_some_and(|r| r.mutability.is_some() && r.reference.is_some());
        self.judge_fn(&n, m, &i.block);
        let old = self.set_fn(Some(n));
        syn::visit::visit_item_fn(self, i);
        self.set_fn(old);
    }
    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        let n = i.sig.ident.to_string();
        let m = i
            .sig
            .receiver()
            .is_some_and(|r| r.mutability.is_some() && r.reference.is_some());
        self.judge_fn(&n, m, &i.block);
        let old = self.set_fn(Some(n));
        syn::visit::visit_impl_item_fn(self, i);
        self.set_fn(old);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        if m.method == "dual_seen" {
            self.hooks += 1;
            for a in m.args.iter().skip(1) {
                let esc = self.file == "escatom.rs";
                for x in impure(&|v: &mut Impure| v.visit_expr(a), esc) {
                    self.rows.push(format!(
                        "{}\t{}\tdual_seen closure\t{x}",
                        self.file,
                        self.cur.clone().unwrap_or_default()
                    ));
                }
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

fn hdp_census(files: &[(String, syn::File)]) -> Hdp {
    let mut v = Hdp::default();
    for (rel, f) in files {
        v.file = rel.clone();
        v.visit_file(f);
    }
    v
}

/// `debug_assertions` per file of `elaborate/src`, on T (ee4bf330) — the other users the clause
/// "only in escatom.rs" does not hold for.
const HDP_DBG_OTHER: &[(&str, usize)] = &[
    ("block_local/certify.rs", 1),
    ("block_local_feed.rs", 1),
    // Q-NAMERES S4.1 (R10-1 Q1, variant (B)): run passes `cfg!(debug_assertions)` to bind_unit
    // (the package filing, a debug certificate of pkg_get) ; nameres_pkg.rs's killer of an
    // unfiled hit runs in a debug build only
    ("driver.rs", 1),
    ("iface_inst.rs", 1),
    ("instance.rs", 2),
    ("ports.rs", 1),
    ("read_set.rs", 2),
    ("tests/mod.rs", 3),
    ("tests/nameres_pkg.rs", 1),
    ("value/arms.rs", 1),
    ("wext.rs", 2),
];

fn count_ident(ts: proc_macro2::TokenStream, name: &str) -> usize {
    ts.into_iter()
        .map(|t| match t {
            proc_macro2::TokenTree::Ident(i) => usize::from(i == name),
            proc_macro2::TokenTree::Group(g) => count_ident(g.stream(), name),
            proc_macro2::TokenTree::Literal(l) => l.to_string().matches(name).count(),
            _ => 0,
        })
        .sum()
}

#[test]
fn hdp_the_dual_is_pure() {
    let files = crate_files("elaborate");
    let v = hdp_census(&files);
    let mut msgs: Vec<String> = v.rows.iter().map(|r| format!("HDP impure: {r}")).collect();
    // the field list follows the Elaborator's field types
    let derived = derived_cell_fields(&files);
    let listed: std::collections::BTreeSet<String> =
        HDP_CELL_FIELDS.iter().map(|s| s.to_string()).collect();
    for f in derived.difference(&listed) {
        msgs.push(format!(
            "HDP_CELL_FIELDS misses `{f}`: its type reaches a cell"
        ));
    }
    for f in listed.difference(&derived) {
        msgs.push(format!(
            "HDP_CELL_FIELDS stale `{f}`: its type reaches no cell"
        ));
    }
    if v.hooks == 0 || v.rec_fns == 0 {
        msgs.push(format!(
            "HDP saw hooks={} record fns={} (no observation)",
            v.hooks, v.rec_fns
        ));
    }
    // debug_assertions
    let src = root().join("crates/elaborate/src");
    let mut ps = Vec::new();
    rs_files(&src, &mut ps);
    let mut got: BTreeMap<String, usize> = BTreeMap::new();
    for p in ps {
        let rel = p.strip_prefix(&src).unwrap().to_string_lossy().into_owned();
        let ts: proc_macro2::TokenStream = std::fs::read_to_string(&p).unwrap().parse().unwrap();
        let n = count_ident(ts, "debug_assertions");
        if n > 0 {
            got.insert(rel, n);
        }
    }
    if got.get("escatom.rs") != Some(&2) {
        msgs.push(format!(
            "HDP `debug_assertions` in escatom.rs: {:?}, not 2",
            got.get("escatom.rs")
        ));
    }
    for (k, n) in &got {
        if k.starts_with("lexscope/") {
            msgs.push(format!("HDP `debug_assertions` in lexscope: {k} {n}"));
        }
    }
    got.retain(|k, _| k != "escatom.rs" && !k.starts_with("lexscope/"));
    msgs.extend(diff("HDP_DBG_OTHER", &got, HDP_DBG_OTHER));
    println!("HDP hooks={} record_fns={}", v.hooks, v.rec_fns);
    assert!(msgs.is_empty(), "{}", msgs.join("\n"));
}

#[test]
fn hdp_negative_control() {
    let f: syn::File = syn::parse_str(
        "impl E { fn rec_x(&self, r: &mut ReadSet) -> Option<bool> { let a = self.v[0]; let b = self.m.get(1)?; \
         self.decl_phase.get(); self.lex.intern(t); Some(a.unwrap()) } \
         fn f(&self) { self.dual_seen(Q, || self.sink.x, |r| { return None; }); } \
         fn rec_ok(&self) -> bool { self.n.get(0).is_some() } \
         fn rec_up(&self, mut n: ScopeId) -> bool { loop { n = self.p(n).parent; } } \
         fn rec_up_ok(&self, mut n: ScopeId) -> bool { while n != ScopeId(0) { n = self.p(n).parent; } true } }",
    )
    .expect("fixture");
    let mut v = Hdp {
        file: "lexscope/x.rs".into(),
        ..Default::default()
    };
    v.visit_file(&f);
    let joined = v.rows.join("\n");
    for want in [
        "index",
        "?",
        "cell field decl_phase",
        "call intern",
        "unwrap",
        ".sink",
        "return",
        "rec_up\t1 parent walk(s) without ScopeId(0)",
    ] {
        assert!(
            v.rows.iter().any(|r| r.ends_with(want)),
            "missing {want}: {joined}"
        );
    }
    assert!(!joined.contains("rec_ok"), "{joined}");
    assert!(!joined.contains("rec_up_ok"), "{joined}");
    assert_eq!((v.hooks, v.rec_fns), (1, 4));
    // the field derivation: a field whose type reaches a cell directly or through a struct of the crate
    let lib: syn::File = syn::parse_str(
        "struct Elaborator { a: Vec<u32>, b: std::cell::RefCell<u32>, c: Log, d: Option<Wrap> } \
         struct Log { r: RefCell<Vec<u8>> } struct Wrap(Log);",
    )
    .expect("fixture");
    let got = derived_cell_fields(&[("lib.rs".to_string(), lib)]);
    assert_eq!(got.into_iter().collect::<Vec<_>>(), ["b", "c", "d"]);
}

// ── HSR ──

const CUT_VERBS: [&str; 10] = [
    "split",
    "rsplit",
    "split_once",
    "rsplit_once",
    "splitn",
    "rsplitn",
    "find",
    "rfind",
    "strip_prefix",
    "strip_suffix",
];
const SEPS: [&str; 6] = [".", "[", "]", "$", "::", "@"];

fn sep_lit(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::Lit(l) => match &l.lit {
            syn::Lit::Char(c) => SEPS.contains(&c.value().to_string().as_str()),
            syn::Lit::Str(s) => SEPS.contains(&s.value().as_str()),
            _ => false,
        },
        _ => false,
    }
}

#[derive(Default)]
struct Hsr {
    krate: String,
    file: String,
    cur: Option<String>,
    rows: BTreeMap<String, usize>,
}

impl InFn for Hsr {
    fn set_fn(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.cur, name)
    }
}

impl<'ast> Visit<'ast> for Hsr {
    fn_scoped!();
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let n = m.method.to_string();
        if CUT_VERBS.contains(&n.as_str()) {
            let arg = if n.ends_with("splitn") {
                m.args.iter().nth(1)
            } else {
                m.args.first()
            };
            if arg.is_some_and(sep_lit) {
                *self
                    .rows
                    .entry(format!(
                        "{}\t{}\t{}",
                        self.krate,
                        self.file,
                        self.cur.clone().unwrap_or_default()
                    ))
                    .or_default() += 1;
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

fn hsr_census(sets: &[(&str, Vec<(String, syn::File)>)]) -> BTreeMap<String, usize> {
    let mut v = Hsr::default();
    for (k, files) in sets {
        for (rel, f) in files {
            v.krate = k.to_string();
            v.file = rel.clone();
            v.visit_file(f);
        }
    }
    v.rows
}

#[test]
fn hsr_text_cuts_only_fall() {
    let got = hsr_census(&[
        ("elaborate", crate_files("elaborate")),
        ("hdl-parser", crate_files("hdl-parser")),
    ]);
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(BASELINE))
        .expect("baseline");
    let mut want: BTreeMap<String, usize> = BTreeMap::new();
    for l in text.lines() {
        let l = l.split(" #").next().unwrap_or(l).trim_end();
        if l.is_empty() || l.starts_with('#') || l.starts_with("crate\t") {
            continue;
        }
        let cols: Vec<&str> = l.split('\t').collect();
        assert_eq!(cols.len(), 4, "baseline row: {l}");
        want.insert(cols[..3].join("\t"), cols[3].parse().expect("count"));
    }
    let mut msgs = Vec::new();
    for (k, n) in &got {
        match want.get(k) {
            None => msgs.push(format!(
                "HSR a new text cut on a name: {k}\t{n} (name it in the baseline with its unit)"
            )),
            Some(w) if n > w => msgs.push(format!("HSR text cuts rose: {k}\t{w} -> {n}")),
            _ => {}
        }
    }
    // the ratchet is exact: a count that fell (or a row whose fn cuts no more) is lowered in the
    // baseline in the same commit, so no slack lets a cut come back (gem_prem9 F3-B05)
    for (k, w) in &want {
        let n = got.get(k).copied().unwrap_or(0);
        if n < *w {
            msgs.push(format!(
                "HSR a count fell: {k}\t{w} -> {n} (lower the baseline row)"
            ));
        }
    }
    println!(
        "HSR rows={} cuts={}",
        got.len(),
        got.values().sum::<usize>()
    );
    assert!(msgs.is_empty(), "{}", msgs.join("\n"));
}

#[test]
fn hsr_negative_control() {
    let f: syn::File = syn::parse_str(
        "fn a(s: &str) { s.split('.'); s.rsplit_once(\"::\"); s.splitn(2, '$'); s.find('x'); s.split(','); \
         s.strip_prefix(\"$\"); }",
    )
    .expect("fixture");
    let got = hsr_census(&[("c", vec![("f.rs".to_string(), f)])]);
    assert_eq!(got.get("c\tf.rs\ta"), Some(&4), "{got:?}");
}
