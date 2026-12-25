//! timing controls / sensitivity — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;
use crate::const_level_header::event_term_text;
use sim_ir::pretag::PreTag;

/// hdl-ast `Edge` → sim-ir `EdgeKind`. A bare signal (`NoEdge`) in an
/// edge-classified or level list arms on `AnyEdge`.
pub(crate) fn map_edge(e: ast::Edge) -> ir::EdgeKind {
    match e {
        ast::Edge::Posedge => ir::EdgeKind::Posedge,
        ast::Edge::Negedge => ir::EdgeKind::Negedge,
        ast::Edge::NoEdge => ir::EdgeKind::AnyEdge,
    }
}

/// `ProcIdent::kind` of the continuous assign that derives a level event control's
/// select (`Elaborator::level_select_net`). Its evaluations are the cost of that
/// event control, so the OBS profile keeps the row under this label.
pub const LEVEL_SELECT_KIND: &str = "event_select";

impl Elaborator<'_> {
    /// Lower a blocking intra-assignment EVENT control `lhs = [repeat(n)] @(ev) rhs`
    /// (IEEE 1800 §9.4.5) as capture-now / wait / write:
    ///   `tmp = rhs;  @(ev) × n;  lhs = tmp;`
    /// The RHS is captured NOW into a temp sized EXACTLY to the lvalue (so the rhs
    /// eval context is unchanged), the process waits for the event `n` times, then
    /// the captured value is written. The repeat count is folded scope-aware (so a
    /// `parameter`/`localparam` count works), and the wait is emitted `n` times via
    /// the validated EventCtrl lowering — NOT through `Stmt::Repeat`, whose
    /// scope-blind count fold would silently elide the wait for a non-literal count.
    /// A non-constant or oversized count is LOUD (never a silent 0-event write).
    /// `repeat(0)`/`repeat(<0)` ⇒ zero waits = an immediate write (IEEE). The lvalue
    /// is resolved up front but its index evaluates at the final write — identical to
    /// the `#d` intra-delay path.
    pub(crate) fn lower_intra_event_assign(
        &mut self,
        b: &mut ProcessBuilder,
        lhs: &ast::Lvalue,
        ie: &ast::IntraEvent,
        rhs: &ast::Expr,
        span: ast::Span,
    ) {
        // Fold the repeat count FIRST (loud-and-return before emitting any IR).
        let waits: u32 = match &ie.repeat {
            None => 1,
            Some(n) => match self.const_eval_in_scope(n) {
                Some(c) => {
                    let c = c.max(0); // repeat(0)/repeat(<0) ⇒ zero iterations (IEEE)
                    if c > REPEAT_UNROLL_CAP as i64 {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "an intra-assignment `repeat(n)` count exceeds the unroll cap ({REPEAT_UNROLL_CAP})"
                            ),
                        );
                        return;
                    }
                    c as u32
                }
                None if count_lit_is_xz(n) => 0, // X/Z CONSTANT ⇒ 0 iterations (IEEE)
                None => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a runtime (non-constant) `repeat(n)` count in an intra-assignment \
                         event control is unsupported (n must fold to a constant)",
                    );
                    return;
                }
            },
        };
        let rhs_id = self.lower_expr(rhs);
        let lv = self.lower_lvalue(lhs);
        self.check_lvalue_kind(&lv, true); // P1-9 (E3018): no proc write to a net
        let tmp = self.fresh_capture_for(&lv, rhs_id, lhs.span());
        let cap = self.push_stmt(ir::Stmt::BlockingAssign {
            lhs: whole_net_lvalue(tmp),
            rhs: rhs_id,
        });
        b.push_stmt_id(cap);
        // Wait for the event `waits` times (zero ⇒ immediate write). Emitting the
        // EventCtrl `waits` times produces `waits` sequential Wait terminators.
        let evt = ast::Stmt::EventCtrl {
            ctrl: ie.ctrl.clone(),
            body: None,
            span,
        };
        for _ in 0..waits {
            self.lower_stmt(b, &evt);
        }
        // Write the captured value (lvalue index evaluated here, at write time).
        let tmp_read = self.push_expr(ir::Expr::Signal {
            net: tmp,
            word: None,
        });
        let wr = self.push_stmt(ir::Stmt::BlockingAssign {
            lhs: lv,
            rhs: tmp_read,
        });
        b.push_stmt_id(wr);
    }

    /// N1: lower a NON-BLOCKING intra-assignment event control
    /// `lhs <= [repeat(n)] @(ev) rhs` (IEEE 1800 §9.4.5). The twin of
    /// [`Self::lower_intra_event_assign`], but the process must NOT block: the RHS — and
    /// any LHS index — are captured NOW, then a detached `fork … join_none` helper
    /// waits for the event `n` times and performs the NBA write of the captured
    /// value, while the parent continues immediately. `repeat(0)` degenerates to a
    /// plain same-tick NBA (the captured value joins the current NBA region).
    ///
    /// Documented DIVERGENCES from iverilog (hand-IEEE pins, like prior slices):
    /// (1) the count must fold to a constant — a genuinely runtime count is LOUD
    /// here (iverilog accepts it), matching the blocking-form precedent (an X/Z
    /// CONSTANT count is 0 iterations per IEEE, NOT runtime — see `count_lit_is_xz`);
    /// (2) same-site self-overlapping in-flight captures share the per-site temp,
    /// whereas iverilog carries an independent value per in-flight assignment;
    /// (3) SAME-TICK region tie (the project's "동시-틱 tie = 도구-발산" zone): at the
    /// helper's write tick, a process woken by the SAME edge that reads the lhs in the
    /// Active/`#0` region sees the OLD value here (LRM-faithful — an NBA is invisible
    /// in the write tick's active region) but the NEW value under iverilog. The
    /// committed value matches exactly ($strobe/postponed + every later tick + final);
    /// the fork+NBA desugar cannot place its write one region earlier without an
    /// engine event-armed-NBA mechanism.
    pub(crate) fn lower_intra_event_nba(
        &mut self,
        b: &mut ProcessBuilder,
        lhs: &ast::Lvalue,
        ie: &ast::IntraEvent,
        rhs: &ast::Expr,
        span: ast::Span,
    ) {
        // Fold the repeat count FIRST (loud-and-return before emitting any IR).
        let waits: u32 = match &ie.repeat {
            None => 1,
            Some(n) => match self.const_eval_in_scope(n) {
                Some(c) => {
                    let c = c.max(0); // repeat(0)/repeat(<0) ⇒ zero iterations (IEEE)
                    if c > REPEAT_UNROLL_CAP as i64 {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "a non-blocking intra-assignment `repeat(n)` count exceeds the unroll cap ({REPEAT_UNROLL_CAP})"
                            ),
                        );
                        return;
                    }
                    c as u32
                }
                None if count_lit_is_xz(n) => 0, // X/Z CONSTANT ⇒ 0 iterations (IEEE)
                None => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a runtime (non-constant) `repeat(n)` count in a non-blocking \
                         intra-assignment event control is unsupported (n must fold to a constant)",
                    );
                    return;
                }
            },
        };

        // repeat(0) ⇒ no wait ⇒ a plain same-tick NBA: the normal NBA path samples
        // the RHS and any LHS index at execution time and joins the current NBA
        // region — exactly the degenerate semantics (no helper needed).
        if waits == 0 {
            let rhs_id = self.lower_expr(rhs);
            let lv = self.lower_lvalue(lhs);
            self.check_lvalue_kind(&lv, true); // P1-9 (E3018)
            let sid = self.push_stmt(ir::Stmt::NonblockingAssign {
                lhs: lv,
                rhs: rhs_id,
                delay: None,
            });
            b.push_stmt_id(sid);
            return;
        }

        // The detached helper is a fork child; a fork nested inside a fork child is
        // the v1 MVP cut (§6.2). Reject loudly rather than emit a nested Fork.
        if self.in_fork {
            self.error_unsupported(
                span,
                "a non-blocking intra-assignment event control inside a fork is \
                 unsupported in v1 (the helper would be a nested fork)",
            );
            return;
        }

        // ── CAPTURE NOW (parent block, before the fork) ──
        // RHS → a private per-site temp.
        let rhs_id = self.lower_expr(rhs);
        let lv = self.lower_lvalue(lhs);
        self.check_lvalue_kind(&lv, true); // P1-9 (E3018): no proc write to a net
        let tmp = self.fresh_capture_for(&lv, rhs_id, lhs.span());
        let cap = self.push_stmt(ir::Stmt::BlockingAssign {
            lhs: whole_net_lvalue(tmp),
            rhs: rhs_id,
        });
        b.push_stmt_id(cap);
        // Any LHS index/offset is sampled NOW too (asymmetric with the blocking
        // form, which samples the lvalue at WRITE time — verified vs iverilog).
        let lv_now = self.capture_lvalue_indices_now(b, &lv);

        // ── FORK (join_none): the parent resumes IMMEDIATELY at resume_bb ──
        // INV-2: allocate every named block before sealing with Fork.
        let join_bb = b.new_block();
        let resume_bb = b.new_block();
        let child_entry = b.new_block();
        self.record_fork_mode(ast::JoinKind::JoinNone, join_bb.raw());
        b.end_block_with(ir::Terminator::Fork {
            // The join block as a second child is the MARK of this helper: the engine
            // arms the helper's first wait at the assignment, not when the helper
            // gets to run (`sim_engine::sched::event_nba_helper`). No source `fork`
            // produces it.
            children: vec![child_entry.raw(), join_bb.raw()],
            join: join_bb.raw(),
            resume_bb: resume_bb.raw(),
        });

        // ── CHILD: wait for the event `waits` times, then NBA-write the capture ──
        let prev_in_fork = self.in_fork;
        self.in_fork = true;
        let prev_floor = self.disable_fork_floor;
        self.disable_fork_floor = self.disable_stack.len();
        b.start_block(child_entry);
        let evt = ast::Stmt::EventCtrl {
            ctrl: ie.ctrl.clone(),
            body: None,
            span,
        };
        for _ in 0..waits {
            self.lower_stmt(b, &evt);
        }
        let tmp_read = self.push_expr(ir::Expr::Signal {
            net: tmp,
            word: None,
        });
        let wr = self.push_stmt(ir::Stmt::NonblockingAssign {
            lhs: lv_now,
            rhs: tmp_read,
            delay: None,
        });
        b.push_stmt_id(wr);
        b.goto(join_bb);
        self.disable_fork_floor = prev_floor;
        self.in_fork = prev_in_fork;

        // Seal join_bb → resume_bb (never-executed sentinel; the engine intercepts
        // the child at join_bb) and open resume_bb as the single continuation.
        b.start_block(join_bb);
        b.goto(resume_bb);
        b.start_block(resume_bb);
    }

    /// Capture every DYNAMIC lvalue index/offset (`Some(ExprId)`) into a fresh temp
    /// (sampled NOW) and rebuild the lvalue to read from those temps. A scalar /
    /// whole-net lvalue (no `word`/`offset`) passes through with no extra IR.
    pub(crate) fn capture_lvalue_indices_now(
        &mut self,
        b: &mut ProcessBuilder,
        lv: &ir::Lvalue,
    ) -> ir::Lvalue {
        let chunks = lv
            .chunks
            .iter()
            .map(|ch| ir::LvalChunk {
                net: ch.net,
                word: ch.word.map(|e| self.capture_index_now(b, e)),
                offset: ch.offset.map(|e| self.capture_index_now(b, e)),
                width: ch.width,
                kind: ch.kind,
            })
            .collect();
        ir::Lvalue { chunks }
    }

    /// Capture an index/offset ExprId NOW into a fresh temp; return a `Signal` read
    /// of that temp (for use in the deferred lvalue rebuild).
    pub(crate) fn capture_index_now(&mut self, b: &mut ProcessBuilder, e: u32) -> u32 {
        let w = self
            .value_shape(e)
            .bits
            .pre(PreTag::Q008)
            .unwrap_or(32)
            .max(1);
        let tmp = self.fresh_ia_tmp(w);
        let sid = self.push_stmt(ir::Stmt::BlockingAssign {
            lhs: whole_net_lvalue(tmp),
            rhs: e,
        });
        b.push_stmt_id(sid);
        self.push_expr(ir::Expr::Signal {
            net: tmp,
            word: None,
        })
    }

    // ── one ProceduralBlock → one Process ──────────────────────────
    /// G7: the single-term `iff` event guard (IEEE §9.4.2.3) — `Some(guard)` when the
    /// sensitivity list has exactly one term and it carries `iff` (`@(edge sig iff g)`),
    /// else `None`. A multi-term list where any term has `iff` cannot become one
    /// body-wrap (differing per-term guards) → loud, returns `None` (the caller then
    /// lowers unguarded, which fails elaboration anyway — no silent-wrong).
    pub(crate) fn event_iff_guard(&mut self, ctrl: &ast::Sensitivity) -> Option<ast::Expr> {
        let ast::Sensitivity::List(terms) = ctrl else {
            return None;
        };
        if terms.iter().all(|t| t.iff.is_none()) {
            return None;
        }
        if terms.len() != 1 {
            self.error(
                MsgCode::ElabUnsupported,
                "an `iff` guard on a multi-term event control is unsupported (only a \
                 single guarded term `@(edge sig iff cond)` is supported)",
            );
            return None;
        }
        terms[0].iff.clone()
    }

    /// G7: the in-body guarded wait `@(edge sig iff g)` as the loop `@(edge sig); while (!g)
    /// @(edge sig);` (IEEE §9.4.2.3: the wait ends at an occurrence AT WHICH `g` is true),
    /// built here and lowered by the plain entry, under THE MASK (§5.2 Q-WEXTPOS fix S,
    /// `wext.rs`): a statement vita builds records no interval, so a store the guard's
    /// lowering pushes (a hoisted call's snapshot) reads the user's `@(.. iff ..)` statement
    /// around it. The built nodes keep the guard's span: a diagnostic raised inside the
    /// guard is anchored there (`cur_span`). The controlled statement is not part of this
    /// loop: the `EventCtrl` arm lowers it after, as a parsed child (`lower_parsed`).
    pub(crate) fn lower_event_iff_wait(
        &mut self,
        b: &mut ProcessBuilder,
        ctrl: &ast::Sensitivity,
        guard: ast::Expr,
    ) {
        let gspan = guard.span;
        let stripped = match ctrl {
            ast::Sensitivity::List(terms) => ast::Sensitivity::List(vec![ast::EventExpr {
                iff: None,
                ..terms[0].clone()
            }]),
            other => other.clone(),
        };
        let wait = ast::Stmt::EventCtrl {
            ctrl: stripped,
            body: None,
            span: gspan,
        };
        let not_guard = ast::Expr {
            kind: ast::ExprKind::Unary {
                op: ast::UnOp::LogNot,
                operand: Box::new(guard),
            },
            span: gspan,
        };
        let stmts = vec![
            wait.clone(),
            ast::Stmt::While {
                cond: not_guard,
                body: Box::new(wait),
                span: gspan,
            },
        ];
        self.lower_stmt(
            b,
            &ast::Stmt::Block {
                label: None,
                decls: Vec::new(),
                stmts,
                span: gspan,
            },
        );
    }

    /// G7: rewrite `always @(edge sig iff g) S` to `always @(edge sig) if (g) S` — the
    /// IR sensitivity has no guard slot, so the guard rides as a body `if`. Strips the
    /// `iff` from the sensitivity (so the recursion in `lower_proc_block` does not
    /// re-desugar). `None` for the common no-`iff` case (and after a multi-term loud).
    pub(crate) fn desugar_event_iff(
        &mut self,
        p: &ast::ProceduralBlock,
    ) -> Option<ast::ProceduralBlock> {
        let sens = p.sensitivity.as_ref()?;
        let guard = self.event_iff_guard(sens)?;
        let ast::Sensitivity::List(terms) = sens else {
            return None;
        };
        let stripped = ast::Sensitivity::List(vec![ast::EventExpr {
            iff: None,
            ..terms[0].clone()
        }]);
        Some(ast::ProceduralBlock {
            kind: p.kind,
            sensitivity: Some(stripped),
            body: Box::new(ast::Stmt::If {
                cond: guard,
                then_s: p.body.clone(),
                else_s: None,
                span: p.span,
                assertion: None,
            }),
            span: p.span,
        })
    }

    // ── sensitivity mapping ────────────────────────────────────────
    /// `ProcKind` + AST `Sensitivity` → `ir::Sensitivity`. Classification:
    /// any explicit edge ⇒ `Edge`; all bare ⇒ `Level`; `always_ff` forces
    /// `Edge`; `@(*)` ⇒ `Level` and `always_comb` ⇒ `Comb` (read-set inference
    /// deferred — empty edges, no error); `always_latch` ⇒ `Latch`; `initial`
    /// and an `always` with no header (self-timed or inert) ⇒ `Initial`. `kind` is
    /// the block's lane ([`always_ff_lane`]): an `always_ff` that satisfies
    /// §9.2.2.4 with no header, or with `@*`, arrives as `Always`.
    ///
    /// So `Comb` / `Latch` mean exactly `always_comb` / `always_latch`: the
    /// processes IEEE 1800 §9.2.2.2 gives an implicit time-zero pass, which the
    /// scheduler holds until the time-zero Active region has drained
    /// (`Scheduler::arm_processes_after_seed`). A combinational UDP is not one of
    /// them: `hdl-parser`'s `udp_table.rs` lowers it to an `initial` plus an
    /// `always @(inputs)`.
    pub(crate) fn lower_sensitivity(
        &mut self,
        kind: ast::ProcKind,
        sens: Option<&ast::Sensitivity>,
        body: &ast::Stmt, // M-C: inspect body for in-body timing on bare `always`
    ) -> ir::Sensitivity {
        use ast::ProcKind::*;
        match kind {
            // P2-E `final`: Initial-shaped in the frozen IR (no sensitivity
            // variant exists and none is needed) — the engine SKIPS arming it
            // via the final_procs side table and runs it at end of simulation.
            Initial | Final => ir::Sensitivity {
                kind: ir::SensKind::Initial,
                edges: Vec::new(),
            },
            AlwaysComb => ir::Sensitivity {
                kind: ir::SensKind::Comb,
                edges: Vec::new(),
            },
            AlwaysLatch => ir::Sensitivity {
                kind: ir::SensKind::Latch,
                edges: Vec::new(),
            },
            AlwaysFf => self.classify_event_list(sens, /* force_edge = */ true),
            Always => match sens {
                None => {
                    if stmt_has_timing(body) {
                        // Legal self-timed `always` (clock generator). The body's
                        // own #/@ drives time; the process re-runs (forever-wrapped
                        // in lower_proc_block, keyed on `ProcKind`, not on this
                        // kind). It starts in the first time-0 batch like an
                        // `initial` and never re-arms (its body never returns), so
                        // it is `Initial`, not `Comb`: `Comb` is the `always_comb`
                        // kind, whose time-0 pass waits for the first batch
                        // (§4.5.584). Every scheduling consumer treated `Comb`
                        // with empty edges and `Initial` alike (seeded in batch 1,
                        // no waiter, no re-arm, empty read sets); the one reader
                        // that tells them apart, levelize's `fusion_candidates`
                        // (`kind == Comb`), feeds only the `#[ignore]`d
                        // `perf_baseline` data. Measured: no self-timed `always`
                        // cell and no corpus row moved.
                        ir::Sensitivity {
                            kind: ir::SensKind::Initial,
                            edges: Vec::new(),
                        }
                    } else {
                        // Truly unschedulable: warn (non-fatal) but still emit a
                        // valid (inert) process rather than killing the whole IR.
                        // Its body runs once in the first time-0 batch and is
                        // never re-armed (no edges): `Initial`, as above.
                        self.warn(
                            "always with neither @(...) nor in-body timing is \
                             unschedulable; lowered as an inert process",
                        );
                        ir::Sensitivity {
                            kind: ir::SensKind::Initial,
                            edges: Vec::new(),
                        }
                    }
                }
                // ⭐⭐ `always @*` is LEVEL, not Comb — and the whole difference
                // is the time-zero arm. IEEE 1800 §9.2.2.2 gives `always_comb`
                // (and `always_latch`) an implicit execution at time zero;
                // `always @*` has none — it waits for its inferred read set to
                // change, exactly like `always @(a or b)` does.
                //
                // Every other consumer already treats the three alike: the
                // scheduler registers Level, Comb and Latch with the SAME level
                // waiter over `sensitivity.edges`, and the read set is filled
                // from `comb_inferred_procs`, a list of process ids that does not
                // consult this kind. So this is a one-word change with no IR
                // shape change and no `format_version` move.
                //
                // ⚠️ MEASURED, not reasoned: `reg a = 0; always @* out = a;`
                // left `out` at **x** in iverilog and **0** in vita, because
                // nothing ever changes `a` so the block must never run. That
                // 0-for-x is what made `axi_register_wr`'s `m_axi_awvalid_next`
                // definite, and it is every one of the 29 x-cycles by which
                // verilog-axi's digest differed from the oracle's (ROADMAP §2-N).
                //
                // ⚠️ The `None` arm above is `Initial` on purpose: a self-timed
                // `always` with in-body `#`/`@` is a clock generator and MUST
                // start in the first time-0 batch, or nothing in the design ever
                // moves.
                Some(ast::Sensitivity::Star) => ir::Sensitivity {
                    kind: ir::SensKind::Level,
                    edges: Vec::new(),
                },
                Some(s @ ast::Sensitivity::List(_)) => {
                    self.classify_event_list(Some(s), /* force_edge = */ false)
                }
            },
        }
    }

    /// Map a `Sensitivity::List` to Edge-or-Level. `force_edge` (always_ff) pins
    /// the kind to Edge. Determinism: edges appended in source order.
    pub(crate) fn classify_event_list(
        &mut self,
        sens: Option<&ast::Sensitivity>,
        force_edge: bool,
    ) -> ir::Sensitivity {
        // N4: a bare `@(cb)` where `cb` names a clocking block lowers to the
        // clocking event (`@(posedge clk)`). Recurse with the substituted event.
        if let Some(ev) = self.clocking_event_subst(sens) {
            let mut s = self.classify_event_list(Some(&ev), force_edge);
            for et in &mut s.edges {
                et.net = self.clocking_event_net(et.net);
            }
            return s;
        }
        let list = match sens {
            Some(ast::Sensitivity::List(l)) => l.as_slice(),
            Some(ast::Sensitivity::Star) | None => {
                // The `Edge` half is reached only by an `always_ff` that
                // `check_always_ff_timing` has refused (`VITA-E3061`): `always_ff_lane`
                // sends every header-less or `@*` block that satisfies §9.2.2.4 to the
                // `always` lane, so the refusal is the one diagnostic here.
                //
                // The `Comb` half is dead, by caller census (§4.5.584): the
                // `always_ff` caller forces an edge, the `always @(…)` caller
                // passes a list, and the clocking substitution passes a clocking
                // block's parsed event. Were it reached, `Comb` would give the
                // process `always_comb`'s implicit time-zero pass.
                return ir::Sensitivity {
                    kind: if force_edge {
                        ir::SensKind::Edge
                    } else {
                        ir::SensKind::Comb
                    },
                    edges: Vec::new(),
                };
            }
        };
        let any_edge = force_edge || list.iter().any(|ev| !matches!(ev.edge, ast::Edge::NoEdge));
        // §9.4.2, in two passes because the LEVEL rule is a property of the LIST, not
        // of a term (see below).
        //
        // Pass 1 sorts the terms. An EDGE term on a CONSTANT is dropped outright —
        // [`Self::event_term_never_wakes`], `armed_before_t0 = true` because this is
        // the process-header lane. A NON-EDGE term on a constant is held aside
        // ([`Self::header_level_term_is_const`]); everything else is LIVE.
        let mut live: Vec<&ast::EventExpr> = Vec::new();
        let mut const_level: Vec<&ast::EventExpr> = Vec::new();
        for ev in list {
            if self.event_term_never_wakes(ev, /* armed_before_t0 = */ true) {
                continue;
            }
            if self.header_level_term_is_const(ev) {
                const_level.push(ev);
            } else {
                live.push(ev);
            }
        }
        // Pass 2. A level list naming a constant reaches here only when the time-0
        // lane (`const_level_header.rs`) declined it: an edge term beside it (the
        // oracles split at time 0), a body that can suspend (split), an `iff` guard,
        // `always_ff`, a synthesized process. ALONE, the constant term is refused. Beside a LIVE term it is
        // dropped and the rest armed, exactly as the EDGE lane does, or the refusal
        // swallows the live sibling (MEASURED: `generate … localparam int V = 99;
        // always @(V or W)` with `W` a real net was refused whole where all three
        // tools run it). The dropped term's time-0 run is the answer of the oracle
        // that does not run it: verilator for a suspending body, iverilog for an edge.
        let mut edges = Vec::new();
        if live.is_empty() {
            for ev in const_level {
                self.error_header_level_const(ev);
                edges.push(ir::EdgeTerm {
                    net: POISON_NET,
                    kind: map_edge(ev.edge),
                });
            }
        } else {
            edges = self.header_live_edges(&live, any_edge);
        }
        ir::Sensitivity {
            kind: if any_edge {
                ir::SensKind::Edge
            } else {
                ir::SensKind::Level
            },
            edges,
        }
    }

    /// Is this a PROCESS-HEADER NON-EDGE term whose head binds a constant — bare,
    /// selected with provably constant indices (`K[0]`, `K[3:0]`) or package-scoped
    /// (`p::C`)? Asked through [`Self::expr_head_binds_constant_strict`], the twin
    /// the time-0 lane admits with, so the two cannot disagree about which term is a
    /// constant; a term it does not prove stays live (loud for a level select).
    /// PURE: the caller decides whether to refuse, because that is a property of the
    /// whole LIST (a constant level term beside a live one is dropped, not refused).
    ///
    /// MEASURED on the lists the time-0 lane declines, where selects and `p::C` were
    /// refused as nets: beside a live term with a `#1` body (`@(K[0] or clk)`,
    /// `@(K[3:0] or clk)`, `@(p::C or clk)`) iverilog also runs at time 0 and
    /// verilator does not — dropping lands on verilator, like the bare `K`; beside an
    /// edge term (`@(K[0] or posedge clk)`, `@(p::C or posedge clk)`) verilator also
    /// runs at time 0 and iverilog does not — dropping lands on iverilog.
    pub(crate) fn header_level_term_is_const(&self, ev: &ast::EventExpr) -> bool {
        matches!(ev.edge, ast::Edge::NoEdge) && self.expr_head_binds_constant_strict(&ev.expr)
    }

    /// Arm the LIVE terms of a process-header list — the one spelling
    /// `classify_event_list` and the time-0 lane (`const_level_header.rs`) share.
    pub(crate) fn header_live_edges(
        &mut self,
        live: &[&ast::EventExpr],
        any_edge: bool,
    ) -> Vec<ir::EdgeTerm> {
        let mut edges = Vec::with_capacity(live.len() + 1);
        for ev in live {
            let net = self.sens_event_net(&ev.expr, any_edge);
            edges.push(ir::EdgeTerm {
                net,
                kind: map_edge(ev.edge),
            });
        }
        edges
    }

    /// The BARE single-segment name at an event term's head, with its span —
    /// parentheses pierced, a select NOT (see `header_level_term_is_const`).
    pub(crate) fn event_bare_head(e: &ast::Expr) -> Option<(&str, ast::Span)> {
        match &e.kind {
            ast::ExprKind::Paren { inner } => Self::event_bare_head(inner),
            ast::ExprKind::Ident(path) => match path.segments.as_slice() {
                [seg] => Some((seg.name.as_str(), path.span)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Can this event-control term NEVER wake its process, because the value it
    /// names can never change? That is "its head binds a CONSTANT" — a parameter /
    /// localparam / genvar / enum label, selected or not — with ONE measured
    /// exception, `armed_before_t0`.
    ///
    /// IEEE 1800 §9.4.2: an event control waits for a CHANGE in the expression. A
    /// constant has none, so an EDGE term on one fires never: MEASURED, iverilog
    /// 13.0 and verilator 5.052 both print only `DONE` for `always @(posedge K[0])`,
    /// `always @(posedge K)`, `always @(negedge K)` and for the in-body
    /// `initial begin @(posedge K); $display("NEVER"); end`. vita had no constant
    /// path here at all: the bit-select arm below refused `@(posedge K[0])` as a
    /// non-LSB select (E3009, because `lsb_bitselect_net` declines a name that is
    /// not a net) and the bare-ident arm sent `@(posedge K)` to `resolve_net` as an
    /// undeclared net (E3010). Routing the SHADOWED spelling through
    /// `lookup_net_unshadowed` turned that pre-existing FALSE LOUD into a REGRESSION
    /// on a design that had run (`generate … localparam int V = 99;` shadowing
    /// `logic [7:0] V`), so the close is the constant path itself, which retires the
    /// shadowed cell and both unshadowed twins at once.
    ///
    /// ⚠️ `armed_before_t0` — a PROCESS-HEADER sensitivity (`always @(…)`) is armed
    /// before the time-zero settle, and a NON-EDGE term there fires ONCE at time 0
    /// even on a constant: MEASURED `always @(K) $display("EDGE at %0t", $time)` →
    /// `EDGE at 0` in BOTH oracles, and `always @(K or clk)` → `EDGE at 0` then
    /// `EDGE at 1`. The IN-BODY `@(K)` is reached after that settle and fires never
    /// (both oracles print `DONE` alone), which is why the flag is a parameter and
    /// not a property of the expression. The header list's "once at time 0, then
    /// never" run is `const_level_header.rs`, which keeps the header process and
    /// replaces its constant terms with an edge on an internal time-0 pulse net.
    ///
    /// The term is DROPPED from the sensitivity rather than refused, so a mixed list
    /// (`@(posedge K or posedge clk)`) still arms on the live term — one constant
    /// term must not silence its siblings (MEASURED: `EDGE at 1` + `DONE`, all three
    /// tools).
    ///
    /// ⚠️ Constant-ness is asked of the HEAD through [`Self::expr_head_binds_constant`],
    /// the one funnel the lowering itself uses, so classifier and lowering cannot
    /// disagree under shadowing. `pkg::K` answers from the package's constant maps.
    /// A head that is neither (an operator, a call) answers `false` and keeps
    /// whatever diagnostic it had — the conservative side, since `true` stands a
    /// rule down.
    pub(crate) fn event_term_never_wakes(
        &self,
        ev: &ast::EventExpr,
        armed_before_t0: bool,
    ) -> bool {
        if armed_before_t0 && matches!(ev.edge, ast::Edge::NoEdge) {
            return false;
        }
        self.expr_head_binds_constant(&ev.expr)
    }

    /// Resolve an event-control expr to the net it senses. Supported: a bare
    /// signal name (or parenthesized one), and — only in an EDGE-sensitive list
    /// (`edge_ctx`) — a CONSTANT bit-select whose selected bit IS the net's LSB
    /// (packed bit 0). The engine's EDGE model checks bit 0 only, so
    /// `@(posedge clk[lsb])` arms identically to `@(posedge clk)` (IEEE: vector
    /// posedge tracks the LSB). LEVEL sensitivity, by contrast, fires on a
    /// WHOLE-NET change, so a level bit-select (`@(clk[0])`) is NOT representable
    /// (mapping it to the net over-triggers on sibling-bit changes) → rejected.
    /// Everything else (non-LSB bit, part-select, variable/non-const index, array
    /// element, multi-dim packed select, computed base) needs per-bit tracking we
    /// lack → LOUD reject (E3009), NOT a silent POISON_NET that would index
    /// `net_to_edge[u32::MAX]` and panic the scheduler (`error` sets `had_error`,
    /// so the IR is discarded and sim-engine is never reached).
    pub(crate) fn sens_event_net(&mut self, e: &ast::Expr, edge_ctx: bool) -> u32 {
        match &e.kind {
            ast::ExprKind::Ident(path) => {
                // N4: a multi-segment `@(u0.cb)` whose LAST segment names a clocking
                // block is a CROSS-HIERARCHY clocking-event control — give an accurate
                // event-control message (not the lvalue/hier-WRITE text `resolve_net`
                // would emit). The cross-hier VALUE read `u0.cb.sig` IS supported; an
                // in-module `@(cb)` IS supported; cross-hier event wakeup is not (the
                // clocking-event table is keyed by bare module-local name).
                if path.segments.len() > 1
                    && path
                        .segments
                        .last()
                        .is_some_and(|s| self.all_clocking_names.contains(&s.name))
                {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a cross-hierarchy clocking-event control `@(inst.cb)` is unsupported \
                         in this subset (the cross-hierarchy value read `inst.cb.sig` and an \
                         in-module `@(cb)` event are supported)",
                    );
                    return POISON_NET;
                }
                // R28 9-A: an unresolved MULTI-segment path here is a hierarchical name
                // in an EVENT CONTROL, and `resolve_net`'s message for that case names
                // an lvalue ("a hierarchical name in this lvalue context … a whole-net
                // hierarchical write `tb.dut.x = …` is supported; a hierarchical
                // element/part-select write is a follow-on"). An event control is not an
                // lvalue and the design contains no hierarchical write, so the reader is
                // sent looking for an assignment that does not exist — the reporter
                // spent significant time on exactly that, on a foundry ADC model whose
                // `always @(\`TOP.a_uVDC.RTRIM_I)` is the only site. Same defect class as
                // the N4 clocking arm just above, and the same fix: when a caller knows
                // the context, it owns the message. The resolution question is asked
                // with `lookup_dotted_net` — `resolve_net`'s own predicate, not a copy.
                // ENG-1b: a clocking item that has no holder, refused by name.
                if let Some(i) = self.clk_refused_path(path) {
                    self.report_clk_refused(i, Some(path.span), &self.lex.scope_carry());
                    return POISON_NET;
                }
                if path.segments.len() > 1 && self.lookup_dotted_net(path).is_none() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "a hierarchical name (`{}`) in an EVENT CONTROL is unsupported \
                             in this subset — reading it is supported, so `@(*)` over a \
                             local copy works: `always @(*) local = {};` then trigger on \
                             `local`. (This is a sensitivity-registration limit, not a \
                             name-resolution one.)",
                            path.segments
                                .iter()
                                .map(|s| s.name.as_str())
                                .collect::<Vec<_>>()
                                .join("."),
                            path.segments
                                .iter()
                                .map(|s| s.name.as_str())
                                .collect::<Vec<_>>()
                                .join("."),
                        ),
                    );
                    return POISON_NET;
                }
                let n = self.resolve_net(path);
                if self.is_dyn_handle_net(n) || self.is_string_net(n) {
                    // v5 ⑥/v7: handles carry no dirty channel — they can
                    // never wake a process (design §4).
                    self.error(
                        MsgCode::ElabUnsupported,
                        "a dynamic-storage handle cannot appear in an event control",
                    );
                }
                n
            }
            // `@(pkg::sig)` — an explicitly scoped package variable in an event
            // control. A package variable is ONE shared net per elaboration, so
            // `pkg::sig` resolves to the SAME net the imported bare `@(sig)` arms
            // on (iverilog-pinned). A package CONSTANT never reaches here (the header
            // lane holds it aside, the in-body lane drops it), so `None` is an unknown
            // symbol → loud.
            ast::ExprKind::PkgScoped { .. } => match self.pkg_scoped_var_net(e) {
                Some(n) => {
                    if self.is_dyn_handle_net(n) || self.is_string_net(n) {
                        self.error(
                            MsgCode::ElabUnsupported,
                            "a dynamic-storage handle cannot appear in an event control",
                        );
                    }
                    n
                }
                None => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "an event control `@(pkg::name)` must name a package variable or \
                         constant, and this name is neither",
                    );
                    POISON_NET
                }
            },
            ast::ExprKind::Paren { inner } => self.sens_event_net(inner, edge_ctx),
            // A select of a constant whose index is provably LIVE (`K[i]` with a net
            // `i` that is not a constant parameter, `ident_route.rs::
            // index_provably_live`): no lane drops it, it changes when `i` does, and
            // no waiter here tracks an index.
            ast::ExprKind::BitSelect { .. }
            | ast::ExprKind::PartSelect { .. }
            | ast::ExprKind::IndexedPart { .. }
                if self.const_select_with_live_index(e) =>
            {
                let term = event_term_text(e);
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "an event control on `{term}`, a select of a constant indexed by a \
                         net that can change, is not supported: its value changes when the \
                         index changes, and vita's event waits track nets, not an index"
                    ),
                );
                POISON_NET
            }
            ast::ExprKind::BitSelect { base, index } => {
                if edge_ctx {
                    if let Some(net) = self.lsb_bitselect_net(base, index) {
                        return net; // == the bare-ident net id: bit0 edge is exact
                    }
                    self.error(
                        MsgCode::ElabUnsupported,
                        "edge event-control bit-select must select the net's LSB with a constant \
                         index (non-LSB / part-select / variable index / array / packed need \
                         per-bit edge tracking)",
                    );
                    return POISON_NET;
                }
                self.level_select_or_refuse(e)
            }
            ast::ExprKind::PartSelect { .. } | ast::ExprKind::IndexedPart { .. } if !edge_ctx => {
                self.level_select_or_refuse(e)
            }
            _ => {
                self.error(
                    MsgCode::ElabUnsupported,
                    "event control must be a bare signal name or a constant LSB bit-select",
                );
                POISON_NET
            }
        }
    }

    /// A level event control on a select: the derived net, or the refusal that says
    /// which part of the select vita cannot watch.
    fn level_select_or_refuse(&mut self, e: &ast::Expr) -> u32 {
        // A select of a CONSTANT reaches here only when the header lane could not
        // prove its index constant (`K[$clog2(P)]`, `K[f1(1)]`, `K[SP.a]`). A derived
        // net would run the process once at time 0 — iverilog's side of the split
        // the time-0 lane refuses for a bare constant with a suspending body
        // (`always @(K) begin #1 … end`: iverilog runs it at 0, verilator does not).
        if self.expr_head_is_constant(e) {
            self.error(
                MsgCode::ElabUnsupported,
                "a level (non-edge) event control on a select of a constant whose index \
                 vita cannot prove constant is not supported: whether it runs once at time 0 \
                 depends on the body, and the oracles split",
            );
            return POISON_NET;
        }
        if !self.event_select_indices_constant(e) {
            self.error(
                MsgCode::ElabUnsupported,
                "a level (non-edge) event control on a select with a variable index is not \
                 supported: vita would wake the process at time 0 where the selected value \
                 did not change; wait on the whole variable, or copy the select into a \
                 variable in an `always @*` block and wait on that",
            );
            return POISON_NET;
        }
        if let Some(net) = self.level_select_net(e) {
            return net;
        }
        self.error(
            MsgCode::ElabUnsupported,
            "a level (non-edge) event control on a select of a dynamic-storage handle, a \
             string, a subroutine's automatic local or through a function call is not \
             supported: vita watches a select through a net it derives at module scope",
        );
        POISON_NET
    }

    /// Is every index of this select chain a constant — `n[0]`, `n[3:2]`, `n[I+:2]`
    /// over a localparam `I`, `a[1]`, `a[1][0]` — so the derived net is a copy of
    /// fixed bits? Asked of the AST through the constant folder the lowering uses,
    /// before anything is lowered.
    fn event_select_indices_constant(&self, e: &ast::Expr) -> bool {
        let c = |x: &ast::Expr| self.const_eval_in_scope(x).is_some();
        match &e.kind {
            ast::ExprKind::Paren { inner } => self.event_select_indices_constant(inner),
            ast::ExprKind::Ident(_) | ast::ExprKind::PkgScoped { .. } => true,
            ast::ExprKind::BitSelect { base, index } => {
                c(index) && self.event_select_indices_constant(base)
            }
            ast::ExprKind::PartSelect { base, msb, lsb } => {
                c(msb) && c(lsb) && self.event_select_indices_constant(base)
            }
            ast::ExprKind::IndexedPart {
                base,
                offset,
                width,
                ..
            } => c(offset) && c(width) && self.event_select_indices_constant(base),
            _ => false,
        }
    }

    /// IEEE 1800 §9.4.2: a LEVEL event control waits for a change in the VALUE of its
    /// expression. For a select (`@(n[0])`, `@(n[3:2])`, `@(n[I+:2])`, `@(a[1])`,
    /// `@(a[1][0])`, `@(n[i])`) that value is not any net's, and the level wait fires
    /// on any change of the nets it names — the whole variable, including bits
    /// outside the selection. So vita derives one: `$ia_tmp$<n>` (a `logic` the
    /// VCD/FST writer drops) driven by `assign $ia_tmp$<n> = <select>;`, and the
    /// waiter watches that net. The continuous assign re-evaluates when the base or
    /// a variable index changes and moves the net only when the selected value does,
    /// which is both oracles' rule after time 0: other bits, other elements and a
    /// same-value write wake nothing, and a same-process glitch (`n = 1; n = 0;`)
    /// is invisible because the derived value settles after the writer yields. A
    /// constant slice or word of flat storage is a copy net (`sim_engine::alias`),
    /// so time 0 invents no transition (iverilog; verilator runs every header level
    /// `always` at time 0). A select's waiter and a whole-net waiter of the same
    /// change resume in declaration order, verilator's order; iverilog resumes the
    /// select's waiter second (ROADMAP "Oracle splits"). A hierarchical base reads
    /// through the deferred-hierarchy placeholder every continuous assign uses.
    ///
    /// `None` when the select cannot be copied at module scope: a read of a
    /// dynamic-storage handle or a string (no dirty channel), of a frame-local
    /// (an automatic subroutine's slot), or through a frame function call in an
    /// index. The caller keeps those loud.
    ///
    /// ⚠️ A VARIABLE index (`@(n[i])`, `@(a[j])`) is refused by the caller before
    /// this runs. Its derived net computes rather than moves bits, so it is not a
    /// copy net, and the time-0 settle moves it off `z` to the select's value —
    /// a transition that woke the process at time 0 where §9.4.2 and iverilog do
    /// not (the expression had that value before the process started waiting;
    /// MEASURED on `n[i]` / `a[j]` over declaration-initialized and 2-state
    /// sources). ROADMAP §3.b `level-select-var-index`.
    pub(crate) fn level_select_net(&mut self, e: &ast::Expr) -> Option<u32> {
        let rhs = self.lower_expr(e);
        let w = self
            .value_shape(rhs)
            .bits
            .pre(PreTag::Q009)
            .filter(|&w| w > 0)?;
        let mut reads = std::collections::BTreeSet::new();
        let mut calls = Vec::new();
        self.collect_expr_reads_calls(rhs, &mut reads, &mut calls);
        if !calls.is_empty()
            || reads.iter().any(|&n| {
                self.net_is_frame_local(n) || self.is_dyn_handle_net(n) || self.is_string_net(n)
            })
        {
            return None;
        }
        // ENG-1b: the holder takes the SELECTED storage's type. An element of a
        // `real` array is a `real` holder — an integral one woke on `round()` of the
        // element (`0.5` -> `0.75` was no change) — and `sim_engine::alias`'s
        // `real_move` makes it a copy net at time 0 like the integral one. A bit or
        // part select is integral bits. A hierarchical select's placeholder is typed
        // by the shape recorded at its creation, which its resolution verifies
        // (`verify_hier_sel_shape`); an unrecorded one has no width and never gets here.
        let held = match self.exprs.get(rhs as usize) {
            Some(ir::Expr::Signal { net, word }) => self.held_of_storage(*net, word.is_some()),
            _ => Held::Integral,
        };
        let real = match held {
            Held::Real => true,
            Held::Integral => false,
            Held::Deferred if self.hier_shape(rhs).is_some_and(|s| !s.real) => false,
            Held::String | Held::NoHolder(_) | Held::Deferred => return None,
        };
        // A `logic` holder, not a wire: the copy-net rule gives a copy its sources'
        // movement only where its OWN storage moved, and the time-0 answer then
        // depends on the default it starts from. From `x`, copying the all-x bits of
        // a source that moved elsewhere is no move (`@(bus[0])` beside a constant
        // `bus[1]`: iverilog wakes nothing) and copying a `z` is one (`@(vv[0])` on
        // `2'b1z`: iverilog wakes once) — MEASURED; a wire's `z` default inverted
        // both, the recorded `wire s = vv[0]` class.
        let net = self.nets.len() as u32;
        if real {
            self.add_typed_holder(&format!("$ia_tmp${net}"), Held::Real);
        } else {
            self.add_net(
                &format!("$ia_tmp${net}"),
                ir::NetVar {
                    kind: ir::NetKind::Logic,
                    width: w,
                    msb: w - 1,
                    lsb: 0,
                    signed: false,
                    array_len: 1,
                    dir: ir::PortDir::Internal,
                    init: default_init(ast::NetVarKind::Logic, w),
                },
            );
        }
        if self.nets.len() as u32 == net {
            return Some(POISON_NET); // the net arena cap refused it (already loud)
        }
        self.push_cont_assign(
            ir::ContAssign {
                lhs: whole_net_lvalue(net),
                rhs,
                delay: None,
            },
            LEVEL_SELECT_KIND,
            Some(e.span),
            // §5.2 Q-WEXTPOS C2: a synthesized net no write-view reader prints.
            None,
        );
        Some(net)
    }

    /// The net an `@(cb)` waits for, given the net of the clocking block's clock.
    ///
    /// `@(cb)` is not `@(posedge clk)`: the clocking block triggers its own event in
    /// the Observed region, after it has updated its samples (IEEE 1800-2017 §14.13),
    /// so a wait that begins in the time step of the clock edge, after the edge, still
    /// takes it. `@(negedge clk); #5; @(cb);` goes on at the edge the `#5` ended on
    /// (verilator 5.052; iverilog has no clocking blocks) where `@(posedge clk)` waits
    /// for the next. So the event gets a net of its own, `assign $ia_tmp$<n>[0] =
    /// clk;`, which moves in the settle after the batch that moved the clock.
    ///
    /// Bit 0 of TWO bits, on purpose: a driver of a part is not a second name for its
    /// source, so no wait brings this net forward to the clock
    /// (`sim_engine::alias::ArmCopies`), while it is still a move of bits and takes
    /// the clock's time-0 status (`alias::copy_nets`).
    fn clocking_event_net(&mut self, clk: u32) -> u32 {
        if clk == POISON_NET {
            return clk;
        }
        if let Some(&n) = self.clocking_event_nets.get(&clk) {
            return n;
        }
        let net = self.nets.len() as u32;
        self.add_net(
            &format!("$ia_tmp${net}"),
            ir::NetVar {
                kind: ir::NetKind::Logic,
                width: 2,
                msb: 1,
                lsb: 0,
                signed: false,
                array_len: 1,
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Logic, 2),
            },
        );
        if self.nets.len() as u32 == net {
            return POISON_NET; // the net arena cap refused it (already loud)
        }
        let whole = self.push_expr(ir::Expr::Signal {
            net: clk,
            word: None,
        });
        let (zero, one) = (self.const_u32_expr(0, 32), self.const_u32_expr(1, 32));
        let rhs = if self.nets[clk as usize].width == 1 {
            whole
        } else {
            self.push_expr(ir::Expr::Select {
                base: whole,
                offset: zero,
                width: one,
                kind: ir::SelKind::PartIdxUp,
            })
        };
        self.push_cont_assign(
            ir::ContAssign {
                lhs: ir::Lvalue {
                    chunks: vec![ir::LvalChunk {
                        net,
                        word: None,
                        offset: Some(zero),
                        width: Some(one),
                        kind: ir::SelKind::PartIdxUp,
                    }],
                },
                rhs,
                delay: None,
            },
            LEVEL_SELECT_KIND,
            None,
            None,
        );
        self.clocking_event_nets.insert(clk, net);
        net
    }

    // ── in-body @(...) / wait → WaitCause; #delay → (amount, region) ─
    /// In-body `@(...)` → ONE `WaitCause`. Single edge term → `Edge`; all bare →
    /// `Level`; multi-edge → ERROR (the frozen `WaitCause::Edge` carries one term;
    /// silently waiting on the FIRST term only changed wake semantics — P1-4).
    /// `@(*)` is handled by the `EventCtrl` arm (read-set patch), not here.
    pub(crate) fn lower_event_wait_cause(&mut self, ctrl: &ast::Sensitivity) -> ir::WaitCause {
        // N4: in-body `@(cb)` → the clocking event (`@(posedge clk)`).
        if let Some(ev) = self.clocking_event_subst(Some(ctrl)) {
            let mut cause = self.lower_event_wait_cause(&ev);
            if let ir::WaitCause::Edge { net, .. } = &mut cause {
                *net = self.clocking_event_net(*net);
            }
            return cause;
        }
        match ctrl {
            ast::Sensitivity::Star => {
                unreachable!("in-body @(*) is lowered by the EventCtrl arm")
            }
            ast::Sensitivity::List(list) => {
                // Same rule as the process-header lane (`classify_event_list`), with
                // `armed_before_t0 = false`: this wait is reached AFTER the time-zero
                // settle, so a non-edge constant term fires never here too (measured,
                // both oracles). A term that can never wake is dropped before anything
                // else is decided, so an all-constant `@(…)` becomes `Level { nets: [] }`
                // — the shape an in-body `@(*)` with an empty read set already takes,
                // which the engine never wakes. Dropping FIRST also keeps a constant
                // term from counting toward the multi-term edge refusal below.
                let live: Vec<&ast::EventExpr> = list
                    .iter()
                    .filter(|ev| {
                        !self.event_term_never_wakes(ev, /* armed_before_t0 = */ false)
                    })
                    .collect();
                let n_edges = live
                    .iter()
                    .filter(|ev| !matches!(ev.edge, ast::Edge::NoEdge))
                    .count();
                if n_edges > 0 {
                    if live.len() > 1 {
                        self.error(
                            MsgCode::ElabUnsupported,
                            "multi-term in-body edge wait is unsupported in v1 \
                             (the IR carries a single edge term; move it to a \
                             block-header sensitivity or split the wait)",
                        );
                    }
                    let ev = live
                        .iter()
                        .find(|ev| !matches!(ev.edge, ast::Edge::NoEdge))
                        .expect("n_edges>0 ⇒ at least one edge term");
                    ir::WaitCause::Edge {
                        net: self.sens_event_net(&ev.expr, true),
                        kind: map_edge(ev.edge),
                    }
                } else {
                    let nets = live
                        .iter()
                        .map(|ev| self.sens_event_net(&ev.expr, false))
                        .collect();
                    ir::WaitCause::Level { nets }
                }
            }
        }
    }

    /// `#delay` → `(amount, region)`. Since format_version 4 `amount` is the
    /// **ExprId of the raw delay value in module time units** — the engine
    /// evaluates it at suspension time and scales by the per-process
    /// multiplier (round(v × M); X/Z → 0, iverilog parity). A const `#5`
    /// simply folds to a Const expr, so const and runtime delays share one
    /// path. SD3: a delay that PROVABLY rounds to 0 ticks (`#0`, or a real
    /// under half a precision tick) marks `Inactive`; everything else —
    /// including runtime values that happen to be 0 — is `Active` and the
    /// engine's `ticks == 0` check supplies the inactive nudge at runtime.
    pub(crate) fn lower_delay(&mut self, d: &ast::Delay) -> (u32, ir::DelayRegion) {
        let mult = self.cur_time_mult;
        let Some(e) = d.values.first() else {
            // defensive: parser always supplies a value; treat as `#0`.
            let zero = self.lower_expr(&ast::Expr {
                kind: ast::ExprKind::IntLit {
                    kind: ast::IntLitKind::Decimal,
                    raw: "0".to_string(),
                    origin: LitOrigin::Elab,
                },
                span: ast::Span { lo: 0, hi: 0 },
            });
            return (zero, ir::DelayRegion::Inactive);
        };
        // min:typ:max picks typ — same branch const_delay_ticks used.
        let pick = match &e.kind {
            ast::ExprKind::MinTypMax { typ, .. } => typ.as_ref(),
            _ => e,
        };
        // §2 "Delays / events" ⓓ: a delay holding a TIME LITERAL is folded in the
        // DELAY domain first — the same `delay_ticks_in_scope` the structural lanes
        // (`assign #(…)`, a net delay, a gate) have used since §4.5.458/459. Before
        // this, the procedural lanes — a statement `#(…)`, a statement prefix, an
        // intra-assign `=`/`<=`, a task body, `always`, a `fork` arm — went straight
        // to `lower_expr`, which reaches `const_eval_in_scope`'s `TimeLit` arm; that
        // arm declines a literal whose unit is finer than the design precision, one
        // with a real numerator, and one that is not a whole multiple of the module's
        // time unit, so `#(2500ps);` under `1ns/1ns` was E3009 where both oracles
        // delay 3 ns. Measured over 6 timescales × 14 literals: 59 false-loud cells,
        // and the STRUCTURAL twin of every one of them was already right.
        //
        // ⚠️ Asked BEFORE `lower_expr`, not as a fallback when it declines. On this
        // class the integer lane does not merely decline — it ANSWERS WRONG, at exit
        // 0: `#(3ns / 2)` under `1ns/1ns` folds integer division to one unit where
        // both oracles delay 2, and `#(5ns / 2ns)` two where both delay 2.5. Eight
        // such cells were silent-wrong, not loud, and a fallback-on-`None` patch
        // would leave every one of them. `delay_ticks_in_scope`'s own comment records
        // the identical ordering decision for the structural lane.
        //
        // ⚠️ Gated on `expr_has_time_lit`, so every delay without a time literal —
        // which is every delay in the existing corpus — keeps the old two lines
        // byte-for-byte, region included. That gate IS the opt-in: `#(ZERO_PARAM)`
        // stays `Active` with the engine's runtime `ticks == 0` nudge.
        //
        // The amount the IR wants is MODULE TIME UNITS (the engine scales by the
        // per-process multiplier), so the folded tick count is divided back by
        // `mult` — which reproduces the structural lane's answer exactly, two-stage
        // rounding and all, instead of re-deriving it here where the two lanes of one
        // language construct could drift apart. An integral quotient stays an integer
        // literal so the 20 already-correct cells do not change shape.
        //
        // ⚠️ NEGATIVE delays are excluded, and that exclusion is a measurement, not
        // caution: `#(1ns - 5ns)` under `1ns/1ns` never fires in iverilog, never
        // fires in verilator, and never fired in the procedural lane before this —
        // three tools agreeing. `delay_ticks_in_scope` returns a `u32` and
        // `real_delay_ticks` CLAMPS a negative amount to 0, so routing one through
        // here would fire it immediately: a cell that matched both oracles turned
        // into one that matches neither. The sign has to be read in the units
        // domain, before the clamp, and a negative one falls through to the path
        // that was already right. (ROADMAP §2 "Delays / events" ⓒ still holds for
        // the STRUCTURAL lane, which does fire at 0 — that row is untouched here.)
        if Self::expr_has_time_lit(pick)
            && self.delay_units_in_scope(pick).is_some_and(|u| u >= 0.0)
        {
            if let Some(ticks) = self.delay_ticks_in_scope(pick) {
                let m = mult.max(1);
                let raw = if u64::from(ticks) % m == 0 {
                    (u64::from(ticks) / m).to_string()
                } else {
                    // Shortest round-tripping decimal; `parse_real_f64` is
                    // `str::parse::<f64>`, so this reads back bit-identical.
                    format!("{}", f64::from(ticks) / m as f64)
                };
                let kind = if raw.contains('.') {
                    ast::ExprKind::RealLit {
                        kind: ast::RealLitKind::Fixed,
                        raw,
                    }
                } else {
                    ast::ExprKind::IntLit {
                        kind: ast::IntLitKind::Decimal,
                        raw,
                        origin: LitOrigin::Elab,
                    }
                };
                let amount = self.lower_expr(&ast::Expr {
                    kind,
                    span: pick.span,
                });
                // A time literal that PROVABLY rounds to no ticks is `Inactive`, the
                // same rule `#0` and a sub-half-tick real already take.
                let region = if ticks == 0 {
                    ir::DelayRegion::Inactive
                } else {
                    ir::DelayRegion::Active
                };
                return (self.note_delay_unit(amount), region);
            }
        }
        let amount = self.lower_expr(pick);
        let region = if const_delay_ticks(pick, mult, self.cur_prec_mult) == Some(0) {
            ir::DelayRegion::Inactive
        } else {
            ir::DelayRegion::Active
        };
        (self.note_delay_unit(amount), region)
    }
}
