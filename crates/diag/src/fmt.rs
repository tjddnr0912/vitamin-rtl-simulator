//! Pure `$display`-family field rules shared by the runtime renderer (sim-engine
//! `render_template`) and the elaboration-task renderer (elaborate `elab_task`). One
//! definition: a second renderer that re-derives these rules drifts (§4.5.428 review).
//! Every function is value-free — it takes digit strings and widths, never a `Value`.

/// Default `%d` field width of an `n`-bit operand (iverilog-pinned). A signed field
/// holds a sign plus the digits of the most-negative magnitude 2^(n-1) (8-bit →
/// "-128" = 4, 32-bit → 11); this is NOT unsigned_width + 1 (10-bit: "-512" and 1023
/// are both 4). A 1-bit signed value is width 1, not 2. `n == 0` → 1.
pub fn dec_field_width(n: u32, signed: bool) -> usize {
    if n == 0 {
        return 1;
    }
    if signed && n > 1 {
        if n <= 128 {
            let mag: u128 = 1u128 << (n - 1);
            1 + mag.to_string().len()
        } else {
            2 + ((n - 1) as f64 * std::f64::consts::LOG10_2) as usize
        }
    } else if n <= 128 {
        let maxv: u128 = if n == 128 {
            u128::MAX
        } else {
            (1u128 << n) - 1
        };
        maxv.to_string().len()
    } else {
        (n as f64 * std::f64::consts::LOG10_2) as usize + 1
    }
}

/// Pad `content` to `field_width` (a MINIMUM — never truncates): right-justified, or
/// left-justified (space right-pad) under the `-` flag. `None` → verbatim. The
/// plain-content specs (`%c` `%v` `%m` `%s` `%p`). The content is RTL text, i.e.
/// BYTES, and the width counts bytes: IEEE 1800-2017 §21.2.1.8 ("each 8 bits
/// representing a single character"); iverilog 13, sv2v and verilator 5.052 pad
/// `%5s` of "é" (c3 a9) with 3 spaces.
pub fn justify(content: &[u8], field_width: Option<usize>, left_just: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(content.len().max(field_width.unwrap_or(0)));
    push_justified(&mut out, content, field_width, left_just);
    out
}

/// [`justify`] appended to `out` (no intermediate buffer).
pub fn push_justified(
    out: &mut Vec<u8>,
    content: &[u8],
    field_width: Option<usize>,
    left_just: bool,
) {
    let pad = match field_width {
        Some(n) if content.len() < n => n - content.len(),
        _ => 0,
    };
    if left_just {
        out.extend_from_slice(content);
        out.resize(out.len() + pad, b' ');
    } else {
        out.resize(out.len() + pad, b' ');
        out.extend_from_slice(content);
    }
}

/// `%d` field: `s` is the decimal text (sign included). `%0d` → minimal; `%Nd` →
/// space-pad to N; `%0Nd` → zero-pad AFTER a leading sign ("-42" → "-00042");
/// `-` right-pads with spaces and overrides `0`; bare `%d` → `default_width`.
pub fn pad_dec(
    s: &str,
    min_zero: bool,
    field_width: Option<usize>,
    left_just: bool,
    default_width: usize,
) -> String {
    let fw = match (min_zero, field_width) {
        (true, Some(0)) => 0,
        (_, Some(n)) => n,
        (_, None) => default_width,
    };
    if s.len() >= fw {
        return s.to_string();
    }
    let pad = fw - s.len();
    if left_just {
        format!("{s}{}", " ".repeat(pad))
    } else if min_zero {
        if let Some(rest) = s.strip_prefix(['-', '+']) {
            format!("{}{}{rest}", &s[..1], "0".repeat(pad))
        } else {
            format!("{}{s}", "0".repeat(pad))
        }
    } else {
        format!("{}{s}", " ".repeat(pad))
    }
}

/// `%h`/`%o`/`%b` field over the full-width digit string `s` (leading zeros kept).
/// IEEE 1800-2017 21.2.1.3: with no width, every digit of the type; a width overrides
/// that size, so the leading zeros go (one digit stays) and zeros fill the field on the
/// left, never cutting a digit (`%0h` is width 0, `%08h` is `%8h`). The `-` flag is not
/// in the clause: with a width above 0 it keeps every digit and fills with blanks on the
/// right.
pub fn pad_radix(s: String, field_width: Option<usize>, left_just: bool) -> String {
    let Some(w) = field_width else { return s };
    if left_just && w > 0 {
        let pad = w.saturating_sub(s.len());
        return s + &" ".repeat(pad);
    }
    let digits = match s.trim_start_matches('0') {
        "" => "0",
        rest => rest,
    };
    "0".repeat(w.saturating_sub(digits.len())) + digits
}

/// `%s` of a PACKED value given its bytes MSB-first (ceil(width/8) of them, ≥1): a NUL
/// byte renders as a space; every other byte is itself (RTL text is bytes — a value
/// byte 0xC8 is the output byte 0xC8, not a two-byte UTF-8 re-encoding). With `min`
/// (`%0s`, or any explicit width / `-`) the LEADING NUL bytes are dropped instead; an
/// all-NUL value is then empty.
pub fn packed_chars(bytes_msb_first: &[u8], min: bool) -> Vec<u8> {
    let start = if min {
        bytes_msb_first
            .iter()
            .position(|&b| b != 0)
            .unwrap_or(bytes_msb_first.len())
    } else {
        0
    };
    bytes_msb_first[start..]
        .iter()
        .map(|&b| if b == 0 { b' ' } else { b })
        .collect()
}

/// Parse the flags/width run after `%` (IEEE §21.2.1.3, iverilog-pinned): `-`
/// (left-justify; must precede the digits), `+`, a leading `0` (zero-pad; also
/// counts as the width run so bare `%0d` yields `Some(0)`), digits, and `.prec`.
/// Returns `(left_just, plus, min_zero, field_width, precision)` and leaves `bytes`
/// at the spec byte. The template is bytes; only ASCII bytes are ever consumed here.
pub fn parse_flags<I: Iterator<Item = u8>>(
    bytes: &mut std::iter::Peekable<I>,
) -> (bool, bool, bool, Option<usize>, Option<usize>) {
    let (mut left_just, mut plus, mut min_zero) = (false, false, false);
    let mut width_digits = String::new();
    while let Some(&d) = bytes.peek() {
        if d == b'-' && width_digits.is_empty() {
            left_just = true;
            bytes.next();
        } else if d == b'+' && width_digits.is_empty() {
            plus = true;
            bytes.next();
        } else if d == b'0' && width_digits.is_empty() {
            min_zero = true;
            width_digits.push('0');
            bytes.next();
        } else if d.is_ascii_digit() {
            width_digits.push(d as char);
            bytes.next();
        } else {
            break;
        }
    }
    let mut precision = None;
    if bytes.peek() == Some(&b'.') {
        bytes.next();
        let mut p = String::new();
        while let Some(&d) = bytes.peek() {
            if d.is_ascii_digit() {
                p.push(d as char);
                bytes.next();
            } else {
                break;
            }
        }
        precision = Some(p.parse::<usize>().unwrap_or(0));
    }
    let field_width = width_digits
        .trim_start_matches('0')
        .parse::<usize>()
        .ok()
        .or_else(|| {
            if !width_digits.is_empty() && width_digits.chars().all(|c| c == '0') {
                Some(0)
            } else {
                None
            }
        });
    (left_just, plus, min_zero, field_width, precision)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dec_width_pins() {
        assert_eq!(dec_field_width(8, true), 4);
        assert_eq!(dec_field_width(8, false), 3);
        assert_eq!(dec_field_width(10, true), 4);
        assert_eq!(dec_field_width(32, true), 11);
        assert_eq!(dec_field_width(1, true), 1);
        assert_eq!(dec_field_width(0, false), 1);
    }

    #[test]
    fn pad_rules() {
        assert_eq!(pad_dec("-42", true, Some(6), false, 0), "-00042");
        assert_eq!(pad_dec("42", false, Some(5), true, 0), "42   ");
        assert_eq!(pad_dec("4", false, None, false, 3), "  4");
        assert_eq!(pad_dec("4", true, Some(0), false, 3), "4");
        assert_eq!(packed_chars(&[0, b'h', b'i'], false), b" hi");
        assert_eq!(packed_chars(&[0, b'h', 0, b'i'], true), b"h i");
        assert_eq!(packed_chars(&[0, 0], true), b"");
        let mut it = "-05d".bytes().peekable();
        assert_eq!(parse_flags(&mut it), (true, false, true, Some(5), None));
        assert_eq!(it.next(), Some(b'd'));
        let mut it = "0h".bytes().peekable();
        assert_eq!(parse_flags(&mut it), (false, false, true, Some(0), None));
        let mut it = "8.3f".bytes().peekable();
        assert_eq!(
            parse_flags(&mut it),
            (false, false, false, Some(8), Some(3))
        );
    }

    #[test]
    fn radix_field_width() {
        let r = |s: &str, w, left| pad_radix(s.into(), w, left);
        // no width: every digit of the type
        assert_eq!(r("0041", None, false), "0041");
        assert_eq!(r("0041", None, true), "0041");
        // the rows of the table in IEEE 1800-2017 21.2.1.3
        assert_eq!(r("00000005", Some(3), false), "005");
        assert_eq!(r("00000100", Some(3), false), "100");
        assert_eq!(r("00001234", Some(3), false), "1234");
        // wider than the type, zero, width 0, unknown digits
        assert_eq!(r("05", Some(6), false), "000005");
        assert_eq!(r("00000000", Some(1), false), "0");
        assert_eq!(r("0000", Some(0), false), "0");
        assert_eq!(r("0041", Some(0), false), "41");
        assert_eq!(r("00x5", Some(3), false), "0x5");
        assert_eq!(r("xxxx", Some(6), false), "00xxxx");
        // `-`: every digit, then blanks ; `%-0h` is `%0h`
        assert_eq!(r("0a", Some(4), true), "0a  ");
        assert_eq!(r("0000000a", Some(4), true), "0000000a");
        assert_eq!(r("000a", Some(0), true), "a");
    }

    /// Q-STRBYTES: text is bytes. A packed byte >= 0x80 is itself (iverilog 13, sv2v
    /// and verilator 5.052 print `%s` of 16'hC841 as c8 41), and a field width counts
    /// bytes (all three pad `%5s` of "é" = c3 a9 with 3 spaces: §21.2.1.8).
    #[test]
    fn text_is_bytes_and_widths_count_bytes() {
        assert_eq!(packed_chars(&[0xC8, b'A'], false), [0xC8, b'A']);
        assert_eq!(packed_chars(&[0, 0xFF, 0, 0x80], true), [0xFF, b' ', 0x80]);
        assert_eq!(justify(&[0xC3, 0xA9], Some(5), false), b"   \xC3\xA9");
        assert_eq!(justify(&[0xC3, 0xA9], Some(5), true), b"\xC3\xA9   ");
        assert_eq!(justify(&[0xC8], Some(1), false), [0xC8]);
        assert_eq!(justify(b"abc", Some(2), false), b"abc");
        assert_eq!(justify(b"abc", None, true), b"abc");
        let mut it = [b'5', 0xC8].into_iter().peekable();
        assert_eq!(parse_flags(&mut it), (false, false, false, Some(5), None));
        assert_eq!(it.next(), Some(0xC8));
    }
}
