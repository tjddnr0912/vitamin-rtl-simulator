//! The value-shape record (Q-SHAPE, structure only): ONE home for the five
//! projections that answer an already-lowered expression's realness and width,
//! and the one way in from outside this file.
//!
//! The five bodies below are today's functions moved here verbatim, under
//! private names, as MODULE-PRIVATE methods: nothing outside this file can call
//! one. The way in is a record built by an entry method —
//!
//! | entry | record | exit | answers like |
//! |---|---|---|---|
//! | `value_shape(eid)` | `ValueShape` | `.real.pre(tag)` | `expr_is_real(eid)` (deleted in S2A) |
//! | `value_shape(eid)` | `ValueShape` | `.bits.pre(tag)` | `ir_bits_of(eid)` (deleted in S3A) |
//! | `cast_shape(operand, eid)` | `CastShape` | `.real.pre(tag)` | `cast_operand_is_real(operand, eid)` (deleted in S2A) |
//! | `canon_answer(eid)` | `CanonAnswer` | `.pre(tag)` | `canonical_self_width(eid)` (deleted in S3A) |
//! | `canon_answer(eid)` | `CanonAnswer` | `.trusted_pre(tag)` | `trusted_self_width(eid)` (deleted in S3A) |
//!
//! and every exit takes a [`PreTag`], the name of that read. There is no
//! tag-less exit. `pre` is the value the moved body returns at that point: no
//! claim beyond today's answer is made here.
//!
//! LAZY by construction. A record holds the call's INPUTS (the expression id,
//! the cast operand, the elaborator borrow) and never an answer. Building one
//! evaluates nothing; its exit evaluates exactly the one body the replaced call
//! evaluated, at that point, once. The canonical / trusted exits take the
//! elaborator `&mut` like the replaced calls did: the canonical body
//! `pre_canonical_self_width_answer` advances its prefix memo (`selfw_scan` /
//! `selfw_cache` / `selfw_seen_gen`) and relies on post-order evaluation, so an
//! answer computed early or twice would not be the same sequence of memo steps.
//!
//! The tag is a name only: no exit branches on it, stores it or counts it.
//! `tests/pretag_ratchet.rs` pins the tag set, the calls among the five bodies
//! below (the in-body set, untagged by design) and that this file declares no
//! child module and no non-private body.

use super::*;
use sim_ir::pretag::PreTag;

/// Lazy realness / width record of one already-lowered expression. Holds the
/// expression id and the elaborator borrow; each field is one exit.
pub(crate) struct ValueShape<'e, 's> {
    /// Realness of the expression: `.pre(tag)` answers as `pre_expr_is_real`.
    pub(crate) real: RealPre<'e, 's>,
    /// Self-determined width over the partial arena: `.pre(tag)` answers as
    /// `pre_irbits`.
    pub(crate) bits: BitsPre<'e, 's>,
}

/// The realness exit of a [`ValueShape`].
pub(crate) struct RealPre<'e, 's> {
    el: &'e Elaborator<'s>,
    eid: u32,
}

/// The width exit of a [`ValueShape`].
pub(crate) struct BitsPre<'e, 's> {
    el: &'e Elaborator<'s>,
    eid: u32,
}

/// Lazy realness record of a cast operand: the operand's syntax and its lowered
/// id, the pair the replaced call passed.
pub(crate) struct CastShape<'e, 's, 'x> {
    /// Realness of the cast operand: `.pre(tag)` answers as
    /// `pre_cast_operand_is_real`.
    pub(crate) real: CastRealPre<'e, 's, 'x>,
}

/// The realness exit of a [`CastShape`].
pub(crate) struct CastRealPre<'e, 's, 'x> {
    el: &'e Elaborator<'s>,
    operand: &'x ast::Expr,
    eid: u32,
}

/// Lazy canonical self-width record of one already-lowered expression. Holds
/// the `&mut` elaborator borrow the canonical rule's memo needs and the id;
/// each exit consumes the record, so one record answers once.
pub(crate) struct CanonAnswer<'e, 's> {
    el: &'e mut Elaborator<'s>,
    eid: u32,
}

impl RealPre<'_, '_> {
    /// `pre` = what the realness body `pre_expr_is_real` answers for this
    /// expression now.
    #[inline]
    pub(crate) fn pre(self, _tag: PreTag) -> bool {
        self.el.pre_expr_is_real(self.eid)
    }
}

impl BitsPre<'_, '_> {
    /// `pre` = what the width body `pre_irbits` answers for this expression
    /// now.
    #[inline]
    pub(crate) fn pre(self, _tag: PreTag) -> Option<u32> {
        self.el.pre_irbits(self.eid)
    }
}

impl CastRealPre<'_, '_, '_> {
    /// `pre` = what the cast realness body `pre_cast_operand_is_real` answers
    /// for this operand now.
    #[inline]
    pub(crate) fn pre(self, _tag: PreTag) -> bool {
        self.el.pre_cast_operand_is_real(self.operand, self.eid)
    }
}

impl CanonAnswer<'_, '_> {
    /// `pre` = what the canonical body `pre_canonical_self_width_answer`
    /// answers for this expression now (the memo steps included).
    #[inline]
    pub(crate) fn pre(self, _tag: PreTag) -> Option<sim_ir::selfwidth::SelfWidth> {
        self.el.pre_canonical_self_width_answer(self.eid)
    }

    /// `pre` = what the trusted body `pre_trusted_self_width` answers for this
    /// expression now.
    #[inline]
    pub(crate) fn trusted_pre(self, _tag: PreTag) -> Option<u32> {
        self.el.pre_trusted_self_width(self.eid)
    }
}

impl<'s> Elaborator<'s> {
    /// The realness / width record of `eid`. Evaluates nothing.
    #[inline]
    pub(crate) fn value_shape(&self, eid: u32) -> ValueShape<'_, 's> {
        ValueShape {
            real: RealPre { el: self, eid },
            bits: BitsPre { el: self, eid },
        }
    }

    /// The realness record of the cast operand `operand` lowered to `eid`.
    /// Evaluates nothing.
    #[inline]
    pub(crate) fn cast_shape<'x>(&self, operand: &'x ast::Expr, eid: u32) -> CastShape<'_, 's, 'x> {
        CastShape {
            real: CastRealPre {
                el: self,
                operand,
                eid,
            },
        }
    }

    /// The canonical self-width record of `eid`. Evaluates nothing: the memo is
    /// stepped only by an exit.
    #[inline]
    pub(crate) fn canon_answer(&mut self, eid: u32) -> CanonAnswer<'_, 's> {
        CanonAnswer { el: self, eid }
    }
}

// ── the five bodies, moved verbatim (module-private) ─────────────────────────
// Moved from expr_cast.rs (`cast_operand_is_real`, `expr_is_real`), expr_ctx.rs
// (`trusted_self_width`, `ir_bits_of`) and packed.rs (`canonical_self_width`)
// at batch 8 783c6b4f. Only the names changed, in definitions and in-body
// calls, and `pub(crate)` was dropped:
//   expr_is_real         -> pre_expr_is_real
//   cast_operand_is_real -> pre_cast_operand_is_real
//   ir_bits_of           -> pre_irbits
//   trusted_self_width   -> pre_trusted_self_width
//   canonical_self_width -> pre_canonical_self_width_answer
// Two names are not plain `pre_` names: at these lengths rustfmt lays each body
// out token for token as it was (SP-0b' compares the token streams).

impl Elaborator<'_> {
    /// True when the cast operand is real-valued. Reuses the IR `expr_is_real` for
    /// the common shapes, and additionally recognizes a user real-returning function
    /// call REACHABLE through the real-propagating positions (unary `+/-`, real
    /// arithmetic, ternary, parens) — the IR `Call` node carries no real flag, so
    /// `expr_is_real` alone mis-treats `int'(real_fn())` / `int'(-real_fn())` as
    /// integral (a bit-reinterpret) instead of routing through the real→int round
    /// path. The engine itself evaluates the real arithmetic correctly (the return
    /// net is `NetKind::Real`); only this elaborate routing decision needs the call.
    fn pre_cast_operand_is_real(&self, operand: &ast::Expr, eid: u32) -> bool {
        self.pre_expr_is_real(eid) || self.ast_has_real_call(operand)
    }

    /// Static real-ness of an already-lowered ExprId (for §6.2 illegality gates
    /// and the §4.1a format-string check).
    ///
    /// The RULE lives in `sim_ir::realness` because the ENGINE needs the same
    /// answer — §11.8.1 makes the integral-to-real conversion boundary
    /// self-determined, so the engine has to know a binary is REAL before it
    /// evaluates either operand, and a second spelling of "what is real" is how
    /// the two crates drift. This is the elaborate-side driver: it recurses,
    /// because its arena is still growing while it lowers.
    fn pre_expr_is_real(&self, eid: u32) -> bool {
        if self.hier_shape(eid).is_some_and(|h| h.real) {
            return true;
        }
        let cx = ir::realness::RealnessCtx {
            exprs: &self.exprs,
            consts: &self.consts,
            nets: &self.nets,
            real_elem_dyn_nets: &self.real_elem_dyn_nets,
            func_ret_is_real: &|f: u32| {
                self.func_metas
                    .get(f as usize)
                    .and_then(|m| self.nets.get((m.base_net + m.return_slot) as usize))
                    .is_some_and(|n| matches!(n.kind, ir::NetKind::Real))
            },
        };
        ir::realness::expr_is_real_node(&cx, &|id| self.pre_expr_is_real(id), eid)
    }

    /// `e`'s self width, but only when it can be TRUSTED — the one spelling of the
    /// §4.5.320/321 guard. Elaborate's own mirror (`ir_bits_of`) is the answer, and
    /// the canonical rule is the check on it: `None` from the mirror means the width
    /// is unknown here (a placeholder / string-producing / array-reduction rhs), and
    /// a canonical answer that DISAGREES means the mirror fabricated one. (A class
    /// field used to be the measured instance — it lowers to a 32-bit handle net —
    /// until `ir_bits_of` began reading the same `class_field_widths` sidecar the
    /// canonical rule reads; the check stays for any other disagreement.)
    /// Resizing or sealing on either is a rung down the ladder — measured in both
    /// directions in §4.5.320 — so a caller that gets `None` must keep its pre-slice
    /// behavior rather than guess.
    fn pre_trusted_self_width(&mut self, e: u32) -> Option<u32> {
        let known = self.pre_irbits(e)?;
        let canon = self.pre_canonical_self_width_answer(e).map(|s| s.width);
        canon.is_none_or(|c| c == known).then_some(known)
    }

    /// Self-determined width of an already-lowered expr (mirrors the engine's
    /// width table rules over the partial arena). `None` ⇒ loud at the caller.
    fn pre_irbits(&self, eid: u32) -> Option<u32> {
        let e = self.exprs.get(eid as usize)?;
        Some(match e {
            ir::Expr::Const { val } => self.consts.get(*val as usize)?.width.max(1),
            ir::Expr::Signal { net, .. } => {
                // A CLASS-FIELD read is `Signal{net: <32-bit HANDLE>, word: Some(fid)}`;
                // its own width is in the `class_field_widths` sidecar, which is what
                // the engine's width table and `canonical_self_width` read. Answering
                // the handle's 32 here made `trusted_self_width` see a disagreement and
                // decline for every class-field read (ROADMAP §2 F7).
                if let Some(&(w, _)) = self.class_field_widths.get(&eid) {
                    return Some(w.max(1));
                }
                // A hierarchical placeholder: the width its declaration walk
                // recorded (`hier_leaf_shape.rs`), verified at resolution.
                if let Some(h) = self.hier_placeholder_shape.get(&eid) {
                    return Some(h.width);
                }
                let nv = self.nets.get(*net as usize)?;
                // review F1: a String handle's table width is 0 — `.max(1)`
                // made `$bits(s)` a silent 1. Dynamic length ⇒ loud at site.
                if nv.kind == ir::NetKind::String {
                    return None;
                }
                nv.width.max(1)
            }
            ir::Expr::Select { width, kind, .. } => match kind {
                ir::SelKind::Bit => 1,
                // direct Const OR the synthesized `Add(Sub(msb,lsb),1)` width
                // tree (mirrors the engine's shallow width-edge fold).
                _ => self.width_edge_u32(*width)?,
            },
            ir::Expr::Concat { parts } => {
                let mut s: u64 = 0;
                for &p in parts {
                    s += self.pre_irbits(p)? as u64;
                }
                u32::try_from(s).ok()?
            }
            ir::Expr::Replicate { count, value } => {
                let c = self.width_edge_u32(*count)? as u64;
                let vw = self.pre_irbits(*value)? as u64;
                u32::try_from(c * vw).ok()?
            }
            ir::Expr::Unary { op, operand } => match op {
                ir::UnOp::Plus | ir::UnOp::Minus | ir::UnOp::BitNot => self.pre_irbits(*operand)?,
                _ => 1, // reductions / LogNot
            },
            ir::Expr::Binary { op, lhs, rhs } => {
                use ir::BinOp::*;
                match op {
                    Add | Sub | Mul | Div | Mod | BitAnd | BitOr | BitXor | BitXnor => {
                        self.pre_irbits(*lhs)?.max(self.pre_irbits(*rhs)?)
                    }
                    // power / shifts: width = LEFT operand (IEEE Table 11-21); the
                    // RHS (exponent / shift amount) is self-determined.
                    Pow | Shl | Shr | AShl | AShr => self.pre_irbits(*lhs)?,
                    _ => 1, // comparisons / case(z/x) / logical
                }
            }
            ir::Expr::Ternary { then_e, else_e, .. } => {
                self.pre_irbits(*then_e)?.max(self.pre_irbits(*else_e)?)
            }
            // ⓑ-breadth (v17): with-clause iterator carries its own width.
            ir::Expr::ArrayItem { width, .. } => (*width).max(1),
            ir::Expr::SysFunc { which, args } => {
                use ir::SysFuncId as F;
                match which {
                    F::Time | F::Realtime | F::Itor | F::BitsToReal | F::RealToBits
                    // v18: `.atoreal()` → 64-bit real.
                    | F::StrAtoreal
                    // v19: N6 real-math (§20.8.2) — all return 64-bit real.
                    | F::Ln
                    | F::Log10
                    | F::Exp
                    | F::Sqrt
                    | F::Pow
                    | F::Floor
                    | F::Ceil
                    | F::Sin
                    | F::Cos
                    | F::Tan
                    | F::Asin
                    | F::Acos
                    | F::Atan
                    | F::Atan2
                    | F::Hypot
                    | F::Sinh
                    | F::Cosh
                    | F::Tanh
                    | F::Asinh
                    | F::Acosh
                    | F::Atanh => 64,
                    // v34: `TwoState` keeps its operand's width.
                    F::Signed | F::Unsigned | F::TwoState => {
                        let a = *args.first()?;
                        self.pre_irbits(a)?
                    }
                    // v34: the real→int conversion is a 128-bit signed integer.
                    F::RealToInt => 128,
                    F::Clog2
                    | F::Rtoi
                    | F::DynSize
                    | F::AssocNum
                    | F::AssocExists
                    | F::AssocFirst
                    | F::AssocNext
                    | F::AssocLast
                    | F::AssocPrev
                    | F::Random
                    | F::Urandom
                    | F::UrandomRange
                    | F::CountOnes
                    | F::Stime
                    | F::Fopen
                    | F::TestPlusargs
                    | F::ValuePlusargs
                    | F::StrLen
                    | F::StrCmp
                    // v9 file-read family + $dist_* + $cast: all return `int`.
                    | F::Fgets
                    | F::Fscanf
                    | F::Sscanf
                    | F::Fread
                    | F::Feof
                    | F::Fgetc
                    | F::Ungetc
                    | F::DistUniform
                    | F::DistNormal
                    | F::DistExponential
                    | F::DistPoisson
                    | F::DistChiSquare
                    | F::DistT
                    | F::DistErlang
                    | F::Cast
                    // v18: string→int conversions — all `int`.
                    | F::StrAtoi
                    | F::StrAtohex
                    | F::StrAtooct
                    | F::StrAtobin => 32,
                    F::OneHot | F::OneHot0 | F::IsUnknown => 1,
                    F::StrGetC => 8,
                    // a reduction without a `with` clause has the type of the elements
                    // (7.12.3), with one the type of that expression, which the node does
                    // not tell
                    F::ArrSum | F::ArrProduct | F::ArrAnd | F::ArrOr | F::ArrXor
                        if !self.case_late =>
                    {
                        let [h] = args.as_slice() else { return None };
                        match self.exprs.get(*h as usize)? {
                            ir::Expr::Signal { net, .. } => self.vector_elem_type(*net)?.0,
                            _ => return None,
                        }
                    }
                    // element-typed pops / dynamic-length string producers — width is the
                    // element (handle) type, not a SysFunc-intrinsic constant.
                    F::QPopBack
                    | F::QPopFront
                    | F::Sformatf
                    | F::StrSubstr
                    | F::StrToUpper
                    | F::StrToLower
                    | F::StrCast
                    | F::ArrSum
                    | F::ArrProduct
                    | F::ArrAnd
                    | F::ArrOr
                    | F::ArrXor
                    // v37: a `$readmem*` target marker is not a value.
                    | F::ReadmemAssocTarget => return None,
                }
            }
            // A user function call's width is its declared return width (so a fill
            // sibling — `case(f8()) '1:`, `x == f16()` — sizes to it, not 32).
            // A hierarchical call placeholder reads its recorded return width.
            ir::Expr::Call { func, .. } => match self.hier_placeholder_shape.get(&eid) {
                Some(h) => h.width,
                None => self.func_metas.get(*func as usize)?.ret_width.max(1),
            },
        })
    }

    /// THE canonical §5.4.1/§5.5 self-width/self-signedness of an
    /// already-lowered ExprId — the very answer `sim-engine`'s `WidthTable`
    /// will compute for it, class-field sidecar and declared function return
    /// included. `None` = NOT YET KNOWABLE (see below), which every caller must
    /// keep distinct from "unsigned". The index seal was the first caller; the
    /// size/primitive cast asks the same question about its operand
    /// (`cast_operand_signed`), which is why the name is no longer index-shaped.
    ///
    /// ⚠️ `self_width_of` asserts a POST-ORDER arena (`child < parent`), and this
    /// DOES run over slots holding a clone-installed back-edge — measured, six
    /// times in one design, from inside `resolve_deferred_hier_sel`. It survives
    /// only because every node the hierarchical read builders install is a
    /// `Signal` or a `Select`, and the rule treats both as LEAVES (it never asks
    /// for the child width of a `Signal`'s word or of a `Select`'s base/offset).
    /// The safety is incidental, not structural: a builder that ever installs a
    /// `Concat`/`Binary`/`$signed` top node turns that assert into a panic.
    fn pre_canonical_self_width_answer(
        &mut self,
        eid: u32,
    ) -> Option<sim_ir::selfwidth::SelfWidth> {
        // NOT YET KNOWABLE is not the same answer as UNSIGNED, and conflating
        // them is a silent-wrong. A hierarchical reference lowers to a
        // PLACEHOLDER — `Signal{net: POISON_NET}` / `Call{func: POISON_FID}` —
        // patched to the real net/callee only after every instance exists. Ask
        // the canonical rule about one of those and it reads a net that is not
        // there, falls back to 1-bit unsigned, and the seal zero-extends an
        // index that is about to become signed −1: `mg[u.k]` on
        // `reg [7:0] mg[-3:2]` went from the oracle's `aa` to `x` plus an E4002
        // (correct-support → loud-wrong, a rung DOWN the ladder). So say
        // `None` and let the seal decline, exactly as it did before §4.5.309 —
        // unless the placeholder's declared shape was recorded when it was
        // created (`hier_leaf_shape.rs`): then `fill` answers from the record,
        // and `mg[u.k]` selects `9f` as both oracles do (s15 m_idx2).
        //
        // The question is about THIS index's subtree, so it is asked of the
        // subtree. An earlier version scanned the whole arena prefix `0..=eid`,
        // which is a superset — and it made the answer depend on unrelated
        // statement ORDER: `$display(u.k); $display(mz[bg]);` declined and went
        // loud while the same two lines swapped came out correct, because the
        // hierarchical read had not been pushed yet. The walk is the same
        // `_`-free shape as `index_is_repeatable`.
        // The MEMO is a different question and keeps the older, coarser guard.
        // It is a prefix `Vec`, so an entry is only sound once every id below it
        // is final; a placeholder anywhere in the prefix makes the whole tail
        // provisional. When that happens this index is still answerable — its
        // own subtree is clean, checked above — so it is answered WITHOUT the
        // cache rather than declined, which is what removed the statement-order
        // dependence the earlier prefix-only guard had.
        let mut i = self.selfw_scan as usize;
        let last = eid as usize;
        let mut prefix_final = true;
        while i <= last {
            if self.is_unshaped_placeholder(i as u32, &self.exprs[i]) {
                self.selfw_scan = i as u32;
                // Defensive, and measured to be a no-op: nothing at or above a
                // live placeholder can have been cached, because a placeholder
                // is created when its id is FRESH, so every id above it was
                // answered later — and any such answer had to walk past this
                // very scan.
                self.selfw_cache.truncate(i);
                prefix_final = false;
                break;
            }
            i += 1;
        }
        if prefix_final {
            self.selfw_scan = i as u32;
        }
        // Only now ask about THIS index's subtree — and only when the prefix scan
        // says there is a live placeholder at all. The subtree lies inside
        // `0..=eid` (post-order; the only children above a parent are clone
        // installs, which are never placeholders), so a clean prefix proves a
        // clean subtree and the walk can be skipped entirely. That matters: the
        // walk runs per indexed select, and paying it in every design — none of
        // which has a hierarchical reference — measured +6% on a 12000-select
        // elaboration.
        if !prefix_final
            && self.with_seen(eid as usize, |me, seen, gen| {
                me.index_has_placeholder(eid, seen, gen)
            })
        {
            return None;
        }
        // Past that scan the whole prefix is resolved, and a resolved expr is
        // never rewritten, so these entries are final and the cache makes a
        // design with many indexed selects pay for the fill once in total
        // rather than once per select.
        let metas = &self.func_metas;
        let call_ret = move |f: u32| metas.get(f as usize).map(|m| (m.ret_width, m.ret_signed));
        let ctx = sim_ir::selfwidth::ExprCtx {
            exprs: &self.exprs,
            consts: &self.consts,
            nets: &self.nets,
        };
        let fill = |sw: &mut Vec<sim_ir::selfwidth::SelfWidth>, i: u32| {
            let s = if let Some(&(w, sg)) = self.class_field_widths.get(&i) {
                sim_ir::selfwidth::SelfWidth {
                    width: w.max(1),
                    signed: sg,
                }
            } else if let Some(h) = self.hier_placeholder_shape.get(&i) {
                // A hierarchical placeholder with a recorded shape answers it; the
                // resolution pass refuses a net/function that differs, so the
                // cached entry stays the answer after the patch.
                sim_ir::selfwidth::SelfWidth {
                    width: h.width,
                    signed: h.signed,
                }
            } else {
                sim_ir::selfwidth::self_width_of(ctx, &call_ret, sw, i)
            };
            if (i as usize) < sw.len() {
                sw[i as usize] = s;
            } else {
                sw.push(s);
            }
            s
        };
        if prefix_final {
            let mut sw = std::mem::take(&mut self.selfw_cache);
            let mut out = sw.get(eid as usize).copied();
            for i in sw.len() as u32..=eid {
                out = Some(fill(&mut sw, i));
            }
            self.selfw_cache = sw;
            return out;
        }
        // PROVISIONAL prefix: the cache cannot be kept, but recomputing the whole
        // `0..=eid` range per index is quadratic — a design with one hierarchical
        // read before 3000 indexed selects went 0.08 s to 0.40 s, and 12000 of
        // them to 34 s. Only this index's own SUBTREE is needed, and it is clean
        // (checked above), so the scratch buffer is filled at the subtree's ids
        // in post-order and everything else is left alone. Same rule, same
        // driver — just fewer entries.
        let mut scratch = std::mem::take(&mut self.selfw_scratch);
        if scratch.len() <= last {
            scratch.resize(
                last + 1,
                sim_ir::selfwidth::SelfWidth {
                    width: 1,
                    signed: false,
                },
            );
        }
        let mut seen = std::mem::take(&mut self.selfw_seen);
        if seen.len() <= last {
            seen.resize(last + 1, 0);
        }
        self.selfw_seen_gen = self.selfw_seen_gen.wrapping_add(1);
        if self.selfw_seen_gen == 0 {
            // Wrap: every stamp would alias generation 0, so clear once.
            seen.iter_mut().for_each(|s| *s = 0);
            self.selfw_seen_gen = 1;
        }
        let gen = self.selfw_seen_gen;
        let mut order = Vec::new();
        let ok = self.collect_subtree_postorder(eid, &mut order, &mut seen, gen);
        self.selfw_seen = seen;
        if !ok {
            self.selfw_scratch = scratch;
            return None;
        }
        let mut out = None;
        for id in order {
            out = Some(fill(&mut scratch, id));
        }
        self.selfw_scratch = scratch;
        out
    }
}
