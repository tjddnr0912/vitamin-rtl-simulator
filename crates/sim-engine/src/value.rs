//! Runtime 4-state value + the per-bit IEEE-1364 truth-table primitives.
//!
//! Encoding (canonical, identical to `sim_ir::BitPacked` and `vcd-writer`):
//! per-bit two planes `(v,u)`: `(0,0)=0`, `(1,0)=1`, `(0,1)=X`, `(1,1)=Z`.
//! word0 bit0 = LSB. This is load-bearing — a `Value` round-trips to the VCD
//! writer for free via [`Value::into_bitpacked`].
//!
//! Z is treated as X in every operator except `===`/`!==` (and net storage);
//! the per-bit primitives below state their tables over `{0,1,X}` and a Z input
//! (`(1,1)`) folds to X because it has `u=1`.

use sim_ir::BitPacked;

#[inline]
pub(crate) fn nwords(width: u32) -> usize {
    (width as usize).div_ceil(64)
}

/// Mask of valid bits in the most-significant word (handles `width % 64 == 0`).
#[inline]
pub(crate) fn top_mask(width: u32) -> u64 {
    let r = width % 64;
    if width == 0 {
        0
    } else if r == 0 {
        u64::MAX
    } else {
        (1u64 << r) - 1
    }
}

/// Is a store that CHANGED the 64 stored bits of a real-valued element, `old` to `new`
/// (the `val` words; a real holds no x/z), an EVENT?
///
/// IEEE 1800-2017 §9.4.2: an event is a change of VALUE, and footnote 12 makes a
/// `real`'s value an IEEE-754 double, whose equality says `+0.0 == -0.0` — the one
/// pair of different bit patterns that compare equal. So a store that only flips the
/// sign of a zero is a value change and not an event: the bits are stored, continuous
/// assigns and forces reading the net re-evaluate, the dump records it and a `wait`
/// condition is asked again (all the VALUE consumers), but no `@`, `@*`,
/// `always_comb` / `always_latch` or static assertion waiter is satisfied by it.
/// iverilog's rule on all of R03 R06 R07 R11 (and verilator's on the `@` half).
///
/// Every other bit change is an event, NaNs included: a NaN payload or sign change
/// moves the bits of a value that is never `==` anything (iverilog wakes on both), and
/// a store of the same NaN bits is no change at all, which the caller never asks about.
///
/// ONE spelling for every store that can change a real's bits — the engine's and the
/// arena's word stores, their bit-serial twins, the clocking sample, and the heap
/// element compare — so the backends cannot disagree about which store wakes.
/// Keyed on the net being REAL, never on its width or bit pattern: a 64-bit integral
/// net whose sign bit flips over zero is an event (`logic [63:0]`, `longint`).
#[inline]
pub(crate) fn real_bits_change_is_event(old: u64, new: u64) -> bool {
    const SIGN: u64 = 1 << 63;
    !(old ^ new == SIGN && old & !SIGN == 0)
}

/// Are two REAL values (`is_real`, 64 IEEE bits in `val[0]`) the same value? Identical
/// bits, or the signed-zero pair: [`real_bits_change_is_event`]'s one exception, so "a
/// change that is no event" and "the same value" are not spelled twice. Asked by the
/// delayed continuous assignment's IEEE 1800-2017 §10.3.3 steps (b) and (c) for a real
/// destination (`Scheduler::schedule_delayed_cas`).
///
/// ⚠️ Identical NaN bits are the same value here, though a NaN is never `==` in IEEE 754:
/// vita re-decides a delayed rhs on every settle pass, so a NaN that is never "the same"
/// would reschedule itself forever. iverilog reschedules only when an operand changes,
/// which needs per-assign operand tracking (recorded split, ROADMAP Q-NANDCA). The caller
/// checks `is_real` on both sides; an integral value never comes here.
#[inline]
pub(crate) fn real_values_same(a: &Value, b: &Value) -> bool {
    let x = a.val.first().copied().unwrap_or(0);
    let y = b.val.first().copied().unwrap_or(0);
    x == y || !real_bits_change_is_event(x, y)
}

/// The masked word-by-word store a CLOCKING SAMPLE performs, on the raw planes:
/// copy `v`'s words into `val`/`unk` (missing source words read as 0), mask the
/// most-significant word to `m`, and report whether any stored bit moved.
///
/// Extracted because both stores sample — `SimState::commit_clocking_sample` and
/// `NetArena::commit_clocking_sample` — and the two differ only in HOW they reach
/// their planes (a resizable `Vec` pair vs a window into the flat buffer). The
/// masking and the change verdict are the part that must not be spelled twice:
/// a sample whose `changed` verdict differs between backends is a wake the two
/// disagree about, which is invisible to a value compare.
///
/// `val.len() == unk.len()` is the caller's obligation and is the net's word
/// count; the caller also owns the edge bookkeeping (`note_change` +
/// `accumulate_edge`), which is per-store.
#[inline]
pub(crate) fn store_sample_words(val: &mut [u64], unk: &mut [u64], m: u64, v: &Value) -> bool {
    let nw = val.len();
    let mut changed = false;
    for k in 0..nw {
        let mut nv = v.val.get(k).copied().unwrap_or(0);
        let mut nu = v.unk.get(k).copied().unwrap_or(0);
        if k == nw - 1 {
            nv &= m;
            nu &= m;
        }
        if val[k] != nv || unk[k] != nu {
            val[k] = nv;
            unk[k] = nu;
            changed = true;
        }
    }
    changed
}

/// The ≤64-bit resize rule on the RAW PLANES — `Value::resize`'s one-word case with
/// the `Value` taken away, so a caller that already holds two `u64`s can enter the rule
/// a level lower instead of building a `Value` to be allowed to ask.
///
/// Ordering is the general path's, verbatim: read the low word (nothing when the source
/// width is 0), sign-fill `[from_w, to_w)` only when EXTENDING a signed value whose sign
/// bit is 1 or x, then mask to `top_mask(to_w)`.
///
/// `from_w == to_w` is not a special case here and does not need to be: no branch fires
/// and the result is `(v, u) & top_mask(w)` — which is exactly what `Value::resize`'s
/// equal-width early return does through `mask_top` on a one-word value. That is what
/// lets the tier-3 write funnel call this for every width relation it sees.
#[inline]
pub(crate) fn resize_word(v: u64, u: u64, from_w: u32, to_w: u32, signed: bool) -> (u64, u64) {
    let (mut v, mut u) = if from_w == 0 { (0, 0) } else { (v, u) };
    if to_w > from_w && signed && from_w > 0 {
        let bit = from_w - 1;
        let fv = (v >> bit) & 1;
        let fu = (u >> bit) & 1;
        if fv != 0 || fu != 0 {
            let bits = to_w - from_w;
            let mask = if bits >= 64 {
                u64::MAX
            } else {
                ((1u64 << bits) - 1) << from_w
            };
            v = (v & !mask) | (if fv != 0 { u64::MAX } else { 0 } & mask);
            u = (u & !mask) | (if fu != 0 { u64::MAX } else { 0 } & mask);
        }
    }
    let m = top_mask(to_w);
    (v & m, u & m)
}

/// `[C3]` Bit-plane word store for a [`Value`]: **inline** for the ≤128-bit case (two
/// `u64` words, NO heap allocation — the overwhelmingly common RTL width), spilling to a
/// `Vec` only for >128 bits. Once the bit-serial net I/O + shift paths were word-ized,
/// profiling showed `Value` heap allocation became the single dominant cost (~25-30%):
/// every eval intermediate + net read (`from_packed`) allocs two `Vec<u64>`. This rep
/// keeps the ≤128-bit case alloc-free.
///
/// Runtime-only: a `Value` is NEVER serialized or part of the golden `SimIr`/SchemaHash
/// (it bridges to the frozen `BitPacked` via [`Value::into_bitpacked`]/[`Value::from_packed`]),
/// so the representation is free. It `Deref`s to `[u64]`, so the 4-state ops index /
/// slice / iterate it exactly like the old `Vec<u64>`; mutation is via `resize` and
/// `IndexMut` (through `DerefMut`). Equality is BY VALUE (slice contents), NOT by
/// inline-vs-heap variant — `Value` derives `PartialEq`/`Eq` and is compared for
/// `$monitor` change detection, so two equal-valued planes MUST compare equal regardless
/// of representation.
#[derive(Clone)]
pub enum Words {
    /// ≤128 bits: `len ∈ {0,1,2}` valid words held inline (no allocation).
    Inline { w: [u64; 2], len: usize },
    /// >128 bits: heap-backed (the rare wide-arithmetic case).
    Heap(Vec<u64>),
}

impl Words {
    /// `n` words of zero (inline if `n ≤ 2`).
    #[inline]
    pub fn zeros(n: usize) -> Self {
        if n <= 2 {
            Words::Inline { w: [0, 0], len: n }
        } else {
            Words::Heap(vec![0; n])
        }
    }

    /// `n` words of all-ones (caller masks the top partial word). Inline if `n ≤ 2`.
    #[inline]
    pub fn ones(n: usize) -> Self {
        if n <= 2 {
            Words::Inline {
                w: [u64::MAX, u64::MAX],
                len: n,
            }
        } else {
            Words::Heap(vec![u64::MAX; n])
        }
    }

    /// A single-word inline store `[x]` (for the real lane / 1-word constants).
    #[inline]
    pub fn from_word(x: u64) -> Self {
        Words::Inline { w: [x, 0], len: 1 }
    }

    /// Copy `s` into an `n`-word store, zero-padding/truncating to `n` — alloc-free for
    /// `n ≤ 2` (the hot `from_packed` net-read path).
    #[inline]
    pub fn from_slice_padded(s: &[u64], n: usize) -> Self {
        let c = s.len().min(n);
        if n <= 2 {
            let mut w = [0u64; 2];
            w[..c].copy_from_slice(&s[..c]);
            Words::Inline { w, len: n }
        } else {
            let mut v = vec![0u64; n];
            v[..c].copy_from_slice(&s[..c]);
            Words::Heap(v)
        }
    }

    // NOTE: `len()` / `is_empty()` / `get()` / `first()` / `iter()` / indexing are all
    // provided by the `Deref`/`DerefMut` to `[u64]` below — callers use them unchanged.

    /// `Vec::resize` semantics (grow appends `fill`, shrink truncates), promoting inline
    /// → heap when growing past 2 words.
    pub fn resize(&mut self, new_len: usize, fill: u64) {
        match self {
            Words::Inline { w, len } => {
                if new_len <= 2 {
                    for slot in w.iter_mut().take(new_len).skip(*len) {
                        *slot = fill; // grow: write fill into the newly-valid words
                    }
                    *len = new_len;
                } else {
                    let mut v = Vec::with_capacity(new_len);
                    v.extend_from_slice(&w[..*len]);
                    v.resize(new_len, fill);
                    *self = Words::Heap(v);
                }
            }
            Words::Heap(v) => v.resize(new_len, fill),
        }
    }

    /// Consume into a `Vec<u64>` (the `BitPacked` bridge in `into_bitpacked`).
    #[inline]
    pub fn into_vec(self) -> Vec<u64> {
        match self {
            Words::Inline { w, len } => w[..len].to_vec(),
            Words::Heap(v) => v,
        }
    }
}

impl std::ops::Deref for Words {
    type Target = [u64];
    #[inline]
    fn deref(&self) -> &[u64] {
        match self {
            Words::Inline { w, len } => &w[..*len],
            Words::Heap(v) => v,
        }
    }
}

impl std::ops::DerefMut for Words {
    #[inline]
    fn deref_mut(&mut self) -> &mut [u64] {
        match self {
            Words::Inline { w, len } => &mut w[..*len],
            Words::Heap(v) => v,
        }
    }
}

// Equality BY VALUE (slice contents): an inline `[1]` MUST equal a heap `[1]` so
// `Value`'s derived `PartialEq` (used for `$monitor` change detection) is
// representation-independent.
impl PartialEq for Words {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
impl Eq for Words {}

impl std::fmt::Debug for Words {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Debug as the word slice — identical to the old `Vec<u64>` rendering.
        std::fmt::Debug::fmt(&**self, f)
    }
}

/// A runtime 4-state vector. `val`/`unk` are bit-parallel planes, word0 bit0 =
/// LSB, identical encoding to `sim_ir::BitPacked`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value {
    pub val: Words,
    pub unk: Words,
    pub width: u32,
    /// Result signedness (drives sign-extension, `>>>`, relational, `$signed`).
    pub signed: bool,
    /// When true, `val[0]` is `f64::to_bits(x)` and this Value is an IEEE-754
    /// real (64-bit, 2-state, `unk == [0]`). All 4-state paths keep this false.
    pub is_real: bool,
    /// v7 P2-C: a STRING-domain value (width = 8×len packed ASCII, MSB-first).
    /// Sizing bypasses context resizing (like `is_real`) — a dynamic-length
    /// string must never be truncated by a static width; the write funnel
    /// owns the §6.16 string↔packed conversion instead.
    pub is_str: bool,
}

impl Value {
    pub fn zeros(width: u32, signed: bool) -> Self {
        let n = nwords(width).max(1);
        Value {
            val: Words::zeros(n),
            unk: Words::zeros(n),
            width,
            signed,
            is_real: false,
            is_str: false,
        }
    }

    /// All-X of a given width (the canonical "poison" for arith/relational when
    /// an operand has any X/Z).
    pub fn xs(width: u32, signed: bool) -> Self {
        let n = nwords(width).max(1);
        let mut v = Value {
            val: Words::zeros(n),
            unk: Words::ones(n),
            width,
            signed,
            is_real: false,
            is_str: false,
        };
        v.mask_top();
        v
    }

    pub fn one1() -> Self {
        let mut v = Value::zeros(1, false);
        v.val[0] = 1;
        v
    }

    pub fn x1() -> Self {
        let mut v = Value::zeros(1, false);
        v.unk[0] = 1; // (v=0,u=1) = X
        v
    }

    pub fn logic(b: bool) -> Self {
        if b {
            Value::one1()
        } else {
            Value::zeros(1, false)
        }
    }

    /// Build a `Value` from a `BitPacked` of the given width (net/const read). Alloc-free
    /// for ≤128 bits — `from_slice_padded` copies the frozen `BitPacked` words straight
    /// into the inline store (this is the hot net-read path).
    pub fn from_packed(b: &BitPacked, width: u32, signed: bool) -> Self {
        let n = nwords(width).max(1);
        let mut v = Value {
            val: Words::from_slice_padded(&b.val, n),
            unk: Words::from_slice_padded(&b.unk, n),
            width,
            signed,
            is_real: false,
            is_str: false,
        };
        v.mask_top();
        v
    }

    /// Clear bits above `width` in the top word (keep planes canonical). The plane
    /// resizes are GUARDED on length: a `Value` is almost always already exactly
    /// `nwords(width)` words (every constructor / word-parallel op builds it so), and
    /// `mask_top` is on the tail of nearly every Value operation, so skipping the
    /// no-op `resize` (its match + bookkeeping) in the common case is a measured win.
    /// Are the planes exactly `nwords(width)` words with no bits set above `width`
    /// in the top word — i.e. is `mask_top` a no-op on this value?
    ///
    /// The invariant every producer maintains, spelled out so the one consumer that
    /// used to re-establish it (`resize` at equal width) can ASSERT it instead. Only
    /// reached from `debug_assert!`, so it costs nothing in release.
    pub(crate) fn is_canonical(&self) -> bool {
        if self.is_real {
            return true; // a real is 64 IEEE bits and is never bit-masked
        }
        let n = nwords(self.width).max(1);
        if self.val.len() != n || self.unk.len() != n {
            return false;
        }
        let m = top_mask(self.width);
        self.val.get(n - 1).is_none_or(|w| w & !m == 0)
            && self.unk.get(n - 1).is_none_or(|w| w & !m == 0)
    }

    pub(crate) fn mask_top(&mut self) {
        if self.is_real {
            return; // a real is 64 IEEE bits; never bit-mask (would corrupt it).
        }
        let n = nwords(self.width).max(1);
        if self.val.len() != n {
            self.val.resize(n, 0);
        }
        if self.unk.len() != n {
            self.unk.resize(n, 0);
        }
        let m = top_mask(self.width);
        if let Some(last) = self.val.get_mut(n - 1) {
            *last &= m;
        }
        if let Some(last) = self.unk.get_mut(n - 1) {
            *last &= m;
        }
    }

    #[inline]
    pub fn get_vu(&self, i: u32) -> (u64, u64) {
        let w = (i / 64) as usize;
        let s = i % 64;
        let v = self.val.get(w).map_or(0, |x| (x >> s) & 1);
        let u = self.unk.get(w).map_or(0, |x| (x >> s) & 1);
        (v, u)
    }

    #[inline]
    pub fn set_vu(&mut self, i: u32, v: u64, u: u64) {
        let w = (i / 64) as usize;
        let s = i % 64;
        if w >= self.val.len() {
            self.val.resize(w + 1, 0);
            self.unk.resize(w + 1, 0);
        }
        self.val[w] = (self.val[w] & !(1 << s)) | ((v & 1) << s);
        self.unk[w] = (self.unk[w] & !(1 << s)) | ((u & 1) << s);
    }

    /// Any X/Z anywhere within width? Drives arith/relational/`==` poisoning.
    pub fn has_xz(&self) -> bool {
        let n = nwords(self.width);
        for w in 0..n {
            let mask = if w == n - 1 {
                top_mask(self.width)
            } else {
                u64::MAX
            };
            if self.unk.get(w).copied().unwrap_or(0) & mask != 0 {
                return true;
            }
        }
        false
    }

    /// Does at least one bit within width hold 0 or 1? The complement of
    /// "every bit is X or Z", which is NOT `!has_xz()` — a value can carry both
    /// (`00xx`). A real is 2-state, so it always answers `true`.
    ///
    /// One consumer: the time-0 settle's wake filter (`arm_processes` /
    /// `arm_t0`). Measured against iverilog: a continuous driver whose settled
    /// value has NO definite bit (`r + 1` of an unwritten `r`, `~r`, `^r`,
    /// `{1'bz, r}`, `1'bx`, a gate, a delayed `assign #5` still holding its x,
    /// a multi-driver x) wakes no `always @(w)` at time 0, while one with a
    /// definite bit anywhere (`1'b1`, `4'd5`, `r & 4'b0011` = `00xx`,
    /// `{r, 3'b101}`, `{1'bz, 1'b0}`) does. Where iverilog wakes on a
    /// no-definite value it contradicts itself on equal values at the same
    /// time (`2'bxz` wakes, `{r, 1'bz}` = `xz` does not; `{r, 1'bx}` wakes,
    /// `{r, r}` and `2'bxx` do not; `r ? 1'b1 : 1'b0` wakes, `~r` does not),
    /// so there the rule is on the value and iverilog is not the oracle.
    pub fn any_definite(&self) -> bool {
        if self.is_real {
            return true;
        }
        let n = nwords(self.width);
        for w in 0..n {
            let mask = if w == n - 1 {
                top_mask(self.width)
            } else {
                u64::MAX
            };
            if !self.unk.get(w).copied().unwrap_or(0) & mask != 0 {
                return true;
            }
        }
        false
    }

    /// Clean integer value IF IT FITS in u64; `None` on any X/Z (caller
    /// poisons) or when set bits exist above bit 63. Returning the truncated
    /// low word for a wider value let relational/shift/index sites silently
    /// use a wrong small number (P0-4, 2026-06-10 audit) — overflow is now
    /// `None` and every caller decides (saturate, OOR sentinel, or X).
    pub fn to_u64(&self) -> Option<u64> {
        if self.has_xz() {
            return None;
        }
        if self.val.iter().skip(1).any(|&w| w != 0) {
            return None;
        }
        Some(self.val.first().copied().unwrap_or(0) & low_mask(self.width))
    }

    /// Clean integer value IF IT FITS in u128; `None` on any X/Z or when set
    /// bits exist above bit 127 (same no-silent-truncation contract as
    /// `to_u64`). Unsigned arithmetic lane: 128 bits.
    pub fn to_u128(&self) -> Option<u128> {
        if self.has_xz() {
            return None;
        }
        if self.val.iter().skip(2).any(|&w| w != 0) {
            return None;
        }
        let lo = self.val.first().copied().unwrap_or(0) as u128;
        let hi = self.val.get(1).copied().unwrap_or(0) as u128;
        let raw = lo | (hi << 64);
        if self.width >= 128 {
            Some(raw)
        } else {
            Some(raw & ((1u128 << self.width) - 1))
        }
    }

    /// Sign-aware i128 view of the low bits (for signed arith/relational).
    /// Spans the full 128-bit arithmetic lane: a signed 65..=128-bit value
    /// reconstructs its sign from the u128 image (a `signed [99:0]` holding −5
    /// used to fall through `to_u64` → `None` → callers' `unwrap_or(0)` read it
    /// as 0 — adversarial review). Beyond 128 bits (or on any X/Z) → `None`,
    /// the same no-silent-truncation contract as `to_u64`/`to_u128`.
    pub fn to_i128_signed(&self) -> Option<i128> {
        if self.width > 64 {
            let u = self.to_u128()?;
            if self.signed {
                if self.width >= 128 {
                    return Some(u as i128); // exact two's-complement reinterpret
                }
                if (u >> (self.width - 1)) & 1 == 1 {
                    return Some((u | (!0u128 << self.width)) as i128);
                }
                return Some(u as i128);
            }
            return i128::try_from(u).ok();
        }
        let u = self.to_u64()? as i128;
        if self.signed && self.width >= 1 && self.width <= 64 {
            let sign = (self.val.first().copied().unwrap_or(0) >> (self.width - 1)) & 1;
            if sign == 1 {
                return Some(u - (1i128 << self.width));
            }
        }
        Some(u)
    }

    /// Pack into a `BitPacked` of `out_width`, zero/sign-/X-extending or
    /// truncating. Bridge to net writes and the VCD writer.
    pub fn into_bitpacked(self, out_width: u32) -> BitPacked {
        let r = self.resize(out_width);
        BitPacked {
            val: r.val.into_vec(),
            unk: r.unk.into_vec(),
        }
    }

    #[inline]
    /// Resize to `new_width`: signed → sign-extend the MSB *bit value* (X MSB →
    /// X fill); unsigned → zero-extend; shrink → truncate. WORD-PARALLEL: copy the
    /// overlapping low words wholesale (the source is canonical — bits ≥ width are 0 —
    /// so no per-bit boundary clear is needed), sign-fill the high region word-parallel
    /// only when extending a signed value with a set sign bit, then mask the top word.
    pub fn resize(mut self, new_width: u32) -> Value {
        if self.is_real {
            return self; // a real is dimensionless 64-bit; width context is a no-op.
        }
        if new_width == self.width {
            // ⚠️ NOT `mask_top()`. A `Value` is CANONICAL BY CONSTRUCTION — every
            // producer masks on its tail (`from_packed`, `zeros`/`ones`, each
            // word-parallel op, and the two resize paths below), which is the very
            // invariant `mask_top`'s own doc rests on: "a `Value` is almost always
            // already exactly `nwords(width)` words". A SAME-WIDTH resize therefore
            // re-establishes something that already holds — and that is not free.
            // Measured on `bench/keccak` (release+symbols, `/usr/bin/sample`):
            // `mask_top` was 15.9% of the run with 40.6% of it attributed to THIS
            // call, and dropping it is −11.1% on keccak_f_arr and −13.2% on
            // keccak_f, with keccak_f_flat and picorv32 unchanged (best-of-5,
            // PRE/POST interleaved — a sequential A-then-B layout reported a fake
            // +12.5% on picorv32).
            // ⚠️ The 6.5% attribution and the 11–13% win are TWO measurements, not
            // one: a sampler's self time counts only cycles inside `mask_top`, and
            // removing a `&mut self` call also stops the `Value` escaping, so the
            // caller can keep it in registers instead of spilling both planes
            // around the call. That is the likely rest of the gap and it is
            // THEORY — the A/B wall clock is the result; the profile percentage is
            // only what pointed at it.
            //
            // ⚠️⚠️ The `debug_assert` is the PROOF OBLIGATION, not decoration. Every
            // other `mask_top` call site is a producer establishing the invariant;
            // this was the one consumer re-checking it, so removing it moves the
            // burden onto the producers — and the assert is what makes a future
            // producer that forgets fail LOUDLY in debug and CI (both run the dev
            // profile) rather than reaching here unnoticed.
            // ⚠️ Note which way the risk points: release is unaffected (every
            // consumer indexes by `nwords(net width)`, so extra words are absorbed),
            // so a violation shows up as a DEBUG abort on a design release runs
            // correctly — the worst split to debug, and the reason the fix belongs
            // at the producer.
            // ⚠️⚠️ "The 5,812-test suite never fired it" is a COVERAGE statement, not
            // a proof, and the adversarial review proved that by finding a producer
            // no test exercised: `$realtobits` stamped `width = 64` onto planes
            // sized for its argument, so `$realtobits(<128-bit>)` panicked here.
            // Fixed at that producer; the lesson is that a removed defensive check
            // needs a PRODUCER CENSUS, not just a green suite.
            debug_assert!(
                self.is_canonical(),
                "resize at equal width received a non-canonical Value (width {}, val {} words, unk {} words)",
                self.width,
                self.val.len(),
                self.unk.len(),
            );
            // §6.16: a resize is a conversion to a PACKED width, so the result is
            // bits — the two paths below already drop `is_str`, and this one has to
            // drop it for the same reason rather than because the width happened to
            // change. Keeping it here was a real divergence, not a nicety: three
            // module write lanes store the whole `Value` (`class_field_write`,
            // `coerce_dyn_elem`, `assoc_write`) instead of bits, and their own
            // `resize_keep_sign` short-circuits on the flag — so a 4-byte string
            // into a signed 32-bit class field read back UNSIGNED (4042388211 for
            // -252579085) at module scope, at exit 0. Found by the S3a round-5
            // soundness review, after the frame side had been fixed and made the
            // two disagree.
            self.is_str = false;
            return self;
        }
        // ONE-WORD FAST PATH. Both widths fit a single word, which is the overwhelmingly
        // common case in RTL (32-bit datapaths resized to 1 for a condition, to 5 for a
        // shift amount, and so on). The general path below builds two fresh `Words`,
        // copies through a bounds-checked loop, calls `fill_bits`, and then calls
        // `mask_top` — all to move one u64 pair.
        //
        // §4.5.278 tried a fast path here and measured ZERO gain, then discarded it. That
        // measurement was taken on a 64-bit synthetic benchmark where `new_width ==
        // self.width` almost always, so the early return above already caught it and the
        // slow path was barely reached. A real 32-bit design resizes constantly.
        //
        // Every step below mirrors the general path exactly, in the same order:
        // copy the low word (nothing when the source width is 0), sign-fill
        // `[self.width, new_width)` only when EXTENDING a signed value whose sign bit is
        // 1 or x, then mask to `top_mask(new_width)`. `is_str` is dropped, as it is
        // there. Locked by `resize_fast_path_matches_general`.
        if self.width <= 64 && new_width <= 64 {
            let (v, u) = resize_word(
                self.val.first().copied().unwrap_or(0),
                self.unk.first().copied().unwrap_or(0),
                self.width,
                new_width,
                self.signed,
            );
            let mut val = Words::zeros(1);
            let mut unk = Words::zeros(1);
            val[0] = v;
            unk[0] = u;
            return Value {
                val,
                unk,
                width: new_width,
                signed: self.signed,
                is_real: false,
                is_str: false,
            };
        }
        let n = nwords(new_width).max(1);
        let copy_w = nwords(self.width.min(new_width)).min(n);
        let mut val = Words::zeros(n);
        let mut unk = Words::zeros(n);
        for k in 0..copy_w {
            val[k] = self.val.get(k).copied().unwrap_or(0);
            unk[k] = self.unk.get(k).copied().unwrap_or(0);
        }
        if new_width > self.width && self.signed && self.width > 0 {
            let (fv, fu) = self.get_vu(self.width - 1);
            if fv != 0 || fu != 0 {
                fill_bits(&mut val, &mut unk, self.width, new_width, fv, fu);
            }
        }
        let mut out = Value {
            val,
            unk,
            width: new_width,
            signed: self.signed,
            is_real: false,
            is_str: false,
        };
        out.mask_top();
        out
    }

    /// WORD-PARALLEL logical/arithmetic right shift by `amt`, preserving width `w`; the
    /// vacated top `min(amt,w)` bits are filled with `(fv,fu)` (arith → MSB sign bit,
    /// logical → 0). Both planes shift identically; bit-exact with the per-bit form
    /// (locked by `shift_word_vs_bit_parity`).
    pub fn shr_fill(&self, amt: u64, w: u32, fv: u64, fu: u64) -> Value {
        let n = nwords(w).max(1);
        let mut val = Words::zeros(n);
        let mut unk = Words::zeros(n);
        if amt < w as u64 {
            let q = (amt / 64) as usize;
            let r = (amt % 64) as u32;
            for k in 0..n {
                let lo_v = self.val.get(k + q).copied().unwrap_or(0);
                let lo_u = self.unk.get(k + q).copied().unwrap_or(0);
                if r == 0 {
                    val[k] = lo_v;
                    unk[k] = lo_u;
                } else {
                    let hi_v = self.val.get(k + q + 1).copied().unwrap_or(0);
                    let hi_u = self.unk.get(k + q + 1).copied().unwrap_or(0);
                    val[k] = (lo_v >> r) | (hi_v << (64 - r));
                    unk[k] = (lo_u >> r) | (hi_u << (64 - r));
                }
            }
        }
        // Fill the vacated top bits [w-amt, w) (or all of [0,w) when amt ≥ w). Logical
        // (fv=fu=0) needs no fill — the shift already brought zeros in.
        if fv != 0 || fu != 0 {
            let lo = (w as u64).saturating_sub(amt).min(w as u64) as u32;
            fill_bits(&mut val, &mut unk, lo, w, fv, fu);
        }
        let mut out = Value {
            val,
            unk,
            width: w,
            signed: self.signed,
            is_real: false,
            is_str: false,
        };
        out.mask_top();
        out
    }

    /// WORD-PARALLEL left shift by `amt`, growing the result to width `grow_w` (the
    /// caller's lossless-growth policy); vacated low bits are 0. Bit-exact with the
    /// per-bit form (locked by `shift_word_vs_bit_parity`).
    pub fn shl_grow(&self, amt: u64, grow_w: u32) -> Value {
        let n = nwords(grow_w).max(1);
        let mut val = Words::zeros(n);
        let mut unk = Words::zeros(n);
        if amt < grow_w as u64 {
            let q = (amt / 64) as usize;
            let r = (amt % 64) as u32;
            for k in 0..n {
                let lo_v = if k >= q {
                    self.val.get(k - q).copied().unwrap_or(0)
                } else {
                    0
                };
                let lo_u = if k >= q {
                    self.unk.get(k - q).copied().unwrap_or(0)
                } else {
                    0
                };
                if r == 0 {
                    val[k] = lo_v;
                    unk[k] = lo_u;
                } else {
                    let bv = if k > q {
                        self.val.get(k - q - 1).copied().unwrap_or(0)
                    } else {
                        0
                    };
                    let bu = if k > q {
                        self.unk.get(k - q - 1).copied().unwrap_or(0)
                    } else {
                        0
                    };
                    val[k] = (lo_v << r) | (bv >> (64 - r));
                    unk[k] = (lo_u << r) | (bu >> (64 - r));
                }
            }
        }
        let mut out = Value {
            val,
            unk,
            width: grow_w,
            signed: self.signed,
            is_real: false,
            is_str: false,
        };
        out.mask_top();
        out
    }

    /// `resize` but extension policy follows the *combined* signedness (only
    /// sign-extend when context-signed, per IEEE 1364-2001 §4.5).
    #[inline]
    pub fn resize_keep_sign(mut self, w: u32, ctx_signed: bool) -> Value {
        if self.is_real {
            return self; // FIRST: before any `.signed` mutation — a real is width/sign-free.
        }
        if self.is_str {
            // v7: a string's width is its DYNAMIC length — context sizing
            // never truncates it; the write funnel owns §6.16 conversion.
            return self;
        }
        // EQUAL WIDTH — what every whole-net read at its own width takes, and what this
        // function was paying three `Value` moves for: one INTO `resize`, one back out of
        // it, and one out of here. A `Value` is 72 bytes, so at this width the moves ARE
        // the cost: the arm they reach does no plane arithmetic at all.
        //
        // ⚠️ Not a second spelling of the rule — it is the old path with the call taken
        // away, and the collapse is EXACT rather than usually-exact. Reaching here
        // guarantees `!is_real` and `!is_str` (both returned above), so over all six
        // fields:
        //
        //   val / unk / width   `resize`'s equal-width arm returns `self` untouched.
        //   signed              was `(signed && ctx)` and then, UNCONDITIONALLY,
        //                       `out.signed = ctx` — so the first write is dead, and
        //                       nothing reads `signed` between them (`resize` consults it
        //                       only to sign-fill, which needs an extension).
        //   is_real             false on both paths; neither writes it.
        //   is_str              false already, so `resize`'s `is_str = false` was a no-op.
        //
        // ⚠️ The `is_str = false` below is therefore DEAD — kept because it mirrors
        // `resize`'s own arm, so the two read alike, and because it is what makes the
        // `is_str` early return above load-bearing rather than incidental: reorder those
        // returns and this line starts doing work. `a_same_width_keep_sign_matches_the_old_path`
        // pins that.
        //
        // It also inherits `resize`'s proof obligation: a `Value` is canonical BY
        // CONSTRUCTION, so this re-establishes nothing — and the assert is what makes a
        // producer that forgets fail loudly in debug instead of reaching here unnoticed
        // (§4.5.368 removed a `mask_top` on that same argument and an adversarial review
        // then found a producer that violated it).
        if w == self.width {
            debug_assert!(
                self.is_canonical(),
                "resize_keep_sign at equal width received a non-canonical Value \
                 (width {}, val {} words, unk {} words)",
                self.width,
                self.val.len(),
                self.unk.len(),
            );
            self.signed = ctx_signed;
            self.is_str = false;
            return self;
        }
        self.signed = self.signed && ctx_signed;
        let mut out = self.resize(w);
        out.signed = ctx_signed;
        out
    }

    /// IEEE 1800-2017 §6.16 integral -> string CONVERSION — the ONE rule every
    /// integral-to-string crossing shares: the implicit `string s = <integral>`
    /// assignment, a string formal bound to an integral actual, a string queue /
    /// dynamic-array element store, a string-vs-integral compare, and the explicit
    /// `string'(e)` cast (`SysFuncId::StrCast`).
    ///
    /// Two differences from [`Value::to_str_bytes`], which is the PACKED-ASCII
    /// SURFACE rule (`%s` rendering, `$fopen` names, `$sscanf` sources) and must
    /// keep answering as it does:
    /// * EVERY 0x00 byte is dropped, not only the leading width padding.
    /// * An UNKNOWN bit reads 0. vita packs `z` as val=1/unk=1 and `x` as
    ///   val=0/unk=1, so `val & !unk` is the only reading that answers 0 for both.
    ///
    /// A value that is ALREADY a string (`is_str`) is returned unconverted: §6.16
    /// converts an INTEGRAL operand, and a string's own bytes (which `$fgets` can
    /// fill from a file) are content, not packing.
    ///
    /// Measured on iverilog 13 + verilator 5.052, both agreeing (designs
    /// `c01`/`c11`/`c13`/`c15`):
    /// `24'h610062` -> "ab" len 2, `24'h616200` -> "ab" len 2,
    /// `24'h006162` -> "ab" len 2, `0` -> "" len 0, `7'h61` -> "a" len 1,
    /// `64'h6162636465666768` -> "abcdefgh" len 8,
    /// `72'h616263646566676869` -> "abcdefghi" len 9, `-8'sd1` -> one 0xFF byte,
    /// and `16'h61zz` with `[3:0] = 4'bxxxx` -> "a" len 1. Before this, vita kept
    /// the interior/trailing NULs (len 3) and read the all-unknown byte as 0xF0
    /// (len 2) — a two-oracle silent-wrong on the whole funnel.
    /// The bytes a STRING DESTINATION stores for this value — the one rule every string
    /// store shares: a whole `string` variable, a string container element, a string
    /// frame slot (a task's `output string`, a string function's return), and a string
    /// formal bound to an actual. An integral or string value is [`Self::to_sv_string_bytes`];
    /// a REAL is first an integer (§6.12.2 — rounded, at 64 signed bits) and then those
    /// bytes, so `16706.0` stores "AB" and `-1.5` the eight bytes of −2.
    ///
    /// ⚠️ Five stores used to spell this, and only the container-element one converted a
    /// real: the others took the bytes of the IEEE-754 word (`s = 65.4` was
    /// `405059999999999a` on native; a string function's `f = 16706.0`, a string formal
    /// bound to `16706.0` and a task's string output were `40d05080` on every backend)
    /// or, on the engine's module store, a value already squeezed to the string net's one
    /// bit (`01`). verilator's element lane agrees with this rule; its whole-variable lane
    /// keeps only the low byte (`"B"` for 16706.0) and so contradicts itself.
    ///
    /// Not the `string'(…)` cast's rule: that spelling is loud on a real (ROADMAP §2).
    pub fn string_store_bytes(&self) -> Vec<u8> {
        if self.is_real {
            return coerce_assign(false, self.clone(), 64, true).to_sv_string_bytes();
        }
        self.to_sv_string_bytes()
    }

    pub fn to_sv_string_bytes(&self) -> Vec<u8> {
        if self.is_str {
            return self.to_str_bytes();
        }
        let nbytes = (self.width as usize).div_ceil(8);
        let mut out = Vec::with_capacity(nbytes);
        for bi in (0..nbytes).rev() {
            let bit = bi * 8;
            let v = self.val.get(bit / 64).copied().unwrap_or(0) >> (bit % 64);
            let u = self.unk.get(bit / 64).copied().unwrap_or(0) >> (bit % 64);
            let byte = (v & !u) as u8;
            if byte != 0 {
                out.push(byte);
            }
        }
        out
    }

    /// v7 P2-C: the byte string a value DENOTES as PACKED ASCII: the packed bytes
    /// MSB-first with LEADING NULs stripped (interior NULs kept). X/Z bits read
    /// through the value plane (2-state collapse).
    ///
    /// NOT the §6.16 conversion — see [`Value::to_sv_string_bytes`] for that, and
    /// do not merge the two: `$display("%s", 24'h610062)` prints `a b` (the NUL
    /// renders as a space) on iverilog, verilator AND vita, while
    /// `string s = 24'h610062; s.len()` is 2 on both oracles.
    pub fn to_str_bytes(&self) -> Vec<u8> {
        let nbytes = (self.width as usize).div_ceil(8);
        let mut out = Vec::with_capacity(nbytes);
        let mut started = false;
        for bi in (0..nbytes).rev() {
            let bit = bi * 8;
            let byte = (self.val.get(bit / 64).copied().unwrap_or(0) >> (bit % 64)) as u8;
            if !started && byte == 0 {
                continue;
            }
            started = true;
            out.push(byte);
        }
        out
    }

    /// v7 P2-C: build a STRING-domain value from raw bytes (8×len packed,
    /// MSB-first; empty ⇒ a width-8 zero that renders/strips back to "").
    pub fn from_str_bytes(bytes: &[u8]) -> Value {
        let w = ((bytes.len() as u32) * 8).max(8);
        let mut v = Value::zeros(w, false);
        for (i, &b) in bytes.iter().rev().enumerate() {
            let bit = i * 8;
            v.val[bit / 64] |= (b as u64) << (bit % 64);
        }
        v.is_str = true;
        v
    }

    /// Build a real Value from an f64. width=64, signed=true, unk=0, is_real.
    pub fn from_f64(x: f64) -> Value {
        Value {
            val: Words::from_word(x.to_bits()),
            unk: Words::zeros(1),
            width: 64,
            signed: true,
            is_real: true,
            is_str: false,
        }
    }

    /// The REAL value of an INTEGRAL `Value` of any width, honoring signedness, with
    /// each x/z bit read as 0 (IEEE §6.12.2) and the set bits added LSB first, as
    /// iverilog converts: [`sim_ir::mw::int_to_real`], the one int→real conversion this
    /// engine and the elaborate-time constant domain share. `None` only at width 0.
    pub fn integral_to_f64(&self) -> Option<f64> {
        if self.width == 0 {
            return None;
        }
        Some(sim_ir::mw::int_to_real(
            &self.val,
            &self.unk,
            self.width,
            self.signed,
        ))
    }

    /// Decode to f64: a real reinterprets `val[0]`; an integral value CONVERTS
    /// ([`Self::integral_to_f64`]: §6.12.2, each x/z bit read as 0, any width). Every
    /// int→real crossing in the engine reads this — the assignment conversion
    /// (`coerce_assign`), a real operator's integral operand, a ternary's integral arm,
    /// `$itor` / `real'()`, the real math functions, `$rtoi`, `%f`/`%e`/`%g` — so they
    /// cannot disagree. It used to answer `None` for any x/z bit and for a value past
    /// 128 bits, which every caller read as 0.0: `real r = 4'bx011` was 0.0 where
    /// iverilog and sv2v → iverilog give 3.0. `None` only at width 0.
    pub fn to_f64(&self) -> Option<f64> {
        if self.is_real {
            return Some(f64::from_bits(self.val[0]));
        }
        self.integral_to_f64()
    }

    /// Build an INTEGER (is_real=false) Value of `width` bits from an i128,
    /// masked to width with two's-complement wrap. Constructor the real→int
    /// coercion and `$rtoi` need. Keeps the low `width` bits of `i`'s two's-
    /// complement image; `signed` only stamps the result's sign flag.
    pub fn from_i128(i: i128, width: u32, signed: bool) -> Value {
        let mut v = Value::zeros(width.max(1), signed);
        let bits = i as u128; // reinterpret two's-complement bit image
                              // Words at or above the i128's own 128 bits are the SIGN FILL — that is
                              // what extending a two's-complement image means, and iverilog agrees
                              // (`reg [191:0] n; n = -3.0;` → `ffff…fffd`).
                              //
                              // This used to shift `bits` by `w * 64` unconditionally, so a width ≥129
                              // shifted a u128 by ≥128: a debug PANIC, and in release the shift wraps to
                              // `>> 0` and REPLICATES word 0 into every word above 128 — a wrong value
                              // with `errors=0` (`reg [191:0] p; p = 3.0;` printed
                              // `…0003_0000000000000000_0000000000000003`). Reachable through
                              // `real_to_int_round`, the only variable-width caller: every other call
                              // site passes a literal 32.
        let fill = if i < 0 { u64::MAX } else { 0 };
        let words = (width as usize).div_ceil(64);
        for w in 0..words.min(v.val.len()) {
            v.val[w] = if w < 2 {
                (bits >> (w * 64)) as u64
            } else {
                fill
            };
        }
        v.width = width;
        v.mask_top(); // is_real=false so mask_top applies (clears bits above width)
        v
    }
}

/// real → int assignment coercion (IEEE 1800 §6.12.2): ROUND half-away-from-zero,
/// then the low `width` bits of the rounded integer's two's-complement image —
/// EXACT for every finite f64, at every width.
///
/// It used to be `r as i128`, which SATURATES at |x| ≥ 2^127: `real rv = 1.0e40;
/// byte b = rv;` stored `ff` (both oracles `00` — the low 8 bits of 10^40 are
/// zero), `int'(rv)` was `ffffffff` against `00000000`, and a `[191:0]` target
/// held `…7fff…` where both oracles hold the exact `…1d6329f1c35ca5000…`. A
/// rounded f64 that large is an integer `m · 2^e` with a 53-bit `m`, so its bit
/// image is one shifted word pair, negated in two's complement for a negative
/// value (`-1.0e40` into `[191:0]` is `ffff…e29cd60e3ca35b000…` in both oracles).
///
/// ±inf and NaN have no integer. verilator stores 0 and iverilog stores all-x
/// (an oracle split, ROADMAP §2); this stores 0, which keeps the `RealToInt`
/// node's "never unknown" premise that elaborate's `expr_may_be_unknown` rests
/// on.
pub(crate) fn real_to_int_round(x: f64, width: u32, signed: bool) -> Value {
    let width = width.max(1);
    if !x.is_finite() {
        return Value::zeros(width, signed);
    }
    let r = x.round(); // Rust f64::round = round-half-away-from-zero
    if r.abs() < 170141183460469231731687303715884105728.0 {
        // |r| < 2^127: the i128 image is exact.
        return Value::from_i128(r as i128, width, signed);
    }
    // |r| ≥ 2^127: `r = ±m · 2^e` with the hidden bit in `m` and `e ≥ 75`, so the
    // magnitude is `m` placed at bit `e` — no fraction, no rounding left to do.
    let bits = r.to_bits();
    let neg = (bits >> 63) == 1;
    let e = ((bits >> 52) & 0x7ff) as u32 - 1075;
    let m = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let mut v = Value::zeros(width, signed);
    let words = v.val.len();
    let (wi, sh) = ((e / 64) as usize, e % 64);
    if wi < words {
        v.val[wi] |= m << sh;
    }
    if sh != 0 && wi + 1 < words {
        v.val[wi + 1] |= m >> (64 - sh);
    }
    if neg {
        // Two's complement at `width`: invert every word and add one with carry.
        let mut carry = true;
        for w in 0..words {
            let (s, c) = (!v.val[w]).overflowing_add(carry as u64);
            v.val[w] = s;
            carry = c;
        }
    }
    v.mask_top();
    v
}

/// The net a WHOLE-NET lvalue names, or `None` when the destination is a
/// bit/part-select or a concatenation.
///
/// This is the shape question the real↔int coercion asks, and it is a rule
/// about the LVALUE, not about either store — which is why it lives here and
/// both write funnels call it. IEEE 1364 §6.2 makes `r[i]`/`r[hi:lo]` illegal
/// at elaborate, so a real destination can only ever be this shape.
///
/// ⚠️ `word` is deliberately NOT part of the test: an ELEMENT of `real m[0:3]`
/// is itself a real, and excluding `word.is_some()` would send `m[2] = 5` down
/// the integer arm. (The plain-scalar FAST paths do exclude it, for their own
/// reason — they bake a single offset.)
pub(crate) fn whole_net_dest(lhs: &sim_ir::Lvalue) -> Option<u32> {
    match lhs.chunks.as_slice() {
        [c] if matches!(c.kind, sim_ir::SelKind::Bit)
            && c.offset.is_none()
            && c.width.is_none() =>
        {
            Some(c.net)
        }
        _ => None,
    }
}

/// The real↔int conversion a write of `value` to `lhs` applies before the store
/// resizes it to the lvalue width: [`coerce_assign`] with its integer destination
/// read off the lvalue — one chunk rounds at that chunk's NET width and sign (so
/// `x[3] = 1.5` rounds at the net's 32 bits and the resize takes bit 0), a
/// concatenation at the total lvalue width, unsigned.
///
/// The two store-dependent facts arrive as arguments: `dest_is_real` (the store's
/// [`whole_net_dest`] plus its own "is this net real") and the net's width and sign;
/// `concat_w` is lazy, because this is the hot write funnel and only the round arm of
/// a multi-chunk write needs the chunk walk. ONE spelling for the engine store
/// (`State::assign_conversion`), the tier-3 arena (`NetArena::write_lvalue`) and, through
/// the engine's, the delayed continuous assignment's decision (`State::store_image`).
#[inline]
pub(crate) fn assign_conversion(
    lhs: &sim_ir::Lvalue,
    value: Value,
    dest_is_real: bool,
    net_int: impl FnOnce(u32) -> (u32, bool),
    concat_w: impl FnOnce() -> u32,
) -> Value {
    if !(dest_is_real || value.is_real) {
        return value;
    }
    let (w, signed) = match lhs.chunks.as_slice() {
        [c0] => net_int(c0.net),
        _ => (concat_w(), false),
    };
    coerce_assign(dest_is_real, value, w, signed)
}

/// real↔int ASSIGNMENT coercion (IEEE 1364 §6.2) — the whole 2×2 matrix, in
/// one spelling.
///
/// `int_w`/`int_signed` describe the INTEGER destination and are consulted by
/// the round arm alone; the caller computes them from its own store, which is
/// the only store-dependent part of this rule.
///
/// A6 extracted this. The engine had all four arms and tier-3 had one (the
/// real→int round, mirrored by hand in S1c because a real VALUE can reach an
/// integer destination with no real NET anywhere). Admitting `NetKind::Real`
/// makes the other two reachable on both sides at once, and two spellings of
/// "what does `real r; r = 5;` store" is exactly the shape that goes silently
/// wrong: the integer arm would put the bit pattern 5 where 5.0 belongs.
pub(crate) fn coerce_assign(
    dest_is_real: bool,
    value: Value,
    int_w: u32,
    int_signed: bool,
) -> Value {
    match (dest_is_real, value.is_real) {
        // real net ← real value: store verbatim (already 64 IEEE bits).
        (true, true) => value,
        // real net ← integer value (int→real CONVERT, §6.12.2: x/z bits read as 0).
        (true, false) => Value::from_f64(value.to_f64().unwrap_or(0.0)),
        // integer net ← real value (real→int ASSIGNMENT: ROUND half-away).
        (false, true) => real_to_int_round(value.to_f64().unwrap_or(0.0), int_w.max(1), int_signed),
        // integer net ← integer value: unchanged legacy path.
        (false, false) => value,
    }
}

/// Set bits `[lo, hi)` of the plane pair to the constant 4-state bit `(fv,fu)`,
/// word-parallel (used for sign-extension fill in `resize`/`shr_fill`). `fv`/`fu` are
/// 0/1 flags; each is broadcast across the affected lanes.
fn fill_bits(val: &mut [u64], unk: &mut [u64], lo: u32, hi: u32, fv: u64, fu: u64) {
    if lo >= hi {
        return;
    }
    let fvw = if fv != 0 { u64::MAX } else { 0 };
    let fuw = if fu != 0 { u64::MAX } else { 0 };
    let mut i = lo;
    while i < hi {
        let w = (i / 64) as usize;
        let s = i % 64;
        let end = (((w as u32) + 1) * 64).min(hi); // end of this word's fill region
        let bits = end - i;
        let mask = if bits >= 64 {
            u64::MAX
        } else {
            ((1u64 << bits) - 1) << s
        };
        if let Some(slot) = val.get_mut(w) {
            *slot = (*slot & !mask) | (fvw & mask);
        }
        if let Some(slot) = unk.get_mut(w) {
            *slot = (*slot & !mask) | (fuw & mask);
        }
        i = end;
    }
}

impl Value {
    /// Zero `w` bits of BOTH planes starting at bit `lo`, word-parallel. The
    /// window-clear half of `eval_core::replace_bits`; `fill_bits` already owns
    /// the word arithmetic, so this is that function with a zero fill.
    #[inline]
    pub(crate) fn clear_bits(&mut self, lo: u32, w: u32) {
        fill_bits(&mut self.val, &mut self.unk, lo, lo.saturating_add(w), 0, 0);
    }
}

/// Low mask over `width` bits in a single u64 (width ≤ 64 usage).
#[inline]
pub(crate) fn low_mask(width: u32) -> u64 {
    if width >= 64 {
        u64::MAX
    } else if width == 0 {
        0
    } else {
        (1u64 << width) - 1
    }
}

// ── word-parallel 4-state primitives (64 bits at once) ─────────────────────
//
// These compute the result (val, unk) plane WORDS for 64 independent 4-state bits
// in one branchless pass, replacing the per-bit `and1`/`or1`/… fold inside the hot
// element-wise paths. Encoding (per bit): 0=(v0,u0), 1=(v1,u0), X=(v0,u1),
// Z=(v1,u1); `unk` (u) is the "not definite" mask, so Z behaves as X in
// expressions (IEEE 1364 §4). Derivation is verified bit-for-bit against the
// per-bit tables by `word_vs_bit_parity` below.
//
// NOTE on width: callers MUST mask the result's last partial word to the valid
// bit count — `not_w`/`xnor_w` set the high "0&0" region to 1 (`!0 & !0`), which
// would corrupt bits ≥ width if left unmasked. `and_w`/`or_w`/`xor_w` already
// yield 0 there, but masking uniformly is cheap and keeps the value canonical.

/// Word AND: 0 where either is definite-0; 1 where both definite-1; else X.
#[inline]
pub(crate) fn and_w(av: u64, au: u64, bv: u64, bu: u64) -> (u64, u64) {
    let known0 = (!au & !av) | (!bu & !bv);
    let known1 = (!au & av) & (!bu & bv);
    (known1, !known0 & !known1)
}

/// Word OR: 1 where either is definite-1; 0 where both definite-0; else X.
#[inline]
pub(crate) fn or_w(av: u64, au: u64, bv: u64, bu: u64) -> (u64, u64) {
    let known1 = (!au & av) | (!bu & bv);
    let known0 = (!au & !av) & (!bu & !bv);
    (known1, !known1 & !known0)
}

/// Word XOR: X where either is unknown; else val xor.
#[inline]
pub(crate) fn xor_w(av: u64, au: u64, bv: u64, bu: u64) -> (u64, u64) {
    let ru = au | bu;
    ((av ^ bv) & !ru, ru)
}

/// Word XNOR: X where either is unknown; else NOT(val xor).
#[inline]
pub(crate) fn xnor_w(av: u64, au: u64, bv: u64, bu: u64) -> (u64, u64) {
    let ru = au | bu;
    (!(av ^ bv) & !ru, ru)
}

/// Word NOT: X where unknown; else bit-complement of the definite value.
#[inline]
pub(crate) fn not_w(av: u64, au: u64) -> (u64, u64) {
    (!av & !au, au)
}

// ── per-bit 4-state reference truth tables (test oracles) ──────────────────
//
// The hot paths use the word-parallel `*_w` forms above; these explicit per-bit
// tables remain as the readable spec that `word_vs_bit_parity` checks `*_w`
// against (so a future formula edit can't silently drift). `not1` is also the
// non-test result inverter for the N-form reductions.

/// One-bit AND: any definite 0 → 0; both definite 1 → 1; else (x/z, no 0) → X.
#[cfg(test)]
#[inline]
pub(crate) fn and1(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    let a0 = a.1 == 0 && a.0 == 0;
    let b0 = b.1 == 0 && b.0 == 0;
    if a0 || b0 {
        return (0, 0);
    }
    if a.1 != 0 || b.1 != 0 {
        return (0, 1);
    }
    (1, 0)
}

/// One-bit OR: any definite 1 → 1; both definite 0 → 0; else (x/z, no 1) → X.
#[cfg(test)]
#[inline]
pub(crate) fn or1(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    let a1 = a.1 == 0 && a.0 == 1;
    let b1 = b.1 == 0 && b.0 == 1;
    if a1 || b1 {
        return (1, 0);
    }
    if a.1 != 0 || b.1 != 0 {
        return (0, 1);
    }
    (0, 0)
}

/// One-bit XOR: any x/z operand → X; else val xor.
#[cfg(test)]
#[inline]
pub(crate) fn xor1(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    if a.1 != 0 || b.1 != 0 {
        return (0, 1);
    }
    ((a.0 ^ b.0) & 1, 0)
}

/// One-bit NOT: ~x = x; ~0 = 1; ~1 = 0.
#[inline]
pub(crate) fn not1(a: (u64, u64)) -> (u64, u64) {
    if a.1 != 0 {
        return (0, 1);
    }
    ((!a.0) & 1, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every width that exercises a different top-word shape: sub-word, exactly one
    /// word, spilling into a second, exactly two, and heap-backed.
    const CANON_WIDTHS: &[u32] = &[1, 7, 8, 31, 32, 33, 63, 64, 65, 96, 127, 128, 129, 192, 200];

    // ── The canonical-`Value` invariant (§4.5.368) ────────────────────────────
    //
    // `resize` at EQUAL width used to call `mask_top`, i.e. re-establish an
    // invariant every producer already maintains — a measured 6.5% of a keccak run.
    // It now ASSERTS instead, which moves the burden onto the producers. These
    // tests are the half of the proof that does not depend on running the whole
    // simulation suite: they check the invariant at each producer family directly,
    // so a future producer that forgets is caught even if no design exercises it.

    #[test]
    fn every_constructor_produces_a_canonical_value() {
        for &w in CANON_WIDTHS {
            for signed in [false, true] {
                assert!(
                    Value::zeros(w, signed).is_canonical(),
                    "zeros({w},{signed})"
                );
                assert!(Value::xs(w, signed).is_canonical(), "xs({w},{signed})");
            }
        }
    }

    #[test]
    fn from_packed_canonicalises_dirty_high_bits() {
        // The producer that most needs `mask_top`: raw storage words whose bits
        // above `width` are set. Without the mask the invariant would be false at
        // birth, and the assert in `resize` would be the thing that noticed.
        for &w in CANON_WIDTHS {
            let n = (w as usize).div_ceil(64).max(1);
            let dirty = sim_ir::BitPacked {
                val: vec![u64::MAX; n],
                unk: vec![u64::MAX; n],
            };
            let v = Value::from_packed(&dirty, w, false);
            assert!(v.is_canonical(), "from_packed all-ones at width {w}");
            assert_eq!(v.width, w);
        }
    }

    #[test]
    fn a_same_width_resize_preserves_the_invariant_and_the_bits() {
        // The arm this slice changed: a value-preserving no-op on the bits.
        for &w in CANON_WIDTHS {
            let n = (w as usize).div_ceil(64).max(1);
            let src = sim_ir::BitPacked {
                val: vec![0xA5A5_5A5A_DEAD_BEEFu64; n],
                unk: vec![0; n],
            };
            let before = Value::from_packed(&src, w, false);
            let after = before.clone().resize(w);
            assert!(after.is_canonical(), "resize(={w}) result canonical");
            assert_eq!(after.width, w, "width unchanged");
            for i in 0..w {
                assert_eq!(before.get_vu(i), after.get_vu(i), "bit {i} at width {w}");
            }
        }
    }

    #[test]
    fn resizing_to_another_width_also_lands_canonical() {
        // Both the one-word fast path and the general path, both directions, both
        // signs — so a future change to either cannot leave a dirty top word for
        // the equal-width arm to inherit.
        for &from in CANON_WIDTHS {
            for &to in CANON_WIDTHS {
                for signed in [false, true] {
                    let n = (from as usize).div_ceil(64).max(1);
                    let bp = sim_ir::BitPacked {
                        val: vec![u64::MAX; n],
                        unk: vec![0; n],
                    };
                    let v = Value::from_packed(&bp, from, signed);
                    let r = v.resize(to);
                    assert!(r.is_canonical(), "resize {from} -> {to} (signed={signed})");
                    assert_eq!(r.width, to);
                }
            }
        }
    }

    #[test]
    fn a_deliberately_non_canonical_value_is_detected() {
        // ⚠️ The predicate has to be able to FAIL, or the assert proves nothing.
        // Both shapes an invariant break can take: a dirty top word (in either
        // plane) and a plane of the wrong length.
        let mut dirty = Value::zeros(8, false);
        dirty.val = Words::Inline {
            w: [u64::MAX, 0],
            len: 1,
        };
        assert!(!dirty.is_canonical(), "bits above width must be rejected");

        let mut dirty_unk = Value::zeros(8, false);
        dirty_unk.unk = Words::Inline {
            w: [u64::MAX, 0],
            len: 1,
        };
        assert!(!dirty_unk.is_canonical(), "the unknown plane counts too");

        let mut wrong_len = Value::zeros(8, false);
        wrong_len.val = Words::zeros(3);
        assert!(
            !wrong_len.is_canonical(),
            "wrong plane length must be rejected"
        );
    }

    #[test]
    fn a_real_is_canonical_by_definition() {
        // `mask_top` returns early for a real (masking would corrupt the IEEE
        // bits), so the predicate must agree rather than report a false break.
        let r = Value::from_f64(1.25);
        assert!(r.is_canonical(), "a real is never bit-masked");
        assert!(r.clone().resize(64).is_canonical(), "and survives a resize");
    }

    #[test]
    fn and_or_xz_tables() {
        let zero = (0, 0);
        let one = (1, 0);
        let x = (0, 1);
        let z = (1, 1);
        // AND: 0&x=0, 1&x=x, x&x=x, 0&z=0
        assert_eq!(and1(zero, x), (0, 0));
        assert_eq!(and1(one, x), (0, 1));
        assert_eq!(and1(x, x), (0, 1));
        assert_eq!(and1(zero, z), (0, 0));
        assert_eq!(and1(one, one), (1, 0));
        // OR: 1|x=1, 0|x=x, x|x=x
        assert_eq!(or1(one, x), (1, 0));
        assert_eq!(or1(zero, x), (0, 1));
        assert_eq!(or1(x, x), (0, 1));
        assert_eq!(or1(zero, zero), (0, 0));
        // NOT
        assert_eq!(not1(x), (0, 1));
        assert_eq!(not1(zero), (1, 0));
        assert_eq!(not1(one), (0, 0));
    }

    /// The word-parallel `*_w` primitives must agree bit-for-bit with the per-bit
    /// `*1` tables for every 4-state input pair, across all 64 lane positions.
    #[test]
    fn word_vs_bit_parity() {
        type Bit = (u64, u64);
        let states: [Bit; 4] = [(0, 0), (1, 0), (0, 1), (1, 1)]; // 0,1,X,Z
        for &(a0, a1) in &states {
            for &(b0, b1) in &states {
                // place the same bit in all 64 lanes
                let (av, au) = (a0 * u64::MAX, a1 * u64::MAX);
                let (bv, bu) = (b0 * u64::MAX, b1 * u64::MAX);
                let expect = |f: fn(Bit, Bit) -> Bit| {
                    let (v, u) = f((a0, a1), (b0, b1));
                    (v * u64::MAX, u * u64::MAX)
                };
                assert_eq!(and_w(av, au, bv, bu), expect(and1), "AND {a0}{a1} {b0}{b1}");
                assert_eq!(or_w(av, au, bv, bu), expect(or1), "OR {a0}{a1} {b0}{b1}");
                assert_eq!(xor_w(av, au, bv, bu), expect(xor1), "XOR {a0}{a1} {b0}{b1}");
                // XNOR = NOT(XOR), bit-exact
                let (xv, xu) = not1(xor1((a0, a1), (b0, b1)));
                assert_eq!(
                    xnor_w(av, au, bv, bu),
                    (xv * u64::MAX, xu * u64::MAX),
                    "XNOR {a0}{a1} {b0}{b1}"
                );
            }
            let (av, au) = (a0 * u64::MAX, a1 * u64::MAX);
            let (nv, nu) = not1((a0, a1));
            assert_eq!(
                not_w(av, au),
                (nv * u64::MAX, nu * u64::MAX),
                "NOT {a0}{a1}"
            );
        }
    }

    /// The word-parallel `shr_fill`/`shl_grow` must agree bit-for-bit with the prior
    /// per-bit shift forms, across widths spanning word boundaries, shift amounts
    /// (0 / sub-word / word-multiple / ≥ width), and X/Z-laced operands + arith sign fill.
    #[test]
    fn shift_word_vs_bit_parity() {
        fn ref_shr(l: &Value, amt: u64, w: u32, fv: u64, fu: u64) -> Value {
            let mut out = Value::zeros(w.max(1), l.signed);
            out.width = w;
            for i in 0..w {
                let src = i as u64 + amt;
                if src < w as u64 {
                    let (v, u) = l.get_vu(src as u32);
                    out.set_vu(i, v, u);
                } else {
                    out.set_vu(i, fv, fu);
                }
            }
            out.mask_top();
            out
        }
        fn ref_shl(l: &Value, amt: u64, grow: u32) -> Value {
            let mut out = Value::zeros(grow.max(1), l.signed);
            out.width = grow;
            for i in 0..grow {
                if (i as u64) >= amt {
                    let src = i as u64 - amt;
                    if src < l.width as u64 {
                        let (v, u) = l.get_vu(src as u32);
                        out.set_vu(i, v, u);
                    }
                }
            }
            out.mask_top();
            out
        }
        fn mk(width: u32) -> Value {
            let mut v = Value::zeros(width.max(1), true);
            v.width = width;
            for i in 0..width {
                let (val, unk) = match i % 4 {
                    0 => (0, 0),
                    1 => (1, 0),
                    2 => (0, 1),
                    _ => (1, 1),
                }; // 0,1,X,Z by bit index
                v.set_vu(i, val, unk);
            }
            v.mask_top();
            v
        }
        for &width in &[1u32, 7, 64, 65, 96, 128, 130] {
            let l = mk(width);
            let (mv, mu) = if width > 0 {
                l.get_vu(width - 1)
            } else {
                (0, 0)
            };
            for &amt in &[0u64, 1, 3, 63, 64, 65, 100, width as u64, width as u64 + 5] {
                for &(fv, fu) in &[(0u64, 0u64), (mv, mu)] {
                    assert_eq!(
                        l.shr_fill(amt, width, fv, fu),
                        ref_shr(&l, amt, width, fv, fu),
                        "shr width={width} amt={amt} fill=({fv},{fu})"
                    );
                }
                let grow = (width as u64).saturating_add(amt).min(4096) as u32;
                let w = grow.max(width).max(1);
                assert_eq!(
                    l.shl_grow(amt, w),
                    ref_shl(&l, amt, w),
                    "shl width={width} amt={amt} grow={w}"
                );
            }
        }
    }

    #[test]
    fn resize_signext() {
        let mut v = Value::zeros(4, true);
        // 0b1000 = -8 as signed 4-bit
        v.set_vu(3, 1, 0);
        let w = v.resize(8);
        // sign-extend: bits 4..8 should be 1
        for i in 4..8 {
            assert_eq!(w.get_vu(i), (1, 0));
        }
    }

    #[test]
    fn packed_roundtrip() {
        let b = BitPacked {
            val: vec![0b1010],
            unk: vec![0b0100],
        };
        let v = Value::from_packed(&b, 4, false);
        assert_eq!(v.get_vu(1), (1, 0));
        assert_eq!(v.get_vu(2), (0, 1)); // X
        let back = v.into_bitpacked(4);
        assert_eq!(back.val[0] & 0xF, 0b1010);
        assert_eq!(back.unk[0] & 0xF, 0b0100);
    }
}

#[cfg(test)]
mod resize_parity_tests {
    use super::*;

    /// The general resize path, verbatim, with the one-word fast path REMOVED. The
    /// oracle for `resize_fast_path_matches_general`.
    fn resize_general(mut v: Value, new_width: u32) -> Value {
        if v.is_real {
            return v;
        }
        if new_width == v.width {
            v.mask_top();
            return v;
        }
        let n = nwords(new_width).max(1);
        let copy_w = nwords(v.width.min(new_width)).min(n);
        let mut val = Words::zeros(n);
        let mut unk = Words::zeros(n);
        for k in 0..copy_w {
            val[k] = v.val.get(k).copied().unwrap_or(0);
            unk[k] = v.unk.get(k).copied().unwrap_or(0);
        }
        if new_width > v.width && v.signed && v.width > 0 {
            let (fv, fu) = v.get_vu(v.width - 1);
            if fv != 0 || fu != 0 {
                fill_bits(&mut val, &mut unk, v.width, new_width, fv, fu);
            }
        }
        let mut out = Value {
            val,
            unk,
            width: new_width,
            signed: v.signed,
            is_real: false,
            is_str: false,
        };
        out.mask_top();
        out
    }

    /// `resize_keep_sign`'s EQUAL-WIDTH arm against the path it replaced, written out
    /// here rather than called, so the two spellings are compared instead of one being
    /// asked to check itself.
    ///
    /// The arm is an optimisation with no new semantics — it exists because at equal
    /// width the old path made three 72-byte `Value` moves to perform two stores — so
    /// the only thing worth pinning is that it is EXACTLY the old path. It shipped
    /// unpinned; an adversarial review pointed that out, and §4.5.368's own
    /// same-width cell is the precedent for pinning this kind of removal.
    #[test]
    fn a_same_width_keep_sign_matches_the_old_path() {
        // The old spelling, verbatim: combine, resize (which at equal width drops
        // `is_str` and returns), then stamp the context sign unconditionally.
        fn old_path(mut v: Value, w: u32, ctx_signed: bool) -> Value {
            if v.is_real || v.is_str {
                return v;
            }
            v.signed = v.signed && ctx_signed;
            let mut out = v.resize(w);
            out.signed = ctx_signed;
            out
        }
        let pats: [(u64, u64); 6] = [
            (0, 0),
            (u64::MAX, 0),
            (0, u64::MAX),
            (0x8000_0000, 0),
            (0, 0x8000_0000),
            (0xFFFF_FFFF, 0xFF00_FF00),
        ];
        let mut checked = 0usize;
        for &(pv, pu) in &pats {
            for &w in &[0u32, 1, 3, 8, 31, 32, 33, 63, 64] {
                for &signed in &[false, true] {
                    for &ctx in &[false, true] {
                        let mk = || {
                            let mut val = Words::zeros(1);
                            let mut unk = Words::zeros(1);
                            val[0] = pv;
                            unk[0] = pu;
                            let mut v = Value {
                                val,
                                unk,
                                width: w,
                                signed,
                                is_real: false,
                                is_str: false,
                            };
                            v.mask_top();
                            v
                        };
                        let new = mk().resize_keep_sign(w, ctx);
                        let old = old_path(mk(), w, ctx);
                        assert_eq!(new, old, "planes/width: w={w} signed={signed} ctx={ctx}");
                        assert_eq!(
                            new.signed, old.signed,
                            "SIGN is the half the collapse rewrites: w={w} signed={signed} ctx={ctx}"
                        );
                        assert_eq!(new.signed, ctx, "the context sign wins unconditionally");
                        checked += 1;
                    }
                }
            }
        }
        assert_eq!(checked, 6 * 9 * 2 * 2);
    }

    /// ⚠️ What makes the arm's `is_str = false` DEAD, and therefore what a reorder
    /// would break. Both flags short-circuit ABOVE the equal-width arm, so a string and
    /// a real must come back untouched — including keeping the signedness they had,
    /// which the arm would otherwise overwrite with the context's.
    #[test]
    fn a_string_or_real_never_reaches_the_same_width_arm() {
        let mut s = Value::zeros(32, true);
        s.is_str = true;
        let out = s.clone().resize_keep_sign(32, false);
        assert!(
            out.is_str,
            "a string must not be stripped by the equal-width arm"
        );
        assert_eq!(out.signed, s.signed, "nor re-signed by it");

        let r = Value::from_f64(2.5);
        let out = r.clone().resize_keep_sign(64, false);
        assert!(out.is_real, "a real is width- and sign-free");
        assert_eq!(out.to_f64(), r.to_f64());
    }

    /// Every one-word (width, new_width, signed, bit pattern) combination must give
    /// bit-identical planes through the fast path and the general path.
    ///
    /// A resize fast path that is subtly wrong is invisible: it produces a plausible
    /// number, not a crash, and the difference only shows on sign extension or on an
    /// x in the sign bit. This sweeps both.
    ///
    /// ⚠️ Every width here is ≤ 64, so `resize`'s own `self.width <= 64 && new_width <= 64`
    /// fast path always fires and the PRODUCTION >64-bit arm is never executed by this
    /// test — what it compares is the production fast path against the test-local
    /// `resize_general` oracle. Pre-existing; recorded so the name is not read as
    /// broader coverage than it has. The wide arm is covered end-to-end instead, by the
    /// >64-bit designs in the cli suite.
    #[test]
    fn resize_fast_path_matches_general() {
        let pats: [(u64, u64); 7] = [
            (0, 0),
            (u64::MAX, 0),
            (0, u64::MAX),
            (0xDEAD_BEEF_1234_5678, 0),
            (0x8000_0000, 0), // sign bit of a 32-bit value
            (0, 0x8000_0000), // x in the sign bit
            (0xFFFF_FFFF, 0xFF00_FF00),
        ];
        let widths = [0u32, 1, 3, 7, 8, 15, 16, 31, 32, 33, 63, 64];
        let mut checked = 0usize;
        for &(pv, pu) in &pats {
            for &w in &widths {
                for &nw in &widths {
                    for &signed in &[false, true] {
                        let mk = || {
                            let mut val = Words::zeros(1);
                            let mut unk = Words::zeros(1);
                            val[0] = pv;
                            unk[0] = pu;
                            let mut v = Value {
                                val,
                                unk,
                                width: w,
                                signed,
                                is_real: false,
                                is_str: false,
                            };
                            v.mask_top(); // canonical input, as every constructor produces
                            v
                        };
                        let fast = mk().resize(nw);
                        let slow = resize_general(mk(), nw);
                        assert_eq!(
                            (
                                fast.val.first().copied(),
                                fast.unk.first().copied(),
                                fast.width,
                                fast.signed
                            ),
                            (
                                slow.val.first().copied(),
                                slow.unk.first().copied(),
                                slow.width,
                                slow.signed
                            ),
                            "resize({w} -> {nw}, signed={signed}) on ({pv:#x},{pu:#x})"
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert!(
            checked > 1000,
            "teeth: the sweep must actually cover a lot ({checked})"
        );
    }
}

/// The LEAF FAST PATH's resize rule, spelled once.
///
/// A one-word 4-state net read into a context of width `w` and signedness
/// `ctx_signed`: mask to the net's own width, narrow the value's signedness by
/// the context's, sign-extend only when EXTENDING a signed value whose sign bit
/// is 1 or x, then mask to `w`. That is `Value::resize_keep_sign` for the case
/// where everything fits one word, without building the 72-byte `Value`.
///
/// ⚠️ It is a free function because there are now TWO stores answering
/// `NetReader::read_scalar_words` — the engine's `SimState` and tier-3's
/// `NetArena` — and a second copy of a sign-extension rule is how two backends
/// come to disagree about one net. `SimState`'s copy is what this was extracted
/// FROM; both call it, and `leaf_fast_path_matches_read_net` still locks the
/// result against `read_net`.
#[inline]
pub(crate) fn scalar_words_resized(
    val: u64,
    unk: u64,
    net_w: u32,
    net_signed: bool,
    w: u32,
    ctx_signed: bool,
) -> (u64, u64) {
    let nm = top_mask(net_w);
    let mut v = val & nm;
    let mut u = unk & nm;
    let eff_signed = net_signed && ctx_signed;
    if w > net_w && eff_signed {
        let bit = net_w - 1;
        let fv = (v >> bit) & 1;
        let fu = (u >> bit) & 1;
        if fv != 0 || fu != 0 {
            let bits = w - net_w;
            let mask = if bits >= 64 {
                u64::MAX
            } else {
                ((1u64 << bits) - 1) << net_w
            };
            v = (v & !mask) | (if fv != 0 { u64::MAX } else { 0 } & mask);
            u = (u & !mask) | (if fu != 0 { u64::MAX } else { 0 } & mask);
        }
    }
    let m = top_mask(w);
    (v & m, u & m)
}
