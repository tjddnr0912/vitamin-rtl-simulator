# Engineering method

Canonical engineering method for vitamin: how changes are scoped, verified, reviewed, and measured. Build, gate, determinism, and workflow mechanics live in [CONTRIBUTING.md](../CONTRIBUTING.md); crate-specific invariants live beside the code in `crates/*/ARCHITECTURE.md`.

## 1. Vocabulary and the accuracy ladder

| Term | Meaning |
|---|---|
| silent-wrong | Wrong answer with no diagnostic and exit 0; the failure this project exists to prevent |
| honest-loud | Refusal or diagnostic naming what cannot be done; safe, never preferred over support |
| correct support | Construct runs and matches the external oracles or IEEE 1800 / 1364 |
| PRE / POST | Separate binary built from the pre-change snapshot vs the change under test |
| census | Source-wide enumeration of every site reaching a question, each measured on tools |
| cell / control twin | One design + one measured output; an identical twin differing only on the tested axis |
| oracle / hand-IEEE | Live `iverilog` + `vvp` (primary), `verilator` (2-state arithmetic/width/sign), `sv2v`→`iverilog`, or IEEE text where tools split/refuse |

1. **Climb the ladder, never descend.** Silent-wrong is worst, honest-loud is safe, correct support is best. Moving any PRE-accepted input to wrong is blocking; making a working construct loud without justification is a regression. Panics count as loud, not silent-wrong.
2. **Never trade one silent-wrong for another.** Convert types at the context boundary, not the leaf; stay honest-loud where the required context domain cannot be constructed. Never widen a blanket refusal without enumerating every masked shape and confirming zero regressions on live oracles.
3. **Differential evidence beats argument.** When static soundness analysis and live differential measurement conflict, verify on live oracles immediately. Never attribute a behaviour to "accidental" or "impossible" without testing a control twin; check whether pre-existing right answers depended on two cancelling errors before removing an accidental gate or conversion.
4. **Separate routing from guarding.** Over-reporting (conservatively declining a fast path or optimization) is free in a routing gate; over-reporting in a semantic soundness guard creates false-loud regressions. Never silence a review finding by slapping a mis-scoped guard over a deeper defect.

## 2. Census and premise discipline

5. **Open every item with a census, not an implementation.** Queue rows, external bug reports, and prior-fix claims are hypotheses until re-measured at HEAD on three tools. Re-census every site, container, caller, write path, and sibling lane in the fix's blast radius before designing code.
6. **Build a premise table before writing code.** Every input keyword, bit width, sign, bound, initializer, or narrowing invariant read by an admission rule or decision must name its AST/IR field, every producer that writes it (producer census), whether any producer drops or folds information on PRE, and the disposition (trust, refuse by source spelling, or queue the missing canonical record as a prerequisite).
7. **Admit by positive set, never negative pattern-matching.** Gate new behaviour on what the canonical producer recorded and the verified positive set requires. Being computable is not a licence to silently accept unverified forms.
8. **Spike-first on structural or cross-cutting rows.** On complex shared-code or ≥5-file changes, prototype and measure on an isolated scratch copy (compile, focused tests, spot cells) and derive the premise table from the measured patch instead of predicting from source reading alone.

## 3. Architecture invariants

9. **One rule, one home.** Represent each core domain concept in one canonical record and funnel rather than recomputing or coercing it ad hoc across callers. When code-level tests (ratchets, home tests, bijection checks) already enforce an invariant, delete duplicate prose rather than restating the check.
10. **Equalize read and write twins in the same slice.** Any scope, offset, masking, or storage reclassification fixed for reads must be audited across lvalues, port connections, initializers, and delayed write-backs.
11. **Vary every hidden axis.** Measure candidate rules across narrow/32/33/64/>64 widths, signed vs unsigned, 2-state vs 4-state, unknown x/z bits, empty/non-zero LSB bounds, and all scope binders (module, generate, package, compilation unit, instance override).
12. **Diagnostics and observability are product surfaces.** User-facing messages, exit classes, structured run logs, and CLI outputs must derive from the same canonical facts as execution, cite the user's symbol name rather than internal synthesized names, and preserve deterministic output across OSes.

## 4. Review, verification, and stop discipline

13. **Independent verification by frozen binaries.** Build PRE from a clean snapshot before reviewing behavioural changes, freeze and hash both PRE and POST release binaries, and keep working trees untouched by reviewers.
14. **Tiered adversarial review.** Assign review depth by blast radius: corpus-only admissions take one evidence judge; isolated new syntax lanes take one combined review over new cells and new admissions; shared-code and foundational changes take both differential and soundness adversarial lenses; every row that changes code takes pre-build premise verification, and corpus-only rows skip it.
15. **Batch verify vs per-unit checks.** Stack cohesive goal-chain rows on an integration branch (≤5 rows per batch, cut alone on format or schema-hash bumps). Run focused or light verification per intermediate unit (and full row verify on value-changing units), then run the full boundary suite and adversarial lenses once at the batch boundary, followed by post-landing mutation auditing.
16. **Round and stop discipline.** Run fresh delta review rounds until zero blocking findings remain (no arbitrary round-count cap). A second design-blocking failure (`BLOCKING_DESIGN`) on the same root class triggers a full re-plan or extraction of a prerequisite structural record; a broken premise re-derives the whole premise table and re-runs premise checks; three consecutive design-blocking premise failures across any classes halt execution for owner direction; a failure that needs only list or config edits (`BLOCKING_CLERICAL`) is fixed and checked without a re-judge and counts toward neither rule. Never restore a rejected patch without re-deriving it against HEAD.

## 5. Measurement, testing, and performance

17. **Tests must have teeth.** Every regression fix and feature pin requires a test that fails without the fix, discriminates inputs with non-identity values, names its oracle and version in its header, and pins exact expected counts or outputs rather than loose floors.
18. **Disqualify inconsistent oracles cleanly.** When an external tool contradicts itself across two spellings in the same design or accepts illegal syntax, document the reproduction verbatim and fall back to the IEEE standard text (hand-IEEE) rather than chasing oracle quirks.
19. **Mutation auditing is narrow-first.** Baseline an unmutated tree, compile and run narrow killer targets per mutant first, and cross-check narrow survivors plus killed controls against the workspace suite to rule out false survivals.
20. **Measure performance with interleaved two-order A/B.** Run release binaries back to back in both AB and BA orders after warm-up, recording retired instruction counts and wall-clock medians. Treat wall deltas within ±3% as noise; attribute bottlenecks via profiling before optimizing.

## 6. Artifact stability and determinism

21. **Three-OS byte-identical outputs outrank performance.** Never trade cross-platform determinism for local speedups; enforce determinism mechanically via schema-hash tests, golden canonical representations, and vendored `libm` pins as documented in [CONTRIBUTING.md](../CONTRIBUTING.md).
22. **Scope format bumps precisely.** Bump the container format version when frozen `sim-ir` shapes, wire trailers, or stored value semantics change, and verify that stale artifacts fail loudly at the version gate.
