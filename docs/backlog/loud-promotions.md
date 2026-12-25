# Honest-Loud & Deferred Backlog (`§0`, `§3`, `§4`, `§5`, `§6`, `§7`, `§8`)

> Consolidated backlog of honest-loud promotion candidates, intentionally loud behaviors, SVA/verification holds, performance/hardening items, G2 observability items, conditional/long-term features, and permanent non-goals.
> Items promote onto a goal chain only under the corresponding trigger rule in [ROADMAP.md](../ROADMAP.md).

## 0. correct-support promotion queue

_Section notes:_
* Deliberately loud, not gaps: `new[]` on a fixed array;
* a multi-dim partial index `s[0]`;
* a cross-type SoA whole-element copy;
* a `real` scrutinee in a `generate case`.

> Honest-loud constructs waiting to become correct support: iverilog defects pinned as oracle disqualifiers and the T2 residues, 8 of 14 startable.

Deliberately loud, not gaps: `new[]` on a fixed array; a multi-dim partial index `s[0]`; a cross-type SoA whole-element copy; a `real` scrutinee in a `generate case`. (`notes`)
### iverilog defects (vita is IEEE-correct) — oracle disqualifiers, regression-pinned

> Ten cases where iverilog is wrong and vita follows IEEE; each is regression-pinned and disqualifies iverilog as an oracle for that construct.

#### `①` — `.len` of a string-array element
* `.len` of a `string s[5]` element holding "abcdefg" — iverilog 5, vita 7

#### `②` — concurrent fork activations sharing an `automatic` string array
* concurrent fork activations share an `automatic` string array — iverilog `A!`, vita `A!!`

#### `③` — `$fmonitor` called twice on one file descriptor
* `$fmonitor` twice on one fd — iverilog accumulates, vita replaces per destination

#### `④` — `%s` of an empty string-array element
* `%s` of an empty string-array element — iverilog a blank, vita empty

#### `⑤` — `$clog2` of a 4-bit signed sum
* `$clog2(4'sd7+4'sd1)` — iverilog 32, vita 3 (= verilator, §20.8.1)

#### `⑥` — `$itor` of a 64-bit value wider than 32 bits
* `$itor(64'h1_0000_0008)` — iverilog 8, vita 4294967304 (= verilator)

#### `⑦` — string less-than comparisons against literals
* `s<"ab"`, `s<"aa"`, `s<"zz"` with `s="ab"` — iverilog all 1, vita `0 0 1` (= verilator)

#### `⑧` — an `automatic time signed` frame local
* an `automatic time signed` frame local — iverilog aborts, vita `-4` (verilator alone)

#### `⑨` — a function in a continuous assign evaluated at time 0
* oracles: a continuous assign's function at t0 — iverilog calls `f2(a | 1'b0)` and `f3(av[0])` on x first (`f2 t=0 x=x`, `WARNING: …: value is unhandled for priority or unique case statement` `Time: 0`), but `f1(a)` only on the written value (`f1 t=0 x=0`)
* vita calls all three once on the value (= verilator; `t0_call_cont_assign_hold.rs` `an_expression_argument_is_not_called_on_x`)

#### `⑩` — negative zero from constant and runtime real negation
* oracles: a constant -0.0 (`-0.0`, `-(0.0)`, `-5.0*0.0`, `0.0 * -1`, `parameter real P = -0.0`, `$ceil(-0.3)`) and a runtime `-z` of +0.0 — iverilog stores +0.0 (`$realtobits` 0, `%f` `0.000000`) yet folds `1.0/(-0.0)` to -inf and `$atan2(-0.0, -1.0)` to −π
* vita stores -0.0 and prints `-0.000000` (= verilator, IEEE 754 negation; `real_signed_zero_render.rs` `z03_constant_negative_zero_follows_its_bits`)

### T2 residues (each its own slice)

> Fourteen loud T2 leftovers, each its own slice: real-valued parameters, enum labels, negative bounds, `-G` / `-P` options, `case inside` sizing.

#### `8ⓐ` — a real parameter used as a vector width or replication count · **SPLIT**
* symptom: implicit real → `logic [R-1:0]` / `{R{1'b1}}` is loud
* note: non-goal
* status: SPLIT

#### `8ⓑ` — a real value in an untyped `localparam` · **HELD**
* symptom: a real in an untyped `localparam` is loud
* note: rounding is a withdrawn silent-wrong
* status: HELD

#### `8ⓒ` — real-valued parameter overrides · **OPEN**
* symptom: a real-valued override is loud (onto `real`, `int`, `logic`, `time` or untyped `P`)
* cause: the override channel is i64
* fix: widen it to real, converting at a declared integral type
* oracles: 2 oracles
* witness (batch 4 lens-diff a15, u08): a15_real_hdr_int_ovr, `module c #(parameter real R = 1.5); localparam int I = R;` with `c #(.R(7)) u;` and `c #(.R(2.5)) u2;`: PRE = POST rc 1, errors=3, the first ``t.sv:5:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: overriding parameter `R` with a real value is unsupported (a real override cannot be folded); the declared default would be used silently [in top]``
* a15: iverilog and sv2v → iverilog `A R=7.000000 I=7` / `A R=2.500000 I=3`; verilator `A R=2.500000 I=3` / `A R=7.000000 I=7`
* witness: u08_U3_instarr_real_str_wide, the instance array `c #(.R(2.5),.S("ch"),.W(70'h2_0000_0000_0000_0000),.N(5)) u [1:0];` over `parameter real R = 1.0`: PRE = POST rc 1, errors=7, the first the same t.sv:5:8 E3009 text as a15's
* u08: iverilog, sv2v → iverilog and verilator `A top.u[0] 2.500000 ch 020000000000000000 5`, `A top.u[1] 2.500000 ch 020000000000000000 5`, `A top 9.500000 top` (verilator prints `A top` first)
* status: OPEN

#### `8ⓓ` — non-finite real constants such as `1.0/0.0` · **HELD**
* symptom: `1.0/0.0` is loud
* note: non-finite values refused on purpose
* status: HELD

#### `8ⓔ` — a shift of a real operand · **SPLIT**
* symptom: `R<<1` is loud
* note: non-goal
* status: SPLIT (iverilog rejects, verilator 6)

#### `8ⓖ` — `$rtoi` inside a constant-function body · **OPEN**
* symptom: `$rtoi` in a constant-function body is loud
* fix: move to an environment-aware walk
* oracles: 2 oracles
* status: OPEN

#### `8ⓗ` — nested explicit real and integer casts · **OPEN**
* symptom: nested `int'(real'(R))` is loud
* fix: widen the explicit-conversion boundary
* oracles: 2 oracles
* status: OPEN

#### `10ⓐ` — `parameter` enum labels folded before overrides · **OPEN**
* symptom: the parser folds a `parameter` enum label before overrides (`const_locals`)
* fix: move the enum-method desugar into elaborate
* oracles: 2 oracles
* status: OPEN

#### `10ⓑ` — enum methods over a `localparam` label with a based literal · **OPEN**
* symptom: a `localparam L = 8'h5` label does not fold (`const_locals` holds decimals, shared with generate indices), so enum methods are loud
* oracles: 2 oracles
* status: OPEN

#### `11` — negative range bounds on vectors and ports · **OPEN**
* symptom: negative bound residue: `x[1:-2]` loud, ports warn and clamp
* fix: unsigned bound fold
* oracles: 2 oracles
* status: OPEN
* witness (2026-11-05, Q-DECLTYPE grounding G2): a negative packed low bound on a task formal, a class method formal and a non-ANSI port is clamped to width 1 at exit 0, W3056 the only sign, and every value read through it differs from all three tools
* h1_ftask_neglsb `task automatic t(input logic [3:-2] a); $display("R a=%b am2=%b a3=%b", a, a[-2], a[3]); endtask` `t(6'b100001)`: PRE `` t.sv:1:8: warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: negative packed-range low bound (e.g. `[3:-2]`) is not yet supported; net clamped to width 1 [in top.$func$t] `` `R a=1 am2=x a3=x`, iverilog, sv2v → iverilog and verilator `R a=100001 am2=1 a3=1`
* h2_class_method `class C; function void f(input logic [3:-2] a);... $display("R a3=%b am2=%b p1=%h sz=%0d", a[3], a[-2], p[1], $size(p, 1));` `o.f(6'b100001)`: PRE `warning[VITA-W3056]... net clamped to width 1 [in $class$C$f]` `R a3=x am2=x p1=a sz=2`, iverilog and verilator `R a3=1 am2=1 p1=a sz=2`, sv2v `` t.sv:2:3: Parse error: missing expected `endmodule` ``
* h4_nonansi_neglsb `module c(a); input [3:-2] a; initial #1 $display("R a3=%b am2=%b w=%0d", a[3], a[-2], $bits(a)); endmodule` `c u(.a(6'b100001));`: PRE `t.sv:6:5: warning[VITA-W3056]... net clamped to width 1 [in top.u]` `R a3=x am2=x w=1`, iverilog, sv2v → iverilog and verilator `R a3=1 am2=1 w=6`
* note: a plain net declaration takes a negative bound (`elaborate/src/netdecl.rs:140-160`)
* these three sites record no declared bounds after `add_net` (Q-DECLTYPE grounding G2 holes h1 h2 h4)
* source: local run log G2, cells local run log, h2_class_method, h4_nonansi_neglsb

#### `14-a` — the `-pvalue+` parameter option · **OPEN**
* symptom: `-pvalue+<name>=<val>` unimplemented (an alias of `-G`, argv only)
* status: OPEN

#### `14-b` — the `-P` hierarchical parameter option · **BLOCKED**
* symptom: `-P<path>=<val>` unimplemented
* status: BLOCKED (§8 `defparam` non-goal)

#### `14-c` — `.velab` files from different `-G` values sharing a header · **OPEN**
* symptom: `.velab`s from different `-G` values share a header (false E9003 under `vrun --upstream`)
* fix: a header field = format bump
* status: OPEN

#### `13` — `case inside` where the signed and unsigned sizing rules split · **SPLIT**
* symptom: `case (e) inside` where the sizing rules split (signed case expr + unsigned item; narrower signed item; narrow operator; fill item) stays E3009
* `elaborate/src/case_inside.rs`
* status: SPLIT

## 0-B. Small follow-ons (kept loud)

> Two small follow-ons that stay loud for now: argument forms of a frame call, and fork inside a frame.

#### `frame-formal-follow-ons` — frame-call follow-ons: void cast, nested array formal, sized cast
* symptom: `void'(getnext)` with an output formal
* symptom: a frame-formal array forwarded into a nested hierarchical call
* symptom: `8'(P*a)` over a param or call leaf.

#### `frame-fork-rewalk` — fork inside a frame: re-walk, nested forking task, sibling visibility
* symptom: fork-in-frame: `fork_arms_self_contained`'s duplicate re-walk
* symptom: an elaborate reject for a fork arm calling a forking task (F4004 guards it)
* symptom: zero-delay sibling visibility not differentially verified.
* symptom: an automatic task with a nonblocking event control inside, called from a `fork` arm, ends in F4004 with a text about more than 65536 arms: `task automatic t(input int v); a <= @(posedge clk) v; endtask` in `fork t(10); #1; join`, where verilator 5.054 gives `a` 10 (iverilog 13.0 0); written in the arm itself the statement is E3009 "a non-blocking intra-assignment event control inside a fork is unsupported". Batch 9's binary `132563c1` and batch 10's build do the same, run at batch 10's landing docs
* symptom (batch 10's `ref` planner, round 2 docs): in an automatic task, `fork <work arm> <timeout arm> join_any disable fork;` is E3009 "frame task `xfer` body uses a `disable fork`. Supported here: `$display`, a nonblocking assign to a MODULE ne...": `task automatic xfer(input int i); fork begin #1 done_n++; end begin #100 $display("timeout %0d", i); end join_any disable fork; endtask` called 10000 and 20000 times (k10000, k20000): main = g1a refuse; verilator 5.054 `10000 10000` and `20000 20000`; the same shape in a process is right and costs the square of the rounds (§2 `disable-fork-loop-quadratic`)

## 0-C. Large items — start decision table (do not re-estimate the size)

> Two large items with a fixed start decision and size: the file-position family goes before a shared literal-parsing crate.

#### `A` — file-position system functions (`$ftell`, `$fseek`, `$rewind`, `$ferror`)
* scope: file-position family (`$ftell`, `$fseek`, `$rewind`, `$ferror`) — a new `SysFuncId` = frozen-root bump, no sidecar route
* note: payoff medium
* note: `$feof` / `$fgetc` / `$ungetc` alone need no bump.

#### `B` — a shared crate for literal parsing
* scope: shared literal-parsing crate — medium-large
* note: payoff small (one two-predicate hazard)
* note: trap: `literal.rs` needs `sim_ir` (layering inversion), so split digit→bits from `ConstVal` packing.

## 1. Start priority — principle only (the live queue is §5.2)

_Section notes:_
* ① CRITICAL silent-wrong with an oracle (§2) > ② loud→supported with an oracle (§3) > ③ honest-loud promotion whose prerequisite holds (§0, §4, §5) > ④ G2 OBS (§6).
* Performance is off the ladder.
* No oracle is not a reason to defer: build from the LRM, pin by hand.
* Inside a band a corpus witness goes first (`ibex` leads);
* a §2 row without one is frozen.
* Do not create a new queue here.
* T4: a function-local array element write is ~20× iverilog's cost.

> The start-priority principle only, no queue: silent-wrong first, then loud to supported, honest-loud promotion, observability; the live queue is §5.2.

## 3. loud → correct-support candidates (all loud = safe, additive)

_Section notes:_
* The workload corpus has no refused row;
* the row-9 census's roots on the new designs' pages are §5.2's real-design program.

> Loud shapes that could become correct support: numbered items (3.a), small residues by area (3.b) and shapes kept loud on purpose (3.c).

### 3.a Numbered open items

> 20 of 29 open: file-read hoisting ③, array / type parameters ⑤, function bodies ⑧, imported constants ⑨, diagnostic locations ⑬, profiling ⑭, DPI-C ⑮

#### `③ⓐ` — a file-read call inside `&&`, `||` or `?:` cannot be hoisted · **OPEN**
* a file-read call in `&&` / `||` / `?:` cannot be hoisted (`hoist/general.rs`)
* `guarded_hoist` + an fd ordering proof
* oracles: iverilog
* status: OPEN

#### `③ⓑ` — a call in a `while` / `for` condition, to be rewritten into the loop body · **OPEN**
* a call in a `while` / `for` condition
* rewrite into the body (`lower_shortcircuit_cond`)
* oracles: iverilog
* status: OPEN

#### `③ⓒ` — every statement a `$feof` survives into is refused · **BLOCKED**
* symptom: every statement a `$feof` survives into is refused
* status: BLOCKED (an `order_walk`-grade ordering judge)

#### `③ⓓ` — the overlap judge does not see alias names such as `m.a` or `p::v` · **OPEN**
* reads no alias names (`m.a`, `p::v`)
* judge overlap by net identity
* oracles: iverilog
* status: OPEN

#### `⑤ⓜ` — ibex's genvar-indexed hierarchical path `g_pmp_csrs[i_region].x` · **OPEN**
* ibex's genvar-indexed path `g_pmp_csrs[i_region].x` (its `export "DPI-C"`, compiled away by `SYNTHESIS`, is ⑮'s phase 2)
* oracles: verilator
* status: OPEN (DEEP)

#### `⑤ⓐ` — multi-packed array parameters and two wildcard imports of one name · **OPEN**
* symptom: multi-packed array parameters (E2002) and two wildcard imports of `P` (§26.3)
* one arm per consumer
* oracles: verilator
* status: OPEN

#### `⑤ⓒ` — header array parameters: nested override, wide element, `defparam`, interface · **OPEN**
* header array parameters: nested override, >64-bit element, `defparam`, interface header, `'{default: v}` (`array_param_twin`)
* oracles: verilator
* status: OPEN

#### `⑤ⓔ` — element select residues: multi-packed element, `p::S[1].b`, runtime `$size` · **OPEN**
* element select: multi-packed element, `p::S[1].b`, runtime `$size`, untyped-child override
* oracles: verilator
* status: OPEN

#### `⑤ⓕ` — unpacked-array typedefs, one consumer at a time · **OPEN (part)**
* unpacked-array typedef per consumer (`!info.unpacked.is_empty`): `string` element, body parameter, interface header, `typedefs.rs` chain, `T'(…)`, enum base, union member
* oracles: 2 oracles
* witness (a candidate for CLASS PROPERTY, the ⑤ⓕ note in `roadmap/5.2/README.md`; Q-SYMMIX third park F5, local run log): `class C; s_t f; endclass` in module m, `s_t` a packed struct with members `[N - 5'sd14: 0]` and `[NS + 5'sd2: 0]` over m's header N and NS: PRE 4d1d84bb rc 1 ``t.sv:2:3: error[VITA-E3009] E-ELAB-UNSUPPORTED: undefined name `N` is not allowed in a constant range bound``
  * oracles: iverilog = verilator `A cb=4`
* status: OPEN (S each, arity / class property / return type: §5.2 Do not start)

#### `⑤ⓓ` — nested struct members: defaults, nested `.name`, array members, named widths · **OPEN**
* nested struct members (`default: v`, `o.i.e.name`, packed array member, named widths)
* the parser's flat layout
* an anonymous `struct packed { … } m;` / `union packed { … } m;` member runs as its named twin (§4.5.604) and keeps the twin's refusals (packed dimensions after the body are §5.2 row 41's composition)
* witness: corpus witness: a module-local struct whose member width names a header parameter, laid out per instance for a whole-member read only (row-9 R21, row-9 R33: a member sub-select, a write and `$bits(T)` refused, `struct_sel.rs:94–98`; all three `A o2=82 o5=85`, `A a=6 b=10`; §5.2 row 42)
* oracles: 2 oracles
* status: OPEN (§5.2 row 42)

#### `⑤ⓝ` — compilation-unit scope: unit variables, enum labels, forward constants · **OPEN**
* CU scope: unit variable, unit enum label in a class, forward unit constant, `$unit::t`
* oracles: 2 oracles
* status: OPEN

#### `⑤ⓞ` — parser and preprocessor gaps: md packed formals, narrow literals, macro formals · **OPEN**
* parser / preprocessor: md packed formal also unpacked, narrow based literal parameter, non-ANSI `<type> [dims]` port, `` `define `` formals
* oracles: 2 oracles
* status: OPEN

#### `⑤ⓟ` — a `parameter type` given an enum type is rejected by the parser · **OPEN**
* symptom: `parameter type` with an enum value is E2002 (row-9 R14: every `PRIM_FLOP_SPARSE_FSM`, `.StateEnumT(state_e)`; verilator `A q=Run 10` / `A q=Done 11`)
* cause: `hdl-parser/src/type_params.rs:549–559 / 901–908`
* the override's record routes width (`T$w`), sign and state (`T$s` bits 0–1) as an integral override does, plus an identity axis (`T$s` bit 2) that the time-0 shape guard refuses wherever the module makes an identity use of `T` (a member select, a keyed pattern, an enum method or `.name`, `$cast` into a `T`-typed destination)
* oracles: verilator
* status: OPEN (§5.2 row 44)

#### `⑤ⓠ` — a `parameter type` given a struct, union, real, string or class type · **HELD**
* `parameter type` with a struct / union / real / string / class value
* status: HELD (loud by design)

#### `⑤ⓡ` — a `parameter type` whose default is a struct or enum is rejected · **LOUD**
* symptom: a `parameter type` whose DEFAULT is a struct or enum is E2002 at the default (`expected an integral type as the type parameter's default`; the row-18 matrix's t2 / t3 columns, 36 cells; all three oracles run them)
* witness: no census page (OpenTitan's type parameters default to vectors)
* status: LOUD (until a page needs it)

#### `⑤ⓢ` — a union member of a symbolic-layout or type-parameter type is rejected · **LOUD**
* symptom: a union member of a symbolic-layout or type-parameter type is E2002 (`union member width must be a named integer type`; s3.umem2, t1.umem2: all three `m=a5` / `z=5a`)
* witness: no census page
* status: LOUD (until a page needs it)

#### `⑤ⓣ` — a `parameter type` declared inside a routine or block is rejected at parse · **LOUD**
* symptom: a routine- or block-local `parameter type` / `localparam type` is E2002 at parse (`expected statement, found keyword 'parameter'`; `function automatic int f; parameter type T = logic [0:7]; localparam T VT = 8'h01; logic [VT[0:3]:0] v; return $bits(v); endfunction` and the `initial begin: b` twin: iverilog = sv2v = verilator `A n=1`; local run log f01 f02 f04, 54 local run log cells)
* its value twin is PROBE_CATALOG's Q-DECLSELBOUND plan Q9 row
* witness: no census page (0 of the 14 type-parameter declarations in the row-9 OpenTitan, VeeR and alexforencich checkouts)
* status: LOUD (until a page needs it)

#### `⑧ⓐ` — system functions in a function body: the read-dependency walk names no seed · **OPEN**
* system functions in a function body (`levelize::func_read_deps` cannot name a seed)
* oracles: 2 oracles
* status: OPEN

#### `⑧ⓑ` — the statement after a function's `$finish` still runs · **OPEN**
* the statement after a function's `$finish` runs (`SimState::frame_end_is_loud`)
* oracles: iverilog
* status: OPEN

#### `⑧ⓒ` — `$finish` inside an output-formal function takes a separate route · **OPEN**
* an output-formal function performs the `$finish`
* unify the routing
* status: OPEN

#### `⑧ⓓ` — a counter-carrying function is one evaluation off (an extra time-0 settle) · **OPEN**
* a counter-carrying function is one evaluation off (extra t0 settle)
* oracles: 2 oracles
* status: OPEN

#### `⑨ⓐ` — a bare imported string or real parameter is refused · **OPEN**
* symptom: a bare imported string / real parameter is loud (`apply_import_consts`)
* oracles: 2 oracles
* witness (batch 4 lens-diff a25, u10): a25_pkg_mixed_import_shadow, `import p::*;` of p's `localparam string S = "pk"; localparam real R = 2.5;` (with a 70-bit `W` and `int N = 11`) beside a local `localparam int N = 22;`: PRE = POST rc 1 ``t.sv:10:11: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.S` [in top]`` and the same for ``top.R``
* a25: iverilog, sv2v → iverilog and verilator `A pk 2.500000 3f0000000000000001 22 11`
* witness: u10_U4_pkg_keep_import_redecl, `import p::N; import p::S;` of p's `localparam int N = 3; localparam string S = "q";`: PRE = POST rc 1 ``t.sv:2:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: package `p` has no symbol `S` [in top]`` and ``t.sv:6:11: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.S` [in top]``
* u10: iverilog, sv2v → iverilog and verilator `A 3 4 q`
* witness (BIND-1 plan F-e, local run log; oracles local run log): g03, pk's `localparam string S = "pks"; localparam T = "pt"; parameter string V = "pv";`, `import pk::S;` in top and `import pk::*;` in `c` (u1, u2): PRE = POST rc 1, errors=12, the first ``t.sv:3:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: package `pk` has no symbol `S` [in top]``
* g03: iverilog rc=0, vvp `C pks pt pv 16`, `C pks pt pv 16`, `A pks pt pv`; verilator lint rc=0, run `A pks pt pv`, `C pks pt pv 16`, `C pks pt pv 16`
* witness: g11, `import pk::*;` in `c` of pk's `localparam real R = 2.5;` and `localparam string S = "s";` (with `logic [11:4] W` and an 80-bit `K`), three instances: PRE = POST rc 1, errors=6, ``t.sv:4:11: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u1.R` [in top.u1]`` and the same for `S` and for u2 and g[0].u3
* g11: iverilog rc=0, vvp `C top.g.u3 cb 14 2.500000 00010000000000000007 s`, `C top.u1 cb 12 2.500000 00010000000000000007 s`, `C top.u2 cb 13 2.500000 00010000000000000007 s`; verilator lint rc=0, run the same three lines
* status: OPEN
* history: tried in batch 10 (an imported real bound as the real it is, in every constant position), withdrawn there (R10-73): readers of a whole value lost right answers of the released build

#### `⑨ⓑ` — a real package constant in a `generate if` condition is refused · **OPEN**
* symptom: `generate if (P::R > 1.0)` is loud (`const_real.rs` `PkgScoped`)
* oracles: 2 oracles
* status: OPEN

#### `⑬ⓐ` — a subroutine body's array access diagnostic is attributed to the call · **OPEN**
* a subroutine body's array access is attributed to the call
* a second `cur_stmt` source
* status: OPEN

#### `⑬ⓑ` — terminator, settle and time-0 drain diagnostics have no location · **HELD**
* terminator / settle / t0-arm drains have no location
* status: HELD

#### `⑬ⓒ` — several runtime warnings and the delta limit lack a source location · **OPEN**
* W4022, W4028, delta limit, RunRange, W4020, W4029 / W4007 lack a location (`stmt_diag_meta`)
* status: OPEN

#### `⑭ⓐ` — an inlined subroutine reports zero calls · **BLOCKED**
* an inlined subroutine reports 0 calls (`inline_task.rs` / `inline_fn.rs`)
* status: BLOCKED (an inline site → caller record)

#### `⑭ⓑ` — a reporter's 21× scheduler gap is a speed question, not observability · **DEFERRED**
* a reporter's 21× scheduler gap is not observability
* status: DEFERRED (§5)

#### `⑮` — DPI-C: `import` / `export "DPI-C"` and loading a C shared library · **DEFERRED**
* symptom: DPI-C (IEEE 1800-2017 §35, Annex H): `import "DPI-C"` and `export "DPI-C"` are E2002 (`expected identifier, found '"DPI-C"'`)
* phase 1 (row 61): `import "DPI-C" [pure | context] function` with Annex H's basic types (`byte`, `shortint`, `int`, `longint`, `real`, `string`, `chandle`, scalar `bit` / `logic`, packed vectors as `svBitVecVal` / `svLogicVecVal`) and input / output / inout arguments, from a shared library named on the command line, recorded in the `.velab` (a format bump) and loaded by `vrun`
* phase 2 (row 62): `export "DPI-C"` functions and tasks, `import` tasks, open arrays, `svGetScope` / `svSetScope`
* the library loads in-process through an isolated crate with audited `unsafe` (owner ruling, 2026-10-07; CONTRIBUTING `unsafe`), the crate reviewed on its own
* witnesses: VeeR EL2's tb `jtagdpi` under `RV_OPENOCD_TEST` (row-9 O5), ibex's exports under `ifndef SYNTHESIS` (⑤)
* byte-identity holds for vita's side of a run, not for the C code it calls
* oracles: verilator + hand-IEEE with first-party C fixtures
* status: DEFERRED (§7 rows 61, 62)

### 3.b Small residues

> Named residues by area (parser, constants, multidriver, frames, system tasks, nets, diagnostics, strings); most open, some wait on §5.2 rows.

#### `ret-select-residue` — select writes to an inlined function's return variable outside the merged shapes · **OPEN**
* §4.5.615 merges a select write of an inlined function's return variable only for literal indices and a body in which every name it or its declarations resolve is declared by the body and bound before it is read (literal declaration ranges; an owned package routine's ranges may name its own constants, c55 and lens q3x run)
* still E3009 by name: a package routine's range naming a constant its package imports (row-25 lens r2 p01 `import q::*;` `input [W-1:0] a`, p02 `import q::W;` formal and local range: iverilog, sv2v → iverilog and verilator `y=0f w=0f` / `y=0f`; right on §4.5.615's round-1 build, refused since — `decl_consts` holds the package's own declarations only; widening it needs the import's binding measured first, p12's derived-constant twin `V = W` runs right), a runtime index (c12 `f[i] = 1'b1`, iverilog and sv2v → iverilog `i2 y=0100 ix y=0000`; c13 `f[i*2 +: 2]`), a parameter, module signal or package constant read in the body (c05 `f[0 +: W]` `y=a63`, c24, c30 `f[K]` `y=0111`, c38), a named return range of a module or interface function (c53, c54 interface `[W-1:0]` `d=0100`), a range naming a module constant (lens q3v, q3w, q4b), a local read before its first assignment or after its block, a name declared twice, a local with an initializer (lens q3a–q3t, q3f), a read of the return variable (c18 `f[3:2] = f[1:0] ^ a[3:2]` `y=1101`; its whole-write twin c34 `y=0001` is E3010 `undeclared net/variable`)
* symptom: still the generic E3009: a local's select write (c25 `t[in] = 1'b1` `y=0100`), a struct-member write of the return variable (c26 `f.hi = a` `y=3c`)
* cause: the constant-function interpreter has no select-write arm (c22 `localparam P = decode2_4(2'd2)` `P=0100`)
* oracles: each value is iverilog's and sv2v → iverilog's (verilator agrees except where it prints an x, being 2-state)
* status: OPEN

#### `class-typedef` — a `typedef` inside a class and a `typedef class` forward declaration · **OPEN**
* symptom: a `typedef` inside a class body and a `typedef class B;` forward declaration are E2002 (q1.td_in_class: verilator `x=5`; q2.typedef_class: verilator `ga=16 a=5`)
* oracles: verilator
* status: OPEN

#### `with-outer-iterator` — a nested `with` clause cannot read the outer iterator · **OPEN**
* symptom: a nested `with` clause cannot read the outer iterator: `rd.sum(x) with (id.sum(y) with (y * x))` (rd = '{1.5, 2.5}, id = '{1, 2}) is E3010 `undeclared net/variable top.x` (PRE 01cac4b3), where IEEE 1800-2017 §7.12 (ieee1800-2017.txt:7089: the iterator's scope is the with expression, which holds the inner clause) and §7.12.3 (:7199–7200, both sums real) give 12.0
* oracles: verilator 5.052 9.000000 (it types a with-sum by its receiver, PROBE_CATALOG)
* oracles: hand
* status: OPEN

#### `typedef-cast-real-const` — a constant typedef cast of a real value does not fold · **BLOCKED**
* symptom: the constant twin of a typedef cast of a real: `{u4_t'(2.5){1'b1}}` and `localparam int PC = p8_t'(2.5)` in a package are E3009 (a size cast of a real / not a foldable constant), iverilog 13.0 = sv2v `111` and `3` (IEEE 1800-2017 §6.24.1: the cast converts as an assignment, rounding)
* evidence: PRE 01cac4b3 (Q-WITHREAL r2 lens-diff CX_rep, CX_pkgc)
* oracles: 2 oracles
* status: BLOCKED (§5.2 Q-WITHREAL, parked: its typedef cast of a real, with the resume)

#### `bits-select-edge` — `$bits` of a select inside a part-select bound does not fold · **OPEN**
* symptom: a `$bits` of a select inside a part-select bound or an indexed width (`dd[2*$bits(addr[3])-1:0]`) is E3009 (`the width of this part-select does not fold to a constant: it reads addr, a variable`): the edge decision's own fold does not take the select's width, which §4.5.605's constant domain answers (iverilog `WIDTH=2`, and 21 override cells of its census)
* witness: `$bits` / `$size` of a part-select of a module variable in a `localparam` is E3009 with a false cause: cd20 `logic [7:0] x; localparam int A = $bits(x[5:2]); B = $bits(x[2+:3]); C = $bits(x[6-:4]); D = $size(x[5:2]);` PRE d59629fa exit 1 `parameter `D` value is not a constant: undefined name `x` is not a constant [in top]`, verilator `A a=4 b=3 c=4 d=4`, iverilog crashes (`ivl` segmentation fault)
* witness: the same text when the select's bounds are out of range or not constant integers: cd23 `$bits(x[-3:2])` (iverilog `A a=6`, verilator warns SELRANGE), cd29 `$bits(x[8/Q:0])` with `Q = 0` and cd30 `$bits(x[4'bx:0])` (iverilog `A a=1`, verilator Internal Error `V3Number.cpp:1063: toUInt with 4-state`), so only cd20 has a two-oracle value; Q-VALRULES fix (d) kept PRE's text (§4.5.636)
* status: OPEN

#### `late-target-capture` — fills and delayed captures into a target whose width folds after elaboration · **OPEN**
* an assignment whose target width folds only after elaboration is E3009 for an `'x`/`'z` fill reached by the assignment context (i18 `a[u.W-1:0] = 'x`, j05, j06, b15, rc21) and for an intra-assignment capture whose right-hand side is narrower than the target and whose top region is signed, holds a `'1`, `'x` or `'z` fill, or has `+ - * ** << <<< ~^ ^~` or unary `~`/`-` (e27 `a[gb.L-1:0] = #1 4'hf + 4'h1` `10`, b05 `= #1 '1` `1f`, ia6 a signed 4-bit `ff`, `u.g = #1 4'hf + 4'h1` `10`; a `'0` capture zero-extends exactly and runs) (§4.5.601 sizes such a capture at the right-hand side's own width)
* fix: size the fill and the capture temp at the width decided after the deferred passes (patch the temp net, census its readers first)
* oracles: 2 oracles
* face (2026-11-21, batch 6's differential lens round 3, local run log F1; PRE 86fa310d): a fill in a `real` operand beside a target whose width folds late is refused, where Q-LOSSYSPELL's pulled fix H ran it right: a11_realsib, lv_late_real_x (`v16[$bits(u.b8)-1:0] = lr + 'x;`), lv_late_real_mul (`lr * 'x`), lv2_late_cond_real (`(lr > 1.0) ? lr: 'x`), lv2_sib_late_real (`v16 = lr + v16[$bits(u.b8)-1:0] + 'x;`): PRE "t.sv:13:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: the width of this assignment target (8 bits) is known only after elaboration (a bound reads a name resolved then), but an `'x` or `'z` fill was sized before that, as 32 bit(s) [in t]"; iverilog = verilator `C:v=0000000000000010` / `0000000000000000` / `1010101000000010` / `0000000010101100`; IEEE 1800-2017 §11.8.2 (l.12690-12692), §6.12.2 (l.4398-4399)
* face (2026-11-21, fix H's premise judge 4, local run log F4 values side; local run log L2-55, "PRE == built"): a fill beside an operand whose width folds late, the target decided: q14_dead_refuse `v8 = 'x | w16[$bits(u.b8)-1:0];` and q14b_live_refuse (the operand 1 bit) are refused, "t.sv:10:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: the width of the operand beside this fill (8 bits) is known only after elaboration (a bound reads a name resolved then), but an `'x` or `'z` fill was sized before that, as 1 bit(s) [in t]" (q14b: "(1 bits) … as 8 bit(s)"; the lines printed by fix H's builds h2, s and post, local run log, out7); iverilog v8=1111xxxx and v8=xxxxxxx1
* note (2026-11-21, the numbers in these texts; premise judge 4 F4, local run log L2-44 D10, differential lens round 3 F4): the "as N bit(s)" of the operand text is the width of a first lowering whose IR is discarded (q13c_sibling_only `v16 = 'x | w16[$bits(u.b8)-1:0];`, v16 16 bits, prints "as 1 bit(s)" where the kept fill is 16 bits), and the capture text's "holds the right-hand side at 1 bit(s)" is the capture's provisional width, each deferred piece counted 1, not the target's (S1_concat_hier_intra_delay_x, a cell of the pulled `fill_matrix/cells.txt`; a_EVB_ev_hier_z, a_EVR_ev_hier_x, e_EVN_hier_x, local run log, D2b); to make true when §5.2 Q-FILLCTX gives the fill one context value and §5.2 Q-HIERBITS lands
* note (2026-11-21): a late fill at a continuous assignment is refused at the module header's position, §3.b ca-late-fill-position; the fill's context is §5.2 Q-FILLCTX's
* status: OPEN

#### `ca-late-fill-position` — a late fill at a continuous assignment is refused at the module header · **OPEN**
* symptom: a continuous assignment whose target width folds after elaboration and whose right side is an `'x` / `'z` fill (`assign n16[$bits(u.b8)-1:0] = 'x;`, at line 50) is refused at the MODULE HEADER's position (23:8) with PRE's late-width text, not at the assignment; PRE 86fa310d, fix H's reference and its round 3 alike
* cause (main's): a late Fill record at a continuous assignment keeps `cur_span`, which during module elaboration is the module header; the class of §5.2 Q-WEXTPOS (a store or record taking an enclosing construct's position) in a diagnostic
* note: the refusal itself is §3.b late-target-capture's (a legal design); this entry is its position
* status: OPEN

#### `over-max-width` — a computed part-select width above 2^20 bits is refused · **OPEN**
* symptom: a part-select width above 1048576 bits from bounds that are not two literals is E3009 (§4.5.601: `f[WP[71:40]:0]`, k2, k3, k5, d67, d6) while its literal twin `f[1048577:0]` runs and matches iverilog, sv2v and verilator below 2^24 (above 2^32 the oracles wrap or truncate: h08 iverilog `2f`, d6 all three `0`)
* fix: hand the decided width to the engine as the literal twin does, up to 2^24
* oracles: 3 oracles
* status: OPEN

#### `non-ansi-md-port` — a non-ANSI port declared with a multi-dimensional typedef is rejected · **OPEN**
* symptom: non-ANSI `input T a;` with a md typedef is E2002
* a `PortDecl` packed list is an hdl-ast SchemaHash re-pin, no format_version bump (precedent `1e1788df` `NetVarDecl.integral_typedef`; §5.2 row 70 does the same for `ParamDecl`)
* witness: cells s2.pn, sx.pn (all three run them)
* oracles: iverilog
* status: OPEN

#### `specify` — `specify` blocks are rejected by the parser · **OPEN**
* symptom: `specify` is E2002
* hoist `specparam`, discard path delays and timing checks behind a `ModuleItem` marker + an elaborate W3056 (the parser has no warning channel)
* oracles: iverilog
* status: OPEN

#### `case-inside-residue` — `case … inside` shapes the case-inside lowering still refuses · **OPEN**
* `case (e) inside` shapes refused by `case_inside.rs` `inside_refusal`: no-oracle (`$` bound, real, string, handle, call item), held (🆕 S (b), a string formal or string call, PROBE_CATALOG P5), over-refusals N1 (`**` item), N2 (`$signed(u4) + 1`)
* oracles: sv2v + verilator
* status: OPEN

#### `inside-name-use` — a design using `inside` as a name refuses every `case … inside` · **OPEN**
* a design using `inside` as a name refuses every `case … inside` (`api.rs::first_inside_name_use`)
* re-parse such a unit with case-inside off
* cross-unit needs a scope model
* E2002 where PRE ran: `inside == 4'd5:`, `inside.v`, `inside'(…)`
* oracles: iverilog `-g2005`
* status: OPEN (M)

#### `pkg-scoped-task` — a package-scoped task call `pk::t` as a statement is rejected · **OPEN**
* symptom: `pk::t` as a statement is E2002
* accept a scoped call target on a statement head, routed like the import
* oracles: verilator
* status: OPEN

#### `time-signed-param` — `parameter time signed` is rejected by the parser · **OPEN**
* symptom: `parameter time signed T` is E2002 (`hdl-parser/src/params.rs`)
* accept the qualifier and hand `kind_signedness` its bit
* oracles: 2 oracles
* status: OPEN
* witness (2026-11-05, Q-DECLTYPE S12 differential lens D-N2): a typedef alias bypasses the refusal: d1_time_signed_s_alias `typedef time signed al_t;` `al_t v;` `parameter al_t PA = -1;` `v = '1;` `$display("PA d=%0d b=%b n=%0d lt=%0d", PA, PA, $bits(PA), (PA < 0));`
  * PRE `PA d=18446744073709551615 b=1111111111111111111111111111111111111111111111111111111111111111 n=64 lt=0` at exit 0 (the variable `v` reads `AL d=-1 … lt=1`), iverilog, sv2v → iverilog and verilator `PA d=-1 b=1111111111111111111111111111111111111111111111111111111111111111 n=64 lt=1`
* note: the direct spelling `parameter time signed` is E2002, so the alias is a silent bypass of it (PRE 92805863 = POST)
* witness (2026-11-09, S1v plan probe): q1_trail_time `parameter time signed T = -1` (legal: A.2.2.1 `integer_atom_type [ signing ]`) PRE E2002, iverilog, sv2v → iverilog and verilator `A t=-1`
* note (2026-11-09, batch 1 lenses sound N1, diff N2): S1v-Q's integer-arm text prescribes `time signed` / `time unsigned`, which this E2002 then refuses: s2a `parameter time signed T = -1` PRE = POST `expected identifier, found keyword 'signed'`, iverilog = sv2v = verilator `A t=-1`
* s2b's first line prescribes `time unsigned` and its second, PRE's, refuses it; int_lead_time / int_trail_time the same (`parameter time signed P = 7`, the three tools `A p=7 lt=0 b=64`)
* source: local run log

#### `param-time-unsigned` — a signing keyword after `time` on a parameter is refused · **OPEN**
* witness (2026-11-05, Q-DECLTYPE premise judge round 2, k8_time_sign): `parameter time unsigned T1 = 5;` `$display("A t1=%0d", T1);`: PRE `t.sv:2:18: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'unsigned'` `t.sv:2:18: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ';', found keyword 'unsigned'` (exit 1), iverilog, sv2v → iverilog and verilator `A t1=5`
* note: legal: `time` is an `integer_atom_type`, which takes a signing (IEEE 1800-2017 A.2.2.1, ieee1800-2017.txt:4173-4193)
* note: PRE takes `int unsigned`, `integer unsigned` and `byte unsigned` (Q-PARAM2STATE's d41u note), so the `time` arm is the odd one
* status: OPEN
* source: local run log n3, local run log, o_k8_time_sign

#### `begin-keywords-version` — a `begin_keywords` version does not narrow the keyword set · **OPEN**
* symptom: vita applies the full keyword set under `` `begin_keywords "1364-2001"`` (`docs/manual/003_language-reference.md:203`), so a 1364 design that names a parameter `bit` is refused
* witness: s3a `parameter signed bit = -1` under `` `begin_keywords "1364-2001"``: PRE 7 error lines, S1v-Q one more first line naming `bit` a type keyword
* oracles: iverilog, sv2v → iverilog and verilator `A bit=-1`
* status: OPEN

#### `based-ws` — a space inside a based literal (`64'sh FFFF`) is a lexer error · **OPEN**
* symptom: `64'sh FFFF` is a lexer reject
* oracles: iverilog
* status: OPEN

#### `based-leading-underscore` — a based literal whose digits start with `_` (`16'h_dE_aD`) is accepted · **OPEN**
* symptom: a based literal whose value part starts with an underscore, `16'h_dE_aD`, is accepted and reads `dead`, where IEEE 1800-2017 §5.7.1 says "The underscore character (_) shall be legal anywhere in a number except as the first character" (ieee1800-2017.txt:3030) and A.8.7 spells `hex_value::= hex_digit { _ | hex_digit }`; PRE == POST (batch 5's differential lens, a21, no oracle line in the lens's reading; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: a21_xz_digits_underscores, `c = 16'h_dE_aD;` beside `8'b1x0z_1x0z`, `'hxz` and `1_000_000`: PRE rc 0 `A 1x0z1x0z xxxxzzzz dead 1000000 zz1x`
* oracles: iverilog 13.0 compile rc 2 `t.sv:4: syntax error` / `t.sv:4: error: Malformed statement`; sv2v rc 1 `t.sv:4:52: Parse error: unexpected token 'h_dE_aD' (Id_simple)`; verilator 5.054 --binary rc 0 runs `A 10001000 00000000 dead 1000000 zz1x` (it reads `16'h_dE_aD` as vita does)
* note: the lens filed it as no-oracle (iverilog and sv2v against verilator); IEEE's text decides it (owner, 2026-11-17: IEEE first where it says "shall"); §3.b based-ws is the white-space neighbour of the same literal reader
* oracles: iverilog + sv2v + hand-IEEE; verilator accepts
* status: OPEN

#### `tf-localparam` — `localparam` inside a task body is rejected · **OPEN**
* symptom: `localparam` in a task body is E2002 (§6.20)
* oracles: iverilog
* status: OPEN

#### `blk-automatic` — an `automatic` declaration in a block of a task body is rejected · **OPEN**
* symptom: `automatic int x` in a block of a task body is E2002
* oracles: 2 oracles
* status: OPEN

#### `tf-decl-lifetime` — a `static` declaration after a task header is rejected · **OPEN**
* symptom: `static int c = 0;` after `task t;` is E2002
* feed `d.lifetime`
* the same in a block or a `fork` of a task: `begin static int a = 7; ..` and `fork static int a = 7; ..` are E2002 "expected '=' or '<=' after lvalue, found keyword 'int'" (batch 10's landing docs, the same on batch 9's binary); verilator 5.054 runs both, iverilog 13.0 has no such declaration
* status: OPEN

#### `class-tf-port` — a class-typed task or function port is rejected · **OPEN**
* symptom: a class-typed tf-port is E2002
* accept a class name as a tf-port type
* oracles: 2 oracles
* status: OPEN

#### `R30-1` — a missing package gives seven unnamed parse errors · **OPEN**
* symptom: a missing package gives 7 E2002 lines, unnamed
* parse `IDENT::IDENT` as a type
* status: OPEN

#### `enum-label` — an enum label wider than its base skips its enum slot and truncates · **OPEN**
* `enum bit[3:0] {A=8'hFF}` skips the name's enum slot (`type_rec.rs` `enum_def`, the former `enum_defs`) and truncates (`const_lit`)
* widen `const_lit` or check at elaborate
* oracles: iverilog rejects
* status: OPEN

#### `md-packed-write` — nested part-select writes into multi-dimensional packed arrays · **OPEN**
* scope: md packed nested part-select write: ascending / non-zero-LSB leaf, genvar index, silent OOB
* corpus witnesses at the nested-lvalue refusal (`elaborate/src/lvalue.rs:577`, reached when `packed_lval.rs:345–370` declines): a variable element index plus a part-select (row-9 O7, `b[i][7:0] |= …`, EL2: verilator and sv2v `b=2211 u0=16 u1=27`) and a non-zero-LSB packed element plus a part-select in a continuous assign, an output actual or a port (row-9 O8, `[1:0][15:2]`, EL2 / EH1: all three `r=0018005 w=400002380001`)
* one funnel with `nested-lval-select`
* status: OPEN (§5.2 row 29)

#### `misc-parse` — parser odds: negative-LSB member select, generate `import`, `'{k:v}`, a panic · **OPEN**
* negative-LSB member sub-select, generate `import`, `'{k:v}`, a write-sentinel panic
* oracles: no oracle
* status: OPEN

#### `edge-event` — `@(edge clk)` is rejected by the parser · **OPEN**
* symptom: `@(edge clk)` is E2002
* union of both edges (§9.4.2)
* oracles: 2 oracles
* status: OPEN

#### `eh1-assert-on` — VeeR EH1 with `ASSERT_ON` stops at its concurrent properties · **OPEN**
* symptom: VeeR EH1 under its default `ASSERT_ON` parses past its deferred module-item assertions since §4.5.606 and stops at elaborate: 25 `E3009` in `dma_ctrl.sv`'s concurrent properties (`$past` argument must be a simple signal) and `veer.sv:998` (a sequence consequent must be a single bounded boolean sequence)
* measured on the row-9 workaround RTL with `snapshots/default`
* the EH1 corpus row runs `ASSERT_ON` off or needs these
* status: OPEN

#### `cover-immediate` — `cover` in a procedure is E2002 and at module level gets the assert message · **OPEN**
* symptom: `cover (c) stmt;`, `cover #0` and `cover final` are E2002 in a procedure, and as a module item they get the `assert`/`assume` message (`expected property after assert/assume at module level`)
* IEEE 1800-2017 §16.4 makes the deferred cover a module item too
* the procedural form first, then the item takes §4.5.606's desugar
* witness: no corpus witness
* status: OPEN

#### `assoc-typed-key-loud` — typed associative-array keys that stay refused by name · **OPEN**
* over a typed associative key (§4.5.616) these stay E3009 / E2002 by name: a 64-bit unsigned key (`longint unsigned`, `bit [63:0]`; the engine orders keys as signed i64 — an unsigned key domain is the §2 `[time]` line's fix) or one wider than 64 bits
* a struct, `enum bit [N]` (recorded `bit`, `layout_exact` false) or type-parameter key name
* a `foreach` over a key that is not 32-bit signed (the parser's desugar declares the index `integer`: k_b8 verilator `fe i=255 h=ff`)
* a `first`/`next`/`last`/`prev` variable of another type (verilator refuses it too, "Non-variable on LHS of built-in method")
* `item.index` over a `[string]` key in a `with` expression: `n = m.sum() with (item.index == "cd" ? item : 0);` is E3009, verilator 5.054 5 (batch 9's binary printed 0). A typed key's `item.index` and index locators, refused until batch 10, give the key (6aa2ce58)
* a whole-array copy between key types or between a typed and a keyword-atom key (c_copy_iu_int verilator `n=1 bm1=7`, reinterpreting the bits; cp_kw_signedatom `[int]` to `[int signed]`, two equivalent types, verilator `A n=1`, refused since round 3 because the keyword array holds its keys uncast)
* `%p` of a typed signed key (q6_fmtp_typed: the engine renders the stored i64, `'hfffffffffffffffe`, verilator `'hffe`; the key type does not reach `builtins::pattern`)
* a bare unbased unsized fill literal as a typed-key index (v_fill_self `m['1]`: one bit self-determined, or all ones by the cast, verilator `m k=ffffffff`, vita's own `32'('1)` `ffffffff`; no settled reading)
* a typedef name in brackets whose name the unit also uses otherwise (a parameter, localparam, genvar, port, enum label…: the parser's typedef table is keyed by bare name and does not see a shadowing value, so the scan fails closed to the size reading, `assoc_key.rs` `name_is_only_a_type`; l_genvar `[g]` beside `genvar g` E3009 where verilator keys it, a struct key and a type-parameter key the same; a use the scan cannot tell from a value's, `$bits(k_t)` (b1_bits) or a packed `k_t [1:0] pk;` (b1_packed_use), takes the size reading too, and so does every `parameter type P = T`, any same-named port, label or variable anywhere in the file, and every `typedef struct … s_t;` (the scan back from the name stops at a member's `;`) — loud with E3009 when no value of the name is visible, and silent where an outer value of it is (the §2 generate-typedef line); the cells r1 ran and the scan now refuses, as PRE did (row 20 round-2 differential, `cost/`), with verilator 5.052's raw output: c1 port name `%Error: Internal Error: t.sv:9:18:../V3Width.cpp:2692: Unlinked`; c2 enum label in another package `%Error: Internal Error: t.sv:9:16:../V3WidthCommit.cpp:119: ref to unhandled definition type CONST '32'h0'`; c3 `$bits(T)` `%Error: Internal Error: t.sv:7:16:../V3Width.cpp:2692: Unlinked`; c4 `T [1:0]` `n=1 e44=1 r=34`; c5 `parameter type` default `sub v=255` / `n=1 e44=1`; c9 variable in another module `n=1 e44=1 r=66`; c10 `$bits(T)` in a function `n=1 e44=1 r=66 sz=8`; c11 port in another file `%Error: Internal Error: t.sv:6:16:../V3Width.cpp:2692: Unlinked`; c13 parameter in another module `%Error: Internal Error: t.sv:8:16:../V3Width.cpp:2692: Unlinked`; l_genvar `n=1`; f_shadow_td `n=1 e44=1 e300=1 w=8`)
* note: two more loud follow-up candidates, both loud before row 20 too: `%p` of a signed typed key is refused even with no negative key (s3_fmtp `[int signed]` keys 5, 7: verilator `'{'h5:'h1, 'h7:'h2}`), and a copy between `[int]` and `[int signed]`, one index type for IEEE 1800-2017 §7.9.9, is refused (cp_kw_signedatom, verilator `A n=1`)
* oracles: verilator + hand-IEEE §7.8.4, §7.9.8
* status: OPEN

#### `parser-fold-shift-pow` — the parser's constant fold lacks `>>`, `<<` and `**` · **OPEN**
* symptom: the parser's constant fold has no `>>`, `<<` or `**` arm (`hdl-parser/src/expr_primary.rs:33` `try_const_index`,:656 `cw_eval`), so a struct member width over `top_pkg::TL_DBW = (TL_DW>>3)` or `2 ** WdrAw` is E2002
* the three arms in the fold's own domain, measured with a control twin on every reader of the parser's constant table (member widths, `const_locals`, enum labels, generate indices)
* oracles: iverilog and sv2v → iverilog `A mask=a op=5 bits=8`
* witness: row-9 R01a, every OpenTitan page
* status: OPEN (§5.2 row 23)

#### `member-subsel-named-bound` — a struct member part-select with named bounds, read or written · **OPEN**
* a packed-struct member part-select whose bounds name a constant is E2002 at parse (`cam[i].tag[NBLOAD_TAG_MSB:0]`, EL2 / EH1: all three `c=00110000 r=11`; `tl_i.a_address[RegAw-1:2]`, every OpenTitan page: all three `A o=fc`; the write side `h.a[P-1:0] = …`, `tl_sram_o.a_address[AccessSize-1:0] = …`: `A h=2d4`), and a member sub-select converted to an lvalue is E3009 `nested lvalue select (v1: single-level)` (`elaborate/src/lvalue.rs:572`) even with literal bounds: an output-port actual (`.dout(p.index[3:0])`, EH1: all three `p0=1011010 p1=0100101`), a task or function output actual, a gate output terminal (a split)
* cause: `hdl-parser/src/struct_sel.rs:724 / 877 / 915` `const_lit`
* fix: the read desugar marks a member's part-select and elaborate folds a named bound at the use and lowers a marked nested lvalue one level
* witness: row-9 T1, row-9 T2, row-9 R05, row-9 R13 (a symbolic layout's sub-select is ⑤ⓓ's row-9 R21)
* status: OPEN (§5.2 row 24)

#### `pattern-repl` — a replication `N{…}` inside an assignment pattern is rejected · **OPEN**
* symptom: a replication inside an assignment pattern (`'{NumRegs{0}}`, a header array parameter's default) is E2002 (`expected '}' closing an assignment pattern, found '{'`)
* the pattern parser takes `N{…}` (§10.9.1) and elaborate expands it by the folded count
* ⑤ⓒ's sibling
* oracles: verilator and sv2v → iverilog `A o=010101` (iverilog syntax error)
* witness: row-9 R06, seven OpenTitan pages
* status: OPEN (§5.2 row 35)

#### `typed-pattern-residue` — typed assignment patterns `T'{…}` beyond an unsigned packed struct · **OPEN**
* a typed assignment pattern `T'{…}` runs for an unsigned packed struct `T` (§4.5.609) and is refused by name (E2002) for: a `struct packed signed` `T`, where the oracles split wherever its sign is read (beside a signed `?:` arm verilator `e=00111`, sv2v → iverilog `e=11111`; `%0d` verilator `v=30`, sv2v → iverilog `v=-2`)
* a union (verilator `u=3`, sv2v refuses)
* an unpacked struct (verilator and sv2v → iverilog `A a=3 b=7`)
* an unpacked array (verilator `a0=1 a1=2`)
* a packed vector type (both `v=12`)
* a struct laid out per instance (both `r=01011`)
* a replicated `T'{N{e}}` (both `r=1010`, the untyped form is loud too)
* a `T` whose newest registration where the pattern stands — every typedef, unpacked record, type parameter and import of the name draws one number — is another kind of type, or an alias of such a name (x09 verilator and sv2v → iverilog `o=0003fffe b=17`; h01 `bits=16`, o46 `a=9 b=7`; the layout maps stay name-keyed, §2 struct-binding-by-name)
* a nested `'{…}` for a packed-union member (verilator and sv2v → iverilog `w=067`; §K7 union-member-pattern)
* a select after the pattern (`T'{…}[7:4]`, both refuse)
* oracles: iverilog has no typed-pattern syntax
* status: OPEN

#### `md-struct-member-select` — a member select after a two-level index into a packed struct array · **OPEN**
* symptom: a member select after a two-level index of a packed array of structs (`a[i][k].c`, adc_ctrl `adc_ctrl_core.sv:106`) is E2002 (`expected ')', found '.'`)
* ⑤ⓔ's sibling
* cause: `struct_sel.rs` takes the element chain to the struct element before the member
* all three `A o=101`
* witness: row-9 R23
* status: OPEN (§5.2 row 38)

#### `pkg-export` — a package `export p::name;` / `export *::*;` is rejected · **OPEN**
* symptom: a package `export p::name;` / `export *::*;` is E2002 (`expected module item, found '::'`; `spi_device_pkg.sv:425`)
* IEEE 1800-2017 §26.6 offers an imported name only when the package exports it
* parse it and add the exported imports to the package's offer by the origin its import arm records (one binding per key, §4.5.591)
* all three `A E=8 D=7`
* witness: row-9 R19
* status: OPEN (§5.2 row 39)

#### `typedef-packed-dims` — packed dimensions on a typedef'd type outside the composed forms · **OPEN**
* scope: packed dimensions on a typedef'd type outside the page half (§5.2 row 41's residue): composed for a variable or an ANSI port
* inside a package also for a member of a named packed struct, an alias, a parameter of the alias and an alias ANSI port (`structs/member_array.rs`), each with a packed struct element of the same package (or `pkg::name`), named by its own declaration, with no sign keyword, whose members are `logic`, `logic [N:0]`, such a vector name, or such structs one level down, and one `[hi:0]` dimension, and for a function return and an `input` formal with a `typedef logic [D:0]` base of the same package (D a decimal literal) and literal bounds
* a vector name that a packed struct or union in `$unit` or a wildcard-imported package also names is refused
* every other spelling is E2002 and names the form
* module and `$unit` scope keep `a simple chained typedef alias (adding packed dimensions to an aliased type is unsupported in v1)` (`hdl-parser/src/typedefs.rs:572–581`, `structs/mod.rs:45–83`) until row 68's bases, a composed md parameter outside a package until row 70 (PROBE_CATALOG §4.5.570's typedef'd-member row)
* oracles: iverilog and sv2v → iverilog `A v1.w=01 v2.r=10 bits=12`
* witness: row-9 R04 (row-9 R12, row-9 R18, row-9 R20)
* status: OPEN (§5.2 row 41)

#### `member-width-call` — a package struct member width that calls a constant function · **OPEN**
* symptom: a package struct member width over a constant function call (`top_racl_pkg`, `prim_util_pkg::vbits`, `otbn_pkg`) is E2002 (`struct member width must be a named integer type or a constant-literal range`; `typedefs.rs:761–778`)
* the package struct's record keeps the width as an expression spelled in the package's scoped names (`p::vbits(…)`), folded once by elaborate
* oracles: iverilog and sv2v → iverilog `A s=6 e=1 bits=4 L=3`
* witness: row-9 R01b
* status: OPEN (§5.2 row 43)

#### `cg-block-local` — a covergroup block local declared with an initializer is rejected · **DEFERRED**
* symptom: a covergroup-typed block-local declaration with an initializer (`cg_t cg = new;`, EL2 `el2_veer_lockstep_cov_if.sv:317`) is E2002 (`expected '=' or '<=' after lvalue`)
* oracles: verilator `ok`
* oracles: iverilog and sv2v cannot parse the covergroup: verilator + hand-IEEE (clause 19)
* witness: row-9 O2
* status: DEFERRED (§7 row 55)

#### `empty-param-list` — an empty parameter port list `#` is rejected · **DEFERRED**
* symptom: an empty parameter port list `module m #;` is E2002 (`expected identifier, found ')'`)
* IEEE 1800-2017 A.1.3 allows `#`
* oracles: verilator and sv2v `m ok` (iverilog syntax error)
* witness: row-9 O3
* status: DEFERRED (§7 row 56)

#### `anon-member-dims` — packed dimensions after an anonymous struct or union member body · **OPEN**
* symptom: packed dimensions after an anonymous struct or union member's body (`struct packed { logic q; logic e; } [1:0] a;`) are E2002 `packed dimensions on an anonymous member type are unsupported in v1`, in a package too, where the named twin `t [1:0] a;` of a packed struct now composes (outside a package the twin keeps §4.5.604's refusal)
* oracles: iverilog, sv2v → iverilog and verilator `A 10 1`
* the composition is §5.2 row 41's residue (row-9 R04)
* status: OPEN

#### `member-width-genvar` — a struct member width over a genvar in a generate-block typedef · **OPEN**
* symptom: a struct member width over a genvar in a generate-block typedef (`logic [g+1:0] x;`, reached through nested anonymous members in §4.5.604's review) is E2002 `struct member width must be a named integer type or a constant-literal range in v1`
* oracles: iverilog, sv2v → iverilog and verilator `G0 x=11 bits=3` / `G1 x=111 bits=4`
* status: OPEN

#### `anon-enum-member` — an anonymous `enum` as a struct member is rejected · **OPEN**
* symptom: an anonymous `enum` as a struct member (`enum logic [1:0] {IDLE, RUN, DONE} st;`) is E2002 `expected a net/var type in a struct/union member, found keyword 'enum'` (§4.5.604 took anonymous `struct packed` / `union packed` only)
* iverilog and sv2v → iverilog `E st=2 isrun=1 done=3 r=1010`, verilator refuses a label reference outside the struct (`Can't find definition of variable: 'RUN'`): an oracle split on label scope (IEEE 1800-2017 §6.19)
* status: OPEN

#### `sym-member-user-cast` — a cast in a symbolic struct member's range is refused · **OPEN**
* symptom: a member range over a header parameter that spells a cast is E2002 (`hdl-parser/src/sym_struct.rs:154` `names_an_overridable` has no arm for a user cast)
* witness: d2_usercast `parameter W = 4;` `typedef struct packed { logic [integer'(W) - 1: 0] a; logic [1:0] b; } s_t;` `s_t v;` `v = 6'b100111;` `$display("A bv=%0d ba=%0d va=%b", $bits(v), $bits(v.a), v.a);`
  * PRE `t.sv:3:27: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected struct member width must be a named integer type or a constant-literal range in v1 (a `[E:0]` range over a header parameter is laid out per instance), found identifier 's_t'`
  * iverilog, sv2v → iverilog and verilator `A bv=6 ba=4 va=1001`
* witness: l7_usersize_member the same with `logic [64'(W) - 1: 0] a;`: the same PRE error, the same three oracle lines
* oracles: 2 oracles
* status: OPEN
* source: local run log, l7_usersize_member

#### `empty-positional-argument` — an empty positional argument `f(1, 3)` is a parse error · **OPEN**
* symptom: LOUD: an empty positional argument of a call whose formals have defaults is E2002 at parse
* witness: c26_default_args `function automatic int f(input int a, input int b = 4, input int c = 10); return a * 100 + b * 10 + c; endfunction` with `f(1)`, `f(1, 2)`, `f(1, 3)`: PRE = POST rc 1 `t.sv:5:27: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected expression, found ','`
* oracles: iverilog and verilator `A 150 130 143`; sv2v `error: The function f has been called with missing/empty parameters.`
* note: batch 4 lens-diff, PRE = POST, not batch 4's
* status: OPEN

#### `gate-instance-array` — a primitive instance array (`and g[3:0] (...)`) is a parse error · **OPEN**
* symptom: an array of gate primitive instances, `and g[3:0] (v[3:0], a[3:0], b[3:0]);` (IEEE 1800-2017 §28.3.5, the range specification), is refused at parse with E2002; PRE == POST (batch 5's differential lens, i06; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: i06_x_prim_array, `logic [7:0] v; and g[3:0] (v[3:0], a[3:0], b[3:0]); always_comb v[0] = a[4];`: PRE rc 1, verbatim:
  * `t.sv:7:8: warning[VITA-W2004] W-PARSE-SELECT-BASE: a bit/part select here applies to an expression, not to a net or variable — IEEE 1800-2017 §11.5.1 allows one only on a variable reference (a name, possibly indexed or member-selected). vita accepts it; iverilog rejects every form of it and Verilator rejects a select on a parenthesised expression or on a literal. Assign the value to a variable first, then select from that`
  * `t.sv:7:8: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '(' before gate terminals, found '['`
  * `t.sv:7:8: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected expression, found '['`
  * `t.sv:7:14: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ')' after gate terminals, found '('`
  * `t.sv:7:14: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected gate needs an output and at least one input, found '('`
  * `t.sv:7:14: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ';' after gate instantiation, found '('`
  * `t.sv:7:14: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected module item, found '('`
* oracles: verilator 5.054 --binary rc 0, runs `A v=00000010 | B v=00000110` with `%Warning-MULTIDRIVEN: t.sv:6:15: Bit [0] of signal 'top.v' have multiple combinational drivers. This can cause performance degradation.`; iverilog 13.0 compile rc 2 on this witness's driver mix, not on the array: `t.sv:7: error: Variable 'v' cannot be driven by a primitive or continuous assignment with non-default strength.` / `t.sv:7: error: Failed to elaborate primitive output expression top.v['sd3:'sd0].` / `t.sv:8: sorry: constant selects in always_* processes are not fully supported (the process will be sensitive to all bits in 'a[7:0]').` / `2 error(s) during elaboration.`; sv2v → iverilog the same two errors on its output
* note: the witness also writes `v[0]` from an `always_comb` beside the gate output, a §6.5 pair (Q-MDRVMIX's shape), so a witness of the array alone is owed at the row's start; Q-MDRVMIX's fix premise judge 3 met the same refusal on `and g[1:0] (o, a, b);` ")
* oracles: verilator + hand-IEEE
* status: OPEN

#### `pkg-scoped-lvalue` — a package-scoped variable as a write target (`p::pv[3:0] =`) is a parse error · **OPEN**
* symptom: a write target spelled with a package scope, `p::pv[3:0] = …` in a procedure or `assign p::pv[3:0] = …`, is refused at parse with E2002, where IEEE 1800-2017 A.8.5 admits it (`variable_lvalue::= [ implicit_class_handle. | package_scope ] hierarchical_variable_identifier select`); PRE == POST (batch 5's differential lens, l30 and i47; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: l30_pkg_var_disjoint, `package p; logic [7:0] pv; endpackage` with `always_comb p::pv[3:0] = a[3:0]; initial p::pv[7:4] = 4'h5;`: PRE rc 1 `t.sv:7:16: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found '::'` / `t.sv:8:12: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found '::'`
  * oracles: verilator 5.054 --binary rc 0, runs `A v=01011010 | B v=01011111`; iverilog 13.0 compile rc 4 `t.sv:7: syntax error` / `t.sv:8: syntax error`; sv2v rc 1 `t.sv:7:20: Parse error: unexpected token '[' (Sym_brack_l)`
* witness: i47_x_pkg_var, `assign p::pv[3:0] = a[3:0]; always_comb p::pv[0] = b[0];`: PRE rc 1 `t.sv:7:11: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' in assign, found '::'` / `t.sv:7:11: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected expression, found '::'` / `t.sv:7:11: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ';', found '::'` / `t.sv:7:11: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected module item, found '::'` / `t.sv:8:16: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found '::'`
  * oracles: verilator 5.054 --binary rc 0 `%Warning-MULTIDRIVEN: t.sv:1:24: Bit [0] of signal 'p.pv' have multiple combinational drivers. This can cause performance degradation.`, runs `A v=00001011 | B v=00001110`; iverilog 13.0 compile rc 4 `t.sv:7: syntax error` / `t.sv:7: error: Syntax error in left side of continuous assignment.` / `t.sv:8: syntax error`; sv2v rc 1 `t.sv:7:11: Parse error: unexpected token '::' (Sym_colon_colon)`
* note: §3.b pkg-scoped-task is the call statement `pk::t`, a different parse arm; i47 also pairs a continuous and an `always_comb` write on `pv[0]` (an interface or package variable is outside Q-MDRVMIX's target set: its re-entry input (c))
* oracles: verilator + hand-IEEE (iverilog and sv2v refuse the spelling)
* status: OPEN

#### `class-param-signing` — a class value parameter with a `signed` keyword is a parse error · **OPEN**
* symptom: `class C #(parameter signed P = 1);` is refused E2002 `expected identifier, found keyword 'signed'` (and three follow-on E2002 lines); verilator 5.054 runs it `g=2`; iverilog 13.0 `t.sv:1: syntax error`; IEEE 1800-2017 §8.25 with §6.20.2's parameter declaration (a data type or implicit type with a signing) allows it; loud; PRE == POST (cell c40, local run log; batch 6's differential lens, local run log D4 G7;
* note: §5.2 Q-CLSPARAMTYPE holds a class parameter's dropped type, a neighbour
* status: OPEN

#### `let-decl-scopes` — a `let` declared outside a module body is refused · **OPEN**
* symptom: a `let` declaration is accepted as a module item only; in a package, an interface, a generate block, a `begin`-`end` block, a function body or `$unit` it is refused, where IEEE 1800-2017 §11.12 (with A.2.8 and A.1.11) allows it there; loud; PRE == POST (batch 6's differential lens, local run log D4 G8; §5.2 Q-LOSSYSPELL's U3, 4e6bf466;
* witness: c42_let_package: vita `error[VITA-E3009] E-ELAB-UNSUPPORTED: only parameters/typedefs/functions/tasks/variables are supported in a package body (v7/A2b-prereq) [in p]` then `t.sv:2:32: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: call to undeclared function `twice` [in t]`; verilator 5.054 `tw=8`; iverilog 13.0 `t.sv:1: syntax error`
* witness: c43_let_interface: vita `t.sv:2:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: this construct inside an interface are outside the MVP [in t.i]`; verilator `d=3`; iverilog `t.sv:1: sorry: let declarations (inc) are not currently supported.`
* witness: c44_let_generate: vita `t.sv:1:53: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: call to undeclared function `neg` [in t.g]`; verilator `n=-5`; iverilog sorry (§5.2 Q-SELNEIGH's Q-LETGENIGN is a generate-block `let` ignored where an outer variable has its name, another shape)
* witness: c45_let_block: vita `t.sv:1:29: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found identifier 'sq'`; verilator `sq=9`; iverilog `t.sv:1: syntax error`
* witness (§5.2 Q-LOSSYSPELL's U3, 4e6bf466, local run logs): a `let` in an automatic function body, vita `t.sv:2:35: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found identifier 'lf'`; a `let` in `$unit` (`let LU = 'x;` before the module), vita `t.sv:1:1: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected 'module', found identifier 'let'`, verilator runs it `A w=000000000000000000`, iverilog `t.sv:1: syntax error`
* note: §5.2 Q-LOSSYSPELL's `let_any` is set only by a `LetDecl` the parser builds, so these refused units read it false and reach no reader
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* status: OPEN

#### `signed-unbased-literal` — a signed unbased unsized literal (`'s1`, `'sx`) is accepted · **OPEN**
* symptom: `a = 'sx;` and `a = 's1;` are accepted and run (c58 `a=xxxxxxxx`, n06 `a=11111111`; local run log, MIN/n06_sx_literal), where IEEE 1800-2017 A.8.7 gives `unbased_unsized_literal::= '0 | '1 | 'z_or_x` with no sign; iverilog 13.0 `t.sv:1: syntax error` / `Malformed statement`; verilator 5.054 runs c58 `a=00000000`; an illegal text accepted; PRE == POST (batch 6's differential lens, local run log D4 G12;
* note: §5.2 Q-LOSSYSPELL counts `'sx` / `'sz` in `unsized_xz`, not as fills (its doc words)
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* status: OPEN

#### `gate-delay-based-literal` — a based literal as a gate delay (`#1'bx`) is accepted · **OPEN**
* symptom: `buf #1'bx b0 (w, a);` is accepted and runs `w=1` (cell c89, local run log), where IEEE 1800-2017 A.2.2.3 gives `delay_value::= unsigned_number | real_number | ps_identifier | time_literal | 1step` (a based literal is not one); iverilog 13.0 `t.sv:1: syntax error`; verilator 5.054 `%Error: t.sv:1:38: syntax error, unexpected INTEGER NUMBER, expecting '('`; an illegal text accepted; PRE == POST (batch 6's differential lens, local run log D4 G13;
* status: OPEN

#### `udp-unnamed-instance` — an unnamed UDP instance is a parse error · **OPEN**
* symptom: a UDP instance with no instance name (`pu (q, a, b);`) is refused E2002 `expected identifier, found '('`, where IEEE 1800-2017 §29.8 makes the name optional and iverilog 13.0 and verilator 5.054 run it `1 0`; loud; PRE == POST (cell v28, local run log; batch 6's differential lens round 2, local run log RG5; FI5)
* note: §5.2 Q-WEXTPOS's debug check H15v part (ii) (no connection starts at its item's start) rests on this refusal; the row that lifts it re-reads H15v (ii) first (Q-WEXTPOS.md)
* status: OPEN

#### `udp-ansi-header` — a UDP header with ANSI port declarations is a parse error · **OPEN**
* symptom: `primitive pu(output q, input a, input b);` is refused E2002 `expected identifier, found keyword 'output'`, where IEEE 1800-2017 §29.3.1 allows the ANSI form (`udp_ansi_declaration`) and verilator 5.054 runs it `10`; loud; PRE == POST (cell n11, local run log; batch 6's differential lens round 2, local run log RG5; FI5)
* status: OPEN

#### `module-const-decl` — a module-level `const` declaration is a parse error · **OPEN**
* symptom: `const logic [3:0] c = 'z;` as a module item is refused E2002 `t.sv:2:9: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'logic'`, where IEEE 1800-2017 §6.20.6 allows a `const` variable there and iverilog 13.0 runs it `zzzz xxxx`; loud; PRE == POST (cell f66, local run log; batch 6's differential lens round 2, local run log RG5; FI5)
* note: §3.b tf-decl-lifetime holds only a `static` declaration after a task header
* status: OPEN

#### `var-type-op-decl` — a declaration typed by the type operator (`var type(a) b`) is refused · **OPEN**
* symptom: `var type(a) b = 'x;` in a procedural block is refused E2002 `t.sv:3:21: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found identifier 'type'`, where IEEE 1800-2017 §6.23 allows a type operator as a data type and verilator 5.054 runs it `000000 6` (iverilog 13.0 `t.sv:3: syntax error`); loud; PRE == POST (cell s17, local run log; batch 6's differential lens round 2, local run log RG5; FI5)
* status: OPEN

#### `for-header-lists` — a `for` header with a list or an empty step is a parse error · **OPEN**
* symptom: a `for` header with two initializers or two steps (`for (int i = 0, j = 0;..)`, `for (i = 0, j = 0; i < 1; i++, x =..)`) is E2002 "expected ';' after for-init, found ','", and an empty step (`for (logic [31:0] lv = '0; cp !== lv;) cp = lv;`) is a parse error "expected identifier, found ')'", where IEEE 1800-2017 §12.7.1 (A.6.8, l.13976 and l.13980-13985: `for ( [ for_initialization ]; [ expression ]; [ for_step ])`, `for_initialization::= list_of_variable_assignments | for_variable_declaration {, for_variable_declaration }`, `for_step::= for_step_assignment {, for_step_assignment }`) makes all three legal; loud; PRE == POST (batch 6's soundness lens round 3, local run log N-2, cells/g01's first two versions; differential lens round 3, local run log O3, cells local run log, s_S7_65_0: "both oracles run it")
* note: the manual states the limit (003, the `for` row: "Exactly one init and one step; a comma list is a parse error."); an empty step is not in that sentence
* status: OPEN

#### `override-sysfn-value` — a system-function override whose value does not fold is refused · **OPEN**
* symptom: a sysfunc override whose value does not fold is loud (`override_self_value`)
* give the value channel the concat, data-object select and dimension-query folds
* oracles: 2 oracles
* status: OPEN

#### `override-bits-asc` — `$bits` of an ascending package constant does not fold · **OPEN**
* symptom: `$bits(pk::PA)` of an ascending package constant is E3009 (`const_eval_in_scope`)
* oracles: 2 oracles
* status: OPEN

#### `override-concat-name` — a concatenation of package names as an override does not fold · **OPEN**
* symptom: `#(.P({pk::PA}))` is E3009
* census the concat accept set
* oracles: 2 oracles
* status: OPEN

#### `§3.3` — a wide `localparam` part-select inside a concatenation does not fold · **OPEN**
* wide `localparam` part-select fold `{A[127:64], 64'h0}`
* oracles: iverilog
* status: OPEN

#### `real-fold` — real `localparam` arithmetic does not fold · **OPEN**
* symptom: real `localparam` arithmetic is E3009 (i64-only `const_eval_in_scope`)
* oracles: iverilog
* status: OPEN

#### `xz-fill-param` — x / z bits in a parameter value or override are lost · **OPEN**
* `P = 'x` and `#(.P(4'b1x00))` lose the x (`fill_to_i64`)
* oracles: 2 oracles
* status: OPEN

#### `string-default-numeric-override` — a numeric override of a string-default parameter is refused · **OPEN**
* symptom: a numeric override of a string default is E3002 (`bind_one_param`)
* keyword on `ParamDecl` = bump
* oracles: 2 oracles
* status: OPEN

#### `string-const-operand` — a string literal operand in the integer constant fold is refused · **OPEN**
* symptom: a string literal in the i64 walk is E3009
* add the arm, census consumers
* oracles: 2 oracles
* status: OPEN

#### `real-int-overflow` — a real constant too large for an `int` parameter is refused · **OPEN**
* symptom: `localparam int A = 1e20;` is E3009 (`real_round_to_i64`)
* oracles: 2 oracles
* status: OPEN

#### `wide-untyped-consumer` — an untyped parameter copied from a parameter wider than 64 bits · **OPEN**
* symptom: untyped `Q = P` over >64-bit `P` is E3009
* `fold_self_bits`
* oracles: 2 oracles
* witness (batch 4 lens-diff): a17_untyped_wide_ovr `module c #(parameter P = 1); localparam Q = P;` under `.P(100'h1_0000_0000_0000_0000_0005)`, and h08_wide_untyped_lp_chain `localparam Q = P; localparam R = Q + 1;` over a 100-bit `P`: PRE = POST rc 1 ``parameter `Q` value is not a foldable constant expression``
* a17: iverilog and verilator `A bP=100 bQ=100 P=0000100000000000000000005`, sv2v → iverilog `A bP=32 bQ=32 P=0000100000000000000000005`; h08: iverilog `A 100 101 00000100000000000000000006`, verilator `A 100 100 0000100000000000000000006`, sv2v → iverilog `A 100 82 100000000000000000006`
* status: OPEN

#### `override-signing-operand` — a `$signed` division as a parameter override does not fold · **OPEN**
* symptom: `$signed(H0) / 8'sd3` as an override is E3009
* oracles: 2 oracles
* status: OPEN

#### `real-param-hier` — a hierarchical read of a real parameter is refused · **OPEN**
* symptom: `u.P` of a real parameter is E3010 (`hier_params` is i64)
* carry the real value to the hierarchical read
* oracles: 2 oracles
* status: OPEN

#### `compound-==?` — constant-fold residue of the wildcard equality `==?` · **OPEN**
* `==?` fold residue (unsized x/z, negative LHS, hierarchical operand width)
* status: OPEN

#### `defparam-iface` — `defparam` onto an interface instance matches nothing · **OPEN**
* `defparam` onto an interface instance matches nothing (`iface_inst.rs`)
* merge `defparams.remove(path)` into the canonical binder
* oracles: 2 oracles
* status: OPEN

#### `neg-ascending` — an ascending negative range `[-33:-2]` gives `$bits` 1 · **OPEN**
* `reg [-33:-2]` gives `$bits` 1 (`array_geom.rs` `allow_neg_lsb`)
* oracles: iverilog
* status: OPEN

#### `neg-bound-part` — a part select with negative bounds is blocked · **OPEN**
* negative-bound `[msb:lsb]` part select blocked (`const_bound_signed`)
* oracles: verilator
* status: OPEN

#### `neg-elem-bound` — a negative packed range on a queue element clamps · **OPEN**
* `logic [-3:0] q[$]` clamps (`elaborate_netvar_decl_inner`)
* oracles: verilator
* status: OPEN

#### `mdrv-partial` — the multidriver check ignores partial writes · **RECORD**
* the multidriver check ignores partial writes (`stmt_writes_whole_ident`)
* Rule D too: `assign y = {a, a}; always @* y[0] = b;` runs `y=11` (iverilog "Cannot perform procedural assignment to bit select", verilator MULTIDRIVEN), two `assign y[0]` on an unpacked element run `y0=5` (iverilog multiple drivers, verilator MULTIDRIVEN)
* xcelium unmeasured
* note (2026-11-16): the partial and mixed pairs on a packed variable are §5.2 Q-MDRVMIX's (planned that day; built 2026-11-17 on the batch 5 branch, §4.5.648: rule X C1 0da863d1, rule Y C2 92579c89, both E3001), reading §5.2 Q-WREXT's view; the `always_ff` / `always_latch` pairs, unpacked words and continuous × continuous stay out there (Q-MDRVMIX.md)
* witness (2026-11-16, the other direction, Q-MDRVMIX's matrix, FALSE-LOUD, local run log): `logic [7:0] v = 8'h5A; always_comb v[3:0] = ~s[3:0];`: PRE rc 1 `t.sv:4:3: error[VITA-E3001] E-ELAB-MULTIDRIVER: variable `v` has a declaration initializer AND is written by `always_comb`, which is two drivers on one variable (IEEE §9.2.2.2) — drop the initializer or the `always_comb` write [in t]`: Rule A counts a partial `always_comb` write against an initializer
  * oracles: iverilog, verilator 5.054 and sv2v → iverilog run `A v=01011010` `B v=01010011`, verilator `--lint-only -Wall` no line; the matrix's IEEE label "unspecified" (§9.2.2.2 restricts writes by another process; an initializer is not a process)
* note (2026-11-17, §4.5.648): what Q-MDRVMIX left out is filed apart: the `always_ff` / `always_latch` pairs §3.b mdrv-ff-latch-pairs (open, undecided), a run-time index §3.b mdrv-runtime-prefix, atom and type-parameter kinds §3.b mdrv-target-kinds, writes through a subroutine §3.b mdrv-subroutine-sides, `final` and deferred actions §3.b mdrv-unlisted-writers, an input-port net §3.b proc-write-input-net, unpacked words §5.2 Q-ARRWORDMD, a clocking drive §3.b mdrv-ca-call
* note (2026-11-17, Q-MDRVMIX's park): Q-MDRVMIX is parked behind §5.2 Q-WEXTPOS and its two rules are pulled out of batch 5 (a33df0e0), so on the tree the partial and mixed pairs on a packed variable run as before (this entry's PRE text); the entries the line above names stay filed, each saying so in its first status line
* status: RECORD
* note (2026-11-20, second park): §5.2 Q-MDRVMIX was built again in batch 6 (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the widening) and pulled out by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of it is in `crates/`, so the lines above that say so for 2026-11-17 hold again

#### `mdrv-ca-force` — `force` over a variable's continuous `assign` is no second driver · **RECORD**
* `force` over a variable's continuous `assign` is not a Rule D writer (`ProcWrites::ExceptForce`, IEEE §10.6.2)
* oracles: iverilog and verilator run it `y=1 y=0 y=1 y=0` = vita
* status: RECORD

#### `mdrv-ca-call` — task-body, hierarchical and system-task writes escape the multidriver rule · **OPEN**
* Rule D reads lvalues only: a task-body write (`task wt; y = 0; endtask` + `initial wt;` beside `assign y = a;`, `y=1 y=0`) and a hierarchical write (`u.y = 0;` onto a child's `assign y = a;`) run
* oracles: iverilog rejects both, verilator runs both
* a system task's output argument is no writer either (`void'($sscanf("5", "%h", y));` beside `assign y = 4'h3;` prints `y=5`; iverilog run-time `$sscanf argument 3 (a vpiNet) is not assignable.`)
* a clocking-block output drive is no writer either (2026-11-17, §4.5.648; local run log block 7, L3): k3_clocking_out, `clocking cb @(posedge clk); output v; endclocking` and `cb.v <= 8'hff;` beside `always_comb v[3:0] = a;`: PRE rc 0 `A v=11111111`, `simulation ended (Finish) at time 4`, `errors=0 warnings=1 notes=0`, and POST 92579c89 the same (quiet pin in `crates/cli/tests/mdrv_mix_pins.rs`); iverilog 13.0 -g2012 compile rc=4 `t.sv:2: syntax error` / `t.sv:2: error: Invalid module item.`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=11110101`; IEEE 1800-2017 §14.16 (txt:15655-15657) "Clocking block outputs (output or inout) are used to drive values onto their corresponding signals", §9.2.2.2 (txt:9036-9038)
  * the drive reaches the signal through `clocking_outputs` (`elaborate/src/wext.rs:49-50` names it among Q-WREXT's OUT channels); the view records only `t.__clkout_cb_v` (no declaration fact) and no write of `t.v`, so §5.2 Q-MDRVMIX's rule Y does not see it
* note (2026-11-17, Q-MDRVMIX's park): rule Y is not on main (Q-MDRVMIX parked, its commits pulled by a33df0e0, the quiet pin gone with `mdrv_mix_pins.rs`); the tree runs k3_clocking_out as PRE does, rc 0 `A v=11111111`, and the line above stands as what the rule left out when it returns
* carry `call_body_writes_whole`, the hierarchical lvalue and the system-task destinations into `cont_assign_var_conflict`
* oracles: iverilog + IEEE §6.5
* status: OPEN
* note (2026-11-20, second park): §5.2 Q-MDRVMIX was built again in batch 6 (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the widening) and pulled out by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of it is in `crates/`, so the lines above that say so for 2026-11-17 hold again

#### `mdrv-ca-port` — port, generate-block and interface drivers escape the multidriver rule · **OPEN**
* Rule D is module-scope lvalues only: an instance output bound to the variable (`m u (.o(y)); assign y = a;`), a generate-block `assign` (`if (1) begin: g assign y = ~a; end`) and an interface body with two `assign`s each print `y=x`
* oracles: iverilog "Variable 'y' cannot have multiple drivers.", verilator MULTIDRIVEN
* a UDP instance output (`u_and g (y, a, b); assign y = c;`, a `ModuleItem::Instance`, while a built-in gate is a desugared `ContAssign` Rule D counts) prints `y=x` (iverilog "Variable 'y' cannot have multiple drivers.", verilator `y=1`, sv2v cannot parse `primitive`)
* witness (2026-11-16, §5.2 Q-MDRVMIX's grounding C2, local run log): `logic [7:0] v; assign v = s[7:0]; drvw #(8) uB (.i(~s[7:0]),.o(v));`: PRE cdf0c457 rc 0 `A v=xxxxxxxx` `B v=xxxxxxxx`
  * oracles: iverilog 13.0 `t.sv:7: error: Variable 'v' cannot have multiple drivers.`, `t.sv:7: error: Output port expression must support a continuous assignment.`; verilator 5.054 `%Warning-MULTIDRIVEN: t.sv:2:75: Bits [7:0] of signal 't.uB.o' have multiple combinational drivers. This can cause performance degradation.`, runs `A v=01011010` `B v=11000011`; sv2v → iverilog `A v=xxxxxxxx` `B v=xxxxxxxx`
* witness (m_a_port_port_ww, two instance outputs on one `logic [7:0] v`): PRE rc 0 `A v=xxxxxxxx` `B v=xxxxxxxx`; iverilog the same two errors at t.sv:7; verilator `%Warning-MULTIDRIVEN: t.sv:2:75: Bits [7:0] of signal 't.uA.o' have multiple combinational drivers. This can cause performance degradation.`, runs `A v=10100101` `B v=00111100`; sv2v → iverilog `A v=xxxxxxxx` `B v=xxxxxxxx`
* note: the x is a wire's resolution on a variable: `check_whole_net_multidriver` (`elaborate/src/netdecl.rs:20-24`) reads "a net all of whose cont-assign drivers are WHOLE-NET and non-delayed is RESOLVED by 4-state wire resolution at settle time (the sim-engine `md_nets`)... (On a VARIABLE it is not legal, IEEE 1800 §6.5: `multidriver.rs` Rule D has already reported a module-scope one, before lowering.)", and Rule D does not count a port connection (the first line above), so the variable's drivers are resolved by `md_nets` (`sim-engine/src/sched/mod.rs:486-493`, "kind 0=WIRE (z yields; equal keeps; conflict→x)")
* count port bindings and per-scope drivers on the elaborated net
* oracles: 2 oracles
* status: OPEN

#### `mdrv-ca-array` — a whole-array `assign` beside another writer gets the wrong error code · **RECORD**
* symptom: an unpacked array's whole-array `assign` beside another writer is E3009 (`cont_array.rs` sole-writer check), not E3001
* Rule D skips unpacked variables
* oracles: both oracles reject
* status: RECORD

#### `mdrv-shadow-scope` — a same-named block local hides a whole process from the multidriver check · **OPEN**
* the multidriver shadow guard skips a whole PROCESS when any block in it declares a local of the variable's name (`declares_local_named`, Rules A, B and D), so the process's real writes outside that block go uncounted: `assign y = 4'h1;` + `initial begin y = 4'h2; begin: inner logic [3:0] y; y = 4'h3; end … end` prints `y=2`, a `fork` whose sibling branch declares `y` prints `y=7`, and `always @* begin y = b; assert (…) else begin logic [7:0] y; y = '0; end end` prints `y=11` (sv2v → iverilog and verilator `y=22`)
* oracles: iverilog "Cannot perform procedural assignment to variable 'y' because it is also continuously assigned." on all three, verilator CONTASSINIT / MULTIDRIVEN
* scope the guard to the declaring block (writes outside it count)
* oracles: 2 oracles
* status: OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (1), the block-local flatten); the fix is that row's plan

#### `mdrv-gen-region` — a bare `generate` region is skipped by the multidriver check · **OPEN**
* a bare `generate … endgenerate` region is skipped like a generate block by Rules A, B and D, though IEEE 1800 §27.3 gives the region no scope: `generate assign y = 4'h5; endgenerate` + `initial y = 4'h0;` prints `y=0` (iverilog "Cannot perform procedural assignment …", verilator `%Error-CONTASSINIT`), `generate assign y = 4'h1; endgenerate` + `assign y = 4'h2;` prints `y=X` (iverilog "Variable 'y' cannot have multiple drivers.")
* walk the region's items as module items in `check_multidriver_processes`
* oracles: 2 oracles
* status: OPEN

#### `decl-var-net-kw` — `wire logic`, `var` declarations, drive strengths and `alias` are rejected · **OPEN**
* symptom: `wire logic y;`, `var logic [3:0] y;`, `output var logic [3:0] y`, `output wire logic [3:0] y` and a drive strength on `assign` (`assign (weak0, weak1) y = b;` on a `wire`) are E2002
* oracles: iverilog, verilator and sv2v → iverilog run each (`y=1`, `w=1`, `w=1`, `w=1`, `y=0`)
* `alias a = b;` and `assign p::v = …;` are E2002 too, run by verilator only (iverilog and sv2v syntax errors)
* the typedef spellings `wire s_t w`, `wire q::ps_t w`, `wire T w` are E2002 too (the row-18 matrix's net lane, 12 cells, all three oracles run them; no census page)
* oracles: 3 oracles
* witness (Q-CONSTSELLSB park, local run log): c3_var_module, `var logic [3:0] t;` at module scope and `t = 4'd5;`: PRE rc 1 ``t.sv:2:7: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'logic'`` and three more E2002 lines
  * oracles: iverilog and verilator `V t=0101`
* witness: in a function body, c3_var_zero `var logic [3:0] t;` and c3_var_shift `var logic [5:2] t;` in a constant function, c3_var_runtime and c3_var_first called at run time: PRE rc 1 ``expected '=' or '<=' after lvalue, found keyword 'logic'`` on each
  * oracles: iverilog and verilator `V P=00000101` (c3_var_zero), `V P=00000011` (c3_var_shift), `V r=00000101` (c3_var_runtime, c3_var_first)
* witness (2026-11-16, §5.2 Q-MDRVMIX's grounding C3, local run log): `module mi (input var logic [7:0] v, input logic [7:0] s, input logic clk);`: PRE rc 1 `t.sv:2:22: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ')', found keyword 'logic'` and six more E2002 lines (errors=7); the matrix's 8 m_p_invar_* cells stop here, before any driver rule
  * oracles (the cell also writes the input with `always_comb v[3:0] = ~s[3:0];`, illegal for that reason): iverilog runs `A v=00001010` `B v=00000011`; verilator `%Error-ASSIGNIN: t.sv:3:15: Assigning to input/const variable: 'v'`; sv2v → iverilog `s2v.v:13: error: 'v['sd3:'sd0]' is not a valid l-value for a procedural assignment.`
* status: OPEN

#### `mdrv-assert-local` — a local in an assertion action block is flattened onto the module variable · **OPEN**
* symptom: a local declared in an assertion's action block is flattened onto the module variable by bare name: `always_comb x = a;` + `a1: assert property (@(posedge clk) 1'b0) else begin logic [7:0] x; x = '0; end` is a false E3001 (Rule B; verilator and sv2v → iverilog `A1 x=11 A0 x=22`), its `always @*` twin prints `A1 x=00` (verilator `x=11`), and beside `assign x = a;` an `always @(x)` sees `[1] chg x=5a` and a deferred action's `$display` of the local prints `L x=11` (verilator none / `L x=5a`)
* scope the action-block local, then pass `true` from Rules A and B (`declares_local_named`)
* a deferred action's local read by `$bits(x[1])` reads the module's `x` (procedural `assert final (0) else begin logic [3:0][7:0] x; … end`: 1, Verilator 8)
* the module-item form refuses a declaring action block since §4.5.606
* pins: pins in `cont_assign_variable_drivers.rs`
* oracles: 2 oracles
* status: OPEN
* note (2026-11-20): the root, a concurrent assertion's action-block local bound to the module variable of its name, is filed as §2 assert-action-local, and the class is §5.2 Q-SCOPEBIND's (door (1)), which this entry waits on

#### `cont-var-partial` — a continuous `assign` to part of a non-`logic` variable is refused · **OPEN**
* a continuous `assign` to part of a variable that is not `logic` stays E3018 (§4.5.600, `cont_var.rs` `cont_var_cover`): a part select or member (`reg [3:0] r; assign r[1:0] = a;`, iverilog `r=zz10`; `assign d.a = v;` on a 2-state struct, `d=1010`), disjoint parts covering it (`r[1:0]` + `r[3:2]`, iverilog and verilator `r=0110`), some elements of an array (`10 zz`; an `int` element `16 z`), a multi-dimensional array's elements (the flattened index's bounds guard does not fold; iverilog `0 1 1 2`), one element continuous beside another procedural (`10 55`)
* note: IEEE §6.5 allows each
* witness: the undriven part reads `z` in iverilog (even in an `int` element), `x` in vita's `logic` twin, `0` in verilator
* oracles: covering shapes 2 oracles
* note (2026-11-16): §5.2 Q-WREXT's view records each writer's extent; `other_writers` (`cont_array.rs:346`) stays net-granular until its re-point (Q-WREXT.md, not built)
* witness (2026-11-16, §5.2 Q-MDRVMIX's matrix, FALSE-LOUD, local run log): m_k_b8_ca_ca_ppd, `bit [7:0] v; assign v[7:4] = s[3:0]; assign v[3:0] = ~s[3:0];` and m_k_r8_ca_ca_ppd (`reg [7:0] v`, the same two `assign`s): PRE cdf0c457 rc 1 `t.sv:5:3: error[VITA-E3018] E-ELAB-LVALUE-KIND: a continuous `assign` drives only part of variable `t.v`; v1 keeps a continuous `assign` to a variable that is not `logic` only when the `assign`s drive all of it — the whole variable, or every element of an unpacked array once, at a constant index [in t]`
  * oracles: iverilog, verilator 5.054 and sv2v → iverilog `A v=01011010` `B v=11000011`
* witness (the matrix, FALSE-LOUD): m_k_b8_ca_acomb_ppd, m_k_b8_ca_aff_ppd, m_k_b8_ca_init_ppd and m_k_r8_ca_acomb_ppd (`assign v[7:4] = s[3:0];` beside a procedural write of `v[3:0]`): PRE rc 1 `t.sv:5:3: error[VITA-E3018] E-ELAB-LVALUE-KIND: variable `t.v` is driven by a continuous `assign` and also written by a procedural assignment (or a declaration initializer); a variable driven by a continuous assignment takes no other writer (IEEE 1800 §6.5, §10.3.2) — keep one writer [in t]`; m_k_b8_ca_port_ppd (`drvw #(4) uB (.i(~s[3:0]),.o(v[3:0]));`) `t.sv:6:3: error[VITA-E3018] E-ELAB-LVALUE-KIND: variable `t.v` is driven by a continuous `assign` and also written by a port connection; a variable driven by a continuous assignment takes no other writer (IEEE 1800 §6.5, §10.3.2) — keep one writer [in t]`
  * oracles: all three run each, `A v=01011010` `B v=11000011` (m_k_b8_ca_init_ppd `B v=11001010`)
* witness (the matrix, value-wrong, the undriven part of a `logic` variable with disjoint continuous `assign`s): m_o_ca_ca_bbd PRE rc 0 `A v=xxxxx01x; B v=xxxxx10x`, iverilog = sv2v `A v=zzzzz01z; B v=zzzzz10z`, verilator `A v=00000010; B v=00000100`; m_o_ca_ca_mpd (struct members) PRE `A v=1001xxxx; B v=1100xxxx`, iverilog = sv2v `A v=1001zzzz; B v=1100zzzz`, verilator `A v=10010000; B v=11000000`
  * the same split on m_o_ca_ca_eds, m_o_ca_ca_egd and m_o_ca_ca_eps (unpacked elements: PRE `v0=xxxxxxxx`, iverilog = sv2v `v0=zzzzzzzz`, verilator `v0=00000000` on the undriven word), m_o_ca_ca_ped (packed elements: PRE `A v=xxxxxxxx0101101010100101xxxxxxxx`, iverilog = sv2v `A v=zzzzzzzz0101101010100101zzzzzzzz`) and m_o_ca_ca_asd (array-of-struct members: PRE `A v=1010xxxx0101xxxx`, iverilog = sv2v `A v=1010zzzz0101zzzz`)
* note (2026-11-17): `other_writers`' re-point onto the view is hosted by §5.2 Q-MDCONSTOFF (one host for the three checkers)
* status: OPEN

#### `cont-var-force` — `force` / `release` over a continuous `assign` to a non-`logic` variable · **OPEN**
* symptom: a `force` / `release` over a continuous `assign` to a variable that is not `logic` stays E3018: `other_writers` (`cont_array.rs`) counts it as a writer
* IEEE §10.6.2 allows it
* witness: iverilog and verilator run `assign y = a;` + `force y = 0; … release y;` `y=1 y=0 y=1 y=0`, as vita runs the `logic` twin (mdrv-ca-force)
* a `bit` variable the same (Q-RELDELAY r2 lens-diff D07, a delayed concatenation `{bv, z}` with a force on `bv`, and D7 D07d, a whole `assign bv = a;` with a force: E3018, iverilog = verilator `bv=10`; the `logic` twin D07c runs)
* oracles: 2 oracles
* status: OPEN

#### `mdrv-ca-hier` — a hierarchical continuous `assign` to a variable is never a recorded driver · **OPEN**
* a hierarchical continuous `assign` to a variable is never a recorded driver: its lvalue is a deferred placeholder when `cont_var.rs` records (`cont_var_kind` false) and Rule D reads module-scope names, so `assign u.r = a;` beside the child's `initial r = 8'h22;` (p24) and an upward `assign top.r = a;` beside `initial r = …` (p25) print `r=22` at exit 0
* iverilog "Variable 'r' cannot be driven by a continuous assignment/module or continuous assignment with non-default strength." / "Cannot perform procedural assignment to variable 'r' because it is also continuously assigned."
* record the row after `resolve_deferred_hier_write`
* oracles: iverilog
* status: OPEN

#### `cont-var-gate` — a built-in gate driving a non-`logic` variable is refused · **SPLIT**
* symptom: a built-in gate's output on a variable that is not `logic` stays E3018 (§4.5.600, `cont_var.rs`): IEEE §10.3.2 allows a variable one primitive output
* iverilog 13.0 and sv2v → iverilog refuse it ("Variable 'y' cannot be driven by a primitive or continuous assignment with non-default strength."), verilator runs `and g(y, a, b);` on `reg y` `y=1` / `y=0`, as vita runs the `logic` twin
* oracles: no 4-state tool
* status: SPLIT

#### `cont-var-string` — a continuous `assign` to a `string` or class handle is refused · **SPLIT**
* symptom: a continuous `assign` to a `string` or a class handle stays E3018 (`check_lvalue_kind`): `string v; assign v = a ? "ab": "c";` iverilog prints one byte, 0x01 then a space (`%s` after `a = 0`, then `a = 1`), verilator `c` / `ab`
* a class handle `assign b = a;` aborts iverilog (`vvp_fun_bufz: recv_object(...) not implemented`)
* status: SPLIT

#### `mdrv-hier-actual` — a hierarchical task call in `always_comb` is a false multidriver error · **OPEN**
* symptom: `always_comb u.ts(src)` is a false E3001 (Rule A `Unknown`)
* resolve the callee's formals through the instance's module
* oracles: 2 oracles
* status: OPEN

#### `mdrv-runtime-prefix` — a run-time select beside another writer of a variable is not refused · **OPEN**
* status (2026-11-17, park): the rule this entry is a residue of is not on main: §5.2 Q-MDRVMIX was parked on 2026-11-17 and its two commits pulled out of batch 5 (a33df0e0), so `mdrv_mix_pins.rs` and its quiet pins are gone and the lines below that say "POST 92579c89" or "quiet pin" record the build that was pulled; it is a residue of rules X and Y; the tree runs the witness as PRE does: p7_loopidx rc 0 `A v=10110100`, k4_loop_comb_ff rc 0 `A v=11000101`; the entry stays filed for Q-MDRVMIX's re-plan
* status (2026-11-20, second park): §5.2 Q-MDRVMIX was built again on the batch 6 integration branch over §5.2 Q-WEXTPOS (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the owner's widening to `always_ff` / `always_latch` pairs and D-WW) and pulled out of it by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of the row is in `crates/` on main or on the batch 6 branch, so the tree runs this entry's witnesses as the status line above says; the entry is open as filed and returns with Q-MDRVMIX
* symptom: a select with a run-time index (`v[i]` with a loop index) beside another writer of the same variable runs at rc 0: §5.2 Q-MDRVMIX's rules X and Y compare decided extents only, and Q-WREXT's view gives a run-time select `Undecided` (an offset the kernel does not read), which never compares (filed 2026-11-17, §4.5.648; local run log block 1, R-RT)
* witness: p7_loopidx, `assign v[0] = a[7];` beside `always_comb for (int i = 1; i < 8; i++) v[i] = a[i-1];`: PRE rc 0 `A v=10110100`, `simulation ended (Finish) at time 1`, `errors=0 warnings=1 notes=0`; POST 92579c89 prints the same (quiet pin p7_loopidx, `crates/cli/tests/mdrv_mix_pins.rs`)
  * oracles: iverilog 13.0 -g2012 compile rc=1 (an ERROR): `t.sv:3: error: Cannot perform procedural assignment to bit select 'v[i]' because it is also continuously assigned.` / `1 error(s) during elaboration.`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=10110100`
* witness: k4_loop_comb_ff, `always_comb for (int i = 0; i < 4; i++) v[i] = a[i];` beside `always_ff @(posedge clk) v[7:4] <= b;` (the bits written are disjoint; `v[i]`'s longest static prefix is `v`, which overlaps `v[7:4]`): PRE rc 0 `A v=11000101`, `simulation ended (Finish) at time 2`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin)
  * oracles: iverilog 13.0 runs (compile rc=0) `A v=11000101`; verilator 5.054 --lint-only -Wall no driver line
* evidence: IEEE 1800-2017 §6.5 (txt:3495-3497) "it shall be an error to have multiple continuous assignments or a mixture of procedural and continuous assignments writing to any term in the expansion of a written longest static prefix of a variable"; §11.5.3 (txt:12469-12471) "the longest static prefix of a select is the longest part of the select for which an analysis tool has known values following elaboration" (`v[i]` with a run-time `i`: the prefix is `v`); §9.2.2.2 (txt:9036-9038)
* note: also `crates/cli/tests/implicit_read_set.rs` rnonc_local_twin (`g[k]` in `always_comb` beside `initial g = 0`), quiet on POST
* fix: reading a run-time select as its longest static prefix (the whole variable) is a new extent rule beside the kernel's; RESIDUES.txt calls it §5.2 Q-MDCONSTOFF's territory, but that row is `check_whole_net_multidriver` skipping a CONSTANT offset the store's fold does not read, and `v[i]` with a run-time `i` has no constant offset, so it is filed apart
* oracles: iverilog + hand-IEEE
* status: OPEN

#### `mdrv-target-kinds` — an atom-typed or type-parameter-typed variable's mixed writes are not refused · **OPEN**
* status (2026-11-17, park): the rule this entry is a residue of is not on main: §5.2 Q-MDRVMIX was parked on 2026-11-17 and its two commits pulled out of batch 5 (a33df0e0), so `mdrv_mix_pins.rs` and its quiet pins are gone and the lines below that say "POST 92579c89" or "quiet pin" record the build that was pulled; it is a residue of the target set of rules X and Y; the tree runs the witnesses as PRE does: k8_int_port_x and c10_int_kind_y rc 0 `A k=00011001` `B k=00000000`, k7_tparam_overlap rc 0 `A v=xx110001`; the entry stays filed for Q-MDRVMIX's re-plan
* status (2026-11-20, second park): §5.2 Q-MDRVMIX was built again on the batch 6 integration branch over §5.2 Q-WEXTPOS (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the owner's widening to `always_ff` / `always_latch` pairs and D-WW) and pulled out of it by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of the row is in `crates/` on main or on the batch 6 branch, so the tree runs this entry's witnesses as the status line above says; the entry is open as filed and returns with Q-MDRVMIX
* symptom: §5.2 Q-MDRVMIX's target set takes a variable declared `logic`, `reg` or `bit` that no type parameter types, so an `int` (`integer`, `byte`, `shortint`, `longint`, `time`) or a type-parameter-typed variable written on overlapping decided bits by two writers runs at rc 0 (filed 2026-11-17, §4.5.648; local run log blocks 2 R-ATOM and 3 L8a; premise judge 2 K1, L8, L10)
* witness (R-ATOM, rule X's shape): k8_int_port_x, an `int` on a child's output port and an `always_comb` part write: PRE rc 0 `A k=00011001`, `B k=00000000`, `simulation ended (Finish) at time 2`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin k8_int_port_x)
  * oracles: iverilog 13.0 -g2012 compile rc=1 (an ERROR): `t.sv:6: error: Cannot perform procedural assignment to part select 'k['sd5:'sd2]' because it is also continuously assigned.` / `t.sv:6: sorry: constant selects in always_* processes are not fully supported (the process will be sensitive to all bits in 's[7:0]').`; verilator 5.054 --lint-only -Wall (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:4:22: Bits [3:2] of signal 't.k' have multiple combinational drivers. This can cause performance degradation.`
  * IEEE 1800-2017 §23.3.3.2 (txt:32788-32789, cited as 32789-32792 in RESIDUES.txt) "Procedural or continuous assignments to a variable connected to the output port of an instance shall be illegal"; §6.5 (txt:3527-3529, cited as 3526-3528 in RESIDUES.txt) "A continuous assignment shall be implied when a variable is connected to the output port of an instance"
  * an `int` written by `assign` and a process is `cont_var.rs`'s E3018 already; on a child's output port it is not
* witness (R-ATOM, rule Y's shape): c10_int_kind_y, an `int` written by two `always_comb` on overlapping bits: PRE rc 0 `A k=00011001`, `B k=00000000`, `simulation ended (Finish) at time 2`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin)
  * oracles: iverilog 13.0 runs (compile rc=0) `A k=00010101` / `B k=00001100`; verilator 5.054 --lint-only -Wall (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:3:22: Bits [3:2] of signal 't.k' have multiple combinational drivers. This can cause performance degradation.`, --binary runs `A k=00011001` / `B k=00000000`
  * IEEE 1800-2017 §9.2.2.2 (txt:9036-9038)
* witness (L8a): k7_tparam_overlap, a variable typed by a type parameter with a continuous and a procedural part write: PRE rc 0 `A v=xx110001`, `simulation ended (Finish) at time 1`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin)
  * oracles: iverilog 13.0 -g2012 compile rc=1 (an ERROR): `t.sv:4: error: Cannot perform procedural assignment to part select 'v['sd5:'sd2]' because it is also continuously assigned.` / `1 error(s) during elaboration.`; verilator 5.054 --lint-only -Wall (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:2:5: Bits [3:2] of signal 't.u.v' have multiple combinational drivers. This can cause performance degradation.`, --binary runs `A v=00110001`
  * IEEE 1800-2017 §6.5 (txt:3495-3497)
* note: a type parameter's declared kind follows each instance's type (premise judge 2 L10), so admitting it is a target-set change with its own census, as is widening the kind list (mutant N4 kills on k8_int_port_x)
* oracles: 2 oracles (iverilog refuses k8 and k7; verilator lint-warns on all three)
* status: OPEN

#### `mdrv-subroutine-sides` — writes that reach a variable through a subroutine are no rule Y side · **OPEN**
* status (2026-11-17, park): the rule this entry is a residue of is not on main: §5.2 Q-MDRVMIX was parked on 2026-11-17 and its two commits pulled out of batch 5 (a33df0e0), so `mdrv_mix_pins.rs` and its quiet pins are gone and the lines below that say "POST 92579c89" or "quiet pin" record the build that was pulled; it is a residue of rule Y's sides; the tree runs the witnesses as PRE does (k2_voidfn_comb_ff rc 0 `A v=xxxx1100`; m_c_func_comb_acomb_ppo rc 0 `A v=xx011010` `B v=xx110011` with its W4030 line; c01_acomb_viatask_init rc 0 `A v=xxxx0101`; k2_hier_task rc 0 `A v=xx011100`); the entry stays filed for Q-MDRVMIX's re-plan
* status (2026-11-20, second park): §5.2 Q-MDRVMIX was built again on the batch 6 integration branch over §5.2 Q-WEXTPOS (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the owner's widening to `always_ff` / `always_latch` pairs and D-WW) and pulled out of it by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of the row is in `crates/` on main or on the batch 6 branch, so the tree runs this entry's witnesses as the status line above says; the entry is open as filed and returns with Q-MDRVMIX
* symptom: §5.2 Q-MDRVMIX's rule Y takes an `always_comb`'s own statement (`via` Direct) as its first side and a process's statement (Direct or a static task inlined, TaskInline) as its second, so a write that reaches the variable through a subroutine is no side of it and the pair runs at rc 0: a void function called as a statement (it inlines like a task, TaskInline: R-VOIDFN), a function's frame body (shared by every caller, `Writer::Body`, no process: R-FN), a static task the `always_comb` enables (R-TASKA), a task enabled hierarchically from another scope (a frame body, `Writer::Body`) (filed 2026-11-17, §4.5.648; local run log blocks 5, 6, 10, 11; premise judge 2 L1, L2)
* witness (R-VOIDFN): k2_voidfn_comb_ff, `function void vf(input logic [3:0] x); v[3:0] = x; endfunction`, `always_comb vf(a);` beside `always_ff @(posedge clk) v[3:0] <= b;`: PRE rc 0 `A v=xxxx1100`, `simulation ended (Finish) at time 2`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin k2_voidfn_comb_ff, `crates/cli/tests/mdrv_mix_pins.rs`)
  * oracles: iverilog 13.0 runs (compile rc=0) `A v=xxxx1100`; verilator 5.054 --lint-only -Wall (an ERROR) `%Error-BLKANDNBLK: t.sv:1:23: Unsupported: Blocking and non-blocking assignments to potentially overlapping bits of same packed variable: 't.v'`
* witness (R-FN): m_c_func_comb_acomb_ppo, `function automatic logic fA(input logic [7:0] x); v[5:2] = x[3:0]; return 1'b0; endfunction`, `always_comb dA = fA(s);` beside `always_comb v[3:0] = ~s[3:0];`: PRE rc 0 `A v=xx011010`, `B v=xx110011`, `simulation ended (Finish) at time 7`, `warning[VITA-W4030] W-RUN-BACKEND-FALLBACK: requested backend `native` cannot run this design (a subroutine that WRITES a net outside its own frame: S3b); ran on `vm` instead — the result is unaffected, the speed is`, `errors=0 warnings=2 notes=0`; POST the same
  * oracles: iverilog 13.0 runs `A v=xx010110` / `B v=xx110011`; verilator 5.054 --lint-only -Wall (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:4:15: Bits [3:2] of signal 't.v' have multiple combinational drivers. This can cause performance degradation.`, --binary runs `A v=00010110` / `B v=00110011`
* witness (R-FN): k3_fn_two_comb, one function writing `v[3:0]` called from two `always_comb`: PRE rc 0 `A v=xxxx1100 y=1010 z=0011` (and the W4030 line); POST the same
  * oracles: iverilog 13.0 runs `A v=xxxx0101 y=1010 z=0011`; verilator 5.054 (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:1:23: Bits [3:0] of signal 't.v' have multiple combinational drivers. This can cause performance degradation.`, --binary runs `A v=00001100 y=1010 z=0011`
* witness (R-FN): k2_fnframe_comb_ff, a function writing `v[3:0]` called from `always_comb` beside `always_ff... v[3:0] <= b;`: PRE rc 0 `A v=xxxx1100 y=1010` (and the W4030 line); POST the same
  * oracles: iverilog 13.0 runs `A v=xxxx1100 y=1010`; verilator 5.054 (an ERROR) `%Error-BLKANDNBLK: t.sv:1:23: Unsupported: Blocking and non-blocking assignments to potentially overlapping bits of same packed variable: 't.v'`
* witness (R-TASKA): c01_acomb_viatask_init, `task tA; v[3:0] = s[3:0]; endtask`, `always_comb tA;` beside an `initial` writing `v[3:0]`: PRE rc 0 `A v=xxxx0101`, `B v=xxxx0000`, `C v=xxxx0000`, `simulation ended (Finish) at time 3`, `errors=0 warnings=1 notes=0`; POST the same
  * oracles: iverilog 13.0 runs `A v=xxxx0101` / `B v=xxxx0000` / `C v=xxxx0000`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=00000101` / `B v=00000101` / `C v=00001100`
* witness (R-TASKA): c02_acomb_viatask_acomb, two `always_comb` each enabling a task, `v[3:0]` and `v[5:2]`: PRE rc 0 `A v=xx011001`, `B v=xx011001`; POST the same
  * oracles: iverilog 13.0 runs `A v=xx011001` / `B v=xx011001`; verilator 5.054 (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:3:18: Bits [3:2] of signal 't.v' have multiple combinational drivers. This can cause performance degradation.`, --binary runs `A v=00011001` / `B v=00000000`
* witness (hierarchical task): k2_hier_task, `module c` with `task tk(input logic [3:0] x); v[3:0] = x; endtask` and `always_comb v[5:2] = a;`, and `u.tk(4'hc)` in `t`'s `initial`: PRE rc 0 `A v=xx011100`, `simulation ended (Finish) at time 2`, `errors=0 warnings=1 notes=0`; POST the same
  * oracles: iverilog 13.0 runs `A v=xx011100`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=00010100`
* evidence: IEEE 1800-2017 §9.2.2.2.2 (txt:9082-9084) "Variables on the left-hand side of assignments within an always_comb procedure, including variables from the contents of a called function, shall not be written to by any other processes" (names a called function, not a task); §9.2.2.2 (txt:9036-9038); §9.2.2.4 (txt:9105-9107)
* note: the view's `via` does not tell a void function from a task, and a frame body's writer names no calling process (a function that writes a module variable is not inlined: `elaborate/src/inline_fn.rs:886-892`, `writable` is the body's own declarations, formals and name); R-TASKA has no clause that names a task
* oracles: verilator + hand-IEEE (iverilog runs each)
* status: OPEN

#### `proc-write-input-net` — a procedural write to an input-port net is accepted · **OPEN**
* status (2026-11-17, park): the rule this entry is a residue of is not on main: §5.2 Q-MDRVMIX was parked on 2026-11-17 and its two commits pulled out of batch 5 (a33df0e0), so `mdrv_mix_pins.rs` and its quiet pins are gone and the lines below that say "POST 92579c89" or "quiet pin" record the build that was pulled; it is a residue of the target set of rules X and Y, which takes no input-port net; the tree runs the witnesses as PRE does: m_p_innet_acomb_part rc 0 `A v=00001010` `B v=00000011`, y_q_innet rc 0 `A o=xx100101`; the entry does not depend on the rule and stays open
* status (2026-11-20, second park): §5.2 Q-MDRVMIX was built again on the batch 6 integration branch over §5.2 Q-WEXTPOS (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the owner's widening to `always_ff` / `always_latch` pairs and D-WW) and pulled out of it by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of the row is in `crates/` on main or on the batch 6 branch, so the tree runs this entry's witnesses as the status line above says; the entry is open as filed and returns with Q-MDRVMIX
* symptom: a procedural write to a module's `input logic` port (a net by IEEE 1800-2017 §23.2.2.3) runs at rc 0 with PRE's value, where a procedural assignment to a net is E3018 (`docs/manual/007_error-codes.md`, the `VITA-E3018` row); which check misses the input port is not located (UNMEASURED); §5.2 Q-MDRVMIX's target set takes no input-port net (direction input: a net, not a two-writer question) (filed 2026-11-17, §4.5.648, the entry Q-MDRVMIX.md called "not filed yet"; local run log block 8; premise 1 m_p_innet_*)
* witness: m_p_innet_acomb_part, `module mi (input logic [7:0] v,...); always_comb v[3:0] = ~s[3:0];`: PRE rc 0 `A v=00001010`, `B v=00000011`, `simulation ended (Finish) at time 8`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin)
  * oracles: iverilog 13.0 -g2012 compile rc=1 (an ERROR): `t.sv:3: error: 'v['sd3:'sd0]' is not a valid l-value for a procedural assignment.` / `1 error(s) during elaboration.`; verilator 5.054 --lint-only -Wall (an ERROR) `%Error-ASSIGNIN: t.sv:3:15: Assigning to input/const variable: 'v'`
* witness: m_p_innet_init_whole, the input written whole by an `initial`: PRE rc 0 `A v=01011010`, `B v=01011010`, `simulation ended (Finish) at time 8`; POST the same
  * oracles: iverilog 13.0 compile rc=1: `t.sv:3: error: 'v' is not a valid l-value for a procedural assignment.` / `1 error(s) during elaboration.`; verilator 5.054 (an ERROR) `%Error-ASSIGNIN: t.sv:3:14: Assigning to input/const variable: 'v'`
* witness: y_q_innet, `module c(input logic [7:0] i, output logic [7:0] o); always_comb i[3:0] = 4'h5; initial i[5:2] = 4'ha; assign o = i;`: PRE rc 0 `A o=xx100101`, `simulation ended (Finish) at time 1`; POST the same
  * oracles: iverilog 13.0 compile rc=2: `t.sv:2: error: 'i['sd3:'sd0]' is not a valid l-value for a procedural assignment.` / `t.sv:3: error: 'i['sd5:'sd2]' is not a valid l-value for a procedural assignment.`; verilator 5.054 (an ERROR) `%Error-ASSIGNIN: t.sv:2:15: Assigning to input/const variable: 'i'` / `%Error-ASSIGNIN: t.sv:3:11: Assigning to input/const variable: 'i'`
* evidence: IEEE 1800-2017 §23.2.2.3 (txt:32217-32218) "For input and inout ports, the port shall default to a net of default net type"; §10.4 (txt:10400) the left-hand side "shall be a variable"; §6.5 (txt:3526-3527) "A continuous assignment shall be implied when a variable is connected to an input port declaration. This makes assignments to a variable declared as an input port illegal."
* note: §3.b E3001-overlap's m_p_innet_ca_part is the continuous twin (an `assign` to the input-port net inside the child, a false E3001 on PRE)
* note: row 24's K7 #4 (a write to an input-port container) is this entry's shape (24.md); §3.b decl-var-net-kw holds `input var` (E2002 at parse)
* oracles: 2 oracles
* status: OPEN

#### `mdrv-unlisted-writers` — `final` and deferred-action writes are no mixed-driver writer · **OPEN**
* status (2026-11-17, park): the rule this entry is a residue of is not on main: §5.2 Q-MDRVMIX was parked on 2026-11-17 and its two commits pulled out of batch 5 (a33df0e0), so `mdrv_mix_pins.rs` and its quiet pins are gone and the lines below that say "POST 92579c89" or "quiet pin" record the build that was pulled; it is a residue of the writer lists of rules X and Y; the tree runs the witnesses as PRE does: c09_final_x and k3_final_comb rc 0 `A v=xxxx0101` `F v=xxxx0000`, c12_assert_action_y rc 0 `A v=xxxx1111` with its W3056 line; the entry stays filed for Q-MDRVMIX's re-plan
* status (2026-11-20, second park): §5.2 Q-MDRVMIX was built again on the batch 6 integration branch over §5.2 Q-WEXTPOS (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the owner's widening to `always_ff` / `always_latch` pairs and D-WW) and pulled out of it by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of the row is in `crates/` on main or on the batch 6 branch, so the tree runs this entry's witnesses as the status line above says; the entry is open as filed and returns with Q-MDRVMIX
* face (2026-11-20, batch 6's differential lens, local run log D4, cell d41_comb_final; an `always_comb` and a `final` writing one variable, `always_comb v = a; final v = b;`: PRE == POST rc 1 `t.sv:1:75: error[VITA-E3001] E-ELAB-MULTIDRIVER: variable `v` is written by `always_comb` AND by `final`, which is two drivers on one variable (IEEE §9.2.2.2) — verilator MULTIDRIVEN / xcelium *E,MULAXX [in t]` (main's Rule B, which takes `final`); iverilog 13.0 runs it `v=5a`; verilator 5.054 `%Warning-MULTIDRIVEN: t.sv:1:100: Variable also written to in always_comb (IEEE 1800-2023 9.2.2.2): 'v'`; no oracle agreement: by IEEE text only (§9.2.2.2, "shall not be written to by any other process"; a `final` procedure is a process, §9.2.3), recorded as no-oracle, not as vita ahead; the rule-X / rule-Y lists of Q-MDRVMIX did not take `final`, main's Rule B does
* symptom: §5.2 Q-MDRVMIX's writer lists hold the process kinds `always_comb`, `always_ff`, `always_latch`, `always`, `initial` (and `var_init` on rule X); a `final` procedure's write (kind `final`) and a write in a deferred assertion's action (`via` DeferAction, run in the Observed / Reactive region, not as the enclosing process's own statement) are no writer of either rule, so their pairs run at rc 0 (filed 2026-11-17, §4.5.648; local run log blocks 12 R-FINAL and 14; PLAN2 §2, R9)
* witness (R-FINAL, rule X's shape): c09_final_x, `assign v[3:0] = s[3:0];` beside `final begin v[3:0] = 4'h0; $display("F v=%b", v); end`: PRE rc 0 `A v=xxxx0101`, `F v=xxxx0000`, `simulation ended (Finish) at time 1`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin c09_final_x)
  * oracles: iverilog 13.0 -g2012 compile rc=1 (an ERROR): `t.sv:5: error: Cannot perform procedural assignment to part select 'v['sd3:'sd0]' because it is also continuously assigned.` / `1 error(s) during elaboration.`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=00000101` / `F v=00000000`
  * IEEE 1800-2017 §6.5 (txt:3495-3497)
* witness (R-FINAL, rule Y's shape): k3_final_comb, `always_comb v[3:0] = a;` beside the same `final`: PRE rc 0 `A v=xxxx0101`, `F v=xxxx0000`; POST the same
  * oracles: iverilog 13.0 runs `A v=xxxx0101` / `F v=xxxx0000`; verilator 5.054 no driver line, runs `A v=00000101` / `F v=00000000`
  * IEEE 1800-2017 §9.2.2.2 (txt:9036-9038)
* witness (deferred action): c12_assert_action_y, `always_comb v[3:0] = s[3:0];` beside `#1 assert final (s == 8'h00) else v[3:0] = 4'hf;` in an `initial`: PRE rc 0 `A v=xxxx1111`, `simulation ended (Finish) at time 2`, `t.sv:7:8: warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: a deferred assertion's action holds a statement other than a print, a file print, $finish or $stop; it executes inline (evaluate-when-reached), not deferred [in t]`, `errors=0 warnings=2 notes=0`; POST the same (quiet pin)
  * oracles: iverilog 13.0 compile rc=1 `t.sv:7: sorry: Deferred assertions are not supported. Try -gno-assertions or -gsupported-assertions to turn this message off.`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=00000101`
  * IEEE 1800-2017 §9.2.2.2 (txt:9036-9038)
* note: §3.b deferred-inline-action holds the action running at reach; a `final` write runs once at the end of simulation
* oracles: iverilog (c09) + hand-IEEE
* status: OPEN

#### `mdrv-ff-latch-pairs` — overlapping always_ff / always_latch writes with no always_comb are not refused · **OPEN**
* status (2026-11-17, park): the rule this entry is a residue of is not on main: §5.2 Q-MDRVMIX was parked on 2026-11-17 and its two commits pulled out of batch 5 (a33df0e0), so `mdrv_mix_pins.rs` and its quiet pins are gone and the lines below that say "POST 92579c89" or "quiet pin" record the build that was pulled; it is a residue of rule Y, the `always_comb` rule the owner chose (option (a)); the tree runs the witnesses as PRE does: m_a_aff_aff_ppo and m_a_aff_alatch_ppo rc 0 `A v=xx011010` `B v=xx110011`, k3_latch_ff rc 0 `A v=xx110001`; the pair question stays open and is Q-MDRVMIX's re-entry input (d)
* status (2026-11-20, second park): §5.2 Q-MDRVMIX was built again on the batch 6 integration branch over §5.2 Q-WEXTPOS (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the owner's widening to `always_ff` / `always_latch` pairs and D-WW) and pulled out of it by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of the row is in `crates/` on main or on the batch 6 branch, so the tree runs this entry's witnesses as the status line above says; the entry is open as filed and returns with Q-MDRVMIX
* note (2026-11-20, the open part, local run log section 1; a PRE fact): the owner decided the overlapping sub-forms on 2026-11-18 ("error (E3001) per recommendation", Q-MDRVMIX.md), built in 6bc9babc and pulled out with it; disjoint bits of one packed variable written by an `always_ff` and another process are not refused and were not decided by that decision (main's scope S2, local run log): §9.2.2.4 (txt:9105-9107) says "Variables on the left-hand side of assignments within an always_ff procedure, including variables from the contents of a called function, shall not be written to by any other process." and has no independent-element sentence, while §6.5 (txt:3487-3490) says "Multiple assignments made to independent elements of a variable are examined individually.... Each bit in a packed type is also an independent element.", and no clause says the second carries into the first; disjoint `always_latch` / `always_comb` pairs are legal by §9.2.2.2's second sentence (txt:9037-9040, by §9.2.2.3); the measured population is one design, ibex_fetch_fifo (corpus), 2 nets
* note (2026-11-20, local run log Q8, a correction of the "why it stayed out" note below, kept as filed; PRE facts): the error `multidriver.rs` built once and reverted was the declaration initializer on an `always_ff` / `always_latch` variable (now W3060), not the memory idiom; a whole packed `initial q = 0` beside an `always_ff` is E3001 on PRE; an unpacked memory's `initial` / `$readmemh` beside an `always_ff` runs quiet (word writes); the three cells "× initial (3, the memory-init idiom on a packed variable)" are packed ppo cells, not a memory; spid_status.sv, otbn_rf_bignum_ff.sv and el2_veer_lockstep.sv are in no design that elaborates here
* symptom: two processes with no `always_comb` among them — `always_ff` × `always_ff` / `always_latch` / `always` / `initial`, `always_latch` × `always_latch` / `always` / `initial` — writing overlapping decided bits of a packed variable run at rc 0: `multidriver.rs` rules A–D read whole writes only and §5.2 Q-MDRVMIX's rule Y is the `always_comb` rule only (R-FF; owner, 2026-11-17, option (a) of PLAN2 §3) (filed 2026-11-17, §4.5.648; local run log block 9; 32 overlapping lane cells, expected2.tsv reason "always_ff / always_latch / plain pairs")
* witness: m_a_aff_aff_ppo, `always_ff @(posedge clk) v[5:2] <= s[3:0];` beside `always_ff @(posedge clk) v[3:0] <= ~s[3:0];`: PRE rc 0 `A v=xx011010`, `B v=xx110011`, `simulation ended (Finish) at time 7`, `errors=0 warnings=1 notes=0`; POST the same (quiet pin)
  * oracles: iverilog 13.0 runs `A v=xx010110` / `B v=xx110011`; verilator 5.054 --lint-only -Wall no driver line, --binary runs `A v=00011010` / `B v=00110011`
* witness: m_a_aff_alatch_ppo, `always_ff @(posedge clk) v[5:2] <= s[3:0];` beside `always_latch if (clk) v[3:0] <= ~s[3:0];`: PRE rc 0 `A v=xx011010`, `B v=xx110011`; POST the same
  * oracles: iverilog 13.0 runs `A v=xx011010` / `B v=xx110011`; verilator 5.054 (an ERROR) `%Warning-COMBDLY: t.sv:6:32: Non-blocking assignment '<=' in combinational logic process` / `%Error-BLKANDNBLK: t.sv:4:15: Unsupported: Blocking and non-blocking assignments to potentially overlapping bits of same packed variable: 't.v'`
* witness: k3_latch_ff, `always_latch if (en) v[3:0] = a;` beside `always_ff @(posedge clk) v[5:2] <= b;`: PRE rc 0 `A v=xx110001`, `simulation ended (Finish) at time 2`; POST the same
  * oracles: iverilog 13.0 runs `A v=xx110001`; verilator 5.054 (an ERROR) `%Error-BLKANDNBLK: t.sv:1:23: Unsupported: Blocking and non-blocking assignments to potentially overlapping bits of same packed variable: 't.v'`
* evidence: the clause facts per sub-form, as local run log writes them (facts only, no verdict; IEEE 1800-2017, local run log):
  * Q1 §9.2.2.2 txt:9036-9040 (always_comb): "The variables written on the left-hand side of assignments shall not be written to by any other process. However, multiple assignments made to independent elements of a variable are allowed as long as their longest static prefixes do not overlap (see 11.5.3)."
  * Q3 §9.2.2.3 txt:9097-9098 (always_latch): "... All statements in 9.2.2.2 shall apply to always_latch."
  * Q4 §9.2.2.4 txt:9105-9107 (always_ff): "Variables on the left-hand side of assignments within an always_ff procedure, including variables from the contents of a called function, shall not be written to by any other process." (no independent-element sentence in §9.2.2.4)
  * Q5 §6.5 txt:3489-3492: "Multiple assignments made to independent elements of a variable are examined individually.... Each bit in a packed type is also an independent element."
  * always_ff × always_ff (11 cells), × always (3), × initial (3, the memory-init idiom on a packed variable): overlapping bits illegal (Q4); disjoint bits illegal by Q4's literal text, legal only if Q5's per-element reading is carried into §9.2.2.4 — the text does not say so
  * always_ff × always_latch (3): overlapping illegal (both); disjoint illegal by Q4 (the ff side), Q1's second sentence allows it on the latch side
  * always_latch × always_latch (2), × always (3), × initial (3): overlapping illegal; disjoint LEGAL (Q1's second sentence via Q3)
  * task bodies (c_task_ff_aff ww / ppo, c_task_init_aff ww / ppo, 4): illegal by Q4 (the always_ff's variable written by another process through a task)
* note: why it stayed out of rule Y (Q-MDRVMIX.md): a rule from §9.2.2.4's text also refuses the disjoint pairs real designs spell (spid_status.sv:165 /:176 /:189, otbn_rf_bignum_ff.sv:56 /:62, el2_veer_lockstep.sv:447 /:457); the memory-initialisation idiom beside an `always_ff` is the error `multidriver.rs` built once and reverted because it rejected working RTL (`elaborate/src/multidriver.rs:61-62`); no tool prints a driver line on any ff × ff partial pair
* note: OPEN for a later row and undecided: which sub-forms to refuse, on overlapping bits only or also on disjoint `always_ff` bits, is the owner's; the owner's principle of 2026-11-17 is IEEE first where it says "shall not", even where the oracles warn or run the design, and these facts are what that principle reads
* oracles: verilator (BLKANDNBLK on the latch / ff pairs) + hand-IEEE; iverilog runs each
* status: OPEN

#### `mdrv-force-comb` — `force` in an `initial` is taken as a second writer of an `always_comb` variable · **SPLIT**
* symptom: a `force` in an `initial` of a variable an `always_comb` writes is refused with the older E3001 rule's "two drivers on one variable", where IEEE 1800-2017 §6.5 says "A force statement is neither a continuous nor a procedural assignment" (ieee1800-2017.txt:3524-3525); PRE == POST (batch 5's differential lens, l62; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: l62_force_over_comb_var, `logic [7:0] v; always_comb v = a; initial begin #1 force v = 8'hF0; #5 release v; end`: PRE rc 1 `t.sv:7:3: error[VITA-E3001] E-ELAB-MULTIDRIVER: variable `v` is written by `always_comb` AND by `initial`, which is two drivers on one variable (IEEE §9.2.2.2) — verilator MULTIDRIVEN / xcelium *E,MULAXX [in top]`
* oracles, no agreement: iverilog 13.0 compile rc 0 runs `A v=11110000 | B v=11110000` (sv2v → iverilog the same); verilator 5.054 --lint-only -Wall and --binary `%Warning-MULTIDRIVEN: t.sv:8:26: Variable also written to in always_comb (IEEE 1800-2023 9.2.2.2): 'v'` / `%Warning-MULTIDRIVEN: t.sv:8:48: Variable also written to in always_comb (IEEE 1800-2023 9.2.2.2): 'v'`, runs `A v=11110000 | B v=00001111`
* note: §3.b mdrv-ca-force records that a `force` over a variable's continuous `assign` is no Rule D writer (`ProcWrites::ExceptForce`); the `always_comb` pair takes the force as a writer; §9.2.2.2's "shall not be written to by any other process" and §6.5's sentence are the two readings, and no tool refuses the design
* oracles: no oracle agreement (iverilog runs, verilator warns and runs with another value) + hand-IEEE
* status: SPLIT
* face (2026-11-20, from §5.2 Q-MDRVMIX's second build, cells local run log on PRE 0a9af60f;, its premise judge 2's line 7; PRE facts, main's Rule B): a bare-name `initial force y` beside an `always_ff` (f01_ff_force_whole) or an `always_comb` (f05_comb_force_whole) is Rule B's E3001 (`t.sv:4:3: error[VITA-E3001] E-ELAB-MULTIDRIVER: variable `y` is written by `always_ff` AND by `initial`, which is two drivers on one variable (IEEE §9.2.2.4) — verilator MULTIDRIVEN / xcelium *E,MULAXX [in t]`), and inside an `always` too (f10_ff_force_in_always); beside an `always_latch` (f03_latch_force_whole, f11_latch_force_in_always) it is W3060; a hierarchical `force u.q` / `force t.y` onto any kind is silent, rc 0 (f07_ff_force_hier `A q=5 B q=f C q=f D q=f E q=7`, f08, f09, f12, f13); a part-select force target is E3009 (f02, f04, f06; §3.b deep)
  * oracles: iverilog 13.0 runs every form (f01 `A y=5 B y=f C y=f D y=f E y=7`); verilator 5.054 --lint-only warns MULTIDRIVEN on the ff / comb pairs (f01 `%Warning-MULTIDRIVEN: t.sv:7:11: Variable also written to in always_ff (IEEE 1800-2023 9.2.2.4): 'y'`, f07 `%Warning-MULTIDRIVEN: t.sv:2:28: Variable written to in always_ff also written by other process (IEEE 1800-2023 9.2.2.4): 'q'`) and runs them
  * the text does not settle whether a `force` is a write of §9.2.2.2–.4: read as a write, §6.5 (txt:3483-3484) "Variables can be written by one or more procedural statements, including procedural continuous assignments." with §10.6 (txt:10662-10663) "The procedural continuous assignments (using keywords assign and force) are procedural statements"; read as set apart, §6.5 (txt:3522-3525) "A force statement is neither a continuous nor a procedural assignment." with §10.6.2 (txt:10735-10737), a `force` overriding a variable's assignments until a `release`

#### `frame-body-write-sites` — call sites of a body-writing frame function that cannot carry the call · **OPEN**
* symptom: call sites of a body-writing frame function that cannot carry `Terminator::Call` are E3009: CA rhs (no statement), a nested frame call (`frame_fn_lowering`), `pk::gw` (`inline_fn.rs` reserves late), a class method, an outward / generate hier path (`hier_body_write_callee`), Rule A on a hier actual (`stmt_never_writes_ident`)
* per site
* oracles: 2 oracles
* status: OPEN

#### `frame-body-write-order` — a hoisted body-writing call runs before a read to its left · **SPLIT**
* a hoisted body-writing call precedes a left read (vita = verilator)
* status: SPLIT

#### `dyn-size-spellings` — `$size` of a dynamic array through a field, hierarchy or formal · **OPEN**
* `$size(c.da)`, `$size(u.da)`, a dyn formal's `$size` (`resolve_intro_net`)
* route all three to `DynSize`
* oracles: verilator
* status: OPEN

#### `dyn-bits-count` — `$bits` of a dynamic array folds the element width only · **OPEN**
* `$bits(da)` folds the element width (§20.6.2: the whole array)
* size × element bits, pinned by hand
* oracles: no oracle
* status: OPEN
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): g29 `int q[] = new[6]; $bits(q)` PRE `BF4 32`, iverilog 13.0 `BF4 1`, verilator 5.054 `%Error-UNSUPPORTED: t.sv:9:25: Unsupported: $bits for dynamic array`; hand-IEEE 192 (§20.6.2, ieee1800-2017.txt:27411–27414)

#### `pkg-type-param-import` — an explicit import of a package `parameter type` is refused · **DO-NOT-START**
* symptom: explicit `import p::PT;` of a `parameter type` is E3009
* status: DO-NOT-START (§5.2)

#### `gen-rtn-edges` — calls into generate-block routines by hierarchy or in a constant · **OPEN**
* symptom: `u.g.f`, `gi.f` and a constant-expression call of a generate routine are E3009 (`frames_reserve.rs` hier gate, `const_func_table`, `frames_classify.rs`)
* compose the hier key, register per scope (the constant-call half shares §2 🆕 AG's root: one slice)
* oracles: iverilog
* status: OPEN

#### `aes§2` — the inliner needs a discriminator beyond `automatic` · **OPEN**
* the inliner's discriminator is more than `automatic`
* status: OPEN

#### `gen-enum-uncarried` — a generate-block `typedef enum` binds only where it is carried · **BLOCKED**
* a generate `typedef enum` binds only where §4.5.565 carries it (`gen_enum.rs`)
* status: BLOCKED (declaring-scope fold)

#### `string-literal-condition-residue` — a string parameter in a generate condition is refused · **OPEN**
* a string literal in a generate condition §4.5.568 cannot read (`cond_names.rs`)
* witness: corpus witness row-9 R30: an untyped header parameter holding a string (`parameter LfsrType = "GAL_XOR"`, `prim_lfsr`) is filed as `Other` by `cond_names.rs:120–129` `param_site`, so even `64'(LfsrType) == 64'("GAL_XOR")` is E3010 (`… it does not read LfsrType`; all three `A a=1 b=2`)
* the string kind from §5.2 row 48 at the position §4.5.568 kept (top level, declared once, every override channel)
* oracles: 3 oracles
* status: OPEN (§5.2 row 50)

#### `md-param-pattern-residue` — patterns into a multi-dimensional packed parameter beyond literal items · **OPEN**
* a md packed parameter's non-literal `'{…}` items, keyed patterns, named bounds (`packed_md.rs`)
* per item, named items after row 15's carrier
* oracles: verilator
* status: OPEN

#### `md-packed-pattern` — an assignment pattern into a multi-dimensional packed array is refused · **OPEN**
* symptom: an assignment pattern into a packed multi-dimensional array is E3009 (`an assignment pattern '{…} is supported only as the whole right-hand side of an unpacked array assignment`): a keyword md variable (x.k.pat `logic [1:0][3:0] v = '{4'h5, 4'hA}`: all three `5a`), struct elements (rv.pat_var: sv2v and verilator `v=03d`), and, once §5.2 row 70 opens the parameter lane, OpenTitan's `racl_range_t [0:0]` localparams (`spi_host_window.sv:37`, `spi_device.sv:88 / 96`)
* the `'{…}` desugar also decides struct members versus vector elements through name-keyed maps that answer for the last writer (x.cat.c571alias `w=42`, x.cat.c571formal `g=42`, all three `12`)
* `md-param-pattern-residue` is its parameter-lane sibling
* oracles: 2 oracles
* status: OPEN (§5.2 row 69)

#### `cont-array-typedef-residue` — a whole-array continuous assign with an enum or named-bound typedef element · **OPEN**
* a whole-array CA with an enum / mixed / named-bound typedef element (`cont_array::typedef_elem_type`)
* oracles: verilator + iverilog
* status: OPEN

#### `cont-array-residue` — a whole-array continuous assign with a delay, slice, `?:` or second writer · **OPEN**
* a whole-array CA with a delay, decl assignment, sub-array, `?:` or second writer
* status: OPEN

#### `packed-default-residue` — packed `'{default: v}` beyond plain vector targets · **OPEN**
* packed `'{default: v}` with a typedef dim, partial target or non-integral `v` (`packed_pattern.rs`)
* status: OPEN

#### `const-fn-case` — a constant function containing any `case` statement does not fold · **BLOCKED**
* a constant function whose body holds any `case` / `casez` / `casex` / `case … inside` is E3009 `f(…) has no constant-fold arm`, every qualifier, reached or not, where both oracles fold (probe p2: plain `case`, `g(2)`, iverilog and verilator `P=20`; 49 §4.5.587 cells; `inside`: verilator only, iverilog `Incomprehensible case expression`)
* cause: `elaborate/src/const_fn.rs` `exec_const_stmt` has no `Stmt::Case` arm (catch-all `_ => None` at:1719)
* fix: the arm sizes the case expression and every item once at one width and sign (METHOD), never pairwise, the row's main risk
* fix: casez / casex masks, §12.5.4 for `inside`, first match wins
* note: opening it lets the interpreter fold more functions at every consumer, the widening §4.5.587 reverted on, so it inherits §2 🆕 AD's residue (🆕 AF, AG, AH and the "Scoping" import line; not yet measured on case bodies), and the arm obeys §5.2's 4-state rule (§2 🆕 AE: a `case` with no `default` that misses leaves the return variable unassigned)
* a `unique` / `priority case` miss then reaches the synthesized default (`unique-const-fn`)
* closes §2 🆕 AC's case-form cells
* oracles: 2 oracles
* witness (batch 4 lens-diff): f16_case `case (a) 0: r = 10; 3: r = 20; default: r = 5; endcase return r;`, `f(3)`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``; iverilog, sv2v → iverilog and verilator `A P=20`
* status: BLOCKED (§2 🆕 AF, AG, AH, the "Scoping" import line)

#### `const-fn-systask` — `$display` and other system tasks inside a constant function · **BLOCKED**
* symptom: `$display` / `$info` in a constant function is E3009 `f(…) has no constant-fold arm` where both oracles fold silently and print nothing (§4.5.587 g4, `localparam int P = f(2)`: iverilog and verilator `P=3`)
* `$warning`: iverilog `P=3`, verilator `%Warning-USERWARN: "in f a=2"` at build, then `P=3`
* `$error`: iverilog `P=3`, verilator `%Warning-USERERROR: "in f a=2"` and fails the build (`Expecting expression to be constant, but can't determine constant for FUNCREF 'f'`)
* IEEE 1800-2017 §13.4.3 ignores system task calls in a constant function (recalled)
* `exec_const_stmt` catch-all
* an ignore arm needs `unique-const-fn`'s positive opt-in, since at a consumer that replaces a run-time call (a `repeat` count, a delay) both oracles print the task's output at run time (g4 d_display_rt), and it widens the interpreter like `const-fn-case`, so it obeys §5.2's 4-state rule (§2 🆕 AE)
* oracles: 2 oracles (`$display`, `$info`)
* status: BLOCKED (§2 🆕 AF, AG, AH, the "Scoping" import line)

#### `pkg-param-own-fn` — a package parameter calling a function of its own package · **OPEN**
* symptom: a package parameter whose value calls a function of the same package is E3009 `package parameter P value is not a foldable constant [in pk]` even for `return a + 1` (§4.5.587 plan probes pk_simple, pk_plain: iverilog and verilator `P=2`, `P=10 Q=7`)
* its declared range is E3009 too (pkown `parameter logic [f(2):0] P`: `a function call that does not fold to a constant is not allowed in a constant range bound`; oracle output not kept)
* cause: `elaborate/src/package.rs:674` (the package fold's call lookup, not traced)
* witness: corpus witness row-9 R26 (`package parameter DecLcStateWidth value is not a foldable constant`, six OpenTitan pages), whose imported twin is the §2 "Scoping" import line's
* oracles: 2 oracles
* witness (batch 4 lens-diff): a40_pkg_func_param_init `localparam int B = 3; function automatic int f(input int a); return a + B; endfunction localparam int Q = f(4);` in `p`, `R = f(Q)` in `top`; d12_ctx_pkg_param, a body local, `Q = f(41)` and `logic [f(3):0] V`: PRE = POST rc 1 ``package parameter `Q` value is not a foldable constant [in p]``
* a40, d12: iverilog, sv2v → iverilog and verilator `A 7 10` (a40), `A 42 5` (d12)
* status: OPEN (§5.2 row 45)

#### `pkg-text-open` — package routine text naming its own constants, called from outside · **BLOCKED**
* symptom: package routine text naming its own package's constant or function is E3009 / E3010 from a caller that binds no same-named item (a_ret_ce_ctl, a_ret_rt_pctl `undefined name W`, nc1_genif; all three oracles `P=8`, `v=8`, `br=then`; 72 §4.5.589 cells), and the same unit keeps 🆕 AC's silent fallback where it lowers or holds a call (16 cells: `*_fml/_loc/_frloc_ce_ctl`, `*_rep/_psel_rt_ctl`; pk_ce_fml, pk_ce_loc, fp_kn `P=1000`, oracles `P=8`), and an x bound in a package routine's range binds unmasked because the module gate (`check_const_range_bound`) does not run on package text (fp_xd, fp_xz `P=1000`, iverilog and sv2v `P=0`, verilator refuses): that bound refuses
* §4.5.589 binds the package only where the caller's fold answered, because its prototype's opening of the rest handed values to silent sinks: 🆕 AE's 0 (ae2_loc_ce `P=0000`; iverilog, verilator, sv2v `P=xxxx`), 🆕 AC's fallbacks once the frame reserves (ac10_rep_case `w=00000000`, oracles `00000007`; ac11, ac12; ac1, ac2, ac14 where the oracles refuse an x count), an x label (ac3_gcase_x `arm=h`, PRE and the oracles `arm=def`) and the "Constant domain" select-write line (id1_a41_pk `P=0`, oracles `P=2`)
* fix: open per consumer once each of those sinks refuses what it cannot carry
* oracles: 3 oracles
* status: BLOCKED (🆕 AE, 🆕 AC's sinks, the "Constant domain" select-write line)

#### `bits-select-rest` — `$bits` of a select in the shapes the constant domain still declines · **OPEN**
* after §4.5.605 a constant-position `$bits` of a select stays E3009 for a multi-dimensional packed array (`logic [3:0][7:0] p; $bits(p[1])`: all three 8), a string index (`$bits(s[0])`: iverilog and verilator 8), an unpacked-array slice (`$bits(m[1:2])`: all three 16), a typedef'd array port, a non-ANSI port in a `localparam` or range (iverilog and sv2v 4), an interface or hierarchical select, and every use inside a nested scope — a generate block, a routine's header or body, an interface body, a package function — or over a name a nested scope declares (an enum label included), which the rule declines rather than resolve
* note: vita's runtime `$bits` answers the runtime positions
* witness: no corpus witness
* status: OPEN

#### `bits-ansi-port` — `$bits` of a whole ANSI port inside a `localparam` · **OPEN**
* symptom: `$bits(<ANSI port>)` in a `localparam` is E3009 (`parameter IW value is not a constant: undefined name tl_i`)
* since §4.5.605 a select or packed-struct member of an ANSI vector port answers (`$bits(h.src)`, the R10 repro: iverilog and sv2v `A o=120`), the whole port does not
* cause: `elaborate/src/net_util.rs:762` `prescan_net_bits` records body declarations only
* record the ANSI header's ports, read through the same `bits_of_view` resolver
* all three `A o=12`
* witness: row-9 R10, every OpenTitan page
* status: OPEN (§5.2 row 34)

#### `zero-repl-concat` — a zero-count replication inside a constant concatenation · **OPEN**
* a zero-count replication inside a larger constant concatenation (`{(7-idx){…}}` at idx=7, `lc_ctrl_pkg`'s `TEST_UNLOCKED(7)`) declines the whole concatenation (`package parameter TransTokenIdxMatrix value is not a foldable constant`)
* cause: `elaborate/src/const_wide.rs:607–610` under `fold_concat_parts` (:1177)
* IEEE 1800-2017 §11.4.12.1 allows it beside a positive-width part (alone it stays loud)
* all three `A m=a5c l=bc3`
* witness: row-9 R29
* status: OPEN (§5.2 row 40)

#### `enum-label-domain` — enum labels that the 64-bit label fold cannot hold · **OPEN**
* enum labels the i64 label fold cannot hold are E3009 (`enum label … value is not a foldable constant`): an unbased unsized `'z` label (`csrng_pkg` `CMD_STS_UNDRIVEN`: verilator and sv2v → iverilog `A s=001 undr=zzz`; iverilog `undr=00z`, an oracle defect), labels wider than 64 bits (55 `lc_ctrl_state_pkg` labels: all three `A s=b79f1234b79f1234b79f`), and a `'1` label sized at 32 bits instead of its 3-bit base (row-9 X01, overlay text only: verilator and sv2v → iverilog `A s=111`)
* cause: `package.rs:928–938`, `const_fn.rs:1255`, `instance.rs:131`
* fix: expected fix per §5.2 row 48: labels take the parameters' 4-state wide lane at the base's width and sign
* witness: row-9 R25, row-9 R28, row-9 X01
* witness (2026-11-10, PARSE-1 lane L12): l12_enum64 `typedef enum logic [63:0] {A = 64'hFFFF_FFFF_FFFF_FFFF, B = 64'd0} e_t;` `$display("L e=%h", e);` with `e = A`: PRE 56c997be `t.sv:2:34: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected an enum label value that fits the enum base type, found identifier 'e_t'`; iverilog = verilator `L e=ffffffffffffffff`
* status: OPEN (§5.2 row 49)
* face (2026-11-20, batch 6's differential lens, local run log D4; a sized label with an x digit in a 4-state enum is refused the same way: c72, `typedef enum logic [1:0] {A = 2'b00, B = 2'b1x} e_t;` with `e = A`: vita `t.sv:1:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: enum label `B` value is not a foldable constant [in t]`; iverilog 13.0 and verilator 5.054 `e=0`; IEEE 1800-2017 §6.19 says "An enum declaration of a 4-state type, such as integer, that includes one or more names with x or z assignments shall be permitted."; loud; PRE == POST

#### `param-fits-w63` — a 63-bit unsigned parameter fits no value in the parser's check · **OPEN**
* symptom: `const_param_fits` (moved by PARSE-1 into `hdl-parser/src/const_fold.rs` from `params.rs:968`) tests `v < (1i64 << 63)` at w = 63 unsigned, which is `v < i64::MIN`, so no value fits
* witness: fits63b `localparam logic [62:0] P = 5000000000;` `typedef struct packed { logic [P - 4999999995: 0] a; logic b; } t_t;` `$display("L w=%0d", $bits(t_t));`: PRE 56c997be E2002 at `t.sv:3:27`, rc 1; fits62b (`[61:0]`) `L w=7`
* oracles: iverilog `L w=7` on both; verilator refuses both (`%Error: t.sv:3:36: Value too wide for 32-bits expected in this context 63'h7ffffffe00000005`); by hand, 5000000000 fits 63 bits
* note: PARSE-1 premise E9, a type-range spelling (out O11 of §5.2 PARSE-1), kept byte-equal by PARSE-1
* status: OPEN

#### `const-fn-if-x` — a constant function's `if` on an x condition declines · **OPEN**
* symptom: LOUD: a constant function whose `if` condition holds an x bit is E3009, where the same function written with `?:` folds
* witness: g02_fn_if_x `function automatic int f(input int k); if (4'b100x) return k; else return -k; endfunction`, its twin `g` returning `4'b100x ? k: -k`, `localparam int Q = g(3); localparam int P = f(3);`
* witness: PRE = POST rc 1 ``t.sv:9:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``; a16_fn_if_x (`f` alone) the same
* oracles: iverilog, sv2v → iverilog and verilator `A 3 3` (g02_fn_if_x), `A 3` (a16_fn_if_x)
* note: batch 3 lens-diff G2, PRE = POST, not batch 3's
* witness (batch 4 lens-diff f27, lens-sound N-S4b k3, k8): an x in a function local declines too: f27_x_literal_cmp `logic [3:0] x; x = 4'b10x1; return (x == 4'b1001);`; k3 `logic [3:0] t = 4'bx; return t + k;` and k8 `return (|t) + k;`, each beside a module `t`: PRE = POST rc 1 E3009
* oracles: f27 iverilog `A P=0`, sv2v → iverilog and verilator `A P=X` (split); k3, k8 iverilog `A P=0`, verilator lint only, its value not run: one value oracle each, no direction written
* note: an x plane on a local's value is §5.2 76 (§2 🆕 AE); k3, k8 are BIND-2's named killers of M9, M8, pinned as PRE prints (`frame_pins.rs`)
* status: OPEN

#### `const-fn-wide-local-truth` — a function local over 64 bits as a `?:` condition declines · **OPEN**
* symptom: LOUD: a constant function whose `?:` condition is a local wider than 64 bits is E3009
* witness: a17_fn_wide_local_tern `function automatic int f(input int k); logic [79:0] w; w = 80'h1 << 70; return w ? k: -k; endfunction` `localparam int P = f(3);`
* witness: PRE = POST rc 1 ``t.sv:7:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog, sv2v → iverilog and verilator `A 3`
* note: batch 3 lens-diff G3, PRE = POST, not batch 3's; the closest line, §2 🆕 H ⓔ, names reductions only
* status: OPEN

#### `const-fn-negate-min` — a constant function's minus of the 64-bit minimum declines · **OPEN**
* symptom: LOUD: unary minus of the 64-bit minimum inside a constant function is E3009, where module scope folds it (b01)
* witness: b02_neg_min_fn `function automatic longint f(input longint a); return -a; endfunction` `localparam longint A = f(64'sh8000_0000_0000_0000);`
* witness: PRE = POST rc 1 ``t.sv:3:26: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `A` value is not a constant: `f(…)` has no constant-fold arm [in top]``; b03 (an 8-bit return) and b19 the same
* oracles: iverilog, sv2v → iverilog and verilator `A -9223372036854775808` (b02), `A 0` (b03), `A 0 8000000000000000` (b19)
* note: batch 3 lens-diff G4, PRE = POST, not batch 3's; `checked_neg` declines there (§5.2 VAL-1, M-UNARY)
* status: OPEN

#### `const-fn-signing-cast` — a signing or `int'` cast in a constant function declines · **OPEN**
* symptom: LOUD: a signing cast or a type cast in a constant function's body is E3009, where a size cast there folds
* witness: g06_fn_signing_cast `f1` `return signed'(4'(a));`, `f2` `return 4'(a);`, `f3` `return int'(a);`, each `longint`, called with -1
* witness: PRE = POST rc 1 ``t.sv:6:26: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `A` value is not a constant: `f1(…)` has no constant-fold arm [in top]`` and the same for `C` (`f3`); `f2` folds
* oracles: iverilog, sv2v → iverilog and verilator `A -1 -1 -1` (g06), and on c_w32_fn `A -1 4294967295 -1`
* note: batch 3 lens-diff G6, PRE = POST, not batch 3's; `value/arms.rs`'s head note names it a kept ENV lane (§5.2 VAL-1)
* status: OPEN

#### `typeparam-cast-w64` — a type-parameter cast at 64 or 65 bits declines · **OPEN**
* symptom: LOUD: `T'(-1)` over a type parameter of 64 or more bits is E3009 ``the cast has no constant-fold arm``; at 63 bits it folds
* witness: g07_typeparam_cast64 `module sub #(parameter type T = logic [63:0]); localparam longint A = T'(-1);` with `sub u0;`, `sub #(.T(logic signed [63:0])) u1;`, `sub #(.T(logic signed [62:0])) u2;`
* witness: PRE = POST rc 1 ``t.sv:2:26: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `A` value is not a constant: the cast has no constant-fold arm [in top.u0]`` and `[in top.u1]`; u2 folds; c_w65_td the same at 65 bits
* oracles: iverilog, sv2v → iverilog and verilator `A top.u0 A=-1`, `A top.u1 A=-1`, `A top.u2 A=-1`
* note: batch 3 lens-diff G7, PRE = POST, not batch 3's
* status: OPEN

#### `itor-const-fold` — `$itor` in a constant expression has no fold · **OPEN**
* symptom: LOUD: `$itor` in a parameter's value is E3009 at any operand width
* witness: g11_itor `localparam real T = $itor(5);` `localparam real U = $itor(70'd5);` `localparam real V = $itor(64'd5 >> 1);`
* witness: PRE = POST rc 1 ``t.sv:2:23: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `T` value is not a constant: `$itor(…)` has no constant-fold arm [in top]`` and the same for `U` and `V`
* oracles: iverilog, sv2v → iverilog and verilator `A 5.000000 5.000000 2.000000`
* note: batch 3 lens-diff G11, PRE = POST, not batch 3's; only a comment in `hdl-ast/src/sysfn.rs` names it; §0 ⑥ is `$itor` at run time
* status: OPEN

#### `ctx-guard-wide-param` — a wide parameter beside a function local declines the truth fold · **OPEN**
* symptom: LOUD: in a constant function, a `!` operand or `?:` condition mixing a module parameter over 64 bits with a frame local is E3009; the parameter alone folds (h3, h4)
* witness: h1_ctx_guard_lognot_local_wide `localparam logic [69:0] W = 70'h10_0000_0000_0000_0000;` and in `f`: `int t; t = k; return !(W | t) ? 1: 2;`, `localparam int P = f(3);`; h2 the same with `(W + t) ? t: -t`
* witness: PRE = POST rc 1 ``t.sv:8:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]`` on both
* oracles: iverilog, sv2v → iverilog and verilator `A 2` (h1), `A 3` (h2)
* note: batch 3 lens-diff G13, PRE = POST, not batch 3's; the Ctx lane's local-name guard of `selfdet_truth_arm` declines it (§5.2 VAL-1)
* status: OPEN

#### `bits-negative-msb-net` — `$bits` of a net with a negative msb in a localparam · **OPEN**
* symptom: LOUD: `$bits` of a net declared `[-3:0]` in a parameter's value is E3009 naming the net undefined
* witness: p1_negmsb_bits `logic [-3:0] v; logic [-(3):0] w; localparam int A = $bits(v); localparam int B = $bits(w);`
* witness: PRE = POST rc 1 ``t.sv:4:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `A` value is not a constant: undefined name `v` is not a constant [in top]`` and the same for `B` / `w`
* oracles: iverilog, sv2v → iverilog and verilator `A 4 4 4`
* note: batch 3 lens-diff G14, PRE = POST, not batch 3's; the closest line is §0 11 (negative range bounds on vectors and ports)
* status: OPEN

#### `interface-port-parameter-const` — an interface parameter read through an interface port in a constant · **OPEN**
* symptom: LOUD: an interface's parameter or localparam read through an interface port (`b.W`, `b.L`), as a value or as a range bound, is E3010 / E3009
* witness: a13_iface_param `interface bus #(parameter int W = 4); localparam int L = W * 2; logic [W-1:0] d; endinterface`, `module c(bus b);` printing `$bits(b.d), b.L, b.W`, `bus #(.W(6)) bb;`: PRE = POST rc 1 ``undeclared hierarchical name `b.L` (no such cross-instance net or parameter)`` and the same for `b.W`
* witness: a30_iface_port_lp_range `logic [b.L-1:0] y;` (`L = W + 2`, `.W(9)`): PRE = POST rc 1 ``a hierarchical reference (`b.L`) is not allowed in a constant range bound [in top.u]``
* oracles: sv2v → iverilog and verilator `A bd=6 L=12 W=6` (a13), `A by=11` (a30); iverilog alone `t.sv:2: syntax error` / `t.sv:2: Errors in port declarations.`
* note: batch 4 lens-diff, PRE = POST, not batch 4's
* status: OPEN

#### `const-fn-part-select-write` — a constant `[m:l]` part-select write to a function local declines · **OPEN**
* symptom: LOUD: a constant part-select write (`x[7:4] = 4'hA`) to a constant-function local is E3009, where its `+:` and `-:` twins fold (f02, f03)
* witness: f01_part_write_const `logic [15:0] x; x = 0; x[7:4] = 4'hA; return x;`, `localparam int P = f(3);`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog, sv2v → iverilog and verilator `A P=160`
* note: batch 4 lens-diff, PRE = POST, not batch 4's
* status: OPEN

#### `const-fn-local-select-read` — a select read of a constant-function local declines · **OPEN**
* symptom: LOUD: a part-select or bit-select read of a constant-function local (`b[32:1]`, `x[11:4] + x[a]`) is E3009
* witness: f04_w33 `logic [32:0] b; b = -a; return b[32:1];`, `f(3)`, and f39_select_read_local `logic [15:0] x; x = 16'hABCD; return x[11:4] + x[a];`, `f(0)`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog, sv2v → iverilog and verilator `A P=-2` (f04), `A P=189` (f39)
* note: batch 4 lens-diff, PRE = POST, not batch 4's
* witness (Q-CONSTSELLSB park, local run log, m2): c4_for_shift, `for (logic [5:2] i = 4'd0; i < 4'd3; i++) s = s + 8'(i[3:2]);` in a constant function, c4_for_zero_sel (`[3:0] i`, `8'(i[1:0])`) and c4_body_shift_sel (`logic [5:2] i;` declared in the body): PRE rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
  * oracles: iverilog and verilator `V P=00000011` on each
* variation: c4_for_shift_nosel, c4_for_shift with `8'(i)` for `8'(i[3:2])`: PRE rc 0 `V P=00000011`, as iverilog and verilator; so the for-init declaration is not what refuses, the select read of the local is
* witness (Q-CONSTSELLSB premise judge 1, local run log): `bit [0:3] t;` `t = 4'b1100;` `f = {t[0:1], t[2:3], 4'b0000};`: PRE rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
  * oracles: iverilog and verilator `A P=11000000`
* witness (batch 10's S5a differential review, lens-d P7 kh18, and the landing docs' reduction): a select of a FORMAL, not a local: `function automatic logic [7:0] sw(logic [7:0] x); return x[7:4]; endfunction`, `localparam logic [7:0] C = sw(8'h3A);`: main (`132563c1`) = pre (`9fdcdba7`) `parameter `C` value is not a constant: `sw(…)` has no constant-fold arm`; the same read assigned to a 4-bit local (`a = x[7:4]; return {4'h0, a};`) refuses likewise, `return {x[3:0], x[7:4]};` folds; kh18 itself (`hi = x[7:4]; lo = x[3:0]; return {lo, hi};` with a module `hi`) refuses; iverilog 13.0 = verilator 5.054 `a3`
* status: OPEN

#### `const-fn-bits-of-local` — `$bits` of a constant-function local declines · **OPEN**
* symptom: LOUD: `$bits` of a constant-function local is E3009, also for a local shadowing a module parameter or sized by a constant function
* witness: f11_bits_local `logic [12:0] x; x = a; return $bits(x);`; f43 (`logic [20:0] W` shadowing `localparam int W = 6`), b14 (`logic [12:0] X` beside a 6-bit `X`, `$bits(X) + X`), c22 (`logic [g(6)-1:0] t`): PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog, sv2v → iverilog and verilator `A P=13` (f11), `A P=21 W=6` (f43), `A P=15 bX=6` (b14), `A P=74` (c22)
* note: c22 sizes its local by a constant function, a source IEEE 1800-2017 §13.4.3 forbids (§2 const-fn-local-unbound-width)
* note: batch 4 lens-diff, PRE = POST, not batch 4's
* status: OPEN

#### `const-fn-break-continue` — `break` or `continue` in a constant function declines · **OPEN**
* symptom: LOUD: a constant function whose loop holds `continue` (f13) or `break` (f14) is E3009
* witness: f13_continue `for (int i = 0; i < 10; i++) begin if (i % 3 == 0) continue; s += i; end return s;`, `f(3)`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``; f14 (`break`) the same
* oracles: iverilog, sv2v → iverilog and verilator `A P=27` (f13; f14 not oracled)
* note: batch 4 lens-diff, PRE = POST, not batch 4's
* status: OPEN

#### `const-fn-wide-local-return` — a constant function's local or return over 64 bits declines · **OPEN**
* symptom: LOUD: a constant function computing in a local or a return wider than 64 bits (128, 100) is E3009
* witness: f23_wide_ret_shift `function automatic logic [127:0] f(input int a); logic [127:0] r; r = 1; r = r << (a * 8); return r - 1; endfunction`, `localparam logic [127:0] P = f(13);`: PRE = POST rc 1 E3009 (`f(…)` has no constant-fold arm)
* witness: d17_ctx_wide_fn_in_range_and_init, a 100-bit `w(90)` and `logic [$bits(w(1)) - 1:0] z;`: PRE = POST rc 1, E3009 for `P` and ``a `$bits` that is not a constant here is not allowed in a constant range bound``
* oracles: iverilog, sv2v → iverilog and verilator `A P=000000ffffffffffffffffffffffffff` (f23), `A 0040000000000000000000000 100` (d17)
* note: near §3.b const-fn-wide-local-truth (a wide local as a `?:` condition); batch 4 lens-diff, PRE = POST, not batch 4's
* status: OPEN

#### `const-fn-init-div-zero` — a loop local initialised by a division by zero declines · **OPEN**
* symptom: LOUD: a loop-body declaration re-run per iteration whose initializer divides by zero on the second pass (`10 / (1 - i)`) is E3009
* witness: k2_redecl_init_unfolds `for (int i = 0; i < n; i++) begin int t = 10 / (1 - i); s = s + t; end`, `localparam int P = f(2);`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog `A P=10`; verilator 5.054 `--lint-only` accepts, its value not run: one value oracle, no direction written
* note: batch 4 lens-sound N-S4b; k2 is BIND-2a's named killer of M3, pinned as PRE prints (`frame_pins.rs`); PRE = POST, not batch 4's
* status: OPEN

#### `const-fn-first-init-bits` — a zero-formal constant function's first `$bits` initializer declines · **OPEN**
* symptom: LOUD: in a constant function with no formal, a first local initialised by `$bits(Q)` of a module parameter runs on a frame with no width yet, and the default arm declines: E3009
* witness: k7_first_init_empty_env `localparam int Q = 5;` `function automatic int f; int t = $bits(Q); return t; endfunction` `localparam int P = f;`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog `A P=32`; verilator 5.054 `--lint-only` accepts, its value not run: one value oracle, no direction written
* note: the plan's lane L6 (the empty frame); IEEE 1800-2017 §13.4.3 allows `$bits` in a constant function
* note: batch 4 lens-sound N-S4b; k7 is BIND-2a's named killer of M7, pinned as PRE prints (`frame_pins.rs`); PRE = POST, not batch 4's
* status: OPEN

#### `hier-array-query` — `$size` and `$left` of a hierarchical name are refused · **OPEN**
* symptom: `$size`, `$left` (and the other array query functions) of a hierarchical name are refused E3009 `unsupported system function in expression`, where both oracles run; the manual's 003 table said "Supported" without that limit (corrected at batch 6's landing); loud; PRE == POST (batch 6's differential lens, local run log D4 G2;
* witness: a05_hsize_selidx and a06_hleft_range: vita `error[VITA-E3009] E-ELAB-UNSUPPORTED: unsupported system function in expression`; iverilog 13.0 and verilator 5.054 `v=0140 size=6` (a05) and `v=03ff l=9 r=0` (a06)
* note: `$bits` of a hierarchical name is §5.2 Q-HIERBITS's (a provisional constant patched late); this entry is the refusal of the other query functions
* status: OPEN

#### `named-block-hier-var` — a named block's static variable read by a hierarchical name is E3010 · **OPEN**
* symptom: a static variable declared in a named block (`initial begin: nb logic [3:0] q;... end`) read from outside by its hierarchical name `nb.q` is refused E3010 `undeclared hierarchical name `nb.q` (no such cross-instance net or parameter)`, where IEEE 1800-2017 §9.3.4 and §23.6 allow the name; loud; PRE == POST (cell d37, local run log vita `t.sv:1:135: error[VITA-E3010]...`; iverilog 13.0 and verilator 5.054 `v=03`; batch 6's differential lens, local run log D4 G10;
* note: the manual (003, 006) names only `automatic` block-locals; a neighbour of §5.2 Q-SCOPEBIND's door (1) (block-locals are hoisted to module nets, not kept as a scope); whether that is the cause here is not measured
* status: OPEN

#### `ustruct-cont-assign` — a continuous assignment to a whole unpacked struct is refused or made a net · **OPEN**
* symptom: `U vx, vy; assign vx = vy;` with `typedef struct { logic [3:0] a; int b; } U;` is refused E3010 ``undeclared net/variable `t.vy` `` with W2003, a false text, where verilator 5.054 runs it `0011 7` (iverilog 13.0 `sorry: Unpacked structs not supported.`); the procedural `vx = vy` (p14) and `assign vx.a = vy.a` (p15) run right; loud; PRE == POST (cell p07, local run log; batch 6's differential lens round 2, local run log RG4; FI4)
* face (the same door, a fill): `assign vz = 'z;` on an unpacked struct `U vz` runs rc 0 with `VITA-W2003` "implicit net `t.vz` inferred as a 1-bit wire" and prints `Z xxxx 0` (cell xc10_ustruct_cont_fill_only, local run log); verilator `%Error: t.sv:4:13: Illegal assignment: types are not assignment compatible (IEEE 1800-2023 7.6)`; iverilog `t.sv:2: sorry: Unpacked structs not supported.`; an integral value is not assignment compatible with an unpacked struct (IEEE 1800-2017 §6.22.3; verilator's line above), so the text is illegal and the implicit net hides it (, the unpacked-struct left side)
* note: the manual (006, "A scalar unpacked struct is supported") lists the loud shapes and not this one
* status: OPEN

#### `mdrv-kind-word` — Rule B names a module-level assertion's write `initial` · **OPEN**
* symptom: a write in the action of a module-level `assert` / `assume` beside an `always_*` writer is reported by `multidriver.rs` Rule B as written "by `initial`": the parser wraps a module-level assertion in a `ProcKind::Initial` process (`hdl-parser/src/item_dispatch.rs`), and the line names that wrapper, a process the user did not write; PRE == POST; on Q-MDRVMIX's second build (6bc9babc, pulled out by 17703a0c) the latch arm printed the same word as an error (§5.2 Q-MDRVMIX's premise judge 2, line 6; filed 2026-11-19 at batch 6's landing)
* witness: a02_cprop_mod, `always_latch if (en) y = {3'b000, d};` beside `a1: assert property (@(posedge clk) 1'b0) else y = 4'hA;`: PRE 0a9af60f rc 0 `t.sv:4:3: warning[VITA-W3060] W-ELAB-MULTIDRIVER-STRICT: variable `y` is written by `always_latch` AND by `initial`; xcelium rejects this as two drivers (*E,MULAXX, IEEE §9.2.2.3) while verilator accepts it — give the variable one writing process [in t]`, `A y=a`; on 6bc9babc (pulled out) rc 1 `t.sv:4:3: error[VITA-E3001] E-ELAB-MULTIDRIVER: variable `y` is written by `always_latch` AND by `initial`, which is two drivers on one variable (IEEE §9.2.2.3) [in t]`
  * oracles: iverilog 13.0 `t.sv:5: sorry: concurrent_assertion_item not supported. Try -gno-assertions or -gsupported-assertions to turn this message off.`; verilator 5.054 --lint-only -Wall no line
* witness: a02f_cprop_mod_ff (same directory), the `always_ff` twin: Rule B's E3001 "AND by `initial`" on PRE
* note: the verdict is not this entry's (the action's write is another process's write of the variable); the word is: the line should name the assertion; rule X / Y's text, which names a write by its own record, has no such word (§5.2 Q-MDRVWHO holds the writer facts that text leaves out)
* oracles: hand-IEEE (§16.14 places a module-level concurrent assertion as a module item, not an `initial`)
* status: OPEN

#### `timing-return` — `return` or a self-`disable` inside a timing-control body in a task · **OPEN**
* symptom: a `return`, or a `disable` of the task itself, inside a timing control's body in a task (`#1 begin if (c) return; … end`) is E3009 (`return` outside a function/task method body; `disable target tk is not a lexically-enclosing named block`): `frames_classify.rs` `body_has_return` and `proc_builder.rs` `stmt_disables_name` have no timing-control arm, while the same body after a bare `#1;` runs
* oracles: iverilog (`return`: also sv2v → iverilog and verilator)
* status: OPEN

#### `md-return-select` — selects on a multi-dimensional packed function return · **OPEN (part)**
* a md packed return: (a) named bounds, (b) operator indices, (c) a select on a call (`packed_md.rs`)
* oracles: 2 oracles
* status: OPEN ((a) BLOCKED: declaring-scope fold)

#### `scoped-call-wide-const` — a scoped call whose body selects a wide package constant · **OPEN**
* a scoped call whose body selects a >64-bit package constant (`pkg_wide_bits`)
* oracles: 2 oracles
* status: OPEN

#### `pkg-string-const-select-dir` — a package string select takes the caller's direction · **BLOCKED**
* a package string select takes the caller's direction
* status: BLOCKED (declaring-scope fold)

#### `pkg-task-stmt` — a package-scoped task call as a statement (same as `pkg-scoped-task`) · **DUP**
* same defect as `pkg-scoped-task`
* status: DUP

#### `blocal-inert-falseloud` — an inert block-local declaration is refused · **BLOCKED**
* symptom: an inert block-local is refused (`check_block_local_scope_leaks`)
* status: BLOCKED (binding-resolved scope)

#### `scoped-call-comb-arg` — a scoped call's initialised actual is a false multidriver error · **DO-NOT-START**
* symptom: a scoped call's initialised actual is a false E3001
* status: DO-NOT-START (§5.2)

#### `blocal-collector-parity` — the block-local collector does not recurse into timing controls · **HELD**
* `collect_block_local_decls_spanned` lacks timing-control recursion
* latent, lands with that loud's removal
* status: HELD

#### `dimquery-width` — the `$size` family and `$signed` inside width-certified consumers · **OPEN**
* `$size` family and `$signed` loud in certified consumers (`param_decl_width_opt`)
* admit with their own census (`$signed` is its operand's width)
* oracles: 2 oracles
* status: OPEN

#### `§3.11` — `function automatic` inlining names an operand twice · **OPEN**
* `function automatic` inlining names the operand twice
* a purity predicate or codegen
* status: OPEN

#### `static-local` — a static local read then written in straight-line code is refused · **OPEN**
* symptom: a straight-line read-then-write static local is E3010
* oracles: iverilog
* note (batch 10, Q-TASKARGINST): where the module has a variable of the local's name, a static function folded at its call reads that variable and runs: §2 `static-local-folded-read-first`
* status: OPEN

#### `frame-oob` — an out-of-bounds read of a frame-local array gives no warning · **OPEN**
* symptom: a frame-local array OOB read lacks E4002
* status: OPEN

#### `2seg-call` — a method call left of an output-formal call is refused · **OPEN**
* symptom: `c.m` left of an output-formal call is loud (`callee_body_cannot_touch`)
* oracles: iverilog
* status: OPEN

#### `dyn-formal-pos` — ten call positions of dynamic-array formals are refused · **OPEN**
* symptom: 10 dyn-formal call positions are loud (`hoist_dyn_formal_calls`)
* oracles: iverilog
* status: OPEN

#### `pkg-default` — a package routine's default argument is checked in the importer's scope · **OPEN**
* a package default compares the importer's `tf_decl_scope`
* oracles: iverilog
* status: OPEN

#### `fgets-rhs` — `return $fgets(…)` is refused · **OPEN**
* symptom: `return $fgets(line, fd);` is E3009
* oracles: iverilog
* status: OPEN

#### `V3/V4` — timing, NBA and `fork` in automatic routines entered from automatic ones · **OPEN**
* scope: `wait(<frame-local>)`, `repeat(n) @`, frame-local NBA, `fork` in a task
* symptom: an NBA, `force`, procedural `assign` or `fork` in an automatic routine entered from an automatic routine is lost silently (the blocking write there is F4004 "a subroutine running on the synchronous frame executor tried to write `top.w`, which is not one of its frame-local variables", tw_a1_blk): `task automatic e1; w <= w + 1; endtask task automatic e; e1; endtask`, `always #1 begin x = ~x; n = n + 1; if (n == 3) e; end`, `initial #10 begin $display("END %0d w=%0d z=%b", n, w, z); $finish; end` (tw_a1_nba, local run log) PRE 719e37d2 `END 9 w=0 z=0`
* its header-less spelling a1_nba (`always begin x = #1 ~x; …`, PRE W3056 `END 1 w=0 z=0`) iverilog 13.0 = sv2v = verilator 5.052 `END 9 w=1 z=0`, the twin itself on no oracle
* tw_a1_nba_dly (`w <= #1 w + 1`) PRE `END 9 w=0 z=0`, a1_nba_dly iverilog = sv2v = verilator `END 9 w=1 z=0`
* tw_fn_nba (a `function automatic void` holds the NBA) PRE `END 9 w=0 z=0`, fn_nba sv2v = verilator `END 9 w=1 z=0`, iverilog `t.sv:3: error: functions cannot have non blocking assignment statements.`
* tw_a1_fork (`fork z = #1 ~z; join_none`) PRE `END 9 w=0 z=0`, a1_fork verilator `END 9 w=0 z=1`, iverilog `Assertion failed: (child->wt_context==0 || thr->wt_context!=child->wt_context), function of_JOIN_DETACH, file vthread.cc, line 3793.`, sv2v `` t.sv:3:36: Parse error: missing expected `join` ``
* tw_a1_force (`force w = 7`) and tw_a1_assign (`assign w = 7`) PRE `END 9 w=0 z=0`, no oracle run on either spelling, by hand `w=7`
* note: one level, or a static routine on either side, is right: tw_as_nba tw_sa_nba tw_s1_nba tw_fn_nba0 PRE `END 9 w=1 z=0` (as_nba sa_nba s1_nba iverilog = sv2v = verilator the same), tw_a0_fork `END 9 w=0 z=1` (a0_fork verilator the same)
* oracles: iverilog
* status: OPEN

#### `frame-array` — multi-dimensional, offset, copied and `foreach` frame-local arrays · **OPEN**
* multi-dim / offset / copied / `foreach` frame-local arrays
* a local whose dimension folds negative with no assignment is accepted: `bit u [((4'h6 == ~4'h8) ? 1: -1)]` (D_as_false_bare) `R ok`, verilator a size error
* `foreach` on a frame-local is E3009 ``enum method `u.first` is unavailable`` (ds5k, local run log; oracles `R a a`)
* ① a frame-local dimension that does not fold reads as a scalar, a silent wrong: `function automatic int g; int a [h+2]; return $size(a); endfunction` (q1, q2, q3; local run log) `R 32`, iverilog, sv2v and verilator `R 2` (row 33 r1 F7 and lens r1 d 1; filed here because Q-FRAMEDEFAULT, row 33's residue row in its record docs.patch, does not exist while row 33 is parked)
* PRE 79814020 and main's e0888973 alike
* oracles: iverilog
* status: OPEN

#### `V2A/V5` — dynamic-array formals on automatic tasks and function `new[]` · **OPEN**
* dyn-array formals on automatic tasks, function `new[]`
* a with-reduction over a dyn-array function formal (`function automatic int far(real a[]); return a.sum with (int'(item * 2));`) is E3009 "array reduction `with` applies to..." (hand 8; PRE 01cac4b3, Q-WITHREAL r2 lens-diff FN_arg)
* oracles: iverilog
* status: OPEN

#### `foreach-fn` — `foreach` over a dynamic-array formal in a function · **OPEN**
* function + `foreach` on a dyn formal
* oracles: iverilog
* status: OPEN

#### `r16-exec` — recursion over dynamic locals, non-vector elements and unwritten outputs · **OPEN**
* recursion over dyn locals, non-bit-vector elements, unwritten outputs (§13.5.2)
* status: OPEN

#### `re-forward` — a function forwarding its dynamic-array formal to another call · **OPEN**
* a function re-forwarding its dyn formal (`dyn_array_actual_net`)
* oracles: iverilog
* status: OPEN

#### `hier-task` — hierarchical task calls with output, array or string formals · **OPEN**
* hierarchical task output / array / string formals, static and generate cases
* oracles: iverilog
* status: OPEN

#### `array-formal` — array formals: offset, output / inout, 2-D, signed and task forms · **OPEN**
* offset, OUTPUT / INOUT, 2-D, signed and task array formals
* oracles: iverilog
* status: OPEN

#### `blk-automatic-lifetime` — an `automatic` block local needs per-activation storage · **OPEN**
* block-local `automatic` lifetime needs per-activation storage
* status: OPEN

#### `hier-default-arg` — a hierarchical call ignores formal argument defaults · **OPEN**
* a hierarchical call ignores formal defaults (`collect_callee_ports`)
* thread them like `with_default_arg_scope`
* oracles: 2 oracles
* status: OPEN

#### `iface-modport-formal` — a modport routine call through an interface port formal · **BLOCKED**
* `w.mp` on an interface port formal (`modport_call_refused`)
* status: BLOCKED (hier-call framing gate)

#### `hier-fn-inline-callee` — a hierarchical call to an inline-lowered function is refused · **OPEN**
* symptom: a hierarchical call to an inline-lowered callee is E3009 (`hier_defer/func_call.rs` reads framed `hier_funcs` only)
* frame the callee or inline it in the instance scope
* oracles: 2 oracles
* status: OPEN

#### `genblk-fn-call` — a call into a function of a labelled generate block is refused · **OPEN**
* symptom: `gb.f` into a labelled generate block is E3009
* admit a generate-scope callee to the frame route
* oracles: 2 oracles
* status: OPEN

#### `misc-sub` — method chains on call results and class-scope name defaults · **OPEN**
* `q.min[0]`, `x.name.len`, class-scope name defaults
* status: OPEN

#### `frame-concat-split-residue` — concatenation targets over frame locals with a delay, call or hierarchy · **OPEN**
* symptom: in a frame body, a concatenation target over a frame local with an intra-assignment delay or event (`{m, junk} = #1 x;`), an index that reads a module net or calls (`{n, junk[sel]} = e;`), or a hierarchical target is E3009 (`frames_concat.rs` declines, `frames_classify.rs` arm 5 keeps a lifted task loud; PRE wrote no local there, `y=0` at exit 0)
* split after the timing (`tmp = e; #d;` then the writes) and admit a non-target module-net index read once a hierarchical spelling of a target is resolved to its net
* oracles: iverilog, sv2v and verilator `y=6`, `y=2`
* status: OPEN

#### `frame-local-array-default` — `'{default: v}` onto a function-local unpacked array is refused · **OPEN**
* symptom: `'{default: v}` onto a function-local unpacked array is E3009 (`a keyed assignment pattern … is supported … as '{default: v} on an unpacked array`)
* every importing instance elaborates `prim_mubi_pkg`'s uncalled assert function (186 of uart's 200 capped diagnostics)
* the frame lowering fills the local's elements (nearest: `frame-array`)
* oracles: verilator and sv2v → iverilog `A o=0`
* witness: row-9 R08, every OpenTitan page
* a pattern by position alike: `int a[3]; a = '{k, 7, k + 2};`, or the same as the declaration's initial value, in an automatic task or one of its blocks, is E3009 (iverilog 13.0 = verilator 5.054 `3 7 5`); in a `fork`'s own block it is lost behind W3056, §2 `fork-own-variable-not-started`
* status: OPEN (§5.2 row 33, PARKED 2026-11-04 behind Q-TYPEOVERVAL)

#### `ca-fn-retvar-select` — a function in a continuous assign that select-writes its return variable · **OPEN**
* symptom: a function called from a continuous assign that writes a bit- or part-select of its return variable is E3009 (`function countones body is not reducible to an expression (control flow)`; EL2 `countones`, EH1 `decode2_4`, `decode3_8`, `encode8_3`)
* the inline lowering carries a select write of the return variable as a merge into its running value
* all three `n=2`
* witness: row-9 O9
* status: OPEN (§5.2 row 25)

#### `escaped-name-dot` — an escaped name holding `.` is read as a hierarchical path (E3010) · **OPEN**
* symptom: an escaped identifier that holds a `.` is split there as if it were a hierarchical name, so a legal design is refused with E3010: a routine `\f.x ` (its frame scope `top.$func$\f.x` then misses its own variable) and a variable `\g.h[0] ` beside a generate block `\g.h`; PRE == POST (Q-MDRVMIX's fix, premise judge 2, D7 side findings q06b and q11b, local run log; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: d7_q06b_esc_routine_clean, `function automatic void \f.x (input logic d); v[1] = d; endfunction` called as `\f.x (1'b0);`: PRE rc 1 `t.sv:3:49: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.$func$\f.x.v` [in top.$func$\f.x]`
  * oracles: iverilog 13.0 `v=xx0x`; sv2v → iverilog `v=xx0x`; verilator 5.054 `v=0000`
* witness: d7_q11b_esc_net_vs_gen_clean, `logic [3:0] \g.h[0];` beside `if (1) begin: \g.h logic q; end`, written `\g.h[0] [1] = 1'b0;`: PRE rc 1 E3010 `undeclared net/variable `top.\g.h[0]`` at t.sv:6:17 and t.sv:6:40
  * oracles: iverilog 13.0 `v=xx0x`; sv2v → iverilog `v=xx0x`; verilator 5.054 `v=0000`
* note: §5.2 Q-ESCSCOPE holds the backslash an escaped identifier keeps (`%m`, the resolvers reading `\x ` and `x` apart); §5.2 Q-ESCTDKEEP an escaped type name holding `::`; this entry is the `.` inside the name, and which producer splits it is not located (UNMEASURED)
* oracles: 2 oracles
* witness (batch 10's S5a differential review, agy-diff F3; the dot is in a generate label or a genvar): s22 (`begin : \g.1 ` reading the module's `OUTER_P` and `outer_n`), s32 (the same beside an instance `\g ` and a child `P`) and k24 (`genvar \i.idx ;`, `begin : \g.loop ` with `\x.y `): main (`132563c1`) = pre (`9fdcdba7`) `error[VITA-E3010] … undeclared net/variable `t.\g.1[0].OUTER_P`` / `t.\g.1[0].P` / `t.\g.loop[0].\i.idx`; iverilog 13.0 = verilator 5.054 `s22 y=50`, `s32 y=15 P=10 x=5`, `k24=1,8,15`
* status: OPEN

#### `task-output-select-write` — a select write to a task's output formal is E3010, undeclared · **OPEN**
* symptom: a bit-select write to a task's `output` formal (`o[7] = 1'b1;` after `o = 8'h0;`) is refused E3010 ``undeclared net/variable `t.o` ``, where both oracles run it; loud; PRE == POST (batch 6's differential lens, local run log D4 G1;
* witness: n07, `task t1(output logic [7:0] o); o = 8'h0; o[7] = 1'b1; endtask` called `t1(r)`: vita `t.sv:2:44: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `t.o` [in t]`; n08 (nested through a second task) the same at t.sv:2:44 and t.sv:3:41; a15_task_depth (A/a15_task_depth) ``t.sv:3:58: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `t.o` ``, iverilog 13.0 and verilator 5.054 `v=1008 r=86`; b06_task_writes_deep (A2/b06_task_writes_deep) the same text three times, iverilog `v=000a r=86 q=82`
* note: §3.b hier-task holds a hierarchical task call with output formals, §5.2 Q-TASKOUTCAT a concatenation as an output actual; neither names a select of the formal inside the body
* status: OPEN

#### `unit-routine-bare-name` — a `$unit` routine's bare name binds the including module's variable · **OPEN**
* symptom: a function declared in `$unit` that writes a bare name `$unit` does not declare is bound to the calling module's variable of that name and runs at rc 0, where IEEE 1800-2017 §3.12.1 (txt:2138-2144) searches the nested scope, then "the portion of the compilation-unit scope defined prior to the reference", then, for a hierarchical name only, the instance hierarchy, so a bare name in a `$unit` routine finds no module's variable; PRE == POST (§5.2 Q-MDRVMIX's grounding N6, local run log,; filed 2026-11-19 at batch 6's landing, not caused by batch 6)
* witness: u_auto, `function automatic void f; v[1] = 1'b1; endfunction` in `$unit`, `module t; logic [3:0] v; initial begin v = 4'h0; f; #1 $display("A v=%b", v); $finish; end endmodule`: PRE 0a9af60f rc 0 `A v=0010`
  * oracles: iverilog 13.0 `t.sv:2: error: Could not find variable ``v['sd1]'' in ``$unit.f''` / `t.sv:2: error: Unable to elaborate statement in function f.`; verilator 5.054 `%Error: t.sv:2:30: Can't find definition of variable: 'v'`
* witness: u_static (same directory), the static twin `function void f; v[1] = 1'b1; endfunction`: PRE rc 0 `A v=0010`; iverilog the same two lines; verilator `%Error: t.sv:2:20: Can't find definition of variable: 'v'`
* note: §2 new-AF (a `$unit` routine folds at the calling module and binds its names) is the same placement read elsewhere (§2 pctm-unit-routine, `%m`, is closed since batch 10: it names the routine's package or `$unit`); for §5.2 Q-MDRVMIX such a body's write is a frame-body writer like any other routine's (R10); the class is §5.2 Q-SCOPEBIND's door (3), the caller-prefix binding of an inlined routine, which this entry waits on
* note (batch 10, Q-TASKARGINST): unchanged in what it prints. A new reader stands behind it: two scopes in which a package's or a `$unit`'s routine means different things keep separate variables until door (3) of §5.2 Q-SCOPEBIND is repaired (`lexscope/rtn.rs` `Meaning`); that repair drops `Meaning`. Programs that stopped with F4016 or an out-of-bounds panic before (two scopes sharing one static task's arguments) reach such lines now and end normally: 63 of the first 264 programs of one generated set, 0 in every other set
* oracles: 2 oracles
* status: OPEN

#### `plusargs-%0d` — `$value$plusargs` rejects a `%0d` format · **OPEN**
* `$value$plusargs` rejects `%0d`
* strip the width in `exec::plusargs::effect` (trap: `'0'` reads as `%s`)
* oracles: iverilog
* status: OPEN

#### `writemem-local` — `$writememh` of a task-local array is refused · **OPEN**
* symptom: `$writememh` of a task-local array is E3009
* open the `read_task_net` seam with it (pin `writemem_targets_the_seam_cannot_own_are_refused_before_the_backend`)
* oracles: iverilog
* status: OPEN

#### `filepos` — `$ftell` and `$sscanf` refused, `$fseek` skipped · **OPEN**
* symptom: `$ftell` / `$sscanf` E3009, `$fseek` skipped (§0-C A)
* oracles: iverilog
* status: OPEN

#### `deferred-inline-action` — a deferred assertion's non-print action runs at reach, not at maturation · **OPEN**
* a deferred non-print action runs at reach (`Scheduler::try_defer_with`, `prune_deferred_actions`)
* evaluate inputs at reach, dispatch at maturation
* oracles: hand-IEEE §16.4.2
* status: OPEN

#### `immediate-cover` — immediate `cover` forms are E2002; both oracles accept and drop them · **SPLIT**
* symptom: `cover (c) stmt;`, `cover #0`, `cover final` are E2002
* oracles: both oracles accept and drop the statement (§16.3 runs it)
* parse onto the assert lowering with a pass arm
* status: SPLIT

#### `typedef-atom-cast` — a cast to an atom or `bit` typedef is refused · **OPEN**
* symptom: `ti'(…)` to an atom / `bit` typedef is E3009 (`simple_typedef_cast`)
* desugar to `CastTarget::Prim`, or a size cast + 2-state coercion
* oracles: 2 oracles
* status: OPEN

#### `$typename` — `$typename` renders enums and structs as their base type · **OPEN**
* enum / struct render as the base type (§20.6.1)
* status: OPEN

#### `%p-ⓐ` — `%p` of a packable unpacked struct prints a flat vector · **OPEN**
* a packable unpacked struct declares as its flat vector (`hdl-parser/src/structs/decl.rs:466–505`): `%p` of `'{8'h41, 16'h4243}` prints `4276803`, `%h` `414243` (verilator `'{a:'h41, b:'h4243}`)
* `%u` / `%z` → §5.2 Q-PCTUREC
* `string sa[2]` is E3010 at a whole-array use
* oracles: verilator
* status: OPEN

#### `%p-ⓒ` — `%p` renders of negative assoc keys and real arrays differ by design · **HELD**
* negative assoc key and real array renders are pinned divergences
* status: HELD

#### `sformatf` — `$sformatf` inside a ternary, short-circuit or task argument · **OPEN**
* symptom: `$sformatf` in a ternary / short-circuit / task argument (`format_args_str`)
* witness: corpus witness row-9 O12, the EL2 / EH1 tb's `tb_top.sv:2488` (verilator ` #7|x=3c`; iverilog and sv2v refuse the tb's ternary types)
* a first cut was reverted at its review (2026-10-20, seven blocking findings), and the re-plan meets four named prerequisites: an x `?:` condition over two string arms (the x-merge of two strings, hand-IEEE §11.4.11: iverilog aborts, verilator is 2-state), a hoisted arm keeping its order against a non-inert sibling and the condition (`$display("B %0d %0d", $random, c ? slen($sformatf("abc")): 7)`), an intra-assignment-delay string assign keeping its value, and a mixed string / integral `?:` keeping its `lower_string_concat_parts` cast
* symptom: in the same lane PRE is silent-wrong where `sformatf_expr_ok` (`strings.rs`, `frames_body.rs`) licenses a `$sformatf` under a `?:` arm (`s = {a, ((v ? slen($sformatf(…)): 9) == 4) ? "Y": "N"}` `[AN]`, a framed `return c ? slen($sformatf(…)): 9` `flen2=1`; iverilog and verilator `[AY]`, `flen2=4`), a separable first half
* status: OPEN (§5.2 row 26)

#### `ext-shadow` — same-named block-local items of external report round 20 §4.11, not yet isolated · **RECORD**
* un-isolated §4.11 items
* status: RECORD

#### `seed-read-warning` — a warning when a constant rests on a never-assigned variable · **RECORD**
* a warning that a constant rests on a never-assigned variable (the first product reader §4.5.633's `Sidecars::const_seed_reads` could have; 113 known-wrong manifest cells would gain a loud signal) needs the discarded-probe sites first (a01, a02, a18, a32, a33: `packed.rs:355` folds a run-time select's index and drops the answer, so W3056 fired on a design with no constant in it; folding `const_of_expr_u32` first clears those five, scratch, review dr1) and a text true on c39 (a written bit, value right) and c57 (a41: nothing is never-assigned), and W3056 is shared with every simplification, so `-Wno` and `-Werror` could not separate it
* status: RECORD

#### `readmem-assoc-loud` — `$readmemh` into an associative array: addresses and targets still refused · **OPEN**
* scope: `$readmemh` / `$readmemb` into an associative array runs since §4.5.617 (one entry per address; local, generate-scope and cross-instance targets)
* these stay refused by name: at run time (W4023, the load stops there) an address that is not a value of the key type — an `@` line, a start or finish argument, or the address after the last word (kw_int_big `[int]` `@7fffffff 11 5a`: verilator `k=7fffffff`, `k=80000000` (-2^31); ty_u8_trunc `[bit [7:0]]` `@1fe`: verilator key `fe`; ty_u8_wrap `@fe 01 02 03`: verilator wraps to key 0; ty_s8 `[byte signed]` `@ff`: verilator key -1; ty_b32_start_neg start -1 into `[bit [31:0]]`: verilator `ffffffff` then 0; kw_longint `@ffffffffffffffff` into `[longint]`: verilator -1) — the address is truncated / reinterpreted by verilator's cast, §21.4 stops at "the highest address in the memory", and a keyword key's index is read uncast (the §2 keyword-index line), so there is no single reading
* a word before any `@` into a SIGNED key with no start argument (kw_int_noat: verilator starts at 0, §21.4 at "the lowest address in the memory")
* an x / z start or finish (kw_int_x_start: verilator loads from 0)
* and at elaboration (E3009) a `[string]` key (verilator: `$readmemh address/key must be integral (IEEE 1800-2023 21.4.1)`), an element type that is not integral (a class handle: e9_el_class_show, e9_hier_class, e7_el_class_noreader; verilator `$readmemh array values must be integral`); an array that a `wait` condition reads is taken since batch 10, and the load wakes the `wait` (sens_wake, r4_wait_num: `woke t=5 n=2`, = verilator)
* an element select as the target (`$readmemh(f, mem[5])`, constant, variable or hierarchical index, any key type) keeps PRE's W4023 `$readmem target is not a memory` (verilator: `Unsupported: $readmemh into other than unpacked or associative array`)
* `$writememh` / `$writememb` of an associative array keeps PRE's refusal (verilator writes it)
* oracles: verilator + hand-IEEE §21.4
* status: OPEN

#### `pattern-slice-arith-bound` — an arithmetic constant bound on an unpacked-array slice is refused · **OPEN**
* symptom: an arithmetic constant bound on an unpacked-array slice (`v[A+1:A] = '{…}`, `v[A*2+1 -: W]`, `v[1+2:2]`, a genvar `g*4+3`) is E3009 (`is not a single constant`; `arrays/pattern.rs` `const_bound` reads one lowered constant)
* fold it as a part-select bound folds, binding each name in the lowering's order (`bare_ident_route`: an inline formal before a parameter)
* oracles: sv2v and verilator `00 00 00 00 a1 a0 00 00`
* status: OPEN

#### `pattern-slice-blocking-reads` — a blocking pattern into an array slice that reads variables is refused · **OPEN**
* symptom: a BLOCKING assignment pattern into an unpacked-array slice whose elements or leading index read any variable (`x[2:1] = '{8'h05, w}`) is E3009 (`arrays/pattern.rs`: every element and the leading index must lower to a compile-time constant, `index_is_compile_time_constant`)
* the element-wise write let a later element read an earlier one's new value under every spelling the §4.5.620 reviews tried (a cast, `top.x`, a `let`, `p::x`, a net a continuous assign drives from the target)
* lower it as one multi-chunk write that evaluates the right-hand side and the indices once, as the concatenation lane does (`{x[2], x[1]} = {8'h05, w}` prints `05 03 06` in vita and all three oracles)
* oracles: verilator contradicts itself between the two spellings (pattern `05 05 06`), so sv2v and hand-IEEE §10.4.1 `05 03 06`
* status: OPEN

#### `constraint-if` — `if` / `else` inside a class constraint block is rejected · **DEFERRED**
* symptom: `if` / `else` inside a class constraint block is E2002 (`expected expression, found keyword 'if'`; EL2 `tb_top_pkg.sv:26`, a class the tb never constructs)
* each arm as an implication predicate (`!c || a`, `c || b`) in the existing constraint compiler
* oracles: verilator parses it but runs no solver here, iverilog and sv2v refuse: hand-IEEE (§18.5.7)
* witness: row-9 O4
* status: DEFERRED (§7 row 57)

#### `std-randomize-nested` — `std::randomize with` used as a value expression · **DEFERRED**
* symptom: `std::randomize(v) with {v dist {…}}` as a value expression (`ok = std::randomize(…) with {…};`, EL2 tb `ahb_sif.sv:87`, its VERILATOR branch) is E3009 (`inline randomize with {…} is supported as a statement or a direct assignment rhs`; `std::randomize` is absent)
* oracles: verilator runs no solver here (`ok=0`), iverilog and sv2v refuse: hand-IEEE (§18.12)
* witness: row-9 O15
* status: DEFERRED (§7 row 58)

#### `E3001-delayed` — overlapping delayed tri-state drivers are a false multidriver error · **OPEN**
* symptom: overlapping delayed tri-state drivers are E3001 (`check_whole_net_multidriver`)
* fix: let `md_nets` resolve delayed drivers (probe at 1 ns)
* oracles: 2 oracles
* status: OPEN.
* record: Its release cells (Q-RELDELAY E15 delayed + plain, E16 two delayed, E17 `wor`; all three oracles restore `0001` after the release): once `md_nets` admits a delayed member, each delayed driver's restored output must feed the release's resolution

#### `E3001-overlap` — a part-select driver beside a whole or same-range driver is a false E3001 · **DEFERRED**
* same-range part-select drivers
* witness: corpus witness row-9 O10: a wire with a part-select continuous driver beside a whole driver is E3001 (`net … ifu_axi_bresp driven by multiple overlapping continuous assignments`; EL2 `el2_veer_wrapper` ties `ifu_axi_bresp` / `ifu_axi_bid` twice; iverilog and sv2v → iverilog `w=00 v=x1`, verilator `v=01`, 2-state)
* a net declaration assignment is such a whole driver too (Q-RELDELAY r3 lens-diff m10: `wire [5:0] y = 6'b0;` beside `assign y[3 -: 2] = d0;` or `y[3:2]`, E3001, iverilog = sv2v `S t=1 y=00xx00 \| S t=2 y=00x000 \| S t=3 y=000x00`, verilator `000000`)
* row 60 builds the per-bit driver map
* witness (2026-11-16, §5.2 Q-MDRVMIX's matrix, FALSE-LOUD, local run log): m_k_w8_ca_ca_ppo, `wire [7:0] v; assign v[5:2] = s[3:0]; assign v[3:0] = ~s[3:0];`, and m_k_w8_port_ca_ppo (`drvw #(4) uA (.i(s[3:0]),.o(v[5:2]));` for the first): PRE cdf0c457 rc 1 `error[VITA-E3001] E-ELAB-MULTIDRIVER: net `t.v` driven by multiple overlapping continuous assignments`
  * oracles: iverilog = sv2v → iverilog `A v=zz01xx10` `B v=zz110011`; verilator 5.054 `%Warning-MULTIDRIVEN: t.sv:4:14: Bits [3:2] of signal 't.v' have multiple combinational drivers. This can cause performance degradation.` (t.sv:5:14 on the port cell), runs `A v=00011010` `B v=00110011`; IEEE 1800-2017 §6.5 (txt:3477-3478)
* witness (m_p_innet_ca_part, an input-port net connected whole, `mi u (.v(x),..)`, and `assign v[3:0] = ~s[3:0];` inside `mi`): PRE rc 1 `error[VITA-E3001] E-ELAB-MULTIDRIVER: net `t.u.v` driven by multiple overlapping continuous assignments`; iverilog = sv2v → iverilog `A v=00001x1x` `B v=0000xx11`; verilator `%Error-ASSIGNIN: t.sv:3:10: Assigning to input/const variable: 'v'`
* oracles: 2 oracles
* status: DEFERRED (§7 row 60)

#### `hier-event` — an event control on a macro-built hierarchical name has no sensitivity · **OPEN**
* ``always @(`TOP.u.x)`` lacks sensitivity
* a derived copy (`level_select_net`)
* oracles: iverilog
* status: OPEN

#### `xproc-disable` — a `disable` of a block running in another process · **OPEN**
* a cross-process `disable` (no-op if not suspended, else loud)
* oracles: iverilog
* status: OPEN

#### `timescale` — partial-timescale diagnostics are not wired · **OPEN**
* partial-timescale diagnostics unwired (`rt.default_used`)
* status: OPEN

#### `nonansi-child-array` — an instance array of a non-ANSI child module is refused · **OPEN**
* symptom: an instance array of a non-ANSI child is E3009 (`instance_array.rs`)
* read body `PortDecl` widths (pin `nonempty_nonansi_child_array_stays_loud`)
* oracles: 2 oracles
* status: OPEN

#### `implicit-net-generate` — an implicit net inside a generate block is refused · **OPEN**
* symptom: an implicit net in a generate block is E3010
* oracles: 2 oracles
* status: OPEN

#### `modport-port-actual` — an interface modport as a port actual is refused · **DEFERRED**
* symptom: `sub u(w.mp)` is E3002
* witness: corpus witness row-9 B1 (EL2, `.p(ifc.mp)`, IEEE §25.5: `interface port b must be connected to an interface instance name`; verilator and sv2v `d=42`)
* cause: `ports.rs:258–285` `bind_iface_port` looks up `iface_insts` only
* oracles: verilator
* status: DEFERRED (§7 row 54)

#### `iface-generate` — a generate region inside an interface is refused · **OPEN**
* symptom: a generate region in an interface is E3009 (`iface_inst.rs`)
* oracles: 2 oracles
* status: OPEN

#### `level-select-var-index` — an event on a variable-indexed select `@(n[i])` is refused · **OPEN**
* symptom: `@(n[i])` is E3009
* copy-net t0 rule for variable selects
* oracles: 2 oracles
* status: OPEN

#### `deep` — deep residues: time-0 races, `@(*)` wake, runtime `==?`, select forces · **OPEN**
* scope: t0 race, `@(*)` decl-init wake, runtime `==?`, modport directions, part-select force
* status: OPEN.
* symptom: Part-select force: a bit- or part-select, an array word (`force m[0]`) and a concatenation of nets (`force {y, z}` / `release {y, z}`) as a force or release target are E3009 (`force target must be a whole net/variable (a bit/part-select is not a legal force target)`), where iverilog, sv2v and verilator run them (Q-RELDELAY cells E18, E31, R31)
* note: the wording is wrong too: IEEE 1800-2017 §10.6.2 forbids a select of a variable or of a user-defined-nettype net, not a constant bit- or part-select of a vector net
* face (2026-11-20, §5.2 Q-LOSSYSPELL's fix N4 premise judge, local run log E-1, cells e1_pasg and e2_force under local run log; a procedural `assign` to a concatenation of variables (`assign {c1, c0} = 'z;`) is E3009 "procedural assign target must be a whole variable (a bit/part-select is not a legal target)", and a hierarchical net part-select force (`force u.w[69:30] = 'z;`) is E3018 "procedural hierarchical write to net `u.w`" with E3009 "…`u.w` is not a legal force/release target", beside the net part-select and the concatenation of nets this entry holds; iverilog 13.0 runs all three (`c=zzzzzzzzzzzzzzzzzz`; `A n=00000000xxxxxxxxxx … uw=zzzzzzzzzzZ0000003 a=xxxxxxxxxxxxxxxxxx`); IEEE 1800-2017 §10.6.1 (txt:10696-10697) "The left-hand side of the assignment in the assign statement shall be a singular variable reference or a concatenation of variables." and §10.6.2 (txt:10724, 10731) "…a reference to a singular variable, a net, a constant bit-select of a vector net, a constant part-select of a vector net, or a concatenation of these."; each text says the target is illegal where IEEE allows it; loud; PRE == POST

#### `iface-port-forward` — an interface port passed on to a child binds a 1-bit net · **DEFERRED**
* symptom: an interface port passed on to a child (`mid(bus_if.src bm); leaf u(.b(bm))`) binds an implicit 1-bit net (W2003, then E3002)
* cause: `ports.rs:258–285` `bind_iface_port` looks up `iface_insts` only
* oracles: verilator and sv2v `d=42` (iverilog parse error)
* witness: row-9 B2, EL2
* status: DEFERRED (§7 row 54)

#### `unpacked-port-actual` — unpacked-array port actuals: sub-arrays, patterns, one-element arrays · **OPEN**
* symptom: unpacked-array port actuals: a sub-array (`mt[h]`) or an assignment pattern (`'{default: 0}`, `'{a, b}`) as the actual is E3009 / E3002 (`ports.rs:441`; verilator and sv2v → iverilog `A s0=3 s1=30`), and a one-element array (`logic [7:0] m [1]`, `[N]` with N=1) is wired as a scalar, so its whole-array uses refuse (`ports.rs:745` `child_len > 1`, `netdecl.rs:792`; `A s=4 s2=4`, `A s=4 s2=1`)
* one funnel (`wire_array_port`)
* witness: row-9 R17, row-9 R27
* status: OPEN (§5.2 row 37)

#### `dead-arm-select-residue` — a reversed select in a never-taken `if` arm, by condition shape · **OPEN**
* scope: a reversed `[m:l]` select in a procedural `if` arm a constant condition never selects runs since §4.5.608 (row 17) only where the condition folds from known integral constants under `!`, `&&`, `||` and the relational and equality operators and the arm's own statements hold the select
* still E3009 where all three oracles run it (Icarus Verilog elaborates only the taken arm): a condition with `$clog2` (`$clog2(N) > 0`), arithmetic (`N - 1`), a unary minus (`PU > -1`), an x/z bit (`if (1'bx)`), a variable under `&&` (`N > 1 && g`, all three `tid=5a`), a string parameter (`MODE == "SLOW"`, a common idiom), `==?`, a parameter wider than 64 bits, a hierarchical `$bits` (`$bits(u.X)`, a placeholder until the deferred pass: dead by the real width, still refused; all three `tid=5b`), a hierarchical parameter read (`u.P == 4`, `top.u.P`, `u.C[3:0] == 4'h6`) or a generate-scope localparam read by name (`blk.L == 3`, `gen[1].L == 0`; iverilog `tid=5b`)
* a select an abandoned first lowering leaves behind (a fill re-lowered at the target width, `y = {tid[3:4], 6'd0} | '1`, all three `tid=5b y=00`)
* a select reversed by a negative bound (`g[CL-1:0]`, the edge decision's refusal; `t1=5a t2=da t4=da`), on a multi-dimensional packed array (`p[3:4]`, `p=5511223344`), hierarchical (`u.tid[7:8]`) or in an event expression (`@(tid[7:8])`)
* note: a static block-local initializer in the arm runs before any procedure starts (IEEE 1800 §6.8), so its refusal stands.
* Over-acceptance (an oracle split): a function inlined into the dead arm whose body holds an unconditional reversed select, called from no live site, runs (never executed; iverilog refuses the body, `part select a[3:4] is out of order`; verilator warns SELRANGE and runs: `tid=5b r=00`)
* evidence: row 17's grounding and round-1 review cells
* status: OPEN

#### `hier-unpacked-array-write` — a hierarchical write of a whole unpacked array is refused · **DEFERRED**
* symptom: a hierarchical write of a whole unpacked array (`u.ram_core = '{default: v};`, EL2 tb `tb_top.sv:3388` `init_iccm`) is E3009 (`hierarchical write of Gen_iccm_enable.iccm_loop[0].iccm.iccm_bank.ram_core is unsupported`, and the keyed pattern)
* a cross-instance write: routing and ordering census first (METHOD)
* oracles: verilator `11 22 11` (iverilog and sv2v syntax errors)
* witness: row-9 O14
* status: DEFERRED (§7 row 59)

#### `nested-lval-select` — a refused nested lvalue leaves a chunk that fakes a second writer · **OPEN**
* symptom: a nested lvalue the funnel refuses (`elaborate/src/lvalue.rs:551` `nested lvalue select (v1: single-level)`) leaves an unresolved chunk that `cont_array.rs:367` `other_writers` counts (`c.net >= nets.len`), a false E3018 on another module's `output reg` (EH1 `ahb_sif.sv:216`, all three `r=1 q=0018005`; row-9 O18)
* note (2026-11-16, re-measured at 3bc88674, local run log Q3 and Q8 C1): the refusal is `lvalue.rs:551` (in `lval_base_net`:545), which returns `POISON_NET` (`limits.rs:49`); its chunk sets `other_writers`' design-wide `unknown` (`cont_array.rs:367`, `:450`, `c.net as usize >= self.nets.len`), and `cont_var.rs:202` then refuses every recorded variable `assign` in the design (`Refusal::Unresolved`): EH1's six false E3018 (ahb_sif.sv:216 /:219 /:220, imem and lmem) are this entry's, not §5.2 Q-MDRVMIX's
* one funnel with `md-packed-write`
* status: OPEN (§5.2 row 29)

#### `iff-loop-variable` — an `iff` guard reading a for-loop variable is E3010, undeclared · **OPEN**
* symptom: an in-body event control whose `iff` guard reads the enclosing `for` loop's variable (`initial for (int j = 0; j < 4; j++) begin @(posedge clk iff (en ^ j[0])) q = d; end`) is refused "undeclared", a false reason, where IEEE 1800-2017 §12.7.1 (l.14014-14017: a variable declared in the for-initialization is local to the loop's implicit block) and §9.4.2.3 (l.9641-9642, the `iff` qualifier) make it legal; loud; PRE == POST (batch 6's differential lens round 3, local run log O2)
* witness: c16_loopvar_guard, and D2c/c15_nested_loop: vita "t.sv:13:63: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `t.j` [in t]"; verilator 5.054 runs it (`C:q10=00000000 C:o10=00000001 C:c10=0 | C:q20=00100001...`); iverilog 13.0 has no `iff` in an event control
* note: the guard is split into a wait loop by §5.2 Q-WEXTPOS fix S's `lower_event_iff_wait`, PRE == POST here; the scope it is lowered in is a name-binding question near §5.2 Q-SCOPEBIND
* status: OPEN

#### `ac-random-stmt` — `$random(seed);` in `always_comb` is a multidriver error · **HELD**
* symptom: `$random(sd);` in `always_comb` is E3001 (§9.2.2.2)
* status: HELD

#### `readmem-write-table` — `$readmem*` is missing from the system-call write table · **HELD**
* `$readmem*` missing from `syscall_writes_arg`
* note: `syscall_writes_arg` now lives in `hdl-ast/src/sysfn.rs`, its body verbatim (§4.5.638, §5.2 SYS-1b)
* status: HELD (until a design reaches it)

#### `real-cont-assign` — a continuous assign of a function call to a `real` variable · **OPEN**
* symptom: `assign w = fr;` to a `real` — to any variable that is not `logic` — is E3018 when the right-hand side calls a function (§4.5.600's call gate, `cont_var.rs`): a call-free `assign` runs, but a callee body's read of a variable that is not an argument re-evaluates the `assign` in vita (its `logic` twin today) and verilator (`real w; real k; function real fr; fr = k * 2.0; endfunction`: `t2 w=6.000000`), not in iverilog (`t2 w=2.500000`; IEEE 1800 §10.3.2 re-evaluates on an operand)
* a callee reading only its formals agrees in all three (`assign w = f(k);` `t2 w=10`)
* fix: lift for that callee, the body-read case being a split
* oracles: 2 oracles
* status: OPEN

#### `real-fmt-hex` — `%h` of a real value is refused · **OPEN**
* symptom: `%h` of a real is E3009
* print the rounded value at 64 bits
* oracles: 2 oracles (value)
* status: OPEN

#### `pkg-writer-import` — importing a package whose function writes a package variable · **OPEN**
* symptom: importing a package whose function writes a package variable is loud
* classify lazily
* oracles: 2 oracles
* status: OPEN

#### `fn-writes-pkg-var` — a package function writing a package variable is refused · **OPEN**
* symptom: a package function writing a package variable is loud
* oracles: 2 oracles
* status: OPEN

#### `class-real-members` — class real properties, static methods, method loops and body enums · **OPEN**
* symptom: real property, static method, method `for`, body enums are loud
* oracles: verilator
* status: OPEN

#### `line-directive` — `` `line `` directives are ignored in diagnostic locations · **OPEN**
* `` `line `` is ignored: rail locations name the physical file
* a `` `line `` table in the preprocessor, read by the span resolver
* status: OPEN

#### `E3009-anchor` — some elaboration errors lack file:line or name the module header · **OPEN**
* symptom: some E3010 / E3009 sites lack file:line (`diag::SpanResolver`), and an import arm's E3009 names the module header (§4.5.591's §26.3 conflicts: `Ewn.sv:2:8`, `Iee_gif.sv:3:8`, `D41m.sv:1:8`; iverilog the second import, `Ewn.sv:4`, `Iee_gif.sv:5`, `D41m.sv:3`)
* status: OPEN

#### `error_at` — a parse error's anchor and its `found` token differ · **OPEN**
* the anchor and `found` token differ
* status: OPEN

#### `#9` — `velab -L` diagnostics have no location · **OPEN**
* `velab -L` diagnostics have no location
* status: OPEN

#### `cli-lib` — the cli crate's library tests fail to build without default features · **OPEN**
* symptom: `cargo test -p cli --no-default-features --lib` fails E0004 (a dev-dependency revives sim-engine's `oracle`)
* `default-features = false` on it
* CI cannot see it
* status: OPEN

#### `carrier-namespace` — internal type-parameter carrier names are not reserved · **OPEN**
* `T$w`-style carrier names are not reserved at declarations (`names_a_type_param_carrier` runs at override names only)
* refuse at every declaration site
* oracles: 2 oracles
* status: OPEN

#### `EXT2-DOC` — stale CLI, language, system-task and explain docs · **OPEN**
* stale CLI, language, system-task and explain docs
* status: OPEN

#### `unique-if-chain` — `unique if` violations missed in subroutine bodies and qualified chains · **BLOCKED**
* after §4.5.585 two residues stay silent where verilator reports `'unique if' statement violated`: (1) a chain in any function or task body (every subroutine body keeps the lone-`if` rule, `hdl-parser/src/functask.rs` `tf_body` sets `first_if_arm_only`; 111 lines in the §4.5.585 census by kind: task 44, item `function void` 30, item non-void function 17, class function 7, class void function 7, constructor 6 — e.g. lt_P lines 2 / 5 / 9, b02 fchain / tchain, m_void_rt, ifc_vfn_rt, pkg_vfn3_imp_rt, cls_task_rt, cls_fn_rt, cls_vfn_rt, cls_ctor_rt, n_ca_objf2_tbL, t2t_c_fg_this, u20_c_fnew_member, q6a_fn_vfn_noformal, q6t_pkg_scoped_const_chain)
* BLOCKED on `unique-const-fn` (itself BLOCKED on §2 🆕 AF, AG, AH and the "Scoping" import line), `unique-pkg-closure` and §2 🆕 AB (a)'s per-settle re-run of a class-handle continuous assign (§4.5.590 removed the t0 run on x and its W4031 at t0; armed, n_ca_objf2_tbL_H, t2t_c_fg_this_H and u20_c_fnew_member_H report ×3 at time 2, ×2 at 3 and 4, where verilator reports twice at each; u8_c_ft_this_nowrite_H and u23_ctor_cls_task_H the same, no oracle: both refuse a function calling a task; q6a_fn_vfn_noformal_H once at 2, = iverilog's `unique case` twin)
* symptom: (2) an outer series whose `else` is a qualified `if`: verilator continues it through `else unique0 if` and reports (vl_lines t3 / t5, b01 t1, f1c2_qual C2 / C7, q16_nested_ml t3, q16b_nested_ml2 t3, q23_prio_u0 t3, q5n_nested_spans t4), where IEEE 1800-2017 Syntax 12-2 makes the qualified `if` the final `else` statement (vita = PRE = IEEE; a split, not chased)
* record: also recorded: an inner `unique` / `priority if` after `else` reports at its own line where verilator names the outer line (vl_lines t2 / t4, q16_nested_ml, q16b_nested_ml2; PRE the same for a lone inner `if`)
* pins: pins `crates/cli/tests/unique_if_chain.rs`
* oracles: verilator
* status: BLOCKED

#### `unique-const-fn` — a constant function reaching a `unique` no-match arm does not fold · **BLOCKED**
* symptom: a constant function that reaches a synthesized no-match arm (a lone `unique if` / `priority if` with no `else`, a `unique case` with no `default`) is E3009 `… has no constant-fold arm` where both oracles fold silently (iverilog on `case`; it rejects `unique if`)
* cause: `elaborate/src/const_fn.rs` `exec_const_stmt` has no arm for `$__vita_unique_violation`
* §4.5.587 built a no-op arm under a positive opt-in (`ConstSite::Required`, set at IEEE constant-required consumers) and reverted it whole after two consecutive BLOCKING rounds (METHOD: a root returning through another door): it moved 48 of 444 cells (38 loud → oracle value; 10 silent-wrong → correct, §2 🆕 AC's `unique if` cells), but folding the `unique` form exactly like its plain-`if` twin inherits every plain-twin silent-wrong at those consumers — round 1: the instance-array prepass (d01, d02), package routine text (pkret, pkloc, pkfml, pkcast, pkimp), a 4-state default 0 (d10)
* round 2, past its exclusions (an instance-array element hold; a text-span rule over package text and routine-declaring generate levels): `$unit` routines, which `inject_cu_items` (hdl-parser `module_items.rs:35`) copies into every module (r24_unit_shadow, unitret), and a span key that staged compilation units do not share (`cli/src/staged.rs:171`)
* re-derive (METHOD) once §2 🆕 AD's residue lands (§4.5.589 closed its package-routine half; left: 🆕 AF, AG, AH, the "Scoping" import line): a positive opt-in at constant-required consumers whose arm obeys §5.2's 4-state rule (§2 🆕 AE, round 1's d10), never an exclusion by text span or enumerated scope
* note: consumers that replace a run-time call (`repeat_unroll_count` `const_bound.rs:146`, `events.rs:1065`, `netdecl.rs:876` / `var_init.rs:127` via `ca_delay_rt.rs:71`) stay unstated, else they drop the report both oracles print at run time (c_rpt, e_trpt, h_tdly, h_cad, h_wd)
* oracles: 2 oracles
* status: BLOCKED (§2 🆕 AF, AG, AH, the "Scoping" import line; the `case` half also §3.b `const-fn-case`)

#### `unique-pkg-closure` — a package call reaching a `unique` violation is refused as impure · **OPEN**
* the package-scoped call closure walk `elaborate/src/package.rs` `pkg_stmt_pure_orig` (fn at:144, catch-all `_ => false` at:183) treats the synthesized `$__vita_unique_violation` as impure: a `pk::f(…)` call whose callee reaches a lone `unique if` or a `unique case` with no `default` is refused E3009 `package-scoped call pk::f(...) reaches pk::g, whose body names something outside its own formals/locals …`, naming a statement the user did not write, where both oracles run (q6t_pkg_scoped_const_chain_H, q6t_pkg_scoped_const_chain_case: iverilog `Time: 0`, `Time: 2`; verilator `[0] … pk.g`)
* `import pk::*` and a bare call run (q6w_pkg_import_const_chain_H: W4031 t0 ×2, t2)
* evidence: PRE the same
* note: keeps `unique-if-chain`'s package bodies unarmed
* oracles: 2 oracles
* status: OPEN (§5.2 Q-PKGUNIQ)

#### `unique-if-text` — the `unique if` warning text names a case statement · **OPEN**
* W4031 says `… priority or unique case statement` on `if` forms too (verilator `'unique if' statement violated`)
* `parse_unique_priority` `warn_stmt`
* pins: pins `round29_report.rs`, `procedural_adv.rs`, `runtime_diag_location.rs`
* oracles: verilator
* status: OPEN

#### `paren-select` — `(p)[0]` of a string silently reads 0 · **OPEN**
* symptom: `(p)[0]` of a string is silently 0 (`string_index_read`)
* status: OPEN

#### `real-part-write` — a part-select write to a scalar `real` is silently ignored · **OPEN**
* symptom: `x[3:0] = …` on a scalar `real` is silently ignored
* make loud
* status: OPEN

#### `reduction-init` — `$sformatf` over an array reduction in a declaration is refused · **OPEN**
* symptom: `$sformatf` over `arr.sum` in a declaration is E3009
* status: OPEN

#### `string-array` — string arrays: fixed init, runtime index, queues, 2-D · **OPEN**
* fixed string array init, runtime index, `string q[$]`, 2-D
* oracles: iverilog
* status: OPEN

#### `inline-string` — a static task's inline string local is refused · **OPEN**
* symptom: a static task's inline string local is E3018
* status: OPEN

#### `string-misc` — string slices, element `.len`, string queue and assoc elements · **OPEN**
* `s[i:j]`, `s[i].len`, string queue / assoc elements, `u.q[0]`
* status: OPEN

#### `string-concat-unsized` — an unsized constant operand in a string concatenation is accepted · **RECORD**
* (NOTE, not queued) — an unsized constant operand of a string concatenation is accepted: `r = {a, 65}` (a = "xy") is `[xyA] 3` = verilator 5.052, where iverilog 13.0 and sv2v refuse ("Concatenation operand "'sd65" has indefinite width.")
* IEEE 1800-2017 §11.4.12 (ieee1800-2017.txt:11976)
* the nested `{{a}, 65}` is `[yA] 2` on PRE 3e541d67 (Q-NESTCAT) and `[xyA] 3` on Q-NESTCAT r1–r3
* Q-NESTCAT r1 lens-sound b8/K1uns, K1unsd
* status: RECORD

#### `string-door-pairs` — nested string concatenations: every spelling has to change at once · **RECORD**
* (NOTE, not queued) — PRE gives a string concatenation nested in a concatenation and the same text through a `?:` or a `let` the same wrong bytes, so a design comparing the two sees them equal, as the oracles do
* fixing one door alone makes them unequal (METHOD row 1): `x = {"<", {a, "t"}}; y = {"<", (k ? {a, "t"}: {a, "e"})}` (a = "a", k = 1) `x == y` PRE 3e541d67 `[at] [at] eq`, verilator 5.052 `[<at] [<at] eq` (iverilog 13.0 and sv2v vvp syntax error), Q-NESTCAT r1–r3 `[<at] [at] ne`
* the same through `if`, `case`, a testbench `exp != got` (`ok` → `MISMATCH`), a three-part concatenation, a replication and a `let`, and through a `?:` with nested arms that PRE gets right: b07 `{"<", (k ? {{a}, "t"}: {{a}, "e"}), ">"}` PRE `[<at>] 4` = verilator, r1–r3 `[at>] 3`
* inside the row, a split keeping PRE's value for an excluded nest breaks pairs too (r3: n12 `eq` → `ne`, n13 n14 n15 t13 t14 f22 f23; r2b, which excludes nothing, = the oracles)
* the other doors form no such pair (cells/y: X13 hierarchical, wrong and unequal on PRE; X14 class member and X15 package call, loud; X16 parameter, right; X17–X20 unpacked-struct member, array element, local call, `string'`, move with the nest)
* so row 74's concatenation, replication, `?:` and `let` arms land in one slice
* status: RECORD

#### `dyn-md-elem-select` — selects into a multi-dimensional element of a dynamic container · **OPEN**
* symptom: a select into a md element of a dyn array is E3009
* fix: record the handle's packed extents (`netdecl.rs`), route via `lower_packed_read`
* oracles: verilator
* status: OPEN.
* A part-select WRITE into a md element of a dynamic container is not E3009 (row 29 plan P3, PRE 719e37d2, local run log p3_dyn*): a queue `t_ex q[$]; q[0][1:0] = 2'b00;` and an associative array `t_ex a[int]; a[3][1:0] = 2'b00;` (`typedef logic [1:0][3:0] t_ex`) warn W4020 `unsupported dyn lvalue shape (write ignored)` and print `R a5`, verilator 5.052 `R 00`
* symptom: a dynamic array `d[1][1:0] = 2'b01;` (d[1] = 8'h5A) writes the two flat low bits, `R a5 59`, verilator `R a5 01` (silent-wrong)
* oracles: iverilog 13.0 and sv2v refuse every cell

#### `class-field-select` — a part-select of a class field is refused · **OPEN**
* symptom: `c.u8[3:0]` is E3010
* route the select's base through the class-field read
* oracles: verilator
* status: OPEN

#### `class-handle-decl-init` — a class-handle declaration initializer (`c o = new;`) is refused · **OPEN**
* symptom: a module-level class-handle declaration with an initializer, `c o = new;`, is refused with E3009 ("outside the N7 MVP"), and the refusal cascades into E3010 and a second E3009 at the class's line; PRE == POST (batch 5's differential lens, l31; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: l31_class_member_two_procs, `class c; logic [7:0] f; endclass c o = new;` with `o.f` written by an `initial` and an `always @(a)`: PRE rc 1 `t.sv:7:3: error[VITA-E3009] E-ELAB-UNSUPPORTED: a class-handle declaration initializer is outside the N7 MVP (assign `new`/`null` in a procedural block) [in top]` / `t.sv:1:8: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.o` [in top]` / `t.sv:1:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: `new` (class object allocation) is only valid as the rhs of an assignment to a class handle [in top]` / `t.sv:10:40: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `o.f` (no such cross-instance net or parameter)` / `t.sv:9:17: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical write target `o.f` (no such cross-instance net)` / the same at t.sv:9:33 and t.sv:10:21
* oracles: verilator 5.054 --binary rc 0 runs `A v=10101001 | B v=11111001`; iverilog 13.0 compile rc 2 on the part-selects of the class property, not on the initializer: `t.sv:9: error: Index expressions don't apply to this type of property.` / `t.sv:10: error: Index expressions don't apply to this type of property.` / `2 error(s) during elaboration.`; sv2v rc 1 `t.sv:6:3: Parse error: missing expected `endmodule``
* note: the E3010 and second E3009 lines name `t.sv:1:8`, not the declaration (a cascade of the first refusal); §3.b class-field-select is the part-select of a class field the witness also spells
* oracles: verilator + hand-IEEE (IEEE 1800-2017 §8.4: `Packet p = new;`, a handle declared with `new` as its initializer)
* status: OPEN

#### `string-integral-assign-no-cast` — an integral value is assigned to a `string` without a cast · **OPEN**
* symptom: a fill or a sized integral literal assigned to a `string` variable is accepted with no cast and no diagnostic, where IEEE 1800-2017 §6.16 (txt:4489-4490) says "Values of integral type can be assigned to a string variable, but require a cast."; PRE == POST (§5.2 Q-LOSSYSPELL's premise judge 2; batch 6's soundness lens round 2 NB1, an error by the IEEE-first rule; filed at batch 6's landing, not caused by batch 6)
* witness: p8b_enumstr, `string s, sc;`, `s = 'z; sc = 8'h41;`, `$display(".. slen=%0d sclen=%0d",.., s.len, sc.len)`: vita 54bc2791 rc 0 `A e=xxxxxxxxxxxxxxxxxx ec=xxxxxxxxxxxxxxxxxx r=0.000000 slen=0 sclen=1`, `errors=0 warnings=1 notes=0` (the one warning W1017)
  * oracles: verilator 5.054 refuses the design for its enum assignments only (`%Error-ENUMVALUE: t.sv:5:9: Implicit conversion to enum 'enum t.e_t' from 'logic' (IEEE 1800-2023 6.19.3)`, `%Error-ENUMVALUE: t.sv:5:18:...`), no line at the string assignments' columns; iverilog 13.0 `t.sv:5: error: This assignment requires an explicit cast.` twice (line 5 holds the enum and the string assignments; which two is not shown)
* note: the enum assignments of the same cell are §5.2 Q-ENUMCONV's (its 2026-11-19 face); §3.b string-concat-unsized is another unsized operand accepted in a string context
* witness (batch 6's soundness lens round 2 NB1, cells v06d and v09, local run log; main's re-measure local run log): `string s1; s1 = "ab"; s1 = 'z; $display("len=%0d [%s]", s1.len, s1);`: PRE 86fa310d and POST 4080c161 both rc 0 `len=0 []`; §5.2 Q-LOSSYSPELL reads `fill_xz` 0 there, by its definition (a fill the parser took as a whole right side), so the record is not wrong: the accept is the defect
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* face (, the other left sides premise judge 2 listed as ILLEGAL ACCEPTED): an enum variable takes a fill or a sized x literal without a cast (§5.2 Q-ENUMCONV, IEEE §6.19.3); an unpacked struct takes a fill by a continuous assignment as an implicit net (§3.b ustruct-cont-assign's face, cell xc10)
* oracles: hand-IEEE (no oracle line at the string assignments; the round 2 lens's string cells S2_nb__string and S3_pasg__string crash both oracles, local run log)
* status: OPEN

#### `vcd` — cosmetic VCD encoding differences · **OPEN**
* cosmetic VCD encoding differences (widths, t0 dump, var kinds)
* oracles: iverilog
* status: OPEN

#### `const-x-real` — a constant with x / z bits converted to real does not fold · **OPEN**
* symptom: a constant with an x/z bit converted to real is E3009, where the run-time conversion (§4.5.599) and iverilog read each x/z bit as 0: `localparam real P = 4'bx011;` ("value is not a constant: 4'bx011 has no constant-fold arm"), `#(.P(4'bx011))` onto a real parameter ("a real override cannot be folded"), `localparam int W = $rtoi(4'bx011 * 1.0);`, `localparam real P = 4'bx011; if (P > 2.0)`
* oracles: iverilog, verilator and sv2v → iverilog `P=3.000000`, `bits=4`, `gen=hit`
* cause: `const_real.rs` `const_selfdet_real` and the override's unknown-bit filter (`params.rs`) decline
* oracles: 3 oracles
* status: OPEN

#### `upward-routine-name` — a task or function of an enclosing module called by its bare name is E3010 · **OPEN**
* symptom: a child module calling, by its bare name, a function or task the child does not declare but an enclosing module does is refused E3010, where IEEE continues the search of a task or function name past the module boundary; loud; PRE == POST
* witness: e05, `module sub; initial #1 $display("%m f=%0d", f(3)); endmodule` under `module top; function int f(int a); return a + 100; endfunction sub u(); … endmodule`: PRE (batch 6's binary) = POST (§4.5.656's tip) `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: call to undeclared function `f` [in top.u]`; iverilog 13.0 `top.u f=103`
* witness: e04 (an instance-array element, `[in top.u[1]]` and `[in top.u[0]]`), e06 / e07 (a task `tk`: `call to undeclared task `tk``; iverilog `n=2` / `n=1`), e38 (an element under a generate block, `[in top.g.u[1]]`; iverilog `top.g.u[0] f=201`), s2_fn_one (an `automatic` function; iverilog `top.u f=4`): each PRE = POST
* oracles: iverilog 13.0 runs every cell; verilator 5.054 refuses every one (`%Error: t.sv:2:45: Can't find definition of task/function: 'f'`), against IEEE
* IEEE 1800-2017 §23.8.1, §23.9 ("if the item is a task, function, named block, or generate block, it continues to search higher level modules until found")
* note (2026-12-11, batch 7's differential lens N1 and soundness lens F-10, local run log): outside §5.2 Q-SCOPEBIND's B3k walk (the plain-instance twins e05 / e07 are refused the same); `IEEE_CHECKLIST.md`'s 23.8.1 line records no status
* status: OPEN

#### `upward-module-name-ref` — an upward name led by an enclosing module's name (`b.i`) is E3010 · **OPEN**
* symptom: an upward hierarchical name whose first component is the module name of an enclosing instance (`b.i` read inside an instance of `c` under an instance of `b`) is refused E3010; loud; PRE == POST
* witness: c22, `module c; initial #1 $display("%m bi=%0d", b.i); endmodule module b; int i = 61; c kid(); endmodule module top; b mid(); … endmodule`: PRE = POST (§4.5.656's tip) `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `b.i` (no such cross-instance net or parameter)`; iverilog 13.0 = verilator 5.054 `top.mid.kid bi=61`
* witness: c02, IEEE §23.8's own example: PRE = POST W3057 (auto-top selected 2 roots, `a` and `d`) and `undeclared hierarchical write target `b.i` (no such cross-instance net)` three times; iverilog 13.0 = verilator 5.054 `1 5 2 6 2 2 4 8`
* IEEE 1800-2017 §23.8
* note (2026-12-11, batch 7's differential lens N2, local run log): `IEEE_CHECKLIST.md` checks §23.8; this entry is a counterexample to that box, which this landing does not change
* status: OPEN

#### `class-method-module-scope` — a class method reading the enclosing module's variable or task is E3010 · **OPEN**
* symptom: a method of a class declared inside a module that reads the module's variable or calls the module's task by its bare name is refused E3010 under the class method's minted scope; loud; PRE == POST
* witness: a20, `module top; int mval = 9; class C; int k = 2; function int f(); return k + mval; endfunction endclass …`: PRE = POST (§4.5.656's tip) `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `$class$C$f.mval` [in $class$C$f]`; iverilog 13.0 = verilator 5.054 `f=11`
* witness: a45 (a task `note` called from a class task: `call to undeclared task `note` [in $class$K$run]`; both oracles `hits=7`), e36 (in an instance-array element: `$class$K$g.mv`; both oracles `top.u[0] g=13`, `top.u[1] g=13`), s2_cls (both oracles `get=6`): each PRE = POST
* oracles: 2 oracles
* note (2026-12-11, batch 7's differential lens N3 and soundness lens, local run log): the name a refusal prints is the minted `$class$…` scope, not the user's
* status: OPEN

#### `esc-inst-array-name-collide` — an instance array `\u ` beside an instance `\u[1] ` is E3009 redeclared · **OPEN**
* symptom: an instance array named with the escaped identifier `\u ` and a separate instance named `\u[1] ` make one scope text, so the second is refused as a redeclaration; loud; PRE == POST
* witness: f07, `sub #(1) \u [1:0] (); sub #(5) \u[1] ();` with `$display("%0d %0d", \u [1].s, \u[1] .s)`: PRE = POST (§4.5.656's tip) `error[VITA-E3009] E-ELAB-UNSUPPORTED: net/variable `top.\u[1].s` redeclared (duplicate declaration) [in top.\u[1]]`; iverilog 13.0 = verilator 5.054 `1 5`
* IEEE 1800-2017 §5.6.1
* note (2026-12-11, batch 7's differential lens N5, local run log): one scope text for two scopes, the root §5.2 Q-SCOPEBIND's B1b re-entry names
* status: OPEN

#### `empty-positional-arg` — an empty positional argument `f(,2)` taking a default is E2002 · **OPEN**
* symptom: a call that leaves a positional argument empty so it takes its default (`f(,2)`) is refused at parse; loud; PRE == POST
* witness: a17, `function automatic int f(int a = x, int b = x + 1);` called `f()`, `f(1)`, `f(,2)`: PRE = POST (§4.5.656's tip) `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected expression, found ','`; iverilog 13.0 = verilator 5.054 `f()=45` / `f()=78 f(1)=18 f(,2)=72`
* IEEE 1800-2017 §13.5.3 (its example `fun( , "yes" );`)
* note: batch 7's differential lens N7, local run log
* status: OPEN

#### `pkg-scoped-class-type` — a package-scoped class type `p::C a;` in a module is E2002 · **OPEN**
* symptom: a variable declared with a package-scoped class type (`p::C a;`) in a module is refused at parse; loud; PRE == POST
* witness: h16, `package p; class C; int v = 5; … endclass endpackage` and in `top` a class `C` of its own, `p::C a; C b;`: PRE = POST (§4.5.656's tip) `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found '::'` (and two follow-on E2002); iverilog 13.0 = verilator 5.054 `5 12`
* IEEE 1800-2017 §26.3
* note: batch 7's differential lens N8, local run log
* status: OPEN

#### `fn-body-wildcard-import` — `import p::*;` inside a function body is E2002 · **OPEN**
* symptom: a package import declaration inside a function body is refused at parse; loud; PRE == POST
* witness: h21, `function automatic int f(int a); import p::*; return pf(a) + K; endfunction` with a module `int K = 100;`: PRE = POST (§4.5.656's tip) `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected statement, found keyword 'import'`; iverilog 13.0 = verilator 5.054 `f=9 K=100`
* IEEE 1800-2017 §26.3
* note: batch 7's differential lens N9, local run log
* status: OPEN

#### `gen-block-enum-labels` — an enum typedef declared in a gen-for block: its labels are E3010 · **SPLIT**
* symptom: the labels of an enum typedef declared inside a generate-for block are refused as undeclared names; loud; PRE == POST
* witness: h22, `for (genvar i = 0; i < 2; i++) begin : g typedef enum int {A2 = 10 + i, B2} f_t; f_t v = B2; … end`: PRE = POST (§4.5.656's tip) `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.g[0].B2` [in top.g[0]]` (and `top.g[1].B2`)
* oracles split: iverilog 13.0 refuses (`t.sv:5: error: Unable to bind wire/reg/memory `B2' in `top.g[0]'`); verilator 5.054 `top.g[0] v=11` / `top.g[1] v=12` / `w=2`
* IEEE 1800-2017 §6.19
* note: batch 7's differential lens N10, local run log
* status: SPLIT

#### `gen-if-wildcard-import-cond` — a gen-if condition reading a wildcard-imported string parameter is refused · **OPEN**
* symptom: a generate-if condition in a module that reads a string `localparam` its package import (`import p::*;`) makes visible is refused E3010; loud; PRE == POST
* witness: slc_ia3_one, `package p; localparam X = "a"; endpackage module m; import p::*; if (X == "a") begin : g1 … end else begin : h1 … end endmodule` under `module t; localparam int X = 5; m u (); endmodule`: PRE = POST (§4.5.656's tip) `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: generate-if condition is not a constant: undefined name `X` is not a constant [in t.u]`
* witness: slc_ia3, the same with `m u[1:0] ();`: PRE = POST twice `generate-if condition is not a constant: a condition that holds a string literal reads only a parameter declared once in the module, outside every `generate` region and block, as an `int`, an `integer` or a type with a packed range; it does not read `X` [in t.u[1]]` (and `[in t.u[0]]`)
* oracles: iverilog 13.0 = verilator 5.054 `G1 then t.u[0].g1` / `G1 then t.u[1].g1`
* IEEE 1800-2017 §26.3
* note (2026-12-11, batch 7's soundness lens F-2 and main's ruling R7-1, local run log): with §5.2 Q-SCOPEBIND's B3k walk on, slc_ia3 printed the scalar's text (`undefined name `X``), refusing no design PRE accepted; the walk is off at §4.5.656 and both texts are PRE's; the root (a generate-if condition does not see a wildcard import) is pre-existing
* status: OPEN

#### `gen-scope-hier-real-param` — a gen-for block's real localparam read as `g[0].R` is E3010 · **OPEN**
* symptom: a `real` localparam declared in a generate-for block, read from the module by its hierarchical name `g[0].R`, is refused E3010; loud; PRE == POST
* witness: gp1, `parameter real R = 1.5;` and `for (genvar i = 0; i < 2; i++) begin : g localparam real R = 2.5 + i; … end` with `$display(… g0R=%0.1f", …, g[0].R)`: PRE = POST (§4.5.656's tip) `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `g[0].R` (no such cross-instance net or parameter)`
* oracles: iverilog 13.0 `g0R=2.5`; verilator 5.054 `g0R=1.5` (it reads the module's `R`, wrong by IEEE)
* IEEE 1800-2017 §23.6, §27.6
* note: batch 7's soundness lens F-3, local run log
* status: OPEN

#### `child-init-use-location` — an undeclared name in a child's net initializer is reported at the instantiation · **OPEN**
* symptom: a child module's net declaration initializer reading a name the child does not declare (the parent's net) is refused, rightly, but at the parent's instantiation line, not at the use; loud; PRE == POST
* witness: ia8_one, `module sub; wire [7:0] q = w + 8'd1; … endmodule` (the use at line 3, column 18) under `module top; wire [7:0] w = 8'd5; sub u (); … endmodule` (the instantiation at line 8): PRE = POST (§4.5.656's tip) `t.sv:8:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u.w` [in top.u]`
* oracles: iverilog 13.0 `t.sv:3: error: Unable to bind wire/reg/memory `w' in `top.u'`; verilator 5.054 `%Error: t.sv:3:18: Can't find definition of variable: 'w'`
* IEEE 1800-2017 §23.9 (the refusal is right; its location is the defect)
* note: batch 7's soundness lens F-11, local run log
* status: OPEN

#### `real-in-packed-pattern-refused` — a real value in a packed-struct assignment pattern is refused as a size cast · **LOUD**
* witness: g11_packed_pattern_real_elem (`typedef struct packed { logic [7:0] a; logic [7:0] b; } p_t;`, `r = 3.6`; `p = '{a: r, b: 2.4};`, `p = '{r + 1, -1.5};`, `p = '{default: r};`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`): PRE = POST rc 1 `t.sv:6:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: size cast is not defined on a real operand (use int'/longint') [in top]`, twice for line 6 and twice for line 7
* oracles: verilator 5.054 `PP1 0402`, `PP2 05fe`, `PP3 0404`; iverilog 13.0 `t.sv:6: syntax error`; 1 oracle
* note: batch 8's boundary differential review lens-diff F-D6; legal code refused, so loud, not silent
* status: LOUD

#### `hier-struct-member-refused` — a member of a child's struct variable through a hierarchical name is refused · **LOUD**
* witness: c09_struct_param_typedef (`sub #(.W(6)) u();`, in `sub`: `typedef struct packed { logic [W-1:0] a; logic [2*W-1:0] b; } s_t; s_t s;`; `u.s.a + 1`, `u.s.b`, `$bits(u.s.a)`, `{u.s.b, u.s.a}`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`): PRE = POST rc 1 ``t.sv:7:31: error[VITA-E3009] E-ELAB-UNSUPPORTED: $bits of hierarchical `u.s.a`: not a net or parameter with a static width (a string has none; an unknown name is one)`` and ``t.sv:6:5: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `u.s.a` (no such cross-instance net or parameter)`` (and the same E3010 for `u.s.b` at lines 6 and 8)
* oracles: iverilog 13.0 = verilator 5.054 `SP1 3f001 18`, `SP2 00000040 001`, `SP3 6`, `SP4 0007f`; 2 oracles
* note: batch 8's boundary differential review lens-diff F-D7; the whole `u.s` and `$bits(u.s)` (line 5) are not refused
* status: LOUD

#### `udp-state-b-in-state-field` — `b` in a sequential UDP's current-state column is refused · **OPEN**
* cause: `hdl-parser/src/udp.rs` accepts only `0 1 x ?` in the current-state field
* witness: a03 (`0 ? : b : - ;`) and udp_state_b__sp; PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `t.sv:7:5: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected a UDP state symbol (0 1 x ?), found keyword 'endtable'` (a03)
* oracles: iverilog 13.0 = verilator 5.054 `A03 q=1` `A03 q=1` `A03 q=0`
* IEEE 1800-2017 Table 29-1 (ieee1800-2017.txt:38243-38245): `b` is "Permitted in the input fields of all UDPs and in the current state field of sequential UDPs"
* note: batch 9's differential review, round 2 (F-L2-2) and its fix round's re-plan (F-UDPSTATE-B); `docs/IEEE_CHECKLIST.md` 29.3.6
* status: OPEN

#### `udp-instance-delay-read-as-params` — a UDP instance's delay `#(d1, d2)` is read as a parameter override · **OPEN**
* cause: the instance path treats a UDP instance's `#(...)` as parameter overrides
* witness: a10 (`inv1 #(d1, d2) g (o, a);` on a UDP `inv1`); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `t.sv:13:20: error[VITA-E3002] E-ELAB-PORT-MISMATCH: more positional parameter overrides than module parameters [in top.g]`
* oracles: iverilog 13.0 `A10 t=3000 o=1|t=6000 o=1|t=8000 o=0`; verilator 5.054 `A10 t=3000 o=1|t=6000 o=0|t=8000 o=0` (both accept; they split on the delay value)
* note: batch 9's differential review, round 2 (F-L2-3)
* status: OPEN

#### `named-block-var-hier-read` — a hierarchical read of a named block's variable is refused · **OPEN**
* cause: the hierarchical resolver has no route into a named procedural block's locals
* witness: a24_namedblock_esc (`initial begin : \b1 int q; ... end` read as `b1.q`; its plain twin the same); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `` t.sv:1:47: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `b1.q` (no such cross-instance net or parameter) ``
* oracles: iverilog 13.0 = verilator 5.054 `A24 top.b1 q=1`
* note: batch 9's differential review, round 1 (F6)
* status: OPEN

#### `package-name-space-order` — a package named like a module or an earlier interface is a duplicate unit · **OPEN**
* cause: the run's item loop files a package named like a module or an earlier interface as E2001 (`elaborate/src/driver.rs`, the filing rule `Bindings::pkg_get` restates); b20_pkg_like_iface_later (package `p`, then interface `p`) runs `B20 X=20`: the outcome depends on order
* witness: b17_pkg_named_like_module (module `p` + package `p`) and b19_pkg_like_iface_earlier (interface `p`, then package `p`); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `` error[VITA-E2001] E-DUP-UNIT: design unit `p` declared more than once `` (b17, b19)
* oracles: verilator 5.054 `B17 X=17`; iverilog 13.0 = verilator 5.054 `B19 X=19`
* IEEE 1800-2017 §3.13 b) (ieee1800-2017.txt:2186-2188): packages have their own name space
* note: batch 9's differential review, round 1 (F5); structure review 3's row W5 (one name-space filing) is its structural home
* status: OPEN

#### `begin-keywords-1364-ignored` — `` `begin_keywords "1364-2005" `` does not free a 1800 keyword as a name · **OPEN**
* cause: `hdl-preprocess/src/directives.rs:75` consumes `` `begin_keywords `` and its spec; the lexer's keyword set is fixed (IEEE 1800-2017 Table B.1)
* witness: a89_begin_keywords_logic (`wire \logic ; assign logic = 1'b1;` under `` `begin_keywords "1364-2005" ``); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `t.sv:2:34: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'logic'`
* oracles: iverilog 13.0 = verilator 5.054 `A89 v=1`
* IEEE 1800-2017 §22.14 (ieee1800-2017.txt:31440-31443)
* note: batch 9's differential review, round 1 (F11)
* status: OPEN

#### `priority0-is-not-a-keyword` — a plain identifier `priority0` is refused as a keyword · **OPEN**
* cause: `hdl-lexer/src/lib.rs:705` (`"unique0" => Unique0, "priority0" => Priority0`): `priority0` is in vita's keyword table, not in Table B.1
* witness: a27_priority0's plain twin (`logic [3:0] priority0;`); the escaped cell `\priority0 ` runs `A27 v=7 top` on both; PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `t.sv:1:25: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'priority0'`
* oracles: iverilog 13.0 and verilator 5.054 run the escaped cell `A27 v=7 top`
* IEEE 1800-2017 Annex B, Table B.1 (no `priority0`)
* note: batch 9's differential review, round 1 (F2); the same root as the PROBE_CATALOG `priority0` rows
* status: OPEN

#### `nested-sformatf-refused` — a `$sformatf` nested in another one's arguments is refused · **OPEN**
* cause: the hoist (`elaborate/src/hoist/sformatf.rs`, `hoist_sformatf_children`) does not descend a `$sformatf`'s own arguments, though its module doc says a nested one is rendered first
* witness: h6_sf_nested (`s = $sformatf("<%s>", $sformatf("%0d", c));`); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `t.sv:4:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: $sformatf is supported only as the direct rhs of a blocking assignment (v7) [in top]`
* oracles: iverilog 13.0 = verilator 5.054 `H6a <5>`, `H6b x<5>`
* note: batch 9's soundness review, round 2 (F10); the doc line went with `B10-COMMENTS` (batch 10)
* status: OPEN

#### `lib-package-and-bind-not-found` — a `-L` library does not supply its packages or `bind` targets to `velab` · **OPEN**
* cause: `velab`'s library loading files only modules and interfaces
* witness: b39_lib_pkg_mod_top, b42_lib_bind_across_files, b54_L_dup_package, b55_L_iface_vs_package (the same files one-shot run); PRE = batch 8's binary `c6115da5`, POST = batch 9's U2 binary `1feb73d2` (the reviews' runs; not re-run at `3fda037d`, whose later commits touch no library code path by their messages): PRE = POST staged `-L` velab rc 1: b39 `myp::K` unknown; b42 `bind checker module chk not found`; b54 / b55 `` error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::X` does not name a package constant or variable `` (one-shot: b39 `r=37`, b42 `chk=42`)
* oracles: the one-shot runs of the same files as the reference (no library flow in the oracles)
* note: batch 9's agy differential review (F-5) and differential review (F10); S2's duplicate-package filing rule is unreachable through `-L` today
* status: OPEN

#### `cu-localparam-over-generate-declaration` — a unit's `localparam` and the module's own `localparam` of its name in a `generate` region are a duplicate · **OPEN**
* cause (read at `3ac5fb47`): `hdl-parser/src/module_items.rs:69` `inject_cu_items_filtered` copies the unit's declarations into the module except those of the kinds it collects; an item of a `generate … endgenerate` region is not collected (the match ends in `_ => {}`, :129), so the copy and the module's own declaration meet in one scope
* witness: `localparam int X = 1;` at the unit and `module top; generate localparam int X = 2; endgenerate wire [7:0] w = X; localparam int Y = X + 10; …`: main = pre `error[VITA-E3009] E-ELAB-UNSUPPORTED: duplicate declaration of parameter `X`: this `localparam` repeats the `localparam` already declared in this scope` at the region's `X`, with a note at the unit's
* oracles: iverilog 13.0 = verilator 5.054 `w=2 Y=12`
* IEEE 1800-2017 §3.12.1 (a unit's declarations are outside the module's scope), §23.9, §27.2 (an unlabelled region is transparent: its declarations belong to the module scope, where `X` is declared once)
* note: the silent half is `unit-constant-over-module-let`
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b review (F12)
* status: OPEN

#### `library-unit-import-leak` — a compilation unit's `import` of a library is in force in a second unit of the same work library · **OPEN**
* symptom: with two units compiled into one work library, the wildcard import written in the first unit (`import p::*;` in front of its module) is in force in the second, so a name that the second unit's text implies as a net (`assign K = 1'b1;`) is E3009 "resolves to a constant"
* witness: a.sv `package p; localparam int K = 5; endpackage import p::*; module a(output logic [7:0] o); assign o = K; endmodule`, b.sv `module top; wire [7:0] o; a u(.o(o)); assign K = 1'b1; wire y; assign y = K; initial begin #1 $display("o=%0d y=%b K=%b", o, y, K); end endmodule`: `vcmp --work work=wl a.sv`, `vcmp --work work=wl b.sv`, `velab -L work=wl --top top`: main = pre rc 1 `error[VITA-E3009] E-ELAB-UNSUPPORTED: `K` here resolves to a constant (parameter / localparam / genvar / enum label), which shadows the net of the same name` [in top]; the one-shot `vita a.sv b.sv` the same
* oracles: the oracles have no library flow; b.sv's text run alone with a module `a` of its own and no import (`assign o = 8'd5`): main = pre = iverilog 13.0 `o=5 y=1 K=1`, K an implicit net
* IEEE 1800-2017 §3.12.1 (a compilation unit's declarations and imports are its own), §6.10
* cause (not traced): the S5b plan's row R24 records that one coordinate space per unit is false for a library compose (`vcmp --work` twice, `velab -L`)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b review (F14)
* status: OPEN

#### `gen-block-struct-member-refused` — a member of a packed struct declared in a generate block, read through the block's path, is refused · **OPEN**
* symptom: `g[0].s.a` and `g.p.hi`, a member select of a struct variable declared inside a generate block, are E3010 `undeclared hierarchical name`; the whole struct (`g.p`) reads right
* witness: p17, `typedef struct packed { logic [7:0] a; logic [7:0] b; } st_t;` and `for (i = 0; i < 2; i = i + 1) begin : g st_t s; initial begin s.a = 8'd10 + i; s.b = 8'd20 + i; end end`, `$display("p17=%0d,%0d", g[0].s.a, g[1].s.b)`: main = pre `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `g[0].s.a` (no such cross-instance net or parameter)`
* witness: kd24, `if (1) begin : g p_t p; … end` and `$display("%h %h %h", p, g.p, g.p.hi)`: main = pre E3010 `g.p.hi`
* oracles: iverilog 13.0 = verilator 5.054 `p17=10,21` and `12 a1 a`
* IEEE 1800-2017 §23.6, §7.2.1 (a packed struct's member is selected by name)
* note: the sibling of `hier-struct-member-refused` (a child instance's struct), through a generate block's path
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5a lenses (agy-diff F4, lens-d P7 kd24)
* status: OPEN

#### `hier-enum-label-refused` — an enum label of a child instance read through its instance name is refused · **OPEN**
* symptom: `l.AA`, the label of an enum type declared in module `leaf`, read from the parent through the instance name `l`, is E3010; `l.PP` for a `localparam` of the same module reads right
* witness: kh23, `module leaf; typedef enum int {AA=5, BB=6} e_t; e_t e; initial e = BB; endmodule`, `module t; leaf l(); initial #1 $display("%0d %0d", l.e, l.AA); endmodule`: main = pre `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared hierarchical name `l.AA` (no such cross-instance net or parameter)`
* oracles: iverilog 13.0 = verilator 5.054 `6 5`
* IEEE 1800-2017 §6.19 (enumeration names are declared in the enclosing scope), §23.6
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5a differential review (lens-d P7 kh23)
* status: OPEN

#### `class-field-init-package-constant` — a class field's default naming a package constant is refused · **OPEN**
* symptom: `int v = pa44::W;` as a class field default is E3009 "a non-constant class field initializer is outside the N7 MVP"; the same value assigned in the constructor runs
* witness: pa44, `package pa44; parameter int W = 7; endpackage` and `class K; int v = pa44::W; function int dbl(); return v * 2; endfunction endclass`: main = pre `error[VITA-E3009] E-ELAB-UNSUPPORTED: a non-constant class field initializer is outside the N7 MVP (assign it in the constructor)`; with `function new(); v = pa44::W; endfunction` instead: `dbl=14`
* oracles: iverilog 13.0 = verilator 5.054 `dbl=14`
* IEEE 1800-2017 §8.5 and A.1.9 (`class_property ::= … data_declaration`, which takes an initializer, §6.8), §26.2 (a package constant is visible by its scoped name)
* cause (read at `3ac5fb47`): `elaborate/src/classes.rs:356`
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S4 differential review (lens-diff F5)
* status: OPEN

#### `enum-type-cast-refused` — a cast to an enum type, `e_t'(2)`, is refused · **OPEN**
* symptom: `q_t'(expr)` with `q_t` an enum typedef is E3009 for a module's own enum, for one imported by name or by wildcard from a package, and `pa42::q_t'(2)` with the scoped name is E3009 with another text ("size cast width must be a positive constant expression")
* witness: pa42, `package pa42; typedef logic [9:0] w_t; typedef enum {Q0, Q1, Q2} q_t; endpackage`, `module t; pa42::q_t q; initial begin q = pa42::q_t'(2); $display("%0d %s %0d", $bits(pa42::w_t), q.name(), q); end`: main = pre `error[VITA-E3009] E-ELAB-UNSUPPORTED: size cast width must be a positive constant expression`; the module's own `typedef enum {Q0, Q1, Q2} q_t;` with `q = q_t'(2)`, and `import pa42::*` or `import pa42::q_t` with `q_t'(2)` or `q_t'(k)`: `error[VITA-E3009] … typedef/class cast `name'(expr)` is outside the v1 cast scope`
* oracles: iverilog 13.0 = verilator 5.054 `10 Q2 2` (pa42), `2 Q2` on the others
* IEEE 1800-2017 §6.24.1 (a cast to any type, including an enumeration type)
* cause (read at `3ac5fb47`): `elaborate/src/expr_cast.rs:216` (the typedef-cast refusal) and :96 (the scoped spelling reaches the size-cast arm); `hdl-parser/src/typedefs.rs:13` `simple_typedef_cast` answers only atom and `bit` typedefs (`typedef-atom-cast` is its sibling)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S4 differential review (lens-diff F4; the module-own and imported forms measured at the landing docs)
* status: OPEN

#### `integer-unsigned-return-refused` — a function whose return type is `integer unsigned` is a parse error · **OPEN**
* symptom: `function automatic integer unsigned f(...)` is E2002 "expected identifier, found keyword 'unsigned'" and a cascade; `int unsigned`, `byte unsigned` and `integer unsigned` as a parameter or variable type run
* witness: integer_u__ashr, `package pk; function automatic integer unsigned f(input int n); f = 32'hFFFF_FFF0; f = f + n; endfunction … endpackage`, `localparam longint Q = pk::f(1) >>> 4;`: main = pre `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'unsigned'` at the return type, then `expected ';' after function header` and `expected statement`
* oracles: iverilog 13.0 = verilator 5.054 `R=268435455` (integer_u__param_cmp: `R=1`)
* IEEE 1800-2017 §6.11.1, A.2.6 (`function_data_type_or_implicit` takes `data_type`, whose `integer_vector_type`/`integer_atom_type` carries `[ signing ]`)
* note: the source of the BLKLEAK row's measurement F10 said the parser "loses `unsigned`" (read, not run); run at the landing docs it is a refusal
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's BLKLEAK row measures (its F10)
* status: OPEN

#### `foreach-packed-array-refused` — `foreach` over a packed array is refused with an enum text · **OPEN**
* symptom: `foreach (p[k])` over `logic [1:0][3:0] p` is E3009 "enum method `p.first` is unavailable: the enum type of `p` was not registered ..." (and the same for `p.next`), where the loop is legal and runs
* witness: f2_foreach_packed, `module top; logic [1:0][3:0] p; initial begin p=8'ha5; foreach (p[k]) $display("%0d %h", k, p[k]); end endmodule`: main = g1a `error[VITA-E3009] E-ELAB-UNSUPPORTED: enum method `p.first` is unavailable: the enum type of `p` was not registered, which happens when a label's value is not a parse-time constant ...`
* oracles: iverilog 13.0 = verilator 5.054 `1 a` / `0 5`
* IEEE 1800-2017 §12.7.3 (ieee1800-2017.txt:14091-14092): "The foreach-loop construct specifies iteration over the elements of an array. Its argument is an identifier that designates any type of array ..."
* cause (read at `2ccf1d4b`): `hdl-parser/src/stmt_ctl.rs:515-527` desugars `foreach` to `arr.first(i)` / `arr.next(i)` and "anything that is not a dyn handle gets the method-call loud error at elaborate"; the reader of that error is the enum-method one (`elaborate/src/hier_defer/read.rs:446`), so a packed array gets its text
* note: a `foreach` over a frame-local array is `frame-array`'s (E3009 too); the text here is wrong for a packed vector, the refusal is the same family
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's boundary differential review (its N2)
* status: OPEN

#### `method-bare-call-statement-refused` — a class method called by its bare name as a statement from another method is E3010 · **OPEN**
* symptom: `bump();` as a statement inside another method of the same class (or of a derived class) is E3010 "call to undeclared task `bump`", for a void function and for a task; `this.bump();` and the bare call inside an expression run
* witness: f3b_own_method_bare, `class A; int x=1; function void bump(); x=x+1; endfunction function void two(); bump(); bump(); endfunction endclass` in `module top;` with `b.two(); $display("%0d", b.x);`: main = g1a `error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: call to undeclared task `bump` [in $class$A$two]`
* witness: g3b_task_bare, `class A; int x=1; task bump(); x=x+1; endtask task two(); bump(); endtask endclass` (unit scope) and f3_inherited_method_bare, `class B extends A; function void two(); bump(); bump(); endfunction endclass`: the same refusal, `[in $class$A$two]` and `[in $class$B$two]`; g3_this_call (`this.bump();`) is right on both
* oracles: iverilog 13.0 = verilator 5.054 `3` (f3b_own_method_bare), `2` (g3b_task_bare), `3` (f3_inherited_method_bare)
* IEEE 1800-2017 §13.5 (ieee1800-2017.txt:14715): "Tasks and void functions are called as statements within procedural blocks"
* cause (read at `2ccf1d4b`): `elaborate/src/inline_task.rs:216-236`, a bare-name call statement is looked up in `task_table` through `resolve_rtn_key` and a method of the enclosing class is not filed there; the error is :234. Not traced further
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's boundary differential review (its N3)
* status: OPEN

#### `foreach-package-scoped-array-refused` — `foreach (p::A[k])` is E2002 · **OPEN**
* symptom: the array of a `foreach` named through a package (`p::A`) is refused at parse; E2002 "expected '[', found '::'" and three follow-on lines
* witness: f4_foreach_pkg_scoped, `package p; int A [0:2]='{4,5,6}; endpackage`, `module top; int s; initial begin #1 s=0; foreach (p::A[k]) s=s+p::A[k]; $display("%0d", s); end endmodule`: main = g1a `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '[', found '::'` at 2:52
* oracles: verilator 5.054 `15`; iverilog 13.0 `syntax error`
* IEEE 1800-2017 A.6.8 (ieee1800-2017.txt:13979, :53779-53780): `foreach ( ps_or_hierarchical_array_identifier [ loop_variables ] ) statement`, and `ps_or_hierarchical_array_identifier ::= [ implicit_class_handle . | class_scope | package_scope ] hierarchical_array_identifier`
* cause (read at `2ccf1d4b`): `hdl-parser/src/stmt_ctl.rs:533-537`, `parse_foreach` takes one `self.ident()` and then expects `[`
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's boundary differential review (its N4)
* status: OPEN

#### `ordering-method-with-clause-refused` — `q.sort with (expr)` and `q.sort() with (expr)` are E2002 · **OPEN**
* symptom: an ordering method with a key expression is refused at parse, in both spellings: "expected ';', found identifier 'with'" after `q.sort()`, "expected '=' or '<=' after lvalue, found identifier 'with'" after `q.sort`; `rsort` alike
* witness: key_sort, `module top; int q[$] = '{5,1,9,3,9}; initial begin q.sort with (-item); foreach (q[i]) $write("%0d ", q[i]); $display; end endmodule`: main (`35bb2b16`) E2002
* oracles: verilator 5.052 `9 9 5 3 1` (`rsort`: `1 3 5 9 9`); Icarus 13 has no `with` clause (not run)
* IEEE 1800-2017 §7.12.2 (the ordering methods take a `with` clause) and A.8.2 `array_manipulation_call`
* cause (read at `35bb2b16`): `hdl-parser/src/stmt.rs`, `parse_assign_or_call`: a call statement takes `with` only before `{` (`randomize`), and `Stmt::UserTaskCall` has no place for the key; the engine's sort has no key expression either, so this is more than a parser row
* source: the census of the closed row `array-method-without-parentheses-refused` (2026-12-25)
* status: OPEN

#### `randomize-with-without-parentheses-refused` — `k.randomize with {…}` is E2002 · **OPEN**
* symptom: an inline constraint block after `randomize` without parentheses is refused, as a value (`s = k.randomize with {x == 5;};`) and under `void'( )`; `k.randomize() with {…}` is taken
* witness: rand, `class K; rand int x; endclass module top; K k; int s; initial begin k = new; s = k.randomize with {x==5;}; $display("%0d %0d", s, k.x); end endmodule`: main (`35bb2b16`) E2002
* oracles: none; verilator 5.052 refuses it too ("syntax error, unexpected with-then-{")
* IEEE 1800-2017 A.8.2: `randomize_call ::= randomize { attribute_instance } [ ( [ variable_identifier_list | null ] ) ] [ with … ]`, the parentheses are optional
* source: the census of the closed row `array-method-without-parentheses-refused` (2026-12-25)
* status: OPEN

#### `empty-concat-assign-refused` — `q = {};` and `d = {};` are E2002 · **OPEN**
* symptom: assigning the empty unpacked array concatenation, the usual way to clear a queue or a dynamic array, is refused: E2002 "expected expression, found '}'"; in a module, in a local of an automatic function and in a task alike
* witness: c4_empty, `module top; int q[$] = {1, 2}; int d[]; string s; initial begin q = {}; $display("%0d", q.size()); q.push_back(4); d = new[2]; d = {}; $display("%0d %0d", q.size(), d.size()); end endmodule`: main = g1a E2002 at 1:70 and 1:133; c5_empty_local (`int q[$]; q = {};` in `function automatic int f(input int k)`) at 1:67; c6_empty_task (`task clear(); q = {}; endtask`) at 1:42
* oracles: iverilog 13.0 = verilator 5.054 `0 | 1 0` (c4_empty); verilator `3` (c5_empty_local; iverilog aborts, rc -6) and `empty` (c6_empty_task; iverilog stops on an assertion of its own)
* IEEE 1800-2017 §7.10.4 (ieee1800-2017.txt:7053): `q = {};  // q.delete()`, §7.10.2 (:6914) "empty queue can be denoted by an empty unpacked array concatenation {}, as described in 10.10", A.8.1 `empty_unpacked_array_concatenation ::= { }` (:53433)
* cause (read at `2ccf1d4b`): `hdl-parser/src/expr.rs:476-484`, `brace_expr` bumps `{` and parses `self.expr(0)` with no arm for `}`
* note: the usual way to clear a queue in a testbench; a small parser row (batch 11)
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: main's check of the queue-clearing idioms (2026-12-24)
* status: OPEN

#### `class-specialization-block-local-refused` — a specialized class handle declared as a local of a procedural block is E2002 · **OPEN**
* symptom: `C #(9) h;` as a declaration inside a `begin .. end` of an `initial` (and, by the census, of a routine) is E2002 "expected '=' or '<=' after lvalue, found '#'"; the same declaration at module level and in an interface is taken
* witness: n1_block_local, `class C #(parameter int W = 4); function int g(); return W; endfunction endclass`, `module top; initial begin C #(9) h; h = new; $display("g=%0d", h.g()); end endmodule`: main = g1a `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found '#'` at 2:29
* oracles: verilator 5.054 `g=9`; iverilog 13.0 `syntax error` (no parameterized class)
* IEEE 1800-2017 §8.25 (ieee1800-2017.txt:8299) and §6.8: a handle of a specialized class is declared like any variable, in a block too
* cause: not traced; the statement parser does not take a class type with a parameter value assignment as the start of a block declaration
* note: `gen-block-class-specialization` (§2) is the silent face in a generate block
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: found beside the S8 census's N1 (its a01, a04, a05 programs are the routine forms, not run here)
* status: OPEN

#### `builtin-method-without-parentheses-refused` — `a.size` and `q.size` without parentheses are E3010 · **OPEN**
* symptom: a built-in array method written without its empty parentheses is refused as an undeclared hierarchical name: `j = a.size;`, `if (q.size == 2)`, `wait (q.size == 2)`; `a.size()` is taken
* witness: size_noparen_each, `module top; int q[$] = '{1, 2}; int a[] = '{1, 2, 3}; int j, k; initial begin j = a.size; $display("a=%0d", j); end endmodule`: main = g1a E3010 ``undeclared hierarchical name `a.size` (no such cross-instance net or parameter)``; iverilog 13.0 = verilator 5.054 `a=3`
* witness: qsize_noparen (`n = q.size;` and `if (q.size == 2) $display("two");` over a queue of two): the same E3010 for `q.size`, both oracles `n=2 | two`; qsize_wait_noparen (`wait (q.size == 2)` and two pushes at time 5): E3010, both oracles `woke t=5 | end`; `m.num` of an associative array and `s.len` of a string are refused the same way (vita only, no oracle run)
* IEEE 1800-2017 §7.5.2 (ieee1800-2017.txt:6483): the standard's own line `int j = addr.size;`; A.8.2 (:53457-53458) `method_call_body ::= method_identifier { attribute_instance } [ ( list_of_arguments ) ]`, the argument list is optional; §13.5.5 (:14925-14927) names the empty parentheses as optional for a void function and a class function method, which the 7.5.2 line goes beyond
* cause: not traced; `a.size` is read as a hierarchical name and the method table is consulted for a call only
* note: the usual spelling in a testbench; the first witness of the closed `wait-heap-container` (batch 10's group 1) was this spelling
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: found while checking the wait entries on the group-1 build (round 2 docs)
* status: OPEN

#### `wide-tree-low-bits` — a declined >64-bit tree binds its low 64 bits · **OPEN**
* A declined >64-bit tree binds its low 64 bits (`const_wide_num.rs` zero-divisor arm)
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 59): the program is refused now and was silent before, so it is a loud refusal of a legal program: REFUSED error[VITA-E3009]: the `/` operation divides by zero, which is `x` and not a constant (n59a, n59c, n59f) ; override of parameter `P` is not a constant (n59b); main and g1a stop with the same refusal (first program run again on both)

#### `fill-in-replication` — a fill in a constant replication's value list declines the concat · **OPEN**
* A fill in a constant replication's value list declines the concatenation: `localparam int I = 3; localparam logic [15:0] L = { 4'hA, {(4-I){'1}}, 8'h5C };` is E3009 "the concatenation `{…}` has no constant-fold arm", iverilog 13.0 = sv2v = verilator 5.052 `A v=155c` (b_fill_n; b_fill_z the zero-count twin, `0a5c`)
* loud (row 40 plan, local run log)
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 103): the program is refused now and was silent before, so it is a loud refusal of a legal program: REFUSED error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `L` value is not a constant: the concatenation `{…}` has no constant-fold arm [in top]; main and g1a stop with the same refusal (first program run again on both)

#### `param-select-member-width` — a parameter select as a struct member or class property width is refused · **OPEN**
* A parameter select as a struct member (E2002) or class property (E3009) width
* corpus witness row-9 V3: a package typedef member `[pt.W-1:0]` over a member of a 2294-bit struct-typed parameter (EL2 `el2_lockstep_pkg.sv:47`; verilator and sv2v `bits=8`, iverilog a syntax error; a plain `parameter int W` works)
* 2 oracles
* status: OPEN (§5.2 row 52)
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 105): the program is refused now and was silent before, so it is a loud refusal of a legal program: REFUSED E2002 struct member width must be a named integer type or a constant-literal range in v1 (105_mem, 105_sel, 105_wide) ; REFUSED E3009 undefined name `P` is not allowed in a constant range boun; main and g1a stop with the same refusal (first program run again on both)

#### `negative-ascending-index` — an index into an ascending negative packed dimension is loud · **OPEN**
* `x[-3]` on `logic [-3:0][1:0] x` is loud (`dim_coord` ascending arm)
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 138): the program is refused now and was silent before, so it is a loud refusal of a legal program: error[VITA-E3009] E-ELAB-UNSUPPORTED: a bit/part select of a packed dimension declared with a negative low bound (`logic [-3:0][1:0] x; x[-3]`) is not yet supported; main and g1a stop with the same refusal (first program run again on both)

#### `timed-block-local-task` — a block-local under a timing control in a task or function body is E3009 · **OPEN**
* symptom: A block-local declared under a timing control in a task or function body is E3009 since §4.5.611 (row 72's re-plan, option (b)).
* evidence: Before, the declaration was dropped and its name bound the task's or the caller's same-named variable (T27: a module `integer i` loop driving a task whose `@(posedge clk) begin integer i; …` loops: `n=4 i=5`, iverilog, sv2v → iverilog and verilator `n=12 i=3`; T04 `x=3` for `x=7`, T07 `outer=000000aa`, T19 `mc=9` for `3`, T21 `a=0b` for `ab`, k10 `cnt=1`, k20 `t=23` for `t=6`) or was E3010.
* Refused also where that binding happened to give the right value — ruled (re-plan S0) as right only by accident, each one edit from a wrong value on PRE: T03, T05, T09, T11, T14, T15, T24, T30, k01, k02, k03, t_later_m, v6 (twins T04, T06, T09b, T12, T14b, T15b, T24b, t_later_mc, s6)
* ruled after round 5's differential review: t01, t02, o16, X8_formal_auto_emu, X8_sib_auto_emu, X8_sib_static_emu (twins t01w `outer=aa`, t02w `b=4`, o16w and o16v `i=2`, X8_formal_static_emu `s=1 proc i=3`, X8_sib_auto_w and X8_sib_static_w `s=5`; all three oracles `outer=11`, `b=0`, `i=7`, `s=3 proc i=50`, `s=1`)
* and from earlier rounds pk9, pk13, pk28, au_in, fs1.
* Prerequisite: §5.2 row 72b
* four review rounds on the name axis (r1 F5, r2 G1, r3 K1/K2, r4 M1/M3/N1; local run log)
* oracles: 3 oracles
* status: OPEN (§5.2 row 72b)
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 161): the program is refused now and was silent before, so it is a loud refusal of a legal program: E3009 declaration under a timing control in subroutine tk (n161a, n161b, n161c); main and g1a stop with the same refusal (first program run again on both)

#### `do-while-parsed-twice` — a `do … while` body is parsed twice · **OPEN**
* A `do … while` body is parsed twice (`hdl-parser` `parse_do_while` clones it with one span), so a body whose local shadows a module variable is E3009 `redeclared (duplicate declaration)` (dw01, dw06, dw08, and under a timing control dw05, which ran right by accident before §4.5.611 and is refused now) and another body takes a wrong value (dw09 before §4.5.611)
* 3 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 173): the program is refused now and was silent before, so it is a loud refusal of a legal program: E3009 top.$blk$60.x redeclared (n173a) ; E3009 top.$blk$63.x redeclared (n173b) ; E3009 top.$blk$48.y redeclared (n173d) ; y=a0 | y=a1 (n173e); main and g1a stop with the same refusal (first program run again on both)

#### `local-shadow-formal-after` — a block-local shadowing a formal is read after its block · **OPEN (part)**
* A block-local shadowing a formal is read after its block
* 2 oracles
* closed in part (batch 10, Q-PKGBLKLEAK): a package's routine reads the formal (`named_like_a_formal`, `formal_never_used`: 5 5 before, both oracles 300 300). A module's stays the E3009 of the block-local gate
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 179): the program is refused now and was silent before, so it is a loud refusal of a legal program: E3009 block-local a is referenced outside its begin...end block (n179a, n179b, n179c); main and g1a stop with the same refusal (first program run again on both)

#### `frame-task-array-refused` — an automatic task that prints, waits or calls such a task cannot use a queue, an associative array, or a dynamic array of strings or reals of its own · **OPEN**
* symptom: `task automatic send(input int n); byte q[$]; for (int i = 0; i < n; i++) q.push_back(i); foreach (q[i]) begin #1; $display("%0d", q[i]); end endtask` is E3009 "frame task `send` body uses an unpacked ARRAY declared local to this task", an everyday form in a test bench
* runs: a fixed-size array and a dynamic array of integers, in the same task
* wider since batch 10 (accepted by name; docs/PRODUCT.md, trade-offs, row 3): an automatic task with a QUEUE local (of `int` or `string`) that calls another task which prints or waits is refused whatever the two are called. Until then it was refused only when the task itself printed or waited, or when the callee's name sorts before the caller's; in the other order it ran: right when the callee only prints and the size is not asked (4 of 210 programs), wrong or fatal else (14)
* of the other kinds (an associative array, a dynamic array of strings, an array of reals) only these are new: the task asks the array's size (`$size(a)`; it was answered from a stand-in of one element, right by accident in 8 of 44 programs), or nothing uses the array and its name also stands as a struct's field or a named argument inside an expression, or two such arrays share the name
* right since batch 10: a fixed `int` array beside such a call (6 of the 210 programs, wrong or fatal before)
* in a function the same arrays are silently wrong: §2 `frame-local-array`; the fix is the same, such an array on the heap for each activation
* IEEE 1800-2017 §7.10, §13.3.2; oracle: verilator 5.054
* status: OPEN

#### `everyday-forms-refused` — forms of everyday test benches that are refused and stood in no entry · **OPEN**
* each line was run once at batch 10's landing docs and once on batch 9's binary: refused by both, run by verilator 5.054, and by iverilog 13.0 where it is named
* `@(posedge d[2])`, the edge of a bit that is not the lowest: E3009 (iverilog too)
* `pullup (n);`: E2002 (iverilog too)
* `x('{tag: 3, val: 12});`, a keyed pattern as a task's argument: E3009
* `if ($cast(y, b))` and `if (m.first(k)) do .. while (m.next(k));`: E3009, only `ok = $cast(..)` and `st = m.first(k)` run
* `p = q[0];` where `q` is a queue of class handles: E3009
* `generate case (MODE)` over a string parameter: E3010 (iverilog too); `if (MODE == "fast")` runs
* `foreach (s[i])` over a string: E3009
* a constant function with a `string` result, `localparam string S = f(1);`: E3009
* `while (r * 0.5 < n)` or another real condition in a constant function: E3009 (iverilog too)
* `mon m1[2]();`, an array of instances by its size: E3009 (iverilog too); `[0:1]` runs (IEEE 1800-2017 §23.3.2)
* `$display("%0h", r)` of a real: E3009 (iverilog too); `$sformatf` with it is silently wrong, §2 `sformatf-real-under-integer-format`
* `top.t.i`, a static task's variable read from outside: E3010 (iverilog; verilator 5.054 refuses it)
* status: OPEN

#### `element-part-write-refused` — a part of an element of a routine's array cannot be written · **OPEN**
* symptom: `logic [1:0][15:0] pb [2]; pb[1][0][9:4] = 6'h3f;` in an automatic task is E3009 "nested lvalue select (v1: single-level)"; the write of a whole element runs, and an index that reads a module variable is right since batch 10
* IEEE 1800-2017 §7.4.5; oracles: iverilog 13.0 = verilator 5.054 `000003f0`
* pre-existing: batch 9's binary `132563c1` and batch 10's at `17f73220` print the same line, run at batch 10's landing docs
* status: OPEN

#### `package-function-body-refused` — `p::f(x)` without an import refuses a body with an empty statement, a `break`, a `continue`, a `disable` or a `fork` · **OPEN**
* symptom: `package p; function automatic int f(input int x); case (x) 5: x = 6; default: ; endcase return x; endfunction endpackage`, called as `p::f(5)`, is E3009 "package-scoped call `p::f(...)` needs a body that references only its own formals"; an `else ;`, a `repeat (3) begin break; end`, a `disable` of the body's own block and a `fork` alike. With `import p::*;` it runs
* runs: `for`, `while` and `repeat` without a `break`, `case` whose arms hold statements, a `return` inside a loop
* what is left of K3 `Q-PTAIL`, closed in batch 10, is this refusal: the 27 programs of its lists that call such a function are refused by batch 9's binary and by batch 10's
* IEEE 1800-2017 §26.3; oracles: iverilog 13.0 = verilator 5.054
* pre-existing: batch 9's binary `132563c1` and batch 10's at `17f73220` print the same line, run at batch 10's landing docs
* status: OPEN

### 3.c Intentionally loud (not gaps)

> Shapes refused on purpose, each with its reason (a rule, a split, a documented choice); not gaps, not queued.

#### `plusargs-in-expression` — `$value$plusargs` in an arbitrary expression
* `$value$plusargs` in an arbitrary expression — no statement form to keep single evaluation

#### `p-format-one-element` — `%p` of a one-element array `int a[0:0]`
* `%p` of `int a[0:0]` — the IR carries no array-ness

#### `unpacked-port-direction` — a direction mismatch on an unpacked array port
* a direction mismatch on an unpacked array port (`[0:3]` against `[3:0]`) — §7.6 pairs by position

#### `unproved-array-fill` — a fixed-array fill whose coverage cannot be proved
* a fixed-array fill whose coverage cannot be proved (computed index, conditional write, incomplete set) — a rule

#### `dyn-formal-call-twice` — the same dynamic-formal function called twice in one frame-body expression
* calling the same dyn-formal function twice, or recursively, in one frame-body expression — one marker slot

#### `nested-block-redeclare` — a nested block redeclaring a name no module-scope net carries
* shadowing by a block that encloses a block and redeclares the same name, when NO module-scope net carries that name — two initialisations on one net

#### `readmem-initial-race` — a `$readmem*` child-versus-parent `initial` race
* a `$readmem*` child-versus-parent `initial` race — split

#### `readmem-wire-array` — `$readmemh` into a `wire` array
* `$readmemh` into a `wire` array — split

#### `header-default-body-import` — a header default that names a constant from a body import
* a header default that names a constant from a body import — split

#### `iverilog-loop-defects` — two iverilog 13.0 defects around `break` and `continue`
* two iverilog 13.0 defects (vita is IEEE-correct) — `break` after a loop local
* `continue` in a `case`

#### `l-format-choice` — the `%l` format specifier
* `%l` — documented choice (`%u` / `%z` → §5.2 P-PCTU)

## 4. SVA / verification honest-loud residues

> Six SVA and verification constructs that stay honest-loud, each blocked on a named prerequisite.

#### `fused-zero-unbounded-delay` — `##0` fused with an unbounded cycle-delay range · **BLOCKED**
* scope: `##0` fused with `##[m:$]`
* status: BLOCKED (§16.9.2.1 discontinuity)

#### `n2c-seq-local-vars` — full sequence local variables (N2c) · **BLOCKED**
* scope: N2c full sequence local variables
* status: BLOCKED (nested-attempt data model)

#### `later-antecedent-skew` — a later antecedent read and the outer `|=>` skew · **BLOCKED**
* scope: later-antecedent read and outer `|=>` skew
* status: BLOCKED (2-cycle / cross-clock census)

#### `sva-quad-collapse-flip` — flipping the SVA-QUAD collapse default · **BLOCKED**
* scope: SVA-QUAD collapse default flip (`VITA_SVA_COLLAPSE`)
* status: BLOCKED (full-VCD golden audit)

#### `n4-clocking-skew` — the clocking skew value `output #0` (N4) · **BLOCKED**
* scope: N4 clocking skew value (`output #0`)
* status: BLOCKED (hand-IEEE §14.11 / §14.16)

#### `class-static-cast` — class casts such as `Derived'(base)` · **BLOCKED**
* scope: class casts `Derived'(base)`, `(B'(d)).foo`
* status: BLOCKED (a `$cast` type guard)

## 5. Performance / hardening

_Section notes:_
* Below the correctness ladder;
* a row resumes only when its re-entry condition fires.
* `§5.1-<x>` records: `git show acabe991:docs/history/ROADMAP_ARCHIVE_PHASE_A-D.md`.
---
* note: | codegen (cranelift), including the `§5.1-be` machine-code experiment | rejected | the call boundary (~38% of a run) exceeds the 8.9–11.3% ceiling; most `wprog` programs are one op | inline leaf loads and 2-state arithmetic without writing the semantics twice |
---
* Default backend `native` (tier 3);
* product `--no-default-features` = one executor;
* the corpus runs blocking in CI on 3 OSes;
* codegen off.

> Performance and hardening, below the correctness ladder: standing verdicts, open residues and the backend state in force.

### 5.a Standing verdicts

> Settled performance verdicts (rejected, discarded, stopped or on hold), each with the condition that would reopen it.

| id | verdict | reason | re-entry condition |
|---|---|---|---|
| D2-b two-state storage | rejected | a step down the accuracy ladder | a way with no correctness trade |
| cycle-based mode | rejected | event-driven already skips ~90% of combinational work | real demand with ≥1 evaluation per block per cycle |
| levelize (rank-ordered Active drain) | discarded | 1.00×; the dirty settle closed the root | none |
| process fusion (the E axis) | not adopted | a chain reader sees the propagated value (silent-wrong) | none |
| net-count reduction (flatten) | on hold | erases what `--probe`, VCD, `%m` and hierarchical names target | an owner ruling |
| S4 schedule elision · S5 NBA specialisation | stopped | below the 1.3× stop threshold | none |
| the `wprog` reject family inside settle | not started | ~2–2.5% of serv; needs `Tern` as a jump | prize exceeds the machinery |
| `drain_range_diags` early-out | rejected | zero gain | none |
### 5.b Open performance and hardening residues

> Twenty-one open performance and hardening residues: eleven startable, six blocked on a prerequisite, four held or trigger-gated.

#### `4b-r` — the native backend does not pool its scratch buffers · **OPEN**
* symptom: native does not pool scratch (`fire_waiters`, `settle_cont_assigns` `vals`)
* status: OPEN

#### `5c` — frame bodies never enter `wprog` · **BLOCKED**
* symptom: a frame body never enters `wprog` (`Vec<Value>` window; `arena.frame` declines)
* fix: a flat word window
* status: BLOCKED (arena)

#### `ARR-LHS` — a multi-dimensional element write on the left side is a cost cliff · **BLOCKED**
* symptom: md element LHS ~10× cliff (= §2 row 19)
* status: BLOCKED (its own census first)

#### `INLINE-FOLD` — the inline fold walks a DAG as a tree, exponentially · **OPEN**
* symptom: the inline fold is exponential (DAG walked as a tree)
* fix: per-activation memoisation
* status: OPEN

#### `MEM-GUARD` — no guard on process memory · **BLOCKED**
* symptom: no process memory guard
* fix: RSS watchdog + `--max-mem`
* status: BLOCKED (macOS FFI is unsafe)

#### `NBA-GROWTH` — nothing bounds the NBAs or forked processes piled up in one time step · **OPEN**
* symptom: nothing bounds the pending NBAs or forked processes one time step can pile up
* F4027 (`max_body_steps`) bounds steps, not memory, so a plain `always` with a zero-delay pass holding a non-blocking assignment grows to GB before it fires (PRE, under a 1.5 GB watchdog: `always begin if (en) @(posedge clk) q <= d; q2 <= d; end` with `en` 0, 1.53 GB in 0.69 s; four NBAs, 1.69 GB in 0.56 s; `begin repeat (cnt) @(posedge clk); q2 <= d; end` with `cnt` 0, 1.57 GB in 1.20 s; `always begin fork @(posedge clk) q <= d; join_none end`, 1.51 GB in 1.45 s; under a 6 GB cap the first fires F4027 at 4.7 GB and the four-NBA one does not before 6 GB; the §4.5.597 review's u1–u3 twins; m15 `always fork #1 a = ~a; join_none` with `initial #3 $finish;` prints F4027 and is still killed at 2.4 GB in 3.01 s, verilator 5.052 `M a=0 b=0 n=0`, iverilog 13.0 `t.sv:4: error: always process does not have any delay.`; a37 `always fork #5 clk = ~clk; x = 1; join_any` 2.0 GB in 7.54 s, iverilog the same error; a4t, `always #1 x = ~x;` waking a design's own zero-time NBA loop of a 1 Mbit vector, 2.1 GB in 0.57 s, iverilog and sv2v killed at 1.7 GB in 0.45 s, verilator `%Error-DIDNOTCONVERGE: Inactive region did not converge after '--converge-limit' of 10000 tries`)
* `sched/propagate.rs::schedule_nba`, `native/kernel.rs` (`nba`), the fork spawn
* fix: F4027 or a sibling fatal also bounds pending NBAs and live processes per step
* oracles: no oracle needed (a guard)
* note: §5.2 Q-ALWBUDGET is the same guard on one pass
* status: OPEN

#### `EXEC-ROWS` — `executor_rows` rescans on every `simulate` · **HELD**
* symptom: `native::run::executor_rows` rescans per `simulate`
* status: HELD (cache if it matters)

#### `DELAY-CLAMP` — a `#delay` above u32::MAX is clamped · **OPEN**
* symptom: `#delay` above u32::MAX is clamped (frozen u32)
* fix: bump or announce
* status: OPEN

#### `KPRED-3RD` — tier 3 lacks a kernel-can-run-it layer · **HELD**
* symptom: tier-3 lacks a "kernel can run it" layer
* status: HELD (with dispatch)

#### `QUIESCE-NBA` — tier-3 quiescence ignores delayed NBAs · **BLOCKED**
* symptom: tier-3 quiescence ignores `delayed_nba`
* status: BLOCKED (S1d-4c-2)

#### `BYTE-GATE-6` — six known differences against the S1d-4d byte gate · **OPEN**
* symptom: six known differences meet the S1d-4d byte gate
* fix: decide each pin
* status: OPEN

#### `MON-RENDER` — tier 3 refuses `$monitor` and `$strobe` · **BLOCKED**
* symptom: tier-3 refuses `$monitor` / `$strobe` (`flush_postponed`)
* status: BLOCKED (S1d-4c)

#### `FD-EOF + FEOF` — end-of-file tracking: an `fd_eof` X-poison hole and an over-marked `$feof` · **OPEN**
* symptom: `fd_eof` X-poison hole
* symptom: `$feof` over-marked (`sysfunc_is_stmt_effect`)
* status: OPEN

#### `NETSLOT-PREV` — `NetSlot.prev` is written but never read · **OPEN**
* symptom: `NetSlot.prev` is written but never read
* status: OPEN

#### `ELAB-PHASE-BLIND` — the corpus cannot see front-end cost · **OPEN**
* symptom: the corpus cannot see front-end cost
* fix: add a front-end-bound row
* status: OPEN

#### `LOW-ROI` — low-return performance ideas parked together · **HELD**
* scope: FMT-CACHE b, GEN-3X-STR a, QUEUE-MID-ON
* status: HELD

#### `T0-SERIAL` — each serial time-0 comb pass is followed by a scan of every waiter · **HELD**
* the engine scheduler follows each serial t0 comb pass (§4.5.584) with a propagate that scans every waiter: comb5000_settle interp +9.7% (vm shares the scheduler, unmeasured; native +0.8%, ibex +0.7%)
* `sched/run_loop.rs`, `sched/propagate.rs`
* status: HELD (native, the default, is flat; METHOD keeps the reference interpreter out of performance work)

#### `T0-HOLD-CHAIN` — held time-0 assign chains cost quadratic time · **BLOCKED**
* §2 🆕 AB (a): the t0 release re-runs a released held uncertified assign in every pass of every later wave, so a held chain of N is O(N²) (§4.5.590, native, PRE vs POST: r_chain, a `$random` callee, 1k/2k/4k/8k 15.3/38.9/91.4/198.4×; hu_urandom 1k/2k/4k 14.4/35.9/81.0×; a chain of certified held assigns stays ~1.0×)
* `sched/t0_hold.rs` (`held_always`, the wave lanes)
* fix = 🆕 AB's own-wave rule (round 4's build: 0.96–1.00× on both)
* status: BLOCKED (🆕 AB (d))

#### `CORPUS-FETCH-GUARD` — `corpus-runner fetch` removes clean clones it misreads as stale · **OPEN**
* `corpus-runner fetch` (`fetch.rs:168` `clear_stale`, §4.5.603) judges a clone stale from a file parse of `.git/HEAD`: a reftable clone (`refs/heads/.invalid`), a `ref:` chain past one level and a worktree's gitfile read stale, so a clean clone at the pin is removed and re-cloned (fix: when the parse fails, `.git` is a file or `.git/reftable` exists, ask `git --git-dir <d>/.git rev-parse --verify --quiet HEAD^{commit}`)
* symptom: a stale clone at a local, unpushed commit with a clean tree is deleted (refuse when `git --git-dir <d>/.git rev-list -n 1 HEAD --branches --not --remotes` prints)
* fix: a removal should rename the clone aside first (`src.removing-<pid>`), re-check and rename back on refusal
* symptom: an untracked `.DS_Store` makes a stale clone unremovable (exit 1)
* source: bundle 1's review round 3 (R3-N1–N4)
* status: OPEN

#### `STORE-STACK-POS` — store-path speed depends on where frames sit on the stack · **OPEN**
* the store path's cost depends on where its frames sit on the stack: BASE's code (9483559e, 0.00 % more instructions) with every frame below `simulate` 48–96 B lower runs `real_store` / `int_store` +4–6 % cycles, and 112–160 B lower within ±1 % (a 128-B period: 4 of 8 placements slow), while picorv32 runs 6.5–7.3 % fewer cycles at 48–112 B lower (`k_schedule_nba_scalar`)
* evidence: ENG-1c r3's two new `Scheduler` fields (+48 B in `simulate`'s frame) measured `real_store` +5.7–5.9 %, `int_store` +5.1–5.4 %, picorv32 -6.7–7.6 % wall vs BASE (both orders), and the landing (§4.5.628) keeps BASE's `Scheduler` size instead
* suspected cause, unmeasured: `NetArena::write_lvalue_inner` reloads the caller's 72-B `Value` temporary with 32-B loads whose store straddles a cache line at the slow placements
* acceptance: a flat `base_s` sweep — BASE with a 0–160 B frame between `simulate` and `native::run::run`, every shift within ±3 % cycles on `real_store`, `int_store` and picorv32
* status: OPEN

#### `Q-EXECSEM` — census of the operations each executor spells on its own, no code · **OPEN**
* scope: measure only, any track: which expression and statement operations are spelled in `sim-engine/src/eval/`, `native_eval/compile.rs`, `native/wprog.rs` and `jit.rs` (e.g. `UnOp::RedXor` is matched in `eval/eval_core.rs`, `native_eval/compile.rs` and `native/wprog.rs`)
* symptom: executor semantics live in 3–4 places, test-mitigated: exec/ + eval/ 6,755 lines, native_eval/ 2,121 plus the `backend.rs` VM, native/ 11,667, `jit.rs` 1,307
* evidence: d53774d7 (the VM drifted from the interpreter "in four silent ways")
* evidence: CONTRIBUTING.md:258
* evidence: `sim-engine/tests/backend_equiv.rs` is the sync
* fix: finish the Kernel pattern `sim-engine/src/native/kernel.rs:1-10` describes — statement and expression MEANING generic over `K: Kernel` (`compute_effect` / `apply_effect` already are), the executors differing only in storage and dispatch
* note: size: large, so the census comes first
* status: OPEN
* source: local run log S7 item 5

#### `recursion-depth-limit` — the depth limit of a recursion differs between the back ends · **OPEN**
* symptom: a recursive task that waits, prints or writes a variable of the module, or calls one that does: interp and vm stop beyond 8190 nested calls with F4027, whose text blames 100000000 steps of a block; native has no limit there, so a recursion without an end takes 1.5 GB in 2.7 s
* a task that writes only variables of its own, prints nothing and takes no time, and a function, stop beyond 8192 on all three with F4004 and the right text; until batch 10 such a task ran deeper on native where the name of another task of the module sorts before it (10,000 levels)
* a recursion of 9000 levels that each wait and then call a function stops on native with F4004, both simulators run it; 20,000 waiting calls of separate processes are right since batch 10
* fix: one check with one message, native included
* pre-existing: batch 9's binary `132563c1` and batch 10's at `17f73220` print the same line, run at batch 10's landing docs
* status: OPEN

#### `typedef-bits-growth` — `vcmp` grows without a limit on a chain of typedefs that uses `$bits` of the one before twice · **OPEN**
* symptom: `typedef logic [3:0] t0; typedef logic [$bits(t0) % 7 + 1:$bits(t0) % 3] t1; ..`: each `$bits` is replaced by the whole range it asks about, so a level is six times the one before: the `.vu` file has 70,802 bytes at depth 4 and 2,527,444 at 6; one use for each level stays linear
* fix: name the typedef and fold it once; oracle: iverilog 13.0 answers at depth 12 at once
* pre-existing: batch 9's binary `132563c1` and batch 10's at `17f73220` print the same line, run at batch 10's landing docs
* status: OPEN

#### `auto-calls-deep-chain` — the scan of a static task's calls costs the square of a chain's depth · **PERF**
* symptom: `reaches()` in `elaborate/src/auto_calls.rs` walks a chain of static tasks again for each of them: 150 tasks that call each other in a row take 290 M instructions of elaboration instead of 85, 2,000 take 19 % more
* no real design of the corpus has such a chain; measured at batch 10's fourth review round
* status: PERF

### 5.c Current state

> Where the backend stands today: the default executor, the product build, the CI corpus gate and codegen.

## 6. G2 — the AI-agent observability track

_Section notes:_
* SPEC = [preview/19-ai-agent-observability.md](../preview/19-ai-agent-observability.md).
* Teeth = a 3-way internal differential (JSONL ≡ VCD ≡ `$display`), a determinism golden, and an asymmetric mutation for anything that reports.
* A wrong log ranks with a silent-wrong.
* Ranks third, behind §2 and §3.
---
* Non-goals: FSDB / UCDB, an embedded SQLite, a waveform GUI, UVM-specific rail hooks (running a UVM testbench is §7 UVM).
* VCD stays the human-facing format.

> The AI-agent observability track: six staged deliverables and ten open items beside them, ranked third behind §2 and §3.

| stage | deliverable | size |
|---|---|---|
| OBS-2 residue | `sva.jsonl` (R-L6) · per-element array probe · real / class / event probe | M |
| OBS-1 residue | staged obs · compile-fail manifest · `--seed` · `run_id` · `-G` in `run.json` · `-D` in `source.blake3` · `results.jsonl` v2 · R-L2 `fail/*.json` · R-L5 SVA / cover counts | S-M |
| R-L4 | log-channel separation | M |
| OBS-4 | `vrun --control stdio` JSON-RPC plus a poke journal | L |
| OBS-5 | snapshot / restore / rewind | L-XL |
| OBS-6 | X-origin · region-annotated events · a static backward slice | L+ |
#### `call-tree-inlined` — the call tree reports no calls for an inlined subroutine · **BLOCKED**
* symptom: CALL TREE (doc-19 §4.9 item 1): an inlined subroutine reports 0 calls
* status: BLOCKED (two lowering paths, §3 ⑭)

#### `subroutines-void-kind` — `subroutines` files a void function as a task · **OPEN**
* symptom: `subroutines` files `function void` as `"kind": "task"`
* status: OPEN

#### `frame-inline-route-key` — the frame or inline route is keyed per module and name · **OPEN**
* symptom: the frame / inline route is per `(module, name)`, so one package function shows two routes
* status: OPEN

#### `builtin-call-site-rows` — per-call-site builtin rows are not emitted · **OPEN**
* symptom: per-call-site builtin rows are not emitted
* status: OPEN

#### `staged-obs-flags-dropped` — a staged run silently drops `--hier-tree` and `--inst-paths` · **OPEN**
* symptom: `--hier-tree` / `--inst-paths` are dropped silently on a staged run (not in `reject_obs_dir`)
* status: OPEN

#### `hier-tree-generate` — `--hier-tree` collapses generate scopes · **OPEN**
* symptom: `--hier-tree` collapses generate scopes (§2 🆕 N)
* status: OPEN

#### `enum-value-names` — enum values cannot be reported as names · **OPEN**
* symptom: doc-19 §3 pin 4 enum values as names: no name path
* status: OPEN

#### `introspection-txn-log` — partial introspection and a transaction log with no producer · **OPEN**
* symptom: R-I1 introspection is partial
* symptom: R-I2 transaction log has no producer
* status: OPEN

#### `builtins-lowering-rows` — the `builtins` table counts lowering artifacts as calls · **OPEN**
* symptom: the `builtins` table counts lowering artifacts beside user calls
* status: OPEN

#### `wprog-keys-no-producer` — six `wprog` keys have no producer · **OPEN**
* symptom: six `wprog` keys have no producer
* symptom: `index_range` counts one spelling
* status: OPEN

Non-goals: FSDB / UCDB, an embedded SQLite, a waveform GUI, UVM-specific rail hooks (running a UVM testbench is §7 UVM). VCD stays the human-facing format. (`notes`)
## 7. Conditional / long-term (promoted only when the re-entry trigger fires; orthogonal to correctness)

_Section notes:_
* Deferred real-design rows (owner, 2026-10-15): out of §5.2's real-design program, each keeps its row number, source and rank and returns to §5.2 when its trigger fires;
* rows 54–62 are counted with their §3.a ⑮ / §3.b lines (DEFERRED), rows 63 and 64 here.

> Long-term and deferred items, each held until its re-entry trigger fires; deferred real-design rows keep their row number, source and rank

| id | item | trigger |
|---|---|---|
#### `BACKEND` — backend options: 2-state mode, PDES BSP, a native-eval lane, a cranelift JIT · **W≥64 with grain ≥200 ns · low ROI · §5.a codegen**
* 2-state mode (rejected) · PDES BSP · native-eval residual lane · cranelift JIT (rejected)

#### `VHDL` — a VHDL front end · **an SV plateau, a value-domain decision, GHDL setup**
* a VHDL front end (GHDL oracle, E7xxx)

#### `VCD-EXT` — `$dumpports*` extended VCD output · **waveform-tool demand**
* `$dumpports*`

#### `MVP-CUT` — features cut from the MVP, each reopened on individual demand · **individual demand**
* string concat outside assignment · `[*]` index · package import residue · cross-frame `disable`

#### `FF-MISSED-AT` — run a header-less `always_ff` whose single event control some pass misses · **§5.b NBA-GROWTH closed AND a real design uses the shape (corpus: 0 uses)**
* run a header-less `always_ff` whose one `@(…)` some pass misses (`if (en) @…`, a zero-trip loop), as the IEEE text allows, instead of `VITA-E3061` (§4.5.597)

#### `UVM` — run an IEEE 1800.2 (UVM) testbench · **the real-design program's rows land, a UVM testbench of a permissive-licence design is a corpus candidate, and an oracle runs it**
* scope: run an IEEE 1800.2 (UVM) testbench: `run_test`, the factory, phases and objections, `uvm_config_db`, TLM ports, the report server
* prerequisites measured against the manual at HEAD (003 §§11, 12, 15, 16; ROADMAP §3, §4): class `static` members and methods, `extern` and `pure` methods (Loud), `virtual class` / `pure virtual` / `interface class` (Absent), `type` parameters on a class (Loud), string, real, array and handle-array members and string-returning methods (Loud), `$cast` between class handles (§4: BLOCKED on a type guard; 003 §7.6: an integral destination only), `semaphore` / `mailbox` / `process` / `std::` (Absent), constraint `if` / `foreach` / `solve … before`, `constraint_mode` / `rand_mode`, `pre_` / `post_randomize`, `std::randomize` (Absent; §7 rows 57–58 close two), a virtual interface as a dynamic handle (Partial: one static binding), a nested `fork` and `disable fork` in a subroutine body (Loud), `$sformatf` in any position (§3.b `sformatf`), `$value$plusargs` inside an expression (§3.c), DPI-C (§3.a ⑮; `UVM_NO_DPI` removes UVM's own)
* note: unmeasured: `typedef class` forward declarations, string-keyed associative arrays of class handles
* re-entry: the real-design program's rows land, a UVM testbench of a permissive-licence design is a corpus candidate, and an oracle runs it (unmeasured: iverilog 13 and verilator 5.052 have not been run on the 1800.2 library)

| # | item | rank | trigger |
|---|---|---|---|
#### `54` — interface port actuals: a modport expression and a passed-on interface port · **② S · the owner promotes the EL2 page**
* symptom: B1, B2 — interface port actuals: a modport expression `.p(ifc.mp)` (IEEE §25.5) is E3002 (`interface port b must be connected to an interface instance name`; §3.b `modport-port-actual`'s corpus witness), and an interface port passed on to a child (`mid(bus_if.src bm); leaf u(.b(bm))`) binds an implicit 1-bit net (W2003, then E3002)
* oracles: verilator and sv2v `d=42` (iverilog parse error)
* cause: `ports.rs:258–285` `bind_iface_port` looks up `iface_insts` only
* scope: EL2

#### `55` — a covergroup-typed block-local declaration with an initializer is refused · **② L · the owner promotes the EL2 page**
* symptom: O2 — a covergroup-typed block-local declaration with an initializer (`cg_t cg = new;`, EL2 `el2_veer_lockstep_cov_if.sv:317`) is E2002 (`expected '=' or '<=' after lvalue`)
* oracles: verilator `ok`
* oracles: iverilog and sv2v cannot parse the covergroup: verilator + hand-IEEE (clause 19)
* scope: EL2 (FCOV interface)

#### `56` — an empty parameter port list `module m #;` is refused · **② L · the owner promotes the EL2 page**
* symptom: O3 — an empty parameter port list `module m #;` is E2002 (`expected identifier, found ')'`)
* oracles: verilator and sv2v `m ok` (iverilog syntax error)
* IEEE 1800-2017 A.1.3 allows `#`
* scope: EL2

#### `57` — `if` / `else` inside a class constraint block is refused · **② S · the owner promotes the EL2 page**
* symptom: O4 — `if` / `else` inside a class constraint block is E2002 (`expected expression, found keyword 'if'`; EL2 `tb_top_pkg.sv:26`, a class the tb never constructs)
* oracles: verilator parses it but runs no solver here, iverilog and sv2v refuse: hand-IEEE (§18.5.7)
* fix: each arm as an implication predicate (`!c \|\| a`, `c \|\| b`) in the existing constraint compiler
* scope: EL2 tb

#### `58` — `std::randomize(v) with {…}` as a value expression is refused · **② S · the owner promotes the EL2 page**
* symptom: O15 — `std::randomize(v) with {v dist {…}}` as a value expression (`ok = std::randomize(…) with {…};`, EL2 tb `ahb_sif.sv:87`, its VERILATOR branch) is E3009 (`inline randomize with {…} is supported as a statement or a direct assignment rhs`; `std::randomize` is absent)
* oracles: verilator runs no solver here (`ok=0`), iverilog and sv2v refuse: hand-IEEE (§18.12)
* scope: EL2 tb

#### `59` — a hierarchical write of a whole unpacked array is refused · **② F · the owner promotes the EL2 page**
* symptom: O14 — a hierarchical write of a whole unpacked array (`u.ram_core = '{default: v};`, EL2 tb `tb_top.sv:3388` `init_iccm`) is E3009 (`hierarchical write of Gen_iccm_enable.iccm_loop[0].iccm.iccm_bank.ram_core is unsupported`, and the keyed pattern)
* oracles: verilator `11 22 11` (iverilog and sv2v syntax errors)
* fix: a cross-instance write: routing and ordering census (METHOD)
* scope: EL2 tb

#### `60` — a wire with a part-select driver beside a whole driver is a false multi-driver · **② F · the owner promotes the EL2 page**
* symptom: O10 — a wire with a part-select continuous driver beside a whole driver is E3001 (`net … ifu_axi_bresp driven by multiple overlapping continuous assignments`; EL2 `el2_veer_wrapper` ties `ifu_axi_bresp` / `ifu_axi_bid` twice)
* oracles: iverilog and sv2v → iverilog `w=00 v=x1`, verilator `v=01` (2-state)
* fix: §3.b `E3001-overlap`'s prerequisite, a per-bit driver map, is built here
* note: once a delayed driver shares bits with another driver, a `release`'s restore (Q-RELDELAY writes each delayed driver's output onto the released net, unresolved) must feed that resolution, as E3001-delayed's line says
* scope: EL2
* note (2026-11-16): the per-bit write extents are recorded by §5.2 Q-WREXT's `WriteView` (`elaborate/src/wext.rs`, §4.5.647), which no checker reads yet; this row's driver map is the re-point of `check_whole_net_multidriver` onto it (Q-WREXT.md, not built)
* note (2026-11-17): the re-point of `check_whole_net_multidriver` onto the view is hosted by §5.2 Q-MDCONSTOFF (one host for the three checkers); this row's driver map reads it

#### `64` — corpus row: VeeR EL2 on unmodified RTL under its first-party testbench · **— C · the owner promotes the EL2 page**
* scope: corpus row VeeR EL2 (Apache-2.0, 0169d669, AHB-lite), after its rows (20, 22, 24–27, 29, 30, 51, 52, 54–60) on unmodified design RTL: sv2v → iverilog prints `TEST_PASSED` (`minstret = 330, mcycle = 1117`, trace_port.csv md5 a9c26734…) and vita matches it byte for byte
* oracles: verilator is not x-invariant on it (two cycle counts over 64 seeds), so study/03 rule 2's 4-state exception: the 4-state oracle alone, the x-invariance failure recorded, rule 5's mutations moving its digest
* note: the first-party tb gives `jtag_trst_n` a real reset edge (H1) and leaves out the halt / run handshake that hangs in both 4-state tools
* note: vita 47 s: size the program to the corpus step (the census's 4-state run post-processed sv2v's output, `bin/s2v_build.sh`; the row lists each edit and re-measures without the design-side one)

#### `61` — DPI-C phase 1: imported functions with Annex H's basic types · **② F · a corpus design needs DPI-C**
* scope: §3.a ⑮ DPI-C, phase 1 — `import "DPI-C" [pure \| context] function` with Annex H's basic types (`byte`, `shortint`, `int`, `longint`, `real`, `string`, `chandle`, scalar `bit` / `logic`, packed vectors as `svBitVecVal` / `svLogicVecVal`), input / output / inout arguments, from a shared library named on the command line, recorded in the `.velab` (a format bump) and loaded by `vrun`
* fix: loaded in-process through an isolated crate with audited `unsafe` (owner ruling: CONTRIBUTING `unsafe` names the site), the crate reviewed on its own before the row's lenses
* oracles: verilator + hand-IEEE with first-party C fixtures
* scope: EL2's `jtagdpi` (O5, under `RV_OPENOCD_TEST`)

#### `62` — DPI-C phase 2: exports, import tasks, open arrays and scopes · **② F · a corpus design needs DPI-C's phase-2 forms (an export, an import task, an open array)**
* scope: §3.a ⑮ DPI-C, phase 2 — `export "DPI-C"` functions and tasks, `import` tasks, open arrays (`svOpenArrayHandle`), `svGetScope` / `svSetScope` for `context` imports
* witness: ibex's exports (compiled away by `SYNTHESIS` today, §3 ⑤) as the witness
* note: after row 61

#### `63` — corpus row: verilog-pcie's `dma_if_pcie_us` under a first-party testbench · **— C · the owner promotes the verilog-pcie page**
* scope: corpus row verilog-pcie (MIT, 25156a9a): `dma_if_pcie_us` at 512 under a first-party tb that folds an in-tb digest over a protocol stimulus (the census's generic tb has neither)
* note: after row 17

## 8. Non-goals (permanent, not gaps)

> Permanent non-goals, not gaps: implicit nets and the out-of-scope list, and `defparam` limited to a direct child with a constant value.

#### `non-goal-list` — implicit nets and the list of out-of-scope features
* IMPLICIT-NET (explicit `E3010`) · out of scope: synthesis, a waveform GUI, UPF / SDF, `shortreal`, `trireg`, `unique` / `unique0` multiple-match checking (`VITA-I2021` announces it, once per parse). DPI-C is §3.a ⑮, deferred to §7; UVM is §7.

#### `defparam-depth` — `defparam` only on a direct child with a constant value
* scope: `defparam` stays direct-child with a constant value
* deeper or non-constant is a loud refusal.
* Tracked: §0 row 14-b, §3.b `defparam-iface`.

## Architectural & Frozen §2/§3 Guards (Do-not-start list)

- §2, every row — frozen (§2 preamble) until a corpus hit, a corpus fix path or an external report.
- §3.b `pkg-type-param-import`, `scoped-call-comb-arg` and the other synthetic-origin residues of §3.b and §2 — no corpus witness. (`note`)
- §2 row 16 — an oracle split on the override's context.
- §2 row 34 (one oracle, zero demand) and row 31 (correct; performance).
- §2 row 32 — the `$finish`-in-a-function boundary is a split.
- §2 🆕 Q — needs a block-scoped constant binding (a bare hoist makes 5 silent-wrongs).
- §2 row 7's remainder — hierarchy start order and wake-group order are splits.
- §3 ⑤ⓕ ARITY — no per-instance declarator dims (`decls.rs` stamps once); needs an arity marker on `Dim` / `DeclName` (SchemaHash roots).
- §3 ⑤ⓕ CLASS PROPERTY — needs per-instance class registration; a property typed by a module alias opens with §5.2 row 68, the rest stays here. (`note`)
- §3 ⑤ⓕ function RETURN type — 1 oracle; needs unpacked dims on `FunctionDef` (hdl-ast re-pin).
Oracle-split axes (§2 "Oracle splits") are never chased.
