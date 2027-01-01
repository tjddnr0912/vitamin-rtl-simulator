# Dormant, Off-Chain & Later-Goal Backlog (`K1–K9` + `G-OT5..G-EL2`)

> Consolidated archive of all open/parked/dormant rows previously in `docs/roadmap/5.2/` outside active chains `G-EH1` and `G-PATTGEN` (`active/`).
> Completed rows (`SYS-1`, `PARSE-1`, `VAL-1..3`, `BIND-1..2`, `Q-WREXT`, `Q-WEXTPOS`, `48`) live only in git history (`git log --grep '§4.5.N'`).
> `K10` refers to the tracks consolidated in [loud-promotions.md](loud-promotions.md) (`§0`, `§4`, `§6`, `§7`, `§8`).

## Later Goal Chains (G-OT5 .. G-EL2) (26)

### `39` — package export declarations are refused at parse (`② F` · target: `G-OT19`)
* slot: after 46
* slot: `package.rs`: file-overlap check at start
* slot: R9.4 · L1, after 46 (R9.3) (owner, 2026-11-09, the record-first order; it was C13 · L1)
* R19 — a package `export p::name;` / `export *::*;` is E2002 (`expected module item, found '::'`; `spi_device_pkg.sv:425`)
* all three `A E=8 D=7`
* IEEE 1800-2017 §26.6: a package offers an imported name only when it exports it
* fix: parse it and add the exported imports to the package's offer by the origin its import arm records (one binding per key, §4.5.591)
* spi_host, spi_device
* PARKED to the B stage after row 46 (orchestrator, 2026-10-08): its build (`export` parsed in a package body; the exported constants, types and routines copied into the exporter) met three B-class roots — an exported function binds its free names in the exporter or the caller (held row 2's root), an exported constant is missing from the parser's per-package constant replay (`module_items.rs:833–842`), and exports route new traffic onto pre-existing silent-wrongs (c24, c26, p07, u01; p07c and u01c are wrong on PRE: §2 "Scoping") — so it lands on B's bindings
* mutation gaps to pin: M2 (an export between two wildcard imports), M4 (an exported constant with a non-zero-based declared range)

### `Q-VARBASEWR` — a variable-base `+:` write into a multi-dimensional packed element (`② F` · target: `G-OT19`)
* slot: after 29: the same lowering, `packed_lval.rs`
* slot: this row waits on 29's page half, which waits on Q-OVRXPLANE (R7.4) and the literal lane (§5.2 Q-LITLANE, R7.5), no longer on Q-PARAM2STATE (owner O2, 2026-11-15: 29.md:7); this line read, until 2026-11-17: "29's page half PARKED 2026-11-04 behind Q-PARAM2STATE, so this row waits on Q-PARAM2STATE through it"
* slot: T3 is not refilled, owner 2026-11-04
* a variable-base indexed part-select of the innermost packed dimension of a multi-dimensional packed element as a write target is E3009: `logic [1:0][31:0] w; int o = 1; … for (int i = 0; i < 4; i++) w[o][8*i +: 8] = 8'(i+1);` prints `nested lvalue select (v1: single-level)` on PRE 719e37d2 and `variable-base indexed part-select of the innermost packed dimension is not supported as a write target` on row 29's r3, verilator = sv2v → iverilog `R 0403020100000000`, iverilog refuses
* `tlul_adapter_sram.sv:447–448` (`wmask_int[woffset][8*i +: 8]` on `logic [WidthMult-1:0][TL_DW-1:0]`), hidden today behind that page's earlier errors
* r3's draft residue `leaf-varbase-indexed` held it outside this table
* fix: lower the base with the element's offset and clip it to the element's own bits: a base that runs past the dimension at run time changes only its in-range bits (IEEE 1800-2017 §11.5.1), the clipping of md-packed-partial-oob-write (cell blk_ipo_c)
* first: the base in range, past each end, x, and a signed base, on PRE, r3 and the oracles
* hmac, usbdev, spi_host, spi_device

### `35` — a replication inside an assignment pattern is refused at parse (`② S` · target: `G-OT5`)
* R06 — a replication inside an assignment pattern (`'{NumRegs{0}}`, a header array parameter's default) is E2002 (`expected '}' closing an assignment pattern, found '{'`)
* verilator and sv2v → iverilog `A o=010101` (iverilog syntax error)
* §3 ⑤ⓒ's sibling
* fix: the pattern parser takes `N{…}` (§10.9.1) and elaborate expands it by the folded count
* uart, gpio, i2c, rv_timer, aon_timer, spi_host, spi_device

### `37` — unpacked-array port actuals: sub-arrays, patterns, one-element arrays (`② S` · target: `G-OT5`)
* R17, R27 — unpacked-array port actuals: a sub-array (`mt[h]`) or an assignment pattern (`'{default: 0}`, `'{a, b}`) as the actual is E3009 / E3002 (`ports.rs:441`; verilator and sv2v → iverilog `A s0=3 s1=30`), and a one-element array (`logic [7:0] m [1]`, `[N]` with N=1) is wired as a scalar, so its whole-array uses refuse (`ports.rs:745` `child_len > 1`, `netdecl.rs:792`; `A s=4 s2=4`, `A s=4 s2=1`)
* one funnel (`wire_array_port`)
* rv_timer, edn, entropy_src
* rv_plic's `irq_id_o [NumTarget]` (`rv_plic.sv:19`, `a whole unpacked array cannot be the write target`) is the same one-element array

### `43` — a package struct member width given by a constant function call (`② F` · target: `G-OT5`)
* T, R01b — a package struct member width over a constant function call (`top_racl_pkg`, `prim_util_pkg::vbits`, `otbn_pkg`) is not evaluable at parse time (`typedefs.rs:761–778`, E2002 `struct member width must be a named integer type or a constant-literal range`; x.root.A-R01d: all three `A s=6 e=1 bits=4 L=3`)
* fix: the package struct's record keeps the width as an expression spelled in the package that DECLARES the function — `p::f(…)` for its own, the origin package for an imported one (`import q::*; … [w2(2)-1:0]` → `q::w2(2)`: rv.pkg_imp_fn E3009 today, all three `f/4`) — folded once by elaborate in that package (§4.5.589)
* x.root.A-R01c (`DBW = (DW >> 3)`) belongs to row 23
* if row 46 takes the scoped spelling, rows 43 and 46 are one slice
* first: explicit / wildcard / scoped import of the package type and a function imported through two packages, on PRE and the oracles
* row 66 landed (§4.5.631)
* uart, gpio, i2c, rv_timer, aon_timer, otbn, spi_host, spi_device

### `42` — a struct with header-parameter member widths, beyond whole-member reads (`② F` · target: `G-OT19`)
* slot: after 24 and 68 (re-read 2026-11-17: what this row needs from row 68 is the carrier for a header parameter, row 68's fix (a), which left row 68 for §5.2 Q-SYMMIX / Q-TPCARRIER, 68.md:23; row 68 lands (b) only)
* T, R21, R33 — a module-local packed struct whose member width names a header parameter is laid out per instance for a whole-member read only: a member sub-select, a write and `$bits(T)` are refused (`struct_sel.rs:94–98`, `:154–159`; `tlul_sram_byte`, `tlul_adapter_sram`, `kmac_msgfifo`, `prim_sram_arbiter`; all three `A o2=82 o5=85`, `A a=6 b=10`)
* fix: row 24's marked read, write and lvalue-conversion forms with the layout's symbolic offsets, and `$bits(T)` / cast / keyed pattern from row 66's record, folded and range-checked per instance (the layout's bounds carried by row 68's carrier, now §5.2 Q-SYMMIX / Q-TPCARRIER's: 68.md:23)
* cells: s3 × psl, psr, pwl, psw, pact, bits, pat
* x.root.A-R21, x.root.A-R33, x.near.psi_s3
* a union with a symbolic member stays loud (§3 TU)
* first: two instances with different W in one design, `defparam u.W` under a sub-select (rv.dp_sym is right for the whole member), on PRE and the oracles
* after rows 24 and 68 (the carrier: the slot line above)
* hmac, usbdev, kmac, otbn, spi_host, spi_device
* witness (2026-11-10, PARSE-1 premise E4): h_asc_sym, an ascending member over a header parameter, `typedef struct packed { logic [0: W - 1] a; logic b; } t_t;` with `s.a[0] = 1'b1;`: PRE 56c997be E2002 twice (`t.sv:2:27` the member width, `t.sv:6:8` the sub-select write), rc 1; iverilog = verilator `L s=10000 w=5`

### `38` — a member select after a two-level index into a packed struct array (`② S` · target: `G-OT19`)
* slot: after 24: the same member-read axis and its condition
* R23 — a member select after a two-level index of a packed array of structs (`a[i][k].c`, adc_ctrl `adc_ctrl_core.sv:106`) is E2002 (`expected ')', found '.'`)
* all three `A o=101`
* §3 ⑤ⓔ's sibling
* fix: `struct_sel.rs` takes the element chain to the struct element before the member
* adc_ctrl

### `70` — hierarchical element select of an md packed parameter reads the flat bit (`① F` · target: `G-OT19`)
* slot: one format / SchemaHash row at a time: never beside a resumed Q-WITHREAL, parked
* slot: Q-PARAM2STATE inside it if one re-pin (superseded 2026-11-05: Q-PARAM2STATE's record half lands with Q-DECLTYPE's S12, its value half after Q-SYMMIX)
* T, md parameter dims — a hierarchical element select of a multi-dimensional packed parameter reads the flat bit: `u.P[1]` of `localparam logic [1:0][3:0] P = 8'hA5` gives `p1=0 p0=1` where verilator gives `p1=a p0=5` (rv.mdp_hier; the md variable twin `u.V[1]` is right, `v1=a`; sv2v `0 1 0`, wrong on V too; iverilog `sorry: packed array parameters are not supported yet`), because the parser flattens an md parameter (`packed_md_params`) and rewrites only the selects it sees by name
* fix: `ParamDecl` gets its packed dims (an hdl-ast SchemaHash re-pin, no format_version bump; precedent `1e1788df` `NetVarDecl.integral_typedef`), so elaborate answers a hierarchical element select per element, as it does for the md variable, or refuses by name
* the parser's by-name rewrite of local selects stays byte-identical
* this row takes the module-scope composed parameter lane outright (`T [0:0] P`, `spi_device.sv:88 / 96`, `spi_host_window.sv:37`), and the alias registry (`composed_aliases`, `structs/member_array.rs`) is where a module-scope alias parameter arm reads
* until it lands a composed md parameter opens only inside a package (x.r04.mdparam)
* first: hierarchical element, part and bit selects of an md localparam, an overridden header parameter, a package parameter (`p::P[1]`) and one inside a generate scope, on PRE, verilator and hand-IEEE §7.4
* witness (2026-11-05, Q-DECLTYPE S12 premise judge round 3 n3 / n4): a package composed alias as the type of a module-scope `localparam` is refused: `package q; typedef struct packed { logic [1:0] a; } e_t;` `typedef e_t [3:0] v_t; endpackage` `$display("R d=%b bd=%0d", D, $bits(D));`
  * n3_comp_import `module top; import q::*;` `localparam v_t D = '1;`: PRE `t.sv:4:18: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' in parameter, found identifier 'D'` `t.sv:4:20: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ';', found '='` `t.sv:4:20: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected module item, found '='` (exit 1)
  * n4_comp_scoped `module top;` `localparam q::v_t D = '1;`: PRE `t.sv:4:15: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected '=' in parameter, found '::'` `t.sv:4:15: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected expression, found '::'` `t.sv:4:15: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ';', found '::'` `t.sv:4:15: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected module item, found '::'` (exit 1)
  * iverilog, sv2v → iverilog and verilator `R d=11111111 bd=8` on both
* note: the alias parameter arm reads only inside a package (`peek_alias_param`, `hdl-parser/src/structs/member_array.rs:436`, needs `in_package`): loud, pre-existing, no S12 producer
* source: local run log, n4_comp_scoped, local run log

### `Q-MDPARAMIDXSELF` — an md packed parameter element select reads a 32-bit-widened index (`①` · target: `G-OT19`)
* slot: in row 70
* a packed multi-dimensional PARAMETER element select reads the 32-bit-widened index: `localparam logic [15:0][3:0] VW = 64'hFEDC_BA98_7654_3210; localparam bit [2:0] C = 3'd7;` `VW[C + 3'd1]` = 8, `VW[C + 3'd2]` = 9 (constant and run-time read) where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12351–12353) gives 0 and 1 and vita's variable twin `rw[C + 3'd1]` reads 0
* the 2-element `VM[C + 3'd1]` on `[1:0][3:0]` is E3009 (IEEE `0110`)
* iverilog `sorry: packed array parameters are not supported yet.`
* sv2v → iverilog 8 / 9 (its variable twin 8: disqualified)
* after Q-MEMBSRC the member md element `P.m[C + 3'd1]` folds `0110` (IEEE; iverilog's variable twin `mm[C + 3'd1]` `0110`) while `VM[…]` stays E3009 until this row (the member leads, 7 cells, ruled 2026-10-27)
* PRE 9d60771d
* silent-wrong
* as a declaration range bound (`logic [VZ[C + 3'd1]:0] d`, IEEE n=1 = PRE) the element declines and PRE keeps the one-bit default
* the widened element is what a bound claim would read: `localparam logic [15:0][3:0] VW = 64'hFEDC_BA90_7654_3212;` `logic [(4'd1 / VW[C + 3'd1]):0] d;` IEEE 1 / 2 = 0, n=1 = verilator = PRE (the default), sv2v → iverilog x, where vita reads element 8 (`0`), a zero divisor (Q-DECLSELBOUND r2 lens m01; m03 m04 m08 o04 o05)

### `69` — assignment patterns into multi-dimensional packed arrays (`② F` · target: `G-OT19`)
* slot: after 70
* PATMD — an assignment pattern into a packed multi-dimensional array is E3009 (`an assignment pattern '{…} is supported only as the whole right-hand side of an unpacked array assignment`): a keyword md variable (x.k.pat `logic [1:0][3:0] v = '{4'h5, 4'hA}`: all three `5a`), struct elements on the variable lane that composes today (rv.pat_var: sv2v and verilator `v=03d`, iverilog syntax error), and, once row 70 opens the parameter lane, the OpenTitan site `localparam top_racl_pkg::racl_range_t [0:0] P = '{ '{base: …, limit: …, policy_sel: …, enable: …} }` (`spi_host_window.sv:37`, `spi_device.sv:88 / 96`; rv.pat_lp, R04-loud today: sv2v and verilator `P=03d b=e`)
* and the `'{…}` desugar decides struct members versus vector elements through name-keyed maps that answer for the last writer (x.cat.c571alias `w=42`, x.cat.c571formal `g=42`: all three `12`)
* fix: decide a pattern's kind and layout from the TARGET's own type record (row 66), and lower an md packed pattern to the concatenation of its elements in declaration order, a struct element through the existing struct-pattern build (`assign_pattern.rs` `build_struct_pattern_concat`), `'{default:}` and keyed forms per IEEE §10.9
* §3.b `md-param-pattern-residue` is its parameter-lane sibling
* first: positional / keyed / `default:` / nested forms on a variable, a localparam and a parameter, ascending and descending dims, and every `'{…}` consumer keyed on the name's packed slot (the former `struct_layouts`) / `var_struct` today (`assign_pattern.rs:210–218`, `:406–430`, `struct_arm.rs`) listed with the record field it reads instead, on PRE and the oracles
* a pattern onto a struct that holds `elem_t [N-1:0] m` is E2002 today (`refuse_holder_pattern`, row 41's residue) and reads the same record
* after row 70
* spi_host, spi_device

### `8` — 2-state enum declarations and returns are stored as 4-state (`①` · target: `G-OT9`)
* slot: before 44 and 76
* §2 "Size cast" — `typedef enum bit [7:0]` stores 4-state (the parser records `enum bit [N]` as `Logic`, `typedefs.rs:351`; d01rt `n=2`, d05rt `n=0`, both oracles `n=1`, `n=2`; ENG-1c r2 S12 E01 E02 q4g q4g4 q4g5, a continuous or procedural write), then the base-less enum return beside it (d07rt `n=0`, both oracles `n=2`)
* first: census every producer of an enum declaration's and return's recorded kind (`TypeInfo`, `ret_two_state`, struct member kinds) and every run-time reader
* unblocks §2 🆕 AE's `repeat` cut
* with §2 enum-method-width (§4.5.610's class: an enum method's result is the enum's width, `enums.rs` `enum_method_expr`; at 01cac4b3 `$bits(e.next)` is 32, iverilog = verilator 2), the same producer family — an enum's recorded kind and width

### `40` — a zero-count replication declines its whole constant concatenation (`② S` · target: `G-OT9` · state: `un-parked`)
* slot: un-parked 2026-11-02, Q-AESINK landed §4.5.633: the rule's twins are wrong on PRE through 🆕 AI / 🆕 AE, so this row's design review takes the 4-state clause and H6 below
* slot: plan local run log
* slot: tier F
* slot: before Q-XCORE
* R29 — a zero-count replication inside a larger constant concatenation (`{(7-idx){…}}` at idx=7, `lc_ctrl_pkg`'s `TEST_UNLOCKED(7)`) declines the whole concatenation (`package parameter TransTokenIdxMatrix value is not a foldable constant`)
* all three `A m=a5c l=bc3`
* `elaborate/src/const_wide.rs:607–610` under `fold_concat_parts` (:1177)
* IEEE 1800-2017 §11.4.12.1 allows it beside a positive-width part (alone it stays loud)
* the plan's R6 stand-down is void, the lane reads Q-AESINK's mark only as a whole-elaboration fact (the 4-state rule above: h3_call_z, h4_launder_z need the walk proof or the restart, UNVERIFIED (the restart is built for block-locals, `respell.rs`; for the x lanes it stays UNVERIFIED), in this row's design review, never `if mark` at a step; H6: gen_widf_z gen_retf_z unit_widf_z: PRE E3009, twin wrong, no never-assigned variable in either run, so no mark: a lane opened over them answers the twin's wrong value: this row's design review decides, wait for Q-RTNBODYSCOPE or hold its own guard (UNVERIFIED); the mark's reach on this row is unmeasured: no open lane holds a call operand (Q-AESINK review r1: the stand-in routes literals only, the L family stays E3009))
* aon_timer, entropy_src, csrng, aes, kmac, otbn

### `Q-UNSZXPAD` — an unsized x / z literal is zero-extended past 32 bits (`①` · target: `G-OT9`)
* slot: after 48
* slot: before Q-MEMBSRC
* an unsized based literal led by `x` or `z` is read at 32 bits and zero-extended where IEEE 1800-2017 §5.7.1 (ieee1800-2017.txt:3006–3008) extends its x / z to the size of the expression that contains it: `v = 'bx;` into `logic [127:0]` prints `000000000000000000000000xxxxxxxx` where iverilog and sv2v → iverilog print all `x` (verilator, 2-state, `0`)
* `localparam logic [127:0] V = 'bx;` the same (verilator and iverilog all `x`)
* inside an operand (`v = 'bx \| 128'h0;`) and through a size cast (`{64'('bx), 64'('hz)}`: `00000000xxxxxxxx00000000zzzzzzzz`, both oracles `x…x z…z`) likewise
* in a constant fold the padded value is a KNOWN value an operator routes on: `logic [(('hx0 === 64'hxxxxxxxx_xxxxxxx0) ? 4'd1: 4'bx):0] d;` PRE n=1, iverilog 13.0 = sv2v → iverilog = verilator 5.052 n=2 (Q-DECLSELBOUND plan 3 u01; u02 u05 u06 u08 u10)
* `elaborate/src/literal.rs` `parse_int_literal` (an unsized literal is 32 bits) and the context extension, which zero-fills an unsigned operand (`const_wide.rs` `fold_region`, the lowering, every run-time lane)
* a packed-struct container it pads feeds Q-MEMBSRC (`localparam hw_t P = 'bx;` over 128 bits: under Q-MEMBSRC's PLAN3 F `P.a[~N]` reads 0 and `[P.a[~N] + 1:0]` is n=2 where IEEE has x and an illegal bound; PRE E3009; local run log)
* moved from PROBE_CATALOG (§4.5.569 review, CLASS) into Q-DECLSELBOUND's fix path
* PRE 9d60771d
* silent-wrong, pre-existing
* source: Q-DECLSELBOUND plan 3 T2
* note (2026-11-19, D-RETIRE of Q-LOSSYSPELL.md): this row retires §5.2 Q-LOSSYSPELL's `unsized_xz` bit (an unsized based literal with an x / z digit that is not a fill)
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)

### `49` — enum labels the 64-bit label fold cannot hold (`② F` · target: `G-OT9`)
* slot: after 48 and Q-UNSZXPAD
* V, R25, R28, X01 — enum labels the i64 label fold cannot hold are E3009 (`enum label … value is not a foldable constant`): an unbased unsized `'z` label (`csrng_pkg` `CMD_STS_UNDRIVEN`: verilator and sv2v → iverilog `A s=001 undr=zzz`, iverilog `undr=00z`, an oracle defect), labels wider than 64 bits (55 `lc_ctrl_state_pkg` labels: all three `A s=b79f1234b79f1234b79f`), and a `'1` label sized at 32 bits instead of its 3-bit base (X01, overlay text only: verilator and sv2v → iverilog `A s=111`)
* `package.rs:928–938`, `const_fn.rs:1255`, `instance.rs:131`
* Q-XFALLBACK's EL cells (§4.5.632: the label route reads the unlimited walk first, so its x refusal waits for a width-aware-first route): `enum {A = (16'd1 % ('1 + 1'b1)) + 1}` `el=2` (iverilog and verilator refuse; lens b5_enum, the `enum int` twin, sv2v x) and the cast2, d1, disc, mul0, neg, nm, nm2, pw, tk and w8 shapes
* fix per row 48 (expected: labels take the parameters' 4-state wide lane at the base's width and sign)
* aon_timer, edn, entropy_src, csrng, aes, kmac, otbn

### `50` — a string-valued header parameter is not read by a generate condition (`② F` · target: `G-OT9`)
* slot: after 48 and Q-STRWIDTH
* V, R30 — an untyped header parameter holding a string (`parameter LfsrType = "GAL_XOR"`, `prim_lfsr`) is not read by the generate-condition reader, even through `64'(LfsrType) == 64'("GAL_XOR")` (E3010 `generate-if condition is not a constant: … it does not read LfsrType`)
* all three `A a=1 b=2`
* `cond_names.rs:120–129` `param_site` files an untyped parameter as `Other`
* §3.b `string-literal-condition-residue`'s corpus witness
* fix: the string kind from row 48 at the position §4.5.568 kept (top level, declared once, every override channel)
* the refusal is `param_site` alone — the generate-if route already asks the wide domain second and the string reader third (`const_real.rs:44–60`), so no route row (Q-CHAINROUTE) is its prerequisite (row 48 review r3, R3-F8)
* entropy_src, aes

### `75` — DH: the deferred hierarchical reference funnel (`① F` · target: `G-OT19`)
* DH, the deferred hierarchical funnel — a hierarchical reference that elaboration resolves later is lowered to a placeholder that records nothing of what it stands for, and a decision taken on it before resolution is not re-checked: row 17's `$bits(inst.name)` placeholder, row 28's hierarchical target that bypassed the guards, ENG-2's resolve-time pack / unpack that dropped a mark (three blocking classes, local run log)
* 7 queue rows read it without owning it (Q-HIERFORCE, Q-HIERE3001, Q-HIERCOMPOUND, Q-FORKARM-HIDDEN, Q-FRAMESTAR, Q-CLKSHADOW, Q-HIERSTR)
* also reads the sign: a name resolved later has none while the reader is lowered. A `case` with such a name is read as before, also beside an operand known to be unsigned (the name can be a real or a string, IEEE 1800-2017 11.8.1): with `ch u1();` holding `logic [7:0] hu = 8'h97`, `logic signed [7:0] hs = 8'h97` and `os = 3`, in a generate block `case (u1.hs) -105: r = 1; 8'h97: r = 2; default: r = 9;`, `case (q.sum()) -105: r = 1; u1.hu: ..`, `case (v + 0) -105: r = 1; u1.hu: ..` (`byte q[$] = '{8'h97}`, `logic signed [7:0] v = -105`) print 1 where Verilator 5.054 prints 2, `case (v) -105: r = 1; u1.hs: ..` prints 2 where it prints 1, and `case (v) u1.os: r = 1; -105: r = 2; default: r = 9;` (also over `q[0]`) prints 9 where it prints 2; `16'(u1.s)` of `logic signed [7:0] s = -5` in a generate block prints `xxfb`, Icarus Verilog 13.0 and Verilator `fffb`
* a label resolved later also gives a selector of known type no width and no sign: with `ch u1();` holding `longint x = -1` and `logic [63:0] ux = 152`, and `byte b = -105; byte q[$] = '{-105}; int i = 1; logic [7:0] ub = 8'h97;`, in a generate block `case (~8'h97 + b) u1.x:`, `case (~ub + b) u1.x:`, `case (~ub + q[0]) u1.x:`, `case (i + b) u1.ux:` and `case (i + q[0]) u1.ux:` take the default where Verilator 5.054 takes the item. A case with a name resolved later and a cast over a built-in method, an element or a function that has a type now is read as before while the cast is not, and a line that was right there by chance can be wrong: with `byte bq[$] = '{5, -100}` and `longint x = 315` in `ch`, `case (8'(bq[$] + 8) + u1.hs) u1.x: ..; 40'h123456789a: ..` takes the default where Verilator takes `u1.x`, and with `byte q[$] = '{-105}` and a signed `s8` in `ch`, `case (longint'(q.sum())) 8'sh97: ..; u1.s8: ..` misses its first item (over an `int` or a `byte` variable in place of the sum such lines are wrong without this). With `int am[int]; am[1] = 2;`, `case (am.exists(1) + q[0]) u1.ux:` took the item while `exists` was one unsigned bit, and takes the default now; so does `case (am.exists(1) + b - 1) u1.s8:` over a `byte b = -105`. So do, with `logic signed [7:0] hs = -105; logic [7:0] hu = 8'h97; logic signed [7:0] zero = 0; longint x = 152;` in `ch`: `case (u1.hs + am.exists(1)) u1.hu: .. u1.x:` (compared signed now) and `case (8'(s.compare("b") + u1.zero) + am.exists(1)) 0:` with `string s = "a"` (the cast over the late name is read unsigned, as `r = 8'(..)` already was, and the sum no longer wraps at eight bits). With `logic [39:0] lu` and a signed `ls`, `case ((12'sh800 ^ am.exists(1)) ^ (u1.h0 - t)) ls: .. lu:` takes `ls` where Verilator takes the default
* first: census every placeholder producer (`hier_defer/`, the `resolve_deferred_*` passes) and every reader that decides on a placeholder before resolution — value, width, kind, driver, mark
* fix: a placeholder records at creation what it stands for (shape, kind, mark, the reads it implies) and every decision taken on it is verified at resolution, refusing where the record and the resolved object disagree
* the §2 `$bits(u.X)` placeholder line and the late-width cast line join only if the census shows the same producer
* re-derived after it (METHOD): its 7 rows

### `41` — packed dimensions on a typedef'd type: the residue after the page half (`② F` · target: `G-OT9`)
* slot: after 68
* T, R04 (with R12, R18, R20) — the residue of packed dimensions on a typedef'd type.
* The page half landed (§4.5.634, C7 · L2; `hdl-parser/src/structs/member_array.rs`, one lowering onto the flat twin): inside a package, `elem_t [N-1:0] m` as a member of a named packed struct, a typedef alias of it, a parameter, an ANSI port of that alias, a function return and an `input` formal compose, and the pages' selects run — `hw2reg.in_sent[i].de = …` `usbdev.sv:474`, `hw2reg.digest[i].d` `hmac.sv:269`, `hw2reg.ip[s].de` `rv_plic.sv:315`, `.q (reg2hw.m[0].f.q)` in the `*_reg_top.sv` of eight pages
* DECLS and SITES are done, and every page's next stop belongs to another row.
* The element is the form the pages declare and no other (census local run logs §5): an element named bare in its own package or as `pkg::name`: a packed struct with no sign keyword whose members are `logic` or `logic [N:0]` (one descending dimension, LSB 0, or none), the bare name of a `typedef logic [D:0]` of the same package (D a decimal literal), or, one level down, a `struct packed` with no sign keyword of such `logic` members, anonymous or named bare in the same package
* each declared at the top of the package (no subroutine-body typedef), no name escaped
* a return or `input` formal base is such a `typedef logic [D:0]` or such an element.
* The parser records where each such declaration was written (`decl_sites`), and reads every element, leaf and base through the declaration its typedef slot names, so a typedef of another kind that leaves a struct's packed slot behind refuses.
* An element index is a decimal literal in range, or `V`, `L*V`, `L*V+L`, `L-V`, `V+L` with L a decimal literal and V an `int` or `int unsigned` `for` variable in `always_comb` or a genvar in a continuous assign
* a run-time element write is a plain blocking assign in `always_comb`, an `output` actual of a task or function or an `inout` actual of a task called there, or a plain continuous assign (one of a list included).
* Open, every item an E2002 that names the form (the REFUSE_ texts of `member_array.rs`) except a pattern the parser does not see as a whole right-hand side (a function argument or return, a cast, a comparison, a port actual, a keyed pattern there), which is E3009 with the keyword member's text, and real code will spell some of them: a literal index out of range
* an element holding an enum (of a 2-state base it would read x where IEEE 1800 §7.2.1 converts to 2-state, local run log, verilator `00`), a signed struct at any depth (it would read unsigned, c01_sgnest: sv2v and verilator `x=-8`), a `reg`, an ascending, non-zero-LSB or two-dimension member, or a struct two levels down
* a whole-element write of an element wider than one bit (PRE's keyword-member text, local run log iverilog, sv2v and verilator write it)
* a module or `$unit` holder or alias, which waits for the bases row 68 stabilises (rv.unit_r04alias `a=ff b=8`, rv.unit_memdims `b=9 m=ff`, rv.unit_retdims `ff/8`: iverilog and verilator; a `$unit` alias under a module's own W)
* a union member, a signed or 2-state element, a vector or enum base, two dimensions, a non-zero LSB (`lc_ctrl_pkg`'s `token_idx_e [N-1:0][N-1:0]`)
* an element, leaf or nested struct reached through an import, a chained alias or `$unit` (the page cut, right values on r1c, local run log f_imp f_unit and plan2 l.p2), a sign keyword written on any of them, an escaped name, a subroutine-body typedef, a vector bound that is not a decimal literal (`[W-1:0]`, `[2'd1:0]`, `[2-1:0]`, `[(2**N)-1:0]`)

### `45` — a package parameter whose value calls a function is refused (`① F` · target: `G-OT9`)
* slot: after 39
* symptom: B, R26 with row 2 — a package parameter whose value calls a function is E3009 (`package parameter DecLcStateWidth value is not a foldable constant`): an imported one (`import u::vbits; parameter W = vbits(21);` all three `A W=5 R=6`; the scoped `u::vbits(21)` folds) and one of the package's own (§3.b `pkg-param-own-fn`: pk_simple `P=2`)
* cause: `elaborate/src/package.rs:826–869` → `const_fn.rs:1185` `const_fn_def`
* fix: row 2's (the origin recorded at `elaborate_package`'s import arm keys the package fold's call lookup, §4.5.589's window, the interpreter's package tag and the default lane) plus the own-routine lookup
* note: one slice with row 2
* scope: aon_timer, entropy_src, csrng, aes, kmac, otbn

### `44` — a `parameter type` overridden with an enum type is refused (`② F` · target: `G-OT9`)
* slot: after 8
* symptom: T, R14 — a `parameter type` overridden with an enum type is E2002 (`an integral type as the type parameter override (a struct, enum, real, string or class type is unsupported in v1)`; every `PRIM_FLOP_SPARSE_FSM`, `.StateEnumT(state_e)`)
* oracles: verilator `A q=Run 10` / `A q=Done 11`
* cause: `hdl-parser/src/type_params.rs:549–559 / 901–908`
* note: §3 ⑤'s HELD struct / enum value row opens for the enum value
* fix: the override's record routes width (`T$w`), sign and state (`T$s` bits 0–1) as an integral override does, plus an identity axis (`T$s` bit 2) that the existing time-0 shape guard refuses wherever the module makes an identity use of `T` — a member select, a keyed pattern, an enum method or `.name`, and `$cast` into a `T`-typed destination (rv.r14_cast: verilator `ok=0 q=11 / ok=1 q=10` under the enum override, `ok=1` twice under the vector default, rv.r14_cast_dflt = vita)
* fix: the F4004 text names `T` and the identity use (`$cast`, an enum method, `.name`, a member select, a keyed pattern), never `T$s`
* note: the runtime guard is the refusal (rv.g44_t0parent prints `f=15` before F4004 at time 0, exit 1: accepted), an elaboration-time refusal is optional hardening
* note: identity uses against a vector default are already refused (rv.r14_dflt_member / methods / name; every oracle refuses too)
* note: an `enum bit` override stays loud until row 8
* scope: OpenTitan's census configuration (`-DSYNTHESIS`) makes no identity use (`prim_sparse_fsm_flop`: two ports and `StateEnumT'(state_raw)`)
* pins: row 6's PT5c and dF3 must not move
* fix: first: every parser site that must mark an identity use, counted, each with a cell
* note: row 66 landed (§4.5.631)
* scope: edn, csrng, entropy_src, kmac, aes, otbn

### `53` — OpenTitan corpus row: the aon_timer and edn pages under census testbenches (`— C` · target: `G-OT9`)
* slot: after its pages' rows
* scope: corpus rows OpenTitan aon_timer and edn (census testbenches) as their pages run after rows 40, 44, 45, 49 and 50 with row 47's (rows 51 and 52 are EL2's: local run log Q4)
* oracles: verilator ≥64 seeds as row 47
* note: testbenches for the other five V pages

### `51` — selects of a parameter wider than 64 bits: correct support in place of refusal (`② F` · target: `G-EL2`)
* scope: V, V1 correct support — since §4.5.601 the >64-bit select shapes are loud
* fix: first: the local alternative (a select of a >64-bit parameter declared in the module being lowered gets its self width and value from that declaration, opted in per consumer — bound, width, count — in the module's own text, every other lane keeping §4.5.601's refusal), go/no-go on §4.5.560's reverted lanes (package and `$unit` routine text, interpreter callees, generate call sites, typedef ranges at use) and every EL2 `pt.X` site by lane
* note: no-go: after B gives that lane its declaring-scope binding
* a module dimension over a select of such a parameter folds wrong, no refusal: `parameter logic [69:0] W70 = 70'h3F_FFFF_FFFF_FFFF_FFFF; int a [((~W70[61:60]) != 2'h0) ? 1: 2];` (p7, g3; local run log) PRE `R 1`, oracles `R 2`, the packed g5 PRE `R 2`, oracles `R 3`, the parameter fold g1, g2 right
* PRE 79814020 and main's e0888973 alike
* scope: EL2

### `73` — assertion control: gate the whole assertion branch on the runtime enable (`① F` · target: `G-EH1D` · state: `parked`)
* slot: parked: after ENG-3
* assertion-control redesign — gate the whole assertion branch on the runtime enable: simple immediate, deferred and final assertions, the condition and both arms, system-read tasks in an action (`$sscanf`, `$value$plusargs`, `$random(seed)`), and every compilation unit independently (a work-library unit compiled without a control call)
* note: a representation change
* scope: closes the procedural twins (§2 "Delays / events": row 19's r19 F1 t2h, R2-2 G1, R2-3 E25/E29, R2-4) and lifts §4.5.606's refusal of assertion control over a module-item deferred assertion
* PARKED at slice A round 6 (owner, 2026-10-17): vita activates processes IEEE 1800-2017 §9.2.2.2.1 does not — an `always_comb` woken by a task's contents, by an assertion action block's reads or by a write outside the constant select it reads — so `$assertoff` and deferred reports run at the wrong time under the round-6 refusals (T1, T1k, T1i, T3, V03, V29, V30, V31, Q7t; Q2t a real element's holder)
* re-entry: resumes on the round-6 patch after ENG-3 lands (ENG-1b and ENG-2 landed: §4.5.622, §4.5.627), when its module-item and `always_comb` refusals may widen back toward round 5's

### `52` — a package typedef member width over a member of a >64-bit struct parameter (`② F` · target: `G-EL2`)
* slot: after 43 and 51
* symptom: T+V, V3 — a package typedef member width over a member of a >64-bit struct-typed parameter (`[pt.W-1:0]`, EL2 `el2_lockstep_pkg.sv:47`, a 2294-bit `pt`; x.v3: sv2v and verilator `bits=8 a=29`, iverilog syntax error) is E2002
* pins: a plain `parameter int W` works
* note: §2 "Ranges / bounds / selects" `A parameter select as a struct member … width`
* fix: row 43's package-scoped expression bound, read through row 51's >64-bit select
* note: after rows 43 and 51
* scope: EL2 (both configurations)

### `Q-PATNOREC` — a keyed assignment pattern with no target record is refused at two page lines (`②` · target: `G-OT19`)
* slot: page row
* slot: TW1 at row 41's landing, §4.5.634: as C rows the four page rows would put OT-12 at 19 against 16 at the last check, +3 where TW1 stops at +2, so the C slot is a fresh opus-plan's
* slot: `any` until then
* a keyed assignment pattern with no target record is E3009 at two page lines, one funnel: the 4 at `hmac.sv:699:13` are `hmac_core.sv:197 / 199 / 201 / 203`, `'{data:.., mask: '1}` in ternary arms onto `sha_fifo32_t`, whose member has a named bound (`logic [WordByte32-1:0] mask`) so `pattern_members` is None
* symptom: `adc_ctrl_core.sv:57` `assign aon_filter_ctl[0][k] = '{min_v:..,..}`, 16 at `adc_ctrl.sv:85:17`, a keyed pattern onto a struct element of a packed array (w_elem1 `f_t [3:0] g; assign g[k] = '{..}`, w_mdelem md: E3009, sv2v and verilator `A g=39ce7`, `A g=c631839ce7`)
* hmac, adc_ctrl.
* The text the funnel prints, `a keyed assignment pattern... is supported for a packed-struct target`, is printed on a packed-struct target (row 41's holder and its keyword twin alike, local run log PRE = POST)

### `Q-PKGUNIQ` — a package call reaching a `unique` violation is refused, on four OpenTitan pages (`②` · target: `G-OT19`)
* slot: page row
* slot: TW1 at row 41's landing, §4.5.634: as C rows the four page rows would put OT-12 at 19 against 16 at the last check, +3 where TW1 stops at +2, so the C slot is a fresh opus-plan's
* slot: `any` until then
* scope: §3.b unique-pkg-closure, with a page line: `hmac_reg_top.sv:118` (`tlul_pkg::get_bad_cmd_intg`, `get_bad_data_intg` → `get_cmd_intg`, `get_data_intg`, `tlul_pkg.sv:196–207`, `tlul_socket_1n.sv:148`)
* scope: hmac, usbdev, spi_host, spi_device

### `Q-NETCAP` — the v1 net and variable count cap stops two OpenTitan pages (`②` · target: `G-OT9`)
* slot: page row
* slot: TW1 at row 41's landing, §4.5.634: as C rows the four page rows would put OT-12 at 19 against 16 at the last check, +3 where TW1 stops at +2, so the C slot is a fresh opus-plan's
* slot: `any` until then
* symptom: `total net/variable count exceeds the v1 cap (131072)` (`limits.rs` MAX_TOTAL_NETS) at `prim_subreg.sv:48`: rv_plic `u_reg.u_ip_2_p_64`, spi_device
* note: severity not measured, the cap truncates the stop list

## K1 — Records with no active chain reader (5)

### `Q-SIDETABLES` — one engine side-table record, below sim-engine (`— F`)
* slot: right after the first batch's boundary verify (batch-boundary order: Q-MEMBSRC's carrier, 46, 24, 31, with Q-DECLTYPE's S12, Q-SYMMIX and Q-PARAM2STATE's value half landed before it) (owner, 2026-11-05)
* slot: beside Q-NETSHAPE, which goes first is the owner's call
* slot: no row waits on it, and it spans elaborate, cli and sim-engine, so it runs at a batch boundary, with no row under way
* slot: a `.velab` `format_version` bump, so it runs alone
* slot: no waiter; alone at a batch boundary after the OpenTitan batch (R9), never together with BIND-1 (`elaborate/src/lib.rs`'s `Elaborator` fields); Q-NETSHAPE or Q-SIDETABLES first stays the owner's call (owner, 2026-11-09, the record-first order)
* symptom: the engine side tables are declared 3–5 times and carried by hand: `elaborate/src/tables.rs:501`, `sim-engine/src/lib.rs:231`, `cli/src/lib.rs:433`, `sim-engine/src/state/mod.rs:247`, `elaborate/src/lib.rs:277`
* evidence: `..opts.sim_opts` at `cli/src/frontend.rs:810` and `cli/src/staged.rs:758`
* evidence: 8 silent staged-drop format bumps (`vita-artifact/src/header.rs:15`), 02a9c3e0, cfe87bad
* evidence: parallel Vecs keyed by one FuncId / ProcId / class_id: 7986884a (one producer pushed 3 of 4 FuncId tables, so counts swapped or vanished), `elaborate/src/tables.rs:501-720` (16 parallel docs)
* fix: ONE `SideTables` struct (serde, Default) in a crate below sim-engine (a sim-ir module that derives no SchemaHash, or a new small crate)
* fix: the Elaborator owns a `SideTables` being filled (its 41 mirror fields go)
* fix: `SimOpts = { tables: SideTables, knobs }` with no `..` spread
* fix: `SimState` borrows `&SideTables` instead of ~28 clones
* fix: `.velab` carries it as ONE serde trailer (field order = struct order, one place)
* fix: sim-engine then needs sim-ir only (it drops the elaborate dependency, ratchet e. → 0)
* fix: one record per id — `ProcMeta {multiplier, prec_mult, scope, inst_scope, ident}`, `FuncMeta` + `{name, decl_loc}`, `ClassMeta {layout, field_inits, rand, constraints, dist, randc, vtable}` — each minted by one push (generalise `push_func`, `elaborate/src/frames_reserve.rs:31`)

### `74-S` — the expression-type rule in one home beside sim-ir's self width (`— F`)
* slot: row 74's structure half (owner decision O1, 2026-11-09: row 74 split), after Q-NETSHAPE, whose net leaves it reads, without waiting for row 74's string and delay sinks
* scope: structure only: every output equals PRE (values, diagnostics, exit code, `.vu` and `.velab` bytes, termination, cost), PRE's differences kept as named lanes (owner, 2026-11-09)
* scope: TYPE, the expression type: its kind (string, real or integral), its self-determined width (IEEE 1800-2017 §11.6.1 Table 11-21) and its signedness (§11.8.1), over the leaves' declared types, with no value but a replication count or a value-sized range (read from VAL)
* evidence: members `const_self_width` (27; `SysCall => 32` for every call), `size_ctx_self_width`, `ast_expr_self_width`, `bits_of_selfdet` / `bits_of_view`, `wide_selfdet_width`, `hier_part_select_width`, `const_select_self_width`, `rhs_decl_width`, `binop_result_is_context_determined` (5)
* evidence: and `ctx_signed_impl`, `const_expr_signed`, `expr_is_string_ast`, `ir_expr_is_string`, `rhs_has_real_domain`, `has_opaque_leaf`: 156 sites in 30 files, with sim-ir's `self_width_of` and `ir_bits_of` (34) after lowering
* evidence: Table 11-21 is spelled in `const_self_width`, `size_ctx_self_width`, `fold_region` and sim-ir `self_width_of`; `VITA_SCW_CHECK` (`expr_size_ctx.rs:1105`) polices an AST walk against the lowering
* fix: Table 11-21, the sign and the kind rules once beside `sim-ir` `self_width_of` (`selfwidth.rs`), each AST walker's PRE answer a named lane (`const_self_width`'s `SysCall => 32`, `size_ctx_self_width`'s arms, the `bits_of_*` passes)
* fix: with it Q-VALRULES (a), the three `lval_chunk_width` spellings as one fn with PRE's three answers; Q-VALRULES (c) is its design
* note: one home is right for the rule, separate from VAL: a width or a kind is asked with no value, also on IR; its census is row 74's "first" line, and it may be two rows (width and sign; kind) (U3)
* note: row 74 keeps its value half behind its sinks (Q-DLYCAT → Q-CAPLIFE + Q-ALWINTRA → Q-ALWBUDGET; Q-STRREPEVAL, Q-HANDLERET, Q-STRCATSEL), and row 48's held V′ rows re-derive after 74
* note: why the split: 74 is the kind and self-width classifiers, not the constant evaluator, and its wait protects outputs that a move with every output unchanged does not touch
* note: file-overlap exclusion: VAL × TYPE 20 shared files, TYPE × BIND 13, TYPE × SYS 9, Q-NETSHAPE × TYPE 11
* note: the home rows' trip wires and their honest cost are written once, in §5.2 SYS-1
* note: from SYS-1 (§4.5.638, H2): TYPE-1's name columns go in `hdl-ast/src/sysfn.rs` (keeps the argument's width {`$signed` `$unsigned`}, signing, returns a string) and `real_result` moves beside `sim-ir` `realness.rs`; SYS-1 left these walkers' name tests to this row
* source: local run log G1 TYPE, G2 TYPE-1, G5, G7 O1

### `Q-VALRULES` — the value rows R6.1–R6.4: the typed bound, x evidence and the two lane tracks (`— F`)
* slot: fix (d) ran first, as a code row at C0 · L1 (owner, 2026-11-06), and its slice A landed (§4.5.636), so Q-SYMMIX's re-entry takes C0 · L1, then S1v, then batch 1
* slot: just before row 74 (owner, 2026-11-05)
* slot: 74 (the expression-type funnel) takes its design
* slot: (b) becomes VAL-1, VAL-2 and VAL-3 (R3.1–R3.3 · L1, after SYS-1 and PARSE-1) and no longer waits on row 74 (owner, 2026-11-09, local run log), so "just before row 74" above holds for (a) and (c) only
* slot: (a) and (c) stand as written: (a) joins 74-S, row 74's structure half after Q-NETSHAPE, and (c) is 74-S's design (owner decision O1, 2026-11-09)
* scope: measure only, no code: a census of the value / width rules spelled several times, and a design
* note: fix (d) alone is a code row (owner, 2026-11-06)
* the census and the design (a)–(c) stay measure only
* evidence: 11,337 lines of constant evaluation in 13 `const_*` files
* evidence: `env_fold` "can land on a value the binder does not bind" (`elaborate/src/expr_size_hier.rs`)
* evidence: AST width walks against the lowering, policed by `VITA_SCW_CHECK` (`elaborate/src/expr_size_ctx.rs:1104`)
* evidence: the `LvalChunk` width three times (`elaborate/src/edge_gate.rs:1245` None against the whole-net fallback of `sim-engine/src/native/write.rs:393` and `sim-engine/src/state/init_diag.rs:1014`; the v36 history)
* evidence: 47 "N spellings" commits, 63da7bb8 the fifth walker-models-the-lowering
* fix: (a) `sim_ir::selfwidth::lval_chunk_width(ctx, chunk) -> Option<u32>` next to the canonical self-width rule, three callers, the undecided case loud
* fix: (b) one constant evaluator returning a typed value {bits, width, signed, domain} behind one entry, i64 only as a fast path checked equal on its domain
* fix: (c) width questions about an expression answered from its lowering (lower, then selfwidth), not by an AST walk that models it

### `Q-MDCONSTOFF` — the multi-driver check skips selects with a constant offset (`①`)
* slot: after Q-IDXVALUE, by code
* slot: `packed.rs`: file-overlap check at start
* a continuous-assignment select whose CONSTANT offset the multi-driver check (`check_whole_net_multidriver`, `elaborate/src/netdecl.rs`) does not read is skipped as dynamic, so an overlap through it runs unresolved: the check reads a constant offset through the store's own fold (`sim_ir::const_chunk_written_bits` → `sim_ir::selfwidth::offset_value`: numeric and string literals, `+`, `-`, `$clog2` of one constant), the rest is skipped.
* Measured (vita silent where iverilog = sv2v print x at the shared bit, unless noted): a multiply, K13 `for (genvar i = 0; i < 2; i++) assign y[2*i+1 -: 2] = a[2*i +: 2];` + `assign y[1] = b;` vita `S t=1 y=1101`, iverilog = sv2v `11x1`
* p01 `y[2*i+3 -: 2]` + `y[2]` vita `S t=1 y=1000zz \| S t=2 y=0111zz`, iverilog = sv2v `100xzz \| 011xzz`
* p09 `y[3*1 -: 2]` + `y[2]` vita `S t=1 y=zz10zz \| S t=2 y=zz11zz`, iverilog = sv2v `zz1xzz \| zz1xzz`
* a unary minus, K07 `wire [0:3] y; assign y[-1 +: 2] = a; assign y[0] = b;` vita `S t=1 y=0zzz`, iverilog = sv2v `xzzz`
* m06 `wire [-3:2] y; y[-1 +: 2]` + `y[0]` vita `S t=1 y=zz10zz`, iverilog = sv2v `zz1xzz`
* n26 `wire [5:0] y; y[-1 +: 3]` + `y[0]` and m03 `wire [3:-2] y; y[-1 -: 3]` + `y[-2]` vita `S t=1 y=zzzz10` (iverilog and sv2v: `sorry: part selects straddling the start of signal`; IEEE 1800-2017 §11.5.1 by hand the shared bit is 1 vs 0, x)
* e16 `wire [1:-2] y; y[-1 +: 2]` + `y[0]`
* a shift, q09 `y[1 << 2 +: 2]`
* a conditional (q01), a constant function call (q02), `$rtoi` (q07), a concatenation (q03; g05, whose indexed twin is E3001)
* a cast, k01 `$unsigned(4'sb1111)`, k02 `$signed(4'd..)`, k03, k04 k05 (sums with them), c01 `y[4'(3) +: 2]` and c03 `y[signed'(4'd3) +: 2]` beside `y[3]` (vita `zzz10zzz` on every build, iverilog = sv2v x at bit 3)
* a `$clog2` the arm declines: c64 `$clog2(65'h1_0000_0000_0000_0000)`, cN `$clog2($clog2(256))`, cStr `$clog2("\005")`, and a signed argument (the arm declines a negative signed one; IEEE 1800-2017 §20.8.1 treats the argument as unsigned, and vita's store does): c_negarg `y[$clog2(4'sb1000) +: 2]` beside `y[3]` (no E3001; alone vita `S y=zzz11zzz`, 8 -> 3, iverilog = sv2v `zzzzzzzz`, disqualified by §20.8.1, verilator `00011000`), k_clog_negarg_vs4 `y[$clog2(4'sb1111) +: 2]` beside `y[4]` (vita `S t=1 y=zz11zzzz \| S t=2 y=zz00zzzz`, 15 -> 4, the overlap at bit 4 missed; iverilog = sv2v `zzz0zzzz \| zzz1zzzz`, no write, disqualified; verilator `00100000 \| 00010000`)
* a narrow signed sum on a `[N:0]` net, lowered as a sign-extending concatenation (a11, `2'sd1 + 4'sd1`)
* and the `$signed(..)`-sealed normalization on a net whose low bound is not 0 or that ascends, which also skips the string-literal and `$clog2` leaves there: u04 `localparam integer B = 3; wire [0:5] y; assign y[3 +: 2] = a; assign y[B+1] = b;` vita `S t=1 y=zzz10z \| S t=2 y=zzz11z`, iverilog = sv2v `zzz1xz \| zzz1xz`, b03 b06 a13 i19 K11, sums on `[10:3]` / `[0:7]` (a01 a02), `65'sh..5` on `[10:3]` (a04), `$clog2(8)` on `[0:7]` (a05), a string literal on `[10:3]` / `[0:7]` / `[3:-4]` (sNZ sASC sNEG, s07 s08), g03's twin (`y[P:P+1]` on an ascending net is skipped while `y[P +: 2]` is E3001)

### `Q-MDRVWHO` — the write record carries its writer's scope (`—` · state: `held`)
* purpose: the write view records, for each write, the scope that wrote it, so an E3001 text can name what Q-MDRVMIX's reduced text loses: the writer's instance, the routine's name and where it is declared, and the call position of an inlined statement; no IEEE clause of its own (the text of §6.5 and §9.2.2.2's error)
* why: no goal; off the chain unless a design of the set needs it (an E3001 on a set design whose reduced text cannot say which instance or routine wrote the bits)
* needs: Q-MDRVMIX
* readers: Q-MDRVMIX (its text)
* state: WAITS Q-MDRVMIX (2026-11-17)
* record: as filed below; superseded order lines are kept for the record
* slot: filed 2026-11-17 at Q-MDRVMIX's park, held until Q-MDRVMIX lands
* the words lost (PLAN3.txt section 6): the instance that wrote (a port of an instance array or a generate loop driving one outer variable reads apart only by scope); the routine's name and its declaration position (a frame body becomes "a subroutine body (in the statement at..)", whose position lies inside the routine, losing its name and which instance's copy); the process block's position (replaced by the statement's); the call site of an inlined task's statement; a declaration initializer keeps no position
* the shape (PLAN3.txt): a scope fact written at Q-WEXTPOS's two recorders (the lowering's instance, by producer: `ports.rs` sets `cur_prefix = child_prefix` before its push, the declaration initializer sets the flush key) and a declaring-scope fact from `push_func` (absent for a `$unit` or package routine); it is the by-producer census PLAN3's option (F) needed, which the reduced text avoids
* source: local run log sections 1 and 6, premise3/REPORT.txt; Q-MDRVMIX.md, the park
* note (2026-11-20): §5.2 Q-MDRVMIX, the row this one waits on, was built again in batch 6 and pulled out by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20), so this row waits as filed

## K2 — Dormant cluster (guard-gated off real designs) (16)

### `Q-SYMMIX` — a symbolic struct over a signed and an unsigned parameter is laid out wrong (`①` · state: `PARKED`)
* slot: PARKED 2026-11-09 behind Q-VALRULES (b) → row 74, to re-enter with spelling (C), keeping C0 · L1 while parked (owner decision O3, local run log OWNER DECISIONS)
* slot: S1v (Q-PARAM2STATE's value half) runs next at C0 · L1 as batch 0 (owner, 2026-11-09)
* slot: the two lines above supersede the slot lines below (the re-entry at C0 · L1 of 2026-11-08, the order of 2026-11-05 and 2026-11-06)
* slot: it re-enters at R5.1 · L1 (batch 5), after batch 4 lands, on VAL-1–3, SYS-1 and PARSE-1, with a premise judge and a design review, in place of "Q-VALRULES (b) → row 74" (owner, 2026-11-09, the record-first order: (b) is VAL-1–3 and no longer waits on 74)
* slot: PARKED 2026-11-14 a third time, keeping R5.1 · L1: the batch 5 P0 of spelling `{W}` (owner option A, local run log Q2) tripped the wire named before it ran, nothing landed, and batch 5's next rows are the owner's (the third park below)
* slot: re-enters at C0 · L1, next, since Q-VALRULES fix (d) slice A landed (§4.5.636; owner's order 2026-11-06: fix (d), then this row's re-entry, then S1v, then batch 1)
* slot: after Q-DECLTYPE's S12 lands, before Q-PARAM2STATE's value half S1v, which it blocks (owner, 2026-11-05)
* slot: alone or in one batch with S1v, ahead of the first batch, the owner's call
* symptom: a symbolic struct (`hdl-parser/src/sym_struct.rs`) whose member MSBs name a signed and an unsigned narrow parameter is laid out wrong at exit 0
* witness: sy9_mixgeom `parameter NS = 4'shF;` `parameter L3 = 4'd15;` `typedef struct packed { logic [L3 - 5'sd14: 0] a; logic [NS + 5'sd2: 0] b; } s_t;` `s_t v;` `v = 4'b1001;` `$display("A bt=%0d ba=%0d bb=%0d va=%b vb=%b", $bits(v), $bits(v.a), $bits(v.b), v.a, v.b);`: PRE `A bt=20 ba=18 bb=2 va=000000000000000010 vb=01`, iverilog and verilator `A bt=4 ba=2 bb=2 va=10 vb=01`, sv2v → iverilog `A bt=20 ba=2 bb=2 va=00 vb=01` (20 bits from two 2-bit members: it contradicts itself)
* witness: sy7_noul the same `s_t` over the same NS and L3 with plain twins `logic [L3 - 5'sd14: 0] na;` `logic [NS + 5'sd2: 0] nb;` and `$display("A sa=%0d sb=%0d na=%0d nb=%0d", $bits(v.a), $bits(v.b), $bits(na), $bits(nb));`: PRE `A sa=18 sb=2 na=2 nb=2`, iverilog, sv2v → iverilog and verilator `A sa=2 sb=2 na=2 nb=2`
* witness: x1_ovr_sym_twin through an instance override, `module m #(parameter P = 4'd0, parameter Q = 4'd15);` `typedef struct packed { logic [Q - 5'sd14: 0] a; logic [P + 5'sd2: 0] b; } s_t;` `s_t v;` `$display("A bv=%0d ba=%0d bb=%0d p=%0d", $bits(v), $bits(v.a), $bits(v.b), P);` with `parameter NS2 = 4'shF;` `m #(.P(NS2)) u;`: PRE `A bv=20 ba=18 bb=2 p=-1`, iverilog and verilator `A bv=4 ba=2 bb=2 p=-1`, sv2v → iverilog `A bv=20 ba=2 bb=2 p=-1`
* note: right on PRE with one parameter name per struct (sy1–sy5) and with unsigned members only (sy9's `typedef struct packed { logic [L3 - 5'sd14: 0] a; logic [5'sd1: 0] b; } u_t;` prints `B bt=4 ba=2 va=10 ub=01` on PRE and all three tools)
* witness: b08_onename one parameter name, wrong: `parameter NS = 4'shF;` `typedef struct packed { logic [NS + 5'd0: 0] a; logic [NS + 5'sd2: 0] b; } s_t;` `s_t v;` `logic [NS + 5'sd2: 0] nb;` `$display("A bv=%0d ba=%0d bb=%0d nb=%0d", $bits(v), $bits(v.a), $bits(v.b), $bits(nb));`: PRE `A bv=34 ba=32 bb=2 nb=2`, iverilog and verilator `A bv=18 ba=16 bb=2 nb=2`, sv2v → iverilog `A bv=34 ba=16 bb=2 nb=2`
* note: so the one-name note above holds for sy1–sy5 only: the axis is the sign of each member width, not the name count
* cause: measured: `register_sym_struct` composes the member widths into one tree, each width `(E < 0) ? 1 - E: E + 1` over the member's MSB `E` as written (`hdl-parser/src/sym_struct.rs:116` `sym_member_width`), each offset the sum of the widths below it (`:48`), the total the sum of all (`:62`).

### `Q-PARAM2STATE` — a parameter's declared 2-state type is not recorded (`①` · state: `held`)
* slot: its AST / SchemaHash change lands inside Q-DECLTYPE's S12, its value half changes values only
* slot: its record half (the signing keyword and the declared kind on `ParamDecl`) lands inside Q-DECLTYPE's S12 (owner, 2026-11-05)
* slot: its value half S1v (every binder obeys the record) runs at C0 · L1 after Q-SYMMIX, before the first batch (owner, 2026-11-05, it was 17 · L2, or inside row 70 if one re-pin)
* slot: S1v runs after Q-VALRULES fix (d) and Q-SYMMIX's re-entry, before batch 1 (owner, 2026-11-06)
* slot: S1v runs next at C0 · L1 as batch 0, since Q-SYMMIX parked behind Q-VALRULES (b) → row 74 (owner decision O3, 2026-11-09), and this supersedes the S1v slot lines above that put it after Q-SYMMIX
* slot: S1v ends at S1v-Q (owner, 2026-11-09: batch 0 merges into batch 1, the Lane track goes to Q-VALRULES (b)), and S1v-Q landed as batch 1 (§4.5.637)
* slot: S1v-V, the value half (rule (C), E7', F-2, F-1a), runs at R5.2 · L1 after Q-SYMMIX (C) (R5.1), reading BIND-1, VAL-1–3 and SYS-1 (owner, 2026-11-09, the record-first order), and this supersedes the C0 · L1 slot lines above
* slot: so the row closes when S1v-V lands
* slot: the row closes when S1v lands, not at S12
* slot: before Q-OVRXPLANE, 76, Q-TPCARRIER and Q-MEMBSRC
* slot: row 29's page half waits on it, PARKED 2026-11-04

### `Q-CONSTSELLSB` — constant interpreter select writes ignore the declared LSB and direction (`① S` · state: `PARKED`)
* slot: R7.1 · L1 (batch 7, after batch 6), on BIND-2: a local's `RangeFacts`, read by select writes and the read twin (owner, 2026-11-09, the record-first order; it was any · L2)
* slot: PARKED 2026-11-15 with Q-CONSTAGG, keeping R7.1 · L1, where it ran as batch 5's first row (owner O1, 2026-11-15): its premise class broke twice, at the build's c2 and at premise judge 2, nothing landed, and the next row is the owner's (the park below)
* the constant interpreter's select write numbers from 0 whatever the declaration says: `ConstWidths` holds a width and a sign, no LSB or direction, so `exec_const_select_write` (`elaborate/src/const_fn.rs`) stores `t[i]` at storage bit `i`: k_off_b `bit [5:2] t; t[2] = 1; t[3] = 1;` `00001100`, verilator `00000011`, iverilog and sv2v `0000xx11`
* k_asc_b `bit [0:3] t` `00001101`, all three `00001011`
* a 4-state local is the same value under Q-AESINK's `numbered` flag: v1_loop0_w1 `11111111`, all three `x1111111`
* IEEE 1800-2017 §11.5.1
* fix: record the LSB and the direction beside the width, and the read twin (§2 "A non-zero-LSB local in a concat") reads the same record
* the record's LSB is the declaring scope's, not the call's (sc_lsb_gif)
* a child-local function in a port range reaches a row 29 page-shape output actual (row 29 page half r3 lens-sound C1, local run log; a source inside the child is a filing, (a), beside y01–y05 of local run log): g10_formal_fn `module c (output logic [g-1:0] o); function automatic int g; bit [5:2] t; t = 0; t[2] = 1; t[3] = 1; return t; endfunction assign o = '1; endmodule` with `logic [1:0][15:2] r; c u(.o(r[1][9:6]));` (`g` 12 in vita, 3 by hand) PRE `t.sv:7:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: nested lvalue select (v1: single-level) [in top]`, r3 `R xxxxxx1111xxxxxxxxxxxxxxxxxx`, iverilog 13.0 `R zzzzzz0111zzzzzzzzzzzzzzzzzz` (`t.sv:7: warning: Port 1 (o) of module c expects 3 bit(s), given 4.`), sv2v → iverilog the same, verilator 5.052 `R 0000000111000000000000000000`
* the 1-D twin `R xxxxxx1111xxxx` on PRE
* the page shape stays loud on main (row 29's page half parked)
* note: BIND-2 landed without the merged per-local record (§4.5.640): its first commit adds the lsb and direction as a private `ConstFrame` field filled by `bind_shape` (W1 W6 W9); P0-c's pair lookups per iteration (2.0 on 16 cells, 3.0 `z_sel_write_loop`, 4.0 `z_concat_local`, 6.0 `y_env`) bound a merge's saving loosely, not a saving
* note: tier S
* note: the declaring-scope line's cells (:9) sc_lsb_gif, sc_lsb_gif2, sc_w_gif, sc_lsb_mod and sc_rw_gif printed PRE's text on P0's p0b; their shape, a body-local range folded at the call prefix, goes to §5.2 row 3 / §2 🆕 AG (PLAN.txt F1)
* note: the x half goes to §5.2 76 (PLAN.txt F2): on v1_loop0_w1, v2_loop0_ret, nz_mod_off and n17_4st_off P0's p0b printed the bits the oracles define and 0 where they print x (v1_loop0_w1 `A P=01111111`, all three `x1111111`; `B_NAMED_N checked=4 match=4`)
* PARKED 2026-11-15 with Q-CONSTAGG: the build stopped in c2 on a broken premise, plan pass 3's re-derived table failed premise judge 2 on the same class (F1) and a new one (F2), and METHOD names revert and prerequisite for a root returning through another door

### `Q-CONSTAGG` — constant interpreter treats packed-dim and unpacked locals as one vector (`①` · state: `PARKED`)
* slot: R7.2 · L1, after Q-CONSTSELLSB (one frame record), on BIND-2: a local's packed and unpacked dims (owner, 2026-11-09, the record-first order; it was any · L2)
* slot: PARKED 2026-11-15 with its host Q-CONSTSELLSB, keeping R7.2 · L1: it reads the same frame record (the BIND-2 note,:10), and nothing of this row was built (§5.2 Q-CONSTSELLSB, the park)
* a packed-dimension or unpacked local acts as one vector in the constant interpreter: an element select writes one bit at the element's index: k_md_b `bit [1:0][3:0] t; t[0] = 4'd5; t[1] = 4'd6;` `00000001`, all three `01100101`
* k_unp_b `bit [3:0] m [0:1]; m[0] = 4'd1; m[1] = 4'd2; f = {m[1], m[0]};` `00000001`, all three `00100001`
* u3 `logic [1:0] m [2]`, each element 3, `{m[1], m[0]}` `0011`, all three `1111`
* silent at exit 0
* Q-AESINK marks the 4-state spellings, not the 2-state ones
* fix: an element select on such a local declines (E3009), or the env models elements
* note: from BIND-2 (§4.5.640): a local's packed and unpacked dims become a private field of `ConstFrame`, filled by `bind_shape` at its three call sites (W1 W6 W9), with no signature, forward or empty-frame site changed, (w))
* note: the BIND-2 note's fill by `bind_shape` (:10) is the spelling Q-CONSTSELLSB's P0 measured, which tripped TW-b (y_env +4.845 %); the record's own writer of spelling L did not land, and where the record is written is Q-CONSTSELLSB's re-entry RE-2 (one record per declaration)

### `68` — a typedef's bound re-folds where the type is used, not where declared (`① F` · state: `held`)
* slot: R9.1 · L1 (batch 9) with row 23, after PARSE-1, legal from there since no later home edits the parser (owner, 2026-11-09, the record-first order; it was C10 · L2)
* slot: held 2026-11-16, keeping R9.1 · L1: it lands (b) only when re-planned (owner O-2, 2026-11-15), as a later row after PARSE-1's provenance piece (§5.2 PARSE-1), and row 23 left it (owner, 2026-11-15, option (A)); nothing was built (the record below)
* T, DS — a typedef's registered bound re-folds where the type is used (SILENT): a module alias `[W-1:0]` in a generate block that declares its own W (x.sh.gen `v=3 b=2`, all three `f/4`; rv.gen_vdims; rv.gen_hdr_alias over a typed header W; r2.ds_untyped over an untyped one; rv.gen_fn_shadow `nb=2` for 4; rv.gencond_shadow, where a generate condition over `$bits(t)` elaborates `g.sm` for `g.bg`; rv.coll_src `1 1 5` for `4 1 8`), a symbolic struct likewise (x.sh.genst3 `05 0 5` for `a5 a 8`), a `$unit` alias in a module with its own W (rv.unit_var / vdims / ansi / lp / chain / ff / cast / pn, rv.unit_gen_shadow, x.cat.c564ret `ff/8`, c570bits and c570mem `b=9`: iverilog and verilator 4 bits; sv2v sides with PRE and contradicts itself, rv.s2v_selfc / selfc2: disqualified here)
* fix: fold a bound at its declaration — (b) Literal: N folds to a Lit when the declaring scope itself declares N (not by import) before the typedef.
* A later declaration of N there is a duplicate declaration, loud in vita, iverilog and verilator (r3.dup_same, r3.dup_gen, r3.dup_unit), so the Lit is final at the declaration and needs no provisional state, site list or rewrite
* otherwise (a).
* An enclosing scope's binding is row 71's.
* — through a carrier where the name is a header parameter or genvar of the declaring scope (a per-declaration `localparam` of the replaced name's declared type, rv.carr_wrap, r2.carr_typed_signed; an untyped N gets an untyped carrier `localparam <name> = N;`, r2.carr_untyped: carrier = direct on every tool and override; named with whitespace and the declaration's ordinal so no source and no other declaration can spell it, rv.coll_hand, rv.tw_user; carriers never reach a waveform, r2 vcd_carrier; the false lexer comment at `type_param_shape.rs:138` corrected)
* otherwise today's per-lane representation, never a new decline (rv.dec_shl, rv.dec_unit, rv.dec_bits, rv.dec_fn, rv.enl_gen_alias / enl_wild_alias / enl_wild_var keep PRE's answer)
* opens the class-property lane for a module or `$unit` localparam alias (rv.cprop_lp, rv.cprop_unit: iverilog and verilator `f/4`)
* carriers land here once
* must not move: rv.dp_alias / dp_alias_hand / dp_sym, rv.gfor_alias / gfor_hand, rv.gencond_carrier, rv.fold2_alias / fold2_struct, rv.fwd_gen (3/2), rv.genst_inner (b=8), rv.fwd_ref, rv.pkg_imp_bound, x.sh.genst, x.sh.pkgmod, rv.enl_gen / enl_wild (stay loud)
* exit narrows, not closes, the §2 "Scoping" line: right after this row also r2.ds_shl (`localparam X = 1 << 2`, block declares X: all three `f/4`; folds once row 23 has added `<<`)
* the line keeps a bound the parser's table cannot fold even then (a constant-function call, `$bits(T)`, a `$unit` constant inside a module) under a later shadow, a name bound by an enclosing scope (r2.ds_encl, r3.encl_gfor, r3.encl_import → §5.2 row 71; r3.encl_unit, a `$unit` constant inside a module, stays), and packages (row 46)
* first: every site that special-cases a `$` name or a carrier (`cond_names.rs:62`, `const_bound.rs:746`, `params.rs:1512`, `frames_reserve.rs:736 / 1190`, `decl_collide.rs:300–342`, `param_dup.rs:83–88`) and every diagnostic that prints a parameter name, decided for the whitespace spelling
* the parse-time shadow kinds at a typedef (for-init, foreach, enum label; class parameter moot while class typedefs are E2002, rv.cls_param)

### `76` — the constant interpreter's environment holds no x (`① F`)
* slot: after 48, Q-PARAM2STATE and 8
* slot: before Q-MEMBSRC
* V, §2 🆕 AE — the constant interpreter's environment holds no x: a never-assigned 4-state return variable or local reads 0 (`elaborate/src/const_fn.rs:1507` `env.entry(name).or_insert(0)`, `:1335`; §2 cells x2a, d10, x2c, x2i, x2l, x2k, m19; at 01cac4b3 `P=0000`, verilator `P=xxxx`, iverilog refuses)
* four blocking classes are this root (§4.5.587, §4.5.591, §4.5.593, §4.5.594) and it holds 🆕 U's wide half, 🆕 V's moved decisions (row 77), 🆕 AI and through it 🆕 W (row 6)
* its prerequisites are §2 🆕 AE's BLOCKED list: §2 row 15's 2-state identity (Q-PARAM2STATE), the `repeat` cut (row 8) and the 4-state result channel from the interpreter to module-scope folds (row 48's design)
* no channel crosses a call today (`fold.rs` leaf, `eval_const_call`, `Option<i64>`: a seeded call is `Some(0)`, an x in a body and an unsupported body are both `None`), so a sink cannot tell an x-valued call from a decline until that channel lands, and then an x label stays no match (right on PRE) and a decline refuses (🆕 AC)
* the generate sinks it corrects: gl_z1_s0, e10, e11 bind a seeded label, `arm=label`, iverilog, sv2v, verilator `arm=default` (xz__G0 `gl=T`, all three `gl=F`)
* gl_z2_s0, gs_z2_l0, gs_z2_lg `arm=label`, verilator `arm=default`, iverilog and sv2v refuse
* gi_z2 `arm=then` with verilator, gf_z2 and gf_init loop (gf_z2 `i=0`, verilator rc=0 with no iteration), iverilog and sv2v refuse each
* fix: §2 🆕 AE's — an x plane carried to each binder, which converts it (2-state), refuses it (≤64-bit 4-state) or holds it (>64-bit)
* every narrower cut §4.5.587 / §4.5.588 measured stays out
* must not move: p01's cancellation (`Q=0`) and r08 (`0000`, `1`)
* until it lands the 4-state rule above holds
* on the external report's fix path (§4.5.587–§4.5.594)
* note: from BIND-2 (§4.5.640): the plane rides `bind_value`, `seed_value` and `unbind_value` and is read at `value` and four named sites (`bound/frame.rs`); batch 4's witnesses: silent c02 and g4 at §2 🆕 AE, loud f27, k3 and k8 at §3.b const-fn-if-x

### `Q-LETCAST` — a `let` formal's declared type is dropped at parse (`①`)
* slot: before Q-TPCARRIER and Q-MEMBSRC
* slot: no prerequisite: lane 2 may run it earlier while its next row waits
* T′, a `let` formal's declared type is dropped at parse (`hdl-parser/src/sva_seq.rs:141` `parse_sva_formals` and `:172` `parse_one_sva_formal` skip the type and keep the name; `LetDecl { formals: Vec<Ident> }`, `hdl-ast/src/lib.rs:481`) and elaborate substitutes the actual textually (`elaborate/src/sva_decl.rs` `lower_let_use` → `subst_expr`), where IEEE 1800-2017 §11.12 (ieee1800-2017.txt:12998–13001) casts the actual to the formal's type first: with `localparam logic [15:8] VA = 8'hA5; localparam logic [3:0] N = 4'd7;`, `let f(logic [7:0] x) = VA[~x];` `f(N)` reads `1` (IEEE x: ~8'd7 = 248 is outside [15:8]), `let inv(logic [7:0] x) = ~x;` `inv(N)` is `8` (IEEE `f8`) and `let wd(logic [7:0] x) = $bits(x);` `wd(N)` is 4 (IEEE 8)
* an untyped formal (`let g(x) = ~x;` `g(N)` = 8) is textual in IEEE too
* no tool oracle: iverilog 13.0 `sorry: let declarations (f) are not currently supported`, sv2v `Parse error`, verilator 5.052 `Unsupported: let typed ports` — hand-IEEE
* through a member (`let f(logic [7:0] x) = P.a[~x];`) it is Q-MEMBSRC's design-review D4-3 (lt/l1, l8, l1p)
* typed sequence and property formals (§16.8.1, ieee1800-2017.txt:17366–17370) are E3010 today and stay
* the fix shape decides the format (a typed formal in `LetDecl` is an hdl-ast SchemaHash re-pin, one at a time; a cast synthesized by the parser has no source spelling for `logic [7:0]` or a 2-state vector)
* no corpus witness (no `let` in the OpenTitan or VeeR checkouts): in row 24's fix path
* a door into Q-TPCARRIER }` into a `T`-typed name, hand-IEEE §11.12 `8'hF8`)
* PRE 01cac4b3
* silent-wrong, pre-existing
* witness (2026-11-05, Q-DECLTYPE grounding g1/let_formal_typed): `let f(logic [3:0] x) = x + 1'b1;` `$display("R f=%0d", f(5'h1E));` PRE `R f=31` at exit 0, hand-IEEE 15 (§11.12, ieee1800-2017.txt:12999: the actual is cast to the formal's type, 5'h1E -> 4'hE), iverilog `t.sv:2: sorry: let declarations (f) are not currently supported.`, sv2v `` t.sv:2:3: Parse error: missing expected `endmodule` ``, verilator `%Error-UNSUPPORTED: t.sv:2:9: Unsupported: let typed ports`
* note: Q-DECLTYPE's S12 leaves `let` formals out (`LetDecl` formals are names only), each fill moves values, so it stays this row's
* note (2026-11-19, §5.2 Q-LOSSYSPELL's grounding F7, a correction of the T′ line above, kept as filed): `LetDecl` is at `hdl-ast/src/lib.rs:485` at bcd5afec (line drift only; the two `sva_seq.rs` lines stand)
* note (2026-11-19, D-RETIRE of Q-LOSSYSPELL.md): §5.2 Q-LOSSYSPELL's `let_any` bit (any `let` declaration) retires when this row and §2 let-fill are both right
* cure row c-LETFORMAL (owner, 2026-12-12: filed, outside §5.2 Q-SHAPE; about 4 h as a cast, 2 h as a refusal); Q-SHAPE's plan 3 witnesses (each pinned in its home lane, PRE == POST at batch 8's boundary): g9_let_typed_width PRE `A f=32 bf=8`, hand-IEEE `A f=0 bf=4` (§11.12), iverilog 13.0 `t.sv:6: sorry: let declarations (f) are not currently supported.`, verilator 5.054 `%Error-UNSUPPORTED: t.sv:6:9: Unsupported: let typed ports`; c8_let_typed_formal PRE `A h1=1.000000 h2=1.500000`, hand-IEEE `1.500000` each, both oracles refuse
* note (2026-12-13, batch 8's landing, a correction of the line above "typed sequence and property formals ... are E3010 today and stay", kept as filed): at batch 7's binary typed property formals are accepted and run with a wrong value (Q-SHAPE's plan 3: g7, n4b, n7; K6 c-SVAFORMAL)

### `Q-TPCARRIER` — type parameters are carried by parse-time stand-in names (`① F` · state: `PARKED`)
* slot: PARKED 2026-10-29 behind Q-WITHREAL, Q-PARAM2STATE (both halves), Q-LETCAST and Q-2STINVSEL, its door rows
* slot: after Q-LETCAST, the last of them on lane 2
* a type parameter is carried by stand-ins minted at parse (`T$w`, `T$s`, `T$d<i>a` / `b`, `T$p<i>a` / `b`, a package's `PT$w`: `hdl-parser/src/type_params.rs:168–169`, `:380–381`, `:944–962`, `type_param_packed.rs`, `pkg_type_param.rs`, `casts.rs:55`), and an overridable 1-D one registers `logic [T$w-1:0]` (§4.5.514), which records neither direction nor LSB, so a name it types reads the wrong bits and every consumer of a declared range (`elaborate/src/params.rs:848` `param_decl_range_opt`, read back by `param_sel_range` at `:952` from `const_select.rs:551`, `packed.rs:1716`, `const_array.rs:239`, `edge_gate.rs:1487`) reads the stand-in's range as if declared: `module t #(type T = logic [0:7]); localparam T VT = 8'h01; logic [(4'd9 / VT[7]):0] d;` iverilog = sv2v = verilator n=10, PRE n=1
* `[VT[0:3]:0]` with `VT = 8'hA5` all three n=11, PRE 1
* the value leaves the unit through an override (`c #(.P(VT[7])) u;` into a child with no type parameter: n=10, PRE 1)
* in every scope that parses `parameter type`: module and interface, a generate block (overridable in vita, `type_params.rs:170–172`, where IEEE 1800-2017 §6.20.1, ieee1800-2017.txt:5065–5067, makes a generate block's parameters localparams: §2 "Scoping" generate-param-overridable) and program (a package's, a `localparam type`'s and a body one's under a header keep the P5 stand-in: §2 "Ranges" non-overridable line; a routine- or block-local one is E2002 at parse: §3.a ⑤)
* §2 "An overridable 1-D `parameter type T = logic [8:1]`" is this row
* it re-derives on row 66's `TypeRec` (§4.5.631; both rewrite the parser's type registration, METHOD)
* PARKED 2026-10-29: the 1-D carrier makes a T-typed read equal its plain twin's (scratch `local run log` c47d96fc: gate PASS, verilator 175 DIFF→SAME, 61 LOUD→SAME), so an open value defect reaching a 1-D packed name turns the stand-in's coincidental right reads wrong — its doors, each a prerequisite: D1 `parameter signed NS = 4'hF;` into `localparam T WT = NS;` (T = logic [0:7]) WT[0..3] (iverilog = sv2v = verilator) and D2 `parameter unsigned` WT[0] WT[2] (iverilog = verilator) — Q-PARAM2STATE's signing half
* D3 a 2-state parameter's invalid select (§11.5.1, hand-IEEE) — its 2-state half
* D4 `longint'(item)` sums (verilator) — Q-WITHREAL
* D5 a typed `let` formal (§11.12, hand-IEEE) — Q-LETCAST
* D6 a 2-state variable's invalid select (§11.5.1, verilator) — Q-2STINVSEL
* no walk-guaranteed exclusion reaches D3 (a design-global one closes D1 / D2 only), so none is built
* un-park: the four rows landed and the door census on the new PRE (PLAN §5 B0) shows 0 right→wrong reads (a new door is a new prerequisite)
* expected then: 215 cells wrong→right, 61 loud→right, 0 new loud

### `Q-TLPCONV` — the parser stores a typed localparam of unfolded width unconverted (`①`)
* slot: 29 · L2, after Q-TPCARRIER (owner O-1, 2026-11-15: a new row for the conversion, after Q-TPCARRIER)
* closes §2 typed-localparam-unconverted: neither row 68 nor row 48 converts it (that entry's line 3; row 48 "delivered 2026-10-29, no build", 48.md:2)
* the producer is W1 (`hdl-parser/src/params.rs:891-947`), the parser table's one value writer: it converts at the declared width only when that width is known, `let ctx_v = (typed && w > 0)` (`:911`)
* at w = 0 it stores the initializer unconverted: `self.try_const_index(&p.value)` (`:934`), filtered by `const_param_fits`, then `.insert(p.name.name.clone, ConstEntry { v, w, signed, lane });` (`:940`), its `lane` WidthUnknown for a typed declaration (`:924-927`)
* witness: §2 typed-localparam-unconverted's c1_tp_mod, c1_tp_width and c1_twin_mod
* order (PLAN.txt O-1): storing no value needs a receiver that answers right for every reader of the table, and three do not exist yet, each measured on PRE spellings:
  * the type-parameter stand-in keeps no LSB (§5.2 Q-TPCARRIER): pfv_tp `A b=4 lo=0 L=2`, iverilog and verilator `A b=4 lo=2 L=2`
  * enum labels, the member-select remap and generate indices have no symbolic lane: pfv_enum and pfv_dbaser right → loud
  * a package has no defer marker to export, and its typedef twin leaves the name bare: pkx_twin right → loud, pkx_twin_decoy right → wrong
* note: PARSE-1's provenance piece (§5.2 PARSE-1, outs O7 and O8) would give the third receiver its origin mark (structure review 2, local run log Q3 B, Q4: a design claim, not run)
* note (2026-11-16, §4.5.645): the piece is built (§5.2 PARSE-1): this row is `lane`'s first reader by name (`#[allow(dead_code)] // first reader: 68 (b) / Q-TLPCONV`); W1's WidthUnknown lane holds the typed entries stored at w = 0, the ones this row converts
  * a read of `origin` here follows PARSE-1's consumer rule: decline on `!Source`, never trust on `Source` alone, re-census the construction sites of the variant trusted
* note: Q-CONSTSELLSB's re-entry RE-1 waits on this row (§5.2 Q-CONSTSELLSB)
* status: silent-wrong, pre-existing
* source: local run log §5.4, §5.5, §6 O-1; local run log G3

### `Q-MEMBSRC` — carry a struct member select's source bounds from parser to elaborate (`① F` · state: `PARKED (part`)
* slot: the carrier only — K1–K3, `member_remap.rs`, K8 and K10 of local run log, no output change, a format bump
* slot: the read half stays PARKED at 32 · L2 behind Q-PARAM2STATE, Q-OVRXPLANE, 76, Q-LETCAST and Q-UNSZXPAD
* slot: Q-XFALLBACK landed §4.5.632
* slot: the carrier left the page cut: no page reads its marks (0 packed members with a non-zero LSB or an ascending range on the 12 OT pages, EH1's 3 literal after preprocessing)
* slot: so K1–K3, K8 and K10 stay at 32 · L2 with the read half (it was C2 · L2)
* slot: that supersedes the carrier slot above, and row 24 carries its own `pv` (off, w) mark (§5.2 24)
* T, row 24's producer axis — the parser carries a packed-struct member select's SOURCE bounds and member geometry to elaborate as data, so no consumer recovers them from the remapped spelling `k - dbase` / `(w-1) - (k - dbase)` (`hdl-parser/src/scope.rs:170` `remap_pv_idx`, whose synthesized Sub carries the source span)
* row 24 parked on this axis after four review rounds (its line: S1, F-R3-1, F1, L1 and the routing finding F-D1)
* planned 2026-10-27
* re-plan first (2026-10-28): it runs on PRE without Q-DECLSELBOUND (parked) — a declaration range bound (every one folds through `elaborate/src/const_select.rs` `const_range_bound_fold`) keeps PRE's value wherever a member read is x or declines and moves only to a known in-member value: `logic [P.a[~N]:0] d` (N = 4'd7) PRE 1 → IEEE 2, the md element `logic [P.m[C + 3'd1]:0] d` PRE 1 → IEEE 7, while the out-of-member `logic [P.a[C + 3'd1]:0] d` keeps PRE's n=2 (IEEE illegal; a Q-DECLSELBOUND witness) instead of moving onto the plain twin's one-bit default (design review B1; METHOD: close the sink before changing the value)
* no member-only refusal there, which would trust the index producers Q-DECLSELBOUND parked on
* the parser marks the remap literals it synthesizes (`dbase` in `k - dbase`, `w-1` in `(w-1) - e`, the stride in `k * stride`) with a sentinel span no token carries, and a consumer recovers the source by that mark, never by operand-span equality, so a `let` / SVA property / `disable iff` / `$sampled` / class substitution (`elaborate/src/ast_query.rs` `subst_expr`) keeps it
* a member bit, `+:` / `-:` or md-element select reads the member as its plain twin `logic [msb:lsb] v` does (IEEE 1800-2017 §11.5.1, ieee1800-2017.txt:12351–12353: the index self-determined, an address outside the member reads x), in a constant context too, where an out-of-member read takes the plain twin's per-bit x (`$isunknown`, `===`, a generate-if) and the plain twin's refusal where x cannot be carried (a localparam value, a generate-for / generate-case scrutinee, an override)
* format_version 38 → 39
* Q-MEMBIDXSELF folded in (same producer): `h.a[C+3'd1]` (C = 3'd7, `logic [15:8] a`) reads `1`, IEEE `x`
* `h.a[i+3'd1 +: 2]` with a run-time i = 7 reads `01` (IEEE `xx`; the plain twin `v[i+3'd1 +: 2]` `xx` = iverilog)

### `Q-MEMBIDXNOT` — a `~` index on a non-zero-base struct member reads x (`—` · state: `parked`)
* slot: in Q-MEMBSRC: the same producer
* slot: parked with it
* a packed-struct member select whose index is a `~` reads x where the member's base is not 0, at run time and in a constant context: over `typedef struct packed { logic [15:8] a; logic [7:0] z; } h_t; h_t s = 16'h0302;` `s.a[~4'd6]` (bit 9) reads `x`, iverilog 13.0 and verilator 5.052 `1`, while `s.z[~4'd14]` (base 0), the plain twin `r[~4'd6]` over `logic [15:8] r` and `s.a[4'd9]` read 1 = both oracles
* the select arm: the parser's member remap `k - dbase` (`hdl-parser/src/scope.rs:170` `remap_pv_idx`) puts the index in a 32-bit subtraction, so `~` is taken at 32 bits (0xFFFFFFF9 − 8) instead of the index's self-determined 4 — measured by the base-0 control, the subtraction itself not traced
* also a `localparam` container (`P.a[~N +: 2]` over `P = 40'h0`, N = 4'd7: PRE `r=xx`, sv2v and verilator `00`; Q-XFALLBACK review dr2 N-6 ctl_tq08_noxP, ctl_tq21_noxN `P.a[~N]` with N = 4'd1 PRE `r=x`, verilator `0`), which makes tq08 / tq09 / tq21 print one oracle's line by coincidence
* Q-MEMBSRC's own witness `logic [P.a[~N]:0] d` (PRE 1, IEEE 2) is this read
* pre-existing

### `Q-CONSTXIDX` — a constant select whose index has an x or z bit is refused instead of reading x (`②`)
* slot: after Q-PARAM2STATE
* symptom: a constant select whose index has an x / z bit is E3009 where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12351–12353) reads x: `localparam logic [15:8] VP = 8'hA5; localparam logic X = VP[3'b0x1];` prints "parameter `X` value is not a constant: 3'b0x1 has no constant-fold arm", iverilog 13.0 `x`
* witness: `localparam bit X = $isunknown(VP[3'b0x1]);` the same E3009, iverilog `1`
* witness: the member twin `P.a[3'b0x1]` identical
* evidence: PRE 9d60771d
* status: loud

### `Q-CONSTPSELOOR` — a constant part-select partly or wholly outside its vector cannot be folded (`②`)
* slot: after Q-TPCARRIER, 70 and Q-PARAM2STATE
* a constant-context part-select partly outside its vector has no constant-fold arm: `localparam logic [15:8] V = 8'hA5; localparam int K = 7; localparam logic [3:0] X = V[K+3:K];` is E3009 "parameter `X` value is not a constant: the part-select `V[…]` has no constant-fold arm", also the literal `V[10:7]` and the literal member `P.a[10:7]` (`localparam h_t P`, member `logic [15:8] a`), where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12386–12387) reads `101x`: iverilog 13.0 = sv2v → iverilog `A cpp 101x`, verilator `xxxx`
* oracles: on the member, sv2v → iverilog `1010` (reads the neighbouring member), iverilog refuses (`A hierarchical reference … is not allowed in a constant expression`)
* pins: an in-range select folds (`V[K+3:K]` with K = 9: `0010`, iverilog = sv2v)
* evidence: PRE 9d60771d, every backend
* note: one fold arm serves the named member spelling `P.a[K+3:K]` once row 24 parses it
* symptom: a select wholly outside its vector is refused the same way: `localparam logic [15:8] VP = 8'hA5; localparam bit [2:0] C = 3'd7; localparam logic [1:0] X = VP[C + 3'd1 +: 2];` (bits 1:0) is E3009 "the part-select `VP[…]` has no constant-fold arm" (iverilog = sv2v → iverilog `xx`), and `localparam int X = VP[C + 3'd1];` E3009 "the select `VP[…]` has no constant-fold arm" (sv2v → iverilog `…0x`, iverilog `…00`)
* witness: their member twins `P.a[C + 3'd1 +: 2]` / `P.a[C + 3'd1]` fold the 32-bit-widened index on PRE (`01` / `…0001`, = sv2v; iverilog refuses a hierarchical reference in a constant expression) and are E3009 like the plain twin after Q-MEMBSRC
* status: loud
* source: Q-MEMBSRC design review x/ki, x/kl

### `71` — a typedef bound naming an enclosing scope's constant re-folds at its use (`① F`)
* slot: after 68 (re-read 2026-11-17: row 68's fix (b), the literal fold, which row 68 still lands, 68.md:23; this row widens its revocation to enclosing scopes)
* symptom: T, DS through an enclosing scope — a typedef's bound naming a constant that an ENCLOSING scope binds re-folds where the type is used (SILENT): a generate-block typedef over the module's W=4 used in a nested block declaring W=2 (r2.ds_encl: PRE `3/2`, iverilog, sv2v and verilator `f/4`), the same per generate-for iteration (r3.encl_gfor: vita `g[0] 1, g[1] 2`; all three `4/4`), and over a constant the module imports (r3.encl_import: vita `2`; all three `4`)
* fix: a provisional literal is revoked the moment any scope on the path declares N of any kind (localparam, parameter, genvar, enum label, net, variable, typedef, routine, port or formal, for/foreach variable, or an import providing N)
* fix: every earlier site is rewritten to the representation PRE produced at that position, recorded when emitted
* scope: parser-folded `$bits(t)`, member layouts and constant-table entries count as sites
* scope: an imported constant counts as the importing scope's binding
* pins: must not move: r3.fwd_bits (vita `B=2 bv=2` = sv2v = verilator; iverilog `4/4`), r3.encl_nested_late (vita `4` = iverilog; sv2v and verilator `2`), r3.encl_enum (vita `4` = iverilog; sv2v and verilator `2`), r3.encl_var (vita `4` = iverilog; sv2v and verilator refuse), rv.fwd_gen, rv.genst_inner
* note: stays on the §2 "Scoping" line: r3.encl_unit (a `$unit` constant inside a module: vita `2`; all three `4`)
* note: after row 68

### `6` — a constant typed by an overridden type parameter loses the override's sign (`①`)
* slot: after 76 and rows 1–5
* symptom: §2 🆕 W with 🆕 S (a)'s i64 half — a constant typed by an overridden type parameter loses the override's sign (PT5c `PV < 0` → 0, dF3 `TP = '1` → 15; oracles 1, -1), and a constant `==?` / `inside` compares at the left width
* fix: after §2 🆕 AI (BLOCKED on 🆕 AE, §4.5.594), one slice (each alone descends, §4.5.593): measure §4.5.479's and §4.5.483's pins on HEAD, the two declaration lanes (`ParamDecl.shape_param`), then `eb9d3b69`'s i64 half with every decline falling back to PRE's compare and a call-bearing left operand kept on it
* fix: re-run §4.5.593's sets (666 variants, p3, p7, p8, p11) on the new PRE

### `7` — generate-case label compares decided in the bit domain, with 🆕 S's wide half (`①`)
* slot: after 76, 77 and row 6
* scope: §2 🆕 T, then 🆕 S (a)'s wide half — after 🆕 U's held half (BLOCKED on 🆕 AE, §4.5.591) and 🆕 V (BLOCKED on the "Scoping" later-walk reads line and 🆕 AE, §4.5.592)
* §4.5.581's design (branch `fix/gencase-label-domain`): labels compared two ways in the bit domain, decided where they agree (`d4dc9c26`)
* then the wide half (LP, st1, two compares under `\|\|`: S9)
* pins: held cells `generate_case_and_wildcard_prerequisites.rs`

## K3 — Constant, select & index value rules (27)

### `Q-RANGEMASK` — interpreter formals and locals with unfoldable ranges are not masked (`①`)
* an interpreter formal or body local whose declared range does not fold binds its value unmasked: `const_decl_wsign` declines a bound holding a call (its recursion guard) or an x, `envw` records width 0, "no masking": `h(input logic [gk:0] a)` over `gk = 2`, `h(8'hFF)`: fr_known, lr_known `ff`, iverilog, sv2v, verilator `07`
* kn__FR, kn__LR `ff`, all three `1f`
* e8b `ff`, all three `0f`
* a seeded bound fr_z1, lr_z1 `ff`, iverilog, sv2v `01`, verilator refuses
* fr_z2, lr_z2 `ff`, pd_z2 `ffff`, all three refuse
* an x bound with no call fr_expr_x, lr_expr_x, e4_fr_x_sized `ff`, iverilog `01`, verilator refuses, sv2v `01` on e4 and dies dividing by zero on the other two
* fix: the bound folds under the depth cap in place of the guard AND the run declines where the width stays unknown: folding alone leaves fr_expr_x `ff`, declining alone turns fr_known (`07`, all three) into a refusal
* controls q1–q6 (packed, typedef, struct, parameter and `$clog2` bounds) are right and q7's run-time path answers `07`: the defect is interpreter-only
* the package-text half stays §3.b `pkg-text-open`
* static real exposure 0 in RTL (Q-AESINK G5)

### `Q-SCALARSEL` — a bit select of a scalar folds instead of being an error (`①`)
* a bit select of a scalar folds: sw_w1 `logic t; t[0] = 1'b1; f = t;` `00000001`, iverilog `sw_w1.sv:5: error: can not select part of scalar: t`, sv2v → iverilog `s2out.v:6: error: can not select part of scalar: t`, verilator `%Error: sw_w1.sv:5:6: Illegal bit or array select; type does not have a bit range, or bad dimension: data type is 'logic'`
* the run-time lane UNVERIFIED
* fix: refuse with the oracles

### `Q-IDXSIGNCTX` — an index is re-typed unsigned 32-bit by the flatten it is lowered into (`①`)
* slot: row 29's prerequisite with Q-IDXVALUE
* slot: shared flatten `elaborate/src/array_geom.rs`, `packed.rs`: file-overlap check at start
* an index is re-typed by the flatten it is lowered into: `flatten_word` / `flatten_word_eids` (`elaborate/src/array_geom.rs`) put every unpacked or packed index under synthesized 32-bit UNSIGNED constants (the bound guard `dim_guard`, the coordinate `dim_coord`, the stride `Mul` / `Add`), which IEEE 1800-2017 §11.6.1 / §11.8.2 make the operands' context
* `seal_index_unsigned` (`packed.rs:579`) protects only a narrow signed REPEATABLE index (sign-extended) or a provably unsigned one (`{1'b0, e}`).
* Two halves, measured on PRE 719e37d2: (a) a narrower signed index zero-extends and `/` runs unsigned — sx01 `logic [1:0][15:2] b; logic signed [3:0] s = -1; b[s + 2] = 14'h3fff;` `R 0000000`, iverilog = sv2v = verilator `R fffc000`
* sx02 `b[s + 2][5] = 1` `R 0000000`, sv2v = verilator `R 0020000`
* sx03 reads `R xxxx xx x`, sv2v = verilator `R 0f25 09 0`
* sx12 (NBA) `R 0000000`, all three `R fffc000`
* a class field h03b `logic [15:0][5:2] cP; k.f = -1; cP[k.f] = 4'h6;` `R 6000000000000000` = verilator, iverilog `R 0000000000000000` (by hand -1 is out of range)
* tw1 `logic [1:0][5:2] cX [-8:7]; cX[k.f][1] = 4'h6;` E4002, `R 00 00 00`, iverilog = verilator `R 60 00 00`
* x12_keep_cf7 `logic [1:0][7:0] u [1:16]; u[c.f + 4'sd2][1][5:2] = 4'hf;` (c.f = -4'sd1: the 4-bit sum is 1) E4002, `R 0000 0000`, iverilog `R 3c00 0000` = hand (verilator `R 0000 0000`)
* `cR2[i32 / -2][1][1]` (i32 = -4, `logic [1:0][9:2] cR2 [16][2]`) reads `R 03` (element 0), iverilog `R 23`
* (b) an UNSIGNED 32-bit index on a negative-LSB dimension wraps `idx + \|lo\|` into range (`array_geom.rs:92–98`, `:125`; the comment at `:86–90`, "exact for either signedness", holds for a signed index only) — w5_pk_ufn_wh `logic [7:-8][7:0] b; b[fu(x)] = 8'hff;` (x = 32'hFFFF_FFF9) `R 0000000000000000000000000000ff00` (element -7) = verilator, iverilog = sv2v `R 00000000000000000000000000000000`
* y04 `b[fu(x)][3] = 1'b1` `R 00000000000000000000000000000800` = verilator, sv2v `R 00000000000000000000000000000000`
* x_urand_wh `logic [7:-8][5:2] cN; cN[$urandom % 1 - 2] = 4'h6;` `R 0000000006000000` = sv2v = verilator, iverilog `R 0000000000000000` = hand (`$urandom` is unsigned)
* a module net or `$unsigned(...)` index is sealed `{1'b0, e}` and drops right

### `Q-XCORE` — the region fold declines where IEEE gives an x result (`① F`)
* slot: `const_wide.rs` is also row 40's, Q-UNSZXPAD's and row 76's: file-overlap check at start
* V′, the core's x is a result (row 48 D1; review r1 F3's roots b-1 and c) — `fold_region` declines where IEEE gives x, or a known value through x: x / 0 (`wide_divmod`), an arithmetic operator over an x bit (`bp_operands`, `const_wide_num.rs:49–53`), a bitwise operator (§2 🆕 H ⓕ), `==?` / `!=?` (no arm: `(4'b1010 ==? 4'b1x10) ? 4: 2` declines; IEEE 1800-2017 §11.4.6), and a conditional whose untaken arm declines (`fold_region` folds both arms: `(Z != 0) ? (16'd100 % Z): NM` over `NM = -8'sd2` and `Z = 16'd0` declines on the x / 0 arm, and the fallback, the unlimited walk's conditional (`const_fn.rs:386–389`), returns the taken arm's own sign-extended i64 without the conditional's unsigned type: `fffe`, iverilog and verilator `00fe`; this row moves it by letting the core answer; the same sign with a call in place of the x arm, `(Z != 0) ? f9: NM`, is row 76's call arm, review r2 R2-F5, row 48 r3 a7_route3)
* fix: per-operator x results (§11.4.3: x / 0 and an arithmetic operator over x give all x at the region width; per-bit tables for a bitwise operator; §11.4.6; a known condition takes its arm's value and only sizes the other — §4.5.562's round-1 cell `$bits(1'b1 ? 4'hA: {((4'b000x & 4'b0000) === 4'b0000 ? 8: 1){1'b1}})` = 8 needs the per-bit table — and an x condition merges, §11.4.11), opted in per consumer kind after a census of every `fold_region` caller (§4.5.562: the shared walk met each lane without its context)
* a ≤64-bit binder refuses an x result, a >64-bit one holds it (§2 l.196's 128-bit parameter then reads x as iverilog and verilator, PRE 2)
* a region holding a real-typed leaf (as Q-XFALLBACK: the binding, never the keyword) keeps PRE's outcome (row 48 r3: `(2.5 > 1) ? (4'b1010 ==? 4'b1x10): 2'd2` stays 1, all three; r4: the same over an untyped `parameter PX = 4.5` or a `typedef real` name stays 1)
* exit (row 48 parity): x_add, x_and0, x_mul0, x_or1 at the 16 consumers whose route already reads `===` over an x literal through the core (x_caseeq, x_eq and z_eq agree at all 16): 64 cells, 56 loud and 8 silent (the two bounds), `==?` at the generate-if and the generate-for (2 loud), the conditional above
* Q-XFALLBACK's residue (§4.5.632, local run log), which this row owns: the value arm — an x the width-aware walk absorbs while PRE's unlimited fallback answers at the wrong width, 8 cells: `(X \| '1)` and `('1 \| X)` at a 40- and a 64-bit parameter (X = `16'd1 % ('1 + 1'b1)`; PRE 32 ones, iverilog and verilator all ones), `(X << 16)` as a 16-bit bound (PRE 65537 bits, IEEE 1; local run log orfill / fillor / shl16)
* the named fill-free region (`16'd1 % (N16 + 1'b1)` into 16 bits: the binder does not admit the width-aware walk, `fold_region` declines on the x, the unlimited walk answers)
* an x-free divisor equal to 0 (a6: `localparam logic [15:0] CV = 16'd5 / ((16'd1 % ('1 + 1'b1)) << 16);` PRE 0, iverilog, sv2v and verilator x; div_and0__RB `16'd5 / (X & 16'h0000)` as a range bound PRE 1, IEEE illegal — the walk's `Four` has no x bit there, so nothing refuses)
* the known bits of a kept x fold (e2a `localparam logic [31:0] L = ((X & 32'hFFFF0000) \| (('1 + 1'b1) >> 20));` PRE 4096, iverilog and verilator `xxxx0000`; e2b, the `int` twin, PRE 4096, iverilog and sv2v 0)
* Q-XFALLBACK's lens witnesses `, X16 = `16'd1 % (16'hFFFF + 16'd1)`): an absorbed x beside a zero divisor or `**` base — the origins fire only over two known operands, so the region declines and the unlimited walk answers (ab1 `((((X & 16'h0) + 16'd5) / (16'd1 + 16'hFFFF)) + 16'd3` and ab2 `(((X & 16'h0) + ('1 + 1'b1)) ** -1) + 16'd3` into 16 bits: 3, iverilog, sv2v and verilator x)
* a zero divisor built by a replication, a self-determined position (lw8 `(16'd7 / ({2{16'hFFFF}} + 1'b1)) + 16'd3`: 3, all three x)
* the named fill-free divisor (dz2 `(16'd5 / (D + 16'hFFFF)) + 16'd3` at the instance with `D = 16'd1`, dz3 its local twin: 3, all three x)
* an untaken arm the walk declines on (a8 `1'b1 ? (X + 1): Q[20]` over a 16-bit `Q` into `int`: 2, iverilog 0, sv2v and verilator x)
* a 72-bit binder (b9 `logic [71:0] W = X + 1`: …02, iverilog and verilator all x, sv2v …02)
* a shifted-out x the fallback keeps (review N-5 d3_shl16shr16 `((X16 << 16) >> 16)` into 16 bits: 1, all three 0)

### `Q-PRIMCAST` — the region fold has no `int'` / `byte'` cast arm (`① F`)
* slot: after Q-XCORE: the same file, one at a time
* V′, §2 "Declined wide walk" — `fold_region` has no prim-cast arm (size and signing casts only), so a region holding `int'(…)` or `byte'(…)` declines and keeps the unlimited i64 walk's sign: `int'(NM) ^ 64'h0` over `NM = -8'sd2` gives `fffffffffffffffe` and `byte'(N200) + 16'd0` gives `ffc8` (iverilog, sv2v and verilator `00000000fffffffe`, `00c8`; row 48 = review r1 q9_dww), and `byte'(260)` declines at the core alone
* fix: §4.5.562's design, the arm opted in per consumer with the consumer's own context and never in the shared walk (§4.5.562 was reverted after three blocking rounds, each a lane folding without its context: all-x at the bitwise, widen and work-cap sites, a class-field `fold_init` lane, a generate-scope real shadow, `{byte'(-1){1'b1}}` accepted)
* census every `fold_region` caller first
* a region holding a real-typed leaf (as Q-XFALLBACK: the binding, never the keyword) keeps PRE's route (row 48 r4: `parameter PX = 1.5;` with `int'(PX * 3) + byte'(200)` stays PRE's -51, all three; r3: `int'(((1.5 < 2) + 2) / 2)` stays PRE's 2 — iverilog, sv2v and verilator 1: the unlimited walk's cast arm `const_fn.rs:752` hands the operand to the real evaluator, which folds it whole in f64; Q-REALSPLIT, the real hand-off, parked behind row 74 — and `int'(1.5 * 3) + byte'(200)` stays -51, all three)
* parameter values row 33's lens read: c01187 `logic [64:0] LP = longint'(8'shFF)` PRE 0ffffffffffffffff, oracles 1ffffffffffffffff
* c00138 `{4{8'sd127}} ^ shortint'(L)` PRE 180808080, oracles 07f7f8080
* c00413 `$dimensions(N4) < SN ^ 2'sb11` PRE f, oracles 3, no cast in the last, this row's census reads it
* PRE 79814020 and main's e0888973 alike
* exit: the two cells above at the ≤64-bit binders, `byte'(260)` in the interpreter (with row 76) and as a width (`$bits`: Q-BITSTYPE, parked behind row 74)
* must not move: §4.5.562's round cells, the 999 agreeing parity cells, the 3,059 cells
* pre-existing

### `Q-2STINVSEL` — an invalid select of a 2-state variable reads x, not 0 (`①`)
* slot: independent of Q-WITHREAL: no value dependency, and its select / eval touch set meets only Q-WITHREAL's parked r2 patch, which its resume re-grounds
* slot: before Q-TPCARRIER
* an invalid select of a 2-state VARIABLE reads x where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12351–12353) reads 0: `bit [15:8] vb = 8'hA5;` `vb[0]` x, `int iv = 5;` `iv[40]` x, `vb[ix]` (`ix = 3'b0x1`) x
* verilator 5.052 `0 0 0`
* iverilog 13.0 `x`, self-contradictory (the same `bit` variable assigned `8'b1x0z_x1x0` stores `10000100`, `$isunknown` 0, `b[8]` x)
* sv2v makes `bit` 4-state
* fix area: select lowering / sim-engine eval
* PRE `local run log` 56e6bdf2
* a door into Q-TPCARRIER
* the parameter twin is Q-PARAM2STATE's 2-state half
* silent-wrong, pre-existing

### `Q-TIMELITCONST` — a time literal in an integral constant folds as an integer (`①`)
* slot: after Q-REALSPLIT, row 48's real hand-off, parked behind row 74
* slot: the slot is kept while it waits
* a time literal in an integral constant expression folds as an integer in the module's time unit (`elaborate/src/const_fn.rs:163`, `const_eval_in_scope`'s `TimeLit` arm), where IEEE 1800-2017 §5.8 (ieee1800-2017.txt:3126–3127) reads it as a realtime value scaled to the current time unit, which makes its operator real (§11.8.2,:12689–12691; a relational operator compares two reals, §11.4.4,:11660) and an x / z bit of the other operand 0 on the conversion (§6.12.2,:4398–4399): `logic [((1ns < 4'bx) + 1):0] d;` PRE `$bits(d)` = 1 (the integer fold reads x and the bound takes the one-bit default) where iverilog 13.0, sv2v → iverilog and verilator 5.052 give 2, with no timescale and under a 1ns/1ns timescale alike
* a literal finer than the module unit declines: under a 1s/1s timescale `[(1ns + 1):0]` PRE 1, iverilog = sv2v → iverilog 2 (verilator: "Value too wide for 32-bits")
* not a witness: with no timescale `[(1ns + 1):0]` PRE 3 against iverilog's 2 is the default unit, implementation-specific (§3.14.2.3, ieee1800-2017.txt:2339; vita 1 ns, iverilog 1 s): under a 1ns/1ns timescale iverilog gives 3
* `[(2s * 4'bx):0]` all three n=1 = PRE (the default)
* §2 "A time literal in an inline region folds at 64 bits" reads the same leaf
* PRE 9d60771d (plan 3 tl01–tl06), 01cac4b3 (re-order probe tu03, tu04)
* row 48 r3, under a 1ns/1ns timescale: `localparam int T1 = 2ns / 4;` PRE 0 and `(3ns / 2) > 1` PRE 0 where iverilog and verilator give 1 (sv2v → iverilog 0)
* the fix must not hand the literal to today's real evaluator, which folds a region that mentions a real whole in f64 (`((1.0 < 2) + 2) / 2` is 2, all three 1), so `((1ns < 2) + 2) / 2`, 1 today on all four, would turn wrong
* review r3 (R3-F6), other timescales: under 1ps/1ps `3ns / 2000`, `(3ns / 2000) > 1` and `2500ps / 1000` PRE 1, 0, 2 where iverilog and verilator give 2, 1, 3 (sv2v → iverilog 0, 0, 0: not an oracle for a time literal), under 1ns/1ps `2ns / 4` and `(2ns / 4) > 0` PRE 0, 0 (1, 1) and `1500ps * 2` E3009 (3)
* row 48 r4: an untyped `parameter PT = 3ns / 2;` binds the integral 1 (`PT * 2` 2, a `localparam real` copy 1.000; iverilog and verilator 3, 1.500: §5.8 realtime, §6.20.2 real)
* row 33 r1: a package parameter's time literal binds at the wrong unit, a plain program: `` `timescale 1ns/1ps `` with `package p; parameter time T = 3ns; endpackage` and `#T` (v_td) `R 3000000`, verilator 3000
* `$display("%0d", T)` for 1ns (v_t) `R 1000`, verilator and iverilog `R 1`, sv2v `R 0`
* the module form is right (v_tm)
* local run log
* the units of scopes hang on it (R10-75): a design that uses a time literal as a value in a package, an interface or a class gives none of them a unit of its own (`elaborate/src/time_unit.rs`, `scopes_use_time_literals`), so there a delay or `$time` in a package's or an interface's routine counts in the caller's unit too (Q-PKGDLYSCALE's face, closed for every other design), and a static routine of a package keeps one set of variables per unit of its callers (§2 `caller-unit-static-copies`). The rule goes when the literal is a real
* history: tried in batch 10 (a time literal in a constant folded as a real in the unit of its scope), withdrawn there (R10-72, R10-73): its reviews kept finding readers that lost a right answer of the released build

### `Q-IDXVALUE` — a select offset's value is read four different ways (`①`)
* slot: row 29's full form waits on it
* slot: `packed.rs`: file-overlap check at start, lane 2's Q-TPCARRIER edits it
* CLASS — a select offset's VALUE is read four ways: the store by value in the signed `i32` domain (`offset_of_index_value`, `sim-engine/src/eval/mod.rs:162`), the read path as `to_u64` → `i64::try_from` (`eval/binops.rs:705` `eval_select`; `native_eval/exec_vm.rs:603` and `:749`), the `[N:0]` seal as an UNSIGNED 32-bit carrier (`extend_to`, `elaborate/src/packed.rs:224`, from `seal_narrow_signed_index` `:1382`), and `Value::to_i128_signed` (`value.rs:509`), which drops a negative signed value of 129 bits or more and reads a positive one with bit 127 set as negative (`:513-514`).
* Cells: P1 `longint k = -1; rd = q[k +: 2]` reads `rd=xx` where iverilog = sv2v `1x` (the write is right)
* N2a `$signed(64'hFFFF_FFFF_FFFF_FFFF) +: 2` / `65'sh1_FFFF_FFFF_FFFF_FFFF +: 2` read `xx`, iverilog `1x`
* P2 `logic signed [15:0] k = -1; r[k +: 2] = 2'b11;` writes nothing (`r=0000`, iverilog = sv2v `r=0001`; 8- and 31-bit `k`, `k = -2` with `+: 3`, and a constant narrow signed sum on a `[N:0]` net the same)
* N2b `129'sh1_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF` (-1) on `[3:0]` writes and reads nothing where IEEE 1800-2017 §11.5.1 writes bit 0 (x13 solo `zzzz`, n02_s200m2_solo `zzzz`, IEEE `zzz1`; the multi-driver check reads -1 as §5.7.1 does and refuses x12 / n01_s129m1_vs0 / n02_s200m2_vs0, real overlaps at bit 0)
* N-E2 `130'sh0_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF +: 2` (2^128 - 1) on `[3:0]` writes bit 0 (n03_s130pos_solo `S y=zzz1`, IEEE `zzzz`), procedurally too (n09 `r=0001`, IEEE `r=0000`)
* a constant `[m:l]` select whose bound is wider than 32 bits reads through the same reader (row 24's S1; PRE 9d60771d, every backend): an offset of -1 at 64 bits (`logic [7:0] v0; localparam longint L = 7; … v0[(L+1)-8:L-8]`) reads `xx` where a 32-bit `L`, IEEE 1800-2017 §11.5.1 and iverilog = sv2v read `0x`, as does a 63-bit signed bound (`localparam logic signed [62:0] L = 15;`, `vc[L:L+1]` on `logic [8:15] vc`: `xx`, iverilog = sv2v `0x`)
* an offset of 2^32 or more aliases modulo 2^32 (`eval_select`'s `src_idx as u32`): `logic [15:8] v8 = 8'hA5; localparam longint L = 64'sd4294967305; … v8[L:L-1]` reads `01` (bits 9:8) and `t8[M6:L6]` (M6 = 2^32+1, L6 = 2^32, `logic [7:0] t8`) reads `01`, where IEEE and iverilog = sv2v read `xx`, and a run-time `longint k = 64'sd4294967305; v8[k -: 2]` reads `01` (IEEE `xx`; iverilog = sv2v alias an indexed select too, and read `01` for the constant `v8[L -: 2]`, which vita reads `xx`)
* iverilog and sv2v refuse or mis-read every cell of 129 bits or more (`sorry: part selects straddling the start of signal`, a vvp syntax error), verilator refuses them (`Value too wide for 32-bits`)
* the member twin reads the same: `h.a[q]` (`logic [63:0] q = 64'd4294967305`, member `logic [15:8] a`) reads `0` like the plain `v[q]` (iverilog = sv2v `0`; IEEE x), PRE 9d60771d
* a narrow signed index that `seal_narrow_signed_index` (`packed.rs:1382`) hands over raw because it is not repeatable (a class field, a call) is read unsigned at its own width by a vector bit-select (row 29 r3 lens-sound F2; PRE 719e37d2, local run log): z01 `logic [15:0] v = 16'h8001; c.f = -4'sd1; r = v[c.f];` `R 1`, iverilog `R x` (verilator `R 1`)
* z03 `r = v[f4(-1)]` (`f4` returns `logic signed [3:0]`) `R 1`, iverilog = sv2v `R x`
* a write through it lands on element 1: z02_wh_vcf `logic [15:0][7:0] b; b[v[c.f]] = 8'hff;` `R 0000000000000000000000000000ff00` = verilator, iverilog `R 00000000000000000000000000000000` (IEEE 1800-2017 §11.5.1: v[-1] is x, §7.4.6: the write is ignored)
* z05 `logic [7:0] m [16]; m[v[f4(-1)]] = 8'hff;` `R 00 ff` = verilator, iverilog = sv2v `R 00 00`
* witness (2026-12-13, batch 8's boundary reviews; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): s07_class_field_fill (Q-SHAPE S1A's soundness review P-2): PRE `B xx fe` with E4002, iverilog = verilator `B 4e fe`; c06n_signed_sum_index (the differential lens's F-D2; `logic [7:0] mg [-3:2]`, `logic signed [3:0] k = -4'sd2`, `ii = -1`): `mg[k + 1]`, `mg[k + k]` PRE `Q3 xx xx` with E4002, iverilog `Q3 2f xx`, verilator `Q3 2f 00`; `mg[k + 32'sd1]` `Q4 xx` and `mg[k + ii]` `Q7 xx`, iverilog = verilator `Q4 2f`, `Q7 2d`; the same class in that lens's g15 (IS2, IS6), c06 (HI4) and c06m, and agy's d115

### `Q-VMSELSHIFT` — debug build panics on a select read partly below the vector (`①`)
* slot: after Q-IDXVALUE
* in a debug build, the native and VM select read panics on a read partly below the vector: `op_select` (`native_eval/exec_vm.rs:762` `sv >> si`) already tests `si >= 0`, but the offset reaches it as its residue modulo 2^32, so a read partly below the vector gets `si = 2^32 + (l + i)`, which passes `si >= 0` and `(si as u32) < src_w` and shifts by 64 or more (`attempt to shift right with overflow`)
* a release build is right only because Rust masks the shift amount (2^32 + k ≡ k mod 64): `logic [0:0] p; integer k = -1; rd2 = p[k +: 2];` panics (exit 101) on native and vm, interp prints `rd2=1x`, release `1x` on every backend = iverilog = sv2v
* a PRE debug build (d213ea53) panics the same on the plain forms and PRE's literal member forms (row 24 r4 lens cells c6/pl_assign `assign y = p[8:7]`, c6/pl_comb_arr `always_comb y = arr[1][9:6]`, c6/pl_ip_neg `v[i +: 4]` i = -2, c5/ps.comb, c5/ps.ff), while a slice of a signal base (`v[9:6]` in an initializer or `always_comb`) does not reach it
* the same family at `sim-engine` `binops.rs:722` `let src_idx = lsb + i` (attempt to add with overflow), debug only, PRE 719e37d2's debug build, release right: bare `logic [3:0][-6:-1] p; longint k = 64'sh8000000000000000; p[1][k -: 2]` exits 101, its array twin does not
* on an element of an array `logic [3:0][3:-2] q [2]; logic [63:0] k = 64'h7FFF_FFFF_FFFF_FFFE; q[1][1][k +: 3]` exits 101, release `xxx` = hand, its bare twin does not
* first: find where the offset loses its sign on the way to the select
* pre-existing

### `Q-STRSEL` — a string literal as a constant select bound or count is refused (`①`)
* slot: after Q-STRWIDTH and 74
* a string literal as a constant select bound, indexed width, replication count or lvalue width is E3009 (`a string literal has no integral constant value`) where IEEE 1800-2017 §5.9 reads it as an unsigned integer constant and iverilog = sv2v = verilator run it: s04 `wire [127:0] y; assign y["b":"a"] = a; assign y[97] = b;` (iverilog = sv2v `S y=zz1xzzz`)
* e01 `x[0 +: "\002"]` (`S r=00000010`), e02 `{"\002"{2'b10}}` (`S r=00001010`), e03 `x["\003":"\000"]` (`S r=1010`), e15 `x[0 +: "\001" + 1]` (`S r=00000010`), e18 `assign y[0 +: "\002"] = 2'b11;` (`S y=zzzzzz11`), e20 `r[1 +: "\002"] = 2'b11;` (`S r=00000110`)
* the width fold (`sim_ir::selfwidth::edge_bound_value`, `Leaves::Width`) refuses the leaf that the offset fold (`offset_value`) reads — the sim-ir unit test `offset_value_reads_a_string_literal_the_width_fold_does_not` pins that refusal and flips with this row
* pre-existing
* a declaration range bound `logic [("x"):0] d` declines to PRE's one-bit default (n=1, iverilog = sv2v = verilator 121; a Q-DECLSELBOUND witness)

### `Q-CAIDXFOLD` — a continuous assign to a non-logic array element refuses legal constant indexes (`①`)
* slot: after Q-IDXVALUE
* a continuous assignment to an element of an array that is not `logic` (`real`, `int`) at a LEGAL constant index is E3018 (``drives an element of variable `top.ra` at an index that is not a constant``) unless the index is a constant, `+` or `-` of constants: the gate's fold (`elaborate/src/const_eval.rs` `const_expr_u64`: `Const` / `Add` / `Sub`, read by `cont_var.rs`) is narrower than the store's (`sim_ir::selfwidth::offset_value`) and than IEEE 1800-2017 §11.2.1 (ieee1800-2017.txt:11299-11302: parameters, constant function calls and constant system function calls are constant): `ra[1'b1]` (D03) and `ra[64'd1]` (D04, Q18), iverilog = sv2v `S t=2 r1=0000000000000000`
* witness: `ra[-1]` of `real ra[-2:-1]` (Q12, iverilog = sv2v `S t=2 rm1=0000000000000000 rm2=3fe0000000000000`) or of `real ra[-1:0]` (q3b)
* witness: `ra[$clog2(4)-1]` (Q13), `ra[P*2-3]` (Q15, iverilog = sv2v `S t=10 bits=0000000000000000`), `ra[f(0)]` (Q17), `$clog2(2)-1` (q3d), `f(0)` (q3e), `P ? 0: 1` (q3j), `int'(0)` (q3l)
* witness: `int ia[-1:0]; assign #2 ia[-1] = a; assign #2 ia[0] = b;` (q3m: iverilog = sv2v = verilator `S t=5 i0=3 i1=5`)
* oracles: verilator runs the `real` cells without step (c) (`8000000000000000`)
* fix: the gate folds the index as the store does (one spelling) and keeps its every-element-once count
* status: over-refusal, loud
* status: pre-existing (PRE = BASE §4.5.626 = ENG-1c)
* source: r2 lens-sound N-4 (q3b q3d q3e q3j q3k q3l q3m)

### `Q-RS30FOLD` — the implicit read set's exact index fold has no arm for `/`, `%`, `&`, `$clog2` (`①`)
* symptom: the exact index fold of an implicit read set (`elaborate/src/read_set.rs` `exact_const`) has no arm for `/`, `%`, `&` or `$clog2`, so a write through such a constant genvar index covers nothing and a row-30 ping-pong indexed that way (`any[k/2]`, `any[k%2]`, `any[k&1]`, `any[$clog2(k+1)]`) still stops `VITA-F4016` at time 0 where iverilog and verilator give the value (`any=cc` / `any=3c`)
* status: pre-existing (PRE = POST)
* IEEE 1800-2017 §9.2.2.2.1 exception b
* fix: fold those operators exactly (division and modulo by a non-zero constant, `$clog2` of a known constant), the N36k / N36p controls guarding that an unfoldable write still covers nothing

### `Q-DAMEMBPART` — definite assignment counts a select with a named constant bound as partial (`②`)
* definite assignment counts a select write with a NAMED constant bound as a partial write: `localparam int P = 8; initial begin: b automatic logic [11:0] h; h[P+3:4] = 8'h2d; h[3:0] = 4'h5; $display("A bl h=%h", h); … end` (every bit written before the read) is E3009 "an `automatic` block-local `h` whose per-entry lifetime differs from static (an initializer, or a read before its first write) is unsupported in a procedural block …" with the note "definite-assignment for `h` stopped here: this assignment writes only PART of it (a select)" at `h[P+3:4]`, where sv2v → iverilog `A bl h=2d5` (iverilog `sorry: Overriding the default variable lifetime is not yet supported.`)
* witness: the literal twins run `2d5` (`h[11:4] = …`, and the member spelling `h.a[7:0] = …; h.s[3:0] = …;` on an automatic `h_t h`)
* cause: `elaborate/src/da/mod.rs:805` `const_index` reads a bound only as a plain decimal literal, so `const_bit_span_write` (`:770`) answers None for `P+3`
* evidence: PRE 9d60771d, every backend
* note: the named member spelling `h.a[P-1:0]` (row 24's E2002) meets the same rule once row 24 parses it
* status: loud

### `Q-COVSELDOM` — a coverpoint on a constant part-select gets the wrong bin domain width (`①`)
* symptom: a coverpoint on a constant part-select gets the wrong domain width: `logic [40:8] w; localparam bit [3:0] X = 4'd15; coverpoint w[X + 4'd12: 9]` after one sample of 0 reads `cov=1.5625` (one of 64 bins) where IEEE 1800-2017 §12.5 (`X + 4'd12` = 11 at its own width: `w[11:9]`, 8 auto bins) gives `12.5` (iverilog refuses the covergroup)
* evidence: PRE = r4 on native, vm and interp
* status: silent-wrong, pre-existing

### `Q-DECLSELBOUND` — a range bound from an x or reversed constant select takes a silent default (`①`)
* slot: after the rows its text names
* symptom: a declaration range bound whose constant select reads x, declines or is reversed takes a silent default instead of erroring (IEEE 1800-2017 §6.9.1, ieee1800-2017.txt:4258–4260: an x bound is illegal; §11.5.1: a reversed select is illegal): `localparam logic [15:8] VP = 8'hA5; localparam bit [2:0] C = 3'd7;` `logic [VP[C + 3'd1]:0] d;` PRE `$bits(d)` = 1 (iverilog 1, sv2v x), as a localparam's range `$bits` = 32, as an unpacked dimension `$size` = x
* witness: `localparam logic [15:8] va = 8'hA5; logic [va[C3+3'd2: C3+3'd1]:0] d;` (C3 = 3'd7 → `va[1:0]`, all x) PRE `$bits(d)` = 1 (iverilog 1 too; no oracle disqualifies)
* witness: reversed (`logic d [va[C3+3'd1: C3+3'd2]:0]`, `va[0:1]`) PRE `$size(d)` `y=x`, iverilog `Part select va[0:1] is out of order.`
* witness: the member twin `logic [P.a[~N]:0] d` (N = 4'd7, IEEE 2) PRE 1 (Q-MEMBSRC's in-member read answers it)
* cause: the sink = `elaborate/src/const_eval.rs:974` `check_const_range_bound`'s silent fall-through at `packed.rs:191`, `params.rs:1696`, `array_geom.rs:312`, `:586`, plus any no-check `const_range_bound_fold` caller its census finds
* evidence: measured (Q-MEMBSRC re-plan probe): 22 cells silent → loud (12 plain, 10 member: Q-MEMBSRC makes those 10 right), 0 bounds on the 26 elaborating real designs + 15 corpus workloads (their only 2 select bounds, verilog-axi `M_ISSUE[n*32 +: 32]`, fold)
* witness: a declined literal-only bound takes the default where the value is legal (`logic [((1'bx ? 4'sb1000: 8'sb0000_1000) + 8'd0):0] d;` PRE 1, iverilog = sv2v = verilator 9; `[(((4'sbx000 & 8'sb1111_0000) == 8'd0) + 1):0]` PRE 1, all three 3; plan 3 h01 h02 h04 h05 q02 z11 v02 v03 e01 e02 e04 e07 e12) and where IEEE makes it illegal (plan 3 q03 q04 q06 h03 h07, PRE 1)
* scope: the masked-x subset Q-XFALLBACK (§4.5.632) left at the default: 80 bound cells whose x the width-aware walk does not carry across a self-determined position (eq, lnot, cat, condx, shc, x × the 16 bound consumers; IEEE illegal, iverilog 1 bit, verilator refuses; local run log), absorbed-through-self-determined bounds (land0, lor1, or1, condeq) and the 1powx / condne / condeq pair bounds (PRE 1 bit) — first slice: per-bit truth and equality over `CFold::Four` and a tri-state concatenation
* scope: an instance-array range, which is not a `check_const_range_bound` sink (Q-XFALLBACK lens bk18b: `sub u[((16'd1 % ('1 + 1'b1)) + 1):0];` builds `u[2:0]`, PRE = §4.5.632, the range is x)
* witness: and g1, a 65-bit region neither walk folds (`logic [((65'd1 % (65'h0FFFFFFFFFFFFFFFF + 65'd1)) + 1): 0] d;` PRE 1, iverilog, sv2v and verilator 3; pinned KNOWN-WRONG)
* PARKED 2026-10-28 after three review rounds on the value-producer axis, nothing landed, PRE keeps the one-bit default: a bound claim trusts a value vita computes, and each arm rested on a producer with a known silent defect — r1 RC-A (a type parameter's stand-in invents a direction: false reversed claims)
* record: r2 F1, the type-parameter stand-down missing generate-block, program, package and routine-local type parameters (`if (1) begin: g parameter type T = logic [0:7]; localparam T VT = 8'h01; logic [VT[0:3]:0] d; end` PRE n=1 = iverilog = sv2v = verilator, r2 E3009; Q-TPCARRIER), and F3, an md parameter element select read at the widened index (Q-MDPARAMIDXSELF)
* record: plan 3 T1, a time literal folded as an integer (`[((1ns < 4'bx) + 1):0]` all three n=2, r2 E3009; Q-TIMELITCONST), and T2, an unsized x-led literal zero-padded (`[(('hx0 === 64'hxxxxxxxx_xxxxxxx0) ? 4'd1: 4'bx):0]` all three n=2, r2 E3009; Q-UNSZXPAD)
* re-entry: re-plan from a certified-producer positive set on the tree after those four
* first slice N0' (every leaf a sized, unbased-decimal, fill or digit-led unsized literal; an x bit carried only through value-exact operators; no reversed claim: 188 claims where r2 made 437, FALSE 0 on 2,480 cells, no corpus or real-design move; it excludes all four producers by construction)

### `Q-USZGEOM` — an unpacked dimension with a declined bound gets size and storage from two folds (`①`)
* slot: after Q-DECLSELBOUND
* symptom: an unpacked dimension whose bound the declaration route declines gets `$size` from one fold and storage from another: `localparam logic [7:0] U = 8'h0C; logic [3:0] arr [0:(U inside {4'b1?00})+2];` `arr[3] = 4'h9; arr[0] = 4'h5;` PRE `asz=4 a3=x a0=5` + E4002, sv2v = verilator `asz=4 a3=9 a0=5` (iverilog: `inside` unsupported)
* witness: local run log p3 / p7 `_ad` runs cells (13)
* evidence: PRE 9d60771d
* status: silent-wrong, pre-existing

### `Q-PSELOOR` — a part-select partly below the net's low bit is refused, not written in range (`①`)
* slot: after the fold-parity rows
* symptom: a constant part-select whose bounds are in the declared order but partly below the net's low bit is E3009 (`part-select bounds [msb:lsb] ascend but the net is descending`): i02 `wire [3:0] y; assign y[5:-2] = a;` and e04 `assign y[0:-1] = a;` beside `assign y[0] = b;` (PRE = R4 = r5)
* oracles: IEEE 1800-2017 §11.5.1 writes the in-range bits of such a select (iverilog and sv2v: `sorry: part selects straddling the start of signal`; the indexed twin `y[0 -: 2]` reaches the multi-driver check, E3001)
* status: pre-existing

### `5` — every `case` form in a constant function is refused (`②`)
* slot: after rows 1–4
* symptom: §3.b `const-fn-case` — every `case` form in a constant function is E3009 where both oracles fold (probe p2)
* fix: after rows 1–4: a `Stmt::Case` arm in `exec_const_stmt` that sizes the case expression and every item once (METHOD) and obeys the 4-state rule (§2 🆕 AE), then census the newly folded consumers against their plain-`if` twins

### `Q-ZEROREPL` — the zero-count replication rule admits illegal shapes and refuses legal ones (`①`)
* slot: its string half lands in row 74 with Q-NESTCAT
* the run-time zero-count rule (IEEE 1800-2017 §11.4.12.1: a zero replication is legal only as a direct operand of a concatenation that has an operand of positive size; `elaborate/src/expr_main.rs`, the packed `Concat` arm) admits a zero part without the positive-operand test: `r = {{0{8'h41}}}` runs (`[] 0`) and IEEE's illegal `{{{0{8'h41}}}, 8'h42}` is `0042` at exit 0, where verilator 5.052 reports ZEROREPL and iverilog 13.0 refuses (Q-NESTCAT r2 lens-sound F3 s1a s1b2; row 40 plan r_alone `45c`, r_allzero `000`; §2 "A zero-count replication nested inside a concatenation")
* symptom: and it refuses two legal shapes: a parenthesised zero part `{a, ({0{8'h41}})}` (F4 s1p s1q; neither zero grant looks through parentheses, Z09 `{s, ({0{8'h41}})}`) and a zero part in a packed replication's value list `{2{8'h61, {0{8'h41}}}}` (F5 s1l), E3009 where iverilog 13.0 = sv2v = verilator 5.052 give a value (`6161`; row 40 plan x_paren, r_body, b_unpalone_z, b_unpbody_z)
* scope: the run-time width walkers answer the same rule
* note: the negative-count message cites §11.4.12.2
* evidence: PRE 3e541d67
* symptom: the string route has no zero grant: `r = {a, {0{8'h41}}}` (a = "a") is E3009 "a replication count of zero is only legal as a direct operand of a concatenation (IEEE §11.4.12.1)", iverilog 13.0 = sv2v = verilator 5.052 `Z7 [a] 1`
* note: that half lands with Q-NESTCAT in row 74, after the cast, select and `wait` consumers (Q-NESTCAT r2b's grant moved C01, K01 and K05 from E3009 to wrong values), and Q-NESTCAT needs it (r1 without it: `r = {{a}, {0{8'h41}}}` `[a] 1` = all three → E3009; n12 n13 n15 t14 → E3009)

### `Q-PKRDLSB` — a part-select of a non-zero-LSB packed element of an array word reads wrong bits (`①` · state: `PARKED`)
* slot: PARKED 2026-11-02 behind Q-IDXVALUE
* slot: the slot is kept while parked
* slot: recommended high: a literal-index read of legal code
* slot: row 29's read half, its r1–r3 read twin answered it
* symptom: an element-then-part-select READ of a non-zero-LSB packed element of an unpacked-array word reads the wrong bits, at literal indices too: `logic [3:0][5:2] q [2]; logic [3:0][9:2] w [2];` (q[1] = 16'h4321, w[1] = 32'h44332211) `q[1][1][4:3]` `w[1][1][9:4]` print `R X x2` on PRE 719e37d2, iverilog 13.0 = sv2v = verilator 5.052 `R 1 08` (= hand)
* pins: the bare packed `p[1][4:3]` and the LSB-0 `z[1][1][3:2]` are right
* the row 29 r3 lens-diff N1 reads are this row: G_div_R2 `rr = cR2[i32 / -2][1][1][9:4]` `R x0`, iverilog = sv2v = verilator `R 08` (its literal twin `cR2[2][1][1][9:4]` `R x2`, iverilog `R 08`; the index half is Q-IDXSIGNCTX), G_div_RX `cRX[i32 / -2][1][9:4]` on `[-8:7]` `R x8`, iverilog = sv2v `R 2a` (literal twin `R xa`, iverilog `R 2a`), r_k11 `r = cR[1][k.f][4:3]` (k.f = 1) `R X`, verilator `R 1` (literal twin `cR[1][1][4:3]` `R X`, iverilog `R 1`), u0r_q06 `cQ[k.f + 4'sd2][1][4:3]` and u0r_q10 `cQ[k.f][1][4:3]` `R X`, iverilog = verilator `R 1`
* evidence: row 29 r1–r3 read them right (r3 lens-diff n1 MOVED_VALUE 23), r3 fell back to these bytes where its twin declined
* IEEE 1800-2017 §11.5.1
* fix: the read twin of row 29 (`packed_elem_resid`, local run log) for an index the seal leaves exact, a literal first
* status: silent-wrong, pre-existing
* status: PARKED 2026-11-02 behind Q-IDXVALUE (slot kept): three rounds, three BLOCKINGs on the select's own index: F-1 u33 on a non-zero lo
* record: r1's F-A F-B F1 F2
* r2's F-W (a `with` reduction admitted and read at the element width) + r2's F1 (an outer or word dimension whose bound is past `i32` reads modulo 2^32).
* The root is shared and pre-existing: the engine reads an offset modulo 2^32 and the normalization runs at 32 bits, so a consumer must prove exactness per read
* REPLAN's predicate held on 4.8 M model reads, D1, rr and rr3, and F-W broke premise 1 (REPLAN §9: `canonical_self_width` gives the engine's width on every producer) and r2's F1 broke E4 (REPLAN §2: both leaf bounds in `i32`, which tests the leaf and no other dimension).

### `Q-CMPIDXTWICE` — a compound assignment evaluates its lvalue's index expression twice (`①`)
* symptom: a compound assignment / `++` / `--` evaluates the lvalue's index expression twice: the parser desugars `lv op= e` to `lv = lv op e` (`hdl-parser/src/stmt.rs` `try_compound_assign`), so `b[f] += 14'h1` with a side-effecting `f` calls it twice: h17a (`logic [3:0][15:2] b`) PRE 719e37d2 `R 00000010000000 n=2`, iverilog 13.0 = verilator 5.052 `R 00000000004000 n=1`, sv2v `n=2` by the same textual rewrite
* witness: h17b `m[f][9:4] += 6'h1` PRE `R 0000 0000 0004 0000 n=2` = sv2v = verilator (iverilog aborts: `Assertion failed: (size_ == that.size_)`)
* witness: h17c `v[f*14 + 2 +: 6] += 6'h1` PRE `R 00000040000000 n=2` = sv2v = verilator, iverilog `R 00000000010000 n=1`
* IEEE 1800-2017 §11.4.1 (ieee1800-2017.txt:11512–11513) "any left-hand index expression is only evaluated once"
* note: row 29 r1–r3 excluded such a statement (h05, PRE E3009)
* fix: hoist a non-inert lvalue index into a temp before the desugar
* status: silent-wrong, pre-existing

### `Q-IDX64TRUNC` — an unpacked word index wider than 32 bits is truncated to its low bits (`①`)
* symptom: an unpacked word index wider than 32 bits is truncated to its low 32 bits: `logic [1:0][15:2] a [2]; logic [13:0] m [2]; logic [7:0] u [2];` with `li = 64'h1_0000_0001`, `lj = 33'h1_0000_0001`: `a[li] = '1; m[li][9:4] = 6'h3f; u[lj] = 8'hff;` print `R fffffff 0000000 03f0 0000 ff 00` (element 1 written) on PRE 719e37d2 = iverilog 13.0 = sv2v → iverilog (w1), where IEEE 1800-2017 §7.4.6 ignores an out-of-range write (oracle divergence in PROBE_CATALOG)
* witness: row 29's reach: h3a `cU[u64][1][4:3]` (u64 = 64'h1_0000_0002, PRE E3009) writes element 2 on r2 / r3 and all three oracles
* witness: the DF1 matrix's u33 / u64 rows are this class
* fix: compare the full-width index against the bounds before narrowing
* status: silent-wrong by hand, pre-existing

### `Q-SELNORM` — select-index normalization: unsealed narrow calls and bounds clamped at i32 (`①`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* slot: `packed.rs`: file-overlap check at start
* one funnel, the normalization of a select index (`elaborate/src/packed.rs`), two clauses Q-PKRDLSB's re-plan raised, no page or corpus line (all 77 decls innermost LSB 0, REPLAN §11): Q-SEALCALL — a narrow unsigned index the seal cannot prove is left in the 32-bit context (32 bits and more have no such context): `sealed_signed_index` (`packed.rs:1398`) returns None when `expr_provably_unsigned` is false, which it is for a call, a shaped hierarchical name and an array reduction, though `canonical_self_width` calls them unsigned, so `norm_sub_k` emits `Sub(raw, k)` and a 4-bit `f(a) + f(b)` adds at 32 bits: `logic [3:0][31:28] p; p[1][(f(a) + f(b)) +: 2]` a = b = 15 `R a 11` on PRE 719e37d2 = sv2v = verilator, iverilog `R a xx` = hand (self-determined 14; local run log), bare twin of local run log s1a, s1u a01 a06 a07 a09 u01-u17
* note: a bare narrow call or name reads right there, so width alone cannot tell it from a composite (48 `fn(k)` rows of family e, h_nar_m7, local run log)
* note: §2 "Call index unsealed" is the same seal
* scope: Q-BOUNDI32 — a declared bound past `i32` is clamped where it is subtracted: `norm_offset_for_range` (`packed.rs:1657`) `lo.min(i32::MAX)`, `hi.clamp(..)`, the net twin (`norm_offset_for_net`, `:1564`) the same, so `logic [3:0][2147483651:2147483648] p; p[1][2147483647 +: 1]` `R a 0` on PRE 719e37d2 = iverilog = sv2v, verilator `R a 1`, hand x
* note: reach in real RTL ~0
* status: both pre-existing
* note: Q-PKRDLSB's re-derivation needs no E1 once Q-SEALCALL seals what `canonical_self_width` calls unsigned, no E4 on the leaf once Q-BOUNDI32 carries a bound past `i32`
* source: r2 lens-diff D4

### `Q-SELNEIGH` — neighbours of the element select: odd index kinds, generate `let`, class scope (`①`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* scope: neighbours of the element select that Q-PKRDLSB's plan and design review raised, no page or corpus line
* every text below is PRE 719e37d2 re-measured 2026-11-02, and a `q[..][1][m:l]` value in it is Q-PKRDLSB's raw read: Q-PARENBASE — a part-select of a parenthesized element is accepted, W2004 and a value: `logic [3:0][5:2] q [2]; (q[1][1])[4:3]` (q[1] = 16'h4321) `R 0 x0`, sv2v `R 0 01`, iverilog `f_paren_base.sv:6: syntax error`, verilator `syntax error, unexpected '[', expecting ')' or ','`
* fix: first: decide refuse or read, then the raw path's normalization
* symptom: Q-HANDLEIDX — a class handle as an index is accepted, silent on illegal source: `class C; endclass C h; q[h][1][4:3]` `R 0 x0`, iverilog `kd_handle.sv:7: Error: Class/null r-value not allowed in this context.`, sv2v a parse error, verilator `Expected numeric type, but got a 'class{}C' data type`
* fix: first: the check a real variable already meets (E3009 `a select index / bound / size must be integral, not real`, `elaborate/src/packed.rs:314`, `:339`)
* symptom: Q-REALPIDX — a real parameter as an index passes that check: `logic [3:0][9:6] q [0:15]; parameter real RP = 1.0;` `q[RP][1]` `R 0 1101`, `q[RP][1][8:7]` `R 1 xx`, verilator `R 0 1101` `R 1 10`, iverilog and sv2v crash (`Assertion failed: (0), function ivl_expr_signal, file t-dll-api.cc, line 705.`), a real VARIABLE is E3009
* fix: first: read the parameter's type in that check, then the conversion
* symptom: Q-STRPIDX — a string parameter as an index reads as its bytes: `parameter string SP = "\001";` `q[SP][1]` `R 0 1101`, `q[SP][1][8:7]` `R 1 xx`, iverilog = sv2v `R 0 1101` `R 1 10`, verilator `Expected numeric type, but got a 'string' data type`
* fix: first: decide whether a string index is legal here
* symptom: Q-LETGENIGN — a `let` declared in a generate block is ignored by name lookup where an outer variable has the name: `logic [7:0] k = 1; generate if (1) begin: g let k = 64'h1_0000_0001; initial #2 $display("R 2 %0d %b %b", k, q[k][1], q[k][1][8:7]); end endgenerate` (l_let_tw, b_let) `R 2 1 1101 xx`, hand `R 2 4294967297 xxxx xx`
* oracles: iverilog `sorry: let declarations (k) are not currently supported.`, sv2v a parse error, verilator `Found definition of 'k' as a VAR but expected a task/function`: by hand only
* note: §3's `let` over an outer parameter is the constant twin
* fix: first: the scope `let` registers in
* status: silent-wrong

### `Q-HIERBITS` — `$bits` of a hierarchical name lowers as a provisional constant, patched late (`①`)
* purpose: `$bits` of a hierarchical name lowers as the Signal placeholder with a leaf shape that a hierarchical parameter (`u.P`) already takes, so no lowering-time fold can read a provisional value (IEEE 1800-2017 §20.6.2)
* why: no goal; the root of §2 bits-hier-placeholder's silent wrong values (a case label, a replication, index sealing, and face 2's select stores and reads) and of the stale write view that §5.2 Q-WEXTPOS stands down on; trigger: a design of the set that spells `$bits` of a hierarchical name in an IR position
* needs: —
* readers: Q-WEXTPOS (its stand-down is deleted when this lands)
* state: OPEN (2026-11-17)
* record: as filed below; superseded order lines are kept for the record
* the root): `lower_bits_fold` (`expr_special.rs`) lowers `$bits(u.X)` to a provisional `Const` 32 kept in `undecided_placeholders`, which `resolve_deferred_hier_bits` (`hier_defer/bits.rs`) patches in place in the end phase; a reader that folds it before then (`norm_sub_k`, `norm_k_sub` in `packed.rs`, `const_bound` in `arrays/pattern.rs`, a case label, a replication count, index sealing) keeps the 32; lowered as `u.P` is (a Signal placeholder with `HierLeafShape { 32, signed }`; w10 right and quiet), no reader can fold it
* blast radius: every design with a hierarchical `$bits` in an IR position, many through interface members that take the local path (PLAN.txt (P)); a census of the placeholder's value readers comes first (the §2 entry's fix line)
* when it lands: face 2's cells are right (§2 bits-hier-placeholder), a design of the lens-sound a1 shape gets its decided extent (a4 becomes loud under Q-MDRVMIX's rule), and Q-WEXTPOS's flag has no producer, so its stand-down is deleted
* note: §5.2 75 (DH, the deferred hierarchical reference funnel) takes the `$bits(u.X)` placeholder only if its census shows the same producer (75.md); this row is that placeholder alone
* source: local run log parts 1 and 3, premise/REPORT.txt K5, K9; §2 bits-hier-placeholder
* note (2026-11-20, batch 6): Q-WEXTPOS's stand-down flag is built in batch 6 (adf7656e, `WextRecords::provisional`; on main since batch 6 landed, §4.5.655), design-wide by design (Q-WEXTPOS.md, NB-1); the line above's "loud under Q-MDRVMIX's rule" waits on that row, parked again 2026-11-20 behind §5.2 Q-SCOPEBIND

### `Q-PARSEFOLD` — parse-time constant readers fold without IEEE context: one fold home (structural) (`①` · state: `filed`)
* the parse-time constant readers of `hdl-parser` (63 census rows; 54 in 11 families: declared dims, parameter values, enum labels, packed-struct member selects, member-array indices, multi-dimensional packed selects, generate indices, next / prev steps, array-query dimensions, class specialization arguments, pattern defaults) fold sub-expressions in private lanes (`const_lit` Decimal-only, `try_const_index` i64, `lit_u32`, `plain_int` / `plain_dec`, `literal_element`, `index_literal`, `const_lit_enum`, `arg_render` spelling) and map them with ad-hoc rules (`low_u32_clamped`, `rem_euclid`, one-sided `md_select_desc`); the respell builders embed self-determined trees into 32-bit offset arithmetic; only `try_const_index_w` follows §11.6.1 / §11.8.1
* census: c-ENUM plan 3's reader table (two methods; agy's 58 rows all matched; local run log)
* fix (c-ENUM plan 3 option A): one home `Parser::fold_ctx(e, FoldCtx{SelfDet | Assign{w, signed} | Cast{w, signed}}) -> Option<ConstVal{pat, w, signed}>` on the cw two-step; IEEE domain helpers in `range_rules` (bit / part select in / partial / out / reversed per §11.5.1, `int unsigned` step per §10.8, replication count); every row routed; embeds take the folded typed index
* first readers: §2 `enum-step-negative`, `member-psel-decimal-oob`, `md-param-index-sized-arith`, `enum-label-wrong-size`, `md-param-reversed-sized-select`; c-ENUM plan 3's NOT PROMISED constant-position typing (e16 L1 L2, e16c, p2e); plan 2's 10 user-sized refusals (r01_h r02_h r03_h r03b_h r06_h r07_h r08_h r08b_h r14b_h r15b_h)
* twin: `Q-LITLANE` (elaborate `const_eval_u32`, the same root on the elaborate side); overlaps rows 23 (op sets), 24 (`struct_sel.rs:724` / `877` / `915`), 46
* estimate 42-56 h for the row (c-ENUM plan 3, section 6) plus its boundary census of refusal → value moves (c-ENUM's premise round 2 counted sweep R1 54 / R2 26 / R3 3 / R4 11 / REFUSE_INDEX 3 units, rcells 132 lines)
* owner (2026-12-13): c-ENUM (§5.2 Q-SHAPE's cure row for enum methods, §2 enum-method-width) failed three consecutive premise rounds on one class, parse-time constant readers that fold without IEEE context, and is parked on this row; filed as a structural row; its chain position is OPEN, decided at batch 9's entry; filing alone starts nothing (O8)

### `c-ARRQUERY` — array queries and `$bits` over a parameter's packed dimensions fold at a wrong width (`①` · state: `next`)
* cure row (owner, 2026-12-12: c-ENUM, c-ARRQUERY and c-PASTLET now; about 6 h), outside §5.2 Q-SHAPE; Q-SHAPE's plan 3 witnesses (batch 7's binary; each pinned in Q-SHAPE's home lane, PRE == POST at batch 8's boundary):
* g10_md_left_query (`$left` on a multi-dimensional packed parameter, `hdl-ast/src/range_rules.rs:799`): PRE `A bl=2 l=1`, verilator 5.054 `A bl=32 l=1`, iverilog 13.0 `t.sv:5: sorry: packed array parameters are not supported yet.`
* g11_md_left_high_bound_param (a bound from a typed localparam, `range_rules.rs:799-802`): PRE `A bl=2 bh=32 h=1`, verilator `A bl=32 bh=32 h=1`, iverilog the same sorry
* g12_bits_typedef_param_fold (`$bits` folding `[N-1:0]` to N, `range_rules.rs:830`): PRE `A bt=8 bbt=4`, iverilog = verilator `A bt=8 bbt=32`
* not started: c-ENUM, the first of the three, is parked on `Q-PARSEFOLD` above (owner, 2026-12-13); this row's order against it is the owner's

## K4 — Scope and binding of names (18)

### `Q-CLSRET` — a class-typed function return is treated as one bit (`① S`)
* slot: with the T′ rows
* a class-typed function / method return is one bit: `function C getc(int k)` records range None, `ParamType::Implicit` (`hdl-parser/src/functask.rs` `parse_function_def`, the typedef arm; `FunctionDef` has no class return type), so `$bits(getc(0))` is 1, `h = getc(1); h.v` reads X (verilator 5.052 20), `%0d` of the calls `1 0 1`, `h == b` after `h = b.self_` is 0 (verilator 1), `a.next.v` is 0 (verilator 33)
* silent-wrong
* consumer: P-PCTU's call proxy (§4.5.630: `%u` / `%z` of a call declared without a return range is E3009, so 8 legal one-bit returns are loud until this row)
* source: P-PCTU r2 plan, § 13 Q3; cells local run log pcells h_fnw hs_self hs_next)

### `Q-PKGBLKLEAK` — a package routine's block-local writes the enclosing name (`①` ; closed in part, batch 10)
* a package routine's block-local writes the enclosing name: the module, `$unit` and interface lanes refuse the shape (block-local gate, E3009), `q::f` does not run that gate, and the interpreter's env is flat: j_pkg_in2s_seedw `logic [3:0] t; t = 4'd5; begin int t; end f = t;` `00000000`, all three `00000101`
* j_pkg_inf2s_after over a formal, `begin bit [3:0] a; end f = a;`, `00000000`, all three `00000010`
* sh_narrow_seed `logic [7:0] t = 8'hff; begin logic [3:0] t; end` then four bit writes, `00001111`, all three `11111111`
* sh_narrow_formal
* sh_b4w_nz_w_in `00000101`, all three `00001001`
* no seed read in any, so Q-AESINK's mark says nothing
* witness (Q-CONSTSELLSB park, local run log): in `package q`, `logic [3:0] t;` `t = 4'd1;` `begin logic [3:0] t; t = 4'hF; end` `f = t;`, `q::f(2)`: PRE rc 0 `V P=00001111`
  * oracles: iverilog and verilator `V P=00000001`
* its module twin c2_mod_shadow is refused, PRE rc 1 ``block-local `t` is referenced outside its `begin…end` block; vita cannot resolve this to the outer `t` yet (it would silently read the block-local)``; the control c2_pkg_noshadow_ctrl (the inner named `u`) prints `V P=00000001`, as both oracles
* note: Q-CONSTSELLSB's prototype record outlived such a block, where PRE prints both oracles' line (premise judge 2 F2, 9 cells; §5.2 Q-CONSTSELLSB, the park)
* note (structure review 2, 2026-11-16, local run log Q6 item 2): the frame-lifetime class with Q-CONSTSELLSB's F2, `bound/frame.rs:25` "L5 flat: one slot per name, a block declaration overwrites"; home BIND-2's per-local record (`frame.rs:89`), first reader Q-CONSTSELLSB
* closed in part (batch 10): a design that uses a routine whose block-local's name means something else in it too is elaborated a second time with every such local respelled (`elaborate/src/respell.rs`), and that one is the design's answer unless it has an error, a constant call in it lost the value it had, or a routine is in doubt; else today's answer stands, byte for byte. Functions, tasks and class methods, at run time and as constants. Pins: `cli/tests/block_local_leak.rs`
* OPEN, silent as before: an initializer that reads its own variable, as a constant or in a loop (`own_initializer`, `own_initializer_in_a_loop`; entry `const-fn-redecl-init-reads-prior`), or a later one (`two_names_one_declaration`; entry `block-local-init-reads-later-local`); a label or an escaped name of that spelling (`use_not_ruled`); more than 63 slots with a lifetime of its own (`slot_64`; entry `auto-local-slot64-static`); a design whose constant calls read an x (`x_elsewhere`); a constant call that loses its value at a cast to a keyword-based enum in the function's body (`begin int x; x = 2; end if (x == 2) return 5; return n + e_t'(x);`, `pk::h(6, 1)`: 5, both oracles 7), which the interpreter does not run; a twin that is refused: a nested block's range that names the package's own constant (`twin_is_refused`; the refusal is `pkg-text-open`, loud-promotions.md)
* OPEN as well, because the leak hides another defect there: a range or a select that is numbered `[N:0]` (entries `result-range`, `static-formal-range`, `pkg-const-range`, `overridable-type-param-range`; a select write in a constant call), a name that is looked up in the wrong scope (entries AF, `inlined-body-free-name`), a sign or a width of the interpreter (`unsigned-return-read-signed`, `const-fn-variable-past-64-bits`). Each repair of one of those takes its doubt out of `respell.rs`
* a class method: a block-local whose name is also a property, a formal, a local of the method or the method itself has a slot under its new name alone, so in a design that keeps the first elaboration it is refused or wrong as before (`class_*`)
* the block-local gate does not run in a package's body because it walks the bodies the module, `$unit` and interface lanes hand it; put on this path as an error it refuses 569 of the 1180 right cells of a 3441-cell grid, a refusal by binding 131 (local run log)
* fix: the lanes find a routine's variables by declaration (Q-RTNBIND); then `respell.rs`, its hooks and `lexscope::BodyDecls::block_leaks` go, the pins stay

### `2` — a routine imported into another package binds in the importer or the caller (`① F`)
* slot: in row 45
* symptom: §2 "Scoping" — a routine imported into another package binds in the importer or the caller (n_pkgimp `P=232`, c12 `L=9`, ifn_dflt `v=3`; oracles `P=8`, `L=3`, `v=8`)
* fix: first: record the origin at `elaborate_package`'s import arm (`imp.pkg`), then key §4.5.589's window, the interpreter's package tag and the default lane on it
* note: ships in row 45 with R26 (the program's B stage)

### `Q-CLKSHADOW` — clocking-name resolution misses generate and instance shadowing (`①`)
* slot: after 75
* clocking-name resolution under generate / instance shadowing: the lowering-time `cb.x` walk (`held.rs` `clk_refused_at`, the write / NBA / event / `$readmem` pre-checks) does not see a generate-local instance, interface or generate block named `cb` (its nets are bound later by the deferred hierarchical resolver) nor a generate-local clocking block (no alias), so a use meant for the inner object is refused naming the outer item (over-refusal: vl `S v=9`) or, for a non-refused outer item, reads or writes it (silent: SH_inst_write_gen_out_int vita `S v=9 t=9`, vl `S v=9 t=3`; CG_gen_cb_shadow `S v=WRONG`)
* symptom: an absolute upward `top.cb.s` from a child instance is a generic E3010 (vl `S v=ab`)
* IEEE 1800 §14.3, §23.6
* fix: bind clocking names in the scope model, not by a lowering-time walk
* source: ENG-1b r2 lens-sound N1 = lens-diff N3 (SH_inst_write_gen, SH_inst_nba_gen, SH_intf_write_gen, SH_genblk_write_gen, SH_inst_readmem_gen, SH_inst_write_gen_out, SH_inst_event_gen, F3_gen_local_cb_shadow, F3_gen_local_cb_shadow_rev), r2 lens-diff N5 (F3_upward_abs_from_child), r1 lens-sound N8 (CG_gen_cb_shadow), r2 lens-sound N7 (SH_inst_write_gen_out_int)

### `Q-CLSPARAMTYPE` — a class value-parameter override is not converted to the parameter's type (`①`)
* symptom: a class value-parameter override is not converted to the parameter's type and range: `class K #(parameter bit [2:0] KP = 3'd0) … K #(7) b;` prints `KP=7 bits=32 s2=9 s1=8` for `$bits(KP)`, `KP + 3'd2`, `KP + 3'd1`, where IEEE 1800-2017 §23.10 (ieee1800-2017.txt:33620–33629: an override is converted to the parameter's type and range) and verilator 5.052 give `bits=3 s2=1 s1=0` (= vita's `K #(3'd7)`)
* oracles: iverilog refuses the class
* cause: `hdl-parser/src/monomorph.rs:20` `subst_expr`
* evidence: PRE 9d60771d, every backend
* status: silent-wrong
* witness (2026-11-05, Q-DECLTYPE grounding g1/class_param_typed): the default is not converted either: `class C #(logic [3:0] W = 5'h1F); function int g; return W; endfunction endclass` `C # o;` `$display("R w=%0d", o.g);` PRE `R w=31` at exit 0, verilator `R w=15`, hand-IEEE 15 (§6.20.2, ieee1800-2017.txt:5101-5118: a typed, ranged value parameter takes its declared range), iverilog `t.sv:2: syntax error` `t.sv:2: error: Invalid module item.`, sv2v `` t.sv:2:3: Parse error: missing expected `endmodule` ``
* cause: `ClassParam` (`hdl-ast/src/lib.rs:216`) keeps a name and a default only, so the declared type sizes and signs neither the default nor an override
* note: Q-DECLTYPE's S12 leaves `ClassParam` without a type: this row records it with its first reader
* source: local run log G1, local run log P6
* face (2026-11-19, batch 6, §5.2 Q-LOSSYSPELL's premise judge 1, the class parameter's type dropped at the declaration, `hdl-parser` `classes.rs`; PRE == POST): b2_classparam, `class C #(parameter logic [7:0] P = 'x, parameter logic [7:0] K = 8'd1)` with `$bits(P)`, `$bits(K)` and `{P, 4'b0000}`: vita 54bc2791 rc 0 `A wp=1 wk=8 cp=0000000x0000`; verilator 5.054 --binary `A wp=8 wk=8 cp=000000000000`; iverilog 13.0 `t.sv:2: syntax error` / `t.sv:2: error: Invalid module item.`
* face: b3_classctl (same directory), `parameter logic [7:0] P = 1, Q = 9'h1FF, R = 8'b1x01_0000` and a specialization `C #(8'b0000_1z01, 4'd5) d`: vita rc 0 `A wp=32 cq=ff0 vr=1x010000 dvr=1x010000 dwp=8`; verilator `A wp=8 cq=ff0 vr=10010000 dvr=10010000 dwp=8`; iverilog the same syntax errors; a class specialization whose actual spells `?` is §2 class-param-collide
* cure row c-CLASSPARAM (owner, 2026-12-12: filed, outside §5.2 Q-SHAPE; about 12 h with a format move); Q-SHAPE's plan 3 witnesses (batch 7's binary; each pinned in Q-SHAPE's home lane, PRE == POST at batch 8's boundary): g2_class_param_default PRE `A p=31 b=8 r=1.000000`, verilator 5.054 `A p=15 b=4 r=1.500000`, iverilog 13.0 `t.sv:5: syntax error`; g3_class_member_range PRE `A bm=31 bcm=31`, verilator `A bm=15 bcm=15`; n8_class_typed_param PRE `A p=31 b=8 r=1.000000 u=31 bu=8`, verilator `A p=15 b=4 r=1.500000 u=31 bu=8`
* face (2026-12-13, c-ENUM's premise round 3 N-6; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST, re-run at batch 8's landing): the parser reads a class value parameter's declared type and keeps none (`hdl-parser/src/classes.rs:258-262`: `net_var_kind`, `opt_signed` and `opt_range` are consumed and only `r.is_some()` is used; then `ClassParam { name, default }`): p3c4_cls_default_hand, `class K #(int W = 2'h3)`: PRE `Q4 w=3 b=2 s=2`, verilator `Q4 w=3 b=32 s=6`, iverilog `t.sv:8: syntax error`

### `Q-CLSPROPLSB` — a class property with a non-zero LSB is selected as if declared from bit 0 (`①`)
* symptom: a class property with a non-zero LSB is selected as if declared `[w-1:0]`: `class K; logic [15:8] vv = 8'hA5;` and `vv[9:8] vv[15] vv[1:0] vv[1]` in a method print `xx x 01 0` where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12351–12353, 12384–12388) gives `01 1 xx x`
* witness: the module-scope twin prints `01 1 xx`
* oracles: verilator 5.052 `01 1` on the in-range pair
* evidence: PRE 9d60771d
* status: silent-wrong

### `Q-PKGPMEMB` — a member of a package-scoped struct parameter is refused at parse (`②`)
* slot: after Q-MEMBSRC
* symptom: a member of a package-scoped struct parameter is E2002 at parse: `pk::P.a`, `pk::P.a[9]` ("expected ';', found '.'"), also in a parameter default
* oracles: sv2v → iverilog `a5 0`
* oracles: iverilog "Parameter name P can't have member names (a)." and an assertion
* evidence: PRE 9d60771d
* status: loud

### `1` — the instance-array prepass binds a child's header with the parent's tables (`①`)
* slot: after 45
* symptom: §2 🆕 AH — the instance-array prepass binds a child's header default and port range with the parent's routine table and imports (x_ia_hdr `top.u[1] p=5`, x_t11; both oracles `p=a` / `p=5`)
* fix: first: census what `instance_array.rs:91–144` binds and resolves (`bind_params(child)` at the parent prefix, the parent's `const_func_table`, header imports), then run it with the child's routine tables and header imports as `instance.rs` `wire_ports` does in reverse

### `3` — a constant call in a generate block binds the module's same-named function (`①`)
* slot: after 1
* symptom: §2 🆕 AG — a constant call in a generate block binds the module's same-named function, and a module routine's header called from a generate block folds at the block's prefix (x_gen_fn `P=7`, iverilog `P=3`; g_ret_modpar `P=232`, both oracles `P=8`)
* fix: first: register generate routines per scope in the constant table (one slice with §3.b `gen-rtn-edges`' constant-call half), then fold a routine's header at its declaring prefix (`rtn_decl_scope` as the window key)
* note: the body half is Q-RTNBODYSCOPE

### `Q-RTNBODYSCOPE` — a constant call's body folds at the call's scope, not the routine's (`①`)
* slot: after 3
* slot: `$unit` half after 4
* symptom: a constant call's BODY folds at the call's scope: §2 🆕 AG names a routine's header only: a body-local range: sc_widf_gif `logic [W-1:0] t; t = 8'hA5; f = t;`, home W=8, call W=4, `00000101`, all three `10100101`
* witness: a body's own name read: bd_loop_gif `for (int i = 0; i < W; i++) t[i] = 1'b1;` over `logic [7:0] t`, home 4, call 8, `11111111`, all three `xxxx1111`
* witness: bd_if_gif, bd_sel_gif E3009, all three `xxxx1111`, and their `+:` spelling gives a value: bd_if2_gif `t[0 +: 4] = 4'hF; if (W == 8) t[4 +: 4] = 4'hA;` `10101111`, bd_sel2_gif `t[0 +: W] = 8'hFF;` `11111111`, all three `xxxx1111`, each with a twin (the call's constant renamed; bd_loop_gif's, bd_loop_unit's, bd_if2_gif's, bd_sel2_gif's `00001111`, all three `xxxx1111`) that §4.5.633's set marks `f.t`
* witness: a type parameter's kind: sct_tp_gif `00000000`, iverilog `sct_tp_gif.sv:8: syntax error` `sct_tp_gif.sv:8: error: Invalid module item.`, sv2v and verilator `0000xxxx`, its twin `00000000`, all three `0000xxxx`, marked `f.t`
* IEEE 1800-2017 §23.9
* note: no seed in vita's run, so §4.5.633's mark says nothing
* fix: first: the window `decl_local_win` opens for package routines opens for module and generate routines, then the `$unit` half on row 4's identity
* source: r3 differential lens D2, D4

### `77` — a generate-scope parameter read in a later walk sees the previous walk's binding (`① F`)
* slot: the 4-state rule until 76
* B, §2 🆕 V with the §2 "Scoping" later-walk reads line — each of the four `GenPhase` walks re-runs `elaborate_gen_item` and binds a generate-scope parameter at its position, never unbound (`generate.rs` `(_, ModuleItem::Param)`), so a walk after Nets reads the previous walk's binding (later-walk cells N2, B1, Q65, P1c, W2, Z0b, SN7, Z5a–Z5d, DO02; 🆕 V's d1p, V04x, I4, F3, Z0c; at 01cac4b3 a reference before the block's own `K` prints `K=8 bits=4 w=15`, iverilog `K=4 bits=4 w=15`)
* note: two blocking classes are this root (§4.5.581, §4.5.592)
* fix: the later-walk line's — restore each generate level's own parameter keys at its entry in every walk after Nets (module-region keys only where the pre-Nets entry was empty: V24s keeps an import), which makes every walk decide as Nets does
* note: a moved decision obeys the 4-state rule until row 76
* note: §4.5.592's three mismatch policies are measured dead ends
* pins: must stay: Z5i, Z5j
* note: then row 7
* note: on the external report's fix path (§4.5.581, §4.5.592)

### `4` — a `$unit` routine's text binds the calling module's same-named names (`①`)
* slot: after 3
* symptom: §2 🆕 AF — a `$unit` routine's text binds the calling module's same-named function or constant (`inject_cu_items` copies unit items into every module; u_ret_fn `v=232 P=232`, r24_unit_shadow; both oracles `8`)
* fix: first: a declaring identity for injected unit items (a `$unit` pseudo-package §4.5.589's window keys on; an AST change and a `format_version` bump)
* note: Q-RTNBODYSCOPE's `$unit` half waits on this
* a package typedef's range naming a `$unit` parameter is E3009 `undefined name W`, oracles `R ok` (h_tdunitv, local run log; PRE 79814020 and main's e0888973 alike), loud

### `72b` — block-local scoping in subroutine bodies, joined only if a page needs it (`① F` · state: `held`)
* slot: held: conditional
* B, conditional (joins only if a stage-exit re-peel finds a page; row 72's census found none) — subroutine block-local scoping: per-scope storage keys and positional name binding for block-locals of task / function bodies (the inline lane's whole-body `subst`, the frame-slot coalesce, package routines' routine-wide name lists), per-entry lifetime and initializer timing in static tasks, the scope-leak gate over delay / event / `iff` values, a static task's, a package routine's and a `let`'s free names bound in their own scope when lowered inside a calling block, so the capture refusal can narrow (P1, F1, F2, the own-declaration over-refusal i02 / i11 / c6, the package and `let` idioms p01 / p01c / p02 / p02c / p03 / p04, §2 "Scoping")
* fix: then lift row 72's refusal of a timing-body declaration in a subroutine (§2 "Scoping"; local run log option (c) c1–c5)
* note: tier F

### `Q-SVASCOPE` — names inside an SVA bind the wrong object (`①`)
* symptom: names inside an SVA bind the wrong object: a named property's body resolves in the asserting scope, not the declaring one (NP_named_prop_scope vita `F t=15\|t=25\|t=35`, vl `A end`)
* symptom: an assertion inside a for-generate does not see its genvar and reads an outer net of that name (F1_genvar_outer_net vita `p=9`, vl `p=1\|p=2`)
* symptom: a concatenation in a generate block reads an outer localparam over an inner string (STR_concat_gen vita `n=c`)
* evidence: PRE = ENG-1b
* IEEE 1800 §16.12, §27
* source: r2 lens-diff N6 (F1_genvar_outer_net), N7 (STR_concat_gen, F1_outer_lp_inner_strvar)

### `Q-PKGMEMBW` — a member write through a package alias of a packed struct is refused (`②`)
* symptom: a member write through a package alias of a packed struct is refused where both oracles run it: q's `typedef r::out_t out_t` over the unit's `import p::*` copy of p's `out_t` (the two layouts differ only in a nested member's re-spelled name, `p::in_t` / `r::in_t`), `q::out_t v; v.z = 4'h9; v.i.a = 2'b10;` is E3010 (undeclared hierarchical write target `v.z`) (row66.m04; with a package variable of `out_t`, row66.m24) where iverilog 13.0 and verilator 5.052 print `A m04 v=89`
* witness: p's `typedef r::st2 st` equal by layout to the unit-imported `q::st`, `p::st v; v.a = 2'b11;` E3010 `v.a` (grid2.dr04), both `A dr04 v=c0`
* cause: the alias twin is compared by layout `PartialEq`, which reads a nested member by its re-spelled name, and an equal layout registers no `p::` twin of its own (`hdl-parser/src/module_items.rs:717–743` `struct_fresh`)
* status: loud, pre-existing (PRE 01cac4b3 = row 66 POST)
* source: row 66 battery M04 / M22 / M24 discriminators

### `Q-STRREPSHADOW` — a string replication count folds a parameter that a function formal shadows (`①`)
* symptom: a string replication count folds a module parameter that a function formal shadows: `localparam int N = 2;` with `function automatic string g(int N); return {N{a}}; endfunction` (a = "a") gives `g(0)` and `g(3)` both `aa`, verilator 5.052 `[] [aaa]`
* witness: the nested `{N{{a}}}` the same
* oracles: iverilog 13.0 and sv2v refuse ("A reference to a net or variable (\`N') is not allowed in a constant expression.")
* cause: the string `Replicate` arm (`elaborate/src/expr_main.rs:943`) and `string_concat_special` (`strings.rs:869`) fold the count with `const_eval_in_scope`, whose identifier arm reads the scope's parameters (`const_fn.rs:331`) where lowering binds the formal — the hazard `const_bound.rs:203` names, on which the packed widths decline
* an indexed select's width takes the parameter too, illegal source accepted (Q-PKRDLSB r2 lens-sound N2, local run log; width probe local run log, PRE 719e37d2): `logic [7:0] v = 8'hFF; logic [31:0] k = 32'd2; parameter W = 3; function automatic logic [3:0] f(input int W, input logic [31:0] i); return v[i +: W]; endfunction` `f(2, k)` `R a 0111` (width 3), iverilog and sv2v refuse (`Indexed part select width must be an integral constants greater than zero.`), verilator refuses (`Width of:+ or:- bit slice range isn't a constant`), IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12369–12370: a positive constant integer expression)
* fix: decline when a formal or an inline substitution binds a count name (then E3009 until Q-STRREPNC)
* oracles: IEEE 1800-2017 §11.4.12.2 (ieee1800-2017.txt:12053)
* evidence: PRE 3e541d67 = Q-NESTCAT r1–r3
* status: silent-wrong

### `Q-NETBIND` — one binder per net: the flips of the escaped-identifier and scope-segment funnels (U3-U6) (`① F` · state: `filed`)
* kind: structural row; U1 (scope object records, 89d5681b) and U2 (IEEE 1800-2017 5.6.1: an escaped identifier whose body is a simple identifier and no Table B.1 keyword IS that identifier; `.vu` format_version 39; 1cbcf208) landed with §4.5.658; U3-U6 left the G-EH1 chain into this group on their measurements (owner, 2026-12-16)
* triggers: U4 (routine tables, with Q-RTNBIND) after Q-NAMERES S6 and S9; U3 (hierarchical names) after S10; U5 (nets: the id-keyed declaration stores, F-WALKKEY (b)) after S4 and S5, on a set-design page stop; U6 (parse) as a format batch of its own, only if it still changes `.vu` meaning after U2
* wrong cells left (U4's, pre-existing, 0 real-design files): silent pm8_bb1 pm8_bb2 av8_bb3 av8_bb4 sv3; beside W3056 gc2 sv3s j2 sv1; six more are loud; U5's measured demand is 0
* Q-MDRVMIX no longer waits on it: its door (4) is met by U2; the non-simple-body residue is a give-up class that points here
* the purpose (unchanged): each name question of the escaped-identifier and scope-segment funnels flips from the elaborator's text answer to the record's answer together with its whole input closure, in one unit, with no keep lists; four partial flips in Q-ESCATOM's planning split two readers of one name fact (2026-12-04/05)
* its witnesses (unchanged): the records and funnels EA1 built (§4.5.656), each compared with the record by a debug-only dual check; the pinned divergence rows per funnel, each to be classed PRE-wrong or record-wrong before any flip; cells p07 p07w p07x k5 k5w, n05 n07c mcut_h x5 x5s, p03, every Hier cell, and EA2a whole; Q-SCOPEBIND's B3r re-enters with it
* filings for its units (PRE = batch 8's binary `c6115da5`; local run log): F-ROOT, `$root.` refused at parse (n3_root E2002; verilator `r=7`; IEEE 23.6), U6 or a parser row; F-A3, n2_a3 (IEEE 23.8 b) `r=2`, both oracles refuse), U3 raises it explicitly; F-MK2, `lexscope/mod.rs` `|| idx_differs` has no killing cell (unobservable by construction: U1's key has no index part); F-C07, c07 silently wrong (`g=5 q=5`, both oracles `q=3`), a U3 witness; F-G276, an unnamed generate block's 27.6 name (`genblk1` against IEEE's `genblk01`), U3's input, with batch 9's review cell a70 (`if (P) begin ... end` beside `begin : \genblk1`: PRE rc 0 `A70 top.genblk1 x=1` / `A70 top.\genblk1 x=2`, POST rc 1 E3009 `` net/variable `top.genblk1[0].x` redeclared ``, iverilog 13.0 `A70 top.genblk01 x=1` / `A70 top.genblk1 x=2`, verilator 5.054 `Duplicate declaration of generate block: 'genblk1'`); U1's not-promised keys (obj.rs module doc): 27.6 `genblk<n>` (k1 k2 k3), inlined task locals per call site (k12 k13), PRE refusals record nothing (k7)
* the scope-object record's costs: `Objs::label_obj_open` scans a linked list per label and `Objs::attach` inserts at the front of an index set (O(L^2), O(N^2), capped at 4096) and both run in release with no reader (batch 9's agy soundness review F3 / F4; structure review 3's T4 and row W3)

### `Q-NRSPIKEREF` — package and `with` forms the name-resolution spikes found refused (`②` · state: `filed`)
* refused where both oracles run (PRE = batch 8's binary `c6115da5`, Q-NAMERES's spikes, local run log): a string package parameter as a range bound, `logic [p::S-1:0] v;` (nr3_range_pkgstr, `` error[VITA-E3009] E-ELAB-UNSUPPORTED: a string package parameter (`p::S`) is not allowed in a constant range bound ``, iverilog 13.0 = verilator 5.054 `R n=5391684`; re-run at batch 9's landing: PRE = POST); `item.find with (...)` E2002 at parse; `b.q.sum() with`, procedural `assert property` clock inference, `gi.f()` into a generate block, a package queue formal / variable (verilator runs each); `export` E2002 at parse
* a package used before its declaration (k_late) or reading its own item (k_self) is refused where verilator runs (Q-NAMERES S2's premise N4); S2 keeps it byte-equal

## K5 — Strings, reals, formatting & expression type (44)

### `Q-WITHREAL` — real-or-integral type of a `with` reduction and its `item` (`①` · state: `PARKED`)
* slot: PARKED 2026-10-29 behind row 74 (Q-LOCSTALE is closed)
* slot: the slot is kept while parked, as Q-XNONINT's
* slot: before Q-XNONINT's real half and Q-TPCARRIER
* `sim_ir::realness` types an array reduction with a `with` clause by its receiver and has no arm for the iterator `item`, where IEEE 1800-2017 §7.12.3 (ieee1800-2017.txt:7199–7200) gives the with-expression's type and §7.12 (:7086–7090) `item` the element's: `realness.rs:111–112` keys `.sum` / `.product` on the receiver and `Expr::ArrayItem` falls to `_ => false` (:128), so an integral cast of a real `item` takes the bit route (`elaborate/src/expr_cast.rs:487`) — `longint'(item)` keeps the f64 (TwoState and `$signed` pass a real through, `sim-engine/src/eval/sysfunc.rs:363–389`), `int'` / `shortint'` / `byte'` / `bit'` / typedef casts slice its low bits, `real'(item)` rounds through `$itor`: over `real rd[] = '{1.5, 2.5}` `rd.sum with (int'(item))` 0, `rd.sum with (longint'(item))` 4.0, `rd.product with (int'(item))` 0, `rd.and with (int'(item))` 0, `rd.find_index with (int'(item) == 3)` `'{}` (verilator 5.052 = hand 5, 5, 6, 2, `'{1}`)
* the receiver's claim refuses legal integral uses (`{rd.sum with (int'(item))}`, `%h`, `$countones`, `~`, `^`, `%`, `<<`, `==?`, `unsigned'`, `8'(…)`, `string'(…)`: E3009, 11 lines) and the missing `item` arm accepts IEEE-illegal real operands silently (`item[0]`, `{item}`, `~item`, `item % 2`, `8'(item)`, and the same over `id.sum with (item * 1.5)`: 16 lines an existing gate refuses once claimed, 3 need a new gate)
* an int receiver with a real with-expression is real-valued under an integral claim (`int'(id.sum with (item * 1.5))` 0, hand 5)
* BASE `local run log` 56e6bdf2, 254 lines in 51 designs on 6 lanes (`local run log`, `cells/`): 99 wrong (82 with verilator = hand), 11 loud, 19 silent, 0 lane splits on these lines
* the width twin `sim_ir::selfwidth` (`selfwidth.rs:401–420`) sizes the same reductions by the receiver element (`byte unsigned ub[] = '{200, 200}`: `$display("%0d", ub.sum with (int'(item)))` 144 for 400, `(ub.sum with (int'(item) - 300)) / 2` 2147483548 for -100; verilator types by the element there too, hand IEEE) — the same IEEE line, joined here or filed beside it
* a narrow or short receiver reads wrong with no select in sight (Q-PKRDLSB r2 lens-diff N1; PRE 719e37d2; local run log, a9b/wi_int16b.sv): `logic signed [3:0] sar4 [4]` (7, 7, 0, 0) `$display("%0d", sar4.sum with (item + 1))` `2`, verilator 5.052 `18`, hand 18 (ieee1800-2017.txt:7225–7229)
* `shortint sb [2]` (30000, 30000) `sb.sum with (int'(item))` `-5536`, verilator `60000`, hand 60000
* the bare `p[1][sar4.sum with (item + 1) +: 2]` (`logic [3:0][19:16] p`) `R b xx`, verilator = hand `R b 11`
* iverilog and sv2v refuse every such cell (`w_sum2.sv:13: syntax error`, `w_sum2.sv:13:38: Parse error: unexpected token 'with' (KW_with)`)
* re-measured 2026-11-02, the `ub[]` cell above prints `400` on verilator 5.052
* `canonical_self_width` reads this arm, Q-PKRDLSB's F-W
* a real receiver is outside §7.12.3's "array of integral values" (:7186), which vita already refuses for a fixed real array (`static_array_method.rs:107`) and accepts for `real d[]`
* fix: realness (and self width) of a with-clause reduction from its with-expression, `item` real iff the receiver's elements are — a side set both drivers build (no frozen type) or a field on `Expr::ArrayItem` (SchemaHash, format_version) — then the casts route by the claim with no new code
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): f05 `b.sum() with (int'(item))` PRE `AR2 2 2`, verilator 5.054 `AR2 2 18`, iverilog 13.0 `t.sv:6: syntax error`

### `Q-XNONINT` — x-condition `?:` bit-merges string/real arms (`② S` · state: `PARKED`)
* slot: PARKED behind Q-WITHREAL, 2026-10-28: r2 lens-diff F1 BLOCKING, PLAN2 stop rules S12 / S7'
* slot: its r2 patch stays in W, `local run log`, and r3 keeps the `merge_ambiguous` hunks keyed on plain realness, dropping `WidthTable::trusted_real`
* slot: its real half — the string half takes slot 13 after row 74
* slot: Q-WITHREAL parked 2026-10-29 behind row 74 (Q-LOCSTALE is closed), so the real half waits on Q-WITHREAL → row 74
* a `?:` whose condition is x / z bit-merges a string or real result (`sim-engine/src/eval/eval_core.rs:708–713`, `Tri::Unknown` → `merge_x` whatever the type), where IEEE 1800-2017 §11.4.11 (ieee1800-2017.txt:11914–11917, 11964–11971) returns an arm when the arms are equivalent and Table 7-1's default otherwise (`""`, 0.0): real `c = 1'bx; rr = c ? ra: ra` (ra = 1.5) prints `4609434218613702656.000000` (1.5's bits read as an integer), iverilog 13.0 = sv2v → iverilog = verilator 5.052 `1.500000` (also `c ? 1.5: 1.5`, and z; the PROBE_CATALOG ENG-1c row)
* string (no 4-state oracle: iverilog refuses the arm types or aborts in `eval_vec4.c:1360`, verilator is 2-state; hand IEEE) `v = "QQ"; r = c ? v: "PP"` `[PP] 2` (hand `[] 0`), `v = "PP"; r = c ? v: s2` `[] 0` (hand `[PP] 2`), `c ? v: s3.substr(0,1)` `[P] 1`
* 87 of 126 x-lines with a string-valued arm wrong over 19 legal arm kinds, no `$sformatf` involved
* PRE 9d60771d, every lane
* fix: a real result keyed on the node's realness, a string one on an arm VALUE being a string (the other arm converted per §6.16, ieee1800-2017.txt:4464–4465), census first of the Ternary evaluators (eval_core, native_eval/compile, native/wprog, native/frames, backend, state/changes) and of the 25 `from_str_bytes` producers
* declaration-typed pairs with no string value (`c ? P: LQ`, PRE `[PP] 2`, hand `[] 0`) stay for Q-STRTERN
* NOTE: 28 IEEE-illegal integral-arm x-lines (`c ? v: 16'h5050`, `16'("PP")`, a `logic [15:0]` variable, `c ? $sformatf(..): 8'h41`) change from the bit merge to `""` with no oracle (silent → silent; refusing them is Q-STRTERN's P-5)
* row 26's arm axis (X1, F-Q2) is this row
* witness (2026-12-13, batch 8's boundary reviews; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST on every cell): the bit merge reaches more shapes
  * s09_tern_real_xz_mix (the soundness lens's F-7; `r = 2.5; i = -3; w = 70'h3f_ffff_ffff_ffff_fff0; sb = -8'sd5; c = 1'bx; k = 2'bz1;`): `(c ? r : i) + 1` PRE `A 0.000000`, iverilog 13.0 `A 1.000000`, verilator 5.054 `A -2.000000`, hand-IEEE 1.0; `(c ? r : i) > 0.0` `B 1` (both oracles `0`); `c ? (sb + r) : (w - 1)` `C 4611686018427387904.000000` (iverilog `0.000000`, verilator `1180591620717411303424.000000`); `k[1] ? r : sb` `H 4612811918334230528.000000` (iverilog `0.000000`, verilator `-5.000000`); IEEE 1800-2017 §11.4.11 (ieee1800-2017.txt:11914–11917, 11964–11971)
  * s02_tern_real_x (Q-SHAPE S1A's soundness review P-1): PRE `C z=4611686018427387904.000000`, `D z=4613937818241073152.000000`, `F z=4611686018427387904.000000`; iverilog C `0.000000`, D `3.000000`, F `0.000000`; verilator C `12.000000`, D `3.000000`, F `-4.000000`
  * the differential lens, re-sighted: a04 `c=1'bx; c ? r1 : i` `X3 4503599627370496.000000` (iverilog `X3 0.000000`, verilator `X3 4.000000`), `c2 = 2'b0x; c2 ? r1 : r1` `X6 4609434218613702656.000000` (both `1.500000`), `c ? 1.0 : 1.0` `X7 4607182418800017408.000000` (both `1.000000`); c13, a hierarchical arm, `c ? u.r : u.r` `-4615063718147915776.000000` (both `-1.250000`) and `(c ? u.r : u.k) > 1` `HT5 x` (iverilog `0`, verilator `1`); e03 `c=1'bz; c ? 2.0 : 2` `4611686018427387904.000000` (both `2.000000`); e10 NT5 `4612811918334230528.000000` (both `2.500000`); e11, a continuous assign, WA3 `9007199254740992.000000` (iverilog `0.000000`, verilator `9.000000`); agy's differential review d099 and d111 (outputs in the local run log)
* batch 9's boundary reviews (2026-12-16; PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `132563c1`, both re-run at batch 9's landing, PRE = POST): c02_ternary_real_int_sel `$display("%.2f", cx ? r : 3.5)` (`cx = 1'bx`, `r = 3.5`) prints `t4=4615063718147915776.00`, iverilog 13.0 = verilator 5.054 `t4=3.50` (agy F-2; `sim-engine/src/eval/eval_core.rs:708-713`, `Tri::Unknown => self.merge_x(...)`); c02_cond_real_int_to_logic `c = 1'bx; y = c ? r : i;` (one real arm 2.7, one `int` arm, `logic [7:0]` target) prints `C02 X`, iverilog 13.0 `C02 0` (lens-diff F8; IEEE 1800-2017 §11.4.11, txt:11930-11932: one real arm makes the result real; :11964-11971: an ambiguous condition with a non-integral result type gives Table 7-1's value, 0.0); the real-target form is right (c22 `C22 0.000000` = iverilog)

### `Q-INLITEM` — an inlined function inside a `with` clause shares the caller's `item` (`①` · state: `parked`)
* slot: after Q-WITHREAL, its residue
* slot: parked with it
* a static straight-line function inlined inside a `with` clause shares the caller's iterator with its own `with` clauses: the actual's ExprId is bound into the callee body (`elaborate/src/inline_fn.rs:735–737` `self.subst.push((p.name.name.clone, bound))`) and the engine reads `item` from the innermost ACTIVE fold (`sim-engine/src/eval/eval_core.rs:637–639`), so the caller's `item` is read under the callee's fold.
* witness: Over `real rd[] = '{1.5, 2.5}`, `int id[] = '{10, 20}`, `function real f(real x); f = id.sum with (item + x); endfunction`: `rd.sum with (f(item))` 120.0 (hand IEEE 68.0; `f(1.5)` alone 33.0 = hand)
* a body local `t = x * 2.0` 180.0 (76.0)
* a locator `rd.find_index with (f(item) > 34.0)` `'{0, 1}` (`'{1}`)
* integral twins `function integer h(integer x); h = id.sum with (item * x);` `rd.sum with (h(item))` 1000 (150), `id.sum with (h(item))` 1000 (900; verilator 5.052 = hand on these), `fi(item.index)` 40 (30).
* The iterator NAME also leaks into the inlined body: with a module `integer item = 7`, `function integer g6(integer k); g6 = k + item;` `id.sum with (g6(1))` 32 (hand 16; `g6(1)` alone 8), the real twin 8.0 (18.0).
* The frame route (automatic, 2-state return, non-straight body) is right on every probe.
* PRE 01cac4b3 = the parked r2 patch on every line
* fix direction: clear `array_iter` / `array_iter_real` while an inlined body is lowered and bind an actual that reads `item` through a temporary (or frame such callees)
* `inline_body_ctx.rs`'s `K::ArrayMethodWith → real domain` (:95–235) is owned here

### `P-PCTU` — `%u` / `%z` format specifiers write nothing (`① S` · state: `PARKED, landed (part`)
* slot: PARKED 2026-10-29 behind Q-PCTUREC, Q-CLSRET and rows 74 / 75
* slot: section A, the loud half, landed §4.5.630
* `%u` / `%z` write nothing (`sim-engine/src/builtins/render.rs:272`): IEEE 1800-2017 §21.2.1.2 (ieee1800-2017.txt:28676–28677) writes the 2-value (`%u`, x / z → 0) and 4-value (`%z`) binary representation in native endian order, in units of 32 bits: PRE 9d60771d `$sformatf("%u", 8'h41)` has length 0 (iverilog 13.0 = sv2v `1 41`, verilator 5.052 `4 41 00 00 00`)
* `$fwrite(fd, "%u\|%z\|%u", 32'hC0937F81, 8'hC8, 8'h41)` writes `7c 7c` (verilator `81 7f 93 c0 7c c8 00 00 00 00 00 00 00 7c 41 00 00 00`; iverilog, sv2v and verilator agree on the 32-bit word and `%z`'s 8 bytes)
* the byte count follows IEEE (4 bytes per 32-bit unit, = verilator), iverilog = sv2v's 1 byte recorded as the split
* fix: the two arms over the byte buffer (Q-STRBYTES, §4.5.629), word layout and x / z encoding measured against all three, every display task that takes them
* §3.c's "`%u` / `%z` … documented choices" line and the manual's "no text is emitted" (005, 006) change with this row
* a licensed `%u` / `%z` node (row 26) answers iverilog = sv2v's `1 41` through the degenerate path today and is not routed onto the engine before this row.
* PARKED 2026-10-29: the encoder would move 33 lines from writing nothing to a different wrong value (METHOD) — Q-PCTUREC (28 record lines), Q-CLSRET and rows 74 / 75 (5 handle lines) first
* the candidate is local run log with local run log
* re-derived after them (METHOD).

### `Q-PCTUREC` — `%u` / `%z` of an unpacked struct or union need its member layout (`① S`)
* `%u` / `%z` of an unpacked record need its identity at the format argument (IEEE 1800-2017 §21.2.1.2, ieee1800-2017.txt:28668–28671: each member in declaration order; a union its first member): a packable unpacked struct lowers to a bare `logic [W-1:0]` (`hdl-parser/src/structs/decl.rs:466–505`) known only to the parser's name-keyed maps (§4.5.571), so with P-PCTU's encoder `%u` of `'{8'h41, 16'h4243}` writes the flat `43424100` where IEEE writes `41000000 43420000` — 22 shapes (module, block, task / function local, array / dynamic / queue element `rq[0]` `rq[$]`, task formal and output, hierarchical, package, 2-state, `c ? us: us2`) + 6 the language refuses and vita accepts (`us + 0`, `{us}`, `~us`, `us[7:0]`, `us[3]`, `c ? us: 24'h0`: PROBE_CATALOG's unpacked-struct-operand root)
* verilator prints the `%p` text, sv2v the flat vector, iverilog refuses
* first: a record channel from row 66's TypeRec to the format argument (an AST / sim-ir change is an owner decision: SchemaHash) or a refusal the walk guarantees
* exit: the 28 lines IEEE or loud.
* P-PCTU also waits for the 5 handle shapes: Q-CLSRET (`u0.getc`, `sel ? getc(0): getc(1)`), row 74 ET with a handle kind (`c ? h1: h2`, `c ? h: null`, `hq[1]`: `ast_handle_kind` has no `?:` or container-element arm), row 75 DH (the hierarchical call)
* source: P-PCTU r2 plan

### `Q-DLYCAT` — an intra-assignment delay on a string concatenation is refused (`②` · state: `PARKED`)
* slot: PARKED 2026-10-30 behind Q-CAPLIFE and Q-ALWINTRA, local run log
* slot: Q-ALWINTRA itself PARKED 2026-11-02 behind Q-ALWBUDGET, so two steps
* an intra-assignment delay on a string concatenation is refused: `r = #1 {t, "!"}` and `r = #1 ({t, "!"})` are E3009 "an intra-assignment delay on a string concatenation is unsupported" (`elaborate/src/strings.rs:893–899`, `string_concat_special`), iverilog 13.0 = sv2v = verilator 5.052 `[abc!] 4 t=1`
* the generic lowering is already right (`r = #1 string'({t, "!"})` = all three)
* IEEE 1800-2017 §9.4.5 (ieee1800-2017.txt:9743–9757)
* PRE 9d60771d
* loud
* PARKED after three blocking rounds on one axis, the capture a delayed statement shares between overlapping activations (CAND1 Y1k / Y2k; CAND2 F1; C3A2 G1, a library-mode `span.lo` key collision, with G2 and G3): every delayed concatenation with a direct `string` operand keeps PRE's refusal
* measured starting points: option (a) (C3A2 = C3A) opened 52 cells / 116 lines, option (b) leaves 76 cells / 160 lines loud
* re-derived from measurement after Q-CAPLIFE and Q-ALWINTRA
* source: Q-NESTCAT design reviews r1–r2

### `Q-STRREPEVAL` — a string replication evaluates its operands once per copy (`①`)
* slot: before row 74: Q-NESTCAT's prerequisite, local run log
* a string replication evaluates its value list once per copy: `r = {2{f}}` prints `F! F! R [aa]` (verilator 5.052 `F! R [aa]`) and `r = {0{f}}` never calls `f` (`R []`, verilator `F! R []`)
* IEEE 1800-2017 §11.4.12.1 (ieee1800-2017.txt:12029–12034) "the operands shall be evaluated exactly once, even if the replication constant is zero"
* iverilog 13.0 and sv2v also evaluate n times (an oracle defect: plan3 FL7 iverilog `F! F!`)
* shared lowering `elaborate/src/expr_main.rs` (the string `Replicate` arm) and `strings.rs` (`string_concat_rhs_parts`)
* fix: evaluate the value list once into temps, then repeat
* PRE 3e541d67
* also `r = {2{a, f}}` (f returns 8'h41) `F! F! L03 [aAaA] 4`, verilator `F! L03 [aAaA] 4` (iverilog 13.0 and sv2v abort: vthread.cc `depth<stack_str_.size`)
* through a `let` (`let LF = f; r = {2{a, LF}}`; `$display("[%s]", {2{a, LF}})`) two `F!`, verilator one
* `r = {0{a, f}}` none, verilator one
* and a diagnostic per copy: `r = {2{a, nope_y}}` prints E3010 twice, each oracle once
* Q-NESTCAT, parked into row 74, waits on it: a nested replication runs the same lowering (`{2{{f}}}` the string route `F! F! R [aa]`; Q-NESTCAT r2 q03 q09 u11b, plan3 FL7, p1/W12; r3 N1 `F! F! N1 [AaAa] 4`, verilator `F! N1 [AaAa] 4`), and excluding such nests (r3) broke pairs inside the row (§3.b string-door-pairs)
* source: Q-NESTCAT re-plan 3

### `Q-HANDLERET` — two routes into a class handle skip the handle check (`①`)
* slot: before row 74: Q-NESTCAT's prerequisite, local run log
* two routes into a class handle skip the N7 handle check (`check_handle_assign`, `elaborate/src/class_lower.rs:65`, called for the generic `=` and `<=` only, `stmt_main.rs:284` / `:401`): a function return — `function automatic C f; return {{8'h41, a}}; endfunction` then `h = f;` runs and `h == null` is 0, a handle made from string bytes, where `h = {{8'h41, a}}` is E3009 "cannot assign a non-handle value to a class handle" (iverilog 13.0 internal error) — and the string-concatenation route (`string_concat_special`, `elaborate/src/strings.rs:845`): `h = {e, 8'h01}` (e = "") makes a handle equal to a live object, `H9ad 1 99` (`h == o`, and `h.x` reads its 99; iverilog 13.0 internal error), `h = {8'h41, a}` `H1d 0` where verilator 5.052 reports "Assign RHS expects a CLASSREFDTYPE 'C', got BASICDTYPE 'string'", likewise H2derefd hc4 hc5 h12d G11 G13 G19 H1_hnd (iverilog 13.0 runs `G11 0`)
* IEEE 1800-2017 §8.4
* PRE 01cac4b3 (return) and 3e541d67 (concatenation)
* Q-NESTCAT r2 ported the check into `string_concat_special` (r2b / r3: those 10 cells → E3009, nothing else in local run log moved)
* Q-NESTCAT needs the concatenation route checked (r1: `h = {{8'h41, a}}` E3009 → `H1 0`, H9alias E3009 → `H9a 1 99`)
* silent-wrong

### `Q-STRCATSEL` — a select on a string concatenation reads the packed vector (`①`)
* slot: before row 74: Q-NESTCAT's prerequisite, local run log
* a select on a string concatenation reads the packed vector: `k = {s, "x"}[0]` (s = "ab") prints `Dar 0` with W2004, verilator 5.052 `Dar 97`
* iverilog 13.0 and sv2v syntax error
* IEEE 1800-2017 §11.4.12.2, §6.16
* PRE 01cac4b3 = Q-NESTCAT r2
* on PRE 3e541d67 `k = {a, "x"}[0]` (a = "a") `0`, verilator `97`
* Q-NESTCAT, parked into row 74, waits on it — its zero grant and nests reach this select: K01 `k = {a, {0{8'h41}}}[0]` PRE E3009, Q-NESTCAT r2b `1`, verilator `97`
* CS10 `{{a}, "x"}[0]` PRE `0` (verilator `97`), CS11 `[1]` `0` (`120`), CS19 `{2{{a}}}[0]` `1` (`97`)

### `74` — ET: the expression-type funnel (string, real or integral, and width) (`① F`)
* slot: split (owner decision O1, 2026-11-09): its structure half is row 74-S, after Q-NETSHAPE, with Q-VALRULES (a); this row keeps the value half, which waits on its sinks below
* ET, the expression-type funnel — elaborate decides an expression's kind (string, real or integral) and self width at sites that disagree and default where they cannot type an operand: an integral cast of a string operand is erased (`elaborate/src/expr_cast.rs:387` / `:406`, Q-XNONINT round 1 soundness F2), `string'(<literal>)` lowers to the bare literal `Const` (`expr_cast.rs:248–251`, Q-STRCASTLIT), and the string classifiers `expr_is_string_ast` / `ir_expr_is_string` have no `?:`, concatenation, replication, hierarchical, parameter, class-member or package-call arm (Q-STRTERN)
* 7 queue rows and two blocking classes (row 26's string-arm classifier, Q-XNONINT's F2) read this funnel without owning it)
* first: census every site that decides an expression's kind or self width before lowering — producer × consumer × what it does with an operand it cannot type
* fix: a cast keeps its target kind (`string'(…)` a string value, an integral cast of a string a converted integral), the classifiers answer every arm the census lists from one shared predicate or refuse, never a default (METHOD)
* Q-STRTERN, Q-STRCASTLIT and the lane-1 re-plan's cast row are its roots, one slice
* the real / width half the Q-WITHREAL re-plan names is in the census, and Q-WITHREAL resumes on it (its doors, local run log Q1, 2026-10-29): axis A, realness — `rhs_has_real_domain` (`elaborate/src/inline_body_ctx.rs:102`) answers real for 16 branches it does not resolve (`K::PkgScoped`, an unmapped `$name`, a named or type-parameter cast, an unresolved call, a net-less identifier, …) and two routers key on it: `lower_prim_cast` (`expr_cast.rs:481`), silent-wrong on PRE 01cac4b3 — `int'(a8 + b8 + pk::ONE)` (a8 = b8 = 8'hff) 255, iverilog 13.0 = sv2v 511
* `int'(a8 + b8 + LW'(1))`, `int'(a8 + b8 + T8'(1))` 255
* `longint'(K + K + $bits(a8))` (K = 32'h8000_0000) 0000000000000008 (0000000100000008)
* `shortint'(a8 * pk::FF)` 1 (-511)
* `int'(a8 + p::K8)` (a8 = K8 = 200) 144 (400) (Q-WITHREAL r2 lens-diff N1 h3, lens-sound c_pk2) — and Q-WITHREAL r2's typedef cast
* Q-WITHREAL needs every router to read the lowered node's kind or a resolved record, never this guard
* axis B, self width — `ctx_signed_impl` / `size_ctx_self_width` / `has_opaque_leaf` (`expr_size_ctx.rs:92`, `:503`, `:1022`) and `select_chain`'s dyn-handle arm have no array-method arm, where a reduction is typed by its with-expression under the iterator's element binding (IEEE 1800-2017 §7.12.3, ieee1800-2017.txt:7199–7200), else by the element, and a dyn / queue element by the element (§2 "Fabricated width"'s blocker)
* Q-WITHREAL needs that arm, with `item` bound inside the `&self` AST walks (today it resolves only while the clause lowers)
* §2 🆕 Y is closed (batch 10): a `case` over a string asks `case_scrutinee_is_string`, not this guard
* after Q-DLYCAT (sinks first) and after Q-STRREPEVAL, Q-HANDLERET and Q-STRCATSEL (Q-STRWAIT is closed), the sinks of the parked Q-NESTCAT

### `Q-STRTERN` — a `?:` with a string arm is not typed as a string (`②`)
* slot: in row 74
* a `?:` with a string arm is not string-typed in elaborate (`expr_is_string_ast` / `ir_expr_is_string` have no Ternary arm) and its literal / parameter arms are not string values: `c = 1; r = {c ? s: "xy", "!"}` (s = "abc") `[bc!] 3`, verilator 5.052 `[abc!] 4` (iverilog refuses the arm types)
* `{c ? s: string'(16'h7879), "!"}` with c = 0 `[y!] 2` (verilator `[xy!] 3`)
* `$display(c ? s: "L=%0d", x)` with c = 0 prints ` 327443361892 7` (verilator `L=%0d 7`)
* a numeric arm `{c ? s: 8'h41, "!"}` with c = 1 `[b!] 2` (verilator `[ab!] 3`)
* IEEE 1800-2017 §11.4.11, §11.4.12.2
* PRE 9d60771d
* fix: the classifier types a `?:` with a string arm as string and makes its literal / parameter arms string values (C7, which also closes Q-XNONINT's residue: `c ? P: LQ` at x `[PP] 2`, hand `[] 0`), and refuses a known-integral arm opposite a string arm (P-5)
* classifier gaps (concatenation, replication, hierarchical, parameter, class member, package call) are missed climbs, not refusals
* row 26's elaborate half (F1, S2)
* witness (batch 4 lens-diff, a candidate): b17_str_mentions_real `localparam string S = (R > 1.0) ? "big": "small";` over `localparam real R = 1.5`: PRE = POST E3009 ``parameter `S` value is not a constant: `R` is a real, which has no integral constant value here``; sv2v → iverilog `A big two`, verilator `A big two`, iverilog ``cannot be implicitly cast to the target type``

### `Q-STRCASTLIT` — `string'(<literal>)` lowers to a bare literal, not a string (`②`)
* slot: in row 74
* `string'(<literal>)` lowers to the bare literal `Const` (`elaborate/src/expr_cast.rs:248–251`), so it is not a string value: `c = 1'bx; u = c ? string'("de"): "x"` ``[`] 1`` (hand IEEE 1800-2017 §11.4.11 `[] 0`; verilator 5.052, 2-state, `[x] 1`; iverilog refuses), `$display("[%s]", c ? string'("de"): "x")` ``[ `]`` (hand `[]`)
* with the cast kept as a string value Q-XNONINT's key fires
* PRE 9d60771d

### `Q-NESTCAT` — a string concatenation nested in a concatenation drops bytes (`②` · state: `PARKED`)
* slot: in row 74
* slot: PARKED 2026-10-30 from slot 4 after three blocking review rounds on two axes — a replicated operand evaluated once per copy (Q-STRREPEVAL; r3 lens-sound F1, a `let` call) and a string route that lands on consumers wrong for strings on PRE (r3 F2 / DF1: a `?:` or `let` node in a packed concatenation, the integral cast, a select, a `wait`) — and DF2 (§3.b string-door-pairs)
* slot: local run log
* slot: the r1–r3 patches stay in local run log and are not restored, METHOD
* a string concatenation nested in a concatenation or replication drops bytes (a = "a"): `{{8'h41, a}}` `[a] 1`, iverilog 13.0 = sv2v = verilator 5.052 `[Aa] 2`
* `{{2{a}}}` `[a] 1` (`[aa] 2`)
* `{"<", {8'h41, a}, ">"}` `[Aa>] 3` (`[<Aa>] 4`)
* `{{"A", a}}` `[a] 1` (`[Aa] 2`)
* `{$size(arr){{s}}}` (s = "ab") `[bbb] 3` (`[ababab] 6`)
* IEEE 1800-2017 §11.4.12.2 (ieee1800-2017.txt:12041–12058)
* PRE 9d60771d
* silent-wrong
* fix: `expr_is_string_ast`'s concatenation and replication arms (a string leaf at any depth), landing with the string route's `check_handle_assign` (Q-HANDLERET; r1 without it: `h = {{8'h41, a}}` E3009 → `H1 0`, H9alias `h == o` 1) and zero grant (Q-ZEROREPL; r1 without it: `r = {{a}, {0{8'h41}}}` `[a] 1` = all three → E3009)
* with every prerequisite in, nothing is excluded (r2b, which excluded nothing, = the oracles on n12 n13 n14 n15 t13 t14 f22 f23)
* note (batch 10): a wider form of the repair of string methods (`aedb92fd`) that also takes a string part of a nested concatenation was built and stays with this parked row; the plain routine form `{"<", s.toupper()}` is right since then

### `Q-STRTERNCAT` — a string `?:` as a concatenation operand drops the arm (`①`)
* slot: in row 74, with Q-STRTERN
* a `?:` with string arms as a string-concatenation operand drops the arm: `r = {{c ? a: t}, "!"}` and `r = {c ? a: t, "!"}` (a = "xy", c = 1) print `[!]`, verilator 5.052 `[xy!]`
* iverilog 13.0 and sv2v vvp syntax error
* IEEE 1800-2017 §11.4.12.2
* PRE 01cac4b3 = Q-NESTCAT r2
* a `?:` whose arms are string concatenations the same: b13 `{"<", (k ? {a, "t"}: {a, "e"})}` (k = 1) `[at] 2` on PRE 3e541d67 and Q-NESTCAT r1–r3, verilator 5.052 `[<at] 3` (iverilog 13.0 and sv2v vvp syntax error)
* the `?:` door of §3.b string-door-pairs

### `Q-LETSTR` — a `let` with a string body is not typed as a string (`①`)
* slot: in row 74
* a `let` whose body is a string is not string-typed in elaborate: `expr_is_string_ast` (`elaborate/src/strings.rs:559`) answers false for a `let` name (no `let` arm; `lower_let_use`, `sva_decl.rs:38`, expands the body per use), so the use drops bytes in a concatenation or replication: `let LB = {a, "x"}; r = {"<", LB};` (a = "a") `[ax] 2`, verilator 5.052 `[<ax] 3`
* `let LS = fs; r = {2{LS}};` (fs returns "q") `F! L02 [] 1`, verilator `F! L02 [qq] 2`
* `let LF = f; r = {2{{LF}}};` (f returns "a") `F! NI7 [] 1`, verilator `F! NI7 [aa] 2`
* iverilog 13.0 "sorry: let declarations... are not currently supported", sv2v parse error
* IEEE 1800-2017 §11.12
* PRE 3e541d67 = Q-NESTCAT r1–r3
* silent-wrong
* the `let` door of §3.b string-door-pairs (X04, X10)

### `Q-STRMETH` — a string method on an element, or a chain on a module string, is no string part (`①`)
* slot: in row 74
* `expr_is_string_ast` (`elaborate/src/strings.rs`) knows a method on a string net, and `is_frame_string_method` one on a routine's `string` formal and a chain on its formals and a frame's locals (batch 10); three receivers are left, so the concatenation is packed and the method counts 8 bits
* an array or queue element: `{sa[1].toupper(), ">"}` (sa[1] = "Elem") prints `M>`, verilator 5.054 `ELEM>`; `{sq[0].toupper(), ">"}` (sq[0] = "Qel") `L>`, verilator `QEL>`, in a function and in a process
* a chain on a module's string: `{ms.substr(0, 2).toupper(), ">"}` (ms = "Abcd") `C>`, verilator `ABC>`
* a chain on a local of a static task (a module net once the task is expanded): `{"<", v.substr(0, 1).toupper(), ">"}` (v = "abcd") `AB>`, verilator `<AB>`
* iverilog 13.0 has no `toupper`
* IEEE 1800-2017 §6.16, §11.4.12.2
* a replication of such a method, `{2{s.toupper()}}` on a formal (s = "Abcd") `DD`, verilator `ABCDABCD`, waits on Q-STRREPEVAL; inside a nested concatenation, a `?:` or a `let` the method keeps the packed reading (`with_concat_held`) until Q-NESTCAT, Q-STRTERN and Q-LETSTR
* a relational of a concatenation reads packed bits: `{s, ">"} < "B"` (s = "Abcd") 0, verilator 1; only a concatenation that is a string by a method on a formal compares as a string
* silent-wrong
* the same comparison in a process and in every kind of routine: `{s, "z"} < "i"` with `s` `h` is 0, verilator 5.054 1; `==` and `!=` are right (batch 10's landing docs)

### `Q-STRNUL` — strings keep interior NUL bytes that IEEE removes (`① S`)
* slot: before 26
* a string holds no NUL (IEEE 1800-2017 §6.16, ieee1800-2017.txt:4470–4471; a literal's `\0` is removed,:4493–4495; `$sformat` / `$swrite` / `$sformatf` assign their result by the string-literal rules, §21.3.3:29185–29186): vita keeps interior and trailing NULs and strips leading ones (`sim-engine/src/value.rs:941` `from_str_bytes`, `:923` `to_str_bytes`) — `$sformatf("%c%c%c%c", 8'h00, 8'h01, 8'h00, 8'h00)` is `01 00 00` len 3 (IEEE `01` len 1; iverilog 13.0 = sv2v cut at the first NUL, len 0; verilator 5.052 keeps every byte, `00 01 00 00` len 4)
* `$sformatf("%c%c%c", 8'h41, 8'h00, 8'h42)` `41 00 42` (IEEE `41 42`; iverilog = sv2v `41`; verilator `41 00 42`)
* `$swrite` / `$sformat` of `"%c%c%c", 8'h00, 8'h41, 8'h00` `41 00` (IEEE `41`; iverilog = sv2v len 0; verilator `00 41 00`).
* Consumers: `%u` / `%z` into `$sformatf`, a nested `$sformatf`, and `$sformat` / `$swrite` into a string write nothing (`$sformatf("%u", 8'h41)` len 0, IEEE `41` len 1)
* row 26's licensed `%u` / `%z` node
* source: P-PCTU plan

### `26` — `$sformatf` as a task argument and inside `?:` is refused (`② S`)
* slot: after 74, the string half and Q-STRNUL
* §3.b `sformatf` — `$sformatf` as a task argument and inside `?:` (EL2 / EH1 tb `tb_top.sv:2488`; verilator ` #7\|x=3c`; iverilog and sv2v refuse the tb's ternary types) is E3009
* the row's first corpus witness (O12)
* fix as that row (a first cut was reverted at its review, 2026-10-20: the §3.b line names the prerequisites and the PRE silent-wrong in the lane)
* EH1, EL2 tbs
* PARKED 2026-10-27 after two blocking review rounds (r1 lenses, r2 design review), nothing landed, on defects pre-existing in shared code the row routes onto: the byte axis (26a r1 S1, r2 design F-Q1: every licensed node the engine renders equals its direct-form twin on main, 19 / 20 shapes; `%3s` of "\310\377a" `7 ef bf bd ef bf bd`, of "\303\210a" `4 20 c3 88 61`, iverilog = sv2v = verilator `3 c8 ff 61` / `3 c3 88 61`) → Q-STRBYTES (landed, §4.5.629)
* the arm axis (X1, F-Q2: a `?:` at x bit-merges strings and reals) → Q-XNONINT
* the elaborate half (F1, S2, F2, S3) → Q-STRTERN (row 74, with the parked Q-NESTCAT, after Q-DLYCAT)
* a licensed `%u` / `%z` node needs Q-STRNUL first (the string sinks' NUL policy; P-PCTU keeps every string sink at PRE)
* re-derived from measurement after them (METHOD last row), the attempt is not restored
* source: Q-STRBYTES re-plan D1

### `Q-STRWIDTH` — the empty string literal folds as 1 bit instead of 8 (`①`)
* the empty string literal `""` is folded as 1 bit (`elaborate/src/literal.rs` `str_const_from_bytes` width 0, then `c.width.max(1)` in `sim_ir::selfwidth`) where IEEE 1800-2017 §11.10.3 makes it `"\0"`, 8 bits, so `"" - 4'd1` is 15 instead of 255: sE_empty_minus_solo `wire [255:0] y; assign y["" - 4'd1] = a;` vita `S y=z1` ({y[255], y[15]}), iverilog = sv2v `1z`
* sE_empty_minus_vs255 (+ `assign y[255] = b;`) vita `01`, iverilog = sv2v `xz`
* sE_empty_minus_vs15 (+ `y[15]`) vita E3001, iverilog = sv2v = verilator `10`
* sE2 `"" - 1'b1` + `y[1]` vita E3001, iverilog = sv2v = verilator `10`
* the read sE3 `x["" - 4'd1]` vita `S r=0` (bit 15), iverilog = sv2v = verilator `r=1` (bit 255)
* a context-sized use (`localparam [15:0] V = "" - 4'd1` = 65535) is right
* the multi-driver check reads the same value as the store (no false overlap of its own)
* in a packed concatenation and `$bits` (re-measured 2026-10-27, PRE 9d60771d): `$bits("")` = 1 and `$bits({"P", "", "P"})` = 17, a 32-bit `w = {"P", "", "P"}` `%h` `0000a050`, where iverilog 13.0 = verilator 5.052 read 8 and 24 bits, `00500050` (IEEE 1800-2017 §11.10.3, ieee1800-2017.txt:12849: `""` is `"\0"`, one 8-bit character)
* `r = {"P", "", "P"}` into a string gives `[\xef\xbf\xbdP] 2` (iverilog = sv2v = verilator `[PP] 2`) and `$display("[%s]", {"P","","P"})` `[ \xc2\xa0P]` (all three `[P P]`)
* a `localparam` of that concatenation is E3009 (iverilog 24 bits)
* census the uses of `""` first (a string use stays empty: IEEE 1800-2017 §6.16, ieee1800-2017.txt:4470–4471)
* row 48: the core already reads `""` as 8 bits (`const_wide.rs` `str_lit_bits`), so two of its three constant ≠ run-time parity cells are this row (`({"" - 1'b1} == 255)` folds 4, runs 2)
* the `[%s]` exit needs no `render.rs` change (a NUL byte prints a space on all four tools: convert at the integral consumer)
* a V′ code row with no lane-2 file (outline local run log D5)
* pre-existing

### `Q-NANCANON` — real NaN sign and payload differ by platform (`① F`)
* slot: a wall-clock A/B stops every track
* real arithmetic produces a platform-dependent NaN sign / payload: a NaN made from non-NaN operands is the CPU's default NaN, `7ff8000000000000` on aarch64 and `fff8000000000000` on x86-64, so `0.0/0.0`, `inf-inf`, `0*inf` and `inf/inf` print differently on Linux CI and macOS (CI ubuntu-latest and RHEL9 at 9d60771d, `q8a_nan_from_zero_by_zero_control`: `W t=2 b=fff8000000000000` where macOS prints `7ff8000000000000`), against CONTRIBUTING's Linux = macOS byte-identical guarantee
* the vendored libm (arch-disabled) makes its invalid results the same way (`(x - x) / 0.0` in `$ln` / `$log10` / `$atanh`, `(x - x) / (x - x)` in `$pow` and real `**`, `0.0 / (x - x)` in `$asin` / `$acos`, `x - x` in `$sin` / `$cos` / `$tan` of an infinity)
* `$sqrt` (libm's generic `F::NAN`) and `$acosh` below 1 (through that sqrt) are bit-exact already
* measured on aarch64 only: every producer `7ff8000000000000` on native, vm and interp = iverilog 13.0 = verilator 5.052 (PROBE_CATALOG row "hyg-ci probe"), x86-64 by the CPU's default-NaN rule
* real -> int of a NaN is not a NaN (0)
* CONTRIBUTING's libm guard `sim-engine/tests/libm_determinism.rs` pins no NaN result
* fix: one canonical quiet NaN (`7ff8000000000000`) for a NaN produced from non-NaN operands on native / vm / interp / JIT, a census of every real-producing op (the four arithmetic ops, every libm call, conversions; `$bitstoreal` stays bit-exact), NaN results added to `libm_determinism.rs`, a perf A/B
* a NaN OPERAND's propagation (sign and payload; iverilog commutes `+`, `$sqrt` of a NaN drops its payload where iverilog and verilator keep it) is censused, not changed, by this row
* restores q8a's exact pin (`delayed_assign_value.rs`, interim: bit 63 masked)
* Q-FMTNEGNAN spells the sign this row decides

### `Q-BITSTYPE` — `$bits` of a constant expression sized from its type, not from a folded value (`① F` · state: `PARKED`)
* slot: PARKED 2026-10-29 behind row 74: its rule text is not a build spec — it failed review r4 and re-derives on row 74's operand-typing census
* slot: after 48
* slot: slot 42 is track 3's first free slot after rows 74 and 76
* scope: V′, `$bits` of a constant expression — IEEE 1800-2017 §20.6.2 gives `$bits(e)` the width of e's type without evaluating e (ieee1800-2017.txt:27389–27411), and a real has none (§6.24.3,:5769–5773)
* cause: today the steps decide it from a folded value, a keyword or a default (row 48's typing census, 11 sites: `bits_of_selfdet` `expr_special.rs:734`, `bits_of_view` `:802`, the unlimited walk's `$bits` arm `const_fn.rs:314`, the core's `const_wide.rs:1079`, `wide_selfdet_width`, `const_fn_ret_wsign`, `param_meta`'s untyped producers)
* witness: exit cells, PRE 01cac4b3 | iverilog 13.0 | sv2v → iverilog | verilator 5.052 (row 48 r3 / r4 probes): loud → value bt_t1 `$bits(RH ? 4'd1: 8'd2)` (RH real) E3009 | 8 | 8 | 8, bt_t2 `$bits((RH > 1) + 4'd1)` 4, bt_t6 `$bits(4'd2 ** fb)` 4, bt_t7 `$bits(2ns > 1)` 1 (all three), design3 sw_arms B1–B23, b_gen, b_pkg, b_late, b_ret
* witness: value → loud (a real has no width) bt_t9 `parameter real R4 = 4; $bits(R4)` 64 | 1 | refused | 64, bw_td (a `typedef real` name) the same, k_brv `real rv; $bits(rv)` 64 | 1 | refused | 64
* witness (E19, local run log, PRE 56c997be | iverilog 13.0 | sv2v → iverilog | verilator 5.052): value → loud at a replication count (not in the census): c02 `parameter real R = 4;` `{$bits(R){1'b1}}` two E3009 (a real-parameter count, a zero count) | `0000000000000001` | refused | `ffffffffffffffff`; a real variable (c01) or `localparam int N = $bits(R)` (c10) gives 64; cause `count_lowers_real_param` (`param_query.rs:131`) reads `$bits`'s operand
* witness: stays loud b_v1–b_v7 (`$bits(4'd2 ** 1.5)` E3009 | 4 | 4 | 64), bt_t3–bt_t5, bt_t10
* pins: must not move bt_t8 `$bits(PM)` over `parameter PM = (1.5 < 2) + 1` 32 (sv2v → iverilog and verilator 32, iverilog 33), k_bnet `logic [7:0] v` 8, k_barr `logic [3:0] a [5]` 20, k_bst a struct-typed name and its typedef 4, 4, k_benum 3, 3 (all four agree)
* the re-derive closes (review r3, r4): R3-F1 (an operand IEEE makes illegal is admitted and sized), R4-F2 (a sized cast of a real is illegal,:5662: k_szr1–k_szr4 `$bits(4'(2.5))`, `localparam int S = 4'(2.5)` E3009 | refused | refused | 4, 3), R4-F4 (a net, variable, array, struct, typedef or type-parameter leaf: its declared type), R4-F5 (each system call's operand legality,:27611,:27636,:27391,:27553: k_cnt `$bits($countones(1.5))`, k_isu, k_clg, k_bb E3009 where iverilog and verilator give 32 / 1 / 32 / 32), R4-F7 (`signing_operand_admitted` `select_scope.rs:363`, a site its callee selects, admits an imported real and an untyped alias of a real: k_sgimp `$bits($signed(PX))`, k_sgimp2, k_sgpa PRE 32, iverilog 1 or refused, verilator refuses), R4-F9 (k_bpa `$bits(PA)` over `parameter PA = R`, `parameter real R = 4`: PRE 32, iverilog 1, sv2v → iverilog refuses, verilator 64 — `param_meta`'s value-inferred tail `params.rs:795–796` over R's twin, not §6.20.2's type), and R4-F3 with Q-REALSPLIT
* status: pre-existing
* source: review r4 R4-F2 R4-F4 R4-F5 R4-F7 R4-F9

### `Q-REALSPLIT` — a constant region that mentions a real folds whole as real, not typed per node (`① F` · state: `PARKED`)
* slot: PARKED 2026-10-29 behind row 74: its rule text is not a build spec — it failed review r4 and re-derives on row 74's operand-typing census
* slot: after Q-BITSTYPE, 49 and 76, and Q-CHAINROUTE once filed
* V′, the real hand-off — the real evaluator folds a region that mentions a real whole in f64 (`const_real.rs:176–178` hands a subtree back to the integer fold only when it mentions no real; its compare arms `:226–253` answer 0.0 / 1.0 as a real operand), and an untyped binder takes the real domain only from a top-level real literal (`strings.rs:211`, `mentions_real_literal` `:395`), where IEEE 1800-2017 types each node from its operands (§11.8.1, §11.8.2, ieee1800-2017.txt:12672–12702; a conditional is real only by a real arm,:11391) and an untyped parameter from its value (§6.20.2,:5104–5106)
* cause: row 48's typing census, 22 sites: the mention gate and its CaseEq / InsideEq arms, the mention walks `expr_mentions_real(_opt)` and `mentions_real_literal`, the region tops (`const_truth_in_scope`, `const_int_via_real`, `const_rtoi_via_real`, `const_clog2_selfdet`, `const_eval_cast`, `override_real` / `expr_result_is_real`, `param_value_via_real`, `param_real_value` `strings.rs:246–250` / `:269`, `bind_one_param`), the delay lanes `const_eval.rs:1320` / `:1469` / `:1566`, `override_top_meta`'s `==?`
* exit cells, PRE 01cac4b3 | iverilog | sv2v → iverilog | verilator: silent → value `((1.5 < 2) + 2) / 2` at a `localparam int`, a generate-if `== 1` and a delay 2 / false / 3 (all three 1 / true / 2), r1_realparam `R1=1.500 R2=2.000 Q=3` | `R1=1.000 R2=1.500 Q=2` (= sv2v = verilator), r1_typedef and r1_untyped2 A1 2 | 1, r1_unit A3 2 | 1, r1_scopes2 2 | 1, r1_cond `(RC ? 3: 0) / 2` 2 | 1, rs_twin3b `((R / 8 > 0) + 2) / 2` over `parameter real R = 4.0` 2 | 1 | 1 | 1, k_pa `parameter real R = 4; parameter PA = R;` `PA * 3 / 8` and `(PA / 8 > 0) + 2` 1, 2 | 2, 3 (all three; review r4 R4-F6: PA binds integral through R's twin, IEEE makes it real)
* witness: loud → value rs_unt_arith `parameter PU = 1.5 + 1;` E3009 | `Q=1.250 A=5 B=4` (= sv2v = verilator), k_pa2 (`R = 4.0`) E3009 | `A1=2 A2=3` (all three)
* witness: value → loud rl_caseeq `(1.5 === 1.5) + 2` 3 (Table 11-1,:11374–11375; iverilog refuses, verilator 3)
* note: when the filed V′ rows' real-leaf region lifts with it, k_shx (§2 l.196, PRE 1; iverilog 0, verilator x) leaves PRE's value
* pins: must not move bt_t8b `D8=0 E8=7 PM=2`, rs_unt_cast `Q=1.000 A=6`, rs_twin3b A2 2, k_in1–k_in6 (`(1.5 inside {1.5, 2.5}) + 2` 3 and five more shapes: vita = verilator = IEEE; iverilog has no `inside`), k_pax 1
* the re-derive closes (review r3, r4): R3-F1, R4-F1 (`inside` on a real is legal — a singular left operand, a real compared with `==`, a 1-bit result::11379,:11349,:12064,:12074), R4-F2 (a sized cast of a real is illegal,:5662: k_szr1–k_szr4, verilator 3 / 4), R4-F3 (a bare imported name is real only by its innermost binding — the import lane's real twins recorded where `apply_import_consts` mints them, `package.rs:1387`; `names_imported_real` is decline-only, `override_type.rs:99–100`, and stays the keep-PRE test; an envw local first: k_sh1–k_sh4, k_sh2, k_sh6), R4-F6 (an untyped alias of a real), R4-F11 (an untyped string-literal parameter is an 8n-bit integral, not `string`: §6.20.2, §5.9; k_bstr `localparam PS = "abc"; localparam int B6 = $bits(PS);` E3009 "undefined name `PS`" on PRE 719e37d2, all three `B6=24`; the real-returning call's consumers: §2 "Real" first line)
* status: pre-existing
* Q-XFALLBACK's lens witnesses `, X16 = `16'd1 % (16'hFFFF + 16'd1)`): a real literal under `$rtoi` denies the region its certificate (c1), so it stays silent (b1 / b1b `localparam int CV = (X + 1) + $rtoi(2.7);` 4, iverilog 0, verilator x; IEEE's `int` reads the x as 0; its keep pin `keeps_b1b_rtoi_real_literal_known_wrong` is §4.5.632's only killer of mutant M27, so a fix that moves b1b re-kills M27 first), an x into a real parameter (review N-5 m4_real_from_x `localparam real P = X16;` 1.0, iverilog, sv2v and verilator 0.0) and a real sum over an x (N-4 m4_real_int_mix `X16 + 0.5` E3009, all three 0.5)
* a package's `parameter real` divides as an integer: `parameter real X = 3` with `((X / 2) == 1)` (v_r, local run log) `R 1`, oracles `R 0`
* PRE 79814020 and main's e0888973 alike
* source: review r4 R4-F1 R4-F2 R4-F3 R4-F6 R4-F10 R4-F11

### `Q-REALTWIN` — an exact real parameter's integer twin is read as an integral name (`① F` · state: `PARKED`)
* slot: PARKED 2026-10-29 behind row 74: its rule text is not a build spec — it failed review r4 and re-derives on row 74's operand-typing census
* slot: after Q-REALSPLIT: removing the twin read first sends rs_twin3 into the whole-region fold and turns its right 1 into 2
* symptom: V′, §2 "Real" (the import lane's twin) — an exact real parameter is also bound as an i64 twin in the integral maps (`instance.rs:720–738`, the generate and package binders, the import lane `apply_import_consts` `package.rs:1387`, the interface view, overrides `params.rs:1726`), and the integral walks read the twin as an integral name: `parameter real R = 4;` `R / 8` is 0 where iverilog, sv2v → iverilog and verilator give 1
* cause: row 48's typing census, 15 producer and reader sites
* exit cells, PRE | iverilog | sv2v → iverilog | verilator: silent → value r1_twin `gi=F|A1=0 A2=1 A3=0 A4=2 A5=6` | `gi=T|A1=1 A2=1 A3=1 A4=3 A5=5` (= sv2v = verilator), r1_twin2 `gc=ZERO p=0` (verilator `gc=DEF p=1`, iverilog refuses), r1_tdtwin A1, A3 0, 0 (iverilog and verilator 1, 1), rs_twin3 A2 `((R / 8 > 0) + 3) / 2` 1 | 2 | 2 | 2, mx_xc_td B2 0 | 1 | 1 | 1, mx_pc_td C1 -56 | -55 | -55 | -55, im_exact / im_wild (`import p::PX;` / `import p::*;`) A1 0, A3 2 (iverilog and verilator 1, 3), k_impfn (a constant function's `return PX / 8 * 16;` over the wildcard-imported real) 0 | 8 | 8 | 8 (review r4 R4-F10)
* witness: silent → loud rs_twin6 `logic [R / 8 + 1: 0]` 2 bits (iverilog 3, verilator refuses)
* pins: must not move rs_twin3 A1 1, rs_twin4 (`gi=T bw=4 asz=4`; a strict §6.9.1 reading,:4258, would refuse it too: owner question O29), r1_tdtwin A2 1, im_exact / im_wild A2 1, mx_xc_td B1 1, mx_pc_td C2 -44
* fix: the re-derive closes (review r3, r4): R3-F2, R4-F3 (the import lane typed by its innermost binding: k_sh1–k_sh7), R4-F7's twin admission (`signing_operand_admitted`'s parameter arm `select_scope.rs:381–382`)
* status: pre-existing

### `Q-HIERSTR` — a hierarchical string inside a concatenation or relational prints wrong (`②`)
* slot: after 74 and 75
* symptom: a hierarchical string in a concatenation or relational: `{c ? u.s: t, "!"}` with c = 1 prints `[\x01!] 2` (verilator 5.052 `[U!] 2`), with c = 0 `[!] 1` (verilator `[T!] 2`)
* witness: `(c ? u.s: t) < "TT"` with c = 1 `1` (verilator `0`)
* oracles: iverilog aborts (`eval_vec4.c:1360`)
* IEEE 1800-2017 §11.4.12.2
* note: its x lines (`== "U"` `x x`, hand `0 1`) are Q-XNONINT's, the typing of `u.s` is Q-STRTERN's classifier
* evidence: PRE 9d60771d

### `Q-STRCMPCAT` — a one-element concatenation over a string `?:` compares as packed, not string (`②`)
* slot: after 74
* symptom: a single-element concatenation `{X}` over a string `?:` compares packed: `c = 1; s = "ab"; b = ({c ? s: "xy"} < "b")` `0`, verilator 5.052 `1` = hand IEEE 1800-2017 §11.4.12.2 (a concatenation with a string operand is a string) and the string compare
* evidence: PRE 9d60771d

### `Q-CAREALCTX` — an integral expression driving a `real` by continuous assign uses 64-bit context (`①`)
* slot: after 74
* symptom: an integral right-hand side driving a `real` through a continuous assignment is evaluated at the destination's 64 bits, not self-determined (IEEE 1800-2017 §11.8.1): `logic [7:0] a = 0; real r, u; assign #2 r = ~a; assign u = ~a;` reads `r=18446744073709551616.000000` on every backend and `u` the same on vm and interp (native `u=255.000000`), iverilog = sv2v = verilator `r=255.000000 u=255.000000` (N01)
* witness: `a + b` with 200 and 100: vita `r=300.000000`, the three `44.000000` (N02)
* cause: the sites that miss `width::lvalue_targets_real`: `sched/scan_arm.rs` `ca_native` context width and `schedule_delayed_cas`'s native arm (`lvalue_width`)
* status: pre-existing (PRE = BASE = ENG-1c)

### `Q-RDYNELEM` — a write to a `real` dynamic-array element converts at the wrong width (`①`)
* slot: after 74
* symptom: a direct write to a `real` dynamic-array element converts at the wrong width: `rd[1] = b8 + c8` stores 300 on every backend (vl 44, the 8-bit sum)
* witness: `rd[1] = w64` stores -1.0 on native (vm / interp / vl 1.8e19), a backend split
* evidence: PRE = ENG-1b
* fix: the element store takes the integral-to-real conversion of a whole `real`

### `Q-CONVT0` — a continuous copy converting real and integral takes a spurious time-0 event (`①`)
* symptom: a continuous copy that converts between `real` and an integral type (`real c; assign c = lv;`, `assign w = r;`) takes a time-0 event where iverilog has none, and a same-delta read sees the old value (vita = verilator, iverilog the new value)
* note: input to ENG-1b's time-0 rule
* fix: a destination / root kind check inside `sim-engine/src/alias.rs` `copy_alias` before such a driver joins the copy nets
* note: size S

### `Q-FMTNEGNAN` — a negative NaN prints without its sign under `%f` (`①`)
* slot: after Q-NANCANON
* symptom: a NaN whose sign bit is set prints `nan` under `%f` (vita `nan=nan`; iverilog = sv2v = verilator `nan=-nan`, as glibc's printf)
* cause: `render.rs` `nonfinite_c` and `vcd_writer::fmt_g` spell every NaN `nan`
* fix: census first: the other specs, the `+` flag (pinned: a NaN takes no `+`), the VCD spelling and the NaN producers' sign on each oracle
* scope: render only
* note: size S

### `Q-ESCSCOPE` — `%m` keeps an escaped identifier's backslash (`①`)
* symptom: `%m` keeps an escaped identifier's backslash: `initial begin: \blk+1 $display("M3 [%m]");` prints `M3 [top.\blk+1]` (PRE 9d60771d and Q-STRBYTES §4.5.629 alike, native and vm) where iverilog 13.0, sv2v → iverilog and verilator 5.052 print `M3 [top.blk+1]`
* IEEE 1800-2017 §5.6.1 (ieee1800-2017.txt:2852–2853: the leading backslash and the terminating white space are not part of the identifier)
* witness: a non-ASCII escaped name the same (`begin: \bé` `%12m` `top.\b\xc3\xa9`, iverilog = sv2v `top.b\xc3\xa9`)
* fix: census the scope-name producers `%m` reads (the escaped spelling is kept for the source)
* row 33 r3 (PLAN4 F1): every resolver reads `\x ` and `x` as two names, so legal programs are refused (the parser keeps the backslash in `Ident.name`, `hdl-ast/src/lib.rs:115-118`): `\f ` for `f` (r_call_ep) and `f` for `\f ` (r_call_pe) E3010 `call to undeclared function`, verilator and iverilog `R 7`
* nets, parameters and labels (r_net_ep, r_net_pe, r_param_ep, r_label_ep) E3010
* types (r_type_ep, r_type_pe) E2002
* `\p::X` and `p::\X ` (r_pkg_ep, r_pkg_pe, r_pname_ep) E3009
* `import p::\X ` (r_imp_ep) E3009 + E3010
* a duplicate is accepted: `localparam int \X = 5; localparam int X = 6;` (r_dup_pe) `R 6`, all three refuse the duplicate, w_escdup3c `R 14 15`
* PRE = r3
* local run log, p3
* an escaped identifier the parser does not end at white space (row 33 lens r3, lens3-diff N4; local run log): `logic \"q = 1'b1;` E1013 `unterminated string literal` (e27_quote; verilator `R ok 1`), `'{\a: 1'b1, b: 1'b0}` E2002 `expected an assignment-pattern key naming a member of this struct` (e21_patkey; verilator `R ok 2`)
* PRE = r3 = main's e0888973
* source: lens r3 diff N4
* batch 9 (§4.5.658, Q-NETBIND U2, 1cbcf208): an escaped identifier whose body is a simple identifier and no Table B.1 keyword IS that identifier (IEEE 1800-2017 5.6.1): the lexer hands `\w ` to the parser as the identifier `w`, `--top` / `-G` / `--param` names take the same rule, `.vu` format_version 39; the simple-body lines above (r_call_ep, r_call_pe, r_net_*, r_param_ep, r_label_ep, r_type_*, r_pkg_*, r_imp_ep, r_dup_pe, w_escdup3c) now run as their plain twins (115 VALUE rows, each equal to its plain twin by the row's premise and the boundary's soundness review sample); `--probe top.\u1.x` naming a simple name is refused after it (owner, 2026-12-16), with no normalization
* left (non-simple bodies, pre-existing, PRE = POST): `%m` keeps the `\` of a non-simple name (`top.\1x`, `top.\g[1][0]`; iverilog = verilator `top.1x`; F-PCTM-NONSIMPLE, this entry's headline); VCD splits `\a.b` into `$scope \a` + `b` where both oracles keep one scope (F-VCDSPLIT); an enum label's `.name()` of a non-simple label unescapes it as a string literal (`\n.x ` → a line feed + `.x`; F-ENUMNAME); the corpus runner's `forward_ref.rs` lexes `\a ` and `a` as two names (an admission scanner, no vita output; F-FWDREF); a procedural `assert property` action block's local is not scoped (F-E6, Q-MDRVMIX's)
* a diagnostic at a simple-body escaped name now names the body's column (+1 against the `\`; U2's span rule): verilator points at the `\`

### `Q-PCTM` — `%m` of a static task in a generate block (`①`)
* symptom: a static task declared in a generate block prints `top.gi[0]$st` for a block `gi` without a loop and `top.g[0]$t` in a loop; iverilog 13.0 `top.gi.st`, `top.g[0].t`, verilator 5.054 `top.gi.gi.st` (G1c_gen_task_static, GM3_gen_static_delay)
* right since batch 10 (17f73220): `%m` after a wait in an automatic or a static task, in two instances, two generate blocks and after an in-body `@(*)`, and `%m` of a process while a task waits; since 2ad8a7f8 also `%m` of another process and of a `final` block after a `$finish` inside a task
* status: pre-existing (batch 9's binary and batch 10's at `17f73220` print the same)
* IEEE 1800-2017 §21.2.1.6:28900-28902 (the name of the subroutine that invokes the system task)

### `Q-PCTCXZ` — `%c` of a value with x or z bits prints a NUL byte (`①`)
* symptom: `%c` of a value with x / z bits prints the NUL byte: `b = 8'b1010_xz01; $display("[%c][%s]", b, b)` writes `[\x00][\xa1]` (PRE 9d60771d = Q-STRBYTES §4.5.629, native vm interp) where iverilog 13.0 = sv2v → iverilog read x / z as 0 for both, `[\xa1][\xa1]` (verilator 5.052 stops the time step's output at the NUL: blind)
* pins: vita's own `%s` of the same value reads x / z as 0
* pins: all-x `8'bx` is `\x00` on vita and iverilog
* IEEE 1800-2017 Table 21-2 (ieee1800-2017.txt:28681) gives `%c` no x / z rule (hand: x / z → 0, as `%s` and `%u`,:28660–28661)
* witness: sweep source `emb__sim-engine_src_native_kernel_tests__587a7dc69f` line 1

### `Q-ATOREAL-WS` — `atoreal` and the constant `ato*` folds skip Unicode whitespace (`① S`)
* symptom: `str.atoreal` skips Unicode whitespace: `parse_real_prefix` (`sim-engine/src/eval/eval_core.rs:237`) decodes lossily and `trim_start`s, so NBSP + "1.5" (`string'(40'hC2A0312E35)`) is `1.500000` (PRE 9d60771d) where iverilog 13.0, sv2v and verilator 5.052 give `0.000000` (an ASCII space gives 1.5 on all four)
* symptom: the elaborate-time fold has the same root: `elaborate/src/const_str.rs:341` decodes lossily and `trim`s for `atoi` / `atohex` / `atooct` / `atobin` of a constant string, so `localparam string S2 = "\302\2407"; S2.atoi` is 7 (PRE 9d60771d) where iverilog 13.0 and verilator 5.052 give 0 and the runtime form gives 0 everywhere (Q-STRBYTES z12 K2; boundary B18, left byte-identical by Q-STRBYTES)
* fix: skip ASCII whitespace only (C `isspace`) in both, with a census of the other `ato*` methods and `$sscanf` `%f` / `%e` / `%g`

### `Q-DISTN` — `$dist_normal` and `$dist_chi_square` differ from the standard's algorithm (`①`)
* symptom: `$dist_normal` / `$dist_chi_square` differ from iverilog = sv2v = verilator for every destination (X_int_dn vita -1, oracles -2; X_int_dc 19 vs 1)
* evidence: PRE = ENG-1b
* IEEE 1800 §20.15.2 (the reference C code)
* fix: port the standard's algorithms bit-exactly
* `$dist_exponential(s, 30)` from seed 1 gives 3 where both oracles give 4 at the sixth draw: the result is cut, not rounded to the nearest (Annex N: `i=(long)(r+0.5);`)

### `Q-CAPE3009` — a delayed capture into a hierarchical `real` from an integral source is refused (`②`)
* symptom: a capture (`y = #d rhs`, `y = @(ev) rhs`) into a hierarchical `real` / `realtime` destination from an integral, signed, `$random` or `$dist_*` source stays loud: the capture-width record `AtMost` refuses the 64-bit target (`edge_gate.rs`) and the text ("holds the right-hand side at 32 bit(s)") names the integral temp, not the type
* evidence: PRE = ENG-1b
* fix: size the capture from the retyped destination
* source: ENG-1b r1 lens-sound N3 (HX_int, HX_dist, HX_random, HX_str_to_int, HX_cap_real_elem_hier), r1 lens-diff N5, r1 BUILD (HX_cap_real_hier)

### `Q-STRFMTARG` — a string variable as `$display`'s first argument is used as a format (`②`)
* symptom: a string variable as `$display`'s first argument is used as a format: `s = "S=%0d"; $display(s, x)` prints `S=7` (= iverilog 13.0 = sv2v), verilator 5.052 `S=%0d 7`
* witness: `$display("[", s, "]")` `[S=93` (= iverilog = sv2v), verilator `[S=%0d]`
* witness: a format built in a variable (`f = {"@G1 ", string'(8'hC8), " %0d\|"}; $display(f, 5)`) prints `@G1 \xef\xbf\xbd 5\|` (iverilog = sv2v `@G1 \xc8 5\|`), verilator `@G1 \xc8 %0d\| 5`
* note: IEEE 1800-2017 §21.2.1 (ieee1800-2017.txt:28576–28578: a string-typed argument with no format specification is a character string) and §21.2.1.2 (:28619–28621: format specifications live in string LITERAL arguments) side with verilator (ruled 2026-10-27)
* evidence: PRE 9d60771d

### `Q-STRPORT` — a `string` input port runs silently wrong where the manual says it is refused (`①`)
* symptom: a `string` input port is silent-wrong where the manual says a string port stays loud (006_limitations "Strings \| a string as a port"): `module ps(input string si); always @(si) $display("[%s]", si); endmodule` bound `.si(v)` with v = "PP" then "QQ" prints `[ ]` then `[]` (also through `.si(c ? v: s2)`), verilator 5.052 `[PP]` / `[QQ]`
* oracles: iverilog 13.0 and sv2v → iverilog refuse `Net 'si' can not be of type 'string'` (IEEE 1800-2017 §23.2.2.3, ieee1800-2017.txt:32217-32219: an input port with no port kind is a net, and a net cannot be a string)
* symptom: the legal `input var string si` is E2002 in vita (`expected ')', found keyword 'string'`), iverilog `sorry: Port si of module ps with type string is not supported`, sv2v drops `var` (then iverilog refuses the net), verilator `[PP] 2` / `[QQ] 2`
* evidence: PRE 01cac4b3 (crates = 807a280b), native, vm and interp
* fix: refuse `input string` as documented (iverilog's line), then decide `var string` ports (support or a named refusal)
* fix: census the port-kind defaulting first
* symptom: second port class, an ANSI port's default value: `input logic [5:0] pol = 6'd8` left unconnected is W3056 and `A a=x` where iverilog, sv2v → iverilog and verilator give `A a=1` (IEEE 1800-2017 §23.2.2.4; local run log, c6/al_def)
* note: row 41 refuses the `=` after an alias port so the class gains no opening
* note: F if the fix changes port binding — set at grounding

### `Q-XAGG` — an unpacked struct `?:` at an x condition is merged bit by bit (`①`)
* symptom: an unpacked struct `?:` at an x / z condition is merged bit by bit as a packed vector: `typedef struct { logic [7:0] a; logic [7:0] b; } s_t; c = 1'bx; sr = c ? s1: s2;` (s1 = {11, 22}, s2 = {11, 33}) prints `11 XX` where IEEE 1800-2017 §11.4.11 (ieee1800-2017.txt:11964-11971) returns Table 7-1's unpacked-struct value (:6390-6392: each member's default, 'X for a 4-state member), `XX XX`
* pins: equal structs (`11 22`) are right
* oracles: sv2v → iverilog `11 XX` (sv2v packs the struct: not an oracle for the unpacked rule), verilator 5.052 `11 33` (2-state), iverilog `sorry: Unpacked structs not supported`
* oracles: hand only
* evidence: PRE 01cac4b3

### `Q-SCANXZSRC` — a `$sscanf` source with x or z bits converts instead of returning EOF (`①`)
* symptom: a `$sscanf` source with x / z bits converts where IEEE 1800-2017 §21.3.4.3 (ieee1800-2017.txt:29340–29341: "If the format string or the str argument to $sscanf contains unknown bits (x or z), then the system function shall return EOF (-1)") returns -1: `sx = {8'h35, 8'h41, 32'hxxxxxxxx}; n = $sscanf(sx, "%d", a)` prints `1 00000005` (PRE 01cac4b3 = iverilog 13.0 = sv2v → iverilog), and `sz = {8'h35, 40'hzzzzzzzzzz}` the same
* oracles: verilator 5.052 `1 00000005` on x, `-1 11111111` on z
* witness: `%c` the same split (`1 00000035`; verilator on z `1 00000000`)
* pins: the `%d%*u` / `%c%*u.` twins equal their `%*u`-free formats on every lane (§4.5.630 keeps them)
* note: the format-string half of the clause is unmeasured
* oracles: hand IEEE only (both runnable oracles agree with vita on x)
* status: pre-existing

### `Q-PCTC-ENG` — `%C` in a scan format is not read (`①`)
* symptom: `%C` in a scan format is not read: the engine has no `C` arm (`sim-engine/src/sched/scan_arm.rs:408` `_ => break`), so `$sscanf("A", "%C", a)` returns `0 11111111` and `$sscanf("AB", "%C%c", a, b)` `0 11111111 xxxxxxxx` (PRE 01cac4b3) where IEEE 1800-2017 §21.3.4.3 (ieee1800-2017.txt:29273: "%c (or %C)") reads `%c`: verilator 5.052 `1 00000041` / `2 00000041 00000042`, vita's own `%c` `1 00000041`
* oracles: iverilog 13.0 rejects it (`$sscanf was given an invalid format code: %C`, as every upper-case letter)
* note: §4.5.630's head walk passes `%C` as a letter the engine lacks (a `%u` after it is never reached, kept)
* status: silent-wrong, pre-existing

### `Q-SHORTREAL` — `shortreal` is not supported (`②`)
* slot: §8: reopens on a target design
* symptom: `shortreal` is a parse error (E2002) in vita
* oracles: every oracle runs it
* IEEE 1800 §6.12
* fix: size the type (parse, 32-bit IEEE 754 storage, conversions) before a slice

### `Q-STREMPTY` — an empty string literal in a string concatenation is sized as one bit (`①`)
* symptom: an empty string literal in a string concatenation is sized as one bit: `r = {"H", ""}` prints `[\x90] 1` (0x48 shifted left by one), iverilog 13.0 = sv2v = verilator 5.052 `[H] 1`
* IEEE 1800-2017 §6.16 (ieee1800-2017.txt:4530, `b = {"H",""}; // yields "H"`)
* evidence: PRE 01cac4b3 = Q-NESTCAT r2

### `Q-STRREPNC` — a string replication with a non-constant multiplier is refused (`①`)
* symptom: a string replication with a non-constant multiplier is refused: `r = {n{t}}` and `r = {{n{t}}, "x"}` (t = "ab", int n = 0) are E3009 "a non-constant replication count on a string is unsupported" (`string_concat_special`, `elaborate/src/strings.rs`; the string `Replicate` arm, `elaborate/src/expr_main.rs`), verilator 5.052 `RT [] 0` / `RN [x] 1`
* oracles: iverilog 13.0 "A reference to a net or variable (\`n') is not allowed in a constant expression."
* oracles: IEEE 1800-2017 §11.4.12.2 (ieee1800-2017.txt:12048-12052: "In the case of string replication, a non-constant multiplier is allowed.")
* evidence: PRE 01cac4b3 = Q-NESTCAT r2b
* note: `$size` of a fixed-size array is a constant (IEEE 1800-2017 §20.7, ieee1800-2017.txt:27516–27519) that the string route does not fold: `int arr[3]; r = {$size(arr){s}}` (s = "ab") is this E3009, iverilog 13.0 = sv2v = verilator 5.052 `[ababab] 6`, where the packed route folds it (`{$size(arr){8'h41}}` `414141` on all four)
* witness: the nested `{$size(arr){{s}}}` is `[bbb] 3` on PRE 3e541d67 (Q-NESTCAT) and this E3009 on Q-NESTCAT r1 / r2b — wrong → loud, its direct twin's answer (Q-NESTCAT r3 lens c21, b22; local run log)

### `Q-FRAMEREAL` — a real assigned to an element of a frame-local array is not rounded (`①`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* a real assigned to an element of a frame-local array is not rounded: in `function automatic int f; int v [2]; v[1] = 2.5; …` `v[1]` reads 0
* verilator, sv2v → iverilog and iverilog 3, as a module element and a frame-local scalar 3
* IEEE 1800-2017 §6.12.2
* silent wrong on PRE
* PRE 79814020 and main's e0888973 alike

## K6 — Engine and process semantics (42)

### `Q-FORKARM-HIDDEN` — a fork arm reading a parent variable only through a hierarchical operand panics (`①`)
* slot: after 75
* symptom: a Case-A fork arm in a frame task that reads a parent variable only through a deferred hierarchical operand (`u.m[l]` in a `$display`, a branch, a delay, a system task) panics `frame_eval.rs:361` on every backend (S1br S1dl S1rd S1rd_none S1sys S1wr; iv = s2v = vl agree on S1rd S1wr S1br S1dl, the local twins run right)
* status: loud, pre-existing (PRE = POST)
* fix: re-decide the arm admission after the resolve passes
* note: prerequisite of Q-FRAMESTAR

### `Q-ARMWRITE` — fork arm admission tests touching the waited variable, not writing it (`①`)
* a frame task's fork arm admission asks whether an arm touches a variable the wait reads (`classify_one_arm`), not whether it may write it while the wait pends: a read-only arm, or an arm of a `join` that ends before the wait, cannot change it (DJ_hsel DRJ_hsel DRA_hsel DJ_h DR_h DJ_nc DR_nc DR_nc_d: right at PRE, iv = s2v `F t=1 l=1 \| W t=5 y=2 z=3` on DRJ_hsel), while a writer arm racing the wait can (FforkIf A2b N1_arm N1_sscanf: hand-IEEE / vl twin)
* fix: a writes-only arm walk with the join mode and reachability to the wait, system-task destinations included
* IEEE 1800-2017 §9.3.2
* note: prerequisite of Q-FRAMESTAR

### `Q-FRAMEWAKE` — a write of a frame task's own variable wakes no in-frame level wait (`① F`)
* symptom: a write of a frame task's own variable wakes no in-frame level wait (the engine's level wait wakes on module-net writes only), so a frame task whose `@(*)` / `wait` reads a variable a fork arm writes is refused (`VITA-E3009`) when the wait's set holds it
* witness: when it reaches the wait only through a nested task call's argument or a hierarchical operand the task runs instead: Fhtask_forkarm warns `VITA-W3056` and never wakes (`A end q=x`, iv = s2v `q=7`), A2b panics `run.rs:1644` (hand `y=1`), FforkIf never wakes and does not warn (`A end y=x`, hand `y=4`; iv crashes, s2v and vl refuse)
* scope: sim-engine
* note: prerequisite of Q-FRAMESTAR

### `Q-FRAMESTAR` — ENG-2's frame-body part: the read set of an in-body `@(*)` (`① F`)
* slot: after 75, Q-FORKARM-HIDDEN, Q-ARMWRITE and Q-FRAMEWAKE
* ENG-2's part for frame bodies, parked at its round 4 (three blocking findings on one axis: the frame classify decides before the resolve passes add the reads of a deferred hierarchical operand): an in-body `@(*)` in a frame body — an automatic or recursive task, a class method, a function body, and a static task the design calls hierarchically or through an interface (ST2 `u.st`, ST5 `i.st`, ST9 called both ways; N38_hier_stask_site_p E21d_hier_stask_cmp E21f_hier_stask_zero) — keeps the set and the `VITA-W3056` it had before ENG-2 — the walk restored verbatim at round 5 (`frame_star_read_set`, f9f8ebeb `ast_query.rs:616-700`): an inlined static function's, void function's or task's body reads instead of the call's arguments, a compound assignment's lvalue read, no nested task call's argument, no hierarchical operand — = PRE on every frame-body cell measured at round 5, native vm interp
* the §9.4.2.2 list rounds 1-3 gave these sites goes back to PRE: wrong at PRE, right with the list (POST = iv = s2v where they run): T1o T1r T2 T2v T3 T2z T3z W1 W3 W4 W5 W6 W9 X12 X13 X14 B12 (T2 `@(*) y = sf(a)` with `sf` reading `g`: PRE `W t=3 y=2`, iv `W t=5 y=5`), ST2 ST5 ST9 (`@(*) y = sf` with `sf` reading `g`: PRE `W t=3 y=3`, iv = s2v `A end y=x`), N38_hier_stask_site_p (PRE `P t=3 y=2`, iv = s2v `P t=5 y=5`), E21f_hier_stask_zero (PRE `P t=3 y=3`, iv = s2v `A end y=0`), split oracles T1m W2 X15 E21d_hier_stask_cmp (iv = list, s2v = PRE; E21d PRE `P t=3 m=2`, iv `P t=5 m=5`), no oracle T1 T1i B13 (B13: PRE wakes one instance on another's net through a stale `(process, block)` key)
* pins: PRE-right shapes rounds 1-4 refused (`VITA-E3009`: an argument the inlined body ignores counted as a read of the task's own variable) are right again: W7 X7e X7f X7g X7h X7i B1e B2b B3 B4 B9 B11 (PRE = iv = s2v, W7 `W t=5 y=4`; B9 hand-IEEE), B5b (refused for its `disable fork` again) — the list must keep them
* lost against ENG-2 round 3: a hierarchical task enable or select-write warns W3056 and never wakes (Fhtask_mix iv `q=3`, Fhtask_mod, Fhtask_forkarm iv `q=7`, Fhselw_forkarm iv `m3=9`, A1c, B1m), a nested task call's argument is not waited on (KP_F2_FRAME_DIRECT and KP_F2_FRAME_DIRECT_local s2v `C t=5 o=1`; N15_split hand `y1=7`, PRE `A end y0=x y1=x`; and, the argument the task's own variable a fork arm writes, round 3's E3009 now W3056 or never wakes: Fhtask_loc hand `q=7`, Floc_forkarm_call iv = s2v `q=7`, Fhtask_mix_loc iv = s2v `q=3`, LS_c__B1 hand `y=7`; W7w_ign_loc_forkw, whose inlined static function ignores the argument, is round 4's E3009 and PRE's `W t=5 y=4` again, hand §9.4.2.2 `W t=3 y=2`, iv aborts vthread.cc:3793, s2v parse error), a hierarchical read panics `run.rs:1644` (I02 I11 Dhier2 Fhsel_nofork X1 h_callee_inbody_hsel W2st; iv `W t=5 y=6` on h_callee_inbody_hsel, iv = s2v `A end y=9` on W2st)
* witness: A2 A2u A2b A5 A8 printed a wrong value on round 3 (A2 `y=0`, hand `y=1`; A2u `1`, hand `9`; A2b `x`, hand `1`; A5 `00000000`, vl twin `10000000`; A8 `x`) and panic `run.rs:1644` on PRE and now (a loud gain, not lost)
* witness: a hierarchical read panics `run.rs:1644` (vm / interp `propagate.rs:189`) on PRE, round 4 and now, not fixed by ENG-2: ST2h ST5h (`@(*) y = w.q` in a static task called `u.st` / `i.st`, iv = s2v `W t=3 y=6 | A end y=6`; the locally called twin ST1h runs right), E21b_hier_stask_hierread (iv = s2v `P t=5 y=0 | A end y=6`), E31b_hier_param_only (`@(*) y = u.P`, iv = s2v `A end y=0`)
* witness: also wrong at PRE and now: Fwait_hsel (`wait (u.m[l] == 4)` in a fork arm, iv = s2v = vl `y=4`, every vita `y=x`) and A1b (a fork arm writes `l`, vl twin `W t=2 y=7`) and B7_ff_callee_ign (PRE = now `A end y=x`, rounds 1-4 `VITA-E3009`, iv = s2v `W t=5 y=4`; its non-tail twin B7t_callee_ign_nontail is right: a call at the end of a body, repaired in batch 10, 70547760)
* pins: the pin `fhtask_mix_park_hier_task_enable_in_an_automatic_task_warns_at_lowering` holds PRE's wrong `q=x` with W3056, labelled known-wrong, as mutant MP1's only killer: it flips when this row lands
* pins: PRE-right shapes the round-3 rules refused stay right (SK1 = iv = s2v, K1_ftask, H3b_loc, DJ_nc, DR_nc)
* note: prerequisites Q-ARMWRITE, Q-FRAMEWAKE, Q-FORKARM-HIDDEN
* IEEE 1800-2017 §9.4.2.2
* source: r4 design review F-ARM, r4 lens-sound S-WALK, r4 lens-diff D1 / N1 / N2, r5 lens-sound N-SCOPE / N-PINFHM, r5 lens-diff D-N1 / D-N2 / D-N3
* witness: `@(*) show(a);` in an automatic task never wakes; iverilog 13.0 wakes at the write of `a`, verilator 5.054 refuses the form

### `Q-HIERCOMPOUND` — a compound assign to a hierarchical lvalue in `always @*` reads its own copy (`①`)
* slot: after 75
* symptom: an `always @*` compound assignment to a hierarchical lvalue (`always @* u.v[0] \|= m;`) reads the lvalue's implicit copy: the compound marker decides by net identity at lowering, which the deferred placeholder lacks
* witness: PRE = POST = sv2v = verilator `A end v=01`, iverilog and the local twin (`v[0] \|= m`) `v=00`
* status: pre-existing
* IEEE 1800-2017 §9.4.2.2 (the identifiers in the statement; an lvalue-only identifier is not read)
* fix: mark the deferred right-hand-side placeholder whose path equals the left-hand side's (the R-SITE funnel then carries the mark)

### `Q-HIERFORCE` — `force` / `release` on a net through a hierarchical name is refused (`①`)
* slot: after 75
* symptom: `force` / `release` through a hierarchical name of a NET is E3018 `procedural hierarchical write to net` (`hier_defer/write.rs:298`) though IEEE 1800-2017 §10.6.2 allows a force on a net: `force u.o` (E11), `force g.y` (E29)
* oracles: iverilog = sv2v = verilator run them
* status: over-refusal, loud

### `Q-SVALET` — an SVA sampled-value register of a `let` argument is typed as one bit (`①`)
* slot: after 74
* symptom: the SVA sampled-value register of a `let` or another non-name argument is typed from the net walk (`lookup_net_scoped` None → 1-bit unsigned), not from the expression: `$past` / `$stable` / `$changed` of a multi-bit, signed or real `let` are wrong (F1_let_0arg_wide vita `p=1\|p=0\|p=1`, vl `p=201\|…\|p=203`; LT_let_real `p=1.000000`, hand 2.5), `$rose` / `$fell` exact (LSB)
* symptom: a generate-local `let` does not shadow an outer net or localparam (F1_let_gen_vs_outer_net vita -3, vl 240)
* symptom: nor the module's `let` of its name: `let f(x) = x + 100;` in the module and `let f(x) = x * 10;` in a generate block, `f(3)` in the block is 103, verilator 5.054 30 (batch 10's landing docs)
* evidence: PRE = ENG-1b
* IEEE 1800 §11.12, §16.9.3
* fix: type the register from the argument's resolved expression
* source: ENG-1b r2 lens-diff N1 = lens-sound N3 (F1_let_0arg_wide, F1_let_0arg_signed, F1_let_stable_wide, LET_wide_plain_vs_past, LT_let_wide, LT_let_signed, LT_let_real, LT_let_real_rose), r2 lens-diff N2 (F1_let_gen_vs_outer_net, F1_let_gen_vs_outer_lp)
* cure row c-PASTLET (owner, 2026-12-12: next, outside §5.2 Q-SHAPE; about 3 h): g13_past_of_let, `$past` of a `let` name (`elaborate/src/sva_prop.rs:975-981`): PRE `FAIL t=1 | FAIL t=3 | FAIL t=5 | FAIL t=7`, verilator 5.054 `DONE`, iverilog 13.0 `t.sv:9: sorry: let declarations (l) are not currently supported.` (pinned in Q-SHAPE's home lane, PRE == POST at batch 8's boundary)

### `ENG-3` — implicit sensitivity at longest-static-prefix granularity (`① F`)
* slot: after Q-IDXVALUE, Q-MDCONSTOFF, 70 and Q-PARAM2STATE
* slot: never beside row 4
* implicit sensitivity at longest-static-prefix granularity, IEEE 1800-2017 §9.2.2.2.1 / §11.5.3 — an `always_comb`, `always_latch` or static deferred assertion wakes only on a change inside the prefix of a read (C10–C13, C16–C19, C27–C29, SENS1), decided per store (C15: a same-process glitch on the read bit still wakes)
* scope: a variable index ends the prefix (C11, C14)
* scope: exception b) per region (C26b wakes on v[1] only)
* scope: `always @*` keeps whole identifiers (C01) and an explicit `@(v[0])` its holder (C15e)
* cause: vita wakes on any change of a whole read net (`sched/scan_arm.rs` `arm_sensitivity`, `native/wake.rs`)
* fix: a region on `EdgeTerm`, store-side region stamps in interp / vm / native / JIT, a format bump
* note: hot path: a census binary (activations dropped, stores into region nets, per workload) before code, then a perf A/B
* oracles: iverilog where it is element-precise (C27), hand-IEEE elsewhere (iverilog `sorry: constant selects in always_* processes`)
* note: ENG-2 landed (§4.5.627: function bodies in, task contents and action blocks out), ENG-3 is the rest of row 73's §9.2.2.2.1 prerequisite (select precision)
* source: engine plan for row 73 (P1 a; row 73 lens cells MI1, MI2, MI2b, MI4, MI8, MI10, MI12, MIA1, I2, I13, P01, P13, T3, V03)

### `Q-DEADARMREAD` — a constant-condition dead arm keeps its reads in an implicit read set (`①`)
* slot: after Q-RS30FOLD
* a constant-condition dead arm keeps its reads in an implicit read set: two generate-iteration `always @*` blocks with `if (k == 0) n0 = n0 + 1; else n1 = n1 + 1;` each read the counter only the other iteration's live arm writes, so they wake each other to F4016 at t=1 (PRE = POST) where iverilog folds the condition (`any=11 n0=1 n1=1`; verilator does not converge)
* status: pre-existing, outside ENG-2
* IEEE 1800 §9.4.2.2 / §9.2.2.2.1 count what the statement reads, and an arm elaboration removes reads nothing
* fix: leave a `dead_arm.rs` arm out of the read-set walk

### `Q-UNION` — a whole read after part writes covering every bit still counts as a read (`①`)
* slot: after the fold-parity rows
* symptom: a whole read after part writes that together cover every bit stays read: `g[1:0] = 3; g[3:2] = 3; h = g; y = g[3];` in an `always_comb` wakes on `g` (RS2_tw2, RS4_tw2, and the `ref` forms RS2 RS4 RMF RMFr RMFc)
* status: pre-existing (PRE = POST)
* oracles: iv = vl no wake (sv2v wakes)
* IEEE 1800-2017 §9.2.2.2.1 exception b
* fix: cover a read by the union of the block's constant write regions

### `Q-EVSELT0` — an event control on a constant-expression bit-select counts an extra event (`①`)
* slot: after Q-IDXVALUE
* symptom: a level event control on a bit-select of a non-zero-LSB vector whose index is a constant EXPRESSION counts one extra event: `logic [15:8] w = 8'hA5; localparam bit [3:0] N = 4'd7; always @(w[~N]) c2++; always @(w[N + 4'd1]) c4++;` with two toggles of `w[8]` prints `3` (native, vm, interp) where iverilog 13.0 = sv2v → iverilog print `2`
* pins: the literal `w[8]` / `w[4'd8]` count `2`
* evidence: PRE 9d60771d
* status: silent-wrong

### `Q-MIX` — in a mixed level and edge event list, the level term wakes on bit 0 only (`①`)
* symptom: mixed level + edge header list (`always @(v or posedge clk)`): the level term wakes on bit 0 only — `elaborate/src/events.rs` `classify_event_list` makes the whole list `SensKind::Edge`, so `v` is an `AnyEdge` term read through the bit-0 edge mask
* witness: `logic [1:0]` 01 → 11 wakes nothing where all three print `W t=3 v=11`, a real 1.0 → 2.0 likewise (int too, PRE = POST)
* IEEE 1800 §9.4.2 "any change in the value"
* fix: per-term kind in a mixed list (level terms on the change stamp)
* note: size S–M

### `Q-CLKDRV` — a clocking output drives its signal before the first synchronous drive (`①`)
* symptom: a clocking output drives its holder at every clocking event before the first synchronous drive: a `real` never written drives `0.0` over the signal (verilator keeps 2.5), an `int` drives x
* IEEE 1800 §14.16
* fix: a per-clockvar written flag in the drive, both lanes
* note: size S–M (PRE = POST)
* batch 9's fix rounds and round-3 reviews (PRE = POST, batch 8's binary and every batch-9 bin): j4 / j5 (`default input #1ns output #2; output sig;` + `cb.sig <= 1;`) print `sig=x` twice, verilator 5.054 `0` then `1`; with no skew at all (`output sig;`) the same `sig=x` twice where verilator prints `sig=1` twice, so the x is this row's, not the skew reader's (Q-CLKSKEW); b07 t07a t07b t07c (x against verilator `4` / `2`); j8; `docs/IEEE_CHECKLIST.md` 14.16

### `Q-NETDLY` — a net delay on a declaration without an assignment is ignored silently (`①`)
* symptom: a net delay on a declaration without an assignment (`wire [7:0] #(2,5) w; assign w = a;`) is ignored silently, int too: vita `W t=0 \| t=10 \| t=20`, verilator `t=2 \| t=15 \| t=22`, iverilog `sorry: Net delays not supported` (loud)
* IEEE 1800 §10.3.3
* fix: refuse by name until lifted, or implement
* fix: census first
* a release of such a net must stay right (Q-RELDELAY E08: `wire [3:0] #3 y; assign y = a;` forced at 5, released at 7: vita = verilator `S t=8 y=0001`; Q-RELDELAY restores only a delayed continuous assignment's output, so a net delay that becomes real needs the same restore; it holds at t=8 only: L09, `a` changed while forced and released at 8, vita `S t=8imm y=0010`, verilator `0001`; L08, a `#2` net delay beside `assign #3`, vita `0011` at t=12, verilator `0001`: the delay sum is ignored)
* source: Q-RELDELAY r1 lens-diff F7 (L08 L09)

### `Q-FORCEDYN` — a `force` reading a dynamic-array element never re-evaluates on its change (`①`)
* symptom: a `force` whose expression reads a dynamic-array element (`force y = d[1] * 1.0`) never re-evaluates when the element changes: vita `S t=6 y=0000… \| S t=9 y=0000…` after `d[1] = 2.0`, verilator `W t=8 y=4000…`, iverilog `sorry … evaluated once` (loud)
* status: silent wrong value, PRE = POST
* IEEE 1800 §10.6.2
* fix: refuse by name or re-seed the force from the heap change

### `Q-CAPLIFE` — a delayed assignment that starts again before its value is written shares one captured value (`①`)
* symptom: the value that waits in an assignment with a delay or an event inside is held once for each statement: when the statement starts again before the first value is written, the later value overwrites it; no message
* witness: the nonblocking form at every clock: `always @(posedge clk) q <= @(posedge clk) d;` with `d` 10 set before the second edge shows 10 at time 16, both oracles 0; `always @(posedge clk) begin d = d + 1; q <= @(posedge clk) d; end` shows `q` 2, 3, 4 at 20, 30, 40, both oracles 1, 2, 3
* witness: `disable fork` cancels the pending write: `q <= @(posedge clk) d; fork #100; join_none #1 disable fork;` leaves `q` 0, both oracles 5
* witness: a `fork` in a loop of a module process starts the statement again: `for (int i = 0; i < 3; i++) begin automatic int k = i; fork m[k] = #(3 + k) k * 10; join_none end` leaves `m` 0 0 20, verilator 5.054 0 10 20 (iverilog 13.0 does not take the `automatic`)
* witness: the same in one call of an automatic task: `for (int i = 0; i < n; i++) begin fork begin v = #3 i * 10 + 1; s = s + v; end join_none #1; end` with `n` 3 sums 63, verilator 33 (iverilog stops)
* witness: the nonblocking event form in an automatic task called twice in one step: `m[w] <= @(posedge clk) v;` with (0, 10) and (1, 11) leaves `m` 0 11, verilator 10 11, iverilog 0 0
* right since batch 10 (6689f7f3, dfe78104): `y = #d e`, `y = @(ev) e` and `y = repeat (n) @(ev) e` in the body of an automatic task: each call holds its own value
* IEEE 1800-2017 §9.4.5, §6.21
* fix: a value for each start of the statement
* note: Q-DLYCAT is parked behind this row; what it needs from it for two calls of an automatic task is in since 6689f7f3 and dfe78104
* source: ENG-1b r1 lens-diff N2; Q-NESTCAT r1 lens-sound F2; batch 10's landing docs and its commit INTRATMP

### `Q-RELIMM` — after a release, an undelayed driver's target reads forced until the next settle (`①`)
* after `release` of a net or variable with an UNDELAYED continuous driver, a read in the same process, after nothing, or by another process of the same step sees the forced value until the next settle, against IEEE 1800-2017 §10.6.2 ("immediately"): `assign y = a; force y = 4'h2; release y; $display(y)` vita `0010`, iverilog = sv2v = verilator `0001` (E42 net, E45 variable, E50 other process, R12 R13 multi-driver, R15 task, E51 / R03 R04 R06–R08 the plain bits beside a delayed part-select, and a net driven through a port, whose connection is an undelayed driver: L05 a child's `assign #3 o = i;` drives the parent's `p`, vita `S t=7imm p=0010`, all three `0001`; Q05 a forced child input port `i=0010`, all three `0001`; N10 `w[7:4]` driven through a port beside a delayed `w[3:0]`, vita `w=21`, all three `51`)
* note: evaluating the drivers at the release (Q-RELDELAY review sketches K2 / K2') calls an effectful callee the oracles never call — at t=0 before the time-0 hold's release (R29 `F t=0 x=0001`) and twice per release (R30) — and moves `--obs-procs` assign evals (R12 R13 R26 13 → 12)
* fix: design: keep each undelayed driver's last computed value while its target is forced (the settle computes it, the funnel drops the write) and write that at the release, no evaluation
* symptom: also a concatenation target whose other bits have an undelayed driver (the release's restore writes only the delayed driver's bits): B04 `S t=7imm y=1010` (iverilog `1100`), B05 `x01x` (`x10x`), B23 `tri` `1000` (`1001`), B27 and B45 `11xx` (`01xx`), B39 `50` (`53`), B46 `00xx` (`10xx`), D04 `wor` `1000` and D05 `wand` `1011` (`1001`), D09 d09sp `S t=7imm y=100001` (`101101`: the undelayed `assign y[3:2] = 2'b11;` bits read forced)
* pins: the next event and the next time step equal iverilog's on each
* status: pre-existing
* source: r2 lens-diff N2 (B04 B05 B23 B27 B45 B39 B46 D04 D05); r3 Q-MDIDXDOWN (D09 d09sp)

### `Q-RELEVAL` — a `release` re-evaluates an uncertified continuous assign's right-hand side (`①`)
* symptom: a `release` re-evaluates an uncertified continuous assignment's right-hand side (the unconditional re-dirty): `assign y = f(a);` with a `$display` in `f`, force at 5, release at 7 prints `F t=7 x=0001` on vita, none on iverilog, sv2v or verilator (R30)
* cause: a release of an unforced target re-dirties too (`cont_assign_call_deps.rs:368`)
* status: pre-existing
* note: with Q-RELIMM's register design the re-dirty is not needed

### `Q-DCASETTLE` — a delayed continuous assign's right-hand side is evaluated on every settle (`①`)
* symptom: a delayed continuous assignment's right-hand side is evaluated on every settle, not on an operand change (`schedule_delayed_cas`), so an effectful callee in it runs once per settle: `assign #3 y = f(a);` with a `$display` in `f` and an `always @(y)` prints `F` 11 times on PRE (O3a), iverilog and sv2v once, verilator 3 times
* witness: an unrelated wake adds a call (O3d, no force)
* witness: since Q-RELDELAY the release's restore event (`W t=7 y=0001`, all three oracles) is one more such settle (12; E39 `--obs-procs` assign evals 13 → 14)
* witness: the evaluation also moves values: a `$random` in the delayed right-hand side draws once per settle, so a later procedural draw differs (M18, no force: vita `S r=1e8dcd3d`, iverilog = sv2v `c0895e81`; L26 with the release: PRE `d513d2aa`, Q-RELDELAY `72aff7e5`)
* note: Q-NANDCA is the same evaluation seen through NaN
* status: pre-existing

### `Q-FORCEPORT` — a `force` on a net bound to a child's output port is invisible inside the child (`①`)
* symptom: a `force` on a net bound to a child's output port is not visible through the child's port name: E10 t=6 vita `o=0001`, iverilog = sv2v = verilator `o=0010` (L05 t=6 the same)
* note: the release side of a port-driven net is Q-RELIMM's (L05 Q05 N10)
* status: pre-existing

### `Q-DCAPARTX` — a delayed part-select driver beside another driver owes no initial x (`①`)
* symptom: a delayed part-select continuous driver of a net with another driver owes no initial x: `wire [7:0] b; assign b[7:4] = 4'h0; assign #4 b[3:0] = r;` reads `b=Z` before the first landing (vita, every backend), iverilog and sv2v `b=X` (verilator 0, 2-state)
* cause: `delayed_sole` is per NET (`sched/scan_arm.rs`), and the x drive is skipped for the WHOLE assignment when any net it drives has a second driver (S17: `assign #5 {y[1:0], z} = {a, a};` beside `assign y[3:2] = 2'b01;` leaves `z`, which that assignment alone drives, at z until the first landing)
* IEEE 1800 §10.3.3 / §6.5
* fix: drive the initial x on the driver's own bits
* the concatenation cells, a co-member that reads z where iverilog and sv2v read x before the first landing (Q-RELDELAY's release writes only the released net, so a co-member keeps PRE's lines: this row's, and N-R01's 64-bit settle image, r2 lens-sound E1, `real r; wire [39:0] z, y; assign #5 {z, y} = r;` released before the first landing, z = 16 zeros + 24 x, iverilog = sv2v x(40)): S01 S03 S17 S18 V01 V03 V06 W01 W03 W04 A20 (A20 `S t=2imm z=01zz`, iverilog `01xx`), D09 d09sp (`assign #5 {y[4 +: 2], z, y[1 -: 2]} = a;` and its spelled twin `{y[5:4], z, y[1:0]}` beside `assign y[3:2] = 2'b11;`: `Y t=0 y=zz11zz`, iverilog = sv2v `xx11xx`)
* its release twins: E23 (forced, released before the first landing: right since Q-RELDELAY), R02 (an UNFORCED release before the first landing: vita `W t=0 w=0000zzzz`, iverilog `W t=0 w=0000xxxx`; Q-RELDELAY writes no x there by design; R02 kills Q-RELDELAY's mutant M8 together with S13, and M8 turns equivalent only once both this row (R02) and N-R01 (S13) land)
* source: Q-RELDELAY design review O2 (E23 R02), r1 lens-sound F1 / D7, r2 re-plan and sketch (S01 S03 S17 S18 V01 V03 V06 W01 W03 W04 A20); r3 Q-MDIDXDOWN (D09 d09sp)

### `N-R01` — a delayed assign's owed initial x is sized from the right-hand side (`①`)
* symptom: a delayed continuous assignment's settle sizes the owed initial x from an evaluation of the right-hand side, not from the left-hand side: a `real` right-hand side gives 64 bits, so `wire [99:0] w; assign #5 w = r;` reads 36 zeros and 64 x before the first landing (S13 `S t=2imm`; R28 t=1 / t=3), iverilog = sv2v 100 x
* cause: `owed_initial_x` (`sched/t0_hold.rs`, the time-0 hold's spelling and the release's) sizes it from the left-hand side
* fix: both settles and both hold twins call that helper
* status: pre-existing
* pins: S13 kills Q-RELDELAY's mutant M8 only while this row is open
* witness: a concatenation co-member shows the same image (E1, z = 16 zeros + 24 x before the first landing)
* source: ENG-1c r1 lens-diff N-R01 (R01 `wire [99:0] y; real r = 1.0; assign #4 y = r;` vita `S t=1 y=000000000xxxxxxxxxxxxxxxx`, iverilog = sv2v all x; X03 P06); ENG-1c r2 lens-diff X04 (R01 released before the first landing: Q-RELDELAY's restore writes the same image, vita `S t=2 y=000000000xxxxxxxxxxxxxxxx` on PRE = BASE = ENG-1c, iverilog = sv2v all x)

### `Q-RELUNDRV` — after a release, undriven bits of a net keep the forced value instead of z (`①`)
* symptom: after a `release`, bits of the net that no driver drives keep the forced value, where iverilog and sv2v read z: L12 `assign #3 w[3:2] = a;` (`w[1:0]` undriven), `force w = 4'b1010`, release: vita `S t=8 w=0110`, iverilog = sv2v `01zz` (verilator `0100`, 2-state)
* witness: M01 the undelayed twin, the same
* witness: M02 a net with no driver at all, vita = verilator `1010`, iverilog = sv2v `zzzz` (split)
* witness: m20 `wire [3:-2] y; assign #3 y[1 -: 2] = d0; assign y[2] = d1;` forced to 0 and released, vita `S t=6imm y=001100` (its spelled twin `{y[1], y[0]}` byte-identical), iverilog = sv2v `z011zz` (verilator `001100`)
* IEEE 1800-2017 §10.6.2 ("the value determined by the drivers of the net")
* status: pre-existing

### `Q-RELZERODLY` — a `#0` driver of a forced net changing in its release step lands twice (`①`)
* symptom: a `#0` continuous driver of a forced net whose right-hand side changes in the step of its `release` lands twice in that step: `logic [7:0] a8 = 1; wire [3:0] y; assign #0 y = a8;`, `force y = 4'd9` at 5, `a8 = 18; release y;` at 10 (q2f): vita on every backend (Q-RELDELAY §4.5.624 and ENG-1c alike) `W t=10 y=1 \| W t=10 y=2` = verilator (`W t=10 y=1 \| W t=10 y=2`)
* witness: iverilog = sv2v `W t=10 y=2`, = PRE (73d22f5e)
* cause: the release restores the last landed value (1) and the `#0` landing of 18 follows in the same step
* oracles: an oracle split (iverilog = sv2v vs verilator)
* fix: decide or record in §2 "Oracle splits"
* status: pre-existing (Q-RELDELAY's)

### `Q-RECVWRITE` — a method writing its receiver counts as a read, never a write, in a read set (`①`)
* symptom: a method or system task that writes its receiver (`q.push_back(e)`, `q.pop_front`, `q.insert`, `q.delete`, `s.putc`, `s.itoa`, `a.sort`, `a.reverse`, `c.randomize`, and `q = new[n]`, lowered as a system task) is a read of the receiver in an implicit read set, never a write, for a local and a `ref` receiver alike
* status: pre-existing (PRE = POST)
* fix: IEEE 1800-2017 §9.2.2.2.1 exception b names what is "written within the block": decide whether a receiver write is one (and `q = new[n]`, an assignment), then route it through the read set's write collector

### `Q-STATICFRAME-WAIT` — a static recursive task waiting on its own variable misses other activations (`①`)
* symptom: a static recursive (framed) task whose `@(*)` reads its own variable while a second activation writes it runs silent-wrong: SKWf (two processes call it) `A end y=x`, iv = s2v `W t=3 y=5 \| W t=3 y=5 \| A end y=5`
* witness: H3dw `A end y=0`, iv = s2v `y=9`
* status: pre-existing (PRE = POST)
* IEEE 1800-2017 §13.3.2 (one variable per instance shared by every activation)
* fix: needs an activation census

### `Q-DSV` — an SVA past-value register starts at the type default, not the declared value (`①`)
* symptom: an SVA previous-value register (`$past` / `$stable` / `$changed` / `$rose` / `$fell`) starts at the type default instead of the signal's declaration value: `int r = 5; assert property (@(posedge clk) $stable(r))` fails at the first clocking event (verilator passes)
* IEEE 1800 §16.5.1 default sampled value, §16.9.3
* fix: init the register from the static variable's declaration value (elaborate only)
* note: size S

### `Q-DYNPAT` — a dynamic-array self pattern assigns element by element with no snapshot (`①`)
* symptom: a dynamic-array self pattern `d = '{d[1], d[0]}` assigns element by element with no snapshot (`int`: vita and iverilog `0 0`, verilator `2 1`)
* the right-hand side is evaluated before the assignment
* fix: the queue pattern's snapshot on the dynamic-array path

### `Q-TASKOUTCAT` — a concatenation as a task's output actual is refused (`①`)
* symptom: a concatenation as a task's output actual is E3009 (`output/inout arg must be a simple net` for an automatic task, D03a; `... simple net or select (v1)` for a static one, D03b), against IEEE 1800-2017 §13.5 (an output actual is any expression valid on the left-hand side of a procedural assignment): `t2({y, z})` iverilog = verilator `S t=0 y=c z=3` (D03a), iverilog = sv2v = verilator (D03b)
* pins: a part-select actual runs (D03c, = the three)
* status: over-refusal, loud
* status: pre-existing

### `Q-REFALIAS` — two `ref` formals bound to one variable keep only the last copy-out (`①`)
* symptom: two `ref` formals bound to one variable keep only the last copy-out: `t(g, g)` whose task writes `x[1]` and `z[2]` leaves `g=0100` where passing by reference (the local twin, verilator) leaves `g=0110`
* status: value-level, pre-existing (PRE = POST)
* IEEE 1800-2017 §13.5.2:14775-14776 ("a reference to the original argument is passed")
* fix: alias the formals of one actual, or copy out per written region
* symptom: a `ref` formal written after a timing control in a `join_none` arm (illegal, §9.3.2:9277-9278; verilator refuses by name) is refused only through the frame classify's E3009 (N12_refjn)
* fix: refuse it by name

### `Q-REFCOPY` — a `ref` or `const ref` formal is a copy, so a task that waits neither sees nor shows a change of its variable (`②`)
* slot: batch 11's second row (one variable for each started arm of a `fork`, §2 `auto-local-fork-delay`, stands before it)
* symptom: `int g = 1; task automatic t(ref int r); r = 7; #2; r = 8; endtask`, called as `t(g)`: another process reads `g` 1 at time 1, right is 7
* symptom: `task automatic t(ref int r); #2; $display("r %0d g %0d", r, g); r = r + 10; endtask` with `g = 50` written at time 1: `r 1 g 50`, then `g` 11 at the end; right are `r 50 g 50` and 60
* a write through the formal wakes no `@` on the variable: `ref-write-wakes-nobody`
* two formals on one variable is `Q-REFALIAS`. `@(r)` and `wait (r == 1)` are refused (E3009) and stay so until the copy goes
* the same row makes three illegal uses errors (`Q-REFILLEGAL`): a `ref` to a variable of another type or to a part of a vector, a `ref` of a static task that takes time (§13.5.2), and a `ref` formal named in an arm of `join_any` / `join_none` (§9.3.2)
* status: silent, native = interp = vm, the same on batch 9's binary; a documented restriction (`docs/preview/01-goals-and-scope.md`)
* IEEE 1800-2017 §13.5.2 ("a reference to the original argument is passed to the subroutine"; "changes are seen outside the subroutine immediately (before the subroutine returns)")
* oracle: verilator 5.054 alone (iverilog 13.0: "Reference ports not supported yet")

### `ref-write-wakes-nobody` — a write through a `ref` formal wakes no event control on the variable (`—` · state: `filed`)
* symptom: a task that writes its `ref` formal changes the variable only when it returns (copy-in, copy-out), so an `@(posedge c)` or `@(c)` on the variable does not wake at the write
* witness (r1): `` `timescale 1ns/1ps ``, `logic c = 0; int e = 0, f = 0; always @(posedge c) e++; always @(c) f++;`, `task automatic gen(ref logic x, input int n); repeat (n) begin #1 x = ~x; end endtask`, `initial begin gen(c, 4); #1 $display("%0d %0d %b", e, f, c); $finish; end`: vita `0 0 0`; verilator 5.054 `2 4 0` (iverilog 13.0: "Reference ports not supported yet")
* witness (r2): the same with `input realtime h` and `#h x = ~x` for `h = 2.5`: vita `0 0 11000`, verilator `2 0 11000` (the `%b` is c, the `%0t` is the time; iverilog the same refusal)
* IEEE 1800-2017 §13.5.2: "a reference to the original argument is passed", not a copy
* beside §5.2 Q-REFALIAS (the same copy-out); §5.2 Q-REFCOPY is the row (a `ref` formal is a copy)
* pre-existing: main (batch 9's binary `132563c1`) and group 1's build (md5 `2f19d80a`) print the same lines
* source: batch 10's Q-TASKARGINST delta judge (r/r1, r2)

### `Q-DYNELEMSUBWR` — a sub-select write into an associative-array or queue element is dropped (`①`)
* symptom: a sub-select write into an associative-array or queue element is dropped with W4020 at exit 0, in the literal member and the plain spellings (row 24 r4 cells aa_l, aa_p, aa_whole, q_lr, q_pr: `m[5].a[12:9] = 4'hF` on `h_t m[int]` leaves `A m5=5a7`)
* IEEE 1800-2017 writes the bits
* status: silent-wrong (warned), pre-existing

### `Q-CLKHEAP` — clocking items over unpacked arrays, strings and queues get a heap-aware holder (`②`)
* a clocking input or output over an unpacked array (integral elements too), a `string`, a queue, a dynamic or an associative array has no holder: since ENG-1b (§4.5.622) a use of the item is refused by name at the first use and an unused item is harmless (PRE was silent-wrong: the sample and drive copied the handle's storage word, a string input read back blank, a string output never reached its signal, a queue input read `0` or `x`, and the backends split: K02 K02c K02d K02e K10 native `v=0`, vm / interp `v=x`)
* fix: this row is the lift: a per-element and heap-aware sample and drive in both lanes (`commit_clocking_sample`, both stores; string ~+40 / dynamic ~+60 lines)
* source: ENG-1b r1 (CK_arr_int_in, CK_unpacked_real_used_elem, CL_contassign_arr)

### `ENG-4` — an `iff` guard is evaluated at resume, not at the store that makes the event (`① F`)
* slot: owner ruling, D7
* symptom: an `iff` guard (`@(e iff g)`, `always @(e iff g)`, `always_ff @(posedge c iff g)`) is evaluated when vita resumes the waiter, not at the store that makes the event of `e` (F01 `W t=5`, hand `W t=8`; F02, F03 `q=2` for `q=1`, F05, F06)
* IEEE 1800-2017 §9.4.2.3
* oracles: single source: verilator = vita, iverilog and sv2v reject `iff` in an event control
* status: held for an owner ruling (D7)
* note: row 73 must refuse an `iff` wait beside assertion control until then

### `Q-ALWINTRA` — an `always` whose only timing is an intra-assignment delay runs once (`①` · state: `PARKED`)
* slot: PARKED 2026-11-02 behind Q-ALWBUDGET
* slot: the slot is kept while parked
* slot: recommended high: silent-wrong on a clock-generator idiom
* slot: Q-DLYCAT waits on it
* an `always` whose only timing is an intra-assignment delay runs once: `always clk = #5 ~clk;` with `always @(posedge clk) n++;` prints `A n=1 clk=1` at 52 with W3056 "always with neither @(...) nor in-body timing is unschedulable; lowered as an inert process" at exit 0, iverilog 13.0 `A n=5 clk=0`
* witness: `always k = #10 k + 1;` `B k=1` (iverilog `B k=5`)
* cause: `stmt_has_timing` (`elaborate/src/frames_classify.rs:11`) does not count an intra-assignment `#` / `@`
* IEEE 1800-2017 §9.4.5
* evidence: PRE 01cac4b3
* status: silent-wrong on a clock-generator idiom
* note: Q-DLYCAT waits on it
* status: PARKED 2026-11-02 after design reviews dr1 and dr2 and lens rounds r1, r2 and r3 (r3 on the r3b build), nothing landed.
* The wire,: "A later route to a zero-time pass under a wrapped body, after the walk below, is T3: PARK." r3's soundness lens B1 is that route, by a premise the expression walk never read (a literal delay in a Blocking suspends): `elaborate/src/stmt_main.rs:78-84` returns on a `vif = …` before any delay is lowered, so `always begin vif = #1 i0; g <= ~g; n = n + 1; end` (vif_min) is PRE W3056 `END 20 n=1`, POST no diagnostic, killed at 2 GB in 1 s, verilator 5.052 `END 20 n=19`, and vif_if POST `END 20 n=39` with no diagnostic, verilator 5.052 `END 20 n=19`.
* B2: a1_nba PRE W3056 `END 1 w=0`, POST no diagnostic `END 9 w=0`, iverilog 13.0 and verilator 5.052 `END 9 w=1` (§2 V3/V4, the wrap takes W3056 off it).
* B3: h64 PRE `END 1`, POST killed at 20 s, 8 MB, no fatal.
* This is the fifth instance on one root class, the walker a parallel model of the lowering (dr1 B1, r1 F-A F-B, r2 F-S2, r3 STOP 1, r3 B1), so the conjuncts that exist at 0 moves lost by the lens's regex (no virtual-interface write; no routine or function chain, 0 of 348) are not taken: the wire was written against the next instance.

### `Q-ALWRESIDUE` — defects Q-ALWINTRA's reviews found that stand without its rule, one per clause (`①`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* scope: what Q-ALWINTRA's reviews raised that stands without that row's rule: every clause is PRE 719e37d2 text, one root each, no page or corpus line filed with any of them
* a cell is under local run log unless named.
* **Q-VIFDLY**: a delay on a virtual-interface blocking assign is dropped, silent: `elaborate/src/stmt_main.rs:78-84` returns on a `vif_handles` target before any delay is lowered: `initial begin vif = #1 i0; $display("T %0d", $time); $finish; end` PRE `T 0`, verilator 5.052 `T 1`, iverilog 13.0 `t.sv:3: syntax error` `t.sv:3: error: Invalid module item.`, sv2v `` t.sv:3:13: Parse error: missing expected `endmodule` ``
* IEEE 1800-2017 §9.4.5.
* **Q-STRLEN32**: `Value::from_str_bytes` (`sim-engine/src/value.rs:943`) `(bytes.len as u32) * 8` wraps at 512 MiB: rc 101 once, `index out of bounds: the len is 1 but the index is 1` at `value.rs:946`, on the parked Q-ALWINTRA build, `s = {s, s};` in a function, sim-engine untouched there
* PRE witness UNVERIFIED (the 2 GB cap came first, 4 runs).
* **Q-TASKNET**: a task body's net binds at the caller's generate scope: `task t; y = #3 ~y; endtask` at module level, `initial begin t; t; t; end` in a generate block that declares its own `y` PRE `END 23 y=0 g.y=1 n=0`, iverilog = sv2v = verilator `END 23 y=1 g.y=0 n=0`.
* **Q-TIMEUNIT**: `timeunit` / `timeprecision` at compilation-unit and module scope are E2002, 16 of 16 cells U_*, `t.sv:1:1: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected 'module', found identifier 'timeunit'`, the manual says Absent
* `always begin y = #2 ~y; n = n + 1; end` under them: iverilog 13.0 = sv2v = verilator 5.052 `END 23 y=1 z=0 n=11` on 12 of 16
* U_cu_bad U_mod_bad (`timeunit 1ps; timeprecision 1ns;`) iverilog `t.sv:1: error: A timeprecision is missing or is too large!`, verilator `%Error: Internal Error: t.sv:5:38:../V3EmitCFunc.h:1409: TimeQ is less than 1, will result in division by zero`, sv2v `END 23 y=1 z=0 n=11`
* U_cu_unit U_mod_unit (no `timeprecision`) iverilog the same error, verilator and sv2v `END 23 y=1 z=0 n=11`.

### `Q-FRAMECONCAT` — a concatenation assigned to a frame-local unpacked array fills it in reverse (`①`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* a concatenation assigned to a frame-local unpacked array fills it in reverse: `int u [2]; u = {32'd5, 32'd6};` prints `R 6 5` (c5), sv2v → iverilog and verilator `R 5 6`, iverilog `R 0 0`, the module twin f3 E3009
* a silent wrong on a legal §10.10 program
* `u = 64'h0000_0005_0000_0006` (f5) is the same order `R 6 5`, verilator %Error CONST, iverilog `cannot be implicitly cast`, sv2v → iverilog `R 5 6`
* PRE 79814020 and main's e0888973 alike
* the same with the declaration's own initial value, `int a[3] = {k, k + 1, k + 2};` in an automatic function or task: with `k` 3 `a[0]`, `a[2]` are 5 3, verilator 5.054 3 5 (iverilog 13.0 0 0); an everyday line (batch 10's landing docs, the same on batch 9's binary). In a module, a process and a static task it is refused (E3009)

### `Q-PORTDEFAULT` — an ANSI port default is parsed and never lowered (`①`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* an ANSI port default is parsed and never lowered, so a legal §23.2.2.4 program reads the wrong value at exit 0, W3056 `floats at z` the only sign on the input forms, no sign at all on o0 o1: `input bit i = 1'b1` (cp3) `R 0`
* `input logic [3:0] i = 4'h5` (i1) `R x`
* an interface (i0) `R 0`
* `output bit o = 1'b1` (o0) `R 0`, and o1 `R x`, against `R 1`, `R 5`, `R 1`, `R 1`, `R 1` on sv2v → iverilog, verilator and iverilog
* a program (p0) `R 0` against verilator and iverilog `R 1`, sv2v does not parse `program`
* PRE 79814020 and main's e0888973 alike
* source: local run log B2
* witness (joined 2026-11-17 at Q-MDRVMIX's park; Q-MDRVMIX's fix, premise judge 2 D7, local run log, cell b11_outport_init): an output port's declaration initializer beside a continuous write of one of its bits, `module child(output logic [7:0] y = 8'h3); assign y[5] = 1'b1; endmodule` bound to `w`: PRE == POST rc 0 `w=xx1xxxxx` (the initializer dropped, and the pair silent); sv2v → iverilog and verilator `w=00100011`; iverilog `t.sv:1: error: Cannot perform procedural assignment to variable 'y' because it is also continuously assigned.` (IEEE 1800-2017 §23.2.2, Syntax 23-4's footnote: "It shall be illegal to initialize a port that is not a variable output port", so the initializer is legal; §6.5 counts a declared variable initialization as a procedural assignment, so the pair beside the `assign` is Q-MDRVMIX's rule X shape)
* face (2026-11-20, batch 6's differential lens round 2, local run log RG5; FI5): the non-ANSI form, an initializer on an `output` variable declared in the module body, is a parse error: f62, `module m(o); output logic [3:0] o = 'x; endmodule` connected `m u(o)`: vita `t.sv:1:35: error[VITA-E2002] E-PARSE-UNEXPECTED-TOKEN: expected ';', found '='`; iverilog 13.0 `xxxx`; verilator 5.054 `0000`; loud; PRE == POST

### `Q-SVALOCALKIND` — an SVA local variable's declared 2-state kind is dropped (`①`)
* slot: past the last numbered slot
* slot: after Q-DECLTYPE's S12 lands (it leaves `SvaLocalDecl` as it is: a resolved width and sign, no kind)
* an SVA local variable keeps its width and sign but not its kind (`SvaLocalDecl`, `hdl-ast/src/lib.rs`, no kind field), so a `bit` local holds x
* witness: sva_local_bit `property pb; bit [3:0] lv; @(posedge clk) (1, lv = 4'bxx01) |-> (lv == 4'b0001); endproperty` `assert property (pb) else fails++;` `#42 $display("R fails=%0d", fails);` PRE `R fails=4` at exit 0, verilator `R fails=0`, hand-IEEE 0 (a 2-state variable holds 0 where x is assigned), iverilog `t.sv:4: syntax error` `t.sv:4: error: Invalid module item.`, sv2v `t.sv:4:20: Parse error: unexpected token '[' (Sym_brack_l)`
* evidence: control sva_local_logic (`logic [3:0] lv`) PRE `R fails=4` = hand-IEEE (x compares false), verilator `R fails=0` (2-state: not an oracle there)
* evidence: control sva_local_ctl PRE `R fails=0`, verilator `R fails=0`
* note: §4 n2c-seq-local-vars is the unsupported full feature, not this
* fix: record the kind in the declaration's type record and convert at the local's assignment
* status: silent-wrong, pre-existing (PRE 92805863)
* source: local run log G1, local run log P6

### `Q-ROSEASC` — `$rose` of an ascending-range vector misses the rise of its least significant bit (`①`)
* x1_rose_ascending (Q-SHAPE plan 3's incidental value defect, outside that row; PRE = batch 7's binary, POST = §4.5.657's tip; re-run at batch 8's landing, PRE == POST): `logic [0:3] x`, `x` from `4'b0000` to `4'b0001` at t=2 and to `4'b1001` at t=6, `assert property (@(posedge clk) !$rose(x))`: PRE `DONE` only, verilator 5.054 `ROSE t=3` then `DONE`, iverilog 13.0 `t.sv:9: sorry: concurrent_assertion_item not supported. Try -gno-assertions or -gsupported-assertions to turn this message off.`
* IEEE 1800-2017 §16.9.3: `$rose` is true when the least significant bit of the expression changed to 1; for `logic [0:3]` that is `x[3]`
* site: `elaborate/src/sva_decl.rs:103` (`$rose(x) → (~prev_x[0] & x[0])`); the plan's `x[0]` hypothesis predicted `ROSE t=7`, and PRE prints no ROSE line at all, so the mechanism is not determined

### `c-SVAFORMAL` — a typed property formal does not take its declared type (`①` · state: `filed`)
* cure row (owner, 2026-12-12: filed, outside §5.2 Q-SHAPE; about 12 h with a format move); Q-SHAPE's plan 3 witnesses (batch 7's binary; each pinned in Q-SHAPE's home lane, PRE == POST at batch 8's boundary); iverilog 13.0 refuses each with a syntax error
* g7_sva_bare_typed_formal: PRE `P-PASS pb t=5 | P-PASS pu t=5`, verilator 5.054 `FAIL pb t=5 | P-PASS pu t=5`
* n4b_prop_typed_formal (a typed `int` formal holds 2; the untyped control compares 1.5 > 1.2): PRE `FAIL pa t=5 | P-PASS pu t=5`, verilator `P-PASS pa t=5 | P-PASS pu t=5`
* n7_prop_typed_width: PRE `FAIL pw t=5 | FAIL pb t=5 | P-PASS pu t=5`, verilator `P-PASS pw t=5 | P-PASS pb t=5 | P-PASS pu t=5`
* IEEE 1800-2017 §16.8.1 (ieee1800-2017.txt:17366–17370); K2 Q-LETCAST's line "are E3010 today and stay" is corrected there

## K7 — Accepted though IEEE forbids & driver checks (83)

### `Q-HIERE3001` — a hierarchical call over an initialized variable is a false multi-driver error (`①`)
* slot: after 75
* symptom: a hierarchical function call or task enable in an `always_comb` whose actual reads a declaration-initialized variable (`logic a = 0;` … `y = u.f(a)`, `u.f(a ^ 1'b0)`, `u.tk(a ^ 1'b0);`) is a false `VITA-E3001` multiple-driver error on a legal design (loud) where iverilog runs it (`C t=0 \| C t=5 y=1 \| C t=8`)
* status: pre-existing, not ENG-2's root (PRE = POST)
* IEEE 1800 §9.2.2.2
* fix: census the multidriver scan's view of the deferred call's copy-in first

### `Q-MIXCAPROC` — continuous and procedural writes to overlapping bits of a variable are accepted (`①`)
* slot: after the fold-parity rows
* symptom: a continuous assignment and a procedural write to overlapping bits of one variable are accepted: `logic [7:0] y; assign y["\003" +: 2] = a; always_comb y[4] = b;` (also `y[3 +: 2]`, `y[4:3]`) runs, vita `S y=xxx01xxx` on every backend (PRE = Q-RELDELAY)
* IEEE 1800-2017 §6.5 makes it an error ("a mixture of procedural and continuous assignments writing to any term in the expansion of a written longest static prefix of a variable")
* oracles: iverilog refuses (`Cannot perform procedural assignment to bit select 'y['sd4]' because it is also continuously assigned.`), sv2v -> iverilog runs `xxx0xxxx`, verilator `00001000` (2-state)
* pins: the disjoint twin `always_comb y[5] = b;` is legal and runs (vita `xx011xxx`)
* symptom: the whole-variable and literal-member spellings the same (row 24 r3 probe s2t; PRE 9d60771d, every backend): a procedural continuous `assign r = 4'h0;` beside `assign r[1:0] = x;` on `logic [3:0] r` (logic_pca_pa) or beside an output-port actual `sub u(.o(r[1:0]))` (logic_port_pa) runs `r=0000`, and `assign h.a[13:10] = x;` beside a procedural continuous `assign h = '0;` (mem_ca_pa_lit) or a blocking `h = '0;` (mem_ca_blk_lit) runs `h=000000000000`
* oracles: iverilog refuses each (`Cannot perform procedural assignment to variable 'r' because it is also continuously assigned.`), sv2v → iverilog runs the same values
* §6.5 counts a procedural continuous assignment as a procedural write (ieee1800-2017.txt:3483–3484)
* fix: refuse by name
* note (2026-11-17, §4.5.648; roadmap review local run log G2, M9): §5.2 Q-MDRVMIX's rule X (C1 0da863d1, on the batch 5 branch) owns this row's mechanism: a continuous writer and a blocking or non-blocking write on overlapping decided bits of a `logic`, `reg` or `bit` variable is E3001 (IEEE §6.5; Q-MDRVMIX.md)
* note: compared by design text with `crates/cli/tests/mdrv_mix_pins.rs` (no run), no pin spells any cell of this row: the pins write `[h:l]` part selects and bit selects (m_a_ca_acomb_ppo, m_g_gate_acomb_bp), none an indexed part select `+:`, a string-literal offset (`"\003" +: 2`), a procedural continuous `assign`, or a member write `h.a[13:10]` beside a whole `h = '0`; the nearest is the record cell row24_113/D1.d1.mdrv_ca_hs (`assign h[K-1:K-4] = x;` beside `initial begin h = '0;...`), rule X's E3001 on POST
* note: by rule X's text as built (`elaborate/src/mdrv_mix.rs:39-40`: a procedural writer is a blocking or non-blocking statement, "never a `force` or a `release`"; a procedural `assign` arrives in the view as `Force`, Q-WREXT.md), logic_pca_pa, logic_port_pa and mem_ca_pa_lit are not rule X pairs; k_proc_var_ca_str, k_proc_var_ca_num, k_proc_var_ca_sp and mem_ca_blk_lit are rule X's shape, k_proc_var_ca_disj_num its disjoint twin; none of the eight is measured on POST
* note: re-measure on POST owed for all eight: k_proc_var_ca_str, k_proc_var_ca_num, k_proc_var_ca_sp, k_proc_var_ca_disj_num, logic_pca_pa, logic_port_pa, mem_ca_pa_lit, mem_ca_blk_lit; a cell that prints rule X's E3001 then leaves this row, which keeps the rest
* note (2026-11-17, Q-MDRVMIX's park): rule X is not on main: Q-MDRVMIX is parked behind §5.2 Q-WEXTPOS and C1 0da863d1 was pulled out of batch 5 (a33df0e0), so this row's eight cells run as this row's witnesses say (PRE's text) and the re-measure is owed when Q-MDRVMIX returns, on its re-planned text; this row keeps its cells until then
* status: pre-existing, loud on no backend
* source: Q-RELDELAY r5 lens-diff N3 (k_proc_var_ca_str, k_proc_var_ca_num, k_proc_var_ca_sp, k_proc_var_ca_disj_num); row 24 r3 probe s2t (logic_pca_pa, logic_port_pa, mem_ca_pa_lit, mem_ca_blk_lit)

### `Q-MDPORTCOL` — a port drive and a parent assign on disjoint bits of one net are refused (`①`)
* slot: after the fold-parity rows
* symptom: a net driven partly by a child module's output port and partly by a continuous assignment in the parent is E3001 even when the two drive disjoint bits: u13 `module child(output wire [5:0] y); assign y[1:0] = r;` instantiated `child u(.y(w));` beside `assign w[5] = b;` is E3001, iverilog = sv2v `S t=1 y=0zzz11 \| S t=2 y=1zzz10` (verilator `000011 \| 100010`)
* witness: q07 (child `y[3 -: 2]`, parent `w[4]`) and u11 (child `y[3:2]`) the same, iverilog = sv2v `S t=1 y=z011zz \| S t=2 y=z110zz`
* witness: an `inout` port, m17 `module child(inout wire [5:0] y,...); assign y[3 -: 2] = a; assign y[4] = b;` (and `y[3:2]`) is E3001 beside W3056 (`inout port approximated as one-directional`), iverilog = sv2v `S t=1 y=z011zz \| S t=2 y=z110zz`
* status: over-refusal, loud
* status: pre-existing (PRE = Q-RELDELAY)

### `Q-ARRWORDMD` — two continuous assigns to one net-array word are neither refused nor resolved (`①`)
* slot: after the fold-parity rows
* symptom: two continuous assignments to one net-array word are neither E3001 nor resolved: `wire [3:0] m [0:1]; assign #3 m[0] = a; assign m[0] = b;` vita `M t=5 m0=0011`, iverilog = sv2v `00x1` (verilator `0011`, 2-state)
* cause: `check_whole_net_multidriver` (`elaborate/src/netdecl.rs`) does not count array-element chunks
* note: a word or whole-array force / release is E3009 (X02 X03), so no release reaches it
* note (2026-11-16): §5.2 Q-WREXT's view records an array-word chunk as `Extent::Word`, not compared bit-wise; counting word chunks is this row's re-point of the check onto the view (Q-WREXT.md, not built)
* note (2026-11-17, §4.5.648): the same `Word` holds §5.2 Q-MDRVMIX's rules X and Y back on an unpacked variable:
  * k7_arr_whole, an unpacked array written whole and per element: `logic [7:0] m [2];... assign m[0] = a; always_comb m = '{b, b};` and `logic [7:0] one [1]; assign one[0] = a; always_comb one = '{b};`: PRE rc 0 `A m0=0c one=0c`, `simulation ended (Finish) at time 1`, `errors=0 warnings=1 notes=0`; iverilog 13.0 -g2012 compile rc=1 (an ERROR) `t.sv:3: error: Cannot perform procedural assignment to array 'm' because it is also continuously assigned.` / `t.sv:5: error: Cannot perform procedural assignment to array 'one' because it is also continuously assigned.`; verilator 5.054 --lint-only -Wall (lint WARNING) `%Warning-MULTIDRIVEN: t.sv:1:23: Bits [7:0] of signal 't.m[0]' have multiple combinational drivers. This can cause performance degradation.` / `%Warning-MULTIDRIVEN: t.sv:1:60: Bits [7:0] of signal 't.one[0]' have multiple combinational drivers. This can cause performance degradation.`, --binary runs `A m0=0c one=0c`; IEEE 1800-2017 §6.5 (txt:3495-3497)
  * y_q_word, one unpacked element written by `always_comb m[0] = s;` and by an `initial`'s `m[0] = 8'h00;`: PRE rc 0 `A m0=10100101`, `simulation ended (Finish) at time 1`, `errors=0 warnings=1 notes=0`; iverilog 13.0 runs (compile rc=0) `A m0=10100101`; verilator 5.054 --lint-only -Wall no driver line; IEEE 1800-2017 §9.2.2.2 (txt:9036-9038)
  * every chunk with a word index is `Word` in the view and never compared (premise judge 2 L6); a 1-element array (`one`) is quiet by the same `Word`; element extents compared word-wise are this row's
* note (2026-11-17, Q-MDRVMIX's park): rules X and Y are not on main (Q-MDRVMIX parked, a33df0e0), so the quiet pins above are gone and k7_arr_whole and y_q_word run as PRE does (`A m0=0c one=0c`, `A m0=10100101`); the `Word` reading stands for the view and for Q-MDRVMIX when it returns
* note (2026-11-17): the re-point of the checkers onto the view is hosted by §5.2 Q-MDCONSTOFF (one host for the three checkers); comparing word extents is this row's on top of it
* status: pre-existing
* note (2026-11-20, second park): §5.2 Q-MDRVMIX was built again in batch 6 (303088c7 rule X, 779ecae1 rule Y, 6bc9babc the widening) and pulled out by 17703a0c, parked behind §5.2 Q-SCOPEBIND (owner, 2026-11-20); no rule of it is in `crates/`, so the lines above that say so for 2026-11-17 hold again

### `Q-REFMD` — an initialized variable passed to a read-only `ref` is falsely multi-driven (`①`)
* symptom: a `logic g = 0;` (declaration-initialized) passed to a read-only `ref` or a `const ref` formal in an `always_comb` is a false `VITA-E3001` ("has a declaration initializer AND is written by always_comb") on a legal design (loud) where verilator runs it (`C t=0 o=0 \| C t=5 o=1 \| A end o=1`)
* cause: the multidriver census still sees the parser's `inout` copy-out of a `ref`
* status: pre-existing (PRE = POST)
* IEEE 1800-2017 §13.5.2:14840-14841 (a `const ref` cannot alter the variable)
* fix: the census asks the read set's write collector what the call writes

### `Q-CALHSEL` — a continuous assign whose target has a non-constant select is accepted (`①`)
* symptom: a continuous assignment whose left-hand side has a non-constant select is accepted: `assign #3 y[i] = a;` on a logic variable (E40) runs (vita after Q-RELDELAY `t=9 0010`, verilator `0001`)
* IEEE 1800-2017 Table 10-1 requires a constant bit- / part-select
* oracles: iverilog and sv2v refuse (`Bit select expressions must be a constant integral value`)
* symptom: the net twin too: `wire [3:0] y; assign #3 y[k +: 2] = a;` with `k` moved 2 → 0 while `y` is forced (D7 Q2d_dynidx_k_changes_forced: PRE `S t=6imm y=0000`, Q-RELDELAY `0010`, its restore at the current `k`; verilator `1000`) and undelayed without a force (Q4_dynidx_wire_noforce: vita `S t=1 y=10zz \| S t=2 y=1010`)
* oracles: iverilog and sv2v refuse (`Indexed part select base expression must be a constant integral value`)
* witness: ENG-1c's decision on the store image moves its value (an illegal input, accepted like Q-CAREALCAT's): the image ignores the target index, so an index change whose image bits equal the old target's writes nothing new — `wire [7:0] w; assign #3 w[i] = a;` with `i` 0 → 1 and `a` 01 → 03 at t=10: vita `S t=15 w=zzzzzzz1` (BASE §4.5.626 `zzzzzz11`), verilator `00000001`, iverilog and sv2v refuse (``A reference to a net or variable (`i') is not allowed in a constant expression``, `Bit select expressions must be a constant integral value`) (Y01)
* witness: a logic variable (Y02: `xxxxxxx1`, BASE `xxxxxx11`), `w[i +: 2]` (Y03: `zzzzzz01`, BASE `zz01zz01`), a net-array word `wa[i]` (Y04: `w1=zzzz`, BASE `0001`, verilator `0000`), a logic-array word (Y05: `l1=xxxx`, BASE `0001`), a `real` right-hand side (Y07: `zzzzzzz1`, BASE `zzzzzz11`)
* fix: refuse by name
* source: r2 D7 (Q2d_dynidx_k_changes_forced, Q4_dynidx_wire_noforce); ENG-1c r2 lens-diff F-Y (Y01–Y05 Y07; control Y06)

### `Q-DEASSIGNCA` — `deassign` of a variable a continuous assign drives is accepted (`①`)
* symptom: `deassign` of a variable that a continuous assignment drives is accepted: M37 (`assign #3 v = a;`, `force v`, `deassign v`) runs on vita
* oracles: iverilog and sv2v refuse (`Cannot perform procedural assignment to variable 'v' because it is also continuously assigned.`), verilator `%Error-CONTASSINIT`
* oracles: the three read IEEE 1800-2017 §6.5 (no mixture of procedural and continuous assignments to a variable) as covering `deassign`
* fix: refuse by name
* pins: M37 is the one killer of Q-RELDELAY's mutant M5 (the release's write of a still-forced chunk): once this refuses, M37's pin turns loud and M5 equivalent

### `Q-CADYNELEM` — a continuous assign to a dynamic array or queue element is accepted (`①`)
* a continuous assignment to an element of a dynamically sized array or queue is accepted, against IEEE 1800-2017 §6.21 ("elements of dynamically sized array variables shall not be written with nonblocking, continuous, or procedural continuous assignments"): `int da[]; assign da[0] = a;` runs (C09b: vita `S t=1 da0=0 \| S t=2 da0=1`; C09c `int da[] = '{0, 0}; assign da[1] = a;`: vita `S t=1 da1=90 \| S t=2 da1=1`, with W4020 `dyn index out of range or X (write ignored) [at time 0]`), and so does an element chunk of a delayed concatenation lvalue (C09; h1 `assign #2 {d[0], y} = {a, b};` with `logic [3:0] d[]`, h2 a queue element `q[0]`, h5 `{d[1], v}`)
* oracles: iverilog aborts (`netlist.cc:771: failed assertion`) or refuses (C09 `the number of indices (2) is greater than the number of dimensions (1)`), sv2v does not parse C09 C09b h1 h2 h5 (`Parse error`) and runs C09c as a 64-bit vector (`S t=1 da1=90 \| S t=2 da1=1`, = vita), verilator refuses (`Dynamically-sized variable not allowed in continuous assignment`, `%Error-CONTASSINIT`)
* note: the only way a release reaches the native heap-chunk escape (`is_heap_net \|\| skip`, h1 `S t=6 y=0110 d0=1010`)
* symptom: a `real` element too (`real dr[]; assign #3 dr[0] = a;`, P01b: vita `S t=6 bits=8000000000000000`; two such drivers of one element run with no multi-driver check, P27b `d0=1.000000`), where ENG-1c keeps the right-hand-side decision rather than the store image (its round 1 moved both)
* fix: refuse by name
* status: pre-existing
* source: ENG-1c r1 lens-sound F-D (N19 P01 P01b P27 P27b)

### `Q-CAREALCAT` — a `real` operand in a concatenation target of a continuous assign is accepted (`①`)
* symptom: a `real` operand in a concatenation left-hand side of a continuous assignment is accepted, against IEEE 1800-2017 Table 11-1 (ieee1800-2017.txt:11383: `{}` operands are integral): `real a = 0.0; real b; assign #3 {b} = a;` with `a` 1.0 then -0.0 runs (N21: vita `S t=6 bits=0000000000000000`, BASE §4.5.626 `8000000000000000`; iverilog and sv2v refuse `concatenation operand can no be real: b`, verilator runs `S t=6 bits=8000000000000000`), and so does `{b, w} = a` (P23 `S t=5 b=0.000000 w=1`; all three refuse, verilator `Expected integral input to CONCAT`)
* cause: `{b}` lowers to the same lvalue as `b`, so ENG-1c's real-destination decision reaches it (a move on an illegal input; the other illegal continuous-assignment lvalue ENG-1c moves, a non-constant select, is Q-CALHSEL's: F-Y)
* fix: refuse by name at elaborate
* face (2026-11-21, procedural, fix H's re-plan local run log section 5, cell e13_sized_twins): `{rl, v8} = 16'h1;` with `real rl` is accepted on PRE and on fix H's tip, PRE `v8=00000001 v16=0000000011111111 x8=00000001`, rc 0; Table 11-1 (l.11383) makes a concatenation's operands integral
* face (2026-11-21, a `real` dynamic-array element by a hierarchical name, local run log F2): bc2 `{u.dr[0],a4}='x` rc 0 `dr0=0.000000 a4=xxxx` on PRE and fix H's tip, iverilog "concatenation operand can not be real: u.dr['sd0]"; bc2c `{u.dr[0],a4}='1` PRE (main's re-measure, local run log) `dr0=1152921504606846976.000000 bits=43b0000000000000 a4=1111`, rc 0; the local twin `{dr[0],a4}='x` is refused E3009 (bc2b); the element is classified by `NetKind::Real` only, not by `real_elem_dyn_nets` (§2 real-dyn-elem-fill)
* status: pre-existing

### `Q-QNBA` — a nonblocking write to a queue element is accepted (`—`)
* symptom: a nonblocking write to a queue element is accepted (IEEE 1800 §6.21 forbids a nonblocking assignment to a dynamically sized variable's element; vl refuses)
* fix: refuse by name
* source: ENG-1b r1 lens-diff N9 (BS_qelem_tern_nba, _lit_nba, _sfn_nba, _afn_nba, _cat_nba)

### `Q-REFTXT` — refusal text: duplicate lines, wrong columns and a wrong order (`—`)
* symptom: refusal text: duplicate lines for one cause (CW_whole_arr_evt, CW_whole_arr_nba, CL_size_arr; a named property asserted twice prints one by-name line per assertion, RP_rose_named_prop_two_uses), a bare use inside `$display` reports the statement's column, not the use's (K02 4:48), a refused clocking `$readmem` in a task body prints the type refusal before the read-only one (CF_readmem_task), "undeclared net/variable" for a declared unpacked struct / string array / package parameter / genvar source
* witness (Q-PARAM2STATE plan pass 1, local run log): `if (1) begin: g localparam logic [15:0] CV = (16'd1 % ('1 + 1'b1)); initial #1 $display("V c=%b", CV); end`: PRE 4d1d84bb rc 1, errors=2, the refusal of `CV` and then ``t.sv:2:93: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.g[0].CV` [in top.g]``
  * oracles: iverilog and verilator `V c=xxxxxxxxxxxxxxxx`
* variation: its module-body twin a01_decl_1u and its package twin a05_pkg_1u print the refusal alone, errors=1
* note: one line per select is the rule since ENG-1b (F1s_clk_real_array, F3_two_selects_one_stmt)
* source: r2 lens-diff N4

### `Q-REFILLEGAL` — IEEE-illegal `ref` actuals are accepted and written through the copy-out (`—`)
* IEEE-illegal `ref` actuals are accepted and the actual is written through the copy-out: a formal of a non-equivalent type (`ref logic [1:0] x` on `logic [3:0] g`, `ref logic [7:0] x` on 4 bits; verilator "Ref argument requires matching types") and a `const ref` passed on to a `ref` (verilator "Assigning to const ref variable")
* and an actual §13.5.2 does not allow (ieee1800-2017.txt:14798–14802: a variable, a class property, a member of an unpacked structure or an element of an unpacked array): a part-select, a bit-select or a packed-struct member runs and is written through (`task automatic t(ref logic [3:0] r); r = 4'h9; endtask … t(v[9:6]);` `A e22 v=001001000000`; a function's `ref` `f(v[9:6])`, a bit `t(v[6])` `v=000001000000`, a hierarchical `top.t(h[9:6])`, a whole member `t(h.a)` on `ref logic [7:0]` `h=111111110000`; PRE 9d60771d, every backend), verilator on `t(v[9:6])` `Function/task ref argument is not of allowed type`, iverilog (`sorry: Reference ports not supported yet.`) and sv2v (`Parse error: unexpected token 'ref'`) have no `ref`
* a member sub-select `t(h.a[13:10])` is E3009 `nested lvalue select (v1: single-level)` (row 24's lane)
* pre-existing (PRE = POST)
* IEEE 1800-2017 §13.5.2:14777 (equivalent types),:14840-14841
* fix: refuse each by name
* source: row 24 r2 lens-diff (e/ref_plain, f/fn_ref_plain, f/task_ref_bit_plain, e/ref_whole_member), r3 probe ch2 / ch3 (`*ref.P`, `*ref_bit.P`)

### `Q-W4023LOC` — a run-time W4023 loses its location in staged runs and under JIT (`—`)
* symptom: a run-time `VITA-W4023` loses its `t.sv:L:C:` prefix and its `[in top.t]` instance in the staged work-library flow and under JIT (one-shot native, vm and interp keep both)
* status: diagnostic text only, pre-existing (PRE identical)
* fix: carry the location the one-shot run reports through the `.velab` and the JIT's diagnostic path

### `Q-FORCEAUTO` — `force` to an automatic variable is accepted (`—`)
* symptom: `force` (and procedural `assign`) to an automatic variable is accepted: in a frame task without a wait it panics `frame_eval.rs:445` "arg bind: no active call window" on every backend (N13_force_tw), with an `@(*)` it is refused only through the frame classify's E3009 (N13_force, N13_force_nc)
* illegal, IEEE 1800-2017 §6.21:5435-5436
* oracles: iv and sv2v refuse by name ("automatically allocated variables may not be assigned values using procedural force statements")
* `force u = {2{32'(3)}}` and `assign u = …` on an automatic local array are accepted too (f1, f2; iverilog and sv2v → iverilog refuse by name; PRE 79814020 and main's e0888973 alike)
* fix: refuse it by name at elaborate

### `Q-FNTIMING` — a function body accepts a timing control or a task enable (`—`)
* a function body accepts a timing control or a task enable: `function automatic void f; @(*) y = a; endfunction` runs (B14 `A end y=3` on every vita binary; iv "functions cannot have event statements", vl `%Error-FUNCTIMECTL`), and a task enable inside a function runs (K1 `assert (c) else u.tk(m);`, K2 `u.tk(m)`, K3 `st;` in a function called from `always_comb`; iv "Functions cannot enable/call tasks", vl "Functions cannot invoke tasks (IEEE 13.4)")
* status: pre-existing (PRE = POST)
* IEEE 1800-2017 §13.4:14443-14446 (a function shall not contain a time-controlled statement, shall not enable a task)
* fix: refuse at elaborate
* pins: a task enable inside a function's `fork... join_none` is legal (§13.4.4:14686-14692) and stays accepted (MK1 MK3, pinned in `implicit_read_set.rs`, the killers of mutant MF5)

### `Q-CVARPATEXT` — refusal text: a procedural assign beside a continuous one is named as a force (`—`)
* symptom: refusal text: a procedural continuous `assign` or a `deassign` of a `reg` / `integer` variable that a continuous `assign` also drives is refused with the force text: `reg [3:0] r; wire [1:0] x = 2'b01; assign r[1:0] = x; initial begin #1 assign r = 4'h0; …` (also `integer r; … assign r = 0;`, and `#1 deassign r;`) prints "error[VITA-E3018] E-ELAB-LVALUE-KIND: variable `top.r` is driven by a continuous `assign` and also by a `force` or `release`; IEEE 1800 §10.6.2 allows that, but v1 keeps a continuous `assign` to a variable that is not `logic` only as its sole writer — declare it `logic`" (`elaborate/src/cont_var.rs:221`)
* the statement is a procedural continuous assignment (IEEE 1800-2017 §10.6.1, ieee1800-2017.txt:10689), whose mixture with a continuous assignment §6.5 makes an error (:3483–3484,:3495–3497), and a `deassign` writes nothing
* oracles: iverilog refuses (`Cannot perform procedural assignment to variable 'r' because it is also continuously assigned.`), sv2v → iverilog runs `r=0000` / `r=xx01` (and refuses the `integer` cell)
* pins: the `logic` twin is accepted (Q-MIXCAPROC)
* evidence: PRE 9d60771d, every backend
* fix: a text naming the procedural continuous assignment or the `deassign`
* status: loud → loud
* source: r3 re-plan OP2 (probe s2t reg_pca_pa, int_pca_pa, reg_pca_dea)

### `Q-TDREDECL` — a type name declared twice in one package is accepted (`②`)
* symptom: a type name declared twice in one package is accepted where both oracles refuse it: `package p; typedef struct {logic [3:0] a; logic [3:0] b;} T; typedef struct packed {logic [3:0] a; logic [3:0] b;} T; endpackage` with `import p::T; T v; v = T'{4'h1, 4'h2};` prints `A m23 v=12` (row66.m23) where iverilog 13.0 refuses (`Type identifier T has already been declared`) and verilator 5.052 refuses (`Duplicate declaration of TYPEDEF`)
* witness: an enum `t` then a packed struct `t` in p, `p::t v; v = v.first;` `A dr06b 0 A0` (grid2.dr06b), both refuse alike
* cause: the newest registration decides, and the enum slot survives the struct item
* note: an explicit import then a local typedef of the name is §2's struct-binding-by-name (w2stale.pke.ps.mem)
* §5.2 row 41's holder reads what its flat twin reads on such source, admitted: a page vector after a `logic signed`, an `enum bit` or an unpacked record of its name, a struct element after a page vector of its name, a page vector declared twice (vita the last, sv2v the first) and a wildcard-imported name referenced, then declared (IEEE 26.3), each holder line = its flat twin's on PRE
* fix: refuse a second type declaration of a name in one scope
* status: silent-wrong on invalid code, pre-existing (PRE 01cac4b3 = row 66 POST)
* source: row 66 battery M23 / M28 discriminators

### `Q-ESCTDKEEP` — an escaped type name holding `::` escapes its module (`②`)
* an escaped type name holding `::`, declared in a module, escapes the module: the unit-end restore keeps every `::`-spelled slot the unit added, as a package twin (`hdl-parser/src/type_rec.rs:395–419` `unit_kept`; before §4.5.631 `scope.rs` `restore_scope_unit`, per map), and `ident` (`lib.rs:1303–1307`) names a declaration by its raw text, so `module m1; typedef logic [7:0] \q::t; endmodule` leaks into the next module: `module top; \q::t v;` runs `A e01 v=a5 b=8` where iverilog 13.0 (`syntax error`) and verilator 5.052 (`Can't find typedef/interface: 'q::t'`) refuse
* symptom: under a unit `typedef logic [7:0] \q::t;` a module-local 6-bit packed struct of that name replaces the unit's: `$bits(\q::t)` `A e05 v=a5 bt=6 bv=8` (e05; iverilog and verilator `A e05 v=a5 bt=8 bv=8`), an alias `typedef \q::t w_t;` `bw=6` (e07; both `bw=8`), and a module-local record `\q::r ` makes the unit's vector variable undeclared, E3010 `undeclared net/variable top.v` (e12; verilator `A e12 v=5a b=8`, iverilog `sorry: Unpacked structs not supported`)
* fix: keep a unit's package twins by origin (the endpackage write), not by spelling
* status: pre-existing (PRE 01cac4b3 = row 66 POST)
* source: row 66 lens-sound r1 P1

### `Q-AMBIMPORT` — a type name offered by two wildcard imports binds instead of being refused (`②`)
* symptom: two wildcard imports offering one TYPE name bind it where IEEE 1800-2017 §26.3 (ieee1800-2017.txt:35875–35876) makes the reference illegal: with an enum `st` in pa and a packed struct `st` in pb, `import pa::*; import pb::*; st v;` binds pa's (w2amb.mod.en_ps `A amb 3`, verilator 5.052 `A amb 3`, iverilog 13.0 `Ambiguous use of 'st'. It is exported by both 'pa' and by 'pb'.`), and a member write on it reads x (w2amb.mem.en_ps `A mem b=3 v=7 a=x`, iverilog ambiguous, verilator `%Error-ENUMVALUE`)
* symptom: the per-kind copy mixes the two: pa's packed struct with pb's unpacked record answers the member slot from pb (w2amb.mem.ps_rc `A mem b=8 a=3 b=5`, verilator `A mem b=6 a=3 b=5` from pa, iverilog ambiguous)
* symptom: q's packed struct then p's packed union, `b_t v; v = '{4'h1, 4'h2};` is E3009 `an assignment pattern '{…} is supported only as the whole right-hand side of an unpacked array assignment` (row66.m18; iverilog ambiguous, verilator `A m18 v=12`)
* scope: the constant half is §2's adjacency line (§4.5.591, `elaborate` `package.rs`), this the parser's type half (`hdl-parser/src/imports.rs` wildcard arm, `type_rec.rs:371` `copy_wildcard_slots`, IfAbsent per kind)
* fix: refuse a reference to a type name two wildcard imports of one scope offer
* status: pre-existing (PRE 01cac4b3 = row 66 POST)
* source: row 66 lens-diff r1 A2; battery disc m18

### `Q-GENVARALIAS` — a genvar reusing a variable's or an imported name is accepted (`①`)
* symptom: a genvar declared with the name of a variable or of a wildcard-imported name is accepted and the name resolves to the variable: `package p; logic [1:0][15:2] pa [2]; endpackage … import p::*; genvar pa; pa[1] = 14'h3fff;` (a16) prints `R fffXxxx xxxxxxx` on PRE 719e37d2, a17 `logic [1:0][15:2] pb; genvar pb; pb[1] = 14'h3fff;` `R fffXxxx`, where iverilog 13.0 reports `Could not find variable` and verilator 5.052 `Genvar 'pa' used outside generate for loop (IEEE 1800-2023 27.4)`
* IEEE 1800-2017 §27.4 (ieee1800-2017.txt:36449)
* note: row 29 r1 reached it through a static array on the packed chain (a4 `pa[1][9:4]`, PRE E3009) and r2 declined it
* fix: refuse the second declaration
* status: silent on invalid code, pre-existing

### `Q-ENUMCONV` — an implicit conversion to an enum is accepted (`—`)
* slot: past the last numbered slot
* slot: starts only on a track whose next C row cannot start
* an implicit conversion to an enum is accepted (IEEE 1800-2017 §6.19.3): b_mod_nat `R 1 1`, b_scalar `R 1`, b_frame_scalar `R 1`
* verilator %Error-ENUMVALUE, iverilog refuses
* PRE 79814020 and main's e0888973 alike
* face (2026-11-19, batch 6, §5.2 Q-LOSSYSPELL's premise judge 2): a fill and a sized x literal assigned to an enum variable: p8b_enumstr, `typedef enum logic [69:0] { E0 = 70'd0, E1 = 70'd1 } e_t;`, `e = 'x; ec = 70'bx;`: vita 54bc2791 rc 0 `A e=xxxxxxxxxxxxxxxxxx ec=xxxxxxxxxxxxxxxxxx...`; verilator 5.054 `%Error-ENUMVALUE: t.sv:5:9: Implicit conversion to enum 'enum t.e_t' from 'logic' (IEEE 1800-2023 6.19.3)` and `%Error-ENUMVALUE: t.sv:5:18: Implicit conversion to enum 'enum t.e_t' from 'logic[69:0]' (IEEE 1800-2023 6.19.3)`; iverilog 13.0 `t.sv:5: error: This assignment requires an explicit cast.` (twice); the same cell's string assignments are §3.b string-integral-assign-no-cast

### `Q-REALCASEEQ` — `===` / `!==` with a real operand is accepted (`①`)
* f10_compare_case_eq_real (the differential lens's F-D4; `real r; int i; r = 1.0; i = 1; $display("CE %0d", r === i);`) (batch 8's boundary differential reviews; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): rc 0 `CE 1`; iverilog 13.0 `t.sv:5: error: === operator may not have REAL or STRING operands.`; verilator 5.054 accepts, `CE 1`
* d015_real_caseeq_wildcard (agy's F-1; `real r = 3.0; int k = 3;` `(r === k), (r !== 4)`): `D015 1 1`; iverilog the `===` error and `t.sv:5: error: !== operator may not have REAL or STRING operands.`; verilator `D015 1 1`; agy's d101 (`r0 === vx`) the same
* IEEE 1800-2017 Table 11-1 (ieee1800-2017.txt:11374–11375): `=== !==` take "Any except real and shortreal"
* site (agy's F-1): `elaborate/src/expr_main.rs:1545-1572` `binary_real_operand_route` refuses Mod, Pow, the bitwise and the shift operators on a real and falls through `_ => {}` for the case equalities; the constant fold's face is K5 Q-REALSPLIT's rl_caseeq witness

### `Q-REALPACKMEMB` — a `real` member of a packed struct is accepted (`①`)
* d13_real_in_packed_refuse (the differential lens's F-D3; `typedef struct packed { real r; logic [3:0] a; } bad_t; bad_t b; initial $display("%h", b);`) (batch 8's boundary differential reviews; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): rc 0 `xx`; iverilog 13.0 `t.sv:2: error: Member r of packed struct/union must be packed.`; verilator 5.054 `%Error: t.sv:2:32: Unpacked data type 'real' in packed struct/union (IEEE 1800-2023 7.2.1)`
* IEEE 1800-2017 §7.2.1 (ieee1800-2017.txt:5989–5990): "Only packed data types and the integer data types ... shall be legal in packed structures."

### `Q-STREAMBITS` — `$bits` of an uncast streaming concatenation is accepted (`①`)
* f04_stream_width (the differential lens's F-D5; `logic [7:0] a; logic [3:0] b;` `$bits({>>{a, b})`) (batch 8's boundary differential reviews; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): rc 0 `ST4 12`; g21b_stream_rhs the same form, `SU9 16`; iverilog 13.0 `t.sv:5: sorry: Streaming concatenation not supported.`; verilator 5.054 `%Error: t.sv:8:32: Streaming concatenation cannot be used in an implicitly cast context (IEEE 1800-2023 11.4.14)` (g21b: `t.sv:10:32`)
* IEEE 1800-2017 §11.4.14 (ieee1800-2017.txt:12134–12138): "It shall be an error to use a streaming_concatenation as an operand in an expression without first casting it to a bit-stream type."

### `Q-STREAMNARROW` — a stream assigned to a narrower fixed-size target is truncated with no error (`①`)
* d143_stream_wide_and_slice (agy's F-2; `logic [7:0] a = 8'hAB, b = 8'hCD, c = 8'hEF; logic [15:0] narrow_dst;` `narrow_dst = {>>{a, b, c};`) (batch 8's boundary differential reviews; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): rc 0 `D143 abcdef00 cdef efcdab` (`cdef`), no warning but the timescale default; verilator 5.054 `%Warning-WIDTHTRUNC: t.sv:8:16: Target fixed size variable (16 bits) is narrower than the stream (24 bits) (IEEE 1800-2023 11.4.14)`; iverilog 13.0 `t.sv:7: sorry: Streaming concatenation not supported.`
* IEEE 1800-2017 §11.4.14 (ieee1800-2017.txt:12143–12144): "If the target represents a fixed-size variable that is narrower (has fewer bits) than the stream, an error shall be generated."
* site (agy's F-2): `elaborate/src/stream_concat.rs:246-250` (`pad_stream_rhs`) returns the stream unchanged when `lv_width <= stream_width`

### `Q-CLKSKEW` — a clocking skew is read as one token after `#`, and a `default` item skips its tail silently (`① F` · state: `filed`)
* kind: structural row (owner, 2026-12-17): filed when batch 9 dropped F-1STEP's span test (in at 5649f1fd, out again at 3fda037d) and kept PRE's reading; no chain position; its acceptance set below
* root (DEFAULT-ITEM-SILENT-SKIP): `parse_clocking_skew` (`hdl-parser/src/assertions.rs:172-191` at §4.5.658's tip) takes ONE token after `#`, plus the `1` `step` pair decided by `text_at`'s source spelling alone, so any gap between them (white space, a comment, an attribute, a line break, an `` `ifdef `` or `` `line `` gap, an include or a macro boundary) is read as `#1step` and handed to elaborate as the synthesized text `"#1step"`; the `default` item then skips every token up to `;` with no diagnostic (`assertions.rs:81-84`)
* why one row: two patches on this reader each moved the other half (batch 9's fix rounds): F-1STEP's span test refused spaced `#1 step` and so fed the default item's skip (the review's F-AGY2-1: `default input #1 step output #0; output sig;` PRE rc 1 → rc 0 `A29 OK`, the user's `output #0` dropped); round D's leftover check refused legal `#p::d` / `#$unit::du` / `#p :: d` (its premise judge's C1); a third patch on the shape was not built (owner, 2026-12-17)
* accepted though illegal (PRE = POST; verilator 5.054 refuses each with a syntax error; iverilog 13.0 has no clocking blocks): spaced `input #1 step sig;` and `default input #1 step;` `cb=1` (`%Error: t.sv:4:19: syntax error, unexpected IDENTIFIER, expecting ',' or ';'`); `default input #1step junk + 3 ( ;` `cb=1` and `default input #1step foo;` `cb=1` (`%Error: t.sv:4:26: syntax error, unexpected IDENTIFIER, expecting ';' or output`); the gap forms `#1/*c*/step`, `#1(* a *)step`, `#1<newline>step`, `#1//c<newline>step`, form feed, CRLF, an include boundary, a macro continuation, a macro paste, `` `celldefine `` between the two tokens; `default input #1 \output #0;`
* refused though legal: `input #1 step;` (the skew `#1` on a signal named `step`) is a syntax error `expected identifier, found ';'` (verilator lint rc 0); `input #1 step, sig;`, `input #1 step = sig;`, `output #1 step;` the same; edge_identifier skews (`default input #1step output negedge;`, IEEE 14.3's own example "legal") `` expected a skew (`#…`) after `default output`, found keyword 'negedge' `` (verilator: `Unsupported: clocking event edge override`; three ibex DV interfaces spell it)
* loud with the wrong text: `default input #1ns output #2ns;` and its kin quote `#1` (or `#01`, `#(`) instead of what was written, the tail skipped
* IEEE 1800-2017 A.2.2.3 `delay_value ::= unsigned_number | real_number | ps_identifier | time_literal | 1step` (`1step` is one terminal; ieee1800-2017.txt:4041-4046); §5.3 white space separates tokens; §14.3 `clocking_skew ::= edge_identifier [delay_control] | delay_control` and `default_skew ::= input clocking_skew | output clocking_skew | input clocking_skew output clocking_skew` (txt:15057-15070)
* start (the fix round's re-plan 2, 2026-12-17): option A, a skew reader that consumes one complete `delay_value` (a `1step` arm that keeps the text `#1step`, `ps_identifier` with its package scope, `$unit ::`, a refused comma list, `edge_identifier [delay_control]`) and refuses any leftover before `;`; option C kept as the fallback; the acceptance set is that round's 406 axis cells, its 32 `parse_delay` probe forms and the premise cells of rounds C, D and B, plus batch 9's round-3 reviews' 145 + 130 + 45 cells (local run log)
* not the fix: round D's candidate patch (`420b1e6d`), refused by its premise judge (C1: legal `#p::d` refused)
* beside it, not in it: Q-CLKDRV (K6; the x a clocking output drives is the engine's, measured with no skew at all); Q-ONESTEP (`1step` outside a skew, another reader); Q-COVSKIP (the same skip in a covergroup header)
* docs when it lands: `docs/IEEE_CHECKLIST.md` 14.4, `docs/manual/006_limitations.md` (clocking skews: it names only the refusal)
* witness: PRE = batch 8's binary `c6115da5`, POST = §4.5.658's tip `132563c1`, re-run at batch 9's landing: p_clk_in_1_step_sig_plain, p_clk_def_1_step_plain, ld_def_skip_junk, d1_def_stray (`cb=1`), s1_cont_mac_double_bs, s1_inc_split_plain (`OK`), q1_f16_U (the `negedge` message), all PRE = POST

### `Q-ONESTEP` — `1step` outside a clocking skew is read as `#1` and the name `step` (`①` · state: `filed`)
* symptom: no reader outside `parse_clocking_skew` knows the terminal `1step`: procedural `#1step = 4'd9;` runs as `#1` and `step = 4'd9` (e09 `e09 t=2 step=9`; a38 `#1step = 5;` `A38 step=5`); SVA `a |-> ##1step` runs (y10 `y10 fail t=25`); the legal `#1step $display(...)` (f15) and `wire #1step w;` (f33) are refused (E2002 `expected '=' or '<=' after lvalue, found '$display'`; `expected ';', found identifier 'w'`)
* oracles: verilator 5.054 refuses e09 (`syntax error, unexpected '='`) and y10 (`syntax error, unexpected 1step`); iverilog 13.0 refuses e09 / a38 (`Could not find variable ``tep''`: it lexes `1s` and `tep`) and f15 / f33
* IEEE 1800-2017 A.2.2.3 `delay_value ::= ... | 1step`; `hdl-parser/src/blocks_timing.rs:23`'s doc says `1step` "is anyway lexed elsewhere": it is not
* witness: PRE = POST (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing) on e09, a38_proc_delay_1step, y10, f15, f33
* source: batch 9's differential review round 3 (F2) and agy round 2 (F-AGY2-N2); `docs/IEEE_CHECKLIST.md` 3.14.3

### `Q-UDPINIT` — a UDP `initial` value is taken from the last character of whatever is written (`①` · state: `filed`)
* symptom: `parse_udp_decl` (`hdl-parser/src/udp.rs:146-156`) joins the tokens up to `;` and keeps the last non-space character, so `initial q = 1'b \x ;` (ui_esc `U o=x`), `initial q = \x ;` (n50 `N50 q0=x`; e2b `E2 q0=x`), plain `initial q = x;` (udp_init_x__sp `U q=x`), `X` and prefixed forms (a14, a15) all run
* oracles: iverilog 13.0 `t.sv:3: syntax error`; verilator 5.054 `%Error: t.sv:3:15: Can't find definition of variable: 'x'` (`Number is missing value digits: 1'b` on ui_esc)
* IEEE 1800-2017 §29.7: `init_val ::= 1'b0 | 1'b1 | 1'bx | 1'bX | 1'B0 | 1'B1 | 1'Bx | 1'BX | 1 | 0`
* the one raw-spelling reader in the parser that is not fail-closed (batch 9's soundness review, round 2, F1)
* witness: PRE = POST (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing) on ui_esc, n50_udp_initial_esc_val, e2b_udp_init_x, udp_init_x__sp
* note: the plain UDP twins where the oracles disagree with vita or with each other (udp_in_x0__sp, udp_out_x__sp, udp_edge_pair__sp, udp_state_x__sp; agy a05 a09 a11 a17) are recorded, not chased
* source: batch 9's fix-round premise judges (N2, round C's F1) and its re-plan (N2+)

### `Q-NETTYPEESC` — `` `default_nettype \none `` is taken as a net type other than none (`①` · state: `filed`)
* symptom: `` `default_nettype \none `` runs with an implicit net (`` warning[VITA-W2003] W-PARSE-IMPLICIT-NET: implicit net `top.w` inferred as a 1-bit wire ... ``, `N w=1`); `` `default_nettype \wire `` resets `none` (agy a48)
* oracles: iverilog 13.0 `` t.sv:1: error: Invalid `default_nettype directive. ``; verilator 5.054 `` %Error-UNSUPPORTED: t.sv:1:1: Unsupported: `default_nettype of other than none or wire ``
* site: `hdl-preprocess/src/directives.rs:64` (the directive's argument is read before the lexer's escaped-name rule)
* witness: pp_nettype__esc PRE = POST (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing)
* source: batch 9's fix-round re-plan (F-NETTYPE-ESC)

### `Q-COVSKIP` — a covergroup header's tail is skipped to `;` with no diagnostic (`①` · state: `filed`)
* symptom: `covergroup cg @(posedge clk) junk + 3 ( ;` runs (`J10 OK`): `hdl-parser/src/cover.rs:36-38` skips every token up to `;`
* oracle: verilator 5.054 `%Error: t.sv:4:32: syntax error, unexpected IDENTIFIER, expecting ';'`
* the same class as Q-CLKSKEW's `default` item skip (a recovery skip with no diagnostic)
* witness: j10_cg_header_junk PRE = POST (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing)
* note (batch 10's S7 census): the silent twin is the skip of a covergroup's formals and of the arguments of `new` (`hdl-parser/src/cover.rs:9-10`, `:136`): §2 `covergroup-formals-and-new-args-skipped`
* source: batch 9's differential review, round 2 (F-L2-4)

### `Q-TIMELITEXP` — a real literal with an exponent touching a time unit is read as a time literal (`①` · state: `filed`)
* symptom: `#2.5e1ps;` waits 25 ps (`Q2K t=0 rt=0.025`): `maybe_time_literal` (`hdl-parser/src/blocks_timing.rs`) is reached from the `RealExp` arm (`expr_primary.rs`)
* oracle: verilator 5.054 `Can't find definition of task/function: 'ps'`
* IEEE 1800-2017 A.8.4: `time_literal ::= unsigned_number time_unit | fixed_point_number time_unit` (no exponent)
* witness: q2_k_proc_exp_unit PRE = POST (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing)
* source: batch 9's round-D premise judge (F2)

### `Q-PPJOIN` — the preprocessor joins tokens across an include end or a doubled continuation (`①` · state: `filed`)
* symptom: an included file that ends without a line feed is glued to the next line's first token (`dir_include`, `hdl-preprocess/src/directives.rs:328-...`, emits no separator after the include); a `` `define `` line ending in `\\` + newline loses both backslashes (`directives.rs:218`, `:224`, the continuation joined twice), so `` `define M input #1 \\<newline>step sig; `` becomes `#1 step sig;` and runs (`OK`)
* oracle: verilator 5.054 refuses s1_cont_mac_double_bs (`%Error: t.sv:7:3: syntax error, unexpected endclocking, expecting ',' or ';'`)
* reaches Q-CLKSKEW's reader today; the defect is the preprocessor's
* witness: s1_cont_mac_double_bs PRE = POST (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing); the include end from batch 9's agy soundness review round 2 (S2-1, PRE = U2 = round-2 tip), not re-run
* source: batch 9's agy soundness reviews, round 2 (S2-1) and round 3 (S1-N1)

### `block-label-hides-net-accepted` — a nested block's label that hides a net is read as the net (`①` · state: `filed`)
* symptom: in a block, `s` names both a nested `begin : s` and (in the module) a variable; a read of `s` in the outer block is the variable's, where the label is the nearer declaration and the program is illegal; rc 0
* witness: e38, `int s = 11;` in `t` and `initial begin : p int q; q = s; begin : s int v; v = q + 1; r = v; end … $display("e38 r=%0d s=%0d", r, t.s); end`: main = pre `e38 r=12 s=11`
* oracles: iverilog 13.0 `error: Unable to bind wire/reg/memory `s' in `t.p'`; verilator 5.054 `Found definition of 's' as a BEGIN but expected a variable`
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33529-33533): a name declared locally, here as the block's label, "shall be used"; it is not a variable
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F3

### `unpacked-dim-names-own-name` — an unpacked dimension that names the variable being declared takes the outer constant (`①` · state: `filed`)
* symptom: `logic u [u-1:0];` in a generate block under an outer `localparam int u = 4` takes the outer `u` (size 4); a package function's local `bit u [((u == q::U) ? 3 : 7)]` answers size 0
* witness: own2, `localparam int u = 4; if (1) begin : g logic u [u-1:0]; initial $display("own2 size=%0d", $size(u)); end`: main = pre `own2 size=4`; own4, the function form in a package: `own4 size=0`
* oracles: iverilog 13.0 `Circular dependency detected in declaration of 'u'.`; verilator 5.054 `Internal Error: … V3Width.cpp:3433: circular, but without value`
* IEEE 1800-2017 §23.9 (ieee1800-2017.txt:33523-33533): `u` is declared in the block, so its own dimension is circular
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F4

### `nonvoid-function-name-alone-accepted` — a non-void function's name without parentheses reads the outer constant of its spelling (`①` · state: `filed`)
* symptom: in a generate block that declares `function int f()`, the expression `f` (no parentheses) under a module `localparam int f = 5` prints 5; in the module's own scope vita refuses it
* witness: w1_function_name_alone, `localparam int f = 5; if (1) begin : g function int f(); return 7; endfunction initial begin #1 $display("%0d", f); end end`: main = pre `5`
* oracles: iverilog 13.0 `ERROR: … $display does not support argument type (vpiFunction).`; verilator 5.054 `Found definition of 'f' as a FUNC but expected a variable`
* IEEE 1800-2017 §13.5.5 (ieee1800-2017.txt:14924-14926): the parentheses are optional only for a void function, a task, or a class method; §23.9
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5b plan, filing F10

### `unnamed-clocking-accepted` — an unnamed non-default clocking block is accepted and an unnamed default block's item can be read (`①` · state: `filed`)
* symptom: `clocking @(posedge clk); input q; endclocking` (no name, not `default`) compiles and runs; and a reference to an item of an unnamed default block through the compiler's own name `__anon_clk_0.q` reads it
* witness: k_anonclk, `always @(posedge clk) q <= q+1; clocking @(posedge clk); input q; endclocking`, `$display("q=%0d", q)` after four edges: main = pre `q=3`; k_anonleak, `default clocking @(posedge clk); input q; endclocking` and `$display("leak=%0d", __anon_clk_0.q)`: `leak=3`
* oracles: verilator 5.054 `syntax error, unexpected '@'` (k_anonclk) and `Can't find definition of scope/variable: '__anon_clk_0'` (k_anonleak); iverilog 13.0 syntax error on both (no clocking)
* IEEE 1800-2017 §14.3 (ieee1800-2017.txt:15078-15079): "Only default clocking blocks may be unnamed. Declarations in unnamed clocking blocks may not be referenced."
* cause (read at `3ac5fb47`): `elaborate/src/sva_clocking.rs:601` names the block `__anon_clk_<n>` and :790-791 mints `<scope>.__anon_clk_<n>.<item>`, though the comment at :597-599 says "No `cb.sig` alias"; `crates/cli/tests/clocking_n4.rs:338` `anonymous_block_compiles_without_error` pins the acceptance (that pin flips with the repair)
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S4 plan (F-ANONCLK, premise rounds 3 and 4)

### `coverpoint-undeclared-name-accepted` — a coverpoint of a name nothing declares gives no diagnostic (`①` · state: `filed`)
* symptom: `coverpoint nosig;` with no `nosig` in scope is accepted at rc 0 and the design runs
* witness: kg36, `module t; covergroup cg; coverpoint nosig; endgroup cg c = new; endmodule`: main = pre rc 0, no message but the timescale warning
* oracles: verilator 5.054 `Can't find definition of variable: 'nosig'`; iverilog 13.0 syntax error (no covergroup): 1 oracle
* IEEE 1800-2017 §26.3 (ieee1800-2017.txt:35870-35872): "it shall be illegal if no identifier can be found that matches the reference"
* pre-existing: main (batch 9's binary `132563c1`) and pre (batch 10's S5a binary `9fdcdba7`) print the same lines, run at batch 10's landing docs against the tip `3ac5fb47`
* source: batch 10's S5a differential review (lens-d P6)

### `signed-of-real-accepted` — `$signed` over a real is accepted in 7 of 22 positions (`—` · state: `filed`)
* `$signed(real)` accepted in 7 of 22 positions (iverilog refuses all)
* make loud
* 2 oracles
* OPEN
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): g27 `$signed(r)` rc 0 `-3`; iverilog 13.0 `t.sv:5: error: The argument to $signed must be a vector type.`; verilator 5.054 `%Error: t.sv:5:29: Expected integral input to SIGNED`
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 12): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `specparam-data-type` — a `specparam` with a data type, or outside a module, is accepted (`—` · state: `filed`)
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
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 21): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `typeparam-value-signing` — a type-parameter value with a second or misplaced signing is accepted (`—` · state: `filed`)
* symptom: a type-parameter value with two signings, or a signing after its packed range, is accepted, the first signing winning (`hdl-parser/src/type_params.rs:457` `:462` `:483`)
* IEEE 1800-2017 A.2.2.1 `data_type::= integer_vector_type [ signing ] { packed_dimension } | integer_atom_type [ signing ]` (ieee1800-2017.txt:52141-52143): one signing, before the dims
* witness: i08_tpval_dbl `module c #(parameter type T = int signed unsigned);` `T v;` `v = -1;` `$display("A vlt=%0d b=%0d", v < 0, $bits(v));` PRE vita-main 8c970e9b and S1v-Q `A vlt=1 b=32` at exit 0
* witness: i09_tpval_trail `parameter type T = logic [3:0] signed` with `v = 4'hF;` PRE `A vlt=1 b=4`
* oracles: iverilog `t.sv:1: syntax error` `I give up.`, sv2v `sv2v: t.sv:1:42: Parse error: expected comma or end of declarations` (`:43` on i09), verilator `%Error: t.sv:1:42: syntax error, unexpected unsigned` (`t.sv:1:43: syntax error, unexpected signed` on i09)
* note: S1v-Q refuses a leading signing only, and a type-parameter value does not route through `parse_param_prefix`
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 22): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `negative-replication-count` — a negative replication count is accepted (`—` · state: `filed`)
* A negative replication count is accepted (`fold_count`, `const_eval_u32`)
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 37): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `enum-base-overflow-silent` — an enum base wider than 2^64 bits runs with a wrapped width (`—` · state: `filed`)
* symptom: an enum base range whose bound overflows 64 bits folds to a wrapped width and the design runs, where both oracles refuse it
* witness: b_base_ovf `typedef enum logic [4611686018427387904*4+3:0] {A = 20, B} e_t;` `v = B;` `$display("L n=%s v=%0d", v.name, v);`: PRE 56c997be `L n= v=1` rc 0
* oracles: iverilog `warning: verinum::as_long truncated 66 bits to 63, returns 3` and `t.sv:2: error: Enumeration name A has a value that is too large 32'sd20.`; verilator `%Error-ENUMITEMWIDTH: t.sv:2:55: Enum value exceeds width of enum type (IEEE 1800-2023 6.19)`
* note: PARSE-1 premise E2, kept byte-equal by PARSE-1
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 44): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `enum-label-wrong-size` — a sized enum label whose size differs from the base is accepted and mis-read (`—` · state: `filed`)
* witness: c8_wide_u64lit (`typedef enum logic [69:0] {A = 64'h8000_0000_0000_0000, B}`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing): PRE = POST `H8 f=18000000000000000 l=8000000000000001`
* oracles: iverilog 13.0 `Enumeration name A has an incorrectly sized constant.`; verilator 5.054 `H8 f=008000000000000000 l=008000000000000001`; 1 oracle refuses + IEEE, verilator accepts
* IEEE 1800-2017 §6.19: "If the integer value expression is a sized literal constant, it shall be an error if the size is different from the enum base type, even if the value is within the representable range."
* note: k03h_label_signed_hand (`typedef enum logic signed [3:0] {Q0 = 2'h2, Q1}`, re-run at batch 8's landing): PRE = POST `K3 q=2 n=-2` (the label table reads `2'h2` at its own 2 bits by the base sign, `hdl-parser/src/const_fold.rs` `const_lit_enum`, while the stored value is 2), iverilog `t.sv:5: error: Enumeration name Q0 has an incorrectly sized constant.`, verilator `K3 q=2 n=3`; fix: refuse as iverilog (correct-or-loud), a K7 neighbour (accepted though IEEE forbids); cause home K3 `Q-PARSEFOLD` (the label cast, §6.19)
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 52): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `md-param-reversed-sized-select` — a reversed sized select of a multi-dimensional packed parameter reads x digits (`—` · state: `filed`)
* cause: `hdl-parser/src/packed_md.rs:332` reads the bounds with `const_lit` (Decimal only) and declines the sized form, so the reversed-select refusal never fires and the lowering embeds the raw bounds
* witness: r04_md_rev_h (`parameter logic [2:0][3:0] P = 12'h321`, `$display("R4 v=%h", P[2'h0:2'h2])`; PRE = batch 7's binary `7b472bd3`, POST = §4.5.657's tip `c6115da5`, re-run at batch 8's landing, whole output files equal): PRE = POST `R4 v=` and 4194304 hex digits, 4194303 `x` then `3` (counted at batch 8's landing; c-ENUM's filing text said "4194304 x digits")
* oracles: no oracle on the sized form: verilator 5.054 `R4 v=xx3` on the method form `P[x.first:x.last]`, iverilog 13.0 no line (packed array parameters unsupported); IEEE
* IEEE 1800-2017 §11.5.1: "The first expression shall address a more significant bit than the second expression."
* note: the decimal form `P[0:2]` is refused (E2002 "a range select in the dimension's own direction ...", r04_md_rev_dec), and so is the method form (r04_md_rev_m); c-ENUM's plan 2 fixed it in its slice S1b, plan 3 has none; cause home K3 `Q-PARSEFOLD`
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 53): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `signed-string-arg-accepted` — `$signed` of a string and two-argument `$unsigned` are accepted (`—` · state: `filed`)
* `$signed(<string>)` and `$unsigned(a, b)` are accepted
* make loud
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 70): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `signed-real-fn-body` — `$signed` over a real in a function body is accepted (`—` · state: `filed`)
* `$signed(<real>)` in a function body is accepted
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 85): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `real-unsigned-accepted` — `real unsigned r;` is accepted (`—` · state: `filed`)
* `real unsigned r;` is accepted
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 86): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `variable-hides-cast-type` — a cast by a name that a variable hides is taken as the type's (`—` · state: `filed`)
* `module t; typedef enum byte {A, B} q_t; int x = 32'h51ff; if (1) begin : g int q_t = 8; initial $display("%h", q_t'(x)); end endmodule` prints `ff` at rc 0
* oracles: verilator 5.054 `Expecting expression to be constant, but variable isn't const: 'q_t'`; iverilog 13.0 `syntax error`
* IEEE 1800-2017 §6.24.1: the casting type is a type, a constant or a signing
* cause: `hdl-parser/src/enum_cast.rs` `constant_hides_type` counts constants only, because a plain block's variables have no scope of their own in the parser
* pre-existing for a vector typedef; for an enum it was E3009, as every cast to one was
* source: closing `enum-type-cast-refused` (2026-12-26)
* OPEN

### `illegal-function-result-type` — a function header with a signing word or a range at a place the grammar has none is accepted (`—` · state: `filed`)
* `function automatic unsigned integer f(input int n);`, `int unsigned signed f`, `[3:0] integer f` and `logic [31:0] signed f` run at rc 0 without a message: with `f = n;`, `$display("%0d", f(-2))` prints `4294967294`, `-2`, `-2`, `-2`
* 2 oracles: iverilog 13.0 `syntax error` on each; verilator 5.054 `syntax error, unexpected integer, expecting '['`, `unexpected signed`, `unexpected integer`, `unexpected signed`
* IEEE 1800-2017 A.2.6 (ieee1800-2017.txt:14462-14464) `function_data_type_or_implicit ::= data_type_or_void | implicit_data_type`; A.2.2.1: `integer_atom_type [ signing ]`, `integer_vector_type [ signing ] { packed_dimension }`, `implicit_data_type ::= [ signing ] { packed_dimension }`
* cause (read at `15cf7f56`): `hdl-parser/src/functask.rs` `parse_function_def` reads `[ signing ] [ range ] type` in its last arm and one more signing word behind every type
* neighbour: `real-unsigned-accepted`
* pre-existing: batch 10's binary (`a521aa01`) prints the same
* source: the review of PR 18 (2026-12-26)
* OPEN

### `foreach-index-moved-by-next` — `x = M.next(k)` in the body of `foreach (M[k])` moves the walk (`—` · state: `filed`)
* `module top; int M[int]; int x, n; initial begin M[2] = 1; M[3] = 1; M[9] = 1; #1; foreach (M[k]) begin n++; x = M.next(k); if (n > 9) $finish; $display("%0d x=%0d", k, x); end $display("n=%0d", n); end endmodule`: vita prints `3 x=1`, `9 x=0`, `n=2`; verilator 5.054 `3 x=1`, `9 x=1`, `9 x=0`, `n=3`; iverilog 13.0 does not take the text
* illegal text: IEEE 1800-2017 §12.7.3 "foreach-loop variables are read-only"; verilator 5.054 takes it and walks on
* cause: `elaborate/src/dynarr.rs` `dyn_blocking_special`, the `Call` arm asks for the index and not for the status variable
* pre-existing: main `095d266f` prints the same
* source: the review of PR 16 (2026-12-26)
* OPEN

### `nested-zero-replication` — a zero-count replication nested in a concatenation operand runs (`—` · state: `filed`)
* A zero-count replication nested inside a concatenation that is itself a concatenation operand (`{8'hA5, {{(Z){1'b1}}}}`, `Z = 0`) runs at exit 0 (`r=0000014a`; `{{(Z){1'b1}}, {(Z){1'b0}}}` `r=00000000`) where iverilog refuses ("Concatenation/replication may not have zero width in this context") and verilator errors (`ZEROREPL`; sv2v reads `a5`): the zero-count rule (IEEE §11.4.12.1, `expr_main.rs`) admits a zero count whose parent is a concatenation without asking whether that concatenation is itself empty
* pre-existing (PRE = R2 = R3, §4.5.601 round-3 differential review)
* oracles: 2 oracles
* status: OPEN (filed as §5.2 Q-ZEROREPL with the run-time arm's other zero shapes)
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 100): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `negative-signed-count` — a negative two-bit signed replication count reads unsigned (`—` · state: `filed`)
* A negative signed replication count of two bits is read unsigned in a constant: `localparam logic [15:0] L = { 4'hA, {2'sb11{4'hF}}, 8'h5C };` is `ff5c` at exit 0, where iverilog 13.0 and sv2v refuse ("Concatenation repeat may not be negative (-1).") and verilator 5.052 reports "Replication value of < 0 or X/Z not legal"
* IEEE 1800-2017 §11.4.12.1
* silent
* pre-existing (row 40 plan b_negnarrow, local run log)
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 101): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `unsized-concat-operand` — an unsized constant concatenation operand is accepted (`—` · state: `filed`)
* An unsized constant operand of a concatenation is accepted: `localparam logic [47:0] L = { 4'hA, 1 };` is `000a00000001`, = sv2v and verilator 5.052, where iverilog 13.0 refuses ("Concatenation operand \"'sd1\" has indefinite width."), IEEE 1800-2017 §11.4.12 (ieee1800-2017.txt:11976) makes it illegal
* leniency, recorded (row 40 plan b_unsz_ctl; the string twin is §3 string-concat-unsized)
* OPEN
* witness (2026-12-13, batch 8's differential lens, re-sighted; PRE = batch 7's binary, POST = §4.5.657's tip; PRE == POST): b02 `b = {1, 2'b01}` rc 0 `00000101`; iverilog 13.0 `t.sv:4: error: Concatenation operand "'sd1" has indefinite width.`; verilator 5.054 `%Warning-WIDTHCONCAT` and `00000101`
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 102): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `dead-arm-zero-width` — a zero-or-negative indexed width in a dead `?:` arm runs the live arm (`—` · state: `filed`)
* A zero-or-negative indexed width that only the constant domain reads in the UNSELECTED arm of a constant `?:` runs on the live arm: a parameter value (z.lp_tern_dead `localparam logic [7:0] X = (N > 0) ? P[0 +: N]: 8'h33`, `N = 0`: `X=33`; y.lp_tern_int `X=51`), a declaration bound (y.decl_range_tern `b=4`), a generate condition (y.genif_tern `o=22`), an enum value (y.enum_val `e=7`), an override (y.override_tern `W=4`), a package localparam (y.pkg_lp_tern `X=33`), a generate-block or genvar-dependent one (w.gen_lp_dead_tern, w.genvar_dead_tern `X=33`)
* every oracle that parses them refuses (IEEE 1800-2017 §11.5.1; sv2v prints the package one)
* the constant domain's `Ternary` arms never fold the dead arm (`const_eval_in_scope`, the wide fold, the constant-function interpreter), so a fix is the shared fold or every constant consumer (row 65 left it; F tier)
* an undefined name there binds the same way (Q-XFALLBACK lens D D-3: `localparam int P = 1'b1 ? 2: NOSUCH;` `P=2` and a declaration bound `[(1'b1 ? 3: NOSUCH):0]` `b=4` on PRE 719e37d2, the taken-arm twin E3009 "undefined name `NOSUCH`"; iverilog 13.0 "Unable to bind parameter", verilator 5.052 "Can't find definition of variable", sv2v → iverilog `P=2` / `b=4`; IEEE 1800-2017 §6.5, ieee1800-2017.txt:3544: data shall be declared before they are used)
* oracles: 3 oracles
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 110): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `unreferenced-pkg-zero-width` — a zero indexed width in an unreferenced package's routine runs (`—` · state: `filed`)
* A zero indexed width in a routine of a package nothing references runs, because vita elaborates only a referenced package's routines (z.pkg_fn_unc, y.pkg_fn_lit, y.pkg_task_unc: `v=a5`)
* iverilog and verilator refuse, sv2v drops the package (an imported or called one is refused, §4.5.601)
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 111): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `signed-negative-width` — a signed parameter holding a negative indexed width reads unsigned (`—` · state: `filed`)
* A signed parameter holding a negative indexed width reads as its unsigned bit pattern in a constant position: `P[0 +: N]` with `localparam logic signed [3:0] N = 4'sb1000` sizes `logic [P[0 +: N]:0]` from width 8 (`b=4`, = iverilog and sv2v; verilator refuses) where the run-time select refuses it as negative (§4.5.601) and a negative sized literal width is refused (§4.5.607): `const_param_select` declines the signed width and the wide fold's `IndexedPart` arm (`const_wide.rs`, `fold_count`) reads it unsigned, in every constant consumer (row 65 review round 1, sound N2)
* hand-IEEE (verilator answers the sign axis two ways, row 65 F2 ruling)
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 112): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `assoc-copy-key-types` — a copy between associative arrays of different key types is accepted (`—` · state: `filed`)
* A whole-array copy between two keyword-atom associative arrays of different key types is accepted and copies the keys as stored (q6_copy_leg `[int]` to `[byte]`: `A n=2 b5=1 b300=2 b44=0 ex300=1`, the `[byte]` array holding key 300)
* verilator refuses the assignment at compile (`no viable overloaded '='`), IEEE 1800-2017 §7.9.9 wants one index type
* a typed key refuses it since §4.5.616
* verilator + hand-IEEE
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 122): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `nested-select-of-bit` — a nested part-select read of a bit-select is accepted (`—` · state: `filed`)
* A nested part-select READ of a bit-select is accepted: `logic [1:0][15:2] b; … b[1][9][0:0]` (rd_b1p_c) reads `R 0` on PRE 719e37d2, where iverilog 13.0 ("the number of indices (3) is greater than the number of dimensions (2)"), sv2v → iverilog and verilator 5.052 ("Illegal bit or array select; type does not have a bit range") refuse the select (a part-select of a scalar)
* row 29 plan, PRE = r1–r3
* lenient accept
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 129): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `net-variable-select-assign` — a continuous assign to a net through a variable select runs, sticky (`—` · state: `filed`)
* A continuous `assign` to a NET with a variable select runs with sticky drivers: `wire [7:0] w; assign w[i +: 4] = a;` (a = 4'h5, i = 0 then 4) prints `R zzzz0101` / `R 01010101` on PRE 719e37d2 (verilator 5.052 `R 00000101` / `R 01010101`), where iverilog 13.0 and sv2v → iverilog refuse ("Indexed part select base expression must be a constant integral value in this context.") and IEEE 1800-2017 A.8.5 `net_lvalue` takes a constant select only
* lenient accept
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 130): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `xz-range-lsb` — an x / z or zero-divisor lsb of a declared range folds to 0 (`—` · state: `filed`)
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
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 132): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `xz-decimal-bound` — a malformed decimal x / z literal in a range bound is accepted (`—` · state: `filed`)
* symptom: a decimal literal that mixes an x or z with digits is accepted in a range bound and folds silently
* witness: c1_dmal `logic [4'd1x: 0] w;` PRE vita-main 8c970e9b rc 0 `A bw=1`
* oracles: iverilog `t.sv:2: syntax error`, sv2v `t.sv:2:14: Parse error: unexpected token 'x' (Id_simple)`, verilator `%Error: t.sv:2:10: Mixing X/Z/? with digits not legal in decimal constant: 1x`
* note: the S1v-R prototype pR2 refused it with a false C1 cause (x / z bits of a literal), and pRp kept PRE's value
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 133): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `unpacked-size-div0-dropped` — an unpacked size dimension that divides by zero is dropped (`—` · state: `filed`)
* symptom: SILENT: an unpacked size dimension `[8/0]` or `[0/0]` is dropped at rc 0, so `$size` and `$bits` read the element alone
* witness: g12_size_x `logic [1:0] b [8/0]; int c [0/0];` `$display("A %0d %0d %0d", $size(b), $bits(b), $size(c));`: PRE = POST `A 2 2 32` rc 0; f36_md_shared_span `A 48 2` the same way
* oracles: iverilog `t.sv:2: error: Dimension size must be greater than zero.`, verilator `%Error: t.sv:2:19: right side of bit range isn't a two-state constant (IEEE 1800-2023 6.9.1)`, sv2v → iverilog `A x x x`
* note: batch 3 lens-diff G12, PRE = POST, not batch 3's; main's re-measure on the frozen binaries confirmed it (R4)
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 136): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `extends-other-module` — a class extending a class declared in another module is accepted (`—` · state: `filed`)
* A class extending a class declared in another module is accepted (q2.two_modules: `ga=0d a=5`; verilator `Class for 'extends' not found`)
* accept-invalid
* verilator
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 143): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `class-field-x-actual` — a class field's range over an x parameter actual is silent (`—` · state: `filed`)
* symptom: a parameterized class field's range over an x actual folds silently: `monomorph.rs:20` substitutes the actual at the name's span, and a class field is not a `DeclSite::Module` site
* witness: c1_class `class C #(parameter W = 4); logic [W: 0] f; endclass` `C #(4'bx1) h;` PRE vita-main 8c970e9b rc 0 `A bf=1` (the S1v-R' prototype pRp the same)
* oracles: verilator `%Error: t.sv:3:12: left side of bit range isn't a two-state constant`; iverilog and sv2v cannot parse the class
* note: an under-report: a range bound shall not hold x or z (IEEE 1800-2017 §6.9.1), the class of §K7 xz-range-lsb
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 144): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `declaration-order-accept` — a type name used before a later same-name declaration binds the earlier one (`—` · state: `filed`)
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
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 149): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `union-member-pattern` — an untyped nested pattern for a packed-union member concatenates all members (`—` · state: `filed`)
* an untyped nested `'{…}` for a packed-union member concatenates every member of the overlay and is right only where the target truncates the surplus away: b11gu `'{c: 4'h7, u: '{4'h5, 4'h6}}` `r=56`, verilator and sv2v → iverilog `r=76`
* n01_u `r=57` (sv2v → iverilog `57`, iverilog `67`)
* b11u `r=67`, b11f `r=57` and r8a's array initializer are right by truncation (= verilator and sv2v → iverilog)
* PRE = POST
* the typed pattern refuses it (§4.5.609)
* fix: lower the nested value against the member's own width
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 150): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `typed-pattern-class-name` — a typed pattern over a class name shadowing a struct is accepted (`—` · state: `filed`)
* a module-local `class s_t` shadowing a unit packed struct `s_t` leaves the struct's typedef entry under the name (a class name is registered by a prescan that runs before every typedef and never overrides one), so `s_t'{4'h3, 4'h1}` is accepted (k06 `w=31`) where verilator rejects the source (`Assignment pattern applies against non-struct/union data type: 'class{}s_t'`)
* accept-invalid
* fix: give a class declaration a registration where it is declared (`TypeInfo::bind`, §4.5.609) so the newest-registration rule refuses it
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 151): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `gen-event-shadow-param` — a generate block's `event` shadowing an outer parameter runs silently (`—` · state: `filed`)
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
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 153): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `deferred-assert-block` — a declaring block in a deferred assertion's action is not hoisted (`—` · state: `filed`)
* A declaring block in a procedural deferred assertion's action (`assert #0 (c) else begin logic [7:0] x; … end`) is accepted and not hoisted (`block_local::for_each_nested_stmt` does not enter assertion actions): its writes land on the module's `x` (x_dassert_ctl `inner=000000aa outer=000000aa`; verilator `inner=aa outer=11111111`; IEEE 1800-2017 §16.4 allows each action of a deferred assertion one subroutine call; iverilog rejects `assert #0`, sv2v drops it)
* oracles: verilator + hand-IEEE
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 159): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `static-local-runtime-init` — a frame routine's static local from a run-time value initialises at each call (`—` · state: `filed`)
* A static local of a frame function or task, initialised from a run-time value (an argument, a module variable), runs the initializer at each call, not once before time 0 (IEEE 1800-2017 §6.21): rec_si_ctl `y=20 10 0`, iverilog `0 1 2`; the HELD line `static-frame-init-formal` in `frozen-silent-wrong.md` is the same defect for a time literal, a call, a real parameter and `$time` too
* closed in part (batch 10, Q-TASKARGINST): a static task that is lowered inline sets the initial value once, before any process starts (lt10 `y=0 1 2`, iverilog 13.0 `y=0 1 2`; it was `y=10 11 12`); a module variable as the initial value reads its value at time 0 (si3: the variable is 10 and becomes 50 at #1; vita and verilator 5.054 `y=10 11`, iverilog `0 1`; it was `y=50 51`)
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 165): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `pkg-const-whole-write` — a whole-name write to a package constant in its function is accepted (`—` · state: `filed`)
* A whole-name write to a package constant in its function is accepted
* 2 oracles
* witness (BIND-2 plan F1): c18 `package p; localparam logic [3:0] C = 3; function automatic int g(input int a); C = C + a; return C; endfunction endpackage` `localparam int P = p::g(10);`: PRE `A P=13` rc 0; g7 (the same write, then `C[0] = 1'b0;`) is E3009
* c18: iverilog ```t.sv:3: error: Could not find variable ``C'' in ``p.g''```, verilator `%Error: t.sv:3:42: Storing to parameter variable 'C' in a context that is determined only at runtime`
* the plan's lane L3 (W8 seeds `env`, W12 has no declared target); pinned as PRE prints (`frame_pins.rs` c18), PRE = POST
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 175): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `imported-routine-free-name` — a free name in an imported package routine binds the caller's net (`—` · state: `filed`)
* A free name in an imported package routine binds the caller's net
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 176): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `const-domain-shadow` — the constant domain is not shadow-aware (`—` · state: `filed`)
* The constant domain is not shadow-aware (`const_eval.rs` → `walk_scopes(params)`)
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 181): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `static-frame-init-net` — a static frame local initialised from a module net is not kept across calls (`—` · state: `filed`)
* A static frame local initialised from a module net is not retained across calls
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 182): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `call-block-label-routine` — a call naming a nested block label that is also a routine is silent (`—` · state: `filed`)
* A call naming a nested block label that is also a routine is silent
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 189): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `wildcard-string-candidate` — a wildcard string or real package constant is no import candidate (`—` · state: `filed`)
* A wildcard string or real package constant is no import candidate (`apply_import_consts` writes no `str_param_raw` / `real_param_val`; §3 ⑨), so another wildcard's integral constant of that name binds without the §26.3 ambiguity (Iasn, Iarn `P=3`; c04 `sa P=5`, c05 `ra P=5`; iverilog `Ambiguous use of 'P'. It is exported by both 'pa' and by 'pb'.`, sv2v `identifier "P" ambiguously refers to the definitions in any of pa, pb`)
* record the candidate in `wc_origin`
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 194): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `explicit-import-conflict` — two explicit imports of one type or function name take the second (`—` · state: `filed`)
* Two explicit imports of one type or function name from two packages take the second in silence (D19 `import pa::t; import pb::t;` `d19 b=8`, D20 `d20 f=5`; iverilog `'t' has already been imported into this scope from package 'pa'.`, sv2v `import of pb::t conflicts with prior import of pa::t`; verilator the first, `b=4`, `f=3`)
* §4.5.591 refuses only a name that carries a value (`package.rs` `offers_value`)
* 2 oracles
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 195): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `gen-param-self-ref-refold` — a generate parameter naming an outer one of its name reads its own value (`—` · state: `filed`)
* symptom: SILENT as measured: a generate-scope parameter whose value or range names an outer parameter of its own name is re-folded each phase and reads its own earlier value, at rc 0, where iverilog and verilator refuse
* witness: p02_gen_selfref `localparam X = 1;` and in `g` `localparam X = X + 1; logic [X:0] w;` `$display("A X=%0d bw=%0d", X, $bits(w));`: PRE 66617835 `A X=4 bw=3` rc 0
* witness: p18_selfref_range `localparam logic [7:0] P = 8'd5;` and in `g` `localparam logic [P:0] P = 3;`: PRE `A 3 4` rc 0; j10_t2_window_nets2, in `g` `localparam logic [P:0] P = 8'hFF; localparam int Z = P[5:2] + 1;`: PRE `A 255 256 16 17` rc 0, oracles not run
* oracles: p02 iverilog `t.sv:4: error: Recursive parameter reference found involving X.`, verilator `%Error: t.sv:4:16: Variable's initial value is circular: 'X'`
* oracles: p18 iverilog ``t.sv:4: error: Circular type definition found involving `[P:'sd0]`.``, verilator `%Error: t.sv:4:28: Variable's initial value is circular: 'P'`
* note: the range fold of DECL-ORDER runs between the meta write and the value write (`bind_decl`, §5.2 BIND-1); a built mutant that moves it after the value write (M1) moves j09 to E3009
* note: BIND-1 plan F-a and; p02, p18 and j09 are pinned as PRE prints (`bind_pins.rs`); PRE = POST
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 200): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `const-fn-range-formal-shadow` — a local's range naming a formal or local reads the module parameter (`—` · state: `filed`)
* symptom: SILENT as measured: a constant-function local's range that names a formal (c20b) or another local (c38) reads the module parameter of that name, at rc 0, where the oracles refuse
* witness: c20b `localparam int n = 9; function automatic int f(input int n); logic [n-1:0] t; t = '1; return t; endfunction localparam int P = f(4);`: PRE `A P=511` rc 0; without the module `n` PRE is E3009 (c20a)
* oracles: c20b iverilog ``t.sv:3: error: A reference to a net or variable (`n') is not allowed in a constant expression.`` / `Dimensions must be constant.`, verilator `%Error: t.sv:3:49: Expecting expression to be constant, but variable isn't const: 'n'`
* witness: c38_local_shadow_param_in_range `localparam int N = 5;` and in `f` `int N; logic [N-1:0] t; N = 3; t = '1; return t;`, `localparam int P = f(1);`: PRE = POST `A P=31` rc 0 (main's re-run on the frozen binaries)
* oracles: c38 iverilog and sv2v → iverilog ``A reference to a net or variable (`N') is not allowed in a constant expression.`` / `Dimensions must be constant.`, verilator `%Error: t.sv:3:56: Expecting expression to be constant, but variable isn't const: 'N'`
* cause: the plan's lane L8: a local's range folds at module scope, never in the frame; near §K7 const-domain-shadow
* note: BIND-2 plan F2, amended by batch 4 lens-diff S2 with the function-local variant; c20b is pinned as PRE prints (`frame_pins.rs`); PRE = POST
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 201): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `duplicate-value-name-accepted` — 32 measured same-name pairs holding an enum label or a `typedef` are accepted (`—` · state: `filed`)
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
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 202): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `loop-var-const-shadow` — a loop variable does not shadow a parse-time constant in a range (`—` · state: `filed`)
* symptom: a `for` or `foreach` loop variable named like a module `localparam` leaves the parser's constant table bound, so a typedef range in the loop body that names it folds with the localparam's value, where both oracles refuse a variable in a constant expression
* witness (row 68 + 23 plan pass 2, local run log): `localparam int N = 4;` and `for (int N = 2; N < 3; N++) begin typedef struct packed { logic [N-1:0] a; } s_t; s_t v; $display("A b=%0d", $bits(v)); end`: PRE 4d1d84bb rc 0 `A b=4`
  * oracles: iverilog ``t.sv:5: error: A reference to a net or variable (`N') is not allowed in a constant expression.`` ``t.sv:5: error: Dimensions must be constant.``
  * verilator ``%Error: t.sv:5:38: Expecting expression to be constant, but variable isn't const: 'N'`` ``%Error: t.sv:5:39: left side of bit range isn't a two-state constant (IEEE 1800-2023 6.9.1)``
* witness (b_foreach_dec): `foreach (arr[N])` over `logic [7:0] arr [3];` with a member `logic [N:0] a;`: PRE rc 0 `A b=5`
  * oracles: the same lines, iverilog at t.sv:6, verilator at t.sv:6:38
* note: pre-existing for every decimal table entry, and a new entry inherits it as loud → accepts-illegal
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 203): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `collide-inst-genfor-accept` — an instance `\u[1] ` beside a gen-for `\u ` reads the parent's variable (`—` · state: `filed`)
* symptom: an instance named with the escaped identifier `\u[1] ` beside a generate-for block labelled `\u ` makes the same scope text as the loop's iteration 1, and the child module's bare name `w` binds the parent's `w`; IEEE forbids a variable search past a module boundary, so this is an illegal accept at rc 0
* witness: f16 (the instance first) and f17 (the loop first), `module sub; initial #1 $display("%m w=%0d", w); endmodule` instantiated as `sub \u[1] ();` in a `top` with `int w = 7;` and `for (genvar i = 0; i < 2; i++) begin : \u … end`: PRE = POST (§4.5.656's tip) `top.\u[1] w=7` rc 0 in both orders
* oracles: iverilog 13.0 `t.sv:2: error: Unable to bind wire/reg/memory `w' in `top.u[1]'`; verilator 5.054 `%Error: t.sv:2:45: Can't find definition of variable: 'w'`
* IEEE 1800-2017 §23.9 ("If the item is a variable, it shall stop at a module boundary")
* note (2026-12-11, batch 7's differential lens N6 and NB-1, local run log): the same root as §5.2 Q-SCOPEBIND's B3k park (one scope text for two scopes); the same design without the loop is refused
* status: OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 209): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

### `ca-lhs-runtime-index` — a non-constant continuous-assign target index is accepted (`—` · state: `filed`)
* A non-constant CA LHS index is accepted (`delayed_cont_assign_heap_read.rs`)
* verilator
* OPEN
* moved from frozen-silent-wrong.md §2 (batch 10's round-2 docs, triage map row 223): an illegal program is accepted here, not a wrong value of a legal one; main and g1a both run it at rc 0 (the first program of the row run again on both)

## K8 — Hygiene, hardening & performance (14)

### `Q-PKCAP` — the packed dimension product has no net-width cap (memory blow-up) (`—`)
* slot: a crash: D10 machine hazard
* slot: `packed.rs`: file-overlap check at start, Q-IDXVALUE and Q-MDCONSTOFF edit it
* T′ — `packed_extents` (`elaborate/src/packed.rs:181–192`) multiplies a packed declaration's dimensions with no net-width cap where the other geometry sinks cap at 2^20: `logic [1:0][33'h1_0000_0005:0] d;` (no x) grows past 1 GB of resident memory, and `logic [1:0][((X << 32) + 5):0] d` (X = `16'd1 % ('1 + 1'b1)`) was OOM-killed at a generate-block and an instance binder and prints `V n=-1` at a module after 25 s and 5 GB, PRE and §4.5.632 alike
* fix: the packed product takes the same cap (and message) as the unpacked and net-width sinks before any allocation
* exit: the three PK cells refused in milliseconds, the 3,059 cells, the corpus
* pre-existing

### `P-ARGV` — a command-line argument that is not UTF-8 panics before the design runs (`② S`)
* symptom: a command-line argument that is not UTF-8 panics before any design runs: `cli/src/pipeline.rs:26` `std::env::args` exits 101 on `+S=\xC8A` (PRE 9d60771d) where iverilog 13.0 and verilator 5.052 read the plusarg and print `c8 41`
* cause: the plusarg store is `String` (the `$test$plusargs` / `$value$plusargs` queries compare bytes since Q-STRBYTES (§4.5.629): `sim-engine/src/eval/sysfunc.rs:555`, `sim-engine/src/exec/plusargs.rs:67` / `:76`)
* a `$value$plusargs` numeric conversion reads a lossy view of the argv bytes after the prefix (Q-STRBYTES boundary B19, `sim-engine/src/exec/plusargs.rs:80`): with argv `+S=\xC3\xA9`, `$value$plusargs("S=\303%d", v)` hits on the byte prefix and writes x as iverilog 13.0 and sv2v do (verilator 5.052 writes 0), and W4028 quotes the view, `invalid decimal value "\xEF\xBF\xBD" in a matched plusarg`, where iverilog quotes the byte (`"\xA9"`) (Q-STRBYTES r1 review cell s04 P1, pinned `l_s04_plus_moves`)
* fix: argv through `args_os`, a `+plusarg` kept as bytes (unix `OsStrExt`), any other non-UTF-8 argument a CLI error (exit 3), staged `vrun` the same, the numeric conversion and W4028's quote read the bytes
* note: Q-STRBYTES's byte engine (§4.5.629) is in place

### `Q-SRCBYTES` — a source file that is not UTF-8 is refused (`②`)
* a source file that is not UTF-8 is refused: `error[VITA-E8005]: cannot read 't.sv': stream did not contain valid UTF-8` (PRE 9d60771d; `std::fs::read_to_string`, `cli/src/frontend.rs:1038` and the other source readers) where iverilog 13.0 and verilator 5.052 take a Latin-1 byte in a string literal and print it (`"\xC8A"` → `c8 41`, len 2; sv2v decodes the byte to U+FFFD itself, len 4, so it is no oracle for raw source bytes)
* fix: decide where source bytes become text (string literals and comments byte-exact, identifiers ASCII), census every source reader and the lexer's `&str`

### `Q-FLISTUTF8` — a `-f` file list re-encodes a UTF-8 path as Latin-1 (`②`)
* symptom: a `-f` file list re-encodes a UTF-8 path as Latin-1: `cli/src/filelist.rs:128` `out.push(b[i] as char)` (`expand_env`, which every token passes through) turns `dé.sv` (`64 c3 a9`) into `d\xc3\x83\xc2\xa9.sv`, so `vita -f files.f` exits 3 with `error[VITA-E8005]: cannot read '…/d\xc3\x83\xc2\xa9.sv': No such file or directory (os error 2)` (PRE 9d60771d and Q-STRBYTES §4.5.629 alike) while the same file on the command line runs (`FL ok`, exit 0)
* fix: copy the token's text between `$` introducers as `&str` slices (the token is already UTF-8)
* fix: census the other filelist readers

### `10` — split production files over the 1,000-line policy not on its exception list (`—`)
* scope: split production files over the 1,000-line policy not on its exception list (largest: `native/kernel.rs`, `elaborate/params.rs`, `elaborate/packed.rs`)
* fix: list them with `wc -l` at HEAD
* note: precedent: a lane in a sibling module (`pkg_body_scope.rs`, `inline_bind.rs`)
* note: never inside a correctness bundle

### `Q-ALWBUDGET` — an engine budget: a pass that never suspends ends in a fatal, not OOM or a hang (`—`)
* slot: past the last numbered slot
* slot: recommended high: it holds Q-ALWINTRA and, through it, Q-DLYCAT
* slot: starts only on a track whose next C row cannot start
* slot: `native/`, `backend.rs`: flip run
* scope: an engine budget: a process pass with no suspension, past a budget, ends in a fatal instead of OOM or a hang
* no oracle needed (a guard).
* Witnesses, cells local run log, POST = the parked Q-ALWINTRA build (md5 380c2113, not on main), PRE 719e37d2 (md5 75486222): vif_min (c2) `interface bus; logic v = 0; endinterface`, `module top; bus i0; virtual bus vif; reg g = 0; integer n = 0; always begin vif = #1 i0; g <= ~g; n = n + 1; end initial #20 begin $display("END %0d n=%0d", $time, n); $finish; end endmodule`: POST no diagnostic, native vm interp killed at 2 GB in 0.88 / 1.25 / 2.60 s, staged 1.22 s, no fatal
* oracles: verilator 5.052 `END 20 n=19`, iverilog 13.0 `t.sv:3: syntax error` `t.sv:3: error: Invalid module item.`, sv2v `` t.sv:3:13: Parse error: missing expected `endmodule` ``
* note: the route is POST's alone, PRE W3056 `END 20 n=1`
* PRE twin vif_stmt_twin (`always begin #0; vif = #1 i0; g <= ~g; n = n + 1; end`) `fatal[VITA-F4016] F-RUN-NO-CONVERGE: did not converge: delta limit (1000000) exceeded at time 0 (zero-delay loop / combinational oscillation) [at time 0]` rc 1, 51 MB, 0.13 s: its `#0` meets the delta limit, and the pass with no suspension is reached on PRE by `always begin #1 x = ~x; n = n + 1; if (n > 2) forever w <= ~w; end` with a 1 Mbit `w`, killed at 2 GB in 0.66 s, no fatal.
* h64 (b4), 65 functions `function automatic integer e0(integer v); e0 = e1(v) + e1(v+1); endfunction` … `function automatic integer e64(integer v); e64 = v; endfunction`, no loop, `always begin x = #1 ~x; n = n + 1; if (n > 2) y = e0(n); end`, `initial #100 begin $display("END %0d y=%0d q=%0d", n, y, q); $finish; end`: PRE W3056 `END 1 y=0 q=0`, POST no W3056, native vm interp killed at 20 s, staged 6 s, 8 MB flat, no fatal, time stays at 3
* the ladder ef16 0.07 s, ef20 0.64 s, ef24 13 s, value right.
* PRE twin h64_twin (`always #1 begin x = ~x; …`) on PRE native vm interp killed at 20 s, 8 MB flat, no fatal
* oracles: iverilog and sv2v → iverilog killed at 8 s, flat 5 MB, no output
* oracles: verilator compile killed (`%Error: Verilator threw signal 9. Suggest trying --debug --gdbbt`) on h64 and on the twin: no oracle has a value.
* witness: tk_lcl64 (b4) reaches it through tasks, no function: `task automatic e0; begin e1; e1; end endtask` … `task automatic e64; integer i; i = 1; endtask`, `always begin x = #1 ~x; n = n + 1; if (n > 2) e0; end`: PRE W3056 `END 1 y=0 q=0`, POST native killed at 20 s, 7 MB, no fatal

### `B8-COMMENTS` — false and stale comment lines batch 7 left, batch 8's first comment unit (`—` · state: `done in batch 8, unit 1`)
* slot: batch 8's first unit, comments and docs only, named at batch 7's landing (main's rulings R7-2 and R7-6, 2026-12-11): not fixed on batch 7's tip, because a `crates/` change would have moved the tip under the running boundary verify; each line below is re-read at §4.5.656's tip (`590ddadc`), and the unit re-reads it at its own base
* F-1 (soundness lens): `crates/elaborate/src/lexscope/body.rs:5-9` says the record "is read by the debug-only certifies of `block_local/certify.rs` and by nothing else" and "holds no name index"; at the tip it holds `index: NameIndex<'a>` (`body.rs:48`) and the B1a dual closures read it (e.g. `block_local/gate.rs:531`)
* F-4 (soundness lens): `crates/elaborate/src/lexscope/key.rs:1-3` says every `Elaborator` field keyed by a declaration's dotted key is a `Keyed` map or a `KeyedSet`; `lib.rs:1093` `defparams: ScopeKeyed<Vec<DefparamOverride>>` is keyed `format!("{}.{}", s.cur_prefix, name)` (`lexscope/mod.rs:1435-1441`); no production reader
* F-5 (soundness lens): five comments name a field or fn batch 7 moved or deleted: `net_util.rs:473` and `ports.rs:361` (`self.cur_prefix`), `frames_blocal.rs:6`, `param_query.rs:587` and `block_local/mod.rs:192` (`self.fq(..)`), all under `crates/elaborate/src/`
* F-6 (soundness lens): `CONTRIBUTING.md:256-261` says `structure_ratchet.rs` counts "the `String`-keyed map and set fields of `Elaborator`"; the ratchet does not count a `ScopeKeyed` (a private `BTreeMap<String, V>`), and its baseline fell 85 → 83 → 81 by wrapping four maps, not by removing them
* F-7 (soundness lens): `crates/elaborate/tests/scope_home.rs` head notes state LS1-era counts in the present tense: `:1-9` "fourteen syntax censuses" (53 tests at the tip), `:61` HM "(386 = …)" (278), `:68` HH "(59)" (39), `:75` H5 "(215)" (194), `:84` H3's "25" (29 sites), `:135` "(HCALL: 0 and 9)" (4 entries, 11 sites), `:156` "at main 87e48d99"
* agy2 finding 1: `crates/elaborate/src/lexscope/tests.rs:689-690`, `fb_walk_steps_to_the_parent`'s doc says "The walk's step"; since §4.5.656 it is the record's step (`walk_next`), which the outward walk does not read
* agy2 finding 2: `crates/elaborate/src/lexscope/mod.rs:177-179`, `struct Node`'s doc says the segment spells a `.` "the walk may not pass ([`Scopes::dot_blocks`])"; the outward walk no longer reads `dot_blocks`
* agy2 finding 3: `crates/elaborate/src/lexscope/mod.rs:1047-1048` (and `ScopeKind::walk_continues` at `:80-82`) say what "the outward walk" passes; the outward walk no longer reads `walk_continues`, only the record's step does
* agy2 finding 4: `crates/elaborate/tests/scope_home.tables:2007,2010`, the `W12_SCOPEQ` header notes "(B3k replaces the entry with the record's answer)" and "B3k builds the record and switches the walk only" carry no note of §4.5.656's walk-off
* not in the unit: F-8 (the `SegKind::GenIdx` doc) was fixed by §4.5.656's tip itself (`lexscope/mod.rs:107-110` names an instance array's element); F-9 is a B1b prerequisite, not a comment (§5.2 Q-SCOPEBIND)
* oracle: none (comments; the unit is bytes-equal)
* landed (2026-12-13): batch 8's unit 1 (`050ebe17`) and unit 1b (`783c6b4f`), on `main` with §4.5.657, comments and docs only; the comment lines batch 8 left are `B9-COMMENTS` below

### `B9-COMMENTS` — comment lines batch 8 left false or stale, batch 9's comment unit (`—` · state: `done in batch 9, unit 1`)
* slot: batch 9's comment unit, named at batch 8's landing: §4.5.657's landing commit is docs only, so a `crates/` comment waits; each line is read at §4.5.657's tip (`be0d34cb`) and the unit re-reads it at its own base
* F-1 (batch 8's soundness lens): `crates/sim-ir/src/pretag.rs:34-35`, `Q099`'s doc "the realness of the arm being taken (the arm closure's argument, `*then_e` or `*else_e`)" (F-S1's correction) is not exact at an x / z condition, where both arms are evaluated and merged (`sim-engine/src/eval/eval_core.rs:708-713`)
* F-9 (soundness lens, from agy's F1 and F2): `crates/elaborate/src/lexscope/body.rs:9-12` lists `declares_stmts_k01` among the answers that "read the name index the record holds (`index: NameIndex`...)"; `body.rs:1773-1780` reads `BodyDecls::of(st).names`, never `index`; `crates/elaborate/tests/scope_home.rs:6-7` says the header "does not restate" the pinned counts, and the same header restates them at `:44-45` ("Pinned: 51 sites outside the family, 1 `walk_rtn_scopes`, 10 `hier_resolve`, 1 `decl_probe_key`")
* F-8 (soundness lens), the one line cite under `crates/`: `crates/elaborate/tests/scope_surface.fixtures:751` `# CARD: the text as bits (S-VECBOOL, elaborate/src/packed.rs:2310)` names `packed_split`, at `packed.rs:2156` since S1A; F-8's six cites under `docs/` are corrected by §4.5.657's docs commit
* not in the unit: F-2 (the S1A spec's sentence naming three AST-domain answerers where at least 40 exist) is in the row's local spec, not in the repository; `docs/roadmap/active/Q-SHAPE.md`'s scope line states the domain
* landed separately (becd4e64, 2026-12-14): elaborate's 35 links repointed; `sim-ir` 12 and `sim-engine` 16 remain unresolved
* oracle: none (comments; the unit is bytes-equal)
* landed (2026-12-18): batch 9's unit 1 (`f020ea66`), on `main` with §4.5.658, comments and docs only: F-1, F-9, the fixture cite (then `packed.rs:2156`, moved again by S2A / S3A), and the rustdoc links of `sim-ir` (12) and `sim-engine` (16), now 0; the comment lines batch 9 left are `B10-COMMENTS` below

### `Q-IDENT32` — `Ident` back to 32 bytes with its occurrence id (`—` · state: `filed`)
* kind: structural cost row (owner, 2026-12-15): Q-NAMERES S1's `UseId` took `hdl_ast::Ident` from 32 to 40 bytes; S1's residual cost after its cost fix (layout + numbering walk + bind; `w__cost_parse` +1.08..1.19 %, `w__e_reentry` +1.54 %, `w__e_deferhier` / `w__k_assigncall` +1.0..1.4 %, the rest +0.08..0.23 %) is accepted by name, and this row takes it back
* shape: an interned or boxed name, or the id packed beside the span; 120 production construction sites; a cheaper package filing record (Q-NAMERES S2's `pkg_get`, accepted by name at `w__y_pkg_unwind` +1.5 %) goes with it
* exit: the named cells back inside ±1 % of batch 8's binary, every output equal

### `F-WALKKEY` — the scope walk builds a `String` key per lookup (`—` · state: `filed`)
* symptom: `lexscope/walk.rs` builds a key per scope-walk lookup (`write!(key.0, "{prefix}.{name}")` via `bare_ident_route` from `ast_handle_kind`); `core::fmt::write` dominates `w__y_deep_ident`'s profile, and the cell is placement-sensitive (+8 % cycles at flat instructions from a 16-32 byte shift of `Bindings` at Q-NAMERES S3's commit alone, accepted by name as a placement effect, owner 2026-12-16)
* homes (owner, 2026-12-16): (a) the fmt-free key build as Q-NAMERES S4's first commit if S4's spike shows it flattens `w__y_deep_ident`'s pad sweep, else S5's first commit, measured alone; (b) the id-keyed walk with Q-NETBIND's U5 (K4)
* structure review 3's row W1: a behaviour mutant on `walk_out_from` killed first (today only shape pins kill `walk.rs` mutants), then the edit; done when deep_ident's instructions and cycles fall with every output equal
* landed in part (batch 10, `daeb5132`, Q-NAMERES S5's first commit, §4.5.659): (a), the key without `fmt`; (b), the walk keyed by ids, stays with Q-NETBIND's U5

### `Q-PORTUNDECLPANIC` — a non-ANSI port missing its declaration panics at initialization (`② S` · state: `filed`)
* symptom: `module m(a, b); input [3:0] a; output [3:0] c; assign c = a + 2; endmodule` instantiated `m u(x, y);` exits 101: `thread 'vita-main' panicked at crates/sim-engine/src/state/init_diag.rs:1019:30: index out of bounds: the len is 4 but the index is 4294967295` (one-shot and `vrun`)
* oracles: iverilog 13.0 `t.sv:1: error: Port b (2) of module m is not declared within module.`; verilator 5.054 `%Error: t.sv:1:13: Input/output/inout declaration not found for port: 'b'`
* fix: refuse the undeclared port by name at elaboration (IEEE 1800-2017 §23.2.2.1 non-ANSI port declarations)
* witness: b53_nonansi_undeclared_port PRE = POST rc 101 (batch 8's `c6115da5` vs §4.5.658's `132563c1`, re-run at batch 9's landing)
* source: batch 9's differential review, round 1 (F1)

### `B10-COMMENTS` — comment lines batch 9 left false or stale, batch 10's comment unit (`—` · state: `done in batch 10, unit 1`)
* slot: batch 10's comment unit, named at batch 9's landing: §4.5.658's landing commit is docs only, so a `crates/` comment waits; each line is read at §4.5.658's tip (`3fda037d`) and the unit re-reads it at its own base
* F1 (batch 9's soundness review, round 1): `crates/elaborate/tests/scope_surface.fixtures:751` `# CARD: the text as bits (S-VECBOOL, elaborate/src/packed.rs:2156)` names `packed_split`, at `packed.rs:2146` since Q-SHAPE S2A / S3A (the line sits before section NS23's first `@@`, so no reader consumes it)
* F5 (round 1, the same root as the U2 census note): `crates/elaborate/src/lexscope/bind.rs:34-36` says names compare as the raw `Ident.name` text with no escaped-name normalization, `\m ` and `m` staying two names; since U2 the lexer hands `\m ` over as `m` (`hdl-lexer/src/lib.rs` `lex`); `crates/elaborate/src/lib.rs:1527-1529` says an escaped identifier keeps its leading backslash in the AST name: false in general since U2, its conclusion still holds (`$pkg$p` is no simple identifier, IEEE 1800-2017 5.6, so `\$pkg$p` keeps its `\`)
* F6 (round 1; Q-SHAPE's docs slice): 45 lines in `crates/**/*.rs` outside `value_shape.rs` and the pretag ratchet still name `ir_bits_of`, deleted by S3A; `crates/elaborate/ARCHITECTURE.md` is corrected by §4.5.658's docs commit
* round 2 (the fix's soundness review, D1-D4): `crates/hdl-parser/src/lib.rs:1415-1417`, `at_ident_kw`'s doc "(5.6.1: `\name ` too)" for a contextual keyword it reads by `cur_name` (its own example `throughout` is a reserved word); `crates/hdl-parser/src/assertions.rs:186-187` "quotes the skew the way the user wrote it" where `:188` quotes `cur_name()` (`#\d ` is quoted `#d`, pinned so by `tests/escaped_text.rs`); `crates/hdl-parser/src/lib.rs:1363` "Only [`Self::name_at`] drops the `\`": seven direct `&src[span]` readers drop it too (the accessor family only); `crates/elaborate/src/lexscope/bind.rs:103` and `:8-9` say `pkg_get` reads "at the record's spelling of the pair": since F-COST1 (d61d9d36) it reads the table at the caller's `pkg` / `name` (`:110-113` state the byte equality that keeps the answer)
* round 2 (P1, F10): `crates/elaborate/src/hoist/sformatf.rs:23-25` says a `$sformatf` nested in another one's arguments "is rendered first": it is refused (§3 `nested-sformatf-refused`); `crates/elaborate/tests/sysfn_home.rs:435` cites `sformatf.rs:119-140 expr_is_inert`, at `:68` now
* round 3 (S2-F2): `crates/hdl-parser/src/assertions.rs:159-160` "captured RAW so exactly one predicate (elaborate's) decides": for a non-adjacent `1` `step` the parser hands elaborate the synthesized `"#1step"`; `:169-171` names white space only, where any gap is read as `#1step` (Q-CLKSKEW)
* round 3 (differential review F2): `crates/hdl-parser/src/blocks_timing.rs:23` says `1step` "is anyway lexed elsewhere": no reader outside the clocking skew knows it (Q-ONESTEP)
* F-HDLAST-DOC (Q-NETBIND U2's build, 2026-12-16): `crates/hdl-ast/src/walk.rs:7`, the public module's doc links the private fn `children`; `cargo doc -p hdl-ast` under `-D warnings` fails there (not re-run here; becd4e64 did not touch the file)
* not a comment, owed beside the unit: `vita-artifact`'s stale-artifact hint names `velab` for a `.vu` or a worklib (Q-NETBIND U2's premise N7): a message, so an output change of its own
* oracle: none (comments; the unit is bytes-equal)
* landed (2026-12-25): batch 10's unit 1 (`9217c037`), on `main` with §4.5.659, comments and doc lines only: F1, F5, F6 (45 of 45 lines), round 2 but for `pkg_get`'s doc (Q-NAMERES S4 rewrote that function), round 3 and F-HDLAST-DOC; `vita-artifact`'s hint is a message and stays owed; the comment lines batch 10 left are `B11-COMMENTS` below

### `B11-COMMENTS` — comment lines batch 10 left false or stale, batch 11's comment unit (`—` · state: `done in batch 11`)
* slot: batch 11's comment unit, named at batch 10's landing: §4.5.659's landing commit is docs only, so a `crates/` comment waits; each line was read at `17f73220`, and the unit reads it again at its own base
* `crates/sim-engine/src/exec/frame_call.rs:44-90`: the doc of a walk that was deleted; it says the callee is read through `Terminator::Call.target`
* `crates/elaborate/src/lexscope/names.rs:1-38` says nothing of the coordinate space: positions are compared inside one compilation unit only, which is false for a library compose (Q-NAMERES, its third open question); `crates/elaborate/src/name_dual.rs:140` and `:454` are read again with it
* `crates/elaborate/src/time_unit.rs:1-2` names the scopes that count time and leaves out a file-scope `bind` and a class of the compilation unit
* `crates/elaborate/tests/scope_home.rs:8113-8117`: `lexscope` has no code that differs by build profile but `debug_assert*!`; since Q-NAMERES S4 `Bindings.pkgs` is filled only when `driver.rs` passes `cfg!(debug_assertions)`
* `crates/elaborate/src/bound/read.rs:8-10`, `:78-80`, `:96`, `:104` and `bound/mod.rs:86-91`: names and counts of the walk's entries, older than Q-NAMERES S5
* line cites that point elsewhere: `block_local_class.rs:83`, `:482`, `:502` and `frames_reserve.rs:112` (to `block_local/hoist.rs:606`); `lexscope/elab.rs:478-514` (eleven cites), all under `crates/elaborate/src/`; `crates/cli/tests/frame_dual.rs:76` (to `sva_clocking.rs:791`, now `:795`)
* oracle: none (comments; the unit is bytes-equal)
* landed (2026-12-28, on `batch11`): every place but `scope_home.rs`, whose text is true today; the lines found on the way are `B12-COMMENTS` below

### `B12-COMMENTS` — comment lines found false while `B11-COMMENTS` was written (`—` · state: `batch 12`)
* slot: batch 12's comment unit; each line was read at `1ff22fb6`, and the unit reads it again at its own base
* `crates/elaborate/src/name_dual.rs:140`: the doc link `NameOut::dual` has no target; the field is `judged`
* `crates/sim-engine/src/native/frames.rs:53-55`, `:184`, `:193`, `:212`, `:222`, `:402`, `:856` name `frame_suspends`, which is in no source file
* `crates/sim-engine/src/native/body.rs:266` shows `body_is_walkable` with three arguments, it has four; `:299-302` says no fork child gets there, where `driven_body_is_runnable` follows `Terminator::Fork`
* `crates/elaborate/src/sva_clocking.rs:599-600`: an unnamed clocking block has no `cb.sig` alias; `lower_clocking_blocks` makes one under `__anon_clk_<n>`
* `crates/elaborate/src/time_unit.rs:22-24`, `:40` name a package, an interface or a class; `scopes_use_time_literals` reads every top item that is no module, a `bind` too
* `crates/elaborate/src/bound/read.rs:24`, `:30`, `:52` name `bare_ident_route`; the calls are in `bare_ident_route_pre`
* `crates/elaborate/src/lexscope/elab.rs:482`: "`gather_local_decl_names` above" is in `block_local/mod.rs`
* `crates/elaborate/src/lexscope/names.rs:1-2`: a unit test asks for the binder too (`tests/nameres_names.rs`)
* oracle: none (comments; the unit is bytes-equal)

## K9 — Loud forms with no real-design witness (5)

### `34` — `$bits` of an ANSI port in a `localparam` is refused (`② S`)
* R10 — `$bits(<ANSI port>)` in a `localparam` is E3009 (`parameter IW value is not a constant: undefined name tl_i`; a select or member of the port answers since §4.5.605)
* all three `A o=12`
* `elaborate/src/net_util.rs:762` `prescan_net_bits` records body declarations only
* fix: the prescan records the ANSI header's ports, read through the same `bits_of_view` resolver
* every OpenTitan page

### `Q-MEMBIDXWR` — an indexed part-select or variable-index bit write of a struct member is refused (`②`)
* slot: after Q-MEMBSRC
* symptom: an indexed part-select of a packed-struct member as a statement target is E2002 at parse, a literal base too: `typedef struct packed {logic [3:0] a; logic [3:0] b;} s_t; s_t v; v = 8'hA5; v.a[2 -: 2] = 2'b10; v.b[1 -: 2] = 2'b10;` prints "expected a constant `[a:b]` range or bit-select on a packed-struct member WRITE (an indexed `[i+:w]`/`[i-:w]` is unsupported — iverilog refuses it too)" (`hdl-parser/src/struct_sel.rs:953`, the indexed write arm), also `v.a[1 +: 2] = 2'b10;`
* oracles: sv2v → iverilog and verilator `A pwi v=c6` (the `+:` cell: sv2v `c5`), iverilog `sorry: Assignments to part selects of a struct member are not yet supported.`
* pins: the same select as a read (`v.a[2 -: 2]`, `01` = sv2v) and the plain twin (`v[H -: 2] = 2'b10; v[1 -: 2] = 2'b10;` on `logic [7:0] v`, H = 6: `c6` = iverilog = sv2v) run
* witness: a named base (`v.a[H -: 2]`) is refused the same way
* symptom: a variable-index member BIT write is refused by its own arm: `typedef struct packed { logic [15:8] a; logic [3:0] b; } h_t; int i; h_t h; h = 12'h583; i = 10; h.a[i] = 1'b1;` is E2002 "expected a constant packed-struct member bit-select WRITE index, found '='" (`hdl-parser/src/struct_sel.rs:938`), where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12351) addresses a bit with an expression and sv2v → iverilog prints `A vbw h=5c3` (iverilog asserts, `elab_lval.cc:1406`)
* evidence: PRE 9d60771d, every backend
* fix: a constant base writes the member's bits as the literal `[a:b]` arm does, a variable base is a run-time offset into the container
* status: loud

### `Q-MEMBOOBWR` — a struct member range write with a bit outside the member is refused (`②`)
* slot: after Q-MEMBSRC
* symptom: a literal packed-struct member range write with a bit outside the member is E2002 at parse, `expected a constant in-bounds packed-struct member range WRITE in the member's declared direction` (`hdl-parser/src/struct_sel.rs:895`), where IEEE 1800-2017 §11.5.1 (ieee1800-2017.txt:12386–12387) writes the in-range bits: `typedef struct packed { logic [7:0] a; logic [3:0] s; } h_t; h = '0; h.a[9:6] = 4'hF;` iverilog = sv2v → iverilog = verilator `A h=c00`
* oracles: with a member above `a` (`{logic [3:0] t; logic [7:0] a; logic [3:0] s}`), `h.a[8:5] = 4'hf` IEEE `0e00`, iverilog = sv2v → iverilog `1e00` (bit 8 written into `t`)
* pins: the plain twin `logic [7:0] v; v[9:6] = 4'hF;` writes the in-range bits (`c0`, all three), so only the member path refuses
* symptom: a reversed literal member range write is refused the same way inside a dead arm: `typedef struct packed { logic [7:0] a; logic [3:0] s; } h_t; localparam int P = 6; h = 12'h2d5; if (P == 0) h.a[0:5] = 6'h3f;` is E2002 with the same text, where iverilog = sv2v → iverilog run `A dr h=2d5` and vita runs the plain twin `if (P == 0) h[4:9] = 6'h3f;` (`logic [11:0] h`) as `A dr h=2d5`
* evidence: PRE 9d60771d, every backend
* note: the named spelling `h.a[H:6]` is row 24's E2002
* status: loud
* source: row 24 park carry plan.q2_dead_rev_lit

### `Q-MEMBSYSFNBOUND` — `$high`, `$size` and the other array queries of a struct member are refused (`②`)
* symptom: an array query function of a packed-struct member is E3009 `unsupported system function in expression` (`elaborate/src/expr_main.rs:1361`): `typedef struct packed { logic [15:8] a; logic [3:0] b; } h_t; h_t h; … $display("%0d", $high(h.a));`, also `$low`, `$left`, `$right`, `$size` and `$increment` of `h.a`, where IEEE 1800-2017 §20.7 (ieee1800-2017.txt:27464–27475) and iverilog 13.0 give `15`, `8`, `15`, `8`, `8`, `1` (sv2v → iverilog `11 4 11 4 8 1`: the member's position in the flattened struct)
* witness: as a select base (`h.a[$high(h.a) -: 4]`, IEEE `1011` = vita's literal `h.a[15 -: 4]`; sv2v `0101`, iverilog asserts `elab_expr.cc:2372`) and in a constant (`localparam int H = $high(h.a);` E3009 "parameter `H` value is not a constant: undefined name `h` is not a constant", iverilog `15`)
* pins: `$bits(h.a)` runs (`8`), the plain twin `$high(a)` on `logic [15:8] a` runs (`15`), as does `$high(h)` (`11`)
* evidence: PRE 9d60771d, every backend
* note: the bound spelling `h.a[$high(h.a):$high(h.a)-3]` is row 24's E2002 (iverilog `A hb y=1010`, sv2v `0101`)
* symptom: a select as the argument takes the same arm (Q-SIZESEL, Q-PKRDLSB plan R-7; local run log d_size_dec, size_ctl; PRE 719e37d2): `logic [3:0][5:2] q [4]; int i = 1; $size(q[i + 1][1][4:3])` E3009 `unsupported system function in expression`, sv2v = verilator `R 0 2`, iverilog exits 139
* witness: `$size(q[1][1])` and `$size(v[4:3])` (`logic [7:0] v`) the same, verilator `R 0 4 2`, iverilog exits 139
* status: loud

### `Q-PKGPARPAT` — a package parameter with a keyed struct pattern value is not folded (`②`)
* slot: page row
* slot: TW1 at row 41's landing, §4.5.634: as C rows the four page rows would put OT-12 at 19 against 16 at the last check, +3 where TW1 stops at +2, so the C slot is a fresh opus-plan's
* slot: `any` until then
* symptom: `keymgr_dpe_pkg.sv:234 / 239` `parameter hw_key_req_t D = '{valid: 1'b0, key: {Shares{KeyWidth'(32'hDEADBEEF)}}}` is E3009 `package parameter.. value is not a foldable constant`
* scope: hmac's file list only
