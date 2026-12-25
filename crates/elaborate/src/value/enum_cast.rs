//! A cast to an enum type in the constant domain.
//!
//! The parser spells `e_t'(x)` as `signed'|unsigned'(W'(K'(W'(x))))`
//! (`hdl-parser/src/enum_cast.rs`), where `K` is the enum's own base keyword, or `longint`
//! for a 2-state vector base. Two readers need the shape as a whole: the bit walk
//! (REG, `const_wide.rs`), which has no arm for a keyword cast (`Q-PRIMCAST`), and the
//! width-unlimited walk, which has neither a width nor a sign to extend with.

use super::arms::{self, ArmLane};
use crate::*;

/// `K'(W'(x))` under a size cast of the same `W` (`same` answers for the inner width):
/// the inner size cast and `K`.
pub(crate) fn sized_enum_cast(
    operand: &ast::Expr,
    same: impl Fn(&ast::Expr) -> bool,
) -> Option<(&ast::Expr, ast::CastPrim)> {
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Prim(p),
        expr: sized,
    } = &operand.kind
    else {
        return None;
    };
    match &sized.kind {
        ast::ExprKind::Cast {
            target: ast::CastTarget::Size(m),
            ..
        } if same(m) => Some((sized, *p)),
        _ => None,
    }
}

/// `e` is a cast to an enum whose base is a keyword type with no range (`enum {…}`,
/// `enum byte {…}`): the two literal widths agree with `K`'s own.
fn is_keyword_enum_cast(e: &ast::Expr) -> bool {
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Signing { .. },
        expr,
    } = &e.kind
    else {
        return false;
    };
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Size(n),
        expr: operand,
    } = &expr.kind
    else {
        return false;
    };
    let Some(n) = const_eval_i64_lit(n) else {
        return false;
    };
    sized_enum_cast(operand, |m| const_eval_i64_lit(m) == Some(n))
        .and_then(|(_, p)| cast_prim_wsign(p))
        .is_some_and(|(w, ..)| i64::from(w) == n)
}

/// The operands of `e` that take its width and sign (IEEE 1800-2017 §11.6.1, Table 11-21).
fn context_operands(e: &ast::Expr) -> [Option<&ast::Expr>; 2] {
    match &e.kind {
        ast::ExprKind::Paren { inner } => [Some(inner), None],
        ast::ExprKind::Unary {
            op: ast::UnOp::Plus | ast::UnOp::Minus | ast::UnOp::BitNot,
            operand,
        } => [Some(operand), None],
        ast::ExprKind::Binary { op, lhs, rhs } if binop_result_is_context_determined(*op) => {
            let own_right = matches!(
                op,
                ast::BinOp::Pow
                    | ast::BinOp::Shl
                    | ast::BinOp::Shr
                    | ast::BinOp::AShl
                    | ast::BinOp::AShr
            );
            [Some(lhs), (!own_right).then_some(rhs)]
        }
        ast::ExprKind::Ternary { then_e, else_e, .. } => [Some(then_e), Some(else_e)],
        _ => [None, None],
    }
}

/// `e` is an operator whose operands take a common width and sign, over a cast to a
/// keyword-based enum at any depth. A cast inside a self-determined part counts too:
/// `(q_t'(1) != 0) + (-8'sh80)` was refused for its cast, and the width-unlimited walk
/// has no better reading of the negative operand beside it.
pub(crate) fn region_holds_enum_cast(e: &ast::Expr) -> bool {
    !matches!(e.kind, ast::ExprKind::Paren { .. })
        && context_operands(e)[0].is_some()
        && crate::param_query::ast_any(e, &is_keyword_enum_cast)
}

impl Elaborator<'_> {
    /// The value of an operator over a cast to an enum. Such a cast is signed and may be
    /// negative, and the width-unlimited walk then reads a mixed region wrong:
    /// `q_t'(-2) + 64'd0` is `64'h0000_0000_ffff_fffe` (§11.8.2 zero-extends the 32-bit
    /// operand of an unsigned region) and that walk says -2.
    ///
    /// The bit walk answers when the region's value is the same at its own width and at
    /// 64 bits, so the context this walk is not told cannot change it. Where the bit walk
    /// declines (a name whose width is inferred, a function call), `region_value` answers
    /// if no operand needs a conversion. Anything else is not folded, and the site refuses.
    pub(crate) fn const_enum_region(&self, e: &ast::Expr) -> Option<i64> {
        if let (Some(own), Some(wide)) = (self.region_i64(e, 0), self.region_i64(e, 64)) {
            return (own == wide).then_some(own);
        }
        let w = self.module_self_width(e).unwrap_or(32).clamp(1, 64);
        self.region_value(e, w, self.const_expr_signed(e), &ConstFrame::new())
    }

    /// `e`'s value in a region of `w` bits and the given sign, where every operand and
    /// every operator's result is already a value of that type; `None` where one is not.
    /// Each node is evaluated once: a node must not re-enter `const_eval_in_scope` below
    /// the region's leaves, or a chain of n operators costs 2^n.
    fn region_value(&self, e: &ast::Expr, w: u32, signed: bool, fr: &ConstFrame) -> Option<i64> {
        let v = match &e.kind {
            ast::ExprKind::Paren { inner } => self.region_value(inner, w, signed, fr)?,
            ast::ExprKind::Unary {
                op: op @ (ast::UnOp::Plus | ast::UnOp::Minus | ast::UnOp::BitNot),
                operand,
            } => arms::unary_i64(*op, self.region_value(operand, w, signed, fr)?)?,
            ast::ExprKind::Binary { op, lhs, rhs } if binop_result_is_context_determined(*op) => {
                let a = self.region_value(lhs, w, signed, fr)?;
                match op {
                    ast::BinOp::Pow => {
                        let (b, sg) = self.const_pow_exponent_selfdet(rhs, fr, 0)?;
                        ast::value_rules::const_pow(a, b, sg)?
                    }
                    ast::BinOp::Shl | ast::BinOp::Shr | ast::BinOp::AShl | ast::BinOp::AShr => {
                        // `>>` of a negative value fills with zeros at the region's width.
                        if a < 0 && matches!(op, ast::BinOp::Shr) {
                            return None;
                        }
                        let b = self.eval_const_shift_count(rhs, fr, 0)?;
                        ast::value_rules::const_binop(*op, a, b)?
                    }
                    _ => {
                        let b = self.region_value(rhs, w, signed, fr)?;
                        ast::value_rules::const_binop(*op, a, b)?
                    }
                }
            }
            ast::ExprKind::Ternary {
                cond,
                then_e,
                else_e,
            } => {
                let c = self.selfdet_truth_arm(ArmLane::Unlimited, cond, fr, 0)?;
                self.region_value(if c { then_e } else { else_e }, w, signed, fr)?
            }
            _ => self.const_eval_in_scope(e)?,
        };
        (ast::value_rules::wrap_i128(v.into(), w, signed) == Some(v)).then_some(v)
    }

    /// A lone cast to a keyword-based enum, read through the bit walk.
    pub(crate) fn const_keyword_enum_cast(&self, e: &ast::Expr) -> Option<i64> {
        is_keyword_enum_cast(e)
            .then(|| self.region_i64(e, 0))
            .flatten()
    }
}
