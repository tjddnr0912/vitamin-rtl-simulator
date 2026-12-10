# Roadmap Format & Update Rules

How `docs/ROADMAP.md`, `docs/roadmap/`, and `docs/backlog/` stay structured cleanly:

- **Single queue (`docs/ROADMAP.md` `## Direction`):** open work is driven exclusively by the Goal Ladder and active chains (`O1–O9`). Off-chain items wait in `docs/backlog/` under `K1–K10` triggers.
- **Goals (`docs/roadmap/goals/<G-ID>.md`):** one specification doc per goal (reach test, active chain table, records needed, risk, signal, estimate, owner decisions, batch landings). Format rules live in [goals/README.md](goals/README.md).
- **Active rows (`docs/roadmap/active/<slug>.md`):** one normalized 4-section doc (`Purpose`, `Needs & Readers`, `Witnesses & Oracles`, `Re-entry & Technical Notes`) per active chain row. No historical commit drafts, no line numbers (`:N`), no test counts.
- **Consolidated backlogs (`docs/backlog/`):**
  - [frozen-silent-wrong.md](../backlog/frozen-silent-wrong.md) — frozen `§2` / `§2-N` / `§2-R` catalog items.
  - [loud-promotions.md](../backlog/loud-promotions.md) — honest-loud promotion candidates, SVA, performance, G2 observability, conditional items, and permanent non-goals.
  - [dormant-and-offchain.md](../backlog/dormant-and-offchain.md) — later goal items (`G-OT5`..`G-EL2`) and off-chain rows grouped by `K1–K9` (`K10` points to `loud-promotions.md`).
- **Done = Delete:** when a chain row lands on `main`, delete its `active/<slug>.md` file and remove/mark it from the active chain in the same landing commit. The git commit message (`git log --grep '§4.5.N'`) is the sole permanent record; `format_version` is `CURRENT_FORMAT_VERSION` in `crates/vita-artifact/src/header.rs`.
