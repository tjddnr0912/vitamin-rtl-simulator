//! inline task expansion — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

impl Elaborator<'_> {
    /// Inline a user-task call into the current process: the body statements join the
    /// caller's CFG via the normal `lower_stmt` machinery (so a task with if/case/delay
    /// just works). INPUT formals substitute a read ExprId; OUTPUT/INOUT formals bind to
    /// the caller's net (reads + writes hit it directly).
    pub(crate) fn inline_task(
        &mut self,
        b: &mut ProcessBuilder,
        name: &ast::HierPath,
        args: &[ast::Expr],
    ) {
        // v5 ⑥: `handle.method(args);` — a 2-segment task enable whose head is
        // a dyn handle is a METHOD statement, not a hierarchical call.
        if name.segments.len() == 2 {
            // The statement twin of `inline_fn`'s modport-call refusal (§25.5).
            if self.modport_call_refused(name) {
                return;
            }
            // N5: covergroup method statement (`c.sample();`).
            if self.cover_inst(&name.segments[0].name).is_some() {
                self.synth_cover_method_stmt(
                    b,
                    &name.segments[0].name,
                    &name.segments[1].name,
                    args,
                );
                return;
            }
            if let Some((net, kind)) =
                self.dyn_handle(&crate::lexscope::Use::of(&name.segments[0]), name.span)
            {
                self.lower_dyn_method_stmt(b, net, kind, &name.segments[1].name, args);
                return;
            }
            // V34-4: the §7.12.2 ORDERING methods on a fixed-size unpacked array.
            // Checked only for those three names, so nothing else changes shape;
            // the pre-slice diagnostic was "unsupported hierarchical task call
            // `a.sort`", which names an instance path that does not exist.
            if matches!(name.segments[1].name.as_str(), "sort" | "rsort" | "reverse") {
                match self
                    .static_array_recv(&crate::lexscope::Use::of(&name.segments[0]), name.span)
                {
                    StaticArrayRecv::Integral(net, _) => {
                        self.lower_static_array_order(b, net, &name.segments[1].name, args);
                        return;
                    }
                    StaticArrayRecv::Unsupported(msg) => {
                        self.error(MsgCode::ElabUnsupported, msg);
                        return;
                    }
                    StaticArrayRecv::No => {}
                }
            }
            // v7 P2-C: `s.putc(i, c);`.
            // R6: `string_handle` resolves by SOURCE name, and an inline task's
            // output/inout formal is bound through `out_subst` to a MANGLED
            // formal-local (`__taskarg_<task>_<formal>_<n>`) rather than to a net
            // named `s` — so `s.itoa(42);` inside the body missed here and fell all
            // the way to the hierarchical-enable arm below, reporting the misleading
            // "unsupported hierarchical task call `s.itoa`". It was loud, never
            // silent, but the reason was wrong. The READ half already had this
            // routing (`expr_is_string_ast` consults `out_subst` and `inline_fn`
            // dispatches on the resulting handle), which is why `s.len()` and
            // `s.substr()` worked in the same body that `s.itoa()` refused;
            // this is the WRITE twin of that lookup. Filtered on `is_string_net`, so
            // a non-string out formal still falls through unchanged.
            if let Some(net) = self
                .string_handle(&name.segments[0].name, name.span)
                .or_else(|| {
                    self.out_subst_lookup(&name.segments[0].name)
                        .filter(|&n| self.is_string_net(n))
                })
            {
                self.lower_string_method_stmt(b, net, &name.segments[1].name, args);
                return;
            }
            // §2 🆕 O: every method receiver above declined, and the head binds a
            // CONSTANT that shadows a net of the same name — so the enable is a method
            // on a constant, which has no statement surface (a constant cannot be
            // mutated). Named here instead of falling through to "unsupported
            // hierarchical task call `V.push_back`", which describes an instance path
            // that does not exist. Both oracles reject the same program ("Enable of
            // unknown task V.push_back" / "Member call on object 'VARREF 'V''").
            // Gated on the SHADOW (a constant with no same-named net keeps its old
            // diagnostic byte-identically).
            if self.bare_const_shadows_net(&name.segments[0].name, name.span) {
                let recv = name.segments[0].name.clone();
                self.error_const_shadows_net(
                    &recv,
                    "a constant has no method to enable as a statement",
                );
                return;
            }
        }
        if name.segments.len() != 1 {
            // Family D (r18): DEFER a hierarchical TASK enable `u1.tk(x);`. The callee
            // lives in a child instance not yet elaborated at pass 7, so — mirroring the
            // hier FUNCTION call — lower the args in the CALLER scope now, seal this block
            // with a placeholder `Terminator::Call` + a fresh ret block, and record the
            // process key `(cur_proc, call_block)` + instance path.
            // `resolve_deferred_hier_task_call` builds the per-instance `TaskCallInfo`
            // (callee fid + positional in-binds) into `task_calls_proc` (a process enable)
            // OR `task_calls_func` (§4.5.208: a NESTED-in-frame-body enable) after every
            // instance's frame tasks are in `hier_tasks`. A frame-body enable additionally
            // sets `FuncMeta.has_hier_call` so `compute_suspendable_tasks` forces the caller
            // task suspendable consistently (the placeholder `Call.target` is invisible to the
            // pre-resolve elaborate compute). Named args can't be positionally reordered
            // without the callee formals → loud.
            if name.segments.len() >= 2
                && args
                    .iter()
                    .all(|a| !matches!(a.kind, ast::ExprKind::NamedArg { .. }))
            {
                // §4.5.201: lower each arg BOTH as a value (the copy-IN for an input/inout
                // formal) and — when it is an lvalue (a bare var / select) — as a caller
                // lvalue (the copy-OUT target for an output/inout formal). The callee port
                // direction is unknown here, so the resolver picks per port; a non-lvalue arg
                // gets `None` and is loud there if the formal turns out to be output.
                let mut arg_ids = Vec::with_capacity(args.len());
                let mut arg_lvals: Vec<Option<ir::Lvalue>> = Vec::with_capacity(args.len());
                let mut arg_arrays: Vec<Option<u32>> = Vec::with_capacity(args.len());
                for a in args {
                    // §4.5.207: a bare whole-array Ident actual (a static array net) can't be
                    // lowered to a value — resolve its net in the CALLER scope now and pack it
                    // at resolution, once the callee array formal's shape is known. §4.5.210: a
                    // forwarded frame ARRAY FORMAL (`u.tk(a)` inside a frame task/func whose own
                    // formal is `a[]`) is an md-packed frame net (not a static array); accept it
                    // too — its whole net value forwards to the callee slot at resolution. A
                    // scalar / expression actual lowers as before (value + optional caller lvalue).
                    // §2 🆕 O: `lookup_net_unshadowed` — a bare actual whose name binds
                    // a CONSTANT is not the outer array. `top.show(V)` under `generate
                    // begin : g localparam int V = 99;` forwarded the OUTER `int
                    // V[0:3]` and printed its elements; verilator rejects the same
                    // program ("Function Argument expects 'int$[0:3]', got 'int'").
                    // Declining lowers the constant as a value, which the resolver
                    // refuses against an array formal.
                    let arr_net = match &a.kind {
                        ast::ExprKind::Ident(p) if p.segments.len() == 1 => self
                            .lookup_net_unshadowed(&p.segments[0].name, p.span)
                            .filter(|&n| {
                                self.net_is_static_array(n)
                                    || self.frame_arr_formal_meta.contains_key(&n)
                            }),
                        _ => None,
                    };
                    if let Some(net) = arr_net {
                        arg_arrays.push(Some(net));
                        arg_ids.push(0); // placeholder — the array slot binds at resolution
                        arg_lvals.push(None);
                    } else {
                        arg_arrays.push(None);
                        arg_ids.push(self.lower_expr(a));
                        // §2 🆕 O (the opposite direction — a LOUD over-report): this
                        // site builds a SPECULATIVE copy-OUT target for every actual,
                        // because the callee's port directions do not exist yet
                        // (`hier_task_port_dirs` is filled per instance at resolve
                        // time). `lower_lvalue` reaches `lval_write_net`, whose
                        // constant-shadow refusal then fired on a READ actual:
                        // `top.sh(V[7:0])` with an INPUT-only formal, under `generate
                        // begin : g localparam int V = 99;`, was a hard E3009 where
                        // both oracles print the value — while the LOCAL-call and
                        // NO-shadow spellings of the same line ran. Skipping the
                        // speculative lvalue leaves `None`, which is exactly what the
                        // resolver already reports against an OUTPUT/INOUT formal ("an
                        // output/inout argument must be a writable net or select"), so
                        // the WRITE twin stays loud and only the read stops speaking.
                        let lv = expr_to_lvalue(a)
                            .filter(|lv_ast| !self.lvalue_binds_constant(lv_ast))
                            .map(|lv_ast| self.lower_lvalue(&lv_ast));
                        arg_lvals.push(lv);
                    }
                }
                let call_block = b.cur_id();
                let ret = b.new_block();
                b.end_block_with(ir::Terminator::Call {
                    target: ret.raw(), // placeholder — patched to the callee entry at resolve
                    ret_bb: ret.raw(),
                });
                self.note_call_site_mark(call_block);
                b.start_block(ret);
                let call = DeferredHierTaskCall {
                    // R16 §4-1: anchor the resolve-time diagnostics at the enable itself.
                    span: self.cur_span,
                    proc: self.cur_proc,
                    call_block,
                    // §4.5.208: a frame-body enable's block is process-LOCAL now; it is
                    // rebased to a global `func_blocks` id by `file_body`.
                    func_block: if self.in_frame_body {
                        Some(call_block)
                    } else {
                        None
                    },
                    prefix: self.lex.scope_carry(),
                    path: name.segments.iter().map(|s| s.name.clone()).collect(),
                    arg_ids,
                    arg_lvals,
                    arg_arrays,
                    ret_lval: None,
                };
                if self.in_frame_body {
                    // Collected per-body; rebased + moved to `deferred_hier_task_calls` at the
                    // body's finish (which also sets `FuncMeta.has_hier_call`).
                    self.pending_hier_task_calls.push(call);
                } else {
                    self.deferred_hier_task_calls.push(call);
                }
                return;
            }
            self.error(
                MsgCode::ElabUnsupported,
                "hierarchical task call (deferred)",
            );
            return;
        }
        let bare = name.segments[0].name.clone();
        // Inside a package routine's body a bare callee names that package's own
        // sibling — the FUNCTION half of this was wired and the task half was not, so
        // a package task calling a same-package task reported "undeclared task", and
        // with a module-local task of the same name it called THAT one silently.
        let tname = self.resolve_rtn_key(&bare);
        let task = match self
            .task_table
            .get(&tname)
            .map(crate::lexscope::RtnEntry::filed)
        {
            Some(t) => t.clone(),
            None => {
                self.error(
                    MsgCode::ElabUnresolvedName,
                    &format!("call to undeclared task `{bare}`"),
                );
                return;
            }
        };
        // §13.5.4: reorder named arguments (`.formal(v)` / `.formal()`) to positional
        // using the callee's formals, exactly as the FUNCTION path does. Without this a
        // `.formal(v)` actual fell through to `lower_expr`, whose `NamedArg` arm reports
        // "only valid in a user function / task call" — while standing inside one.
        let reordered_args;
        let args: &[ast::Expr] = if args
            .iter()
            .any(|a| matches!(a.kind, ast::ExprKind::NamedArg { .. }))
        {
            match self.resolve_named_args(
                &scope_out(lexscope::rtn_show(&tname)),
                Some(&tname),
                &task.ports,
                args,
            ) {
                Some(v) => {
                    reordered_args = v;
                    &reordered_args
                }
                None => return,
            }
        } else {
            args
        };
        // §13.3 UARR: an unpacked-array TASK formal is outside the supported slice
        // (the md-packed representation targets FUNCTION input formals; a task's
        // output/inout array formal is pass-by-reference, not covered). Loud-reject
        // here — before frame/inline dispatch — so it can never silently mis-lower
        // (a whole-array actual would otherwise hit the incidental whole-array guard,
        // but a clear message is better; correct-or-loud).
        // V2A: an `input` DYNAMIC-array formal (`byte b[]`) is EXEMPT — the inline
        // (static-task) path below aliases the caller's `DynArray` handle via
        // `dyn_subst` (read-only), exactly like the R11 function inline path. Every
        // OTHER unpacked-array formal (fixed `[0:N]`, output/inout dyn-array) stays loud.
        // V2A / §13.3 UARR: an `input` DYNAMIC-array formal (`byte b[]`) OR an
        // `input` unpacked-FIXED array formal (`byte b[4]`, §4.5.188) is SUPPORTED
        // — the former aliases/snapshots the caller handle (inline OR frame), the
        // latter is an md-packed value slot on the FRAME path (mirrors the FUNCTION
        // path). The unpacked-fixed exemption is gated on the task being FRAMED
        // (`task_frame_idx`): the INLINE (static-task) binding path has no md-packed
        // slot, so a static unpacked-fixed-formal task stays loud rather than
        // silently truncating the packed actual into a scalar local. Every OTHER
        // unpacked formal (an OUTPUT/INOUT array — pass-by-reference — or a fixed
        // array the classifier rejects) stays loud (correct-or-loud).
        let is_framed = self.task_frame_idx.contains_key(&tname);
        if task.ports.iter().any(|p| {
            // A scalar/vector formal, or a supported `input` DYNAMIC-array formal
            // (aliased/snapshotted on either path), is fine.
            if p.unpacked.is_empty() || self.is_input_dyn_array_formal(p) {
                return false;
            }
            // V2B (§4.5.194): a FRAMED task's OUTPUT/INOUT dyn-array formal is supported —
            // reserved as a DynArray net, deep-copied OUT to the caller at exit (INOUT also
            // copied IN). An inline (non-framed) task has no frame to copy from → loud below.
            if is_framed && self.is_output_or_inout_dyn_array_formal(p) {
                return false;
            }
            // Any OTHER unpacked-array formal is loud UNLESS it is a FRAMED task's
            // `input`/`output`/`inout` unpacked-FIXED array (an md-packed value slot;
            // inout = §4.5.188 copy-in + §4.5.193 copy-out, r17).
            !(is_framed
                && matches!(
                    p.dir,
                    ast::PortDir::Input | ast::PortDir::Output | ast::PortDir::Inout
                )
                && matches!(
                    self.at_header_text(&tname, |s| s.classify_array_formal(p)),
                    Some(Ok(_))
                ))
        }) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "task `{tname}` has an unpacked-array formal — unsupported (an \
                     OUTPUT/INOUT array formal is pass-by-reference; pass a packed \
                     vector, or use an `input` array formal / a function)",
                    tname = scope_out(lexscope::rtn_show(&tname))
                ),
            );
            return;
        }
        // B2 frame-call: a recursive/automatic task is LOWERED to the func arena
        // (reserved in step 6.5) — emit a Terminator::Call + register the binding.
        if let Some(&fid) = self.task_frame_idx.get(&tname) {
            // V2A-frame (§4.5.173): an input dyn-array formal is now reserved as a
            // per-activation `DynArray` heap slot (`reserve_frame_task`) and DEEP-COPIED
            // from the caller at frame entry (`emit_frame_task_call` → engine snapshot).
            // A dyn-formal task that would take the SYNCHRONOUS (`run_task_call`) path
            // instead of the suspendable-frame path can't be snapshotted (the sync
            // executor is `&self`, can't populate the heap) — that case stays loud in the
            // post-pass (`resolve_frame_task_rejects`). Output/inout dyn-array formals are
            // already loud (the unpacked-array formal guard above).
            self.emit_frame_task_call(b, fid, &tname, &task, args);
            return;
        }
        if self.inline_stack.iter().any(|n| n.matches_key(&tname)) {
            // A recursive task not framed (build_task_frame_set missed the cycle):
            // the inline guard still catches it loud rather than looping forever.
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "recursive task `{tname}` (frame-call deferred)",
                    tname = scope_out(lexscope::rtn_show(&tname))
                ),
            );
            return;
        }
        // §5.2 Q-WREXT C2 (A2): reaching here is the INLINE decision, so every statement
        // pushed from here to the return is this inline's (`wext.rs`).
        let via0 = self.stmts.len();
        self.inline_static_task(b, task, tname, args);
        self.record_via(wext::Via::TaskInline, via0);
    }

    /// The INLINE half of [`Self::inline_task`]: a static task's call lowered into the
    /// calling process (copy-in, body, copy-out).
    fn inline_static_task(
        &mut self,
        b: &mut ProcessBuilder,
        task: ast::TaskDef,
        tname: RtnKey,
        args: &[ast::Expr],
    ) {
        // R2 intermediate: the frame branch above recorded itself inside
        // `emit_frame_task_call`; reaching here is the INLINE decision. Placed after
        // the recursion guard so a loud reject is not filed as a lowered call site.
        // The resolved definition is in hand, so its own name span is the
        // declaration site — the same span the seed resolves.
        let decl = self.decl_loc(task.name.span);
        self.note_subroutine_route(&tname, true, false, decl);
        // ENG-2: the nets this inline call mints (formal copies, static locals) are a void
        // function's own variables (exception a, `read_set.rs`).
        let first_net = self.nets.len();
        // v7: the INLINE (static-lifetime) task path binds each input formal via a
        // formal-WIDTH local net + copy-in assign. A `string` formal lowers to a
        // 1-bit `Wire` net, so that copy-in TRUNCATES the actual (and no `formal_str`
        // routing happens), giving a silent-wrong compare. The frame path
        // (`automatic`/recursive tasks) handles string formals correctly; a proper
        // inline fix needs a String-kind snapshot local (the local exists to prevent
        // input/output aliasing — direct subst would reintroduce that), so until then
        // loud-reject rather than silently truncate (correct-or-loud). Declaring the
        // task `automatic` diverts to the working frame path.
        // v7 (NARROWED 2026-08-18): an INPUT `string` formal now works — the
        // formal-local below is allocated as a real `NetKind::String` slot, so the
        // copy-in stores a heap string instead of truncating it to one bit.
        // R6 (NARROWED 2026-08-26): OUTPUT/INOUT works too, and the whole-port gate
        // that used to sit here is GONE. Its stated reason — "the copy-out resolver
        // takes a simple net and a `string` actual is not one" — was refuted by
        // measurement: every piece the copy-out needs is already in the Output|Inout
        // arm below (`out_lval` from the bare-Ident case, the inout copy-IN, the
        // `out_subst` binding, and the exit `BlockingAssign`), and the formal-local
        // has been a real `NetKind::String` slot since the INPUT narrowing above, so
        // both ends of that assign are string handles. What actually blocked it was
        // the `array_len != 1` rejection in that arm: a scalar `string` net is
        // recorded with `array_len: 0` (netdecl.rs — a string has no packed extent to
        // record), so a perfectly ordinary `string a;` actual read as "an unpacked
        // array" and was rejected by a check aimed at whole-array actuals.
        //
        // The decision therefore moved to where the ACTUAL is known, because the
        // formal alone cannot decide it: `t_out(a)` with `string a` is expressible,
        // `t_out(a[3:0])` and `t_out(w)` with `logic [31:0] w` are not, and the old
        // gate refused all three with the same sentence. See the three narrowed
        // rejections in the Output|Inout arm below for each surviving reason.
        let Some(eff_args) = self.fill_default_args(
            &scope_out(lexscope::rtn_show(&tname)),
            Some(&tname),
            &task.ports,
            args,
        ) else {
            return;
        };

        // Bind formals via formal-WIDTH local nets for OUTPUT/INOUT (IEEE 1800
        // §13.5.1 / §13.5.3 copy-in/copy-out). The old direct aliasing (formal ==
        // caller net) discarded the formal's declared width/sign, leaked every
        // intermediate write to the caller (visible to concurrent logic + the VCD),
        // corrupted a caller net passed as BOTH an input and an output, lost the
        // static-storage value across calls, and never copied out a default for an
        // unassigned output — a cluster of silent-wrongs. Each output/inout formal
        // now gets a real local of the formal's declared type (per-call-site storage
        // that, for a STATIC task, persists across calls at this site). INOUT copies
        // the caller value IN at entry (truncated to the formal width); OUTPUT starts
        // at the type default (X for 4-state, 0 for 2-state — the net's `init`); a
        // SINGLE copy-out at exit resizes the final value (sign/zero-extended per the
        // formal's signedness) onto the caller net. INPUTs keep the caller-scope
        // substitution. No output/inout formals ⇒ byte-identical to before.
        // The formals are the static task's own variables: one net per formal in the instance (or
        // package, or unit) that declares the task, whatever call is lowered (`rtn_store.rs`). The
        // value persists across calls: an unwritten output retains its prior value.
        let Some(home) = self.task_home(&tname) else {
            return;
        };
        let mut formals = self.static_task_formals(&home, &tname, &task);
        let locals: Vec<u32> = formals.iter().map(|f| f.0).collect();
        // (caller lvalue, local_net), in arg order — copied out at task exit.
        let mut copy_out: Vec<(ir::Lvalue, u32, ast::TfDirSpelling)> = Vec::new();
        // V2A: (formal name → caller DynArray NetId) read-only aliases, pushed onto
        // `dyn_subst` around the body lowering below (mirrors the function inline path).
        // ENG-2 (`read_set.rs`): a task body adds nothing to an implicit read set; a void
        // function's body adds its reads to `always_comb`'s, not to an `@*`'s. A read of a formal
        // belongs to the body, wherever its expression is made: the formals are one set for the
        // instance, and a block that calls the task must not wake on another block's call.
        let body_mark = if task.is_void_fn {
            read_set::MARK_VOID_INLINE
        } else {
            read_set::MARK_TASK
        };
        let mut dyn_binds: Vec<(String, u32)> = Vec::new();
        // The names of the inputs and of the outputs. They are bound for the body only: an actual
        // is the caller's text, so a name in it is the caller's, not an earlier formal's.
        let mut in_binds: Vec<(String, u32)> = Vec::new();
        let mut out_binds: Vec<(String, u32)> = Vec::new();
        for (i, (p, a)) in task.ports.iter().zip(eff_args.iter().copied()).enumerate() {
            let local = locals[i];
            match p.dir {
                ast::PortDir::Input => {
                    // V2A: an `input` dyn-array formal is pass-by-VALUE (IEEE §13.5.1).
                    // A task body has full STATEMENTS, so it (or a callee) can mutate the
                    // underlying array WHILE reading `b` — a bare read-only alias to the
                    // caller's handle would then leak the mutation into `b` (silent-wrong).
                    // So SNAPSHOT: allocate a fresh DynArray temp, deep-copy the caller's
                    // array into it at entry (`handle_copy_stmts`), and alias `b` to the
                    // COPY via `dyn_subst`. (The R11 FUNCTION path needs no snapshot — it
                    // loud-rejects statement bodies, so a function can't mutate mid-body,
                    // making its direct alias safe.) A non-bare / mismatched actual is loud.
                    if self.is_input_dyn_array_formal(p) {
                        match self.dyn_array_actual_net(&tname, a, p) {
                            Some(caller_net) => {
                                let snap = self.alloc_dyn_snapshot(caller_net);
                                let sid = self.push_stmt(ir::Stmt::SysTask {
                                    which: ir::SysTaskId::Display,
                                    fmt: None,
                                    args: Vec::new(),
                                });
                                self.handle_copy_stmts.insert(sid, (snap, caller_net));
                                b.push_stmt_id(sid);
                                dyn_binds.push((p.name.name.clone(), snap));
                                formals[i] = (snap, self.dyn_snapshot_var(snap));
                            }
                            None => self.error(
                                MsgCode::ElabUnsupported,
                                &format!(
                                    "task `{tname}`: dynamic-array formal `{}` needs a bare \
                                     matching dynamic-array actual",
                                    p.name.name,
                                    tname = scope_out(lexscope::rtn_show(&tname))
                                ),
                            ),
                        }
                        continue;
                    }
                    // Copy the actual IN to the formal-width local (a SNAPSHOT,
                    // truncated to the formal width); bind the formal to a read of that
                    // local — so body reads see the formal width (§13.5.3), not the
                    // actual's, and a later change to the actual does not leak in.
                    // §11.6: the actual is in the formal's width context, so a fill
                    // grows to it (non-fill ⇒ byte-identical via lower_expr).
                    let fw = self.nets.get(local as usize).map(|n| n.width).unwrap_or(32);
                    // caller-scope read (pre-bind); a package routine's DEFAULT actual
                    // resolves in the package (§13.5.4, `with_default_arg_scope`).
                    let actual_eid = self.with_default_arg_scope_keyed(
                        &tname,
                        decl_scope::RtnKind::Task,
                        p,
                        a,
                        |s| s.lower_ctx_or_plain(a, fw),
                    );
                    let cin = self.push_stmt(ir::Stmt::BlockingAssign {
                        lhs: whole_net_lvalue(local),
                        rhs: actual_eid,
                    });
                    b.push_stmt_id(cin);
                    let rd = self.with_read_mark(body_mark, |s| {
                        s.push_expr(ir::Expr::Signal {
                            net: local,
                            word: None,
                        })
                    });
                    in_binds.push((p.name.name.clone(), rd));
                }
                ast::PortDir::Output | ast::PortDir::Inout => {
                    // Resolve the copy-OUT target lvalue in CALLER scope, BEFORE the
                    // formal name is bound, so its base resolves the caller net (not
                    // the just-bound local). An `inout` also copies the actual's value
                    // IN at entry. The actual may be: a simple net (incl. a nested
                    // outer formal routed via out_subst), or a part/bit/indexed select
                    // or array element (§13.5.3 — any variable lvalue).
                    let is_inout = matches!(p.dir, ast::PortDir::Inout);
                    // R6: is the FORMAL declared `string`? The copy-in/copy-out pair
                    // moves a heap HANDLE for such a formal and a packed VALUE for
                    // every other one, so the two domains must agree end to end —
                    // which only this arm can check, because the actual lives here.
                    let formal_is_string = matches!(p.dtype.port(), Some(ast::NetVarKind::String));
                    let out_lval: ir::Lvalue = match &a.kind {
                        ast::ExprKind::Ident(path) if path.segments.len() == 1 => {
                            let caller_net = self
                                .out_subst_lookup(&path.segments[0].name)
                                .unwrap_or_else(|| self.resolve_net(path));
                            // R6: the two domains must match. A `string` formal bound to
                            // a packed net (or the reverse) would copy a heap handle into
                            // a bit vector — iverilog renders `"made"` as its 32-bit code
                            // 1835099237 and verilator drops the write entirely (measured
                            // 2026-08-26 on `task t(output string s); s="made";` called
                            // with a `logic [31:0]` actual), so the two oracles SPLIT and
                            // this stays loud on both sides of the mismatch.
                            let caller_is_string = self.is_string_net(caller_net);
                            if formal_is_string != caller_is_string {
                                let (fk, ak) = if formal_is_string {
                                    ("`string`", "a packed net")
                                } else {
                                    ("packed", "a `string` net")
                                };
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "task `{tname}`: {fk} {} formal `{}` is bound to \
                                         {ak} (`{}`) — a string and a packed vector are \
                                         different domains here, and the two oracles \
                                         disagree about what such a copy-out should write",
                                        tf_dir_word(p),
                                        p.name.name,
                                        path.segments[0].name,
                                        tname = scope_out(lexscope::rtn_show(&tname))
                                    ),
                                );
                                // Bind the formal anyway so the body's own reads/writes
                                // resolve to the local: without it every mention of the
                                // formal raises a second, misleading E3010 "undeclared
                                // net" (measured — the packed-formal/string-actual cell
                                // printed exactly that cascade before this slice).
                                out_binds.push((p.name.name.clone(), local));
                                continue;
                            }
                            // A whole unpacked array can't bind to a scalar formal —
                            // reject rather than silently copy out word 0.
                            // R6: a scalar `string` net carries `array_len: 0` (netdecl
                            // records no packed extent for one), so it read as an array
                            // to this check — that, not any missing copy-out machinery,
                            // is what forced the old whole-port `string` gate. The
                            // domains are already proven equal above, so exempt the
                            // matched-string pair and leave every other actual's test
                            // byte-identical.
                            if !caller_is_string
                                && self
                                    .nets
                                    .get(caller_net as usize)
                                    .map(|n| n.array_len != 1)
                                    .unwrap_or(false)
                            {
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "task `{tname}` output/inout arg must be a simple net (v1)",
                                        tname = scope_out(lexscope::rtn_show(&tname))
                                    ),
                                );
                                out_binds.push((p.name.name.clone(), local));
                                continue;
                            }
                            // A2a: the copy-out WRITES the actual.
                            self.deny_readonly_write(caller_net, "connect an output/inout to");
                            if is_inout {
                                let rd = self.push_expr(ir::Expr::Signal {
                                    net: caller_net,
                                    word: None,
                                });
                                let cin = self.push_stmt(ir::Stmt::BlockingAssign {
                                    lhs: whole_net_lvalue(local),
                                    rhs: rd,
                                });
                                self.note_copy_in(cin); // ENG-2 R1 (`read_set.rs`)
                                b.push_stmt_id(cin);
                            }
                            whole_net_lvalue(caller_net)
                        }
                        ast::ExprKind::PartSelect { .. }
                        | ast::ExprKind::BitSelect { .. }
                        | ast::ExprKind::IndexedPart { .. } => {
                            // R6: a `string` formal's copy-in/copy-out moves a whole heap
                            // handle, which no select can name. On a scalar `string` net
                            // that is `is_non_bit_addressable_target` by construction (a
                            // string has no bit-addressable storage — iverilog agrees, it
                            // rejects `t_out(a[3:0])` with "Cannot part select assign to a
                            // string" and traps at run time on `t_out(a[1])`). On a fixed
                            // string ARRAY a const-index element `t_out(names[0])` IS a
                            // whole string net and both oracles run it — but the copy-IN
                            // on this arm reads the actual as a packed value of the
                            // formal's width (0 for a string), so accepting it would need
                            // its own handle-read path. Measured and left loud rather than
                            // half-built; the message names which of the two it is.
                            if formal_is_string {
                                let scalar_str = self
                                    .actual_root_net(a)
                                    .is_some_and(|n| self.is_non_bit_addressable_target(n));
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "task `{tname}`: `string` {} formal `{}` cannot be \
                                         bound to a select — {}",
                                        tf_dir_word(p),
                                        p.name.name,
                                        if scalar_str {
                                            "a `string` variable is a byte sequence with no \
                                             bit-addressable storage, so a partial copy-out \
                                             into one has no representation (iverilog \
                                             rejects the same code)"
                                        } else {
                                            "only a bare `string` variable can receive the \
                                             whole handle a `string` formal copies out"
                                        },
                                        tname = scope_out(lexscope::rtn_show(&tname))
                                    ),
                                );
                                out_binds.push((p.name.name.clone(), local));
                                continue;
                            }
                            // A select of a FRAME-LOCAL (automatic local) cannot be a
                            // copy-out target the engine can route — loud-reject.
                            if self
                                .actual_root_net(a)
                                .map(|n| self.net_is_frame_local(n))
                                .unwrap_or(false)
                            {
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "task `{tname}` output/inout arg cannot be a select of an automatic (frame-local) variable", tname = scope_out(lexscope::rtn_show(&tname))
                                    ),
                                );
                                continue;
                            }
                            let Some(lv_ast) = expr_to_lvalue(a) else {
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "task `{tname}` output/inout arg must be a simple net or select (v1)", tname = scope_out(lexscope::rtn_show(&tname))
                                    ),
                                );
                                continue;
                            };
                            if is_inout {
                                // Read the actual select IN (formal-width context).
                                let fw =
                                    self.nets.get(local as usize).map(|n| n.width).unwrap_or(32);
                                let rd = self.lower_ctx_or_plain(a, fw);
                                let cin = self.push_stmt(ir::Stmt::BlockingAssign {
                                    lhs: whole_net_lvalue(local),
                                    rhs: rd,
                                });
                                self.note_copy_in(cin); // ENG-2 R1 (`read_set.rs`)
                                b.push_stmt_id(cin);
                            }
                            self.lower_lvalue(&lv_ast)
                        }
                        _ => {
                            self.error(
                                MsgCode::ElabUnsupported,
                                &format!(
                                    "task `{tname}` output/inout arg must be a simple net or select (v1)", tname = scope_out(lexscope::rtn_show(&tname))
                                ),
                            );
                            // R6: bind the formal so the body's own mentions of it do not
                            // raise a second, misleading E3010 on top of this one.
                            out_binds.push((p.name.name.clone(), local));
                            continue;
                        }
                    };
                    out_binds.push((p.name.name.clone(), local));
                    copy_out.push((out_lval, local, p.dir_spelling));
                }
            }
        }

        // INLINE the body into the current process via normal stmt lowering. A
        // `return;` in the task jumps to a continuation block scoped to THIS task
        // (cur_return saved/restored so a nested return never escapes to the caller's
        // function exit). Gated on `body_has_return` for byte-identical IR when absent.
        //
        // 13.3.2: the task's BODY-LOCAL declarations (top-level `body_decls` and any `begin … end`
        // block-locals) are static: ONE net each for the scope that declares the task, kept
        // between calls and shared by every call site (`rtn_store.rs`). Their initializers run
        // ONCE, before any process starts (6.21), so `task t; static int c = 0; c = c + 1;` called
        // 3x prints 1,2,3. A local declared `automatic` starts anew each time control enters its
        // block (`start_auto_locals`) ; it and a loop variable stay with the scope of the call, and with
        // the process or fork arm that calls where the task can wait. Both hold for the tasks that have a
        // rule (`auto_calls.rs`) ; the locals of another one start at the first call that is lowered. An
        // automatic or recursive TASK takes the per-call frame path. A task with NO
        // body-locals takes the exact prior path (no scope).
        // V2A: activate the input dyn-array aliases for the body's read paths
        // (`b[i]`/`b.size()` resolve `b` to the caller net via `dyn_subst_lookup`),
        // popped after the body below. Empty for a task with no dyn-array formal
        // (byte-identical).
        // The body sees its own formals only: those of a routine this call stands in are another
        // scope's names (23.9), and are bound again after it.
        let outer_in = std::mem::replace(&mut self.subst, lexscope::NameStack::fr_new());
        let outer_out = std::mem::replace(&mut self.out_subst, lexscope::NameStack::fr_new());
        let outer_dyn = std::mem::replace(&mut self.dyn_subst, lexscope::NameStack::fr_new());
        self.subst.fr_bind_all(in_binds);
        self.out_subst.fr_bind_all(out_binds);
        self.dyn_subst.fr_bind_all(dyn_binds);
        // §2 Scoping (subroutine block-locals): each local carries the CHAIN of blocks
        // that declare it (empty for a body-top local), so the reserver can reproduce
        // the `$blk$<lo>` segments the body lowering wraps the block in.
        let mut tlocals: Vec<(Vec<ast::Span>, ast::NetVarDecl)> = task
            .body_decls
            .iter()
            .map(|d| (Vec::new(), d.clone()))
            .collect();
        crate::block_local::collect_block_local_decls_spanned(
            &task.body,
            &mut Vec::new(),
            &mut tlocals,
        );
        // A block that declares a formal's name again is a scope of its own (23.9), like one that
        // declares a module variable's name again. Without a scope its variable would stand at the
        // body's level, where the name is the formal's. All its declarations go there with it: the
        // initial value or the range of the next one can name the first.
        let blocks: BTreeSet<u32> = (tlocals.iter())
            .filter(|(_, d)| {
                (d.names.iter()).any(|n| task.ports.iter().any(|p| p.name.name == n.name.name))
            })
            .filter_map(|(chain, _)| Some(chain.last()?.lo))
            .collect();
        let hidden = !blocks.is_empty();
        for (chain, d) in &tlocals {
            if let Some(block) = chain.last().filter(|b| blocks.contains(&b.lo)) {
                let names = d.names.iter().map(|n| n.name.name.clone()).collect();
                self.scoped_block_locals.fr_feed(block.lo, names);
            }
        }
        self.inline_stack.push(InlineEntry::Key(tname.clone()));
        // Every use of a formal's name that is no plain read goes through the names of the body's
        // scope: a write of any form, an output argument of a further call.
        let names: Vec<(String, lexscope::FormalVar)> = (task.ports.iter().zip(formals))
            .map(|(p, (_, v))| (p.name.name.clone(), v))
            .collect();
        // The body is lowered where the task is declared: a name it does not declare is that scope's
        // (23.9), never the caller's.
        self.with_task_scope(&tname, &home, |s| {
            // Gap B: body-local enum labels -> constants of the scope the body stands in, bounded to
            // this inlining: the `$itask$<name>$L` locals scope (when present) is transparent in
            // `walk_scopes_key`, so a label is found from inside it.
            let saved_labels = s.push_body_enum_labels(&task.body_enums, &task.body);
            // §4.5.426: `%m` inside a task body is `module.task` (IEEE §21.2.1), not the
            // caller's block chain — the inlined body lowers under `[task]`.
            // §4.5.435: rooted at the DECLARING instance, not the caller's generate scope.
            let (saved_scope, saved_root) = s.disp_swap_inlined(&tname);
            // A package task's body resolves in its own package (`pkg_body_scope.rs`) —
            // the fourth lane to push this scope; without it `import pk::ts;` left a
            // STATIC task's read of its package's constant `C` as `undeclared
            // net/variable t.C` (both oracles run it), and its read of a package
            // variable bound to the caller's same-named net.
            let pushed_pkg = s.rtn_key_pkg(&tname);
            if let Some(pk) = pushed_pkg.clone() {
                let declared = pkg_body_scope::rtn_declared_names(
                    &task.ports,
                    &task.body_decls,
                    &task.body_enums,
                    &task.body,
                    None,
                );
                s.push_rtn_pkg_scope(pk, &task.name.name, decl_scope::RtnKind::Task, declared);
            }
            s.respell.lowered(&task.name, None);
            // A static local is found in the scope the task's own variables stand in. One that is not
            // static is a variable of the call.
            let per_call = tlocals.iter().any(|(_, d)| !rtn_store::is_static_item(d));
            s.with_read_mark(body_mark, |s| {
                if tlocals.is_empty() {
                    s.with_body_formals(names, hidden, |s| s.inline_task_body(b, &task.body));
                } else {
                    let rule = s.auto_rule(&task);
                    let each_runner = rule == Some(auto_calls::Rule::EachRunner);
                    s.with_call_scope(&tname, per_call, each_runner, |s| {
                        s.with_body_formals(names, hidden, |s| {
                            let autos = rule.map(|_| inline_task_locals::auto_locals(&tlocals));
                            let autos = autos.unwrap_or_default();
                            let outer_autos = std::mem::replace(&mut s.inline_autos, autos);
                            let anew = rule.is_some();
                            s.hoist_inline_task_locals(b, &home, &tname, &task, &tlocals, anew);
                            // Inside a frame a block's initializers run at the block's entry: not a
                            // static local's, which ran before any process started.
                            let done = Self::static_decl_offsets(&tlocals);
                            let outer = std::mem::replace(&mut s.frame_hoisted_decls, done);
                            s.inline_task_body(b, &task.body);
                            s.frame_hoisted_decls = outer;
                            s.inline_autos = outer_autos;
                        });
                    });
                }
            });
            if pushed_pkg.is_some() {
                s.pop_rtn_pkg_scope();
            }
            s.lex.disp_restore_chain(saved_scope);
            s.lex.disp_restore_root(saved_root);
            s.put_consts_back(saved_labels);
        });
        self.inline_stack.pop();

        // Copy-OUT each output/inout formal to its caller net AFTER the body. A
        // single write per formal (no intermediate caller-net glitch); the
        // assignment resizes (sign/zero-extends per the formal's signedness) from
        // the formal width to the caller width. For a `return`-bearing body this
        // sits in the convergence exit block, so it runs on every return path.
        // ENG-2 R1: a `const ref` copy-out is never a write of the calling block, a `ref`
        // one writes what the body writes of the formal — decided in the settle from the
        // statement's record (`read_set.rs`), never here.
        for (caller_lval, local, sp) in &copy_out {
            let rd = self.with_read_mark(body_mark, |s| {
                s.push_expr(ir::Expr::Signal {
                    net: *local,
                    word: None,
                })
            });
            let cout = self.push_stmt(ir::Stmt::BlockingAssign {
                lhs: caller_lval.clone(),
                rhs: rd,
            });
            self.rs.copy_out.insert(cout);
            match sp {
                ast::TfDirSpelling::Declared => {}
                ast::TfDirSpelling::Ref => {
                    self.note_ref_copy(cout, read_set::RefFormal::Ref, *local)
                }
                ast::TfDirSpelling::ConstRef => {
                    self.note_ref_copy(cout, read_set::RefFormal::ConstRef, *local)
                }
            }
            b.push_stmt_id(cout);
        }
        if task.is_void_fn {
            self.rs
                .void_locals
                .extend(first_net as u32..self.nets.len() as u32);
        }

        // the caller's names again, so sibling/outer code is unaffected.
        self.subst = outer_in;
        self.out_subst = outer_out;
        self.dyn_subst = outer_dyn;
    }

    /// Lower an inline-task body with the `return`-exit-block gating (a `return;`
    /// jumps to a fresh convergence block scoped to THIS task; cur_return is
    /// saved/restored so a nested return never escapes to the caller's exit).
    pub(crate) fn inline_task_body(&mut self, b: &mut ProcessBuilder, body: &ast::Stmt) {
        // §5.2 Q-WEXTPOS C3: the task's own text is located again under a mask (`wext.rs`).
        self.wext_located(|s| {
            if body_has_return(body) {
                let saved_ret = s.cur_return.take();
                let exit = b.new_block();
                s.cur_return = Some((None, exit));
                s.lower_parsed(b, body);
                b.goto(exit);
                b.start_block(exit);
                s.cur_return = saved_ret;
            } else {
                s.lower_parsed(b, body);
            }
        });
    }
}

/// R6: the direction word to print for a tf-port, as the USER spelled it.
///
/// `ref` and `const ref` both desugar to `PortDir::Inout` in the parser (a
/// copy-in/copy-out approximation of pass-by-reference), so `p.dir` alone made a
/// diagnostic about `task t(ref string s)` say "inout formal" — a word that
/// appears nowhere in the source, sending the reader looking for a direction they
/// never wrote. `TfDirSpelling` carries the original keyword for exactly this.
pub(crate) fn tf_dir_word(p: &ast::TfPort) -> &'static str {
    match (p.dir_spelling, p.dir) {
        (ast::TfDirSpelling::Ref, _) => "ref",
        (ast::TfDirSpelling::ConstRef, _) => "const ref",
        (_, ast::PortDir::Output) => "output",
        (_, ast::PortDir::Inout) => "inout",
        (_, ast::PortDir::Input) => "input",
    }
}
