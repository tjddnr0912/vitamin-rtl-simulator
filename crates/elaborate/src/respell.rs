//! §5.2 Q-PKGBLKLEAK: a second elaboration in which a routine's block-locals have names of their own.
//!
//! The lanes that run a routine (the constant interpreter, a frame, an inline fold, a method) find its
//! variables BY NAME, so `begin int x; x = 100; end` writes the outer `x` (IEEE 1800-2017 23.9, 6.21 ;
//! docs/backlog/frozen-silent-wrong.md AE). Each of them is right where every declaration has a name of
//! its own, which is why the parser already gives a loop variable one (`__forvar_i_12`). Here every
//! block-local whose name leaks ([`lexscope::BodyDecls::block_leaks`]) gets one ([`MARK`]), and the unit
//! is elaborated again as it is today.
//!
//! THE DECISION is a fact about an elaboration, never about a call. The first elaboration is of the
//! unit as written. The second one's design is taken when
//!   1. the first has no error, so a refusal stays that refusal ;
//!   2. the first used a routine that leaks, and each one that either used is respelled: none is left
//!      as it is for a doubt, about its own block-locals ([`Leaks::note`]) or about another defect that
//!      a leak may hide ([`Leaks::hidden`]). Nor does the second give two declarations one slot in a
//!      frame whose variables start anew only there ([`Uses::stay`]) ;
//!   3. the second has no error ;
//!   4. no constant call lost the value it had, and no value was met that another defect decides
//!      ([`Uses::not_sure`]).
//!
//! Otherwise the first one stands, its messages and its bytes: a doubt costs a repair, never a right
//! answer.
//!
//! A class method has no other variable of its name to write into: a slot under the source's name would
//! take the place of the property, for the whole method. So a block-local whose name leaks there has a
//! slot under its new name alone ([`Uses::no_slot`]).
//!
//! In the second one a function's return variable starts each call at its type's first value, which a
//! 2-state or a static frame slot does not do of itself: in the first one the leaked value can hide
//! that it did not.
//!
//! TEMPORARY: it goes when the lanes find a routine's variables by declaration (Q-RTNBIND).
use super::*;
use crate::select_scope::SelectScope;
use hdl_ast::number::UseWalk;
use md_return::{each_routine, routines_of, RoutineRef};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The mark of a new spelling: `x` is `x blkvar17_`, by the occurrence id of its declarator. The space: no
/// name of a source has one (IEEE 1800-2017 5.6, 5.6.1). The closing `_`: no new spelling starts another.
const MARK: &str = " blkvar";

/// The routines of a unit whose block-locals leak. A routine's key is its name's occurrence id.
#[derive(Default)]
struct Leaks {
    /// True: the routine is in doubt ([`Leaks::note`]), a design that uses it stays as it is.
    routines: BTreeMap<u32, bool>,
    uses: lexscope::BlockLeaks,
    /// A leaking declarator of a routine that is not in doubt -> its new spelling.
    names: BTreeMap<ast::UseId, String>,
    /// The leaking declarators of the class methods ([`Uses::no_slot`]).
    methods: BTreeSet<ast::UseId>,
    /// Each block variable of a routine that [`Leaks::note`] found to leak -> the routine's key, and
    /// whether the second elaboration frees it: it is not in doubt, and a kept name of it leaks.
    of_local: BTreeMap<ast::UseId, (u32, bool)>,
    /// The functions in which the interpreter guesses where a select write goes ([`select_guessed`]).
    guessed: BTreeSet<u32>,
}

/// What one elaboration sees of the routines that leak.
#[derive(Default)]
pub(crate) struct Uses {
    leaks: Rc<Leaks>,
    /// The first elaboration, where some routine's block declares something. It says whether none leaks.
    first: Option<Rc<Cell<bool>>>,
    /// The second one.
    respelled: bool,
    used: RefCell<BTreeSet<u32>>,
    /// FuncId -> routine
    frames: RefCell<BTreeMap<u32, u32>>,
    /// The constant calls of the first elaboration: did one at this place ever have a value?
    valued: RefCell<BTreeMap<u32, bool>>,
    /// Read of the second one alone: the first stands.
    lost: Cell<bool>,
    /// The freed routines in which two declarations share a slot ([`Uses::stay`]).
    alone: RefCell<BTreeSet<u32>>,
}

impl Uses {
    /// Does a routine of the unit leak? The same answer in both elaborations.
    pub(crate) fn leaks(&self) -> bool {
        !self.leaks.routines.is_empty()
    }

    /// `unit` is numbered and nothing is lowered yet: the first elaboration finds the routines.
    pub(crate) fn note(&mut self, unit: &ast::SourceUnit) {
        if let Some(no_leak) = &self.first {
            let mut leaks = Leaks::default();
            each_routine(unit, &mut |method, r| leaks.note(method, r));
            no_leak.set(leaks.routines.is_empty());
            if !leaks.routines.is_empty() {
                leaks.hidden(unit);
            }
            self.leaks = Rc::new(leaks);
        }
    }

    pub(crate) fn respelled(&self) -> bool {
        self.respelled
    }

    /// In the second elaboration the interpreter guesses nothing: a call that reads a 4-state variable
    /// no statement has written (it has no x and says 0) has no value. By 4. of the head note today's
    /// answer then stands.
    pub(crate) fn no_guess(&self) -> bool {
        self.respelled
    }

    /// Nor has a call with a variable of a width that does not fold (it keeps every bit) or is past 64
    /// (an unsigned one holds a negative value as it is).
    pub(crate) fn guesses_at(&self, shape: Option<(u32, bool)>) -> bool {
        self.no_guess() && shape.is_none_or(|(w, _)| w > 64)
    }

    /// May the constant interpreter run `f`? Not in the second elaboration where it reads the return
    /// variable with the other sign than the declared one (`const_fn_ret_wsign`: `int unsigned`, a
    /// signed `time`): the outer variable's sign used to hide that.
    pub(crate) fn run_const(&self, f: &ast::FunctionDef) -> bool {
        let id = f.name.id.0;
        if self.leaks.routines.contains_key(&id) {
            self.used.borrow_mut().insert(id);
        }
        if self.no_guess() && self.leaks.guessed.contains(&id) {
            return false;
        }
        let read_signed = match f.ret_type {
            ast::ParamType::Integer => true,
            ast::ParamType::Time => false,
            _ => return true,
        };
        !self.no_guess() || f.dtype.range.is_some() || f.dtype.signed == read_signed
    }

    /// This elaboration has made a value that another defect decides. The leak used to hide it, so the
    /// second one is not the design's answer.
    pub(crate) fn not_sure(&self) {
        self.lost.set(true);
    }

    /// Is this elaboration not the design's answer, as far as it has come?
    pub(crate) fn doubts(&self) -> bool {
        self.lost.get()
    }

    /// A walk that began at `before` ended without a value, as it does in both elaborations: what it
    /// met decides nothing.
    pub(crate) fn walk_unused(&self, before: bool) {
        self.lost.set(before);
    }

    /// The body of `name` is lowered for run time: into the frame `fid`, or (`None`) into its caller.
    pub(crate) fn lowered(&self, name: &ast::Ident, fid: Option<u32>) {
        let id = name.id.0;
        if !self.leaks.routines.contains_key(&id) {
            return;
        }
        match fid {
            Some(f) => _ = self.frames.borrow_mut().insert(f, id),
            None => _ = self.used.borrow_mut().insert(id),
        }
    }

    /// Do the variables of the routine that declares `local` keep their value from one entry of
    /// their block to the next, in the frame that is being reserved? `shared`: two declarations have
    /// one slot there. In a routine that leaks they keep it in the first elaboration, which is the
    /// design where the second is not taken, and in the second they start anew.
    pub(crate) fn stay(&self, local: ast::UseId, shared: bool) -> bool {
        let Some(&(routine, freed)) = self.leaks.of_local.get(&local) else {
            return shared;
        };
        if shared && freed {
            self.alone.borrow_mut().insert(routine);
        }
        shared || !self.respelled
    }

    /// Has the block-local that `name` declares no slot in the frame of its class method? It leaks and
    /// keeps the source's name, and under that name a slot would take the place of the property, for the
    /// whole method.
    pub(crate) fn no_slot(&self, name: &ast::Ident) -> bool {
        let renamed = self.respelled && self.leaks.names.contains_key(&name.id);
        self.leaks.methods.contains(&name.id) && !renamed
    }

    /// The constant call of `path` ended, with a value or without one.
    pub(crate) fn const_ended(&self, path: &ast::HierPath, valued: bool) {
        if self.leaks.routines.is_empty() {
            return;
        }
        let at = path.segments.last().map_or(0, |i| i.id.0);
        let mut calls = self.valued.borrow_mut();
        if !self.respelled {
            *calls.entry(at).or_default() |= valued;
        } else if !valued && calls.get(&at) != Some(&false) {
            self.lost.set(true);
        }
    }

    /// The routines the elaboration of `ir` used: run by the interpreter, lowered into a caller, or a
    /// frame that an expression or the row of a call names. The call's edge names the same routine as
    /// its row once the bodies stand ([`Elaborator::settle_nested_call_targets`]), so it adds none.
    fn used(&self, ir: &ir::SimIr, side: &Sidecars) -> BTreeSet<u32> {
        let mut out = self.used.borrow().clone();
        let frames = self.frames.borrow();
        if frames.is_empty() {
            return out;
        }
        out.extend(ir.exprs.iter().filter_map(|e| match e {
            ir::Expr::Call { func, .. } => frames.get(func),
            _ => None,
        }));
        let nested = side.task_calls_func.values();
        let rows = side.task_calls_proc.values().chain(nested);
        out.extend(rows.filter_map(|c| frames.get(&c.callee)));
        out
    }
}

impl Elaborator<'_> {
    /// In the second elaboration the return variable `net` of a static function starts a call at its first
    /// value, as both oracles have it, not at what the last call left there.
    pub(crate) fn emit_return_start(&mut self, b: &mut ProcessBuilder, net: u32) {
        if !self.respell.respelled {
            return;
        }
        if self.frame_body_auto {
            return;
        }
        let n = &self.nets[net as usize];
        let first = ir::ConstVal {
            width: n.width,
            signed: n.signed,
            repr: match n.kind {
                ir::NetKind::Real => ir::ConstRepr::Real,
                ir::NetKind::String => ir::ConstRepr::StrUtf8,
                _ => ir::ConstRepr::Numeric,
            },
            bits: n.init.clone(),
        };
        let val = self.intern_const(first);
        let rhs = self.push_expr(ir::Expr::Const { val });
        let lhs = crate::lvalue::whole_net_lvalue(net);
        let set = self.push_stmt(ir::Stmt::BlockingAssign { lhs, rhs });
        b.push_stmt_id(set);
    }
}

impl Elaborator<'_> {
    /// `classify_scoped_block_locals` of a gather with respelled names (`None`: it has none), each
    /// under the name the source gives it: in the second elaboration a block has the scope (`$blk$12`,
    /// in the wave file too) that it has in the first, a respelled variable's or another's.
    pub(crate) fn classify_respelled(
        g: &ScopedGather,
        module_names: &BTreeSet<String>,
    ) -> Option<BTreeMap<u32, BTreeSet<String>>> {
        if !g.per_name.keys().any(|n| n.contains(MARK)) {
            return None;
        }
        let mut source = ScopedGather {
            branch_of: g.branch_of.clone(),
            ..ScopedGather::default()
        };
        for (name, rows) in &g.per_name {
            let all = source.per_name.entry(source_name(name).to_string());
            all.or_default().extend(rows);
        }
        let scoped = Self::classify_scoped_block_locals(&source, module_names);
        let mut out: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
        for (name, rows) in &g.per_name {
            let source = source_name(name);
            let has = |lo: &u32| scoped.get(lo).is_some_and(|s| s.contains(source));
            for (lo, ..) in rows.iter().filter(|r| has(&r.0)) {
                out.entry(*lo).or_default().insert(name.clone());
            }
        }
        Some(out)
    }
}

fn body_of(r: RoutineRef<'_>) -> &ast::Stmt {
    match r {
        RoutineRef::Function(f) => &f.body,
        RoutineRef::Task(t) => &t.body,
    }
}

fn name_of(r: RoutineRef<'_>) -> &ast::Ident {
    match r {
        RoutineRef::Function(f) => &f.name,
        RoutineRef::Task(t) => &t.name,
    }
}

/// The lifetime a declaration without one has in the frame of `r`. `None`: `r` is a static task,
/// which may be expanded where it is called.
fn framed(method: bool, r: RoutineRef<'_>) -> Option<bool> {
    match r {
        _ if method => Some(true),
        RoutineRef::Function(f) => Some(f.automatic),
        RoutineRef::Task(t) => t.automatic.then_some(true),
    }
}

fn record_of(r: RoutineRef<'_>) -> lexscope::BodyDecls<'_> {
    match r {
        RoutineRef::Function(f) => lexscope::BodyDecls::of_function(f),
        RoutineRef::Task(t) => lexscope::BodyDecls::of_task(t),
    }
}

/// An item of `m` that stands outside its text: a copy of the compilation unit's.
fn outside(m: &ast::ModuleDecl, s: ast::Span) -> bool {
    s.lo < m.span.lo || m.span.hi < s.hi
}

/// What those of `items` declare whose span `wanted` takes.
fn declared_by(items: &[ast::ModuleItem], wanted: impl Fn(ast::Span) -> bool) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for it in items {
        match it {
            ast::ModuleItem::Param(p) if wanted(p.span) => _ = out.insert(p.name.name.clone()),
            ast::ModuleItem::Func(f) if wanted(f.span) => _ = out.insert(f.name.name.clone()),
            ast::ModuleItem::Task(t) if wanted(t.span) => _ = out.insert(t.name.name.clone()),
            ast::ModuleItem::NetVar(d) if wanted(d.span) => {
                out.extend(d.names.iter().map(|n| n.name.name.clone()));
            }
            ast::ModuleItem::Typedef(t) if wanted(t.span) => {
                out.insert(t.name.name.clone());
                if let ast::TypedefKind::Enum { labels, .. } = &t.kind {
                    out.extend(labels.iter().map(|l| l.name.name.clone()));
                }
            }
            _ => {}
        }
    }
    out
}

/// Is it declared `[N:0]`, or without a range? The numbering of a value of which only the width is kept.
pub(crate) fn from_zero(range: Option<&ast::Range>) -> bool {
    range.is_none_or(
        |r| matches!(&r.lsb.kind, ast::ExprKind::IntLit { kind: ast::IntLitKind::Decimal, raw, .. } if raw == "0"),
    )
}

/// Has `r` a variable that a select finds by its width alone? A function's result is a net `[N:0]`
/// whatever its declaration says. A formal of a static task, or an output of a static function, used to
/// be read so where the call is expanded: it is no longer, only the doubt is left
/// (docs/backlog/frozen-silent-wrong.md `result-range`, `static-formal-range`).
fn range_lost(r: RoutineRef<'_>) -> bool {
    let (automatic, ports, task) = match r {
        RoutineRef::Function(f) if !from_zero(f.dtype.range.as_ref()) => return true,
        RoutineRef::Function(f) => (f.automatic, &f.ports, false),
        RoutineRef::Task(t) => (t.automatic, &t.ports, true),
    };
    let expanded = |p: &ast::TfPort| task || p.dir != ast::PortDir::Input;
    let mut read = ports.iter().filter(|p| expanded(p));
    !automatic && read.any(|p| !from_zero(p.dtype.range.as_ref()))
}

/// Does `r` write a select of a variable that is no vector `[N:0]`? The interpreter keeps a width and
/// numbers its bits from 0 (docs/backlog/dormant-and-offchain.md `Q-CONSTSELLSB`, `Q-CONSTAGG`).
fn select_guessed(r: RoutineRef<'_>) -> bool {
    fn visit<'a>(s: &'a ast::Stmt, odd: &mut BTreeSet<&'a str>, written: &mut BTreeSet<&'a str>) {
        match s {
            ast::Stmt::Block { decls, .. } => decls.iter().for_each(|d| declared(d, odd)),
            ast::Stmt::Blocking { lhs, .. } => selected(lhs, false, written),
            ast::Stmt::For { init, step, .. } => {
                visit(init, odd, written);
                visit(step, odd, written);
            }
            _ => {}
        }
        block_local::for_each_nested_stmt(s, |st, _| visit(st, odd, written));
    }
    fn declared<'a>(d: &'a ast::NetVarDecl, odd: &mut BTreeSet<&'a str>) {
        if !d.dtype.packed_dims().is_empty() || !from_zero(d.dtype.range.as_ref()) {
            odd.extend(d.names.iter().map(|n| &*n.name.name));
        }
    }
    fn selected<'a>(l: &'a ast::Lvalue, in_select: bool, written: &mut BTreeSet<&'a str>) {
        match l {
            ast::Lvalue::Ident(p) if in_select => {
                written.extend(p.segments.first().map(|i| &*i.name));
            }
            ast::Lvalue::BitSelect { base, .. }
            | ast::Lvalue::PartSelect { base, .. }
            | ast::Lvalue::IndexedPart { base, .. } => selected(base, true, written),
            ast::Lvalue::Concat { parts, .. } => {
                parts.iter().for_each(|p| selected(p, in_select, written));
            }
            ast::Lvalue::Ident(_) | ast::Lvalue::Error(_) => {}
        }
    }
    let RoutineRef::Function(f) = r else {
        return false;
    };
    let (mut odd, mut written) = (BTreeSet::new(), BTreeSet::new());
    f.body_decls.iter().for_each(|d| declared(d, &mut odd));
    let formals = f
        .ports
        .iter()
        .filter(|p| !from_zero(p.dtype.range.as_ref()));
    odd.extend(formals.map(|p| &*p.name.name));
    visit(&f.body, &mut odd, &mut written);
    !odd.is_disjoint(&written)
}

/// Does a block of `r` declare anything?
fn declares(r: RoutineRef<'_>) -> bool {
    let mut decls = Vec::new();
    block_local::collect_block_local_decls(body_of(r), &mut decls);
    !decls.is_empty()
}

/// What the respelled routine's blocks ask of a frame.
struct Blocks<'a> {
    uses: &'a lexscope::BlockLeaks,
    names: BTreeMap<ast::UseId, String>,
    /// One slot per block-local.
    slots: usize,
    /// Some declaration says `automatic` or `static`.
    lifetime: bool,
}

impl Blocks<'_> {
    fn visit(&mut self, s: &ast::Stmt) {
        if let ast::Stmt::Block { decls, .. } | ast::Stmt::Fork { decls, .. } = s {
            for d in decls {
                self.lifetime |= d.lifetime.is_some();
                self.slots += d.names.len();
                for n in d.names.iter().filter(|n| self.uses.holds(n.name.id)) {
                    let (id, name) = (n.name.id, &n.name.name);
                    self.names.insert(id, format!("{name}{MARK}{}_", id.0));
                }
            }
        }
        block_local::for_each_nested_stmt(s, |st, _| self.visit(st));
    }
}

/// The block-locals of `s` that a block in a loop can read before it writes them (`int x = x + 1` does).
fn kept<'a>(s: &'a ast::Stmt, in_loop: bool, out: &mut Vec<&'a ast::Ident>) {
    if let ast::Stmt::Block { decls, stmts, .. } | ast::Stmt::Fork { decls, stmts, .. } = s {
        let names = decls.iter().flat_map(|d| &d.names).filter(|_| in_loop);
        let read = names.filter(|n| match &n.init {
            Some(e) => !da::expr_no_ref(e, &n.name.name),
            None => da::may_read_unwritten(stmts, &n.name.name, false),
        });
        out.extend(read.map(|n| &n.name));
    }
    block_local::for_each_nested_stmt(s, |st, body| kept(st, in_loop || body, out));
}

impl Leaks {
    /// Add `r` if a block-local of it leaks.
    fn note(&mut self, method: bool, r: RoutineRef<'_>) {
        if !declares(r) {
            return;
        }
        let (ports, body_decls) = match r {
            RoutineRef::Function(f) => (&f.ports, &f.body_decls),
            RoutineRef::Task(t) => (&t.ports, &t.body_decls),
        };
        let name = name_of(r);
        let record = record_of(r);
        let doubt = record.block_leaks(&mut self.uses);
        let mut in_loops = Vec::new();
        kept(body_of(r), false, &mut in_loops);
        let restarted = framed(method, r)
            .map(|auto| crate::loop_locals::restarted(body_of(r), auto))
            .unwrap_or_default();
        let anew = |n: &ast::Ident| restarted.contains(&n.span.lo);
        let bare = method && self.without_slot(r, &record, &in_loops, &anew);
        let mut b = Blocks {
            uses: &self.uses,
            names: BTreeMap::new(),
            slots: 2 + ports.len() + body_decls.iter().map(|d| d.names.len()).sum::<usize>(),
            lifetime: body_decls.iter().any(|d| d.lifetime.is_some()),
        };
        b.visit(body_of(r));
        if b.names.is_empty() {
            return;
        }
        let left = doubt
            // A lifetime of its own is a bit of the frame, and only the first 64 slots have one.
            || b.lifetime && b.slots >= 64
            // The interpreter gives such a variable its first value at each turn. A frame keeps it
            // where it does not start anew, and where a method has no slot for a name that does not
            // leak (a static routine keeps its variables between two calls at run time: IEEE
            // 1800-2017 13.3.2, 13.4.2).
            || in_loops.iter().any(|n| b.uses.holds(n.id) && (bare || !anew(n)));
        self.routines.insert(name.id.0, left);
        let freed = !left && in_loops.iter().any(|n| b.uses.holds(n.id));
        let mut decls = Vec::new();
        block_local::collect_block_local_decls(body_of(r), &mut decls);
        for n in decls.iter().flat_map(|d| &d.names) {
            self.of_local.insert(n.name.id, (name.id.0, freed));
        }
        if !left {
            self.names.append(&mut b.names);
        }
    }

    /// The block-locals of the method `r` that have no slot under their source name: a slot stands for
    /// its name in the whole method, and a frame that does not start a variable anew keeps it from one
    /// turn of a loop to the next (IEEE 1800-2017 6.21: a variable starts at each entry to its block).
    /// True: one of them does not itself leak, so it gets no new name either.
    fn without_slot(
        &mut self,
        r: RoutineRef<'_>,
        record: &lexscope::BodyDecls,
        in_loops: &[&ast::Ident],
        anew: &dyn Fn(&ast::Ident) -> bool,
    ) -> bool {
        let (ports, body_decls) = match r {
            RoutineRef::Function(f) => (&f.ports, &f.body_decls),
            RoutineRef::Task(t) => (&t.ports, &t.body_decls),
        };
        let mut decls = Vec::new();
        block_local::collect_block_local_decls(body_of(r), &mut decls);
        let mut names = decls.iter().flat_map(|d| &d.names);
        let leaks = names.any(|n| self.uses.holds(n.name.id));
        let mut bare = false;
        for n in decls.iter().flat_map(|d| &d.names).map(|n| &n.name) {
            let same = |i: &ast::Ident| i.name == n.name;
            let declared = |mut ds: std::slice::Iter<ast::NetVarDecl>, auto: bool| {
                ds.any(|d| {
                    (!auto || d.lifetime == Some(true)) && d.names.iter().any(|m| same(&m.name))
                })
            };
            // Blocks alone that declare one name have a scope each (`feed_method_blocks`), but for one
            // of an `automatic` variable (`classify_scoped_block_locals`).
            let outer = self.uses.holds(n.id)
                && (same(name_of(r))
                    || ports.iter().any(|p| same(&p.name))
                    || declared(body_decls.iter(), false)
                    || record.uses_outer(&BTreeSet::from([n.name.clone()]), true)
                    || declared(decls.iter(), true));
            if outer || in_loops.iter().any(|i| same(i) && (leaks || !anew(i))) {
                self.methods.insert(n.id);
                bare |= !self.uses.holds(n.id);
            }
        }
        bare
    }

    /// Some routine leaks. Put in doubt every one of which something else is wrong today, whether it
    /// leaks or not: the leak of a caller, or its own, may have written the right value over it.
    fn hidden(&mut self, unit: &ast::SourceUnit) {
        each_routine(unit, &mut |_, r| {
            self.doubt_if(range_lost(r), r);
            if select_guessed(r) {
                self.guessed.insert(name_of(r).id.0);
            }
        });
        // In how many scopes a name is declared: a package, a module's top level, all below it.
        let mut homes: BTreeMap<String, u32> = BTreeMap::new();
        let mut home = |names: BTreeSet<String>| {
            names
                .into_iter()
                .for_each(|n| *homes.entry(n).or_default() += 1);
        };
        for it in &unit.items {
            match it {
                ast::TopItem::Module(m) | ast::TopItem::Interface(m) => {
                    let scopes = SelectScope::of_module(m);
                    let mut own = declared_by(&m.body, |s| !outside(m, s));
                    own.extend(m.params.iter().map(|p| p.name.name.clone()));
                    if let ast::PortList::Ansi(ports) = &m.ports {
                        own.extend(ports.iter().map(|p| p.name.name.clone()));
                    }
                    home(own);
                    home(scopes.nested_names().clone());
                    self.hidden_in(m, scopes.nested_names());
                }
                ast::TopItem::Package(m) => home(declared_by(&m.body, |_| true)),
                _ => {}
            }
        }
        for it in &unit.items {
            if let ast::TopItem::Package(m) = it {
                // A name the package imports is looked up where the routine is called.
                let own = declared_by(&m.body, |_| true);
                let other = homes.iter().filter(|(n, k)| **k > 1 && !own.contains(*n));
                let other = other.map(|(n, _)| n.clone()).collect();
                routines_of(&m.body, &mut |method, r| {
                    self.doubt_if(!method && record_of(r).uses_outer(&other, true), r);
                });
            }
        }
    }

    fn hidden_in(&mut self, m: &ast::ModuleDecl, nested: &BTreeSet<String>) {
        // An overridden type parameter gives its width alone (`T$w`): every variable of the type, the
        // module's too, is read as `[N:0]`.
        let of_body = m.body.iter().filter_map(|it| match it {
            ast::ModuleItem::Param(p) => Some(p),
            _ => None,
        });
        let mut params = m.params.iter().chain(of_body);
        let typed = params.any(|p| p.name.name.ends_with("$w"));
        // The compilation unit's items stand in the module as copies, but for those whose name the
        // module declares: a copied routine that uses such a name finds the module's
        // (docs/backlog/frozen-silent-wrong.md AF).
        let copied = declared_by(&m.body, |s| outside(m, s));
        // A static task is expanded where it is called, and one of a package or of `$unit` looks up
        // there a name it does not declare: a local or a constant of the caller's scope answers
        // (`inlined-body-free-name`). The module's own tasks do not, and are held back with them.
        let mut routines = BTreeSet::new();
        routines_of(&m.body, &mut |_, r| {
            routines.insert(name_of(r).name.clone());
        });
        let below = nested.difference(&routines).cloned().collect();
        routines_of(&m.body, &mut |method, r| {
            let (span, expanded) = match r {
                RoutineRef::Function(f) => (f.span, false),
                RoutineRef::Task(t) => (t.span, !t.automatic && !method),
            };
            let copy = outside(m, span);
            let uses = record_of(r);
            let doubt = typed
                || copy && uses.uses_outer(&copied, false)
                || expanded && uses.uses_outer(&below, true);
            self.doubt_if(doubt, r);
        });
    }

    fn doubt_if(&mut self, doubt: bool, r: RoutineRef<'_>) {
        if doubt {
            self.routines.insert(name_of(r).id.0, true);
        }
    }

    fn respell(&self, unit: &mut ast::SourceUnit) {
        unit.walk_ids(&mut |i: &mut ast::Ident| {
            if let Some(new) = self.uses.meant(i.id, &self.names) {
                i.name.clone_from(new);
            }
        });
    }
}

/// `name` as the source spells it.
pub(crate) fn source_name(name: &str) -> &str {
    if name.contains(MARK) {
        name.split(MARK).next().unwrap_or(name)
    } else {
        name
    }
}

/// `text` as the source spells it: a name, or a net's path (`--probe` finds it there ; no message of a
/// design without an error names a routine's variable).
fn unmark(text: &mut String) {
    while let Some(at) = text.find(MARK) {
        let id = at + MARK.len();
        let end = text[id..].find('_').map_or(text.len(), |n| id + n + 1);
        text.replace_range(at..end, "");
    }
}

/// The messages of an elaboration that may not be the one taken.
pub(crate) struct Kept<'a> {
    pub(crate) events: RefCell<Vec<LogEvent>>,
    pub(crate) sink: &'a dyn LogSink,
    /// Nothing leaks: this one is taken, and a message goes out at once.
    pub(crate) live: Rc<Cell<bool>>,
}

impl LogSink for Kept<'_> {
    fn emit(&self, event: LogEvent) {
        self.events.borrow_mut().push(event);
        if self.live.get() {
            let events = self.events.take();
            events.into_iter().for_each(|e| self.sink.emit(e));
        }
    }
}

pub(crate) type Elaborated = (Option<ir::SimIr>, Sidecars);

/// Elaborate `unit`, and again with its leaking block-locals respelled where that is the design's
/// answer (the head note). `once` is one elaboration. `unit` keeps its spelling.
pub(crate) fn elaborate_respelled(
    unit: &mut ast::SourceUnit,
    sink: &dyn LogSink,
    mut once: impl FnMut(&mut ast::SourceUnit, &dyn LogSink, Uses) -> (Elaborated, Uses),
) -> Elaborated {
    let mut any = false;
    each_routine(unit, &mut |_, r| any = any || declares(r));
    if !any {
        return once(unit, sink, Uses::default()).0;
    }
    let kept = |live: &Rc<Cell<bool>>| Kept {
        events: RefCell::default(),
        sink,
        live: live.clone(),
    };
    let no_leak = Rc::default();
    let log = kept(&no_leak);
    let first = Uses {
        first: Some(no_leak),
        ..Uses::default()
    };
    let (mut out, first) = once(unit, &log, first);
    let mut events = log.events.into_inner();
    let leaks = first.leaks.clone();
    let used = match &out.0 {
        Some(ir) => first.used(ir, &out.1),
        None => BTreeSet::new(),
    };
    let sure = |used: &BTreeSet<u32>| used.iter().all(|r| !leaks.routines[r]);
    if !used.is_empty() && sure(&used) {
        // Every routine that is sure, used or not: a changed constant can pick another one.
        leaks.respell(unit);
        let log = kept(&Rc::default());
        let second = Uses {
            leaks: leaks.clone(),
            respelled: true,
            valued: first.valued,
            ..Uses::default()
        };
        let (mut other, second) = once(unit, &log, second);
        let taken = other.0.as_ref().is_some_and(|ir| {
            let used = second.used(ir, &other.1);
            !second.lost.get() && sure(&used) && used.is_disjoint(&second.alone.borrow())
        });
        if taken {
            other.1.net_names.iter_mut().for_each(unmark);
            events = log.events.into_inner();
            out = other;
        }
        unit.walk_ids(&mut |i: &mut ast::Ident| unmark(&mut i.name));
    }
    events.into_iter().for_each(|e| sink.emit(e));
    out
}
