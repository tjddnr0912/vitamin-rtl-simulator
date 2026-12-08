# `Q-TYPEOVERVAL` — a cast or `$bits` of a name binds a visible typedef over the scope's own value

- **Goal:** G-PATTGEN · **Rank:** ① · **State:** OPEN

## Purpose

* fix: bind the name in the scope's own declarations of every kind before a type slot answers (§26.3), or keep the name in the tree for elaborate to bind

## Needs & Readers

- **Needs:** None
- **Readers:** 33

## Witnesses & Oracles

- Re-measured at row grounding on frozen PRE and live oracles.

## Re-entry & Technical Notes

* the parser binds a name read as a type — a cast target `W'(…)`, `$bits(W)` — to a typedef or a `parameter type` it can see through a wildcard import or in `$unit`, where the scope's own value declaration of that name binds (IEEE 1800-2017 §26.3, ieee1800-2017.txt:35844–35845: a wildcard imports a name "provided the identifier is not otherwise defined in the importing scope"; "a package shall not refer to items defined in the compilation unit scope", §26.2,:35760–35761), and rewrites the site before elaborate reads the tree: `W'(U)` becomes `unsigned'(4'(U))` (`hdl-parser/src/typedefs.rs:13` `simple_typedef_cast`, called from `casts.rs:40`) and `$bits(W)` the literal `4` (`expr_primary.rs:119` → `casts.rs:228` `parse_bits_type_arg`, `dec_lit`), so the tree keeps no `W` and every reader takes the typedef's width
* a value declaration fills no type slot, so the wildcard's per-kind copy writes the name (`hdl-parser/src/imports.rs:148–150` `copy_wildcard_slots`; §2 struct-binding-by-name is the class for a type re-declared by another type kind, Q-AMBIMPORT the two-wildcard type half).
* Witnesses (row 33 r4 lens-sound F1, local run log, b9, b10; PRE 79814020 and main's e0888973 alike; iverilog 13.0 refuses each, ``sorry: Can not find the scope type definition `W`.``, the `$unit` forms `syntax error`): v_wc1 `package q; typedef logic [3:0] W; endpackage package p; parameter int W = 8; import q::*; parameter int unsigned P = 8; parameter int unsigned U = 20; parameter logic [P-1:0] V = W'(U); endpackage module t; initial begin #1 $display("R V=%0d", p::V); $finish; end endmodule` vita `R V=4`, sv2v → iverilog and verilator 5.052 `R V=20` (p's `W` binds, `W'(U)` is the size cast `8'(20)`)
* v_wc2 (q's `parameter type W = logic [3:0];`) and v_wcu (`typedef logic [3:0] W;` in `$unit`, p imports nothing) the same, `R V=4` against `R V=20`
* v_wbf `package q; typedef logic [3:0] W; endpackage package p; parameter int W = 8; import q::*; typedef enum logic [$bits(W)-1:0] {T = 32'h6, F = 32'h9} e_t; parameter int C = (T == ~F); parameter int B = $bits(T); endpackage module t; initial begin #1 $display("R C=%0d B=%0d", p::C, p::B); $finish; end endmodule` vita `R C=1 B=4`, sv2v → iverilog and verilator `R C=0 B=32`, and v_wbfu (`$unit`) the same
* v_wbi (`parameter int I = $bits(W);` under the same q and p) vita `R I=4`, both `R I=32`
* more in lens-sound F1: v_tdw, v_tdu, v_tpw1 (`$bits` 8 against 32), v_tpl, v_tpv, v_tdl2, v_tdu2 (4 against 8)
* controls: q declared and not imported (v_wcn) `R V=20` and no type `W` visible (v_wc0) as the oracles
* the static-assert form k_wc1 (V checked by a `bit u [((V == r::U) ? 1: -1)]` local, r::U = 4; §5.2 row 33) keeps row 33's refusal on main, and its twin with `u[0] = 1'b0;` runs `R ok` where verilator says `Size of range is '[-1]'`
* first: census every parser site that resolves a name to a type and rewrites it (casts, `$bits`, enum bases, typedef ranges, member widths) under a same-named value declaration of the scope, and every place a `parameter type` stand-in (`T$w`, `T$s`) replaces the name
* slot (2026-11-17, owner Q3 (a)): the head of goal G-PATTGEN, before row 33 (ROADMAP.md §5.2's goal block); its slot column is unchanged
* silent-wrong on legal source, pre-existing
