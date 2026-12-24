//! frame body lowering — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// Is the result of this static function put back to its type's default at every call: a 2-state
/// integral or a real one ? Every other result keeps what the call before left in it. (The reset
/// itself is left out where no call could see it: [`result_written_first`].)
pub(crate) fn result_restarts(func: &ast::FunctionDef) -> bool {
    func.ret_two_state
        || matches!(
            func.ret_type,
            ast::ParamType::Real | ast::ParamType::Realtime
        )
}

/// What the lowering of ONE routine's body has noted by the body's own block numbers
/// (the four `pending_*` tables): [`Elaborator::take_body_rows`], [`Elaborator::file_body`].
pub(crate) struct BodyRows {
    calls: Vec<(u32, TaskCallInfo)>,
    marks: Vec<(u32, read_set::ReadMark)>,
    forks: Vec<(u32, JoinMode)>,
    hier_calls: Vec<DeferredHierTaskCall>,
}

impl Elaborator<'_> {
    /// Emit a statement that evaluates `call` (for its side effects) and discards
    /// the result. Inside a METHOD body the target is the frame-local `$discard`
    /// slot (the write must land in-frame); in a process body a fresh module net.
    /// R4: lower a `return <expr>` value. `return $sformatf(...)` (a string return,
    /// IEEE §6.16) builds the `Sformatf` SysFunc directly — the SAME IR the direct-rhs
    /// blocking-assign special (`sformatf_special`) produces — so the string return slot
    /// stores a rendered string (the generic `lower_expr` would reject `$sformatf`
    /// outside a blocking-assign rhs). Any other value takes the normal width-context
    /// path, byte-identical to before.
    pub(crate) fn lower_return_rhs(&mut self, val: &ast::Expr, ctx_w: u32) -> u32 {
        if let ast::ExprKind::SysCall { name, args } = &val.kind {
            if name.name == "$sformatf"
                && matches!(
                    args.first().map(|a| &a.kind),
                    Some(ast::ExprKind::StrLit { .. })
                )
            {
                let arg_ids: Vec<u32> = self.lower_sformatf_args(args);
                return self.push_expr(ir::Expr::SysFunc {
                    which: ir::SysFuncId::Sformatf,
                    args: arg_ids,
                });
            }
        }
        // §4.5.252: a string `return` renders through `format_args_str` too, so a
        // `$sformatf` inside the returned expression (`return {s, $sformatf(…)}`) may
        // lower as a plain node rather than staying loud.
        let saved_ok = std::mem::replace(&mut self.sformatf_expr_ok, true);
        let id = if ctx_w == 0 {
            self.lower_expr(val)
        } else {
            self.lower_ctx_or_plain(val, ctx_w)
        };
        self.sformatf_expr_ok = saved_ok;
        id
    }

    /// R2 intermediate: give EVERY subroutine this module declares a
    /// [`SubroutineRoute`] row, so one that is declared and never called still
    /// reports whether it would have been framed. Idempotent across the instances
    /// of a module — same key, same route — and the call seams
    /// (`note_subroutine_route`) only add to `sites` on top of it.
    ///
    /// ⚠️ The route here is read from the SAME two sets `lower_frame_funcs` is
    /// about to reserve from, not from a re-run of the predicates. A row that
    /// disagreed with the lowering would be worse than no row.
    ///
    /// The DECLARATION site comes from the routine definition's own `name.span`,
    /// which is the same span `frame_decl_locs` resolves per FuncId — so a static
    /// row and every runtime row it folds carry one identical triple. `None`
    /// (no `SpanResolver`) never overwrites a site already resolved.
    fn seed_subroutine_routes(
        &mut self,
        frame_set: &std::collections::BTreeSet<RtnKey>,
        task_set: &std::collections::BTreeSet<RtnKey>,
    ) {
        let module = self.inst_stack.last().cloned().unwrap_or_default();
        // The spans are collected FIRST: `decl_loc` borrows `self`, and the
        // `entry()` below borrows it mutably.
        let fnames: Vec<(RtnKey, ast::Span)> = self
            .func_table
            .iter()
            .map(|(k, e)| (k, e.filed()))
            .map(|(n, d)| (n.clone(), d.name.span))
            .collect();
        let tnames: Vec<(RtnKey, ast::Span)> = self
            .task_table
            .iter()
            .map(|(k, e)| (k, e.filed()))
            .map(|(n, d)| (n.clone(), d.name.span))
            .collect();
        for (name, sp) in fnames {
            let framed = frame_set.contains(&name);
            let decl = self.decl_loc(sp);
            let e = self
                .subroutine_routes
                .entry((module.clone(), lexscope::rtn_obs_name(&name)))
                .or_default();
            e.is_task = false;
            e.framed = framed;
            if decl.is_some() {
                e.decl = decl;
            }
        }
        for (name, sp) in tnames {
            let framed = task_set.contains(&name);
            let decl = self.decl_loc(sp);
            let e = self
                .subroutine_routes
                .entry((module.clone(), lexscope::rtn_obs_name(&name)))
                .or_default();
            e.is_task = true;
            e.framed = framed;
            if decl.is_some() {
                e.decl = decl;
            }
        }
    }

    /// R2 intermediate: record ONE FRAME call site, by FuncId.
    ///
    /// ⚠️ Taking a FuncId and not a name is the whole point. A frame call is
    /// emitted from THREE places (`emit_frame_call`, `emit_frame_func_out_call`,
    /// `emit_frame_task_call`) and reached from at least eight — the four hoists,
    /// two `stmt_main` statement forms, and the two expression paths. A census
    /// written at the CALLERS undercounted silently: an out-formal call measured
    /// `sites: 0` for two real call sites, because the hoist rewrites it before
    /// `inline_function` ever sees it. Recording inside the emitters makes the
    /// three of them the entire census, and `frame_keys` is what lets them do it
    /// without a name to thread.
    pub(crate) fn note_frame_call(&mut self, fid: u32) {
        // `None` = a FuncId that owns no row (a class method — uncounted by
        // design). Out of range is unreachable now that `push_func` mints every
        // FuncId with its key; it used to be the SILENT half of the desync.
        let Some(Some(key)) = self.frame_keys.get(fid as usize).cloned() else {
            return;
        };
        let is_task = self.funcs.get(fid as usize).is_some_and(|f| f.is_task);
        // The FuncId already owns the resolved declaration site the runtime rows
        // print, so the static row takes THAT value rather than re-resolving a
        // span — the two objects join on it, and two resolvers are free to
        // disagree.
        let decl = self.frame_decl_locs.get(fid as usize).cloned().flatten();
        self.note_subroutine_route(&key, is_task, true, decl);
    }

    /// R2 intermediate: record that ONE call site to `name` was lowered under
    /// `framed`. `note_frame_call` above is the frame half; the INLINE half is
    /// called directly from the fall-throughs in `inline_function` /
    /// `inline_task`, which is where a call is decided NOT to be a frame.
    /// `framed` is overwritten here on purpose — the seed only supplies the
    /// never-called case, and the route that ran wins.
    ///
    /// `decl` is applied only when it is `Some`: a caller without a resolved
    /// site must not erase one the seam or the seed already resolved.
    pub(crate) fn note_subroutine_route(
        &mut self,
        name: &RtnKey,
        is_task: bool,
        framed: bool,
        decl: Option<DeclLoc>,
    ) {
        let module = self.inst_stack.last().cloned().unwrap_or_default();
        let e = self
            .subroutine_routes
            .entry((module, lexscope::rtn_obs_name(name)))
            .or_default();
        e.is_task = is_task;
        e.framed = framed;
        e.sites += 1;
        if decl.is_some() {
            e.decl = decl;
        }
    }

    /// Record the per-function CALL-SHAPE flags one framed function needs, from its
    /// AST alone. Every one of them is consulted WHILE bodies are lowered, so all of
    /// them must be recorded for every framed function BEFORE any body is lowered.
    ///
    /// Called from the step-6.5 loop below over `build_frame_set`, and from
    /// [`Self::frame_scoped_pkg_routines`] (`pkg_scoped_frames.rs`) for the callees a
    /// scoped `pk::g()` call injects AFTER that barrier — the same predicate decides
    /// both, so a late-framed callee reaches the engine in the same call shape its
    /// early-framed import twin does.
    pub(crate) fn note_frame_func_flags(&mut self, name: &RtnKey, f: &ast::FunctionDef) {
        // R5-B: an output/inout formal routes the call to the copy-out path
        // (`emit_frame_func_out_call`) + the hoist.
        if f.ports
            .iter()
            .any(|p| !matches!(p.dir, ast::PortDir::Input))
        {
            self.inout_func_names.insert(name.clone());
        }
        // §4.5.179: an `input` dyn-array formal makes a BURIED call hoist to a
        // `__t = f(a)` temp (re-triggering §4.5.177's marker).
        if f.ports.iter().any(|p| self.is_input_dyn_array_formal(p)) {
            self.dyn_formal_func_names.insert(name.clone());
        }
        // §3.b: a body that writes a MODULE net needs the `&mut` statement
        // executor, and needs the `Terminator::Call` shape to be routed there —
        // the same two things an output/inout formal buys above. Decided from the
        // AST, HERE, before any body is lowered, because the set is consulted
        // WHILE bodies are lowered: a caller whose name sorts first is lowered
        // before its callee, and a decision derived from the callee's own blocks
        // would not exist yet (`f2` calling `fw` reached the engine as a plain
        // `Expr::Call` and panicked `frame write targets a frame-local net`).
        if self.func_body_writes_outside_name(f) {
            self.body_write_func_names.insert(name.clone());
            self.inout_func_names.insert(name.clone());
        }
    }

    /// Reserve + lower every frame function of the CURRENT module instance. Runs
    /// at step 6.5: RESERVE all (sorted) so a call to a not-yet-lowered frame func
    /// resolves (breaks self + mutual recursion), then lower each body. No-op when
    /// the module declares no automatic/recursive functions.
    pub(crate) fn lower_frame_funcs(&mut self) {
        let frame_set = self.build_frame_set();
        let task_set = self.build_task_frame_set(); // B2
        self.seed_subroutine_routes(&frame_set, &task_set);
        // R5-B: record which framed functions have an output/inout formal so their
        // calls route to the copy-out path (`emit_frame_func_out_call`) + the hoist.
        self.inout_func_names.clear();
        // §3.b: rebuilt below by `lower_frame_func_body`, one entry per framed function
        // whose own body writes a module net.
        self.body_write_func_names.clear();
        // §4.5.179: record which FRAMED functions have an `input` dyn-array formal, so a
        // BURIED call to one is hoisted to a `__t = f(a)` temp (re-triggering §4.5.177's
        // marker). Only `frame_set` members — an R2-inlinable (straight-line) dyn-formal
        // function is inline-aliased, never framed, so it is (correctly) excluded here.
        self.dyn_formal_func_names.clear();
        for name in &frame_set {
            if let Some(f) = self
                .func_table
                .get(name)
                .map(crate::lexscope::RtnEntry::filed)
                .cloned()
            {
                self.note_frame_func_flags(name, &f);
            }
        }
        if frame_set.is_empty() && task_set.is_empty() {
            return;
        }
        // RESERVE (sorted name order = deterministic net/FuncId allocation). A static routine of a
        // package or of `$unit` that already has its frame is not lowered again (`rtn_store.rs`).
        let mut adopted: BTreeSet<RtnKey> = BTreeSet::new();
        for name in &frame_set {
            let func = self
                .func_table
                .get(name)
                .map(crate::lexscope::RtnEntry::filed)
                .expect("frame func in table")
                .clone();
            if self.adopt_home_func(name, &func) {
                adopted.insert(name.clone());
                continue;
            }
            self.with_rtn_decl_scope(name, |s| s.reserve_frame_func(name, &func));
        }
        // B2: reserve frame TASKS (after functions; sorted within tasks).
        let mut adopted_tasks: BTreeSet<RtnKey> = BTreeSet::new();
        for name in &task_set {
            let task = self
                .task_table
                .get(name)
                .map(crate::lexscope::RtnEntry::filed)
                .expect("frame task in table")
                .clone();
            if self.adopt_home_task(name, &task) {
                adopted_tasks.insert(name.clone());
                continue;
            }
            self.with_rtn_decl_scope(name, |s| s.reserve_frame_task(name, &task));
        }
        // LOWER each function body (sorted) — every frame_idx is now reserved.
        let first_block = self.func_blocks.len() as u32;
        for name in frame_set.iter().filter(|n| !adopted.contains(*n)) {
            let func = self
                .func_table
                .get(name)
                .map(crate::lexscope::RtnEntry::filed)
                .expect("frame func in table")
                .clone();
            let fid = self.frame_idx[name];
            self.with_rtn_decl_scope(name, |s| s.lower_frame_func_body(name, &func, fid));
        }
        // R22 §3.1 (function half): a framed FUNCTION whose body carries an effect the
        // `&self` executor cannot perform MUST reach the engine as a `Terminator::Call` —
        // that is the only call shape the `run_process` router can look at. A function
        // with an output/inout formal already gets one (it is in `inout_func_names`); an
        // INPUT-ONLY one does not: `r = rd(fd)` lowers to an `Expr::Call` that `eval`
        // runs through the synchronous `&self` `run_task`, where the effect silently does
        // nothing. Joining the same set routes it through `emit_frame_func_out_call`,
        // whose only out-bind is the return slot.
        //
        // THIS is the only correct point in the pass. It has to be after the function
        // bodies above (the predicate walks them) and before the task bodies below (a
        // frame TASK body may call such a function, and unlike a frame FUNCTION body it
        // is allowed to — `classify_frame_body` runs with `allow_call = true` for tasks).
        // Doing it later, alongside the task rejects, left exactly that shape loud: the
        // task body was already lowered with a plain `Expr::Call` by the time the name
        // joined the set.
        //
        // Keyed on `func_body_needs_stmt_executor`, NOT on the suspendable set. The two
        // differ, and using the suspendable set here was measured wrong: a `foreach` over
        // a dyn-array formal desugars to `b.first(i)` / `b.next(i)`, which puts the
        // function in that set, but the `&self` executor runs it correctly (the key is a
        // body-local). Rerouting it cost a working design its dyn-array input formal,
        // which only the direct-call path can bind — over-marking is free for the SUSPEND
        // classifier and is not free for anything that changes a call's SHAPE.
        //
        // §3.b joins the same set on the second half of the same question — a body that
        // WRITES A MODULE NET — but from the AST, in the port loop above, because that
        // half must be known before any body is lowered (see the comment there).
        for name in &frame_set {
            let Some(&fid) = self.frame_idx.get(name) else {
                continue;
            };
            if !self.funcs[fid as usize].is_task
                && ir::func_body_needs_stmt_executor(
                    &self.funcs,
                    &self.func_blocks,
                    &self.stmts,
                    &self.exprs,
                    fid,
                )
            {
                self.inout_func_names.insert(name.clone());
            }
        }
        // B2: lower each frame TASK body (sorted) — task_frame_idx all reserved,
        // so self + mutual task recursion resolves.
        for name in task_set.iter().filter(|n| !adopted_tasks.contains(*n)) {
            let task = self
                .task_table
                .get(name)
                .map(crate::lexscope::RtnEntry::filed)
                .expect("frame task in table")
                .clone();
            let fid = self.task_frame_idx[name];
            self.with_rtn_decl_scope(name, |s| s.lower_frame_task_body(name, &task, fid));
        }
        self.settle_nested_call_targets(first_block);
        self.resolve_frame_task_rejects();
    }

    /// An unsupported array local that the task's text names nowhere but in its declaration is
    /// no reason to refuse the task: no access reaches its one-element stand-in. Asked of the
    /// text, for a `$size` of it is folded and leaves no trace in the lowered body ; and by
    /// spelling alone, so any other identifier of that name keeps the refusal -- bar two
    /// (R10-77): what stands in the statements of a block that declares the name again is that
    /// block's (its declarations, an initializer included, stay the outer scope's), and the
    /// formal of a named argument of a task-call statement (`x(.q(t))`) names no variable.
    /// An unpacked array among the inner declarators takes nothing: the refusal stays.
    fn forget_unused_array_locals(&mut self, task: &ast::TaskDef, base_net: u32, len: u32) {
        let window = base_net..base_net + len;
        if self
            .frame_array_local
            .range(window.clone())
            .next()
            .is_none()
        {
            return;
        }
        let mut nested = Vec::new();
        block_local::collect_block_local_decls_spanned(&task.body, &mut Vec::new(), &mut nested);
        let decls = || task.body_decls.iter().chain(nested.iter().map(|(_, d)| d));
        let count = |ds: &mut dyn Iterator<Item = &ast::NetVarDecl>, name: &str| {
            ds.flat_map(|d| &d.names)
                .filter(|n| n.name.name == name)
                .count()
        };
        let unused = |name: &str| {
            let (mut kids, mut formals) = (Vec::new(), 0);
            redeclaring_blocks(&task.body, name, true, &mut kids, &mut formals);
            let inner_names = nested.iter().flat_map(|(_, d)| &d.names);
            let (mut taken, mut deeper) = (0, 0);
            for k in &kids {
                let (ast::Stmt::Block { stmts, .. } | ast::Stmt::Fork { stmts, .. }) = k else {
                    continue;
                };
                if inner_names
                    .clone()
                    .any(|n| n.name.name == name && !n.unpacked.is_empty())
                {
                    break;
                }
                taken += ast::number::times_spelled(stmts, name);
                let mut inner = Vec::new();
                stmts
                    .iter()
                    .for_each(|s| block_local::collect_block_local_decls(s, &mut inner));
                deeper += count(&mut inner.iter(), name);
            }
            let declared = count(&mut decls(), name) - deeper;
            ast::number::times_spelled(task, name) - taken - formals == declared
        };
        self.frame_array_local
            .retain(|net, name| !window.contains(net) || !unused(name));
    }

    /// Write the callee's entry into every nested `Terminator::Call` of the bodies
    /// lowered since `first_block`.
    ///
    /// Bodies are lowered in name order, so a call to a task whose name sorts after its
    /// caller's was emitted while the callee's `FuncDef.entry` was still the reservation's 0:
    /// the target named whichever routine owns block 0. `compute_suspendable_tasks` then
    /// missed the edge, the caller ran on the synchronous executor, and that executor stops
    /// at the callee's first `#`/`@`/`wait` — `task automatic v(input int k); w(k); endtask`
    /// did nothing. Every body of this scope is in the arena here, and the classification
    /// right after is the first reader of a target.
    ///
    /// A deferred hierarchical enable has no row yet; `install_deferred_hier_call` writes its
    /// target. `debug_check_call_targets` holds the result at the end of elaboration.
    pub(crate) fn settle_nested_call_targets(&mut self, first_block: u32) {
        for (&block, info) in self.task_calls_func.range(first_block..) {
            if let ir::Terminator::Call { target, .. } = &mut self.func_blocks[block as usize].term
            {
                *target = self.funcs[info.callee as usize].entry;
            }
        }
    }

    /// Each `Terminator::Call` that has a call-table row names its callee's final entry block:
    /// a target copied from `FuncDef.entry` too early fails here.
    #[cfg(debug_assertions)]
    pub(crate) fn debug_check_call_targets(&self) {
        let nested = self
            .task_calls_func
            .iter()
            .map(|(b, info)| (self.func_blocks.get(*b as usize), info));
        let top = self.task_calls_proc.iter().map(|((p, b), info)| {
            let body = self.processes.get(*p as usize).map(|p| &p.body);
            (body.and_then(|body| body.get(*b as usize)), info)
        });
        for (blk, info) in nested.chain(top) {
            if let Some(ir::Terminator::Call { target, .. }) = blk.map(|b| &b.term) {
                let entry = self.funcs[info.callee as usize].entry;
                assert_eq!(
                    *target, entry,
                    "a call of routine {} targets a block that is not its entry",
                    info.callee
                );
            }
        }
    }

    /// Take off what the enclosing body has noted by its own block numbers, before another
    /// body is lowered (a `pkg::f()` in a task's body lowers `f` in the middle of it).
    /// [`Self::file_body`] puts it back.
    pub(crate) fn take_body_rows(&mut self) -> BodyRows {
        BodyRows {
            calls: std::mem::take(&mut self.pending_task_calls),
            marks: std::mem::take(&mut self.rs.pending_calls),
            forks: std::mem::take(&mut self.pending_fork_modes),
            hier_calls: std::mem::take(&mut self.pending_hier_task_calls),
        }
    }

    /// Append a routine's lowered body to the global `func_blocks` arena and file with it
    /// what its lowering noted by LOCAL block number: every key moves by the body's own
    /// base. The ONE way into the arena, for a frame function, a frame task and a class
    /// method alike -- rows left behind belong to the task or process lowered around the
    /// body, whose block of that number is another one.
    ///
    /// The base is read here, after the body's lowering: that may have appended the bodies
    /// of the routines it calls (round-7). `outer` is what `take_body_rows` gave.
    pub(crate) fn file_body(
        &mut self,
        fid: u32,
        body: Vec<ir::BasicBlock>,
        entry: u32,
        outer: BodyRows,
    ) {
        let own = self.take_body_rows();
        self.pending_task_calls = outer.calls;
        self.rs.pending_calls = outer.marks;
        self.pending_fork_modes = outer.forks;
        self.pending_hier_task_calls = outer.hier_calls;
        let base = self.func_blocks.len() as u32;
        for mut blk in body {
            rebase_terminator(&mut blk.term, base);
            self.func_blocks.push(blk);
        }
        self.funcs[fid as usize].entry = base + entry;
        for (block, info) in own.calls {
            self.task_calls_func.insert(base + block, info);
        }
        // ENG-2: the calls' provenance marks. (This body's in-body `@(*)` sites are not
        // recorded: their lowering-time cause is final, `stmt_main.rs`.)
        for (block, m) in own.marks {
            self.rs.func_calls.insert(base + block, m);
        }
        // A body's fork has one mode whichever process runs it: the frame sentinel.
        for (join_bb, mode) in own.forks {
            self.fork_modes
                .insert((FRAME_FORK_KEY, base + join_bb), mode);
        }
        // §4.5.208: …and hand the hierarchical calls to the finish-phase resolver.
        for mut d in own.hier_calls {
            d.call_block += base;
            d.func_block = Some(d.call_block);
            self.deferred_hier_task_calls.push(d);
        }
    }

    /// Lower a frame function's body into the GLOBAL `func_blocks` arena: build a
    /// process-local CFG (reusing `lower_stmt`), append it with every `Goto`/
    /// `Branch` target rebased by `+base`, set `FuncDef.entry`, then validate.
    pub(crate) fn lower_frame_func_body(
        &mut self,
        name: &RtnKey,
        func: &ast::FunctionDef,
        fid: u32,
    ) {
        self.respell.lowered(&func.name, Some(fid));
        // §4.5.426: a frame body is its own `%m` scope (`module.func`, appended by the
        // engine from `func_names`) — no caller block chain leaks into it.
        let saved_block_scope = self.lex.disp_chain_take();
        let saved_root = self.disp_enter_frame_root(name);
        // ENG-2: a body lowered on demand mid-statement does not inherit its caller's
        // provenance mark (`read_set.rs`); its own assertion actions mark themselves.
        let saved_mark = self.enter_unmarked_body();
        self.rtn_unit_depth += 1; // shared by callers of any unit (`time_unit.rs`)
        self.lower_frame_body_inner_lower_frame_func_body(name, func, fid);
        self.rtn_unit_depth -= 1;
        self.rs.cur = saved_mark;
        self.lex.disp_restore_chain(saved_block_scope);
        self.lex.disp_restore_root(saved_root);
    }

    fn lower_frame_body_inner_lower_frame_func_body(
        &mut self,
        name: &RtnKey,
        func: &ast::FunctionDef,
        fid: u32,
    ) {
        // §4.5.250: a FRAME FUNCTION body is validated by `classify_frame_body`, which
        // rejects a whole write to any net outside the frame — and the engine backs that
        // up (exempting a scratch net there panics `frame lvalue net is routed`). So the
        // `$sformatf` hoist, whose temp IS a module net, must not run here: it would
        // replace one honest loud with a different, more confusing one. Frame TASK bodies
        // take a different executor path and are unaffected.
        let saved_ffl = self.frame_fn_lowering;
        self.frame_fn_lowering = true;
        // The span maps are keyed by (span, OWNER); see `cur_frame_owner`.
        let saved_owner = self.cur_frame_owner;
        self.cur_frame_owner = self.func_metas.get(fid as usize).map(|m| m.base_net);
        // A package routine's body resolves its own package first — see
        // `resolve_rtn_key`. Pushed for the whole body, so a nested call inside it
        // inherits the right scope too.
        let pushed_pkg = self.rtn_key_pkg(name);
        if let Some(p) = pushed_pkg.clone() {
            let declared = pkg_body_scope::rtn_declared_names(
                &func.ports,
                &func.body_decls,
                &func.body_enums,
                &func.body,
                Some(&func.name.name),
            );
            self.push_rtn_pkg_scope(p, &func.name.name, decl_scope::RtnKind::Func, declared);
        }

        // return-kw: a frame function's `return [expr]` assigns the func-named return
        // var (base_net + return_slot) and jumps to a single exit block; the body also
        // falls through to it. Mirrors class-method lowering — IR-0 (exit BB + Goto/
        // Return are existing shapes, no schema change). Gated on `body_has_return` so
        // a return-free frame function (plain automatic/recursive) keeps its exact
        // prior block structure (byte-identical golden output).
        let has_ret = body_has_return(&func.body);
        let retvar = {
            let m = self.func_metas[fid as usize];
            m.base_net + m.return_slot
        };
        let saved_ret = self.cur_return.take();
        let outer_rows = self.take_body_rows();
        let saved_frame = std::mem::replace(&mut self.in_frame_body, true);
        let saved_fauto = std::mem::replace(
            &mut self.frame_body_auto,
            self.func_metas[fid as usize].is_automatic,
        );
        let saved_hoist = std::mem::take(&mut self.frame_hoisted_decls);
        let saved_nonh = std::mem::take(&mut self.frame_nonhoistable);
        // v7 P2-C: record `string`-declared formals so a `string` relational compare in
        // the body routes through `StrCmp` (a frame formal is a scoped net, not in
        // `subst`, so `expr_is_string_ast` cannot otherwise see it).
        let fs_base = self.formal_str.fr_depth();
        for p in &func.ports {
            let is_str = matches!(
                self.shape_kind(
                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                    &p.shape_param
                ),
                ast::NetVarKind::String
            );
            self.formal_str.fr_bind(p.name.name.clone(), is_str);
        }
        // A FUNCTION cannot be self-disabled (IEEE / iverilog "cannot disable
        // functions") — pass `false` so `disable <funcname>` falls to the loud
        // reject. A `disable <inner named block>` (break/continue) still lowers
        // via `lower_stmt` either way.
        let (body, entry) = self.with_func_scope(name, |s| {
            // Round-9 PKG2: inject same-package constants (enum labels +
            // localparams) BEFORE the body-local labels so a body-local label
            // can still shadow a same-name package const (innermost body decl
            // wins). Gated on the frame key being `pkg::name` — module frame
            // keys are plain identifiers with no `::`, so ordinary frames inject
            // nothing and stay byte-identical.
            // A `pkg::name` frame key carries the package in the key; an EXPLICIT
            // `import p::f;` gives a bare key instead, and `rtn_pkg` is where that
            // one's package survives. Both must inject, or `import p::f;` leaves
            // `f`'s body unable to read its own package's constants (measured:
            // `undeclared net/variable tb.x.$func$f3.K`).
            let (saved_pkg_p, saved_pkg_m) = match s.rtn_key_pkg(name) {
                Some(pkg) => s.push_pkg_consts_scoped(&pkg, func),
                None => (Vec::new(), Vec::new()),
            };
            // Gap B: body-local enum labels → constants under `$func$<name>` (this
            // scope), visible to the body, restored before the scope closes.
            let saved_labels = s.push_body_enum_labels(&func.body_enums, &func.body);
            let mut b = ProcessBuilder::new();
            // §5.2 Q-WEXTPOS C3: the frame body's floor ; fix F1 (V): the function ITEM's
            // span, never the body's (an implicit body Block starts at its first statement).
            let wext_tok = s.wext_body_enter(func.span);
            // §13.4.4 / §4.5.189: TOP-LEVEL body_decls run at frame entry (once per
            // activation); NESTED block-local inits run at their OWN block entry (the
            // `Block` arm of `lower_stmt`, gated on `in_frame_body`) so a decl-init
            // inside a LOOP re-initializes each iteration (IEEE automatic lifetime,
            // §6.21). Frame-entry emission was a single-entry-only approximation.
            s.emit_frame_static_prologue(&mut b, &func.body_decls, &func.body, &func.ports, fid);
            s.emit_return_start(&mut b, retvar);
            s.emit_frame_local_inits(&mut b, &func.body_decls);
            // The result variable of a call starts at its type's default (Table 6-7),
            // and a static function's frame keeps its slots between calls: an integral
            // 2-state or real result is put back to 0 on every entry, as both oracles
            // do, so a result that is read before it is written (`f += k`) or only
            // written on some paths starts each call alike. A 4-state result keeps its
            // slot as it was. Left out where it could not be seen: the first statement
            // that runs writes the whole result without reading it.
            if !s.func_metas[fid as usize].is_automatic
                && result_restarts(func)
                && !result_written_first(func)
            {
                let w = s.func_metas[fid as usize].ret_width.max(1);
                let zero = s.const_u32_expr(0, w);
                let sid = s.push_stmt(ir::Stmt::BlockingAssign {
                    lhs: whole_net_lvalue(retvar),
                    rhs: zero,
                });
                b.push_stmt_id(sid);
            }
            if has_ret {
                let exit = b.new_block();
                s.cur_return = Some((Some(retvar), exit));
                s.lower_frame_body_stmt(&mut b, &func.body, None);
                b.goto(exit);
                b.start_block(exit);
            } else {
                s.lower_frame_body_stmt(&mut b, &func.body, None);
            }
            let out = b.finish();
            s.wext_body_exit(wext_tok);
            s.put_consts_back(saved_labels);
            // Round-9 PKG2: unwind the injected package consts (meta first, then
            // params — reverse of injection). Empty for module frames.
            for (k, prev) in saved_pkg_m.into_iter().rev() {
                s.put_back_meta(k, prev);
            }
            s.restore_params(saved_pkg_p);
            out
        });
        self.cur_return = saved_ret;
        self.in_frame_body = saved_frame;
        self.frame_body_auto = saved_fauto;
        self.frame_hoisted_decls = saved_hoist;
        self.frame_nonhoistable = saved_nonh;
        self.cur_frame_owner = saved_owner;
        self.formal_str.fr_unwind(fs_base);
        self.file_body(fid, body, entry, outer_rows);
        let m = self.func_metas[fid as usize];
        let entry_bb = self.funcs[fid as usize].entry;
        // §3.b: the body-write route was decided from the AST in `lower_frame_funcs`
        // (it has to be known before any body is lowered). The IR half is the VETO: a
        // net vita minted for itself keeps `classify_frame_body`'s own wording, which
        // says the case is a vita bug.
        let allow_outside_write = self.body_write_func_names.contains(name)
            && self.frame_outside_writes_are_user_nets(entry_bb, m.base_net, m.locals_len);
        // §3.b: …and record the same answer by FuncId, for the one consumer that cannot
        // have the name — `resolve_deferred_hier_call` runs after every instance is off
        // the stack, so `u.fw(3)` arrives with a FuncId and a restored (empty) name set.
        // Keyed on the ROUTED answer (name ∧ veto), not on the name alone: a vetoed
        // function is refused by the `validate_frame_body` call below with
        // `classify_frame_body`'s own wording, which says the case is a vita bug, and a
        // second diagnostic naming the hierarchical call would send its reader to the
        // wrong construct.
        if allow_outside_write {
            self.body_write_fids.insert(fid);
        }
        self.validate_frame_body(
            &scope_out(lexscope::rtn_show(name)),
            entry_bb,
            m.base_net,
            m.locals_len,
            false,
            allow_outside_write,
        );
        if pushed_pkg.is_some() {
            self.pop_rtn_pkg_scope();
        }
        self.frame_fn_lowering = saved_ffl;
    }

    /// B2: lower a frame TASK body into the global `func_blocks` arena — like
    /// `lower_frame_func_body`, but a NESTED task call (`inline_task` divert)
    /// registers into `pending_task_calls` (keyed by the process-LOCAL block),
    /// which `file_body` rebases into `task_calls_func`.
    pub(crate) fn lower_frame_task_body(&mut self, name: &RtnKey, task: &ast::TaskDef, fid: u32) {
        self.respell.lowered(&task.name, Some(fid));
        // §4.5.426: a frame body is its own `%m` scope (`module.func`, appended by the
        // engine from `func_names`) — no caller block chain leaks into it.
        let saved_block_scope = self.lex.disp_chain_take();
        let saved_root = self.disp_enter_frame_root(name);
        let saved_mark = self.enter_unmarked_body(); // ENG-2, as the function twin
        self.rtn_unit_depth += 1; // shared by callers of any unit (`time_unit.rs`)
        self.lower_frame_body_inner_lower_frame_task_body(name, task, fid);
        self.rtn_unit_depth -= 1;
        self.rs.cur = saved_mark;
        self.lex.disp_restore_chain(saved_block_scope);
        self.lex.disp_restore_root(saved_root);
    }

    fn lower_frame_body_inner_lower_frame_task_body(
        &mut self,
        name: &RtnKey,
        task: &ast::TaskDef,
        fid: u32,
    ) {
        // A package task's body resolves in its own package, exactly as a package
        // function's does (`resolve_rtn_key`). This half was missing, so a package
        // task could neither call its own siblings nor read its own package's
        // constants — the same two defects that were fixed for functions.
        let pushed_pkg = self.rtn_key_pkg(name);
        if let Some(pk) = pushed_pkg.clone() {
            let declared = pkg_body_scope::rtn_declared_names(
                &task.ports,
                &task.body_decls,
                &task.body_enums,
                &task.body,
                None,
            );
            self.push_rtn_pkg_scope(pk, &task.name.name, decl_scope::RtnKind::Task, declared);
        }

        let saved_owner = self.cur_frame_owner;
        self.cur_frame_owner = self.func_metas.get(fid as usize).map(|m| m.base_net);
        let saved_ftl = self.frame_task_lowering;
        let outer_rows = self.take_body_rows();
        self.frame_task_lowering = true;
        // v7 P2-C (mirror of lower_frame_func_body): record `string`-declared task
        // formals so a `string` relational compare in the body routes through
        // `StrCmp` (a frame formal is a scoped net, not in `subst`, so
        // `expr_is_string_ast` cannot otherwise see it).
        let fs_base = self.formal_str.fr_depth();
        for p in &task.ports {
            let is_str = matches!(
                self.shape_kind(
                    p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                    &p.shape_param
                ),
                ast::NetVarKind::String
            );
            self.formal_str.fr_bind(p.name.name.clone(), is_str);
        }
        let self_disable = stmt_disables_name(&task.body, name);
        // return-kw (void): a `return;` in a frame task jumps to a single exit block.
        // Gated on `body_has_return` for byte-identical IR when absent.
        let has_ret = body_has_return(&task.body);
        let saved_ret = self.cur_return.take();
        let saved_frame = std::mem::replace(&mut self.in_frame_body, true);
        let saved_fauto = std::mem::replace(
            &mut self.frame_body_auto,
            self.func_metas[fid as usize].is_automatic,
        );
        let saved_hoist = std::mem::take(&mut self.frame_hoisted_decls);
        let fork_locals = match self.frame_body_auto {
            true => fork_locals::started(task),
            false => BTreeSet::new(),
        };
        let saved_fork_locals = std::mem::replace(&mut self.frame_fork_locals, fork_locals);
        let saved_nonh = std::mem::take(&mut self.frame_nonhoistable);
        let (body, entry) = self.with_func_scope(name, |s| {
            // Gap B: body-local enum labels → constants under `$func$<name>` (this
            // scope), mirroring `lower_frame_func_body` — so a task body enum's
            // labels resolve inside the body without leaking to the module.
            // Same-package constants for a package TASK body — the function half has
            // done this since round-9; without it a package task reading its own
            // package's localparam was `undeclared net/variable t.$func$tk.K`.
            let (saved_pkg_p, saved_pkg_m) = match s.rtn_key_pkg(name) {
                Some(pkg) => s.push_pkg_consts_task(&pkg, task),
                None => (Vec::new(), Vec::new()),
            };
            let saved_labels = s.push_body_enum_labels(&task.body_enums, &task.body);
            let mut b = ProcessBuilder::new();
            // §5.2 Q-WEXTPOS C3: the frame body's floor ; fix F1 (V): the task ITEM's span,
            // never the body's.
            let wext_tok = s.wext_body_enter(task.span);
            // §13.4.4 / §4.5.189: TOP-LEVEL body_decls run at frame entry (once per
            // activation). NESTED block-local inits run at their OWN block entry (the
            // `Block` arm of `lower_stmt`, gated on `in_frame_body`) so a decl-init
            // inside a LOOP re-initializes each iteration — the IEEE automatic-lifetime
            // rule (§6.21). Emitting them at frame entry was a single-entry-only
            // approximation that silently ran a loop-body init exactly ONCE (an X that
            // never re-inits ⇒ silent-wrong for `for(..) begin int t = f(k); .. end`).
            s.emit_frame_static_prologue(&mut b, &task.body_decls, &task.body, &task.ports, fid);
            s.emit_frame_local_inits(&mut b, &task.body_decls);
            if has_ret {
                let exit = b.new_block();
                s.cur_return = Some((None, exit));
                s.lower_frame_body_stmt(&mut b, &task.body, self_disable.then_some(name));
                b.goto(exit);
                b.start_block(exit);
            } else {
                s.lower_frame_body_stmt(&mut b, &task.body, self_disable.then_some(name));
            }
            let out = b.finish();
            s.wext_body_exit(wext_tok);
            s.put_consts_back(saved_labels);
            for (k, prev) in saved_pkg_m.into_iter().rev() {
                s.put_back_meta(k, prev);
            }
            s.restore_params(saved_pkg_p);
            out
        });
        self.cur_return = saved_ret;
        self.in_frame_body = saved_frame;
        self.frame_body_auto = saved_fauto;
        self.frame_hoisted_decls = saved_hoist;
        self.frame_fork_locals = saved_fork_locals;
        self.frame_nonhoistable = saved_nonh;
        self.cur_frame_owner = saved_owner;
        self.formal_str.fr_unwind(fs_base);
        if pushed_pkg.is_some() {
            self.pop_rtn_pkg_scope();
        }
        self.frame_task_lowering = saved_ftl;
        // §4.5.208: a task with a hierarchical enable is forced suspendable in both
        // `compute_suspendable_tasks` computes. (In a function's body only a call that is
        // never reached passes `validate_frame_body`.)
        if !self.pending_hier_task_calls.is_empty() {
            self.func_metas[fid as usize].has_hier_call = true;
        }
        self.file_body(fid, body, entry, outer_rows);
        let m = self.func_metas[fid as usize];
        // Round-14 V3/V4: DEFER the frame-TASK reject decision to `resolve_frame_task_rejects`
        // (run after every task is lowered) — a leaf non-suspending task is lifted for the
        // engine's suspendable-frame path, so its reject can only be decided once the full
        // transitive suspendable set is known.
        let unsafe_repeat = self.ast_has_repeat_with_timing(&task.body);
        self.forget_unused_array_locals(task, m.base_net, m.locals_len);
        self.frame_task_pending
            .push((fid, name.clone(), m.base_net, m.locals_len, unsafe_repeat));
    }

    /// B3: lower a frame function/task body, registering a self-disable target
    /// (`disable <name>` = early return) ONLY when the body contains one — then
    /// the name resolves to a convergence exit block all paths flow into. Without
    /// a self-disable the body lowers exactly as before (byte-identical CFG).
    /// Run a frame function/task's body-local declaration initializers (`int x =
    /// 10;`), in declaration order (use-before-init reads the default, per IEEE).
    ///
    /// WHEN they run is the declarator's EFFECTIVE lifetime, not "am I in a frame
    /// body". An AUTOMATIC declarator (the subroutine is `automatic`, or the
    /// declaration carries its own `automatic`) initializes on every activation —
    /// and, for a declarator inside a nested block, on every block entry (§6.21,
    /// §4.5.189). A STATIC declarator initializes ONCE, before time 0: measured on
    /// iverilog 13 and verilator, `function int f; int c = 100; c = c + 1; f = c;`
    /// called twice returns `101 102`, and a static task's loop-body `int z = 100;`
    /// over two calls of three iterations prints `100 101 102 103 104 105`.
    /// The storage already retains (`frame_slot_auto` keeps a static slot in the
    /// persistent slab); only the emission point was per-activation.
    ///
    /// A static declarator's initializer is hoisted to `emit_frame_static_prologue`
    /// — a once-only guarded region at the top of the body — and skipped here, ONLY
    /// when `frame_static_init_t0_safe` admits it. An initializer that reads outside
    /// the frame keeps the per-activation emission, because the oracles SPLIT on that
    /// ordering: for `int n; initial n = 9; task t; int c = n;`, iverilog prints
    /// `c=0` (the static init precedes the `initial`) and verilator prints `c=9`.
    pub(crate) fn emit_frame_local_inits(
        &mut self,
        b: &mut ProcessBuilder,
        body_decls: &[ast::NetVarDecl],
    ) {
        for d in body_decls {
            for decl in &d.names {
                // T1-7: a FIXED frame-local string array is a heap handle with no length
                // of its own, so it is PRE-SIZED here, at frame entry — the module-scope
                // twin gets its `new[n]` from the t0 var-init flush, which a frame local
                // never reaches. Emitted before the initializer below so a decl with both
                // sizes first. `lowering_decl_init` exempts it from the `new[]`-on-fixed
                // reject the same way the module-scope pre-size is exempted.
                if let Some(n) = self
                    .lookup_net_scoped(&crate::lexscope::Use::of(&decl.name))
                    .and_then(|net| self.fixed_string_dyn_geom(net))
                    .map(|g| g.elem_count())
                {
                    let span = decl.name.span;
                    let pre = ast::Stmt::Blocking {
                        lhs: ast::Lvalue::Ident(ast::HierPath {
                            segments: vec![decl.name.clone()],
                            span,
                        }),
                        delay: None,
                        event: None,
                        rhs: ast::Expr {
                            kind: ast::ExprKind::New {
                                size: Box::new(ast::Expr {
                                    kind: ast::ExprKind::IntLit {
                                        kind: ast::IntLitKind::Decimal,
                                        raw: n.to_string(),
                                        origin: LitOrigin::Elab,
                                    },
                                    span,
                                }),
                                src: None,
                            },
                            span,
                        },
                        span,
                    };
                    let saved = self.lowering_decl_init;
                    self.lowering_decl_init = true;
                    self.lower_stmt(b, &pre);
                    self.lowering_decl_init = saved;
                }
                let Some(init) = &decl.init else { continue };
                // §6.21/§13.4.1: a STATIC declarator's initializer runs ONCE, before
                // time 0 — route it to the deferred t0 list under this frame's prefix.
                // `d.lifetime` is the per-declaration override; `frame_body_auto` the
                // subroutine default. An AUTOMATIC declarator falls through to the
                // per-activation emission below, byte-identical to before.
                // MEMBERSHIP, never a second evaluation of the admission predicate: skip
                // exactly the declarators `emit_frame_static_prologue` emitted. Anything it
                // declined — for any reason, under any prefix — is emitted here.
                if self.frame_hoisted_decls.contains(&decl.name.span.lo) {
                    continue;
                }
                let stmt = ast::Stmt::Blocking {
                    lhs: ast::Lvalue::Ident(ast::HierPath {
                        segments: vec![decl.name.clone()],
                        span: decl.name.span,
                    }),
                    delay: None,
                    event: None,
                    rhs: init.clone(),
                    span: decl.span,
                };
                // R16-X1: this IS a declaration initializer, so it carries the same
                // exemption the module-scope t0 var-init flush gives its own
                // (`var_init.rs`). Without it a frame-local `string f[3] = '{…}` was
                // rejected by the `new[]`-on-fixed guard — the `'{…}` expansion emits
                // `f = new[3]` to establish the fixed length, and the guard read that
                // synthesized allocation as a user resize.
                //
                // A user-written `new[…]` initializer is excluded BY MEASUREMENT, not by
                // assumption: exempting it too made `string f[3] = new[5];` inside a task
                // print an empty element at exit 0, where 6b6b8ef rejected it loudly (and
                // iverilog aborts on it). The module-scope declaration gate that catches
                // that shape does not cover the frame path, so the discriminator has to
                // live here. Only an allocation the LOWERING synthesizes — never one the
                // user wrote — earns the exemption.
                let user_alloc = matches!(init.kind, ast::ExprKind::New { .. });
                let saved = self.lowering_decl_init;
                self.lowering_decl_init = !user_alloc;
                self.lower_stmt(b, &stmt);
                self.lowering_decl_init = saved;
            }
        }
    }

    /// r18 (family D): emit ONLY the per-entry automatic-with-init block-locals' initializers
    /// at BLOCK ENTRY, for a MODULE-process block (`compute_per_entry_block_locals` recorded
    /// them under `block_lo` = the block's `span.lo`). A STATIC block-local keeps its
    /// once-at-t0 init (via the synthesized var-init `initial`) and is NOT emitted here — so
    /// only the automatic locals re-initialize on each block entry (§6.21). A block with no
    /// per-entry locals (the common case) is a no-op. The frame path uses
    /// `emit_frame_local_inits` (all locals) instead.
    pub(crate) fn emit_per_entry_block_inits(
        &mut self,
        b: &mut ProcessBuilder,
        body_decls: &[ast::NetVarDecl],
        block_lo: u32,
    ) {
        if !self.per_entry_block_locals.fr_is_block(block_lo) {
            return;
        }
        for d in body_decls {
            for decl in &d.names {
                if !self
                    .per_entry_block_locals
                    .fr_block_has(block_lo, &decl.name.name)
                {
                    continue;
                }
                let Some(init) = &decl.init else { continue };
                // BL2/BL3 (round-19): a DYNAMIC-STORAGE per-entry local re-inits via its
                // decl-init EXPANSION — a raw whole-handle `x = '{…}'` assign is loud ("no
                // whole-value surface"). Resolve the handle; a `'{…}`/`{…}` pattern init
                // becomes `d = new[N]; d[i] = e;` (dyn array — `new[N]` self-resets) or a
                // `q.push_back(e)` sequence (queue — CLEARED first, since push_back appends).
                // A plain SCALAR per-entry local (family D — `dyn_handle` is None) falls
                // through to the raw `x = init` blocking below, unchanged.
                if let Some((_, kind)) =
                    self.dyn_handle(&crate::lexscope::Use::of(&decl.name), decl.name.span)
                {
                    if let Some(elems) = dyn_pattern_elems(init) {
                        if kind == ir::NetKind::Queue {
                            // Reset the queue before re-pushing so a loop / repeated block
                            // entry does not accumulate (a dyn array's `new[N]` needs no clear).
                            let clear = ast::Stmt::UserTaskCall {
                                name: ast::HierPath {
                                    segments: vec![
                                        decl.name.clone(),
                                        ast::Ident {
                                            id: hdl_ast::UseId::FORGED,
                                            name: "delete".to_string(),
                                            span: decl.name.span,
                                        },
                                    ],
                                    span: decl.name.span,
                                },
                                args: vec![],
                                span: decl.span,
                            };
                            self.lower_stmt(b, &clear);
                        }
                        // R16 §3.3: a FIXED string array is dyn-BACKED, so its re-init
                        // runs through this same expansion and its `d = new[N]` is the
                        // length the declaration already fixed — not a user resize.
                        // Marked as a declaration initializer for exactly the reason the
                        // module-scope t0 flush marks its own.
                        let stmts = self.dyn_decl_init_stmts(&decl.name, kind, elems);
                        let saved = self.lowering_decl_init;
                        self.lowering_decl_init = true;
                        for st in &stmts {
                            self.lower_stmt(b, st);
                        }
                        self.lowering_decl_init = saved;
                        continue;
                    }
                }
                let stmt = ast::Stmt::Blocking {
                    lhs: ast::Lvalue::Ident(ast::HierPath {
                        segments: vec![decl.name.clone()],
                        span: decl.name.span,
                    }),
                    delay: None,
                    event: None,
                    rhs: init.clone(),
                    span: decl.span,
                };
                self.lower_stmt(b, &stmt);
            }
        }
    }

    pub(crate) fn lower_frame_body_stmt(
        &mut self,
        b: &mut ProcessBuilder,
        body: &ast::Stmt,
        self_disable: Option<&RtnKey>,
    ) {
        // §5.2 Q-WEXTPOS C3: the body's own text is located again under a mask (`wext.rs`).
        self.wext_located(|s| {
            let Some(name) = self_disable else {
                s.lower_parsed(b, body);
                return;
            };
            // A `disable <name>` (and every normal exit) jumps to this block, which
            // Returns — the single-frame unwind. `disable_fork_floor` is already 0 at
            // step 6.5 (no fork/process context), so the name is visible to the lookup.
            let exit = b.new_block();
            s.disable_stack
                .push((DisableLabel::Key(name.clone()), exit));
            s.lower_parsed(b, body);
            b.goto(exit);
            b.start_block(exit);
            s.disable_stack.pop();
        });
    }
}

/// Does `e` name `name` as a variable? A call of that name is no read of it.
fn expr_names(e: &ast::Expr, name: &str) -> bool {
    let mut hit = false;
    e.for_each_name_leaf(|pos, leaf| {
        if matches!(pos, hdl_ast::walk::IdentPos::ExprKindCallName) {
            return;
        }
        hit |= match leaf {
            hdl_ast::walk::NameLeaf::Ident(i) => i.name == name,
            hdl_ast::walk::NameLeaf::Path(p) => p.segments.first().is_some_and(|g| g.name == name),
            hdl_ast::walk::NameLeaf::Absent => false,
        };
    });
    e.for_each_child(|_, c| hit |= expr_names(c, name));
    hit
}

/// The first statement of the body that runs assigns the whole result (`f = ..;` or
/// `return ..;`) without naming it on the right, not under an `if`, `case` or loop;
/// only declarations whose initializers do not name it come before. A reset of the
/// result before such a body changes nothing.
fn result_written_first(func: &ast::FunctionDef) -> bool {
    let name = func.name.name.as_str();
    let clean = |ds: &[ast::NetVarDecl]| {
        ds.iter().all(|d| {
            d.names
                .iter()
                .all(|n| n.init.as_ref().is_none_or(|e| !expr_names(e, name)))
        })
    };
    if !clean(&func.body_decls) {
        return false;
    }
    let mut st: &ast::Stmt = &func.body;
    loop {
        match st {
            ast::Stmt::Block { decls, stmts, .. } => {
                if !clean(decls) {
                    return false;
                }
                match stmts.first() {
                    Some(first) => st = first,
                    None => return false,
                }
            }
            ast::Stmt::Blocking {
                lhs: ast::Lvalue::Ident(p),
                delay: None,
                event: None,
                rhs,
                ..
            } => {
                return matches!(p.segments.as_slice(), [g] if g.name == name)
                    && !expr_names(rhs, name);
            }
            ast::Stmt::Return { value: Some(e), .. } => return !expr_names(e, name),
            _ => return false,
        }
    }
}

/// R10-77: the outermost nested blocks of `s` that declare `name` again, and how many formals
/// of that name the named arguments of the task-call statements outside them spell.
fn redeclaring_blocks<'a>(
    s: &'a ast::Stmt,
    name: &str,
    top: bool,
    kids: &mut Vec<&'a ast::Stmt>,
    formals: &mut usize,
) {
    if let ast::Stmt::Block { decls, .. } | ast::Stmt::Fork { decls, .. } = s {
        if !top
            && decls
                .iter()
                .flat_map(|d| &d.names)
                .any(|n| n.name.name == name)
        {
            return kids.push(s);
        }
    }
    if let ast::Stmt::UserTaskCall { args, .. } = s {
        let named = |a: &&ast::Expr| matches!(&a.kind, ast::ExprKind::NamedArg { formal, .. } if formal.name == name);
        *formals += args.iter().filter(named).count();
    }
    block_local::for_each_nested_stmt(s, |c, _| redeclaring_blocks(c, name, false, kids, formals));
}
