# Simulation Engine Architecture (`sim-engine`)

`sim-engine` executes `sim-ir` deterministically across up to three backends: `native` (always compiled) plus `interp` and `vm` (gated under the default-on `oracle` feature; `tests/backend_equiv.rs` enforces byte-identical behaviour across all enabled backends).

## Scheduling & Event Ordering

- **IEEE §4 event region parity.** Zero-delay and deferred activity must drain through canonical LRM region promotions (Active → Inactive `#0` → NBA → reactive/deferred) rather than advancing simulation time prematurely (`sched/{kernel,run_loop,t0_hold,wait_fork}.rs`).
- **Time-0 settle & init separation.** Static declaration initializers run before process arming and must not generate false value-change wake edges; `always_comb`/`always_latch` implicit initial passes wait until time-0 Active settles so all initial drives converge cleanly (`t0_hold.rs`).
- **Sequence-stamped wakes & stable-point `$finish`.** Match event waiters against monotonic write-change sequence counters rather than batch dirty flags that get cleared prematurely. When `$finish` or `$fatal` triggers, latch the termination request and drain owed regions/flushes cleanly before exiting (`tests/finish_flush.rs`).
- **A `wait (expr)` watches what no net holds.** `SimState::install_wait_reads` derives, once from the IR, which queues, arrays, strings and objects the pending conditions may read; a content change of one runs the sweep that asks them again (IEEE 1800-2017 §9.4.3). A new kind of storage outside the nets needs its change reported there (`state/wait_reads.rs`).
- **Per-process precision rounding (`sched/ca_delay.rs`).** Delayed evaluations round to the declaring scope's `time_precision` before scaling to global simulation ticks, preserving mixed-precision parity in both one-shot and staged execution.

## Executor Parity & Conversion Funnel

- **Shared semantics, opt-in specialization.** Keep one canonical definition for semantic conversions (4-state → 2-state, `real` ↔ integral rounding/saturation, string coercion, `$rtoi`). When adding specialized `native` or `native_eval` fast paths, gate non-vacuity explicitly and verify byte-identical equivalence (`tests/backend_equiv.rs`) plus `--backend` flip parity (`--backend interp` / `--backend bytecode`) before landing.
- **One reader of static realness (`width.rs`).** `WidthTable::real_pre(eid, tag)` is the only read of the width table's `real` field; each caller names a `sim_ir::pretag::PreTag`, and `crates/elaborate/tests/pretag_ratchet.rs` pins the single read.
- **Single-evaluation side-effect discipline.** Never evaluate side-effecting operands (subroutines, `$random`, I/O tasks) twice inside synthesized conversion or conditional expressions.
- **Product-shape isolation (`--no-default-features`).** Features gated under `oracle` or `jit` must never leak into the default single-executor build; honest-loud refusals when `oracle` is disabled must fail cleanly rather than falling back silently.

## Diagnostics, Observability & Performance

- **Unified diagnostic/exit surface.** Every severity message, `trace.jsonl`/`run.json` observability record, and FST/VCD waveform write flows through deterministic writers sharing one source of truth (`--obs-dir` timing excluded where documented non-deterministic). Keep `$display`/`$fmonitor`/diagnostic counts identical between one-shot and staged runs.
- **Perf discipline.** Treat `native` compilation and subroutine call overhead (`wprog.rs`, `frames.rs`) carefully: profile release builds before tuning, and verify both retired instruction counts and alternating AB/BA wall-clock medians (`tests/perf_baseline.rs`, `corpus-runner`).
- **`unsafe` boundary.** Only `src/jit.rs` (off-by-default `jit` feature) may opt out of `forbid(unsafe_code)` with explicit `// SAFETY:` proofs checked under `--features jit`.
