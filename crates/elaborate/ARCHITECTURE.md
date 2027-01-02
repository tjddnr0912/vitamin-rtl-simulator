# Elaborate Architecture & Invariants

Elaborate lowers parsed HDL AST into deterministic `sim-ir` plus sidecar metadata consumed by `sim-engine`. Rules already enforced mechanically by Rust tests (`crates/elaborate/tests/structure_ratchet.rs`, `tests/pretag_ratchet.rs`, `tests/*_home.rs`, `crates/hdl-ast/tests/range_rules_home.rs`) are not restated here.

## Canonical Homes (Single Source of Truth)

Compute or query domain properties through their canonical module instead of adding ad hoc match arms or re-deriving in consumers:

| Domain Concept | Canonical Home |
|---|---|
| Declaration type facts | `hdl_ast::DataType` (`hdl-ast/src/lib.rs`) |
| Range bounds, width, direction, offset | `hdl-ast/src/range_rules.rs` (`RangeFacts`) |
| System functions & shared value/width rules | `hdl-ast/src/{sysfn,value_rules}.rs`, `elaborate/src/value/{mod,arms,chains,lanes}.rs` |
| Bound constants | `elaborate/src/bound/{mod,read,write,undo,frame}.rs` |
| Parse-time literal & constant provenance | `hdl_ast::LitOrigin` (`hdl-ast/src/lib.rs`), `hdl-parser::ConstEntry` |
| Time unit a construct counts in (IEEE §3.14.2) | `elaborate/src/time_unit.rs` (`swap_unit` at each scope's entry; a routine body's `#`, clock reads and `%t` carry it, everything else takes the running process's; `scopes_use_time_literals` / `count_as_ticks`: a design that uses a time literal as a value in a package, an interface or a class gives none of them a unit) |
| Write extents & driver positions | `elaborate/src/wext.rs` (`WriteView`) |
| Realness and width of a lowered expression (the five value-shape projections) | `elaborate/src/value_shape.rs` (`value_shape`, `cast_shape`, `canon_answer`; each read outside it names a `PreTag` at `.pre(tag)` / `.trusted_pre(tag)`) |
| Shared IR rules: static realness, self-determined width, the read tags | `sim-ir/src/{realness,selfwidth}.rs`, `sim-ir/src/pretag.rs` (`PreTag`: a name only, outside `SimIr` and the schema hash) |
| Identifier occurrence identity, and what a name means | `hdl_ast::UseId` / `hdl-ast/src/number.rs` (`Ident::id`, off the wire and out of `==` / `Debug`; numbered in place at every elaboration's entry (`driver.rs` `run`), the same ids each time), `elaborate/src/lexscope/bind.rs` (`Bindings`: Q-NAMERES S1, module-instantiation names, modules first-wins, then interfaces, read by the five instantiation reads by id, never by text; S2, the package name space, `Bindings::pkg_get`, which package `p::x` names and whether `x` is one of its own names, asked by the package-scoped reads (release reads the package's own table alone, a debug build checks it against the filing); S3, named association, `Bindings::is_formal` / `Bindings::formal`, each `.P(v)` / `.p(e)` formal bound in the target definition's parameter or port list) |
| Lookup of a simple name | `elaborate/src/lexscope/walk.rs` (`resolve_use`, the one funnel behind the named walk entries, `bare_ident_route`, `lookup_scoped` and `lookup_net_scoped`; each takes a `lexscope::Use`, an occurrence with its id or a text) |
| Identity of a declaration where its key is made | `elaborate/src/lexscope/decl.rs` (`Decl`, the handle `Scopes::new_key` takes: `DeclId`, the local text, the class of the site) |
| Which declaration a simple name means by the source alone (IEEE §23.9, §26.3, §6.10), and which key each declaration has in a scope; debug build only, no reader in release | `elaborate/src/lexscope/names.rs` (the binder), `elaborate/src/frame_dual.rs` (the frame record), `elaborate/src/name_dual.rs` (compares every door's answer with both) |
| What the lowering of a routine's body notes by the body's own block numbers (calls, their read marks, forks, hierarchical calls) | `elaborate/src/frames_body.rs` (`take_body_rows` before the body, `file_body` after it, the one way into the block arena for a function, a task and a method) |
| Which variables of a `fork`'s own block start where control enters the fork (IEEE §9.3.2) | `elaborate/src/fork_locals.rs` (`start_fork_locals`) |
| The type of `item.index` over an associative array (IEEE §7.12.4) | `elaborate/src/assoc_key.rs` (`assoc_index_type`; the engine hands the key, `sim-engine/src/builtins/radix_arr.rs`, `eval/sysfunc.rs`) |
| Storage of a static task's or static void function's variables (IEEE §13.3.2) | `elaborate/src/rtn_store.rs` (one record for each scope that declares the routine), `elaborate/src/lexscope/rtn.rs` (`RtnHome`; `with_task_scope`, the scope its body is lowered in; `with_function_scope`, the same for the text of a copied function, and `const_text_at` (`decl_scope.rs`) for the constant interpreter; `with_call_scope`, the variables of one call) |
| Which static tasks start their `automatic` locals anew at each entry (IEEE §6.21) | `elaborate/src/auto_calls.rs` (`rules`, decided from the text of the whole design before anything is lowered) |
| Which variables of a looped block in a frame start anew at each entry of the block (IEEE §6.21) | `elaborate/src/loop_locals.rs` (`restarted`, the forecast from the text ; `enter_frame_block`, the write of the default) ; `frames_blocal.rs` notes the slots |
| Names of a routine's block-locals in the second elaboration, and when that one is taken | `elaborate/src/respell.rs` (`Uses`, `elaborate_respelled`) ; temporary, Q-RTNBIND |

Where an unbuilt canonical record is needed by a reader, decline or wait on the prerequisite record rather than duplicating partial inference at call sites. Keep consumer evaluation order identical when migrating per-site helpers into a shared record.

## Width, Sign, and Context Evaluation

- **IEEE §11.8.2 two-pass semantics.** Context-determined operands evaluate at `max(context_width, max(self_determined_widths))`; signedness is determined over the operands of the enclosing context, not folded modulo early at leaves.
- **Self-determined islands.** Explicit casts `N'(e)`, concatenation members, shift counts, exponents, select indices, and system-function arguments re-enter as their own independent regions; comparisons evaluate both operands in a shared region sized to the wider operand.
- **Provenance and domain gates.** Keep bit-vector domains strictly separate from `real` and `string` before opening any width context. Never lose signedness when crossing a width boundary; decline explicitly when sign or width cannot be established rather than defaulting.
- **Unknown x/z preservation.** A constant fold encountering unresolved `x`/`z` states must preserve the unknown plane rather than collapsing `x` to `0` or masquerading as a 2-state value.
- **Declared domain over default literal.** Determine a declaration's value domain from its declaration specifier (respecting explicit 2-state types vs 4-state `logic`), falling back to initializer shape only when the declaration is untyped.

## Declines, Defaults, and Shared Folds

- **Decline propagation audit.** Adding a `None`/decline arm to a shared fold is never a no-op: trace every caller to verify whether `None` triggers an honest error or falls through silently to a default value or stale arm.
- **Single-mention lowering.** When desugaring assignments, ternary sign extensions, casts, or conversions for expressions that may contain user calls or `$random`, never duplicate an operand evaluation unless proven side-effect-free. Prefer single-mention primitives when the value-shape record's width exit (`value_shape(eid)`, `.bits.pre(tag)`, `elaborate/src/value_shape.rs`) guarantees a declared operand width; `ir_bits_of`, its old name, was deleted by Q-SHAPE's S3A.
- **Three-valued index constness.** Distinguish (1) provably constant indices (safe to fold), (2) provably runtime-live indices (must go runtime or refuse if unsupported), and (3) unresolved/mixed (preserve existing safe path).
- **Structural exclusions over value mirrors.** When a widening fast path or constant fold cannot handle general nodes, exclude unsupported shapes structurally by AST kind rather than duplicating partial value logic.

## Scope, Binding, Ownership, and Order

- **Lexical chain vs generate phases.** Name resolution must follow the source lexical chain (local block → subroutine frame → enclosing generate/module → importing package/exports → compilation unit) without silently falling back to a caller's scope when lowering imported or package routine text.
- **Three block-local lifetimes.** Before hoisting a block-local declaration into a flattened carrier, audit declaration visibility, inner/outer shadowing, and sibling leak/reuse across sequential and concurrent blocks.
- **Generate-phase state discipline.** Scratch elaboration passes at foreign prefixes or generate arms must restore every modified table atomically on exit (or operate over pure snapshots). Never rely on phase-dependent name-keyed maps across generate unrolling without binding identity.
- **Read/write parity.** Every storage redirection, masking rule, slice offset, or member layout adjustment applied to reads must be checked and aligned on lvalue write targets (`lvalue.rs`, port bindings, continuous assigns, and deferred hierarchical writes).
- **Shadow sets per binder.** Construct visible shadow sets from what each binder actually declares (ports, imports, enum labels, locals, instances, formals, return variable) rather than inspecting whatever happens to sit under a flat map key.
