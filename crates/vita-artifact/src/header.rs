//! velab artifact header (doc-14 §1) — written/decoded independently of the body.
use serde::{Deserialize, Serialize};

use crate::gate::ArtifactError;

/// 8-byte magic prefix (doc-14 §1 "VELAB\0", padded to 8).
pub const MAGIC_VELAB: [u8; 8] = *b"VELAB\0\0\0";

/// 8-byte magic prefix for the compiled `.vu` artifact (parse output).
/// Distinct from `MAGIC_VELAB` so a `.vu` fed to `vrun` fails the FORMAT gate,
/// not the schema gate.
pub const MAGIC_VU: [u8; 8] = *b"VU\0\0\0\0\0\0";

/// Container format version. Bumped whenever the header layout changes.
pub const CURRENT_FORMAT_VERSION: u32 = 41;
// v41 (2026-12-26): `StagedExtraSidecars` gains `list_kinds` and `order_notes`, what the order of
// the bodies that one event wakes asks (`sim-engine` `sched::wake_order`) and the IR does not show.
// `list_kinds` tells an `always @*` from an explicit list, an `event` from a variable, and a UDP,
// the checker of an assertion and the sampler of a covergroup from an `always`; `order_notes` says
// whether every delay is visibly above zero, whether a `$monitor` stands in the source and whether
// something waits for a clocking block. A v40 `.velab` has neither: this engine would run its bodies
// in the order of the text, and a staged run would print other lines than a direct one.
// SimIr schema hash / canonical / RON goldens untouched, so this bump invalidates old
// `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the header gate) and re-pins the `obs.rs`
// format_version field, `inline_bind_real_call.rs`'s and `implicit_read_set.rs`'s version pins and
// `staged_extra_sidecars_wire_shape`.

// Format version history (add new entries here; never replace old entries):
// v40 (2026-12-24): `StagedExtraSidecars` gains `stmt_units` and `expr_units` — the time unit a
// routine body counts in where it is not its caller's (IEEE 1800-2017 §3.14.2.3): without them a
// STAGED vrun would scale a called routine's `#`, and its `%t`, by the calling process's unit — and
// `$time` / `$stime` / `$realtime` may hold one constant operand, that unit's multiplier, which a
// v39 engine ignores. The `.vu` timescale map gains the packages and interfaces: velab would read a
// v39 `.vu` as a design in which they have no unit and count them in their user's. Artifact
// wire-shape and value-meaning change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON
// goldens untouched), so this bump invalidates old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the
// header gate) and re-pins the `obs.rs` format_version field and `staged_extra_sidecars_wire_shape`.
// v39 (2026-12-16): a stored `Ident.name` of an escaped identifier whose body is a simple
// identifier and no Table B.1 keyword loses its `\` (IEEE 1800-2017 5.6.1: `\w ` IS `w` ;
// `hdl_lexer::lex` reads it as that identifier, Q-NETBIND U2). No shape change: the meaning of a
// stored value moved — the v27 class, CONTRIBUTING kind 3. A v38 `.vu` / `.velab` / worklib built
// from such a source would keep `\w` apart from `w` ; it meets the header gate instead (loud
// E-ART-FORMAT-MISMATCH, exit 2). hdl-ast / SimIr schema hashes, canonical / RON goldens
// untouched ; re-pins the `obs.rs` format_version field, `inline_bind_real_call.rs`'s and
// `implicit_read_set.rs`'s version pins.
// v38 (2026-10-23): the implicit read set of `always_comb` / `always_latch` / a static deferred
// assertion / `always @*` / an in-body `@(*)` is decided by IEEE 1800-2017 §9.2.2.2.1 / §9.4.2.2
// at variable granularity (ENG-2, `elaborate/src/read_set.rs`): a called void function adds its
// body, a task only its arguments, an assertion action nothing, an `@*` no inlined body and no
// compound-assignment lvalue copy, and an `always_comb` read covered by the block's own
// constant-prefix writes is dropped. The `.velab` carries the old sets as process edges and `Wait`
// nets with no SimIr shape change, so a v37 `.velab` meets the header gate (loud
// E-ART-FORMAT-MISMATCH, exit 2) instead of running with them — the v27 class. The `.vu` is
// already stale on the hdl-ast schema hash (`Stmt::If.assertion`, `DeferredAssert.directive`,
// `TaskDef.is_void_fn`). SimIr schema hash / canonical / RON goldens untouched; re-pins the
// `obs.rs` format_version field and `inline_bind_real_call.rs`'s version pin.
// v37 (2026-10-16): +SysFuncId::ReadmemAssocTarget — the memory argument of a
// `$readmemb`/`$readmemh` naming a WHOLE associative array lowers to `SysFunc {
// ReadmemAssocTarget, [Signal { net, word: None }, Const k] }`, `k` carrying the key type
// (§4.5.617, §5.2 row 27). The engine loads an associative array only from that shape, so an
// element select (`$readmemh(f, mem[5])`, `Signal { net, word: Some(_) }`) keeps the fixed-memory
// loader's "not a memory" warning (round-1 review: the earlier spelling put the key type in the
// `word` slot, the very shape a constant-index element select lowers to, and loaded the whole file
// through `mem[5]`). FROZEN-ROOT change (SysFuncId in SimIr) -> SimIr schema hash / canonical /
// RON goldens re-pinned; old `.velab`/`.vu` are invalid (loud E-ART-FORMAT-MISMATCH at the header
// gate) and the `obs.rs` format_version field is re-pinned.
// v36 (2026-10-08): a part-select width, an indexed part-select width and a replication count
// (`Expr::Select.width`, `Expr::Replicate.count`, `LvalChunk.width`) are DECIDED by elaborate
// (§4.5.601): each edge the engine reads is its IEEE value (a `Const`, or a tree the engine's
// shallow fold reads as that value), a kept negative-literal split, or refused. No elaborator
// before v36 decided an edge, so a v35 artifact may carry a tree the fold clamps, saturates or
// cannot reduce (read as one bit, zero repetitions or the whole net); it meets the header gate
// (loud E-ART-FORMAT-MISMATCH, exit 2) instead of running. The v27 class — a value whose meaning
// changed — with no SimIr shape change: the SimIr schema hash / canonical / RON goldens are
// untouched. Re-pins the `obs.rs` format_version field.
// v35 (2026-10-03): `SensKind::Comb` now means `always_comb` and `Latch` `always_latch`: the
// processes whose IEEE §9.2.2.2 implicit time-zero pass the engine holds until the time-0 Active
// region has drained (armed at seeding, the settle-woken ones one per batch after the first batch,
// the implicit passes one per batch at the first `#0` promotion, each a trigger dropped for a
// process not idle at its top — §4.5.584). A self-timed or inert `always` (no header), which
// elaborate used to tag `Comb` too, is now `Initial`, and a combinational UDP table, which the
// parser used to lower to `always_comb` (so a `.vu` carries it as such), is now `initial` +
// `always @(inputs)`. No SimIr shape change: the SimIr schema hash / canonical / RON goldens are
// untouched. The bump is the v27 class — a value whose meaning changed — so a v34 artifact meets
// the header gate (loud E-ART-FORMAT-MISMATCH, exit 2) instead of running: its `Comb` may be a
// self-timed `always` (every testbench clock), which this engine would start at the first `#0`
// promotion instead of in the first batch. Re-pins the `obs.rs` format_version field.
// v34 (2026-09-24): +SysFuncId::RealToInt and +SysFuncId::TwoState — single-mention store
// conversions for the INLINE function lane, which substitutes an actual's ExprId for the formal's
// name and lowers `lhs = rhs;` to a pure ExprId, so no net store applies the assignment rules.
// `RealToInt` is the real->integral assignment conversion (IEEE §6.12.2, round half away from zero
// into a 128-bit signed integer, the engine's `real_to_int_round`, exact for |x| < 2^127); the
// IR-0 composition `int'(r)` uses names its operand 2-5 times, so a real actual or rhs containing
// a user call or `$random` could not be converted with it (ROADMAP §2 F8: `pb(rf(0))` into a
// 16-bit net was `012d`, both oracles `002d`; F11: `f = r + x` into [7:0] was `0100`, both oracles
// `0000`). `TwoState` is the §6.11.1 2-state store (x/z -> 0, width and sign kept) for a
// body-local declared `bit`/`int`/`byte`/... (ROADMAP §2 F9: `bit [7:0] b; b = x;` with
// x=8'bx0000111 read back `X7`, both oracles `07`). FROZEN-ROOT change (SysFuncId in SimIr) ->
// SimIr schema hash / canonical / RON goldens re-pinned; old `.velab`/`.vu` are invalid (loud
// E-ART-FORMAT-MISMATCH at the header gate) and the `obs.rs` format_version field is re-pinned.
// v33 (2026-09-20): +SysFuncId::StrCast — the `string'(e)` static cast (IEEE §6.16 / §6.24.1) as a
// VALUE: the operand's packed bytes MSB-first with every unknown bit read as 0 and every 0x00 byte
// dropped, delivered string-domain (dynamic width 8xlen, like Sformatf/StrSubstr). It needs its
// own id because `%s` is a DIFFERENT rule that all three tools agree on (`$display("%s",
// 24'h610062)` prints `a b`, the NUL as a space) while `string'(24'h610062)` is "ab"/len 2 on
// iverilog 13 AND verilator 5.052 — so it cannot be spelled as an Sformatf, and no composition of
// existing nodes expresses a data-dependent output length. FROZEN-ROOT change (SysFuncId in SimIr)
// -> SimIr schema hash / canonical / RON goldens re-pinned; old `.velab`/`.vu` are invalid (loud
// E-ART-FORMAT-MISMATCH at the header gate) and the `obs.rs` format_version field is re-pinned.
// Same slice fixed the PRE-EXISTING 2-oracle silent-wrong in the IMPLICIT half of the same funnel
// (`string s = 24'h610062;` was "a\0b"/3, both oracles "ab"/2) — engine-only, no wire change.
// v32 (2026-09-17): `StagedExtraSidecars` gains `ca_delay_exprs` — a structural delay whose value
// is NOT an elaboration constant (`int dv = 5; assign #(dv) y = a;`, `wire #(dv) w = a;`, `buf
// #(dv) g(y,a);`) as `(rise_eid, fall_eid, toff_eid, time_mult, prec_mult)`, so the engine can
// evaluate it at the SCHEDULING point. `fold_ca_delay` answered `None` for such a delay and the
// caller consumed `None` as a silent no-delay: both oracles raise `y` at 6 for `dv = 5` with `a`
// rising at 1, vita raised it at 1, at exit 0 (ROADMAP §2 "Delays / events", the runtime axis).
// Same class as v20/v30/v31 (the STAGED-DROP hazard: without the trailer a STAGED vrun would fire
// the assign with no delay while the one-shot run delays it). Artifact wire-shape change; sim-ir
// UNCHANGED (SimIr schema hash / canonical / RON goldens untouched), so this bump only invalidates
// old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the header gate) and re-pins the `obs.rs`
// format_version field and the cli-local `staged_extra_sidecars_wire_shape` fixture.
// v31 (2026-09-06): `StagedExtraSidecars` gains `proc_inst_scopes` (ProcId → the process's
// INSTANCE path, generate scopes stripped) — the `%m` / diagnostic-context prefix of a class
// method called from a generate-block process or through a frame (IEEE §21.2.1; iverilog
// `top.u2.C.show` from a process in `top.u2.gi`; vita printed the calling scope `top.u2.gi.C.show`
// — ROADMAP §2 🆕 N). Same class as v20/v30 (the STAGED-DROP hazard: without the trailer a STAGED
// vrun would print the calling scope where the one-shot run prints the instance). Artifact
// wire-shape change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens untouched), so
// this bump only invalidates old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the header gate)
// and re-pins the `obs.rs` format_version field and the cli-local
// `staged_extra_sidecars_wire_shape` fixture.
// v30 (2026-09-06): `StagedExtraSidecars` gains `stmt_scopes` (StmtId → named-block label chain)
// and `expr_scopes` (the `$sformatf` ExprId twin) — the `%m` scope suffix for a system task
// lowered inside `begin : blk … end` / a statement label `L: …` (IEEE §21.2.1; both oracles print
// `top.blk.inner`, vita printed the instance path only — ROADMAP §2 🆕 N). Same class as v20
// (`func_names`, the frame-body `%m` names): without the trailer a STAGED vrun would silently
// print the instance path where the one-shot run prints the chain (the STAGED-DROP hazard class).
// Artifact wire-shape change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens
// untouched), so this bump only invalidates old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the
// header gate) and re-pins the `obs.rs` format_version field.
// v29 (2026-08-19; field renamed `severity_locs` -> `stmt_locs` by V33-8 2026-08-26 — postcard
// encodes struct fields POSITIONALLY, so the rename and the widened key set are wire-neutral and
// needed no bump): `StagedExtraSidecars` gains `stmt_locs` — StmtId → (file, line, col, byte
// range, instance path) for severity statements (`$fatal`/`$error`/`$warning`/`$info`,
// `unique`/`priority` violations, deferred asserts), resolved at ELABORATE time through the same
// `SpanResolver` the diagnostics use (one-shot live; staged via the v28 `.vu` source-map tail).
// The engine's IR is span-free, so this record is the ONLY way a runtime severity report can say
// `file:line:col [in instance]`; without the trailer field a STAGED vrun would silently print
// location-less reports while the one-shot run locates them (the STAGED-DROP hazard class).
// Artifact wire-shape change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens
// untouched — same class as the v20-v28 trailer changes), so this bump only invalidates old
// `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the header gate) and re-pins the `obs.rs`
// format_version field and the cli-local `staged_extra_sidecars_wire_shape` fixture.
// v28 (2026-08-19): the `.vu` gains a SOURCE-MAP tail — `postcard((files: Vec<(name, text)>,
// segments: Vec<(exp_start, exp_end, file, orig_start, collapsed)>))` appended after the v22
// timescale tail, carrying exactly what `hdl_preprocess::SourceMap::resolve` needs. Until now
// `vcmp` dropped the preprocessor's map, so every elaborate-time diagnostic on the staged path
// printed WITHOUT `file:line:col` while the identical one-shot run printed it (the location
// machinery existed since §4.5.249; the staged path just could not feed it). `velab` rebuilds a
// `SourceMap` from the tail (`canon`/`dir` are deliberately NOT carried: they are machine-local
// absolute paths, used only by the include reader during preprocessing, and would break 3-OS
// byte-identity) and installs the same `MapResolver` the one-shot driver uses. Artifact wire-shape
// change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens untouched — same class as
// the v20-v27 trailer changes), so this bump only invalidates old `.velab`/`.vu` (loud
// E-ART-FORMAT-MISMATCH at the header gate) and re-pins the `obs.rs` format_version field.
// v27 (2026-08-18): `SeverityKind` gains `UniqueViolation` — the `unique`/`priority` no-match
// violation report (IEEE 1800 §12.4.2/§12.5.3) stops sharing `W-RUN-USER-WARNING` with an RTL
// `$warning`. The parser desugars the violation arm into a severity-shaped statement, so while it
// named `$warning` the two were literally one diagnostic code: `-Wno-W-RUN-USER-WARNING` could not
// silence a known-benign unique-case without silencing every RTL `$warning`, and the CI gate this
// repo documents (`-Werror=W-RUN-USER-WARNING`) broke builds that contain no `$warning` at all
// (external round-29, both directions measured). The new variant rides the EXISTING
// `SeverityTable` trailer, appended LAST so postcard's discriminant leaves every v26 value
// decoding unchanged; the bump exists so a v27 `.velab` meets an older binary at the header gate
// (`E-ART-FORMAT-MISMATCH`, which names the fix) instead of at the postcard decoder (`undecodable
// .velab severity trailer`, which does not). Artifact wire-shape change; sim-ir UNCHANGED (SimIr
// schema hash / canonical / RON goldens untouched — same class as the v20-v26 trailer changes).
// v26 (2026-07-28): `init_procs` — the synthesized declaration-initializer ProcIds, in
// INITIALIZATION order — appended to the `StagedExtraSidecars` trailer. Static initialization runs
// before any initial/always block (IEEE 1800 §6.21) and, among the initializers, in a SCOPE order
// that the elaboration pass structure cannot produce — a child instance's initializers precede its
// parent's, while the parent's own processes are created before the child exists, and a generate
// scope's precede the module's. vita had approximated "before any process" with "gets a lower
// ProcId", which loses across an instance boundary: a parent `initial` reading `u.some_string` saw
// the empty default at exit 0. The engine runs these bodies to completion BEFORE arming anything
// and skips them in the arming loop, so initialization also produces no event (`reg clk = 0;` must
// not hand `always @clk` an X-to-0 edge). ProcIds, `template`, and every ProcId-keyed sidecar are
// untouched. Artifact wire-shape change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON
// goldens untouched — same class as the v20-v25 trailer changes), so this bump only invalidates
// old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the header gate) and re-pins the cli-local
// `staged_extra_sidecars_wire_shape` fixture. EMPTY when the order is the identity permutation.
// v25 (2026-07-27): VCD `$var` range for a net declared with a NEGATIVE packed low bound. Such a
// net is STORED normalized as `[w-1:0]` (`NetVar.msb`/`lsb` are frozen `u32`), so the `$var` line
// said `x [5:0]` where iverilog says `x [3:-2]` — same bits, wrong indices in every waveform
// viewer. `net_decl_ranges` (NetId -> declared `(msb, lsb)`) appended to the `StagedExtraSidecars`
// trailer so a STAGED velab->vrun labels them identically to the one-shot path. Artifact
// wire-shape change; sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens untouched --
// same class as the v20-v24 trailer changes), so this bump only invalidates old `.velab`/`.vu`
// (loud E-ART-FORMAT-MISMATCH at the header gate) and re-pins the cli-local
// `staged_extra_sidecars_wire_shape` fixture. EMPTY for any design without such a net.
// v24 (2026-07-27): unpacked-array dims carry a SIGNED low bound — the `net_dims` staged trailer
// (`NetDimsTable`) changes element type from `(u32, u32)` to `(i64, u32)` so a NEGATIVE declared
// base (`int a[-1:1]`, IEEE §7.4.2) survives to the engine for per-element VCD naming. Clamping
// the base to 0 had shrunk the dim (`[-1:1]` became lo 0 size 2), so the array lost a word and
// `foreach` yielded two iterations instead of three, silently, at exit 0. postcard encodes `u32`
// as a plain varint and `i64` zigzag, so the trailer bytes differ for every non-zero base — a
// stale `.velab` would mis-decode rather than fail, hence the bump. Artifact wire-shape change;
// sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens untouched — same class as the
// v20/v21/v22/v23 trailer changes), so this only invalidates old `.velab`/`.vu` (loud
// E-ART-FORMAT-MISMATCH at the header gate).
// v23 (2026-07-23): §4.5.208 nested-in-frame-body hierarchical task enable — `FuncMeta` (the B1
// `func_table` staged-trailer sidecar) gains `has_hier_call: bool` so `compute_suspendable_tasks`
// can FORCE a frame task with a deferred hier call SUSPENDABLE consistently in BOTH the elaborate
// (pre-resolve) and engine (post-resolve) computes (the placeholder `Call.target` otherwise
// diverges → the §4.5.197 pure-function contract breaks). `#[serde(default)]` (missing ⇒ false ⇒
// prior behaviour; old artifacts never had a frame-body hier call). Artifact wire-shape change;
// sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens untouched — same class as the
// v20/v21/v22 trailer additions), so this bump only invalidates old `.velab`/`.vu` (loud
// E-ART-FORMAT-MISMATCH at the header gate) — there is no dedicated func_table byte-golden, so no
// fixture re-pin is needed.
// v22 (2026-07-17): IEEE two-stage `#delay` conversion (doc-08) — a real delay now rounds to the
// declaring module's OWN `time_precision` FIRST, then scales to global ticks (was: one rounding at
// the global grain — silent-wrong for mixed-precision designs, iverilog-differential §audit). Wire
// changes: `.vu` timescale tail gains the per-module `prec_exp` map ((unit_exp, global_prec,
// prec_exp)); `.velab` timescale trailer gains the per-process `proc_prec_mults` S-table
// ((proc_multipliers, global_prec, proc_prec_mults)). Artifact wire-shape change; sim-ir UNCHANGED
// (SimIr schema hash / canonical / RON goldens untouched — same class as the v20/v21 trailer
// additions), so this bump only invalidates old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the
// header gate).
// v21 (2026-07-16): N3 Phase 2 heterogeneous heap — `real_elem_dyn_nets` / `string_elem_dyn_nets`
// (DynArray handle NetIds whose ELEMENTS are `real`/`string`, from `real r[]` / `string s[]` / a
// string/real-member record array) appended to the `StagedExtraSidecars` trailer so a STAGED
// velab→vrun flags the net `is_real` / string-element and fills `new[]` with 0.0 / "" (else the
// elements silently degrade to bit-vector 0/X on the staged path). Artifact wire-shape change;
// sim-ir UNCHANGED (SimIr schema hash / canonical / RON goldens untouched — same class as the
// v11-v14 / v20 trailer additions), so this bump only invalidates old `.velab`/`.vu` (loud
// E-ART-FORMAT-MISMATCH at the header gate) and re-pins the cli-local
// `staged_extra_sidecars_wire_shape` fixture.
// v20 (2026-07-13): round-11 N1 — `func_names` (FuncId → "module.function") appended to the
// `StagedExtraSidecars` trailer so a STAGED velab→vrun carries the frame-body `%m` scope names
// (else a frame `%m` silently renders the module scope only). Artifact wire-shape change; sim-ir
// UNCHANGED (SimIr schema hash / canonical / RON goldens untouched — same class as v11-v14 trailer
// additions), so this bump only invalidates old `.velab`/`.vu` (loud E-ART-FORMAT-MISMATCH at the
// header gate) and re-pins the cli-local `staged_extra_sidecars_wire_shape` fixture.
// v19 (2026-06-25): N6 real-math system functions — +SysFuncId×21
// ($ln/$log10/$exp/$sqrt/$pow/$floor/$ceil/$sin/$cos/$tan/$asin/$acos/$atan/$atan2/$hypot/$sinh/$cosh/$tanh/$asinh/$acosh/$atanh;
// IEEE §20.8.2, computed via vendored pure-Rust libm → 3-OS byte-identical) + SysFuncId×2
// non-uniform $dist_* ids (DistT/DistErlang; DistNormal/Exponential/Poisson/ChiSquare existed
// inert since v9, now emitted). FROZEN-ROOT change → SimIr schema hash / canonical / RON goldens
// re-pinned.
// v18 (2026-06-24): ⓑ-breadth string conversion methods — +SysFuncId×5
// (StrAtoi/StrAtohex/StrAtooct/StrAtobin/StrAtoreal; §6.16.9-13) + SysTaskId×4
// (StrItoa/StrHextoa/StrOcttoa/StrBintoa; §6.16.14-17). FROZEN-ROOT change → SimIr goldens
// re-pinned.
// v17 (2026-06-24): ⓑ-breadth array locator methods + `with` iterator — +Expr::ArrayItem
// (with-clause iterator) + SysTaskId::ArrLocator (min/max/unique/find* → queue; IEEE §7.12.1).
// FROZEN-ROOT change (Expr + SysTaskId in SimIr) → SimIr schema hash / canonical / RON goldens
// re-pinned.
// v16 (2026-06-24): ⓑ-breadth array ordering methods — +SysTaskId×3 (ArrSort/ArrRsort/ArrReverse;
// IEEE §7.12.2 in-place mutators). FROZEN-ROOT change (SysTaskId in SimIr) → SimIr schema hash /
// canonical / RON goldens re-pinned.
// v15 (2026-06-24): ⓑ-breadth array reduction methods — +SysFuncId×5
// (ArrSum/ArrProduct/ArrAnd/ArrOr/ArrXor; IEEE §7.12.3). FROZEN-ROOT change (SysFuncId in SimIr) →
// SimIr schema hash / canonical / RON goldens re-pinned.
// v14 (2026-06-24): N7-REST B-CRV final — inline `randomize() with {…}` per-call constraints
// (`randomize_with` field in the 14th `StagedExtraSidecars` trailer; artifact-only, sim-ir
// UNCHANGED).
// v13 (2026-06-24): N7-REST B2 `randc` cyclic fields (class_randc sidecar; artifact-only, sim-ir
// unchanged).
// v12 (2026-06-24): N7-REST B2 `dist` weighted distributions (class_dist sidecar in the 14th
// trailer; artifact-only, sim-ir unchanged).
// v11 (2026-06-23): N7-REST B2 constraint solver — `class_constraints` predicates added to the
// 14th `StagedExtraSidecars` trailer (artifact wire shape change; sim-ir UNCHANGED, so the SimIr
// schema hash / canonical / RON goldens are untouched — only the staged trailer + this constant).
// v10 (2026-06-23): +SysTaskId::ClassRandomize (N7-REST `obj.randomize()`). Phase B1
// constrained-random; rand-field bounds ride the `class_rand` sidecar (IR-0), only the randomize()
// call node is in the frozen IR.
// v9 (2026-06-18): +SysFuncId×13 (file-read + $dist_* + $cast) + SysTaskId×5 ($writememb/h, $cast,
// $monitoron/off).

/// Build provenance (Layer 2). Stamped for traceability, NEVER a staleness key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub tool_version: String,
    pub git_sha: Option<String>,
    pub dirty: bool,
    pub profile: String,
}

impl Provenance {
    /// Capture from build-time env (no build.rs — option_env!/env!/cfg!).
    pub fn capture() -> Self {
        Provenance {
            tool_version: env!("CARGO_PKG_VERSION").to_string(),
            git_sha: option_env!("VITA_GIT_SHA").map(str::to_string),
            dirty: option_env!("VITA_GIT_DIRTY").is_some_and(|v| v == "1" || v == "true"),
            profile: if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
            .to_string(),
        }
    }
}

/// velab header (doc-14 §1). Decodable before the body.
///
/// `composite_input_hash`/`consumed`/`worklib_manifest_hash` are stamped and
/// round-tripped here, but their RULE-V live-recheck gate (`E-ART-STALE-UPSTREAM`)
/// is deferred to a later PR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VelabHeader {
    pub format_version: u32,
    pub schema_hash: [u8; 32],
    pub composite_input_hash: [u8; 32],
    pub global_time_precision: i64,
    pub consumed: Vec<(String, [u8; 32])>,
    pub worklib_manifest_hash: [u8; 32],
    pub uses_dump: bool,
    pub tool_semver_major: u32,
    pub provenance: Provenance,
}

/// Internal: serialize as `magic ++ postcard(header) ++ body`. The body is opaque.
fn write_with_magic(magic: &[u8; 8], header: &VelabHeader, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + 64 + body.len());
    out.extend_from_slice(magic);
    let header_bytes =
        postcard::to_stdvec(header).expect("postcard header encode is infallible for owned data");
    out.extend_from_slice(&header_bytes);
    out.extend_from_slice(body);
    out
}

/// Internal: check `magic`, decode the header ALONE, return the untouched body slice.
/// A bad magic or undecodable header is a hard `E-ART-FORMAT-MISMATCH` (doc-15) —
/// the body is never deserialized.
fn read_with_magic<'a>(
    magic: &[u8; 8],
    label: &str,
    bytes: &'a [u8],
) -> Result<(VelabHeader, &'a [u8]), ArtifactError> {
    if bytes.len() < magic.len() || bytes[..magic.len()] != *magic {
        return Err(ArtifactError::format(&format!(
            "bad or missing {label} magic"
        )));
    }
    let after_magic = &bytes[magic.len()..];
    let (header, body) = postcard::take_from_bytes::<VelabHeader>(after_magic)
        .map_err(|e| ArtifactError::format(&format!("undecodable {label} header: {e}")))?;
    Ok((header, body))
}

/// Serialize as `MAGIC_VELAB ++ postcard(header) ++ body`.
pub fn write_velab(header: &VelabHeader, body: &[u8]) -> Vec<u8> {
    write_with_magic(&MAGIC_VELAB, header, body)
}

/// Check magic, then decode the header ALONE (body untouched). Returns the header
/// and the trailing body slice. A bad magic or undecodable header is a hard
/// `E-ART-FORMAT-MISMATCH` (doc-15) — the body is never deserialized.
pub fn read_velab(bytes: &[u8]) -> Result<(VelabHeader, &[u8]), ArtifactError> {
    read_with_magic(&MAGIC_VELAB, "velab", bytes)
}

/// Serialize a `.vu` (compiled `SourceUnit`) artifact:
/// `MAGIC_VU ++ postcard(header) ++ body`. `body` is `postcard(hdl_ast::SourceUnit)`
/// (the CLI owns that encode — the container stays language-neutral).
pub fn write_vu(header: &VelabHeader, body: &[u8]) -> Vec<u8> {
    write_with_magic(&MAGIC_VU, header, body)
}

/// Header-only decode of a `.vu`. Bad magic / undecodable header →
/// `E-ART-FORMAT-MISMATCH`; the body slice is returned untouched.
pub fn read_vu(bytes: &[u8]) -> Result<(VelabHeader, &[u8]), ArtifactError> {
    read_with_magic(&MAGIC_VU, "VU", bytes)
}
