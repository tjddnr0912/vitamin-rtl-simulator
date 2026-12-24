# `Q-SHAPE` — a value's width and realness are answered by five projections read from about a hundred places, none of them named

- **Goal:** G-EH1 · **Rank:** ① F · **State:** OPEN (nothing left to build, to be closed; S1A landed on `main`, §4.5.657, batch 8, 2026-12-13; S2A and S3A, §4.5.658, batch 9, 2026-12-18; docs slice, §4.5.659, batch 10, 2026-12-25)

## Purpose

* purpose: one value-shape record answers an already-lowered expression's realness and width, and every read of it from outside its module names itself with a `sim_ir::pretag::PreTag`, so the compiler lists every read; structure only, every output unchanged (owner, 2026-12-12, option (a): "structure only", no claim beyond today's answer). The five projections are `expr_is_real`, `cast_operand_is_real`, `ir_bits_of`, `trusted_self_width` and `canonical_self_width` (elaborate), and the engine's realness memo (`WidthTable::real_pre`, sim-engine)
* why: G-EH1: §5.2 Q-FILLCTX's premise judge failed three rounds running on one class, "realness or width answered from one producer that does not carry it" (premise rounds 1–3, 2026-12-11/12); at that non-convergence gate the owner chose a structural prerequisite row first ("structural prerequisite row first (recommended)", 2026-12-12), and Q-FILLCTX is re-planned on top of it

## Needs & Readers

- **Needs:** None landed missing
- **Readers:** Q-FILLCTX (its re-plan); the cure rows of the families plan 3 measured (below)

## Witnesses & Oracles

* the row's home lane, 92 pinned cells (the plan's witness classes, with the cells of Q-FILLCTX's premise rounds): at batch 8's boundary every one PRE == POST (PRE = batch 7's binary, POST = §4.5.657's tip: one-shot, staged, `.vu` and `.velab` bytes)
* plan 3's witness classes (2026-12-12, PRE = batch 7's binary; iverilog 13.0, verilator 5.054), each filed at its home with its oracle text: g1 enum methods (§2 enum-method-width), g2 g3 n8 class value parameters (K4 Q-CLSPARAMTYPE), g7 n4b n7 typed property formals (K6 Q-SVAFORMAL), g9 c8 typed `let` formals (K2 Q-LETCAST), g10 g11 g12 array-query folds (K3 c-ARRQUERY), g13 `$past` of a `let` name (K6 Q-SVALET), c1 c6 p02 p03 inlined real slots (§2 inline-real-slot); x1, `$rose` on an ascending range, a value defect outside this row (K6 Q-ROSEASC)

## Re-entry & Technical Notes

* landed (2026-12-13, batch 8, §4.5.657): S1A. The five bodies moved verbatim into `elaborate/src/value_shape.rs` as module-private methods; the only way in is a lazy record (`value_shape`, `cast_shape`, `canon_answer`) whose exit `.pre(tag)` (and `CanonAnswer::trusted_pre(tag)`) evaluates the one moved body at that point, once; `sim-ir/src/pretag.rs` adds `PreTag`, a name only (no serde, no `SchemaHash`, held by no `SimIr` type, so the format version and the schema pin do not move); 12 tags: the engine's seven realness reads (`Q097`–`Q103`, now `WidthTable::real_pre(eid, tag)`, `is_real` removed) and five `Compat*` tags, one per old name, which stays a one-line delegation until S2A / S3A delete it; `tests/pretag_ratchet.rs` pins the tag set, the in-body calls, the delegations and the one read of the engine's `real` field; F-S1 corrected `Q099`'s doc
* next (plan 3b): S2A, the outside realness calls (37 `expr_is_real`, 11 `cast_operand_is_real`) each to its own tag and the two realness delegations deleted; S3A, the outside width calls (26 `ir_bits_of`, 11 `trusted_self_width`, 11 `canonical_self_width`) the same; then a docs slice
* forward gaps for S2A / S3A (batch 8's boundary review, non-blocking, not measured further here):
  * the ratchet's in-body rule counts spelled references; it is not the pin of "evaluated once" that S1A's own review took it for: a loop or a closure inside an exit, or a caller that binds one tag and builds two records, passes it; "once per record" rests on the types (every exit takes its record by value; no record derives `Clone` or `Copy`)
  * the unit tests do not pin which body an exit names where two bodies agree on every fixture (the trusted exit and the cast exit), nor see an eager `value_shape` / `cast_shape`
  * ten planned tag families have no pinned cell in the home lane (a static census of the 92 sources, not re-measured): `Q005`–`Q006`, `Q007`, `Q008`–`Q009`, `Q010` / `Q011` / `Q013`, `Q014`, `Q018`–`Q020`, `Q044`–`Q045`, `Q074`, `Q087`; plan 3b names `Q087` as the example of S2A's mutant "at a site a named pin reaches", so that slice needs a pin there first
  * the engine's ternary tags: `Q099` (the taken arm's realness) has no pinned cell, and the two pins that name a real type parameter stop at parse (E2002) before elaboration; `Q097` / `Q098` are read for every ternary the interpreter evaluates, integral too, so "no pin" is exact for `Q099` only, and whether a pinned integral ternary reaches `Q097` / `Q098` on the interpreter is not measured (the native executor lowers integral ternaries itself)
* scope, as worded: the 103 reads are reads of the five lowered-expression projections and the engine memo; at least 40 answerers of width or realness over the AST before lowering (20 of them realness, e.g. `rhs_has_real_domain`, `expr_mentions_real`, `const_self_width`, `bits_of_selfdet`) are a different domain, outside this row and untouched by S1A
* not promised (owner, 2026-12-12): any "Known" claim; the AST-provenance prerequisite plan 3 offered for trusted claims (option (b), not chosen); every other plan-3 owner question took the planner's default
* the cure rows (owner, 2026-12-12): small, independent, output-moving rows, one per measured family, outside this row: c-ENUM (now; parked 2026-12-13 on K3 Q-PARSEFOLD after three premise failures on one class, nothing of it on `main`), c-ARRQUERY and c-PASTLET (next), c-CLASSPARAM, c-SVAFORMAL, c-LETFORMAL and c-INLINESLOT (filed); each is a line at its family's home above
* landed (2026-12-18, batch 9, §4.5.658), structure only, every output equal to batch 8's: S2A (ff581d97; the 48 realness reads through the record's realness exit, each with its own tag, the two realness delegations deleted) and S3A (24271146; the 48 width reads through the record's width exits, each with its own tag, the three width delegations deleted; the compiler now lists all 103 reads)
* landed (2026-12-25, batch 10, §4.5.659): the docs slice, in K8 `B10-COMMENTS` (9217c037): the 45 comment lines that named the deleted `ir_bits_of` name the record's width exit. Comments that tell the story of the other four names (most in `crates/cli/tests`) were not part of it
* next: nothing is left to build; the row is closed, and this file deleted, by the lead's word, and §5.2 Q-FILLCTX's re-plan may start
