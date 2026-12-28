//! Which static tasks start their `automatic` locals anew at each entry.
//!
//! IEEE 1800-2017 6.21: each activation of a block has its own. vita lowers a static task (or void
//! function) into its callers, so its locals are nets that further calls use again. [`rules`] decides
//! for a task as a whole, from the text of the whole design and before anything is lowered:
//!
//! 1. It takes no time and starts no process: two calls are never alive together. One set of nets, started
//!    anew at each entry ([`Rule::EachEntry`]).
//! 2. It can wait, and every call of it stands in a safe place: the text of an `initial` or `always`
//!    process outside the arms that nobody waits for, or the body of a static task that is itself called
//!    from safe places only. There one runner, a process or an arm of a `fork .. join`, is in one call at a
//!    time. Each has nets of its own, started anew at each entry ([`Rule::EachRunner`]).
//! 3. Everything else has no rule and is lowered as if nothing were known: one set of nets for the scope of the
//!    call, and the initial values at the first call that is lowered (`static-task-auto-local`).
//!
//! What outlives a call must not see the next one start the locals: a task whose locals an arm of
//! `join_any` or `join_none`, a `$strobe` or a `force` can read has no rule either. One of a task that it
//! calls cannot: a formal is a net of its own, and gets a copy (`inline_task.rs`).
//!
//! An array of many elements is not started anew: no statement writes a whole one, and a write for each
//! element at each call costs more than the call. Without an initial value it alone is left out under 1.
//! (`default_auto_local`). With one, or under 2., the task has no rule ([`keeps_array`]).
//!
//! Calls are known by the last segment of the callee's name. Each name in the design that is neither a
//! declaration nor a call in a safe place counts as a call from an unknown one.

use super::*;
use hdl_ast::number::UseWalk;
use hdl_ast::range_rules;

/// How the `automatic` locals of a static task start anew.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Rule {
    /// One set of nets.
    EachEntry,
    /// One set for each runner that calls.
    EachRunner,
}

/// The rules by the task's name and its offset. `None`, or no entry: the task has none.
pub(crate) type Rules = BTreeMap<(String, u32), Option<Rule>>;

/// What runs the statement that is being lowered: a process, by the offset of its text (a second pass
/// over the text is the same runner), and the arms of forks it stands in, from the outside, each by the
/// fork's offset and the arm's number.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Runner {
    proc: u32,
    arms: Vec<(u32, u32)>,
}

impl Elaborator<'_> {
    /// The rule of the static task `task`.
    pub(crate) fn auto_rule(&self, task: &ast::TaskDef) -> Option<Rule> {
        if self.auto_rules.is_empty() {
            return None;
        }
        let key = (task.name.name.clone(), task.name.span.lo);
        self.auto_rules.get(&key).copied().flatten()
    }

    /// The process whose text stands at `lo` runs what is lowered from here on.
    pub(crate) fn enter_runner(&mut self, lo: u32) {
        self.runner = Runner {
            proc: lo,
            arms: Vec::new(),
        };
    }

    /// Run `f`, the lowering of the arm `nth` of the fork at `fork_lo`.
    pub(crate) fn in_arm<R>(
        &mut self,
        fork_lo: u32,
        nth: usize,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.runner.arms.push((fork_lo, nth as u32));
        let r = f(self);
        self.runner.arms.pop();
        r
    }

    /// The number of the running process, or arm, among those that call a task from one place, in the
    /// order they are lowered. `scope`: the number of the scope the task is lowered in ; `seg`: the segment
    /// of the first one's locals.
    pub(crate) fn runner_number(&mut self, scope: u32, seg: &str) -> usize {
        debug_assert!(!self.in_frame_body(), "a call in a frame has no runner");
        let all = self.runners.entry((scope, seg.to_string())).or_default();
        let known = all.iter().position(|r| *r == self.runner);
        known.unwrap_or_else(|| {
            all.push(self.runner.clone());
            all.len() - 1
        })
    }
}

/// The rule of each static task of `unit` with an `automatic` local.
pub(crate) fn rules(unit: &mut ast::SourceUnit) -> Rules {
    let mut out = Rules::new();
    let mut waiting = Vec::new();
    {
        let book = Book::of(unit);
        for (t, autos) in &book.autos {
            let waits = book.can_overlap(&t.body);
            let rule = if Book::outlives(t, autos) || keeps_array(t, waits) {
                None
            } else if waits {
                waiting.push((t.name.name.clone(), t.name.span.lo));
                Some(Rule::EachRunner)
            } else {
                Some(Rule::EachEntry)
            };
            put(&mut out, t, rule);
        }
    }
    if waiting.is_empty() {
        return out;
    }
    let mut calls = Calls::default();
    for_each_item(unit, &mut |it| calls.note_item(it));
    let mut all: BTreeMap<String, usize> = calls.known.keys().map(|n| (n.clone(), 0)).collect();
    unit.walk_ids(&mut |i: &mut ast::Ident| {
        if let Some(n) = all.get_mut(tail_name(&i.name)) {
            *n += 1;
        }
    });
    let mut seen = BTreeMap::new();
    for key in waiting {
        if !calls.safe(&key.0, &all, &mut seen) {
            out.insert(key, None);
        }
    }
    // A task without a rule keeps its nets, also where it is called from one with nets for each runner:
    // then that one has no rule either.
    let book = Book::of(unit);
    let without: BTreeSet<&str> = (out.iter())
        .filter(|(_, r)| r.is_none())
        .map(|((n, _), _)| n.as_str())
        .collect();
    let lost: Vec<_> = (book.autos.iter())
        .filter(|(t, _)| book.reaches(&t.name.name, &without, &mut BTreeSet::new()))
        .map(|(t, _)| (t.name.name.clone(), t.name.span.lo))
        .collect();
    for key in lost {
        if out.get(&key) == Some(&Some(Rule::EachRunner)) {
            out.insert(key, None);
        }
    }
    out
}

/// Two tasks at one offset (two compiled files) have one rule, or none.
fn put(out: &mut Rules, t: &ast::TaskDef, rule: Option<Rule>) {
    out.entry((t.name.name.clone(), t.name.span.lo))
        .and_modify(|r| *r = r.filter(|r| Some(*r) == rule))
        .or_insert(rule);
}

/// The last segment of a name that the parser may have joined with its package's.
fn tail_name(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

/// The name a call reaches a routine by that can be lowered in place: one segment.
fn lone_name(callee: &ast::HierPath) -> Option<&str> {
    match callee.segments.as_slice() {
        [one] => Some(tail_name(&one.name)),
        _ => None,
    }
}

/// Every item of the modules, interfaces and packages, those in generate blocks too.
fn for_each_item<'a>(unit: &'a ast::SourceUnit, f: &mut impl FnMut(&'a ast::ModuleItem)) {
    fn gen<'a>(items: &'a [ast::GenItem], f: &mut impl FnMut(&'a ast::ModuleItem)) {
        for it in items {
            match it {
                ast::GenItem::For { body, .. } | ast::GenItem::Block { items: body, .. } => {
                    gen(body, f)
                }
                ast::GenItem::If { then_b, else_b, .. } => {
                    gen(then_b, f);
                    gen(else_b, f);
                }
                ast::GenItem::Case { items, .. } => {
                    for ci in items {
                        let (ast::GenCaseItem::Match { body, .. }
                        | ast::GenCaseItem::Default { body, .. }) = ci;
                        gen(body, f);
                    }
                }
                ast::GenItem::Item(mi) => one(mi, f),
            }
        }
    }
    fn one<'a>(it: &'a ast::ModuleItem, f: &mut impl FnMut(&'a ast::ModuleItem)) {
        match it {
            ast::ModuleItem::Generate(g) => gen(&g.items, f),
            _ => f(it),
        }
    }
    for it in &unit.items {
        if let ast::TopItem::Module(m) | ast::TopItem::Interface(m) | ast::TopItem::Package(m) = it
        {
            m.body.iter().for_each(|it| one(it, f));
        }
    }
}

/// The calls that stand in a safe place, if the routine they stand in is called from such places.
#[derive(Default)]
struct Calls {
    /// How often a name stands for a declaration, an import, or a call in a safe place.
    known: BTreeMap<String, usize>,
    /// By the name of a task: the static tasks whose bodies call it.
    from: BTreeMap<String, BTreeSet<String>>,
}

impl Calls {
    fn note_item(&mut self, it: &ast::ModuleItem) {
        match it {
            ast::ModuleItem::Proc(p) if p.kind != ast::ProcKind::Final => {
                self.note_stmt(&p.body, None)
            }
            ast::ModuleItem::Task(t) => {
                self.saw(&t.name.name);
                // The body of an automatic one runs in a frame, and so does that of one with an array
                // for a formal (`build_task_frame_set`).
                if !t.automatic && t.ports.iter().all(|p| p.unpacked.is_empty()) {
                    self.note_stmt(&t.body, Some(&t.name.name));
                }
            }
            ast::ModuleItem::Func(f) => self.saw(&f.name.name),
            ast::ModuleItem::Import(ast::ImportDecl { item: Some(i), .. }) => self.saw(&i.name),
            _ => {}
        }
    }

    fn saw(&mut self, name: &str) {
        *self.known.entry(tail_name(name).to_string()).or_default() += 1;
    }

    /// The calls in `st`, a statement in a safe place of a process or of the task `rtn`.
    fn note_stmt(&mut self, st: &ast::Stmt, rtn: Option<&str>) {
        match st {
            ast::Stmt::UserTaskCall { name, .. } => {
                if let Some(callee) = lone_name(name) {
                    self.saw(callee);
                    if let Some(r) = rtn {
                        let from = self.from.entry(callee.to_string()).or_default();
                        from.insert(tail_name(r).to_string());
                    }
                }
            }
            // Its arms can live on when it is left. The action blocks of an assertion are not looked at.
            ast::Stmt::Fork { join, .. } if *join != ast::JoinKind::Join => {}
            ast::Stmt::If {
                assertion: Some(_), ..
            } => {}
            _ => crate::block_local::for_each_nested_stmt(st, |s, _| self.note_stmt(s, rtn)),
        }
    }

    /// Does every call of `name` stand in a safe place ? `all`: how often each name stands in the design ;
    /// `seen`: the answers so far, `false` while one is being looked for: a task that calls itself runs in a
    /// frame.
    fn safe(
        &self,
        name: &str,
        all: &BTreeMap<String, usize>,
        seen: &mut BTreeMap<String, bool>,
    ) -> bool {
        if let Some(&s) = seen.get(name) {
            return s;
        }
        seen.insert(name.to_string(), false);
        let safe = self.known.get(name) == all.get(name)
            && (self.from.get(name).into_iter().flatten()).all(|r| self.safe(r, all, seen));
        seen.insert(name.to_string(), safe);
        safe
    }
}

#[derive(Clone, Copy)]
enum Rtn<'a> {
    Task(&'a ast::TaskDef),
    Func(&'a ast::FunctionDef),
}

impl<'a> Rtn<'a> {
    fn rtn_stmt(self) -> &'a ast::Stmt {
        match self {
            Rtn::Task(t) => &t.body,
            Rtn::Func(f) => &f.body,
        }
    }

    /// Its body is lowered once, on its own.
    fn framed(self) -> bool {
        match self {
            Rtn::Task(t) => t.automatic,
            Rtn::Func(f) => f.automatic,
        }
    }
}

/// The routines of the design by name. One name can be declared in several places: what one of them does,
/// the name does.
struct Book<'a> {
    rtns: BTreeMap<&'a str, Vec<Rtn<'a>>>,
    /// The static tasks with an `automatic` local, and the names of those.
    autos: Vec<(&'a ast::TaskDef, BTreeSet<String>)>,
    /// The names whose call can take time.
    wait: BTreeSet<&'a str>,
}

impl<'a> Book<'a> {
    fn of(unit: &'a ast::SourceUnit) -> Self {
        let mut book = Book {
            rtns: BTreeMap::new(),
            autos: Vec::new(),
            wait: BTreeSet::new(),
        };
        for_each_item(unit, &mut |it| {
            if let ast::ModuleItem::Task(t) = it {
                let autos = match t.automatic {
                    true => BTreeSet::new(),
                    false => auto_names(t),
                };
                if !autos.is_empty() {
                    book.autos.push((t, autos));
                }
            }
        });
        if book.autos.is_empty() {
            return book;
        }
        for_each_item(unit, &mut |it| {
            let (name, rtn) = match it {
                ast::ModuleItem::Task(t) => (&t.name, Rtn::Task(t)),
                ast::ModuleItem::Func(f) => (&f.name, Rtn::Func(f)),
                _ => return,
            };
            book.rtns
                .entry(tail_name(&name.name))
                .or_default()
                .push(rtn);
        });
        // Asked again until no further one can.
        loop {
            let more: Vec<&'a str> = (book.rtns.iter())
                .filter(|(n, rs)| {
                    !book.wait.contains(*n) && rs.iter().any(|r| book.can_overlap(r.rtn_stmt()))
                })
                .map(|(n, _)| *n)
                .collect();
            if more.is_empty() {
                return book;
            }
            book.wait.extend(more);
        }
    }

    /// Can two calls of a static task with this `body` be alive at the same time: does it wait, or start
    /// a process ? An unknown callee may wait.
    fn can_overlap(&self, body: &ast::Stmt) -> bool {
        crate::da::body_advances_time(body, &|callee| match lone_name(callee) {
            Some(n) => self.wait.contains(n) || !self.rtns.contains_key(n),
            None => true,
        }) || any_stmt(body, &mut |s| matches!(s, ast::Stmt::Fork { .. }))
    }

    /// Can something that outlives a call of `t` touch one of its locals `autos` ?
    fn outlives(t: &ast::TaskDef, autos: &BTreeSet<String>) -> bool {
        let touched = |s: &ast::Stmt| mentions(s, autos);
        any_stmt(&t.body, &mut |s| match s {
            ast::Stmt::Fork { join, stmts, .. } => {
                *join != ast::JoinKind::Join && stmts.iter().any(touched)
            }
            _ => stays(s) && touched(s),
        })
    }

    /// Does a call of `name` lower the body of one of `targets` in place ? Every identifier of a body
    /// that is a routine's name counts as a call. `seen`: the names that were asked about.
    fn reaches(&self, name: &str, targets: &BTreeSet<&str>, seen: &mut BTreeSet<String>) -> bool {
        let mut callees = BTreeSet::new();
        let rtns = self.rtns.get(tail_name(name)).into_iter().flatten();
        for r in rtns.filter(|r| !r.framed()) {
            (r.rtn_stmt().clone()).walk_ids(&mut |i: &mut ast::Ident| {
                let n = tail_name(&i.name);
                if self.rtns.contains_key(n) {
                    callees.insert(n.to_string());
                }
            });
        }
        (callees.iter()).any(|c| {
            targets.contains(c.as_str())
                || (seen.insert(c.clone()) && self.reaches(c, targets, seen))
        })
    }
}

/// A statement that reads its operands after it has run: at the end of the time step, or as long as it holds.
fn stays(s: &ast::Stmt) -> bool {
    match s {
        ast::Stmt::SysTaskCall { name, .. } => crate::hoist::is_deferred_print_task(&name.name),
        ast::Stmt::Assign { .. }
        | ast::Stmt::Force { .. }
        | ast::Stmt::DeferredAssert { .. }
        | ast::Stmt::ConcurrentAssert { .. }
        | ast::Stmt::CoverProperty { .. } => true,
        _ => false,
    }
}

/// Does one of `names` stand anywhere in `st` ? Every identifier is looked at, those too that no walker of
/// statements reads (the `iff` of an event, the action of an assertion).
pub(crate) fn mentions(st: &ast::Stmt, names: &BTreeSet<String>) -> bool {
    let mut found = false;
    (st.clone()).walk_ids(&mut |i: &mut ast::Ident| found |= names.contains(&i.name));
    found
}

/// Is one of the statements in `st`, itself too, a `hit` ?
pub(crate) fn any_stmt<'a>(st: &'a ast::Stmt, hit: &mut impl FnMut(&'a ast::Stmt) -> bool) -> bool {
    let mut found = hit(st);
    crate::block_local::for_each_nested_stmt(st, |s, _| found = found || any_stmt(s, hit));
    found
}

/// Has `t` an `automatic` array of many elements that one set of nets must keep ? One with an initial value ;
/// where the task `waits`, each other one too: what a further runner's call wrote is in it today.
fn keeps_array(t: &ast::TaskDef, waits: bool) -> bool {
    let kept = |n: &ast::DeclName| (waits || n.init.is_some()) && has_many_elements(&n.unpacked);
    auto_decls(t).iter().any(|d| d.names.iter().any(kept))
}

/// Can `dims` make more than [`inline_task_locals::ENTRY_ELEMENTS`] elements ? A bound that is no literal can.
fn has_many_elements(dims: &[ast::Dim]) -> bool {
    let lit = |e: &ast::Expr| u32::try_from(ast_decimal_lit_i64(e)?).ok();
    let len = dims.iter().try_fold(1u32, |len, d| {
        let n = match d {
            ast::Dim::Range(r) => {
                let (m, l) = (lit(&r.msb)?, lit(&r.lsb)?);
                let (lo, hi) = range_rules::low_high(m, l);
                range_rules::span_u32_checked(lo.into(), hi.into())?
            }
            ast::Dim::Size(e) => lit(e)?,
            // One handle.
            ast::Dim::Dyn | ast::Dim::Queue(_) | ast::Dim::Assoc(_) => 1,
        };
        range_rules::dim_mul_u32(len, n)
    });
    len.is_none_or(|n| n > inline_task_locals::ENTRY_ELEMENTS)
}

/// The names of the `automatic` locals of `t`.
fn auto_names(t: &ast::TaskDef) -> BTreeSet<String> {
    (auto_decls(t).iter())
        .flat_map(|d| d.names.iter().map(|n| n.name.name.clone()))
        .collect()
}

/// The declarations of the `automatic` locals of `t`.
fn auto_decls(t: &ast::TaskDef) -> Vec<ast::NetVarDecl> {
    let mut decls: Vec<_> = (t.body_decls.iter().map(|d| (Vec::new(), d.clone()))).collect();
    crate::block_local::collect_block_local_decls_spanned(&t.body, &mut Vec::new(), &mut decls);
    let auto = |d: &ast::NetVarDecl| d.lifetime == Some(true) && !rtn_store::is_static_item(d);
    (decls.into_iter().map(|(_, d)| d).filter(auto)).collect()
}
