# `Q-OVRXPLANE` — an override's sized x / z literal loses its unknown plane

- **Goal:** G-EH1 · **Rank:** ① · **State:** OPEN (typed lane)

## Purpose

* an override's sized x / z literal loses its unknown plane

## Needs & Readers

- **Needs:** Q-DECLTYPE (landed)
- **Readers:** 29 (page half)

## Witnesses & Oracles

* witness: `module c #(parameter logic [3:0] B = 0);` with `$display("A b=%b", B)` and `c #(.B(4'b1x01)) u;`: PRE rc 0 `A b=1001`
  * oracles: iverilog and verilator `A b=1x01`

## Re-entry & Technical Notes

* V′, §2 start-order 15 — an override's sized x / z literal loses its unknown plane (`elaborate/src/params.rs` binds the value bits only): `sub #(.V(40'bx),.N(4'bx)) u;` into `parameter logic [39:0] V = 40'd0, parameter logic [3:0] N = 4'd0` binds `v=0000000000 n=0000` and reads `V[9:8]` as `00` and `VA[~N]` as `1` (`logic [15:8] VA = 8'hA5`), where iverilog 13.0 = sv2v → iverilog print `v=xxxxxxxxxx n=xxxx` and `vs=xx r=x` and verilator 5.052 refuses the constant x index
* the declaration twin `localparam logic [3:0] N = 4'bx;` is E3009 (a ≤ 64-bit declaration holding x), so the override is the door that binds a value
* fix per row 48's design (D4, the override row: bind at the target's declared width and sign; x: a 2-state target converts it to 0, a ≤ 64-bit 4-state target refuses, a > 64-bit target holds it in `wide_param_bits`), reading Q-PARAM2STATE's record (start-order 15's BLOCKED note)
* the rest of start-order 15's plane stays in §2
* in row 24's fix path (Q-MEMBSRC PLAN3 O-C1 P8; PLAN4 pvi p8i, pvo o05)
* note (2026-12-18, batch 9's landing): the PLAN4 cells cited above lost their source files to a disk clean-up on 2026-12-15 (no copy kept); they are re-written when this row re-enters (owner, 2026-12-16)
* note: the typed lane and Q-PARAM2STATE's S1v-X (a 4-state target refusing an x at the declaration lane) are planned as one slice with one decision fn; where an override's x plane is lost, the field that decision reads, is NOT_MEASURED (PLAN.txt U4)
* PRE 01cac4b3
* silent-wrong, pre-existing
* note (2026-11-19, batch 6, §5.2 Q-LOSSYSPELL's grounding F6, local run log; a correction of the "NOT_MEASURED" line above, kept as filed): the site is named in the code: `bind_one_param` (`elaborate/src/params.rs`), whose comment says "The test below reads only the VALUE bits, so an override carrying x or z fits the i64 lane and its plane is dropped", and the cells p1_ovr_x, p1_ovr_untyped_x, q4_two_inst and p1_G_x show it; the field that decision would read, a 4-state / 2-state declaration fact, is `ParamDecl.dtype.kind` since S12
* face (2026-11-19, the `-G` door, `cli_overrides_for` in `elaborate/src/params.rs`; premise judge 1's L6 of Q-LOSSYSPELL, pinned in `crates/cli/tests/lossy_spell_pins.rs` `g_values_through_the_cli_value_reading`): a `-G` value with an unknown digit binds silently 2-state: on `module t #(parameter logic [7:0] B = 8'd0); initial #1 $display("A b=%b", B); endmodule`, vita 54bc2791 rc 0 `-G B='bx` `A b=00000000`, `-G B=8'B1X01_0000` `A b=10010000`, `-G B=8'b1?01_0000` `A b=11010000`; a fill `-G B='x` is E3009; PRE == POST; oracle `-G` runs not measured (no harness run passes `-G`), hand-IEEE §23.10 (an override takes the parameter's type)
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* note (2026-11-19, D-RETIRE of Q-LOSSYSPELL.md): this row's typed lane retires §5.2 Q-LOSSYSPELL's `param_xz` bit for typed targets only; the bit stays until the untyped lane is right
  * note (2026-11-21): the record named in the line above (as built in batch 6, pulled out with the row's park on 2026-11-21: nothing of it is on main; its re-entry after §5.2 Q-FILLCTX re-plans the bits, Q-LOSSYSPELL.md)
* face (2026-11-20, batch 6's differential lens, local run log D4, G5-G; a `-G` value with an x / z digit binds as a remapped 2-state value, silently (PRE == POST): a39_G_x_value (`module t #(parameter logic [7:0] P = 8'h3)`, `v[P[2:0]] = 1'b1`, run with `-GP=8'b0000_01x1`): vita rc 0 `v=20 P=05`; verilator 5.054 `%Error: t.sv:2:25: Selection index is constantly unknown or tristated: lsb=3'b1x1 width=1`; iverilog 13.0 `<command line>: error: invalid digit in binary value specified for defparam: t.P` and runs the default, `v=08 P=03`; c27_G_value_only (`parameter logic [3:0] P = 4'd5`, `-GP=4'b1x0z`): vita rc 0 `P=1001`; verilator `P=1x0z`; iverilog the same command-line error, then `P=0101`; the cells are under local run log; the same door as the `-G` face above (`cli_overrides_for`), an x digit read as 0 and a z or `?` digit as 1 (c27's `1x0z` reads `1001`; the face above's `8'b1?01_0000` reads `11010000`)
