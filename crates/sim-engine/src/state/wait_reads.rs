//! What the design's `wait (expr)` conditions read that no net change reports.
//!
//! IEEE 1800-2017 9.4.3: the statements after a `wait` "shall remain blocked until that
//! condition becomes true". A pending condition is evaluated again when a sweep runs, and
//! a sweep used to run on a net change alone. A queue, a dynamic or associative array and
//! a string keep their content on the heap behind a handle net that does not move, and an
//! object's properties have no net at all, so a condition over them slept for good.
//!
//! The reads are derived here from the frozen IR, once, before the run:
//!
//! * a handle net a condition names joins `heap_wake_net`, so a content change of it is
//!   staged like one an `always_comb` reads (`SimState::note_dyn_change`);
//! * `object_waits` lets the writes of object properties raise `objects_moved`, which makes
//!   the next sweep ask the pending conditions although its changed set may be empty;
//! * what a called routine reads counts as read by the condition, except a string or array
//!   of its own frame. A condition whose calls read nets alone stays as it was. A call that
//!   involves an object may run an override the walk does not name, and an override can
//!   read `top.mem[i]`, so it watches every handle.
//!
//! A process whose condition was true at the sweep runs later in the batch, and one that ran
//! before it may have taken what it waited for (the element, the token, the bus); both
//! oracles then keep it waiting (`Scheduler::wait_went_false`). That holds for every
//! condition: a process woken from a `wait` asks its condition again at its turn when
//! something was written since the sweep (the change sequence moved), and a condition of
//! `heap_waits`, whose reads no net change stamps, is asked whatever ran.

use super::*;
use sim_ir::{Terminator, WaitCause};

impl SimState<'_> {
    /// Fill `heap_wake_net`, `object_waits` and `heap_waits` from every `wait (expr)` of
    /// the process bodies and of the routine arena. After `class_is_handle` and the frame
    /// routing (`frame_local`) are installed.
    pub(crate) fn install_wait_reads(&mut self) {
        let ir = self.ir;
        let bodies = ir.processes.iter().flat_map(|p| p.body.iter());
        for blk in bodies.chain(ir.blocks.iter()) {
            let Terminator::Wait {
                cond: WaitCause::Expr { expr },
                ..
            } = &blk.term
            else {
                continue;
            };
            let mut nets = self.collect_force_reads(*expr).0;
            let inner = crate::levelize::callee_exprs(ir, *expr);
            for &e in inner.iter().flatten() {
                nets.extend(self.collect_force_reads(e).0);
            }
            let is = |set: &[bool], n: u32| set.get(n as usize).copied().unwrap_or(false);
            let objects = inner.is_none() || nets.iter().any(|&n| is(&self.class_is_handle, n));
            nets.retain(|&n| is(&self.dyn_is_handle, n) && !is(&self.frame_local, n));
            if nets.is_empty() && !objects {
                continue;
            }
            self.heap_waits.insert(*expr);
            self.object_waits |= objects;
            if objects && inner.is_none_or(|e| !e.is_empty()) {
                self.heap_wake_net.fill(true);
            }
            for n in nets {
                self.heap_wake_net[n as usize] = true;
            }
        }
    }

    /// What a sweep that wakes the process waiting on `expr` records for its turn: the
    /// change sequence of the moment, or `u64::MAX` when the condition reads what no net
    /// change stamps (`heap_waits`), which is asked again whatever ran.
    #[inline(always)]
    pub(crate) fn wait_wake_stamp(&self, expr: u32) -> u64 {
        if !self.heap_waits.is_empty() && self.heap_waits.contains(&expr) {
            u64::MAX
        } else {
            self.change_seq.get()
        }
    }

    /// A property of an object took another value: the next sweep asks the pending
    /// `wait` conditions. The caller asks `object_waits` before it pays for the compare.
    #[inline]
    pub(crate) fn note_object_change(&self) {
        self.objects_moved.set(true);
    }
}
