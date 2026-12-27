//! The order in which the bodies of one time step run that its events wake.
//!
//! IEEE 1800-2017 §4.7 leaves it open which of two bodies runs first that one event woke. A
//! program can see it: `@(posedge clk); en = 1;` in a test bench beside
//! `always @(posedge clk) if (en) ..` in the design. verilator lets the design see that `en` at
//! the same edge, iverilog at every second edge (it turns its order round from one to the next).
//! Here the design runs after the bench, as in verilator:
//!
//! 1. bodies that only compute values from the nets they are sensitive to ([`VALUES`]);
//! 2. bodies that an event resumes, and bodies with a timing control in them ([`WAIT`]);
//! 3. every other body ([`PLAIN`]): clocked ones and explicit lists.
//!
//! A class is held ([`hold_later`]) until no body of an earlier one is left to run: by then the
//! values that the bench moved have reached the design through the continuous assigns, and the
//! waits that they woke in turn are over. Inside a class: declaration order (`Ready::tie`). The
//! class is a flag in the scheduling number (`Ready::seq`) that a wake gives its bodies; a body that
//! resumes after a delay has none and runs with the first class. At time 0 every design has one class
//! ([`Scheduler::begin_step`]).
//!
//! verilator has this order only if the third class can wait: if none of its bodies wakes somebody
//! at once ([`wakes_at_once`]) and it knows that no delay is zero
//! (`elaborate::OrderNotes::delays_above_zero`). Else some of them run in its `act` region, among the
//! waits, and its optimizer decides which. In such a design, and in one whose clocking blocks take
//! samples, there is one class ([`WakeClasses::one`]): only the checkers of assertions come first,
//! and declaration order decides on the rest. An edge wait then takes every edge that its batch
//! makes (`Scheduler::arm_point`).
//!
//! A design with a `fork` has one class too, whatever its arms do. The native back end runs the arms
//! that one event wakes by the numbers of their activities, and the number of an arm that has ended
//! is given again. So their order depends on which arm ended before which `fork` ran, and that would
//! change with the classes: a clocked body that forks would take the number of an arm that the same
//! edge ends.
use super::*;
use elaborate::ListKind;
use sim_ir::Stmt;
use std::collections::{BTreeMap, BTreeSet};

/// The classes, flags of a scheduling number. No number reaches them, and all numbers are even
/// (`Scheduler::take_seq`).
pub(crate) const VALUES: u64 = 0;
pub(crate) const WAIT: u64 = 1 << 60;
pub(crate) const PLAIN: u64 = 1 << 61;
/// In a design of one class: every body but the checkers. No flag: it sorts behind them, and
/// [`hold_later`] leaves both in one batch.
const OTHERS: u64 = 1;

/// The wake group of the body that an event woke under `seq`.
#[inline]
pub(crate) fn group(seq: u64) -> u64 {
    seq & !(WAIT | PLAIN | OTHERS)
}

/// The classes of the bodies that events wake.
pub(crate) struct WakeClasses {
    /// Of each process, when its own sensitivity list wakes it.
    pub lists: Vec<u64>,
    /// Of a body that an event resumes.
    pub resumed: u64,
}

impl WakeClasses {
    /// One class: declaration order alone decides, behind the checkers.
    pub(crate) fn one(st: &SimState) -> Self {
        let class = |p| match is(st, p, ListKind::Checker) {
            true => VALUES,
            false => OTHERS,
        };
        WakeClasses {
            lists: (0..st.ir.processes.len()).map(class).collect(),
            resumed: OTHERS,
        }
    }
}

/// The three classes of a design without a `fork`. `None` where they would not be the order of both
/// simulators (the head of this file): it keeps the one.
fn wake_classes(st: &SimState) -> Option<WakeClasses> {
    let ir = st.ir;
    // vita takes the samples of a clocking block and triggers its event at the clock edge and not in
    // the Observed region (IEEE 1800-2017 §14.13), so a bench gets a new sample before the design
    // has seen the edge, and must not get ahead of the design with its answer. And an `@(cb)` that
    // begins at the time of the edge still takes it.
    let clocking = !st.clocking_commit.is_empty() || st.order_notes.clocking_wait;
    if clocking || !st.order_notes.delays_above_zero {
        return None;
    }
    let mut stops = Stops {
        ir,
        tasks: BTreeMap::new(),
    };
    let class = |(i, p): (usize, &sim_ir::Process)| match p.sensitivity.kind {
        _ if !p.body.iter().all(|b| straight(ir, b)) && stops.within(&p.body, p.entry, false) => {
            WAIT
        }
        _ if is(st, i, ListKind::Checker) => VALUES,
        SensKind::Comb | SensKind::Latch => VALUES,
        SensKind::Level => match st.list_kinds.get(&(i as u32)) {
            Some(ListKind::Inferred) => VALUES,
            None if only_computes(st, p) => VALUES,
            _ => PLAIN,
        },
        _ => PLAIN,
    };
    let lists: Vec<u64> = ir.processes.iter().enumerate().map(class).collect();
    (!wakes_at_once(st, &lists)).then_some(WakeClasses {
        lists,
        resumed: WAIT,
    })
}

/// Can a body of the third class wake somebody at once? It can if it writes, and not with `<=`, a
/// net that somebody listens to or that logic reads.
///
/// Not a sequential UDP. It writes with `=` here, but its output follows as that of a flop does: in a
/// chain of them each one takes the old value of the one before it.
fn wakes_at_once(st: &SimState, lists: &[u64]) -> bool {
    let clocked = (0..lists.len()).filter(|&p| {
        lists[p] == PLAIN
            && st.ir.processes[p].sensitivity.kind != SensKind::Initial
            && !is(st, p, ListKind::Udp)
    });
    let mut todo: Vec<u32> = clocked.flat_map(|p| written(st, p)).collect();
    if todo.is_empty() {
        return false;
    }
    // It listens to every net: verilator makes a body of its own of a `$monitor` before it drops
    // text that nobody reaches, and not all of that is in the IR.
    if st.order_notes.monitor {
        return true;
    }
    let Some(Listeners { heard, same }) = Listeners::of(st) else {
        return true;
    };
    let mut seen = vec![false; st.ir.nets.len()];
    while let Some(net) = todo.pop() {
        if heard.contains(&net) {
            return true;
        }
        if !std::mem::replace(&mut seen[net as usize], true) {
            let first = same.partition_point(|s| s.0 < net);
            let others = same[first..].iter().take_while(|s| s.0 == net);
            todo.extend(others.map(|s| s.1));
        }
    }
    false
}

/// Who learns of a change.
struct Listeners {
    /// The nets that a sensitivity list, an event control, a `wait`, a `force` or the logic of a
    /// continuous assign reads.
    heard: BTreeSet<u32>,
    /// A net and its second name, by the first: a port, `assign w = s;`.
    same: Vec<(u32, u32)>,
}

impl Listeners {
    /// `None`: an expression reads what its text does not show.
    fn of(st: &SimState) -> Option<Self> {
        let ir = st.ir;
        let (mut heard, mut same) = (BTreeSet::new(), Vec::new());
        for p in &ir.processes {
            heard.extend(p.sensitivity.edges.iter().map(|e| e.net));
        }
        let mut read = Vec::new();
        for b in ir.processes.iter().flat_map(|p| &p.body).chain(&ir.blocks) {
            let Terminator::Wait { cond, .. } = &b.term else {
                continue;
            };
            match cond {
                WaitCause::Edge { net, .. } | WaitCause::Named { ev: net } => {
                    heard.insert(*net);
                }
                WaitCause::Level { nets } => heard.extend(nets),
                WaitCause::Expr { expr } => read.push(*expr),
                WaitCause::Fork => {}
            }
        }
        for s in &ir.stmts {
            if let Stmt::Force { rhs, .. } = s {
                read.push(*rhs);
            }
        }
        for a in &ir.cont_assigns {
            if let Some(copy) = same_net(ir, a) {
                same.push(copy);
                continue;
            }
            read.push(a.rhs);
            let at = a.lhs.chunks.iter().flat_map(|c| [c.word, c.offset]);
            read.extend(at.flatten());
        }
        same.sort_unstable();
        let all = read.into_iter().all(|e| reads(st, e, &mut heard));
        all.then_some(Listeners { heard, same })
    }
}

/// Does this assign only give a net a second name? The first and the second. The two sides of an
/// `inout` port are joined in one direction here: that one is logic.
fn same_net(ir: &sim_ir::SimIr, a: &sim_ir::ContAssign) -> Option<(u32, u32)> {
    let sim_ir::Expr::Signal { net, word: None } = ir.exprs[a.rhs as usize] else {
        return None;
    };
    let [c] = a.lhs.chunks.as_slice() else {
        return None;
    };
    let whole = c.word.is_none() && c.offset.is_none() && c.width.is_none();
    let one_way = ir.nets[c.net as usize].dir != sim_ir::PortDir::Inout;
    (a.delay.is_none() && whole && one_way).then_some((net, c.net))
}

/// Add the nets that `expr` reads, itself or in the functions that it calls, but not the variables of
/// these. `false`: it can read others.
fn reads(st: &SimState, expr: u32, nets: &mut BTreeSet<u32>) -> bool {
    crate::levelize::expr_nets(st.ir, expr, nets);
    let Some(inner) = crate::levelize::callee_exprs(st.ir, expr) else {
        return false;
    };
    let mut within = BTreeSet::new();
    for e in inner {
        crate::levelize::expr_nets(st.ir, e, &mut within);
    }
    nets.extend(within.iter().filter(|&&n| !st.frame_local[n as usize]));
    true
}

impl Scheduler<'_, '_> {
    /// Before the run: does this design have the three classes?
    pub(crate) fn find_classes(&mut self) {
        if self.fork_modes.is_empty() {
            self.later_classes = wake_classes(self.st);
        }
        self.has_classes = self.later_classes.is_some();
    }

    /// The time has moved on: a new wake group, and at the first step after 0 the classes begin.
    pub(crate) fn begin_step(&mut self) {
        if let Some(classes) = self.later_classes.take() {
            self.wake_classes = classes;
        }
        self.refresh_wake_seq();
    }
}

fn is(st: &SimState, process: usize, kind: ListKind) -> bool {
    st.list_kinds.get(&(process as u32)) == Some(&kind)
}

/// The nets that a body writes, but not with `<=`, itself or in a task that it calls.
fn written(st: &SimState, process: usize) -> BTreeSet<u32> {
    let ir = st.ir;
    let own = &ir.processes[process].body;
    let mut nets = BTreeSet::new();
    let mut of = |b: &sim_ir::BasicBlock, call: Option<&elaborate::TaskCallInfo>| {
        for &s in &b.stmts {
            write(ir, &ir.stmts[s as usize], &mut nets);
        }
        let outputs = call.iter().flat_map(|c| &c.out_binds);
        nets.extend(outputs.flat_map(|(_, lhs)| lhs.chunks.iter().map(|c| c.net)));
    };
    for (i, b) in (0u32..).zip(own) {
        of(b, st.task_calls_proc.get(&(process as u32, i)));
    }
    for b in called(ir, own.iter()) {
        of(&ir.blocks[b as usize], st.task_calls_func.get(&b));
    }
    nets
}

/// Add the nets that a statement writes, but not with `<=`.
fn write(ir: &sim_ir::SimIr, stmt: &Stmt, nets: &mut BTreeSet<u32>) {
    match stmt {
        Stmt::BlockingAssign { lhs, rhs } => {
            nets.extend(lhs.chunks.iter().map(|c| c.net));
            if sim_ir::rhs_is_stmt_effect(&ir.exprs, *rhs) {
                crate::levelize::expr_nets(ir, *rhs, nets);
            }
        }
        Stmt::Force { lhs, .. } | Stmt::Release { lhs } => {
            nets.extend(lhs.chunks.iter().map(|c| c.net));
        }
        Stmt::SysTask { which, args, .. }
            if sim_ir::systask_net_write(*which) != sim_ir::NetWrite::None =>
        {
            for &a in args {
                crate::levelize::expr_nets(ir, a, nets);
            }
        }
        Stmt::NonblockingAssign { .. } | Stmt::SysTask { .. } | Stmt::Disable { .. } => {}
    }
}

/// The blocks of the tasks that these bodies call, themselves or through each other.
fn called<'a>(
    ir: &'a sim_ir::SimIr,
    bodies: impl Iterator<Item = &'a sim_ir::BasicBlock>,
) -> BTreeSet<u32> {
    let call = |b: &sim_ir::BasicBlock| match b.term {
        Terminator::Call { target, .. } => Some(target),
        _ => None,
    };
    let mut todo: Vec<u32> = bodies.filter_map(call).collect();
    let mut seen = BTreeSet::new();
    while let Some(b) = todo.pop() {
        if !seen.insert(b) {
            continue;
        }
        match &ir.blocks[b as usize].term {
            Terminator::Goto { target: next }
            | Terminator::Delay { resume: next, .. }
            | Terminator::Wait { resume: next, .. } => todo.push(*next),
            Terminator::Branch {
                then_bb, else_bb, ..
            } => todo.extend([then_bb, else_bb]),
            Terminator::Call { target, ret_bb } => todo.extend([target, ret_bb]),
            Terminator::Fork {
                children,
                resume_bb,
                ..
            } => todo.extend(children.iter().chain([resume_bb])),
            Terminator::Return => {}
        }
    }
    seen
}

/// Does this block delay no assignment (`q <= #1 d`)?
fn no_delay(ir: &sim_ir::SimIr, b: &sim_ir::BasicBlock) -> bool {
    b.stmts.iter().all(|&s| {
        !matches!(
            ir.stmts[s as usize],
            Stmt::NonblockingAssign { delay: Some(_), .. }
        )
    })
}

/// Is there nothing in this block at which a body could stop?
fn straight(ir: &sim_ir::SimIr, b: &sim_ir::BasicBlock) -> bool {
    matches!(
        b.term,
        Terminator::Goto { .. } | Terminator::Branch { .. } | Terminator::Return
    ) && no_delay(ir, b)
}

/// Which bodies hold a timing control.
struct Stops<'a> {
    ir: &'a sim_ir::SimIr,
    /// The answer for the tasks already seen, by entry block.
    tasks: BTreeMap<u32, bool>,
}

impl Stops<'_> {
    /// Can a body stop before it ends that starts at `entry`: at a delay, an event control, a
    /// `wait`, or an assignment with a delay (`q <= #1 d`), its own or in a task that it calls?
    /// `task`: `blocks` are those of the tasks, and a call goes on in them.
    fn within(&mut self, blocks: &[sim_ir::BasicBlock], entry: u32, task: bool) -> bool {
        let (mut seen, mut todo) = (BTreeSet::from([entry]), vec![entry]);
        while let Some(b) = todo.pop() {
            let b = &blocks[b as usize];
            if !no_delay(self.ir, b) {
                return true;
            }
            let next = match b.term {
                Terminator::Goto { target } => [target; 2],
                Terminator::Branch {
                    then_bb, else_bb, ..
                } => [then_bb, else_bb],
                Terminator::Call { target, ret_bb } if task => [target, ret_bb],
                Terminator::Call { target, ret_bb } => {
                    if self.task(target) {
                        return true;
                    }
                    [ret_bb; 2]
                }
                Terminator::Return => continue,
                Terminator::Delay { .. } | Terminator::Wait { .. } | Terminator::Fork { .. } => {
                    return true;
                }
            };
            todo.extend(next.into_iter().filter(|&n| seen.insert(n)));
        }
        false
    }

    fn task(&mut self, entry: u32) -> bool {
        if let Some(&known) = self.tasks.get(&entry) {
            return known;
        }
        let found = self.within(&self.ir.blocks, entry, true);
        self.tasks.insert(entry, found);
        found
    }
}

/// Is this body with an explicit list without edges and events combinational (`always @(a or b) y = a & b;`):
/// does it assign with `=`, do nothing else, and read only what its list names or what it has
/// written itself before, in the order of the text? verilator asks the same (`V3Active`).
fn only_computes(st: &SimState, p: &sim_ir::Process) -> bool {
    let ir = st.ir;
    let mut known: BTreeSet<u32> = p.sensitivity.edges.iter().map(|e| e.net).collect();
    let mut read = BTreeSet::new();
    for b in &p.body {
        for &s in &b.stmts {
            let Stmt::BlockingAssign { lhs, rhs } = &ir.stmts[s as usize] else {
                return false;
            };
            let at = lhs.chunks.iter().flat_map(|c| [c.word, c.offset, c.width]);
            let mut all = at.flatten().chain([*rhs]);
            if !all.all(|e| reads(st, e, &mut read)) || !read.is_subset(&known) {
                return false;
            }
            known.extend(lhs.chunks.iter().map(|c| c.net));
        }
        match b.term {
            Terminator::Branch { cond, .. } => {
                if !reads(st, cond, &mut read) {
                    return false;
                }
            }
            Terminator::Goto { .. } | Terminator::Return => {}
            _ => return false,
        }
    }
    read.is_subset(&known)
}

/// Cut a taken batch behind the class of its first entry, and one of the two later classes behind
/// the wake group too: what a later batch woke runs behind a settle, as in a design of one class.
/// The rest goes back into the queue. `batch` is sorted; `seq` gives the number of an entry.
#[inline]
pub(crate) fn hold_later<T>(batch: &mut Vec<T>, seq: impl Fn(&T) -> u64) -> Vec<T> {
    let first = batch.first().map_or(0, &seq);
    let last = match first & (WAIT | PLAIN) {
        VALUES => WAIT - 1,
        _ => first,
    };
    let n = batch.partition_point(|r| seq(r) <= last);
    if n == batch.len() {
        return Vec::new();
    }
    batch.split_off(n)
}
