//! Q-NAMERES S1, the home test of the record's first reads, by `syn` over the production
//! files of `crates/elaborate/src` (a file under `src/tests/`, a `tests.rs` / `*_tests.rs`
//! and an item under `#[cfg(test)]` are test code, not counted):
//!
//! - N1 FORGED: the nodes elaborate builds itself carry `UseId::FORGED` (or come from
//!   `Ident::forged`): their sites are counted, `== 43` (PREMISE b9-n1 P5: 42 sites in 18
//!   files at 24271146, none building a module name ; Q-NAMERES S4.4a's generate.rs FORGED
//!   compare the 43rd) — a new forged site is a unit's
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
//!
//! Each rule has a planted control (`controls_*`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

mod pinform;

// Q-NAMERES S4.4a (2026-12-18): 42 -> 43, generate.rs's unnamed-label test `l.id == UseId::FORGED`
// (the label id of an unnamed generate construct is DeclId::Construct(span lo), PLAN-s4 3.2 C2)
const FORGED_SITES: usize = 43;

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

/// N7: (file, fn, method) -> count (PREMISE b9-n3 C4 / E1.8: the five reads, through the
/// record ; `conn_is_port` holds two of them).
const FORMAL_READS: &[(&str, &str, &str, usize)] = &[
    ("instance_array.rs", "elaborate_instance_array", "formal", 1),
    (
        "instance_array.rs",
        "elaborate_instance_array",
        "is_formal",
        1,
    ),
    ("params.rs", "resolve_param_overrides", "formal", 1),
    ("params.rs", "resolve_param_overrides", "is_formal", 1),
    ("ports.rs", "conn_is_port", "formal", 1),
    ("ports.rs", "conn_is_port", "is_formal", 1),
    ("ports.rs", "wire_ports", "conn_is_port", 2),
    ("ports.rs", "wire_ports", "formal", 1),
    ("ports.rs", "wire_ports", "is_formal", 1),
];

/// N8: (file, fn, table) -> count ; 64 rows of 1 (S2's rewritten package reads).
const PKG_READS: &[(&str, &str, &str, usize)] = &[
    ("array_geom.rs", "base_is_array_net", "pkg_vars", 1),
    (
        "const_array.rs",
        "const_array_ref_of_base",
        "pkg_array_const_vals",
        1,
    ),
    (
        "const_bound.rs",
        "ast_const_leaves_min32",
        "pkg_const_meta",
        1,
    ),
    (
        "const_decl_width.rs",
        "pkg_const_decl_width",
        "pkg_const_meta",
        1,
    ),
    (
        "const_decl_width.rs",
        "pkg_const_decl_width",
        "pkg_const_range",
        1,
    ),
    (
        "const_decl_width.rs",
        "pkg_const_decl_width",
        "pkg_consts",
        1,
    ),
    ("const_eval.rs", "const_expr_signed", "pkg_const_meta", 1),
    ("const_eval.rs", "nonconst_bound_reason", "pkg_real_val", 1),
    ("const_eval.rs", "nonconst_bound_reason", "pkg_str_raw", 1),
    ("const_eval.rs", "nonconst_bound_reason", "pkg_vars", 1),
    ("const_fn.rs", "const_eval_in_scope", "pkg_consts", 1),
    ("const_fn_width.rs", "const_self_width", "pkg_const_meta", 1),
    (
        "const_fn_width/fold_x.rs",
        "names_real_binding",
        "pkg_real_val",
        1,
    ),
    ("const_real.rs", "const_eval_real_in_scope", "pkg_consts", 1),
    (
        "const_real.rs",
        "const_eval_real_in_scope",
        "pkg_real_val",
        1,
    ),
    (
        "const_select.rs",
        "pkg_const_select_base",
        "pkg_array_const_vals",
        1,
    ),
    (
        "const_select.rs",
        "pkg_const_select_base",
        "pkg_const_meta",
        1,
    ),
    (
        "const_select.rs",
        "pkg_const_select_base",
        "pkg_const_range",
        1,
    ),
    ("const_select.rs", "pkg_const_select_base", "pkg_consts", 1),
    (
        "const_select.rs",
        "pkg_const_select_base",
        "pkg_wide_bits",
        1,
    ),
    ("const_str.rs", "const_str_at", "pkg_str_raw", 1),
    (
        "const_wide.rs",
        "pkg_const_narrow_bits",
        "pkg_const_meta",
        1,
    ),
    (
        "const_wide.rs",
        "pkg_const_narrow_bits",
        "pkg_const_range",
        1,
    ),
    ("const_wide.rs", "pkg_const_narrow_bits", "pkg_consts", 1),
    ("const_wide.rs", "wide_name_bits", "pkg_wide_bits", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_const_meta", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_consts", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_enum_labels", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_real_val", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_str_raw", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_vars", 1),
    ("expr_main.rs", "lower_expr_ungated", "pkg_wide_bits", 1),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_signed",
        "pkg_const_meta",
        1,
    ),
    ("expr_size_ctx.rs", "pkg_const_read_signed", "pkg_consts", 1),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_signed",
        "pkg_real_val",
        1,
    ),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_signed",
        "pkg_str_raw",
        1,
    ),
    ("expr_size_ctx.rs", "pkg_const_read_signed", "pkg_vars", 1),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_signed",
        "pkg_wide_bits",
        1,
    ),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_width",
        "pkg_const_meta",
        1,
    ),
    ("expr_size_ctx.rs", "pkg_const_read_width", "pkg_consts", 1),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_width",
        "pkg_real_val",
        1,
    ),
    ("expr_size_ctx.rs", "pkg_const_read_width", "pkg_str_raw", 1),
    ("expr_size_ctx.rs", "pkg_const_read_width", "pkg_vars", 1),
    (
        "expr_size_ctx.rs",
        "pkg_const_read_width",
        "pkg_wide_bits",
        1,
    ),
    ("expr_size_ctx.rs", "select_chain", "pkg_consts", 1),
    ("expr_size_ctx.rs", "select_chain", "pkg_vars", 1),
    ("expr_size_ctx.rs", "select_chain", "pkg_wide_bits", 1),
    ("expr_size_hier.rs", "env_fold", "pkg_consts", 1),
    (
        "ident_route.rs",
        "pkg_scoped_binds_constant",
        "pkg_consts",
        1,
    ),
    (
        "ident_route.rs",
        "pkg_scoped_binds_constant",
        "pkg_real_val",
        1,
    ),
    (
        "ident_route.rs",
        "pkg_scoped_binds_constant",
        "pkg_str_raw",
        1,
    ),
    (
        "ident_route.rs",
        "pkg_scoped_binds_constant",
        "pkg_wide_bits",
        1,
    ),
    ("override_type.rs", "expr_result_is_real", "pkg_real_val", 1),
    ("package.rs", "pkg_scoped_var_net", "pkg_consts", 1),
    ("package.rs", "pkg_scoped_var_net", "pkg_vars", 1),
    ("packed_pattern.rs", "integral_operand", "pkg_consts", 1),
    ("packed_pattern.rs", "integral_operand", "pkg_real_val", 1),
    ("packed_pattern.rs", "integral_operand", "pkg_str_raw", 1),
    ("packed_pattern.rs", "integral_operand", "pkg_vars", 1),
    ("packed_pattern.rs", "integral_operand", "pkg_wide_bits", 1),
    (
        "param_query.rs",
        "count_reads_real_param",
        "pkg_real_val",
        1,
    ),
    ("params.rs", "param_decl_width_opt", "pkg_const_meta", 1),
    ("params.rs", "param_sel_range", "pkg_const_range", 1),
    ("strings.rs", "expr_mentions_real_opt", "pkg_real_val", 1),
];

/// N9: (file, fn, table) -> count ; none.
const PKG_DIRECT: &[(&str, &str, &str, usize)] = &[];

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

/// N5's want: the one numbering point.
const NUMBERING_AT: &str = "elaborate/src/driver.rs · run";

/// The violations of N5 over the workspace's `files`.
fn check_numbering(files: &[(String, String)]) -> Vec<String> {
    let c = census(files);
    let at: Vec<&str> = c.numbering.iter().map(|(a, _)| a.as_str()).collect();
    if at == [NUMBERING_AT] {
        Vec::new()
    } else {
        vec![format!(
            "N5 NUMBERING points {} (want 1, {NUMBERING_AT}): {:?}",
            at.len(),
            c.numbering
        )]
    }
}

/// The violations of N1-N4 and N6 over `files`.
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
    let want3 = |t: &[(&str, &str, &str, usize)]| -> BTreeMap<(String, String, String), usize> {
        t.iter()
            .map(|(f, g, m, n)| ((f.to_string(), g.to_string(), m.to_string()), *n))
            .collect()
    };
    if c.formals != want3(FORMAL_READS) {
        msgs.push(format!("N7 FORMALS now {:?}", c.formals));
    }
    if c.pkg_reads != want3(PKG_READS) {
        msgs.push(format!("N8 PKG READS now {:?}", c.pkg_reads));
    }
    if c.pkg_direct != want3(PKG_DIRECT) {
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
// and the counter's typed evidence) ; N2 / N5 / N6 CODE. The controls judge what their plant ADDS (`nr_rel`).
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
            &format!("code:nameres_home.rs#{cnst}:{}", k.join(" · ")),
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

fn nr_rows3(t: &[(&str, &str, &str, usize)]) -> BTreeMap<Vec<String>, usize> {
    t.iter()
        .map(|(a, b, c, n)| (vec![a.to_string(), b.to_string(), c.to_string()], *n))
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
            "code:nameres_home.rs#FORGED_SITES",
        ));
    }
    out.push(pinform::line(
        "nameres_home",
        "N1 COUNT",
        "AGG",
        "CHANGED",
        "-",
        "ROWS:N1",
        &FORGED_SITES.to_string(),
        now.first().map_or("?", |s| s.as_str()),
        "code:nameres_home.rs#FORGED_SITES",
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
                &nr_rows3(READS),
                &nr_call2,
            ),
            "N4" => {
                let got = c
                    .text
                    .iter()
                    .map(|((a, b), n)| (vec![a.clone(), b.clone()], *n))
                    .collect();
                let want = TEXT_READS
                    .iter()
                    .map(|(a, b, n)| (vec![a.to_string(), b.to_string()], *n))
                    .collect();
                nr_table("N4", "TEXT_READS", &got, &want, &|_| {
                    vec![("FIELD".to_string(), "module_name".to_string())]
                })
            }
            "N7" => nr_table(
                "N7",
                "FORMAL_READS",
                &nr_keys3(&c.formals),
                &nr_rows3(FORMAL_READS),
                &nr_call2,
            ),
            "N8" => nr_table(
                "N8",
                "PKG_READS",
                &nr_keys3(&c.pkg_reads),
                &nr_rows3(PKG_READS),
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
                &nr_rows3(PKG_DIRECT),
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
    // N1: one more forged site
    let p = planted(
        &fs,
        "toplevel.rs",
        "pub(crate) fn collect_instantiated",
        "fn _f() { let _ = hdl_ast::UseId::FORGED; }\npub(crate) fn collect_instantiated",
    );
    assert!(check(&p).iter().any(|m| m.starts_with(&format!(
        "N1 FORGED sites {} ",
        census(&fs).forged.len() + 1
    ))));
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
        "let n = hdl_ast::number::number_walk(unit);\n        self.nr = lexscope::bind_unit(unit, n, cfg!(debug_assertions));\n        let unit: &ast::SourceUnit = unit;",
        "let mut numbered = unit.clone();\n        let n = hdl_ast::number::number_walk(&mut numbered);\n        self.nr = lexscope::bind_unit(&numbered, n, cfg!(debug_assertions));\n        let unit = &numbered;",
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
        "fn _n(u: &mut hdl_ast::SourceUnit) { debug_assert!(hdl_ast::number::number_walk(u) > 0); }\nuse ",
    );
    let m = check_numbering(&p);
    assert!(
        m.len() == 1 && m[0].starts_with(&format!("N5 NUMBERING points {} ", at + 1)),
        "{m:?}"
    );
}
