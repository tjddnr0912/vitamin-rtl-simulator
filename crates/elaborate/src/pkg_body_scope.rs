//! IEEE 1800-2017 §26.3: a package routine's BODY resolves its bare names in the
//! PACKAGE's scope, and only a name the package does not declare falls back to
//! the caller.
//!
//! vita lowers every routine body with the CALLER module's flat tables live —
//! an imported package function is injected into the module's `func_table`
//! (`apply_import_routines`), a scoped `pk::g()` call into the same table under
//! its scoped key (`inject_pkg_callees`) — so a bare name inside the body used to
//! bind wherever the MODULE binds it: `package pk; logic [15:0] x = 16'h0123;
//! function [31:0] g; g = x; endfunction` called from a module that declares its
//! own `logic [7:0] x = 8'hEE` printed `Z=ee` where both oracles (iverilog 13,
//! verilator 5.052) print `Z=123`, and with no module `x` it was E3010
//! (ROADMAP §2 "Scoping / imports / block-locals", entry 1). The frame lane
//! already bound the package's CONSTANTS under the body's own `$func$` scope
//! (`push_pkg_consts_scoped`); the inline lane bound nothing (`gs = C + 1;` was
//! E3010 there), and no lane bound a package VARIABLE anywhere.
//!
//! The scope is a stack entry (`RtnPkgScope`) pushed around the body by every
//! lane that lowers one — the frame function and task bodies, the inline
//! function fold and the inline task expansion — and consulted by the ONE bare
//! name decision (`bare_ident_route`) and the ONE net resolver every reader
//! shares (`lookup_net_scoped`, hence `resolve_net`, the select chains and the
//! classifiers), so a whole-name read, a `[i]` / `[m:l]` select, an lvalue and
//! the width/sign walks all answer the same object. Precedence inside the body:
//! the routine's OWN declarations (formals, body locals, block-locals, its return
//! name — `rtn_declared_names`, the same set the scoped-call gate and the
//! constant binder skip) win; then the package's constants and variables; then
//! the caller's scope, verbatim as before (a free name is a pre-existing
//! lenience of the import lane and a refusal of the scoped lane; neither moves).

use super::*;

/// The scope a package routine's body is being lowered in.
pub(crate) struct RtnPkgScope {
    /// The declaring package.
    pub(crate) pkg: String,
    /// Every name the routine declares itself — bound innermost, so a same-named
    /// package item must not shadow it.
    pub(crate) declared: std::rc::Rc<BTreeSet<String>>,
    /// The routine's declared name.
    pub(crate) rtn: String,
    /// Function or task.
    pub(crate) kind: decl_scope::RtnKind,
    /// `pkg` DECLARES the routine as that kind (`pkg_owns`) — the positive set
    /// §4.5.589's body lane keys on; a routine imported into another package is filed
    /// under the importer and is not its own.
    pub(crate) owned: bool,
    /// The unit to go back to when the scope is left (`time_unit.rs`).
    outer_unit: (u64, u64),
}

/// Every name a routine declares: its formals, its top-level body locals, every
/// `begin`/`fork` block-local anywhere in the body, the LABELS of its body-local
/// `typedef enum`s (`push_body_enum_labels` binds those innermost — round-1
/// soundness: without them a same-named package constant or variable shadowed
/// the routine's own label, `G=7` / `G=f7` where the module twin and verilator
/// print 3), and (a function's) own name, which its body may assign as the
/// return value.
///
/// ONE construction. `pkg_func_self_contained` (the scoped-call gate's write set),
/// `push_pkg_consts_scoped` (the constant binder's skip set) and this module's
/// scope entry each used to build it by hand; a further copy is how one of them
/// would drift. `frames_classify.rs::body_reads_only_locals` still gathers its
/// own (formals + locals, no labels): it is a ROUTING conjunct that can only
/// decline a frame route, so an omission there over-reports and is fail-closed
/// (measured in review: a label-reading body and its literal control print the
/// same value); it must not become a semantics decision without joining this.
pub(crate) fn rtn_declared_names(
    ports: &[ast::TfPort],
    body_decls: &[ast::NetVarDecl],
    body_enums: &[ast::TypedefDecl],
    body: &ast::Stmt,
    self_name: Option<&str>,
) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for p in ports {
        names.insert(p.name.name.clone());
    }
    for td in body_enums {
        #[allow(irrefutable_let_patterns)]
        if let ast::TypedefKind::Enum { labels, .. } = &td.kind {
            for lab in labels {
                names.insert(lab.name.name.clone());
            }
        }
    }
    let mut decls = body_decls.to_vec();
    collect_block_local_decls(body, &mut decls);
    for d in &decls {
        for n in &d.names {
            names.insert(n.name.name.clone());
        }
    }
    if let Some(n) = self_name {
        names.insert(n.to_string());
    }
    names
}

/// Is `a` the declared default of `p`, filled in for an argument the call leaves out?
fn is_declared_default(p: &ast::TfPort, a: &ast::Expr) -> bool {
    (p.default.as_ref()).is_some_and(|d| d.span == a.span && (d.span.lo, d.span.hi) != (0, 0))
}

impl Elaborator<'_> {
    /// Every package routine BODY currently bound in this scope's routine tables,
    /// deduped by body span, in table order.
    ///
    /// The block-local classifier has to see these bodies: a package `task`/
    /// `function` is lowered by the CURRENT scope's reservers, but it is not in the
    /// scope's own `body`, so a classification computed from the declaration alone
    /// never saw its block spans — no `$blk$<lo>` segment existed and two same-named
    /// sibling block-locals in a package routine flattened onto ONE net.
    ///
    /// The key set is `rtn_pkg` UNION every `::`-spelled `func_table`/`task_table`
    /// key. `rtn_pkg` holds bare names only (all four of its `insert` sites in
    /// `package.rs` insert bare), so the TRANSITIVE same-package callees
    /// `inject_pkg_callees` binds under their `pkg::name` keys would otherwise be
    /// missed. Every `::` key in those two tables was put there by a package
    /// injection, so the union adds package bodies only.
    ///
    /// Dedupe is on the BODY SPAN, not on the table key: a routine reachable both as
    /// a bare import and under its `pkg::name` key is ONE body, and a second feed
    /// counts each declaring span twice — exactly what makes a lone declaration look
    /// like a colliding pair.
    ///
    /// ONE construction, shared by both scopes that bind package routines: the
    /// module lane's step (3.6a) in `instance.rs` and the interface-instance lane in
    /// `iface_inst.rs`. A second copy is how the two would drift.
    pub(crate) fn imported_routine_bodies(&self) -> Vec<ast::Stmt> {
        let mut extra: Vec<ast::Stmt> = Vec::new();
        let mut seen: BTreeSet<(u32, u32)> = BTreeSet::new();
        let keys: Vec<RtnKey> = self
            .rtn_pkg
            .keys()
            .cloned()
            .chain(
                self.func_table
                    .keys()
                    .chain(self.task_table.keys())
                    .filter(|k| {
                        let is_pkg = lexscope::is_pkg_scoped(k);
                        self.dual_seen(
                            crate::DualQ::RtnIsPkg,
                            || is_pkg,
                            |r| self.rtn_rec_is_pkg(k, r),
                        );
                        is_pkg
                    })
                    .cloned(),
            )
            .collect();
        for k in keys {
            let body = self
                .func_table
                .get(&k)
                .map(crate::lexscope::RtnEntry::filed)
                .map(|f| (*f.body).clone())
                .or_else(|| {
                    self.task_table
                        .get(&k)
                        .map(crate::lexscope::RtnEntry::filed)
                        .map(|t| (*t.body).clone())
                });
            if let Some(b) = body {
                let sp = Self::stmt_span_key(&b);
                if seen.insert(sp) {
                    extra.push(b);
                }
            }
        }
        extra
    }

    /// Enter a package routine's body scope. Paired with [`Self::pop_rtn_pkg_scope`].
    pub(crate) fn push_rtn_pkg_scope(
        &mut self,
        pkg: String,
        rtn: &str,
        kind: decl_scope::RtnKind,
        declared: BTreeSet<String>,
    ) {
        let owned = self.pkg_owns(&pkg, rtn, kind);
        let home = match kind {
            decl_scope::RtnKind::Func if !owned => {
                self.pkg_fn_from.get(&(pkg.clone(), rtn.to_string()))
            }
            _ => None,
        };
        let home = home.unwrap_or(&pkg).clone();
        let outer_unit = self.swap_unit(&home);
        self.rtn_unit_depth += 1;
        self.cur_rtn_pkg.push(RtnPkgScope {
            pkg,
            declared: std::rc::Rc::new(declared),
            rtn: rtn.to_string(),
            kind,
            owned,
            outer_unit,
        });
    }

    pub(crate) fn pop_rtn_pkg_scope(&mut self) {
        if let Some(sc) = self.cur_rtn_pkg.pop() {
            self.rtn_unit_depth -= 1;
            self.restore_unit(sc.outer_unit);
        }
    }

    /// The package whose routine body is being lowered, when `name` is NOT one of
    /// that routine's own declarations. `None` outside a package routine body, and
    /// for a name the routine binds itself (the frame slot / inline substitution
    /// wins, exactly as before).
    fn pkg_body_scope_for(&self, name: &str) -> Option<&str> {
        let sc = self.cur_rtn_pkg.last()?;
        (!sc.declared.contains(name)).then_some(sc.pkg.as_str())
    }

    /// Has package `pkg` a constant or a variable named `name` ?
    pub(crate) fn pkg_declares_value(&self, pkg: &str, name: &str) -> bool {
        self.pkg_consts
            .get(pkg)
            .is_some_and(|m| m.contains_key(name))
            || self.pkg_vars.get(pkg).is_some_and(|m| m.contains_key(name))
            || self
                .pkg_real_val
                .get(pkg)
                .is_some_and(|m| m.contains_key(name))
            || self
                .pkg_str_raw
                .get(pkg)
                .is_some_and(|m| m.contains_key(name))
            || self
                .pkg_wide_bits
                .get(pkg)
                .is_some_and(|m| m.contains_key(name))
    }

    /// A bare `name` read or written inside a package routine's body that names one
    /// of that package's VARIABLES: the package-level net. Consulted first by
    /// `lookup_net_scoped` (every net reader) and `resolve_net` (the lowering's
    /// tail, ahead of its declaration-order and import-alias checks, which are
    /// about the MODULE's binding of the name).
    pub(crate) fn pkg_body_var(&self, name: &str) -> Option<u32> {
        let pkg = self.pkg_body_scope_for(name)?;
        self.pkg_vars.get(pkg)?.get(name).copied()
    }

    /// A bare `name` inside a package routine's body that names one of that
    /// package's CONSTANTS: the route the `pkg::name` spelling takes, in the same
    /// order (`lower_expr`'s `PkgScoped` arm — real, string, wide, numeric), so the
    /// two spellings of one constant build one IR. The frame lane also binds these
    /// under the body's `$func$` scope; the answer is the same there, and this is
    /// what the inline lane, which has no scope of its own, was missing.
    pub(crate) fn pkg_body_const_route(&self, name: &str) -> Option<BareIdentRoute> {
        let pkg = self.pkg_body_scope_for(name)?;
        if let Some(&v) = self.pkg_real_val.get(pkg).and_then(|m| m.get(name)) {
            return Some(BareIdentRoute::Real(v));
        }
        if let Some(raw) = self.pkg_str_raw.get(pkg).and_then(|m| m.get(name)) {
            return Some(BareIdentRoute::Str(raw.clone()));
        }
        if let Some(cv) = self.pkg_wide_bits.get(pkg).and_then(|m| m.get(name)) {
            return Some(BareIdentRoute::Wide(cv.clone()));
        }
        let v = *self.pkg_consts.get(pkg)?.get(name)?;
        let meta = self
            .pkg_const_meta
            .get(pkg)
            .and_then(|m| m.get(name))
            .copied();
        Some(BareIdentRoute::Param {
            v,
            meta,
            guessed: false,
        })
    }

    /// The declared range of the package's constant that a bare `name` means there.
    pub(crate) fn pkg_body_const_range(&self, name: &str) -> Option<DeclRange> {
        let pkg = self.pkg_body_scope_for(name)?;
        self.pkg_const_range.get(pkg)?.get(name).copied()
    }

    /// IEEE 1800-2017 13.5.3: a formal's DEFAULT value is evaluated in the scope where
    /// the subroutine is DECLARED. Every lane fills an omitted actual with the
    /// declaration's default expression and lowers it beside the user's actuals
    /// (`fill_default_args` / `resolve_named_args`). When `a` IS the declared default
    /// of `p` (the same AST node: `resolve_named_args` clones it, span included, so
    /// identity is the span), run `f` where the routine is declared: at the routine's
    /// home when this instance declares it ([`Self::at_header_text`]), and with the
    /// package's scope pushed when it is a package routine, whose default names a
    /// package variable, constant or sibling routine and not the caller module's object
    /// of that name. A user-written actual and every other call are `f` verbatim.
    /// `home` is the key the routine is filed under: a generate block may declare a
    /// routine with the name of an imported one. The declared set is empty: a default
    /// that names another formal is refused before this point.
    pub(crate) fn with_default_arg_scope<T>(
        &mut self,
        rtn_name: &str,
        home: &RtnKey,
        kind: decl_scope::RtnKind,
        p: &ast::TfPort,
        a: &ast::Expr,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if self.is_default_of_home(home, p, a) {
            self.at_header_text(home, f)
        } else if is_declared_default(p, a) {
            let k = lexscope::rtn_key_unwalked(rtn_name);
            self.with_rtn_default_scope(&k, kind, f)
        } else {
            f(self)
        }
    }

    pub(crate) fn with_default_arg_scope_keyed<T>(
        &mut self,
        rtn_key: &RtnKey,
        kind: decl_scope::RtnKind,
        p: &ast::TfPort,
        a: &ast::Expr,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if self.is_default_of_home(rtn_key, p, a) {
            self.at_header_text(rtn_key, f)
        } else if is_declared_default(p, a) {
            self.with_rtn_default_scope(rtn_key, kind, f)
        } else {
            f(self)
        }
    }

    /// Is `a` the declared default of the formal `p` of the routine filed under `key`, and that routine
    /// one of this instance? It is read where the routine is declared (IEEE 1800-2017 13.5.3).
    pub(crate) fn is_default_of_home(&self, key: &RtnKey, p: &ast::TfPort, a: &ast::Expr) -> bool {
        is_declared_default(p, a) && self.rtn_declared_inside(key)
    }

    fn with_rtn_default_scope<T>(
        &mut self,
        key: &RtnKey,
        kind: decl_scope::RtnKind,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        match self.rtn_key_pkg(key) {
            Some(pkg) => {
                let bare = lexscope::rtn_bare_name(key);
                self.dual_seen(
                    crate::DualQ::RtnBare,
                    || lexscope::name_ans(bare),
                    |r| self.rtn_name_rec(key, r),
                );
                self.push_rtn_pkg_scope(pkg, bare, kind, BTreeSet::new());
                let out = f(self);
                self.pop_rtn_pkg_scope();
                out
            }
            None => f(self),
        }
    }

    /// The `frame_idx` KEY of frame function `fid` — `pk::name` for a scoped call, the
    /// bare name otherwise — so a call site that only holds the FuncId can ask
    /// `rtn_key_pkg` the same question the body lowering asks.
    pub(crate) fn frame_key_of(&self, fid: u32) -> Option<&RtnKey> {
        self.frame_idx
            .iter()
            .find(|(_, &v)| v == fid)
            .map(|(k, _)| k)
    }

    /// The names a package's routine bodies may read and write without leaving the
    /// package: `(constants, variables)`. The scoped-call gate's admission sets.
    pub(crate) fn pkg_scope_names(&self, pkg: &str) -> (BTreeSet<String>, BTreeSet<String>) {
        let consts = self
            .pkg_consts
            .get(pkg)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        let vars = self
            .pkg_vars
            .get(pkg)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        (consts, vars)
    }
}
