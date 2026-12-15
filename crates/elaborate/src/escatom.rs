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

/// Per-question (asked, compared) counts and read sets, as `DualLog` keeps them.
type SeenMap = BTreeMap<DualQ, (u32, u32)>;
type ReadMap = BTreeMap<DualQ, ReadSet>;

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
    /// §5.2 Q-SCOPEBIND B1a: one question per shadow site class (`Bnn` = PLAN-B1 section 4's asker
    /// `ann`). `B04Redeclares` compares the record's DECL answer ; every other one is a GUARD (the
    /// record says whether the asker's flat test of the spelling is the lexical one on its value ;
    /// compared = it is).
    B01Hoist,
    B01RetVar,
    B02Callee,
    B02Inout,
    B03Inout,
    B03Hoist,
    B03Mdrv,
    B04Redeclares,
    B05Inout,
    B05Da,
    B06InoutCopy,
    B07Defer,
    B08RetSel,
    B10DynRo,
    B11FrameSet,
    B13Reduce,
    B14WritesOut,
    B15PkgFunc,
    B16PkgTask,
    B17Module,
    B19Vif,
}

impl DualQ {
    /// §5.2 Q-SCOPEBIND B1a: B1's questions drain into `Sidecars::bind_dual`, the others into
    /// `escatom_dual`.
    pub fn is_bind(self) -> bool {
        match self {
            DualQ::WalkStep
            | DualQ::WalkAbove
            | DualQ::GenCur
            | DualQ::GenWalk
            | DualQ::RtnPkg
            | DualQ::RtnIsPkg
            | DualQ::RtnIsGen
            | DualQ::RtnBare
            | DualQ::IndexedSingleton
            | DualQ::FuncSegment => false,
            DualQ::B01Hoist
            | DualQ::B01RetVar
            | DualQ::B02Callee
            | DualQ::B02Inout
            | DualQ::B03Inout
            | DualQ::B03Hoist
            | DualQ::B03Mdrv
            | DualQ::B04Redeclares
            | DualQ::B05Inout
            | DualQ::B05Da
            | DualQ::B06InoutCopy
            | DualQ::B07Defer
            | DualQ::B08RetSel
            | DualQ::B10DynRo
            | DualQ::B11FrameSet
            | DualQ::B13Reduce
            | DualQ::B14WritesOut
            | DualQ::B15PkgFunc
            | DualQ::B16PkgTask
            | DualQ::B17Module
            | DualQ::B19Vif => true,
        }
    }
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
    /// §5.2 Q-NETBIND U1: the scope object records (every profile ; `escatom_dual` only).
    pub obj: ObjOut,
}

/// §5.2 Q-NETBIND U1: the object records at the drain, as plain data. `objs`: the object count
/// (scope and label objects, the root included) ; `multi`: each scope text held by more than one
/// object, with the count ; `labels`: each label object's text (parent text + name) and index set
/// (empty: a 0-trip loop) ; `defs`: each instance object's text and definition name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjOut {
    pub objs: u32,
    pub multi: Vec<(String, u32)>,
    pub labels: Vec<(String, Vec<i64>)>,
    pub defs: Vec<(String, String)>,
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

    /// The log of one side, taken (`bind`: §5.2 Q-SCOPEBIND B1's questions, else Q-ESCATOM's ;
    /// every profile: a release build drains an empty log).
    pub(crate) fn dual_drain(&self, bind: bool) -> DualOut {
        let (rows, keep): (Vec<DualRow>, Vec<DualRow>) =
            std::mem::take(&mut *self.dual.rows.borrow_mut())
                .into_iter()
                .partition(|r| r.q.is_bind() == bind);
        *self.dual.rows.borrow_mut() = keep;
        let (counts, keep): (SeenMap, SeenMap) = std::mem::take(&mut *self.dual.seen.borrow_mut())
            .into_iter()
            .partition(|(q, _)| q.is_bind() == bind);
        *self.dual.seen.borrow_mut() = keep;
        let (mut per_q, keep): (ReadMap, ReadMap) =
            std::mem::take(&mut *self.dual.reads.borrow_mut())
                .into_iter()
                .partition(|(q, _)| q.is_bind() == bind);
        *self.dual.reads.borrow_mut() = keep;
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
            obj: if bind {
                ObjOut::default()
            } else {
                crate::lexscope::scope_out(self.lex.obj_out())
            },
        }
    }
}
