# Frozen Silent-Wrong Backlog (`§2`, `§2-N`, `§2-R`)

> Consolidated archive of frozen silent-wrong items (previously split across 402 files under `docs/roadmap/2/`, `2-N/`, `2-R/`).
> Re-entry policy: synthetic-probe entries remain frozen outside active goal chains unless reproduced by a real corpus design, hit by an external report (`ROADMAP O7`), or blocking an active chain row (`ROADMAP O3`).

## Policy & AST Self-Width Wall Note

* FROZEN (owner direction): synthetic-probe rows stay out of §5.2.
* A row re-enters when a workload-corpus design hits it, when it lies in a corpus row's fix path, or when an external report reproduces it, and is then re-measured in full.
* Pre-existing finds outside a slice's fix path go to [PROBE_CATALOG.md](../PROBE_CATALOG.md).
* WALL(AST self-width): a tree-wide pass giving a node's self width without lowering it (today only inside a cast: `const_self_width` + `const_signed_env`).

## 2-N. Silent-wrong from the corpus censuses

#### `2-N-1` — verilog-axi valid outputs differ briefly after reset · **SPLIT**
* symptom: verilog-axi `m_axi_*valid` is x in iverilog, 0 in vita briefly after reset (digest same)
* cause: only vita raises a t0 event through a computed wire (`alias::copy_nets`, §4.5.533)
* status: SPLIT

#### `2-N-2` — FST dumps lose the `$dumpvars` initial snapshot · **BLOCKED**
* symptom: FST loses the `$dumpvars` snapshot
* fix: needs fst-writer's initial-value API
* status: BLOCKED (upstream)

#### `2-N-3` — verilog-axis: a time-0 change from x wakes an `always @*` · **SPLIT**
* symptom: verilog-axis: a continuous assign's time-0 change from x wakes an `always @*` in vita and verilator (`00`), not in Icarus Verilog (`x`)
* oracles: IEEE §4.7 and §9.2.2.2.2 allow both (row-9 C-R01; 2-N-1's t0 class; same mechanism unverified; verilator sides with vita here)
* status: SPLIT

#### `t0-narrow-wire-wake` — a narrowing wire initialiser wakes an event control at time 0 · **HELD**
* symptom: `wire [3:0] w = r8` of `reg [7:0] r8 = 8'h12` wakes `@(w)` at t0 (iverilog not)
* status: HELD

#### `reg-init-from-wire` — a reg initialised at declaration from a constant wire · **SPLIT**
* witness: `wire w = 1'b1; reg r = w;`: iverilog `z`, verilator and vita `1` (§6.8)
* status: SPLIT

#### `buf-z-input` — a `buf` gate driven by a high-impedance input · **HELD**
* witness: `buf b1(o1, zin)` vita `x`, iverilog `z` (1364 §7.3; `oracle_split_rulings.rs`)
* status: HELD

## 2-R. Usability residue

#### `unused-pkg-fn-framed` — an unused package function is still framed
* symptom: An unused package function is still framed
* note: one cause is reported once per instance.

#### `rule-a-hier-spill` — Rule A's unknown hierarchical callee spills E3001 onto a read-only net
* symptom: Rule A's `Unknown` for a hierarchical callee spills E3001 onto a read-only net (the design is loud anyway).

## 2. Silent-wrong residues

### Start-order rows

#### `🆕 B` — a `case` on a signed right shift with an unsigned label keeps the sign · **BLOCKED**
* ⓑ `case (b>>>2)` with an unsigned label: vita `eq236`, oracles `eq44`
* `stmt_flow.rs` outer `$unsigned`
* re-lower via `lower_size_ctx_entry(.., ext=false)`
* status: BLOCKED (sign provenance vs a default: `expr_self_signed`)

#### `3b` — class-property bound normalisation has no home · **BLOCKED**
* class-property bound normalisation has no home (`ClassField` is a heap slot)
* 1 oracle
* status: BLOCKED (a field-key normalisation map)

#### `7` — a parent `initial` reads a child net at time 0 before it settles · **SPLIT**
* a parent `initial` reading a child net at t0: oracles `ee`, vita `xx` (hierarchy start order, wake-group order)
* SPLIT

#### `15` — an override's sized x/z literal loses its unknown plane · **BLOCKED**
* an override's sized x/z literal loses its unknown plane (`8'b1010_010x` binds `10100100`)
* `params.rs` reads value bits only
* status: BLOCKED (record 2-state-ness: `hdl-parser/src/params.rs` drops `var_kind`)
  * same plane: the narrow store's unknown plane (a declaration holding x is E3009)
  * the >64-bit operator lane declines x/z
  * an x/z override as a constant event term runs at t0

#### `16` — parameter overrides on which the oracles split (>64-bit tops) · **SPLIT**
* override cells where verilator sides with vita
* >64-bit tops land on verilator's side, which its own `localparam` twin contradicts
* SPLIT

#### `17` — a 32-bit all-ones override onto a 128-bit parameter extends three ways · **SPLIT**
* `#(.K(32'd0 - 32'd1))` onto 128-bit `K`: iverilog all ones, verilator 32 ones, vita 64 ones
* SPLIT

#### `19` — a 2-D, 3-D or packed-element continuous-assign target is ~10× slower · **PERF**
* a 2-D / 3-D / packed element CA LHS is ~10× on both backends (= §5.b ARR-LHS)
* PERF

#### `23` — two clocking blocks whose mangled signal names collide · **LOUD**
* `clocking cb; input a_b;` beside `cb_a; input b;` collides as `__clk_cb_a_b` (`sva_clocking.rs` mangling)
* status: LOUD (row 34)

#### `24` — a clocking output clobbered to x, and a one-cycle lag · **DO-NOT-START**
* 24a a clocking output clobbered to x (`init_diag.rs::clocking_commit_plan`)
* 24b a one-cycle lag (§14.16)
* status: DO-NOT-START (row 34)

#### `🆕 H` — constant reductions that stay loud: parameters, function locals, x/z bits · **OPEN**
* loud constant reductions: ⓑ `|P` over an ascending / lo≠0 parameter (`narrow_param_bits`)
* ⓔ after a const-function local assignment (`envw`)
* ⓕ a bitwise op over x/z (`const_wide.rs`: per-bit 4-state tables; §5.2 Q-XCORE) — as a declaration range bound PRE keeps the one-bit default (a Q-DECLSELBOUND witness): right by default `(4'bx & 4'b0)`, `(4'b0x00 >> 3)`, T/s581 Sxf Sxg Sxk Sxl Sy2 Sy3 Sy5 q4__B1 B4 r1v__sxfg
* silent-wrong `(1'bx ? 1: 1)` (IEEE and 3 oracles n=2, PRE 1), `(4'bx & 4'b1)` (IEEE illegal)
* the 4-state fold of a whole bound in its context would also claim a divisor zero only in its region (`((4'bx & 4'b0) / (2'b00 + 2'b00))`, `/ (4'b1000 << 1)`, `/ (3'd4 + 3'd4)` in a 3-bit region), `((4'b0x00 << 1) + 2)`, `((1 ? 4'bx: 4'd2) + 1)`, `(4'sbx000 >>> 4) / 1`, `(4'bx << 4) + 2`, `(1'bx ? 4'd1: 4'd3)` (all IEEE illegal, PRE n=1, the one-bit default; a prototype, local run log `4s`, measured +8 right claims, 0 false on 1314 cells)
* ⓕ witness (VAL-2 F4): `localparam logic [3:0] S = 4'b1x00 & 4'b0011;` is rc 1 in all four binders (PRE d5ac3b05: `4'b1x00 has no constant-fold arm` in s5_body, s5_gen, s5_hdr; ``package parameter `S` value is not a foldable constant`` in s5_pkg), though every bit of the result is known; oracles not run
* ⓓ held
* 2 oracles
* OPEN

#### `🆕 I` — a same-delta read of another process's write, and copy-sign residues · **HELD**
* ⓐ a same-delta read of another process's write (`a5` vs `00`) held: a store-side forward breaks picorv32 / UDP / keccak parity
* ⓒ same axis
* ⓔ `bit` copy excluded
* ⓕ interp / VM take a copy's extension sign from the slot, native from the node
* ⓖ a mixed-caller callee keeps PRE
* HELD
  * splits, never chased: runtime `m[k]`, negative-base index, 2-D word, genvar index, all-z driver, forced copy, array-word target, extending / truncating / concat copy, `v[7 -: 8]`, a task-only read

#### `🆕 J` — the unbased unsized `'1` in concat, index, fill and `$bits` · **LOUD**
* ⓓ `{'1, 1'b0}` illegal, loud: keep
* ⓔ `v['1]` split (= iverilog)
* ⓕ fill widths split (= verilator)
* ⓖ `$bits(U + 4'd1)` over `U = '1` is 32 (`min_signed_bits(v).max(32)`, WALL)
* LOUD

#### `🆕 M` — `'1` in a parameter override and other target-typed folds · **BLOCKED**
* ⓐ `#(.P('1 ^ 1'b0))` onto 40 bits: 32 vs iverilog 40, verilator 1 (`resolve_param_overrides`)
* ⓑ `(|'1)` loud
* ⓔ `cover property (a |-> b)` loud (`cover.rs`)
* ⓕ verilator no oracle
* status: BLOCKED (target-typed override evaluation)

#### `🆕 N` — scope naming in VCD, generate block names, `%m` and the hierarchy tree · **HELD**
* scope naming: VCD types a generate block `module`
* `genblk1` collisions
* `%m` in a concurrent assert omits the label (`Stmt::ConcurrentAssert` has none)
* `C__8` vs `C__N8`
* `--hier-tree` hides generate scopes
* status: HELD (zero demand)

#### `🆕 O` — the name-routing bypasses: a `foreach` shadow split and partial guards · **HELD**
* the eleven `bare_ident_route` bypasses are routed (`ident_route.rs`)
* left: a `foreach` shadow split and partial guards (`whole_name_net`, `packed_elem_resid`, `array_geom`)
* HELD

#### `🆕 Q` — a `localparam` inside a procedural block does not parse · **BLOCKED**
* a `localparam` in a procedural block is a parse error (both oracles accept)
* no block-scoped constant binding (`const_locals` is parse-time)
* status: BLOCKED (a block-scoped constant binding)

#### `🆕 L` — loud constant and import residues · **LOUD**
* loud constant / import residues (sub-ids cited from source)
* status: LOUD
  * ⓑ string `$bits` 16 (= LRM): keep · ⓒ `Q * 2` over a real `Q` · ⓓ 2-state struct `'{…}` · ⓔ fill in `'{…}` · ⓕ string / real through `import p::*`
  * ⓖ struct-typed header override · ⓗ `p::v.a` E2002 · ⓙ `gather_local_decl_names` omissions · ⓚ generate-block `import` · ⓛ anonymous struct in `union packed`
  * ⓠ `F[i*4+3:i*4]` silent (illegal) · ⓡ block-local over a wildcard package variable read after its block · ⓣ duplicate named override accepted
  * ⓤ x/z write to a 2-state member of a 4-state struct keeps x/z (`StructFieldLayout.5`), and a READ of an enum member of a 2-state base keeps x/z, since the enum's kind is recorded `Logic` (`typedefs.rs:357`): local run log `enum bit [1:0] k` never written, vita and iverilog `A ctl=xx ctlt=x`, verilator `A ctl=00 ctlt=0` (IEEE 1800 §7.2.1: converted to 2-state, `00`)
  * witness: b3_enum2_twin_pre.sv: vita `A y2=xx y3=xx y4=xx hit=0000`, verilator `A y2=00 y3=00 y4=00 hit=1111`
  * §5.2 row 41 refuses the shape in its element, and a holder's own `bit [1:0]` member beside an element `e_t [2:0] m` reads the same · ⓦ package function over a non-i64 constant; `apply_import_const_funcs` · ⓧ late CU import applies · ⓨ generate bound reported once
  * ⓩ negative axis (zero demand): `A[0:-2]` (`const_bound_u32`), >64-bit negative-LSB base, `[m:l]` of a negative-LSB net (`packed.rs`) · (aa) untyped `C + D` i64 split; `$clog2(C+D)`; `byte` bound operand

#### `🆕 S` — a constant `inside` / `==?` compares at the left operand's width · **BLOCKED**
* (a) a constant `inside` / `==?` compares at the left width (`const_str.rs` `const_compare_special`, `const_wide.rs` `fold_region`) — as a declaration range bound PRE keeps the one-bit default (a Q-DECLSELBOUND witness; the wide fold reads an `inside` element as `==`): `[(8'h0C inside {4'b1?00}):0]` IEEE n=2, PRE 1
* right by default T/s581 q4__B2 B3 B6
* `==?` with x in the LEFT operand declines (`(4'b1x00 ==? 4'b1100)` IEEE illegal, PRE n=1; `(4'b1x10 ==? 4'b1x10) + 1`, `(4'b1x10 ==? 4'b1z10) + 1`, `(4'b1x10 !=? 4'b0x10) + 1` IEEE n=3, `(4'b1x10 ==? 4'b0x10) + 1` IEEE n=2, all PRE 1; `(4'b1x10 ==? 4'b1010) + 1` IEEE illegal, PRE 1)
* (b) a run-time x/z element compares with `==` (`wildcard_eq.rs` `inside_value_cmp`)
* status: BLOCKED ((a) 🆕 W, T, U · (b) a run-time `==?` primitive)
  * retry (§5.2 row 6, one slice with 🆕 W after 🆕 AI): the i64 half (`eb9d3b69`, branch `fix/gencase-label-domain`) with every `const_wildcard_i64` decline falling back to PRE's compare and a left operand holding a call kept on PRE's compare (🆕 AE: A1–A3, xADD, xTRN, xSYS)
  * evidence: §4.5.593 ran §4.5.580's 666 variants on that cut: 0 correct→other per label
  * the parameter channel (A5, xDP, xPT: PRE `PA=-4`, 3 oracles `x`) is 🆕 AE's
  * re-run round-3 cells, MC4, the 174-cell matrix
  * the wide half (LP, st1, two compares under `||`: S9) after 🆕 T, U (§5.2 row 7)

#### `🆕 T` — a generate-case label the i64 fold cannot read is skipped · **BLOCKED**
* a generate-case label the i64 fold cannot read is skipped
* a read one compares untyped (T1, L06, S06, X13 take `default`; N09 inconsistent)
* an unbound label, which §26.3 makes illegal, is skipped too: undeclared (Z5g `NOPE:` `def 9 bits=4`; iverilog and sv2v ``Unable to bind parameter `NOPE' in `top.gb'``, verilator `Can't find definition of variable: 'NOPE'`) or declared later in the block with no outer object (V14, V27, V30b, Z2c, Z3a `def 9 bits=4`; iverilog `Unable to bind parameter`)
* `generate.rs` `GenItem::Case`
* status: BLOCKED (🆕 U's held half; 🆕 V, whose §4.5.592 attempt was reverted)
  * design (§4.5.581, `fix/gencase-label-domain`, `d4dc9c26`): decide once per instance
  * compare PAIR and WHOLE (§12.5) in the bit domain, decide where they agree, else i64, else no match, never refuse
  * residue: a label no bit fold reads (`case (6'sh30) W6'(P8)`), and an unbound label, which must refuse, not take no match (§4.5.592's round-3 replay reached this skip: R3q, 🆕 V)
  * pins: held `generate_case_and_wildcard_prerequisites.rs`
* witness (2026-12-12, c-ENUM's plan 3; PRE = batch 7's binary, POST = §4.5.657's tip; re-run at batch 8's landing, PRE == POST): k08l_gencase_label_hand, `localparam int Q = -2; case (Q) 70'sh3ffffffffffffffffe: ... default: ... endcase`: PRE `K8 c1=default` at exit 0, iverilog 13.0 and verilator 5.054 `K8 c1=hit` — a sized label over 64 bits holding a negative value is skipped (elaborate `const_eval_i64_lit` declines bits above 63, the `generate.rs` label scan); the scrutinee twin k08h is loud (E3010) and both oracles hit; c-ENUM's plan 3 kept enum methods in PRE form at generate-case labels, so the row adds no method-form instance

#### `🆕 U` — a genvar, enum label or narrow import over a wide constant reads the wide value · **BLOCKED**
* the wide→narrow half (U-b; §4.5.591 closed the import half): a genvar (and its generate-routine replay), an enum label (module, package, a bare generate region) or an explicit narrow import (over a wildcard or `$unit` >64-bit constant) rebinds `params` and leaves the key's >64-bit / string entry, which `bare_ident_route` and `wide_name_bits` read first (A1D `i=18446744073709551625 K=9`, B2D `E1=18446744073709551616 K=0`, Egr, Iwn_val `P=18446744073709551625 K=9`, Icue_wn, Ghr, Gnr_fn; 3 oracles `i=0 K=0` / `i=1 K=1`, `E1=1 K=1`, `P=3 K=3`)
* cause: writers `generate.rs` genvar arm, `frames_reserve.rs` `with_rtn_decl_scope`, `instance.rs` `bind_enum_labels_of`, `package.rs` explicit narrow arm
* fix: take the key's wide / string / real entry (and `hier_param_range`, the replay's `param_range`) around a genvar and put it back after, labels in the wildcard skip set, an explicit narrow removing the losing wide and its `param_meta` (§4.5.591's prototype: 42 grounding cells silent→correct, 5 loud→value = oracles)
* pins `import_one_binding_per_key.rs` `held_*`, `must_stay_loud_*`, `generate_case_and_wildcard_prerequisites.rs` `p1_a_genvar_under_a_wide_constant`
* 3 oracles
* status: BLOCKED (🆕 AE: the corrected narrow value reaches the constant interpreter where PRE's wide one was refused, through an override or a localparam alias, so no opt-in contains it: Gw_cae `W=0` / `W=1`, Iwn_kae `W=3`, Gw_kae; 3 oracles `W=x`)
* ① the narrow label half, in a package (row 33 PLAN5 census, local run log, c2; PRE 79814020 and main's e0888973 alike on every cell): a wildcard import beside an enum label of the same name — below it, or above it when the import's value is wider — binds the import's value and width over the label (IEEE 1800-2017 §26.3, ieee1800-2017.txt:35844–35859: the local declaration binds), a wide wildcard keeps its value over a narrow explicit import, and a later wildcard rebinds a name an earlier one made visible.
* s3_wbcv: `package q; parameter T = 4'h6; parameter F = 4'h9; endpackage package p; typedef enum logic [3:0] {T = 4'h5, F = 4'h9} e_t; import q::*; parameter int C = (T == ~F); parameter int CT = T; endpackage module t; import p::*; initial begin #1 $display("R %0d %0d %0d", p::C, p::CT, T); $finish; end endmodule` PRE `R 1 6 5`, iverilog, sv2v → iverilog, verilator `R 0 5 5`.
* wv_lbl: `package q; parameter logic [3:0] MT = 4'h5; parameter logic [3:0] MF = 4'h9; endpackage package p; parameter int MW = 4; typedef enum logic [MW-1:0] { MT = 4'h6, MF = 4'h9 } m_t; import q::*; parameter int Z = MT; parameter int Y = ~MF; endpackage module t; initial begin #1 $display("R Z=%0d Y=%0d", p::Z, p::Y); $finish; end endmodule` PRE `R Z=5 Y=-10`, the three oracles `R Z=6 Y=-10`.
* The census cells share one form (p's own X = 5 on 4 bits, q's 6 on 8, r's 7 on 16, z's 65'h1_0000_0000_0000_0006; `R Z B` = value, `$bits`): nr_lwb `package q; parameter logic [7:0] X = 8'h06; endpackage package p; typedef enum logic [3:0] {X = 4'h5} pe_t; import q::*; parameter int Z = X; parameter int B = $bits(X); endpackage module t; initial begin #1 $display("R Z=%0d B=%0d", p::Z, p::B); $finish; end endmodule` vita `R Z=6 B=8`, sv2v → iverilog, verilator and iverilog `R Z=5 B=4`
* R1, a label below or between wildcards: nr_lwbl (q's X a label) `R Z=6 B=8`, nr_lwbz (z::* below) `R Z=10000000000000006 B=65`, nr_lwqr (q::* above, r::* below) `R Z=7 B=16`, nr_unitw (a `$unit` X as well) `R Z=6 B=8`, all three `R Z=5 B=4`
* R2, a wide wildcard above a label: nr_lwaz (`import z::*;` then the enum) `R Z=10000000000000006 B=65`, all three `R Z=5 B=4`, and nr_lwaz2 the same read in a condition `R C=1`, all three `R C=0`
* R3, a wide wildcard above a narrow explicit import: nr_ezwa (`import z::*; import r::X;`) `R Z=10000000000000006 B=65`, sv2v → iverilog and iverilog `R Z=7 B=16`, verilator the 65-bit value as vita
* nr_ezv (`import s::A`, `V = A`) `R V=6 C=1`, sv2v → iverilog and iverilog `R V=5 C=0`, verilator as vita
* nr_ezf3 (`D = V - Y` over `s::V`, `s::Y`) `R D=4 C=1`, sv2v → iverilog and iverilog `R D=2 C=0`, verilator as vita
* R4, two wildcards with a read between: nr_wwi (`import q::*; parameter int Y = X; import r::*; parameter int Z = X;`) `R Y=6 Z=7 B=16`, all three `R Y=6 Z=6 B=8` (the package half of §2 "Import ambiguity follows adjacency")
* R5, R1 inside a package read through `q::U`: nr_chl (q's own label X, `import r::*;` below, `U = X`) `R Z=7 B=4`, all three `R Z=5 B=4`
* on main every one runs at exit 0 (row 33, parked, would only have kept its own function loud on these shapes)
* iwqw (pins-judge genP/P__Iw_L8__qw__y1, a 98-bit wildcard `X` over p's 8-bit label `X`): q's `localparam logic [99:2] X = 98'h3_0000_0000_0000_0000_0075;`, in p `import q::*;` then `typedef enum logic [7:0] {X = 8'h35, X_n1} e_1_t;` and `localparam int Y = $bits({X, 4'h0});`, top's `localparam logic [31:0] X = 32'h0135;`, `$display("A %0d %0d", p::Y, p::X)`: PRE = POST rc 0 `A 102 53`
* iwqw: iverilog vvp `A 12 53`; verilator --binary run `A 12 53`, lint rc 0, no warning

#### `🆕 V` — a generate-scope parameter stays bound across the four generate walks · **BLOCKED**
* each of the four `GenPhase` walks (`instance.rs` Nets, VarInit, Logic, Instances) re-runs `generate.rs` `elaborate_gen_item` (`GenItem::Case`, `elaborate_gen_if`, `GenItem::For`), and a generate-scope parameter is bound at its position in every walk and never unbound (`generate.rs` `(_, ModuleItem::Param)`), so a walk after Nets reads the previous walk's inner binding where Nets read the outer object or none, and a forward reference mixes arms (nets from the Nets arm, processes and instances from a later one): d1p `k 8 bits=4`, V04x `k 8 bits=6`, I4 `then`, F3 `L0 L1 L2`, Z0c `local 8 bits=4`
* iverilog refuses d1p, prints `one 1 bits=6`, `else`, `L0`, `pkg 9 bits=4`
* §4.5.592 recorded the Nets decision per construct instance (prefix, kind, span), verified it in each later walk and was reverted whole after three rounds, every mismatch policy failing: an E3010 on any mismatch refuses legal designs PRE prints right (DL01, DL06, DL08 `@bits=4`, DL03 `@Q=10`, DL11 `@w=9 bits=4`, = iverilog; refusing only where an arm builds something still refuses R3a, R3b, R3m)
* a silent replay where the Nets walk read every input exposes 🆕 AE (Z1g: PRE loud, replay `P=0000`, iverilog `L0 w=10 P=xxxx`)
* a silent replay where neither arm builds anything misses that every walk re-binds the arm's parameters (SN6: iverilog, sv2v, verilator and PRE `P=1`, replay `P=9`) and drops the range report each walk makes (R3q: PRE and 3 oracles refuse, replay `@bits=4`)
* fix: bind each generate level's own parameters by position in every walk as Nets does (the "Scoping" later-walk reads line), so the walks decide alike by construction
* oracles: iverilog + hand-IEEE §26.3 (sv2v and verilator are no oracle here: "Oracle splits")
* status: BLOCKED (the "Scoping" later-walk reads line; 🆕 AE for a decision it moves: Z1g, and AE5–AE9 under a scope-wide pre-bind)

#### `🆕 W` — a constant typed by an overridden type parameter reads unsigned · **BLOCKED**
* a constant typed by an overridden type parameter reads unsigned (PT5c `PV < 0` → 0, dF3 `TP = '1` → 15)
* measure §4.5.479 / §4.5.483's pins first
* one slice with 🆕 S (a)'s i64 half, since each alone descends (§4.5.593: W alone 24 correct→loud and 9 correct→silent-wrong through `const_compare_special`'s non-negative-only masked arm and 🆕 AC's sinks; with the i64 half 0 correct→other on the 666-variant harness, but a T-typed constant W makes signed meets 🆕 AI: Tv12 PRE and 3 oracles `L=252 M=1 K=1 vb=5`, the cut `L=4294967292 M=0 K=0 vb=4`; W alone: p11 17 correct→wrong, p8 8 correct→loud and 4 correct→wrong)
* its array container (`parse_array_param`) also needs 🆕 AI's unpacked-element arm (W3, W6)
* oracles: 3 oracles
* status: BLOCKED (🆕 AI, itself BLOCKED on 🆕 AE since §4.5.594; ships as §5.2 row 6)

#### `🆕 X` — a class method's `case` re-evaluates a call scrutinee per label · **OPEN**
* a class method's `case` re-evaluates a call scrutinee per label (f2)
* `class_lower.rs` / `frames_reserve.rs` reserve no case temp
* reserve them, then let `lower_case_inside` take it (pin `case_inside_refused.rs` `l14_…`)
* 2 oracles
* OPEN

#### `🆕 Y` — a string-returning call as a `case` scrutinee compares as packed bits · **OPEN**
* a string-returning call scrutinee compares packed (s2 `m=0`, verilator 3)
* `ir_expr_is_string` (`strings.rs`), `hoist_case_scrutinee`
* a string-kind capture (pin `case_inside_refused.rs` `l09_…`)
* verilator + hand-IEEE
* OPEN

#### `🆕 AA` — a combinational block written before its feeder reads x at time 0 · **SPLIT**
* a consumer `always_comb` / `always_latch` written before the block feeding it, in a chain no time-0 process write reaches (declaration initializers, a constant block, a settled CA), reads x in its time-0 pass and reports W4031 / E4003 at t0 where both oracles are silent (q_chaind_A_B, q_chain3_A_Bc_Bb, s583_a08, x13b, tg2, tg5, t3j; PRE the same; and aa1_chain, an `if` chain, §4.5.585: vita W4031 at t0 and t5, verilator silent, iverilog on the `unique case` twin s583_a08 `Time: 5` only)
* the passes run one per batch in source order (§4.5.584: `sched/run_loop.rs`, `native/run.rs`)
* closing it needs an order among the time-0 passes, and the oracles are silent by different ones (iverilog reverse source order, which reports the same consumer-first read at the source's next change and reports forward chains at t0; verilator dependency order)
* every order measured moves split cells (§4.5.584 grounding: reverse 3 to iverilog, dependency order 4 to verilator)
* status: SPLIT

#### `🆕 AB` — residues of the time-0 hold of effectful and class-handle assigns · **BLOCKED**
* residue of §4.5.590's time-0 hold (`sim-engine/src/sched/t0_hold.rs`: an assign reaching an effectful callee or reading a class handle, and every assign reading its output, waits for the first t0 batch, then is released in dependency waves): (a) a held UNCERTIFIED assign (in `ca_always`: an impure callee such as `$random`, a class-handle read, a delayed or multi-driver assign) is re-run in every pass of every later wave, so a held chain of them makes extra t0 calls (f07, a 6-link `$random` chain: PRE 30, vita 42, both oracles 6, and the next printed `$random` moves with the draw count: PRE -887079274, vita -445445430, iverilog -1295874971) and repeats calls on settled values (x3 tristate 4, both oracles 1; d19 delay chain 8, iverilog 1, verilator 3; e01 5, both oracles 1)
* its cost is §5.b T0-HOLD-CHAIN
* after t0 such an assign still re-runs on every settle pass (the "Diagnostics" re-run line: n_ca_objf2_tbL_H, t2t_c_fg_this_H, u20_c_fnew_member_H ×3 at time 2, verilator ×2), which holds §3.b `unique-if-chain`'s subroutine-body residue
* (b) waves are ordered per net, so links sharing one vector or array net run as a cycle (d18, six generate instances through `o[k]`: 18 calls, both oracles 6; e02 `c[k+1] = f(c[k])`: 9, iverilog 10, verilator 13)
* (c) a held cycle is released whole with everything below it, so a downstream link runs on a held net's `z` (k01 `f6 t=0 v=z`; iverilog `x`, verilator `0`)
* (d) a declined callee's body reads are not in `ca_deps`' read set (`levelize/mod.rs`), so its wave can come before the held driver of a net that body reads (r2h2 `f2 t=0 x=1 w1=z`, then `w1=0`; both oracles once, on `0`; PRE ran it on x first)
* (e) a `$fatal` latched by an assign's call does not stop the rest of that t0 settle (k06; PRE the same)
* fix for (a): re-run a held uncertified assign only in its own wave when its read set is complete (no declined callee in its calls), per wave otherwise
* §4.5.590's round 4 re-ran every one only in its own wave (f07 12 calls, r_chain = PRE) and was reverted: through a declined callee's body read the value stayed stale past t0 (r4a `W2 t=1 w2=0`, r4c, r4d, r4g, g06 `ev u=0 t=1`: events at t ≥ 1 in neither oracle)
* pins `t0_call_cont_assign_hold.rs` (residue and race pins)
* oracles: 2 oracles
* status: BLOCKED ((d): a declined callee's body reads in `ca_deps`' read set)

#### `🆕 AC` — a call the constant interpreter declines where a constant is needed · **BLOCKED**
* a call the constant interpreter declines, where vita needs a constant (a count, a width, a bound, a label): a replication count, an indexed part-select width or a `[m:l]` width over it is E3009 at the bound since §4.5.601 (`edge_gate.rs`; an x-valued count or width too), where it was an empty replication (probe p6 `r1=00000000 r2=00000000`; c_rep_case_M; `{f(2){"ab"}}` into a `string` printed `s=`: e02, t16), a 1-bit `+:` (e_pswr_case_M `pw=1`) or a 1-element `[m:l]` (h_prd_case_M `pr=1`, h_mdpr_case_M `m=1`, h_plsb_case_M `v[11:f(2)]` `pl=0`), iverilog and verilator `r1=0000007f r2=0000007f`, `s=abab`, `pw=7f`, `pr=ff`, `m=89abcdef`, `pl=1e`
* it still takes a fallback at exit 0 in the generate-case `default` (h_gcl_case_M, h_gcl10_case_N; the oracles take the label; sink `generate.rs:459`, a label that does not fold is no match, 🆕 T's sink; h_gcl_case_N is right by that accident; an x label is no match and right on PRE, all three: gl_div_s0, gl_div_s1, gl_expr_x, xd__G0, so the sink stays until row 76's result channel; a label whose body declines is this line's decline half: gl_decline_m `arm=default`, iverilog, sv2v, verilator `arm=label`) (19 §4.5.587 grounding cells + p6)
* the unmasked value of a call in an interpreter formal or local range is §5.2 Q-RANGEMASK (`const_decl_wsign`), its package half §3.b `pkg-text-open` (pk_ce_fml, pk_ce_loc `P=1000`, oracles `P=8`)
* fix: close upward first (METHOD): the 19 cells and p6 fold once §3.b `const-fn-case`, `const-fn-systask` and `unique-const-fn` land (its 10 `unique if` cells are `unique-const-fn`'s; e02 / t16 only if it states a string replication count, whose multiplier IEEE lets be non-constant), pk_ce_fml / pk_ce_loc once `const_decl_wsign` folds a bound holding a call (it declines one so `bit [f-1:0]` inside `f` cannot recurse) in the declaring scope (§3.b `pkg-text-open`: §4.5.589 binds a package routine's text to its package only where the caller's fold answers)
* then re-measure what still declines at each sink
* re-entry: `unique-const-fn`'s fix path (§4.5.587)
* oracles: 2 oracles
* status: BLOCKED (§3.b `const-fn-case`, `const-fn-systask`, `unique-const-fn`; the interpreter ranges §5.2 Q-RANGEMASK and §3.b `pkg-text-open`)

#### `🆕 AD` — routine text folded at the caller binds the caller's same-named names · **OPEN (part)**
* routine text folded or lowered at the caller's prefix binds a name in it to the caller's same-named function or constant
* §4.5.589 closed the package-routine half where PRE's fold answered (`elaborate/src/decl_scope.rs`: return, formal and local ranges, defaults, the frame reserve, the inline lane, `$bits(q::h)`, call typing and a constant call in a package routine's body bind the declaring package's)
* left here: a static package task's body-locals are not armed (`inline_task_locals.rs` `hoist_inline_task_locals`: m10_itask_par `logic [W:0] t` `v=232`, c23_task_blk, a block-local, `v=255`; iverilog, verilator, sv2v `v=8`, `v=15`)
* arm them as `inline_task` arms the formals
* a routine-local enum label in the routine's own range keeps PRE's caller binding (`decl_scope.rs` never probes a declared name: m5_enum_lbl_rt `v=232`; verilator `v=0`, the label; iverilog `v=8`, the package's; sv2v refuses; a split, not chased)
* the other halves are rows: `$unit` routines 🆕 AF, generate routines 🆕 AG, the instance-array prepass 🆕 AH, an imported routine's origin (the "Scoping" import line), the text PRE refuses (§3.b `pkg-text-open`)
* rv558_ovr's `$bits(P)` 32 (oracles 4) is the "Index sealing" override-leaf line, w05615 / w05639's `P=1000` (oracles 8) 🆕 AC's interpreter ranges
* a package in another staged compilation unit is refused (PROBE_CATALOG §4.5.589)
* ① a package function's local array dimension folds in the calling instance's scope, a legal program (row 33 r3, PLAN4 F4: the frame lowering of a package routine's local, shared code; filed here because Q-FRAMEDEFAULT, row 33's residue row in its record docs.patch, does not exist while row 33 is parked; local run log; PRE 79814020 and main's e0888973 alike): g_dim `package p; parameter int unsigned V = 5; function automatic int g; bit a [V]; return $size(a); endfunction endpackage module t; import p::*; localparam int unsigned V = 4; initial begin #1 $display("R %0d", g); $finish; end endmodule` `R 4`, sv2v → iverilog, verilator and iverilog `R 5`
* over enum labels, p's `MT = 4'h5` under t's `MT = 4'h6` (g_diml) `R 6`, all three `R 5`
* `p::g` with no import under t's `V = 4` (g_dimsc) `R 4`, all three `R 5`
* no shadow (g_dimctl) `R 5` on all
* body reads are right (g_called, g_calledl, g_ctl `R 5`)
* k22b (a package function writing a module's variable, illegal) runs `R ok` on the same route
* silent-wrong, pre-existing
* 3 oracles
* status: OPEN (the task half)

#### `🆕 AE` — the constant interpreter reads a never-assigned 4-state variable as 0 · **BLOCKED**
* the constant interpreter reads a never-assigned 4-state variable as 0 (its env is `BTreeMap<String, i64>`, its result `Option<i64>`): the return variable, seeded by `const_fn.rs:1545` `env.entry(name).or_insert(0)` (x2a `P=0000`, d10 `PX=0000 PI=0`, x2m / x2n beside a folded sibling: verilator `xxxx` / `x`; iverilog refuses `Unable to evaluate parameter P value: top.fx(32'sd2)`), and a 4-state local declared without a value (`:1339`; x2c `P=0000`, x2i `integer` `P=0`, x2l after a bit write `P=0001`, whose merge reads the unwritten bits as 0 at `:1624`: iverilog and verilator `xxxx`, `x`, `xxx1`)
* a bound read from it binds (x2k `b=1`; both oracles refuse the design)
* a known result read through it is wrong too (m19 `repeat (fd(2))`, `fd` testing `t == 4'd0`: `n=1`, iverilog and sv2v `n=2`, vita's own run time 2, m25)
* IEEE 1800-2017 §6.8 gives x
* fix: carry an x plane to each binder, which converts it (2-state), refuses it (≤64-bit 4-state) or holds it (>64-bit)
* every narrower cut descends (§4.5.587, §4.5.588): a decline on every read (r08 `t & 4'b0000`, `t === t`: both oracles `0000`, `1`) or on an x-bearing result (13 correct cells loud; s01 silent through 🆕 AC's sinks)
* a 4-state re-run keeping only a fully known result breaks a cancellation (p01 `localparam int Q = fd(2) - fx1(2);` PRE and iverilog `Q=0`, re-run `Q=1` by construction) that escapes through a parameter (`R = P - fx1(2)`), so no opt-in contains it
* sending a `repeat` count whose fold read such a variable to the run-time loop (`repeat_unroll_count`; the loop runs an x count 0 times) moves 8 cells silent→correct (m19, p06, p15, p16, p19 to `n=2`; p07, p13, p14 to `n=0`, hand-IEEE §12.7.2) but also seeds `enum bit [N]` locals and returns, which the parser records as 4-state `Logic` (`hdl-parser/src/typedefs.rs:351`, `functask.rs:201` `ret_two_state`) and vita's run time misreads (e01 `n=1`→`n=2`, e05 `n=2`→`n=0`; d11, a base-less enum return beside a seeded local, `n=2`→`n=0`; both oracles = PRE)
* until it lands, no lane a row opens from loud to a value may answer from a run that reads a never-assigned 4-state variable, directly, through a nested run or through a binding stored from such a run (row 48: `localparam logic [3:0] A = g;` binds 0 today, so a later `W = h(A) << 64` has no seed of its own, all three oracles x at bit 64; §4.5.633's mark says an elaboration read one, and §5.2's 4-state rule forbids a per-step stand-down)
* holds 🆕 U's wide→narrow half (§4.5.591: Gw_cae, Iwn_kae, Gw_kae), 🆕 V's moved decisions (§4.5.592: Z1g) and 🆕 AI's newly sized regions (§4.5.594: C1, Nq_launder, Apg), and through 🆕 AI 🆕 W
* re-entry: `unique-const-fn`'s fix path (§4.5.587)
* 2 oracles (locals), verilator + hand-IEEE (return variable)
* witness (batch 4 lens-diff S5): c02_4state_unbound_read `logic [7:0] t; if (a > 100) t = 1; return t;`, `f(3)`: PRE = POST `A P=00000000` rc 0; iverilog, sv2v → iverilog and verilator `A P=xxxxxxxx`
* witness (BIND-2 plan F7): g4 `begin logic [3:0] t; t[0] = 1'b1; if (i == 1) t = 4'd4; s = s + t; end` three times: PRE `A P=6`, iverilog `A P=0`, verilator not run
* note (Q-PKGBLKLEAK): with this defect in one of its constant calls a design keeps the block leak as well (`x_elsewhere`, `range_by_package_constant`)
* status: BLOCKED (§2 row 15's 2-state identity; a 4-state result channel from the interpreter to module-scope folds; the `repeat` cut: the "Size cast" enum lines; row 48 adds: no call arm in `fold_region`, no x plane in the ≤64-bit parameter and label stores, which refuse; order: Q-AESINK landed (§4.5.633), then row 76)

#### `🆕 AF` — a `$unit` routine folds at the calling module and binds its names · **OPEN**
* a `$unit` routine's text folds and lowers at the calling module's prefix: `inject_cu_items` (hdl-parser `module_items.rs:35`) copies unit items into every module and drops the unit routine where the module declares the name, so a call or constant in its ranges binds the module's (u_ret_fn `v=232 P=232`, u_tdw `x=ff b=8`, r24_unit_shadow, rv558_unit `P=255`; iverilog and verilator `v=8 P=8`, `x=f b=4`, `P=15`; sv2v copies unit items like vita, not an oracle here)
* fix: a declaring identity for injected unit items (a `$unit` pseudo-package §4.5.589's window keys on; an AST change and a `format_version` bump), which the "Scoping" package-body constant-domain line also needs
* oracles: 2 oracles
* note (Q-PKGBLKLEAK): a design where a `$unit` routine uses a name of which the module has its own keeps the block leak as well (`unit_constant_read_before`, `_in_a_callee`, `_in_a_range`, `_in_a_cast`, `unit_function_the_module_has`): 11, right today, would be 7
* status: OPEN (§5.2 row 4)

#### `🆕 AG` — a constant call in a generate block binds the module's same-named function · **OPEN**
* the constant lane has no generate scoping: `const_func_table` is module-level (`instance.rs:521`), so a constant call in a generate block binds the module's same-named function (x_gen_fn `P=7 bw=8`, iverilog `P=3 bw=4`; verilator refuses a generate-scoped constant function, IEEE 1800-2023 §13.4.3; staged two-CU st2 `c.g.P=5`, iverilog 3), and a module routine's header called from a generate block folds at the block's prefix (g_ret_modpar `P=232`, g_for_ret_par over a genvar `W`, rv558_gen `P=255`; both oracles `P=8`, `P=15`; rv560_genwide loud)
* fix: generate routines registered per scope in the constant table (the root of §3.b `gen-rtn-edges`' constant-call half: one slice) and a routine's header folded at its declaring prefix (`rtn_decl_scope` as the window key)
* iverilog (generate functions), 2 oracles (a module routine at a generate call site)
* status: OPEN (§5.2 row 3)

#### `🆕 AH` — an instance array binds a child's header at the parent's scope · **OPEN**
* cause: the instance-array prepass (`instance_array.rs:18` `elaborate_instance_array`,:91–144) binds a child's header parameters and port ranges at the parent's prefix with the parent's `const_func_table` and imports: a child default or port range calling `f` binds the parent's `f` (x_ia_hdr `top.u[1] p=5, u[0] p=5`, both oracles `u[0] p=5, u[1] p=a`; x_ia_port; x_t11 `p=a,p=a`, oracles `u[0] p=a, u[1] p=5`; §4.5.587's d01, d02), a child header `import q::*` is not applied (ia_pkg), and a body localparam a port range names is unbound (ia_lp `p=5,p=5`, verilator `u[1] p=a`, iverilog refuses)
* fix: run the prepass with the child's routine tables and header imports, the mirror of the `wire_ports` swap (`instance.rs:1075–1097`)
* a fold it opens from loud to a value obeys §5.2's 4-state rule (§2 🆕 AE; l22 over `fx(2)`: PRE E3009, both oracles `P=xxxx`)
* the element walk into its parent is PROBE_CATALOG §4.5.568's
* oracles: 2 oracles
* status: OPEN (§5.2 row 1)

#### `🆕 AI` — a signed constant of unknown width sign-extends into an unsigned region · **BLOCKED**
* a signed constant in a constant region whose width the walk cannot give folds sign-extended into an unsigned region (§4.5.593): `logic signed [7:0] X = -4; int N = 2;` with `X + {N{1'b0}}` (Ev12 `L=4294967292`, `== 8'hFC` `M=0`, `> 8'd100` `K=0`, a bound `vb=4`; iverilog, sv2v, verilator `L=252 M=1 K=1 vb=5`; the literal count `{2{1'b0}}`, Ev12c, is right)
* beside an unpacked-array-parameter element `(X | A[1]) == 8'hFE`, `(C ? X: A[1]) == 8'hFC` (Eu7–Eu9 `L=0 GI=else GC=def vb=4`; sv2v and verilator `1 then item 5`)
* under `==?` E3009 / E3010 / `vb=1` / generate-case `default` (Eu1, Eu2, Eu4)
* a signed array element `A[0] ==? …` E3009 and `default` (arrE; verilator `L=1`)
* `const_fn_width.rs` `const_self_width`: `K::Replicate` sizes its count with the literal-only `const_eval_u32` while the value path folds it with `fold_count`, a whole constant-array element has no width or sign arm (`const_signed_env`, `const_expr_signed` read it unsigned), and an unknown width turns masking off in `eval_const_env_at`'s leaf arm
* holds 🆕 W (its T-typed twin Tv12 is right on PRE and goes wrong under W)
* evidence: §4.5.594 sized both (the count by `fold_count` through the scope resolver, the element by its declared width and sign) behind one region rule (one entry per evaluation; a region holding a user call, and the constant-function interpreter as a whole, kept PRE's leaf rules): WRONG→OK 295, LOUD→OK 20 over 3082 cells, corpus byte-identical
* reverted whole after two BLOCKING rounds, 🆕 AE's 0 entering a newly sized region each time (`fl` reads a never-assigned local): round 1 through a nested region root that re-decided the rule under a call-bearing root (C1 `localparam int L = fl(0) + ((X + {N{1'b0}}) == 8'hFC)` PRE `L=0` = iverilog, cut `L=1`; C2, a generate-if over the same sum, `else` → `then`; C8 E3009 → `L=2`), round 2 through a constant that stored it first, named from a call-free region (Nq_launder `localparam Q = fl(0)`, Apg `localparam logic [7:0] A = fl(0)`: PRE `GI=else` = iverilog = sv2v, cut `GI=then`), which no structural "contains a call" rule can see
* fix: re-derive that sizing (METHOD) once 🆕 AE lands
* before it §5.2's 4-state rule holds, a region that holds a call keeps PRE's leaf rules, and no constant carries a mark of its own (Q-AESINK's mark is a fact about the elaboration)
* the other `None` arms with a signed sibling are "Constant domain" lines (a call count, `S.len`, a >64-bit neighbour)
* 3 oracles (Ev12), 2 (Eu7–Eu9)
* a NAME-FREE arithmetic count beside it is sized the same way (row 40 plan H5): `localparam int L = (({ {(1+1){1'b1}} } + 2'd1) == 2'd0);` `l=0`, `if (({ {(1+1){1'b1}} } + 2'd1) == 2'd0)` `gi=else`, iverilog 13.0 = sv2v = verilator 5.052 `l=1` / `gi=then` (the literal `{2'b11}` control is right), so a name-free narrowing does not close this line
* row 40's rule waits in the i64 walks for this line's re-derive
* status: BLOCKED (🆕 AE)

#### `31` — `$signed(a)*$signed(b)` in a continuous assign evaluates three times · **PERF**
* `$signed(a)*$signed(b)` in a CA evaluates 3× (values right)
* PERF

#### `32` — `$finish` called inside a function · **SPLIT**
* `$finish` in a function: iverilog stops, verilator runs on (`frame_eval.rs::run_frame_call_with`)
* SPLIT

#### `34` — why the clocking rows 23 and 24 wait · **DO-NOT-START**
* rows 23, 24 (clocking): 1 oracle, zero corpus demand
* DO-NOT-START

### Size cast / signedness

#### `enum-method-width` — an enum method's result is 32 bits instead of the enum's width · **OPEN**
* an enum method's result (`next`, `prev`, `first`, `last`, `next(N)`) is 32 bits wide instead of the enum's, so a self-determined use reads it wide: `{2'b11, e.next}` = `300000002` and `$bits(e.next)` = 32 on a module's own `logic [1:0]` enum variable (fp.enum_width_mod_ctl; iverilog and verilator `e` / `2`), `{~e.next}` = `fffffffd` (verilator `1`), the same in a class method (fp.enum_width_samemod `cn=02 bn=32`, verilator `0e` / `2`)
* `num` is `int` and right
* comparisons, `case` and a wider assignment are right by value
* the desugar emits untyped integer literals and a ternary chain (`enums.rs` `enum_method_expr`)
* a `$unit` class's enum property replayed into a module (row 67a's cross-container lane, `extends` and the with-block) keeps it refused until this closes (`class_scope.rs` pins, matrix row67a/enumw: on the `$unit` lane 17 of 42 cells wrong, the in-module and module-variable lanes the same shapes)
* near §0 10ⓐ (move the enum-method desugar into elaborate)
* no T-stage row
* 2 oracles
* OPEN
* witness (2026-12-12, §5.2 Q-SHAPE's plan 3, batch 7's binary; pinned in Q-SHAPE's home lane, PRE == POST at batch 8's boundary): g1_enum_method_width PRE `A b1=32 b2=32 b3=2 y=00 z=18`, iverilog 13.0 = verilator 5.054 `A b1=2 b2=2 b3=2 y=88 z=18`; agy's batch 8 differential review re-sighted it (d082)
* cure row c-ENUM (owner, 2026-12-12: now, about 5 h; outside Q-SHAPE): PARKED (owner, 2026-12-13) after three consecutive premise failures on one class, parse-time constant readers that fold without IEEE context, on the structural row K3 `Q-PARSEFOLD`; nothing of it is on `main`; its premise rounds filed §2 enum-step-negative, member-psel-decimal-oob, md-param-index-sized-arith, enum-label-wrong-size and md-param-reversed-sized-select

#### `Width probe` — the width probe runs diagnostics and serializes the dead node · **WALL**
* runs diagnostics and serializes the dead node (E3009 ×2)
* WALL

#### `Node width` — `ir_bits_of` gives the cast node's width, not the operand's · **WALL**
* `ir_bits_of(plain)` is the node's, not the operand's (`2'((s8>>u3)*s16)`)
* WALL

#### `Unknown width` — `ir_bits_of` has no width for a hierarchical or string read · **WALL**
* `ir_bits_of` → `None` (hier read, string): `2'(u1.mem[0] % 4)` `xx`
* WALL

#### `enum-bit-four-state` — a `typedef enum bit` stores and reads 4-state values · **FIXED**
* FIXED (small repair, `hdl-parser/src/typedefs.rs`): an enum over a 2-state vector base (`enum bit [N]`, or a `bit [N]` typedef) is recorded `Bit`, so it starts at 0 (Table 6-7) and an x written into it, by a procedural or a continuous assignment or a cast, reads 0 (6.11.2); the cast `T'(e)` still lowers. Still so: its `layout_exact` stays false (an associative key, a typed-array copy and a mixed struct keep refusing or reading as before), `$typename` prints the base (`bit[1:0]`), and a delayed `assign #(rise,fall)` onto a 2-state net takes the same path as a `bit` one (an existing 2-state delay defect, not the enum's). The text below is the record before the repair.
* `typedef enum bit [7:0]` stores 4-state (reads x, keeps `X`; the parser records `enum bit [N]` as `Logic`, `hdl-parser/src/typedefs.rs:351`, and a function returning one gets `ret_two_state` false, `functask.rs:201`: d01rt `repeat (fd(a2))` over a never-assigned `enum bit [3:0]` local `n=2`, d05rt over such a return `n=0`, iverilog and verilator `n=1`, `n=2`; a continuous or procedural write keeps x too, ENG-1c r2 lenses: S12 `e_t y; assign #(1,4) y = e_t'(a);` with `a` 01 → xx → 01 vita `W t=11 y=x \| W t=24 y=1`, iverilog = verilator `W t=14 y=0 \| W t=21 y=1`; E01 undelayed vita `y=xx`, iverilog = verilator `00`; E02 procedural, the same; q4g, and q4g4 a packed struct with an `enum bit` member; q4g5 `y = e_t'(4'bx01z)` vita `y=x01z`, iverilog = verilator `0010`)
* prerequisite of §3 ⑤ⓕ's enum base and of §2 🆕 AE's `repeat` cut
* oracles: 2 oracles
* note (Q-PKGBLKLEAK): `elaborate/src/respell.rs` left a routine whose leaking name may have such a type, for an x could stand where a leaked 0 was right; with the base recorded that doubt is gone and those routines are repaired (`enum_two_state_*`; `enum_two_state_written` 0 2 -> 0 1, both oracles)
* status: OPEN (§5.2 row 8)
* witness (2026-11-05, Q-DECLTYPE grounding g1/enum_bit_init): `typedef enum bit [1:0] {A = 2'd1, B = 2'd2} e_t;` `typedef enum logic [1:0] {C = 2'd1, D = 2'd2} f_t;` `e_t v; f_t w;` read before any write: PRE `R v=xx w=xx`, iverilog `R v=00 w=xx`, verilator `R v=00 w=00` (2-state: not an oracle for w), sv2v → iverilog `R v=zz w=zz`, hand-IEEE v=00 w=xx (Table 6-7, ieee1800-2017.txt:4237: an enum's default is its base type's)
* note: Q-DECLTYPE's S12 records a parameter typed by an enum typedef as kind not recorded (the parser keeps `Logic` for `enum bit`), so no reader treats it as 2-state until this item records the base kind

#### `baseless-enum-return` — a function returning a base-less enum reads its unset return as x · **OPEN**
* A function returning a base-less enum reads its never-assigned return variable as x at run time (d07rt `repeat (fr(a2))`, `if (fr == 4'd0) fr = B;`: `n=0`, iverilog and verilator `n=2`; the constant fold e07 `n=2` is right; d11, the same return beside a never-assigned `logic [3:0]` local, folds `n=2` and runs `n=0`)
* the parser records the return 2-state (`functask.rs:201` `ret_two_state`) and a base-less enum local is right (d09rt `n=1`)
* the run-time site is not found
* prerequisite of §2 🆕 AE's `repeat` cut
* iverilog + hand-IEEE (§6.19: the base is `int`)
* status: OPEN (§5.2 row 8)

#### `narrowing-cast-drops-x` — a 4-state narrowing cast drops x · **OPEN**
* 4-state narrowing drops x (`2'(a+1)` over `8'bxxxx_0011`)
* iverilog
* OPEN

#### `Call-leaf sign` — a sized cast over a call minus a constant zero-extends · **OPEN**
* `64'(f(1) - 40)` zero-extends
* give `expr_self_signed`'s `_ => false` the return type
* 2 oracles
* OPEN

#### `Real × fill` — a cast over a real and a fill literal skips the sign funnel · **WALL**
* `4'(RP ^ '0)` skips the funnel (`ast_ctx_signed`, `expr_is_real`)
* WALL

#### `signed-of-real-accepted` — `$signed` over a real is accepted in 7 of 22 positions · **OPEN**
* `$signed(real)` accepted in 7 of 22 positions (iverilog refuses all)
* make loud
* 2 oracles
* OPEN
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): g27 `$signed(r)` rc 0 `-3`; iverilog 13.0 `t.sv:5: error: The argument to $signed must be a vector type.`; verilator 5.054 `%Error: t.sv:5:29: Expected integral input to SIGNED`

#### `Nested cast` — an outer cast's context stops at an inner node · **OPEN**
* context stops at an inner node (`64'(-16'(u16))`)
* 2 oracles
* OPEN

#### `Fabricated width` — a cast over a method call or array reduction zero-extends · **BLOCKED**
* `40'(u1.f(0))`, `longint'(q.sum)` zero-extend
* also over a byte queue `bq` and `int ib[] = '{2**30, 2**30}`: `16'(bq.sum + 8'd10)` xx07 (verilator 5.052 = hand 0107), `16'(bq[0] + 8'd10)` 0009 (0109), `longint'(ib.sum * 2)` 0 (verilator -4294967296), `u12_t'(bq.sum)` x02 (hand 002), `u12_t'(a8 + bq.sum)` / `12'(a8 + bq.sum)` xxx (hand 101): no size-context predicate has an array-method arm (`ctx_signed_impl` / `size_ctx_self_width` / `has_opaque_leaf` / `select_chain`; PRE 01cac4b3, Q-WITHREAL r2 lens-sound s1_bare, lens-diff g7 TI_qs, TI_qs2)
* the with-form joins when Q-WITHREAL resumes
* status: BLOCKED (declared width for reduction / string / placeholder operands: §5.2 row 74)

#### `Double call` — a sized cast over a signed call calls it twice · **OPEN**
* `40'(sf(1) + 8'sd0)` calls `sf` twice
* `expr_size_ctx.rs` `lower_size_leaf` → `extend_signed_once`
* 2 oracles
* OPEN

#### `Element sign` — an unpacked element's sign is read for single-segment names only · **OPEN**
* `unpacked_elem_signed` takes single-segment idents only (`pk::pm[0]` zero-extends)
* iverilog
* OPEN

#### `type-param-array-sign` — a constant array typed by a type parameter keeps the default type's sign · **OPEN**
* A constant array typed by a type parameter keeps the default type's sign per instance: `localparam T AT [0:1] = '{8'hFC, 8'hFC};` under `parameter type T = logic signed [7:0]`, `localparam int L = (AT[0] + 8'sd0) < 0;` in `sub #(.T(logic [7:0])) u2` gives `t.u2 L=1`, verilator `t.u2 L=0` (E1, §4.5.594; u1 and `logic signed [15:0]` u3 right; iverilog `sorry: unpacked array parameters are not supported yet.`; sv2v reads every element unsigned, u1 `L=0`)
* 🆕 AI's element arm reads that type (PRE = §4.5.594's cut)
* site not traced
* verilator + hand-IEEE (§6.20.3)
* OPEN

#### `🆕 AJ` — an ANSI port continuation keeps its type parameter's default type · **OPEN**
* symptom: in an ANSI port list a continuation name (`input T a, b`) copies the previous port's type fields but not its type-parameter shape (`shape_param`), so with `T` overridden `b` keeps the default type's sign and kind at exit 0 (`hdl-parser/src/decls.rs:300-313`)
* note: the task and function formal continuation inherits the whole type, its typedef shape included (`hdl-parser/src/functask.rs:519-546`), and is right (n1_tf_cont PRE = iverilog)
* witness: d1_tp_cont `module m #(parameter type T = logic [3:0]) (input T a, b, output int ra, output int rb); assign ra = a; assign rb = b; endmodule` `logic signed [3:0] x = 4'sb1000; logic signed [3:0] y = 4'sb1000;` `m #(.T(logic signed [3:0])) u(.a(x),.b(y),.ra(ra),.rb(rb));` `$display("R ra=%0d rb=%0d", ra, rb);`
  * PRE `R ra=-8 rb=8` at exit 0, iverilog, sv2v → iverilog and verilator `R ra=-8 rb=-8`
  * the twin d1_tp_twin `input T a, input T b`: PRE, iverilog, sv2v → iverilog and verilator `R ra=-8 rb=-8`
* witness: d2_tp_cont2st the same header over `output logic [3:0] ra, output logic [3:0] rb`, `logic [3:0] x = 4'bx01x; logic [3:0] y = 4'bx01x;` `m #(.T(bit [3:0])) u(.a(x),.b(y),.ra(ra),.rb(rb));` `$display("R ra=%b rb=%b", ra, rb);`: PRE `R ra=0010 rb=x01x`, iverilog and verilator `R ra=0010 rb=0010`, sv2v → iverilog `R ra=x01x rb=x01x`
* witness: n1_three `(input T a, b, c, output int ra, rb, rc)` with `m #(.T(logic signed [3:0])) u(.a(x),.b(x),.c(x), …)` (x = `4'sb1000`) and `m #(.T(byte)) v(.a(8'h80),.b(8'h80),.c(8'h80), …)`, `$display("R ra=%0d rb=%0d rc=%0d vb=%0d vc=%0d", ra, rb, rc, v.rb, v.rc);`: PRE `R ra=-8 rb=8 rc=8 vb=128 vc=128`, iverilog `R ra=-8 rb=-8 rc=-8 vb=-128 vc=-128`
* witness: n1_out_cont `(input logic [3:0] a, output T y, z)` `assign y = a; assign z = a;` with `m #(.T(logic signed [3:0])) u(.a(4'b1000),.y(y),.z(z));` into `wire [7:0] y, z`, `$display("R y=%b z=%b", y, z);`: PRE `R y=11111000 z=00001000`, iverilog `R y=11111000 z=11111000`
* witness: n1_rev, the default `parameter type T = logic signed [3:0]` overridden `m #(.T(logic [3:0])) u(.a(4'b1000),.b(4'b1000), …)` and `m #(.T(logic signed [7:0])) w(.a(8'h80),.b(8'h80), …)`, `$display("R ra=%0d rb=%0d sa=%0d sb=%0d", ra, rb, sa, sb);`: PRE `R ra=8 rb=-8 sa=-128 sb=-128`, iverilog `R ra=8 rb=8 sa=-128 sb=-128` (the continuation keeps the default type in both directions)
* witness: n1_mixed_dir `(input T a, b, input logic [3:0] c, d, output int ra, rb, rc, rd)` with `m #(.T(logic signed [3:0])) u(4'b1000, 4'b1000, 4'b1000, 4'b1000, ra, rb, rc, rd);`: PRE `R ra=-8 rb=8 rc=8 rd=8`, iverilog `R ra=-8 rb=-8 rc=8 rd=8`
* note: Q-DECLTYPE's S12 (§4.5.635) keeps it byte-identical: `shape_param` stays outside `DataType`, and copying the whole `dtype` at the continuation would move these values
* oracles: iverilog, sv2v → iverilog and verilator (d1_tp_cont, d2_tp_cont2st), iverilog (n1_three, n1_out_cont, n1_rev, n1_mixed_dir)
* note: silent-wrong, pre-existing (PRE 92805863 = POST)
* status: OPEN
* source: local run logs

#### `🆕 AK` — a non-ANSI `input signed` port redeclared as an unsigned net reads unsigned · **OPEN**
* symptom: a non-ANSI port declared `signed` whose net declaration has no `signed` reads unsigned at exit 0, where IEEE 1800-2017 §23.2.2.1 makes the net signed too
* witness: d1b_nansi_08 `module c(a); input signed [3:0] a; wire [3:0] a; initial #1 $display("NA d=%0d b=%b n=%0d lt=%0d", a, a, $bits(a), (a < 0)); endmodule` `module top; c u('1); endmodule`
  * PRE `NA d=15 b=1111 n=4 lt=0` at exit 0, iverilog and sv2v → iverilog `NA d=-1 b=1111 n=4 lt=1`
  * verilator `%Error: t.sv:2:16: Non-ANSI I/O declaration of signal conflicts with type declaration: 'a'`
* note: IEEE 1800-2017 §23.2.2.1 (ieee1800-2017.txt:32051-32052): "If either the port or the net/variable is declared as signed, then the other shall also be considered signed."
* note: and its example (ieee1800-2017.txt:32070): `wire [7:0] c; // net c inherits signed attribute from port`
* note: the reverse order is right: d1b_nansi_06 (`input [3:0] a; wire signed [3:0] a;`) PRE `d=-1 lt=1` = iverilog
* note: silent-wrong, pre-existing (PRE 92805863 = POST, Q-DECLTYPE S12 differential lens D-N1)
* oracles: iverilog, sv2v → iverilog and hand-IEEE (verilator refuses the source)
* status: OPEN
* source: local run logs N1

#### `respell-drops-const-type` — a package md parameter's use site reads an imported constant as a 32-bit integer · **OPEN**
* symptom: `respell_pkg_expr` (`hdl-parser/src/packed_md.rs:198`, `dec_lit` at `:225` and `:228`) replaces a constant the package imported by `dec_lit(v)`, dropping the width and sign `ConstVal` holds (`hdl-parser/src/lib.rs:314-318`)
* witness: n3b_respell_wrap (p2 imports p1's `localparam logic [3:0] U = 4'd15;`, `localparam logic [U + 4'd1: 0][1:0] P`; the module imports p2): PRE `A bp=34 sz=17 p0=10` = sv2v → iverilog
* verilator `A bp=2 sz=1 p0=10`
* iverilog `sorry: packed array parameters are not supported yet`
* note: spelling only the declaration exactly gave `A bp=2 sz=17` (Q-SYMMIX re-plan 1, local run log), so the declaration and every use site move together
* fix: the respell keeps `ConstVal`'s width and sign (a sized literal)
* measure the package type-parameter caller (`hdl-parser/src/pkg_type_param.rs:113`, `:116`) with it
* oracles: verilator and hand IEEE: a parameter with a type keeps it (IEEE 1800-2017 §6.20.2), and a range bound is self-determined (§11.6.1), so U + 4'd1 is 4 bits and 15 + 1 wraps to 0: [0:0][1:0], verilator's bp=2 sz=1
* iverilog refuses a packed array parameter
* sv2v → iverilog sides with vita
* status: OPEN

#### `body-typedef-sym-mix` — a function-body symbolic struct over mixed-sign parameters is laid out wrong · **OPEN**
* symptom: a symbolic packed struct typedef in a function body, its members over a signed and an unsigned parameter, is laid out wrong at exit 0: Q-SYMMIX's composition on the body-typedef route (`in_body_typedef`), which emits no module item
* witness: h13_body_func `module top #(parameter NS = 4'shF, parameter L3 = 4'd15);` `function automatic int f;` `typedef struct packed { logic [L3 - 5'sd14: 0] a; logic [NS + 5'sd2: 0] b; } s_t;` `s_t v;` `return $bits(v);` `$display("A f=%0d", f);`
  * PRE vita-main 8c970e9b `A f=20` at exit 0
  * oracles: iverilog = verilator `A f=4`, sv2v `` t.sv:3:5: Parse error: missing expected `endfunction` ``
* note: every minted candidate kept PRE's bytes here (TK5: no ticket for a body typedef, h13 and n07), so it waits on Q-SYMMIX's re-entry with spelling (C) (§5.2 Q-SYMMIX)
* status: OPEN

#### `specparam-data-type` — a `specparam` with a data type, or outside a module, is accepted · **OPEN**
* symptom: `hdl-parser/src/params.rs` parses `specparam` as a localparam (`parse_param_prefix`, `:198`), so a data type on it, and a `specparam` in a package, an interface or a generate block, are accepted with a value where the three tools refuse
* IEEE 1800-2017 A.2.1.1 `specparam_declaration::= specparam [ packed_dimension ] list_of_specparam_assignments;` (ieee1800-2017.txt:52085-52086): no data type, no signing; A.1.4 `non_port_module_item` (:51826-51830) and A.7.1 `specify_item` (:53212-53216) are its only homes
* witness: i01_spec_int_uns `specparam int unsigned X = -1;` PRE vita-main 8c970e9b and S1v-Q `A x=4294967295` at exit 0; i02_spec_int `specparam int X = -1;` `A x=-1`; i03_spec_logic_sgn `specparam logic signed [3:0] X = 4'hF;` `A x=-1`
* oracles: iverilog `t.sv:2: syntax error` `t.sv:2: error: Invalid module item.`, sv2v `` t.sv:2:3: Parse error: missing expected `endmodule` ``, verilator `%Error: t.sv:2:13: syntax error, unexpected int, expecting IDENTIFIER or IDENTIFIER-for-pathpulse or randomize` (`unexpected logic` on i03)
* witness: s_pkg_spec_legal `package p; specparam [3:0] X = 4'hF; endpackage`, s_ifc_spec_legal (an interface) and s_gen_spec_legal (an if-generate): PRE = S1v-Q rc 0 `A x=15`
* oracles: iverilog `t.sv:1: syntax error` / `t.sv:1: error: specparam declarations are not allowed in interfaces.` / `t.sv:2: error: specparam declaration is not allowed in generate block.`, sv2v a parse error on each, verilator `%Error: t.sv:1:12: syntax error, unexpected specparam` on each
* note: with a leading signing S1v-Q refuses all of them at the signing token (§5.2 Q-PARAM2STATE, k7_specparam, sp_gen_R5, sp_ifc_R5, p_spec_pkg); `docs/manual/003_language-reference.md:141` says only that a specparam is not restricted to a `specify` block
* witness (row 23's premise judge 2, local run log): `package p; specparam int N = 4; typedef struct packed { logic [N-1:0] a; } t_t; endpackage` read as `p::t_t v;`: PRE 4d1d84bb rc 0 `A b=4`
  * oracles: iverilog `t.sv:2: syntax error`, verilator `%Error: t.sv:2:3: syntax error, unexpected specparam`
* status: OPEN

#### `typeparam-value-signing` — a type-parameter value with a second or misplaced signing is accepted · **OPEN**
* symptom: a type-parameter value with two signings, or a signing after its packed range, is accepted, the first signing winning (`hdl-parser/src/type_params.rs:457` `:462` `:483`)
* IEEE 1800-2017 A.2.2.1 `data_type::= integer_vector_type [ signing ] { packed_dimension } | integer_atom_type [ signing ]` (ieee1800-2017.txt:52141-52143): one signing, before the dims
* witness: i08_tpval_dbl `module c #(parameter type T = int signed unsigned);` `T v;` `v = -1;` `$display("A vlt=%0d b=%0d", v < 0, $bits(v));` PRE vita-main 8c970e9b and S1v-Q `A vlt=1 b=32` at exit 0
* witness: i09_tpval_trail `parameter type T = logic [3:0] signed` with `v = 4'hF;` PRE `A vlt=1 b=4`
* oracles: iverilog `t.sv:1: syntax error` `I give up.`, sv2v `sv2v: t.sv:1:42: Parse error: expected comma or end of declarations` (`:43` on i09), verilator `%Error: t.sv:1:42: syntax error, unexpected unsigned` (`t.sv:1:43: syntax error, unexpected signed` on i09)
* note: S1v-Q refuses a leading signing only, and a type-parameter value does not route through `parse_param_prefix`
* status: OPEN

#### `let-fill` — a fill as a whole `let` body or a `let` argument loses its context width · **OPEN**
* symptom: an `'x` / `'z` fill that is a whole `let` body, or the argument of an untyped `let` formal used as the whole body, takes one bit instead of the width of the context the `let` is expanded in, so only bit 0 is unknown and the rest are 0; a fill under an operator in the body is right; PRE == POST (§5.2 Q-LOSSYSPELL's premise judge 1, filed 2026-11-19 at batch 6's landing, not caused by batch 6); IEEE 1800-2017 §11.12 (txt:12999-13001) expands a `let` in the context of its use, and §5.7.1 (txt:3017-3019) sizes an unbased unsized literal by its context; the lowering is `lower_let_use` (`elaborate/src/sva_decl.rs`)
* witness: b3_letfill, `logic [69:0] w1, w2, w3, w4;`, `let LX = 'x; let ID(q) = q; let A(q) = q | 70'h0; let T(q) = c ? q: 70'h0;`, `w1 = LX; w2 = ID('z); w3 = A('z); w4 = T('x);`: vita 54bc2791 rc 0 `A w1=00000000000000000X w2=00000000000000000Z w3=xxxxxxxxxxxxxxxxxx w4=xxxxxxxxxxxxxxxxxx`
  * oracles: iverilog 13.0 `t.sv:2: sorry: let declarations (LX) are not currently supported.` (and ID, A, T); verilator 5.054 `%Error: Internal Error: t.sv:2:28:../V3Ast.cpp:713: Node has no back, already unlinked?`
* witness: b3_letctl (same directory), the `'1` and `'z` twins and two controls, `let S = a + b; let L1 = '1; let LZ = 'z; let G(q) = q + 1'b1;` into a 9-bit, two 70-bit and a 9-bit target: vita rc 0 `A w1=100 w2=000000000000000001 w3=00000000000000000Z w4=100`
  * oracles: verilator 5.054 --binary `A w1=100 w2=3fffffffffffffffff w3=000000000000000000 w4=100` (its `'z` twin reads 0); iverilog the same `sorry` lines
* face (2026-11-20, batch 6's differential lens round 2, local run log RG2; FI2; main's re-measure on 86fa310d and 4080c161, local run log): a `let` whose body is a lone unsized literal other than a fill is substituted at its self-determined width too: p01, `let L = '1; a = L; b = ('1);` into 8-bit targets: vita `00000001 11111111`; verilator 5.054 `11111111 11111111`; iverilog 13.0 `sorry: let declarations (L) are not currently supported.`; p10, `assign w = L; b <= L; a = L + 8'd0;`: vita `00000001 00000001 00000001`, verilator `11111111 11111111 11111111`; f17 `let L = 'x; a = L;`: vita `0000000x`, verilator `00000000`; p06, 70 bits, `let L = 'x`: vita `00000000000000000X`, verilator 0s; control p13 `let L = b + d` (4 bits, carry into 8) vita `16 16` = verilator; IEEE 1800-2017 §11.12 (txt:13005-13007) substitutes the actual "enclosed in parentheses"; §5.2 Q-LOSSYSPELL reads `let_any` 1 and `fill_xz` 1 on these units (a `let` body is not a mark site), so the record does not read them as exempt; IEEE_CHECKLIST.md's 11.12 box is empty for it (batch 6's re-read); §2 event-control-unsized-fill is the same effect through another wrapper, no shared funnel found
* note: §5.2 Q-LOSSYSPELL's `let_any` bit stays until this entry and §5.2 Q-LETCAST are both right (Q-LOSSYSPELL.md, D-RETIRE); §2 let-shadow-width is another `let` defect
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* oracles: 1 oracle on the `'1` form (verilator), none on the x / z forms (verilator's internal error, iverilog's sorry) + hand-IEEE
* status: OPEN

#### `call-argument-fill` — a fill passed as a call argument lowers at one bit · **OPEN**
* symptom: an `'x` / `'z` / `'1` fill passed as an argument of a queue method (`push_back`, `push_front`, `insert`), as an element of a queue concatenation, as a class method or constructor argument, or as a hierarchical function's argument lowers at one bit instead of the formal's or element's width, so a 70-bit element reads `...01` / `...0X` / `...0Z`; a fill written to a variable and then passed, and a task argument, are right; PRE == POST (§5.2 Q-LOSSYSPELL's plan 2, filed 2026-11-19 at batch 6's landing, not caused by batch 6); IEEE 1800-2017 §5.7.1 (txt:3017-3019) sizes an unbased unsized literal by its context, and an argument takes the formal's type
* witness: k8_q1, `logic [69:0] q[$]`, `q.push_back('1); q.push_front('1); q.insert(1, '1);`, then a sized all-ones and a variable pushed, and `p = {'1, '1}; p[0] = '1;`: vita 54bc2791 rc 0 `A q0=000000000000000001 q1=000000000000000001 q2=000000000000000001 q3=3fffffffffffffffff q4=3fffffffffffffffff` and `B p0=3fffffffffffffffff p1=000000000000000001 n=2`
  * oracles: iverilog 13.0 and verilator 5.054 both `A q0=3fffffffffffffffff q1=3fffffffffffffffff q2=3fffffffffffffffff q3=3fffffffffffffffff q4=3fffffffffffffffff` and `B p0=3fffffffffffffffff p1=3fffffffffffffffff n=2`
* witness: k9_qxz (same directory), the x / z forms: vita rc 0 `A q0=00000000000000000Z q1=00000000000000000Z q2=00000000000000000X q3=zzzzzzzzzzzzzzzzzz` and `B p0=zzzzzzzzzzzzzzzzzz p1=00000000000000000X p2=00000000000000000Z`
  * oracles: iverilog 13.0 `A q0=Zzzzzzzzzzzzzzzzzz q1=Zzzzzzzzzzzzzzzzzz q2=Xxxxxxxxxxxxxxxxxx q3=Zzzzzzzzzzzzzzzzzz` and `B p0=Zzzzzzzzzzzzzzzzzz p1=Xxxxxxxxxxxxxxxxxx p2=Zzzzzzzzzzzzzzzzzz`; verilator 5.054 `%Error-UNSUPPORTED: t.sv:2:36: Unsupported tristate construct: CMETHODHARD 'push_front'`
* witness: k10b_class (same directory), a constructor `o = new('1)`, a method `o.set('z)`, a hierarchical function `u.g('z)` and a task `tk('1, r2)`: vita rc 0 `A k=000000000000000001 f=00000000000000000Z r1=00000000000000000Z r2=3fffffffffffffffff` and `B r3=000000000000000001 f=zzzzzzzzzzzzzzzzzz`
  * oracles: iverilog 13.0 `A k=3fffffffffffffffff f=Zzzzzzzzzzzzzzzzzz r1=zzzzzzzzzzzzzzzzzz r2=3fffffffffffffffff` and `B r3=3fffffffffffffffff f=Zzzzzzzzzzzzzzzzzz`; verilator 5.054 `%Error-UNSUPPORTED: t.sv:8:36: Unsupported tristate construct: ARG`
* note: whether the defect is the fill only or every context-sized argument is not measured (plan 2's M13, UNMEASURED); §5.2 Q-LOSSYSPELL's `fill_xz` bit counts these fills (they are not the plain `=` / `<=` FILL `;` shape) and retires with the row that fixes these four families
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* oracles: 2 oracles on the `'1` form, 1 (iverilog) on the x / z forms
* status: OPEN

#### `hier-concat-fill` — a fill into a concatenation with hierarchical targets sizes the first only · **OPEN**
* symptom: an `'x` / `'z` / `'1` fill assigned to a concatenation that holds hierarchical targets (`{loc, u.a, u.b} = 'x;`, also `<=`, a continuous `assign` and a for-clause) is sized for the first deferred hierarchical piece only, so the other pieces take zeros, where IEEE 1800-2017 §5.7.1 (l.3017-3019) sets every bit of the fill and §11.4.12 (l.11982) treats the concatenation as one packed vector; silent, rc 0; PRE == POST on 86fa310d and 4080c161 (batch 6's outside read round 2, local run log F1; main's re-measure local run logs L2-8)
* witness: r1a_hier_concat_one, `child u;` with `logic [3:0] a` and `logic [65:0] b`, `{u.a, u.b} = 'x;`: vita PRE `a=0000 b=00000000000000000000000000000000000000000000000000000000000000xxxx`; iverilog 13.0 `a=xxxx b=xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx`; verilator 5.054 `a=0000 b=000000000000000000000000000000000000000000000000000000000000000000` (2-state)
* witness: r1a_hier_concat_min (the same directory), `{loc, u.a, u.b} = 'x;` and its `'z`, nonblocking and class-free siblings: PRE `S1: loc=00000000 ua=0000 ub=0000xxxx`, `S2: loc=00000000 uc=0000 ud=0000zzzz`, `S5: loc=00000000 wa=0000 wb=0000zzzz`, `S8: fa=0000 fb=0000xxxx`; both oracles refuse one line of it (iverilog `t.sv:22: internal error: Index name {u.fa, u.fb} is not a PEIdent.`, verilator `%Error: t.sv:22:10: syntax error, unexpected '{', expecting ';'`)
* cause (the report's): `deferred_lvalue_sentinel` in `expr_ctx.rs`, under `resize_rhs_for_lvalue`, takes the first deferred hierarchical chunk of the target, and `resolve_pending_fill_widths` (`hier_defer/write.rs`) re-sizes the fill for that chunk alone
* note: §5.2 Q-LOSSYSPELL's fix H made it right and was pulled out with the row's park (2026-11-21), so it stands on main; its fix is §5.2 Q-FILLCTX's (a door of that row)
* status: OPEN

#### `concat-unsized-literal` — an unbased unsized literal in a concatenation (`{'1}`) is accepted · **RECORD**
* symptom: RAISED, an IEEE ambiguity with no verdict: `{'1}` and `{2{'1}}` are accepted at 1 bit and 2 bits, as both oracles do; IEEE 1800-2017 §11.4.12 (l.11976) says "Unsized constant numbers shall not be allowed in concatenations." and §5.7.1 (l.3017-3020) defines `'0 '1 'x 'z` as unsized single-bit values; whether the second is the first's "unsized constant number" is not settled here; PRE == POST (batch 6's differential lens round 3, local run log O4; cells local run log, hc_rep, h_rep2)
* note: if the clause applies, the accept is illegal (IEEE first, owner 2026-11-17) and this entry becomes OPEN with that reading quoted
* status: RECORD

### Constant domain (i64)

#### `wide-decline-deliberate` — the i64 constant fold declines above 64 bits on purpose · **HELD**
* Above 64 bits the decline is deliberate (`const_unsigned_at_sixty_four.rs`)
* HELD

#### `untyped-64bit-wrap` — an untyped 64-bit `*` / `+` wraps · **HELD**
* An untyped 64-bit `*` / `+` wraps (= verilator; iverilog self-contradicts)
* HELD

#### `huge-untyped-power` — a huge untyped `**` that only one oracle runs · **RECORD**
* A huge untyped `**` hangs iverilog (verilator alone)
* RECORD

#### `placement-cast-fold-residue` — constant folds of a concat carry, concat x/z and prim casts stay loud · **OPEN**
* Placement / cast fold residue (concat carry, concat x/z, `int'(7)`, `longint'` bit 63) is loud
* route to the width-aware interpreter walk
* 2 oracles
* OPEN

#### `size-wrapping-cast` — a size-wrapping cast over a constant division declines · **WALL**
* Size-wrapping cast `4'((4'd8+4'd8)/4'd3)` declines (`const_eval_cast`)
* WALL

#### `deep-const-fn-chain` — a 70-deep constant-function chain is loud · **OPEN**
* A 70-deep constant-function chain is loud (iverilog 71)
* charge depth on re-entry only
* iverilog
* OPEN

#### `empty-string-width` — an empty string literal's width is 1 bit · **OPEN**
* `$bits("")` / untyped `P = ""` is 1 bit (oracles 8)
* read the literal numerically
* 2 oracles
* OPEN

#### `Declined wide walk` — a cast inside a wide expression keeps the unlimited i64 answer · **OPEN**
* `int'(NM) ^ 64'h0` keeps the unlimited i64 answer
* `fold_region` arms per consumer (§4.5.562's design; §5.2 Q-PRIMCAST: the core has no prim-cast arm, so `byte'(N200) + 16'd0` keeps the walk's `ffc8` where iverilog, sv2v and verilator give `00c8`, row 48)
* 2 oracles
* OPEN

#### `Masked overflow` — a 32-bit constant overflow is masked to the wrong value · **OPEN**
* `((0-1)*(0-1)-2)/2` at 32 bits is 0 (oracles `7fffffff`)
* `const_fn_width.rs` `checked_mul` → wrapping + mask
* 2 oracles
* OPEN

#### `gen-case-i64-compare` — generate `case` compares two i64 values · **OPEN**
* Generate `case` compares two i64 values
* size the case and items once (`fold_bits_at`), not pairwise (§4.5.555; §4.5.594's D21: `case (X + {N{1'b0}}) 8'hFC:` over a signed `X` `GC=def`, iverilog, sv2v, verilator `GC=fc`, its literal-count twins too, and 🆕 AI's fix leaves it, so the same expression's generate-if then disagrees)
* 2 oracles
* OPEN

#### `select-write-unfolded-local` — a select write into an unfolded local reads 0 for the other bits · **OPEN**
* A select write into a local whose initializer did not fold reads 0 for the other bits (`const_fn.rs:1624` at 01cac4b3, `env.get(name).copied.unwrap_or(0)` over the unbound local `bind_const_decl` leaves; the statement 🆕 AE's x2l reads 0 through, here a declined 2-state initializer; §4.5.633's set marks the run): a41 `int t = int'(2.5); t[0] = 1'b0; f = t;` `P=0`, iverilog, verilator and sv2v `P=2`
* declining there makes the twins that read only written bits or overwrite every bit loud (p03 `t[0] = 1'b1; f = {31'b0, t[0]};` and a 32-bit overwrite loop: `P=1 Q=0` = all three oracles)
* close upward: fold the initializer (the `int'(…)` placement / cast residue above) or track the written bits
* 2 oracles
* OPEN

#### `block-local-named-function` — a block-local named like its function is the return variable · **OPEN (part)**
* A block-local named like its function is the return variable to the constant interpreter (one flat env): `function automatic logic [3:0] f; begin logic [3:0] f; f = 4'd1; end endfunction` folds `P=1` (c80_shadow_ret, review dr1 N2), and `begin int f; end` reads the same slot (s12 `P=0000`, verilator `xxxx`, iverilog and sv2v refuse): §4.5.633's `shadowed` flag marks both, the value stays
* verilator `P=x`, sv2v `P=1`, iverilog refuses
* IEEE 1800-2017 §6.21: the block's `f` is another variable, and the return variable is never written (§6.8)
* verilator + hand-IEEE.
* The same family, outside the mark, in a package routine only and on invalid text (IEEE 1800-2017 §13.4.1, the implicit variable is in that scope; a module twin is E3009): a local named `f` narrower than `logic [7:0] f`: h2_narrow_read `logic [3:0] f; f[0]=1'b1; f[1]=1'b1; f[2]=1'b1; f[3]=1'b1; return f;` `00001111`, iverilog `xxxx1111`, sv2v `00001111`, verilator `Non-ANSI I/O declaration of signal conflicts with type declaration: 'f'`
* h2_narrow_past, the same four writes, then `f[5]=1'b1;` and no return, `00101111`, iverilog `xx1x1111`, sv2v `Unable to evaluate parameter P value: top.p_f(32'sd1)`, verilator as h2_narrow_read
* a formal named like its function: h2_formal `function automatic logic [7:0] f(input int f);` and an empty body, `p::f(1)` `00000001`, iverilog `Function p.f port f is not an input port.`, sv2v `Unable to evaluate parameter P value: top.p_f(32'sd1)`, verilator `Duplicate declaration of signal: 'f'`
* h2_formal_ret, the same with `return f;`, `00000001`, sv2v `00000001`, iverilog and verilator as h2_formal
* a 2-state body local: sh_pkg_body_int (b_int) `function automatic logic [3:0] g(input int a); int g; endfunction` `00000000`, iverilog `Unable to evaluate parameter P value: <select=q.g(32'sd1)[(0)+:8] expr_type=logic>`, sv2v the same over `top.q_g`, verilator `Non-ANSI I/O declaration of signal conflicts with type declaration: 'g'`.
* §4.5.633's set is empty on all five
* renamed, h2_ren_narrow marks `f.f` and b_int_tw marks `g.g`
* witness (BIND-2 plan F5): g2b `function automatic int f(input int a); begin logic [3:0] f; f = a; end endfunction`, `f(300)`: PRE `A P=12`; iverilog `error: Unable to evaluate parameter P value: top.f(32'sd300)`; verilator lint accepts, its value not run
* closed in part (batch 10, Q-PKGBLKLEAK): the block's variable has a name of its own where the design's second elaboration is taken (`elaborate/src/respell.rs`): g2b 12 -> 0 as a constant, 300 -> 0 at run time (verilator 0 0). c80_shadow_ret and s12 stay: 4-state and never written, so the call has no value in the second elaboration (`named_like_the_function`, `module_return_never_named`). A formal or a body-top local named like the function is invalid text (13.4.1) and stays
* OPEN

#### `ca-delay-const-call` — a continuous-assign delay over a constant call folds an unset variable as 0 · **BLOCKED**
* A continuous-assign or net-declaration delay over a constant-function call that reads a never-assigned 4-state variable folds 🆕 AE's 0 (`const_eval.rs` `fold_ca_delay`): `assign #(fd(2)) w = r;` and `wire #(fd(2)) w = r;` delay 1 where iverilog and verilator delay 2 (p05b, p08b)
* `#(fx1(2))` (`xxx1`) delays 1 where iverilog and sv2v take the x delay as 0 (p10), as vita's run-time lane does (p12, `#(dv)` with `dv = 4'bxxx1`)
* that lane (`ca_delay_rt.rs`) shares 🆕 AE's `repeat` cut's enum prerequisites (d12, an `enum bit [3:0]` local: folded delay 1 = iverilog and verilator, run-time twin d12rt delay 2), and routing there must count the routed assign as delayed in `demote_runtime_delay_on_resolved_nets`, which otherwise drops its delay on a resolved net where today's folded delay is E3001 ("Delays": a resolved multi-driven `wire` drops a runtime delay)
* oracles: 2 oracles
* status: BLOCKED (the "Size cast" enum lines)

#### `huge-packed-net-panic` — a huge 2-D packed `bit` vector panics at net allocation · **OPEN**
* `bit [65535:0][65535:0]` panics at net allocation
* make it loud
* OPEN

#### `three-width-models` — three code paths each model a declared width · **RECORD**
* Three declared-width models (`const_decl_wsign`, `const_bound.rs::decl_is_wide`, `ast_kind_range_width`)
* RECORD

#### `unsigned-return-read-signed` — the interpreter reads an `int unsigned` return signed · **OPEN (part)**
* The interpreter reads an `int unsigned` return signed (`const_fn_ret_wsign`)
* 2 oracles
* note (Q-PKGBLKLEAK): the second elaboration of `elaborate/src/respell.rs` runs no such function: a design with one keeps its block leak as well (`unsigned_beside_a_leak_that_stays`, both oracles 1 ; `unsigned_return_hidden`)
* status: OPEN (sign, scope half BLOCKED: declaring-scope fold)

#### `formal-shadows-parameter` — a formal shadowing a parameter is selected as the parameter · **OPEN**
* A formal shadowing a parameter is selected as the parameter (`const_param_select_env`), and so is a LOCAL beside a same-named constant, seeded or written: the select arm (`const_fn.rs:1124-1142`) reaches `lookup_scoped` at `const_select.rs:541` with no `envw` guard (the Ident arm has it, `const_fn.rs:942`), so vita reads the constant's word and no env read happens.
* witness: Beside `localparam logic [3:0] t = 4'hA;`, a local `logic [3:0] t; t[0]=1'b1;`: h52_local_part `return t[1:0];` `00000010`, iverilog, sv2v and verilator `000000x1`
* h52_local_idx `return t[1 +: 2];` `00000001`, all three `000000xx`
* h52_cmp `if (t[1] == 1'b1) return 8'd1; return 8'd2;` `00000001`, all three `00000010`, a wrong arm
* h52_index_shadow `u = 4'hF; u[t[1]] = 1'b0; return u;` `00001101`, iverilog and sv2v `00001110`, verilator `Internal Error:../V3Number.cpp:1063: toUInt with 4-state 2'bx`.
* With `return t[1];` and the constant elsewhere: `$unit`, h52_unit `00000001`, all three `0000000x`
* a package import, h52_import `00000001`, all three `0000000x`
* the generate block holding the call, h52_gen `Q=00000001`, all three `Q=0000000x`
* a parameter overridden to `4'h0`, h52_param_ov `00000000`, all three `0000000x`
* a package function called beside the constant, h53_pkg_mod `00000001`, iverilog and sv2v `0000000x`, verilator no value (`Specified --top-module... was not found in design`, the harness).
* With no seed: h52_local_written `t = 4'h5; return t[1];` `00000001`, all three `00000000`
* witness: the formal, h52_formal `input logic [3:0] b` `return b[1];`, `f(4'h5)`, `00000001`, all three `00000000`.
* A local of another name beside the same constant is E3009 (h52_local_ctl `u`, all three `0000000x`).
* evidence: PRE 719e37d2 = §4.5.633's binary on every witness, and its set is empty on all of them: the read is the constant's word, not a seeded one.
* note: A fix moves output, so §4.5.633 left it
* oracles: 3 oracles
* status: OPEN

#### `nonzero-lsb-local-concat` — a non-zero-LSB local in a concat is read by position · **OPEN**
* A non-zero-LSB local in a concat is read by position (`envw` has no LSB; the write twin is §5.2 Q-CONSTSELLSB)
* 2 oracles
* OPEN

#### `negative-replication-count` — a negative replication count is accepted · **OPEN**
* A negative replication count is accepted (`fold_count`, `const_eval_u32`)
* 2 oracles
* OPEN

#### `call-count-replication-width` — a replication counted by a constant call has no width · **BLOCKED**
* cause: A replication counted by a constant call has no width (`fold_count` has no call arm by design, §4.5.371 ⓸; `const_eval_u32` folds literals only), so a signed neighbour folds sign-extended where the count is not evaluated (Rfn_t_s `(C ? X: {f2(2){1'b0}}) == 8'hFC` `L=0`, `GI=else`, `vb=4`; iverilog, sv2v, verilator `L=1`, `then`, `vb=5`), a bound takes 🆕 AC's fallback (Rfn_a_s_rb `vb=1`, 3 oracles `vb=5`) and a value position is E3009 (Rfn_a_s_lp; 3 oracles `L=1`)
* §4.5.594's cut left it
* oracles: 3 oracles
* status: BLOCKED (a call arm in `fold_count`, §4.5.371 ⓸ · 🆕 AE for a call that reads a never-assigned variable · 🆕 AC's sinks)

#### `string-len-self-width` — `S.len` has no self width in a constant region · **OPEN**
* `S.len` has no self width in a constant region (`const_self_width` `K::Call`: no `const_fn_def` for a two-segment call), so a signed neighbour folds sign-extended: Oslen_o_s `((X | 8'd0) + S.len) == 32'd254` over `localparam string S = "ab"` `L=0`, `GI=else`, `vb=4`
* iverilog and verilator `L=1`, `then`, `vb=5` (sv2v refuses)
* the `+ 32'sd2` twin is right (§4.5.594)
* 2 oracles
* OPEN

#### `wide-signed-name-count` — a >64-bit signed neighbour of a name-count replication folds wrong · **OPEN**
* A >64-bit signed neighbour beside a name-count replication folds wrong: `localparam logic signed [64:0] X = -4;` with `(X + {N{1'b0}}) > 65'd100` (K_w65) `L=0`, iverilog, sv2v, verilator `L=1`
* the literal twins `X + 65'd0`, `X + 2'b00` are right, and 🆕 AI's i64 count arm does not reach it (§4.5.594)
* site not traced
* 3 oracles
* OPEN

#### `byte-cast-type-width` — `byte'(…)` folds without the type width · **OPEN**
* `byte'(…)` folds without the type width (`const_eval_cast`)
* 2 oracles
* OPEN

#### `x-compare-count-collapses` — a count over an x-holding signed compare collapses to 0 · **OPEN**
* A count over `4'sbx000 == 8'sd5` collapses to 0 (`wide_eq_with_unknowns`)
* 2 oracles
* OPEN

#### `wrapped-zero-divisor` — a modulo by a divisor wrapped to zero binds the unlimited answer · **OPEN**
* `16'd1 % ('1 + 1'b1)` divides by a wrapped zero: the width-aware i64 walk wraps the divisor to 0 at the 32-bit region (x, IEEE 1800-2017 §11.4.3), and a caller that answers with the unlimited i64 walk binds `1 % 2^32`
* evidence: row 48 measured `(16'd1 % ('1 + 1'b1)) + 1` silent at a `localparam int`, an untyped and a 128-bit parameter (`c=2`; iverilog 0, x, x), a declaration and an unpacked bound (`n=3`), an override (`p=2`; iverilog 0), an enum label (`el=2`; iverilog and verilator refuse), a generate-case scrutinee (`gl=2` for a label 2; all three `default`) and a 40-bit packed container (`P=1`; verilator x; Q-MEMBSRC's P11)
* FIXED §4.5.632 (Q-XFALLBACK) for every ≤64-bit parameter binder (module, generate, instance, package) and the four declaration-bound sinks, which refuse a certified x (E3009, the divisor and its width named; `0 ** -k` the same): the int, untyped and 40-bit container cells and both bounds
* still silent: the 128-bit parameter (Q-XCORE), the override, the scrutinee and the label (row 48's route rows: Q-CHAINROUTE and row 49's re-text, held for the re-derive after row 74; they read the unlimited walk first), a fallback with 0 under every x bit at a 4-state target (`localparam logic [31:0] L = 16'd0 % ('1 + 1'b1);` 0, iverilog x — kept for the 2-state `int`, whose IEEE value it is, until Q-PARAM2STATE records the target's state), and a local `localparam int PX = 4` shadowing a wildcard-imported `real PX` (row 48 review r4 k_shx, `PX / 8 + (16'd1 % ('1 + 1'b1))` 1: iverilog 0, sv2v → iverilog and verilator x) until Q-REALSPLIT
* oracles: 2 oracles
* status: OPEN (the rows named)

#### `typed-localparam-unconverted` — a typed localparam whose range does not fold at parse time stays unconverted · **OPEN**
* A typed localparam whose declared range does not fold at parse time is stored unconverted in the parser's constant table: `module t #(parameter int N = 3); localparam logic [N:0] X = 32; typedef struct packed { logic [X:0] m; } c_t;` gives `X=0 bits=33`, iverilog, sv2v → iverilog and verilator `bits=1` (found in row 23's review)
* the T stage (§5.2 row 68) or V (row 48) decides where it is converted
* decided (owner O-1, 2026-11-15; local run log §6 O-1): neither, row 48 is delivered with no build (48.md:2) and row 68 does not take it; §5.2 Q-TLPCONV converts it, after Q-TPCARRIER
* 3 oracles
* consumers (Q-CONSTSELLSB park, premise judge 2 F1): `type_param_literal_range` folds a type parameter's bounds through this table, `msb: Self::folded_bound(self.const_bound(&r.msb)?, r.span)?,` (`hdl-parser/src/pkg_type_param.rs:71`), for a non-overridable type parameter (`hdl-parser/src/type_params.rs:252`)
* consumers: `respell_pkg_expr`, the `pkg::t` typedef twin of a name the package imported, writes the table's value as a literal, `return Self::dec_lit(v as u32, span);` (`hdl-parser/src/packed_md.rs:158`)
* witness: `module top #(parameter int W = 4);` `localparam logic [W-1:0] L = 16;` `localparam type T = logic [L+3:L];` `T x;` with `x = '0; x[2] = 1'b1; x[3] = 1'b1;`: PRE 4d1d84bb rc 0 `V x=0000 L=0 lo=16 hi=19`
  * oracles: iverilog and verilator `V x=1100 L=0 lo=0 hi=3`
* witness (c1_tp_width): the same with `localparam type T = logic [L+3:0];` and `x = '1;`: PRE rc 0 `V b=20 x=11111111111111111111 L=0`
  * oracles: iverilog and verilator `V b=4 x=1111 L=0`
* witness (c1_twin_mod): `package q;` `localparam int M = 19;` `localparam logic [(1 ? 3: 2):0] L = 16;`, `package p;` `import q::*;` `typedef logic [M:L] o_t;`, `o_t x;` in the module: PRE rc 0 `V x=0000 b=4 lo=16 hi=19`
  * oracles: iverilog and verilator `V x=00000000000000001100 b=20 lo=0 hi=19`
* control (c1_tp_mod_fit): c1_tp_mod with `L = 2`, which fits: PRE `V x=0011 L=2 lo=2 hi=5`, as iverilog and verilator
* note (rows 68 + 23 grounding, local run log G3): W1 (`hdl-parser/src/params.rs:891-937`) is the table's one value writer; imports, the package export, generate and scope snapshots copy its value
* storing no value, measured on PRE spellings W1 does not fold ` in a package): 2 right → wrong, 6 right → loud (§5.2 Q-TLPCONV)
* witness (plan/m1/cells/pfv_tp): `localparam logic [W-1:0] L = 2 + 0 * W;` `localparam type T = logic [L+3:L];`: PRE `A b=4 lo=0 L=2`, where `L = 2` (p_pf_tp) prints `A b=4 lo=2 L=2`
  * oracles: iverilog and verilator `A b=4 lo=2 L=2`
  * cause (plan/m2/cells/tps_hdr_lsb): `localparam type T = logic [W+3:W];` over a header W: PRE `V b=4 lo=0 hi=3 x=0000`, iverilog and verilator `V b=4 lo=4 hi=7 x=0100` (§5.2 Q-TPCARRIER)
* right → loud (plan/m1/cells.tsv): pfv_enum and pkx_imp_enum (E3009, enum method unavailable), pfv_dbaser, pkx_imp_mem and pkx_scoped_mem (E2002), pkx_twin (E3009, ``undefined name `L` is not allowed in a constant range bound``), each where the fitting twin and both oracles agree
* right → wrong (plan/m1/cells/pkx_twin_decoy): the twin's L read in an importer with its own `localparam int L = 7;`: PRE `V x=0000000000000 b=13 lo=7 hi=19`, its fitting twin and both oracles `V x=000000000000000011 b=18 lo=2 hi=19` (§2 typedef-dims-reresolve)
* OPEN

#### `dev-overflow-release-wraps` — a dev build overflows where release wraps to the right constant · **RECORD**
* symptom: three constant spellings overflow an integer in a debug build where the release build wraps to the value the oracles give; no dev binary was built, so each panic is inferred from the code (PARSE-1 premise E1, E7, E8)
* witness: E1, `cw_eval`'s plain i128 `*` (now `ctx5_binop`) at w = 64 with unsigned operands from 2^63.5 up: g_p1_mul64_i128, release `bits=7`
* witness: E7, `const_eval_cast` (`const_fn.rs:831` `:864`) `(1i64 << w) - 1` at w = 63 is `i64::MIN - 1`, release wraps to the right mask; no reaching cell (the hazard the comment of `coerce_i64_to_width` names and avoids)
* witness: E8, `typedefs.rs:477` `:479` `1i128 << w` at an explicit enum base w ≥ 128: enum_w128 `typedef enum logic [127:0] {A = 5, B} e_t;` `e_t e = B;`: release PRE 56c997be, iverilog and verilator `L e=6`
* witness (2026-11-17, §4.5.648, Q-MDRVMIX premise judge 2 L11, local run log): "the debug build panics `attempt to add with overflow` at hdl-ast/src/range_rules.rs:349:34 and:319:33 on record cells qvalrulesd/lens3/diff/cells/d2_T05_v15 and qvalrulesd/premise5/cells/j2i (release wraps there)"; at 92579c89 `range_rules.rs:319` is `Lane::ParamRange => m.abs_diff(l) as u32 + 1` and `:349` is `Lane::TypedefCast => m.abs_diff(l) as i64 + 1`; the judge's population sweep (a debug probe) lists 4 cells at probe rc 101 under L11, each with no RESULT; REPORT.txt gives no oracle text and no release value for them
* note: PARSE-1 (§4.5.638) kept each verbatim (lanes L4, L14, L15; local run log D5); the fix is a value row's decision (§5.2 VAL-1's cast arm)
* status: RECORD

#### `enum-base-overflow-silent` — an enum base wider than 2^64 bits runs with a wrapped width · **OPEN**
* symptom: an enum base range whose bound overflows 64 bits folds to a wrapped width and the design runs, where both oracles refuse it
* witness: b_base_ovf `typedef enum logic [4611686018427387904*4+3:0] {A = 20, B} e_t;` `v = B;` `$display("L n=%s v=%0d", v.name, v);`: PRE 56c997be `L n= v=1` rc 0
* oracles: iverilog `warning: verinum::as_long truncated 66 bits to 63, returns 3` and `t.sv:2: error: Enumeration name A has a value that is too large 32'sd20.`; verilator `%Error-ENUMITEMWIDTH: t.sv:2:55: Enum value exceeds width of enum type (IEEE 1800-2023 6.19)`
* note: PARSE-1 premise E2, kept byte-equal by PARSE-1
* status: OPEN

#### `const-atoi-underscore` — a constant-folded `atoi` stops at an underscore · **OPEN**
* symptom: the constant-folded string method `atoi` stops at the first `_`, where the run-time method skips it (`const_str.rs`, out O5 of §5.2 PARSE-1)
* witness: atoi_us `localparam string S = "1_0"; localparam int A = S.atoi;` beside `string s = "1_0";`, `$display("L a=%0d r=%0d", A, s.atoi);`: PRE 56c997be `L a=1 r=10` rc 0
* oracles: verilator `L a=10 r=10`; iverilog `L a=1 r=10`; IEEE 1800-2017 §6.16.9: "The conversion scans all leading digits and underscore characters ( _)" (ieee1800-2017.txt:4642), so 10
* note: PARSE-1 premise E10, kept byte-equal by PARSE-1
* status: OPEN

#### `bits-width-over-i32` — `$bits` of a vector 2^32 bits wide prints -1 · **OPEN**
* symptom: a width of 2^31 or more overflows the 32-bit answer of `$bits`
* witness: lf_10_pmd `logic [1:0][2147483648-1:0] q;` `$display("%0d %0d", $bits(q), $size(q, 2));`: PRE = POST `-1 -2147483648` rc 0 (about 6 GB, 11 s)
* oracles: iverilog `0 -2147483648`, verilator `0 -2147483648`, sv2v → iverilog `-4294967296 -2147483648`
* note: batch 2 lens-diff N-2, not batch 2's; `$size` agrees with the oracles, `$bits` does not
* status: OPEN

#### `const-fn-signed-return-unsigned-context` — a signed constant-function return in an unsigned context keeps its sign · **OPEN**
* symptom: SILENT: a `logic signed [7:0]` constant-function return added to an unsigned `8'd0` in a parameter's value is summed signed, at rc 0
* witness: f49_signed_return_ctx `function automatic logic signed [7:0] f(input int a); logic signed [7:0] t; t = -a; return t; endfunction` `localparam int P = f(3); localparam int Q = f(3) + 8'd0;`: PRE = POST `A P=-3 Q=-3` rc 0 (main's re-run on the frozen binaries)
* oracles: iverilog, sv2v → iverilog and verilator `A P=-3 Q=253`
* note: the same sum over a parameter, or at run time, is 253 in vita (probe q1 `A Q=253 r=253 d=253`); the nearest line, §2 unsigned-return-read-signed, is the reverse direction
* note: batch 4 lens-diff S6, PRE = POST, not batch 4's
* note (Q-PKGBLKLEAK): the class: a parameter's initializer or override that holds a call is folded by the walk that has no width and no sign (`ctx_width_names_are_evident`, const_fn_width.rs, has no arm for a call), so it is wrong wherever a negative value stands beside an unsigned operand or a value leaves its 32 bits before `/ % >>`: `pk::t(171) / pk::f(5)` (byte, unsigned vector) -17, both oracles 34 ; `(w(3) - w(5)) % w(5)` -2 for 4. The second elaboration of `elaborate/src/respell.rs` counts each of them as unsure
* status: OPEN

#### `const-fn-redecl-init-reads-prior` — a constant-function local's initializer that names the local itself · **OPEN**
* symptom: a block declaration's initializer that names its own local reads the last loop iteration's value (g5, rc 0), and on a first pass, or beside a module parameter of that name, is E3009 (c29, k1: LOUD)
* witness: g5 `for (int i = 0; i < n; i++) begin int t = t + 1; if (i == 0) t = 10; s = s + t; end`, `f(3)`: PRE `A P=33` rc 0
* oracles: g5 iverilog `A P=12`; verilator lint accepts, its value not run: one value oracle, so no severity word
* witness: c29_init_reads_self_redecl `for (int i = 0; i < k; i++) begin int t = t + 5; acc = acc + t; end`, `f(3)`, and k1_shape_before_init `localparam int t = 7;` beside `int t = t + 1; return t;` in `f`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``
* oracles: iverilog `A P=15` (c29), `A P=1` (k1); verilator 5.054 `--lint-only` accepts both, its value not run: one value oracle each, no direction written
* cause: the plan's lanes L2 (a declared, unbound local's read is loud), L5 and L9
* note: BIND-2 plan F4 and batch 4 lens-sound N-S4b (c29, k1 pinned as PRE prints in `frame_pins.rs`; k1 is BIND-2a's named killer of M2); PRE = POST, not batch 4's
* note (batch 10, Q-PKGBLKLEAK): at run time, beside an outer variable of the name, the block's variable is its own (`own_initializer_run` 7 4 -> 1 1, both oracles). As a constant and in a loop such a design keeps today's answer (`own_initializer`, `own_initializer_in_a_loop`)
* status: OPEN

#### `enum-step-negative` — a decimal `next(-1)` / `prev(-1)` steps one label back · **OPEN**
* cause: `x.next(-1)` / `x.prev(-1)` with a decimal step: the parse-time step is read as a signed i64 (`hdl-parser/src/expr_primary.rs:269` `const_lit`) and wrapped by `rem_euclid` (`enums.rs:164-168`), so −1 steps one label back
* witness: c1_next_neg_dec (`y1 = x.next(-1); y2 = x.next(s.first); y3 = x.prev(-1); y4 = x.next(x.last + x.last);` on `{A, B, C}` from A, `s.first` = −1 of a `logic signed [1:0]` enum; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing): PRE = POST `N1 y1=2 y2=2 y3=1 y4=1`
* oracles: iverilog 13.0 `N1 y1=0 y2=0 y3=0 y4=1`; verilator 5.054 compile killed at 300 s; 1 oracle + IEEE
* IEEE 1800-2017 §6.19.5.3: `function enum next( int unsigned N = 1 );`; the step is a subroutine input, an assignment-like context (§10.8: "The passing of a value to a subroutine input, output, or inout port"), so −1 is 2^32−1
* note: c-ENUM's premise round 2 (2026-12-12); cause home K3 `Q-PARSEFOLD`; c-ENUM's plan 3 kept PRE here (its step argument is a PRE-form position); c-ENUM is parked on Q-PARSEFOLD (owner, 2026-12-13)
* status: OPEN

#### `member-psel-decimal-oob` — a member part-select with negative or ≥ 2^32 decimal bounds reads in-range bits · **OPEN**
* cause: `hdl-parser/src/struct_sel.rs:724` folds the bounds with `const_lit` (i64) and maps them with `range_rules::low_u32_clamped` (`m.min(l).max(0) as u32`) and `PartSelectSub.width_u32` (`(m - l).unsigned_abs() as u32 + 1`), so an out-of-range select lands on real bits
* witness: c3_psel_neg_dec (`s_t s = 8'h5a`; `s.f[-1:-2]`, `s.f[4294967297:4294967296]` on a `logic [3:0]` member; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing): PRE = POST `P3 a=01 b=01`
* oracles: iverilog 13.0 `P3 a=xx b=xx`; verilator 5.054 `%Error: t.sv:4:61: Value too wide for 32-bits expected`; 1 oracle + IEEE
* IEEE 1800-2017 §11.5.1: "A part-select that addresses a range of bits that are completely out of the address bounds of the vector, packed array, packed structure, parameter or concatenation, or a part-select that is x or z shall yield the value x when read and shall have no effect on the data stored when written."
* note: the write twins (`struct_sel.rs:877`, `:915`) check bounds and refuse: read side only; cause home K3 `Q-PARSEFOLD`; near row 24 (member part-selects, PARKED)
* status: OPEN

#### `md-param-index-sized-arith` — a sized-arithmetic index into a multi-dimensional packed parameter is widened · **OPEN**
* cause: the select lowering embeds the raw index into 32-bit offset arithmetic (`hdl-parser/src/packed_md.rs:297-375`, the `range_rules` respell builders with `LitFold = const_lit`), so the self-determined 2-bit sum (0) is computed as 4 and reads `P[8]`
* witness: c5_mdparam_off (`localparam logic [2:0][3:0] P = 12'h321`, `P[1][2'sh3 + 2'h1]`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing): PRE = POST `C5 p=1`
* oracles: verilator 5.054 `C5 p=0`; iverilog 13.0 `t.sv:2: sorry: packed array parameters are not supported yet.`; 1 oracle + IEEE
* IEEE 1800-2017 §11.5.1: "Each of these expressions shall be evaluated in a self-determined context."; §11.8.1: "The sign and size of any self-determined operand are determined by the operand itself and independent of the remainder of the expression."
* note: the same embedding sits under `remap_pv_idx` (`scope.rs:162-184`), `struct_sel.rs:695` and `guarded_offset` (`structs/member_array.rs:677-695`): narrow run-time arithmetic indexes there UNVERIFIED; elaborate twin K3 `Q-IDXSIGNCTX`; cause home K3 `Q-PARSEFOLD`
* status: OPEN

#### `enum-label-wrong-size` — a sized enum label whose size differs from the base is accepted and mis-read · **OPEN**
* witness: c8_wide_u64lit (`typedef enum logic [69:0] {A = 64'h8000_0000_0000_0000, B}`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing): PRE = POST `H8 f=18000000000000000 l=8000000000000001`
* oracles: iverilog 13.0 `Enumeration name A has an incorrectly sized constant.`; verilator 5.054 `H8 f=008000000000000000 l=008000000000000001`; 1 oracle refuses + IEEE, verilator accepts
* IEEE 1800-2017 §6.19: "If the integer value expression is a sized literal constant, it shall be an error if the size is different from the enum base type, even if the value is within the representable range."
* note: k03h_label_signed_hand (`typedef enum logic signed [3:0] {Q0 = 2'h2, Q1}`, re-run at batch 8's landing): PRE = POST `K3 q=2 n=-2` (the label table reads `2'h2` at its own 2 bits by the base sign, `hdl-parser/src/const_fold.rs` `const_lit_enum`, while the stored value is 2), iverilog `t.sv:5: error: Enumeration name Q0 has an incorrectly sized constant.`, verilator `K3 q=2 n=3`; fix: refuse as iverilog (correct-or-loud), a K7 neighbour (accepted though IEEE forbids); cause home K3 `Q-PARSEFOLD` (the label cast, §6.19)
* status: OPEN

#### `md-param-reversed-sized-select` — a reversed sized select of a multi-dimensional packed parameter reads x digits · **OPEN**
* cause: `hdl-parser/src/packed_md.rs:332` reads the bounds with `const_lit` (Decimal only) and declines the sized form, so the reversed-select refusal never fires and the lowering embeds the raw bounds
* witness: r04_md_rev_h (`parameter logic [2:0][3:0] P = 12'h321`, `$display("R4 v=%h", P[2'h0:2'h2])`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing, whole output files equal): PRE = POST `R4 v=` and 4194304 hex digits, 4194303 `x` then `3` (counted at batch 8's landing; c-ENUM's filing text said "4194304 x digits")
* oracles: no oracle on the sized form: verilator 5.054 `R4 v=xx3` on the method form `P[x.first:x.last]`, iverilog 13.0 no line (packed array parameters unsupported); IEEE
* IEEE 1800-2017 §11.5.1: "The first expression shall address a more significant bit than the second expression."
* note: the decimal form `P[0:2]` is refused (E2002 "a range select in the dimension's own direction ...", r04_md_rev_dec), and so is the method form (r04_md_rev_m); c-ENUM's plan 2 fixed it in its slice S1b, plan 3 has none; cause home K3 `Q-PARSEFOLD`
* status: OPEN

#### `pkg-sum-mod-divisor-context-wide` — a `%` whose divisor wraps to 0 in its 8-bit context folds as if wider · **OPEN**
* cause: the parameter fold beside a package constant evaluates `8'hFF + 8'h01` wider than its 8-bit context, so `5 % 256 + 3` = 8 where the 8-bit divisor is 0 and the `%` is x; with `'1 + 1'b1` as the divisor (nr3_foldx_pkg) the same fold is refused honestly (E3009 `parameter L value is x: the divisor of the % ... is 0 in its 8-bit context`)
* witness: probe_foldx_ctxw (`localparam logic [7:0] L = (8'd5 % (8'hFF + 8'h01)) + p::N;`, `p::N = 8'd3`); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `R l=00001000`
* oracles: iverilog 13.0 = verilator 5.054 `R l=xxxxxxxx`
* IEEE 1800-2017 §11.4.3: a modulus by zero yields x; §11.6.1: the operands of `+` take the context's width
* note: Q-NAMERES's spike, 2026-12-14 (local run log)
* status: OPEN

### Index sealing

#### `queue-dyn-index-unsealed` — a signed index into a queue or dynamic array is read unsigned · **OPEN**
* Queue / dyn index unsealed (`q[-8'sd1]` reads 255; `dynarr.rs`)
* iverilog
* OPEN

#### `call-index-unsealed` — an index given by a function call is not sealed · **OPEN**
* Call index unsealed (`arr[fneg(0)]`, `mg[u.hs(1)]`)
* 2 oracles
* OPEN

#### `index-call-repeats` — an index holding a call or `$urandom` is evaluated more than once · **OPEN**
* `gp[0][$urandom] = 1` draws twice (`array_word_index_domain.rs`), and the element write `m[f(2)] = 4'hA` over `logic [15:0][3:0]` calls `f` three times (§4.5.587 probe p5, iverilog once; e_sel2: a `unique` miss in `f` reports W4031 three times, both oracles once)
* iverilog
* OPEN

#### `packed-element-overhang` — a `+:` select that overhangs a packed element · **SPLIT**
* Packed element `+:` overhang (`packed_select_signed_index.rs`)
* SPLIT

#### `wide-shift-override` — a parameter override shifting by a 128-bit amount stays E3009 · **OPEN**
* `#(.P(32'd1 << 128'd70))` stays E3009
* 2 oracles
* OPEN

#### `wide-tree-low-bits` — a declined >64-bit tree binds its low 64 bits · **OPEN**
* A declined >64-bit tree binds its low 64 bits (`const_wide_num.rs` zero-divisor arm)
* 2 oracles
* OPEN

#### `override-fill-default-type` — a fill in an override tree keeps the default's type · **OPEN**
* A fill in an override tree keeps the default's type
* region width via `declared_override_widths`
* 2 oracles
* OPEN

#### `override-leaf-default-type` — an unreadable override leaf keeps the default's type · **OPEN**
* An unreadable override leaf (element, replication, call, `$rtoi`, prim cast, `SZ_0'(B8)`) keeps the default's type (Eovu_R `#(.P(X + {N{1'b0}}))` onto an untyped `P`: `P=-4 B=32`, iverilog, sv2v, verilator `P=252`)
* symptom: an untyped `localparam` holding a name-count replication or a whole element binds the unlimited fold the same way (Adiv_lv `X / {N{1'b1}}` `L=4294967295 B=32`, 3 oracles `L=84 B=8`; the literal twin Tardiv_lv is right): the declared-width value lane (`param_init_at_declared_width`; `ctx_width_names_are_evident`, the fill line's `declared_override_widths`) has no replication or element arm, so 🆕 AI's width fix alone gives these the right width and a wrong value (§4.5.594: 8 cells, Adiv_lv `L=255 B=8`)
* verilator (the `localparam` half 3 oracles)
* status: OPEN

#### `signed-param-reads-unsigned` — a `parameter signed` with an unsigned value reads unsigned · **BLOCKED**
* `parameter signed A = 4'd10` reads unsigned (`param_decl_width_opt`; §4.5.559): `parameter signed X = 4'hf` prints `R 15`, oracles -1 (v_s, local run log; PRE 79814020 and main's e0888973 alike)
* status: BLOCKED (the alias line below)

#### `gen-scope-alias-width` — a generate-scope alias `localparam C = A;` binds 32 bits · **OPEN**
* A generate-scope alias `localparam C = A;` binds 32 bits (`param_decl_width_opt` alias arm)
* 2 oracles
* OPEN
* witness (2026-11-05, Q-DECLTYPE plan round 2): a module-scope alias `localparam A = C;` is recorded at parse time as 32 bits, signed, whatever C's shape (`hdl-parser/src/params.rs` `param_const_shape`, its (Implicit, None) arm), so a struct member sized through it differs from its plain twin
* witness: t1_alias_neg `localparam C = 4'shF;` `localparam A = C;` `typedef struct packed { logic [A + 5'd1: 0] m; } s_t;` `s_t v;` `logic [A + 5'd1: 0] n;` `$display("A sm=%0d n=%0d a=%0d", $bits(v.m), $bits(n), A);`: PRE `A sm=1 n=17 a=-1`, iverilog, sv2v → iverilog and verilator `A sm=17 n=17 a=-1`
* witness: t3_alias_wrap `localparam C = 4'hF;` `localparam A = C;` `typedef struct packed { logic [A + 4'd1: 0] m; logic [C + 4'd1: 0] k; } s_t;` `s_t v;` `logic [A + 4'd1: 0] n;` `logic [C + 4'd1: 0] nk;` `$display("A sm=%0d n=%0d sk=%0d nk=%0d", $bits(v.m), $bits(n), $bits(v.k), $bits(nk));`: PRE `A sm=17 n=1 sk=1 nk=1`, iverilog and verilator `A sm=1 n=1 sk=1 nk=1`, sv2v → iverilog `A sm=17 n=17 sk=17 nk=17`
* witness (rows 68 + 23 premise judge 1, local run log): `localparam int unsigned U = 7;` `localparam X = U / 2;` and a struct member `[X / -1 + 4:0]`: PRE 4d1d84bb rc 0 `A b=2 X=3`
  * oracles: iverilog and verilator `A b=5 X=3`
  * X is stored signed where U is `int unsigned` (premise/REPORT.txt J4: "`X = U / 2`, U int unsigned: stored signed")
* note: a prerequisite of Q-TABLEKW (filed at S1v's landing)
* source: local run log, t3_alias_wrap, local run log R7 F10

#### `signed-string-default` — `signed` on a string default is dropped · **OPEN**
* `signed` on a string default is dropped (`str_param_raw`)
* 2 oracles
* OPEN
* note: the keyword is recorded since §4.5.635 (`ParamDecl` dtype.signing)
* the string route (`param_is_untyped`, `str_param_raw`) still ignores it on purpose, pinned by `cli/tests/param_default_takes_declared_type.rs` an_untyped_string_default_is_unchanged, so this item's fix reads the record

#### `fill-override-wide-default` — a fill override onto a >64-bit default binds at its width · **OPEN**
* A fill override onto a >64-bit default binds at its width (`override_at_declared_width`)
* 2 oracles
* OPEN

#### `unsigned-param-signed-override` — a `parameter unsigned` with a signed override binds signed · **OPEN**
* `parameter unsigned U` + a signed override binds signed (`ParamDecl.signed`)
* `is_sign_declared` = format bump
* 2 oracles
* OPEN

#### `instance-array-override-width` — an instance-array parameter takes a sibling array's override width · **OPEN**
* An instance-array parameter takes a sibling array's override width (`instance_array.rs`)
* 2 oracles
* OPEN

### Inline / frame binds

#### `hier-leaf-inline-region` — a hierarchical leaf in a §11.6.1 region lacks the child's environment · **OPEN**
* A hierarchical leaf in a §11.6.1 region declines without the child's environment (typed parameter, `defparam`, generate / array instance)
* a width channel (`coerce_int_width`)
* 2 oracles
* OPEN
* witness (2026-11-05, Q-DECLTYPE plan p18b_envfold_untyped): `module c #(parameter P = 4'sd15); logic signed [P+16:0] hs; initial hs = 16'hFFFF; endmodule` `c u;` `logic signed [63:0] r1, r2;` `r1 = 64'(u.hs); r2 = u.hs;` `$display("A b=%0d r1=%0d r2=%0d", $bits(u.hs), r1, r2);`: PRE `A b=16 r1=65535 r2=-1` at exit 0, iverilog and verilator `A b=16 r1=-1 r2=-1` (sv2v → iverilog `syntax error` on the cast) -- the size cast reads the hierarchical signed leaf as 65535 where a plain assignment of the same leaf in the same run reads -1
* note: the same `r1=65535` with `parameter unsigned P = 4'sd15` (p18_envfold) and `parameter unsigned P = -4'sd1` (p18c_envfold_negu), where both oracles print 65535 (their P is 15), so r1 does not follow P on PRE
* note: silent-wrong, pre-existing (PRE 92805863)
* source: local run log, p18_envfold, p18c_envfold_negu
* cause: a signed child net whose width names a parameter the env fold binds inexactly or not at all (signed, ranged, an integer-unsigned slot, or a non-exact default) has no recorded shape and is read zero-extended
* evidence: local run log k1_e7_mech `cs` / `cr` / `ci` (PRE 255, iverilog and verilator -1), local run log e2_neglit, e3_identsrc and e4_ovr_env no-keyword twins `rt=255` (iverilog = verilator -1), e6_exactset `fr=f0` (the oracles 0), the texts copied whole from each RES at filing
* note: shared funnel: the exact gate (`elaborate/src/expr_size_hier_exact.rs:93`, `hier_leaf_shape`) and the size-cast lane (`elaborate/src/expr_size_ctx.rs:189-205`, `:397-410`, `:590-605`), fixed by neither S12 nor S1v

#### `interface-member-port-width` — an interface member through a module port keeps the old width · **OPEN**
* An interface member through a module port keeps the old width (`p.uh`)
* verilator
* OPEN

#### `interface-facts-declined` — interface members the §4.5.510 fact table declines · **OPEN**
* Interface members the §4.5.510 fact table declines (block-local shadow, import range, generate instance)
* 2 oracles
* OPEN

#### `signed-string-arg-accepted` — `$signed` of a string and two-argument `$unsigned` are accepted · **OPEN**
* `$signed(<string>)` and `$unsigned(a, b)` are accepted
* make loud
* 2 oracles
* OPEN

#### `inline-time-literal` — a time literal in an inline region folds at 64 bits · **OPEN**
* A time literal in an inline region folds at 64 bits
* 2 oracles
* status: OPEN (§5.2 Q-TIMELITCONST)

#### `runtime-time-literal` — a time literal in a run-time operation keeps the integral context · **OPEN**
* A time literal in a run-time operation keeps the integral context: `a8 + b8 + 0ns` (a8 = b8 = 8'hff) 510, iverilog 13.0 = sv2v 254 (IEEE 1800-2017 §5.8, ieee1800-2017.txt:3126–3127: a time literal is `realtime`; §11.8.2,:12689–12691: the non-real operand is self-determined)
* PRE 01cac4b3 (Q-WITHREAL r2 lens-diff N3, TL_add2)
* 2 oracles
* status: OPEN (§5.2 Q-TIMELITCONST, or row 74 if its census shows the run-time kind there)

#### `inline-formal-width` — an inline body's written formal gets no width context · **OPEN**
* An inline body's written formal gets no width context
* a body `real` local is E3010
* 2 oracles
* OPEN

#### `signed-xz-queue-formal` — a signed x/z queue element bound to a formal zero-extends · **OPEN**
* A signed x/z queue element bound to a formal zero-extends
* 2 oracles
* OPEN

#### `inexact-placeholder-width` — a hierarchical placeholder with an inexact width keeps the old lowering route · **BLOCKED**
* An inexact placeholder width keeps the PRE route (`expr_size_hier.rs` `env_fold`)
* status: BLOCKED (exact declared-width fold for hierarchical placeholders)

#### `hier-real-call-inline` — a real-returning hierarchical call stays raw bits inline · **OPEN**
* A real-returning hierarchical call stays raw bits inline (`u.hr(…)`)
* 2 oracles
* OPEN

#### `hier-md-select-inline` — a multi-dim hierarchical select is unrecorded inline · **OPEN**
* A multi-dim hierarchical select is unrecorded inline (`u.m2[0][1]`)
* 2 oracles
* OPEN

#### `declined-decl-walk` — a declined declaration walk keeps the leaf width · **OPEN**
* A declined declaration walk keeps the leaf width (negative LSB, generate / upward instance, `u.P`)
* 2 oracles
* OPEN
* witness (2026-12-13, agy's batch 8 differential review F-6; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): an instance array, d063_inst_array_hier_ref (`elem63 u_arr [0:3] ();` with `logic signed [4:0] s5 = -5'sd3`; `logic [7:0] tbl [-4:3]`; `tbl[u_arr[1].s5]`): PRE `D063 xx 1 5.50` with E4002, iverilog 13.0 = verilator 5.054 `D063 21 1 5.50`; the same review re-sighted d060 and d062

#### `local-stream-justify` — a local stream into a wider target right-justifies · **OPEN**
* A local stream into a wider target right-justifies (§11.4.14.3 left)
* a hierarchical one is E3009
* verilator + hand-IEEE
* OPEN

#### `nested-inline-subst` — a nested inline callee sees the outer formal's `subst` · **OPEN**
* A nested inline callee sees the outer formal's `subst` (`param_sel_range`)
* use the callee's `frame_base`
* 2 oracles
* witness (batch 10's S5b plan, filing F1; the entry's one named site is `param_sel_range`, these reach three other places): e56, `int x = 9;` in `t`, `task g(input int q, output int o); o = x + q; endtask`, `task k(input int x, output int y); g(x, y); endtask`, `k(3, r)`: main (`132563c1`) = pre (`9fdcdba7`) `e56 r=6`; iverilog 13.0 = verilator 5.054 `e56 r=12` (the callee reads the module's `x`; the bare read, `bare_ident_route`)
* witness: e57, `int y = 9;` and `task g(input int q); y = q; endtask`, `task k(input int x, output int y); y = 1; g(x); endtask`, `k(3, r)`: main (`132563c1`) = pre (`9fdcdba7`) `e57 r=3 y=9`; iverilog = verilator `e57 r=1 y=3` (the callee's write lands in the caller's output formal; `lvalue.rs:207`)
* witness: e58, `task g(input int q, output int o); int x; x = 40 + q; o = x; endtask` called from `task k(input int x, output int y)` with `k(3, r)`: main (`132563c1`) = pre (`9fdcdba7`) `e58 r=3`; iverilog = verilator `e58 r=43` (the callee's own local, §23.9, loses to the caller's formal)
* witness: q3_pkg_inline, `package p; localparam int x = 10; function int g(input int dummy); return x + dummy; endfunction endpackage`, `task f(input int x, output int o); o = p::g(0); endtask` with `int v = 99;` and `f(v, r)`: main (`132563c1`) = pre (`9fdcdba7`) `r=99`; iverilog = verilator `r=10` (a package function's free name answered by the caller's argument; S5b's row R22)
* note (batch 10): the undeclared-name face of the same class is `inline-callee-undeclared-name` (§K7)
* OPEN

#### `inline-sysfn-context-width` — a `$bits` term in a 64-bit function body loses the context width · **OPEN**
* symptom: in a function body inlined at its call, a `$bits` leaf (a system call with no runtime id) turns the 64-bit context off, so `g * x` folds at 32 bits (`elaborate/src/inline_body_ctx.rs:154` `None => true`)
* witness: k1r_lit64 `function [63:0] fb(input [31:0] x); fb = g * x + $bits(x); endfunction` beside `fc`, the same with `$countones(x)`, `g = 32'hFFFFFFFF`, `$display("K1lit64 bits=%h cnt=%h", fb(32'hFFFFFFFF), fc(32'hFFFFFFFF));`: PRE 56c997be `K1lit64 bits=0000000000000021 cnt=fffffffe00000021` rc 0
* oracles: iverilog and verilator `K1lit64 bits=fffffffe00000021 cnt=fffffffe00000021`
* note: found by SYS-1a's build, kept byte-equal there (structure only); `$countones` maps to an id and keeps the context
* status: OPEN

#### `inline-real-slot` — an inlined function's real formal, local or return holds an integral value · **OPEN**
* cause: per batch 8's differential review agy F-3, the inline binder keeps a slot that is not a bit vector as its operand (`elaborate/src/inline_bind.rs:69-71`) and the fold's slot routing (`inline_fold.rs:97`, `:111`) does not carry realness
* witness: d023_user_static_realfn (`function real f_half(input int k); real loc; loc = k; f_half = loc / 2;`, `function real f_pass(input real x); f_pass = x / 2;`, `r1 = f_half(5); r2 = f_pass(5);`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`): PRE = POST `D023 2.0000 2.0000 2`
* oracles: iverilog 13.0 = verilator 5.054 `D023 2.5000 2.5000 3`; 2 oracles
* note: Q-SHAPE's plan 3 measured the same family (2026-12-12; each cell a pinned cell of Q-SHAPE's home lane, PRE = POST at batch 8's boundary): c1_inline_real_ret PRE `A x1=1.000000 x2=1.500000 x3=3.000000 x4=0.000000 x5=1.000000 x6=1.000000 x7=1.500000`, iverilog = verilator `A x1=1.500000 x2=1.500000 x3=3.500000 x4=-0.250000 x5=1.500000 x6=1.500000 x7=1.500000`; c6 `A y1=1.000000 y2=1.500000 y3=1.000000 y4=1.500000` (oracles 1.5 each); p02_inline_real_local `a=-1.000000 b=-1.000000 c=-1.000000 d=15.000000 e=1.000000` (oracles `a=15 b=1 c=15 d=15 e=1`); p03_inline_real_value `r1=1.000000 r2=1.500000 r3=1.000000 r4=1.500000 v1=2 v2=4` (oracles `r*=1.5 v1=4 v2=4`); its cure row is c-INLINESLOT (filed by the owner, 2026-12-12; about 10 h), outside §5.2 Q-SHAPE
* status: OPEN

#### `sformatf-ternary-arm-return-blank` — a `$sformatf` in a ternary arm of a function's return renders blank · **OPEN**
* cause: the `$sformatf` hoist (`elaborate/src/hoist/sformatf.rs`) declines a ternary arm; its module doc says a declined position keeps the honest loud (c42, the same arm in an `initial` block, is loud), but in a function's return expression the arm renders blank with no diagnostic; the exact site is not attributed
* witness: c10_recursion_func (`return (n == 0) ? "0" : {f(n - 1), $sformatf(",%0d", n)};`) and i2 (`return (n == 0) ? "0" : {"a", $sformatf(",%0d", n)};`, f(4)); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `C10 0            ` (c10); `I2 [a   ]` (i2)
* oracles: verilator 5.054 `C10 0,1,2,3,4`, `I2 [a,4]`; iverilog 13.0 crashes on c10 (`Assertion failed: (ivl_expr_value(expr) == IVL_VT_BOOL || ...), function draw_eval_vec4`); 1 oracle
* note: batch 9's differential review, round 2 (F-L2-1); controls PRE = POST = verilator: i4 (i2 without the ternary) `I4 [a,4]`, i1 / i3 (the recursion with no `$sformatf`) `[0,,,,]`; possibly the root of `sformatf-dyn-pattern-call-arg` (not shown)
* status: OPEN

#### `sformatf-nested-concat-literal-lost` — a concatenation nested around a `$sformatf` part loses a middle literal · **OPEN**
* cause: not attributed (candidate: the hoist's expression-list walk through the `K::Concat` arm in `elaborate/src/hoist/sformatf.rs`, UNVERIFIED)
* witness: n_b (`s = {"a", {"b", {"c", $sformatf("%0d", i0)}}, "d"};`) and h35_string_concat_deep; PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `N ac7d` (n_b); `H35 a012d3` (h35)
* oracles: iverilog 13.0 `N abc7d`; verilator 5.054 = iverilog 13.0 `H35 abc012d3`
* note: batch 9's fix-round premise judge (N1); controls without the nested `$sformatf` match iverilog: n_a `abcxd`, n_c (one level) `abc7`, n_d `abcd`
* status: OPEN

#### `sformatf-dyn-pattern-call-arg` — a call given a dynamic-array pattern and a `$sformatf` string sums to 0 · **OPEN**
* cause: not attributed
* witness: c28_dyn_pattern_and_sformatf_call (`sum_tag('{10, 20, 30}, {"sum:", $sformatf("%0d", 3)})`); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `C28 sum:3=0`
* oracles: verilator 5.054 `C28 sum:3=60`; iverilog 13.0 rc 1 (a code-generation error); 1 oracle
* note: batch 9's agy differential review, round 2 (F-AGY2-N1)
* status: OPEN

#### `inline-dyn-formal-local-select` — a function with a dynamic-array formal is reduced to an expression and a select of its local reads one bit of the substituted value · **OPEN**
* symptom: in a function with a dynamic-array formal (`input int a[]`), a local that is filled by an unpacked concatenation or has two packed dimensions is substituted as a value, and a select of it (`x[1]`) is the bit select of that value
* witness: d4, `module top; int m[]; int z; function automatic int f(input int a[]); int x [1:0]; x = {a[1], a[0]}; return x[1]*100 + x[0]; endfunction initial begin m = new[2]; m[0] = 3; m[1] = 8; z = f(m); $display("r %0d", z); end endmodule`: main = g1a `r 101`; verilator 5.054 `r 803`; iverilog 13.0 `r 0`
* witness: dyn_pk, `function automatic int f(input int a[]); logic [3:0][7:0] x; x = {8'd1, 8'd2, 8'd3, 8'd4}; return x[2] + a[0]; endfunction` (`a[0] = 3`): main = g1a `r 4`; iverilog = verilator `r 5`; dyn_wire (the same `int x [1:0]` body, `always_comb y = f(m)`) `r 101` for `r 803`; dyn_asc (`int x [0:1]; x = {a[0], a[1]}; return x[0]*100 + x[1];`) `r 0` for verilator `r 308` (iverilog `r 0`); dyn_elem (the `int x [1:0]` body, `return x[0];`) `r 1` for verilator `r 3` (iverilog `r 0`); the same body with `int` scalar formals (a_int_ca) is right
* IEEE 1800-2017 §7.6 (ieee1800-2017.txt:6519): "Correspondence between elements is determined by the left-to-right order of elements in each array"; §10.10 (:11052-11059) for the concatenation; §11.5.1 for the select
* cause: not traced; the lane is the reduction of a function body to one expression (`inline_fn.rs` `reduce_function_body`, the entry `inline-fn-callsite-bind`'s), where a select of a substituted local passes neither `lower_target` nor `lower_lvalue`
* note: of the seven programs main re-ran (bit and part selects of a packed vector, struct fields and a string) only a local with two packed dimensions and an unpacked `int x[1:0]` filled by a concatenation read wrong; the others are right or refused (E3009), so the shape is narrow; found by the premise judge of Q-PTAIL's third round (22 programs under its `q3/inl`), older than the batch
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's Q-PTAIL premise judge, round 3 (F3)
* status: OPEN

### Real

#### `real-const-fn-body` — a real-returning constant function folds at no consumer · **LOUD**
* A real-returning constant function body is E3009 (iverilog 0.0), and the call folds at no consumer: under `function automatic real fr; return 1.5; endfunction`, `localparam int` `fr * 2`, `(fr > 1) + 1` and `$bits(fr)` are E3009 "`fr(…)` has no constant-fold arm" on PRE 719e37d2, iverilog 13.0 3 / 2 / 1, sv2v → iverilog 3 / 2 / an error, verilator 5.052 3 / 2 / 64 (row 48 review r4 R4-F11 k_rfn1–k_rfn3; §5.2 Q-REALSPLIT's exit candidates)
* witness (batch 4 lens-diff, a candidate join: a `real` local in an `int`-returning function): f24_real_local `real r; r = a * 1.75; return $rtoi(r);`, `f(3)`: PRE = POST rc 1 ``parameter `P` value is not a constant: `f(…)` has no constant-fold arm [in top]``; iverilog, sv2v → iverilog and verilator `A P=5`
* status: LOUD (§3)

#### `signed-real-fn-body` — `$signed` over a real in a function body is accepted · **OPEN**
* `$signed(<real>)` in a function body is accepted
* 2 oracles
* OPEN

#### `real-unsigned-accepted` — `real unsigned r;` is accepted · **OPEN**
* `real unsigned r;` is accepted
* 2 oracles
* OPEN

#### `realtobits-width` — `$realtobits` / `$bitstoreal` accept a non-64-bit argument · **OPEN**
* `$realtobits` / `$bitstoreal` accept a non-64-bit argument
* iverilog
* OPEN

#### `real-call-override` — an untyped real parameter given an integral call override stays real · **BLOCKED**
* An untyped `R = 2.5` given an integral call override stays real
* status: BLOCKED (declaring-scope fold, §4.5.558)

#### `real-param-int-view` — a real parameter's integer view answers in the integer domain · **OPEN**
* A real parameter's integer view answers `R/4 > 1` in the integer domain (`params` before `real_param_val`; an exact-integer `localparam real N = 2` is bound in both, `instance.rs:718`, `generate.rs:756`: x.exact_real_lpval `localparam int Q = (N / 4 > 0) ? 2: 0` gives `Q=0`, all three oracles `Q=2`)
* 2 oracles
* OPEN

#### `imported-real-twin` — a package real imported by name reads its i64 twin · **OPEN**
* A package real imported by name reads its i64 twin (`apply_import_consts`), in a constant function body too (`import p::*;` over `parameter real PX = 4`, `return PX / 8 * 16;` binds 0, iverilog, sv2v → iverilog and verilator 8: row 48 review r4 k_impfn)
* §5.2 Q-REALTWIN, parked behind row 74
* 2 oracles
* OPEN

#### `exact-real-divides` — an exact-integer real parameter divides as an integer · **OPEN**
* An exact-integer real parameter divides as an integer (`int'(R / 2)`)
* witness (rows 68 + 23 premise judge 1, local run log): `localparam real R = 5;` `localparam int I = R / 2;` and a struct member `[I:0]`: PRE 4d1d84bb rc 0 `A b=3 I=2`
  * oracles: iverilog and verilator `A b=4 I=3`
* 2 oracles
* OPEN

#### `real-dyn-elem-fill` — a fill into a `real` dynamic-array element is sized at 64 bits · **OPEN**
* symptom: an unbased unsized fill assigned to an element of a `real` dynamic array, local or by a hierarchical name (`real d[]; d[0] = '1;`, `u.dr[0] = '1 + 4'h0;`), is sized at the element's 64-bit storage and read as a real bit pattern, so it prints -1.0, where IEEE 1800-2017 §5.7.1 (l.3017-3019) and §6.12.2 (l.4398-4399) give the converted integral value (1.0, and 15.0 beside a 4-bit operand); silent, rc 0; PRE == POST on 86fa310d and Q-LOSSYSPELL fix H's tip
* witness: bc1c, `d[0] = '1; d[1] = '1 + 4'h0; u.dr[0] = '1; u.dr[1] = '1 + 4'h0;`: vita `rc=0: d0=-1.0 d1=-1.0 udr0=-1.0 udr1=-1.0` (main's re-measure on PRE: `r=1.000000 r4=15.000000 d0=-1.000000 d1=-1.000000 udr0=-1.000000 udr1=-1.000000 a0=18446744073709551616.000000 a1=18446744073709551616.000000`, a plain `real` right); iverilog `rc=0: d0=1.000000 d1=15.000000 udr0=1.000000 udr1=15.000000`
* cause (the report's): `fill_context` and `verify_use_recs` (`edge_gate.rs`) classify a `real` piece by `NetKind::Real` and do not read the sidecar `real_elem_dyn_nets`, which `lvalue_targets_real` (`sim-engine/src/width.rs`) reads; the same piece in a concatenation target is §5.2 Q-CAREALCAT's face; the one predicate is §5.2 Q-FILLCTX's
* status: OPEN

#### `real-pattern-port-fill` — a fill in a `real` array pattern, port or formal is sized at 64 bits · **OPEN**
* symptom: an unbased unsized fill in an assignment pattern of a `real` unpacked array (`real a[0:1]; a = '{'1, '1 + 4'h0};`), connected to an `input real` port or passed to an `input real` function formal, is sized at the 64-bit storage width, so it reads 18446744073709551616.0, 1.84467e19 or -1.0, where IEEE 1800-2017 §5.7.1 (l.3017-3019), §6.12.2 (l.4398-4399) and §10.9.1 give 1.0 (15.0 beside a 4-bit operand); silent, rc 0
* witness: bc1c, the pattern: vita PRE == fix H's tip `rc=0: a0=18446744073709551616.0 a1=18446744073709551616.0`; iverilog `rc=0: a0=1.000000 a1=15.000000`
* witness: r2d_pack4b, the port and the formal: vita on fix H's tip `rc=0: PORT rp1=1.84467e19 rp2=1.84467e19 FUNC r1=-1.000000 r2=-1.000000` (PRE not run separately, the same code); iverilog `rc=0: PORT rp1=1.000000 rp2=15.000000 FUNC r1=1.000000 r2=15.000000 r3=1.000000 r4=15.000000`
* cause (the report's): `arrays/pattern.rs` takes `elem_width` from the element net's width (64 for a real), `ports.rs` takes `pw = n.width`, `frames_call/emit.rs` takes `fw = 64`; none goes through the fill funnel; doors of §5.2 Q-FILLCTX
* status: OPEN

#### `hier-real-call-cast` — a sized cast of a real-returning hierarchical call converts the real's bits · **OPEN**
* cause: per batch 8's differential review agy F-5, the cast record's realness (`elaborate/src/value_shape.rs:175-177` `pre_cast_operand_is_real`: the lowered node's realness or a call the AST names real) misses a real-returning hierarchical call
* witness: c05m_hier_real_fn_cast (`module sub; function real f(input int x); return x / 2.5; endfunction`, instance `u`, `i = 4`; M1 `int'(u.f(i))`, M5 `longint'(u.f(i))`, M6 `byte'(u.f(9))`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`): PRE = POST `M1 -1717986918`, `M5 4609884578576439706`, `M6 -51`; the same cell's `int'(u.f(i) + 0.0)`, `$rtoi(u.f(i))`, `j = u.f(i)` and the local twin `int'(f2(i))` read `2`, `1`, `2`, `2`, as the oracles do
* oracles: iverilog 13.0 = verilator 5.054 `M1 2`, `M5 2`, `M6 4`; 2 oracles
* IEEE 1800-2017 §6.12.2: a real converted to an integral type is rounded
* note: batch 8's boundary differential reviews, lens-diff F-D1 (c05m) and agy F-5 (d059_fwd_hier_func_call, `int'(u_late.fn_r())` of a forward `automatic real` hierarchical function: PRE = POST `0`, iverilog = verilator `4`; the same cell's index `arr[u_late.fn_s5()]` reads `xx` with E4002 where both read `32`, K3 Q-IDXVALUE / §2 declined-decl-walk); §2 hier-real-call-inline is the inline face
* status: OPEN

### Ranges / bounds / selects

#### `gen-case-label-unfoldable` — an unfoldable generate-case item label is skipped silently · **OPEN**
* An unfoldable generate-case item label is skipped silently (`elaborate/src/generate.rs`): `case ($bits(x[1]))` over a block's `logic [3:0][7:0] x` takes `default` (`R other`, all three `R eight`)
* OPEN

#### `size-dim-arg` — `$size` with a dimension argument answers the element width · **OPEN**
* `$size(da, 1)` answers the element width (§4.5.500 takes one argument only)
* verilator
* OPEN

#### `scalar-shadows-const-array` — a scalar shadowing a const array is skipped · **OPEN**
* A scalar shadowing a const array is skipped (`const_array_vals_of_base`)
* verilator
* OPEN

#### `wide-param-select-position` — a bare >64-bit non-zero-LSB parameter select reads positionally · **BLOCKED**
* A bare >64-bit non-zero-LSB parameter select reads positionally (`P[79:72]`): a part-select width, an indexed width, a replication count or a `repeat` count over one is E3009 since §4.5.601
* a value read (`r = P[15:8]` over `[79:8] P = {8'd5, 56'd0, 8'd3}`, `r=0`; row 48: silent at 13 of 22 consumers, §5.2 row 51), a localparam (`L = P[15:8]`, `0`) and a generate condition (`P[15:8] == 3`, false) still read by position (iverilog, sv2v, verilator `3`, `3`, true)
* status: BLOCKED (declaring-scope fold, §4.5.560)

#### `V1b` — select widths and counts the constant domain declines are refused · **OPEN**
* a part-select width, indexed width or replication count whose bound the constant domain declines and whose lowered tree holds more than constants, `+`, `-` and `$clog2` is E3009 (§4.5.601): arithmetic over a select of a >64-bit parameter (VeeR EL2's `f[pt.HI-1:0]`, `{(WP[7:0]+1){1'b1}}`), a select of a package constant in a package function (`x[Q16[7:0]+1:0]`), `*` over a late name (`f[gb.L*2-1:0]`, `f[$bits(u.X)*1 - 1: 0]`), a cast or a concatenation, and the same shapes in uncalled or dead code (§4.5.601 review: diff d02–d93, g01–g16, k01–k08; sound b1, b2, b6; verilator and sv2v fold them)
* the lowered tree is bound by the lowering's own resolver, so the fix widens `sim_ir::selfwidth::edge_value`'s allow-list (each arm proven by its run-time differential test, `edge_value_differential.rs`), not the declaring-scope fold
* re-entry: measure that the lowered leaves are the declaring scope's where §2 🆕 AD/AF/AG bind routine text at the caller, and keep the non-zero-LSB parameter refusal
* 2–3 oracles
* status: OPEN (corpus witness: EL2, row-9 V1; §5.2 row 51)

#### `late-sibling-operand-width` — an operand sized from a late-folding sibling takes 32 bits · **OPEN**
* An operand sized from a sibling whose width folds only after elaboration takes 32 bits outside the fill rule §4.5.601 added (a fill beside such a sibling is spelled `~1'b0` for the run to size: o01–o12, g01–g07, x04, x06, x07 now right): a static function's copy-in and its body's assignments (`inline_bind.rs:173` `bind_formal_actual`, `expr_ctx.rs:507` `resize_inline_assign`, `inline_body_ctx.rs:279` `lower_leaf_in_ctx`; c04 `dup2(f[gb.L-1:0])` `000003ff`, c04c, x09 `xxxxXfff`; verilator and sv2v `0000001f`, `0000007f`), a wildcard compare (`wildcard_eq.rs:28` `unwrap_or(32)`, `:201`), `expr_size_ctx.rs:608`, a hoisted case selector (`stmt_flow.rs:539`) (§4.5.601 step-0 census of lowering-time reads of an undecided width)
* fix: each reader records the width it assumed for §4.5.601's decision pass, or takes the F2 spelling
* oracles: 2 oracles
* status: OPEN

#### `cast-late-width` — a cast over an operand whose width folds late takes 32 bits · **OPEN**
* A size or typed cast over an operand whose width folds only after elaboration takes 32 bits for it (`expr_cast.rs:387` `lower_size_cast`, `:493` the typed cast, `ir_bits_of(e).unwrap_or(32)`) and selects the low bits of a narrower value: k13 `r16 = 16'(f[0 +: gb.L])` (`f = 32'hffff_ff7f`, `L = 7`) `xxXf`, k03 `16'(f[gb.L-1:0])`, k14 `16'({(gb.L){1'b1}})`, k12 `16'(f[u.W-1:0])`, k21 `h16_t'(f[gb.L-1:0])` `xxXf`, k16 `16'(f[gb.L-1:0]) + 16'd1` `xxxx`, k01 `16'(signed'(f[gb.L-1:0]))` `xxXf`
* verilator and sv2v `007f`, `007f`, `007f`, `007f`, `007f`, `0080`, `ffff` (§4.5.601 round-3 soundness review, cells sound/r3/k)
* same root class as the row above and the WALL row's `2'(u1.mem[0] % 4)`: fix: record the width the cast assumed for §4.5.601's decision pass, or cast at the decided width
* 2 oracles
* OPEN

#### `nested-zero-replication` — a zero-count replication nested in a concatenation operand runs · **OPEN**
* A zero-count replication nested inside a concatenation that is itself a concatenation operand (`{8'hA5, {{(Z){1'b1}}}}`, `Z = 0`) runs at exit 0 (`r=0000014a`; `{{(Z){1'b1}}, {(Z){1'b0}}}` `r=00000000`) where iverilog refuses ("Concatenation/replication may not have zero width in this context") and verilator errors (`ZEROREPL`; sv2v reads `a5`): the zero-count rule (IEEE §11.4.12.1, `expr_main.rs`) admits a zero count whose parent is a concatenation without asking whether that concatenation is itself empty
* pre-existing (PRE = R2 = R3, §4.5.601 round-3 differential review)
* oracles: 2 oracles
* status: OPEN (filed as §5.2 Q-ZEROREPL with the run-time arm's other zero shapes)

#### `negative-signed-count` — a negative two-bit signed replication count reads unsigned · **OPEN**
* A negative signed replication count of two bits is read unsigned in a constant: `localparam logic [15:0] L = { 4'hA, {2'sb11{4'hF}}, 8'h5C };` is `ff5c` at exit 0, where iverilog 13.0 and sv2v refuse ("Concatenation repeat may not be negative (-1).") and verilator 5.052 reports "Replication value of < 0 or X/Z not legal"
* IEEE 1800-2017 §11.4.12.1
* silent
* pre-existing (row 40 plan b_negnarrow, local run log)
* OPEN

#### `unsized-concat-operand` — an unsized constant concatenation operand is accepted · **OPEN**
* An unsized constant operand of a concatenation is accepted: `localparam logic [47:0] L = { 4'hA, 1 };` is `000a00000001`, = sv2v and verilator 5.052, where iverilog 13.0 refuses ("Concatenation operand \"'sd1\" has indefinite width."), IEEE 1800-2017 §11.4.12 (ieee1800-2017.txt:11976) makes it illegal
* leniency, recorded (row 40 plan b_unsz_ctl; the string twin is §3 string-concat-unsized)
* OPEN
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): b02 `b = {1, 2'b01}` rc 0 `00000101`; iverilog 13.0 `t.sv:4: error: Concatenation operand "'sd1" has indefinite width.`; verilator 5.054 `%Warning-WIDTHCONCAT` and `00000101`

#### `fill-in-replication` — a fill in a constant replication's value list declines the concat · **OPEN**
* A fill in a constant replication's value list declines the concatenation: `localparam int I = 3; localparam logic [15:0] L = { 4'hA, {(4-I){'1}}, 8'h5C };` is E3009 "the concatenation `{…}` has no constant-fold arm", iverilog 13.0 = sv2v = verilator 5.052 `A v=155c` (b_fill_n; b_fill_z the zero-count twin, `0a5c`)
* loud (row 40 plan, local run log)
* OPEN

#### `bits-hier-placeholder` — `$bits` of a hierarchical name reads a 32 placeholder before patching · **OPEN**
* `$bits(u.X)` lowers to a `Const 32` placeholder until `resolve_deferred_hier_bits` patches it (`expr_special.rs:532`), and a reader of its VALUE before then takes 32: a `case` label (x05 `r=2`), `$bits({($bits(u.X)){1'b1}})` (x24 `r=20`) (verilator and iverilog `1`, `7`)
* index sealing also reads it as 32 (k04_bx `r = mem[$signed(f[$bits(u.X)-2:0]) + 7'sd5]` `r=000000xx`; verilator and iverilog `r=00000004`; the generate-block twin is right)
* §4.5.601 treats it as undecided only for widths and counts
* fix: a placeholder with a recorded `int` shape and no value (`Signal{POISON_NET}` + `hier_placeholder_shape`), after censusing its value readers
* 2 oracles
* face 2 (2026-11-17, Q-MDRVMIX's park; local run log part 1, premise judge 1 K5): a select index that `norm_sub_k` / `norm_k_sub` (`packed.rs`) fold for a declared range whose low bound is not 0 or which ascends reads the provisional 32 and folds it into a fresh constant `resolve_deferred_hier_bits` never patches, so the store writes, or the read reads, the wrong bit: PRE == POST, rc 0, silent; the forms: a continuous, a nonblocking and an output-port-connection target, an rvalue, a hierarchical net's and a hierarchical parameter's select, and an index the fold puts out of range (the store dropped, the read x); each confirmed by iverilog 13.0 and verilator 5.054
  * f02_idxpart_lsb_value, `logic [64:1] y; assign y[$bits(u.w) +: 2] = 2'b11;` (`u.w` is `logic [3:0]`): vita `y=xxxxxxxXXxxxxxxx`; iverilog `y=zzzzzzzzzzzzzzZZ`; verilator `y=0000000000000018`
  * f03_rsel_lsb, a `logic [40:1]` read at `[$bits(u.w)]`: vita `r=0`; iverilog `r=1`; verilator `r=1`
  * f04_rsel_asc, the same read of a `logic [0:39]`: vita `r=0`; iverilog `r=1`; verilator `r=1`
  * f06_hiersel_net_lsb, `u.v[$bits(u.w)]` of the child's `logic [40:1] v` with `v[4] = 1'b1`: vita `r=0`; iverilog `r=1`; verilator `r=1`
  * f07_hiersel_param_lsb, `u.K[$bits(u.w)]` of the child's `parameter logic [40:1] K = 40'h8`: vita `r=0`; iverilog `r=1`; verilator `r=1`
  * f11_rsel_lsb_part, an indexed part-select read of a `logic [40:1]` at `$bits(u.w)`: vita `r=00`; iverilog `r=11`; verilator `r=11`
  * f16_port_slice_lsb, `leaf l(.o(y[$bits(u.w)]));` on a `logic [40:1] y`: vita `y4=x y32=1`; iverilog `y4=1 y32=z`; verilator `y4=1 y32=0`
  * f17_nba_lsb, `always_ff @(posedge clk) y[$bits(u.w)] <= 1'b1;` on a `logic [40:1] y`: vita `y4=x y32=1`; iverilog `y4=1 y32=x`; verilator `y4=1 y32=0`
  * k5d_oor_lval_lsb1, `logic [8:1] y; assign y[$bits(u.w)] = 1'b1;` (the fold puts the index out of range): vita `y=xxxxxxxx`; iverilog `y=zzzz1zzz`; verilator `y=00001000`
  * k5e_oor_rval_lsb1, `logic [8:1] y` set to `8'b0000_1000`, `$display("r=%b", y[$bits(u.w)])`: vita `r=x`; iverilog `r=1`; verilator `r=1`
  * w02_norm_lsb1_value, `logic [40:1] y; assign y[$bits(u.w)] = 1'b1;`: vita `y=xxxxxxxx1xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx` (bit 32 written); iverilog `y=zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz1zzz`; verilator `y=0000000000000000000000000000000000001000` (bit 4)
  * w12_slice_bound, `logic [3:0] m [0:63]; m[$bits(u.w) +: 2] = '{4'ha, 4'hb};`: vita `m4=0 m5=0 m32=a m33=b`; verilator `m4=a m5=b m32=0 m33=0`; iverilog refuses (`t.sv:7: error: Array cannot be indexed by a range.`)
  * right today (the fold is not taken): a descending range with low bound 0 (f09_desc0_control; k5f_oor_lval_lsb0 `logic [7:0] y`: vita `y=xxx1xxxx`, iverilog `y=zzz1zzzz`, verilator `y=00010000`) and a 2-dimensional rvalue (f10_rsel_md: vita, iverilog and verilator `r=11`)
* face 1 (the same root, a reader of the write view): Q-WREXT's geometry constant and a kernel extent can be stale on such a design (Q-WREXT.md, the boundary findings; local run log w01 w03 w06 w07 w08, local run log a1-a5); no output reads the view on main, and §5.2 Q-WEXTPOS stands the view down on a provisional constant
* fix (2026-11-17): the root row is §5.2 Q-HIERBITS: `$bits` of a hierarchical name lowers as the Signal placeholder with a leaf shape a hierarchical parameter already takes (`u.P`), so no lowering-time fold reads a provisional value; it is the fix line above, made a row (premise judge 1 line 9: no new §2 entry, this one amended)
* OPEN

#### `param-select-member-width` — a parameter select as a struct member or class property width is refused · **OPEN**
* A parameter select as a struct member (E2002) or class property (E3009) width
* corpus witness row-9 V3: a package typedef member `[pt.W-1:0]` over a member of a 2294-bit struct-typed parameter (EL2 `el2_lockstep_pkg.sv:47`; verilator and sv2v `bits=8`, iverilog a syntax error; a plain `parameter int W` works)
* 2 oracles
* status: OPEN (§5.2 row 52)

#### `ascending-wide-hier-select` — a hierarchical select of an ascending >64-bit parameter reads by position · **OPEN**
* `u.A[12:19]` of an ascending >64-bit parameter reads positionally (`build_hier_param_select`)
* 2 oracles
* OPEN

#### `overridable-type-param-range` — an overridable 1-D type parameter registers a stand-in range · **BLOCKED**
* An overridable 1-D `parameter type T = logic [8:1]` registers `[T$w-1:0]` (§4.5.514's carrier)
* witness: `module m #(parameter type T = logic [8:1]);` `T x;` `x = 8'b0000_0010;` printing `x[1]`, `x[2]`, `$right(x)`, `$left(x)`: PRE 4d1d84bb rc 0 `A x1=1 x2=0 r=0 l=7`
  * oracles: iverilog and verilator `A x1=0 x2=1 r=1 l=8`
* witness (j3_tp_lsb1_ovr): the default `logic [7:0]` overridden as `#(.T(logic [8:1]))`: PRE rc 0 `A x1=1 x2=0 r=0 l=7`, iverilog and verilator `A x1=0 x2=1 r=1 l=8`
* witness: `module c #(parameter int W = 4, parameter type T = logic [W+3:W]);` `T x;` `x = '0; x[W+2] = 1'b1;`: PRE rc 0 `V b=4 lo=0 hi=3 x=0000`
  * oracles: iverilog and verilator `V b=4 lo=4 hi=7 x=0100`
* note: its `localparam type` twin tps_hdr_lsb, a non-overridable type parameter, is §2 type-param-standin's
* 3 oracles
* note (Q-PKGBLKLEAK): the block leak used to hide it, so a module that has a type parameter keeps today's answer where a routine of it leaks (`type_parameter_local_run`, `_outside_run`, `_callee_run`)
* status: BLOCKED (§5.2 Q-TPCARRIER, parked 2026-10-29 behind Q-WITHREAL, Q-PARAM2STATE, Q-LETCAST and Q-2STINVSEL)

#### `result-range` — a function's result is numbered `[N:0]` whatever its declaration says · **OPEN**
* `function automatic logic [8:1] f(input int n); f = 0; f[n] = 1; endfunction` writes bit n of a net `[7:0]`: `frames_reserve.rs` gives the return variable `msb: ret_width - 1, lsb: 0`, and the constant interpreter keeps no range at all
* witness (Q-PKGBLKLEAK build): `f(5)` read into an `int`: vita 32, as a constant 32; `[0:7]` 32; iverilog and verilator 16, 16, 4
* the block leak used to hide it: a design that has both keeps today's answer (`cli/tests/block_local_leak.rs` `result_lowest_index_1_run`, `_const`, `result_ascending_run`, `result_of_a_callee_run`, `_const`)
* fix: the declared range in the return variable's net, and in the frame record of §5.2 Q-CONSTSELLSB
* 2 oracles
* status: OPEN

#### `static-formal-range` — a select of a static task's formal is read by position · **OPEN**
* `task t(output logic [8:1] y, output int o); y = 8'hB1; o = y[5]; endtask`, called with a `logic [7:0]` actual: the call is expanded in the caller and the formal is read by its width alone. An input is too: `task t(input int n, input logic [8:1] y, output int o); o = y[3:1]; endtask`
* witness: the output's `y[n]` for n = 7: vita `1 177`, iverilog and verilator `0 177`; the input's `y[3:1]` for `8'hB1`: vita 0, both 1; `input logic [0:7] y`, `y[5]`: vita 1, both 0. An automatic task is right, and a static function's input
* a design with a block leak beside it keeps today's answer (`output_of_a_static_task_run`, `input_of_a_static_task_run`, `input_of_a_static_task_ascending_run`)
* 2 oracles
* status: OPEN

#### `pkg-const-range` — a package routine numbers a select of its package's constant `[N:0]` · **OPEN**
* `package pk; localparam logic [8:1] C = 8'hB1; function automatic int f(input int n); return C[n]; endfunction endpackage`: `param_sel_range` finds no range for a constant of the package while its routine is lowered, at run time (as a constant the call is refused)
* witness: `C[1]` 0, both oracles 1; a part select `C[3:1]` the same; an enum-typed constant whose base is `[8:1]` too (verilator; iverilog numbers it as vita does)
* a design with a block leak beside it keeps today's answer (`package_constant_bit_run`, `_part_run`, `package_enum_constant_run`)
* fix: the window's constant carries its `DeclRange` (`pkg_body_scope.rs` `pkg_body_const_range`)
* 2 oracles
* status: OPEN

#### `type-param-standin` — a non-overridable type parameter keeps the stand-in range when unfolded · **BLOCKED**
* A non-overridable type parameter whose bound does not fold at parse keeps the `[T$w-1:0]` stand-in (`hdl-parser/src/pkg_type_param.rs` `type_param_literal_range` falls back): `module t #(parameter int N = 8); localparam type L = logic [0:N-1]; localparam L VL = 8'h1D;` reads VL[0..7] `10111000` where iverilog = sv2v = verilator `00011101` (the twin `logic [0:N-1]` right)
* a body `parameter type` under a header the same
* witness `): PRE 4d1d84bb rc 0 `A v0=1 v7=0 v=00011101`
  * oracles: iverilog and verilator `A v0=0 v7=1 v=00011101`; the twin `localparam logic [0:N-1] VL = 8'h1D;` (j3_ltp_twin) `A v0=0 v7=1 v=00011101` on all three
* witness: `module top #(parameter int W = 4);` `localparam type T = logic [W+3:W];` `T x;` `x = '0; x[W+2] = 1'b1;`: PRE rc 0 `V b=4 lo=0 hi=3 x=0000`
  * oracles: iverilog and verilator `V b=4 lo=4 hi=7 x=0100`; the typedef twin `typedef logic [W+3:W] T;` (tps_hdr_lsb_td) `V b=4 lo=4 hi=7 x=0100` on all three
* 3 oracles
* status: BLOCKED (§5.2 Q-TPCARRIER)

#### `self-ref-return-range` — a function whose return range calls itself overflows the stack · **OPEN**
* `function [f:0] f;` overflows the stack (`const_fn_ret_wsign`: `depth + 1`)
* witness: r_msb_self `module top; function automatic logic [h(1):0] h(input int a); h = a; endfunction localparam int K = h(5); initial begin #1 $display("A k=%0d", K); $finish; end endmodule`: PRE d59629fa `thread 'vita-main' has overflowed its stack` `fatal runtime error: stack overflow`, signal 6
* witness: r_lsb_self_ok the same with `logic [7: h(1)] h`: the same two lines
* witness: e2_decl_only the declaration alone, `h` never called (`initial begin #1 $display("A done"); $finish; end`): the same two lines
* witness: a `$unit` routine (u_msb_self, u_lsb_self_ok) and the gated site (g_rec_ok) the same, a package routine stays loud (pk_*, `decl_win`)
* cause: `const_fn_ret_wsign` (`elaborate/src/inline_fn.rs:128`) re-derives the return range on every constant call of the routine and the router starts each bound at depth 0, so the depth cap never trips; `decl_win` guards package routines only (`elaborate/src/decl_scope.rs:142`)
* note: a crash where a loud refusal belongs: PRE refuses at once when the bound also reads a net (r_lsb_self_net, `int v;` and `[v: h(1)] h`: exit 1, `t.sv:6:22: E3009 parameter `K` value is not a constant: `h(…)` has no constant-fold arm [in top]` and `t.sv:3:29: E3009 a reference to net/variable `v` is not allowed in a constant range bound [in top]`, local run log), the same short-circuit Q-VALRULES fix (d) keeps (§4.5.636)
* fix: a depth guard on that path, a loud refusal in place of the overflow
* OPEN

#### `gen-wide-localparam-select` — a >64-bit generate-scope localparam is invisible to `param_sel_range` · **OPEN**
* A >64-bit generate-scope localparam is invisible to `param_sel_range`
* 2 oracles
* OPEN

#### `md-param-hier-element` — a multi-dimensional packed parameter read hierarchically answers a bit · **OPEN**
* A multi-dimensional packed parameter read hierarchically by element answers the flat bit (`u.P[1]` of `localparam logic [1:0][3:0] P = 8'hA5`: `p1=0 p0=1`, verilator `p1=a p0=5`; the md variable twin `u.V[1]` right; sv2v `0 1 0`; iverilog sorry; rv.mdp_hier): the parser flattens an md parameter (`packed_md_params`) and rewrites only the selects it sees by name
* verilator + hand-IEEE (§7.4)
* status: OPEN (§5.2 row 70)

#### `dead-arm-zero-width` — a zero-or-negative indexed width in a dead `?:` arm runs the live arm · **OPEN**
* A zero-or-negative indexed width that only the constant domain reads in the UNSELECTED arm of a constant `?:` runs on the live arm: a parameter value (z.lp_tern_dead `localparam logic [7:0] X = (N > 0) ? P[0 +: N]: 8'h33`, `N = 0`: `X=33`; y.lp_tern_int `X=51`), a declaration bound (y.decl_range_tern `b=4`), a generate condition (y.genif_tern `o=22`), an enum value (y.enum_val `e=7`), an override (y.override_tern `W=4`), a package localparam (y.pkg_lp_tern `X=33`), a generate-block or genvar-dependent one (w.gen_lp_dead_tern, w.genvar_dead_tern `X=33`)
* every oracle that parses them refuses (IEEE 1800-2017 §11.5.1; sv2v prints the package one)
* the constant domain's `Ternary` arms never fold the dead arm (`const_eval_in_scope`, the wide fold, the constant-function interpreter), so a fix is the shared fold or every constant consumer (row 65 left it; F tier)
* an undefined name there binds the same way (Q-XFALLBACK lens D D-3: `localparam int P = 1'b1 ? 2: NOSUCH;` `P=2` and a declaration bound `[(1'b1 ? 3: NOSUCH):0]` `b=4` on PRE 719e37d2, the taken-arm twin E3009 "undefined name `NOSUCH`"; iverilog 13.0 "Unable to bind parameter", verilator 5.052 "Can't find definition of variable", sv2v → iverilog `P=2` / `b=4`; IEEE 1800-2017 §6.5, ieee1800-2017.txt:3544: data shall be declared before they are used)
* oracles: 3 oracles
* status: OPEN

#### `unreferenced-pkg-zero-width` — a zero indexed width in an unreferenced package's routine runs · **OPEN**
* A zero indexed width in a routine of a package nothing references runs, because vita elaborates only a referenced package's routines (z.pkg_fn_unc, y.pkg_fn_lit, y.pkg_task_unc: `v=a5`)
* iverilog and verilator refuse, sv2v drops the package (an imported or called one is refused, §4.5.601)
* 2 oracles
* OPEN

#### `zero-width-refusal-optin` — row 65's zero-width refusal is opt-in, so text folded at use stays silent · **BLOCKED**
* Row 65's constant-position refusal of a zero-or-negative indexed width is opt-in (`edge_gate.rs` `zero_width_claim_is_sound`), so a zero width in text folded where it is used keeps the earlier silent default: a package routine's or typedef's text, a `$unit` routine or declaration, a class in a package, a package typed localparam (d.f_pkg_lp_typed_used `Q=4294967295 b=32`, d.k_unit_decl `b=1`, d.s_class_pkg_scoped `b=1`), a module typedef or routine read in a generate block that redeclares a name, a routine declared in a generate block (s3.gen_fn_local `r=1`), and a width a call or `$bits` computes
* all three oracles refuse
* status: BLOCKED (rows 46, 68, 71: the declaring-scope fold)

#### `signed-negative-width` — a signed parameter holding a negative indexed width reads unsigned · **OPEN**
* A signed parameter holding a negative indexed width reads as its unsigned bit pattern in a constant position: `P[0 +: N]` with `localparam logic signed [3:0] N = 4'sb1000` sizes `logic [P[0 +: N]:0]` from width 8 (`b=4`, = iverilog and sv2v; verilator refuses) where the run-time select refuses it as negative (§4.5.601) and a negative sized literal width is refused (§4.5.607): `const_param_select` declines the signed width and the wide fold's `IndexedPart` arm (`const_wide.rs`, `fold_count`) reads it unsigned, in every constant consumer (row 65 review round 1, sound N2)
* hand-IEEE (verilator answers the sign axis two ways, row 65 F2 ruling)
* status: OPEN

#### `zero-width-span-library` — library-mode spans could fool row 65's zero-width check (unreachable today) · **RECORD**
* The row-65 zero-width claim compares a width's span with `cur_module_span` (`edge_gate.rs` `zero_width_claim_is_sound`), and in `velab -L` library mode the spans of different compilation units share one coordinate space (manual 004 §15.6), so text from another unit could fall inside the module's range
* not reachable today (library mode loads neither a package nor a `$unit` routine from another unit; a child module in another unit is claimed right) (row 65 review round 2, differential N2)
* RECORD

#### `assoc-index-locators` — `item.index` and the index locators answer the position, not the key · **OPEN**
* `item.index` and the index locators (`find_index`, `find_first_index`, `find_last_index`, `unique_index`) over an `[int]` / `[integer]` / `[byte]` / `[shortint]` / `[longint]` associative array answer the element's 0-based position, not its key (p_locator `q='{'h1, 'h2}`, verilator `q='{'h7, 'hc8}`; `netread.rs` `array_item`)
* a typed key refuses them since §4.5.616
* verilator
* OPEN

#### `foreach-assoc-index-type` — `foreach` over a byte/longint/time-keyed array types its index `integer` · **OPEN**
* A `foreach` over a `[byte]` / `[shortint]` / `[longint]` / `[time]` associative array declares its index `integer` (`stmt_ctl.rs` foreach desugar): `%h` of a `byte` key -128 prints `ffffff80` (k_byte, verilator `80`), and a key an `integer` cannot hold stops the walk with W4020 (`[longint]` 2^40, verilator walks it)
* fix: type the index by the array's key (the parser cannot see it; elaborate re-types the synthetic declaration)
* a typed key refuses it since §4.5.616
* verilator
* OPEN

#### `time-key-signed` — a `[time]` associative key is held as a signed i64 · **OPEN**
* A `[time]` associative key is held as a signed i64, unconverted: a key at or above 2^63, or a negative index, orders before every smaller key (c_time_key `k=18446744073709551615` then `k=5`, verilator `k=5` first)
* fix: an unsigned key domain (a biased or `u64` map), which also opens `longint unsigned` / `bit [63:0]` (refused by name since §4.5.616)
* verilator + hand-IEEE §7.8.4
* OPEN

#### `iter-var-type-mismatch` — an iteration variable smaller than the associative key is fit by value, not -1 · **OPEN**
* An iteration variable of another type than an `[int]` / `[integer]` / `[byte]` / `[shortint]` / `[longint]` key: the engine's fit test is by value (`frame_eval.rs` `assoc_iter_compute`), where §7.9.8 returns −1 whenever the variable is smaller than the index type (c_iterk_int_byte, `[int]` with `byte k`: `f st=1 k=-3`, §7.9.8 `st=-1`), and `next`/`prev` read the variable's own value, not its cast to the key
* verilator refuses the mismatch ("Non-variable on LHS of built-in method 'first'")
* a typed key refuses it since §4.5.616
* hand-IEEE
* OPEN

#### `gen-typedef-shadow-param` — a generate-block typedef named like an outer parameter reads as it · **OPEN**
* A typedef declared in a generate block whose name an outer parameter carries is read as the parameter in a bracket: `parameter int N = 4;` then `begin: gb typedef int N; bit [7:0] m [N];` sizes a fixed 4-element array, where the inner typedef makes `m` associative (c7d_gen_td_shadow_fe `cnt=4 m1=22`, verilator `cnt=1`; c7c_gen_td_shadow_val `m44=xx` with E4002, verilator `m44=11`)
* before row 20 the same, and §4.5.616's file-wide name scan (`assoc_key.rs` `name_is_only_a_type`) keeps the size reading on purpose
* the fix is the scan's narrowing below
* verilator
* OPEN

#### `typedef-key-scan-wide` — row 20's typedef-key name scan is file-wide and fails closed · **OPEN**
* Row 20's typedef-key name scan is file-wide and fails closed on any other use of the name, so a typed key is refused (as before row 20) wherever the file uses the name otherwise (§3.b assoc-typed-key-loud lists the cells, six with verilator's answer)
* narrow it to the declarations visible from the array's scope (§26.3: a local declaration wins over an import), which needs the parser to track value declarations per scope, the same per-scope table §5.2 row 67b builds for struct bindings
* it would also open c7d / c7c above
* verilator
* OPEN

#### `assoc-struct-member-write` — a write to a packed-struct member of an associative element is dropped · **OPEN**
* A write to a member of a packed-struct element of an associative array (`m[261].a = 3;`) is dropped with W4020 `unsupported dyn lvalue shape (write ignored)` at exit 0 (`changes.rs` `dyn_write`; lens q1_struct `rd5=00 a=0 b=0 n=0`, verilator `rd5=39 a=3 b=9 n=1`), on a typed key and on `[int]` before row 20 alike
* verilator
* OPEN

#### `bracket-name-message` — a bracket name that names no type or value gets a misleading message · **OPEN**
* A bracket name the typedef-key scan does not admit and that names no value is refused by the shared range-bound message, `undefined name `s_t` is not allowed in a constant range bound`, which calls a type undefined, followed by a cascade the misread declaration causes (`enum method `m.num` is unavailable: the enum type of `m` was not registered …`, one per method call; c2_struct_key, c_tparam, b1_bits, b1_packed_use)
* the parser cannot name the refusal itself, since the same bracket shape is right as a size where an imported or outer value of the name is visible
* give the elaborate refusal the typedef's name when a type of it is visible and drop the method cascade for a net that failed to declare
* OPEN

#### `assoc-index-widened` — an associative index is widened to 64 bits, not cast to the key · **OPEN**
* The index of an `[int]` / `[integer]` / `[byte]` / `[shortint]` / `[longint]` associative array is the expression widened to 64 bits (`eval_core.rs` `assoc_key_eval_ctx`), never cast to the key type (§7.8.4): p_ctx `p[c + d]` over two `byte`s `p i=254 v=1`, `(e + f) >>> 1` `p i=2147483647`, and a `foreach` over `n[e + f + 3]` (`[byte]`) stops with W4020 (verilator `p i=-2 v=1`, `p i=-1 v=3`, `n i=1 v=2`)
* t_hand_loop_k `a[64'd1099511627776]` on `[integer]` keeps 2^40 (verilator key 0)
* t_wide_fe W4020 (verilator `0` / `done`)
* q5_ctx_leg `u k=240`, `u k=254` (verilator `0`, `-2`)
* q2_forms2 and q2_sysf 9 of 14 / 5 of 6 index forms
* c_carry `[int]` `p[(e + f) >>> 1]` `p i=2147483647` and `[byte]` `n[(c + d) >>> 1]` `n7f=2 nm1=0` (verilator `p i=-1`, `n7f=0 nm1=2`), refused on PRE only because the same file declares a `[bit [31:0]]` key (loud→wrong through this line since §4.5.616)
* k_byte, k_int, k_integer, k_si never end (`while (st)` on a −1 status)
* §4.5.616 cast the index and was reverted for these spellings in its round 2 (soundness F1): the cast stores a key at or above 2^(W−1) written through an unsigned index as negative, and `frame_eval.rs` `assoc_iter_compute` reads a `next` / `prev` argument by the variable's own sign and tests the fit by value, so an unsigned iteration variable stopped early or looped forever (q2_int_prev `last`/`prev` over `[integer]` with `logic [31:0] k`, q2_b32_iter, q2_iu_iter, q2_byte_u8, q2_si_u16: PRE and verilator walk every key)
* fix both together (cast the index, and read the iteration argument and test its fit in the key type)
* typed keys are cast and immune (their variable must have the key type)
* oracles: verilator + hand-IEEE §7.8.4, §7.9.8
* status: OPEN
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): g08m `int c[byte]; c[200] = 5; c.exists(-56)` PRE `K1 1 0 1`, verilator 5.054 `K1 1 1 1`; `c[-56]` PRE `K2 0` with W4020, verilator `K2 5`; iverilog 13.0 does not compile it; IEEE 1800-2017 §7.8.4 (ieee1800-2017.txt:6697–6698)

#### `assoc-copy-key-types` — a copy between associative arrays of different key types is accepted · **OPEN**
* A whole-array copy between two keyword-atom associative arrays of different key types is accepted and copies the keys as stored (q6_copy_leg `[int]` to `[byte]`: `A n=2 b5=1 b300=2 b44=0 ex300=1`, the `[byte]` array holding key 300)
* verilator refuses the assignment at compile (`no viable overloaded '='`), IEEE 1800-2017 §7.9.9 wants one index type
* a typed key refuses it since §4.5.616
* verilator + hand-IEEE
* OPEN

#### `compound-assign-index-twice` — a compound assignment evaluates its element index twice · **OPEN**
* A compound assignment evaluates its element index twice: `a[f] += 1` on `int a [8]` calls `f` twice (q6_compound_fixed `cnt=2 v=1`, iverilog and verilator `cnt=1 v=1`; IEEE 1800-2017 §11.4.1 evaluates the left operand once), on every array kind
* 2 oracles
* OPEN

#### `dyn-oob-reads-x` — an out-of-range read of a 2-state dynamic array or queue reads x · **OPEN**
* An out-of-range or x index read of a dynamic array or queue of a 2-state element reads `x`, not the element type's default (q3_dynq `d=xx q=xxxxxxxx dneg=xx qneg=xxxxxxxx`, iverilog and verilator `d=00 q=00000000 dneg=00 qneg=00000000`; IEEE 1800-2017 §7.4.6, Table 7-1)
* an associative array reads the default since §4.5.616 (`netread.rs` `assoc_missing_read`)
* a 4-state element reads `x` (iverilog `dl=xx ql=xxxxxxxx`)
* 2 oracles
* OPEN

#### `readmem-bad-token` — the fixed-memory `$readmem*` loader skips bad characters silently · **OPEN**
* The fixed-memory `$readmem*` loader skips a character that is not a digit inside a data word and carries on after a bad `@` token at the previous address (`crv_draw.rs` `parse_mem_token`, `readmem`): fx_badword `@4 11 g2 33` loads `m[5]=02 m[6]=33`, fx_badaddr `@1g 11 @4 22` loads `m[0]=11 m[4]=22`, each with no warning for the word (iverilog 13: `Invalid input character: g`, loading only `m[4]=11`, and nothing for the bad address; verilator aborts the run)
* the associative-array loader stops at the bad token with W4023 since §4.5.617
* oracles: iverilog
* status: OPEN

#### `assoc-bit-xz-write` — an x/z write to a 2-state associative element keeps the x/z · **OPEN**
* An assignment of an x / z value to an element of an associative array with a 2-state element type keeps the x / z (`bit [7:0] mem [int]; mem[0] = 8'bx;` reads `xx`, kw_bit_elem_x_assign; `changes.rs` `assoc_write` does not apply the `two_state` coercion the flat store does)
* IEEE 1800-2017 §6.11.3 reads 0
* verilator refuses the cell (`Unsupported LHS tristate construct: ASSOCSEL`)
* `$readmem*` into such an array coerces since §4.5.617
* hand-IEEE
* OPEN

#### `assoc-enum-num` — `num` of an enum-element associative array answers the label count · **OPEN**
* `num` of an associative array whose element type is an enum answers the enum's label count: `e_t m [int]; m[1] = B;` then `m.num` is 3 (`typedef enum logic [1:0] {A, B, C} e_t`; verilator `n=1`) — the enum method resolves first
* verilator
* OPEN

#### `assoc-concat-target` — an associative element as a concatenation-target chunk is not written · **OPEN**
* An associative-array element as a chunk of a concatenation target (`{aa[5], x} = {32'd7, 4'hB};`) is not written: W4020 `assoc element write in an unsupported lvalue shape (ignored)` (`changes.rs` `dyn_write`; the key cannot ride the split's `(offset, word)` pairs)
* c_concat7 `a aa5=0 x=b`, verilator `a aa5=7 x=b`
* the read-back was `x` before §4.5.616 and is the `int` element's default 0 since (pinned `concat_with_an_assoc_chunk_stays_loud`), so both readings are wrong (wrong→wrong): concat_heap__84b26a4744 `{aa[5], x} = 8'hAB` and native_gate__208c8125f0 read `aa5=0` only because 0 is what was written
* verilator
* OPEN

#### `nested-select-of-bit` — a nested part-select read of a bit-select is accepted · **OPEN**
* A nested part-select READ of a bit-select is accepted: `logic [1:0][15:2] b; … b[1][9][0:0]` (rd_b1p_c) reads `R 0` on PRE 719e37d2, where iverilog 13.0 ("the number of indices (3) is greater than the number of dimensions (2)"), sv2v → iverilog and verilator 5.052 ("Illegal bit or array select; type does not have a bit range") refuse the select (a part-select of a scalar)
* row 29 plan, PRE = r1–r3
* lenient accept
* status: OPEN

#### `net-variable-select-assign` — a continuous assign to a net through a variable select runs, sticky · **OPEN**
* A continuous `assign` to a NET with a variable select runs with sticky drivers: `wire [7:0] w; assign w[i +: 4] = a;` (a = 4'h5, i = 0 then 4) prints `R zzzz0101` / `R 01010101` on PRE 719e37d2 (verilator 5.052 `R 00000101` / `R 01010101`), where iverilog 13.0 and sv2v → iverilog refuse ("Indexed part select base expression must be a constant integral value in this context.") and IEEE 1800-2017 A.8.5 `net_lvalue` takes a constant select only
* lenient accept
* status: OPEN

#### `md-select-index-context` — an md packed parameter's select index is evaluated in the offset's context · **OPEN**
* symptom: the select arms of `hdl-parser/src/packed_md.rs` place the user's index inside `(i - lsb) * stride`, so it takes that tree's width and sign
* IEEE 1800-2017 §11.5.1 (ref:6661): `Indexing expressions are self-determined and treated as unsigned`
* witness: q30_idx_narrow `parameter logic [1:0][L3 - 5'sd14: 0] P = 4'b1001;` `logic [1:0] k = 2'b11;` `P[k + 2'd1]`: PRE `A p=xx` = sv2v → iverilog
* verilator `A p=01`
* witness: q2a_idx_signed_signedstride `logic signed [1:0] k = 2'sb11;` `P[k]` over a signed stride: PRE `A p=xx`, verilator `A p=11`
* over an unsigned stride (q2b) PRE `A p=11`
* oracles: verilator and hand-IEEE (iverilog refuses a packed array parameter)
* status: OPEN

#### `xz-range-lsb` — an x / z or zero-divisor lsb of a declared range folds to 0 · **OPEN**
* symptom: a net's declared range whose lsb holds x or z bits, or divides by a zero parameter, folds the lsb to 0 at exit 0
* IEEE 1800-2017 §6.9.1 (ieee1800-2017.txt:4259-4260): "It shall be illegal for them to contain any unknown (x) or high-impedance bits"
* witness: hand/xlsb `module top #(parameter N = 3, parameter Z = 0);` `logic [9: N + 'z] n;` `logic [9: N + 'x] m;` `logic [9: N / Z] k;` `logic [9: N + 4'b00x1] j;` `logic [9: N - 5'd8] w;` with `$bits` of each
  * PRE vita-main 8c970e9b `A bn=10 bm=10 bk=10 bj=10 bw=15` at exit 0
  * oracles: verilator refuses n, m, k and j, each `right side of bit range isn't a two-state constant (IEEE 1800-2023 6.9.1)` (t.sv:2:16 to t.sv:5:16), `%Error: Exiting due to 4 error(s)`
  * oracles: iverilog `A bn=10 bm=10 bk=10 bj=10 bw=-13`, sv2v → iverilog `A bn=x bm=x bk=x bj=x bw=4294967283`
* note: the w lane (`N - 5'd8`, folded as i64 -5, `bw=15`) has no two oracles that agree: iverilog `bw=-13`, sv2v → iverilog `bw=4294967283`, verilator stops at the four errors
* note: the same class as Q-PARAM2STATE's both_xz (`logic [4'bx: 4'bz] y;` `A b=1`), whose refusals are S1v's R1x and C1 (§5.2 Q-PARAM2STATE)
* note: found by the Q-SYMMIX re-entry plan, outside Q-SYMMIX: its gate admits only an lsb that folds to 0 at parse
* witness (VAL-1 F1): an msb whose `?:` condition is ambiguous, `logic [(4'b0x00 ? 5: 6):0] w;`, PRE d5ac3b05 `bw=1` rc 0, no diagnostic: the fold declines and the range takes its default; R6.2's refusal reads it
* status: OPEN

#### `xz-decimal-bound` — a malformed decimal x / z literal in a range bound is accepted · **OPEN**
* symptom: a decimal literal that mixes an x or z with digits is accepted in a range bound and folds silently
* witness: c1_dmal `logic [4'd1x: 0] w;` PRE vita-main 8c970e9b rc 0 `A bw=1`
* oracles: iverilog `t.sv:2: syntax error`, sv2v `t.sv:2:14: Parse error: unexpected token 'x' (Id_simple)`, verilator `%Error: t.sv:2:10: Mixing X/Z/? with digits not legal in decimal constant: 1x`
* note: the S1v-R prototype pR2 refused it with a false C1 cause (x / z bits of a literal), and pRp kept PRE's value
* status: OPEN

#### `low-negative-formal` — `$low` of a function formal with a negative lsb reads 0 · **OPEN**
* symptom: `$low` of a function formal typed by a module typedef whose lsb is negative reads 0, after a warning that clamps the net
* witness: h06b_low_module_ctl `localparam int N = -2;` `typedef logic [N+5:N] t_t;` `function automatic int f(t_t v); return $bits(v) * 100 + $low(v) + 10; endfunction` `$display("A f=%0d", f(0));`: PRE b0 9870e7ba `A f=610` at exit 0
* PRE's warning: ``t.sv:5:20: warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: negative packed-range low bound (e.g. `[3:-2]`) is not yet supported; net clamped to width 1 [in top]``
* oracles: iverilog, sv2v → iverilog and verilator `A f=608`
* note: the negative-bound class of §0 11; found by row 46's plan (F2), outside its page forms
* status: OPEN

#### `negated-min-bound-one-bit` — a range bound over a negated 64-bit minimum takes 1 bit · **OPEN**
* symptom: SILENT: a declared msb `-(64'sh8000_0000_0000_0000) >>> 60` declines and the net takes the 1-bit default at rc 0
* witness: g05a_negmin_bound `logic [-(64'sh8000_0000_0000_0000) >>> 60: 0] a;` `logic [(64'sh8000_0000_0000_0000) >>> 60: 0] b;` `$display("A %0d %0d", $bits(a), $bits(b));`: PRE = POST `A 1 9` rc 0
* oracles: iverilog `A 9 9`, sv2v → iverilog `A 9 9`, verilator `%Error: t.sv:2:38: Value too wide for 32-bits expected in this context 64'hfffffffffffffff8`
* note: through a localparam (g05b) the same bound answers 9; the sink is the class of §5.2 Q-DECLSELBOUND (a bound that does not fold takes a silent default)
* note: batch 3 lens-diff G5, PRE = POST, not batch 3's
* status: OPEN

#### `unpacked-size-div0-dropped` — an unpacked size dimension that divides by zero is dropped · **OPEN**
* symptom: SILENT: an unpacked size dimension `[8/0]` or `[0/0]` is dropped at rc 0, so `$size` and `$bits` read the element alone
* witness: g12_size_x `logic [1:0] b [8/0]; int c [0/0];` `$display("A %0d %0d %0d", $size(b), $bits(b), $size(c));`: PRE = POST `A 2 2 32` rc 0; f36_md_shared_span `A 48 2` the same way
* oracles: iverilog `t.sv:2: error: Dimension size must be greater than zero.`, verilator `%Error: t.sv:2:19: right side of bit range isn't a two-state constant (IEEE 1800-2023 6.9.1)`, sv2v → iverilog `A x x x`
* note: batch 3 lens-diff G12, PRE = POST, not batch 3's; main's re-measure on the frozen binaries confirmed it (R4)
* status: OPEN

#### `range-bound-real-operand` — a real or string operand of `!` or `?:` in a range bound takes 1 bit · **OPEN**
* symptom: a range bound whose `!` operand or `?:` condition is a real or a string declines silently and the range takes its 1-bit default, while a parameter of the same value binds
* witness: m_lognot_real `localparam longint A = !2.5; logic [(!2.5) + 2:0] w;` PRE d5ac3b05 `A a=0 bw=1` rc 0; m_tern_real (`2.5 ? 5: 6`) `A a=5 bw=1`; m_lognot_str (`!""`) `A a=1 bw=1`
* note: the parameter binds through the real twin, the bound's integer fold declines; VAL-1 F2, PRE kept byte-equal by VAL-1; oracles not run
* status: OPEN

#### `fill-over-u32-width` — a fill on a select over 2^32 bits wide writes one bit · **RECORD**
* symptom: an unbased unsized fill written through a part-select whose decided width is over u32 (`n[32'hFFFF_FFFF:0] = '1;` on an 8-bit `n`) writes a one-bit value zero-extended, where IEEE 1800-2017 §11.5.1 (l.12384-12388) writes the in-range bits of a partly out-of-range select and §5.7.1 sets every bit of the fill; §6.9.1 (l.4294-4295) lets vita set a limit at or above 65536 bits, so a refusal would be correct, a value is not; silent, rc 0 on PRE (batch 6's differential lens round 3, local run log D3; local run log L2-42, L2-48)
* witness: u32max_part_f1 / u32max_part_fx: PRE `C:n=00000001` / `C:n=0000000x` where IEEE gives 11111111 / xxxxxxxx; iverilog `C:n=10101010`, verilator `C:n=10101011` (both wrong: no oracle, hand-IEEE); Q-LOSSYSPELL fix H refused them (pulled out, 2026-11-21); the same band, L2-42: a02b, b01, k1c (fix H's grounding, local run log), silently wrong for `'1 'x 'z`, right for `'0` by zero-extension
* note: the sized twin u32max_part_sz `n[32'hFFFF_FFFF:0] = 8'hA5;` is PRE `C:n=10100101` = IEEE (iverilog `C:n=10101010`, verilator `C:n=10101001`); the fill is §5.2 Q-FILLCTX's, the over-limit text is §2 over-limit-width-text
* status: RECORD

### Class fields

#### `ascending-negative-clamp` — an ascending negative bound is clamped only on a class property · **BLOCKED**
* An ascending negative bound is clamped only on a class property
* status: BLOCKED (row 3b)

#### `negative-ascending-index` — an index into an ascending negative packed dimension is loud · **OPEN**
* `x[-3]` on `logic [-3:0][1:0] x` is loud (`dim_coord` ascending arm)
* OPEN

#### `duplicate-class-field` — a duplicate class field is accepted, last wins · **SPLIT**
* A duplicate class field is accepted, last wins (= iverilog)
* SPLIT

#### `class-field-default-width` — a class field default folds at its own width and keeps x in a 2-state field · **OPEN**
* A class field default folds at its own width and keeps x in a 2-state field (`fold_init`, `classes.rs`)
* 2 oracles
* OPEN

#### `class-scope forward use` — a name in a class body binds where it is parsed, not in the class scope · **OPEN**
* a class body is a scope (§4.5.610), but a name binds where it is parsed: a method reading a property declared after it in the class body reads the enclosing scope's variable of that name (c.prop_after_method: vita `ga=0d`, verilator `ga=16`), and a derived class declared before its base without `typedef class` (IEEE-illegal, accepted) gets no base record to replay (rv.ci1: vita `ga=0d`, verilator `ga=16`)
* the module's own `s.a` is right in both (`a=5`)
* pinned as recorded known-wrong, not asserted (`class_scope.rs` `class_scope_forward_use_keeps_the_module_variable`)
* oracles: verilator
* status: OPEN

#### `inline-constraint-caller-scope` — a name in an inline constraint binds at the call, not in the class · **OPEN**
* a name in `h.randomize with { … }` that `h`'s class record does not bind is read where the call stands, not in the class (IEEE 1800-2017 §18.7): a class `bit [7:0] P` beside a module `localparam logic [1:0][3:0] P` gives `x == P[1]` the module's flat bit (q3.rw_md_param `x=00`; `k.P[1]` = 1), a class `int W` beside a module `localparam int W = 4` gives `x == W` the module's 4 (q3.rw_const; `k.W` = 9)
* face (batch 10's S8 census, d06 and f11; a class PARAMETER's name, main = g1a): d06_with_class_param_and_module_const, `class C #(parameter int W = 5); rand bit [7:0] x; endclass`, `module top; localparam int W = 9; C c; int r; initial begin c = new; r = c.randomize() with { x == W; }; $display("%0d %0d", r, c.x); end endmodule`: `1 9` (the module's `W`); by hand `1 5` (the object's class is searched first and holds `W`); f11_with_param_of_class_default, `C #(3) c;` with `localparam int W = 200;` and `x < W` over 100 calls counting `c.x >= 3`: `1` (the module's 200); by hand `0` (`x < 3`); IEEE 1800-2017 §18.7 (ieee1800-2017.txt:24127-24130): the search "begins with the randomize()with object class" and only "if a name fails to resolve within" it goes to the scope of the call; no simulator answers (verilator 5.054 has no solver on this host, `execvp(z3)`; iverilog 13.0 refuses constraints)
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* no tool oracle here (iverilog has no inline `with`, verilator no constraint solver on this host)
* hand-IEEE
* OPEN

#### `md-class-property-select` — a packed multi-dimensional class property select reads the flat bit · **OPEN**
* A packed multi-dimensional class property reads an element select as the flat bit: `p[1]` on a class `logic [1:0][3:0] p = 8'hA5` is `0` in a method (n.md_prop_ctl; verilator `a`; the module-scope twin is right)
* and a packed array of struct property's member select in a method is `xX` (q5.cls_parr_own `s[1].a`; verilator `16`)
* PRE = POST (§4.5.610 review)
* verilator
* OPEN

#### `extends-other-module` — a class extending a class declared in another module is accepted · **OPEN**
* A class extending a class declared in another module is accepted (q2.two_modules: `ga=0d a=5`; verilator `Class for 'extends' not found`)
* accept-invalid
* verilator
* OPEN

#### `class-field-x-actual` — a class field's range over an x parameter actual is silent · **OPEN**
* symptom: a parameterized class field's range over an x actual folds silently: `monomorph.rs:20` substitutes the actual at the name's span, and a class field is not a `DeclSite::Module` site
* witness: c1_class `class C #(parameter W = 4); logic [W: 0] f; endclass` `C #(4'bx1) h;` PRE vita-main 8c970e9b rc 0 `A bf=1` (the S1v-R' prototype pRp the same)
* oracles: verilator `%Error: t.sv:3:12: left side of bit range isn't a two-state constant`; iverilog and sv2v cannot parse the class
* note: an under-report: a range bound shall not hold x or z (IEEE 1800-2017 §6.9.1), the class of §2 xz-range-lsb
* status: OPEN

#### `class-param-collide` — a class specialization whose actual spells `?` takes another one's value · **OPEN**
* symptom: two specializations of one parameterized class whose actuals differ only where one spells a `?` (or x / z) digit are read as one, so the second instance's parameter takes the first one's value at rc 0; PRE == POST (§5.2 Q-LOSSYSPELL's premise judge 1, filed 2026-11-19 at batch 6's landing, not caused by batch 6); IEEE 1800-2017 §8.25 makes each set of actual values its own specialization, and §5.7.1 reads `?` as `z` in a literal
* witness: b4_classcollide, `class C #(parameter logic [7:0] P = 0); function logic [7:0] v; return P; endfunction endclass`, `C #(8'b0000101) a; C #(8'b0000_1?01) b;`, `$display("A a=%b b=%b", a.v, b.v)`: vita 54bc2791 rc 0 `A a=00000101 b=00000101`
  * oracles: verilator 5.054 --binary `A a=00000101 b=00001001` (its 2-state reading of `?`); iverilog 13.0 `t.sv:2: syntax error` / `t.sv:2: error: Invalid module item.` (no parameterized class)
* note: where the name is made (the specialization's rendered name, `hdl-parser/src/monomorph.rs`) is read, not measured (UNMEASURED); the class parameter's declared type that the same path drops is §5.2 Q-CLSPARAMTYPE's (its 2026-11-19 face)
* oracles: 1 oracle (verilator, 2-state) + hand-IEEE
* status: OPEN

#### `class-prop-concat-native` — a class property in a concatenation target is written into its handle · **OPEN**
* symptom: on the native backend, a class property inside a concatenation target (`{a4, o.p8} = 12'h5a5;`, a fill, a nonblocking write) is written by the arena as a part-select of the handle net, so the property loses its value and the handle is corrupted (later reads W4020 "null/X class handle dereference" / "stale/short object"); a single class-property target is right, and `--backend vm` and `--backend interp` are right; silent, rc 0; the same on PRE and on Q-LOSSYSPELL's builds
* witness: k20 `{a4,o.p8}=12'h5a5` p8=0000000x, verilator 10100101; k22 `{o.p8,o.q8}=16'h1234` both 0000000x; k25 `{o.p32,a4}=36'h123456789` p32=0; k21 `{o.p70,b8}={70'h5,8'h3}` p70=0; w04 `{o.p8,a4}<=12'h5a5`; k19 on `--backend interp` and `--backend vm` p8=11111111 / 01011010 / zzzzzzzz (right); iverilog "aborts on an assertion in store_vec4_to_lval, or prints x" (COMMIT_MSG.uw7); IEEE 1800-2017 §11.4.12 (l.11982, a concatenation on the left side of an assignment), §8.5 (object properties)
* witness (batch 6's differential lens round 3, local run log D2d, cells local run log): d04_nba / d14_fill_1_nb PRE `C:p8=0000000x` where vm and interp give `C:p8=11111111`; d16_null_handle / d16b_null_after, a property of a null handle in a concatenation target: PRE silent with `C:isnull=0` (the chunk went into the handle) where IEEE 1800-2017 §8.4 makes the access illegal; verilator "%Error: t.sv:20: Null pointer dereferenced / Aborting..."; iverilog crashes on every D2d cell
* cause: `write_routed_skipping` in `sim-engine/src/native/kernel.rs`, the one funnel of every native store write: its single-chunk path routes a class field to `class_field_write_with`, its multi-chunk mask (`is_heap_net(c.net) || skipped(i)`) lets a class-field chunk through to the arena
* note: built as §5.2 Q-LOSSYSPELL fix H's unit U-W7 (56510603: the mask also escapes `is_class_handle(c.net) && c.word.is_some`, native == vm == interp pinned on the class rows of `fill_matrix.rs`) and pulled out with the row (2026-11-21), so it stands on main; the unit is input for §5.2 Q-FILLCTX's plan or a row of its own
* status: OPEN

#### `nba-class-handle-time` — an NBA to a class property reads the handle when applied, not when scheduled · **OPEN**
* symptom: a nonblocking assignment to a class property (`o.p8 <= 8'h11;`, `{o.q8, a4} <= 12'h225;`) resolves the handle `o` when the update is applied, not when it is scheduled, so a later `o = o2;` in the same time step sends the update to the other object, where IEEE 1800-2017 §10.4.2 (l.10464-10465) says "If variable_lvalue requires an evaluation, such as an index expression, class handle, or virtual interface reference, it shall be evaluated at the same time as the expression on the right-hand side."; silent, rc 0; every backend, PRE too
* witness: w7_nba_swap, `o = o1; #1; o.p8 <= 8'h11; {o.q8, a4} <= 12'h225; o = o2;`: vita PRE `C:o1_p8=10101010 o1_q8=10101010 o2_p8=00010001 o2_q8=10101010 a4=0101`, where §10.4.2 gives o1_p8=00010001 o1_q8=00100010 and o2 unchanged (PRE's o2_q8 is right by accident: the concatenation's property write went into the handle, §2 class-prop-concat-native); iverilog 13.0 `Assertion failed: (sig), function of_ASSIGN_VEC4_OFF_D, file vthread.cc, line 1275.`; verilator 5.054 `%Error: t.sv:11:7: Automatic lifetime variable not allowed in nonblocking assignment (IEEE 1800-2023 6.21): 'p8'`; IEEE 1800-2017 §6.21 (l.5435-5437) forbids a nonblocking write to an automatic variable or a dynamic-array element and a continuous write to a non-static class property, not a nonblocking write to a class property, so the design is legal: no oracle, hand-IEEE
* status: OPEN

#### `gen-block-class-specialization` — a class handle declared in a generate block takes the class's default parameters · **OPEN**
* symptom: `C #(9) h;` inside a generate block reads the parameter's default (4), not the specialization's 9; the same declaration at module level is right
* witness: n1_generate, `class C #(parameter int W = 4); function int g(); return W; endfunction endclass`, `module top; generate if (1) begin : a C #(9) h; initial begin h = new; $display("g=%0d", h.g()); end end endgenerate endmodule`: main = g1a `g=4`
* oracles: verilator 5.054 `g=9`; iverilog 13.0 `syntax error` (no parameterized class): 1 oracle
* IEEE 1800-2017 §8.25 (ieee1800-2017.txt:8299): "A specialization is the combination of a specific generic class with a unique set of parameters."
* cause (read at `2ccf1d4b`): `hdl-parser/src/params.rs:130-146`, the second pass of `monomorphize_param_classes` rewrites a handle's class type for a module-level `NetVar` (:135) and a class property only; its other arm (:145, `_ => {}`) leaves a handle inside a generate block with its `class_args`, and the bare class name answers with the default specialization
* controls: n1_module (`C #(9) h;` at module level) is `g=9` on main, g1a and verilator; n1_gen_for (the same declaration in a generate-for block) `g=4 | g=4` where verilator has `g=9 | g=9`; as a local of a procedural block the declaration is refused (`class-specialization-block-local-refused`)
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S8 census (its N1)
* status: OPEN

#### `derived-constraint-added-not-replaced` — a derived class's constraint with the base's name is added to the inherited one · **OPEN**
* symptom: `constraint c` in a derived class does not replace the base's `constraint c`; both hold, so a value the derived block allows and the base's forbids is never drawn
* witness: n2_constraint_name, `class B; rand bit [7:0] x; constraint c { x < 10; } endclass`, `class D extends B; constraint c { x > 5; } endclass`, 200 calls of `d.randomize()` counting `d.x >= 10`: main = g1a `r=1 above9=0`; by hand `above9=1` (only `x > 5` holds: 250 values, 246 of them ≥ 10)
* oracles: none runs it: iverilog 13.0 `sorry: Constraint declarations not supported.`; verilator 5.054 prints `r=0 above9=0` because its solver is not installed on this host (`execvp(z3): No such file or directory`); hand-IEEE
* IEEE 1800-2017 §18.5.2 (ieee1800-2017.txt:23209-23211): "Any constraint in a derived class having the same name as a constraint in its superclass shall replace the inherited constraint of that name."
* cause (read at `2ccf1d4b`): `elaborate/src/crv.rs:180` (`class_rand_for`), the walk up the base chain does `constraints.extend(ci.constraints.iter().cloned())` and no constraint is dropped for a name the derived class declares; the same loop at :338, :391, :440 and :662
* face: n2_exclusive, `constraint c { x < 10; }` in the base and `constraint c { x > 200; }` in the derived class: main = g1a E3009 `contradictory constraint on rand field `x` (empty solution set)`, where by hand the derived constraint alone holds and `randomize()` returns 1
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S8 census (its N2)
* status: OPEN

#### `plain-property-hiding-rand-drawn` — a plain property that hides a base class's `rand` property is randomized · **OPEN**
* symptom: a derived class that declares `bit [7:0] x` over the base's `rand bit [7:0] x` gets its own `x` drawn by `randomize()`, where only a variable declared `rand` or `randc` is
* witness: n3_plain_over_rand, `class B; rand bit [7:0] x; endclass`, `class D extends B; bit [7:0] x; endclass`, `d.x = 77;` and 20 calls of `d.randomize()` counting `d.x != 77`: main = g1a `r=1 changed=1`
* oracles: verilator 5.054 `r=1 changed=0`; iverilog 13.0 `randomize is not a method of class D`: 1 oracle
* IEEE 1800-2017 §18.4 (ieee1800-2017.txt:22998): "Class variables can be declared random using the rand and randc type-modifier keywords."; §8.14 (:7778-7781) lets the derived declaration hide the base's
* cause (read at `2ccf1d4b`): `elaborate/src/crv.rs:179` collects the rand fields along the base chain as a set of NAMES and `:200` takes every field of the derived class whose name is in the set; the same loops at :390, :438, :660
* face: n3_through_base, `b = d; ... b.randomize();` through a base-class handle with `d.x = 77`: main = g1a `r=1 changed=1`; verilator `r=1 changed=0`
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S8 census (its N3)
* status: OPEN

#### `pre-post-randomize-never-called` — `pre_randomize()` and `post_randomize()` are never called and nothing is said · **OPEN**
* symptom: a class that declares `function void pre_randomize()` or `post_randomize()` has them ignored by `randomize()`; rc 0, no diagnostic (the manual lists them as absent, but nothing at run time says so)
* witness: n4_pre_post, `class C; rand bit [7:0] x; int a, b; function void pre_randomize(); a = 1; endfunction function void post_randomize(); b = 2; endfunction endclass`, `r = c.randomize(); $display("r=%0d a=%0d b=%0d", r, c.a, c.b);`: main = g1a `r=1 a=0 b=0`; run directly, stderr holds the timescale warning only (`errors=0 warnings=1`)
* oracles: verilator 5.054 `r=1 a=1 b=2`; iverilog 13.0 `randomize is not a method of class C`: 1 oracle
* IEEE 1800-2017 §18.6.2 (ieee1800-2017.txt:24048-24049): "Every class contains pre_randomize() and post_randomize() methods, which are automatically called by randomize() before and after computing new random values."
* cause (read at `2ccf1d4b`): no site in `crates/*/src` names `pre_randomize` or `post_randomize` (`grep -rn` finds none), so a user's method of that name is an ordinary method nobody calls
* face: n4_pre_only, a `pre_randomize()` that prints `pre called`: main = g1a `r=1 a=0` with no `pre called`; verilator `pre called` then `r=1 a=1`
* note: `IEEE_CHECKLIST.md` §18.6.2 said "absent; not filed" and now names this entry; the choice is a call or a refusal (a class that declares one could be refused until the call is wired)
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S8 census (its N4)
* status: OPEN

### Scoping / imports / block-locals

#### `struct-binding-by-name` — which declaration a type name denotes is read from name-keyed maps · **OPEN**
* since §4.5.614 (§5.2 row 67b) a variable keeps the declaration it bound where it was declared (`decl_key.rs`), but WHICH declaration a type NAME denotes there is still read from name-keyed maps that a re-declaration of another kind does not clear (an outer or imported packed struct, per-instance struct or record stays under the name, `var_struct_ref` takes them in the member reads' order — packed struct, then packable record, then per-instance struct — so a record or per-instance binding binds an outer packed entry of the name; row 67b's lens cells t4, t8), so a variable of the INNER type is laid out by the outer one at exit 0: a vector typedef over a unit or imported struct (a1u, a3u `r=06`, iverilog and sv2v → iverilog `r=12`; k01_u `f=06`, iverilog `f=12`; x.cat.c571alias `w=42`, all three `w=12`; row 66 lens-diff w2stale.unit.ps.bits, a module `typedef logic [W-1:0] st` (W = 5) over a unit packed `st`, `A bits 6`, iverilog and verilator `A bits 5`; w2stale.pkw.ps.cast, the same over a wildcard-imported struct, `st'(13'h1abc)` `A cast 3c`, both `A cast 1c`; w2stale.pke.ps.mem, the same after an explicit `import p::st`, which IEEE 1800-2017 §26.3 makes illegal (ieee1800-2017.txt:35842–35843), accepted with `v.a = 1` `A mem 08`, iverilog `'st' already imported`, verilator refuses), a struct laid out per instance (a2u `r=001`, both `r=101`; a31u `o=001f`, verilator and iverilog `o=01ff`; f4.blk.P / fn / gif / task `w=21`, both `w=42`)
* witness: a generate block's per-instance `st_t` under a module packed `st_t`, t8.sym_vs_packed `r=0d`, iverilog, sv2v → iverilog and verilator `16`), a type parameter or a `[1:0][3:0]` vector (b13u, a11f `v=42`, verilator and sv2v → iverilog `v=12`), an unpacked record (k06_u, u01_u `a=09 b=3`, sv2v → iverilog `a=9 b=7`; f4.blk.R `w=21`, verilator `w=42`; a block-local record `st_t` under a module packed `st_t`, t4.record_shadows_packed `r=0a`, verilator `2a`), a module vector typedef under a unit record (x.cat.c573 `b=10 v=3ff`, sv2v → iverilog and verilator `b=8 v=ff`), an alias of a name an unpacked record shadows, which copies the shadowed struct (h01e `bits=8`, verilator `16`; o46_u, o46f_u, o46g_u `a=09 b=3`, sv2v → iverilog `a=9 b=7`, `a=9 b=27`), a `$bits` / cast of a vector or enum re-declared over a struct (f5.fn.V6.bits `q=8`, iverilog and verilator `q=6`; f5.gif.V6.cast, E6 alike; f5.gif.tparam), a nested member typed by a name a vector re-declares (rv.n1 `q=5`, an invalid `o.m.a` accepted; verilator refuses), and a plain formal or port named like a module struct or record variable, which does not unbind it (x.cat.c571formal `g=42`, all three `g=12`; rv.fr2 `f=05`, verilator `f=16`; x.formal_plain_gen accepted, both refuse)
* PRE = POST for every cell here (§4.5.614 measured)
* dropping the outer layout at the re-declaration breaks the OUTER variables instead (§5.2 row 36 review round 2: g05b `f=12` where PRE and verilator print `02`), a typedef of another kind over a packed struct's name keeps the struct's packed slot (put_type_info writes the Td slot only; an import copies per kind), so every packed_layout reader reads the old layout: local run log qs1, a package struct v_t and a function-body `typedef logic [1:0] v_t`, `$bits` PRE = POST `A f=0011000100000101`, iverilog and verilator `0011001000000101` (§5.2 row 41 refuses its element through the slot, it does not fix it)
* so the fix decides the kind and the declaration a name denotes where it stands from one newest-registration funnel (the type record, §4.5.631; row 67's design v2 P3: the hide rule and the formal-only unbind — OP-2)
* oracles: 3 oracles
* status: OPEN

#### `declaration-order-accept` — a type name used before a later same-name declaration binds the earlier one · **OPEN**
* a type name used before the same scope declares or imports another type of that name binds the earlier declaration (IEEE 1800-2017 §26.3; §4.5.592 takes Icarus Verilog as the oracle on this axis), which IEEE 1800-2023 §6.18 makes illegal: verilator 5.052 refuses each (`Reference to 'st' before declaration (IEEE 1800-2023 6.18)`) and vita accepts it at exit 0 — u.mod_redecl_after `a=5` (iverilog `a=5`, sv2v → iverilog `a=16`), u.mod_redecl_after_pat `s=34` (iverilog and sv2v → iverilog `34`), u.mod_redecl_after_kpat `s=34` (hand-IEEE; sv2v → iverilog `03`, iverilog refuses the keyed pattern), rv.q3b `w=05`, rv.q3c `w=05` (iverilog `05`, sv2v → iverilog `16`), rv.q3d `q=05` (iverilog), g.cls_then_mod_redecl `ga=16 ta=d` (PRE the same) and g.cls_then_mod_redecl_derived `ga=16` (E3010 before §4.5.614; iverilog and sv2v refuse the classes)
* accept-invalid under 2023 only
* refusing it would descend under 1800-2017
* a wildcard-bound name that the package later declares or imports by name is accepted, which IEEE 1800-2017 §26.3 makes illegal (ieee1800-2017.txt:35868 "any later locally visible declaration of the same name in that scope shall be illegal"; row 33 r3, PLAN4 F3; local run log, p6; PRE 79814020 and main's e0888973 alike): w_lbrefnf `R 5`, sv2v → iverilog and verilator `R 6`, iverilog ``'T' has already been imported into this scope from package 'q'.``
* w_prefgnf `R ok 4` as sv2v → iverilog and verilator, iverilog ``'V' has already been imported into this scope from package 'q'.``
* v_impconf (`import s::*;`, a read, then `import s2::Y;`) prints only row 33's refusal, iverilog ``'Y' has already been imported into this scope from package 's'.``, sv2v `import of s2::Y conflicts with prior import of s::Y`
* vita reports an explicit import against a declaration or an import itself (w_impdecl, w_declimp, w_impimp: E3009 `… has already been imported into this scope …`)
* cv_ib1 `R 15 15` (all three `R 4294967295 255`) and cv_lb1 `R 1` (all three `R -1`), listed beside these in PLAN4, hold no conflict: each is a `parameter signed` read unsigned (the `parameter signed A = 4'd10` line)
* and illegal sources row 33's lenses met, accepted on PRE and on main alike (lens2-diff N1, lens4-diff n2): two labels of one value, f1_dupval (iverilog `Enumeration name G and T have the same value: 4'd6`, verilator ``Overlapping enumeration value: 'G'``, §6.19), a sized label of another size than its base, f1_l3in4, f1_l8in4, f1_Wunit8 (iverilog `Enumeration name T has an incorrectly sized constant.`, §6.19, ieee1800-2017.txt:4835–4836; sv2v → iverilog and verilator `R ok`), an implicit conversion to an enum, h_tdenum (verilator ``%Error-ENUMVALUE: … Implicit conversion to enum 'enum{}p::e_t' from 'bit[3:0]'``, §6.19.3), each printing only row 33's refusal on main and `R ok` with the assert function deleted, and an import in a package header, `package p import q::*;` (e_hdrc_T's twin, its function's `u[0] = 1'b0;` form, `R ok`; iverilog `syntax error`, sv2v ``Parse error: unexpected token 'import' (KW_import)``, verilator ``syntax error, unexpected import, expecting ';'``; A.1.2, ieee1800-2017.txt:35715–35718, has none)
* lens3-diff N1 n38_2p_dup (a package declared twice) and lens4-diff n1 d_lbl_expl_T (an enum label `MT` and `import q::MT;` in one package) are refused on main (E2001 ``design unit `r` declared more than once``; E3009 `` `MT` has already been imported into this scope (explicit import from package `q`) and is also declared locally — IEEE 1800 §26.3 forbids both ``), row 33's r3 and r4 dropped only their own line beside them
* oracles: verilator
* status: OPEN

#### `union-member-pattern` — an untyped nested pattern for a packed-union member concatenates all members · **OPEN**
* an untyped nested `'{…}` for a packed-union member concatenates every member of the overlay and is right only where the target truncates the surplus away: b11gu `'{c: 4'h7, u: '{4'h5, 4'h6}}` `r=56`, verilator and sv2v → iverilog `r=76`
* n01_u `r=57` (sv2v → iverilog `57`, iverilog `67`)
* b11u `r=67`, b11f `r=57` and r8a's array initializer are right by truncation (= verilator and sv2v → iverilog)
* PRE = POST
* the typed pattern refuses it (§4.5.609)
* fix: lower the nested value against the member's own width
* OPEN

#### `typed-pattern-class-name` — a typed pattern over a class name shadowing a struct is accepted · **OPEN**
* a module-local `class s_t` shadowing a unit packed struct `s_t` leaves the struct's typedef entry under the name (a class name is registered by a prescan that runs before every typedef and never overrides one), so `s_t'{4'h3, 4'h1}` is accepted (k06 `w=31`) where verilator rejects the source (`Assignment pattern applies against non-struct/union data type: 'class{}s_t'`)
* accept-invalid
* fix: give a class declaration a registration where it is declared (`TypeInfo::bind`, §4.5.609) so the newest-registration rule refuses it
* OPEN

#### `bits-record-shadow` — `$bits` of an unpacked record shadowing a packed struct answers the outer · **OPEN**
* `$bits(T)` of an unpacked record that shadows an outer packed struct `T` (a generate block or a function declaring `typedef struct { logic [7:0] a; logic [7:0] b; } s_t;` under a module's 8-bit `struct packed` `s_t`) returns the outer struct's width (k13 `b1=8 b2=8`, verilator `b1=16 b2=16`; k05, k05b, k09, k12 alike)
* PRE = POST
* the record writes no typedef entry, so the name's stale one answers (struct-binding-by-name's root)
* witness (batch 10's S5b premise round 2, F11; the outer declaration is a variable, not a packed struct): a01, `int s_t = 5;` in `t` and in a function `typedef struct { logic [7:0] a; logic [7:0] b; } s_t; return $bits(s_t);`: main (`132563c1`) = pre (`9fdcdba7`) `U1 32`; verilator 5.054 and by hand (§23.9, §20.6.2) `U1 16`; iverilog 13.0 `sorry: Unpacked structs not supported.`
* witness: b06, a task and a process's block each declaring `typedef struct { logic [7:0] a; int b; } s_t;` / `{ logic [7:0] a; logic [7:0] b; }` under the module's `int s_t = 5;`: main (`132563c1`) = pre (`9fdcdba7`) `U2 32` / `U1 32`; verilator `U2 16` / `U1 40`
* note: without the outer variable vita refuses the program (E3010 undeclared); the parser keeps no declarator of an unpacked struct's typedef in a body
* OPEN

#### `gen-event-shadow-param` — a generate block's `event` shadowing an outer parameter runs silently · **OPEN**
* A generate block's `event N` shadowing an outer `localparam int N = 0` read as a constant width runs silently (t.event_blk: `case (3) P[0 +: N]:` takes `default`, `o=22`) where all three oracles refuse
* the constant fold reads the outer parameter (`lookup_scoped`)
* pre-existing (PRE = row 65)
* 3 oracles
* witness (batch 4 lens-diff S1): a generate `logic` variable shadowing an outer parameter runs with the outer value too: b01_net_shadow_repl `localparam int N = 3;` and in `g` `logic [1:0] N = 2; wire [5:0] w = {N{1'b1}};`: PRE = POST `A 000111` rc 0 (main's re-run on the frozen binaries)
* b01: iverilog and sv2v → iverilog ``A reference to a net or variable (`N') is not allowed in a constant expression.``, verilator `%Error: t.sv:5:22: Replication value isn't a constant.`
* witness: b11_indexed_width_shadow_net (`v[0 +: W]` under `logic [2:0] W = 3'd2`, outer `W = 4`) `A 4`, probe q6 (`logic [2:0] N = 3'd5; localparam int R = N + 1; logic [R:0] x;`) `A R=5 bx=6`, and D4 cells e02, e21, each PRE = POST at rc 0
* b11, q6: iverilog ``A reference to a net or variable (`W') is not allowed in a constant expression.`` (`N` for q6), verilator `%Error: t.sv:6:40: Expecting expression to be constant, but variable isn't const: 'W'` (q6 `t.sv:5:24`, `'N'`)
* the consumers seen: a replication count, an indexed width, a range bound, a localparam's value; this line named an `event` only, PRE = POST, not batch 4's
* witness (batch 10's S5a differential review, lens-d P5; a consumer not in the line above): kb40, `localparam int K = 2;` in `t` and `if (1) begin : g int K; initial begin K = 8; $display("%0d", K'(255)); end end`: main (`132563c1`) = pre (`9fdcdba7`) `-1` rc 0; iverilog 13.0 `A reference to a net or variable (`K') is not allowed in a constant expression.`, verilator 5.054 `Expecting expression to be constant, but variable isn't const: 'K'`; the replication kb02 / kb39 and the declared range s21 (`logic [N-1:0] bad;` under `logic [3:0] N;`, `s21 bits=8 N=4`, both oracles refuse) read the outer constant as listed
* OPEN

#### `bits-flat-prescan` — `$bits` reads the flat prescan before the scope-aware net table · **OPEN**
* `$bits` reads the flat decl-order prescan (`bits_prescan`, `bits_of_view`) before the scope-aware net table in every nested scope, so a generate block's, a routine's, a begin-block's or an interface's own declaration answers with a same-named outer one (an interface body reads its instantiating module's): z01 gen whole `A=32`, z02 function-local, z03 block-local (all three 16), z04 gen unpacked view 32 (8), z05 gen replication `ffffffff` (`ff`), z06 gen 1-D vs module unpacked 8 (1), f13 and d32 block-local unpacked vs module localparam 1 (8), d11 gen shadow 8 (4), i04 interface `B=32` (16), a07 fork-local `01` (Verilator `ff`), a19, a27, a29, a35, a44 typedef-at-use over a nested constant 1-2 (8-16), a22 concurrent-assertion action `01`
* PRE=POST (§4.5.605's select arms decline in a nested scope and do nothing in an interface body)
* the B-stage fix applies the scope gate to every prescan read
* status: OPEN

#### `instance-named-like-package` — a call on an instance named like a package resolves to the package · **OPEN**
* `pk.hf(x)` on an instance named like a package resolves to the package (`inline_fn.rs`, `expr_size_ctx.rs::pkg_call_head`)
* verilator
* OPEN

#### `reimported-routine-binding` — a routine imported into another package never binds in its own package · **OPEN**
* A routine imported into another package binds in the importer or the caller, never in its own package: `elaborate_package`'s import arm files `r::g` in `pkg_funcs[p]`, which `pkg_owns` does not own, so §4.5.589's window stays closed: a call to it from `p`'s routine text keeps the caller's binding (n_pkgimp `P=232 v=232`, pi_rfn_hdr `232`; both oracles `8`), its body run from `p`'s body reads `p`'s constants (c12 `L=9 v=9`; iverilog, verilator, sv2v `L=3 v=3`), and its default is evaluated with `p`'s (ifn_dflt `v=3`, kx_tdflt_imp `u=3`; iverilog `8`)
* record the origin at the import arm (`imp.pkg`) and key the window, the interpreter's package tag and the default lane on it
* oracles: 2 oracles
* status: OPEN (§5.2 row 2, shipping with row 45)

#### `pkg-fn-imported-const` — a package function reading an imported constant binds it in the caller · **OPEN**
* A package's own function reading a constant its package imported binds the name in the caller (row 39's review, p07c: PRE `f=2`, iverilog and sv2v → iverilog `f=7`; an exported constant reaches it the same way, p07)
* loud faces (batch 10's boundary differential review, its N1; main = g1a): a package routine that reads a name its package got by import, where the caller declares no constant of that name, is refused: f1_pkg_fn_imported_label, `package base; typedef enum logic [2:0] {RED=1, BLU=5} c_t; localparam int W=6; endpackage`, `package mid; import base::*; function automatic int q(int x); return x+BLU+W; endfunction endpackage`, `$display("%0d", mid::q(3));` is E3009 "package-scoped call `mid::q(...)` needs a body that references only its own formals/locals, same-package constants, variables and subroutines ... `import mid::*` and call `q` by its bare name instead"; f1b_pkg_fn_imported_param (a `localparam int W` read through the wildcard import) the same E3009; g1_explicit_import, `package mid; import base::W; function automatic int q(int x); return x+W; endfunction endpackage` with `import mid::*;` in `top` and `q(3)`, is E3010 ``undeclared net/variable `top.$func$q.W` [in top.$func$q]``; iverilog 13.0 = verilator 5.054 `14`, `9`, `9`
* IEEE 1800-2017 §26.3 (ieee1800-2017.txt:35803, :35844-35845): "The import declaration provides direct visibility of identifiers within packages."; the package's own routine sees what its package imported; the review found `base::W` written out in the body right (its g1b_scoped_read, not run again here)
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* 2 oracles
* OPEN

#### `pkg-body-shadow-fallthrough` — a package body's read after a shadowing block falls to the caller · **BLOCKED**
* A package body's read after a shadowing block falls to the caller
* note (batch 10, Q-PKGBLKLEAK): right for a variable of the package where the design's second elaboration is taken (`package_variable_after_the_block`: 71 -> 6)
* status: BLOCKED (binding-resolved scope)

#### `fork-declarations-flatten` — a `fork`'s own declarations flatten onto same-named module variables · **OPEN**
* A `fork`'s own declarations (`fork logic [7:0] x; … join`) take the bare-name flatten with W3056 (`stmt_main.rs` warns them ignored, `gather_auto_block_locals` admits no fork span), so beside a module `x` the fork writes the module's (fl_ctl `inner=000000aa outer=000000aa`, fl_bits run-time `$bits` `r=01`; iverilog, sv2v → iverilog and verilator `inner=aa outer=11111111`, `ff`)
* under a timing control the same since §4.5.611 (fl_d)
* 3 oracles
* OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (1), the block-local flatten); the fix is that row's plan

#### `deferred-assert-block` — a declaring block in a deferred assertion's action is not hoisted · **OPEN**
* A declaring block in a procedural deferred assertion's action (`assert #0 (c) else begin logic [7:0] x; … end`) is accepted and not hoisted (`block_local::for_each_nested_stmt` does not enter assertion actions): its writes land on the module's `x` (x_dassert_ctl `inner=000000aa outer=000000aa`; verilator `inner=aa outer=11111111`; IEEE 1800-2017 §16.4 allows each action of a deferred assertion one subroutine call; iverilog rejects `assert #0`, sv2v drops it)
* oracles: verilator + hand-IEEE
* status: OPEN

#### `pkg-task-sibling-call` — a package task's call of a sibling package task is not injected with it · **OPEN**
* A package task's call of a sibling package TASK is not injected with it: `import p::a;` where `a` calls `b` is E3010 `call to undeclared task b` (cc8), and beside a module task `b` it runs the module's (cc1, cc9 `b=mod`; iverilog, sv2v → iverilog and verilator `b=pkg`)
* from a header-less `always` the same is tr10 (E3010) and tr38 (one pass, W3056, no output), iverilog = sv2v = verilator `T 5 1 / T 10 2 / T 15 3` on both
* a sibling function is injected, also from a timing control's body since §4.5.613
* 3 oracles
* OPEN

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

#### `inlined-body-free-name` — a routine body lowered in the calling block binds a same-named local · **OPEN**
* A static task's (or `function void`'s), a package routine's (static or automatic, task or function) and a `let`'s body is lowered inside the calling block, so a free name it shares with a block-local of that block binds the local: b7_plain `a=9`, b7d_plain (`#(z)`) `a=2`, b7w_plain (the task writes `z`) `b=7 mz=5`, b7n_plain, b7g (`always @(posedge clk) begin int z;`), b6_plain (an imported package variable `pv=5 a=9`), r8_plain / r8a_plain / r8f_plain (a package task, automatic task or function reading a name its package imports, `a=9`), l2_plain / l1b_plain (a `let`, `a=9`)
* oracles: iverilog, sv2v → iverilog and verilator `a=5`, `a=5`, `b=9 mz=7`, `a=5`, verilator alone `a=5` for `let`.
* Allow-listed as non-capturing for their own body (rounds 5–6, every free-name kind): a module `automatic` task, a module non-void function, a module static task reached only through an `automatic` task, a hierarchical call into a child or an interface.
* Under a timing control the local is E3009 since §4.5.611 wherever its block reaches — by name mention, closed through every routine including the allow-listed ones — a callable that is not allow-listed (module static task, package routine, `let`, class, sequence, property, covergroup) whose definition names it
* the message gives the call path (P1 of round 5's review: b7, b7d, b7w, b7f, b17, b19, b22; F1 / F2 of round 6's: r8, r8a, r8f, r8c, r8x, r8d, r8w, l1, l1b, l2, l3).
* Fail-closed, so names that happened to read right are refused too: K_enum, K_genvar, b8, b8e, b9, K_range_only, K_hier_first_seg
* a package routine's own package variable (L9, A12, b16)
* a `let` reached through an allow-listed lane (A6, A7, A8, l4)
* the round-7 differential review's package and `let` idioms (NOTE 2): a package routine's formal or own local named like the local (p01, p02, p02c, p03), the package's own variable (p01c), a `let` formal (p04) — PRE loud on each except p01c, p01u and p07b (PRE wrong)
* ruled (main): p07a, right before the row only by accident (twin p07b `modi=4`, oracles `modi=2`).
* The path the message prints is a chain of names, each mentioned in the text before it, not a proven call (p05, p06c, p08e).
* Over-refused as well, and refused on PRE too: a local named like a name the static task declares itself (diff lens round 6 NOTE 1: i02, i02a, i02n, i02t, i02u, i02v, i02y, i11, i11t, c6, c6t, c6u, c6v, c6w, c6x) — §5.2 row 72b.
* B stage (§5.2 row 72b)
* 3 oracles (verilator for `let`)
* note (Q-PKGBLKLEAK): so does one where a static task reads a name that a nested scope of the module declares too, or a package's routine a name it imports and another scope declares (`static_task_reads_a_module_variable`, `unit_constant_in_a_generate`, `package_task_reads_an_import`)
* status: OPEN

#### `static-task-arg-subst` — a static task substitutes an input over its whole body, locals included · **OPEN (part)**
* A static task binds an input argument by substitution over its whole body, so a block-local of the argument's name reads and writes the argument (pk10_ctl `a=7`, pk11_ctl `g=257`, pk14_ctl package task, pk17_ctl generate-block task; iverilog, sv2v → iverilog and verilator `a=3`, `g=16`; `inline_task.rs` `subst`)
* an `automatic` task's block-local named like an input argument shares its slot (pk12_ctl `g=16`, oracles `g=0`; pk8_ctl `in=7`, oracles `0`)
* 3 oracles
* closed in part (batch 10, Q-PKGBLKLEAK): a block's variable of an argument's name has a name of its own where the design's second elaboration is taken, in a module's, a generate block's and a package's task, static or automatic (`task_argument_static`, `_automatic`, `_package`, `_generate`, `_width`: both oracles' lines). What stays is a design that keeps today's answer (§5.2 Q-PKGBLKLEAK). The shapes of the witnesses were written again
* OPEN

#### `static-task-auto-local` — a static task's `automatic` block-local is one copy for every call · **OPEN**
* A static task's `automatic` block-local is one copy for every call: its initializer runs once, at the first call (`inline_task_locals.rs` `first_call`; no per-entry lane for subroutine bodies): lt17_ctl `c=6 7 8`, lt2b_ctl `y=10 10 10`, lt13_ctl package task, lt15_ctl generate-block task (sv2v → iverilog and verilator `6 6 6`, `10 20 30`; iverilog refuses the lifetime), and a read before its write sees the previous call's value (lt11_ctl `c=0 5`, verilator `0 0`)
* the module lane refuses the same shapes (E3009)
* oracles: 2 oracles
* status: OPEN

#### `static-local-runtime-init` — a static task's static local from a run-time value initialises at first call · **OPEN**
* A static task's static block-local initialised from a run-time value (an argument, a module variable) runs the initializer at the first call, not once before time 0 (lt10_ctl `y=10 11 12`, iverilog `0 1 2`; si_mod_ctl `y=50 51`, verilator `10 11`, iverilog `0 1`)
* the frame lane's twin runs it at each call (rec_si_ctl `y=20 10 0`, iverilog `0 1 2`; the HELD line `frame_static_init_t0_safe` below)
* 2 oracles
* OPEN

#### `pkg-local-drops-const` — a package routine's block-local named like a package constant hides it · **OPEN (part)**
* A package routine's block-local named like one of its package's constants drops that constant for the whole body (`pkg_body_scope::rtn_declared_names` is routine-wide, the skip set of `push_pkg_consts_task`), so the caller's same-named constant answers outside the block (pk16_ctl `c=77`, pk24_ctl `b=2`; iverilog, sv2v → iverilog and verilator `5`)
* 3 oracles
* closed in part (batch 10, Q-PKGBLKLEAK): the package's constant answers outside the block (`package_constant_in_two_routines`: 77 78 -> 5 6), for with the block's variable respelled no name is dropped. What stays is a design that keeps today's answer (§5.2 Q-PKGBLKLEAK)
* OPEN

#### `pkg-task-const-nested` — a package task's constants in nested ranges and events bind the importer's · **OPEN**
* A package task's own constant read in a nested block's declaration range (pk32_none `b=2`) or in an event expression (pk39_none `@(pv[C])` `a=4`), and a constant its package imports (pk30_none `b=2`), bind the importing module's same-named constant
* iverilog, sv2v → iverilog and verilator `b=5`, `a=2`, `b=5`
* 3 oracles
* OPEN

#### `auto-local-input-slot` — an `automatic` task's block-local named like an input shares its slot · **OPEN (part)**
* symptom: An `automatic` task's block-local named like an INPUT argument shares the argument's slot, and a delay, event or `iff` expression outside the block that reads the argument sees the block's write (the no-timing twin k20c of k20 `repeat (2) #(k) begin int k; k = 20; … end`, whose PRE value is `t=23` where iverilog, sv2v → iverilog and verilator print `t=6`; k10 `iff k > 0` `cnt=1`, verilator `cnt=2`; the timing-body forms are E3009 since §4.5.611): `check_block_local_scope_leaks` walks statements, not timing-control expressions — extend it there (§5.2 row 72b, c4)
* oracles: 3 oracles
* closed in part (batch 10, Q-PKGBLKLEAK): a delay after the block reads the argument (`task_delay_after_the_block`: 20 -> 3, both oracles 3). What stays is a design that keeps today's answer (§5.2 Q-PKGBLKLEAK)
* status: OPEN

#### `local-hides-hier-census` — a block-local named like a module variable hides it from the width census · **OPEN**
* A block-local named like a module variable makes `expr_size_hier`'s census decline the name, and a parent's `16'(u.hs * q8)` takes the 32-bit fallback (hs1_ctl, hs2_ctl, hs3: `0000xx20`, all three `00000120`)
* a local under a timing control is not counted since §4.5.611 (hs2 stays `00000120`)
* 3 oracles
* OPEN

#### `shared-flat-local-net` — two blocks' same-named locals share one flattened net · **OPEN**
* Two blocks' same-named locals sharing one flattened net: a `$strobe` / `$monitor` read of one shows the other block's later write (s01c `a=bb`, s02c an extra `m=02`; iverilog, sv2v → iverilog and verilator `a=aa`, `m=01`)
* refused since §4.5.611 where every block on the net is under a timing control (each was E3010 before)
* a pair with a plain block or a process's top block keeps the old behaviour (p23 `s=99`, p24 `w=7`, p25 `a=bb`; all three `s=7`, `w=99`, `a=aa`)
* 3 oracles
* OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (1), the block-local flatten); the fix is that row's plan

#### `fork-auto-local-respawn` — an `automatic` local in a respawned `fork … join_none` arm shares one net · **OPEN**
* An `automatic` block-local in a `fork … join_none` arm that a loop or an `always` spawns again while an earlier one is live shares one net (a06c `x=2 x=2`, verilator `x=1 x=2`; iverilog refuses the lifetime)
* refused since §4.5.611 under a timing control where the arm's block can wait and no `wait fork` follows the fork in its statement list
* open for the plain block
* verilator
* OPEN

#### `blk-scope-name-leak` — a shadowing block-local's internal scope name shows in waves and diagnostics · **OPEN**
* A shadowing block-local's internal `$blk$<n>` scope names its waveform scope (`$scope module $blk$110` where iverilog writes `begin nm`) and an elaboration diagnostic's `[in …]` frame
* `%m` drops it since §4.5.611
* iverilog
* OPEN

#### `do-while-parsed-twice` — a `do … while` body is parsed twice · **OPEN**
* A `do … while` body is parsed twice (`hdl-parser` `parse_do_while` clones it with one span), so a body whose local shadows a module variable is E3009 `redeclared (duplicate declaration)` (dw01, dw06, dw08, and under a timing control dw05, which ran right by accident before §4.5.611 and is refused now) and another body takes a wrong value (dw09 before §4.5.611)
* 3 oracles
* OPEN

#### `pkg-intra-assign-delay` — a package routine's intra-assignment delay binds the caller's names · **OPEN**
* A package routine's intra-assignment delay or event (`o = #(k(1)) 7;`, `g <= #(k(1)) 7;`) is not walked by `collect_callee_stmt`, so `k` binds the caller's (g04 `r=0`, iverilog and verilator `r=7`; with no module `k` E3010)
* 2 oracles
* OPEN

#### `pkg-body-const-unhooked` — the constant domain in a package body is unhooked · **BLOCKED**
* The constant domain in a package body is unhooked (`lookup_scoped` + nine `params` twins; rv561_pkc `P=0000eeee`, iverilog, verilator, sv2v `P=01230123`)
* §4.5.589's prototype measured a strict body lookup: it loses the caller's `$unit` copy (ib1b `P=a5` → E3009) and opens 🆕 AE's 0 (ae8 E3009 → `P=00000000`, oracles `P=xxxxxxxx`)
* a name count in package function text waits on it too (Pkf_cntE `pf = ((PC ? PX: {PN{1'b1}}) == 8'hFC);` `L=0`, iverilog, sv2v, verilator `L=1`): §4.5.594's count arm resolved `PN` through the calling module's scopes (Pkf_cnt, beside a module `PN = 16`: `L=1` → `L=0`)
* witness (BIND-2 plan F3, a candidate: whether rv561_pkc takes the same route is not checked): g3b `package p; localparam logic [3:0] C = 4'd3; function automatic int g(input int a); return {C, 4'h1} + a; endfunction endpackage` beside a module `localparam logic [7:0] C = 8'hFF;`, `P = p::g(0)`: PRE `A P=241`
* g3b: iverilog `A P=49`; verilator lint accepts, its value not run; the plan's lane L3 at `const_fn.rs:939-947`: an env-only name has no `envw` entry, so the concat operand falls to `lookup_scoped` (pinned as PRE prints, `frame_pins.rs`)
* status: BLOCKED (🆕 AF, 🆕 AE)

#### `pkg-const-whole-write` — a whole-name write to a package constant in its function is accepted · **OPEN**
* A whole-name write to a package constant in its function is accepted
* 2 oracles
* witness (BIND-2 plan F1): c18 `package p; localparam logic [3:0] C = 3; function automatic int g(input int a); C = C + a; return C; endfunction endpackage` `localparam int P = p::g(10);`: PRE `A P=13` rc 0; g7 (the same write, then `C[0] = 1'b0;`) is E3009
* c18: iverilog ```t.sv:3: error: Could not find variable ``C'' in ``p.g''```, verilator `%Error: t.sv:3:42: Storing to parameter variable 'C' in a context that is determined only at runtime`
* the plan's lane L3 (W8 seeds `env`, W12 has no declared target); pinned as PRE prints (`frame_pins.rs` c18), PRE = POST
* OPEN

#### `imported-routine-free-name` — a free name in an imported package routine binds the caller's net · **OPEN**
* A free name in an imported package routine binds the caller's net
* 2 oracles
* OPEN

#### `scoped-call-leak-gate` — a scoped package call skips the block-local scope-leak gate · **BLOCKED**
* Scoped `pk::g` skips the block-local scope-leak gate
* note (batch 10, Q-PKGBLKLEAK): the two silent answers of this spelling are the outer local's now: `scoped_call_nested_scope_leak_reads_the_outer_local` Z=14 -> 7, `inner_decl_referenced_inside_its_block_scoped_lane_reads_the_outer_local` Z=1 -> 7, both oracles 7. The module and the import twin stay E3009
* status: BLOCKED (binding-resolved scope, §4.5.490)

#### `inline-fold-context-name` — the inline-fold lane takes §11.6.1 context by name · **BLOCKED**
* The inline-fold lane takes §11.6.1 context by name (`inline_fn.rs` `scope.dims`)
* status: BLOCKED (binding-resolved geometry)

#### `inline-fn-callsite-bind` — an inlined function body binds unbound names where the call is · **OPEN**
* An inlined function body binds every name that reaches the fold unbound where the CALL is (`inline_fn.rs` `reduce_function_body`: a formal is bound for the whole body, a local only from its first assignment, block-locals share one flat name space, and every declaration range folds in the caller's window), so a generate block, a caller's named block or the module answers instead of the declaring scope, whole-write lane, PRE and §4.5.615 alike: a free name (c49 `h = K` under `g: localparam K = 3`: `z=0011`, iverilog, sv2v → iverilog and verilator `z=0001`)
* a local read before its first assignment (q3c_twin `f = {a, t}` with a module `wire t`: `y=01101010`, iverilog and sv2v → iverilog `0110xxxx`, verilator `01100000`)
* a block-local in a sibling block (q3q_twin: `y=01100110`, iverilog and sv2v → iverilog `xxxx0110`, verilator `00000110`)
* a block-local shadowing a formal (q3r_twin: `y=01100110`, iverilog and sv2v → iverilog `0110xxxx`, verilator `01100000`)
* a block-local name read after its block (q3t_twin: `y=01100110`, all three `01101001`)
* a local's range naming a module constant called under a generate block that redeclares it (q3v_twin: `w=ff`, all three `w=0f`) and the return range likewise (c53: `z=00000011`, all three `00001011`)
* witness: and an imported package function's part-select read bound folds the importing module's constant (c48: `a[K+1:0]` `z=1111`, all three `0111`).
* witness: a package function's local range folds the caller's constant of the same name: ds_body `package q; localparam logic Q = 1'b1; function automatic int h(input int a); logic [(4'd9 / Q):0] t; t = '1; return $bits(t) + a; endfunction endpackage` in `module top; localparam logic Q = 1'b0; int v; initial begin v = q::h(0); $display("A v=%0d", v); $finish; end endmodule`: PRE d59629fa `A v=1`, iverilog and verilator `A v=10`
* the same for a formal's range and a return range (ds_formal `A v=1`, iverilog and verilator `A v=10`; ds_ret4 `A v=1`, both `A v=1023`) and through a constant call (ds2p_d, r07, k3x4)
* note: elaborate's declaring-scope window (`decl_win`) is armed only for owned package routines (`elaborate/src/decl_scope.rs:142-150`), and IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529–33533) resolves the name in the declaring scope
* note: Q-VALRULES fix (d) kept PRE's values here (§4.5.636), and a refusal S1v adds is raised only where the declaring scope is the fold's scope (§5.2 Q-PARAM2STATE)
* evidence: §4.5.615's select-write merge does not widen it: a select-writing body is refused unless every name it or its declarations resolve is declared by the body and bound before it is read (`inline_ret_select.rs` `body_binding_hazard`, the literal return-range rule; row-25 lens r1 B1/B2)
* oracles: 3 oracles
* witness (2026-11-09, local run log F-N8): the caller-scope fold also gives PRE false causes: f01_unit_lp_shadow (`$unit` `localparam int Q = 1; localparam logic [(8/Q):0] P = 0;`, module `localparam int Q = 0;`, `$bits(P)`)
  * PRE ``t.sv:2:19: error[VITA-E3009] E-ELAB-UNSUPPORTED: undefined name `Q` is not allowed in a constant range bound [in top]``; iverilog `A bp=9`, sv2v `A bp=x`, verilator `A bp=9`
* witness: f04_mod_fn_at_net (a module function with a local `logic [(8/Q):0] t`, called from generate block g with `Q = 0` in `logic [f-1:0] w;`) PRE `t.sv:6:12: error[VITA-E3009] E-ELAB-UNSUPPORTED: a function call that does not fold to a constant is not allowed in a constant range bound (…) [in top.g]`; iverilog = sv2v = verilator `A bw=9`
* witness: f05_unit_fn_at_net, f06_unit_fn_at_lp (a `$unit` function in a net's range and a localparam's) and f07_pkg_fn_at_net (`q::h`) PRE the same text at t.sv:5:10, t.sv:5:21 and t.sv:4:10 `[in top]`; iverilog and verilator `A bw=9` / `A bp=9` / `A bw=9`, sv2v `x` on f05 and f06, `A bw=9` on f07
* page cells (2026-11-09, row 46 plan F4): entropy_src keeps 2 E3009 from a package routine's locals, `prim_mubi_pkg.sv:114:12` `undefined name MuBi4Width` … `[in entropy_src.u_entropy_src_core.$func$prim_mubi_pkg::mubi4_and]` and `:88:12` the same for mubi4_or
* note: so the 16 prim_mubi local hunks stay in the row-9 overlay until this lands (only entropy_src needs them)
* status: OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (3), the caller-prefix binding of an inlined routine); the fix is that row's plan

#### `explicit-import-own-const` — an explicitly imported function's range naming its package constant is E3009 · **OPEN**
* An explicit `import p::f;` whose formal or local range names `p`'s own constant, called from a module that does not declare that name, is E3009 `undefined name W is not allowed in a constant range bound [in top]` (row-25 lens r2 p10 select-write body, its whole-write twin p10_twin_whole: iverilog, sv2v → iverilog and verilator `y=cf`; PRE, §4.5.615 alike)
* the wildcard `import p::*;` (p11) runs right (`y=cf`)
* the range folds where the call is and the declaration window corrects only a name the caller also resolves (`decl_scope.rs` corrections-only split)
* 3 oracles
* OPEN

#### `local-shadow-formal-after` — a block-local shadowing a formal is read after its block · **OPEN (part)**
* A block-local shadowing a formal is read after its block
* 2 oracles
* closed in part (batch 10, Q-PKGBLKLEAK): a package's routine reads the formal (`named_like_a_formal`, `formal_never_used`: 5 5 before, both oracles 300 300). A module's stays the E3009 of the block-local gate
* OPEN

#### `static-shadow-auto-span` — a static shadow pair beside an `automatic` span keeps the old flatten · **OPEN**
* A static shadow pair beside an `automatic` span keeps the old flatten (`compute_scoped_block_locals`)
* verilator
* OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (1), the block-local flatten); the fix is that row's plan

#### `const-domain-shadow` — the constant domain is not shadow-aware · **OPEN**
* The constant domain is not shadow-aware (`const_eval.rs` → `walk_scopes(params)`)
* 2 oracles
* OPEN

#### `static-frame-init-formal` — a static frame local initialised from a formal runs per call · **HELD**
* A static frame local initialised from a formal runs per call (`frame_static_init_t0_safe`)
* iverilog
* HELD

#### `static-frame-init-net` — a static frame local initialised from a module net is not kept across calls · **OPEN**
* A static frame local initialised from a module net is not retained across calls
* 2 oracles
* OPEN

#### `pkg-static-local-copies` — a package routine's static local is copied per importing scope · **OPEN**
* A package routine's static local is copied per importing scope (`apply_import_routines`)
* one design-wide frame
* 2 oracles
* OPEN

#### `static-fn-return-read` — a static function reading its own return variable first returns 0 · **OPEN**
* A static function reading its own return variable first returns 0 (§13.4.1)
* 2 oracles
* OPEN

#### `method-sibling-locals` — a class method's same-named sibling block-locals are E3010 · **OPEN**
* A class method's same-named sibling block-locals are E3010 (`classes.rs`)
* 2 oracles
* OPEN

#### `param-net-same-name` — a parameter and a net of one name are accepted · **OPEN**
* A parameter and net of one name are accepted (`block_local_shadows_param.rs`)
* 2 oracles
* OPEN

#### `queue-elem-part-write` — a part-select write into a queue element vanishes · **OPEN**
* A part-select write into a queue element vanishes (`q[0][15:8]`)
* verilator
* OPEN

#### `typedef-dims-reresolve` — a typedef's named dimensions re-resolve at each use · **OPEN**
* A typedef's named dims re-resolve at each use: module, `$unit`, generate and routine scopes → §5.2 row 68, which narrows the line (x.sh.gen `v=3 b=2`, all three `f/4`; x.sh.genst3, x.cat.c564ret / c570bits / c570mem, rv.gen_*, rv.unit_*, rv.coll_src, rv.gencond_shadow, r2.ds_untyped; r2.ds_shl once row 23 has added `<<`)
* a name an enclosing scope binds (r2.ds_encl, r3.encl_gfor, r3.encl_import; u01c, a `$unit` typedef over an imported constant under a module's own `D`: PRE `bits=2`, iverilog and sv2v → iverilog `7`) → §5.2 row 71
* packages → §5.2 row 46 (row-9 R11: `prim_mubi_pkg`'s `typedef enum logic [MuBi4Width-1:0] mubi4_t` as a function formal folds at `t.$func$mp::inv`, where `MuBi4Width` is unbound: E3009 `undefined name MuBi4Width is not allowed in a constant range bound`; iverilog and sv2v → iverilog `A o=0` / `A o=1`; `lc_ctrl_pkg`'s `TxWidth`; first the local alternative, a package typedef's bound folded at its declaration where the package binds every name in it)
* what stays after those rows: a bound the parser's table cannot fold (a constant-function call, `$bits(T)`, a `$unit` constant inside a module, r3.encl_unit) under a later shadow
* a `$unit` typedef cast inside a package, illegal (IEEE 1800-2017 §26.2, ieee1800-2017.txt:35760–35761), is accepted with its width folded by the package's names (`hdl-parser/src/typedefs.rs:13` `simple_typedef_cast` keeps no typedef name; row 33 r3, PLAN4 F2; local run log): x1_ucval `parameter int W = 4; typedef logic [W-1:0] t_t; package r; parameter int unsigned U15 = 15; parameter int unsigned U255 = 255; endpackage package p; parameter int W = 8; parameter int unsigned U = 255; parameter logic [W-1:0] X = t_t'(U); endpackage module t; initial begin #1 $display("R X=%0d", p::X); $finish; end endmodule` PRE (79814020 and main's e0888973) `R X=255`, sv2v → iverilog, verilator and iverilog `R X=15`
* the legal twin where p's own value of the typedef's name binds is §5.2 Q-TYPEOVERVAL
* 2 oracles
* witness (2026-11-09, row 46 plan F1): a package typedef's unpacked named dim read in a package routine, h12 `typedef logic [7:0] a_t [W];` with a local `a_t m;`: PRE `A f=808` (silent), iverilog = sv2v → iverilog = verilator `A f=324`; row 46's page set keeps it PRE (no page form)
* witness (row 46 premise 1, j2e): `$unit` `localparam W = 4; typedef logic [W-1:0] ut; function automatic int ug(ut x); return $bits(x); endfunction` read in a module with `localparam W = 2; ut v;`: PRE `A u=2 v=3` = sv2v, iverilog = verilator `A u=4 v=15` (seen before: Q-VALRULES premise 5 u1–u4, row 68)
* witness (Q-SYMMIX third park F1, local run log): a `$unit` `typedef struct packed { logic [L3 - 5'd1: 0] a; logic [1:0] b; } s_t;` after `module m #(parameter L3 = 4'd15);`, used as `s_t v;` in `module top #(parameter L3 = 4'd7);`: PRE 4d1d84bb rc 0 `A bv=9 ba=7`
  * oracles: iverilog ``t.sv:4: error: Unable to bind parameter `L3' in `$unit'``, verilator ``%Error: t.sv:4:32: Can't find definition of variable: 'L3'``
  * with module m removed from before the typedef (v5_unit_noleak) PRE rc 1 at the typedef, ``error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected struct member width must be a named integer type or a constant-literal range in v1...``
  * note: `self.overridable_params.clear;` is in `parse_module_like` (`hdl-parser/src/module_items.rs:412`, `:383`) and `names_an_overridable` reads the set (`hdl-parser/src/sym_struct.rs:146`); that m's names reach the typedef through it is REVIEW-ONLY (not measured)
* witness (rows 68 + 23 grounding, local run log): package p's `typedef logic [M:L] o_t;` over q's `localparam logic [(1 ? 3: 2):0] L = (16 | 0);`, which has no parse-time value, read in a module with `localparam int L = 7;`: PRE 4d1d84bb rc 0 `V x=0000000000000 b=13 lo=7 hi=19`
  * oracles: iverilog and verilator `V x=00000000000000001100 b=20 lo=0 hi=19`
  * the package twin leaves such a name as written (`hdl-parser/src/packed_md.rs:146-147`, "A name with no parser-time value stays as written."), so it binds in the importer
  * c_pkg_twin_decoy_dec: PRE `A b=16`, iverilog and verilator `A b=18`; with no L in the importer PRE rc 1 ``undefined name `L` is not allowed in a constant range bound``, both oracles run
* witness (row 23's premise judge 2, local run log): a `$unit` `typedef logic [N-1:0] t_t;` (N = 4) read as `localparam int Y = $bits(t_t);` in package p, whose own N is 16: PRE 4d1d84bb rc 0 `A b=16 y=16`
  * oracles: iverilog and verilator `A b=4 y=4` (the `$bits` twin of x1_ucval's cast above)
* candidate, one oracle, no direction claimed (row 23's re-entry grounding, local run log): a `$unit` `localparam X = 4;` and `typedef logic [X+3:0][1:0] m_t;`, and in package p `localparam int X = 2;`, `localparam m_t P = '0;`, `localparam int N = $left(P) * 1;` and a member `logic [N:0] a;`, `$display("A b=%0d n=%0d", $bits(v), p::N)`: PRE cdf0c457 rc 0 `A b=6 n=5`
  * oracles: verilator `A b=8 n=7`; iverilog rc 134 `t.sv:5: assert: netmisc.cc:1860: failed assertion packed_dims.size == 1`
  * the md dim query hook (`hdl-parser/src/expr_primary.rs:140`) answers `$left(P)` with the `$unit` typedef's bound `X+3`, which then binds p's X
  * q3_md_td_carry_add beside it (`$left(P) ** 1`): PRE rc 1 E2002 at `t.sv:7:27`, the same two oracle lines (§5.2 23, the 2026-11-16 re-entry)
* status: OPEN (§5.2 rows 68, 71, 46)

#### `modport-import-name` — a `modport` named like an imported symbol is accepted · **SPLIT**
* A `modport` named like an imported symbol is accepted
* SPLIT

#### `call-block-label-routine` — a call naming a nested block label that is also a routine is silent · **OPEN**
* A call naming a nested block label that is also a routine is silent
* 2 oracles
* OPEN

#### `type-param-beside-wire` — `parameter type T` beside `wire T` is accepted · **HELD**
* `parameter type T` beside `wire T` is accepted (one oracle, one diagnosis)
* HELD

#### `pkg-pairs-unmeasured` — package typedef, class and enum-label pairs against non-routines, unmeasured · **RECORD**
* Package typedef / class / enum-label pairs vs non-routines are unmeasured
* RECORD

#### `typedef-enum-refusals` — typedef and enum-label refusals rest on one oracle · **RECORD**
* Typedef × enum-label refusals rest on verilator alone
* RECORD

#### `zero-width-part-select` — a width-0 indexed part-select is accepted · **RECORD**
* A width-0 indexed part-select is accepted (iverilog rejects)
* RECORD

#### `string-key-funnel` — a string-keyed associative index skips the §6.16 funnel · **OPEN**
* A string-keyed assoc index skips the §6.16 funnel (`to_sv_string_bytes`)
* verilator
* OPEN

#### `fn-block-named-instance` — a function-local block named like an instance loses to the instance · **OPEN**
* A function-local block `u` beside instance `u`: `u.lv` binds the instance (`census_item`)
* iverilog + §23.8
* OPEN

#### `import-ambiguity-adjacency` — import ambiguity follows adjacency, not the reference's position · **OPEN**
* Import ambiguity follows adjacency, not the reference's position (§4.5.591: `package.rs` `wildcard_prior`, `imports_adjacent`, `scope_item_starts`): two wildcard imports of one name with any item of the scope between them keep their pre-§4.5.591 binding, so a reference after the second binds the first package's where iverilog and sv2v refuse (n04 `import pa::*; wire w; import pb::*;` `n04 P=3`; iverilog `Ambiguous use of 'P'. It is exported by both 'pa' and by 'pb'.`, sv2v `identifier "P" ambiguously refers to the definitions in any of pa, pb`), two ≤64-bit constants with a reference between are E3010 where all three oracles answer the first (c25, oracles `rn A=3 P=3`), and in a package body the later package wins (c07 `pr A=3 B=5`, c32 `pnw A=3 B=9`, D24 `d24 Z=3 Y=5`; 3 oracles `B=3`, `B=3`, `Y=3`)
* fix: bind a wildcard name at its first reference (§26.3) and refuse a reference after a second offer
* pins `import_one_binding_per_key.rs` `known_wrong_an_unrelated_item_between_two_wildcard_imports`, `known_wrong_a_package_reference_between_two_wildcard_imports`
* oracles: 3 oracles
* status: OPEN

#### `unit-module-import-scope` — `$unit` imports and a module's imports are one import scope · **OPEN**
* `$unit` imports and a module's imports are one import scope (`instance.rs` import loop: one `wc_origin` / `explicit_imports` over the unit's imports and the module's; `ImportSite::Unit` is recorded, not scoped), so a module import does not shadow a `$unit` one (§26.3): a module explicit narrow under a `$unit` explicit wide reads the wide (Icue_wn `P=18446744073709551625 K=18446744073709551625 b=32`, 3 oracles `P=3 K=3 b=32`; also 🆕 U's), a module explicit variable under one keeps it (c40 `uv W=18446744073709551625 b=8`, iverilog and sv2v `uv W=5 b=8`), a `$unit` wildcard and a module wildcard offering one name leave it unbound (Icuw_nn E3010, 3 oracles `cuwnn P=5 K=5`; Icuw_nw, Icuw_wn, n11–n14 E3010 since §4.5.591, PRE bound the `$unit` package's; 3 oracles the module's, n12 `P=18446744073709551625`), and two `$unit` explicit imports of one name are not refused (Icuee `cuee P=5`; iverilog and sv2v refuse)
* oracles: 3 oracles
* status: OPEN

#### `wildcard-string-candidate` — a wildcard string or real package constant is no import candidate · **OPEN**
* A wildcard string or real package constant is no import candidate (`apply_import_consts` writes no `str_param_raw` / `real_param_val`; §3 ⑨), so another wildcard's integral constant of that name binds without the §26.3 ambiguity (Iasn, Iarn `P=3`; c04 `sa P=5`, c05 `ra P=5`; iverilog `Ambiguous use of 'P'. It is exported by both 'pa' and by 'pb'.`, sv2v `identifier "P" ambiguously refers to the definitions in any of pa, pb`)
* record the candidate in `wc_origin`
* 2 oracles
* OPEN

#### `explicit-import-conflict` — two explicit imports of one type or function name take the second · **OPEN**
* Two explicit imports of one type or function name from two packages take the second in silence (D19 `import pa::t; import pb::t;` `d19 b=8`, D20 `d20 f=5`; iverilog `'t' has already been imported into this scope from package 'pa'.`, sv2v `import of pb::t conflicts with prior import of pa::t`; verilator the first, `b=4`, `f=3`)
* §4.5.591 refuses only a name that carries a value (`package.rs` `offers_value`)
* 2 oracles
* OPEN

#### `iterator-param-range` — an array-method iterator is read through a same-named parameter's range · **OPEN**
* An array-method iterator is read through a same-named parameter's range (`param_sel_range`)
* verilator
* OPEN

#### `gen-real-param-shadow` — a generate `real` parameter does not shadow an outer integral one · **BLOCKED**
* A generate `real` parameter does not shadow an outer integral one
* witness (BIND-1 plan F-b): p16_meta_walk_real_twin `localparam logic [3:0] N = 4'd7;` and in `g` `localparam real N = 20; logic [N-1:0] w;` printing `$bits(N), $bits(w), N`: PRE `A 4 4 20.000000`, the value from the inner twin and the type from the outer key (META-WALK, §5.2 BIND-1)
* p16: iverilog `A 1 20 20.000000`, verilator `%Error: t.sv:5:13: Value too wide for 32-bits expected in this context 19.0`; pinned as PRE prints (`bind_pins.rs`)
* witness (batch 4 lens-diff S3, S4): b04_real_shadow_int_range `localparam int R = 4;` and in `g` `localparam real R = 2.6; logic [R:0] x;`: PRE = POST `A bx=5`; b33_real_shadow_wide_bits, a generate `real R = 0.5` over an outer 100-bit `R`: `A 100 0.500000`
* b04: iverilog and sv2v → iverilog `A bx=4`, verilator `%Error: t.sv:5:12: Value too wide for 32-bits expected in this context 2.6000000000000001`; b33: iverilog `A 1 0.500000`, verilator `A 64 0.500000`, sv2v `error: Invalid data type for $bits.`
* status: BLOCKED (declaring-scope fold, §4.5.562)

#### `gen-param-later-walk` — a later generate walk reads a parameter declared after its reference · **OPEN**
* A walk after Nets reads a generate-scope parameter declared after the reference at the previous walk's binding (`generate.rs` `(_, ModuleItem::Param)`: bound at its position in every `GenPhase` walk, never unbound), where IEEE 1800-2017 §26.3 and the Nets walk read the outer object: N2 `K=8 bits=4 w=15` (the Nets-walk width is right, the later read is not), B1 `bits=4 t=15 K=8`, Q65 `P=11 bits=3`, P1c `K=8 v=8` / `top.gb.u P=8`, W2 `K=10000000000000007`, Z0b `l2 X=2`, SN7 `P=9`
* iverilog `K=4 bits=4 w=15`, `bits=4 t=15 K=4`, `P=2 bits=3`, `K=4 v=4` / `P=4`, `K=05`, `l2 X=1`, `P=1`
* with no outer object the read is accepted where iverilog refuses (Z5a `K=8`, Z5b `P=8`, Z5c `v=8`, Z5d `w=8`; iverilog `Unable to bind`), and an instance override reads the later name and steers the child's arm (DO02 `@two top.g.u.a bits=8`, iverilog `@one top.g.u.b bits=4`)
* fix: restore each generate level's own parameter keys at its entry in every walk after Nets (module-region keys only where the pre-Nets entry was empty: V24s keeps an import), which also makes every walk decide as Nets does (🆕 V)
* a decision it moves can reach 🆕 AE's 0 (Z1g), so it obeys §5.2's 4-state rule
* must stay: Z5i, Z5j hierarchical reads (all three `K=5`)
* oracles: iverilog + hand-IEEE (sv2v and verilator bind scope-wide: "Oracle splits")
* witness (batch 10's S5a differential review, lens-d P4; three oracle answers, not ruled): kh36 (a 72-bit `W` at the module and in `g` a later 8-bit `localparam W` after block `h`'s `localparam logic [71:0] X = W ^ 72'h1`): main (`132563c1`) = pre (`9fdcdba7`) `ab00000000000000cc xx cc` / `11` (the initializer reads the outer `W`, `W[71:64]` the inner), iverilog `11` / `ab00000000000000cc ab cc`, verilator `000000000000000010 11 10` / `11`; kh27 (`if (P == 2)` before a later `localparam int P = 3` in the block): vita = verilator `not`, iverilog `two`; kh28 (`logic [P-1:0] w;` before `localparam int P = 5`): vita = iverilog `2 5`, verilator `5 5`
* status: OPEN

#### `generate-param-overridable` — a generate-block parameter is treated as overridable · **RECORD**
* a generate-block `parameter` (type and value) is treated as overridable (`hdl-parser/src/type_params.rs:170–172` `overridable`, `params.rs:847–848` `non_overridable`) where IEEE 1800-2017 §6.20.4 (ieee1800-2017.txt:5256–5262) makes it a localparam
* no override reaches one on PRE (named `#(.N(5))` E3002 = the oracles' errors; `defparam u.g.N` E3009 where iverilog says "Cannot override parameter"; local run log*), and for a type it only picks the lowering (the carrier is right where the P5 stand-in is wrong: plan/c/o5a)
* what the value predicate feeds (`const_locals`) is unmeasured
* no output change measured
* RECORD

#### `const-fn-local-unbound-width` — a header default's constant function sizes a local by an unbound body localparam · **OPEN**
* symptom: a header parameter default that calls a body constant function whose local is sized by a body localparam folds the local's width before the localparam binds, silently: the value reads as a 1-bit one
* cause: elaborate fills `const_func_table` from the body's functions (`elaborate/src/instance.rs:537-542`) before `bind_params` (`:656`), and the constant-function evaluator sizes a local from its declared type (`const_fn.rs:1107` `bind_const_decl`)
* cause: a local whose width does not fold is taken silently as width 0, so `'1` reads 1
* note: the same evaluator reads a missing width as a value at `const_fn.rs:1484` and `:1674` (`unwrap_or((0, false))`, §5.2 Q-VALRULES note for (b)), and which reader j4r takes is not traced
* witness: j4r_pre_ctl_body_lp_after_hdr `module m #(parameter P = f);` `localparam W = 9;` `function automatic integer f; logic [W - 1: 0] x; x = '1; return x; endfunction` `$display("A P=%0d", P);`: PRE vita-main 8c970e9b `A P=1` at exit 0
* oracles: iverilog, sv2v → iverilog and verilator `A P=511`
* note: found by Q-SYMMIX premise round 5, where the minted route moved PRE-right designs onto this default (j4c, j4j, §5.2 Q-SYMMIX)
* note: in the record-first order (owner, 2026-11-09) this entry becomes a §5.2 value row at R7.3, on BIND-2 (the width-0 lane retired: an unfolded local range declines) and VAL-2 (Declined is no value), with its own order fix (`const_func_table` filled at `instance.rs:537-542` before `bind_params` `:656`)
* witness (VAL-2 F1): a local whose range holds a constant-function call, `logic [w(4)-1:0] t; t = a; f = t;` in `f`, `localparam int P = f(300);` PRE d5ac3b05 `A p=300` rc 0 (w0_local; the formal twin w0_formal the same), with `[3:0]` `A p=12`: the range declines and `const_fn.rs:1179` / `:1369` read width 0; oracles not run
* witness (BIND-2 plan F6): g1b `logic [w(4)-1:0] t = 5; t = a; f = t;`, `f(300)`: PRE `A P=300`, iverilog `A P=12`; c30, c31 and c34 the same lane, oracles not run (by hand 15, 15, 255)
* witness (BIND-2b k9, k10, `frame_pins.rs`): a local sized `[g(8)-1:0]` / `[g(4)-1:0]` beside a module localparam of its name, as a concat operand: PRE = POST E3009 rc 1 where iverilog prints `A P=01` / `A P=21` (verilator lint only): the read declines, never falling to the module parameter
* note: IEEE 1800-2017 §13.4.3: "Constant functions shall not themselves use constant functions in any context requiring a constant expression."
* note: so the VAL-2 F1 witness and the BIND-2 lane's c02, g1b and c03 (`logic [w(4)-1:0]`), and k9, k10, size a local by a constant function: sources that clause forbids, so iverilog's value there is not IEEE's answer (batch 4 lens-sound N-S4c)
* note: no-oracle, f48_fn_in_gen_scope_shadow (batch 4 lens-diff): a constant function declared in a generate block, called there: PRE = POST E3009 + E3010 rc 1, = verilator `%Error: t.sv:5:28: Constant function may not be declared under generate (IEEE 1800-2023 13.4.3)`; iverilog and sv2v fold `A P=21`
* note: §13.4.3's line before it: "Constant functions shall not be declared inside a generate block (see Clause 27)."
* note (Q-PKGBLKLEAK): with this defect in one of its constant calls a design keeps the block leak as well (`x_elsewhere`, `range_by_package_constant`)
* status: OPEN

#### `const-fn-variable-past-64-bits` — a constant function's unsigned variable wider than 64 bits holds a negative value as itself · **OPEN**
* symptom: a local, formal or return of a constant function that is unsigned and wider than 64 bits keeps a negative value, for the interpreter's container has 64 bits; a value from 0 to 2^63-1 is right
* witness: `logic [64:0] x; x = n; return x > 5;` called with -3 is 0, both oracles 1; `logic [69:0] x; x = n; x = x - 10; return x >> 60;` with 3 is 15, iverilog 1023
* note (Q-PKGBLKLEAK): in the second elaboration of `respell.rs` such a variable has no value (`variable_past_64_bits`, `formal_past_64_bits`, `return_past_64_bits`)
* status: OPEN

#### `inline-fn-no-return-value` — a module's static function that writes no return value folds to 0 in its caller · **OPEN**
* symptom: it is folded into its caller as 0 with W3056 ("X approximated"): `function logic [7:0] f(input int n); int y; y = n; endfunction`, `f(v) + 1` into an `int` is 1
* oracles: iverilog 0; verilator 1 (2-state): one value oracle
* status: OPEN

#### `block-local-kept-in-loop` — a routine's block-local keeps its value from one turn of a loop to the next · **OPEN**
* symptom: `function automatic int f(int n); ... while (i < n) begin int t; t = t + i + 1; s = s + t; i = i + 1; end`, `f(4)` at run time: 20; the interpreter gives the variable its first value at each turn
* oracles: verilator 5.054 10, iverilog 13.0 20: SPLIT; IEEE 1800-2017 §6.21 (ieee1800-2017.txt:5350): automatic variables of a block are "initialized on each entry to the" block, so 10
* a class method with such a variable is refused (E3010: it has no slot, `class_loop_keeps_its_variable`)
* status: OPEN

#### `generated-name-collision` — a generated name a user identifier can spell collides with it · **OPEN**
* symptom: PRE spells generated names in the user identifier space, so a legal design that declares the same simple identifier is refused at exit 1, on 11 of 20 generated-name families
* witness: j6_tpw_1 (a user `T$w` beside type parameter T's carrier) PRE vita-main 8c970e9b rc 1 `` duplicate declaration of type parameter `T`: this `localparam` repeats the `parameter`... `` and a note
  * oracles: iverilog = sv2v → iverilog = verilator `A bv=4 u=9`
* witness: j6_taskarg_1 PRE rc 1 `` net/variable `top.__taskarg_t_x_2` redeclared (duplicate declaration) ``
  * oracles: iverilog = sv2v → iverilog = verilator `A y=5 u=77`
* witness: j6_udp_1 PRE rc 1 `` net/variable `top.g.__p_udp_q_0` redeclared `` and an E3018 line
  * oracles: iverilog = verilator `A q=1`, sv2v a parse error on `primitive`
* census: the 11 colliding families: tpw (`hdl-parser/src/type_params.rs:168`), tpd (`:378`), tpp (`type_param_packed.rs:60`), udp (`udp.rs:483`)
* and in elaborate: sad (`string_array_route.rs:229`), outp (`frames_call/emit.rs:628`), sva (`sva_check.rs:13`, `sva_prop.rs:956`, `cover.rs:96`), clk (`sva_clocking.rs:599`), taskarg (`inline_task.rs:416`), rand (`crv.rs:775`), genblk (`generate.rs:601`, `:657`)
* census: 4 families do not collide (hout, forvar, foreach, grtn), and 5 are not reachable (enum stems and `$__vita_elab_` start with `$`, `__dynsnap_` has no caller, `cp_` / `cross_` are manifest labels)
* note: families filed alone before: §3.b carrier-namespace (tpw, tpd, tpp), §2 🆕 N's `genblk1` collisions, and §2 23, two clocking blocks whose mangled names collide with each other
* note: a spelling no identifier can take exists in the parser: the anonymous member key holds a space (`hdl-parser/src/structs/mod.rs:104-112`)
* note: two paths or more make a CLASS, so it is filed as one entry, and the structure review decides whether it becomes a structural row: one funnel for generated names whose spelling no identifier can take (METHOD)
* note: the owner's decision O1 presented it, not decided
* status: OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (2), a parser-minted or generated name); the fix is that row's plan

#### `gen-param-self-ref-refold` — a generate parameter naming an outer one of its name reads its own value · **OPEN**
* symptom: SILENT as measured: a generate-scope parameter whose value or range names an outer parameter of its own name is re-folded each phase and reads its own earlier value, at rc 0, where iverilog and verilator refuse
* witness: p02_gen_selfref `localparam X = 1;` and in `g` `localparam X = X + 1; logic [X:0] w;` `$display("A X=%0d bw=%0d", X, $bits(w));`: PRE 66617835 `A X=4 bw=3` rc 0
* witness: p18_selfref_range `localparam logic [7:0] P = 8'd5;` and in `g` `localparam logic [P:0] P = 3;`: PRE `A 3 4` rc 0; j10_t2_window_nets2, in `g` `localparam logic [P:0] P = 8'hFF; localparam int Z = P[5:2] + 1;`: PRE `A 255 256 16 17` rc 0, oracles not run
* oracles: p02 iverilog `t.sv:4: error: Recursive parameter reference found involving X.`, verilator `%Error: t.sv:4:16: Variable's initial value is circular: 'X'`
* oracles: p18 iverilog ``t.sv:4: error: Circular type definition found involving `[P:'sd0]`.``, verilator `%Error: t.sv:4:28: Variable's initial value is circular: 'P'`
* note: the range fold of DECL-ORDER runs between the meta write and the value write (`bind_decl`, §5.2 BIND-1); a built mutant that moves it after the value write (M1) moves j09 to E3009
* note: BIND-1 plan F-a and; p02, p18 and j09 are pinned as PRE prints (`bind_pins.rs`); PRE = POST
* status: OPEN

#### `const-fn-range-formal-shadow` — a local's range naming a formal or local reads the module parameter · **OPEN**
* symptom: SILENT as measured: a constant-function local's range that names a formal (c20b) or another local (c38) reads the module parameter of that name, at rc 0, where the oracles refuse
* witness: c20b `localparam int n = 9; function automatic int f(input int n); logic [n-1:0] t; t = '1; return t; endfunction localparam int P = f(4);`: PRE `A P=511` rc 0; without the module `n` PRE is E3009 (c20a)
* oracles: c20b iverilog ``t.sv:3: error: A reference to a net or variable (`n') is not allowed in a constant expression.`` / `Dimensions must be constant.`, verilator `%Error: t.sv:3:49: Expecting expression to be constant, but variable isn't const: 'n'`
* witness: c38_local_shadow_param_in_range `localparam int N = 5;` and in `f` `int N; logic [N-1:0] t; N = 3; t = '1; return t;`, `localparam int P = f(1);`: PRE = POST `A P=31` rc 0 (main's re-run on the frozen binaries)
* oracles: c38 iverilog and sv2v → iverilog ``A reference to a net or variable (`N') is not allowed in a constant expression.`` / `Dimensions must be constant.`, verilator `%Error: t.sv:3:56: Expecting expression to be constant, but variable isn't const: 'N'`
* cause: the plan's lane L8: a local's range folds at module scope, never in the frame; near §2 const-domain-shadow
* note: BIND-2 plan F2, amended by batch 4 lens-diff S2 with the function-local variant; c20b is pinned as PRE prints (`frame_pins.rs`); PRE = POST
* status: OPEN

#### `duplicate-value-name-accepted` — 32 measured same-name pairs holding an enum label or a `typedef` are accepted · **OPEN**
* symptom: rc 0 where both oracles refuse: 32 of the 150 cells of a same-name matrix, one name declared twice in a package body (18), a static function body (7) or a static task body (7)
* IEEE 1800-2017 §3.13, ieee1800-2017.txt:2222: "Within a name space, it shall be illegal to redeclare a name already declared by a prior declaration."
* matrix: kinds L enum label, Pi `localparam int`, Pr `localparam real`, Pg `localparam logic [11:4]`, V variable `logic [7:0]`, T `typedef`, F function, K task; a cell `<ctx>_<first>_<second>`; pk a package body (every ordered pair of the 8 kinds, 64 cells), fn and tk a static function and task body in a module (every ordered pair of L, Pi, Pr, Pg, V, T, 36 cells each)
  * controls mo and if (module and interface body: L_L, L_Pi, Pi_L, L_V, V_L, 5 cells each), fn1 and tk1 (one declaration: L_only, Pi_only, 2 cells each)
* count: the table's accepted-invalid class holds 35 cells (pk 19, fn 8, tk 8); its 3 type / type cells pk_T_T, fn_T_T, tk_T_T are §5.2 Q-TDREDECL's (a pointer), so this entry holds 32 (pk 18, fn 7, tk 7)
* cells, package (18): pk_L_L pk_L_Pi pk_L_Pr pk_L_Pg pk_L_T pk_L_V pk_Pi_L pk_Pr_L pk_Pg_L pk_Pi_T pk_Pr_T pk_Pg_T pk_T_L pk_T_Pi pk_T_Pr pk_T_Pg pk_T_V pk_V_T
* cells, static function body (7): fn_L_L fn_L_T fn_L_V fn_T_L fn_T_V fn_V_L fn_V_T; static task body (7): tk_L_L tk_L_T tk_L_V tk_T_L tk_T_V tk_V_L tk_V_T
* not measured: a routine-body pair holding a `localparam` (27 fn and 27 tk cells): vita refuses a routine-body `localparam` at parse, alone as well (fn1_Pi_only, tk1_Pi_only), ``error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected statement, found keyword 'localparam'`` (§3.b tf-localparam)
* witness: pk_L_L, two `typedef enum logic [7:0] {X = 8'h35}` in p beside `localparam int Z = 7;`, `$display("A %0d", p::Z)`: PRE = POST rc 0 `A 7`; iverilog rc 1 `t.sv:4: error: 'X' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:4:29: Duplicate declaration of enum value: X`
* witness: pk_Pi_L rc 0 `A 7`; iverilog rc 1 `t.sv:4: error: 'X' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:4:29: Duplicate declaration of enum value: X`
* witness: pk_V_T rc 0 `A 7`; iverilog rc 1 `t.sv:4: error: 'X' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:4:23: Unsupported in C: TYPEDEF 'X' has the same name as variable: 'X'`
* witness: fn_L_V (a static function body) rc 0 `A 2`; iverilog rc 1 `t.sv:4: error: 'X' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:3:31: Duplicate declaration of enum value: X`
* witness (outside the matrix; local run log): blk_T_V, a module's `initial begin: b` holding `typedef logic [3:0] X;` then `logic [7:0] X;` and `r = 2;`: PRE = POST rc 0 `A 2`; iverilog rc 2 `t.sv:5: syntax error` / `t.sv:1: error: Syntax error in variable list.`; verilator rc 1 `%Error: t.sv:5:17: Unsupported in C: Variable has same name as TYPEDEF 'X': 'X'`
* witness (outside the matrix; row 23's premise judge 2 J2, local run log): j2_redecl_enum_lit, in package p `localparam int N = 2 ** 2;` then `typedef enum logic [3:0] { N = 8, M } e_t;` and `typedef struct packed { logic [4-1:0] a; } t_t;`, `$display("A b=%0d", $bits(v))` over a `p::t_t v`: PRE 4d1d84bb rc 0 `A b=4`
  * iverilog rc 1 `t.sv:3: error: 'N' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:3:30: Duplicate declaration of enum value: N`
* witness (j2_redecl_enum_after_lit, the enum after the struct typedef): PRE rc 0 `A b=4`; iverilog rc 1 `t.sv:4: error: 'N' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:4:30: Duplicate declaration of enum value: N`
* witness (j2_redecl_typedef_lit, `typedef logic [2:0] N;` in place of the enum): PRE rc 0 `A b=4`; iverilog rc 1 `t.sv:3: error: 'N' has already been declared in this scope.`; verilator rc 1 `%Error: t.sv:3:23: Unsupported in C: TYPEDEF 'N' has the same name as local parameter: 'N'`
  * the matrix's pk_Pi_L and pk_Pi_T pairs with `2 ** 2` as the initializer
* oracle lines over the table's 35, per cell in TABLE.txt: iverilog rc 1 on 26 and rc 2 (`syntax error`) on 9, `has already been declared in this scope.` on 23 and `Type identifier` on the 3 type / type cells; verilator rc 1 on 35, `Duplicate declaration of` on 16 and `Unsupported in C:` on 19
* source (f17a0ff6): the collision walk runs on a package body, driver.rs:781 `self.check_decl_name_collisions(pm, UnitKind::Package);`, and its pair test answers false for every pair with no routine in it, decl_collide.rs:245-247 `if unit == UnitKind::Package && !matches!((ca, cb), (C::Routine, _) | (_, C::Routine)) {` `return false;` `}`
* source: E-DUP-UNIT's text ``package symbol `{}` declared more than once`` is emitted at 3 sites (``git grep -n 'package symbol `' f17a0ff6 -- crates``, count 3), guarded: P after V package.rs:769 `if vars.contains_key(&p.name.name) {`; V after P package.rs:1257 `if param_names.contains(&decl.name.name) {`; L after V package.rs:933 `if vars.contains_key(&l.name.name) {`
* source: V after L is accepted (pk_L_V rc 0 `A 7`)::1257's set `param_names` holds no label (its 1 insert site is the Param arm's package.rs:780 `param_names.insert(p.name.name.clone);`)
* pins: `bind_pins.rs` n15_pkg_dup_label_label, n16_pkg_dup_param_label, n17_pkg_dup_meta_clear, n22_fn_dup_label_order hold PRE's text (f77e7989)
* source: local run log a); local run log, SUMMARY.txt
* prerequisite of §5.2 23's RE-e, joined here 2026-11-16 (§4.5.646), not opened as a row (owner, 2026-11-16): row 23's re-entry plan named this entry's package-body pairs a new row ahead of row 23 at R9.1 (working name Q-PKGDUPNAME); the class is this entry's, so it is filed here
  * home: elaborate's pair gate, `decl_collide.rs:245-247` at bf891ed8 (the line quoted above, unchanged); `DeclKind` already has `Typedef` and `EnumLabel` (`elaborate/src/decl_collide.rs:161`, `:163`) and `DeclClass` `Type` and `EnumItem` (`:214`, `:215`), so the record exists and no parser field is needed
  * the plan's fix: explicit arms of `collides` for the pairs the matrix measured accepted, no catch-all, one report per defect kept for the pairs `package.rs` and `param_dup.rs` already refuse; the 18 pk cells and j2_redecl_enum_lit, j2_redecl_enum_after_lit and j2_redecl_typedef_lit rc 0 → rc 1, n15, n16 and n17 re-pinned, n22, the fn and tk cells and Q-TDREDECL's 3 unchanged
  * size UNMEASURED: the plan's "1 gate site and the arms of `collides`" is its estimate
  * NOT measured (PLAN.txt §1, the fix's own grounding): whether the package walk sees an EnumLabel or Typedef DeclSite for every spelling (an anonymous enum in a variable, a label in a struct member's enum, a parser-minted name such as `T$w` in a package), the new refusal against the corpus and the 51 real designs, and the kinds outside the matrix's 8
  * row 23's RE-e waits on this fix: the parser records no second declaration of a package name (§5.2 23, the 2026-11-16 re-entry)
* note (2026-11-17, owner Q4 (a)): the package-body pairs open as §5.2 Q-PKGDUPNAME (the plan's working name kept for the same item), held until goal G-PATTGEN starts; the routine-body pairs stay in this entry
* status: OPEN

#### `loop-var-const-shadow` — a loop variable does not shadow a parse-time constant in a range · **OPEN**
* symptom: a `for` or `foreach` loop variable named like a module `localparam` leaves the parser's constant table bound, so a typedef range in the loop body that names it folds with the localparam's value, where both oracles refuse a variable in a constant expression
* witness (row 68 + 23 plan pass 2, local run log): `localparam int N = 4;` and `for (int N = 2; N < 3; N++) begin typedef struct packed { logic [N-1:0] a; } s_t; s_t v; $display("A b=%0d", $bits(v)); end`: PRE 4d1d84bb rc 0 `A b=4`
  * oracles: iverilog ``t.sv:5: error: A reference to a net or variable (`N') is not allowed in a constant expression.`` ``t.sv:5: error: Dimensions must be constant.``
  * verilator ``%Error: t.sv:5:38: Expecting expression to be constant, but variable isn't const: 'N'`` ``%Error: t.sv:5:39: left side of bit range isn't a two-state constant (IEEE 1800-2023 6.9.1)``
* witness (b_foreach_dec): `foreach (arr[N])` over `logic [7:0] arr [3];` with a member `logic [N:0] a;`: PRE rc 0 `A b=5`
  * oracles: the same lines, iverilog at t.sv:6, verilator at t.sv:6:38
* note: pre-existing for every decimal table entry, and a new entry inherits it as loud → accepts-illegal
* status: OPEN

#### `bind-actual-lexical-layout` — a `bind` actual's struct member takes the bind scope's layout, not the target's · **OPEN**
* symptom: a member select in a `bind` instance's port actual is desugared with the struct layout of the scope that holds the `bind` statement and read on the target scope's variable, so it reads the wrong bits where the two scopes declare the name with different layouts
* witness (row 24's EH1-cut premise judge 1, builder line 10, local run log): `typedef struct packed { logic [1:0] h; logic [1:0] b; } pk_t;` and `typedef struct packed { logic [1:0] b; logic [1:0] h; } pk2_t;`, `module m (output logic [3:0] q); pk_t s; assign s = 4'b1001; assign q = s; endmodule`, in `t` `pk2_t s;` (`s = 4'b0110`) and `bind m chk2 c (.a({s.h[1:0], s.b[1:0]}));` with `chk2` printing `C a=%b`: PRE cdf0c457 rc 0 `A q=1001` `C a=0110`, and the same on the flat and whole-member spellings (flat.sv, whole.sv)
  * oracles: verilator 5.054 `A q=1001` `C a=1001`; iverilog 13.0 `t.sv:12: syntax error`, `t.sv:12: error: Invalid module item.`; sv2v `t.sv:12:3: Parse error: missing expected `endmodule``
  * IEEE 1800-2017 §23.11 (ieee1800-2017.txt:34054-34055): "All actual ports and parameters in the bind_instantiation refer to objects from the viewpoint of the bind_target_instance."
* note: pre-existing, not row 24's: the judge measured it on all three spellings (K4, k4j)
* oracles: verilator and hand-IEEE (iverilog and sv2v refuse the `bind` line, t.sv:12)
* status: OPEN

#### `pctm-unit-routine` — `%m` in a `$unit` or package routine prints the calling instance · **OPEN**
* symptom: `%m` inside a function declared in `$unit` or in a package prints the instance that called it plus the routine's name, where IEEE 1800-2017 §21.2.1.6 prints "the hierarchical name of the design element, subroutine, named block, or labeled statement that invokes the system task", the routine's own; PRE == POST (Q-MDRVMIX's fix, premise judge 2, B-3 and D7, local run log; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: m1_unit_fn_pctm, `function automatic void f; $display("m=%m"); endfunction` in `$unit`, called from `top` and from `top.u`: vita `m=top.f` / `m=top.u.f`
  * oracles: iverilog 13.0 `m=$unit::f` (twice); verilator 5.054 `m=$unit.f` (twice)
* witness: m2_pkg_fn_pctm, the same function in `package p`, imported by `top` and its child: vita `m=top.f` / `m=top.u.f`
  * oracles: iverilog `p::f`; verilator `p.f`
* witness: m3_unit_fn_child_only, a `$unit` function called only from `top.c1`: vita `m=top.c1.f`
* note: the two oracles differ in the separator (`::` against `.`) and agree on the scope, the routine's package or `$unit`; §5.2 Q-PCTM is `%m` after a suspension in an automatic task, another cause; §5.2 Q-MDRVWHO needs the declaring-scope fact this lacks (absent for a `$unit` or package routine)
* oracles: 2 oracles
* status: OPEN
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (a name is bound to a declaration the source's scopes do not give it), which absorbs this entry's root (door (3)'s placement read by `%m`); the fix is that row's plan

#### `assert-action-local` — an assertion action block's local binds the module variable of its name · **OPEN**
* symptom: a variable declared in a concurrent assertion's action block is bound to the enclosing module's variable of the same name, so the action's write lands on the module variable and the design prints a wrong value at rc 0, where IEEE 1800-2017 §23.9 (txt:33279-33287) gives an action block's `begin` its own scope, "bit d; // d can be accessed using, e.g., top.m_i.B1.A1.B2.d"; PRE == POST where no multiple-driver rule stops the design (filed 2026-11-19 at batch 6's landing, §5.2 Q-MDRVMIX's premise judge 2, line 5, and; not caused by batch 6)
* witness: a01_cprop_local, `logic [3:0] y; always_latch if (en) y = {3'b000, d};` beside `a1: assert property (@(posedge clk) 1'b0) else begin logic [3:0] y; y = 4'hA; end`: PRE 0a9af60f rc 0 `A y=a` with Rule B's W3060 ("variable `y` is written by `always_latch` AND by `initial`"); on Q-MDRVMIX's second build (6bc9babc, pulled out by 17703a0c) the same design was E3001 by Rule B's latch arm as D-WW made it (pin ja_a01_cprop_local, since pulled)
  * oracles: verilator 5.054 --binary `A y=1` (--lint-only `%Warning-VARHIDDEN: t.sv:5:68: Declaration of signal hides declaration in upper scope: 'y'`); iverilog 13.0 `t.sv:5: sorry: concurrent_assertion_item not supported. Try -gno-assertions or -gsupported-assertions to turn this message off.`
* witness: a03_alw_cprop_local (same directory), the assertion inside `always @(posedge clk)`: PRE rc 0 `A y=a` with Rule B's W3060 ("variable `y` is written by `always_latch` AND by `always`"); verilator --lint-only `%Warning-VARHIDDEN: t.sv:6:70: Declaration of signal hides declaration in upper scope: 'y'`; iverilog the same `sorry`; POST not run (UNMEASURED)
* witness: a01p_cprop_local_pass, a01 with `1'b1` (the action never runs): PRE rc 0 `A y=1` (verilator `A y=1`, right), on Q-MDRVMIX's second build (6bc9babc, pulled out by 17703a0c) E3001: a legal design that build stopped because of this binding; its `always_ff` twin a01f was E3001 on PRE (pin ja_a01f_cprop_local_ff); population 0 in the sweep, the tests, the real designs and the corpus (
* note: §3.b mdrv-assert-local is the multiple-driver face of this binding and is closed by it; no guard is added in Rule B (a guard there would open a01f's wrong value)
* note (2026-11-20): the class is §5.2 Q-SCOPEBIND's (door (1), the block-local flatten: `for_each_nested_stmt` in `block_local/mod.rs` skips the `ConcurrentAssert` actions, local run log), which this entry waits on
* oracles: 1 oracle (verilator) + hand-IEEE; iverilog does not run concurrent assertion items
* status: OPEN

#### `esc-label-iteration-collide` — an escaped gen-if label `\g[1] ` is read as the gen-for `\g ` iteration 1 · **OPEN**
* symptom: a generate-if block labelled with the escaped identifier `\g[1] ` beside a generate-for block labelled `\g ` makes the same scope text as the loop's iteration 1, so a read of `\g[1] .v` takes the iteration's `v`; rc 0, silently wrong
* witness: f06, `for (genvar i = 0; i < 2; i++) begin : \g int v = 10 + i; end` and `if (1) begin : \g[1] int v = 99; … end`, `$display("%0d %0d", \g [1].v, \g[1] .v)`: PRE (batch 6's binary) = POST (§4.5.656's tip) `top.\g[1][0] v=99 w=4` / `11 11` rc 0
* oracles: iverilog 13.0 = verilator 5.054 `top.g[1] v=99 w=4` / `11 99`
* IEEE 1800-2017 §5.6.1 (the backslash and the terminating white space are not part of the identifier), §27.4 (a loop generate block's instance names)
* note (2026-12-11, batch 7's differential lens N4, local run log): the root is the one §5.2 Q-SCOPEBIND's B1b re-entry names, one scope text standing for two scopes; the `[0]` text the escaped gen-if label gets is §2 esc-genif-label-suffix
* status: OPEN

#### `esc-genif-label-suffix` — `%m` of an escaped-label gen-if scope gains a `[0]` suffix · **OPEN**
* symptom: the scope of a generate-if block whose label is an escaped identifier holding `[`…`]` prints with an extra `[0]` (and the backslash, §5.2 Q-ESCSCOPE's half) in `%m`
* witness: e14, `if (1) begin : \g[1] int k = w + 1; initial #1 $display("%m k=%0d w=%0d", k, w); end`: PRE = POST (§4.5.656's tip) `top.\g[1][0] k=1 w=5` rc 0; iverilog 13.0 `top.g[1] k=1 w=5`, verilator 5.054 `top.g[1] k=6 w=5` (the `k` split is initializer order, IEEE §10.5 leaves it open)
* witness: f13, `if (1) begin : \x[0] sub u[1:0] (); … end`: PRE = POST `top.\x[0][0] w=2`, `top.\x[0][0].u[1].g w=9`, `top.\x[0][0].u[0].g w=9`; iverilog 13.0 and verilator 5.054 `top.x[0] w=2`, `top.x[0].u[0].g w=9`, `top.x[0].u[1].g w=9`
* IEEE 1800-2017 §5.6.1, §21.2.1.6
* note (2026-12-11, batch 7's differential lens N11, local run log): the root of §2 esc-label-iteration-collide's silent value; the backslash is §5.2 Q-ESCSCOPE's, the `[0]` suffix had no entry
* status: OPEN

#### `collide-inst-genfor-accept` — an instance `\u[1] ` beside a gen-for `\u ` reads the parent's variable · **OPEN**
* symptom: an instance named with the escaped identifier `\u[1] ` beside a generate-for block labelled `\u ` makes the same scope text as the loop's iteration 1, and the child module's bare name `w` binds the parent's `w`; IEEE forbids a variable search past a module boundary, so this is an illegal accept at rc 0
* witness: f16 (the instance first) and f17 (the loop first), `module sub; initial #1 $display("%m w=%0d", w); endmodule` instantiated as `sub \u[1] ();` in a `top` with `int w = 7;` and `for (genvar i = 0; i < 2; i++) begin : \u … end`: PRE = POST (§4.5.656's tip) `top.\u[1] w=7` rc 0 in both orders
* oracles: iverilog 13.0 `t.sv:2: error: Unable to bind wire/reg/memory `w' in `top.u[1]'`; verilator 5.054 `%Error: t.sv:2:45: Can't find definition of variable: 'w'`
* IEEE 1800-2017 §23.9 ("If the item is a variable, it shall stop at a module boundary")
* note (2026-12-11, batch 7's differential lens N6 and NB-1, local run log): the same root as §5.2 Q-SCOPEBIND's B3k park (one scope text for two scopes); the same design without the loop is refused
* status: OPEN

#### `root-genscope-text-accept` — a root module named as another root's generate scope reads that root's variable · **OPEN**
* symptom: a root module whose escaped name `\top.g[0] ` is the scope text of the generate block `g` of the root `\top` binds the bare name `w` to `\top`'s variable; an illegal accept at rc 0
* witness: x09b, `module \top ; int w = 42; if (1) begin : g initial #1 $display("top.g w=%0d", w); end initial #2 $finish; endmodule` then `module \top.g[0] ; initial #1 $display("root g0 w=%0d", w); endmodule`: PRE = POST (§4.5.656's tip) W3057 (auto-top selected 2 roots) and `top.g w=42` / `root g0 w=42` rc 0
* oracles: iverilog 13.0 `t.sv:10: error: Unable to bind wire/reg/memory `w' in `top.g[0]'`; verilator 5.054 `%Warning-MULTITOP` and `%Error: t.sv:10:40: Can't find definition of variable: 'w'`
* IEEE 1800-2017 §23.9
* note (2026-12-11, §5.2 Q-SCOPEBIND's B3k fix round, local run log): with B3k's walk on, the same cell was refused twice (E3010 `\top.g[0].w`); the walk is off at §4.5.656, so PRE's accept stands, and its fix needs scope identity beyond text (the B1b re-entry)
* status: OPEN

#### `gen-iface-instance-shadow` — an interface instance in a generate block named like a module-level one reads and writes the module-level one · **OPEN**
* symptom: an interface instance declared in a generate block under the name of a module-level instance is not a second instance: `u.d` inside the block reads and writes the outer one, and the block's own `g2.u.d` stays x; rc 0
* witness: s31, `interface bus31; logic [7:0] d; endinterface`, `bus31 u();` in module `t` and `bus31 u();` inside `if (1) begin : g2`, the block's `initial` writing `u.d = 8'd99` and printing `u.d` after `#2`, the module's writing `u.d = 8'd44` and printing `u.d` and `g2.u.d` after `#3`: main = pre `s31 g2=44` / `s31 top=44 g2_hier=x`
* oracles: iverilog 13.0 = verilator 5.054 `s31 g2=99` / `s31 top=44 g2_hier=99`
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533): "If it is declared locally, then the local item shall be used"
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5a differential review (agy lens, F1); main reproduced it
* status: OPEN

#### `string-array-elem-shadow-const` — a bit select of a block constant that hides an outer string array reads the array's element · **OPEN**
* symptom: `s[2]` in a generate block that declares a constant `s` over an outer `string s[3]` reads the outer array's element (empty, 0) where the nearer declaration is the constant
* witness: ki01, `string s[3];` in `t` and `if (1) begin : g localparam int s = 4; int r; initial begin r = s[2]; $display("%0d %0d %0d", s[2], r, s); end end`: main = pre `0 0 4`
* oracles: iverilog 13.0 = verilator 5.054 `1 1 4` (bit 2 of 4)
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533)
* cause (read, not traced, at `3ac5fb47`): `elaborate/src/strings.rs:113-137` `string_array_elem_net` asks `walk_shadowed_string_array_elem` and has no `bare_name_binds_constant` guard, which `elaborate/src/arrays.rs:45`, `:116` and `:354` carry
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5a differential review (lens-d P1)
* status: OPEN

#### `bits-wide-param-shadow` — `$bits` of a block parameter over 64 bits that hides a narrow outer one answers the outer width · **OPEN**
* symptom: `$bits(X)` where a generate block's `localparam logic [99:0] X` hides the module's `localparam int X` is 32, the outer's width; the value reads (`X`, `X[15:0]`) are the block's
* witness: kb12, `localparam int X = 6;` in `t`, `if (1) begin : g localparam logic [99:0] X = 100'hF_0000_0000_0000_0000_0000_1234; initial $display("%h %h %0d", X, X[15:0], $bits(X)); end`: main = pre `f000000000000000000001234 1234 32`
* oracles: iverilog 13.0 = verilator 5.054 `f000000000000000000001234 1234 100`
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533), §20.6.2
* cause (read, not traced, at `3ac5fb47`): `elaborate/src/expr_special.rs:822` `bits_of_view` asks `lookup_scoped` (:834, parameters only) and then `name_meta`
* note: the family of `bits-flat-prescan` and `bits-record-shadow`
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5a differential review (lens-d P2)
* status: OPEN

#### `block-local-init-reads-later-local` — a block-local's initializer reads a local declared after it in the same block · **OPEN**
* symptom: in `automatic int a = b; automatic int b = 3;` under an outer `b`, the initializer of `a` takes the block's later `b` (3); a loop-variable twin reads the block's later `i` (100) where the loop's `i` stands in front
* witness: e45, `int b = 5;` in `t` and `initial begin : p automatic int a = b; automatic int b = 3; r = a; s = b; ... end`: main = pre `e45 r=3 s=3 b=5`
* witness: p30, `for (int i = 3; i < 5; i++) begin automatic int j = i; automatic int i = 100; s = s + j + i; end`: main = pre `p30 s=300`
* oracles: iverilog 13.0 refuses both (`sorry: Overriding the default variable lifetime is not yet supported.`); verilator 5.054 `e45 r=0 s=3 b=5` (it binds the later `b`, before its value) and `p30 s=300`: NO oracle confirms the value below
* IEEE 1800-2017 §26.3 (ieee1800-2017.txt:35855-35857: a name is searched among the declarations "defined at the point of the reference") and §6.5 (ieee1800-2017.txt:3544: "Data shall be declared before they are used"): by hand `e45 r=5` and `p30 s=207`, or an illegal program; vita's 3 and 300 are neither. The position rule is the one `gen-param-later-walk` and PROBE_CATALOG PC-010 rule for generate parameters
* cause (read, not traced): the hoist flattens the block's locals onto one key, so an initializer sees every local of its block; the parser's loop-variable rename (`hdl-parser/src/monomorph.rs:405` `rename_ident_in_stmt`) stops at a block that redeclares the variable, its initializers in front included; a second witness is `crates/cli/tests/bind_dual/bd1.sv` (vita `a=2`, verilator `a=0`, by hand 7)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filings F2 and F5(c), and its premise rounds
* unchanged by Q-PKGBLKLEAK: such an initializer keeps the first elaboration (`two_names_one_declaration`)
* status: OPEN

#### `loop-var-rename-misses` — a for-loop variable's rename misses the event of an intra-assignment control and renames a `with` clause's own iterator · **OPEN**
* symptom: the parser renames a loop's own variable apart from an outer name of its spelling; the rename visits an intra-assignment `delay` and not its `event`, so `x = @(i) 7;` waits on the outer `i`; and it renames the iterator of an array method's `with` clause, which §7.12 makes its own
* witness: loopev1, `int i = 100;` in `top` and `for (int i = 0; i < 1; i++) fork x = @(i) 7; #1 i = 5; join`: main = pre `timeout x=0` (the 10-unit watchdog); loopev3, `x <= @(i) 7;` in a loop with `#1 i = 5; #1 $display("x=%0d", x);`: `x=0`
* oracles: iverilog 13.0 = verilator 5.054 `x=7` on both
* witness: p29, `for (int i = 0; i < 2; i++) s = s + q.sum(i) with (i * 10);` and `foreach (q[i]) r = r + q.sum(i) with (i);` over `int q [3] = '{1, 2, 3}`: main = pre `p29 s=30` / `p29 r=9 i=1`; verilator 5.054 `p29 s=120` / `p29 r=18 i=1`, by hand (§7.12) 120 and 18; iverilog 13.0 `Malformed statement`
* IEEE 1800-2017 §12.7.1 (ieee1800-2017.txt:14016-14018: the loop's variables are local to the loop scope), §7.12 (ieee1800-2017.txt:7087: the iterator argument "specifies the name of the variable used by the with expression")
* cause (read at `3ac5fb47`): `hdl-parser/src/monomorph.rs:405` `rename_ident_in_stmt` visits `delay` and not `event` of the two assignments (visiting both prints 7, tried and taken back in the S5b plan); the `with` arm is `monomorph.rs:546` (`ExprKind::ArrayMethodWith` renamed with the loop's variable)
* note: the same function leaves the `iff` guard of an in-body event control; the measured symptom there is the LOUD `iff-loop-variable` (loopiff: main = pre E3010 undeclared `top.j`; verilator `n=0`)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F5 (a), (b) and its premise round 1
* status: OPEN

#### `implicit-net-later-declaration` — an implicit net is taken from a later or other scope's declaration of its name, or prints x · **OPEN**
* symptom: a net implied where nothing in front declares the name (§6.10) belongs to the scope of the reference; vita reads the module's later declaration or leaves it x, so values differ from both oracles (which differ from each other)
* witness: p01, `if (1) begin : g one u(.o(n)); initial #1 $display("p01 g.n=%b", n); end zero v(.o(n)); initial #2 $display("p01 t.n=%b", n);` (`one` drives 1, `zero` drives 0): main = pre `p01 g.n=x` / `p01 t.n=x`; iverilog 13.0 `1` / `0`, verilator 5.054 `0` / `0`
* witness: p17, `if (1) begin : h if (1) begin : g one u(.o(n)); assign y = n; end wire n; assign n = 1'b0; assign z = n; end`: main = pre `p17 y=x z=x`; iverilog `y=1 z=0`, verilator `y=0 z=0`
* witness: p16, `if (1) begin : g assign n = a; assign y = n; end buf b0(z, n);` with `logic a = 1'b1;`: main = pre `p16 y=1 z=1` = verilator; iverilog `y=1 z=z`
* IEEE 1800-2017 §6.10 (ieee1800-2017.txt:4318-4324: "The implicit net declaration shall belong to the scope in which the net reference appears")
* note: `implicit-net-generate` (loud) is the half with no later declaration; §8 calls implicit nets a non-goal, but these programs are not refused, they print a wrong value
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F6
* status: OPEN

#### `direct-nested-gen-scope` — a conditional generate construct directly inside a branch opens a scope of its own · **OPEN**
* symptom: `if (1) if (1) begin : s … end` inside a generate block is, by §27.5, a block of the outer construct, so `s.v` read from that block names the inner one; vita opens a scope for each `if` and reads the module's `s`
* witness: r17_direct, `if (1) begin : s int v = 1; end` and `if (1) begin : g initial begin #1 $display("%0d", s.v); end if (1) if (1) begin : s int v = 2; end end`: main = pre `1`; r16_direct_else, the same with `else begin : n end else begin : m end`: `1`
* oracles: iverilog 13.0 `2` on both (= by hand); verilator 5.054 `1` (= vita)
* IEEE 1800-2017 §27.5 (ieee1800-2017.txt:36656-36659): a directly nested generate construct is "not treated as a separate scope"; its blocks "are treated as if they belong to the outer construct"
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F7 (oracles split: iverilog and the clause against verilator and vita)
* status: OPEN

#### `task-formal-redeclared` — a static task's formal declared again as a variable reads the module's, not the formal · **OPEN**
* symptom: `task tk; input a; int a; …` is the old-style port plus its data declaration; the call's actual is lost and the body reads another `a`
* witness: r19_formal_twice, `task tk; input a; int a; begin $display("%0d", a); end endtask initial begin #1 tk(103); $finish; end`: main = pre `1`
* oracles: iverilog 13.0 = verilator 5.054 `103`
* IEEE 1800-2017 §13.3 (ieee1800-2017.txt:14280: a task has "the formal arguments either in parentheses ... or in declarations"); both oracles read the two declarations as one object
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F8
* status: OPEN

#### `let-body-names-at-use` — a `let` body's free names are read where the `let` is used, not where it is declared · **OPEN**
* symptom: a name in a `let` body that is not a formal resolves in the scope of the use, so a generate block that redeclares it changes the `let`'s value
* witness: r20_let_scope, `localparam int a = 5; let lt = a + 0; if (1) begin : g localparam int a = 9; initial begin #1 $display("%0d", lt); end end`: main = pre `9`
* witness (batch 10's S7 census, b19_let_genvar): the free name is the GENVAR of the loop that calls the `let`: `int i = 50; let f(x) = x + i;` with `for (genvar i = 1; i < 3; i++) begin : g initial #i $display("%0d", f(10)); end` and `for (int i = 0; i < 1; i++) $display("loop %0d", f(1));` in a process: main = g1a `loop 51 | 11 | 12`; verilator `loop 51 | 60 | 60`; iverilog 13.0 `sorry: let declarations (f) are not currently supported.`
* witness (a01_let_hygiene and c06_past_let_hygiene): the generate block's own VARIABLE, `int a = 1; let f(x) = x + a;` with `for (genvar i = 0; i < 1; i++) begin : g int a = 1000; initial begin #2 $display("g %0d", f(10)); end end` (and a named block `b` of a process declaring `int a`): main = g1a `m 11 | b 110 | g 1010`; verilator `m 11 | b 11 | g 11` (the block-local half is the entry above this one on block locals); in an assertion, `logic a = 1; let L = a;` with `if (1) begin : g logic a = 0; assert property (@(posedge clk) L) $display("let pass"); else $display("let fail"); end`: main = g1a `let fail`; verilator `let pass`
* oracles: verilator 5.054 `5`; iverilog 13.0 `sorry: let declarations (lt) are not currently supported.`; 1 oracle plus the text
* IEEE 1800-2017 §11.12 (ieee1800-2017.txt:13001-13002): "Variables used in a let that are not formal arguments to the let are resolved according to the scoping rules from the scope in which the let is declared"
* note: `docs/backlog/dormant-and-offchain.md` `Q-LETCAST` and loud `let-decl-scopes` are other defects of the construct
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F9
* status: OPEN

#### `unit-constant-over-module-let` — a unit's `localparam` answers over the module's own `let` of its name · **OPEN**
* symptom: the parser copies the unit's declarations into each module except those the module declares, and its list of module-declared kinds holds no `let`, so the unit's constant answers
* witness: `localparam int X = 1;` at the unit and `module top; int q = 5; let X = q + 1; initial #1 $display("X=%0d", X); endmodule`: main = pre `X=1`
* witness (batch 10's S7 census, a05_unit_func_vs_let and a06_import_vs_let; a unit FUNCTION and a package's names, not the localparam): `function int f(int x); return x + 100; endfunction` at the unit and `module top; let f(x) = x + 1; initial begin $display("%0d", f(1)); $finish; end endmodule`: main = g1a `101`; verilator 5.054 `2`; a06, `package p; function int f(int x); return x + 100; endfunction parameter int K = 50; endpackage`, `import p::*;` and `let f(x) = x + 1; let K = 3;` in the module, `$display("%0d %0d", f(1), K)`: main = g1a `101 50`; verilator `2 3`; iverilog 13.0 `sorry: let declarations (f) are not currently supported.`; IEEE 1800-2017 §26.3 (ieee1800-2017.txt:35844-35845): a wildcard import brings an identifier "provided the identifier is not otherwise defined in the importing scope"; the cause of the import case was not traced
* oracles: verilator 5.054 `X=6` (= by hand: the module's `let` is nearer, §3.12.1); iverilog 13.0 `sorry: let declarations (X) are not currently supported.`
* IEEE 1800-2017 §3.12.1 (ieee1800-2017.txt:2095 on): a unit's declarations are in the scope outside the module's, and §23.9 takes the nearer
* cause (read at `3ac5fb47`): `hdl-parser/src/module_items.rs:69` `inject_cu_items_filtered` collects the module's own names from `PortDecl`, `Import`, `Typedef`, `Param`, `Func`, `Task`, `NetVar`, `Genvar`, `Instance` and ends the match with `_ => {}` (:129): an item of a generate region and a `let` are not collected (the loud half is `cu-localparam-over-generate-declaration`)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b review (F13); the record row R20 of the S5b plan's addenda names the same function
* status: OPEN

#### `return-var-unwritten-x` — a 2-state function's return variable that is never written reads x · **OPEN**
* symptom: a function returning `int` that leaves a path without `return` or an assignment to its name returns x, where a 2-state variable starts at 0
* witness: `package pk; function automatic int f(input int n); if (n) return 27; endfunction endpackage`, `module top; int a; initial begin a = 0; #1 $display("R=%0d", pk::f(a)); #1 $display("R=%0d", pk::f(a)); end endmodule`: main = pre `R=x` twice
* oracles: iverilog 13.0 = verilator 5.054 `R=0` twice
* IEEE 1800-2017 §13.4.1 (ieee1800-2017.txt:14539-14541: the implicit variable "has the same type as the function return value"), §6.8 (a 2-state variable's initial value is 0)
* cause (read at `3ac5fb47`): `elaborate/src/frames_reserve.rs:985` the return slot's kind is `ir::NetKind::Reg` and its `init` is `default_init(ast::NetVarKind::Reg, ret_width)` (:993-997) whatever the declared type
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's BLKLEAK row measures (its F1; `q1/h10/ret_unset`)
* status: OPEN

#### `static-fn-return-kept` — a static function's return variable keeps the last call's value on a path that writes none · **OPEN**
* symptom: a static function with a path that does not write its return value returns the previous call's value
* witness: `package pk; function int f(input int n); if (n > 2) return n; endfunction endpackage`, called with `7, 1, 8, 0`: main = pre `R=7`, `R=7`, `R=8`, `R=8`
* oracles: iverilog 13.0 = verilator 5.054 `R=7`, `R=0`, `R=8`, `R=0`
* IEEE 1800-2017 §13.4.2 (ieee1800-2017.txt:14570-14572): items of a static function are statically allocated and shared; §13.4.1: the return variable is implicit. The text can be read both ways for the implicit variable, and two oracles agree against vita: recorded, not ruled
* note: the other half of `static-fn-return-read`, which is about the first read
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's BLKLEAK row measures (its F2; `q1/h14/st_unset`)
* status: OPEN

#### `auto-local-slot64-static` — an explicit `automatic` local at frame slot 64 or higher is static · **OPEN**
* symptom: in a static function with many locals, `begin automatic int q; q = q + 1; … end` keeps `q` across calls once the local's slot number reaches 64
* witness: n_static_61 and n_static_62 (a package `function int g(int n)` with 61 or 62 `int` locals, then `begin int x; end` and `begin automatic int q; q = q + 1; x = x + q; end`, called with `6, 6, 7`): main = pre `R=7`, `R=8`, `R=10`
* oracles: verilator 5.054 `R=7`, `R=7`, `R=8`; iverilog 13.0 `sorry: Overriding the default variable lifetime is not yet supported.`; 1 oracle
* IEEE 1800-2017 §6.21 (ieee1800-2017.txt:5350): automatic variables of a block are "initialized on each entry to the" block
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's BLKLEAK row measures (its F3)
* note (Q-PKGBLKLEAK): a routine with a lifetime of its own among more than 63 slots keeps its block leak (`slot_64`)
* status: OPEN

#### `pkg-const-range-not-folded` — the constant lane does not fold a range that names the package's own constant · **OPEN**
* symptom: in a package function called in a constant context, a local, formal or static whose range names a package constant (`logic [PP:0] x`) keeps its operand unmasked: the value is not cut to the declared width, and a formal of that kind compares as signed
* witness: local.c, `package pk; localparam int PP = 5; function automatic int f(input int n); logic [PP:0] x; x = n; return x; endfunction endpackage`, `localparam int L = pk::f(200);`: main = pre `R=200` (formal.c and static.c the same)
* witness: r1_range_alone, `localparam int PP = 28; function automatic byte g(input int n); return n - 100; endfunction function automatic int f(input bit [PP:0] n); n = g(6); if (n > 27) return 3; return 27; endfunction`, `localparam int L = pk::f(8);`: main = pre `R=27`
* oracles: iverilog 13.0 = verilator 5.054 `R=8` (200 cut to 6 bits) and `R=3`
* IEEE 1800-2017 §10.7 (ieee1800-2017.txt:10773-10774: the left-hand side's size forms the context, a narrower variable truncates), §6.8
* cause (read, not traced, at `3ac5fb47`): `elaborate/src/const_fn.rs` `eval_const_call_at` binds a formal whose range does not fold with an unknown shape ("no masking"), so `n` is -94 and compares as signed
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's BLKLEAK row measures (its F4)
* status: OPEN

#### `routine-decl-init-reads-block-local` — a package routine's declaration initializer reads a block-local declared later in the routine · **OPEN**
* symptom: `int b = x;` in a package function, with `x` the package variable and a nested block declaring its own `x` later, takes the block's `x`; the block-local check does not read initializers
* witness: pi1s (m7_decl_init), `package p; int x = 3; function automatic int f(input int a); int b = x; begin int x; x = 7; b = b + x; end return b + a; endfunction endpackage`, `p::f(1)`: main = pre `pi1s r=8`
* oracles: iverilog 13.0 = verilator 5.054 `pi1s r=11`
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533), §26.3
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's BLKLEAK row measures (its F8)
* status: OPEN

#### `assoc-key-type-hidden` — an associative array's key type naming a block `localparam type` is read as the outer constant of its name · **OPEN**
* symptom: `bit [7:0] m [T]` where a generate block declares `localparam type T = byte` over the module's `localparam int T = 4` is read as a fixed array of 4, not an array keyed by `byte`
* witness: c01c, `localparam int T = 4;` in `t` and `if (1) begin : g localparam type T = byte; bit [7:0] m [T]; initial begin m[8'sd100] = 8'd9; #1 $display("U1 %0d", m[8'sd100]); end end`: main = pre `warning[VITA-E4002] E-RUN-RANGE: array word index of `t.g.m` (out of range; read X / write ignored)` and `U1 x`
* oracles: verilator 5.054 `U1 9`; iverilog 13.0 `Type names are not valid expressions here.`; 1 oracle plus by hand
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533), §7.8
* note: the twin of `Q-TYPEOVERVAL`'s direction (a name read as a type bound to the wrong object)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b premise round 2 (F11, the associative twin)
* status: OPEN

#### `static-routine-string-array-local` — a string array declared in a static task or a void function loses its element writes · **OPEN**
* symptom: `string s [0:2]; s[1] = "q";` in the body of a static task, or `string s [2]` in a void function, reads back as the empty string; the same declaration in a named block of a process is right, and so are a scalar `string`, an `int` array and an automatic task in the same task
* witness: j3_string_static_kinds, `task t; string s [0:2]; string u; int k [2]; s[1]="q"; u="w"; k[1]=7; $display("[%s] [%s] %0d", s[1], u, k[1]); endtask`, `function void f(); string s [2]; s[0]="x"; $display("[%s]", s[0]); endfunction`, and `begin : b string s [2]; s[1]="b"; $display("[%s]", s[1]); end`: main = g1a `[ ] [w] 7 | [ ] | [b]`
* oracles: iverilog 13.0 = verilator 5.054 `[q] [w] 7 | [x] | [b]`
* IEEE 1800-2017 §7.4 (ieee1800-2017.txt:6234): "Unpacked arrays can be made of any data type."; §6.8 for the write and the read of a static variable
* cause: not traced; the lane is the one `task-local-assoc-word` names (`elaborate/src/inline_task_locals.rs:106` `hoist_one_inline_local`, read at `2ccf1d4b`: it takes `frame_local_net_kind(..)` for the kind and `array_len` for the storage, and nothing there was shown to give a string array its per-element heap slots), UNVERIFIED
* note: the same shape through a multi-dimensional string array in a task and a function (h3, i3 of the review) prints `[ ]` for `[q]`
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's boundary differential review (its N5)
* status: OPEN

#### `gen-variable-init-reads-array-parameter` — a variable initializer in a generate block that reads the module's array parameter gets 0 · **OPEN**
* symptom: `logic [7:0] v = P[1];` and `int c = P[0] + 1;` inside a generate block of a module whose `localparam int P [2] = '{6,7}` hold 0 and 1; the same initializer at module level, a `localparam`, a `wire` and a procedural read of `P[1]` in the block are right; a whole-array initializer `int s [2] = P;` in the block is `0 0`
* witness: j4_gen_init_array_param, `localparam int P [2]='{6,7}; logic [7:0] w=P[1]; if (1) begin : g logic [7:0] v=P[1]; int c=P[0]+1; localparam int K=P[1]; wire [7:0] n=P[1]; initial begin int l; l=P[1]; #1 $display("%0d %0d %0d %0d %0d", v, c, K, n, l); end end initial #2 $display("%0d", w);`: main = g1a `0 1 7 7 7 | 7`
* witness: j4b_child_param, a child `module sub #(parameter int P [2]='{1,2})();` with `logic [7:0] v=P[1];` at module level and in `if (1) begin : g` and the instances `sub u();` and `sub #(.P('{8,9})) w();`: main = g1a `top.u.g 0 | top.u 2 | top.w.g 0 | top.w 9`; h4_array_init_outer_param (`int u [2]=P;` in the block) `0 0 | 6 7`; i4_array_init_gen_literal (`int u [2]=P;` and `logic [7:0] v=P[1];` beside a block's own `localparam Q [2]`) `2 9 0 0`
* oracles: verilator 5.054 `7 7 7 7 7 | 7`, `top.w.g 9 | top.w 9 | top.u.g 2 | top.u 2`, `6 7 | 6 7`, `2 9 7 7`; iverilog 13.0 `sorry: unpacked array parameters are not supported yet.`: 1 oracle
* IEEE 1800-2017 §6.8 (ieee1800-2017.txt:4228-4230): "Setting the initial value of a static variable as part of the variable declaration (including static class members) shall occur before any initial or always procedures are started."; the parameter is a constant known before it
* cause (read at `2ccf1d4b`, the run not tested against it): `elaborate/src/generate.rs:96-110` says a generate body's initializers go on the other side of the module's, "it initializes before the enclosing module", and the array parameter's elements are filled by the module's own initial values, so the block's initializer reads them before they are there
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's boundary differential review (its N6)
* status: OPEN

#### `cg-type-table-per-design` — two modules that declare a covergroup of one name share the first one's type · **OPEN**
* symptom: the covergroup types of a design sit in one map keyed by the bare name and the declaration of the first module elaborated serves every later one: a later module's `cg` is built from the first's bins
* witness: a08_cg_two_modules, `module ma(input logic [1:0] v); covergroup cg; coverpoint v; endgroup cg c = new; ...` and `module mb(input logic [1:0] v); covergroup cg; coverpoint v { bins lo = {[0:1]}; bins hi = {[2:3]}; } endgroup cg c = new; ...` with `v = 1` sampled once in each: main = g1a `a 25.00 | b 25.00`; verilator 5.054 `a 25.00 | b 50.00`
* witness: c05_cg_gen_task_local, `module sub` with `covergroup cg; coverpoint p { bins lo = {0}; bins hi = {2}; } endgroup` (`p = 2`) instantiated in a `top` whose own `cg` has `bins two = {2}` (`top` is elaborated first, and `sub` takes its covergroup): main = g1a `sub 100.00 | top 100.00`; verilator `sub 50.00 | top 100.00`
* oracles: iverilog 13.0 `syntax error` (no covergroup): 1 oracle
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533): an identifier is looked up in the nearest scope that declares it
* cause (read at `2ccf1d4b`): `elaborate/src/instance.rs:914-918` registers the types with `self.cover_types.entry(name).or_insert_with(..)`; its three neighbours, `seq_table`, `prop_table` and `let_table`, are taken and put back around each module (:881-883) and `cover_types` is not
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (a08, c05)
* status: OPEN

#### `clocking-event-bound-at-use` — `@(cb)`, `default clocking` and `default disable iff` are bound where they are used, not where they are declared · **OPEN**
* symptom: a clocking block's event, a `default clocking` and a `default disable iff` are copied to the use as text and lowered there, so a generate block that declares a net of the same name (`clk`, `rst`) is read in place of the declaration's
* witness: b05_cb_gen_clk, `logic clk = 0; always #5 clk = ~clk; clocking cb @(posedge clk); endclocking` with `if (1) begin : g logic clk = 0; initial #17 clk = 1; initial begin @(cb); $display("g t=%0t", $time); end end`: main = g1a `g t=17`; verilator 5.054 `g t=5` (the module's own use prints `m t=5` on both)
* witness: b09_defclk_gen, `default clocking cb @(posedge clk); endclocking` with the same block `g` and `assert property (a) else $display("g t=%0t", $time);` (`a = 0`): main = g1a prints nothing (g's `clk` rises at 17, after the end at 12); verilator `g t=5`
* witness: b10_defdis_gen, `logic rst = 1, a = 0; default disable iff (rst);` with `if (1) begin : g logic rst = 0; assert property (@(posedge clk) a) else $display("g t=%0t", $time); end`: main = g1a `g t=5` (a false failure), verilator prints only `end`
* oracles: iverilog 13.0 `syntax error` (no clocking in a generate block, no default clocking): 1 oracle
* IEEE 1800-2017 §14.10 (ieee1800-2017.txt:15308-15309): "The clocking event of a clocking block is available directly by using the clocking block name, regardless of the actual clocking event used to declare the clocking block."; §14.12 (:15381): "A default clocking is valid only within the scope containing the default clocking specification statement."; §16.15 (:21427-21428): "Any signals referenced in the disable iff declaration that are resolved using scopes will be resolved from the scope of the declaration."
* cause (read at `2ccf1d4b`): `elaborate/src/sva_clocking.rs:842` `clocking_event_subst` copies the event for `@(cb)` and `elaborate/src/sva_check.rs:91` and `:94` take `self.default_disable_iff` and `self.default_clocking` as trees and lower them in the scope of the assertion
* note: `Q-CLKSHADOW` (K4) is the lowering-time walk's side of the same names (`cb.x`, not the event); not this entry
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (b05, b09, b10)
* status: OPEN

#### `sequence-module-beats-nearer-net` — a module's sequence is expanded where a generate block's variable of the same name is nearer · **OPEN**
* symptom: a bare name that is both a sequence of the module and a variable declared in the generate block that uses it is expanded as the sequence
* witness: b11_seq_hidden, `logic a = 0, b = 1; sequence s; a; endsequence` with `if (1) begin : g logic s = 1; assert property (@(posedge clk) s |-> !b) else $display("g fail t=%0t", $time); end`: main = g1a prints `end` only (`s` is the sequence, `a = 0`, the property is vacuous); verilator 5.054 `g fail t=5` (`s` is the block's variable, 1, `!b` is 0)
* oracles: iverilog 13.0 `syntax error`: 1 oracle
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533): "If it is declared locally, then the local item shall be used; if not, the search shall continue upward"
* cause (read at `2ccf1d4b`): `elaborate/src/sva_seq.rs:414` `self.seq_table.get(&path.segments[0].name)` has no question to the net table; its comment settles a net and a sequence of one name only for the case where no sequence exists
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (b11)
* status: OPEN

#### `covergroup-coverpoint-read-in-sampling-task` — a coverpoint reads the formal of the task that calls `sample()` when the task's formal has the covered variable's name · **OPEN**
* symptom: a covergroup declared in the module covers the module's `v`; `c.sample()` called inside a task with an input `v` samples the task's `v`
* witness: b02_cg_task_formal, `logic [1:0] v = 0; covergroup cg; coverpoint v; endgroup cg c = new; task t(input logic [1:0] v); c.sample(); endtask` and `t(1); t(2); t(3); $display("%0.2f", c.get_coverage());`: main = g1a `75.00`; verilator 5.054 `25.00` (the module's `v` stayed 0: one of four bins)
* oracles: iverilog 13.0 `syntax error` (no covergroup): 1 oracle
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533) and §19.8.1 (:26642-26645, "sampling coverage data from contexts other than the scope enclosing the covergroup declaration"): the names of a covergroup are those of its declaration's scope
* cause: not traced; the census reads the coverpoint as lowered in the task that calls `sample()`
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (b02)
* status: OPEN

#### `covergroup-formals-and-new-args-skipped` — a covergroup's formals and the arguments of `new` are skipped by the parser · **OPEN**
* symptom: `covergroup cg(ref logic [1:0] x); coverpoint x; endgroup` and `cg c = new(y);` run with no diagnostic and sample the module's variable named `x`, not `y`
* witness: b38_cg_args, `logic [1:0] x = 0, y = 0;` `covergroup cg(ref logic [1:0] x); coverpoint x; endgroup` `cg c = new(y);` with `for (int k = 0; k < 4; k++) begin y = k; c.sample(); end`: main = g1a `25.00`; verilator 5.054 `100.00`
* oracles: iverilog 13.0 `syntax error` (no covergroup): 1 oracle
* IEEE 1800-2017 §19.3 (ieee1800-2017.txt:25234-25235): "A ref argument allows a different variable to be sampled by each instance of a covergroup. Input arguments will not track the value of their arguments; they will use the value passed to the new operator."
* cause (read at `2ccf1d4b`): `hdl-parser/src/cover.rs:9-10` ("optional `( ports )` — skip balanced") and :136 ("optional `( args )` — skip balanced"); `Q-COVSKIP` (K7) is the header tail's skip, a different line of the same file
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (b38)
* status: OPEN

#### `let-formal-skipped-under-cast-or-member` — a `let` or property formal under a cast or as the head of a member path is not replaced by its actual · **OPEN**
* symptom: the substitution of a `let` formal walks unary, binary, select, concatenation and call nodes and clones everything else (the property twin c07 below is read to go through the same function, not traced), so `byte'(x)`, `4'(x)` and `s.a` keep the NAME `x` / `s`, which then binds the module's variable of that name
* witness: a03_let_cast, `int x = 7; let f(x) = byte'(x) + 1; let g(x) = 4'(x);` with `f(20)` and `g(8'h2a)`: main = g1a `f 8 g 7` (the module's 7); verilator 5.054 `f 21 g 10`; `let h(x) = x inside {[1:3]}` is right on both (`h 1`)
* witness: b26_let_struct_formal, `typedef struct packed { logic [3:0] a; logic [3:0] b; } s_t; typedef struct packed { logic [3:0] b; logic [3:0] a; } r_t; s_t s = 8'h12; r_t r = 8'h12; let f(s) = s.a;` with `f(s)` and `f(r)`: main = g1a `1 1`; verilator `1 2` (the layout of the module's `s`, not the actual's)
* witness: c07_prop_cast_outer, `logic [7:0] x = 8'h01, y = 8'h12; property p(x); @(posedge clk) 4'(x) == 1; endproperty assert property (p(y)) $display("pass"); else $display("fail");`: main = g1a `pass`; by §16.8 `4'(8'h12)` is 2 and the assertion fails, verilator `fail`; its twin b14_formal_in_cast / c08 is `cast fail` on both and Verilator is wrong there too (it fails `4'(8'h11) == 1`), so only the hand reading holds for c07
* oracles: iverilog 13.0 `sorry: let declarations (f) are not currently supported.` / `syntax error`: 1 oracle plus the text
* IEEE 1800-2017 §11.12 (ieee1800-2017.txt:13002): a let's non-formal names resolve in the scope of the declaration, so a formal is the argument; §16.8 (:17267-17270): "Names other than formal arguments ... shall be resolved according to the scoping rules from the scope of the declaration of the named sequence."
* cause (read at `2ccf1d4b`): `elaborate/src/ast_query.rs:10-85` `subst_expr` replaces a bare single-segment identifier and recurses into the node kinds it lists; the last arm (:85, `_ => e.kind.clone()`) clones the rest, "multi-segment ident" among them, so a cast and `s.a` are never walked
* note: `Q-LETCAST` (K2) is the declared type of a formal dropped at parse, another cause
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (a03, b26, c07)
* status: OPEN

#### `property-name-two-generate-blocks` — a property or sequence of one name declared in two generate blocks (or a block and the module) is taken from the first, with W3056 · **OPEN**
* symptom: the `seq_table` / `prop_table` of a module are flat text maps, generate blocks are poured in and the first body wins; the second declaration is reported as `property `p` redeclared; first declaration used`, a warning, and the assertion of the second block checks the first block's property
* witness: a09_seq_two_gens, `if (1) begin : g1 property p; @(posedge clk) a |-> a; endproperty assert property (p) $display("g1 pass"); else $display("g1 fail"); end` and `if (1) begin : g2 property p; @(posedge clk) a |-> b; endproperty assert property (p) ... g2 ...` (`a = 1, b = 0`): main = g1a `warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: property `p` redeclared; first declaration used [in top]`, `g1 pass`, `g2 pass`; verilator 5.054 `g1 pass`, `g2 fail`
* witness: b12_prop_genif (the two branches of a generate `if`, `P = 0`, the `else` branch's `p` is `a` with `a = 0`): main = g1a W3056, `end`; verilator `else fail`, `end`; c09_seq_same_outer (a generate block's `p` that is `1'b1` against the module's `p` that is `1'b0`): main = g1a W3056, `g1 pass`, `m pass`; verilator `g1 pass`, `m fail`
* oracles: iverilog 13.0 `syntax error` (no property declaration there): 1 oracle
* IEEE 1800-2017 §16.8 (ieee1800-2017.txt:17267-17270) and §23.9: each declaration belongs to its own scope; two blocks each declaring `p` is legal
* cause (read at `2ccf1d4b`): `elaborate/src/generate.rs:946` `collect_gen_sva_decls` pours the declarations of every generate block into the module's tables, "module-global too" (`instance.rs:909-912`)
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's S7 census (a09, b12, c09)
* status: OPEN

### Delays / events

#### `① auto-local-fork-delay` — a loop-body `automatic` read by a `fork` arm's delay takes the last value · **OPEN**
* An `automatic` loop-body local read by a `fork … join_none` arm's delay (`for (…) begin automatic int id = i; fork begin #(id+1) $display(id); end join_none end`, a common testbench idiom) gives every arm the last value (w09 `id=2 t=3` three times; verilator `id=0 t=1 | id=1 t=2 | id=2 t=3`; iverilog refuses the lifetime): one flattened net per `automatic`
* the fork-local form (w08) is E3009
* verilator
* OPEN

#### `① assertoff-immediate` — `$assertoff` and its siblings reach only the concurrent checkers' reports · **OPEN**
* `$assertoff`, `$asserton` and `$assertkill` reach only the concurrent checkers' reports: a simple immediate, deferred or final assertion's pass and fail actions and its default `$error` keep running while assertions are off (row 19 A14 t2h procedural twins: `Fe t=5`, `Ff t=5`, the default `Assertion failed`; Verilator prints none), its condition is still evaluated (E25 `chk v=-1 t=5`, E29 an `$error` inside the condition's function; Verilator `end`), a system-read action (`$sscanf`, `$value$plusargs`, `$random(seed)`) still writes its destination (G1), and a work-library unit compiled on its own is never gated (R2-4, Q2_worklib `F t=5`)
* §4.5.606 refuses only a module-item deferred assertion beside a control call
* fix in §5.2 row 73
* status: OPEN

#### `assertoff-action-blocks` — a concurrent assertion's own action blocks run while assertions are off · **OPEN**
* A concurrent assertion's own pass or fail action (`assert property (@(posedge clk) a) else $display(…)`) keeps running while assertions are off
* only the synthesized default `$error` is gated (`sva_check.rs`, `in_assert_synth`): `Fc t=25`, `Fc t=35` between `$assertoff` at 22 and `$asserton` at 42, Verilator none (IEEE 1800-2017 §20.11)
* §5.2 row 73's gate
* OPEN

#### `at-star-dyn-handle` — an in-body `@(*)` over a dynamic handle stays stale · **OPEN**
* An in-body `@(*)` over a dyn handle stays stale (compares the handle word)
* iverilog
* also `wait (r6.sum with (item > 3.0))` never wakes on `#2 r6[0] = 3.5` (PRE 01cac4b3 prints nothing, hand `WT 3`; iverilog / sv2v have no `with`: hand only)
* OPEN

#### `wait-heap-container` — a `wait` over a heap container's element or method never wakes · **OPEN**
* A `wait` over a heap container's element or method never wakes when the container's elements are written — queues, dynamic arrays and associative arrays alike: w9_queue_size `wait (q.size == 2)` after two `push_back`, w9_dyn_elem `wait (d[1] == 5)` after `d[1] = 5`, w9_assoc_elem_typed `wait (mem[16] == 8'h5a)` on `[bit [31:0]]`, r4_wait_val_ew / r4_wait_num_ew / r4_wait_exists_ew over `bit [7:0] mem [int]` (`mem[16]`, `mem.num == 2`, `mem.exists(16)`) each print only `end`, no diagnostic, on PRE 77231d42 (verilator `woke t=5` for each, `woke t=5 n=2` / `woke t=5 v=5a` for the `$readmemh` twins r4_wait_num / r4_wait_exists, `t=5 n=2 5a` for sens_wake): the engine re-checks a `WaitCause::Expr` waiter after a net change (`sched/propagate.rs`), and an element write to heap storage is not one
* `always_comb`, `always @*`, `assign` and `$monitor` over the same reads do wake.
* Since §4.5.617 a `$readmem*` into an associative array that any `wait` condition reads (directly, through a method or an element, hierarchically, or inside a called function) is refused by name (E3009) rather than opened onto this
* prerequisite candidate for that refusal and for every heap-container `wait`: a heap write wakes the expression waiters that read its handle
* oracles: verilator
* status: OPEN

#### `task-local-assoc-word` — an associative array declared in a static task's body is one word · **OPEN**
* An associative array declared in a static task's body is one word: `task t; bit [7:0] mem [int]; mem[16] = 8'h5a; mem[17] = 8'ha5; mem[3] = 8'h33;` reads `v=xx xx xx` with an E4002 warning per access (`array word index of top.$itask$t$L.mem … out of range`), and `$readmemh("p.hex", mem)` there warns W4023 `address 16 outside the load range` and reads `v=xx xx` (n2_task_local_ew, n2_task_local = lens e8_static_task_local2; verilator `v=5a a5 33`, `v=5a a5`; the same on PRE 77231d42)
* the static task's body-local takes the inline-task lane (`inline_task_locals.rs` `hoist_one_inline_local`), which has no dynamic-storage handle arm and sizes the `[int]` dimension through `array_dim_extents` as one word (`array_geom.rs`: `Dim::Dyn | Dim::Queue(_) | Dim::Assoc(_) => (0, 1)`, commented "dyn dims never reach the static-extent path")
* note (batch 10's boundary differential review, N5): a STRING array declared in a static task or a void function loses its element writes in the same lane (j3_string_static_kinds, h3_string_md_task, i3_string_md_fn_1d: `[ ]` for `[q]` on main and g1a): §2 `static-routine-string-array-local`; the cause of either is not traced to the lane, only the lane is shared
* verilator
* OPEN

#### `zero-delay-net-read` — a run-time delay net driven by `#0` is read before it lands · **OPEN**
* A runtime delay net driven by `#0` is read before it lands (`schedule_delayed_cas`)
* OPEN

#### `multidriven-delay-dropped` — a resolved multi-driven `wire` drops a run-time delay · **OPEN**
* A resolved multi-driven `wire` drops a runtime delay
* 2 oracles
* OPEN

#### `vm-task-string-formal` — the VM loses a static task's `string` formal · **OPEN**
* `vm` loses a static task's `string` formal (native right)
* OPEN

#### `delay-rounding-leaf` — delay rounding of a real leaf against a sub-precision unit leaf · **SPLIT**
* ⓐ Delay rounding (real leaf vs sub-precision unit leaf)
* SPLIT

#### `negative-delay-fires` — a negative real-time delay fires at once · **BLOCKED**
* ⓒ `#(1ns - 5ns)` fires at once (`real_delay_ticks` clamps)
* status: BLOCKED (a "never fires" tick)

#### `multi-timescale-rounding` — multi-timescale rounding precision · **SPLIT**
* ⓔ Multi-timescale rounding precision
* SPLIT

#### `t0-copy-net-move` — a time-0 copy net takes only its own move · **OPEN**
* A t0 copy net takes only its own move (`alias::copy_nets`)
* iverilog
* OPEN

#### `net-array-dirty-channel` — an unpacked net array is one net on the dirty channel · **OPEN**
* An unpacked net array is one net on the dirty channel
* per-element dirt
* iverilog
* OPEN

#### `level-edge-bit0-wake` — a multi-bit level term beside an edge term wakes on bit 0 only · **OPEN**
* A multi-bit level term beside an edge term wakes on bit 0 only (`state::edge_mask`)
* 2 oracles
* OPEN

#### `ca-lhs-runtime-index` — a non-constant continuous-assign target index is accepted · **OPEN**
* A non-constant CA LHS index is accepted (`delayed_cont_assign_heap_read.rs`)
* verilator
* OPEN

#### `fatal-drops-nba` — `$fatal` drops its step's pending nonblocking update · **HELD**
* `$fatal` drops its step's pending NBA
* HELD

#### `const-select-never-wakes` — a select indexed through a concat, system call or hierarchical name never wakes · **OPEN**
* A constant select indexed through concat / sysfunc / hier name never wakes (`index_provably_live`)
* 2 oracles
* OPEN

#### `t0-body-const-run` — unadmitted time-0 bodies drop a constant's time-0 run · **OPEN**
* Unadmitted time-0 bodies drop a constant's t0 run (`body_suspend_blocker`)
* 2 oracles
* OPEN

#### `header-level-rerun` — the header `Level` waiter re-runs a pending process · **OPEN**
* The header `Level` waiter re-runs a pending process (dS05c)
* 2 oracles
* OPEN

#### `vm-runtime-delay-call` — a run-time delay call runs silently on the VM · **OPEN**
* A runtime-delay call runs silently on `vm` (native loud, W4030)
* OPEN

#### `ca-time-scale` — a continuous assign in another time unit reads `$time` at the wrong scale · **OPEN**
* A CA in another time unit reads `$time` at the wrong scale (`cont_assign_time_read.rs`)
* per-assign multiplier = bump
* 2 oracles
* OPEN

#### `ca-hop-after-batch` — a continuous-assign hop lands after the whole batch · **BLOCKED**
* A CA hop lands after the whole batch
* yield settle + nonblocking UDP (§4.5.539)
* status: BLOCKED (wake-group order has no oracle)
  * t0: Level / Edge processes the t0 settle wakes, read in batch 2 through a CA or port, read x where both oracles read the value (x7, x7b, x7c, x7d, lb1–lb3, b1_ca_hop_noinit; the `always_comb` twin b2 keeps `v=x`)
  * evidence: §4.5.584's patch B (each such process alone in a batch, a settle after each) closed them but merged that process's own wakes into the parked first batch with no settle between — a two-oracle descent (b1: iverilog = verilator `R t=0 v=1 u=1`, B `v=x`) — and was dropped

#### `edge-wait-earlier-edge` — an in-body edge wait sees an earlier edge of its batch · **OPEN**
* An in-body edge wait sees an earlier edge of its batch (`WaitCause::Edge`)
* §4.5.537's rule, then `@(cb)`
* 2 oracles
* OPEN

#### `event-control-unsized-fill` — an unsized literal after an intra-assignment event control loses its width · **OPEN**
* symptom: a lone unbased unsized literal (`'0` `'1` `'x` `'z`) or an unsized based x / z literal (`'hz`) as the right side of an assignment with an intra-assignment event control (`a <= @(posedge c) '1;`, `= @(ev)`, `<= repeat (n) @(ev)`) is lowered at its own one-bit or 32-bit width and zero-extended to the target, where IEEE 1800-2017 §5.7.1 extends it to the assignment's width and §9.4.5 (Table 9-3) evaluates the right side before the event and assigns it after; silent, rc 0; PRE == POST (batch 6's differential lens round 2, local run log RG1; main's re-measure on 86fa310d and 4080c161, local run log; FI1)
* witness: b08, `logic [7:0] a = 8'h5a;... a <= @(posedge c) '1;`: vita `00000001`; iverilog 13.0 `11111111`; verilator 5.054 `11111111`
* witness: p02 (R2/p02_nb_event_one_fill), nonblocking and blocking `'1`: vita `00000001 00000001`; iverilog and verilator `11111111 11111111`; f04 (F/f04_nb_intra_event) `a <= @(posedge c) 'z;`: vita `01011010 | 0000000z`, iverilog `01011010 | zzzzzzzz`, verilator `01011010 | 01011010`; f05 `<= repeat(2) @(posedge c) 'x`: vita `0000000x`, iverilog `xxxxxxxx`, verilator `%Error-UNSUPPORTED: t.sv:4:22: Unsupported: repeat event control`; f48 blocking, 4 bits: vita `5 000x`, iverilog `5 xxxx`, verilator `5 0000`; b09, 70 bits `'z`: vita 69 zeros then `z`, iverilog 70 `z`; b11, 40 bits `'hz`: vita 8 zeros then 32 `z`, iverilog 40 `z`; a22, a named event, `'x`: vita `0000000x`, iverilog `xxxxxxxx`, verilator `00000000`
* controls right: an intra-assignment DELAY (f03 `a = #1 'x`, f47 `a <= #1 'z`, as iverilog), a sized literal (b10 `zzzzzzzz`, as iverilog), and an expression under the event control (p11 `@(posedge c) s + 8'hf0 + '1`, p12; all three tools agree)
* note: §2 let-fill's face FI2 (a `let` whose body is a lone unsized literal) is the same effect through another wrapper; the lens found no shared funnel (p10 loses the width inside `L + 8'd0` while p11 keeps it under an event control); §5.2 Q-LOSSYSPELL's `fill_xz` and `unsized_xz` are 1 on these units (the token before the fill is `)`), so the record does not read them as exempt
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* note: IEEE_CHECKLIST.md's 9.4.5 intra-assignment event control box is empty for this entry (batch 6's re-read)
* witness (2026-11-21, batch 6's differential lens round 3, local run log F5): a_EVN_ev_loc_ps_2s_z, `{m0_8[11:4], m1_65, m2_64} <= repeat (2) @(posedge clk) 'z;`, every piece local: PRE `C:p0=1010000000001010`, iverilog `1010zzzzzzzz1010` (Q-LOSSYSPELL's pulled fix H gave iverilog's); verilator "Unsupported: repeat event control"; its `'0` sibling a_EVR_ev_loc_ps_2s_0 hides it
* status: OPEN

#### `udp-decl-init-t0` — a sequential UDP whose inputs are declaration-initialized misses time 0 · **OPEN**
* symptom: a sequential (level-sensitive) UDP instance whose inputs are set by declaration initializers keeps its `initial` / x output at time 0, where iverilog 13.0 and verilator 5.054 evaluate it once at time 0 with the initialized inputs; the same UDP with its inputs set in an `initial` is right; silent, rc 0; PRE == POST (batch 6's differential lens round 1, local run log D4 G11, and round 2, local run log RG3;, L2-6 FI3)
* witness: c16, `primitive lat (q, d, g); output q; reg q; input d, g; initial q = 1'bx; table ? 0: ?: -; 0 1: ?: 0; 1 1: ?: 1; endtable endprimitive` with `reg d = 1, g = 1; wire q; lat l (q, d, g); initial #1 $display("q=%b", q);`: vita `q=x`; iverilog `q=1`; verilator `q=1`; control n04 (MIN/n04_udp_time0_initial_assign, the inputs set in an `initial`): vita `q=1`
* witness: p04 ` with `initial q = 1'b0`): vita `0 | 1`, iverilog `1 | 1`, verilator `1 | 1`, control p03 (inputs set in `initial`) all three `1 | 1`; v31 (plain, through a macro) vita `0`, iverilog and verilator `1`; v29 (an instance array) vita `00 | 10`, verilator `10 | 10`, iverilog `sorry: UDPs with a range (u [1:0]) are not supported.`; v24 vita `00`, verilator `10`
* note: IEEE 1800-2017 §4.9.1 fixes the time-0 evaluation of continuous assignments and says nothing for a UDP, so the clause is UNVERIFIED and the entry rests on the two oracles' agreement; PROBE_CATALOG.md's §4.5.584 review line (a sequential UDP missing a time-0 0→1 clock edge) is a neighbour; IEEE_CHECKLIST.md's 29.7 box is empty for it (batch 6's re-read)
* status: OPEN

### Diagnostics / artifacts

#### `① strobe-automatic-panic` — `$strobe` / `$monitor` of an `automatic` task variable panics · **OPEN**
* `$strobe` / `$monitor` of an `automatic` task's variable panics (`frame read: no active call window`): k14b, k14c, k14d with no timing control
* k14e and k24, under one, are E3009 since §4.5.611 (they were E3010).
* A static task's inline lane and a re-spawned arm print the shared storage instead (k12 `x=11 x=11`, w04 `x=1 x=1`).
* IEEE 1800 §13.3.2 bars tracing an automatic with `$monitor` (text unverified)
* verilator internal errors, iverilog refuses the lifetime
* no oracle
* OPEN

#### `zero-width-message-shadow` — a zero-width refusal names the width zero where a shadow hides the name · **OPEN**
* A zero-width refusal names the width "zero" where a generate block's typedef, class, interface or module instance, or function shadows the width's name and the fold reads the outer `localparam int N = 0` (t.typedef_label_blk, t.class_mod_unit, t.iface_inst_blk, t.mod_inst_blk, t.fn_bare_label_blk, t.fn_bare_decl_blk; row 65 review round 3): all three oracles refuse with a type or kind error (iverilog "Type names are not valid expressions here", "Unable to bind parameter"; verilator "Data type used where a non-data type is expected", "FUNC but expected a variable", "CELL but expected a variable")
* the claim's any-kind check (`edge_gate.rs` `binding_encloses`) reads the constant tables and `symbols` only
* loud either way, the reason is wrong
* oracles: 3 oracles
* status: OPEN

#### `ascending-hier-bounds-order` — a late-folding part-select of an ascending hierarchical net says out of order · **OPEN**
* symptom: A part-select of a hierarchical net declared ascending whose bounds fold only after elaboration is E3009 "bounds out of order" although they are in order (rb03 `u.g2[gb.A:gb.B]`, rb16; verilator and sv2v `3e000000`): the deferred lane builds its width before the net's direction is known (`width_from_msb_lsb_checked`), and the literal twin's refusal says the net is descending (rb03b)
* fix: name the ascending hierarchical net in both refusals, and build the width in its direction when the lane resolves it
* status: OPEN

#### `replication-count-cap` — a replication count above 2^24 repeats 2^24 times · **RECORD**
* A replication count above 2^24 repeats 2^24 times (`sim_ir::selfwidth::WIDTH_MAX`; `{(32'd0-32'd1){1'b1}}`): an assignment's low bits are right (pin `an_unsigned_wrap_count_still_replicates`), the replication's own width is not
* RECORD

#### `mul-chain-diag-copies` — a re-lowered multiply chain base emits one E4002 per lowering · **OPEN**
* A Mul chain base re-lowered n times emits n E4002 copies
* OPEN

#### `coverpoint-pow-width` — `coverpoint_domain`'s power arm uses the wider operand width · **OPEN**
* `coverpoint_domain`'s Pow arm uses `max(lw,rw)`
* OPEN

#### `run-json-omits-g` — `run.json` omits `-G` · **OPEN**
* `run.json` omits `-G` (§6 OBS-1)
* OPEN

#### `ca-function-reruns` — a continuous assign's user function runs more than once per event · **BLOCKED**
* A CA's user function runs more than once per event
* status: BLOCKED (purity-certification adjudication)

#### `operator-call-twice` — an operator over a call names it twice · **BLOCKED**
* An operator over a call names it twice (`p8 >>> 1`)
* status: BLOCKED (purity-certification adjudication)

#### `wprog-decline-relabel` — `wprog` decline reasons relabelled by §4.5.530 · **RECORD**
* `wprog` decline reasons relabelled by §4.5.530
* RECORD

#### `hex-one-bit-unknown` — the letter case `%h` prints for a 1-bit unknown expression · **RECORD**
* `%h` of a 1-bit unknown expression is `x` (iverilog `X`, inconsistent)
* RECORD

#### `string-nul-byte` — a string literal's NUL byte is kept raw · **OPEN**
* A string literal's NUL byte is kept raw (oracles a space)
* 2 oracles
* OPEN

#### `dumpfile-param-name` — `$dumpfile` of a parameter names the file after the parameter path · **OPEN**
* `$dumpfile(DF)` names the file after the parameter path
* iverilog
* OPEN

#### `shadowed-member-message` — a member read under a shadowing constant gives the generic E3010 · **OPEN**
* `V.x` under a shadowing constant gives the generic E3010 (`bare_const_shadows_net`)
* OPEN

#### `velab-mtime-stamp` — a work-library `.velab` stores unit mtimes, so its bytes differ run to run · **RECORD**
* witness: w2p32 through the work library, `vcmp --work lib` then `velab -L lib --top top`, in two fresh directories on PRE d59629fa: the `lib` files are identical (1efdf4c2), `t.velab` is 425f791b in one and 9fd9a72c in the other, 15 bytes apart at offsets 559–574 beside the embedded unit path `./lib/units/cu_….vu`
* witness: in w2p32 a copied `lib` (new mtimes) gives a third `t.velab`, f99fbf9b)
* cause: by design: the 15th `.velab` trailer (RULEV-MTIME) stores a verified `(mtime, size)` stamp per consumed work-library entry so `vrun` can skip a rehash (`crates/cli/src/lib.rs:612-625`, `stamp_verified` at `crates/cli/src/pipeline.rs:825`)
* note: CONTRIBUTING's determinism rules promise byte-identical output across Linux and macOS and METHOD keeps artifacts byte-identical across platforms, but no rule or test says whether a work-library `.velab` is a byte-reproducible artifact; an explicit-path `.velab` carries the trailer empty (`crates/cli/src/lib.rs:624-625`)
* note: a harness comparing work-library `.velab` files by md5 sees a difference from the stamp alone, so it compares the outputs or masks the 15th trailer
* RECORD

#### `velab-cu-dedupe` — `velab -L` drops a second unit's diagnostic at the same offset · **OPEN**
* symptom: staged `velab -L` drops a second compilation unit's elaboration error when its bound sits at the same offset as the first's, rc 1 kept: `reported_x_bounds` / `reported_bad_bounds` key a bound by `(span.lo, span.hi)` (`elaborate/src/lib.rs:1527-1534`), and composed CUs' spans overlap (`cli/src/staged.rs:133-136`)
* witness: mcu2 (a.sv `logic s; logic [s:0] ya; c u;`, c.sv `module c; logic s; logic [s:0] yc;`, both bounds at 3:10): PRE vita-main 8c970e9b one-shot prints the a.sv:3:10 line `[in top]` and the c.sv:3:10 line `[in top.u]`, rc 1
* PRE's staged `velab -L` prints one line, ``error[VITA-E3009] E-ELAB-UNSUPPORTED: a reference to net/variable `s` is not allowed in a constant range bound [in top]``, rc 1
* witness: mcu (`logic [4'bx:0] ya;` in a.sv, `logic [4'bz:0] yc;` in c.sv, both at 2:10) the same on the S1v-R' prototype pRp: one-shot two lines, staged one, `[in top]`
* note: PRE's own lines share both sets (`const_eval.rs:984-988` Some path, `:1004` None path), so the class is pre-existing
* note: sibling: `velab -L` prints every elaboration diagnostic without a position: PRE `vcmp t.sv; velab -L` on r08_zero_width_after `error[VITA-E3009] E-ELAB-UNSUPPORTED: the width of this indexed part-select is zero; …` `[in top]`, one-shot `t.sv:6:21: error[VITA-E3009] …`
* note: found by S1v premise round 1 (N-4, local run log CARRY; local run log F-N4)
* status: OPEN

#### `zero-width-gate-after-error` — an earlier error turns the zero-width line into a false cause · **OPEN**
* symptom: an earlier error sets the error latch (`had_error`, `driver.rs:383`), so `zero_width_claim_is_sound` (`elaborate/src/edge_gate.rs:589`) answers false and its three consumers (params, `const_eval.rs:1054`, `generate.rs:495`) print a false cause or drop PRE's true zero-width line; rc 1 kept
* witness: j5_zw_param_preerr2 `module m1; logic [Q: 0] y; endmodule` (Q undefined) beside `module m2; localparam logic [7:0] P = 8'hFF; localparam int N = 0; localparam int K = P[0 +: N]; …`: PRE vita-main 8c970e9b prints the `Q` line, then:
  * ``t.sv:5:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `K` value is not a constant: the part-select `P[…]` has no constant-fold arm [in top.u2]``
* witness: with m1 correct (j5_zw_param_inst_pre) PRE gives the true cause, ``parameter `K` value is not a constant: the width of this indexed part-select is zero; an indexed part-select width must be a positive constant (IEEE §11.5.1) [in top.u2]``
* witness: j5_zw_bound_preerr2 (`logic [P[0 +: N]: 0] x;`) and j5_zw_gencase_preerr2 (`case (1) P[0 +: N]: …`): PRE prints only the `Q` line, the zero-width line (j5_zw_bound_pre `t.sv:5:17: error[VITA-E3009] E-ELAB-UNSUPPORTED: the width of this indexed part-select is zero; …`) dropped
* oracles: iverilog `Indexed part select width must be an integral constants greater than zero.`, verilator `Width of bit extract must be positive`; on j5_zw_param_preerr2 verilator stops at `%Error: t.sv:1:19: Can't find definition of variable: 'Q'`
* note: found by S1v premise round 2 (B-2), where a C1 refusal set the same latch (F24 REFUSAL-AS-VALUE through the latch); VAL-2's named latch questions are its home (§5.2 VAL-2)
* status: OPEN

#### `stale-key-refused-spelling` — a prebuilt artifact passes a spelling the parser now refuses · **RECORD**
* symptom: a `.vu` or a work library built by an older vita that accepted a spelling the parser now refuses is still taken by `velab` and run, since the staleness keys are the format, the semver and the schema only (CONTRIBUTING.md:164-168)
* witness: s4c a PRE-built `.vu`, then S1v-Q's `velab` rc 0 and `vrun` `A r=1.500000`; s4d a PRE library, then `velab -L` and `vrun` `A child s=ab` at rc 0
* note: every parser refusal row has it; pre-existing
* status: RECORD

#### `sized-literal-separator-read` — a sized literal's size reader keeps a separator other readers strip · **OPEN**
* symptom: two readers of a sized literal's size keep a separator the main reader strips (`literal.rs:363` despaces): the elaboration-task renderer's `elab_arg_shape` (`trim.parse::<u32>`, no `_` removal) and the parser's struct member width
* witness: et_size_us, module-level `$info("L v=%h", 1_6'hff);`: PRE 56c997be `t.sv:2:3: info[VITA-I3006] I-ELAB-USER-INFO: L v=000000ff [in top]` (the (32, signed) default); et_size (`16'hff`) and the run-time `$display` of `1_6'hff` (k8_size_us_rt) `00ff`
* oracles: verilator `-Info: t.sv:2:3: L v=00ff`; iverilog `t.sv:2: sorry: Elaboration tasks currently only support a single string argument.`; IEEE 1800-2017 A.8.7 `size::= non_zero_unsigned_number` (ieee1800-2017.txt:53664) admits `_` after the first digit, so 16 bits
* witness (loud, lens-sound N5): c05_struct_space `typedef struct packed { logic [8 'd7:0] a; logic [4294967297'd1:0] b; logic c; } t_t;`: PRE = POST E2002 at `t.sv:2:27` (`expected struct member width must be a named integer type or a constant-literal range in v1`), rc 1; iverilog = verilator `L w=11`
* note: PARSE-1's lanes L10 and L13 keep each reader apart (§5.2 PARSE-1); PARSE-1 premise E11, batch 2 lens-sound N5; E11's oracles local run log
* status: OPEN

#### `sysfn-zero-arg-panic` — `$clog2` or `$signed` with no argument panics at run time · **OPEN**
* symptom: a zero-argument `$clog2` or `$signed` in a run-time position passes elaboration and panics the engine, `crates/sim-engine/src/eval/sysfunc.rs:393:39` / `:861:39` `index out of bounds: the len is 0 but the index is 0`, rc 101
* witness: s_clog2_0arg__rt `initial begin #1; $display("rt=%0d", $clog2); end`, PRE = POST rc 101; 10 cells, s_clog2_0arg__ and s_signed_0arg__ in rt, rtassign, task, case and assert positions
* oracles: iverilog `t.sv:9: error: constant function $clog2 does not support 0 arguments.` and `ERROR: t.sv:9: $clog2 requires one numeric argument.`, a segfault on `$signed` (rc 139); verilator `%Error: t.sv:9:47: syntax error, unexpected ')', expecting IDENTIFIER-for-type`
* note: batch 2 lens-diff N-1, not batch 2's (PRE = POST): a crash where the oracles refuse; a census of zero-argument system calls at run time is not taken
* status: OPEN

#### `pkg-param-no-cause` — a package parameter that does not fold prints no cause or position · **OPEN**
* symptom: a package parameter that does not fold says only that it is not a foldable constant, with no position and no cause, where the module body names both
* witness: d_pkg_div0 `package p; localparam int D = 7 / 0; endpackage`: PRE d5ac3b05 ``error[VITA-E3009] E-ELAB-UNSUPPORTED: package parameter `D` value is not a foldable constant [in p]``
* witness: d_body_div0, the same in a module: ``t.sv:2:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `D` value is not a constant: the `/` operation divides by zero, which is `x` and not a constant [in top]``; `4'b1x00 + 1` the same pair
* note: VAL-2 F2; `param_decl_fold` kept each site's own text
* status: OPEN

#### `override-recovery-reread` — a refused override's recovery value is read by a second diagnostic · **OPEN**
* symptom: an override that is not a constant leaves a recovery value that a later declaration reads, so a second line names a width the design does not have
* witness: c4_gate_ovr `module m #(parameter F1 = '1); logic [F1*1100000:0] v; endmodule` with `m #(.F1(n)) u;` over a net `n`: PRE d5ac3b05 the override's W3056 and E3009 lines, then `t.sv:2:3: error[VITA-E3009] E-ELAB-UNSUPPORTED: declared net width 4294967296 exceeds the v1 cap (1048576) [in top.u]`
* note: the default alone gives 1100001; VAL-2 F3
* witness (joined 2026-11-17 at Q-MDRVMIX's park; its fix's premise judge 1, local run log, e02 "PRE precedent"): a refused `defparam` leaves the parameter's default in place and the older multidriver check reads it: e02_precedent_cc, `module child #(parameter int P = 8); logic [15:0] x; assign x[P] = 1'b1; assign x[8] = 1'b0;` with `defparam top.u.P = 4;` in a sibling module: PRE == POST rc 1 `t.sv:10:10: error[VITA-E3009] E-ELAB-UNSUPPORTED: defparam: only a direct-child `instance.param` target is supported (a multi-level path is a follow-on) [in top.s]`, then `error[VITA-E3001] E-ELAB-MULTIDRIVER: net `top.u.x` driven by multiple overlapping continuous assignments` (with P = 4 the two bits are disjoint)
  * oracles: not run on e02; its twin s01_defparam_late (the same refused defparam, local run log): iverilog `P=4 x=zzzzzzz0zzz1zzzz`, verilator `P=4 x=0000000000010000`; the design is refused already, so the second line is a false cause, not a wrong verdict (e01 and s01's own extra E3001 were Q-MDRVMIX's and left with its revert)
* status: OPEN

#### `param-range-net-name-text` — a localparam's range naming a net calls it an undefined name · **OPEN**
* symptom: a `localparam`'s declared range that names module nets says ``undefined name `n` ``, where a net's range over the same names says it is a net
* witness: o_param `logic n, k; localparam logic [n:k] P = 0;`: PRE d5ac3b05 ``t.sv:1:43: error[VITA-E3009] E-ELAB-UNSUPPORTED: undefined name `n` is not allowed in a constant range bound [in top]`` and the same for `k`
* witness: o_net `logic n, k; logic [n:k] v;`: ``t.sv:1:32: error[VITA-E3009] E-ELAB-UNSUPPORTED: a reference to net/variable `n` is not allowed in a constant range bound [in top]``; both rc 1
* note: VAL-3 F-b; oracles not run; `range_bounds_checked` kept both texts
* status: OPEN

#### `wide-name-concat-cause` — a wide name inside a concatenation in a range bound is called undefined · **OPEN**
* symptom: a header parameter wider than 64 bits written inside a concatenation in a range bound is refused as ``undefined name `N` ``, where the same name written alone is refused as wider than 64 bits
* witness: v16_wide_concat `module top #(parameter N = 65'h1_0000_0000_0000_000F);` `logic [{N} - 1: 0] a;` `$display("A ba=%0d", $bits(a));`: PRE 4d1d84bb rc 1 ``t.sv:2:10: error[VITA-E3009] E-ELAB-UNSUPPORTED: undefined name `N` is not allowed in a constant range bound [in top]``
* witness: v17_wide_plain, the same with `logic [N - 1: 0] a;`: PRE rc 1 ``t.sv:2:10: error[VITA-E3009] E-ELAB-UNSUPPORTED: `N` is wider than 64 bits, so it has no integral constant value for a width / range bound (select the bits you need, or declare a narrower localparam) [in top]``
* oracles: iverilog ``warning: verinum::as_long truncated 65 bits to 63, returns 14`` then `A ba=15` on both, verilator ``%Error: t.sv:2:14: Value too wide for 32-bits expected in this context 65'h1000000000000000e`` (v16; v17 at `t.sv:2:12`)
* note: `const_fold_descends` (`elaborate/src/const_bound.rs:288`) lists `K::Paren` to `K::Cast` and no `K::Concat` (`:292-302`); its doc says the kinds "are exactly the `ExprKind`s that [`Self::const_eval_in_scope`] has a fold arm for" (`:272-273`), and that fn has a `Concat` arm (`elaborate/src/const_fn.rs:146`)
* note: on Q-SYMMIX's P0 (three edits, one of them `| K::Concat {.. }` in that list; local run log) v16 prints v17's line at rc 1; which edit moves it is REVIEW-ONLY
* note: Q-SYMMIX (C) grounding K2 and its plan's filing F2; the class line is in §5.2 Q-VALRULES
* status: OPEN

#### `profile-var-init-position` — a declaration initializer's profile row names its scope's first initializer · **RECORD**
* symptom: with `--obs-dir --obs-procs`, `run.json`'s process row of kind `var_init` gives one position per scope's flush of declaration initializers, the first initializer's, so a second initializer in the same scope (`y` below) is reported at the first one's line and column; PRE == POST (Q-MDRVMIX's fix, premise judge 2, B-2 and D7, local run log; filed 2026-11-17 at Q-MDRVMIX's park, not caused by batch 5)
* witness: d7_q01p_profile, `logic [3:0] a = 4'h1;` at 2:19 and `logic [7:0] y = 8'h3;` at 3:19 in `top`: PRE == POST `run.json` row `{"kind": "var_init", "scope": "top", "file": "t.sv", "line": 2, "col": 19}` for the one flush of `a` and `y`
* note: Q-MDRVMIX's fix read this position for a declaration initializer's writer and printed `a`'s 2:19 for `y` (premise judge 2 B-2, cells b10, b17, d7_q01); its re-entry prints no position for a declaration initializer (PLAN3.txt)
* oracles: none apply (`run.json` is vita's own artifact; the source positions are the check)
* status: RECORD

#### `mcu-velab-varies` — a multi-unit work-library `.velab` differs run to run on one binary · **OPEN**
* symptom: the same multi-compilation-unit design compiled into a work library and elaborated twice by ONE binary gives two `.velab` files of different sizes: cell m02: `pre1.velab` 778 bytes and `pre2.velab` 783 bytes with identical `lib1.toml` / `lib2.toml`, the first 724 bytes equal and 54 bytes differing from offset 725 (`cmp -l`) before the shorter file ends; PRE vs PRE, not a batch 6 change (batch 6's differential lens, local run log; I3)
* why it is filed apart from §2 velab-mtime-stamp: that entry's witness is a fixed 15-byte stamp at fixed offsets, by design (a verified `(mtime, size)` per consumed work-library entry); here the length moves as well, and whether this is the same stamp encoded at a varying length is not measured; CONTRIBUTING's determinism rules promise byte-identical artifacts, and main names the case to the owner (
* status: OPEN

#### `port-named-twice` — a port connected twice by name is accepted · **RECORD**
* symptom: an instance that connects one port twice by name (`ch u(.a(x),.a(y),.b(y),.o(o));`) gets no diagnostic, where IEEE 1800-2017 §23.3.2.2 (l.32625-32629) says "Multiple module instance port connections are not allowed." and calls `A ia (.i (a),.i (b), …` illegal; PRE == POST (batch 6's soundness lens round 3, local run log O-2, observation)
* witness: h25: PRE prints only the other error of the cell, `t.sv:6:6: error[VITA-E3002] E-ELAB-PORT-MISMATCH: instance of `ch` has 4 positional connection(s) but the module declares 3 port(s) [in top.u2]`, nothing for `u`; the double connection alone was not run and no oracle was run (UNVERIFIED as an accept, so RECORD)
* note: §5.2 Q-WEXTPOS's debug check H15v (i) keys a port's connection by its node, so two different nodes on one port fire it (Q-WEXTPOS.md, fix S); a refusal here would make that check's case illegal
* status: RECORD
* batch 9 (2026-12-16, the differential review's F9 and Q-NAMERES S3's premise N4): the accept is measured, so this is no longer an observation only: `m u(.a(x), .a(y), .b(z));` runs `B28 1`, the first `.a` taken (b28_dup_named_conn; PRE = batch 8's binary `c6115da5` = §4.5.658's tip `132563c1`, re-run at batch 9's landing); iverilog 13.0 `t.sv:2: error: port ``a'' already bound.`, verilator 5.054 `%Error: t.sv:2:46: Duplicate pin connection: 'a'`; a duplicate named parameter connection runs `R o=8` (iverilog 13.0 `R o=8`, verilator `Duplicate parameter connection`) and a duplicate port `R y=1` (a_dupparam_conn, a_dupport); S3 binds a named connection in the target's list and keeps PRE's text rule here, not flipped

#### `over-limit-width-text` — an over-limit width refusal prints a saturated width · **OPEN**
* symptom: the over-limit refusal at the two existing edge refusals prints the part-select's width saturated at u64, not its true width: on `v[W:0]` with W = 64'hFFFF_FFFF_FFFF_FFFF it prints "(18446744073709551615 bits)" where the select is 2^64 bits wide (part_width saturation); PRE's, unchanged by Q-LOSSYSPELL's fix H
* note: a refusal's number is a claim of the diagnostic (IEEE 1800-2017 §6.9.1, l.4294-4295, lets the implementation set the limit; the text should state the width it refused)
* status: OPEN

#### `unconnected-input-reads-x` — an unconnected input port reads x where IEEE gives z · **OPEN**
* cause: the unconnected input's value; W3056 itself says the port floats at `z`
* witness: b47_named_open (`input logic [3:0] a` left open by `.a()`, read through `assign b = a`); PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `3fda037d` (`132563c1`), re-run at batch 9's landing: PRE = POST `` warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: input port `a` left unconnected — it floats at `z`, and every value the instance derives from it is unknown (tie it off explicitly) ``, then `B47 xxxx`
* oracles: iverilog 13.0 `B47 zzzz`; 1 oracle + IEEE
* IEEE 1800-2017 §23.3.3.3 (ieee1800-2017.txt:32800-32801): "If left unconnected, it shall have the value 'z."
* note: batch 9's differential review, round 1 (F7); loud by the warning, the printed value is still wrong
* status: OPEN

### Performance (open, recorded)

#### `ca-call-reevaluates` — a continuous assign with any call re-evaluates six times · **BLOCKED**
* A CA with any `Call` / `SysFunc` re-evaluates 6× (`levelize.rs` `expr_is_pure_of_nets`)
* status: BLOCKED (purity-certification adjudication)

#### `per-bit-coerce` — 2-state coercion still runs bit by bit (`coerce_two_state`) · **OPEN (part)**
* Per-bit `coerce_two_state` survives (`inline_fn.rs` R2, `lower_prim_cast`)
* status: OPEN (R2, the rest BLOCKED: declared width)

#### `operand-width-coerce` — coercing at the operand's width is ~10× faster where it is declared · **PERF**
* Coercing at the operand's width is ~10× faster where the width is declared
* PERF

#### `size-cast-seal-wprog` — a size-cast seal falls out of `wprog` on three axes (no compile arm) · **PERF**
* The size-cast seal leaves `wprog` on three axes (`Expr::Call` has no `compile_node` arm)
* PERF

#### `const-walk-three-times` — constant width and sign walk the tree three times · **PERF**
* Constant width / sign walk the tree three times (`eval_const_env_self`)
* PERF

#### `wildcard-eq-chain-cost` — a left-leaning `==?` chain costs 2^depth · **PERF**
* A left-leaning `==?` chain is 2^depth
* PERF

#### `nterm-sum-localparam-cost` — an n-term `1+…+1` localparam costs superlinear time · **PERF**
* symptom: a localparam whose value is an n-term sum `1+1+…+1` takes superlinear time: 2000 terms 0.14 s, 8000 3.4 s, 30000 killed at 30 s; the same sums as a struct member width stay at 0.07 s
* witness: e_add_lp_8000 `localparam P = 1+1+…+1;` (8000 terms), `$display("L P=%0d", P);`: PRE `L P=8000` in 3.45 s, POST 3.39 s; PRE = POST at every n
* note: batch 2 lens-sound N6, not batch 2's
* status: PERF

#### `bound-over-i32-folds-twice` — a declared bound above `i32::MAX` runs its constant function twice · **PERF**
* symptom: a declared bound whose self-determined value is above `i32::MAX` takes the router's path C, which folds it a second time, so a constant function in it runs twice
* witness: c1_call_small and c2_call_big, 40 nets each `logic [f(i): f(i) - 3] w<i>;` over `f` looping 20000 times, returning 3 or `64'h1_0000_0003`: PRE d5ac3b05 6.78 s and 13.48 s, one run each
* note: VAL-3 F-a: PRE's cost, kept by VAL-3, which does not edit the router; R6.1 reads both values (§5.2 VAL-3); no oracle (cost)
* status: PERF

#### `instarr-prepass-map-clone` — the instance-array prepass clones eight whole parameter maps per array · **PERF**
* symptom: the instance-array prepass (U3 SIDE8: `side_snapshot` / `side_restore`, `bound/undo.rs`) clones eight whole maps per array, so its cost grows with the arrays times the names alive
* witness: 1,500 arrays 0.64 s, 3,000 2.15 s, 12,000 not done in 30 s, with 400 names alive; one run each
* note: BIND-1 plan F-c: PRE's cost, kept by BIND-1a, which moves the snapshot into `bound/undo.rs` unchanged; cost_bind1's y_inst_array heats 3000 SIDE8 pairs; no oracle (cost)
* status: PERF

#### `disable-fork-loop-quadratic` — a loop of `fork .. join_any disable fork;` costs the square of its rounds · **PERF**
* symptom: the usual transaction with a timeout (`fork <work arm> <timeout arm> join_any disable fork;`) in a loop takes four times as long for twice the rounds, so a long testbench run meets it; the output is right
* witness: m10000 .. m160000, `module top; int done_n = 0; int i; initial begin for (i = 0; i < 10000; i++) begin fork begin #1 done_n++; end begin #100 $display("timeout"); end join_any disable fork; end $display("%0d %0t", done_n, $time); $finish; end endmodule`: main prints `10000 10000` and `/usr/bin/time -l` gives 0.95, 3.48, 13.3 and 52.2 G instructions retired (user 0.07, 0.29, 1.15, 4.67 s) for 10000, 20000, 40000 and 80000 rounds, one run each, g1a 0.95, 3.48, 13.3 and 52.2 G (user 0.08, 0.30, 1.16, 4.74 s); each doubling costs 3.7 to 3.9 times; main's earlier measure of the released build for 10k, 20k, 40k, 80k and 160k rounds: 0.09, 0.34, 1.25, 5.24 and 25.8 s of CPU, verilator 5.054 80k rounds in 0.29 s (not timed again)
* cause (read at `2ccf1d4b`): `sim-engine/src/sched/kernel.rs:378-400` `k_disable_fork` walks the whole `activities` arena at every call (`for (aid, a) in self.activities.iter().enumerate()`, :388) and skips the dead ones, and a killed arm is only marked `dead` (:411); whether its slot is ever returned to `free_activities` (`sched/mod.rs:472`) was not checked
* note: in an automatic task the same shape is refused: `task automatic xfer(input int i); fork ... join_any disable fork; endtask` is E3009 "frame task `xfer` body uses a `disable fork`" (k10000, k20000; verilator `10000 10000`), `loud-promotions.md` §0-B `frame-fork-rewalk`
* candidate for batch 11: a killed or a finished arm leaves the list, or the list is rebuilt when more than half of it is dead
* pre-existing: main (batch 9's binary `132563c1`) and g1a (batch 10's group-1 build, md5 `c51a39e5`) print the same lines, run at batch 10's round-2 docs against `2ccf1d4b`
* source: batch 10's `ref` planner, measured by main (2026-12-24)
* status: PERF

### Oracle splits (recorded, not chased)

#### `explicit-after-wildcard-type` — an explicit import after a wildcard import of the same type name
* an explicit import after a wildcard import of the same type name (`import p::*; import q::s_t;`, n02, §4.5.609 review) — verilator binds `s_t` to p's type (`A o=09`), sv2v → iverilog to q's (`A o=95`, as Icarus Verilog does on the untyped twin)
* vita = sv2v and iverilog (PRE untyped and POST typed `A o=95`)
* split

#### `let-shadow-width` — a `let` declaration shadowing an outer parameter read as a constant width
* a `let` declaration shadowing an outer parameter read as a constant width (t.let_label_blk, t.let_decl_mod_unit; row 65 review round 3) — no oracle (iverilog sorry, sv2v a parse error, verilator an internal error or "VAR but expected a task/function"): PRE reads the outer parameter, also at run time (`n=0`), and row 65's zero-width claim refuses it as zero

#### `negative-signed-width-operand` — a negative signed width operand
* a negative SIGNED width operand (`f[0 +: -4'sd2]`) — iverilog, sv2v and verilator read its 4-bit pattern as 14 (`0def`)
* vita refuses it as negative (E3009, §4.5.601 RC1), as it refuses `f[0 +: -1]` (iverilog and sv2v read one bit, verilator refuses)
* loud, recorded

#### `static-local-loop-read` — a static function's local read before its write in a loop, across calls
* a static function's local read before it is written in a loop body, across calls at time 0 (row-25 lens r2 d04 `g[2*i +: 2] = t; t = a[2*i +: 2];`, frame lane) — vita (PRE, §4.5.615) and verilator `z=01110010` then `z=10001101`, iverilog and sv2v → iverilog `z=011100xx` then `z=10001110` (the call count of a static function at time 0)
* split

#### `select-whole-waiter-order` — select vs whole-net level waiter order
* select vs whole-net level waiter order — split (vita = verilator)

#### `deferred-assert-maturity` — deferred-assertion report maturity
* deferred-assertion report maturity — no oracle (vita hand-IEEE §16.4)
* local run log `for (int i..) assert #0 (a[i]) else $display(..)`: native, vm and interp `A bad0 3|A bad0 3|A end`, verilator `A bad0 0|1|2|3|0|2|3|0|2|3|A end`, q_def2 `assert final` the same class

#### `real-into-string` — a real stored into a string
* a real stored into a string — no oracle (vita the element rule)

#### `t0-no-definite-driver` — time-0 wake and edge of a driver with no definite bit
* t0 wake / edge of a no-definite-bit driver — split (vita by value, §9.4.2)

#### `zero-delay-ca-visibility` — zero-delay continuous-assign update visibility
* zero-delay CA update visibility — split (vita: first `#0` promotion)

#### `t0-const-always-order` — time-0 Active order around an all-constant `always @(K)`
* t0 Active order around an all-constant `always @(K)` — split

#### `after-finish-step` — what runs after `$finish` in its step
* what runs after `$finish` in its step — split

#### `packed-dims-unpacked-typedef` — packed dims before an unpacked typedef name
* packed dims before an unpacked typedef name — split (vita = verilator)

#### `untyped-init-width` — init width of an untyped sum that carries out
* init width of untyped `4'd15 + 4'd1` — split (vita = iverilog 16)

#### `unsigned-64-modulo` — 64-bit unsigned `%`
* 64-bit unsigned `%` — iverilog self-contradicts

#### `cross-scope-init-race` — cross-scope time-0 declaration-init race
* cross-scope t0 decl-init race
* iverilog expression-force — do not chase (runtime `-0.0` events: §4.5.618, its rendering: §4.5.619; the rest is ENG-1b, ENG-1c)

#### `nan-delayed-ca` — a delayed continuous assign re-evaluated with identical NaN bits
* a delayed continuous assignment re-evaluated with identical NaN bits after another operand moved (Q-NANDCA, ENG-1 r2 D13) — vita lands at the old time (`t=7`), iverilog and sv2v reschedule (`t=8`), verilator does not converge: vita re-decides a delayed right-hand side on settle passes without an operand change, so identical NaN bits are one value (`value::real_values_same`, ENG-1c) where IEEE 754 says `NaN != NaN`
* the same at step (c) (ENG-1c mutant N5, pin `d13c`: the right-hand side returns to the landed NaN bits while `1.0` is pending — vita drops the pending value, `W t=3 | F t=12`; iverilog = sv2v `W t=3 | W t=13 | F t=13`; verilator does not converge; the non-NaN control k1: vita = iverilog = sv2v t=12)
* following iverilog needs per-assign operand-change tracking
* recorded split

#### `delayed-ca-rise-fall` — an integral delayed continuous assignment's rise / fall
* an integral delayed continuous assignment's rise / fall — vita and iverilog take the largest delay among the changing bits (`sched/wait_fork.rs` `transition_delay`), verilator the whole-vector rule of IEEE 1800 §10.3.3 (ieee1800-2017.txt:10342-10345): T07 first drive vita = iverilog `W t=13`, verilator `t=2`
* Q1p `-1 -> 1` sign-extended into 8 bits vita = iverilog `t=21`, verilator `t=24`
* F2c, F2e3
* split (vita = iverilog)

#### `z-into-real-delay` — z into a `real` destination under rise, fall and turn-off delays
* z into a `real` destination under `#(rise, fall, turnoff)` (`assign #(1,4,2) b = i;`, `i` 5 -> `'z`, ENG-1c O1) — no oracle (iverilog rises on every real transition, `t=11`; verilator never lands the z): vita stores 0.0 and takes the fall delay (`t=14`), the value rule every real destination follows
* PRE took the turn-off delay (`t=12`)
* hand-IEEE

#### `stime-cast-sign` — `$stime` sign under a cast
* `$stime` sign under a cast — split (vita unsigned, 1364 §17.7.2)

#### `cross-pkg-const-recursion` — cross-package const-function recursion
* cross-package const-function recursion — vita = hand-IEEE

#### `string-override-w3056` — a string parameter override prints one spurious W3056
* `#(.S("str"))` prints one spurious W3056 (value right)

#### `untyped-minus-narrow` — untyped `K - 20` over `bit [3:0]`
* untyped `K - 20` over `bit [3:0]` — split (vita = verilator 32 bits)

#### `real-bitvector-inline` — real beside a bit-vector inline region
* real beside a bit-vector inline region — split

#### `vl-import-order` — import precedence
* import precedence — verilator binds the first import of a name, explicit or wildcard (D21 `import pb::P; import pa::*;` the explicit `P`; D22 and X1 the wildcard's; Iab_sel, D40 the first of two wildcards)
* iverilog, sv2v and §26.3 let an explicit import win wherever it is written and refuse two wildcards: verilator is no oracle there

#### `gen-forward-references` — forward references in a generate scope
* forward references in a generate scope — not a split (§4.5.592): IEEE 1800-2017 §26.3 binds a reference other than a call only to a declaration before it, else in the next outer scope, else it is illegal (its Example 1: "line 2 initializes p::x. Line 4 initializes top.b.x."), and iverilog follows it (``Unable to bind parameter `K' in `top.gb'`` … `Check for declaration after use.`)
* sv2v and verilator bind scope-wide and contradict the example (Z0a, Example 1 without its illegal line: iverilog `px=1 bx=2`, sv2v `px=z bx=2`, verilator `px=0 bx=2`; parameter twin Z0b: iverilog `l2 X=1`, both others `l2 X=2`): they are disqualified on this axis, so a forward-reference cell is decided by iverilog and §26.3, never by their majority

#### `inline-task-enum-label` — a static inline task's body-local enum label beside a module constant
* a static inline task's body-local enum label beside a same-named module >64-bit, string or real constant (Ef*_tk2) — split (iverilog the module constant, verilator the label `r=1`, sv2v cannot parse)
* vita takes the label beside a narrow constant and the module constant beside the others (`r=0`, `16706`, `3`)

#### `interface-use-before-decl` — use before declaration in an interface
* use before declaration in an interface — loud kept (= iverilog)

#### `pkg-const-override-ascending` — a package-constant override over an ascending range
* `#(.P(pk::PA + 0))` over `[0:35]` — split (`pkg_const_layout_override.rs`)

#### `unstored-string-cast` — `%s` of an unstored `string'(e)`
* `%s` of an unstored `string'(e)` — split (vita = verilator)

#### `string-cast-spellings` — string-cast spellings with at most one oracle
* string-cast spellings with ≤1 oracle — stay loud

#### `always-star-t0` — `always @*` at time 0, and one reading only a constant
* `always @*` at t0 (no pass until an input changes, = iverilog and §9.2.2.2; verilator runs it) and reading only a constant — split

#### `gen-unlabelled-begin` — unlabelled `begin` in a generate region
* unlabelled `begin` in a generate region — split (vita = iverilog)

#### `gen-net-named-function` — unlabelled generate net beside a same-named function
* unlabelled generate net beside a same-named function — split (vita = iverilog)

#### `repeated-nonansi-port` — repeated non-ANSI header port
* repeated non-ANSI header port — split

#### `nonfinite-real-integral` — non-finite / out-of-range real into an integral
* non-finite / out-of-range real into an integral — split

#### `override-equals-default` — an override equal to the default
* override equal to the default: verilator is no oracle there

#### `hier-select-scaled-param` — a hierarchical select sized by a scaled hierarchical parameter
* `u.w[u.P*2-1:0]` — split (iverilog rejects)

#### `bits-hier-real` — `$bits` of a hierarchical real
* `$bits(u.r)` of a hierarchical real — split (vita = verilator 64)

#### `const-term-suspending` — a constant event term beside a live one, in a suspending body
* constant term beside a live one, suspending body — split (vita = verilator)

#### `const-term-edge` — a constant event term beside an edge term
* constant term beside an edge term — split (vita = iverilog)

#### `wait-on-constant` — an in-body wait on a constant
* in-body wait on a constant — split (vita = verilator)

#### `named-event-constant` — a named event beside a constant
* named event beside a constant — split (vita = verilator)

#### `const-equals-default-event` — a constant equal to a variable's default as an event term
* constant equal to a variable's default as an event term — split

#### `t0-nba-live-term` — a time-0 nonblocking or `#0` write of a live term
* t0 NBA / `#0` write of a live term — split (vita = iverilog)

#### `glitch-in-body-wait` — a same-step glitch under an in-body wait
* same-step glitch under an in-body wait — split (vita = verilator)

#### `net-only-level-list` — a net-only header level list at time 0
* net-only header level list at t0 — split

#### `same-time-resume-order` — same-time resume order
* same-time resume order (wake group, fork arms, t0 hierarchy, `wire #0`) — split

#### `strobe-before-monitor` — `$strobe` before the first monitored change
* `$strobe` before the first monitored change — split (vita = verilator)

#### `g-decimal-overflow` — a `-G` decimal beyond 32-bit signed
* `-G` decimal beyond 32-bit signed — split

#### `sign-keyword-real` — a sign keyword with no range beside a real
* sign keyword with no range beside a real — split

#### `realtobits-integral` — `$realtobits` of an integral
* `$realtobits` of an integral — split (`integral_to_f64`)

#### `pkg-enum-label-const` — a package-body enum label named like a constant
* package-body enum label named like a constant — split
* witness (batch 4 pins, `bind_pins.rs` n14_pkg_import_label_range's input q2b2): q's `localparam logic [19:5] A = 15'h0035;`, in p `import q::*;` then `typedef enum logic [11:4] {A = 'h35, B} e_t;` and `function automatic logic [A[8:5]:0] f(input int x);`, top's `localparam logic [31:0] A = 32'h35;`, `$display("A %0d %0d", $bits(p::f(1)), p::A)`: PRE = POST rc 0 `A 6 53`
* q2b2: iverilog vvp `A 1 53`; verilator --binary run `A 11 53`, lint rc 0 `%Warning-WIDTHTRUNC: t.sv:7:55: Operator ASSIGN expects 11 bits on the Assign RHS, but Assign RHS's VARREF 'x' generates 32 bits.`; vita 6, iverilog 1, verilator 11: no oracle agreement
* q2b2 variations: q's `[19:4]` gives `A 11 53`, p's label `'h3f` gives `A 16 63`, q's value `15'h001f` and top's `A` (`32'h1E0`, `int 7`) leave `A 6 53`

#### `negative-part-select-bound` — a negative signed part-select bound
* negative signed part-select bound — split
* vita mixes both readings

#### `comb-t0-pass-order` — time-0 passes of several `always_comb` / `always_latch` blocks
* `always_comb` / `always_latch` t0 passes of several blocks — split (vita forward source order, one per batch with a settle after each; iverilog reverse source order; verilator dependency order): from a quiet source a forward chain reports at t0 in iverilog only (tg1, tg3, tg4, tg6, tg8, tg10, tg13, tg14), a consumer-first chain in vita only (§2 🆕 AA)

#### `comb-read-before-pass` — a declaration-fed `always_comb` read at time 0 before its pass
* a constant or declaration-fed `always_comb` read at t0 before its pass (an `initial`'s first slice, a reader another t0 write woke, a t0-posedge flop: q_const_comb_first, s583_v01, s583_v03, x3, r1, r2, f2, f2b) — split (vita = iverilog `xx`; verilator the value; after one `#0` vita reads the value, iverilog `xx`)

#### `comb-t0-run-count` — `always_comb` run count at time 0 when an input changes at time 0
* `always_comb` run count at t0 when an input changes at t0 — split (vita = iverilog twice: the woken pass, then the implicit one; verilator once; d1b iverilog once)

#### `gated-clock-edge-dedup` — gated-clock edge dedup at time 0
* GATED-CLOCK edge dedup at t0 (`reset_edge_seen_marks` now runs at t0 in every comb design): an edge from a settle-woken comb pass is deduped, one from an implicit pass re-fires (g1) — split (vita = iverilog on the woken pass's edge, neither on the implicit pass's)

#### `implicit-pass-zero-resume` — an implicit time-0 pass's wakes against a promoted `#0` resume
* an implicit t0 pass's wakes against a promoted `#0` resume (c3, c4: iverilog `s=x g=x`, verilator `s=1 g=1`, vita `s=1 g=x`; fj1, a fork arm's `#0`) — split
* vita matches neither (a legal §4.7 order)

#### `comb-port-chain-slots` — comb time-0 pass slots in a port chain, a checker and a named event
* comb t0 pass slots in a port chain (t3g: vita = verilator, iverilog reports at t0), a first-batch-woken checker reading an implicit-only comb (t3k: vita = iverilog's two W4031) and a named event a comb's t0 pass triggers (n1: vita = iverilog `E1 t=0 y=01`, verilator nothing) — split

#### `self-timed-before-initial` — a self-timed `always` written before the `initial` that drives it
* a self-timed `always` (no header) written before the `initial` that drives it, at t0 — split (vita = iverilog: source order, a `unique` miss on x reports at t0; verilator starts the `initial` first): s1s_case (iverilog `Time: 0`, `Time: 1`), s3_case (`Time: 0`, `Time: 2`), s1s_selftimed_first, s3_child_selftimed_tbL (the `if` chains, §4.5.585), s583 v04

#### `held-assign-t0-read` — a time-0 read of a held continuous assign's output before release
* a t0 read of a held continuous assign's output, or of an assign below it, before the release (an `initial`'s first slice): vita `z` on a net, `x` on a variable (hand-IEEE §6.8)
* iverilog `z`
* verilator the value from the declared defaults when it runs the assign first (a6, a7 `i0 y=01`) or 2-state `0` when it runs the `initial` first (a2 `i0 y=00`) — split
* both tools order a continuous assign and an `initial` both ways in other designs (T2a, a2, T3), and an assign with only constant arguments keeps PRE's place before the processes (a4 = verilator; iverilog after) — `t0_call_cont_assign_hold.rs` race pins

#### `overcap-typedef-bits` — `$bits` of a typedef wider than the v1 cap gives a value
* witness: hz2_wide33td `parameter [32:0] PW = 33'h1_0000_0003;` `typedef logic [PW: 0] t_t;` `$display("A bt=%0d", $bits(t_t));`
  * PRE d59629fa `A bt=4294967300` at exit 0
  * iverilog `A bt=4`
  * sv2v → iverilog `A bt=4294967300` (sv2v spells the `$bits` value itself)
  * verilator `%Error: t.sv:3:18: Value too wide for 32-bits expected in this context 33'h100000003`
* note: a net of that width is loud (hz1n_wide33net, `declared net width 4294967296 exceeds the v1 cap (1048576)`)
* only the typedef read by `$bits` passes
* note: no Q-SYMMIX design changed it (P3 kept PRE's spelling), so it waited on Q-VALRULES fix (d)
* note: fix (d)'s slice A (§4.5.636) is structure only and keeps PRE's values, so it now waits on Q-PARAM2STATE's S1v (a bound past `integer`: the bound range rule and R1c)
* source: local run logs section 3

#### `typed-signed-bound-oracle-split` — verilator and sv2v read a typed signed negative range bound as unsigned
* witness: q33e_mod_typed_mdnet `localparam logic [3:0] U = 4'd1;` `localparam logic signed [3:0] S = -4'sd2;` `logic [U:S][1:0] n;`: PRE = iverilog `A bn=8 sz=4 l1=1 r1=-2 n1=11 nm2=00 s=-2 sn=1`
* verilator `A bn=28 sz=14 l1=1 r1=14 n1=00 nm2=00 s=-2 sn=1`
* sv2v → iverilog `A bn=28 sz=14 l1=1 r1=-2 n1=00 nm2=xx s=-2 sn=1`
* note: each tool contradicts itself in one run (verilator: `S` is -2 as a value and 14 as a bound; sv2v: 14 elements over `[1:-2]`), so neither is an oracle on this axis (METHOD)
* IEEE 1800-2017 §6.9.1 (ref:4258-4259) makes each bound its own constant expression

#### `const-product-range-split` — a range bound over a product that overflows 64 bits
* is_range `logic [((3037000500 * 3037000500) % 1000) - 190: 0] x;` `$display("L w=%0d", $bits(x));`: PRE 56c997be `L w=1` rc 0, iverilog `L w=191`, verilator `L w=3`; with 32-bit operands (is_range_ok, `30370005`) all three `L w=598`
* note: PARSE-1 premise E6: the three tools fold the overflowing product apart, and vita's 1 bit agrees with neither; kept byte-equal by PARSE-1

#### `untyped-param-product-width` — an untyped parameter over a product that overflows 64 bits
* witness: `localparam P = 3037000500 * 3037000500;` `parameter int Q = 3037000500 * 3037000500;` with `$bits(P)`: PRE d5ac3b05 = POST `A p=145474192 q=145474192 r=-9223372036709301616 bp=33`
* oracles: iverilog `p=9223372037000250000 bp=65`, verilator `p=145474192 bp=32`; for the typed `Q` all three `q=145474192`
* note: batch 3 lens-sound N7: the untyped width splits the oracles, so `value_rules.rs`'s note is narrowed to the typed case (§5.2 VAL-1); PRE = POST

## 3. loud → correct-support candidates (all loud = safe, additive)
