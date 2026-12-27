//! constant expression evaluation — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// The decl-init flush verdict for a const array parameter declarator — see
/// `array_param_init_pattern`.
pub(crate) enum ArrayParamInit {
    Keep,
    Skip,
    Use(ast::Expr),
}

/// Canonical dedup key for the const pool. Cloning the `Vec<u64>` planes keeps
/// the compare total and order-independent (used only for lookup, never to drive
/// arena order — see determinism note).
pub(crate) type ConstKey = (u32, bool, u8, Vec<u64>, Vec<u64>);

/// Sign-aware i64 fold of an integer literal: an EXPLICITLY signed based
/// literal with its sign bit set (`8'shFF`) folds negative. A plain decimal
/// (`4294967295`) is the positive value as written — IEEE marks unsized
/// decimals signed, but the written magnitude is the value (iverilog folds it
/// positive), so sign-extending on the bit image would turn it into -1. The
/// image must fit i64 (else None → loud at the param sites). X/Z bits → None.
/// Truncate / sign-extend `v` to a `w`-bit value of the given signedness — the
/// coercion `coerce_param_value` applies to a scalar param, factored out so a
/// const ARRAY element (GAP-G) is coerced to its ELEMENT type the SAME way (so
/// a narrow element such as `bit[3:0]` / `byte` truncates its init literal to
/// match the runtime net and iverilog). `w == 0` or `w >= 64` keeps the full i64.
/// Minimal width (in bits) to hold `v` as a TWO'S-COMPLEMENT SIGNED value: the
/// magnitude's bit-length plus one sign bit. `0` → 1, `5` → 4, `-1` → 1,
/// `2^31` → 33, but `-2^31` → 32 (a negative power of two needs one fewer bit
/// than its positive twin). Used to size an untyped decimal param to its VALUE
/// (IEEE §6.20.2) rather than the magnitude literal's width. Always ≤ 64 for a
/// foldable `i64` (`i64::MIN` gives 64).
pub(crate) fn min_signed_bits(v: i64) -> u32 {
    let mag = if v < 0 { !v as u64 } else { v as u64 };
    (64 - mag.leading_zeros()) + 1
}

pub(crate) fn coerce_i64_to_width(v: i64, w: u32, signed: bool) -> i64 {
    ast::value_rules::wrap_i128(i128::from(v), w, signed).unwrap_or(v)
}

/// IEEE 1800 §11.4.2 / §9.4.5: a `repeat`/replication count whose CONSTANT value
/// carries X/Z bits evaluates to 0. [`Elaborator::const_eval_in_scope`] is X/Z-blind — it
/// returns `None` for an X/Z literal exactly as it does for a genuinely runtime
/// value — so an intra-assignment count fold must use THIS to distinguish a constant
/// literal that folded to X/Z (⇒ 0 iterations / immediate write) from a runtime
/// count (⇒ loud). Peels `(…)` and unary `+`/`-`/`~` down to the int-literal operand.
/// (Review finding: `repeat(2'bx1) @(ev)` was wrongly rejected as runtime; iverilog
/// treats it as 0 iterations.)
pub(crate) fn count_lit_is_xz(e: &ast::Expr) -> bool {
    match &e.kind {
        ast::ExprKind::IntLit {
            kind,
            raw,
            origin: _,
        } => parse_int_literal(raw, *kind)
            .map(|cv| cv.bits.unk.iter().any(|&w| w != 0))
            .unwrap_or(false),
        ast::ExprKind::Paren { inner } => count_lit_is_xz(inner),
        ast::ExprKind::Unary { operand, .. } => count_lit_is_xz(operand),
        _ => false,
    }
}

/// §4.5.186: is a net/var kind an INTEGER kind a const function may use for a formal
/// / local / return (fits the i64 const domain)? Excludes real/realtime/string/event/
/// class-handle/etc. — those make a const-function call loud (correct-or-loud).
pub(crate) fn netvar_kind_is_int_const(kind: ast::NetVarKind) -> bool {
    matches!(
        kind,
        ast::NetVarKind::Reg
            | ast::NetVarKind::Logic
            | ast::NetVarKind::Integer
            | ast::NetVarKind::Time
            | ast::NetVarKind::Bit
            | ast::NetVarKind::Byte
            | ast::NetVarKind::Shortint
            | ast::NetVarKind::Int
            | ast::NetVarKind::Longint
    )
}

/// §4.5.186: truncate/sign-extend an i64 to a `width`-bit value (the SV self-width
/// coercion of a const-function return). `width >= 64` is the identity; a narrower
/// width masks to the low bits and sign-extends when `signed` and the sign bit is set.
pub(crate) fn coerce_int_width(v: i64, width: u32, signed: bool) -> i64 {
    ast::value_rules::wrap_i128(i128::from(v), width, signed).unwrap_or(v)
}

/// Const-fold a `#delay` value to integer ticks on the GLOBAL precision timeline.
/// `mult` is the module's delay multiplier `M = 10^(unit_exp − global_prec_exp)`:
/// a delay of `d` module-units becomes `round(d × M)` precision ticks (IEEE 1364 §9
/// round-half-away). The multiply happens INSIDE the rounding so a fractional
/// `#2.5` with `M=1000` is the exact `2500`, not `round(2.5)×1000`. With `M=1` (the
/// 1ns/1ns base) this is byte-identical to the prior `round(d)` behavior.
pub(crate) fn const_delay_ticks(e: &ast::Expr, mult: u64, prec_mult: u64) -> Option<u32> {
    let pick = match &e.kind {
        ast::ExprKind::MinTypMax { typ, .. } => typ.as_ref(),
        _ => e,
    };
    let real = match &pick.kind {
        ast::ExprKind::RealLit { raw, .. } => Some(raw),
        ast::ExprKind::Paren { inner } => match &inner.kind {
            ast::ExprKind::RealLit { raw, .. } => Some(raw),
            _ => None,
        },
        _ => None,
    };
    if let Some(raw) = real {
        return Some(real_delay_ticks(parse_real_f64(raw), mult, prec_mult));
    }
    // integer delay: exact `d × M` (saturating into u32) — a whole-unit count is
    // already an exact multiple of the module precision (unit ≥ prec), so
    // stage-1 rounding is the identity here.
    //
    // Folded at 64 bits, NOT through `const_eval_u32`. That helper takes the low
    // 32 bits (`const_fn.rs`: `… .first() … as u32`), which for a delay is a WRAP,
    // and a wrap on a delay is a silent early fire — measured, `assign
    // #5000000000` under `1ns/1ns` fired at t=705032704 (= 5e9 mod 2^32, 7.09×
    // early) with `errors=0`, while iverilog never fired it. The other two branches
    // of this function already saturate; the integer branch was the one that
    // escaped its own policy.
    const_delay_u64(pick).map(|d| d.saturating_mul(mult).min(u32::MAX as u64) as u32)
}

/// TWO-STAGE (doc-08) real → tick conversion: round to the MODULE's own precision
/// first (P = M/S), then scale by S = 10^(prec − global) to global ticks. S == 1
/// (single-timescale designs / legacy entry) ⇒ round(d × M).
///
/// Factored out of `const_delay_ticks`'s real-LITERAL branch so the scope-resolved
/// twin (`Elaborator::delay_ticks_in_scope`, for `parameter real RD = 2.5`) rounds
/// through the SAME two stages. Two spellings of this is how `#2.5` and `#(RD)`
/// would land on different ticks under a `10ns/1ns` module.
fn real_delay_ticks(x: f64, mult: u64, prec_mult: u64) -> u32 {
    let s_mult = prec_mult.max(1);
    let p_mult = (mult / s_mult).max(1);
    let stage1 = ((x * p_mult as f64).round() as i64).clamp(0, u32::MAX as i64) as u64;
    stage1.saturating_mul(s_mult).min(u32::MAX as u64) as u32
}

/// A time literal whose UNIT is finer than the design's PRECISION, in the module's
/// own time units — the ONE place a delay's value can carry a fraction the tick
/// grid cannot hold, so it is rounded HERE, at the leaf, and nowhere else.
///
/// `x` is the literal's value in its own unit and `e = unit_exp − global_prec` is
/// negative. `x·10^e` is the value in global precision ticks; the module's grain is
/// `prec_mult` of those, so the rounded tick count is
/// `round(x·10^e / prec_mult) · prec_mult`, and dividing by `mult` puts it back in
/// module units for the caller's own `real_delay_ticks`.
///
/// ⚠️⚠️ Leaf rounding, and ONLY for `e < 0`. Both are measured, and neither is the
/// rule the surrounding lanes use:
/// - `#(2.5ns + 2.5ns)` under `1ns/1ns` is 5 ns in both oracles, not 6 — a REAL
///   literal (`e == 0` there) keeps its fraction to the end, which is why this is
///   gated on the unit rather than on the fraction.
/// - `#(1250fs + 1250fs)` under `1ns/1ps` is 2 ps in both oracles, not 3 — with the
///   sum rounded once it would be 2.5 ps → 3. So a sub-precision-UNIT leaf is
///   rounded before it is added, and the two rules coexist because they are asked
///   about different literals.
/// - `#(2500ps + 1000ps)` under `1ns/1ns` is 4 ns in both oracles either way; it is
///   the cell that does NOT separate them, which is why it cannot be the evidence.
///
/// On `#(2*1250ps)` and `#(2500ps/2)` under `1ns/1ns` this lands on iverilog's
/// answer (2 ns, 2 ns) where verilator says 3 ns and 1.25 ns — an ORACLE SPLIT the
/// row records. vita answered NEITHER before (it dropped the delay entirely), so
/// this is a rung up on a split axis, not a side-change.
fn subprec_unit_ticks(x: f64, e: i32, mult: u64, prec_mult: u64) -> f64 {
    let g = prec_mult.max(1) as f64;
    ((x * 10f64.powi(e) / g).round() * g) / mult.max(1) as f64
}

/// The delay path's own integer fold: the full low-64-bit value of a 2-state
/// literal, so the caller can SATURATE rather than wrap.
///
/// Deliberately not a widening of `const_eval_u32`, which serves indices, bounds
/// and widths as well — each of those has its own out-of-range policy, and giving
/// them all this one silently would be the shared-machinery mistake
/// ENGINEERING_RULES records ("adding a rule to a shared walk must be opt-in").
///
/// ⚠️ REMAINING GAP (ROADMAP §2): a delay that exceeds `u32::MAX` precision ticks
/// is still CLAMPED rather than reported. The IR field is `u32`, so representing
/// it needs a frozen-type change; reporting it needs a new W-code. Until then the
/// clamp is wrong only for a run that actually reaches 4.29e9 ticks, instead of
/// wrong for every such delay.
fn const_delay_u64(e: &ast::Expr) -> Option<u64> {
    match &e.kind {
        ast::ExprKind::IntLit {
            kind,
            raw,
            origin: _,
        } => {
            let cv = literal::parse_int_literal(raw, *kind)?;
            // x/z in a delay is not a constant — same rule as `const_eval_u32`.
            if cv.bits.unk.iter().any(|&w| w != 0) {
                return None;
            }
            Some(cv.bits.val.first().copied().unwrap_or(0))
        }
        ast::ExprKind::Paren { inner } => const_delay_u64(inner),
        // §11.6: a delay is a SELF-DETERMINED position read as UNSIGNED, so a
        // negated SIZED literal wraps at its OWN width — `#(-4'd1)` is 15 and
        // `#(-8'sd1)` is 255, both oracles, where `const_eval_u32`'s 32-bit
        // `wrapping_neg` made them 4294967295 and the assign never fired at all
        // (silent, exit 0 — ROADMAP §2 "Delays / events"). The UNSIZED spelling
        // `#(-1)` is 32 bits wide and keeps exactly the value it had.
        // `delay_ticks_in_scope`'s integer lane already folds this rule for the
        // shapes that need a scope (`const_unsigned_selfdet`); this is the
        // literal-only twin, and it must agree with it.
        ast::ExprKind::Unary {
            op: ast::UnOp::Minus,
            operand,
        } => {
            let mut inner = operand.as_ref();
            while let ast::ExprKind::Paren { inner: i } = &inner.kind {
                inner = i;
            }
            let ast::ExprKind::IntLit {
                kind,
                raw,
                origin: _,
            } = &inner.kind
            else {
                return const_eval_u32(e).map(|v| v as u64);
            };
            // A literal this lane cannot read (an unsized fill `'1`, a malformed
            // one), one carrying x/z, or one WIDER than 64 bits: hand the shape back
            // to the fold it had, rather than decline. ⚠️ Measured, and it is not a
            // formality — `assign #(-128'd1) y = a;` DECLINED fires with no delay at
            // all, where iverilog never fires it and the pre-slice fold did not
            // either. A shape this arm cannot improve keeps its answer.
            let fallback = || const_eval_u32(e).map(|v| v as u64);
            let Some(cv) = literal::parse_int_literal(raw, *kind) else {
                return fallback();
            };
            if cv.bits.unk.iter().any(|&w| w != 0) || cv.width == 0 || cv.width > 64 {
                return fallback();
            }
            let v = cv.bits.val.first().copied().unwrap_or(0);
            let m = if cv.width >= 64 {
                u64::MAX
            } else {
                (1u64 << cv.width) - 1
            };
            Some(v.wrapping_neg() & m)
        }
        // Anything else (a param ref, an expression) keeps the pre-existing
        // 32-bit fold: widening those is a separate question about the constant
        // evaluator, not about this wrap.
        _ => const_eval_u32(e).map(|v| v as u64),
    }
}

/// If `e` (looking through `Paren`) is an unsized single-bit fill literal
/// (`'0`/`'1`/`'x`/`'z`, IEEE §5.7.1), return its `(raw, kind)` so the caller can
/// size it to the context width. `None` for any other expression.
pub(crate) fn fill_literal_ast(e: &ast::Expr) -> Option<(&str, ast::IntLitKind)> {
    match &e.kind {
        ast::ExprKind::IntLit {
            kind,
            raw,
            origin: _,
        } if literal::is_fill_literal(raw, *kind) => Some((raw.as_str(), *kind)),
        ast::ExprKind::Paren { inner } => fill_literal_ast(inner),
        _ => None,
    }
}

/// Fold a fill literal `(kind, raw)` to its i64 value at `width` (low 64 bits;
/// a >64-bit param is already outside the i64 param model). `'1`@64 → all ones
/// (i64 `-1`), `'1`@48 → `0xFFFFFFFFFFFF`, `'0` → 0.
/// A fill literal (`'0`/`'1`) as an i64 at `width`. **Declines an `'x`/`'z` fill**: the
/// i64 domain has no unknown plane, and `fill_literal_const`'s packed VALUE word for
/// one is a plausible 0 (`'x`) or all-ones (`'z`) with the mask discarded — a wrong
/// number, not a missing one, and every caller here (both are parameter binding) then
/// installed it silently. The 4-state callers of `fill_literal_const` keep the full
/// `ConstVal` and are unaffected.
pub(crate) fn fill_to_i64(kind: ast::IntLitKind, raw: &str, width: u32) -> Option<i64> {
    if literal::fill_is_unknown(raw, kind) {
        return None;
    }
    literal::fill_literal_const(raw, kind, width)
        .map(|cv| cv.bits.val.first().copied().unwrap_or(0) as i64)
}

/// If `e` (peeling `(…)`) IS an unsized fill literal, return its `(kind, raw)`.
/// Used by the parameter-init path to size a bare `'1`/`'0`/`'x`/`'z` to the
/// declared param width before const-folding.
pub(crate) fn expr_as_fill(e: &ast::Expr) -> Option<(ast::IntLitKind, &str)> {
    match &e.kind {
        ast::ExprKind::Paren { inner } => expr_as_fill(inner),
        ast::ExprKind::IntLit {
            kind,
            raw,
            origin: _,
        } if literal::is_fill_literal(raw, *kind) => Some((*kind, raw.as_str())),
        _ => None,
    }
}

/// Does `e` contain an unsized fill literal in a CONTEXT-PROPAGATING position
/// (the operands of arith/bitwise/shift/ternary/unary, or a concat/replication
/// element)? Recurses only into those node types — a fill buried in a select
/// index or call arg is not width-propagated by the binary/concat lowering
/// (those self-determined contexts are handled at their own sites). Bounded by
/// the parser's expr depth cap, so this stays near-linear over a design.
pub(crate) fn expr_contains_fill(e: &ast::Expr) -> bool {
    use ast::ExprKind::*;
    if fill_literal_ast(e).is_some() {
        return true;
    }
    match &e.kind {
        Paren { inner } => expr_contains_fill(inner),
        Unary { operand, .. } => expr_contains_fill(operand),
        Binary { lhs, rhs, .. } => expr_contains_fill(lhs) || expr_contains_fill(rhs),
        Ternary {
            cond,
            then_e,
            else_e,
        } => expr_contains_fill(cond) || expr_contains_fill(then_e) || expr_contains_fill(else_e),
        Concat { parts } => parts.iter().any(expr_contains_fill),
        Replicate { count, value } => {
            expr_contains_fill(count) || value.iter().any(expr_contains_fill)
        }
        // §4.5.353: `lower_expr` lowers `MinTypMax` as a TRANSPARENT pass-through
        // (`lower_expr(typ)`), so the assignment context does reach the chosen branch —
        // but this walk did not look inside, and the walk is what gates the whole
        // context lowering. `wire [7:0] a = (1:'1:2);` therefore kept a 1-bit fill at
        // EVERY assignment site, old and new alike, against both oracles' 11111111.
        // The arm mirrors the lowering's choice exactly: only the `typ` branch is
        // lowered, so only the `typ` branch can carry a fill that matters.
        MinTypMax { typ, .. } => expr_contains_fill(typ),
        _ => false,
    }
}

/// Is `e` a node type whose lowering propagates a context width to its operands
/// (so a contained fill must be sized contextually)? Used to gate the width-aware
/// path in `lower_expr` cheaply — a non-context node skips the fill scan.
pub(crate) fn is_ctx_node(e: &ast::Expr) -> bool {
    matches!(
        e.kind,
        ast::ExprKind::Binary { .. }
            | ast::ExprKind::Unary { .. }
            | ast::ExprKind::Ternary { .. }
            | ast::ExprKind::Concat { .. }
            | ast::ExprKind::Replicate { .. }
            | ast::ExprKind::Paren { .. }
    )
}

/// A parameter value too wide for the i64 constant domain, as a full `ConstVal`.
///
/// `Some` only when the DECLARED width exceeds 64 and the initializer is a literal
/// that `fold_init` can size exactly. Everything else — a wide expression, an
/// unsized name — stays `None` so the caller's ordinary fold (and its loud reject)
/// still runs. Callers must reach it only AFTER the numeric fold has declined: the
/// boundary is the VALUE, not the declared width, so `logic [255:0] K = 256'h1` keeps
/// its integer identity and stays usable as a width or a bound.
pub(crate) fn wide_param_const(e: &ast::Expr, width: u32, signed: bool) -> Option<ir::ConstVal> {
    if width <= 64 {
        return None;
    }
    Some(ir::ConstVal {
        width,
        // ⚠️ This was hard-coded `false` with the note "a wide packed parameter has no
        // sign in this domain, and claiming one would flip a comparison". Measurement
        // says the opposite: `localparam signed [127:0] K = 128'sh8000…0001` compared
        // POSITIVE and `K >>> 4` shifted in zeros, where iverilog says NEG and sign-
        // extends. The declaration is where the sign lives, so it is carried.
        signed,
        repr: ir::ConstRepr::Numeric,
        bits: fold_init(e, width)?,
    })
}

impl Elaborator<'_> {
    /// [`wide_param_const`] with NAMES resolved — a wide declaration may be written in
    /// terms of another wide parameter (`localparam [127:0] MASK = ~POLY;`), which the
    /// free function cannot see.
    ///
    /// ⚠️ Only `wide_param_bits` is consulted, and deliberately: it is the one table
    /// that carries bits AND width AND sign, so a name found there needs no width
    /// guess. A narrow parameter declines — fail-closed, and the caller's loud reject
    /// is what it was. The key derivation is `walk_scopes_key` over the SAME combined
    /// binding set `lower_expr` uses, so innermost-wins is one spelling; a second scope
    /// walk here is precisely the §4.5.218 shape (an order-dependent decision that
    /// silently deleted a generate body).
    pub(crate) fn wide_param_const_in_scope(
        &self,
        e: &ast::Expr,
        width: u32,
        signed: bool,
    ) -> Option<ir::ConstVal> {
        if width <= 64 {
            return None;
        }
        // The NAME resolver. It used to consult `wide_param_bits` alone, which made
        // the fold's reach depend on how wide the OTHER operand's declaration was:
        // `A ^ 128'h1` folded and `A ^ B` did not, for the same value, because a
        // narrow name is in no wide table. `wide_name_bits` adds the declared-width
        // narrow case — see its doc for why `param_range`, not `param_meta`, is the
        // width source, and why a multi-segment path still declines there.
        let resolve =
            |n: &ast::Expr, _is_count: bool| -> Option<WideBits> { self.param_leaf_bits(n) };
        // The same extension rule `param_bits_at_declared` states: a fold at the
        // expression's SELF width may only be widened to the declaration when the top
        // node is self-determined. Without it `localparam logic [127:0] Q = B << 4;`
        // over an 8-bit `B` shifted inside 8 bits and then extended, losing the bits
        // both oracles keep. (Unreachable today for `<<` — the i64 walk answers that
        // one first — but the rule belongs beside the resize, not in the caller's
        // ordering.)
        // ⚠️ Backstop only since the declared width became a fold CONTEXT (§2 row 21):
        // a context-determined top now computes at `width`, so this fires for the node
        // kinds the threading does not reach, where refusing is still right.
        if !wide_top_is_self_determined(e) {
            if let Some((_, w, _)) = fold_bits_at(e, width, &|n, _| self.param_leaf_bits(n)) {
                if w < width {
                    return None;
                }
            }
        }
        // A unary plus extends its operand by the operand's sign. That of a constant whose
        // type is a guess is none to go by: its number stands, as before.
        let mut under = Self::peel_parens(e);
        while let ast::ExprKind::Unary {
            op: ast::UnOp::Plus,
            operand,
        } = &under.kind
        {
            under = Self::peel_parens(operand);
            if self.ast_reads_guessed_param(under)
                && fold_bits_at(under, width, &resolve)?.1 < width
            {
                return None;
            }
        }
        // ⚠️⚠️ PEEL PARENS BEFORE DECIDING THE ROUTE. This arm exists so a fill literal
        // reaches `fold_init`, the only place that knows the context width one needs —
        // but it matched `Paren` at the TOP, so `(8'hFF + 8'hFF)` went there too and was
        // folded at ctx 0 and resized, which is precisely the operation §2 row 21
        // removed everywhere else. Pre-slice the backstop above declined that cell and
        // the i64 walk answered it correctly; threading `ctx` into the backstop made it
        // return `w == width`, so the decline stopped firing and the stale narrow route
        // won. Both review lenses measured it independently: one pair of parentheses,
        // two lines apart from its own twin, turned `…01fe` into `…00fe` at exit 0, and
        // turned the slice's own headline cell `~32'd0` into a WORSE wrong value.
        // 154 cells.
        let peeled = Self::peel_parens(e);
        let (b, w, sg) = match &peeled.kind {
            ast::ExprKind::IntLit { .. } => return wide_param_const(peeled, width, signed),
            _ => fold_bits_at(peeled, width, &resolve)?,
        };
        Some(ir::ConstVal {
            width,
            signed,
            repr: ir::ConstRepr::Numeric,
            bits: crate::const_wide::extend_bits(&b, w, width, sg),
        })
    }
}

// ── ㊁ inline-function context-width frame-routing detection (pure AST) ───────
//
// A STATIC simple-body function is INLINED (fold-by-substitution). The inline path
// lowers each assignment RHS at its SELF width, then resizes to the target — so a
// WIDENING context-sensitive op (`f = s + u` into a wider `f`, `f = c << 4`, …)
// loses the §11.6 context-width extension of its operands and is silently wrong
// (the frame/module net-assignment path evaluates at the context width correctly).
// `body_needs_context_width` detects this so `build_frame_set` routes such a function
// to the (correct) frame path. CONSERVATIVE: an unfoldable width routes to frame
// (safe — the frame path is always correct; over-routing only changes a golden).

/// Fold a pure DECIMAL integer literal (a range bound / replication count) to i64;
/// `None` for a sized/based literal or any non-literal (a param/expr) ⇒ unknown.
pub(crate) fn ast_decimal_lit_i64(e: &ast::Expr) -> Option<i64> {
    match &e.kind {
        ast::ExprKind::Paren { inner } => ast_decimal_lit_i64(inner),
        ast::ExprKind::IntLit {
            kind: ast::IntLitKind::Decimal,
            raw,
            origin: _,
        } => ast::value_rules::decimal_i64(raw.trim()),
        _ => None,
    }
}

impl Elaborator<'_> {
    /// Self-determined signedness of a CONSTANT expression at the AST level
    /// (§5.4.1/§11.8.1) — the const-param analogue of the IR-level
    /// [`Self::expr_self_signed`], for a param initializer that has not been
    /// lowered. A signed operand chain keeps an untyped param signed (IEEE
    /// §6.20.2): `localparam D = 7; localparam C = D;` and `E = 3 + 4` are signed
    /// (like their operands), so a comparison against a negative value is signed.
    /// An in-scope param reference inherits its recorded signedness; anything
    /// unmodeled is conservatively unsigned.
    pub(crate) fn const_expr_signed(&self, e: &ast::Expr) -> bool {
        match &e.kind {
            ast::ExprKind::Paren { inner } => self.const_expr_signed(inner),
            ast::ExprKind::IntLit {
                kind,
                raw,
                origin: _,
            } => literal::int_literal_shape(raw, *kind).is_some_and(|(_, s)| s),
            // Resolve with the OUTWARD scope walk (`name_meta`), not the current scope's
            // key alone (`self.lex.at_cur(..)`, once `fq`, deleted at §5.2 Q-DECLKEY
            // DK1-3) — the same resolver the env twin `const_signed_env`
            // (`const_fn_width.rs`) already uses. That key names only the CURRENT
            // prefix, so inside a generate block a
            // genvar or an outer-scope signed param (both bound under the enclosing
            // prefix) missed the lookup and this arm answered UNSIGNED, making
            // `generate for (g…) localparam L = g - 20;` fold 4294967276 and
            // `generate if (1) localparam K = S8 >>> 1;` fold 255.
            ast::ExprKind::Ident(pth) if pth.segments.len() == 1 => self
                .name_meta(&crate::lexscope::Use::of(&pth.segments[0]))
                .is_some_and(|(_, s)| s),
            // a `pkg::X` reference inherits the package constant's signedness.
            ast::ExprKind::PkgScoped { pkg, name } => self
                .nr
                .pkg_get(&self.pkg_const_meta, &pkg.name, &name.name)
                .is_some_and(|&(_, s)| s),
            // context-determined unary +/-/~ follow the operand's sign.
            ast::ExprKind::Unary {
                op: ast::UnOp::Plus | ast::UnOp::Minus | ast::UnOp::BitNot,
                operand,
            } => self.const_expr_signed(operand),
            ast::ExprKind::Binary { op, lhs, rhs } => match op {
                ast::BinOp::Add
                | ast::BinOp::Sub
                | ast::BinOp::Mul
                | ast::BinOp::Div
                | ast::BinOp::Mod
                | ast::BinOp::BitAnd
                | ast::BinOp::BitOr
                | ast::BinOp::BitXor
                | ast::BinOp::BitXnor => self.const_expr_signed(lhs) && self.const_expr_signed(rhs),
                // power & shifts: sign follows the LEFT (base) operand only.
                ast::BinOp::Pow
                | ast::BinOp::Shl
                | ast::BinOp::Shr
                | ast::BinOp::AShl
                | ast::BinOp::AShr => self.const_expr_signed(lhs),
                _ => false, // comparisons / equality / logical: 1-bit unsigned
            },
            ast::ExprKind::Ternary { then_e, else_e, .. } => {
                self.const_expr_signed(then_e) && self.const_expr_signed(else_e)
            }
            // A cast carries the CASTING TYPE's signedness (§6.24). This arm must
            // exist for every cast form `const_eval_cast` can fold, or an untyped
            // `localparam P = int'(-300)` binds the folded −300 as UNSIGNED and
            // materializes 4294966996 — the fold made it reachable, so the two must
            // stay in step. `Named` is not folded there, so it stays unsigned here.
            // A constant-function call carries its DECLARED RETURN type's sign
            // (§13.4.1). Without this arm a `function int f(); f = -56;` bound its
            // folded −56 as UNSIGNED and materialized 4294967240 — the same
            // three-predicates-must-agree trap the `Cast` arm below closed, reached
            // once width-aware evaluation made a negative return value possible.
            ast::ExprKind::Call { name, .. } => self
                .const_fn_def(name)
                .and_then(|(f, p)| self.const_fn_ret_wsign_in(f, p.as_deref()))
                .is_some_and(|(_, s)| s),
            ast::ExprKind::Cast { target, expr } => match target {
                ast::CastTarget::Prim(p) => cast_prim_wsign(*p).is_some_and(|(_, s, _)| s),
                ast::CastTarget::Signing { signed } => *signed,
                // §3 ⑤ⓕ: the per-instance twin. An unresolvable `T$s` declines to
                // UNSIGNED — the same answer the catch-all below gives an unmodeled
                // form, and the same answer this domain gave before the carrier.
                ast::CastTarget::SigningParam { shape_param } => {
                    self.cast_shape_signed(shape_param).unwrap_or(false)
                }
                // `N'(e)` INHERITS the operand's signedness — and so does the
                // `RPS'(e)` spelling of the same cast (see `cast_size_bits`); a
                // `Named` that is NOT a constant is a type cast and stays unsigned.
                ast::CastTarget::Size(_) => self.const_expr_signed(expr),
                ast::CastTarget::Named(_) => {
                    self.cast_size_bits(target).is_some() && self.const_expr_signed(expr)
                }
            },
            // An integer-returning system function is a 32-bit SIGNED int — `$clog2`
            // (IEEE §20.8.1), `$bits` (§20.6.2), `$rtoi` (§20.4) and the dimension
            // query family (§20.7). This is the same answer `const_signed_env`
            // (`const_fn_width.rs:354`) has given the OVERRIDE lane all along, so
            // `sub #(.P($clog2(300) - 20))` bound −11 while the untyped-param tail at
            // `params.rs:777` bound the same fold as UNSIGNED and materialized
            // 4294967285 (proof: `localparam A = $clog2(300); localparam B = A - 20;`
            // already printed −11 — the STORED meta for `A` is `(32, signed)` via
            // `params.rs:709`; only this walk was blind).
            //
            // ⚠️ NAMED lists, never a blanket `SysCall { .. } => true` (the spelling at
            // `const_fn_width.rs:257`/`:354`): `$unsigned` must stay UNSIGNED, and
            // `$itor` / `$realtobits` / `$sformatf` are not in this domain at all.
            // BOTH lists are required: `ast::sysfn::folds_integer` is `$clog2 | $bits | $rtoi`,
            // but `const_eval_in_scope` also folds the dim-query family
            // (`const_fn.rs:393`), so `$size(W8) - 20` reaches `params.rs:777` with a
            // value and would keep the wrong sign without `is_array_query_function`.
            ast::ExprKind::SysCall { name, .. }
                if ast::sysfn::folds_integer(&name.name)
                    || ast::sysfn::is_array_query_function(&name.name) =>
            {
                true
            }
            _ => false, // Call / select / concat / unmodeled: conservatively unsigned
        }
    }

    /// GAP-G: resolve the element-value table of a const array `base` used in a
    /// constant-context element read (`base[i]`). Handles, in local-wins order:
    /// (1) a module-local / generate-scope array by bare name (the same scope walk a
    /// bare param Ident takes); (2) a package array named by its bare name made visible
    /// via `import p::*` / `import p::ROT` — resolved through the var-alias the import
    /// machinery bound (`pkg_var_aliases`) to its origin package; (3) an explicitly
    /// package-qualified array `p::ROT`. Any other base shape (hierarchical,
    /// multi-segment, a non-captured array) → None → the read stays loud at the binding
    /// site (correct-or-loud).
    pub(crate) fn const_array_vals_of_base(&self, base: &ast::Expr) -> Option<&Vec<i64>> {
        // §3 ⑤ ⓔ: ONE resolution for the value table and its geometry twin
        // (`const_array_ref_of_base`, const_array.rs) — the three routes above, with
        // the innermost-binding shadow check on the local one (GAP-G's recorded root).
        let r = self.const_array_ref_of_base(base)?;
        self.const_array_vals_of_ref(&r)
    }

    /// `Expr::Const` → its u64 value (None for non-const / X-bearing) — used to
    /// turn a static part-select's `(offset, width)` ExprId edges into a bit
    /// interval for the multi-driver scan.
    pub(crate) fn const_expr_u64(&self, eid: u32) -> Option<u64> {
        match self.exprs.get(eid as usize)? {
            ir::Expr::Const { val } => {
                let c = self.consts.get(*val as usize)?;
                if c.bits.unk.iter().any(|&u| u != 0) {
                    return None;
                }
                Some(c.bits.val.first().copied().unwrap_or(0))
            }
            // A static part-select's width edge is the unfolded `(msb - lsb) + 1`
            // tree (`width_from_msb_lsb_checked`); fold the two arithmetic ops.
            ir::Expr::Binary {
                op: ir::BinOp::Add,
                lhs,
                rhs,
            } => Some(
                self.const_expr_u64(*lhs)?
                    .wrapping_add(self.const_expr_u64(*rhs)?),
            ),
            ir::Expr::Binary {
                op: ir::BinOp::Sub,
                lhs,
                rhs,
            } => Some(
                self.const_expr_u64(*lhs)?
                    .wrapping_sub(self.const_expr_u64(*rhs)?),
            ),
            _ => None,
        }
    }

    // ── PASS 1b: body NetVarDecl → nets ────────────────────────────
    /// GAP-G: for each DESUGARED array parameter name in `d`, capture its
    /// const-folded element values under its fq name so `const_eval_in_scope`
    /// can fold an element read `NAME[i]` in a constant context (a generate-scope
    /// `localparam R = ROT[g]`, or a module-scope `localparam X = ROT[2]`).
    /// Restricted to a 0-based ASCENDING single-dim array (`[0:N]` / `[N]`) whose
    /// `'{…}` init is ALL foldable scalars — the only shape whose positional
    /// pattern maps element i → index i directly. Any other shape (descending /
    /// non-zero base / multi-dim / non-foldable element / count mismatch) is left
    /// absent, so its element reads stay LOUD (correct-or-loud). Idempotent:
    /// called both in the decl-order body-param walk and at net elaboration.
    /// GAP-G: the const-folded element values of ONE declarator `decl` of a
    /// const array parameter `d` (`ROT` in `localparam int ROT[0:3]='{0,1,3,5}`),
    /// each coerced to the ELEMENT type — the same shape the RUNTIME net stores
    /// each element at (and that `coerce_param_value` applies to a scalar), so a
    /// narrow element (`bit[3:0]`, `byte`, `logic signed [N]`) truncates /
    /// sign-extends its init literal instead of storing the raw i64. Without this
    /// a const read `ROT[i]` disagreed with both iverilog AND vita's own runtime
    /// read (adversarial find). `None` unless `decl` is a 0-based ascending
    /// single-dim unpacked array with an all-foldable `'{…}` init of the declared
    /// length (descending / non-zero base / multi-dim / non-foldable → None → the
    /// element read stays loud, correct-or-loud). Shared by the module-scope
    /// capture below and the package-scope capture in `elaborate_package`.
    pub(crate) fn const_array_elem_vals(
        &mut self,
        d: &ast::NetVarDecl,
        decl: &ast::DeclName,
    ) -> Option<Vec<i64>> {
        let (elem_w, elem_signed) = self.const_array_elem_geom(d);
        let init = decl.init.as_ref()?;
        // §3 ⑤ ⓒ: an instance override / a whole-array default replaces the
        // pattern's elements (already folded, in the scope that owns them).
        let src = self.array_param_vals_src(d, decl);
        let raw: Vec<i64> = match src {
            Some(v) => v,
            None => {
                let ast::ExprKind::AssignPattern(parts) = &init.kind else {
                    return None;
                };
                self.pattern_elem_vals(parts)?
            }
        };
        let zero_based_asc = decl.unpacked.len() == 1
            && match &decl.unpacked[0] {
                ast::Dim::Size(_) => true,
                ast::Dim::Range(r) => self.range_facts_if(r, |m| m == 0).is_ok_and(|f| f.lsb >= 0),
                _ => false,
            };
        if !zero_based_asc {
            return None;
        }
        let vals: Vec<i64> = raw
            .into_iter()
            .map(|v| coerce_i64_to_width(v, elem_w, elem_signed))
            .collect();
        let expected = self.const_array_elem_count(decl);
        (vals.len() as u32 == expected).then_some(vals)
    }

    /// The elements of a positional `'{…}`, each folded in the live scope.
    fn pattern_elem_vals(&self, parts: &[ast::Expr]) -> Option<Vec<i64>> {
        parts.iter().map(|p| self.const_eval_in_scope(p)).collect()
    }

    /// The ELEMENT width/signedness of an array parameter decl `d` — the flat packed
    /// width when the element is multi-dimensional packed.
    pub(crate) fn const_array_elem_geom(&mut self, d: &ast::NetVarDecl) -> (u32, bool) {
        let (base_w, _, _, elem_signed) = self.range_to_dims(
            self.shape_kind(d.dtype.net(), &d.shape_param),
            d.dtype.range.as_ref(),
            self.shape_signed(d.dtype.signed, &d.shape_param),
        );
        let elem_w = if d.dtype.packed_dims().is_empty() {
            base_w
        } else {
            hdl_ast::range_rules::dims_width_sat(
                self.packed_extents(d.dtype.range.as_ref(), d.dtype.packed_dims())
                    .iter()
                    .map(|&(_, w, _)| w),
            )
        };
        (elem_w, elem_signed)
    }

    /// The declared element COUNT of one array declarator (product of its unpacked
    /// extents).
    pub(crate) fn const_array_elem_count(&mut self, decl: &ast::DeclName) -> u32 {
        hdl_ast::range_rules::dims_width_sat(
            self.array_dim_extents(&decl.unpacked)
                .iter()
                .map(|&(_, n)| n),
        )
    }

    /// §3 ⑤ ⓒ: an instance OVERRIDE expression folded as a whole ARRAY, in the
    /// scope of the instantiation (the parent): a positional assignment pattern
    /// whose every element folds, or a constant array parameter named bare (the
    /// parent's own header/body array, an imported package array) or `pkg::`
    /// scoped. Anything else — a scalar, a non-constant element, a pattern with a
    /// struct-typed element pattern inside (the parser cannot desugar it without
    /// the target type) — is `None`; `bind_array_param` then refuses the override
    /// loudly when its target IS an array parameter.
    pub(crate) fn const_array_override_vals(&mut self, e: &ast::Expr) -> Option<Vec<i64>> {
        match &e.kind {
            ast::ExprKind::AssignPattern(parts) => self.pattern_elem_vals(parts),
            ast::ExprKind::Ident(_) | ast::ExprKind::PkgScoped { .. } => {
                self.const_array_vals_of_base(e).cloned()
            }
            _ => None,
        }
    }

    /// §3 ⑤ ⓒ: the element values that REPLACE the declared `'{…}` of a const array
    /// parameter declarator, if any: the instance override recorded for its fq name
    /// by `bind_array_param`, else — when the declared default is not a pattern but
    /// a whole-array constant (`= ibex_pkg::PmpCfgRst`, `= Rst` under `import p::*`,
    /// another header array) — that array's captured elements, resolved in THIS
    /// scope. `None` = keep the declared pattern (or stay loud on a non-pattern init
    /// that names no captured array, as before). Not coerced to the element type —
    /// the two consumers do that on their own terms.
    pub(crate) fn array_param_vals_src(
        &mut self,
        d: &ast::NetVarDecl,
        decl: &ast::DeclName,
    ) -> Option<Vec<i64>> {
        if !d.const_param {
            return None;
        }
        let key = self.lex.at_cur(&decl.name.name);
        if let Some(v) = self.array_param_overrides.get_at(&key) {
            return Some(v.clone());
        }
        let init = decl.init.as_ref()?;
        if matches!(init.kind, ast::ExprKind::AssignPattern(_)) {
            return None;
        }
        self.const_array_vals_of_base(init).cloned()
    }

    /// §3 ⑤ ⓒ: the initializer the decl-init flush must use for a const array
    /// parameter declarator — `Keep` the declared pattern; `Use` a synthesized
    /// pattern of sized literals (one per element, masked to the element width) when
    /// an override / whole-array default supplies the values; `Skip` after a loud
    /// error (an element count that does not match the declaration, or an element
    /// wider than the 64-bit lane the values travelled in — never a truncated or
    /// zero-extended reset table at exit 0).
    pub(crate) fn array_param_init_pattern(
        &mut self,
        d: &ast::NetVarDecl,
        decl: &ast::DeclName,
    ) -> ArrayParamInit {
        let name = decl.name.name.as_str();
        let Some(vals) = self.array_param_vals_src(d, decl) else {
            // A whole-array default that names a LOCAL net which is not a constant
            // array (`parameter logic [3:0] A[2] = R` with `logic [3:0] R[2]` a
            // variable) — illegal (verilator: "variable isn't const"), and the
            // runtime copy the flush would emit reads `R` before its own init
            // (`x x` at exit 0, review A F1a). A constant source that the capture
            // does not cover (a non-0-based sibling, a forward reference) keeps the
            // copy: its net is in `const_param_nets` by the time the flush runs.
            if d.const_param {
                if let Some(init) = &decl.init {
                    if let ast::ExprKind::Ident(path) = &init.kind {
                        if path.segments.len() == 1 {
                            let n = path.segments[0].name.as_str();
                            let local = self
                                .walk_key_net(&crate::lexscope::Use::of(&path.segments[0]))
                                .and_then(|k| self.symbols.get_found(&k).copied());
                            if let Some(id) = local {
                                if !self.const_param_nets.contains_key(&id) {
                                    self.error(
                                        MsgCode::ElabUnsupported,
                                        &format!(
                                            "array parameter `{name}`: the whole-array default \
                                             `{n}` is not a constant array (a variable cannot \
                                             initialise a parameter)"
                                        ),
                                    );
                                    return ArrayParamInit::Skip;
                                }
                            }
                        }
                    }
                }
            }
            return ArrayParamInit::Keep;
        };
        let expected = self.const_array_elem_count(decl);
        if vals.len() as u32 != expected {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "array parameter `{name}`: {} element value(s) for an array of {expected} \
                     element(s)",
                    vals.len()
                ),
            );
            return ArrayParamInit::Skip;
        }
        let (elem_w, _) = self.const_array_elem_geom(d);
        if elem_w > 64 {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "array parameter `{name}`: an override / whole-array default of an \
                     element type wider than 64 bits is unsupported (write the `'{{…}}` \
                     pattern in the declaration)"
                ),
            );
            return ArrayParamInit::Skip;
        }
        let span = decl.init.as_ref().map(|i| i.span).unwrap_or(decl.span);
        let mask = if elem_w == 64 {
            u64::MAX
        } else {
            (1u64 << elem_w) - 1
        };
        let parts = vals
            .iter()
            .map(|&v| ast::Expr {
                kind: ast::ExprKind::IntLit {
                    kind: ast::IntLitKind::Sized,
                    raw: format!("{elem_w}'h{:x}", (v as u64) & mask),
                    origin: LitOrigin::Elab,
                },
                span,
            })
            .collect();
        ArrayParamInit::Use(ast::Expr {
            kind: ast::ExprKind::AssignPattern(parts),
            span,
        })
    }

    pub(crate) fn capture_const_array_vals(&mut self, d: &ast::NetVarDecl) {
        if !d.const_param {
            return;
        }
        for decl in &d.names {
            if let Some(vals) = self.const_array_elem_vals(d, decl) {
                let key = self.mint_key(&Decl::of(&decl.name));
                // §3 ⑤ ⓔ: the geometry rides with the values — same key, same
                // shape rule, recorded by the same `if`, so neither map has an
                // entry the other lacks.
                let meta = self.const_array_elem_meta(d, decl);
                self.array_const_meta.insert_new(key.clone(), meta);
                self.array_const_vals.insert_new(key, vals);
            }
        }
    }

    /// Read back a const width edge this elaboration pushed. A constant `[msb:lsb]`
    /// part-select width is the tree `Add(Sub(msb,lsb), 1)` (see
    /// [`Self::width_from_msb_lsb_checked`]), NOT a bare `Const`, so this MUST fold
    /// `Add`/`Sub` recursively — exactly mirroring the engine's
    /// `sim_engine::width::const_u32_of_expr`. (Folding only `Const` here sized a
    /// part-select capture temp at width 1, silently dropping all but the LSB of an
    /// intra-assignment `a[msb:lsb] = / <= [@ev/#d] rhs` — review finding, also
    /// affected the blocking twins.)
    /// True iff `eid` is a lowered `Const` that is SIGNED and negative at its own
    /// declared width (its MSB set, no x/z). Reads the const's own sign flag, so an
    /// unsigned pattern with the top bit set is not negative here.
    pub(crate) fn lowered_const_is_negative(&self, eid: u32) -> bool {
        let Some(ir::Expr::Const { val }) = self.exprs.get(eid as usize) else {
            return false;
        };
        let Some(c) = self.consts.get(*val as usize) else {
            return false;
        };
        if !c.signed || c.width == 0 || c.bits.unk.iter().any(|&u| u != 0) {
            return false;
        }
        let msb = c.width - 1;
        c.bits
            .val
            .get((msb / 64) as usize)
            .is_some_and(|w| (w >> (msb % 64)) & 1 == 1)
    }

    pub(crate) fn const_of_expr_u32(&self, eid: u32) -> Option<u32> {
        match self.exprs.get(eid as usize)? {
            ir::Expr::Const { val } => {
                let c = self.consts.get(*val as usize)?;
                if c.bits.unk.iter().any(|&u| u != 0) {
                    return None;
                }
                u32::try_from(c.bits.val.first().copied().unwrap_or(0)).ok()
            }
            // OUTER `(msb - lsb) + 1`.
            ir::Expr::Binary {
                op: ir::BinOp::Add,
                lhs,
                rhs,
            } => Some(
                self.const_of_expr_u32(*lhs)?
                    .saturating_add(self.const_of_expr_u32(*rhs)?),
            ),
            // INNER `msb - lsb`.
            ir::Expr::Binary {
                op: ir::BinOp::Sub,
                lhs,
                rhs,
            } => Some(
                self.const_of_expr_u32(*lhs)?
                    .saturating_sub(self.const_of_expr_u32(*rhs)?),
            ),
            _ => None,
        }
    }

    /// Resolve declared range → (width, msb, lsb, signed). `Integer` is a fixed
    /// 32-bit signed type regardless of any range.
    ///
    /// Width arithmetic is overflow-guarded: `abs_diff(..) + 1` is computed in
    /// `u64` and rejected above [`MAX_NET_WIDTH`] with `ElabUnsupported` (the net
    /// is then clamped to width 1 so the arena stays valid). A `[N:0]` with
    /// `N = u32::MAX` no longer panics. (COVERAGE verdict HIGH.)
    /// P0-NCW: a declared range bound that fails to const-fold AND references a
    /// net/variable or a hierarchical name is NOT a constant expression — iverilog
    /// rejects it ("not allowed in a constant expression"). Emit a loud E3009
    /// instead of the OLD silent width-1 (the bound clamped to 0). The caller then
    /// proceeds with a degenerate extent, but the run is already loud (exit 1).
    /// §2 🆕 L ⓦ: a function CALL that did not fold is loud too — `logic
    /// [nosuch(2)-1:0]` and `[dbl(W)-1:0]` with `dbl` outside the interpreter's
    /// subset were a silent 1-bit net where both oracles reject the declaration.
    ///
    /// §5.2 Q-XFALLBACK: a bound that DID fold is refused when its own width-aware walk
    /// proves it `x` (a divisor or a `**` base that is 0 at the bound's width) under the
    /// certificate — the value came from the width-unlimited fallback, and an x bound is
    /// illegal (IEEE 1800-2017 §6.9.1 packed, §7.4.2 unpacked). The sink keeps the value as
    /// post-error recovery.
    pub(crate) fn check_const_range_bound(&mut self, e: &ast::Expr, folded: Option<i64>) {
        if folded.is_some() {
            // ⚠️ Its OWN dedup set: the `None` path below marks a span in
            // `reported_bad_bounds` even when it prints nothing (the documented 1-bit
            // default), so an instance whose bound folded to nothing silenced a later
            // instance's `x` bound of the same declaration (lens F1, dd1).
            if self.reported_x_bounds.contains(&(e.span.lo, e.span.hi)) {
                return;
            }
            if let Some(r) = self.bound_x_reason(e) {
                self.reported_x_bounds.insert((e.span.lo, e.span.hi));
                self.error_at(
                    MsgCode::ElabUnsupported,
                    e.span,
                    &format!(
                        "this range bound is `x`: {r}, and a range bound shall not contain x or z \
                         (IEEE 1800-2017 §6.9.1, §7.4.2)"
                    ),
                );
            }
            return;
        }
        // ⚠️ A declaration's range is folded MORE THAN ONCE — the net-creation walk and
        // the width query each ask — so one bad bound printed the same line twice, and
        // an author with two of them could not tell four messages from two. The span is
        // the identity of the bound, so dedup on it.
        if !self.reported_bad_bounds.insert((e.span.lo, e.span.hi)) {
            return;
        }
        // r19: a REAL parameter has no i64 value and is deliberately kept out of
        // `params`, so a bound reading one folds to None. `nonconst_bound_reason`
        // does not descend into system-call args (a false-loud guard for `$bits`),
        // so `$clog2(R)` produced NO diagnostic and `clamp_bound_u32(None)` silently
        // gave a 1-bit width. Converting the param at the const-eval leaf instead
        // was worse: it destroyed the real value before the enclosing expression
        // chose its context, so `if (R > 2)` with R=2.4 took the wrong generate
        // branch and `R == 2` folded TRUE. Loud here, converted nowhere.
        if self.count_reads_real_param(e) {
            self.error_at(
                MsgCode::ElabUnsupported,
                e.span,
                "a real parameter is not an integral constant and cannot be used in a \
                 width / range bound (assign it to an integer localparam first)",
            );
            return;
        }
        // A >64-bit parameter is deliberately kept out of `params` too (see
        // `wide_param_bits`), so a bound reading one also folds to None — but calling
        // it "undefined" sends the user looking for a typo in a name that is right
        // there. Say what it actually is.
        if let Some(n) = self.wide_param_name_in(e) {
            self.error_at(
                MsgCode::ElabUnsupported,
                e.span,
                &format!(
                    "`{n}` is wider than 64 bits, so it has no integral constant value \
                     for a width / range bound (select the bits you need, or declare a \
                     narrower localparam)"
                ),
            );
            return;
        }
        if let Some(reason) = self.nonconst_bound_reason(e) {
            self.error_at(
                MsgCode::ElabUnsupported,
                e.span,
                &format!("{reason} is not allowed in a constant range bound"),
            );
            return;
        }
        // §11.5.1: an indexed part-select of width 0 or less has no value, so both
        // constant folds decline it — and with every name in it a constant, nothing above
        // spoke: `logic [P[0 +: N]:0] x;` with `N = 0` declared a SILENT one-bit net
        // where all three oracles refuse the declaration. Named with the indexed-width
        // funnel's own text, at the width (§4.5.601 refuses the same select in a runtime
        // expression).
        if let Some((span, text)) = self.nonpositive_indexed_width_in(e) {
            self.error_at(MsgCode::ElabUnsupported, span, &text);
            return;
        }
        if Self::ast_contains_call(e) {
            self.error_at(
                MsgCode::ElabUnsupported,
                e.span,
                "a function call that does not fold to a constant is not allowed in a \
                 constant range bound (the function is undefined, or its body is outside \
                 the constant-function subset)",
            );
        }
    }

    /// The first name in `e` bound to a >64-bit parameter, if any.
    ///
    /// Walks [`Self::const_fold_children`] — the const domain's own traversal —
    /// rather than `collect_bare_idents`. ⚠️ That collector is deliberately
    /// SELECT-BLIND because the implicit-net pass shares it, where a missed arm
    /// costs a loud E3010 and an added one could conjure a silent implicit net;
    /// widening it for a diagnostic would trade a rung on an unrelated path. The
    /// cost of the blindness was here: `localparam [127:0] K = …; logic [K[7:0]-1:0] v;`
    /// never saw `K` through the select, so the message fell through to
    /// `nonconst_bound_reason` and said *"undefined name `K`"* about a name declared
    /// two lines up — while the message four lines above tells the user to "select
    /// the bits you need", which is precisely what they did.
    pub(crate) fn wide_param_name_in_pub(&self, e: &ast::Expr) -> Option<String> {
        self.wide_param_name_in(e)
    }

    fn wide_param_name_in(&self, e: &ast::Expr) -> Option<String> {
        if let ast::ExprKind::Ident(p) = &e.kind {
            if let [seg] = p.segments.as_slice() {
                if self.walk_key_wide(&crate::lexscope::Use::of(seg)).is_some() {
                    return Some(seg.name.clone());
                }
            }
        }
        Self::const_fold_children(e)
            .into_iter()
            .find_map(|c| self.wide_param_name_in(c))
    }

    /// First sub-expression that makes a range bound non-constant: a reference to a
    /// net/variable (single-segment name that is a net, not a param/genvar), or any
    /// hierarchical (multi-segment) name. Mirrors iverilog's constant-expression
    /// rule. Returns a human message fragment, or None when nothing runtime/
    /// hierarchical is present (const-but-unfoldable — left as-is). System/user
    /// function CALLS are NOT descended into: `$bits(net)` is a legal constant and
    /// a constant function `f(x)` is accepted by iverilog, so flagging their args
    /// would be a false-loud.
    pub(crate) fn nonconst_bound_reason(&self, e: &ast::Expr) -> Option<String> {
        use ast::ExprKind as K;
        let r = |s: &Self, x: &ast::Expr| s.nonconst_bound_reason(x);
        match &e.kind {
            K::Ident(path) => {
                if path.segments.len() > 1 {
                    let joined = path
                        .segments
                        .iter()
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(".");
                    return Some(format!("a hierarchical reference (`{joined}`)"));
                }
                let name = &path.segments[0].name;
                if self
                    .lookup_scoped(&crate::lexscope::Use::of(&path.segments[0]))
                    .is_none()
                {
                    if self
                        .lookup_net_scoped(&crate::lexscope::Use::of(&path.segments[0]))
                        .is_some()
                    {
                        return Some(format!("a reference to net/variable `{name}`"));
                    }
                    // Neither a param/genvar NOR a net — an undefined name, or a
                    // wildcard-AMBIGUOUS one (IEEE §26.8 unbinds it). This fn is
                    // only reached when the bound did NOT fold, so a resolvable
                    // param/genvar never lands here; an unresolved bare name is
                    // genuinely undefined → loud, NOT a silent width-1 (`[UNDEF-1:0]`
                    // used to clamp to 1 bit with no error). The expression path
                    // already errors on the same name (E3010), so this restores
                    // parity for the range/width context.
                    return Some(format!("undefined name `{name}`"));
                }
                None
            }
            // A reduction the fold declined. Its operand is walked first (a net or an
            // undefined name inside is the better message). Otherwise, the one way a
            // reduction of constants fails to fold is an operand whose WIDTH the wide
            // domain cannot vouch for — a parameter sized from its value rather than
            // from a range, type or sized literal — and `&W` / `^W` / `~&W` genuinely
            // depend on that width. Left in the const-but-unfoldable catch-all this
            // was a silent 1-bit bound. An operand with x/z bits has a known width and
            // is deliberately not named: iverilog sizes such a bound from the value
            // bits and verilator rejects it, and vita follows the former for every
            // other x-bearing bound (`wire [1'bx+2:0]`), so this stays in step.
            K::Unary {
                op:
                    ast::UnOp::RedAnd
                    | ast::UnOp::RedOr
                    | ast::UnOp::RedXor
                    | ast::UnOp::RedNand
                    | ast::UnOp::RedNor
                    | ast::UnOp::RedXnor,
                operand,
            } => {
                if let Some(reason) = r(self, operand) {
                    return Some(reason);
                }
                if self.wide_selfdet_width(operand).is_none() {
                    return Some(REDUCTION_WIDTH_UNDECLARED.to_string());
                }
                None
            }
            K::Unary { operand, .. } => r(self, operand),
            K::Binary { lhs, rhs, .. } => r(self, lhs).or_else(|| r(self, rhs)),
            K::Ternary {
                cond,
                then_e,
                else_e,
            } => r(self, cond)
                .or_else(|| r(self, then_e))
                .or_else(|| r(self, else_e)),
            K::Paren { inner } => r(self, inner),
            K::BitSelect { base, index } => r(self, base).or_else(|| r(self, index)),
            K::PartSelect { base, msb, lsb } => r(self, base)
                .or_else(|| r(self, msb))
                .or_else(|| r(self, lsb)),
            K::IndexedPart {
                base,
                offset,
                width,
                ..
            } => r(self, base)
                .or_else(|| r(self, offset))
                .or_else(|| r(self, width)),
            K::Concat { parts } => parts.iter().find_map(|p| r(self, p)),
            K::Replicate { count, value } => {
                r(self, count).or_else(|| value.iter().find_map(|p| r(self, p)))
            }
            K::MinTypMax { min, typ, max } => r(self, min)
                .or_else(|| r(self, typ))
                .or_else(|| r(self, max)),
            // A2b-prereq: `pkg::name` naming a package VARIABLE is a net
            // reference — not a constant (adversarial diff F1: it used to fall
            // into the const-but-unfoldable catch-all and clamp to a SILENT
            // width-1). A `pkg::name` naming a package CONSTANT never reaches
            // this fn (the bound folds); an UNKNOWN `pkg::name` keeps the
            // pre-existing silent-unfoldable behavior (unchanged from before
            // packages had variables at all).
            K::PkgScoped { pkg, name } => {
                if self
                    .nr
                    .pkg_get(&self.pkg_vars, &pkg.name, &name.name)
                    .is_some()
                {
                    return Some(format!(
                        "a reference to package variable `{}::{}`",
                        pkg.name, name.name
                    ));
                }
                // §3 ⑨: a STRING or REAL package parameter. This is the hole the comment
                // above predicted — "an UNKNOWN `pkg::name` keeps the pre-existing
                // silent-unfoldable behavior" — and routing those two domains out of
                // `pkg_consts` walked straight into it: `logic [P::S-1:0] v;` with
                // `parameter S = "RED"` silently clamped to ONE BIT at exit 0 where both
                // oracles give 5391684. The MODULE-scope twin is loud for the same text,
                // so this is branch parity, not a new rule — a string in an integral
                // context is one recorded gap for both scopes, and it stays loud in both.
                // A `real` param with a wholly integral initializer is also in
                // `pkg_consts`, so its bound folds and never reaches here.
                // ⚠️ NOUN PHRASES, like the sibling arms: the caller appends "… is not
                // allowed in a constant range bound", so a sentence here reads as two
                // clauses jammed together ("has no integral value is not allowed in …").
                if self
                    .nr
                    .pkg_get(&self.pkg_str_raw, &pkg.name, &name.name)
                    .is_some()
                {
                    return Some(format!(
                        "a string package parameter (`{}::{}`)",
                        pkg.name, name.name
                    ));
                }
                if self
                    .nr
                    .pkg_get(&self.pkg_real_val, &pkg.name, &name.name)
                    .is_some()
                {
                    return Some(format!(
                        "a real package parameter (`{}::{}`)",
                        pkg.name, name.name
                    ));
                }
                None
            }
            // A SYSTEM CALL that did not fold. Reaching here means the bound was not
            // constant, so this is the last chance to say why — and the catch-all below
            // used to swallow it into a SILENT width-1 net. `wire [$bits(X)-1:0] c;`
            // declared a ONE-BIT net whenever the `$bits` argument was a shape the
            // constant domain could not see, truncating an 8-bit assignment to 1 at
            // exit 0 in every backend, and doing it across a module boundary when the
            // bound was on a port. It did that even for `$bits(<undeclared name>)`.
            // The width-folding half of this is fixed (`bits_of_selfdet`), but a bound
            // must not degrade silently for the shapes that remain, so name the call.
            K::SysCall { name, .. } => {
                Some(format!("a `{}` that is not a constant here", name.name))
            }
            // A CAST is the same hole one node over, and the same detector found it:
            // `logic [int'(NOPE)-1:0] v;` declared a SILENT one-bit net at exit 0
            // while the bare `[NOPE-1:0]` twin was loud about that very name. Descend
            // first, so the reason names what is actually wrong; then name the cast
            // itself, because reaching this fn at all means the bound did not fold and
            // a bound that does not fold must never degrade quietly. (A cast the const
            // domain CAN fold — `int'(f(3))` through the const-function interpreter,
            // or `int'(R)` through the real domain — returns before this fn is called,
            // so naming it here cannot false-loud a bound that has a value.)
            K::Cast { expr, .. } => {
                r(self, expr).or_else(|| Some("a cast that is not a constant here".to_string()))
            }
            // An assignment pattern has a value only where the context gives it a type (IEEE
            // 1800-2017 §10.9), and a bound gives none. `{}` is read as the empty one:
            // `logic [{}:0] v;` was a silent one-bit net and `int a [{}];` had 32 elements.
            K::AssignPattern(_) | K::AssignPatternKeyed(_) => {
                Some("an assignment pattern or an empty `{}`".to_string())
            }
            // literals · Call · New · Dollar · Error: no bare net/hier
            // ref of their own (function calls are not descended — see doc).
            _ => None,
        }
    }

    /// The SCOPE-RESOLVED half of a structural (continuous-assign / net-declaration
    /// / gate-primitive) delay value. `const_delay_ticks` — the shared, scope-free
    /// spelling — is asked FIRST by every caller, so this only ever adds answers
    /// where that returned `None`; nothing it already folded changes.
    ///
    /// It had to exist, because the caller consumes `None` as a SILENT default: a
    /// delay that does not fold becomes NO delay. Measured against both oracles,
    /// `parameter D = 7; assign #(D) y = a;` propagated at t=1 instead of t=8, at
    /// exit 0 with no diagnostic — and `#(2+3)`, `#($clog2(32))`, `#(5ns)` and
    /// `#(RD)` for a `parameter real RD` were the same silence, because the
    /// scope-free fold is literal-only (`IntLit` / `(…)` / unary ±, then `_ => None`).
    ///
    /// Three lanes:
    ///
    ///   * A TIME LITERAL is scaled to global ticks HERE. `const_eval_in_scope`'s
    ///     `TimeLit` arm answers in MODULE units and declines when the literal is
    ///     not a whole multiple of the unit — and `#(5ns)` inside a `10ns/1ns`
    ///     module is half a unit, so that decline became the silent no-delay this
    ///     fn exists to remove (both oracles: 5 ns). The whole-multiple cells are
    ///     unchanged: that arm's answer × `cur_time_mult` IS this product.
    ///   * REAL when the expression mentions a real — asked with the SHADOW-CORRECT
    ///     resolver, and BEFORE the integer domain, but FALLING BACK to it rather
    ///     than returning (see the two ⚠️ notes in the body).
    ///     ⚠️⚠️ The reverse order is a measured silent-wrong and `param_real_value`
    ///     already records why: an exactly-integral `parameter real R = 11` keeps an
    ///     i64 TWIN in `params`, so the integer walk finds it and `#(R/2)` folds
    ///     INTEGER division — 5 where both oracles, and vita's own procedural
    ///     `#(R/2)`, say 5.5 ⇒ 6 ticks. A delay is a MAGNITUDE, so it needs
    ///     `param_real_value`'s order, not the one `const_truth_in_scope` can afford
    ///     (a truth test cannot see a truncation).
    ///   * INTEGER otherwise, through `const_unsigned_selfdet`. A delay value is a
    ///     SELF-DETERMINED position read as UNSIGNED — both oracles delay 0 for
    ///     `#(4'd15 + 4'd1)` (the 4-bit sum wraps) and 255 for a
    ///     `parameter signed [7:0] D = -8'sd1`. Folding it width-unlimited would
    ///     answer 16 and 4294967295, so this shares `$clog2`'s helper rather than
    ///     the plain `const_eval_in_scope`. A wholly integral `#(D/2)` therefore
    ///     keeps integer division (5 units for `D = 11`, both oracles).
    ///
    /// ⚠️ `lower_delay` (the procedural `#delay`) asks this too, but ONLY through
    /// `expr_has_time_lit` — see the §2 ⓓ block there. Every delay WITHOUT a time
    /// literal keeps the old path exactly, which is what leaves `#(ZERO_PARAM)` in
    /// `Active` (with the engine's runtime `ticks == 0` nudge) rather than moving it
    /// to `Inactive`: a scheduling change with no defect behind it. That gate is the
    /// shared-machinery opt-in from ENGINEERING_RULES.
    pub(crate) fn delay_ticks_in_scope(&self, e: &ast::Expr) -> Option<u32> {
        let mult = self.cur_time_mult;
        let pmult = self.cur_prec_mult;
        // min:typ:max picks typ — the same branch `const_delay_ticks` took before
        // handing the rest of the expression to its literal-only fold.
        let pick = match &e.kind {
            ast::ExprKind::MinTypMax { typ, .. } => typ.as_ref(),
            _ => e,
        };
        // Saturate, never wrap: the integer branch of `const_delay_ticks` records
        // why (a wrapped delay is a silent EARLY fire).
        let ticks = |v: u64| Some(v.saturating_mul(mult).min(u32::MAX as u64) as u32);
        if let ast::ExprKind::TimeLit { num, unit_exp } = &pick.kind {
            let e = *unit_exp as i32 - self.global_prec_exp as i32;
            // A literal finer than the design's PRECISION still has a value, and it
            // is usually not sub-precision: `assign #(2500ps)` under `1ns/1ns` is
            // 2.5 ns, which BOTH oracles delay 3 ns while vita fired at once, at
            // exit 0 (ROADMAP §2 "Delays / events" ⓑ). It declined here because
            // `10^e` has no integer form for a negative `e` — the fraction, not the
            // value, is what the integer lane cannot hold. `subprec_unit_ticks`
            // rounds it away at the leaf, which is where the oracles round it.
            //
            // The genuinely sub-precision cells still answer 0 through the same
            // arithmetic (`#(2.5ps)` and `#(0.4ns)` under `1ns/1ns` round to no
            // ticks in all three tools), and `fold_ca_delay` keeps a zero RISE as
            // `None` — so those stay byte-identical rather than becoming `#0`.
            if e < 0 {
                let x = match self.const_unsigned_selfdet(num, &ConstFrame::new(), 0) {
                    Some(v) => crate::const_real::u64_to_real(v),
                    None => self.const_eval_real_in_scope(num)?,
                };
                let units = subprec_unit_ticks(x, e, mult, pmult);
                return Some(real_delay_ticks(units, mult, pmult));
            }
            let Some(val) = self.const_unsigned_selfdet(num, &ConstFrame::new(), 0) else {
                // A REAL time literal — `#(2.5ns)`, and `#(3.0ns)` too: the integer
                // lane has no value for either, and a bare `?` here handed the caller
                // its SILENT no-delay (both oracles 3 ns and 3 ns; vita fired at once,
                // exit 0 — ROADMAP §2 "Delays / events"). Converted to the module's
                // own time UNITS and then rounded there, which is what the oracles do
                // and what the `#2.5` spelling of the same delay already gets:
                // measured, `25ns` under `10ns/1ns` is 2.5 units and both oracles
                // delay THREE units, not 25 ns rounded at the 1 ns precision.
                let x = self.const_eval_real_in_scope(num)?;
                let units = x * 10f64.powi(e) / (mult.max(1) as f64);
                return Some(real_delay_ticks(units, mult, pmult));
            };
            // SATURATE on overflow, like every sibling lane — declining here would
            // hand the caller its silent no-delay, and a dropped delay fires EARLIER
            // than a clamped one. (`10^15 × 20000` overflows u64 under a `1s` unit at
            // `fs` precision; both oracles never fire it, and `min(u32::MAX)` doesn't
            // either, while `None` fires it at once. Both review lenses found this.)
            let t = 10u64
                .checked_pow(e as u32)
                .and_then(|m| m.checked_mul(val))
                .unwrap_or(u64::MAX);
            return Some(t.min(u32::MAX as u64) as u32);
        }
        // A TIME LITERAL inside an EXPRESSION — `#(2.5ns + 1ns)`, and `#((2.5ns))`
        // too, because one paren already puts `pick` past the arm above. Both
        // oracles delay 3.5 ns, 3 ns and 5 ns for `2.5ns + 1ns`, `(2.5ns)` and
        // `2 * 2.5ns`; vita fired at once, at exit 0, for every one of them.
        //
        // ⚠️ The name "a REAL time literal" that ROADMAP §2 gave this is the wrong
        // discriminator, measured: `#(2500ps + 1000ps)` has no real anywhere and was
        // equally silent, and so was `#(1ns + 1ns)` under a `10ns/1ns` module. What
        // actually declines is `const_eval_in_scope`'s `TimeLit` arm, on EITHER of
        // its two conditions — a non-integral `num`, or a literal that is not a whole
        // multiple of the module's time unit. Both are the same fact: a time literal
        // has a FRACTIONAL module-unit value and the integer lane has nowhere to put
        // it. So the gate is "does this tree contain a `TimeLit`", not "is it real".
        //
        // ⚠️ Asked BEFORE the two lanes below rather than after them. Falling through
        // first would look safer (it only ever adds answers where they returned
        // `None`), but the integer lane does not merely decline here — it answers
        // WRONG: `#(3ns / 2)` folds integer division to one unit where both oracles
        // delay 1.5 ns, and `#(5ns / 2ns)` two where both delay 2.5. A delay is a
        // MAGNITUDE, which is the same reason `param_real_value`'s order is the one
        // this fn already uses for `parameter real`.
        //
        // Rounding happens ONCE, on the finished sum, at the module's PRECISION —
        // `real_delay_ticks`, the same two stages the bare arm above uses. Per-leaf
        // rounding is refuted: `2.5ns + 2.5ns` is 5 ns in both oracles, not 6, and
        // `2.5ns + 1.5ns` is 4 ns, not 5.
        if Self::expr_has_time_lit(pick) {
            if let Some(units) = self.delay_units_in_scope(pick) {
                return Some(real_delay_ticks(units, mult, pmult));
            }
        }
        // ⚠️ SHADOW-CORRECT realness (`shadow_correct = true`): this predicate is
        // CHOOSING a domain here, not widening one, so the blind `real_param_val`
        // walk is not good enough — an inner `localparam R = 9;` shadowing an outer
        // `parameter real R = 5;` sent `assign #(R)` into the real lane, which folded
        // the outer 5 where both oracles delay 9.
        // ⚠️ And the real lane FALLS BACK rather than returning: the real domain has
        // no `%`, no bit-ops, no shifts and no call/`$clog2` arm, so `#(RD % 4)`,
        // `#($clog2(RD))` and `#(half(RD))` over an integral `parameter real RD`
        // decline there — and a bare `return` on that decline is the silent no-delay
        // this whole fn exists to remove (measured: all three were correct before the
        // real lane was put first).
        if self.expr_mentions_real_opt(pick, true) {
            if let Some(x) = self.const_eval_real_in_scope(pick) {
                return Some(real_delay_ticks(x, mult, pmult));
            }
        }
        self.const_unsigned_selfdet(pick, &ConstFrame::new(), 0)
            .and_then(ticks)
    }

    /// Does `e` contain a `TimeLit` anywhere the delay walk below can reach?
    ///
    /// The OPT-IN gate for [`Self::delay_units_in_scope`], kept beside it so the two
    /// agree about which nodes are descended. Conservative in both directions costs
    /// nothing: a false positive makes the walk decline and the caller falls through
    /// to the lanes it always used, and a false negative is exactly that fall-through.
    pub(crate) fn expr_has_time_lit(e: &ast::Expr) -> bool {
        use ast::ExprKind as K;
        let r = Self::expr_has_time_lit;
        match &e.kind {
            K::TimeLit { .. } => true,
            K::Paren { inner } => r(inner),
            K::Unary { operand, .. } => r(operand),
            K::Binary { lhs, rhs, .. } => r(lhs) || r(rhs),
            K::Ternary {
                cond,
                then_e,
                else_e,
            } => r(cond) || r(then_e) || r(else_e),
            K::MinTypMax { min, typ, max } => r(min) || r(typ) || r(max),
            _ => false,
        }
    }

    /// Fold a delay expression that contains a time literal, in MODULE TIME UNITS.
    ///
    /// A `TimeLit` leaf contributes `num × 10^(unit_exp − global_prec) / M` — the same
    /// product the bare-`TimeLit` arm of [`Self::delay_ticks_in_scope`] computes, so
    /// the two spellings of one delay cannot land on different ticks. Every other
    /// operand is ALREADY a count in module units, which is what `#(2.5ns + 1)` being
    /// 3.5 ns in both oracles says: the unit-less `1` is one module unit, not one of
    /// anything else.
    ///
    /// ⚠️ A subtree with NO time literal is folded WHOLE by [`Self::delay_plain_units`]
    /// rather than re-walked here, for the reason `const_eval_real_in_scope` records
    /// at length: §11.8.1 makes a real operator CONVERT its integral operand, and the
    /// conversion reads that operand's SELF-DETERMINED value. Re-walking it in f64
    /// would re-implement integer arithmetic width-unlimited — `#(2.5ns + (4'd15 +
    /// 4'd1))` must add the 4-bit sum's 0, not 16.
    ///
    /// Operators are the real domain's: `/` divides and `%` takes the remainder of
    /// two magnitudes (both oracles delay 1.25 ns for `#(2.5ns/2)`; iverilog delays
    /// 2 ns for `#(5ns % 3ns)` under a `10ns/1ns` module, which the integer lane
    /// answered 0 because neither operand is a whole unit there). The bit operators
    /// and the shifts have no meaning on a magnitude, so they decline and the
    /// caller's existing lanes keep whatever they answered.
    pub(crate) fn delay_units_in_scope(&self, e: &ast::Expr) -> Option<f64> {
        use ast::ExprKind as K;
        if !Self::expr_has_time_lit(e) {
            return self.delay_plain_units(e);
        }
        let fin = |v: f64| v.is_finite().then_some(v);
        match &e.kind {
            K::TimeLit { num, unit_exp } => {
                let ex = *unit_exp as i32 - self.global_prec_exp as i32;
                let v = match self.const_unsigned_selfdet(num, &ConstFrame::new(), 0) {
                    Some(v) => crate::const_real::u64_to_real(v),
                    None => self.const_eval_real_in_scope(num)?,
                };
                // A sub-precision-UNIT leaf rounds HERE — `subprec_unit_ticks` says
                // why, and why only here. The bare arm shares the same call, so the
                // two spellings of one delay still cannot land on different ticks.
                if ex < 0 {
                    return fin(subprec_unit_ticks(
                        v,
                        ex,
                        self.cur_time_mult,
                        self.cur_prec_mult,
                    ));
                }
                fin(v * 10f64.powi(ex) / self.cur_time_mult.max(1) as f64)
            }
            K::Paren { inner } => self.delay_units_in_scope(inner),
            // min:typ:max picks typ, as every other delay path does.
            K::MinTypMax { typ, .. } => self.delay_units_in_scope(typ),
            K::Unary { op, operand } => {
                let v = self.delay_units_in_scope(operand)?;
                match op {
                    ast::UnOp::Plus => Some(v),
                    ast::UnOp::Minus => Some(-v),
                    ast::UnOp::LogNot => Some((v == 0.0) as i64 as f64),
                    // A time has no bit pattern to invert or reduce.
                    _ => None,
                }
            }
            K::Binary { op, lhs, rhs } => {
                let a = self.delay_units_in_scope(lhs)?;
                let b = self.delay_units_in_scope(rhs)?;
                use ast::BinOp as B;
                let t = |c: bool| Some(c as i64 as f64);
                match op {
                    B::Add => fin(a + b),
                    B::Sub => fin(a - b),
                    B::Mul => fin(a * b),
                    B::Div if b != 0.0 => fin(a / b),
                    // A REMAINDER of two magnitudes, which the integer domain can
                    // only answer when both are whole module units: `#(5ns % 3ns)`
                    // under a `10ns/1ns` module is half a unit modulo three tenths,
                    // and iverilog delays 2 ns where the integer lane declined to 0.
                    // (verilator refuses `%` on a time, so this cell is iverilog +
                    // §11.4.3 — the operator is defined on the values, and a delay
                    // IS a value.) An all-whole-unit `#(5ns % 3ns)` is 2 either way,
                    // so nothing the integer lane already answered moves.
                    B::Mod if b != 0.0 => fin(a % b),
                    B::Pow => fin(a.powf(b)),
                    B::Lt => t(a < b),
                    B::Le => t(a <= b),
                    B::Gt => t(a > b),
                    B::Ge => t(a >= b),
                    B::Eq | B::CaseEq | B::InsideEq => t(a == b),
                    B::Ne | B::CaseNe => t(a != b),
                    B::LogAnd => t(a != 0.0 && b != 0.0),
                    B::LogOr => t(a != 0.0 || b != 0.0),
                    _ => None,
                }
            }
            K::Ternary {
                cond,
                then_e,
                else_e,
            } => {
                let c = self.delay_units_in_scope(cond)?;
                if c != 0.0 {
                    self.delay_units_in_scope(then_e)
                } else {
                    self.delay_units_in_scope(else_e)
                }
            }
            _ => None,
        }
    }

    /// A time-literal-free delay operand, as a count of MODULE TIME UNITS.
    ///
    /// The same two domains [`Self::delay_ticks_in_scope`] asks in the same order, and
    /// for the same reason — a delay is a magnitude, so `#(RD/2)` over an exactly
    /// integral `parameter real RD` must not fold integer division. Anything neither
    /// domain can evaluate declines, which stops the whole tree.
    fn delay_plain_units(&self, e: &ast::Expr) -> Option<f64> {
        if self.expr_mentions_real_opt(e, true) {
            if let Some(x) = self.const_eval_real_in_scope(e) {
                return Some(x);
            }
        }
        self.const_unsigned_selfdet(e, &ConstFrame::new(), 0)
            .map(crate::const_real::u64_to_real)
    }

    /// One delay value → ticks: the scope-free fold, then the scope-resolved one.
    pub(crate) fn ca_delay_value(&self, e: &ast::Expr) -> Option<u32> {
        const_delay_ticks(e, self.cur_time_mult, self.cur_prec_mult)
            .or_else(|| self.delay_ticks_in_scope(e))
    }

    /// Fold an AST continuous-assign / net-declaration delay into the two engine
    /// forms: the uniform `ContAssign.delay` (= `Some(rise)` from `values[0]`,
    /// preserving the frozen "has delay" fast-path) and, ONLY when rise/fall/turnoff
    /// are NOT all equal, a `(rise, fall, turnoff)` sidecar triple. `#5`, `#(3,3)`,
    /// `#(3,3,3)`, and no-delay all yield `(uniform, None)` → byte-identical. A
    /// value that fails to const-fold drops to `None` (no delay) — the pre-existing
    /// `assign #d` behavior, now shared so `wire #d w = e` desugars identically.
    pub(crate) fn fold_ca_delay(
        &self,
        delay: Option<&ast::Delay>,
    ) -> (Option<u32>, Option<(u32, u32, u32)>, bool) {
        // `zero_scope`: the uniform is `Some(0)` because a SCOPE-resolved rise
        // (`#(ZERO_PARAM)`, `#(P - P)`) folded to zero. Such an assign is a
        // `#0` assign — `Some(0)` routes it onto the delayed lane, where the
        // engine lands a zero-delay write in the Inactive region of its time
        // step (and inside the time-0 settle), the same as the literal `#0`.
        // This rule used to keep a scope-folded zero OFF that lane (`None`),
        // because the lane landed a zero-tick write after the Postponed region
        // — a lag both oracles contradicted — and the sidecar comment below
        // records what that trade cost. The one place the pre-slice shape is
        // kept is a RESOLVED net, where the delayed lane cannot drive at all
        // (`demote_zero_scope_delay_on_resolved_nets`); the literal `#0` there
        // is E3001, as it was.
        let mut zero_scope = false;
        let uniform = delay.and_then(|d| {
            let e = d.values.first()?;
            match const_delay_ticks(e, self.cur_time_mult, self.cur_prec_mult) {
                Some(t) => Some(t),
                None => {
                    let t = self.delay_ticks_in_scope(e)?;
                    zero_scope = t == 0;
                    Some(t)
                }
            }
        });
        // The sidecar is only ever CONSULTED on the delayed path, which the engine
        // enters on `delay.is_some()` — so an rft triple under a `None` uniform is
        // dead weight, and computing it would be the only way this fn could emit
        // one; the `and` keeps the two lanes from disagreeing.
        let rft = uniform.and(delay).and_then(|d| {
            // Only 2- or 3-value specs can carry a distinct fall/turnoff.
            if d.values.len() < 2 {
                return None;
            }
            // A FALL or TURNOFF of 0 is a real, distinct edge delay (`#(5,0)` —
            // both oracles fall immediately) and reaches the engine through the
            // sidecar, not through `ContAssign.delay`. A scope-folded RISE of 0
            // beside a distinct fall (`#(ZERO_PARAM, 9)`) reaches it the same
            // way now that the uniform above is `Some(0)`: while the zero rise
            // was kept off the delayed lane this whole triple died with it, and
            // the fall of `#(ZERO_PARAM, 9)` was immediate where both oracles
            // and the literal twin `#(0, 9)` fall at +9.
            let folded: Option<Vec<u32>> =
                d.values.iter().map(|e| self.ca_delay_value(e)).collect();
            let folded = folded?;
            let rise = folded[0];
            let fall = folded[1];
            // turnoff: explicit 3rd value, else default min(rise, fall).
            let turnoff = if folded.len() >= 3 {
                folded[2]
            } else {
                rise.min(fall)
            };
            // All equal ⇒ uniform ⇒ no sidecar (byte-identical to today).
            if rise == fall && fall == turnoff {
                None
            } else {
                Some((rise, fall, turnoff))
            }
        });
        (uniform, rft, zero_scope)
    }

    /// A2a: loud-reject a WRITE targeting a desugared array parameter (a
    /// parameter is an elaboration constant — silently mutating one would be
    /// a silent-wrong). `how` is the verb phrase for the message ("assign
    /// to" / "$readmem into" / …). Returns whether it fired.
    pub(crate) fn deny_readonly_write(&mut self, net: u32, how: &str) -> bool {
        // ⭐⭐ TWO read-only kinds, ONE funnel — and that is why this is named for the
        // position rather than for the parameter. Every site that calls it has already
        // decided "this net is WRITTEN here": lvalues, task output/inout binds,
        // hierarchical writes, `foreach` keys, `$readmem*`, and the destination of
        // `$fgets`/`$fread`/`$fscanf`/`$sscanf`/`$value$plusargs`. A clocking INPUT is
        // read-only for exactly the same reason a parameter is (§14.3), and asking the
        // two questions in two places is what let SIX of those tasks write a clocking
        // holding net at exit 0 while the lvalue spelling of the same rule was loud.
        // Measured: `$fgets(cb.s, fd)` left `s` at 55 and moved the holding net, with
        // no diagnostic, where verilator says *"Cannot write to input clockvar"*.
        //
        // ⚠️ This covers every destination that HAS a net here. `$readmem*`'s memory
        // argument keeps its own PATH-based check as well, because a clocking input of
        // an unpacked ARRAY has no holding net (ENG-1b, `held.rs`) and never reaches this
        // call.
        if self.clocking_hold_nets.contains(&net) {
            // ⚠️ The fallback says what it knows rather than inventing a name. Its
            // first comment claimed the HIERARCHICAL spelling (`u.cb.s`) reaches this
            // with no recorded name; two review lenses measured that false — the map is
            // keyed by the holding NET, so `u.cb.s` finds it and prints `cb.s`, and the
            // single insertion site records both maps on consecutive lines, which makes
            // `clocking_hold_nets ⊆ dom(clocking_hold_names)` true by construction.
            // The arm is kept as defence in depth against a future second producer, not
            // because a caller reaches it today. ⚠️ What the hierarchical spelling DOES
            // lose is the instance prefix: with two instances of the same module the
            // message names `cb.s` for either one.
            let what = self.clocking_hold_names.get(&net).cloned();
            let names = match what {
                Some(n) => format!("`{n}` is"),
                None => "it is".to_string(),
            };
            self.error(
                MsgCode::ElabUnsupported,
                &format!("cannot {how} a clocking INPUT ({names} read-only, §14.3)"),
            );
            return true;
        }
        if self.lowering_decl_init {
            return false;
        }
        let Some(name) = self.const_param_nets.get(&net) else {
            return false;
        };
        let name = name.clone();
        self.error(
            MsgCode::ElabUnsupported,
            &format!("cannot {how} parameter `{name}` (a parameter is an elaboration constant)"),
        );
        true
    }

    /// [`Self::deny_readonly_write`] for a destination that may not have a net YET.
    ///
    /// ⚠️ A destination inside an `automatic` task, or spelled hierarchically, is
    /// lowered before the name it points at exists, so `lower_expr` yields the deferred
    /// placeholder and this funnel is handed `POISON_NET`. Asking there answers
    /// nothing; the question has to be re-asked in `resolve_deferred_hier`, and this
    /// records the eid so it can be. `$readmem*` was the only spelling already loud in
    /// that position, purely because `hier_mem_args` happens to carry the same fact for
    /// a different reason.
    pub(crate) fn deny_readonly_write_at(&mut self, net: u32, eid: u32, how: &'static str) -> bool {
        // ENG-2 R3: a system output argument — a write of an `always_comb` (`read_set.rs`).
        self.note_sys_dest(eid);
        if net == POISON_NET {
            self.hier_write_args.insert(eid, how);
            return false;
        }
        self.deny_readonly_write(net, how)
    }

    /// §14.3: a clocking INPUT is read-only, so a task that WRITES its argument may
    /// not take one — asked from the PATH, for the one destination that has no net
    /// here. The net-keyed half lives in [`Self::deny_readonly_write`], the funnel
    /// every other write position already goes through.
    ///
    /// ⚠️⚠️ There are MORE than two funnels. `cb.sig = 8'hAA;` is an LVALUE and was
    /// correctly loud; `$readmemh("f.hex", cb.mem)` is an ARGUMENT, resolved through
    /// the ordinary READ path, so it never reached that check and wrote the clocking
    /// holding net at exit 0 while the real `mem` kept its contents. A first census
    /// counted six more argument-write tasks in the same position; two review lenses
    /// then measured **nine**, because `$cast`'s destination and the SEED of `$random`
    /// and `$dist_*` — which the engine advances — reached no funnel at all. All nine
    /// now call [`Self::deny_readonly_write`] or its deferred twin.
    ///
    /// ⚠️ And the FIRST version of that closure was defeated by one keyword: a
    /// destination inside an `automatic` task, or written hierarchically, is lowered
    /// before its name exists, so the funnel saw `POISON_NET` and answered nothing —
    /// `$readmem*` was loud there only because `hier_mem_args` happens to carry the
    /// same fact for a different reason. [`Self::deny_readonly_write_at`] records
    /// those, and `resolve_deferred_hier` asks once the net exists.
    ///
    /// Asks from the PATH, exactly as the lvalue twin does. A NetId is not enough
    /// here: a clocking input of an UNPACKED ARRAY got a scalar holding net (it has none
    /// since ENG-1b; `deny_refused_clocking_input_arg` answers it), so the array-view arm
    /// never produced the id to test — which is why the first version
    /// of this guard, keyed on the resolved net, fired for the scalar spelling and
    /// missed the array one that motivated the row.
    pub(crate) fn deny_clocking_input_arg(&mut self, e: &ast::Expr, how: &str) -> bool {
        if self.clocking_hold_nets.is_empty() {
            return false;
        }
        let mut inner = e;
        while let ast::ExprKind::Paren { inner: i } = &inner.kind {
            inner = i;
        }
        let ast::ExprKind::Ident(path) = &inner.kind else {
            return false;
        };
        let joined = path
            .segments
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(".");
        let Some(id) = self.lookup_net_scoped(&if path.segments.len() == 1 {
            crate::lexscope::Use::of(&path.segments[0])
        } else {
            crate::lexscope::Use::spelt(&joined)
        }) else {
            return false;
        };
        if !self.clocking_hold_nets.contains(&id) {
            return false;
        }
        // Name the signal the SOURCE wrote (review measured the placeholder pointing at
        // a name that is not in the design).
        self.error(
            MsgCode::ElabUnsupported,
            &format!("cannot {how} a clocking INPUT (`{joined}` is read-only, §14.3)"),
        );
        true
    }

    /// Dedup-or-append a const; returns its ConstId. The dedup map is lookup-only
    /// and never reorders the arena (first-seen wins, driven by traversal order).
    pub(crate) fn intern_const(&mut self, cv: ir::ConstVal) -> u32 {
        let key: ConstKey = (
            cv.width,
            cv.signed,
            match cv.repr {
                ir::ConstRepr::Numeric => 0,
                ir::ConstRepr::StrUtf8 => 1,
                ir::ConstRepr::Real => 2,
            },
            cv.bits.val.clone(),
            cv.bits.unk.clone(),
        );
        if let Some(&id) = self.const_dedup.get(&key) {
            return id;
        }
        let id = self.consts.len() as u32;
        self.consts.push(cv);
        self.const_dedup.insert(key, id);
        id
    }

    /// Append a `Const` expr of literal `n` (width `w`); returns its ExprId.
    pub(crate) fn const_u32_expr(&mut self, n: u32, w: u32) -> u32 {
        let cid = self.intern_const(make_const_u32(n, w));
        self.push_expr(ir::Expr::Const { val: cid })
    }

    /// IEEE 1800 §20.6.2 / §20.7: `$bits`, `$size`, `$left`, `$right`, `$low`,
    /// `$high`, `$increment`, `$dimensions` and `$unpacked_dimensions` return
    /// `int` — a SIGNED 32-bit value. They used to fold through `const_param_expr`
    /// / `const_u32_expr`, i.e. UNSIGNED 32, so `$bits(u8) + $signed(q8)` with
    /// `q8 = -32` zero-extended the negative operand (`000000e8` for both oracles'
    /// `ffffffe8`; twelve cells over the family, and `$bits(u8) / -2` was 0 for
    /// −4). One spelling for the whole family.
    pub(crate) fn int_result_expr(&mut self, v: i64) -> u32 {
        self.const_s32_expr(v as i32)
    }

    /// Append a SIGNED 32-bit `Const` expr of value `v`; returns its ExprId. Used
    /// where a comparison/arithmetic must be signed (e.g. a descending foreach walk
    /// whose index transiently goes below 0).
    pub(crate) fn const_s32_expr(&mut self, v: i32) -> u32 {
        let cid = self.intern_const(make_const_i64(v as i64, 32, true));
        self.push_expr(ir::Expr::Const { val: cid })
    }

    /// Lower an i64-domain param/genvar VALUE to a Const expr (P0-6). The
    /// legacy `0..=u32::MAX` range keeps the exact old shape (unsigned 32-bit,
    /// byte-identical golden bytes for every pre-existing design); a negative
    /// value in i32 range becomes a 32-bit SIGNED const (so `%0d` prints `-4`,
    /// iverilog parity); anything wider binds as a 64-bit const.
    pub(crate) fn const_param_expr(&mut self, v: i64) -> u32 {
        if let Ok(u) = u32::try_from(v) {
            return self.const_u32_expr(u, 32);
        }
        let cv = if i32::try_from(v).is_ok() {
            make_const_i64(v, 32, true)
        } else {
            make_const_i64(v, 64, v < 0)
        };
        let cid = self.intern_const(cv);
        self.push_expr(ir::Expr::Const { val: cid })
    }

    /// The SIGNEDNESS a parameter read materializes with — the ONE spelling, used by
    /// the lowering ([`Self::const_param_expr_w`], which builds the const) and by the
    /// size-cast classifier (`ctx_signed_impl`, which decides how every leaf of the
    /// cast operand is extended). Two spellings would let the classifier extend a leaf
    /// one way while the lowering builds it the other.
    ///
    /// ⚠️ It has to be USED by both, not merely documented as shared: §4.5.318 first
    /// added it as a second copy of the rule and a reviewer's `always false` mutation
    /// passed the ENTIRE 5,291-test workspace gate — the sign rule had no teeth
    /// anywhere. `const_param_expr_w` now derives its `signed` from here, so a
    /// mutation moves the lowering too.
    ///
    /// Declared meta wins; without it the value decides, exactly as
    /// [`Self::const_param_expr`] does (`v >= 0` lands in the unsigned 32/64-bit
    /// arms, `v < 0` in the signed ones).
    pub(crate) fn param_const_signed(v: i64, meta: Option<(u32, bool)>) -> bool {
        match meta {
            Some((w, signed)) if w >= 1 => signed,
            _ => v < 0,
        }
    }

    /// Materialize a param read at its DECLARED `(width, signed)` when known
    /// (`param_meta`), else fall back to the value-inferred width
    /// ([`Self::const_param_expr`]). A typed param's const therefore carries its
    /// real width: `localparam logic [63:0] P = '1` reads as a 64-bit all-ones
    /// const, and `logic [3:0] x = 5` reads as a 4-bit const, matching iverilog.
    pub(crate) fn const_param_expr_w(&mut self, v: i64, meta: Option<(u32, bool)>) -> u32 {
        let signed = Self::param_const_signed(v, meta);
        match meta {
            Some((w, _)) if (1..=64).contains(&w) => {
                let cv = make_const_i64(v, w, signed);
                let cid = self.intern_const(cv);
                self.push_expr(ir::Expr::Const { val: cid })
            }
            // WIDER than 64 and still an i64 value — `localparam logic [95:0] K = 7`,
            // and every wide parameter whose initializer folds. This used to fall
            // through to the value-inferred width, so a 96-bit parameter read back as
            // 32 bits: `%h` printed 8 digits where iverilog prints 24, and the same
            // width fed concats and comparisons. Widen the i64 to the declared width
            // through the shared `resize_bits`, which sign-extends across words.
            Some((w, _)) if w > 64 => {
                let base = make_const_i64(v, 64, signed);
                let cv = ir::ConstVal {
                    width: w,
                    signed,
                    repr: ir::ConstRepr::Numeric,
                    bits: resize_bits(&base.bits, 64, w, signed),
                };
                let cid = self.intern_const(cv);
                self.push_expr(ir::Expr::Const { val: cid })
            }
            _ => self.const_param_expr(v),
        }
    }

    /// A 32-bit all-X Const expr (the iverilog result of an introspection dim
    /// query on a 0-dimension object).
    pub(crate) fn const_x32_expr(&mut self) -> u32 {
        let cv = ir::ConstVal {
            width: 32,
            signed: false,
            repr: ir::ConstRepr::Numeric,
            bits: ir::BitPacked {
                val: vec![0],
                unk: vec![0xFFFF_FFFF],
            },
        };
        let cid = self.intern_const(cv);
        self.push_expr(ir::Expr::Const { val: cid })
    }
}

#[cfg(test)]
mod value_rules_call_site_tests {
    //! PARSE-1 B5 (x): `hdl-ast`'s PIN7 EQ6 holds `wrap_i128` against PRE's two coercions,
    //! but it restates the call site's `.unwrap_or(v)` in its own closure, so the fall-through
    //! these two functions own is pinned here, on the functions themselves: PRE (bea52457)
    //! answered `v` unchanged at `w == 0` and at every `w >= 64`.
    use super::*;

    #[test]
    fn out_of_domain_width_is_the_identity() {
        let vals = [
            0i64,
            1,
            -1,
            5,
            -6,
            i64::MAX,
            i64::MIN,
            0x1234_5678_9abc_def0,
        ];
        for w in [0u32, 64, 65, 128, u32::MAX] {
            for v in vals {
                for signed in [false, true] {
                    assert_eq!(
                        coerce_i64_to_width(v, w, signed),
                        v,
                        "coerce_i64_to_width({v}, {w}, {signed})"
                    );
                    assert_eq!(
                        coerce_int_width(v, w, signed),
                        v,
                        "coerce_int_width({v}, {w}, {signed})"
                    );
                }
            }
        }
        // In-domain controls (PRE's mask / sign fill), so a constant answer cannot pass.
        assert_eq!(coerce_i64_to_width(0x1ff, 8, false), 0xff);
        assert_eq!(coerce_i64_to_width(0x80, 8, true), -128);
        assert_eq!(coerce_int_width(-1, 63, false), i64::MAX);
        assert_eq!(coerce_int_width(0x7, 3, true), -1);
    }
}
