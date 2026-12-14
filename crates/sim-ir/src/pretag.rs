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
//! Engine variants are named by their census key (`Q097`..`Q103`, the keys of
//! the Q-SHAPE call-site list); the `Compat*` variants name the five old-name
//! delegations that stay in their home files until every outside call names its
//! own tag.

/// The name of one routed read. Fieldless and `Copy`: passing one costs nothing
/// the optimizer keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreTag {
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
    /// The old-name delegation `Elaborator::expr_is_real` (expr_cast.rs).
    CompatExprIsReal,
    /// The old-name delegation `Elaborator::cast_operand_is_real` (expr_cast.rs).
    CompatCastOperandIsReal,
    /// The old-name delegation `Elaborator::ir_bits_of` (expr_ctx.rs).
    CompatIrBitsOf,
    /// The old-name delegation `Elaborator::trusted_self_width` (expr_ctx.rs).
    CompatTrustedSelfWidth,
    /// The old-name delegation `Elaborator::canonical_self_width` (packed.rs).
    CompatCanonicalSelfWidth,
}
