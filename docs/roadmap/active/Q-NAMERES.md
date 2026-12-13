# `Q-NAMERES` — a name is resolved by its text at the point of use in many tables, so a block-visibility flip leaks through each one not censused

- **Goal:** G-EH1 · **Rank:** ① F · **State:** OPEN (heads batch 9; design 1 made read-only in batch 8)

## Purpose

* purpose: every identifier occurrence gets one binding, produced once from the AST by IEEE 1800-2017's scope rules (§3.13, §6.21, §23.8–§23.9, §26.2–§26.3, §7.12, §11.12, §13.5.3, §16.8, §18.7.1, §27.4–§27.6); the elaborator's lookup sites move onto it family by family, every output byte-equal; §5.2 Q-SCOPEBIND's B1b, the flip of block visibility, then becomes an authority switch in one funnel
* why: G-EH1: B1b was parked (owner, 2026-12-07) after seven plan passes and seven premise rounds on one root, a name resolved by its text in many tables; the census of text-keyed lookups (`Q-SCOPEBIND`: 1012 sites, 593 not scope-aware, 183 tables, 245 functions, 85 files) sizes this row; re-run at §4.5.656's tip by design 1 with no difference

## Needs & Readers

- **Needs:** None landed missing
- **Readers:** Q-SCOPEBIND (B1b re-enters after this row's slices S0–S8, owner 2026-12-11)

## Witnesses & Oracles

* Q-SCOPEBIND's witness cells (that row's doc), and seven new oracle cells of design 1 (local run log); the design names its premises and what it did not measure before a spike, and a premise judge reads the spike's measured premise table before any build

## Re-entry & Technical Notes

* owner, 2026-12-11: designed read-only in batch 8, beside its O1 row, as B1b's re-entry for batch 9; u9 shape A or B and pos narrowing stay B1b's own questions, decided at B1b's re-entry
* owner, 2026-12-11: the `SchemaHash` derive ignores a skipped field ("derive ignores skip fields (recommended)"), so no existing hash moves and `.vu` bytes stay equal when an AST identifier carries its occurrence id
* owner, 2026-12-11: B1b re-enters after S0–S8 ("after S0–S8 (recommended)")
* owner, 2026-12-12: this row heads batch 9, §5.2 Q-NETBIND after it
* design 1 (not decided; the plan is made at the row's entry): an occurrence id on each AST identifier, numbered at the elaborator's entry and skipped by serde; a declaration id; a total binding; one purely syntactic binder (the B1a record's binder, extended); slices S0 (Q-SCOPEBIND's B1b prerequisite F-9: `lexscope/body.rs` `expr` opens the `with` carrier before the receiver's leaf), S1 the id and the instantiation lookups, S2 package explicit names, S3 named associations, S4 frames, S5 the funnel and the walk's named entries, S6 routines and constant functions, S7 SVA and `let`, S8 classes, S9 the package and definition rest, S10 hierarchical and upward names
* not promised: any flip or output move; storage and output spellings; the parser's constant folds; hierarchical tails, upward and type-dependent names at the AST
