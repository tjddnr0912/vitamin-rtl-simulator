# Frontend & Parser Architecture (`hdl-parser`)

The frontend converts preprocessed SystemVerilog/Verilog source into `hdl-ast` artifacts (`.vu` when staged), tracking literal origin, declared type slots, and lexical/class scopes.

## Key Invariants

- **Parse-time provenance (`LitOrigin` / `ConstEntry`).** Record whether an integer literal or folded entry originated directly from user source (`Source`), parser constant folding (`Parser`), or later elaboration (`Elab`) so downstream checks never mistake parser-synthesized values for explicit source tokens (`crates/hdl-ast/tests/lit_origin_home.rs`).
- **Four-channel parameter awareness.** Audit parameter and localparam rules across all four channels: module body declarations, instance-elaborated parameters, package constants, and instance `#(...)` / `-G` overrides (never fold override defaults assuming parent scope width/sign without target context).
- **Declaration types and sticky attributes.** Separate explicit declarator types (`DataType`, 2-state vs 4-state `param_signing.rs`) from default initializers before parser folding discards type identity, and preserve sticky attributes accurately across comma-separated declaration lists.
- **Token-stream structural matching.** Match delimiters, ranges, attributes, and `raw.len() == span.len()` syntactic checks against the token stream rather than raw substring scans so comments, preprocessor expansions, and synthesized AST ranges are never confused with user-written syntax.
- **Desugar axis preservation.** When lowering shorthand syntax (`case ... inside`, struct member selects, assignment patterns, assertions, subroutine calls) into core AST forms, preserve every edge axis downstream phases need (width, signedness, short-circuit evaluation order, single-mention semantics, original source span) or refuse unsupported axes loudly at parse time.
- **Recursion & stack safety.** Any change touching block or statement recursion (`stmt.rs`, `item_dispatch.rs`, `generate.rs`) must pass the CI stack ceiling (`RUST_MIN_STACK=2097152`; verified by `tests/depth_guard.rs` and `tests/node_budget.rs`). Outline cold helpers (`#[inline(never)]`) or box large locals to keep per-frame stack small.
- **Staged artifact parity.** Anything emitted only during compilation (such as preprocessor source maps and module timescale precision maps) must be serialized into the `.vu` tails (`hdl-parser/src/api.rs` / `vita-artifact`) so `vcmp` → `velab` → `vrun` matches one-shot diagnostics and timings identically.
