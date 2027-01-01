# Probe catalog — defects found outside the real-design path

This file records pre-existing defects measured OUTSIDE a slice's fix path: probe grids, operator sweeps, or adversarial lens findings outside the slice table. Each entry preserves the repro and verbatim oracle values so nothing found in review is lost.

It is not a queue and not a progress measure. Rows move to `ROADMAP.md` on one of three triggers:

1. a workload-corpus design hits it (`crates/corpus-runner`, [study/03](study/03-workload-corpus.md));
2. it lies inside the fix path of an active goal-chain row;
3. an external report reproduces it.

Frozen [frozen-silent-wrong.md](backlog/frozen-silent-wrong.md) entries stay in the backlog under the same rule.

Total recorded entries: **165**.

### PC-001 — §4.5.563 review (the `ibex` testbench)

- **Defect & Repro:** vita's single-writer check for `always_ff` (IEEE 1800-2017 §9.2.2.4) covers whole variables only. `initial done = 1'b0;` beside `always_ff @(posedge clk) done <= 1'b1;` is `E3001 E-ELAB-MULTIDRIVER`, but the same two writers on an array element (`initial mem[3'd2] = 32'h11;` / `always_ff … mem[a] <= 32'h22;`), on an element's part-selects (`mem[a][7:0] <= …`) or on a vector's part-select (`w[7:0] <= 8'hab;` beside `initial w = 32'h0;`) run with exit 0. The values agree with iverilog (`m2=00000022`, `m2=0000cdab`, `w=000000ab`), which accepts all four including the scalar; verilator `-Wall` flags MULTIDRIVEN on the scalar only. A missing diagnostic, not a wrong value
- **Measured by:** soundness lens p1–p4, differential lens tw_arr / tw_scl; re-run by the slice
- **Code site:** the E3001 multi-driver check in elaborate

### PC-002 — §4.5.564 review (the return-variable rewrite)

- **Defect & Repro:** CLASS — the §4.5.418 flat rewrite of a multi-dimensional packed FORMAL or PARAMETER (`c[i][j]` → a flat `+:` over `c`) diverges on five facets, each measured on PRE with a formal: (1) an INNER index outside its dimension aliases the neighbouring element — `rd(12'h5a3, 1, 7)` reading `c[i][j]` of `logic [2:0][3:0] c` answers bit 11 (`0000`; IEEE §7.4.6 x, vita's own multi-dimensional variable x), an `inout` formal written at (1, 5) flips bit 9 (`7a3` for `5a3`), `P[1][j7]` of a packed parameter reads `0`; (2) an index with an operator is evaluated at the 32-bit offset width, not its own (`c[q + 1'b1]` with `q = 2'd3`: iverilog and verilator `outer=11 inner=1`, vita `outer=xx inner=0`), and a fill literal `c['1]` likewise (verilator `a`, vita `x`); (3) a dimension NAME in the rewritten offset is re-resolved at the select, so a local of that name captures it (`logic [1:0][K:0] c` read beside `int K = 7`: both oracles `g=0a`, vita `0x`); (4) a reversed part-select with named-constant bounds is a 0-width `+:` (`c[1][H:L]`, H=1, L=2: iverilog `reversed` error, verilator `3f`, vita `ff`); (5) `index * stride` wraps at 32 bits (`k = 32'h4000_0000`: both oracles and vita agree on the wrapped value, IEEE and vita's own variable say x). Verilator masks an out-of-range index and iverilog rejects a runtime non-final index, so (1) has no oracle. The return variable is held out of all five by §4.5.564's literal-only rule
- **Measured by:** soundness lens F1/F4/e05p, differential lens d11t/d50, the slice's grounding c8p/c8q
- **Code site:** `hdl-parser/src/packed_md.rs::rewrite_packed_md_select`

### PC-003 — §4.5.564 review

- **Defect & Repro:** A `for (int K …)` loop variable and a `foreach` iterator do not shadow a same-named parse-time constant: `build_for_typed_init` (`stmt_ctl.rs:375`) and the foreach parser never take the name out of `const_locals`, so a parse-time fold of `K` inside the loop answers the module's `localparam int K` (an early draft of the slice's range proof passed `s4w[0][K]` on the localparam's 1 and wrote the neighbouring element: POST `ff` where the native variable and verilator give `0f`). No shipped fold is known to read a runtime name there
- **Measured by:** differential d10, soundness b01 / a07 / e30
- **Code site:** `hdl-parser/src/stmt_ctl.rs`

### PC-004 — §4.5.564 review

- **Defect & Repro:** A `let` expansion loses a multi-dimensional packed type: `let g(x) = v; g(a)[1]` over `logic [1:0][3:0] v` selects bit 1 of the flat value where verilator names element 1 (`VL lv=2`, vita `lv=0`); iverilog has no `let`. §4.5.564 refuses the same shape when the let's value is a multi-dimensional function return
- **Measured by:** differential d19g, soundness b02
- **Code site:** `elaborate/src/sva_decl.rs::lower_let_use`

### PC-005 — §4.5.564 review

- **Defect & Repro:** A local `let` named like a wildcard-imported package function calls the package function: `import p::*; let lg(x) = x + 8'h01;` with `p::lg` returning `~x` prints verilator's `whole=22` as `de`; the `Call` arm tests `has_func` before the let table and the imported name answers it
- **Measured by:** differential d51 / d52
- **Code site:** the `Call` arm of `elaborate/src/expr_main.rs::lower_expr`

### PC-006 — §4.5.564 review

- **Defect & Repro:** The declaring-scope class, measured on function returns: a typedef's dims, and a package function's declared return range, resolve where the function is USED — a generate block's `localparam W`, a genvar `W`, a class parameter `W`, the calling module's `M` — not where they were declared (`$unit` typedef `[W-1:0]` used under `localparam W = 8`: both oracles `f=f bits=4`, vita `ff`/8; `p::f` returning `logic [M-1:0]` called from a module with `M = 2`: oracles `f/4`, vita `3/2`, and `f/4` since §4.5.589, which binds a package routine's own text to its package). One-dimensional returns and typedef'd variables answer the same way on PRE; a multi-dimensional return is one more consumer. open backlog, the declaring-scope fold
- **Measured by:** differential d30–d33 / d40 / d41, soundness e01–e04 / f04 / f05
- **Code site:** the elaborate folds of typedef and return ranges

### PC-007 — §4.5.565 review

- **Defect & Repro:** The enum-method tables are keyed by the TYPE NAME at the use site: a module variable's `.name` / `.next` / `.first` / `.num` inside a generate block that redeclares its type name answer from the block's type — `B X2 3 1 3` where verilator prints `B M2 3 0 4` (PRE = POST; sv2v has no enum methods)
- **Measured by:** implementer p9c; differential d09a–c
- **Code site:** `hdl-parser/src/enums.rs` (`var_enum` → the type name's enum slot, `type_rec.rs` `enum_def`, the former `enum_defs`)

### PC-008 — §4.5.565 review

- **Defect & Repro:** Inside a generate block, a pair of declarations of one name where neither is an enum label is not refused: `localparam int A = 1;` beside `function automatic int A` runs (`CG A=1`) where verilator refuses ("Function has the same name as local parameter"); `check_decl_name_collisions` never collects a labelled block's contents (PRE = POST)
- **Measured by:** implementer p10g
- **Code site:** `elaborate/src/decl_collide.rs`

### PC-009 — §4.5.565 review

- **Defect & Repro:** A concurrent assertion's PASS action is not run on a vacuous success: `assert property (@(posedge clk) s == S1 \|=> s == S2) $display("PASS …")` prints `PASS t=25` where verilator prints t=5, 15, 25 and 35 (IEEE 1800-2017 §20.12: `$assertvacuousoff` is what stops a pass action on a vacuous success); sv2v drops SVA. Module scope PRE = POST; the generate-block twin became reachable when §4.5.565 bound that block's labels
- **Measured by:** differential d12b / d13b
- **Code site:** the SVA pass-action lowering (`elaborate/src/sva_*.rs`)

### PC-010 — §4.5.565 review

- **Defect & Repro:** CLASS — a generate block's names resolve by POSITION where both oracles resolve by SCOPE: a read placed above a declaration of its block takes the outer object (`localparam P = Q + 1` above the block's `Q = 10`: both oracles `P=11 bits=12`, vita `P=11 bits=3`); a declaration inside a bare `begin … end` of a block is the block's (vita flattens, both oracles scope it: vita `N=5`, oracles `N=1`); a redundant block-level wildcard `import` is ignored (vita `Y=1`, oracles `Y=5`); a parse-time fold above a declaration (`$bits(logic [A:0])` above a label `A`) reads the outer constant (vita `Z=4`, verilator 8). PRE = POST on every cell. §4.5.592 ruled this axis (ROADMAP §2 "Oracle splits"): IEEE 1800-2017 §26.3 binds a reference by position and iverilog 13.0 follows it, so on the first cell `bits=3` is right and `P=11` is a later elaboration walk's read (iverilog `P=2 bits=3`; ROADMAP §2 "Scoping", the later-walk reads line, Q65); sv2v and verilator are no oracle there
- **Measured by:** differential q01c / q05b / q32c, soundness q2b
- **Code site:** the generate walk (`elaborate/src/generate.rs`) and the parser's positional tables

### PC-011 — §4.5.565 review

- **Defect & Repro:** A `$unit` multi-dimensional packed parameter read in a module selects the flat value: `localparam logic [1:0][3:0] P = 8'ha5;` at `$unit`, read as `P[1]`, is `0` where both oracles print `a` (PRE = POST)
- **Measured by:** differential d11_unit_pkg, soundness q5
- **Code site:** the `$unit` clone of `packed_md_params` (hdl-parser)

### PC-012 — §4.5.566 review

- **Defect & Repro:** Writers mixed on an unpacked-array ELEMENT run where iverilog refuses: `assign a[0] = b[0]; assign a[1] = b[1];` beside `initial #0 a[0] = 8'h55;`, `always_comb a[1] = c;`, `always @(b[0]) a[1] = c;` or a second `assign a[0] = c;` prints (`55 22`, `11 77`, `77 22`) where iverilog says `Cannot perform procedural assignment to array word 'a['sd0]' because it is also continuously assigned` / `Variable 'a' cannot have multiple drivers` (verilator runs all but the first, which it refuses as CONTASSINIT). On a `wire` array the element with two drivers reads the last driver, `77`, where iverilog and sv2v → iverilog read `XX` — a value divergence; `check_whole_net_multidriver` does not count array-element drivers and the engine resolves whole nets only (PRE = POST)
- **Measured by:** slice grounding m1e–m5e; differential lens round 1
- **Code site:** `check_whole_net_multidriver` (netdecl.rs) and the engine's `md_nets`

### PC-013 — §4.5.566 review

- **Defect & Repro:** A net declaration delay is dropped for a separate `assign`: `wire [7:0] #2 ws; assign ws = src[0];` reads `11` at t1 where verilator reads `00` (iverilog: `sorry: Net delays not supported`); the delay reaches only a net-declaration assignment (`var_init.rs`) (PRE = POST)
- **Measured by:** soundness lens round 1 c39s
- **Code site:** the net-delay lane for `assign` drivers

### PC-014 — §4.5.566 review

- **Defect & Repro:** An `enum bit [N]` type is stored 4-state: the parser's enum `TypeInfo` arm gives a ranged base `NetVarKind::Logic` and `TypedefKind::Enum` keeps no base keyword, so `eb_t b;` reads `xx` before its first write (verilator `00`), `d[0] = e_t'(x1)` with `x1 = 8'hx1` reads `x1` where both oracles read `01`, and `$typename(b)` prints `logic[7:0]` (verilator `enum{A=8'h11;}t.eb_t`); a scalar `assign` to such a variable runs where a `bit` one is E3018 (PRE = POST)
- **Measured by:** soundness lens round 2 d70s / d70q; slice tn probe
- **Code site:** typedefs.rs enum `TypeInfo` (a 2-state base kind)

### PC-015 — §4.5.566 review

- **Defect & Repro:** A clocking block output that names an unpacked array holds one element: `clocking cb …; output dst; endclocking` over `logic [7:0] dst [2]`, then `cb.dst <= '{8'hAB, 8'hCD};` is refused and `cb.dst <= 8'hAB;` writes element 0 only (`ab 22`), where verilator refuses the scalar and prints `ab cd` for the pattern (iverilog has no clocking blocks) (PRE = POST)
- **Measured by:** soundness lens round 1 c01b / c01c
- **Code site:** sva_clocking.rs holding net

### PC-016 — §4.5.566 review

- **Defect & Repro:** A hierarchical element as a frame-task OUTPUT actual panics the engine: `task automatic tk(output logic [7:0] o); #1 o = 8'h77; endtask` called as `tk(u.dst[1])` leaves the placeholder net `0xFE000000` in the call's `out_binds` (the hierarchical-write resolvers patch statements and continuous assigns only), then `index out of bounds … native/write.rs:228`; verilator and iverilog print `01 77` (PRE = POST on the spelling without a whole-array `assign`)
- **Measured by:** soundness lens round 1 c35q, round 2 d15
- **Code site:** hier_defer/write.rs (patch `task_calls_*` out-binds)

### PC-017 — §4.5.566 review

- **Defect & Repro:** A procedural copy between a 2-state and a 4-state unpacked array runs: `bit [7:0] s [2]; logic [7:0] d [2]; initial d = s;` prints the values where verilator (`Assignment between 2-state and 4-state types requires equivalent element types`) and iverilog (`Element types are not compatible in array assignment`) refuse; an `enum logic [7:0]` array copied to a `logic [7:0]` array runs as verilator does while iverilog refuses (a split) (PRE = POST)
- **Measured by:** soundness lens round 1 c20c; slice p2 probe
- **Code site:** `array_copy_mismatch` (2-state-ness and enum identity)

### PC-018 — §4.5.567 review

- **Defect & Repro:** Two sibling block-locals of one name and width but different packed shapes share one net, and a SELECT on the second reads the first one's layout: block A `logic [1:0][3:0] x`, block B `logic [7:0] x = 8'hA5;` then `x[1]` prints `x1=a` where verilator, sv2v → iverilog and iverilog print `x1=0` (PRE = POST)
- **Measured by:** soundness s11, differential p35
- **Code site:** `elaborate/src/block_local/hoist.rs` coalesce (compares width and sign only)

### PC-019 — §4.5.567 review

- **Defect & Repro:** A call in an unpacked-array `'{default: f}` is hoisted into a temporary, so `f` runs once: `ua = '{default: f};` with an automatic `f` that counts its calls prints `ua=1 1 1 1 cnt=1` (sv2v → iverilog agrees) where verilator prints `ua=1 2 3 0 cnt=4` — the oracle split the unpacked expansion's own refusal of a call-bearing default was written to keep out of (PRE = POST)
- **Measured by:** soundness s13c
- **Code site:** `elaborate/src/hoist/general.rs` (`AssignPatternKeyed` → `Shape::Uncond`) runs before `expand_array_default_pattern`'s call check

### PC-020 — §4.5.567 review

- **Defect & Repro:** A size cast takes a string or class-handle operand: `4'(s)`, `4'(sa[0])` and `{2{4'(h)}}` run where verilator (`Unsupported: Size-changing cast on non-basic data type`; an internal error for a string) and iverilog (`Cast base expression must be a vector type`) refuse them (PRE = POST)
- **Measured by:** differential p42tw, r02, r03; soundness r4b
- **Code site:** the size-cast lowering

### PC-021 — §4.5.567 review

- **Defect & Repro:** A string variable assigned to a vector runs: `string s = "GH"; logic [3:0] e; e = s;` prints `ES 1000` where iverilog refuses (`The expression 's' cannot be implicitly cast to the target type`) and verilator stops with an internal error (`non-logic (double or string) argument`)
- **Measured by:** this slice's census (`es.sv`)
- **Code site:** the assignment path has no string-to-integral gate

### PC-022 — §4.5.567 review

- **Defect & Repro:** A `string`-typed parameter is its literal in an integral context: the parser consumes the `string` keyword into `ParamType::Implicit`, so `parameter string PS = "AB"; e = PS;` converts (`0010`) where IEEE 1800-2017 §6.16 asks for a cast; verilator stops with an internal error and sv2v → iverilog converts (it drops the type); the other direction, `localparam string S = 5;` sizing a member `logic [S:0] a`: PRE 4d1d84bb rc 0 `A b=6`, iverilog rc 1 ``t.sv:2: error: The expression ''sd5' cannot be implicitly cast to the target type.``, verilator rc 1 ``%Error: Internal Error:../V3Number.h:249: `num` member accessed when data type is STRING`` (cli `const_entry_pins.rs` k8_lp_string_int)
- **Measured by:** soundness r3, r8b; differential w01, w02; PARSE-1 premise judge 2 line 11 (k8_lp_string_int)
- **Code site:** `hdl-parser/src/params.rs` (the `string` arm)

### PC-023 — §4.5.567 review

- **Defect & Repro:** A `bit` member of a 4-state packed struct keeps `x` / `z` through a whole write: an element of `struct packed { bit [1:0] a; logic [1:0] b; }` written `4'b0z1x` (by `'{default:}` or the spelled replication) reads `a` as `0z` where IEEE 1800-2017 §7.2.1 reads a 2-state member as `00`; no oracle keeps `bit` 2-state inside a 4-state struct (verilator is 2-state, sv2v turns `bit` into `logic`)
- **Measured by:** differential p22
- **Code site:** the packed-struct layout (no per-member 2-state coercion on a whole write)

### PC-024 — §4.5.567 review

- **Defect & Repro:** The definite-assignment check reads a `'{default: v}` statement as a read of its target, so a coalesced block-local whose first write is that pattern is refused as read before it is assigned (PRE = POST)
- **Measured by:** soundness s1
- **Code site:** `elaborate/src/da/writes.rs:172`

### PC-025 — §4.5.567 review

- **Defect & Repro:** A whole unpacked struct used as an integral value runs: `x = us;` prints sv2v → iverilog's `00111001` where verilator's build fails (PRE = POST)
- **Measured by:** differential r11, r11d
- **Code site:** the unpacked-struct lowering (a flat vector)

### PC-026 — §4.5.568 grounding and review

- **Defect & Repro:** CLASS — the string constant domain works on raw SPELLINGS, not bytes: (a) `==` compares the raw text, so `"no" == "\156\157"` is 0 in a constant (a declaration, a generate-if, an override, a `$unit` constant, `defparam`) where verilator, iverilog and vita's own run time give 1, `"a" == "\0a"` and `"" == "\0"` are 0 (both oracles 1), and `"\ra" == "\r\141"` is 0 (both 1); (b) a concatenation joins raw contents, so an escape absorbs the next part's digits — `localparam PC = {"\1", "23"};` binds `53` (8 bits) where iverilog and sv2v → iverilog bind `013233` (verilator reads a one-digit octal escape as `00`); (c) a `?:` of two strings keeps the taken arm's width (`1 ? "no": "yes"` is `16 6e6f`, both oracles `24 006e6f`); (d) a `string`-typed parameter keeps NUL bytes (`"a\0b".len` 3, verilator 2; §6.16 drops them); (e) a genvar does not hide an outer untyped string parameter of its name there (`if (S == "\141\142")` in `for (genvar S …)` answers the parameter); (f) `%s` of a NUL-bearing string-domain parameter prints a raw NUL (all three print a space). PRE = POST. A byte comparison and a canonical concatenation were built in §4.5.568 and reverted in its review round 1: each moved cells from one wrong answer to another through (c)–(e)
- **Measured by:** slice grounding e01 / f04 / k03; differential r1 p02 / p04 / p08 / p18 / p22 / p23 / p26 / p29; soundness r1 s09 / s10 / s12 / s33
- **Code site:** `elaborate/src/const_str.rs` (`const_str_at`, `const_compare_special`)

### PC-027 — §4.5.568 grounding and review

- **Defect & Repro:** CLASS — the integral constant walks read an OUTER object past a generate block's own declaration, for the literal-free spelling too: an untyped string `localparam X = "b"` in a block over `localparam int X` (`if (X > 16'h6100)` takes the then branch and `localparam int Z = X + 1` binds `6e70`; all three oracles read `62`: else, `63`); a net `wire [7:0] Y` in a block over `localparam int Y = 97` (`if (Y == 97)` folds 1; both oracles refuse a net in a constant); a generate `typedef enum` label no map binds (the outer `98` answers for the label's `97`); a block's `import` of a package the module already imports (the module's `98` for `p::W = 97`, all three); a generate-block `let` (verilator `97`); an escaped identifier `\W` read as a name other than `W` (§5.6.1, all three `then`); an instance-array element's name walk continues into its parent for a name the child does not declare (verilator `Can't find definition of variable`, iverilog `Unable to bind parameter`); a procedural block-local in a block enters `symbols` at its position, so the generate phases read different objects; a genvar leaves a same-named wide (≥ 2^64) constant in `wide_param_bits` (a loop body reads `18446744073709551616` for the genvar; all three `0`, `1`). PRE = POST on every literal-free cell; §4.5.568's condition step refuses all of them by position and a source census (`cond_names.rs`); §4.5.592's grounding adds `$bits` of a net: `localparam P = $bits(v);` in a block that declares `wire [7:0] v` above it, over the module's `wire [3:0] v`, reads the module's net (E02 `@def 9 bits=4 P=4`; iverilog 13.0, sv2v → iverilog and verilator 5.052 `@eight 200 bits=8 P=8`)
- **Measured by:** slice grounding h03; soundness r1–r3 s05 / s14 / s24 / q01–q08 / q17 / q22 / q25 / q1; differential r1–r2 p05 C08b / q01 / q04 / q08 / q10 / q13 / rmin
- **Code site:** `scope.rs` `lookup_scoped` / `walk_scopes_key_inner` (a `[` segment is a generate scope); `const_wide.rs` `wide_name_bits` / `narrow_param_bits`; `generate.rs` genvar setup and block-import filter

### PC-028 — §4.5.568 grounding

- **Defect & Repro:** A generate-case LABEL the constant domain cannot fold is skipped, not refused: `case (P) "a" + 1: … default: … endcase` over `localparam logic [7:0] P = 8'h62` takes the default where verilator, iverilog and sv2v → iverilog take the arm (PRE = POST)
- **Measured by:** slice grounding c01 / k01
- **Code site:** `elaborate/src/generate.rs` generate-case label scan

### PC-029 — §4.5.568 grounding

- **Defect & Repro:** An escape outside IEEE 1800-2017 Table 5-1 in a PARAMETER value binds silently: `localparam int R = "\r";` is `0000000d` (verilator's reading; iverilog and sv2v → iverilog `00000072`) with no `W-ELAB-STR-ESCAPE` — that warning is emitted only when a literal is interned for the run time (PRE = POST)
- **Measured by:** slice grounding k01
- **Code site:** `driver.rs::intern_str_literal` against `const_wide.rs::str_lit_bits`

### PC-030 — §4.5.568 review

- **Defect & Repro:** Loud beside the fix path (PRE = POST): a constant function comparing strings in its body is E3009 (`cf1(…) has no constant-fold arm`; both oracles 2); a numeric use of an untyped string parameter (`$bits`, a select, `+`) is loud; an imported string parameter in `S2 == "no"` is E3010 "undefined name `S2`", which it is not; `localparam int A$w` beside `parameter type A` is E3009 "duplicate declaration of type parameter `A`" (all three accept the design); a struct type as a type-parameter override is E2002; `defparam ua[0].P` is E2002
- **Measured by:** differential r1 P4 / P5 / P7; r3 N1–N4
- **Code site:** the constant-function interpreter; `decl_collide.rs` carrier stems; the parser's type-override and `defparam` paths

### PC-031 — §4.5.569 review

- **Defect & Repro:** `string` accepts packed dimensions: `localparam string [7:0] Q = 8'h12;` and `localparam string [1:0][3:0] R = 8'h34;` run and print `12 34` where verilator, iverilog and sv2v all reject the declaration (PRE = POST)
- **Measured by:** soundness lens F1 (p01 / p01s)
- **Code site:** `hdl-parser/src/params.rs` `parse_param_prefix` — the packed-dimension reject is gated on `var_kind`, which the `string` arm leaves `None`

### PC-032 — §4.5.569 review

- **Defect & Repro:** An unsized `x` / `z` override of an UNTYPED parameter binds 0: `module m #(parameter Y = 0) …` under `#(.Y('bx))` prints `Y` as `00000000` where verilator, iverilog and sv2v → iverilog print `xxxxxxxx`, and `#(.N('hz))` as `ffffffff` for `zzzzzzzz` — the untyped twin of §2 row 15's sized-literal override (PRE = POST)
- **Measured by:** soundness lens R2-S2 (q12), differential lens D-R2-1 (r1b / b1b)
- **Code site:** elaborate's override binder (`param_query.rs`, `const_wide.rs` override arm)

### PC-033 — §4.5.570 review

- **Defect & Repro:** The §4.5.566 `enum bit [N]` row one layer up: a packed struct whose members are all 2-state but one of them an `enum bit [N]` is stored 4-state, so a never-written `typedef struct packed { bit a; eb_t m; bit c; } s_t; s_t v;` reads `xx` where verilator and iverilog read `00` (sv2v → iverilog `zz`: it erases `bit` and reads the variable as an undriven wire) (PRE = POST)
- **Measured by:** soundness lens R1 F1 (k1)
- **Code site:** `hdl-parser/src/typedefs.rs` `parse_typedef_struct`: the struct kind is taken from the member kinds, and the enum member's is `Logic`

### PC-034 — §4.5.570 grounding

- **Defect & Repro:** A 2-state member of a 4-state packed struct is read without its IEEE 1800-2017 §7.2.1 conversion: `typedef struct packed { logic a; bit [1:0] b; logic c; } s_t; s_t v; v = 4'bx1x0;` then `v.b` prints `1x` where §7.2.1 reads `10`, and a never-written `v.b` `xx` for `00`; no 4-state oracle — iverilog 13 aborts on the member read (`elab_expr.cc:2677`), sv2v turns `bit` into `logic` (`1x`), verilator is 2-state (`10`, `00`) (PRE = POST, also on an array element `arr[0].b`)
- **Measured by:** slice grounding r1
- **Code site:** the parser's member-select desugar (a part-select of the flat vector, no coercion on read)

### PC-035 — §4.5.570 review

- **Defect & Repro:** The declaring-scope class (the §4.5.564 row) reaches `$bits(T)` in a bound: the parser folds `$bits(v_t)` where it is READ, re-reading `v_t`'s `[W-1:0]` with the reader's `W` — a `$unit` `typedef logic [W-1:0] v_t;` under a module's `localparam W = 8` gives `logic [$bits(v_t):0] d [2]` 9 bits where verilator and iverilog read 5 (`B2I 8 9 1ff 001` against `4 5 1f 01`; §4.5.566's inline lane copies it at that width); a struct member TYPED `v_t` is laid out the same way (`W1 9 1ff 1a5` against `5 1f 05`, the element-by-element copy included) (PRE = POST)
- **Measured by:** differential lens R1–R3 (w1–w12, e4, e7, p3), soundness lens R2 (b1–b7, b2i)
- **Code site:** `hdl-parser/src/casts.rs` `bits_of_type_name` (the member width re-folded with the reader's constant table), `member_flat_dims`

### PC-036 — §4.5.570 review

- **Defect & Repro:** Oracle split: a struct member bound naming a localparam declared LATER in the same generate block (`localparam W = 8` at the module; the block's struct uses `[W-1:0]`, then declares `localparam W = 4`) is laid out 9 bits by vita and iverilog (`K1 9 1a5 0f3`) and 5 by sv2v → iverilog (`5 17 13`); verilator refuses the copy as not equivalent. The parser's constant scoping is positional (PRE = POST for the struct itself). §4.5.592 ruled this axis (ROADMAP §2 "Oracle splits"): IEEE 1800-2017 §26.3 binds the outer `W`, as iverilog and vita do, so this is no split and vita is right
- **Measured by:** soundness lens R2 F2 (k1, k1b)
- **Code site:** the parse-time constant table (`const_locals`)

### PC-037 — §4.5.570 review

- **Defect & Repro:** Loud where both oracles run the text (PRE = POST, E2002): a net of a typedef type (`wire s_t d [2];`); a packed union with a nested struct member; packed dimensions on a typedef'd struct member (`v_t [N-1:0] m;`, oracles `P2 9 1ff 1a5`); a sized literal with white space before its apostrophe (`[4 'd 3:0]`, oracles `P3 6 3f 25`); a signed typedef as a packed-array element (`S6 61680 3855 -16 240 -1`); `$left(T)` / `$size(T)` in a member bound
- **Measured by:** differential lens R1 (c4, u1), R3 (p1, p1b, p2, n6); soundness lens R2
- **Code site:** the parser

### PC-038 — §4.5.571 review

- **Defect & Repro:** CLASS — the parser keys its struct bindings by NAME (`var_struct`, `struct_scalar_vars`, the name's packed slot — the former `struct_layouts`), so a whole `'{…}` (and a member read) is laid out by the last writer of the name, not by the declaration the use reaches. Each whole-pattern write below is wrong on PRE = POST (`42` is `{2'(4'h1), 6'(4'h2)}` through a `{2, 6}` layout): a vector alias `typedef logic [1:0][3:0] st;` over an imported struct `st` (`w=42`, verilator and sv2v → iverilog `12`); a module struct `st` with a header-parameter bound under a `$unit` struct `st` (`w=42`, both `12`); a function formal `input logic [1:0][3:0] s` beside a module `st s` (`g=42`, both `12`); an ANSI port `output logic [1:0][3:0] s` after a header `import p::*` whose package declares `st s` (`s=46`, both `56`); a class property `st2 s` of another struct type leaking past `endclass` onto a module `st1 s` (`s=46 s.a=1`, verilator `56 5`); an unpacked-array formal `input st s [2]` bound as a scalar (`g=2400`, both `1234`); a nested member key re-read under a function-local typedef of the same name (`fw=4205`, verilator `1205`); a class property `st s` re-binding a module `st [1:0] s` as a scalar (`A 0012 C 0024`, verilator `A 0102 C 1234`); a body `import p::*` after a module-local `typedef struct … st; st s;` replacing the layout (`N 8 12 W 02 X 01`, both `N 8 8 W 06 X 0d`)
- **Measured by:** soundness R1–R3 (d1w d2w d3w d14w d15w d16w d23w), differential e05, g02w
- **Code site:** `hdl-parser`: `decls.rs::parse_typed_decl` / `unbind_struct_enum_name`, `structs/decl.rs::bind_tf_port_struct` (binds before the port's dims), `module_items.rs` import copies (`cu_type_overridable`), no restore at `endclass`

### PC-039 — §4.5.571 review

- **Defect & Repro:** A dynamic record-array initializer whose element is not itself a `'{…}` panics: `typedef struct { logic [3:0] a; logic [3:0] b; } rec; rec arr [] = '{C ? '{4'h1, 4'h2}: '{4'h3, 4'h4}, '{4'h5, 4'h6}};` and `'{r0, '{…}}` exit 101 with `internal error: entered unreachable code: caller guarantees an assignment-pattern rhs`; verilator and sv2v → iverilog print `1 2 5 6` and `5 6` (PRE = POST)
- **Measured by:** soundness d4d, d4e
- **Code site:** `hdl-parser/src/assign_pattern.rs::desugar_record_array_init` maps every element through `build_struct_pattern_concat`

### PC-040 — §4.5.571 review

- **Defect & Repro:** 2-state storage keeps an `x`: a `bit [7:0]` and an `int` queue element and a `bit [7:0]` dynamic-array element written from an `x`-carrying value read back `0001001x` where iverilog prints `00010010` (IEEE 1800-2017 §6.11.3); a member write into a 2-state member of a 4-state struct (`m.i = cx ? 8'h12: 8'h13`, `mo_t = {bin_t i; logic [3:0] z}`, `bin_t` all `bit`) keeps `0001001x` where §7.2.1 reads `00010010` — no oracle keeps `bit` there (the §4.5.567 row's class through a member write) (PRE = POST)
- **Measured by:** differential d37a, d38a, d45b, d25c
- **Code site:** container element writes and the packed-struct member write (no 2-state coercion)

### PC-041 — §4.5.571 review

- **Defect & Repro:** False-loud: a unit-level variable declared AFTER a labeled assertion whose action block declares a local of the same name is E3010 `used before declared` — `a2: assert property (@(posedge clk) 1'b1) else begin st2 y; … end` then `st1 y; assign y = c ? '{…}: '{…};`; verilator and sv2v → iverilog print `I1 x=46 y=46` / `I0 x=0d y=0d` (PRE = POST)
- **Measured by:** differential r3i
- **Code site:** the action block's block-local flattening (the name reaches the module before its declaration)

### PC-042 — §4.5.571 review

- **Defect & Repro:** Two oracles against vita on a procedural continuous assignment's re-evaluation: `assign s = c ? 8'hAB: 8'hCD;` inside `initial`, then `c = 0`, then `deassign s;` prints `A ab / B cd / C cd` in vita and `A ab / B ab / C ab` in verilator and sv2v → iverilog, for a `logic [7:0]` and a struct target alike (PRE = POST); vita re-evaluates the right-hand side while the assignment is in effect (IEEE 1800-2017 §10.6.1), the oracles do not — unresolved which reading is right
- **Measured by:** differential d16c
- **Code site:** `Stmt::Assign` lowering

### PC-043 — | §4.5.572 review | The block-local scope-leak check walks no `force` statement (`da/reads.rs::stmt_refs_ident_outside` covers `=` / `<=` and falls to `_ => None`): `logic [3:0] v = 4'd1;` in a process, a nested block declaring and writing its own `v = 5`, then `force s = c ? {v, 4'd2}: 8'h00;` prints `52` where verilator and sv2v → iverilog print `12` (the same read through `=` is refused, E3009 "block-local `v` is referenced outside its `begin…end` block"). Also unwalked: `release`, procedural `assign` / `deassign` and the other statements the walk's catch-all takes. |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-044 — | §4.5.572 review | A whole right-hand side `'{default: v}` hides an outer block-local `v` from the scope-leak check: with the read AFTER a nested block writes its own `v`, `arr = '{default: v}; pk = '{default: v};` prints `arr=05 05 pk=55` where both oracles print `arr=01 01 pk=11`; the positional `'{v, v}` twin is refused in every order. Reading keyed values in the check refuses the order the pre-slice binary runs right (the read BEFORE the nested write: `arr=01 01 pk=11 w=5`, both oracles the same), which §4.5.572's round 2 measured as a regression. |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-045 — | §4.5.572 grounding | False-loud: a delay control on a typed `for` or a `foreach` without `begin` — `initial #1 for (int i = 0; i < 1; i++) e = …;`, `initial #1 foreach (a[j]) e = …;` — is E3010 `undeclared net/variable tb.__forvar_i_N` (and `tb.__foreach_j_N`, plus enum-method errors for the `foreach`), with or without an assignment pattern; verilator and sv2v → iverilog run both (`e=1000100`, `e=1000101`). The same loops inside a `begin` run. |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-046 — §4.5.573 census

- **Defect & Repro:** CLASS — a declaration that shadows a same-named type of ANOTHER kind where one side is an UNPACKED struct leaves the other kind's binding in place: the parser keeps one slot per kind under a name (one map per kind before §4.5.631; `type_rec.rs` `NameSlots`), a module declaration consults the record slot (the former `unpacked_struct_layouts`) before the typedef slot (`typedefs`), and a member select consults the packed slot (`struct_layouts`) before the record. With no import at all, a module `typedef logic [7:0] st;`, packed struct or packed union under a unit unpacked `st` is the unit's record (`10 3ff`, `10 6 2`, `10 8 3ff` where sv2v → iverilog and verilator print `8 ff`, `8 6 2`, `8 8 ff`), a module unpacked `st` under a unit packed struct or union reads the unit's member widths (`8 5 5`, `8 10 10` for `8 6 2`), and a module enum over a unit unpacked `st` is E3009. The same through an explicit `import q::st;` over a unit `st` (`10 3ff` for `9 1ff`, …), through §4.5.434's wildcard replacement (`10 3ff` for p's `12 fff`, …), through a module typedef written AFTER a wildcard import of an unpacked twin (`12 fff` for `8 ff`, …) and for a module type parameter under a unit unpacked `st` (`10 3ff` for `8 ff`). PRE = POST. Five cells of §4.5.573's shape (a module typedef under a unit twin of p's kind, one side unpacked) print their import-free twin's line once the import no longer rebinds the module's own name, where PRE printed p's (the oracles print the local's; `wildcard_import_own_type.rs` pins the equality)
- **Measured by:** §4.5.573 census (T_*, E_*, MU_*, XF_*, MTP / MBTP over a unit unpacked `st`; X_*_over_ustruct_U)
- **Code site:** `hdl-parser/src/typedefs.rs` (each kind writes only its own maps), the explicit-import arm and the §4.5.434 replacement in `module_items.rs::parse_import_term`, `type_params.rs`, `try_module_unpacked_struct_decl`

### PC-047 — §4.5.573 census and review

- **Defect & Repro:** A container's wildcard import does not rebind a type name the UNIT scope imported or declared as a class: `import q::st;` or `import q::*;` at the unit, then `import p::*; st s2;` in a module or header, reads q's `st` where all three oracles read p's (the nearer scope; all five kinds, e.g. `9 7 2` for `12 4 8`); a unit `class st` under a module's `import p::*` is E3009 where all three print `12 fff`. §4.5.434's binder set (`cu_type_names`) counts only the unit's typedefs and type parameters. Built in §4.5.573 (unit imports and classes recorded in the set) and reverted after its review: the widened replacement met a module's own `class st` (not a binder of the own set: `h = new` E3009 for `7`), the layout a package keeps for a type it imported (`12 2 2 003` for `12 4 8 0ff`), the replaced binding's other-kind entries, and the two prerequisites open backlog records (name-keyed variable bindings; a package's diffed twins). PRE = POST
- **Measured by:** §4.5.573 census (U_explicit_M_wild, U_wild_M_wild, U_wild_H_wild, UC); review rounds 1–2
- **Code site:** `module_items.rs::cu_type_overridable`, the unit import arm

### PC-048 — §4.5.573 census and review

- **Defect & Repro:** A generate block's import that the module repeats — elaborate ignores it as redundant, so the parser's block binding runs — does not rebind the MODULE's own type name: `typedef … st; import p::*;` in a module, `import p::*; st s2;` in its block reads the module's `st` (`8 6 2`) where all three oracles read p's (`12 4 8`), the same for the module's explicit `q::st` and in `for` / `case` / `else` / nested blocks; with a unit-scope `st` the §4.5.434 replacement already fires there and reads p's. Built in §4.5.573 (the names bound when a block begins replaceable by its wildcard) and reverted: a module variable declared with the module's `st` and read inside the block is re-resolved through the block's binding (`s.a` of a module struct read `x5` for `5`, an enum's `.name` `PY` for `B`) — the name-keyed variable bindings of open backlog. PRE = POST
- **Measured by:** §4.5.573 census (R2_noU, R6_noU); review rounds 1–2 (GN*, GX*, USG*, GV1a, GV2)
- **Code site:** `hdl-parser/src/generate.rs` block scope, `module_items.rs::wildcard_type_bind`

### PC-049 — §4.5.573 census and review

- **Defect & Repro:** §4.5.434's replacement keeps the replaced binding's entries of another kind: a unit packed union `st` under a module's `import p::*` of p's packed struct keeps its union flag (`$bits(st)` `8`, the widest member, where all three oracles print `12`), and a unit unpacked `st` stays the record a module declaration of p's vector type reads (`10 3ff` for `12 fff`). Built in §4.5.573 (a replaced name cleared from every map before the copy) and reverted: a package typedef IDENTICAL to the unit's gets no struct / enum twin (the endpackage pass diffs against the pre-body tables), so the clear lost the unit's layout and labels (`s.a` E3010, `e.name` E3009 where all three oracles run) — open backlog. PRE = POST
- **Measured by:** §4.5.573 review rounds 1–2 (M1, MU_*, A1–A3)
- **Code site:** `module_items.rs::parse_import_term` (the `Replace` arm), the endpackage twin pass (`struct_fresh` / `enum_fresh`)

### PC-050 — §4.5.573 census

- **Defect & Repro:** Two wildcard imports in one scope offering the same name (IEEE 1800-2017 §26.3: ambiguous, an error where the name is used): iverilog (`Ambiguous use of 'st'`) and sv2v refuse, verilator reads the FIRST package's. vita reads the first where no unit-scope `st` exists and the LAST where one does — §4.5.434's replacement fires for each import — in a module (`12 fff` against verilator's `9 1ff`) and in a generate block that repeats both imports. An oracle split, not chased; PRE = POST
- **Measured by:** §4.5.573 census (M_two_wild_*, RB_two_wild_*)
- **Code site:** `module_items.rs::wildcard_type_bind` (the `Replace` arm)

### PC-051 — §4.5.573 census

- **Defect & Repro:** A module-local class named like a unit-scope `typedef` loses its binding to a module wildcard import: `typedef logic [9:0] st;` at the unit, then `class st; int v = 7; endclass import p::*; st h; h = new;` in a module is E3009 "`new` (class allocation) must be assigned to a class handle" where iverilog and verilator print `7` — class names are pre-scanned into the name's typedef slot where it has none (the former `typedefs` `or_insert`), the unit typedef overwrites the slot and the module's import replaces it (§4.5.434). Loud, with a message that misnames the cause. PRE = POST
- **Measured by:** §4.5.573 census (C_own_U)
- **Code site:** `hdl-parser/src/classes.rs::prescan_class_names`, the unit typedef arm

### PC-052 — §4.5.573 review

- **Defect & Repro:** Every `class NAME` of the file is pre-scanned into the bare name's typedef slot (the former `typedefs` map), so a class declared in ANOTHER module blocks a wildcard import of a type of that name where no unit-scope binding makes it a replacement: module `a` declares `class st`, module `t` has only `import p::*; st s2; s2 = '1;` — E3009 `cannot assign a non-handle value to a class handle` where iverilog and verilator print `12 fff` (PRE = POST). Loud
- **Measured by:** §4.5.573 review round 2, differential A1
- **Code site:** `hdl-parser/src/classes.rs::prescan_class_names`

### PC-053 — §4.5.573 review

- **Defect & Repro:** A unit-scope `typedef enum` whose type NAME a module's wildcard import shadows takes its LABELS with it: `typedef enum logic [9:0] { U0, U1, U2, U3 } st;` at the unit, `import p::*;` in the module (p exports `st`), then a read of `U2` is E3010 `undeclared` where all three oracles read the label — `inject_cu_items` drops the whole unit typedef item when the module's import exports its name, and the labels are not p's (PRE = POST). Loud
- **Measured by:** §4.5.573 review rounds 1–2, differential EL1 / B5 / C1 / C2
- **Code site:** `hdl-parser/src/module_items.rs::inject_cu_items_filtered`

### PC-054 — §4.5.573 census

- **Defect & Repro:** An `import` inside a function body is E2002 where both oracles run it: `function automatic int f; import p::*; st x; return $bits(x); endfunction` (iverilog and verilator `12`). PRE = POST
- **Measured by:** §4.5.573 census (F_body_import)
- **Code site:** the function-body item parser (`hdl-parser/src/functask.rs`)

### PC-055 — §4.5.573 census

- **Defect & Repro:** A generate block's import that the module repeats is ignored for VALUES: with `localparam int W = 5; import p::*;` in the module (p's `W = 7`), `if (1) begin: g import p::*; initial $display("%0d", W); end` prints `5` where iverilog, sv2v → iverilog and verilator print `7` — the block's import is the nearer scope (§26.3); without the block import all four print `5`. The same for an enum LABEL read through the block (`200` for the oracles' `1`). PRE = POST
- **Measured by:** §4.5.573 census (V_redundant_const and its control); review round 1, differential EL2
- **Code site:** `elaborate/src/generate.rs` (the redundant block-import rule)

### PC-056 — §4.5.573 review

- **Defect & Repro:** A module VALUE named like a unit-scope typedef does not shadow the type where a type may stand: `typedef logic [7:0] W;` at the unit, then `import p::W;` (p's `parameter int W = 5`) or a module `localparam int W = 5;` with no import at all — `localparam int K = W + 1` reads the value (`6`), but `$bits(W)` and the cast `W'(x)` read the unit's type (`bits=8 cast=ff`) where sv2v → iverilog and verilator print `bits=32 cast=1f` (iverilog refuses the unit typedef beside the package parameter). With a later `import q::*;` offering q's `typedef … W`, PRE read q's type (`bits=16 cast=ffff`; IEEE 1800-2017 §26.3: an explicitly imported name is not wildcard-imported) and POST prints the import-free twin's line; when q's `W` is `int` PRE's `bits=32` matched the oracles only by that width (POST `8`). Without the unit typedef POST prints the oracles' line (PRE `16 ffff`)
- **Measured by:** §4.5.573 review round 3, soundness D5 and its twins (D5nq, D5nu, D5lp, D5int)
- **Code site:** `hdl-parser` (a value binding leaves the bare type maps in place; the explicit-import arm never unbinds)

### PC-057 — §4.5.575 review

- **Defect & Repro:** A format specifier with no argument left prints `x` silently: `$display("%d %d"," ");` prints ` 32 x` where iverilog 13.0 and sv2v → iverilog print ` 32 <%d>` with `WARNING: … missing argument for $display<%d>.` and verilator 5.050 refuses it (`Missing arguments for $display-like format`). Reached with or without a null argument (`$display("%d %d",)` prints the same). PRE = POST
- **Measured by:** §4.5.575 review (c30, k30)
- **Code site:** the display formatter's argument cursor

### PC-058 — §4.5.575 review

- **Defect & Repro:** Oracle split, recorded: a `real` argument with no format specifier — `real r = 1.5; $display(r," ",r);` prints `1.5 1.5` (= verilator 5.050) where iverilog 13.0 and sv2v → iverilog print `1.50000 1.50000`. PRE = POST
- **Measured by:** §4.5.575 review (c56, k56)
- **Code site:** —

### PC-059 — §4.5.575 review

- **Defect & Repro:** False-loud: a null argument of `$swrite` / `$sformat` is E2002 — `$swrite(s,"a","b")` is accepted by iverilog 13.0, sv2v → iverilog and verilator 5.050, all printing `a b`. §4.5.575 accepts a null in the display family only; `$sformatf` and `$writememh` with a null are rejected by the oracles too
- **Measured by:** §4.5.575 review (c38–c40)
- **Code site:** `hdl-parser/src/expr.rs::display_null_from`

### PC-060 — §4.5.576 review

- **Defect & Repro:** Gate gap: the workload corpus pins a digest and an exit code, never a diagnostic code. Until §4.5.576 the `aes` row's `Runs { exit: 1 }` was also the only corpus signal that `aes_key_mem.v:182`'s real out-of-range read is still reported; at `exit: 0` a build that silently dropped that E4002 still grades `ok`. The report is pinned by `oob_read_exit.rs` and `aes_report.rs` on small designs, not on `aes`
- **Measured by:** §4.5.576 review (static)
- **Code site:** `crates/corpus-runner/src/corpus.rs` (`Workload` has no codes field)

### PC-061 — §4.5.576 review

- **Defect & Repro:** Vacuous doc, pre-existing: `per_dim_bounds_guard_equals_across_backends` says the E4002 stderr surface "rides stdout capture", but `simulate_capture`'s `CaptureSink` keeps only `RtlOutput` and `exit_class` never reflected E4002 (only the `$error` family sets `had_error`), so E4002 parity across backends is not compared there. PRE = POST
- **Measured by:** §4.5.576 review (static)
- **Code site:** `crates/sim-engine/tests/backend_equiv.rs:616`, `sim-engine/src/lib.rs:1325`

### PC-062 — §4.5.580 review

- **Defect & Repro:** An x-valued compare used as a size: `{((4'bx100 ==? 4'b1?00)+1){1'b1}}` prints `0` at exit 0 where iverilog 13.0 stops with "Concatenation repeat may not be undefined", and `v8[(4'bx100 ==? 4'b1?00)*3+1:0]` prints `1` where iverilog prints `x`; the plain `==` twins behave the same (PRE = HEAD)
- **Measured by:** differential lens round 2 (Q6 -DREPX, -DPSEL)
- **Code site:** the constant fold of a replication count and a part-select bound: a declined x value is not refused

### PC-063 — §4.5.580 review

- **Defect & Repro:** A fill against a left operand with no width at lowering sizes to 32 bits: `t.uL.w36 == '1` and `t.uL.v8 == '1` print `0 0` where iverilog 13.0 prints `1 1` (PRE = HEAD)
- **Measured by:** soundness lens round 2 (P1)
- **Code site:** `elaborate/src/expr_ctx.rs` `sibling_ctx`: `ir_bits_of(..).unwrap_or(32)`

### PC-064 — §4.5.580 review

- **Defect & Repro:** A plain `==` or relational compare with an x literal as an array dimension: `ad [(4'b1100 == 4'b1?00):0]` has `$size` `x` where iverilog 13.0 prints 1 (as a packed range the same bound is 1 bit, = iverilog) (PRE = HEAD)
- **Measured by:** implementer round 2 (r2/r26 S09, S18)
- **Code site:** `elaborate/src/const_eval.rs` `nonconst_bound_reason` gives no reason for literal operands

### PC-065 — §4.5.580 review

- **Defect & Repro:** Stale-artifact wording: a `.vu` written under another hdl-ast schema is refused (exit 2, E9002) with "sim-ir type shape changed … rerun `velab`", naming the wrong artifact and stage
- **Measured by:** both lenses, round 1 (S8, D6)
- **Code site:** the schema-gate message

### PC-066 — §4.5.580 review

- **Defect & Repro:** Oracle split, recorded: an `inside` set whose elements differ in width — verilator 5.052 sizes every element to the widest, iverilog 13.0's `==?` twins and sv2v → iverilog compare each element on its own (vita: each on its own); §11.4.13 does not say. Confirmed in §4.5.582: `(a4 + b4) inside {4'h0, 8'hFF}` with a4 = 4'hF, b4 = 4'h1 is 0 in verilator (the sum at 8 bits, 0x10), and so are `{[4'h0:4'h0], 8'hFF}` and `{8'hFF, 4'h0}`; the single-width sets `{8'h10}` and `{4'h0}` are 1; sv2v → iverilog and vita print 1 for all five. §4.5.582's grounding note that verilator's `if (v inside {…})` twins compare per pair held only for operands where both readings agree
- **Measured by:** differential lens round 2 (M02); §4.5.582 differential lens round 1 (d08)
- **Code site:** —

### PC-067 — §4.5.580 review

- **Defect & Repro:** Oracle split, recorded: an untyped parameter `UE = 4'd15 + 4'd1` is `0` with `$bits` 4 in vita and verilator 5.052, and `16` with 5 bits in iverilog 13.0
- **Measured by:** differential lens round 2 (K3)
- **Code site:** —

### PC-068 — §4.5.581 review

- **Defect & Repro:** An x-valued `==?` as an indexed part-select WIDTH is silent, the part-select twin of §4.5.580's "x-valued compare used as a size" row: `logic [7:0] x = 8'hA5; wire [3:0] y = x[0 +: 2 + (4'bx100 ==? 4'b1?00)];` prints `y=0001` at exit 0 where iverilog 13.0 and sv2v → iverilog refuse the design. The same on every §4.5.581 build (PRE = HEAD); the range-bound refusal the attempt built never reached this position
- **Measured by:** soundness lens round 1 (G2b, F3)
- **Code site:** the constant fold of an indexed part-select width: a declined x value is not refused

### PC-069 — §4.5.581 review

- **Defect & Repro:** A range bound or array dimension whose constant fold declines on an x/z wildcard compare takes a catch-all at exit 0 — one bit, a `$size` of x, or the declaration's own width — where the oracles size it. A compound pattern: `logic [(4'b1100 ==? {2'b1?, 2'b00}):0] v` is 1 bit where iverilog 13.0 and sv2v → iverilog size 2 (MD1), `logic [3:0] m [0:(4'b1100 ==? {2'b1?, 2'b00})]` has `$size` 4 for 2 (G6), and the same pattern under `==?` or `inside {…}` as an unpacked dimension has `$size` x and as a packed range 1 bit, for 2 (S07, S05). A masked x under a 4-state operator: `[((4'bx100 ==? 4'b1?00) ? 3: 3):0]` is 1 bit for 4 (Sxc), `[((4'bx100 ==? 4'b1?00) \| 1'b1):0]` 1 for 2 (Sxj), an unpacked `[((4'bx100 ==? 4'b1?00) & 1'b0) + 1]` has `$size` x for 1 (Sxe), and the `& 1'b0` bound is 32 bits as a parameter's packed range (Sy1) and 8 elements as an unpacked `[X:0]` (Sy6) where the oracles give 1. Arithmetic with an x value: `[1 + (4'bx100 ==? 4'b1?00):0]` as a packed, typedef, port or function-return range is 1 bit and as a localparam's range 32 bits, where iverilog says 1 and sv2v → iverilog x (G5, G9, G11, G12, G13; an oracle split, and the LRM makes an x bound illegal). PRE = HEAD; §4.5.581's node-keyed refusal made six right bounds loud and its value-keyed one could not reach these shapes
- **Measured by:** soundness lens round 1 (Task 4: G5, G6, G9, G11–G13, MD1), differential lens round 1 (Q9: Sxc, Sxe, Sxj, Sy1, Sy6), the round-1 delta's bound table (S05, S07)
- **Code site:** `elaborate/src/const_eval.rs` (the range-bound catch-all when the i64 lane returns None); `const_wide.rs`'s bitwise, `?:` and arithmetic arms decline on an unknown operand

### PC-070 — §4.5.582 grounding

- **Defect & Repro:** The `inside` operator evaluates a side-effecting left operand once per element: `if (sf(1) inside {"a", "b", "c"})` runs `sf(1)` three times where verilator 5.052 runs it once (iverilog 13.0 aborts on the string compare); the parser's `inside` desugar clones `lhs` into every term, and a range term names it twice under `&&`. Outside `case … inside`'s fix path, which never routes through `parse_inside` (PRE = POST)
- **Measured by:** slice grounding (s3)
- **Code site:** `hdl-parser/src/stmt_ctl.rs::parse_inside` (the `lhs.clone` per term)

### PC-071 — §4.5.582 plan

- **Defect & Repro:** A call returning a signed type as a plain `case` scrutinee compares unsigned: `function int f(input int x); return x; endfunction … case (f(-1)) 4'sb1111: r = 1;` prints `r=0` (and `function logic signed [3:0] g` with `case (g(-1)) 8'sb1111_1111:` prints 0) where iverilog 13.0 and verilator 5.052 print 1; the `==` twins (`f(-1) == 4'sb1111`) are right. CLASS with §2 🆕 B ⓑ's blocker and the §2 "size cast over a FUNCTION-CALL leaf" row: one fix (give `expr_self_signed` the declared return type, 21 callers). `case … inside`'s twin is refused (clause 1, `l13_call_returning_signed_as_case_expression`) (PRE = POST)
- **Measured by:** plan probe (p5)
- **Code site:** `elaborate/src/expr_ctx.rs:451` (`expr_self_signed`'s `_ => false` for `Call`), read by `lower_case`'s collective sign (`stmt_flow.rs`) and `hoist_case_scrutinee`'s capture sign
- **Fixed:** the common sign and the captured operand take the canonical rule; both programs print 1 (`cli/tests/builtin_method_type.rs`)

### PC-072 — §4.5.582 review

- **Defect & Repro:** Plain `casez` / `casex` do not extend an unsized literal whose top digit is `x` / `z` beyond 32 bits (§5.7.1 extends it with `x` / `z` to the expression width): `logic [63:0] e = 64'hFFFF_FFFF_0000_0001; casez (e) 'b?1: m1 = 1;` and `casex (e) 'bx1: m2 = 1;` print `m1=0 m2=0` where sv2v → iverilog and verilator 5.052 print `m1=1 m2=1`; vita's `inside`, `==?` and case-inside on the same literal extend it (`m3=1 m4=1`, = verilator; sv2v → iverilog contradicts itself there: `casez` 1, `==?` 0) (PRE = POST)
- **Measured by:** differential lens round 1 (d07, d04 m5)
- **Code site:** the plain-case label compare (`CasezEq` / `CasexEq`): the unsized x/z-MSB literal (`unsized_xz_lits`) is not widened past its 32-bit lowering

### PC-073 — §4.5.582 implementer

- **Defect & Repro:** A `(min:typ:max)` operator as a plain `case` scrutinee is captured at its own width: `logic [7:0] a = 8'h80, b = 8'h80; case ((1:a + b:2)) 9'h100: m = 1; default: m = 0; endcase` prints `m=0` where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `m=1`; the `case ((a + b))` twin is right (`m=1`). `case … inside` sees through `(min:typ:max)` and refuses its twin (clause 4, `l18_min_typ_max_operator_case_expression`) (PRE = POST)
- **Measured by:** implementer probe (mtm_plain)
- **Code site:** `elaborate/src/case_inside.rs::case_ctx_operator` (the classification `case_operand_takes_ctx` uses, extracted verbatim) strips `Paren` only, so `lower_case`'s §12.5 context pass leaves the `MinTypMax` selector self-determined

### PC-074 — §4.5.582 review

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052's case-inside compares a signed range that spans zero as unsigned, at any width — `logic signed [3:0] v; case (v) inside [-4'sd2:4'sd1]: m = 1;` prints `m=0` for v = −2..1 (its `if (v inside {…})` twin also 0), `us.k = -1` against `[-2:0]` prints `m=0` while verilator's own `if (us.k inside {[-2:0]})` prints 1 (the self-contradiction that disqualifies it on such ranges), and `case (f(-1)) inside [-2:1]` prints 0 where sv2v → iverilog prints 1 (`s65 = -1` in `[-2:0]` the same). A range whose bounds are both negative (`[-2:-1]`) answers the same compared unsigned, so it is no evidence. sv2v → iverilog and hand-IEEE give `m=1`, and vita follows them (`case_inside.rs` `v04_all_signed_ranges`)
- **Measured by:** slice grounding (c05); soundness lens round 1 (d06c, d04b; O1); differential lens round 1 (d14b)
- **Code site:** —

### PC-075 — §4.5.584 grounding

- **Defect & Repro:** A `for (int …)` loop variable inside the statement of a delay control is E3010 `undeclared net/variable top.__forvar_i_N` (six errors, exit 1): `initial #0 begin for (int unsigned i = 0; i < 4; i++) z[i] = a[i]; end` and `initial #0 for (…) z[i] = a[i];`, with `a = 4'h5` set by another `initial`, where iverilog 13.0 prints `z=5`; `initial begin #0; for (…) … end` runs on both (`z=5`). Loud, outside the comb time-0 path (PRE = POST)
- **Measured by:** slice grounding (fv1, fv3; fv2 control)
- **Code site:** `hdl-parser/src/stmt_ctl.rs:330-374` (the `__forvar_` rename)

### PC-076 — §4.5.584 review

- **Defect & Repro:** A sequential UDP misses a time-0 0→1 clock edge: `dff_udp f(q, clk, d)` (`initial q = 1'b0`, `(01) 1: ?: 1`) with `logic clk = 1'b0;` and `clk = 1'b1;` in an `initial`, `d` driven to 1 by a combinational UDP, prints `e t=1 d=1 q=0` where iverilog 13.0 and verilator 5.052 print `e t=1 d=1 q=1` (both print `b2 t=0 d=1 q=0` first, as vita does) (PRE = POST)
- **Measured by:** differential lens round 2 (r2u/ud1)
- **Code site:** not traced; the sequential desugar's input shadows power on `x` and are seeded on the first input change (`hdl-parser/src/udp.rs`)

### PC-077 — §4.5.584 review

- **Defect & Repro:** A combinational UDP's output read by a flop in the batch that changes the UDP's input: `logic k, clk; inv u(o, k); always @(posedge clk) q <= o; initial begin k = 1'b0; clk = 1'b1; #1 $display(…); end` prints `t=1 q=x o=1` where iverilog 13.0 and verilator 5.052 print `t=1 q=1 o=1`: the UDP's output port settles after the batch, the ROADMAP §2 "Delays / events" CA-hop class (PRE = POST)
- **Measured by:** differential lens round 2 (r2u/ud4)
- **Code site:** —

### PC-078 — §4.5.584 review

- **Defect & Repro:** A UDP instance with a delay, `inv #2 u(o, k);`, is five E2002 (`expected '(' after '#', found '2'`, …); iverilog 13.0 runs it with the delay (`a t=1 o=x` / `w t=2 o=1` / `b t=6 o=1` / `w t=7 o=0`), verilator 5.052 without it (`w t=0 o=1` / `a t=1 o=1` / `w t=5 o=0`) (PRE = POST)
- **Measured by:** differential lens round 2 (r2u/ud9)
- **Code site:** `hdl-parser/src/instances.rs:162`

### PC-079 — §4.5.584 review

- **Defect & Repro:** An `initial`'s first time-0 slice reads a combinational UDP's output as `x`: `wire o; logic k = 1'b0; inv u(o, k); initial begin $display("i0 t=%0t o=%b", $time, o); … end` prints `i0 t=0 o=x` where iverilog 13.0 and verilator 5.052 print `i0 t=0 o=1` (all three `e t=1 o=1`) (PRE = POST)
- **Measured by:** differential lens round 1 (b2/u5a)
- **Code site:** not traced; the table's `initial` and the reader share the first batch, and the output port settles after it

### PC-080 — §4.5.584 review

- **Defect & Repro:** `force` on an `always_comb` variable is counted as a second driver: `always_comb y = a;` with `force y = 2'd3; … release y;` in an `initial` is E3001 `variable y is written by always_comb AND by initial`, exit 1, where iverilog 13.0 runs it (`f t=1 y=11` / `r t=2 y=11` / `a t=3 y=10`) and verilator 5.052 warns `MULTIDRIVEN` and runs it (`f t=1 y=11` / `r t=2 y=01` / `a t=3 y=10`) (PRE = POST)
- **Measured by:** differential lens round 1 (b2/fr1)
- **Code site:** `elaborate/src/multidriver.rs:628-639`

### PC-081 — §4.5.584 review

- **Defect & Repro:** `supply1` and `tri1` nets are E3009 `unsupported net/var kind (v1)` (the refusal manual 006 §2.9 documents); with a combinational UDP reading one (`supply1 vdd; inv u(o, vdd);`, `tri1 pu; inv u(o, pu);`) iverilog 13.0 and verilator 5.052 print `b2 t=0 o=0` / `e t=1 o=0` (PRE = POST)
- **Measured by:** differential lens round 1 (b3/u6a, u6b)
- **Code site:** `elaborate/src/netdecl.rs:119`

### PC-082 — §4.5.585 grounding and review

- **Defect & Repro:** A function that calls a task is accepted (IEEE 1800-2017 §13.4: a function shall not enable a task): a module `function void` calling a task runs (q18_fv_calls_task, q18p_fv_calls_task_plain: vita `t=1 y=2` / `t=3 y=0`, exit 0, where verilator 5.052 says `%Error-FUNCTIMECTL: q18_fv_calls_task.sv:9:5: Functions cannot invoke tasks (IEEE 1800-2023 13.4)` and iverilog 13.0 `q18p_fv_calls_task_plain.sv:9: error: Functions cannot enable/call tasks.`), and so does a class function or constructor calling a class task (u8_case, u8_c_ft_this_nowrite, u23_ctor_cls_task, q3p_paramcls: verilator `%Error-FUNCTIMECTL`, iverilog `Functions cannot enable/call tasks.`); a `unique` miss in such a task reports at t0 through a continuous assign (u8_case `0@3:12` ×2, q3p_paramcls_case ×2). A NON-void module function calling a task is refused (u2s_m_ft_nowrite, u2a_m_ft_nowrite_auto: E3009 13:7). PRE = POST on every cell
- **Measured by:** slice grounding (D1), differential lens O3, soundness lens q3p
- **Code site:** —

### PC-083 — §4.5.586 review

- **Defect & Repro:** vita accepts `priority0`, a keyword IEEE 1800-2017 does not define (its `unique_priority` qualifiers are `unique`, `unique0` and `priority`; A.6.6, recalled), as `priority` with the no-match report suppressed, where both oracles reject it: `priority0 case (r)` matching no item (`r = 2'b11`, items `2'b00` / `2'b01`) prints `y=9`, exit 0, and so does `priority0 if (a) y = 1; else if (b) y = 2;` with `a = b = 0` (p0/a_case, p0/a_if), where iverilog 13.0 says `t.sv:6: syntax error` (exit 6 and 4) and verilator 5.052 `%Error: t.sv:6:15: syntax error, unexpected case` / `%Error: t.sv:6:15: syntax error, unexpected if` (exit 1); manual 003 and 006 §1.4 document it as vita's non-standard keyword (PRE = POST)
- **Measured by:** differential lens P3 (e04), soundness lens round 2 (Q-e); implementer cells p0/a_case, p0/a_if
- **Code site:** `hdl-parser/src/lib.rs` `at_priority0_qualifier`; `hdl-parser/src/assertions.rs` `parse_unique_priority`

### PC-084 — §4.5.586 review

- **Defect & Repro:** `priority0` is a reserved word in vita only: `logic priority0;` with `priority0 = 1'b1;` and `$display("p=%0d", priority0);` (p0/b_ident) is eight E2002, the first `t.sv:2:9: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'priority0'`, exit 1, where iverilog 13.0 and verilator 5.052 print `p=1` (PRE = POST)
- **Measured by:** implementer cell p0/b_ident (after differential lens P3)
- **Code site:** `hdl-lexer/src/lib.rs:705`
- **Fixed:** `priority0` is an identifier; the program prints `p=1` (`cli/tests/small_grammar_accepts.rs`)

### PC-085 — §4.5.586 review

- **Defect & Repro:** A lifetime on a design-unit header (IEEE 1800-2017 A.1.2 `module_keyword [ lifetime ] module_identifier`, recalled) is refused: `program automatic p(input logic [1:0] r);` (prog/autonq) is thirteen E2002, the first `t.sv:1:9: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'automatic'`, exit 1, where iverilog 13.0 prints `y=1` then `t.sv:13: $finish called at 100 (1s)` and verilator 5.052 prints `y=1`; `module automatic top;` (prog/modauto) is six E2002, the first `t.sv:1:8: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected identifier, found keyword 'automatic'`, where both print `ok`. The same program without `automatic` runs (prog/plain: `y=1`), so differential P4's "program blocks do not parse" (b05) is this qualifier (PRE = POST)
- **Measured by:** differential lens P4 (b05); implementer cells prog/autonq, prog/modauto, prog/plain
- **Code site:** `hdl-parser/src/module_items.rs:387` `parse_module_like` (`self.ident` right after the `module` / `program` / `interface` keyword)

### PC-086 — §4.5.587 grounding

- **Defect & Repro:** A level event control on a select whose index holds a call gets a refusal that depends on whether the call folds: `@(v[f(1) - 10 + 3])` over `logic [15:0] v` is E3009 "a level (non-edge) event control on a select of a dynamic-storage handle, a string, a subroutine's automatic local or through a function call is not supported: vita watches a select through a net it derives at module scope" when `f(1)` folds (k_evlvl_if_N: the cause that applies is named last, after three that do not), and "a level (non-edge) event control on a select with a variable index is not supported: vita would wake the process at time 0 where the selected value did not change; …" when it declines (k_evlvl_case_N, a `case` body). Verilator 5.052 refuses both designs (`Unsupported: Impure function calls in sensitivity lists`); iverilog 13.0 rejects the `unique if` text (PRE = POST)
- **Measured by:** §4.5.587 grounding (g2d k_evlvl)
- **Code site:** `elaborate/src/events.rs:901` (`event_select_indices_constant`), the refusal at `:821`

### PC-087 — §4.5.587 grounding

- **Defect & Repro:** A `localparam` array initializer that calls a function runs as a time-0 frame call instead of folding: `localparam int A [2] = '{f(2), 1};` with a `unique if` or `unique case` miss in `f` prints `warning[VITA-W4031] W-RUN-UNIQUE-VIOLATION: value is unhandled for priority or unique case statement [in top.f] [at time 0]` before `A0=7`, where verilator 5.052 prints `A0=7` and no report; iverilog 13.0 says `sorry: unpacked array parameters are not supported yet.` (one oracle). `run.json` lists `f` as framed for the no-miss twin too (PRE = POST)
- **Measured by:** §4.5.587 grounding (b_pa_if_M, b_pa_case_M)
- **Code site:** the constant-array parameter capture (not traced)

### PC-088 — §4.5.587 implementer

- **Defect & Repro:** An elaboration-task `%s` of a call renders the call at 32 bits: `$info("s=%s", g(2));` in a module, `g` returning `logic [7:0]` `8'h41`, prints `info[VITA-I3006] I-ELAB-USER-INFO: s= A [in top]` where verilator 5.052 prints `-Info: …: s=A` (iverilog 13.0 refuses: `Elaboration task $info parameter [2] 'top.g(32'sd2)' is not constant.`); the body spelled `g = "A"` is E3009 "an elaboration `$info` argument is not a constant this pass can render (a literal, a parameter, `%m` and the `%d %h %b %o %s %c` specs are)" (PRE = POST)
- **Measured by:** §4.5.587 implementer G6 (g12f, g12a)
- **Code site:** `elaborate/src/elab_task.rs:92`, `:95`

### PC-089 — §4.5.587 implementer

- **Defect & Repro:** Oracle split, recorded: `$bits` of a net declared AFTER the parameter that reads it — `localparam int B = $bits(late); logic [f(2):0] late;` — is E3009 "parameter `B` value is not a constant: undefined name `late` is not a constant" in vita, `B=0` in iverilog 13.0 and `B=8` in verilator 5.052 (PRE = POST)
- **Measured by:** §4.5.587 implementer G6 (g05q)
- **Code site:** —

### PC-090 — §4.5.587 review

- **Defect & Repro:** Loud where the oracles run, refusals manual 006 lists (PRE = POST): an interface instance array (`ifc ia[1:0];`, header default `W = cf(2)`) is E3009 `interface instance arrays are outside the MVP` where iverilog 13.0 and verilator 5.052 print `b=4 W=3` (r03); a package `export q::f;` is E2002 `expected '(' before port connections, found '::'` where both print `P=3` (r14); a two-dimensional instance array `child u[1:0][1:0] (.p(bus));` is E3009 "instance array `u` needs exactly one [msb:lsb] range", with no oracle value (iverilog `sorry: Multi-dimensional arrays of instances are not yet supported.`; verilator refuses that design's 16-bit connection as needing 4 or 8 bits) (r02)
- **Measured by:** differential lens round 2 (r02, r03, r14)
- **Code site:** `elaborate/src/iface_inst.rs:149`; the package item parser; `elaborate/src/instance_array.rs:34`

### PC-091 — §4.5.589 review

- **Defect & Repro:** A package compiled into another staged compilation unit is refused: package `p` from one file (`vcmp --work`) and a module calling `p::f` from another, linked by `velab -L --top top`, give `E3009` "unsupported hierarchical function call `p.f` (the callee must be a framed function with input-only scalar formals and a non-string return, reached through an instance path)", naming a construct the design does not have, and a module's `import q::*` of a package in another unit gives `velab` `E3009` "import from unknown package `q`"; the same two files run one-shot (`vita a.sv b.sv`): `v=255` = iverilog 13.0, verilator 5.052 and sv2v → iverilog (cu_a / cu_b), and `v=15 b=4 u=255` = all three on the same text in one file (two/a + two/b; two/ab). `velab -L` loads only the `--top` units' instantiation closure (manual 004 §15), which holds no package. The refusal is PRE = POST
- **Measured by:** differential r2 cu_a / cu_b; soundness r2 two/a, two/b
- **Code site:** `velab` library loading; `elaborate/src/package.rs:1355` (`import from unknown package`); `elaborate/src/hier_defer/func_call.rs:158`

### PC-092 — §4.5.591 implementer

- **Defect & Repro:** An explicit import written in a `generate … endgenerate` region loses to a `$unit` enum label of the same name: `package pk; localparam E1 = 7; endpackage`, `typedef enum {E0, E1} e_t;` at the unit, and `generate import pk::E1; endgenerate` with `localparam int K = E1;` in a module print `eclg E1=1 K=1` where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `eclg E1=7 K=7`. The parser copies the unit typedef into the module unless a module item shadows one of its labels, and that scan does not look inside a generate region; the label is an outer-scope declaration, so §4.5.591's explicit-import conflict leaves it out (PRE = POST; pinned `import_one_binding_per_key.rs` `known_wrong_a_unit_label_beside_a_generate_region_import`)
- **Measured by:** implementer mutant M14 (Ecu_lbl_gen)
- **Code site:** `hdl-parser/src/module_items.rs` `inject_cu_items` (§2 🆕 AF's site)

### PC-093 — §4.5.590 plan

- **Defect & Repro:** A continuous assign settled on a variable's declared `x` at time 0 delivers an edge Icarus Verilog never fires: `logic a; wire v; assign v = (a === 1'bx);` with `initial a = 1;` and `always @(v)`, `@(posedge v)`, `@(negedge v)` printers (nc1) prints `V t=0 v=0`, `PV t=0 v=0`, `NV t=0 v=0`, where iverilog 13.0 prints `V t=0 v=0`, `NV t=0 v=0` and verilator 5.052 `V t=0 v=0` (2-state). The seed settle evaluates every continuous assign on the declared defaults before the first batch, and the t0 edge rebuild delivers its move to `1` as a posedge; §4.5.590 closes the same edge for an assign below a held one (x2b) by holding it, not for a non-call assign like this one (PRE = POST)
- **Measured by:** plan audit 3 (nc1; x2b, x2c the held twins)
- **Code site:** the t0 seed settle (`sched/scan_arm.rs` `settle_cont_assigns`, every assign seeded dirty; tier-3 `native/run.rs`) and the t0 edge rebuild

### PC-094 — §4.5.590 plan

- **Defect & Repro:** A class-handle member write in a method a continuous assign calls is ignored on a constructed object: `class C; D d; … function logic [1:0] f(…); … d = new(x, z); …` with `C obj; initial obj = new;` and `assign y = obj.f(a, b);` (u20d) prints `W4020` "null/X class handle dereference (write ignored) [at time 0]" after the first call and `dnull=1` (`d == null`) on every later call, where verilator 5.052 prints `dnull=1` on the first call and `dnull=0` after (iverilog 13.0 aborts: `internal error: 14vvp_wide_fun_t: recv_object(...) not implemented`); the W4020 text names a null or X handle where `obj` is constructed. PRE printed the same write and a `(read X)` from its call on `x` before `dut init`; the counter shows the per-settle re-run of §2 🆕 AB (a) (vita `t=1 n=5`, verilator `t=1 n=1`) (the ignored write PRE = POST)
- **Measured by:** plan audit 2 (u20d); pinned `unique_if_chain.rs` `a_constructor_called_through_new_stays_silent_at_time_0` (one W4020)
- **Code site:** not traced (a class member handle written through a frame call from a continuous assign)

### PC-095 — §4.5.590 grounding

- **Defect & Repro:** A function a continuous assign calls that calls a `function void` with formals is refused with a reason the design does not have: `function void g(input logic x); $display(…); endfunction`, `function logic [1:0] f(…); g(x); return {x, z}; endfunction`, `assign y = f(a, b);` (u31) is `E3009` "frame function/task `f` body uses an assignment to a net outside the function, which is outside the frame-call subset (only blocking assigns to its own locals, if/else/case/loops, and nested task calls are supported)", exit 1, where iverilog 13.0 and verilator 5.052 print `g t=0 x=0` and `t=1 y=01` (PRE = POST)
- **Measured by:** slice grounding (c6/u31)
- **Code site:** the frame-call subset check (not traced; a `function void` is lowered as a task)

### PC-096 — §4.5.590 plan

- **Defect & Repro:** A `static` lifetime on a declaration in an automatic function is a parse error: `function automatic logic [7:0] f(input logic x); static int cnt = 0; …` (pl_p2_static_cnt) is `E2002` "expected '=' or '<=' after lvalue, found keyword 'int'" (IEEE 1800-2017 §6.21 allows it, recalled); no oracle runs the design: iverilog 13.0 `sorry: Overriding the default variable lifetime is not yet supported.`, verilator 5.052 `%Error-DIDNOTCONVERGE` (its continuous assign calls the counter) (PRE = POST)
- **Measured by:** plan audit 2 (pl_p2)
- **Code site:** `hdl-parser/src/functask.rs` `tf_body` (the per-declaration lifetime override accepts only `automatic`)
- **Also seen (batch 10's triage map, run again at round 2 on main `132563c1` and batch 10's group-1 build, md5 `c51a39e5`, same lines):** the same E2002 in a STATIC function, a task and a package function, where IEEE 1800-2017 §6.21 (ieee1800-2017.txt:5381-5383) requires the keyword for an initialized variable ("an explicit static keyword shall be required when an initialization value is specified as part of a static variable's declaration"): `function int id(); static int n = 0; n++; return n; endfunction` and `task t(output int r); static int k = 5; k++; r = k; endtask` (t32) `error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' or '<=' after lvalue, found keyword 'int'`; `package p; int unsigned seed = 0; function int next_id(); static int id = 0; id = id + 1; return id; endfunction endpackage` (t14) the same; iverilog 13.0 = verilator 5.054 `1 2 | 6 7` and `1 | 2`; at `2ccf1d4b` the arm is `functask.rs:708-714`, whose comment says `static` is not a reserved word there

### PC-097 — §4.5.593 grounding

- **Defect & Repro:** A `localparam` whose declared range the parser cannot fold enters the parse-time constant table (`const_locals`) at its raw initializer: `localparam T X = -4;` under `parameter type T = logic [7:0]` (ptS_ctl; audit twin ptT_ctl) and `localparam logic [W-1:0] X = -4;` under a header `parameter W = 8` (ptW_ctl), read by `typedef struct packed { logic [X+8:0] a; } s_t;`, print `sb=5 X=252` where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `sb=261 X=252`; per instance (ptWo, `#(.W(16))`) `t.u16 sb=5 X=65532` where all three print `t.u16 sb=65541`; a generate index `g[X+5].K` (ptG_ctl) answers `gk=1` where iverilog and verilator refuse the design (no `g[257]`); the `localparam int W = 8` twin (ptL_ctl) is right (PRE = POST; §4.5.593's cut does not move it)
- **Measured by:** slice grounding (ptS_ctl, ptG_ctl) and audit (a/p4)
- **Code site:** `hdl-parser/src/params.rs` `param_item_to_module_item` (`const_param_fits` answers `_ => true` when `[T$w-1:0]` does not fold)

### PC-098 — §4.5.592 grounding

- **Defect & Repro:** A module-scope name is visible before its declaration: body parameters are bound before every elaboration walk, so a module-level generate-case label (V01m: `case (8'd99) … K:` above `localparam logic [7:0] K = 8'd99;` prints `@k 200 bits=8`; iverilog 13.0 ``Unable to bind parameter `K' in `top'`` … `Check for declaration after use.`), an `initial` reading a later generate-region `localparam` (Z5l `@K=5`; iverilog ``Unable to bind wire/reg/memory `K' in `top'``) and a net width or generate decision under a `$unit` `localparam K = 4` (N2m: `wire [K-1:0] w` above the module's `localparam K = 8` prints `@bits=8 w=255`; N2m2, `case (K)`, prints `@def`; iverilog `@bits=4 w=15`, `@four`, the `$unit` `K`) read the later declaration, where IEEE 1800-2017 §26.3 binds only a declaration before the reference; sv2v → iverilog and verilator 5.052 print vita's values and are no oracle on this axis (ROADMAP §2 "Oracle splits"); a forward chain among module parameters is E3009 like iverilog (M1) (PRE = HEAD)
- **Measured by:** slice grounding (V01m, N2m, N2m2, Z5l, M1)
- **Code site:** `elaborate/src/instance.rs` body-parameter binding before the walks (:612–700)

### PC-099 — §4.5.592 grounding

- **Defect & Repro:** A write above a generate block's own variable declaration binds that variable, not the visible outer one: IEEE 1800-2017 §26.3 Example 1 without its illegal line 5 (Z0a: `package p; int x; endpackage`, then `import p::*; if (1) begin: b initial x = 1; int x; initial x = 2; end`) prints `@px=0 bx=2` where the LRM ("line 2 initializes p::x. Line 4 initializes top.b.x.") and iverilog 13.0 give `@px=1 bx=2` (verilator 5.052 `@px=0 bx=2`, sv2v → iverilog `@px=z bx=2`, no oracle on this axis: ROADMAP §2 "Oracle splits"); the parameter twin Z0b is ROADMAP §2 "Scoping"'s later-walk reads line (PRE = HEAD)
- **Measured by:** slice grounding (Z0a)
- **Code site:** not traced (a block's nets exist from the Nets walk, before any process is lowered)

### PC-100 — §4.5.592 grounding

- **Defect & Repro:** A hierarchical generate-case label into a later block is skipped: `case (8'd99) gb.K: … default: …` in block `ga`, with `localparam logic [7:0] K = 8'd99;` in a later block `gb` (V15), takes `default` (`@def 9 bits=4`, exit 0) where iverilog 13.0 and sv2v → iverilog refuse (``A hierarchical reference (`gb.K') is not allowed in a constant expression.``) and verilator 5.052 fails (`%Error: Internal Error: V15_laterblk.sv:4:10:../V3Const.cpp:3386: Not linked`); neither reading gives `default`: bound, `gb.K` matches; refused, nothing runs (PRE = HEAD)
- **Measured by:** slice grounding (V15)
- **Code site:** `elaborate/src/generate.rs` generate-case label scan (an unfoldable label is skipped: ROADMAP §2 🆕 T)

### PC-101 — §4.5.592 grounding

- **Defect & Repro:** A >64-bit part-select of a generate-scope `localparam` as a generate-case scrutinee is refused: `localparam [127:0] K = {64'h1, 64'h5}; case (K[64:0]) 65'h1_0000_0000_0000_0005: …` (Z3d2) is `E3010` "generate-case scrutinee is not a constant", exit 1, where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `@k 200 bits=8`; the forward spelling (Z3d, `K` declared after the `case`) is refused by iverilog too (§26.3). Loud, safe (PRE = HEAD)
- **Measured by:** slice grounding (Z3d, Z3d2)
- **Code site:** the generate-case scrutinee fold (`elaborate/src/generate.rs` `GenItem::Case`, i64)

### PC-102 — §4.5.592 review

- **Defect & Repro:** A constant call in a generate region binds a `$unit` function over the region's own, later one: `function automatic integer f(input integer x); f = x + 100; endfunction` at the unit, and `generate if (f(1) == 2) … else … function automatic integer f(input integer x); f = x + 1; endfunction endgenerate` in the module (DF04), prints `@unit` where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `@region` (§26.3: a call searches its scope to the end) (PRE = HEAD)
- **Measured by:** differential lens round 1 (DF04)
- **Code site:** not traced; candidates ROADMAP §2 🆕 AF (`inject_cu_items`), 🆕 AG (the module-level constant table)

### PC-103 — §4.5.594 plan

- **Defect & Repro:** A signed operand of a real-valued delay reads unsigned: `localparam logic signed [7:0] X = -4;` with `initial begin #(X * 1ns); $display("fired t=%0t", $time); end` (Cpt_X) prints `fired t=252` where iverilog 13.0 and verilator 5.052 print nothing before `#400 $finish` (a negative delay); a signed array element (Cpt_AS, `AS[0] * 1ns`) the same (iverilog `sorry: unpacked array parameters are not supported yet.`); the continuous-assign twin `assign #(X * 1ns) w = 1'b1;` (Cct_X) prints `w=1 t=252`, iverilog nothing; the unsigned twin `#((X + 2'b00) * 1ns)` (Cpt_L) is right (`fired t=252`, iverilog and verilator); sv2v → iverilog prints `fired t=0` for every `* 1ns` cell and verilator `t=0` for every constant-driver CA delay, so neither is an oracle there (PRE = §4.5.594's cut)
- **Measured by:** plan audit 2 (Cpt_X, Cpt_AS, Cct_X, Cpt_L)
- **Code site:** `delay_plain_units` → `const_unsigned_selfdet`

### PC-104 — §4.5.594 plan

- **Defect & Repro:** An operator-tree override onto a TYPED parameter binds the unlimited fold, not the tree's own width and sign: `m #(.P(X + 2'b00))` with `localparam logic signed [7:0] X = -4;` onto `parameter logic [15:0] P` (Kot_L) prints `P=65532` and onto `parameter int P` (Koi_L) `P=-4`, where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `P=252` (the sum is unsigned); onto `parameter logic [127:0] P` (Dmw_L; interface twin Diw_L) `P=0000000000000000fffffffffffffffc`, all three `P=000000000000000000000000000000fc` (PRE = §4.5.594's cut; the untyped-target twin is ROADMAP §2 "Index sealing"'s unreadable-override-leaf line)
- **Measured by:** plan audits 2–3 (Kot_L, Koi_L, Dmw_L, Diw_L)
- **Code site:** the override value lane (not traced)

### PC-105 — §4.5.594 plan

- **Defect & Repro:** Oracle note, recorded: iverilog 13.0 fires a continuous assign whose driver is constant and whose delay holds a constant call at t=0: `assign #(fg(2)) w = 1'b1;` (p1), `#(8'd252 + fg(2))`, `#(f2(254))`, `#((X + 2'b00) + f2(2))`, `#(fd(2))` and `#(8'd252 + fd(2))` (p2–p6) each print `w=1 t=0` (vita p1 `w=1 t=2`); with a changing driver it delays right (p11 `assign #(fd(2)) w = r;`, `r` 0→1 at 10: `w=1 t=12`; p12 `w=1 t=264`); verilator 5.052 prints `t=0` for every constant-driver CA delay, the literal twin too, so a constant-driver CA delay holding a call has no live oracle (hand-IEEE)
- **Measured by:** plan (a/ivd p1–p6, p11, p12)
- **Code site:** —

### PC-106 — §4.5.595 grounding

- **Defect & Repro:** An ANSI output-port variable's initializer is dropped: `module t(output logic [3:0] y = 4'd5); initial #1 $display("y=%0d", y); endmodule` prints `y=x` where iverilog 13.0 and verilator 5.052 print `y=5` (IEEE 1800-2017 §23.2.2.2, Syntax 23-4 footnote 2: initializing a variable output port is legal); the same with an `always_ff @(posedge clk) y <= 4'd3;` that has not fired by #1 (vita `y=x`, both oracles `y=5`). §4.5.595 now reports such a port under `always_comb` (E3001) or `always_ff` (W3060) as its body twin, whose initializer does apply (PRE = POST on the value)
- **Measured by:** slice implementer probes pdef, pdef_ff
- **Code site:** `elaborate/src/ports.rs` `elaborate_ports` reads no `AnsiPort::default` (the net's `init` is `default_init(kind, width)`)

### PC-107 — §4.5.595 review

- **Defect & Repro:** An interface body gets no single-driver check (IEEE 1800-2017 §9.2.2.2): `check_multidriver_processes` runs for module instances only. `interface ifc(input logic a, output logic y); always_comb y = a; always_comb y = !a; endinterface` instantiated as `ifc u(.a(a),.y(y));` prints `y=1` at exit 0, where iverilog 13.0 prints `y=0` and verilator 5.052 reports `%Warning-MULTIDRIVEN: …: Variable written to in always_comb also written by other process (IEEE 1800-2023 9.2.2.2): 'y'` (`--binary`: `%Error: Exiting due to 2 warning(s)`); the body-variable twin (`logic y;` inside the interface) is the same (vita `y=1`, iverilog `y=0`, verilator MULTIDRIVEN) (PRE = POST)
- **Measured by:** soundness lens round 1 F8 (source); re-measured by the slice (ifp, ifb)
- **Code site:** `elaborate/src/instance.rs:1321` is the only caller; interface ports are built by `elaborate_ports` from `iface_inst.rs:611`

### PC-108 — §4.5.597 slice

- **Defect & Repro:** Timing reached through a CALLED task is not counted by the `always_ff` rule of IEEE 1800-2017 §9.2.2.4 ("one and only one event control and no blocking timing controls"): `always_ff @(posedge clk) begin t_dl; q <= d; end` with `task automatic t_dl; #1; endtask` runs at exit 0 (vita `c1 q=x`, `c2 q=1`, `c3 q=0`, `c4 q=1`, `c5 q=0`) where iverilog 13.0 counts through the task and refuses it (`error: a blocking delay is not allowed in an always_comb, always_ff or always_latch process.`), verilator 5.052 prints `0 0 1 0 1` and sv2v → iverilog `x 0 1 0 1` (the value split is ROADMAP §2's "A CA hop lands after the whole batch"); a header-less `always_ff begin t_ev; q <= d; end` with `task automatic t_ev; @(posedge clk); endtask` counts 0 and is `VITA-E3061`, where iverilog refuses it too (`the first statement of an always_ff process must be an event control statement.`) and verilator and sv2v print `1 0 1 0 1`. Its plain-`always` twin `always begin t_ev; q <= d; end` warns `VITA-W3056` ("always with neither @(...) nor in-body timing is unschedulable; lowered as an inert process") and prints `1 1 1 1 1` where all three tools print `1 0 1 0 1` (PRE = POST)
- **Measured by:** slice grounding hd_task_dl, hl_task_ev, hl_task_ev_tw
- **Code site:** `elaborate/src/ff_timing.rs::ff_body_timing` and `frames_classify.rs::stmt_has_timing` walk no `UserTaskCall` body

### PC-109 — §4.5.597 slice

- **Defect & Repro:** The `always_comb` / `always_latch` timing rule is not enforced: IEEE 1800-2017 §9.2.2.2 says an `always_comb` "shall not include those that block, have blocking timing or event controls, or fork-join" (§9.2.2.3 the same for `always_latch`), and vita runs both. `always_comb begin @(a) y = a & b; end` (i2_comb_ev) prints `y=x 1 1 0`, sv2v → iverilog the same, verilator 5.052 `0 1 1 0`, iverilog 13.0 refuses (`error: an event control is not allowed in an always_comb, always_ff or always_latch process.` / `error: there must be no event controls or blocking delays in an always_comb process.`); `always_latch begin #1 if (a) y = b; end` (i2_latch_delay) prints `y=x x 1 0`, verilator `0 1 0 0`, sv2v `x 1 1 1`, iverilog refuses (`a blocking delay is not allowed …` / `there must be no event controls or blocking delays in an always_latch process.`). Left as is: §4.5.584 deliberately runs 13 designs with timing in these bodies (PRE = POST). The intra-assignment spelling is the same rule: `always_comb y = #1 x;` (k01b) prints `Y 1 0 / Y 5 1 / Y 9 0`, sv2v → iverilog the same, verilator 5.052 `Y 0 0 / Y 5 1 / Y 9 0`, iverilog 13.0 refuses it (`a blocking delay is not allowed in an always_comb, always_ff or always_latch process.`) (PRE = POST)
- **Measured by:** slice grounding i2_comb_ev, i2_latch_delay; Q-ALWINTRA r2 lens-diff
- **Code site:** `elaborate/src/stmt_flow.rs::lower_proc_block` (only `final` and, since §4.5.597, `always_ff` are checked)

### PC-110 — §4.5.597 review

- **Defect & Repro:** A `final` block's timing check misses a BLOCKING intra-assignment `#` or `@` (IEEE 1800-2017 §9.2.3: a `final` block executes in zero time): `final begin b = #3 a; $display("final b=%0d t=%0t", b, $time); end` runs at exit 0 and prints nothing (the block suspends at the delay and never resumes), where iverilog 13.0 refuses it (`error: final statement contains a delay.`) and verilator 5.052 too (`%Error: …: Delays are not legal in final blocks (IEEE 1800-2023 9.2.3)`); `b = @(posedge clk) a;` the same at exit 0 (iverilog `error: final procedures cannot have event statements.`; verilator builds it and prints nothing); the statement twin `#3 b = a;` is `VITA-E3009` ("a final block executes in zero time — timing controls (#/@/wait) are illegal inside it") (PRE = POST)
- **Measured by:** review N3 (fin_blk, fin_blkev, fin_dl)
- **Code site:** `elaborate/src/frames_classify.rs::stmt_has_timing` has no `Blocking { delay / event }` arm

### PC-111 — | §4.5.600 grounding | A `logic` variable's part that no continuous `assign` drives reads `x`, where iverilog 13.0 reads `z`: `logic [3:0] r; assign r[1:0] = a;` prints `r=xx10` (iverilog `zz10`, verilator 5.052 `0010`), and `logic [7:0] lg [2]; assign lg[0] = b;` prints `10 xx` (iverilog `10 zz`, verilator `10 00`). An oracle split on the undriven value: IEEE 1800 §6.5 lets the parts be written separately and §6.8 gives an unwritten 4-state variable `x`; iverilog nets the variable. §4.5.600 keeps the same `assign` loud on a variable that is not `logic` (§3.b `cont-var-partial`) rather than add sites to the split. |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-112 — | §4.5.600 grounding | A continuous `assign` whose function reads a variable that is not an argument re-runs when that variable changes: `logic [7:0] w, k; function logic [7:0] f; f = k * 2; endfunction assign w = f;` with `k = 3` then `k = 5` prints `t1 w=6 t2 w=10` = verilator 5.052, where iverilog 13.0 and sv2v 0.0.13 → iverilog print `t1 w=6 t2 w=6` (IEEE 1800 §10.3.2 re-evaluates the right-hand side when an operand changes; `k` is no operand of `f`). A function reading only its formals agrees in all three. §4.5.600 keeps a call-bearing `assign` loud on a variable that is not `logic` (§3.b `real-cont-assign`). |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-113 — | §4.5.600 review | An enum whose base type is 2-state holds an x: `typedef enum bit [1:0] {P, Q, R} f_t; f_t f1, f3; assign f1 = f_t'(d); always @* f3 = f_t'(d);` with `d = 2'bx1` prints `f1=x1 f3=x1` (PRE the same), where iverilog 13.0 and verilator 5.052 print `f1=01 f3=01` (sv2v → iverilog `x1`, it drops the 2-state type). The enum's net is not in the engine's `two_state_nets` (its declared kind is the enum, not `bit`); the non-ANSI-port twin of this record gap was closed in §4.5.600. |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-114 — | §4.5.600 review | An enum variable assigned an integral value without a cast is accepted: `typedef enum bit [1:0] {P, Q, R} f_t; f_t f; assign f = d;` runs `f=1` at exit 0 (PRE the same), where iverilog 13.0 refuses it ("This assignment requires an explicit cast.") and verilator 5.052 reports `%Error-ENUMVALUE … Implicit conversion to enum … (IEEE 1800-2023 6.19.3)`. |

- **Defect & Repro:** 
- **Measured by:** 
- **Code site:** 

### PC-115 — §4.5.614 sweep

- **Defect & Repro:** A class extending a typedef alias of a class panics in elaborate after its refusal: `class B; st2 s; endclass typedef B BA; class D extends BA; … endclass` prints `VITA-E3009 class extends unknown class \`BA\`` and then `panicked at crates/elaborate/src/classes.rs:818:47: no entry found for key` (exit 101); the same for `BA` with an enum property or a `'{…}` (row 67a lens cells n.a_alias_base, n.a_alias_base_nomod, n.a_alias_base_pat, n.a_alias_enum); verilator 5.052 runs `n.a_alias_base` as `ga=16 a=5`; PRE (4858082a) = POST
- **Measured by:** row 67b's registry-miss probe sweep
- **Code site:** `elaborate/src/classes.rs:818` indexes a class table by the unresolved base name after reporting it

### PC-116 — §4.5.619 review (lens-diff)

- **Defect & Repro:** `$sscanf` with a real conversion reads nothing and says nothing: `r = 9.0; c = $sscanf("1.5", "%f", r);` prints `a 0 9.000000`, `$sscanf("1.5 7", "%f %d", r, i)` `0 9.000000 x`, `$sscanf("2.5e1", "%e", r)` `0 9.000000`, exit 0 (PRE = POST, native and vm), where iverilog 13.0, sv2v and verilator 5.050 print `a 1 1.500000`, `b 2 1.500000 7`, `c 1 25.000000`; `%f` into an integer also returns 0
- **Measured by:** lens-diff DL07 / DL07b, re-measured
- **Code site:** `exec/stmt_effect.rs:195` `sscanf` → `sched::scan_run`

### PC-117 — §4.5.620 review (lens-diff, lens-sound)

- **Defect & Repro:** A blocking assignment pattern onto a WHOLE unpacked array writes element by element with no capture of its right-hand side: `logic [7:0] y[1:0]; y[1] = 8'h03; y[0] = 8'h04; y = '{8'h05, y[1]};` prints `05 05` (also through a cast, `x = '{8'h05, 8'(x[1])}`), where iverilog 13.0 and sv2v → iverilog print `05 03` (verilator 5.050 `05 05`); the leading index is re-read per element: `int m[1:0][1:0]; m[1] = '{7, 7}; m[0] = '{0, 1}; m[m[0][1]] = '{5, 6};` prints `7 7 5 1` with a run-time E4002 at exit 0, where sv2v → iverilog prints `7 7 5 6` (verilator `7 6 5 1`, iverilog `sorry: Assignment to an array slice`). PRE (c09d819e) = POST; the slice lane of §4.5.620 refuses both shapes on a slice
- **Measured by:** lens-diff L28_tw_cast_whole, lens-sound L28S_leadwhole, re-measured
- **Code site:** `elaborate/src/arrays/pattern.rs` `lower_array_pattern_window` with no slice

### PC-118 — §4.5.620 review (lens-sound)

- **Defect & Repro:** A part-select write to a task `output` formal named like a module array writes the module array: `int v [3:0];` beside `task tk(output logic [7:0] v); v = 8'h00; v[6:3] = 4'hF; endtask`, `tk(r5)` prints `r5=00 v0=00000078` at exit 0, where iverilog 13.0, sv2v → iverilog and verilator 5.050 print `r5=78 v0=00000000`; without the same-named module array the write is loud (`undeclared`). PRE (c09d819e) = POST
- **Measured by:** lens-sound L28S_outf2 / L28S_outf, re-measured
- **Code site:** `elaborate/src/lvalue.rs` `lval_part_base` → `lval_base_net` → `lval_write_net`, which does not consult the formal's `out_subst`

### PC-119 — §4.5.621 census

- **Defect & Repro:** A `real` variable in a module-scope concatenation target is accepted: `real r; logic [3:0] b; {r, b} = 8'h5A;` prints `MR r=0.000000 b=a` at exit 0, where iverilog 13.0 and sv2v → iverilog refuse (`concatenation operand can not be real`) and verilator 5.050 refuses (`Expected integral input to CONCAT`). PRE (c09d819e) = POST; the frame lane of §4.5.621 declines a `real` target and stays loud
- **Measured by:** census c22_49, re-measured
- **Code site:** `elaborate/src/lvalue.rs` `collect_lval_chunks`, the `Lvalue::Concat` arm

### PC-120 — ENG-1c landing (mutant N5 verdict, side probe; queued as ROADMAP §5.2 Q-XNONINT)

- **Defect & Repro:** A `real` conditional whose condition is x returns a wrong value when the two arms are equal: `real a = 1.5; real c = 1.5; real b; reg s; s = 1'bx; #1 b = s ? a: c;` prints `E bits=43cffc0000000000 b=4609434218613702656.000000` at exit 0 (4609434218613702656 = 0x3ff8000000000000, the bit pattern of 1.5 read as an integer); PRE 73d22f5e = BASE a2110111 = BASE 9483559e = ENG-1c, native, vm and interp; the same with `c + 0.0` as the second arm; iverilog 13.0, sv2v → iverilog and verilator 5.052 print `E bits=3ff8000000000000 b=1.500000` (IEEE 1800-2017 §11.4.11, ieee1800-2017.txt:11914-11917: an ambiguous condition with logically equivalent arms returns either arm). Equal NaN arms (`a = c = $bitstoreal(64'h7ff8000000000001)`) print `N bits=43dffe0000000000`, iverilog and sv2v `0000000000000000` (verilator, 2-state, `7ff8000000000000`); unequal arms (`c = 2.5`) print `D bits=0000000000000000` as iverilog and sv2v do
- **Measured by:** E/r3/land/n5 cells7 `xr1`, `xr2`; out7 (iv, s2v, vl, PRE, BASE, POST); reland/xr (BASE 9483559e, ENG-1c rebased)
- **Code site:** —

### PC-121 — hyg-ci (CI red at 9d60771d, queued as ROADMAP §5.2 Q-NANCANON)

- **Defect & Repro:** A NaN made from non-NaN real operands carries the CPU's default-NaN sign: `real z, m, inf, r; z = 0.0; m = -1.0; inf = 1.0e308 * 10.0;` then `r = z / z;` (and `inf - inf`, `inf + -inf`, `z * inf`, `inf / inf`, `m ** 0.5`, `$sqrt(m)`, `$ln(m)`, `$log10(m)`, `$pow(m, 0.5)`, `$asin(2.0)`, `$acos(2.0)`, `$sin(inf)`, `$cos(inf)`, `$tan(inf)`, `$acosh(0.5)`, `$atanh(2.0)`), each `$display("%h", $realtobits(r))`: on aarch64 every line is `7ff8000000000000` on vita native, vm and interp (9d60771d, debug), iverilog 13.0 and verilator 5.052; on x86-64 (CI ubuntu-latest, RHEL9) the hardware default NaN is `fff8000000000000` (measured on `0.0/0.0` through `q8a_nan_from_zero_by_zero_control`; the libm producers by reading: `(x - x) / 0.0`, `(x - x) / (x - x)`, `0.0 / (x - x)`, `x - x` are hardware NaNs, while `$sqrt` returns libm's constant `F::NAN` and `$acosh(0.5)` propagates it, so those two are `7ff8000000000000` on both). NaN operands, same probe (aarch64): with `pn = $bitstoreal(64'h7ff8000000000001)`, `nn = $bitstoreal(64'hfff8000000000002)`: vita `pn + nn` = `7ff8000000000001`, `nn + pn` = `fff8000000000002` = verilator, iverilog the other operand (`fff8000000000002`, `7ff8000000000001`); `-nn` vita = verilator `7ff8000000000002`, iverilog `fff8000000000002`; `$sqrt(nn)` vita `7ff8000000000000`, iverilog = verilator `fff8000000000002`; `$ln(nn)` all three `fff8000000000002`; an int assigned `z / z` is vita = verilator `00000000`, iverilog `xxxxxxxx`
- **Measured by:** hyg-ci probe `nan_producers.sv` (vita, iverilog `-g2012`, verilator `--binary`); CI log of run 40409819684
- **Code site:** `sim-engine/src/eval/binops.rs` `arith` (the real arm), `eval/sysfunc.rs:801–821` (libm calls), `third_party/libm` `log.rs:88`, `log10.rs:62`, `pow.rs:225`, `asin.rs:87`, `acos.rs:86`, `sin.rs:71`, `cos.rs:66`, `tan.rs:68`; the native / JIT real ops

### PC-122 — §5.2 row 24 design review (d1)

- **Defect & Repro:** A gate output terminal that is a nested select is refused at the MODULE HEADER, not at the terminal: `module top; logic [7:0] v; logic x = 1; buf (v[7:4][1], x); …` prints `t.sv:1:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: nested lvalue select (v1: single-level) [in top]`, and the literal packed-struct member terminal `buf (h.a[9], x)` the same at `t.sv:1:8` (an output-port actual's refusal is located at its instance, `t.sv:3:7`); iverilog 13.0 refuses the terminal (`Variable 'v' cannot be driven by a primitive or continuous assignment with non-default strength.`, `Failed to elaborate primitive output expression top.v['sd7:'sd4]['sd1].`), sv2v → iverilog refuses; PRE 9d60771d, every backend; loud, location only
- **Measured by:** row 24 design review D1 (d1.mdrv_gate_named); park carry cells d1.plain_nested, d1.mem_lit_gate
- **Code site:** `elaborate/src/lvalue.rs:556` `lval_base_net` reports through `self.error` (`driver.rs:402`, no source location)

### PC-123 — §5.2 row 24 lens-sound note 8 (c7/f1.twostate)

- **Defect & Repro:** A literal packed-struct member part-select partly below its member reads all x where the plain twin reads the in-range bits: `typedef struct packed { logic [15:8] a; logic [3:0] b; } h_t; h = {8'hb5, 4'h3}; v = 8'hb5;` (`logic [15:8] v`) prints `h.a[9:6]` `m=xxxx` beside `v[9:6]` `p=01xx`, where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12386–12387, x for the out-of-range bits only) gives `01xx`; iverilog 13.0 `m=xxxx p=01xx`, sv2v → iverilog `m=0100 p=01xx` (reads the neighbouring member); a member read partly above (`h.a[17:14]`) reads `xx10` = its twin = both oracles. The 2-state twin (`bit [15:8] a`, `s = {8'h5A, 4'h3}`, `s.a[10:7]`) prints `m=xxxx` beside `bit [15:8] v` `v[10:7]` `p=010x`; §11.5.1 reads an invalid 2-state BIT-select as 0 (:12352–12353) but says x for a part-select's out-of-range bits, and the plain `p=010x` = iverilog 13.0 = sv2v → iverilog, verilator `p=0000` (2-state; iverilog `m=1010`, sv2v `m=0100`); PRE 9d60771d, every backend; row 24's plan ruled the literal member read a queue item (plan Q1), and its round-2 build read `010x`
- **Measured by:** row 24 r2 lens-sound note 8, r3 cells cat/twostate_rd, plan P2.1 / Q1; park carry cell plan.q1_lit_lowpart
- **Code site:** `hdl-parser/src/struct_sel.rs:748`: a literal pair below the member's base addresses `OOB_DROP_BIT`, so the whole select reads x ("matching iverilog")

### PC-124 — Q-STRBYTES plan probes (p10, p11)

- **Defect & Repro:** Oracle defect, recorded: iverilog 13.0 and verilator 5.052 `$fscanf` does not match an ordinary format character ≥ 0x80 against the file byte while their `$sscanf` twin does: `l = string'(24'hC84142); n = $sscanf(l, "\310%s", x)` prints `@Q1 1 2` on both, the `$fscanf` of the same three bytes from a file `@Q2 0 0` on both (sv2v → iverilog the same); re-measured over file bytes 7f / 80 / c8: both `1 2` / `0 0` / `0 0`, while `$sscanf` on 0x80 reads `1 2` (a signed-char compare); IEEE 1800-2017 §21.3.4.3 b (ieee1800-2017.txt:29262: an ordinary character matches the next input character) gives `1 2`; vita PRE 9d60771d `@Q1 0 0` `@Q2 0 0` (both through U+FFFD, Q-STRBYTES), which Q-STRBYTES makes `1 2` on both (vita then ahead of both oracles on `$fscanf`)
- **Measured by:** Q-STRBYTES plan probes p10, p11; re-measured 0x7f / 0x80 / 0xc8 boundary (BASE 96af959e, iverilog 13.0, verilator 5.052)
- **Code site:** —

### PC-125 — Q-STRBYTES grounding (c01 L4)

- **Defect & Repro:** Oracle defect, recorded: `p = "\310\x81"; $display("@L4 %h", p);` (16-bit `p`): iverilog 13.0 = sv2v → iverilog `@L4 ff81`, verilator 5.052 `@L4 c881` = vita PRE 9d60771d `@L4 c881` = IEEE 1800-2017 §5.9.1 Table 5-1 (ieee1800-2017.txt:3225: `\ddd` is 1 to 3 octal digits, so `\310` is 0xc8;:3229: `\xdd` 1 to 2 hex digits)
- **Measured by:** Q-STRBYTES cell c01 L4
- **Code site:** —

### PC-126 — Q-STRBYTES grounding (c22 J3)

- **Defect & Repro:** Oracle split, recorded: a `%c` field width: `$display("@J3 [%3c]", 8'hC8)` iverilog 13.0 = sv2v → iverilog pad (`@J3 [ \xc8]`), verilator 5.052 does not (`@J3 [\xc8]`); vita PRE 9d60771d pads as iverilog and re-encodes the byte (`@J3 [ \xc3\x88]`, Q-STRBYTES)
- **Measured by:** Q-STRBYTES cell c22 J3
- **Code site:** —

### PC-127 — Q-STRBYTES grounding (c26 T1)

- **Defect & Repro:** Oracle defect (iverilog), recorded: `$timeformat(0, 0, "\310s", 6); #3 $display("@T1 %t\|", $time);` (no timescale, 1ns) prints `@T1 3\xc8s\|` on iverilog 13.0 = sv2v → iverilog and `@T1 0\xc8s\|` on verilator 5.052; IEEE 1800-2017 §20.4.2 Table 20-2 (ieee1800-2017.txt:27207: units 0 = 1 s) with precision 0 gives verilator's `0`; vita PRE 9d60771d `@T1 0\xef\xbf\xbds\|` (the digit = verilator; the suffix byte is Q-STRBYTES)
- **Measured by:** Q-STRBYTES cell c26 T1
- **Code site:** —

### PC-128 — Q-STRBYTES grounding (c18 A4)

- **Defect & Repro:** Oracle defect, recorded: iverilog 13.0 drops the parameter part of a string parameter concatenation: `parameter string P = "\310A"; localparam string LP = {"B", P}; parameter [15:0] Q = "\310A";` `$display("@A4 %s\|%s\|%s\|", P, LP, Q)` prints `@A4 \xc8A\| \|\xc8A\|` where sv2v → iverilog = verilator 5.052 print `@A4 \xc8A\|B\xc8A\|\xc8A\|` (IEEE 1800-2017 §11.4.12.2, ieee1800-2017.txt:12041–12045); vita PRE 9d60771d keeps every part (`@A4 \xef\xbf\xbdA\|B\xef\xbf\xbdA\|\xc3\x88A\|`; the bytes are Q-STRBYTES)
- **Measured by:** Q-STRBYTES cell c18 A4
- **Code site:** —

### PC-129 — Q-STRBYTES grounding (c24 G1)

- **Defect & Repro:** Oracle split, recorded: a format held in a string variable: `f = {\"@G1 \", string'(8'hC8), \" %0d\|\"}; $display(f, 5);` prints `@G1 \xc8 5\|` on iverilog 13.0 = sv2v → iverilog (the variable is the format) and `@G1 \xc8 %0d\|` + a separate `5` on verilator 5.052 (the variable printed as text, the argument after it); vita PRE 9d60771d formats it as iverilog (`@G1 \xef\xbf\xbd 5\|`; the byte is Q-STRBYTES)
- **Measured by:** Q-STRBYTES cell c24 G1
- **Code site:** —

### PC-130 — Q-STRBYTES plan probe (p12)

- **Defect & Repro:** Oracle defect, recorded: sv2v decodes a source byte that is not UTF-8 to U+FFFD itself: `s = \"\xC8A\";` (raw byte 0xc8 in the file) `$display(\"@R1 %s\| %0d\", s, s.len)` prints `@R1 \xef\xbf\xbdA\| 4` through sv2v → iverilog where iverilog 13.0 and verilator 5.052 print `@R1 \xc8A\| 2`, so sv2v is no oracle for raw source bytes; vita PRE 9d60771d refuses the file (`error[VITA-E8005]: cannot read 't.sv': stream did not contain valid UTF-8`, queued Q-SRCBYTES)
- **Measured by:** Q-STRBYTES plan probe p12
- **Code site:** —

### PC-131 — Q-STRBYTES plan probe (p06)

- **Defect & Repro:** vita defect, queued (Q-ATOREAL-WS): `s = string'(40'hC2A0312E35); r = s.atoreal; $display(\"@R1 %f\", r);` (NBSP then `1.5`) prints `@R1 0.000000` on iverilog 13.0, sv2v → iverilog and verilator 5.052 (no ASCII white space, no number) where vita PRE 9d60771d prints `@R1 1.500000` (`parse_real_prefix` decodes lossily and skips Unicode white space; Q-STRBYTES leaves it byte-identical, boundary B18); an ASCII space before `1.5` gives `1.500000` on all four
- **Measured by:** Q-STRBYTES plan probe p06
- **Code site:** Q-ATOREAL-WS

### PC-132 — Q-STRBYTES design review (z01)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 stops a time step's output at a NUL byte: `$display(\"Z01 [a\000b]\"); $display(\"Z02 [%c]\", 8'h00);...` (lines Z01 to Z23 in one time step) prints `Z01 [ab]` then `Z02 [` and nothing more of that step (the next output is the following step's); iverilog 13.0 = sv2v → iverilog print every line (`Z01 [a b]`, `Z02 [\x00]`); never read verilator on a time step that prints a NUL
- **Measured by:** Q-STRBYTES cell z01
- **Code site:** —

### PC-133 — Q-STRBYTES design review (z04 X2 X4)

- **Defect & Repro:** Oracle defect, recorded: iverilog 13.0 truncates a string value at a NUL: `u = $sformatf(\"a%cb\", 8'h00)` is `61` len 1 and `$sformat(u, \"%s\|%c\|%5s\", h, 8'h00, e)` is `c8 41 80 7c` len 4, where verilator 5.052 keeps every byte (`61 00 62` len 3; `c8 41 80 7c 00 7c 20 20 20 c3 a9` len 11); IEEE 1800-2017 §6.16 (ieee1800-2017.txt:4470) says a string variable shall not contain `\0`, which neither engine applies; vita PRE 9d60771d = verilator, untouched by Q-STRBYTES (the NUL lines stay)
- **Measured by:** Q-STRBYTES cell z04 X2 X4
- **Code site:** —

### PC-134 — Q-STRBYTES design review (z13)

- **Defect & Repro:** Oracle split, recorded: an unknown format specifier byte: `$display(\"Q1 [%\303\251]\"); $display(\"Q2 [%\310]\"); $display(\"Q3 [%5\310]\");` print `Q1 [<%\xc3>\xa9]`, `Q2 [<%\xc8>]`, `Q3 [<%5\xc8>]` on iverilog 13.0 (each wrapped in `<..>`), verilator 5.052 refuses the file (`%Error: t.sv:3:5: Unknown $display-like format code: '%\xc3'`); vita prints the `%` and the byte unchanged (`%\xc3\xa9`, `%\xc8`): no oracle, IEEE-by-hand lines in Q-STRBYTES's table
- **Measured by:** Q-STRBYTES cell z13
- **Code site:** —

### PC-135 — Q-STRBYTES design review (z10 P1 P4)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 ignores a `%p` field width: `e = \"\303\251\"; $display(\"P1 [%8p]\", e); $display(\"P4 [%-8p]\", e);` prints `P1 [\"\xc3\xa9\"]` and `P4 [\"\xc3\xa9\"]` (no pad); iverilog 13.0 has no `%p` of a string; IEEE 1800-2017 §21.2.1.8 (ieee1800-2017.txt:28965: each 8 bits one character) counts bytes, so vita pads 4 (Q-STRBYTES: PRE padded 5, one per character) — no oracle, IEEE-by-hand lines
- **Measured by:** Q-STRBYTES cell z10 P1 P4
- **Code site:** —

### PC-136 — Q-STRBYTES design review (z06)

- **Defect & Repro:** Oracle limit, recorded: iverilog 13.0 refuses an elaboration task with more than one argument: `$info(\"I5 [%5s]\", \"\303\251\");` (module scope) gives `t.sv:3: sorry: Elaboration tasks currently only support a single string argument.` (rc 4); sv2v → iverilog and verilator 5.052 (at compile) are the oracles for z06
- **Measured by:** Q-STRBYTES cell z06
- **Code site:** —

### PC-137 — Q-STRBYTES review r1 (n10 S2 S3)

- **Defect & Repro:** Oracle defect (verilator), recorded: verilator 5.052's `$sscanf` fails on a format-literal byte ≥ 0x80: `n = $sscanf("x\377y", "x\377%s", a);` gives `@S3 0 Z\|` (n 0, `a` unchanged) and `n = $sscanf("\303\2515", "\303\251%d", c);` gives `@S2 0 0\|`, where iverilog 13.0 = sv2v → iverilog print `@S3 1 y\|` and `@S2 1 5\|` (IEEE 1800-2017 §21.3.4.3, ieee1800-2017.txt:29262: an ordinary character matches the next input character); vita = iverilog (S2 on PRE 9d60771d and since; S3 since Q-STRBYTES, PRE `0 Z` matched the literal as U+FFFD); never read verilator's `$sscanf` on a byte ≥ 0x80
- **Measured by:** Q-STRBYTES r1 differential lens cell n10
- **Code site:** —

### PC-138 — Q-STRBYTES review r1 (n11 T1)

- **Defect & Repro:** Oracle defect (verilator), recorded: verilator 5.052 left-justifies a `%t` with an explicit field width: `$timeformat(-9, 2, " \310s", 12); #5 $display("@T1 [%16t]\|", $time);` (`` `timescale 1ns/1ps ``) prints `[5.00 \xc8s ]` where iverilog 13.0 prints `[ 5.00 \xc8s]` (IEEE 1800-2017 §21.2.1.3, ieee1800-2017.txt:28784: a field is padded on the left; `%-14t` left-justifies on both); sv2v → iverilog loses the timescale (`5000000000.00 \xc8s`); vita PRE 9d60771d and Q-STRBYTES = iverilog
- **Measured by:** Q-STRBYTES r1 differential lens cell n11
- **Code site:** —

### PC-139 — Q-STRBYTES review r1 (n20 U1 U2, s04 P1)

- **Defect & Repro:** Oracle defect (verilator), recorded: verilator 5.052 converts a matched plusarg whose value is not a number: argv `+S=\xC3\xA95`, `$value$plusargs("S=\303%h", h)` writes `5` (it skips the byte a9) and `"S=\303%d"` writes `0`; argv `+S=\xC3\xA9`, `"S=\303%d"` writes `0` (s04 P1); `"S=%d"` of `é5` writes `0`; iverilog 13.0 = sv2v → iverilog write x and warn (`Invalid hex value passed to $value$plusargs:` / `Invalid decimal value...`); vita writes x with W4028 (U1 U2 P1 since Q-STRBYTES, whose byte prefix now matches; PRE missed the prefix); never read verilator's `$value$plusargs` numeric value on a non-number
- **Measured by:** Q-STRBYTES r1 differential lens cell n20, soundness lens cell s04
- **Code site:** —

### PC-140 — Q-STRBYTES review r1 (n21 L9)

- **Defect & Repro:** Oracle split, recorded: `%-4s` of a packed value with a leading NUL byte in an elaboration task: `parameter [23:0] P = 24'h00C841; $info("@L9 [%0s][%-4s][%s]\|", P, P, P);` verilator 5.052 (compile text) `@L9 [\xc8A][ \xc8A ][ \xc8A]\|` keeps the leading NUL of `%-4s` as a space; sv2v → iverilog `@L9 [\xc8A][\xc8A ][ \xc8A]\|` drops it (iverilog refuses a multi-argument elaboration task); vita = sv2v on PRE 9d60771d (as `c3 88`) and since Q-STRBYTES (manual 005: `%Ns`, `%0s` and `%-s` strip NUL)
- **Measured by:** Q-STRBYTES r1 differential lens cell n21
- **Code site:** —

### PC-141 — Q-STRBYTES review r1 (n27 Z1, n03 W4)

- **Defect & Repro:** Three-way split, recorded: a `0` before a `%c` field width: `$display("@Z1 [%03c][%03c]\|", 8'h41, 8'hC8);` iverilog 13.0 = sv2v → iverilog zero-pad (`@Z1 [00A][00\xc8]\|`), verilator 5.052 does not pad `%c` (`@Z1 [A][\xc8]\|`, as c22 J3), vita pads with spaces on PRE 9d60771d (`[ A][ \xc3\x88]`) and since Q-STRBYTES (`[ A][ \xc8]`); IEEE 1800-2017 §21.2.1.3 (ieee1800-2017.txt:28786) gives string values leading spaces and names no zero flag; `%04s` pads with spaces on all four
- **Measured by:** Q-STRBYTES r1 differential lens cells n27, n03
- **Code site:** `sim-engine/src/builtins/render.rs` (`%c` arm)

### PC-142 — §5.2 Q-MEMBSRC plan (member oracles)

- **Defect & Repro:** Oracle defect, recorded: iverilog 13.0's packed-struct member selects contradict its own plain twin on an index that wraps in its self-determined width (`typedef struct packed { logic [15:8] a; logic [0:7] c; logic [8:15] d; logic [1:0][3:0] m; logic [7:0] z; } h_t; h_t h = 40'hA53CF0960F;`, the plain twins `logic [15:8] v = 8'hA5; logic [0:7] u = 8'h3C; logic [8:15] dd = 8'hF0;`, `localparam bit [2:0] C = 3'd7;`, `localparam logic signed [4:0] S = -5'sd1;`): `h.a[C + 3'd1]` `1` beside the plain twin `x`, `h.a[C + 3'd1 +: 2]` `01` / `xx`, `h.d[C + 3'd1]` `0` / `x`, `h.c[C + 3'd1 +: 2]` `10` / `00`, `h.a[S]` `1` / `x`, and it asserts `elab_expr.cc:2372` on `h.a[C + 3'd2 -: 2]`; sv2v → iverilog member reads widen too (`h.a[C + 3'd1]` `1`, `h.a[~N]` (N = 4'd7) `0`, `h.c[C + 3'd1]` `1`, `h.c[C + 3'd1 +: 2]` `11`, `h.m[C + 3'd1]` `xxxx`, and its md plain twin `mm[C + 3'd1]` `xxxx`); IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12351–12353) gives the plain twins' values (`x`, `xx`, `x`, `00`, `x`; `h.a[~N]` `1`, `h.c[C + 3'd1]` `0`, `h.m[C + 3'd1]` `0110`), which vita PRE 9d60771d reads on the plain twins while its member reads are wrong (Q-MEMBSRC); neither oracle is a member oracle: use IEEE and the plain twin
- **Measured by:** Q-MEMBSRC plan cells iv1/direct.* and its lane table (sv2v columns)
- **Code site:** —

### PC-143 — Q-DECLSELBOUND plan (Q8, zr01)

- **Defect & Repro:** A zero replication inside a constant concatenation declines in a declaration range bound: `logic [{ {0{4'bx}}, 2'd1 }:0] d;` prints `A n=1` at exit 0, where IEEE 1800-2017 §11.4.12.1 (ieee1800-2017.txt:12015–12016) drops the zero replication and iverilog 13.0, sv2v 0.0.13 -> iverilog and verilator 5.052 give `n=2`; silent-wrong, pre-existing (PRE 9d60771d)
- **Measured by:** Q-DECLSELBOUND plan cells7
- **Code site:** `elaborate/src/const_wide.rs` `fold_self_bits` (zero replication declines)

### PC-144 — Q-DECLSELBOUND plan (Q9, pk01 md01 pk04 md04)

- **Defect & Repro:** A function-local `localparam` (a `block_item_declaration`) is E2002 at parse: `function automatic int f; localparam logic [0:3] W = 4'h5; logic [W[0:1]:0] t; return $bits(t); endfunction` prints `expected statement, found keyword 'localparam'`; legal, all three oracles `n=2`; loud (PRE 9d60771d)
- **Measured by:** Q-DECLSELBOUND plan cells6
- **Code site:** `hdl-parser` function body statements

### PC-145 — Q-DECLSELBOUND plan (Q10, fx01 fx02 fx04 fx08 fx09 fx19 fx26)

- **Defect & Repro:** Casts and system functions over a literal x in a declaration range bound are E3009 "a cast / `$countones` that is not a constant here is not allowed in a constant range bound" where IEEE gives a value: `logic [$countones(4'bx1x1):0] d;` (IEEE n=3), `[$isunknown(4'bx):0]` (n=2), `[$onehot(4'bx100):0]` (n=2), `[$countbits(4'bx1x1, 1'bx):0]` (n=3), `[bit'(4'bx):0]` (n=1), `[int'(4'bx) + 1:0]` (n=2); loud, legal (PRE 9d60771d)
- **Measured by:** Q-DECLSELBOUND plan cells4
- **Code site:** `elaborate/src/const_eval.rs` `nonconst_bound_reason`

### PC-146 — Q-DECLSELBOUND plan 2 (Q16, s:d03b)

- **Defect & Repro:** An enum-typed name in a constant select: `typedef enum logic [0:3] {EA = 4'd5, EB = 4'd6} e_t; logic [EA[0:1]:0] d;` prints `A n=1` at exit 0 where IEEE 1800-2017 §6.19 / §11.5.1 and verilator 5.052 give `n=2` (iverilog 13.0: "out of order", it drops the base's direction); `localparam e_t E = EB;` is E3009 "undefined name `EB` is not a constant" where sv2v and verilator run it (`n=1`); PRE 9d60771d; silent-wrong / loud, pre-existing
- **Measured by:** Q-DECLSELBOUND lens-sound s:d03b, plan 2 p2/a15
- **Code site:** `const_select.rs` `const_select_base` (no enum base range)

### PC-147 — §5.2 Q-WITHREAL review (r1 lens-diff N1, r2 lens-diff N2)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 mis-types a reduction with a `with` clause. Over rd = '{1.5, 2.5}, rn = '{-1.5, -2.5}, id = '{1, 2}: it zero-extends a signed with-sum (`longint ql = rn.sum with (int'(item))` 4294967291, hand -5), types the sum by the receiver (`real rr = id.sum with (item * 1.5)` 4.000000 over a dynamic array, 4.500000 over a fixed one, hand 4.5), widens a 1-bit sum (`rd.sum with (item >= 1.5)` 2, hand 0: a 1-bit with-expression sums in 1 bit, IEEE 1800-2017 §7.12.3, ieee1800-2017.txt:7199-7200), prints 0 for `%h` / `%b` / `%o` / `%f` of a with-sum (`$display("%h", rd.sum with (shortint'(item)))` 0, hand 0005; its int-receiver control prints `fffffffb` right), stops with an internal error on a nested `with` (`V3AstNodeExpr.h:818: Unexpected Call`), gives `$bits` 32 / 64 for a with-reduction over an 8- / 12-bit with-expression (IEEE 8 / 12), and reads an outer real iterator as an integer in a nested `with` (`rd.sum(x) with (id.sum(y) with (y * x))` 9.000000, with rd = '{1.5, 4.5} 15.000000; hand 12.0 / 18.0). So verilator is not a second oracle for a with-reduction's type or width (ROADMAP §5.2 Q-WITHREAL). iverilog 13.0 refuses `with`; the parked Q-WITHREAL patches give hand on every line but the nested-`with` ones, which are E3010 on PRE 01cac4b3 and r2 alike (ROADMAP §3.b with-outer-iterator)
- **Measured by:** Q-WITHREAL r1 lens-diff (a_meth AM_neg_l AM_ge AM_h, a_recv AR_dyn_r, l_outer); r2 lens-diff (scratch/vltwin, vln3)
- **Code site:** none (oracle)

### PC-148 — P-PCTU plan (C3 / Q8; the scan half of ROADMAP §5.2 P-PCTU)

- **Defect & Repro:** `$fscanf` / `$sscanf` `%u` / `%z` (the binary read, IEEE 1800-2017 §21.3.4.3, ieee1800-2017.txt:29362–29374) are not implemented: the scan stops at the conversion and reads nothing — over the bytes `$fwrite(fd, "%u%z", 32'h44434241, 32'h41)` writes, `$fscanf(fd, "%u", a)` returns 0 and leaves 0 where iverilog 13.0 = sv2v → iverilog print `1 44434241` (`%z` `1 00000041`). Since §4.5.630 a literal format whose `%u` / `%z` the scan can reach is E3009 (a scan's format is always a literal: any other is refused); one after a conversion the scan always stops at (`%f%u`, `%0d%u`) is never reached and keeps its value, and so does a `$sscanf` suppressed read after an assigning conversion with no assigning conversion after it (`%d%*u`: `1 00000005` on "5ABCD", = verilator 5.052 = iverilog = sv2v): PRE gives the count and values the format before the `%*u` gives. A head with only suppressed conversions stays refused (`%*d%*u` on "5": PRE 0, iverilog = sv2v -1), and an unsuppressed zero-width conversion after the read (`%0d`) is refused by design (IEEE does not settle width 0; iverilog = sv2v read nothing, verilator reads no width). The refusal is by format: on an input the scan stops at before the `%u` (`$sscanf("5", "%d%u", a, b)` `1`, iverilog = sv2v; verilator `-1`), PRE's value was IEEE's (r1 lens cells, recorded LOUD-COST)
- **Measured by:** local run log side fsc; local run log qcells sc_*; local run log cells sx_*, lens-diff d1_* d1f_*, lens-sound i01–i16 n03
- **Code site:** `sim-engine/src/sched/scan_arm.rs:408` `_ => break`

### PC-149 — P-PCTU plan (C4, r2)

- **Defect & Repro:** An argument the elaborate gate cannot classify reaches `%u` / `%z` unrefused and writes nothing (= before §4.5.630): a string through `?:` (`c ? s1: s2`) or a hierarchical name (`u0.s`), a real through a hierarchical call (`u0.f`), a real or string through a format held in a variable (`$fwrite(fd, F, r)`, F = "%u") or a later literal format (`$display("<", "%u", r)`); a class handle through `?:` (`c ? h1: h2`, `c ? h: null`), a queue element (`hq[1]`), a hierarchical call (`u0.getc`) or a `?:` of calls (`sel ? getc(0): getc(1)`)
- **Measured by:** local run log qcells gs_tern gs_hier gr_hfn c4_hiercls c4_tern, cells rfr, cells2 gr_lat gs_lat, pcells hs_cond hs_condn h_q
- **Code site:** `elaborate/src/systask.rs` `check_format_unformatted_args` (`ir_expr_is_string`, `ast_handle_kind`: no `?:` / element arm; `unformatted_call_proxy`: no hierarchical-call resolver)

### PC-150 — P-PCTU plan (C6, oracle defects)

- **Defect & Repro:** `$sformat` / `$swrite` `%u` into an integral destination: verilator 5.052 keeps the LEFTMOST characters of a longer byte stream (`$sformat(r8, "%u", 32'h44434241)` `41`, IEEE 1800-2017 §21.3.3 + §5.9 ieee1800-2017.txt:3161–3162 the rightmost `44`; `r16` `4100` / IEEE `0000`; `byte` `41` / `44`; `shortint` `4142` / `4344`); iverilog 13.0 = sv2v → iverilog refuse an `int` / `integer` / net destination ("must be a register or SV string") and cut at the first NUL (`32'h41000000` → `0`, IEEE `0000000000000041`)
- **Measured by:** local run log qcells o2_dest2 o2_kinds o2_dest o2_wire
- **Code site:** — (oracles)

### PC-151 — P-PCTU plan (C7)

- **Defect & Repro:** `%u` / `%z` of an unpacked struct split the oracles: verilator 5.052 writes the `%p` text `'{a:'h41, b:'h4243}`, sv2v → iverilog the flattened vector `43424100`, iverilog 13.0 refuses; IEEE 1800-2017 §21.2.1.2 (ieee1800-2017.txt:28668–28671) writes each member in declaration order, `41000000 43420000` (ROADMAP §5.2 Q-PCTUREC)
- **Measured by:** local run log pcells r_formal rs_tout rs_pkg r_2st
- **Code site:** — (oracles)

### PC-152 — §5.2 Q-XFALLBACK plan (P2, the 294 pair cells)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 sizes the base of `**` at its own width where §11.6.1 makes it context-determined. `CV = ((16'hFFFF + 16'd1) ** (-1))` at a 32-, 40- and 64-bit parameter is `x` in verilator; the base is 16'hFFFF + 16'd1 = 0x10000 at 32 bits, not 0, so IEEE (Table 11-4: a base other than 0, 1, -1 under a negative exponent is 0), iverilog 13.0 and vita give 0. At 8 and 16 bits the base wraps to 0 and all three give `x` (vita E3009).
- **Measured by:** local run log
- **Code site:** — (oracle)

### PC-153 — §5.2 Q-XFALLBACK plan (P2)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 picks an arm for an `x` condition. `CV = ((16'd1 % ('1 + 1'b1)) ? 16'd5: 16'd3)` at an 8- to 64-bit parameter is `…011` (3) in verilator where IEEE 1800-2017 §11.4.11 merges the arms bit by bit (`…0xx1`, iverilog 13.0 the same); vita refuses it (E3009, a ternary over a condition it cannot fold).
- **Measured by:** local run log
- **Code site:** — (oracle)

### PC-154 — §5.2 Q-XFALLBACK review (r1 s2a, dr2 e2a / e2b)

- **Defect & Repro:** Oracle split on an `x` bound into a 2-state parameter, recorded: `localparam int L = 16'd0 % ('1 + 1'b1);` is 0 in iverilog 13.0 and sv2v → iverilog (IEEE 1800-2017 §6.11.2: a 2-state type reads `x` as 0) and `x` in verilator 5.052, which keeps the `x` in an `int` parameter; `localparam int L = (((16'd1 % ('1 + 1'b1)) & 32'hFFFF0000) \| (('1 + 1'b1) >> 20));` iverilog and sv2v 0, verilator `xxxx0000`, and the `logic [31:0]` twin iverilog and verilator `xxxx0000`, sv2v 0 (sv2v drops the 4-state plane there). vita gives 4096 on the two `L = ((X & …) \| …)` cells (Q-XCORE: the known bits of an x-carrying fold) and 0 on `16'd0 % ('1 + 1'b1)` (kept until Q-PARAM2STATE records the target's state).
- **Measured by:** local run log, review-design2/probe/e2a_knownbit_mismatch_l32, e2b_knownbit_mismatch_int
- **Code site:** `elaborate/src/const_fn_width/fold_x.rs` `binder_x_refusal` (test (3))

### PC-155 — §5.2 Q-XFALLBACK review (dr2 tq16–tq18)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 stops with an internal error on a declaration bound that selects with an all-`x` index — `localparam logic [3:0] N = 4'd1 % ('1 + 1'b1);` (x: the divisor wraps to 0 at 4 bits) then `logic [VP[~N] + 1:0] d;` over `localparam logic [15:8] VP = 8'hA5` gives `%Error: Internal Error: tq18.sv:6:13:../V3Number.cpp:1063: toUInt with 4-state 4'bxxxx` — where IEEE 1800-2017 §6.9.1 makes the bound illegal and a refusal is expected; iverilog 13.0 sizes it (`n=1`; it rejects the `P.a[~N]` member spelling of tq16 / tq17), sv2v → iverilog prints `n=x`. vita refuses all three (E3009 on `N`).
- **Measured by:** local run log, tq17, tq18
- **Code site:** — (oracle)

### PC-156 — §5.2 Q-XFALLBACK lens C (diff N-1)

- **Defect & Repro:** Oracle split on an untyped parameter, recorded: iverilog 13.0 sizes an untyped parameter one bit wider than its self-determined expression, so `localparam P = (16'd1 % (16'hFFFF + 16'd1));` is 1 at 17 bits there (`h=00001 b=17`), and sv2v → iverilog prints the same 1 (`b=16`); verilator 5.052 and iverilog `-gstrict-expr-width` give `x` at 16 bits — IEEE 1800-2017 §6.20.2 (the parameter takes the expression's self-determined width) and §11.6.1 (the 16-bit sum wraps to 0, so `%` is `x`, §11.4.3). vita refuses (E3009); PRE bound iverilog's default-mode value 1. The `_y8` / `_y32` / header and `un_y16*` / `un_y8sum` twins split the same way.
- **Measured by:** local run log, lens-diff/strict/*.ivs
- **Code site:** — (oracle)

### PC-157 — §5.2 Q-XFALLBACK lens C (diff N-2)

- **Defect & Repro:** Oracle split on an unsized literal's width, recorded: `localparam logic [31:0] P = 32'd1 % ('hFFFFFFFF + 1);` is 1 in iverilog 13.0 and sv2v → iverilog (their default width mode keeps the sum's carry out of 32 bits) and `x` in verilator 5.052 and iverilog `-gstrict-expr-width` (the `int` twin 0 there: a 2-state target); IEEE 1800-2017 Table 11-21 sizes an unsized constant "Same as integer" (32 bits), so the sum wraps to 0 and the `%` is `x`. vita refuses (E3009); PRE bound 1.
- **Measured by:** local run log, lens-diff/strict/*.ivs
- **Code site:** — (oracle)

### PC-158 — §5.2 Q-XFALLBACK lens C (diff N-3)

- **Defect & Repro:** Oracle defect, recorded: verilator 5.052 reads a `**` base signed inside an unsigned region. `logic [((16'd4 % ((-16'sd1) ** -1)) + 16'd2):0] v;` — IEEE 1800-2017 §11.8.1 makes the region unsigned (one unsigned operand), so the base is 65535, `65535 ** -1` is 0 (Table 11-4), `4 % 0` is `x` and the bound is illegal (§6.9.1); verilator takes the base as -1 (`(-1) ** -1` = -1, `4 % 65535` = 4) and sizes `$bits(v)` 7; iverilog 13.0 prints 1 bit, sv2v → iverilog `x`. vita refuses (E3009); PRE sized 3 bits.
- **Measured by:** local run log
- **Code site:** — (oracle)

### PC-159 — §5.2 Q-XFALLBACK lens D (D-3)

- **Defect & Repro:** Oracle split on a genvar's width, recorded: IEEE 1800-2017 §27.4 (ieee1800-2017.txt:36453–36455) makes a loop generate's index an implicit `integer` localparam, so in `localparam logic [31:0] A = 32'hFFFFFFFF; for (genvar i = 0; i < 3; i++) begin: g logic [((16'd5 / (A + i)) + 16'd3):0] v; end` the 32-bit sum `A + i` wraps to 0 at `i = 1`, the `/` is `x` (§11.4.3) and the bound is illegal (§6.9.1). PRE 719e37d2 refuses it (E3009 "this range bound is `x`: the divisor of the `/` (the `+` operation) is 0 in its 32-bit context" `[in top.g[1]]`) and verilator 5.052 refuses it ("left side of bit range isn't a two-state constant"); iverilog 13.0 and sv2v → iverilog keep the genvar's sum lossless and print `bits=4` for `g[0]`–`g[2]`.
- **Measured by:** Q-XFALLBACK lens D cell f1_gen_loop_genvar
- **Code site:** — (oracle)

### PC-160 — §5.2 row 29 plan (P5; oracle divergence, recorded)

- **Defect & Repro:** An out-of-range constant index on a multi-dimensional packed array writes nothing, as IEEE 1800-2017 §7.4.6 / §11.5.1 say (NOTE 2 permits a compile-time error instead), where iverilog 13.0, sv2v → iverilog and verilator 5.052 write into the neighbouring element: `logic [1:0][2:0][7:0] t; t = '0; t[0][3][5:2] = 4'hf;` prints `R 000000000000` on PRE 719e37d2, all three `R 00003c000000` (wvo_tzc); vita keeps the IEEE reading; no warning
- **Measured by:** row 29 plan census, re-run local run log
- **Code site:** `array_geom.rs` `flatten_word` guard → the drop sentinel (sim-engine `write_chunk`)

### PC-161 — §5.2 row 29 r1 lens (index wider than 32 bits; oracle divergence, recorded)

- **Defect & Repro:** An unpacked word index wider than 32 bits is truncated to its low 32 bits by vita, iverilog 13.0 and sv2v → iverilog alike: `logic [7:0] u [2]; logic [32:0] lj = 33'h1_0000_0001; u[lj] = 8'hff;` writes `u[1]` (w1, PRE 719e37d2 `… ff 00`), where IEEE 1800-2017 §7.4.6 ignores the out-of-range write; queued as Q-IDX64TRUNC
- **Measured by:** row 29 r1 lens-sound F6, re-run local run log
- **Code site:** `array_geom.rs` `flatten_word`

### PC-162 — §5.2 row 29 r2 lens (DN3; oracle split, recorded)

- **Defect & Repro:** An element index is self-determined (IEEE 1800-2017 §11.5.1, Table 11-21), so a 4-bit signed sum wraps before it selects: `logic [15:0][5:2] cP; logic signed [3:0] s4 = 7; cP[s4 + 4'sd2] = 4'h6;` computes -7, out of range, and writes nothing (§7.4.6): PRE 719e37d2 = iverilog 13.0 `R 0000000000000000` (w_a99_wh), where sv2v → iverilog and verilator 5.052 select element 9 (`R 0000006000000000`); the part-select form w_a99 (`cP[s4 + 4'sd2][4:3]`, PRE E3009) splits the same way on row 29's attempts
- **Measured by:** row 29 r2 lens-diff DN3, re-run local run log
- **Code site:** `elaborate/src/packed.rs` `seal_index_unsigned` (SignExtend of a repeatable narrow signed index)

### PC-163 — §5.2 Q-AESINK grounding + plan

- **Defect & Repro:** Two filed claims refuted, recorded. An x reaching a generate-case label is the interpreter's `None`, and no match is right there: gl_div_s0, gl_div_s1, gl_ret_s0, gl_expr_x, xd__G0 take `default` on PRE, iverilog, sv2v and verilator alike, so a sink refusing it, or refusing on a seed mark (`t & 0`, e7: all three take the label), goes right → loud. A mark riding stored values cannot be complete: d1_net_bits (`logic [A+3:0] d; W = $bits(d);`, a net width), d2_genif (`if (A == 0)`, a control dependency), d12_genfor_count (a loop count), d4_enum_auto, d8_override, d10_wide reach a later lane with nothing marked: d1, d2 and d12 have no store between the seed and the reader, d4, d8 and d10 a store no per-binding carrier reaches (a label, a `ResolvedOverride`, a wide value). Hence one design-wide set, set when the 0 is read.
- **Measured by:** local run log, probe/plan, PLAN §4
- **Code site:** `const_fn.rs` `eval_const_call`, `generate.rs` label sink

### PC-164 — §5.2 Q-AESINK r3 lens-sound (a loud crash outside the path, recorded)

- **Defect & Repro:** A return range that calls its own function overflows the stack: `function automatic logic [g(1):0] g(input int a); g = 1; endfunction`, called from a local's initializer in a second function (`logic [3:0] x = g(1);`, `localparam logic [7:0] P = f(1);`): vita `thread 'vita-main' has overflowed its stack`, `fatal runtime error: stack overflow`, SIGABRT, no diagnostic line, PRE 719e37d2 = Q-AESINK's POST. No oracle value: iverilog 13.0 and sv2v → iverilog `assert: elab_expr.cc:2927: failed assertion def`, verilator 5.052 `Verilator internal fault, sorry`
- **Measured by:** local run log, e_ret_width_c (b4)
- **Code site:** not traced: the elaboration of a function's return range

### PC-165 — the review of PR 16 (oracle split, recorded)

- **Defect & Repro:** `break` in a `foreach` with several indices leaves the innermost dimension only: `int a[2][3]; initial foreach (a[i, j]) begin $display("%0d %0d", i, j); if (j == 1) break; end` prints `0 0`, `0 1`, `1 0`, `1 1` in vita and in iverilog 13.0, where verilator 5.054 stops after `0 0`, `0 1`. IEEE 1800-2017 §12.7.3: "Multiple loop variables correspond to nested loops that iterate over the given indices"; §12.8: "The break statement jumps out of the loop". The text does not say which of the loops, so neither answer is filed as wrong; `continue` agrees in all three
- **Measured by:** the review of PR 16 (c16); fe_break and fe_break2, run at `15cf7f56` and on batch 10's binary `a521aa01`, same output
- **Code site:** `hdl-parser/src/stmt_ctl.rs`, the nested loops of a `foreach` with several indices
