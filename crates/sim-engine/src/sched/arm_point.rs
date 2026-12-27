//! Where a wait begins, and which events come after it (IEEE 1800-2017 §9.4.2: an event
//! control waits for an event that comes after it).
//!
//! Every change and every edge of a net is stamped with the run's change sequence
//! (`SimState::change_seq`), a wait is stamped with the sequence it begins at
//! ([`Scheduler::arm_point`]; an `always` that returns to its event control after it suspended:
//! [`Scheduler::return_point`]), and it takes a later event only ([`After`]).
//!
//! The exception is a *tied* edge: one made earlier in the running batch by a body whose order
//! against the waiting one nothing fixes ([`Scheduler::tied`]). vita ran the writer first, the
//! reference simulators may not have, so such a wait begins at the start of the batch and takes
//! the edge. A wait for any change (`@(q)`) does not take a tied change yet.
//!
//! A net that only copies another (a port, `assign w = s;`) moves in the settle after the
//! batch, later than waits that begin after its source moved. Its event is as old as the one of
//! its source ([`After::began`]).
//!
//! Both kernels ask here, each with its own store's record of the moves ([`Moves`]).
use super::*;

/// What a slice (a body's run from one wake to its next wait) has in common with the
/// others of its batch: [`Scheduler::tied`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slice {
    /// The wake group that began it, or that began the slice it has kept step with since.
    pub cohort: u64,
    /// Did a delay that ended begin it, and not an event?
    pub delayed: bool,
}

impl Slice {
    /// A slice that an event of wake group `cohort` began.
    pub(crate) fn fresh(cohort: u64) -> Slice {
        Slice {
            cohort,
            delayed: false,
        }
    }

    /// Is the place of this slice in its time step the same here as in the oracles? Behind an
    /// event it need not be ([`late_cohort`]).
    fn placed(&self) -> bool {
        self.cohort == COHORT_START || self.delayed
    }
}

/// Cohort flag: in step since the start of the simulation.
const COHORT_START: u64 = 1 << 63;
/// Cohort flag: a mix (`delayed_cohort`), no scheduling number.
const COHORT_DELAYED: u64 = 1 << 62;

/// The cohort of a body that comes back from a delay it scheduled in cohort `c`, in
/// the batch of wake group `batch`. Two bodies get the same one if they were in one
/// cohort and scheduled in one batch; two that were not would need a collision of 62
/// mixed bits. The delays need not be equal: bodies that resume at different times
/// never look at each other's writes in one batch.
fn delayed_cohort(c: u64, batch: u64) -> u64 {
    let mix = (c ^ batch.rotate_left(32)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (mix >> 2) | COHORT_DELAYED | (c & COHORT_START)
}

/// The cohort of a body that comes back from a delay it scheduled in time step `now`, in a
/// slice that an event began. It is one for all of them: how many events lead from the start
/// of the step to a body is not the same number here as in the oracles.
fn late_cohort(now: u64) -> u64 {
    (now.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 2) | COHORT_DELAYED
}

/// The author of a change that no body made: a continuous assign or a nonblocking update.
const NO_BODY: u32 = u32::MAX;

/// A net's last edge of each kind (posedge, negedge, any change of bit 0).
#[derive(Clone, Copy)]
pub(crate) struct Edges {
    /// Its change sequence.
    at: [u64; 3],
    /// The change sequence of the last one that another author made.
    other: [u64; 3],
    /// Its author, an activity id or `NO_BODY`.
    by: [u32; 3],
}

impl Edges {
    pub(crate) const NONE: Edges = Edges {
        at: [0; 3],
        other: [0; 3],
        by: [NO_BODY; 3],
    };

    /// Record the transition `mask` (`edge_mask`) that landed at change sequence `seq`,
    /// made by `author`.
    #[inline]
    pub(crate) fn stamp(&mut self, mask: u8, seq: u64, author: u32) {
        for k in 0..3 {
            if mask & (1 << k) != 0 {
                if self.by[k] != author {
                    self.other[k] = self.at[k];
                    self.by[k] = author;
                }
                self.at[k] = seq;
            }
        }
    }
}

/// The slot of `kind` in [`Edges`]: its bit in an `edge_mask`.
#[inline]
fn edge_slot(kind: EdgeKind) -> usize {
    match kind {
        EdgeKind::Posedge => 0,
        EdgeKind::Negedge => 1,
        EdgeKind::AnyEdge => 2,
    }
}

/// A store's record of how its nets moved: `last_edges`, `last_change_seq`,
/// `last_change_other` and `last_blocking_writer` of `SimState` or `DirtyChannel`.
#[derive(Clone, Copy)]
pub(crate) struct Moves<'a> {
    pub edges: &'a [Edges],
    /// The nets whose `edges` are kept (`SimState::edge_dated`).
    #[cfg(debug_assertions)]
    pub edge_dated: &'a [bool],
    pub change_seq: &'a [u64],
    pub change_other: &'a [u64],
    pub change_by: &'a [u32],
}

impl Scheduler<'_, '_> {
    /// A batch is taken: a new wake group, and where the change sequence stands. `true`: the last
    /// batch stamped a wait [`BY_SOURCE`], and the caller, who has the waits, restamps those with
    /// `batch_start` ([`settle_by_source`]): by now their copies have moved.
    #[must_use]
    pub(crate) fn begin_batch(&mut self) -> bool {
        self.refresh_wake_seq();
        self.batch_start = self.st.change_seq.get();
        self.by_source_armed.take()
    }

    /// The scheduling number the time-0 seeds share (`start_seq`).
    pub(crate) fn take_start_seq(&mut self) -> u64 {
        self.start_seq = self.take_seq();
        self.start_seq
    }

    /// The body queued as `Ready { proc, seq, .. }` starts its slice.
    #[inline]
    pub(crate) fn begin_slice(&mut self, proc: u32, seq: u64) {
        // `.get_mut`: the tier-3 body differential has no activity arena.
        let Some(a) = self.activities.get_mut(proc as usize) else {
            return;
        };
        let own = if seq == self.start_seq {
            COHORT_START
        } else {
            wake_order::group(seq)
        };
        match a.next_slice.take() {
            Some(handed_on) => a.slice = handed_on,
            // `Slice::fresh(own)`, field by field: every wake of an `always` comes here.
            None => {
                a.slice.cohort = own;
                a.slice.delayed = false;
            }
        }
    }

    /// The running body `proc` schedules its own resume (`#d`, `#0`).
    #[inline]
    pub(crate) fn hand_on_delay(&mut self, proc: u32) {
        if let Some(a) = self.activities.get_mut(proc as usize) {
            a.next_slice = Some(Slice {
                cohort: if a.slice.placed() {
                    delayed_cohort(a.slice.cohort, self.wake_seq)
                } else {
                    late_cohort(self.st.now)
                },
                delayed: true,
            });
        }
    }

    /// Is the running slice of `proc` tied to the running or last one of `author`: did one event
    /// begin both, so that nothing says which runs first (IEEE 1800-2017 §4.7)?
    ///
    /// vita runs such bodies in declaration order inside a class ([`wake_order`]):
    /// `initial begin @(posedge clk); req = 1; end` before `initial begin @(posedge clk);
    /// @(posedge req); .. end`. The write comes before a wait that iverilog or verilator has
    /// begun by then: the two run such bodies in opposite orders.
    ///
    /// Not tied, because the oracles were seen to run them in the order vita does:
    /// * two bodies in step since time 0, in one scope: declaration order (across scopes
    ///   the oracles differ from it);
    /// * bodies that different events began, or delays that different batches scheduled
    ///   ([`late_cohort`] has the exception).
    ///
    /// Asked of processes only: a design with a `fork` has one class.
    fn tied(&self, proc: u32, author: u32) -> bool {
        let (Some(w), Some(a)) = (
            self.activities.get(author as usize),
            self.activities.get(proc as usize),
        ) else {
            return false; // `NO_BODY`
        };
        if author == proc || w.slice.cohort != a.slice.cohort {
            return false;
        }
        if a.slice.cohort & COHORT_START != 0 {
            let scope = |t: u32| self.st.proc_scopes.get(t as usize);
            return scope(a.template).is_none_or(|s| Some(s) != scope(w.template));
        }
        true
    }

    /// Where a wait of the running activity `proc` on `cause` begins. The one answer
    /// for both kernels; `m` is the caller's store.
    ///
    /// In a design of one class ([`wake_order`]) a wait for an edge has no beginning: it takes one
    /// that a body made earlier in the running batch, whoever that was.
    #[inline]
    pub(crate) fn arm_point(&self, proc: u32, cause: &WaitCause, m: Moves<'_>) -> u64 {
        if !self.has_classes {
            return self.untested(matches!(cause, WaitCause::Edge { .. }));
        }
        match cause {
            WaitCause::Edge { net, kind } => {
                self.edge_point(self.takes_past_edge(proc, *net, *kind, m))
            }
            WaitCause::Level { nets } => self.level_point(proc, nets.iter().copied(), m),
            _ => self.st.change_seq.get(),
        }
    }

    /// Where the event control of an `always` begins to wait again whose body suspended.
    pub(crate) fn return_point(&self, proc: u32, sens: &Sensitivity, m: Moves<'_>) -> u64 {
        if !self.has_classes {
            return self.untested(sens.kind == SensKind::Edge);
        }
        match sens.kind {
            SensKind::Edge => {
                let takes = |et: &EdgeTerm| self.takes_past_edge(proc, et.net, et.kind, m);
                self.edge_point(sens.edges.iter().any(takes))
            }
            SensKind::Comb | SensKind::Latch | SensKind::Level => {
                self.level_point(proc, sens.edges.iter().map(|e| e.net), m)
            }
            SensKind::Initial => self.st.change_seq.get(),
        }
    }

    #[inline]
    fn untested(&self, edge: bool) -> u64 {
        match edge {
            true => 0,
            false => self.st.change_seq.get(),
        }
    }

    #[inline]
    fn edge_point(&self, takes_past_edge: bool) -> u64 {
        if takes_past_edge {
            self.batch_start
        } else {
            self.st.change_seq.get()
        }
    }

    /// Did a body tied to the running one make an edge of `kind` on `net`, or on a net
    /// it follows, in this batch? If two authors made one in it, the older counts as tied.
    #[inline]
    fn takes_past_edge(&self, proc: u32, net: u32, kind: EdgeKind, m: Moves<'_>) -> bool {
        let k = edge_slot(kind);
        let mut at = Some(net);
        while let Some(n) = at {
            let e = &m.edges[n as usize];
            if e.at[k] > self.batch_start
                && (e.other[k] > self.batch_start || self.tied(proc, e.by[k]))
            {
                return true;
            }
            at = self.arm_copies.edge_source(n);
        }
        false
    }

    /// A wait for any change of `nets` begins now, also beside a tied writer of one. If the source
    /// of a copy among them moved in this batch, and no body tied to the running one moved any of
    /// them, the point is flagged [`BY_SOURCE`].
    fn level_point(&self, proc: u32, nets: impl Iterator<Item = u32>, m: Moves<'_>) -> u64 {
        let now = self.st.change_seq.get();
        let mut behind = false;
        for net in nets {
            let mut at = Some(net);
            while let Some(n) = at {
                let i = n as usize;
                let moved = m.change_seq[i];
                if moved > self.batch_start {
                    if m.change_other[i] > self.batch_start || self.tied(proc, m.change_by[i]) {
                        return now;
                    }
                    behind |= n != net;
                }
                at = self.arm_copies.source(n);
            }
        }
        if !behind {
            return now;
        }
        self.by_source_armed.set(true);
        now | BY_SOURCE
    }

    /// The question of the sweeps, over the caller's store.
    pub(crate) fn after<'a>(&'a self, moves: Moves<'a>) -> After<'a> {
        After {
            moves,
            copies: &self.arm_copies,
            batch_start: self.batch_start,
        }
    }
}

/// Flag of a level wait's arm point, for the sweeps of the batch it was made in: ask of a
/// copy when its source moved, not when it did ([`After::change`]).
const BY_SOURCE: u64 = 1 << 63;

/// Restamp the flagged waits among `arms` with the change sequence `now`
/// ([`Scheduler::begin_batch`]).
pub(crate) fn settle_by_source<'w>(arms: impl Iterator<Item = &'w mut u64>, now: u64) {
    for arm in arms {
        if *arm & BY_SOURCE != 0 {
            *arm = now;
        }
    }
}

/// The sweeps' question: did a net move after a wait on it began?
#[derive(Clone, Copy)]
pub(crate) struct After<'a> {
    pub moves: Moves<'a>,
    pub copies: &'a crate::alias::ArmCopies,
    pub batch_start: u64,
}

impl After<'_> {
    /// Did an edge of `kind` land on `net` after `arm`? The first test only spares the walk.
    #[inline]
    pub(crate) fn edge(&self, net: u32, kind: EdgeKind, arm: u64) -> bool {
        #[cfg(debug_assertions)]
        assert!(
            self.moves.edge_dated[net as usize],
            "a wait on an edge of net {net}, whose edges `dated_edge_nets` leaves out"
        );
        let k = edge_slot(kind);
        let last = |n: u32| {
            let e = &self.moves.edges[n as usize];
            (e.at[k], e.by[k])
        };
        last(net).0 > arm && self.began(net, last, |n| self.copies.edge_source(n)) > arm
    }

    /// Did `net` change after `arm`? Not if only its source did: another word of an array.
    #[inline]
    pub(crate) fn change(&self, net: u32, arm: u64) -> bool {
        // No sequence is above a flagged arm.
        self.moves.change_seq[net as usize] > arm
            || (arm & BY_SOURCE != 0 && self.change_by_source(net, arm & !BY_SOURCE))
    }

    #[cold]
    #[inline(never)]
    fn change_by_source(&self, net: u32, arm: u64) -> bool {
        let m = &self.moves;
        let last = |n: u32| (m.change_seq[n as usize], m.change_by[n as usize]);
        last(net).0 > arm && self.began(net, last, |n| self.copies.source(n)) > arm
    }

    /// When the move began that reached `net` last: a copy's move is as old as the one its
    /// source made in this batch. `last` gives a net's last move and its author (a body that
    /// moved the copy itself, by a `force`, is its author), `source` the net it follows.
    #[inline]
    fn began(
        &self,
        net: u32,
        last: impl Fn(u32) -> (u64, u32),
        source: impl Fn(u32) -> Option<u32>,
    ) -> u64 {
        let (mut at, mut by) = last(net);
        let mut n = net;
        while by == NO_BODY {
            let Some(src) = source(n) else {
                break;
            };
            let from = last(src);
            if from.0 <= self.batch_start {
                break;
            }
            (at, by) = from;
            n = src;
        }
        at
    }
}
