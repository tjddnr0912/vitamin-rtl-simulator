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
//! list, and declared in key order: `Q001`..`Q096` the 96 elaborate reads (48
//! realness reads, each a `.real.pre(tag)` of a `ValueShape` or `CastShape`, and
//! 48 width reads, each a `.bits.pre(tag)` of a `ValueShape` or a `.pre(tag)` /
//! `.trusted_pre(tag)` of a `CanonAnswer`), `Q097`..`Q103` the engine reads. No
//! old-name delegation is left, so no variant names one.

/// The name of one routed read. Fieldless and `Copy`: passing one costs nothing
/// the optimizer keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreTag {
    /// `assoc_key_convert` (assoc_key.rs): canonical width and sign of `key`.
    Q001,
    /// `inside_refusal` (case_inside.rs): realness of `id`.
    Q002,
    /// `inside_refusal` (case_inside.rs): canonical width and sign of `id`, read 1 of 2.
    Q003,
    /// `inside_refusal` (case_inside.rs): self width of `eid`, read 2 of 2.
    Q004,
    /// `ia_capture_width` (edge_gate.rs): trusted self width of `rhs_id`, read 1 of 2.
    Q005,
    /// `ia_capture_width` (edge_gate.rs): canonical width and sign of `rhs_id`, read 2 of 2.
    Q006,
    /// `measure_width` (edge_gate.rs): self width of `*eid`.
    Q007,
    /// `capture_index_now` (events.rs): self width of `e`.
    Q008,
    /// `level_select_net` (events.rs): self width of `rhs`.
    Q009,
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
    /// `cast_operand_signed` (expr_cast.rs): canonical width and sign of `e`.
    Q015,
    /// `lower_size_cast` (expr_cast.rs): self width of `e`, read 1 of 2.
    Q016,
    /// `lower_size_cast` (expr_cast.rs): canonical width and sign of `e`, read 2 of 2.
    Q017,
    /// `lower_prim_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 1 of 2.
    Q018,
    /// `lower_prim_cast` (expr_cast.rs): cast realness of `operand` / `e`, read 2 of 2.
    Q019,
    /// `lower_prim_cast` (expr_cast.rs): self width of `e`.
    Q020,
    /// `coerce_real_actual_to_formal` (expr_cast.rs): realness of `eid`.
    Q021,
    /// `check_format_real_radix` (expr_cast.rs): realness of `e`.
    Q022,
    /// `resize_inline_assign` (expr_ctx.rs): realness of `e`.
    Q023,
    /// `resize_inline_assign` (expr_ctx.rs): trusted self width of `e`, read 1 of 2.
    Q024,
    /// `resize_inline_assign` (expr_ctx.rs): self width of `e`, read 2 of 2.
    Q025,
    /// `lower_expr_ctx_inner` (expr_ctx.rs): realness of `r`.
    Q026,
    /// `sibling_ctx` (expr_ctx.rs): realness of `sibling`.
    Q027,
    /// `sibling_ctx` (expr_ctx.rs): self width of `sibling`.
    Q028,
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
    /// `size_ctx_self_width` (expr_size_ctx.rs): self width of `eid`.
    Q038,
    /// `lower_size_ctx` (expr_size_ctx.rs): self width of `plain`.
    Q039,
    /// `refuse_real_size_operand` (expr_size_ctx.rs): realness of `x`.
    Q040,
    /// `lower_size_ctx_entry` (expr_size_ctx.rs): realness of `plain`.
    Q041,
    /// `lower_size_ctx_entry` (expr_size_ctx.rs): self width of `plain`.
    Q042,
    /// `lower_size_leaf` (expr_size_ctx.rs): self width of `x`.
    Q043,
    /// `lower_countbits` (expr_special.rs): realness of `base`.
    Q044,
    /// `lower_countbits` (expr_special.rs): self width of `base`.
    Q045,
    /// `lower_bits_fold` (expr_special.rs): self width of `eid`.
    Q046,
    /// `verify_hier_sel_shape` (hier_leaf_shape.rs): self width of `built`.
    Q047,
    /// `bind_formal_actual` (inline_bind.rs): cast realness of `a` / `eid`.
    Q048,
    /// `bind_formal_actual` (inline_bind.rs): realness of `eid`, read 1 of 2.
    Q049,
    /// `bind_formal_actual` (inline_bind.rs): realness of `eid`, read 2 of 2.
    Q050,
    /// `bind_formal_actual` (inline_bind.rs): trusted self width of `eid`, read 1 of 4.
    Q051,
    /// `bind_formal_actual` (inline_bind.rs): trusted self width of `eid`, read 2 of 4.
    Q052,
    /// `bind_formal_actual` (inline_bind.rs): self width of `eid`, read 3 of 4.
    Q053,
    /// `bind_formal_actual` (inline_bind.rs): trusted self width of `eid`, read 4 of 4.
    Q054,
    /// `rhs_has_real_domain` (inline_body_ctx.rs): realness of `eid`.
    Q055,
    /// `lower_leaf_in_ctx` (inline_body_ctx.rs): self width of `id`.
    Q056,
    /// `widen_inline_leaf` (inline_body_ctx.rs): realness of `e`.
    Q057,
    /// `widen_inline_leaf` (inline_body_ctx.rs): trusted self width of `e`.
    Q058,
    /// `fold_straight_line` (inline_fold.rs): realness of `rhs_id0`, read 1 of 2.
    Q059,
    /// `fold_straight_line` (inline_fold.rs): cast realness of `rhs` / `rhs_id0`, read 1 of 2.
    Q060,
    /// `fold_straight_line` (inline_fold.rs): trusted self width of `rhs_id0`.
    Q061,
    /// `fold_straight_line` (inline_fold.rs): realness of `rhs_id0`, read 2 of 2.
    Q062,
    /// `fold_straight_line` (inline_fold.rs): cast realness of `e` / `rhs_id0`, read 2 of 2.
    Q063,
    /// `fold_ret_select_write` (inline_ret_select.rs): realness of `v0`.
    Q064,
    /// `fold_ret_select_write` (inline_ret_select.rs): cast realness of `rhs` / `v0`.
    Q065,
    /// `fold_ret_select_write` (inline_ret_select.rs): trusted self width of `v0`, read 1 of 2.
    Q066,
    /// `fold_ret_select_write` (inline_ret_select.rs): trusted self width of `base`, read 2 of 2.
    Q067,
    /// `lower_index_expr_inner` (packed.rs): realness of `id`.
    Q068,
    /// `seal_index_unsigned` (packed.rs): canonical width and sign of `raw_off`, read 1 of 2.
    Q069,
    /// `seal_index_unsigned` (packed.rs): canonical width and sign of `raw_off`, read 2 of 2.
    Q070,
    /// `expr_may_be_unknown` (packed.rs): self width of `*base`.
    Q071,
    /// `sealed_signed_index` (packed.rs): canonical width and sign of `raw_off`.
    Q072,
    /// `seal_narrow_signed_index` (packed.rs): canonical width and sign of `raw_off`.
    Q073,
    /// `ir_plain_packed` (packed_pattern.rs): realness of `eid`.
    Q074,
    /// `hoist_case_scrutinee` (stmt_flow.rs): realness of `scrut_id`.
    Q075,
    /// `hoist_case_scrutinee` (stmt_flow.rs): self width of `scrut_id`.
    Q076,
    /// `case_operand_takes_ctx` (stmt_flow.rs): realness of `id`.
    Q077,
    /// `case_operand_takes_ctx` (stmt_flow.rs): self width of `id`.
    Q078,
    /// `lower_case` (stmt_flow.rs): realness of `scrut_id0`, read 1 of 2.
    Q079,
    /// `lower_case` (stmt_flow.rs): self width of `i`, read 1 of 2.
    Q080,
    /// `case_operand_is_real` (stmt_flow.rs): realness of a `case` operand, `lower_case`'s
    /// read 2 of 2.
    Q081,
    /// `lower_case` (stmt_flow.rs): self width of `i`, read 2 of 2.
    Q082,
    /// `lower_repeat` (stmt_flow.rs): canonical width and sign of `raw_count`.
    Q083,
    /// `inline_stream_store_declines` (stream_concat.rs): self width of `rhs_id`.
    Q084,
    /// `lower_stream_rev` (stream_concat.rs): trusted self width of `op_id`.
    Q085,
    /// `pad_stream_rhs` (stream_concat.rs): trusted self width of `rhs_id`.
    Q086,
    /// `lower_string_concat_parts` (strings.rs): realness of `pid`.
    Q087,
    /// `check_format_unformatted_args` (systask.rs): realness of `e`.
    Q088,
    /// `lower_wildcard_eq` (wildcard_eq.rs): self width of `lhs_id`.
    Q089,
    /// `lower_wildcard_eq` (wildcard_eq.rs): realness of `lhs_id`, read 1 of 2.
    Q090,
    /// `lower_wildcard_eq` (wildcard_eq.rs): realness of `rhs_id`, read 2 of 2.
    Q091,
    /// `inside_value_cmp` (wildcard_eq.rs): realness of `lhs_id`, read 1 of 2.
    Q092,
    /// `inside_value_cmp` (wildcard_eq.rs): realness of `el_id`, read 2 of 2.
    Q093,
    /// `wildcard_cmp_ids` (wildcard_eq.rs): self width of `lhs_id`, read 1 of 2.
    Q094,
    /// `wildcard_cmp_ids` (wildcard_eq.rs): canonical width and sign of `lhs_id`, read 2 of 2.
    Q095,
    /// `emit_discarded_call` (frames_call/mod.rs): self width of `call`.
    Q096,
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
}
