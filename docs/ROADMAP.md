# ROADMAP — Direction & Active Queue

Program direction, goal ladder, priority/order rules (`P1–P5`, `O1–O9`), off-chain triggers (`K1–K10`), and the active goal chains. Schema and update rules: [roadmap/README.md](roadmap/README.md). Clause-by-clause language coverage: [IEEE_CHECKLIST.md](IEEE_CHECKLIST.md).

## Direction

### The end

vitamin is complete on real designs when every design in the 23-design real-design set compiles, elaborates, and **runs** from its unmodified original source under a testbench in CI with oracle agreement — leaving zero converted twins. Anything unsupported stays honest-loud (never silent-wrong), and any IEEE 1800 `"shall not"` construct is rejected with an error.

### Scoreboard

2026-12-09 (baseline 2026-11-16): originals running 1 / 23 (primstb); twin-only 10; twin fails 12. Historical archived pre-S2 snapshots live in git history (`git log --grep '§4.5.N'`; [ROADMAP_ARCHIVE.md](history/ROADMAP_ARCHIVE.md)).

### Goal ladder

- G-EH1 — [VeeR EH1 `eh1_noassert` runs from original source](roadmap/goals/G-EH1.md) · current · 2 / 23
- G-PATTGEN — [OpenTitan `pattgen` runs from original source](roadmap/goals/G-PATTGEN.md) · next · 3 / 23
- G-OT5 — [OpenTitan `uart`, `gpio`, `i2c`, `rv_timer` run beside `pattgen`](roadmap/goals/G-OT5.md) · later · 7 / 23
- G-OT9 — [`aon_timer`, `edn`, `rv_plic`, `sysrst_ctrl` run from original source](roadmap/goals/G-OT9.md) · proposed · 11 / 23
- G-EH1D — [VeeR EH1 `eh1_default` (assertions on) runs from original source](roadmap/goals/G-EH1D.md) · proposed · 12 / 23
- G-OT19 — [Remaining ten OpenTitan IPs run from original source](roadmap/goals/G-OT19.md) · proposed · 22 / 23
- G-EL2 — [VeeR EL2 runs from original source](roadmap/goals/G-EL2.md) · proposed · 23 / 23

### State

2026-12-25: Goal `G-EH1` is current. Batch 10 landed on `main` (§4.5.659). Its first half is structure and moved no output: the comment unit `B10-COMMENTS`; `Q-NAMERES`'s slices S4 and S5 (every declaration has an identity where its name is stored; every lookup of a simple name goes through one function; a debug build compares each answer with a binder that reads the source alone by IEEE 1800-2017's scope rules); and `Q-PINFORM` (the elaborator's structure tests print every difference in one form). Its second half repairs silent wrong answers older than the batch that ordinary code meets (rule O1's exception): tasks and functions (arguments, locals and results of a static routine are one set of variables; a task that calls a waiting task runs it; a waiting task keeps its dynamic arrays and its `%m` name; a variable of a `fork`'s own block takes its initial value; an inner block's variable is its own; names are looked up where the routine is declared), `wait` conditions, time units of packages, interfaces and classes, 2-state results and enums, comparisons of strings, widths in sums and fills, the key that `item.index` and the index locators give over an associative array, and calls by instance path. `.vu` / `.velab` format_version is 40, landed beside other units under the owner's named waiver of O5's format-solo clause (2026-12-24). Some forms that ran before are refused now: an automatic task with a queue of its own that calls a task which prints or waits (§3.b `frame-task-array-refused`), a `$strobe` or `$monitor` of an automatic task's own variable (IEEE 1800-2017 §13.3.2), and an initial value of a `fork`'s own variable that vita cannot lower and dropped with a warning until now. Taken out again before the landing: real and time constants. `localparam HALF = 5ns / 2;` and a real parameter that is imported by name were tried, failed four review rounds and read as in batch 9: silently wrong where the value has a fraction (K3 [`Q-TIMELITCONST`](backlog/dormant-and-offchain.md), §2 `imported-real-twin`); they are the first silent row of batch 11. Next is batch 11 (owner, 2026-12-24; its first row, `Q-PTAIL`, a task call that loses its place in the caller, is closed in batch 10 by 70547760 and 0073c8ca, and what is left of it is a refusal, §3.b `package-function-body-refused`): a variable of its own for each started arm of a `fork` (§2 `auto-local-fork-delay`); `ref` formals (K6 [`Q-REFCOPY`](backlog/dormant-and-offchain.md); three illegal uses become errors); a call in an index or an operand evaluated once (§2 `index-call-repeats`, `operator-call-twice`); then `Q-NAMERES` S6, S7, S8, a cut, `Q-SCOPEBIND`'s B1b, S9 and S10. `Q-PARSEFOLD` stays in K3 with no chain position until row 24's re-plan routes onto its readers (owner, 2026-12-14).

2026-12-26: four pull requests landed on top of batch 10, each closing backlog entries: `q.find with (..)` without parentheses (PR 15); `q = {};` and `foreach (pkg::A[k])` (PR 16); `corpus-runner fetch --run` keeps local work, and `vcmp`, `velab` and `vrun` refuse `--hier-tree` and `--inst-paths` (PR 17); `function integer unsigned`, `priority0` as a name and `b` in a UDP's current state (PR 18). Their reviews filed what is older than they are. Silent and met by ordinary code, for batch 11's small rows: §2 `foreach-index-named-st` (the first of them) and the clock witness of §2 `udp-decl-init-t0`. Refused though legal: §3.b `queue-concat-queue-operand-refused`, `udp-output-declaration-init-refused` and a `foreach` witness of `do-while-parsed-twice`. Accepted though illegal: K7 `illegal-function-result-type`. A split of the simulators: PC-165. The corpus tool: §5.b `CORPUS-FETCH-CUT`, `CORPUS-FETCH-ENV`.

2026-12-28: a cast to an enum type, `e_t'(expr)`, runs, at run time and as a constant (PR 20). §3.b `enum-type-cast-refused` is closed; what stays refused is `enum-cast-rest-refused`. Its reviews filed what is older than it, rare in ordinary code: §2 `constant-hides-cast-type`, `fill-in-cast-untyped-width`, `array-size-shift-of-negative`, `enum-bit-cast-keeps-x`, `negative-cast-in-unsigned-constant`, `size-cast-overridden-param`, `untyped-over-typedef-cast`, `enum-cast-arm-not-taken`, and K7 `variable-hides-cast-type`. Silent and met by ordinary code, for a small row of batch 11: the sign that a parameter states, §2 `unsigned-param-signed-override` together with `signed-param-reads-unsigned` (`parameter unsigned DEPTH = 8` under `#(.DEPTH(16))` compares signed); the first entry has the rule and what it was measured to win and lose. The review of the order at a clock edge (PR 19, open) filed 14 defects that are older than it: §2 `clocking-samples-at-the-edge` and what follows it down to `default-disable-in-a-generate-block`, and §3.b `inout-port-one-directional` (warned, a wrong value).

### Order rules

**Precedence (`P1–P5`, higher overrides lower):**

- **P1 Correct-or-loud:** no change may introduce a silent wrong value, turn a refusal into a wrong value, or route active goal traffic onto a known silent defect.
- **P2 IEEE first:** wherever IEEE 1800 states `"shall not"`, emit an error regardless of permissive external oracles (owner decides if rejecting a set design).
- **P3 Real-design-first:** the current goal's active chain is the single live queue (`§5.2` legacy slot order is retired).
- **P4 Record-before-reader:** build shared canonical records when active/next chain rows read them, never as an isolated record queue.
- **P5 Trigger-gated backlog:** everything off-chain waits in `docs/backlog/` until its `K1–K10` trigger fires.

**Operational rules (`O1–O9`):**

- **O1 Next row:** start the first `OPEN` row on the current goal's chain whose `needs` are met (or a file-disjoint filler from the next goal chain when blocked). Nothing off-ladder starts without owner instruction, with one exception: a silent wrong answer older than the batch that ordinary code meets enters the batch in progress as a row of its own (`O9`, [PRODUCT.md](PRODUCT.md)).
- **O2 Record before reader:** insert a narrowed structural record row directly ahead of its reader when (a) ≥2 chain rows need the same unrecorded fact, (b) a premise judge returns a design-blocking failure (`BLOCKING_DESIGN`) twice on one root class and the record is chosen over a fresh re-plan (METHOD rule 16), or (c) a plan requires a record as its first commit.
- **O3 Prerequisite defect:** promote a frozen `§2`/`§3` backlog entry ahead of its chain reader only when the active row would route traffic onto it during the current goal.
- **O4 Park and return:** park a row (cleanly restoring PRE code) when the re-plan made on a second same-class failure, or its trip-wire, fails or its blocker sits outside owned scope. Record a named prerequisite or move to `DORMANT`. Three consecutive design-blocking premise failures (`BLOCKING_DESIGN`: a falsified premise or a design defect that needs a re-plan), across any classes, halt execution for owner direction; a failure that needs only list or config edits (`BLOCKING_CLERICAL`) is fixed and checked without a re-judge and does not count.
- **O5 Batching:** stack ≤5 active goal-chain rows sequentially on the integration branch (`batch<N>`); cut a boundary before a previously parked row with ≥2 finished rows under it, at goal completion, or run a format/`SchemaHash` bump solo unless its row carries it (`O9`).
- **O6 Goal order:** propose ladder re-ordering to the owner if a chain grows past 1.5× listed rows, ≥2 rows park simultaneously, a row goes `DORMANT`, or an entry census shows higher payoff per row elsewhere.
- **O7 Pre-emption:** external bug reports reproduced at `HEAD` and silent-wrong values observed on a set design pre-empt the chain (first fix makes the bug honest-loud).
- **O8 Off-ladder findings:** record unrelated defects in `docs/PROBE_CATALOG.md` or `docs/backlog/` with repro + verbatim oracle outputs; filing alone never starts a row.
- **O9 Decision authority:** the owner decides the goal ladder, `O6` re-orders, goal refusals/waivers, cost increases past the gate, goal entry/parks/checkpoints, and **landing/merging a batch onto `main`**. Whoever leads the work decides the rest and reports it in one line; what that includes, and the trade-offs already decided, stand in [PRODUCT.md](PRODUCT.md).

### Off-chain groups (`K1–K10`)

| Group | Scope | Promotion trigger | Backlog home |
|---|---|---|---|
| **K1** | Records without an active chain reader | First active/next chain reader (`O2`) or structure review | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K2** | Dormant cluster (`Q-SYMMIX`, `Q-PARAM2STATE`, `76`, `6`, `7`, etc.) | Set design spelling a producer or landed route (`Q-LOSSYSPELL` gate) | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K3** | Constant, select, and index value rules | Chain row routes onto the rule (`O3`) or set design fails | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K4** | Scope and name-binding residues | Shared package/routine work (`Q-RTNTEXT`) or set-design page stop | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K5** | Strings, reals, formatting, expression types | First-party/upstream testbench of a goal design requires it | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K6** | Simulation engine & scheduling semantics | Set design diverges under testbench (`O7`) or external report | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K7** | Illegal-accept & multidriver residues | Chain fix path (`O3`) or set design spelling the construct (`P2`) | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K8** | Hygiene, hardening & boundary performance | Crash, hang, cap on set design (`O7`), or owner-named hygiene slot | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K9** | Honest-loud forms with zero real-design demand | Entry census of a future goal shows demand (`G-OT9`+) | [dormant-and-offchain.md](backlog/dormant-and-offchain.md) |
| **K10** | Standalone tracks (`§0`, `§4` SVA, `§6` G2 obs, `§7` conditional, `§8` non-goals) | Explicit goal entry (`G-EH1D` for SVA) or owner ladder directive | [loud-promotions.md](backlog/loud-promotions.md) |

### Current chain

Active goal `G-EH1`:

| # | id | title | state |
|---|---|---|---|
| 1 | Q-NAMERES | [Give every identifier one binding, fixed at the AST (B1b's re-entry)](roadmap/active/Q-NAMERES.md) | OPEN S6 (S0–S3 landed, §4.5.658; S4, S5, §4.5.659) |
| 2 | Q-SCOPEBIND | [Bind declarations and names strictly by lexical source scopes](roadmap/active/Q-SCOPEBIND.md) | PARKED Q-NAMERES (B1b, after S8; records landed, §4.5.656) |
| 3 | Q-MDRVMIX | [Reject overlapping partial and mixed drivers on packed variables](roadmap/active/Q-MDRVMIX.md) | PARKED Q-SCOPEBIND |
| 4 | Q-SHAPE | [Answer a value's width and realness from one record behind named reads](roadmap/active/Q-SHAPE.md) | OPEN (S1A, §4.5.657; S2A, S3A, §4.5.658; docs slice, §4.5.659; nothing left to build, to be closed) |
| 5 | Q-FILLCTX | [Unify unsized-fill context width and non-bit target classification](roadmap/active/Q-FILLCTX.md) | PARKED Q-SHAPE |
| 6 | Q-LOSSYSPELL | [Record lossy constant-producer spellings once per design](roadmap/active/Q-LOSSYSPELL.md) | PARKED Q-FILLCTX |
| 7 | 24 | [Support packed-struct member part-selects with named bounds (EH1 cut)](roadmap/active/24.md) | PARKED Q-LOSSYSPELL |
| 8 | Q-OVRXPLANE | [Preserve x/z unknown plane on typed parameter overrides](roadmap/active/Q-OVRXPLANE.md) | OPEN |
| 9 | Q-LITLANE | [Fix signed literal lane & constant select-bound direction (`Q-SELBOUND`)](roadmap/active/Q-LITLANE.md) | OPEN |
| 10 | 29 | [Support nested element selects on write targets (page half)](roadmap/active/29.md) | PARKED Q-LOSSYSPELL |
| 11 | 31 | [Run VeeR EH1 `hello_world` from unmodified RTL with oracle agreement](roadmap/active/31.md) | WAITS 24, 29 |

Next goal `G-PATTGEN` (ready after `G-EH1`; rows share active specs in `roadmap/active/`):

| # | id | title | state |
|---|---|---|---|
| 1 | Q-TYPEOVERVAL | [Prevent typedef casts from shadowing in-scope values prematurely](roadmap/active/Q-TYPEOVERVAL.md) | OPEN |
| 2 | 33 | [Support `'{default: v}` onto function-local unpacked arrays](roadmap/active/33.md) | PARKED Q-TYPEOVERVAL |
| 3 | Q-PKGDUPNAME | [Reject duplicate package-body enum/typedef declarations](roadmap/active/Q-PKGDUPNAME.md) | WAITS G-PATTGEN |
| 4 | 23 | [Add shift and power operators to parser constant fold](roadmap/active/23.md) | PARKED Q-PKGDUPNAME |
| 5 | Q-NETSHAPE | [Record canonical `DataType.range` provenance on declarations (1st commit)](roadmap/active/Q-NETSHAPE.md) | OPEN |
| 6 | Q-RTNTEXT | [Bind package routine text strictly in its declaring scope](roadmap/active/Q-RTNTEXT.md) | OPEN |
| 7 | 46 | [Fold package typedef named dimensions at instantiation scope](roadmap/active/46.md) | PARKED 23, Q-RTNTEXT |
| 8 | 47 | [Run OpenTitan `pattgen` under TL-UL testbench with oracle agreement](roadmap/active/47.md) | WAITS 33, 23, 46, 24 |

## Consolidated Backlogs & Catalogs

| Document | Contents |
|---|---|
| [frozen-silent-wrong.md](backlog/frozen-silent-wrong.md) | Frozen `§2`, `§2-N`, `§2-R` synthetic-probe silent-wrong catalog |
| [loud-promotions.md](backlog/loud-promotions.md) | `§0`, `§3`, `§4` SVA, `§5` perf/hardening, `§6` G2 observability, `§7` triggers, `§8` non-goals |
| [dormant-and-offchain.md](backlog/dormant-and-offchain.md) | Later goals (`G-OT5`..`G-EL2`) and `K1–K9` dormant/off-chain rows |
| [PROBE_CATALOG.md](PROBE_CATALOG.md) | 165 structured pre-existing off-path probe findings with oracle outputs |
| [IEEE_CHECKLIST.md](IEEE_CHECKLIST.md) | IEEE 1800-2017 clause-by-clause checklist (`260 / 910` checked) |
