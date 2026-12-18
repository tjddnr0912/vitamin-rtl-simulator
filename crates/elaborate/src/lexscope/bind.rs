//! Q-NAMERES S1: the binder's first record, [`Bindings`] — what each module-instantiation
//! name MEANS, per occurrence ([`hdl_ast::UseId`]), decided once from the numbered unit and
//! read by the five instantiation reads (toplevel.rs `collect_instantiated`, instance.rs
//! `elaborate_child_instances_inner` x3 sites, net_util.rs `declare_implicit_nets`).
//!
//! Q-NAMERES S2: the package name space, [`Bindings::pkg_get`] — which package `p` a
//! `p::x` names and whether `x` is one of that package's own names, filed once here and asked
//! by the 41 package-scoped reads (each still reads its own value table). Q-NAMERES S4.1: a
//! release read is the table alone (`pkg_get`), the filing a debug certificate of it. The
//! filing is `run`'s item loop (driver.rs), in a debug build only: in item order, a
//! package named like a module, like an interface met EARLIER in the loop, or like an earlier
//! package is not filed (E2001 there) ; a filed package's own names are its parameters, its
//! enum typedefs' labels and its net / variable declarations' names — every name
//! `elaborate_package` can key a value table by. An imported name is not the package's own
//! (no copy: `apply_import_consts` writes no package table) and a routine is not asked here.
//! Package-scoped is position-free: the answer depends on the pair alone, not the occurrence.
//!
//! Q-NAMERES S3: named association, [`Bindings::is_formal`] / [`Bindings::formal`] — each
//! `#(.P(v))` and `.p(expr)` formal is bound in the TARGET definition's name space (the
//! instantiation's module, else its interface: never the instantiating scope), to the first
//! entry of its spelling in the target's parameter list (`Elaborator::param_ports`) or port
//! list (`port_list_dirs`), restated here over the AST. The readers (params.rs, ports.rs,
//! instance_array.rs) take that entry from their OWN list and match by its spelling. A
//! connection with no formal occurrence (an instance array's positional rebuild, a
//! `defparam`, a `-G`) is never filed: `is_formal` is false and the reader keeps its text.
//!
//! The rule is the driver's, both halves (PREMISE b9-n1 C1):
//! - modules: `build_module_map`'s (toplevel.rs) — every `TopItem::Module` in declaration
//!   order, the FIRST of a name wins (a duplicate is E2001, reported by the driver) ;
//! - interfaces: `run`'s item loop (driver.rs) — an interface named like a module is never
//!   filed, a later interface of one name replaces an earlier (membership is all S1's three
//!   interface reads ask, so first and last agree there).
//!
//! An instantiation name binds to a module when one of that name exists, else to an
//! interface, else to nothing — the order the readers asked the two maps in. Names compare
//! as the `Ident.name` text, as the maps key them: the lexer hands a simple escaped `\m `
//! over as `m` (IEEE 1800-2017 5.6.1), so the two are one name ; `\a+b ` keeps its `\`.
//!
//! Input is the unit alone (`&SourceUnit`, no Elaborator state) ; every collection is a
//! `BTreeMap` or a `Vec` indexed by the occurrence number.

use hdl_ast as ast;
use std::collections::{BTreeMap, BTreeSet};

/// What one module-instantiation name means. Private: the readers ask [`Bindings::module`]
/// and [`Bindings::is_iface`].
#[derive(Clone)]
enum Def {
    /// Not a module-instantiation name (every other occurrence, in S1).
    NotAsked,
    /// The module at this index of `build_module_map`'s declaration order (the first of its
    /// name).
    Module(usize),
    /// An interface the driver files.
    Iface,
    /// Neither: the reader reports the unknown name.
    Unbound,
}

/// The record: one entry per numbered occurrence of the unit it was bound from, and the
/// package name space. Empty for an Elaborator that never ran (`Elaborator::new` alone): no
/// reader is reached then.
#[derive(Default)]
pub(crate) struct Bindings {
    defs: Vec<Def>,
    /// S2: each filed package's name -> its own names (raw text): the names back to back in
    /// one `String`, and one `(start, end)` span of it per name, sorted by the name's text (a
    /// lookup is a binary search ; the stored spelling is the answer). A name declared twice
    /// is in twice, equal text: membership is all a reader asks.
    pkgs: BTreeMap<String, OwnNames>,
    /// S3: each `.p(expr)` / `#(.P(v))` formal, by its occurrence (one slot per numbered
    /// occurrence, as `defs`): [`NOT_FORMAL`], [`NO_ENTRY`] (the target has none of its
    /// spelling), or the entry of the target's list it names (the first of its spelling)
    /// plus [`ENTRY0`].
    formals: Vec<u32>,
}

/// S3: a `formals` slot of an occurrence that is no named-association formal.
const NOT_FORMAL: u32 = 0;
/// S3: a `formals` slot of a formal whose target has no entry of its spelling.
const NO_ENTRY: u32 = 1;
/// S3: a `formals` slot holding entry `k` holds `ENTRY0 + k`.
const ENTRY0: u32 = 2;

/// S2: one filed package's own names, see [`Bindings`]'s `pkgs`.
type OwnNames = (String, Vec<(usize, usize)>);

impl Bindings {
    /// The module occurrence `id` instantiates: its entry in `order`, `build_module_map`'s
    /// declaration order (the first module of the name) ; `None` when it names no module
    /// (an interface, or nothing).
    pub(crate) fn module<T: Clone>(&self, id: ast::UseId, order: &[T]) -> Option<T> {
        match self.def(id) {
            Def::Module(i) => Some(order[*i].clone()),
            Def::NotAsked | Def::Iface | Def::Unbound => None,
        }
    }

    /// Whether occurrence `id` instantiates an interface the driver files (and no module).
    pub(crate) fn is_iface(&self, id: ast::UseId) -> bool {
        matches!(self.def(id), Def::Iface)
    }

    /// The entry `table` holds for `pkg::name` (`table` is the caller's: a package value table,
    /// package name -> its names -> value). Q-NAMERES S4.1 (owner R10-1 Q1, variant (B)): the
    /// table alone answers -- every pair a table holds is filed (the tables' one writer is
    /// `elaborate_package`, run only for a package the filing keeps, driver.rs) -- and a debug
    /// build checks that certificate on every hit ([`Self::pkg_filed`]). A filed pair is never a
    /// value: the table may still lack it (a package declared after its use, or its own fold
    /// reading it before the tables are written).
    pub(crate) fn pkg_get<'t, V>(
        &self,
        table: &'t BTreeMap<String, BTreeMap<String, V>>,
        pkg: &str,
        name: &str,
    ) -> Option<&'t V> {
        let v = table.get(pkg)?.get(name)?;
        debug_assert!(
            self.pkg_filed(pkg, name),
            "Q-NAMERES S4.1: a package table holds a pair the filing refuses"
        );
        Some(v)
    }

    /// Whether `pkg::name` is filed: `pkg` a filed package and `name` one of its own names (the
    /// record's spelling of the pair, a binary search by text).
    pub(crate) fn pkg_filed(&self, pkg: &str, name: &str) -> bool {
        self.pkgs.get(pkg).is_some_and(|(text, spans)| {
            spans
                .binary_search_by(|&(s, e)| text[s..e].cmp(name))
                .is_ok()
        })
    }

    /// Whether occurrence `id` is a named-association formal (`.p(expr)` / `#(.P(v))`) ;
    /// a connection elaborate rebuilt carries a declarator instead.
    pub(crate) fn is_formal(&self, id: ast::UseId) -> bool {
        id.is_numbered()
            && self
                .formals
                .get(id.0 as usize)
                .is_some_and(|&e| e != NOT_FORMAL)
    }

    /// The entry of the caller's list (the target's port list or parameter list, in the
    /// binder's order) formal `id` names ; `None` when the target has none of its spelling.
    pub(crate) fn formal<'l, T>(&self, id: ast::UseId, list: &'l [T]) -> Option<&'l T> {
        match self.formals.get(id.0 as usize) {
            Some(&e) if e >= ENTRY0 && id.is_numbered() => list.get((e - ENTRY0) as usize),
            _ => None,
        }
    }

    fn def(&self, id: ast::UseId) -> &Def {
        debug_assert!(
            id.is_numbered(),
            "Q-NAMERES S1: a module-instantiation name reached a reader unnumbered or forged"
        );
        if !id.is_numbered() {
            return &Def::Unbound;
        }
        self.defs.get(id.0 as usize).unwrap_or(&Def::Unbound)
    }
}

/// Bind every module-instantiation name of `unit`, whose occurrences are numbered `0..n`
/// (`hdl_ast::number::number_walk`).
pub(crate) fn bind_unit(unit: &ast::SourceUnit, n: u32, file_pkgs: bool) -> Bindings {
    let mut b = Binder {
        defs: vec![Def::NotAsked; n as usize],
        modules: BTreeMap::new(),
        ifaces: BTreeSet::new(),
        pkgs: BTreeMap::new(),
        module_lists: Vec::new(),
        iface_lists: BTreeMap::new(),
        formals: vec![NOT_FORMAL; n as usize],
    };
    b.definitions(unit);
    if file_pkgs {
        b.packages(unit);
    }
    for it in &unit.items {
        match it {
            ast::TopItem::Module(m) | ast::TopItem::Interface(m) | ast::TopItem::Package(m) => {
                b.items(&m.body)
            }
            ast::TopItem::Bind(bd) => b.instance(&bd.inst),
            ast::TopItem::Import(_)
            | ast::TopItem::Class(_)
            | ast::TopItem::Error(_)
            | ast::TopItem::InsideNameUse(_) => {}
        }
    }
    Bindings {
        defs: b.defs,
        pkgs: b.pkgs,
        formals: b.formals,
    }
}

/// The parameter list a `#(.P(v))` names into (`Elaborator::param_ports`, params.rs): the
/// header list, else the body's top-level parameter items.
fn param_list(m: &ast::ModuleDecl) -> Vec<&ast::Ident> {
    if !m.params.is_empty() {
        return m.params.iter().map(|p| &p.name).collect();
    }
    m.body
        .iter()
        .filter_map(|it| match it {
            ast::ModuleItem::Param(p) => Some(&p.name),
            _ => None,
        })
        .collect()
}

/// The port list a `.p(expr)` names into (`port_list_dirs`, ports.rs): the ANSI ports,
/// else the non-ANSI header names.
fn port_list(m: &ast::ModuleDecl) -> Vec<&ast::Ident> {
    match &m.ports {
        ast::PortList::Ansi(list) => list.iter().map(|p| &p.name).collect(),
        ast::PortList::NonAnsi(names) => names.iter().collect(),
        ast::PortList::None => Vec::new(),
    }
}

/// File every `#(.P(v))` and `.p(expr)` formal of `mi` against its target's two lists
/// (`None`: no target) — the first entry of the formal's spelling, as PRE's `find`. The
/// slot is the occurrence's own: `0..n` (`bind_unit`), the numbering's range.
fn file_formals(formals: &mut [u32], mi: &ast::ModuleInstance, lists: Option<&Lists<'_>>) {
    let at = |list: &[&ast::Ident], f: &ast::Ident| {
        list.iter()
            .position(|d| d.name == f.name)
            .map_or(NO_ENTRY, |k| ENTRY0 + k as u32)
    };
    for pc in &mi.param_overrides {
        if let ast::ParamConn::Named { name, .. } = pc {
            if name.id.is_numbered() {
                if let Some(e) = formals.get_mut(name.id.0 as usize) {
                    *e = lists.map_or(NO_ENTRY, |l| at(&l.0, name));
                }
            }
        }
    }
    for it in &mi.instances {
        if let ast::PortConnList::Named(v, _) = &it.conns {
            for c in v {
                if c.name.id.is_numbered() {
                    if let Some(e) = formals.get_mut(c.name.id.0 as usize) {
                        *e = lists.map_or(NO_ENTRY, |l| at(&l.1, &c.name));
                    }
                }
            }
        }
    }
}

/// A definition's parameter list and port list, as the formals name into them.
type Lists<'u> = (Vec<&'u ast::Ident>, Vec<&'u ast::Ident>);

struct Binder<'u> {
    defs: Vec<Def>,
    modules: BTreeMap<&'u str, usize>,
    ifaces: BTreeSet<&'u str>,
    pkgs: BTreeMap<String, OwnNames>,
    /// S3: every module's two lists, in declaration order (`modules` indexes it).
    module_lists: Vec<Lists<'u>>,
    /// S3: the two lists of the interface the driver files for a name: the LAST one (`run`'s
    /// `ifaces.insert`).
    iface_lists: BTreeMap<&'u str, Lists<'u>>,
    formals: Vec<u32>,
}

impl<'u> Binder<'u> {
    /// The definitions name space, filed in the driver's order: `build_module_map`
    /// (modules, the first of a name wins), then `run`'s item loop (an interface no
    /// module names).
    fn definitions(&mut self, unit: &'u ast::SourceUnit) {
        let mut idx = 0usize;
        for it in &unit.items {
            if let ast::TopItem::Module(m) = it {
                self.modules.entry(m.name.name.as_str()).or_insert(idx);
                self.module_lists.push((param_list(m), port_list(m)));
                idx += 1;
            }
        }
        for it in &unit.items {
            if let ast::TopItem::Interface(i) = it {
                if !self.modules.contains_key(i.name.name.as_str()) {
                    self.ifaces.insert(i.name.name.as_str());
                    self.iface_lists
                        .insert(i.name.name.as_str(), (param_list(i), port_list(i)));
                }
            }
        }
    }

    /// The package name space, filed in `run`'s item loop order (driver.rs): a package is
    /// filed unless a module has its name, an interface of its name came EARLIER in the
    /// loop, or an earlier package was filed under it (each is E2001 there, and the first
    /// package of a name keeps its tables). An interface AFTER the package does not
    /// unfile it: the driver's interface map holds only the interfaces met so far.
    fn packages(&mut self, unit: &ast::SourceUnit) {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for it in &unit.items {
            if let ast::TopItem::Interface(i) = it {
                seen.insert(i.name.name.as_str());
            }
            let ast::TopItem::Package(pm) = it else {
                continue;
            };
            let p = pm.name.name.as_str();
            let iface_before = seen.contains(p);
            if self.modules.contains_key(p) || iface_before || self.pkgs.contains_key(p) {
                continue;
            }
            let (text, spans) = self.pkgs.entry(p.to_string()).or_default();
            for item in &pm.body {
                own_names(item, &mut |n| {
                    let s = text.len();
                    text.push_str(n);
                    spans.push((s, text.len()));
                });
            }
            spans.sort_unstable_by(|a, b| text[a.0..a.1].cmp(&text[b.0..b.1]));
        }
    }

    fn items(&mut self, items: &[ast::ModuleItem]) {
        for it in items {
            self.item(it);
        }
    }

    fn item(&mut self, it: &ast::ModuleItem) {
        match it {
            ast::ModuleItem::Instance(mi) => self.instance(mi),
            ast::ModuleItem::Generate(g) => self.gen(&g.items),
            _ => {}
        }
    }

    fn gen(&mut self, items: &[ast::GenItem]) {
        for gi in items {
            match gi {
                ast::GenItem::Item(it) => self.item(it),
                ast::GenItem::For { body, .. } => self.gen(body),
                ast::GenItem::Block { items, .. } => self.gen(items),
                ast::GenItem::If { then_b, else_b, .. } => {
                    self.gen(then_b);
                    self.gen(else_b);
                }
                ast::GenItem::Case { items, .. } => {
                    for ci in items {
                        match ci {
                            ast::GenCaseItem::Match { body, .. } => self.gen(body),
                            ast::GenCaseItem::Default { body, .. } => self.gen(body),
                        }
                    }
                }
            }
        }
    }

    fn instance(&mut self, mi: &ast::ModuleInstance) {
        let name = mi.module_name.name.as_str();
        // S3: the formals bind in the target's name space — the first module of the name,
        // else the interface the driver files.
        let lists = match self.modules.get(name) {
            Some(&i) => self.module_lists.get(i),
            None => self.iface_lists.get(name),
        };
        file_formals(&mut self.formals, mi, lists);
        let d = match self.modules.get(name) {
            Some(&i) => Def::Module(i),
            None if self.ifaces.contains(name) => Def::Iface,
            None => Def::Unbound,
        };
        let id = mi.module_name.id;
        if id.is_numbered() {
            if let Some(slot) = self.defs.get_mut(id.0 as usize) {
                *slot = d;
            }
        }
    }
}

/// A package body item's own names (package.rs `elaborate_package`'s keys): a parameter, the
/// labels of an enum typedef, every name of a net / variable declaration (a `const_param`
/// array included), each handed to `file` in body order. A typedef's own name, a routine and
/// an import name no value.
fn own_names(item: &ast::ModuleItem, file: &mut impl FnMut(&str)) {
    match item {
        ast::ModuleItem::Param(pd) => file(&pd.name.name),
        ast::ModuleItem::NetVar(d) => {
            for dn in &d.names {
                file(&dn.name.name);
            }
        }
        ast::ModuleItem::Typedef(td) => {
            if let ast::TypedefKind::Enum { labels, .. } = &td.kind {
                for l in labels {
                    file(&l.name.name);
                }
            }
        }
        _ => {}
    }
}
