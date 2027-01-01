//! split part of `eval` (mechanical move).

use super::*;

impl<N: NetReader + ?Sized> EvalCtx<'_, N> {
    /// V34-4: element snapshot of a FIXED-SIZE unpacked array, in flat slot
    /// order — the static-storage twin of `NetReader::dyn_values`.
    ///
    /// It is a separate function rather than a new arm inside `dyn_values` on
    /// purpose: `dyn_values` has other callers (`arr_locator`, the ordering
    /// methods) whose own gates assume a heap object, and `HeapRouted` forwards
    /// it to `SimState` unconditionally. Reading through `self.nets` instead
    /// keeps every element coming out of whichever store this evaluation is
    /// actually against.
    ///
    /// Returns `None` for the heap kinds (`dyn_values` owns those) and for
    /// `array_len == 0`, which is exactly how a handle net is spelled.
    fn static_array_values(&self, net: u32) -> Option<Vec<Value>> {
        let nv = self.ir.nets.get(net as usize)?;
        if matches!(
            nv.kind,
            sim_ir::NetKind::DynArray
                | sim_ir::NetKind::Queue
                | sim_ir::NetKind::Assoc
                | sim_ir::NetKind::AssocStr
                | sim_ir::NetKind::String
        ) {
            return None;
        }
        let n = nv.array_len;
        if n == 0 {
            return None;
        }
        Some((0..n).map(|i| self.nets.read_net(net, Some(i))).collect())
    }

    // ── SysFunc ────────────────────────────────────────────────────────────

    /// The multiplier a clock read counts in: its operand, which elaborate gives one in a
    /// routine body of a design with several units, else the running process's.
    fn clock_mult(&self, args: &[u32]) -> u64 {
        args.first()
            .and_then(|&a| self.eval(a).to_u64())
            .unwrap_or(self.time_mult)
            .max(1)
    }

    pub(crate) fn eval_sysfunc(&self, which: SysFuncId, args: &[u32]) -> Value {
        match which {
            // v5 (C)-③: `.size()` of a dyn handle. The arg is the handle's
            // Signal expr — resolve the NetId and ask the reader; a non-handle
            // (or a non-engine reader) X-poisons defensively, never panics.
            SysFuncId::DynSize => {
                let net = args
                    .first()
                    .and_then(|&a| match self.ir.exprs.get(a as usize) {
                        Some(Expr::Signal { net, word: None }) => Some(*net),
                        _ => None,
                    });
                match net.and_then(|n| self.nets.dyn_size(n)) {
                    Some(n) => {
                        let mut v = Value::zeros(32, true);
                        v.val[0] = n.min(i32::MAX as u64);
                        v
                    }
                    None => Value::xs(32, true),
                }
            }
            // v5 ④: queue pops are SIDE-EFFECTING — legal only as the DIRECT
            // rhs of a blocking assign, where the executor intercepts them
            // BEFORE eval (`StmtEffect::QPop`). Reaching THIS arm means an
            // unsupported placement (NBA rhs, nested expr, $monitor arg, …):
            // degrade LOUDLY to element-width X and do NOT pop — eval is the
            // pure READ phase (P7a) and must never mutate the heap.
            SysFuncId::QPopBack | SysFuncId::QPopFront => {
                let net = args
                    .first()
                    .and_then(|&a| match self.ir.exprs.get(a as usize) {
                        Some(Expr::Signal { net, word: None }) => Some(*net),
                        _ => None,
                    });
                match net.and_then(|n| self.ir.nets.get(n as usize).map(|nv| (n, nv))) {
                    Some((n, nv)) => {
                        self.nets.dyn_warn(
                            n,
                            "queue pop outside a direct blocking assign (X; not popped)",
                        );
                        Value::xs(nv.width.max(1), nv.signed)
                    }
                    None => Value::xs(32, false),
                }
            }
            // v6: assoc iteration methods WRITE their ref key argument — like
            // the pops they are legal only as the DIRECT rhs of a blocking
            // assign (statement-level intercept). Reaching THIS arm is an
            // unsupported placement: X status, no key write, loud.
            SysFuncId::AssocFirst
            | SysFuncId::AssocNext
            | SysFuncId::AssocLast
            | SysFuncId::AssocPrev => {
                if let Some(net) = args
                    .first()
                    .and_then(|&a| match self.ir.exprs.get(a as usize) {
                        Some(Expr::Signal { net, word: None }) => Some(*net),
                        _ => None,
                    })
                {
                    self.nets.dyn_warn(
                        net,
                        "assoc first/next/last/prev outside a direct blocking assign (X; key not written)",
                    );
                }
                Value::xs(32, true)
            }
            // v5 ⑤: `a.num()` — the entry count, same recipe as DynSize (the
            // reader's `dyn_size` covers assoc: num == size, IEEE §7.9.1).
            SysFuncId::AssocNum => {
                let net = args
                    .first()
                    .and_then(|&a| match self.ir.exprs.get(a as usize) {
                        Some(Expr::Signal { net, word: None }) => Some(*net),
                        _ => None,
                    });
                match net.and_then(|n| self.nets.dyn_size(n)) {
                    Some(n) => {
                        let mut v = Value::zeros(32, true);
                        v.val[0] = n.min(i32::MAX as u64);
                        v
                    }
                    None => Value::xs(32, true),
                }
            }
            // v5 ⑤: `a.exists(k)` — args = [handle, key]. PURE (a query, no
            // heap mutation), so unlike the pops it lives in the eval arm and
            // is VM-correct by construction. 1/0 as an `int` (IEEE 1800-2017
            // 7.9.3); X/Z key matches nothing.
            SysFuncId::AssocExists => {
                let net = args
                    .first()
                    .and_then(|&a| match self.ir.exprs.get(a as usize) {
                        Some(Expr::Signal { net, word: None }) => Some(*net),
                        _ => None,
                    });
                // v6: dispatch on the handle's key domain (string vs i64).
                let hit = net.and_then(|n| {
                    if self.nets.is_assoc_str(n) {
                        let key = args.get(1).and_then(|&k| self.assoc_str_key(k));
                        self.nets.assoc_str_exists(n, &key)
                    } else {
                        let key = args.get(1).and_then(|&k| self.assoc_key(k));
                        self.nets.assoc_exists(n, key)
                    }
                });
                match hit {
                    Some(b) => {
                        let mut v = Value::zeros(32, true);
                        v.val[0] = b as u64;
                        v
                    }
                    None => Value::xs(32, true),
                }
            }
            // ⓑ-breadth (v15/v17): array reduction methods (IEEE §7.12.3). PURE —
            // a read query that left-folds the element snapshot. Without a `with`
            // clause the result takes the element (handle) type and folds the raw
            // elements; WITH a `with (expr)` clause (args[1]) the result takes the
            // with-expr type and folds `expr(item)` per element. Empty → 0; x/z
            // propagates through the normal 4-state arithmetic/bitwise.
            SysFuncId::ArrSum
            | SysFuncId::ArrProduct
            | SysFuncId::ArrAnd
            | SysFuncId::ArrOr
            | SysFuncId::ArrXor => {
                let net = args
                    .first()
                    .and_then(|&a| match self.ir.exprs.get(a as usize) {
                        Some(Expr::Signal { net, word: None }) => Some(*net),
                        _ => None,
                    });
                let with_eid = args.get(1).copied();
                let elem_signed = net
                    .and_then(|n| self.ir.nets.get(n as usize))
                    .map(|nv| nv.signed)
                    .unwrap_or(true);
                // result type: with-expr width/sign, else element type
                let (w, signed) = match with_eid {
                    Some(weid) => {
                        let sw = self.wt.get(weid);
                        (sw.width.max(1), sw.signed)
                    }
                    None => net
                        .and_then(|n| self.ir.nets.get(n as usize))
                        .map(|nv| (nv.width.max(1), nv.signed))
                        .unwrap_or((32, true)),
                };
                let fold = |this: &Self, acc: &Value, e: &Value| -> Value {
                    match which {
                        SysFuncId::ArrSum => this.arith(BinOp::Add, acc, e),
                        SysFuncId::ArrProduct => this.arith(BinOp::Mul, acc, e),
                        SysFuncId::ArrAnd => this.bitwise(acc, e, and_w),
                        SysFuncId::ArrOr => this.bitwise(acc, e, or_w),
                        _ => this.bitwise(acc, e, xor_w),
                    }
                };
                // V34-4: a fixed-size unpacked array is the second legal receiver
                // (IEEE §7.12). `dyn_values` answers ONLY for the four heap kinds,
                // so the static array falls through to `static_array_values`, which
                // reads the same `self.nets` reader the rest of this arm uses — NOT
                // `SimState` directly. That matters: `HeapRouted` forwards
                // `dyn_values` to `st`, so a fixed array living in tier-3's arena
                // would have been read out of a dead slot.
                match net
                    .and_then(|n| self.nets.dyn_values(n))
                    .or_else(|| net.and_then(|n| self.static_array_values(n)))
                {
                    Some(elems) if !elems.is_empty() => {
                        let saved = self.nets.swap_array_item(None);
                        // §7.12.4: an associative array's index is its KEY.
                        let keys = net.and_then(|n| self.nets.dyn_assoc_keys(n));
                        let mut acc: Option<Value> = None;
                        for (i, e) in elems.iter().enumerate() {
                            let v = match with_eid {
                                Some(weid) => {
                                    let ix = keys
                                        .as_ref()
                                        .and_then(|k| k.get(i))
                                        .map_or(i as u64, |k| *k as u64);
                                    self.nets.swap_array_item(Some((e.clone(), ix)));
                                    self.eval(weid)
                                }
                                None => {
                                    let mut x = e.clone();
                                    x.signed = elem_signed;
                                    x
                                }
                            };
                            acc = Some(match acc {
                                None => v,
                                Some(a) => fold(self, &a, &v),
                            });
                        }
                        self.nets.swap_array_item(saved);
                        acc.unwrap_or_else(|| Value::zeros(w, signed))
                            .resize_keep_sign(w, signed)
                    }
                    // empty array → element-type 0 (documented pin)
                    Some(_) => Value::zeros(w, signed),
                    // non-handle / string handle → defensive X
                    None => Value::xs(w, signed),
                }
            }
            SysFuncId::Time => {
                // $time: current time in the CALLING module's units, ROUNDED to the
                // nearest integer — IEEE 1800-2017 §20.3.1: "scaled to the time unit
                // of the module ... and rounded to an integer value" (NOT truncated).
                // `now` is global-precision ticks; scale by the module multiplier M
                // with round-half-up (= round-half-away-from-zero, since time ≥ 0 —
                // matches iverilog: 1.5→2, 2.5→3, 4.6→5).
                let m = self.clock_mult(args);
                let mut v = Value::zeros(64, false);
                v.val[0] = self.now.saturating_add(m / 2) / m;
                v
            }
            SysFuncId::Realtime => {
                // $realtime: same as $time but keeping the sub-unit fraction.
                let m = self.clock_mult(args) as f64;
                Value::from_f64(self.now as f64 / m)
            }
            SysFuncId::Rtoi => {
                // real → int, TRUNCATE toward zero. Result is a plain integer Value.
                let x = self.eval(args[0]).to_f64().unwrap_or(0.0);
                Value::from_i128(x.trunc() as i128, 32, true)
            }
            SysFuncId::Itor => {
                // int → real: the one conversion (`Value::to_f64`, §6.12.2 — each x/z
                // bit reads 0, any width). It was `to_i128_signed().unwrap_or(0)`, so
                // `$itor(4'bx011)` was 0.0 where all three oracles give 3.0, and a value
                // past 128 bits was 0.0 too. A wide argument splits the oracles, and
                // each contradicts itself across a constant and a variable: for a 64-bit
                // variable `v = 64'hC000_0000_0000_0401`, iverilog truncates a
                // non-constant argument to 32 bits (`$itor(v)` 1025.0) and verilator
                // rounds correctly (13835058055282165760.0), while for the literal both
                // print 13835058055282163712.0. vita converts all of it, LSB first, in
                // both forms (13835058055282163712.0; it printed 13835058055282165760.0,
                // correctly rounded, until §4.5.599).
                //
                // ⭐ …unless the argument is already REAL, which `$itor` accepts even
                // though §20.5 defines it as integral→real. `to_i128_signed` on a real
                // `Value` hands back the IEEE-754 BIT PATTERN, so `$itor(3.9)` was
                // 4.615964438073390e18 at exit 0 where iverilog gives 4.0: it coerces
                // the argument to an integer first (§6.24.1, round half away from zero
                // — which is exactly `f64::round`) and converts that.
                //
                // ⚠️ Done on the VALUE, here, and not by inserting a cast at elaborate.
                // Three reasons, each measured: an elaborate gate has to ask "is this
                // expression real?" from the AST, and the IR-level predicate is blind to
                // a real-returning FRAME function and to a hierarchical real net (this
                // crate's own comment in `inline_bind.rs` says so); a fixed-width integer
                // intermediate FLIPS THE SIGN past 2^63, where iverilog keeps the
                // magnitude (`$itor(1e30)` is 1e30, so its model is not a round-trip
                // through any integer width); and the cast desugars into `$floor`/
                // `$rtoi`/`$signed` nodes that the `--obs-procs` builtin census then
                // reports as calls the source never wrote.
                //
                // ⚠️ `real'(e)` lowers to this SAME id and must not round: it never
                // reaches here with a real argument, because `lower_prim_cast` returns a
                // real operand unchanged and only emits `Itor` for an integral one.
                let v = self.eval(args[0]);
                if v.is_real {
                    return Value::from_f64(v.to_f64().unwrap_or(0.0).round());
                }
                Value::from_f64(v.to_f64().unwrap_or(0.0))
            }
            SysFuncId::RealToBits => {
                // real → 64-bit vector (raw IEEE bits). val[0] already holds
                // to_bits(); clear is_real so it reads as a plain 64-bit vector.
                let mut v = self.eval(args[0]);
                // §20.5: the argument is a REAL, so an integral one converts first —
                // `$realtobits(5)` is the bits of 5.0, `4014000000000000`, in both
                // oracles, where reading the integer's own bits gave `…0005`. The
                // conversion is sign-aware (an unsigned 8'd200 is 200.0), reads each x/z
                // bit as 0, and rounds a wide argument as iverilog does
                // (`Value::to_f64`).
                if !v.is_real {
                    v = Value::from_f64(v.to_f64().unwrap_or(0.0));
                }
                v.is_real = false;
                v.signed = false;
                v.width = 64;
                // ⚠️ RE-CANONICALISE. Stamping a width onto planes that were built
                // for the ARGUMENT's width leaves a `Value` whose planes are longer
                // than `nwords(64)` — the argument need not be 64 bits (iverilog
                // rejects that outright; vita accepts it, ROADMAP §3). Every other
                // producer masks on its tail, and §4.5.368 made `resize` at equal
                // width ASSERT that invariant instead of re-establishing it, so this
                // was the one producer that broke it: `$realtobits(<128-bit>)`
                // panicked the debug build on a design release ran correctly.
                v.mask_top();
                v
            }
            SysFuncId::BitsToReal => {
                // 64-bit vector → real. Same bits, set is_real. X/Z → NaN poison
                // (§6.2 "cannot convert X/Z to real") rather than a fabricated real.
                let src = self.eval(args[0]);
                if src.has_xz() {
                    return Value::from_f64(f64::NAN);
                }
                let mut v = src;
                v.is_real = true;
                v.signed = true;
                v.width = 64;
                // The `is_real` twin of the note above: both `mask_top` and
                // `is_canonical` exempt a real (masking would corrupt the IEEE
                // bits), so this cannot trip the assert — but a real carrying more
                // words than it needs is still untidy, and dropping them here keeps
                // the two `$…tobits`/`$bitsto…` producers symmetric.
                v.val.resize(1, 0);
                v.unk.resize(1, 0);
                v
            }
            // v34: the real→int ASSIGNMENT conversion as a value (IEEE §6.12.2):
            // round half away from zero into a 128-bit signed integer, the same
            // `real_to_int_round` the net store uses, so a converted operand
            // matches what a store of it would hold. Elaborate emits it only over a
            // real operand; an integral one converts through `to_f64`, which reads
            // each unknown bit as 0 (§6.12.2), so the result is never unknown
            // (elaborate's `expr_may_be_unknown` answers false for this id on that
            // premise).
            SysFuncId::RealToInt => {
                let x = args
                    .first()
                    .and_then(|&a| self.eval(a).to_f64())
                    .unwrap_or(0.0);
                crate::value::real_to_int_round(x, 128, true)
            }
            // v34: 2-state store (IEEE §6.11.1) — every x/z bit reads as 0; width
            // and sign are the operand's own. A real or string operand has no
            // unknown bits and passes through unchanged.
            SysFuncId::TwoState => {
                let Some(&a0) = args.first() else {
                    return Value::zeros(1, false);
                };
                let mut a = self.eval(a0);
                if !a.is_real {
                    for (v, u) in a.val.iter_mut().zip(a.unk.iter_mut()) {
                        *v &= !*u;
                        *u = 0;
                    }
                }
                a
            }
            // v37: a `$readmem*` associative-array target marker. Only the
            // loader reads it, by shape (`builtins::readmem`); as a value it is
            // all-x, defensively.
            SysFuncId::ReadmemAssocTarget => Value::xs(1, false),
            SysFuncId::Signed => {
                let mut a = self.eval(args[0]);
                a.signed = true;
                a
            }
            SysFuncId::Unsigned => {
                let mut a = self.eval(args[0]);
                a.signed = false;
                a
            }
            SysFuncId::Clog2 => {
                // Exact at any width: $clog2(n) = highest set bit of (n-1) + 1.
                // Word-wise so a >64-bit argument is not truncated (P0-4).
                let mut a = self.eval(args[0]);
                if a.is_real {
                    // $clog2 of a real rounds to the nearest integer (ties away
                    // from zero, per IEEE real→int) and then computes clog2 —
                    // iverilog: $clog2(100.0) == $clog2(100) == 7. Reading a.val
                    // directly runs clog2 over the IEEE-754 bit pattern (silently
                    // wrong: 63). A negative one that an `integer` holds is that
                    // integer, read as unsigned (§20.8.1): 32 for -5.0, as in
                    // iverilog and verilator. Below that, non-finite or ≥2^64 the
                    // simulators part: X.
                    let r = a.to_f64().unwrap_or(f64::NAN).round();
                    let negative = (f64::from(i32::MIN)..0.0).contains(&r);
                    // Strict `< 2^64`: the low 64 bits must hold the value for the
                    // word-logic below. `u64::MAX as f64` rounds UP to 2^64, so a
                    // `<=` guard would let exactly 2^64 through, where `from_i128`
                    // masks it to 0 → clog2(0)=0 (a confident wrong bus width).
                    if !(negative || (0.0..2.0_f64.powi(64)).contains(&r)) {
                        return Value::xs(32, false);
                    }
                    a = Value::from_i128(r as i128, if negative { 32 } else { 64 }, false);
                }
                if a.has_xz() {
                    return Value::xs(32, false);
                }
                let mut words: Vec<u64> = a.val.iter().copied().collect();
                let le_one = {
                    let w0 = words.first().copied().unwrap_or(0);
                    w0 <= 1 && words.iter().skip(1).all(|&w| w == 0)
                };
                let bits = if le_one {
                    0u64
                } else {
                    // n -= 1 (word-wise borrow), then locate the highest set bit.
                    for w in words.iter_mut() {
                        if *w > 0 {
                            *w -= 1;
                            break;
                        }
                        *w = u64::MAX;
                    }
                    let (k, top) = words
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, &w)| w != 0)
                        .map(|(k, &w)| (k as u64, w))
                        .unwrap_or((0, 0));
                    64 * k + (64 - top.leading_zeros() as u64)
                };
                let mut v = Value::zeros(32, false);
                v.val[0] = bits;
                v
            }
            // v7 bit-vector predicates (iverilog-pinned): x/z bits never count
            // as 1; the result is always KNOWN (a 1x1z operand gives co=2,
            // onehot=0 — not x). Word-parallel popcount over val & !unk.
            SysFuncId::CountOnes
            | SysFuncId::OneHot
            | SysFuncId::OneHot0
            | SysFuncId::IsUnknown => {
                let Some(&a0) = args.first() else {
                    // malformed arity (defensive — elaborate emits 1 arg)
                    return match which {
                        SysFuncId::CountOnes => Value::xs(32, true),
                        _ => Value::xs(1, false),
                    };
                };
                let a = self.eval(a0);
                let mut ones: u64 = 0;
                let mut unk_any = false;
                for k in 0..nwords(a.width).max(1) {
                    let v = a.val.get(k).copied().unwrap_or(0);
                    let u = a.unk.get(k).copied().unwrap_or(0);
                    ones += (v & !u).count_ones() as u64;
                    unk_any |= u != 0;
                }
                match which {
                    SysFuncId::CountOnes => {
                        let mut v = Value::zeros(32, true);
                        v.val[0] = ones;
                        v
                    }
                    SysFuncId::OneHot => Value::logic(ones == 1),
                    SysFuncId::OneHot0 => Value::logic(ones <= 1),
                    _ => Value::logic(unk_any),
                }
            }
            // v7 `$random` — no-arg form only (the seeded form is a
            // statement-level intercept that writes the ref seed back;
            // elaborate rejects any other seeded placement, so an arg here
            // is a hand-built IR — defensive X, no state advance).
            SysFuncId::Random => {
                if !args.is_empty() {
                    return Value::xs(32, true);
                }
                let mut s = self.rng.random.get();
                let r = crate::rng::annex_n_random(&mut s);
                self.rng.random.set(s);
                Value::from_i128(r as i128, 32, true)
            }
            // v7 `$urandom[(seed)]` — the optional seed is INPUT-only (IEEE
            // §18.13.1: not written back, unlike $random): it re-seeds the
            // generator, then the draw proceeds. X/Z seed = 0.
            SysFuncId::Urandom => {
                if let Some(&a0) = args.first() {
                    let seed = self.eval(a0).to_u64().unwrap_or(0);
                    self.rng.urandom.set(seed);
                }
                let mut st = self.rng.urandom.get();
                let r = crate::rng::splitmix_urandom(&mut st);
                self.rng.urandom.set(st);
                let mut v = Value::zeros(32, false);
                v.val[0] = r as u64;
                v
            }
            // v7 `$urandom_range(maxval[, minval])` — inclusive; swapped
            // bounds auto-correct (IEEE §18.13.3). X/Z bound → X result.
            SysFuncId::UrandomRange => {
                let bound = |i: usize| -> Option<u32> {
                    args.get(i)
                        .map(|&a| self.eval(a))
                        .filter(|v| !v.has_xz())
                        .and_then(|v| v.to_u64())
                        .map(|v| v as u32)
                };
                let Some(b0) = bound(0) else {
                    return Value::xs(32, false);
                };
                let b1 = if args.len() > 1 {
                    match bound(1) {
                        Some(b) => b,
                        None => return Value::xs(32, false),
                    }
                } else {
                    0
                };
                let (lo, hi) = if b0 <= b1 { (b0, b1) } else { (b1, b0) };
                let range = (hi - lo) as u64 + 1;
                let mut st = self.rng.urandom.get();
                let r = crate::rng::splitmix_urandom(&mut st);
                self.rng.urandom.set(st);
                let mut v = Value::zeros(32, false);
                v.val[0] = lo as u64 + (r as u64 % range);
                v
            }
            // v7 `$stime` — the low 32 bits of `$time` (1364 §17.7.2). Like `$time`,
            // the module-unit scaling ROUNDS to nearest (round-half-up) BEFORE the
            // truncation to unsigned 32 bit — not a bare truncating divide.
            SysFuncId::Stime => {
                let m = self.clock_mult(args);
                let mut v = Value::zeros(32, false);
                v.val[0] = (self.now.saturating_add(m / 2) / m) & 0xffff_ffff;
                v
            }
            // v7 `$test$plusargs(query)` — true iff some plusarg STARTS WITH
            // the query (iverilog-pinned prefix rule). The query is a string
            // LITERAL (elaborate enforces); a hand-built non-literal is X.
            SysFuncId::TestPlusargs => {
                // The query is RTL text: compared as BYTES against each plusarg
                // (Q-STRBYTES C1: `$test$plusargs("\310")` against `+\xEF\xBF\xBD` is 0
                // in iverilog 13, sv2v and verilator 5.052).
                let q = args.first().and_then(|&a| self.const_str_arg(a));
                match q {
                    Some(q) => {
                        let hit = self.plusargs.iter().any(|p| p.as_bytes().starts_with(&q));
                        Value::from_i128(hit as i128, 32, true)
                    }
                    None => Value::xs(32, true),
                }
            }
            // v7 P2-C string methods. args[0] = the handle's Signal (elaborate
            // contract); a malformed handle X-poisons, never panics. Methods
            // are PURE heap reads (putc is the one mutator = SysTask).
            SysFuncId::StrLen => {
                let b = self.handle_str_bytes(args.first());
                match b {
                    Some(b) => Value::from_i128(b.len() as i128, 32, true),
                    None => Value::xs(32, true),
                }
            }
            SysFuncId::StrGetC => {
                let i = args.get(1).and_then(|&a| self.eval(a).to_u64());
                // O(1): index the string in place. Materialising it first made every
                // `.getc()` cost O(len) — a per-character loop over a 16,000-char string
                // was 1.55 s and scaled quadratically (reporter's `hex2bytes`).
                match (self.str_byte_at(args.first(), i), i) {
                    (Some(c), Some(_)) => {
                        let mut v = Value::zeros(8, false);
                        v.val[0] = c as u64;
                        v
                    }
                    // No valid byte string (X/Z, or a real) → X, as before.
                    (None, _) | (_, None) => Value::xs(8, false),
                }
            }
            SysFuncId::StrSubstr => {
                let b = self.handle_str_bytes(args.first());
                let i = args.get(1).and_then(|&a| self.eval(a).to_u64());
                let j = args.get(2).and_then(|&a| self.eval(a).to_u64());
                match (b, i, j) {
                    // inclusive [i..=j]; any invalid range = "" (IEEE §6.16.8).
                    (Some(b), Some(i), Some(j)) => {
                        let (i, j) = (i as usize, j as usize);
                        if i > j || j >= b.len() {
                            Value::from_str_bytes(&[])
                        } else {
                            Value::from_str_bytes(&b[i..=j])
                        }
                    }
                    _ => Value::from_str_bytes(&[]),
                }
            }
            // v33: `string'(e)` — the §6.16 integral→string conversion as a VALUE.
            // It goes through `to_sv_string_bytes`, the SAME funnel the implicit
            // `string s = <integral>` assignment, the string formal bind and the
            // string-element store use, so the explicit and implicit spellings of
            // one conversion cannot answer differently. The operand is evaluated
            // at its own self-determined width (elaborate lowers it plainly), so a
            // 7-bit operand contributes one partial byte and an unsized `0` is 32
            // bits of padding that drops to "".
            //
            // Measured, both oracles agreeing: `string'(24'h610062)` -> "ab" (2),
            // `string'(0)` -> "" (0), `string'(7'h61)` -> "a" (1),
            // `string'(72'h616263646566676869)` -> "abcdefghi" (9).
            SysFuncId::StrCast => match args.first() {
                Some(&a) => Value::from_str_bytes(&self.eval(a).to_sv_string_bytes()),
                None => Value::from_str_bytes(&[]),
            },
            SysFuncId::StrToUpper | SysFuncId::StrToLower => {
                let b = self.handle_str_bytes(args.first());
                match b {
                    Some(b) => {
                        let mapped: Vec<u8> = if matches!(which, SysFuncId::StrToUpper) {
                            b.iter().map(|c| c.to_ascii_uppercase()).collect()
                        } else {
                            b.iter().map(|c| c.to_ascii_lowercase()).collect()
                        };
                        Value::from_str_bytes(&mapped)
                    }
                    None => Value::from_str_bytes(&[]),
                }
            }
            // lexicographic compare of the two args' DENOTED byte strings —
            // backs both the `.compare()` method and every string relational
            // operator.
            //
            // The operands cross the §6.16 boundary here exactly as an assignment
            // does, so they take the §6.16 rule (`to_sv_string_bytes`): a string
            // operand is unchanged, an INTEGRAL one drops every 0x00 byte. Measured
            // `string s = "ab"; s == 24'h610062` -> 1 on verilator 5.052; vita
            // answered 0 while it kept the interior NUL. iverilog 13 is NOT an
            // oracle for this cell — it aborts the compile
            // (`draw_eval_vec4` assertion), so this is a ONE-oracle pin.
            SysFuncId::StrCmp => {
                let a = args.first().map(|&a| self.eval(a).to_sv_string_bytes());
                let b = args.get(1).map(|&a| self.eval(a).to_sv_string_bytes());
                match (a, b) {
                    (Some(a), Some(b)) => {
                        let r = match a.cmp(&b) {
                            std::cmp::Ordering::Less => -1i64,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        };
                        Value::from_i128(r as i128, 32, true)
                    }
                    _ => Value::xs(32, true),
                }
            }
            // ⓑ-breadth (v18): string→number conversions (IEEE §6.16.9-12).
            // The scan takes ONLY leading digits and underscores in the requested
            // base and stops at the first other character — no whitespace skipping
            // and no sign, per §6.16.9 (see `parse_radix_prefix`, corrected in R17
            // after measuring both against the LRM and iverilog 13). Empty /
            // non-numeric prefix → 0. Result truncates to a 32-bit int.
            SysFuncId::StrAtoi
            | SysFuncId::StrAtohex
            | SysFuncId::StrAtooct
            | SysFuncId::StrAtobin => match self.handle_str_bytes(args.first()) {
                Some(b) => {
                    let radix = match which {
                        SysFuncId::StrAtoi => 10,
                        SysFuncId::StrAtohex => 16,
                        SysFuncId::StrAtooct => 8,
                        _ => 2,
                    };
                    let n = parse_radix_prefix(&b, radix);
                    Value::from_i128((n as i32) as i128, 32, true)
                }
                None => Value::xs(32, true),
            },
            SysFuncId::StrAtoreal => match self.handle_str_bytes(args.first()) {
                Some(b) => Value::from_f64(parse_real_prefix(&b)),
                None => Value::xs(64, true),
            },
            // v7 shape, features not wired yet (elaborate still rejects the
            // names): defensive X at each func's declared self-width.
            // `ValuePlusargs` here = unsupported placement (the legal direct-rhs
            // form is intercepted statement-level).
            SysFuncId::Fopen | SysFuncId::ValuePlusargs => Value::xs(32, true),
            // G1 (IEEE §6.16): an EXPRESSION-context `$sformatf` reaches eval ONLY
            // as elaborate's string-concat desugar — `$sformatf("%s%s…%s", p0, p1,
            // …)`, fmt = "%s"×N, args[1..] = the N concat parts. It renders to a
            // STRING-domain value so `$display("%s", {a,b})`, `{a,b}=="…"`, and
            // func/task args all see the concatenated bytes. The render matches the
            // statement-assign path's `%s` handler byte-for-byte (the oracle): a
            // string-literal Const → its decoded text; a string-domain value → its
            // exact bytes; any other integral value → its packed char bytes (§6.16).
            // (The statement-level `s = $sformatf(...)` form is intercepted before
            // eval; the kernel `format_args_str` honors arbitrary specs there.)
            SysFuncId::Sformatf => {
                let mut bytes: Vec<u8> = Vec::new();
                let (mut last, mut from) = (None, 0);
                for &p in args.iter().skip(1) {
                    // The copies of a replication: one node, evaluated once (§11.4.12.1).
                    if last == Some(p) {
                        let to = bytes.len();
                        bytes.extend_from_within(from..to);
                        from = to;
                        continue;
                    }
                    (last, from) = (Some(p), bytes.len());
                    if let Some(s) = self.const_str_arg(p) {
                        bytes.extend_from_slice(&s);
                    } else {
                        let v = self.eval(p);
                        if v.is_str {
                            bytes.extend_from_slice(&v.to_str_bytes());
                        } else {
                            bytes.extend_from_slice(&crate::builtins::fmt_packed_chars(&v));
                        }
                    }
                }
                Value::from_str_bytes(&bytes)
            }
            // Round-9 FIO: $feof is PURE — read the fd's EOF flag through the
            // NetReader. `SimState` overrides `fd_eof` with the live file state;
            // the native-eval fakes keep the default X. Mirrors `k_feof`'s VALUE
            // contract exactly (pre-opened fd → 0, bad/closed fd → −1, else the
            // EOF flag), minus the bad-fd warning (eval is `&self`; the direct-rhs
            // `e = $feof(fd)` form still warns via `k_feof`). Re-evaluated each
            // iteration of `while (!$feof(fd))` — exactly correct for a pure fn.
            SysFuncId::Feof => match args.first().map(|&a| self.eval(a)) {
                Some(v) if !v.has_xz() => self.nets.fd_eof(v.to_u64().unwrap_or(0) as u32),
                _ => Value::from_i128(-1, 32, true),
            },
            // v9 shape-bump placeholders: the side-effecting file-read family,
            // $dist_*, and the $cast function form are all intercepted at the
            // statement level (direct rhs of a blocking assign) once ranks 5-6
            // wire them; in a non-intercepted eval context they yield X (the
            // same contract as `Fopen`/`ValuePlusargs`). elaborate emits none
            // of these yet, so this arm is dead until then.
            SysFuncId::Fgets
            | SysFuncId::Fscanf
            | SysFuncId::Sscanf
            | SysFuncId::Fread
            | SysFuncId::Fgetc
            | SysFuncId::Ungetc
            | SysFuncId::DistUniform
            | SysFuncId::DistNormal
            | SysFuncId::DistExponential
            | SysFuncId::DistPoisson
            | SysFuncId::DistChiSquare
            | SysFuncId::DistT
            | SysFuncId::DistErlang
            | SysFuncId::Cast => Value::xs(32, true),
            // ── v19: N6 real-math (IEEE §20.8.2), computed via the vendored
            //   pure-Rust libm (3-OS byte-identical). An integral argument
            //   coerces to real (signed); a real argument is used as-is. Domain
            //   errors (e.g. $sqrt(-1), $acos(2), $ln(0)) propagate NaN/±inf
            //   exactly like C/iverilog. PURE — no seed/heap mutation. ──
            SysFuncId::Ln
            | SysFuncId::Log10
            | SysFuncId::Exp
            | SysFuncId::Sqrt
            | SysFuncId::Pow
            | SysFuncId::Floor
            | SysFuncId::Ceil
            | SysFuncId::Sin
            | SysFuncId::Cos
            | SysFuncId::Tan
            | SysFuncId::Asin
            | SysFuncId::Acos
            | SysFuncId::Atan
            | SysFuncId::Atan2
            | SysFuncId::Hypot
            | SysFuncId::Sinh
            | SysFuncId::Cosh
            | SysFuncId::Tanh
            | SysFuncId::Asinh
            | SysFuncId::Acosh
            | SysFuncId::Atanh => {
                let real_arg = |i: usize| -> f64 {
                    match args.get(i) {
                        Some(&a) => {
                            let v = self.eval(a);
                            // An integral operand converts (`Value::to_f64`, §6.12.2: each
                            // x/z bit reads 0 — `$sqrt(4'bx011)` is 1.732051 in all three
                            // oracles, and was `$sqrt(0.0)`; any width).
                            v.to_f64().unwrap_or(0.0)
                        }
                        None => 0.0,
                    }
                };
                let x = real_arg(0);
                let r = match which {
                    SysFuncId::Ln => libm::log(x),
                    SysFuncId::Log10 => libm::log10(x),
                    SysFuncId::Exp => libm::exp(x),
                    SysFuncId::Sqrt => libm::sqrt(x),
                    SysFuncId::Pow => libm::pow(x, real_arg(1)),
                    SysFuncId::Floor => libm::floor(x),
                    SysFuncId::Ceil => libm::ceil(x),
                    SysFuncId::Sin => libm::sin(x),
                    SysFuncId::Cos => libm::cos(x),
                    SysFuncId::Tan => libm::tan(x),
                    SysFuncId::Asin => libm::asin(x),
                    SysFuncId::Acos => libm::acos(x),
                    SysFuncId::Atan => libm::atan(x),
                    SysFuncId::Atan2 => libm::atan2(x, real_arg(1)),
                    SysFuncId::Hypot => libm::hypot(x, real_arg(1)),
                    SysFuncId::Sinh => libm::sinh(x),
                    SysFuncId::Cosh => libm::cosh(x),
                    SysFuncId::Tanh => libm::tanh(x),
                    SysFuncId::Asinh => libm::asinh(x),
                    SysFuncId::Acosh => libm::acosh(x),
                    SysFuncId::Atanh => libm::atanh(x),
                    _ => unreachable!("real-math arm gates on the same id set"),
                };
                Value::from_f64(r)
            }
        }
    }

    /// `$signed`/`$unsigned`/`$time`/`$clog2` in context: cast preserves width
    /// but flips sign; $time/$clog2 produce a fixed-width value then extend.
    pub(crate) fn eval_sysfunc_ctx(
        &self,
        which: SysFuncId,
        args: &[u32],
        w: u32,
        eff_signed: bool,
    ) -> Value {
        // R2 (round-36): THE pure-system-function seam. Every `Expr::SysFunc`
        // reaches the evaluator through here (`eval_core`'s `SysFunc` arm is its
        // only caller), so one wrapper covers `.len()`, `.substr()`, `.size()`,
        // `.sum()`, `$clog2`, the real-math family and the rest of the pure half
        // — the string and queue reads the report names, which never touch the
        // statement-effect funnel below.
        //
        // ⚠️ The counter is INSIDE the profiled span on purpose: the argument
        // expressions are evaluated by the arms, so a nested `$sformatf` in an
        // argument is charged to its own row and subtracted from this one.
        match self.nets.builtin_prof() {
            None => self.eval_sysfunc_ctx_inner(which, args, w, eff_signed),
            Some(p) => {
                let frame = p.enter();
                let v = self.eval_sysfunc_ctx_inner(which, args, w, eff_signed);
                p.leave(sim_ir::sysfunc_name(which), frame);
                v
            }
        }
    }

    fn eval_sysfunc_ctx_inner(
        &self,
        which: SysFuncId,
        args: &[u32],
        w: u32,
        eff_signed: bool,
    ) -> Value {
        match which {
            SysFuncId::Signed => {
                // operand at its OWN self width. `$signed` re-stamps it signed, but
                // the EXTENSION FILL is governed by `eff_signed` (= self-signed AND
                // ctx_signed), NOT the unconditional cast: under the global-unsigned
                // rule (§5.5.1) an unsigned sibling makes the whole region unsigned,
                // so `$signed(x)` must ZERO-extend there, not sign-extend. Setting
                // `.signed = eff_signed` BEFORE the resize makes the fill policy
                // unambiguously flag-driven.
                let mut a = self.eval(args[0]);
                a.signed = eff_signed;
                a.resize_keep_sign(w, eff_signed)
            }
            SysFuncId::Unsigned => {
                let mut a = self.eval(args[0]);
                a.signed = false;
                a.resize_keep_sign(w, false) // unsigned cast → zero-extend
            }
            // §6.12.2 in a context WIDER than the node's own 128 bits: the assignment
            // conversion's destination is the context, so convert at its width —
            // `real_to_int_round` is exact at any width. Extending the 128-bit image
            // instead kept only the low 128 bits of a real with |x| ≥ 2^127: the inline
            // lane's `RealToInt(e) + <w-bit signed 0>` bound `g(1e40)` into a 192-bit
            // formal as `00000000000000006329f1c35ca5…` where both oracles hold
            // `000000000000001d6329f1c35ca5…`. At 128 bits or less the node's value
            // truncated to the context is the same number, so that arm is unchanged.
            SysFuncId::RealToInt if w > 128 => {
                let x = args
                    .first()
                    .and_then(|&a| self.eval(a).to_f64())
                    .unwrap_or(0.0);
                let mut v = crate::value::real_to_int_round(x, w, true);
                v.signed = eff_signed;
                v
            }
            // $time/$realtime (64-bit) and $clog2 (32-bit): natural value, then
            // resize to context (zero/sign per eff_signed).
            _ => self
                .eval_sysfunc(which, args)
                .resize_keep_sign(w, eff_signed),
        }
    }

    // ── helpers ────────────────────────────────────────────────────────────

    pub(crate) fn truthiness(&self, a: &Value) -> Tri {
        truthiness(a)
    }
}
/// IEEE truthiness of a value, as a FREE function so the tier-3 width-specialized
/// evaluator asks the same question the generic one does (`&&`, `||`, `!`, a branch
/// condition). It never used `self`; the method above delegates, so every prior call
/// site is byte-identical.
pub(crate) fn truthiness(a: &Value) -> Tri {
    // A real is logically true iff it is != 0.0 (IEEE 1364: `-0.0 == 0.0`,
    // so both signed zeros are FALSE; NaN != 0.0 → truthy). Reinterpreting a
    // real's f64 bits as a 4-state vector would wrongly read `-0.0`
    // (sign bit set, value zero) as true in `if`/`!`/ternary/`&&`/`||`.
    if a.is_real {
        return if a.to_f64().unwrap_or(0.0) != 0.0 {
            Tri::True
        } else {
            Tri::False
        };
    }
    // ≤64 bits is the overwhelming majority and answers in three mask tests
    // instead of a per-bit loop with a `get_vu` call per bit. It is not a second
    // rule: `truthiness_word` asks the SAME three questions in the same order,
    // and the loop below stays the definition for wider values.
    //
    // Measured on picorv32 (tier-3, release, `/usr/bin/sample`): this function
    // was 9.3% of the run before the fast path, because a 32-bit condition cost
    // 32 iterations.
    if a.width <= 64 {
        return truthiness_word(
            a.val.first().copied().unwrap_or(0),
            a.unk.first().copied().unwrap_or(0),
            crate::value::low_mask(a.width),
        );
    }
    let mut any_unknown = false;
    for i in 0..a.width {
        let (v, u) = a.get_vu(i);
        if u == 0 && v == 1 {
            return Tri::True;
        }
        if u != 0 {
            any_unknown = true;
        }
    }
    if any_unknown {
        Tri::Unknown
    } else {
        Tri::False
    }
}

/// IEEE truthiness of ONE ≤64-bit `(val, unk)` word pair, `m` masking the bits
/// that belong to the value.
///
/// The plane-level entry point of the rule above, so a caller that already holds
/// planes (the tier-3 W evaluator) asks the question without materialising a
/// 72-byte `Value` first — measured as 11.6% of a picorv32 run spent in
/// `one_word_value` alone.
///
/// The three questions are the loop's, in the loop's order: a DEFINITE 1
/// anywhere is true; otherwise any x or z at all is unknown; otherwise false.
/// (`z` is `val=1, unk=1`, which `val & !unk` correctly excludes from the first
/// test and `unk` correctly includes in the second.)
#[inline]
pub(crate) fn truthiness_word(val: u64, unk: u64, m: u64) -> Tri {
    if (val & !unk & m) != 0 {
        Tri::True
    } else if (unk & m) != 0 {
        Tri::Unknown
    } else {
        Tri::False
    }
}

pub(crate) fn ipow_signed(base: i128, exp: i128) -> u128 {
    if exp < 0 {
        // negative exponent on integers → 0 (except base==1 → 1, base==-1 → ±1)
        return match base {
            1 => 1,
            -1 => {
                if exp % 2 == 0 {
                    1
                } else {
                    (-1i128) as u128
                }
            }
            _ => 0,
        };
    }
    let mut acc: i128 = 1;
    let mut e = exp;
    let mut b = base;
    while e > 0 {
        if e & 1 == 1 {
            acc = acc.wrapping_mul(b);
        }
        b = b.wrapping_mul(b);
        e >>= 1;
    }
    acc as u128
}
