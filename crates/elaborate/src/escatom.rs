//! §5.2 Q-ESCATOM EA1: the dual — where a typed record (a scope segment's, a routine entry's) and
//! PRE's text answer to one name question disagree. Every funnel returns PRE's value in every
//! profile ; in a debug build it also hands this module the record answer, and a disagreement is a
//! row of the in-memory log, drained into `Sidecars::escatom_dual` (read by
//! `crates/cli/tests/escatom_dual.rs` only). Nothing is printed, no env var or file is read.
//! The two `dual_seen` bodies below are the unit's only profile switch ; lexscope holds none.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::lexscope::ReadSet;
use crate::Elaborator;

/// The question a funnel asks, one per hook-site class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DualQ {
    WalkStep,
    WalkAbove,
    GenCur,
    GenWalk,
    RtnPkg,
    RtnIsPkg,
    RtnIsGen,
    RtnBare,
    IndexedSingleton,
    FuncSegment,
}

/// One disagreement: the question it was asked under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualRow {
    pub q: DualQ,
}

/// E-SEEN: how often one question was put to the dual — `asked` (every hook call), `compared` (the
/// record answered, so PRE's answer was compared with it) — and `tw_late`, how many of the nodes /
/// routine entries whose record this question's answers used are marked ambiguous at the drain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualSeen {
    pub q: DualQ,
    pub asked: u32,
    pub compared: u32,
    pub tw_late: u32,
}

/// The drained log: the rows, the per-question counts (`seen`, ordered by question), how many
/// nodes / routine entries whose record an answer used are marked ambiguous at the drain
/// (`tw_late`, over every question), and the ambiguity counters (scope nodes, routine entries).
/// `rows`, `seen` and `tw_late` are filled in a debug build only ; the two counters are the
/// records' own (written by the interner and the birth door in every profile).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DualOut {
    pub rows: Vec<DualRow>,
    pub seen: Vec<DualSeen>,
    pub tw_late: u32,
    pub ambig_scopes: u32,
    pub ambig_rtns: u32,
}

/// The log an elaboration keeps (filled in a debug build only): the divergence rows, the per-question
/// (asked, compared) counts, and per question ONE deduplicated set of the nodes / routine entries
/// whose record an answer used (not one set per comparison: a debug run of a big design would grow
/// without bound).
#[derive(Default)]
pub(crate) struct DualLog {
    rows: RefCell<Vec<DualRow>>,
    seen: RefCell<BTreeMap<DualQ, (u32, u32)>>,
    reads: RefCell<BTreeMap<DualQ, ReadSet>>,
}

impl Elaborator<'_> {
    /// The hook: `pre` is PRE's answer, `rec` the record answer (`None`: no record, no node, or
    /// ambiguous — no row, and its read set is dropped). A row is logged when both answer and
    /// differ.
    #[cfg(debug_assertions)]
    pub(crate) fn dual_seen<T: PartialEq>(
        &self,
        q: DualQ,
        pre: impl FnOnce() -> T,
        rec: impl FnOnce(&mut ReadSet) -> Option<T>,
    ) {
        let mut r = ReadSet::default();
        let ans = rec(&mut r);
        let mut seen = self.dual.seen.borrow_mut();
        let n = seen.entry(q).or_default();
        n.0 += 1;
        if let Some(x) = ans {
            n.1 += 1;
            if pre() != x {
                self.dual.rows.borrow_mut().push(DualRow { q });
            }
            self.dual.reads.borrow_mut().entry(q).or_default().merge(r);
        }
    }

    /// Release: nothing is evaluated.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn dual_seen<T: PartialEq>(
        &self,
        _q: DualQ,
        _pre: impl FnOnce() -> T,
        _rec: impl FnOnce(&mut ReadSet) -> Option<T>,
    ) {
    }

    /// The log, taken (every profile: a release build drains an empty log).
    pub(crate) fn dual_drain(&self) -> DualOut {
        let rows = std::mem::take(&mut *self.dual.rows.borrow_mut());
        let counts = std::mem::take(&mut *self.dual.seen.borrow_mut());
        let mut per_q = std::mem::take(&mut *self.dual.reads.borrow_mut());
        let mut all = ReadSet::default();
        let mut seen = Vec::with_capacity(counts.len());
        for (q, (asked, compared)) in counts {
            let mut tw_late = 0;
            if let Some(r) = per_q.remove(&q) {
                tw_late = crate::lexscope::scope_out(self.ambig_counts(&r)).0;
                all.merge(r);
            }
            seen.push(DualSeen {
                q,
                asked,
                compared,
                tw_late,
            });
        }
        let (tw_late, ambig_scopes, ambig_rtns) =
            crate::lexscope::scope_out(self.ambig_counts(&all));
        DualOut {
            rows,
            seen,
            tw_late,
            ambig_scopes,
            ambig_rtns,
        }
    }
}
