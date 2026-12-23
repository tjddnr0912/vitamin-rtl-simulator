//! Q-NAMERES S5.3: the funnel's dual hook, outside lexscope (HDBG) -- every simple-name door (the 23 named walk
//! entries, bare_ident_route, lookup_scoped, lookup_net_scoped) shows its use here. Two bodies, as escatom.rs
//! `dual_seen`: a debug build counts per (door, id class OF / SPELT / FORGED / UNNUMBERED) and drains the counts into
//! `Sidecars::name_dual` ; release does nothing and drains an empty record. Nothing printed, no env var or file read.
//!
//! S5.4: the log keeps the binder's map (`lexscope::UseBinds`, made at run entry) and counts, per door, what it says of
//! each numbered use ; a use it has no row for is listed ([`NameDualOut::unbound`]: none is expected). What is kept
//! besides the id-class counts ([`NameDual`], [`NameDualOut`]) is no part of a release build's types, so no field behind
//! the log or the record moves there.

use std::cell::RefCell;
use std::collections::BTreeMap;
#[cfg(debug_assertions)]
use std::collections::BTreeSet;

#[cfg(debug_assertions)]
use crate::lexscope::{DeferTo, UseKey};
use crate::lexscope::{Use, UseBinds, Want};
use crate::Elaborator;

/// The id class of a use at a door.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[allow(dead_code)] // read by the debug record only
enum IdClass {
    Of,
    Spelt,
    Forged,
    Unnumbered,
}

/// A numbered use the binder has no row for: door, spelling, occurrence.
#[cfg(debug_assertions)]
type Unbound = (Want, String, UseKey);

/// The log an elaboration keeps (filled in a debug build only).
#[derive(Default)]
pub(crate) struct NameLog {
    #[allow(dead_code)] // read by the debug record only
    seen: RefCell<BTreeMap<(Want, IdClass), u64>>,
    #[cfg(debug_assertions)]
    judge: NameDual,
}

/// What the dual keeps besides the counts.
#[cfg(debug_assertions)]
#[derive(Default)]
struct NameDual {
    /// The binder's map.
    binds: UseBinds,
    /// Its answer for each numbered use at a door.
    bound: RefCell<BTreeMap<(Want, String), u64>>,
    unbound: RefCell<BTreeSet<Unbound>>,
    /// The numbered occurrences that reached a door.
    asked: RefCell<BTreeSet<UseKey>>,
}

impl NameLog {
    /// Keep the binder's map.
    #[cfg(debug_assertions)]
    fn keep(&mut self, binds: UseBinds) {
        self.judge.binds = binds;
    }
    /// Release: there is no map to keep.
    #[cfg(not(debug_assertions))]
    fn keep(&mut self, _binds: UseBinds) {}
}

/// The binder's answer for occurrence `u`, as the record names it: the declaration's kind and shape, or why there is none.
#[cfg(debug_assertions)]
fn bind_class(m: &UseBinds, u: UseKey) -> String {
    let Some(d) = m.use_decl(u) else {
        let to = match m.use_defer(u) {
            None => return "UNBOUND".to_string(),
            Some(DeferTo::Outside) => "outside",
            Some(DeferTo::Unruled) => "UNRULED",
            Some(DeferTo::S6) => "S6",
            Some(DeferTo::S7) => "S7",
            Some(DeferTo::S8) => "S8",
            Some(DeferTo::S9) => "S9",
            Some(DeferTo::S10) => "S10",
        };
        return format!("DEFERRED({to})");
    };
    let i = m.decl_info(d);
    let dims = if i.has_dims() { "[]" } else { "" };
    format!("DECL {:?} {:?}{dims}", i.decl_kind(), i.decl_type())
}

/// The drained record (empty in a release build). Read by tests only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameOut {
    /// (door, id class, count)
    pub seen: Vec<(String, String, u64)>,
    #[cfg(debug_assertions)]
    pub judged: NameDualOut,
}

/// The dual's part of the drained record ([`NameOut::dual`], a debug build's).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameDualOut {
    /// (door, the binder's answer for a numbered use, count)
    pub bound: Vec<(String, String, u64)>,
    /// (door, spelling, occurrence) of each numbered use the binder has no row for
    pub unbound: Vec<(String, String, String)>,
    /// How much of the unit the doors see.
    pub reach: NameReach,
}

/// Numbered occurrences of one unit, at a value position (read or written as an object) and at a door.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameReach {
    /// at a value position
    pub value: u64,
    /// of them, asked at a door
    pub value_asked: u64,
    /// asked at a door
    pub asked: u64,
}

impl Elaborator<'_> {
    /// Bind the simple names of the numbered unit and keep the map (driver.rs, before anything asks a name). A release
    /// build does neither.
    pub(crate) fn keep_name_binds(&mut self, unit: &hdl_ast::SourceUnit, n: u32) {
        if cfg!(debug_assertions) {
            self.name_uses.keep(crate::lexscope::bind_names(unit, n));
        }
    }

    /// The hook: door `w` was asked use `u` and answered `_ans` (PRE's answer).
    #[cfg(debug_assertions)]
    pub(crate) fn name_seen<T>(&self, w: Want, u: &Use<'_>, _ans: &T) {
        let c = if u.is_spelt() {
            IdClass::Spelt
        } else if u.is_forged() {
            IdClass::Forged
        } else if u.is_numbered() {
            IdClass::Of
        } else {
            IdClass::Unnumbered
        };
        *self.name_uses.seen.borrow_mut().entry((w, c)).or_default() += 1;
        if c != IdClass::Of {
            return;
        }
        let (log, id) = (&self.name_uses.judge, u.key_of());
        log.asked.borrow_mut().insert(id);
        let b = bind_class(&log.binds, id);
        *log.bound.borrow_mut().entry((w, b)).or_default() += 1;
        if log.binds.use_decl(id).is_none() && log.binds.use_defer(id).is_none() {
            let r = (w, u.spelling().to_string(), id);
            log.unbound.borrow_mut().insert(r);
        }
    }

    /// Release: nothing is evaluated.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn name_seen<T>(&self, _w: Want, _u: &Use<'_>, _ans: &T) {}

    /// The record, taken (a release build drains an empty record).
    pub(crate) fn name_drain(&self) -> NameOut {
        #[cfg(debug_assertions)]
        {
            let log = &self.name_uses.judge;
            let asked = std::mem::take(&mut *log.asked.borrow_mut());
            let values = log.binds.value_uses();
            let judged = NameDualOut {
                reach: NameReach {
                    value: values.len() as u64,
                    value_asked: values.iter().filter(|u| asked.contains(u)).count() as u64,
                    asked: asked.len() as u64,
                },
                bound: std::mem::take(&mut *log.bound.borrow_mut())
                    .into_iter()
                    .map(|((w, b), n)| (format!("{w:?}"), b, n))
                    .collect(),
                unbound: std::mem::take(&mut *log.unbound.borrow_mut())
                    .into_iter()
                    .map(|(w, s, id)| {
                        (
                            format!("{w:?}"),
                            s,
                            crate::lexscope::scope_out(log.binds.show_use(id)),
                        )
                    })
                    .collect(),
            };
            NameOut {
                seen: std::mem::take(&mut *self.name_uses.seen.borrow_mut())
                    .into_iter()
                    .map(|((w, c), n)| (format!("{w:?}"), format!("{c:?}"), n))
                    .collect(),
                judged,
            }
        }
        #[cfg(not(debug_assertions))]
        NameOut::default()
    }
}
