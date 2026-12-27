//! §5.2 Q-WREXT: the write-extent view has one home, `crates/elaborate/src/wext.rs` (ER
//! §5.1). This test pins, counted per (file, enclosing fn) over
//! `crates/elaborate/src/**/*.rs` (the item after `#[cfg(test)]` skipped), what the view
//! rests on and what must stay true while nothing reads it:
//!
//! - H1 the append points of the arrays the view reads: `. <arr> . push (` for
//!   `cont_assigns` / `ca_idents` (`push_cont_assign` only), `processes` / `proc_idents`
//!   (`push_process` only), `stmts` (`push_stmt` for the arena, `push_stmt_id` for a
//!   block's list), `func_blocks` and `funcs` (the frame builders) — premise judge 1 K1's
//!   "one funnel each" (W/mdrv/premise/REPORT.txt:33-36).
//! - H1b their in-place writers: `& mut <recv> . <arr>`, `. <arr> . <verb> (` for a mutating
//!   verb other than `push`, and `. <arr> [ .. ] .. =` — each a listed site that runs
//!   before `build_write_view` in the end phase (the deferred hierarchical patches, the late
//!   edges, the read-set recompute, the deferred hierarchical call). A new one fails: its
//!   author says whether it runs before the view or the view goes stale.
//! - H2 `const_chunk_written_bits (` is called by `check_whole_net_multidriver` and by
//!   `chunk_extent` only: the view's `Bits` is the kernel's answer, not a copy.
//! - H3 the view is built once and read by nothing: `build_view (` only in
//!   `build_write_view`, `build_write_view (` only in the end phase (`run`), `. wext`
//!   only where it is built and handed to `Sidecars` (the `wext:` initialiser in
//!   `driver.rs` `new` is a field init, not this token), and the token
//!   `write_view` in no production source of any crate but `api.rs` (the hand-off) and
//!   `tables.rs` (the field).
//! - H4 who reads the process / continuous-row identities (`proc_idents`, `ca_idents`):
//!   the producers, the hand-off, `wext.rs`, and the two readers that compare a kind today
//!   (`cont_array.rs` `other_writers`, `hier_defer/func_call.rs`). PLAN B9's H4 asked for 0
//!   compares outside wext.rs and cont_array.rs ; the tree has a third
//!   (`hier_defer/func_call.rs`, an `always_comb` caller test of the deferred hierarchical
//!   call), listed here as it is.
//! - H5 who decides a writer from a statement: the IR storing-statement PATTERNS (not
//!   `ast :: Stmt ::`) (`Stmt :: BlockingAssign | NonblockingAssign | Force | Release { .. }` where a match arm
//!   `=>`, an alternative `|`, an `if let` / `let .. else` `=` or a `matches !` reads them)
//!   and `stmt_lvalue (` calls, per (file, fn) — `other_writers` is the listed bypass that
//!   decides writers without the view (its re-point is Q-WREXT's filed line).
//! - H2:at `chunk_written_bits_at (` (the kernel's width and select step at an offset the
//!   caller supplies, Q-WREXT C2) is called by `chunk_extent` only: a geometry extent is
//!   the kernel's step on the recorded constant, not a second extent rule.
//! - H7 (C2) the geometry constant: `record_geom (` in the two `flatten_word` twins,
//!   `carry_geom (` at the two lowerings that add a constant to a flat offset, and the raw
//!   store `. wext_rec` inside wext.rs's writers and `build_write_view` only. §5.2
//!   Q-WEXTPOS C2: `record_row_at (` once, in `push_cont_assign` (each continuous row's
//!   own position, pushed beside the row). §5.2 Q-WEXTPOS C3: `record_stmt_at (` once, in
//!   `lower_stmt_entry` (fix S: for `lower_parsed` only), keyed by its first argument as
//!   spelled (`s . span ( )`, the fn's own parameter) ; the mask `wext_unlocated (` (fix S:
//!   in the plain entry `lower_stmt` and `lower_synth_proc` only), the body roots `wext_body_enter (` /
//!   `wext_body_enter_keep (` / `wext_body_exit (` (enters and exits equal per (file, fn))
//!   and the callee entries `wext_located (`, per (file, fn) ; no `cur_span` token in
//!   wext.rs. Fix F1 (V): each body root keyed by its first argument as spelled, the span of
//!   the ITEM its body belongs to (`p . span`, `func . span`, `task . span`, the method's
//!   `item`), never the body's (premise judge L8).
//! - H14 (§5.2 Q-WEXTPOS C3 ; fix S) every call of the three statement entries, any
//!   receiver, per (file, fn) — `lower_parsed` 28, `lower_stmt` 20, `lower_shell` 1, none
//!   inside a `wext_unlocated (` group (a `:masked` key) — a drift table: which call may be
//!   which is R1-R3. And the process root `lower_proc_block` keeps the mask
//!   (`wext_body_enter_keep`), never zeroes it (premise judge round 1, line 1 and P-1).
//! - R1-R3 (§5.2 Q-WEXTPOS fix S, THE RULE OF ENTRY ; `wext.rs` C3) over sets computed per
//!   fn from tokens, by name, no hand class: BUILDER holds an `ast::Stmt` construction whose
//!   span is not spelled `*span` ; REWRITER holds constructions all spelled `*span` ;
//!   EXPORTER a builder or rewriter whose signature names `Stmt` / `ProceduralBlock` after
//!   `->` or in a `& mut` parameter, or whose `& mut` parameter is a crate struct with such a
//!   field (premise judge L2) ; REC a fn holding a call of `REC_CALLS` outside a mask group,
//!   closed under "its parameter list names a statement-bearing type (`SB_PARAM`) and it
//!   names a REC fn" (L1). R1: no BUILDER is REC or names a REC fn. R2: a REC fn names an
//!   EXPORTER only if it is a REWRITER, or the REC fn holds `lower_shell (` and the
//!   exporter's constructions hold no nested statement construction. R3: one `lower_shell (`,
//!   in `lower_proc_block` ; a REWRITER holds no lowering call ; `record_stmt_at (` once is
//!   H7's. REC (31) and EXPORTER (19) are drift lists ; 11 planted controls (c1-c11).
//! - R4 (fix S, L3) no construction of a `FunctionDef`, `TaskDef`, `ModuleDecl`,
//!   `ModuleItem`, `ClassItem` or `GenItem` in this crate, and a `ProceduralBlock` only in a
//!   fn that calls `lower_synth_proc (` / `lower_synth_proc_inline (` or as
//!   `desugar_event_iff`'s one shell (15).
//! - H15f (fix S, L3) every struct field, tuple field, enum payload and type alias naming a
//!   statement-bearing AST type (`SB_FIELD`): 24, 17 owned and 7 references, each with who
//!   fills it.
//! - H13 (§5.2 Q-WEXTPOS C2) the `at` argument of every `push_cont_assign (` /
//!   `push_cont_assign_port (` call (its last argument), as spelled inline, per (file, fn):
//!   an `assign` row passes its own target `Some ( lv . span ( ) )`, a port row the
//!   connection's span, the kinds no reader prints `None`. A new caller, or a spelling
//!   that moves (a context's span, a span bound to a local first), fails here.
//! - H8 (C2) the declaration fact: `record_decl_fact (` in its three writer fns, the
//!   `DeclScope :: <V>` each `elaborate_netvar_decl` / `elaborate_ports` caller passes and
//!   the `DeclSite :: <V>` each writer names, per (file, fn) ; and (R8) no `intro_kind` /
//!   `net_names` token in a writer's host fn or in wext.rs but the listed two.
//! - H9 (C2) the `via` intervals: `record_via (` at the inline decision and around the
//!   deferred action, and each `Via :: <V>` spelling.
//! - H15 (§5.2 Q-WEXTPOS fix F1) every construction of an `ast::Stmt`, `PortConn`,
//!   `ConnSite`, `ContinuousAssign`, `InstanceItem` or `PortConnList` — `ast :: Stmt :: <V>
//!   {` / `(` (an `ir` path left out, a `use .. :: Stmt as X` alias read per file and fn, a
//!   glob's bare variant), `PortConn {`, `ConnSite {`, `ContinuousAssign {`, `InstanceItem
//!   {`, `PortConnList :: <V> (` — not a pattern (H5's discriminator, climbing out of a tuple
//!   or a slice of patterns) ; an `Lvalue`, a `HierPath` and an expression top, whose spans
//!   a write's `at` also reads, are NOT censused (the pins sample them: batch 6 soundness
//!   lens NB4). Keyed by its `span` field as spelled (a `PortConnList`, which has no `span`
//!   field, by its first tuple argument: agy read NB4), with a class: a `Stmt` row's read off its spelling (fix S: REWRITE for
//!   `*span`, BUILT otherwise), a connection row's hand-written (OWN / FROM / NONE). A new
//!   construction, or a spelling that moves, fails: say whose text the span is.
//! - H15v (fix F1) the connection-span assertion: `check_conn_spans (` once, in
//!   `wire_ports`, and `conn_span_violations (` once, in it (P5's (i) two DIFFERENT
//!   connection nodes of one instance on one start — fix S, U2: two ports a repeated port
//!   name resolves to one connection are one node —, (ii) a connection at its instance
//!   item's span).
//! - H15p (fix F1) the same census over hdl-parser's production sources (the parser builds
//!   most statements ; its ANOTHER rows are the bodies V turns to `None`).
//! - H11 (§5.2 Q-WEXTPOS C1) every in-place write of an `exprs` slot, per (file, fn): `.
//!   exprs . <verb> (` for `push` and the mutating verbs, `. exprs [ .. ] .. =`, `. exprs =`,
//!   `& mut <path> . exprs` ; fix F1 (lens N-S1) adds a verb after the index that is not a
//!   read (`. exprs [ .. ] . clone_from (`, a slice's `swap` / `fill` / `copy_from_slice`)
//!   and the parenthesized receiver `( <path> . exprs )` — each the patch funnel's
//!   (`patch_expr` / `patch_expr_with`) or a listed site ; and no H11 / H1b token in the
//!   passes after `build_write_view`.
//! - H11b (C1) the stand-down's setters, each with its one caller: `note_patch` in the
//!   funnel's two forms, `note_provisional` in `register_provisional_const`, that one in
//!   `lower_bits_fold` ; and one insert into the registered set, inside the registration.
//! - H11c (C1) every producer list's add site (`. deferred_<x> . <add verb> (`), with two
//!   hand-written columns: whether the node recorded is an `exprs` `Const` the end phase
//!   replaces, and whether it is registered.
//! - H6 the write-shape producers: `LvalChunk {` constructions (43 at b9cb67a1, 8 of them
//!   inside `vec ! [ .. ]`, which this token walker reads: premise judge 1 K1's count) and
//!   `ContAssign {` constructions (8), per (file, fn). A new producer fails: its author
//!   checks the extent rule (`chunk_extent`) still says what it writes.
//!
//! REVIEW-ONLY for C2: that a writer's argument is the RIGHT value (a site passed as
//! another variant of the same enum moves a count only where the spelling moves ; the
//! cli pins `wext_view.rs` w12-w14 and the lane's view record hold the values), that the
//! `via` interval brackets exactly the call's statements (the pins), and that
//! `GeomAcc` matches `flatten_word`'s arithmetic (sim-engine's
//! `geometry_constant_is_what_the_stores_write`).
//!
//! WHAT R1-R4 CANNOT SEE (fix S ; each a judge target, none with an instance today): a built
//! statement stored in a field and lowered later by a REC fn — the 24 fields H15f lists
//! (the routine tables `func_table` / `task_table` / `const_func_table` / `pkg_funcs` /
//! `pkg_tasks`, `ifaces`, `ClassMethod`'s, `RoutineScope`'s and `StaticScopedCarry`'s
//! tables, `ModuleFacts.body_write_funcs` are filled by parsed clones ; `PendingSva.pass` /
//! `fail` and `SvaRegs.nbas` go to a synthesized body, masked ; the 7 references read) —
//! a new one fails H15f, not R1-R3 ; a built statement handed on by a fn with no
//! statement-bearing parameter (two hops up: R2 reads a REC fn's own names) ; a fn NAME
//! shared by two fns, or a local of a REC fn's name (the graph is by name: it over-reports
//! and fails, the safe side — a planted `c1` collided with a local of `synth_crossclock`) ;
//! an exporter whose return type hides the node (a type alias, a tuple struct, `impl
//! Trait`) ; a statement or definition built by `Default`, `mem::take`, serde, a variant
//! used as a fn value (`.map(ast::GenItem::Item)`) or by MUTATING a clone (`x.span = ..`) ;
//! a macro (0 `macro_rules!`) ; that a `lower_parsed` argument is a child of what its fn was
//! handed (read at all 28, not a token rule) ; VALUES (only the pins see an `at`).
//!
//! REVIEW-ONLY (no token shape here sees it): an array reached through a local bound to
//! it before (`let s = &mut self.stmts;` IS seen ; `let e = self; e.stmts.push(..)` is seen
//! as H1 ; a reference handed into a helper fn and written there is seen only by the
//! helper's own spelling), a write through `mem::swap` / `mem::replace` with no `& mut
//! <recv> . <arr>` token run, a macro that builds the receiver, a pattern spelled through
//! a type alias of `Stmt` (H15 reads a `use .. as` alias, not a `type` alias nor a grouped
//! `use p :: { .. }`), a construction through `Self { .. }` inside the type's own `impl`,
//! a construction through a helper (`whole_net_lvalue`,
//! `poison_chunk` are counted where their own `LvalChunk {` is). An in-place write of an
//! `exprs` slot is pinned (H11: the funnel's), and so are the stand-down's setters and the
//! producer lists of nodes patched later (H11b, H11c) ; `consts` and `nets` (a constant's
//! value, a net's width), read by the kernel at the end phase, are not pinned here: a later
//! edit of one would make the view stale without moving a count. H11 cannot see (§5.2
//! Q-WEXTPOS fix F1, lens N-S1): a receiver with no `.` before `exprs` (`let Self { exprs,
//! .. } = self; exprs[i] = e`), a `& mut` taken through a deref group (`&mut (*self).exprs` ;
//! `(*self).exprs[i] = e` and `(*self).exprs.push(..)` ARE seen: batch 6 soundness lens
//! NB5b, agy read NB4), a verb spelled
//! with a turbofish (`. get_mut :: < .. > (`), a write through a raw pointer, an `unsafe`
//! block or interior mutability, a macro that builds the receiver, and a callee that is
//! handed a slot or a slice (sim-ir's bodies are not walked) ; 0 such sites at 17703a0c
//! (the lens's census, a perl token scan). The ORDER is review-only too: that each H1b
//! site runs before `build_write_view` (and that no append runs after it) is the listed
//! reason, read from the call chain in `driver.rs` `run`, not a token this walker counts.
//!
//! The walker is `bound_home.rs`'s (proc_macro2 tokens, comments dropped, `#[..]` skipped,
//! the item after `#[cfg(test)]` skipped, `=> == != ::` joined, a token keyed by its
//! innermost enclosing `fn`, `-` outside any fn).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

const SRC: &str = "crates/elaborate/src";
/// H1 / H1b: the arrays the view reads (and the identity tables kept beside two of them).
const ARR: [&str; 7] = [
    "cont_assigns",
    "ca_idents",
    "processes",
    "proc_idents",
    "stmts",
    "func_blocks",
    "funcs",
];
/// H1b / H11: the mutating verbs (`push` is H1's) — the grounding's `mutwalk2.py` VERBS
/// list (premise judge 1 line 6 of §5.2 Q-WEXTPOS: mutwalk.py's list plus `split_at_mut`
/// and `chunks_mut`; PLAN §6 MUT: `splice`, `extend_from_slice` and the `split_*_mut` /
/// `chunks*_mut` family), `push` left out.
const MUT: &[&str] = &[
    "extend",
    "insert",
    "append",
    "truncate",
    "clear",
    "retain",
    "remove",
    "get_mut",
    "iter_mut",
    "last_mut",
    "first_mut",
    "swap",
    "drain",
    "pop",
    "resize",
    "resize_with",
    "extend_from_slice",
    "splice",
    "swap_remove",
    "split_off",
    "sort",
    "sort_by",
    "sort_by_key",
    "sort_unstable",
    "sort_unstable_by",
    "sort_unstable_by_key",
    "dedup",
    "dedup_by",
    "dedup_by_key",
    "reverse",
    "rotate_left",
    "rotate_right",
    "fill",
    "fill_with",
    "copy_from_slice",
    "clone_from",
    "as_mut",
    "as_mut_slice",
    "entry",
    "or_insert",
    "or_default",
    "set_len",
    "values_mut",
    "get_or_insert_with",
    "take",
    "replace",
    "split_at_mut",
    "chunks_mut",
    "chunks_exact_mut",
    "split_first_mut",
    "split_last_mut",
    "retain_mut",
    "push_back",
    "push_front",
    "pop_back",
    "pop_front",
];
/// H11 (fix F1, lens N-S1): the verbs after `. exprs [ .. ] .` that only READ the slot or
/// the slice (the tree's spellings: `clone`, `iter`) ; any other verb there is a row.
const READ_AFTER_INDEX: &[&str] = &[
    "clone", "iter", "len", "is_empty", "get", "first", "last", "to_vec", "as_ref",
];
/// H11c: the verbs that add an entry to a producer list.
const ADD: &[&str] = &[
    "push",
    "insert",
    "extend",
    "append",
    "splice",
    "entry",
    "push_back",
    "extend_from_slice",
    // §5.2 Q-LEXSCOPE LS3b-2: a scope-keyed store's add at the current scope (`ScopeKeyed`).
    "push_here",
];
const STORE: [&str; 4] = ["BlockingAssign", "NonblockingAssign", "Force", "Release"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Id,
    Lit,
    P,
}

#[derive(Clone, Debug)]
struct Tok {
    kind: Kind,
    text: String,
    joint: bool,
    key: String,
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn is_cfg_test(attr: &TokenStream) -> bool {
    let s: String = attr
        .to_string()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    s == "cfg(test)"
}

fn push(out: &mut Vec<Tok>, kind: Kind, text: String, joint: bool, key: &str) {
    out.push(Tok {
        kind,
        text,
        joint,
        key: key.to_string(),
    });
}

fn walk(ts: TokenStream, cur: &str, out: &mut Vec<Tok>) {
    let tt: Vec<TokenTree> = ts.into_iter().collect();
    let mut pending_fn: Option<String> = None;
    let mut i = 0;
    while i < tt.len() {
        match &tt[i] {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                let mut j = i + 1;
                if matches!(tt.get(j), Some(TokenTree::Punct(q)) if q.as_char() == '!') {
                    j += 1;
                }
                if let Some(TokenTree::Group(g)) = tt.get(j) {
                    if g.delimiter() == Delimiter::Bracket {
                        i = j + 1;
                        if is_cfg_test(&g.stream()) {
                            while i < tt.len() {
                                match &tt[i] {
                                    TokenTree::Group(b) if b.delimiter() == Delimiter::Brace => {
                                        i += 1;
                                        break;
                                    }
                                    TokenTree::Punct(q) if q.as_char() == ';' => {
                                        i += 1;
                                        break;
                                    }
                                    _ => i += 1,
                                }
                            }
                        }
                        continue;
                    }
                }
                push(out, Kind::P, "#".into(), p.spacing() == Spacing::Joint, cur);
                i += 1;
            }
            TokenTree::Ident(id) if id == "fn" => {
                push(out, Kind::Id, "fn".into(), false, cur);
                if let Some(TokenTree::Ident(name)) = tt.get(i + 1) {
                    pending_fn = Some(name.to_string());
                    push(out, Kind::Id, name.to_string(), false, cur);
                    i += 2;
                    continue;
                }
                i += 1;
            }
            TokenTree::Punct(p) if p.as_char() == ';' => {
                pending_fn = None;
                push(out, Kind::P, ";".into(), false, cur);
                i += 1;
            }
            TokenTree::Group(g) => {
                let mut key = cur.to_string();
                if g.delimiter() == Delimiter::Brace {
                    if let Some(f) = pending_fn.take() {
                        key = f;
                    }
                }
                let (o, c) = match g.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::None => ("", ""),
                };
                if !o.is_empty() {
                    push(out, Kind::P, o.into(), false, &key);
                }
                walk(g.stream(), &key, out);
                if !c.is_empty() {
                    push(out, Kind::P, c.into(), false, &key);
                }
                i += 1;
            }
            TokenTree::Ident(id) => {
                push(out, Kind::Id, id.to_string(), false, cur);
                i += 1;
            }
            TokenTree::Punct(p) => {
                let j = p.spacing() == Spacing::Joint;
                push(out, Kind::P, p.as_char().to_string(), j, cur);
                i += 1;
            }
            TokenTree::Literal(l) => {
                push(out, Kind::Lit, l.to_string(), false, cur);
                i += 1;
            }
        }
    }
}

/// The pairs a `Joint` punct joins with the next punct.
const PAIRS: [&str; 4] = ["=>", "==", "!=", "::"];

fn tokens(src: &str) -> Vec<Tok> {
    let ts = TokenStream::from_str(src).unwrap_or_else(|e| panic!("tokenize: {e:?}"));
    let mut seq = Vec::new();
    walk(ts, "-", &mut seq);
    let mut res: Vec<Tok> = Vec::with_capacity(seq.len());
    let mut i = 0;
    while i < seq.len() {
        let t = &seq[i];
        if t.kind == Kind::P && t.joint && i + 1 < seq.len() && seq[i + 1].kind == Kind::P {
            let pair = format!("{}{}", t.text, seq[i + 1].text);
            if PAIRS.contains(&pair.as_str()) {
                let mut j = t.clone();
                j.text = pair;
                j.joint = seq[i + 1].joint;
                res.push(j);
                i += 2;
                continue;
            }
        }
        res.push(t.clone());
        i += 1;
    }
    res
}

/// Every `.rs` under `<root>/<dir>`, relative to the workspace root, sorted.
fn files_in(root: &Path, dir: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    rs_files(&root.join(dir), &mut files);
    files
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(root)
                .expect("under root")
                .to_string_lossy()
                .replace('\\', "/");
            let src = std::fs::read_to_string(&p).expect("read source");
            (rel, src)
        })
        .collect()
}

/// The token index of the `}` / `)` / `]` closing the group opened at `open`.
fn close_of(t: &[Tok], open: usize) -> usize {
    let (o, c) = match t[open].text.as_str() {
        "{" => ("{", "}"),
        "(" => ("(", ")"),
        _ => ("[", "]"),
    };
    let mut d = 0usize;
    for (j, x) in t.iter().enumerate().skip(open) {
        if x.kind != Kind::P {
            continue;
        }
        if x.text == o {
            d += 1;
        } else if x.text == c {
            d -= 1;
            if d == 0 {
                return j;
            }
        }
    }
    t.len() - 1
}

/// After the `]` at `close`: an `=` (an assignment, not `==` / `=>` / `!=`) before the end of
/// the statement (`;`, or a `{` / `}` / `,` at this depth).
fn assigned_after(t: &[Tok], close: usize) -> bool {
    let mut j = close + 1;
    while j < t.len() {
        let x = &t[j];
        if x.kind == Kind::P {
            match x.text.as_str() {
                "(" | "[" | "{" => {
                    if x.text == "{" {
                        return false;
                    }
                    j = close_of(t, j) + 1;
                    continue;
                }
                ";" | "}" | ")" | "]" | "," => return false,
                "=" => {
                    let prev = &t[j - 1];
                    let cmp = prev.kind == Kind::P
                        && prev.joint
                        && ["<", ">", "!", "=", "+", "-", "*", "/", "|", "&", "^", "%"]
                            .contains(&prev.text.as_str());
                    let next_joined =
                        x.joint && t.get(j + 1).is_some_and(|n| n.text == "=" || n.text == ">");
                    if !cmp && !next_joined {
                        return true;
                    }
                }
                _ => {}
            }
        }
        j += 1;
    }
    false
}

/// A storing-statement path `Stmt :: <V> {` at `i` (the `{`) is a PATTERN when its closing
/// `}` (and any `)` right after it) is followed by `=>`, `|`, `=` or `if` (a guard), or when
/// it sits inside `matches ! (`.
fn is_pattern(t: &[Tok], open: usize) -> bool {
    let mut close = close_of(t, open);
    // `Some(ir :: Stmt :: X { .. })` : the pattern's own closing parens first
    while t.get(close + 1).is_some_and(|n| n.text == ")") {
        close += 1;
    }
    if let Some(n) = t.get(close + 1) {
        if n.kind == Kind::P && (n.text == "=>" || n.text == "|" || (n.text == "=" && !n.joint)) {
            return true;
        }
        if n.kind == Kind::Id && n.text == "if" {
            return true;
        }
    }
    // inside `matches ! ( .. )`
    let mut d = 0i32;
    let mut j = open;
    while j > 0 {
        j -= 1;
        let x = &t[j];
        if x.kind != Kind::P {
            continue;
        }
        match x.text.as_str() {
            ")" | "]" | "}" => d += 1,
            "(" | "[" | "{" => {
                if d == 0 {
                    return x.text == "("
                        && j >= 2
                        && t[j - 1].text == "!"
                        && t[j - 2].text == "matches";
                }
                d -= 1;
            }
            _ => {}
        }
    }
    false
}

/// The last top-level argument of the call whose `(` is at `open`, its tokens joined with
/// no space (a trailing comma ignored).
fn last_arg(t: &[Tok], open: usize) -> String {
    let close = close_of(t, open);
    let mut args: Vec<String> = vec![String::new()];
    let mut d = 0usize;
    for x in &t[open + 1..close] {
        if x.kind == Kind::P && matches!(x.text.as_str(), "(" | "[" | "{") {
            d += 1;
        } else if x.kind == Kind::P && matches!(x.text.as_str(), ")" | "]" | "}") {
            d -= 1;
        } else if d == 0 && x.text == "," {
            args.push(String::new());
            continue;
        }
        args.last_mut().expect("one arg").push_str(&x.text);
    }
    while args.len() > 1 && args.last().is_some_and(|a| a.is_empty()) {
        args.pop();
    }
    args.pop().unwrap_or_default()
}

/// The first top-level argument of the call whose `(` is at `open`, its tokens joined with
/// no space.
fn first_arg(t: &[Tok], open: usize) -> String {
    let close = close_of(t, open);
    let mut s = String::new();
    let mut d = 0usize;
    for x in &t[open + 1..close] {
        if x.kind == Kind::P && matches!(x.text.as_str(), "(" | "[" | "{") {
            d += 1;
        } else if x.kind == Kind::P && matches!(x.text.as_str(), ")" | "]" | "}") {
            d -= 1;
        } else if d == 0 && x.text == "," {
            break;
        }
        s.push_str(&x.text);
    }
    s
}

/// (rule, fn key) hits of one source.
fn hits(src: &str) -> Vec<(String, String)> {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    // H14: the argument groups of every `wext_unlocated (` call (THE MASK, Q-WEXTPOS C3)
    let masks: Vec<(usize, usize)> = (0..t.len())
        .filter(|&i| tx(i) == "wext_unlocated" && tx(i + 1) == "(" && (i == 0 || tx(i - 1) != "fn"))
        .map(|i| (i + 1, close_of(&t, i + 1)))
        .collect();
    // H15 (fix F1): the `ast::Stmt` imports of this source, per fn key
    let (stmt_alias, stmt_glob) = stmt_imports(&t);
    for i in 0..t.len() {
        let k = t[i].key.clone();
        let id = t[i].kind == Kind::Id;
        // H15 / H15p (fix F1): every CONSTRUCTION of a node whose span can become a write's
        // `at`, keyed by its kind and its `span` field as spelled
        if let Some(kind) = node_ctor_at(&t, i, &stmt_alias, &stmt_glob) {
            let open = if matches!(tx(i + 1), "{" | "(") {
                i + 1
            } else {
                i + 3
            };
            out.push((format!("H15:{kind}:{}", span_field(&t, open)), k.clone()));
        }
        // R4 (fix S, premise judge L3): a construction of a routine, item or body definition
        if let Some(kind) = def_ctor_at(&t, i) {
            out.push((format!("R4:{kind}"), k.clone()));
        }
        // H15f (fix S, L3): a struct field, a tuple field, an enum payload or a type alias
        // whose type names a statement-bearing AST type
        if id
            && matches!(tx(i), "struct" | "enum" | "union" | "type")
            && t.get(i + 1).is_some_and(|x| x.kind == Kind::Id)
            && (i == 0 || tx(i - 1) != ".")
        {
            for (field, ty) in field_rows(&t, i) {
                out.push((format!("H15f:{}{field}:{ty}", tx(i + 1)), k.clone()));
            }
        }
        // H1 / H1b `. <arr> . <verb> (`
        if tx(i) == "." && ARR.contains(&tx(i + 1)) && tx(i + 2) == "." && tx(i + 4) == "(" {
            let verb = tx(i + 3);
            if verb == "push" {
                out.push((format!("H1:{}", tx(i + 1)), k.clone()));
            } else if MUT.contains(&verb) {
                out.push((format!("H1b:{}:{verb}", tx(i + 1)), k.clone()));
            }
        }
        // H1b `& mut <path> . <arr>` (not a method call on it)
        if tx(i) == "&" && tx(i + 1) == "mut" {
            let mut j = i + 2;
            let mut last: Option<usize> = None;
            while j < t.len() {
                let x = &t[j];
                if x.kind == Kind::Id {
                    last = Some(j);
                    j += 1;
                } else if x.text == "." || x.text == "::" {
                    j += 1;
                } else {
                    break;
                }
            }
            if let Some(l) = last {
                if l >= 1 && t[l - 1].text == "." && ARR.contains(&tx(l)) && tx(l + 1) != "(" {
                    out.push((format!("H1b:{}:&mut", tx(l)), k.clone()));
                }
                // H11 `& mut <path> . exprs`
                if l >= 1 && t[l - 1].text == "." && tx(l) == "exprs" && tx(l + 1) != "(" {
                    let recv = if l >= 2 && tx(l - 2) == "rs" {
                        "rs.exprs"
                    } else {
                        "exprs"
                    };
                    out.push((format!("H11:{recv}:&mut"), k.clone()));
                }
            }
        }
        // H1b `. <arr> [ .. ] .. =`
        if tx(i) == "." && ARR.contains(&tx(i + 1)) && tx(i + 2) == "[" {
            let close = close_of(&t, i + 2);
            if assigned_after(&t, close) {
                out.push((format!("H1b:{}:index=", tx(i + 1)), k.clone()));
            }
        }
        // H1b `. <arr> =` (the whole field assigned; `==` / `=>` are one token here)
        if tx(i) == "." && ARR.contains(&tx(i + 1)) && tx(i + 2) == "=" {
            out.push((format!("H1b:{}:=", tx(i + 1)), k.clone()));
        }
        // H11 the `exprs` arena's writers: `. exprs . <verb> (` (`push` too), `. exprs [ .. ]
        // .. =`, `. exprs =` ; the read set's map `rs . exprs` keyed apart. §5.2 Q-WEXTPOS
        // fix F1 (lens N-S1): also a verb after the index, `. exprs [ .. ] . <verb> (` with
        // the verb not in `READ_AFTER_INDEX` (`clone_from`, a slice's `swap` / `fill` /
        // `copy_from_slice`), and the parenthesized receiver `( <path> . exprs ) [` / `) .`
        // (keyed `paren`)
        if tx(i) == "." && tx(i + 1) == "exprs" {
            let recv = if i >= 1 && tx(i - 1) == "rs" {
                "rs.exprs"
            } else {
                "exprs"
            };
            let (b, how) = if tx(i + 2) == ")" {
                (i + 3, "paren")
            } else {
                (i + 2, "")
            };
            let tag = |w: &str| {
                if how.is_empty() {
                    format!("H11:{recv}:{w}")
                } else {
                    format!("H11:{recv}:{how}:{w}")
                }
            };
            if tx(b) == "." && tx(b + 2) == "(" {
                let verb = tx(b + 1);
                if verb == "push" || MUT.contains(&verb) {
                    out.push((tag(verb), k.clone()));
                }
            }
            if tx(b) == "[" {
                let mut c = close_of(&t, b);
                while tx(c + 1) == "[" {
                    c = close_of(&t, c + 1);
                }
                if assigned_after(&t, close_of(&t, b)) {
                    out.push((tag("index="), k.clone()));
                }
                let verb = tx(c + 2);
                if tx(c + 1) == "." && tx(c + 3) == "(" && !READ_AFTER_INDEX.contains(&verb) {
                    out.push((tag(&format!("index.{verb}")), k.clone()));
                }
            }
            if tx(b) == "=" {
                out.push((tag("="), k.clone()));
            }
        }
        // H11b the stand-down's setters and the registered set's insert
        if tx(i) == "."
            && tx(i + 1) == "undecided_placeholders"
            && tx(i + 2) == "."
            && tx(i + 3) == "insert"
            && tx(i + 4) == "("
        {
            out.push(("H11b:undecided_placeholders.insert".into(), k.clone()));
        }
        // H11c the producer lists: `. <recv> . <add verb> (` for a receiver `deferred_<x>`,
        // `pending_<x>`, `late_<x>`, `provisional_<x>` or `<x>_placeholders` ; also through a
        // newtype's inner map, `. <recv> . 0 . <add verb> (` (§5.2 Q-LEXSCOPE LS3b-2: the two
        // block-local stores are `ScopeKeyed`, read inside lexscope by their field path)
        let inner = usize::from(tx(i + 2) == "." && tx(i + 3) == "0");
        if tx(i) == "."
            && t.get(i + 1).is_some_and(|x| x.kind == Kind::Id)
            && tx(i + 2 + 2 * inner) == "."
            && ADD.contains(&tx(i + 3 + 2 * inner))
            && tx(i + 4 + 2 * inner) == "("
        {
            let r = tx(i + 1);
            if ["deferred_", "pending_", "late_", "provisional_"]
                .iter()
                .any(|p| r.starts_with(p))
                || r.ends_with("_placeholders")
            {
                out.push((format!("H11c:{r}:{}", tx(i + 3 + 2 * inner)), k.clone()));
            }
        }
        if id && tx(i + 1) == "(" && (i == 0 || tx(i - 1) != "fn") {
            match tx(i) {
                "const_chunk_written_bits" => out.push(("H2".into(), k.clone())),
                "build_view" => out.push(("H3:build_view".into(), k.clone())),
                "build_write_view" => out.push(("H3:build_write_view".into(), k.clone())),
                "stmt_lvalue" => out.push(("H5:stmt_lvalue".into(), k.clone())),
                "chunk_written_bits_at" => out.push(("H2:at".into(), k.clone())),
                // H15v (fix F1): the connection-span assertion's site and its check
                "check_conn_spans" | "conn_span_violations" => {
                    out.push((format!("H15v:{}", tx(i)), k.clone()))
                }
                "record_geom" | "carry_geom" | "record_row_at" | "wext_unlocated"
                | "wext_located" | "wext_body_exit" => {
                    out.push((format!("H7:{}", tx(i)), k.clone()))
                }
                // H7 (fix F1, V): a body root keyed by its item argument as spelled
                "wext_body_enter" | "wext_body_enter_keep" => {
                    out.push((format!("H7:{}:{}", tx(i), first_arg(&t, i + 1)), k.clone()))
                }
                // H7 (C3): the statement recorder, keyed by its first argument as spelled
                "record_stmt_at" => out.push((
                    format!("H7:record_stmt_at:{}", first_arg(&t, i + 1)),
                    k.clone(),
                )),
                // H14 (C3 ; fix S): every call of the three statement entries, any receiver,
                // keyed `:masked` when it sits inside a `wext_unlocated (` argument group
                "lower_parsed" | "lower_stmt" | "lower_shell" => {
                    let masked = masks.iter().any(|&(a, b)| a < i && i < b);
                    let m = if masked { ":masked" } else { "" };
                    out.push((format!("H14:{}{m}", tx(i)), k.clone()))
                }
                // R4 (fix S): the synthesized-body entries a built `ProceduralBlock` is handed to
                "lower_synth_proc" | "lower_synth_proc_inline" => {
                    out.push((format!("R4s:{}", tx(i)), k.clone()))
                }
                "record_decl_fact" => out.push(("H8:record_decl_fact".into(), k.clone())),
                "record_via" => out.push(("H9:record_via".into(), k.clone())),
                "note_provisional" | "register_provisional_const" | "note_patch" => {
                    out.push((format!("H11b:{}", tx(i)), k.clone()))
                }
                "patch_expr" | "patch_expr_with" => {
                    out.push((format!("H11:call:{}", tx(i)), k.clone()))
                }
                _ => {}
            }
        }
        // H13 the `at` argument (the last one) of a continuous append call, spelled inline
        if id
            && matches!(tx(i), "push_cont_assign" | "push_cont_assign_port")
            && tx(i + 1) == "("
            && (i == 0 || tx(i - 1) != "fn")
        {
            out.push((format!("H13:{}:{}", tx(i), last_arg(&t, i + 1)), k.clone()));
        }
        if tx(i) == "." && tx(i + 1) == "wext" && tx(i + 2) != "(" {
            out.push(("H3:wext".into(), k.clone()));
        }
        // H7 the C2 records' raw store: `. wext_rec` (a field read or write, not a call)
        if tx(i) == "." && tx(i + 1) == "wext_rec" && tx(i + 2) != "(" {
            out.push(("H7:wext_rec".into(), k.clone()));
        }
        // H8 / H9 the site and via values: `DeclScope :: <V>`, `DeclSite :: <V>`, `Via :: <V>`
        if id
            && matches!(tx(i), "DeclScope" | "DeclSite" | "Via")
            && tx(i + 1) == "::"
            && t.get(i + 2).is_some_and(|x| x.kind == Kind::Id)
        {
            let r = if tx(i) == "Via" { "H9" } else { "H8" };
            out.push((format!("{r}:{}::{}", tx(i), tx(i + 2)), k.clone()));
        }
        // H8 the declaration fact reads no introduction kind and no net name
        if id && (tx(i) == "intro_kind" || tx(i) == "net_names") {
            out.push((format!("R8:{}", tx(i)), k.clone()));
        }
        if id && tx(i) == "write_view" {
            out.push(("H3:write_view".into(), k.clone()));
        }
        // H7 (C3): the context's span, which the recorder must not read
        if id && tx(i) == "cur_span" {
            out.push(("R7:cur_span".into(), k.clone()));
        }
        if id && (tx(i) == "proc_idents" || tx(i) == "ca_idents") {
            out.push((format!("H4:{}", tx(i)), k.clone()));
        }
        // H5 storing-statement patterns
        if id
            && STORE.contains(&tx(i))
            && i >= 2
            && tx(i - 1) == "::"
            && tx(i - 2) == "Stmt"
            && !(i >= 4 && tx(i - 3) == "::" && tx(i - 4) == "ast")
            && tx(i + 1) == "{"
            && is_pattern(&t, i + 1)
        {
            out.push((format!("H5:{}", tx(i)), k.clone()));
        }
        // H6 constructions: not a return type (`-> ir :: LvalChunk {`), not the type's own
        // `struct` item
        if id && (tx(i) == "LvalChunk" || tx(i) == "ContAssign") && tx(i + 1) == "{" {
            let mut j = i;
            while j >= 2 && tx(j - 1) == "::" && t[j - 2].kind == Kind::Id {
                j -= 2;
            }
            let ret = j >= 2 && tx(j - 1) == ">" && tx(j - 2) == "-";
            if !ret && (j == 0 || tx(j - 1) != "struct") {
                out.push((format!("H6:{}", tx(i)), k.clone()));
            }
        }
    }
    out
}

/// H15 / H15p (fix F1): the watched node structs (a construction of one makes a span a
/// continuous row's `at` can read).
const H15_STRUCTS: [&str; 4] = ["PortConn", "ConnSite", "ContinuousAssign", "InstanceItem"];

/// `ast::Stmt`'s variants (hdl-ast `pub enum Stmt`), read from the source, with whether it
/// is a tuple variant.
fn stmt_variants() -> Vec<(String, bool)> {
    let root = workspace_root();
    let src = std::fs::read_to_string(root.join("crates/hdl-ast/src/lib.rs")).expect("hdl-ast");
    let t = tokens(&src);
    let at = (0..t.len())
        .find(|&i| t[i].text == "enum" && t[i + 1].text == "Stmt" && t[i + 2].text == "{")
        .expect("pub enum Stmt");
    let close = close_of(&t, at + 2);
    let mut v = Vec::new();
    let mut j = at + 3;
    while j < close {
        if t[j].kind == Kind::Id && (j == at + 3 || t[j - 1].text == ",") {
            v.push((t[j].text.clone(), t[j + 1].text == "("));
        }
        if matches!(t[j].text.as_str(), "(" | "{" | "[") {
            j = close_of(&t, j) + 1;
        } else {
            j += 1;
        }
    }
    v
}

/// H15: the `use <path> :: Stmt as <X> ;` aliases and the `use <path> :: Stmt :: * ;`
/// globs of one source, per fn key (`-` = the whole file), an `ir` / `sim_ir` path left
/// out. A grouped `use p :: { .. }` is not read (none today: named in the head note).
fn stmt_imports(t: &[Tok]) -> (BTreeMap<String, Vec<String>>, Vec<String>) {
    let mut alias: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut glob = Vec::new();
    for i in 0..t.len() {
        if !(t[i].kind == Kind::Id && t[i].text == "use") {
            continue;
        }
        let Some(end) = (i..t.len()).find(|&j| t[j].text == ";") else {
            continue;
        };
        let w: Vec<&str> = t[i + 1..end].iter().map(|x| x.text.as_str()).collect();
        let ir_path = w.iter().any(|s| *s == "ir" || *s == "sim_ir");
        let n = w.len();
        if n >= 3 && w[n - 3] == "Stmt" && w[n - 2] == "as" && !ir_path {
            alias
                .entry(t[i].key.clone())
                .or_default()
                .push(w[n - 1].to_string());
        }
        if n >= 3 && w[n - 3] == "Stmt" && w[n - 2] == "::" && w[n - 1] == "*" && !ir_path {
            glob.push(t[i].key.clone());
        }
    }
    (alias, glob)
}

/// H15: the kind of the node CONSTRUCTED at token `i`, when one is (a pattern, a type's own
/// item, a return type, an `ir` path or a method name is not): `Stmt` for `<path> :: Stmt
/// :: <V> {` / `(` (or an alias of `Stmt`, or a bare variant under a glob import of the same
/// fn), a struct of `H15_STRUCTS` for `<Struct> {`, `PortConnList` for `PortConnList :: <V>
/// (`. Closure heads (`|sp| Stmt :: Null ( sp )`) are not a pattern: the discriminator
/// reads what FOLLOWS the group (H5's), climbing out of a tuple or a slice.
fn node_ctor_at(
    t: &[Tok],
    i: usize,
    alias: &BTreeMap<String, Vec<String>>,
    glob: &[String],
) -> Option<String> {
    let tx = |j: usize| t.get(j).map_or("", |x| x.text.as_str());
    if t[i].kind != Kind::Id || (i >= 1 && tx(i - 1) == ".") {
        return None;
    }
    let key = &t[i].key;
    let aliased = |name: &str| {
        [key.as_str(), "-"]
            .iter()
            .any(|k| alias.get(*k).is_some_and(|v| v.iter().any(|a| a == name)))
    };
    let upper = |j: usize| {
        t.get(j).is_some_and(|x| {
            x.kind == Kind::Id && x.text.starts_with(|c: char| c.is_ascii_uppercase())
        })
    };
    let (kind, open) = if (tx(i) == "Stmt" || aliased(tx(i)))
        && tx(i + 1) == "::"
        && upper(i + 2)
        && matches!(tx(i + 3), "{" | "(")
    {
        let ir =
            tx(i) == "Stmt" && i >= 2 && tx(i - 1) == "::" && matches!(tx(i - 2), "ir" | "sim_ir");
        if ir {
            return None;
        }
        ("Stmt".to_string(), i + 3)
    } else if tx(i) == "PortConnList" && tx(i + 1) == "::" && upper(i + 2) && tx(i + 3) == "(" {
        ("PortConnList".to_string(), i + 3)
    } else if H15_STRUCTS.contains(&tx(i)) && tx(i + 1) == "{" {
        let mut j = i;
        while j >= 2 && tx(j - 1) == "::" && t[j - 2].kind == Kind::Id {
            j -= 2;
        }
        let ret = j >= 2 && tx(j - 1) == ">" && tx(j - 2) == "-";
        let item = j >= 1
            && matches!(
                tx(j - 1),
                "struct" | "enum" | "impl" | "for" | "trait" | "type"
            );
        if ret || item {
            return None;
        }
        (tx(i).to_string(), i + 1)
    } else if (glob.iter().any(|g| g == key || g == "-"))
        && (i == 0 || tx(i - 1) != "::")
        && STMT_VARIANTS.with(|v| {
            v.iter()
                .any(|(n, tuple)| n == tx(i) && (tx(i + 1) == "{" || (*tuple && tx(i + 1) == "(")))
        })
    {
        ("Stmt".to_string(), i + 1)
    } else {
        return None;
    };
    if ctor_is_pattern(t, open) {
        return None;
    }
    Some(kind)
}

thread_local! {
    static STMT_VARIANTS: Vec<(String, bool)> = stmt_variants();
}

/// H15: the group opened at `open` is a PATTERN: H5's discriminator (`=>`, `|`, `=`, `if`
/// after it, or inside `matches ! (`), or, when a `,` / `)` / `]` follows it, the same test
/// on the enclosing tuple or slice (`(A { .. }, B { .. }) =>`), never across a `{`.
fn ctor_is_pattern(t: &[Tok], open: usize) -> bool {
    if is_pattern(t, open) {
        return true;
    }
    let mut o = open;
    loop {
        let c = close_of(t, o);
        if !t
            .get(c + 1)
            .is_some_and(|n| matches!(n.text.as_str(), "," | ")" | "]"))
        {
            return false;
        }
        let Some(e) = enclosing(t, o) else {
            return false;
        };
        if t[e].text == "{" {
            return false;
        }
        if is_pattern(t, e) {
            return true;
        }
        o = e;
    }
}

/// The innermost group opener holding token `j`, if any.
fn enclosing(t: &[Tok], j: usize) -> Option<usize> {
    let mut d = 0i32;
    let mut k = j;
    while k > 0 {
        k -= 1;
        if t[k].kind != Kind::P {
            continue;
        }
        match t[k].text.as_str() {
            ")" | "]" | "}" => d += 1,
            "(" | "[" | "{" => {
                if d == 0 {
                    return Some(k);
                }
                d -= 1;
            }
            _ => {}
        }
    }
    None
}

/// H15: the `span` a construction spells — a `{ .. }` group's top-level `span : <expr>`
/// field (`span` for the shorthand, `..<rest>` when only a functional update gives it, `-`
/// when it has none), a `( .. )` group's first argument.
fn span_field(t: &[Tok], open: usize) -> String {
    if t[open].text == "(" {
        return first_arg(t, open);
    }
    let close = close_of(t, open);
    let mut fields: Vec<Vec<&str>> = vec![Vec::new()];
    let mut d = 0usize;
    for x in &t[open + 1..close] {
        if x.kind == Kind::P && matches!(x.text.as_str(), "(" | "[" | "{") {
            d += 1;
        } else if x.kind == Kind::P && matches!(x.text.as_str(), ")" | "]" | "}") {
            d -= 1;
        } else if d == 0 && x.text == "," {
            fields.push(Vec::new());
            continue;
        }
        fields.last_mut().expect("one field").push(&x.text);
    }
    let mut rest = None;
    for f in &fields {
        if f.first() == Some(&"span") {
            return if f.len() == 1 {
                "span".to_string()
            } else {
                f[2..].concat()
            };
        }
        if f.first() == Some(&".") && f.get(1) == Some(&".") {
            rest = Some(f.concat());
        }
    }
    rest.unwrap_or_else(|| "-".to_string())
}

/// R1 (fix S, premise judge L1): a parameter naming one of these AST types hands its fn a
/// statement, or a definition or item that holds statements.
const SB_PARAM: [&str; 10] = [
    "Stmt",
    "CaseItem",
    "FunctionDef",
    "TaskDef",
    "ProceduralBlock",
    "ModuleItem",
    "ModuleDecl",
    "GenItem",
    "ClassMethod",
    "RoutineView",
];
/// H15f (fix S, L3): the statement-bearing AST types a field can hold (the premise judge's
/// field census list, `jfields.py`, without its seven statement-free SVA / cover types).
const SB_FIELD: [&str; 15] = [
    "Stmt",
    "ProceduralBlock",
    "FunctionDef",
    "TaskDef",
    "CaseItem",
    "ClassDecl",
    "ClassItem",
    "ModuleDecl",
    "ModuleItem",
    "GenItem",
    "GenerateConstruct",
    "SourceUnit",
    "TopItem",
    "PackageDecl",
    "InterfaceDecl",
];
/// R4 (fix S, L3): the definitions and items elaborate never builds — structs built
/// `<T> {`, enums built `<T> :: <V> (` / `{` — `ProceduralBlock` only at its listed sites.
const R4_STRUCTS: [&str; 4] = ["FunctionDef", "TaskDef", "ModuleDecl", "ProceduralBlock"];
const R4_ENUMS: [&str; 3] = ["ModuleItem", "ClassItem", "GenItem"];
/// R2 / R3 (fix S): the base recording calls (a fn holding one outside a `wext_unlocated (`
/// group records, or lowers a body that records) — `lower_stmt_entry` is the three
/// entries' one implementation (`stmt_main.rs`), `lower_proc_block` the process root.
const REC_CALLS: [&str; 6] = [
    "lower_parsed",
    "lower_shell",
    "lower_stmt_entry",
    "lower_stmt_inner",
    "lower_proc_block",
    "lower_user_proc",
];
/// R3 (fix S): every statement-lowering entry a REWRITER must not hold (the REC set too).
const LOWERING: [&str; 8] = [
    "lower_stmt",
    "lower_parsed",
    "lower_shell",
    "lower_stmt_entry",
    "lower_stmt_inner",
    "lower_proc_block",
    "lower_synth_proc",
    "lower_synth_proc_inline",
];

/// The AST type of `set` named at token `j` (`Stmt` under an `ir` / `sim_ir` path, or after
/// a `.`, is not one).
fn ast_type_at<'a>(t: &'a [Tok], j: usize, set: &[&str]) -> Option<&'a str> {
    let x = t.get(j)?;
    if x.kind != Kind::Id || !set.contains(&x.text.as_str()) {
        return None;
    }
    if j >= 1 && t[j - 1].text == "." {
        return None;
    }
    if x.text == "Stmt"
        && j >= 2
        && t[j - 1].text == "::"
        && matches!(t[j - 2].text.as_str(), "ir" | "sim_ir")
    {
        return None;
    }
    Some(x.text.as_str())
}

/// R4 (fix S, L3): the definition or item kind CONSTRUCTED at token `i`, when one is (a
/// pattern, a type's own item, a return type is not).
fn def_ctor_at(t: &[Tok], i: usize) -> Option<String> {
    let tx = |j: usize| t.get(j).map_or("", |x| x.text.as_str());
    if t[i].kind != Kind::Id || (i >= 1 && tx(i - 1) == ".") {
        return None;
    }
    let open = if R4_STRUCTS.contains(&tx(i)) && tx(i + 1) == "{" {
        let mut j = i;
        while j >= 2 && tx(j - 1) == "::" && t[j - 2].kind == Kind::Id {
            j -= 2;
        }
        // a reference type's head: `& 'a mut` (a closure's `-> &'a ast::ModuleDecl {`)
        loop {
            if j >= 1 && matches!(tx(j - 1), "&" | "mut") {
                j -= 1;
            } else if j >= 2 && tx(j - 2) == "'" && t[j - 1].kind == Kind::Id {
                j -= 2;
            } else {
                break;
            }
        }
        let ret = j >= 2 && tx(j - 1) == ">" && tx(j - 2) == "-";
        let item = j >= 1
            && matches!(
                tx(j - 1),
                "struct" | "enum" | "impl" | "for" | "trait" | "type"
            );
        if ret || item {
            return None;
        }
        i + 1
    } else if R4_ENUMS.contains(&tx(i))
        && tx(i + 1) == "::"
        && t.get(i + 2).is_some_and(|x| {
            x.kind == Kind::Id && x.text.starts_with(|c: char| c.is_ascii_uppercase())
        })
        && matches!(tx(i + 3), "{" | "(")
    {
        i + 3
    } else {
        return None;
    };
    if ctor_is_pattern(t, open) {
        return None;
    }
    Some(tx(i).to_string())
}

/// The top-level comma-separated parts of the group opened at `open`, as token ranges — a
/// list of types or typed names: a comma inside `< .. >` (a generic argument list) is not
/// a separator (`->`'s `>` is not a closer).
fn parts_of(t: &[Tok], open: usize) -> Vec<(usize, usize)> {
    let close = close_of(t, open);
    let mut out = Vec::new();
    let mut a = open + 1;
    let mut j = open + 1;
    let mut angle = 0i32;
    while j < close {
        if t[j].kind == Kind::P && matches!(t[j].text.as_str(), "(" | "[" | "{") {
            j = close_of(t, j) + 1;
            continue;
        }
        if t[j].text == "<" {
            angle += 1;
        } else if t[j].text == ">" && t[j - 1].text != "-" {
            angle -= 1;
        }
        if t[j].text == "," && angle <= 0 {
            out.push((a, j));
            a = j + 1;
        }
        j += 1;
    }
    if a < close {
        out.push((a, close));
    }
    out
}

/// The statement-bearing types (`SB_FIELD`) named in tokens `a..b`, joined by `+`.
fn sb_types(t: &[Tok], a: usize, b: usize) -> String {
    let mut v: Vec<&str> = Vec::new();
    for j in a..b {
        if let Some(n) = ast_type_at(t, j, &SB_FIELD) {
            if !v.contains(&n) {
                v.push(n);
            }
        }
    }
    v.join("+")
}

/// The fields of a named-field group (`{ a: T, pub(crate) b: U }`) opened at `open` that
/// name a statement-bearing type: (`.<field>`, types).
fn named_fields(t: &[Tok], open: usize, pre: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (a, b) in parts_of(t, open) {
        let Some(colon) = (a..b).find(|&j| t[j].text == ":") else {
            continue;
        };
        let name = (a..colon)
            .rev()
            .find(|&j| t[j].kind == Kind::Id)
            .map_or("?", |j| t[j].text.as_str());
        let ty = sb_types(t, colon + 1, b);
        if !ty.is_empty() {
            out.push((format!("{pre}.{name}"), ty));
        }
    }
    out
}

/// The fields of a tuple group opened at `open` that name a statement-bearing type:
/// (`.<index>`, types).
fn tuple_fields(t: &[Tok], open: usize, pre: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (n, (a, b)) in parts_of(t, open).into_iter().enumerate() {
        let ty = sb_types(t, a, b);
        if !ty.is_empty() {
            out.push((format!("{pre}.{n}"), ty));
        }
    }
    out
}

/// H15f (fix S, L3): the statement-bearing fields of the `struct` / `enum` / `type` item
/// whose keyword is at token `i` — (`.<field>` / `.<index>` / `::<Variant>.<field>` / `` for
/// a type alias, types).
fn field_rows(t: &[Tok], i: usize) -> Vec<(String, String)> {
    let tx = |j: usize| t.get(j).map_or("", |x| x.text.as_str());
    let mut j = i + 2;
    while j < t.len() && !matches!(tx(j), "{" | "(" | ";" | "=") {
        j += 1;
    }
    match (tx(i), tx(j)) {
        ("type", "=") => {
            let mut k = j + 1;
            while k < t.len() && tx(k) != ";" {
                if matches!(tx(k), "(" | "[" | "{") {
                    k = close_of(t, k) + 1;
                } else {
                    k += 1;
                }
            }
            let ty = sb_types(t, j + 1, k);
            if ty.is_empty() {
                vec![]
            } else {
                vec![(String::new(), ty)]
            }
        }
        ("struct", "{") => named_fields(t, j, ""),
        ("struct", "(") => tuple_fields(t, j, ""),
        ("enum", "{") => {
            let mut out = Vec::new();
            for (a, b) in parts_of(t, j) {
                let Some(v) = (a..b).find(|&k| t[k].kind == Kind::Id) else {
                    continue;
                };
                let pre = format!("::{}", t[v].text);
                match tx(v + 1) {
                    "{" if v + 1 < b => out.extend(named_fields(t, v + 1, &pre)),
                    "(" if v + 1 < b => out.extend(tuple_fields(t, v + 1, &pre)),
                    _ => {}
                }
            }
            out
        }
        _ => vec![],
    }
}

/// R1-R3 (fix S): what one fn of the crate holds, read from its tokens (its signature from
/// `fn <name>`, its body from the tokens keyed by its name, closures included).
#[derive(Default, Clone, Debug)]
struct FnFacts {
    /// the parameter list names a statement-bearing type (`SB_PARAM`)
    sb_param: bool,
    /// `->` names `Stmt` / `ProceduralBlock`
    ret_stmt: bool,
    /// a `& mut` parameter's type names `Stmt` / `ProceduralBlock`
    mut_stmt: bool,
    /// the identifiers of every `& mut` parameter's type (L2: a crate struct with a
    /// statement field)
    mut_types: Vec<String>,
    /// each `ast::Stmt` construction: its span as spelled, and whether it holds another
    /// statement construction inside its group
    ctors: Vec<(String, bool)>,
    /// every identifier outside any `wext_unlocated (` argument group (a call, a fn value,
    /// a path), `fn <name>` heads left out
    names: std::collections::BTreeSet<String>,
    /// every identifier, inside a mask group or not
    all_names: std::collections::BTreeSet<String>,
    /// base recording calls (`REC_CALLS`) outside any mask group
    rec_calls: usize,
    /// `lower_shell (` calls
    shell_calls: usize,
}

/// The facts of every fn of one source, keyed by fn name (two fns of one name merge), and
/// the names of the structs of that source with a `Stmt` / `ProceduralBlock` field.
fn fn_facts(src: &str) -> (BTreeMap<String, FnFacts>, Vec<String>) {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut m: BTreeMap<String, FnFacts> = BTreeMap::new();
    let mut stmt_structs = Vec::new();
    let masks: Vec<(usize, usize)> = (0..t.len())
        .filter(|&i| tx(i) == "wext_unlocated" && tx(i + 1) == "(" && (i == 0 || tx(i - 1) != "fn"))
        .map(|i| (i + 1, close_of(&t, i + 1)))
        .collect();
    let (alias, glob) = stmt_imports(&t);
    for i in 0..t.len() {
        // a signature
        if tx(i) == "fn" && t.get(i + 1).is_some_and(|x| x.kind == Kind::Id) {
            let name = tx(i + 1).to_string();
            let mut j = i + 2;
            let mut d = 0i32;
            while j < t.len() {
                match tx(j) {
                    "<" => d += 1,
                    ">" if tx(j - 1) != "-" => d -= 1,
                    "(" if d == 0 => break,
                    "{" | ";" => break,
                    _ => {}
                }
                j += 1;
            }
            if tx(j) != "(" {
                continue;
            }
            let close = close_of(&t, j);
            let f = m.entry(name).or_default();
            for (a, b) in parts_of(&t, j) {
                if (a..b).any(|k| ast_type_at(&t, k, &SB_PARAM).is_some()) {
                    f.sb_param = true;
                }
                let Some(colon) = (a..b).find(|&k| t[k].text == ":") else {
                    continue;
                };
                let mut k = colon + 1;
                if tx(k) != "&" {
                    continue;
                }
                k += 1;
                if tx(k) == "'" {
                    k += 2;
                }
                if tx(k) != "mut" {
                    continue;
                }
                for q in k + 1..b {
                    if ast_type_at(&t, q, &["Stmt", "ProceduralBlock"]).is_some() {
                        f.mut_stmt = true;
                    }
                    if t[q].kind == Kind::Id {
                        f.mut_types.push(t[q].text.clone());
                    }
                }
            }
            let mut k = close + 1;
            while k < t.len() && !matches!(tx(k), "{" | ";") {
                if ast_type_at(&t, k, &["Stmt", "ProceduralBlock"]).is_some() {
                    f.ret_stmt = true;
                }
                if matches!(tx(k), "(" | "[") {
                    k = close_of(&t, k);
                }
                k += 1;
            }
        }
        // a struct with a statement field (L2)
        if tx(i) == "struct" && t.get(i + 1).is_some_and(|x| x.kind == Kind::Id) {
            let rows = field_rows(&t, i);
            if rows
                .iter()
                .any(|(_, ty)| ty.split('+').any(|x| x == "Stmt" || x == "ProceduralBlock"))
            {
                stmt_structs.push(tx(i + 1).to_string());
            }
        }
        let key = t[i].key.clone();
        if key == "-" {
            continue;
        }
        let masked = masks.iter().any(|&(a, b)| a < i && i < b);
        if let Some(kind) = node_ctor_at(&t, i, &alias, &glob) {
            if kind == "Stmt" {
                let open = if matches!(tx(i + 1), "{" | "(") {
                    i + 1
                } else {
                    i + 3
                };
                let close = close_of(&t, open);
                let nested = (open + 1..close)
                    .any(|q| node_ctor_at(&t, q, &alias, &glob).as_deref() == Some("Stmt"));
                m.entry(key.clone())
                    .or_default()
                    .ctors
                    .push((span_field(&t, open), nested));
            }
        }
        if t[i].kind == Kind::Id && !(i >= 1 && tx(i - 1) == "fn") {
            let f = m.entry(key).or_default();
            f.all_names.insert(tx(i).to_string());
            if !masked {
                f.names.insert(tx(i).to_string());
            }
            if tx(i + 1) == "(" {
                if !masked && REC_CALLS.contains(&tx(i)) {
                    f.rec_calls += 1;
                }
                if tx(i) == "lower_shell" {
                    f.shell_calls += 1;
                }
            }
        }
    }
    (m, stmt_structs)
}

type FnKey = (String, String);

/// R1-R3 (fix S): the computed sets of the crate.
struct Flow {
    facts: BTreeMap<FnKey, FnFacts>,
    /// REC: base (a recording call outside a mask) closed under L1
    rec: std::collections::BTreeSet<String>,
    builders: Vec<FnKey>,
    rewriters: Vec<FnKey>,
    exporters: std::collections::BTreeSet<String>,
}

/// The fn facts of elaborate's production sources (as `census` reads them).
fn tree_facts() -> (BTreeMap<FnKey, FnFacts>, Vec<String>) {
    let root = workspace_root();
    let mut facts = BTreeMap::new();
    let mut structs = Vec::new();
    for (rel, src) in files_in(&root, SRC) {
        let f = rel.trim_start_matches("crates/elaborate/src/").to_string();
        if f.starts_with("tests/") {
            continue;
        }
        let (m, s) = fn_facts(&src);
        for (k, v) in m {
            facts.insert((f.clone(), k), v);
        }
        structs.extend(s);
    }
    (facts, structs)
}

/// The sets of R1-R3 over `facts` (the crate's, or the crate's plus a planted source).
fn flow_of(facts: BTreeMap<FnKey, FnFacts>, stmt_structs: &[String]) -> Flow {
    let mut rec: std::collections::BTreeSet<String> = facts
        .iter()
        .filter(|(_, f)| f.rec_calls > 0)
        .map(|((_, k), _)| k.clone())
        .collect();
    // L1: a fn whose parameter list names a statement-bearing type and that names a REC fn
    loop {
        let add: Vec<String> = facts
            .iter()
            .filter(|((_, k), f)| {
                !rec.contains(k) && f.sb_param && f.names.iter().any(|n| rec.contains(n))
            })
            .map(|((_, k), _)| k.clone())
            .collect();
        if add.is_empty() {
            break;
        }
        rec.extend(add);
    }
    let builders: Vec<FnKey> = facts
        .iter()
        .filter(|(_, f)| f.ctors.iter().any(|(s, _)| s != "*span"))
        .map(|(k, _)| k.clone())
        .collect();
    let rewriters: Vec<FnKey> = facts
        .iter()
        .filter(|(_, f)| !f.ctors.is_empty() && f.ctors.iter().all(|(s, _)| s == "*span"))
        .map(|(k, _)| k.clone())
        .collect();
    let exporters = builders
        .iter()
        .chain(rewriters.iter())
        .filter(|k| {
            let f = &facts[*k];
            f.ret_stmt || f.mut_stmt || f.mut_types.iter().any(|x| stmt_structs.contains(x))
        })
        .map(|(_, k)| k.clone())
        .collect();
    Flow {
        facts,
        rec,
        builders,
        rewriters,
        exporters,
    }
}

/// R1-R3 (fix S): the violations of the rule of entry in a flow.
fn flow_violations(fl: &Flow) -> Vec<String> {
    let mut v = Vec::new();
    let is_rewriter = |n: &str| fl.rewriters.iter().any(|(_, k)| k == n);
    // R1: no BUILDER records or names a recording fn
    for (f, k) in &fl.builders {
        if fl.rec.contains(k) {
            v.push(format!("R1 {f} {k}: a builder is a recording fn"));
        }
        for n in &fl.facts[&(f.clone(), k.clone())].names {
            if n != k && fl.rec.contains(n) {
                v.push(format!(
                    "R1 {f} {k}: a builder names the recording fn `{n}`"
                ));
            }
        }
    }
    // R2: a recording fn names an exporter only if it is a rewriter, or as the one shell
    for ((f, k), facts) in &fl.facts {
        if !fl.rec.contains(k) {
            continue;
        }
        for n in &facts.names {
            if n == k || !fl.exporters.contains(n) || is_rewriter(n) {
                continue;
            }
            let flat = fl
                .facts
                .iter()
                .filter(|((_, kk), _)| kk == n)
                .all(|(_, e)| e.ctors.iter().all(|(_, nested)| !nested));
            if facts.shell_calls > 0 && flat {
                continue;
            }
            v.push(format!(
                "R2 {f} {k}: a recording fn names the exporter `{n}`"
            ));
        }
    }
    // R3: one `lower_shell (`, in `lower_proc_block` ; a rewriter holds no lowering call
    let shells: Vec<(&FnKey, usize)> = fl
        .facts
        .iter()
        .filter(|(_, f)| f.shell_calls > 0)
        .map(|(k, f)| (k, f.shell_calls))
        .collect();
    let one = shells.len() == 1
        && shells[0].1 == 1
        && shells[0].0 .0 == "stmt_flow.rs"
        && shells[0].0 .1 == "lower_proc_block";
    if !one {
        v.push(format!("R3 `lower_shell (` calls: {shells:?}"));
    }
    for (f, k) in &fl.rewriters {
        for n in &fl.facts[&(f.clone(), k.clone())].all_names {
            if LOWERING.contains(&n.as_str()) || (n != k && fl.rec.contains(n)) {
                v.push(format!(
                    "R3 {f} {k}: a rewriter holds the lowering call `{n}`"
                ));
            }
        }
    }
    v
}

type Table = BTreeMap<(String, String, String), usize>;

/// Every rule hit of the elaborate sources, keyed (rule, file under `crates/elaborate/src`, fn).
fn census() -> Table {
    let root = workspace_root();
    let mut tab = Table::new();
    for (rel, src) in files_in(&root, SRC) {
        let f = rel.trim_start_matches("crates/elaborate/src/").to_string();
        // `src/tests/` is the crate's `#[cfg(test)] mod tests` (lib.rs), test code only.
        if f.starts_with("tests/") {
            continue;
        }
        for (r, k) in hits(&src) {
            *tab.entry((r, f.clone(), k)).or_default() += 1;
        }
    }
    tab
}

/// H15p (fix F1): the H15 rows of the PARSER's production sources (`crates/hdl-parser/src`,
/// its `src/tests/` left out as `census` leaves elaborate's), keyed (rule, file, fn).
fn parser_census() -> Table {
    let root = workspace_root();
    let mut tab = Table::new();
    for (rel, src) in files_in(&root, "crates/hdl-parser/src") {
        let f = rel.trim_start_matches("crates/hdl-parser/src/").to_string();
        if f.starts_with("tests/") {
            continue;
        }
        for (r, k) in hits(&src) {
            if r.starts_with("H15:") {
                *tab.entry((r, f.clone(), k)).or_default() += 1;
            }
        }
    }
    tab
}

fn rows_of(tab: &Table, prefix: &str) -> Table {
    tab.iter()
        .filter(|((r, _, _), _)| r == prefix || r.starts_with(&format!("{prefix}:")))
        .map(|(k, v)| (k.clone(), *v))
        .collect()
}

fn want(rows: &[(&str, &str, &str, usize, &str)]) -> Table {
    rows.iter()
        .map(|(r, f, k, n, _)| ((r.to_string(), f.to_string(), k.to_string()), *n))
        .collect()
}

fn check(prefix: &str, rows: &[(&str, &str, &str, usize, &str)]) {
    let got = rows_of(&census(), prefix);
    let want = want(rows);
    if got != want {
        let mut s = String::new();
        for ((r, f, k), n) in &got {
            s.push_str(&format!("    (\"{r}\", \"{f}\", \"{k}\", {n}, \"\"),\n"));
        }
        panic!("{prefix}: the census moved.\n--- got ---\n{s}--- want ---\n{want:?}");
    }
}

/// One synthetic source's hits as a census table under the file name `file`.
fn table_of(file: &str, src: &str) -> Table {
    let mut tab = Table::new();
    for (r, k) in hits(src) {
        *tab.entry((r, file.to_string(), k)).or_default() += 1;
    }
    tab
}

/// Per (file, fn): body-root enters (either form) minus exits (C3 ; 0 everywhere).
fn body_balance(tab: &Table) -> BTreeMap<(String, String), i64> {
    let mut bal: BTreeMap<(String, String), i64> = BTreeMap::new();
    for ((r, f, k), n) in tab {
        let d = match r.as_str() {
            _ if r.starts_with("H7:wext_body_enter:")
                || r.starts_with("H7:wext_body_enter_keep:") =>
            {
                *n as i64
            }
            "H7:wext_body_exit" => -(*n as i64),
            _ => continue,
        };
        *bal.entry((f.clone(), k.clone())).or_default() += d;
    }
    bal
}

/// The count of `rule` (exact, or `rule:<anything>`) in one synthetic source.
fn count(rule: &str, src: &str) -> usize {
    hits(src)
        .iter()
        .filter(|(r, _)| r == rule || r.starts_with(&format!("{rule}:")))
        .count()
}

#[test]
fn h14_every_lower_stmt_call() {
    let rows: Vec<(&str, &str, &str, usize, &str)> = H14
        .iter()
        .map(|&(r, f, k, n, _)| (r, f, k, n, ""))
        .collect();
    check("H14", &rows);
    let n = |r: &str| -> usize { H14.iter().filter(|x| x.0 == r).map(|x| x.3).sum() };
    assert_eq!(
        (n("H14:lower_parsed"), n("H14:lower_stmt"), n("H14:lower_shell")),
        (28, 20, 1),
        "fix S: 28 recording calls (PLAN B7's 27 R + the MIXED one's parsed body), 20 masked (the 19 S + the `iff` wait loop), 1 shell"
    );
    assert!(
        H14.iter().all(|x| !x.0.ends_with(":masked")),
        "fix S: no entry is called inside a `wext_unlocated (` group (the plain entry masks itself)"
    );
    let v = floor_rule(&census());
    assert!(v.is_empty(), "the process root's floor: {v:?}");
}

/// R1-R3 (§5.2 Q-WEXTPOS fix S, THE RULE OF ENTRY): no fn that builds a statement records
/// or names a recording fn ; a recording fn takes a built statement only from a rewriter or
/// as the one shell ; one `lower_shell (` ; a rewriter lowers nothing. The sets are computed
/// (no hand class) ; REC and EXPORTER are kept below as drift lists.
#[test]
fn r1_r3_the_rule_of_entry() {
    let (facts, structs) = tree_facts();
    let fl = flow_of(facts, &structs);
    let v = flow_violations(&fl);
    assert!(v.is_empty(), "the rule of entry: {v:#?}");
    let rec: Vec<&str> = fl.rec.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        rec,
        REC_SET.to_vec(),
        "REC moved: say why the new fn records"
    );
    let exp: Vec<&str> = fl.exporters.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        exp,
        EXPORTERS.to_vec(),
        "EXPORTER moved: say who lowers what it exports"
    );
    let mut st = structs.clone();
    st.sort();
    st.dedup();
    assert_eq!(
        st,
        vec!["Carrier", "PendingSva", "RoutineView", "SvaRegs"],
        "L2: the structs with a statement field"
    );
}

/// R4 (fix S, premise judge L3): elaborate constructs no `FunctionDef`, `TaskDef`,
/// `ModuleDecl`, `ModuleItem`, `ClassItem` or `GenItem` (a built routine or item in a
/// routine table would have its body lowered as parsed), and a `ProceduralBlock` only in a
/// fn that hands it to `lower_synth_proc` / `lower_synth_proc_inline` (masked) or in
/// `desugar_event_iff` (the one shell).
#[test]
fn r4_no_built_definitions() {
    check("R4", R4);
    let v = r4_violations(&census());
    assert!(v.is_empty(), "R4: {v:?}");
    let n: usize = R4.iter().map(|r| r.3).sum();
    assert_eq!(n, 16, "L3: 16 built `ProceduralBlock`");
}

/// The R4 rows of a census table outside the rule: any kind but `ProceduralBlock`, or one
/// in a fn that neither calls a synthesized-body entry nor is `desugar_event_iff`.
fn r4_violations(tab: &Table) -> Vec<String> {
    let mut v = Vec::new();
    for ((r, f, k), n) in tab {
        if !r.starts_with("R4:") {
            continue;
        }
        if r != "R4:ProceduralBlock" {
            v.push(format!("{r} {f} {k} {n}"));
            continue;
        }
        let synth = tab.keys().any(|(rr, ff, kk)| {
            ff == f
                && kk == k
                && (rr == "R4s:lower_synth_proc" || rr == "R4s:lower_synth_proc_inline")
        });
        let shell = f == "events.rs" && k == "desugar_event_iff" && *n == 1;
        if !synth && !shell {
            v.push(format!(
                "{r} {f} {k} {n}: not handed to a synthesized-body entry"
            ));
        }
    }
    v
}

/// H15f (fix S, L3): every struct field, tuple field, enum payload and type alias of this
/// crate that names a statement-bearing AST type — 24 today (17 owned, 7 references). A
/// statement or a routine stored in a field and lowered later is a door R1-R3 cannot see:
/// a new one fails here until its author says who fills it and who lowers it.
#[test]
fn h15f_the_statement_fields() {
    check_classed("H15f", &rows_of(&census(), "H15f"), H15F, &["OWNED", "REF"]);
    let n = |c: &str| H15F.iter().filter(|r| r.4 == c).map(|r| r.3).sum::<usize>();
    assert_eq!(
        (n("OWNED"), n("REF")),
        (18, 18),
        "L3: 18 owned, 18 references (§5.2 Q-SCOPEBIND B1-0: + RoutineRef's two ; Q-NAMERES S1: the ModuleMap alias is a struct of two fields, + 1 ; S5.4b: the binder's Branch, + 1 ; Q-TASKARGINST: Def, a borrowed definition of either kind, + 2 ; R10-68: the scan of a static task's calls, + 3 ; SvaRegs.keeps, + 1 owned)"
    );
}

#[test]
fn h1_the_append_points() {
    check("H1", H1);
}

#[test]
fn h1b_the_in_place_writers() {
    check("H1b", H1B);
}

#[test]
fn h7_the_geometry_constant_home() {
    check("H7", H7);
    // C3: every body root's enter (either form) has its exit in the same (file, fn)
    let tab = census();
    let bal = body_balance(&tab);
    assert!(bal.values().all(|&d| d == 0), "body enter / exit: {bal:?}");
    // C3: the recorder's file reads no context span
    let cs: Vec<_> = tab
        .keys()
        .filter(|(r, f, _)| r == "R7:cur_span" && f == "wext.rs")
        .collect();
    assert!(cs.is_empty(), "`cur_span` in wext.rs: {cs:?}");
}

/// H13 (§5.2 Q-WEXTPOS C2): each continuous append call's `at` argument as spelled, per
/// (file, fn) — PLAN O8's table, the positive set being the reader's two kinds.
#[test]
fn h13_the_row_positions() {
    check("H13", H13);
}

/// A census table against a (rule, file, fn, count, class, why) table: the census moved, or
/// a class out of `classes`.
fn check_classed(
    name: &str,
    got: &Table,
    rows: &[(&str, &str, &str, usize, &str, &str)],
    classes: &[&str],
) {
    let want: Table = rows
        .iter()
        .map(|&(r, f, k, n, _, _)| ((r.to_string(), f.to_string(), k.to_string()), n))
        .collect();
    if *got != want {
        let mut s = String::new();
        for ((r, f, k), n) in got {
            if want.get(&(r.clone(), f.clone(), k.clone())) != Some(n) {
                s.push_str(&format!("    got  {r} {f} {k} {n}\n"));
            }
        }
        for ((r, f, k), n) in &want {
            if got.get(&(r.clone(), f.clone(), k.clone())) != Some(n) {
                s.push_str(&format!("    want {r} {f} {k} {n}\n"));
            }
        }
        panic!("{name}: the census moved — say whose text each span is:\n{s}");
    }
    for &(r, f, k, _, c, _) in rows {
        assert!(classes.contains(&c), "{name} {r} {f} {k}: class `{c}`");
    }
}

/// Per node kind (the rule's second field), the summed count of a table, and of one class.
fn kind_counts(
    rows: &[(&str, &str, &str, usize, &str, &str)],
    class: Option<&str>,
) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for &(r, _, _, n, c, _) in rows {
        if class.is_none_or(|w| w == c) {
            *m.entry(r.split(':').nth(1).unwrap_or("").to_string())
                .or_default() += n;
        }
    }
    m
}

/// H15 (§5.2 Q-WEXTPOS fix F1 ; fix S): every construction in this crate of an
/// `ast::Stmt`, a connection or an instance node (an `Lvalue`, a `HierPath` and an
/// expression top are not censused: lens NB4), with its span field as spelled (premise
/// judge L2: 105 `Stmt`). A `Stmt` row's class is READ OFF its spelling (fix S: no hand class of what a
/// built statement can push): REWRITE for `*span` (28: the matched parsed statement's own
/// span, 4 fns), BUILT otherwise (77) ; a connection row keeps OWN / FROM / NONE.
#[test]
fn h15_the_node_constructions() {
    check_classed(
        "H15",
        &rows_of(&census(), "H15"),
        H15,
        &["OWN", "FROM", "NONE", "REWRITE", "BUILT"],
    );
    for &(r, f, k, _, c, _) in H15 {
        if let Some(sp) = r.strip_prefix("H15:Stmt:") {
            let want = if sp == "*span" { "REWRITE" } else { "BUILT" };
            assert_eq!(
                c, want,
                "H15 {r} {f} {k}: the class is read off the spelling"
            );
        } else {
            assert!(
                matches!(c, "OWN" | "FROM" | "NONE"),
                "H15 {r} {f} {k}: class `{c}`"
            );
        }
    }
    let stmt = |c: &str| -> usize {
        H15.iter()
            .filter(|x| x.0.starts_with("H15:Stmt:") && x.4 == c)
            .map(|x| x.3)
            .sum()
    };
    assert_eq!(
        (stmt("REWRITE"), stmt("BUILT")),
        (28, 76),
        "H15: 28 rewrites, 76 built (P1)"
    );
    let all = kind_counts(H15, None);
    assert_eq!(
        (
            all.get("Stmt"),
            all.get("PortConn"),
            all.get("ConnSite"),
            all.len()
        ),
        (Some(&104), Some(&1), Some(&3), 3),
        "H15 totals (L2)"
    );
}

/// H15v (§5.2 Q-WEXTPOS fix F1, P5 (i) and (ii)): the connection-span check is called once,
/// in `wire_ports` after an instance's port rows are pushed, and its two checks live in
/// `conn_span_violations` (each with a `#[should_panic]` unit in wext.rs's tests).
#[test]
fn h15v_the_assert_site() {
    check("H15v", H15V);
}

/// H15p (§5.2 Q-WEXTPOS fix F1, L1): the parser's constructions — 104 `Stmt`, of which the
/// 18 ANOTHER bodies V reads `None` on.
#[test]
fn h15p_the_parser_constructions() {
    check_classed(
        "H15p",
        &parser_census(),
        H15P,
        &[
            "OWN",
            "HOLDER",
            "FROM",
            "HOLDER+FROM",
            "OWN+HOLDER",
            "NOSTORE",
            "ITEM",
            "NOSPAN",
            "ANOTHER",
        ],
    );
    let all = kind_counts(H15P, None);
    assert_eq!(
        all.get("Stmt"),
        Some(&105),
        "H15p: 105 `Stmt` (L1: 104, and the `pkg::` exit of `parse_foreach`)"
    );
    let mut another: BTreeMap<&str, usize> = BTreeMap::new();
    for &(_, f, _, n, c, _) in H15P {
        if c == "ANOTHER" {
            *another.entry(f).or_default() += n;
        }
    }
    assert_eq!(
        another.into_iter().collect::<Vec<_>>(),
        vec![
            ("enums.rs", 2),
            ("type_param_shape.rs", 2),
            ("udp.rs", 10),
            ("udp_table.rs", 4)
        ],
        "H15p: the 18 ANOTHER (L1)"
    );
}

/// H11 (§5.2 Q-WEXTPOS C1): every in-place write of an `exprs` slot is the patch funnel's.
/// Also (premise judge round 1, line 3: A4's census widened to api.rs's three passes
/// after `run`): those passes and the three checks after `build_write_view` hold no H11 or
/// H1b token of their own — what this walker can see of "nothing patches after the view";
/// the order itself is the funnel's `debug_assert!` (a debug run only).
#[test]
fn h11_the_exprs_slot_writers() {
    check("H11", H11);
    let tab = census();
    let after = [
        "check_whole_net_multidriver",
        "check_whole_array_sole_writer",
        "check_var_cont_assign_sole_writer",
        "assert_block_local_inits_drained",
        "finish_assert_item_gate",
        "edge_backstop",
    ];
    let hit: Vec<_> = tab
        .keys()
        .filter(|(r, _, k)| {
            (r.starts_with("H11:") || r.starts_with("H1b:")) && after.contains(&k.as_str())
        })
        .collect();
    assert!(hit.is_empty(), "a writer after the view: {hit:?}");
    for f in after {
        assert!(
            census_fn_exists(f),
            "`{f}` is not a fn of elaborate/src any more: re-read A4's list"
        );
    }
}

/// H11b (§5.2 Q-WEXTPOS C1): the stand-down's two setters each have their one caller,
/// and the registered set has one insert, inside the registration.
#[test]
fn h11b_the_stand_down_setters() {
    check("H11b", H11B);
}

/// H11c (§5.2 Q-WEXTPOS C1, premise judge 1 line 5 of the row): every producer list's
/// add site, per (file, fn), with two hand-written columns — whether the node it records
/// is an `exprs` `Const` the end phase replaces, and whether it is registered. A new site
/// fails here until its author says both; a `Const` one must call
/// `register_provisional_const` in the same fn or say why not.
#[test]
fn h11c_the_producer_lists() {
    let rows: Vec<(&str, &str, &str, usize, &str)> = H11C
        .iter()
        .map(|&(r, f, k, n, _, _)| (r, f, k, n, ""))
        .collect();
    check("H11c", &rows);
    let tab = census();
    for &(r, f, k, _, konst, reg) in H11C {
        assert!(
            matches!(konst, "y" | "n" | "no slot"),
            "{r} {f} {k}: Const column `{konst}`"
        );
        assert!(!reg.is_empty(), "{r} {f} {k}: registered column empty");
        if konst == "y" && reg == "y" {
            let registers = tab.keys().any(|(rr, ff, kk)| {
                (rr == "H11b:register_provisional_const" || rr == "H11b:note_provisional")
                    && ff == f
                    && kk == k
            });
            assert!(registers, "{r} {f} {k}: says registered, calls no setter");
        }
        if konst == "y" && reg != "y" {
            assert!(
                reg.starts_with("no: "),
                "{r} {f} {k}: a Const not registered says why"
            );
        }
    }
}

/// Whether some fn of elaborate/src is named `name` (the census's own walk).
fn census_fn_exists(name: &str) -> bool {
    let root = workspace_root();
    files_in(&root, SRC).iter().any(|(_, src)| {
        let t = tokens(src);
        t.windows(2).any(|w| w[0].text == "fn" && w[1].text == name)
    })
}

#[test]
fn h8_the_declaration_fact_home() {
    check("H8", H8);
    // what the fact's host fns and wext.rs spell of `intro_kind` / `net_names`
    let tab = census();
    let hosts: Vec<(String, String)> = tab
        .keys()
        .filter(|(r, _, _)| r == "H8:record_decl_fact")
        .map(|(_, f, k)| (f.clone(), k.clone()))
        .collect();
    let got: Table = rows_of(&tab, "R8")
        .into_iter()
        .filter(|((_, f, k), _)| f == "wext.rs" || hosts.contains(&(f.clone(), k.clone())))
        .collect();
    let want = want(H8R);
    if got != want {
        let mut s = String::new();
        for ((r, f, k), n) in &got {
            s.push_str(&format!("    (\"{r}\", \"{f}\", \"{k}\", {n}, \"\"),\n"));
        }
        panic!("R8: the census moved.\n--- got ---\n{s}--- want ---\n{want:?}");
    }
}

#[test]
fn h9_the_via_interval_home() {
    check("H9", H9);
}

#[test]
fn h2_the_kernel_callers() {
    check("H2", H2);
}

#[test]
fn h3_built_once_read_by_nothing() {
    check("H3", H3);
    // `write_view` in the production source of every other crate: none.
    let root = workspace_root();
    let mut other: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).expect("crates") {
        let p = entry.expect("entry").path();
        let name = p.file_name().expect("name").to_string_lossy().to_string();
        if name == "elaborate" || !p.join("src").is_dir() {
            continue;
        }
        let files = files_in(&root, &format!("crates/{name}/src"));
        let test_only = cfg_test_module_files(&files);
        for (rel, src) in &files {
            if test_only.contains(rel) {
                continue;
            }
            for (r, k) in hits(src) {
                if r == "H3:write_view" {
                    other.push(format!("{rel} {k}"));
                }
            }
        }
    }
    assert!(
        other.is_empty(),
        "`write_view` read outside elaborate: {other:?}"
    );
}

/// The files a `#[cfg(test)] mod <name>;` declaration (other attributes may sit between,
/// none may carry `#[path]`) brings in — test code, as the walker skips an inline
/// `#[cfg(test)]` item: `<dir>/<name>.rs` beside a `mod.rs` / `lib.rs` / `main.rs`, else
/// `<file stem>/<name>.rs`.
fn cfg_test_module_files(files: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (rel, src) in files {
        let mut rest = src.as_str();
        while let Some(at) = rest.find("#[cfg(test)]") {
            rest = &rest[at + "#[cfg(test)]".len()..];
            let mut tail = rest.trim_start();
            let mut has_path = false;
            while tail.starts_with("#[") {
                let end = tail.find(']').map_or(tail.len(), |e| e + 1);
                has_path |= tail[..end].starts_with("#[path");
                tail = tail[end..].trim_start();
            }
            let Some(m) = tail.strip_prefix("mod ") else {
                continue;
            };
            let Some(semi) = m.find(';') else { continue };
            let name = m[..semi].trim();
            if has_path || name.contains(|c: char| !(c.is_alphanumeric() || c == '_')) {
                continue;
            }
            let (dir, file) = rel.rsplit_once('/').expect("a path under crates/");
            let base = if matches!(file, "mod.rs" | "lib.rs" | "main.rs") {
                dir.to_string()
            } else {
                format!("{dir}/{}", file.trim_end_matches(".rs"))
            };
            out.push(format!("{base}/{name}.rs"));
        }
    }
    out
}

#[test]
fn h4_the_identity_readers() {
    check("H4", H4);
}

#[test]
fn h5_who_decides_a_writer_from_a_statement() {
    check("H5", H5);
}

#[test]
fn h6_the_write_shape_producers() {
    check("H6", H6);
    let n: usize = H6
        .iter()
        .filter(|r| r.0 == "H6:LvalChunk")
        .map(|r| r.3)
        .sum();
    assert_eq!(n, 43, "premise judge 1 K1: 43 `LvalChunk` constructions");
    let c: usize = H6
        .iter()
        .filter(|r| r.0 == "H6:ContAssign")
        .map(|r| r.3)
        .sum();
    assert_eq!(
        c, 9,
        "premise judge 1 K1: 8 `ContAssign` constructions, and `disable_net`"
    );
}

/// Each rule fires on its planted shape, on a real site spelled back into another fn, and
/// not on a comment, a `#[cfg(test)]` item or the neighbouring shape it must not count.
#[test]
fn walker_controls() {
    // the cross-crate `write_view` scan skips a `#[cfg(test)] mod x;` file, not a plain `mod x;`
    let fs = vec![
        (
            "crates/c/src/a/mod.rs".to_string(),
            "#[cfg(test)]\nmod t;\nmod p;\n#[cfg(test)]\n#[path = \"../q.rs\"]\nmod q;".to_string(),
        ),
        (
            "crates/c/src/b.rs".to_string(),
            "#[cfg(test)]\n#[allow(x)]\nmod u;".to_string(),
        ),
    ];
    assert_eq!(
        cfg_test_module_files(&fs),
        vec![
            "crates/c/src/a/t.rs".to_string(),
            "crates/c/src/b/u.rs".to_string()
        ],
        "cfg(test) module files"
    );
    // H1
    let h1 = "impl E { fn f(&mut self) { self.stmts.push(s); self.cont_assigns.push(c); x.processes.push(p); } }";
    assert_eq!(count("H1", h1), 3, "H1 planted");
    assert_eq!(
        count("H1", "// self.stmts.push(s);\nfn f() {}"),
        0,
        "H1 comment"
    );
    assert_eq!(
        count(
            "H1",
            "#[cfg(test)]\nfn t(&mut self) { self.stmts.push(s); }"
        ),
        0,
        "H1 cfg(test)"
    );
    let back = hits("impl E { fn g(&mut self, s: ir::Stmt) { self.stmts.push(s); } }");
    assert_eq!(
        back,
        vec![("H1:stmts".to_string(), "g".to_string())],
        "H1 real site (stmt_flow.rs push_stmt) spelled back in g"
    );
    // H1b
    assert_eq!(
        count("H1b", "fn f(&mut self) { let a = &mut self.stmts; }"),
        1,
        "H1b &mut"
    );
    assert_eq!(
        count(
            "H1b",
            "fn f(&mut self) { self.cont_assigns.retain(|_| true); }"
        ),
        1,
        "H1b verb"
    );
    assert_eq!(
        count("H1b", "fn f(&mut self) { self.stmts[i] = s; }"),
        1,
        "H1b index="
    );
    assert_eq!(
        count(
            "H1b",
            "fn f(&mut self) { self.stmts[i].lhs.chunks[0].net = n; }"
        ),
        1,
        "H1b index= deep"
    );
    assert_eq!(
        count("H1b", "fn f(&self) { let a = self.stmts[i].clone(); }"),
        0,
        "H1b read"
    );
    assert_eq!(
        count("H1b", "fn f(&self) { if self.stmts[i] == s {} }"),
        0,
        "H1b compare"
    );
    assert_eq!(
        count("H1b", "fn f(&self) { let n = &mut self.stmts.len(); }"),
        0,
        "H1b &mut of a call"
    );
    let back = hits("impl E { fn g(&mut self) { for s in &mut self.stmts { s.x(); } } }");
    assert_eq!(
        back,
        vec![("H1b:stmts:&mut".to_string(), "g".to_string())],
        "H1b real site (hier_defer/write.rs) spelled back"
    );
    // H2
    assert_eq!(
        count("H2", "fn f() { ir::const_chunk_written_bits(ctx, c, w); }"),
        1,
        "H2 planted"
    );
    assert_eq!(
        count("H2", "pub fn const_chunk_written_bits(c: u32) {}"),
        0,
        "H2 definition"
    );
    // H3
    assert_eq!(
        count("H3", "fn f(&mut self) { self.build_write_view(); }"),
        1,
        "H3 build_write_view"
    );
    assert_eq!(
        count("H3", "fn f(&mut self) { let v = build_view(&s); }"),
        1,
        "H3 build_view"
    );
    assert_eq!(
        count("H3", "fn f(&self) { let w = &self.wext; }"),
        1,
        "H3 .wext"
    );
    assert_eq!(
        count("H3", "fn f(sc: &S) { sc.write_view.writes.len(); }"),
        1,
        "H3 write_view read"
    );
    assert_eq!(
        count("H3", "fn f(&self) { self.wext_x(); }"),
        0,
        "H3 another name"
    );
    // H4
    assert_eq!(
        count(
            "H4",
            "fn f(&self) { if self.proc_idents[p].kind == \"always_comb\" {} }"
        ),
        1,
        "H4 planted"
    );
    // H5
    assert_eq!(
        count(
            "H5",
            "fn f(s: &ir::Stmt) { match s { ir::Stmt::BlockingAssign { lhs, .. } => {} _ => {} } }"
        ),
        1,
        "H5 match arm"
    );
    assert_eq!(
        count(
            "H5",
            "fn f(s: &ir::Stmt) { if let ir::Stmt::Force { lhs, .. } = s {} }"
        ),
        1,
        "H5 if let"
    );
    assert_eq!(
        count(
            "H5",
            "fn f(s: &ir::Stmt) -> bool { matches!(s, ir::Stmt::Release { .. }) }"
        ),
        1,
        "H5 matches!"
    );
    assert_eq!(count("H5", "fn f(s: Option<&ir::Stmt>) { match s { Some(ir::Stmt::NonblockingAssign { lhs, .. }) => {} _ => {} } }"), 1, "H5 Some(..) =>");
    assert_eq!(
        count(
            "H5",
            "fn f(&mut self) { self.push_stmt(ir::Stmt::BlockingAssign { lhs, rhs }); }"
        ),
        0,
        "H5 construction"
    );
    assert_eq!(
        count(
            "H5",
            "fn f(s: &ast::Stmt) { match s { ast::Stmt::Force { rhs, .. } => {} _ => {} } }"
        ),
        0,
        "H5 an AST statement"
    );
    assert_eq!(
        count("H5", "fn f(s: &ir::Stmt) { let l = stmt_lvalue(s); }"),
        1,
        "H5 stmt_lvalue call"
    );
    // H6
    let h6 = "fn f() { let v = vec![ir::LvalChunk { net, word: None, offset: None, width: None, kind }]; }";
    assert_eq!(count("H6", h6), 1, "H6 inside vec![..]");
    assert_eq!(
        count("H6", "fn f(n: u32) -> ir::LvalChunk { whole(n) }"),
        0,
        "H6 return type"
    );
    assert_eq!(
        count("H6", "pub struct LvalChunk { pub net: u32 }"),
        0,
        "H6 the struct item"
    );
    assert_eq!(
        count(
            "H6",
            "fn f() { let c = ir::ContAssign { lhs, rhs, delay: None }; }"
        ),
        1,
        "H6 ContAssign"
    );
    // H2:at
    assert_eq!(
        count(
            "H2",
            "fn f() { let e = ir::chunk_written_bits_at(ctx, c, off, w); }"
        ),
        1,
        "H2:at planted"
    );
    // H7
    let h7 = "fn f(&mut self) { self.record_geom(off, &geo); self.carry_geom(o, b, 3); self.wext_rec.geom.insert(1, 2); }";
    assert_eq!(count("H7", h7), 3, "H7 planted");
    assert_eq!(
        count(
            "H7",
            "fn record_geom(&mut self) {} fn g(&self) { self.wext_rec(); }"
        ),
        0,
        "H7 definition / a call"
    );
    let back = hits("impl E { fn g(&mut self) { self.record_geom(off, &geo); off } }");
    assert_eq!(
        back,
        vec![("H7:record_geom".to_string(), "g".to_string())],
        "H7 real site (array_geom.rs flatten_word) spelled back"
    );
    // H7 (C2): the row position's writer call, not its definition
    assert_eq!(
        count(
            "H7",
            "fn record_row_at(&mut self) {} fn f(&mut self) { self.record_row_at(at); }"
        ),
        1,
        "H7 record_row_at planted call, definition skipped"
    );
    assert_eq!(
        hits("impl E { fn push_cont_assign(&mut self) { self.cont_assigns.push(ca); self.record_row_at(at); } }"),
        vec![
            ("H1:cont_assigns".to_string(), "push_cont_assign".to_string()),
            ("H7:record_row_at".to_string(), "push_cont_assign".to_string())
        ],
        "H7 real site (proc_ident.rs push_cont_assign) spelled back"
    );
    // H13: PLAN §6's four planted spellings each move the table ; a definition is not a call
    let h13 = |src: &str| -> Vec<String> {
        hits(src)
            .into_iter()
            .filter(|(r, _)| r.starts_with("H13:"))
            .map(|(r, k)| format!("{r}@{k}"))
            .collect()
    };
    assert_eq!(
        h13("impl E { fn elaborate_cont_assign(&mut self) { self.push_cont_assign(ir::ContAssign { lhs, rhs: rhs_id, delay }, \"assign\", Some(ca.span), Some(ca.span)); } }"),
        vec!["H13:push_cont_assign:Some(ca.span)@elaborate_cont_assign".to_string()],
        "H13 planted: netdecl back to the statement's span"
    );
    assert_eq!(
        h13("impl E { fn wire_ports(&mut self) { self.push_cont_assign_port(ir::ContAssign { lhs, rhs, delay: None }, Some(module.name.span),); } }"),
        vec!["H13:push_cont_assign_port:Some(module.name.span)@wire_ports".to_string()],
        "H13 planted: a port site given the child module's name (trailing comma)"
    );
    assert_eq!(
        h13("impl E { fn t0_pulse_net(&mut self) { self.push_cont_assign(ca, T0_PULSE_KIND, None, Some(e.span)); } }"),
        vec!["H13:push_cont_assign:Some(e.span)@t0_pulse_net".to_string()],
        "H13 planted: a None site given a span"
    );
    assert_eq!(
        h13("impl E { fn elaborate_cont_assign(&mut self) { let at = Some(ca.span); self.push_cont_assign(ca, \"assign\", Some(ca.span), at); } }"),
        vec!["H13:push_cont_assign:at@elaborate_cont_assign".to_string()],
        "H13 planted: the span bound to a local first (J3 line 10)"
    );
    assert_eq!(
        h13("impl E { fn push_cont_assign(&mut self, ca: C, kind: &str, span: S, at: S) {} fn push_cont_assign_port(&mut self) { self.push_cont_assign(ca, \"port\", span, span); } }"),
        vec!["H13:push_cont_assign:span@push_cont_assign_port".to_string()],
        "H13 real site (proc_ident.rs push_cont_assign_port) spelled back ; the definition skipped"
    );
    // H8
    let h8 = "fn f(&mut self) { self.elaborate_netvar_decl(d, a, wext::DeclScope::Module); \
              self.record_decl_fact(n, Some(DeclSite::NonAnsiPort), k, dr, false); }";
    assert_eq!(count("H8", h8), 3, "H8 planted: scope, site, writer");
    assert_eq!(
        count(
            "R8",
            "fn f(&self) { self.intro_kind.get(&n); let _ = &sc.net_names; }"
        ),
        2,
        "R8 planted reads"
    );
    assert_eq!(
        count("H8", "// self.record_decl_fact(n, s, k, d, t);\nfn f() {}"),
        0,
        "H8 comment"
    );
    let back = hits(
        "impl E { fn g(&mut self) { self.elaborate_netvar_decl(d, i, false, true, wext::DeclScope::BlockLocal); } }",
    );
    assert_eq!(
        back,
        vec![("H8:DeclScope::BlockLocal".to_string(), "g".to_string())],
        "H8 real site (block_local/hoist.rs) spelled back"
    );
    // H9
    let h9 = "fn f(&mut self) { let v0 = self.stmts.len(); self.record_via(wext::Via::TaskInline, v0); }";
    assert_eq!(count("H9", h9), 2, "H9 planted: writer, value");
    assert_eq!(
        count(
            "H9",
            "#[cfg(test)]\nfn t(&mut self) { self.record_via(Via::DeferAction, 0); }"
        ),
        0,
        "H9 cfg(test)"
    );
    // MUT (Q-WEXTPOS C1): the widened verbs and the whole-field assignment, on an H1b array
    assert_eq!(
        count(
            "H1b",
            "fn f(&mut self) { self.stmts.splice(0..0, v); self.funcs.split_at_mut(2); self.stmts = Vec::new(); }"
        ),
        3,
        "MUT planted: splice, split_at_mut, `. <arr> =`"
    );
    assert_eq!(
        count(
            "H1b",
            "fn f(&self) -> bool { self.stmts == v || self.stmts.len() > 0 }"
        ),
        0,
        "MUT: a compare and a read"
    );
    let back = hits(
        "impl E { fn g(&mut self) { if let Some(b) = self.func_blocks.get_mut(rb) { b.stmts.splice(0..0, u); } } }",
    );
    assert_eq!(
        back,
        vec![
            ("H1b:func_blocks:get_mut".to_string(), "g".to_string()),
            ("H1b:stmts:splice".to_string(), "g".to_string())
        ],
        "MUT real site (hier_defer/func_call.rs install_deferred_hier_call) spelled back"
    );
    // H11: PLAN §6's planted raw slot write in `resolve_deferred_hier`, each writer shape,
    // the read set's map apart, and what is not a write
    assert_eq!(
        hits("impl E { fn resolve_deferred_hier(&mut self) { self.exprs[d.eid as usize] = m; } }"),
        vec![(
            "H11:exprs:index=".to_string(),
            "resolve_deferred_hier".to_string()
        )],
        "H11 planted: a raw slot write beside the funnel"
    );
    let h11 = "fn f(&mut self) { self.exprs.split_at_mut(3); self.exprs = Vec::new(); \
               let a = std::mem::take(&mut self.exprs); self.exprs.iter_mut(); }";
    assert_eq!(
        count("H11", h11),
        4,
        "H11 planted: split_at_mut, `=`, &mut, iter_mut"
    );
    assert_eq!(
        hits(
            "fn f(&mut self) { self.exprs[i].clone_from(&e); self.exprs[a..b].swap(0, 1); \
              self.exprs[a..b].fill(z); self.exprs[a][b].copy_from_slice(&s); }"
        ),
        vec![
            ("H11:exprs:index.clone_from".to_string(), "f".to_string()),
            ("H11:exprs:index.swap".to_string(), "f".to_string()),
            ("H11:exprs:index.fill".to_string(), "f".to_string()),
            (
                "H11:exprs:index.copy_from_slice".to_string(),
                "f".to_string()
            )
        ],
        "H11 planted (lens N-S1): a writing verb after the index"
    );
    assert_eq!(
        hits("fn f(&mut self) { let a = self.exprs[i].clone(); let n = self.exprs[a..].iter().count(); \
              let l = self.exprs[a..b].len(); }"),
        Vec::<(String, String)>::new(),
        "H11 a reading verb after the index (the READ allow-list) is no row"
    );
    assert_eq!(
        hits("fn f(&mut self) { (self.exprs)[i] = e; (self.exprs).truncate(3); let y = (self.exprs)[i].clone(); }"),
        vec![
            ("H11:exprs:paren:index=".to_string(), "f".to_string()),
            ("H11:exprs:paren:truncate".to_string(), "f".to_string())
        ],
        "H11 planted (lens N-S1): the parenthesized receiver"
    );
    assert_eq!(
        hits("fn f(&mut self) { self.rs.exprs.insert(i, m); }"),
        vec![("H11:rs.exprs:insert".to_string(), "f".to_string())],
        "H11 the read set's map keyed apart"
    );
    assert_eq!(
        count(
            "H11",
            "fn f(&self) { if self.exprs[e] == x {} let a = &self.exprs[e]; self.exprs.len(); }\n\
             // self.exprs[e] = x;"
        ),
        0,
        "H11 a compare, a read, a length, a comment"
    );
    let back = hits(
        "impl E { fn g(&mut self, eid: u32, e: ir::Expr) { let slot = &mut self.exprs[eid as usize]; \
         self.wext_rec.note_patch(slot); *slot = e; } }",
    );
    assert_eq!(
        back,
        vec![
            ("H11:exprs:&mut".to_string(), "g".to_string()),
            ("H7:wext_rec".to_string(), "g".to_string()),
            ("H11b:note_patch".to_string(), "g".to_string())
        ],
        "H11 real site (wext.rs patch_expr) spelled back"
    );
    // H11b: a second registration caller, the set's insert spelled raw again, a definition
    let h11b = "impl E { fn lower_bits_fold(&mut self) { self.undecided_placeholders.insert(eid); } \
                fn h(&mut self) { self.register_provisional_const(e); self.wext_rec.note_provisional(); } }";
    let got: Vec<(String, String)> = hits(h11b)
        .into_iter()
        .filter(|(r, _)| r.starts_with("H11b:"))
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "H11b:undecided_placeholders.insert".to_string(),
                "lower_bits_fold".to_string()
            ),
            (
                "H11b:register_provisional_const".to_string(),
                "h".to_string()
            ),
            ("H11b:note_provisional".to_string(), "h".to_string())
        ],
        "H11b planted"
    );
    assert_eq!(
        count(
            "H11b",
            "fn note_patch(&mut self, old: &ir::Expr) {} fn register_provisional_const(&mut self) {}"
        ),
        0,
        "H11b definitions"
    );
    // H11c: PLAN §6's planted new producer, the receiver shapes, and what is not an add
    assert_eq!(
        hits("impl E { fn lower_x(&mut self) { self.deferred_new.push(x); } }"),
        vec![("H11c:deferred_new:push".to_string(), "lower_x".to_string())],
        "H11c planted: an unlisted producer"
    );
    assert_eq!(
        count(
            "H11c",
            "fn f(&mut self) { self.foo_placeholders.insert(e); self.pending_q.entry(k); self.late_v.extend(w); }"
        ),
        3,
        "H11c receiver shapes"
    );
    assert_eq!(
        count(
            "H11c",
            "fn f(&mut self) { self.pending_q.0.entry(k); self.pending_r.0.insert(k, v); self.pending_s.push_here(&l, x); }"
        ),
        3,
        "H11c a newtype's inner map and the scope-keyed add (§5.2 Q-LEXSCOPE LS3b-2)"
    );
    assert_eq!(
        count(
            "H11c",
            "fn f(&mut self) { self.pending_q.0.len(); self.pending_r.0 .get(k); }"
        ),
        0,
        "H11c a newtype's inner map read"
    );
    assert_eq!(
        count(
            "H11c",
            "fn f(&mut self) { self.deferred_hier.len(); self.pending_y.drain(..); self.deferredx.push(x); }"
        ),
        0,
        "H11c a read, a removal, another name"
    );
    let back = hits(
        "impl E { fn g(&mut self) { let eid = self.int_result_expr(32); self.register_provisional_const(eid); \
         self.deferred_hier_bits.push(d); } }",
    );
    assert_eq!(
        back,
        vec![
            (
                "H11b:register_provisional_const".to_string(),
                "g".to_string()
            ),
            ("H11c:deferred_hier_bits:push".to_string(), "g".to_string())
        ],
        "H11c real site (expr_special.rs lower_bits_fold) spelled back"
    );
    // H7 (Q-WEXTPOS C3): the statement recorder's argument, the mask, the floors
    let h7c3 = |src: &str| -> Vec<String> {
        hits(src)
            .into_iter()
            .filter(|(r, _)| r.starts_with("H7:") || r.starts_with("R7:"))
            .map(|(r, k)| format!("{r}@{k}"))
            .collect()
    };
    assert_eq!(
        h7c3("impl E { fn lower_stmt(&mut self, b: &mut B, s: &ast::Stmt) { let w = self.stmts.len(); self.record_stmt_at(self.cur_span.unwrap(), w); } }"),
        vec![
            "H7:record_stmt_at:self.cur_span.unwrap()@lower_stmt".to_string(),
            "R7:cur_span@lower_stmt".to_string()
        ],
        "H7 planted: the recorder given the context's span (PLAN §6) moves the row ; `cur_span` seen"
    );
    assert_eq!(
        h7c3("impl E { fn lower_stmt_entry(&mut self, b: &mut B, s: &ast::Stmt, record: bool) { let wext_start = self.stmts.len(); if record { self.record_stmt_at(s.span(), wext_start); } } \
              fn record_stmt_at(&mut self, sp: ast::Span, start: usize) {} }"),
        vec!["H7:record_stmt_at:s.span()@lower_stmt_entry".to_string()],
        "H7 real site (stmt_main.rs lower_stmt_entry) spelled back ; the definition skipped"
    );
    assert_eq!(
        h7c3("impl E { fn lower_synth_proc(&mut self, pb: &P) -> ir::Process { let proc = self.lower_proc_block(pb, false); proc } }"),
        Vec::<String>::new(),
        "H7 planted: lower_synth_proc unmasked (PLAN §6) loses its `wext_unlocated` row"
    );
    assert_eq!(
        h7c3("impl E { fn lower_synth_proc(&mut self, pb: &P) -> ir::Process { let proc = self.wext_unlocated(|s| s.lower_proc_block(pb, false)); proc } \
              fn wext_unlocated<R>(&mut self, f: F) -> R { f(self) } }"),
        vec!["H7:wext_unlocated@lower_synth_proc".to_string()],
        "H7 real site (proc_ident.rs lower_synth_proc) spelled back ; the definition skipped"
    );
    assert_eq!(
        count("R7", "// self.cur_span\nfn f() {}"),
        0,
        "R7 a comment"
    );
    let unbal = table_of(
        "frames_body.rs",
        "impl E { fn g(&mut self) { let t = self.wext_body_enter(f.span); } fn h(&mut self) { let t = s.wext_body_enter_keep(p.span); s.wext_body_exit(t); } }",
    );
    let bal = body_balance(&unbal);
    assert_eq!(
        bal.get(&("frames_body.rs".to_string(), "g".to_string())),
        Some(&1),
        "H7 planted: a body root entered and never left"
    );
    assert_eq!(
        bal.get(&("frames_body.rs".to_string(), "h".to_string())),
        Some(&0),
        "H7 a keep-form root with its exit balances"
    );
    assert_eq!(
        h7c3("impl E { fn lower_proc_block(&mut self, p: &P) { let t = self.wext_body_enter_keep(p.body.span()); self.wext_body_exit(t); } }"),
        vec![
            "H7:wext_body_enter_keep:p.body.span()@lower_proc_block".to_string(),
            "H7:wext_body_exit@lower_proc_block".to_string()
        ],
        "H7 planted (fix F1, m9c / L8): a body root given the BODY's span, not the item's, moves the row"
    );
    assert_eq!(
        h7c3("impl E { fn inline_task_body(&mut self, b: &mut B, body: &ast::Stmt) { self.wext_located(|s| { s.lower_parsed(b, body); }); } }"),
        vec!["H7:wext_located@inline_task_body".to_string()],
        "H7 real site (inline_task.rs inline_task_body, a callee entry) spelled back"
    );
    // H15 / H15p (fix F1): constructions, not patterns ; aliases resolved per file / fn
    let h15 = |src: &str| -> Vec<String> {
        hits(src)
            .into_iter()
            .filter(|(r, _)| r.starts_with("H15:"))
            .map(|(r, k)| format!("{r}@{k}"))
            .collect()
    };
    assert_eq!(
        h15("impl P { fn g(&mut self) { let f = |sp: Span| Stmt::Null(sp); body.push(f(s)); } }"),
        vec!["H15:Stmt:sp@g".to_string()],
        "H15p planted (L1): a construction after a closure head is counted (fails the table)"
    );
    assert_eq!(
        h15("use hdl_ast::Sequence as S;\nimpl E { fn g(&mut self) { let q = S::Repeat { span: sp, n: 1 }; } }"),
        Vec::<String>::new(),
        "H15 planted (L2): `S::Repeat {{` under `use ast::Sequence as S` is not a statement"
    );
    assert_eq!(
        h15("use hdl_ast::Stmt as S;\nimpl E { fn g(&mut self) { let q = S::Null(sp); } fn h(&mut self) { let r = Sequence::Repeat { span: sp }; } }"),
        vec!["H15:Stmt:sp@g".to_string()],
        "H15 an alias of `Stmt` counts ; another enum's variant does not"
    );
    assert_eq!(
        h15("impl E { fn wire(&mut self) { let a = ast::PortConn { name: n, expr: e, span: *span }; \
             let b = ast::PortConn { name: m, expr: f, span: item.span }; let c = ConnSite { span: Some(item.span), e }; } }"),
        vec![
            "H15:PortConn:*span@wire".to_string(),
            "H15:PortConn:item.span@wire".to_string(),
            "H15:ConnSite:Some(item.span)@wire".to_string()
        ],
        "H15 planted: a second `PortConn {{` and `ConnSite {{ span: Some(item.span) }}` are rows"
    );
    assert_eq!(
        h15("impl E { fn m(&mut self, s: &Stmt) { match s { Stmt::Null(sp) => {} Stmt::If { span, .. } | Stmt::Case { span, .. } => {} } \
             if let ast::Stmt::Block { span, .. } = s {} let ok = matches!(s, Stmt::Error(_)); \
             match (a, b) { (Stmt::Null(x), ConnSite { span, .. }) => {} } let i = ir::Stmt::Nop { span }; } \
             fn n(&self) -> ast::PortConn { todo!() } }\nstruct PortConn { span: Span }\nimpl PortConn { fn f() {} }"),
        Vec::<String>::new(),
        "H15: patterns (match arms, `|`, `if let`, `matches!`, a tuple of patterns), an `ir` path, a return type, an item are not constructions"
    );
    assert_eq!(
        h15("impl E { fn k(&mut self) { let v = vec![Stmt::Null(a), Stmt::Blocking { lhs: l, rhs: r, span }]; \
             f(Stmt::Return { value: None, span: s.span() }, x); let u = Stmt::If { span: sp, ..base }; } }"),
        vec![
            "H15:Stmt:a@k".to_string(),
            "H15:Stmt:span@k".to_string(),
            "H15:Stmt:s.span()@k".to_string(),
            "H15:Stmt:sp@k".to_string()
        ],
        "H15: constructions inside a vec and an argument list, the shorthand, a call, a functional update"
    );
    // H14 (Q-WEXTPOS C3 ; fix S): every call of the three entries, any receiver, keyed
    // `:masked` inside a mask group
    let h14 = |src: &str| -> Vec<String> {
        hits(src)
            .into_iter()
            .filter(|(r, _)| r.starts_with("H14:"))
            .map(|(r, k)| format!("{r}@{k}"))
            .collect()
    };
    assert_eq!(
        h14("impl E { fn hoist_rhs_only(&mut self) { self.wext_unlocated(|s| s.lower_stmt(b, &synth)); self.lower_parsed(b, &x); } }"),
        vec![
            "H14:lower_stmt:masked@hoist_rhs_only".to_string(),
            "H14:lower_parsed@hoist_rhs_only".to_string()
        ],
        "H14 planted: a call put back inside a mask group is a `:masked` row ; a recording call added to a builder is a row there"
    );
    assert_eq!(
        h14("impl E { fn new_lowering(&mut self) { e.lower_parsed(b, x); } }"),
        vec!["H14:lower_parsed@new_lowering".to_string()],
        "H14 planted: an unlisted new recording call, another receiver (premise judge 3 line 10)"
    );
    assert_eq!(
        h14("impl E { fn f(&mut self) { self.wext_unlocated(|s| s.foo()); self.lower_stmt(b, x); self.lower_stmt_inner(b, x); self.lower_stmt_entry(b, x, true); } \
             fn lower_stmt(&mut self) {} }\n// self.lower_parsed(b, x);"),
        vec!["H14:lower_stmt@f".to_string()],
        "H14: masked only inside the mask's argument group ; another name, a definition, a comment not counted"
    );
    assert_eq!(
        h14("impl E { fn emit_static_decl_inits(&mut self) { self.lower_stmt(b, &stmt); } \
             fn lower_proc_block(&mut self) { if d.is_some() { self.lower_shell(&mut b, &p.body); } else { self.lower_parsed(&mut b, &p.body); } } }"),
        vec![
            "H14:lower_stmt@emit_static_decl_inits".to_string(),
            "H14:lower_shell@lower_proc_block".to_string(),
            "H14:lower_parsed@lower_proc_block".to_string()
        ],
        "H14 real sites (frames_static_init.rs emit_static_decl_inits, stmt_flow.rs lower_proc_block) spelled back"
    );
    // H14 / P2: the process root zeroing the mask (PLAN's original V6 at stmt_flow.rs:471)
    let zero = table_of(
        "stmt_flow.rs",
        "impl E { fn lower_proc_block(&mut self) { let mut b = B::new(); let t = self.wext_body_enter(p.span); self.lower_parsed(&mut b, &p.body); self.wext_body_exit(t); } }",
    );
    assert_eq!(
        floor_rule(&zero),
        vec![
            "lower_proc_block zeroes the mask (wext_body_enter)".to_string(),
            "lower_proc_block has no keep-form body root".to_string()
        ],
        "H14 / P2 planted: the process root's floor zeroes the mask"
    );
    let keep = table_of(
        "stmt_flow.rs",
        "impl E { fn lower_proc_block(&mut self) { let mut b = B::new(); let t = self.wext_body_enter_keep(p.span); self.lower_parsed(&mut b, &p.body); self.wext_body_exit(t); } }",
    );
    assert!(
        floor_rule(&keep).is_empty(),
        "H14 / P2 real site (stmt_flow.rs lower_proc_block) spelled back"
    );
}

/// R1-R4 and H15f (§5.2 Q-WEXTPOS fix S): each planted control fails its rule, added to
/// the crate's own facts as one more file (the crate alone: no violation) ; c8 spells real
/// sites back and fails nothing. c1-c8 are PLAN §2's, c9-c11 the premise judge's L1-L3.
#[test]
fn rule_of_entry_controls() {
    let (base, structs) = tree_facts();
    let run = |src: &str| -> Vec<String> {
        let mut facts = base.clone();
        let (m, st) = fn_facts(src);
        for (k, v) in m {
            facts.insert(("planted.rs".to_string(), k), v);
        }
        let mut all = structs.clone();
        all.extend(st);
        flow_violations(&flow_of(facts, &all))
    };
    let only = |v: Vec<String>, rule: &str, what: &str| {
        assert!(
            !v.is_empty() && v.iter().all(|x| x.starts_with(rule)),
            "{what}: {v:?}"
        );
    };
    assert!(run("").is_empty(), "the crate alone");
    only(
        run("impl E { fn planted_c1(&mut self, b: &mut B, ctrl: &ast::Sensitivity, guard: ast::Expr) { let gspan = guard.span; \
             let wait = ast::Stmt::EventCtrl { ctrl: c, body: None, span: gspan }; \
             let w = ast::Stmt::While { cond: g, body: Box::new(wait), span: gspan }; self.lower_parsed(b, &w); } }"),
        "R1",
        "planted_c1 F3's shape: a built wait loop lowered by `lower_parsed`",
    );
    only(
        run("impl E { fn planted_c2(&mut self, b: &mut B, s: &ast::Stmt) { let mk = |sp: Span| ast::Stmt::Null(sp); \
             let n = mk(s.span()); self.lower_parsed(b, &n); } }"),
        "R1",
        "planted_c2 a construction behind a closure head in a recording fn",
    );
    only(
        run("use hdl_ast::Stmt as S;\nimpl E { fn planted_c3(&mut self, b: &mut B, s: &ast::Stmt) { \
             let n = S::Block { label: None, decls: vec![], stmts: vec![], span: x }; self.lower_parsed(b, &n); } }"),
        "R1",
        "planted_c3 the alias form in a recording fn",
    );
    only(
        run("impl E { fn planted_mk_c4(&self, sp: Span) -> ast::Stmt { ast::Stmt::Null(sp) } \
             fn planted_c4(&mut self, b: &mut B, sp: Span) { let n = self.planted_mk_c4(sp); self.lower_parsed(b, &n); } }"),
        "R2",
        "planted_c4 a recording fn naming a new exporter (`-> ast::Stmt`)",
    );
    only(
        run("impl E { fn planted_mk_c5(&self, out: &mut Vec<ast::Stmt>, sp: Span) { out.push(ast::Stmt::Null(sp)); } \
             fn planted_c5(&mut self, b: &mut B, sp: Span) { let mut v = Vec::new(); self.planted_mk_c5(&mut v, sp); for n in &v { self.lower_parsed(b, n); } } }"),
        "R2",
        "planted_c5 the same through `& mut Vec<ast::Stmt>`",
    );
    only(
        run("impl E { fn planted_c6(&mut self, b: &mut B, s: &ast::Stmt) { self.lower_shell(b, s); } }"),
        "R3",
        "planted_c6 a second `lower_shell (`",
    );
    only(
        run("impl E { fn planted_rw_c7(&mut self, b: &mut B, s: &ast::Stmt) { if let ast::Stmt::Expr { expr, span } = s { \
             let n = ast::Stmt::Expr { expr: e2, span: *span }; self.lower_stmt(b, &n); } } }"),
        "R3",
        "c7 a `*span` construction beside a lowering call",
    );
    assert_eq!(
        run("impl E { fn planted_c8_wait(&mut self, b: &mut B, ctrl: &ast::Sensitivity, guard: ast::Expr) { let gspan = guard.span; \
             let w = ast::Stmt::Block { label: None, decls: Vec::new(), stmts: vec![], span: gspan }; self.lower_stmt(b, &w); } \
             fn planted_c8_arm(&mut self, b: &mut B, s: &ast::Stmt) { if let Some(r) = self.hoist_stmt_top(b, s) { self.lower_stmt_inner(b, &r); return; } \
             if let Some(g) = self.event_iff_guard(c) { self.planted_c8_wait(b, c, g); if let Some(body) = body { self.lower_parsed(b, body); } } } \
             fn planted_c8_flush(&mut self) { let mut v = Vec::new(); self.cov_set_bit_stmt(&mut v); let p = self.wext_unlocated(|s| s.lower_proc_block(&pb, false)); } }"),
        Vec::<String>::new(),
        "c8 real sites spelled back (stmt_main.rs's `iff` split and rewrite arm, a synthesized body's builder) fail nothing"
    );
    only(
        run("impl E { fn planted_fwd_c9(&mut self, b: &mut B, s: &ast::Stmt) { self.lower_while(b, c, s) } \
             fn planted_c9(&mut self, b: &mut B, sp: Span) { let n = ast::Stmt::Null(sp); self.planted_fwd_c9(b, &n); } }"),
        "R1",
        "planted_c9 (L1) a builder handing its statement to a forwarder with a statement parameter",
    );
    only(
        run("impl E { fn planted_sva_c10(&mut self, regs: &mut SvaRegs, sp: Span) { regs.nbas.push(ast::Stmt::Null(sp)); } \
             fn planted_c10(&mut self, b: &mut B, s: &ast::Stmt, sp: Span) { let mut r = SvaRegs::default(); self.planted_sva_c10(&mut r, sp); self.lower_parsed(b, s); } }"),
        "R2",
        "planted_c10 (L2) a recording fn naming an exporter through a struct with a statement field",
    );
    // planted_c11 (L3): R4 over the census plus a planted file
    let r4 = |src: &str| -> Vec<String> {
        let mut tab = census();
        tab.extend(table_of("planted.rs", src));
        r4_violations(&tab)
    };
    assert!(r4("").is_empty(), "R4: the crate alone");
    assert_eq!(
        r4("impl E { fn planted_c11(&mut self) { let t = ast::TaskDef { name: n, ports: vec![], body: b, span: sp }; self.task_table.insert(n, t); } }"),
        vec!["R4:TaskDef planted.rs planted_c11 1".to_string()],
        "planted_c11 (L3) a built `TaskDef` inserted into the task table"
    );
    assert_eq!(
        r4("impl E { fn planted_c11b(&mut self) { let it = ast::ModuleItem::Always(x); let p = ast::ProceduralBlock { kind: k, body: b, span: sp }; self.pending.push(p); } }"),
        vec![
            "R4:ModuleItem planted.rs planted_c11b 1".to_string(),
            "R4:ProceduralBlock planted.rs planted_c11b 1: not handed to a synthesized-body entry".to_string()
        ],
        "R4 planted: a built item ; a built process block not handed to a synthesized-body entry"
    );
    assert!(
        r4("impl E { fn planted_flush_c11(&mut self) { let pb = ast::ProceduralBlock { kind, body, span }; self.lower_synth_proc(&pb, \"x\"); } \
            fn m(&self, it: &ast::ModuleItem) -> bool { if let ast::ModuleItem::Always(p) = it { return true; } \
            let canon = |n: &str, f: &'a ast::ModuleDecl| -> &'a ast::ModuleDecl { f }; matches!(it, ast::GenItem::Item(_)) } \
            fn n(&self) -> ast::FunctionDef { todo!() } }\nstruct FunctionDef { a: u8 }")
        .is_empty(),
        "R4: a synthesized body's block (real site), patterns, a closure's reference return type, a return type, an item are not rows"
    );
    // H15f: the field census's shapes
    let h15f = |src: &str| -> Vec<String> {
        hits(src)
            .into_iter()
            .filter(|(r, _)| r.starts_with("H15f:"))
            .map(|(r, _)| r)
            .collect()
    };
    assert_eq!(
        h15f("struct A<'a> { pub(crate) m: BTreeMap<String, ast::FunctionDef>, n: u8, r: &'a ast::Stmt, i: ir::Stmt }\n\
              enum K { X(ast::GenItem), Y { s: Box<ast::Stmt> }, Z }\nstruct T(u8, Vec<ast::TaskDef>);\n\
              type L<'a> = &'a dyn Fn(&ast::Stmt) -> bool;\n#[cfg(test)]\nstruct U { s: ast::Stmt }\n// struct V { s: ast::Stmt }"),
        vec![
            "H15f:A.m:FunctionDef".to_string(),
            "H15f:A.r:Stmt".to_string(),
            "H15f:K::X.0:GenItem".to_string(),
            "H15f:K::Y.s:Stmt".to_string(),
            "H15f:T.1:TaskDef".to_string(),
            "H15f:L:Stmt".to_string()
        ],
        "H15f: a generic map, a reference, an enum payload (tuple, named), a tuple struct, a type alias ; an `ir` path, a test item, a comment not"
    );
}

/// H14 (§5.2 Q-WEXTPOS C3 ; fix S): (rule, file, fn, count, why) — every call of the three
/// statement entries, any receiver, per (file, fn): `lower_parsed` records a child of the
/// parsed statement or body its fn was handed, `lower_stmt` lowers a statement vita built
/// under THE MASK, `lower_shell` the one built shell. A drift table: the rule itself is
/// R1-R3, computed.
#[rustfmt::skip]
const H14: &[(&str, &str, &str, usize, &str)] = &[
    ("H14:lower_parsed", "case_inside.rs", "lower_case_inside_body", 2, "a `case inside` arm's parsed body"),
    ("H14:lower_parsed", "class_lower.rs", "lower_class_method_body", 1, "a class method's parsed body (under its floor)"),
    ("H14:lower_parsed", "dead_arm.rs", "lower_if_arm", 2, "an `if` arm's parsed body"),
    ("H14:lower_parsed", "frames_body.rs", "lower_frame_body_stmt", 2, "a frame's body (parsed, or the parser's `$enum_name$` body: V)"),
    ("H14:lower_parsed", "inline_task.rs", "inline_task_body", 2, "an inlined task's parsed body (callee entry, located again)"),
    ("H14:lower_parsed", "stmt_flow.rs", "lower_case", 2, "a `case` arm / default's parsed body"),
    ("H14:lower_parsed", "stmt_flow.rs", "lower_for", 3, "a `for` loop's parsed initializer, body and step"),
    ("H14:lower_parsed", "stmt_flow.rs", "lower_forever", 1, "a `forever` (or self-timed `always`) parsed body"),
    ("H14:lower_parsed", "stmt_flow.rs", "lower_proc_block", 1, "a procedural block's parsed body (under the process root's floor)"),
    ("H14:lower_parsed", "stmt_flow.rs", "lower_repeat", 2, "a `repeat` / `do while` parsed body"),
    ("H14:lower_parsed", "stmt_flow.rs", "lower_while", 1, "a `while` parsed body"),
    ("H14:lower_parsed", "stmt_main.rs", "lower_stmt_inner", 9, "a block's / `if`'s / wait's / fork's parsed children ; an `iff` wait's parsed body"),
    ("H14:lower_shell", "stmt_flow.rs", "lower_proc_block", 1, "the `always @(.. iff ..)` desugar's built `if (guard) <body>`: the one shell"),
    ("H14:lower_stmt", "cover.rs", "synth_cover_sample", 1, "a covergroup sampler's gated bitmap store"),
    ("H14:lower_stmt", "cover.rs", "synth_cover_sample_explicit", 2, "a covergroup's explicit sample statements"),
    ("H14:lower_stmt", "cover.rs", "synth_cross_sample", 1, "a cross's bitmap store"),
    ("H14:lower_stmt", "dynarr.rs", "dyn_blocking_special", 3, "a dyn-array capture temp, its clear and its element stores"),
    ("H14:lower_stmt", "dynarr.rs", "hoist_dyn_pattern_actuals", 1, "a dyn temp's element stores"),
    ("H14:lower_stmt", "events.rs", "lower_event_iff_wait", 1, "the in-body `iff` guard's wait loop `Block [wait, while (!g) wait]` (fix S)"),
    ("H14:lower_stmt", "events.rs", "lower_intra_event_assign", 1, "an intra-assignment event's built wait"),
    ("H14:lower_stmt", "events.rs", "lower_intra_event_nba", 1, "an intra-assignment event's built wait (NBA)"),
    ("H14:lower_stmt", "frames_body.rs", "emit_frame_local_inits", 2, "a frame local's built initializer / its pre-store"),
    ("H14:lower_stmt", "frames_body.rs", "emit_per_entry_block_inits", 3, "a block local's built re-initializer, clear and element stores"),
    ("H14:lower_stmt", "frames_call/emit.rs", "emit_frame_task_call", 1, "a frame call's built unpack into a local"),
    ("H14:lower_stmt", "frames_static_init.rs", "emit_static_decl_inits", 1, "a static local's built initializer"),
    ("H14:lower_stmt", "hoist/mod.rs", "hoist_dyn_formal_calls", 1, "a hoisted call's temporary"),
    ("H14:lower_stmt", "hoist/special.rs", "hoist_rhs_only", 1, "a hoisted rhs's temporary"),
];

/// R1-R3 (fix S): the REC set as computed (base: a call of `REC_CALLS` outside a mask ;
/// closed under L1). A drift list.
const REC_SET: &[&str] = &[
    "elaborate_gen_if",
    "elaborate_gen_item",
    "elaborate_gen_scoped",
    "elaborate_generate_scoped",
    "elaborate_iface_instances",
    "elaborate_instance",
    "elaborate_instance_array",
    "frame_scoped_pkg_routines",
    "inline_static_task",
    "inline_task_body",
    "lower_case",
    "lower_case_inside",
    "lower_case_inside_body",
    "lower_class_method_body",
    "lower_for",
    "lower_forever",
    "lower_frame_body_inner_lower_frame_func_body",
    "lower_frame_body_inner_lower_frame_task_body",
    "lower_frame_body_stmt",
    "lower_frame_func_body",
    "lower_frame_task_body",
    "lower_gen_module_item",
    "lower_if_arm",
    "lower_parsed",
    "lower_proc_block",
    "lower_repeat",
    "lower_shell",
    "lower_stmt_entry",
    "lower_stmt_inner",
    "lower_user_proc",
    "lower_while",
];

/// R2 (fix S): the EXPORTER set as computed (a builder or rewriter whose signature names
/// `Stmt` / `ProceduralBlock` after `->` or in a `& mut` parameter, or whose `& mut`
/// parameter is a crate struct with such a field: L2). A drift list.
const EXPORTERS: &[&str] = &[
    "abort_later",
    "cov_auto_sample_stmt",
    "cov_counter_then",
    "cov_set_bit_stmt",
    "desugar_event_iff",
    "dyn_decl_init_stmts",
    "hoist_stmt_general",
    "hoist_stmt_rhs_only",
    "hoist_stmt_top",
    "prop_expr_violation",
    "rewrite_sampled_stmt",
    "run_later",
    "seq_delay_reg",
    "sva_block_or_single",
    "sva_blocking",
    "sva_error_stmt",
    "sva_if",
    "sva_nb",
    "sva_nb_set",
    "sva_nba_1bit",
    "sva_prev_for",
    "synth_seq_pipeline",
];

/// R4 (fix S, L3): (rule, file, fn, count, why) — the built `ProceduralBlock`s.
#[rustfmt::skip]
const R4: &[(&str, &str, &str, usize, &str)] = &[
    ("R4:ProceduralBlock", "cover.rs", "register_cover_instance", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "cover_synth.rs", "materialize_one_cover", 2, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "events.rs", "desugar_event_iff", 1, "the `always @(.. iff ..)` desugar: the parsed block with its body wrapped in `if (guard)` (the one shell)"),
    ("R4:ProceduralBlock", "sva_check.rs", "materialize_one_sva", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_check.rs", "run_later", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_check.rs", "synth_local_var_assert", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_clocking.rs", "lower_clocking_blocks", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_clocking.rs", "synth_crossclock", 2, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_clocking.rs", "synth_multiclock", 2, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_liveness.rs", "synth_liveness", 2, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "sva_prop.rs", "synth_prop_expr", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
    ("R4:ProceduralBlock", "var_init.rs", "flush_pending_var_inits", 1, "a synthesized body, handed to `lower_synth_proc` (masked) in this fn"),
];

/// H15f (fix S, L3): (rule, file, fn, count, class, why) — the statement-bearing fields ;
/// class OWNED (the value is held) or REF (a borrow of one held elsewhere).
#[rustfmt::skip]
const H15F: &[(&str, &str, &str, usize, &str, &str)] = &[
    ("H15f:Book.autos:TaskDef", "auto_calls.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:ClassMethod.func:FunctionDef", "classes.rs", "-", 1, "OWNED", "a class method's parsed routine (classes.rs: a parsed clone)"),
    ("H15f:ClassMethod.task:TaskDef", "classes.rs", "-", 1, "OWNED", "a class method's parsed routine (classes.rs: a parsed clone)"),
    ("H15f:Elaborator.const_func_table:FunctionDef", "lib.rs", "-", 1, "OWNED", "the routine / interface tables: parsed definitions inserted (generate.rs, rtn_decl.rs, package.rs: parsed clones)"),
    ("H15f:Elaborator.func_table:FunctionDef", "lib.rs", "-", 1, "OWNED", "the routine / interface tables: parsed definitions inserted (generate.rs, rtn_decl.rs, package.rs: parsed clones)"),
    ("H15f:Elaborator.ifaces:ModuleDecl", "lib.rs", "-", 1, "OWNED", "the routine / interface tables: parsed definitions inserted (generate.rs, rtn_decl.rs, package.rs: parsed clones)"),
    ("H15f:Elaborator.pkg_funcs:FunctionDef", "lib.rs", "-", 1, "OWNED", "the routine / interface tables: parsed definitions inserted (generate.rs, rtn_decl.rs, package.rs: parsed clones)"),
    ("H15f:Elaborator.pkg_tasks:TaskDef", "lib.rs", "-", 1, "OWNED", "the routine / interface tables: parsed definitions inserted (generate.rs, rtn_decl.rs, package.rs: parsed clones)"),
    ("H15f:Elaborator.task_table:TaskDef", "lib.rs", "-", 1, "OWNED", "the routine / interface tables: parsed definitions inserted (generate.rs, rtn_decl.rs, package.rs: parsed clones)"),
    ("H15f:GenScope.items:GenItem", "gen_enum.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:Carrier.node:Stmt", "lexscope/body.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): §5.2 Q-LEXWALK's record borrows the parsed body (debug certifies only)"),
    ("H15f:Carrier.stmts:Stmt", "lexscope/body.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): §5.2 Q-LEXWALK's record borrows the parsed body (debug certifies only)"),
    ("H15f:Branch.items:GenItem", "lexscope/names.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): §5.2 Q-NAMERES S5.4b's binder reads a conditional generate's branches in the parsed unit (debug only), nothing is lowered from it"),
    ("H15f:HierBodyWriteCallee.def:FunctionDef", "expr_size_hier.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:Def::Func.0:FunctionDef", "lexscope/rtn.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): the walk of what a package's or `$unit`'s routine reaches borrows the filed definitions"),
    ("H15f:Def::Task.0:TaskDef", "lexscope/rtn.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): the walk of what a package's or `$unit`'s routine reaches borrows the filed definitions"),
    ("H15f:LoopRunsOnce:Stmt", "da/mod.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:ModuleFacts.body_write_funcs:FunctionDef", "expr_size_hier.rs", "-", 1, "OWNED", "a module's body-writing functions: parsed definitions"),
    ("H15f:Rtn::Func.0:FunctionDef", "auto_calls.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:Rtn::Task.0:TaskDef", "auto_calls.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    // Q-NAMERES S1: ModuleMap is a struct (by_name = the old alias's map ; order = the declaration order a record answer picks from)
    ("H15f:ModuleMap.by_name:ModuleDecl", "toplevel.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:ModuleMap.order:ModuleDecl", "toplevel.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:PendingSva.fail:Stmt", "sva_prop.rs", "-", 1, "OWNED", "an assertion's parsed action statement, lowered in a synthesized body (masked)"),
    ("H15f:PendingSva.pass:Stmt", "sva_prop.rs", "-", 1, "OWNED", "an assertion's parsed action statement, lowered in a synthesized body (masked)"),
    ("H15f:RoutineScope.const_func_table:FunctionDef", "iface_rtn_scope.rs", "-", 1, "OWNED", "a routine scope's tables: parsed definitions"),
    ("H15f:RoutineRef::Function.0:FunctionDef", "md_return.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): each_routine's walk and §5.2 Q-SCOPEBIND's C-ENUM list borrow the parsed definitions"),
    ("H15f:RoutineRef::Task.0:TaskDef", "md_return.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader): each_routine's walk and §5.2 Q-SCOPEBIND's C-ENUM list borrow the parsed definitions"),
    ("H15f:RoutineScope.func_table:FunctionDef", "iface_rtn_scope.rs", "-", 1, "OWNED", "a routine scope's tables: parsed definitions"),
    ("H15f:RoutineScope.task_table:TaskDef", "iface_rtn_scope.rs", "-", 1, "OWNED", "a routine scope's tables: parsed definitions"),
    ("H15f:RoutineView.body:Stmt", "block_local/timed_task.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:RtnTables.func:FunctionDef", "iface_rtn_scope.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:RtnTables.task:TaskDef", "iface_rtn_scope.rs", "-", 1, "REF", "a borrow of a table or body held elsewhere (a reader)"),
    ("H15f:StaticScopedCarry.func_table:FunctionDef", "iface_rtn_scope.rs", "-", 1, "OWNED", "a carried routine table: parsed definitions"),
    ("H15f:StaticScopedCarry.task_table:TaskDef", "iface_rtn_scope.rs", "-", 1, "OWNED", "a carried routine table: parsed definitions"),
    ("H15f:SvaRegs.keeps:Stmt", "sva_prop.rs", "-", 1, "OWNED", "built copies of what the clock found, lowered in a synthesized body (masked)"),
    ("H15f:SvaRegs.nbas:Stmt", "sva_prop.rs", "-", 1, "OWNED", "built register updates, lowered in a synthesized body (masked)"),
];

/// The process root's floor (premise judge round 1, line 1 ; P2): `lower_proc_block` is
/// reached under `lower_synth_proc`'s mask, so its body root must KEEP the mask depth
/// (`wext_body_enter_keep`), never zero it (`wext_body_enter`, PLAN's original V6 there,
/// premise P-1). The violations of that in a census table.
fn floor_rule(tab: &Table) -> Vec<String> {
    // a body root's row is keyed by its item argument (fix F1, V): summed over the spellings
    let at = |r: &str| -> usize {
        tab.iter()
            .filter(|((rr, f, k), _)| {
                rr.strip_prefix(r).is_some_and(|t| t.starts_with(':'))
                    && f == "stmt_flow.rs"
                    && k == "lower_proc_block"
            })
            .map(|(_, n)| *n)
            .sum()
    };
    let mut v = Vec::new();
    if at("H7:wext_body_enter") != 0 {
        v.push("lower_proc_block zeroes the mask (wext_body_enter)".to_string());
    }
    if at("H7:wext_body_enter_keep") != 1 {
        v.push("lower_proc_block has no keep-form body root".to_string());
    }
    v
}

/// H1: (rule, file, fn, count, why) — the append points.
#[rustfmt::skip]
const H1: &[(&str, &str, &str, usize, &str)] = &[
    ("H1:ca_idents", "proc_ident.rs", "push_cont_assign", 1, "the continuous append point (lockstep with ca_idents)"),
    ("H1:cont_assigns", "proc_ident.rs", "push_cont_assign", 1, "the continuous append point (lockstep with ca_idents)"),
    ("H1:func_blocks", "frames_body.rs", "file_body", 1, "a frame body: a function's, a task's or a class method's (the last lowered in run, before the end phase)"),
    ("H1:funcs", "frames_reserve.rs", "push_func", 1, "the frame append point"),
    ("H1:proc_idents", "stmt_flow.rs", "push_process", 1, "the process append point (lockstep with proc_idents)"),
    ("H1:processes", "stmt_flow.rs", "push_process", 1, "the process append point (lockstep with proc_idents)"),
    ("H1:stmts", "proc_builder.rs", "push_stmt_id", 1, "a block's statement list (a body under construction)"),
    ("H1:stmts", "stmt_flow.rs", "push_stmt", 1, "the statement arena append point"),
];

/// H1b: the in-place writers, each before the view or not an IR array.
#[rustfmt::skip]
const H1B: &[(&str, &str, &str, usize, &str)] = &[
    ("H1b:ca_idents:&mut", "api.rs", "elaborate_located_units", 1, "after the view: moves the identity table into Sidecars (mem::take), no edit"),
    ("H1b:cont_assigns:&mut", "edge_gate.rs", "materialize", 1, "decide_late_edges, before the view: re-points a decided edge to a fresh Const"),
    ("H1b:cont_assigns:&mut", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 1, "before the view: patches a deferred hierarchical element write chunk"),
    ("H1b:cont_assigns:&mut", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, "before the view: patches a deferred hierarchical write chunk"),
    ("H1b:cont_assigns:&mut", "hier_defer/write.rs", "resolve_pending_fill_widths", 1, "before the view: a fill width once the chunk is decided"),
    ("H1b:cont_assigns:index=", "ca_delay_rt.rs", "demote_runtime_delay_on_resolved_nets", 1, "right before the view: a row's delay lane, not its chunks"),
    ("H1b:func_blocks:&mut", "frames_body.rs", "settle_nested_call_targets", 1, "lowering: a call terminator's target"),
    ("H1b:func_blocks:get_mut", "hier_defer/func_call.rs", "install_deferred_hier_call", 2, "resolve_deferred_hier_call, before the view: a call terminator"),
    ("H1b:funcs:index=", "frames_body.rs", "file_body", 1, "lowering: a frame's entry"),
    ("H1b:funcs:insert", "expr_size_hier.rs", "module_facts", 1, "another struct's `funcs` map (ModuleFacts), not the IR"),
    ("H1b:proc_idents:&mut", "api.rs", "elaborate_located_units", 1, "after the view: moves the identity table into Sidecars (mem::take), no edit"),
    ("H1b:processes:get_mut", "hier_defer/func_call.rs", "install_deferred_hier_call", 2, "resolve_deferred_hier_call, before the view: a call terminator"),
    ("H1b:processes:index=", "hier.rs", "recompute_comb_sensitivity_after_hier", 1, "before the view: a process's sensitivity"),
    ("H1b:stmts:&mut", "edge_gate.rs", "materialize", 1, "decide_late_edges, before the view: re-points a decided edge to a fresh Const"),
    ("H1b:stmts:&mut", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 1, "before the view: patches a deferred hierarchical element write chunk"),
    ("H1b:stmts:&mut", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, "before the view: patches a deferred hierarchical write chunk"),
    ("H1b:stmts:&mut", "hier_defer/write.rs", "resolve_pending_fill_widths", 1, "before the view: a fill width once the chunk is decided"),
    ("H1b:stmts:insert", "stmt_flow.rs", "push_stmt", 1, "`self.rs.stmts`, the read-set provenance map, not the arena"),
    ("H1b:stmts:retain", "read_set.rs", "recompute_in_body_star_sites", 1, "before the view (R-SETTLE): a block's statement list"),
    ("H1b:stmts:splice", "hier_defer/func_call.rs", "install_deferred_hier_call", 2, "resolve_deferred_hier_task_call, before the view: the copy-out unpacks put at the return block's head (seen since MUT took `splice`, Q-WEXTPOS C1)"),
];

/// H2: the kernel callers.
#[rustfmt::skip]
const H2: &[(&str, &str, &str, usize, &str)] = &[
    ("H2", "netdecl.rs", "check_whole_net_multidriver", 1, "the continuous-row checker (E3001)"),
    ("H2", "wext.rs", "chunk_extent", 1, "the view's Bits"),
    ("H2:at", "wext.rs", "chunk_extent", 1, "the geometry constant's extent: the kernel's width and select step at a recorded offset"),
];

/// H3: built once, handed to `Sidecars`, read by nothing.
#[rustfmt::skip]
const H3: &[(&str, &str, &str, usize, &str)] = &[
    ("H3:build_view", "wext.rs", "build_write_view", 1, "the one build"),
    ("H3:build_write_view", "driver.rs", "run", 1, "the end phase, before check_whole_net_multidriver"),
    ("H3:wext", "api.rs", "elaborate_located_units", 1, "the hand-off to Sidecars::write_view"),
    ("H3:wext", "wext.rs", "build_write_view", 1, "the one build"),
    ("H3:write_view", "api.rs", "elaborate_located_units", 1, "the hand-off to Sidecars::write_view"),
    ("H3:write_view", "tables.rs", "-", 1, "the Sidecars field"),
];

/// H4: the identity tables' readers.
#[rustfmt::skip]
const H4: &[(&str, &str, &str, usize, &str)] = &[
    ("H4:ca_idents", "api.rs", "elaborate_located_units", 2, "the hand-off to Sidecars"),
    ("H4:ca_idents", "cont_array.rs", "other_writers", 1, "reads a row kind (bypass: decides writers without the view, re-point filed)"),
    ("H4:ca_idents", "driver.rs", "new", 1, "initialised empty"),
    ("H4:ca_idents", "lib.rs", "-", 1, "the Elaborator field"),
    ("H4:ca_idents", "proc_ident.rs", "push_cont_assign", 2, "the producer"),
    ("H4:ca_idents", "tables.rs", "-", 1, "the Sidecars field"),
    ("H4:ca_idents", "wext.rs", "-", 1, "WextSource's field"),
    ("H4:ca_idents", "wext.rs", "build_view", 1, "the view's writer kind"),
    ("H4:ca_idents", "wext.rs", "build_write_view", 2, "handed to build_view"),
    ("H4:ca_idents", "wext.rs", "render", 1, "the dump's location"),
    ("H4:proc_idents", "api.rs", "elaborate_located_units", 2, "the hand-off to Sidecars"),
    ("H4:proc_idents", "driver.rs", "new", 1, "initialised empty"),
    ("H4:proc_idents", "hier_defer/func_call.rs", "resolve_deferred_hier_func_call_one", 1, "compares a caller kind to \"always_comb\" (deferred hierarchical call)"),
    ("H4:proc_idents", "lib.rs", "-", 1, "the Elaborator field"),
    ("H4:proc_idents", "stmt_flow.rs", "push_process", 2, "the producer"),
    ("H4:proc_idents", "tables.rs", "-", 1, "the Sidecars field"),
    ("H4:proc_idents", "wext.rs", "-", 1, "WextSource's field"),
    ("H4:proc_idents", "wext.rs", "build_view", 1, "the view's writer kind"),
    ("H4:proc_idents", "wext.rs", "build_write_view", 2, "handed to build_view"),
    ("H4:proc_idents", "wext.rs", "render", 1, "the dump's location"),
];

/// H5: who reads a storing statement's lvalue (patterns and `stmt_lvalue` calls).
#[rustfmt::skip]
const H5: &[(&str, &str, &str, usize, &str)] = &[
    ("H5:BlockingAssign", "ast_query.rs", "collect_block_reads", 1, "a block's reads (an lvalue's index expressions), no writer decided"),
    ("H5:BlockingAssign", "cont_array.rs", "other_writers", 1, "the listed bypass: decides a net's other writers without the view (re-point filed, Q-WREXT)"),
    ("H5:BlockingAssign", "dead_arm.rs", "edges_held_by", 1, "the part-select widths a target holds, no writer decided"),
    ("H5:BlockingAssign", "frames_classify.rs", "classify_frame_body", 1, "which nets a frame body writes (frame routing)"),
    ("H5:BlockingAssign", "frames_classify.rs", "frame_task_has_unsafe_construct", 1, "a frame task's write classes (frame routing)"),
    ("H5:BlockingAssign", "frames_classify_fork.rs", "classify_one_arm", 1, "a fork arm's writes (owned window)"),
    ("H5:BlockingAssign", "frames_classify_write.rs", "frame_outside_writes_are_user_nets", 1, "a frame's outside writes are user nets (routing veto)"),
    ("H5:BlockingAssign", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 1, "patches a chunk, decides no writer"),
    ("H5:BlockingAssign", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, "patches a chunk, decides no writer"),
    ("H5:BlockingAssign", "hier_defer/write.rs", "resolve_pending_fill_widths", 1, "patches a fill width, decides no writer"),
    ("H5:BlockingAssign", "read_set.rs", "build_ref_write_map", 1, "the read set's write collector (ref formals)"),
    ("H5:BlockingAssign", "read_set.rs", "mark_compound_lvalue_copy", 1, "the read set's compound-assignment copy"),
    ("H5:BlockingAssign", "read_set.rs", "rs_block", 1, "the read set's block walk"),
    ("H5:BlockingAssign", "stmt_flow.rs", "stmt_lvalue", 1, "the shared accessor (its four arms)"),
    ("H5:BlockingAssign", "wext.rs", "store_of", 1, "the view's four forms"),
    ("H5:Force", "ast_query.rs", "collect_block_reads", 1, "a block's reads (an lvalue's index expressions), no writer decided"),
    ("H5:Force", "cont_array.rs", "other_writers", 1, "the listed bypass: decides a net's other writers without the view (re-point filed, Q-WREXT)"),
    ("H5:Force", "dead_arm.rs", "edges_held_by", 1, "the part-select widths a target holds, no writer decided"),
    ("H5:Force", "frames_classify.rs", "classify_frame_body", 1, "which nets a frame body writes (frame routing)"),
    ("H5:Force", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 2, "patches a chunk, decides no writer"),
    ("H5:Force", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, "patches a chunk, decides no writer"),
    ("H5:Force", "hier_defer/write.rs", "resolve_pending_fill_widths", 1, "patches a fill width, decides no writer"),
    ("H5:Force", "read_set.rs", "rs_block", 1, "the read set's block walk"),
    ("H5:Force", "stmt_flow.rs", "stmt_lvalue", 1, "the shared accessor (its four arms)"),
    ("H5:Force", "wext.rs", "store_of", 1, "the view's four forms"),
    ("H5:NonblockingAssign", "ast_query.rs", "collect_block_reads", 1, "a block's reads (an lvalue's index expressions), no writer decided"),
    ("H5:NonblockingAssign", "cont_array.rs", "other_writers", 1, "the listed bypass: decides a net's other writers without the view (re-point filed, Q-WREXT)"),
    ("H5:NonblockingAssign", "dead_arm.rs", "edges_held_by", 1, "the part-select widths a target holds, no writer decided"),
    ("H5:NonblockingAssign", "frames_classify.rs", "classify_frame_body", 1, "which nets a frame body writes (frame routing)"),
    ("H5:NonblockingAssign", "frames_classify.rs", "frame_task_has_unsafe_construct", 1, "a frame task's write classes (frame routing)"),
    ("H5:NonblockingAssign", "frames_classify_fork.rs", "classify_one_arm", 1, "a fork arm's writes (owned window)"),
    ("H5:NonblockingAssign", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 1, "patches a chunk, decides no writer"),
    ("H5:NonblockingAssign", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, "patches a chunk, decides no writer"),
    ("H5:NonblockingAssign", "hier_defer/write.rs", "resolve_pending_fill_widths", 1, "patches a fill width, decides no writer"),
    ("H5:NonblockingAssign", "read_set.rs", "build_ref_write_map", 1, "the read set's write collector (ref formals)"),
    ("H5:NonblockingAssign", "read_set.rs", "rs_block", 1, "the read set's block walk"),
    ("H5:NonblockingAssign", "stmt_flow.rs", "stmt_lvalue", 1, "the shared accessor (its four arms)"),
    ("H5:NonblockingAssign", "wext.rs", "store_of", 1, "the view's four forms"),
    ("H5:Release", "ast_query.rs", "collect_block_reads", 1, "a block's reads (an lvalue's index expressions), no writer decided"),
    ("H5:Release", "cont_array.rs", "other_writers", 1, "the listed bypass: decides a net's other writers without the view (re-point filed, Q-WREXT)"),
    ("H5:Release", "dead_arm.rs", "edges_held_by", 1, "the part-select widths a target holds, no writer decided"),
    ("H5:Release", "frames_classify.rs", "classify_frame_body", 1, "which nets a frame body writes (frame routing)"),
    ("H5:Release", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 2, "patches a chunk, decides no writer"),
    ("H5:Release", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, "patches a chunk, decides no writer"),
    ("H5:Release", "read_set.rs", "rs_block", 1, "the read set's block walk"),
    ("H5:Release", "stmt_flow.rs", "stmt_lvalue", 1, "the shared accessor (its four arms)"),
    ("H5:Release", "wext.rs", "store_of", 1, "the view's four forms"),
    ("H5:stmt_lvalue", "stmt_flow.rs", "push_stmt", 1, "an array-word write wants a location"),
];

/// H6: the write-shape producers (constructions; `vec ! [..]` bodies included).
#[rustfmt::skip]
const H6: &[(&str, &str, &str, usize, &str)] = &[
    ("H6:ContAssign", "const_level_header.rs", "t0_pulse_net", 1, ""),
    ("H6:ContAssign", "cont_array.rs", "cont_assign_whole_array", 1, ""),
    ("H6:ContAssign", "events.rs", "level_select_net", 1, ""),
    ("H6:ContAssign", "netdecl.rs", "elaborate_cont_assign", 1, ""),
    ("H6:ContAssign", "ports.rs", "wire_array_port", 1, ""),
    ("H6:ContAssign", "ports.rs", "wire_ports", 2, ""),
    ("H6:ContAssign", "sva_check.rs", "disable_net", 1, ""),
    ("H6:ContAssign", "var_init.rs", "elaborate_net_init_drivers", 1, ""),
    ("H6:LvalChunk", "arrays.rs", "array_assign_special", 1, ""),
    ("H6:LvalChunk", "arrays.rs", "collect_array_write", 4, ""),
    ("H6:LvalChunk", "arrays/pattern.rs", "lower_array_pattern_window", 1, ""),
    ("H6:LvalChunk", "cont_array.rs", "cont_assign_whole_array", 1, ""),
    ("H6:LvalChunk", "dynarr_method.rs", "lower_dyn_method_stmt", 1, ""),
    ("H6:LvalChunk", "events.rs", "capture_lvalue_indices_now", 1, ""),
    ("H6:LvalChunk", "hier.rs", "build_hier_sel_write_chunk", 5, ""),
    ("H6:LvalChunk", "hier_defer/task_call.rs", "build_hier_array_unpacks", 1, ""),
    ("H6:LvalChunk", "hier_defer/write.rs", "resolve_deferred_hier_sel_write", 1, ""),
    ("H6:LvalChunk", "hier_defer/write.rs", "resolve_deferred_hier_write", 1, ""),
    ("H6:LvalChunk", "limits.rs", "poison_chunk", 1, ""),
    ("H6:LvalChunk", "lvalue.rs", "collect_lval_chunks", 12, ""),
    ("H6:LvalChunk", "lvalue.rs", "is_whole_single_net", 1, ""),
    ("H6:LvalChunk", "lvalue.rs", "poison_chunk", 1, ""),
    ("H6:LvalChunk", "lvalue.rs", "whole_net_chunk", 1, ""),
    ("H6:LvalChunk", "packed_lval.rs", "collect_packed_write", 3, ""),
    ("H6:LvalChunk", "packed_lval.rs", "try_nested_packed_part_lval", 1, ""),
    ("H6:LvalChunk", "packed_lval.rs", "try_packed_indexed_part_lval", 2, ""),
    ("H6:LvalChunk", "packed_lval.rs", "try_packed_part_select_lval", 2, ""),
    ("H6:LvalChunk", "ports.rs", "wire_array_port", 1, ""),
    ("H6:LvalChunk", "static_array_method.rs", "lower_static_array_order", 1, ""),
];

/// H7: the geometry constant's writers and the C2 records' raw store.
#[rustfmt::skip]
const H7: &[(&str, &str, &str, usize, &str)] = &[
    ("H7:carry_geom", "packed_inner.rs", "packed_inner_range", 1, "`prefix + rel`: an element range of an inner dimension"),
    ("H7:carry_geom", "packed_lval.rs", "try_nested_packed_part_lval", 1, "`base_off + l`: a part-select under an element (a struct member)"),
    ("H7:record_geom", "array_geom.rs", "flatten_word", 1, "the flat-offset tree's constant"),
    ("H7:record_geom", "array_geom.rs", "flatten_word_eids", 1, "its eid twin's constant"),
    ("H7:record_row_at", "proc_ident.rs", "push_cont_assign", 1, "each continuous row's own position, pushed beside the row (Q-WEXTPOS C2)"),
    ("H7:record_stmt_at:s.span()", "stmt_main.rs", "lower_stmt_entry", 1, "a statement's own position: the fn's own parameter's span, at its one exit, for `lower_parsed` only (Q-WEXTPOS C3 ; fix S ; never `cur_span`)"),
    ("H7:wext_body_enter:item", "class_lower.rs", "lower_class_method_body", 1, "the method body's floor: save, set 0 (the callee entry of a method), restore ; V's item = the method's function or task (fix F1, L8)"),
    ("H7:wext_body_enter:func.span", "frames_body.rs", "lower_frame_body_inner_lower_frame_func_body", 1, "a function body's floor: save, set 0, restore ; V's item = the FunctionDef (L8)"),
    ("H7:wext_body_enter:task.span", "frames_body.rs", "lower_frame_body_inner_lower_frame_task_body", 1, "a task body's floor: save, set 0, restore ; V's item = the TaskDef (L8)"),
    ("H7:wext_body_enter_keep:p.span", "stmt_flow.rs", "lower_proc_block", 1, "the process root's floor: save and restore, the mask KEPT (premise judge line 1) ; V's item = the ProceduralBlock (L8)"),
    ("H7:wext_body_exit", "class_lower.rs", "lower_class_method_body", 1, "its floor's exit"),
    ("H7:wext_body_exit", "frames_body.rs", "lower_frame_body_inner_lower_frame_func_body", 1, "its floor's exit"),
    ("H7:wext_body_exit", "frames_body.rs", "lower_frame_body_inner_lower_frame_task_body", 1, "its floor's exit"),
    ("H7:wext_body_exit", "stmt_flow.rs", "lower_proc_block", 1, "its floor's exit"),
    ("H7:wext_located", "frames_body.rs", "lower_frame_body_stmt", 1, "a callee entry: save, set 0, restore"),
    ("H7:wext_located", "inline_task.rs", "inline_task_body", 1, "a callee entry: save, set 0, restore (no floor: a copy-in belongs to the call)"),
    ("H7:wext_rec", "wext.rs", "build_write_view", 2, "taken once into the view ; then marked built (the funnel's debug order check)"),
    ("H7:wext_rec", "wext.rs", "carry_geom", 2, "the geometry writer (read base, insert)"),
    ("H7:wext_rec", "wext.rs", "patch_expr", 2, "the patch funnel: its debug order check and the stand-down's setter"),
    ("H7:wext_rec", "wext.rs", "patch_expr_with", 2, "the patch funnel: its debug order check and the stand-down's setter"),
    ("H7:wext_rec", "wext.rs", "record_decl_fact", 1, "the declaration-fact writer"),
    ("H7:wext_rec", "wext.rs", "record_geom", 1, "the geometry writer"),
    ("H7:wext_rec", "wext.rs", "record_row_at", 1, "the row position writer (Q-WEXTPOS C2)"),
    ("H7:wext_rec", "wext.rs", "record_via", 1, "the via writer"),
    ("H7:wext_rec", "wext.rs", "register_provisional_const", 1, "the stand-down's registration"),
    ("H7:wext_rec", "wext.rs", "record_stmt_at", 2, "the statement position writer: the mask read, the interval (Q-WEXTPOS C3)"),
    ("H7:wext_rec", "wext.rs", "wext_body_enter", 3, "a body root: open count, mask saved and set 0, V's open item saved and set (fix F1)"),
    ("H7:wext_rec", "wext.rs", "wext_body_enter_keep", 3, "the process root: open count, mask saved and kept, V's open item saved and set (fix F1)"),
    ("H7:wext_rec", "wext.rs", "wext_body_exit", 4, "a body root's exit: open count, mask restored, the floor, V's open item restored (fix F1)"),
    ("H7:wext_rec", "wext.rs", "wext_located", 2, "a callee entry: mask saved and set 0, restored"),
    ("H7:wext_rec", "wext.rs", "wext_unlocated", 2, "the mask: up, down"),
    ("H7:wext_unlocated", "stmt_main.rs", "lower_stmt", 1, "the plain entry: a statement vita built, lowered under the mask (fix S ; H14's 20 calls)"),
    ("H7:wext_unlocated", "proc_ident.rs", "lower_synth_proc", 1, "a synthesized body (var_init, sva and its action blocks, cover, clocking, the module-level assert wrapper)"),
];

/// H13: (rule, file, fn, count, why) — each continuous append call's `at` as spelled (PLAN O8).
#[rustfmt::skip]
const H13: &[(&str, &str, &str, usize, &str)] = &[
    ("H13:push_cont_assign:None", "const_level_header.rs", "t0_pulse_net", 1, "`t0_pulse`: a synthesized net no reader prints"),
    ("H13:push_cont_assign:None", "events.rs", "level_select_net", 1, "`event_select`: a synthesized holder no reader prints"),
    ("H13:push_cont_assign:None", "sva_check.rs", "disable_net", 1, "`sva`: a synthesized net no reader prints"),
    ("H13:push_cont_assign:None", "var_init.rs", "elaborate_net_init_drivers", 1, "`net_init`: a kind no reader prints (PLAN O8)"),
    ("H13:push_cont_assign:Some(lv.span())", "cont_array.rs", "cont_assign_whole_array", 1, "`assign`: the one target every element row writes (the fn's own parameter `lv`)"),
    ("H13:push_cont_assign:Some(lv.span())", "netdecl.rs", "elaborate_cont_assign", 1, "`assign`: this assignment's own target (a gate: its output terminal), not the statement"),
    ("H13:push_cont_assign:span", "proc_ident.rs", "push_cont_assign_port", 1, "`port`: the connection's span, the row identity's own (`.*` = None)"),
    ("H13:push_cont_assign_port:conn.span", "ports.rs", "wire_array_port", 1, "a per-element port row: the one connection `.p(arr)`"),
    ("H13:push_cont_assign_port:conn.span", "ports.rs", "wire_ports", 2, "an input / output port row: named from the `.`, positional the expression, `.*` None"),
];

/// H8: the declaration fact's writer, the sites and scopes passed to it, and what it reads.
#[rustfmt::skip]
const H8: &[(&str, &str, &str, usize, &str)] = &[
    ("H8:DeclScope::BlockLocal", "block_local/hoist.rs", "hoist_one_block_local", 2, "a block local: no fact"),
    ("H8:DeclScope::BlockLocal", "wext.rs", "body_site", 1, "-> None"),
    ("H8:DeclScope::Generate", "generate.rs", "lower_gen_module_item", 1, "a generate-scope declaration"),
    ("H8:DeclScope::Generate", "wext.rs", "body_site", 1, "-> Generate"),
    ("H8:DeclScope::Iface", "iface_inst.rs", "elaborate_iface_instances", 2, "an interface member and an interface port: no fact"),
    ("H8:DeclScope::Iface", "wext.rs", "body_site", 1, "-> None"),
    ("H8:DeclScope::Module", "instance.rs", "elaborate_instance", 2, "a module body declaration and a module's ANSI ports"),
    ("H8:DeclScope::Module", "ports.rs", "elaborate_ports", 1, "a module's ANSI port -> AnsiPort"),
    ("H8:DeclScope::Module", "wext.rs", "body_site", 1, "-> Module"),
    ("H8:DeclScope::Package", "package.rs", "elaborate_pkg_netvar", 1, "a package member: no fact"),
    ("H8:DeclScope::Package", "wext.rs", "body_site", 1, "-> None"),
    ("H8:DeclSite::AnsiPort", "ports.rs", "elaborate_ports", 1, "the ANSI port writer"),
    ("H8:DeclSite::Generate", "wext.rs", "body_site", 1, "the body writer's generate site"),
    ("H8:DeclSite::Module", "wext.rs", "body_site", 1, "the body writer's module site"),
    ("H8:DeclSite::NonAnsiPort", "instance.rs", "elaborate_instance", 1, "the non-ANSI port writer"),
    ("H8:record_decl_fact", "instance.rs", "elaborate_instance", 1, "writer 3: a non-ANSI port net made from its port declaration"),
    ("H8:record_decl_fact", "netdecl.rs", "elaborate_netvar_decl_inner", 1, "writer 1: a body declaration (site from DeclScope)"),
    ("H8:record_decl_fact", "ports.rs", "elaborate_ports", 1, "writer 2: an ANSI port"),
];

/// H8 (reads): `intro_kind` / `net_names` in the fact's host fns and in wext.rs.
#[rustfmt::skip]
const H8R: &[(&str, &str, &str, usize, &str)] = &[
    ("R8:intro_kind", "instance.rs", "elaborate_instance", 1, "a WRITE (`intro_kind.insert`) after the fact, for two_state_nets: not read by it"),
    ("R8:net_names", "wext.rs", "render", 1, "the dump's net names: not the fact"),
];

/// H9: the `via` intervals' writer and the values passed to it.
#[rustfmt::skip]
const H9: &[(&str, &str, &str, usize, &str)] = &[
    ("H9:Via::DeferAction", "stmt_main.rs", "lower_stmt_inner", 1, "the deferred assertion's action arms"),
    ("H9:Via::DeferAction", "wext.rs", "build_view", 1, "laid over task intervals"),
    ("H9:Via::DeferAction", "wext.rs", "render", 1, "`defer`"),
    ("H9:Via::Direct", "wext.rs", "build_view", 2, "the default of a procedural statement"),
    ("H9:Via::Direct", "wext.rs", "render", 1, "`direct`"),
    ("H9:Via::TaskInline", "inline_task.rs", "inline_task", 1, "the inline decision"),
    ("H9:Via::TaskInline", "wext.rs", "build_view", 1, "laid first"),
    ("H9:Via::TaskInline", "wext.rs", "render", 1, "`task`"),
    ("H9:record_via", "inline_task.rs", "inline_task", 1, "around inline_static_task"),
    ("H9:record_via", "stmt_main.rs", "lower_stmt_inner", 1, "around the action arms"),
];

/// H11: the `exprs` arena's writers — the patch funnel and its 11 callers (the end
/// phase's resolvers, ground Q2-B's 11 slot writers), the append funnel, the one listed
/// hand-off, and the read set's provenance map `rs.exprs` (another receiver).
#[rustfmt::skip]
const H11: &[(&str, &str, &str, usize, &str)] = &[
    ("H11:call:patch_expr", "hier_defer/read.rs", "resolve_deferred_hier", 1, "a readmem assoc marker over a Signal placeholder"),
    ("H11:call:patch_expr", "hier_defer/read.rs", "resolve_one_deferred_hier_sel", 4, "a built select copied over a Signal placeholder"),
    ("H11:call:patch_expr_with", "hier_defer/bits.rs", "resolve_deferred_hier_bits", 1, "the registered $bits Const 32 -> the width (the one Const overwrite)"),
    ("H11:call:patch_expr_with", "hier_defer/read.rs", "resolve_deferred_hier", 2, "a wide param Const over a Signal placeholder ; the placeholder's net id"),
    ("H11:call:patch_expr_with", "hier_defer/read.rs", "resolve_deferred_hier_call", 1, "the placeholder Call's func id"),
    ("H11:call:patch_expr_with", "param_query.rs", "patch_expr_param_const", 1, "a param Const over a Signal placeholder"),
    ("H11:call:patch_expr_with", "param_query.rs", "patch_expr_param_const_w", 1, "a typed param Const over a Signal placeholder"),
    ("H11:exprs:&mut", "edge_gate.rs", "materialize", 1, "the listed hand-off: for_each_constant_edge_mut repoints edge fields, no root slot"),
    ("H11:exprs:&mut", "wext.rs", "patch_expr", 1, "the patch funnel (value form)"),
    ("H11:exprs:get_mut", "wext.rs", "patch_expr_with", 1, "the patch funnel (edit form)"),
    ("H11:exprs:push", "expr_ctx.rs", "push_expr", 1, "the append funnel"),
    ("H11:rs.exprs:entry", "read_set.rs", "mark_compound_lvalue_copy", 1, "the read set's provenance map, not the arena"),
    ("H11:rs.exprs:insert", "expr_ctx.rs", "push_expr", 1, "the read set's provenance map, not the arena"),
];

/// H11b: the stand-down's setters and the registered set's insert.
#[rustfmt::skip]
const H11B: &[(&str, &str, &str, usize, &str)] = &[
    ("H11b:note_patch", "wext.rs", "patch_expr", 1, "the funnel, value form"),
    ("H11b:note_patch", "wext.rs", "patch_expr_with", 1, "the funnel, edit form"),
    ("H11b:note_provisional", "wext.rs", "register_provisional_const", 1, "the registration"),
    ("H11b:register_provisional_const", "expr_special.rs", "lower_bits_fold", 1, "$bits of a hierarchical name: the one value-guess Const"),
    ("H11b:undecided_placeholders.insert", "wext.rs", "register_provisional_const", 1, "the registered set, inside the registration"),
];

/// H11c: (rule, file, fn, count, the node is an `exprs` `Const` the end phase replaces:
/// y / n / no slot, registered: y / "no: <why>" / "-" when not a `Const`). Sources: the
/// grounding's Q2-A and NM-5 tables (W/wextpos/ground, ground2), each site re-read.
#[rustfmt::skip]
const H11C: &[(&str, &str, &str, usize, &str, &str)] = &[
    ("H11c:deferred_assert_items:push", "assert_item_gate.rs", "note_deferred_assert_item", 1, "no slot", "-"),
    ("H11c:deferred_captures:push", "held.rs", "record_deferred_capture", 1, "no slot", "-"),
    ("H11c:deferred_hier:push", "expr_main.rs", "lower_expr_ungated", 1, "n", "-"),
    ("H11c:deferred_hier_bits:push", "expr_special.rs", "lower_bits_fold", 1, "y", "y"),
    ("H11c:deferred_hier_calls:push", "inline_fn.rs", "inline_function", 1, "n", "-"),
    ("H11c:deferred_hier_sel:push", "expr_main.rs", "lower_expr_ungated", 3, "n", "-"),
    ("H11c:deferred_hier_sel_write:push", "hier_defer/write.rs", "defer_hier_sel_write", 1, "no slot", "-"),
    ("H11c:deferred_hier_task_calls:push", "frames_body.rs", "file_body", 1, "no slot", "-"),
    ("H11c:deferred_hier_task_calls:push", "hier_defer/func_call.rs", "emit_deferred_hier_func_call", 1, "no slot", "-"),
    ("H11c:deferred_hier_task_calls:push", "inline_task.rs", "inline_task", 1, "no slot", "-"),
    ("H11c:deferred_hier_write:push", "hier_defer/write.rs", "defer_hier_write", 1, "no slot", "-"),
    ("H11c:error_placeholders:insert", "expr_ctx.rs", "placeholder_expr", 1, "y", "no: a Const 0 after an error only (had_error latched: no fact, the reader's guard)"),
    ("H11c:error_placeholders:insert", "packed.rs", "lower_index_expr_inner", 2, "y", "no: a Const 0 index after an error only (had_error latched: no fact, the reader's guard)"),
    ("H11c:pending_block_local_inits:entry", "lexscope/elab.rs", "push_block_local_init", 1, "no slot", "-"),
    ("H11c:pending_block_local_inits:insert", "lexscope/elab.rs", "flush_block_local_inits", 1, "no slot", "-"),
    ("H11c:pending_calls:push", "read_set.rs", "note_call_site_mark", 1, "no slot", "-"),
    ("H11c:pending_cover:push", "stmt_main.rs", "lower_stmt_inner", 1, "no slot", "-"),
    ("H11c:pending_fill_width:push", "expr_ctx.rs", "resize_rhs_for_lvalue", 1, "y", "no: an rhs, repointed by resolve_pending_fill_widths, never patched in its slot ; no lvalue chunk reads it"),
    ("H11c:pending_fork_modes:push", "instance.rs", "record_fork_mode", 1, "no slot", "-"),
    ("H11c:pending_hier_task_calls:push", "hier_defer/func_call.rs", "emit_deferred_hier_func_call", 1, "no slot", "-"),
    ("H11c:pending_hier_task_calls:push", "inline_task.rs", "inline_task", 1, "no slot", "-"),
    ("H11c:pending_scoped_presize:push_here", "string_array_route.rs", "route_fixed_string_array", 1, "no slot", "-"),
    ("H11c:pending_scoped_presize:insert", "lexscope/elab.rs", "drain_scoped_presize", 1, "no slot", "-"),
    ("H11c:pending_sva:push", "stmt_main.rs", "lower_stmt_inner", 4, "no slot", "-"),
    ("H11c:pending_task_calls:push", "frames_call/emit.rs", "emit_frame_func_out_call", 1, "no slot", "-"),
    ("H11c:pending_task_calls:push", "frames_call/emit.rs", "emit_frame_task_call", 1, "no slot", "-"),
    ("H11c:pending_var_inits:extend", "lexscope/elab.rs", "flush_block_local_inits", 1, "no slot", "-"),
    ("H11c:pending_var_inits:extend", "var_init.rs", "collect_var_init_drivers", 1, "no slot", "-"),
    ("H11c:pending_var_inits:push", "var_init.rs", "collect_var_init_drivers", 1, "no slot", "-"),
    ("H11c:pending_var_inits:splice", "lexscope/elab.rs", "drain_scoped_presize", 1, "no slot", "-"),
    ("H11c:undecided_placeholders:insert", "wext.rs", "register_provisional_const", 1, "y", "y"),
];

/// H15 (§5.2 Q-WEXTPOS fix F1): (rule, file, fn, count, class, why) — every CONSTRUCTION in
/// this crate of an `ast::Stmt :: <V>`, `PortConn {`, `ConnSite {`, `ContinuousAssign {`,
/// `InstanceItem {` or `PortConnList :: <V> (` (an `Lvalue`, a `HierPath` and an expression
/// top, whose spans a write's `at` also reads, are not censused: lens NB4), keyed by the
/// `span` field as spelled (a `PortConnList` by its first tuple argument). Class: a `Stmt` row's is read off its spelling (fix S),
/// REWRITE (`*span`, the matched parsed statement's own) or BUILT (a statement vita builds:
/// it records no interval, its stores read the parsed statement that holds them or none) ; a
/// connection row's is R-AT's word, OWN / FROM the write's own text, NONE no text. 105
/// `Stmt` (premise judge L2: `sva_seq.rs`'s `S::Repeat` is a `Sequence`), 1 `PortConn`, 3
/// `ConnSite`. A row that moves: say whose text the span is.
#[rustfmt::skip]
const H15: &[(&str, &str, &str, usize, &str, &str)] = &[
    ("H15:ConnSite:None", "ports.rs", "wire_ports", 1, "NONE", "a `.*` connection: its expression is synthesized (no write text)"),
    ("H15:ConnSite:Some(c.span)", "ports.rs", "wire_ports", 1, "OWN", "a named connection: the parser's `PortConn` from its `.`"),
    ("H15:ConnSite:Some(e.span)", "ports.rs", "wire_ports", 1, "OWN", "a positional connection: its expression"),
    ("H15:PortConn:*span", "instance_array.rs", "elaborate_instance_array", 1, "FROM", "an array element's connection: the parsed connection's span, a positional one's expression (X1)"),
    ("H15:Stmt:*span", "hoist/general_stmt.rs", "hoist_stmt_general", 7, "REWRITE", "a hoist rewrite: the rewritten parsed statement's own span, lowered under its `lower_parsed`"),
    ("H15:Stmt:*span", "hoist/mod.rs", "hoist_stmt_top", 7, "REWRITE", "a hoist rewrite: the rewritten parsed statement's own span, lowered under its `lower_parsed`"),
    ("H15:Stmt:*span", "hoist/special.rs", "hoist_stmt_rhs_only", 7, "REWRITE", "a hoist rewrite: the rewritten parsed statement's own span, lowered under its `lower_parsed`"),
    ("H15:Stmt:*span", "sva_decl.rs", "rewrite_sampled_stmt", 7, "REWRITE", "a pattern-bound parsed statement's own span, copied (a synthesized body: masked)"),
    ("H15:Stmt:cb.span", "sva_clocking.rs", "lower_clocking_blocks", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:decl.span", "frames_body.rs", "emit_frame_local_inits", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:decl.span", "frames_body.rs", "emit_per_entry_block_inits", 2, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:decl.span", "frames_static_init.rs", "emit_static_decl_inits", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:e.span", "dynarr.rs", "dyn_blocking_special", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:e.span", "hoist/mod.rs", "hoist_dyn_formal_calls", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:e.span", "hoist/special.rs", "hoist_rhs_only", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:gspan", "events.rs", "lower_event_iff_wait", 3, "BUILT", "the in-body `iff` guard's wait loop (the guard expression's span: a diagnostic anchor), the plain entry (fix S)"),
    ("H15:Stmt:p.span", "events.rs", "desugar_event_iff", 1, "BUILT", "the `always @(.. iff ..)` shell (the always ITEM's span): `lower_shell`, no interval ; V declines it too (fix S)"),
    ("H15:Stmt:rhs.span", "dynarr.rs", "dyn_blocking_special", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover.rs", "register_cover_instance", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover.rs", "synth_cover_sample", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover.rs", "synth_cover_sample_explicit", 4, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover.rs", "synth_cross_sample", 2, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover_synth.rs", "cov_auto_sample_stmt", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover_synth.rs", "cov_counter_then", 4, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover_synth.rs", "cov_set_bit_stmt", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "cover_synth.rs", "materialize_one_cover", 2, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "frames_call/emit.rs", "emit_frame_task_call", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_block_or_single", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_blocking", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_error_stmt", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_if", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_nb", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_nb_set", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_ast.rs", "sva_nba_1bit", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_check.rs", "materialize_one_sva", 4, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_check.rs", "prop_expr_violation", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_check.rs", "run_later", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_check.rs", "synth_local_var_assert", 2, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_clocking.rs", "synth_crossclock", 7, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_clocking.rs", "synth_multiclock", 6, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_liveness.rs", "synth_liveness", 3, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_prop.rs", "sva_prev_for", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_prop.rs", "synth_prop_expr", 3, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_seq.rs", "seq_delay_reg", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "sva_seq.rs", "synth_seq_pipeline", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:sp", "var_init.rs", "flush_pending_var_inits", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:span", "dynarr.rs", "dyn_decl_init_stmts", 3, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:span", "events.rs", "lower_intra_event_assign", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:span", "events.rs", "lower_intra_event_nba", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:span", "frames_body.rs", "emit_frame_local_inits", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:span", "sva_check.rs", "abort_later", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
    ("H15:Stmt:span", "var_init.rs", "flush_pending_var_inits", 1, "BUILT", "a statement vita builds: lowered by the plain entry or in a synthesized body, no interval (fix S)"),
];

/// H15p (§5.2 Q-WEXTPOS fix F1, L1): the same census over the PARSER's production sources
/// (`crates/hdl-parser/src`): 104 `Stmt`, 2 `PortConn`, 2 `ContinuousAssign`, 1
/// `InstanceItem`, 4 `PortConnList`. Class: OWN the parsed node's own text ; HOLDER a span
/// handed in from the statement being rewritten ; FROM one construct's rows ; NOSTORE an
/// `Error` / `Null` / a store-less node ; ITEM / NOSPAN an item, a list ; ANOTHER a body the
/// parser builds whose statements carry their ITEM's span (18: `udp.rs` 10, `udp_table.rs` 4,
/// `enums.rs` 2, `type_param_shape.rs` 2) — what V turns to `None`. It lives here, not in
/// hdl-parser's tests: that crate has no `proc-macro2` dev-dependency and this walker is
/// one (as `lossy_home.rs` was, a home test of §5.2 Q-LOSSYSPELL, parked: not on this tree).
#[rustfmt::skip]
const H15P: &[(&str, &str, &str, usize, &str, &str)] = &[
    ("H15:ContinuousAssign:start.to(self.prev_span())", "decls.rs", "parse_cont_assign", 1, "OWN", "the parsed node's own text"),
    ("H15:ContinuousAssign:start.to(self.prev_span())", "gates.rs", "parse_gate_primitive", 1, "OWN", "the parsed node's own text"),
    ("H15:InstanceItem:start.to(self.prev_span())", "instances.rs", "parse_instance_item", 1, "ITEM", "an instance item's own text (R-AT: never a row's `at`)"),
    ("H15:PortConn:start.to(self.prev_span())", "instances.rs", "parse_named_port_conn", 2, "OWN", "the parsed node's own text"),
    ("H15:PortConnList:Vec::new()", "instances.rs", "parse_port_conns", 2, "NOSPAN", "a connection list: no span of its own"),
    ("H15:PortConnList:conns", "instances.rs", "parse_port_conns", 2, "NOSPAN", "a connection list: no span of its own"),
    ("H15:Stmt:n_start.to(self.prev_span())", "stmt_ctl.rs", "build_for_typed_init", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:qspan.to(self.prev_span())", "assertions.rs", "parse_unique_priority", 1, "NOSTORE", "an `Error`"),
    ("H15:Stmt:s", "stmt.rs", "parse_statement", 1, "NOSTORE", "an `Error` / `Null` at the current token"),
    ("H15:Stmt:s", "stmt.rs", "parse_statement_inner", 2, "NOSTORE", "an `Error` / `Null` at the current token"),
    ("H15:Stmt:s", "stmt.rs", "stmt_error", 1, "NOSTORE", "an `Error` / `Null` at the current token"),
    ("H15:Stmt:self.cur_span()", "functask.rs", "tf_body", 1, "NOSTORE", "an empty routine body's `Null`"),
    ("H15:Stmt:sp", "assertions.rs", "parse_assert_stmt", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "assertions.rs", "parse_assert_stmt", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "assertions.rs", "parse_unique_priority", 1, "HOLDER", "a `unique` / `priority` warning: the statement's span, no store (L1: :514)"),
    ("H15:Stmt:span", "enums.rs", "build_enum_name_fn", 2, "ANOTHER", "the `$enum_name$` body: the first `.name()` call's path (F-A ; V: at=-)"),
    ("H15:Stmt:span", "item_dispatch.rs", "parse_module_item", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "soa.rs", "try_soa_assign", 7, "HOLDER", "a struct-of-arrays rewrite: the rewritten statement's span"),
    ("H15:Stmt:span", "soa.rs", "try_soa_queue_method_stmt", 2, "HOLDER+FROM", "a struct-of-arrays queue method: the rewritten statement's span (L1: :135 FROM)"),
    ("H15:Stmt:span", "stmt.rs", "assign_stmt", 2, "HOLDER", "soa's assignment builder: its caller's statement span"),
    ("H15:Stmt:span", "stmt.rs", "parse_assign_or_call", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt.rs", "parse_break_continue", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt.rs", "parse_labeled_stmt", 4, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt.rs", "parse_pre_incdec", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt.rs", "parse_void_cast_stmt", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt.rs", "try_compound_assign", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt_ctl.rs", "build_multi_foreach", 5, "HOLDER", "a multi-dimensional `foreach`'s built loop: the `foreach` (L1: :810)"),
    ("H15:Stmt:span", "stmt_ctl.rs", "parse_do_while", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt_ctl.rs", "parse_for", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:span", "stmt_ctl.rs", "parse_foreach", 4, "OWN+HOLDER", "a `foreach`'s own loop nodes ; its built index initializer (L1: :617 HOLDER)"),
    ("H15:Stmt:span", "type_param_shape.rs", "type_param_shape_guard", 2, "ANOTHER", "a type-parameter shape guard (`$fatal`, no store ; V: at=-)"),
    ("H15:Stmt:span", "udp.rs", "parse_udp_decl", 10, "ANOTHER", "a UDP body: the whole `primitive` (V: at=-)"),
    ("H15:Stmt:span", "udp_table.rs", "build_comb_udp", 4, "ANOTHER", "a combinational UDP's body: the whole `primitive` (V: at=-)"),
    ("H15:Stmt:start", "assertions.rs", "parse_assert_stmt", 1, "NOSTORE", "an assertion's `Null` action"),
    ("H15:Stmt:start", "stmt.rs", "wrap_break", 1, "HOLDER", "a loop's `break` wrapper: the loop keyword"),
    ("H15:Stmt:start", "stmt_ctl.rs", "parse_foreach", 3, "NOSTORE", "an `Error` at the `foreach`"),
    ("H15:Stmt:start", "stmt_ctl.rs", "parse_loop_body", 1, "HOLDER", "a loop body's `continue` wrapper: the loop keyword"),
    ("H15:Stmt:start", "stmt_ctl.rs", "parse_multidim_foreach", 2, "NOSTORE", "an `Error` at the `foreach` (PLAN: HOLDER)"),
    ("H15:Stmt:start.to(self.prev_span())", "assertions.rs", "parse_concurrent_assert", 3, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_deassign", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_delay_stmt", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_event_stmt", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_force", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_par_block", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_release", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_trigger_stmt", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "blocks_timing.rs", "parse_wait", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "cover.rs", "parse_cover_property", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "expr.rs", "parse_systask_call", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "functask.rs", "tf_body", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt.rs", "parse_assign_or_call", 3, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt.rs", "parse_disable", 2, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt.rs", "parse_proc_assign", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt.rs", "parse_return", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt.rs", "stmt_error_at", 1, "NOSTORE", "an `Error` over the statement's text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_case", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_case_inside", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_do_while", 1, "NOSTORE", "an `Error` over the statement's text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_for_assign", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_forever", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_if", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_repeat", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "stmt_ctl.rs", "parse_while", 1, "OWN", "the parsed node's own text"),
    ("H15:Stmt:start.to(self.prev_span())", "sva_seq.rs", "parse_seq_block", 1, "OWN", "the parsed node's own text"),
];

/// H15v: (rule, file, fn, count, why).
#[rustfmt::skip]
const H15V: &[(&str, &str, &str, usize, &str)] = &[
    ("H15v:check_conn_spans", "ports.rs", "wire_ports", 1, "one instance's located connections, after its port rows (a debug run only)"),
    ("H15v:conn_span_violations", "wext.rs", "check_conn_spans", 1, "the two checks, asserted empty"),
];
