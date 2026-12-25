//! ENG-1b: the TYPE of a net vita derives to hold a value on the design's behalf.
//!
//! An intra-assignment capture temp (`lhs = #d rhs`, `= @(e)`, `<= @(e)`, the
//! `$random` / `$dist_*` / `$cast` intercept, `$value$plusargs`), the string-queue
//! self-pattern snapshot, the `@(ra[1])` select holder, the SVA previous-value
//! register and the clocking sample / drive holders each copy a value that lives in
//! some STORAGE location — the destination the capture feeds, or the source the
//! holder copies. The holder takes that storage's type (kind, width, signedness,
//! unpacked shape), read by ONE classifier, [`Elaborator::held_of_storage`],
//! exhaustive over `NetKind` with no catch-all. A storage the holder cannot carry (a
//! whole unpacked array, a queue, a dynamic or associative array) gets no holder and
//! the producer refuses it by name.
//!
//! Before this, every holder was an unsigned integral `reg` at some width: `r = #1 i`
//! with `int i = -5` stored 1.8446744073709552e19 into a `real` (verilator `-5`, and
//! vita's own `r = i` printed `-5`); a string capture came back empty; `@(ra[1])` woke
//! on `round()` of the element; `$past` of an `int` read back unsigned.

use super::*;

/// The slots of one delayed assignment's destination in one frame: in the order of the
/// reserve walk, how many the lowering has taken, and whether each copy of the statement
/// has its own.
pub(crate) struct FrameCapture {
    slots: Vec<u32>,
    taken: usize,
    own: bool,
}

/// What the reserve walk carries down: the copies the lowering writes of a statement (the
/// product of the constant `repeat` counts round it, inside a `fork` and outside ; a runtime
/// count is one), and whether any `fork` stands round it.
struct CopyCtx {
    written: u32,
    own: bool,
}

/// A delayed blocking assignment with both a `fork` and a `repeat` round it, anywhere in `s`:
/// the cheap look that decides whether the reserve walk needs the body's constants.
fn fork_and_repeat_round_a_delayed_write(s: &ast::Stmt, fork: bool, repeat: bool) -> bool {
    let (mut fork, mut repeat) = (fork, repeat);
    match s {
        ast::Stmt::Blocking { delay, event, .. } if delay.is_some() || event.is_some() => {
            return fork && repeat;
        }
        ast::Stmt::Fork { .. } => fork = true,
        ast::Stmt::Repeat { .. } => repeat = true,
        _ => {}
    }
    let mut found = false;
    crate::block_local::for_each_nested_stmt(s, |c, _| {
        found = found || fork_and_repeat_round_a_delayed_write(c, fork, repeat);
    });
    found
}

/// What a derived holder holds, read from one storage location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    /// Integral bits — the producer's integral holder, at the storage's width and
    /// signedness (a string's byte is one).
    Integral,
    /// A `real` / `realtime`: a `NetKind::Real` holder (64 bits, `+0.0` initial).
    Real,
    /// A `string`: a `NetKind::String` holder.
    String,
    /// No holder can carry it; the text names the storage for the refusal.
    NoHolder(&'static str),
    /// The storage does not exist yet: a deferred hierarchical write sentinel or read
    /// placeholder (or `POISON_NET`, already reported). The producer records it and the
    /// resolution verifies it — never read as integral.
    Deferred,
}

/// A clocking item that got no holder: its `cb.x` alias is not created, and a use of
/// the name is refused with `msg`.
pub(crate) struct ClkRefused {
    /// The alias's fully-qualified name (`top.cb.q`).
    pub(crate) alias: AtKey,
    pub(crate) msg: String,
    /// A clocking INPUT (read-only, §14.3), not an output.
    pub(crate) input: bool,
    /// Spans already refused, one line per span: two bare uses in one statement share
    /// the statement's span and print once; each select (`cb.m[0]`) has its own span
    /// and prints its own line.
    pub(crate) reported: Vec<(u32, u32)>,
}

/// A capture temp whose destination is a deferred hierarchical write: retyped to the
/// destination's storage when the write resolves ([`Elaborator::verify_deferred_captures`]).
pub(crate) struct DeferredCapture {
    pub(crate) tmp: u32,
    pub(crate) sentinel: u32,
    /// The destination as written, for the refusal.
    pub(crate) dest: String,
}

/// The integral capture net of width `width`: unsigned 4-state bits.
pub(crate) fn ia_tmp_net(width: u32) -> ir::NetVar {
    ir::NetVar {
        kind: ir::NetKind::Reg,
        width,
        msb: width.saturating_sub(1),
        lsb: 0,
        signed: false,
        array_len: 1,
        dir: ir::PortDir::Internal,
        init: default_init(ast::NetVarKind::Reg, width),
    }
}

impl Elaborator<'_> {
    /// The type of one storage location: a whole net (`word == false`) or one element
    /// of it (`word == true`).
    pub(crate) fn held_of_storage(&self, net: u32, word: bool) -> Held {
        let Some(nv) = self.nets.get(net as usize) else {
            return Held::Deferred;
        };
        let elem = |n: u32| {
            if self.string_elem_dyn_nets.contains(&n) {
                Held::String
            } else if self.real_elem_dyn_nets.contains(&n) {
                Held::Real
            } else {
                Held::Integral
            }
        };
        match nv.kind {
            ir::NetKind::Real if !word && nv.array_len > 1 => {
                Held::NoHolder("an unpacked array of `real`")
            }
            ir::NetKind::Real => Held::Real,
            ir::NetKind::String if word => Held::Integral,
            ir::NetKind::String => Held::String,
            ir::NetKind::DynArray if !word => Held::NoHolder("a dynamic array"),
            ir::NetKind::Queue if !word => Held::NoHolder("a queue"),
            ir::NetKind::Assoc | ir::NetKind::AssocStr if !word => {
                Held::NoHolder("an associative array")
            }
            ir::NetKind::DynArray
            | ir::NetKind::Queue
            | ir::NetKind::Assoc
            | ir::NetKind::AssocStr => elem(net),
            ir::NetKind::Wire | ir::NetKind::Reg | ir::NetKind::Logic | ir::NetKind::Integer
                if !word && nv.array_len > 1 =>
            {
                Held::NoHolder("an unpacked array")
            }
            ir::NetKind::Wire | ir::NetKind::Reg | ir::NetKind::Logic | ir::NetKind::Integer => {
                Held::Integral
            }
        }
    }

    /// The type of an assignment DESTINATION: one whole chunk (a net, or one element)
    /// is that storage; a bit / part select or a concatenation is integral bits at the
    /// lvalue width.
    pub(crate) fn held_of_lvalue(&self, lv: &ir::Lvalue) -> Held {
        match lv.chunks.as_slice() {
            [c] if c.offset.is_none() && c.width.is_none() => {
                self.held_of_storage(c.net, c.word.is_some())
            }
            _ => Held::Integral,
        }
    }

    /// The net of a `real` or `string` holder (`Integral` / `NoHolder` / `Deferred` have
    /// no typed form and are the caller's): a `real` starts at `+0.0`, a `string` empty.
    fn typed_holder_net(held: Held) -> Option<ir::NetVar> {
        match held {
            Held::Real => Some(ir::NetVar {
                kind: ir::NetKind::Real,
                width: 64,
                msb: 63,
                lsb: 0,
                signed: true,
                array_len: 1,
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Real, 64),
            }),
            Held::String => Some(ir::NetVar {
                kind: ir::NetKind::String,
                width: 0,
                msb: 0,
                lsb: 0,
                signed: false,
                array_len: 0,
                dir: ir::PortDir::Internal,
                init: default_init(ast::NetVarKind::Reg, 1),
            }),
            Held::Integral | Held::NoHolder(_) | Held::Deferred => None,
        }
    }

    /// A `real` or `string` holder named `name`; `None` for any other `held`, or when the
    /// arena refused it.
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn add_typed_holder(&mut self, name: &str, held: Held) -> Option<u32> {
        let nv = Self::typed_holder_net(held)?;
        let id = self.nets.len() as u32;
        self.add_net(name, nv);
        (self.nets.len() as u32 > id).then_some(id)
    }

    /// The capture temp of an intra-assignment timing control into `lv`: it takes the
    /// DESTINATION's type, so `tmp = rhs` is the same assignment (same context, same
    /// conversion) as `lv = rhs` and `lv = tmp` a same-type copy (IEEE 1800-2017 §9.4.5,
    /// Table 9-3). A select or concatenation destination keeps the integral temp at
    /// the lvalue width (`ia_capture_width`).
    ///
    /// `at` is the written destination's span: in an automatic task it finds the capture
    /// among the frame's own slots ([`Self::reserve_frame_captures`]).
    pub(crate) fn fresh_capture_for(&mut self, lv: &ir::Lvalue, rhs_id: u32, at: ast::Span) -> u32 {
        match self.held_of_lvalue(lv) {
            h @ (Held::Real | Held::String) => {
                if let Some(slot) =
                    Self::typed_holder_net(h).and_then(|nv| self.take_frame_capture(at, nv))
                {
                    return slot;
                }
                let name = format!("$ia_tmp${}", self.nets.len());
                self.add_typed_holder(&name, h).unwrap_or(POISON_NET)
            }
            Held::NoHolder(what) => {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "an intra-assignment delay or event control into {what} is \
                         unsupported: vita's capture holds one value, not this type"
                    ),
                );
                self.fresh_ia_tmp(1)
            }
            Held::Integral => {
                let w = self.ia_capture_width(lv, rhs_id);
                self.integral_capture(at, w)
            }
            Held::Deferred => {
                let w = self.ia_capture_width(lv, rhs_id);
                let tmp = self.integral_capture(at, w);
                if let [c] = lv.chunks.as_slice() {
                    self.record_deferred_capture(tmp, c.net);
                }
                tmp
            }
        }
    }

    /// The integral capture temp of width `w` for the assignment at `at`.
    fn integral_capture(&mut self, at: ast::Span, w: u32) -> u32 {
        self.take_frame_capture(at, ia_tmp_net(w))
            .unwrap_or_else(|| self.fresh_ia_tmp(w))
    }

    /// Reserve the slots of the frame `owner` for the blocking assignments with an
    /// intra-assignment delay or event control in `body`, an AUTOMATIC task's: the value
    /// that waits there belongs to the activation (IEEE 1800-2017 §9.4.5, Table 9-3 ;
    /// §6.21, §13.3.2), and two activations may wait at one statement.
    ///
    /// Reserved here at a placeholder type, before the frame's window of net ids closes,
    /// and typed by the lowering ([`Self::take_frame_capture`]) ; keyed by the written
    /// destination's span and the owner: the handoff of `reserve_frame_case_tmps`. The
    /// lowering writes a `repeat (n)` body n times. A statement with NO `fork` round it in
    /// the task body (any join kind): its copies run one after the other and share one slot,
    /// no count is needed. A statement with ANY `fork` round it: every written copy has its
    /// own slot (`own`), never shared, as many as the lowering writes: the product of the
    /// counts of all the constant `repeat`s round it, inside the fork and outside, which has
    /// no cap of its own (`REPEAT_UNROLL_CAP` is for one `repeat`) ; the bound is the net
    /// arena's, `MAX_TOTAL_NETS`, past which `add_net` reports once and stops growing ; a
    /// copy for which no slot is left takes a module variable of its own. A statement the
    /// parser writes twice (a `do .. while` body) adds its slots to the same entry.
    ///
    /// A `repeat` count is folded under the constants the body is LOWERED with (R10-107): where
    /// the body holds a delayed assignment with both a `fork` and a `repeat` round it, the walk
    /// runs under [`Self::with_task_body_consts`] ; every other body is walked as before.
    pub(crate) fn reserve_frame_captures(
        &mut self,
        body: &ast::Stmt,
        owner: u32,
        name: &RtnKey,
        task: &ast::TaskDef,
    ) {
        let cx = CopyCtx {
            written: 1,
            own: false,
        };
        if fork_and_repeat_round_a_delayed_write(body, false, false) {
            self.with_task_body_consts(name, task, |s| s.reserve_captures_in(body, owner, &cx));
        } else {
            self.reserve_captures_in(body, owner, &cx);
        }
    }

    /// Run `walk` under the package scope and constants a frame task's body is lowered with:
    /// the twin of the set-up in `lower_frame_task_body` (`frames_body.rs`), in its order, taken
    /// down in the reverse order (R10-107).
    fn with_task_body_consts(
        &mut self,
        name: &RtnKey,
        task: &ast::TaskDef,
        walk: impl FnOnce(&mut Self),
    ) {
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
        let (saved_pkg_p, saved_pkg_m) = match self.rtn_key_pkg(name) {
            Some(pkg) => self.push_pkg_consts_task(&pkg, task),
            None => (Vec::new(), Vec::new()),
        };
        let saved_labels = self.push_body_enum_labels(&task.body_enums, &task.body);
        walk(self);
        self.put_consts_back(saved_labels);
        for (k, prev) in saved_pkg_m.into_iter().rev() {
            self.put_back_meta(k, prev);
        }
        self.restore_params(saved_pkg_p);
        if pushed_pkg.is_some() {
            self.pop_rtn_pkg_scope();
        }
    }

    fn reserve_captures_in(&mut self, s: &ast::Stmt, owner: u32, cx: &CopyCtx) {
        let (mut written, mut own) = (cx.written, cx.own);
        match s {
            ast::Stmt::Blocking {
                lhs, delay, event, ..
            } if delay.is_some() || event.is_some() => {
                // A counted product above the net arena reserves no slot: the copies take module
                // variables, which the arena refuses (R10-107).
                let n = match own {
                    true if written as usize > MAX_TOTAL_NETS => 0,
                    true => written,
                    false => 1,
                };
                let at = lhs.span();
                let nets: Vec<u32> = (0..n).map(|_| self.fresh_ia_tmp(1)).collect();
                let c = (self.frame_capture.entry((at.lo, at.hi)).or_default())
                    .entry(owner)
                    .or_insert_with(|| FrameCapture {
                        slots: Vec::new(),
                        taken: 0,
                        own: false,
                    });
                c.slots.extend(nets);
                c.own |= own;
            }
            ast::Stmt::Repeat { count, .. } => {
                written = written.saturating_mul(self.repeat_unroll_count(count).unwrap_or(1));
            }
            ast::Stmt::Fork { .. } => {
                own = true;
            }
            _ => {}
        }
        let cx = CopyCtx { written, own };
        crate::block_local::for_each_nested_stmt(s, |c, _| self.reserve_captures_in(c, owner, &cx));
    }

    /// The next slot of the assignment at `at` in the frame being lowered, typed `nv`.
    /// `None` leaves the module variable: outside an automatic task's frame, for an
    /// assignment the reserve walk did not see, when an `own` statement has no slot left
    /// (a copy the walk did not count, or past `MAX_TOTAL_NETS`, where the arena refuses the
    /// module variable too and the run is loud), and for a shared slot already taken with
    /// another type.
    fn take_frame_capture(&mut self, at: ast::Span, nv: ir::NetVar) -> Option<u32> {
        if !self.in_frame_body {
            return None;
        }
        let owner = self.cur_frame_owner?;
        let c = self
            .frame_capture
            .get_mut(&(at.lo, at.hi))?
            .get_mut(&owner)?;
        let shared = c.taken >= c.slots.len();
        if shared && c.own {
            return None;
        }
        let net = *c.slots.get(c.taken.min(c.slots.len().checked_sub(1)?))?;
        c.taken += 1;
        let slot = self.nets.get_mut(net as usize)?;
        if shared && *slot != nv {
            return None;
        }
        *slot = nv;
        Some(net)
    }

    /// Record a capture whose destination chunk is a deferred hierarchical write
    /// (`u.r = #1 x`): the temp is integral until the write resolves.
    fn record_deferred_capture(&mut self, tmp: u32, sentinel: u32) {
        let dest = if (HIER_WRITE_SENTINEL_BASE..POISON_NET).contains(&sentinel) {
            self.deferred_hier_write
                .get((sentinel - HIER_WRITE_SENTINEL_BASE) as usize)
                .map(|d| d.path.join("."))
        } else if (HIER_SEL_WRITE_SENTINEL_BASE..HIER_WRITE_SENTINEL_BASE).contains(&sentinel) {
            self.deferred_hier_sel_write
                .get((sentinel - HIER_SEL_WRITE_SENTINEL_BASE) as usize)
                .map(|d| format!("{}[…]", d.path.join(".")))
        } else {
            None
        };
        // POISON_NET (already reported) or a sentinel range exhausted: nothing to verify.
        if let Some(dest) = dest {
            self.deferred_captures.push(DeferredCapture {
                tmp,
                sentinel,
                dest,
            });
        }
    }

    /// Verify every capture recorded by [`Self::fresh_capture_for`] against the
    /// destination its hierarchical write resolved to: a `real` / `string`
    /// destination retypes the temp (nothing between the capture's lowering and here
    /// reads the temp's type: the engine converts at the assignment by the lvalue's
    /// kind, which is the temp's), a whole unpacked / dynamic destination is refused
    /// by name. Runs after both write resolvers.
    pub(crate) fn verify_deferred_captures(&mut self) {
        let recs = std::mem::take(&mut self.deferred_captures);
        for d in recs {
            let Some(c) = self.hier_resolved_chunk.get(&d.sentinel).cloned() else {
                continue; // never resolved: the resolver reported it
            };
            let held = self.held_of_lvalue(&ir::Lvalue { chunks: vec![c] });
            if let Held::NoHolder(what) = held {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "an intra-assignment delay or event control into `{}`, {what}, \
                         is unsupported: vita's capture holds one value, not this type",
                        d.dest
                    ),
                );
                continue;
            }
            // `Integral` keeps the temp; `Deferred` here is POISON_NET, already reported.
            let Some(nv) = Self::typed_holder_net(held) else {
                continue;
            };
            if let Some(slot) = self.nets.get_mut(d.tmp as usize) {
                *slot = nv;
            }
        }
    }

    /// The clocking item that got no holder named by `path` (or by a leading part of
    /// it: `cb.q.size`, `cb.s.len`) written in scope `prefix`. Found with the walk
    /// `lookup_net_scoped` finds a `cb.x` alias with (innermost wins, outward through a
    /// generate block, a function or task body, a named block), over the symbols that
    /// exist at lowering and the refused items together, so a use inside a function or
    /// generate block names the item, and an inner name the walk can see wins. The walk
    /// does not see a generate-local instance, interface or generate block named `cb`
    /// (its nets come after lowering, bound by the deferred hierarchical resolver) nor a
    /// generate-local clocking block (it gets no alias): a use meant for that inner
    /// object is refused naming the outer item (Q-CLKSHADOW).
    pub(crate) fn clk_refused_at(
        &self,
        prefix: &crate::ScopeRef,
        path: &[String],
    ) -> Option<usize> {
        if self.clk_refused.is_empty() {
            return None;
        }
        let refused = |k: &DeclKey| {
            self.clk_refused
                .iter()
                .position(|r| k.is_formed_at(&r.alias))
        };
        (2..=path.len()).find_map(|k| {
            let head = path[..k].join(".");
            let key =
                self.walk_from_net_or_refused_clk(prefix, &crate::lexscope::Use::spelt(&head))?;
            refused(&key)
        })
    }

    /// The refused clocking items' half of `walk_from_net_or_refused_clk`'s set (§5.2 Q-DECLKEY
    /// DK2): `k` is a refused item's alias. The walk's candidate against each alias, as
    /// [`Self::clk_refused_at`]'s closure asked it before DK2 ; read here, in the record's own
    /// file, not in `lexscope`.
    pub(crate) fn hit_clk_refused(&self, k: &AtKey) -> bool {
        self.clk_refused.iter().any(|r| at_same(&r.alias, k))
    }

    /// [`Self::clk_refused_at`] for a path written in the current scope.
    pub(crate) fn clk_refused_path(&self, path: &ast::HierPath) -> Option<usize> {
        let names: Vec<String> = path.segments.iter().map(|s| s.name.clone()).collect();
        self.clk_refused_at(&self.lex.scope_carry(), &names)
    }

    /// Refuse a use of the refused clocking item `i`, at `at` (else the current span),
    /// in the scope `prefix` the use was written in: once per span, so two bare uses in
    /// one statement print one line and each select prints its own.
    pub(crate) fn report_clk_refused(
        &mut self,
        i: usize,
        at: Option<ast::Span>,
        prefix: &crate::ScopeRef,
    ) {
        let sp = at.or(self.cur_span);
        let Some(r) = self.clk_refused.get_mut(i) else {
            return;
        };
        if let Some(s) = sp {
            if r.reported.contains(&(s.lo, s.hi)) {
                return;
            }
            r.reported.push((s.lo, s.hi));
        }
        let msg = r.msg.clone();
        let saved = self.lex.scope_swap(prefix);
        match sp {
            Some(s) => self.error_at(MsgCode::ElabUnsupported, s, &msg),
            None => self.error(MsgCode::ElabUnsupported, &msg),
        }
        self.lex.scope_restore(saved);
    }

    /// The written root of an assignment target (`cb.q`, `cb.q[0]`, `cb.v[3:0]`).
    pub(crate) fn clk_refused_lvalue(&self, lv: &ast::Lvalue) -> Option<usize> {
        match lv {
            ast::Lvalue::Ident(p) => self.clk_refused_path(p),
            ast::Lvalue::BitSelect { base, .. }
            | ast::Lvalue::PartSelect { base, .. }
            | ast::Lvalue::IndexedPart { base, .. } => self.clk_refused_lvalue(base),
            ast::Lvalue::Concat { parts, .. } => {
                parts.iter().find_map(|p| self.clk_refused_lvalue(p))
            }
            ast::Lvalue::Error(_) => None,
        }
    }
}

impl Elaborator<'_> {
    /// Record a clocking item that gets no holder: `cb.item` binds the signal `src`,
    /// whose type `held` no clocking holder carries. Nothing is sampled or driven for
    /// it and no `cb.item` alias is created, so an unused item is harmless (IEEE
    /// 1800-2017 §14.3 declares it; nothing reads it) and a use of the name is
    /// refused with this text, at the use.
    pub(crate) fn refuse_clocking_item(
        &mut self,
        cb: &str,
        item: &str,
        src: &str,
        held: Held,
        input: bool,
    ) {
        let what = match held {
            Held::String => "a string",
            Held::NoHolder(what) => what,
            Held::Deferred => "a signal not resolved here",
            Held::Integral | Held::Real => return,
        };
        let msg = if input {
            format!(
                "clocking input `{cb}.{item}` samples `{src}`, {what}: vita's clocking \
                 sample holds one integral or `real` value, not this type (follow-on)"
            )
        } else {
            format!(
                "clocking output `{cb}.{item}` drives `{src}`, {what}: vita's clocking \
                 drive holds one integral or `real` value, not this type (follow-on)"
            )
        };
        let alias = self.lex.at_cur(&format!("{cb}.{item}"));
        self.clk_refused.push(ClkRefused {
            alias,
            msg,
            input,
            reported: Vec::new(),
        });
    }

    /// `$readmem*` into a clocking INPUT that has no holder: the read-only refusal
    /// keeps precedence over the by-name one (the item's type is moot — a clocking
    /// input is never written), and it is the only error for the argument.
    pub(crate) fn deny_refused_clocking_input_arg(&mut self, e: &ast::Expr, how: &str) -> bool {
        let mut inner = e;
        while let ast::ExprKind::Paren { inner: i } = &inner.kind {
            inner = i;
        }
        let ast::ExprKind::Ident(path) = &inner.kind else {
            return false;
        };
        let joined: Vec<&str> = path.segments.iter().map(|s| s.name.as_str()).collect();
        if !self
            .clk_refused_path(path)
            .is_some_and(|i| self.clk_refused[i].input)
        {
            return false;
        }
        self.error(
            MsgCode::ElabUnsupported,
            &format!(
                "cannot {how} a clocking INPUT (`{}` is read-only, §14.3)",
                joined.join(".")
            ),
        );
        true
    }
}
