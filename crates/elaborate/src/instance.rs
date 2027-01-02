//! module instantiation — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// Which pass of [`Elaborator::bind_enum_labels_of`] is running.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LabelPass {
    /// The module body's declaration-order walk: bind only when every input is already a
    /// fact, and record what was bound.
    Prepass,
    /// The module body's pass after the walk, and a generate scope's first (Nets) phase:
    /// bind every label, report a label that does not fold or fit, verify the prepass.
    Final,
    /// A generate scope's later phases re-walk the same items (§3 ⑤ⓗ) and bind again,
    /// as the scope's parameters do, which puts back a range a routine body's genvar
    /// replay cleared at the same key. Only a carried typedef gets here (`gen_enum.rs`),
    /// so its inputs are the facts the Nets phase read; nothing reports twice.
    GenRepeat,
}

impl Elaborator<'_> {
    /// Bind one `typedef enum`'s labels as module-scope constants.
    ///
    /// ⭐⭐ Called TWICE, and that is the design. Labels are const declarations, so
    /// they belong in the same DECL-ORDER walk the body parameters already use — a
    /// `localparam` written after a typedef must see its labels, and both oracles
    /// agree: `typedef enum logic [31:0] {EA = 32'hAB34} e_t; localparam logic
    /// [31:0] Q = EA;` is 43828 in iverilog and verilator and was `E3009 undefined
    /// name` here. So this runs from the (3b) walk, in order, as `LabelPass::Prepass`.
    ///
    /// ⚠️ …and AGAIN afterwards, not instead. Moving the binding wholesale into the
    /// decl-order walk would break the other direction: a label whose value names a
    /// LATER parameter (`typedef enum {X = LP} e_t; localparam LP = 5;`) folds today,
    /// and that shape is an ORACLE SPLIT — iverilog rejects it (*"Unable to bind"*),
    /// verilator accepts it. So the pass after the walk stays, and binds what the
    /// pre-pass declined. `restore_params` unwinds in reverse, so a label bound by
    /// both leaves the pre-module value behind either way.
    ///
    /// ⚠️⚠️ **Running it twice is sound only if the two passes bind the SAME thing**,
    /// and the first version of this shipped without checking. Two review lenses each
    /// measured the same two mechanisms independently, and a third only one of them
    /// saw. All three have one shape: a consumer that folds BETWEEN the two passes
    /// keeps pass 1's answer while everything after it keeps pass 2's, so ONE LABEL
    /// HAS TWO VALUES IN ONE ELABORATION at exit 0 — the defect the `const_mask`
    /// comment below says it fixed, re-opened one pass over.
    ///
    /// 1. `{A = LP, B}` — skipping an unfoldable `A` skipped the `next` counter with
    ///    it, so `B` bound 0; `localparam Q = B;` folded 0 while `B` itself read 6.
    /// 2. `enum logic [W-1:0] {A = -8'sd2}` with `W` declared BELOW — `enum_base_width`
    ///    was `None` in pass 1, so the mask never ran and the raw `-2` was bound, and
    ///    `localparam [15:0] Q = A;` folded `fffe` where pass 2 makes `A` 254.
    /// 3. `import pk::*` beside a body `localparam` of the same name — the label's
    ///    value resolved to the IMPORT in pass 1 and to the local declaration in
    ///    pass 2.
    ///
    /// The gate below removes 1 and 2 by declining the WHOLE typedef rather than one
    /// label: pass 1 binds an enum only when every label's value folds and the base's
    /// width and range are already facts. 3 is not a shape a gate can see — the fold
    /// SUCCEEDS, with a different answer — so `enum_label_prepass` records what pass 1
    /// bound and pass 2 VERIFIES it, which also catches whatever mechanism 4 is.
    ///
    /// ⚠️ And pass 2 is no longer literally unchanged: it now runs with pass 1's
    /// bindings visible, so `typedef enum {A = B} e1_t; typedef enum {B = 5} e2_t;`
    /// folds where it used to be loud (verilator agrees; iverilog rejects it).
    ///
    /// `Prepass` also suppresses `check_enum_label_fits`, so one illegal label still
    /// reports once.
    pub(crate) fn bind_enum_labels_of(
        &mut self,
        td: &ast::TypedefDecl,
        saved_params: &mut Vec<(NewKey, Option<i64>)>,
        pass: LabelPass,
    ) {
        #[allow(irrefutable_let_patterns)]
        if let ast::TypedefKind::Enum {
            base,
            signed,
            labels,
        } = &td.kind
        {
            // A label carries the enum base's DECLARED width so it reads at its
            // real self-width in a concat (`{4'h5, STATE}`), not 32 bits — the
            // `param_meta` twin of the localparam path above. §4.5.158: the label
            // also carries the enum's DECLARED sign (`signed`) so a POSITIVE label
            // of a SIGNED enum stays signed in a relational/collective context
            // (`enum byte {B=2}; v > B` = signed).
            //
            // ⚠️ It carries the DECLARED sign and nothing else. §4.5.154 also OR-ed
            // in `v < 0` to keep a negative label signed on an unsigned base, on the
            // grounds that such a base is illegal anyway and signed was the graceful
            // reading. It is not the reading either oracle takes: for
            // `enum logic [7:0] { A = -8'sd2 }` both print `A` as **254**, `A < 0`
            // as **0** and `A * 8'sd1` as **254**, and both fold `logic [15:0] LP = A`
            // to `00fe` — the value is stored at the declared width and the declared
            // width is unsigned, so the sign is simply gone. vita said -2, 1, -2 and
            // `fffe`. The clause also made vita disagree with ITSELF: `%h`, a select,
            // `$bits`, `-`, `+`, a concat, a `case` and the enum VARIABLE were all
            // already unsigned, so one label read two ways in one design.
            // §4.5.158: a base-less `enum {…}` is `int` (32-bit) — give its labels
            // an explicit 32-bit `param_meta` so the sign fix below reaches them too
            // (`enum_base_width` returns None for a rangeless base). An unfoldable
            // range stays None (unknown width, value-inferred as before).
            let base_w = self
                .enum_base_width(base)
                .or_else(|| base.is_none().then_some(32u32));
            // …and the declared RANGE beside it, so a select of a label folds
            // in the constant domain and normalizes at runtime. See
            // `enum_base_range`.
            let base_range = self.enum_base_range(base);
            // ⚠️ THE GATE. In the decl-order pre-pass, bind this enum only when every
            // input the binding reads is ALREADY a fact — otherwise decline the whole
            // typedef and leave it to the pass after the walk, which is exactly what
            // happened before this pass existed. A per-LABEL skip is not enough: the
            // labels share the `next` counter and the base's width, so one label that
            // cannot fold makes every later label's binding differ between the passes.
            if pass != LabelPass::Final
                && (base_range.is_none()
                    || (base.is_some() && base_w.is_none())
                    || labels.iter().any(|lab| {
                        lab.value
                            .as_ref()
                            .is_some_and(|e| self.const_eval_in_scope(e).is_none())
                    }))
            {
                return;
            }
            let mut next: i64 = 0;
            for lab in labels {
                // The gate above guarantees every value folds outside `Final`, so this
                // diagnostic belongs to that pass alone.
                let v = match &lab.value {
                    Some(e) => self.const_eval_in_scope(e).unwrap_or_else(|| {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "enum label `{}` value is not a foldable constant",
                                lab.name.name
                            ),
                        );
                        0
                    }),
                    None => next,
                };
                // §6.19 first, on the value as WRITTEN — the mask below would
                // hide the very thing this reports.
                if pass == LabelPass::Final {
                    self.check_enum_label_fits(
                        base,
                        *signed,
                        &lab.name.name,
                        v,
                        lab.value.is_some(),
                    );
                }
                // ⭐ …and the VALUE is stored CANONICAL at that width. A label is
                // declared at a width and a sign, and both oracles read it that way:
                // `enum logic [7:0] { A = -8'sd2 }` folds
                // `localparam logic [15:0] LP = A;` to `00fe`, because the -2 never
                // survives the 8 unsigned bits it was declared in. Storing the raw
                // i64 left the constant domain to re-derive a sign the label no
                // longer has — `fffe` — while the RUNTIME read of the same label was
                // already 254, so one label had two values in one design.
                // `const_mask` is the identity for a signed base and for any
                // in-range non-negative label, so this moves exactly the cells that
                // were wrong.
                let v = match base_w {
                    Some(w) => Self::const_mask(v, w, *signed),
                    None => v,
                };
                let key = self.mint_key(&Decl::of(&lab.name));
                // V33-3: remember that this constant is a LABEL and which enum
                // declared it, so `LA.name()` can be told from `u1.f(x)` when
                // the deferred hierarchical-call resolver writes its message —
                // and so that message can name the type to declare.
                self.enum_label_types
                    .insert_new(key.clone(), td.name.name.clone());
                if let Some(w) = base_w {
                    self.set_meta(key.clone(), (w, *signed));
                }
                // ⭐ RECORD (pass 1) / VERIFY (pass 2). See the header: two bindings
                // are sound only if they agree, and the gate above removes only the
                // mechanisms two lenses actually measured.
                match pass {
                    LabelPass::Prepass => {
                        self.enum_label_prepass
                            .insert_new(key.clone(), (v, base_w, base_range));
                    }
                    LabelPass::Final => {
                        if let Some(pre) = self.enum_label_prepass.remove_new(&key) {
                            if pre != (v, base_w, base_range) {
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "enum label `{}` folds to two different constants in \
                                         one module: a name its value depends on is \
                                         re-declared after the `typedef`, so anything written \
                                         between the two reads a different value",
                                        lab.name.name
                                    ),
                                );
                            }
                        }
                    }
                    LabelPass::GenRepeat => {}
                }
                let prev = self.bind_param_value(key.clone(), v);
                self.bind_param_range(&key, base_range);
                saved_params.push((key, prev));
                next = v.wrapping_add(1);
            }
        }
    }

    /// Is this expression's SIGNEDNESS readable from the syntax alone?
    ///
    /// True for a literal and for any operator tree over literals — the set whose sign
    /// no side table can contradict. False as soon as a NAME, a call or a system
    /// function is involved, because the recorded signedness of a name is the sign of
    /// its DECLARED INITIALIZER, and §6.20.2 lets a later override replace the type.
    /// Used by the `defparam` collector: a sign it cannot read is left unrecorded
    /// rather than guessed.
    fn sign_is_syntactically_evident(e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::IntLit { .. } => true,
            ast::ExprKind::Paren { inner } => Self::sign_is_syntactically_evident(inner),
            ast::ExprKind::Unary { operand, .. } => Self::sign_is_syntactically_evident(operand),
            ast::ExprKind::Binary { lhs, rhs, .. } => {
                Self::sign_is_syntactically_evident(lhs) && Self::sign_is_syntactically_evident(rhs)
            }
            _ => false,
        }
    }
}

impl Elaborator<'_> {
    /// Delay multiplier `M = 10^(unit_exp − global_prec_exp)` for module `name`
    /// (≥ 1, since every module's `unit_exp ≥ global_prec_exp`). A module absent from
    /// the map (the no-timescale base) defaults to `unit_exp = global_prec_exp` ⇒ M=1.
    /// The exponent is capped at 18 so `10u64.pow` never overflows on an absurd ratio.
    pub(crate) fn module_mult(&self, name: &str) -> u64 {
        let u = self
            .mod_unit_exp
            .get(name)
            .copied()
            .unwrap_or(self.global_prec_exp);
        let diff = (u - self.global_prec_exp).max(0) as u32;
        10u64.pow(diff.min(18))
    }

    /// `S = 10^(prec_exp − global_prec_exp)` for module `name`: one step of the
    /// module's OWN precision in global ticks (≥ 1). A module absent from the
    /// map (legacy 4-arg entry / no-timescale base) defaults to prec == global
    /// ⇒ S = 1 ⇒ the two-stage delay conversion degenerates to the old single
    /// rounding. Same 18-exponent cap as [`Self::module_mult`].
    pub(crate) fn module_prec_mult(&self, name: &str) -> u64 {
        let p = self
            .mod_prec_exp
            .get(name)
            .copied()
            .unwrap_or(self.global_prec_exp);
        let diff = (p - self.global_prec_exp).max(0) as u32;
        10u64.pow(diff.min(18))
    }

    /// Record a fork's join MODE into the side table. The engine's lookup is
    /// total-or-fatal, so every fork MUST record. A base-process fork keys by
    /// `(cur_proc, process-local join_bb)`. Stage-1 fork-in-frame: a fork inside a
    /// routine's body (`in_frame_body`) instead collects `(local join_bb, mode)` into
    /// `pending_fork_modes`, rebased to `(FRAME_FORK_KEY, global join_bb)` at the body
    /// flush (the same +base rebase the nested task-call keys use), because its blocks
    /// live in the global `func_blocks` arena and its mode must not depend on which
    /// process runs the routine.
    pub(crate) fn record_fork_mode(&mut self, join: ast::JoinKind, join_bb: u32) {
        let mode = match join {
            ast::JoinKind::Join => JoinMode::All,
            ast::JoinKind::JoinAny => JoinMode::Any,
            ast::JoinKind::JoinNone => JoinMode::None,
        };
        if self.in_frame_body {
            self.pending_fork_modes.push((join_bb, mode));
        } else {
            self.fork_modes.insert((self.cur_proc, join_bb), mode);
        }
    }

    /// Recursively elaborate ONE module instance into the flat SimIr.
    ///
    /// Bookkeeping order is the load-bearing determinism contract:
    ///  (1) cycle guard; (2) reserve the Instance slot + record `first_net`;
    ///  (3) bind params (so width exprs fold); (4) create THIS instance's nets
    ///  (ANSI ports, then body NetVarDecls — declaration order); (5) patch
    ///  `net_count`; (6) wire ports (parent expr ↔ child port net) as cont-assigns;
    ///  (7) lower THIS body's cont-assigns + processes; (8) recurse into child
    ///  instances in body declaration order.
    ///
    /// Step (8) runs strictly AFTER (4), so the parent's `[first_net,
    /// first_net+net_count)` slice is a contiguous run with no child nets spliced
    /// in — the Instance slice invariant.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn elaborate_instance(
        &mut self,
        module: &ast::ModuleDecl,
        inst_path: &ScopeRef,
        parent_inst: Option<u32>,
        param_overrides: &[ResolvedOverride],
        binding: PortBinding<'_>,
        map: &ModuleMap<'_>,
        rank_key: crate::var_init::RankKey,
        inst_span: Option<ast::Span>,
    ) {
        // (1) CYCLE GUARD — recursive instantiation is illegal (LRM). Bail this
        //     subtree WITHOUT creating any net/Instance so the arena stays valid.
        if self.inst_stack.iter().any(|m| m == &module.name.name) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "recursive module instantiation of `{}` (cycle: {} -> {})",
                    module.name.name,
                    self.inst_stack.join(" -> "),
                    module.name.name
                ),
            );
            return;
        }
        self.inst_stack.push(module.name.name.clone());
        // The directive governs the module's DECLARATION site, so it is saved/restored
        // around this instance rather than inherited from the instantiator: a module
        // compiled under `default_nettype none keeps that policy wherever it is used.
        let saved_nettype = std::mem::replace(&mut self.cur_nettype_none, module.nettype_none);

        // (2) reserve Instance slot + first_net cursor.
        let inst_id = self.instances.len() as u32;
        let first_net = self.nets.len() as u32;
        self.instances.push(ir::Instance {
            parent: parent_inst,
            module: 0, // sim-engine ignores this; 0 for v3 (no module table needed)
            first_net,
            net_count: 0, // patched in (5)
        });
        // Design-structure export sidecar (parallel to `instances`): the module name and
        // full dotted path this instance elaborates, for `--hier-tree` / `--inst-paths`.
        self.instances_info.push(driver::InstanceRow {
            path: self.lex.scope_shown(inst_path),
            module: module.name.name.clone(),
            parent: parent_inst,
        });

        // The initializers of static routines' locals recorded below belong to this instance.
        let static_inits_from = self.static_inits.len();

        // Enter this instance's scope (restored before returning).
        let parent_prefix = self.lex.scope_carry();
        let saved_prefix = self.lex.scope_swap(inst_path);
        let saved_inst_prefix = self.lex.mark_swap(Mark::Inst, inst_path);
        // The key into `module_facts` for this body's hierarchical leaves
        // (`expr_size_hier`) — the module being lowered, not the instance path.
        let saved_module = std::mem::replace(&mut self.cur_module, module.name.name.clone());
        let mut saved_module_span = self.cur_module_span.replace(module.span);
        let cu = self.mod_cu.get(&module.name.name).copied().unwrap_or(0);
        let saved_cu = std::mem::replace(&mut self.cur_cu, cu);
        // AMBIENT source anchor for this subtree: the instantiation site. Port
        // wiring, parameter binding and every structural check happen before any
        // statement sets `cur_span`, so without this they report no location at
        // all — measured on picorv32: 71 diagnostics, 0 with a `file:line:col`.
        // A statement still overrides it and restores it, so the more specific
        // anchor always wins; this only fills the gap where nothing else can,
        // and there is no `return` between here and the restore, so it cannot
        // leak into the parent's scope. A ROOT has no instantiation site and
        // falls back to its own declaration — the only source location that
        // exists for it, and better than being the one class with no anchor.
        let saved_span = self.cur_span.replace(inst_span.unwrap_or(module.name.span));
        // A module body is never "inside a generate", however it was reached. Without this
        // a child instantiated inside a generate elaborated its WHOLE body with the flag
        // stuck on, so its own module-scope block-locals were tagged as generate-owned and
        // claimed by the wrong flush — the ownership question is per-body, and an instance
        // boundary starts a new body.
        // Read BEFORE the flag is cleared: the slot depends on the PARENT's kind.
        let rank_slot = self.rank_slot_for_instance();
        let saved_in_gen = std::mem::replace(&mut self.in_generate_body, false);
        // §4.5.262: and neither is a module body "inside a bind". The band says how THIS
        // instance was reached; the children it declares itself are ordinary body items
        // however their parent got here. Leaving it set made a module reached through a
        // bind key its own children band 1 too — so if that module was itself a bind
        // target, its body children and its bound children collided on band and fell back
        // to comparing a body offset against a compilation-unit one, which is the exact
        // comparison the band exists to prevent.
        let saved_band = std::mem::replace(&mut self.rank_band, 0);
        // The DECLARING position, not a counter — see `with_rank_scope_keyed`.
        self.rank_path.push(rank_slot);
        self.rank_path.push(rank_key.0);
        self.rank_path.push(rank_key.1);
        self.rank_path.push(rank_key.2);
        let saved_rank_seq = std::mem::take(&mut self.rank_seq);
        // Record this as the instance currently being lowered, so a child created
        // inside a generate block can set its `Instance.parent` to `inst_id`.
        let saved_inst = std::mem::replace(&mut self.cur_inst, inst_id);
        // This module's delay multiplier governs every `#delay` and process lowered
        // in its body (restored on the way out, like cur_prefix/cur_inst).
        let new_mult = self.module_mult(&module.name.name);
        let saved_mult = std::mem::replace(&mut self.cur_time_mult, new_mult);
        let new_prec_mult = self.module_prec_mult(&module.name.name);
        let saved_prec_mult = std::mem::replace(&mut self.cur_prec_mult, new_prec_mult);

        // (3) bind params (defaults, then overrides) — BEFORE nets so [W-1:0] folds.
        // Merge any `defparam` overrides targeting THIS instance (FQ `inst_path`)
        // with the instantiation `#()` overrides. A defparam wins over `#()` per
        // IEEE §23.10.1, so it is appended LAST (bind_params is last-write-wins).
        // `remove` CONSUMES the entry — any defparam left in the map after the whole
        // hierarchy is elaborated matched no instance (a typo, or an array `u.N`
        // without an index) and is warned about below (iverilog parity: it warns and
        // the target keeps its default, which is exactly what an unconsumed entry
        // already produces here).
        let dp_overrides: Vec<ResolvedOverride> = self
            .defparams
            .take_at(&self.lex, inst_path)
            .map(|dps| {
                dps.into_iter()
                    .map(
                        |(param, v, fill, sg, smeta, sval, obits, text, real, enum_cast, typed)| {
                            ResolvedOverride {
                                name: Some(param),
                                formal: None,
                                value: v,
                                is_named: true,
                                had_value: true,
                                // Carried verbatim so `bind_one_param` re-folds it at the
                                // TARGET's declared width — the same channel `#(.K('1))`
                                // uses. `v` above is the parent-side 32-bit fold and is the
                                // fallback for everything that is not a fill.
                                fill,
                                // The collector's wide fold, for the same reason as `signed`
                                // and `self_meta` below: one expression must bind one type
                                // whichever channel spells it. `None` here (the old constant)
                                // left the untyped tail reading the DEFAULT initializer's width
                                // on both the `$bits` and the value column.
                                bits: obits,
                                array: None,
                                elem_select: false,
                                enum_cast,
                                typed,
                                // The collector computed this from the expression when its sign
                                // is evident there — see the comment at the collector. It used to
                                // be unconditionally `None` ("stay on the old route"), which
                                // stopped a negative override's sign at bit 63.
                                signed: sg,
                                // The string channel, computed at the collector exactly as the
                                // `#()` collector computes it: `defparam u.P = "str";` onto an
                                // untyped `P` binds 24 bits `737472` like `#(.P("str"))` does
                                // (both oracles), where a hard-coded `None` left it E3009.
                                str: text,
                                // Table 11-21, from the same collector and for the same reason
                                // as `signed` above: `defparam u.P = ~8'h5A` and
                                // `#(.P(~8'h5A))` must bind ONE type.
                                self_meta: smeta,
                                self_val: sval,
                                // The real channel, from the same collector for the same
                                // reason: `defparam u.P = X;` and `#(.P(X))` bind one type.
                                real,
                            }
                        },
                    )
                    .collect()
            })
            .unwrap_or_default();
        // (3a.5, first half) v7 P2-D imports — CONST symbols bind first so body
        //        params and ranges can use them; a later LOCAL declaration of the
        //        same name simply rebinds (local wins, iverilog-pinned).
        //        Function/task imports apply after (3.5) below.
        //
        // §3 ⑤ ⓕ: the imports are applied in TWO passes around `bind_params`. A
        // compilation-unit import and an ANSI HEADER import (`module m import p::*;
        // #(parameter T X = Dflt)`, IEEE §A.1.2 — the parser leads the body with it)
        // exist precisely so the header's own parameter defaults and ranges can name
        // the package's constants (both oracles fold `Dflt`); before this every ibex
        // module header was E3009 on its first default. A BODY import stays in the
        // second pass: a header default naming a constant that a body import brings
        // in is an oracle split (iverilog rejects it, verilator folds it — §26.3 makes
        // an import visible from its own position on), so it stays loud. A header
        // import is one whose span precedes the first header parameter's.
        let import_list: Vec<ast::ImportDecl> = self
            .cu_imports
            .clone()
            .into_iter()
            .chain(module.body.iter().flat_map(|it| {
                match it {
                    ast::ModuleItem::Import(i) => vec![i.clone()],
                    // IEEE §27.3: a bare `generate … endgenerate` REGION is not a scope,
                    // so an `import` written directly in it is a module-scope import
                    // (both oracles apply it). Only the region's direct items — an
                    // import inside a generate block/if/for stays the loud v1 case.
                    ast::ModuleItem::Generate(g) => g
                        .items
                        .iter()
                        .filter_map(|gi| match gi {
                            ast::GenItem::Item(b) => match &**b {
                                ast::ModuleItem::Import(i) => Some(i.clone()),
                                _ => None,
                            },
                            _ => None,
                        })
                        .collect(),
                    _ => Vec::new(),
                }
            }))
            .collect();
        // SVPART: wildcard-import ambiguity (IEEE §26.8). Track each wildcard-bound
        // name's origin package and the names bound by an EXPLICIT import (which
        // always wins). A name made available by two DIFFERENT wildcard imports is
        // ambiguous → unbound, so referencing it is a loud "undefined" at the use
        // site (never a silent last-wins value), while an UNUSED ambiguous name is
        // no error — exactly IEEE's "ambiguous only when referenced".
        let saved_scope_imports = std::mem::replace(&mut self.scope_imports, import_list.clone());
        let mut wc_origin: crate::package::WildcardOrigins = Keyed::default();
        let mut explicit_imports: crate::package::ExplicitImports = Keyed::default();
        // The module's own declared names shadow a wildcard import (§26.3) — the
        // same set the GAP-G array guard below reads, gathered once, here, because
        // the imports bind BEFORE the nets are declared.
        let names = self.gather_local_decl_names(module);
        // §2 🆕 U: …and with the module's own enum LABELS, the names an EXPLICIT import
        // collides with (§26.3). A SEPARATE set: `names` is the wildcard skip set and
        // `local_decl_names`, and neither may gain the labels (see
        // `apply_import_consts`' `conflict_names`).
        let conflict_names: std::collections::BTreeSet<String> = names
            .iter()
            .cloned()
            .chain(decl_collide::own_region_enum_labels(
                module,
                UnitKind::Module,
            ))
            .collect();
        let n_cu = self.cu_imports.len();
        let is_header_import =
            |i: usize, imp: &ast::ImportDecl| Self::import_precedes_header(module, n_cu, i, imp);
        // §2 🆕 U, §26.3 position: where each import is written — the compilation unit,
        // or this module at a position segment (how many of its own items precede it).
        let item_starts = crate::package::scope_item_starts(module);
        let site_of = |i: usize, imp: &ast::ImportDecl| {
            if i < n_cu {
                crate::package::ImportSite::Unit
            } else {
                crate::package::ImportSite::Module(crate::package::import_segment(
                    &item_starts,
                    imp,
                ))
            }
        };
        // §4.5.186: collect this module's functions into `const_func_table` BEFORE the
        // header parameter fold (`bind_params`) and the body fold, so a header default
        // `#(parameter int X = f(4))` and a `localparam W = f(N)` interpret `f` at
        // compile time (both oracles fold both; the table used to be filled after
        // `bind_params`, so the header spelling was E3009). (`func_table` is populated
        // later, in pass 3.5.) Saved/restored with `func_table` at the module-scope
        // exit. §2 🆕 L ⓦ: an imported package's functions join the table at each
        // import (`apply_import_const_funcs`, §26.3: a local definition wins a
        // wildcard, an explicit import wins, two wildcards of one name are
        // ambiguous), with the package recorded in `const_fn_pkg`.
        // The routines of this table, and of the two of pass 3.5, are declared HERE, at this
        // instance's own prefix: their text is read there (23.9), and a filled default is checked
        // against it (`default_binding_matches_decl_scope`).
        let mut saved_decl_scope = self.lex.mark_swap_here(Mark::TfDecl);
        let mut saved_const_funcs = std::mem::take(&mut self.const_func_table);
        let mut saved_const_fn_pkg = std::mem::take(&mut self.const_fn_pkg);
        let mut local_const_funcs: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        for item in &module.body {
            if let ast::ModuleItem::Func(f) = item {
                self.const_func_table.insert(f.name.name.clone(), f.clone());
                local_const_funcs.insert(f.name.name.clone());
            }
        }
        let mut wc_const_fn: BTreeMap<String, String> = BTreeMap::new();
        let mut explicit_const_fn: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        let mut saved_params: Vec<(NewKey, Option<i64>)> = Vec::new();
        for (i, imp) in import_list.iter().enumerate() {
            if is_header_import(i, imp) {
                self.apply_import_consts(
                    imp,
                    &mut saved_params,
                    &mut wc_origin,
                    &mut explicit_imports,
                    &names,
                    &conflict_names,
                    site_of(i, imp),
                );
                self.apply_import_const_funcs(
                    imp,
                    &local_const_funcs,
                    &mut wc_const_fn,
                    &mut explicit_const_fn,
                    i < n_cu,
                );
            }
        }
        // The parent's select census is not this module's: header parameters bind
        // with none (`$bits` of a select declines there), the body with its own.
        let saved_select_scope = self.select_scope.take();
        let param_ovr = {
            let (sp, ovr) = if dp_overrides.is_empty() {
                self.bind_params(module, param_overrides)
            } else {
                let mut merged = param_overrides.to_vec();
                merged.extend(dp_overrides);
                self.bind_params(module, &merged)
            };
            saved_params.extend(sp);
            ovr
        };
        // (3a.5, second half) the body imports.
        for (i, imp) in import_list.iter().enumerate() {
            if !is_header_import(i, imp) {
                self.apply_import_consts(
                    imp,
                    &mut saved_params,
                    &mut wc_origin,
                    &mut explicit_imports,
                    &names,
                    &conflict_names,
                    site_of(i, imp),
                );
                self.apply_import_const_funcs(
                    imp,
                    &local_const_funcs,
                    &mut wc_const_fn,
                    &mut explicit_const_fn,
                    i < n_cu,
                );
            }
        }

        // (3b) BODY-level `parameter`/`localparam` (a `ModuleItem::Param`, NOT in
        //      the ANSI `#(...)` header that `bind_params` handles). Bind in decl
        //      order — a `localparam C = A*B+1` may reference an earlier param —
        //      BEFORE nets so `[W-1:0]` folds and runtime refs (`x = P`) resolve.
        //      Net decls in the SAME walk pre-register their widths (v7), so a
        //      decl-order `localparam X = $bits(mem[0])` folds too.
        // GAP-G shadow guard: gather every bare name this module declares
        // locally (header params, ports, top-level body nets/params) BEFORE any
        // body const-eval, so a local name that shadows a wildcard-imported array
        // is known regardless of decl order (catches forward refs and ports).
        // IEEE §6.10 ordering — see the `decl_pos` field doc. Same walk as `names`.
        let dpos = self.gather_decl_positions(module);
        let mut saved_decl_pos =
            std::mem::replace(&mut self.decl_pos, lexscope::NameMap::fr_of(dpos));
        let mut saved_dpos_scope = self.lex.mark_swap_here(Mark::DeclPos);
        let mut saved_dpos_range =
            std::mem::replace(&mut self.decl_pos_range, (module.span.lo, module.span.hi));
        let dbl = self.gather_block_local_names(module);
        let mut saved_dbl =
            std::mem::replace(&mut self.decl_block_locals, lexscope::NameSet::fr_of(dbl));
        // DUP (round-5): decide which colliding `automatic` block-locals get their
        // own `$blk$<span>` scope (pure AST fn; excludes any name that also collides
        // with a module net via `names`). Computed here so both the hoist below and
        // the later body lowering read the SAME decision. See the field doc.
        // `&[]`: package routine bodies are not bound yet at this point (imports are
        // applied in step (3.6) below), so this computation covers `module.body` only
        // and is byte-identical to the pre-package one. It is redone in (3.6a) once
        // the package bodies are in this instance's tables.
        // §2 Scoping row 3: the scoping feed also counts the bare names bound here by
        // a package VARIABLE import — see `names_with_pkg_var_aliases` for the
        // three-lifetime census. A SEPARATE set (trap 1: `names` itself is
        // `apply_import_consts`'s `local_names`, where membership suppresses the
        // import), handed only to the two scoping computations and never to
        // `compute_per_entry_block_locals` (trap 2: opposite polarity there). Both
        // import passes (the header one above and the body one above) have already
        // run at this point, so the aliases are bound.
        let shadow_names = self.names_with_pkg_var_aliases(Some(&names));
        let (scoped_blocks, scoped_gather) =
            Self::compute_scoped_block_locals(module, &shadow_names, &[]);
        if cfg!(debug_assertions) && !self.had_error {
            Self::certify_body_decls(module);
            Self::certify_scoped_set(module, &[], &scoped_blocks, &scoped_gather, "head");
        }
        let saved_scoped_blocks = std::mem::replace(
            &mut self.scoped_block_locals,
            lexscope::BlockNames::fr_of(scoped_blocks),
        );
        let saved_scoped_gather = std::mem::replace(&mut self.scoped_gather, scoped_gather);
        let saved_scoped_fed = std::mem::take(&mut self.scoped_gather_fed);
        // r18 (family D): per-entry automatic-with-init block-locals (same shared-set
        // pattern as `scoped_block_locals` — computed once, read by both phases).
        let per_entry_blocks = Self::compute_per_entry_block_locals(module, &names);
        self.dual_seen(
            crate::DualQ::B17Module,
            || (),
            |_| {
                crate::lexscope::BodyDecls::flat_exact_bodies(
                    &crate::block_local_class::process_bodies(&module.body),
                    &names,
                )
            },
        );
        let saved_per_entry_blocks = std::mem::replace(
            &mut self.per_entry_block_locals,
            lexscope::BlockNames::fr_of(per_entry_blocks),
        );
        let saved_overlapping = std::mem::replace(
            &mut self.timed_blocks,
            Self::compute_timed_blocks(
                module,
                &self.scoped_block_locals,
                &self.pkg_funcs,
                &self.pkg_tasks,
            ),
        );
        // R18-X1: which bare block-local names land on ONE shared flattened net. Same
        // shared-set pattern, and for the same reason: the hoist's own coalesce guard
        // is order-dependent (it fires only once the net exists), so the FIRST
        // declaring block would otherwise be analysed as the sole writer of a net it
        // shares. Depends on `scoped_blocks`, so it is computed after it.
        let coalesced =
            Self::compute_coalesced_block_locals(module, &names, &self.scoped_block_locals);
        let saved_coalesced = std::mem::replace(
            &mut self.coalesced_block_locals,
            lexscope::NameSet::fr_of(coalesced),
        );
        let saved_local_names =
            std::mem::replace(&mut self.local_decl_names, lexscope::NameSet::fr_of(names));
        let saved_prescan = std::mem::replace(&mut self.bits_prescan, lexscope::NameMap::fr_new());
        self.select_scope = Some(crate::select_scope::SelectScope::of_module(module));
        for item in &module.body {
            match item {
                ast::ModuleItem::Param(p) => {
                    // IEEE 1364-2005 §12.2: in a module with no ANSI `#(...)` header
                    // these body declarations ARE the parameter port list, so an
                    // override may target one (`#(.W(8))`, `#(8)`, `defparam u.W=8`,
                    // `-G W=8` — all four resolve through `param_ports`). Binding it
                    // HERE, in the same decl-order walk, is what lets a later
                    // `parameter C = W*2` see the overridden value; and routing it
                    // through the shared `bind_one_param` is what keeps the string /
                    // real / wide / fill / localparam-reject routes to ONE spelling
                    // instead of a second copy that would drift.
                    //
                    // A module that HAS a header list already bound every overridable
                    // name above, and its body parameters are not overridable at all
                    // (iverilog: "Parameter cannot be overridden in the scope it has
                    // been declared in"), so `param_ports` returns the header there.
                    // `targets` is then false for every body name EXCEPT one that
                    // repeats a header name — which iverilog rejects outright ("`W`
                    // has already been declared in this scope") and vita has always
                    // accepted, so the branch decides an illegal design either way.
                    if param_ovr.targets(&p.name.name) {
                        self.bind_one_param(p, &param_ovr, &mut saved_params);
                        continue;
                    }
                    // §4.5.415 (review B F1): this branch is the reduced copy the
                    // `iface_inst.rs` binder comment describes, so the declared-range
                    // gate `bind_one_param` runs must be called here too — the same
                    // `localparam logic [Nope-1:0] X` was loud only when an override
                    // happened to target it.
                    self.check_param_decl_range(p);
                    // N5: a string-valued parameter/localparam (`localparam string S =
                    // "abc"`, or the untyped `localparam S = "abc"`). It has no i64
                    // value, so record its raw literal (FQ-keyed, persistent — walk_scopes_key
                    // only matches from the declaring prefix) and skip the numeric fold.
                    if let Some(raw) = self.param_str_or_folded(p, false) {
                        let key = self.mint_key(&Decl::of(&p.name));
                        self.set_str(key, raw);
                    } else if let Some((v, exact)) = self.param_real_value(p) {
                        // r19: a REAL-valued parameter has no i64 value — same shape as
                        // the string case above, so it rides the same side map and skips
                        // the numeric fold that would otherwise loud-reject it. When the
                        // initializer DID fold to an exact i64, register both: the two
                        // representations agree, so `R/2` divides in the real domain and
                        // `logic [R-1:0]` keeps working in the integer domain.
                        let key = self.mint_key(&Decl::of(&p.name));
                        self.set_real(key.clone(), v);
                        if let Some(i) = exact {
                            // The LOCAL integer view only — an exact-integer real stays
                            // usable as a width and a bound inside this scope. It is
                            // deliberately NOT published to `hier_params`: doing so made
                            // `a.P` resolvable while answering in the wrong domain, and
                            // it also split the answer by whether the declaration
                            // happened to be OVERRIDDEN (only an override or an exact
                            // default ever produced an i64). Hierarchical reads of a
                            // real parameter are loud — ROADMAP §2 owns the axis.
                            saved_params.push((key.clone(), self.bind_param_value(key, i)));
                        }
                    } else {
                        // Unfoldable value = LOUD error (never a silent 0): a parameter
                        // bound to a wrong default poisons every downstream width with
                        // no trace (P0-5). 0 stays only as the post-error recovery value.
                        // A module-BODY parameter/localparam is not on the
                        // instantiation override channel — the default binds.
                        let meta = self.param_decl_width_unoverridden(p);
                        let folded = self.param_decl_fold(p, meta, true);
                        // Wider than the i64 domain — see `wide_param_bits`. Reached
                        // only when the numeric fold DECLINED, so a wide declaration
                        // whose value fits keeps its integer identity.
                        {
                            if let Some(cv) = self.wide_disagreeing_value(&p.value, meta, folded) {
                                self.bind_wide_param_decl(p, true, cv, None);
                                continue;
                            }
                        }
                        let v = folded.unwrap_or_else(|| {
                            self.param_value_unfoldable("parameter", &p.name.name, &p.value, meta);
                            0
                        });
                        // Same as the generate-scope twin: `meta` already encodes
                        // that no override reached this body parameter.
                        let v = self.coerce_param_value_with(v, meta);
                        let typed = self.typed_const(p, meta);
                        let key = self.mint_key(&Decl::of(&p.name));
                        // DECL-ORDER (`bound/write.rs`): a persistent copy for a
                        // hierarchical read (`dut.LP`) of a body parameter/localparam
                        // (mirrors the header path in bind_params), the meta, the range,
                        // the value, the range bound, the guessed mark.
                        let prev = self.bind_decl(
                            &key,
                            v,
                            meta,
                            // This scope has NO override channel, so the declared default
                            // is always what binds — see `param_decl_range_opt`.
                            |me| me.param_decl_range_opt(p, true),
                            |me| me.own_mark(p, typed),
                        );
                        saved_params.push((key, prev));
                    }
                }
                // ⭐ A `typedef enum`'s LABELS are const declarations, so they bind HERE,
                // in declaration order, beside the parameters — see
                // `bind_enum_labels_of` for why this pass is additive and runs again
                // after the walk rather than replacing it.
                ast::ModuleItem::Typedef(td) => {
                    self.bind_enum_labels_of(td, &mut saved_params, LabelPass::Prepass);
                }
                ast::ModuleItem::NetVar(d) => {
                    self.prescan_net_bits(d);
                    // GAP-G: capture a const array param's element values in
                    // DECL ORDER, so a later same-walk `localparam X = ROT[2]`
                    // folds (the array param net itself is created later, in the
                    // Nets phase — too late for this bind).
                    self.capture_const_array_vals(d);
                }
                // A2b-prereq S2: record declared genvar names persistently —
                // their `params` binding is transient (unroll-only), but the
                // constant-shadow guard must see them at any lowering point.
                ast::ModuleItem::Genvar { names, .. } => {
                    for n in names {
                        let key = self.mint_key(&Decl::of(n));
                        self.genvar_decls.insert_new(key);
                    }
                }
                _ => {}
            }
        }

        // (3c) `typedef enum {…}` labels → integer constants (RED=0, GREEN=1, …),
        //      registered like localparams so a runtime `c = GREEN` folds. An
        //      explicit `LABEL = expr` resets the running counter (next = expr+1).
        for item in &module.body {
            if let ast::ModuleItem::Typedef(td) = item {
                self.bind_enum_labels_of(td, &mut saved_params, LabelPass::Final);
            }
        }

        // (3.5) collect THIS module's functions/tasks (bare name → def) for inline
        //       expansion at call sites (pass 7). Saved/restored so a sibling/parent
        //       instance of another module does not inherit them. Functions are not
        //       hierarchical in v1, so the bare name is the key.
        let mut saved_funcs = std::mem::take(&mut self.func_table);
        let mut saved_tasks = std::mem::take(&mut self.task_table);
        let mut saved_rtn_pkg = std::mem::take(&mut self.rtn_pkg);
        // §27.3 twin of `rtn_pkg`: generate-scoped routine keys are registered by the
        // generate Nets walk below and are module-local like the tables they key.
        let mut saved_rtn_dscope = std::mem::take(&mut self.rtn_decl_scope);
        let mut saved_rtn_dgv = std::mem::take(&mut self.rtn_decl_genvars);
        // R5-B: the inout-function set is module-local too (it is rebuilt by this
        // module's `lower_frame_funcs`), so a nested child instance elaborated in the
        // middle of this module must not clobber it — save/restore alongside func_table.
        let saved_inout_funcs = std::mem::take(&mut self.inout_func_names);
        // §3.b: same rebuild path, same module-local lifetime.
        let saved_body_write_funcs = std::mem::take(&mut self.body_write_func_names);
        // §4.5.179: dyn-formal-function set is module-local too (same rebuild path).
        let saved_dyn_formal_funcs = std::mem::take(&mut self.dyn_formal_func_names);
        // B1 frame-call: the frame-func name→id map is module-local (a sibling
        // module's call must never divert to this module's func). The global
        // `funcs`/`func_blocks`/`func_metas` arenas are NOT saved (they accumulate).
        let mut saved_frame_idx = std::mem::take(&mut self.frame_idx);
        let saved_task_frame_idx = std::mem::take(&mut self.task_frame_idx); // B2
                                                                             // Named SVA seq/prop decls collected in the SAME whole-body prescan, so an
                                                                             // `assert property(p)` BEFORE `property p; …` (forward reference) resolves —
                                                                             // identical mechanism to func/task. Saved/restored alongside.
        let saved_seqs = std::mem::take(&mut self.seq_table);
        let saved_props = std::mem::take(&mut self.prop_table);
        let saved_lets = std::mem::take(&mut self.let_table);
        for item in &module.body {
            match item {
                // §3.b `iface-subr`: the registration itself is
                // `register_declared_routine` (`rtn_decl.rs`), shared verbatim with
                // the interface-instance window, which binds a declared routine
                // under the same §26.3 rule. The containment gate stays HERE: the
                // five block-local maps are live from step (3b) above in this lane
                // and only later in that one — see the file's ⚠️.
                ast::ModuleItem::Func(f) => {
                    self.check_block_local_scope_leaks(&f.body);
                    self.register_declared_routine(item);
                }
                ast::ModuleItem::Task(t) => {
                    self.check_block_local_scope_leaks(&t.body);
                    self.register_declared_routine(item);
                }
                ast::ModuleItem::Proc(p) => {
                    self.check_block_local_scope_leaks(&p.body);
                }
                // FIRST declaration wins (insert-if-absent), so the redeclaration
                // warning text is accurate (review 2026-06-16: `BTreeMap::insert`
                // would keep the LAST, contradicting "first declaration used").
                ast::ModuleItem::SequenceDecl(s) => self.register_seq_decl(s),
                ast::ModuleItem::PropertyDecl(p) => self.register_prop_decl(p),
                ast::ModuleItem::LetDecl(l) => self.register_let_decl(l),
                // SVA decls inside a `generate` block are module-global too (slice
                // A4): the prescan walks generate structurally (no const-eval / no
                // genvar binding) so a reference resolves regardless of loop trip
                // count or which branch the const-cond later selects.
                ast::ModuleItem::Generate(g) => self.collect_gen_sva_decls(&g.items),
                // N5: register covergroup TYPES (an instance can precede the decl).
                ast::ModuleItem::Covergroup(cg) => {
                    self.cover_types
                        .entry(cg.name.name.clone())
                        .or_insert_with(|| cg.clone());
                }
                // N4: clocking blocks are lowered by `lower_clocking_blocks` (after
                // the net-creation passes, before the process loop) — see step (6.5).
                _ => {}
            }
        }
        // (3.6) v7 P2-D: imported functions/tasks — LOCAL definitions win
        // (skip-if-present, no spurious redeclare warning). SVPART: the same
        // wildcard-ambiguity rule as consts — a routine name from two different
        // wildcard imports is unbound (loud "unknown function" at the call site,
        // never a silent first-wins), and an explicit import always wins.
        let mut wc_rtn: BTreeMap<String, String> = BTreeMap::new();
        let mut explicit_rtn: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        // Round-3 R2-1: `i < n_cu` is the COMPILATION-UNIT discriminator — the same
        // index `import_precedes_header` reads above, and the same one the constant
        // lane already takes. `import_list` is `cu_imports` chained in front of this
        // module's own imports, so a `$unit` import is exactly a `i < n_cu` one.
        for (i, imp) in import_list.iter().enumerate() {
            self.apply_import_routines(imp, &mut wc_rtn, &mut explicit_rtn, i < n_cu);
        }

        // (3.6a) §2 Scoping (package subroutine block-locals): a package `task`/
        // `function` body is lowered by THIS module's reservers, but it is not in
        // `module.body`, so the (3b) computation above never saw its block spans —
        // no `$blk$<lo>` segment existed and two same-named sibling block-locals in
        // a package routine flattened onto ONE net (measured: `A=44 B=44` where both
        // oracles say `A=44 B=0`). Redo the classification now that the imported
        // bodies are bound, feeding them to the SAME walk with the SAME arguments.
        // The module-only part is recomputed identically (the classifier is a pure
        // function of its inputs), so a design with no package routine is unchanged.
        //
        // The key set and the span dedupe live in `imported_routine_bodies`
        // (`pkg_body_scope.rs`), which the INTERFACE-instance lane
        // (`iface_inst.rs`) calls for the same reason — the two scopes bind package
        // routines the same way, so they classify from one construction.
        let extra = self.imported_routine_bodies();
        if !extra.is_empty() {
            let refs: Vec<&ast::Stmt> = extra.iter().collect();
            let shadow_names = self.names_with_pkg_var_aliases(None);
            let (map, gather) = Self::compute_scoped_block_locals(module, &shadow_names, &refs);
            if cfg!(debug_assertions) && !self.had_error {
                for (ordinal, body) in refs.iter().enumerate() {
                    Self::certify_body(body, "extra", ordinal);
                }
                Self::certify_scoped_set(module, &refs, &map, &gather, "extra");
            }
            self.scoped_block_locals = lexscope::BlockNames::fr_of(map);
            self.scoped_gather = gather;
            self.scoped_gather_fed = refs.iter().map(|b| Self::stmt_span_key(b)).collect();
            // The scope-leak gate a MODULE-declared routine gets in step (3.5)
            // above. A package routine never reached it, so the nested shape it
            // covers (an outer block-local read after an inner same-named,
            // initializer-free declaration) was SILENT here and LOUD in the module
            // twin: measured `I=7 O=7` where both oracles say `I=0 O=7`. Run it on
            // the same bodies, AFTER the map above is installed, so a declaration
            // that now owns a `$blk$<lo>` net is exempt exactly as it is for a
            // module routine.
            for body in &extra {
                self.check_block_local_scope_leaks(body);
            }
        }

        // (4) this instance's nets: ANSI ports, then body NetVarDecls (decl order).
        //     add_net keys through `self.lex.new_key` (the deleted `fq`'s text), so
        //     names become inst_path-prefixed.
        self.elaborate_ports(&module.ports, wext::DeclScope::Module);
        for item in &module.body {
            if let ast::ModuleItem::NetVar(d) = item {
                self.elaborate_netvar_decl(
                    d,
                    &module.ports,
                    &module.body,
                    true,
                    wext::DeclScope::Module,
                );
                // §3.a ⑤ⓚ: a module-body scalar struct variable (`struct_arm.rs`).
                if !d.pattern_members.is_empty() && !d.const_param {
                    for n in d.names.iter().filter(|n| n.unpacked.is_empty()) {
                        self.record_pattern_target(&n.name.name, &d.pattern_members);
                    }
                }
            }
        }
        // Non-ANSI port nets: a body `input/output [w] name;` (a `PortDecl`)
        // declares the port net. `elaborate_ports` only builds ANSI header ports,
        // so without this a non-ANSI module's ports are undeclared. Skip a name a
        // separate `reg`/`wire` NetVarDecl already created (`output y; reg y;` —
        // that path merges the port direction itself).
        for item in &module.body {
            if let ast::ModuleItem::PortDecl(pd) = item {
                let kind = self.port_net_kind(pd.dtype.port(), &pd.shape_param);
                let (width, msb, lsb, signed) = self.range_to_dims(
                    self.shape_kind(kind, &pd.shape_param),
                    pd.dtype.range.as_ref(),
                    self.shape_signed(pd.dtype.signed, &pd.shape_param),
                );
                let dir = map_port_dir(pd.dir);
                let init = default_init(kind, width);
                for (ni, name) in pd.names.iter().enumerate() {
                    if self.symbols.contains_at(&self.lex.at_cur(&name.name)) {
                        continue; // already created by a NetVarDecl
                    }
                    // UNPACKED dims, per name — the non-ANSI twin of the ANSI port
                    // path. `pd.unpacked` is parallel to `pd.names`, so an empty (or
                    // absent) entry is the scalar case and behaves as before.
                    let dims = pd.unpacked.get(ni).map(Vec::as_slice).unwrap_or(&[]);
                    let dim_extents = self.array_dim_extents(dims);
                    let array_len =
                        hdl_ast::range_rules::dims_width_sat(dim_extents.iter().map(|&(_, n)| n));
                    if (array_len as u64) > MAX_ARRAY_LEN {
                        self.error(
                            MsgCode::ElabUnsupported,
                            &format!(
                                "unpacked array port `{}` has {array_len} elements \
                                 (cap {MAX_ARRAY_LEN})",
                                name.name
                            ),
                        );
                        continue;
                    }
                    let net = self.nets.len() as u32;
                    self.add_net_decl(
                        &name.name,
                        &Decl::of(name),
                        ir::NetVar {
                            kind: map_net_kind_or_wire(kind),
                            width,
                            msb,
                            lsb,
                            signed,
                            array_len: array_len.max(1),
                            dir,
                            init: init.clone(),
                        },
                    );
                    // §5.2 Q-WREXT C2 (A1): what this port declaration knew (`wext.rs`).
                    // Q-NETSHAPE: the declared shape is that row's record; kept here until it is.
                    self.record_decl_fact(
                        net,
                        Some(wext::DeclSite::NonAnsiPort),
                        kind,
                        dir,
                        pd.shape_param.is_some(),
                    );
                    if !dims.is_empty() {
                        if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&name.name)) {
                            // Declared per-dim DIRECTION, as a body declaration and an
                            // ANSI port record it. Missing here, a non-ANSI
                            // `output logic [7:0] o [3:0];` took the ascending order:
                            // `o = '{1, 2, 3, 4}` stored `o[3] = 4` where sv2v and
                            // verilator store `o[3] = 1` (§4.5.620 review).
                            let desc: Vec<bool> = dims
                                .iter()
                                .map(|d| match d {
                                    ast::Dim::Range(r) => {
                                        self.range_facts_pair(r).is_ok_and(|f| f.desc())
                                    }
                                    _ => false,
                                })
                                .collect();
                            if desc.iter().any(|&d| d) {
                                self.array_dim_desc.insert(id, desc);
                            }
                            self.record_dim_desc(id, kind, pd.dtype.range.as_ref(), &[], dims);
                            if dim_extents.len() >= 2 || dim_extents.iter().any(|&(lo, _)| lo != 0)
                            {
                                self.array_dims.insert(id, dim_extents.clone());
                            }
                        }
                    } else if net_kind_is_two_state(kind) {
                        // A 2-state port records its kind as the branch above and the ANSI
                        // port do: the engine's `two_state_nets` is read off `intro_kind`,
                        // so without it an x written to a non-ANSI `output bit y;` or
                        // `output int y;` stayed x (iverilog 13.0 reads 0; IEEE 1800
                        // §6.11.2). The 4-state kinds keep the derived descriptor.
                        if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&name.name)) {
                            self.intro_kind.insert(id, kind);
                        }
                    }
                    // WAND/WOR: non-ANSI port net also needs its resolution sidecar.
                    if matches!(kind, ast::NetVarKind::Wand | ast::NetVarKind::Wor) {
                        if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&name.name)) {
                            if matches!(kind, ast::NetVarKind::Wand) {
                                self.wired_and_nets.insert(id);
                            } else {
                                self.wired_or_nets.insert(id);
                            }
                        }
                    }
                }
            }
        }
        // Procedural block-local declarations (`begin: blk integer x; …`). v1 has
        // no per-process automatic frame, so a block-local flattens to a module-
        // scope net — created HERE (Nets phase) so it lands in this instance's net
        // slice and references inside the block resolve instead of erroring E3010.
        for item in &module.body {
            if let ast::ModuleItem::Proc(p) = item {
                self.hoist_block_local_nets(&p.body, &module.ports, &module.body);
            }
        }
        // Generate-block nets belong in THIS instance's contiguous net slice too:
        // unroll the generate, in the Nets phase only, right after the plain
        // body nets so they precede every cont-assign/process (pass 7) that may
        // reference them, and precede child-instance recursion (pass 8).
        // §4.5.256: restart the GENERATE slot's counter for this walk. The four generate
        // walks are the same traversal, so each generate draws the same number in every
        // phase — which the ranks depend on, because a child instance's initializers are
        // ranked during the Instances walk under the path its generate got, while that
        // generate's own flush was ranked during VarInit. Only this slot is reset: the
        // instance slot is visited by ONE walk and must keep counting across it.
        // IEEE 1364-2005 §3.5 — implicit nets are a DECLARATION, so they are created in
        // their own pass BEFORE any item is lowered, exactly like explicit declarations.
        // Doing it at the use site instead makes them order-dependent in a way the
        // standard is not: this body lowers cont-assigns before instances, so
        // `sub u(.o(IMPL)); assign o = IMPL;` declared `IMPL` from the terminal list
        // AFTER the read had already failed with E3010 — one design, two verdicts,
        // decided by the phase order. ONE funnel, one pass, order-free.
        self.declare_implicit_nets(&module.body);
        self.rank_seq[Self::RANK_MOD_GENERATE as usize] = 0;
        self.gen_ctr = 0;
        for item in &module.body {
            if let ast::ModuleItem::Generate(g) = item {
                self.elaborate_generate_scoped(&g.items, GenPhase::Nets, 0, map, false);
            }
        }

        // (5) net_count = nets created for THIS instance only (not children).
        let net_count = self.nets.len() as u32 - first_net;
        self.instances[inst_id as usize].net_count = net_count;

        // (4c) v5 ⑥ (D): flatten DIRECT-body interface instances EARLY (nets
        // phase) — unlike module children (whose nets are per-instance
        // private), interface members ARE the parent-visible API (`i.sig` in
        // pass-7 bodies must resolve). Generate-nested ones flatten in the
        // late pass (8); the per-item registry guard makes both idempotent.
        for item in &module.body {
            if let ast::ModuleItem::Instance(mi) = item {
                if self.nr.is_iface(mi.module_name.id) {
                    self.elaborate_iface_instances(mi, false);
                }
            }
        }

        // (5d) ⓑ-breadth (§25.9): resolve `virtual interface` handles NOW — the
        // bound interface instances exist, so the member alias can be wired.
        for item in &module.body {
            if let ast::ModuleItem::NetVar(d) = item {
                if d.dtype.net() == ast::NetVarKind::VirtualIface {
                    self.elaborate_virtual_iface(d, &module.body);
                }
            }
        }

        // (6) port-connection cont-assigns (parent expr ↔ child port net).
        //
        // ⚠️ `wire_ports` runs inside the CHILD's `elaborate_instance`, but a port
        // connection's actual is a PARENT expression — it is only the name scope
        // that `wire_ports` swaps (`cur_prefix`), and by here every routine table
        // holds the child's declarations. So `leaf u (.i_m(mk(2)))` looked `mk` up
        // in the child and reported "call to undeclared function" for a function
        // the parent declares — and, worse, if the CHILD happened to declare its own
        // `mk`, the parent's connection silently bound the child's. Swap the
        // parent's tables in for the call; they are still live in these locals.
        // With them go the scope that declares their routines (`Mark::TfDecl`) and the
        // module's span, which tells the parent's functions from `$unit`'s. Not
        // `Mark::Inst` or `cur_module`: they are read together and answer nothing here,
        // and the mark alone would make the child's facts answer for the parent's text.
        // Everything else `wire_ports` touches (`symbols`, `nets`, the `.*` block)
        // is child scope and is untouched by the swap.
        std::mem::swap(&mut self.func_table, &mut saved_funcs);
        std::mem::swap(&mut self.const_func_table, &mut saved_const_funcs);
        std::mem::swap(&mut self.const_fn_pkg, &mut saved_const_fn_pkg);
        std::mem::swap(&mut self.task_table, &mut saved_tasks);
        std::mem::swap(&mut self.frame_idx, &mut saved_frame_idx);
        std::mem::swap(&mut self.rtn_pkg, &mut saved_rtn_pkg);
        std::mem::swap(&mut self.rtn_decl_scope, &mut saved_rtn_dscope);
        std::mem::swap(&mut self.rtn_decl_genvars, &mut saved_rtn_dgv);
        std::mem::swap(&mut self.decl_pos, &mut saved_decl_pos);
        self.lex.mark_exchange(Mark::DeclPos, &mut saved_dpos_scope);
        self.lex.mark_exchange(Mark::TfDecl, &mut saved_decl_scope);
        std::mem::swap(&mut self.cur_module_span, &mut saved_module_span);
        std::mem::swap(&mut self.decl_pos_range, &mut saved_dpos_range);
        std::mem::swap(&mut self.decl_block_locals, &mut saved_dbl);
        self.wire_ports(
            module,
            binding,
            &parent_prefix,
            parent_inst.is_none(),
            inst_span,
        );
        std::mem::swap(&mut self.func_table, &mut saved_funcs);
        std::mem::swap(&mut self.const_func_table, &mut saved_const_funcs);
        std::mem::swap(&mut self.const_fn_pkg, &mut saved_const_fn_pkg);
        std::mem::swap(&mut self.task_table, &mut saved_tasks);
        std::mem::swap(&mut self.frame_idx, &mut saved_frame_idx);
        std::mem::swap(&mut self.rtn_pkg, &mut saved_rtn_pkg);
        std::mem::swap(&mut self.rtn_decl_scope, &mut saved_rtn_dscope);
        std::mem::swap(&mut self.rtn_decl_genvars, &mut saved_rtn_dgv);
        std::mem::swap(&mut self.decl_pos, &mut saved_decl_pos);
        self.lex.mark_exchange(Mark::DeclPos, &mut saved_dpos_scope);
        self.lex.mark_exchange(Mark::TfDecl, &mut saved_decl_scope);
        std::mem::swap(&mut self.cur_module_span, &mut saved_module_span);
        std::mem::swap(&mut self.decl_pos_range, &mut saved_dpos_range);
        std::mem::swap(&mut self.decl_block_locals, &mut saved_dbl);

        // (6.5) B1 frame-call: RESERVE + LOWER every automatic/recursive function
        //       BEFORE the body lowering below, so a call site (step 7) can divert
        //       to a reserved FuncId. Runs AFTER the net_count freeze (5) so frame
        //       nets land OUTSIDE this Instance's [first_net, +net_count) slice;
        //       module scope is still active (module nets in `symbols`). No-op when
        //       the module declares no frame functions (frame_idx stays empty).
        self.lower_frame_funcs();

        // N5: register covergroup INSTANCES (allocate their hit-bitmap regs) BEFORE
        // lowering processes, so a `c.sample()` in any process finds the bitmaps
        // regardless of source order.
        for item in &module.body {
            if let ast::ModuleItem::CoverInstance(ci) = item {
                self.register_cover_instance(ci);
            }
        }

        // (6.9) §6.8: emit non-constant variable initializers (`int b = a;`) as ONE
        //       synthesized `initial`. It is not a t0 process any more: the engine runs
        //       the ranked initializer bodies as a PRE-ARM phase (IEEE 1800 §6.21), so it
        //       precedes every user process by construction rather than by ProcId, and
        //       produces no event. Constant inits ride it too (§4.5.257).
        // Decl-time pre-sizes recorded for THIS scope (the `""` key) go first: a routed
        // string array's `new[n]` must precede its element writes. Same position the
        // straight-into-`pending_var_inits` push had, so the module path is unchanged.
        // IEEE 1800-2017 6.20: an array parameter is a constant, so its elements are in
        // place before any initializer of this body runs — a generate block's included,
        // which ranks ahead of the module's own variables.
        let queued = std::mem::take(&mut self.pending_var_inits);
        for item in &module.body {
            if let ast::ModuleItem::NetVar(d) = item {
                if d.const_param {
                    self.collect_var_init_drivers(d);
                }
            }
        }
        self.flush_ranked(Self::RANK_MOD_PARAM);
        self.pending_var_inits = queued;
        // (6.9a) §6.8 for GENERATE scopes: the module-body sweep below walks the
        //        module body ONLY, so an array `'{…}` / non-constant / queue
        //        decl-init inside a generate block was silently dropped. Collect +
        //        flush them (VarInit phase, ONE synthesized `initial` per gen scope)
        //        BEFORE the module pre-sweep and BEFORE the Logic pass, so every
        //        pre-sweep initial precedes the user processes that read it.
        //
        // §4.5.255: BEFORE, not after — measured against live iverilog, a generate
        // scope's statics initialize ahead of the enclosing module's. `genvar i; …
        // begin : g int gm = $random; … end` gives `gm` the first draw and a module
        // `int mm = $random;` the second, in either source order. vita emitted the
        // module sweep first, so every generate-scope initializer read the module's
        // already-initialized values and the module read none of the generate's.
        // §4.5.256: restart the GENERATE slot's counter for this walk. The four generate
        // walks are the same traversal, so each generate draws the same number in every
        // phase — which the ranks depend on, because a child instance's initializers are
        // ranked during the Instances walk under the path its generate got, while that
        // generate's own flush was ranked during VarInit. Only this slot is reset: the
        // instance slot is visited by ONE walk and must keep counting across it.
        //
        // §4.5.263: ONE walk, in declaration order. A generate REGION is transparent
        // (IEEE 1800 §27.3), so a variable written directly inside `generate …
        // endgenerate` is an ordinary module item and must interleave with the module's
        // own by declaration order — `int a; generate int b; endgenerate int c;` draws
        // a, b, c. Two separate loops could not express that. A generate BLOCK still
        // flushes as it is reached, which is before this sweep's own flush at the end,
        // so generate scopes still precede the module's own variables whatever their
        // source position.
        self.rank_seq[Self::RANK_MOD_GENERATE as usize] = 0;
        self.gen_ctr = 0;
        for item in &module.body {
            match item {
                ast::ModuleItem::Generate(g) => {
                    self.elaborate_generate_scoped(&g.items, GenPhase::VarInit, 0, map, false);
                }
                ast::ModuleItem::NetVar(d) if !d.const_param => self.collect_var_init_drivers(d),
                _ => {}
            }
        }
        // Every block-local initializer runs AFTER the module-scope ones above (measured:
        // iverilog initializes module-scope statics first), in declaration order among
        // themselves — see `flush_block_local_inits`, which also flushes the sweep above.
        self.flush_block_local_inits();

        // (6.5) N4 clocking: synthesize preponed-sampled holding nets + a marked
        // commit handler per clocking block, and register `@(cb)` events — AFTER the
        // net passes (source nets resolve) and BEFORE the process loop (so `cb.sig`
        // resolves to its holding net and `@(cb)` to the clocking event).
        self.lower_clocking_blocks(&module.body);

        // (7) lower THIS body: cont-assigns + processes (reuse v1/v2 helpers).
        // §4.5.256: restart the GENERATE slot's counter for this walk. The four generate
        // walks are the same traversal, so each generate draws the same number in every
        // phase — which the ranks depend on, because a child instance's initializers are
        // ranked during the Instances walk under the path its generate got, while that
        // generate's own flush was ranked during VarInit. Only this slot is reset: the
        // instance slot is visited by ONE walk and must keep counting across it.
        self.rank_seq[Self::RANK_MOD_GENERATE as usize] = 0;
        // IEEE §9.2.2.x single-driver check — a pure AST pass, run once here so it
        // sees the whole body before any lowering reorders it.
        self.check_multidriver_processes(&module.body, &module.ports);
        self.gen_ctr = 0;
        for item in &module.body {
            match item {
                ast::ModuleItem::ContAssign(ca) => self.elaborate_cont_assign(ca),
                ast::ModuleItem::Proc(p) => {
                    if self.try_elab_task(p) {
                        continue;
                    }
                    let proc = self.lower_user_proc(p);
                    debug_assert_eq!(
                        self.processes.len() as u32,
                        self.cur_proc,
                        "ProcId mismatch: fork_modes keyed by cur_proc would miss"
                    );
                    self.push_process(proc);
                }
                // (8) handled in the second loop below.
                ast::ModuleItem::Instance(_) => {}
                // Generate: nets already created (pass 4 net-walk); here lower its
                // cont-assigns + processes (Logic phase). Child instances inside it
                // recurse in pass (8) below.
                ast::ModuleItem::Generate(g) => {
                    self.elaborate_generate_scoped(&g.items, GenPhase::Logic, 0, map, false);
                }
                // Func/Task are DEFINITIONS, not logic: collected in step (3.5)
                // and expanded at their call sites (inline). No-op here.
                ast::ModuleItem::Func(_) | ast::ModuleItem::Task(_) => {}
                ast::ModuleItem::Defparam(dp) => {
                    // Collect `defparam inst.param = const;` overrides, keyed by the
                    // FQ child path (`cur_prefix.inst`). Consumed by the child's
                    // `bind_params` in pass 8 (recursion runs AFTER this pass, so the
                    // override is registered first). v1: a DIRECT-child `inst.param`
                    // (exactly 2 segments) with a CONST value — deeper paths and
                    // non-const values are loud (correct-or-loud, not silent-skip).
                    for (path, value) in &dp.assigns {
                        if path.segments.len() != 2 {
                            self.error(
                                MsgCode::ElabUnsupported,
                                "defparam: only a direct-child `instance.param` target \
                                 is supported (a multi-level path is a follow-on)",
                            );
                            continue;
                        }
                        // The i64 fold is ONE channel of four, as it is for `#()`: a
                        // `$signed(8'hFF)` / `$unsigned(-8'sd1)` rhs declines here and
                        // binds through the wide channel (`override_bits`, below), so
                        // the refusal waits until every channel has declined —
                        // `defparam u.P = $signed(8'hFF);` was E3009 where `#(.P(…))`
                        // on the same target binds 8 signed bits (both oracles).
                        let v = self.const_eval_in_scope(value);
                        let param = path.segments[1].name.clone();
                        // A fill literal is carried verbatim ALONGSIDE the fold above:
                        // its width is the TARGET's declared width, which is not known
                        // here, so `v` is only the 32-bit self-determined fold and is
                        // wrong for any target wider than that.
                        let fill = expr_as_fill(value).map(|(k, r)| (k, r.to_string()));
                        // ⭐ …and the EXPRESSION's signedness, computed here because here
                        // is the only place the expression still exists. Without it the
                        // record below carried `signed: None`, which `bind_one_param`
                        // reads as "stay on the route you took before" — so a NEGATIVE
                        // defparam onto a `parameter logic [127:0]` stopped its sign at
                        // bit 63: `defparam u.K = -32'sd7;` was
                        // `0000000000000000fffffffffffffff9` where both oracles give all
                        // ones. The three other override channels compute the same thing
                        // from the same helper, so this is one spelling, not a new rule.
                        // ⚠️⚠️ …but ONLY when the sign is evident from the expression
                        // itself. `const_signed_env`'s name arm reads `param_meta`, whose
                        // `signed` is the DECLARED INITIALIZER's sign — a DEFAULT, not a
                        // fact — and §6.20.2 gives an untyped parameter the type of its
                        // FINAL override. So an untyped parent parameter overridden with
                        // an unsigned value ≥ 2^63 still reports "signed", and forwarding
                        // it (`defparam u.K = PW;`) would sign-extend where both oracles
                        // zero-extend: correct → silent-wrong, at exit 0. Review measured
                        // it on all three channels; the `#()` twin is wrong there too, and
                        // unifying onto the wrong answer is not a fix.
                        //
                        // A literal and an operator tree over literals carry their sign in
                        // the syntax, which is the whole set this row is about
                        // (`-32'sd7`, `-(64'sd1)`). Anything resting on a NAME keeps
                        // `None` = "stay on the route you took before".
                        let sg = Self::sign_is_syntactically_evident(value)
                            .then(|| self.const_signed_env(value, &ConstWidths::new()));
                        // …and the expression's OWN (width, sign) for an operator top,
                        // for the same reason and from the same helper the `#()` channel
                        // uses (ROADMAP §2 row 25). Computed here because here is the
                        // only place the expression still exists; `override_self_meta`
                        // declines every name-bearing tree, so this cannot launder a
                        // `param_meta` width any more than `sg` above can.
                        let (smeta, sval) = self.override_operator_channel(value);
                        // …and the WIDE channel, from the same helper the `#()` collector
                        // calls twenty lines below. Hard-coding it absent made a defparam
                        // of a wide literal the ONLY override channel with no width at
                        // all: `defparam e.P = 33'h1_0000_0003` onto `parameter P = 1`
                        // read `bits=32 val=3` where `#(.P(33'h1_0000_0003))` at least
                        // reported 33. `override_bits` declines a unary or arithmetic top
                        // whose self-determined width is at most 64 bits (§2 "Index
                        // sealing" I4), so `~8'h5A` keeps the `smeta` route it already took.
                        // …minus a value carrying an x/z bit. The `#()` twin binds one
                        // with the unknown plane dropped (`#(.P(8'b1010_010x))` is `a4`
                        // where both oracles keep `aX` — ROADMAP §2 row 15, BLOCKED on
                        // the parameter's 2-state-ness), and a defparam of it was refused
                        // outright; widening this channel must not carry it into that
                        // silent-wrong, so it keeps the refusal below.
                        let obits = self
                            .override_bits(value)
                            .filter(|c| !c.bits.unk.iter().any(|&u| u != 0));
                        let text = self.const_str_in_scope(value);
                        let real = self.override_real(value);
                        if v.is_none()
                            && fill.is_none()
                            && sval.is_none()
                            && obits.is_none()
                            && text.is_none()
                        {
                            self.error(
                                MsgCode::ElabUnsupported,
                                "defparam: a non-constant override value is unsupported",
                            );
                            continue;
                        }
                        let typed = self.typed_given(value);
                        let enum_cast = self.holds_typed_cast(value);
                        // Last write wins (IEEE §23.10.1) — drop a prior same-param entry.
                        let entry = self
                            .defparams
                            .entry_under_cur(&self.lex, &path.segments[0].name);
                        entry.retain(|(p, ..)| p != &param);
                        entry.push((
                            param, v, fill, sg, smeta, sval, obits, text, real, enum_cast, typed,
                        ));
                    }
                }
                // A NET declaration initializer (`wire x = expr;`) is an implicit
                // continuous assign — lower it as a driver here (the net itself was
                // created in pass 4). A variable initializer is a one-time value.
                ast::ModuleItem::NetVar(d) => self.elaborate_net_init_drivers(d),
                // Param/PortDecl/Genvar/Error: no-op here.
                _ => {}
            }
        }

        // (7.5) v8 SVA: materialize every concurrent assertion collected during
        //       the process loop above as a synthesized clocked checker process.
        //       Drained here (this instance's scope) so child instances start clean.
        self.materialize_sva_checkers();
        // (7.6) SVA-REST: materialize each `cover property` as a clocked counter +
        //       end-of-sim `$display` report.
        self.materialize_cover();

        // (8) recurse into child instances, in body declaration order — including
        //     those nested inside a generate construct (Instances phase).
        // §4.5.256: restart the GENERATE slot's counter for this walk. The four generate
        // walks are the same traversal, so each generate draws the same number in every
        // phase — which the ranks depend on, because a child instance's initializers are
        // ranked during the Instances walk under the path its generate got, while that
        // generate's own flush was ranked during VarInit. Only this slot is reset: the
        // instance slot is visited by ONE walk and must keep counting across it.
        self.rank_seq[Self::RANK_MOD_GENERATE as usize] = 0;
        self.gen_ctr = 0;
        for item in &module.body {
            match item {
                ast::ModuleItem::Instance(mi) => {
                    self.elaborate_child_instances(mi, inst_id, map);
                }
                ast::ModuleItem::Generate(g) => {
                    self.elaborate_generate_scoped(&g.items, GenPhase::Instances, 0, map, false);
                }
                _ => {}
            }
        }

        // (8b) Round-9: attach bound checker instances declared by a top-level
        //      `bind <this-module> <checker> u(...)`. Fires ONCE per instance of
        //      this target module, AFTER its own children, while `cur_prefix` is
        //      still this instance's path — so each checker port `.clk(clk)`
        //      resolves against THIS instance's own `clk` net, reusing the
        //      ordinary child-instantiation path (no bind-specific wiring). The
        //      checker's `assert property` materializes inside its own instance's
        //      step (7.5). `binds.clone()` releases the `self.bind_targets` borrow
        //      before the `&mut self` recursion.
        if let Some(binds) = self.bind_targets.get(&module.name.name) {
            // §4.5.261: BAND 1. A `bind` directive lives in the
            // compilation unit, so its source offset is not a position inside this
            // module's body — using it made the answer depend on where the `bind` line
            // was written, and on the order the files were listed.
            let saved_band = std::mem::replace(&mut self.rank_band, 1);
            for mi in binds.clone() {
                self.elaborate_child_instances(&mi, inst_id, map);
            }
            self.rank_band = saved_band;
        }

        // (9) every call this instance makes is lowered: the static routines' locals it made
        //     get their initial values.
        self.flush_static_inits(static_inits_from);

        // restore scope/params so siblings + ancestors resolve correctly.
        self.restore_params(saved_params);
        self.scope_imports = saved_scope_imports;
        self.bits_prescan = saved_prescan;
        self.select_scope = saved_select_scope;
        self.local_decl_names = saved_local_names;
        self.scoped_block_locals = saved_scoped_blocks;
        self.scoped_gather = saved_scoped_gather;
        self.scoped_gather_fed = saved_scoped_fed;
        self.per_entry_block_locals = saved_per_entry_blocks;
        self.timed_blocks = saved_overlapping;
        self.coalesced_block_locals = saved_coalesced;
        self.func_table = saved_funcs;
        self.lex.mark_put(Mark::TfDecl, saved_decl_scope);
        self.const_func_table = saved_const_funcs;
        self.const_fn_pkg = saved_const_fn_pkg;
        self.task_table = saved_tasks;
        self.rtn_pkg = saved_rtn_pkg;
        self.rtn_decl_scope = saved_rtn_dscope;
        self.rtn_decl_genvars = saved_rtn_dgv;
        self.decl_pos = saved_decl_pos;
        self.lex.mark_put(Mark::DeclPos, saved_dpos_scope);
        self.decl_pos_range = saved_dpos_range;
        self.decl_block_locals = saved_dbl;
        self.inout_func_names = saved_inout_funcs; // R5-B
        self.body_write_func_names = saved_body_write_funcs; // §3.b
        self.dyn_formal_func_names = saved_dyn_formal_funcs; // §4.5.179
        self.frame_idx = saved_frame_idx;
        self.task_frame_idx = saved_task_frame_idx;
        self.seq_table = saved_seqs;
        self.prop_table = saved_props;
        self.let_table = saved_lets;
        self.lex.scope_restore(saved_prefix);
        self.lex.mark_put(Mark::Inst, saved_inst_prefix);
        self.cur_module = saved_module;
        self.cur_module_span = saved_module_span;
        self.cur_cu = saved_cu;
        self.cur_span = saved_span;
        self.in_generate_body = saved_in_gen;
        self.rank_band = saved_band;
        self.rank_seq = saved_rank_seq;
        self.rank_path.truncate(self.rank_path.len() - 4);
        self.cur_inst = saved_inst;
        self.cur_time_mult = saved_mult;
        self.cur_prec_mult = saved_prec_mult;
        self.inst_stack.pop();
        self.cur_nettype_none = saved_nettype;
    }

    /// Resolve a `ModuleInstance` statement (which may name several instances),
    /// and recurse into each child. Connection exprs are resolved later, in the
    /// PARENT scope (still active here), inside the child's `wire_ports`.
    pub(crate) fn elaborate_child_instances(
        &mut self,
        mi: &ast::ModuleInstance,
        parent_inst: u32,
        map: &ModuleMap<'_>,
    ) {
        // The child's own phase walks reset the generate-construct counter; the
        // parent's Instances walk continues numbering after the call.
        let saved_gen_ctr = self.gen_ctr;
        self.elaborate_child_instances_inner(mi, parent_inst, map);
        self.gen_ctr = saved_gen_ctr;
    }

    fn elaborate_child_instances_inner(
        &mut self,
        mi: &ast::ModuleInstance,
        parent_inst: u32,
        map: &ModuleMap<'_>,
    ) {
        // Q-NAMERES S1: the record says what the name instantiates (a module — the
        // first of its name —, else an interface, else nothing).
        let child = match self.nr.module(mi.module_name.id, &map.order) {
            Some(decl) => decl,
            None => {
                // v5 ⑥ (D): `intf i();` — an interface instance flattens to
                // plain nets under the instance prefix (no ir::Instance row,
                // no new IR — spike 2026-06-10).
                if self.nr.is_iface(mi.module_name.id) {
                    self.elaborate_iface_instances(mi, true);
                    return;
                }
                self.error(
                    MsgCode::ElabUnresolvedInstance,
                    &format!("unknown module `{}` instantiated", mi.module_name.name),
                );
                return;
            }
        };

        // Fix 1: const-eval EVERY override expr NOW, in the PARENT scope, so a
        // parent-param-dependent override (`#(.W(PARENT_W))`) resolves. A failure
        // to fold is recorded as value=None (child keeps default + warns), never
        // a silent 0 that explodes the child's width.
        let mut overrides: Vec<ResolvedOverride> = Vec::with_capacity(mi.param_overrides.len());
        for ov in &mi.param_overrides {
            match ov {
                ast::ParamConn::Positional(e) => {
                    let value = self.const_eval_in_scope(e);
                    let (self_meta, self_val) = self.override_operator_channel(e);
                    // Build the record BEFORE deciding what to say about it: the
                    // other two channels are computed from the same `e`, and the
                    // warning below is a statement about the record.
                    let ovr = ResolvedOverride {
                        name: None,
                        formal: None,
                        value,
                        is_named: false,
                        had_value: true,
                        fill: expr_as_fill(e).map(|(k, r)| (k, r.to_string())),
                        str: self.const_str_in_scope(e),
                        bits: self.override_bits(e),
                        signed: Some(self.const_signed_env(e, &ConstWidths::new())),
                        self_meta,
                        self_val,
                        array: self.const_array_override_vals(e),
                        elem_select: self.override_is_elem_select(e),
                        enum_cast: self.holds_typed_cast(e),
                        typed: self.typed_given(e),
                        real: self.override_real(e),
                    };
                    if value.is_none() {
                        if Self::expr_is_real_literal(e) {
                            // r19: mirror the NAMED-connection rule — a real-literal
                            // override cannot be folded, and warning + keeping the
                            // child default runs with the wrong value at exit 0.
                            self.error(
                                MsgCode::ElabUnsupported,
                                "overriding a parameter with a real value is unsupported \
                                 (a real override cannot be folded); the child default \
                                 would be used silently",
                            );
                        } else if self.count_reads_real_param(e) {
                            // r19/B1: the guard next to this one tests a real LITERAL, but this
                            // slice newly made real-VALUED expressions reachable here (an ident
                            // bound to a real param, `R+1`, `R*2`). Those do not const-fold, so
                            // they fell into the warn-and-keep-default path below = the child
                            // silently ran with the WRONG parameter, changing port widths at
                            // exit 0 where this was loud before the slice.
                            self.error(
                                MsgCode::ElabUnsupported,
                                "a parameter override that reads a real parameter is unsupported \
                         (a real has no integral constant value)",
                            );
                        } else if ovr.keeps_default()
                            && !matches!(
                                e.kind,
                                ast::ExprKind::AssignPattern(_)
                                    | ast::ExprKind::AssignPatternKeyed(_)
                            )
                        {
                            self.warn(
                                "parameter override expression is not a constant; child default kept",
                            );
                        }
                    }
                    overrides.push(ovr);
                }
                ast::ParamConn::Named { name, value, .. } => {
                    // `.W()` (value None) means "keep default" → record is_named with value None.
                    // Same shape as the positional arm: the two non-i64
                    // channels are decided from `value` alone, so compute them
                    // first and let the warning ask the record.
                    let fill = value
                        .as_ref()
                        .and_then(|e| expr_as_fill(e).map(|(k, r)| (k, r.to_string())));
                    let text = value.as_ref().and_then(|e| self.const_str_in_scope(e));
                    // §3 ⑤ ⓒ: the whole-array channel, folded here in the PARENT
                    // scope like every other one.
                    let array = value
                        .as_ref()
                        .and_then(|e| self.const_array_override_vals(e));
                    let v = value.as_ref().and_then(|e| {
                        let r = self.const_eval_in_scope(e);
                        if r.is_none() {
                            // r19: a REAL-literal override is ERROR, not warn-and-keep.
                            // Real PARAMETERS are supported now, so silently running with
                            // the declared default would be the wrong value with exit 0 —
                            // and the override machinery is i64-only, so the right value
                            // cannot be applied. Every other non-constant override keeps
                            // the pre-existing warn-and-default behaviour.
                            if Self::expr_is_real_literal(e) {
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    &format!(
                                        "overriding parameter `{}` with a real value is \
                                         unsupported (a real override cannot be folded); \
                                         the declared default would be used silently",
                                        name.name
                                    ),
                                );
                            } else if self.count_reads_real_param(e) {
                                // r19/B1: the guard next to this one tests a real LITERAL, but this
                                // slice newly made real-VALUED expressions reachable here (an ident
                                // bound to a real param, `R+1`, `R*2`). Those do not const-fold, so
                                // they fell into the warn-and-keep-default path below = the child
                                // silently ran with the WRONG parameter, changing port widths at
                                // exit 0 where this was loud before the slice.
                                self.error(
                                    MsgCode::ElabUnsupported,
                                    "a parameter override that reads a real parameter is unsupported \
                             (a real has no integral constant value)",
                                );
                            } else if array.is_none()
                                // §3 ⑤ ⓒ: an assignment pattern is an AGGREGATE — it
                                // never folds as a scalar, and whichever kind of
                                // parameter it targets decides it loudly in the child
                                // (`bind_array_param` / `bind_one_param`), so "default
                                // kept" would state the opposite of what happens.
                                && !matches!(
                                    e.kind,
                                    ast::ExprKind::AssignPattern(_)
                                        | ast::ExprKind::AssignPatternKeyed(_)
                                )
                                && ResolvedOverride::keeps_default_of(
                                    None,
                                    fill.as_ref(),
                                    text.as_ref(),
                                    self.override_bits(e).as_ref(),
                                )
                            {
                                // ⚠️ Two different events reach here and they need
                                // different sentences (external report, aes_top §5).
                                //
                                // A genuinely NON-CONSTANT override (`#(.W(sig))`) really
                                // is dropped and elaboration continues, so "default kept"
                                // is both true and the thing to say — pinned by
                                // `an_override_that_really_is_dropped_still_warns`.
                                //
                                // A WIDE LITERAL (`#(.K(128'hdead…))`) is a different
                                // event wearing the same words: it IS a constant, it just
                                // does not fit the integer channel an override travels in,
                                // and for a header parameter the companion check in
                                // `params.rs` turns it into an ERROR — so nothing is
                                // "kept" and the two diagnostics contradicted each other
                                // on one event. Name that one for what it is.
                                let wide_literal = Self::override_is_wide_literal(e);
                                if wide_literal {
                                    self.warn(&format!(
                                        "the override of parameter `{}` is a constant \
                                         WIDER than the 64-bit integer channel a parameter \
                                         override travels in, so it cannot be applied",
                                        name.name
                                    ));
                                } else {
                                    self.warn(&format!(
                                        "override of parameter `{}` is not a constant; \
                                         default kept",
                                        name.name
                                    ));
                                }
                            }
                        }
                        r
                    });
                    let (self_meta, self_val) = value
                        .as_ref()
                        .map_or((None, None), |e| self.override_operator_channel(e));
                    overrides.push(ResolvedOverride {
                        name: Some(name.name.clone()),
                        formal: Some(name.id),
                        value: v,
                        is_named: true,
                        had_value: value.is_some(),
                        fill,
                        str: text,
                        bits: value.as_ref().and_then(|e| self.override_bits(e)),
                        signed: value
                            .as_ref()
                            .map(|e| self.const_signed_env(e, &ConstWidths::new())),
                        self_meta,
                        self_val,
                        array,
                        elem_select: value
                            .as_ref()
                            .is_some_and(|e| self.override_is_elem_select(e)),
                        enum_cast: value.as_ref().is_some_and(|e| self.holds_typed_cast(e)),
                        typed: value.as_ref().and_then(|e| self.typed_given(e)),
                        real: value.as_ref().and_then(|e| self.override_real(e)),
                    });
                }
            }
        }

        for item in &mi.instances {
            if !item.unpacked.is_empty() {
                // Instance array (`dff u[3:0](...)`, IEEE 1364 §12.1.2-3):
                // unroll into per-index children with sliced connections.
                self.elaborate_instance_array(child, item, &overrides, parent_inst, map);
                continue;
            }
            let child_path = self.lex.scope_child(
                crate::ScopeKind::Instance,
                &item.name.name,
                &child.name.name,
            );
            let binding = match &item.conns {
                ast::PortConnList::Named(v, wc) => PortBinding::Named(v, *wc),
                ast::PortConnList::Positional(v) => PortBinding::Positional(v),
            };
            self.elaborate_instance(
                child,
                &child_path,
                Some(parent_inst),
                &overrides,
                binding,
                map,
                (self.rank_band, item.name.span.lo, 0),
                Some(item.span),
            );
        }
    }
}
