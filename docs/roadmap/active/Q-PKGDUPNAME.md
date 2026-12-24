# `Q-PKGDUPNAME` — an enum label or typedef redeclaring a package-body name is accepted

- **Goal:** G-PATTGEN · **Rank:** ① · **State:** WAITS G-PATTGEN start

## Purpose

* what: §K7 duplicate-value-name-accepted's package-body pairs (18 of its 32 cells): one name declared twice in a package body, one of them an enum label or a `typedef`, runs at rc 0 where iverilog and verilator refuse (IEEE 1800-2017 §3.13)
* why: row 23's RE-e (23.md:43,:69) waits on this fix, so G-PATTGEN's row 23 needs it first

## Needs & Readers

- **Needs:** G-PATTGEN entry (O3)
- **Readers:** 23

## Witnesses & Oracles

- Re-measured at row grounding on frozen PRE and live oracles.

## Re-entry & Technical Notes

* home: elaborate's pair gate, `elaborate/src/decl_collide.rs:245-247`, which answers false for every package pair with no routine in it (the §2 entry's source line, re-read at this tree)
* the id is row 23's re-entry plan's working name for the same item, kept; the routine-body pairs stay in the §2 entry
* status: held (opens with G-PATTGEN)
