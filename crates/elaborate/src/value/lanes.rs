//! value/lanes -- a core asked in a named scope, spelled once (ROADMAP §5.2 VAL-2, owner 2026-11-09). See value/mod.rs's head
//! note for the lane table.

use crate::*;

impl Elaborator<'_> {
    /// REG (`fold_self_bits`) asked in the LIVE scope, self-determined: a name resolves through
    /// [`Self::wide_name_bits`] (the module / instance / package tables ; the `is_count` flag is
    /// not read here). The one spelling of the eleven adapters' first fold ; the reading after
    /// it (a truth, an unsigned or i64 value, a width, a `$clog2`, a real) stays in each adapter.
    #[inline]
    pub(crate) fn fold_self_wide(&self, e: &ast::Expr) -> Option<WideBits> {
        fold_self_bits(e, &|n, _| self.wide_name_bits(n))
    }

    /// The i64 reading of a wide fold: `None` past 64 bits or with an x or z bit.
    pub(crate) fn wide_bits_i64((b, w, sg): WideBits) -> Option<i64> {
        if w > 64 || bp_any_unknown(&b, w) {
            return None;
        }
        let raw = b.val.first().copied().unwrap_or(0);
        // ⚠️ Exactly 64 UNSIGNED bits with the top one SET has no i64 reading — the
        // same edge `const_placement_env` documents. Without this the bound
        // `[L64[63:0]:0]` over `64'hFFFF_FFFF_FFFF_FF34` wrapped to a negative and
        // sized a 205-bit net, where the pinned answer (and iverilog's own
        // "verinum::as_long() truncated 64 bits to 63") is to decline.
        if w == 64 && !sg && raw >> 63 == 1 {
            return None;
        }
        Some(coerce_i64_to_width(raw as i64, w, sg))
    }

    /// The parameter value a declaration of at most 64 bits holds; `None` with an x or z bit.
    pub(crate) fn declared_bits_i64(cv: &ir::ConstVal, width: u32, signed: bool) -> Option<i64> {
        if bp_any_unknown(&cv.bits, width) {
            return None;
        }
        let raw = cv.bits.val.first().copied().unwrap_or(0);
        Some(coerce_i64_to_width(raw as i64, width, signed))
    }
}
