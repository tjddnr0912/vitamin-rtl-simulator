//! `PreTag` — the name of one read of a value's width or realness (Q-SHAPE).
//!
//! Every call of the five value-shape projections from outside
//! `elaborate/src/value_shape.rs`, and every read of the engine's realness memo
//! (`WidthTable::real_pre`), names exactly one variant. The answer at that read
//! is `pre`: the value today's function returns there. A tag is a NAME, not
//! data: the exits neither branch on it nor store it, and nothing counts it, so
//! routing a read through a tag cannot change what the read answers.
//!
//! The type lives here because both `elaborate` and `sim-engine` name tags and
//! `sim-ir` is the crate both depend on. It is NOT part of the serialized IR:
//! no serde derive, no `SchemaHash`, and no `SimIr` type holds it, so the
//! artifact format and the schema pin do not move with it.
//!
//! The variant set is the compiler's list of routed reads, pinned by
//! `crates/elaborate/tests/pretag_ratchet.rs` against
//! `crates/elaborate/tests/pretag_ratchet.baseline`: each variant is used by
//! exactly one production read, and adding or removing one changes that
//! baseline in the same commit.
//!
//! Variants are named by their census key, the keys of the Q-SHAPE call-site
//! list: `Q002`..`Q093` the elaborate realness reads (each a `.real.pre(tag)` of
//! a `ValueShape` or `CastShape`), `Q097`..`Q103` the engine reads. The
//! `Compat*` variants name the three old-name width delegations
//! (`ir_bits_of`, `trusted_self_width`, `canonical_self_width`) that stay in
//! their home files until every outside width call names its own tag.

/// The name of one routed read. Fieldless and `Copy`: passing one costs nothing
/// the optimizer keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreTag {
    /// `inside_refusal` (case_inside.rs): realness of `id`.
    Q002,
    /// `lower_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 1 of 4.
    Q010,
    /// `lower_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 2 of 4.
    Q011,
    /// `lower_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 3 of 4.
    Q012,
    /// `lower_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 4 of 4.
    Q013,
    /// `lower_string_cast` (expr_cast.rs): cast realness of `operand` / `e`.
    Q014,
    /// `lower_prim_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 1 of 2.
    Q018,
    /// `lower_prim_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 2 of 2.
    Q019,
    /// `coerce_real_actual_to_formal` (expr_cast.rs): realness of `eid`.
    Q021,
    /// `check_format_real_radix` (expr_cast.rs): realness of `e`.
    Q022,
    /// `resize_inline_assign` (expr_ctx.rs): realness of `e`.
    Q023,
    /// `lower_expr_ctx_inner` (expr_ctx.rs): realness of `r`.
    Q026,
    /// `sibling_ctx` (expr_ctx.rs): realness of `sibling`.
    Q027,
    /// `check_unary_real_operand` (expr_ctx.rs): realness of `operand`.
    Q029,
    /// `lower_expr_ungated` (expr_main.rs): realness of `base_id`, read 1 of 6.
    Q030,
    /// `lower_expr_ungated` (expr_main.rs): realness of `base_id`, read 2 of 6.
    Q031,
    /// `lower_expr_ungated` (expr_main.rs): realness of `base_id`, read 3 of 6.
    Q032,
    /// `lower_expr_ungated` (expr_main.rs): realness of `p`, read 4 of 6.
    Q033,
    /// `lower_expr_ungated` (expr_main.rs): realness of `p`, read 5 of 6.
    Q034,
    /// `lower_expr_ungated` (expr_main.rs): realness of `a`, read 6 of 6.
    Q035,
    /// `binary_real_operand_route` (expr_main.rs): realness of `lhs`, read 1 of 2.
    Q036,
    /// `binary_real_operand_route` (expr_main.rs): realness of `rhs`, read 2 of 2.
    Q037,
    /// `refuse_real_size_operand` (expr_size_ctx.rs): realness of `x`.
    Q040,
    /// `lower_size_ctx_entry` (expr_size_ctx.rs): realness of `plain`.
    Q041,
    /// `lower_countbits` (expr_special.rs): realness of `base`.
    Q044,
    /// `bind_formal_actual` (inline_bind.rs): cast realness of `a` / `eid`.
    Q048,
    /// `bind_formal_actual` (inline_bind.rs): realness of `eid`, read 1 of 2.
    Q049,
    /// `bind_formal_actual` (inline_bind.rs): realness of `eid`, read 2 of 2.
    Q050,
    /// `rhs_has_real_domain` (inline_body_ctx.rs): realness of `eid`.
    Q055,
    /// `widen_inline_leaf` (inline_body_ctx.rs): realness of `e`.
    Q057,
    /// `fold_straight_line` (inline_fold.rs): realness of `rhs_id0`, read 1 of 2.
    Q059,
    /// `fold_straight_line` (inline_fold.rs): cast realness of `rhs` / `rhs_id0`, read 1 of 2.
    Q060,
    /// `fold_straight_line` (inline_fold.rs): realness of `rhs_id0`, read 2 of 2.
    Q062,
    /// `fold_straight_line` (inline_fold.rs): cast realness of `e` / `rhs_id0`, read 2 of 2.
    Q063,
    /// `fold_ret_select_write` (inline_ret_select.rs): realness of `v0`.
    Q064,
    /// `fold_ret_select_write` (inline_ret_select.rs): cast realness of `rhs` / `v0`.
    Q065,
    /// `lower_index_expr_inner` (packed.rs): realness of `id`.
    Q068,
    /// `ir_plain_packed` (packed_pattern.rs): realness of `eid`.
    Q074,
    /// `hoist_case_scrutinee` (stmt_flow.rs): realness of `scrut_id`.
    Q075,
    /// `case_operand_takes_ctx` (stmt_flow.rs): realness of `id`.
    Q077,
    /// `lower_case` (stmt_flow.rs): realness of `scrut_id0`, read 1 of 2.
    Q079,
    /// `lower_case` (stmt_flow.rs): realness of `scrut_id0`, read 2 of 2.
    Q081,
    /// `lower_string_concat_parts` (strings.rs): realness of `pid`.
    Q087,
    /// `check_format_unformatted_args` (systask.rs): realness of `e`.
    Q088,
    /// `lower_wildcard_eq` (wildcard_eq.rs): realness of `lhs_id`, read 1 of 2.
    Q090,
    /// `lower_wildcard_eq` (wildcard_eq.rs): realness of `rhs_id`, read 2 of 2.
    Q091,
    /// `inside_value_cmp` (wildcard_eq.rs): realness of `lhs_id`, read 1 of 2.
    Q092,
    /// `inside_value_cmp` (wildcard_eq.rs): realness of `el_id`, read 2 of 2.
    Q093,
    /// `eval_ctx` ternary: the THEN arm's realness.
    Q097,
    /// `eval_ctx` ternary: the ELSE arm's realness.
    Q098,
    /// `eval_ctx` ternary: the realness of the arm the arm closure evaluates (its
    /// argument, `*then_e` or `*else_e`; under an x/z condition, each arm in turn).
    Q099,
    /// `eval_binary_ctx` arithmetic arm: the left operand's realness.
    Q100,
    /// `eval_binary_ctx` arithmetic arm: the right operand's realness.
    Q101,
    /// `eval_binary_ctx` comparison arm: the left operand's realness.
    Q102,
    /// `eval_binary_ctx` comparison arm: the right operand's realness.
    Q103,
    /// The old-name delegation `Elaborator::ir_bits_of` (expr_ctx.rs).
    CompatIrBitsOf,
    /// The old-name delegation `Elaborator::trusted_self_width` (expr_ctx.rs).
    CompatTrustedSelfWidth,
    /// The old-name delegation `Elaborator::canonical_self_width` (packed.rs).
    CompatCanonicalSelfWidth,
}
