//! Q-NAMERES S5.3: the funnel's dual hook, outside lexscope (HDBG) -- every simple-name door (the 23 named walk
//! entries, bare_ident_route, lookup_scoped, lookup_net_scoped) shows its use here. Two bodies, as escatom.rs
//! `dual_seen`: a debug build counts per (door, id class OF / SPELT / FORGED / UNNUMBERED) and drains the counts into
//! `Sidecars::name_dual` ; release does nothing and drains an empty record. Nothing printed, no env var or file read.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::lexscope::{Use, Want};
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

/// The log an elaboration keeps (filled in a debug build only).
#[derive(Default)]
pub(crate) struct NameLog {
    #[allow(dead_code)] // read by the debug record only
    seen: RefCell<BTreeMap<(Want, IdClass), u64>>,
}

/// The drained counts (empty in a release build): (door, id class, count). Read by tests only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameOut {
    pub seen: Vec<(String, String, u64)>,
}

impl Elaborator<'_> {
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
    }

    /// Release: nothing is evaluated.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn name_seen<T>(&self, _w: Want, _u: &Use<'_>, _ans: &T) {}

    /// The counts, taken (a release build drains an empty record).
    pub(crate) fn name_drain(&self) -> NameOut {
        #[cfg(debug_assertions)]
        {
            let g = std::mem::take(&mut *self.name_uses.seen.borrow_mut());
            NameOut {
                seen: g
                    .into_iter()
                    .map(|((w, c), n)| (format!("{w:?}"), format!("{c:?}"), n))
                    .collect(),
            }
        }
        #[cfg(not(debug_assertions))]
        NameOut::default()
    }
}
