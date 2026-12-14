//! Q-NAMERES S1: the binder's first record, [`Bindings`] — what each module-instantiation
//! name MEANS, per occurrence ([`hdl_ast::UseId`]), decided once from the numbered unit and
//! read by the five instantiation reads (toplevel.rs `collect_instantiated`, instance.rs
//! `elaborate_child_instances_inner` x3 sites, net_util.rs `declare_implicit_nets`).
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
//! as the raw `Ident.name` text, as the maps key them (no escaped-name normalization:
//! `\m ` and `m` stay two names, as PRE has them).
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

/// The record: one entry per numbered occurrence of the unit it was bound from. Empty for
/// an Elaborator that never ran (`Elaborator::new` alone): no reader is reached then.
#[derive(Default)]
pub(crate) struct Bindings {
    defs: Vec<Def>,
}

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
pub(crate) fn bind_unit(unit: &ast::SourceUnit, n: u32) -> Bindings {
    let mut b = Binder {
        defs: vec![Def::NotAsked; n as usize],
        modules: BTreeMap::new(),
        ifaces: BTreeSet::new(),
    };
    b.definitions(unit);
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
    Bindings { defs: b.defs }
}

struct Binder<'u> {
    defs: Vec<Def>,
    modules: BTreeMap<&'u str, usize>,
    ifaces: BTreeSet<&'u str>,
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
                idx += 1;
            }
        }
        for it in &unit.items {
            if let ast::TopItem::Interface(i) = it {
                if !self.modules.contains_key(i.name.name.as_str()) {
                    self.ifaces.insert(i.name.name.as_str());
                }
            }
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
