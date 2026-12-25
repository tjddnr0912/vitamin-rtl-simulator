//! Event scheduler: time wheel + IEEE-1364 stratified region queues
//! (Active → Inactive → NBA), deterministic ready ordering, the delta loop,
//! the infinite-delta cap, NBA sample/apply, and net-change propagation with
//! edge detection.

use std::collections::BTreeMap;
#[cfg(feature = "oracle")]
use std::rc::Rc;

use sim_ir::{EdgeKind, EdgeTerm, Lvalue, RegionTag, SensKind, Terminator, WaitCause};

use elaborate::{ForkModeTable, JoinMode};

use crate::builtins::{format_args_str, write_out};
use crate::eval::{EvalCtx, NetReader};
use crate::exec::{run_process, Kernel, Offsets, Step};
use crate::state::SimState;
use crate::value::Value;
use crate::DeferRegion;

// ---- split parts (mechanical refactor) ----
mod ca_delay;
mod kernel;
mod propagate;
mod run_loop;
mod scan_arm;
mod t0_hold;
mod wait_fork;
pub(crate) use scan_arm::*;
pub(crate) use t0_hold::T0Hold;
pub(crate) use wait_fork::*;

/// A schedulable process resume. `proc` is a runtime ACTIVITY id (index into
/// `Scheduler::activities`), NOT a declaration index: top-level processes seed
/// activities `0..nproc` 1:1, and `fork` APPENDS child activities (id ≥ nproc).
/// `tie` is the deterministic intra-region order key (doc-06 tie-break); for a
/// top-level activity it equals the declaration index, for a fork child it is the
/// composite of `(parent_tie, child_idx)` from [`compose_child_tie`].
///
/// `seq` is the SCHEDULING-ORDER key, and it sorts before `tie` ([`push_sorted`]
/// orders by `(seq, tie)`). A resume event — a `#d` / `#0` resume
/// (`schedule_resume`), a fork arm spawned now, a parent re-enqueued by its join
/// or `wait fork` — takes its own number from [`Scheduler::take_seq`] when it is
/// scheduled, so same-time resumes run in the order they were scheduled (both
/// oracles, `cli/tests/same_time_resume_order.rs`). A wake group shares ONE
/// number, so within the group `tie` (declaration order) decides: the time-0
/// seeds, and every process woken between two batch takes (all propagate
/// passes of one delta, including a continuous-assign hop and a `#0` landing)
/// carry `Scheduler::wake_seq`. A `Ready` stored by value in `net_to_edge` or a
/// `Waiter` carries a stale `seq`; the wake overwrites it and never reads it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ready {
    pub seq: u64,
    pub tie: u32,
    pub proc: u32,
    pub block: u32,
}

/// The `wait (expr)` wakes that have not reached their turn, by activity: the condition,
/// and what stood in `SimState::change_seq` when the sweep woke it (`u64::MAX` for a
/// condition of `SimState::heap_waits`, whose reads no net change stamps). A slot per
/// activity, no tree: a design that waits on nets pays a store at the wake and a load at
/// the turn. An activity waits on one thing at a time and every wake reaches a dispatch,
/// a killed activity's too, so a slot never outlives its wake.
#[derive(Default)]
pub(crate) struct WokenWaits {
    /// `(expr, stamp)`; `expr == u32::MAX` is an empty slot.
    slots: Vec<(u32, u64)>,
    live: usize,
}

impl WokenWaits {
    #[inline(always)]
    pub(crate) fn is_empty(&self) -> bool {
        self.live == 0
    }

    #[inline(always)]
    pub(crate) fn note(&mut self, proc: u32, expr: u32, stamp: u64) {
        let at = proc as usize;
        if at >= self.slots.len() {
            self.slots.resize(at + 1, (u32::MAX, 0));
        }
        let slot = &mut self.slots[at];
        self.live += usize::from(slot.0 == u32::MAX);
        *slot = (expr, stamp);
    }

    /// The condition `proc` was woken from, if something may have changed what it reads
    /// since: `now` is the change sequence at its turn.
    #[inline(always)]
    pub(crate) fn take(&mut self, proc: u32, now: u64) -> Option<u32> {
        let slot = self.slots.get_mut(proc as usize)?;
        let (expr, stamp) = *slot;
        if expr == u32::MAX {
            return None;
        }
        slot.0 = u32::MAX;
        self.live -= 1;
        (stamp == u64::MAX || stamp != now).then_some(expr)
    }
}

/// Per-activity private state. Top-level processes are pre-seeded 1:1 with
/// `ir.processes`; fork children are appended (id ≥ `ir.processes.len()`). The
/// arena only ever GROWS — ids are never reused or reindexed — so any `Ready`
/// stored by value in `wheel`/`waiters`/`net_to_edge` stays valid after a later
/// fork appends.
/// Round-14 V3/V4: one entry on an activity's suspendable-task call-stack. While the
/// stack is non-empty, `run_process` executes the TOP frame's task CFG (from the global
/// `ir.blocks` arena at `bb`) instead of the base process body — so a `Delay`/`Wait` in
/// a task body suspends the whole activity (the stack is preserved on the `Activity`).
/// `Return` pops the frame, copies `out_binds` to the caller's lvalues, and resumes the
/// parent at `ret_bb`.
pub(crate) struct FrameRec {
    /// The suspendable task's `FuncId` (index into `func_table` / `ir.funcs`).
    pub callee: u32,
    /// Current block in `ir.blocks` for this frame.
    pub bb: u32,
    /// Where the PARENT resumes on `Return`: a base-process-local block id when this is
    /// the only frame (parent is the process), else a global `ir.blocks` id (parent is a
    /// task frame). The pop site interprets it by whether the stack is then empty.
    pub ret_bb: u32,
    /// `(callee out-/inout-slot, caller lvalue)` — copied out at `Return`.
    pub out_binds: Vec<(u32, sim_ir::Lvalue)>,
    /// Round-14 V3/V4 Phase 3: this frame's AUTOMATIC window while the activity is
    /// SUSPENDED. During execution the window lives on the shared `frame_stack` (top =
    /// current, `None` here); on a `Delay`/`Wait` in this frame it is STASHED here
    /// (popped off `frame_stack`) so interleaving activities can't corrupt the shared
    /// stack, and RESTORED (pushed back) when the activity resumes. `None` for a static
    /// callee (its slab lives in `static_store`, not `frame_stack`). Stage-2 fork-in-frame:
    /// a `WindowSlot::Shared(h)` here is a Case-B task frame (parent) or its fork arm — the
    /// stashed slot is just the arena handle; the window data stays in `frame_windows`.
    pub window: Option<crate::state::WindowSlot>,
    /// T1-9: this activation's frame-local dyn-array STASH — the heap objects the OUTER
    /// activation held in those net-keyed slots, taken at entry and put back at `Return`.
    ///
    /// It lives HERE, on the per-activity call stack, rather than on a shared stack,
    /// because a suspendable frame's entry and exit are separated by arbitrary scheduler
    /// activity: A can enter this task, suspend, let B enter the SAME task, then resume
    /// and exit first. A shared stack would hand A back B's array. Riding the call stack
    /// makes the lifetime exactly the activation's, which is what the stash means.
    ///
    /// Empty for the overwhelming majority of frames (a callee with no dyn-array local).
    ///
    /// While the activity waits it holds this activation's OWN arrays and the heap has the
    /// outer contents back (`frame_window::stash_windows_in`). A frame that forked shares it
    /// with its arms.
    pub dyn_stash: crate::state::DynStash,
    /// Is this frame off the shared engine state (window, arrays, `%m` scope, depth count)? Set by
    /// `frame_window::stash_windows_in`, cleared by its inverse. `window` cannot tell: a
    /// callee without automatic slots has none.
    pub suspended: bool,
    /// Is this a fork ARM frame (built by `exec_fork` for an in-frame fork), as opposed
    /// to a real CALLEE frame pushed by a `Call`?
    ///
    /// Load-bearing, not cosmetic: the child-completion intercept compares this frame's
    /// `bb` against the barrier's `join_bb`, and the two live in DIFFERENT numbering
    /// spaces unless the frame is an arm. An arm's `bb` and an in-frame fork's `join_bb`
    /// are both global `ir.blocks` ids; a callee frame's `bb` is a global id while a
    /// TOP-LEVEL fork's `join_bb` is a process-local block index. Without this flag a
    /// plain `fork tk(1); tk(2); join` — where each child merely CALLS a suspendable task
    /// — also reached the intercept with `call_stack.len() == 1`, and any numeric
    /// collision between the two spaces killed the child mid-task: its remaining body
    /// vanished at exit 0 and `exit_arm_frame` tore down a window that was not an arm's.
    pub is_arm: bool,
}

pub(crate) struct Activity {
    /// Round-14 V3/V4: suspendable-task call-stack. Empty for the overwhelming majority
    /// of activities (the base process runs directly); non-empty only while inside a
    /// suspendable task call. `run_process` reads the top frame's CFG when non-empty.
    pub call_stack: Vec<FrameRec>,
    /// Index into `ir.processes` for the body/sensitivity TEMPLATE this activity
    /// runs. Multiple activities may share a template (a child runs a different BB
    /// sub-chain of the SAME `body` Vec as its parent).
    pub template: u32,
    /// Deterministic ordering key (top-level: == template; child: composite).
    pub tie: u32,
    /// If this activity is a fork child, the barrier id it reports completion to.
    /// `None` for top-level processes.
    pub join_ref: Option<u32>,
    /// Role bit: is this a spawned fork child? Children never re-arm.
    pub is_child: bool,
    /// Completion-report guard: set true the FIRST time this child reaches its
    /// barrier's join_bb. A second report is an internal error (double-decrement).
    /// Always `false` for top-level activities.
    pub reported: bool,
    /// P2-E `disable fork`: a killed descendant. Stale queue/waiter/wheel
    /// entries survive; the single dispatch choke (`run_body`) drops them.
    pub dead: bool,
    /// v8 `wait fork`: when `Some`, this (parent) activity is parked until all
    /// its outstanding immediate children report completion. `None` otherwise.
    pub wait_fork: Option<WaitForkPark>,
    /// `true` while this activity is SUSPENDED MID-BODY — it has run from its
    /// `entry` and hit a blocking control (`#delay` / `wait` / `@(...)` /
    /// `fork` / `wait fork`) without yet reaching `Return`. An edge-sensitive
    /// `always`'s permanent `net_to_edge` entry must NOT re-trigger it from
    /// `entry` while busy (IEEE: a process is not re-entered until it completes
    /// and re-arms). Set on `Step::Suspended`, cleared on `Step::Done`. In-body
    /// waiter wakes (the `resume` block) are unaffected — only the static
    /// top-sensitivity re-fire is gated.
    pub busy: bool,
    /// Incarnation counter for this activity SLOT (§16.4 deferred-assert keying):
    /// bumped each time the slot is re-issued to a new fork child via
    /// `free_activities`. Distinguishes a completed activation's pending deferred
    /// report from a later activation that recycled the same `aid`. Top-level
    /// processes never recycle, so their generation stays 0.
    pub gen: u32,
    /// Does this activity hold a LIVE static level waiter — one `arm_sensitivity`
    /// pushed and nothing has consumed since? It is the "idle at its top" an
    /// `always_comb`'s implicit time-0 pass asks for (`take_t0_trigger`, §4.5.584).
    /// At most one waiter may exist, as native's `WakeTable::level_armed` is one
    /// bool per process. Set where `arm_sensitivity` pushes; cleared where the
    /// waiter is consumed (`propagate_changes`' retain, `take_t0_trigger`, the
    /// test-only consume). While it is set, a re-arm refreshes that waiter's
    /// `arm_seq` instead of pushing.
    pub static_level_live: bool,
    /// Generation of this activity's static level waiter. `take_t0_trigger`
    /// retires the live waiter in O(1) by bumping it: a static waiter whose `gen`
    /// differs is stale — it never fires, and `propagate_changes` drops it
    /// (`Scheduler::n_stale_static`). Removing it in place scanned every waiter
    /// per trigger, quadratic in the number of `always_comb` blocks at time 0.
    pub static_gen: u32,
    /// CHANGE SEQUENCE at which this edge-sensitive `always` last came back to its
    /// event control from a body that had SUSPENDED (0: never). Its `net_to_edge`
    /// entry is permanent, so without this an edge made earlier in the batch the
    /// body returned in started it again: `always @(posedge clk) begin #5; #5; … end`
    /// ran on every edge where IEEE 1800-2017 §9.4.2 gives it every second one. A
    /// body that never suspended needs no stamp: the cluster marker
    /// (`scratch_edge_seen`) already keeps it from a second start. A return beside a
    /// tied writer is stamped at the batch's start (`Scheduler::return_is_tied`).
    pub edge_arm_seq: u64,
    /// The helper of `a <= @(ev) b;` waits from the moment the ASSIGNMENT ran
    /// (IEEE 1800-2017 §9.4.5), and it runs only after the assigning body yields:
    /// `a <= @(posedge c) 1; c = 1;` takes that edge (both oracles). This is where
    /// a wait of the assigning body itself would begin; the helper's first wait
    /// consumes it. `None` for every other activity: an arm the user forked begins to
    /// wait when it runs.
    pub spawn_arm: Option<u64>,
    /// The cohort of the slice this activity ran last (`Scheduler::tied_writer`).
    pub cohort: u64,
    /// The cohort of its next slice, set by whoever schedules it; 0: none was handed
    /// on, the slice takes its `Ready::seq` (a wake group's number, or its own).
    pub next_cohort: u64,
}

/// The first wait of a helper `a <= @(ev) b;` spawns, or `None` for a user's `fork`.
/// The elaborator marks the helper by listing the join block itself as a second
/// child, an arm no source `fork` can spell (an empty arm has a block of its own).
/// It is not an activity: [`Scheduler::exec_fork_into`] drops it.
pub(crate) fn event_nba_helper<'i>(
    ir: &'i sim_ir::SimIr,
    template: u32,
    in_frame: bool,
    children: &[u32],
    join: u32,
) -> Option<&'i WaitCause> {
    let [entry, mark] = children else {
        return None;
    };
    if *mark != join {
        return None;
    }
    let blocks = if in_frame {
        &ir.blocks
    } else {
        &ir.processes[template as usize].body
    };
    match &blocks.get(*entry as usize)?.term {
        Terminator::Wait { cond, .. } => Some(cond),
        _ => None,
    }
}

/// A process blocked on `wait fork;` (IEEE §9.6.1) — parked until all of its
/// outstanding forked children report completion. Tracked directly on the
/// parent activity (not a `JoinBarrier`) because the cumulative child set spans
/// every prior `fork ... join_none` / surplus `join_any` child, which report to
/// their OWN barriers; the count here is decremented by `on_child_complete`.
pub(crate) struct WaitForkPark {
    /// Continuation BB where the parent resumes once `outstanding` hits 0.
    pub resume_bb: u32,
    /// Count of the parent's still-running immediate children.
    pub outstanding: u32,
}

/// One live fork's join barrier.
pub(crate) struct JoinBarrier {
    /// Activity id of the parent that is (or will be) blocked here.
    pub parent: u32,
    /// The join convergence BB (Fork.join), in the parent's template body. Used as
    /// the child-completion sentinel; NEVER fetched as a real block.
    pub join_bb: u32,
    /// Parent's continuation BB (Fork.resume_bb), in the parent's template body.
    pub resume_bb: u32,
    /// Join mode recovered from the elaborate side table.
    pub mode: JoinMode,
    /// Count of children that have NOT yet reached the join.
    pub outstanding: u32,
    /// Has the parent already been resumed past this barrier? (fire-once guard.)
    pub fired: bool,
}

/// A pending nonblocking LHS update: RHS sampled in Active, applied in NBA.
/// An NBA update's destination.
///
/// The queue outlives the activation that pushed it, so the destination must be OWNED —
/// and `Lvalue` owns a `Vec<LvalChunk>`, which made every nonblocking assignment a
/// malloc at push and a free at apply. On picorv32 + testbench (40000 cycles) that is
/// 2,474,446 allocation pairs, and the free side alone measured 25.8 ms of the NBA
/// region's 117 ms.
///
/// Measured on the same run: 2,463,015 of those 2,474,446 updates — **99.5%** — are a
/// SINGLE chunk. `One` stores that chunk by value, so the overwhelmingly common
/// nonblocking assignment allocates nothing at all. `Many` keeps the old owned `Lvalue`
/// for a concat LHS (`{a,b} <= x`).
pub(crate) enum NbaLhs {
    One(sim_ir::LvalChunk),
    Many(Lvalue),
}

impl NbaLhs {
    /// Take an owned destination from a borrowed one, allocating only for a concat LHS.
    pub(crate) fn of(lhs: &Lvalue) -> Self {
        match lhs.chunks.as_slice() {
            [c] => NbaLhs::One(c.clone()),
            _ => NbaLhs::Many(lhs.clone()),
        }
    }
}

pub(crate) struct NbaUpdate {
    pub seq: u64,
    pub lhs: NbaLhs,
    pub sampled: Value,
    /// Per-chunk `(bit-offset, array-word)` sampled in the ACTIVE region when the
    /// `<=` executed (so `a[i] <= x; i = i+1;` / `m[k] <= x;` use the OLD `i`/`k`),
    /// one per `lhs.chunks`.
    pub offsets: Offsets,
}

/// One simulation time's three region buckets. Active/Inactive hold process
/// resumes + continuous-assign re-evals; NBA holds sampled updates.
#[derive(Default)]
struct SlotQueues {
    active: Vec<Ready>,
    inactive: Vec<Ready>,
}

/// A process suspended on a Wait condition.
struct Waiter {
    cause: WaitCause,
    ready: Ready,
    /// `true` for an IN-BODY `@(sig)`/`@(*)`/`@(posedge x)`/`wait(e)` registered by
    /// `suspend_on`; `false` for a STATIC always/comb sensitivity registered by
    /// `arm_sensitivity`. Read where a static waiter is consumed, to clear its
    /// activity's `static_level_live`, and by `arm_sensitivity` to find the one
    /// live static waiter it refreshes.
    in_body: bool,
    /// CHANGE SEQUENCE at ARM time (`SimState::change_seq`): a LEVEL waiter
    /// fires only on a change stamped AFTER it, so a write that landed before
    /// the wait armed — the t0 settle before an in-body `@(sig)` suspended, or a
    /// write made earlier in the same Active batch before a static level waiter
    /// ran and re-armed — is not its event. A static waiter armed at time 0
    /// carries 0, so the settle's changes (stamped before any arming) reach it;
    /// the initializers' nets are reset to 0 by the rollback, so they do not.
    /// Both oracles print one line for `always @(a) s = 0;` beside `always @(s)
    /// …` when one batch writes `a` and `s`. (Before: an in-body level wait
    /// compared the net with its arm-time VALUE — blind to a glitch back to that
    /// value and to heap content — and a static level waiter read the whole
    /// batch's dirt.)
    ///
    /// An in-body EDGE wait uses it against the sequence of the net's last edge of
    /// its kind (`SimState::last_edge_seq`), IEEE 1800-2017 §9.4.2: `@(negedge clk);
    /// #5; @(posedge clk);` under `always #5 clk = ~clk` resumes at the edge, after
    /// the clock, and waits for the next one (both oracles). Until then an edge wait
    /// fired from the slot's mask alone, so it took the edge it had just missed. The
    /// rule needs same-time resumes in SCHEDULING order (`Ready::seq`): tried while
    /// they still ran in declaration order, it moved a stimulus that resumes ahead
    /// of the clock by a cycle. Where that order is still declaration order, inside a
    /// wake group and at time 0, `Scheduler::arm_point` decides.
    arm_seq: u64,
    /// A static waiter's `Activity::static_gen` when it was pushed (an in-body
    /// waiter's is 0 and never read): it is live only while the two agree.
    gen: u32,
}

/// What an `always_comb` / `always_latch`'s implicit time-0 pass does when its turn
/// comes (`Scheduler::take_t0_trigger`, `native::wake::WakeTable::take_t0_trigger`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum T0Trigger {
    /// Run the pass now: the block is idle at its top (its waiter, now consumed, was
    /// armed, or it has no read set).
    Run,
    /// Run the pass now IN PLACE OF the block's pending wake: woken and not yet run,
    /// its start waits in the Active queue and is removed from there before the
    /// queue next runs, so the block runs once, in the trigger's slot.
    RunSuperseding,
    /// Drop it: the block is running, suspended inside its body, or stopped at
    /// `$finish`.
    Drop,
}

/// One INERTIAL-delay continuous-assign write: `(cont-assign index,
/// generation, lhs, value, per-chunk (offset, word))`. Applied when the
/// simulation reaches the scheduled tick IF the generation still matches
/// `ca_slot[ci].gen` — a later RHS change bumps the generation, so the stale
/// pending write is silently dropped (IEEE inertial pulse filtering: a pulse
/// narrower than the delay never reaches the LHS; iverilog-pinned live).
type DelayedWrite = (u32, u64, Lvalue, Value, Offsets);

/// ENG-1c r4: one per-cont-assign record for the delayed decision: the schedule
/// generation, the raw right-hand side of the last visit that decided (`None`
/// before the first decision and after a deferred one), and what the decision
/// compares (`CaDest`). One table, so the scheduler keeps its size.
pub(crate) struct CaSlot {
    pub(crate) gen: u64,
    pub(crate) rhs_seen: Option<Value>,
    pub(crate) dest: CaDest,
}

/// What a DELAYED continuous assignment's IEEE 1800-2017 §10.3.3 decision compares
/// (`Scheduler::schedule_delayed_cas`), decided once per cont-assign in
/// `Scheduler::new` from its left-hand side: both predicates it asks
/// (`SimState::ca_static_dest`, `SimState::real_dest`) read only tables filled
/// before the scheduler exists (`dyn_is_handle`, `class_is_handle`, the nets'
/// `is_real`), none written after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaDest {
    /// Not a destination a continuous assignment may write (`ca_static_dest`
    /// false: a dynamic-array element, a class property): the right-hand side
    /// itself, bitwise.
    Rhs,
    /// The store image (`SimState::store_image`), bitwise.
    Image,
    /// The store image of a real destination, as reals (`value::real_values_same`).
    RealImage,
}

/// V2A-frame (§4.5.173): a frame task call's copy-ins, split by kind — scalar
/// `(formal slot, evaluated value)` pairs and dynamic-array snapshot `(formal slot,
/// caller source net)` pairs. See [`Scheduler::split_frame_in_binds`].
pub(crate) type FrameInBinds = (Vec<(u32, Value)>, Vec<(u32, u32)>);

pub(crate) struct Scheduler<'a, 'ir> {
    pub st: &'a mut SimState<'ir>,
    /// Current time's Active/Inactive buckets.
    cur: SlotQueues,
    /// The implicit time-0 passes of every `always_comb` / `always_latch` (IEEE
    /// 1800 §9.2.2.2), queued at seeding with the seed `seq`, tie order. Taken by
    /// the first Inactive promotion at time 0, where each runs as a batch of its
    /// own, followed by a settle, before the promoted `#0` resumes (`run`). Empty
    /// from then on.
    t0_implicit: Vec<Ready>,
    /// NBA region (applied as a batch when Active+Inactive empty).
    pub(crate) nba: Vec<NbaUpdate>,
    /// The `Lvalue` `apply_nba` lends to a single-chunk update so it can call the
    /// `&Lvalue` write funnel without the update having carried a heap `Vec` here. Its
    /// one-element allocation is made once and reused for the whole run.
    nba_scratch_lhs: Lvalue,
    nba_seq: u64,
    /// The next scheduling-order number (`Ready::seq`), handed out by
    /// [`Scheduler::take_seq`]. The tier-3 kernel draws from this same counter
    /// through its `sched`, so both loops number one run's events alike.
    next_seq: u64,
    /// The current wake group's `seq`: every wake push (both propagate passes,
    /// the tier-3 `propagate` / `fire_waiters`) carries it. Refreshed from
    /// `take_seq` at three points only — after the time-0 seeding, at every
    /// batch take, and at time advance right after `now` moves (before the
    /// delayed-assign landing and the wheel drain) — so a `#0` resume promoted
    /// in the same delta (its `seq` taken when the `#0` ran) sorts after that
    /// delta's wakes, and a wake the advance-path landing causes sorts after
    /// the tick's wheel resumes (scheduled earlier). Tier-3 reads it through
    /// `sched`.
    pub(crate) wake_seq: u64,
    /// `Ready::seq` of the time-0 seeds: a body that starts with it is of the cohort
    /// of the start (`COHORT_START`).
    start_seq: u64,
    /// The cohort of the slice that is running ([`Scheduler::begin_slice`]).
    cur_cohort: u64,
    /// `SimState::change_seq` when the running batch was taken. A wait stamped with
    /// it takes the edges this batch has made so far ([`ArmPoint::BatchStart`]).
    pub(crate) batch_start: u64,
    /// Resume events made runnable at `now` by the body that is running: fork
    /// arms in arm order (`exec_fork`), and a parent resumed by its join or
    /// `wait fork` (`on_child_complete`). The batch loop splices them in right
    /// after that body yields, ahead of the rest of the batch and of the
    /// post-batch wakes (both oracles: a parent runs past `join_none` first,
    /// then its arms, then the next queued process; a joined parent runs before
    /// the wake its last child's write caused). Made outside a batch, they move
    /// into `cur.active` at the region cascade's top.
    spawned: Vec<Ready>,
    /// The native-eval evaluation stacks, allocated once and reused for every program
    /// run (`NativeScratch`). Interior-mutable because `eval_native` is on the `&self`
    /// read path.
    native_scratch: std::cell::RefCell<crate::native_eval::NativeScratch>,
    /// NATIVE CODEGEN (option A, `jit` feature): the cranelift module and the per-program
    /// compile results, keyed by program address. A `None` entry means "tried and
    /// refused" — it must be remembered, or every run would re-attempt the compile.
    #[cfg(feature = "jit")]
    jit: std::cell::RefCell<Option<crate::jit::JitEngine>>,
    /// Body-level compile results, keyed by process template.
    #[cfg(feature = "jit")]
    jit_bodies: std::cell::RefCell<std::collections::BTreeMap<usize, Option<crate::jit::BodyFn>>>,
    /// Future events keyed by absolute tick.
    wheel: BTreeMap<u64, Vec<(RegionTag, Ready)>>,
    /// Processes blocked on Wait conditions.
    waiters: Vec<Waiter>,
    /// The waited nets that are copies of another net, with the assigns that make
    /// them so ([`Scheduler::catch_up_copy`]). Both kernels read this one.
    pub(crate) arm_copies: crate::alias::ArmCopies,
    /// WAITER-POOL p2: running counts of `Expr`/`Level` waiters in `waiters`,
    /// maintained exactly at the two push sites (`suspend_on` Expr, `arm_
    /// sensitivity`/`suspend_on` Level) and the single `propagate_changes`
    /// `retain` removal. When a count is 0 the matching `retain` match-arm
    /// cannot fire, so `propagate_changes` skips building the corresponding
    /// `expr_now`/`level_fire` precompute buffer entirely — an all-`Edge`
    /// design (every flop `always @(posedge clk)`, no `wait(expr)`/`@*`) pays
    /// nothing for those scans. Byte-identical: the skipped buffer was unused.
    n_expr_waiters: usize,
    n_level_waiters: usize,
    /// Activities a sweep woke from a `wait (expr)` and that have not run since
    /// ([`Scheduler::wait_went_false`]). Both kernels use this one.
    pub(crate) woken_waits: WokenWaits,
    /// Static level waiters retired by `take_t0_trigger` (a bumped
    /// `Activity::static_gen`) and not yet dropped by `propagate_changes`, which
    /// checks staleness only while this is non-zero.
    n_stale_static: usize,

    /// Activity id currently executing a body (set by `run_body`, the single
    /// dispatch choke) — `disable fork` kills THIS activity's descendants.
    cur_aid: u32,
    /// net → edge-sensitive process resumes.
    /// DIRTY-SETTLE: continuous assigns that must be re-evaluated on EVERY settle
    /// pass because `levelize::ca_deps` could not certify them skippable (a delayed
    /// assign, a multi-driver member, an impure RHS, or a heap-handle dependency whose
    /// contents can move without the handle net changing). Ascending, so the union with
    /// the dirty worklist stays in declaration order.
    /// CONT-ASSIGN NATIVE: one pre-compiled native program per continuous assign, or
    /// `None` where `try_compile` refused. Continuous assigns are the one evaluation the
    /// bytecode backend never touched — they are not process bodies — and on a real
    /// design the settle is the largest block the backend leaves alone (measured on
    /// picorv32 + testbench: bodies 3762 -> 2171 ms under the VM while the settle stayed
    /// at ~1090 ms, 23.4% of the run).
    ///
    /// Compiled in EXACTLY the context `eval_for_lvalue` uses — `lvalue_width(lhs)`
    /// widened by the RHS self-width, signedness from the RHS — which is the same
    /// (context, program) pairing the body path's `Op::EvalNative` uses and the P5 gate
    /// already locks.
    ca_native: Vec<Option<crate::native_eval::NativeProg>>,
    ca_always: Vec<u32>,
    net_to_edge: Vec<Vec<(EdgeKind, Ready)>>,
    /// Per-activity private state. `index == Ready.proc` (activity id). Seeded 1:1
    /// with `ir.processes` at t0; fork appends children (append-only, never reused).
    pub(crate) activities: Vec<Activity>,
    /// Live fork join barriers. `index == JoinBarrier id` (a child's `join_ref`).
    /// Slots are RECYCLED through `free_barriers` once every child has reported
    /// (P3-1) — no live reference can outlast that point, so no ABA.
    barriers: Vec<JoinBarrier>,
    /// P3-1 free lists: completed fork-child activity slots / fully-drained
    /// barrier slots, recycled by the next `exec_fork`. Without these a
    /// `forever fork … join_none` loop grows both arenas O(timesteps)
    /// (~800 MB over 10M cycles). Determinism: the free-list state is a pure
    /// function of the (deterministic) execution, and ids are internal — VCD/
    /// stdout bytes are unchanged (P5 gate + corpus enforce).
    free_activities: Vec<u32>,
    free_barriers: Vec<u32>,
    /// Join-mode side table from elaborate, keyed `(template, join_bb)`.
    fork_modes: ForkModeTable,
    /// Last RHS value seen per cont-assign — only used by DELAYED `assign #d`
    /// (change detection, so a delayed write schedules once per RHS change).
    last_ca: Vec<Option<Value>>,
    /// S1: last value this cont-assign actually DROVE onto the net (the gate's
    /// own output node — a superseded/inertially-cancelled pending write never
    /// updates it). This is the baseline for the per-bit rise/fall/turnoff delay
    /// (IEEE 1364 §7.14: a transition's delay is measured from the value the net
    /// CURRENTLY holds, not the previous RHS — they differ on inertial supersede).
    last_ca_drv: Vec<Option<Value>>,
    /// Per-cont-assign delayed-decision record (`CaSlot`): `gen`, the schedule
    /// generation — bumped on every new RHS change, invalidating any pending
    /// write carrying an older generation (the inertial cancel; see
    /// `DelayedWrite`); `rhs_seen`, the raw right-hand side the last decision was
    /// made on; `dest`, what the decision compares (`CaDest`).
    ca_slot: Vec<CaSlot>,
    /// MULTI-DRIVER: nets driven by ≥2 cont-assigns that are ALL whole-net,
    /// non-delayed targets → `(net, driver cont-assign indices, resolution kind)`.
    /// kind 0=WIRE (z yields; equal keeps; conflict→x), 1=WAND (wired-AND),
    /// 2=WOR (wired-OR) — z is the identity for all three. Settled by per-bit
    /// 4-state resolution instead of last-write-wins. Empty for every single-driver
    /// design ⇒ byte-identical (multi-driver was E3001-rejected before). Partial/
    /// dynamic/array/delayed overlaps stay E3001 (whole-net buses are the v1 scope).
    md_nets: Vec<(u32, Vec<usize>, u8)>,
    /// MULTI-DRIVER: per-cont-assign flag — this driver is a member of an
    /// `md_nets` group, so the per-driver individual write in `settle_cont_assigns`
    /// is SKIPPED (the net is written once by the resolution instead).
    ca_md: Vec<bool>,
    /// Per-cont-assign flag: a DELAYED driver that is the SOLE cont-assign driver
    /// of every net its lhs touches. Only such a driver gets the initial-X drive
    /// during `[0, d)` (its output register holds x until the first delayed write
    /// lands). A delayed driver sharing a net with ANY other cont-assign is
    /// excluded — the every-delta X-drive would otherwise fight a concurrent
    /// undelayed driver and spin the delta budget (`ca_md` does NOT catch this:
    /// a delayed ci is never a `ca_md` member, and a dynamic/array-element overlap
    /// is a deliberate E3001 blind spot). Non-sole delayed nets keep the pre-fix
    /// undriven-z during the window (safe: byte-identical to before this fix).
    delayed_sole: Vec<bool>,
    /// Bit 0 of every edge-target net before the time-0 settle (dense, indexed
    /// by net; `Z` where the net is not an edge target). Taken by `settle_t0`,
    /// read once by `arm_processes` to rebuild the time-0 edge masks
    /// (`crate::t0_edge`). Empty until then.
    t0_b0: Vec<sim_ir::FourState>,
    /// The ascending cont-assign indices that carry a `#d` delay — i.e. exactly
    /// the set `schedule_delayed_cas` acts on.
    ///
    /// ⭐ This exists because the question is answered at ELABORATE time and was
    /// being re-asked at runtime. `schedule_delayed_cas` ran
    /// `for ci in 0..cont_assigns.len()` and dropped all but the delayed ones,
    /// once per settle — and a settle happens per delta, not per timestep.
    /// Measured on picorv32/200k: **1,400,006 settles x 199 assigns =
    /// 278.6M iterations, of which 0 did anything** (that design has no delayed
    /// assign at all), and the scan alone was **7.2% of the whole run**. The IR
    /// is immutable for the life of a `Scheduler`, so the set is a constant.
    ///
    /// ⚠️ NOT free in the worst case, and the number is known. The indirection
    /// costs ~3 retired instructions per DELAYED iteration and saves ~3.3 per
    /// skipped one (measured with `/usr/bin/time -l`, which unlike wall clock
    /// resolves a 0.3% delta: 0/200 delayed −2.29%, 100/200 −0.16%, 200/200
    /// +0.36%, 400/400 +0.36%, against an inert layout control at +0.007%). So
    /// **break-even is around half the assigns being delayed**, and a design
    /// where every cont-assign carries a `#d` pays ~+0.4%. Real RTL is far below
    /// that line (picorv32: 0 of 199) — but "always free" would be false.
    delayed_ca_idx: Vec<u32>,
    /// Pending inertial-delay cont-assign writes, keyed by absolute apply tick.
    delayed_ca: BTreeMap<u64, Vec<DelayedWrite>>,
    /// Transport NBAs (`q <= #d v`, v5 increment A): updates due at a FUTURE
    /// tick's NBA region. Drained into `nba` when time advances to the key;
    /// `apply_nba`'s global-seq sort keeps statement order across both paths.
    delayed_nba: BTreeMap<u64, Vec<NbaUpdate>>,
    delta_count: u64,
    max_deltas: u64,
    /// A `$finish` reached in the Active region ends the run at the END of its
    /// time step, not at the statement: the processes already woken in the
    /// step, the pending `#0` and NBA updates and everything they wake still run
    /// (iverilog and verilator both do; verilator runs the whole `eval`, iverilog
    /// keeps draining the slot's events). The `Step::Finish` arm latches this and
    /// the loop's stable point consumes it; `st.finished` stays false until
    /// then so the batch-top poll does not cut the drain short. Read by both
    /// kernels (`sched/run_loop.rs`, `native/run.rs`).
    pub(crate) finish_pending: bool,
    /// TIME-0 PHASES of the delayed continuous-assign lane (the measurement is
    /// in `crate::t0_edge` and `cli/tests/zero_delay_cont_assign.rs`).
    ///
    /// `pre_init` is true while the first structural settle runs BEFORE the
    /// declaration initializers, and only in a design that has some: a
    /// RUNTIME delay (`ca_delay_exprs`) read there is a phantom — `int dv = 5;`
    /// still holds its default — so such an assign is neither scheduled nor
    /// landed until the initializer re-settle, whose `schedule_delayed_cas`
    /// visits every delayed assign with the real values.
    ///
    /// `armed` turns true once `arm_processes` / `arm_t0` has queued the first
    /// Active batch. Until then a delayed write whose EFFECTIVE delay is zero
    /// (`#0`, `#(ZP)`, the zero side of a rise/fall pair, a runtime value of 0)
    /// lands inside the settle like an undelayed driver (the landings
    /// `schedule_delayed_cas` hands back once the fixpoint has converged):
    /// both oracles read `assign #0 w = 1'b1;` as 1 before any process runs,
    /// give it no time-0 posedge, and print the level line once. Afterwards a
    /// zero-delay write is an Inactive-region event of its time step, delivered
    /// at the `#0` promotion of both run loops.
    pub(crate) pre_init: bool,
    pub(crate) armed: bool,
    /// The time-0 hold of the continuous assigns that reach an effectful call (ROADMAP
    /// §2 🆕 AB): which ones, their release waves, and whether the hold is still on.
    /// Built once here, read by both settle loops; the rule and its measurements are
    /// in `sched::t0_hold`.
    pub(crate) t0_hold: Box<T0Hold>,
    /// Body-step budget — see `SimOpts::max_body_steps`. Separate from `max_deltas`
    /// because it answers a different question: not "did the scheduler reach a
    /// fixpoint" but "has ONE activation run this long without suspending".
    max_body_steps: u64,
    time_limit: Option<u64>,
    /// Scratch buffers reused across `propagate_changes` calls (take/restore —
    /// the alternative per-call `Vec::new` allocates on every delta).
    scratch_changed: Vec<u32>,
    /// HEAP-WAKE: per-sweep `(handle net, author)` buffer for
    /// `SimState::drain_dyn_dirty`. Taken/restored like every other scratch here
    /// so a heap-free design pays no allocation.
    scratch_dyn_dirty: Vec<(u32, u32, u64)>,
    /// GLITCH/SELF-RETRIG: per-changed-net `(net, slot_edge_mask, blocking_writer)`.
    /// `mask` = the net's intra-slot bit0 edge summary (`SimState::slot_edge`), so
    /// both the static edge-wake pass (a) and the in-body `Edge` waiter pass (b)
    /// fire on a glitch the endpoint `prev/cur` compare would lose (single write ⇒
    /// mask == `edge_fires(kind, prev, cur)` ⇒ byte-identical). `blocking_writer` =
    /// the activity that authored the change via a BLOCKING write (`u32::MAX`
    /// otherwise); snapshotting it here lets the `retain` closure suppress
    /// re-firing a process on a net it itself wrote without re-borrowing `self.st`.
    scratch_edges: Vec<(u32, u8, u32)>,
    /// N4 / multi-edge dedup: per-`propagate_changes` markers so a process
    /// sensitive to MULTIPLE nets that ALL change in the SAME delta is woken
    /// EXACTLY ONCE (IEEE §9: an `always @(posedge c1 or posedge c2)` ticks once
    /// per slot even when both edges occur together — vita previously pushed it
    /// twice → ran the body twice). `seen[proc]` marks an already-queued proc this
    /// pass; `marked` records the touched indices so cleanup is O(#fired), not
    /// O(#procs). Empty/untouched for single-edge designs ⇒ byte-identical.
    scratch_edge_seen: Vec<bool>,
    scratch_edge_marked: Vec<u32>,
    /// WAITER-POOL: reused `expr_now`/`level_fire` precompute buffers in
    /// `propagate_changes` (was two fresh `Vec<bool>` per non-idle delta).
    scratch_expr_now: Vec<bool>,
    scratch_level_fire: Vec<bool>,
    /// VM-REGPOOL: recycled bytecode-VM register/offset files (was a fresh
    /// `vec![None; n]` pair per `vm_exec` activation). Leased in `vm_run_body`.
    #[cfg(feature = "oracle")]
    vm_regs_pool: Vec<crate::backend::RegFile>,
    #[cfg(feature = "oracle")]
    vm_offs_pool: Vec<crate::backend::OffFile>,
    /// Recycled wheel-bucket Vecs: `wheel.remove` would otherwise drop one
    /// bucket allocation per distinct simulation time (O(timesteps) churn).
    bucket_pool: Vec<Vec<(RegionTag, Ready)>>,
    /// Generation of the CURRENTLY-running activity (`activities[cur_aid].gen`),
    /// set alongside `cur_aid`. Keys §16.4 deferred reports so a recycled `aid`
    /// cannot flush a completed prior instance's pending report.
    cur_gen: u32,
}

impl Scheduler<'_, '_> {
    /// Hand out the next scheduling-order number (`Ready::seq`), post-increment.
    /// Only the order of the numbers is observable, never their values.
    pub(crate) fn take_seq(&mut self) -> u64 {
        let s = self.next_seq;
        self.next_seq += 1;
        s
    }

    /// Start a new wake group (`wake_seq`).
    pub(crate) fn refresh_wake_seq(&mut self) {
        self.wake_seq = self.take_seq();
    }

    /// A batch is taken: a new wake group, and where the change sequence stands.
    pub(crate) fn begin_batch(&mut self) {
        self.refresh_wake_seq();
        self.batch_start = self.st.change_seq.get();
    }

    /// The scheduling number the time-0 seeds share (`start_seq`).
    pub(crate) fn take_start_seq(&mut self) -> u64 {
        self.start_seq = self.take_seq();
        self.start_seq
    }

    /// The body queued as `Ready { proc, seq, .. }` starts its slice: find its cohort.
    #[inline]
    pub(crate) fn begin_slice(&mut self, proc: u32, seq: u64) {
        // `.get_mut`: the tier-3 body differential has no activity arena.
        let Some(a) = self.activities.get_mut(proc as usize) else {
            return;
        };
        let handed = std::mem::take(&mut a.next_cohort);
        let cohort = if handed != 0 {
            handed
        } else if seq == self.start_seq {
            COHORT_START
        } else {
            seq
        };
        a.cohort = cohort;
        self.cur_cohort = cohort;
    }

    /// The running body schedules its own resume (`#d`, `#0`).
    #[inline]
    pub(crate) fn hand_on_cohort(&mut self, proc: u32) {
        let next = delayed_cohort(self.cur_cohort, self.wake_seq);
        if let Some(a) = self.activities.get_mut(proc as usize) {
            a.next_cohort = next;
        }
    }

    /// If the last blocking writer of `net` (of its source, for a copy) and the
    /// running activity `proc` are of one cohort, the kind of the writer's process.
    ///
    /// A cohort is the bodies one event set going (or the start of the simulation)
    /// and that have kept step since. IEEE 1800-2017 §4.7 leaves their order open,
    /// and vita runs them in declaration order: `always @(posedge clk) clk2 = ~clk2;`
    /// before `initial begin @(posedge clk); @(posedge clk2); .. end`, so the write
    /// comes before the wait that both iverilog and verilator have begun by then. A
    /// wait tied to its writer takes the writer's edge of this batch.
    ///
    /// Three limits. The arms of one process are not tied, nor an arm and its parent:
    /// when one event wakes two arms, both oracles run them in source order, as vita
    /// does (two arms that START together split them). Bodies in step since time
    /// 0 are tied only across scopes: inside one scope iverilog runs them in
    /// declaration order as vita does (verilator does not). And a level-sensitive or
    /// combinational writer ties nothing: after `always @(clk) q = clk;` both oracles
    /// give a wait that `clk` woke the next edge of `q`.
    fn tied_writer(&self, proc: u32, net: u32, last_writer: &[u32]) -> Option<SensKind> {
        let writer = last_writer[self.arm_copies.root(net) as usize];
        let w = self.activities.get(writer as usize)?;
        if w.cohort != self.cur_cohort {
            return None;
        }
        let me = self.activities.get(proc as usize)?.template;
        if w.template == me {
            return None;
        }
        let kind = self.st.ir.processes[w.template as usize].sensitivity.kind;
        if self.cur_cohort & COHORT_START != 0 {
            let scope = |tmpl: u32| self.st.proc_scopes.get(tmpl as usize);
            return (scope(w.template)? != scope(me)?).then_some(kind);
        }
        match kind {
            SensKind::Edge | SensKind::Initial => Some(kind),
            SensKind::Level | SensKind::Comb | SensKind::Latch => None,
        }
    }

    /// Where a wait of the running activity `proc` on `cause` begins. The one answer
    /// for both kernels; `last_writer` is the caller's store's `last_blocking_writer`.
    #[inline]
    pub(crate) fn arm_point(&self, proc: u32, cause: &WaitCause, last_writer: &[u32]) -> ArmPoint {
        match cause {
            WaitCause::Edge { net, .. } => match self.tied_writer(proc, *net, last_writer) {
                Some(_) => ArmPoint::BatchStart,
                None => ArmPoint::AfterCopies,
            },
            // A level wait takes the batch's changes only from an `always @(edge ..)`:
            // beside any other tied writer it keeps the rule it has always had, and
            // through a port the copy's own later move.
            WaitCause::Level { nets } => {
                let mut at = ArmPoint::AfterCopies;
                for &n in nets {
                    match self.tied_writer(proc, n, last_writer) {
                        Some(SensKind::Edge) => return ArmPoint::BatchStart,
                        Some(_) => at = ArmPoint::Now,
                        None => {}
                    }
                }
                at
            }
            _ => ArmPoint::Now,
        }
    }

    /// Does the event control of an `always` that came back wait for the edge of a
    /// tied writer?
    pub(crate) fn return_is_tied(&self, proc: u32, edges: &[EdgeTerm], last: &[u32]) -> bool {
        edges
            .iter()
            .any(|et| self.tied_writer(proc, et.net, last).is_some())
    }
}

/// [`Scheduler::arm_point`]: the change sequence an in-body wait is stamped with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArmPoint {
    /// `Scheduler::batch_start`: what this batch has moved so far still counts.
    BatchStart,
    /// The present one, with the waited copies as they stand.
    Now,
    /// The present one, after `catch_up_copy`: the source's edge is past.
    AfterCopies,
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

/// TEST-ONLY windows into scheduler state, for the tier-3 decision differential:
/// `native::wake` must produce the same ready list the engine queues from the
/// same changed set, and `cur` is private to this module. `#[cfg(test)]` because
/// nothing in the product needs them — a differential that could not observe the
/// queue, or could not drive a write, would have nothing to compare.
#[cfg(test)]
impl<'ir> Scheduler<'_, 'ir> {
    /// Active-queue process ids in queue order.
    pub(crate) fn active_ready_procs(&self) -> Vec<u32> {
        self.cur.active.iter().map(|r| r.proc).collect()
    }

    /// The state the scheduler borrows, so the differential can drive the SAME
    /// writes through the engine's own funnel before asking it to propagate.
    pub(crate) fn state_mut(&mut self) -> &mut SimState<'ir> {
        self.st
    }
}

/// Why the run ended (scheduler precedence order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    Finish,
    Stop,
    Quiescent,
    DeltaLimit,
    Error,
}
