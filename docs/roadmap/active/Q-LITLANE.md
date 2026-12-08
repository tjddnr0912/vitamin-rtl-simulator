# `Q-LITLANE` — `const_eval_u32` reads a sized signed literal as its unsigned pattern

- **Goal:** G-EH1 · **Rank:** — F · **State:** OPEN (includes Q-SELBOUND)

## Purpose

* what: `const_eval_u32` (`elaborate/src/const_fn.rs:83`), its `IntLit` arm, reads a sized signed literal under `` or unary `+` as its unsigned pattern (29.md:55); the lane retires into VAL's homes
* why: it is row 29 r1's producer, and the page half waits on it (29.md:6,:7); R7.5 was a slot name with no row
* purpose: a constant select bound or count is folded to its signed value at its own width and signedness (IEEE 1800-2017 §5.7.1 l.2990-2996, §11.5.1 l.12360-12361 and l.12384-12388), one value its readers share, so the direction check, a read, a replication count, the edge record and a fill refusal each read the bound the source wrote
* why: G-EH1: a fill refusal on such a select can give no true reason (§5.2 Q-FILLCTX's refusal text, PLAN3's ARGUABLE-1: "the true reason waits for Q-SELBOUND"), and a legal select is refused while an illegal one is accepted; whether it frees a chain row is the owner's order question (it reads the same function as §5.2 Q-LITLANE, below)

## Needs & Readers

- **Needs:** Q-FILLCTX (refusal text)
- **Readers:** 29 (page half)

## Witnesses & Oracles

  * witness (fix H's first premise judge, local run log B1 and L10; PRE == POST): the reversed `v8[-1:0]` on `logic [7:0] v8` with a SIZED right side is accepted and wrong: `=2'b11` -> 00000011 (n02), `=2'b00` -> 00000000 (n08), `{a4,v8[-1:0]}=6'b111111` -> a4=0000 v8=00111111 (n09); with a fill: `v8[-1:0]='1` -> 00000001 (k04), `='x` -> 0000000x (n03), `{a4,v8[-1:0]}='1` -> a4=0000 v8=00011111 (n04); IEEE 1800-2017 §11.5.1 l.12360-12361 "The first expression shall address a more significant bit than the second expression."; iverilog "error: part select v8[-1:0] is reversed"; verilator runs it (10101000 / 10101011); the legal mirror `v8[0:-1]` is refused with E3009 "ascend but the net is descending" (k01, k03) and so are `v8[7:-1]` / `w8[-1:0]` on [0:7] (n07); the indexed `v8[-1 +: 2]='1` is right (10101011, n06)
  * witness (premise judge 4, local run log F6, PRE == fix H's h2, cells local run log): q16_sh8 `v8[8'shFF:0] = '1;` -> v8=11111111 rc 0, iverilog "part select v8[-1:0] is reversed." (a signed sized literal with its top bit: `const_eval_u32` reads 255; this is §5.2 Q-LITLANE's form, not a negated literal); q15_negplus `v8[-1+0:0] = 8'h01;` -> "the width of this part-select does not fold to a constant" (it folds to -1); q24b `dd[0][0:-1] = '1;` (`logic [7:0] dd[$]`, in order) -> "part-select bounds [msb:lsb] ascend but the net is descending"; q24 `o.p8[0:-1]` (a class property, [0:7]) and q23 `p3[0:-1]` on `logic [3:0][0:7]` (iverilog "Part-select [0:-1] exceeds the declared bounds for p3.") on h2 only, PRE not run
  * witness (batch 6's differential lens round 3, local run log D3 and F6, 30 cells LOUD on PRE and on fix H's tip, cells local run log): the false "bounds ascend / descend" on the legal n[0:-1], n[3:-3], n[7:-8'sd1], n[8'sd7:-8'sd1], n[0:-2147483648] and the ascending n[-1:3]; e.g. asc_part_neg_f1 iverilog = verilator `C:n=11111010`, neg_decl_in_f1 iverilog = verilator `C:n=10101111`, part_3m3_sz iverilog `C:n=10100100`, verilator `C:n=10101010`; the same on D2b u_S1_asc_x / u_S2_asc_1

## Re-entry & Technical Notes

* waits on: VAL-1–3 (landed, §4.5.639); its sites and cells are this row's grounding
* status: OPEN (no plan yet)
* note (2026-11-19, §5.2 Q-LOSSYSPELL's grounding F3, a correction of lines 1 and 3 above, kept as filed): the literal lane's line in 29.md is:56 at bcd5afec, not:55
* note (2026-11-21, batch 6's landing; main's decision, local run log L2-78 (a)): §5.2 Q-SELBOUND, filed in this landing's draft, JOINS this row: one function (`const_eval_u32`), one root (a literal read blind to its own width and sign: this row's sized signed literal as its unsigned pattern, Q-SELBOUND's negated literal as a u32 wrap; METHOD, a root seen before joins the open row building that record); no separate row; this row keeps its place on the chain (after Q-OVRXPLANE, before row 29's page half) and takes the filing text, the cells and the readers below; the lines above are this row's own and stay as filed
  * the joined filing, as Q-SELBOUND.md held it in the draft (its slot, needs, state and record lines are this row's own lines above and are not carried; the draft file is kept at local run log):
  * filed as: (§5.2 Q-SELBOUND · rank ① F · source local run log Q-e; local run log L2-55) (a constant select bound is folded blind to its literal's width and sign):
  * the filing text, verbatim (fix H's re-plan, local run log Q-e, working title Q-SELBOUND): "A constant select bound or count written as a NEGATED LITERAL is folded by `const_eval_u32` (const_fn.rs:83,:126) as the u32 `wrapping_neg` of the literal's value, blind to its width and signedness, and `const_bound_u32` (const_bound.rs:44) tries that fold first. IEEE 1800-2017 5.7.1 (L2990-2996) gives `-8'd1` the value 255 and `-'d1` 4294967295; `-1` and `-8'sd1` are -1."
  * forms, readers and what they do today (the same text): "Forms: unary minus (through parentheses and unary plus) directly over an integer literal of any kind; `-P`, `-(a+b)` and a binary expression do not take the fold (e04, e20 right)."
  * "(1) the direction check (packed.rs:1903-1917): REFUSES legal selects with a false sentence — `v8[7:-8'd255]` (= [7:1], iverilog v8=11111110) and `v8[7:-8'sd1]` (in order, partly out of range: 11.5.1 L12386-12388, iverilog 11111111) print "part-select bounds [msb:lsb] ascend but the net is descending" on write and read (e11 e19 e22 e23) — and ACCEPTS the illegal `v8[-1:0]` (11.5.1 L12360; iverilog: reversed, error) on write and read (e14, e17)"
  * "(2) a READ through such a select returns one bit: `w = v8[-8'd1:0]` with v8 = a5 gives 0000000000000001 where IEEE gives xxxxxxxx10100101 (iverilog the same; e02, e18); (3) a replication count: `{(-8'd254){1'b1}}` is 2 copies (iverilog r=11) and vita prints 16777216 ones (e07); (4) the edge record (`Kept`) and the fill arm, which fix H makes loud."
  * "NOT wrong: a WRITE through `v8[-8'd1:0]`, `v8[-'d1:0]`, `assign n8[-8'd1:0]` with a sized right side writes the in-range bits (e01 e03 e08 e12 e21 = iverilog) — the engine evaluates the lowered tree at its own width; a bit-select and an indexed offset (e05 e06 e15); a declaration range (e09)."
  * "Beside it, same root family, PRE's too: `const_bound_signed` reads an unsigned value of 64 bits or more as negative, so `v8[0 +: 64'hFFFF_FFFF_FFFF_FFFF]`, `-64'd1`, `-65'd1` are told 'the width of this indexed part-select is negative' (b_sgn11-13; single oracle only: iverilog v8=00000000 on b_sgn12 — no agreement, RECORD)."
  * "Not measured: `norm_sub_k` / `norm_k_sub` and packed_lval.rs:373 /:383, packed_inner.rs:156, packed.rs:2231 (multi-dimensional packed and member selects) with a negated literal; verilator on any cell." (cells local run log)
  * note (2026-11-21, for the owner's order and main's METHOD question): §5.2 Q-LITLANE (chain row 9, "`const_eval_u32` reads a sized signed literal as its unsigned pattern", const_fn.rs:83) and this row read the same function and the same root, a constant folded to u32 blind to the literal's width and sign; q16 above is Q-LITLANE's form; whether this row joins the open row building that record (METHOD) or stands beside it is main's call at batch 7's entry; §5.2 Q-DECLSELBOUND (a declaration range bound from an x or reversed select) is a neighbour on the declaration side, not this fold
  * not decided (the plan is made at the row's entry): the value's shape (signed, width-aware; VAL's homes), which readers move onto it, and what the direction check says on a legal out-of-range select
