//! S1d-4c-2c (doc-21 §5 S1d-4) — **the tier-3 run loop.**
//!
//! The first time this backend runs a DESIGN. Everything before it produced a
//! part and a differential for that part: the arena (S1a/b/c), the changed set
//! (S1d-2), the wake decision (S1d-3), the statement kernel (4a/4b), the NBA
//! drain (4c-1), re-arming (4c-2a), the body walk (4c-2b). This is the loop that
//! calls them in the order IEEE 1364-2005 §5 prescribes, and it is what makes
//! the earlier pieces observable end-to-end: until now `k_rearm` wrote a table
//! nothing read and `k_schedule_nba_at` filed updates nothing drained.
//!
//! ## Where the slice boundary came from — measurement, not tidiness
//!
//! The plan called this slice "region queues + delta loop + in-body waiters +
//! `busy` + `flush_postponed`". Measuring the corpus first moved the line:
//!
//! - **0 of 72 designs have every process suspend-free.** A whole-timestep
//!   differential without SOME suspension model therefore has zero corpus
//!   coverage — it could only ever run against designs written for it, which is
//!   the exact shape of gate the last four slices kept finding holes in.
//! - **All 138 suspending terminators in the corpus are `Delay`, in
//!   `DelayRegion::Active`.** `Wait{Edge|Level|Expr}`, `Fork` and `Call`: zero.
//!
//! So the unit with an oracle is *the loop plus `Delay`*, and the in-body waiter
//! model — which has no corpus coverage at all — is the slice after. Splitting
//! it the other way (loop first, suspension later) would have produced a gate
//! that could not run a single corpus design.
//!
//! ⚠️ **What the accepted class covers, re-measured after S1d-4d-4.** All four
//! of this repo's `examples/*.sv` and `bench/picorv32` RUN natively and match
//! the VM byte for byte, stdout and VCD alike, and every continuous-assign
//! family runs: zero-delay (4d-1), delayed/inertial (4d-3), multi-driven and
//! `wand`/`wor` (4d-4 — the scheduler's `md_groups` with the shared
//! `resolve_md_group` fold). S3a added `bench/keccak`'s two SUBROUTINE variants
//! (`keccak_f`, `keccak_f_arr`), whose functions are store-independent. Still
//! refused: `$monitor`/`$strobe`, `$dumpall`/`$dumpon`, `final`, `fork`/`wait
//! fork`, and the frames outside S3a's subset — tasks, a body that names a
//! module net, a call in a system-task argument or in a delayed assign
//! (`native::frames` names each in its own words).

use crate::sched::wake_order;
use sim_ir::SimIr;

use crate::exec::{Kernel, Step};
use crate::native::body::{body_is_walkable, run_body};
use crate::native::kernel::{push_sorted_native, rejoin_sorted_native, NativeKernel, NativeReady};
use crate::sched::FinishReason;

/// Run one process body — the ONE place tier-3 chooses between its two executors.
///
/// **S3 slice 1.** `run_body` walks `SimIr` and re-decides, on every execution,
/// what each statement is (`compute_effect`), what its lvalue's offsets are, and
/// which `wprog` its RHS wants. `crate::backend::vm_exec` runs a `CompiledBody`,
/// where all three are decided once per template — and it is also cranelift's
/// input (`jit::compile_body` takes a `&CompiledBody`), which is why this is S3's
/// first step and not a detour around it.
///
/// The two executors are not two SEMANTICS: `vm_exec` calls the same `Kernel`
/// methods in the same order that `compute_effect`/`apply_effect` do, and
/// `compile_body`'s doc pins that correspondence. What this slice had to add to
/// `vm_exec` was the STATEMENT BOUNDARY — `k_call_fatal` and `k_drain_diags`,
/// which the walk performs and the op stream had no marker for (see
/// `Op::ends_statement`).
///
/// Both call sites go through here so the choice cannot differ between the t0
/// initializers and the region loop.
/// The entry block of a `CompiledBody` is index 0 — `compile_body` emits blocks
/// in body order and `vm_exec` starts at whatever `bb` its caller passes, which
/// for a fresh activation is the process body's first block.
#[cfg(feature = "jit")]
fn bb_is_entry(bb: u32) -> bool {
    bb == 0
}

fn dispatch_body(k: &mut NativeKernel, ir: &SimIr, act: u32, tmpl: u32, block: u32) -> Step {
    // ── A4-d: THE CHOKE, and it is `Scheduler::run_body`'s, line for line ──
    //
    // `disable fork` (IEEE §9.6.3) does not unschedule anything. It marks every
    // active descendant of the calling process DEAD and lets their already-filed
    // resume entries — slot queues, waiters, the delay wheel — arrive and be
    // dropped HERE. That is why the kill needs no queue surgery, and why this
    // one test is the whole of the runtime cost.
    if k.sched.activities.get(act as usize).is_some_and(|a| a.dead) {
        return Step::Done;
    }
    // ⚠️ AND THE TWO LINES UNDER IT ARE NOT ABOUT `disable fork` AT ALL — they
    // are what makes `k_disable_fork` able to name the CALLER (`cur_aid` is the
    // root of its kill set), and tier-3 has been running without them.
    //
    // `cur_gen` travels with it because the pair keys §16.4 deferred reports
    // (`(marker_sid, cur_aid, cur_gen)`). Leaving both at 0 meant every deferred
    // report on this backend was filed under activity 0 — see
    // `cli::disable_fork_native::deferred_reports_are_keyed_by_the_running_activity`,
    // which measures the divergence that produced: two processes reaching the SAME
    // `assert #0` shared one key and one of the two `$error`s vanished at exit 0.
    if (act as usize) < k.sched.activities.len() {
        k.sched.set_cur_activity(act);
    }
    // ── R14 (ROADMAP §3 ⑭): per-process activation profile, tier-3's copy ──
    // `dispatch_body` is this backend's `Scheduler::run_body` — the same choke,
    // so the counter belongs in the same position, ABOVE the executor choice,
    // and it counts the same event (one activation). `tmpl` is already a
    // parameter here, so the untimed cost is one null test.
    let prof = k
        .sched
        .st
        .proc_prof
        .as_ref()
        .map(|p| p.timed.then(std::time::Instant::now));
    let step = dispatch_body_inner(k, ir, act, tmpl, block);
    if let Some(t0) = prof {
        let ns = t0.map_or(0, |t| t.elapsed().as_nanos() as u64);
        if let Some(p) = k.sched.st.proc_prof.as_mut() {
            p.bump_proc(tmpl as usize, ns);
        }
    }
    step
}

/// The executor choice itself — split out of [`dispatch_body`] so the R14
/// counter can wrap it without a second `return` site to keep in sync (this
/// function has three).
///
/// `inline(always)` so the split cannot cost a call: `dispatch_body` used to be
/// one body the optimiser could fold into its callers, and a hot-path split is
/// exactly the kind of change that quietly stops being folded. ⚠️ It was NOT the
/// source of this slice's measured +1.3% — adding the attribute changed nothing
/// (`settle_cont_assigns` records where the cost actually is). It stays because
/// the reason to keep the fold is structural, not because it bought anything.
#[inline(always)]
fn dispatch_body_inner(k: &mut NativeKernel, ir: &SimIr, act: u32, tmpl: u32, block: u32) -> Step {
    // ⚠️ A4: a CHILD activity always takes the walk. `vm_exec` carries one `proc`
    // and uses it for both roles the walk now keeps apart — the body it indexes
    // and the identity it schedules under — so a child running its parent's
    // compiled body would schedule as its parent. Compiled bodies are
    // suspend-free (`is_codegen_able`), so the only thing this costs a child is
    // the specialised evaluator, and the only thing it buys is that the id split
    // has ONE owner until `vm_exec` grows the same parameter.
    //
    // ⚠️ THE GUARD IS UNREACHABLE TODAY AND THAT WAS MEASURED, not argued. A
    // mutation to `if true` survived the whole suite; a `panic!` probe on
    // `act != tmpl && compiled_for(tmpl).is_some()` then took 0 hits across all
    // 5457 tests. The structural reason is `is_codegen_able`'s `_`-free
    // terminator match: the only two terminators that can make `act != tmpl` are
    // `Fork` (a child directly) and `Call` (a child inside a frame), and BOTH are
    // in its refusal set — so a body that can create a child activity is by
    // construction not compiled. It stays because that is a property of today's
    // codegen coverage, not of the id split, and because the failure mode if it
    // ever changes is silent: a child scheduling under its parent's identity.
    if act == tmpl {
        if let Some(body) = k.compiled_for(tmpl as usize) {
            // The per-process prologue (`$time`'s multiplier, `%m`'s scope). The walk
            // does it inside itself; `vm_exec` leaves it to the caller, exactly as
            // `Scheduler::vm_run_body` does.
            k.k_enter_body(tmpl);
            // ⚠️ COUNTED HERE, BEFORE the executor is chosen. The anti-vacuity
            // assertion in `s3_compiled_body_matches_the_walk_*` reads this to
            // say "a compiled body actually ran"; leaving the bump below the JIT
            // arm made those rows fail under `VITA_JIT=1` with "nothing compiled
            // — this row compared the walk with itself", which is the counter
            // being right about a question it was now being asked in the wrong
            // place. What it means is "this activation did NOT take the walk",
            // and that is true of both compiled executors.
            #[cfg(test)]
            crate::native::kernel::COMPILED_ACTIVATIONS.with(|c| c.set(c.get() + 1));
            // ⭐ D4: BODY-LEVEL MACHINE CODE, one boundary crossing per
            // activation instead of one per expression.
            //
            // The compiler and the per-template cache are the SCHEDULER's — the
            // same ones tier-2 uses — because a compiled body is a function of
            // the `CompiledBody` and nothing else, and `run_body_jit` takes
            // `&mut dyn Kernel`, so it runs over THIS kernel's methods (the flat
            // store, the leased scratch, the arena) rather than the engine's.
            // That genericity was already in the module; what was missing was a
            // second caller (ROADMAP §5.1-be).
            //
            // ⚠️ Entry block only. `run_body_jit` has no `block` parameter — a
            // compiled body is suspend-free by `is_codegen_able`, so it runs
            // from its entry to completion and is never re-entered in the
            // middle. Tier-2's caller relies on the same fact without saying so;
            // this one says it and refuses rather than relying on it.
            #[cfg(feature = "jit")]
            if bb_is_entry(block) {
                if let Some(f) = k.sched.jit_body_for(tmpl as usize, &body) {
                    let b = std::rc::Rc::clone(&body);
                    return crate::jit::run_body_jit(f, k, &b, tmpl);
                }
            }
            // Lease the register files. `mem::take` yields OWNED buffers, so they
            // no longer borrow `k` and cannot alias the `&mut` kernel `vm_exec`
            // needs.
            let mut regs = std::mem::take(&mut k.vm_regs);
            regs.clear();
            regs.resize(body.nregs as usize, None);
            let mut offs = std::mem::take(&mut k.vm_offs);
            offs.clear();
            offs.resize(body.noffs as usize, None);
            let step = crate::backend::vm_exec(k, &body, tmpl, block, &mut regs, &mut offs);
            regs.clear();
            k.vm_regs = regs;
            offs.clear();
            k.vm_offs = offs;
            return step;
        }
    }
    run_body(k, ir, act, tmpl, block)
}

/// The THIRD gate layer: can the executor that exists TODAY run this design?
///
/// `design_eligibility` answers v1's scope and `NetArena::buildable` answers
/// today's storage; neither answers this, and folding it into either would make
/// an unbuilt piece read as out of scope (the reason `kpred::rhs_routes_to_worker`
/// is likewise kept out of the design gate).
///
/// Every row is something the loop below does not do, stated as a refusal rather
/// than left to be discovered as a wrong answer.
///
/// TEST-ONLY, and that is not a demotion: production asks the same conjunction,
/// spelled as `design_eligibility().refused` (which already ANDs scope with
/// storage) `.or_else(executor_rows)`. This is the two-call convenience, so the
/// gates verify exactly what `simulate` decides rather than a parallel one.
#[cfg(test)]
pub(crate) fn runnable(ir: &SimIr, opts: &crate::SimOpts) -> Result<(), &'static str> {
    crate::native::runtime_gate(ir, opts)?;
    executor_rows(ir, opts)
}

/// The rows `runnable` adds on TOP of the runtime gate — split out because
/// `simulate` has already computed the gate's half and recomputing it there
/// would let the published verdict and the executed decision come from two
/// evaluations of the same predicate.
pub(crate) fn executor_rows(ir: &SimIr, opts: &crate::SimOpts) -> Result<(), &'static str> {
    // CONTINUOUS ASSIGNS: the settle runs the zero-delay fixpoint, the delayed
    // wheel (S1d-4d-3), and the multi-driver/wired group resolution (S1d-4d-4
    // — the scheduler's `md_groups` with the shared `resolve_md_group` fold, so
    // `wire`/`wand`/`wor` multi-driven nets no longer refuse). What ELABORATE
    // rejects is still rejected for both backends alike (E3001 for partial/
    // dynamic/delayed overlaps): that never reaches this gate.
    // ⭐ `final` blocks are CORE since slice #5 — see `run_finals`. The row said
    // "the post-loop drain is not restated", and restating it was three lines:
    // the body through `dispatch_body` and the flush through `flush_postponed`,
    // both of which already existed.
    // A3-i: the callee classification the `Terminator::Call` row consults. Built
    // ONCE for the whole gate rather than per process — it is a pure function of
    // the IR and the frame sidecars, and it is the same one `frames_admitted`
    // asked a layer earlier and the same one `simulate` installs for the engine.
    let susp = crate::native::frames::suspendable_set(ir, opts);
    for pi in 0..ir.processes.len() as u32 {
        if !body_is_walkable(ir, pi, ir.processes[pi as usize].entry, &|bb| {
            crate::native::frames::call_site_runnable(ir, opts, &susp, pi, bb)
        }) {
            // Names the REACHABLE causes, and A3-i moved one of them out.
            //
            // ⚠️ This row has now been re-worded TWICE for the same reason
            // (§4.5.338): the wording it replaced said a CALL STATEMENT is
            // refused, full stop, which stopped being true the moment the walk
            // grew an arm for the subset half. A refusal row does not know when
            // its own reason goes stale, so this one names what it refuses in
            // terms of the predicate that decides — `call_site_runnable` — rather
            // than in terms of the terminator.
            //
            // Three shapes arrive here in an eligible, buildable design:
            //  * a bare `wait fork;`, which populates no `fork_modes` entry and so
            //    is invisible to the S0 fork row;
            //  * a `Terminator::Fork` in a design whose `fork_modes` trailer was
            //    lost (the gate's own argument leans on that sidecar, so the scan
            //    is the guard);
            //  * a `Terminator::Call` whose callee reaches a `fork`, or whose
            //    site has no `task_calls_proc` entry (a deferred hierarchical
            //    enable). ⚠️ A3-ii-b narrowed this clause too: it used to refuse
            //    a callee that merely SUSPENDS, and the walk parks those now —
            //    what is left is the fork half, for the same reason the storage
            //    row keeps.
            //
            // A plain non-`automatic` task containing `@(posedge clk)` is NOT
            // refused: elaborate inlines it, so there is no `Terminator::Call`.
            return Err("a `wait fork`, a `fork`, or a call statement whose callee forks: S3b");
        }
        if !body_dispatch_ok(ir, pi) {
            return Err("a system task the tier-3 kernel refuses (VCD, $monitor/$strobe, file)");
        }
    }
    Ok(())
}

/// Does this body reach only system tasks the tier-3 kernel will dispatch?
///
/// The SECOND caller obligation `run_body`'s doc names, and the one the design
/// gate structurally cannot answer: a `$dumpvars` design is `eligible: true,
/// buildable: true`, because the refusal lives in `k_dispatch_systask` rather
/// than in any eligibility row. Asked here, or it becomes a panic mid-run.
fn body_dispatch_ok(ir: &SimIr, proc: u32) -> bool {
    ir.processes[proc as usize].body.iter().all(|blk| {
        blk.stmts.iter().all(|&sid| match &ir.stmts[sid as usize] {
            sim_ir::Stmt::SysTask { which, .. } => {
                crate::native::kernel::systask_refusal(*which).is_none()
            }
            _ => true,
        })
    })
}

/// Can the walk run THIS process — both conditions, as one question.
///
/// Exported because the body differential asks exactly the same thing, and it
/// asked only the first half until the moment `Delay` became walkable turned
/// that omission into a panic: the corpus bodies that suspend are also the ones
/// carrying `$dumpfile`. A second spelling in the test would have been a gate
/// that admits designs production refuses, or the reverse.
#[cfg(test)]
pub(crate) fn body_admissible(ir: &SimIr, opts: &crate::SimOpts, proc: u32) -> bool {
    let susp = crate::native::frames::suspendable_set(ir, opts);
    body_is_walkable(ir, proc, ir.processes[proc as usize].entry, &|bb| {
        crate::native::frames::call_site_runnable(ir, opts, &susp, proc, bb)
    }) && body_dispatch_ok(ir, proc)
}

/// Run one eligible design to completion over the arena.
///
/// PRECONDITION: `runnable(ir, opts)` returned `Ok`. Violating it is a panic
/// (from the kernel's refused workers or the walk's `unreachable!` arms), never
/// a wrong answer.
///
/// The structure mirrors `Scheduler::run` one-for-one, because that is what the
/// byte gate compares against: an OUTER loop over timesteps and an INNER loop
/// that drains the current time to a stable point through the region cascade.
pub(crate) fn run(k: &mut NativeKernel, ir: &SimIr) -> FinishReason {
    // t0 STRUCTURAL SETTLE, before anything is armed — `simulate` does this for
    // the engine outside `run()`. A design that cannot converge here has a
    // divergent t0 and is stopped rather than run on it.
    // The bit each edge-target net holds BEFORE the settle — `arm_t0` rebuilds
    // the time-0 edge masks from it (`crate::t0_edge`); the engine's twin is
    // `Scheduler::settle_t0`.
    let t0_b0 =
        crate::t0_edge::edge_b0_snapshot(&k.arena.ch.is_edge_target, |n| k.arena.scalar_bit0(n));
    let mut t0_deltas: u64 = 0;
    if settle_cont_assigns(k, ir, &mut t0_deltas).is_none() {
        return FinishReason::DeltaLimit;
    }
    if !arm_t0(k, ir, &t0_b0) {
        return FinishReason::DeltaLimit;
    }
    if k.sched.st.finished {
        // The ONE live `finished` poll: `arm_t0`'s missing-init-proc guard latches
        // it. NOT for a `$finish` in an initializer — an initializer body is
        // straight-line assignments, and `run_body` would return `Step::Finish`
        // rather than set the flag anyway. (An earlier version of this comment
        // said the opposite; review measured it.)
        return done(k, finish_kind(k));
    }
    // N4 clocking: seed the preponed snapshot for the FIRST time slot, so a
    // clocking edge at t=0 samples the init values. POSITION IS THE ENGINE'S,
    // and it is not obvious from this file: `Scheduler::run` opens with this
    // call, and everything above it here — the structural settle and `arm_t0` —
    // is what `simulate` does for the engine BEFORE calling `run`. So the t=0
    // preponed values include the declaration initializers, as they do there.
    // No-op without clocking blocks ⇒ byte-identical.
    snapshot_preponed(k);
    let (mut t0_woken, t0_settle_combs) = take_t0_wakes(k, ir);
    // T0 COMB PASSES — the engine's `Scheduler::run` carries the argument: each
    // pass an `always_comb` / `always_latch` owes at time 0 (the settle-woken
    // ones after the first batch, then every implicit one at the first
    // promotion) is a batch of one followed by the loop-top settle, while the
    // batch it interrupts waits in `t0_parked`.
    let mut t0_first_batch_done = k.active.is_empty();
    // ROADMAP §2 🆕 AB — the engine's line: with no first batch the hold has
    // nothing to wait for.
    if t0_first_batch_done {
        k.sched.t0_hold.begin_release();
    }
    let mut t0_combs_owed = t0_settle_combs;
    let mut t0_serial: std::collections::VecDeque<NativeReady> = std::collections::VecDeque::new();
    // The implicit passes, each a trigger (`WakeTable::take_t0_trigger`).
    // Blocks whose implicit pass ran in place of their pending wake
    // (`drop_superseded_starts`).
    let mut t0_superseded: Vec<u32> = Vec::new();
    let mut t0_triggers: std::collections::VecDeque<NativeReady> =
        std::collections::VecDeque::new();
    let mut t0_parked: Option<Vec<NativeReady>> = None;
    let max_deltas = k.k_delta_budget();
    let time_limit = k.k_time_limit();
    loop {
        // MIRRORS the engine's loop shape and cannot fire for this class: the
        // only setters on this path are the three terminating arms below, which
        // all `return`. Kept rather than deleted because the two loops are read
        // side by side and a missing check reads as a difference; recorded as
        // dead rather than described as a guard.
        if k.sched.st.finished {
            let fk = finish_kind(k);
            return done(k, fk);
        }
        let mut delta_count: u64 = 0;
        // ── drain the current time to a stable point ──────────────────────
        loop {
            // Fork arms spawned outside a batch join `active` by their own `seq`
            // (the engine's loop-top line).
            for r in std::mem::take(&mut k.spawned) {
                push_sorted_native(&mut k.active, r);
            }
            // A frame fatal latched outside a body — by a continuous assign's call in
            // the previous settle, the time-0 settle included — ends the run here,
            // before the next settle: the engine's loop-top `check_call_fatal`.
            if check_call_fatal(k) {
                return done(k, FinishReason::Error);
            }
            // ACTIVE: continuous assigns settle FIRST, then processes drain —
            // the engine's order. A settle that moved nets may have produced an
            // edge on a cont-assign-driven net (a port-bound clock), so change
            // propagation has to run before the timestep is called stable.
            match settle_cont_assigns(k, ir, &mut delta_count) {
                None => return done(k, FinishReason::DeltaLimit),
                Some(true) => propagate(k),
                Some(false) => {}
            }
            // …and one the settle itself latched (`assign y = f(a);` with a `$fatal`
            // in `f`), which no body returns as `Step::Fatal`: the engine's
            // post-settle `check_call_fatal`.
            if check_call_fatal(k) {
                return done(k, FinishReason::Error);
            }
            let t0_live = t0_parked.is_some()
                || !t0_combs_owed.is_empty()
                || !t0_serial.is_empty()
                || !t0_triggers.is_empty()
                || !t0_superseded.is_empty();
            let pass = if t0_live {
                t0_next_pass(
                    k,
                    ir,
                    &mut t0_parked,
                    &mut t0_combs_owed,
                    &mut t0_serial,
                    &mut t0_triggers,
                    &mut t0_superseded,
                    t0_first_batch_done,
                )
            } else {
                None
            };
            // Take the batch so wakes triggered DURING it land in a fresh
            // `active` — the engine's shape, and it is semantic rather than
            // an allocation trick: a process woken by the batch belongs to
            // the NEXT delta, not to the middle of this one.
            // T0 DELIVERY, second half (`take_t0_wakes`): the settle's
            // wakes lead the first batch taken after the first one.
            let batch = if let Some(pass) = pass {
                t0_parked = Some(std::mem::take(&mut k.active));
                Some(vec![pass])
            } else if !k.active.is_empty() || (t0_first_batch_done && t0_woken.is_some()) {
                Some(match (t0_first_batch_done, t0_woken.take()) {
                    (true, Some(mut held)) => {
                        held.append(&mut k.active);
                        held
                    }
                    (_, held) => {
                        t0_woken = held;
                        std::mem::take(&mut k.active)
                    }
                })
            } else {
                None
            };
            if let Some(mut batch) = batch {
                // ROADMAP §2 🆕 AB — the engine's line: the first batch is taken,
                // the next settle releases the held assigns.
                if !t0_first_batch_done {
                    k.sched.t0_hold.begin_release();
                }
                t0_first_batch_done = true;
                k.active = wake_order::hold_later(&mut batch, |r| r.seq);
                // Wake-group refresh point (2): every batch take.
                if k.sched.begin_batch() {
                    // The wake table's processes need none: it asks only for a net that
                    // moved since the last sweep, and that move is later than any arm.
                    let arms = k.waiters.iter_mut().map(|w| &mut w.arm_seq);
                    crate::sched::settle_by_source(arms, k.sched.batch_start);
                }
                // Index-based: the fork arms a body spawns at `now` are spliced in
                // right after it (`NativeKernel::spawned`), as in the engine.
                let mut i = 0;
                while i < batch.len() {
                    let r = batch[i];
                    if k.sched.st.finished {
                        let fk = finish_kind(k);
                        return done(k, fk);
                    }
                    // SELF-RETRIG: tag this body's blocking writes with their
                    // author, so it is not re-fired by its own write.
                    // `Scheduler::run_body` does this around `run_process`, and it
                    // is set HERE rather than inside the shared walk because for
                    // `K = Scheduler` the engine already sets it one level up —
                    // a second set there would be a second spelling of a rule
                    // that has exactly one.
                    //
                    // Cleared after: the NBA apply authors its writes as `None`
                    // (= re-fire normally), which is what makes `q <= d` wake
                    // `always @(q)`.
                    k.arena.ch.blocking_writer = Some(r.proc);
                    // HEAP-WAKE: the same tag on the SHARED state, because a heap
                    // mutation is staged from `SimState` (`note_dyn_change`) and
                    // cannot see the arena's copy. Without it every heap change
                    // authored by tier-3 would be tagged `u32::MAX` and a block
                    // writing its own array would re-fire on itself. The engine sets
                    // its own copy in `Scheduler::run_body`, one level up; this is
                    // that same line for the executor that does not go through it.
                    k.sched.st.blocking_writer = Some(r.proc);
                    k.sched.begin_slice(r.proc, r.seq);
                    let tmpl = k.act_template(r.proc);
                    let step = if !k.sched.woken_waits.is_empty() && wait_went_false(k, r) {
                        Step::Suspended
                    } else {
                        dispatch_body(k, ir, r.proc, tmpl, r.block)
                    };
                    k.arena.ch.blocking_writer = None;
                    k.sched.st.blocking_writer = None;
                    // The walk drains at every statement boundary; this catches
                    // what happens AFTER the last one — an out-of-range read in a
                    // `Branch` condition or a `#(mem[i])` delay amount. Before
                    // the terminating arms below, so a `$finish` in the same body
                    // still reports it.
                    k.drain_range_diags();
                    match step {
                        // `$finish` ends the run at the END of this time step —
                        // the engine's arm, same latch, consumed at this loop's
                        // stable point below. `st.finished` stays false so the
                        // batch-top poll does not cut the drain short.
                        // The body is never re-entered (parked like a suspended
                        // one; the engine's arm does the same — review r1 F1), by
                        // an implicit time-0 pass either (`take_t0_trigger`).
                        Step::Finish => {
                            k.sched.finish_pending = true;
                            if r.proc == tmpl {
                                k.wake.busy[r.proc as usize] = true;
                            }
                        }
                        Step::Stop => {
                            k.sched.st.finished = true;
                            // IEEE §5.4 / §16.4 / §17: drain THIS timestep's
                            // deferred queues and then its postponed region
                            // before terminating — the engine does both at the
                            // same three arms, so a `$strobe` or a matured
                            // `assert #0` in the same slot as a `$finish` is not
                            // lost.
                            k.sched.drain_deferred_on_finish();
                            flush_postponed(k);
                            return done(k, FinishReason::Stop);
                        }
                        Step::Fatal => {
                            k.sched.st.finished = true;
                            k.sched.st.had_fatal = true;
                            k.sched.drain_deferred_on_finish();
                            flush_postponed(k);
                            return done(k, FinishReason::Error);
                        }
                        // `busy` suppresses a static-sensitivity wake for a
                        // process parked mid-body: its registration is permanent
                        // but IEEE does not re-enter an `always` until it
                        // completes. S1d-3 stated this rule and had no maintainer
                        // for it; this is the maintainer.
                        // ⚠️ A4: `busy` belongs to the BASE activity only, and
                        // `r.proc == tmpl` is what identifies one — a fork child
                        // has its parent's template and an id of its own. A child
                        // has no static sensitivity to suppress, and indexing
                        // this process-sized table with its activity id is an
                        // out-of-bounds panic (measured, on the first fork that
                        // completed an arm).
                        Step::Suspended => {
                            if r.proc == tmpl {
                                k.wake.busy[r.proc as usize] = true;
                            }
                        }
                        Step::Done => {
                            if r.proc == tmpl {
                                k.wake.busy[r.proc as usize] = false;
                            }
                        }
                    }
                    if !k.spawned.is_empty() {
                        let arms = std::mem::take(&mut k.spawned);
                        batch.splice(i + 1..i + 1, arms);
                    }
                    i += 1;
                }
                propagate(k);
                delta_count += 1;
                if delta_count > max_deltas {
                    k.sched.fatal_delta_limit();
                    return done(k, FinishReason::DeltaLimit);
                }
                continue;
            }
            // INACTIVE (#0): promote to Active. A `#0` batch is a NEW event
            // cluster, so the edge-dedup marks reset — an edge it produces must
            // be able to re-fire a process already woken this timestep. A `#0`
            // continuous-assign / gate update due at `now` is delivered here,
            // ahead of the promotion, as an Inactive-region event of this time
            // step — the engine's `run_loop.rs` carries the argument; the
            // generation filter is the shared `take_due_delayed_ca`, only the
            // write is per-store.
            let ca_due = k.sched.next_delayed_ca() == Some(k.sched.st.now);
            if !k.inactive.is_empty() || ca_due || !k.t0_implicit.is_empty() {
                // T0 COMB PASSES, second kind: the implicit passes lead the first
                // promotion at time 0; what this promotes is parked behind them.
                t0_triggers.extend(k.t0_implicit.drain(..));
                k.wake.reset_edge_seen();
                if ca_due {
                    let due = k.sched.take_due_delayed_ca(k.sched.st.now);
                    let mut moved = false;
                    for (lhs, v, offs) in due {
                        moved |= k.write_routed(&lhs, v, &offs);
                    }
                    k.drain_range_diags();
                    if moved {
                        propagate(k);
                    }
                }
                if k.active.is_empty() {
                    k.active = std::mem::take(&mut k.inactive);
                } else {
                    let promoted = std::mem::take(&mut k.inactive);
                    for ready in promoted {
                        push_sorted_native(&mut k.active, ready);
                    }
                }
                delta_count += 1;
                if delta_count > max_deltas {
                    k.sched.fatal_delta_limit();
                    return done(k, FinishReason::DeltaLimit);
                }
                continue;
            }
            // NBA: apply the sampled batch. Same cluster argument as `#0`.
            if !k.nba.is_empty() {
                k.wake.reset_edge_seen();
                k.apply_nba();
                // NBA writes go through the same funnel but outside any body, so
                // the per-body drain above does not cover them. `q[i] <= v` with
                // an out-of-range `i` is the shape.
                k.drain_range_diags();
                propagate(k);
                delta_count += 1;
                if delta_count > max_deltas {
                    k.sched.fatal_delta_limit();
                    return done(k, FinishReason::DeltaLimit);
                }
                continue;
            }
            break; // time-step stable
        }

        // OBSERVED then REACTIVE (IEEE 1800 §4.4 / §16.4), in that order and
        // BEFORE the postponed drain — the engine's cascade position. A matured
        // report can re-activate a process, so each is followed by change
        // propagation and a re-entry into the region cascade rather than falling
        // straight through to the time advance.
        for region in [crate::DeferRegion::Observed, crate::DeferRegion::Reactive] {
            if let Some(step) = mature_deferred(k, region) {
                k.sched.st.finished = true;
                if let Step::Fatal = step {
                    k.sched.st.had_fatal = true;
                }
                flush_postponed(k);
                return done(
                    k,
                    match step {
                        Step::Stop => FinishReason::Stop,
                        Step::Fatal => FinishReason::Error,
                        _ => FinishReason::Finish,
                    },
                );
            }
        }
        propagate(k);
        if !k.active.is_empty()
            || !k.spawned.is_empty()
            || !k.inactive.is_empty()
            || !k.nba.is_empty()
        {
            // A matured action woke something; drain this time step again rather
            // than advancing. The engine `continue`s its cascade for the same
            // reason.
            delta_count += 1;
            if delta_count > max_deltas {
                k.sched.fatal_delta_limit();
                return done(k, FinishReason::DeltaLimit);
            }
            continue;
        }

        // A `$finish` reached in this time step takes effect here, after every
        // region drained — the engine's position; the postponed region still
        // runs and time never advances.
        if k.sched.finish_pending && !tick_due_now(k) {
            k.sched.st.finished = true;
            k.sched.drain_deferred_on_finish();
            flush_postponed(k);
            return done(k, FinishReason::Finish);
        }

        // POSTPONED (IEEE 1364-2005 §5.4): `now` is the settled time, every
        // region bucket is empty, the cont-assigns are at fixpoint and time has
        // NOT advanced. Exactly where the engine's loop calls it.
        flush_postponed(k);

        // ── advance time ──────────────────────────────────────────────────
        // The minimum over BOTH pending sources. `delayed_nba` is in it because
        // of the hazard S1d-4c-1 recorded against itself: a design whose only
        // pending work is a transport NBA would otherwise be called quiescent
        // and its update dropped. (`delayed_ca` is the engine's third source and
        // has no analogue — `runnable` refuses continuous assigns.)
        let next = match [
            k.wheel.keys().next().copied(),
            k.delayed_nba.keys().next().copied(),
            // …and the delayed cont-assign wheel (S1d-4d-3). A design whose only
            // pending work is an `assign #d` would otherwise be called quiescent
            // and its write dropped — the same hazard `delayed_nba` records.
            k.sched.next_delayed_ca(),
        ]
        .into_iter()
        .flatten()
        .min()
        {
            None => return done(k, FinishReason::Quiescent),
            Some(t) => t,
        };
        if let Some(lim) = time_limit {
            if next > lim {
                return done(k, FinishReason::Quiescent);
            }
        }
        k.sched.st.now = next;
        // Wake-group refresh point (3): time advance, before the delayed-assign
        // landing, so what it wakes sorts after this tick's wheel resumes.
        k.sched.begin_step();
        k.wake.reset_edge_seen();
        // N4 clocking: the PREPONED snapshot of every clocking input, taken at
        // the start of the new slot — before any slot activity, so each source
        // holds the value it had ENTERING the slot. Immediately after the
        // edge-cluster reset, as in the engine's loop.
        snapshot_preponed(k);
        // Delayed cont-assign writes due at this tick, generation-filtered by
        // the shared `take_due_delayed_ca`. These are NET writes, not process
        // resumes, so the loop-top settle would not see them — propagate here
        // so an edge on a delayed net reaches its waiters.
        let due = k.sched.take_due_delayed_ca(next);
        if !due.is_empty() {
            let mut moved = false;
            for (lhs, v, offs) in due {
                moved |= k.write_routed(&lhs, v, &offs);
            }
            k.drain_range_diags();
            if moved {
                propagate(k);
            }
        }
        k.take_due_delayed(next);
        // Scheduling order (FIFO) through each entry's `seq` — the engine's
        // wheel drain.
        let events = k.wheel.remove(&next).unwrap_or_default();
        for (inactive, ready) in events {
            if inactive {
                push_sorted_native(&mut k.inactive, ready);
            } else {
                push_sorted_native(&mut k.active, ready);
            }
        }
    }
}

/// The tier-3 continuous-assign settle — the engine's `Scheduler::settle_cont_assigns`:
/// the first settle after the first time-0 batch is the release of the held assigns
/// (ROADMAP §2 🆕 AB, `sched::t0_hold`), every other one the fixpoint below.
fn settle_cont_assigns(k: &mut NativeKernel, ir: &SimIr, delta_count: &mut u64) -> Option<bool> {
    if !k.sched.t0_hold.active() {
        return settle_cont_assigns_inner::<false>(k, ir, delta_count);
    }
    if k.sched.t0_hold.release_due() {
        return settle_releasing_t0(k, ir, delta_count);
    }
    settle_cont_assigns_inner::<true>(k, ir, delta_count)
}

/// The release settle — the engine twin `Scheduler::settle_releasing_t0` carries the
/// argument: the non-held assigns to a fixpoint, the held ones wave by wave, then the
/// X-DROP of the nets only the waves dirtied.
fn settle_releasing_t0(k: &mut NativeKernel, ir: &SimIr, delta_count: &mut u64) -> Option<bool> {
    let mut any = settle_cont_assigns_inner::<true>(k, ir, delta_count)?;
    let before: std::collections::BTreeSet<u32> = k.arena.ch.dirty.collect().into_iter().collect();
    k.sched.t0_hold.begin_waves();
    while let Some(wave) = k.sched.t0_hold.next_wave() {
        for ci in wave {
            k.arena.ch.ca_dirty.insert(ci as usize);
        }
        any |= settle_cont_assigns_inner::<true>(k, ir, delta_count)?;
    }
    k.sched.t0_hold.finish();
    let dirty = k.arena.ch.dirty.collect();
    for n in crate::sched::T0Hold::x_drop(&*k, ir, dirty, &before) {
        k.arena.ch.dirty.remove(n as usize);
    }
    Some(any)
}

/// The per-pass hold step — the engine twin `Scheduler::hold_t0_pass`: drop every held
/// assign from `pass` (its release marks it dirty again), and drive a held delayed
/// assign's initial `x`
/// without evaluating its rhs. `true` when that drive changed a net.
fn hold_t0_pass(k: &mut NativeKernel, ir: &SimIr, pass: &mut Vec<u32>) -> bool {
    let held: Vec<u32> = pass
        .iter()
        .copied()
        .filter(|&ci| k.sched.t0_hold.held_now(ci as usize))
        .collect();
    if held.is_empty() {
        return false;
    }
    pass.retain(|&ci| !k.sched.t0_hold.held_now(ci as usize));
    let mut changed = false;
    for ci in held.into_iter().map(|c| c as usize) {
        if ir.cont_assigns[ci].delay.is_some() && k.sched.delayed_owes_initial_x(ci) {
            let lhs = &ir.cont_assigns[ci].lhs;
            let rhs = ir.cont_assigns[ci].rhs;
            let w = k
                .sched
                .st
                .lvalue_width(lhs)
                .max(k.sched.st.wt.get(rhs).width);
            let offs = k.k_resolve_lvalue_offsets(lhs);
            changed |= k.write_routed(lhs, crate::value::Value::xs(w, false), &offs);
        }
    }
    changed
}

/// The engine's `Scheduler::check_call_fatal`, called where the engine's loop calls it:
/// at the drain loop's top before the settle and again right after it. A frame fatal
/// latched where no body returns `Step::Fatal` — a continuous assign's call in a settle —
/// ends the run there, with the deferred queues and the postponed region drained first;
/// the check before the settle is what stops a run whose time-0 settle latched one
/// before the release can run another call.
fn check_call_fatal(k: &mut NativeKernel) -> bool {
    if !k.k_call_fatal() || k.sched.st.finished {
        return false;
    }
    k.sched.st.finished = true;
    k.sched.st.had_fatal = true;
    k.sched.drain_deferred_on_finish();
    flush_postponed(k);
    true
}

/// `Scheduler::settle_cont_assigns` for the class the gate admits: re-evaluate
/// every continuous assign until no net moves.
///
/// `None` ⇒ it did not converge (a cont-assign oscillator) and the caller must
/// stop the run — otherwise an `assign`-only loop would spin the whole budget
/// on EVERY outer delta while `active` stayed empty, and the outer delta limit
/// would never fire. `Some(changed)` ⇒ converged, and `changed` says whether
/// any net moved, which is what tells the caller to run change propagation (a
/// port-bound clock's edge has to reach the child's `always @(posedge clk)`).
///
/// ONE deliberate simplification: **`eval_for_lvalue`, not `eval_cont_assign`**
/// — the latter picks a tier-2 compiled program when one exists and falls back
/// to exactly this. Same value, one less table.
///
/// ⚠️ There was a SECOND, and measurement killed it. Visiting every assign every
/// pass (no worklist) looked byte-identical, and the engine's own comment
/// appears to license it: the skip is sound "precisely because a certified
/// assign whose inputs did not move recomputes its previous value, and the
/// write funnel drops a same-value write without noting a change". That
/// argument is about VALUES. An assign whose RHS reads out of range emits an
/// `E4002` on every re-read, so the visit it replaces is NOT observationally a
/// no-op — picorv32 went from 6 errors to 9. The worklist is reproduced here
/// (from the scheduler's own `ca_of_net`/`ca_always`) for correctness of the
/// diagnostic stream, not for speed. (The S2 fast path cannot disturb this:
/// `wprog` admission declines every tree that could reach the OOB machinery,
/// so an E4002-earning RHS always evaluates on the generic path — the k>=w
/// shift arm learned that the hard way, see `wprog.rs`.)
///
/// The delta counter is the RUN LOOP's, passed by reference, because the engine
/// shares `self.delta_count` between the settle and the region cascade: a design
/// that settles slowly and oscillates slowly must hit the limit at the same
/// point on both backends.
fn settle_cont_assigns_inner<const HOLD: bool>(
    k: &mut NativeKernel,
    ir: &SimIr,
    delta_count: &mut u64,
) -> Option<bool> {
    if ir.cont_assigns.is_empty() {
        return Some(false);
    }
    let max_deltas = k.k_delta_budget();
    let mut any = false;
    // R14 (ROADMAP §3 ⑭): the settle counter's two hoisted flags. The engine's
    // `settle_cont_assigns` carries the measurement — including the two
    // plausible explanations for its ~1.3% that turned out to be wrong, and the
    // experiment that located the cost in the per-visit test itself.
    let profiling = k.sched.st.proc_prof.is_some();
    let prof_timed = k.sched.st.proc_prof.as_ref().is_some_and(|p| p.timed);
    // ROADMAP §2 🆕 AB: inside the release's waves the always-visited set is its held
    // members and the resolved groups those with a held member — the engine twin
    // (`Scheduler::settle_cont_assigns_inner`) says why.
    let waves = HOLD && k.sched.t0_hold.in_waves();
    // Hoisted out of the fixpoint: both are scratch, and a fixpoint runs this
    // body once per delta.
    let mut md_members: Vec<usize> = Vec::new();
    // TIME-0 ZERO-DELAY LANDING, outer loop — the engine twin
    // (`Scheduler::settle_cont_assigns`) carries the argument: the landings
    // are decided after the fixpoint has converged, by the shared
    // `schedule_delayed_cas`, written through the funnel and settled again.
    loop {
        loop {
            let mut changed = false;
            // The engine's visit set, not a superset of it: the assigns whose
            // dependency nets moved (`ca_dirty`, maintained by the write funnel from
            // `ca_of_net`) UNION the ones `levelize::ca_deps` refused to certify
            // (`ca_always`). Ascending index = declaration order, which several
            // goldens depend on.
            // ⚠️ The hazard this used to warn about — taking `ca_dirty`'s `Vec` and
            // dropping it, which left it at capacity ZERO for the next delta's
            // pushes — CANNOT OCCUR any more and the warning was deleted rather
            // than left standing: `ca_dirty` is a fixed-size bitmap, so it has no
            // capacity to lose and `note_change` has no push to regrow. The
            // kernel-owned `pass` buffer stays, for the different reason that the
            // loop below takes `&mut k` while iterating.
            let mut pass = std::mem::take(&mut k.scratch_ca_pass);
            pass.clear();
            // ⭐ `ca_always` is unioned INTO the worklist before the drain rather
            // than appended after it. That is what removes the `sort_unstable();
            // dedup()` this loop used to run every fixpoint pass: membership is a
            // bit, so the union is idempotent and the drain is ascending by
            // construction — the "ascending index = declaration order" the goldens
            // depend on is now a property of the traversal instead of a cost paid
            // to recover it.
            let always = if waves {
                k.sched.t0_hold.held_always()
            } else {
                k.sched.ca_always()
            };
            for &ci in always {
                k.arena.ch.ca_dirty.insert(ci as usize);
            }
            k.arena.ch.ca_dirty.drain_with(|ci| pass.push(ci));
            // ROADMAP §2 🆕 AB: a held assign leaves the pass (its release marks it
            // dirty again).
            if HOLD {
                changed |= hold_t0_pass(k, ir, &mut pass);
            }
            for ci in pass.iter().map(|&c| c as usize) {
                // BORROWED from `ir`, not cloned out of it. This used to be
                // `.lhs.clone()` — an `Lvalue` owns a `Vec<LvalChunk>`, so that was
                // a heap allocation per continuous assign per fixpoint pass, on the
                // hottest loop this backend has. Nothing forced it: `ir` is a
                // parameter of this function and is borrowed independently of `k`,
                // so the immutable read survives across the `&mut k` write below.
                let lhs = &ir.cont_assigns[ci].lhs;
                let rhs = ir.cont_assigns[ci].rhs;
                if ir.cont_assigns[ci].delay.is_some() {
                    // A DELAYED driver's output holds x until its first delayed
                    // write lands — `assign #3 o = a & b` reads `o == x` during
                    // `[0, d)`, iverilog-pinned. Driven INSIDE the fixpoint so it
                    // propagates to downstream assigns, and only while it is owed
                    // (see `delayed_owes_initial_x`). The value itself is scheduled
                    // after the fixpoint, not here.
                    if k.sched.delayed_owes_initial_x(ci) {
                        let w = k.k_eval_for_lvalue(lhs, rhs).width;
                        let offs = k.k_resolve_lvalue_offsets(lhs);
                        // Through the FUNNEL, not the arena directly. ⚠️ This line
                        // was `k.arena.write_lvalue(…)` — a second spelling of the
                        // routing decision — and the source scan that forbids
                        // exactly that MISSED it, because rustfmt had split
                        // `k.arena` and `.write_lvalue(` across two lines and the
                        // scan matches per line. Found when slice #2's extra
                        // argument re-joined them.
                        changed |= k.write_routed(lhs, crate::value::Value::xs(w, false), &offs);
                    }
                    continue;
                }
                if k.sched.ca_is_md(ci) {
                    continue; // MULTI-DRIVER member: written once by resolution below
                }
                // R14 (ROADMAP §3 ⑭): the tier-3 spelling of the settle counter.
                // Same event as the engine's `eval_cont_assign_prof` — one RHS
                // evaluation of assign `ci` — so the two backends produce the SAME
                // `ca_evals`, which is what makes the profile comparable across
                // `--backend`.
                let ca_t0 = prof_timed.then(std::time::Instant::now);
                let v = k.k_eval_for_lvalue(lhs, rhs);
                if profiling {
                    k.sched.charge_ca(ci, ca_t0);
                }
                // The offsets are resolved INSIDE, only on the arm that needs them:
                // a proven plain whole-net scalar has nothing to resolve, and this
                // line is reached ~3.3M times on picorv32/200k.
                changed |= k.write_settled(lhs, v);
            }
            // MULTI-DRIVER: resolve each multi-driven net from ALL its whole-net
            // drivers and write the net once — the engine's own loop, run EVERY
            // pass exactly as the engine runs it (part of the same fixpoint: a
            // driver's RHS can depend on another resolved net). The groups are the
            // SCHEDULER's `md_groups` (one classification) and the fold is the
            // shared `resolve_md_group` (one spelling of identity + kind table);
            // only the store reads and the write are this backend's. Re-evaluating
            // every driver each pass also re-emits any E4002 the driver's RHS earns
            // — that matches the engine, which never worklists this loop.
            let groups = if waves {
                k.sched.t0_hold.md_held_groups().len()
            } else {
                k.sched.md_groups().len()
            };
            for gi in 0..groups {
                let mi = if waves {
                    k.sched.t0_hold.md_held_groups()[gi]
                } else {
                    gi
                };
                // ROADMAP §2 🆕 AB: a group with a held member waits for the release.
                if HOLD
                    && k.sched.md_groups()[mi]
                        .1
                        .iter()
                        .any(|&c| k.sched.t0_hold.held_now(c))
                {
                    continue;
                }
                let (net, kind) = {
                    let g = &k.sched.md_groups()[mi];
                    (g.0, g.2)
                };
                // The member list is READ, not cloned: `md_groups` is scheduler
                // state that this loop never writes, and the `&mut k` it needs is
                // only for the eval/write below — so the ids are copied into a
                // reusable buffer instead of a fresh `Vec` per group per pass.
                md_members.clear();
                md_members.extend_from_slice(&k.sched.md_groups()[mi].1);
                let first = md_members[0];
                let net_w = ir.nets[net as usize].width;
                let mut vals = Vec::with_capacity(md_members.len());
                for &ci in &md_members {
                    // Borrowed, for the same reason as the ordinary arm above.
                    let lhs = &ir.cont_assigns[ci].lhs;
                    let rhs = ir.cont_assigns[ci].rhs;
                    let ca_t0 = prof_timed.then(std::time::Instant::now);
                    vals.push(k.k_eval_for_lvalue(lhs, rhs));
                    if profiling {
                        k.sched.charge_ca(ci, ca_t0);
                    }
                }
                let acc = crate::sched::resolve_md_group(kind, net_w, vals);
                let lhs = &ir.cont_assigns[first].lhs;
                let offs = k.k_resolve_lvalue_offsets(lhs);
                changed |= k.write_routed(lhs, acc, &offs);
            }
            // A cont-assign RHS can read an out-of-range array element, and the
            // arena can only COUNT that — same third-producer problem the waiter
            // predicate had. Drained here rather than left to the next body,
            // because the t0 settle runs before any body exists.
            k.drain_range_diags();
            // Hand the visit buffer back BEFORE every exit from this iteration, including
            // the two that leave the function. A `return` that skipped this would drop the
            // capacity and reinstate exactly the regrowth this replaced — silently, since
            // the only symptom is a slower run.
            pass.clear();
            k.scratch_ca_pass = std::mem::take(&mut pass);
            if !changed {
                break;
            }
            any = true;
            *delta_count += 1;
            if *delta_count > max_deltas {
                k.sched.fatal_delta_limit();
                return None;
            }
        }
        // The fixpoint has settled, so every delayed assign's RHS is stable — the
        // point at which the engine schedules its inertial writes. Shared with the
        // engine (`schedule_delayed_cas`); only the RHS evaluation reads the arena.
        let landings = {
            let (sched, arena) = (&mut *k.sched, &k.arena);
            sched.schedule_delayed_cas(Some(arena))
        };
        if landings.is_empty() {
            break;
        }
        let mut moved = false;
        for (lhs, v, offs) in landings {
            moved |= k.write_routed(&lhs, v, &offs);
        }
        k.drain_range_diags();
        if !moved {
            break;
        }
        any = true;
        *delta_count += 1;
        if *delta_count > max_deltas {
            k.sched.fatal_delta_limit();
            return None;
        }
    }
    Some(any)
}

/// `arm_processes` for the class the gate admits.
///
/// Two halves, and the second is easy to lose: declaration initializers run
/// FIRST and their writes are then UN-DIRTIED. IEEE 1800 §6.21 puts a
/// declaration initializer "before any initial or always block starts", and
/// measurement says that is literal — `reg clk = 0;` must not hand
/// `always @clk` an x→0 edge. Keeping the dirt would hand it exactly that.
/// `false` when the re-settle after the initializers did not converge — the
/// engine's `arm_processes` contract: the fatal is emitted, nothing is armed,
/// and `run` reports `DeltaLimit` as it does for the first settle.
fn arm_t0(k: &mut NativeKernel, ir: &SimIr, t0_b0: &[sim_ir::FourState]) -> bool {
    // A4: the activity arena, seeded exactly as `arm_processes` seeds it — one
    // base activity per process declaration, `tie == template == index`. Tier-3
    // does not call `arm_processes` (it has this function instead), so before
    // this line `Scheduler::activities` was EMPTY on a native run and every
    // `Scheduler` method that indexes it would have panicked; `scan_arm.rs` says
    // so in the comment that explains why `run_body`'s `Native` arm is dead.
    //
    // Nothing consumes it yet — `act_template` reads it and returns the identity
    // either way — so this is inert until the `Fork` arm hangs a child off it.
    k.sched.seed_base_activities();
    let inits: Vec<u32> = k.sched.st.init_procs.to_vec();
    // THE MARK. Everything already on the dirty list belongs to the t0
    // cont-assign settle and must SURVIVE; only what the initializer bodies add
    // below is dropped. `NetArena::build` dirties nothing (its `set_elem` is
    // test-only and bypasses the channel), so this is exactly the settle's set.
    let settled = k.arena.ch.dirty.snapshot();
    for &pid in &inits {
        // RANGE GUARD, mirroring `arm_processes`'s `fatal_init_proc_missing`:
        // `init_procs` rides the `.velab` trailer, OUTSIDE the schema gate, so a
        // truncated one can name a process this IR does not have. The engine is
        // loud about it; indexing would have been an out-of-bounds panic, which
        // is a worse answer to the same input.
        if (pid as usize) >= ir.processes.len() {
            k.sched.fatal_init_proc_missing(pid);
            return true;
        }
        let entry = ir.processes[pid as usize].entry;
        // The Step is DISCARDED, and so is the engine's (`arm_processes` writes
        // `let _ =` too) — an initializer body is straight-line assignments, so
        // there is no `$finish` to honour and nothing to resume. Not checking
        // `finished` between initializers is likewise the engine's behaviour;
        // an earlier version of this loop returned early, which was a
        // difference with no rule behind it.
        let _ = dispatch_body(k, ir, pid, pid, entry);
        // REDUNDANT TODAY, and said so rather than left looking load-bearing:
        // `run_body` drains at every statement boundary and an initializer body
        // is straight-line assignments, so an out-of-range read in one is
        // already reported before this line runs. Measured — removing it leaves
        // the whole gate green, including a design whose ONLY statement is
        // `reg x = mem[9];`. Kept because it costs one `Cell` read and its
        // absence would be a silent loss the day the walk's drain moves.
        k.drain_range_diags();
    }
    // HEAP-WAKE: stage the initializer bodies' heap marks into `ch.dirty` HERE,
    // so the rollback below drops them with every other initializer write.
    // `int w[] = new[3];` must not hand `always_comb n = w.size()` an event, for
    // the same reason `reg clk = 0;` must not hand `always @clk` an edge. The
    // engine's twin is in `arm_processes_after_seed`, at the same position.
    drain_heap_marks(k);
    // INITIALIZER RE-SETTLE — the engine twin (`arm_processes_after_seed`)
    // and `crate::t0_edge` carry the argument: the settle above evaluated every
    // driver of an initialised variable against the variable's DEFAULT, and the
    // phantom value it landed on made events (`reg r = 1; wire w = (r !==
    // 1'b1);` printed `P 0` and `N 0` where both oracles print `W 0 w=0`). The
    // initializers' writes marked those drivers in `ca_dirty` through the
    // funnel, so this settles exactly them and what they feed. The
    // initializers' own set is copied out FIRST: a net the re-settle moves for
    // the first time is not on it and survives the rollback below.
    let init_nets: Vec<u32> = k
        .arena
        .ch
        .dirty
        .collect()
        .into_iter()
        .filter(|&n| (settled.get(n as usize / 64).copied().unwrap_or(0) >> (n % 64)) & 1 == 0)
        .collect();
    // Only when the design HAS declaration initializers: without any, the
    // pass would visit `ca_always` alone (system-function, delayed,
    // multi-driver and heap drivers) and add an evaluation to their published
    // `--obs-procs` counts for nothing. The test is on the initializer LIST,
    // not on `init_nets`: a heap initializer (`int q[] = new[3];`) leaves no
    // net dirt behind, and its reader `wire n = q.size();` is exactly a
    // `ca_always` driver that only this pass brings to the initialised value
    // (measured: `P 0 | N 0 | W 0 n=3` with the dirt-keyed guard, verilator
    // `P 0 n=3 | W 0 n=3`).
    if !inits.is_empty() {
        // The runtime structural-delay lane is decided here, with the
        // initializers landed (`Scheduler::pre_init`); the re-settle's
        // `schedule_delayed_cas` visits every delayed assign.
        k.sched.pre_init = false;
        let mut resettle_deltas: u64 = 0;
        if settle_cont_assigns(k, ir, &mut resettle_deltas).is_none() {
            return false;
        }
    }
    // COPY-NET REPAIR, before the rollback so its own writes are dropped with
    // the initializers'. A net whose every continuous driver MOVES bits rather
    // than computing them has no state of its own (`crate::alias`), but the
    // settle above evaluated those drivers while their sources still held their
    // declared defaults — so the copies are redone here, now that the
    // initializers have landed, and an event on one is then suppressed below
    // unless a source really moved. Without the redo the run loop's first delta
    // does the copy, and THAT move is the transition the source never made
    // (ROADMAP §2-N).
    //
    // Order matters twice: sources come first (`copy_nets` returns dependency
    // order) so a chain repairs in one pass, and the suppression runs AFTER
    // the rollback so each source's dirt is the settle's answer alone.
    let landed = k.sched.delayed_landed_in_settle();
    let copies = crate::alias::copy_nets_landed(ir, &landed);
    for cn in &copies {
        for &ci in &cn.cas {
            // ROADMAP §2 🆕 AB: a held copy is evaluated at the release.
            if k.sched.t0_hold.held_now(ci) {
                continue;
            }
            // ENG-1c: a delayed driver's time-0 value is its own §10.3.3 decision
            // (the engine twin in `arm_processes` says why it is not re-written).
            if ir.cont_assigns[ci].delay.is_some() {
                continue;
            }
            let lhs = &ir.cont_assigns[ci].lhs;
            let rhs = ir.cont_assigns[ci].rhs;
            let v = k.k_eval_for_lvalue(lhs, rhs);
            k.write_settled(lhs, v);
        }
    }
    k.sched.find_classes();

    // Drop what the INITIALIZERS made dirty — and only that. The engine splits
    // its dirty list at a mark taken before it runs them, and the reason is
    // written in `arm_processes`: the t0 cont-assign settle's writes are on the
    // same list, and "clearing the list wholesale threw those away too … an
    // `always @(w)` on `assign w = 1'b1;` simply never fired".
    //
    // ⚠️ This code DID clear it wholesale, and the comment that used to sit here
    // said the settle was refused so the initializers were the only writer. That
    // was true until S1d-4d-1 put a settle in front of `arm_t0` — the slice
    // invalidated its own precondition and did not revisit the sentence.
    // Measured: 49 of 270 generated cont-assign designs diverged, silently, at
    // exit 0. The mark is what makes the split possible, so it is taken BEFORE
    // the initializer loop above rather than derived afterwards.
    // ⚠️ The mark is a BITMAP snapshot, not a length: membership is a bit, so
    // the initializers' set is `after_init & ~snapshot` — `init_nets` above,
    // read off BEFORE the re-settle appended its own first-time nets, which
    // stay. (`retain_snapshot` would drop those too.)
    for &n in &init_nets {
        k.arena.ch.dirty.remove(n as usize);
        // An initializer is not an event (IEEE §6.21) — the engine twin resets
        // the sequence too, so a static waiter armed at 0 does not read it.
        k.arena.ch.last_change_seq[n as usize] = 0;
    }
    // T0 EDGE REBUILD — the engine twin (`arm_processes`) carries the
    // argument: the mask is ASSIGNED from the bit the net held before the
    // settle (`t0_b0`) to the bit it holds now, by the funnel's own rule
    // (`edge_mask`), so the phantom's hop is gone and a single hop reads as
    // the funnel wrote it.
    for n in k.arena.ch.dirty.collect() {
        let i = n as usize;
        if k.arena.ch.is_edge_target[i] {
            let old = t0_b0.get(i).copied().unwrap_or(sim_ir::FourState::Z);
            let new = k.arena.scalar_bit0(n);
            k.arena.ch.slot_edge[i] = crate::state::edge_mask(old, new);
        }
    }
    // T0 EDGE-CLEAR — the engine twin (`arm_processes`) and `crate::t0_edge`
    // carry the argument: the settle's membership stays (a level waiter fires
    // on it), and on a SETTLE-CONSTANT net its `declared default → settled
    // value` hop is not an edge (`wire w = 1'b1; always @(posedge w)` printed
    // `P 0` where neither oracle does), so the mask the write funnel folded it
    // into is zeroed before the first delta's `take_changed` reads it. A driver
    // reading a variable keeps its mask (both oracles fire on `{r, 1'b1}`).
    let settle_const = crate::t0_edge::settle_constant_nets(ir, &landed);
    for n in k.arena.ch.dirty.collect() {
        if settle_const.get(n as usize).copied().unwrap_or(false) {
            k.arena.ch.slot_edge[n as usize] = 0;
        }
    }
    // T0 X-DROP — the engine twin (`arm_processes`) carries the argument: a
    // settle that lands on a value with no definite bit is not a change in
    // iverilog's network, so the level waiter it would wake here at time 0
    // (`W 0 w=x` before the real line) has no oracle; every element of an
    // unpacked array is asked (`alias::settled_has_definite_bit`). COMPUTED nets only, and
    // BEFORE the copy suppression, so a copy of a dropped source reads its
    // source as "did not move". The value is read through the composite so a
    // heap-routed or frame-local slot answers from its owner, the same way the
    // end-of-run coverage read does.
    {
        let copy_dst: std::collections::BTreeSet<u32> = copies.iter().map(|cn| cn.dst).collect();
        for n in k.arena.ch.dirty.collect() {
            if !copy_dst.contains(&n) && !crate::alias::settled_has_definite_bit(&*k, ir, n) {
                k.arena.ch.dirty.remove(n as usize);
            }
        }
    }
    // SUPPRESSION ONLY, and TRANSITIVE. A copy net cannot carry an event nothing in
    // its source CHAIN had, so if nothing moved its dirt is dropped; if something
    // did, the settle's own record of whether the DESTINATION moved stands.
    // `moved` is what makes it a chain: a copy net that stayed put only because
    // its own storage default already equalled the copied value still forwards
    // its sources' movement, and `copy_nets` hands them over source-first so one
    // pass suffices. Both halves are measured — see `crate::alias`.
    let mut moved: std::collections::BTreeMap<u32, bool> = std::collections::BTreeMap::new();
    for cn in &copies {
        let m = cn.srcs.iter().any(|&s| {
            k.arena.ch.dirty.contains(s as usize) || moved.get(&s).copied().unwrap_or(false)
        });
        moved.insert(cn.dst, m);
        if !m {
            k.arena.ch.dirty.remove(cn.dst as usize);
        }
    }
    let init_set: std::collections::BTreeSet<u32> = inits.iter().copied().collect();
    // The time-0 seeds are one wake group: one `seq`, declaration order by `tie`.
    let seq = k.sched.take_start_seq();
    for pi in 0..ir.processes.len() as u32 {
        if init_set.contains(&pi) {
            continue;
        }
        // Slice #5: a `final` block is Initial-shaped in the IR and would be
        // queued by the arm below — `final_procs` is the only thing that says
        // otherwise, and `run_finals` executes it after the loop instead. The
        // engine's `arm_processes` skips it at exactly this point.
        if k.sched.st.final_procs.contains(&pi) {
            continue;
        }
        let ready = NativeReady {
            seq,
            // A base activity's tie IS its process id (the seeding sets `tie ==
            // template == index`), so this is the value the collapsed field
            // carried before A4 restored it.
            tie: pi,
            proc: pi,
            block: ir.processes[pi as usize].entry,
        };
        match ir.processes[pi as usize].sensitivity.kind {
            // `initial` (and a self-timed / inert `always`) RUNS in the first
            // time-0 batch…
            sim_ir::SensKind::Initial => push_sorted_native(&mut k.active, ready),
            // …an `always_comb` / `always_latch` is armed and its implicit pass
            // waits for the first promotion (the engine's `arm_processes_after_seed`
            // carries the argument)…
            sim_ir::SensKind::Comb | sim_ir::SensKind::Latch => {
                push_sorted_native(&mut k.t0_implicit, ready)
            }
            // …edge/level blocks WAIT for the first event. `WakeTable::new`
            // already arms `Level` and `Comb`/`Latch` (`level_armed`), which is
            // why there is no arming call here: the registration is static and
            // was built with the table.
            sim_ir::SensKind::Edge | sim_ir::SensKind::Level => {}
        }
    }
    // Wake-group refresh point (1): after the time-0 seeding.
    k.sched.refresh_wake_seq();
    // From here a zero-delay continuous-assign write is an Inactive-region
    // event of its time step (`Scheduler::armed`).
    k.sched.armed = true;
    true
}

/// The engine's `propagate_changes`, for the class the gate admits: take the
/// changed set, ask the wake table who that wakes, queue them.
///
/// ⚠️ This doc used to say force re-eval and the clocking commit "have no
/// analogue, each provably empty rather than skipped" because both families
/// were S0 rejects. Slices #1 and #2 admitted them and built both: the clocking
/// commit is the `clocked` diversion below, and the force fixpoint opens this
/// function. Neither is empty any more.
///
/// The engine's waiter pass is NOT absent — it is split in two here, and both
/// halves run: its STATIC `Level` arm (`arm = None`) is the second loop of
/// `WakeTable::wake`, and its IN-BODY arms are `fire_waiters` below (S1d-4c-2d;
/// an earlier version of this paragraph said the in-body half was refused,
/// which stopped being true when that slice landed).
///
/// ⚠️ And there is no "prev-refresh" here to be the arena's `take_changed`:
/// this store has no `prev` at all — the changed set IS `dirty` membership, and
/// the edge mask resets on a net's first dirtying of the next slot.
/// N4 clocking: take the preponed snapshot through the ARENA.
///
/// The borrow split is `k_dispatch_systask`'s, not the kernel's: `preponed_buf`
/// and the input list live in `SimState`, which both kernels borrow, so only the
/// READ needs routing.
fn snapshot_preponed(k: &mut NativeKernel) {
    let (sched, arena) = (&mut *k.sched, &k.arena);
    sched.st.snapshot_preponed_with(Some(arena));
}

/// The engine's `Scheduler::tick_due_now` over this kernel's wheels: a
/// transport NBA (`<= #0`) due at `now` re-enters the tick on the advance
/// path, so the step is not over. (A `#0` cont-assign due at `now` is
/// delivered at the Inactive step; its half here is an invariant.)
fn tick_due_now(k: &NativeKernel) -> bool {
    let now = k.sched.st.now;
    k.delayed_nba.keys().next().copied() == Some(now) || k.sched.next_delayed_ca() == Some(now)
}

/// T0 DELIVERY — the engine twin is `Scheduler::take_t0_wakes` and carries
/// the argument; the measurement is in `crate::t0_edge`. The settle's record
/// (what `arm_t0` left on the dirty list) is delivered before the first Active
/// batch runs, so a wait armed inside the batch does not see it; the processes
/// it wakes are held (`Some`) and lead the next batch taken after the first
/// one — after the batch's writes and what the following settle made of them
/// have propagated — the `initial` bodies, then the settle's wakes, then the
/// batch-write wakes, which is what both oracles print. With no batch to wait
/// for, the wakes are the batch. The `always_comb` / `always_latch` wakes come
/// back apart (`.1`), each to run alone with a settle after it — the engine's
/// twin carries the argument.
fn take_t0_wakes(k: &mut NativeKernel, ir: &SimIr) -> (Option<Vec<NativeReady>>, Vec<NativeReady>) {
    if k.arena.ch.dirty.is_empty() {
        return (None, Vec::new());
    }
    let batch = std::mem::take(&mut k.active);
    propagate(k);
    let woken = std::mem::replace(&mut k.active, batch);
    let (combs, woken): (Vec<NativeReady>, Vec<NativeReady>) =
        woken.into_iter().partition(|r| is_t0_comb(k, ir, r.proc));
    let held = if woken.is_empty() {
        None
    } else if k.active.is_empty() && combs.is_empty() {
        k.active = woken;
        None
    } else {
        Some(woken)
    };
    (held, combs)
}

/// T0 COMB PASSES, the engine's loop-top lines (`Scheduler::run` carries the argument):
/// the batch a pass parked rejoins `active`, the settle-woken passes become due once the
/// first batch has run, and the next pass due — a settle-woken one, else the next
/// implicit-pass trigger `WakeTable::take_t0_trigger` delivers — is returned to run as a
/// batch of its own; with none left, the pending starts superseded by a trigger leave
/// `active`. Out of line on purpose, and called only while that time-0 state is live:
/// inlined in `run()` it measured ibex +9% wall time against PRE, out of line +1%.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn t0_next_pass(
    k: &mut NativeKernel,
    ir: &SimIr,
    t0_parked: &mut Option<Vec<NativeReady>>,
    t0_combs_owed: &mut Vec<NativeReady>,
    t0_serial: &mut std::collections::VecDeque<NativeReady>,
    t0_triggers: &mut std::collections::VecDeque<NativeReady>,
    t0_superseded: &mut Vec<u32>,
    t0_first_batch_done: bool,
) -> Option<NativeReady> {
    if let Some(parked) = t0_parked.take() {
        rejoin_sorted_native(&mut k.active, parked);
    }
    if t0_first_batch_done && !t0_combs_owed.is_empty() {
        t0_serial.extend(t0_combs_owed.drain(..));
    }
    let pass = match t0_serial.pop_front() {
        Some(pass) => Some(pass),
        None => {
            let mut due = None;
            while let Some(p) = t0_triggers.pop_front() {
                match k.wake.take_t0_trigger(p.proc) {
                    crate::sched::T0Trigger::Run => {}
                    crate::sched::T0Trigger::RunSuperseding => t0_superseded.push(p.proc),
                    crate::sched::T0Trigger::Drop => continue,
                }
                due = Some(p);
                break;
            }
            due
        }
    };
    if pass.is_none() && !t0_superseded.is_empty() {
        drop_superseded_starts(k, ir, t0_superseded);
    }
    pass
}

/// The engine's `Scheduler::drop_superseded_starts` (which carries the argument):
/// remove from `active` the oldest pending start of each block whose implicit pass
/// ran in its place.
fn drop_superseded_starts(k: &mut NativeKernel, ir: &SimIr, superseded: &mut Vec<u32>) {
    let mut owed: std::collections::BTreeMap<u32, (u32, u32)> = std::collections::BTreeMap::new();
    for proc in superseded.drain(..) {
        let entry = ir.processes[k.act_template(proc) as usize].entry;
        owed.entry(proc).or_insert((entry, 0)).1 += 1;
    }
    k.active.retain(|r| match owed.get_mut(&r.proc) {
        Some((entry, n)) if *n > 0 && *entry == r.block => {
            *n -= 1;
            false
        }
        _ => true,
    });
}

/// The engine's `Scheduler::is_t0_comb`: a BASE activity (`act == template`,
/// as `busy` decides it) of kind `Comb` / `Latch`.
fn is_t0_comb(k: &NativeKernel, ir: &SimIr, act: u32) -> bool {
    let tmpl = k.act_template(act);
    act == tmpl
        && matches!(
            ir.processes[tmpl as usize].sensitivity.kind,
            sim_ir::SensKind::Comb | sim_ir::SensKind::Latch
        )
}

fn propagate(k: &mut NativeKernel) {
    // HEAP-WAKE: fold this delta's heap-content marks into the dirty channel
    // BEFORE anything reads it — ahead of the force re-eval and ahead of
    // `take_changed`, which is the wake itself. The engine's `propagate_changes`
    // opens with the same three lines against its own channel.
    drain_heap_marks(k);
    // IEEE §9.3.2 continuous force: while a force with an expression RHS is
    // live, re-evaluate it whenever ANYTHING changed this delta and re-pin the
    // target through the force funnel. Over-sensitivity is harmless (a
    // same-value re-pin is dropped by the write funnel) and the re-force lands
    // in the SAME sweep below via the dirty list. Designs without a live force
    // never enter (empty registry). The engine's `propagate_changes` opens with
    // exactly this, and the position matters: the re-pin must be in this
    // delta's changed set, not the next one.
    if !k.sched.st.active_forces.is_empty() && !k.arena.ch.dirty.is_empty() {
        k.reeval_active_forces();
    }
    // TAKE/RESTORE the per-delta scratch instead of allocating a fresh pair. The
    // interpreter's `sched::propagate` has done this since its own measurement; see
    // `NativeKernel::scratch_changed` for the numbers on this side. Both callees open
    // with `clear()`, so the taken buffer's contents are never read.
    let mut changed = std::mem::take(&mut k.scratch_changed);
    k.arena.take_changed(&mut changed);
    // A property of an object is no net: its change alone asks the pending conditions
    // (`SimState::objects_moved`), as the engine's sweep does.
    let objects_moved = k.sched.st.objects_moved.replace(false);
    if changed.is_empty() {
        if objects_moved {
            fire_waiters(k, &changed, k.sched.wake_seq);
            k.drain_range_diags();
        }
        // ⚠️ The early return has to give the buffer back too, and this is the arm it
        // is taken on most often — an idle delta. Dropping it here would leave the
        // field empty and re-allocate on the NEXT delta, i.e. the whole fix undone by
        // its own fast path.
        k.scratch_changed = changed;
        return;
    }
    // The current batch's wake group `seq` (`Scheduler::wake_seq`, the one the
    // engine's `propagate_changes` uses): the static wakes and the in-body
    // waiters this pass fires carry it plus their class.
    let gseq = k.sched.wake_seq;
    let mut woken = std::mem::take(&mut k.scratch_woken);
    let mut clocked = std::mem::take(&mut k.scratch_clocked);
    k.wake.wake(
        &changed,
        k.sched.after(k.arena.ch.moves()),
        &mut woken,
        &mut clocked,
    );
    // N4 clocking: apply each fired handler's commit HERE — at edge detection,
    // before the Active batch drains — so every same-slot reader of `cb.sig` sees
    // the committed sample independent of process order. The engine does it at
    // the same point, inside its pass (a); interleaving with the queueing below
    // is unobservable because the commit's writes land in the NEXT changed set
    // either way (`take_changed` has already run).
    //
    // The plan is decided against the ARENA and applied to the arena. Both
    // halves are the slice: an unthreaded plan reads the engine's holding nets
    // (which a native run never writes) and an unthreaded apply writes them.
    // ⚠️ `drain(..)` rather than `for p in clocked` / `for p in woken`. Iterating by
    // VALUE consumes the vector, which would leave the scratch field empty and undo the
    // whole point — the buffer has to survive to be handed back below. `drain` yields
    // the same items in the same order and leaves the capacity in place.
    for p in clocked.drain(..) {
        let Some(writes) = k.sched.st.clocking_commit_plan(Some(&k.arena), p) else {
            continue;
        };
        for (net, v) in writes {
            k.arena.commit_clocking_sample(net, &v);
        }
    }
    for p in woken.drain(..) {
        push_sorted_native(
            &mut k.active,
            NativeReady {
                seq: gseq + k.sched.wake_classes.lists[p as usize],
                tie: p,
                proc: p,
                block: k.ir.processes[p as usize].entry,
            },
        );
    }
    fire_waiters(k, &changed, gseq);
    // Hand all three back BEFORE the drain below, which can re-enter nothing but is the
    // last statement — a `?`/early return added here later would leak them, so they go
    // back at the first point where every use is finished.
    k.scratch_changed = changed;
    k.scratch_woken = woken;
    k.scratch_clocked = clocked;
    // THE THIRD PRODUCER. `fire_waiters` evaluates every `wait(expr)` predicate
    // through the arena, so it can leave a deferred out-of-range report behind —
    // and `propagate` is called from two places that both `continue` straight
    // into a region test, with every terminating exit (quiescent, time limit,
    // delta limit) returning without another drain. Measured: a design whose
    // only out-of-range read is in a wait predicate ran `--backend native` to
    // exit 0 while the VM exited 1. Same class as the NBA path §4.5.298 fixed;
    // this is the seam that slice did not have yet.
    k.drain_range_diags();
}

/// HEAP-WAKE apply, tier-3 store: drain `SimState`'s staged heap-content marks
/// into `arena.ch`.
///
/// The twin of `SimState::mark_heap_dirty`, and deliberately the same two
/// effects: dirty membership (which IS the changed set `take_changed` reads) and
/// the SELF-RETRIG author tag. Not `slot_edge` (a handle net is never an edge
/// target), not `ca_dirty` (`ca_deps` never certifies an assign with a heap
/// dependency, so every one of them is in `ca_always` already), not VCD or probe
/// bytes (a handle net has neither channel). `SimState::note_dyn_change` is the
/// single producer both stores drain.
fn drain_heap_marks(k: &mut NativeKernel) {
    let mut buf = std::mem::take(&mut k.scratch_dyn_dirty);
    k.sched.st.drain_dyn_dirty(&mut buf);
    for &(net, writer, seq) in &buf {
        k.arena.ch.dirty.insert(net as usize);
        // ENG-1: a VALUE-only mark is dirty membership alone (the engine's
        // `mark_heap_dirty`, one predicate).
        if !crate::state::heap_mark_is_event(seq) {
            continue;
        }
        k.arena.ch.stamp_author(net as usize, writer);
        k.arena.ch.stamp_staged(net as usize, seq);
    }
    k.scratch_dyn_dirty = buf;
}

/// The engine's `Scheduler::wait_went_false`, over this kernel's waiters and store.
#[inline(always)]
fn wait_went_false(k: &mut NativeKernel, r: NativeReady) -> bool {
    let now = k.sched.st.change_seq.get();
    match k.sched.woken_waits.take(r.proc, now) {
        Some(expr) if k.sched.st.many_units => wait_asks_again::<true>(k, r, expr),
        Some(expr) => wait_asks_again::<false>(k, r, expr),
        None => false,
    }
}

/// The engine's `Scheduler::ask_in_units`: each condition in its own process's time unit.
#[cold]
#[inline(never)]
fn ask_in_units(k: &mut NativeKernel, mut fires: Vec<bool>) -> Vec<bool> {
    for (wi, fire) in fires.iter_mut().enumerate() {
        let w = &k.waiters[wi];
        if let sim_ir::WaitCause::Expr { expr } = w.cause {
            *fire = truthy_for::<true>(k, w.proc, expr);
        }
    }
    fires
}

/// The condition `expr` of the sleeping process `proc`, in that process's time unit (the
/// engine's `Scheduler::truthy_for`). `UNITS` is `SimState::many_units`: the question is
/// asked at every wake, and a design of one unit compiles to the question alone.
#[inline(always)]
fn truthy_for<const UNITS: bool>(k: &mut NativeKernel, proc: u32, expr: u32) -> bool {
    use crate::exec::Kernel;
    if !UNITS {
        return k.k_truthy(expr);
    }
    let tmpl = k.act_template(proc);
    let left = crate::exec::enter_unit(k.sched.st, tmpl as usize);
    let now = k.k_truthy(expr);
    crate::exec::leave_unit(k.sched.st, left);
    now
}

#[inline(never)]
fn wait_asks_again<const UNITS: bool>(k: &mut NativeKernel, r: NativeReady, expr: u32) -> bool {
    use crate::exec::Kernel;
    let gone = !truthy_for::<UNITS>(k, r.proc, expr);
    if gone {
        k.k_suspend_on(r.proc, r.block, &sim_ir::WaitCause::Expr { expr });
    }
    gone
}

/// The engine's `propagate_changes` pass (b): in-body waiters.
///
/// Runs AFTER the static-sensitivity pass, as it does there, and pushes through
/// the same sorted insert — so a delta that wakes both an `always @(posedge clk)`
/// and a body parked on `@(posedge clk)` queues them in process order rather
/// than in "static first, in-body second" order.
///
/// A fired waiter is CONSUMED. `Level` and `Expr` re-arm by suspending again
/// when the resumed body reaches the wait a second time; `Edge` is one-shot by
/// nature. That is why there is no re-registration here — the engine has none
/// either, and adding one would fire a waiter the body never re-armed.
#[inline(always)]
fn fire_waiters(k: &mut NativeKernel, changed: &[crate::native::dirty::ChangedNet], gseq: u64) {
    if k.waiters.is_empty() {
        return;
    }
    if k.sched.st.many_units {
        fire_waiters_in::<true>(k, changed, gseq);
    } else {
        fire_waiters_in::<false>(k, changed, gseq);
    }
}

fn fire_waiters_in<const UNITS: bool>(
    k: &mut NativeKernel,
    changed: &[crate::native::dirty::ChangedNet],
    gseq: u64,
) {
    // Decide FIRST, mutate second: the fire test reads the arena (and, for
    // `Expr`, evaluates through it), which cannot happen while `waiters` is
    // being drained. Same shape as the engine, which pre-computes `expr_now`
    // and `level_fire` for exactly this reason.
    let after = k.sched.after(k.arena.ch.moves());
    // `take_changed` hands them over ascending; the edge arm looks a net up.
    debug_assert!(changed.is_sorted_by(|a, b| a.0 < b.0));
    let fires: Vec<bool> = k
        .waiters
        .iter()
        .map(|w| match &w.cause {
            // IN-BODY `@(sig)`: the engine's rule — a watched net in this
            // sweep's changed set whose last change was stamped AFTER the arm
            // (CHANGE SEQUENCE), not written by the waiter's own process. A
            // change that landed before the arm is below `arm_seq`, so it does
            // not re-fire the wait in its own arming slot; a glitch back to the
            // arm-time value after the arm is a change and does.
            // No changed-set scan: an in-body waiter arms after time 0, so the
            // sequence alone decides (the engine's `arm_seq > 0` arm) — O(1)
            // per net, where a scan of `changed` was quadratic (review §4.5.537
            // measured 2.0× on 800 waiters × 200 nets).
            sim_ir::WaitCause::Level { nets } => nets.iter().any(|&n| {
                after.change(n, w.arm_seq) && k.arena.ch.last_blocking_writer[n as usize] != w.proc
            }),
            // GLITCH: an in-body `@(posedge x)` fires from the intra-slot MASK,
            // so a pulse that returns to its old value still wakes the waiter.
            // SELF-RETRIG here is REACHABLE, unlike on the `Level` arm above:
            // `clk = ~clk; @(posedge clk);` leaves the mask set by the waiter's
            // own write, and without the guard the wait resumes on the edge it
            // just caused (measured — the design is in the adversarial set).
            // AFTER THE ARM: only an edge stamped after the wait began
            // (`Waiter::arm_seq`). Asked first: it is one load and false for most
            // waits, and spares them the look-up in `changed`.
            sim_ir::WaitCause::Edge { net, kind } => {
                after.edge(*net, *kind, w.arm_seq)
                    && changed.binary_search_by_key(net, |c| c.0).is_ok_and(|i| {
                        let (_, mask, wr) = changed[i];
                        crate::sched::edge_fires_slot(mask, *kind) && wr != w.proc
                    })
            }
            sim_ir::WaitCause::Expr { expr } if !UNITS => crate::exec::Kernel::k_truthy(k, *expr),
            // A static `Level` cannot be here — those live in the wake table —
            // and `Named`/`Fork` are refused by `body_is_walkable`.
            _ => false,
        })
        .collect();
    let fires = if UNITS { ask_in_units(k, fires) } else { fires };
    // What the conditions themselves wrote is no reason to ask them again (the engine's
    // sweep, same line).
    k.sched.st.objects_moved.set(false);
    if !fires.iter().any(|&f| f) {
        return;
    }
    let mut idx = 0usize;
    let mut woken: Vec<NativeReady> = Vec::new();
    k.waiters.retain(|w| {
        let fired = fires[idx];
        idx += 1;
        if fired {
            if let sim_ir::WaitCause::Expr { expr } = &w.cause {
                let stamp = k.sched.st.wait_wake_stamp(*expr);
                k.sched.woken_waits.note(w.proc, *expr, stamp);
            }
            if let Some(a) = k.sched.activities.get_mut(w.proc as usize) {
                a.next_slice = Some(crate::sched::Slice::fresh(gseq));
            }
            woken.push(NativeReady {
                seq: gseq + k.sched.wake_classes.resumed,
                // The activity id. Of a `fork` arm it can be that of one that has ended: not the
                // order of the text then.
                tie: w.proc,
                proc: w.proc,
                block: w.block,
            });
        }
        !fired
    });
    for r in woken {
        push_sorted_native(&mut k.active, r);
    }
}

/// Every `run` exit funnels through here so the buffered VCD records are
/// written before the kernel is dropped.
///
/// The nine return paths were audited and instrumented (0 losses across the
/// whole suite and 190 designs), but an audit is an argument and this is a
/// guard: `propagate` already contains an early return that skips its own
/// drain, and anything left behind would be a silently truncated waveform at
/// exit 0.
fn done(k: &mut NativeKernel, r: FinishReason) -> FinishReason {
    run_finals(k);
    k.drain_range_diags();
    debug_assert!(
        k.arena.ch.vcd_pending.is_empty(),
        "tier-3 run left VCD records unwritten"
    );
    r
}

/// Slice #5: the end-of-simulation `final` blocks (IEEE 1800 §9.2.3).
///
/// ⭐ The row this replaces said "the post-loop drain is not restated", and that
/// was the whole of it: `Scheduler::run_finals` runs each `final_procs` body
/// and flushes the postponed region after it, and tier-3 has both — the body
/// through `dispatch_body` (the same executor choice the region loop makes) and
/// the flush through `flush_postponed`, threaded since A5-b. No new machinery.
///
/// POSITION: the engine calls this AFTER `Scheduler::run` returns, for every
/// finish reason that run produced — including the delta limit — and NOT when
/// the t0 settle itself failed. `done` is the funnel every `run` exit but that
/// one goes through, so calling it here reproduces both halves.
///
/// ⚠️ The body's `Step` is DISCARDED, as it is in the engine: a `$finish` inside
/// a `final` block cannot change a finish reason that has already been decided,
/// and a second `final` still runs. That is the engine's shape (`let _ =
/// self.run_body(...)`), not an oversight.
fn run_finals(k: &mut NativeKernel) {
    if k.sched.st.final_procs.is_empty() {
        return;
    }
    let finals: Vec<u32> = k.sched.st.final_procs.iter().copied().collect();
    let ir = k.ir;
    for pid in finals {
        if (pid as usize) >= ir.processes.len() {
            continue; // defensive: stale side table, as in the engine
        }
        let entry = ir.processes[pid as usize].entry;
        let _ = dispatch_body(k, ir, pid, pid, entry);
        k.drain_range_diags();
        // …and flush whatever `$strobe`/`$monitor` the final body queued: the
        // postponed machinery is per-timestep and end-of-sim is the last one.
        flush_postponed(k);
    }
}

/// A8-b: the OBSERVED and REACTIVE regions (IEEE 1800 §4.4 / §16.4).
///
/// ⭐ Deferred assertions needed no machinery from this backend, only the two
/// REGIONS. §16.4.3 renders a deferred action's text at REACH — the message is
/// already a `String` when it is enqueued — so `mature_deferred` reads no net,
/// and the only store-bound line is the render inside `try_defer`, which
/// `dispatch_with` already threads.
///
/// Returns `Some(step)` when a matured deferred `$fatal`/`$finish`/`$stop`
/// terminates the run. Called where the engine's cascade calls it: after the
/// timestep's Active/Inactive/NBA buckets are empty and BEFORE the postponed
/// drain, Observed first, then Reactive.
fn mature_deferred(k: &mut NativeKernel, region: crate::DeferRegion) -> Option<Step> {
    if match region {
        crate::DeferRegion::Observed => k.sched.st.postponed.deferred_observed.is_empty(),
        crate::DeferRegion::Reactive => k.sched.st.postponed.deferred_reactive.is_empty(),
    } {
        return None;
    }
    let step = k.sched.mature_deferred(region);
    k.drain_range_diags();
    step
}

/// A5-b: the POSTPONED region (IEEE 1364-2005 §5.4), through this store.
///
/// `$strobe` renders at the settled point and `$monitor` re-renders when a
/// monitored VALUE changed — both of which read nets, and both of which read
/// the ENGINE's nets until the seam below. The captures themselves live in
/// `SimState::postponed`, one object both kernels borrow, so nothing needed a
/// second home; what needed threading was the render and the change compare.
///
/// The borrow split is `k_dispatch_systask`'s: the ARENA is handed over, not the
/// kernel, because the kernel holds `&mut Scheduler` and cannot lend both at
/// once. The arena is wrapped in `HeapRouted` one level down (by
/// `eval_expr_with`), which is what answers heap nets and calls.
fn flush_postponed(k: &mut NativeKernel) {
    let (sched, arena) = (&mut *k.sched, &k.arena);
    sched.flush_postponed_with(Some(arena));
    // A render can read out of range (`$monitor("%0d", mem[i])`), and the arena
    // can only COUNT that — the same third-producer problem `propagate` has.
    k.drain_range_diags();
}

fn finish_kind(k: &NativeKernel) -> FinishReason {
    if k.sched.st.had_fatal {
        FinishReason::Error
    } else {
        FinishReason::Finish
    }
}
