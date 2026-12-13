# `Q-FILLCTX` — a fill is sized from a context no one record holds, so each door sizes its own

- **Goal:** G-EH1 · **Rank:** ① F · **State:** PARKED Q-SHAPE

## Purpose

* purpose: an unbased unsized fill (`'0 '1 'x 'z`) takes the width of the context it is used in, one record per use, set where the context is set (IEEE 1800-2017 §5.7.1 l.3017-3019, §11.6 l.12500, §11.8.2 l.12690-12692), so every door that lowers an assignment-like right side, an argument or an operand sizes the fill from that one record, and a target piece that has no bits for a fill (a `real` piece) is known by one predicate
* why: G-EH1: §5.2 Q-LOSSYSPELL returns behind it (parked 2026-11-21); its record's exemption of a whole-right-side fill ("option C adopted", owner 2026-11-19) rests on premise PR16, "the plain fill is right or loud on every left side those sites take", which this row makes true; rows 24 and 29's page half wait on Q-LOSSYSPELL

## Needs & Readers

- **Needs:** None landed missing
- **Readers:** Q-LOSSYSPELL

## Witnesses & Oracles

* known cells, each PRE (86fa310d) and fix H's tip POST (bin4 4fb651b6, pulled out: not main), with the oracle lines as the reports give them:

## Re-entry & Technical Notes

* the class, in METHOD's words: a reader takes a value from a container filled for another purpose, or a context's value where its own was expected; here the fill's width is decided by two values carried side by side, the context width and the late-fill ticket (`fill_context` in `edge_gate.rs` returns `(u32, Option<F2Ctx>)`, and `lower_expr_ctx_f2` in `expr_ctx.rs` takes them apart), and by a target classification that does not read every producer of "this piece has no bits", so each review of Q-LOSSYSPELL's fix H found another population (Q-LOSSYSPELL.md, the park; local run log L2-68, L2-71)
* what found it: Q-LOSSYSPELL's boundary rounds (batch 6, 2026-11-19..21): round 2's outside read found a legal fill on a concatenation holding hierarchical targets silently wrong at a site the record exempts; fix H set out to compute the fill's width in one place (owner, 2026-11-20 ~15:15, "fix the gap now (recommended)"), and its premise judges and round 3 found the two values and the classification wrong through door after door (below); main's count, L2-68 and L2-71: trip-wire T-H1 of local run log fired, and the owner parked the row (L2-73)
* the record, ONE value (METHOD; not decided, the plan's): the fill's context as one value that holds the context width and the right to be re-sized later (a late-fill ticket that cannot outlive a context reset to self-determined: agy3 F1 below is a ticket kept where the context width was reset), set where the context is set and read wherever a fill is lowered
* the predicate, ONE (METHOD; not decided, the plan's): "this target piece has no bits / cannot take a fill" over every producer, `NetKind::Real` AND the sidecar `real_elem_dyn_nets` (a `real` dynamic array's elements; read by `lvalue_targets_real` in `sim-engine/src/width.rs`, not by `fill_context` or `verify_use_recs`) AND any producer the census finds; agy3 F2 and F3 below are pieces read through one producer only
* doors, each to be census'd by the plan (a producer census: every site that lowers a fill, not a list argued from the funnel):
  * the funnel `resize_rhs_for_lvalue` (`expr_ctx.rs`) and its call sites: 7 on main and on 182a8e17 (`hoist/arms.rs` 1, `netdecl.rs` 1, `stmt_main.rs` 4, `var_init.rs` 1); fix H's tip 56510603 had 12 (it added `events.rs` 3 and `hoist/arms.rs` 2: the event-control and x-merge sites)
  * an array assignment pattern (`arrays/pattern.rs`, `elem_width` from the element net's storage width; agy3 F3)
  * a port (`ports.rs`, `pw = n.width`) and a routine formal (`frames_call/emit.rs`, `fw = 64` for a `real` formal; agy3 F4)
  * a `let` body and a `let` argument (§2 let-fill)
  * a hierarchical function's, a method's and a constructor's argument, a queue method's argument and a queue concatenation's element (§2 call-argument-fill)
  * an intra-assignment event control's right side (§2 event-control-unsized-fill) and the x-merge arm (agy3 NB1)
  * a self-determined operand beside a fill (premise4 F4 q13c, q14, q14b; plan3 e17, e17b) and a real operator's non-real operand (§11.8.2; lens3-diff F1)
  * a concatenation target with a deferred hierarchical piece (`deferred_lvalue_sentinel` takes the first deferred chunk only; §2 hier-concat-fill) and with a late part-select (§3.b late-target-capture)
* what a refusal may SAY (input, not decided): fix H's re-plan PLAN3 chose option (A), one constant, "vita does not support the way an unbased unsized fill is used here", asserting R1 (a fill is used in the construct) and R2 (vita does not accept it), with its claim table of 22 populations (p01-p22) and its trip-wires W1-W4 (a sentence at a record with no fill in the user's text; one more word or a second constant needed; a moved set not the predicted one; a population printed and accepted in the same instance); the four premise rounds before it each found a sentence or position claiming what its producer did not measure, and S3-1 below found the constant false on one population; the true reason for a select bound waits for §5.2 Q-SELBOUND, whose filing joined §5.2 Q-LITLANE), a row after this one on the chain
* structure first: this row builds the record and the predicate and moves every door onto them; its first reader is §5.2 Q-LOSSYSPELL's re-entry, whose exemption reads that every marked whole-right-side fill is sized by this record
  * agy2 F1, r1a_hier_concat_min: PRE `S1: loc=00000000 ua=0000 ub=0000xxxx`, `S2: loc=00000000 uc=0000 ud=0000zzzz`, `S5: loc=00000000 wa=0000 wb=0000zzzz`, `S8: fa=0000 fb=0000xxxx`; POST `S1: loc=xxxxxxxx ua=xxxx ub=xxxxxxxx | S2: loc=zzzzzzzz uc=zzzz ud=zzzzzzzz | S5: loc=zzzzzzzz wa=zzzz wb=zzzzzzzz | S8: fa=xxxx fb=xxxxxxxx`; iverilog `t.sv:22: internal error: Index name {u.fa, u.fb} is not a PEIdent.`; verilator `%Error: t.sv:22:10: syntax error, unexpected '{', expecting ';'`; its sibling r1a_hier_concat_one is §2 hier-concat-fill's witness
* plans and park (batch 8, 2026-12-11/12): plan 1 (a census of 767 rows, 357 at a door; a fourth re-size mechanism, `PendingFillWidth`), plan 2 (realness decided at creation; a door census with the default producers) and plan 3 (completeness by type) each failed its premise judge on the same class, a realness or width answered from one producer that does not carry it (round 1: a `realtime` dynamic-array formal built as an integral heap slot, and an inline function formal written in its body; round 2: a hierarchical read's realness from a scalar-only shape, and a hand-picked default of 32 for an unshaped sibling; round 3: `binary_real_operand_route` reading the two-valued `expr_is_real`, Unknown as false, on the fill path); at that third failure the owner chose a structural prerequisite row first (2026-12-12): §5.2 Q-SHAPE, and this row is re-planned on top of it
* owner, 2026-12-11 (Q1 (c), "leave it out of this row (recommended)"): a fill reached through a `let` use is not promised by this row (no slice S5); PR16 does not reach it; §2 let-fill stays open
* witness (2026-12-13, batch 8's boundary differential review agy F-4, d120 and its isolated check chk_w; PRE = batch 7's binary, POST = §4.5.657's tip, PRE == POST): an unbased unsized fill on the LEFT of a wildcard equality is lowered by plain `lower_expr` (`wildcard_eq.rs` `lower_wildcard_eq` checks a fill only on the right), so `('1 ==? 6'b11_1111)` is 1 bit wide and reads `0` where iverilog 13.0 and verilator 5.054 read `1` (IEEE 1800-2017 §11.4.6, ieee1800-2017.txt:11728–11730; §5.7.1); the row's pins q4_wildcard_lhs_fill and t19_wildcard_lhs_fill_const hold the same shape
