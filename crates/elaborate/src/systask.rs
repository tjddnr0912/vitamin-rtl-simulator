//! system tasks — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;
use sim_ir::pretag::PreTag;

/// Count the ARG-CONSUMING conversion specifiers in a `$display`-family format
/// literal (`$sformatf`-hoist gate, §4.5.127). Scans the raw literal (quotes +
/// deferred escapes): a `\`-escape skips two bytes (so `\%`/`\"` never start a
/// spec), `%%` is a literal percent, and a `%` followed by optional flags/width/
/// precision then a known consumer char (`h x d o b c s t e f g v p u z`) counts
/// one. `%m` (scope) and `%l` (library) consume NO arg and are excluded; any
/// unknown/non-alphabetic conversion is NOT counted. `count >= value_args` gates
/// the hoist as a "no surplus value arg" test (a surplus string arg falls into
/// vita's pre-existing numeric-render-of-a-string gap, a silent-wrong the hoist
/// must not expose). SOUNDNESS: this char-set is exactly the one vita's own
/// `render_template` (sim-engine) consumes, so for WELL-FORMED formats the count
/// equals real consumption ⇒ no surplus is admitted. The flag-skip here is broader
/// than `render_template`'s (it also skips ` `/`#`/misordered flags), so on
/// MALFORMED formats it can OVERcount relative to render — but iverilog itself
/// warns ("unknown/invalid format") on exactly those, so an over-counted surplus
/// never lands on iverilog-clean code (correct-or-loud holds: such a case is a
/// category-b iverilog-warned divergence, not a silent-wrong on valid code).
/// Escaped/octal `%` (`\045`) UNDERcounts → stricter → loud (safe).
pub(crate) fn count_arg_specs(raw: &str) -> usize {
    let b = raw.as_bytes();
    let mut i = 0;
    let mut n = 0;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2, // an escape sequence — skip it (\n, \", \%, …)
            b'%' => {
                i += 1;
                if i >= b.len() {
                    break; // trailing '%'
                }
                if b[i] == b'%' {
                    i += 1; // literal "%%"
                    continue;
                }
                // skip flags / field width / precision
                while i < b.len() && matches!(b[i], b'-' | b'+' | b' ' | b'#' | b'.' | b'0'..=b'9')
                {
                    i += 1;
                }
                if i >= b.len() {
                    break;
                }
                let c = b[i].to_ascii_lowercase();
                if matches!(
                    c,
                    b'h' | b'x'
                        | b'd'
                        | b'o'
                        | b'b'
                        | b'c'
                        | b's'
                        | b't'
                        | b'e'
                        | b'f'
                        | b'g'
                        | b'v'
                        | b'p'
                        | b'u'
                        | b'z'
                ) {
                    n += 1;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    n
}

/// The conversion character each ARG-CONSUMING specifier in a DECODED format
/// template uses, in consumption order — i.e. `spec[k]` is the conversion that
/// will render value-argument `k`.
///
/// ⚠️ This is NOT [`count_arg_specs`] with a different return type, and merging
/// them would break one of the two. `count_arg_specs` answers "could there be a
/// SURPLUS argument", and is deliberately over-eager about flags so that a
/// malformed format over-counts and the `$sformatf` hoist stays strict. This one
/// answers "which conversion lands on argument k", and a wrong answer here is a
/// wrong ARGUMENT rather than a refused optimisation — so its flag/width/
/// precision scan is a transcription of `render_template`'s (sim-engine
/// `builtins/render.rs`), character for character: `-`/`+`/`0` only while the
/// width run is still empty, then digits, then an optional `.` and its digits.
/// Two copies of one algorithm, because that is what makes elaborate's decision
/// ("argument k is the `%p` one, let the aggregate through") and the renderer's
/// walk land on the same argument.
///
/// It takes the DECODED template (`parse_str_literal_text`), which is what the
/// engine renders, so an escaped `\%` is already a literal `%`… and therefore a
/// conversion here exactly as it is there. `%m`/`%M` and every unknown
/// conversion consume no argument and contribute no entry, matching
/// `render_template`'s arms.
pub(crate) fn arg_conv_specs(template: &str) -> Vec<char> {
    let mut out = Vec::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            continue;
        }
        // flags / width / precision — `render_template`'s loop verbatim
        let mut width_digits = String::new();
        while let Some(&d) = chars.peek() {
            if (d == '-' || d == '+' || d == '0') && width_digits.is_empty() {
                if d == '0' {
                    width_digits.push('0');
                }
                chars.next();
            } else if d.is_ascii_digit() {
                width_digits.push(d);
                chars.next();
            } else {
                break;
            }
        }
        if chars.peek() == Some(&'.') {
            chars.next();
            while chars.peek().is_some_and(|d| d.is_ascii_digit()) {
                chars.next();
            }
        }
        let spec = chars.next().unwrap_or('%');
        if matches!(
            spec.to_ascii_lowercase(),
            'd' | 'h' | 'x' | 'o' | 'b' | 'c' | 's' | 't' | 'e' | 'f' | 'g' | 'v' | 'p' | 'u' | 'z'
        ) {
            out.push(spec);
        }
    }
    out
}

/// `$display`→Display … `$dumpall`→DumpAll. `name` retains the leading `$`
/// (parser keeps it, parallel to `ir::sysfunc_id`). Unknown → None.
/// `$monitoron`/`$monitoroff`/`$timeformat` etc. are DEFERRED.
/// Severity-task name → [`SeverityKind`] (P1-1). These do NOT map to a frozen
/// `SysTaskId`; they lower as `Display` + an out-of-band severity entry.
pub(crate) fn map_severity(dollar_name: &str) -> Option<SeverityKind> {
    match dollar_name {
        "$fatal" => Some(SeverityKind::Fatal),
        "$error" => Some(SeverityKind::Error),
        "$warning" => Some(SeverityKind::Warning),
        "$info" => Some(SeverityKind::Info),
        // Parser-synthesized `unique`/`priority` violation report — same
        // machinery as the severity tasks, its own diagnostic code. The name is
        // shared with the producer as a constant so the two cannot drift.
        ast::UNIQUE_VIOLATION_TASK => Some(SeverityKind::UniqueViolation),
        _ => None,
    }
}

/// b/o/h print-task variant → its default radix (P1-5). Exact-match (so
/// `$monitoron`/`$monitoroff` never alias `$monitoro` + a stray suffix).
pub(crate) fn radix_of_systask(dollar_name: &str) -> Option<u8> {
    match dollar_name {
        "$displayb" | "$writeb" | "$strobeb" | "$monitorb" | "$fdisplayb" | "$fwriteb"
        | "$swriteb" => Some(2),
        "$displayo" | "$writeo" | "$strobeo" | "$monitoro" | "$fdisplayo" | "$fwriteo"
        | "$swriteo" => Some(8),
        "$displayh" | "$writeh" | "$strobeh" | "$monitorh" | "$fdisplayh" | "$fwriteh"
        | "$swriteh" => Some(16),
        _ => None,
    }
}

/// True for the FILE-directed `$monitor`/`$strobe` twins, whose first argument is a
/// descriptor. They share the frozen `Monitor`/`Strobe` ids, so this name test is the
/// only thing that distinguishes them — used BOTH by the fmt/args split and by the
/// sidecar record, so the two cannot disagree about which argument is the fd.
pub(crate) fn is_file_monitor_strobe(dollar_name: &str) -> bool {
    matches!(
        dollar_name,
        "$fmonitor"
            | "$fmonitorb"
            | "$fmonitoro"
            | "$fmonitorh"
            | "$fstrobe"
            | "$fstrobeb"
            | "$fstrobeo"
            | "$fstrobeh"
    )
}

/// Is `e` a MULTI-segment dotted name (`dut.ram.mem`) — the only expression shape that
/// can defer into `deferred_hier` and therefore the only one whose eid it is meaningful
/// to record as a hierarchical memory argument?
///
/// Parens are peeled: `$readmemh(f, (dut.mem))` is the same reference as `dut.mem`, and
/// asking the question one node too high answered "no" for it (soundness NIT, §4.5.375).
/// A single segment is excluded because `expr_array_view` already resolved it above — a
/// local name never reaches here.
fn is_dotted_ident(e: &ast::Expr) -> bool {
    match &e.kind {
        ast::ExprKind::Ident(p) => p.segments.len() > 1,
        ast::ExprKind::Paren { inner } => is_dotted_ident(inner),
        _ => false,
    }
}

pub(crate) fn map_systask(dollar_name: &str) -> Option<ir::SysTaskId> {
    match dollar_name {
        "$display" | "$displayb" | "$displayo" | "$displayh" => Some(ir::SysTaskId::Display),
        "$write" | "$writeb" | "$writeo" | "$writeh" => Some(ir::SysTaskId::Write),
        "$monitor" | "$monitorb" | "$monitoro" | "$monitorh" => Some(ir::SysTaskId::Monitor),
        "$strobe" | "$strobeb" | "$strobeo" | "$strobeh" => Some(ir::SysTaskId::Strobe),
        "$finish" => Some(ir::SysTaskId::Finish),
        // SYS-INTRO잔여: `$exit` waits for program blocks then ends; with no
        // `program` constructs in vita it is exactly `$finish` (IR-0, no new id).
        "$exit" => Some(ir::SysTaskId::Finish),
        "$stop" => Some(ir::SysTaskId::Stop),
        "$dumpfile" => Some(ir::SysTaskId::DumpFile),
        "$dumpvars" => Some(ir::SysTaskId::DumpVars),
        "$dumpon" => Some(ir::SysTaskId::DumpOn),
        "$dumpoff" => Some(ir::SysTaskId::DumpOff),
        "$dumpall" => Some(ir::SysTaskId::DumpAll),
        "$dumpflush" => Some(ir::SysTaskId::DumpFlush),
        "$dumplimit" => Some(ir::SysTaskId::DumpLimit),
        // v7 file I/O ($fopen is a special form — it returns the fd).
        "$readmemb" => Some(ir::SysTaskId::ReadmemB),
        "$readmemh" => Some(ir::SysTaskId::ReadmemH),
        // v9: the write-side mirror of $readmem* (Medium-bundle rank 5).
        "$writememb" => Some(ir::SysTaskId::WritememB),
        "$writememh" => Some(ir::SysTaskId::WritememH),
        "$fclose" => Some(ir::SysTaskId::Fclose),
        // $swrite* — "$write to a string": same engine as $sformat (dest = args[0],
        // a leading string-literal is the format, every other arg renders $write-
        // style via `format_args_str`). The b/o/h variants set the default radix of
        // unformatted args through `radix_of_systask`. IEEE 1364-2005 §21.3.3.
        "$sformat" | "$swrite" | "$swriteb" | "$swriteo" | "$swriteh" => {
            Some(ir::SysTaskId::Sformat)
        }
        "$fdisplay" | "$fdisplayb" | "$fdisplayo" | "$fdisplayh" => Some(ir::SysTaskId::Fdisplay),
        "$fwrite" | "$fwriteb" | "$fwriteo" | "$fwriteh" => Some(ir::SysTaskId::Fwrite),
        // `$fmonitor`/`$fstrobe` are the FILE-directed twins of `$monitor`/`$strobe` —
        // identical postponed semantics, output routed to `args[0]`'s descriptor instead
        // of stdout. They reuse the FROZEN `Monitor`/`Strobe` ids rather than adding
        // variants (which would flip the SimIr schema hash and re-pin every golden); the
        // fd-ness rides the `file_directed_stmts` sidecar, keyed by StmtId.
        "$fmonitor" | "$fmonitorb" | "$fmonitoro" | "$fmonitorh" => Some(ir::SysTaskId::Monitor),
        "$fstrobe" | "$fstrobeb" | "$fstrobeo" | "$fstrobeh" => Some(ir::SysTaskId::Strobe),
        // v9 rank 6: monitor enable/disable + the $cast TASK form (`$cast(d, s);`
        // as a statement — the func form `ok = $cast(d, s)` is a direct-rhs
        // intercept, see `cast_special`).
        "$monitoron" => Some(ir::SysTaskId::MonitorOn),
        "$monitoroff" => Some(ir::SysTaskId::MonitorOff),
        "$cast" => Some(ir::SysTaskId::Cast),
        _ => None,
    }
}

impl Elaborator<'_> {
    /// Per-bit X/Z→0 coercion for a 2-state cast target (§6.11.3). Bitwise ops
    /// propagate X, but case-equality RESOLVES it: bit `i` becomes `(e[i] === 1'b1)`
    /// (1 iff known-1, else 0). Re-assembled MSB-first into a `tw`-bit value.
    pub(crate) fn coerce_two_state(&mut self, e: u32, tw: u32) -> u32 {
        let one = self.const_u32_expr(1, 1);
        let mut parts: Vec<u32> = Vec::with_capacity(tw as usize);
        for i in (0..tw).rev() {
            let off = self.const_u32_expr(i, 32);
            let wid = self.const_u32_expr(1, 32);
            let bit = self.push_expr(ir::Expr::Select {
                base: e,
                offset: off,
                width: wid,
                kind: ir::SelKind::Bit,
            });
            let known = self.push_expr(ir::Expr::Binary {
                op: ir::BinOp::CaseEq,
                lhs: bit,
                rhs: one,
            });
            parts.push(known);
        }
        self.push_expr(ir::Expr::Concat { parts })
    }

    /// Emit the write for a SYS-READ special form (`$fscanf`/`$sscanf`/`$fgets`/
    /// `$fread`). As an assignment rhs (`Some(lhs)`) the returned count is written
    /// to `lhs`. As a BARE statement (`None`) the count is DISCARDED — but the
    /// destination writes (the side-effect of EVALUATING the `SysFunc`) must still
    /// happen, so the SysFunc is evaluated via `emit_discarded_call` (a throwaway
    /// assign to a fresh net). Without this a bare `$sscanf(str,fmt,a);` silently
    /// never wrote `a` (iverilog writes it regardless of the return being used).
    pub(crate) fn emit_sysread_write(
        &mut self,
        b: &mut ProcessBuilder,
        lhs: Option<&ast::Lvalue>,
        rhs_id: u32,
    ) {
        match lhs {
            Some(lhs) => {
                let lv = self.lower_lvalue(lhs);
                self.check_lvalue_kind(&lv, true);
                let sid = self.push_stmt(ir::Stmt::BlockingAssign {
                    lhs: lv,
                    rhs: rhs_id,
                });
                b.push_stmt_id(sid);
            }
            None => self.emit_discarded_call(b, rhs_id),
        }
    }

    // ── $systask lowering (SysTaskId map + fmt/args split) ─────────
    /// `$display(...)` etc. → `ir::Stmt::SysTask` appended to `self.stmts`;
    /// returns its StmtId. Unknown `$task` → `ElabUnsupported`, `None` (skip).
    /// fmt/args split: for the print family the FIRST arg, IF it is a string
    /// literal, becomes `fmt`; the rest are value args. Non-print tasks
    /// ($finish/$dumpfile/...) carry `fmt: None`, every arg in `args`.
    pub(crate) fn lower_systask(&mut self, name: &ast::Ident, args: &[ast::Expr]) -> Option<u32> {
        // ⚠️ NOT a value fix — vita and iverilog agree here, byte for byte.
        // `$display(n == 1 ? "[PASS] …" : "[FAIL] …")` prints a large decimal number
        // in BOTH, because IEEE 1800 §5.9 makes a string literal a packed integral,
        // the ternary puts both arms in an integral context, and a single non-format
        // argument prints as decimal. The user's expectation is what is wrong.
        //
        // It is still worth saying: this exact shape is always a mistake (nobody wants
        // the number), it is the ordinary way to write a PASS/FAIL line, and it made a
        // whole test log unreadable. Narrow on purpose — ONE argument, a ternary, a
        // string LITERAL on both arms — so nothing else can trip it.
        if matches!(name.name.as_str(), "$display" | "$write") {
            if let [only] = args {
                if let ast::ExprKind::Ternary { then_e, else_e, .. } = &only.kind {
                    let lit = |e: &ast::Expr| {
                        matches!(
                            &e.kind,
                            ast::ExprKind::StrLit { .. }
                                | ast::ExprKind::Paren { .. } if Self::param_str_literal(e).is_some()
                        )
                    };
                    if lit(then_e) && lit(else_e) {
                        self.warn_code(
                            MsgCode::ElabStrTernaryNumeric,
                            &format!(
                                "`{}` was given ONE argument that is a ternary of string \
                             literals — IEEE 1800 §5.9 makes those packed integers, so \
                             this prints a decimal number, not text (use `if`/`else`, \
                             or `{}(\"%s\", cond ? \"a\" : \"b\")`)",
                                name.name, name.name
                            ),
                        );
                    }
                }
            }
        }
        // SVA-REST `$assertoff`/`$asserton`/`$assertkill` (IEEE 1800 §20.11): runtime
        // assertion control. Lowered to a no-op `Display` (no fmt/args) whose StmtId is
        // recorded in `assert_ctl`; the engine flips the global assertion-enable when it
        // reaches the stmt and suppresses gated fires (`assert_fire`) while disabled. A
        // hierarchical/`level` argument is accepted-and-ignored (global subset).
        if let Some(kind) = match name.name.as_str() {
            "$assertoff" => Some(0u8),
            "$asserton" => Some(1u8),
            "$assertkill" => Some(2u8),
            _ => None,
        } {
            // Only the GLOBAL no-argument form is supported. A `levels`/`scope_list`
            // argument (`$assertoff(1, top.cA)`, IEEE 1800 §20.12) would restrict the
            // control to named scopes — vita has no per-scope assertion grouping, so
            // accept-and-ignoring the scope would SILENTLY over-disable (suppress a
            // sibling scope's legitimate violation → false PASS). Loud-reject instead.
            if !args.is_empty() {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "`{}` with a levels/scope argument is unsupported (only the global \
                         no-argument form is supported; a scoped control would silently \
                         over-disable)",
                        name.name
                    ),
                );
                return None;
            }
            let sid = self.push_stmt(ir::Stmt::SysTask {
                which: ir::SysTaskId::Display,
                fmt: None,
                args: Vec::new(),
            });
            self.assert_ctl.insert(sid, kind);
            return Some(sid);
        }
        // §21.3.2 `$timeformat[(units, precision, suffix, min_width)]` — a no-op
        // `Display` stmt + a `timeformat_stmts` side entry (the assert_ctl /
        // severity pattern; the frozen SysTaskId gains no variant). Args stay
        // RUNTIME expressions — the engine evaluates them at execution time
        // (variable units/suffix are legal, iverilog-pinned). Arity is 0 or 4
        // exactly (iverilog: "$timeformat requires zero or four arguments").
        if name.name == "$timeformat" {
            if !(args.is_empty() || args.len() == 4) {
                self.error(
                    MsgCode::ElabUnsupported,
                    "$timeformat requires zero or four arguments (units, precision, \
                     suffix, min_field_width)",
                );
                return None;
            }
            // A `$timeformat` as a DEFERRED-assert action would be captured by the
            // §16.4 push_stmt hook (every SysTask under `cur_defer` lands in
            // `defer_acts`) and the engine's `try_defer` intercepts BEFORE the
            // timeformat check — the call would silently print its args at
            // maturation instead of updating the `%t` state. Loud-reject the
            // combination (soundness review Q1); use a plain statement instead.
            if self.cur_defer.is_some() {
                self.error(
                    MsgCode::ElabUnsupported,
                    "$timeformat as a deferred-assertion action is unsupported \
                     (it would be captured for maturation instead of updating the \
                     %t format state) — call it as a plain statement",
                );
                return None;
            }
            let arg_ids: Vec<u32> = args.iter().map(|a| self.lower_expr(a)).collect();
            let sid = self.push_stmt(ir::Stmt::SysTask {
                which: ir::SysTaskId::Display,
                fmt: None,
                args: arg_ids,
            });
            self.timeformat_stmts.insert(sid);
            return Some(sid);
        }
        // OBS-3: `$vita_stage("label", v0, v1, …)` — a vendor stage-trace task. Lowers
        // to a no-op `Display` (never prints) + a `stage_stmts` StmtId sidecar (the
        // $timeformat pattern; the frozen SysTaskId gains no variant). The engine
        // intercepts by StmtId and, when `+STAGE_TRACE` is set, appends a `stage.jsonl`
        // line `{v,t,kind:"stage",label,idx,vals[]}`; without the plusarg it is a pure
        // no-op. Args stay RUNTIME expressions. Requires ≥1 arg (the label). One-shot
        // `vita` only (velab loud-rejects a staged design with `$vita_stage`).
        if name.name == "$vita_stage" {
            if args.is_empty() {
                self.error(
                    MsgCode::ElabUnsupported,
                    "$vita_stage requires at least a label argument \
                     (`$vita_stage(\"label\"[, values…])`)",
                );
                return None;
            }
            if self.cur_defer.is_some() {
                self.error(
                    MsgCode::ElabUnsupported,
                    "$vita_stage as a deferred-assertion action is unsupported \
                     — call it as a plain statement",
                );
                return None;
            }
            let arg_ids: Vec<u32> = args.iter().map(|a| self.lower_expr(a)).collect();
            let sid = self.push_stmt(ir::Stmt::SysTask {
                which: ir::SysTaskId::Display,
                fmt: None,
                args: arg_ids,
            });
            self.stage_stmts.insert(sid);
            return Some(sid);
        }
        // P1-1: `$fatal`/`$error`/`$warning`/`$info` lower as `Display` stmts plus
        // an out-of-band SeverityTable entry (the frozen SysTaskId has no severity
        // variants; the engine intercepts by StmtId and routes to the diag stream).
        if let Some(sev) = map_severity(&name.name) {
            return Some(self.lower_severity_task(sev, args));
        }
        // §21.3.5 `$fflush[(fd|mcd)]` — flush a stdio buffer. vita holds open
        // files as raw UNBUFFERED `std::fs::File`s (each `$fwrite` `write_all`s
        // straight to the OS) and captures `$display`/STDOUT through a
        // deterministic sink, so there is NOTHING to flush: `$fflush` is a
        // provably-correct no-op, and a same-sim reopen-read already sees every
        // prior write. iverilog prints no diagnostic for it either, so accept-
        // and-drop SILENTLY (no Stmt, no warning) — matching iverilog's
        // observable behaviour — rather than the misleading "unsupported system
        // task skipped" the map_systask fallback would emit. (If vita ever adds
        // userspace file buffering, $fflush must become a real flush — see the
        // ROADMAP §3 `$fstrobe`/`$fmonitor` note, which shares the file path.)
        if name.name == "$fflush" {
            return None;
        }
        let which = match map_systask(&name.name) {
            Some(w) => w,
            None => {
                // M-D: unknown $task ($timeformat/$monitoron/$readmemh/...) is a
                // WARN + skip (no Stmt emitted), NOT an IR-killing error. The
                // testbench survives.
                self.warn(&format!(
                    "unsupported system task `{}` skipped (v2)",
                    name.name
                ));
                return None;
            }
        };
        // v9 rank 6: the $cast TASK form `$cast(dst, src);` must carry the SAME
        // loud guards as the func form (cast_special) — a non-plain destination
        // (memory element / select / concat) or wrong arity is E3009, NOT a silent
        // dropped no-op in the engine's cast_task (review H1).
        if matches!(which, ir::SysTaskId::Cast) {
            if args.len() != 2 {
                self.error(MsgCode::ElabUnsupported, "$cast takes (dest, source)");
                return None;
            }
            let dst_id = self.lower_expr(&args[0]);
            let Some(ir::Expr::Signal { net, word: None }) = self.exprs.get(dst_id as usize) else {
                self.error(
                    MsgCode::ElabUnsupported,
                    "$cast destination must be a plain integral variable (v9 subset)",
                );
                return None;
            };
            // ⭐ …and it is a WRITE. This guard is the one the `$sformat` block below
            // says it MIRRORS, and it was the only one of the pair that never asked the
            // read-only question — review measured `$cast(cb.s, 8'hAA)` moving a
            // clocking holding net at exit 0, where verilator says *"Cannot write to
            // input clockvar"*.
            let net = *net;
            if self.deny_readonly_write_at(net, dst_id, "$cast into") {
                return None;
            }
        }
        // $sformat / $swrite* write the rendered text into args[0], which must be a
        // whole register or SV string. The engine's Sformat handler writes ONLY a
        // `Signal{word:None}` dest and silently drops anything else (a part-select,
        // memory element, or concat) — iverilog loud-rejects those ("first argument
        // must be a register or SV string"), so match the oracle instead of the
        // silent no-op. (Mirrors the $cast dest guard above; the check is exactly the
        // engine's accepted shape, so no destination it CAN write is rejected.)
        if matches!(which, ir::SysTaskId::Sformat) {
            let mut dest_net = None;
            let ok = args.first().is_some_and(|a| {
                let d = self.lower_expr(a);
                match self.exprs.get(d as usize) {
                    Some(ir::Expr::Signal { net, word: None }) => {
                        dest_net = Some((*net, d));
                        true
                    }
                    _ => false,
                }
            });
            // ⭐ …and it is a WRITE, so it owes the read-only funnel every other write
            // position goes through. It did not go through it at all: neither a
            // `parameter` destination nor a clocking INPUT was refused here, though the
            // sibling `$fgets`/`$fread`/`$fscanf` destinations have called it for
            // exactly this since they were written. Measured: `$swrite(cb.s, "%d", 9)`
            // moved the clocking holding net at exit 0 where verilator says *"Cannot
            // write to input clockvar"*.
            if let Some((net, eid)) = dest_net {
                // ⚠️ `&'static str` here, because the deferred half stores it until
                // the resolve pass — the two `$sformat` spellings are the whole
                // variation, so a match beats keeping the formatted `String` alive.
                let how = if name.name == "$sformat" {
                    "$sformat into"
                } else {
                    "$swrite into"
                };
                if self.deny_readonly_write_at(net, eid, how) {
                    return None;
                }
            }
            if !ok {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "{}'s first argument must be a whole register or SV string",
                        name.name
                    ),
                );
                return None;
            }
        }
        let takes_fmt = matches!(
            which,
            ir::SysTaskId::Display
                | ir::SysTaskId::Write
                | ir::SysTaskId::Monitor
                | ir::SysTaskId::Strobe
        );
        // M-D: $dumpvars(level, scope...) passes a scope/module name, not a net.
        // Lowering a scope ident through lower_expr would resolve_net → fatal
        // unresolved-name. For the dump family, drop any non-net/non-const arg
        // with a warning instead of resolving it.
        let dump_family = matches!(
            which,
            ir::SysTaskId::DumpVars
                | ir::SysTaskId::DumpFile
                | ir::SysTaskId::DumpOn
                | ir::SysTaskId::DumpOff
                | ir::SysTaskId::DumpAll
        );
        let mut fmt_raw: Option<String> = None;
        // v7 file print family: args[0] is the DESCRIPTOR; the format (when a
        // string literal) is args[1]. Stmt args stay [fd, value-args…].
        // Keyed on `which` for the ids that are unambiguously file-directed, PLUS the
        // name for `$fmonitor`/`$fstrobe`, whose `which` is the shared `Monitor`/`Strobe`
        // id. Getting this wrong would treat the descriptor as a value argument and print
        // it — so the two places that decide fd-ness (this split and the sidecar record
        // below) both read `is_file_monitor_strobe`.
        let file_fmt = matches!(
            which,
            ir::SysTaskId::Fdisplay | ir::SysTaskId::Fwrite | ir::SysTaskId::Sformat
        ) || is_file_monitor_strobe(&name.name);
        let mut file_args_buf: Vec<ast::Expr> = Vec::new();
        let (fmt, value_args): (Option<u32>, &[ast::Expr]) = if file_fmt {
            match args.get(1) {
                Some(ast::Expr {
                    kind: ast::ExprKind::StrLit { raw },
                    span,
                }) => {
                    fmt_raw = Some(parse_str_literal_text(raw));
                    let cid = self.intern_str_literal(raw, *span);
                    let fmt_expr = self.push_expr(ir::Expr::Const { val: cid });
                    file_args_buf.push(args[0].clone());
                    file_args_buf.extend(args.iter().skip(2).cloned());
                    (Some(fmt_expr), file_args_buf.as_slice())
                }
                _ => (None, args),
            }
        } else if takes_fmt {
            match args.first() {
                Some(ast::Expr {
                    kind: ast::ExprKind::StrLit { raw },
                    span,
                }) => {
                    fmt_raw = Some(parse_str_literal_text(raw));
                    let cid = self.intern_str_literal(raw, *span);
                    let fmt_expr = self.push_expr(ir::Expr::Const { val: cid });
                    (Some(fmt_expr), &args[1..])
                }
                _ => (None, args),
            }
        } else {
            (None, args)
        };
        // r19/B3: `$readmem*`/`$writemem*` take `(file, mem, start, end)` — args 2
        // and 3 are ADDRESSES and must be integral. This lowering site handles every
        // system-task argument, so gating it wholesale would false-loud
        // `$display("%f", R)`; gate the two positions that are addresses instead. A
        // real param reached the engine here as an f64 BIT PATTERN read as an
        // address (`address 4607182418800017408 outside the load range`), which
        // silently loaded nothing and, on the write side, silently wrote no file.
        let addr_positions = matches!(
            which,
            ir::SysTaskId::ReadmemB
                | ir::SysTaskId::ReadmemH
                | ir::SysTaskId::WritememB
                | ir::SysTaskId::WritememH
        );
        // `%p` (IEEE §21.2.1.7) argument positions. `arg_conv_specs` walks the
        // DECODED template the way `render_template` will, so `conv[k]` is the
        // conversion that will render value-argument `k` — the mapping has to be
        // exact, because it is what says "this aggregate is an operand here, not a
        // value". `spec_shift` accounts for the file family, whose `value_args[0]`
        // is the descriptor / `$sformat` destination and is never rendered.
        let conv: Vec<char> = fmt_raw.as_deref().map(arg_conv_specs).unwrap_or_default();
        let spec_shift = usize::from(fmt.is_some() && file_fmt);
        let arg_ids: Vec<u32> = value_args
            .iter()
            .enumerate()
            .filter_map(|(argi, a)| {
                if addr_positions && argi >= 2 {
                    return Some(self.lower_index_expr(a));
                }
                let is_pattern = matches!(
                    argi.checked_sub(spec_shift).and_then(|k| conv.get(k)),
                    Some('p' | 'P')
                );
                if is_pattern {
                    return Some(self.lower_fmt_value_arg(a, true));
                }
                // `$dumpvars(level, scope)` — the level const and a scope/module
                // ident. v1 dumps ALL signals (a valid superset of any requested
                // depth/scope), so a scope ident is silently dropped here rather
                // than warned: scope/depth-SELECTIVE dumping is a refinement, but
                // the common `$dumpvars(0, top)` idiom must not spew a warning.
                if dump_family && !self.is_net_or_const_arg(a) {
                    // ⑤b: a scope/module arg encodes as a SYNTHETIC string
                    // const carrying two candidates `fq\x01raw` — the runtime
                    // filter tries the elaborate-scope-resolved FQ first, then
                    // the raw text as a root-absolute path. Non-ident args
                    // keep the historical silent drop.
                    if let ast::ExprKind::Ident(p) = &a.kind {
                        let joined = p
                            .segments
                            .iter()
                            .map(|s| s.name.as_str())
                            .collect::<Vec<_>>()
                            .join(".");
                        let enc =
                            format!("{}\u{0001}{joined}", scope_out(self.lex.show_miss(&joined)));
                        let cid =
                            self.intern_const(crate::literal::str_const_from_bytes(enc.as_bytes()));
                        Some(self.push_expr(ir::Expr::Const { val: cid }))
                    } else {
                        None
                    }
                } else {
                    // Item-⑤ status quo: a whole-array `$dumpvars(1, mem)` arg
                    // keeps its historical word-0 surface (doc-01 known v1
                    // simplification: v1 dumps ALL signals anyway) — the
                    // Phase-1.x ② whole-array loud check must not fire here.
                    // v7: $readmem's MEMORY argument is the same whole-array
                    // Signal shape (the engine writes elements via the funnel).
                    let readmem_family = matches!(
                        which,
                        ir::SysTaskId::ReadmemB
                            | ir::SysTaskId::ReadmemH
                            | ir::SysTaskId::WritememB
                            | ir::SysTaskId::WritememH
                    );
                    if dump_family || readmem_family {
                        // …and the OTHER read-only target this position can reach.
                        // Asked from the PATH and BEFORE the array view, because a
                        // clocking input of an unpacked array has no holding net (ENG-1b:
                        // `deny_refused_clocking_input_arg`) and never reaches the arm
                        // below — see `deny_clocking_input_arg`.
                        //
                        // ⚠️ `argi == 1` is load-bearing and was missing: §21.4's shape is
                        // `(file, mem, start, end)`, this closure runs for EVERY argument,
                        // and `addr_positions` only short-circuits argi ≥ 2 — so without
                        // the position test the guard also fired on argument 0, the FILE
                        // NAME, which is a pure READ. `$readmemh(cb.fn, mem)` is a legal
                        // design that vita ran correctly and this refused. Two review
                        // lenses found it independently.
                        if argi == 1
                            && matches!(which, ir::SysTaskId::ReadmemB | ir::SysTaskId::ReadmemH)
                        {
                            if self.deny_refused_clocking_input_arg(a, "$readmem into") {
                                return Some(self.placeholder_expr());
                            }
                            self.deny_clocking_input_arg(a, "$readmem into");
                            // §5.2 row 27: an associative array is loaded one entry
                            // per address (`readmem_assoc_target`).
                            if let Some(eid) = self.readmem_assoc_target(a) {
                                self.note_sys_dest(eid); // ENG-2 R3
                                return Some(eid);
                            }
                        }
                        if let Some((net, lead)) = self.expr_array_view(a) {
                            if lead.is_empty() {
                                // A2a: $readmemb/h WRITE the memory — a desugared
                                // array-parameter target is loud ($writemem/$dump
                                // only READ, so they pass).
                                let eid = self.push_expr(ir::Expr::Signal { net, word: None });
                                if matches!(
                                    which,
                                    ir::SysTaskId::ReadmemB | ir::SysTaskId::ReadmemH
                                ) {
                                    self.deny_readonly_write(net, "$readmem into");
                                    self.note_sys_dest(eid); // ENG-2 R3
                                }
                                return Some(eid);
                            }
                        }
                        // §3 ④: the same argument named HIERARCHICALLY (`dut.ram.mem`).
                        // `expr_array_view` resolves dotted paths, but a cross-instance
                        // name has no net yet — the child's nets are created in pass 8,
                        // after this pass-7 lowering — so it declines and `lower_expr`
                        // emits the deferred placeholder. That placeholder is ALREADY
                        // `Signal { net: POISON_NET, word: None }`, the exact shape the
                        // local arm above builds by hand, so nothing needs building here:
                        // only the whole-array arm of the read guard has to know that in
                        // THIS position an array is the operand, not a value.
                        // Scoped to the MEMORY position (§21.4 `(file, mem, start, end)`)
                        // and to the readmem family: `$dumpvars` keeps its historical
                        // word-0 surface, which is a different question with a different
                        // answer, and args ≥ 2 are addresses handled above.
                        //
                        // ⭐ The lowering below is the SAME `lower_expr` this arm would
                        // have fallen through to — deliberately, so that the whole
                        // behavioural change of this feature is "which eids the read guard
                        // skips", and a packed / non-array target is unaffected because
                        // the arm the note exempts never fires on one.
                        if readmem_family && argi == 1 && is_dotted_ident(a) {
                            let eid = self.lower_expr(a);
                            let writes =
                                matches!(which, ir::SysTaskId::ReadmemB | ir::SysTaskId::ReadmemH);
                            self.hier_mem_args.insert(eid, writes);
                            if writes {
                                self.note_sys_dest(eid); // ENG-2 R3 (patched in place)
                            }
                            return Some(eid);
                        }
                    }
                    Some(self.lower_expr(a))
                }
            })
            .collect();
        // STROBEAUTO (IEEE 1800-2017 13.3.2): one error for each argument that reads an
        // automatic slot of the running routine's frame.
        if self.deny_deferred_print_of_automatic(&name.name, value_args, &arg_ids) {
            return None;
        }
        // §4.1a STATIC gate: a `%b/%h/%o/%x` conversion specifier paired with a
        // real-typed argument is illegal (real has no radix form; use $realtobits).
        if let Some(fmt_str) = &fmt_raw {
            self.check_format_real_radix(fmt_str, &arg_ids);
        }
        self.check_format_unformatted_args(&conv, value_args, &arg_ids, spec_shift);
        // ENG-2 R3: `$cast` (task form) and `$sformat` / `$swrite*` lowered their
        // destination once for the checks above and again here — the IR holds this one.
        if matches!(which, ir::SysTaskId::Cast | ir::SysTaskId::Sformat) {
            if let Some(&d) = arg_ids.first() {
                self.note_sys_dest(d);
            }
        }
        let sid = self.push_stmt(ir::Stmt::SysTask {
            which,
            fmt,
            args: arg_ids,
        });
        // P1-5: the b/o/h print variants change the DEFAULT radix of unformatted
        // args — record it out-of-band (frozen SysTaskId has no radix variants).
        if let Some(r) = radix_of_systask(&name.name) {
            self.radixes.insert(sid, r);
        }
        // Family D (r17): a GENUINE `$display`/`$write` print (every special Display —
        // severity/timeformat/stage/assert-ctl — returned early above, so reaching here
        // with a Display/Write `which` is a real print). Record it so
        // `classify_frame_body` admits it in a subset function/task body and the `&self`
        // executors render it.
        if matches!(which, ir::SysTaskId::Display | ir::SysTaskId::Write) {
            self.frame_print_stmts.insert(sid);
        }
        // `$fmonitor`/`$fstrobe`: mark this call site file-directed so the engine reads
        // `args[0]` as a descriptor and routes the postponed render through `file_write`.
        if is_file_monitor_strobe(&name.name) {
            self.file_directed_stmts.insert(sid);
        }
        Some(sid)
    }

    /// STROBEAUTO, IEEE 1800-2017 13.3.2 (ieee1800-2017.txt:14424-14430): a variable of an
    /// automatic routine is deallocated when the call ends, so it "shall not be traced with
    /// system tasks such as $monitor and $dumpvars". A `$strobe` / `$monitor` family call
    /// ([`is_deferred_print_task`]) reads its arguments at the end of the time step, when no
    /// call runs -- a scalar panicked in the engine, an array printed `x`, and another
    /// task's `$finish` in the same step made it print THAT task's variable.
    ///
    /// An argument (`value_args[i]`, lowered to `arg_ids[i]`) is refused when it READS, in
    /// any position (value, index, select bound, call argument -- `collect_expr_reads_calls`),
    /// a slot of the running frame whose lifetime is automatic: `is_automatic`, or the
    /// slot's `auto_override` bit (`FuncMeta`). A static slot, a module variable and an
    /// `automatic` local of an initial block (no frame) stay. One error per argument, at the
    /// argument ; the file family's descriptor and a format held in a variable are
    /// arguments like the rest. Answers whether it reported.
    fn deny_deferred_print_of_automatic(
        &mut self,
        task: &str,
        value_args: &[ast::Expr],
        arg_ids: &[u32],
    ) -> bool {
        if !is_deferred_print_task(task) {
            return false;
        }
        let Some(fid) = self.running_frame() else {
            return false;
        };
        debug_assert_eq!(value_args.len(), arg_ids.len());
        let mut refused = false;
        for (a, &eid) in value_args.iter().zip(arg_ids) {
            if eid as usize >= self.exprs.len() {
                continue;
            }
            let mut reads = std::collections::BTreeSet::new();
            let mut calls = Vec::new();
            self.collect_expr_reads_calls(eid, &mut reads, &mut calls);
            let Some(&net) = reads.iter().find(|&&n| self.automatic_slot(fid, n)) else {
                continue;
            };
            let (var, what) = self.frame_variable_text(fid, net, a);
            self.error_at(
                MsgCode::ElabUnsupported,
                a.span,
                &format!(
                    "`{task}` of `{var}`, a variable of an automatic {what}: the variable ends \
                     with the call, but `{task}` prints at the end of the time step, when no \
                     call runs (IEEE 1800-2017 13.3.2: a variable of an automatic task shall not \
                     be traced with `$monitor`). Print it with `$display`, or copy it into a \
                     module variable and print that"
                ),
            );
            refused = true;
        }
        refused
    }

    /// FORCEDYN, IEEE 1800-2017 13.3.2 (ieee1800-2017.txt:14424-14430): a variable of an
    /// automatic routine "shall not be referenced by procedural continuous assignments or
    /// procedural force statements". The right side is evaluated again later, the routine
    /// may wait then, and a waiting routine's dynamic arrays are not in the heap, so the
    /// array read empty, in silence. It is evaluated again in two places only: when
    /// something it reads changes (`reeval_active_forces`), and when a `force` on the target
    /// is released, which starts a waiting `assign` again (`k_release`, sched and native);
    /// the second never starts a `force` again.
    ///
    /// Refused, at the right side `rhs` (lowered to `rhs_id`): a read, in any position, of an
    /// automatic slot of the running frame that is a dynamic array. For an `assign` always ;
    /// for a `force` beside a read of a net outside the frame, a function call, or one of
    /// the six system functions the engine evaluates again at every change
    /// (`walk_force_reads`, sim-engine `state/changes.rs`: `$time`, `$stime`, `$realtime`,
    /// `$random`, `$urandom`, `$urandom_range`). A `force` whose right side reads the frame
    /// alone is never evaluated again and stays ; so do the frame's scalars. Answers whether
    /// it reported.
    pub(crate) fn deny_force_of_automatic_array(
        &mut self,
        stmt: &str,
        rhs: &ast::Expr,
        rhs_id: u32,
    ) -> bool {
        let Some(fid) = self.running_frame() else {
            return false;
        };
        let mut reads = std::collections::BTreeSet::new();
        let mut calls = Vec::new();
        self.collect_expr_reads_calls(rhs_id, &mut reads, &mut calls);
        let Some(&net) = reads.iter().find(|&&n| {
            self.automatic_slot(fid, n) && self.nets[n as usize].kind == ir::NetKind::DynArray
        }) else {
            return false;
        };
        if stmt == "force"
            && calls.is_empty()
            && reads.iter().all(|&n| self.frame_slot(fid, n).is_some())
            && !self.reads_volatile_sysfunc(rhs_id)
        {
            return false;
        }
        let (var, what) = self.frame_variable_text(fid, net, rhs);
        self.error_at(
            MsgCode::ElabUnsupported,
            rhs.span,
            &format!(
                "`{stmt}` reads `{var}`, a dynamic array of an automatic {what}: the right side \
                 is evaluated again later, when something else it reads changes or a `force` on \
                 the target is released, and the array is not there while the {what} waits or \
                 after it ends (IEEE 1800-2017 13.3.2: a \
                 variable of an automatic task shall not be referenced by a procedural \
                 continuous assignment or a `force`). Copy what is needed into a module \
                 variable first and read that"
            ),
        );
        true
    }

    /// Does the lowered expression `eid` hold one of the six system functions a force is
    /// evaluated again for (the engine's `matches!` in `walk_force_reads`)?
    fn reads_volatile_sysfunc(&self, eid: u32) -> bool {
        use ir::Expr as E;
        let any = |ids: &[u32]| ids.iter().any(|&e| self.reads_volatile_sysfunc(e));
        match &self.exprs[eid as usize] {
            E::SysFunc { which, args } => {
                use sim_ir::SysFuncId as F;
                matches!(
                    which,
                    F::Time | F::Realtime | F::Stime | F::Random | F::Urandom | F::UrandomRange
                ) || any(args)
            }
            E::Signal { word, .. } => word.is_some_and(|w| any(&[w])),
            E::Select {
                base,
                offset,
                width,
                ..
            } => any(&[*base, *offset, *width]),
            E::Concat { parts } => any(parts),
            E::Replicate { count, value } => any(&[*count, *value]),
            E::Unary { operand, .. } => any(&[*operand]),
            E::Binary { lhs, rhs, .. } => any(&[*lhs, *rhs]),
            E::Ternary {
                cond,
                then_e,
                else_e,
            } => any(&[*cond, *then_e, *else_e]),
            E::Call { args, .. } => any(args),
            E::Const { .. } | E::ArrayItem { .. } => false,
        }
    }

    /// The routine whose frame the lowering is in. A routine with no slot shares its
    /// `base_net` with the next one (`locals_len` 0): the frame owning slots is the widest of
    /// those that start here.
    fn running_frame(&self) -> Option<usize> {
        let owner = self.cur_frame_owner?;
        (self.func_metas.iter().enumerate())
            .filter(|(_, m)| m.base_net == owner)
            .max_by_key(|(_, m)| m.locals_len)
            .map(|(i, _)| i)
    }

    /// The slot of net `n` in the frame of routine `fid`.
    fn frame_slot(&self, fid: usize, n: u32) -> Option<u32> {
        let m = &self.func_metas[fid];
        n.checked_sub(m.base_net).filter(|&s| s < m.locals_len)
    }

    /// Is net `n` a slot of routine `fid`'s frame whose lifetime is automatic?
    fn automatic_slot(&self, fid: usize, n: u32) -> bool {
        let m = &self.func_metas[fid];
        self.frame_slot(fid, n)
            .is_some_and(|s| m.is_automatic || (s < 64 && (m.auto_override >> s) & 1 == 1))
    }

    /// For a message: the name of the slot `net` (the first identifier of `e` that names it)
    /// and what routine `fid` is.
    fn frame_variable_text(&self, fid: usize, net: u32, e: &ast::Expr) -> (String, &'static str) {
        let mut ids = Vec::new();
        Self::arg_idents(e, &mut ids);
        let var = ids
            .iter()
            .find(|seg| self.lookup_net_scoped(&crate::lexscope::Use::of(seg)) == Some(net))
            .map_or("?", |seg| seg.name.as_str())
            .to_string();
        let what = if self.funcs[fid].is_task {
            "task"
        } else {
            "function"
        };
        (var, what)
    }

    /// The first identifier of each name in `e` (`a` of `a.size()` too), in source order.
    fn arg_idents<'e>(e: &'e ast::Expr, out: &mut Vec<&'e ast::Ident>) {
        if let ast::ExprKind::Ident(p) | ast::ExprKind::Call { name: p, .. } = &e.kind {
            out.extend(p.segments.first());
        }
        e.for_each_child(|_, c| Self::arg_idents(c, out));
    }

    /// IEEE 1800-2017 §21.2.1.2 (ieee1800-2017.txt:28651-28654): `%u` / `%z`, like every
    /// integer format, take an integral argument, and a `real`, a `string` or a class
    /// handle is none — there is no 2- or 4-value binary representation to write.
    /// Refused under a literal format, at the argument `conv[k]` lands on: `conv` is
    /// [`arg_conv_specs`], the renderer's own walk, and `shift` skips the file
    /// family's descriptor or `$sformat`'s destination (or `$sformatf`'s format);
    /// `ast_args[i]` is the source of `arg_ids[i]`. A format read at run time has no
    /// literal to check; the renderer consumes the argument and writes nothing there, as
    /// for every `%u` / `%z` (`render.rs`, the `%u` arm; the encoder is §5.2 P-PCTU).
    pub(crate) fn check_format_unformatted_args(
        &mut self,
        conv: &[char],
        ast_args: &[ast::Expr],
        arg_ids: &[u32],
        shift: usize,
    ) {
        for (k, &c) in conv.iter().enumerate() {
            if !matches!(c, 'u' | 'U' | 'z' | 'Z') {
                continue;
            }
            let Some(&e) = arg_ids.get(k + shift) else {
                continue;
            };
            let what = if self.value_shape(e).real.pre(PreTag::Q088) {
                "real"
            } else if self.ir_expr_is_string(e) {
                "string"
            } else if ast_args
                .get(k + shift)
                .is_some_and(|a| self.ast_handle_kind(a) == crate::classes::HKind::Handle)
            {
                "class handle"
            } else if let Some((callee, returns_string)) = ast_args
                .get(k + shift)
                .and_then(|a| self.unformatted_call_proxy(a))
            {
                if returns_string {
                    "string"
                } else {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "`%{c}` of a call to `{callee}`, declared without a return range: vita \
                             records a class-typed return like a one-bit one and cannot tell them \
                             apart (IEEE 1800-2017 §21.2.1.2: an integral argument only)"
                        ),
                    );
                    continue;
                }
            } else {
                continue;
            };
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "`%{c}` is not defined on a {what} argument (IEEE 1800-2017 §21.2.1.2: an integral argument only)"
                ),
            );
        }
    }

    /// P-PCTU r2: `(callee, returns_string)` when `a` is a call — a function, a method
    /// through a handle, or a method of the enclosing class — whose declared return is
    /// `string` (K3: not integral, and the lowered call is not typed string) or has the
    /// implicit one-bit shape (the C4 proxy: no range, `ParamType::Implicit`, not
    /// 2-state). A class-typed return is recorded in exactly that shape (hdl-parser
    /// `functask.rs` `parse_function_def`, the typedef arm: a class has no range), so
    /// the shape is a superset of "returns a class handle".
    fn unformatted_call_proxy(&self, a: &ast::Expr) -> Option<(String, bool)> {
        let mut e = a;
        while let ast::ExprKind::Paren { inner } = &e.kind {
            e = inner;
        }
        let ast::ExprKind::Call { name, .. } = &e.kind else {
            return None;
        };
        let segs = &name.segments;
        let shape = |f: &ast::FunctionDef| {
            if f.ret_string {
                Some(true)
            } else {
                (f.dtype.range.is_none()
                    && matches!(f.ret_type, ast::ParamType::Implicit)
                    && !f.ret_two_state)
                    .then_some(false)
            }
        };
        let hit = if segs.len() == 1 {
            if let Some(f) = self.lookup_func(&segs[0].name) {
                shape(f)
            } else if let Some((_, cls)) = &self.cur_this {
                let (_, m) = self.class_find_method(cls, &segs[0].name)?;
                shape(m.func.as_ref()?)
            } else {
                return None;
            }
        } else {
            let (_, cls, meth) = self.resolve_class_member(name)?;
            let (_, m) = self.class_find_method(&cls, &meth)?;
            shape(m.func.as_ref()?)
        };
        let returns_string = hit?;
        Some((
            segs.iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
                .join("."),
            returns_string,
        ))
    }

    /// P1-1: lower `$fatal([finish_number][, fmt, args…])` / `$error`/`$warning`/
    /// `$info([fmt, args…])` to a `SysTaskId::Display` stmt + a [`SeverityTable`]
    /// entry keyed by its StmtId. `$fatal`'s leading INTEGER LITERAL is the IEEE
    /// finish_number — consumed and ignored (like `$finish(n)`), never printed.
    /// The fmt/args split mirrors the print family (first string literal = fmt).
    pub(crate) fn lower_severity_task(&mut self, sev: SeverityKind, args: &[ast::Expr]) -> u32 {
        let args: &[ast::Expr] = if sev == SeverityKind::Fatal
            && matches!(
                args.first().map(|e| &e.kind),
                Some(ast::ExprKind::IntLit { .. })
            ) {
            &args[1..]
        } else {
            args
        };
        let mut fmt_raw: Option<String> = None;
        let (fmt, value_args): (Option<u32>, &[ast::Expr]) = match args.first() {
            Some(ast::Expr {
                kind: ast::ExprKind::StrLit { raw },
                span,
            }) => {
                fmt_raw = Some(parse_str_literal_text(raw));
                let cid = self.intern_str_literal(raw, *span);
                let fmt_expr = self.push_expr(ir::Expr::Const { val: cid });
                (Some(fmt_expr), &args[1..])
            }
            _ => (None, args),
        };
        // Same `%p` aggregate surface as the print family — `$error("%p", q)` is
        // the same question as `$display("%p", q)`, and the severity tasks reach
        // the identical `render_template`.
        let conv: Vec<char> = fmt_raw.as_deref().map(arg_conv_specs).unwrap_or_default();
        let arg_ids: Vec<u32> = value_args
            .iter()
            .enumerate()
            .map(|(k, a)| self.lower_fmt_value_arg(a, matches!(conv.get(k), Some('p' | 'P'))))
            .collect();
        if let Some(fmt_str) = &fmt_raw {
            self.check_format_real_radix(fmt_str, &arg_ids);
        }
        self.check_format_unformatted_args(&conv, value_args, &arg_ids, 0);
        let sid = self.push_stmt(ir::Stmt::SysTask {
            which: ir::SysTaskId::Display,
            fmt,
            args: arg_ids,
        });
        self.severities.insert(sid, sev);
        // #10: resolve THIS statement's span NOW (the engine never can — the IR
        // is span-free) so the runtime report says file:line:col + instance.
        // Entry ⟺ resolver installed: the no-resolver paths stay byte-identical.
        self.record_stmt_loc(sid);
        // SVA-REST: a fire `$error` lowered while a checker body is being synthesized
        // is an ASSERTION fire — record its StmtId so `$assertoff`/`$assertkill` can
        // suppress it at runtime.
        if self.in_assert_synth {
            self.assert_fire.insert(sid);
        }
        sid
    }
}
