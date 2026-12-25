//! Per-activity frame WINDOW and dyn-array PARK/UNPARK — split out of `exec/process.rs`
//! (mechanical move; module-size policy). These four run at the two points an activity
//! suspends and resumes, and the entry guard is their fail-closed backstop.

use super::*;

use crate::sched::FrameRec;

/// Execute activity `pi` starting at body block `start`. `pi` is a runtime
/// ACTIVITY id (index into `Scheduler::activities`), NOT a declaration index —
/// the body/sensitivity are resolved through `activities[pi].template`.
/// Round-14 V3/V4 Phase 3: pop this activity's live AUTOMATIC frame windows off the
/// SHARED `frame_stack` into their `FrameRec`s before the activity suspends — so an
/// interleaving activity's frame calls can't corrupt them (a `frame_slot_read` always
/// reads `frame_stack.last()`, which must be THIS activity's window only while it runs).
/// Popped TOP-first (reverse call order), matching `enter_task_frame`'s push order.
pub(crate) fn stash_frame_windows(sched: &mut Scheduler, pi: u32) {
    stash_windows_in(sched.st, &mut sched.activities[pi as usize].call_stack);
}

/// A3-ii-b EXTRACTION — the same operation over a call stack the CALLER owns.
///
/// Threading the stack rather than the activity id is what lets both executors
/// share ONE spelling of the stash — and this is the operation that must not
/// have two, because a wrong pop order does not fail loudly. It leaves the
/// interleaving activity reading another frame's window, i.e. a wrong value at
/// exit 0.
///
/// ⚠️ A3-ii-b's stated REASON for the parameter has expired, and only the
/// parameter survived it. It said tier-3 "has no `Scheduler::activities`: the S0
/// gate refuses forks, so its activities are 1:1 with processes and its run loop
/// keeps the stack itself". A4-a gave tier-3 activities and A4-b moved its
/// parked stacks into `activities[act].call_stack` — the same place the engine
/// keeps them, because `exec_fork_into` reads it to spawn a fork-in-frame's
/// arms. The borrowed-slice form is still the right one: tier-3's walk holds its
/// stack in a LOCAL while it runs and only hands it over at a suspension, so
/// there is a window in which the arena's copy is legitimately empty.
///
/// The dynamic arrays leave in the same pass. They live in a heap slot per NET, and a frame's
/// `dyn_stash` holds what its slots held when it was entered ; swapping the two, top frame
/// first, undoes the entries one by one. So while an activity waits the heap holds nothing of
/// any of its frames, and a second activation of any of their tasks finds the slots as the
/// first one did. The swap back, bottom frame first, enters them again. Undoing the top frame
/// alone was wrong for a chain `a` -> `b` (the arrays of `a` were in the heap while `b`
/// waited), and leaving a forked frame's arrays there for its arms was wrong for a second
/// activation: the arms bring them themselves, by the stash they share with the parent
/// (`DynStash::Shared`).
pub(crate) fn stash_windows_in(st: &crate::SimState<'_>, frames: &mut [FrameRec]) {
    if frames.is_empty() {
        return;
    }
    let mut stack = st.frame_stack.borrow_mut();
    for f in frames.iter_mut().rev() {
        if st.func_has_auto[f.callee as usize] {
            f.window = Some(stack.pop().expect("frame window to stash"));
        }
        f.suspended = true;
        st.frame_dyn_swap(&mut f.dyn_stash);
    }
    drop(stack);
    // `%m` and the depth guard ask about the activity that runs, so a waiting one's entries
    // go with its windows.
    st.leave_frame_scopes(frames.len());
}

/// The inverse of [`stash_frame_windows`]: push the stashed windows back onto
/// `frame_stack` in call order (bottom `FrameRec` first) so this activity's live frame
/// context is on top again before it resumes executing the frame CFG.
pub(crate) fn restore_frame_windows(sched: &mut Scheduler, pi: u32) {
    restore_windows_in(sched.st, &mut sched.activities[pi as usize].call_stack);
}

/// [`stash_windows_in`]'s inverse, on the same borrowed stack.
pub(crate) fn restore_windows_in(st: &crate::SimState<'_>, frames: &mut [FrameRec]) {
    let mut stack = st.frame_stack.borrow_mut();
    let mut scopes = st.frame_scope.borrow_mut();
    let below = scopes.len();
    // Tolerant: a frame that is live is skipped, so a spurious call during normal in-frame
    // execution is a no-op. A fork arm is spawned suspended, so its first run names its task.
    for f in frames.iter_mut().filter(|f| f.suspended) {
        f.suspended = false;
        if let Some(w) = f.window.take() {
            stack.push(w);
        }
        scopes.push(f.callee);
        st.frame_dyn_swap(&mut f.dyn_stash);
    }
    let entered = (scopes.len() - below) as u32;
    st.call_depth.set(st.call_depth.get() + entered);
}

/// Take the frames of an activity that ended the run in the middle of its body (`$finish`,
/// `$stop`, a fatal) off the shared state for good, top frame first.
///
/// After a `$finish` the other activities run on to the end of the time step, and the `final`
/// blocks run after any of the three: they must find the arrays, windows, `%m` scopes and depth
/// count as after a suspension. This activity does not resume, so nothing is kept: its share of a
/// stash or window that its fork parent or arms still use is released, as an arm's is at its end.
pub(crate) fn end_frame_windows(sched: &mut Scheduler, pi: u32) {
    // After a `fork .. join_none` the frames are still off when the step budget runs out.
    restore_frame_windows(sched, pi);
    while let Some(f) = sched.activities[pi as usize].call_stack.pop() {
        sched.st.exit_arm_frame(f.callee, f.dyn_stash);
    }
}

/// T1-9: may this SUSPENDABLE frame entry proceed on the per-activation dyn stash?
///
/// The stash makes a net-keyed frame-local dyn array per-activation by taking the outer
/// contents at entry and putting them back at exit — sound exactly when the `[enter, exit]`
/// intervals NEST. An empty or all-`None` stash means no outer activation held the slot,
/// so there is nothing to nest inside and the entry is always fine.
///
/// An occupied slot belongs to an activation on this activity's own call stack: recursion, or
/// the activation a fork arm runs in. Both end after the one that enters. A waiting activity
/// holds no slot ([`stash_windows_in`]), so nothing else can be found here.
///
/// This therefore guards an INVARIANT, not a capability, and is kept fail-closed rather than
/// asserted: if a future change breaks the parking, a wrong array is a silent-wrong and this
/// is the one place that can still catch it.
pub(crate) fn frame_dyn_park_invariant_ok(
    sched: &Scheduler,
    pi: u32,
    callee: u32,
    stash: &[(u32, Option<crate::state::DynObj>)],
) -> bool {
    if !stash.iter().any(|(_, o)| o.is_some()) {
        return true;
    }
    sched.activities[pi as usize]
        .call_stack
        .iter()
        .any(|f| f.callee == callee)
}
