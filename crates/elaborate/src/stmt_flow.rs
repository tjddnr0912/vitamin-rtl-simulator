//! statement control flow — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;
use sim_ir::pretag::PreTag;

/// The lvalue a statement writes, when it has one. Exhaustive on purpose (no
/// `_` arm): V33-8 uses it to decide whether an out-of-range WRITE report can
/// name a source line, and a new `Stmt` variant that carries an lvalue must not
/// fall silently into "no location".
pub(crate) fn stmt_lvalue(s: &ir::Stmt) -> Option<&ir::Lvalue> {
    match s {
        ir::Stmt::BlockingAssign { lhs, .. }
        | ir::Stmt::NonblockingAssign { lhs, .. }
        | ir::Stmt::Force { lhs, .. }
        | ir::Stmt::Release { lhs } => Some(lhs),
        ir::Stmt::SysTask { .. } | ir::Stmt::Disable { .. } => None,
    }
}

// ════════════════════════════════════════════════════════════════════
//  v2 — procedural-block lowering (ProceduralBlock → ir::Process)
// ════════════════════════════════════════════════════════════════════
//
// BLOCK-INDEX SPACE (the load-bearing decision):
//   `ir::Process.body: Vec<BasicBlock>` is INLINE per-process. Every Terminator
//   target (`Goto.target`, `Branch.then_bb`/`else_bb`, `Delay.resume`,
//   `Wait.resume`, …) and `Process.entry` is an index INTO THAT process's own
//   `body` Vec — process-LOCAL, 0-based, reset per process. `SimIr.blocks`
//   (the top-level arena) is NOT referenced by `Process`; v2 leaves it empty
//   (it is reserved for func/task bodies, deferred). `BlockId` below is a
//   newtype over that process-local index so it can never be confused with a
//   StmtId/ExprId/NetId (all bare u32 elsewhere).
//
//   `BasicBlock.stmts: Vec<u32>` hold indices into the GLOBAL `self.stmts`
//   arena (shared across processes), appended via `push_stmt`.

/// How the signs of one `case` comparison are read (§12.5, §11.8.1).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CaseSigns {
    /// The type of an operand is not known here (a name that a later pass resolves can be
    /// signed, unsigned, a real or a string), or an operand is still real here.
    /// Every step reads the comparison as it was read before a call, a method, an element, an
    /// array reduction and `$` had a type (`case_late`): one known operand settles nothing.
    AsBefore,
    /// Every type is known and one operand is unsigned, so the comparison is unsigned.
    Unsigned,
    /// Every operand is signed.
    Signed,
}

impl Elaborator<'_> {
    /// Append a process AND its time multiplier in lockstep (invariant:
    /// `proc_multipliers.len() == processes.len()`). The engine reads the table from
    /// `SimOpts.proc_multipliers` to scale `$time`/`$realtime` per calling module.
    pub(crate) fn push_process(&mut self, p: ir::Process) {
        // Full-width u64: a `10us/1ps`-class ratio (diff ≥ 10) used to SATURATE at
        // u32::MAX = a non-power-of-10 M → wrong `$time` scaling and a wrong `%t`
        // decade (soundness review Q6). The staged trailer stays wire-compatible
        // (postcard varint encodes the same bytes for values < 2^32).
        self.proc_multipliers.push(self.cur_time_mult);
        self.proc_prec_mults.push(self.cur_prec_mult);
        // `%m` scope: the instance path of the module being lowered ("tb.u1");
        // an empty prefix (single top) renders as the top module's own name —
        // but cur_prefix is ALWAYS the instance path incl. the top ("m" / "m.u1").
        self.proc_scopes.push(self.disp_here());
        // §4.5.440: the instance alone (a generate scope is not an instance) — what a
        // class method's `%m` is prefixed with, in the same lockstep.
        self.proc_inst_scopes.push(self.disp_inst_top());
        // R14: the profile identity, in the SAME lockstep. Every producer today
        // parks one — `lower_proc_block` for a user block, `lower_synth_proc`
        // for a body vita synthesized — so the `synth` default is a FAIL-SAFE,
        // not a case: it exists so a future append site that forgets to label
        // itself produces a visibly-unlabelled row instead of inheriting some
        // other body's `file:line`.
        let ident = self
            .pending_proc_ident
            .take()
            .unwrap_or_else(|| ProcIdentRow {
                kind: "synth",
                scope: self.lex.cur_shown(),
                ..ProcIdentRow::default()
            });
        self.proc_idents.push(ident);
        self.processes.push(p);
        debug_assert_eq!(
            self.proc_idents.len(),
            self.processes.len(),
            "R14 proc_idents must stay lockstep with processes"
        );
    }

    /// §16.4: after a deferred assertion's arms are lowered, keep in `defer_acts`
    /// only the actions a pending report can carry — a print (the `$display` /
    /// `$write` families, `$strobe`, a severity task), a file print (`$fdisplay`,
    /// `$fwrite`, `$fstrobe`: descriptor and text read at reach) and `$finish` /
    /// `$stop` (a control at maturation). Every other system task — a queue or
    /// array method, `$sformat`, `$readmem*`, `$cast`, `new[]`, `$monitor`, the
    /// no-op `Display` of a side table — runs when reached, as a user task call
    /// does: a report would print its arguments and drop its effect.
    /// Returns how many captured actions were dropped (they run when reached).
    pub(crate) fn prune_deferred_actions(&mut self, marker: u32) -> usize {
        let drop: Vec<u32> = self
            .defer_acts
            .iter()
            .filter(|&(_, &(m, _))| m == marker)
            .map(|(&sid, _)| sid)
            .filter(|&sid| !self.is_reportable_action(sid))
            .collect();
        for sid in &drop {
            self.defer_acts.remove(sid);
        }
        drop.len()
    }

    /// W3056, once per design: part of a deferred assertion's action runs when
    /// reached instead of when the report matures.
    pub(crate) fn warn_deferred_inline(&mut self) {
        if !self.defer_inline_warned {
            self.defer_inline_warned = true;
            self.warn(
                "a deferred assertion's action holds a statement other than a print, \
                 a file print, $finish or $stop; it executes inline \
                 (evaluate-when-reached), not deferred",
            );
        }
    }

    fn is_reportable_action(&self, sid: u32) -> bool {
        let Some(ir::Stmt::SysTask { which, .. }) = self.stmts.get(sid as usize) else {
            return false;
        };
        match which {
            ir::SysTaskId::Display => {
                !(self.assert_ctl.contains_key(&sid)
                    || self.handle_copy_stmts.contains_key(&sid)
                    || self.queue_slice_stmts.contains(&sid)
                    || self.timeformat_stmts.contains(&sid)
                    || self.stage_stmts.contains(&sid))
            }
            ir::SysTaskId::Write
            | ir::SysTaskId::Strobe
            | ir::SysTaskId::Fdisplay
            | ir::SysTaskId::Fwrite
            | ir::SysTaskId::Finish
            | ir::SysTaskId::Stop => true,
            _ => false,
        }
    }

    /// THE deterministic stmt append point (mirror of [`Self::push_expr`]).
    #[inline]
    pub(crate) fn push_stmt(&mut self, s: ir::Stmt) -> u32 {
        // §16.4: while lowering a deferred assert's pass/fail arm, every SysTask
        // emitted (the $error/$display/$fatal/… action — any lowering path) is
        // recorded as a deferred ACTION so the engine enqueues it under the
        // assertion's marker instead of firing it inline. Path-independent: both
        // `lower_severity_task` and the plain `$display` path funnel through here.
        if let Some((marker, region)) = self.cur_defer {
            if matches!(s, ir::Stmt::SysTask { .. }) {
                let id = self.stmts.len() as u32;
                self.defer_acts.insert(id, (marker, region));
            }
        }
        let id = self.stmts.len() as u32;
        // §4.5.426: a system task inside named blocks renders `%m` with the label chain.
        if !self.lex.disp_chain_is_empty() && matches!(s, ir::Stmt::SysTask { .. }) {
            self.stmt_scopes.insert(id, self.disp_chain_abs());
        }
        if let (ir::Stmt::SysTask { .. }, Some((mult, _))) = (&s, self.carried_unit()) {
            self.stmt_units.insert(id, mult); // its `%t` (`time_unit.rs`)
        }
        // V33-8: does a runtime diagnostic want to point AT this statement?
        // Three producers, one recorder (`record_stmt_loc`):
        //  - an array-word READ lowered since the last push  (`push_expr` latch)
        //  - an array-word WRITE in this statement's lvalue   (below)
        //  - `$readmem*` / `$writemem*`, and `$finish`/`$stop`  (below)
        // `$fread`'s W4023 twin rides the READ latch: its memory argument is a
        // whole-array `Signal { word: None }`, but the destination lvalue it
        // writes through is built with `word: Some(_)`, so the write arm catches
        // it. (Measured: `$fread` into a memory records a row.)
        let wants = std::mem::take(&mut self.stmt_wants_loc)
            || matches!(
                &s,
                ir::Stmt::SysTask {
                    which: ir::SysTaskId::ReadmemB
                        | ir::SysTaskId::ReadmemH
                        | ir::SysTaskId::WritememB
                        | ir::SysTaskId::WritememH
                        // §3 ⑧: a fourth producer. `$finish`/`$stop` inside a
                        // subroutine body is admitted for its shape and refused
                        // by `SimState::frame_end_is_loud` only if REACHED, and
                        // a fatal that cannot say WHICH `$finish` it hit is the
                        // hardest kind to act on — the motivating one sits in a
                        // library function instantiated eighty times.
                        | ir::SysTaskId::Finish
                        | ir::SysTaskId::Stop,
                    ..
                }
            )
            || stmt_lvalue(&s).is_some_and(|lv| {
                lv.chunks.iter().any(|c| {
                    c.word.is_some()
                        && self
                            .nets
                            .get(c.net as usize)
                            .is_some_and(|nv| nv.array_len > 1)
                })
            });
        // R-SITE (`read_set.rs`): after lowering an append is legal only inside a site.
        debug_assert!(
            self.rs_append_ok(),
            "R-SITE: statement appended outside a site in phase {:?}: {:?}",
            self.rs.phase,
            s
        );
        if !self.rs.cur.is_empty() {
            self.rs.stmts.insert(id, self.rs.cur); // ENG-2 provenance (`read_set.rs`)
        }
        self.stmts.push(s);
        if wants {
            self.record_stmt_loc(id);
        }
        id
    }

    /// Synthesize a private capture temp for an intra-assignment delay site
    /// (`$ia_tmp$<n>` — `$` keeps it collision-proof against user identifiers).
    pub(crate) fn fresh_ia_tmp(&mut self, width: u32) -> u32 {
        let name = format!("$ia_tmp${}", self.nets.len());
        let nv = ia_tmp_net(width);
        self.add_net(&name, nv);
        (self.nets.len() - 1) as u32
    }

    /// [§12.5] The case-scrutinee capture temp: `fresh_ia_tmp` with a SIGNEDNESS.
    ///
    /// It shares the `$ia_tmp$` sigil deliberately rather than minting a second
    /// one. That prefix is what the VCD/FST writer filters on
    /// (`queues_io.rs`'s `starts_with("$ia_tmp$")`), and §4.5.374 already paid
    /// once for a new sigil slipping past that filter and changing the waveform
    /// of a feature that was otherwise working. One sigil, one filter.
    ///
    /// ⚠️ The signedness is the part `fresh_ia_tmp` cannot supply and the part
    /// that would be silent if it were wrong. `CaseEq` sizes each (scrutinee,
    /// label) pair by `signed(l) && signed(r)`, so capturing a SIGNED scrutinee
    /// into an unsigned temp makes every pair unsigned — which is the collective
    /// rule this function's caller spent a whole paragraph getting right, applied
    /// in the one place it does not belong. `case (s) -1: ; ` with signed
    /// `s = 4'hF` would take the other arm.
    ///
    /// `NetKind::Reg` (4-state) is likewise load-bearing: casez/casex match on
    /// the scrutinee's OWN x/z bits, and a 2-state capture would coerce them to 0
    /// before the first test ran.
    ///
    /// A string is captured in a `NetKind::String` net, which holds the text.
    pub(crate) fn fresh_case_tmp(&mut self, kind: ir::NetKind, width: u32, signed: bool) -> u32 {
        let name = format!("$ia_tmp${}", self.nets.len());
        let nv = ir::NetVar {
            kind,
            width,
            msb: width.saturating_sub(1),
            lsb: 0,
            signed,
            array_len: 1,
            dir: ir::PortDir::Internal,
            init: default_init(ast::NetVarKind::Reg, width),
        };
        self.add_net(&name, nv);
        (self.nets.len() - 1) as u32
    }

    /// A2: synthesize ONE step of a fixed-size-array `foreach` walk. The parser
    /// desugar emits `__st = arr.first/next(__foreach_i)` uniformly; a static array
    /// has no `.first/.next`, so walk a plain index over the FIRST dim `[lo, lo+size)`:
    ///   first → `__i = lo; __st = 1;`   (a fixed array always has ≥1 element)
    ///   next  → `__i = __i + 1; __st = (__i <= hi) ? 1 : -1;`
    /// The caller's `while (__st == 1)` then visits every element exactly once. The
    /// index variable carries the DECLARED index value (`a[2:5]` walks 2..5), so the
    /// body's `a[i]` selects the right element. Returns true (statement consumed).
    pub(crate) fn lower_fixed_foreach_step(
        &mut self,
        b: &mut ProcessBuilder,
        st_lhs: &ast::Lvalue,
        arr_net: u32,
        method: &str,
        key_arg: &ast::Expr,
        dim: u32,
    ) -> bool {
        let key_net = match &key_arg.kind {
            ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                self.lookup_net_scoped(&crate::lexscope::Use::of(&p.segments[0]))
            }
            _ => None,
        };
        let Some(knet) = key_net else {
            return false; // not a plain index — let the normal path diagnose
        };
        // `dim` is the 1-indexed unpacked dimension this index walks (a multi-dim
        // `foreach (a[i,j])` tags each index with its dimension). A reference past
        // the array's actual unpacked dimensions is loud (e.g. `a[i,j]` on a 1-D
        // array), matching iverilog's reject.
        //
        // IEEE 1800 §12.7.3: `foreach` traverses the declared bounds left-to-right.
        // A descending range (`a[hi:lo]`) walks hi DOWN to lo; ascending walks lo up
        // to hi. All walk arithmetic is SIGNED (the index is `integer`) so a descending
        // walk's transient `lo-1` (e.g. -1 when lo=0) terminates instead of wrapping.
        //
        // T1: a ROUTED fixed string array carries its geometry in `fixed_string_dyn`
        // instead of `array_dims`/`array_dim_desc` — it is a `DynArray` handle, so the
        // flat-word-store descriptors do not describe it. Asked FIRST, and the two
        // sources are disjoint by construction (a net is a routed string array or a
        // static array, never both), so this cannot change what any existing array walks.
        let (lo, size, desc) = match self.routed_foreach_dim(arr_net, dim) {
            Some(g) => g,
            None => {
                let extents = self.net_dim_extents(arr_net);
                match extents.get((dim - 1) as usize) {
                    Some(&(lo, size)) => (
                        lo,
                        size,
                        self.array_dim_desc
                            .get(&arr_net)
                            .and_then(|v| v.get((dim - 1) as usize).copied())
                            .unwrap_or(false),
                    ),
                    None => {
                        self.error(
                            MsgCode::ElabUnsupported,
                            "a foreach index dimension exceeds the array's unpacked dimensions",
                        );
                        return true;
                    }
                }
            }
        };
        // `lo` is the DECLARED minimum and may be negative (`int a[-1:1]`); the walk
        // already runs on signed 32-bit constants (`const_s32_expr`), so the bounds only
        // have to arrive intact. Saturating conversion keeps a pathological declaration
        // from wrapping into a bogus range.
        let hi = lo.saturating_add(i64::from(size.saturating_sub(1)));
        let clamp_i32 = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        let (lo_i, hi_i) = (clamp_i32(lo), clamp_i32(hi));
        let st_lv = self.lower_lvalue(st_lhs);
        self.check_lvalue_kind(&st_lv, true);
        if method == "first" {
            let start = self.const_s32_expr(if desc { hi_i } else { lo_i });
            let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: whole_net_lvalue(knet),
                rhs: start,
            });
            b.push_stmt_id(sid);
            let one = self.const_s32_expr(1);
            let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: st_lv,
                rhs: one,
            });
            b.push_stmt_id(sid);
        } else {
            // next: __i = __i ± 1 (sub when descending, add when ascending)
            let cur = self.push_expr(ir::Expr::Signal {
                net: knet,
                word: None,
            });
            let one = self.const_s32_expr(1);
            let step = self.push_expr(ir::Expr::Binary {
                op: if desc { ir::BinOp::Sub } else { ir::BinOp::Add },
                lhs: cur,
                rhs: one,
            });
            let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: whole_net_lvalue(knet),
                rhs: step,
            });
            b.push_stmt_id(sid);
            // __st = (descending ? __i >= lo : __i <= hi) ? 1 : -1
            let cur2 = self.push_expr(ir::Expr::Signal {
                net: knet,
                word: None,
            });
            let bound = self.const_s32_expr(if desc { lo_i } else { hi_i });
            let cmp = self.push_expr(ir::Expr::Binary {
                op: if desc { ir::BinOp::Ge } else { ir::BinOp::Le },
                lhs: cur2,
                rhs: bound,
            });
            let one = self.const_s32_expr(1);
            let neg1 = self.const_s32_expr(-1);
            let tern = self.push_expr(ir::Expr::Ternary {
                cond: cmp,
                then_e: one,
                else_e: neg1,
            });
            let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: st_lv,
                rhs: tern,
            });
            b.push_stmt_id(sid);
        }
        true
    }

    pub(crate) fn lower_proc_block(
        &mut self,
        p: &ast::ProceduralBlock,
        user_written: bool,
    ) -> ir::Process {
        // G7: desugar a single-term `iff` event guard into a body `if` (the IR
        // sensitivity carries no guard). Shadow `p` with the rewritten block; the rest
        // of the function is unchanged.
        let desugared = self.desugar_event_iff(p);
        let p = desugared.as_ref().unwrap_or(p);
        // The ProcId this process WILL occupy when the caller pushes it. Stable for
        // the whole body lowering (lower_proc_block is non-reentrant: it fully
        // builds one Process and returns BEFORE processes.push). Any fork mode
        // recorded below is keyed by this id; the caller debug_asserts the match.
        self.cur_proc = self.processes.len() as u32;
        // R14: park THIS block's identity for `push_process` (the caller pushes
        // immediately after we return). Anchored on the block's OWN span, not
        // `cur_span` — during module elaboration that is the module header.
        //
        // ⚠️ THE PARK IS ONLY SOUND BECAUSE EVERY CALLER PUSHES IMMEDIATELY.
        // A caller that lowered two bodies before pushing either would give the
        // FIRST push the SECOND body's identity — a wrong `file:line` at exit 0,
        // which is precisely the misdirection this feature exists to prevent.
        // The assert is what keeps that a checked fact rather than a convention:
        // every append site is `lower…(); push_process(…)` today, and the whole
        // suite runs in debug.
        debug_assert!(
            self.pending_proc_ident.is_none(),
            "R14: a lowered body was never pushed — its identity would be \
             mis-attached to the next process"
        );
        let (file, line, col) = self.span_file_line_col(p.span);
        self.pending_proc_ident = Some(ProcIdentRow {
            kind: match p.kind {
                ast::ProcKind::Initial => "initial",
                ast::ProcKind::Always => "always",
                ast::ProcKind::AlwaysFf => "always_ff",
                ast::ProcKind::AlwaysComb => "always_comb",
                ast::ProcKind::AlwaysLatch => "always_latch",
                ast::ProcKind::Final => "final",
            },
            file,
            line,
            col,
            scope: self.lex.cur_shown(),
        });
        // Reset the nesting guard at every top-level body entry (a process body is
        // never lowered while already inside a fork child of another process).
        self.in_fork = false;
        self.enter_runner(p.span.lo);

        // P2-E `final`: zero-time one-shot — ANY timing control in the body
        // (#/@/wait, anywhere, fork branches included) is illegal (§9.2.3).
        if matches!(p.kind, ast::ProcKind::Final) {
            if stmt_has_timing(&p.body) {
                self.error(
                    MsgCode::ElabUnsupported,
                    "a final block executes in zero time — timing controls \
                     (#/@/wait) are illegal inside it (IEEE §9.2.3)",
                );
            }
            self.final_procs.insert(self.cur_proc);
        }

        // §9.2.2.4 `always_ff`: one and only one event control (the header plus the
        // body's `@(…)` statements) and no blocking timing control (`ff_timing.rs`).
        if matches!(p.kind, ast::ProcKind::AlwaysFf) {
            self.check_always_ff_timing(p);
        }

        // §9.2.2.4 (`ff_timing.rs`): a header-less `always_ff` whose one event control
        // is in its body, and `always_ff @*`, lower through the `always` lane spelled
        // the same way. `lane` is `p.kind` for every other block.
        let lane = always_ff_lane(p);

        // M-C: a bare `always` with NO header @(...) re-arms via its own in-body
        // timing (`always #5 clk=~clk;`). Detect that and wrap the body in an
        // implicit forever so control loops back to the in-body delay/event.
        let bare_always_self_timed =
            matches!(lane, ast::ProcKind::Always) && p.sensitivity.is_none();

        // `const_level_header.rs`: a header level list naming a constant also runs at t0.
        let sensitivity = self.proc_sensitivity(p, lane, user_written, desugared.is_some());
        let mut b = ProcessBuilder::new(); // entry block #0 open

        // §5.2 Q-WEXTPOS C3: the process root's floor ; the mask depth is KEPT (a
        // synthesized body is lowered under `lower_synth_proc`'s mask, `wext.rs`). Fix F1
        // (V): the process ITEM's span, never the body's.
        let wext_tok = self.wext_body_enter_keep(p.span);
        if bare_always_self_timed && stmt_has_timing(&p.body) {
            // Implicit `forever { body }` so the process re-arms on its own #/@.
            self.lower_forever(&mut b, &p.body);
        } else if desugared.is_some() {
            // §5.2 Q-WEXTPOS fix S: the `iff` desugar's `if (guard) <body>` is a node vita
            // built around the parsed body: the one `lower_shell` call (`wext.rs`), so the
            // shell records no interval and the body records its own.
            self.lower_shell(&mut b, &p.body);
        } else {
            self.lower_parsed(&mut b, &p.body); // recursive body lowering
        }
        let (body, entry) = b.finish(); // seals trailing block with Return
        self.wext_body_exit(wext_tok);

        // Implicit-sensitivity inference for `@*` / `always_comb` / `always_latch`:
        // lower_sensitivity leaves these `Comb`/`Latch` with EMPTY edges. Infer the
        // read-set (every net read on a RHS / branch condition in the lowered body)
        // and record it as level-sensitive edges so the engine re-fires the block
        // when any input changes. EXCLUDES a bare self-timed `always` (re-arms via
        // its own in-body #/@, no data read-set).
        let is_comb_inferred =
            matches!(lane, ast::ProcKind::AlwaysComb | ast::ProcKind::AlwaysLatch)
                || matches!(
                    (lane, p.sensitivity.as_ref()),
                    (ast::ProcKind::Always, Some(ast::Sensitivity::Star))
                );
        if is_comb_inferred && sensitivity.edges.is_empty() {
            // Record this ProcId: its read set is built once, after the last post-lowering
            // builder (R-SETTLE, `recompute_comb_sensitivity_after_hier`), never here — a
            // set built now would fold placeholders the resolve passes have not decided.
            // A bare self-timed `always` is NOT is_comb_inferred, so its intentionally-empty
            // sensitivity is never touched — clocks safe.
            self.comb_inferred_procs.push(self.cur_proc);
        }

        ir::Process {
            sensitivity,
            body,
            entry,
            suspend: fresh_suspend(entry),
        }
    }

    // ── case → Branch chain ────────────────────────────────────────
    /// §12.5 capture: evaluate the case expression ONCE into a temp and return a
    /// `Signal` naming it, or return `scrut_id` unchanged when the capture is not
    /// available (see the call site for each reason).
    ///
    /// The returned expression must carry the SAME self width and signedness as
    /// the one it replaces, because the cascade sizes each `CaseEq` pair from it.
    /// `ctx` is the case's common width when the case expression is an OPERATION, and 0
    /// otherwise: one the context walk could not route (`q.sum() - s.getc(0)`) still has its
    /// own width here, and the write into a temp of the common width is what evaluates it
    /// there (§12.5).
    /// A `Const` is returned unchanged: re-reading a constant has no effect to
    /// duplicate and no cost to remove, and hoisting it would churn the arena of
    /// every `case` in every design for nothing.
    pub(crate) fn hoist_case_scrutinee(
        &mut self,
        b: &mut ProcessBuilder,
        scrut_id: u32,
        scrut_span: ast::Span,
        case_span: ast::Span,
        ctx: u32,
    ) -> u32 {
        if self.value_shape(scrut_id).real.pre(PreTag::Q075)
            || matches!(
                self.exprs.get(scrut_id as usize),
                Some(ir::Expr::Const { .. })
            )
        {
            return scrut_id;
        }
        // A string has no width of its own: a capture net sized from the formal's
        // one-bit slot (or from a call's implicit one-bit return) keeps one bit of
        // the text. A string variable or formal is read in place (reading it has no
        // effect, and no label can write it: a call that does is refused there);
        // any other string is captured in a string net.
        let is_str = self.case_scrutinee_is_string(scrut_id);
        if is_str
            && matches!(
                self.exprs.get(scrut_id as usize),
                Some(ir::Expr::Signal { word: None, .. })
            )
        {
            return scrut_id;
        }
        let w = if is_str {
            1
        } else {
            match self.value_shape(scrut_id).bits.pre(PreTag::Q076) {
                Some(w) if w > 0 => w.max(ctx),
                _ => return scrut_id, // no width to give the capture net
            }
        };
        let signed = !is_str
            && if self.case_late {
                self.expr_self_signed(scrut_id)
            } else {
                self.case_operand_signed(scrut_id)
            };
        let kind = if is_str {
            ir::NetKind::String
        } else {
            ir::NetKind::Reg
        };
        // A frame body cannot write a MODULE net — `frame_write_lvalue` is `&self`
        // and reaches only the activation window — so its capture is one of the
        // frame's own slots, reserved by `reserve_frame_case_tmps` before the
        // window closed and patched to the real width and signedness here. The
        // AST pass that reserved it had neither; computing them there would be a
        // second spelling of the width rules.
        //
        // ⚠️ Patching cannot move the window: a frame's locals are a RANGE OF NET
        // IDS, and this changes a net's contents rather than the count.
        //
        // ⚠️ A miss degrades to the pre-existing per-arm re-evaluation, NOT to a
        // module net. The two walks agree today; the day they stop, "the
        // reservation did not see this `case`" must not silently become "capture
        // into a net every activation shares".
        let tmp = if self.in_frame_body {
            // ⚠️ Owner-checked. One span can own a net in TWO windows (a package
            // routine is reserved under both its bare name and `pkg::name`), and
            // taking the wrong one lowers a write outside this frame — which the
            // body validator correctly reports as E3009. A foreign entry MISSES,
            // which is the degradation this function already documents as safe.
            let Some(&net) = self.cur_frame_owner.and_then(|o| {
                self.frame_case_tmp
                    .get(&(case_span.lo, case_span.hi))?
                    .get(&o)
            }) else {
                return scrut_id;
            };
            if let Some(nv) = self.nets.get_mut(net as usize) {
                nv.kind = kind;
                nv.width = w;
                nv.msb = w.saturating_sub(1);
                nv.signed = signed;
                nv.init = default_init(ast::NetVarKind::Reg, w);
            }
            net
        } else {
            self.fresh_case_tmp(kind, w, signed)
        };
        // ⚠️ Anchor the capture at the SCRUTINEE, not at the `case` keyword.
        // `push_stmt` records a runtime location from `cur_span`, which here is
        // the whole statement — and this capture is the statement that now owns
        // the scrutinee's array reads, so an E4002 from `case (mem[9])` would
        // have moved its caret off `mem[9]` and onto `case (`. Measured: 4:45
        // before, 4:3 after, same message. A diagnostic that names a location is
        // only as good as the location.
        let saved = self.cur_span.replace(scrut_span);
        let st = self.push_stmt(ir::Stmt::BlockingAssign {
            lhs: whole_net_lvalue(tmp),
            rhs: scrut_id,
        });
        self.cur_span = saved;
        b.push_stmt_id(st);
        self.push_expr(ir::Expr::Signal {
            net: tmp,
            word: None,
        })
    }

    /// Is `e` (already lowered self-determined as `id`) an OPERATOR whose §12.5
    /// evaluation type is not its own: the case's common width `common` is wider, or the
    /// collective sign `ext` is unsigned and the operation is signed?
    /// A leaf is left alone (the engine sizes each `CaseEq` pair), so is a node the
    /// context walk cannot route (an opaque leaf, a real-domain operand, a string),
    /// and so is a fill (the fill pass above owns those).
    pub(crate) fn case_operand_takes_ctx(
        &self,
        e: &ast::Expr,
        id: u32,
        common: u32,
        ext: bool,
    ) -> bool {
        let operator = case_ctx_operator(e);
        if !operator || expr_contains_fill(e) || self.rhs_has_real_domain(e) {
            return false;
        }
        if self.value_shape(id).real.pre(PreTag::Q077) || self.ir_expr_is_string(id) {
            return false;
        }
        let Some((own, w)) = self.size_ctx_route(e) else {
            return false;
        };
        w.or_else(|| self.value_shape(id).bits.pre(PreTag::Q078))
            .is_some_and(|sw| sw < common || (own && !ext && !self.case_late))
    }

    /// Re-lower a case operand in the common width with the COLLECTIVE sign as the
    /// region's extension (`inline_ctx_ext`), the inline-body route of §4.5.491.
    pub(crate) fn lower_case_operand_ctx(&mut self, e: &ast::Expr, common: u32, ext: bool) -> u32 {
        let saved = self.inline_ctx_ext.replace(ext);
        let id = self.lower_expr_ctx(e, common);
        self.inline_ctx_ext = saved;
        id
    }

    /// Lower a `case` operand again: `dead` is what its first lowering recorded for a dead arm.
    fn relower(
        &mut self,
        dead: &mut std::ops::Range<usize>,
        lower: impl FnOnce(&mut Self) -> u32,
    ) -> u32 {
        self.forget_dead_selects(dead.clone());
        let from = self.dead_mark();
        let id = lower(self);
        *dead = from..self.dead_mark();
        id
    }

    /// Is the `case` operand `id` real (§6.12)?
    fn case_operand_is_real(&self, id: u32) -> bool {
        self.value_shape(id).real.pre(PreTag::Q081)
    }

    /// Is the selector `scrut` integral, known, and beside an item that is real?
    fn case_selector_turns_real(&mut self, scrut: u32, tests: &[(Vec<u32>, BlockId)]) -> bool {
        !self.case_operand_is_real(scrut)
            && !self.case_scrutinee_is_string(scrut)
            && tests
                .iter()
                .any(|(ids, _)| ids.iter().any(|&id| self.case_operand_is_real(id)))
            && self.cast_operand_signed(scrut).is_some()
    }

    /// The [`CaseSigns`] of a selector and its labels.
    fn case_signs(&mut self, scrut: u32, tests: &[(Vec<u32>, BlockId)]) -> CaseSigns {
        let mut signs = CaseSigns::Signed;
        for id in
            std::iter::once(scrut).chain(tests.iter().flat_map(|(ids, _)| ids.iter().copied()))
        {
            if self.case_operand_is_real(id) {
                return CaseSigns::AsBefore;
            }
            match self.cast_operand_signed(id) {
                None => return CaseSigns::AsBefore,
                Some(false) => signs = CaseSigns::Unsigned,
                Some(true) => {}
            }
        }
        signs
    }

    /// Are the selector and every label signed by the mirror ([`Self::expr_self_signed`])?
    fn mirror_case_signed(&self, scrut: u32, tests: &[(Vec<u32>, BlockId)]) -> bool {
        self.expr_self_signed(scrut)
            && tests
                .iter()
                .all(|(ids, _)| ids.iter().all(|&id| self.expr_self_signed(id)))
    }

    pub(crate) fn lower_case(
        &mut self,
        b: &mut ProcessBuilder,
        kind: ast::CaseKind,
        scrutinee: &ast::Expr,
        items: &[ast::CaseItem],
        case_span: ast::Span,
    ) {
        // `case_late` is this case's own, so the one around it gets its value back. No
        // program reaches a case inside an operand of a case today (a function body with
        // statements is lowered in its own pass).
        let outer = std::mem::replace(&mut self.case_late, false);
        // `case (e) inside` (§12.5.4) compares each item with the `inside` operator,
        // not with this function's §12.5 collective sizing, so it leaves BEFORE the
        // case expression is lowered and before any of the passes below.
        if matches!(kind, ast::CaseKind::Inside) {
            self.lower_case_inside(b, scrutinee, items, case_span);
            self.case_late = outer;
            return;
        }
        // casez/casex wildcard semantics are realized per-label by masking the
        // label's unknown (`?`/`z`/`x`) bits out of the compare (see
        // `case_cmp`). Plain `case` is an exact 4-state `===`.
        let from = self.dead_mark();
        let mut scrut_id0 = self.lower_expr(scrutinee);
        let mut scrut_dead = from..self.dead_mark();
        let merge = b.new_block();

        // Pre-allocate each Match arm's entry block; pin the default body.
        // Allocation order (deterministic): merge, then each Match arm block in
        // source order, then per-label miss-blocks during the cascade. Every
        // label is lowered ONCE here (ids reused below) so the case's collective
        // signedness can be computed from them.
        let mut arm_bodies: Vec<(BlockId, &ast::Stmt)> = Vec::new();
        let mut default_body: Option<&ast::Stmt> = None;
        let mut tests: Vec<(Vec<u32>, BlockId)> = Vec::new();
        let mut dead: Vec<Vec<std::ops::Range<usize>>> = Vec::new();
        for it in items {
            match it {
                ast::CaseItem::Match { labels, body, .. } => {
                    let arm = b.new_block();
                    let mut marks = Vec::new();
                    let ids: Vec<u32> = labels
                        .iter()
                        .map(|l| {
                            let from = self.dead_mark();
                            let id = self.lower_case_label(scrut_id0, l);
                            marks.push(from..self.dead_mark());
                            id
                        })
                        .collect();
                    tests.push((ids, arm));
                    dead.push(marks);
                    arm_bodies.push((arm, body));
                }
                ast::CaseItem::Default { body, .. } => default_body = Some(body),
            }
        }

        // A real item makes the comparison real, so a selector that is known to be integral
        // is evaluated by itself, at its own width and sign, and becomes real (§11.8.1,
        // §6.12.1), as `real'(sel)`. It is captured first: a real is not, and it would be
        // evaluated again at every item. A fill item was sized to the integral selector and
        // is lowered again. `casez`, `casex` and a selector that is resolved later are left
        // as they are.
        if matches!(kind, ast::CaseKind::Case) && self.case_selector_turns_real(scrut_id0, &tests) {
            let held = self.hoist_case_scrutinee(b, scrut_id0, scrutinee.span, case_span, 0);
            scrut_id0 = self.push_expr(ir::Expr::SysFunc {
                which: ir::SysFuncId::Itor,
                args: vec![held],
            });
            let matched = items.iter().filter_map(|it| match it {
                ast::CaseItem::Match { labels, .. } => Some(labels),
                ast::CaseItem::Default { .. } => None,
            });
            for ((labels, (ids, _)), marks) in matched.zip(tests.iter_mut()).zip(&mut dead) {
                for ((l, id), mark) in labels.iter().zip(ids.iter_mut()).zip(marks) {
                    if expr_contains_fill(l) {
                        *id = self.relower(mark, |el| el.lower_case_label(scrut_id0, l));
                    }
                }
            }
        }

        // §12.5: the case expression and EVERY item expression are sized to their
        // COMMON MAXIMUM. The loop above pushed the scrutinee's width out to the
        // labels, which is the entire rule while the scrutinee has a width of its own
        // — but a bare fill does not, so for `case ('1)` the maximum has to come back
        // the other way. `case ('1) 8'hFF: a=1; 1'b1: a=3;` took the 1-bit arm (both
        // oracles take the 8-bit one) because the selector stayed one bit.
        //
        // ⚠️ BOTH ENDS MOVE, and the shape that proves it is `case ('1) 8'h01: ; '1: ;`
        // — both oracles take the `'1` arm, so widening only the selector would send it
        // to `default` instead: correct-by-accident replaced by a different wrong
        // answer. A label that is ITSELF a fill was sized against the old one-bit
        // selector and has to meet the new width too.
        //
        // Gated on the selector carrying a fill, so a fill-free `case` re-lowers
        // nothing and its IR is byte-identical.
        let any_fill = expr_contains_fill(scrutinee)
            || items.iter().any(|it| match it {
                ast::CaseItem::Match { labels, .. } => labels.iter().any(expr_contains_fill),
                ast::CaseItem::Default { .. } => false,
            });
        // ⚠️ A REAL SELECTOR IS EXCLUDED (§6.12, the §4.5.354 pin): it has no bit width
        // to enter a maximum with, and all three oracles keep `case (r) '1: …` matching
        // even with an eight-bit sibling label. `sibling_ctx` already withholds the
        // width per label; this skips the collective pass for the same reason.
        // A selector whose width is decided only after the deferred passes lends none:
        // its fill labels are already spelled for the run to size (`lower_case_label`).
        if any_fill
            && !self.value_shape(scrut_id0).real.pre(PreTag::Q079)
            && !self.sibling_undecided(scrut_id0)
        {
            let scrut_w = self.sibling_ctx(0, scrut_id0);
            let common = tests
                .iter()
                .flat_map(|(ids, _)| ids.iter().copied())
                .filter_map(|i| self.value_shape(i).bits.pre(PreTag::Q080))
                .fold(scrut_w, u32::max);
            if common > scrut_w {
                // The selector only moves when it is the thing without a width; a sized
                // selector already compares correctly against a wider label because the
                // engine sizes each `CaseEq` pair.
                if expr_contains_fill(scrutinee) {
                    scrut_id0 =
                        self.relower(&mut scrut_dead, |el| el.lower_expr_ctx(scrutinee, common));
                }
                // Same `lower_case_label` rule the loop used, now with the real common
                // width. Only fill-bearing labels are touched: a sized label is
                // unaffected by the context and re-lowering it would churn the arena.
                let mut ti = 0usize;
                for it in items {
                    if let ast::CaseItem::Match { labels, .. } = it {
                        for (li, l) in labels.iter().enumerate() {
                            if expr_contains_fill(l) {
                                tests[ti].0[li] = self.relower(&mut dead[ti][li], |el| {
                                    el.lower_case_label_at(common, l)
                                });
                            }
                        }
                        ti += 1;
                    }
                }
            }
        }

        // §12.5 THE SELECTOR AND EVERY ITEM ARE ONE §11.6.1 REGION: each is sized to
        // the common maximum and evaluated there, with the COLLECTIVE sign (below).
        // The first pass lowered every operator SELF-determined, so `case (a8 * b8)
        // 32'h0000fe01: …` compared the 8-bit product `01` and took the `00000001`
        // item where both oracles take `fe01`; `case (s8 * q8) 32'sd288:` (all
        // signed) compared `20`; `case (a8 << 4) 32'hff0:` compared `f0`; `case
        // (-n4) 32'hfffffff1:` compared `1`. A ternary selector was already right
        // (its 32-bit arm set the width), a concat is self-determined (§11.6.1) and
        // a real selector is excluded (§6.12). Only an OPERATOR node is re-lowered —
        // a leaf (a net, a literal, a select, a concat) is sized by the engine's
        // per-pair `CaseEq` and stays byte-identical — and only when the common
        // width is wider than its self width; the route is the size-cast /
        // inline-body context walk (`size_ctx_route`, `inline_ctx_ext`), with the
        // extension forced to the collective sign: `case (s8 + q8) 9'h1d7:` (signed
        // operands, an unsigned item) zero-extends to `1d7` in both oracles, where
        // the region's own leaves would say sign-extend.
        // How the signs are read is decided here, once ([`CaseSigns`]). Every later step of the
        // comparison reads this answer.
        let signs = self.case_signs(scrut_id0, &tests);
        self.case_late = signs == CaseSigns::AsBefore;
        let mut ctx = 0;
        if !self.case_operand_is_real(scrut_id0) {
            let scrut_w = self.sibling_ctx(0, scrut_id0);
            let common = tests
                .iter()
                .flat_map(|(ids, _)| ids.iter().copied())
                .filter_map(|i| self.value_shape(i).bits.pre(PreTag::Q082))
                .fold(scrut_w, u32::max);
            let collective_signed = match signs {
                CaseSigns::AsBefore => self.mirror_case_signed(scrut_id0, &tests),
                CaseSigns::Unsigned => false,
                CaseSigns::Signed => true,
            };
            if signs != CaseSigns::AsBefore && case_ctx_operator(scrutinee) {
                ctx = common;
            }
            if common > 0
                && self.case_operand_takes_ctx(scrutinee, scrut_id0, common, collective_signed)
            {
                scrut_id0 = self.relower(&mut scrut_dead, |el| {
                    el.lower_case_operand_ctx(scrutinee, common, collective_signed)
                });
            }
            let mut ti = 0usize;
            for it in items {
                if let ast::CaseItem::Match { labels, .. } = it {
                    for (li, l) in labels.iter().enumerate() {
                        let id = tests[ti].0[li];
                        if self.case_operand_takes_ctx(l, id, common, collective_signed) {
                            tests[ti].0[li] = self.relower(&mut dead[ti][li], |el| {
                                el.lower_case_operand_ctx(l, common, collective_signed)
                            });
                        }
                    }
                    ti += 1;
                }
            }
        }

        // §12.5 / §11.8.1 COLLECTIVE signedness: the case comparison is signed
        // ONLY when the scrutinee AND every case-item label are signed; if ANY
        // participant is unsigned the WHOLE comparison is unsigned. vita's engine
        // sizes each `CaseEq(scrut,label)` pair independently
        // (`signed(l)&&signed(r)`), so a signed scrutinee would sign-extend
        // against a signed label even when an unsigned sibling label makes the
        // SET collectively unsigned — the wrong branch, silently (e.g.
        // `case(s) -1: ; 4'hF: ;` with signed `s=4'hF`: vita matched `-1`,
        // iverilog matches `4'hF`). Force the scrutinee UNSIGNED once when the
        // set is collectively unsigned: then every pair-signedness is false, so
        // the scrutinee AND each label zero-extend — exactly the collective rule
        // (iverilog-pinned). No-op when the scrutinee is already unsigned (its
        // pairs are already unsigned → byte-identical) or when all labels are
        // signed (correctly stays signed). `$unsigned` preserves width and x/z.
        let wrap = match signs {
            CaseSigns::AsBefore => {
                self.expr_self_signed(scrut_id0) && !self.mirror_case_signed(scrut_id0, &tests)
            }
            CaseSigns::Unsigned => self.cast_operand_signed(scrut_id0) != Some(false),
            CaseSigns::Signed => false,
        };
        let scrut_id = if wrap {
            self.push_expr(ir::Expr::SysFunc {
                which: ir::SysFuncId::Unsigned,
                args: vec![scrut_id0],
            })
        } else {
            scrut_id0
        };

        // §12.5: THE CASE EXPRESSION IS EVALUATED ONCE. The cascade below reuses
        // one `scrut_id` for every arm, which shares the node in the arena — and
        // the evaluator walks a shared node as a TREE, so the scrutinee ran again
        // for every test. Measured against both oracles, vita was wrong in BOTH
        // directions:
        //
        // ```text
        //   case (f(n)) 0: 1: 2: 3: default:      n=3   vita E×4   ivl E×1   vlt E×1
        //   casez / casex, one arm before a hit         vita E×2   ivl E×1   vlt E×1
        //   0,1,2: / 3,4,5:  (multi-label)              vita E×6   ivl E×1   vlt E×1
        //   case (f(n)) default: only                   vita E×0   ivl E×1   vlt E×1
        // ```
        //
        // The last row is the one that shows this is not merely a repetition
        // count: with no Match arm there is no comparison, so the scrutinee was
        // never evaluated AT ALL and its effects — a `$display`, a `$fgetc`, the
        // E4002 an out-of-range read owes — simply did not happen.
        //
        // Capturing into a temp makes the count exactly one in every row, and it
        // is also the fix for the largest single cost this profile has: a 25-way
        // `case (x + 5*y)` re-evaluated that sum 25 times per call.
        //
        // ⚠️ MODULE-SCOPE BODIES ONLY, and the exclusion is not conservatism.
        // A frame body cannot write a module net — `frame_write_lvalue` is `&self`
        // and reaches only the activation window — so the capture would have to be
        // a frame LOCAL, which needs the reservation pass `repeat` already has
        // (`frame_repeat_cnt`, above). Every measured defect cell is module-scope;
        // the frame half is the follow-on, and it carries the perf win with it.
        //
        // ⚠️ A real scrutinee is skipped for the same why-not-yet reason: the
        // capture net would need `NetKind::Real`, and it shows no measured
        // difference today (both oracles match vita on `case (r)`). A string that
        // is not a variable or formal is captured in a `NetKind::String` net.
        let scrut_id = self.hoist_case_scrutinee(b, scrut_id, scrutinee.span, case_span, ctx);
        self.case_late = false;

        // Test cascade: for each label, a wildcard-aware match → arm else next.
        for (labels, arm) in &tests {
            for &lbl_id in labels {
                let eq = self.case_cmp(scrut_id, lbl_id, kind);
                let next = b.new_block();
                b.end_block_with(ir::Terminator::Branch {
                    cond: eq,
                    then_bb: arm.raw(),
                    else_bb: next.raw(),
                });
                b.start_block(next);
            }
        }
        // All tests missed → the default (or empty) → merge.
        if let Some(body) = default_body {
            self.lower_parsed(b, body);
        }
        b.goto(merge);

        // Lower each arm body, each ending Goto(merge).
        for (arm, body) in arm_bodies {
            b.start_block(arm);
            self.lower_parsed(b, body);
            b.goto(merge);
        }
        b.start_block(merge);
        self.case_late = outer;
    }

    /// Shared tail for the seeded / ref-writing blocking intercepts (`$random`,
    /// `$dist_uniform`, `$cast`): push the `lhs = <intercept rhs>` blocking
    /// assign, honoring an intra-assignment delay with capture-now/write-later
    /// (the draw / ref write happens at the capture; only the lhs write delays).
    /// The IR is byte-identical to the prior inline `$random` lowering (IR-0).
    pub(crate) fn emit_blocking_intercept(
        &mut self,
        b: &mut ProcessBuilder,
        lhs: &ast::Lvalue,
        delay: Option<&ast::Delay>,
        rhs_id: u32,
    ) {
        let lv = self.lower_lvalue(lhs);
        self.check_lvalue_kind(&lv, true);
        if let Some(d) = delay {
            // capture-now/write-later: the DRAW (and seed/ref update) happens at
            // the capture statement; only the lhs write is delayed.
            let tmp = self.fresh_capture_for(&lv, rhs_id, lhs.span());
            let cap = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: whole_net_lvalue(tmp),
                rhs: rhs_id,
            });
            b.push_stmt_id(cap);
            let (amount, region) = self.lower_delay(d);
            let resume = b.new_block();
            b.end_block_with(ir::Terminator::Delay {
                amount,
                region,
                resume: resume.raw(),
            });
            b.start_block(resume);
            let tmp_read = self.push_expr(ir::Expr::Signal {
                net: tmp,
                word: None,
            });
            let wr = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: lv,
                rhs: tmp_read,
            });
            b.push_stmt_id(wr);
        } else {
            let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: lv,
                rhs: rhs_id,
            });
            b.push_stmt_id(sid);
        }
    }

    /// Lower an `if`-CONDITION expression. `$value$plusargs(fmt, var)` (B1, IEEE
    /// §21.6) is a function that writes `var` (a side effect) and returns 1/0; vita
    /// supports it only as a blocking-assign RHS because of that write. The common
    /// idiom is the condition form `if ($value$plusargs("LIMIT=%d", n)) …`, so
    /// desugar it to a synthetic `__tmp = $value$plusargs(…)` (the supported
    /// statement form — the write gets a controlled placement BEFORE the branch),
    /// then branch on `__tmp`. Any other condition lowers normally (a nested
    /// `$value$plusargs` deeper in an expression stays loud — `lower_expr`).
    pub(crate) fn lower_branch_cond(&mut self, b: &mut ProcessBuilder, cond: &ast::Expr) -> u32 {
        // Peel redundant parens — `if (($value$plusargs(…)))` is the same idiom.
        // A COMPOUND condition (`($value$plusargs(…) && x)`) peels to a Binary,
        // not the bare call, so it falls through to `lower_expr` and stays loud.
        let mut inner = cond;
        while let ast::ExprKind::Paren { inner: i } = &inner.kind {
            inner = i;
        }
        if let ast::ExprKind::SysCall { name, args } = &inner.kind {
            if name.name == "$value$plusargs" {
                return match self.value_plusargs_rhs(args) {
                    Some(rhs_id) => {
                        let tmp = self.fresh_ia_tmp(32);
                        let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                            lhs: whole_net_lvalue(tmp),
                            rhs: rhs_id,
                        });
                        b.push_stmt_id(sid);
                        self.push_expr(ir::Expr::Signal {
                            net: tmp,
                            word: None,
                        })
                    }
                    None => self.placeholder_expr(), // diagnostic already emitted
                };
            }
        }
        self.lower_expr(cond)
    }

    // ── loops (SECONDARY) ──────────────────────────────────────────

    /// F-record-out (§4.5.215) / r18 (F1): lower ONE loop-condition operand to a bool
    /// expr id, hoisting an eval-order-safe inout/output-formal call in it to a copy-out
    /// temp at the CURRENT open block (`head`, or a short-circuit `eval_b`), which is
    /// re-entered on every iteration. An un-hoistable or eval-order-unsafe call lowers in
    /// place and loud-rejects at `emit_frame_call` (correct-or-loud). With no inout-call
    /// this is exactly `lower_expr` (byte-identical).
    pub(crate) fn lower_loop_cond_operand(&mut self, b: &mut ProcessBuilder, e: &ast::Expr) -> u32 {
        // The narrow hoister owns the operand only when it can lift EVERY call in it;
        // otherwise it would emit some copy-outs and leave one behind to loud.
        if self.expr_has_inout_call(e) && self.order_clean(e) && !self.has_unhoistable_inout_call(e)
        {
            let hoisted = self.hoist_inout_calls(b, e);
            self.lower_expr(&hoisted)
        } else if self.general_hoist_ok(e) {
            // r19 follow-on: the general hoister reaches what the narrow one does not —
            // a read to the RIGHT of the call (eval-order-safe, so no longer declined),
            // and a call in a node kind / conditional arm it does not walk. The copy-out
            // still lands in the CURRENT condition-eval block, which the loop re-enters
            // every iteration.
            let hoisted = self.hoist_inout_general_top(b, e);
            self.lower_expr(&hoisted)
        } else {
            self.lower_expr(e)
        }
    }

    /// F-record-out (§4.5.215): does the condition `cond` (a while/for loop condition OR an
    /// `if` condition — §4.5.215 follow-on) require the explicit short-circuit branch split?
    /// True iff it is a TOP-LEVEL `&&`/`||` carrying an inout/output-formal call that
    /// `hoist_inout_calls` cannot hoist (an un-hoistable `&&`/`||`-RHS call — see
    /// `has_unhoistable_inout_call`). Gated so a condition with no such call is byte-identical
    /// to before (a single Branch via `lower_loop_cond_operand`); only the reported class (a
    /// conditionally-evaluated output-formal call in a while/for/if condition) is diverted to
    /// the branch chain. DEEPER nesting (`(A||B) && Ccall`) or an eval-order-unsafe operand
    /// still loud-rejects there (correct-or-loud).
    pub(crate) fn cond_needs_shortcircuit_split(&self, cond: &ast::Expr) -> bool {
        matches!(
            &cond.kind,
            ast::ExprKind::Binary {
                op: ast::BinOp::LogAnd | ast::BinOp::LogOr,
                ..
            }
        ) && self.has_unhoistable_inout_call(cond)
    }

    /// F-record-out (§4.5.215): lower a TOP-LEVEL short-circuit condition `A && B` / `A || B`
    /// (a while/for loop condition OR an `if` condition — the `true_bb`/`false_bb` targets are
    /// the loop's `body_bb`/`exit` or the if's `then_bb`/`else_bb`; guarded by
    /// `cond_needs_shortcircuit_split`) as an explicit branch chain, so
    /// the operand carrying an output/inout-formal call is evaluated ONLY on the
    /// short-circuit path that reaches it — its copy-out `Terminator::Call` never fires (and
    /// the output actual is never written) when the other operand already decides the result.
    /// The current open block is `head`; on return the cursor is CLOSED (both `head` and the
    /// synthesized `eval_b` are sealed) and control has been routed to `body_bb` / `exit`.
    ///
    /// ```text
    ///   &&:  head:   cond_a = A;  branch cond_a -> eval_b, exit   (A false ⇒ whole false)
    ///        eval_b: cond_b = B;  branch cond_b -> body,   exit
    ///   ||:  head:   cond_a = A;  branch cond_a -> body,   eval_b (A true  ⇒ whole true)
    ///        eval_b: cond_b = B;  branch cond_b -> body,   exit
    /// ```
    ///
    /// Because `B` is the WHOLE expression of `eval_b`, `lower_loop_cond_operand` hoists its
    /// (now unconditionally-evaluated-within-this-block) inout-call there — reusing
    /// `emit_frame_func_out_call`, the same copy-out the direct-rhs / plain-condition paths
    /// use. A deeper-nested or eval-order-unsafe call in either operand still loud-rejects
    /// (correct-or-loud). `true_bb`/`false_bb` are process-local block ids (`BlockId::raw`):
    /// the whole-condition-TRUE and whole-condition-FALSE targets (a loop's `body_bb`/`exit`,
    /// or an if's `then_bb`/`else_bb`).
    pub(crate) fn lower_shortcircuit_cond(
        &mut self,
        b: &mut ProcessBuilder,
        cond: &ast::Expr,
        true_bb: u32,
        false_bb: u32,
    ) {
        let (op, lhs, rhs) = match &cond.kind {
            ast::ExprKind::Binary { op, lhs, rhs } => (*op, lhs.as_ref(), rhs.as_ref()),
            _ => unreachable!("cond_needs_shortcircuit_split guarantees a top-level && / ||"),
        };
        let is_and = matches!(op, ast::BinOp::LogAnd);
        // head (current open block): evaluate A, branch per the short-circuit rule. Any
        // eval-order-safe inout-call in A is hoisted here (unconditional — the LHS is always
        // evaluated), which is correct.
        let cond_a = self.lower_loop_cond_operand(b, lhs);
        let eval_b = b.new_block();
        if is_and {
            // A false ⇒ whole `&&` false ⇒ false_bb; A true ⇒ evaluate B.
            b.end_block_with(ir::Terminator::Branch {
                cond: cond_a,
                then_bb: eval_b.raw(),
                else_bb: false_bb,
            });
        } else {
            // A true ⇒ whole `||` true ⇒ true_bb; A false ⇒ evaluate B.
            b.end_block_with(ir::Terminator::Branch {
                cond: cond_a,
                then_bb: true_bb,
                else_bb: eval_b.raw(),
            });
        }
        // eval_b: reached ONLY when A did not short-circuit. Evaluate B — its inout-call is
        // hoisted here (emitting the copy-out `Terminator::Call` in this block), so it fires
        // exactly once per path it is reached, and never when A short-circuits.
        b.start_block(eval_b);
        let cond_b = self.lower_loop_cond_operand(b, rhs);
        b.end_block_with(ir::Terminator::Branch {
            cond: cond_b,
            then_bb: true_bb,
            else_bb: false_bb,
        });
    }

    pub(crate) fn lower_while(
        &mut self,
        b: &mut ProcessBuilder,
        cond: &ast::Expr,
        body: &ast::Stmt,
    ) {
        let head = b.new_block();
        let body_bb = b.new_block();
        let exit = b.new_block();
        b.goto(head);
        b.start_block(head);
        // F-record-out (§4.5.215): a TOP-LEVEL `A && B` / `A || B` whose short-circuit-only
        // operand carries an output/inout-formal call `hoist_inout_calls` cannot hoist (it
        // must not be made unconditional) is lowered as an explicit short-circuit branch
        // chain (`lower_shortcircuit_cond`), so the call fires only on the path that
        // reaches it. Otherwise (the common case) the condition is a single Branch, with an
        // eval-order-safe inout-call hoisted at `head` (r18/F1 — see `lower_loop_cond_operand`).
        if self.cond_needs_shortcircuit_split(cond) {
            self.lower_shortcircuit_cond(b, cond, body_bb.raw(), exit.raw());
        } else {
            let c = self.lower_loop_cond_operand(b, cond);
            b.end_block_with(ir::Terminator::Branch {
                cond: c,
                then_bb: body_bb.raw(),
                else_bb: exit.raw(),
            });
        }
        b.start_block(body_bb);
        self.lower_parsed(b, body);
        b.goto(head); // back-edge
        b.start_block(exit);
    }

    pub(crate) fn lower_forever(&mut self, b: &mut ProcessBuilder, body: &ast::Stmt) {
        let head = b.new_block();
        b.goto(head);
        b.start_block(head);
        self.lower_parsed(b, body);
        b.goto(head); // unconditional back-edge
                      // No natural continue point; open a fresh (unreachable) block so the
                      // post-condition (cursor open) holds. It gets Return at finish.
        let dead = b.new_block();
        b.start_block(dead);
    }

    /// `repeat(N)` with a const, small `N` → straight unroll (no runtime counter,
    /// which `Stmt`'s net-only Lvalue cannot express). Non-const/large → reject.
    pub(crate) fn lower_repeat(
        &mut self,
        b: &mut ProcessBuilder,
        count: &ast::Expr,
        body: &ast::Stmt,
        span: ast::Span,
    ) {
        // A count over a >64-bit parameter with a non-zero low bound would be read by
        // position at run time too (the bound funnel declines it); refuse it, as the
        // constant-edge gate refuses such a width or count (`edge_gate.rs`).
        if let Some((name, range)) = self.wide_lsb_param_in(count) {
            self.error_at(
                MsgCode::ElabUnsupported,
                count.span,
                &format!(
                    "this repeat count reads `{name}`, a parameter wider than 64 bits declared \
                     {range}; vita reads a select of such a parameter by position from bit 0, so \
                     it does not evaluate one in a count"
                ),
            );
            return;
        }
        // The unroll decision lives in `repeat_unroll_count` because the CLASSIFIER
        // (`ast_has_repeat_with_timing`) has to reach the same answer — see that
        // helper's doc for why a second spelling here was a false-loud.
        match self.repeat_unroll_count(count) {
            Some(n) => {
                // constant the unroller consumes ⇒ straight unroll (no runtime counter).
                for _ in 0..n {
                    self.lower_parsed(b, body);
                }
            }
            None => {
                // A RUNTIME (or large-constant) count: desugar to a signed
                // down-counter while-loop — `cnt = count; while (cnt > 0) { body;
                // cnt = cnt - 1; }`. The count is evaluated ONCE (IEEE §12.7.3); a
                // negative/zero count runs the body zero times. (Previously this
                // warned and OMITTED the body — `repeat(n)` with a variable `n`
                // silently ran zero times.)
                // A FRAME-LOCAL counter when the reservation pass put one aside for
                // this exact `repeat` (span-keyed — see `reserve_frame_repeat_counters`
                // for why the key is the span and not the visitation order). Per
                // activation, so concurrent activations of a suspendable task no longer
                // share it. Outside a frame body the map is empty and this is the module
                // net it always was — byte-identical for every design that worked.
                // ⚠️⚠️ FAIL-CLOSED AT THE LOWERING SITE, not in a second walk. The
                // reservation pass and the suspendable-task classifier walk the same
                // tree with the same statement arms, so a `repeat` under a kind BOTH
                // miss would be neither reserved nor refused — and would then quietly
                // take the module counter inside a frame, which concurrent activations
                // share. Asking here, where the desugar actually happens, has no blind
                // spot: if this body is a frame body and no counter was put aside for
                // this exact span, the reservation did not see it and the honest answer
                // is loud.
                //
                // ⚠️ UNREACHABLE today and measured so (`panic!` probe, 0 hits across the
                // suite) — the two walks do agree right now. It is kept because the day
                // they stop agreeing is the day a shared counter starts corrupting
                // concurrent activations SILENTLY, and this is the only place that can
                // see it happen.
                if self.in_frame_body
                    && self
                        .cur_frame_owner
                        .and_then(|o| self.frame_repeat_cnt.get(&(span.lo, span.hi))?.get(&o))
                        .is_none()
                {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a `repeat` with a runtime count in this position was not seen by                          the frame reservation pass, so it has no per-activation counter                          — concurrent activations would share one. Hoist the count into a                          local first, or make the count a constant",
                    );
                    return;
                }
                let cnt_net = if let Some(&n) = self
                    .cur_frame_owner
                    .and_then(|o| self.frame_repeat_cnt.get(&(span.lo, span.hi))?.get(&o))
                {
                    n
                } else {
                    let name = format!("$repeat_cnt${}", self.nets.len());
                    let nv = ir::NetVar {
                        kind: ir::NetKind::Integer, // signed 32-bit
                        width: 32,
                        msb: 31,
                        lsb: 0,
                        signed: true,
                        array_len: 1,
                        dir: ir::PortDir::Internal,
                        init: default_init(ast::NetVarKind::Integer, 32),
                    };
                    self.add_net(&name, nv);
                    (self.nets.len() - 1) as u32
                };
                // §11.6/§12.7.3: the count is SELF-DETERMINED, so evaluate it at the
                // width the user wrote. Without this the 32-bit counter net widened it
                // and `repeat (8'd200 + 8'd100)` ran 300 times where SV wraps to 44
                // (iverilog agrees) — a silent wrong iteration count, ROADMAP §2, and
                // one that the suspendable-task refusal used to hide inside a frame.
                // Sealing it here rather than at the assignment keeps the truncation on
                // the COUNT and off the counter, which must stay signed 32-bit so a
                // negative count still runs the body zero times.
                let raw_count = self.lower_expr(count);
                let count_id = match self.canon_answer(raw_count).pre(PreTag::Q083) {
                    Some(sw) if sw.width < 32 && !sw.signed => {
                        let pad = self.const_u32_expr(0, 32 - sw.width);
                        self.push_expr(ir::Expr::Concat {
                            parts: vec![pad, raw_count],
                        })
                    }
                    _ => raw_count,
                };
                let init = self.push_stmt(ir::Stmt::BlockingAssign {
                    lhs: whole_net_lvalue(cnt_net),
                    rhs: count_id,
                });
                b.push_stmt_id(init);
                let head = b.new_block();
                let body_bb = b.new_block();
                let exit = b.new_block();
                b.goto(head);
                b.start_block(head);
                let cnt_rd = self.push_expr(ir::Expr::Signal {
                    net: cnt_net,
                    word: None,
                });
                let zero = self.const_s32_expr(0);
                let cond = self.push_expr(ir::Expr::Binary {
                    op: ir::BinOp::Gt,
                    lhs: cnt_rd,
                    rhs: zero,
                });
                b.end_block_with(ir::Terminator::Branch {
                    cond,
                    then_bb: body_bb.raw(),
                    else_bb: exit.raw(),
                });
                b.start_block(body_bb);
                self.lower_parsed(b, body);
                let cnt_rd2 = self.push_expr(ir::Expr::Signal {
                    net: cnt_net,
                    word: None,
                });
                let one = self.const_s32_expr(1);
                let dec = self.push_expr(ir::Expr::Binary {
                    op: ir::BinOp::Sub,
                    lhs: cnt_rd2,
                    rhs: one,
                });
                let dec_stmt = self.push_stmt(ir::Stmt::BlockingAssign {
                    lhs: whole_net_lvalue(cnt_net),
                    rhs: dec,
                });
                b.push_stmt_id(dec_stmt);
                b.goto(head);
                b.start_block(exit);
            }
        }
    }

    /// `for (init; cond; step) body` desugars to `init; while (cond) { body; step }`.
    /// The counter is an ordinary declared net (classic Verilog `integer i`), the
    /// same runtime-counter shape `lower_while` already handles — there is no
    /// special suspend-surviving state, so the net-only `Stmt` Lvalue suffices.
    /// (A C99-style `for (int i = 0; …)` block-local counter would need an
    /// automatic per-process frame, which v1 lacks; the parser produces an
    /// assignment `init`, not a declaration, so that case does not arise here.)
    pub(crate) fn lower_for(
        &mut self,
        b: &mut ProcessBuilder,
        init: &ast::Stmt,
        cond: &ast::Expr,
        step: &ast::Stmt,
        body: &ast::Stmt,
    ) {
        self.lower_parsed(b, init); // run the initializer once, before the loop head
        let head = b.new_block();
        let body_bb = b.new_block();
        let exit = b.new_block();
        b.goto(head);
        b.start_block(head);
        // r18 (F1) + F-record-out (§4.5.215): hoist an inout/output-function call out of the
        // for-loop condition — same rationale as `lower_while` (the condition is re-tested at
        // `head` after each step, so the call runs once per iteration). A top-level `&&`/`||`
        // with an un-hoistable short-circuit-RHS call is split into a branch chain; otherwise
        // a single eval-order-safe hoist at `head`.
        if self.cond_needs_shortcircuit_split(cond) {
            self.lower_shortcircuit_cond(b, cond, body_bb.raw(), exit.raw());
        } else {
            let c = self.lower_loop_cond_operand(b, cond);
            b.end_block_with(ir::Terminator::Branch {
                cond: c,
                then_bb: body_bb.raw(),
                else_bb: exit.raw(),
            });
        }
        b.start_block(body_bb);
        self.lower_parsed(b, body);
        self.lower_parsed(b, step); // step runs at the END of each iteration
        b.goto(head); // back-edge to re-test the condition
        b.start_block(exit);
    }
}
