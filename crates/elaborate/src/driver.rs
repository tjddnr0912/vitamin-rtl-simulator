//! Elaborator construction, run/finish, diagnostics — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// A statement's location record while elaborating (the row of `Elaborator.stmt_locs`):
/// [`StmtLoc`]'s fields with the instance held as display text (`Shown`) ; it becomes a
/// `StmtLoc` at the hand-off (`api.rs`, through `scope_out`).
pub(crate) struct StmtLocRow {
    pub(crate) file: String,
    pub(crate) line: u32,
    pub(crate) col: u32,
    pub(crate) byte_start: u32,
    pub(crate) byte_end: u32,
    pub(crate) instance: Shown,
}

/// An instance's design-structure row while elaborating (the row of
/// `Elaborator.instances_info`): [`InstanceInfo`]'s fields with the path held as `Shown` ;
/// it becomes an `InstanceInfo` at the hand-off (`api.rs`, through `scope_out`).
pub(crate) struct InstanceRow {
    pub(crate) path: Shown,
    pub(crate) module: String,
    pub(crate) parent: Option<u32>,
}

impl<'s> Elaborator<'s> {
    pub(crate) fn new(sink: &'s dyn LogSink) -> Self {
        Self {
            sink,
            span_resolver: None,
            cur_span: None,
            had_error: false,
            error_count: 0,
            net_budget_blown: false,
            nets: Vec::new(),
            exprs: Vec::new(),
            consts: Vec::new(),
            cont_assigns: Vec::new(),
            whole_array_cas: Vec::new(),
            cont_var_multidriver_nets: BTreeSet::new(),
            cont_var: Default::default(),
            delayed_decl_nets: BTreeSet::new(),
            inline_elem_arrays: BTreeSet::new(),
            typedef_elem_arrays: BTreeSet::new(),
            packed_default_nets: BTreeMap::new(),
            pattern_targets: BTreeMap::new(),
            pattern_target_twice: BTreeSet::new(),
            design_inout_port: false,
            default_pattern_calls: BTreeSet::new(),
            inout_actual_exprs: Vec::new(),
            wired_and_nets: BTreeSet::new(),
            wired_or_nets: BTreeSet::new(),
            instances: Vec::new(),
            instances_info: Vec::new(),
            processes: Vec::new(),
            stmts: Vec::new(),
            symbols: Keyed::default(),
            bind_targets: BTreeMap::new(),
            const_dedup: BTreeMap::new(),
            array_dims: BTreeMap::new(),
            net_decl_neg_lsb: BTreeMap::new(),
            net_decl_asc_lsb: BTreeMap::new(),
            net_decl_range: BTreeMap::new(),
            file_directed_stmts: std::collections::BTreeSet::new(),
            bits_prescan: lexscope::NameMap::fr_new(),
            select_scope: None,
            local_decl_names: lexscope::NameSet::fr_new(),
            scoped_block_locals: lexscope::BlockNames::fr_new(),
            scoped_gather: Default::default(),
            scoped_gather_fed: std::collections::BTreeSet::new(),
            per_entry_block_locals: lexscope::BlockNames::fr_new(),
            timed_blocks: Default::default(),
            coalesced_block_locals: lexscope::NameSet::fr_new(),
            pkg_consts: BTreeMap::new(),
            pkg_types: BTreeMap::new(),
            pkg_enum_labels: BTreeMap::new(),
            pkg_const_meta: BTreeMap::new(),
            pkg_const_range: BTreeMap::new(),
            pkg_str_raw: BTreeMap::new(),
            pkg_wide_bits: BTreeMap::new(),
            pkg_real_val: BTreeMap::new(),
            pkg_funcs: BTreeMap::new(),
            pkg_own_funcs: BTreeMap::new(),
            pkg_own_tasks: BTreeMap::new(),
            pkg_fn_from: BTreeMap::new(),
            const_call_fn: std::cell::RefCell::new(None),
            const_text_at: std::cell::RefCell::new(None),
            const_unwritten: std::cell::RefCell::new(Vec::new()),
            enum_reads: Default::default(),
            respell: respell::Uses::default(),
            const_unwritten_base: std::cell::Cell::new(0),
            const_unwritten_live: std::cell::Cell::new(0),
            const_seed_reads: std::cell::RefCell::new(std::collections::BTreeSet::new()),
            dual: crate::escatom::DualLog::default(),
            frames: crate::frame_dual::FrameLog::default(),
            name_uses: crate::name_dual::NameLog::default(),
            pkg_tasks: BTreeMap::new(),
            cu_imports: Vec::new(),
            scope_imports: Vec::new(),
            final_procs: std::collections::BTreeSet::new(),
            t0_pulse: None,
            t0_decline: None,
            comb_inferred_procs: Vec::new(),
            rs: Default::default(),
            clocking_inputs: std::collections::BTreeSet::new(),
            clocking_commit: std::collections::BTreeMap::new(),
            clocking_outputs: std::collections::BTreeMap::new(),
            ca_delays: std::collections::BTreeMap::new(),
            ca_delay_exprs: std::collections::BTreeMap::new(),
            ca_zero_scope: std::collections::BTreeSet::new(),
            clocking_events: std::collections::BTreeMap::new(),
            default_clocking: None,
            default_disable_iff: None,
            clocking_hold_nets: std::collections::BTreeSet::new(),
            clocking_hold_names: std::collections::BTreeMap::new(),
            clk_refused: Vec::new(),
            deferred_captures: Vec::new(),
            automatic_local_nets: std::collections::BTreeSet::new(),
            const_param_nets: std::collections::BTreeMap::new(),
            lowering_decl_init: false,
            pkg_vars: std::collections::BTreeMap::new(),
            pkg_var_aliases: Keyed::default(),
            gen_loop_labels: KeyedSet::default(),
            gen_singleton_labels: KeyedSet::default(),
            gen_ctr: 0,
            genvar_decls: KeyedSet::default(),
            reported_bad_bounds: std::collections::BTreeSet::new(),
            reported_x_bounds: std::collections::BTreeSet::new(),
            edge_recs: Vec::new(),
            late_string_reps: Vec::new(),
            string_texts: std::collections::BTreeSet::new(),
            edge_index: std::collections::BTreeMap::new(),
            use_recs: Vec::new(),
            dead_arm_depth: 0,
            dead_selects: Vec::new(),
            undecided_placeholders: std::collections::BTreeSet::new(),
            error_placeholders: std::collections::BTreeSet::new(),
            fill_eids: std::collections::BTreeSet::new(),
            reported_dup_params: std::collections::BTreeSet::new(),
            reported_decl_collisions: std::collections::BTreeSet::new(),
            reported_timing_block_locals: std::collections::BTreeSet::new(),
            all_clocking_names: std::collections::BTreeSet::new(),
            anon_clocking_count: 0,
            func_metas: Vec::new(),
            frame_func_names: Vec::new(),
            subroutine_routes: SubroutineRoutes::new(),
            frame_keys: Vec::new(),
            frame_decl_locs: Vec::new(),
            funcs: Vec::new(),
            func_blocks: Vec::new(),
            frame_idx: BTreeMap::new(),
            task_frame_idx: BTreeMap::new(),
            frame_task_pending: Vec::new(),
            task_calls_proc: BTreeMap::new(),
            task_calls_func: BTreeMap::new(),
            frame_task_lowering: false,
            pending_task_calls: Vec::new(),
            pending_fork_modes: Vec::new(),
            pending_hier_task_calls: Vec::new(),
            array_dim_desc: BTreeMap::new(),
            dim_desc: BTreeMap::new(),
            intro_kind: BTreeMap::new(),
            rtn_stores: BTreeMap::new(),
            static_inits: Vec::new(),
            rtn_reach: BTreeMap::new(),
            two_state_heap_handles: BTreeSet::new(),
            real_elem_dyn_nets: BTreeSet::new(),
            string_elem_dyn_nets: BTreeSet::new(),
            size_cast_real_reported: false,
            held: None,
            probing: false,
            probe_kept: Vec::new(),
            signed_consts: std::collections::BTreeMap::new(),
            case_late: false,
            unpacked_array_nets: BTreeSet::new(),
            packed_dims: BTreeMap::new(),
            dyn_md_elem: BTreeSet::new(),
            dollar_subst: None,
            inside_name_use: None,
            array_iter: lexscope::IterName::fr_none(),
            array_iter_elem: None,
            array_iter_key: None,
            array_iter_index_base: 0,
            ifaces: BTreeMap::new(),
            nr: lexscope::Bindings::default(),
            iface_insts: Keyed::default(),
            iface_static_scoped: ScopeKeyed::new(),
            vif_handles: KeyedSet::default(),
            modport_readonly: KeyedSet::default(),
            lex: lexscope::Scopes::new(),
            cur_module: String::new(),
            cur_module_span: None,
            mod_cu: BTreeMap::new(),
            cur_cu: 0,
            module_facts: lexscope::NameMap::fr_new(),
            repl_zero_ok: false,
            params: Bound::new_empty(),
            enum_label_types: Keyed::default(),
            enum_label_prepass: Keyed::default(),
            array_const_vals: Keyed::default(),
            array_const_meta: Keyed::default(),
            pkg_array_const_vals: BTreeMap::new(),
            pkg_array_const_meta: BTreeMap::new(),
            array_param_overrides: Keyed::default(),
            param_meta: Bound::new_empty(),
            param_range: Bound::new_empty(),
            hier_param_range: Bound::new_empty(),
            str_param_raw: Bound::new_empty(),
            real_param_val: Bound::new_empty(),
            hoisted_block_local: Keyed::default(),
            frame_repeat_cnt: BTreeMap::new(),
            frame_case_tmp: BTreeMap::new(),
            frame_concat_tmp: BTreeMap::new(),
            frame_capture: BTreeMap::new(),
            cur_frame_owner: None,
            per_entry_in_scope: lexscope::NameSet::fr_new(),
            frame_fn_lowering: false,
            sformatf_expr_ok: false,
            string_array_elems: Keyed::default(),
            fixed_string_dyn: BTreeMap::new(),
            fixed_string_dyn_key: Keyed::default(),
            hier_params: Bound::new_empty(),
            hier_funcs: Keyed::default(),
            hier_tasks: Keyed::default(),
            hier_called_task_names: std::collections::BTreeSet::new(),
            md_return_fns: std::collections::BTreeSet::new(),
            gen_enum_carried: BTreeMap::new(),
            cond_census: lexscope::NameMap::fr_new(),
            hier_task_port_dirs: BTreeMap::new(),
            hier_body_write_callers: BTreeMap::new(),
            hier_body_write_refused: std::collections::BTreeSet::new(),
            defparams: ScopeKeyed::new(),
            inst_stack: Vec::new(),
            cur_inst: 0,
            func_table: BTreeMap::new(),
            const_func_table: BTreeMap::new(),
            const_fn_pkg: BTreeMap::new(),
            const_call_pkg: std::cell::RefCell::new(None),
            decl_arm: std::cell::RefCell::new(decl_scope::DeclArm::Off),
            decl_phase: std::cell::Cell::new(decl_scope::DeclPhase::Idle),
            decl_hdr: std::cell::RefCell::new(Vec::new()),
            decl_reentered: std::cell::Cell::new(false),
            decl_wins: decl_scope::DeclWins::new(),
            task_table: BTreeMap::new(),
            rtn_pkg: BTreeMap::new(),
            rtn_decl_scope: BTreeMap::new(),
            rtn_decl_genvars: BTreeMap::new(),
            gen_genvars: Vec::new(),
            cur_rtn_pkg: Vec::new(),
            decl_pos: lexscope::NameMap::fr_new(),
            decl_pos_range: (0, 0),
            decl_block_locals: lexscope::NameSet::fr_new(),
            wide_param_bits: Bound::new_empty(),
            inout_func_names: std::collections::BTreeSet::new(),
            body_write_func_names: std::collections::BTreeSet::new(),
            body_write_fids: std::collections::BTreeSet::new(),
            hier_body_write_present: false,
            dyn_formal_func_names: std::collections::BTreeSet::new(),
            seq_table: BTreeMap::new(),
            prop_table: BTreeMap::new(),
            let_table: BTreeMap::new(),
            unsized_xz_lits: std::collections::BTreeSet::new(),
            sva_inline_stack: Vec::new(),
            sva_seq_depth: 0,
            class_table: BTreeMap::new(),
            class_order: Vec::new(),
            net_class: BTreeMap::new(),
            cur_this: None,
            cur_return: None,
            cur_discard: None,
            in_frame_body: false,
            frame_body_auto: false,
            frame_static_guard: BTreeMap::new(),
            frame_hoisted_decls: BTreeSet::new(),
            frame_fork_locals: BTreeSet::new(),
            frame_restarts: BTreeSet::new(),
            inline_autos: BTreeMap::new(),
            auto_rules: BTreeMap::new(),
            runners: BTreeMap::new(),
            runner: Default::default(),
            frame_nonhoistable: KeyedSet::default(),
            dyn_formal_call_ok: false,
            frame_array_local: std::collections::BTreeMap::new(),
            frame_arr_formal_meta: std::collections::BTreeMap::new(),
            class_handle_nets: std::collections::BTreeSet::new(),
            class_new_sites: std::collections::BTreeMap::new(),
            class_vtable: Vec::new(),
            class_calls: std::collections::BTreeMap::new(),
            class_field_widths: std::collections::BTreeMap::new(),
            hier_placeholder_shape: std::collections::BTreeMap::new(),
            selfw_scan: 0,
            selfw_scratch: Vec::new(),
            selfw_seen: Vec::new(),
            selfw_seen_gen: 0,
            selfw_cache: Vec::new(),
            randomize_with: Vec::new(),
            assert_fire: std::collections::BTreeSet::new(),
            assert_ctl: std::collections::BTreeMap::new(),
            in_assert_synth: false,
            deferred_assert_items: Vec::new(),
            assert_control_calls: Vec::new(),
            subst: lexscope::NameStack::fr_new(),
            verbatim_actuals: BTreeSet::new(),
            inline_ctx_ext: None,
            param_type_guessed: Bound::new_empty(),
            out_subst: lexscope::NameStack::fr_new(),
            body_formals: None,
            dyn_subst: lexscope::NameStack::fr_new(),
            formal_str: lexscope::NameStack::fr_new(),
            inline_stack: Vec::new(),
            fork_modes: ForkModeTable::new(),
            severities: SeverityTable::new(),
            stmt_locs: std::collections::BTreeMap::new(),
            stmt_scopes: std::collections::BTreeMap::new(),
            expr_scopes: std::collections::BTreeMap::new(),
            stmt_wants_loc: false,
            timeformat_stmts: std::collections::BTreeSet::new(),
            stage_stmts: std::collections::BTreeSet::new(),
            handle_copy_stmts: std::collections::BTreeMap::new(),
            dyn_formal_marker_stmts: std::collections::BTreeSet::new(),
            frame_print_stmts: std::collections::BTreeSet::new(),
            queue_slice_stmts: std::collections::BTreeSet::new(),
            radixes: RadixTable::new(),
            assign_ranks: AssignRankTable::new(),
            queue_bounds: QueueBoundTable::new(),
            assoc_key_shapes: std::collections::BTreeMap::new(),
            assoc_integral_elem: std::collections::BTreeSet::new(),
            bare_fill_index_eids: std::collections::BTreeSet::new(),
            event_nets: std::collections::BTreeSet::new(),
            proc_scopes: Vec::new(),
            proc_inst_scopes: Vec::new(),
            proc_idents: Vec::new(),
            ca_idents: Vec::new(),
            pending_proc_ident: None,
            wext: wext::WriteView::default(),
            wext_rec: wext::WextRecords::default(),
            pending_var_inits: Vec::new(),
            pending_scoped_presize: ScopeKeyed::new(),
            pending_block_local_inits: ScopeKeyed::new(),
            in_generate_body: false,
            rank_path: Vec::new(),
            rank_band: 0,
            rank_seq: [0; 5],
            init_ranks: BTreeMap::new(),
            pending_sva: Vec::new(),
            pending_cover: Vec::new(),
            deferred_hier: Vec::new(),
            hier_mem_args: BTreeMap::new(),
            hier_write_args: BTreeMap::new(),
            hier_pattern_args: std::collections::BTreeSet::new(),
            deferred_hier_calls: Vec::new(),
            deferred_hier_task_calls: Vec::new(),
            deferred_hier_sel: Vec::new(),
            deferred_hier_bits: Vec::new(),
            deferred_hier_write: Vec::new(),
            deferred_hier_sel_write: Vec::new(),
            pending_fill_width: Vec::new(),
            hier_resolved_chunk: std::collections::BTreeMap::new(),
            cover_types: std::collections::BTreeMap::new(),
            cover_insts: Keyed::default(),
            cross_insts: Keyed::default(),
            coverage_manifest: Vec::new(),
            defer_marks: DeferMarkTable::new(),
            defer_acts: DeferActTable::new(),
            cur_defer: None,
            defer_inline_warned: false,
            cur_proc: 0,
            in_fork: false,
            disable_stack: Vec::new(),
            disable_fork_floor: 0,
            mod_unit_exp: BTreeMap::new(),
            mod_prec_exp: BTreeMap::new(),
            root_override: None,
            top_param_overrides: Vec::new(),
            escape_warned: BTreeSet::new(),
            cur_nettype_none: false,
            implicit_nets: Default::default(),
            global_prec_exp: -9, // 1ns base precision (no-timescale lock)
            cur_time_mult: 1,
            cur_prec_mult: 1,
            units_differ: false,
            scopes_in_ticks: false,
            rtn_unit_depth: 0,
            stmt_units: std::collections::BTreeMap::new(),
            expr_units: std::collections::BTreeMap::new(),
            proc_multipliers: Vec::new(),
            proc_prec_mults: Vec::new(),
        }
    }

    pub(crate) fn finish(self) -> ir::SimIr {
        ir::SimIr {
            instances: self.instances,
            nets: self.nets,
            processes: self.processes, // ← v2: procedural lowering
            cont_assigns: self.cont_assigns,
            // B1 frame-call: automatic/recursive functions lowered to the func
            // arena. EMPTY for every design with no frame functions (the inline
            // path is unchanged) → `ir.funcs`/`ir.blocks` stay empty, golden-neutral.
            funcs: self.funcs,
            exprs: self.exprs,
            stmts: self.stmts,        // ← v2: per-BB straight-line stmt arena
            blocks: self.func_blocks, // B1 frame-call: func-body CFGs (global, rebased)
            consts: self.consts,
        }
    }

    // ── diagnostics ────────────────────────────────────────────────
    /// The one way a diagnostic of the lowering goes out: to the sink, or into
    /// `held` while an operand is lowered twice (`lower_size_ctx_entry`).
    pub(crate) fn emit(&mut self, event: LogEvent) {
        match &mut self.held {
            Some(held) => held.push(event),
            None => self.sink.emit(event),
        }
    }

    /// Emit an error-severity diagnostic and flag failure. v1 has no line table
    /// → `location: None`; the byte span (when relevant) goes into `message`.
    /// HOOK: when elaborate grows a span side-table, fill `SourceLoc` here.
    pub(crate) fn error(&mut self, code: MsgCode, msg: &str) {
        if self.count_error_capped() {
            return;
        }
        let location = self.cur_location();
        let context = scope_out(self.ctx_here());
        self.emit(LogEvent::Diagnostic(Diagnostic {
            severity: Severity::Error,
            code,
            message: msg.to_string(),
            location,
            context,
            sim_time: None,
            rtl_message: None,
        }));
    }

    /// Count one error; `true` when it is past the cap and must not be emitted.
    pub(crate) fn count_error_capped(&mut self) -> bool {
        self.had_error = true;
        self.error_count += 1;
        // ELAB-ERR-CAP: past the cap, suppress the flood (one final notice at the
        // boundary). The IR is already doomed (`had_error`), so dropping the tail
        // of an identical-error storm loses no diagnostic value.
        if self.error_count > MAX_ELAB_ERRORS {
            if self.error_count == MAX_ELAB_ERRORS + 1 {
                self.emit(LogEvent::Diagnostic(Diagnostic {
                    severity: Severity::Error,
                    code: MsgCode::ElabUnsupported,
                    message: format!(
                        "too many elaborate errors; further diagnostics suppressed (cap {MAX_ELAB_ERRORS})"
                    ),
                    location: None,
                    context: Vec::new(),
                    sim_time: None,
                    rtl_message: None,
                }));
            }
            return true;
        }
        false
    }

    /// [`Self::error`] anchored at an EXPLICIT span rather than `cur_span` — the
    /// error twin of [`Self::warn_code_at`] and [`Self::note_at`].
    ///
    /// ⚠️ `cur_span` during module elaboration is the MODULE HEADER, which makes every
    /// constant-fold rejection in one module print the same `file:line:col` — a line
    /// that holds no parameter at all. A module with three unrelated rejections
    /// printed `module t;` three times, and the only way to find which declaration
    /// was meant was to comment them out one at a time.
    pub(crate) fn error_at(&mut self, code: MsgCode, span: ast::Span, msg: &str) {
        let saved = self.cur_span.replace(span);
        self.error(code, msg);
        self.cur_span = saved;
    }

    /// R17 §3.3 / §4.2: emit a NOTE anchored at `span` — a follow-on line that
    /// explains the error just emitted by pointing at a DIFFERENT location.
    ///
    /// Every other elaborate diagnostic is anchored at `cur_span`, which for a
    /// block-local gate is the declaration. That is the right place for "this
    /// declaration is unsupported", and the wrong place for "…because of the
    /// construct over there" — which is what the definite-assignment rejections
    /// actually mean, and why a report could locate 21 diagnostics precisely and
    /// still not reduce a single one of them to a test case. Carries the same
    /// `MsgCode` as its error so `-Wno-`/`-Werror=` routing treats the pair as one
    /// diagnostic. Notes never set `had_error` and never count as errors.
    pub(crate) fn note_at(&mut self, code: MsgCode, span: ast::Span, msg: &str) {
        // Past the error cap the parent error was suppressed; a note explaining a
        // diagnostic that was never printed is noise.
        if self.error_count > MAX_ELAB_ERRORS {
            return;
        }
        let location = self.span_resolver.map(|r| r.resolve(span.lo, span.hi));
        let context = scope_out(self.ctx_here());
        self.emit(LogEvent::Diagnostic(Diagnostic {
            severity: Severity::Note,
            code,
            message: msg.to_string(),
            location,
            context,
            sim_time: None,
            rtl_message: None,
        }));
    }

    /// The `SourceLoc` for `cur_span`, when both a span and a resolver are present.
    pub(crate) fn cur_location(&self) -> Option<diag::SourceLoc> {
        let sp = self.cur_span?;
        Some(self.span_resolver?.resolve(sp.lo, sp.hi))
    }

    /// Record `sid`'s source position + instance path in [`StmtLocTable`] — THE
    /// one write point, shared by the severity path and by the V33-8 runtime
    /// diagnostics (`W4029` out-of-range/unknown index, `W4023` `$readmem*` file
    /// trouble). A second spelling would let two callers report different places
    /// for one statement.
    ///
    /// `cur_span` is the enclosing STATEMENT's span (`lower_stmt` sets it), which
    /// is the resolution the reporter asked for: they were bisecting three reads
    /// of one array by commenting lines out. It is NOT the indexing expression's
    /// own span — the IR keeps no per-expression spans, and the engine's read
    /// primitive is a `&self` hot path that never learns which ExprId it is
    /// serving (see `SimState::cur_stmt`).
    ///
    /// No resolver ⇒ no entry ⇒ the pre-slice, location-less diagnostic, byte
    /// for byte. First writer wins: a statement lowered once keeps one record,
    /// and re-recording would only re-resolve the same span.
    pub(crate) fn record_stmt_loc(&mut self, sid: u32) {
        if self.stmt_locs.contains_key(&sid) {
            return;
        }
        if let Some(loc) = self.cur_location() {
            self.stmt_locs.insert(
                sid,
                StmtLocRow {
                    file: loc.file,
                    line: loc.line,
                    col: loc.col,
                    byte_start: loc.byte_start,
                    byte_end: loc.byte_end,
                    // §4.5.437: inside a subroutine body the context names the
                    // DECLARING scope, the same string `%m` prints (`top.t`, not the
                    // `top.$func$t` storage prefix); a class method records the
                    // `.<class>.<method>` marker the engine completes.
                    //
                    // ⭐ The PROCESS path takes the same route (§2 🆕 N): the marker
                    // is `%m`'s string for the statement, computed by `%m`'s own
                    // function on the same state. Spelling it `cur_prefix` instead
                    // dropped the named-block chain (`[in top]` beside `m=top.blk`,
                    // both oracles `top.blk`) and kept the synthetic `[0]` a
                    // singleton generate scope stores (`[in top.g[0]]` beside
                    // `m=top.g`) — vita contradicting itself on one statement.
                    // Byte-identical where there is nothing to add: with no
                    // `disp_root` and an empty `disp_chain` (`lexscope::Scopes`, the
                    // Elaborator's `block_scope_root` / `block_scope` until LS2-d),
                    // `scope_chain_abs()` is `.{display_prefix()}`, and `display_of`
                    // is the identity on a path with no singleton `[0]` segment.
                    //
                    // ⚠️ The class-method arm must stay FIRST: `class_lower` sets
                    // `disp_root = Some("")` (`disp_root_swap_empty`) alongside
                    // `disp_method` (`disp_class_method_swap`), so keying on the root
                    // instead would undo §4.5.441.
                    instance: self.stmt_loc_instance(),
                },
            );
        }
    }

    /// Emit a WARNING-severity diagnostic and KEEP GOING — does NOT set
    /// `had_error`, so the SimIr survives and is returned. This is the lever that
    /// makes unsupported *procedural* constructs and unknown `$task`s degrade
    /// (skip / no-op) instead of discarding the whole module (COVERAGE M-A/M-B/M-D).
    /// Stamps `ElabFeatureLimit` (W-ELAB-FEATURE-LIMIT / VITA-W3056) — the
    /// "legal construct accepted but simplified" channel. The message carries
    /// the specifics.
    pub(crate) fn warn(&mut self, msg: &str) {
        // P2-10: the generic warn class is "legal construct accepted but
        // simplified" (W-ELAB-FEATURE-LIMIT) — it used to stamp EVERY warning
        // `W-ELAB-WIDTH-TRUNC`, breaking the doc-15 bijection/suppress routing.
        self.warn_code(MsgCode::ElabFeatureLimit, msg);
    }

    /// Intern a SOURCE string literal, reporting any escape IEEE 1800-2017
    /// Table 5-1 does not define (`W-ELAB-STR-ESCAPE`).
    ///
    /// The diagnostic exists because this class is invisible from inside one
    /// tool: `"\r"` compiles everywhere, evaluates to 0x0D here and in
    /// Verilator and to the letter `r` in iverilog and Xcelium, and nothing in
    /// a passing run says so. An external report spent two sign-off round trips
    /// on exactly that, with the symptom looking like a DUT bug.
    ///
    /// Only literals written in the SOURCE go through here. A synthesized
    /// string (`$typename`) must use `str_const_from_bytes`, or it would be
    /// re-escaped and could report a warning about text no one wrote.
    ///
    /// Anchored at the LITERAL's own span, not `cur_span`: `$display("\r", "\q")`
    /// is two facts on one statement, and two lines that print the same
    /// `file:line:col` are the problem this whole diagnostic class is about.
    pub(crate) fn intern_str_literal(&mut self, raw: &str, span: ast::Span) -> u32 {
        let (bytes, odd) = crate::literal::unescape_str_literal_reporting(raw);
        // ONE line per (literal, escape) FOR THE WHOLE RUN — which answers two
        // questions with one latch:
        //
        //   - `"\r\r\r"` is one fact, not three; and
        //   - `lower_expr` runs again for every instance, so a leaf
        //     instantiated four times reported the same source `"\r"` four
        //     times (measured). The unconnected-port warning genuinely IS per
        //     instance — a dangling output exists once per instantiation — but
        //     an escape is a property of the TEXT, and repeating it scales a
        //     portability note with the design's instance count.
        //
        // ⚠️ A separate intra-literal `said` vector was written first and a
        // mutation SURVIVED deleting it: the span key already covers repeats
        // inside one literal, because they share a span. Two mechanisms for one
        // question is the thing that drifts, so the vector is gone.
        for e in &odd {
            let w = e.written();
            if !self.escape_warned.insert((span.lo, span.hi, w.clone())) {
                continue;
            }
            let detail = match e {
                crate::literal::NonStdEscape::CExtension { byte, .. } => format!(
                    "vita and Verilator read it as 0x{byte:02X}, iverilog and Xcelium read it \
                     as the character `{}`",
                    w.trim_start_matches('\\')
                ),
                crate::literal::NonStdEscape::Unknown { ch } => format!(
                    "vita keeps both characters (`\\` then `{ch}`, so the string is one byte \
                     WIDER), iverilog and Xcelium drop the backslash"
                ),
            };
            self.warn_code_at(
                MsgCode::ElabStrEscape,
                span,
                &format!(
                    "`{w}` is not a string escape in IEEE 1800-2017 Table 5-1 — {detail}. \
                     Write the byte explicitly (`\\015` octal or `\\x0D` hex) to mean the \
                     same thing everywhere"
                ),
            );
        }
        self.intern_const(crate::literal::str_const_from_bytes(&bytes))
    }

    /// [`Self::warn_code`] anchored at an EXPLICIT span rather than `cur_span`
    /// — the warning twin of [`Self::note_at`]. `cur_span` is the enclosing
    /// STATEMENT, which is the right anchor for "this construct is simplified"
    /// and the wrong one for a warning about one sub-expression: two of them on
    /// one statement print the same `file:line:col` and cannot be told apart.
    pub(crate) fn warn_code_at(&mut self, code: MsgCode, span: ast::Span, msg: &str) {
        let location = self
            .span_resolver
            .map(|r| r.resolve(span.lo, span.hi))
            .or_else(|| self.cur_location());
        let context = scope_out(self.ctx_here());
        self.emit(LogEvent::Diagnostic(Diagnostic {
            severity: Severity::Warning,
            code,
            message: msg.to_string(),
            location,
            context,
            sim_time: None,
            rtl_message: None,
        }));
    }

    /// Emit a Warning with a SPECIFIC code (the generic [`Self::warn`] uses
    /// `W-ELAB-FEATURE-LIMIT`).
    pub(crate) fn warn_code(&mut self, code: MsgCode, msg: &str) {
        let location = self.cur_location();
        let context = scope_out(self.ctx_here());
        self.emit(LogEvent::Diagnostic(Diagnostic {
            severity: Severity::Warning,
            code,
            message: msg.to_string(),
            location,
            context,
            sim_time: None,
            rtl_message: None,
        }));
    }

    /// Emit a hard "construct not supported in this subset" error, reusing the
    /// EXISTING `ElabUnsupported` code (no new MsgCode minted → doc-15 bijection
    /// untouched). The `_span` is accepted for a future side-table; v1 has no line
    /// table so it carries no location (consistent with `error`).
    pub(crate) fn error_unsupported(&mut self, _span: ast::Span, msg: &str) {
        self.error(MsgCode::ElabUnsupported, msg);
    }

    // ── v3 multi-module driver ─────────────────────────────────────
    /// Build the module-name map, pick the top, then recursively flatten the
    /// hierarchy into ONE SimIr. The v1 single-module path is now the special
    /// case `top instantiating nothing` (one Instance, parent None).
    pub(crate) fn run(&mut self, unit: &mut ast::SourceUnit) {
        // Q-NAMERES S1: the ONE numbering point. Every identifier of the caller's unit
        // gets its occurrence id in place (`hdl_ast::number`), the binder records what
        // each module-instantiation name means, and everything below elaborates that
        // numbered unit. In place, not on a clone: a clone of the whole unit cost
        // +65..72 % of S1's elaboration instruction rise and held a second AST
        // (velab maxrss +51..59 %) (COSTATTR Q3). The ids are off the wire and out of
        // every compare, so numbering the caller's unit moves no output.
        let n = hdl_ast::number::number_walk(unit);
        self.auto_rules = auto_calls::rules(unit);
        if n.time_lit && time_unit::scopes_use_time_literals(unit) {
            self.count_as_ticks(unit);
        }
        self.nr = lexscope::bind_unit(unit, n.uses, cfg!(debug_assertions));
        let unit: &ast::SourceUnit = unit;
        self.keep_name_binds(unit, n.uses);
        // Before anything lowers: the parser's design-wide record of `inside` used as a
        // name (one per parsed unit; a library compose merges several units).
        self.inside_name_use = unit.items.iter().find_map(|it| match it {
            ast::TopItem::InsideNameUse(at) => Some(*at),
            _ => None,
        });
        // §3 ⑤ⓖ: before anything lowers (package bodies and class methods lower below).
        self.md_return_fns = md_return::md_return_fn_names(unit);
        self.respell.note(unit);
        self.design_inout_port = struct_arm::design_has_inout_port(unit);
        let (map, order) = build_module_map(unit);
        // Per-module static facts for the §11.6.1 region walks' hierarchical
        // leaves (`expr_size_hier`). Built here, from the same declaration order
        // `build_module_map` uses plus the INTERFACES in theirs (an interface
        // instance `ifc w();` is the same leaf shape as a module instance), and
        // read-only from then on.
        let ifaces: Vec<&ast::ModuleDecl> = unit
            .items
            .iter()
            .filter_map(|it| match it {
                ast::TopItem::Interface(m) => Some(m),
                _ => None,
            })
            .collect();
        let (body_writes, facts) = build_module_facts(&order, &ifaces);
        self.hier_body_write_present = body_writes;
        self.module_facts = facts;
        // §3.13 / §6.20.1: the two DECLARATION-name refusals, once per DEFINITION.
        //
        // Here, and not at a binder, because both are properties of the SOURCE and
        // both were blind to whatever the design never elaborates: a module named
        // only under `generate if (0)`, and a module or interface with no instance
        // at all, each declared a parameter twice at exit 0 where both oracles
        // reject the file (census p25_a1 / p25_a2 / p25_a4). `order` is every
        // module declaration and `ifaces` every interface declaration, instantiated
        // or not, so this point sees all of them — and each exactly once, which is
        // also what stops a module instantiated N times reporting N times.
        //
        // `cur_prefix` names the DEFINITION while they run: there is no instance
        // path to report, and `[in dead]` is the honest context for a defect in a
        // module nothing instantiates.
        let defs = order
            .iter()
            .map(|m| (*m, UnitKind::Module))
            .chain(ifaces.iter().map(|m| (*m, UnitKind::Interface)));
        for (m, kind) in defs {
            let saved = self.lex.scope_swap_def(m.name.name.clone());
            self.check_duplicate_param_decls(m, kind);
            self.check_decl_name_collisions(m, kind);
            self.gen_enum_carried
                .insert(m.name.name.clone(), gen_enum::gen_carried_typedefs(m, kind));
            self.cond_census
                .fr_file(m.name.name.clone(), cond_names::cond_census(m, kind));
            self.lex.scope_restore(saved);
        }
        // §4.5.200: pre-scan EVERY module's procedural blocks for hierarchical TASK enables
        // (`u1.tk(...)`) and record the target task name, so `build_task_frame_set` can
        // FORCE-FRAME a hier-called STATIC task (otherwise it inlines and has no per-instance
        // FuncId for the §4.5.197 hier defer/resolve to bind → the hier call stays loud).
        // Runs ONCE before any framing. A hier enable nested in a task body is loud anyway
        // (§4.5.197), and one in a generate block stays loud — both correct-or-loud, so
        // scanning top-level procedural blocks is sufficient (never silent-wrong).
        for m in &order {
            for it in &m.body {
                if let ast::ModuleItem::Proc(p) = it {
                    collect_hier_task_stmt(&p.body, &mut self.hier_called_task_names);
                }
            }
        }
        // v5 ⑥ (D): interfaces live in their OWN map (they are never roots and
        // never modules); a name colliding with a module is a duplicate design
        // unit (single design-unit namespace, doc-15 E-DUP-UNIT).
        for it in &unit.items {
            if let ast::TopItem::Interface(i) = it {
                if map.by_name.contains_key(i.name.name.as_str())
                    || self.ifaces.insert(i.name.name.clone(), i.clone()).is_some()
                {
                    self.error(
                        MsgCode::DupUnit,
                        &format!("design unit `{}` declared more than once", i.name.name),
                    );
                }
            }
            // v7 P2-D: packages register into their own maps (never roots);
            // a name colliding with a module/interface/package is E-DUP-UNIT.
            if let ast::TopItem::Package(pm) = it {
                if map.by_name.contains_key(pm.name.name.as_str())
                    || self.ifaces.contains_key(&pm.name.name)
                    || self.pkg_consts.contains_key(&pm.name.name)
                {
                    self.error(
                        MsgCode::DupUnit,
                        &format!("design unit `{}` declared more than once", pm.name.name),
                    );
                } else {
                    // §3.13, package half: two `function int f` / two `task t` in one
                    // package body printed the LAST one at exit 0 with no diagnostic
                    // at all (census p20_c `RD=49`, p20_i `RD=9`), where both oracles
                    // reject. The parameter half of the rule lives inside
                    // `elaborate_package`, which already walks per DEFINITION.
                    let saved = self.lex.scope_swap_pkg(&pm.name.name);
                    self.check_decl_name_collisions(pm, UnitKind::Package);
                    self.lex.scope_restore(saved);
                    let outer_unit = self.swap_unit(&pm.name.name);
                    self.elaborate_package(pm);
                    self.restore_unit(outer_unit);
                }
            }
            if let ast::TopItem::Import(i) = it {
                self.cu_imports.push(i.clone());
            }
        }
        // Round-9: index every top-level `bind <target> <checker> u(...)` by its
        // TARGET module. Both target and checker must resolve to known MODULES
        // (loud otherwise — a mis-named bind must never silently no-op). v1
        // attaches OBSERVER checkers only: a checker OUTPUT/INOUT port would drive
        // a target-internal net (multi-driver), so reject one loudly. Each bound
        // checker fires once per target instance at step (8) of
        // `elaborate_instance`, wired in that instance's own scope.
        for it in &unit.items {
            let ast::TopItem::Bind(b) = it else {
                continue;
            };
            let target = b.target.name.clone();
            let checker = &b.inst.module_name.name;
            let Some(&(cdecl, _)) = map.by_name.get(checker.as_str()) else {
                self.error(
                    MsgCode::ElabUnresolvedInstance,
                    &format!("bind checker module `{checker}` not found in the design"),
                );
                continue;
            };
            if !map.by_name.contains_key(target.as_str()) {
                self.error(
                    MsgCode::ElabUnresolvedInstance,
                    &format!("bind target module `{target}` not found in the design"),
                );
                continue;
            }
            if port_list_dirs(cdecl)
                .iter()
                .any(|(_, d)| matches!(d, ir::PortDir::Output | ir::PortDir::Inout))
            {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "bind checker `{checker}` has an output/inout port; v1 supports \
                         observer (input-only) checkers so a bound instance never drives \
                         a target net"
                    ),
                );
                continue;
            }
            self.bind_targets
                .entry(target)
                .or_default()
                .push(b.inst.clone());
        }
        // N7: register every class (whole-design prescan, forward-reference safe)
        // before any module lowers, so a class-handle decl / `new` / method call
        // resolves regardless of declaration order, then lower every method into
        // the global func arena (fids resolve at module-body call sites).
        self.register_classes(unit);
        self.lower_class_methods();
        self.prescan_clocking_names(unit);
        if order.is_empty() {
            // "no module at all" is a missing-construct condition, not a failed
            // *instance* resolution → ElabUnsupported reads truer.
            self.error(MsgCode::ElabUnsupported, "no top module to elaborate");
            return;
        }
        // Warn on duplicate module names (first-decl wins in the map).
        let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
        for m in &order {
            *seen.entry(m.name.name.as_str()).or_insert(0) += 1;
        }
        for (name, n) in seen {
            if n > 1 {
                // P2-11: duplicate design-unit definition is an ERROR (doc-15
                // E-DUP-UNIT; iverilog parity) — was a warn + first-decl-wins.
                self.error(
                    MsgCode::DupUnit,
                    &format!("module `{name}` declared {n} times"),
                );
            }
        }

        // Round-9: bind-checker module names — excluded from the default root set
        // (they attach via `bind`, never as free-standing tops).
        let bind_checkers: std::collections::BTreeSet<String> = self
            .bind_targets
            .values()
            .flatten()
            .map(|mi| mi.module_name.name.clone())
            .collect();
        let roots = match self.root_override.clone() {
            // `--top` override: the named units, in the given order. Unknown
            // names are loud — silently elaborating the default set instead
            // would be a silent-wrong root selection.
            Some(tops) => {
                let mut sel = Vec::new();
                for t in &tops {
                    match map.by_name.get(t.as_str()) {
                        Some((m, _)) => sel.push(*m),
                        None => {
                            self.error(
                                MsgCode::ElabUnsupported,
                                &format!("top module `{t}` not found in the design"),
                            );
                            return;
                        }
                    }
                }
                sel
            }
            None => {
                // r17 correct-or-loud: auto-top (no `--top`) picking among 2+
                // uninstantiated roots used to be SILENT. IEEE 1364/iverilog
                // elaborate every uninstantiated module as an independent top, so
                // this stays a WARNING (not an error) — the behavior is preserved,
                // but the ambiguity is surfaced so a masked/unintended top cannot
                // pass unnoticed. `--top <module>` pins a deterministic single top.
                let r = pick_roots(&map, &order, &bind_checkers, &self.nr);
                if r.len() >= 2 {
                    let names: Vec<&str> = r.iter().map(|m| m.name.name.as_str()).collect();
                    self.warn_code(
                        MsgCode::ElabAutoTopAmbiguous,
                        &format!(
                            "auto-top selected {} uninstantiated roots ({}); all are \
                             elaborated as independent tops — pin one with `--top <module>` \
                             for a deterministic single top",
                            names.len(),
                            names.join(", ")
                        ),
                    );
                }
                r
            }
        };
        if roots.is_empty() {
            self.error(MsgCode::ElabUnsupported, "no top module to elaborate");
            return;
        }

        // Each root is its OWN top instance: parent None, path = its module name
        // (root VCD scope), no incoming port/param bindings. `elaborate_instance`
        // saves/restores all scope state (cur_prefix/cur_inst/cur_time_mult/params/
        // func_table/task_table/inst_stack), so roots are independent and the flat
        // arenas stay contiguous per instance. The common single-top design has one
        // root → byte-identical to the old single-pick path.
        // `-G NAME=VALUE` applies to EVERY root. A name that no root declares is loud
        // once, after the loop, so `-G` on a two-root design does not report twice.
        let mut cli_used: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for (idx, top) in roots.iter().enumerate() {
            let top_path = self.lex.scope_child(
                crate::ScopeKind::RootInstance,
                &top.name.name,
                &top.name.name,
            );
            let cli_ovr = self.cli_overrides_for(top, &mut cli_used);
            // §4.5.261: a root's key is its POSITION IN THE ROOT LIST, not its source
            // offset. `--top zz --top aa` elaborates in the order given, and `-L` library
            // mode compiles each unit separately so offsets from different units are not
            // even comparable — either way the offset is not the order.
            self.elaborate_instance(
                top,
                &top_path,
                None,
                &cli_ovr,
                PortBinding::None,
                &map,
                (0, idx as u32, 0),
                // A ROOT has no instantiation site — nothing instantiated it.
                None,
            );
        }
        for (n, _) in self.top_param_overrides.clone() {
            if !cli_used.contains(&n) {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!(
                        "`-G {n}=…` names no parameter of any top module — check the \
                         spelling, or that it is a `parameter` and not a `localparam`"
                    ),
                );
            }
        }
        // Any defparam still in the map targeted an instance that was never
        // elaborated — a typo'd or out-of-scope path, or an array `u.N` with no
        // index. iverilog warns ("Scope of <path> not found") and the target keeps
        // its default; mirror that with a warning rather than a silent no-op (the
        // default value is already what an unconsumed override leaves in place).
        let unmatched: Vec<Shown> = self.defparams.drain_keys_shown();
        for fq in unmatched {
            self.warn(&format!(
                "defparam target `{}` matched no instance — override ignored \
                 (the parameter keeps its default)",
                scope_out(fq)
            ));
        }

        // §4.5.166 HIER twin: a hierarchical read/write in an implicit
        // `@(*)`/`always_comb`/`always_latch` lowers behind a placeholder expr / sentinel
        // chunk, so the referenced net (and any index) is invisible until the resolvers
        // below patch the real net+index into the stmt/expr arenas. ENG-2 R-SETTLE: every
        // implicit read set is built once, after them (below), for every design.
        // R-SITE (`read_set.rs`): lowering ends here; from now on an arena append is legal
        // only inside a site that names the mark the new IR inherits.
        self.begin_resolve_phase();
        // N3.1: resolve hierarchical INDEXED reads FIRST (their index lowering may
        // itself defer a whole-net hierarchical read into `deferred_hier`)…
        self.resolve_deferred_hier_sel();
        // §2 🆕 M ⓒ: `$bits(u.X)` placeholders — a width, never a net, so the comb
        // read-set recompute below does not need them.
        self.resolve_deferred_hier_bits();
        // N3: …then resolve the whole-net hierarchical READ references, now that EVERY
        // instance's nets are in `symbols` (deferred during pass-7 lowering because
        // child nets are created in pass 8). Patches each placeholder to the real NetId.
        self.resolve_deferred_hier();
        // Family D (r17): patch deferred hierarchical FUNCTION calls (`u1.f(x)`) to the
        // callee's per-instance FuncId — now that every instance's frame funcs are
        // registered in `hier_funcs`. Loud on any unresolved / non-hier-callable target.
        self.resolve_deferred_hier_call();
        // Family D (r18): …and the deferred hierarchical TASK enables (`u1.tk(x);`) —
        // build each callee's per-instance `TaskCallInfo` into `task_calls_proc` now that
        // every instance's frame tasks are in `hier_tasks`.
        self.resolve_deferred_hier_task_call();
        // N3 follow-on (HIER-REST): patch deferred hierarchical WRITE targets
        // (`tb.dut.x = …`) — BEFORE the multidriver scan so it sees real net ids.
        self.resolve_deferred_hier_write();
        // HIER-REST①: …and the deferred hierarchical ELEMENT/bit-select writes
        // (`dut.mem[i] = …`), also before the multidriver scan (the rebuilt chunks
        // carry real net ids).
        self.resolve_deferred_hier_sel_write();
        // ENG-1b: both write lanes have decided their chunks, so a capture temp whose
        // destination was a deferred hierarchical write takes that destination's type.
        self.verify_deferred_captures();
        // §4.5.355: both lanes have now decided the real chunk, so the assignment
        // width a fill literal could not be told at lowering time finally exists.
        self.resolve_pending_fill_widths();
        // §4.5.601: every placeholder is patched, so decide the late constant edges now —
        // before the multidriver scan below reads a continuous-assign chunk's width.
        self.decide_late_edges();
        // R-SETTLE (`read_set.rs`): every implicit read set — each comb-inferred process
        // header and each in-body `@(*)` — is computed here, after the last post-lowering
        // builder or patch, for every design; nothing appends after it.
        self.recompute_comb_sensitivity_after_hier();
        self.seal_read_sets();

        // S1: hand back the runtime structural-delay lane for any assign that
        // drives a RESOLVED (multi-driven whole-net) net — the check below, and
        // the engine's own `multi_driver_groups`, both read `delay.is_none()`,
        // and the lane's routing flag is not none. Must run BEFORE the check,
        // which is the predicate it protects.
        self.demote_runtime_delay_on_resolved_nets();
        // §5.2 Q-WREXT: every writer's chunk is final here (the deferred hierarchical
        // writes are patched, nothing appends after this phase), so the write-extent
        // view is built once, over the arrays the checks below read (`wext.rs`).
        self.build_write_view();
        // whole-net multidriver check over the WHOLE flat IR (instance-agnostic).
        self.check_whole_net_multidriver();
        // A whole-array `assign`, and an `assign` to a variable that is not `logic`, are
        // kept only as the sole writer — every writer exists by now (`cont_array.rs`,
        // `cont_var.rs`).
        self.check_whole_array_sole_writer();
        self.check_var_cont_assign_sole_writer();
        #[cfg(debug_assertions)]
        self.debug_check_call_targets();
    }
}
