//! split part of `builtins` (mechanical move).

use super::*;

pub(crate) fn render_template<N: crate::eval::NetReader + ?Sized>(
    st: &SimState,
    nets: &N,
    template: &[u8],
    args: &[u32],
    argi: &mut usize,
    out: &mut Vec<u8>,
) {
    // Q-STRBYTES: the template is BYTES and so is `out` — RTL text is not UTF-8
    // (IEEE 1800-2017 §21.2.1.8, 8 bits per character), and a byte >= 0x80 in a
    // literal, a string value or a packed value must reach every sink unchanged.
    // Only ASCII bytes are spec / flag syntax, so the walk below consumes exactly
    // what the old `char` walk consumed.
    let mut chars = template.iter().copied().peekable();
    // The last plain `%s`: its argument, and where its text begins and ends in `out`.
    let mut copy: Option<(u32, usize, usize)> = None;

    while let Some(c) = chars.next() {
        if c != b'%' {
            out.push(c);
            continue;
        }
        // optional width/flags: %0d, %5h, %8.2f, %-5d, %+d …  (v1 records `0` for
        // integer specs; width/precision are threaded into the real `%f/%e/%g`
        // formatters; `-` left-justifies, `+` forces a sign).
        let mut min_zero = false;
        let mut left_just = false;
        let mut plus = false;
        let mut width_digits = String::new();
        while let Some(&d) = chars.peek() {
            if d == b'-' && width_digits.is_empty() {
                // `-` (left-justify) flag: the content right-pads with spaces to
                // the field width and OVERRIDES the `0` flag (iverilog-pinned:
                // `%-05d` of 42 → "42   ", spaces not zeros). It must PRECEDE the
                // width digits — iverilog itself rejects `%0-5d` (echoes it raw),
                // so gating on an empty width run keeps that malformed order loud.
                left_just = true;
                chars.next();
            } else if d == b'+' && width_digits.is_empty() {
                // `+` flag: force a leading `+` on a non-negative SIGNED-decimal
                // (`%d`) or real (`%f/%e/%g`) value (iverilog ignores it for the
                // unsigned `%h/%o/%b`, `%t`, `%c`). Order-independent with `-`.
                plus = true;
                chars.next();
            } else if d == b'0' && width_digits.is_empty() {
                min_zero = true;
                width_digits.push('0');
                chars.next();
            } else if d.is_ascii_digit() {
                width_digits.push(d as char);
                chars.next();
            } else {
                break;
            }
        }
        let mut prec_digits = String::new();
        let mut has_prec = false;
        if chars.peek() == Some(&b'.') {
            has_prec = true;
            chars.next();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    prec_digits.push(d as char);
                    chars.next();
                } else {
                    break;
                }
            }
        }
        let field_width: Option<usize> = width_digits
            .trim_start_matches('0')
            .parse::<usize>()
            .ok()
            .or_else(|| {
                if width_digits.chars().all(|c| c == '0') && !width_digits.is_empty() {
                    Some(0)
                } else {
                    None
                }
            });
        let precision: Option<usize> = if has_prec {
            Some(prec_digits.parse::<usize>().unwrap_or(0))
        } else {
            None
        };
        let spec = chars.next().unwrap_or(b'%');
        match spec {
            b'%' => out.push(b'%'),
            // P2-11: hierarchical scope of the EXECUTING process (was: always
            // the literal "top"). Strobe/monitor renders restore the
            // REGISTERING process's scope first (FmtCapture.scope).
            b'm' | b'M' => {
                // N1: `%m` inside a subroutine body reports `module.function`
                // (IEEE §21.2.1) — append the active frame-subroutine name(s), resolved
                // from FuncId via `func_names`. Empty stack (module-level) ⇒ just
                // `cur_scope`, byte-identical to before.
                let scope = m_scope(st);
                diag::fmt::push_justified(out, scope.as_bytes(), field_width, left_just);
            }
            b't' | b'T' => {
                // `%T` aliases `%t` (consumes one time arg). Full §21.3.2 semantics:
                // the arg (a time in the DISPLAYING module's unit) is rescaled to the
                // `$timeformat` units (default: the global precision) and justified
                // in the min field width (default 20; an explicit `%Nt`/`%0t`
                // OVERRIDES it — iverilog-pinned).
                let v = next_arg_with(st, nets, args, argi);
                out.extend_from_slice(&fmt_time_spec(st, &v, field_width, min_zero, left_just));
            }
            b'd' | b'D' => {
                let v = next_arg_with(st, nets, args, argi);
                // IEEE 1364 %d: right-justify in a field width. `%0d` ⇒ minimal;
                // `%Nd` ⇒ width N; bare `%d` ⇒ the operand's default decimal width
                // (digit count of its max value). An X/Z prints as a right-justified
                // `x`/`z` in that field, like a numeric value.
                let mut s = fmt_dec(&v);
                // `+` forces a leading sign on a NON-negative value (iverilog:
                // `%+d` of 42 → "+42", of x → "+X"; a negative already carries
                // `-`). The sign counts toward the field width.
                if plus && !s.starts_with('-') {
                    s.insert(0, '+');
                }
                // `%0d` (bare leading zero, no width) = minimal; `%0Nd` = zero-pad
                // to N (sign-aware: "-42"→"-00042"); `%Nd` = space-pad to N; bare
                // `%d` = the operand's default decimal field width (iverilog-pinned).
                // bare `%d` of a REAL has NO default field width — iverilog prints
                // the rounded value unpadded (`%d` of 4.0 → "4", not the 20-wide u64
                // field `dec_field_width(64)` would give). Rules = `diag::fmt::pad_dec`.
                let default_w = if v.is_real {
                    0
                } else {
                    dec_field_width(v.width, v.signed)
                };
                out.extend_from_slice(
                    diag::fmt::pad_dec(&s, min_zero, field_width, left_just, default_w).as_bytes(),
                );
            }
            b'h' | b'H' | b'x' | b'X' => {
                let v = next_arg_with(st, nets, args, argi);
                out.extend_from_slice(
                    fmt_radix(&v, 4, min_zero, field_width, left_just).as_bytes(),
                );
            }
            b'o' | b'O' => {
                let v = next_arg_with(st, nets, args, argi);
                out.extend_from_slice(
                    fmt_radix(&v, 3, min_zero, field_width, left_just).as_bytes(),
                );
            }
            b'b' | b'B' => {
                let v = next_arg_with(st, nets, args, argi);
                out.extend_from_slice(
                    fmt_radix(&v, 1, min_zero, field_width, left_just).as_bytes(),
                );
            }
            b'f' | b'F' | b'g' | b'G' | b'e' | b'E' => {
                let v = next_arg_with(st, nets, args, argi);
                let spec = spec as char;
                let s = fmt_real(&v, spec, field_width, precision, left_just, min_zero, plus);
                // `%E`/`%G` uppercase the exponent letter and non-finite labels
                // (iverilog: `%E` → "1.5E+20", `%G` → "1E-05", `%E` of inf → "INF").
                // `%F` is identical to `%f` for ALL values including inf/nan — iverilog
                // outputs lowercase "inf"/"nan" for `%F` (only `%E`/`%G` uppercase them).
                if spec == 'E' || spec == 'G' {
                    // ASCII-only output (digits/`.`/`-`/`+`/`e`/inf/nan) — uppercase
                    // affects only `e`→`E` and inf/nan→INF/NAN.
                    out.extend_from_slice(s.to_ascii_uppercase().as_bytes());
                } else {
                    out.extend_from_slice(s.as_bytes());
                }
            }
            b'c' | b'C' => {
                // The LOW byte itself (§21.2.1.8), not its Latin-1 re-encoding.
                let v = next_arg_with(st, nets, args, argi);
                diag::fmt::push_justified(out, &[char_of(&v)], field_width, left_just);
            }
            b's' | b'S' => {
                let e = args.get(*argi).copied();
                *argi += 1;
                // The copies of a replication: one node, evaluated once (§11.4.12.1).
                let bare = field_width.is_none() && !left_just;
                match copy {
                    Some((x, from, to)) if bare && e == Some(x) && to == out.len() => {
                        out.extend_from_within(from..to);
                        copy = Some((x, to, out.len()));
                        continue;
                    }
                    _ => {}
                }
                let from = out.len();
                // Build the content string, then justify it in the field width (a
                // MINIMUM — a longer string overflows, it is never truncated). The
                // content for an explicit-width `%Ns`/`%0s` on a packed reg is its
                // leading-NUL-stripped form; a RIGHT-justified bare `%s` keeps the
                // full reg-width form (NUL → space). A string literal / string-domain
                // value renders its exact text either way. (iverilog-pinned: 64-bit
                // "hello" → `%s` "   hello", `%2s` "hello", `%10s` "     hello".)
                //
                // Under `-` on a packed reg with NO explicit width, iverilog strips
                // the NUL padding and LEFT-justifies in the reg's byte width (`%-s`
                // of a 64-bit "cpu0" → "cpu0    ", not the NUL→space "    cpu0"), so
                // a default width is supplied and the stripped content used.
                let (content, default_w) = match e {
                    // string LITERAL (StrUtf8): decoded text (the classic fmt-arg
                    // path). A NUMERIC const (e.g. `%s` of 16'h0041) is deliberately
                    // NOT matched here — it falls through to the packed-value branch
                    // below so it renders via fmt_packed_chars (NUL byte → space,
                    // full reg width), byte-identical to the runtime-value path.
                    // const_string would instead strip trailing NUL and emit an
                    // embedded NUL literally (iverilog renders every 0x00 as a space).
                    Some(eid)
                        if matches!(
                            st.ir.exprs.get(eid as usize),
                            Some(sim_ir::Expr::Const { val })
                                if st.ir.consts[*val as usize].repr
                                    == sim_ir::ConstRepr::StrUtf8
                        ) =>
                    {
                        // No reader: this arm is guarded on `Expr::Const` of `StrUtf8` just
                        // above, so the value is a string LITERAL and its decode cannot touch
                        // a net. Its BYTES (Q-STRBYTES): `%s` of "\310A" is c8 41.
                        let Some(sim_ir::Expr::Const { val }) = st.ir.exprs.get(eid as usize)
                        else {
                            unreachable!("matched just above")
                        };
                        (crate::builtins::const_bytes(st.ir, *val), None)
                    }
                    // A NESTED `$sformatf` argument (`$sformatf("<%s>", $sformatf(…))`,
                    // and every string CONCAT, which elaborate desugars to exactly that
                    // shape). It must be rendered through THIS formatter: the generic
                    // `eval_sysfunc` arm cannot see a format string and would dump the raw
                    // args, so the inner text came back blank — `<%s>` of `$sformatf("%0d",
                    // 7)` printed `<   >`. That blank is why the `$sformatf` hoist exists at
                    // all, and why it could not reach a frame FUNCTION body, whose temp
                    // would have to be a module net.
                    Some(eid)
                        if matches!(
                            st.ir.exprs.get(eid as usize),
                            Some(sim_ir::Expr::SysFunc {
                                which: sim_ir::SysFuncId::Sformatf,
                                ..
                            })
                        ) =>
                    {
                        let Some(sim_ir::Expr::SysFunc { args: sa, .. }) =
                            st.ir.exprs.get(eid as usize)
                        else {
                            unreachable!("matched just above")
                        };
                        let (f, rest) = (sa.first().copied(), sa.get(1..).unwrap_or(&[]).to_vec());
                        (
                            crate::builtins::format_args_str_with(st, nets, f, &rest, None),
                            None,
                        )
                    }
                    Some(eid) => {
                        let v = st.eval_expr_with(nets, eid);
                        if v.is_str {
                            // v7 P2-C: a STRING-domain value renders its EXACT bytes.
                            (v.to_str_bytes(), None)
                        } else if left_just {
                            // stripped content + default field = reg byte width.
                            let nbytes = (v.width as usize).div_ceil(8).max(1);
                            (fmt_packed_chars_min(&v), Some(nbytes))
                        } else if field_width.is_some() {
                            // `%0s` / `%Ns` strip leading NUL padding (all-NUL → "").
                            (fmt_packed_chars_min(&v), None)
                        } else {
                            // bare `%s` pads to the reg width (NUL → space).
                            (fmt_packed_chars(&v), None)
                        }
                    }
                    None => (Vec::new(), None),
                };
                // Explicit width wins over the packed-reg default; `justify`
                // right-pads spaces when `-` is set, else left-pads (byte-identical
                // to the old match when `left_just` is false and `default_w` None).
                diag::fmt::push_justified(out, &content, field_width.or(default_w), left_just);
                copy = e.filter(|_| bare).map(|x| (x, from, out.len()));
            }
            // P0-8③: the remaining IEEE specs CONSUME their argument — leaving
            // them unconsumed shifted every later spec onto the wrong arg.
            b'v' | b'V' => {
                let v = next_arg_with(st, nets, args, argi);
                diag::fmt::push_justified(
                    out,
                    strength_form(&v).as_bytes(),
                    field_width,
                    left_just,
                );
            }
            // binary-dump specs: consume; vitamin emits no text for them (v1 —
            // the IEEE form writes raw bytes, useless in a text log).
            b'u' | b'U' | b'z' | b'Z' => {
                let _ = next_arg_with(st, nets, args, argi);
            }
            // `%p` (SV assignment pattern, §21.2.1.7) — the one conversion that
            // asks for a RENDERING rather than for a value, and therefore the one
            // whose argument may denote a whole aggregate. The two rules and the
            // measured verilator format live in `builtins::pattern`.
            //
            // The argument eid is PEEKED before it is consumed: an aggregate has no
            // scalar value, so `next_arg_with` must not be the thing that decides.
            // `Signal { word: None }` is the shape elaborate emits for a whole
            // aggregate in this position — and only in this position, because a
            // whole aggregate anywhere else is still E3009.
            //
            // RESIDUAL (no oracle to match, and no net to render): an UNPACKED
            // struct and a fixed-size array of `string` are not declarable in vita
            // at all (E3010 at the declaration), so `'{x:7, y:-2}` has nothing to
            // render from. That is a declaration gap, not a `%p` gap.
            b'p' | b'P' => {
                let aggregate =
                    args.get(*argi)
                        .copied()
                        .and_then(|eid| match st.ir.exprs.get(eid as usize) {
                            Some(sim_ir::Expr::Signal { net, word: None }) => {
                                crate::builtins::pattern_of_net(st, nets, *net)
                            }
                            _ => None,
                        });
                match aggregate {
                    Some(s) => {
                        *argi += 1;
                        diag::fmt::push_justified(out, &s, field_width, left_just);
                    }
                    None => {
                        let v = next_arg_with(st, nets, args, argi);
                        out.extend_from_slice(&crate::builtins::pattern_scalar(
                            &v,
                            min_zero,
                            field_width,
                            precision,
                            left_just,
                            plus,
                        ));
                    }
                }
            }
            // An unknown spec byte is echoed after its `%` (a multi-byte UTF-8
            // character's continuation bytes follow as ordinary text: same bytes).
            other => {
                out.push(b'%');
                out.push(other);
            }
        }
    }
}

/// `%s` on a packed value: width/8 bytes MSB-first, NUL bytes render as
/// spaces (iverilog live pin, probe t7); every other byte is itself.
pub(crate) fn fmt_packed_chars(v: &Value) -> Vec<u8> {
    diag::fmt::packed_chars(&packed_bytes_msb(v), false)
}

/// The bytes of a packed value MSB-first (ceil(width/8), ≥1), x/z masked to 0.
pub(crate) fn packed_bytes_msb(v: &Value) -> Vec<u8> {
    let nbytes = (v.width as usize).div_ceil(8).max(1);
    (0..nbytes).rev().map(|bi| packed_byte(v, bi)).collect()
}

/// Byte `bi` of a packed value (LSB byte = 0). Unknown (x/z) bits are masked OFF
/// before the byte is read — so an x byte (val=0) AND a z byte (val=1,unk=1) both
/// read as `0` (a NUL → rendered as a space), matching iverilog. vita's z-bit
/// encoding is val=1, which would otherwise leak `0xFF`.
pub(crate) fn packed_byte(v: &Value, bi: usize) -> u8 {
    let bit = bi * 8;
    let w = bit / 64;
    let known = v.val.get(w).copied().unwrap_or(0) & !v.unk.get(w).copied().unwrap_or(0);
    (known >> (bit % 64)) as u8
}

/// `%0s` on a packed value: like [`fmt_packed_chars`] but the LEADING NUL bytes
/// (the high zero-byte padding of a string in a wider reg) are dropped rather than
/// rendered as spaces. Once the first non-NUL byte is seen, every later byte is
/// emitted (an embedded or trailing NUL still becomes a space). An all-NUL value
/// yields the empty string. iverilog-pinned: 64-bit "hello" → "hello"; "hi\0\0" →
/// "hi  "; "\0h\0i" → "h i"; all-NUL → "".
pub(crate) fn fmt_packed_chars_min(v: &Value) -> Vec<u8> {
    diag::fmt::packed_chars(&packed_bytes_msb(v), true)
}

/// `next_arg` against an alternate net store — see `format_args_str_with`.
pub(crate) fn next_arg_with<N: crate::eval::NetReader + ?Sized>(
    st: &SimState,
    nets: &N,
    args: &[u32],
    argi: &mut usize,
) -> Value {
    let e = args.get(*argi).copied();
    *argi += 1;
    e.map(|x| st.eval_expr_with(nets, x))
        .unwrap_or_else(Value::x1)
}

/// IEEE %d default field width = decimal digit count of an `n`-bit operand's max
/// value (`2^n − 1`): 1-bit→1, 8-bit→3, 32-bit→10. Computed exactly up to 128 bits,
/// then via `n·log10(2)` (a column-alignment hint; exactness beyond 128 is moot).
pub(crate) fn dec_field_width(n: u32, signed: bool) -> usize {
    diag::fmt::dec_field_width(n, signed)
}

/// IEEE 1800 §21.2.1.2 letter for a bit range `[lo,hi)` that contains ≥1 unknown
/// bit. The letter is LOWERCASE only when the group is UNIFORM — no known bit AND
/// a single unknown kind (entirely x → `x`, entirely z → `z`). ANY mixing —
/// known+unknown, or x+z together — is UPPERCASE (`X` if any x, else `Z`). x takes
/// precedence over z. `None` when the group is fully known. (iverilog-pinned: e.g.
/// `8'bxxxxzzzz` prints `X`, not `x`.)
pub(crate) fn unknown_group_char(v: &Value, lo: u32, hi: u32) -> Option<char> {
    let (mut has_known, mut has_x, mut has_z) = (false, false, false);
    for i in lo..hi {
        let (val, unk) = v.get_vu(i);
        if unk == 1 {
            if val == 0 {
                has_x = true; // x = (val0, unk1); z = (val1, unk1)
            } else {
                has_z = true;
            }
        } else {
            has_known = true;
        }
    }
    if !has_x && !has_z {
        return None;
    }
    let uppercase = has_known || (has_x && has_z);
    Some(match (uppercase, has_x) {
        (false, true) => 'x',  // uniform all-x, no known
        (false, false) => 'z', // uniform all-z, no known
        (true, true) => 'X',   // mixed (known and/or x+z), some x
        (true, false) => 'Z',  // mixed, all unknowns are z
    })
}

/// %d: decimal. A value with any X/Z renders one §21.2.1.2 letter for the whole
/// field (`x`/`z` if entirely unknown, `X`/`Z` if partially). A real ROUNDS
/// half-away (saturating to i64 extremes; NaN → 0).
pub(crate) fn fmt_dec(v: &Value) -> String {
    if v.is_real {
        let x = v.to_f64().unwrap_or(0.0);
        // round half-away; large |x| SATURATES to i64::MAX/MIN; NaN.round() as i64 == 0.
        return format!("{}", x.round() as i64);
    }
    if let Some(c) = unknown_group_char(v, 0, v.width) {
        return c.to_string();
    }
    // Exact decimal at ANY width (Phase-1.x ⑥): a wide signed value renders
    // sign + two's-complement magnitude; unsigned long-divides by 10^19.
    // (%d used to render signed >64 as unsigned and TRUNCATE past 128 bits.)
    let n = crate::value::nwords(v.width).max(1);
    let mut words: Vec<u64> = (0..n).map(|k| v.val.get(k).copied().unwrap_or(0)).collect();
    let neg = v.signed && v.width >= 1 && v.get_vu(v.width - 1).0 == 1;
    if neg {
        words = crate::eval::mw_mask(crate::eval::mw_neg(&words), v.width);
    }
    let s = crate::eval::mw_decimal(&words);
    if neg {
        format!("-{s}")
    } else {
        s
    }
}

/// `%t` (IEEE 1800 §21.3.2): render a time VALUE (expressed in the displaying
/// module's time unit) per the live `$timeformat` state. iverilog-pinned:
/// - display value = arg × M (the module unit in ticks), decimal-shifted by
///   `units_exp − global_prec_exp` places (default units = the global precision,
///   so a 1ns/1ps module shows ps: `%0t` of `$time`=5 → "5000");
/// - INTEGER args are exact decimal-string math and TRUNCATE the fraction to
///   `prec` digits (9995ns @ −6/prec 1 → "9.9", never rounds); REAL args go
///   through f64 and round like `%f` (5.556 @ prec 2 → "5.56");
/// - an unknown-bearing integer keeps its collapsed x/X/z/Z char while the net
///   shift only APPENDS zeros ("X000", "X.00 ns") and falls back to numeric with
///   the unknown bits cleared once the shift cuts into the digits ("0.00us");
/// - the suffix appends verbatim; the result is right-justified in the explicit
///   `%Nt`/`%0t` width if given, else the min field width (default 20); a
///   NEGATIVE min width LEFT-justifies in |width|.
pub(crate) fn fmt_time_spec(
    st: &SimState,
    v: &Value,
    explicit_width: Option<usize>,
    min_zero: bool,
    left_just: bool,
) -> Vec<u8> {
    let (units_exp, prec, suffix, minw): (i32, usize, &[u8], i64) = match &st.timeformat {
        Some(tf) => (
            tf.units_exp,
            tf.prec as usize,
            tf.suffix.as_slice(),
            tf.minw as i64,
        ),
        None => (st.global_prec_exp as i32, 0, b"", 20),
    };
    let k = units_exp as i64 - st.global_prec_exp as i64;
    let m = st.fmt_mult().max(1);
    // M is 10^(unit_exp − global_prec_exp) by the timescale-wiring contract, so
    // ilog10 recovers the exponent and the integer path stays exact string math.
    let mz = m.ilog10() as i64;
    debug_assert_eq!(10u64.checked_pow(mz as u32), Some(m));
    let shift = mz - k; // net decimal shift: ≥0 appends zeros, <0 cuts into digits
    let body = if v.is_real {
        // `$realtime`-style value: scale in f64, then %f-round to `prec` digits
        // (fmt_real's signed zero and non-finite C spelling: `%t` of -0.0 is "-0"
        // in iverilog, sv2v and verilator).
        let x = v.to_f64().unwrap_or(0.0) * (m as f64) / 10f64.powi(k as i32);
        if x.is_finite() {
            format!("{x:.prec$}")
        } else {
            nonfinite_c(x)
        }
    } else if let Some(c) = unknown_group_char(v, 0, v.width) {
        if shift >= 0 {
            // Collapsed unknown char + appended zeros + zero-filled fraction.
            let frac = if prec > 0 {
                format!(".{}", "0".repeat(prec))
            } else {
                String::new()
            };
            format!("{c}{}{frac}", "0".repeat(shift as usize))
        } else {
            // Scale-down goes numeric with unknown bits cleared (iverilog live).
            let mut cleared = v.clone();
            for i in 0..cleared.val.len() {
                let u = cleared.unk[i];
                cleared.val[i] &= !u;
                cleared.unk[i] = 0;
            }
            time_digits_shift(&fmt_dec(&cleared), shift, prec)
        }
    } else {
        time_digits_shift(&fmt_dec(v), shift, prec)
    };
    // The suffix is RTL text (bytes) and the width counts bytes (§21.2.1.8).
    let mut full = body.into_bytes();
    full.extend_from_slice(suffix);
    let width: i64 = explicit_width.map(|w| w as i64).unwrap_or(minw);
    let n = full.len() as i64;
    let pad_right = |mut full: Vec<u8>, k: i64| {
        full.resize(full.len() + k as usize, b' ');
        full
    };
    if left_just {
        // `%-Nt`: left-justify (space right-pad) in |width|, overriding `0`.
        let aw = width.abs();
        if n < aw {
            return pad_right(full, aw - n);
        }
    } else if width >= 0 {
        if n < width {
            // `%0Nt`: zero-fill; zeros go before any sign char (iverilog-pinned:
            // `%08t` of -1000 → "000-1000", not sign-aware like `%0Nd`).
            let fill = if min_zero { b'0' } else { b' ' };
            let mut p = vec![fill; (width - n) as usize];
            p.extend_from_slice(&full);
            return p;
        }
    } else if n < -width {
        // Negative min width ⇒ left-justify in |width| (iverilog-pinned).
        return pad_right(full, -width - n);
    }
    full
}

/// Shift the decimal point of an exact decimal string (optionally `-`-signed) by
/// `shift` places (≥0 appends zeros; <0 inserts a point) and TRUNCATE/zero-fill
/// the fraction to `prec` digits — the iverilog `%t` integer behavior (it never
/// rounds: 9.995 @ prec 1 renders "9.9").
pub(crate) fn time_digits_shift(digits: &str, shift: i64, prec: usize) -> String {
    let (sign, mag) = match digits.strip_prefix('-') {
        Some(m) => ("-", m),
        None => ("", digits),
    };
    let body = if shift >= 0 {
        // A zero value stays "0" — appending scale zeros would render "0000"
        // (iverilog-pinned: `%t` of $time=0 in a 1ns/1ps module is "0").
        let int_part = if mag == "0" {
            mag.to_string()
        } else {
            format!("{mag}{}", "0".repeat(shift as usize))
        };
        if prec > 0 {
            format!("{int_part}.{}", "0".repeat(prec))
        } else {
            int_part
        }
    } else {
        let p = (-shift) as usize;
        // Left-pad so at least one integer digit remains ("2" @ p=3 → "0002").
        let padded = if mag.len() <= p {
            format!("{}{mag}", "0".repeat(p + 1 - mag.len()))
        } else {
            mag.to_string()
        };
        let cut = padded.len() - p;
        if prec == 0 {
            padded[..cut].to_string()
        } else {
            let frac: String = padded[cut..]
                .chars()
                .chain(std::iter::repeat('0'))
                .take(prec)
                .collect();
            format!("{}.{frac}", &padded[..cut])
        }
    };
    format!("{sign}{body}")
}

/// `$timeformat` executor (§21.3.2): 0 args resets the defaults; 4 args set
/// (units, precision, suffix, min width). Elaborate guarantees the 0/4 arity
/// (1–3 args are a compile-time error, iverilog parity). Values are evaluated
/// at EXECUTION time (runtime-variable args are legal). A negative precision
/// clamps to 0. Units and min width are taken arithmetically like iverilog, but
/// each caps at a hostile-input bound (|units−precision| ≤ 64 decimal places,
/// |min width| ≤ 4096, precision ≤ 64 digits — the WIDE-ARITH-CAP pattern):
/// `$timeformat(-2_000_000_000, …)` would otherwise make `%t` allocate a
/// multi-GiB zero string. The caps sit far above every physical unit (the IEEE
/// table spans 2…−15) so no real testbench can observe them.
/// The suffix is %s-coerced NOW: a string-domain value keeps its exact bytes; a
/// packed value renders its NUL-stripped byte form (8'h6E → "n").
/// OBS-3: a `$vita_stage("label", vals…)` call — a no-op `Display` intercepted by
/// StmtId. Pure no-op unless `+STAGE_TRACE` armed `stage_enabled`; then append a
/// `stage.jsonl` line `{v,t,kind:"stage",label,idx,vals[]}` — `arg[0]` is the label
/// (string), args[1..] are the values (each formatted like `$display %0d`, as JSON
/// strings so x/z is representable). NEVER prints (a stage is a structured record).
///
/// Slice #6 threads the reader. The RAIL needs no routing — `stage_lines`,
/// `stage_idx` and `stage_enabled` are `SimState`, one object both kernels
/// borrow, and `$vita_stage` is an explicit CALL SITE rather than a change hook
/// (unlike `--probe`, which rides `note_change`). What was store-bound was the
/// two argument reads: an unthreaded label and value list record whatever the
/// ENGINE's slots hold, so a native run's `stage.jsonl` would be a trace of a
/// store the design never wrote — a G2 artifact that is silently wrong rather
/// than absent, the same failure mode A7's `coverage.json` had.
pub(crate) fn run_vita_stage<N: crate::eval::NetReader + ?Sized>(
    sched: &mut Scheduler,
    nets: Option<&N>,
    args: &[u32],
) -> Ctl {
    if !sched.st.stage_enabled {
        return Ctl::Continue; // no capture without +STAGE_TRACE
    }
    let label = args
        .first()
        .map(|&a| {
            let v = crate::builtins::eval_task_arg(sched, nets, a);
            String::from_utf8_lossy(&crate::eval::value_str_bytes(&v)).into_owned()
        })
        .unwrap_or_default();
    let vals: Vec<String> = args
        .iter()
        .skip(1)
        .map(|&a| fmt_dec(&crate::builtins::eval_task_arg(sched, nets, a)))
        .collect();
    let now = sched.st.now;
    let idx = sched.st.stage_idx;
    sched.st.stage_idx += 1;
    let mut line = String::from("{\"v\":1,\"t\":");
    line.push_str(&now.to_string());
    line.push_str(",\"kind\":\"stage\",\"label\":");
    crate::json_push_str(&mut line, &label);
    line.push_str(",\"idx\":");
    line.push_str(&idx.to_string());
    line.push_str(",\"vals\":[");
    for (i, v) in vals.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        crate::json_push_str(&mut line, v);
    }
    line.push_str("]}");
    sched.st.stage_lines.push(line);
    Ctl::Continue
}

/// `$timeformat`, optionally against an alternate net store.
///
/// Its arguments are deliberately allowed to be runtime values (iverilog-pinned),
/// so they are net reads that never touch the format engine — a `$timeformat`
/// with variable units read the ENGINE's store while the rest of a tier-3 run
/// read the arena. It also cannot be refused by task id: `$timeformat` lowers to
/// a `Display` plus a `timeformat_stmts` sid, so a refusal keyed on `which` is
/// structurally the wrong key. Threading it is what removes both problems.
pub(crate) fn run_timeformat_with<N: crate::eval::NetReader + ?Sized>(
    sched: &mut Scheduler,
    nets: Option<&N>,
    args: &[u32],
) -> Ctl {
    if args.is_empty() {
        sched.st.timeformat = None;
        return Ctl::Continue;
    }
    fn int_arg<N: crate::eval::NetReader + ?Sized>(
        sched: &Scheduler,
        nets: Option<&N>,
        args: &[u32],
        i: usize,
    ) -> i64 {
        args.get(i)
            .map(|&e| {
                crate::builtins::eval_task_arg(sched, nets, e)
                    .to_i128_signed()
                    .unwrap_or(0)
                    .clamp(i64::MIN as i128, i64::MAX as i128) as i64
            })
            .unwrap_or(0)
    }
    let gp = sched.st.global_prec_exp as i64;
    let units_exp = int_arg(sched, nets, args, 0).clamp(gp - 64, gp + 64) as i32;
    let prec = int_arg(sched, nets, args, 1).clamp(0, 64) as u32;
    let suffix = match args.get(2).copied() {
        // String LITERAL: exact text. Every OTHER expr — including a NUMERIC
        // literal — goes through the same value path (`fmt_packed_chars_min`),
        // so a literal 8'h6E and a reg holding 8'h6E render the identical "n"
        // (soundness review Q7: the old const_string route stripped trailing
        // NULs while the value route spaces them — value-dependent divergence).
        Some(eid) => match str_const_of_expr(sched.st, eid) {
            Some(text) => text,
            None => {
                let v = crate::builtins::eval_task_arg(sched, nets, eid);
                if v.is_str {
                    v.to_str_bytes()
                } else {
                    fmt_packed_chars_min(&v)
                }
            }
        },
        None => Vec::new(),
    };
    let minw = int_arg(sched, nets, args, 3).clamp(-4096, 4096) as i32;
    sched.st.timeformat = Some(crate::state::TfState {
        units_exp,
        prec,
        suffix,
        minw,
    });
    Ctl::Continue
}

/// C/iverilog spelling of a non-finite f64: lowercase `nan` (any sign — iverilog
/// never prints `-nan`) and `inf`/`-inf`. Rust's Display gives `NaN`, so every
/// real formatter must coerce here for `$display` parity (a silent-wrong
/// otherwise — caught by the N6 real-math domain-error oracle).
pub(crate) fn nonfinite_c(x: f64) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else if x < 0.0 {
        "-inf".to_string()
    } else {
        "inf".to_string()
    }
}

/// `%f`/`%e`/`%g` of a real Value (the arg may be an integer promoted to real).
/// `width`/`prec` are the optional field-width / precision modifiers (`%8.2f`).
pub(crate) fn fmt_real(
    v: &Value,
    spec: char,
    width: Option<usize>,
    prec: Option<usize>,
    left_just: bool,
    min_zero: bool,
    plus: bool,
) -> String {
    // An IEEE-754 negative zero keeps its sign under every real spec ("-0.000000",
    // "-0.000000e+00", "-0", the `%g` sign coming from the shared `fmt_g`):
    // iverilog, sv2v and verilator all render the stored bits, the way C's printf
    // does (§4.5.619). The value is not normalised here — what holds -0.0 is the
    // arithmetic (IEEE 754 negation, `$ceil(-0.3)`, a constant fold), and vita's
    // bits there equal verilator's; iverilog's "0" for a literal `-0.0` or a
    // constant fold is its value (`$realtobits` 0), not its rendering (ROADMAP §0).
    let x = v.to_f64().unwrap_or(0.0);
    let body = if !x.is_finite() {
        // nan / inf / -inf — spelled the C way for every spec (incl. %g, which
        // fmt_g would also lowercase; routing here keeps all specs consistent).
        nonfinite_c(x)
    } else {
        match spec {
            'f' | 'F' => format!("{:.*}", prec.unwrap_or(6), x), // default 6 fractional digits
            'e' | 'E' => fmt_real_e(x, prec),
            'g' | 'G' => format_g(x, prec),
            _ => format!("{x}"),
        }
    };
    // `+` forces a leading sign on a non-negative value (iverilog: `%+f` of 3.14
    // → "+3.140000", of +inf → "+inf"; `nan` gets NO sign; a negative already
    // carries `-"). The sign counts toward the field width.
    let body = if plus && !body.starts_with('-') && body != "nan" {
        format!("+{body}")
    } else {
        body
    };
    if let Some(w) = width {
        if body.len() < w {
            let pad = w - body.len();
            return if left_just {
                // `-` right-pads with spaces (overrides `0`).
                format!("{body}{}", " ".repeat(pad))
            } else if min_zero && x.is_finite() {
                // `%0Nf` zero-pads AFTER any leading sign (`-`/`+`): "-3.14" →
                // "-003.14" (iverilog-pinned; a bare `%Nf` space-pads). The `0`
                // flag is IGNORED for a non-finite body (inf/nan) — C/iverilog
                // space-pad those regardless, so they fall to the else below.
                if let Some(rest) = body.strip_prefix(['-', '+']) {
                    format!("{}{}{rest}", &body[..1], "0".repeat(pad))
                } else {
                    format!("{}{body}", "0".repeat(pad))
                }
            } else {
                format!("{}{body}", " ".repeat(pad))
            };
        }
    }
    body
}

/// %e → C/printf/LRM form: `prec` mantissa fraction digits (default 6), signed
/// exponent zero-padded to AT LEAST 2 digits (`1.500000e+03`). Non-finite is
/// handled by the caller (`fmt_real` short-circuits via `nonfinite_c`); this
/// guard defends direct callers.
pub(crate) fn fmt_real_e(x: f64, prec: Option<usize>) -> String {
    if !x.is_finite() {
        return nonfinite_c(x); // inf / -inf / nan
    }
    let p = prec.unwrap_or(6);
    let s = format!("{x:.p$e}"); // e.g. "1.500000e3" or "1.234500e-5"
    let (mant, exp) = s.split_once('e').expect("rust {:e} always emits 'e'");
    let (sign, digits) = match exp.strip_prefix('-') {
        Some(d) => ('-', d),
        None => ('+', exp),
    };
    let padded = if digits.len() < 2 {
        format!("{digits:0>2}")
    } else {
        digits.to_string()
    };
    format!("{mant}e{sign}{padded}")
}

/// %g: shortest of %e/%f with trailing zeros stripped, per C/LRM. `prec` is the
/// total significant-digit precision P (default 6). REALG-DEDUP: delegates to the
/// single shared `vcd_writer::fmt_g` so the `$display %g` and VCD `%g` formatters
/// can never drift apart.
pub(crate) fn format_g(x: f64, prec: Option<usize>) -> String {
    vcd_writer::fmt_g(x, prec.unwrap_or(6).max(1) as i32)
}

/// The `%m` scope (IEEE §21.2.1). §4.5.435: a recorded named-block chain
/// (`stmt_scopes` / `expr_scopes`) is ABSOLUTE when it starts with `.` — elaborate
/// rooted it at the declaring scope of the enclosing subroutine body, or at the
/// process's own scope — and renders verbatim. Otherwise the innermost frame's
/// `func_names` entry: absolute (leading `.`, a module subroutine) renders verbatim;
/// a relative one (a class method, `<class>.<method>`) is prefixed with the
/// executing process's INSTANCE path (`cur_inst_scope`, §4.5.440 / ROADMAP §2 🆕 N):
/// a method's scope is its class's, which lives in the declaring instance — not
/// in the calling generate block and not under the frames of the call chain
/// (iverilog `top.u2.C.show` from a process in `top.u2.gi` and from a task
/// frame; verilator prints the FIRST instance for every one and contradicts
/// itself on the second). The declaring instance is not known (the class table
/// is global), so the executing process's instance stands in, as before. No
/// frame and no chain ⇒ the executing process's scope.
pub(crate) fn m_scope(st: &crate::SimState) -> String {
    let blk = st.cur_block_scope.borrow();
    if let Some(abs) = blk.strip_prefix('.') {
        return abs.to_string();
    }
    let fs = st.frame_scope.borrow();
    let scope = match fs.last().and_then(|&fid| st.func_names.get(fid as usize)) {
        Some(n) if n.starts_with('.') => n[1..].to_string(),
        Some(n) if !n.is_empty() => format!("{}.{n}", st.cur_inst_scope),
        _ => st.cur_scope.clone(),
    };
    if blk.is_empty() {
        scope
    } else {
        format!("{scope}.{blk}")
    }
}
