# `Q-RTNTEXT` — one answer for the scope a package routine's text binds in

- **Goal:** G-PATTGEN · **Rank:** — F · **State:** OPEN

## Purpose

* one answer for the scope a package routine's text binds in

## Needs & Readers

- **Needs:** None
- **Readers:** 46

## Witnesses & Oracles

* witness (FACTS probes, one run each, batch 3's POST 66617835, each its recorded PRE text): n28, a plain package-function local `logic [W-1:0]` at a runtime call: rc 1 ``undefined name `W` is not allowed in a constant range bound [in top.$func$mp::lw]``; iverilog = sv2v = verilator `A lw=15`
* witness: n01 (an enum-typedef formal) the same E3009 `[in top.$func$mp::inv]`, all three `A o=0|A o=1`; h08 (an imported constant `QW` in a package-function range), all three `A f=4`; h16 (own and imported names), all three `A f=6`
* witness: ds_body, a package-function local whose caller has a same-named `Q = 0`, so PRE's half answers: rc 0 `A v=1`, iverilog and verilator `A v=10`; the row 46 page form reaches entropy_src (2 E3009, `prim_mubi_pkg.sv:114:12`, `:88:12`, §2 inline-fn-callsite-bind)
* witness (batch 4 pins, ruling M1 local run log; oracle text local run log<cell>/; variations local run log, var3/ RESULTS.txt, PRE = POST on every line): q_s2, p's `localparam S = "AB";` and `function automatic logic [((S == "AB") ? 7: 3):0] fs(input int a);`, top's `localparam int S = 1;`: PRE = POST rc 0 `A 1`
* witness: q_s3, p's `localparam S = "AB";` and the return range `[S[7:0]-60:0]`, top's `localparam int S = 70;`: PRE = POST rc 0 `A 11`; iverilog vvp `A 7`; verilator run `A 7`, lint `%Warning-WIDTHTRUNC: t.sv:3:59: Operator ASSIGN expects 7 bits on the Assign RHS, but Assign RHS's VARREF 'a' generates 32 bits.`
* witness: q_l, p's `localparam logic [7:4] L = 4'ha;` and the return range `[L[7:6]+1:0]`, top's `localparam logic [3:0] L = 4'h3;`, `$bits(p::fl(1)), p::fl(255)`: PRE = POST rc 0 `A 1 1`; iverilog vvp `A 4 15`; verilator run `A 4 15`, lint `%Warning-WIDTHTRUNC: t.sv:3:58: Operator ASSIGN expects 4 bits on the Assign RHS, but Assign RHS's VARREF 'a' generates 32 bits.`
* witness: q_r2, p's `localparam real R = 3.0;` and the return range `[((R > 2.0) ? 7: 3):0]`, top's `localparam int R = 1;`: PRE = POST rc 0 `A 1`; iverilog vvp `A 8`; verilator run `A 8`, lint `%Warning-WIDTHTRUNC: t.sv:3:69: Operator ASSIGN expects 8 bits on the Assign RHS, but Assign RHS's VARREF 'a' generates 32 bits.`
* witness: n15 (`bind_pins.rs` n15_pkg_dup_label_label: p declares the enum label `X` twice, `X = 'h1b5` on an `int` base and `X = 8'h35` on `[11:4]`, and `f` with the return range `[X[8:5]:0]`; top's `localparam logic [31:0] X = 32'h0135`): PRE = POST rc 0 `A 10 53`
* witness: n16 (`bind_pins.rs` n16_pkg_dup_param_label: p declares `localparam logic [19:5] X = 15'h0136`, then the label `X = 8'h35` on `[11:4]`, and `f` with the return range `[X[8:5]:0]`; top's `localparam logic [31:0] X = 32'h0135`): PRE = POST rc 0 `A 10 53`
* witness: n15_only2 (legal text: p holds only the `[11:4]` label `X = 8'h35` and `f`'s return range `[X[8:5]:0]`; top's `localparam logic [31:0] X = 32'h0135`; local run log): PRE = POST rc 0 `A 10 53`; top's `X = 32'h0035` gives `A 2 53` (n15_only2_top35)

## Re-entry & Technical Notes

* scope: the F25 caller-scope class on routine text: a package routine's own local, formal and return range names, its body's reads of an imported constant, its select bounds and `$unit` routines are folded at the caller's prefix
* q_s2: iverilog vvp `A 8`; verilator run `A 8`, lint `%Warning-WIDTHTRUNC: t.sv:3:71: Operator ASSIGN expects 8 bits on the Assign RHS, but Assign RHS's VARREF 'a' generates 32 bits.`
* q_s2 variations: top's `S` changed to 2 or 16706 leaves `A 1` (q_s2_top2, q_s2_top16706); p's `S` changed to "CD" leaves `A 1` (q_s2_pCD); the condition changed to `(S == 1)` moves it to `A 8` (q_s2_cond1) and to `(S == 16706)` to `A 4` (q_s2_cond1pB); top's `localparam S = "AB"` moves it to `A 8` (q_s2_topAB)
* q_s3 variations: top's `S` changed from 70 to 80 moves it to `A 21` (q_s3_top80); p's `S` changed to "AF" leaves `A 11` (q_s3_pAF)
* q_l variations: top's `L` declared `logic [7:4]` moves it to `A 4 15` with top's value 4'hc or 4'h3 (q_l_top74c, q_l_top743), and `logic [8:1] L = 8'hff` gives `A 4 15` (q_l_top81); with top's `logic [7:4] L = 4'hc`, p's value changed to 4'h6 moves it to `A 3 7` (q_l_top74c_p6); with top's `logic [3:0]`, top's value 4'hc (q_l_top30c) and p's value 4'h6 (q_l_p6) leave `A 1 1`
* q_r2 variations: top's `R` changed to 5 leaves `A 1` (q_r2_top5); p's `R` changed to 1.0 leaves `A 1` (q_r2_p1); top's `R` declared `real R = 5.0` gives rc 1 ``t.sv:3:29: error[VITA-E3009] E-ELAB-UNSUPPORTED: a real parameter is not an integral constant and cannot be used in a width / range bound`` … (q_r2_topr5); the condition changed to `(R == 1)` moves it to `A 8` (q_r2_cond1)
* q_r2: same shape as ds_ret4 under §2 inline-fn-callsite-bind
* n15 variations: top's `X = 32'h0035` gives `A 2 53` and `32'h01E0` gives `A 16 53`; p's labels `'h0f5` / `8'hf0` leave the width at 10 (`A 10 53`, `A 10 240`)
* n15: iverilog 13.0 -g2012 compile rc=1, `t.sv:3: error: 'X' has already been declared in this scope.` / `t.sv:2:: It was declared here as an enum type or value.`; verilator 5.054 --lint-only -Wno-fatal rc=1, `%Error: t.sv:3:30: Duplicate declaration of enum value: X` (`bind_pins.rs` n15's doc; §K7 duplicate-value-name-accepted)
* n16 variations: top's `X = 32'h0035` gives `A 2 53` and `32'h01E0` gives `A 16 53`; p's `15'h01ff` and label `8'hf0` leave the width at 10 (`A 10 53`, `A 10 240`)
* n16: iverilog 13.0 -g2012 compile rc=1, `t.sv:3: error: 'X' has already been declared in this scope.` / `t.sv:2:: It was declared here as a parameter.`; verilator 5.054 --lint-only -Wno-fatal rc=1, `%Error: t.sv:3:30: Duplicate declaration of enum value: X` (`bind_pins.rs` n16's doc)
* n15_only2: iverilog rc=0, vvp `A 1 53`; verilator lint rc=0 `%Warning-WIDTHTRUNC: t.sv:3:55: Operator ASSIGN expects 11 bits on the Assign RHS, but Assign RHS's VARREF 'a' generates 32 bits.`, run `A 11 53`
* note: why a row (METHOD): the root class was seen before (qvalrulesd premise5 B1 and lens2 N1, Q-SYMMIX h15h, row 24 F3, rows 68 and 71, S1v F-N8, Q-PARAM2STATE u1–u4) and no open §5.2 row builds this window
* note: Q-RTNBODYSCOPE builds the arming for module and generate routines; §3.b pkg-text-open (BLOCKED) holds the opening where PRE refused; F25's cells are routines a package declares, so `decl_win` already arms them, and widening the arming set does not change `:282-285`
* note: reorder2 G4: F25 is a scope rule read through BIND's FQ keys (which store a frame opens); it inherits BIND-1's `bound/` writers and read lanes and BIND-2's `ConstFrame` (§4.5.640)
* note: it frees row 46's re-entry (R9.3, §5.2 46); nothing in batches 4–8 reads it (reorder2 G6); its cost is unmeasured, nothing prototyped
