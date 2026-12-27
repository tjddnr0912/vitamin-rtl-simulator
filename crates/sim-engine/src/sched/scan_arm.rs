//! split part of `sched` (mechanical move).

use super::*;

/// v9 `$fread` byte-into-register fill (iverilog-pinned). The `bytes` read from
/// the file (the first is most significant) fill the `w`-bit register's byte
/// slots from the MSB end: byte `i` → slot `capacity-1-i` (slot `k` = bits
/// `[k*8 .. min((k+1)*8, w))`, so the top slot is partial when `w` is not a
/// multiple of 8). Slots left unwritten (a partial fill, when fewer than
/// `capacity` bytes were read) KEEP their prior value, so `prior` is the
/// register's current value. A full read overwrites every slot.
pub(crate) fn fill_reg_slots(prior: &Value, w: u32, bytes: &[u8]) -> Value {
    let capacity = w.div_ceil(8) as usize;
    let mut v = prior.clone();
    for (i, &byte) in bytes.iter().enumerate().take(capacity) {
        let slot = capacity - 1 - i; // from the LSB; byte 0 fills the top slot
        let lo = (slot * 8) as u32;
        let sw = 8u32.min(w - lo); // the top slot may be narrower than a byte
        for k in 0..sw {
            v.set_vu(lo + k, ((byte >> k) & 1) as u64, 0);
        }
    }
    v
}

// ── v9 scanf parser ($fscanf / $sscanf), the FIRST multi-ref-write intercept ──
pub(crate) fn scan_is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// Next source byte. For `$fscanf` (fd = Some) it comes from the file stream
/// (honoring the `$ungetc`/scanf pushback); for `$sscanf` (fd = None) from the
/// `src` buffer at `*pos` (advanced). Returns None at end of input.
pub(crate) fn scan_next<K: crate::exec::Kernel + ?Sized>(
    k: &mut K,
    fd: Option<u32>,
    src: &[u8],
    pos: &mut usize,
) -> Option<u8> {
    match fd {
        Some(fd) => k.k_file_read_byte(fd),
        None => {
            let b = src.get(*pos).copied();
            if b.is_some() {
                *pos += 1;
            }
            b
        }
    }
}

/// Put one over-read byte back. For `$fscanf` it pushes onto the fd pushback
/// stack (so it survives to the next directive AND the next call); for
/// `$sscanf` it rewinds the cursor.
pub(crate) fn scan_unget<K: crate::exec::Kernel + ?Sized>(
    k: &mut K,
    fd: Option<u32>,
    pos: &mut usize,
    b: u8,
) {
    match fd {
        Some(fd) => k.k_file_unget(fd, b),
        None => *pos = pos.saturating_sub(1),
    }
}

/// Pack bytes MSB-first (first byte = most significant) into a Value of width
/// 8×len — the §5.9 string packing the dest write funnel then resizes.
pub(crate) fn scan_pack_str(bytes: &[u8]) -> Value {
    let w = (bytes.len() as u32 * 8).max(8);
    let mut v = Value::zeros(w, false);
    for (i, &by) in bytes.iter().rev().enumerate() {
        let bit = i * 8;
        v.val[bit / 64] |= (by as u64) << (bit % 64);
    }
    v
}

pub(crate) fn scan_write_dst<K: crate::exec::Kernel + ?Sized>(k: &mut K, net: u32, v: Value) {
    let lv = Lvalue {
        chunks: vec![sim_ir::LvalChunk {
            net,
            word: None,
            offset: None,
            width: None,
            kind: sim_ir::SelKind::Bit,
        }],
    };
    let off = k.k_resolve_lvalue_offsets(&lv);
    k.k_write_lvalue(&lv, v, &off);
}

/// Build a numeric scanf value sized to `dst_w` from the collected digit
/// chars. Decimal (radix 10): parse `[sign][digits]` into a 128-bit two's-
/// complement magnitude (wrapping), then sign-extend / truncate to `dst_w`
/// (negative fills the high bits with 1, positive with 0). Hex/oct/bin:
/// per-digit 4-state groups MSB-first (`x`/`X` → an X group, `z`/`Z`/`?` → a
/// Z group), then extend to `dst_w` filling the high bits with x/z when the
/// value's MSB is x/z and with 0 otherwise — the Verilog 4-state extension
/// rule iverilog applies (e.g. `"x"` %h → all-X, `"1x"` → `001x`, `"ff"` →
/// zero-extended).
pub(crate) fn scan_build_numeric(chars: &[u8], radix: u32, dst_w: u32) -> Value {
    let dst_w = dst_w.max(1);
    let mut v = Value::zeros(dst_w, false);
    if radix == 10 {
        let neg = chars.first() == Some(&b'-');
        let mut mag: u128 = 0;
        for &c in chars {
            if let Some(d) = (c as char).to_digit(10) {
                mag = mag.wrapping_mul(10).wrapping_add(d as u128);
            }
        }
        let raw = if neg {
            (mag as i128).wrapping_neg() as u128
        } else {
            mag
        };
        for i in 0..dst_w.min(128) {
            if (raw >> i) & 1 == 1 {
                v.set_vu(i, 1, 0);
            }
        }
        if neg && dst_w > 128 {
            for i in 128..dst_w {
                v.set_vu(i, 1, 0);
            }
        }
        return v;
    }
    let bits_per: u32 = match radix {
        16 => 4,
        8 => 3,
        _ => 1,
    };
    let mask = (1u64 << bits_per) - 1;
    let ndig = chars.len();
    let nbits = ndig as u32 * bits_per;
    for (idx, &c) in chars.iter().enumerate() {
        let base = (ndig - 1 - idx) as u32 * bits_per; // LSB bit of this digit
        let (gv, gu): (u64, u64) = match c {
            b'x' | b'X' => (0, mask),
            b'z' | b'Z' | b'?' => (mask, mask),
            _ => ((c as char).to_digit(radix).unwrap_or(0) as u64, 0),
        };
        for k in 0..bits_per {
            let bit = base + k;
            if bit < dst_w {
                v.set_vu(bit, (gv >> k) & 1, (gu >> k) & 1);
            }
        }
    }
    // 4-state extension: fill the high bits using the value's MSB (x/z → x/z,
    // known → 0).
    if nbits < dst_w && nbits > 0 {
        let (mv, mu) = v.get_vu(nbits - 1);
        if mu != 0 {
            for bit in nbits..dst_w {
                v.set_vu(bit, mv, mu);
            }
        }
    }
    v
}

/// The shared scanf engine. Walks `fmt`, matching whitespace runs (zero+ input
/// ws), literal chars (exact, a mismatch stops), and `%` conversions
/// (`d`/`h`/`x`/`o`/`b`/`c`/`s`, optional `*` suppress + width). Each
/// non-suppressed successful conversion writes `dsts[di]` and counts. Returns
/// the conversion count, or −1 when NO source byte was ever available
/// (genuine EOF; whitespace-only input that converts nothing returns 0).
pub(crate) fn scan_run<K: crate::exec::Kernel + ?Sized>(
    k: &mut K,
    fd: Option<u32>,
    src: &[u8],
    fmt: &[u8],
    dsts: &[u32],
) -> Value {
    let mut pos = 0usize;
    let mut count: i64 = 0;
    let mut di = 0usize;
    let mut fi = 0usize;

    // The -1 (EOF) vs 0 (matched nothing) decision is based on whether ANY
    // source byte is AVAILABLE at entry — not on whether the scan read one
    // (an empty format / an unsupported first conversion still returns 0 on a
    // non-empty source). Peek one byte and put it back.
    let at_eof = match scan_next(k, fd, src, &mut pos) {
        Some(b) => {
            scan_unget(k, fd, &mut pos, b);
            false
        }
        None => true,
    };

    macro_rules! next {
        () => {
            scan_next(k, fd, src, &mut pos)
        };
    }

    'fmt: while fi < fmt.len() {
        let fc = fmt[fi];
        if scan_is_ws(fc) {
            fi += 1;
            while let Some(b) = next!() {
                if !scan_is_ws(b) {
                    scan_unget(k, fd, &mut pos, b);
                    break;
                }
            }
            continue;
        }
        if fc != b'%' {
            // literal char: must match exactly (a mismatch stops the scan).
            fi += 1;
            match next!() {
                Some(b) if b == fc => {}
                Some(b) => {
                    scan_unget(k, fd, &mut pos, b);
                    break 'fmt;
                }
                None => break 'fmt,
            }
            continue;
        }
        // '%' — parse the conversion spec.
        fi += 1;
        if fi < fmt.len() && fmt[fi] == b'%' {
            fi += 1;
            match next!() {
                Some(b'%') => {}
                Some(b) => {
                    scan_unget(k, fd, &mut pos, b);
                    break 'fmt;
                }
                None => break 'fmt,
            }
            continue;
        }
        let suppress = fi < fmt.len() && fmt[fi] == b'*';
        if suppress {
            fi += 1;
        }
        let mut width = 0usize;
        let mut had_width = false;
        while fi < fmt.len() && fmt[fi].is_ascii_digit() {
            had_width = true;
            // saturate: any width >= the input length already means "read all",
            // so clamping to usize::MAX is harmless and avoids a `*10` overflow.
            width = width
                .saturating_mul(10)
                .saturating_add((fmt[fi] - b'0') as usize);
            fi += 1;
        }
        // an EXPLICIT field width of 0 (`%0d`) reads nothing => the conversion
        // matches nothing; an ABSENT width is unbounded.
        let width = if had_width { width } else { usize::MAX };
        let Some(&conv) = fmt.get(fi) else { break };
        fi += 1;

        let value: Option<Value> = match conv {
            b'c' => {
                // exactly ONE char, NO leading-ws skip — iverilog IGNORES any
                // explicit width on %c (reads one), EXCEPT an explicit `%0c`
                // reads zero (matches nothing).
                let w = if had_width && width == 0 { 0 } else { 1 };
                let mut bytes = Vec::new();
                for _ in 0..w {
                    match next!() {
                        Some(b) => bytes.push(b),
                        None => break,
                    }
                }
                (!bytes.is_empty()).then(|| scan_pack_str(&bytes))
            }
            // `%[set]` / `%[^set]` — a SCANSET (C `sscanf`, which IEEE 1800 §21.3.4.2
            // defers to). Neither vita nor iverilog implemented it; iverilog at least
            // REFUSES it loudly ("invalid format code: %["), while vita matched
            // nothing and returned 0 with no diagnostic — which is how an AES vector
            // file's `#keylen=256` header silently fell back to defaults and left the
            // 192/256-bit and decrypt paths untested behind a PASS.
            //
            // Rules, all C's: `^` first negates; a `]` immediately after `[` or `[^`
            // is a literal `]`; `a-z` is a range; a `-` first or last is literal; NO
            // leading-whitespace skip (unlike `%s`); read while the byte is in (or,
            // negated, out of) the set, bounded by an explicit field width; matching
            // ZERO bytes fails the conversion and stops the scan.
            b'[' => {
                let negate = fmt.get(fi) == Some(&b'^');
                if negate {
                    fi += 1;
                }
                let mut set = [false; 256];
                let mut first = true;
                let mut closed = false;
                while fi < fmt.len() {
                    let c = fmt[fi];
                    if c == b']' && !first {
                        fi += 1;
                        closed = true;
                        break;
                    }
                    first = false;
                    // `a-z`: a `-` that is neither first nor last is a range.
                    if fmt.get(fi + 1) == Some(&b'-') && fmt.get(fi + 2).is_some_and(|&e| e != b']')
                    {
                        let end = fmt[fi + 2];
                        let (lo, hi) = if c <= end { (c, end) } else { (end, c) };
                        for b in lo..=hi {
                            set[b as usize] = true;
                        }
                        fi += 3;
                        continue;
                    }
                    set[c as usize] = true;
                    fi += 1;
                }
                if !closed {
                    // An unterminated scanset is a malformed format, not an empty set:
                    // stop rather than consume the rest of the input.
                    break 'fmt;
                }
                let mut bytes = Vec::new();
                while bytes.len() < width {
                    match next!() {
                        Some(b) if set[b as usize] != negate => bytes.push(b),
                        Some(b) => {
                            scan_unget(k, fd, &mut pos, b);
                            break;
                        }
                        None => break,
                    }
                }
                (!bytes.is_empty()).then(|| scan_pack_str(&bytes))
            }
            b's' | b'S' => {
                // skip leading ws, then a ws-delimited run (up to width).
                while let Some(b) = next!() {
                    if !scan_is_ws(b) {
                        scan_unget(k, fd, &mut pos, b);
                        break;
                    }
                }
                let mut bytes = Vec::new();
                while bytes.len() < width {
                    match next!() {
                        Some(b) if scan_is_ws(b) => {
                            scan_unget(k, fd, &mut pos, b);
                            break;
                        }
                        Some(b) => bytes.push(b),
                        None => break,
                    }
                }
                (!bytes.is_empty()).then(|| scan_pack_str(&bytes))
            }
            b'd' | b'D' | b'h' | b'H' | b'x' | b'X' | b'o' | b'O' | b'b' | b'B' => {
                let radix: u32 = match conv {
                    b'd' | b'D' => 10,
                    b'o' | b'O' => 8,
                    b'b' | b'B' => 2,
                    _ => 16,
                };
                let is_dec = radix == 10;
                // skip leading ws.
                while let Some(b) = next!() {
                    if !scan_is_ws(b) {
                        scan_unget(k, fd, &mut pos, b);
                        break;
                    }
                }
                // read [sign?][digits] up to `width` chars. A sign is honored
                // ONLY for %d (iverilog rejects +/- for %h/%o/%b); the 4-state
                // digits x/X/z/Z/? are honored ONLY for %h/%o/%b (iverilog's
                // %d on x/z aborts — out of scope).
                let mut chars: Vec<u8> = Vec::new();
                while chars.len() < width {
                    match next!() {
                        Some(b) => {
                            let ok = (chars.is_empty() && is_dec && (b == b'-' || b == b'+'))
                                || (b as char).is_digit(radix)
                                || (!is_dec && matches!(b, b'x' | b'X' | b'z' | b'Z' | b'?'));
                            if ok {
                                chars.push(b);
                            } else {
                                scan_unget(k, fd, &mut pos, b);
                                break;
                            }
                        }
                        None => break,
                    }
                }
                let has_digit = chars.iter().any(|&c| {
                    (c as char).is_digit(radix)
                        || (!is_dec && matches!(c, b'x' | b'X' | b'z' | b'Z' | b'?'))
                });
                if !has_digit {
                    None
                } else {
                    let dst_w = dsts
                        .get(di)
                        .and_then(|&n| k.k_ir().nets.get(n as usize))
                        .map(|nv| nv.width.max(1))
                        .unwrap_or(64);
                    Some(scan_build_numeric(&chars, radix, dst_w))
                }
            }
            _ => break, // unsupported conversion -> stop
        };

        match value {
            Some(v) => {
                if !suppress {
                    if let Some(&net) = dsts.get(di) {
                        scan_write_dst(k, net, v);
                    }
                    di += 1;
                    count += 1;
                }
            }
            None => break 'fmt, // a matching failure stops the scan
        }
    }

    if count > 0 {
        Value::from_i128(count as i128, 32, true)
    } else if at_eof {
        Value::from_i128(-1, 32, true) // genuine EOF: no source byte available
    } else {
        Value::from_i128(0, 32, true) // input present but nothing converted
    }
}

/// MULTI-DRIVER groups: nets driven by >=2 continuous assigns that are ALL
/// whole-net (single chunk, no word/offset/width select) and non-delayed. A net
/// with ANY partial/dynamic/array/delayed driver is EXCLUDED — those overlaps
/// stay `E3001` at elaborate, and a per-bit `for (g...) assign y[g] = ...;` is
/// one logical driver that needs only last-write-wins.
///
/// A free function because two callers need the same answer at different times:
/// `Scheduler::new` builds its resolution table from it, and `simulate` asks the
/// tier-3 run gate whether to refuse — BEFORE any scheduler exists. Two
/// spellings would let the gate and the executor disagree about one design.
pub(crate) fn multi_driver_groups(
    ir: &sim_ir::SimIr,
) -> std::collections::BTreeMap<u32, Vec<usize>> {
    let mut whole: std::collections::BTreeMap<u32, Vec<usize>> = std::collections::BTreeMap::new();
    let mut excluded: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for (ci, ca) in ir.cont_assigns.iter().enumerate() {
        let is_whole = ca.delay.is_none() && ca.lhs.chunks.len() == 1 && {
            let c = &ca.lhs.chunks[0];
            c.word.is_none() && c.offset.is_none() && c.width.is_none()
        };
        if is_whole {
            whole.entry(ca.lhs.chunks[0].net).or_default().push(ci);
        } else {
            for c in &ca.lhs.chunks {
                excluded.insert(c.net);
            }
        }
    }
    whole.retain(|net, cis| cis.len() >= 2 && !excluded.contains(net));
    whole
}

/// 4-state resolution of ONE multi-driven group from its drivers' already-
/// evaluated values: the accumulator starts at all-Z (the identity for all
/// three resolutions — a driver at z yields) and each driver folds in through
/// the kind's table. kind 0=WIRE (equal keeps, conflict→x), 1=WAND, 2=WOR.
///
/// A free function shared by BOTH settle loops (engine and tier-3), extracted
/// under §4.5.302's rule: the identity, the fold order, and the kind dispatch
/// are exactly the semantics two spellings would quietly disagree on, while the
/// halves that touch a store (evaluating each driver's RHS, resolving the LHS
/// offsets, the write) stay with their backend. The fold emits no diagnostics,
/// so evaluating all drivers BEFORE folding — which sharing requires — is
/// observationally the order the engine always had.
pub(crate) fn resolve_md_group(
    kind: u8,
    net_w: u32,
    drivers: impl IntoIterator<Item = Value>,
) -> Value {
    let mut acc = Value::zeros(net_w, false);
    for w in 0..acc.val.len() {
        acc.val[w] = u64::MAX;
        acc.unk[w] = u64::MAX;
    }
    acc.mask_top();
    for v in drivers {
        match kind {
            1 => resolve_wand_into(&mut acc, &v),
            2 => resolve_wor_into(&mut acc, &v),
            _ => resolve_wire_into(&mut acc, &v),
        }
    }
    acc
}

impl<'a, 'ir> Scheduler<'a, 'ir> {
    pub fn new(
        st: &'a mut SimState<'ir>,
        max_deltas: u64,
        max_body_steps: u64,
        time_limit: Option<u64>,
        fork_modes: ForkModeTable,
    ) -> Self {
        let nnets = st.nets.len();
        let nca = st.ir.cont_assigns.len();
        // MULTI-DRIVER: identify nets driven by ≥2 cont-assigns that are ALL
        // whole-net (single chunk, no word/offset/width select) and non-delayed.
        // A net with ANY partial/dynamic/array/delayed driver is excluded (those
        // overlaps stay E3001 at elaborate). Computed once from `ir.cont_assigns`
        // — no sidecar. Empty unless a design actually has a multi-driven net.
        // ONE SPELLING with the tier-3 run gate, which asks the same question
        // before any scheduler exists. An inline copy lived here and the shared
        // function's own doc claimed it did not — the two were character-
        // identical, so nothing differed, but the invariant was not enforced.
        let pre_init = !st.init_procs.is_empty();
        let whole = multi_driver_groups(st.ir);
        let mut md_nets: Vec<(u32, Vec<usize>, u8)> = Vec::new();
        let mut ca_md = vec![false; nca];
        for (net, cis) in whole {
            {
                for &ci in &cis {
                    ca_md[ci] = true;
                }
                // WAND/WOR resolution kind (default WIRE).
                let kind = if st.wired_and_nets.contains(&net) {
                    1
                } else if st.wired_or_nets.contains(&net) {
                    2
                } else {
                    0
                };
                md_nets.push((net, cis, kind));
            }
        }
        // Total cont-assign drivers per base net (ANY delay / shape — one count
        // per distinct net a cont-assign's lhs touches). A delayed driver only
        // earns the initial-X drive when it is the SOLE driver of every net it
        // touches; else the every-delta X-drive could fight a concurrent driver.
        let mut net_drivers: std::collections::BTreeMap<u32, u32> =
            std::collections::BTreeMap::new();
        for ca in &st.ir.cont_assigns {
            let mut nets_seen: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
            for c in &ca.lhs.chunks {
                nets_seen.insert(c.net);
            }
            for net in nets_seen {
                *net_drivers.entry(net).or_default() += 1;
            }
        }
        // The delayed set, decided ONCE. `schedule_delayed_cas` iterates this
        // instead of rescanning every assign per settle; ascending order is the
        // declaration order its old `0..len` loop had, and the `delay.is_some()`
        // test here is the same field the body still reads.
        let delayed_ca_idx: Vec<u32> = st
            .ir
            .cont_assigns
            .iter()
            .enumerate()
            .filter(|(_, ca)| ca.delay.is_some())
            .map(|(i, _)| i as u32)
            .collect();
        let delayed_sole: Vec<bool> = st
            .ir
            .cont_assigns
            .iter()
            .map(|ca| {
                ca.delay.is_some()
                    && ca
                        .lhs
                        .chunks
                        .iter()
                        .all(|c| net_drivers.get(&c.net) == Some(&1))
            })
            .collect();
        // ENG-1c: what each delayed driver's §10.3.3 decision compares, asked once
        // (`CaDest`); an undelayed one never decides, and keeps `Rhs` unread.
        let ca_dest: Vec<super::CaDest> = st
            .ir
            .cont_assigns
            .iter()
            .map(|ca| {
                if ca.delay.is_none() || !st.ca_static_dest(&ca.lhs) {
                    super::CaDest::Rhs
                } else if st.real_dest(&ca.lhs) {
                    super::CaDest::RealImage
                } else {
                    super::CaDest::Image
                }
            })
            .collect();
        // DIRTY-SETTLE: split the assigns into "always re-evaluate" and "re-evaluate
        // only when a dependency moved", and build the net → dependents reverse index
        // the write funnel marks through. `ca_deps` certifies skippability; anything it
        // refuses (delayed, impure RHS, heap-handle dependency) lands in `ca_always`, as
        // does every multi-driver member, whose value comes from the resolution below
        // rather than from its own RHS.
        // NATIVE-TYPE GUARD: fill the per-net eligibility bitset BEFORE the `heap`
        // closure takes its immutable borrow of `st` (the fill needs `&mut self` to
        // memoize).
        st.build_plain_scalar();
        let ca_nonint = st.native_ineligible();
        let heap = |net: u32| -> bool {
            let i = net as usize;
            st.dyn_is_handle.get(i).copied().unwrap_or(false)
                || st.class_is_handle.get(i).copied().unwrap_or(false)
        };
        // CONT-ASSIGN NATIVE: compile each RHS once, in the SAME context
        // `eval_for_lvalue` builds (`lvalue_width(lhs).max(self_width(rhs))`, signed from
        // the RHS). `try_compile` returns `None` for anything it cannot lower, so an
        // uncompilable assign simply keeps the interpreter path.
        let ca_native: Vec<Option<crate::native_eval::NativeProg>> = st
            .ir
            .cont_assigns
            .iter()
            .map(|c| {
                // B1 frame-call: an RHS that REACHES a user function call must stay on
                // the interpreter. `is_codegen_able` enforces this for process bodies at
                // the BODY level, not inside `try_compile`, so reusing `try_compile`
                // alone silently dropped the precondition — the frame evaluator runs only
                // on the `&self` interpreter read path (re-entrant frame arena, and the
                // left-to-right operand order static recursion depends on), and routing a
                // call through the native funnel broke 18 tests across package-scoped
                // calls, enum-returning functions and a cont-assign-originated runaway.
                if crate::backend::expr_has_call(&st.ir.exprs, c.rhs) {
                    return None;
                }
                let ctx_w = st.lvalue_width(&c.lhs).max(st.wt.get(c.rhs).width);
                crate::native_eval::try_compile(
                    st.ir,
                    &st.wt,
                    &ca_nonint,
                    c.rhs,
                    ctx_w,
                    st.wt.get(c.rhs).signed,
                )
            })
            .collect();
        // The frame layout `func_read_deps` needs to separate a callee's own locals from
        // the module nets it reads. `func_table` is index-aligned to `ir.funcs`; a
        // length mismatch (a hand-built sidecar in a test fake) makes every call decline
        // rather than mis-attribute a net.
        let windows: Vec<(u32, u32)> = st
            .func_table
            .iter()
            .map(|m| (m.base_net, m.locals_len))
            .collect();
        let deps = crate::levelize::ca_deps(st.ir, &windows, &heap);
        // ROADMAP §2 🆕 AB: the assigns held until the first time-0 batch has run
        // (`sched::t0_hold`). Built from the same dependency answer the dirty settle
        // uses, before `heap`'s borrow of `st` ends.
        let t0_hold = T0Hold::build(st.ir, &deps, &windows, &heap, &ca_md);
        let mut ca_always: Vec<u32> = Vec::new();
        let mut ca_of_net: Vec<Vec<u32>> = vec![Vec::new(); nnets];
        for (ci, (dep, ok)) in deps.iter().enumerate() {
            if !*ok || ca_md[ci] {
                ca_always.push(ci as u32);
                continue;
            }
            for &net in dep {
                if let Some(slot) = ca_of_net.get_mut(net as usize) {
                    slot.push(ci as u32);
                }
            }
        }
        st.ca_of_net = ca_of_net;
        let mut t0_hold = t0_hold;
        t0_hold.index_lanes(&ca_always, &md_nets, &delayed_ca_idx);
        // §2 row 33: procedural read-through of whole-net copies (`crate::alias`).
        let copies = crate::alias::copy_nets(st.ir);
        let (alias, alias_word) = crate::alias::copy_alias(st.ir, &st.two_state, &copies);
        let arm_copies = crate::alias::ArmCopies::build(st.ir, &copies);
        let wake_classes = wake_order::WakeClasses::one(st);
        arm_copies.mark_edge_sources(&mut st.edge_dated);
        for (target, dated) in st.is_edge_target.iter_mut().zip(&st.edge_dated) {
            *target |= dated;
        }
        st.wt.install_read_alias(crate::levelize::proc_read_alias(
            st.ir,
            &alias,
            &alias_word,
            &st.task_calls_proc,
            &st.task_calls_func,
        ));
        st.ca_dirty_flag = vec![false; nca];
        // Seed EVERY certified assign: nothing has been evaluated yet, so the first
        // settle must behave exactly like the old full pass.
        st.ca_dirty = (0..nca as u32).collect();
        for &ci in &st.ca_dirty {
            st.ca_dirty_flag[ci as usize] = true;
        }
        Scheduler {
            ca_native,
            ca_always,
            st,
            cur: SlotQueues::default(),
            nba: Vec::new(),
            nba_scratch_lhs: Lvalue {
                chunks: Vec::with_capacity(1),
            },
            nba_seq: 0,
            next_seq: 0,
            wake_seq: 0,
            wake_classes,
            later_classes: None,
            has_classes: false,
            start_seq: 0,
            batch_start: 0,
            spawned: Vec::new(),
            native_scratch: std::cell::RefCell::new(Default::default()),
            #[cfg(feature = "jit")]
            jit: std::cell::RefCell::new(
                std::env::var_os("VITA_JIT").and_then(|_| crate::jit::JitEngine::new()),
            ),
            #[cfg(feature = "jit")]
            jit_bodies: std::cell::RefCell::new(Default::default()),
            wheel: BTreeMap::new(),
            waiters: Vec::new(),
            arm_copies,
            n_expr_waiters: 0,
            n_level_waiters: 0,
            woken_waits: Default::default(),
            n_stale_static: 0,
            cur_aid: 0,
            net_to_edge: vec![Vec::new(); nnets],
            activities: Vec::new(),
            barriers: Vec::new(),
            free_activities: Vec::new(),
            by_source_armed: Default::default(),
            free_barriers: Vec::new(),
            fork_modes,
            last_ca: vec![None; nca],
            last_ca_drv: vec![None; nca],
            ca_slot: ca_dest
                .into_iter()
                .map(|dest| super::CaSlot {
                    gen: 0,
                    rhs_seen: None,
                    dest,
                })
                .collect(),
            md_nets,
            ca_md,
            delayed_sole,
            delayed_ca_idx,
            t0_b0: Vec::new(),
            delayed_ca: BTreeMap::new(),
            delayed_nba: BTreeMap::new(),
            delta_count: 0,
            max_deltas,
            finish_pending: false,
            pre_init,
            armed: false,
            t0_hold: Box::new(t0_hold),
            max_body_steps,
            time_limit,
            scratch_changed: Vec::new(),
            scratch_dyn_dirty: Vec::new(),
            scratch_edges: Vec::new(),
            scratch_edge_seen: Vec::new(),
            scratch_edge_marked: Vec::new(),
            scratch_expr_now: Vec::new(),
            scratch_level_fire: Vec::new(),
            #[cfg(feature = "oracle")]
            vm_regs_pool: Vec::new(),
            #[cfg(feature = "oracle")]
            vm_offs_pool: Vec::new(),
            bucket_pool: Vec::new(),
            cur_gen: 0,
            t0_implicit: Vec::new(),
        }
    }

    // ── t0 init ──────────────────────────────────────────────────────────

    /// The time-0 structural settle, with the bit each edge-target net holds
    /// BEFORE it recorded first (`t0_b0`): `arm_processes` rebuilds the
    /// time-0 edge masks from that bit to the post-initializer value
    /// (`crate::t0_edge`). Same contract as `settle_cont_assigns`.
    pub fn settle_t0(&mut self) -> Option<bool> {
        self.t0_b0 = crate::t0_edge::edge_b0_snapshot(&self.st.is_edge_target, |n| {
            crate::state::scalar_bit0(&self.st.nets[n as usize].cur)
        });
        self.settle_cont_assigns()
    }

    /// Settle continuous assigns to a fixpoint, re-evaluating every cont-assign in
    /// declaration order until no net changes. `None` ⇒ could not converge within
    /// the delta budget (a cont-assign oscillator) — the caller MUST stop the run,
    /// else an unbounded `assign`-only loop would spin `max_deltas` iters on EVERY
    /// outer delta and the outer `DeltaLimit` would never fire (cur.active stays
    /// empty). `Some(changed)` ⇒ converged; `changed` is whether ANY net moved, so
    /// the caller can run edge/level propagation on the cont-assign-driven nets
    /// (e.g. a port-bound clock `child.clk = parent.c` whose posedge must reach the
    /// child's `always @(posedge clk)`). One delta budget per time-step (doc-06).
    #[must_use]
    pub fn settle_cont_assigns(&mut self) -> Option<bool> {
        // ROADMAP §2 🆕 AB (`sched::t0_hold`): with nothing held — every settle of a
        // design whose assigns reach no effectful call, and every settle after the
        // release — this is the pre-hold fixpoint, monomorphised without a hold
        // test. Otherwise the first settle after the first time-0 batch is the
        // release, and the settles before it skip the held assigns.
        if !self.t0_hold.active() {
            return self.settle_cont_assigns_inner::<false>();
        }
        if self.t0_hold.release_due() {
            return self.settle_releasing_t0();
        }
        self.settle_cont_assigns_inner::<true>()
    }

    /// The fixpoint itself, `settle_cont_assigns` without the time-0 release —
    /// which calls it once per wave. Same contract. `HOLD` = the time-0 hold is on
    /// (`T0Hold::active`); with `false` every hold test compiles away.
    #[must_use]
    pub(super) fn settle_cont_assigns_inner<const HOLD: bool>(&mut self) -> Option<bool> {
        let mut any = false;
        // ── R14 (ROADMAP §3 ⑭): the settle-loop counter, and WHERE ITS COST IS,
        // measured rather than argued ──
        //
        // This loop runs once per continuous assign per delta — 12.8M times on
        // a 64-stage synthetic — so it is where a profile flag could plausibly
        // tax a run that did not ask for one. It does: PRE vs POST on that
        // synthetic is ~+1.3%.
        //
        // ⚠️ TWO PLAUSIBLE CAUSES WERE WRONG. Hoisting the `proc_prof` read out
        // of the fixpoint (it was two pointer hops per visit) moved nothing:
        // +1.45% before, +1.45% after. Collapsing a profiled/unprofiled ARM
        // SPLIT — each arm carried its own call to the evaluator, which inlines,
        // so the split doubled the loop body — moved nothing either. What DID
        // move it was compiling the counters out entirely (`profiling` forced to
        // a literal `false`): **+0.11%**. So the residue is the per-visit test
        // itself, and the only way to remove it is a settle pass monomorphised
        // over `const PROF: bool` = a second copy of this loop. Not taken.
        //
        // The shape below is kept because it is the SMALLER one (one call site,
        // charge after), not because it was faster. Both flags are hoisted
        // because the profile cannot be switched on mid-run, so one read for the
        // whole fixpoint is exactly equivalent — that part is free either way.
        let profiling = self.st.proc_prof.is_some();
        let prof_timed = self.st.proc_prof.as_ref().is_some_and(|p| p.timed);
        // ROADMAP §2 🆕 AB: inside the release's waves (`T0Hold::in_waves`) only the
        // held assigns can move — by the closure no other assign reads a net a held
        // one drives — so the always-visited set shrinks to its held members and the
        // multi-driver resolution to the groups with a held member.
        let waves = HOLD && self.t0_hold.in_waves();
        // TIME-0 ZERO-DELAY LANDING, outer loop (the tier-3 twin is
        // `native::run::settle_cont_assigns`; the rule is on
        // `Scheduler::armed`): once the fixpoint has CONVERGED,
        // `schedule_delayed_cas` hands back the writes of every delayed driver
        // whose effective delay is zero and which may land before arming; they
        // are written here and the fixpoint re-runs on what they moved, until
        // no landing moves anything. Deciding inside the fixpoint was measured
        // wrong (review r1 soundness F1/F2): a pass that has not converged
        // commits the transition baseline to a transient value (`assign #(0,9)
        // y = (w === 1'bz)` above `assign w = 1'b0` landed `y=1` for nine
        // units, both oracles x/0), and a runtime delay read mid-pass from an
        // unsettled net is 0 by declaration order. Deciding after convergence
        // also keeps the rhs evaluation count of every delayed assign what it
        // was (one per settle), so `assign #5 y = $random;` draws as before.
        loop {
            loop {
                let mut changed = false;
                // DIRTY-SETTLE: visit the assigns that must be re-evaluated, not all of
                // them. `ca_always` holds every assign `levelize::ca_deps` refused to
                // certify (delayed, multi-driver member, impure RHS, heap-handle
                // dependency); `st.ca_dirty` holds the certified ones whose dependency
                // nets moved since the last pass. The union is visited in ASCENDING index
                // = declaration order, which is the order the fixpoint has always used and
                // which several goldens depend on.
                //
                // Skipping is sound precisely because a certified assign whose inputs did
                // not move recomputes its previous value, and the write funnel drops a
                // same-value write without noting a change — so the visit it replaces was
                // observationally a no-op. The teeth are in `ca_deps` being COMPLETE.
                let mut pass: Vec<u32> = {
                    let mut v = std::mem::take(&mut self.st.ca_dirty);
                    for &ci in &v {
                        self.st.ca_dirty_flag[ci as usize] = false;
                    }
                    v.extend_from_slice(if waves {
                        self.t0_hold.held_always()
                    } else {
                        &self.ca_always
                    });
                    v.sort_unstable();
                    v.dedup();
                    v
                };
                // ROADMAP §2 🆕 AB: a held assign leaves the pass (its release marks it
                // dirty again).
                if HOLD {
                    changed |= self.hold_t0_pass(&mut pass);
                }
                for ci in pass.into_iter().map(|c| c as usize) {
                    if self.st.ir.cont_assigns[ci].delay.is_some() {
                        // A delayed driver's output register holds x until its FIRST
                        // delayed write lands — iverilog-pinned: `assign #3 o = a&b`
                        // and `and #3 (o,a,b)` read `o == x` (NOT the undriven-z net
                        // default) during [0, d). Drive that initial x INSIDE the
                        // fixpoint (not just below) so it propagates to downstream
                        // cont-assigns; the computed value is scheduled at now+d below.
                        // Skipped once the first write has landed (`last_ca_drv` Some),
                        // and unless this delayed driver is the SOLE driver of its net
                        // (`delayed_sole`) — a shared net's every-delta x-drive would
                        // oscillate against the concurrent driver (see the field doc).
                        if self.last_ca_drv[ci].is_none() && self.delayed_sole[ci] {
                            let lhs = self.st.ir.cont_assigns[ci].lhs.clone();
                            let ca_rhs = self.st.ir.cont_assigns[ci].rhs;
                            let w = self.eval_for_lvalue(&lhs, ca_rhs).width;
                            let offs = self.resolve_lvalue_offsets(&lhs);
                            changed |= self.st.write_lvalue(&lhs, Value::xs(w, false), &offs);
                        }
                        continue; // a delayed `assign #d` is scheduled below, not now
                    }
                    if self.ca_md[ci] {
                        continue; // MULTI-DRIVER member: written once by resolution below
                    }
                    let ca_rhs = self.st.ir.cont_assigns[ci].rhs;
                    let lhs = self.st.ir.cont_assigns[ci].lhs.clone();
                    let ca_t0 = prof_timed.then(std::time::Instant::now);
                    let v = self.eval_cont_assign(ci, &lhs, ca_rhs); // CONTEXT-SIZED to lhs width
                    if profiling {
                        self.charge_ca(ci, ca_t0);
                    }
                    let offs = self.resolve_lvalue_offsets(&lhs); // dynamic index NOW (settle time)
                    changed |= self.st.write_lvalue(&lhs, v, &offs);
                }
                // MULTI-DRIVER: resolve each multi-driven net from ALL its whole-net
                // drivers by 4-state wire resolution, then write the net once. Part of
                // the same fixpoint (a driver's RHS can depend on another resolved net).
                let groups = if waves {
                    self.t0_hold.md_held_groups().len()
                } else {
                    self.md_nets.len()
                };
                for gi in 0..groups {
                    let mi = if waves {
                        self.t0_hold.md_held_groups()[gi]
                    } else {
                        gi
                    };
                    // ROADMAP §2 🆕 AB: a group with a held member waits for the release.
                    if HOLD && self.md_nets[mi].1.iter().any(|&c| self.t0_hold.held_now(c)) {
                        continue;
                    }
                    let net = self.md_nets[mi].0;
                    let net_w = self.st.nets[net as usize].width;
                    let cis = self.md_nets[mi].1.clone();
                    let kind = self.md_nets[mi].2;
                    // Evaluate every driver first, fold second — the fold is the
                    // shared `resolve_md_group` and emits nothing, so the
                    // diagnostic stream is the interleaved loop's.
                    let mut vals = Vec::with_capacity(cis.len());
                    for ci in cis {
                        let ca_rhs = self.st.ir.cont_assigns[ci].rhs;
                        let lhs = self.st.ir.cont_assigns[ci].lhs.clone();
                        let ca_t0 = prof_timed.then(std::time::Instant::now);
                        vals.push(self.eval_cont_assign(ci, &lhs, ca_rhs));
                        if profiling {
                            self.charge_ca(ci, ca_t0);
                        }
                    }
                    let acc = resolve_md_group(kind, net_w, vals);
                    let lhs = self.st.ir.cont_assigns[self.md_nets[mi].1[0]].lhs.clone();
                    let offs = self.resolve_lvalue_offsets(&lhs);
                    changed |= self.st.write_lvalue(&lhs, acc, &offs);
                }
                if !changed {
                    break;
                }
                any = true;
                self.delta_count += 1;
                if self.delta_count > self.max_deltas {
                    self.fatal_delta_limit();
                    return None;
                }
            }
            let landings = self.schedule_delayed_cas::<SimState>(None);
            if landings.is_empty() {
                break;
            }
            let mut moved = false;
            for (lhs, v, offs) in landings {
                moved |= self.st.write_lvalue(&lhs, v, &offs);
            }
            if !moved {
                break;
            }
            any = true;
            self.delta_count += 1;
            if self.delta_count > self.max_deltas {
                self.fatal_delta_limit();
                return None;
            }
        }
        Some(any)
    }

    /// Delayed `assign #d y = rhs`: the zero-delay fixpoint has settled, so the
    /// RHS is stable. On each RHS-value CHANGE, schedule an INERTIAL write of
    /// the new value at `now + d` — bumping `ca_slot[ci].gen` cancels any still
    /// pending older write for THIS assign (a pulse narrower than d never
    /// lands; a pulse of EXACTLY d survives because pending writes apply at the
    /// tick start, before processes re-change the RHS — both iverilog-pinned
    /// live, 2026-06-12).
    ///
    /// `nets` is the tier-3 seam (S1d-4d-3): `None` reads this scheduler's own
    /// store, `Some(arena)` reads the alternate one. Only the RHS EVALUATION
    /// crosses — the generation bookkeeping, the transition-delay selection and
    /// the wheel are scheduler state either way, which is why this is one
    /// function rather than two.
    ///
    /// Returns the TIME-0 LANDINGS: before arming (`Scheduler::armed`), a
    /// driver whose effective delay for this transition is zero does not go
    /// on the wheel — its write is handed back for the caller to apply inside
    /// the settle, like an undelayed driver's (`assign #0 w = 1'b1;` reads 1
    /// before any process runs, wakes `always @(w)` once and posedges nothing,
    /// both oracles). It is recorded as the value last computed AND last
    /// driven, so the next settle finds nothing to do and the x-drive is never
    /// owed again; the generation bump above supersedes a write an earlier
    /// settle scheduled. Empty once armed.
    pub(crate) fn schedule_delayed_cas<N: crate::eval::NetReader + ?Sized>(
        &mut self,
        nets: Option<&N>,
    ) -> Vec<(Lvalue, Value, Offsets)> {
        let mut landings: Vec<(Lvalue, Value, Offsets)> = Vec::new();
        // The iteration set is `delayed_ca_idx`, not `0..cont_assigns.len()` —
        // the same indices in the same order, minus the ones whose only effect
        // was to reach the `continue` below. The `let Some(d) = ... else` is
        // KEPT verbatim rather than replaced by an `unwrap`: the delay is still
        // read from the one field that defines it, so the pre-filter cannot
        // become a second spelling of the rule. (`self.st.ir` is a `&SimIr`
        // fixed for this scheduler's life, so the filter cannot go stale.)
        // ROADMAP §2 🆕 AB: read once per call. Inside the release's waves only the
        // held delayed assigns are visited (no other one reads a held net, so no
        // other rhs can have moved), and a held one is skipped until released.
        let holding = self.t0_hold.active();
        let waves = holding && self.t0_hold.in_waves();
        let count = if waves {
            self.t0_hold.held_delayed().len()
        } else {
            self.delayed_ca_idx.len()
        };
        for i in 0..count {
            let ci = if waves {
                self.t0_hold.held_delayed()[i] as usize
            } else {
                self.delayed_ca_idx[i] as usize
            };
            let Some(d) = self.st.ir.cont_assigns[ci].delay else {
                continue;
            };
            if holding && self.t0_hold.held_now(ci) {
                continue;
            }
            let ca_rhs = self.st.ir.cont_assigns[ci].rhs;
            let lhs = self.st.ir.cont_assigns[ci].lhs.clone();
            // R14: charged around the WHOLE match and not inside the `None`
            // arm, because tier-3 takes the `Some(arena)` arm — a counter on one
            // arm would make `ca_evals` for a DELAYED assign depend on
            // `--backend`, and the point of the profile is comparable runs.
            // (This loop visits only DELAYED assigns, which are rare, so it
            // reads `proc_prof` directly rather than hoisting.)
            let ca_t0 = match &self.st.proc_prof {
                Some(p) if p.timed => Some(std::time::Instant::now()),
                _ => None,
            };
            let v = match nets {
                // Same assignment rule as `eval_for_lvalue`: width is
                // max(lhs, self(rhs)), sign is the rhs's own. `lvalue_width`
                // reads IR-derived widths, identical for both stores.
                // …and through `eval_ctx_with_reader`, which wraps a reader that
                // routes heap nets back to this state in `HeapRouted`, exactly as the
                // settle's own evaluation does. The bare `mk_eval_ctx_with(r)` handed
                // tier-3's arena a queue / dynamic-array / string / associative-array
                // handle it does not own: `assign #0 n = q.size();` read x at every hop
                // on native where the interpreter and the VM read 0, then 1 (verilator
                // the same), and `s.len()` read 0.
                Some(r) => {
                    let lw = self.st.lvalue_width(&lhs);
                    let sw = self.st.wt.get(ca_rhs);
                    self.st
                        .eval_ctx_with_reader(r, ca_rhs, lw.max(sw.width), sw.signed)
                }
                None => self.eval_cont_assign(ci, &lhs, ca_rhs),
            };
            self.charge_ca(ci, ca_t0);
            // ENG-1c: a right-hand side equal to the one the last decision was made on
            // decides nothing — one compare, as before the store image. Up to (b) and
            // (c) the decision reads this driver's own state (`last_ca`, `last_ca_drv`:
            // written only here and by a landing of the write it scheduled) and tables
            // fixed at build; `pre_init`, `armed`, `now`, a runtime delay's operands and
            // a dynamic index's offsets are read only past (b) / (c), which a repeat
            // never passes: each way the last decision ended — scheduled or landed
            // (`last_ca` = the image), (b), (c) (`last_ca` = the driven value, or `None`
            // before any landing: (c) re-cancels) — repeats as no event. A decision
            // DEFERRED before the initializers records nothing; the next visit decides.
            if self.ca_slot[ci].rhs_seen.as_ref() == Some(&v) {
                continue;
            }
            self.ca_slot[ci].rhs_seen = Some(v.clone());
            // ENG-1c, IEEE 1800-2017 §10.3.3: steps (b) and (c) (ieee1800-2017.txt
            // :10365-10372) and the delay below are decided on the value the
            // left-hand side will HOLD — the store's own conversion, resize and
            // 2-state x / z -> 0 (`State::store_image`), carried by `last_ca`,
            // `last_ca_drv`, the wheel, the time-0 landing and a release's restore
            // (`released_driver_outputs`). An integral destination compares the
            // bits it keeps (`wire [3:0] y; assign #4 y = a8;`, `a8` 1 -> 17
            // inside the delay, is no change: y = 1 lands at t+4, iverilog, sv2v,
            // verilator); a real destination compares reals. A destination a
            // continuous assignment may not write (`State::ca_static_dest`: a
            // dynamic-array element, a class property) keeps the right-hand-side
            // decision unchanged: an illegal input does not move. Which of the three
            // is `ca_slot[ci].dest`, asked once at build (`CaDest`).
            let dest = self.ca_slot[ci].dest;
            let v = if dest == super::CaDest::Rhs {
                v
            } else {
                self.st.store_image(&lhs, v)
            };
            let real = dest == super::CaDest::RealImage;
            if real {
                // A real destination, under IEEE 754 equality (`+0.0` and `-0.0`
                // are one value; identical NaN bits too, the recorded split
                // Q-NANDCA, `value::real_values_same`). (b): the same value as the
                // one already scheduled keeps that schedule.
                if self.last_ca[ci]
                    .as_ref()
                    .is_some_and(|p| p.is_real && crate::value::real_values_same(p, &v))
                {
                    continue;
                }
                // (c): the same value as the left-hand side holds NOW deschedules
                // the pending write (the generation bump) and schedules nothing —
                // `assign #2 b = a;` with `a` 1.0 then -0.0 leaves `b` +0.0
                // (iverilog, sv2v). `last_ca` follows the driven value, so a later
                // rhs equal to the cancelled one schedules again, and
                // `delayed_landed_in_settle` keeps reading "the value last
                // computed is the value driven".
                if self
                    .real_lhs_now(ci)
                    .is_some_and(|cur| crate::value::real_values_same(&cur, &v))
                {
                    self.ca_slot[ci].gen += 1;
                    self.last_ca[ci] = self.last_ca_drv[ci].clone();
                    continue;
                }
            } else if self.last_ca[ci].as_ref() == Some(&v) {
                // (b), bitwise. (c) is unobservable for an integral destination
                // (an equal store is no change), and a signed-zero pair is two
                // values there (`logic [63:0]`).
                continue; // stored value unchanged → no new scheduled write
            }
            // S1: the per-bit rise/fall/turnoff delay is measured from the value
            // the net CURRENTLY holds — i.e. the last value this assign actually
            // DROVE (`last_ca_drv`), NOT the previous RHS (`last_ca`). The two
            // differ on inertial supersede (a new RHS change before the prior
            // delayed write lands): the pending write never updated `last_ca_drv`,
            // so the baseline correctly stays the net's present output.
            let old = self.last_ca_drv[ci].clone();
            // DEFERRED before the declaration initializers (`Scheduler::pre_init`,
            // the first settle of a design that has some): a runtime delay read
            // here is a phantom (`int dv = 5; assign #(dv) z = 1'b1;` would go
            // on the wheel for `now + 0`), and a zero-delay LANDING here would
            // commit the transition baseline to a phantom rhs (`reg [1:0] s =
            // 2'b01; wire b = (s === 2'bxx); assign #(0, 9) y = b;` landed 1
            // and then measured the initializer's 0 as a fall of 9, both
            // oracles x/0 — review r1 soundness F2). Nothing is recorded, so
            // the initializer re-settle's pass decides from the real values;
            // the x-drive stands meanwhile. A non-zero constant delay still
            // schedules here as it always has (the re-settle's generation bump
            // supersedes it when the rhs moves).
            if self.pre_init {
                let runtime = self.ca_is_runtime_delay(ci);
                let zero = !runtime
                    && self.effective_ca_delay(nets, ci, d, old.as_ref(), &v, real) == Some(0);
                if runtime || zero {
                    self.ca_slot[ci].rhs_seen = None; // deferred: the re-settle decides
                    continue;
                }
            }
            self.last_ca[ci] = Some(v.clone());
            self.ca_slot[ci].gen += 1;
            // THE LHS OFFSETS MUST COME FROM THE SAME STORE AS THE RHS. This
            // read `self.resolve_lvalue_offsets` unconditionally — the engine's
            // own `EvalCtx` — while the value above already crossed the seam.
            // On a native run `sched.st` is never written, so a dynamic index
            // (`assign #1 y[i] = v;`) read X, became the out-of-range sentinel
            // and the write was DROPPED: same exit code, same everything, one
            // bit silently missing. Two halves of one feature reading two
            // stores — and the X-drive half in `native/run.rs` was already
            // using the arena, which is what made the survivor visible as an
            // `x` at the right bit position.
            // A dynamic index that reads a heap net goes through `HeapRouted` like the
            // rhs above; the bare arena answers x for a handle it does not own.
            let offs = match nets {
                Some(r) if r.routes_heap_to_state() => {
                    let hr = crate::state::HeapRouted {
                        st: self.st,
                        nets: r,
                    };
                    crate::eval::resolve_offsets(&self.st.mk_eval_ctx_with(&hr), &lhs)
                }
                Some(r) => crate::eval::resolve_offsets(&self.st.mk_eval_ctx_with(r), &lhs),
                None => self.resolve_lvalue_offsets(&lhs),
            };
            // The per-transition delay for THIS change — the uniform `d`, the
            // constant rise/fall/turnoff sidecar, or the runtime lane, decided
            // in `effective_ca_delay` (sched/ca_delay.rs). `None` = never fires.
            let Some(eff_d) = self.effective_ca_delay(nets, ci, d, old.as_ref(), &v, real) else {
                // The generation bump above still stands, so a write this assign
                // already had pending is cancelled — the inertial cancel is a
                // property of the rhs changing, not of the new delay being
                // finite.
                continue;
            };
            if eff_d == 0 && self.settle_may_land() {
                self.last_ca_drv[ci] = Some(v.clone());
                landings.push((lhs, v, offs));
                continue;
            }
            let tick = self.st.now.saturating_add(eff_d);
            self.delayed_ca.entry(tick).or_default().push((
                ci as u32,
                self.ca_slot[ci].gen,
                lhs,
                v,
                offs,
            ));
        }
        landings
    }

    /// The delayed cont-assign writes due at `tick`, generation-filtered — the
    /// inertial cancel. The CALLER performs the write, because the two backends
    /// write different stores; everything about WHICH writes survive is here.
    ///
    /// `last_ca_drv` is updated for each surviving write: it is the baseline the
    /// next transition's per-bit delay is measured from, and a superseded write
    /// must not move it (which is why the filter and the update are one step).
    pub(crate) fn take_due_delayed_ca(&mut self, tick: u64) -> Vec<(Lvalue, Value, Offsets)> {
        let mut out = Vec::new();
        if let Some(writes) = self.delayed_ca.remove(&tick) {
            for (ci, gen, lhs, v, offs) in writes {
                if self.ca_slot[ci as usize].gen != gen {
                    continue;
                }
                self.last_ca_drv[ci as usize] = Some(v.clone());
                out.push((lhs, v, offs));
            }
        }
        out
    }

    /// The earliest tick with a pending delayed cont-assign write, if any.
    pub(crate) fn next_delayed_ca(&self) -> Option<u64> {
        self.delayed_ca.keys().next().copied()
    }

    /// The REAL value the left-hand side of delayed cont-assign `ci` holds now,
    /// for §10.3.3 step (c), or `None` when it is not a real value this driver
    /// can name. Asked only for a real destination (`State::real_dest`).
    ///
    /// After a landing it is the value last DRIVEN (`last_ca_drv`). Before the
    /// first one the destination holds `+0.0`: a whole `real` with a SOLE driver
    /// holds its initial x drive (`delayed_owes_initial_x`), which a real stores
    /// as `+0.0` (`coerce_assign`: x reads as 0); a word of a static `real` array
    /// at a CONSTANT index holds its `+0.0` default, and this assign is its only
    /// driver — not by `delayed_sole` (per NET, false for any element-wise array)
    /// but by the E3018 gate (`elaborate::cont_var`), which keeps a continuous
    /// `assign` to a `real` array only as one per element, each at a constant
    /// index it folds, every element once (iverilog and sv2v refuse a second
    /// driver of one element). The index is read as the store reads it
    /// (`sim_ir::selfwidth::offset_value`), but only what the gate's own fold admits
    /// arrives (`const_expr_u64`: a constant, `+`, `-`; `ra[1]` of `real ra[1:2]`,
    /// `ra[1-1]`, a folded parameter), in range; `$clog2`, `?:`, a cast, a call, `[-1]` stay
    /// E3018. A dynamic array's element never comes here (`ca_static_dest`). Any other —
    /// a shared net, a dynamic index — is not this driver's to name. Measured:
    /// `real a = -0.0; assign #0 b = a;` leaves `b` +0.0 (iverilog, sv2v), and `a`
    /// 1.0 then -0.0 under `#3` before anything landed leaves it +0.0 too.
    fn real_lhs_now(&self, ci: usize) -> Option<Value> {
        if let Some(d) = &self.last_ca_drv[ci] {
            return d.is_real.then(|| d.clone());
        }
        let ir = self.st.ir;
        let [c] = ir.cont_assigns[ci].lhs.chunks.as_slice() else {
            return None;
        };
        let len = ir.nets[c.net as usize].array_len;
        let at_default = match c.word {
            None => self.delayed_sole[ci] && len <= 1,
            Some(w) => sim_ir::selfwidth::offset_value(sim_ir::selfwidth::ExprCtx::of(ir), w)
                .is_ok_and(|k| (0..i128::from(len)).contains(&k)),
        };
        at_default.then(|| Value::from_f64(0.0))
    }

    /// Does this delayed cont-assign still owe its initial X drive?
    ///
    /// `assign #3 o = a & b` reads `o == x` during `[0, d)` — iverilog-pinned —
    /// and that x has to propagate through the fixpoint, so it is driven inside
    /// the settle rather than at the wheel. Only while the first real write has
    /// not landed, and only for a SOLE driver (a shared net's every-delta
    /// x-drive would oscillate against the concurrent driver).
    pub(crate) fn delayed_owes_initial_x(&self, ci: usize) -> bool {
        self.last_ca_drv[ci].is_none() && self.delayed_sole[ci]
    }

    /// Is cont-assign `ci` on S1's RUNTIME structural-delay lane?
    pub(crate) fn ca_is_runtime_delay(&self, ci: usize) -> bool {
        self.st.ca_delay_exprs.contains_key(&(ci as u32))
    }

    /// May a delayed assign land its value inside the CURRENT settle? Only
    /// before arming, and not in the pre-initializer settle
    /// (`Scheduler::pre_init`), where `schedule_delayed_cas` defers every
    /// zero-delay decision to the re-settle. Whether it then lands is that
    /// function's (the effective delay).
    pub(crate) fn settle_may_land(&self) -> bool {
        !self.armed && !self.pre_init
    }

    /// Which delayed assigns landed their time-0 value inside the settle —
    /// indexed by cont-assign, read by `t0_edge::settle_constant_nets` (so a
    /// `#0` driver of a literal loses the settle's edge like an undelayed one)
    /// and `alias::copy_nets_landed` (so a `#0` copy gets the copy repair and
    /// suppression; the landing itself is `schedule_delayed_cas`'s). "Landed"
    /// is: the value the assign last computed IS the
    /// value it drove — a driver with a write still pending (`#(0, 9)` landed
    /// its x at the first settle and then scheduled the initializer's 0 for
    /// tick 9) is not, whatever it drove earlier.
    pub(crate) fn delayed_landed_in_settle(&self) -> Vec<bool> {
        (0..self.last_ca.len())
            .map(|ci| self.last_ca_drv[ci].is_some() && self.last_ca[ci] == self.last_ca_drv[ci])
            .collect()
    }

    /// Arm processes at t0 per Verilog initial/always semantics.
    /// `false` when the time-0 re-settle after the declaration initializers
    /// did not converge (a cont-assign oscillator that only closes once an
    /// initializer has landed): the fatal is already emitted and nothing is
    /// armed, and the caller reports `DeltaLimit` exactly as it does for the
    /// first settle. Every other early exit latches `finished` and returns
    /// `true`, so `run()` ends the run the way its own guards do.
    pub fn arm_processes(&mut self) -> bool {
        // Pre-seed top-level activities 1:1 with process declarations. `tie ==
        // template == declaration index` so existing single-process ordering is
        // byte-identical to before the activity-id refactor.
        //
        self.free_activities.clear();
        self.free_barriers.clear();
        self.seed_base_activities();
        self.arm_processes_after_seed()
    }

    /// The base activities, 1:1 with process declarations — `tie == template ==
    /// declaration index`, which is what keeps single-process ordering identical
    /// to before the activity-id refactor.
    ///
    /// A4 split this out of `arm_processes`: tier-3 has its own arming
    /// (`native::run::arm_t0`) and does not call that function, but a fork needs
    /// the same arena to hang children off. One spelling, because "which
    /// activity is which process" is the assumption both executors' ready
    /// ordering rests on.
    pub(crate) fn seed_base_activities(&mut self) {
        self.activities = (0..self.st.ir.processes.len() as u32)
            .map(|pi| Activity {
                call_stack: Vec::new(),
                template: pi,
                tie: pi,
                join_ref: None,
                is_child: false,
                reported: false,
                dead: false,
                wait_fork: None,
                busy: false,
                gen: 0,
                static_level_live: false,
                static_gen: 0,
                edge_arm_seq: 0,
                slice: Slice::fresh(0),
                next_slice: None,
            })
            .collect();
    }

    /// The rest of t0 arming, after the activity arena exists.
    pub(crate) fn arm_processes_after_seed(&mut self) -> bool {
        // TOTAL-OR-FATAL mode gate: every `Terminator::Fork` in every body MUST
        // have a matching `(template, join_bb)` entry in `fork_modes`. A miss means
        // a keying mismatch / lost sidecar (the trailer rides outside the schema
        // gate, so a truncated `.velab` can reach here) — P1-7: emit a FATAL
        // diagnostic and end the run at t0 (was: panic), never a fabricated
        // default that would silently miscompile join_any/join_none.
        let mut missing: Option<(u32, u32)> = None;
        for (proc_id, p) in self.st.ir.processes.iter().enumerate() {
            for blk in &p.body {
                if let Terminator::Fork { join, .. } = &blk.term {
                    if !self.fork_modes.contains_key(&(proc_id as u32, *join)) {
                        missing = Some((proc_id as u32, *join));
                        break;
                    }
                }
            }
        }
        if let Some((tmpl, join)) = missing {
            self.fatal_fork_mode_missing(tmpl, join);
            return true; // nothing armed; run() sees `finished` and ends immediately
        }

        // §4.5.256: STATIC INITIALIZATION, before anything is armed. IEEE 1800 §6.21 puts
        // a declaration initializer "before any initial or always block starts", and
        // measurement says that is literal — iverilog gives `always @clk` no edge for
        // `reg clk = 0;`, and none for a non-constant `int nc = src + 1;` either. Running
        // these as ordinary t0 processes produced both edges, and running them in the
        // right ORDER (the previous half of this slice) does not help: the arming has
        // already happened. They are executed here, in initialization order, and then
        // skipped by the arming loop exactly like a `final` block.
        //
        // A synthesized initializer body is straight-line — blocking assignments plus the
        // queue / dyn-array `'{…}` expansions — so it cannot suspend, and `run_body` runs
        // it to completion the same way `run_finals` does.
        let inits = std::mem::take(&mut self.st.init_procs);
        // Only what the INIT PHASE itself made dirty is un-dirtied below, so the mark is
        // taken first. `settle_t0` already ran (lib.rs, before arming) and its
        // t0 writes are on this same list; clearing the list wholesale threw those away
        // too, and they are not recoverable — the settle inside `run()` writes the same
        // value, and `note_change` only records an ACTUAL change, so an
        // `always @(w)` on `assign w = 1'b1;` simply never fired. Design-wide, since one
        // unrelated `reg r = 1'b0;` anywhere is enough to enter this branch.
        // The mark is a LENGTH, and the initializers' entries are copied out of
        // the list before the re-settle below appends its own, so the rollback
        // removes exactly the initializers' set and nothing after it.
        let settled = self.st.dirty.len();
        for pid in &inits {
            // An out-of-range ProcId means a truncated / mismatched sidecar, exactly like
            // the fork-mode gate above — silently skipping it would drop a design's
            // initializers with no diagnostic. The IR is unusable either way, so say so.
            if (*pid as usize) >= self.activities.len() {
                self.fatal_init_proc_missing(*pid);
                return true;
            }
            let entry = self.st.ir.processes[*pid as usize].entry;
            let _ = self.run_body(*pid, entry);
        }
        // HEAP-WAKE: stage the initializer bodies' heap marks into `dirty` HERE, so
        // they land AFTER `settled` and are dropped by the rollback below with every
        // other initializer write. `int w[] = new[3];` must not hand `always_comb n =
        // w.size()` an event, for the same reason `reg clk = 0;` must not hand
        // `always @clk` an edge (IEEE §6.21: a declaration initializer runs before any
        // process starts). Anything staged BEFORE this point belongs to the t0
        // cont-assign settle, which cannot mutate the heap, and is dropped with them.
        self.drain_heap_marks();
        // INITIALIZER RE-SETTLE — the tier-3 twin is in `arm_t0`, the
        // measurement in `crate::t0_edge`. The settle above ran with every
        // variable at its declared default, so a driver that reads an
        // initialised variable settled on a PHANTOM value: `reg r = 1; wire w =
        // (r !== 1'b1);` settled `w` to 1 (`x !== 1`), and the first delta's
        // settle brought it to 0 — `always @(posedge w)` printed `P 0` and the
        // negedge waiter `N 0`, where both oracles print only the level line
        // `W 0 w=0`. IEEE 1800 §6.21 puts the initializer before any process
        // starts, so the value a process can first observe is the one settled
        // AFTER it. The initializers' writes marked every driver reading them
        // (`ca_dirty`, through the funnel), so this is the dirty-settle of
        // exactly those drivers and whatever they feed, to a fixpoint; a net it
        // moves for the first time joins the list here (past the mark, and
        // kept: `init_nets` is what the rollback removes), and a net the first
        // settle already moved keeps its membership. The edge mask each of
        // them carries is rebuilt below from the pre-settle bit to the value
        // that stands now, which is what erases the phantom's hop.
        let init_nets: Vec<u32> = self.st.dirty[settled..].to_vec();
        // Only when the design has declaration initializers (the tier-3 twin
        // says why the test is on the LIST and not on `init_nets`: a heap
        // initializer leaves no net dirt, and `ca_always` alone would be
        // visited for nothing on a design with no initializer). The delta
        // budget is the run loop's: it resets the counter before the first
        // delta's settle, where this work ran before.
        if !inits.is_empty() {
            // The runtime structural-delay lane is decided HERE, with the
            // initializers landed (`Scheduler::pre_init`): the re-settle's
            // `schedule_delayed_cas` visits every delayed assign, whether or
            // not an initializer wrote its rhs.
            self.pre_init = false;
            self.delta_count = 0;
            if self.settle_cont_assigns().is_none() {
                return false;
            }
        }
        // COPY-NET REPAIR — the tier-3 twin is `native::run::arm_t0`, and the
        // whole argument lives in `crate::alias`. A net whose every continuous
        // driver MOVES bits rather than computing them has no state of its own,
        // but the settle above evaluated those drivers while their sources still
        // held their declared defaults, so the copies are redone here
        // (initializers have landed) and then handed their sources' event status.
        // Without it the run loop's first delta does the copy, and THAT move is
        // the transition the source never made (ROADMAP §2-N).
        //
        // The writes go in before the rollback so they are dropped with the
        // initializers'; the suppression goes after it, so each source's dirt is
        // the settle's answer alone. `copy_nets` is in dependency order, so one
        // pass repairs a chain and every source's flag is final when its reader
        // asks.
        let landed = self.delayed_landed_in_settle();
        let copies = crate::alias::copy_nets_landed(self.st.ir, &landed);
        for cn in &copies {
            for &ci in &cn.cas {
                // ROADMAP §2 🆕 AB: a held copy is evaluated at the release.
                if self.t0_hold.held_now(ci) {
                    continue;
                }
                // ENG-1c: a DELAYED driver (a `#0` copy that landed in the settle)
                // is not re-written: its time-0 value is its own §10.3.3 decision,
                // made by the re-settle's `schedule_delayed_cas` with the
                // initializers landed, and the re-evaluated rhs would overwrite a
                // (c)-declined landing (`real r = -0.0; assign #0 c = r;` leaves `c`
                // +0.0, iverilog and sv2v; the rewrite stored -0.0). Membership and
                // the suppression below are unchanged. Tier-3 twin: `arm_t0`.
                if self.st.ir.cont_assigns[ci].delay.is_some() {
                    continue;
                }
                let lhs = self.st.ir.cont_assigns[ci].lhs.clone();
                let ca_rhs = self.st.ir.cont_assigns[ci].rhs;
                let v = self.eval_cont_assign(ci, &lhs, ca_rhs);
                let offs = self.resolve_lvalue_offsets(&lhs);
                self.st.write_lvalue(&lhs, v, &offs);
            }
        }
        self.find_classes();

        // …and drop what those writes made dirty. "Before any process is armed" means the
        // initialization is not a transition anyone can observe: `reg clk = 0;` must not
        // hand `always @clk` an X→0 edge, and `int nc = src + 1;` must not hand one to
        // `always @nc` either (both measured against iverilog, both wrong before). The
        // t0 continuous-assign settle re-evaluates every assign from scratch rather than
        // from this list, so clearing it costs nothing there.
        if !init_nets.is_empty() {
            for &n in &init_nets {
                self.st.dirty_flag[n as usize] = false;
                // An initializer is not an event (IEEE §6.21): the net's change
                // sequence goes back to 0 so a static waiter armed below (at 0)
                // does not read the initializer's write as a change after its arm.
                self.st.last_change_seq[n as usize] = 0;
            }
            let mut v = std::mem::take(&mut self.st.dirty);
            v.retain(|n| self.st.dirty_flag[*n as usize]);
            self.st.dirty = v;
        }
        // T0 EDGE REBUILD, the tier-3 twin is in `arm_t0`. The funnel folded
        // every time-0 hop into `slot_edge` — `declared default → phantom →
        // settled value` for a driver the re-settle above moved twice — and
        // the first delta's edge scan reads that mask. The time-0 transition a
        // process can observe is the one from the bit the net held before the
        // settle (`t0_b0`, taken in `settle_t0`) to the bit it holds now, so
        // the mask is ASSIGNED from that pair; a net whose bit 0 never moved
        // gets 0, one that moved once gets what the funnel gave it. The rule
        // for the pair is the funnel's own (`edge_mask`): `z → 1` is a posedge
        // (both oracles fire `P 0 w=01` on `reg r = 0; wire [1:0] w = {r,
        // 1'b1};`), `z → 0` a negedge (IEEE 1800 §9.4.2; iverilog fires `N 0
        // w=10` on `{r, 1'b0}` and is silent on `(r !== 1'b1)`, verilator holds
        // no z — ROADMAP §2 Oracle splits).
        for &n in &self.st.dirty {
            let i = n as usize;
            if self.st.is_edge_target[i] {
                let old = self.t0_b0.get(i).copied().unwrap_or(sim_ir::FourState::Z);
                let new = crate::state::scalar_bit0(&self.st.nets[i].cur);
                self.st.slot_edge[i] = crate::state::edge_mask(old, new);
            }
        }
        // T0 EDGE-CLEAR, the tier-3 twin is in `arm_t0`; the rule and its
        // measurement live in `crate::t0_edge`. The settle's record stays on
        // the list so a LEVEL waiter fires on it (below), but the write funnel
        // also folded each net's `declared default → settled value` hop into
        // its `slot_edge` mask, and the first delta's edge scan read `z → 1`
        // as a posedge: `wire w = 1'b1; always @(posedge w)` printed `P 0`
        // where neither oracle prints a line. Only a SETTLE-CONSTANT net — one
        // whose every driver reads literals and other settle-constant nets —
        // loses that mask; a driver reading a variable keeps it, because both
        // oracles fire `P 0` for `reg r = 0; wire [1:0] w = {r, 1'b1};`.
        // Membership is untouched. A value written to the net later in time 0
        // is a fresh change: the net is no longer dirty once the first delta
        // drains, so `note_change` resets the mask on its next dirtying.
        let settle_const = crate::t0_edge::settle_constant_nets(self.st.ir, &landed);
        for &n in &self.st.dirty {
            if settle_const.get(n as usize).copied().unwrap_or(false) {
                self.st.slot_edge[n as usize] = 0;
            }
        }
        // T0 X-DROP, the tier-3 twin is in `arm_t0`. What survives above is the
        // settle's own record of every net it moved off its declared default,
        // and a level waiter armed below fires on it — that is how `always
        // @(w)` on `assign w = 1'b1;` gets its time-0 run (the paragraph above
        // `settled`). The same record also carried `z → x`: a driver whose
        // every operand was still x (`wire w = r + 1;` before any `initial`
        // wrote `r`, a delayed `assign #5` holding its x until the first write
        // lands, a multi-driver x, `logic d; assign d = 1'bz;`), and
        // `always @(w)` ran once at time 0 with `w = x` — one extra line, or a
        // value (`always @(w) q = w;` turned a `reg q = 9` into x). iverilog
        // gives that hop NO event, and a settled value with a definite bit
        // somewhere always gets one (`1'b1`, `00xx`, `x101`, `z0`); where it
        // wakes on a no-definite value it contradicts itself on equal values
        // (`Value::any_definite`), so the drop is on the VALUE, not the driver
        // shape, and it is applied to COMPUTED nets
        // only: a copy net (`crate::alias`) has no event of its own and takes
        // its sources' status in the suppression below, which is why the drop
        // runs first — a dropped source then reads as "did not move" there
        // (`wire s; assign s = 1'bz; logic d; assign d = s;` wakes nothing,
        // iverilog-pinned), while a copy of a net that did move keeps the
        // iverilog answer it already had (`2'b1z` → `vv[0]` → `d`, the
        // copy-net suite). Nothing else is touched: the write stands (VCD,
        // `$display` reads), the edge accumulator is untouched (`z → x` is
        // neither edge, IEEE 1800 §9.4.2), and a definite value written to the
        // net later in time 0 is a fresh change that wakes as before.
        let copy_dst: std::collections::BTreeSet<u32> = copies.iter().map(|cn| cn.dst).collect();
        let undefined: Vec<u32> = self
            .st
            .dirty
            .iter()
            .copied()
            .filter(|n| {
                !copy_dst.contains(n)
                    && !crate::alias::settled_has_definite_bit(self.st, self.st.ir, *n)
            })
            .collect();
        for &n in &undefined {
            self.st.dirty_flag[n as usize] = false;
        }
        let mut dropped_any = !undefined.is_empty();
        // SUPPRESSION ONLY, and TRANSITIVE — the tier-3 twin says why: a copy net
        // cannot carry an event nothing in its source CHAIN had, but it CAN
        // legitimately stay put while a source moves, because the two nets have
        // their own storage defaults. `moved` forwards a source's movement past a
        // copy whose own default masked it.
        let mut moved: std::collections::BTreeMap<u32, bool> = std::collections::BTreeMap::new();
        for cn in &copies {
            let d = cn.dst as usize;
            let m = cn.srcs.iter().any(|&s| {
                self.st.dirty_flag[s as usize] || moved.get(&s).copied().unwrap_or(false)
            });
            moved.insert(cn.dst, m);
            if !m && self.st.dirty_flag[d] {
                self.st.dirty_flag[d] = false;
                dropped_any = true;
            }
        }
        if dropped_any {
            // `dirty` is a list with a membership flag beside it, so a cleared
            // flag has to be paid for by compacting the list — `propagate_changes`
            // reads the LIST, not the flags.
            let mut v = std::mem::take(&mut self.st.dirty);
            v.retain(|n| self.st.dirty_flag[*n as usize]);
            self.st.dirty = v;
        }
        let init_set: std::collections::BTreeSet<u32> = inits.iter().copied().collect();

        // The time-0 seeds are one wake group: one `seq`, declaration order by `tie`.
        let seq = self.take_start_seq();
        for aid in 0..self.activities.len() as u32 {
            let tmpl = self.activities[aid as usize].template as usize;
            // P2-E: `final` blocks are Initial-shaped in the IR but never
            // armed — `run_finals` executes them after the main loop ends.
            if self.st.final_procs.contains(&(tmpl as u32)) {
                continue;
            }
            // …and neither is a declaration-initializer body: it already ran above.
            if init_set.contains(&(tmpl as u32)) {
                continue;
            }
            let tie = self.activities[aid as usize].tie;
            let entry = self.st.ir.processes[tmpl].entry;
            let ready = Ready {
                seq,
                tie,
                proc: aid,
                block: entry,
            };
            match self.st.ir.processes[tmpl].sensitivity.kind {
                // `initial` (and a self-timed / inert `always`) runs in the first
                // time-0 batch.
                SensKind::Initial => {
                    push_sorted(&mut self.cur.active, ready);
                }
                // `always_comb` / `always_latch`: IEEE 1800 §9.2.2.2 runs it once
                // at time zero "after all initial and always procedures have been
                // started" (wording from secondary sources). So it is ARMED now,
                // as a level block is — a write in the first batch, or the
                // time-0 settle, wakes it like any later change — and its
                // implicit pass waits in `t0_implicit` for the first Inactive
                // promotion, where `run` gives each pass a batch of its own and a
                // settle after it, ahead of the `#0` resumes. Run in the first
                // batch instead, it read every net an `initial` or a continuous
                // assign had not yet written (a W4031 / E4003 at time 0 both
                // oracles do not print, an x→0→1 glitch at `@(negedge y)`).
                SensKind::Comb | SensKind::Latch => {
                    self.arm_sensitivity(aid, 0);
                    push_sorted(&mut self.t0_implicit, ready);
                }
                // edge / level blocks wait for the first event (no t0 run).
                SensKind::Edge | SensKind::Level => self.arm_sensitivity(aid, 0),
            }
        }
        // Wake-group refresh point (1): after the time-0 seeding.
        self.refresh_wake_seq();
        // From here a zero-delay continuous-assign write is an Inactive-region
        // event of its time step (`Scheduler::armed`).
        self.armed = true;
        true
    }

    /// Register an always block's static sensitivity as waiters / edge map. `pi`
    /// is an ACTIVITY id; the body/sensitivity is resolved through its template.
    /// Only ever called for TOP-LEVEL activities (children have no static
    /// sensitivity — they run a sub-chain of their template body).
    /// Does a LIVE static-level waiter exist for `pi`? The engine-side twin of
    /// `native::wake::WakeTable::level_armed`, so the tier-3 differential can
    /// compare re-arming against the engine instead of against a hard-coded
    /// expectation. `arm = None` is what makes a waiter STATIC sensitivity.
    #[cfg(test)]
    pub(crate) fn has_static_level_waiter(&self, pi: u32) -> bool {
        self.static_level_waiter_count(pi) > 0
    }

    /// How many EDGE registrations does `pi` hold? The other half of the arm
    /// state, and the differential was one-sided without it: `has_static_level_
    /// waiter` inspects only `WaitCause::Level`, so a `Scheduler::rearm` that
    /// wrongly re-registered an Edge landed in `net_to_edge` where no probe
    /// looked — the exact 2^k bug the tier-3 restatement exists to mirror, and it
    /// passed. Measured.
    #[cfg(test)]
    pub(crate) fn edge_registration_count(&self, pi: u32) -> usize {
        self.net_to_edge
            .iter()
            .flat_map(|v| v.iter())
            .filter(|(_, r)| r.proc == pi)
            .count()
    }

    /// The continuous assigns `levelize::ca_deps` refused to certify — the ones a
    /// settle pass must visit unconditionally, whatever the dirty worklist says.
    /// Read by the tier-3 settle so the two visit the same set.
    pub(crate) fn ca_always(&self) -> &[u32] {
        &self.ca_always
    }

    /// The multi-driven groups `(net, driver cont-assign indices, kind)` this
    /// scheduler resolves. Read by the tier-3 settle so both loops resolve the
    /// SAME groups with the same member order — the table is built once in
    /// `Scheduler::new` from `multi_driver_groups` plus the wired-kind sidecars,
    /// and a second derivation could classify a design differently.
    pub(crate) fn md_groups(&self) -> &[(u32, Vec<usize>, u8)] {
        &self.md_nets
    }

    /// Whether cont-assign `ci` is a member of a multi-driven group — such a
    /// driver is written ONCE by the group resolution, never individually.
    /// Read by the tier-3 settle's per-driver loop for the same skip the
    /// engine's loop takes.
    pub(crate) fn ca_is_md(&self, ci: usize) -> bool {
        self.ca_md[ci]
    }

    /// Every pending activation, as `(tick, inactive, proc, block)`.
    ///
    /// The engine-side twin of `NativeKernel::pending_resumes_for_test`, so a
    /// `Terminator::Delay` can be compared for WHERE it filed the resume rather
    /// than only for what it wrote — a suspension writes nothing, so the store
    /// comparison the body differential already makes is blind to it entirely.
    /// Current-time buckets report `now` as their tick.
    #[cfg(test)]
    pub(crate) fn pending_resumes_for_test(&self) -> Vec<(u64, bool, u32, u32)> {
        let mut v: Vec<(u64, bool, u32, u32)> = Vec::new();
        for r in &self.cur.active {
            v.push((self.st.now, false, r.proc, r.block));
        }
        for r in &self.cur.inactive {
            v.push((self.st.now, true, r.proc, r.block));
        }
        for r in &self.spawned {
            v.push((self.st.now, false, r.proc, r.block));
        }
        for (&t, evs) in &self.wheel {
            for (region, r) in evs {
                v.push((t, matches!(region, RegionTag::Inactive), r.proc, r.block));
            }
        }
        v
    }

    /// Drop `pi`'s live static-level waiter, as a fire does. Test-only: the
    /// differential needs the same consume-then-re-arm sequence on both sides.
    #[cfg(test)]
    pub(crate) fn consume_static_level_waiter_for_test(&mut self, pi: u32) {
        let before = self.waiters.len();
        let gen = self.activities[pi as usize].static_gen;
        self.waiters.retain(|w| {
            !(w.ready.proc == pi
                && !w.in_body
                && w.gen == gen
                && matches!(w.cause, crate::sched::WaitCause::Level { .. }))
        });
        self.n_level_waiters -= before - self.waiters.len();
        self.activities[pi as usize].static_level_live = false;
    }

    /// How many LIVE static-level waiters does `pi` hold? At most one
    /// (`Activity::static_level_live`); the count is what shows a second one,
    /// which `has_static_level_waiter` cannot.
    #[cfg(test)]
    pub(crate) fn static_level_waiter_count(&self, pi: u32) -> usize {
        let gen = self.activities[pi as usize].static_gen;
        self.waiters
            .iter()
            .filter(|w| {
                w.ready.proc == pi
                    && !w.in_body
                    && w.gen == gen
                    && matches!(w.cause, crate::sched::WaitCause::Level { .. })
            })
            .count()
    }

    /// `arm_seq` = the change sequence this arming is AFTER: 0 at time 0 (the
    /// settle's changes, stamped before any arming, are the first events and must
    /// reach the waiter), the current sequence on a re-arm (`rearm`), so a write
    /// made earlier in the batch the process just ran in is not its event.
    pub(crate) fn arm_sensitivity(&mut self, pi: u32, arm_seq: u64) {
        let tmpl = self.activities[pi as usize].template as usize;
        let tie = self.activities[pi as usize].tie;
        let p = &self.st.ir.processes[tmpl];
        let entry = p.entry;
        // Stored by value: `seq` is overwritten when the registration fires.
        let ready = Ready {
            seq: 0,
            tie,
            proc: pi,
            block: entry,
        };
        match p.sensitivity.kind {
            SensKind::Edge => {
                let edges: Vec<EdgeTerm> = p.sensitivity.edges.clone();
                for et in edges {
                    self.net_to_edge[et.net as usize].push((et.kind, ready));
                }
            }
            // Level AND inferred-combinational (`@*`/`always_comb`/`always_latch`,
            // whose `Comb`/`Latch` edges hold the elaborate-inferred read-set):
            // re-fire on ANY change of a read net. Empty edges (e.g. a bare
            // self-timed `always` that re-arms via in-body #/@) register nothing.
            SensKind::Level | SensKind::Comb | SensKind::Latch => {
                if p.sensitivity.edges.is_empty() {
                    return;
                }
                // At most ONE live static waiter per activity (`Activity::
                // static_level_live`). In a run every activation start consumes
                // the waiter — a fire, or `take_t0_trigger` for an implicit
                // time-0 pass — so a re-arm finds none live; arming is kept
                // idempotent anyway (a second arm refreshes `arm_seq`), as native's
                // one `level_armed` bool is, and the s584 unit differential pins
                // the two: a pushed second waiter would wake the block twice per
                // change on interp/vm and once on native. The scan runs only while
                // the flag is set.
                let gen = self.activities[pi as usize].static_gen;
                let live = if self.activities[pi as usize].static_level_live {
                    self.waiters.iter().position(|w| {
                        w.ready.proc == pi
                            && !w.in_body
                            && w.gen == gen
                            && matches!(w.cause, WaitCause::Level { .. })
                    })
                } else {
                    None
                };
                match live {
                    Some(i) => self.waiters[i].arm_seq = arm_seq,
                    None => {
                        let nets: Vec<u32> = p.sensitivity.edges.iter().map(|e| e.net).collect();
                        self.waiters.push(Waiter {
                            cause: WaitCause::Level { nets },
                            ready,
                            in_body: false, // static sensitivity: re-fire on any change after the arm
                            arm_seq,
                            gen,
                        });
                        self.n_level_waiters += 1; // WAITER-POOL p2
                        self.activities[pi as usize].static_level_live = true;
                    }
                }
            }
            _ => {}
        }
    }

    /// P2-E: execute every `final` block ONCE, ascending ProcId, after the
    /// main loop ends (any finish reason). Bodies are zero-time by elaborate
    /// contract (timing controls rejected), so each runs entry→Return in one
    /// activation; a `$finish` inside one is absorbed (the run is already
    /// ending — IEEE end-of-sim re-entry must not recurse).
    pub(crate) fn run_finals(&mut self) {
        let finals: Vec<u32> = self.st.final_procs.iter().copied().collect();
        // A `$finish` reached in the Active region ends the run at the stable
        // point of its time step (`finish_pending`), so a clocked checker or a
        // `cnt <= cnt + 1` on a finish-coincident edge has already sampled that
        // edge by the time the `final` blocks run.
        for pid in finals {
            if (pid as usize) >= self.activities.len() {
                continue; // defensive: stale side table
            }
            let entry = self.st.ir.processes[pid as usize].entry;
            let _ = self.run_body(pid, entry);
            // flush any $strobe/$monitor the final body queued (postponed
            // machinery is per-timestep; end-of-sim is the last timestep).
            self.flush_postponed();
        }
    }

    // ── main loop ────────────────────────────────────────────────────────

    /// THE single process-body dispatch seam (P4). The interpreter is the
    /// always-available reference; the Bytecode backend (P0a) routes codegen-able
    /// bodies (the P9 suspend-free allow-list) to the VM and falls back to the
    /// interpreter for the rest. A design routinely MIXES the two — e.g. `always_ff` is
    /// codegen-able while its testbench's `initial #1 …` is not (P9b proves the mix is
    /// byte-identical to all-interpreter). The codegen-ability decision + compile is
    /// memoized per template by `vm_compiled` (decide-once cache).
    pub(crate) fn run_body(&mut self, proc: u32, block: u32) -> Step {
        // P2-E `disable fork`: a killed activity's stale resume entries
        // (slot queues, waiters, delay wheel) all funnel through here — drop.
        if self.activities.get(proc as usize).is_some_and(|a| a.dead) {
            return Step::Done;
        }
        // N4 clocking: commit handlers are applied at EDGE DETECTION in
        // `propagate_changes` (before the Active batch), never run here — so no
        // hot-path check is needed in `run_body`.
        self.set_cur_activity(proc);
        // ── R14 (ROADMAP §3 ⑭): per-process activation profile ──
        // ONE read of `proc_prof`, ONE test: the template lookup and the clock
        // read live inside the `Some` arm, so a run without the flag pays for
        // neither. This is the simulator's per-activation seam, and on a design
        // whose bodies are one statement each the seam IS the run — but the
        // measured tax lives in the SETTLE loop, not here (see
        // `settle_cont_assigns`: forcing that loop's flag to a literal `false`
        // took a 64-stage synthetic from +1.3% to +0.11% with this counter still
        // in place).
        //
        // Two `map`s and not one closure: the second one needs `&self` for
        // `activity_template`, which cannot be borrowed inside a closure already
        // holding `&self.st.proc_prof`. The first `map` copies the `bool` out to
        // end that borrow.
        let prof = self.st.proc_prof.as_ref().map(|p| p.timed).map(|timed| {
            (
                self.activity_template(proc) as usize,
                timed.then(std::time::Instant::now),
            )
        });
        // SELF-RETRIG: tag blocking writes made by THIS body to their author, so
        // it is not re-triggered by its own write. Cleared on return — NBA apply,
        // cont-assign settle and clocking commit (all outside `run_body`) then
        // author their writes as `None` (= re-fire normally).
        self.st.blocking_writer = Some(proc);
        let step = match self.st.backend {
            // `Native` cannot arrive here, and since S1d-4c-2c the reason is
            // different from what this comment used to say. It is no longer
            // "there is no native executor": there is, and `simulate` drives it
            // through `native::run::run`, which never calls `Scheduler::run_body`.
            //
            // ⚠️ And the old promise — "the REFERENCE semantics are the safe
            // default, never a panic" — is NOT true any more, so do not lean on
            // it. On a native run `Scheduler::new` is constructed but
            // `arm_processes` is never called, so `self.activities` is EMPTY and
            // the line above (`self.activities[proc].gen`) would panic before
            // this match is reached. Any new `Scheduler` call site on the native
            // path inherits that; the arm is kept because the interpreter and
            // the VM still need it.
            // ⚠️ B2': the `Native` arm is here for the reason the note above
            // gives — it is unreachable, because `simulate` drives tier-3 through
            // `native::run::run` and never calls this. It stays so the match is
            // total in BOTH builds; with `oracle` off it is the only arm left.
            crate::Backend::Native => run_process(self, proc, block),
            #[cfg(feature = "oracle")]
            crate::Backend::Interpreter => run_process(self, proc, block),
            #[cfg(feature = "oracle")]
            crate::Backend::Bytecode => {
                let tmpl = self.activity_template(proc) as usize;
                match self.st.vm_compiled(tmpl) {
                    Some(body) => self.vm_run_body(proc, tmpl, block, body),
                    None => run_process(self, proc, block),
                }
            }
        };
        self.st.blocking_writer = None;
        // R14: charge the activation AFTER the body ran, so `nanos` covers the
        // executor that actually ran it (interpreter, VM or JIT — `run_body` is
        // the seam all three arms leave through).
        if let Some((tmpl, t0)) = prof {
            let ns = t0.map_or(0, |t0| t0.elapsed().as_nanos() as u64);
            if let Some(p) = self.st.proc_prof.as_mut() {
                p.bump_proc(tmpl, ns);
            }
        }
        step
    }

    /// Get-or-compile the machine code for a process TEMPLATE.
    ///
    /// One spelling for two callers. Tier-2 reaches it from `vm_run_body` and
    /// tier-3 from `native::run::dispatch_body`; a `None` entry means "tried and
    /// refused" and must be remembered, which is the part a second copy of this
    /// lookup would be most likely to drop (ROADMAP §5.1-be).
    ///
    /// The cache is keyed by template and not by kernel because a `BodyFn` is a
    /// function of the `CompiledBody` alone — everything store-dependent that it
    /// does leaves through a shim taking the `&mut dyn Kernel` the CALLER
    /// supplies.
    #[cfg(feature = "jit")]
    pub(crate) fn jit_body_for(
        &self,
        tmpl: usize,
        body: &crate::backend::CompiledBody,
    ) -> Option<crate::jit::BodyFn> {
        self.jit.borrow().as_ref()?;
        if let Some(f) = self.jit_bodies.borrow().get(&tmpl) {
            return *f;
        }
        let f = self
            .jit
            .borrow_mut()
            .as_mut()
            .and_then(|e| e.compile_body(body));
        self.jit_bodies.borrow_mut().insert(tmpl, f);
        f
    }

    /// Bytecode-VM body entry (Stage C / C2). The P9 predicate (via `vm_compiled`) has
    /// confirmed this body is suspend-free; `body` is its compiled form, handed in as an
    /// owned `Rc` so this `&mut self` kernel call cannot alias the cache (§2.3).
    ///
    /// The VM bypasses `run_process`, which is where the per-body prologue lives, so it
    /// calls the SAME `exec::enter_body` before `vm_exec` evaluates anything. It used to
    /// carry a hand-copied excerpt that set `cur_time_mult` only; `cur_prec_mult` and the
    /// `%m` scope were missing, so a submodule `$display("%m")` printed whatever scope
    /// another process had left behind. The per-activation termination guard lives inside
    /// `vm_exec` (mirror of exec.rs:176-180).
    #[cfg(feature = "oracle")]
    pub(crate) fn vm_run_body(
        &mut self,
        proc: u32,
        tmpl: usize,
        block: u32,
        body: Rc<crate::backend::CompiledBody>,
    ) -> Step {
        self.k_enter_body(tmpl as u32);
        #[cfg(feature = "jit")]
        {
            // BODY-LEVEL CODEGEN: one boundary crossing per activation instead of one per
            // expression. Compiled once per TEMPLATE (a `None` entry means "tried and
            // refused" and must be remembered).
            {
                let f = self.jit_body_for(tmpl, &body);
                if let Some(f) = f {
                    let b = std::rc::Rc::clone(&body);
                    return crate::jit::run_body_jit(f, self, &b, proc);
                }
            }
        }
        // VM-REGPOOL: lease the register/offset files from the pool, sized to this
        // body, and return them afterwards (a `pop` yields an OWNED buffer, so it no
        // longer borrows `self` and cannot alias the `&mut self` kernel call).
        let mut regs = self.vm_regs_pool.pop().unwrap_or_default();
        regs.clear();
        regs.resize(body.nregs as usize, None);
        let mut offs = self.vm_offs_pool.pop().unwrap_or_default();
        offs.clear();
        offs.resize(body.noffs as usize, None);
        let step = crate::backend::vm_exec(self, &body, proc, block, &mut regs, &mut offs);
        regs.clear();
        self.vm_regs_pool.push(regs);
        offs.clear();
        self.vm_offs_pool.push(offs);
        step
    }
}
