//! deferred hier resolution — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// A concurrent assertion (`assert property(@(clk) ante |-> cons)`) collected
/// A hierarchical READ reference (`tb.dut.x`) deferred during expression lowering
/// (N3). The placeholder `Signal` at `eid` is patched to the resolved NetId after
/// all instances are elaborated; `prefix` is the scope path in effect at lowering
/// (so the resolver can walk downward → outward → absolute), `path` the dotted
/// segments.
pub(crate) struct DeferredHier {
    pub(crate) eid: u32,
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    /// R17 §4.1: the statement/expression this reference was written in. Resolution
    /// happens long after lowering, in a pass with no ambient `cur_span`, so every
    /// diagnostic these passes raise printed no location at all.
    pub(crate) span: Option<ast::Span>,
}

/// Family D (r17): a hierarchical FUNCTION call `u1.f(args)` whose callee lives in a
/// child instance not yet elaborated when the call site is lowered. Mirrors
/// [`DeferredHier`] (the net-read defer): the placeholder `Expr::Call { func: POISON_FID }`
/// at `eid` is patched to the callee's per-instance FuncId after all instances exist.
/// `prefix` = the caller's scope at lowering, `path` = the dotted segments (`[u1, f]`);
/// the last segment is the function name, the rest resolve to the callee instance scope.
pub(crate) struct DeferredHierCall {
    pub(crate) eid: u32,
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    pub(crate) argc: usize,
    /// The CALL's own span. This pass runs long after lowering, so `cur_span` no
    /// longer points at anything the user wrote — the rejection printed with no
    /// `file:line` at all.
    pub(crate) span: ast::Span,
}

/// Family D (r18): a hierarchical TASK enable `u1.tk(args);` whose callee lives in a
/// child instance not yet elaborated when the call site is lowered. The statement path
/// twin of [`DeferredHierCall`]. At the call site a placeholder `Terminator::Call` seals
/// the process block `(proc, call_block)` and the args are lowered in the CALLER scope;
/// `resolve_deferred_hier_task_call` builds the `TaskCallInfo{callee: per-instance fid}`
/// into `task_calls_proc[(proc, call_block)]` once every instance's frame tasks are in
/// `hier_tasks`. Restricted to SCALAR formals. §4.5.201: each arg is lowered BOTH as a
/// value (`arg_ids[i]`, the copy-IN for an input/inout formal) AND — when it is an lvalue
/// (a bare var / select) — as a caller-side lvalue (`arg_lvals[i]`, the copy-OUT target for
/// an output/inout formal); the callee port DIRECTION is unknown at the call site (the
/// instance isn't elaborated yet), so `resolve_deferred_hier_task_call` picks between them
/// per port using `hier_task_port_dirs[fid]`.
pub(crate) struct DeferredHierTaskCall {
    /// R16 §4-1: the enable's own source span, captured at DEFER time.
    ///
    /// These diagnostics fire in a resolve pass that runs long after the statement was
    /// lowered, so `cur_span` no longer points at anything the user wrote — and the
    /// hierarchical-task-call reject was the ONLY diagnostic in the round-16 report with
    /// no `file:line:col` at all (84 errors, 83 located). In the `TB=partial` run it was
    /// the only diagnostic, so that log had no position anywhere in it.
    pub(crate) span: Option<ast::Span>,
    pub(crate) proc: u32,
    pub(crate) call_block: u32,
    /// §4.5.208: `Some(func_block)` when the enable is NESTED inside a frame TASK body (the
    /// placeholder `Call` lives in `func_blocks`, not a process) — the resolver patches
    /// `func_blocks[func_block].term` and inserts the `TaskCallInfo` into `task_calls_func`
    /// (not `task_calls_proc`). `None` ⇒ a top-level process enable (`proc`/`call_block`).
    /// The block id is process-LOCAL at emit and rebased by `+base` at frame-body finish
    /// (`lower_frame_task_body`), exactly like `pending_task_calls`.
    pub(crate) func_block: Option<u32>,
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    pub(crate) arg_ids: Vec<u32>,
    pub(crate) arg_lvals: Vec<Option<ir::Lvalue>>,
    /// §4.5.207: per-arg, `Some(net)` when the actual is a bare whole-array Ident (a static
    /// array net, resolved in the CALLER scope at defer time — a whole array cannot be lowered
    /// to a value). At resolve, if the callee formal is an INPUT array (`frame_arr_formal_meta`)
    /// the net is packed into the md-packed slot (`pack_hier_array_actual`); `None` otherwise.
    /// An array formal fed a non-array actual (or vice versa), or an OUTPUT/INOUT array formal,
    /// stays loud there (correct-or-loud).
    pub(crate) arg_arrays: Vec<Option<u32>>,
    /// §3.b: `Some(lvalue)` when this is a hierarchical FUNCTION call to a function whose
    /// body writes a module net, hoisted to a statement by the calling module
    /// (`emit_deferred_hier_func_call`): the callee is looked up in `hier_funcs` rather
    /// than `hier_tasks`, every formal is an input (the funnel admits nothing else), and
    /// the return slot is copied out to this lvalue — the temp the expression reads.
    /// `None` = a task enable.
    pub(crate) ret_lval: Option<ir::Lvalue>,
}

/// A hierarchical WRITE target (`tb.dut.x = …`) whose net does not exist when the
/// lvalue is lowered. The `LvalChunk` is emitted with the sentinel net
/// `HIER_WRITE_SENTINEL_BASE + index-in-this-Vec`; `resolve_deferred_hier_write`
/// resolves `prefix`/`path` (same IEEE §23.6 walk as the read side, via
/// `hier_lookup`), applies the write-context guards (no event/dyn/array/packed
/// whole-net, no procedural write to a `wire`), and patches every matching chunk
/// in the statement arena to the real NetId (or `POISON_NET` on error). Whole-net
/// only — a hierarchical element/part-select write stays a loud follow-on.
pub(crate) struct DeferredHierWrite {
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    /// R17 §4.1: see [`DeferredHier::span`].
    pub(crate) span: Option<ast::Span>,
}

/// §4.5.355: a fill literal (`'0`/`'1`/`'x`/`'z`) whose ASSIGNMENT WIDTH was not
/// knowable when it was lowered, because the target is a deferred hierarchical write
/// and its chunk still carried a sentinel net.
///
/// The literal is lowered self-determined (one bit) as usual and this record says
/// where to go back and widen it: `expr_id` is the arena slot holding that first
/// `Const` (the rhs root a statement or a continuous row points at), and `sentinel`
/// names which deferral the width is waiting on. `resolve_pending_fill_widths`
/// re-lowers the literal at the resolved width as a NEW expression and repoints every
/// statement's and row's `rhs` from `expr_id` to it; the slot itself is never
/// overwritten (`hier_defer/write.rs`: the statement's reference moves, not the arena
/// slot), so the old `Const` stays behind as garbage and is not a patch the write
/// view's funnel sees (`wext.rs`, THE STAND-DOWN). The rebuild needs no lowering scope,
/// which is why only a BARE fill is admitted here (see `bare_fill_literal`).
pub(crate) struct PendingFillWidth {
    pub(crate) expr_id: u32,
    pub(crate) sentinel: u32,
    /// The right-hand side AST, kept so the resolve pass can re-lower it at the width
    /// that finally exists. Admitted only by `scope_free_fill_expr`.
    pub(crate) rhs: ast::Expr,
    /// `cur_prefix` at lowering time — the whole of the "scope" a plain name needs,
    /// because resolution is an outward walk from this string over tables that outlive
    /// elaboration. Restored around the re-lowering (§4.5.360).
    pub(crate) prefix: crate::ScopeRef,
}

pub(crate) struct DeferredHierSelWrite {
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    /// R17 §4.1: see [`DeferredHier::span`].
    pub(crate) span: Option<ast::Span>,
    pub(crate) idx_eids: Vec<u32>,
    /// `Some` for a hierarchical PART-select write (`dut.v[3:0]=…`, `dut.v[o+:w]=…`,
    /// or array-element `dut.mem[i][3:0]=…`): the (already-lowered) raw offset edge,
    /// the width edge, and the select kind. `None` for an element / bit-select write.
    pub(crate) part: Option<HierPart>,
}

/// A hierarchical INDEXED read `base[i]…[k]` whose `base` is a 2-segment hierarchical
/// reference (slice N3.1 + multi-dim follow-on). Deferred like [`DeferredHier`] — the
/// base net does not exist at lowering time — but resolution must choose the SELECT
/// KIND and arity from the resolved net's shape (a single-/multi-dim unpacked array
/// element word, a multi-dim packed bit-slice, or a vector bit-select), which is only
/// known after elaboration. EVERY index is LOWERED AT LOWERING TIME (with the full
/// param/genvar/function-formal context) into `idx_eids`; the fixup only builds the
/// flat-word/offset arithmetic and select around those eids (review N3.1: re-lowering
/// an index at fixup lost that context — a function-formal index silently resolved to
/// a shadowing outer net).
pub(crate) struct DeferredHierSelect {
    pub(crate) eid: u32,
    /// The select expression itself (ENG-1b: a refused clocking item is named at its
    /// use, also in a continuous assignment, where `cur_span` is the module header).
    pub(crate) span: Option<ast::Span>,
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    /// Indices in SOURCE order (`grid[i][j]` → `[i, j]`). Length 1 = the N3.1 scalar/
    /// vector/single-dim-array case; ≥2 = a multi-dim unpacked/packed element select.
    pub(crate) idx_eids: Vec<u32>,
    /// A trailing PART-select (`dut.mem[i][m:l]`, scalar `dut.v[m:l]`, `[b+:w]`) whose
    /// offset is normalized against the (element/net) LSB at resolution time — the
    /// READ twin of [`DeferredHierSelWrite`]'s `part`. `None` = a bit-select / whole
    /// element read (the pre-existing lanes), so those stay byte-identical.
    pub(crate) part: Option<HierPart>,
}

/// `$bits(u.X)` of a hierarchical NET or PARAMETER (§2 🆕 M ⓒ): the argument is a
/// type reference, never evaluated, but its width is not known until the sibling
/// instance has bound its nets and parameters — the same reason a whole read
/// `u.K` defers. The placeholder `Const` at `eid` is patched to the width.
pub(crate) struct DeferredHierBits {
    pub(crate) eid: u32,
    pub(crate) prefix: crate::ScopeRef,
    pub(crate) path: Vec<String>,
    pub(crate) span: Option<ast::Span>,
}

mod bits;
mod func_call;
mod read;
mod task_call;
mod write;

/// The lengths of the lists a lowering of an expression appends to and a later pass walks.
pub(crate) struct DeferredLens([usize; 12]);

/// The positions in `DeferredLens` of the dead selects, the edges and the nodes.
const DEAD: usize = 7;
const EDGES: usize = 8;
const NODES: usize = 10;

/// Take the entries of `v` from `from` on, but for those that stay.
fn take_thrown<T>(v: &mut Vec<T>, from: usize, stays: impl Fn(usize) -> bool) -> Vec<T> {
    let mut thrown = Vec::new();
    for (i, x) in (from..).zip(v.split_off(from)) {
        if stays(i) {
            v.push(x);
        } else {
            thrown.push(x);
        }
    }
    thrown
}

impl crate::Elaborator<'_> {
    pub(crate) fn deferred_lens(&self) -> DeferredLens {
        DeferredLens([
            self.deferred_hier.len(),
            self.deferred_hier_sel.len(),
            self.deferred_hier_bits.len(),
            self.deferred_hier_calls.len(),
            self.deferred_hier_write.len(),
            self.deferred_hier_sel_write.len(),
            self.pending_fill_width.len(),
            self.dead_mark(),
            self.edge_recs.len(),
            self.use_recs.len(),
            self.exprs.len(),
            self.probe_kept.len(),
        ])
    }

    /// Run `f`, whose lowering stays even inside a width probe (a routine body made on first
    /// use): it is lowered as outside one, and `drop_deferred_since` leaves what it appended.
    pub(crate) fn outside_probe<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        if !self.probing {
            return f(self);
        }
        let from = self.deferred_lens();
        self.probing = false;
        let out = f(self);
        self.probing = true;
        let to = self.deferred_lens();
        self.probe_kept.push((from, to));
        out
    }

    /// Forget what was appended since `lens`, for a lowering that is thrown away: what it
    /// left for a later pass is said again by the lowering that stays. Its placeholder nodes
    /// are never resolved now, so each becomes a constant, and so does each node with a width
    /// or a count where the records of those are forgotten.
    pub(crate) fn drop_deferred_since(&mut self, lens: DeferredLens) {
        let [hier, sel, bits, calls, write, sel_write, fill, dead, edges, uses, exprs, kept] =
            lens.0;
        let kept = self.probe_kept.split_off(kept);
        let stays =
            |list: usize, i: usize| (kept.iter()).any(|(a, b)| (a.0[list]..b.0[list]).contains(&i));
        let mut nodes: Vec<u32> = (take_thrown(&mut self.deferred_hier, hier, |i| stays(0, i)))
            .into_iter()
            .map(|d| d.eid)
            .chain(
                take_thrown(&mut self.deferred_hier_sel, sel, |i| stays(1, i))
                    .into_iter()
                    .map(|d| d.eid),
            )
            .chain(
                take_thrown(&mut self.deferred_hier_bits, bits, |i| stays(2, i))
                    .into_iter()
                    .map(|d| d.eid),
            )
            .chain(
                take_thrown(&mut self.deferred_hier_calls, calls, |i| stays(3, i))
                    .into_iter()
                    .map(|d| d.eid),
            )
            .collect();
        // an entry's place is its name (the sentinel net), so these are cut behind the last body
        let last = kept.last().map(|(_, b)| b.0);
        self.deferred_hier_write
            .truncate(last.map_or(write, |b| b[4].max(write)));
        self.deferred_hier_sel_write
            .truncate(last.map_or(sel_write, |b| b[5].max(sel_write)));
        self.pending_fill_width
            .truncate(last.map_or(fill, |b| b[6].max(fill)));
        for i in (dead..self.dead_mark()).filter(|&i| !stays(DEAD, i)) {
            self.forget_dead_selects(i..i + 1);
        }
        take_thrown(&mut self.use_recs, uses, |i| stays(9, i));
        if self.drop_edges_since(edges, exprs as u32, |i| stays(EDGES, i)) {
            // a width or a count in such a node has no record now, and is not decided
            nodes.extend(
                (exprs..self.exprs.len())
                    .filter(|&i| !stays(NODES, i))
                    .filter(|&i| match &self.exprs[i] {
                        ir::Expr::Select { kind, .. } => *kind != ir::SelKind::Bit,
                        ir::Expr::Replicate { .. } => true,
                        _ => false,
                    })
                    .map(|i| i as u32),
            );
        }
        if nodes.is_empty() {
            return;
        }
        let val = self.intern_const(crate::make_const_u32(0, 1));
        for eid in nodes {
            self.patch_expr(eid, ir::Expr::Const { val });
        }
    }
}
