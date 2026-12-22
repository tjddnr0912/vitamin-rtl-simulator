//! The scope censuses of §5.2 Q-LEXSCOPE (unit LS1, parts 1 to 4, and the units after it that
//! added a table), as home tests: syntax censuses of `crates/elaborate/src/**/*.rs`, each
//! computed by `syn` (full) and compared with a pinned table. The tables live in ONE data
//! file beside this one, `scope_home.tables` (moved there in part 2, when this file passed
//! ~4500 lines with them inline), a section per table ; each table's note there names its rule
//! and its source, and a table that pins counts pins them in its `<NAME>_COUNTS` section
//! there (this header does not restate them).
//! A census row is keyed by (file, fn): `fn` is the
//! enclosing fn's name, nested fns joined by `::`, a method by its own name (no impl
//! type), a second fn of the same key in one file suffixed `#2`. Items under
//! `#[cfg(test)]` and out-of-line `#[cfg(test)] mod` files are not read.
//!
//! - H2 the statement walkers (the rows by syntax + `select_scope.rs` `blocks`, a HAND row
//!   whose pinned calls are checked): every fn whose own patterns name `ast::Stmt::Block` /
//!   `Fork`, or that calls `for_each_nested_stmt`, or that descends a carrier through a
//!   walker it calls, and the descent itself; per row its class, the `ast::Stmt` variants
//!   its patterns name (the arms), its catch-all arms (`_`, a plain binding, a guarded
//!   one), whether it calls `for_each_nested_stmt`, the statement carriers falling to its
//!   catch-all, and three hand columns: the catch-all KIND (g2b catchalls.tsv, 37), the
//!   reader MODEL (g2b readers.tsv, 40) and the reader's ROLE (g3 askers.tsv's class for
//!   the 29 askers, DELTA D1's kind for the 9 LEXICAL readers, BINDER for 2).
//! - H3 the writes of the current scope's text `cur_prefix` (`Scopes`' field since LS2a, read
//!   as below): per (file, fn) the write forms
//!   (`mem::replace` / `mem::take` / `mem::swap` of `&mut <recv>.cur_prefix`, another
//!   `&mut`, an assignment, a mutating method, a struct-literal field) and the sites they
//!   make: an opener (`replace` / `take` / `swap`), a struct literal, and one site per fn
//!   for the assignments no opener of an enclosing block covers ; the kind per site is a
//!   hand column (u0 T2.txt:281-315).
//! - H6 the scope-walk call sites (since §5.2 Q-DECLKEY DK2 a site calls a NAMED ENTRY of
//!   `lexscope/walk.rs`, one per hit set: the entry set is computed from that file (E-1c: every
//!   non-private fn but `is_gen_scope_segment`, each ONE call of one of the four generic walks
//!   with a closure literal last, rule `H6 ENTRY FORM`), a site's hit text is its entry's arm,
//!   table H6A ; rules `H6 ARM BLIND`, `H6 ENTRY UNUSED`, `H6 HIT HOME` ; REVIEW-ONLY: an entry
//!   called by UFCS or through a fn value, a macro body, a lane's body beyond its fields (`&&`
//!   for `||`, a negation, another verb than `contains_at`), a guard, a negation or a formed key
//!   inside an entry's closure (NP19-4: its BODY hash is the pin), a field probed twice in one
//!   lane (once in `order`), the compare inside `hit_clk_refused`): every call of the walk family
//!   (`walk_scopes_key`,
//!   `_shadowed`, `_from`, `scoped_key_at_or_above`, `walk_scopes`, `walk_rtn_scopes`,
//!   `hier_resolve`, `decl_probe_key`, and the family's own `walk_scopes_key_inner` /
//!   `walk_out_from`), by (file, fn, entry, hit text) with a count ; the hit text is what
//!   the hit argument probes in source order (a field of `self` / `me`, a `hit_*` method,
//!   a local closure `name()`, a local table) and the hit SET expands each `hit_*` method
//!   and local closure to the fields it probes. `H6_COUNTS` pins the site counts (outside the
//!   family, `walk_rtn_scopes`, `hier_resolve`, `decl_probe_key`). Since §5.2 Q-DECLKEY DK1-4b-2 a
//!   local closure that reads a walk's FOUND key (a `DeclKey`: `found_key_closure`) is a FOUND
//!   row of its own (entry column `<name>()`), so the stores of each found-key copy of a
//!   closure pair (E1.4: edge_gate.rs `other_kind`, held.rs `refused`) are pinned (R-H8 (g)).
//! - H6c the composites: g2b's census_g2b rule — per fn, in source order, every
//!   consult of a walk / binder entry, a stack accessor or a K1 class (ii) / (iii) field ;
//!   a row when the fn names two field / stack sources, or one and a walk entry (A), or two
//!   walk entries on one reduced first argument (C) ; per row its tier (D: two sources on
//!   one reduced argument, writes and the current-scope key entries `at_cur` / `show_miss`
//!   excluded, with the deleted `fq`'s spelling) and the hand class (g2b
//!   composites.tsv).
//! - HINL (§5.2 Q-NAMERES S5.3) the forced inline attributes: every `#[inline(always)]` /
//!   `#[inline(never)]` by the syntax node that owns it (file, kind, owner, always | never) with a
//!   count, a closure by its fn. A speed the walk was measured at rests on them, and an item written
//!   between an attribute and its fn takes it with nothing else failing. A const or static owner is
//!   refused, never a row (`HINL OWNER`) ; every such attribute of the text has an owner (`HINL
//!   UNREAD`). It does not say whether rustc follows them.
//! - HSPELT (§5.2 Q-NAMERES S5.3) the door uses made from a text: every `Use::spelt` (a call, or the fn
//!   named as a value) per (file, fn) with a count and a reason per site (hand, a word of `HSPELT_WHY`).
//!   A use made from an identifier (`Use::of`) carries its occurrence, one made from a text carries
//!   none, and no output tells the two apart: this list does. One the reader does not place is refused
//!   (`HSPELT UNREAD`), and so is a site more with no reason more (`HSPELT WHY`).
//! - H7 the fn-local name collections: every `let` whose declared collection type, or the
//!   collection its initializer constructs, names `String` or `str`, per (file, fn) with
//!   the bound names ; every `let` with no declared type whose initializer calls a crate fn
//!   whose declared return type is such a collection ; and the 26 readers' collections
//!   (g2b REPORT:70-75), each found by syntax where the list says it is.
//!
//! Part 2 (a second visitor, `Pass2`, reads a macro as g3's census did: a `matches!` with
//! its guard, else the arguments as an expression list, else the first expression):
//!
//! - HM the mints of scope-qualified text (the rows by syntax + the derived-fn rows, HAND):
//!   a mint fn call, a `format!` / `write!` glue literal, `.join(".")`, a separator push,
//!   a `cur_prefix.clone()` ; a mint inside a `matches!` guard counts (strings.rs). TAG
//!   (hand) = key / scope / segment / display / spelling.
//! - HS the key scans (the rows by syntax + HAND rows): an iteration over a `String`-keyed
//!   map / set field of `Elaborator` (the store set, HS_STORES, is itself computed and
//!   pinned) ; KIND and ENTRY (the disposition, g4 entries.tsv) are hand columns.
//! - HH the current-prefix reads: a probe of a store whose key is a current-scope read key
//!   (`<recv>.at_cur(..)` ; the rule still takes the deleted `fq`'s spelling), role
//!   whole / composite. It PINS today's sites ; it does not close the door: a read through
//!   a key the syntax does not see as minted from `cur_prefix` is not counted.
//! - HSEG the segment-text tests: a text test whose literal holds `.` `$` `[` `::`, any
//!   `strip_prefix`, a non-literal prefix / suffix test, `is_gen_scope_segment` ; TAG and
//!   UNIT (walk, DK1, DK3, B3a, B3k, RS1, `-` ; LS2 / LS4 / DK4 re-tagged by §5.2 Q-DECLKEY
//!   DK1-0, DELTA14 D1, R-F3) are hand columns.
//! - H5 the name-typed fields with g1's CLASS / CODE and a STORE column (hand).
//! - HD the display-chain fields' accesses (`Scopes`' `disp_chain`, `disp_root`,
//!   `disp_method` since LS2-d ; `DISPLAY_FIELDS` also takes the Elaborator's names before it,
//!   `block_scope`, `block_scope_root`, `cur_class_method`): read / write / init.
//! - HK the producers' scope kinds: per fn the `cur_prefix` writes (H3's sites), the
//!   `with_scope` calls and the `elaborate_instance` calls, KIND a hand column.
//!
//! Part 3 (a third walk, `HfWalk`, with positions as statement paths, and a path pass,
//! `HfFlow`, over each opener's block):
//!
//! - HF the shape of each `cur_prefix` write site (H3's, plan8 H3 / H5): per site the
//!   form, the saved binding, the ARG tokens, the opener's block and statement, each
//!   restore's and re-point's position, whether every restore sits in the opener's block,
//!   the exits between the opener and the last restore (leaving the region or local),
//!   every path's restore count where it leaves (the end of the block, a `return`, a `?`,
//!   a `break` / `continue` out of it), and the calls in between of fns that write the
//!   prefix or of a parameter / local ; PLAN8's class and a READ column are hand columns.
//!   HF_CALLS pins the `with_scope` / `elaborate_instance` calls by their scope argument.
//!   HF does not see a panic other than the four diverging macros, nor a write through a
//!   `&mut String` bound earlier.
//!
//! Part 4 (a fourth walk, `HoutW`, that carries each value's consumer down the tree ;
//! HT-SURF, the module-surface test of the same part, is `scope_surface.rs`):
//!
//! - HOUT where display / child-prefix text goes (DELTA9 J4, DELTA10 L5): every call of the
//!   display fns, `child_prefix` and `enter_frame_scope_root`, the `ProcIdent` /
//!   `InstanceInfo` / `CovgInstMeta` literals, the 9 saves and 9 restores of the three
//!   display fields, push_func's `m_path` producers and the `reported` set's lines, by
//!   (file, fn, what, arg, SINK) — SINK the first consumer above the value. It is HC's seed
//!   and LS2-d's prediction. It does not see a value carried through a helper fn's return
//!   (a sink is one level) nor an implicit format capture (`{name}` inside a literal does not
//!   count in LOCAL's uses).
//!
//! LS2a (§5.2 Q-LEXSCOPE, the module `crate::lexscope` and its funnel): H3 / HK / HF read a
//! funnel entry call `<recv>.lex.<entry>(..)` as the write it replaced, with the entry's name as
//! its form (`scope_restore(b)` / `scope_repoint(x)` as `cur_prefix = b / x`) ; the field inside
//! `lexscope/` is `Scopes`' own and is not a site ; HM's `curp` also reads the bridge copy
//! `<recv>.lex.cur_prefix_text().to_string()`. Three pins of the funnel itself, keyed by the
//! module's lists in `scope_surface.tables`:
//!
//! - HDBG the identifier `debug_assertions` occurs 0 times in lexscope's files ; its
//!   `debug_assert*!` calls by (file, fn, macro) with a count (DELTA9 N-8, DELTA10 N-g).
//! - HBR every call of a bridge entry (SURF_LEAVE's items) outside lexscope by (file, fn,
//!   entry, SINK) with a count, SINK as HOUT's (DELTA10 w1 ; TW-BR: a bridge that closes at a
//!   unit — L2 / L3 closed at RS1 ; L11 / L12 closed at DK3-b — may only fall ; L13, the permanent class of
//!   bare declared names (R-K3 q6), takes a row only with the unit that names it, as
//!   `bare_name_of_net`'s at §5.2 Q-DECLKEY DK3-a) ; and each SURF_LEAVE row closes `permanent`
//!   exactly when its id is one of `LEAVE_PERMANENT` (L0, L13, L14, L15 ; NP19-7). §5.2 Q-DECLKEY DK4: the
//!   row's end, `HBR_END` (L13's five reads ; since §5.2 Q-RTNSCOPE RS1, R's three closed, L14's two
//!   and L15's four) and `LEAVE_IDS_END` (L0, L13, L14, L15): a read off it or a SURF_LEAVE id off it fails
//!   `HBR END` by name, a re-pinned HBR table or not ; a read named twice in it fails `HBR END DUP`. The three
//!   lists are sections of scope_home.tables since PLAN-pinform C5 (moved out of this file's code: HBR_END an
//!   owned pin whose id column is a label, LEAVE_IDS_END / LEAVE_PERMANENT ruled exit lists).
//! - HC ARGS for every SURF_ENTER row of role to-scope, the token text of the argument at that
//!   parameter in every call of the entry, crate-wide, by (file, fn, callee, tokens) with a
//!   count (DELTA11 R4 N-8, DELTA12 S2 r4) ; the entry's name must be unique in the crate.
//!   LS3 (PLAN8 H2 (b)): and for every lexscope fn with a parameter whose type names
//!   `ScopeRef` (computed from lexscope's own signatures, at most one such parameter per fn:
//!   PLAN8 H2 (4)), the argument at that parameter, the same way.
//! - HC CARRY (LS3, PLAN8 H2 (c)) every call of `scope_carry` outside lexscope by (file, fn,
//!   SINK) with a count, SINK as HBR's ; a LOCAL sink (a carry bound by `let`) is pinned 0.
//! - HSHOW / HCALL (§5.2 Q-DECLKEY DK4) the calls outside lexscope, by (file, fn, entry) with a
//!   count, of `key_show` / `show_miss` (HSHOW: every display site, wherever its Shown goes) and
//!   of `hit_clk_refused` / `snapshot` and the wrappers `side_snapshot` / `side_restore`
//!   (HCALL) ; a row with no site is STALE.
//! - HKT (§5.2 Q-DECLKEY DK4) the key types and stores of lexscope/key.rs by shape (fields,
//!   attributes), every trait impl for one of them, and every `zn!` line with its trait list.
//!
//! A difference between a census and its table fails with the row and what to do: a NEW
//! row names the unit that owns it (the row of ROADMAP §5.2 that adds it) and enters this
//! table in the same commit ; a GONE row leaves the table in the commit that removes it.
//! A hand column (KIND, MODEL, ROLE, the H3 kinds, the H6c class) is a pin, not a census:
//! a row whose hand column is unknown gets one by reading, never by default.
//!
//! What the syntax does not see is REVIEW-ONLY: a walker reached through a closure
//! variable or a fn pointer, a macro body that does not parse as an expression list (H2
//! fails on one that names `Stmt`), a composite split over a helper, a collection built
//! by `.collect()` into an inferred type or inside a closure, a `cur_prefix` write
//! through a `&mut String` bound earlier, a hit probing a field through a receiver not
//! spelled `self` / `me` / `this`. An UNTYPED row's callee is matched by its simple
//! name over every crate fn, so a same-named fn of another return type also counts.
//!
//! The tables' sources (the oracle of each pin, W/scopebind): g1 walkers.tsv, g2b
//! catchalls.tsv / readers.tsv / composites.tsv / census.locals.tsv / REPORT.txt, g3
//! askers.tsv / REPORT.txt K5, plan3 walk_sites.txt, u0 t2/T2.txt, plan4 DELTA.txt D1,
//! read at main 87e48d99, where every census number equalled its source's (later units move
//! a table with the code they change). Part 2's: g1
//! fields.tsv, g3 mints.tsv / scans.tsv / k4_reads.tsv / fields_keyed.tsv /
//! name_keyed_fields.txt, g4 REPORT.txt (OWED-a, -d, -k, -r) and c/entries.tsv, plan6
//! DELTA6.txt F1 F2 F5 ; where one differs from the code the code is pinned (LS1 part 2's
//! REPORT lists the rows: HS's store set, HS's two HAND scans).
//!
//! Part 2 does not see: a mint, scan or probe written through a macro other than the
//! three forms above, through a receiver or a local not spelled as the rule says, or in
//! a helper the key travels through ; a HAND row is checked only for its fn (HM, HS) or its
//! fn plus the call (HS).
//!
//! Environment (a negative control's door, unset in the gate): `SCOPE_HOME_SRC` reads
//! another copy of the crate's `src` ; `SCOPE_HOME_DUMP=<dir>` writes each computed
//! census to `<dir>/<H>.tsv` before comparing. The PIN1 gate's doors (tests/pinform/mod.rs):
//! `PIN_SRC` (the census root, else this crate's `src`), `PIN_OLD` / `PIN_CUR` (the data
//! copies the role file routes each section to), `PIN_PRE_SRC` (the evidence's parent side).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Expr, Pat, Token, UseTree};

mod pinform;

// =====================================================================================
// The source
// =====================================================================================

struct Src {
    rel: String,
    text: String,
    file: syn::File,
}

fn src_dir() -> PathBuf {
    match std::env::var("SCOPE_HOME_SRC") {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => pinform::src_root(),
    }
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn has_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && match &a.meta {
                syn::Meta::List(l) => {
                    let s = l.tokens.to_string();
                    s.contains("test") && !s.contains("not")
                }
                _ => false,
            }
    })
}

/// The crate's source files, `#[cfg(test)] mod x;` files left out ; every file must parse.
fn load_src() -> Vec<Src> {
    load_dir(&src_dir())
}

/// A crate's source files under `dir`, as `load_src`.
fn load_dir(dir: &Path) -> Vec<Src> {
    let mut paths = Vec::new();
    rs_files(dir, &mut paths);
    let mut parsed = Vec::new();
    for p in &paths {
        let text =
            std::fs::read_to_string(p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
        let file = syn::parse_file(&text)
            .unwrap_or_else(|e| panic!("syn cannot parse {}: {e}", p.display()));
        parsed.push((p.clone(), text, file));
    }
    let mut excluded: Vec<PathBuf> = Vec::new();
    for (p, _, file) in &parsed {
        let stem = p.file_stem().expect("stem").to_string_lossy().to_string();
        let parent = p.parent().expect("parent").to_path_buf();
        let base = if stem == "lib" || stem == "mod" || stem == "main" {
            parent
        } else {
            parent.join(&stem)
        };
        for it in &file.items {
            if let syn::Item::Mod(m) = it {
                if m.content.is_none() && has_cfg_test(&m.attrs) {
                    let n = m.ident.to_string();
                    excluded.push(base.join(format!("{n}.rs")));
                    excluded.push(base.join(&n));
                }
            }
        }
    }
    parsed
        .into_iter()
        .filter(|(p, _, _)| !excluded.iter().any(|x| p.starts_with(x)))
        .map(|(p, text, file)| Src {
            rel: p
                .strip_prefix(dir)
                .expect("under src")
                .to_string_lossy()
                .replace('\\', "/"),
            text,
            file,
        })
        .collect()
}

/// Source with comments, string and char literals blanked (newlines kept), for finding
/// a fn's `fn <name>` line (this `syn` build has no span locations).
fn blank(src: &str) -> Vec<u8> {
    let b = src.as_bytes();
    let mut o = b.to_vec();
    let n = b.len();
    let fill = |o: &mut Vec<u8>, from: usize, to: usize| {
        for c in o.iter_mut().take(to.min(n)).skip(from) {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    let mut i = 0;
    while i < n {
        let c = b[i];
        if c == b'/' && i + 1 < n && b[i + 1] == b'/' {
            let s = i;
            while i < n && b[i] != b'\n' {
                i += 1;
            }
            fill(&mut o, s, i);
        } else if c == b'/' && i + 1 < n && b[i + 1] == b'*' {
            let s = i;
            let mut depth = 0;
            while i < n {
                if b[i] == b'/' && i + 1 < n && b[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if b[i] == b'*' && i + 1 < n && b[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            fill(&mut o, s, i);
        } else if c == b'r'
            && i + 1 < n
            && (b[i + 1] == b'"' || b[i + 1] == b'#')
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let s = i;
            let mut j = i + 1;
            let mut hashes = 0;
            while j < n && b[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < n && b[j] == b'"' {
                j += 1;
                while j < n {
                    if b[j] == b'"' {
                        let mut k = 0;
                        while k < hashes && j + 1 + k < n && b[j + 1 + k] == b'#' {
                            k += 1;
                        }
                        if k == hashes {
                            j += 1 + hashes;
                            break;
                        }
                    }
                    j += 1;
                }
                fill(&mut o, s, j);
                i = j;
            } else {
                i += 1;
            }
        } else if c == b'"' {
            let s = i;
            i += 1;
            while i < n && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
            fill(&mut o, s, i);
        } else if c == b'\'' {
            if i + 2 < n && b[i + 1] == b'\\' {
                let s = i;
                i += 2;
                while i < n && b[i] != b'\'' {
                    i += 1;
                }
                i += 1;
                fill(&mut o, s, i);
            } else if i + 2 < n && b[i + 2] == b'\'' {
                fill(&mut o, i, i + 3);
                i += 3;
            } else {
                let rest = &src[i + 1..];
                let mut it = rest.char_indices();
                if let (Some((_, ch)), Some((k, '\''))) = (it.next(), it.next()) {
                    if ch != '\'' {
                        fill(&mut o, i, i + 1 + k + 1);
                        i += 1 + k + 1;
                        continue;
                    }
                }
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    o
}

fn find_fn(blanked: &[u8], from: usize, name: &str) -> Option<usize> {
    let n = blanked.len();
    let mut i = from;
    while i + 2 < n {
        if &blanked[i..i + 2] == b"fn"
            && (i == 0 || !(blanked[i - 1].is_ascii_alphanumeric() || blanked[i - 1] == b'_'))
            && blanked[i + 2].is_ascii_whitespace()
        {
            let mut j = i + 2;
            while j < n && blanked[j].is_ascii_whitespace() {
                j += 1;
            }
            let k0 = j;
            while j < n && (blanked[j].is_ascii_alphanumeric() || blanked[j] == b'_') {
                j += 1;
            }
            if &blanked[k0..j] == name.as_bytes() {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

// =====================================================================================
// One pass over the source: per fn, what each census reads
// =====================================================================================

/// The 29 `ast::Stmt` variants.
const VARIANTS: &[&str] = &[
    "Blocking",
    "NonBlocking",
    "If",
    "Return",
    "Case",
    "For",
    "While",
    "Repeat",
    "Forever",
    "Block",
    "Fork",
    "SysTaskCall",
    "UserTaskCall",
    "RandomizeWith",
    "DelayCtrl",
    "EventCtrl",
    "EventTrigger",
    "Wait",
    "Disable",
    "WaitFork",
    "ConcurrentAssert",
    "Assign",
    "Deassign",
    "Force",
    "Release",
    "DeferredAssert",
    "CoverProperty",
    "Null",
    "Error",
];
/// The variants that hold a nested statement (the carriers).
const CARRIERS: &[&str] = &[
    "If",
    "Case",
    "For",
    "While",
    "Repeat",
    "Forever",
    "Block",
    "Fork",
    "DelayCtrl",
    "EventCtrl",
    "Wait",
    "DeferredAssert",
    "ConcurrentAssert",
];

/// H6: the walk family's entries ; the hit argument's place counted from the end. Since §5.2
/// Q-DECLKEY DK2 the four generic walks are private to lexscope/walk.rs: a site calls one of the
/// 23 named entries, which walk_call takes by name through `named_entry` (E-1c), not from this list.
const WALK_ENTRIES: &[(&str, usize)] = &[
    ("walk_scopes_key", 1),
    ("walk_scopes_key_shadowed", 1),
    ("walk_scopes_key_from", 1),
    ("scoped_key_at_or_above", 1),
    ("walk_scopes", 1),
    ("walk_rtn_scopes", 1),
    ("hier_resolve", 1),
    ("decl_probe_key", 1),
    ("walk_scopes_key_inner", 2),
    ("walk_out_from", 3),
];
/// H6: the five entries whose call sites were THE walk census (51) until §5.2 Q-DECLKEY DK2 ;
/// since DK2 the 51 sites call the named entries (`named_entry`, E-1c) and these names' calls
/// are the entries' own, in lexscope/walk.rs (H6A's rows, not SITE rows).
const WALK_SITE_ENTRIES: &[&str] = &[
    "walk_scopes_key",
    "walk_scopes_key_shadowed",
    "walk_scopes_key_from",
    "scoped_key_at_or_above",
    "walk_scopes",
];
/// H6: the fns that ARE the walk (a call inside one is the walk's own body).
const WALK_FAMILY: &[&str] = &[
    "walk_scopes",
    "walk_scopes_key",
    "walk_scopes_key_shadowed",
    "walk_scopes_key_inner",
    "walk_scopes_key_from",
    "scoped_key_at_or_above",
    "walk_out_from",
];
/// H6: a receiver that is the `Elaborator`.
const RECV: &[&str] = &["self", "me", "this"];
/// H6 (§5.2 Q-DECLKEY DK2, E-1c ; judge3 R6): the four generic walks, private to `lexscope/walk.rs`
/// since DK2, by NAME (not by their privacy: a `pub(super)` on one would drop it from a set read
/// off visibility). A named entry is ONE call of one of them.
const WALK_KINDS: &[&str] = &[
    "walk_scopes_key",
    "walk_scopes_key_shadowed",
    "walk_scopes_key_from",
    "scoped_key_at_or_above",
];
/// H6: a probe of a local table (`contains_at`: a Keyed / KeyedSet probed by an AtKey, the walk's
/// candidate since §5.2 Q-DECLKEY DK1-4b-1 — walk_scopes' `table.contains_at(k)` until DK2 deleted it ; the `_found`
/// verbs: a store probed by the key a walk FOUND, a DeclKey since DK1-4b-2).
const PROBE_METHODS: &[&str] = &[
    "contains_key",
    "contains_at",
    "contains_found",
    "get_found",
    "index_found",
    "contains",
    "get",
    "position",
    "get_key_value",
];

/// H6c (census_g2b): the walk / binder entries, the stack accessors, the K1 (ii) / (iii)
/// fields (last segment ; `name names nets funcs insts` left out as too generic).
const COMP_WALK: &[&str] = &[
    "walk_scopes_key",
    "walk_scopes_key_shadowed",
    "walk_scopes_key_from",
    "scoped_key_at_or_above",
    "walk_scopes",
    "lookup_scoped",
    "lookup_net_scoped",
    "lookup_net_unshadowed",
    "name_meta",
    "name_real",
    "bare_ident_route",
    "bare_name_binds_constant",
    "resolve_net",
    "pkg_body_var",
    "pkg_body_const_route",
    "bare_hit_is_shadowed_pkg_alias",
    "dotted_hit_is_pkg_alias",
    "block_local_declared_at",
    "block_local_covers",
    "walk_rtn_scopes",
    "fq",
    // §5.2 Q-DECLKEY DK1-3: fq's two forms (the read key, the message text), read as fq is
    "at_cur",
    "show_miss",
    "lval_write_net",
    "lookup_dotted_net",
];
const COMP_STACK: &[&str] = &[
    "subst_lookup",
    "out_subst_lookup",
    "dyn_subst_lookup",
    "formal_is_string",
];
const COMP_FIELDS: &[&str] = &[
    "bits_prescan",
    "local_decl_names",
    "scoped_block_locals",
    "coalesced_block_locals",
    "per_entry_block_locals",
    "const_call_fn",
    "frame_idx",
    "task_frame_idx",
    "task_arg_locals",
    "array_iter",
    "module_facts",
    "per_entry_in_scope",
    "hier_called_task_names",
    "md_return_fns",
    "cond_census",
    "func_table",
    "const_func_table",
    "const_fn_pkg",
    "decl_wins",
    "task_table",
    "rtn_pkg",
    "rtn_decl_scope",
    "rtn_decl_genvars",
    "gen_text_scopes",
    "decl_pos",
    "decl_block_locals",
    "inout_func_names",
    "body_write_func_names",
    "dyn_formal_func_names",
    "seq_table",
    "prop_table",
    "let_table",
    "class_table",
    "clocking_events",
    "subst",
    "out_subst",
    "dyn_subst",
    "formal_str",
    "disable_stack",
    "cover_types",
    "declared",
    "safe",
    "carrier_stems",
    "real_nets",
    "body_write_funcs",
    "per_name",
    "vector_ports",
    "env",
    "envw",
];
const COMP_MUT: &[&str] = &[
    "push",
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
    "drain",
    "pop",
    "entry",
    "take",
    "replace",
    "push_str",
    "swap_remove",
    "split_off",
];

/// H7: the collection types.
const COLL: &[&str] = &[
    "HashSet", "BTreeSet", "HashMap", "BTreeMap", "Vec", "VecDeque", "IndexMap", "IndexSet",
];

/// H3: a method that mutates a `String` in place.
const STRING_MUT: &[&str] = &[
    "push",
    "push_str",
    "insert",
    "insert_str",
    "truncate",
    "clear",
    "pop",
    "drain",
    "replace_range",
    "retain",
    "extend",
    "clone_from",
    "as_mut_str",
    "remove",
    "make_ascii_lowercase",
    "make_ascii_uppercase",
];

#[derive(Default, Clone)]
struct Uses {
    names: BTreeMap<String, Vec<String>>,
    globs: Vec<Vec<String>>,
}

fn flatten_use(prefix: &mut Vec<String>, t: &UseTree, out: &mut Uses) {
    match t {
        UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            flatten_use(prefix, &p.tree, out);
            prefix.pop();
        }
        UseTree::Name(n) => {
            let mut full = prefix.clone();
            full.push(n.ident.to_string());
            out.names.insert(n.ident.to_string(), full);
        }
        UseTree::Rename(r) => {
            let mut full = prefix.clone();
            full.push(r.ident.to_string());
            out.names.insert(r.rename.to_string(), full);
        }
        UseTree::Glob(_) => out.globs.push(prefix.clone()),
        UseTree::Group(g) => {
            for it in &g.items {
                flatten_use(prefix, it, out);
            }
        }
    }
}

fn block_uses(stmts: &[syn::Stmt]) -> Uses {
    let mut u = Uses::default();
    for s in stmts {
        if let syn::Stmt::Item(syn::Item::Use(iu)) = s {
            flatten_use(&mut Vec::new(), &iu.tree, &mut u);
        }
    }
    u
}

fn item_uses(items: &[syn::Item]) -> Uses {
    let mut u = Uses::default();
    for it in items {
        if let syn::Item::Use(iu) = it {
            flatten_use(&mut Vec::new(), &iu.tree, &mut u);
        }
    }
    u
}

fn is_ast_seg(s: &str) -> bool {
    s == "ast" || s == "hdl_ast"
}

fn is_ir_seg(s: &str) -> bool {
    s == "ir" || s == "sim_ir"
}

fn full_is_ast_stmt(full: &[String]) -> bool {
    full.last().is_some_and(|s| s == "Stmt") && full.iter().any(|s| is_ast_seg(s))
}

/// What the pass records per fn.
#[derive(Default)]
struct FnRec {
    file: String,
    qual: String,
    simple: String,
    line: usize,
    // H2
    variants: BTreeSet<String>,
    wildcard: usize,
    wildcard_guarded: usize,
    binding_arm: usize,
    self_call: bool,
    fens: bool,
    macro_unparsed_stmt: usize,
    calls: BTreeSet<String>,
    // H3: (form, block id the write sits in, the enclosing block ids)
    prefix_writes: Vec<(String, usize, Vec<usize>)>,
    // H6: (entry, probes as spelled)
    walk_calls: Vec<(String, Vec<String>)>,
    /// H6: local closures `let name = |..| ..` -> their probes
    local_closures: BTreeMap<String, Vec<String>>,
    /// H6 (§5.2 Q-DECLKEY DK1-4b-2): the local closures that read a walk's FOUND key (a
    /// DeclKey) -> their probes ; each is its own FOUND row (`found_key_closure`)
    found_closures: BTreeMap<String, Vec<String>>,
    /// H6 (§5.2 Q-DECLKEY DK1-6, DELTA17 F6 (3)): a name a second found-key closure is bound to
    /// in the same fn (a shadowing `let`) — `found_closures` would keep only the later one, so the
    /// h6 test FAILS on each (the guard in place of the silent collapse)
    found_dups: Vec<String>,
    /// H6 (§5.2 Q-DECLKEY DK1-6 round 2): a name a second local closure is bound to in the same
    /// fn — `local_closures` keeps only the later one's probes, so a hit calling `name()` would
    /// expand to the later's ; the h6 test FAILS on each such name a probe list calls (H6 DUP LOCAL)
    local_dups: Vec<String>,
    /// H6: the probes of the fn's own body (read for `hit_*` fns)
    self_probes: Vec<String>,
    // H6c: (kind W / S / F / Fw, entry, reduced first argument)
    asks: Vec<(String, String, String)>,
    /// H6c (§5.2 Q-NAMERES S5.3, RED-USE): a local bound to a door's `Use` -> the name text it carries
    use_args: BTreeMap<String, String>,
    /// H6c (S5.3, RED-USE): an Ident's name text -> the first local bound to it (`let n = &seg.name`)
    name_locals: BTreeMap<String, String>,
    // H7: (binding, type idents) of a String collection `let` ; untyped lets' callee
    str_locals: Vec<(String, String)>,
    untyped_calls: Vec<(String, String)>,
    let_names: Vec<String>,
    /// H7: the fn's declared return type names a collection and `String` / `str`
    returns_str_coll: bool,
    /// H6c (E-C) and H5_V: the fn's signature facts
    sig: SigFacts,
    /// E-W1' (§5.2 Q-LEXWALK): the silent forms in the fn, `(clause) form` (read for lexscope/body.rs)
    ew1: Vec<String>,
}

/// A fn's signature facts (H6c's ask kind, H5_V's doors): its visibility token (`vis_str`: a trait
/// impl's or a trait's fn has none, `priv`), the impl it sits in (the self type's and the trait's
/// last names, empty for a free fn or an inherent impl), its receiver and its OUT positions — the
/// return type and the type under `&mut` in each typed parameter.
#[derive(Default)]
struct SigFacts {
    vis: String,
    impl_ty: String,
    impl_trait: String,
    recv: &'static str,
    outs: Vec<syn::Type>,
}

fn sig_facts(
    vis: &syn::Visibility,
    sig: &syn::Signature,
    imp: Option<&(String, String)>,
) -> SigFacts {
    let mut outs = Vec::new();
    if let syn::ReturnType::Type(_, t) = &sig.output {
        outs.push((**t).clone());
    }
    let mut recv = "none";
    for a in &sig.inputs {
        match a {
            syn::FnArg::Receiver(r) => {
                recv = match (&r.reference, r.mutability) {
                    (Some(_), Some(_)) => "&mut self",
                    (Some(_), None) => "&self",
                    _ => "self",
                };
            }
            syn::FnArg::Typed(pt) => {
                if let syn::Type::Reference(rf) = &*pt.ty {
                    if rf.mutability.is_some() {
                        outs.push((*rf.elem).clone());
                    }
                }
            }
        }
    }
    let (impl_ty, impl_trait) = imp.cloned().unwrap_or_default();
    SigFacts {
        vis: vis_str(vis),
        impl_ty,
        impl_trait,
        recv,
        outs,
    }
}

/// An impl's self type and trait, each by its last name (`""` when absent).
fn impl_names(i: &syn::ItemImpl) -> (String, String) {
    let last = |p: &syn::Path| {
        p.segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default()
    };
    let ty = match &*i.self_ty {
        syn::Type::Path(p) => last(&p.path),
        _ => String::new(),
    };
    let tr = i
        .trait_
        .as_ref()
        .map(|(_, p, _)| last(p))
        .unwrap_or_default();
    (ty, tr)
}

struct Pass<'a> {
    file: String,
    uses: Vec<Uses>,
    stack: Vec<usize>,
    out: &'a mut Vec<FnRec>,
    blocks: Vec<usize>,
    next_block: usize,
    /// H7: struct fields per (struct name) seen in this file
    struct_fields: &'a mut Vec<(String, String, String)>,
    /// the enclosing impls' (self type, trait)
    impls: Vec<(String, String)>,
}

impl Pass<'_> {
    fn cur(&mut self) -> Option<&mut FnRec> {
        let i = *self.stack.last()?;
        Some(&mut self.out[i])
    }

    fn lookup_name(&self, n: &str) -> Option<&Vec<String>> {
        self.uses.iter().rev().find_map(|u| u.names.get(n))
    }

    fn glob_ast_stmt(&self) -> bool {
        self.uses
            .iter()
            .any(|u| u.globs.iter().any(|g| full_is_ast_stmt(g)))
    }

    /// The `ast::Stmt` variant a path names, if any (census_walkers.rs's resolution).
    fn stmt_variant(&self, path: &syn::Path) -> Option<String> {
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = segs.last()?.clone();
        if !VARIANTS.contains(&last.as_str()) {
            return None;
        }
        if segs.len() == 1 {
            if let Some(full) = self.lookup_name(&last) {
                let n = full.len();
                return (n >= 2 && full_is_ast_stmt(&full[..n - 1])).then_some(last);
            }
            return self.glob_ast_stmt().then_some(last);
        }
        let ty = &segs[segs.len() - 2];
        if segs.len() >= 3 && ty == "Stmt" {
            let pre = &segs[segs.len() - 3];
            if is_ast_seg(pre) {
                return Some(last);
            }
            if is_ir_seg(pre) {
                return None;
            }
        }
        if ty == "Stmt" && segs.len() == 2 {
            return match self.lookup_name("Stmt") {
                Some(full) if full_is_ast_stmt(full) => Some(last),
                _ => None,
            };
        }
        if segs.len() == 2 {
            if let Some(full) = self.lookup_name(ty) {
                if full_is_ast_stmt(full) {
                    return Some(last);
                }
            }
            return None;
        }
        if ty == "Stmt" && segs[..segs.len() - 2].iter().any(|s| is_ast_seg(s)) {
            return Some(last);
        }
        None
    }

    fn scan_pat(&mut self, p: &Pat) -> bool {
        match p {
            Pat::Struct(ps) => {
                let mut hit = false;
                if let Some(v) = self.stmt_variant(&ps.path) {
                    hit = true;
                    if let Some(c) = self.cur() {
                        c.variants.insert(v);
                    }
                }
                for fp in &ps.fields {
                    hit |= self.scan_pat(&fp.pat);
                }
                hit
            }
            Pat::TupleStruct(pt) => {
                let mut hit = false;
                if let Some(v) = self.stmt_variant(&pt.path) {
                    hit = true;
                    if let Some(c) = self.cur() {
                        c.variants.insert(v);
                    }
                }
                for e in &pt.elems {
                    hit |= self.scan_pat(e);
                }
                hit
            }
            Pat::Path(pp) => match self.stmt_variant(&pp.path) {
                Some(v) => {
                    if let Some(c) = self.cur() {
                        c.variants.insert(v);
                    }
                    true
                }
                None => false,
            },
            Pat::Or(po) => po.cases.iter().fold(false, |h, c| self.scan_pat(c) | h),
            Pat::Reference(r) => self.scan_pat(&r.pat),
            Pat::Paren(r) => self.scan_pat(&r.pat),
            Pat::Type(t) => self.scan_pat(&t.pat),
            Pat::Ident(i) => i.subpat.as_ref().is_some_and(|(_, s)| self.scan_pat(s)),
            Pat::Tuple(t) => t.elems.iter().fold(false, |h, e| self.scan_pat(e) | h),
            Pat::Slice(t) => t.elems.iter().fold(false, |h, e| self.scan_pat(e) | h),
            _ => false,
        }
    }

    /// E-W1' (§5.2 Q-LEXWALK): does `path` name an hdl-ast item — a `Stmt` variant, a path through
    /// `ast` / `hdl_ast`, a name a `use` of one brought in, or a capitalised name under a glob of one?
    fn ast_path(&self, path: &syn::Path) -> bool {
        if self.stmt_variant(path).is_some() {
            return true;
        }
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if segs.iter().any(|s| is_ast_seg(s)) {
            return true;
        }
        let Some(first) = segs.first() else {
            return false;
        };
        if self
            .lookup_name(first)
            .is_some_and(|full| full.iter().any(|s| is_ast_seg(s)))
        {
            return true;
        }
        first.chars().next().is_some_and(char::is_uppercase)
            && self
                .uses
                .iter()
                .any(|u| u.globs.iter().any(|g| g.iter().any(|s| is_ast_seg(s))))
    }

    /// E-W1': does the pattern name an hdl-ast path anywhere in it?
    fn pat_names_ast(&self, p: &Pat) -> bool {
        match p {
            Pat::Struct(ps) => {
                self.ast_path(&ps.path) || ps.fields.iter().any(|f| self.pat_names_ast(&f.pat))
            }
            Pat::TupleStruct(pt) => {
                self.ast_path(&pt.path) || pt.elems.iter().any(|e| self.pat_names_ast(e))
            }
            Pat::Path(pp) => self.ast_path(&pp.path),
            Pat::Or(po) => po.cases.iter().any(|c| self.pat_names_ast(c)),
            Pat::Reference(r) => self.pat_names_ast(&r.pat),
            Pat::Paren(r) => self.pat_names_ast(&r.pat),
            Pat::Type(t) => self.pat_names_ast(&t.pat),
            Pat::Ident(i) => i
                .subpat
                .as_ref()
                .is_some_and(|(_, s)| self.pat_names_ast(s)),
            Pat::Tuple(t) => t.elems.iter().any(|e| self.pat_names_ast(e)),
            Pat::Slice(t) => t.elems.iter().any(|e| self.pat_names_ast(e)),
            _ => false,
        }
    }

    /// E-W1' (ii): the positions in `p` that name an hdl-ast path, and those that hold a catch-all
    /// (`(position, is _, guarded)`) ; a position is the chain of (constructor, element index), a
    /// tuple's element `()#i` and a slice's element `[]#i` included.
    fn ew1_positions(
        &self,
        p: &Pat,
        at: &mut Vec<String>,
        guarded: bool,
        ast_at: &mut Vec<Vec<String>>,
        wild_at: &mut Vec<(Vec<String>, bool, bool)>,
    ) {
        if let Some(w) = catch_all(p) {
            wild_at.push((at.clone(), w, guarded));
            return;
        }
        match p {
            Pat::Or(po) => {
                for c in &po.cases {
                    self.ew1_positions(c, at, guarded, ast_at, wild_at);
                }
            }
            Pat::Type(t) => self.ew1_positions(&t.pat, at, guarded, ast_at, wild_at),
            Pat::Reference(r) => self.ew1_positions(&r.pat, at, guarded, ast_at, wild_at),
            Pat::Paren(r) => self.ew1_positions(&r.pat, at, guarded, ast_at, wild_at),
            Pat::Ident(i) => {
                if let Some((_, sp)) = &i.subpat {
                    self.ew1_positions(sp, at, guarded, ast_at, wild_at);
                }
            }
            Pat::Path(pp) if self.ast_path(&pp.path) => ast_at.push(at.clone()),
            Pat::Struct(ps) if self.ast_path(&ps.path) => ast_at.push(at.clone()),
            Pat::TupleStruct(pt) => {
                if self.ast_path(&pt.path) {
                    ast_at.push(at.clone());
                }
                let ctor = pt
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");
                for (i, e) in pt.elems.iter().enumerate() {
                    at.push(format!("{ctor}#{i}"));
                    self.ew1_positions(e, at, guarded, ast_at, wild_at);
                    at.pop();
                }
            }
            Pat::Tuple(t) => {
                for (i, e) in t.elems.iter().enumerate() {
                    at.push(format!("()#{i}"));
                    self.ew1_positions(e, at, guarded, ast_at, wild_at);
                    at.pop();
                }
            }
            Pat::Slice(t) => {
                for (i, e) in t.elems.iter().enumerate() {
                    at.push(format!("[]#{i}"));
                    self.ew1_positions(e, at, guarded, ast_at, wild_at);
                    at.pop();
                }
            }
            _ => {}
        }
    }

    fn ew1(&mut self, clause: &str, form: &str) {
        if let Some(c) = self.cur() {
            c.ew1.push(format!("({clause}) {form}"));
        }
    }

    fn push_fn(
        &mut self,
        attrs: &[syn::Attribute],
        vis: &syn::Visibility,
        sig: &syn::Signature,
        in_impl: bool,
    ) -> bool {
        if has_cfg_test(attrs) {
            return false;
        }
        let simple = sig.ident.to_string();
        let qual = match self.stack.last() {
            Some(&o) => format!("{}::{}", self.out[o].qual, simple),
            None => simple.clone(),
        };
        let sig_f = sig_facts(vis, sig, self.impls.last().filter(|_| in_impl));
        let returns_str_coll = match &sig.output {
            syn::ReturnType::Type(_, t) => {
                let ids = type_idents(t);
                ids.iter().any(|i| COLL.contains(&i.as_str()))
                    && ids.iter().any(|i| i == "String" || i == "str")
            }
            syn::ReturnType::Default => false,
        };
        // RED-USE (S5.3): a parameter of type `Use` is a use whose text is its own name (THREADED)
        let mut use_args = BTreeMap::new();
        for a in &sig.inputs {
            if let syn::FnArg::Typed(t) = a {
                if let Pat::Ident(i) = &*t.pat {
                    if type_idents(&t.ty).iter().any(|n| n == "Use") {
                        use_args.insert(i.ident.to_string(), i.ident.to_string());
                    }
                }
            }
        }
        self.out.push(FnRec {
            file: self.file.clone(),
            qual,
            simple,
            returns_str_coll,
            sig: sig_f,
            use_args,
            ..Default::default()
        });
        self.stack.push(self.out.len() - 1);
        true
    }

    fn ask(&mut self, kind: &str, entry: String, arg: String) {
        if let Some(c) = self.cur() {
            c.asks.push((kind.to_string(), entry, arg));
        }
    }

    fn prefix_write(&mut self, form: &str) {
        let inner = self.blocks.last().copied().unwrap_or(0);
        let all = self.blocks.clone();
        if let Some(c) = self.cur() {
            // inside the module the field is `Scopes`' own (LS2a): its writes are the
            // entries' bodies (HT-SURF's BODY-ALL), not sites ; the entry calls count
            if in_lexscope(&c.file) && !is_lex_entry_name(form) {
                return;
            }
            c.prefix_writes.push((form.to_string(), inner, all));
        }
    }

    fn walk_call(&mut self, name: &str, args: &[&Expr]) {
        // §5.2 Q-DECLKEY DK2 (E-1c): a named entry is a walk entry with no hit argument — the
        // entry IS the hit, its probes the arm of the closure it hands on (E-2c)
        if let Some(e) = named_entry(name) {
            let probes = e.probes.clone();
            if let Some(c) = self.cur() {
                c.walk_calls.push((name.to_string(), probes));
            }
            return;
        }
        let Some(&(_, from_end)) = WALK_ENTRIES.iter().find(|(n, _)| *n == name) else {
            return;
        };
        let probes = if args.len() >= from_end {
            probes_of(args[args.len() - from_end])
        } else {
            Vec::new()
        };
        if let Some(c) = self.cur() {
            c.walk_calls.push((name.to_string(), probes));
        }
    }
}

/// H6 / H6A (§5.2 Q-DECLKEY DK2, E-1c / E-2c): a named entry of `lexscope/walk.rs` — its kind (the
/// generic walk it calls) and its arm (`probes_of` the closure it hands on, in source order).
#[derive(Clone, Debug, PartialEq, Eq)]
struct NamedEntry {
    kind: String,
    probes: Vec<String>,
}

/// H6: what the reader of one walk file answers: every named entry, by name, or the forms it refuses ; never both (§5.2
/// Q-NAMERES S5.3, premise 3 G2). A set that left a refused entry out would read as if the code had lost that entry, and
/// every census that asks it would move with the refusal, not with the code. The field is private to this module, so a
/// reader has two ways: `entries`, which fails the asking test while a form is refused, and `refusals`, which gives no
/// entry. ENTRY_READERS lists who asks the second.
mod h6_answer {
    use super::{finish, pinform, NamedEntry};
    use std::collections::BTreeMap;

    pub(super) struct EntrySet(Result<BTreeMap<String, NamedEntry>, Vec<String>>);

    impl EntrySet {
        pub(super) fn new(entries: BTreeMap<String, NamedEntry>, refused: Vec<String>) -> Self {
            EntrySet(if refused.is_empty() {
                Ok(entries)
            } else {
                Err(refused)
            })
        }

        /// The entries. A refused form leaves none to read: the test that asks fails here with one PIN1 line,
        /// `refused:H6 (..)`, and compares no row.
        pub(super) fn entries(&self) -> &BTreeMap<String, NamedEntry> {
            match &self.0 {
                Ok(entries) => entries,
                Err(m) => {
                    let why = format!(
                        "{} form(s) of lexscope/walk.rs: {}",
                        m.len(),
                        m.join(" ;; ")
                    );
                    finish(
                        &pinform::test_name(),
                        &[pinform::refused("scope_home", "H6", &why)],
                    );
                    unreachable!("finish fails on a message")
                }
            }
        }

        /// The refused forms ; empty when every form was read.
        pub(super) fn refusals(&self) -> &[String] {
            match &self.0 {
                Ok(_) => &[],
                Err(m) => m,
            }
        }
    }
}
use h6_answer::EntrySet;

/// H6 (§5.2 Q-NAMERES S5.3, E-1c v2): the fn of lexscope/walk.rs whose `match` holds the named entries'
/// walks (their arms) ; its walk calls are H6A's rows, not SITE rows. This and the two lists after it are
/// ruled sections of scope_home.tables.
fn arm_fn() -> String {
    col0("ARM_FN")[0].clone()
}
/// H6 (S5.3): the methods of `impl Use` (the use a door takes: its occurrence and its spelling) ;
/// any other non-private fn of the walk's file is a named entry or `is_gen_scope_segment`.
fn use_methods() -> Vec<String> {
    col0("USE_METHODS")
}
/// H6 (S5.3): the doors that are no entry of the walk's file (the wrappers outside it) ; ARM_FN's
/// match answers them `None` in ONE arm.
fn wrapper_wants() -> Vec<String> {
    col0("WRAPPER_WANTS")
}
/// the first column of a one-column section
fn col0(s: &str) -> Vec<String> {
    table(&tables::get(s))
        .into_iter()
        .map(|r| r[0].clone())
        .collect()
}

/// H6 (§5.2 Q-DECLKEY DK2, E-1c ; v2 §5.2 Q-NAMERES S5.3): the named entries of one walk file and
/// the messages of rules `H6 ENTRY FORM` (EVERY non-private fn of the file is a named entry, but
/// `is_gen_scope_segment` and the methods of `impl Use` in USE_METHODS: signature `(&self, [prefix:
/// &crate::ScopeRef,] u: &Use<'_>) -> Option<DeclKey>`, body the three statements `let ans =
/// self.<ARM_FN>(u, Want::<V>, None | Some(prefix)); self.name_seen(Want::<V>, u, &ans); ans` with
/// one `V`, no two entries of one `V`), `H6 RESOLVE FORM` (ARM_FN is `let name = u.name;` then ONE
/// `match w` with no guard, no wildcard: an arm `Want::<V> =>` ONE method call `self.<walk>(..,
/// |k| ..)` of one of WALK_KINDS with a one-parameter closure literal last and `name` / `prefix?,
/// name` before it, or the wrapper arm `Want::Bare | Want::Scoped | Want::NetScoped => None`) and
/// `H6 ARM BLIND` (A2, on the entry's arm closure: its probe list is not empty ; every method call
/// on the receiver is a `hit_*` lane and every call on a receiver's field is `contains_at`). An
/// entry's kind and probes are its arm's.
fn entries_of(rel: &str, file: &syn::File) -> EntrySet {
    // DK2's one-call entries (no ARM_FN, no `impl Use`), read until the source has moved: S5.3b and S5.3c
    let v2 = file.items.iter().any(|i| match i {
        syn::Item::Impl(i) => {
            i.items.iter().any(|f| matches!(f, syn::ImplItem::Fn(f) if f.sig.ident == arm_fn()))
                || matches!(&*i.self_ty, syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Use"))
        }
        _ => false,
    });
    if !v2 {
        return entries_of_pre(rel, file);
    }
    struct Blind(Vec<String>);
    impl<'ast> Visit<'ast> for Blind {
        fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
            let meth = m.method.to_string();
            if is_recv(&m.receiver) && !meth.starts_with("hit_") {
                self.0.push(format!(
                    "a method of the receiver that is no `hit_*` lane: `{meth}`"
                ));
            }
            if let Expr::Field(f) = &*m.receiver {
                if is_recv(&f.base) && meth != "contains_at" {
                    self.0
                        .push(format!("a field read by `{meth}`, not `contains_at`"));
                }
            }
            visit::visit_expr_method_call(self, m);
        }
    }
    fn on_self(e: &Expr) -> bool {
        matches!(e, Expr::Path(p) if p.qself.is_none() && p.path.is_ident("self"))
    }
    fn is_ident(e: &Expr, n: &str) -> bool {
        matches!(e, Expr::Path(p) if p.qself.is_none() && p.attrs.is_empty() && p.path.is_ident(n))
    }
    /// `Want::<V>` (two segments, no arguments) -> V
    fn want_of_path(p: &syn::Path) -> Option<String> {
        (p.leading_colon.is_none()
            && p.segments.len() == 2
            && p.segments[0].ident == "Want"
            && p.segments
                .iter()
                .all(|s| matches!(s.arguments, syn::PathArguments::None)))
        .then(|| p.segments[1].ident.to_string())
    }
    fn want_of(e: &Expr) -> Option<String> {
        match e {
            Expr::Path(p) if p.qself.is_none() => want_of_path(&p.path),
            _ => None,
        }
    }
    /// the entry's body: `let ans = self.ARM_FN(u, Want::V, None | Some(prefix)); self.name_seen(Want::V,
    /// u, &ans); ans` -> V
    fn entry_body(block: &syn::Block, prefix: bool) -> Option<String> {
        let [syn::Stmt::Local(l), syn::Stmt::Expr(Expr::MethodCall(h), Some(_)), syn::Stmt::Expr(tail, None)] =
            block.stmts.as_slice()
        else {
            return None;
        };
        let ans = matches!(&l.pat, Pat::Ident(i) if i.ident == "ans" && i.by_ref.is_none()
            && i.mutability.is_none() && i.subpat.is_none());
        let init = l.init.as_ref().filter(|i| i.diverge.is_none())?;
        let Expr::MethodCall(r) = &*init.expr else {
            return None;
        };
        let r_args: Vec<&Expr> = r.args.iter().collect();
        let third = match (prefix, r_args.get(2)) {
            (false, Some(e)) => is_ident(e, "None"),
            (true, Some(Expr::Call(c))) => {
                is_ident(&c.func, "Some") && c.args.len() == 1 && is_ident(&c.args[0], "prefix")
            }
            _ => false,
        };
        let v = want_of(r_args.get(1)?)?;
        let h_args: Vec<&Expr> = h.args.iter().collect();
        let hook = h.method == "name_seen"
            && on_self(&h.receiver)
            && h.turbofish.is_none()
            && h_args.len() == 3
            && want_of(h_args[0]).as_deref() == Some(v.as_str())
            && is_ident(h_args[1], "u")
            && matches!(h_args[2], Expr::Reference(x) if x.mutability.is_none() && is_ident(&x.expr, "ans"));
        (ans && r.method == arm_fn()
            && on_self(&r.receiver)
            && r.turbofish.is_none()
            && r_args.len() == 3
            && is_ident(r_args[0], "u")
            && third
            && hook
            && is_ident(tail, "ans"))
        .then_some(v)
    }
    /// ARM_FN's arms: V -> (walk kind, its non-closure arguments' form, the closure) ; messages
    fn arms_of(
        f: &syn::ImplItemFn,
        rel: &str,
        msgs: &mut Vec<String>,
    ) -> BTreeMap<String, (String, bool, syn::ExprClosure)> {
        let a_fn = arm_fn();
        let mut out = BTreeMap::new();
        let bad = |msgs: &mut Vec<String>, why: &str| {
            msgs.push(format!(
                "H6 RESOLVE FORM  {rel} · {a_fn}: {why} — `{a_fn}` is `let name = u.name;` then ONE `match w` \
                 whose arms are `Want::<V> => self.<walk>(.., |k| ..)` (ONE call of one of the four generic walks \
                 ({}), a one-parameter closure literal last, `name` or `prefix?, name` before it) or the wrapper arm \
                 `Want::{} => None` — no guard, no wildcard, no block, no second call",
                WALK_KINDS.join(", "),
                wrapper_wants().join(" | Want::")
            ))
        };
        let [syn::Stmt::Local(l), syn::Stmt::Expr(Expr::Match(m), None)] = f.block.stmts.as_slice()
        else {
            bad(
                msgs,
                "its body is not `let name = u.name;` and a tail `match`",
            );
            return out;
        };
        let name_ok = matches!(&l.pat, Pat::Ident(i) if i.ident == "name" && i.by_ref.is_none()
            && i.mutability.is_none() && i.subpat.is_none())
            && l.init.as_ref().is_some_and(|i| {
                i.diverge.is_none()
                    && matches!(&*i.expr, Expr::Field(fl) if is_ident(&fl.base, "u")
                    && matches!(&fl.member, syn::Member::Named(n) if n == "name"))
            });
        if !name_ok || !is_ident(&m.expr, "w") {
            bad(msgs, "its body is not `let name = u.name;` and `match w`");
            return out;
        }
        let mut wrapper_seen = false;
        for arm in &m.arms {
            if arm.guard.is_some() {
                bad(msgs, "an arm with a guard");
                continue;
            }
            let pats: Vec<&Pat> = match &arm.pat {
                Pat::Or(o) if o.leading_vert.is_none() => o.cases.iter().collect(),
                p => vec![p],
            };
            let wants: Option<Vec<String>> = pats
                .iter()
                .map(|p| match p {
                    Pat::Path(pp) if pp.qself.is_none() => want_of_path(&pp.path),
                    _ => None,
                })
                .collect();
            let Some(wants) = wants else {
                bad(
                    msgs,
                    "an arm whose pattern is not `Want::<V>` (or the wrappers' `|`)",
                );
                continue;
            };
            if wants.len() > 1 {
                let mut a = wants.clone();
                a.sort();
                let mut b = wrapper_wants();
                b.sort();
                if a != b || !is_ident(&arm.body, "None") || wrapper_seen {
                    bad(
                        msgs,
                        "an or-pattern arm that is not the wrappers' `=> None`",
                    );
                }
                wrapper_seen = true;
                continue;
            }
            let v = wants[0].clone();
            let Expr::MethodCall(c) = &*arm.body else {
                bad(
                    msgs,
                    &format!("the arm of `Want::{v}` is not ONE method call"),
                );
                continue;
            };
            let kind = c.method.to_string();
            let args: Vec<&Expr> = c.args.iter().collect();
            let Some((Expr::Closure(clo), before)) = args.split_last().map(|(l, b)| (*l, b)) else {
                bad(
                    msgs,
                    &format!("the arm of `Want::{v}` hands on no closure literal"),
                );
                continue;
            };
            let prefix = match before {
                [n] if is_ident(n, "name") => false,
                [p, n]
                    if is_ident(n, "name")
                        && matches!(p, Expr::Try(t) if is_ident(&t.expr, "prefix")) =>
                {
                    true
                }
                _ => {
                    bad(msgs, &format!("the arm of `Want::{v}` passes other arguments than `name` / `prefix?, name`"));
                    continue;
                }
            };
            if !(on_self(&c.receiver)
                && c.turbofish.is_none()
                && clo.inputs.len() == 1
                && WALK_KINDS.contains(&kind.as_str()))
            {
                bad(msgs, &format!("the arm of `Want::{v}` is not ONE call of one of the four generic walks on `self`"));
                continue;
            }
            if out.insert(v.clone(), (kind, prefix, clo.clone())).is_some() {
                bad(msgs, &format!("two arms of `Want::{v}`"));
            }
        }
        out
    }
    struct V<'r> {
        rel: &'r str,
        imp: String,
        arms: BTreeMap<String, (String, bool, syn::ExprClosure)>,
        wants: BTreeMap<String, String>,
        out: BTreeMap<String, NamedEntry>,
        msgs: Vec<String>,
    }
    impl V<'_> {
        fn read(&mut self, vis: &syn::Visibility, sig: &syn::Signature, block: &syn::Block) {
            let name = sig.ident.to_string();
            if matches!(vis, syn::Visibility::Inherited) || name == "is_gen_scope_segment" {
                return;
            }
            if self.imp == "Use" {
                if !use_methods().contains(&name) {
                    self.msgs.push(format!(
                        "H6 ENTRY FORM  {} · Use::{name}: a non-private method of `Use` off USE_METHODS — a door's use \
                         carries its occurrence and its spelling ; a new accessor is named in USE_METHODS with its unit",
                        self.rel
                    ));
                }
                return;
            }
            let a_fn = arm_fn();
            let prefix = sig.inputs.len() == 3;
            if !entry_sig(sig) {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: a non-private fn of the walk's file whose signature is not an entry's \
                     — `(&self, [prefix: &crate::ScopeRef,] u: &Use<'_>) -> Option<DeclKey>`, no generic, no where \
                     clause, no other parameter (a predicate parameter hands the hit set back to the caller)",
                    self.rel
                ));
                return;
            }
            let Some(v) = entry_body(block, prefix) else {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: a non-private fn of the walk's file whose body is not the three \
                     statements `let ans = self.{a_fn}(u, Want::<V>, {}); self.name_seen(Want::<V>, u, &ans); ans` \
                     with one `V` — a named entry asks {a_fn} for its door and reports the answer, and a non-private \
                     fn of this file is a named entry, `is_gen_scope_segment` or a USE_METHODS method of `Use`",
                    self.rel,
                    if prefix { "Some(prefix)" } else { "None" }
                ));
                return;
            };
            if let Some(other) = self.wants.insert(v.clone(), name.clone()) {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: `Want::{v}` is also `{other}`'s door — one entry per door",
                    self.rel
                ));
            }
            let Some((kind, arm_prefix, c)) = self.arms.get(&v).cloned() else {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: `Want::{v}` has no walk arm in `{a_fn}`",
                    self.rel
                ));
                return;
            };
            if arm_prefix != prefix {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: the entry's `prefix` and its arm's `prefix?` disagree",
                    self.rel
                ));
            }
            let probes = probes_of(&Expr::Closure(c.clone()));
            let mut b = Blind(Vec::new());
            b.visit_expr(&c.body);
            if probes.is_empty() {
                b.0.push("no probe".to_string());
            }
            for why in b.0 {
                self.msgs.push(format!(
                    "H6 ARM BLIND  {} · {name}: {why} — an entry's closure is `<recv>.<field>.contains_at(k)` \
                     or a `hit_*` lane call, so its stores can be read",
                    self.rel
                ));
            }
            if self
                .out
                .insert(name.clone(), NamedEntry { kind, probes })
                .is_some()
            {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: two entries of one name",
                    self.rel
                ));
            }
        }
    }
    fn impl_name(i: &syn::ItemImpl) -> String {
        match &*i.self_ty {
            syn::Type::Path(p) => p
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }
    impl<'ast> Visit<'ast> for V<'_> {
        fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
            let saved = std::mem::replace(&mut self.imp, impl_name(i));
            visit::visit_item_impl(self, i);
            self.imp = saved;
        }
        fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
            self.read(&f.vis, &f.sig, &f.block);
            visit::visit_impl_item_fn(self, f);
        }
        fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
            self.read(&f.vis, &f.sig, &f.block);
            visit::visit_item_fn(self, f);
        }
    }
    // first: ARM_FN's arms (a private fn of an inherent impl of the file)
    let a_fn = arm_fn();
    let mut msgs = Vec::new();
    let mut arms = BTreeMap::new();
    let mut found = 0;
    for it in &file.items {
        if let syn::Item::Impl(i) = it {
            if i.trait_.is_some() {
                continue;
            }
            for ii in &i.items {
                if let syn::ImplItem::Fn(f) = ii {
                    if f.sig.ident == arm_fn() {
                        found += 1;
                        if !matches!(f.vis, syn::Visibility::Inherited) {
                            msgs.push(format!(
                                "H6 RESOLVE FORM  {rel} · {a_fn}: not private — the entries' arms are asked through the entries"
                            ));
                        }
                        arms = arms_of(f, rel, &mut msgs);
                    }
                }
            }
        }
    }
    let mut v = V {
        rel,
        imp: String::new(),
        arms,
        wants: BTreeMap::new(),
        out: BTreeMap::new(),
        msgs,
    };
    v.visit_file(file);
    if found > 1 {
        v.msgs.push(format!(
            "H6 RESOLVE FORM  {rel} · {a_fn}: {found} fns of that name"
        ));
    }
    if !v.out.is_empty() || found > 0 {
        for k in v.arms.keys() {
            if !v.wants.contains_key(k) {
                v.msgs.push(format!(
                    "H6 RESOLVE FORM  {rel} · {a_fn}: the arm of `Want::{k}` is no entry's door — remove it"
                ));
            }
        }
    }
    EntrySet::new(v.out, v.msgs)
}

/// H6 v1 (§5.2 Q-DECLKEY DK2): an entry is ONE call of its walk with its closure ; S5.3d drops it
fn entries_of_pre(rel: &str, file: &syn::File) -> EntrySet {
    struct Blind(Vec<String>);
    impl<'ast> Visit<'ast> for Blind {
        fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
            let meth = m.method.to_string();
            if is_recv(&m.receiver) && !meth.starts_with("hit_") {
                self.0.push(format!(
                    "a method of the receiver that is no `hit_*` lane: `{meth}`"
                ));
            }
            if let Expr::Field(f) = &*m.receiver {
                if is_recv(&f.base) && meth != "contains_at" {
                    self.0
                        .push(format!("a field read by `{meth}`, not `contains_at`"));
                }
            }
            visit::visit_expr_method_call(self, m);
        }
    }
    struct V<'r> {
        rel: &'r str,
        out: BTreeMap<String, NamedEntry>,
        msgs: Vec<String>,
    }
    impl V<'_> {
        fn read(&mut self, vis: &syn::Visibility, sig: &syn::Signature, block: &syn::Block) {
            let name = sig.ident.to_string();
            if matches!(vis, syn::Visibility::Inherited) || name == "is_gen_scope_segment" {
                return;
            }
            if !entry_sig_pre(sig) {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: a non-private fn of the walk's file whose signature is not an entry's \
                     — `(&self, [prefix: &crate::ScopeRef,] name: &str) -> Option<DeclKey>`, no generic, no where \
                     clause, no other parameter (a predicate parameter hands the hit set back to the caller)",
                    self.rel
                ));
                return;
            }
            let form = match block.stmts.as_slice() {
                [syn::Stmt::Expr(Expr::MethodCall(m), None)] => {
                    let kind = m.method.to_string();
                    let on_self = matches!(&*m.receiver, Expr::Path(p)
                        if p.qself.is_none() && p.path.is_ident("self"));
                    match m.args.last() {
                        Some(Expr::Closure(c))
                            if on_self
                                && m.turbofish.is_none()
                                && c.inputs.len() == 1
                                && WALK_KINDS.contains(&kind.as_str()) =>
                        {
                            Some((kind, c))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            let Some((kind, c)) = form else {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: a non-private fn of the walk's file whose body is not ONE call \
                     `self.<walk>(.., |k| ..)` of one of the four generic walks ({}) with a one-parameter closure \
                     literal last — a named entry is that call alone (no `let`, no `if`, no second call, no named fn, \
                     no inner walk), and a non-private fn of this file is a named entry or `is_gen_scope_segment`",
                    self.rel,
                    WALK_KINDS.join(", ")
                ));
                return;
            };
            let probes = probes_of(&Expr::Closure(c.clone()));
            let mut b = Blind(Vec::new());
            b.visit_expr(&c.body);
            if probes.is_empty() {
                b.0.push("no probe".to_string());
            }
            for why in b.0 {
                self.msgs.push(format!(
                    "H6 ARM BLIND  {} · {name}: {why} — an entry's closure is `<recv>.<field>.contains_at(k)` \
                     or a `hit_*` lane call, so its stores can be read",
                    self.rel
                ));
            }
            if self
                .out
                .insert(name.clone(), NamedEntry { kind, probes })
                .is_some()
            {
                self.msgs.push(format!(
                    "H6 ENTRY FORM  {} · {name}: two entries of one name",
                    self.rel
                ));
            }
        }
    }
    impl<'ast> Visit<'ast> for V<'_> {
        fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
            self.read(&f.vis, &f.sig, &f.block);
            visit::visit_impl_item_fn(self, f);
        }
        fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
            self.read(&f.vis, &f.sig, &f.block);
            visit::visit_item_fn(self, f);
        }
    }
    let mut v = V {
        rel,
        out: BTreeMap::new(),
        msgs: Vec::new(),
    };
    v.visit_file(file);
    EntrySet::new(v.out, v.msgs)
}

fn entry_sig_pre(sig: &syn::Signature) -> bool {
    fn path_is(t: &syn::Type, want: &[&str]) -> bool {
        matches!(t, syn::Type::Path(p) if p.qself.is_none()
            && p.path.leading_colon.is_none()
            && p.path.segments.len() == want.len()
            && p.path.segments.iter().zip(want).all(|(s, w)| s.ident == w
                && matches!(s.arguments, syn::PathArguments::None)))
    }
    fn arg_is(a: &syn::FnArg, name: &str, want: &[&str]) -> bool {
        let syn::FnArg::Typed(t) = a else {
            return false;
        };
        matches!(&*t.pat, syn::Pat::Ident(i) if i.ident == name && i.by_ref.is_none()
            && i.mutability.is_none() && i.subpat.is_none())
            && matches!(&*t.ty, syn::Type::Reference(r) if r.mutability.is_none()
                && r.lifetime.is_none() && path_is(&r.elem, want))
    }
    let recv = matches!(sig.inputs.first(), Some(syn::FnArg::Receiver(r))
        if r.reference.as_ref().is_some_and(|(_, l)| l.is_none())
            && r.mutability.is_none() && r.colon_token.is_none());
    let rest: Vec<&syn::FnArg> = sig.inputs.iter().skip(1).collect();
    let args = match rest.as_slice() {
        [n] => arg_is(n, "name", &["str"]),
        [p, n] => arg_is(p, "prefix", &["crate", "ScopeRef"]) && arg_is(n, "name", &["str"]),
        _ => false,
    };
    let ret = match &sig.output {
        syn::ReturnType::Type(_, t) => match &**t {
            syn::Type::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
                let s = &p.path.segments[0];
                s.ident == "Option"
                    && matches!(&s.arguments, syn::PathArguments::AngleBracketed(a)
                        if a.args.len() == 1
                            && matches!(&a.args[0], syn::GenericArgument::Type(t) if path_is(t, &["DeclKey"])))
            }
            _ => false,
        },
        syn::ReturnType::Default => false,
    };
    recv && args
        && ret
        && sig.generics.params.is_empty()
        && sig.generics.where_clause.is_none()
        && sig.constness.is_none()
        && sig.asyncness.is_none()
        && sig.unsafety.is_none()
        && sig.abi.is_none()
        && sig.variadic.is_none()
}

/// H6 (E-1c, A1c's signature clause ; v2 S5.3): `(&self, [prefix: &crate::ScopeRef,] u: &Use<'_>) ->
/// Option<DeclKey>`, no generic, no where clause, not const / async / unsafe.
fn entry_sig(sig: &syn::Signature) -> bool {
    fn path_is(t: &syn::Type, want: &[&str]) -> bool {
        matches!(t, syn::Type::Path(p) if p.qself.is_none()
            && p.path.leading_colon.is_none()
            && p.path.segments.len() == want.len()
            && p.path.segments.iter().zip(want).all(|(s, w)| s.ident == w
                && matches!(s.arguments, syn::PathArguments::None)))
    }
    /// `Use<'_>` (or `Use`): one segment, at most the elided lifetime
    fn use_is(t: &syn::Type) -> bool {
        matches!(t, syn::Type::Path(p) if p.qself.is_none()
        && p.path.leading_colon.is_none()
        && p.path.segments.len() == 1
        && p.path.segments[0].ident == "Use"
        && match &p.path.segments[0].arguments {
            syn::PathArguments::None => true,
            syn::PathArguments::AngleBracketed(a) => a.args.len() == 1
                && matches!(&a.args[0], syn::GenericArgument::Lifetime(l) if l.ident == "_"),
            syn::PathArguments::Parenthesized(_) => false,
        })
    }
    fn arg_is(a: &syn::FnArg, name: &str, ok: &dyn Fn(&syn::Type) -> bool) -> bool {
        let syn::FnArg::Typed(t) = a else {
            return false;
        };
        matches!(&*t.pat, syn::Pat::Ident(i) if i.ident == name && i.by_ref.is_none()
            && i.mutability.is_none() && i.subpat.is_none())
            && matches!(&*t.ty, syn::Type::Reference(r) if r.mutability.is_none()
                && r.lifetime.is_none() && ok(&r.elem))
    }
    let recv = matches!(sig.inputs.first(), Some(syn::FnArg::Receiver(r))
        if r.reference.as_ref().is_some_and(|(_, l)| l.is_none())
            && r.mutability.is_none() && r.colon_token.is_none());
    let rest: Vec<&syn::FnArg> = sig.inputs.iter().skip(1).collect();
    let scope = |t: &syn::Type| path_is(t, &["crate", "ScopeRef"]);
    let args = match rest.as_slice() {
        [u] => arg_is(u, "u", &use_is),
        [p, u] => arg_is(p, "prefix", &scope) && arg_is(u, "u", &use_is),
        _ => false,
    };
    let ret = match &sig.output {
        syn::ReturnType::Type(_, t) => match &**t {
            syn::Type::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
                let s = &p.path.segments[0];
                s.ident == "Option"
                    && matches!(&s.arguments, syn::PathArguments::AngleBracketed(a)
                        if a.args.len() == 1
                            && matches!(&a.args[0], syn::GenericArgument::Type(t) if path_is(t, &["DeclKey"])))
            }
            _ => false,
        },
        syn::ReturnType::Default => false,
    };
    recv && args
        && ret
        && sig.generics.params.is_empty()
        && sig.generics.where_clause.is_none()
        && sig.constness.is_none()
        && sig.asyncness.is_none()
        && sig.unsafety.is_none()
        && sig.abi.is_none()
        && sig.variadic.is_none()
}

/// H6 (E-1c): the named entries of SRC/lexscope/walk.rs, read once per test binary ; every name list
/// keyed on a walk's method name (WALK_ENTRIES, WALK_SITE_ENTRIES, COMP_WALK as the entry's kind,
/// MINT_CALLS, HH_WALK) also takes these names (P68), so a 24th entry is an H6A row, not a list
/// someone forgot.
fn named_entries() -> &'static EntrySet {
    static E: std::sync::OnceLock<EntrySet> = std::sync::OnceLock::new();
    E.get_or_init(|| {
        let p = src_dir().join("lexscope/walk.rs");
        let text =
            std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
        let f = syn::parse_file(&text)
            .unwrap_or_else(|e| panic!("syn cannot parse {}: {e}", p.display()));
        entries_of("lexscope/walk.rs", &f)
    })
}

/// H6 (E-1c): the named entries of SRC/lexscope/walk.rs, for every reader but H6's own test, which prints the refusals
/// one by one.
fn entries() -> &'static BTreeMap<String, NamedEntry> {
    named_entries().entries()
}

/// H6 (E-1c): the named entry `name`, if it is one.
fn named_entry(name: &str) -> Option<&'static NamedEntry> {
    entries().get(name)
}

/// The funnel's openers (LS2a, §5.2 Q-LEXSCOPE): `<recv>.lex.<entry>(..)` moves the current
/// scope and returns its `Saved` ; after LS2 a write site is the same row with the entry's
/// name as its form (PLAN8 H5 LS1 part 2). LS3 adds `scope_swap`, the re-entry of a carried
/// scope (`&ScopeRef`) ; LS3b `swap_to_mark`, the re-entry of a mark's scope. §5.2 Q-ESCATOM
/// EA1 adds `scope_enter_seg`, `scope_enter` with the producer's segment record.
const LEX_OPENERS: &[&str] = &[
    "scope_swap_text",
    "scope_swap_empty",
    "scope_swap_pkg",
    "scope_swap_def",
    "scope_reenter_init",
    "scope_enter",
    "scope_enter_chain",
    "scope_enter_seg",
    "scope_hold",
    "scope_swap",
    "swap_to_mark",
];
/// The funnel's closer and its re-point (inside an open pair).
const LEX_CLOSERS: &[&str] = &["scope_restore", "scope_repoint"];

fn is_lex_entry_name(n: &str) -> bool {
    LEX_OPENERS.contains(&n) || LEX_CLOSERS.contains(&n)
}

/// A file of the module `crate::lexscope`.
fn in_lexscope(file: &str) -> bool {
    file.starts_with("lexscope/")
}

/// `<recv>.lex.<entry>(..)` for a funnel entry: the entry's name.
fn lex_entry(m: &syn::ExprMethodCall) -> Option<String> {
    let n = m.method.to_string();
    let on_lex = matches!(&*m.receiver, Expr::Field(f) if matches!(&f.member, syn::Member::Named(i) if i == "lex"));
    (on_lex && is_lex_entry_name(&n)).then_some(n)
}

/// `true` when `e` is `<recv>.cur_prefix`.
fn is_prefix_field(e: &Expr) -> bool {
    match e {
        Expr::Field(f) => matches!(&f.member, syn::Member::Named(i) if i == "cur_prefix"),
        Expr::Paren(p) => is_prefix_field(&p.expr),
        _ => false,
    }
}

/// `&mut <recv>.cur_prefix`.
fn is_mut_prefix_ref(e: &Expr) -> bool {
    match e {
        Expr::Reference(r) => r.mutability.is_some() && is_prefix_field(&r.expr),
        Expr::Paren(p) => is_mut_prefix_ref(&p.expr),
        _ => false,
    }
}

fn type_idents(t: &syn::Type) -> Vec<String> {
    let mut out = Vec::new();
    type_idents_into(t, &mut out);
    out
}

fn type_idents_into(t: &syn::Type, out: &mut Vec<String>) {
    match t {
        syn::Type::Path(p) => {
            if let Some(q) = &p.qself {
                type_idents_into(&q.ty, out);
            }
            path_idents(&p.path, out);
        }
        syn::Type::Reference(r) => type_idents_into(&r.elem, out),
        syn::Type::Slice(r) => type_idents_into(&r.elem, out),
        syn::Type::Array(r) => type_idents_into(&r.elem, out),
        syn::Type::Paren(r) => type_idents_into(&r.elem, out),
        syn::Type::Group(r) => type_idents_into(&r.elem, out),
        syn::Type::Tuple(tt) => {
            for e in &tt.elems {
                type_idents_into(e, out);
            }
        }
        syn::Type::ImplTrait(it) => {
            for b in &it.bounds {
                if let syn::TypeParamBound::Trait(tb) = b {
                    path_idents(&tb.path, out);
                }
            }
        }
        _ => {}
    }
}

fn path_idents(p: &syn::Path, out: &mut Vec<String>) {
    for seg in &p.segments {
        out.push(seg.ident.to_string());
        if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
            for ga in &a.args {
                if let syn::GenericArgument::Type(t) = ga {
                    type_idents_into(t, out);
                }
            }
        }
    }
}

/// H7: the type idents of the collection an initializer constructs: `X::new()` /
/// `X::<T>::new()` / `X::with_capacity()` / `X::default()` / `X::from(..)` (X a
/// collection), `.collect::<T>()`, through `.clone()`.
fn init_coll_idents(e: &Expr) -> Option<Vec<String>> {
    match e {
        Expr::Call(c) => {
            let Expr::Path(p) = &*c.func else { return None };
            let segs = &p.path.segments;
            if segs.len() >= 2 && COLL.contains(&segs[segs.len() - 2].ident.to_string().as_str()) {
                let mut ids = Vec::new();
                path_idents(&p.path, &mut ids);
                return Some(ids);
            }
            None
        }
        Expr::MethodCall(m) if m.method == "collect" => {
            let mut ids = vec!["collect".to_string()];
            if let Some(tf) = &m.turbofish {
                for a in &tf.args {
                    if let syn::GenericArgument::Type(t) = a {
                        type_idents_into(t, &mut ids);
                    }
                }
            }
            Some(ids)
        }
        Expr::MethodCall(m) if m.method == "clone" => init_coll_idents(&m.receiver),
        Expr::Paren(p) => init_coll_idents(&p.expr),
        _ => None,
    }
}

/// H7: the callee a `let` initializer calls at its head (through `?`, `&`, parens and
/// `.clone()` / `.unwrap()` / `.unwrap_or_default()` / `.into_iter().collect()`-free
/// wrappers): a path call's last segment or a method's name.
fn init_callee(e: &Expr) -> Option<String> {
    match e {
        Expr::Call(c) => match &*c.func {
            Expr::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
            _ => None,
        },
        Expr::MethodCall(m)
            if matches!(
                m.method.to_string().as_str(),
                "clone" | "unwrap" | "unwrap_or_default" | "to_owned"
            ) =>
        {
            init_callee(&m.receiver)
        }
        Expr::MethodCall(m) => Some(m.method.to_string()),
        Expr::Try(t) => init_callee(&t.expr),
        Expr::Reference(r) => init_callee(&r.expr),
        Expr::Paren(p) => init_callee(&p.expr),
        _ => None,
    }
}

fn pat_names(p: &Pat, out: &mut Vec<String>) {
    match p {
        Pat::Ident(i) => out.push(i.ident.to_string()),
        Pat::Type(t) => pat_names(&t.pat, out),
        Pat::Reference(r) => pat_names(&r.pat, out),
        Pat::Paren(r) => pat_names(&r.pat, out),
        Pat::Tuple(t) => t.elems.iter().for_each(|e| pat_names(e, out)),
        Pat::TupleStruct(t) => t.elems.iter().for_each(|e| pat_names(e, out)),
        Pat::Struct(s) => s.fields.iter().for_each(|f| pat_names(&f.pat, out)),
        Pat::Slice(s) => s.elems.iter().for_each(|e| pat_names(e, out)),
        _ => {}
    }
}

/// H6c (census_g2b): the reduced form of a first argument.
fn red(e: &Expr) -> String {
    match e {
        Expr::Path(p) => p
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default(),
        Expr::Field(f) => {
            let m = match &f.member {
                syn::Member::Named(i) => i.to_string(),
                syn::Member::Unnamed(i) => i.index.to_string(),
            };
            let b = red(&f.base);
            if b == "self" || b.is_empty() {
                m
            } else {
                format!("{b}.{m}")
            }
        }
        Expr::Index(i) => format!("{}[..]", red(&i.expr)),
        Expr::Reference(r) => red(&r.expr),
        Expr::Paren(p) => red(&p.expr),
        Expr::Unary(u) => red(&u.expr),
        Expr::MethodCall(m)
            if matches!(
                m.method.to_string().as_str(),
                "as_str" | "clone" | "to_string" | "as_ref" | "as_deref" | "to_owned" | "unwrap"
            ) =>
        {
            red(&m.receiver)
        }
        Expr::MethodCall(m) => format!("{}.{}()", red(&m.receiver), m.method),
        Expr::Lit(_) => "lit".into(),
        Expr::Call(_) => "call()".into(),
        Expr::Macro(m) => format!(
            "{}!",
            m.mac
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default()
        ),
        _ => "?".into(),
    }
}

/// H6c (§5.2 Q-NAMERES S5.3, RED-USE): `<..>::Use::of(x)` / `<..>::Use::spelt(e)` -> (ctor, its argument)
fn use_ctor(c: &syn::ExprCall) -> Option<(&'static str, &Expr)> {
    let Expr::Path(p) = &*c.func else {
        return None;
    };
    let n = p.path.segments.len();
    if n < 2 || p.path.segments[n - 2].ident != "Use" || c.args.len() != 1 {
        return None;
    }
    match p.path.segments[n - 1].ident.to_string().as_str() {
        "of" => Some(("of", &c.args[0])),
        "spelt" => Some(("spelt", &c.args[0])),
        _ => None,
    }
}

/// H6c (§5.2 Q-NAMERES S5.3, RED-USE): the name text a door's use argument carries, as the argument
/// PRE's call passed (H6c's reduced argument): `Use::of(x)` -> x's `.name` ; `Use::spelt(e)` -> e ;
/// the joined form `if .. { Use::of(..) } else { Use::spelt(e) }` -> e (both branches carry that text) ;
/// a local bound to a Use -> its text ; through `&` and parentheses. `None`: not a use.
fn red_use(e: &Expr, use_args: &BTreeMap<String, String>) -> Option<String> {
    fn tail(b: &syn::Block) -> Option<&Expr> {
        match b.stmts.as_slice() {
            [syn::Stmt::Expr(e, None)] => Some(e),
            _ => None,
        }
    }
    match e {
        Expr::Reference(r) => red_use(&r.expr, use_args),
        Expr::Paren(p) => red_use(&p.expr, use_args),
        Expr::Call(c) => match use_ctor(c)? {
            ("of", a) => Some(format!("{}.name", red(a))),
            (_, a) => Some(red(a)),
        },
        Expr::If(i) => {
            let (_, els) = i.else_branch.as_ref()?;
            let then_e = tail(&i.then_branch)?;
            let else_e = match &**els {
                Expr::Block(b) => tail(&b.block)?,
                _ => return None,
            };
            let spelt =
                |x: &Expr| matches!(x, Expr::Call(c) if matches!(use_ctor(c), Some(("spelt", _))));
            let of =
                |x: &Expr| matches!(x, Expr::Call(c) if matches!(use_ctor(c), Some(("of", _))));
            match (of(then_e) && spelt(else_e), spelt(then_e) && of(else_e)) {
                (true, _) => red_use(else_e, use_args),
                (_, true) => red_use(then_e, use_args),
                _ => None,
            }
        }
        Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
            use_args.get(&p.path.segments[0].ident.to_string()).cloned()
        }
        _ => None,
    }
}

fn comp_field(e: &Expr) -> Option<String> {
    if let Expr::Field(f) = e {
        if let syn::Member::Named(i) = &f.member {
            let n = i.to_string();
            if COMP_FIELDS.contains(&n.as_str()) {
                return Some(n);
            }
        }
    }
    None
}

fn is_recv(e: &Expr) -> bool {
    matches!(e, Expr::Path(p) if p.path.segments.len() == 1 && RECV.contains(&p.path.segments[0].ident.to_string().as_str()))
}

fn single_path(e: &Expr) -> Option<String> {
    match e {
        Expr::Path(p) if p.path.segments.len() == 1 && p.qself.is_none() => {
            Some(p.path.segments[0].ident.to_string())
        }
        _ => None,
    }
}

/// H6 (§5.2 Q-DECLKEY DK1-6 round 2): the free fns and the methods of the module besides the
/// `_found` entries that take a found key (a DeclKey parameter): an untyped closure parameter
/// handed to one reads a FOUND key. h6's census of lexscope's fns with a DeclKey parameter FAILS
/// on one these lists and the `_found` suffix do not cover (H6 FOUND TAKER).
const FOUND_FNS: &[&str] = &["key_same", "found_text"];
const FOUND_METHODS: &[&str] = &[
    "gen_binding_encloses",
    "alias_iface_port",
    // §5.2 Q-DECLKEY DK3-b: moved into lexscope/hier.rs (L12 closed)
    "key_spells_indexed_singleton",
];
/// H6 (§5.2 Q-DECLKEY DK3-b round 2): the methods of `impl DeclKey` with a `self` receiver — an
/// untyped closure parameter that is their receiver reads a FOUND key. h6's census of DeclKey's
/// receiver methods FAILS on one off this list (H6 FOUND TAKER), and on a name here no such method
/// has (H6 FOUND TAKER STALE).
const FOUND_RECV_METHODS: &[&str] = &["is_formed_as", "is_formed_at", "has_func_segment"];

/// H6 (§5.2 Q-DECLKEY DK1-6 round 2): the closure a `let` binds, through a reference, a paren
/// and a block's tail (`let c = { let p = &self.x; move |k| p.contains_found(k) };`).
fn closure_of(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Closure(_) => Some(e),
        Expr::Paren(p) => closure_of(&p.expr),
        Expr::Group(g) => closure_of(&g.expr),
        Expr::Reference(r) => closure_of(&r.expr),
        Expr::Block(b) => match b.block.stmts.last() {
            Some(syn::Stmt::Expr(t, None)) => closure_of(t),
            _ => None,
        },
        _ => None,
    }
}

/// H6 (§5.2 Q-DECLKEY DK1-4b-2): a closure reads a walk's FOUND key through its first parameter
/// when that parameter is typed `DeclKey` (by value or by reference) or, untyped, when the body
/// hands it to a `_found` entry, to `key_same`, or asks it a FOUND_RECV_METHODS method (a
/// closure typed anything else, e.g. `|me: &Self|` around its own walk, is not one) ; round 2:
/// FOUND_FNS / FOUND_METHODS are the other takers, the closure may sit behind `&`, a paren or a
/// block's tail (closure_of). REVIEW-ONLY:
/// a found key read by a fn (not a closure), a closure whose parameter is a pattern, or one that
/// only hands its key on to another closure ; and (§5.2 Q-DECLKEY DK1-5a, DELTA16 R-H12 note 3)
/// two found-key closures bound to ONE name in one fn (a shadowing `let`) would be one FOUND row
/// (`found_closures` is keyed by the binding name) — since §5.2 Q-DECLKEY DK1-6 (DELTA17 F6 (3))
/// the h6 test FAILS on it (`FnRec::found_dups`, rule H6 DUP FOUND), so no store goes unpinned.
fn found_key_closure(e: &Expr) -> bool {
    struct F<'n>(&'n str, bool);
    fn names(e: &Expr, n: &str) -> bool {
        match e {
            Expr::Reference(r) => names(&r.expr, n),
            Expr::Paren(p) => names(&p.expr, n),
            other => single_path(other).is_some_and(|p| p == n),
        }
    }
    impl<'ast> Visit<'ast> for F<'_> {
        fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
            let meth = m.method.to_string();
            if ((meth.ends_with("_found") || FOUND_METHODS.contains(&meth.as_str()))
                && m.args.iter().any(|a| names(a, self.0)))
                || (FOUND_RECV_METHODS.contains(&meth.as_str()) && names(&m.receiver, self.0))
            {
                self.1 = true;
            }
            visit::visit_expr_method_call(self, m);
        }
        fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
            if single_path(&c.func).is_some_and(|n| FOUND_FNS.contains(&n.as_str()))
                && c.args.iter().any(|a| names(a, self.0))
            {
                self.1 = true;
            }
            visit::visit_expr_call(self, c);
        }
    }
    let Some(Expr::Closure(c)) = closure_of(e) else {
        return false;
    };
    let (pat, ty) = match c.inputs.first() {
        Some(Pat::Type(pt)) => (&*pt.pat, Some(&*pt.ty)),
        Some(p) => (p, None),
        None => return false,
    };
    if let Some(mut ty) = ty {
        while let syn::Type::Reference(r) = ty {
            ty = &r.elem;
        }
        return matches!(ty, syn::Type::Path(tp)
            if tp.path.segments.last().is_some_and(|l| l.ident == "DeclKey"));
    }
    let Pat::Ident(pi) = pat else {
        return false;
    };
    let n = pi.ident.to_string();
    let mut f = F(&n, false);
    f.visit_expr(&c.body);
    f.1
}

/// H6: what a hit argument probes, in source order (duplicates dropped): a field of the
/// `Elaborator` receiver, a `hit_*` method of it, a local fn / closure called `name()`, a
/// local table probed (`table.contains_key(k)`), or a bare name passed as the hit.
fn probes_of(e: &Expr) -> Vec<String> {
    struct P(Vec<String>);
    impl P {
        fn add(&mut self, s: String) {
            if !self.0.contains(&s) {
                self.0.push(s);
            }
        }
    }
    impl<'ast> Visit<'ast> for P {
        fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
            if is_recv(&f.base) {
                if let syn::Member::Named(i) = &f.member {
                    self.add(i.to_string());
                    return;
                }
            }
            visit::visit_expr_field(self, f);
        }
        fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
            let meth = m.method.to_string();
            if is_recv(&m.receiver) && meth.starts_with("hit_") {
                self.add(meth);
            } else if let Some(local) = single_path(&m.receiver) {
                if !RECV.contains(&local.as_str()) && PROBE_METHODS.contains(&meth.as_str()) {
                    self.add(local);
                }
            }
            visit::visit_expr_method_call(self, m);
        }
        fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
            if let Some(n) = single_path(&c.func) {
                self.add(format!("{n}()"));
            }
            visit::visit_expr_call(self, c);
        }
    }
    let mut p = P(Vec::new());
    match e {
        Expr::Closure(c) => p.visit_expr(&c.body),
        Expr::Reference(r) => match &*r.expr {
            Expr::Field(_) => p.visit_expr(&r.expr),
            other => {
                if let Some(n) = single_path(other) {
                    p.add(n);
                } else {
                    p.visit_expr(other);
                }
            }
        },
        other => {
            if let Some(n) = single_path(other) {
                p.add(n);
            } else {
                p.visit_expr(other);
            }
        }
    }
    p.0
}

impl<'ast> Visit<'ast> for Pass<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if self.push_fn(&f.attrs, &f.vis, &f.sig, false) {
            visit::visit_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if self.push_fn(&f.attrs, &f.vis, &f.sig, true) {
            visit::visit_impl_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if self.push_fn(&f.attrs, &syn::Visibility::Inherited, &f.sig, false) {
            visit::visit_trait_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if !has_cfg_test(&i.attrs) {
            self.impls.push(impl_names(i));
            visit::visit_item_impl(self, i);
            self.impls.pop();
        }
    }
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if has_cfg_test(&m.attrs) {
            return;
        }
        if let Some((_, items)) = &m.content {
            self.uses.push(item_uses(items));
            visit::visit_item_mod(self, m);
            self.uses.pop();
        }
    }
    fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
        if has_cfg_test(&s.attrs) {
            return;
        }
        let owner = self
            .stack
            .last()
            .map(|&i| self.out[i].qual.clone())
            .unwrap_or_else(|| "-".into());
        if let syn::Fields::Named(nf) = &s.fields {
            for f in &nf.named {
                if let Some(id) = &f.ident {
                    self.struct_fields
                        .push((owner.clone(), s.ident.to_string(), id.to_string()));
                }
            }
        }
        visit::visit_item_struct(self, s);
    }
    fn visit_block(&mut self, b: &'ast syn::Block) {
        self.next_block += 1;
        self.blocks.push(self.next_block);
        self.uses.push(block_uses(&b.stmts));
        visit::visit_block(self, b);
        self.uses.pop();
        self.blocks.pop();
    }
    fn visit_expr_match(&mut self, m: &'ast syn::ExprMatch) {
        let mut stmt_match = false;
        for arm in &m.arms {
            stmt_match |= self.scan_pat(&arm.pat);
        }
        if stmt_match {
            let (mut w, mut wg, mut b) = (0, 0, 0);
            for arm in &m.arms {
                match catch_all(&arm.pat) {
                    Some(true) if arm.guard.is_none() => w += 1,
                    Some(false) if arm.guard.is_none() => b += 1,
                    Some(_) => wg += 1,
                    None => {}
                }
            }
            if let Some(c) = self.cur() {
                c.wildcard += w;
                c.wildcard_guarded += wg;
                c.binding_arm += b;
            }
        }
        // E-W1' (ii): a catch-all (`_`, a bare binding, guarded or not) at a pattern position where,
        // or above which, an arm of the same match names an hdl-ast path — the same position, such
        // as `Some(_)` beside `Some(ast::Stmt::Null(_))`, or an ancestor, such as a whole-arm `_`
        // beside `Some(ast::Stmt::Null(_))` ; a struct field `name: _` is not a position
        let mut ast_at: Vec<Vec<String>> = Vec::new();
        let mut wild_at: Vec<(Vec<String>, bool, bool)> = Vec::new();
        for arm in &m.arms {
            self.ew1_positions(
                &arm.pat,
                &mut Vec::new(),
                arm.guard.is_some(),
                &mut ast_at,
                &mut wild_at,
            );
        }
        for (pos, wild, guarded) in wild_at {
            if ast_at.iter().any(|a| a.starts_with(&pos)) {
                self.ew1(
                    "ii",
                    match (guarded, wild) {
                        (true, _) => "a guarded catch-all arm",
                        (false, true) => "a `_` arm",
                        (false, false) => "a binding arm",
                    },
                );
            }
        }
        visit::visit_expr_match(self, m);
    }
    fn visit_expr_let(&mut self, l: &'ast syn::ExprLet) {
        self.scan_pat(&l.pat);
        // E-W1' (iii): `if let` / `while let` on an hdl-ast path
        if self.pat_names_ast(&l.pat) {
            self.ew1("iii", "`if let` / `while let`");
        }
        visit::visit_expr_let(self, l);
    }
    fn visit_pat_rest(&mut self, r: &'ast syn::PatRest) {
        // E-W1' (i): a rest pattern `..`, in any pattern
        self.ew1("i", "a rest pattern `..`");
        visit::visit_pat_rest(self, r);
    }
    fn visit_local(&mut self, l: &'ast syn::Local) {
        self.scan_pat(&l.pat);
        // E-W1' (iii): `let … else` on an hdl-ast path
        if l.init.as_ref().is_some_and(|i| i.diverge.is_some()) && self.pat_names_ast(&l.pat) {
            self.ew1("iii", "`let … else`");
        }
        let mut names = Vec::new();
        pat_names(&l.pat, &mut names);
        let first = names.first().cloned().unwrap_or_else(|| "<pat>".into());
        // H6c (S5.3, RED-USE): `let u = Use::of(..)` / `Use::spelt(..)` -> its text ; `let n = &x.name`
        // -> n names that text
        if let (Some(init), [_]) = (&l.init, names.as_slice()) {
            let uses = self.cur().map(|c| c.use_args.clone()).unwrap_or_default();
            let t = red_use(&init.expr, &uses);
            let plain = red(&init.expr);
            if let Some(c) = self.cur() {
                match t {
                    Some(t) => {
                        c.use_args.insert(first.clone(), t);
                    }
                    None if plain.ends_with(".name") => {
                        c.name_locals.entry(plain).or_insert_with(|| first.clone());
                    }
                    // `let name = u.spelling()` of a Use `u`: name spells u's text
                    None if plain.ends_with(".spelling()")
                        && c.use_args
                            .contains_key(plain.trim_end_matches(".spelling()")) =>
                    {
                        let t = c.use_args[plain.trim_end_matches(".spelling()")].clone();
                        c.name_locals.entry(t).or_insert_with(|| first.clone());
                    }
                    None => {}
                }
            }
        }
        // H6: a local closure, for expanding a hit that calls it
        if let Some(init) = &l.init {
            // round 2: a closure through `&`, a paren or a block's tail is one too (closure_of)
            if let Some(clo) = closure_of(&init.expr) {
                let probes = probes_of(clo);
                let found = found_key_closure(clo);
                if let Some(c) = self.cur() {
                    if found
                        && c.found_closures
                            .insert(first.clone(), probes.clone())
                            .is_some()
                    {
                        c.found_dups.push(first.clone());
                    }
                    if c.local_closures.insert(first.clone(), probes).is_some() {
                        c.local_dups.push(first.clone());
                    }
                }
            }
        }
        // H7
        let declared = if let Pat::Type(pt) = &l.pat {
            Some(type_idents(&pt.ty))
        } else {
            None
        };
        let ids = match &declared {
            Some(ids) if ids.iter().any(|i| COLL.contains(&i.as_str())) => Some(ids.clone()),
            Some(_) => None,
            None => l.init.as_ref().and_then(|i| init_coll_idents(&i.expr)),
        };
        let str_coll = ids
            .as_ref()
            .is_some_and(|ids| ids.iter().any(|i| i == "String" || i == "str"));
        let untyped_callee = if declared.is_none() && ids.is_none() {
            l.init.as_ref().and_then(|i| init_callee(&i.expr))
        } else {
            None
        };
        if let Some(c) = self.cur() {
            c.let_names.extend(names.iter().cloned());
            if str_coll {
                c.str_locals
                    .push((first.clone(), ids.unwrap_or_default().join(" ")));
            } else if let Some(callee) = untyped_callee {
                c.untyped_calls.push((first.clone(), callee));
            }
        }
        visit::visit_local(self, l);
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if mac.path.is_ident("matches") {
            let parser = |input: ParseStream| -> syn::Result<(Expr, Pat, Option<Expr>)> {
                let e: Expr = input.parse()?;
                input.parse::<Token![,]>()?;
                let p = Pat::parse_multi_with_leading_vert(input)?;
                let g = if input.peek(Token![if]) {
                    input.parse::<Token![if]>()?;
                    Some(input.parse::<Expr>()?)
                } else {
                    None
                };
                let _ = input.parse::<Option<Token![,]>>()?;
                Ok((e, p, g))
            };
            let parsed = parser.parse2(mac.tokens.clone());
            if parsed.is_err() {
                // E-W1' (iii): a `matches!` the pass cannot read is refused, not trusted
                self.ew1("iii", "a `matches!` the pass cannot parse");
            }
            if let Ok((e, p, g)) = parsed {
                // E-W1' (iii) by pattern, and (i) inside it (its pattern is not visited)
                if self.pat_names_ast(&p) {
                    self.ew1("iii", "`matches!`");
                }
                if pat_has_rest(&p) {
                    self.ew1("i", "a rest pattern `..`");
                }
                self.scan_pat(&p);
                self.visit_expr(&e);
                if let Some(g) = g {
                    self.visit_expr(&g);
                }
                return;
            }
        }
        match Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
            Ok(list) => {
                for e in &list {
                    self.visit_expr(e);
                }
            }
            Err(_) => {
                if mac.tokens.to_string().contains("Stmt") {
                    if let Some(c) = self.cur() {
                        c.macro_unparsed_stmt += 1;
                    }
                }
            }
        }
    }
    fn visit_expr_assign(&mut self, a: &'ast syn::ExprAssign) {
        if is_prefix_field(&a.left) {
            self.prefix_write("assign");
        }
        visit::visit_expr_assign(self, a);
    }
    fn visit_expr_binary(&mut self, b: &'ast syn::ExprBinary) {
        let compound = matches!(
            b.op,
            syn::BinOp::AddAssign(_)
                | syn::BinOp::SubAssign(_)
                | syn::BinOp::MulAssign(_)
                | syn::BinOp::DivAssign(_)
                | syn::BinOp::RemAssign(_)
                | syn::BinOp::BitXorAssign(_)
                | syn::BinOp::BitAndAssign(_)
                | syn::BinOp::BitOrAssign(_)
                | syn::BinOp::ShlAssign(_)
                | syn::BinOp::ShrAssign(_)
        );
        if compound && is_prefix_field(&b.left) {
            self.prefix_write("opassign");
        }
        visit::visit_expr_binary(self, b);
    }
    fn visit_expr_reference(&mut self, r: &'ast syn::ExprReference) {
        if r.mutability.is_some() && is_prefix_field(&r.expr) {
            self.prefix_write("mutref");
        }
        visit::visit_expr_reference(self, r);
    }
    fn visit_expr_struct(&mut self, s: &'ast syn::ExprStruct) {
        for f in &s.fields {
            if matches!(&f.member, syn::Member::Named(i) if i == "cur_prefix" || i == "lex") {
                self.prefix_write("init");
            }
        }
        visit::visit_expr_struct(self, s);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        let mut opener = None;
        if let Expr::Path(p) = &*c.func {
            if let Some(last) = p.path.segments.last() {
                let n = last.ident.to_string();
                if let Some(r) = self.cur() {
                    if n == r.simple {
                        r.self_call = true;
                    }
                    r.calls.insert(n.clone());
                }
                if n == "for_each_nested_stmt" {
                    if let Some(r) = self.cur() {
                        r.fens = true;
                    }
                }
                let args: Vec<&Expr> = c.args.iter().collect();
                self.walk_call(&n, &args);
                if matches!(n.as_str(), "replace" | "take" | "swap") && p.path.segments.len() >= 2 {
                    let mem = p.path.segments[p.path.segments.len() - 2].ident == "mem";
                    if mem && c.args.iter().any(is_mut_prefix_ref) {
                        opener = Some(n);
                    }
                }
            }
        }
        if let Some(form) = opener {
            // the `&mut <recv>.cur_prefix` argument is this opener, not a second write
            self.prefix_write(&form);
            self.visit_expr(&c.func);
            for a in &c.args {
                if is_mut_prefix_ref(a) {
                    if let Expr::Reference(r) = a {
                        self.visit_expr(&r.expr);
                    }
                } else {
                    self.visit_expr(a);
                }
            }
            return;
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let meth = m.method.to_string();
        if let Some(r) = self.cur() {
            if meth == r.simple {
                r.self_call = true;
            }
            r.calls.insert(meth.clone());
            if meth == "for_each_nested_stmt" {
                r.fens = true;
            }
        }
        // H3
        if is_prefix_field(&m.receiver) && STRING_MUT.contains(&meth.as_str()) {
            self.prefix_write(&format!("method:{meth}"));
        }
        if let Some(e) = lex_entry(m) {
            self.prefix_write(&e);
        }
        // H6
        let args: Vec<&Expr> = m.args.iter().collect();
        self.walk_call(&meth, &args);
        // H6c (census_g2b's order: the receiver, the consult, then the arguments)
        // RED-USE (S5.3): a door's use argument asks as the name text it carries, by the local that
        // names that text when the fn has one (PRE's spelling of the same argument)
        let arg0 = match m.args.first() {
            Some(a) => {
                let used = self.cur().and_then(|c| {
                    red_use(a, &c.use_args).map(|t| c.name_locals.get(&t).cloned().unwrap_or(t))
                });
                used.unwrap_or_else(|| red(a))
            }
            None => String::new(),
        };
        if let Some(fname) = comp_field(&m.receiver) {
            if let Expr::Field(f) = &*m.receiver {
                self.visit_expr(&f.base);
            }
            let kind = if COMP_MUT.contains(&meth.as_str()) {
                "Fw"
            } else {
                "F"
            };
            self.ask(kind, format!("{fname}.{meth}"), arg0);
        } else {
            self.visit_expr(&m.receiver);
            if COMP_WALK.contains(&meth.as_str()) {
                self.ask("W", meth.clone(), arg0);
            } else if let Some(e) = named_entry(&meth) {
                // §5.2 Q-DECLKEY DK2 (R-K14 (a)): a named entry is asked as its KIND, the generic
                // walk it calls (fq's two forms count as fq the same way) ; NP19-3: two entries of
                // one kind on one argument are one consult, as two closures of one walk were
                self.ask("W", e.kind.clone(), arg0);
            } else if COMP_STACK.contains(&meth.as_str()) {
                self.ask("S", meth.clone(), arg0);
            }
        }
        for a in &m.args {
            self.visit_expr(a);
        }
    }
    fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
        if p.path
            .segments
            .last()
            .is_some_and(|l| l.ident == "for_each_nested_stmt")
        {
            if let Some(r) = self.cur() {
                r.fens = true;
            }
        }
        visit::visit_expr_path(self, p);
    }
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if is_recv(&f.base) {
            if let syn::Member::Named(i) = &f.member {
                let n = i.to_string();
                if let Some(r) = self.cur() {
                    if !r.self_probes.contains(&n) {
                        r.self_probes.push(n);
                    }
                }
            }
        }
        if let Some(n) = comp_field(&Expr::Field(f.clone())) {
            self.ask("F", n, String::new());
            self.visit_expr(&f.base);
            return;
        }
        visit::visit_expr_field(self, f);
    }
}

/// `Some(true)` = `_`, `Some(false)` = a plain lower-case binding, `None` = neither.
fn catch_all(p: &Pat) -> Option<bool> {
    match p {
        Pat::Wild(_) => Some(true),
        Pat::Ident(i) if i.subpat.is_none() => {
            let s = i.ident.to_string();
            if s.chars().next().is_some_and(char::is_uppercase) {
                None
            } else {
                Some(false)
            }
        }
        Pat::Reference(r) => catch_all(&r.pat),
        Pat::Paren(r) => catch_all(&r.pat),
        _ => None,
    }
}

/// E-W1' (i): does the pattern hold a rest pattern `..` anywhere (for a pattern no visit reaches)?
fn pat_has_rest(p: &Pat) -> bool {
    match p {
        Pat::Rest(_) => true,
        Pat::Struct(ps) => ps.rest.is_some() || ps.fields.iter().any(|f| pat_has_rest(&f.pat)),
        Pat::TupleStruct(pt) => pt.elems.iter().any(pat_has_rest),
        Pat::Or(po) => po.cases.iter().any(pat_has_rest),
        Pat::Reference(r) => pat_has_rest(&r.pat),
        Pat::Paren(r) => pat_has_rest(&r.pat),
        Pat::Type(t) => pat_has_rest(&t.pat),
        Pat::Ident(i) => i.subpat.as_ref().is_some_and(|(_, s)| pat_has_rest(s)),
        Pat::Tuple(t) => t.elems.iter().any(pat_has_rest),
        Pat::Slice(t) => t.elems.iter().any(pat_has_rest),
        _ => false,
    }
}

/// The census of the whole crate, one pass.
struct Census {
    fns: Vec<FnRec>,
    struct_fields: Vec<(String, String, String, String)>,
    files: usize,
}

fn run_census() -> Census {
    let srcs = load_src();
    let mut fns = Vec::new();
    let mut struct_fields = Vec::new();
    for s in &srcs {
        let mut recs = Vec::new();
        let mut sf = Vec::new();
        {
            let mut v = Pass {
                file: s.rel.clone(),
                uses: vec![item_uses(&s.file.items)],
                stack: Vec::new(),
                out: &mut recs,
                blocks: Vec::new(),
                next_block: 0,
                struct_fields: &mut sf,
                impls: Vec::new(),
            };
            v.visit_file(&s.file);
        }
        // pre-order = the textual order of the `fn` keywords
        let blanked = blank(&s.text);
        let mut cursor = 0usize;
        for r in &mut recs {
            if let Some(p) = find_fn(&blanked, cursor, &r.simple) {
                r.line = s.text.as_bytes()[..p]
                    .iter()
                    .filter(|&&c| c == b'\n')
                    .count()
                    + 1;
                cursor = p + 2;
            }
        }
        // a second fn of one key in a file: `#2`, `#3` …
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for r in &mut recs {
            let n = seen.entry(r.qual.clone()).or_default();
            *n += 1;
            if *n > 1 {
                r.qual = format!("{}#{}", r.qual, n);
            }
        }
        fns.extend(recs);
        struct_fields.extend(sf.into_iter().map(|(o, st, f)| (s.rel.clone(), o, st, f)));
    }
    // H6c (E-C): a method call on a COMP_FIELDS field is a write (Fw) also when the method is a fn
    // of lexscope/frames.rs taking `&mut self` — decided after the pass, over its own fn records
    let frames_mut: BTreeSet<String> = fns
        .iter()
        .filter(|r| r.file == "lexscope/frames.rs" && r.sig.recv == "&mut self")
        .map(|r| r.simple.clone())
        .collect();
    for r in &mut fns {
        for a in &mut r.asks {
            if a.0 == "F"
                && a.1
                    .split_once('.')
                    .is_some_and(|(_, m)| frames_mut.contains(m))
            {
                a.0 = "Fw".to_string();
            }
        }
    }
    Census {
        fns,
        struct_fields,
        files: srcs.len(),
    }
}

// =====================================================================================
// Tables
// =====================================================================================

/// The rows of a pinned table: tab-separated, `#` lines and blank lines skipped, the first
/// non-comment line a header.
fn table(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

fn dump(name: &str, header: &str, rows: &[String]) {
    if let Ok(dir) = std::env::var("SCOPE_HOME_DUMP") {
        if dir.is_empty() {
            return;
        }
        let mut s = String::from(header);
        s.push('\n');
        for r in rows {
            s.push_str(r);
            s.push('\n');
        }
        std::fs::create_dir_all(&dir).expect("dump dir");
        std::fs::write(Path::new(&dir).join(format!("{name}.tsv")), s).expect("dump");
    }
}

/// Compares the census (key -> value) with the table (key -> value) ; the messages name
/// each row that differs.
fn diff_rows(
    test: &str,
    got: &BTreeMap<String, String>,
    want: &BTreeMap<String, String>,
    new_row: &str,
    gone_row: &str,
) -> Vec<String> {
    // PIN1 (PLAN-pinform C3): one line per difference in the form ; the remedies stay in the source
    let _ = (new_row, gone_row);
    let mut msgs = Vec::new();
    for (k, v) in got {
        match want.get(k) {
            None => msgs.push(pin_row(test, "NEW", k, "-", v)),
            Some(w) if w != v => msgs.push(pin_row(test, "CHANGED", k, w, v)),
            _ => {}
        }
    }
    for (k, w) in want {
        if !got.contains_key(k) {
            msgs.push(pin_row(test, "GONE", k, w, "-"));
        }
    }
    msgs
}

fn finish(test: &str, msgs: &[String]) {
    let lines: Vec<String> = msgs.iter().map(|m| pin_other(test, m)).collect();
    assert!(
        lines.is_empty(),
        "{test}: {} difference(s) between the census and its table:\n{}",
        lines.len(),
        lines.join("\n")
    );
}

// =====================================================================================
// PIN1 (PLAN-pinform C3): every difference of
// this file in the one form of tests/pinform/mod.rs. PIN_SPEC names, per differ, its section, its subject column(s), its
// evidence (a key column at a typed position ; BODY = the subject's own syntax ; VOCAB_COMP = the
// composite's consults ; HOLDER) and its class.
// =====================================================================================

/// (differ, section, item column [`col@fixed file`], evidence column, position, class)
const PIN_SPEC: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("H2", "H2", "fn", "", "BODY", "DERIVED"),
    ("H3", "H3", "fn", "", "BODY", "DERIVED"),
    ("H6", "H6", "fn", "entry", "CALL", "TABLE"),
    (
        "H6A",
        "H6A",
        "entry@lexscope/walk.rs",
        "",
        "BODY",
        "DERIVED",
    ),
    ("H6c", "H6C", "fn", "", "VOCAB_COMP", "DERIVED"),
    ("H7", "H7", "fn", "", "BODY", "DERIVED"),
    ("H7-untyped", "H7", "fn", "", "BODY", "DERIVED"),
    ("HM", "HM", "fn", "name", "CALL", "TABLE"),
    ("HS", "HS", "fn", "method", "CALL", "TABLE"),
    ("HH", "HH", "fn", "store", "FIELD", "TABLE"),
    ("HSEG", "HSEG", "fn", "method", "CALL", "TABLE"),
    ("H5", "H5", "struct", "field", "PARAM", "TABLE"),
    ("H5_V", "H5_V", "struct", "field", "PARAM", "TABLE"),
    ("HD", "HD", "fn", "field", "FIELD", "TABLE"),
    ("HK", "HK", "fn", "what", "WORD", "TABLE"),
    ("HF", "HF", "fn", "", "BODY", "DERIVED"),
    ("HF_CALLS", "HF_CALLS", "fn", "callee", "CALL", "TABLE"),
    ("HOUT", "HOUT", "fn", "what", "CALL", "TABLE"),
    ("HDBG", "HDBG", "fn", "macro", "CALL", "TABLE"),
    ("HBR", "HBR", "fn", "entry", "CALL", "TABLE"),
    ("HC_CARRY", "HC_CARRY", "fn", "entry", "CALL", "TABLE"),
    ("HC_SCOPEQ", "HC_SCOPEQ", "fn", "entry", "CALL", "TABLE"),
    ("HXF", "HXF", "fn", "entry", "CALL", "TABLE"),
    ("HKI", "HKI", "fn", "entry", "CALL", "TABLE"),
    ("HSTAY", "HSTAY", "fn", "call", "CALL", "TABLE"),
    (
        "HSTAY_CALLERS",
        "HSTAY_CALLERS",
        "fn",
        "entry",
        "CALL",
        "TABLE",
    ),
    ("HC_ARGS", "HC_ARGS", "fn", "callee", "CALL", "TABLE"),
    ("HOLDERS", "HOLDERS", "item", "position", "HOLDER", "TABLE"),
    ("HKC", "HKC", "", "type", "WORD", "TABLE"),
    ("HSHOW", "HSHOW", "fn", "entry", "CALL", "TABLE"),
    ("HCALL", "HCALL", "fn", "entry", "CALL", "TABLE"),
    ("HKT", "HKT", "", "thing", "WORD", "DERIVED"),
    ("HTWO", "HTWO", "fn", "form", "WORD", "TABLE"),
    ("HWRAP", "HWRAP", "fn", "callee", "CALL", "TABLE"),
    ("HRK", "HRK", "fn", "entry", "CALL", "TABLE"),
    ("SITE_MAC", "SITE_MAC", "", "macro", "CALL", "TABLE"),
    ("SITE_CUT", "SITE_CUT", "", "name", "WORD", "DERIVED"),
    ("SITE_OPAQUE", "SITE_OPAQUE", "", "name", "ATTR", "TABLE"),
    ("FORM_MATRIX", "FORM_MATRIX", "", "", "", "CODE"),
];

fn pin_is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn pin_row(test: &str, kind: &str, k: &str, old: &str, new: &str) -> String {
    let spec = PIN_SPEC.iter().find(|s| s.0 == test);
    let (section, item_col, ev_col, pos, class) = match spec {
        Some(s) => (s.1, s.2, s.3, s.4, s.5),
        None => (test, "", "", "", "UNSPEC"),
    };
    let header: Vec<String> = tables::get(section)
        .lines()
        .next()
        .unwrap_or("")
        .split('\t')
        .map(|c| c.trim().to_string())
        .collect();
    let cols: Vec<&str> = k.split('\t').collect();
    let col = |name: &str| -> Option<String> {
        header
            .iter()
            .position(|h| h == name)
            .and_then(|i| cols.get(i))
            .map(|s| s.to_string())
    };
    let (mut file, item) = match item_col.split_once('@') {
        Some((ic, fixed)) => (Some(fixed.to_string()), col(ic)),
        None => (
            col("file"),
            if item_col.is_empty() {
                None
            } else {
                col(item_col)
            },
        ),
    };
    let mut items: Vec<(String, String)> = Vec::new();
    // HKC's position follows its form column: a ctor is a call of the type, a value use a path, an alias a type, a write
    // one of HKC_MUT's in-place String methods (the rule's own vocabulary, read by the neutral counter)
    let pos = if test == "HKC" { "HKC_FORM" } else { pos };
    match pos {
        "HKC_FORM" => {
            let ty = col("type").unwrap_or_default();
            match col("form").as_deref() {
                Some("ctor") => items.push(("CALL".into(), ty)),
                Some("value") => items.push(("VALUE".into(), ty)),
                Some("alias") => items.push(("TYPE".into(), ty)),
                _ => {
                    for m in HKC_MUT {
                        items.push(("CALL".into(), m.to_string()));
                    }
                }
            }
        }
        "BODY" => items.push(("BODY".into(), String::new())),
        "VOCAB_COMP" => {
            for t in COMP_WALK.iter().chain(COMP_STACK.iter()) {
                items.push(("CALL".into(), t.to_string()));
            }
            for t in COMP_FIELDS {
                items.push((
                    "FIELD".into(),
                    t.rsplit('.').next().unwrap_or(t).to_string(),
                ));
            }
        }
        "HOLDER" => {
            let p = col(ev_col).unwrap_or_default();
            if let Some(x) = p.strip_prefix("IN:") {
                items.push(("PARAM".into(), x.to_string()));
            } else if let Some((_, f)) = item.as_deref().unwrap_or("").split_once('.') {
                items.push(("PARAM".into(), f.to_string()));
            } else {
                items.push(("BODY".into(), String::new()));
            }
        }
        "ATTR" => {
            if col("kind").as_deref() == Some("attr") {
                file = Some("*".into());
                if let Some(t) = col(ev_col) {
                    items.push(("ATTR".into(), t));
                }
            }
        }
        "" => {}
        p => {
            if let Some(t) = col(ev_col) {
                let t = t
                    .rsplit("::")
                    .next()
                    .unwrap_or(&t)
                    .trim_start_matches('.')
                    .to_string();
                if pin_is_ident(&t) {
                    items.push((p.to_string(), t));
                }
            }
        }
    }
    let item = item.map(|i| {
        if item_col == "item" {
            i.split('.').next().unwrap_or(&i).to_string()
        } else {
            i
        }
    });
    let subject = match (&file, &item) {
        (Some(f), Some(i)) => format!("src:{f}::{i}"),
        (Some(f), None) => format!("src:{f}"),
        _ => "-".to_string(),
    };
    let ev = match &file {
        Some(f) => {
            let it: Vec<(&str, &str)> = items
                .iter()
                .map(|(a, b)| (a.as_str(), b.as_str()))
                .collect();
            let e = pinform::evidence(&src_dir(), f, item.as_deref(), &it);
            let kept: Vec<&str> = e.split(';').filter(|x| !x.ends_with("=0->0")).collect();
            if kept.is_empty() {
                "NONE".to_string()
            } else {
                kept.join(";")
            }
        }
        None => "-".to_string(),
    };
    pinform::line(
        "scope_home",
        test,
        class,
        kind,
        &subject,
        &ev,
        old,
        new,
        &format!("scope_home.tables#{section}:{}", k.replace('\t', " · ")),
    )
}

/// The other lines of a failing differ: an aggregate, the row's end (HBR_END), else a CODE line.
fn pin_other(test: &str, m: &str) -> String {
    if m.starts_with("PIN1\t") {
        return m.to_string();
    }
    if let Some((head, rest)) = m.split_once(" COUNTS table [") {
        if let Some((a, b)) = rest.split_once("] now [") {
            let b = b.split(']').next().unwrap_or(b);
            return pinform::line(
                "scope_home",
                &format!("{head} COUNTS"),
                "AGG",
                "CHANGED",
                "-",
                &format!("ROWS:{head}"),
                a,
                b,
                &format!("scope_home.tables#{}_COUNTS", head.to_uppercase()),
            );
        }
    }
    for (pfx, kind) in [
        ("HBR END NEW READ", "NEW"),
        ("HBR END GONE", "GONE"),
        ("HBR END COUNT", "CHANGED"),
    ] {
        if let Some(r) = m.strip_prefix(pfx) {
            let r = r.split(" — ").next().unwrap_or(r).trim();
            let parts: Vec<&str> = r.split(" · ").map(str::trim).collect();
            if parts.len() >= 3 {
                let (f, q) = (parts[0], parts[1]);
                let e = parts[2].split_whitespace().next().unwrap_or("");
                let ent = e.rsplit("::").next().unwrap_or(e);
                let ev = pinform::evidence(&src_dir(), f, Some(q), &[("CALL", ent)]);
                // PLAN-pinform C5 (E6): keyed by HBR_END's key columns (file, fn, entry) ; its id column is a label
                return pinform::line(
                    "scope_home",
                    "HBR_END",
                    "TABLE",
                    kind,
                    &format!("src:{f}::{q}"),
                    &ev,
                    "-",
                    r,
                    &format!("scope_home.tables#HBR_END:{f} · {q} · {e}"),
                );
            }
        }
    }
    pinform::line(
        "scope_home",
        test,
        "CODE",
        "FAIL",
        "-",
        "-",
        "-",
        "-",
        &format!("msg:{m}"),
    )
}

fn key(file: &str, f: &str) -> String {
    format!("{file}\t{f}")
}

// =====================================================================================
// H2 the statement walkers
// =====================================================================================

/// The census's walker rows: (key, class, computed columns).
fn h2_rows(c: &Census) -> Vec<(String, String, String, usize)> {
    let walker_names: BTreeSet<&str> = c
        .fns
        .iter()
        .filter(|r| r.fens || r.variants.contains("Block") || r.variants.contains("Fork"))
        .map(|r| r.simple.as_str())
        .collect();
    let mut rows = Vec::new();
    for r in &c.fns {
        let has_pat = !r.variants.is_empty();
        let bf = r.variants.contains("Block") || r.variants.contains("Fork");
        let containers: Vec<&str> = CARRIERS
            .iter()
            .copied()
            .filter(|v| r.variants.contains(*v))
            .collect();
        let via: Vec<&str> = r
            .calls
            .iter()
            .map(String::as_str)
            .filter(|n| *n != r.simple && walker_names.contains(n))
            .collect();
        let class = if r.simple == "for_each_nested_stmt" && r.variants.len() == VARIANTS.len() {
            "THE-DESCENT".to_string()
        } else if r.fens {
            "WALKER-FENS".to_string()
        } else if bf {
            "WALKER-OWN".to_string()
        } else if has_pat
            && containers
                .iter()
                .any(|v| *v != "DeferredAssert" && *v != "ConcurrentAssert")
            && (r.self_call || !via.is_empty())
        {
            format!("WALKER-VIA-HELPER({})", via.join(","))
        } else {
            continue;
        };
        let arms = if r.variants.len() == VARIANTS.len() {
            "ALL".to_string()
        } else {
            r.variants.iter().cloned().collect::<Vec<_>>().join(",")
        };
        let wild = if r.wildcard + r.binding_arm + r.wildcard_guarded == 0 {
            "n".to_string()
        } else {
            format!(
                "_{} bind{} guarded{}",
                r.wildcard, r.binding_arm, r.wildcard_guarded
            )
        };
        let to_wild = if r.wildcard + r.binding_arm > 0 {
            let fall: Vec<&str> = CARRIERS
                .iter()
                .copied()
                .filter(|v| !r.variants.contains(*v))
                .collect();
            if fall.is_empty() {
                "none".to_string()
            } else {
                fall.join(",")
            }
        } else {
            "-".to_string()
        };
        let fens = if r.fens { "y" } else { "n" };
        rows.push((
            key(&r.file, &r.qual),
            class.clone(),
            format!("{class}\t{arms}\t{wild}\t{fens}\t{to_wild}"),
            r.line,
        ));
    }
    rows
}

#[test]
fn h2_the_statement_walkers_are_pinned() {
    let c = run_census();
    // the pass sees what census_walkers.rs saw: a pattern under `matches!`, a glob import
    let probe = syn::parse_file(
        "use hdl_ast as ast; fn w(s: &ast::Stmt) { use ast::Stmt::*; match s { Block { .. } => {} _ => {} } \
         if matches!(s, ast::Stmt::Fork { .. } | ast::Stmt::Wait { .. }) {} }",
    )
    .expect("probe parses");
    let mut recs = Vec::new();
    let mut sf = Vec::new();
    Pass {
        file: "probe".into(),
        uses: vec![item_uses(&probe.items)],
        stack: Vec::new(),
        out: &mut recs,
        blocks: Vec::new(),
        next_block: 0,
        struct_fields: &mut sf,
        impls: Vec::new(),
    }
    .visit_file(&probe);
    assert_eq!(recs.len(), 1);
    assert_eq!(
        recs[0].variants.iter().cloned().collect::<Vec<_>>(),
        ["Block", "Fork", "Wait"],
        "H2's pass no longer resolves a glob or a `matches!` pattern"
    );
    assert_eq!(recs[0].wildcard, 1);

    // a macro that names `Stmt` and does not parse as an expression list hides its
    // patterns from the census (G1 blind spot 1: 0 such macros)
    let unread: Vec<String> = c
        .fns
        .iter()
        .filter(|r| r.macro_unparsed_stmt > 0)
        .map(|r| key(&r.file, &r.qual).replace('\t', " · "))
        .collect();
    assert!(
        unread.is_empty(),
        "H2: a macro naming `Stmt` that the census cannot parse, in {unread:?} — read it by hand: a walker \
         there is a row this table lacks (enter it HAND with its reason)"
    );
    let rows = h2_rows(&c);
    let mut got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, _, v, _)| (k.clone(), v.clone()))
        .collect();
    let dumped: Vec<String> = rows
        .iter()
        .map(|(k, _, v, l)| format!("{k}\t{l}\t{v}"))
        .collect();
    dump(
        "H2",
        "file\tfn\tline\tclass\tarms\tcatch_all\tcalls_FENS\tcarriers_to_catch_all",
        &dumped,
    );

    let mut want: BTreeMap<String, String> = BTreeMap::new();
    let mut hand: Vec<(String, String, String, String)> = Vec::new();
    let mut msgs = Vec::new();
    for row in table(&tables::get("H2")) {
        assert_eq!(
            row.len(),
            10,
            "H2 table row has {} columns, not 10: {row:?}",
            row.len()
        );
        let k = key(&row[0], &row[1]);
        if row[2] == "HAND" {
            // a row the syntax cannot see as a walker: it must exist and call what the row says
            let calls: Vec<&str> = row[3].split(',').collect();
            match c.fns.iter().find(|r| key(&r.file, &r.qual) == k) {
                None => msgs.push(format!(
                    "H2 HAND ROW GONE {k} — the fn is not in the source: remove the row"
                )),
                Some(r) => {
                    for n in &calls {
                        if !r.calls.contains(*n) {
                            msgs.push(format!(
                                "H2 HAND ROW {k} no longer calls `{n}` — re-read it: still a walker (keep, fix the \
                                 row) or not (remove the row)"
                            ));
                        }
                    }
                }
            }
            if got.contains_key(&k) {
                msgs.push(format!(
                    "H2 HAND ROW {k} is now a walker by syntax — drop HAND and pin the computed row (arms, catch-all)"
                ));
            }
            got.entry(k.clone()).or_insert_with(|| row[2..7].join("\t"));
        }
        want.insert(k.clone(), row[2..7].join("\t"));
        hand.push((k, row[7].clone(), row[8].clone(), row[9].clone()));
    }
    msgs.extend(diff_rows(
        "H2",
        &got,
        &want,
        "a new statement walker: name the unit that adds it (ROADMAP §5.2), read its catch-all (KIND), whether it \
         reads a declared name (MODEL) and how it asks (ROLE), and add the row",
        "the walker is gone or no longer a walker: name the unit, remove the row",
    ));
    // the hand columns' own pins: a KIND only on a walker with a catch-all, counts as read
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut models: BTreeMap<&str, usize> = BTreeMap::new();
    let mut roles: BTreeMap<&str, usize> = BTreeMap::new();
    for (k, kind, model, role) in &hand {
        if kind != "-" {
            *kinds.entry(kind).or_default() += 1;
            let w = want.get(k).map(String::as_str).unwrap_or("");
            if !w.starts_with("WALKER-OWN\t") || w.split('\t').nth(2) == Some("n") {
                msgs.push(format!(
                    "H2 KIND {kind} on {k}, which is not a WALKER-OWN row with a catch-all arm"
                ));
            }
        }
        if model != "-" {
            *models.entry(model).or_default() += 1;
        }
        if role != "-" {
            *roles.entry(role).or_default() += 1;
            if model == "-" {
                msgs.push(format!("H2 ROLE {role} on {k}, which has no reader MODEL"));
            }
        }
    }
    let classes: BTreeMap<String, usize> = want.values().fold(BTreeMap::new(), |mut m, v| {
        *m.entry(v.split(['\t', '(']).next().unwrap_or("").to_string())
            .or_default() += 1;
        m
    });
    let counts = format!("{classes:?} kinds {kinds:?} models {models:?} roles {roles:?}");
    if counts != tables::get("H2_COUNTS") {
        msgs.push(format!(
            "H2 COUNTS table [{}] now [{counts}] — set H2_COUNTS with the row change that moved it",
            tables::get("H2_COUNTS")
        ));
    }
    finish("H2", &msgs);
}

/// E-W1' (§5.2 Q-LEXWALK): the silent forms the pass finds in one source text, per fn, read as
/// file `file` — `(fn, "(clause) form")`.
fn ew1_hits_of(src: &str, file: &str) -> Vec<(String, String)> {
    let f = syn::parse_file(src).expect("fixture parses");
    let mut recs = Vec::new();
    let mut sf = Vec::new();
    Pass {
        file: file.into(),
        uses: vec![item_uses(&f.items)],
        stack: Vec::new(),
        out: &mut recs,
        blocks: Vec::new(),
        next_block: 0,
        struct_fields: &mut sf,
        impls: Vec::new(),
    }
    .visit_file(&f);
    recs.iter()
        .flat_map(|r| r.ew1.iter().map(move |h| (r.qual.clone(), h.clone())))
        .collect()
}

/// E-W1' (§5.2 Q-LEXWALK): `lexscope/body.rs` holds no silent match over an hdl-ast enum — (i) no
/// rest pattern `..` in any pattern ; (ii) no catch-all (`_`, a bare binding, guarded or not) in a
/// `match` at a pattern position where, or above which, an arm names an hdl-ast path (compared by
/// position: tuple-struct, tuple and slice elements) ; (iii) no `if let` / `while let` / `let …
/// else` / `matches!` whose pattern names an hdl-ast path. A field sub-pattern `name: _` is allowed
/// (it is how a field the descent does not enter is named). So a new `Stmt` / `CaseItem` variant or
/// field must be NAMED in the record's descent (E0004 / E0005 / E0027) ; that it is ENTERED is
/// measured (C-DECLS and SLOT_CARRIERS on a design that holds it), not pinned here: a field bound
/// `name: _` passes this rule.
#[test]
fn ew1_body_rs_holds_no_silent_match() {
    let c = run_census();
    let fns: Vec<&FnRec> = c
        .fns
        .iter()
        .filter(|r| r.file == "lexscope/body.rs")
        .collect();
    assert!(
        fns.iter().any(|r| r.variants.len() == VARIANTS.len()),
        "E-W1': the census saw no fn of lexscope/body.rs naming every `Stmt` variant"
    );
    let hits: Vec<String> = fns
        .iter()
        .flat_map(|r| r.ew1.iter().map(move |h| format!("{} · {h}", r.qual)))
        .collect();
    assert!(
        hits.is_empty(),
        "E-W1': lexscope/body.rs holds a silent form over an hdl-ast enum (name each field, every \
         variant, no `..`, no catch-all): {hits:?}"
    );
}

/// E-W1''s fixtures: each form is red, and red by its own clause only (dropping that clause's hits
/// leaves it green) ; the two allowed forms the record's descent uses are green.
#[test]
fn ew1_fixtures() {
    let head = "use hdl_ast as ast; use hdl_ast::CaseItem;";
    let red: &[(&str, &str, &str)] = &[
        ("rest", "i", "fn f(s: &ast::Stmt) { match s { ast::Stmt::Block { .. } => {} ast::Stmt::Null(_) => {} } }"),
        ("wild", "ii", "fn f(s: &ast::Stmt) { match s { ast::Stmt::Null(_) => {} _ => {} } }"),
        ("binding", "ii", "fn f(s: &ast::Stmt) { match s { ast::Stmt::Null(_) => {} other => { let _ = other; } } }"),
        ("guarded", "ii", "fn f(s: &ast::Stmt, c: bool) { match s { ast::Stmt::Null(_) => {} _ if c => {} ast::Stmt::Error(_) => {} } }"),
        ("if_let", "iii", "fn f(s: &ast::Stmt) { if let ast::Stmt::Null(_) = s {} }"),
        ("matches", "iii", "fn f(s: &ast::Stmt) -> bool { matches!(s, ast::Stmt::Null(_)) }"),
        ("while_let", "iii", "fn f(mut s: &ast::Stmt) { while let ast::Stmt::Null(_) = s { s = s; } }"),
        ("let_else", "iii", "fn f(s: &ast::Stmt) { let ast::Stmt::Null(_) = s else { return; }; }"),
        ("caseitem", "ii", "fn f(it: &CaseItem) { match it { CaseItem::Default { body: _, span: _ } => {} _ => {} } }"),
        ("nested", "ii", "fn f(e: Option<&ast::Stmt>) { match e { Some(ast::Stmt::Null(_)) => {} Some(_) => {} None => {} } }"),
        ("tuple", "ii", "fn f(a: &ast::Stmt, b: &ast::Stmt) { match (a, b) { (ast::Stmt::Null(_), _) => {} (x, _) => { let _ = x; } } }"),
        ("ancestor_some", "ii", "fn f(e: Option<&ast::Stmt>) { match e { Some(ast::Stmt::Null(_)) => {} _ => {} } }"),
        ("ancestor_tuple", "ii", "fn f(a: &ast::Stmt, b: &ast::Stmt) { match (a, b) { (ast::Stmt::Null(_), _) => {} _ => {} } }"),
        ("slice", "ii", "fn f(s: &[ast::Stmt]) { match s { [ast::Stmt::Null(_)] => {} [_] => {} } }"),
    ];
    for (name, clause, body) in red {
        let hits = ew1_hits_of(&format!("{head} {body}"), "lexscope/body.rs");
        assert!(
            !hits.is_empty(),
            "E-W1' fixture {name}: green — the rule does not see it"
        );
        let tag = format!("({clause}) ");
        let other: Vec<&(String, String)> =
            hits.iter().filter(|(_, h)| !h.starts_with(&tag)).collect();
        assert!(
            other.is_empty(),
            "E-W1' fixture {name}: red by another clause than ({clause}): {other:?}"
        );
    }
    let green = "fn f(it: &CaseItem, e: Option<&ast::Stmt>, s: &ast::Stmt) { \
                 let (ast::CaseItem::Match { labels: _, body, span: _ } | ast::CaseItem::Default { body, span: _ }) = it; \
                 let _ = body; if let Some(x) = e { let _ = x; } \
                 match s { ast::Stmt::Null(_) => {} ast::Stmt::If { cond: _, then_s, else_s: _, span: _ } => { let _ = then_s; } } }";
    let hits = ew1_hits_of(&format!("{head} {green}"), "lexscope/body.rs");
    assert!(
        hits.is_empty(),
        "E-W1' control: the irrefutable CaseItem `let`, an `if let Some(x)`, a variant's own `_` element \
         and a field `name: _` are allowed: {hits:?}"
    );
}

// =====================================================================================
// H3 the writes of `cur_prefix`
// =====================================================================================

fn h3_rows(c: &Census) -> Vec<(String, String, usize)> {
    let mut rows = Vec::new();
    for r in &c.fns {
        if r.prefix_writes.is_empty() {
            continue;
        }
        let mut forms: BTreeMap<&str, usize> = BTreeMap::new();
        for (f, _, _) in &r.prefix_writes {
            *forms.entry(f.as_str()).or_default() += 1;
        }
        // sites: an opener, a struct literal, and one per fn for the rest no opener covers
        let mut openers: Vec<usize> = Vec::new();
        let mut sites = 0;
        let mut uncovered = false;
        for (f, inner, all) in &r.prefix_writes {
            match f.as_str() {
                "replace" | "take" | "swap" => {
                    openers.push(*inner);
                    sites += 1;
                }
                o if LEX_OPENERS.contains(&o) => {
                    openers.push(*inner);
                    sites += 1;
                }
                "init" => sites += 1,
                _ => {
                    if !openers.iter().any(|o| all.contains(o)) {
                        uncovered = true;
                    }
                }
            }
        }
        if uncovered {
            sites += 1;
        }
        let forms = forms
            .iter()
            .map(|(f, n)| format!("{f}={n}"))
            .collect::<Vec<_>>()
            .join(",");
        rows.push((key(&r.file, &r.qual), format!("{forms}\t{sites}"), r.line));
    }
    rows
}

#[test]
fn h3_the_writes_of_cur_prefix_are_pinned() {
    let c = run_census();
    let rows = h3_rows(&c);
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, v, _)| (k.clone(), v.clone()))
        .collect();
    let dumped: Vec<String> = rows
        .iter()
        .map(|(k, v, l)| format!("{k}\t{l}\t{v}"))
        .collect();
    dump("H3", "file\tfn\tline\tforms\tsites", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for row in table(&tables::get("H3")) {
        assert_eq!(
            row.len(),
            5,
            "H3 table row has {} columns, not 5: {row:?}",
            row.len()
        );
        let k = key(&row[0], &row[1]);
        let sites: usize = row[3].parse().expect("sites");
        let kinds: Vec<&str> = row[4].split('+').collect();
        if kinds.len() != sites {
            msgs.push(format!(
                "H3 {k}: {sites} site(s) but {} kind(s) [{}]",
                kinds.len(),
                row[4]
            ));
        }
        for kd in kinds {
            *by_kind.entry(kd.to_string()).or_default() += 1;
        }
        total += sites;
        want.insert(k, format!("{}\t{}", row[2], row[3]));
    }
    msgs.extend(diff_rows(
        "H3",
        &got,
        &want,
        "a new write of `cur_prefix`: name the unit that adds it (LS2's funnel takes every write), read what it sets \
         the prefix to and whether every path restores it (u0 T2.txt PR7's method), give it its kind, add the row",
        "a write of `cur_prefix` is gone: name the unit, remove the row",
    ));
    let counts = format!("sites {total} {by_kind:?}");
    if counts != tables::get("H3_COUNTS") {
        msgs.push(format!(
            "H3 COUNTS table [{}] now [{counts}]",
            tables::get("H3_COUNTS")
        ));
    }
    finish("H3", &msgs);
}

// =====================================================================================
// H6 the scope-walk call sites
// =====================================================================================

fn h6_rows(c: &Census) -> Vec<(String, String, String, usize)> {
    let hit_fns: BTreeMap<&str, &Vec<String>> = c
        .fns
        .iter()
        .filter(|r| r.simple.starts_with("hit_"))
        .map(|r| (r.simple.as_str(), &r.self_probes))
        .collect();
    let a_fn = arm_fn();
    let mut agg: BTreeMap<String, (String, String, usize, usize)> = BTreeMap::new();
    for r in &c.fns {
        // §5.2 Q-DECLKEY DK2 (E-2c): a named entry's own call of its walk is its arm, H6A's row
        let arm_fn =
            r.file == "lexscope/walk.rs" && (named_entry(&r.simple).is_some() || r.simple == a_fn);
        for (entry, probes) in &r.walk_calls {
            if arm_fn && WALK_KINDS.contains(&entry.as_str()) {
                continue;
            }
            let text = if probes.is_empty() {
                "?".to_string()
            } else {
                probes.join("|")
            };
            // the set: each `hit_*` and local closure expanded to what it probes
            let mut set: BTreeSet<String> = BTreeSet::new();
            let mut todo: Vec<String> = probes.clone();
            let mut seen: BTreeSet<String> = BTreeSet::new();
            while let Some(p) = todo.pop() {
                if !seen.insert(p.clone()) {
                    continue;
                }
                if let Some(fs) = hit_fns.get(p.as_str()) {
                    todo.extend(fs.iter().cloned());
                } else if let Some(local) =
                    p.strip_suffix("()").and_then(|n| r.local_closures.get(n))
                {
                    todo.extend(local.iter().cloned());
                } else {
                    set.insert(p);
                }
            }
            let set = set.into_iter().collect::<Vec<_>>().join("+");
            let class = if WALK_FAMILY.contains(&r.simple.as_str()) && entry != "decl_probe_key" {
                "INTERNAL"
            } else if WALK_SITE_ENTRIES.contains(&entry.as_str()) || named_entry(entry).is_some() {
                "SITE"
            } else {
                match entry.as_str() {
                    "walk_rtn_scopes" => "RTN",
                    "hier_resolve" => "HIER",
                    "decl_probe_key" => "PROBE",
                    _ => "INTERNAL",
                }
            };
            let k = format!("{}\t{}\t{entry}\t{text}", r.file, r.qual);
            let e = agg.entry(k).or_insert((class.to_string(), set, 0, r.line));
            e.2 += 1;
        }
        // FOUND (§5.2 Q-DECLKEY DK1-4b-2, DELTA16 R-H8 (g)): a closure that reads a walk's found
        // key is no walk hit, so no SITE row holds its stores — each gets its own row, entry
        // column `<name>()`, its probes and their store set as a hit's
        for (name, probes) in &r.found_closures {
            let text = if probes.is_empty() {
                "?".to_string()
            } else {
                probes.join("|")
            };
            let mut set: BTreeSet<String> = BTreeSet::new();
            let mut todo: Vec<String> = probes.clone();
            let mut seen: BTreeSet<String> = BTreeSet::new();
            while let Some(p) = todo.pop() {
                if !seen.insert(p.clone()) {
                    continue;
                }
                if let Some(fs) = hit_fns.get(p.as_str()) {
                    todo.extend(fs.iter().cloned());
                } else if let Some(local) = p
                    .strip_suffix("()")
                    .filter(|n| n != name)
                    .and_then(|n| r.local_closures.get(n))
                {
                    todo.extend(local.iter().cloned());
                } else {
                    set.insert(p);
                }
            }
            let set = set.into_iter().collect::<Vec<_>>().join("+");
            let k = format!("{}\t{}\t{name}()\t{text}", r.file, r.qual);
            let e = agg
                .entry(k)
                .or_insert(("FOUND".to_string(), set, 0, r.line));
            e.2 += 1;
        }
    }
    agg.into_iter()
        .map(|(k, (class, set, n, line))| {
            let v = format!("{class}\t{set}\t{n}");
            (k, class, v, line)
        })
        .collect()
}

/// H6 (§5.2 Q-DECLKEY DK1-6 round 2): the fns of lexscope (its `#[cfg(test)]` file left out)
/// with a parameter whose type names DeclKey, by simple name ; DK3-b round 2: and, second, the
/// methods of an `impl DeclKey` block (no trait) with a `self` receiver.
fn declkey_takers() -> (BTreeSet<String>, BTreeSet<String>) {
    struct T(BTreeSet<String>, BTreeSet<String>);
    impl T {
        fn sig(&mut self, s: &syn::Signature) {
            let takes = s.inputs.iter().any(|a| {
                matches!(a, syn::FnArg::Typed(pt) if type_idents(&pt.ty).iter().any(|i| i == "DeclKey"))
            });
            if takes {
                self.0.insert(s.ident.to_string());
            }
        }
    }
    impl<'a> Visit<'a> for T {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.sig(&f.sig);
            visit::visit_item_fn(self, f);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.sig(&f.sig);
            visit::visit_impl_item_fn(self, f);
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            let on_declkey = matches!(&*i.self_ty, syn::Type::Path(tp)
                if tp.path.segments.last().is_some_and(|l| l.ident == "DeclKey"));
            if on_declkey && i.trait_.is_none() {
                for it in &i.items {
                    if let syn::ImplItem::Fn(f) = it {
                        if f.sig.receiver().is_some() {
                            self.1.insert(f.sig.ident.to_string());
                        }
                    }
                }
            }
            visit::visit_item_impl(self, i);
        }
    }
    let mut t = T(BTreeSet::new(), BTreeSet::new());
    for (rel, text) in lexscope_texts() {
        if rel.ends_with("tests.rs") {
            continue;
        }
        let f = syn::parse_file(&text).unwrap_or_else(|e| panic!("H6 cannot parse {rel}: {e}"));
        t.visit_file(&f);
    }
    (t.0, t.1)
}

/// H6 (§5.2 Q-NAMERES S5.3, premise 3 G2): the fns of a test file that ask an entry answer for its refusals
/// (`EntrySet::refusals`), with a count, from the file's tokens (a macro's arguments too ; a comment or a string is none ;
/// the method's own definition is not counted ; `-` = outside every fn). Such a fn meets a refused form itself ; a fn that
/// asks `entries` cannot.
fn refusal_readers(text: &str) -> BTreeMap<String, usize> {
    use proc_macro2::{Delimiter, TokenStream, TokenTree};
    fn walk(ts: TokenStream, in_fn: &str, out: &mut BTreeMap<String, usize>) {
        let mut cur = in_fn.to_string();
        let mut it = ts.into_iter();
        while let Some(t) = it.next() {
            match t {
                TokenTree::Ident(i) if in_fn == "-" && i == "fn" => match it.next() {
                    Some(TokenTree::Ident(n)) => cur = n.to_string(),
                    Some(TokenTree::Group(g)) => walk(g.stream(), &cur, out),
                    _ => {}
                },
                TokenTree::Ident(i) if i == "refusals" => {
                    *out.entry(cur.clone()).or_default() += 1;
                }
                TokenTree::Group(g) => {
                    walk(g.stream(), &cur, out);
                    if in_fn == "-" && g.delimiter() == Delimiter::Brace {
                        cur = "-".to_string();
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = BTreeMap::new();
    let ts: TokenStream = text.parse().expect("tokens of the test file");
    walk(ts, "-", &mut out);
    out
}

#[test]
fn h6_the_entry_refusals_have_their_listed_readers() {
    let fx = refusal_readers(
        "mod a { impl S { pub(super) fn refusals(&self) -> &[String] { &self.0 } } } fn entries() { s().entries() } \
         #[test] fn t() { /* refusals */ let s = \"refusals\"; let f = |x: &S| x.refusals(); assert!(s().refusals().is_empty()) } \
         mod m { impl P { fn n(&self) -> bool { fn k() { S::refusals(s()); } true } fn o(&self) { entries() } } } \
         const F: fn(&S) -> &[String] = S::refusals;",
    );
    assert_eq!(
        fx.into_iter().collect::<Vec<_>>(),
        [
            ("-".to_string(), 1),
            ("n".to_string(), 1),
            ("t".to_string(), 2)
        ],
        "ENTRY_READERS FIXTURE"
    );
    let got = refusal_readers(include_str!("scope_home.rs"));
    let want: BTreeMap<String, usize> = table(&tables::get("ENTRY_READERS"))
        .into_iter()
        .map(|r| (r[0].clone(), r[1].parse().unwrap_or(0)))
        .collect();
    let mut msgs = Vec::new();
    for f in got.keys().chain(want.keys()).collect::<BTreeSet<_>>() {
        let (g, w) = (
            got.get(f).copied().unwrap_or(0),
            want.get(f).copied().unwrap_or(0),
        );
        if g != w {
            msgs.push(format!(
                "ENTRY READERS  {f}: asks for the refusals {g} time(s), the list says {w} — read `entries()`: it fails \
                 for the test that asks ; a fn that meets a refused form itself is a row of ENTRY_READERS"
            ));
        }
    }
    finish("ENTRY_READERS", &msgs);
}

/// A refused form leaves no entry to read (premise 3 G2), the entries that were read beside it included: the test that
/// asks for them fails, by one PIN1 line of class CODE that names every refused form. (Caught here, not `should_panic`:
/// the per-commit gate reads a home test's result line `test <name> ... ok`, and libtest writes another one for such a
/// test.)
#[test]
fn h6_a_refused_form_leaves_no_entry_to_read() {
    let one = || {
        let e = NamedEntry {
            kind: "walk_scopes_key".to_string(),
            probes: vec!["hit_value".to_string()],
        };
        BTreeMap::from([("walk_key_v".to_string(), e)])
    };
    let two = [
        "H6 ENTRY FORM  a".to_string(),
        "H6 ARM BLIND  b".to_string(),
    ];
    let set = EntrySet::new(one(), two.to_vec());
    let said = std::panic::catch_unwind(|| set.entries().len())
        .expect_err("a refused form left an entry to read")
        .downcast::<String>()
        .expect("finish fails with a text");
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 2, "{said}");
    assert!(
        lines[0].ends_with(": 1 difference(s) between the census and its table:"),
        "{said}"
    );
    let f: Vec<&str> = lines[1].split('\t').collect();
    assert_eq!(
        (f[0], f[1], f[2], f[3], f[4]),
        (
            "PIN1",
            "scope_home::h6_a_refused_form_leaves_no_entry_to_read",
            "H6",
            "CODE",
            "FAIL"
        )
    );
    assert_eq!(
        f.last().copied(),
        Some("refused:H6 (2 form(s) of lexscope/walk.rs: H6 ENTRY FORM  a ;; H6 ARM BLIND  b)")
    );
    assert_eq!(EntrySet::new(one(), Vec::new()).entries(), &one());
}

/// H6 v1's fixture (DK2's one-call entry) ; S5.3d drops it with entries_of_pre
fn h6_pre_form_fixture() {
    let entry_file = |items: &str| {
        let f: syn::File = syn::parse_str(&format!("impl E {{ {items} }}")).expect("entry file");
        entries_of("p.rs", &f)
    };
    let refused = |items: &str| entry_file(items).refusals().to_vec();
    let e = entry_file(
        "pub(crate) fn walk_key_v(&self, name: &str) -> Option<DeclKey> { \
         self.walk_scopes_key(name, |k| self.hit_value(k)) } \
         pub(crate) fn walk_above_l(&self, prefix: &crate::ScopeRef, name: &str) -> Option<DeclKey> { \
         self.scoped_key_at_or_above(prefix, name, |k| self.labels.contains_at(k) || self.hit_x(k)) } \
         fn walk_scopes_key(&self, name: &str, hit: impl Fn(&AtKey) -> bool) -> Option<DeclKey> { \
         self.walk_scopes_key_inner(name, hit, false) } \
         pub(super) fn is_gen_scope_segment(seg: &str) -> bool { seg.contains('[') }",
    );
    assert_eq!(
        e.entries()
            .iter()
            .map(|(n, x)| (n.clone(), x.kind.clone(), x.probes.clone()))
            .collect::<Vec<_>>(),
        [
            (
                "walk_above_l".to_string(),
                "scoped_key_at_or_above".to_string(),
                vec!["labels".to_string(), "hit_x".to_string()]
            ),
            (
                "walk_key_v".to_string(),
                "walk_scopes_key".to_string(),
                vec!["hit_value".to_string()]
            ),
        ]
    );
    let head = "(&self, name: &str) -> Option<DeclKey>";
    for (body, rule) in [
        ("let n = name; self.walk_scopes_key(n, |k| self.hit_value(k))", "H6 ENTRY FORM"),
        ("if name.is_empty() { None } else { self.walk_scopes_key(name, |k| self.hit_value(k)) }", "H6 ENTRY FORM"),
        ("self.walk_scopes_key(name, Self::hit_value)", "H6 ENTRY FORM"),
        ("self.walk_scopes_key(name, |k| self.hit_value(k)).or(None)", "H6 ENTRY FORM"),
        ("self.walk_scopes_key_inner(name, |k| self.hit_value(k), false)", "H6 ENTRY FORM"),
        ("self.helper(name)", "H6 ENTRY FORM"),
        ("me.walk_scopes_key(name, |k| self.hit_value(k))", "H6 ENTRY FORM"),
        ("self.walk_scopes_key(name, |k| self.is_x(k))", "H6 ARM BLIND"),
        ("self.walk_scopes_key(name, |k| self.symbols.contains_key(k))", "H6 ARM BLIND"),
        ("self.walk_scopes_key(name, |_k| true)", "H6 ARM BLIND"),
    ] {
        for vis in ["pub(crate)", "pub(super)", "pub"] {
            let m = refused(&format!("{vis} fn a{head} {{ {body} }}"));
            assert!(m.iter().any(|x| x.starts_with(rule)), "{vis} {body}: {m:?}");
        }
    }
    // A1c's signature clause (DELTA19C judge4 B3): an entry's signature is fixed
    let body = "self.walk_scopes_key(name, |k| self.hit_value(k))";
    for head in [
        "<F: Fn(&AtKey) -> bool>(&self, name: &str) -> Option<DeclKey>",
        "(&self, name: &str) -> Option<DeclKey> where Self: Sized",
        "(&self, name: &str, hit: impl Fn(&AtKey) -> bool) -> Option<DeclKey>",
        "(&mut self, name: &str) -> Option<DeclKey>",
        "(&self, name: &str) -> bool",
        "(&self, name: String) -> Option<DeclKey>",
        "(&self, prefix: &ScopeRef, name: &str) -> Option<DeclKey>",
        "(&self, name: &str, prefix: &crate::ScopeRef) -> Option<DeclKey>",
    ] {
        let m = refused(&format!("pub(super) fn a{head} {{ {body} }}"));
        assert!(
            m.iter()
                .any(|x| x.starts_with("H6 ENTRY FORM") && x.contains("signature")),
            "{head}: {m:?}"
        );
    }
    // a private fn of the file is no entry and no rule's (the four walks, their helpers)
    let e = entry_file(&format!("fn a{head} {{ self.helper(name) }}"));
    assert!(e.entries().is_empty());
}

#[test]
fn h6_the_walk_call_sites_are_pinned() {
    // while the reader refuses a form of lexscope/walk.rs, its refusals are all this test says
    let refused: Vec<String> = named_entries()
        .refusals()
        .iter()
        .map(|m| pinform::refused("scope_home", "H6", m))
        .collect();
    finish("H6", &refused);
    h6_pre_form_fixture();
    // the hit reader: a field, a `hit_*`, a local closure, a local table, a passed name
    let e: Expr = syn::parse_str(
        "|k| { self.symbols.contains_key(k)\n || me.hit_wide(k) || other(k) || table.contains_key(k) || refused(k).is_some() }",
    )
    .expect("probe expr");
    assert_eq!(
        probes_of(&e),
        ["symbols", "hit_wide", "other()", "table", "refused()"]
    );
    // a local Keyed probed by the walk's AtKey candidate (DK1-4b-1)
    assert_eq!(
        probes_of(&syn::parse_str::<Expr>("|k| table.contains_at(k)").expect("probe at")),
        ["table"]
    );
    // a local Keyed probed by a walk's FOUND key, and the found-key closures (DK1-4b-2)
    assert_eq!(
        probes_of(&syn::parse_str::<Expr>("|k| table.contains_found(k)").expect("probe found")),
        ["table"]
    );
    for (src, found) in [
        ("|k: &DeclKey| self.symbols.contains_found(k)", true),
        (
            "|k: &DeclKey| self.clk_refused.iter().position(|r| k.is_formed_at(&r.alias))",
            true,
        ),
        ("|k| self.wide_param_bits.contains_found(k)", true),
        ("|i| key_same(i, &key)", true),
        ("|k: &AtKey| self.symbols.contains_at(k)", false),
        ("|k: &str| self.symbols.contains_key(k)", false),
        ("|me: &Self| me.symbols.contains_found(&k)", false),
        ("|k| self.symbols.contains_found(&other)", false),
        // round 2: the other found-key takers and a closure through a block's tail / a reference
        ("|k| found_text(k) == name", true),
        ("|k| self.lex.gen_binding_encloses(k, name, at)", true),
        (
            "{ let p = &self.params; move |k: &DeclKey| p.contains_found(k) }",
            true,
        ),
        ("&|k| key_same(k, &key)", true),
        ("{ let p = 1; p }", false),
    ] {
        assert_eq!(
            found_key_closure(&syn::parse_str::<Expr>(src).expect("found closure")),
            found,
            "{src}"
        );
    }
    assert_eq!(
        probes_of(&syn::parse_str::<Expr>("&self.params").expect("ref")),
        ["params"]
    );
    assert_eq!(
        probes_of(&syn::parse_str::<Expr>("&hit").expect("ref")),
        ["hit"]
    );
    // §5.2 Q-DECLKEY DK2 (E-1c, A1c with P71, A2) ; v2 §5.2 Q-NAMERES S5.3: the named entries of a walk
    // file, their arms in ARM_FN's match
    let walk_file = |text: &str| {
        let f: syn::File = syn::parse_str(text).expect("walk file");
        entries_of("p.rs", &f)
    };
    let refused_of = |text: &str| walk_file(text).refusals().to_vec();
    let with_use = |items: &str| {
        format!(
            "impl<'a> Use<'a> {{ pub(crate) fn of(i: &'a Ident) -> Self {{ todo!() }} \
             pub(crate) fn spelling(&self) -> &'a str {{ self.name }} }} impl E {{ {items} }}"
        )
    };
    let entry_file = |items: &str| walk_file(&with_use(items));
    let refused = |items: &str| refused_of(&with_use(items));
    let resolve = "fn resolve_use(&self, u: &Use<'_>, w: Want, prefix: Option<&crate::ScopeRef>) -> Option<DeclKey> { \
         let name = u.name; match w { \
         Want::V => self.walk_scopes_key(name, #[inline(always)] |k| self.hit_value(k)), \
         Want::L => self.scoped_key_at_or_above(prefix?, name, |k| self.labels.contains_at(k) || self.hit_x(k)), \
         Want::Bare | Want::Scoped | Want::NetScoped => None, } }";
    let v_entry = "pub(crate) fn walk_key_v(&self, u: &Use<'_>) -> Option<DeclKey> { \
         let ans = self.resolve_use(u, Want::V, None); self.name_seen(Want::V, u, &ans); ans }";
    let l_entry = "pub(crate) fn walk_above_l(&self, prefix: &crate::ScopeRef, u: &Use<'_>) -> Option<DeclKey> { \
         let ans = self.resolve_use(u, Want::L, Some(prefix)); self.name_seen(Want::L, u, &ans); ans }";
    let e = entry_file(&format!(
        "{resolve} {v_entry} {l_entry} \
         fn walk_scopes_key(&self, name: &str, hit: impl Fn(&AtKey) -> bool) -> Option<DeclKey> {{ \
         self.walk_scopes_key_inner(name, hit, false) }} \
         pub(super) fn is_gen_scope_segment(seg: &str) -> bool {{ seg.contains('[') }}"
    ));
    assert_eq!(
        e.entries()
            .iter()
            .map(|(n, x)| (n.clone(), x.kind.clone(), x.probes.clone()))
            .collect::<Vec<_>>(),
        [
            (
                "walk_above_l".to_string(),
                "scoped_key_at_or_above".to_string(),
                vec!["labels".to_string(), "hit_x".to_string()]
            ),
            (
                "walk_key_v".to_string(),
                "walk_scopes_key".to_string(),
                vec!["hit_value".to_string()]
            ),
        ]
    );
    // the entry's body: three statements, one door, the hook (S5.3)
    let head = "(&self, u: &Use<'_>) -> Option<DeclKey>";
    for body in [
        "let ans = self.resolve_use(u, Want::V, None); ans",
        "self.resolve_use(u, Want::V, None)",
        "let ans = self.resolve_use(u, Want::V, None); self.name_seen(Want::L, u, &ans); ans",
        "let ans = self.resolve_use(u, Want::V, Some(prefix)); self.name_seen(Want::V, u, &ans); ans",
        "let ans = self.resolve_use(u, Want::V, None); self.name_seen(Want::V, u, &ans); ans.or(None)",
        "let n = u; let ans = self.resolve_use(n, Want::V, None); self.name_seen(Want::V, u, &ans); ans",
        "let ans = me.resolve_use(u, Want::V, None); self.name_seen(Want::V, u, &ans); ans",
        "let ans = self.helper(u, Want::V, None); self.name_seen(Want::V, u, &ans); ans",
        "self.walk_scopes_key(u.spelling(), |k| self.hit_value(k))",
        "let ans = self.resolve_use(u, Want::Bare, None); self.name_seen(Want::Bare, u, &ans); ans",
    ] {
        for vis in ["pub(crate)", "pub(super)", "pub"] {
            let m = refused(&format!("{resolve} {vis} fn a{head} {{ {body} }}"));
            assert!(m.iter().any(|x| x.starts_with("H6 ENTRY FORM")), "{vis} {body}: {m:?}");
        }
    }
    // two entries of one door
    let m = refused(&format!(
        "{resolve} {v_entry} {}",
        v_entry.replace("walk_key_v", "walk_key_w")
    ));
    assert!(
        m.iter()
            .any(|x| x.starts_with("H6 ENTRY FORM") && x.contains("one entry per door")),
        "{m:?}"
    );
    // the arms (A2 on the arm's closure ; RESOLVE FORM on the match)
    for (arm, rule) in [
        (
            "Want::V => self.walk_scopes_key(name, |k| self.is_x(k)),",
            "H6 ARM BLIND",
        ),
        (
            "Want::V => self.walk_scopes_key(name, |k| self.symbols.contains_key(k)),",
            "H6 ARM BLIND",
        ),
        (
            "Want::V => self.walk_scopes_key(name, |_k| true),",
            "H6 ARM BLIND",
        ),
        (
            "Want::V => self.walk_scopes_key_inner(name, |k| self.hit_value(k), false),",
            "H6 RESOLVE FORM",
        ),
        (
            "Want::V => self.walk_scopes_key(name, Self::hit_value),",
            "H6 RESOLVE FORM",
        ),
        (
            "Want::V => { let n = name; self.walk_scopes_key(n, |k| self.hit_value(k)) }",
            "H6 RESOLVE FORM",
        ),
        ("Want::V if name.is_empty() => None,", "H6 RESOLVE FORM"),
        (
            "Want::V => self.walk_scopes_key(name, |k| self.hit_value(k)).or(None),",
            "H6 RESOLVE FORM",
        ),
        (
            "Want::V => self.walk_scopes_key(u.spelling(), |k| self.hit_value(k)),",
            "H6 RESOLVE FORM",
        ),
        (
            "Want::V => me.walk_scopes_key(name, |k| self.hit_value(k)),",
            "H6 RESOLVE FORM",
        ),
    ] {
        let r = format!(
            "fn resolve_use(&self, u: &Use<'_>, w: Want, prefix: Option<&crate::ScopeRef>) -> Option<DeclKey> {{ \
             let name = u.name; match w {{ {arm} Want::Bare | Want::Scoped | Want::NetScoped => None, }} }}"
        );
        let m = refused(&format!("{r} {v_entry}"));
        assert!(m.iter().any(|x| x.starts_with(rule)), "{arm}: {m:?}");
    }
    for tail in [
        "Want::V => self.walk_scopes_key(name, |k| self.hit_value(k)), _ => None,",
        "Want::V => self.walk_scopes_key(name, |k| self.hit_value(k)), Want::Bare | Want::Scoped => None,",
    ] {
        let r = format!(
            "fn resolve_use(&self, u: &Use<'_>, w: Want, prefix: Option<&crate::ScopeRef>) -> Option<DeclKey> {{ \
             let name = u.name; match w {{ {tail} }} }}"
        );
        let m = refused(&format!("{r} {v_entry}"));
        assert!(m.iter().any(|x| x.starts_with("H6 RESOLVE FORM")), "{tail}: {m:?}");
    }
    // an arm no entry asks for
    let m = refused(&format!("{resolve} {v_entry}"));
    assert!(
        m.iter()
            .any(|x| x.starts_with("H6 RESOLVE FORM") && x.contains("Want::L")),
        "{m:?}"
    );
    // A1c's signature clause (DELTA19C judge4 B3 ; v2): an entry's signature is fixed
    let body =
        "let ans = self.resolve_use(u, Want::V, None); self.name_seen(Want::V, u, &ans); ans";
    for head in [
        "<F: Fn(&AtKey) -> bool>(&self, u: &Use<'_>) -> Option<DeclKey>",
        "(&self, u: &Use<'_>) -> Option<DeclKey> where Self: Sized",
        "(&self, u: &Use<'_>, hit: impl Fn(&AtKey) -> bool) -> Option<DeclKey>",
        "(&mut self, u: &Use<'_>) -> Option<DeclKey>",
        "(&self, u: &Use<'_>) -> bool",
        "(&self, u: Use<'_>) -> Option<DeclKey>",
        "(&self, u: &mut Use<'_>) -> Option<DeclKey>",
        "(&self, u: &Use<'static>) -> Option<DeclKey>",
        "(&self, name: &str) -> Option<DeclKey>",
        "(&self, prefix: &ScopeRef, u: &Use<'_>) -> Option<DeclKey>",
        "(&self, u: &Use<'_>, prefix: &crate::ScopeRef) -> Option<DeclKey>",
    ] {
        let m = refused(&format!("{resolve} pub(super) fn a{head} {{ {body} }}"));
        assert!(
            m.iter()
                .any(|x| x.starts_with("H6 ENTRY FORM") && x.contains("signature")),
            "{head}: {m:?}"
        );
    }
    // a private fn of the file is no entry and no rule's (the four walks, their helpers)
    let e = entry_file(&format!(
        "{resolve} {v_entry} {l_entry} fn a{head} {{ self.helper(u) }}"
    ));
    assert_eq!(e.entries().len(), 2);
    // a method of `Use` off USE_METHODS (its surface: a door's use)
    let m = refused_of(&format!(
        "impl<'a> Use<'a> {{ pub(crate) fn key(&self) -> String {{ todo!() }} }} impl E {{ {resolve} {v_entry} {l_entry} }}"
    ));
    assert!(
        m.iter()
            .any(|x| x.starts_with("H6 ENTRY FORM") && x.contains("Use::key")),
        "{m:?}"
    );
    // DK2's one-call entry beside a door's use is refused
    let m = refused(
        "pub(crate) fn walk_key_v(&self, name: &str) -> Option<DeclKey> { \
         self.walk_scopes_key(name, |k| self.hit_value(k)) }",
    );
    assert!(m.iter().any(|x| x.starts_with("H6 ENTRY FORM")), "{m:?}");

    let c = run_census();
    let rows = h6_rows(&c);
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, _, v, _)| (k.clone(), v.clone()))
        .collect();
    let dumped: Vec<String> = rows
        .iter()
        .map(|(k, _, v, l)| format!("{k}\t{l}\t{v}"))
        .collect();
    dump(
        "H6",
        "file\tfn\tentry\thit_text\tline\tclass\thit_set\tcalls",
        &dumped,
    );
    let mut want = BTreeMap::new();
    for row in table(&tables::get("H6")) {
        assert_eq!(
            row.len(),
            7,
            "H6 table row has {} columns, not 7: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4..].join("\t"));
    }
    let mut msgs = diff_rows(
        "H6",
        &got,
        &want,
        "a new scope-walk call (or a new hit): name the unit that adds it, read the hit's maps (a new map set is a new \
         named entry of lexscope/walk.rs since §5.2 Q-DECLKEY DK2), add the row",
        "a scope-walk call is gone: name the unit, remove the row",
    );
    // §5.2 Q-DECLKEY DK2: the entry rules (A1c / P71, A2) and H6A (E-2c), one row per named entry:
    // its kind, its arm's probes in order, the order with each `hit_*` lane's own fields in source
    // order, the store set, the SITE calls ; A4: an entry no SITE calls
    let entries = entries();
    let self_probes: BTreeMap<&str, &Vec<String>> = c
        .fns
        .iter()
        .filter(|r| r.simple.starts_with("hit_"))
        .map(|r| (r.simple.as_str(), &r.self_probes))
        .collect();
    let mut sites: BTreeMap<String, usize> = BTreeMap::new();
    for (k, class, v, _) in &rows {
        let entry = k.split('\t').nth(2).unwrap_or("");
        if class == "SITE" && entries.contains_key(entry) {
            let n: usize = v
                .split('\t')
                .nth(2)
                .and_then(|x| x.parse().ok())
                .unwrap_or(0);
            *sites.entry(entry.to_string()).or_default() += n;
        }
    }
    let mut a_got: BTreeMap<String, String> = BTreeMap::new();
    let mut a_dump: Vec<String> = Vec::new();
    let (mut a_texts, mut a_sets) = (BTreeSet::new(), BTreeSet::new());
    for (name, e) in entries {
        let text = e.probes.join("|");
        let order = e
            .probes
            .iter()
            .map(|p| {
                self_probes
                    .get(p.as_str())
                    .map_or(p.clone(), |fs| fs.join("|"))
            })
            .collect::<Vec<_>>()
            .join("|");
        let mut set: BTreeSet<String> = BTreeSet::new();
        let mut todo = e.probes.clone();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        while let Some(p) = todo.pop() {
            if !seen.insert(p.clone()) {
                continue;
            }
            match self_probes.get(p.as_str()) {
                Some(fs) => todo.extend(fs.iter().cloned()),
                None => {
                    set.insert(p);
                }
            }
        }
        let set = set.into_iter().collect::<Vec<_>>().join("+");
        let n = sites.get(name).copied().unwrap_or(0);
        if n == 0 {
            msgs.push(format!(
                "H6 ENTRY UNUSED  lexscope/walk.rs · {name}: no SITE row calls the entry — remove it \
                 (rustc's dead_code says the same)"
            ));
        }
        a_texts.insert(text.clone());
        a_sets.insert(set.clone());
        a_dump.push(format!("{name}\t{}\t{text}\t{order}\t{set}\t{n}", e.kind));
        a_got.insert(
            name.clone(),
            format!("{}\t{text}\t{order}\t{set}\t{n}", e.kind),
        );
    }
    dump("H6A", "entry\tkind\tarm_text\torder\tset\tsites", &a_dump);
    let mut a_want = BTreeMap::new();
    for row in table(&tables::get("H6A")) {
        assert_eq!(
            row.len(),
            6,
            "H6A table row has {} columns, not 6: {row:?}",
            row.len()
        );
        a_want.insert(row[0].clone(), row[1..].join("\t"));
    }
    msgs.extend(diff_rows(
        "H6A",
        &a_got,
        &a_want,
        "a new named entry of lexscope/walk.rs (a new hit set): name the unit, read its stores, add the row",
        "a named entry is gone: name the unit, remove the row",
    ));
    let a_counts = format!(
        "entries {} arm_texts {} sets {}",
        entries.len(),
        a_texts.len(),
        a_sets.len()
    );
    if a_counts != tables::get("H6A_COUNTS") {
        msgs.push(format!(
            "H6A COUNTS table [{}] now [{a_counts}]",
            tables::get("H6A_COUNTS")
        ));
    }
    // A6: every `hit_*` fn of the crate is defined once, in SRC/bound/read.rs, but hit_clk_refused
    let mut hit_defs: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for r in c.fns.iter().filter(|r| r.simple.starts_with("hit_")) {
        hit_defs
            .entry(r.simple.as_str())
            .or_default()
            .push(r.file.as_str());
    }
    for (name, files) in &hit_defs {
        let home = if *name == "hit_clk_refused" {
            "held.rs"
        } else {
            "bound/read.rs"
        };
        if files.len() != 1 || files[0] != home {
            msgs.push(format!(
                "H6 HIT HOME  {name}: defined in {files:?}, not once in {home} — a `hit_*` lane lives in \
                 bound/read.rs (hit_fns is keyed by simple name: a second fn of one name would be read as one)"
            ));
        }
    }
    // §5.2 Q-DECLKEY DK1-6 round 2: two local closures of one name in one fn when a probe list
    // of that fn calls `name()` (its expansion would read the later closure only)
    for r in &c.fns {
        let called = |n: &str| {
            let call = format!("{n}()");
            r.walk_calls.iter().any(|(_, p)| p.contains(&call))
                || r.found_closures.values().any(|p| p.contains(&call))
                || r.local_closures.values().any(|p| p.contains(&call))
        };
        for name in r.local_dups.iter().filter(|n| called(n)) {
            msgs.push(format!(
                "H6 DUP LOCAL  {} · {} · {name}: a second local closure bound to `{name}` in one fn while a probe \
                 calls `{name}()` — its expansion would read only the later's probes ; rename one",
                r.file, r.qual
            ));
        }
    }
    // §5.2 Q-DECLKEY DK1-6 round 2: every fn of lexscope with a DeclKey parameter is a found-key
    // taker found_key_closure reads (a `_found` entry, FOUND_FNS, FOUND_METHODS ; FOUND_RECV_METHODS since DK3-b round 2)
    let (takers, recv_takers) = declkey_takers();
    // §5.2 Q-DECLKEY DK3-b round 2: and every receiver method of `impl DeclKey` is one of FOUND_RECV_METHODS
    for t in FOUND_RECV_METHODS {
        if !recv_takers.contains(*t) {
            msgs.push(format!(
                "H6 FOUND TAKER STALE  {t}: no `impl DeclKey` method of that name has a self receiver — remove it"
            ));
        }
    }
    for t in &recv_takers {
        if !FOUND_RECV_METHODS.contains(&t.as_str()) {
            msgs.push(format!(
                "H6 FOUND TAKER  {t}: a DeclKey method with a self receiver that found_key_closure does not read — \
                 add it to FOUND_RECV_METHODS"
            ));
        }
    }
    for t in FOUND_FNS.iter().chain(FOUND_METHODS) {
        if !takers.contains(*t) {
            msgs.push(format!(
                "H6 FOUND TAKER STALE  {t}: no lexscope fn of that name has a DeclKey parameter — remove it"
            ));
        }
    }
    for t in takers {
        if !(t.ends_with("_found")
            || FOUND_FNS.contains(&t.as_str())
            || FOUND_METHODS.contains(&t.as_str()))
        {
            msgs.push(format!(
                "H6 FOUND TAKER  {t}: a lexscope fn with a DeclKey parameter that found_key_closure does not read — \
                 add it to FOUND_FNS (a free fn) or FOUND_METHODS (a method)"
            ));
        }
    }
    // §5.2 Q-DECLKEY DK1-6 (DELTA17 F6 (3)): two found-key closures of one name in one fn
    for r in &c.fns {
        for name in &r.found_dups {
            msgs.push(format!(
                "H6 DUP FOUND  {} · {} · {name}: a second found-key closure bound to `{name}` in one fn — \
                 one FOUND row would hold only the later's probes ; rename one (each is its own FOUND row)",
                r.file, r.qual
            ));
        }
    }
    let mut by_class: BTreeMap<String, usize> = BTreeMap::new();
    let mut texts: BTreeSet<String> = BTreeSet::new();
    let mut sets: BTreeSet<String> = BTreeSet::new();
    for (k, v) in &want {
        let cols: Vec<&str> = v.split('\t').collect();
        let n: usize = cols[2].parse().expect("count");
        *by_class.entry(cols[0].to_string()).or_default() += n;
        if cols[0] == "SITE" {
            texts.insert(k.split('\t').nth(3).unwrap_or("").to_string());
            sets.insert(cols[1].to_string());
        }
    }
    let counts = format!(
        "{by_class:?} site_texts {} site_sets {}",
        texts.len(),
        sets.len()
    );
    if counts != tables::get("H6_COUNTS") {
        msgs.push(format!(
            "H6 COUNTS table [{}] now [{counts}]",
            tables::get("H6_COUNTS")
        ));
    }
    finish("H6", &msgs);
}

// =====================================================================================
// H6c the composites
// =====================================================================================

fn h6c_rows(c: &Census) -> Vec<(String, String, usize)> {
    let a_fn = arm_fn();
    let mut rows = Vec::new();
    for r in &c.fns {
        // §5.2 Q-NAMERES S5.3: ARM_FN's walks are the named entries' arms (H6A), one per call, not a
        // composite's consults
        if r.file == "lexscope/walk.rs" && r.simple == a_fn {
            continue;
        }
        let fs: BTreeSet<String> = r
            .asks
            .iter()
            .filter(|a| a.0 == "F" || a.0 == "S")
            .map(|a| match a.0.as_str() {
                "S" => match a.1.as_str() {
                    "subst_lookup" => "subst".to_string(),
                    "out_subst_lookup" => "out_subst".to_string(),
                    "dyn_subst_lookup" => "dyn_subst".to_string(),
                    _ => "formal_str".to_string(),
                },
                _ => a.1.split('.').next().unwrap_or("").to_string(),
            })
            .collect();
        let ws: BTreeSet<&str> = r
            .asks
            .iter()
            .filter(|a| a.0 == "W" && !matches!(a.1.as_str(), "fq" | "at_cur" | "show_miss"))
            .map(|a| a.1.as_str())
            .collect();
        let crit_a = fs.len() >= 2 || (!fs.is_empty() && !ws.is_empty());
        let mut by_arg: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for a in r.asks.iter().filter(|a| a.0 == "W") {
            // fq's two forms count as the one entry fq was (criterion (c): two entries, one argument)
            let e = match a.1.as_str() {
                "at_cur" | "show_miss" => "fq",
                e => e,
            };
            by_arg.entry(a.2.as_str()).or_default().insert(e);
        }
        let crit_c = by_arg
            .iter()
            .any(|(arg, es)| es.len() >= 2 && !arg.is_empty() && *arg != "?" && *arg != "lit");
        if !(crit_a || crit_c) {
            continue;
        }
        // tier D (g2b tierD.py): two sources consulted with one reduced argument, writes and fq excluded
        let mut by: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for a in &r.asks {
            if a.0 == "Fw"
                || matches!(a.1.as_str(), "fq" | "at_cur" | "show_miss")
                || matches!(a.2.as_str(), "" | "?" | "lit" | "call()")
            {
                continue;
            }
            let src = match a.0.as_str() {
                "F" => a.1.split('.').next().unwrap_or("").to_string(),
                _ => match a.1.as_str() {
                    "subst_lookup" => "subst".to_string(),
                    "out_subst_lookup" => "out_subst".to_string(),
                    "dyn_subst_lookup" => "dyn_subst".to_string(),
                    e => e.to_string(),
                },
            };
            by.entry(a.2.as_str()).or_default().insert(src);
        }
        let tier = if by.values().any(|s| s.len() >= 2) {
            "D"
        } else {
            "A/C"
        };
        rows.push((key(&r.file, &r.qual), tier.to_string(), r.line));
    }
    rows
}

#[test]
fn h6c_the_composites_are_pinned() {
    let c = run_census();
    let rows = h6c_rows(&c);
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, v, _)| (k.clone(), v.clone()))
        .collect();
    let dumped: Vec<String> = rows
        .iter()
        .map(|(k, v, l)| format!("{k}\t{l}\t{v}"))
        .collect();
    dump("H6c", "file\tfn\tline\ttier", &dumped);
    let mut want = BTreeMap::new();
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    for row in table(&tables::get("H6C")) {
        assert_eq!(
            row.len(),
            4,
            "H6c table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(key(&row[0], &row[1]), row[2].clone());
        *classes.entry(row[3].clone()).or_default() += 1;
    }
    let mut msgs = diff_rows(
        "H6c",
        &got,
        &want,
        "a new composite (a fn consulting two name answerers in its own order): name the unit that adds it, read its \
         order against R5 and give it its class (g2b composites.tsv's codes), add the row — residue R-COMP may only fall",
        "a composite is gone: name the unit, remove the row",
    );
    let counts = format!("rows {} {classes:?}", want.len());
    if counts != tables::get("H6C_COUNTS") {
        msgs.push(format!(
            "H6c COUNTS table [{}] now [{counts}]",
            tables::get("H6C_COUNTS")
        ));
    }
    finish("H6c", &msgs);
}

// =====================================================================================
// HINL the forced inline attributes (§5.2 Q-NAMERES S5.3, DT10)
// =====================================================================================

/// HINL: every `#[inline(always)]` / `#[inline(never)]` of one file by the syntax node that OWNS it: (file, kind, owner,
/// always | never) -> count, and how many this reader placed. The attribute belongs to the node it stands on: an item
/// written between it and its fn takes it, and the fn loses it with no other table moving.
fn hinl_rows_of(rel: &str, file: &syn::File) -> (BTreeMap<String, usize>, usize) {
    struct V<'r> {
        rel: &'r str,
        path: Vec<String>,
        rows: BTreeMap<String, usize>,
        placed: usize,
    }
    impl V<'_> {
        fn own(&mut self, attrs: &[syn::Attribute], kind: &str, name: &str) {
            for a in attrs.iter().filter(|a| a.path().is_ident("inline")) {
                let syn::Meta::List(l) = &a.meta else {
                    continue;
                };
                let how = l.tokens.to_string();
                let mut owner = self.path.clone();
                owner.extend((!name.is_empty()).then(|| name.to_string()));
                *self
                    .rows
                    .entry(format!("{}\t{kind}\t{}\t{how}", self.rel, owner.join("::")))
                    .or_default() += 1;
                self.placed += 1;
            }
        }
        fn within(&mut self, name: String, go: impl FnOnce(&mut Self)) {
            self.path.push(name);
            go(self);
            self.path.pop();
        }
    }
    impl<'a> Visit<'a> for V<'_> {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.own(&f.attrs, "fn", &f.sig.ident.to_string());
            self.within(f.sig.ident.to_string(), |s| visit::visit_item_fn(s, f));
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.own(&f.attrs, "fn", &f.sig.ident.to_string());
            self.within(f.sig.ident.to_string(), |s| visit::visit_impl_item_fn(s, f));
        }
        fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
            self.own(&f.attrs, "fn", &f.sig.ident.to_string());
            self.within(f.sig.ident.to_string(), |s| {
                visit::visit_trait_item_fn(s, f)
            });
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            let ty = type_idents(&i.self_ty).into_iter().next();
            self.within(ty.unwrap_or_else(|| "?".into()), |s| {
                visit::visit_item_impl(s, i)
            });
        }
        fn visit_item_trait(&mut self, i: &'a syn::ItemTrait) {
            self.within(i.ident.to_string(), |s| visit::visit_item_trait(s, i));
        }
        fn visit_impl_item_const(&mut self, c: &'a syn::ImplItemConst) {
            self.own(&c.attrs, "const", &c.ident.to_string());
            visit::visit_impl_item_const(self, c);
        }
        fn visit_item_const(&mut self, c: &'a syn::ItemConst) {
            self.own(&c.attrs, "const", &c.ident.to_string());
            visit::visit_item_const(self, c);
        }
        fn visit_item_static(&mut self, c: &'a syn::ItemStatic) {
            self.own(&c.attrs, "static", &c.ident.to_string());
            visit::visit_item_static(self, c);
        }
        fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) {
            self.own(&c.attrs, "closure", "");
            visit::visit_expr_closure(self, c);
        }
    }
    let mut v = V {
        rel,
        path: Vec::new(),
        rows: BTreeMap::new(),
        placed: 0,
    };
    v.visit_file(file);
    (v.rows, v.placed)
}

/// HINL's lines: the subject is the file the attribute stands in (a closure's: its fn), the evidence its `inline` attributes.
fn hinl_line(kind: &str, k: &str, old: &str, new: &str) -> String {
    let c: Vec<&str> = k.split('\t').collect();
    let item = (c[1] == "closure").then_some(c[2]);
    let subject = item.map_or(format!("src:{}", c[0]), |i| format!("src:{}::{i}", c[0]));
    pinform::line(
        "scope_home",
        "HINL",
        "TABLE",
        kind,
        &subject,
        &pinform::evidence(&src_dir(), c[0], item, &[("ATTR", "inline")]),
        old,
        new,
        &format!("scope_home.tables#HINL:{}", k.replace('\t', " · ")),
    )
}

#[test]
fn hinl_the_forced_inline_attributes_are_pinned() {
    // the reader: a closure's row is its fn's ; plain `#[inline]` is no row ; a const written between the attribute and its
    // fn takes the attribute (the fn's row goes) ; an attribute inside a macro's body is placed by no row
    let read = |text: &str| {
        let f: syn::File = syn::parse_str(text).expect("HINL fixture");
        let (r, n) = hinl_rows_of("f.rs", &f);
        let r: Vec<String> = r.into_iter().map(|(k, n)| format!("{k}\t{n}")).collect();
        (r.join(" ; "), n)
    };
    let own = "impl E { #[inline(always)] fn r(&self) { w(#[inline(always)] |k| k, #[inline(always)] |j| j) } #[inline] fn p(&self) {} } #[inline(never)] fn c() {}";
    assert_eq!(
        read(own),
        (
            "f.rs\tclosure\tE::r\talways\t2 ; f.rs\tfn\tE::r\talways\t1 ; f.rs\tfn\tc\tnever\t1"
                .to_string(),
            4
        ),
        "HINL FIXTURE: the owners"
    );
    assert_eq!(
        read(&own.replace(
            "#[inline(always)] fn r",
            "#[inline(always)] const SPARE: u32 = 0; fn r"
        ))
        .0,
        "f.rs\tclosure\tE::r\talways\t2 ; f.rs\tconst\tE::SPARE\talways\t1 ; f.rs\tfn\tc\tnever\t1",
        "HINL FIXTURE: an item between the attribute and its fn"
    );
    assert_eq!(
        read("macro_rules! m { () => { #[inline(always)] fn q() {} } }"),
        (String::new(), 0),
        "HINL FIXTURE: a macro's body"
    );

    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut msgs = Vec::new();
    for s in &load_src() {
        let (rows, placed) = hinl_rows_of(&s.rel, &s.file);
        for (k, n) in rows {
            if k.contains("\tconst\t") || k.contains("\tstatic\t") {
                msgs.push(format!(
                    "HINL OWNER  {} — a const or a static has nothing to inline: it stands between the attribute and the fn \
                     the attribute was written for ; move it",
                    k.replace('\t', " · ")
                ));
            } else {
                got.insert(k, n.to_string());
            }
        }
        let text = String::from_utf8_lossy(&blank(&s.text)).into_owned();
        let written = ["inline(always)", "inline(never)"].map(|w| text.matches(w).count());
        if written.iter().sum::<usize>() != placed {
            msgs.push(format!(
                "HINL UNREAD  {}: {written:?} always / never in the text, {placed} with an owner — an attribute this reader \
                 does not place (a macro's body, `cfg_attr`, another node): name its owner kind in hinl_rows_of",
                s.rel
            ));
        }
    }
    dump(
        "HINL",
        "file\tkind\towner\thow\tcount",
        &got.iter()
            .map(|(k, n)| format!("{k}\t{n}"))
            .collect::<Vec<_>>(),
    );
    let want: BTreeMap<String, String> = table(&tables::get("HINL"))
        .into_iter()
        .map(|r| (r[..4].join("\t"), r[4].clone()))
        .collect();
    for (k, n) in &got {
        match want.get(k) {
            None => msgs.push(hinl_line("NEW", k, "-", n)),
            Some(w) if w != n => msgs.push(hinl_line("CHANGED", k, w, n)),
            _ => {}
        }
    }
    for (k, w) in want.iter().filter(|(k, _)| !got.contains_key(*k)) {
        msgs.push(hinl_line("GONE", k, w, "-"));
    }
    finish("HINL", &msgs);
}

// =====================================================================================
// HSPELT the door uses made from a text (§5.2 Q-NAMERES S5.3)
// =====================================================================================

/// HSPELT's reader: every path `Use::spelt` of a file (a call, or the fn named as a value ; a macro's argument too), by the fn
/// it stands in.
fn hspelt_rows_of(rel: &str, file: &syn::File) -> BTreeMap<String, usize> {
    struct V<'r> {
        rel: &'r str,
        path: Vec<String>,
        rows: BTreeMap<String, usize>,
    }
    impl V<'_> {
        fn within(&mut self, name: String, go: impl FnOnce(&mut Self)) {
            self.path.push(name);
            go(self);
            self.path.pop();
        }
    }
    impl<'a> Visit<'a> for V<'_> {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.within(f.sig.ident.to_string(), |s| visit::visit_item_fn(s, f));
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.within(f.sig.ident.to_string(), |s| visit::visit_impl_item_fn(s, f));
        }
        fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
            self.within(f.sig.ident.to_string(), |s| {
                visit::visit_trait_item_fn(s, f)
            });
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            let ty = type_idents(&i.self_ty).into_iter().next();
            self.within(ty.unwrap_or_else(|| "?".into()), |s| {
                visit::visit_item_impl(s, i)
            });
        }
        fn visit_path(&mut self, p: &'a syn::Path) {
            let seg: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
            if let [.., t, f] = seg.as_slice() {
                if t == "Use" && f == "spelt" {
                    *self
                        .rows
                        .entry(format!("{}\t{}", self.rel, self.path.join("::")))
                        .or_default() += 1;
                }
            }
            visit::visit_path(self, p);
        }
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            for e in mac_exprs(m) {
                self.visit_expr(&e);
            }
        }
    }
    let mut v = V {
        rel,
        path: Vec::new(),
        rows: BTreeMap::new(),
    };
    v.visit_file(file);
    v.rows
}

/// HSPELT's lines: the subject is the fn, the evidence its calls of `spelt`.
fn hspelt_line(kind: &str, k: &str, old: &str, new: &str) -> String {
    let (file, item) = k.split_once('\t').expect("HSPELT key");
    pinform::line(
        "scope_home",
        "HSPELT",
        "TABLE",
        kind,
        &format!("src:{file}::{item}"),
        &pinform::evidence(&src_dir(), file, Some(item), &[("CALL", "spelt")]),
        old,
        new,
        &format!("scope_home.tables#HSPELT:{file} · {item}"),
    )
}

/// HSPELT's hand column: `word=count[+word=count]`, one count per word even for one site, each word of HSPELT_WHY, the sum
/// the row's count: a site more asks for a reason more.
fn hspelt_why(col: &str, n: usize, words: &[String]) -> Option<String> {
    if !col.contains('=') {
        return Some("no `<word>=<count>`".to_string());
    }
    match hand_words(col, n) {
        Err(e) => Some(e),
        Ok(ws) => ws
            .iter()
            .find(|(w, _)| !words.contains(w))
            .map(|(w, _)| format!("`{w}` is no word of HSPELT_WHY")),
    }
}

#[test]
fn hspelt_the_uses_made_from_a_text_are_listed() {
    // the reader: a call, one branch of an `if`, the fn as a value, a macro's argument ; `Use::of`, `is_spelt` and a text are
    // none ; an item in a macro and another name for `Use` are placed by no row, so the text's count says more than the rows do
    let fx = "impl E { fn a(&self, n: &str) { self.w(&crate::lexscope::Use::spelt(n)); self.w(&if one { Use::of(i) } else { Use::spelt(&j) }) } \
              fn b(&self) { let v: Vec<Use> = l.iter().map(Use::spelt).collect(); u.is_spelt(); \"Use::spelt\" } } \
              fn c() { matches!(w(&Use::spelt(n)), Some(_)); m! { fn q() { Use::spelt(n) } } U::spelt(n) }";
    let f: syn::File = syn::parse_str(fx).expect("HSPELT fixture");
    let r: Vec<String> = hspelt_rows_of("f.rs", &f)
        .into_iter()
        .map(|(k, n)| format!("{k}\t{n}"))
        .collect();
    assert_eq!(
        (r.join(" ; "), hspelt_written(fx)),
        ("f.rs\tE::a\t2 ; f.rs\tE::b\t1 ; f.rs\tc\t1".to_string(), 6),
        "HSPELT FIXTURE: the reader"
    );
    // the hand column
    let words = ["made".to_string(), "list".to_string()];
    let ask = |col: &str, n: usize| hspelt_why(col, n, &words).is_none();
    assert_eq!(
        [
            ask("made=2", 2),
            ask("list=1+made=1", 2),
            ask("made", 2),
            ask("made=1", 2),
            ask("held=2", 2),
        ],
        [true, true, false, false, false],
        "HSPELT FIXTURE: the hand column"
    );

    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut msgs = Vec::new();
    for s in &load_src() {
        let rows = hspelt_rows_of(&s.rel, &s.file);
        let (placed, written) = (rows.values().sum::<usize>(), hspelt_written(&s.text));
        if placed != written {
            msgs.push(format!(
                "HSPELT UNREAD  {}: `::spelt` stands {written} time(s) in the text, {placed} with a fn — a use made from a \
                 text where this reader does not look (an item in a macro, another name for `Use`): write the call out",
                s.rel
            ));
        }
        got.extend(rows.into_iter().map(|(k, n)| (k, n.to_string())));
    }
    dump(
        "HSPELT",
        "file\tfn\tcount",
        &got.iter()
            .map(|(k, n)| format!("{k}\t{n}"))
            .collect::<Vec<_>>(),
    );
    let words = col0("HSPELT_WHY");
    let mut want: BTreeMap<String, String> = BTreeMap::new();
    for r in table(&tables::get("HSPELT")) {
        assert_eq!(
            r.len(),
            4,
            "HSPELT table row has {} columns, not 4: {r:?}",
            r.len()
        );
        if let Some(e) = hspelt_why(&r[3], r[2].parse().expect("count"), &words) {
            msgs.push(format!(
                "HSPELT WHY  {} · {} [{}]: {e} — why does no identifier reach this door ; one that is in hand goes in as \
                 `Use::of`",
                r[0], r[1], r[3]
            ));
        }
        want.insert(r[..2].join("\t"), r[2].clone());
    }
    for (k, n) in &got {
        match want.get(k) {
            None => msgs.push(hspelt_line("NEW", k, "-", n)),
            Some(w) if w != n => msgs.push(hspelt_line("CHANGED", k, w, n)),
            _ => {}
        }
    }
    for (k, w) in want.iter().filter(|(k, _)| !got.contains_key(*k)) {
        msgs.push(hspelt_line("GONE", k, w, "-"));
    }
    finish("HSPELT", &msgs);
}

/// How often `::spelt` stands in a file's code (its comments and literals blanked).
fn hspelt_written(text: &str) -> usize {
    String::from_utf8_lossy(&blank(text))
        .matches("::spelt")
        .count()
}

// =====================================================================================
// H7 fn-local name collections
// =====================================================================================

#[test]
fn h7_the_fn_local_name_collections_are_pinned() {
    let c = run_census();
    // (a) the typed lets
    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut dumped = Vec::new();
    // (b) the untyped lets whose initializer calls a fn returning a String collection
    let str_fns: BTreeSet<&str> = c
        .fns
        .iter()
        .filter(|r| r.returns_str_coll)
        .map(|r| r.simple.as_str())
        .collect();
    let mut got_b: BTreeMap<String, String> = BTreeMap::new();
    for r in &c.fns {
        if !r.str_locals.is_empty() {
            let names: Vec<&str> = r.str_locals.iter().map(|(n, _)| n.as_str()).collect();
            got.insert(
                key(&r.file, &r.qual),
                format!("{}\t{}", names.len(), names.join(",")),
            );
            for (n, t) in &r.str_locals {
                dumped.push(format!("{}\t{}\t{}\tLET\t{n}\t{t}", r.file, r.qual, r.line));
            }
        }
        for (n, callee) in &r.untyped_calls {
            if str_fns.contains(callee.as_str()) {
                let e = got_b.entry(key(&r.file, &r.qual)).or_default();
                if !e.is_empty() {
                    e.push(',');
                }
                write!(e, "{n}={callee}").expect("write");
                dumped.push(format!(
                    "{}\t{}\t{}\tUNTYPED\t{n}\t{callee}",
                    r.file, r.qual, r.line
                ));
            }
        }
    }
    dump(
        "H7",
        "file\tfn\tline\tform\tbinding\ttype_or_callee",
        &dumped,
    );
    let mut msgs = Vec::new();
    let mut want = BTreeMap::new();
    let mut want_b = BTreeMap::new();
    let mut lets = 0usize;
    for row in table(&tables::get("H7")) {
        assert_eq!(
            row.len(),
            4,
            "H7 table row has {} columns, not 4: {row:?}",
            row.len()
        );
        let k = key(&row[0], &row[1]);
        match row[2].as_str() {
            "UNTYPED" => {
                want_b.insert(k, row[3].clone());
            }
            n => {
                lets += n.parse::<usize>().expect("count");
                want.insert(k, format!("{n}\t{}", row[3]));
            }
        }
    }
    let new_row = "a new fn-local name collection: name the unit that adds it (R-LOCAL may only fall), add the row";
    let gone_row = "a fn-local name collection is gone: name the unit, remove the row";
    msgs.extend(diff_rows("H7", &got, &want, new_row, gone_row));
    msgs.extend(diff_rows("H7-untyped", &got_b, &want_b, new_row, gone_row));
    // (c) the 26 readers' collections, each where the list says
    let mut n26 = 0usize;
    for row in table(&tables::get("H7_READERS")) {
        assert_eq!(
            row.len(),
            4,
            "H7 readers row has {} columns, not 4: {row:?}",
            row.len()
        );
        n26 += 1;
        let (file, owner, form, name) = (&row[0], &row[1], &row[2], &row[3]);
        let found = if let Some(st) = form.strip_prefix("field:") {
            c.struct_fields
                .iter()
                .any(|(f, o, s, fd)| f == file && o == owner && s == st && fd == name)
        } else {
            c.fns.iter().any(|r| {
                &r.file == file && &r.qual == owner && r.let_names.iter().any(|n| n == name)
            })
        };
        if !found {
            msgs.push(format!(
                "H7 READER COLLECTION GONE {file} {owner} {form} `{name}` — the reader's name collection moved or left: \
                 name the unit, re-read the reader (g2b REPORT:70-75), fix the row"
            ));
        }
    }
    let counts = format!(
        "lets {lets} fns {} untyped {} readers {n26}",
        want.len(),
        want_b.len()
    );
    if counts != tables::get("H7_COUNTS") {
        msgs.push(format!(
            "H7 COUNTS table [{}] now [{counts}]",
            tables::get("H7_COUNTS")
        ));
    }
    assert!(
        c.files > 100,
        "H7 read {} files: the source root is wrong",
        c.files
    );
    finish("H7", &msgs);
}

// =====================================================================================
// Part 2: a second pass (census_g3's reading of macros) for HM HS HH HSEG HD HK, and the
// struct reach for H5 and HS's store set
// =====================================================================================

/// HM: the mint fns (g3 census_g3.rs MINTS / link.py CALLS).
const MINT_CALLS: &[&str] = &[
    "fq",
    "child_prefix",
    "walk_scopes_key",
    "walk_scopes_key_shadowed",
    "walk_scopes_key_from",
    "walk_scopes_key_inner",
    "walk_out_from",
    "scoped_key_at_or_above",
    "walk_rtn_scopes",
    "hier_resolve",
    "hier_key_within",
    "singleton_scope_key",
    "indexed_gen_singleton",
    "decl_probe_key",
    "gen_rtn_key",
    "walk_scopes",
];
/// HM: a glue literal that starts so is a temp name (link.py TEMP).
const MINT_TEMP: &[&str] = &[
    "$ia_",
    "$dyn_tmp",
    "$repeat_cnt",
    "$sinit",
    "$sfmt_tmp",
    "$popsink",
    "__outpack",
    "__houtpack",
    "{}$sae",
    "{}$sad",
    "$unp$",
    "$ia_ret",
];
/// HM: the fns whose every `push_str` is a mint piece (link.py).
const MINT_PUSH_STR_FNS: &[&str] = &["display_of", "walk_out_from", "gen_rtn_key"];
/// HS: an iteration over a store (census_g3 SCAN).
const SCAN_METHODS: &[&str] = &[
    "iter",
    "keys",
    "values",
    "range",
    "retain",
    "iter_mut",
    "into_iter",
    "drain",
    "values_mut",
    // §5.2 Q-DECLKEY DK3-b: the stores' text entries (lexscope/key.rs, pub(super)) the in-module scans read through
    "iter_text",
    "keys_text",
    "range_text",
];
/// HS / HD: a receiver that is the `Elaborator` (scans.py's window).
const RECV2: &[&str] = &["self", "s", "me", "this"];
/// HS: the map / set types a store set is keyed by.
const KEYED_COLL: &[&str] = &[
    "BTreeMap", "HashMap", "BTreeSet", "HashSet", "IndexMap", "IndexSet",
];
/// HS / H5 (§5.2 Q-DECLKEY DK1-1): the stores' two types (`lexscope/key.rs`), by their exact names:
/// a `BTreeMap<String, V>` / `BTreeSet<String>` held privately (window w9's `Deref` / `DerefMut` deleted
/// at DK3-b), so a field of one is still a `String`-keyed store (HS's store set, H5's name-typed fields).
const WINDOW_TYPES: &[&str] = &["Keyed", "KeyedSet"];
/// HS / H5 (§5.2 Q-RTNSCOPE RS1, RS-8 ; q7): the key records, by their exact names: a store retyped to one is still a
/// `String`-keyed store (HS_STORES / HS) and a name-typed field (H5) — a retype is no structure change in a store census.
const KEY_RECORDS: &[&str] = &["RtnKey"];

/// The frame carriers of `lexscope/frames.rs` whose inner set / map is keyed by a name: String-keyed
/// stores for HS (`string_keyed`) and name-typed for H5.
const FRAME_KEYED: &[&str] = &["NameSet", "NameMap"];

/// The frame carriers of `lexscope/frames.rs` of another shape (a name stack, a per-block name map,
/// one optional name): name-typed for H5 only.
const FRAME_SHAPED: &[&str] = &["NameStack", "BlockNames", "IterName"];
/// HH: a probe of a store (k4.py READ less the compiler-only ops).
const HH_READ: &[&str] = &[
    "get",
    "contains_key",
    "contains",
    "range",
    "get_mut",
    // §5.2 Q-DECLKEY DK1-3: the AtKey entries of a store
    "get_at",
    "contains_at",
];
/// HH: the walks that make a read a composite step (k4.py WALK).
const HH_WALK: &[&str] = &[
    "walk_scopes_key",
    "walk_scopes_key_shadowed",
    "walk_scopes_key_from",
    "scoped_key_at_or_above",
    "walk_scopes",
    "walk_rtn_scopes",
    "hier_resolve",
];
/// HSEG: the text-test methods.
const SEG_METHODS: &[&str] = &[
    "split",
    "rsplit",
    "split_once",
    "rsplit_once",
    "splitn",
    "rsplitn",
    "split_terminator",
    "find",
    "rfind",
    "starts_with",
    "ends_with",
    "strip_prefix",
    "strip_suffix",
    "contains",
    "trim_start_matches",
    "trim_end_matches",
];
/// HSEG: the methods whose non-literal argument is a text-ancestry test or cut.
const SEG_DYN: &[&str] = &["starts_with", "strip_prefix", "ends_with", "strip_suffix"];
/// HD: the display-chain fields (DELTA6 F1) — the Elaborator's three until LS2-d, and their
/// names inside `lexscope::Scopes` from LS2-d on (`disp_chain`, `disp_root`, `disp_method`).
const DISPLAY_FIELDS: &[&str] = &[
    "block_scope",
    "block_scope_root",
    "cur_class_method",
    "disp_chain",
    "disp_root",
    "disp_method",
];
/// HD: a method that mutates its receiver (census_fields.rs MUT).
const HD_MUT: &[&str] = &[
    "push",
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
    "extend_from_slice",
    "splice",
    "swap_remove",
    "split_off",
    "sort",
    "sort_by",
    "sort_by_key",
    "sort_unstable",
    "dedup",
    "reverse",
    "fill",
    "clone_from",
    "as_mut",
    "entry",
    "or_insert",
    "or_default",
    "or_insert_with",
    "values_mut",
    "take",
    "replace",
    "set",
    "borrow_mut",
    "push_str",
    "push_back",
    "push_front",
    "pop_back",
    "pop_front",
    "retain_mut",
    "get_or_insert_with",
    "insert",
];
/// HK / HF_CALLS (§5.2 Q-RTNSCOPE RS-10, DELTA21F F2.2): the scope entries whose callers know the kind, each with the index of
/// the argument that names the scope it enters — ONE list, read by `Pass2::called` (HK) and by `HfWalk` (HF_CALLS). A routine
/// scope entry of lexscope/rtn.rs (`with_func_scope`, `with_itask_scope`) wraps `with_scope` and is listed as one.
const HK_ENTRY_ARG: &[(&str, usize)] = &[
    ("with_scope", 1),
    ("with_scope_chain", 0),
    ("elaborate_instance", 1),
    ("with_func_scope", 0),
    ("with_itask_scope", 0),
];
/// HK (§5.2 Q-SCOPEBIND B3k): the entries whose NAME carries the kind they enter (no
/// `ScopeKind` argument): a routine scope wrapper, a block chain, the definition and package swaps.
const HK_KIND_OF_ENTRY: &[(&str, &str)] = &[
    ("with_func_scope", "FrameRoutine"),
    ("with_itask_scope", "InlineTask"),
    ("with_scope_chain", "Block"),
    ("scope_swap_def", "Definition"),
    ("scope_swap_pkg", "Package"),
];
/// HK (§5.2 Q-SCOPEBIND B3k): the hand KIND column's word -> the `ScopeKind` the producer's call
/// must pass (`None`: a word that names no producer kind — a recorded text, the caller's, the
/// empty scope).
fn hk_kind_of_word(w: &str) -> Result<Option<&'static str>, String> {
    Ok(Some(match w {
        "DEFINITION" => "Definition",
        "PACKAGE" => "Package",
        "INTERFACE-INSTANCE" => "InterfaceInstance",
        "GEN-LOOP" => "GenLoopIter",
        "GEN-SINGLETON" => "GenSingleton",
        "BLOCK" | "BLOCK-CHAIN" => "Block",
        "CLASS-METHOD" => "ClassMethod",
        "FRAME-ROUTINE" => "FrameRoutine",
        "INLINE-TASK" => "InlineTask",
        "ROOT-INSTANCE" => "RootInstance",
        "INSTANCE" => "Instance",
        "INSTANCE-ARRAY-ELEM" => "InstanceArrayElem",
        "RECORDED" | "BY-CALLER" | "EMPTY" => return Ok(None),
        o => return Err(format!("`{o}` is no KIND word")),
    }))
}
/// HK (§5.2 Q-SCOPEBIND B3k): the `<K>` of an argument spelled `..ScopeKind::<K>`.
fn hk_kind_arg(e: &Expr) -> Option<String> {
    let Expr::Path(p) = e else { return None };
    let n = p.path.segments.len();
    (n >= 2 && p.path.segments[n - 2].ident == "ScopeKind")
        .then(|| p.path.segments[n - 1].ident.to_string())
}
/// RS-10: the argument index of `name` when it is a scope entry of `list`.
fn hk_entry_arg(list: &[(&str, usize)], name: &str) -> Option<usize> {
    list.iter().find(|(n, _)| *n == name).map(|(_, i)| *i)
}
/// H5: a type ident that makes a field name-typed (census_fields.rs NAME_TYPES).
const NAME_TYPES: &[&str] = &["String", "str", "Symbol", "Ident"];

/// What the second pass records per fn.
#[derive(Default)]
struct Fn2 {
    file: String,
    qual: String,
    simple: String,
    line: usize,
    /// HM: (mint kind, name)
    mints: Vec<(String, String)>,
    /// HS: (field, method) of an iteration over `<recv>.<field>`
    scans: Vec<(String, String)>,
    /// HH: the `let` bindings holding an `fq` mint (the latest binding of a name)
    fq_locals: BTreeMap<String, String>,
    /// HH: (store, op, mint) — mint = `let:<name>@<n>` or `call<n>`, n the fq call's ordinal
    reads: Vec<(String, String, String)>,
    fq_calls: usize,
    /// every called name (method or path)
    calls: BTreeSet<String>,
    /// HSEG: (method, argument)
    segs: Vec<(String, String)>,
    /// HD: (field, access)
    disp: Vec<(String, String)>,
    /// HK: the scope-entry calls
    entries: Vec<String>,
    /// HK (§5.2 Q-SCOPEBIND B3k): the scope kinds this fn's calls pass (a `ScopeKind::<K>`
    /// argument, or the kind an entry's name carries: [`HK_KIND_OF_ENTRY`])
    kinds: Vec<String>,
    /// H5_V: the fn's signature facts
    sig: SigFacts,
}

struct Pass2<'a> {
    file: String,
    stack: Vec<usize>,
    out: &'a mut Vec<Fn2>,
    write_nodes: BTreeSet<usize>,
    /// the enclosing impls' (self type, trait)
    impls: Vec<(String, String)>,
}

/// Through `&`, `( )`, `.borrow()` / `.borrow_mut()`: the `(base, field)` of a field access.
fn field_of2(e: &Expr) -> Option<(&Expr, String)> {
    match e {
        Expr::Field(f) => match &f.member {
            syn::Member::Named(i) => Some((&f.base, i.to_string())),
            syn::Member::Unnamed(_) => None,
        },
        Expr::Reference(r) => field_of2(&r.expr),
        Expr::Paren(p) => field_of2(&p.expr),
        Expr::MethodCall(m) if m.method == "borrow" || m.method == "borrow_mut" => {
            field_of2(&m.receiver)
        }
        _ => None,
    }
}

fn is_recv2(e: &Expr) -> bool {
    matches!(single_path(e), Some(n) if RECV2.contains(&n.as_str()))
}

/// Through `&`, `( )` and a value-keeping method: the expression a key argument is.
fn strip_key(e: &Expr) -> &Expr {
    match e {
        Expr::Reference(r) => strip_key(&r.expr),
        Expr::Paren(p) => strip_key(&p.expr),
        Expr::MethodCall(m)
            if matches!(
                m.method.to_string().as_str(),
                "clone" | "as_str" | "as_ref" | "to_string" | "to_owned" | "as_deref"
            ) =>
        {
            strip_key(&m.receiver)
        }
        _ => e,
    }
}

/// `<x>.fq(..)` or `fq(..)`, or (§5.2 Q-DECLKEY DK1-3) `<x>.at_cur(..)`: the current-prefix read key.
fn is_fq_call(e: &Expr) -> bool {
    match strip_key(e) {
        Expr::MethodCall(m) => m.method == "fq" || m.method == "at_cur",
        Expr::Call(c) => {
            matches!(&*c.func, Expr::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "fq"))
        }
        _ => false,
    }
}

/// A `"…"` literal of glue: letters, digits, `_ [ ] $ .` and `{…}` holes (link.py GLUE).
fn is_glue(lit: &str) -> bool {
    let b = lit.as_bytes();
    if b.len() < 2 || b[0] != b'"' || b[b.len() - 1] != b'"' {
        return false;
    }
    let inner = &b[1..b.len() - 1];
    let mut i = 0;
    while i < inner.len() {
        let c = inner[i];
        if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'[' | b']' | b'$' | b'.') {
            i += 1;
        } else if c == b'{' {
            let mut j = i + 1;
            while j < inner.len() && inner[j] != b'}' && inner[j] != b'{' {
                j += 1;
            }
            if j >= inner.len() || inner[j] != b'}' {
                return false;
            }
            i = j + 1;
        } else {
            return false;
        }
    }
    true
}

/// HM: the kind of a `format!` / `write!` glue literal, if it is a mint.
fn glue_kind(lit: &str) -> Option<&'static str> {
    if !is_glue(lit) || !(lit.contains('.') || lit.contains('$')) {
        return None;
    }
    let inner = &lit[1..lit.len() - 1];
    let scoped = ["$blk$", "$func$", "$pkg$", "$class$", "$itask$"]
        .iter()
        .any(|p| inner.contains(p))
        || inner.contains('.');
    if MINT_TEMP.iter().any(|p| inner.starts_with(p)) || !scoped {
        Some("fmt-tempname")
    } else {
        Some("fmt")
    }
}

/// HSEG: a literal argument's source text and value.
fn lit_arg(e: &Expr) -> Option<(String, String)> {
    match e {
        Expr::Lit(l) => match &l.lit {
            syn::Lit::Str(s) => Some((s.token().to_string(), s.value())),
            syn::Lit::Char(c) => Some((c.token().to_string(), c.value().to_string())),
            _ => None,
        },
        Expr::Reference(r) => lit_arg(&r.expr),
        Expr::Paren(p) => lit_arg(&p.expr),
        _ => None,
    }
}

impl Pass2<'_> {
    fn cur(&mut self) -> Option<&mut Fn2> {
        let i = *self.stack.last()?;
        Some(&mut self.out[i])
    }

    fn push_fn(
        &mut self,
        attrs: &[syn::Attribute],
        vis: &syn::Visibility,
        sig: &syn::Signature,
        in_impl: bool,
    ) -> bool {
        if has_cfg_test(attrs) {
            return false;
        }
        let simple = sig.ident.to_string();
        let qual = match self.stack.last() {
            Some(&o) => format!("{}::{}", self.out[o].qual, simple),
            None => simple.clone(),
        };
        let sig = sig_facts(vis, sig, self.impls.last().filter(|_| in_impl));
        self.out.push(Fn2 {
            file: self.file.clone(),
            qual,
            simple,
            sig,
            ..Default::default()
        });
        self.stack.push(self.out.len() - 1);
        true
    }

    fn mint(&mut self, kind: &str, name: &str) {
        if let Some(c) = self.cur() {
            c.mints.push((kind.to_string(), name.to_string()));
        }
    }

    /// HK (§5.2 Q-SCOPEBIND B3k): the kinds a call of `name` with `args` passes.
    fn kind_args<'e>(&mut self, name: &str, args: impl Iterator<Item = &'e Expr>) {
        let mut ks: Vec<String> = args.filter_map(hk_kind_arg).collect();
        if let Some((_, k)) = HK_KIND_OF_ENTRY.iter().find(|(n, _)| *n == name) {
            ks.push(k.to_string());
        }
        if let Some(c) = self.cur() {
            c.kinds.extend(ks);
        }
    }

    fn called(&mut self, name: &str) {
        if let Some(c) = self.cur() {
            c.calls.insert(name.to_string());
            if hk_entry_arg(HK_ENTRY_ARG, name).is_some() {
                c.entries.push(name.to_string());
            }
        }
        // §5.2 Q-DECLKEY DK2 (E-1c): a named entry mints as the walk it calls did
        if MINT_CALLS.contains(&name) || named_entry(name).is_some() {
            self.mint("call", name);
        }
        if name == "is_gen_scope_segment" {
            if let Some(c) = self.cur() {
                c.segs.push((name.to_string(), "-".to_string()));
            }
        }
    }

    /// HH: a store probe whose key is an `fq` mint, directly or through a `let`.
    fn key_read(&mut self, store: &str, op: &str, arg: &Expr) {
        let k = strip_key(arg);
        let mint = if is_fq_call(k) {
            let Some(c) = self.cur() else { return };
            // the fq call itself is counted when the argument is visited
            format!("call{}", c.fq_calls + 1)
        } else if let Some(n) = single_path(k) {
            match self.cur().and_then(|c| c.fq_locals.get(&n)) {
                Some(id) => id.clone(),
                None => return,
            }
        } else {
            return;
        };
        if let Some(c) = self.cur() {
            c.reads.push((store.to_string(), op.to_string(), mint));
        }
    }

    fn mark_place(&mut self, e: &Expr) {
        match e {
            Expr::Field(f) => {
                self.write_nodes.insert(f as *const _ as usize);
                self.mark_place(&f.base);
            }
            Expr::Index(i) => self.mark_place(&i.expr),
            Expr::Paren(p) => self.mark_place(&p.expr),
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.mark_place(&u.expr),
            Expr::MethodCall(m)
                if [
                    "borrow_mut",
                    "get_mut",
                    "last_mut",
                    "first_mut",
                    "iter_mut",
                    "entry",
                    "as_mut",
                    "values_mut",
                ]
                .contains(&m.method.to_string().as_str()) =>
            {
                self.mark_place(&m.receiver)
            }
            _ => {}
        }
    }

    fn visit_macro_args(&mut self, mac: &syn::Macro) {
        if mac.path.is_ident("matches") {
            let parser = |input: ParseStream| -> syn::Result<(Expr, Option<Expr>)> {
                let e: Expr = input.parse()?;
                input.parse::<Token![,]>()?;
                let _ = Pat::parse_multi_with_leading_vert(input)?;
                let g = if input.peek(Token![if]) {
                    input.parse::<Token![if]>()?;
                    Some(input.parse::<Expr>()?)
                } else {
                    None
                };
                let _ = input.parse::<Option<Token![,]>>()?;
                Ok((e, g))
            };
            if let Ok((e, g)) = parser.parse2(mac.tokens.clone()) {
                self.visit_expr(&e);
                if let Some(g) = g {
                    self.visit_expr(&g);
                }
                return;
            }
        }
        if let Ok(list) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone())
        {
            for e in &list {
                self.visit_expr(e);
            }
            return;
        }
        // census_g3: the first expression only
        let first = |input: ParseStream| -> syn::Result<Expr> {
            let e: Expr = input.parse()?;
            let _: proc_macro2::TokenStream = input.parse()?;
            Ok(e)
        };
        if let Ok(e) = first.parse2(mac.tokens.clone()) {
            self.visit_expr(&e);
        }
    }
}

impl<'ast> Visit<'ast> for Pass2<'_> {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if self.push_fn(&f.attrs, &f.vis, &f.sig, false) {
            visit::visit_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if self.push_fn(&f.attrs, &f.vis, &f.sig, true) {
            visit::visit_impl_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if self.push_fn(&f.attrs, &syn::Visibility::Inherited, &f.sig, false) {
            visit::visit_trait_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if !has_cfg_test(&i.attrs) {
            self.impls.push(impl_names(i));
            visit::visit_item_impl(self, i);
            self.impls.pop();
        }
    }
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !has_cfg_test(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }
    fn visit_local(&mut self, l: &'ast syn::Local) {
        if let Some(init) = &l.init {
            let mut names = Vec::new();
            pat_names(&l.pat, &mut names);
            let single = matches!(&l.pat, Pat::Ident(_) | Pat::Type(_)) && names.len() == 1;
            if let Some(c) = self.cur() {
                if single && init.diverge.is_none() && is_fq_call(&init.expr) {
                    // the initializer's fq call is the next one counted
                    let id = format!("let:{}@{}", names[0], c.fq_calls + 1);
                    c.fq_locals.insert(names[0].clone(), id);
                } else {
                    // a rebinding of the name holds no fq key
                    for n in &names {
                        c.fq_locals.remove(n);
                    }
                }
            }
        }
        visit::visit_local(self, l);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let meth = m.method.to_string();
        if HD_MUT.contains(&meth.as_str()) {
            self.mark_place(&m.receiver);
        }
        // HM: `<recv>.cur_prefix.clone()` (the receiver the field itself)
        if meth == "clone"
            && matches!(&*m.receiver, Expr::Field(f) if matches!(&f.member, syn::Member::Named(i) if i == "cur_prefix"))
        {
            self.mint("curp", "cur_prefix.clone()");
        }
        // HM after LS2a: the bridge's copy `<recv>.lex.cur_prefix_text().to_string()` (the
        // same mint with the entry's name)
        if meth == "to_string"
            && matches!(&*m.receiver, Expr::MethodCall(b) if b.method == "cur_prefix_text"
                && matches!(&*b.receiver, Expr::Field(f) if matches!(&f.member, syn::Member::Named(i) if i == "lex")))
        {
            self.mint("curp", "cur_prefix_text().to_string()");
        }
        self.visit_expr(&m.receiver);
        self.called(&meth);
        self.kind_args(&meth, m.args.iter());
        if meth == "fq" || meth == "at_cur" {
            if let Some(c) = self.cur() {
                c.fq_calls += 1;
            }
        }
        // HM: join(".") and the accumulator pushes
        if meth == "join"
            && m.args
                .first()
                .and_then(lit_arg)
                .is_some_and(|(t, _)| t == "\".\"")
        {
            self.mint("join", "join");
        }
        if meth == "push" || meth == "push_str" {
            let dot = meth == "push"
                && m.args
                    .first()
                    .and_then(lit_arg)
                    .is_some_and(|(t, _)| t == "'.'" || t == "'$'");
            let simple = self.cur().map(|c| c.simple.clone()).unwrap_or_default();
            if dot || (meth == "push_str" && MINT_PUSH_STR_FNS.contains(&simple.as_str())) {
                self.mint("push", &meth);
            }
        }
        // HS
        if SCAN_METHODS.contains(&meth.as_str()) {
            if let Some((base, f)) = field_of2(&m.receiver) {
                if is_recv2(base) {
                    if let Some(c) = self.cur() {
                        c.scans.push((f, meth.clone()));
                    }
                }
            }
        }
        // HH
        if HH_READ.contains(&meth.as_str()) {
            // a field of any receiver, or a fn-local table
            let store = field_of2(&m.receiver).map(|(_, f)| f).or_else(|| {
                single_path(strip_key(&m.receiver)).filter(|n| !RECV2.contains(&n.as_str()))
            });
            if let (Some(store), Some(a)) = (store, m.args.first()) {
                self.key_read(&store, &meth, a);
            }
        }
        // HSEG
        if SEG_METHODS.contains(&meth.as_str()) {
            if let Some(a) = m.args.first() {
                let row = match lit_arg(a) {
                    Some((t, v)) => {
                        (v.contains(['.', '$', '[']) || v.contains("::") || meth == "strip_prefix")
                            .then_some(t)
                    }
                    None => SEG_DYN
                        .contains(&meth.as_str())
                        .then(|| format!("<{}>", red(a))),
                };
                if let (Some(t), Some(c)) = (row, self.cur()) {
                    c.segs.push((meth.clone(), t));
                }
            }
        }
        for a in &m.args {
            self.visit_expr(a);
        }
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let Expr::Path(p) = &*c.func {
            if let Some(last) = p.path.segments.last() {
                let n = last.ident.to_string();
                self.called(&n);
                self.kind_args(&n, c.args.iter());
                if n == "fq" {
                    if let Some(r) = self.cur() {
                        r.fq_calls += 1;
                    }
                }
            }
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_index(&mut self, i: &'ast syn::ExprIndex) {
        if let Some((_, store)) = field_of2(&i.expr) {
            self.key_read(&store, "index", &i.index);
        }
        visit::visit_expr_index(self, i);
    }
    fn visit_expr_for_loop(&mut self, fl: &'ast syn::ExprForLoop) {
        if let Some((base, f)) = field_of2(&fl.expr) {
            if is_recv2(base) {
                if let Some(c) = self.cur() {
                    c.scans.push((f, "for".to_string()));
                }
            }
        }
        visit::visit_expr_for_loop(self, fl);
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let n = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        if n == "format" || n == "write" {
            let lit = mac.tokens.clone().into_iter().find_map(|t| match t {
                proc_macro2::TokenTree::Literal(x) => {
                    let s = x.to_string();
                    (s.starts_with('"') || s.starts_with("r\"") || s.starts_with("r#")).then_some(s)
                }
                _ => None,
            });
            if let Some(kind) = lit.as_deref().and_then(glue_kind) {
                self.mint(kind, &n);
            }
        }
        self.visit_macro_args(mac);
    }
    fn visit_expr_assign(&mut self, a: &'ast syn::ExprAssign) {
        self.mark_place(&a.left);
        visit::visit_expr_assign(self, a);
    }
    fn visit_expr_binary(&mut self, b: &'ast syn::ExprBinary) {
        if matches!(
            b.op,
            syn::BinOp::AddAssign(_)
                | syn::BinOp::SubAssign(_)
                | syn::BinOp::MulAssign(_)
                | syn::BinOp::DivAssign(_)
                | syn::BinOp::RemAssign(_)
                | syn::BinOp::BitXorAssign(_)
                | syn::BinOp::BitAndAssign(_)
                | syn::BinOp::BitOrAssign(_)
                | syn::BinOp::ShlAssign(_)
                | syn::BinOp::ShrAssign(_)
        ) {
            self.mark_place(&b.left);
        }
        visit::visit_expr_binary(self, b);
    }
    fn visit_expr_reference(&mut self, r: &'ast syn::ExprReference) {
        if r.mutability.is_some() {
            self.mark_place(&r.expr);
        }
        visit::visit_expr_reference(self, r);
    }
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if let syn::Member::Named(i) = &f.member {
            let n = i.to_string();
            if DISPLAY_FIELDS.contains(&n.as_str()) {
                let acc = if self.write_nodes.contains(&(f as *const _ as usize)) {
                    "write"
                } else {
                    "read"
                };
                if let Some(c) = self.cur() {
                    c.disp.push((n, acc.to_string()));
                }
            }
        }
        visit::visit_expr_field(self, f);
    }
    fn visit_expr_struct(&mut self, s: &'ast syn::ExprStruct) {
        for fv in &s.fields {
            if let syn::Member::Named(i) = &fv.member {
                let n = i.to_string();
                if DISPLAY_FIELDS.contains(&n.as_str()) {
                    if let Some(c) = self.cur() {
                        c.disp.push((n, "init".to_string()));
                    }
                }
            }
        }
        visit::visit_expr_struct(self, s);
    }
}

/// A struct the crate declares: its file and fields (name, type, visibility as `vis_str`).
struct StructInfo {
    file: String,
    fields: Vec<(String, syn::Type, String)>,
}

/// census_fields.rs's struct collector: every struct outside a `#[cfg(test)]` mod, and the
/// type aliases.
struct StructV<'a> {
    file: String,
    out: &'a mut BTreeMap<String, Vec<StructInfo>>,
    aliases: &'a mut BTreeMap<String, syn::Type>,
}

impl<'ast> Visit<'ast> for StructV<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !has_cfg_test(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }
    fn visit_item_type(&mut self, t: &'ast syn::ItemType) {
        self.aliases.insert(t.ident.to_string(), (*t.ty).clone());
    }
    fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
        if has_cfg_test(&s.attrs) {
            return;
        }
        let fields = s
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let n = f
                    .ident
                    .as_ref()
                    .map(|i| i.to_string())
                    .unwrap_or_else(|| i.to_string());
                (n, f.ty.clone(), vis_str(&f.vis))
            })
            .collect();
        self.out
            .entry(s.ident.to_string())
            .or_default()
            .push(StructInfo {
                file: self.file.clone(),
                fields,
            });
    }
}

/// census_fields.rs's type text.
fn type_str(t: &syn::Type) -> String {
    match t {
        syn::Type::Path(p) => p
            .path
            .segments
            .iter()
            .map(|seg| {
                let mut s = seg.ident.to_string();
                if let syn::PathArguments::AngleBracketed(a) = &seg.arguments {
                    let args: Vec<String> = a
                        .args
                        .iter()
                        .filter_map(|g| match g {
                            syn::GenericArgument::Type(t) => Some(type_str(t)),
                            syn::GenericArgument::Lifetime(l) => Some(format!("'{}", l.ident)),
                            _ => None,
                        })
                        .collect();
                    write!(s, "<{}>", args.join(", ")).expect("write");
                }
                s
            })
            .collect::<Vec<_>>()
            .join("::"),
        syn::Type::Reference(r) => format!(
            "&{}{}",
            if r.mutability.is_some() { "mut " } else { "" },
            type_str(&r.elem)
        ),
        syn::Type::Slice(r) => format!("[{}]", type_str(&r.elem)),
        syn::Type::Array(r) => format!("[{}; N]", type_str(&r.elem)),
        syn::Type::Tuple(tt) => format!(
            "({})",
            tt.elems.iter().map(type_str).collect::<Vec<_>>().join(", ")
        ),
        syn::Type::Paren(r) => type_str(&r.elem),
        _ => "?".into(),
    }
}

/// The second pass over the crate, and the struct reach.
struct Census2 {
    fns: Vec<Fn2>,
    structs: BTreeMap<String, Vec<StructInfo>>,
    aliases: BTreeMap<String, syn::Type>,
}

fn run_census2() -> Census2 {
    census2_of(&load_src())
}

/// The second pass and the struct collector over a set of files (the crate's, or a fixture's).
fn census2_of(srcs: &[Src]) -> Census2 {
    let mut fns = Vec::new();
    let mut structs = BTreeMap::new();
    let mut aliases = BTreeMap::new();
    for s in srcs {
        let mut recs = Vec::new();
        Pass2 {
            file: s.rel.clone(),
            stack: Vec::new(),
            out: &mut recs,
            write_nodes: BTreeSet::new(),
            impls: Vec::new(),
        }
        .visit_file(&s.file);
        StructV {
            file: s.rel.clone(),
            out: &mut structs,
            aliases: &mut aliases,
        }
        .visit_file(&s.file);
        let blanked = blank(&s.text);
        let mut cursor = 0usize;
        for r in &mut recs {
            if let Some(p) = find_fn(&blanked, cursor, &r.simple) {
                r.line = s.text.as_bytes()[..p]
                    .iter()
                    .filter(|&&c| c == b'\n')
                    .count()
                    + 1;
                cursor = p + 2;
            }
        }
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for r in &mut recs {
            let n = seen.entry(r.qual.clone()).or_default();
            *n += 1;
            if *n > 1 {
                r.qual = format!("{}#{}", r.qual, n);
            }
        }
        fns.extend(recs);
    }
    Census2 {
        fns,
        structs,
        aliases,
    }
}

impl Census2 {
    /// A type's idents with the crate's type aliases expanded (census_fields.rs).
    fn expand(&self, ty: &syn::Type) -> Vec<String> {
        let mut ids = type_idents(ty);
        let mut k = 0;
        while k < ids.len() && ids.len() < 400 {
            if let Some(t) = self.aliases.get(&ids[k]) {
                ids.extend(type_idents(t));
            }
            k += 1;
        }
        ids
    }

    /// The structs reached from `Elaborator` and `ConstFrame` through field types, in
    /// census_fields.rs's order.
    fn reached(&self) -> Vec<String> {
        let mut order = Vec::new();
        let mut seen = BTreeSet::new();
        let mut queue = vec!["ConstFrame".to_string(), "Elaborator".to_string()];
        while let Some(sn) = queue.pop() {
            if !seen.insert(sn.clone()) {
                continue;
            }
            order.push(sn.clone());
            for si in self.structs.get(&sn).map(Vec::as_slice).unwrap_or(&[]) {
                for (_, ty, _) in &si.fields {
                    for id in self.expand(ty) {
                        if self.structs.contains_key(&id) && !seen.contains(&id) {
                            queue.push(id);
                        }
                    }
                }
            }
        }
        order
    }

    /// HS's store set: the `Elaborator` fields whose type is a map / set keyed by `String`.
    fn keyed_stores(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for si in self
            .structs
            .get("Elaborator")
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            for (n, ty, _) in &si.fields {
                if string_keyed(ty) {
                    out.insert(n.clone());
                }
            }
        }
        out
    }

    fn has_fn(&self, file: &str, simple: &str) -> bool {
        self.fns
            .iter()
            .any(|r| r.file == file && r.simple == simple)
    }

    /// H5_V's HEAD(T): from the outside of the type inwards, an alias expanded in place, the first
    /// type name that is a struct of lexscope/frames.rs, a WINDOW_TYPES, COLL or NAME_TYPES name ;
    /// with the last name of its first type argument (`""` none). Any other name is passed through.
    fn door_head(
        &self,
        t: &syn::Type,
        frames: &BTreeSet<&str>,
        depth: usize,
    ) -> Option<(String, String)> {
        match t {
            syn::Type::Path(p) => {
                for seg in &p.path.segments {
                    let id = seg.ident.to_string();
                    let args = type_args(seg);
                    if frames.contains(id.as_str())
                        || [WINDOW_TYPES, COLL, NAME_TYPES]
                            .iter()
                            .any(|l| l.contains(&id.as_str()))
                    {
                        let first = match args.first() {
                            Some(syn::Type::Path(fp)) => fp
                                .path
                                .segments
                                .last()
                                .map(|s| s.ident.to_string())
                                .unwrap_or_default(),
                            _ => String::new(),
                        };
                        return Some((id, first));
                    }
                    if let Some(at) = self.aliases.get(&id).filter(|_| depth < 8) {
                        if let Some(h) = self.door_head(at, frames, depth + 1) {
                            return Some(h);
                        }
                    }
                    if let Some(h) = args.iter().find_map(|a| self.door_head(a, frames, depth)) {
                        return Some(h);
                    }
                }
                None
            }
            syn::Type::Reference(r) => self.door_head(&r.elem, frames, depth),
            syn::Type::Slice(r) => self.door_head(&r.elem, frames, depth),
            syn::Type::Array(r) => self.door_head(&r.elem, frames, depth),
            syn::Type::Paren(r) => self.door_head(&r.elem, frames, depth),
            syn::Type::Group(r) => self.door_head(&r.elem, frames, depth),
            syn::Type::Tuple(tt) => tt
                .elems
                .iter()
                .find_map(|e| self.door_head(e, frames, depth)),
            _ => None,
        }
    }

    /// private-closed's type text: aliases expanded, references and DOOR_WRAPPERS removed at every
    /// depth, each path cut to its last name, `String` written `str` and `Vec<T>` `[T]`.
    fn door_text(&self, t: &syn::Type, depth: usize) -> String {
        match t {
            syn::Type::Path(p) => {
                let Some(seg) = p.path.segments.last() else {
                    return "?".into();
                };
                let id = seg.ident.to_string();
                let args = type_args(seg);
                if let Some(at) = self
                    .aliases
                    .get(&id)
                    .filter(|_| depth < 8 && args.is_empty())
                {
                    return self.door_text(at, depth + 1);
                }
                if args.len() == 1 && DOOR_WRAPPERS.contains(&id.as_str()) {
                    return self.door_text(args[0], depth);
                }
                if args.len() == 1 && id == "Vec" {
                    return format!("[{}]", self.door_text(args[0], depth));
                }
                if id == "String" {
                    return "str".into();
                }
                if args.is_empty() {
                    return id;
                }
                let inner: Vec<String> = args.iter().map(|a| self.door_text(a, depth)).collect();
                format!("{id}<{}>", inner.join(", "))
            }
            syn::Type::Reference(r) => self.door_text(&r.elem, depth),
            syn::Type::Slice(r) => format!("[{}]", self.door_text(&r.elem, depth)),
            syn::Type::Array(r) => format!("[{}]", self.door_text(&r.elem, depth)),
            syn::Type::Paren(r) => self.door_text(&r.elem, depth),
            syn::Type::Group(r) => self.door_text(&r.elem, depth),
            syn::Type::Tuple(tt) => {
                let inner: Vec<String> =
                    tt.elems.iter().map(|e| self.door_text(e, depth)).collect();
                format!("({})", inner.join(", "))
            }
            _ => "?".into(),
        }
    }

    /// H5_V: the door of field `f` (visibility `vis`, type `ty`) of a struct of `file`, and its
    /// `by` — the definitions of H5_V's head, first match.
    fn door(&self, file: &str, vis: &str, ty: &syn::Type) -> (String, String) {
        let out = |d: &str, by: &str| (d.to_string(), by.to_string());
        if file.starts_with("lexscope/") {
            return out("inside", "-");
        }
        let frames: BTreeSet<&str> = self
            .structs
            .iter()
            .filter(|(_, v)| v.iter().any(|s| s.file == FRAMES_FILE))
            .map(|(k, _)| k.as_str())
            .collect();
        let names_text = |t: &syn::Type| {
            self.expand(t)
                .iter()
                .any(|i| COLL.contains(&i.as_str()) || NAME_TYPES.contains(&i.as_str()))
        };
        let mut lent_open = None;
        match self.door_head(ty, &frames, 0) {
            Some((h, _)) if frames.contains(h.as_str()) => {
                let lent: Vec<&Fn2> = self
                    .fns
                    .iter()
                    .filter(|r| {
                        r.file == FRAMES_FILE && r.sig.impl_ty == h && r.sig.impl_trait.is_empty()
                    })
                    .filter(|r| !is_private(&r.sig.vis) && r.sig.outs.iter().any(names_text))
                    .collect();
                match lent.iter().find(|r| !lexscope_only(&r.sig.vis, &r.file)) {
                    None if lent.is_empty() => return out("carrier", &h),
                    None => return out("carrier-lent", &lent[0].simple),
                    Some(r) => lent_open = Some(format!("out:{}", r.simple)),
                }
            }
            Some((h, _)) if WINDOW_TYPES.contains(&h.as_str()) => return out("keyed", &h),
            Some((h, k)) if COLL.contains(&h.as_str()) && KEY_RECORDS.contains(&k.as_str()) => {
                return out("routine-key", &k);
            }
            _ => {}
        }
        let want = self.door_text(ty, 0);
        let opener = self.fns.iter().find(|r| {
            r.file == file
                && !is_private(&r.sig.vis)
                && r.sig.outs.iter().any(|t| {
                    let mut el = Vec::new();
                    tuple_elems(t, &mut el);
                    self.door_text(t, 0) == want || el.iter().any(|e| self.door_text(e, 0) == want)
                })
        });
        let private = is_private(vis);
        let root = file == "lib.rs";
        if private && !root && lent_open.is_none() && opener.is_none() {
            return out("private-closed", "-");
        }
        let by = if !private {
            "pub-field".to_string()
        } else if root {
            "root-struct".to_string()
        } else if let Some(r) = lent_open {
            r
        } else if let Some(r) = opener {
            format!("out:{}", r.simple)
        } else {
            "std".to_string()
        };
        ("open".to_string(), by)
    }
}

/// The file whose structs are the frame carriers (H5_V's `carrier`).
const FRAMES_FILE: &str = "lexscope/frames.rs";

/// The wrappers private-closed's compare removes from both sides.
const DOOR_WRAPPERS: &[&str] = &[
    "Option", "Rc", "Box", "RefCell", "OnceCell", "Cell", "Ref", "RefMut", "Arc", "Cow",
];

/// A path segment's type arguments.
fn type_args(seg: &syn::PathSegment) -> Vec<&syn::Type> {
    match &seg.arguments {
        syn::PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|g| match g {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// A type and, for a tuple, each of its elements (nested tuples flattened).
fn tuple_elems<'t>(t: &'t syn::Type, out: &mut Vec<&'t syn::Type>) {
    match t {
        syn::Type::Tuple(tt) => tt.elems.iter().for_each(|e| tuple_elems(e, out)),
        syn::Type::Paren(p) => tuple_elems(&p.elem, out),
        _ => out.push(t),
    }
}

/// No visibility token, or one that names the item's own module.
fn is_private(vis: &str) -> bool {
    matches!(vis, "priv" | "pub(self)" | "pub(in self)")
}

/// Visible inside lexscope only: `pub(super)` in a direct child file of lexscope, or a
/// `pub(in crate::lexscope ..)` path.
fn lexscope_only(vis: &str, file: &str) -> bool {
    let child = file.starts_with("lexscope/")
        && file.matches('/').count() == 1
        && file != "lexscope/mod.rs";
    (vis == "pub(super)" && child)
        || vis == "pub(in crate::lexscope)"
        || vis.starts_with("pub(in crate::lexscope::")
}

/// A map / set type (through `Option`, `RefCell`, `Rc`, `Box`, `Bound`) whose first type
/// argument is `String`, or a type of WINDOW_TYPES or FRAME_KEYED.
fn string_keyed(ty: &syn::Type) -> bool {
    let syn::Type::Path(p) = ty else { return false };
    let Some(last) = p.path.segments.last() else {
        return false;
    };
    let id = last.ident.to_string();
    if WINDOW_TYPES.contains(&id.as_str()) || FRAME_KEYED.contains(&id.as_str()) {
        return true;
    }
    let syn::PathArguments::AngleBracketed(a) = &last.arguments else {
        return false;
    };
    let first = a.args.iter().find_map(|g| match g {
        syn::GenericArgument::Type(t) => Some(t),
        _ => None,
    });
    let Some(first) = first else { return false };
    if KEYED_COLL.contains(&id.as_str()) {
        return matches!(first, syn::Type::Path(fp) if fp.path.is_ident("String")
            || KEY_RECORDS.iter().any(|k| fp.path.is_ident(k)));
    }
    matches!(id.as_str(), "Option" | "RefCell" | "Rc" | "Box" | "Bound") && string_keyed(first)
}

/// A pinned hand column `a=2+b=1` (or one word for every site of the row): its words, each
/// counted, checked against the row's count.
fn hand_words(col: &str, n: usize) -> Result<Vec<(String, usize)>, String> {
    if !col.contains('=') {
        return Ok(vec![(col.to_string(), n)]);
    }
    let mut out = Vec::new();
    for part in col.split('+') {
        let Some((w, k)) = part.split_once('=') else {
            return Err(format!("`{part}` has no `=<count>`"));
        };
        let k: usize = k.parse().map_err(|_| format!("`{part}`: count"))?;
        out.push((w.to_string(), k));
    }
    let sum: usize = out.iter().map(|(_, k)| k).sum();
    if sum != n {
        return Err(format!("the words count {sum}, the row {n}"));
    }
    Ok(out)
}

fn dbg_counts(m: &BTreeMap<String, usize>) -> String {
    format!("{m:?}")
}

// =====================================================================================
// HM the mints of scope-qualified text
// =====================================================================================

fn hm_rows(c: &Census2) -> Vec<(String, String, usize)> {
    let mut agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &c.fns {
        for (kind, name) in &r.mints {
            let e = agg
                .entry(format!("{}\t{}\t{kind}\t{name}", r.file, r.qual))
                .or_insert((0, r.line));
            e.0 += 1;
        }
    }
    agg.into_iter()
        .map(|(k, (n, line))| (k, n.to_string(), line))
        .collect()
}

#[test]
fn hm_the_mints_of_scope_text_are_pinned() {
    // the pass sees a mint inside a `matches!` guard (strings.rs:139, the row census_g3
    // missed), a glue literal, a `join(".")`, a `cur_prefix.clone()` and a temp name
    let probe = syn::parse_file(
        "impl E { fn m(&self, b: &X) -> bool { let a = format!(\"{}.{}\", self.cur_prefix, 1); \
         let t = format!(\"$ia_tmp${}\", 2); let p = self.cur_prefix.clone(); let j = v.join(\".\"); \
         matches!(&b.kind, K::I(p) if self.walk_scopes_key_shadowed(&p.n, |k| self.s.contains_key(k)).is_some()) } }",
    )
    .expect("probe parses");
    let mut recs = Vec::new();
    Pass2 {
        file: "probe".into(),
        stack: Vec::new(),
        out: &mut recs,
        write_nodes: BTreeSet::new(),
        impls: Vec::new(),
    }
    .visit_file(&probe);
    assert_eq!(
        recs[0].mints,
        [
            ("fmt".to_string(), "format".to_string()),
            ("fmt-tempname".into(), "format".into()),
            ("curp".into(), "cur_prefix.clone()".into()),
            ("join".into(), "join".into()),
            ("call".into(), "walk_scopes_key_shadowed".into()),
        ],
        "HM's pass no longer reads a glue literal, a temp name, a clone, a join or a `matches!` guard"
    );

    let c = run_census2();
    let rows = hm_rows(&c);
    let mut got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, v, _)| (k.clone(), v.clone()))
        .collect();
    let dumped: Vec<String> = rows
        .iter()
        .map(|(k, v, l)| format!("{k}\t{l}\t{v}"))
        .collect();
    dump("HM", "file\tfn\tkind\tname\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_tag: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for row in table(&tables::get("HM")) {
        assert_eq!(
            row.len(),
            6,
            "HM table row has {} columns, not 6: {row:?}",
            row.len()
        );
        let k = row[..4].join("\t");
        let n: usize = row[4].parse().expect("count");
        if row[2] == "derived-fn" {
            // HAND: a fn returning text its body mints (G3's compile probe named it ; no
            // syntax sees "returns key / prefix text")
            if !c.has_fn(&row[0], &row[3]) {
                msgs.push(format!(
                    "HM HAND ROW GONE {} — the derived mint fn is not in the file: name the unit, remove the row",
                    k.replace('\t', " · ")
                ));
            }
            got.insert(k.clone(), n.to_string());
        }
        match hand_words(&row[5], n) {
            Ok(ws) => {
                for (w, k) in ws {
                    *by_tag.entry(w).or_default() += k;
                }
            }
            Err(e) => msgs.push(format!(
                "HM TAG {} [{}]: {e}",
                k.replace('\t', " · "),
                row[5]
            )),
        }
        *by_kind.entry(row[2].clone()).or_default() += n;
        total += n;
        want.insert(k, n.to_string());
    }
    msgs.extend(diff_rows(
        "HM",
        &got,
        &want,
        "a new mint of scope-qualified text (or a mint moved fn): name the unit that adds it (Q-DECLKEY DK1 takes \
         every mint into lexscope), read what the text is and tag it (key / scope / segment / display / spelling), \
         add the row",
        "a mint is gone: name the unit, remove the row",
    ));
    let counts = format!(
        "mints {total} kinds {} tags {}",
        dbg_counts(&by_kind),
        dbg_counts(&by_tag)
    );
    if counts != tables::get("HM_COUNTS") {
        msgs.push(format!(
            "HM COUNTS table [{}] now [{counts}]",
            tables::get("HM_COUNTS")
        ));
    }
    finish("HM", &msgs);
}

// =====================================================================================
// HS the key scans
// =====================================================================================

#[test]
fn hs_the_key_scans_are_pinned() {
    let c = run_census2();
    // the store set: Elaborator fields keyed by `String`, pinned by name
    let stores = c.keyed_stores();
    let pinned: BTreeSet<String> = tables::get("HS_STORES")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    dump(
        "HS_STORES",
        "store",
        &stores.iter().cloned().collect::<Vec<_>>(),
    );
    let mut msgs = Vec::new();
    for s in stores.difference(&pinned) {
        msgs.push(format!(
            "HS NEW STORE {s} — an Elaborator field keyed by String: name the unit, add it to HS_STORES (its scans \
             join the census)"
        ));
    }
    for s in pinned.difference(&stores) {
        msgs.push(format!(
            "HS GONE STORE {s} — no longer an Elaborator field keyed by String: name the unit (a retype to a key \
             record is LS3 / DK1's), remove it from HS_STORES"
        ));
    }
    let mut agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &c.fns {
        for (f, m) in &r.scans {
            if stores.contains(f) {
                let e = agg
                    .entry(format!("{}\t{}\t{f}\t{m}", r.file, r.qual))
                    .or_insert((0, r.line));
                e.0 += 1;
            }
        }
    }
    let mut got: BTreeMap<String, String> = agg
        .iter()
        .map(|(k, (n, _))| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = agg
        .iter()
        .map(|(k, (n, l))| format!("{k}\t{l}\t{n}"))
        .collect();
    dump("HS", "file\tfn\tstore\tmethod\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for row in table(&tables::get("HS")) {
        assert_eq!(
            row.len(),
            7,
            "HS table row has {} columns, not 7: {row:?}",
            row.len()
        );
        let k = row[..4].join("\t");
        let n: usize = row[4].parse().expect("count");
        if row[5].starts_with("HAND:") {
            // a scan the store set does not hold (a Vec field, a parameter): the fn must
            // still call the method on that receiver
            let found = c.fns.iter().any(|r| {
                r.file == row[0]
                    && r.qual == row[1]
                    && (r.scans.iter().any(|(f, m)| f == &row[2] && m == &row[3])
                        || r.calls.contains(&row[3]))
            });
            if !found {
                msgs.push(format!(
                    "HS HAND ROW GONE {} — re-read the fn: the scan moved or left, fix or remove the row",
                    k.replace('\t', " · ")
                ));
            }
            got.insert(k.clone(), n.to_string());
        }
        match hand_words(row[5].trim_start_matches("HAND:"), n) {
            Ok(ws) => {
                for (w, k) in ws {
                    *by_kind.entry(w).or_default() += k;
                }
            }
            Err(e) => msgs.push(format!(
                "HS KIND {} [{}]: {e}",
                k.replace('\t', " · "),
                row[5]
            )),
        }
        total += n;
        want.insert(k, n.to_string());
    }
    msgs.extend(diff_rows(
        "HS",
        &got,
        &want,
        "a new iteration over a String-keyed store: name the unit that adds it, read whether it reads the key text \
         (TEXT-SCAN-ANSWERS / PRINT/DUMP / KEY-BLIND) and its lexscope entry (g4/c/entries.tsv's SCAN rows), add the row",
        "a key scan is gone: name the unit, remove the row",
    ));
    let counts = format!(
        "stores {} scans {total} kinds {}",
        pinned.len(),
        dbg_counts(&by_kind)
    );
    if counts != tables::get("HS_COUNTS") {
        msgs.push(format!(
            "HS COUNTS table [{}] now [{counts}]",
            tables::get("HS_COUNTS")
        ));
    }
    finish("HS", &msgs);
}

// =====================================================================================
// HH the current-prefix reads
// =====================================================================================

#[test]
fn hh_the_current_prefix_reads_are_pinned() {
    // the reader: an fq key as the argument, through a `let`, and an index
    let probe = syn::parse_file(
        "impl E { fn r(&self, n: &str) { let key = self.fq(n); let _ = self.symbols.get(&key); \
         let _ = self.params.contains_key(&self.fq(n).clone()); let _ = &self.wide[&key]; \
         let _ = self.walk_scopes_key(n, |k| self.symbols.contains_key(k)); \
         let _ = self.symbols.get_at(&self.lex.at_cur(n)); } }",
    )
    .expect("probe parses");
    let mut recs = Vec::new();
    Pass2 {
        file: "probe".into(),
        stack: Vec::new(),
        out: &mut recs,
        write_nodes: BTreeSet::new(),
        impls: Vec::new(),
    }
    .visit_file(&probe);
    assert_eq!(
        recs[0].reads,
        [
            (
                "symbols".to_string(),
                "get".to_string(),
                "let:key@1".to_string()
            ),
            ("params".into(), "contains_key".into(), "call2".into()),
            ("wide".into(), "index".into(), "let:key@1".into()),
            ("symbols".into(), "get_at".into(), "call3".into()),
        ],
        "HH's reader no longer links an fq / at_cur key through a `let`, a direct argument or an index"
    );

    let c = run_census2();
    let mut agg: BTreeMap<String, (BTreeMap<String, usize>, usize)> = BTreeMap::new();
    for r in &c.fns {
        // §5.2 Q-DECLKEY DK2 (E-1c): a named entry's call makes a read a composite step as its walk's did
        let walks = HH_WALK.iter().any(|w| r.calls.contains(*w))
            || r.calls.iter().any(|n| named_entry(n).is_some());
        for (store, op, mint) in &r.reads {
            let others = r.reads.iter().any(|(s, _, m)| m == mint && s != store);
            let role = if walks || others {
                "composite"
            } else {
                "whole"
            };
            let e = agg
                .entry(format!("{}\t{}\t{store}\t{role}", r.file, r.qual))
                .or_insert((BTreeMap::new(), r.line));
            *e.0.entry(op.clone()).or_default() += 1;
        }
    }
    let fmt_ops = |m: &BTreeMap<String, usize>| {
        m.iter()
            .map(|(o, n)| format!("{o}={n}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let got: BTreeMap<String, String> = agg
        .iter()
        .map(|(k, (ops, _))| (k.clone(), fmt_ops(ops)))
        .collect();
    let dumped: Vec<String> = agg
        .iter()
        .map(|(k, (ops, l))| format!("{k}\t{l}\t{}", fmt_ops(ops)))
        .collect();
    dump("HH", "file\tfn\tstore\trole\tline\tops", &dumped);
    let mut want = BTreeMap::new();
    let mut by_role: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_store: BTreeMap<String, usize> = BTreeMap::new();
    for row in table(&tables::get("HH")) {
        assert_eq!(
            row.len(),
            5,
            "HH table row has {} columns, not 5: {row:?}",
            row.len()
        );
        let n: usize = row[4]
            .split(',')
            .map(|p| p.split_once('=').map_or(0, |(_, k)| k.parse().unwrap_or(0)))
            .sum();
        *by_role.entry(row[3].clone()).or_default() += n;
        *by_store.entry(row[2].clone()).or_default() += n;
        want.insert(row[..4].join("\t"), row[4].clone());
    }
    let mut msgs = diff_rows(
        "HH",
        &got,
        &want,
        "a new read of a store by a current-prefix key (`fq`, no walk): name the unit that adds it — this table PINS \
         today's sites and does not close the door (premise2 B3: a key entry called with the current scope is an \
         fq this rule does not see) — and add the row",
        "a current-prefix read is gone: name the unit, remove the row",
    );
    let total: usize = by_role.values().sum();
    let counts = format!(
        "reads {total} roles {} stores {}",
        dbg_counts(&by_role),
        dbg_counts(&by_store)
    );
    if counts != tables::get("HH_COUNTS") {
        msgs.push(format!(
            "HH COUNTS table [{}] now [{counts}]",
            tables::get("HH_COUNTS")
        ));
    }
    finish("HH", &msgs);
}

// =====================================================================================
// HSEG the segment-text tests
// =====================================================================================

#[test]
fn hseg_the_segment_text_tests_are_pinned() {
    let c = run_census2();
    let mut agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &c.fns {
        for (m, a) in &r.segs {
            let e = agg
                .entry(format!("{}\t{}\t{m}\t{a}", r.file, r.qual))
                .or_insert((0, r.line));
            e.0 += 1;
        }
    }
    let got: BTreeMap<String, String> = agg
        .iter()
        .map(|(k, (n, _))| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = agg
        .iter()
        .map(|(k, (n, l))| format!("{k}\t{l}\t{n}"))
        .collect();
    dump("HSEG", "file\tfn\tmethod\targ\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    let mut by_tag: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_unit: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for row in table(&tables::get("HSEG")) {
        assert_eq!(
            row.len(),
            7,
            "HSEG table row has {} columns, not 7: {row:?}",
            row.len()
        );
        let k = row[..4].join("\t");
        let n: usize = row[4].parse().expect("count");
        for (col, map) in [(&row[5], &mut by_tag), (&row[6], &mut by_unit)] {
            match hand_words(col, n) {
                Ok(ws) => {
                    for (w, k) in ws {
                        *map.entry(w).or_default() += k;
                    }
                }
                Err(e) => msgs.push(format!("HSEG {} [{col}]: {e}", k.replace('\t', " · "))),
            }
        }
        total += n;
        want.insert(k, n.to_string());
    }
    msgs.extend(diff_rows(
        "HSEG",
        &got,
        &want,
        "a new test of segment text (`.` / `$` / `[` / `::` in a cut or a test, a non-literal prefix test, \
         is_gen_scope_segment): name the unit that adds it, read whether it tests a scope path, a key, a spelling or \
         display text, give it the unit that owns it (walk / LS4 / DK3 / DK4 / RS1 / none), add the row",
        "a segment-text test is gone: name the unit, remove the row",
    ));
    let counts = format!(
        "tests {total} tags {} units {}",
        dbg_counts(&by_tag),
        dbg_counts(&by_unit)
    );
    if counts != tables::get("HSEG_COUNTS") {
        msgs.push(format!(
            "HSEG COUNTS table [{}] now [{counts}]",
            tables::get("HSEG_COUNTS")
        ));
    }
    finish("HSEG", &msgs);
}

// =====================================================================================
// H5 the name-typed fields
// =====================================================================================

#[test]
fn h5_the_name_typed_fields_are_classified() {
    let c = run_census2();
    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut dumped = Vec::new();
    let mut field_of: BTreeMap<String, (&str, &str, &syn::Type)> = BTreeMap::new();
    for sn in c.reached() {
        for si in c.structs.get(&sn).map(Vec::as_slice).unwrap_or(&[]) {
            for (f, ty, vis) in &si.fields {
                let ids = c.expand(ty);
                if ids.iter().any(|i| {
                    NAME_TYPES.contains(&i.as_str())
                        || WINDOW_TYPES.contains(&i.as_str())
                        || KEY_RECORDS.contains(&i.as_str())
                        || FRAME_KEYED.contains(&i.as_str())
                        || FRAME_SHAPED.contains(&i.as_str())
                }) {
                    let k = format!("{sn}\t{}\t{f}", si.file);
                    let t = type_str(ty);
                    dumped.push(format!("{k}\t{t}"));
                    got.insert(k.clone(), t);
                    field_of.insert(k, (si.file.as_str(), vis.as_str(), ty));
                }
            }
        }
    }
    dump("H5", "struct\tfile\tfield\ttype", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    let mut by_class: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_store: BTreeMap<String, usize> = BTreeMap::new();
    let mut coded_v = Vec::new();
    for row in table(&tables::get("H5")) {
        assert_eq!(
            row.len(),
            7,
            "H5 table row has {} columns, not 7: {row:?}",
            row.len()
        );
        let k = row[..3].join("\t");
        if row[4].is_empty() || row[4] == "-" || row[5].is_empty() || row[5] == "-" {
            msgs.push(format!(
                "H5 UNCLASSIFIED {} — give it a class (G1: BINDING / NOT) and its code by reading",
                k.replace('\t', " · ")
            ));
        }
        *by_class
            .entry(format!("{}:{}", row[4], row[5]))
            .or_default() += 1;
        *by_store.entry(row[6].clone()).or_default() += 1;
        want.insert(k, row[3].clone());
    }
    for row in pinform::cur_rows("scope_home.tables", "H5") {
        if row.get(5).is_some_and(|c| c == "V") {
            coded_v.push(row[..3].join("\t"));
        }
    }
    msgs.extend(diff_rows(
        "H5",
        &got,
        &want,
        "a new name-typed field (a String / str / Symbol / Ident in its type, on a struct the Elaborator reaches): \
         name the unit that adds it, classify it (BINDING code V R T S, or NOT code D CTX I INPUT COPY DEF G CHK X) \
         and give it its store class (g3 fields_keyed.tsv / G4: KEYED-*, ROUTINE, SCOPE, DISPLAY, OUTPUT, KEY, -), \
         add the row — no unclassified name-typed field",
        "a name-typed field is gone (or no longer name-typed: a retype to a key / scope record names its unit): \
         remove the row",
    ));
    let counts = format!(
        "fields {} classes {} stores {}",
        want.len(),
        dbg_counts(&by_class),
        dbg_counts(&by_store)
    );
    if counts != tables::get("H5_COUNTS") {
        msgs.push(format!(
            "H5 COUNTS table [{}] now [{counts}]",
            tables::get("H5_COUNTS")
        ));
    }
    msgs.extend(h5_v_check(&c, &coded_v, &field_of));
    finish("H5", &msgs);
}

/// H5_V's door definitions, cell by cell: per door one text that computes to it and the nearest
/// text that does not (round 2's `declared_names()` and `widths()` shapes among the second).
#[test]
fn h5_v_door_fixture() {
    const FR: &str = "pub(crate) struct NameSet(BTreeSet<String>);
        impl NameSet { pub(crate) fn fr_has(&self, n: &str) -> bool { self.0.contains(n) } }";
    /// A fixture cell's files: (path under crates/elaborate/src, text).
    type Files<'r> = Vec<(&'r str, String)>;
    let door = |files: &[(&str, String)], sn: &str, f: &str| -> String {
        let srcs: Vec<Src> = files
            .iter()
            .map(|(rel, text)| Src {
                rel: rel.to_string(),
                text: text.clone(),
                file: syn::parse_file(text).expect("fixture parses"),
            })
            .collect();
        let c = census2_of(&srcs);
        let si = &c.structs[sn][0];
        let (_, ty, vis) = si.fields.iter().find(|x| x.0 == f).expect("fixture field");
        let (d, by) = c.door(&si.file, vis, ty);
        format!("{d} {by}")
    };
    fn one<'r>(rel: &'r str, text: &str) -> Files<'r> {
        vec![(rel, text.to_string())]
    }
    let fr = |extra: &str| (FRAMES_FILE, format!("{FR} impl NameSet {{ {extra} }}"));
    let holder = ("holder.rs", "struct Holder { names: NameSet }".to_string());
    let cells: Vec<(Files<'_>, &str, &str, &str)> = vec![
        (one("lexscope/key.rs", "pub(crate) struct Keyed<V>(BTreeMap<String, V>);"), "Keyed", "0", "inside -"),
        (one("key.rs", "pub(crate) struct Keyed<V>(BTreeMap<String, V>);"), "Keyed", "0", "private-closed -"),
        (vec![fr(""), holder.clone()], "Holder", "names", "carrier NameSet"),
        (vec![fr("pub(crate) fn fr_all(&self) -> &BTreeSet<String> { &self.0 }"), holder.clone()],
            "Holder", "names", "open out:fr_all"),
        (vec![fr("fn fr_all(&self) -> &BTreeSet<String> { &self.0 }"), holder.clone()],
            "Holder", "names", "carrier NameSet"),
        (vec![fr("pub(super) fn fr_inner(&self) -> &BTreeSet<String> { &self.0 }"), holder.clone()],
            "Holder", "names", "carrier-lent fr_inner"),
        (vec![fr("pub(in crate) fn fr_inner(&self) -> &BTreeSet<String> { &self.0 }"), holder.clone()],
            "Holder", "names", "open out:fr_inner"),
        (one("holder.rs", "struct Holder { m: Keyed<u32> }"), "Holder", "m", "keyed Keyed"),
        (one("holder.rs", "struct Holder { m: BTreeMap<String, Keyed<u32>> }"), "Holder", "m", "private-closed -"),
        (one("holder.rs", "struct Holder { m: HashMap<RtnKey, Vec<u32>> }"), "Holder", "m", "routine-key RtnKey"),
        (one("holder.rs", "struct Holder { m: HashMap<(RtnKey, u32), u32> }"), "Holder", "m", "private-closed -"),
        (one("s.rs", "struct S { names: BTreeSet<String> } impl S { pub(crate) fn n(&self) -> usize { 0 } \
             fn all(&self) -> &BTreeSet<String> { &self.names } }"), "S", "names", "private-closed -"),
        (one("pkg_body_scope.rs", "pub(crate) struct RtnPkgScope { declared: Rc<BTreeSet<String>> } impl RtnPkgScope \
             { pub(crate) fn declared_names(&self) -> &BTreeSet<String> { &self.declared } }"),
            "RtnPkgScope", "declared", "open out:declared_names"),
        (one("bound/frame.rs", "pub(crate) struct ConstFrame { envw: BTreeMap<String, u32> } impl ConstFrame \
             { pub(crate) fn widths(&self) -> &BTreeMap<String, u32> { &self.envw } }"),
            "ConstFrame", "envw", "open out:widths"),
        (one("p.rs", "struct P { name: String } impl P { pub(crate) fn name(&self) -> &str { &self.name } }"),
            "P", "name", "open out:name"),
        (one("p.rs", "struct P { names: BTreeSet<String> } pub(crate) fn split(p: P) -> (u32, BTreeSet<String>) { .. }"),
            "P", "names", "open out:split"),
        (one("p.rs", "struct P { names: BTreeSet<String> } pub(crate) fn fill(o: &mut BTreeSet<String>) {}"),
            "P", "names", "open out:fill"),
        (one("p.rs", "type Names = BTreeSet<String>; struct P { names: Names } \
             impl P { pub(crate) fn get(&self) -> &BTreeSet<String> { &self.names } }"), "P", "names", "open out:get"),
        (one("p.rs", "pub(crate) struct P { pub(crate) names: BTreeSet<String> }"), "P", "names", "open pub-field"),
        (one("lib.rs", "struct Elaborator { names: BTreeSet<String> }"), "Elaborator", "names", "open root-struct"),
    ];
    let mut bad = Vec::new();
    for (files, sn, f, want) in &cells {
        let got = door(files, sn, f);
        if got != *want {
            bad.push(format!(
                "{sn}.{f} in {:?}: computed [{got}] want [{want}]",
                files[0].0
            ));
        }
    }
    assert!(bad.is_empty(), "H5_V door fixture:\n{}", bad.join("\n"));
}

/// H5_V: every field H5 codes V (and the census reaches) with the door its definitions compute,
/// against the table ; `owner` is read on an `open` row only ; H5_V_COUNTS by door.
fn h5_v_check(
    c: &Census2,
    coded_v: &[String],
    field_of: &BTreeMap<String, (&str, &str, &syn::Type)>,
) -> Vec<String> {
    let mut got = BTreeMap::new();
    let mut by_door: BTreeMap<String, usize> = BTreeMap::new();
    let mut dumped = Vec::new();
    for k in coded_v {
        let Some(&(file, vis, ty)) = field_of.get(k) else {
            continue;
        };
        let (door, by) = c.door(file, vis, ty);
        *by_door.entry(door.clone()).or_default() += 1;
        dumped.push(format!("{k}\t{door}\t{by}"));
        got.insert(k.clone(), format!("{door}\t{by}"));
    }
    dump("H5_V", "struct\tfile\tfield\tdoor\tby", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    for row in table(&tables::get("H5_V")) {
        assert_eq!(
            row.len(),
            6,
            "H5_V table row has {} columns, not 6: {row:?}",
            row.len()
        );
        let k = row[..3].join("\t");
        let open = row[3] == "open";
        if open == (row[5].is_empty() || row[5] == "-") {
            msgs.push(format!(
                "H5_V OWNER {} [{}] — an `open` row names the row that owns the field, or `none yet` ; \
                 any other door's owner is `-`",
                k.replace('\t', " · "),
                row[5]
            ));
        }
        want.insert(k, format!("{}\t{}", row[3], row[4]));
    }
    msgs.extend(diff_rows(
        "H5_V",
        &got,
        &want,
        "a field coded V with no H5_V row: add it with the door and `by` the test computed, and its owner",
        "an H5_V row whose field H5 does not code V (or does not have): remove the row",
    ));
    let counts = format!("rows {} doors {}", got.len(), dbg_counts(&by_door));
    if counts != tables::get("H5_V_COUNTS") {
        msgs.push(format!(
            "H5_V COUNTS table [{}] now [{counts}]",
            tables::get("H5_V_COUNTS")
        ));
    }
    msgs
}

// =====================================================================================
// HD the display-chain fields' writers and readers
// =====================================================================================

#[test]
fn hd_the_display_chain_accesses_are_pinned() {
    let c = run_census2();
    let mut agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &c.fns {
        for (f, a) in &r.disp {
            let e = agg
                .entry(format!("{}\t{}\t{f}\t{a}", r.file, r.qual))
                .or_insert((0, r.line));
            e.0 += 1;
        }
    }
    let got: BTreeMap<String, String> = agg
        .iter()
        .map(|(k, (n, _))| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = agg
        .iter()
        .map(|(k, (n, l))| format!("{k}\t{l}\t{n}"))
        .collect();
    dump("HD", "file\tfn\tfield\taccess\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for row in table(&tables::get("HD")) {
        assert_eq!(
            row.len(),
            5,
            "HD table row has {} columns, not 5: {row:?}",
            row.len()
        );
        let n: usize = row[4].parse().expect("count");
        *by.entry(format!("{}:{}", row[2], row[3])).or_default() += n;
        want.insert(row[..4].join("\t"), n.to_string());
    }
    let mut msgs = diff_rows(
        "HD",
        &got,
        &want,
        "a new access of a display-chain field (block_scope, block_scope_root, cur_class_method): name the unit — \
         LS2-d makes the three private to lexscope ; a reader that feeds a store key or a compare is PM20's \
         falsifier — add the row",
        "a display-chain access is gone: name the unit, remove the row",
    );
    let counts = dbg_counts(&by);
    if counts != tables::get("HD_COUNTS") {
        msgs.push(format!(
            "HD COUNTS table [{}] now [{counts}]",
            tables::get("HD_COUNTS")
        ));
    }
    finish("HD", &msgs);
}

// =====================================================================================
// HK the producers' scope kinds
// =====================================================================================

/// RS-10's fixture (DELTA21F F2.2): the scope entries of one block, read by `HfWalk` (name and argument) and by `Pass2::called`
/// (name), both from HK_ENTRY_ARG: a routine scope entry named there is an entry of both readers, one not named there of neither.
#[test]
fn hk_entry_arg_fixture() {
    let src = "impl E { fn fx(&mut self, s: &mut E) { self.with_func_scope(&k, |s| s.x()); s.with_itask_scope(&t, |s| ()); \
               self.with_scope(crate::ScopeKind::Block, &seg, |s| ()); self.with_scope_chain(&segs, |s| ()); } }";
    let file: syn::File = syn::parse_str(src).expect("fixture parses");
    let syn::Item::Impl(im) = &file.items[0] else {
        panic!("fixture: an impl")
    };
    let syn::ImplItem::Fn(f) = &im.items[0] else {
        panic!("fixture: a fn")
    };
    let mut w = HfWalk {
        path: Vec::new(),
        loops: Vec::new(),
        closure: 0,
        names: BTreeSet::new(),
        block: Vec::new(),
        evs: Vec::new(),
        lexmod: false,
    };
    w.body_block(&f.block);
    let hf: Vec<(String, String)> = w
        .evs
        .iter()
        .filter_map(|a| match &a.ev {
            HfEv::Entry { name, arg } => Some((name.clone(), arg.clone())),
            _ => None,
        })
        .collect();
    let mut recs = Vec::new();
    Pass2 {
        file: "fx.rs".to_string(),
        stack: Vec::new(),
        out: &mut recs,
        write_nodes: BTreeSet::new(),
        impls: Vec::new(),
    }
    .visit_file(&file);
    let hk: Vec<String> = recs.iter().flat_map(|r| r.entries.clone()).collect();
    let want: &[(&str, &str)] = &[
        ("with_func_scope", "&k"),
        ("with_itask_scope", "&t"),
        ("with_scope", "&seg"),
        ("with_scope_chain", "&segs"),
    ];
    let want_hf: Vec<(String, String)> = want
        .iter()
        .map(|(n, a)| (n.to_string(), a.to_string()))
        .collect();
    let want_hk: Vec<String> = want.iter().map(|(n, _)| n.to_string()).collect();
    assert!(
        hf == want_hf && hk == want_hk,
        "HK_ENTRY_ARG FIXTURE  HfWalk {hf:?} · called {hk:?} — want {want_hf:?} from both readers, one list"
    );
}

#[test]
fn hk_the_scope_entry_kinds_are_pinned() {
    let c = run_census();
    let c2 = run_census2();
    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut dumped = Vec::new();
    // the 25 writes of cur_prefix (H3's sites, per fn)
    for (k, v, l) in h3_rows(&c) {
        let sites = v.split('\t').nth(1).unwrap_or("0").to_string();
        dumped.push(format!("{k}\tcur_prefix\t{l}\t{sites}"));
        got.insert(format!("{k}\tcur_prefix"), sites);
    }
    // the callers of with_scope / elaborate_instance
    let mut agg: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for r in &c2.fns {
        for e in &r.entries {
            let x = agg
                .entry(format!("{}\t{}\t{e}", r.file, r.qual))
                .or_insert((0, r.line));
            x.0 += 1;
        }
    }
    for (k, (n, l)) in &agg {
        dumped.push(format!("{k}\t{l}\t{n}"));
        got.insert(k.clone(), n.to_string());
    }
    dump("HK", "file\tfn\twhat\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    // §5.2 Q-SCOPEBIND B3k: the kind's second producer — per fn, the kinds the hand column
    // names against the kinds the fn's calls pass
    let mut hand_kinds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for row in table(&tables::get("HK")) {
        assert_eq!(
            row.len(),
            5,
            "HK table row has {} columns, not 5: {row:?}",
            row.len()
        );
        let k = row[..3].join("\t");
        let n: usize = row[3].parse().expect("count");
        match hand_words(&row[4], n) {
            Ok(ws) => {
                for (w, k) in ws {
                    *by.entry(format!("{}:{w}", row[2])).or_default() += k;
                    let set = hand_kinds.entry(row[..2].join("\t")).or_default();
                    match hk_kind_of_word(&w) {
                        Ok(Some(kind)) => {
                            set.insert(kind.to_string());
                        }
                        Ok(None) => {}
                        Err(e) => msgs.push(format!(
                            "HK KIND {} [{}]: {e}",
                            row[..3].join(" · "),
                            row[4]
                        )),
                    }
                }
            }
            Err(e) => msgs.push(format!(
                "HK KIND {} [{}]: {e}",
                k.replace('\t', " · "),
                row[4]
            )),
        }
        want.insert(k, n.to_string());
    }
    // the funnel's own fns (lexscope/mod.rs) pass a kind to one another ; HK pins the producers'
    // callers, so a kind read there is not a row
    let mut read_kinds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for r in &c2.fns {
        if r.kinds.is_empty() || r.file == "lexscope/mod.rs" {
            continue;
        }
        read_kinds
            .entry(format!("{}\t{}", r.file, r.qual))
            .or_default()
            .extend(r.kinds.iter().cloned());
    }
    let fns: BTreeSet<&String> = hand_kinds.keys().chain(read_kinds.keys()).collect();
    let none = BTreeSet::new();
    for f in fns {
        let h = hand_kinds.get(f).unwrap_or(&none);
        let r = read_kinds.get(f).unwrap_or(&none);
        if h != r {
            msgs.push(format!(
                "HK KIND-READ {}: the hand column names {h:?}, the fn's calls pass {r:?}",
                f.replace('\t', " · ")
            ));
        }
    }
    msgs.extend(diff_rows(
        "HK",
        &got,
        &want,
        "a new scope entry (a write of cur_prefix, a with_scope or elaborate_instance call): name the unit, read the \
         kind its PRODUCER knows (G4 OWED-k ; DELTA6 F2's 13 kinds ; LS2 passes it to `enter`), add the row",
        "a scope entry is gone: name the unit, remove the row",
    ));
    let counts = dbg_counts(&by);
    if counts != tables::get("HK_COUNTS") {
        msgs.push(format!(
            "HK COUNTS table [{}] now [{counts}]",
            tables::get("HK_COUNTS")
        ));
    }
    finish("HK", &msgs);
}

// =====================================================================================
// HF the shape of each `cur_prefix` write site (LS1 part 3)
// =====================================================================================

/// HF: a position — the statement index in a block (index, block length) or a control
/// construct entered (`then`, `else`, `arm<j>`, `for`, `while`, `loop`, `blk`,
/// `closure`, `letelse`). Expressions that are not control constructs add no step.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    S(usize, usize),
    C(String),
}

fn path_text(p: &[Step]) -> String {
    if p.is_empty() {
        return "body".into();
    }
    p.iter()
        .map(|s| match s {
            Step::S(i, _) => format!("s{i}"),
            Step::C(c) => c.clone(),
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// A position inside the block `b`: its first step counted back from the block's last
/// statement (`e0` = the last), deeper steps from their block's first.
fn rel_text(b: &[Step], p: &[Step]) -> String {
    if !p.starts_with(b) || p.len() == b.len() {
        return format!("^{}", path_text(p));
    }
    let mut v = Vec::new();
    for (k, s) in p[b.len()..].iter().enumerate() {
        v.push(match (k, s) {
            (0, Step::S(i, n)) => format!("e{}", n - 1 - i),
            (_, Step::S(i, _)) => format!("s{i}"),
            (_, Step::C(c)) => c.clone(),
        });
    }
    v.join("/")
}

/// The token text of an expression, for an ARG column (this test has no `quote`).
fn tx(e: &Expr) -> String {
    let list = |v: &Punctuated<Expr, Token![,]>| v.iter().map(tx).collect::<Vec<_>>().join(", ");
    let path = |p: &syn::Path| {
        p.segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::")
    };
    match e {
        Expr::Path(p) => path(&p.path),
        Expr::Field(f) => match &f.member {
            syn::Member::Named(i) => format!("{}.{i}", tx(&f.base)),
            syn::Member::Unnamed(i) => format!("{}.{}", tx(&f.base), i.index),
        },
        Expr::MethodCall(m) => format!("{}.{}({})", tx(&m.receiver), m.method, list(&m.args)),
        Expr::Call(c) => format!("{}({})", tx(&c.func), list(&c.args)),
        Expr::Macro(m) => {
            match Punctuated::<Expr, Token![,]>::parse_terminated.parse2(m.mac.tokens.clone()) {
                Ok(l) => format!("{}!({})", path(&m.mac.path), list(&l)),
                Err(_) => format!("{}!({})", path(&m.mac.path), m.mac.tokens),
            }
        }
        Expr::Lit(l) => match &l.lit {
            syn::Lit::Str(s) => format!("{:?}", s.value()),
            syn::Lit::Int(i) => i.base10_digits().to_string(),
            syn::Lit::Bool(b) => b.value.to_string(),
            syn::Lit::Char(c) => format!("{:?}", c.value()),
            _ => "lit".into(),
        },
        Expr::Reference(r) => format!(
            "&{}{}",
            if r.mutability.is_some() { "mut " } else { "" },
            tx(&r.expr)
        ),
        Expr::Paren(p) => format!("({})", tx(&p.expr)),
        Expr::Unary(u) => {
            let op = match u.op {
                syn::UnOp::Deref(_) => "*",
                syn::UnOp::Not(_) => "!",
                syn::UnOp::Neg(_) => "-",
                _ => "?",
            };
            format!("{op}{}", tx(&u.expr))
        }
        Expr::Index(i) => format!("{}[{}]", tx(&i.expr), tx(&i.index)),
        Expr::Tuple(t) => format!("({})", list(&t.elems)),
        Expr::Array(a) => format!("[{}]", list(&a.elems)),
        Expr::Cast(c) => format!("{} as _", tx(&c.expr)),
        Expr::Try(t) => format!("{}?", tx(&t.expr)),
        Expr::Closure(_) => "|..| ..".into(),
        _ => "{..}".into(),
    }
}

/// A macro's arguments as expressions (Pass2's reading: a comma list, else the first).
fn mac_exprs(mac: &syn::Macro) -> Vec<Expr> {
    if let Ok(l) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
        return l.into_iter().collect();
    }
    let first = |input: ParseStream| -> syn::Result<Expr> {
        let e: Expr = input.parse()?;
        let _: proc_macro2::TokenStream = input.parse()?;
        Ok(e)
    };
    first.parse2(mac.tokens.clone()).into_iter().collect()
}

/// `matches!`'s arguments `e, pat [if guard] [,]` (§5.2 Q-DECLKEY DK1-6 round 2, HKC).
fn matches_parts(input: ParseStream) -> syn::Result<(Expr, Pat, Option<Expr>)> {
    let e: Expr = input.parse()?;
    let _: Token![,] = input.parse()?;
    let pat = Pat::parse_multi_with_leading_vert(input)?;
    let guard = if input.peek(Token![if]) {
        let _: Token![if] = input.parse()?;
        Some(input.parse()?)
    } else {
        None
    };
    let _: Option<Token![,]> = input.parse()?;
    Ok((e, pat, guard))
}

const DIVERGE_MACROS: &[&str] = &["panic", "unreachable", "todo", "unimplemented"];

/// `std::mem::{replace, take, swap}(&mut <recv>.cur_prefix, ..)`: (form, ARG).
fn opener_call(e: &Expr) -> Option<(&'static str, String)> {
    match e {
        Expr::Call(c) => opener_of(c),
        Expr::MethodCall(m) => lex_opener_of(m),
        _ => None,
    }
}

/// `<recv>.lex.<opener>(..)`: (the entry's name, ARG = its first argument or `-`).
fn lex_opener_of(m: &syn::ExprMethodCall) -> Option<(&'static str, String)> {
    let n = lex_entry(m)?;
    let form = *LEX_OPENERS.iter().find(|o| **o == n)?;
    Some((form, m.args.first().map(tx).unwrap_or_else(|| "-".into())))
}

fn opener_of(c: &syn::ExprCall) -> Option<(&'static str, String)> {
    let Expr::Path(p) = &*c.func else { return None };
    let form = match p.path.segments.last()?.ident.to_string().as_str() {
        "replace" => "replace",
        "take" => "take",
        "swap" => "swap",
        _ => return None,
    };
    if !c.args.first().is_some_and(is_mut_prefix_ref) {
        return None;
    }
    Some((
        form,
        c.args.iter().nth(1).map(tx).unwrap_or_else(|| "-".into()),
    ))
}

/// `<recv>.cur_prefix.clone()`.
fn is_prefix_clone(e: &Expr) -> bool {
    matches!(e, Expr::MethodCall(m) if m.method == "clone" && m.args.is_empty() && is_prefix_field(&m.receiver))
}

/// One HF event of a fn body, in source order.
enum HfEv<'a> {
    /// a `mem::*` opener ; `bind` the `let` it initializes ; `region` its block and index
    Open {
        form: &'static str,
        arg: String,
        bind: Option<String>,
        region: Option<(&'a [syn::Stmt], usize)>,
    },
    /// `let <bind> = <recv>.cur_prefix.clone()` (a save the fn may restore from)
    Clone {
        bind: String,
        region: Option<(&'a [syn::Stmt], usize)>,
    },
    /// `<recv>.cur_prefix = <rhs>` ; `ident` when the right side is one name
    Assign { rhs: String, ident: Option<String> },
    /// `cur_prefix: <arg>` in a struct literal
    Init { arg: String },
    /// any other write: a `&mut` not a `mem::*` opener, a compound assignment, a
    /// mutating method
    Other { form: &'static str },
    /// `return`, `?`, `break`, `continue` ; `target` the loop (or labeled block) a
    /// `break` / `continue` leaves, `None` for the fn (or the closure, `closure` > 0)
    Exit {
        kind: &'static str,
        target: Option<Vec<Step>>,
    },
    /// a method call on the Elaborator (`self` / `s` / `me` / `this`), or `dyn:<name>` a
    /// call of a parameter or a local
    Call { name: String },
    /// a `with_scope` / `elaborate_instance` call and its scope argument
    Entry { name: String, arg: String },
}

struct HfAt<'a> {
    pos: Vec<Step>,
    closure: usize,
    ev: HfEv<'a>,
}

/// The HF walk of one fn body (nested fns are their own rows).
struct HfWalk<'a> {
    path: Vec<Step>,
    /// (label, path of the construct's body, a loop rather than a labeled block)
    loops: Vec<(Option<String>, Vec<Step>, bool)>,
    closure: usize,
    names: BTreeSet<String>,
    block: Vec<(&'a [syn::Stmt], usize)>,
    evs: Vec<HfAt<'a>>,
    /// a fn of `crate::lexscope`: the field is `Scopes`' own, its writes are not sites
    lexmod: bool,
}

impl<'a> HfWalk<'a> {
    fn push(&mut self, ev: HfEv<'a>) {
        let field_write = matches!(
            ev,
            HfEv::Open { .. }
                | HfEv::Clone { .. }
                | HfEv::Assign { .. }
                | HfEv::Init { .. }
                | HfEv::Other { .. }
        );
        if self.lexmod && field_write {
            return;
        }
        self.push_lex(ev);
    }
    /// an event of a funnel entry call (`<recv>.lex.<entry>(..)`), counted in every file
    fn push_lex(&mut self, ev: HfEv<'a>) {
        self.evs.push(HfAt {
            pos: self.path.clone(),
            closure: self.closure,
            ev,
        });
    }
    fn region(&self) -> Option<(&'a [syn::Stmt], usize)> {
        self.block.last().copied()
    }
    fn body_block(&mut self, b: &'a syn::Block) {
        for (i, s) in b.stmts.iter().enumerate() {
            self.path.push(Step::S(i, b.stmts.len()));
            self.block.push((&b.stmts, i));
            self.visit_stmt(s);
            self.block.pop();
            self.path.pop();
        }
    }
    fn body_expr(&mut self, e: &'a Expr) {
        match e {
            Expr::Block(b) if b.label.is_none() => self.body_block(&b.block),
            _ => self.visit_expr(e),
        }
    }
    fn jump(&mut self, kind: &'static str, label: Option<&syn::Lifetime>) {
        let target = match label {
            Some(l) => {
                let n = l.ident.to_string();
                self.loops
                    .iter()
                    .rev()
                    .find(|(lb, _, _)| lb.as_deref() == Some(n.as_str()))
            }
            None => self.loops.iter().rev().find(|(_, _, is_loop)| *is_loop),
        }
        .map(|(_, p, _)| p.clone());
        self.push(HfEv::Exit { kind, target });
    }
    fn in_loop(&mut self, label: &Option<syn::Label>, name: &str, body: &'a syn::Block) {
        self.path.push(Step::C(name.into()));
        self.loops.push((
            label.as_ref().map(|l| l.name.ident.to_string()),
            self.path.clone(),
            true,
        ));
        self.body_block(body);
        self.loops.pop();
        self.path.pop();
    }
}

impl<'a> Visit<'a> for HfWalk<'a> {
    fn visit_item(&mut self, _: &'a syn::Item) {}
    fn visit_block(&mut self, b: &'a syn::Block) {
        self.path.push(Step::C("blk".into()));
        self.body_block(b);
        self.path.pop();
    }
    fn visit_local(&mut self, l: &'a syn::Local) {
        let region = self.region();
        if let Some(init) = &l.init {
            let mut binds = Vec::new();
            pat_names(&l.pat, &mut binds);
            if let Some((form, arg)) = opener_call(&init.expr) {
                let bind = match &l.pat {
                    Pat::Ident(i) => Some(i.ident.to_string()),
                    _ => None,
                };
                match &*init.expr {
                    Expr::Call(c) => {
                        self.push(HfEv::Open {
                            form,
                            arg,
                            bind,
                            region,
                        });
                        for a in c.args.iter().skip(1) {
                            self.visit_expr(a);
                        }
                    }
                    Expr::MethodCall(m) => {
                        for a in &m.args {
                            self.visit_expr(a);
                        }
                        self.push_lex(HfEv::Open {
                            form,
                            arg,
                            bind,
                            region,
                        });
                    }
                    _ => {}
                }
            } else {
                let pairs: Vec<(&Pat, &Expr)> = match (&l.pat, &*init.expr) {
                    (Pat::Tuple(p), Expr::Tuple(t)) if p.elems.len() == t.elems.len() => {
                        p.elems.iter().zip(t.elems.iter()).collect()
                    }
                    (p, e) => vec![(p, e)],
                };
                let mut lex_opened = false;
                for (p, e) in pairs {
                    if let (Pat::Ident(i), true) = (p, is_prefix_clone(e)) {
                        self.push(HfEv::Clone {
                            bind: i.ident.to_string(),
                            region,
                        });
                    } else if let (Pat::Ident(i), Some((form, arg))) = (p, opener_call(e)) {
                        if matches!(e, Expr::MethodCall(_)) {
                            self.push_lex(HfEv::Open {
                                form,
                                arg,
                                bind: Some(i.ident.to_string()),
                                region,
                            });
                            lex_opened = true;
                        }
                    }
                }
                if !lex_opened {
                    self.visit_expr(&init.expr);
                }
            }
            if let Some((_, els)) = &init.diverge {
                self.path.push(Step::C("letelse".into()));
                self.body_expr(els);
                self.path.pop();
            }
            self.names.extend(binds);
        }
    }
    fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
        if let Some((form, arg)) = opener_of(c) {
            let region = self.region();
            self.push(HfEv::Open {
                form,
                arg,
                bind: None,
                region,
            });
            for a in c.args.iter().skip(1) {
                self.visit_expr(a);
            }
            return;
        }
        if let Some(n) = single_path(&c.func) {
            if self.names.contains(&n) {
                self.push(HfEv::Call {
                    name: format!("dyn:{n}"),
                });
            }
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
        let meth = m.method.to_string();
        if STRING_MUT.contains(&meth.as_str()) && is_prefix_field(&m.receiver) {
            self.push(HfEv::Other { form: "method" });
        }
        self.visit_expr(&m.receiver);
        for a in &m.args {
            self.visit_expr(a);
        }
        if let Some((form, arg)) = lex_opener_of(m) {
            let region = self.region();
            self.push_lex(HfEv::Open {
                form,
                arg,
                bind: None,
                region,
            });
        } else if lex_entry(m).is_some() {
            // scope_restore(<bind>) / scope_repoint(<text>): an assignment of the field
            let x = m.args.first();
            self.push_lex(HfEv::Assign {
                rhs: x.map(tx).unwrap_or_else(|| "-".into()),
                ident: x.and_then(single_path),
            });
        }
        let at = hk_entry_arg(HK_ENTRY_ARG, meth.as_str());
        if let Some(k) = at {
            let arg = m.args.iter().nth(k).map(tx).unwrap_or_else(|| "-".into());
            self.push(HfEv::Entry {
                name: meth.clone(),
                arg,
            });
        }
        if matches!(&*m.receiver, Expr::Path(p) if p.path.segments.len() == 1 && RECV2.contains(&p.path.segments[0].ident.to_string().as_str()))
        {
            self.push(HfEv::Call { name: meth });
        }
    }
    fn visit_expr_reference(&mut self, r: &'a syn::ExprReference) {
        if r.mutability.is_some() && is_prefix_field(&r.expr) {
            self.push(HfEv::Other { form: "mutref" });
        }
        visit::visit_expr_reference(self, r);
    }
    fn visit_expr_assign(&mut self, a: &'a syn::ExprAssign) {
        if is_prefix_field(&a.left) {
            self.visit_expr(&a.right);
            self.push(HfEv::Assign {
                rhs: tx(&a.right),
                ident: single_path(&a.right),
            });
            return;
        }
        visit::visit_expr_assign(self, a);
    }
    fn visit_expr_binary(&mut self, b: &'a syn::ExprBinary) {
        let compound = matches!(
            b.op,
            syn::BinOp::AddAssign(_)
                | syn::BinOp::SubAssign(_)
                | syn::BinOp::MulAssign(_)
                | syn::BinOp::DivAssign(_)
                | syn::BinOp::RemAssign(_)
                | syn::BinOp::BitXorAssign(_)
                | syn::BinOp::BitAndAssign(_)
                | syn::BinOp::BitOrAssign(_)
                | syn::BinOp::ShlAssign(_)
                | syn::BinOp::ShrAssign(_)
        );
        if compound && is_prefix_field(&b.left) {
            self.push(HfEv::Other { form: "opassign" });
        }
        visit::visit_expr_binary(self, b);
    }
    fn visit_expr_struct(&mut self, s: &'a syn::ExprStruct) {
        for f in &s.fields {
            if matches!(&f.member, syn::Member::Named(i) if i == "cur_prefix" || i == "lex") {
                self.push(HfEv::Init { arg: tx(&f.expr) });
            }
        }
        visit::visit_expr_struct(self, s);
    }
    fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) {
        let loops = std::mem::take(&mut self.loops);
        self.closure += 1;
        self.path.push(Step::C("closure".into()));
        self.body_expr(&c.body);
        self.path.pop();
        self.closure -= 1;
        self.loops = loops;
    }
    fn visit_expr_if(&mut self, i: &'a syn::ExprIf) {
        self.visit_expr(&i.cond);
        self.path.push(Step::C("then".into()));
        self.body_block(&i.then_branch);
        self.path.pop();
        if let Some((_, e)) = &i.else_branch {
            self.path.push(Step::C("else".into()));
            self.body_expr(e);
            self.path.pop();
        }
    }
    fn visit_expr_match(&mut self, m: &'a syn::ExprMatch) {
        self.visit_expr(&m.expr);
        for (j, a) in m.arms.iter().enumerate() {
            self.path.push(Step::C(format!("arm{j}")));
            if let Some((_, g)) = &a.guard {
                self.visit_expr(g);
            }
            self.body_expr(&a.body);
            self.path.pop();
        }
    }
    fn visit_expr_for_loop(&mut self, f: &'a syn::ExprForLoop) {
        self.visit_expr(&f.expr);
        self.in_loop(&f.label, "for", &f.body);
    }
    fn visit_expr_while(&mut self, w: &'a syn::ExprWhile) {
        self.visit_expr(&w.cond);
        self.in_loop(&w.label, "while", &w.body);
    }
    fn visit_expr_loop(&mut self, l: &'a syn::ExprLoop) {
        self.in_loop(&l.label, "loop", &l.body);
    }
    fn visit_expr_block(&mut self, b: &'a syn::ExprBlock) {
        self.path.push(Step::C("blk".into()));
        let labeled = b.label.is_some();
        if let Some(l) = &b.label {
            self.loops
                .push((Some(l.name.ident.to_string()), self.path.clone(), false));
        }
        self.body_block(&b.block);
        if labeled {
            self.loops.pop();
        }
        self.path.pop();
    }
    fn visit_expr_return(&mut self, r: &'a syn::ExprReturn) {
        visit::visit_expr_return(self, r);
        self.push(HfEv::Exit {
            kind: "return",
            target: None,
        });
    }
    fn visit_expr_try(&mut self, t: &'a syn::ExprTry) {
        visit::visit_expr_try(self, t);
        self.push(HfEv::Exit {
            kind: "?",
            target: None,
        });
    }
    fn visit_expr_break(&mut self, b: &'a syn::ExprBreak) {
        visit::visit_expr_break(self, b);
        self.jump("break", b.label.as_ref());
    }
    fn visit_expr_continue(&mut self, c: &'a syn::ExprContinue) {
        self.jump("continue", c.label.as_ref());
    }
    fn visit_macro(&mut self, mac: &'a syn::Macro) {
        // the parsed arguments are owned by this call: a sub-walk, whose events keep no
        // region (an opener inside a macro is a row with no paths)
        let es = mac_exprs(mac);
        let mut w = HfWalk {
            path: self.path.clone(),
            loops: self.loops.clone(),
            closure: self.closure,
            names: self.names.clone(),
            block: Vec::new(),
            evs: Vec::new(),
            lexmod: self.lexmod,
        };
        for e in &es {
            w.visit_expr(e);
        }
        for a in w.evs {
            let ev = match a.ev {
                HfEv::Open {
                    form, arg, bind, ..
                } => HfEv::Open {
                    form,
                    arg,
                    bind,
                    region: None,
                },
                HfEv::Clone { bind, .. } => HfEv::Clone { bind, region: None },
                HfEv::Assign { rhs, ident } => HfEv::Assign { rhs, ident },
                HfEv::Init { arg } => HfEv::Init { arg },
                HfEv::Other { form } => HfEv::Other { form },
                HfEv::Exit { kind, target } => HfEv::Exit { kind, target },
                HfEv::Call { name } => HfEv::Call { name },
                HfEv::Entry { name, arg } => HfEv::Entry { name, arg },
            };
            self.evs.push(HfAt {
                pos: a.pos,
                closure: a.closure,
                ev,
            });
        }
    }
}

/// HF's path state at a point after the opener: (the prefix differs from the saved
/// value, restores so far saturated at 2).
type HfSt = (bool, u8);

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum HfJump {
    Ret,
    Try,
    Panic,
    Brk(Option<String>),
    Cont(Option<String>),
}

#[derive(Default)]
struct HfOut {
    fall: BTreeSet<HfSt>,
    jumps: BTreeSet<(HfJump, HfSt)>,
}

/// The paths from an opener to the end of its block: each `cur_prefix = <bind>` a
/// restore, each other assignment a re-point, unless its right side is another site's
/// saved binding (that site's own restore). A closure body is not entered (its exits
/// leave the closure) ; a write inside one is counted in `closure_writes`.
struct HfFlow<'s> {
    bind: &'s str,
    others: &'s BTreeSet<String>,
    closure_writes: usize,
}

impl HfFlow<'_> {
    fn stmts(&mut self, ss: &[syn::Stmt], ins: &BTreeSet<HfSt>) -> HfOut {
        let mut out = HfOut::default();
        let mut cur = ins.clone();
        for s in ss {
            if cur.is_empty() {
                break;
            }
            let o = self.stmt(s, &cur);
            out.jumps.extend(o.jumps);
            cur = o.fall;
        }
        out.fall = cur;
        out
    }
    fn stmt(&mut self, s: &syn::Stmt, ins: &BTreeSet<HfSt>) -> HfOut {
        match s {
            syn::Stmt::Local(l) => match &l.init {
                Some(init) => {
                    let mut o = self.expr(&init.expr, ins);
                    if let Some((_, els)) = &init.diverge {
                        let e = self.expr(els, &o.fall);
                        o.jumps.extend(e.jumps);
                    }
                    o
                }
                None => HfOut {
                    fall: ins.clone(),
                    ..Default::default()
                },
            },
            syn::Stmt::Item(_) => HfOut {
                fall: ins.clone(),
                ..Default::default()
            },
            syn::Stmt::Expr(e, _) => self.expr(e, ins),
            syn::Stmt::Macro(m) => self.mac(&m.mac, ins),
        }
    }
    fn seq<'e>(&mut self, es: impl Iterator<Item = &'e Expr>, ins: &BTreeSet<HfSt>) -> HfOut {
        let mut out = HfOut::default();
        let mut cur = ins.clone();
        for e in es {
            let o = self.expr(e, &cur);
            out.jumps.extend(o.jumps);
            cur = o.fall;
        }
        out.fall = cur;
        out
    }
    fn mac(&mut self, mac: &syn::Macro, ins: &BTreeSet<HfSt>) -> HfOut {
        let es = mac_exprs(mac);
        let mut o = self.seq(es.iter(), ins);
        let name = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        if DIVERGE_MACROS.contains(&name.as_str()) {
            for st in std::mem::take(&mut o.fall) {
                o.jumps.insert((HfJump::Panic, st));
            }
        }
        o
    }
    fn block(&mut self, b: &syn::Block, ins: &BTreeSet<HfSt>) -> HfOut {
        self.stmts(&b.stmts, ins)
    }
    /// a loop: `head` the states at each iteration's start, to a fixpoint
    fn lp(
        &mut self,
        label: &Option<syn::Label>,
        cond: Option<&Expr>,
        body: &syn::Block,
        entry: &BTreeSet<HfSt>,
        may_skip: bool,
    ) -> HfOut {
        let lb = label.as_ref().map(|l| l.name.ident.to_string());
        let mine = |l: &Option<String>| l.is_none() || *l == lb;
        let mut head = entry.clone();
        let mut out = HfOut::default();
        loop {
            let enter = match cond {
                Some(c) => {
                    let o = self.expr(c, &head);
                    out.jumps.extend(o.jumps);
                    out.fall.extend(o.fall.iter().copied());
                    o.fall
                }
                None => {
                    if may_skip {
                        out.fall.extend(head.iter().copied());
                    }
                    head.clone()
                }
            };
            let o = self.block(body, &enter);
            let mut next = head.clone();
            next.extend(o.fall.iter().copied());
            for (j, st) in o.jumps {
                match &j {
                    HfJump::Cont(l) if mine(l) => {
                        next.insert(st);
                    }
                    HfJump::Brk(l) if mine(l) => {
                        out.fall.insert(st);
                    }
                    _ => {
                        out.jumps.insert((j, st));
                    }
                }
            }
            if next == head {
                break;
            }
            head = next;
        }
        out
    }
    fn expr(&mut self, e: &Expr, ins: &BTreeSet<HfSt>) -> HfOut {
        let pass = |ins: &BTreeSet<HfSt>| HfOut {
            fall: ins.clone(),
            ..Default::default()
        };
        // after LS2a `<recv>.lex.scope_restore(x)` / `scope_repoint(x)` is the assignment
        // `<recv>.cur_prefix = x` with the entry's name
        let lex_set = match e {
            Expr::MethodCall(m)
                if lex_entry(m).is_some_and(|n| LEX_CLOSERS.contains(&n.as_str())) =>
            {
                m.args.first()
            }
            _ => None,
        };
        match e {
            Expr::Assign(_) | Expr::MethodCall(_)
                if lex_set.is_some()
                    || matches!(e, Expr::Assign(a) if is_prefix_field(&a.left)) =>
            {
                let right = match (e, lex_set) {
                    (_, Some(x)) => x,
                    (Expr::Assign(a), None) => &*a.right,
                    _ => unreachable!(),
                };
                let mut o = self.expr(right, ins);
                let id = single_path(right);
                if id.as_deref() == Some(self.bind) {
                    o.fall = o
                        .fall
                        .iter()
                        .map(|&(_, n)| (false, (n + 1).min(2)))
                        .collect();
                } else if !id.is_some_and(|i| self.others.contains(&i)) {
                    o.fall = o.fall.iter().map(|&(_, n)| (true, n)).collect();
                }
                o
            }
            Expr::If(i) => {
                let c = self.expr(&i.cond, ins);
                let t = self.block(&i.then_branch, &c.fall);
                let mut out = match &i.else_branch {
                    Some((_, eb)) => self.expr(eb, &c.fall),
                    None => pass(&c.fall),
                };
                out.fall.extend(t.fall);
                out.jumps.extend(t.jumps);
                out.jumps.extend(c.jumps);
                out
            }
            Expr::Let(l) => self.expr(&l.expr, ins),
            Expr::Match(m) => {
                let s = self.expr(&m.expr, ins);
                let mut out = HfOut {
                    jumps: s.jumps.clone(),
                    ..Default::default()
                };
                for a in &m.arms {
                    let g = match &a.guard {
                        Some((_, g)) => self.expr(g, &s.fall),
                        None => pass(&s.fall),
                    };
                    let b = self.expr(&a.body, &g.fall);
                    out.jumps.extend(g.jumps);
                    out.jumps.extend(b.jumps);
                    out.fall.extend(b.fall);
                }
                out
            }
            Expr::ForLoop(f) => {
                let it = self.expr(&f.expr, ins);
                let mut o = self.lp(&f.label, None, &f.body, &it.fall, true);
                o.jumps.extend(it.jumps);
                o
            }
            Expr::While(w) => self.lp(&w.label, Some(&w.cond), &w.body, ins, false),
            Expr::Loop(l) => self.lp(&l.label, None, &l.body, ins, false),
            Expr::Block(b) => {
                let mut o = self.block(&b.block, ins);
                if let Some(l) = &b.label {
                    let n = Some(l.name.ident.to_string());
                    let (mine, rest): (BTreeSet<_>, BTreeSet<_>) = o
                        .jumps
                        .into_iter()
                        .partition(|(j, _)| matches!(j, HfJump::Brk(x) if *x == n));
                    o.fall.extend(mine.into_iter().map(|(_, st)| st));
                    o.jumps = rest;
                }
                o
            }
            Expr::Unsafe(b) => self.block(&b.block, ins),
            Expr::Const(b) => self.block(&b.block, ins),
            Expr::Closure(c) => {
                let mut w = HfWalk {
                    path: Vec::new(),
                    loops: Vec::new(),
                    closure: 0,
                    names: BTreeSet::new(),
                    block: Vec::new(),
                    evs: Vec::new(),
                    lexmod: false,
                };
                w.visit_expr(&c.body);
                self.closure_writes += w
                    .evs
                    .iter()
                    .filter(|a| {
                        matches!(
                            a.ev,
                            HfEv::Open { .. }
                                | HfEv::Assign { .. }
                                | HfEv::Other { .. }
                                | HfEv::Init { .. }
                        )
                    })
                    .count();
                pass(ins)
            }
            Expr::Return(r) => {
                let o = match &r.expr {
                    Some(x) => self.expr(x, ins),
                    None => pass(ins),
                };
                let mut out = HfOut {
                    jumps: o.jumps,
                    ..Default::default()
                };
                out.jumps
                    .extend(o.fall.into_iter().map(|st| (HfJump::Ret, st)));
                out
            }
            Expr::Try(t) => {
                let mut o = self.expr(&t.expr, ins);
                o.jumps.extend(o.fall.iter().map(|&st| (HfJump::Try, st)));
                o
            }
            Expr::Break(b) => {
                let o = match &b.expr {
                    Some(x) => self.expr(x, ins),
                    None => pass(ins),
                };
                let l = b.label.as_ref().map(|l| l.ident.to_string());
                let mut out = HfOut {
                    jumps: o.jumps,
                    ..Default::default()
                };
                out.jumps
                    .extend(o.fall.into_iter().map(|st| (HfJump::Brk(l.clone()), st)));
                out
            }
            Expr::Continue(c) => {
                let l = c.label.as_ref().map(|l| l.ident.to_string());
                HfOut {
                    jumps: ins
                        .iter()
                        .map(|&st| (HfJump::Cont(l.clone()), st))
                        .collect(),
                    ..Default::default()
                }
            }
            Expr::Macro(m) => self.mac(&m.mac, ins),
            Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) => {
                let l = self.expr(&b.left, ins);
                let r = self.expr(&b.right, &l.fall);
                let mut out = HfOut {
                    fall: l.fall,
                    jumps: l.jumps,
                };
                out.fall.extend(r.fall);
                out.jumps.extend(r.jumps);
                out
            }
            Expr::Binary(b) => self.seq([&*b.left, &*b.right].into_iter(), ins),
            Expr::MethodCall(m) => {
                self.seq(std::iter::once(&*m.receiver).chain(m.args.iter()), ins)
            }
            Expr::Call(c) => self.seq(std::iter::once(&*c.func).chain(c.args.iter()), ins),
            Expr::Assign(a) => self.seq([&*a.left, &*a.right].into_iter(), ins),
            Expr::Unary(u) => self.expr(&u.expr, ins),
            Expr::Field(f) => self.expr(&f.base, ins),
            Expr::Index(i) => self.seq([&*i.expr, &*i.index].into_iter(), ins),
            Expr::Reference(r) => self.expr(&r.expr, ins),
            Expr::Paren(p) => self.expr(&p.expr, ins),
            Expr::Group(g) => self.expr(&g.expr, ins),
            Expr::Cast(c) => self.expr(&c.expr, ins),
            Expr::Await(a) => self.expr(&a.base, ins),
            Expr::Tuple(t) => self.seq(t.elems.iter(), ins),
            Expr::Array(a) => self.seq(a.elems.iter(), ins),
            Expr::Repeat(r) => self.expr(&r.expr, ins),
            Expr::Struct(s) => self.seq(
                s.fields.iter().map(|f| &f.expr).chain(s.rest.as_deref()),
                ins,
            ),
            Expr::Range(r) => self.seq(r.start.as_deref().into_iter().chain(r.end.as_deref()), ins),
            _ => pass(ins),
        }
    }
}

fn st_text(st: &HfSt) -> String {
    let n = match st.1 {
        2 => "2+".to_string(),
        n => n.to_string(),
    };
    format!("r{n}{}", if st.0 { "!" } else { "" })
}

/// One fn body for HF, keyed as the census keys it.
struct HfFn<'a> {
    file: String,
    qual: String,
    simple: String,
    line: usize,
    params: BTreeSet<String>,
    body: Option<&'a syn::Block>,
}

struct Pass3<'a, 'b> {
    file: String,
    stack: Vec<usize>,
    out: &'b mut Vec<HfFn<'a>>,
}

impl<'a> Pass3<'a, '_> {
    fn push(
        &mut self,
        attrs: &[syn::Attribute],
        sig: &syn::Signature,
        body: Option<&'a syn::Block>,
    ) -> bool {
        if has_cfg_test(attrs) {
            return false;
        }
        let simple = sig.ident.to_string();
        let qual = match self.stack.last() {
            Some(&o) => format!("{}::{}", self.out[o].qual, simple),
            None => simple.clone(),
        };
        let mut ps = Vec::new();
        for a in &sig.inputs {
            if let syn::FnArg::Typed(t) = a {
                pat_names(&t.pat, &mut ps);
            }
        }
        self.out.push(HfFn {
            file: self.file.clone(),
            qual,
            simple,
            line: 0,
            params: ps.into_iter().collect(),
            body,
        });
        self.stack.push(self.out.len() - 1);
        true
    }
}

impl<'a> Visit<'a> for Pass3<'a, '_> {
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        if self.push(&f.attrs, &f.sig, Some(&f.block)) {
            visit::visit_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if self.push(&f.attrs, &f.sig, Some(&f.block)) {
            visit::visit_impl_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
        if self.push(&f.attrs, &f.sig, f.default.as_ref()) {
            visit::visit_trait_item_fn(self, f);
            self.stack.pop();
        }
    }
    fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
        if !has_cfg_test(&i.attrs) {
            visit::visit_item_impl(self, i);
        }
    }
    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
        if !has_cfg_test(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }
}

fn hf_fns(srcs: &[Src]) -> Vec<HfFn<'_>> {
    let mut fns = Vec::new();
    for s in srcs {
        let mut recs = Vec::new();
        Pass3 {
            file: s.rel.clone(),
            stack: Vec::new(),
            out: &mut recs,
        }
        .visit_file(&s.file);
        let blanked = blank(&s.text);
        let mut cursor = 0usize;
        for r in &mut recs {
            if let Some(p) = find_fn(&blanked, cursor, &r.simple) {
                r.line = s.text.as_bytes()[..p]
                    .iter()
                    .filter(|&&c| c == b'\n')
                    .count()
                    + 1;
                cursor = p + 2;
            }
        }
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for r in &mut recs {
            let n = seen.entry(r.qual.clone()).or_default();
            *n += 1;
            if *n > 1 {
                r.qual = format!("{}#{}", r.qual, n);
            }
        }
        fns.extend(recs);
    }
    fns
}

/// HF's rows: per site (key = file, fn, site ordinal) the computed columns, and per
/// (file, fn, callee, ARG) the count of `with_scope` / `elaborate_instance` calls.
struct HfCensus {
    sites: Vec<(String, String, usize)>,
    calls: BTreeMap<String, (usize, usize)>,
}

fn hf_census() -> HfCensus {
    let srcs = load_src();
    let fns = hf_fns(&srcs);
    let mut walks = Vec::new();
    for f in &fns {
        let Some(body) = f.body else { continue };
        let mut w = HfWalk {
            path: Vec::new(),
            loops: Vec::new(),
            closure: 0,
            names: f.params.clone(),
            block: Vec::new(),
            evs: Vec::new(),
            lexmod: in_lexscope(&f.file),
        };
        w.body_block(body);
        walks.push((f, w.evs));
    }
    // the fns that write cur_prefix (a call of one inside a region is a NEST)
    let writers: BTreeSet<&str> = walks
        .iter()
        .filter(|(_, evs)| {
            evs.iter().any(|a| {
                matches!(
                    a.ev,
                    HfEv::Open { .. }
                        | HfEv::Assign { .. }
                        | HfEv::Init { .. }
                        | HfEv::Other { .. }
                )
            })
        })
        .map(|(f, _)| f.simple.as_str())
        .collect();
    let mut sites = Vec::new();
    let mut calls: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (f, evs) in &walks {
        for a in evs {
            if let HfEv::Entry { name, arg } = &a.ev {
                let x = calls
                    .entry(format!("{}\t{}\t{name}\t{arg}", f.file, f.qual))
                    .or_insert((0, f.line));
                x.0 += 1;
            }
        }
        sites.extend(hf_sites(f, evs, &writers));
    }
    HfCensus { sites, calls }
}

/// The sites of one fn: a `mem::*` opener, a clone-save some assignment restores, a
/// struct-literal init, and one site for the writes no region covers.
fn hf_sites(
    f: &HfFn<'_>,
    evs: &[HfAt<'_>],
    writers: &BTreeSet<&str>,
) -> Vec<(String, String, usize)> {
    struct Site<'a> {
        ev: usize,
        form: &'static str,
        arg: String,
        bind: Option<String>,
        region: Option<(&'a [syn::Stmt], usize)>,
        bpath: Vec<Step>,
        at: usize,
    }
    let restored: BTreeSet<&str> = evs
        .iter()
        .filter_map(|a| match &a.ev {
            HfEv::Assign { ident: Some(i), .. } => Some(i.as_str()),
            _ => None,
        })
        .collect();
    let mut sites: Vec<Site<'_>> = Vec::new();
    for (k, a) in evs.iter().enumerate() {
        let (form, arg, bind, region) = match &a.ev {
            HfEv::Open {
                form,
                arg,
                bind,
                region,
            } => (*form, arg.clone(), bind.clone(), *region),
            HfEv::Clone { bind, region } if restored.contains(bind.as_str()) => {
                ("clone", "-".to_string(), Some(bind.clone()), *region)
            }
            HfEv::Init { arg } => ("init", arg.clone(), None, None),
            _ => continue,
        };
        let (bpath, at) = match a.pos.split_last() {
            Some((Step::S(i, _), rest)) if region.is_some() => (rest.to_vec(), *i),
            _ => (a.pos.clone(), 0),
        };
        sites.push(Site {
            ev: k,
            form,
            arg,
            bind,
            region,
            bpath,
            at,
        });
    }
    // is the event at `pos` inside the site's region (its block, after the opener)?
    let inside = |s: &Site<'_>, pos: &[Step]| -> bool {
        s.region.is_some()
            && pos.len() > s.bpath.len()
            && pos.starts_with(&s.bpath)
            && matches!(pos[s.bpath.len()], Step::S(j, _) if j > s.at)
    };
    let binds: BTreeSet<String> = sites.iter().filter_map(|s| s.bind.clone()).collect();
    let mut owner: Vec<Option<usize>> = vec![None; evs.len()];
    let mut stray = Vec::new();
    for (k, a) in evs.iter().enumerate() {
        let HfEv::Assign { ident, .. } = &a.ev else {
            if matches!(a.ev, HfEv::Other { .. }) {
                stray.push(k);
            }
            continue;
        };
        // the innermost region holding it: a restore names its binding ; a re-point
        // belongs to the innermost region
        let own = sites
            .iter()
            .enumerate()
            .filter(|(_, s)| s.ev < k && inside(s, &a.pos))
            .filter(|(_, s)| match ident {
                Some(i) if binds.contains(i) => s.bind.as_ref() == Some(i),
                _ => true,
            })
            .map(|(n, _)| n)
            .next_back();
        match own {
            Some(n) => owner[k] = Some(n),
            None => stray.push(k),
        }
    }
    let mut rows = Vec::new();
    for (n, s) in sites.iter().enumerate() {
        let mine: Vec<usize> = (0..evs.len()).filter(|&k| owner[k] == Some(n)).collect();
        let is_restore = |k: usize| matches!(&evs[k].ev, HfEv::Assign { ident: Some(i), .. } if s.bind.as_ref() == Some(i));
        let restores: Vec<usize> = mine.iter().copied().filter(|&k| is_restore(k)).collect();
        let repoints: Vec<usize> = mine.iter().copied().filter(|&k| !is_restore(k)).collect();
        let last = restores.last().copied().unwrap_or(s.ev);
        let rel = |k: usize| rel_text(&s.bpath, &evs[k].pos);
        let list = |v: Vec<String>| {
            if v.is_empty() {
                "-".to_string()
            } else {
                v.join(",")
            }
        };
        let restores_t = list(restores.iter().map(|&k| rel(k)).collect());
        let repoints_t = list(
            repoints
                .iter()
                .map(|&k| match &evs[k].ev {
                    HfEv::Assign { rhs, .. } => format!("{rhs}@{}", rel(k)),
                    _ => unreachable!(),
                })
                .collect(),
        );
        let same = if restores.is_empty() {
            "-"
        } else if restores
            .iter()
            .all(|&k| evs[k].pos.len() == s.bpath.len() + 1)
        {
            "yes"
        } else {
            "no"
        };
        // exits and calls between the opener and the last restore, inside the region
        let mut outs = Vec::new();
        let mut locals: BTreeMap<String, usize> = BTreeMap::new();
        let mut nest: BTreeMap<String, usize> = BTreeMap::new();
        for (k, a) in evs.iter().enumerate().take(last).skip(s.ev + 1) {
            if !inside(s, &a.pos) {
                continue;
            }
            match &a.ev {
                HfEv::Exit { kind, target } => {
                    let local = if a.closure > 0 {
                        Some("closure")
                    } else {
                        match target {
                            Some(t) if inside(s, t) => Some("local"),
                            _ => None,
                        }
                    };
                    match local {
                        Some(w) => *locals.entry(format!("{kind}({w})")).or_default() += 1,
                        None => outs.push(format!("{kind}@{}", rel(k))),
                    }
                }
                HfEv::Call { name }
                    if name.starts_with("dyn:") || writers.contains(name.as_str()) =>
                {
                    *nest.entry(name.clone()).or_default() += 1;
                }
                _ => {}
            }
        }
        let mut exits = outs;
        exits.extend(locals.iter().map(|(k, n)| format!("{k}x{n}")));
        let exits_t = list(exits);
        let nest_t = list(
            nest.iter()
                .map(|(k, n)| {
                    if *n == 1 {
                        k.clone()
                    } else {
                        format!("{k}x{n}")
                    }
                })
                .collect(),
        );
        let (paths_t, region_t, opener_t) = match (&s.region, &s.bind) {
            (Some((ss, i)), Some(b)) => {
                let others: BTreeSet<String> = binds.iter().filter(|x| *x != b).cloned().collect();
                let mut fl = HfFlow {
                    bind: b,
                    others: &others,
                    closure_writes: 0,
                };
                let start: HfSt = (s.form != "clone", 0);
                let o = fl.stmts(&ss[i + 1..], &BTreeSet::from([start]));
                let mut by: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
                for st in &o.fall {
                    by.entry("end").or_default().insert(st_text(st));
                }
                for (j, st) in &o.jumps {
                    let w = match j {
                        HfJump::Ret => "return",
                        HfJump::Try => "?",
                        HfJump::Panic => "panic",
                        HfJump::Brk(_) => "break",
                        HfJump::Cont(_) => "continue",
                    };
                    by.entry(w).or_default().insert(st_text(st));
                }
                let mut p = by
                    .iter()
                    .map(|(w, v)| {
                        format!("{w}={}", v.iter().cloned().collect::<Vec<_>>().join("|"))
                    })
                    .collect::<Vec<_>>()
                    .join(";");
                if fl.closure_writes > 0 {
                    let _ = write!(p, ";closure-writes={}", fl.closure_writes);
                }
                (p, path_text(&s.bpath), format!("s{}", s.at))
            }
            (Some(_), None) => (
                "no-binding".into(),
                path_text(&s.bpath),
                format!("s{}", s.at),
            ),
            _ => ("-".into(), "-".into(), "-".into()),
        };
        rows.push((
            format!("{}\t{}\t{}", f.file, f.qual, n + 1),
            [
                s.form.to_string(),
                s.bind.clone().unwrap_or_else(|| "-".into()),
                s.arg.clone(),
                region_t,
                opener_t,
                restores_t,
                repoints_t,
                same.to_string(),
                exits_t,
                paths_t,
                nest_t,
            ]
            .join("\t"),
            f.line,
        ));
    }
    if !stray.is_empty() {
        let forms = stray
            .iter()
            .map(|&k| match &evs[k].ev {
                HfEv::Assign { rhs, .. } => format!("{rhs}@{}", path_text(&evs[k].pos)),
                HfEv::Other { form } => format!("{form}@{}", path_text(&evs[k].pos)),
                _ => unreachable!(),
            })
            .collect::<Vec<_>>()
            .join(",");
        rows.push((
            format!("{}\t{}\tstray", f.file, f.qual),
            ["stray", "-", "-", "-", "-", "-", &forms, "-", "-", "-", "-"].join("\t"),
            f.line,
        ));
    }
    rows
}

#[test]
fn hf_the_write_sites_shapes_are_pinned() {
    let c = hf_census();
    let got: BTreeMap<String, String> = c
        .sites
        .iter()
        .map(|(k, v, _)| (k.clone(), v.clone()))
        .collect();
    let dumped: Vec<String> = c
        .sites
        .iter()
        .map(|(k, v, l)| format!("{k}\t{l}\t{v}"))
        .collect();
    dump(
        "HF",
        "file\tfn\tsite\tline\tform\tbind\targ\tblock\topener\trestores\trepoints\tsame\texits\tpaths\tnest",
        &dumped,
    );
    let calls_got: BTreeMap<String, String> = c
        .calls
        .iter()
        .map(|(k, (n, _))| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = c
        .calls
        .iter()
        .map(|(k, (n, l))| format!("{k}\t{l}\t{n}"))
        .collect();
    dump("HF_CALLS", "file\tfn\tcallee\targ\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for row in table(&tables::get("HF")) {
        assert_eq!(
            row.len(),
            16,
            "HF table row has {} columns, not 16: {row:?}",
            row.len()
        );
        let k = row[..3].join("\t");
        let v = row[3..14].join("\t");
        let (form, same, exits, paths, nest, plan8, hand) = (
            &row[3], &row[10], &row[11], &row[12], &row[13], &row[14], &row[15],
        );
        let ctor = form == "init";
        let exit_class = if ctor {
            "-"
        } else if exits == "-" {
            "none"
        } else if exits.contains('@') {
            "out"
        } else {
            "local"
        };
        let once = if ctor {
            "-"
        } else if paths
            .split(';')
            .all(|p| p.split_once('=').is_some_and(|(_, s)| s == "r1"))
        {
            "yes"
        } else {
            "no"
        };
        // a row the syntax leaves open needs its hand reading
        let open = form == "clone"
            || nest.contains("dyn:")
            || exit_class == "out"
            || once == "no"
            || form == "stray";
        if open && hand == "-" {
            msgs.push(format!(
                "HF HAND {}: the row has a clone save, a dyn call, an exit out of the region or a path that does not \
                 restore once, and no HAND reading — read the site and write what the syntax does not decide",
                k.replace('\t', " · ")
            ));
        }
        for (col, val) in [
            ("same-block", same.as_str()),
            ("exit-between", exit_class),
            ("every-path-once", once),
            ("plan8", plan8.as_str()),
        ] {
            *by.entry(format!("{col}:{val}")).or_default() += 1;
        }
        want.insert(k, v);
    }
    msgs.extend(diff_rows(
        "HF",
        &got,
        &want,
        "a new write site of `cur_prefix` (or a site whose opener moved fn / ordinal): name the unit that adds it (LS2's \
         funnel takes every write), read what it sets the prefix to and whether every path restores it once, give it \
         its PLAN8 class and HAND reading, add the row (and H3's / HK's)",
        "a write site of `cur_prefix` is gone: name the unit, remove the row",
    ));
    let mut cwant = BTreeMap::new();
    for row in table(&tables::get("HF_CALLS")) {
        assert_eq!(
            row.len(),
            5,
            "HF_CALLS table row has {} columns, not 5: {row:?}",
            row.len()
        );
        *by.entry(format!("calls:{}", row[2])).or_default() +=
            row[4].parse::<usize>().expect("count");
        cwant.insert(row[..4].join("\t"), row[4].clone());
    }
    msgs.extend(diff_rows(
        "HF_CALLS",
        &calls_got,
        &cwant,
        "a new `with_scope` / `elaborate_instance` call, or a call's scope argument changed: name the unit, read the \
         argument's text (the scope it enters), add the row (and HK's)",
        "a `with_scope` / `elaborate_instance` call is gone or its argument changed: name the unit, remove the row",
    ));
    let counts = format!("sites {} {}", got.len(), dbg_counts(&by));
    if counts != tables::get("HF_COUNTS") {
        msgs.push(format!(
            "HF COUNTS table [{}] now [{counts}]",
            tables::get("HF_COUNTS")
        ));
    }
    finish("HF", &msgs);
}

// =====================================================================================
// The pinned tables
// =====================================================================================

// =====================================================================================
// HOUT where the display text and the child prefix go (LS1 part 4: DELTA9 J4, DELTA10 L5)
// =====================================================================================

/// The fns whose result is display / child-prefix text (DELTA9 J4 + DELTA10 L5's
/// `enter_frame_scope_root`).
///
/// LS2-d (DELTA10 L2, DELTA11 N-1 N-2): the six display fns and `enter_frame_scope_root` are
/// private to `lexscope` ; the outside calls the typed shims (`disp_here`, `disp_inst_top`,
/// `disp_chain_abs`, `ctx_here`, `disp_frame_path_of`, `disp_enter_frame_root`), the two
/// fragment entries, the one text -> Shown entry `shown_from_spelling` and the door's one
/// text exit `scope_out` (a call or the fn as a value handed to `map`) ; a `.plain()` call (no
/// argument) is the exit's trait method, counted beside them (0 outside the module: HC).
/// `display_of_key_text` (LEAVE L4 until §5.2 Q-DECLKEY DK3-a) is private since: its one
/// caller, `net_name_table`, moved into lexscope/disp.rs, where that call is HOUT's row.
/// Since DK3-a the outside also calls two `Shown` entries of lexscope/disp.rs that are NOT
/// HOUT's callees: `net_name_table` (api.rs, `Vec<Shown>`) and `net_key_shown` (cont_var.rs,
/// lvalue.rs, netdecl.rs, `Option<Shown>`) ; their text leaves only through `scope_out`, whose
/// four fn-value rows (ARG `el.net_name_table().into_iter().map`, `self.net_key_shown(..).map`)
/// are HOUT's — a call of either not handed on to `scope_out` is no row (NP19-6, HBR's head).
const HOUT_CALLEES: &[&str] = &[
    "display_prefix",
    "display_of",
    "scope_chain_abs",
    "frame_path",
    "frame_path_of",
    "cur_context",
    "child_prefix",
    "enter_frame_scope_root",
    "disp_here",
    "disp_inst_top",
    "disp_inst_top_text",
    "disp_chain_abs",
    "ctx_here",
    "disp_frame_path_of",
    "display_of_key_text",
    "stmt_loc_instance",
    "shown_from_spelling",
    "scope_out",
    // LS3b-2 (DELTA9 J4 (2)): the current scope as display / output text, and its message form.
    "cur_shown",
    "cur_shown_quoted_or",
];
/// LS2-d: the entries whose return is a SAVE of a display field (`SavedChain` / `SavedRoot`
/// / `SavedMethod`), with the field, and the restore entries, with theirs.
const HOUT_SAVE_ENTRIES: &[(&str, &str)] = &[
    ("disp_chain_take", "disp_chain"),
    ("disp_chain_swap_single", "disp_chain"),
    // §5.2 Q-RTNSCOPE RS-11 (DELTA21F F2.2): the routine key's save entry of disp_chain
    ("disp_chain_swap_rtn", "disp_chain"),
    ("disp_root_swap_empty", "disp_root"),
    ("disp_enter_frame_root", "disp_root"),
    ("disp_root_swap_decl_inst", "disp_root"),
    ("disp_class_method_swap", "disp_method"),
];
const HOUT_RESTORE_ENTRIES: &[(&str, &str)] = &[
    ("disp_restore_chain", "disp_chain"),
    ("disp_restore_root", "disp_root"),
    ("disp_restore_method", "disp_method"),
];
/// The struct literals whose scope field is pinned, with that field.
const HOUT_LITS: &[(&str, &str)] = &[
    ("ProcIdent", "scope"),
    // LS3b-2: the elaborating row of `ProcIdent` (its scope a `Shown`).
    ("ProcIdentRow", "scope"),
    ("InstanceInfo", "path"),
    ("CovgInstMeta", "inst"),
];
/// A method that hands its receiver's value on unchanged: the sink is read through it.
const HOUT_THROUGH: &[&str] = &[
    "clone",
    "to_string",
    "to_owned",
    "into",
    "unwrap_or_default",
];
/// The `reported` set's type (edge_gate.rs, N-a).
const HOUT_SET: &str = "BTreeSet<(u32, u32, String)>";

/// Where a value goes: the first consumer above it (`&`, `( )`, `?`, a cast and the
/// HOUT_THROUGH methods are see-through).
#[derive(Clone)]
enum Sk {
    Local(String),
    Field(String),
    Arg(String),
    Recv(String),
    Assign(String),
    Ret,
    Mac(String, Box<Sk>),
    Bin(String),
    Stmt,
    Cond,
    Closure(Box<Sk>),
    Other(&'static str),
}

fn sk_text(s: &Sk, uses: &BTreeMap<String, usize>) -> String {
    match s {
        Sk::Local(n) => format!("LOCAL:{n}#{}", uses.get(n).copied().unwrap_or(0)),
        Sk::Field(f) => format!("FIELD:{f}"),
        Sk::Arg(c) => format!("ARG:{c}"),
        Sk::Recv(m) => format!("RECV:.{m}"),
        Sk::Assign(l) => format!("ASSIGN:{l}"),
        Sk::Ret => "RET".into(),
        Sk::Mac(m, outer) => format!("MAC:{m}>{}", sk_text(outer, uses)),
        Sk::Bin(op) => format!("BIN:{op}"),
        Sk::Stmt => "STMT".into(),
        Sk::Cond => "COND".into(),
        Sk::Closure(outer) => format!("CLOSURE>{}", sk_text(outer, uses)),
        Sk::Other(k) => format!("OTHER:{k}"),
    }
}

/// The direct child expressions of an expression (statements of its blocks included).
struct Kids<'a>(Vec<&'a Expr>);
impl<'a> Visit<'a> for Kids<'a> {
    fn visit_expr(&mut self, e: &'a Expr) {
        self.0.push(e);
    }
    fn visit_item(&mut self, _: &'a syn::Item) {}
}

/// An argument list's token text, `-` when empty.
fn hout_args<'a>(args: impl Iterator<Item = &'a Expr>) -> String {
    let v: Vec<String> = args.map(tx).collect();
    if v.is_empty() {
        "-".into()
    } else {
        v.join(", ")
    }
}

/// One fn's HOUT walk: its key, raw rows, display-field assigns, identifier counts.
type HoutFn = (
    String,
    Vec<HoutRaw>,
    Vec<(String, String)>,
    BTreeMap<String, usize>,
);

/// One HOUT row before its sink is rendered: (what, arg, sink).
type HoutRaw = (String, String, Sk);

struct HoutW {
    rows: Vec<HoutRaw>,
    /// the callees HBR / HC ARGS watch (empty for HOUT)
    watch: Vec<String>,
    /// each watched call: (callee, its argument tokens, its sink)
    watched: Vec<(String, Vec<String>, Sk)>,
    /// `<recv>.<display field> = <ident>`: (field, ident)
    assigns: Vec<(String, String)>,
    /// `let <ident> = <init>` (the init's token text)
    lets: BTreeMap<String, String>,
    m_path_idx: Option<usize>,
}

fn display_field_of(e: &Expr) -> Option<String> {
    // `<recv>.F`, or (LS2-d, the fields inside `lexscope::Scopes`) `<recv>.lex.F`
    let lex_base = |b: &Expr| {
        matches!(b, Expr::Field(l) if is_recv(&l.base)
            && matches!(&l.member, syn::Member::Named(n) if n == "lex"))
    };
    match e {
        Expr::Field(f) if is_recv(&f.base) || lex_base(&f.base) => match &f.member {
            syn::Member::Named(n) if DISPLAY_FIELDS.contains(&n.to_string().as_str()) => {
                Some(n.to_string())
            }
            _ => None,
        },
        Expr::Paren(p) => display_field_of(&p.expr),
        _ => None,
    }
}

fn mut_display_field(e: &Expr) -> Option<String> {
    match e {
        Expr::Reference(r) if r.mutability.is_some() => display_field_of(&r.expr),
        _ => None,
    }
}

impl HoutW {
    fn block(&mut self, b: &syn::Block, ctx: &Sk) {
        let n = b.stmts.len();
        for (i, st) in b.stmts.iter().enumerate() {
            match st {
                syn::Stmt::Local(l) => self.local(l),
                syn::Stmt::Expr(e, semi) => {
                    let c = if semi.is_none() && i + 1 == n {
                        ctx.clone()
                    } else {
                        Sk::Stmt
                    };
                    self.expr(e, &c);
                }
                syn::Stmt::Macro(m) => {
                    let name = m
                        .mac
                        .path
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default();
                    for a in mac_exprs(&m.mac) {
                        self.expr(&a, &Sk::Mac(name.clone(), Box::new(Sk::Stmt)));
                    }
                }
                syn::Stmt::Item(_) => {}
            }
        }
    }

    fn local(&mut self, l: &syn::Local) {
        let Some(init) = &l.init else { return };
        let pat = match &l.pat {
            Pat::Type(t) => &*t.pat,
            p => p,
        };
        match (pat, &*init.expr) {
            (Pat::Ident(i), e) => {
                self.lets.insert(i.ident.to_string(), tx(e));
                self.expr(e, &Sk::Local(i.ident.to_string()));
            }
            (Pat::Tuple(pt), Expr::Tuple(et)) if pt.elems.len() == et.elems.len() => {
                for (p, e) in pt.elems.iter().zip(et.elems.iter()) {
                    match p {
                        Pat::Ident(i) => {
                            self.lets.insert(i.ident.to_string(), tx(e));
                            self.expr(e, &Sk::Local(i.ident.to_string()));
                        }
                        _ => self.expr(e, &Sk::Other("let-pattern")),
                    }
                }
            }
            (_, e) => self.expr(e, &Sk::Other("let-pattern")),
        }
        if let Some((_, d)) = &init.diverge {
            self.expr(d, &Sk::Other("let-else"));
        }
    }

    fn expr(&mut self, e: &Expr, ctx: &Sk) {
        match e {
            Expr::MethodCall(m) => {
                let name = m.method.to_string();
                let args = hout_args(m.args.iter());
                if self.watch.contains(&name) {
                    self.watched
                        .push((name.clone(), m.args.iter().map(tx).collect(), ctx.clone()));
                }
                if HOUT_CALLEES.contains(&name.as_str()) {
                    self.rows.push((name.clone(), args.clone(), ctx.clone()));
                }
                if name == "plain" && m.args.is_empty() {
                    self.rows.push(("plain".into(), "-".into(), ctx.clone()));
                }
                if let Some((_, f)) = HOUT_SAVE_ENTRIES.iter().find(|(n, _)| *n == name) {
                    self.rows
                        .push((format!("SAVE:{f}"), format!(".{name}({args})"), ctx.clone()));
                }
                if let Some((_, f)) = HOUT_RESTORE_ENTRIES.iter().find(|(n, _)| *n == name) {
                    if let [Expr::Path(p)] = m.args.iter().collect::<Vec<_>>().as_slice() {
                        if let Some(i) = p.path.get_ident() {
                            self.assigns.push((f.to_string(), i.to_string()));
                        }
                    }
                }
                if let Some(f) = display_field_of(&m.receiver) {
                    if name == "replace" || name == "take" {
                        self.rows.push((
                            format!("SAVE:{f}"),
                            format!(".{name}({args})"),
                            ctx.clone(),
                        ));
                    }
                }
                if name == "push_func" {
                    let arg = self
                        .m_path_idx
                        .and_then(|i| m.args.iter().nth(i))
                        .map(|a| {
                            let t = tx(a);
                            match self.lets.get(&t) {
                                Some(init) => format!("{t} <- {init}"),
                                None => t,
                            }
                        })
                        .unwrap_or_else(|| "?".into());
                    self.rows
                        .push(("push_func.m_path".into(), arg, ctx.clone()));
                }
                let rc = if HOUT_THROUGH.contains(&name.as_str()) {
                    ctx.clone()
                } else {
                    Sk::Recv(name.clone())
                };
                self.expr(&m.receiver, &rc);
                let ac = Sk::Arg(format!("{}.{name}", tx(&m.receiver)));
                for a in &m.args {
                    self.expr(a, &ac);
                }
            }
            Expr::Call(c) => {
                let callee = tx(&c.func);
                let last = callee.rsplit("::").next().unwrap_or("").to_string();
                let args = hout_args(c.args.iter());
                if self.watch.contains(&last) {
                    self.watched
                        .push((last.clone(), c.args.iter().map(tx).collect(), ctx.clone()));
                }
                if HOUT_CALLEES.contains(&last.as_str()) {
                    self.rows.push((last.clone(), args.clone(), ctx.clone()));
                }
                if (last == "take" || last == "replace") && callee.contains("mem") {
                    if let Some(f) = c.args.first().and_then(mut_display_field) {
                        self.rows.push((
                            format!("SAVE:{f}"),
                            format!("mem::{last}({args})"),
                            ctx.clone(),
                        ));
                    }
                }
                self.expr(&c.func, &Sk::Other("callee"));
                // a wrapper constructor hands its argument on: the sink is read through it
                let through = matches!(callee.as_str(), "Some" | "Ok" | "Err" | "Box::new");
                for a in &c.args {
                    if through {
                        self.expr(a, ctx);
                    } else {
                        self.expr(a, &Sk::Arg(callee.clone()));
                    }
                }
            }
            Expr::Struct(s) => {
                let name = s
                    .path
                    .segments
                    .last()
                    .map(|x| x.ident.to_string())
                    .unwrap_or_default();
                if let Some((_, field)) = HOUT_LITS.iter().find(|(n, _)| *n == name) {
                    let init = s
                        .fields
                        .iter()
                        .find(|fv| matches!(&fv.member, syn::Member::Named(i) if i == field))
                        .map(|fv| format!("{field}={}", tx(&fv.expr)))
                        .unwrap_or_else(|| format!("{field}=?"));
                    self.rows.push((format!("LIT:{name}"), init, ctx.clone()));
                }
                for fv in &s.fields {
                    let m = match &fv.member {
                        syn::Member::Named(i) => i.to_string(),
                        syn::Member::Unnamed(i) => i.index.to_string(),
                    };
                    self.expr(&fv.expr, &Sk::Field(format!("{name}.{m}")));
                }
                if let Some(r) = &s.rest {
                    self.expr(r, &Sk::Other("struct-base"));
                }
            }
            Expr::Macro(m) => {
                let name = m
                    .mac
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                for a in mac_exprs(&m.mac) {
                    self.expr(&a, &Sk::Mac(name.clone(), Box::new(ctx.clone())));
                }
            }
            Expr::Assign(a) => {
                if let (Some(f), Expr::Path(p)) = (display_field_of(&a.left), &*a.right) {
                    if p.path.segments.len() == 1 {
                        self.assigns.push((f, tx(&a.right)));
                    }
                }
                self.expr(&a.left, &Sk::Other("lhs"));
                self.expr(&a.right, &Sk::Assign(tx(&a.left)));
            }
            Expr::Reference(r) => self.expr(&r.expr, ctx),
            Expr::Paren(p) => self.expr(&p.expr, ctx),
            Expr::Group(g) => self.expr(&g.expr, ctx),
            Expr::Try(t) => self.expr(&t.expr, ctx),
            Expr::Cast(c) => self.expr(&c.expr, ctx),
            Expr::Binary(b) => {
                let op = match b.op {
                    syn::BinOp::Eq(_) => "==",
                    syn::BinOp::Ne(_) => "!=",
                    syn::BinOp::Add(_) | syn::BinOp::AddAssign(_) => "+",
                    syn::BinOp::And(_) => "&&",
                    syn::BinOp::Or(_) => "||",
                    _ => "op",
                };
                self.expr(&b.left, &Sk::Bin(op.into()));
                self.expr(&b.right, &Sk::Bin(op.into()));
            }
            Expr::Block(b) => self.block(&b.block, ctx),
            Expr::Unsafe(b) => self.block(&b.block, ctx),
            Expr::If(i) => {
                self.expr(&i.cond, &Sk::Cond);
                self.block(&i.then_branch, ctx);
                if let Some((_, el)) = &i.else_branch {
                    self.expr(el, ctx);
                }
            }
            Expr::Match(m) => {
                self.expr(&m.expr, &Sk::Cond);
                for arm in &m.arms {
                    if let Some((_, g)) = &arm.guard {
                        self.expr(g, &Sk::Cond);
                    }
                    self.expr(&arm.body, ctx);
                }
            }
            Expr::Let(l) => self.expr(&l.expr, &Sk::Cond),
            Expr::Return(r) => {
                if let Some(x) = &r.expr {
                    self.expr(x, &Sk::Ret);
                }
            }
            Expr::Closure(c) => self.expr(&c.body, &Sk::Closure(Box::new(ctx.clone()))),
            Expr::Field(f) => self.expr(
                &f.base,
                &Sk::Recv(format!(
                    "field {}",
                    match &f.member {
                        syn::Member::Named(i) => i.to_string(),
                        syn::Member::Unnamed(i) => i.index.to_string(),
                    }
                )),
            ),
            Expr::ForLoop(f) => {
                self.expr(&f.expr, &Sk::Other("for-iter"));
                self.block(&f.body, &Sk::Stmt);
            }
            Expr::While(w) => {
                self.expr(&w.cond, &Sk::Cond);
                self.block(&w.body, &Sk::Stmt);
            }
            Expr::Loop(l) => self.block(&l.body, &Sk::Stmt),
            Expr::Tuple(t) => {
                for x in &t.elems {
                    self.expr(x, &Sk::Other("tuple"));
                }
            }
            // LS2-d: a watched fn handed on as a value (`.map(scope_out)`), not in a callee
            // position (a call's callee is walked with `Other("callee")`)
            Expr::Path(p) if !matches!(ctx, Sk::Other("callee")) => {
                let last = p
                    .path
                    .segments
                    .last()
                    .map(|x| x.ident.to_string())
                    .unwrap_or_default();
                if p.path.segments.len() == 1 && last == "scope_out" {
                    self.rows
                        .push((last.clone(), "fn-value".into(), ctx.clone()));
                }
                // §5.2 Q-DECLKEY DK1-6 round 2: a watched fn named as a value (`let mk =
                // key_in;`, `.map(lexscope::key_in)`) is a watched call of it (args `fn-value`)
                if self.watch.contains(&last) {
                    self.watched
                        .push((last, vec!["fn-value".into()], ctx.clone()));
                }
            }
            other => {
                let mut k = Kids(Vec::new());
                visit::visit_expr(&mut k, other);
                for x in k.0 {
                    self.expr(x, &Sk::Other("expr"));
                }
            }
        }
    }
}

/// Every identifier's token count in a body (expression paths, bindings, macro tokens).
struct IdentCount(BTreeMap<String, usize>);
impl<'a> Visit<'a> for IdentCount {
    fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
        if let Some(i) = p.path.get_ident() {
            *self.0.entry(i.to_string()).or_default() += 1;
        }
        visit::visit_expr_path(self, p);
    }
    fn visit_pat_ident(&mut self, p: &'a syn::PatIdent) {
        *self.0.entry(p.ident.to_string()).or_default() += 1;
        visit::visit_pat_ident(self, p);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        fn walk(ts: proc_macro2::TokenStream, out: &mut BTreeMap<String, usize>) {
            for t in ts {
                match t {
                    proc_macro2::TokenTree::Ident(i) => *out.entry(i.to_string()).or_default() += 1,
                    proc_macro2::TokenTree::Group(g) => walk(g.stream(), out),
                    _ => {}
                }
            }
        }
        walk(m.tokens.clone(), &mut self.0);
    }
    fn visit_item(&mut self, _: &'a syn::Item) {}
}

/// HOUT's census: (file, fn, what, arg, sink) -> count, and the line of each fn.
fn hout_census() -> (BTreeMap<String, usize>, BTreeMap<String, usize>) {
    let srcs = load_src();
    let fns = hf_fns(&srcs);
    // push_func's `m_path` position among its arguments (from its definition)
    let mut m_path_idx = None;
    for s in &srcs {
        struct Def<'o>(&'o mut Option<usize>);
        impl<'a> Visit<'a> for Def<'_> {
            fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
                if f.sig.ident == "push_func" {
                    *self.0 = f
                        .sig
                        .inputs
                        .iter()
                        .filter(|a| matches!(a, syn::FnArg::Typed(_)))
                        .position(|a| match a {
                            syn::FnArg::Typed(t) => {
                                matches!(&*t.pat, Pat::Ident(i) if i.ident == "m_path")
                            }
                            _ => false,
                        });
                }
            }
        }
        Def(&mut m_path_idx).visit_file(&s.file);
    }
    assert!(
        m_path_idx.is_some(),
        "HOUT: push_func's `m_path` parameter is not found"
    );
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    let mut lines: BTreeMap<String, usize> = BTreeMap::new();
    let mut ret_savers: BTreeMap<String, String> = BTreeMap::new();
    let mut per_fn: Vec<HoutFn> = Vec::new();
    for f in &fns {
        let Some(body) = f.body else { continue };
        let mut w = HoutW {
            rows: Vec::new(),
            watch: Vec::new(),
            watched: Vec::new(),
            assigns: Vec::new(),
            lets: BTreeMap::new(),
            m_path_idx,
        };
        w.block(body, &Sk::Ret);
        let mut ic = IdentCount(BTreeMap::new());
        ic.visit_block(body);
        let k = format!("{}\t{}", f.file, f.qual);
        for (what, _, sk) in &w.rows {
            if let (Some(fl), Sk::Ret) = (what.strip_prefix("SAVE:"), sk) {
                ret_savers.insert(f.simple.clone(), fl.to_string());
            }
        }
        lines.insert(k.clone(), f.line);
        per_fn.push((k, w.rows, w.assigns, ic.0));
    }
    for (k, raw, assigns, uses) in &per_fn {
        let mut bound: BTreeMap<String, String> = BTreeMap::new();
        let mut out: Vec<(String, String, String)> = Vec::new();
        for (what, arg, sk) in raw {
            out.push((what.clone(), arg.clone(), sk_text(sk, uses)));
            let field = match what.strip_prefix("SAVE:") {
                Some(f) => Some(f.to_string()),
                None => ret_savers.get(what).map(|f| {
                    out.push((
                        format!("SAVE:{f}"),
                        format!("via {what}({arg})"),
                        sk_text(sk, uses),
                    ));
                    f.clone()
                }),
            };
            if let (Some(f), Sk::Local(n)) = (field, sk) {
                bound.insert(n.clone(), f);
            }
        }
        for (f, ident) in assigns {
            if let Some(from) = bound.get(ident) {
                let form = if from == f {
                    format!("= {ident}")
                } else {
                    format!("= {ident} (saved from {from})")
                };
                out.push((format!("RESTORE:{f}"), form, "-".into()));
            }
        }
        for (what, arg, sink) in out {
            *rows
                .entry(format!("{k}\t{what}\t{arg}\t{sink}"))
                .or_default() += 1;
        }
    }
    // the `reported` set's declarations: a `let` or a parameter of its type
    for f in &fns {
        let k = format!("{}\t{}", f.file, f.qual);
        let Some(body) = f.body else { continue };
        struct Sets(Vec<(String, String)>);
        impl<'a> Visit<'a> for Sets {
            fn visit_local(&mut self, l: &'a syn::Local) {
                if let Pat::Type(t) = &l.pat {
                    if type_str(&t.ty) == HOUT_SET {
                        let mut n = Vec::new();
                        pat_names(&t.pat, &mut n);
                        self.0.push(("let".into(), n.join(",")));
                    }
                }
                visit::visit_local(self, l);
            }
            fn visit_item(&mut self, _: &'a syn::Item) {}
        }
        let mut s = Sets(Vec::new());
        s.visit_block(body);
        for (kind, name) in s.0 {
            *rows
                .entry(format!("{k}\tSET\t{kind} {name}\t-"))
                .or_default() += 1;
        }
    }
    for s in &srcs {
        struct Params<'o> {
            file: &'o str,
            out: &'o mut BTreeMap<String, usize>,
            fns: &'o [HfFn<'o>],
        }
        impl<'a> Visit<'a> for Params<'_> {
            fn visit_signature(&mut self, sig: &'a syn::Signature) {
                for a in &sig.inputs {
                    if let syn::FnArg::Typed(t) = a {
                        let ty = type_str(&t.ty);
                        let bare = ty.trim_start_matches("&mut ").trim_start_matches('&');
                        if bare == HOUT_SET {
                            let mut n = Vec::new();
                            pat_names(&t.pat, &mut n);
                            let quals: Vec<&HfFn<'_>> = self
                                .fns
                                .iter()
                                .filter(|f| f.file == self.file && sig.ident == f.simple)
                                .collect();
                            let q = match quals.as_slice() {
                                [one] => one.qual.clone(),
                                _ => sig.ident.to_string(),
                            };
                            *self
                                .out
                                .entry(format!("{}\t{q}\tSET\tparam {}\t-", self.file, n.join(",")))
                                .or_default() += 1;
                        }
                    }
                }
            }
        }
        Params {
            file: &s.rel,
            out: &mut rows,
            fns: &fns,
        }
        .visit_file(&s.file);
    }
    (rows, lines)
}

#[test]
fn hout_the_display_outputs_are_pinned() {
    let (rows, lines) = hout_census();
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows
        .iter()
        .map(|(k, n)| {
            let fk: String = k.split('\t').take(2).collect::<Vec<_>>().join("\t");
            format!("{k}\t{}\t{n}", lines.get(&fk).copied().unwrap_or(0))
        })
        .collect();
    dump("HOUT", "file\tfn\twhat\targ\tsink\tline\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for row in table(&tables::get("HOUT")) {
        assert_eq!(
            row.len(),
            6,
            "HOUT table row has {} columns, not 6: {row:?}",
            row.len()
        );
        let n: usize = row[5].parse().expect("count");
        let what = row[2].split(':').next().unwrap_or("").to_string();
        *by.entry(what).or_default() += n;
        want.insert(row[..5].join("\t"), n.to_string());
    }
    let mut msgs = diff_rows(
        "HOUT",
        &got,
        &want,
        "a new place display / child-prefix text goes (a call, a literal, a save or restore of a display field, a \
         push_func `m_path`, the `reported` set): name the unit — LS2-d / LS3 retype these sinks, HC's SINK column \
         takes the row — and add it",
        "a display output is gone: name the unit that removed it, remove the row",
    );
    let counts = dbg_counts(&by);
    if counts != tables::get("HOUT_COUNTS") {
        msgs.push(format!(
            "HOUT COUNTS table [{}] now [{counts}]",
            tables::get("HOUT_COUNTS")
        ));
    }
    // HC (LS2-d ; DELTA9 J1 (2), DELTA11 N-2 (a)): the door's text exit by its sink. The LOCAL
    // rows of `scope_out` are pinned 5 — the four `let context` of driver.rs's error / note_at /
    // warn_code / warn_code_at and rtl_diag's tuple `let` — each local used once more, as a
    // Diagnostic's `context` ; `plain`, the exit's trait method, has no call outside lexscope.
    let mut hc_local = 0usize;
    let mut plain_out = 0usize;
    for (k, n) in &rows {
        let c: Vec<&str> = k.split('\t').collect();
        if c.len() == 5 && c[2] == "scope_out" && c[4].starts_with("LOCAL:") {
            hc_local += n;
        }
        if c.len() == 5 && c[2] == "plain" && !c[0].starts_with("lexscope/") {
            plain_out += n;
        }
    }
    let hc = format!("scope_out_local={hc_local} plain_outside={plain_out}");
    if hc != tables::get("HC_LOCAL") {
        msgs.push(format!(
            "HC LOCAL table [{}] now [{hc}] — a LOCAL sink of `scope_out` other than the five pinned \
             `context` locals, or a call of `plain` outside lexscope, is text leaving the door \
             unpinned: put the call in its sink's argument, or name the unit and re-pin",
            tables::get("HC_LOCAL")
        ));
    }
    finish("HOUT", &msgs);
}

// =====================================================================================
// HDBG, HBR, HC ARGS — the funnel's own pins (§5.2 Q-LEXSCOPE LS2a: DELTA9 J3 N-8, DELTA10
// N-g / w1, DELTA11 R4 N-8, DELTA12 S2 r4)
// =====================================================================================

/// The sections of `scope_surface.tables` these three are keyed by (LEAVE, ENTER): the
/// module's own lists, so an entry added there is watched here with no edit. Read through
/// the role file (`pinform::routed`: a rule input is this commit's copy).
fn surf_rows(name: &str) -> Vec<Vec<String>> {
    let open = format!("== {name}");
    let body: Vec<&str> = pinform::routed("scope_surface.tables", name, "scope_home")
        .lines()
        .skip_while(|l| l.trim_end() != open)
        .skip(1)
        .take_while(|l| !l.starts_with("== "))
        .collect();
    assert!(
        !body.is_empty(),
        "scope_surface.tables has no section `{name}`"
    );
    table(&body.join("\n"))
}

/// The simple name of a surface item (`Scopes::scope_swap_text` -> `scope_swap_text`).
fn item_simple(item: &str) -> String {
    item.rsplit("::").next().unwrap_or(item).to_string()
}

/// Every call of a watched name in every fn with a body: (file, fn, callee, args, sink).
fn watched_calls(watch: &[String]) -> Vec<(String, String, String, Vec<String>, String)> {
    let srcs = load_src();
    let fns = hf_fns(&srcs);
    let mut out = Vec::new();
    for f in &fns {
        let Some(body) = f.body else { continue };
        let mut w = HoutW {
            rows: Vec::new(),
            watch: watch.to_vec(),
            watched: Vec::new(),
            assigns: Vec::new(),
            lets: BTreeMap::new(),
            m_path_idx: None,
        };
        w.block(body, &Sk::Ret);
        let mut ic = IdentCount(BTreeMap::new());
        ic.visit_block(body);
        for (callee, args, sk) in w.watched {
            out.push((
                f.file.clone(),
                f.qual.clone(),
                callee,
                args,
                sk_text(&sk, &ic.0),
            ));
        }
    }
    out
}

fn lexscope_texts() -> Vec<(String, String)> {
    let dir = src_dir().join("lexscope");
    let mut paths = Vec::new();
    if dir.is_dir() {
        rs_files(&dir, &mut paths);
    }
    paths
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(src_dir()).unwrap_or(p).display().to_string();
            (rel, std::fs::read_to_string(p).expect("read lexscope file"))
        })
        .collect()
}

fn count_ident(ts: proc_macro2::TokenStream, name: &str) -> usize {
    ts.into_iter()
        .map(|t| match t {
            proc_macro2::TokenTree::Ident(i) => usize::from(i == name),
            proc_macro2::TokenTree::Group(g) => count_ident(g.stream(), name),
            _ => 0,
        })
        .sum()
}

/// HDBG: (the identifier `debug_assertions`'s token count in lexscope's files, every file of
/// the directory, tests included ; the `debug_assert*!` calls by (file, fn, macro)).
fn hdbg_census() -> (usize, BTreeMap<String, usize>) {
    let mut idents = 0;
    for (rel, text) in lexscope_texts() {
        let ts: proc_macro2::TokenStream = text
            .parse()
            .unwrap_or_else(|e| panic!("HDBG cannot lex {rel}: {e}"));
        idents += count_ident(ts, "debug_assertions");
    }
    let srcs = load_src();
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for f in hf_fns(&srcs) {
        if !in_lexscope(&f.file) {
            continue;
        }
        let Some(body) = f.body else { continue };
        struct Dbg(BTreeMap<String, usize>);
        impl<'a> Visit<'a> for Dbg {
            fn visit_macro(&mut self, m: &'a syn::Macro) {
                if let Some(l) = m.path.segments.last() {
                    let n = l.ident.to_string();
                    if n.starts_with("debug_assert") {
                        *self.0.entry(n).or_default() += 1;
                    }
                }
            }
            fn visit_item(&mut self, _: &'a syn::Item) {}
        }
        let mut d = Dbg(BTreeMap::new());
        d.visit_block(body);
        for (m, n) in d.0 {
            *rows
                .entry(format!("{}\t{}\t{m}", f.file, f.qual))
                .or_default() += n;
        }
    }
    (idents, rows)
}

#[test]
fn hdbg_the_debug_only_code_is_pinned() {
    let (idents, rows) = hdbg_census();
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HDBG", "file\tfn\tmacro\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HDBG")) {
        assert_eq!(
            row.len(),
            4,
            "HDBG table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    let mut msgs = Vec::new();
    if idents != 0 {
        msgs.push(format!(
            "HDBG the identifier `debug_assertions` occurs {idents} time(s) in lexscope's files: lexscope has no \
             representation or code that differs by profile but `debug_assert*!` statements (DELTA9 N-8)"
        ));
    }
    msgs.extend(diff_rows(
        "HDBG",
        &got,
        &want,
        "a new `debug_assert*!` in lexscope: read its ARGUMENT for a side effect (no test sees one), add the row",
        "a `debug_assert*!` of lexscope is gone: name the unit, remove the row",
    ));
    let counts = format!("ident=0 asserts={}", rows.values().sum::<usize>());
    if counts != tables::get("HDBG_COUNTS") {
        msgs.push(format!(
            "HDBG COUNTS table [{}] now [{counts}]",
            tables::get("HDBG_COUNTS")
        ));
    }
    finish("HDBG", &msgs);
}

#[test]
fn hbr_the_bridge_reads_are_pinned() {
    // the bridge entries = LEAVE's items (since §5.2 Q-DECLKEY DK3-b: L2 / L3 residue R and L13
    // the permanent class of bare declared names ; L11 / L12 closed) ; not L0, the BOUNDARY
    // `scope_out` / `Outgoing::plain`, whose call sites are HC's (HOUT's rows with their SINK and
    // HC_LOCAL ; DELTA10 L1). LEAVE_PERMANENT (scope_home.tables): the ids whose rows close `permanent`.
    let mut entries: Vec<String> = surf_rows("SURF_LEAVE")
        .iter()
        .filter(|r| r[0] != "L0")
        .map(|r| item_simple(&r[1]))
        .collect();
    entries.sort();
    entries.dedup();
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, sink) in watched_calls(&entries) {
        if in_lexscope(&file) {
            continue;
        }
        *rows
            .entry(format!("{file}\t{qual}\t{callee}\t{sink}"))
            .or_default() += 1;
    }
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HBR", "file\tfn\tentry\tsink\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HBR")) {
        assert_eq!(
            row.len(),
            5,
            "HBR table row has {} columns, not 5: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4].clone());
    }
    let mut msgs = diff_rows(
        "HBR",
        &got,
        &want,
        "a new read through a bridge (LEAVE L2 L3 close at RS1, L13 is permanent): TW-BR — a closing \
         bridge may only fall, L13 takes a row only with the unit that names it ; name the unit, read where \
         the text goes (SINK), add the row",
        "a bridge read is gone: name the unit, remove the row (L1 closed at DK1-5b, L11 / L12 at DK3-b ; L2 / L3 \
         close at RS1)",
    );
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for (k, n) in &rows {
        *by.entry(k.split('\t').nth(2).unwrap_or("").to_string())
            .or_default() += n;
    }
    let counts = dbg_counts(&by);
    if counts != tables::get("HBR_COUNTS") {
        msgs.push(format!(
            "HBR COUNTS table [{}] now [{counts}]",
            tables::get("HBR_COUNTS")
        ));
    }
    let leave_permanent = leave_permanent();
    for r in surf_rows("SURF_LEAVE") {
        let permanent = leave_permanent.contains(&r[0]);
        let closes = r.get(4).map(String::as_str).unwrap_or("");
        if permanent != (closes == "permanent") {
            msgs.push(format!(
                "HBR LEAVE CLOSES  {} · {} · {} closes `{}` — only {leave_permanent:?} close \
                 `permanent`, and each of their rows does: a permanent class is a ruling (R-K3 q6), \
                 not a row edit",
                r[0], r[1], r[2], closes
            ));
        }
    }
    msgs.extend(hbr_end_check(&rows, &surf_rows("SURF_LEAVE")));
    finish("HBR", &msgs);
}

/// §5.2 Q-DECLKEY DK4 (DELTA19 H4 (1), R-K3 q6): the row's end, `HBR == the permanent classes`,
/// in code beside the table — R's three reads (L3 cur_gen_rtn_key 2, L2 walk_rtn_scopes 1) closed
/// at §5.2 Q-RTNSCOPE RS1 (RS-2) ; L13's five (names_with_pkg_var_aliases 4, bare_name_of_net 1),
/// L14's two and L15's four (RS-3), by (id, file, fn, entry, count). A re-pinned HBR table does not
/// move it: a new reader of a permanent class or a moved count fails `HBR END` by name, a read
/// named twice here `HBR END DUP`. The rows: scope_home.tables#HBR_END (PLAN-pinform C5: (id, file, fn, entry,
/// count), an owned pin, PIN:LABEL=0 -- the id is a label no line's key names).
fn hbr_end() -> Vec<(String, String, String, String, usize)> {
    table(&tables::get("HBR_END"))
        .into_iter()
        .map(|r| {
            assert_eq!(
                r.len(),
                5,
                "HBR_END row has {} columns, not 5: {r:?}",
                r.len()
            );
            let n = r[4]
                .parse()
                .unwrap_or_else(|e| panic!("HBR_END row {r:?}: count {e}"));
            (r[0].clone(), r[1].clone(), r[2].clone(), r[3].clone(), n)
        })
        .collect()
}

/// The SURF_LEAVE ids the row ends with: L0 (the BOUNDARY), L13, L14 and L15 (permanent).
/// §5.2 Q-RTNSCOPE RS1: L2 / L3 closed at RS1 (RS-2) ; L14 (a name cut from a routine key) and L15 (a routine key's text
/// inside an output name) entered, permanent (RS-3).
/// Any other id (a new bridge, or L4 / L9 / L11 / L12 written back) fails `HBR END LEAVE ID`.
/// The ids: scope_home.tables#LEAVE_IDS_END (PLAN-pinform C5: a ruled exit list).
fn leave_ids_end() -> Vec<String> {
    table(&tables::get("LEAVE_IDS_END"))
        .into_iter()
        .map(|r| r[0].clone())
        .collect()
}

/// `HBR == the permanent classes` (HBR_END, LEAVE_IDS_END) against the computed reads (`rows`,
/// keyed `file\tfn\tentry\tsink`) and SURF_LEAVE's rows ; each message names its row.
fn hbr_end_check(rows: &BTreeMap<String, usize>, leave: &[Vec<String>]) -> Vec<String> {
    let end = hbr_end();
    let end: Vec<(&str, &str, &str, &str, usize)> = end
        .iter()
        .map(|(i, f, q, e, n)| (i.as_str(), f.as_str(), q.as_str(), e.as_str(), *n))
        .collect();
    hbr_end_check_with(&end, rows, leave)
}

/// hbr_end_check against the end list `end` (§5.2 Q-RTNSCOPE RS1 u9, RS-13: the list a parameter, so its fixture can name
/// one read twice ; judge_g4 D7 / N3).
fn hbr_end_check_with(
    end: &[(&str, &str, &str, &str, usize)],
    rows: &BTreeMap<String, usize>,
    leave: &[Vec<String>],
) -> Vec<String> {
    let mut msgs = Vec::new();
    let leave_ids_end = leave_ids_end();
    let mut got: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for (k, n) in rows {
        let c: Vec<&str> = k.split('\t').collect();
        if c.len() >= 3 {
            *got.entry((c[0].to_string(), c[1].to_string(), c[2].to_string()))
                .or_default() += n;
        }
    }
    // every SURF_LEAVE id of an item, not only its last row's (a set per item)
    let mut ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for r in leave {
        if !leave_ids_end.contains(&r[0]) {
            msgs.push(format!(
                "HBR END LEAVE ID  {} · {} · {} — the row ends with {leave_ids_end:?} only (L2 / L3 \
                 closed at RS1 ; L0, L13, L14, L15 are permanent): a new LEAVE id is a new bridge, a closed one \
                 written back reopens it",
                r[0],
                r.get(1).map(String::as_str).unwrap_or(""),
                r.get(2).map(String::as_str).unwrap_or("")
            ));
        }
        if r[0] != "L0" {
            ids.entry(item_simple(&r[1]))
                .or_default()
                .insert(r[0].clone());
        }
    }
    let mut want: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for (id, file, qual, entry, n) in end {
        if want
            .insert((file.to_string(), qual.to_string(), entry.to_string()), *n)
            .is_some()
        {
            msgs.push(format!(
                "HBR END DUP  {file} · {qual} · {entry} — the end list names this read twice: one row a read"
            ));
        }
        let gives: Vec<&str> = ids
            .get(*entry)
            .map(|s| s.iter().map(String::as_str).collect())
            .unwrap_or_default();
        if gives != [*id] {
            msgs.push(format!(
                "HBR END ID  {file} · {qual} · {entry} is {id}'s in the row's end, SURF_LEAVE gives \
                 [{}]",
                if gives.is_empty() {
                    "no row".to_string()
                } else {
                    gives.join(", ")
                }
            ));
        }
    }
    for (k, n) in &got {
        match want.get(k) {
            None => msgs.push(format!(
                "HBR END NEW READ  {} · {} · {} [{n}] — HBR == the permanent classes (L13: 5 reads, L14: 2, \
                 L15: 4 ; R's 3 closed at RS1) ; a new reader of a bridge is not the row's end",
                k.0, k.1, k.2
            )),
            Some(w) if w != n => msgs.push(format!(
                "HBR END COUNT  {} · {} · {}  end [{w}]  code [{n}]",
                k.0, k.1, k.2
            )),
            _ => {}
        }
    }
    for (k, w) in &want {
        if !got.contains_key(k) {
            msgs.push(format!(
                "HBR END GONE  {} · {} · {} [{w}] — an end read is gone: name the unit that removed it \
                 (L13, L14 and L15 are permanent)",
                k.0, k.1, k.2
            ));
        }
    }
    msgs
}

/// §5.2 Q-DECLKEY DK3-a (rulings R-K3 q6, R-K19 c): the SURF_LEAVE ids that close `permanent` —
/// L0 the BOUNDARY (`scope_out` / `Outgoing::plain`) and L13 the bare declared names of the
/// current scope (names_with_pkg_var_aliases, bare_name_of_net). Every other id closes at a unit
/// (checked only as not `permanent`) ; the check reads the id column alone (NP19-7, HBR's head).
/// §5.2 Q-RTNSCOPE RS1 (RS-3): L14 and L15, the routine key's two permanent leave classes.
/// The ids: scope_home.tables#LEAVE_PERMANENT (PLAN-pinform C5: a ruled exit list).
fn leave_permanent() -> Vec<String> {
    table(&tables::get("LEAVE_PERMANENT"))
        .into_iter()
        .map(|r| r[0].clone())
        .collect()
}

#[test]
fn hc_carry_the_carried_scope_sinks_are_pinned() {
    // LS3 (PLAN8 H2 (c)): every call of `scope_carry` outside lexscope by (file, fn, SINK) with a
    // count ; a carry bound by `let` (SINK LOCAL:..) must be a row of HC_CARRY_LOCAL, and the
    // LOCAL count equals that table's (W12: it may only fall). Until §5.2 Q-DECLKEY DK1-0 the pin
    // was 0 in code ; DK1-0 names two (the parent scope taken before a child instance is entered,
    // re-entered by `scope_swap` in wire_ports: DELTA14 D8 q2, R-F2, R-F10, premise10 N10-3)
    let entries = vec!["scope_carry".to_string()];
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, sink) in watched_calls(&entries) {
        if in_lexscope(&file) {
            continue;
        }
        *rows
            .entry(format!("{file}\t{qual}\t{callee}\t{sink}"))
            .or_default() += 1;
    }
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HC_CARRY", "file\tfn\tentry\tsink\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HC_CARRY")) {
        assert_eq!(
            row.len(),
            5,
            "HC_CARRY table row has {} columns, not 5: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4].clone());
    }
    let mut msgs = diff_rows(
        "HC_CARRY",
        &got,
        &want,
        "a new carry of the current scope: read where the value goes (SINK: a record field or an argument), name \
         the unit, add the row",
        "a carry of the current scope is gone: name the unit, remove the row",
    );
    let sites: usize = rows.values().sum();
    let local: usize = rows
        .iter()
        .filter(|(k, _)| {
            k.split('\t')
                .nth(3)
                .is_some_and(|s| s.starts_with("LOCAL:"))
        })
        .map(|(_, n)| n)
        .sum();
    // the admitted LOCAL carries (HC_CARRY_LOCAL): a LOCAL row off it fails whatever HC_CARRY says
    let mut local_want: BTreeMap<String, String> = BTreeMap::new();
    for row in table(&tables::get("HC_CARRY_LOCAL")) {
        assert_eq!(
            row.len(),
            5,
            "HC_CARRY_LOCAL table row has {} columns, not 5: {row:?}",
            row.len()
        );
        assert!(
            row[3].starts_with("LOCAL:"),
            "HC_CARRY_LOCAL row's SINK is not LOCAL:..: {row:?}"
        );
        local_want.insert(row[..4].join("\t"), row[4].clone());
    }
    let local_got: BTreeMap<String, String> = got
        .iter()
        .filter(|(k, _)| {
            k.split('\t')
                .nth(3)
                .is_some_and(|s| s.starts_with("LOCAL:"))
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    for (k, v) in &local_got {
        if local_want.get(k) != Some(v) {
            msgs.push(format!(
                "HC_CARRY a `scope_carry` bound by `let` off HC_CARRY_LOCAL: {} [{v}] — LOCAL carry rows are \
                 pinned to the {} rows of HC_CARRY_LOCAL (PLAN8 H2 (c), W12, DK1-0) — pass the carry as the argument \
                 or the field it is for",
                k.replace('\t', " · "),
                local_want.len()
            ));
        }
    }
    for k in local_want.keys() {
        if !local_got.contains_key(k) {
            msgs.push(format!(
                "HC_CARRY_LOCAL STALE {} — the admitted LOCAL carry is gone: remove the row (W12: the list may only fall)",
                k.replace('\t', " · ")
            ));
        }
    }
    let local_listed: usize = local_want
        .values()
        .map(|n| n.parse::<usize>().expect("HC_CARRY_LOCAL count"))
        .sum();
    if local != local_listed {
        msgs.push(format!(
            "HC_CARRY a `scope_carry` bound by `let` ({local}): LOCAL carry rows are pinned to HC_CARRY_LOCAL's \
             {local_listed} (PLAN8 H2 (c), W12, DK1-0)"
        ));
    }
    let counts = format!("sites={sites} local={local}");
    if counts != tables::get("HC_CARRY_COUNTS") {
        msgs.push(format!(
            "HC_CARRY COUNTS table [{}] now [{counts}]",
            tables::get("HC_CARRY_COUNTS")
        ));
    }
    finish("HC_CARRY", &msgs);
}

#[test]
fn hc_scopeq_the_scope_question_askers_are_pinned() {
    // LS4 (PLAN7 LS4 "HC is extended to these entries (file, fn, entry, count)" ; W12 gains the
    // scope-question entries with deleting unit B3k, re-tagged B3r by §5.2 Q-SCOPEBIND B3k): W12_SCOPEQ lists the entries, each a
    // surface fn of lexscope returning bool (SURF_ROWS, itself pinned to the code by HT-SURF) ;
    // HC_SCOPEQ pins every call of one outside lexscope by (file, fn, entry) with a count
    let w12 = table(&tables::get("W12_SCOPEQ"));
    let surf = surf_rows("SURF_ROWS");
    let mut msgs = Vec::new();
    let mut entries = Vec::new();
    for row in &w12 {
        assert_eq!(
            row.len(),
            4,
            "W12_SCOPEQ table row has {} columns, not 4: {row:?}",
            row.len()
        );
        let rets: Vec<&Vec<String>> = surf
            .iter()
            .filter(|r| r.len() > 5 && r[3] == row[1] && r[4] == "RET")
            .collect();
        if rets.len() != 1 || rets[0][5] != "bool" {
            msgs.push(format!(
                "W12_SCOPEQ entry `{}` is not ONE surface fn returning bool in SURF_ROWS (RET rows: {rets:?}) — a \
                 scope question answers with a bool, no text (PLAN7 LS4)",
                row[1]
            ));
        }
        if row[3] != "B3r" {
            msgs.push(format!(
                "W12_SCOPEQ entry `{}` has deleting unit `{}`, not B3r (DELTA6 W12, PLAN7 LS4 ; re-tagged \
                 B3k -> B3r by §5.2 Q-SCOPEBIND B3k, PLAN-B3K1 3.1 (d))",
                row[1], row[3]
            ));
        }
        entries.push(row[0].clone());
    }
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, _) in watched_calls(&entries) {
        if in_lexscope(&file) {
            continue;
        }
        *rows.entry(format!("{file}\t{qual}\t{callee}")).or_default() += 1;
    }
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HC_SCOPEQ", "file\tfn\tentry\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HC_SCOPEQ")) {
        assert_eq!(
            row.len(),
            4,
            "HC_SCOPEQ table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    msgs.extend(diff_rows(
        "HC_SCOPEQ",
        &got,
        &want,
        "a new asker of a scope question (W12_SCOPEQ): name the unit, read what the bool decides, add the row \
         (the deleting unit B3r replaces the entry, every asker then takes the record's answer)",
        "an asker of a scope question is gone: name the unit, remove the row",
    ));
    let counts = format!(
        "entries={} sites={}",
        entries.len(),
        rows.values().sum::<usize>()
    );
    if counts != tables::get("HC_SCOPEQ_COUNTS") {
        msgs.push(format!(
            "HC_SCOPEQ COUNTS table [{}] now [{counts}] — W12: the scope-question entries may only fall",
            tables::get("HC_SCOPEQ_COUNTS")
        ));
    }
    finish("HC_SCOPEQ", &msgs);
}

#[test]
fn hxf_the_found_set_fills_are_pinned() {
    // §5.2 Q-DECLKEY DK1-5a (DELTA16 R-H12 note 2): `KeyedSet::extend_found` moves a found
    // key's String into a KeyedSet ; window w9 (key.rs Deref / DerefMut), which opened that set
    // to text, is deleted since DK3-b (the set's text entries are lexscope's), and its callers outside
    // lexscope stay pinned by (file, fn, entry) with a count: a new caller is a new found key into
    // a set. Calls through a fn value or a macro body are not seen (watched_calls'
    // walker, as HC_SCOPEQ's).
    let entries = vec!["extend_found".to_string()];
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, _) in watched_calls(&entries) {
        if in_lexscope(&file) {
            continue;
        }
        *rows.entry(format!("{file}\t{qual}\t{callee}")).or_default() += 1;
    }
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HXF", "file\tfn\tentry\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HXF")) {
        assert_eq!(
            row.len(),
            4,
            "HXF table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    let mut msgs = diff_rows(
        "HXF",
        &got,
        &want,
        "a new caller of KeyedSet::extend_found: a found key into a set (no window since DK3-b) — name \
         the unit, read what the set answers, add the row",
        "a caller of KeyedSet::extend_found is gone: name the unit, remove the row",
    );
    let counts = format!(
        "entries={} sites={}",
        entries.len(),
        rows.values().sum::<usize>()
    );
    if counts != tables::get("HXF_COUNTS") {
        msgs.push(format!(
            "HXF COUNTS table [{}] now [{counts}]",
            tables::get("HXF_COUNTS")
        ));
    }
    finish("HXF", &msgs);
}

#[test]
fn hki_the_key_in_callers_are_pinned() {
    // §5.2 Q-DECLKEY DK1-6 (DELTA18 R-J9 NOTE-2): lexscope's `key_in(k, member)` forms the
    // member key `<k>.<member>` with no empty-key guard (its doc) ; its callers OUTSIDE lexscope
    // are pinned by (file, fn, entry) with a count, the HXF form: a second caller is a new row
    // (read whether its `k` can be the empty key), a moved count a changed row. Round 2: a fn
    // value of key_in is a caller ; NOT-PROMISED: the HKI table head's K1-K4.
    // round 2 (§5.2 Q-DECLKEY DK1-6 r2): the walker on blocks — a fn value of key_in is a watched
    // call (CLOSED) ; a closure's body, a `matches!` guard's scrutinee and `vec![e; n]`'s element are
    // read already (mac_exprs: a comma list, else the first expression)
    let watched_in = |src: &str| -> usize {
        let b: syn::Block = syn::parse_str(src).expect("HKI block");
        let mut w = HoutW {
            rows: Vec::new(),
            watch: vec!["key_in".to_string()],
            watched: Vec::new(),
            assigns: Vec::new(),
            lets: BTreeMap::new(),
            m_path_idx: None,
        };
        w.block(&b, &Sk::Ret);
        w.watched.len()
    };
    for (src, n) in [
        ("{ let mk = key_in; mk(&k, m) }", 1),
        ("{ let v: Vec<_> = ms.iter().map(|m| lexscope::key_in(&k, m)).collect(); }", 1),
        ("{ if matches!(self.symbols.get_at(&key_in(&k, m)), Some(&id) if id != 0) { 1 } else { 0 } }", 1),
        ("{ let v = vec![key_in(&k, m); 2]; }", 1),
        ("{ let v = key_inside(&k, m); }", 0),
    ] {
        assert_eq!(watched_in(src), n, "{src}");
    }
    let entries = vec!["key_in".to_string()];
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, _) in watched_calls(&entries) {
        if in_lexscope(&file) {
            continue;
        }
        *rows.entry(format!("{file}\t{qual}\t{callee}")).or_default() += 1;
    }
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HKI", "file\tfn\tentry\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HKI")) {
        assert_eq!(
            row.len(),
            4,
            "HKI table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    let mut msgs = diff_rows(
        "HKI",
        &got,
        &want,
        "a new caller of key_in outside lexscope: key_in forms `<k>.<member>` with no empty-key guard — \
         name the unit, read whether its key can be empty, add the row",
        "a caller of key_in is gone: name the unit, remove the row",
    );
    let counts = format!(
        "entries={} sites={}",
        entries.len(),
        rows.values().sum::<usize>()
    );
    if counts != tables::get("HKI_COUNTS") {
        msgs.push(format!(
            "HKI COUNTS table [{}] now [{counts}]",
            tables::get("HKI_COUNTS")
        ));
    }
    finish("HKI", &msgs);
}

/// HSTAY's census of one body: every call by its callee's name — `.m` a method call, `f(` a path
/// call (its last segment), `m!` a macro (its expressions visited too) ; a nested item is not entered.
struct CallNames(BTreeMap<String, usize>);
impl<'a> Visit<'a> for CallNames {
    fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
        *self.0.entry(format!(".{}", m.method)).or_default() += 1;
        visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
        if let Expr::Path(p) = &*c.func {
            if let Some(s) = p.path.segments.last() {
                *self.0.entry(format!("{}(", s.ident)).or_default() += 1;
            }
        }
        visit::visit_expr_call(self, c);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        if let Some(s) = m.path.segments.last() {
            *self.0.entry(format!("{}!", s.ident)).or_default() += 1;
        }
        for e in mac_exprs(m) {
            let mut inner = CallNames(BTreeMap::new());
            inner.visit_expr(&e);
            for (k, n) in inner.0 {
                *self.0.entry(k).or_default() += n;
            }
        }
    }
    fn visit_item(&mut self, _: &'a syn::Item) {}
}

/// The fns HSTAY reads whole: a fn that stays outside lexscope and asks it one question
/// (DELTA18 G1, R-J1 STAYOUT).
const HSTAY_FNS: &[(&str, &str)] = &[("decl_scope.rs", "decl_keep_snapshot")];

#[test]
fn hstay_the_stayout_snapshot_is_pinned() {
    // §5.2 Q-DECLKEY DK1-5b (DELTA18 G1, R-J1): `decl_keep_snapshot` STAYS in decl_scope.rs (a
    // record-builder of bound's values) and asks lexscope one scope question, `keys_under_cur` ;
    // it holds no text operation (the key list's order, dedup and prefix test are the module's).
    // HSTAY pins every call in its body by callee name (a text probe `.get` / `.contains_key`, a
    // `format!`, a `starts_with`, a `key_text` written back is a new row or a moved count) ;
    // HSTAY_CALLERS pins every call of `keys_under_cur` outside lexscope by (file, fn, entry)
    // with a count (a second asker is a new row). Not seen: a call through a fn value or a
    // helper the body delegates to (the helper's own calls are not read) ; watched_calls'
    // walker for the callers, as HXF's.
    let srcs = load_src();
    let fns = hf_fns(&srcs);
    let mut got: BTreeMap<String, String> = BTreeMap::new();
    let mut dumped = Vec::new();
    let mut calls = 0usize;
    for (file, name) in HSTAY_FNS {
        for f in fns.iter().filter(|f| f.file == *file && f.simple == *name) {
            let Some(body) = f.body else { continue };
            let mut c = CallNames(BTreeMap::new());
            c.visit_block(body);
            for (callee, n) in c.0 {
                calls += n;
                let k = format!("{file}\t{}\t{callee}", f.simple);
                dumped.push(format!("{k}\t{n}"));
                got.insert(k, n.to_string());
            }
        }
    }
    dump("HSTAY", "file\tfn\tcall\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HSTAY")) {
        assert_eq!(
            row.len(),
            4,
            "HSTAY table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    let mut msgs = diff_rows(
        "HSTAY",
        &got,
        &want,
        "a new call in a STAYOUT fn: a text operation there is lexscope's (keys_under_cur) — name the \
         unit, read what it does with the key, add the row only if it is no text op",
        "a call of a STAYOUT fn is gone: name the unit, remove the row",
    );
    let entries = vec!["keys_under_cur".to_string()];
    let mut callers: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, _) in watched_calls(&entries) {
        if in_lexscope(&file) {
            continue;
        }
        *callers
            .entry(format!("{file}\t{qual}\t{callee}"))
            .or_default() += 1;
    }
    let got_c: BTreeMap<String, String> = callers
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped_c: Vec<String> = callers.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HSTAY_CALLERS", "file\tfn\tentry\tcount", &dumped_c);
    let mut want_c = BTreeMap::new();
    for row in table(&tables::get("HSTAY_CALLERS")) {
        assert_eq!(
            row.len(),
            4,
            "HSTAY_CALLERS table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want_c.insert(row[..3].join("\t"), row[3].clone());
    }
    msgs.extend(diff_rows(
        "HSTAY_CALLERS",
        &got_c,
        &want_c,
        "a new asker of keys_under_cur outside lexscope: name the unit, read what it does with the \
         keys, add the row",
        "an asker of keys_under_cur is gone: name the unit, remove the row",
    ));
    let counts = format!(
        "fns={} calls={calls} callers={}",
        HSTAY_FNS.len(),
        callers.values().sum::<usize>()
    );
    if counts != tables::get("HSTAY_COUNTS") {
        msgs.push(format!(
            "HSTAY COUNTS table [{}] now [{counts}]",
            tables::get("HSTAY_COUNTS")
        ));
    }
    finish("HSTAY", &msgs);
}

/// The position of `param` among the typed parameters of the lexscope fn `item`.
fn enter_param_index(item: &str, param: &str) -> usize {
    let (ty, name) = match item.rsplit_once("::") {
        Some((t, n)) => (Some(t.to_string()), n.to_string()),
        None => (None, item.to_string()),
    };
    let mut found = Vec::new();
    for (rel, text) in lexscope_texts() {
        let file = syn::parse_file(&text).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
        struct Find<'o> {
            ty: Option<String>,
            name: String,
            param: String,
            cur: Option<String>,
            out: &'o mut Vec<usize>,
        }
        impl Find<'_> {
            fn sig(&mut self, sig: &syn::Signature) {
                if sig.ident != self.name.as_str() || self.cur != self.ty {
                    return;
                }
                let pos = sig
                    .inputs
                    .iter()
                    .filter(|a| matches!(a, syn::FnArg::Typed(_)))
                    .position(|a| matches!(a, syn::FnArg::Typed(t) if matches!(&*t.pat, Pat::Ident(i) if i.ident == self.param.as_str())));
                if let Some(p) = pos {
                    self.out.push(p);
                }
            }
        }
        impl<'a> Visit<'a> for Find<'_> {
            fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
                let saved = self.cur.take();
                if let syn::Type::Path(p) = &*i.self_ty {
                    self.cur = p.path.segments.last().map(|s| s.ident.to_string());
                }
                visit::visit_item_impl(self, i);
                self.cur = saved;
            }
            fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
                self.sig(&f.sig);
            }
            fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
                self.sig(&f.sig);
            }
        }
        Find {
            ty: ty.clone(),
            name: name.clone(),
            param: param.to_string(),
            cur: None,
            out: &mut found,
        }
        .visit_file(&file);
    }
    assert_eq!(
        found.len(),
        1,
        "HC ARGS: ENTER row {item} · {param} matches {} lexscope fn(s)",
        found.len()
    );
    found[0]
}

/// Whether a type names `ScopeRef` (a path segment anywhere in it).
fn names_scope_ref(ty: &syn::Type) -> bool {
    struct V(bool);
    impl<'a> Visit<'a> for V {
        fn visit_path_segment(&mut self, s: &'a syn::PathSegment) {
            if s.ident == "ScopeRef" {
                self.0 = true;
            }
            visit::visit_path_segment(self, s);
        }
    }
    let mut v = V(false);
    v.visit_type(ty);
    v.0
}

/// LS3: every fn of lexscope's non-test files with a typed parameter whose type names
/// `ScopeRef`: (simple name, the index of the first such parameter among the typed ones, how
/// many it has).
fn carried_params() -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    for (rel, text) in lexscope_texts() {
        if rel.ends_with("tests.rs") {
            continue;
        }
        let file = syn::parse_file(&text).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
        struct Find<'o> {
            out: &'o mut Vec<(String, usize, usize)>,
        }
        impl Find<'_> {
            fn sig(&mut self, sig: &syn::Signature) {
                let hits: Vec<usize> = sig
                    .inputs
                    .iter()
                    .filter_map(|a| match a {
                        syn::FnArg::Typed(t) => Some(t),
                        syn::FnArg::Receiver(_) => None,
                    })
                    .enumerate()
                    .filter(|(_, t)| names_scope_ref(&t.ty))
                    .map(|(i, _)| i)
                    .collect();
                if let Some(first) = hits.first() {
                    self.out.push((sig.ident.to_string(), *first, hits.len()));
                }
            }
        }
        impl<'a> Visit<'a> for Find<'_> {
            fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
                self.sig(&f.sig);
            }
            fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
                self.sig(&f.sig);
            }
        }
        Find { out: &mut out }.visit_file(&file);
    }
    out
}

#[test]
fn hc_args_the_to_scope_arguments_are_pinned() {
    // keyed by ENTER's to-scope rows (DELTA12 S2 r4): the argument at that parameter, every call
    let srcs = load_src();
    let fns = hf_fns(&srcs);
    let mut at: BTreeMap<String, usize> = BTreeMap::new();
    let mut msgs = Vec::new();
    for r in surf_rows("SURF_ENTER")
        .iter()
        .filter(|r| r[2] == "to-scope")
    {
        let simple = item_simple(&r[0]);
        let defs = fns.iter().filter(|f| f.simple == simple).count();
        if defs != 1 {
            msgs.push(format!(
                "HC ARGS the to-scope entry `{simple}` is defined {defs} times in the crate: a call is matched by its \
                 name, so the name must be unique"
            ));
        }
        at.insert(simple, enter_param_index(&r[0], &r[1]));
    }
    for (simple, idx, n) in carried_params() {
        let defs = fns.iter().filter(|f| f.simple == simple).count();
        if defs != 1 || n != 1 {
            msgs.push(format!(
                "HC ARGS the carried-scope entry `{simple}` is defined {defs} times in the crate and has {n} \
                 `ScopeRef` parameter(s): a call is matched by its name, and no entry takes two scopes (PLAN8 H2 (4))"
            ));
        }
        if at.insert(simple.clone(), idx).is_some() {
            msgs.push(format!(
                "HC ARGS `{simple}` is both a to-scope ENTER row and a carried-scope entry"
            ));
        }
    }
    let watch: Vec<String> = at.keys().cloned().collect();
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, args, _) in watched_calls(&watch) {
        let arg = args.get(at[&callee]).cloned().unwrap_or_else(|| "?".into());
        *rows
            .entry(format!("{file}\t{qual}\t{callee}\t{arg}"))
            .or_default() += 1;
    }
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HC_ARGS", "file\tfn\tcallee\targ\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HC_ARGS")) {
        assert_eq!(
            row.len(),
            5,
            "HC_ARGS table row has {} columns, not 5: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4].clone());
    }
    msgs.extend(diff_rows(
        "HC_ARGS",
        &got,
        &want,
        "a new call of a to-scope entry, or its scope argument changed: read the text it enters, name the unit, \
         add the row",
        "a call of a to-scope entry is gone or its argument changed: name the unit, remove the row",
    ));
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for (k, n) in &rows {
        *by.entry(k.split('\t').nth(2).unwrap_or("").to_string())
            .or_default() += n;
    }
    let counts = dbg_counts(&by);
    if counts != tables::get("HC_ARGS_COUNTS") {
        msgs.push(format!(
            "HC_ARGS COUNTS table [{}] now [{counts}]",
            tables::get("HC_ARGS_COUNTS")
        ));
    }
    finish("HC_ARGS", &msgs);
}

// =====================================================================================
// HOLDERS — who holds a lexscope type (§5.2 Q-LEXSCOPE LS2-d: DELTA9 J1 (3), J4)
// =====================================================================================

/// The lexscope types a holder is pinned for (SURF_VOCAB's struct names).
const HOLDER_TYPES: &[&str] = &[
    "Scopes",
    "Saved",
    "ScopeWitness",
    "Shown",
    "ShownCtx",
    "SavedChain",
    "SavedRoot",
    "SavedMethod",
    "ScopeRef",
    "ScopeKeyed",
    "ReportedAt",
];

/// Every struct field, enum variant field and fn signature position (a typed parameter, the
/// return) of crates/elaborate/src whose type names a lexscope type, by (file, item,
/// position, type) with a count ; a `#[cfg(test)]` item is not read.
fn holders_census() -> BTreeMap<String, usize> {
    struct W<'o> {
        file: &'o str,
        owner: Vec<String>,
        out: &'o mut BTreeMap<String, usize>,
    }
    impl W<'_> {
        fn ty(&mut self, item: &str, pos: &str, t: &syn::Type) {
            let ids = type_idents(t);
            if ids.iter().any(|i| HOLDER_TYPES.contains(&i.as_str())) {
                *self
                    .out
                    .entry(format!("{}\t{item}\t{pos}\t{}", self.file, type_str(t)))
                    .or_default() += 1;
            }
        }
        fn sig(&mut self, sig: &syn::Signature) {
            let item = match self.owner.last() {
                Some(o) => format!("{o}::{}", sig.ident),
                None => sig.ident.to_string(),
            };
            for a in &sig.inputs {
                if let syn::FnArg::Typed(pt) = a {
                    let mut n = Vec::new();
                    pat_names(&pt.pat, &mut n);
                    self.ty(&item, &format!("IN:{}", n.join(",")), &pt.ty);
                }
            }
            if let syn::ReturnType::Type(_, t) = &sig.output {
                self.ty(&item, "RET", t);
            }
        }
        fn fields(&mut self, item: &str, f: &syn::Fields) {
            for (i, fd) in f.iter().enumerate() {
                let n = fd
                    .ident
                    .as_ref()
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| i.to_string());
                self.ty(&format!("{item}.{n}"), "FIELD", &fd.ty);
            }
        }
    }
    impl<'a> Visit<'a> for W<'_> {
        fn visit_item(&mut self, it: &'a syn::Item) {
            let attrs: &[syn::Attribute] = match it {
                syn::Item::Mod(m) => &m.attrs,
                syn::Item::Fn(f) => &f.attrs,
                syn::Item::Impl(i) => &i.attrs,
                syn::Item::Struct(s) => &s.attrs,
                syn::Item::Enum(e) => &e.attrs,
                _ => &[],
            };
            if has_cfg_test(attrs) {
                return;
            }
            visit::visit_item(self, it);
        }
        fn visit_item_struct(&mut self, s: &'a syn::ItemStruct) {
            self.fields(&s.ident.to_string(), &s.fields);
        }
        fn visit_item_enum(&mut self, e: &'a syn::ItemEnum) {
            for v in &e.variants {
                self.fields(&format!("{}::{}", e.ident, v.ident), &v.fields);
            }
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            let o = match &*i.self_ty {
                syn::Type::Path(p) => p
                    .path
                    .segments
                    .last()
                    .map(|x| x.ident.to_string())
                    .unwrap_or_default(),
                t => type_str(t),
            };
            self.owner.push(o);
            visit::visit_item_impl(self, i);
            self.owner.pop();
        }
        fn visit_item_trait(&mut self, t: &'a syn::ItemTrait) {
            self.owner.push(t.ident.to_string());
            visit::visit_item_trait(self, t);
            self.owner.pop();
        }
        fn visit_signature(&mut self, sig: &'a syn::Signature) {
            self.sig(sig);
        }
    }
    let srcs = load_src();
    let mut out = BTreeMap::new();
    for s in &srcs {
        W {
            file: &s.rel,
            owner: Vec::new(),
            out: &mut out,
        }
        .visit_file(&s.file);
    }
    out
}

#[test]
fn holders_the_lexscope_types_holders_are_pinned() {
    let rows = holders_census();
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HOLDERS", "file\titem\tposition\ttype\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HOLDERS")) {
        assert_eq!(
            row.len(),
            5,
            "HOLDERS table row has {} columns, not 5: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4].clone());
    }
    let msgs = diff_rows(
        "HOLDERS",
        &got,
        &want,
        "a new holder of a lexscope type (a field, a variant field, a parameter or a return): a new copy \
         of a scope or of display text has its row here or in HOUT / HC, no third place — name the unit, \
         add the row",
        "a holder is gone: name the unit, remove the row",
    );
    finish("HOLDERS", &msgs);
}

// =====================================================================================
// HKC the key constructions (§5.2 Q-DECLKEY DK1-4b-1, DELTA16 R-H8 (d) ; widened DK1-4b-2, R-H9 note 1)
// =====================================================================================

/// HKC: the key types whose tuple constructor is a lexscope door — NewKey's field is private
/// to `key.rs` ; AtKey's (DK1-4b-1) and DeclKey's (DK1-4b-2) are `pub(super)`: the walk forms
/// its candidates and returns its found key, so their door is the whole module.
/// §5.2 Q-RTNSCOPE RS1 u9 (RS-13, DELTA20B T-1): `RtnKey`, the routine key, whose field is `pub(super)` to lexscope.
const HKC_TYPES: &[&str] = &["AtKey", "NewKey", "DeclKey", "RtnKey"];
/// HKC: the forms counted per (file, type) — `ctor` the constructor named (a call, a struct
/// literal, a pattern, a macro argument) ; `value` the type's path used as a VALUE (not called,
/// not a type, not a pattern: `.map(AtKey)`, `let mk = AtKey`) ; `alias` a `type` alias or a
/// `use .. as` rename naming the type ; `write` the key's field `.0` written (an assignment, a
/// compound assignment, `&mut k.0`, a String-mutating method on it, `write!` / `writeln!` into
/// it) through a binding the fn types as the key (§5.2 Q-DECLKEY DK1-4b-2, DELTA16 R-H9 note 1).
const HKC_FORMS: &[&str] = &["ctor", "value", "alias", "write"];
/// HKC: the String methods that mutate the key's text in place.
const HKC_MUT: &[&str] = &[
    "clear",
    "push",
    "push_str",
    "insert",
    "insert_str",
    "truncate",
    "pop",
    "remove",
    "retain",
    "drain",
    "extend",
    "replace_range",
    "split_off",
    "as_mut_str",
    "make_ascii_lowercase",
    "make_ascii_uppercase",
];

/// HKC: (file, type, form) -> how many times a lexscope file names a key type in that form
/// (HKC_FORMS) — every lexscope file read, its `#[cfg(test)]` file too, and the arguments of a
/// macro read as a comma list of expressions. A `write` is attributed to a type through the
/// binding's own spelled type: a fn / closure parameter `k: T` / `&T` / `&mut T`, a `let k: T`,
/// a `let k = T(..)`, or `self` inside `impl T` ; since §5.2 Q-DECLKEY DK1-6 `Self(..)` inside
/// the type's own impl counts as that type, and (round 2) so do `let k = Self(..)`, `k: &mut
/// Self`, `self` of a trait impl for T and `matches!`'s pattern. REVIEW-ONLY: the HKC table
/// head's NOT-PROMISED C1-C4 (an alias of `Self`, a binding whose type is not spelled, a macro
/// body, a whole-key move). Outside lexscope the
/// field is private: no row can exist there (C_AT_FROM_TEXT / C_AT_BUILT_OUTSIDE fail to
/// compile).
fn hkc_census() -> BTreeMap<String, usize> {
    let mut rows = BTreeMap::new();
    for (rel, text) in lexscope_texts() {
        let file = syn::parse_file(&text).unwrap_or_else(|e| panic!("HKC cannot parse {rel}: {e}"));
        for ((ty, form), n) in hkc_count(&file) {
            rows.insert(format!("{rel}\t{ty}\t{form}"), n);
        }
    }
    rows
}

/// HKC's count of one file: (type, form) -> uses (HKC_FORMS).
fn hkc_count(file: &syn::File) -> BTreeMap<(String, String), usize> {
    fn key_ty(t: &syn::Type) -> Option<String> {
        match t {
            syn::Type::Reference(r) => key_ty(&r.elem),
            syn::Type::Paren(p) => key_ty(&p.elem),
            syn::Type::Path(p) => p
                .path
                .segments
                .last()
                .map(|l| l.ident.to_string())
                .filter(|n| HKC_TYPES.contains(&n.as_str())),
            _ => None,
        }
    }
    fn names_key(t: &syn::Type) -> Option<String> {
        struct N(Option<String>);
        impl<'a> Visit<'a> for N {
            fn visit_path(&mut self, p: &'a syn::Path) {
                if let Some(l) = p.segments.last() {
                    let n = l.ident.to_string();
                    if HKC_TYPES.contains(&n.as_str()) && self.0.is_none() {
                        self.0 = Some(n);
                    }
                }
                visit::visit_path(self, p);
            }
        }
        let mut n = N(None);
        n.visit_type(t);
        n.0
    }
    struct C {
        n: BTreeMap<(String, String), usize>,
        /// the bindings each enclosing fn / closure types as a key: name -> type
        typed: Vec<BTreeMap<String, String>>,
        /// the key type of the enclosing `impl`, if any
        impl_ty: Vec<Option<String>>,
        /// §5.2 Q-DECLKEY DK1-6 (DELTA17 F6 (3)): the key type `Self` names in the enclosing
        /// `impl`, inherent or trait (`impl From<String> for AtKey { .. Self(s) .. }`)
        self_key: Vec<Option<String>>,
    }
    impl C {
        fn add(&mut self, ty: &str, form: &str) {
            *self
                .n
                .entry((ty.to_string(), form.to_string()))
                .or_default() += 1;
        }
        fn path(&mut self, p: &syn::Path, form: &str) {
            if let Some(l) = p.segments.last() {
                let n = l.ident.to_string();
                if HKC_TYPES.contains(&n.as_str()) {
                    self.add(&n, form);
                } else if n == "Self" && p.segments.len() == 1 {
                    // `Self(..)` / `Self { .. }` / `Self` as a value inside a key type's own impl
                    if let Some(t) = self.self_key.last().cloned().flatten() {
                        self.add(&t, form);
                    }
                }
            }
        }
        /// round 2: `Self` (`&Self`, `&mut Self`) inside a key type's own impl is that type
        fn self_named(&self, t: &syn::Type) -> Option<String> {
            match t {
                syn::Type::Reference(r) => self.self_named(&r.elem),
                syn::Type::Paren(p) => self.self_named(&p.elem),
                syn::Type::Path(p) if p.qself.is_none() && p.path.is_ident("Self") => {
                    self.self_key.last().cloned().flatten()
                }
                _ => None,
            }
        }
        fn bind_pat(&mut self, p: &Pat, ty: Option<String>) {
            let (pat, ty) = match p {
                Pat::Type(pt) => (
                    &*pt.pat,
                    key_ty(&pt.ty).or_else(|| self.self_named(&pt.ty)).or(ty),
                ),
                other => (other, ty),
            };
            if let (Pat::Ident(pi), Some(t)) = (pat, ty) {
                if let Some(m) = self.typed.last_mut() {
                    m.insert(pi.ident.to_string(), t);
                }
            }
        }
        /// the key type of `<base>.0` when `e` is that field of a typed binding
        fn field0(&self, e: &Expr) -> Option<String> {
            let Expr::Field(f) = e else {
                return None;
            };
            if !matches!(&f.member, syn::Member::Unnamed(i) if i.index == 0) {
                return None;
            }
            let base = single_path(&f.base)?;
            if base == "self" {
                return self.impl_ty.last().cloned().flatten();
            }
            self.typed.iter().rev().find_map(|m| m.get(&base).cloned())
        }
        fn write(&mut self, e: &Expr) {
            if let Some(t) = self.field0(e) {
                self.add(&t, "write");
            }
        }
    }
    impl<'a> Visit<'a> for C {
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            // round 2: `self.0` is the key type's field in a trait impl as in an inherent one
            self.impl_ty.push(key_ty(&i.self_ty));
            self.self_key.push(key_ty(&i.self_ty));
            visit::visit_item_impl(self, i);
            self.self_key.pop();
            self.impl_ty.pop();
        }
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.typed.push(BTreeMap::new());
            for a in &f.sig.inputs {
                if let syn::FnArg::Typed(pt) = a {
                    self.bind_pat(&Pat::Type(pt.clone()), None);
                }
            }
            visit::visit_item_fn(self, f);
            self.typed.pop();
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.typed.push(BTreeMap::new());
            for a in &f.sig.inputs {
                if let syn::FnArg::Typed(pt) = a {
                    self.bind_pat(&Pat::Type(pt.clone()), None);
                }
            }
            visit::visit_impl_item_fn(self, f);
            self.typed.pop();
        }
        fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) {
            self.typed.push(BTreeMap::new());
            for p in &c.inputs {
                self.bind_pat(p, None);
            }
            visit::visit_expr_closure(self, c);
            self.typed.pop();
        }
        fn visit_local(&mut self, l: &'a syn::Local) {
            let self_key = self.self_key.last().cloned().flatten();
            let from_init = l.init.as_ref().and_then(|i| match &*i.expr {
                Expr::Call(c) => match &*c.func {
                    Expr::Path(p) => p
                        .path
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .and_then(|n| {
                            if HKC_TYPES.contains(&n.as_str()) {
                                Some(n)
                            } else if n == "Self" && p.path.segments.len() == 1 {
                                // round 2: `let mut k = Self(..)` in a key type's impl
                                self_key.clone()
                            } else {
                                None
                            }
                        }),
                    _ => None,
                },
                _ => None,
            });
            self.bind_pat(&l.pat, from_init);
            visit::visit_local(self, l);
        }
        fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
            if let Expr::Path(p) = &*c.func {
                self.path(&p.path, "ctor");
                // the constructor's own path is not a value use
                for a in &c.args {
                    self.visit_expr(a);
                }
                return;
            }
            visit::visit_expr_call(self, c);
        }
        fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
            self.path(&p.path, "value");
            visit::visit_expr_path(self, p);
        }
        fn visit_expr_struct(&mut self, s: &'a syn::ExprStruct) {
            self.path(&s.path, "ctor");
            visit::visit_expr_struct(self, s);
        }
        fn visit_pat_tuple_struct(&mut self, p: &'a syn::PatTupleStruct) {
            self.path(&p.path, "ctor");
            visit::visit_pat_tuple_struct(self, p);
        }
        fn visit_pat_struct(&mut self, p: &'a syn::PatStruct) {
            self.path(&p.path, "ctor");
            visit::visit_pat_struct(self, p);
        }
        fn visit_item_type(&mut self, t: &'a syn::ItemType) {
            if let Some(n) = names_key(&t.ty) {
                self.add(&n, "alias");
            }
            visit::visit_item_type(self, t);
        }
        fn visit_use_rename(&mut self, r: &'a syn::UseRename) {
            let n = r.ident.to_string();
            if HKC_TYPES.contains(&n.as_str()) {
                self.add(&n, "alias");
            }
            visit::visit_use_rename(self, r);
        }
        fn visit_expr_assign(&mut self, a: &'a syn::ExprAssign) {
            self.write(&a.left);
            visit::visit_expr_assign(self, a);
        }
        fn visit_expr_binary(&mut self, b: &'a syn::ExprBinary) {
            if matches!(
                b.op,
                syn::BinOp::AddAssign(_)
                    | syn::BinOp::SubAssign(_)
                    | syn::BinOp::MulAssign(_)
                    | syn::BinOp::DivAssign(_)
                    | syn::BinOp::RemAssign(_)
                    | syn::BinOp::BitXorAssign(_)
                    | syn::BinOp::BitAndAssign(_)
                    | syn::BinOp::BitOrAssign(_)
                    | syn::BinOp::ShlAssign(_)
                    | syn::BinOp::ShrAssign(_)
            ) {
                self.write(&b.left);
            }
            visit::visit_expr_binary(self, b);
        }
        fn visit_expr_reference(&mut self, r: &'a syn::ExprReference) {
            if r.mutability.is_some() {
                self.write(&r.expr);
            }
            visit::visit_expr_reference(self, r);
        }
        fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
            if HKC_MUT.contains(&m.method.to_string().as_str()) {
                self.write(&m.receiver);
            }
            visit::visit_expr_method_call(self, m);
        }
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            if let Ok(args) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
                let wr = m
                    .path
                    .segments
                    .last()
                    .is_some_and(|l| l.ident == "write" || l.ident == "writeln");
                if wr {
                    if let Some(first) = args.first() {
                        self.write(first);
                    }
                }
                for a in &args {
                    self.visit_expr(a);
                }
            } else if let Ok((e, pat, guard)) = m.parse_body_with(matches_parts) {
                // round 2: `matches!(e, pat if guard)` — its pattern (a constructor) and guard
                self.visit_expr(&e);
                self.visit_pat(&pat);
                if let Some(g) = guard {
                    self.visit_expr(&g);
                }
            }
        }
    }
    let mut c = C {
        n: BTreeMap::new(),
        typed: vec![BTreeMap::new()],
        impl_ty: Vec::new(),
        self_key: Vec::new(),
    };
    c.visit_file(file);
    c.n
}

/// HKC_COUNTS: per form, per type (every listed type and form printed, zeros too).
fn hkc_counts(rows: &BTreeMap<String, usize>) -> String {
    let mut out = Vec::new();
    for form in HKC_FORMS {
        let mut per_ty: BTreeMap<&str, usize> = HKC_TYPES.iter().map(|t| (*t, 0)).collect();
        for (k, n) in rows {
            let mut cols = k.split('\t').skip(1);
            let (ty, f) = (cols.next().expect("type"), cols.next().expect("form"));
            if f == *form {
                *per_ty.get_mut(ty).expect("a listed type") += n;
            }
        }
        let tys: Vec<String> = per_ty.iter().map(|(t, n)| format!("{t}={n}")).collect();
        out.push(format!("{form}[{}]", tys.join(" ")));
    }
    out.join(" ")
}

#[test]
fn hkc_the_key_constructions_are_pinned() {
    // the census on a fixture: a call, a struct literal, a tuple-struct pattern, a macro
    // argument ; not the definition, not a type position, not `AtKey::new()`, not a path that
    // only ends in a longer name
    let fx = syn::parse_file(
        "struct AtKey(pub(super) String); fn f(k: &AtKey) -> AtKey { let a = AtKey(String::new()); \
         let b = NewKey { 0: s }; let AtKey(t) = a; g(vec![AtKey(x)]); m::AtKeyish(1); AtKey::new(); b }",
    )
    .expect("HKC fixture");
    let shown = |n: BTreeMap<(String, String), usize>| {
        n.iter()
            .map(|((t, f), c)| format!("{t}:{f}={c}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(shown(hkc_count(&fx)), ["AtKey:ctor=3", "NewKey:ctor=1"]);
    // DK1-4b-2 (R-H9 note 1): the six shapes the constructor count was blind to, and the walk's
    // own scratch writes ; an untyped `.0` write and a non-key `.0` are not counted
    let fx = syn::parse_file(
        "fn a(v: Vec<String>) -> Vec<AtKey> { v.into_iter().map(AtKey).collect() } \
         fn b(s: String) -> AtKey { let mk = AtKey; mk(s) } \
         fn c(k: &mut AtKey, s: String) { k.0 = s; } \
         type HkcK = AtKey; \
         fn d(s: String) -> AtKey { use super::AtKey as Hk; Hk(s) } \
         fn e(v: Option<String>) -> Option<DeclKey> { v.map(DeclKey) } \
         fn w(mut key: AtKey, x: &mut Shown, u: &mut Other) { key.0.clear(); key.0.push_str(n); \
         let _ = write!(key.0, \"{p}.{n}\"); x.0.clear(); u.0 = s; let mut j = AtKey(String::new()); \
         j.0 += \"x\"; std::mem::swap(&mut j.0, &mut t); } \
         impl DeclKey { fn z(&mut self) { self.0.clear(); } } \
         impl Keyed { fn y(&mut self) { self.0.clear(); } }",
    )
    .expect("HKC fixture 2");
    assert_eq!(
        shown(hkc_count(&fx)),
        [
            "AtKey:alias=2",
            "AtKey:ctor=1",
            "AtKey:value=2",
            "AtKey:write=6",
            "DeclKey:value=1",
            "DeclKey:write=1"
        ]
    );
    // §5.2 Q-RTNSCOPE RS1: `RtnKey`, one of HKC_TYPES — a call of its tuple constructor counts as `ctor`
    let fx =
        syn::parse_file("fn r(s: String) -> RtnKey { RtnKey(s) }").expect("HKC fixture RtnKey");
    assert_eq!(
        shown(hkc_count(&fx)),
        ["RtnKey:ctor=1"],
        "HKC FIXTURE: RtnKey"
    );
    // DK1-6 (DELTA17 F6 (3)): `Self` inside a key type's own impl, inherent or trait, is that
    // type (a call, a struct literal, a pattern, a value) ; `Self::new()` and `Self` of a non-key
    // impl are not counted
    let fx = syn::parse_file(
        "impl AtKey { fn a(s: String) -> Self { Self(s) } fn b(&self) -> bool { let Self(t) = self; t.is_empty() } \
         fn c() -> Self { Self::new() } } \
         impl From<String> for DeclKey { fn from(s: String) -> Self { Self { 0: s } } } \
         impl NewKey { fn d(v: Vec<String>) -> Vec<Self> { v.into_iter().map(Self).collect() } } \
         impl Keyed { fn e() -> Self { Self(Vec::new()) } }",
    )
    .expect("HKC fixture 3");
    assert_eq!(
        shown(hkc_count(&fx)),
        ["AtKey:ctor=2", "DeclKey:ctor=1", "NewKey:value=1"]
    );
    // DK1-6 round 2: `.0` writes inside a key type's own impl through a `Self`-typed local, a
    // `&mut Self` parameter and `&mut self` of a trait impl ; `Self(..)` as `matches!`'s pattern
    let fx = syn::parse_file(
        "impl AtKey { fn a(p: &str) -> Self { let mut key = Self(String::new()); key.0.push_str(p); key } \
         fn b(key: &mut Self, s: &str) { key.0.push_str(s); } } \
         impl Extend<char> for NewKey { fn extend<I>(&mut self, i: I) { self.0.extend(i); } } \
         impl DeclKey { fn c(k: &Self) -> bool { matches!(k, Self(t) if !t.is_empty()) } }",
    )
    .expect("HKC fixture 4");
    assert_eq!(
        shown(hkc_count(&fx)),
        [
            "AtKey:ctor=1",
            "AtKey:write=2",
            "DeclKey:ctor=1",
            "NewKey:write=1"
        ]
    );
    let rows = hkc_census();
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HKC", "file\ttype\tform\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HKC")) {
        assert_eq!(
            row.len(),
            4,
            "HKC table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    let mut msgs = diff_rows(
        "HKC",
        &got,
        &want,
        "a new construction, value use, alias or field write of a key type in lexscope (the \
         constructor door is the module, not one file): a key formed from text is P23's — name the \
         unit, read where the text comes from, add the row",
        "a key construction is gone: name the unit, remove the row",
    );
    let counts = hkc_counts(&rows);
    if counts != tables::get("HKC_COUNTS") {
        msgs.push(format!(
            "HKC COUNTS table [{}] now [{counts}]",
            tables::get("HKC_COUNTS")
        ));
    }
    finish("HKC", &msgs);
}

// =====================================================================================
// §5.2 Q-DECLKEY DK4 — the row's end, stated and planted (DELTA19 H4 (3) (4), R-K18 N1,
// R-K20 / R-K21 D8): HSHOW, HCALL, HKT + ZN
// =====================================================================================

/// The calls of `entries` OUTSIDE lexscope by (file, fn, entry) with a count (watched_calls'
/// walker: a method call, a path call whose callee's last segment is the entry, and the entry named
/// as a value, each count 1 ; a macro's arguments are read as a comma list of expressions, else
/// its first expression only (mac_exprs) ; not read: HKI's K1-K4 and the shapes each table's head
/// lists after them).
fn outside_calls(entries: &[&str]) -> BTreeMap<String, usize> {
    let watch: Vec<String> = entries.iter().map(|e| e.to_string()).collect();
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (file, qual, callee, _, _) in watched_calls(&watch) {
        if in_lexscope(&file) {
            continue;
        }
        *rows.entry(format!("{file}\t{qual}\t{callee}")).or_default() += 1;
    }
    rows
}

/// One watched-call table: `rows` against the section `name` (file, fn, entry, count) and its
/// `<name>_COUNTS` line ; a GONE row is STALE.
fn outside_calls_check(
    name: &str,
    entries: &[&str],
    rows: &BTreeMap<String, usize>,
    new_row: &str,
) -> Vec<String> {
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump(name, "file\tfn\tentry\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get(name)) {
        assert_eq!(
            row.len(),
            4,
            "{name} table row has {} columns, not 4: {row:?}",
            row.len()
        );
        want.insert(row[..3].join("\t"), row[3].clone());
    }
    let mut msgs = diff_rows(
        name,
        &got,
        &want,
        new_row,
        "STALE: a row with no site — name the unit that removed the call, remove the row",
    );
    let counts = format!(
        "entries={} sites={}",
        entries.len(),
        rows.values().sum::<usize>()
    );
    let want_counts = tables::get(&format!("{name}_COUNTS"));
    if counts != want_counts {
        msgs.push(format!(
            "{name} COUNTS table [{want_counts}] now [{counts}]"
        ));
    }
    msgs.extend(entries_are_fns(name, entries));
    msgs
}

/// §5.2 Q-DECLKEY DK4 round 2 (R1): every watched entry is the name of a fn of crates/elaborate/src
/// (an item fn, a method or a trait fn with that ident), so an entry renamed or misspelt fails by
/// name instead of comparing an empty census with an empty table (`hit_clk_refused` has 0 rows).
fn entries_are_fns(name: &str, entries: &[&str]) -> Vec<String> {
    struct Sigs(BTreeSet<String>);
    impl<'a> Visit<'a> for Sigs {
        fn visit_signature(&mut self, s: &'a syn::Signature) {
            self.0.insert(s.ident.to_string());
        }
    }
    let mut v = Sigs(BTreeSet::new());
    for s in load_src() {
        v.visit_file(&s.file);
    }
    entries
        .iter()
        .filter(|e| !v.0.contains(**e))
        .map(|e| {
            format!(
                "{name} ENTRY NOT A FN  {e} — no fn of crates/elaborate/src has that name: the table \
                 watches nothing for it (renamed? rename the entry with its unit)"
            )
        })
        .collect()
}

/// HSHOW's entries: the two lexscope fns that make display text of a key or of a name in the
/// current scope (`key_show(&NewKey)`, `Scopes::show_miss(&str)`, each returning a `Shown`).
const HSHOW_ENTRIES: &[&str] = &["key_show", "show_miss"];

#[test]
fn hshow_the_display_sites_are_pinned() {
    // §5.2 Q-DECLKEY DK4 (DELTA19 H4 (4), DELTA14 DK4 "key_show's sites re-read as one table"):
    // every call of key_show / show_miss outside lexscope by (file, fn, entry) with a count. HOUT
    // pins the ones handed to `scope_out` (its ARG column) ; a call whose Shown goes elsewhere is
    // no HOUT row, so this table holds every site, wherever the Shown goes.
    let rows = outside_calls(HSHOW_ENTRIES);
    let msgs = outside_calls_check(
        "HSHOW",
        HSHOW_ENTRIES,
        &rows,
        "a new site of key_show / show_miss outside lexscope (display text of a key or of a name in \
         the current scope): name the unit, read where the Shown goes (HOUT pins `scope_out`'s), add \
         the row",
    );
    finish("HSHOW", &msgs);
}

/// HCALL's entries: `hit_clk_refused` (held.rs, a lane the walk entry walk_from_net_or_refused_clk
/// calls from lexscope ; R-K18 N1), `snapshot` (lexscope's whole-store copy of a Keyed /
/// KeyedSet ; R-K20 / R-K21 D8) and, since round 2 (B2), bound/undo.rs's wrappers of eight such
/// copies, `side_snapshot` and its put-back `side_restore` (one caller each).
const HCALL_ENTRIES: &[&str] = &[
    "hit_clk_refused",
    "snapshot",
    "side_snapshot",
    "side_restore",
];

#[test]
fn hcall_the_watched_outside_callers_are_pinned() {
    // §5.2 Q-DECLKEY DK4 (R-K18 N1 ; R-K20 / R-K21 D8): the callers OUTSIDE lexscope of fns whose
    // callers no other table names, by (file, fn, entry) with a count, the HKI form —
    // hit_clk_refused has none (its one caller is lexscope/walk.rs, SURF_OUTCALL's row ; bound_home's
    // READ_LANES does not list it), snapshot has bound/undo.rs side_snapshot's eight and
    // frames_static_init.rs's fixpoint, side_snapshot / side_restore (round 2) instance_array.rs's
    // prepass, one each. A new caller of any fails by name (NP19-8 closed) ; an entry that names
    // no fn of the crate fails `HCALL ENTRY NOT A FN`.
    let rows = outside_calls(HCALL_ENTRIES);
    let msgs = outside_calls_check(
        "HCALL",
        HCALL_ENTRIES,
        &rows,
        "a new caller outside lexscope of hit_clk_refused (a refused clocking alias asked outside the \
         walk), of snapshot (a whole-store copy outside undo / the fixpoint) or of side_snapshot / \
         side_restore (eight stores copied / put back whole outside the instance-array prepass): name \
         the unit, read why it needs the call, add the row",
    );
    finish("HCALL", &msgs);
}

/// HKT's types: the key types (NewKey, AtKey, DeclKey) and the stores (Keyed, KeyedSet) of
/// lexscope/key.rs. (`SlotKey` left at DK1-2d ; DK2's form (c) has no `Hit` type, R-K12.)
const HKT_TYPES: &[&str] = &["NewKey", "AtKey", "DeclKey", "Keyed", "KeyedSet"];

/// A visibility as written: `pub`, `pub(crate)`, `pub(super)`, `pub(in ..)`, `priv`.
fn vis_str(v: &syn::Visibility) -> String {
    match v {
        syn::Visibility::Public(_) => "pub".into(),
        syn::Visibility::Restricted(r) => {
            let p: Vec<String> = r
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            if r.in_token.is_some() {
                format!("pub(in {})", p.join("::"))
            } else {
                format!("pub({})", p.join("::"))
            }
        }
        syn::Visibility::Inherited => "priv".into(),
    }
}

/// A struct's attributes but its doc lines, each `path` or `path(tokens)`, `;`-joined (`-` none).
fn attrs_str(attrs: &[syn::Attribute]) -> String {
    let v: Vec<String> = attrs
        .iter()
        .filter(|a| !a.path().is_ident("doc"))
        .map(|a| {
            let p: Vec<String> = a
                .path()
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            match &a.meta {
                syn::Meta::List(l) => format!(
                    "{}({})",
                    p.join("::"),
                    l.tokens.to_string().replace(' ', "")
                ),
                // round 2 (R2): `#[must_use = ".."]` is not `#[must_use]`
                syn::Meta::NameValue(nv) => format!("{}={}", p.join("::"), tx(&nv.value)),
                syn::Meta::Path(_) => p.join("::"),
            }
        })
        .collect();
    if v.is_empty() {
        "-".into()
    } else {
        v.join(";")
    }
}

/// A generics list as written and its where clause: (`<'a, V: Default = String, const N: usize>`,
/// ` where V: Sized`), each `` when none. Bounds and defaults are type_str's reading: a bound's
/// associated-type, const and `Fn(..)` arguments and a lifetime's own bounds are not in the text.
fn generics_text(g: &syn::Generics) -> (String, String) {
    let bound = |b: &syn::TypeParamBound| match b {
        syn::TypeParamBound::Trait(t) => format!(
            "{}{}",
            if matches!(t.modifier, syn::TraitBoundModifier::Maybe(_)) {
                "?"
            } else {
                ""
            },
            syn_path_text(&t.path)
        ),
        syn::TypeParamBound::Lifetime(l) => format!("'{}", l.ident),
        _ => "?".into(),
    };
    let bounds = |v: &Punctuated<syn::TypeParamBound, Token![+]>| {
        v.iter().map(bound).collect::<Vec<_>>().join(" + ")
    };
    let ps: Vec<String> = g
        .params
        .iter()
        .map(|p| match p {
            syn::GenericParam::Lifetime(l) => format!("'{}", l.lifetime.ident),
            syn::GenericParam::Type(t) => {
                let mut s = t.ident.to_string();
                if !t.bounds.is_empty() {
                    write!(s, ": {}", bounds(&t.bounds)).expect("write");
                }
                if let Some(d) = &t.default {
                    write!(s, " = {}", type_str(d)).expect("write");
                }
                s
            }
            syn::GenericParam::Const(c) => format!("const {}: {}", c.ident, type_str(&c.ty)),
        })
        .collect();
    let wh: Vec<String> = g
        .where_clause
        .iter()
        .flat_map(|w| w.predicates.iter())
        .map(|p| match p {
            syn::WherePredicate::Type(t) => {
                format!("{}: {}", type_str(&t.bounded_ty), bounds(&t.bounds))
            }
            _ => "?".into(),
        })
        .collect();
    let wrap = |open: &str, v: &[String], close: &str| {
        if v.is_empty() {
            String::new()
        } else {
            format!("{open}{}{close}", v.join(", "))
        }
    };
    (wrap("<", &ps, ">"), wrap(" where ", &wh, ""))
}

/// A path as type_str reads it (each segment's angle-bracketed type and lifetime arguments kept).
fn syn_path_text(p: &syn::Path) -> String {
    type_str(&syn::Type::Path(syn::TypePath {
        qself: None,
        path: p.clone(),
    }))
}

/// Round 2 (R2): a second item under one HKT key (a second `zn!` line for a type, a second struct
/// of a key type's name in the file) keeps both texts, marked, so the row moves.
fn put_once(out: &mut BTreeMap<String, String>, k: String, v: String) {
    if let Some(prev) = out.insert(k.clone(), v.clone()) {
        out.insert(k, format!("{prev} DUPLICATE {v}"));
    }
}

/// HKT's census of one file, every item (round 2, B1: a `mod`'s, a `const _: () = { .. }` block's
/// and a fn body's too): each struct of HKT_TYPES in lexscope by (file, `type:<T>`) -> (vis,
/// fields, attrs, generics) ; each `impl <Trait> for <T>` (or `for &<T>`, round 2) with T one of
/// HKT_TYPES by (file, `impl:<Trait> for <T>`) -> (count, each impl's header with its generics,
/// self type and where clause) ; each `zn!(<type>: <traits>)` of lexscope by (file, `zn:<type>`)
/// -> its trait list.
fn hkt_file(rel: &str, file: &syn::File, out: &mut BTreeMap<String, String>, lex: bool) {
    let mut v = HktV { rel, out, lex };
    v.visit_file(file);
}

struct HktV<'o> {
    rel: &'o str,
    out: &'o mut BTreeMap<String, String>,
    lex: bool,
}

impl<'a> Visit<'a> for HktV<'_> {
    fn visit_item(&mut self, it: &'a syn::Item) {
        match it {
            syn::Item::Struct(s) => self.strukt(s),
            syn::Item::Impl(i) => self.imp(i),
            syn::Item::Macro(m) => self.zn(&m.mac),
            _ => {}
        }
        // round 2 (B1): the items inside this one (a `mod`, a const block, a fn body, an impl's fns)
        visit::visit_item(self, it);
    }
    fn visit_stmt_macro(&mut self, m: &'a syn::StmtMacro) {
        self.zn(&m.mac);
    }
}

impl HktV<'_> {
    fn strukt(&mut self, s: &syn::ItemStruct) {
        if !self.lex || !HKT_TYPES.contains(&s.ident.to_string().as_str()) {
            return;
        }
        let fields: Vec<String> = s
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let n = f
                    .ident
                    .as_ref()
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| i.to_string());
                format!("{n}:{} {}", vis_str(&f.vis), type_str(&f.ty))
            })
            .collect();
        let (params, wh) = generics_text(&s.generics);
        let g = format!("{params}{wh}");
        put_once(
            self.out,
            format!("{}\ttype:{}", self.rel, s.ident),
            format!(
                "{}\t{}\t{}\t{}",
                vis_str(&s.vis),
                if fields.is_empty() {
                    "-".to_string()
                } else {
                    fields.join(";")
                },
                attrs_str(&s.attrs),
                if g.is_empty() { "-" } else { g.as_str() }
            ),
        );
    }

    fn imp(&mut self, i: &syn::ItemImpl) {
        let Some((_, tr, _)) = &i.trait_ else {
            return;
        };
        let mut ty = &*i.self_ty;
        let mut refs = String::new();
        // round 2 (B1): `impl .. for &Keyed<V>` is an impl for the type it refers to
        while let syn::Type::Reference(r) = ty {
            refs.push('&');
            ty = &r.elem;
        }
        let syn::Type::Path(p) = ty else {
            return;
        };
        let Some(last) = p.path.segments.last() else {
            return;
        };
        let t = last.ident.to_string();
        if !HKT_TYPES.contains(&t.as_str()) {
            return;
        }
        let trs = syn_path_text(tr);
        let (params, wh) = generics_text(&i.generics);
        let hdr = format!("impl{params} {trs} for {}{wh}", type_str(&i.self_ty));
        let k = format!("{}\timpl:{trs} for {refs}{t}", self.rel);
        let (n, hs) = match self.out.get(&k).and_then(|v| v.split_once('\t')) {
            Some((n, h)) => (n.parse::<usize>().unwrap_or(0), format!("{h};")),
            None => (0, String::new()),
        };
        self.out.insert(k, format!("{}\t{hs}{hdr}", n + 1));
    }

    fn zn(&mut self, mac: &syn::Macro) {
        if !self.lex || !mac.path.is_ident("zn") {
            return;
        }
        // the type ends at the first lone `:` (a path's `::` is two)
        let ts: Vec<char> = mac.tokens.to_string().replace(' ', "").chars().collect();
        let cut = (0..ts.len())
            .find(|&i| ts[i] == ':' && ts.get(i + 1) != Some(&':') && (i == 0 || ts[i - 1] != ':'))
            .unwrap_or(ts.len());
        let ty: String = ts[..cut].iter().collect();
        let traits: String = ts.get(cut + 1..).unwrap_or(&[]).iter().collect();
        put_once(self.out, format!("{}\tzn:{ty}", self.rel), traits);
    }
}

#[test]
fn hkt_reader_reads_its_fixture() {
    // §5.2 Q-DECLKEY DK4 round 2 (B1, R2): HKT's reader on one fixture holding every shape round 2
    // made it read — an impl in a `mod`, in a `const _` block and in a fn body ; a reference self
    // type ; generics, bounds, a default, a where clause and a trait's arguments ; `#[must_use =
    // ".."]` ; a second `zn!` line for one type. (A rule switched off fails here by name.)
    let mut fx = BTreeMap::new();
    let f: syn::File = syn::parse_str(
        "#[must_use = \"k\"] #[derive(Clone)] pub(crate) struct AtKey(pub(super) String);\n\
         pub(crate) struct Keyed<V = String>(BTreeMap<String, V>) where V: Sized;\n\
         impl std::ops::Deref for AtKey { type Target = str; fn deref(&self) -> &str { &self.0 } }\n\
         impl<V: Default> Default for Keyed<V> where V: Clone { fn default() -> Self { todo!() } }\n\
         impl<V> From<Vec<V>> for Keyed<V> { fn from(v: Vec<V>) -> Self { todo!() } }\n\
         impl<'a, V> IntoIterator for &'a Keyed<V> { }\n\
         mod m { impl Clone for super::KeyedSet { } }\n\
         const _: () = { impl core::fmt::Debug for NewKey { } };\n\
         fn f() { impl PartialEq for DeclKey { } }\n\
         zn!(Keyed<()>: Clone, core::hash::Hash);\n\
         zn!(Keyed<()>: Clone);",
    )
    .expect("HKT fixture");
    hkt_file("fx.rs", &f, &mut fx, true);
    assert_eq!(
        fx.into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>(),
        vec![
            "fx.rs\timpl:Clone for KeyedSet=1\timpl Clone for super::KeyedSet".to_string(),
            "fx.rs\timpl:Default for Keyed=1\timpl<V: Default> Default for Keyed<V> where V: Clone"
                .to_string(),
            "fx.rs\timpl:From<Vec<V>> for Keyed=1\timpl<V> From<Vec<V>> for Keyed<V>".to_string(),
            "fx.rs\timpl:IntoIterator for &Keyed=1\timpl<'a, V> IntoIterator for &Keyed<V>"
                .to_string(),
            "fx.rs\timpl:PartialEq for DeclKey=1\timpl PartialEq for DeclKey".to_string(),
            "fx.rs\timpl:core::fmt::Debug for NewKey=1\timpl core::fmt::Debug for NewKey".to_string(),
            "fx.rs\timpl:std::ops::Deref for AtKey=1\timpl std::ops::Deref for AtKey".to_string(),
            "fx.rs\ttype:AtKey=pub(crate)\t0:pub(super) String\tmust_use=\"k\";derive(Clone)\t-"
                .to_string(),
            "fx.rs\ttype:Keyed=pub(crate)\t0:priv BTreeMap<String, V>\t-\t<V = String> where V: Sized"
                .to_string(),
            "fx.rs\tzn:Keyed<()>=Clone,core::hash::Hash DUPLICATE Clone".to_string(),
        ],
        "HKT's reader on its fixture"
    );
}

#[test]
fn hkt_the_key_types_and_zn_lines_are_pinned() {
    // §5.2 Q-DECLKEY DK4 (DELTA19 H4 (3) ; PLAN8 H2 (d) HT, (e) ZN): the key types and stores of
    // lexscope/key.rs by their shape — visibility, each field's visibility and type, the attributes
    // (derives and `must_use`, a name-value one with its value), the generics and where clause —
    // every trait impl for one of them (or for a reference to one) in the crate with its header,
    // wherever the impl stands (round 2: in a `mod`, a const block, a fn body), and every `zn!` line
    // of lexscope with its trait list. A field, a derive, an attribute, a bound, a trait impl gained
    // or lost, a ZN line that names one trait fewer, or a second ZN line for one type, fails by name
    // (HKT's head lists what it does not read). A pub(crate) constructor is a SURF_ROWS row
    // (HT-SURF), a construction an HKC row. The reader's fixture: hkt_reader_reads_its_fixture.
    let mut rows = BTreeMap::new();
    for s in load_src() {
        hkt_file(&s.rel, &s.file, &mut rows, in_lexscope(&s.rel));
    }
    let dumped: Vec<String> = rows.iter().map(|(k, v)| format!("{k}\t{v}")).collect();
    dump("HKT", "file\tthing\tvalue", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HKT")) {
        assert!(
            row.len() >= 3,
            "HKT table row has {} columns, fewer than 3: {row:?}",
            row.len()
        );
        want.insert(row[..2].join("\t"), row[2..].join("\t"));
    }
    let mut msgs = diff_rows(
        "HKT",
        &rows,
        &want,
        "a key type's or store's field, attribute or trait impl, or a ZN line, is new: a key type \
         that gains a field, a derive or a trait is a new door of the module — name the unit, add the row",
        "STALE: a key type's, a store's or a ZN line's row has no item — name the unit, remove the row",
    );
    let n = |p: &str| {
        rows.keys()
            .filter(|k| k.split('\t').nth(1).is_some_and(|t| t.starts_with(p)))
            .count()
    };
    let counts = format!("types={} impls={} zn={}", n("type:"), n("impl:"), n("zn:"));
    if counts != tables::get("HKT_COUNTS") {
        msgs.push(format!(
            "HKT COUNTS table [{}] now [{counts}]",
            tables::get("HKT_COUNTS")
        ));
    }
    finish("HKT", &msgs);
}

mod tables {
    //! The tables live in ONE data file beside this test, `scope_home.tables` (moved out of
    //! this file in LS1 part 2, when it passed ~4500 lines): a section per table, read through
    //! the role file (`pinform::routed`: an owned pin is the parent's copy under the gate, a
    //! rule input this commit's).

    /// The section `name`, its `#` note lines left out.
    pub fn get(name: &str) -> String {
        let open = format!("== {name}");
        let mut lines = super::pinform::routed("scope_home.tables", name, "scope_home")
            .lines()
            .skip_while(|l| l.trim_end() != open);
        assert!(
            lines.next().is_some(),
            "scope_home.tables has no section `{name}`"
        );
        lines
            .take_while(|l| !l.starts_with("== "))
            .filter(|l| !l.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string()
    }
}

/// RS-8's fixture (§5.2 Q-RTNSCOPE RS1): string_keyed takes a map / set keyed by a KEY_RECORDS type as String-keyed, by the
/// exact name only, through Option as for String.
#[test]
fn hs_key_record_fixture() {
    let ty = |s: &str| syn::parse_str::<syn::Type>(s).unwrap();
    for s in [
        "BTreeMap<RtnKey, u32>",
        "BTreeSet<RtnKey>",
        "Option<BTreeMap<RtnKey, u32>>",
    ] {
        assert!(string_keyed(&ty(s)), "{s} is a key-record-keyed store");
    }
    for s in [
        "BTreeMap<u32, RtnKey>",
        "Vec<RtnKey>",
        "BTreeMap<RtnKeyX, u32>",
    ] {
        assert!(!string_keyed(&ty(s)), "{s} is not");
    }
}

// =====================================================================================
// §5.2 Q-RTNSCOPE RS1 u9 (RS-13, DELTA21F F5.2, DELTA21G G5.4): the row's end, tests only —
// HRK (the callers of every routine-key entry, its entry set derived, the unwalked rows that
// may only fall), HTWO (the two-form holders and the producers of each form), HWRAP (a
// crate-visible lexscope fn that wraps a listed callee is listed or names the table that
// pins its callers)
// =====================================================================================

/// HRK: the one fn OUTSIDE lexscope whose callers HRK pins by name, with its reason — the text
/// head of the default-argument scope (DELTA20B:214: it takes b5 after the `is_default` test
/// and calls the keyed head ; its callers are HRK's `unwalked` rows).
const HRK_NAMED: &[(&str, &str)] = &[(
    "with_default_arg_scope",
    "the text head of the default-argument scope (b5 after the is_default test, DELTA20B:214)",
)];

/// HRK: the entries whose callers hand a call SPELLING to a routine-key holder without the scope
/// walk (b5 and its index ; the text head) — their sites may only fall (HRK_UNWALKED).
const HRK_UNWALKED: &[&str] = &[
    "rtn_key_unwalked",
    "rtn_key_unwalked_owned",
    "with_default_arg_scope",
    "get_unwalked",
];

/// Does a signature (a parameter or the return) name `RtnKey`?
fn sig_names_rtn_key(sig: &syn::Signature) -> bool {
    struct V(bool);
    impl<'a> Visit<'a> for V {
        fn visit_path_segment(&mut self, s: &'a syn::PathSegment) {
            if s.ident == "RtnKey" {
                self.0 = true;
            }
            visit::visit_path_segment(self, s);
        }
    }
    let mut v = V(false);
    for a in &sig.inputs {
        if let syn::FnArg::Typed(t) = a {
            v.visit_type(&t.ty);
        }
    }
    if let syn::ReturnType::Type(_, t) = &sig.output {
        v.visit_type(t);
    }
    v.0
}

/// HRK's entry set (DELTA21F F2.2 R-C), derived from lexscope's texts: every `pub` / `pub(crate)`
/// fn of lexscope/rtn.rs, and every `pub` / `pub(crate)` fn of another lexscope file whose
/// signature names `RtnKey` (carried_params' form) ; an associated fn with no receiver is
/// `Type::fn` (its callers are path calls) ; tests.rs and `#[cfg(test)]` items out.
fn hrk_entries_of(texts: &[(String, String)]) -> BTreeSet<String> {
    struct V<'o> {
        rtn: bool,
        self_ty: Option<String>,
        out: &'o mut BTreeSet<String>,
    }
    impl V<'_> {
        fn sig(
            &mut self,
            vis: &syn::Visibility,
            attrs: &[syn::Attribute],
            sig: &syn::Signature,
            in_impl: bool,
        ) {
            let v = vis_str(vis);
            if has_cfg_test(attrs) || (v != "pub" && v != "pub(crate)") {
                return;
            }
            if !self.rtn && !sig_names_rtn_key(sig) {
                return;
            }
            let recv = sig
                .inputs
                .iter()
                .any(|a| matches!(a, syn::FnArg::Receiver(_)));
            let name = sig.ident.to_string();
            let entry = match &self.self_ty {
                Some(t) if in_impl && !recv => format!("{t}::{name}"),
                _ => name,
            };
            self.out.insert(entry);
        }
    }
    impl<'a> Visit<'a> for V<'_> {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.sig(&f.vis, &f.attrs, &f.sig, false);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.sig(&f.vis, &f.attrs, &f.sig, true);
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            if has_cfg_test(&i.attrs) {
                return;
            }
            let prev = self.self_ty.take();
            self.self_ty = match &*i.self_ty {
                syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
                _ => None,
            };
            visit::visit_item_impl(self, i);
            self.self_ty = prev;
        }
        fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
            if !has_cfg_test(&m.attrs) {
                visit::visit_item_mod(self, m);
            }
        }
    }
    let mut out = BTreeSet::new();
    for (rel, text) in texts {
        if rel.ends_with("tests.rs") {
            continue;
        }
        let file = syn::parse_file(text).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
        V {
            rtn: rel == "lexscope/rtn.rs",
            self_ty: None,
            out: &mut out,
        }
        .visit_file(&file);
    }
    out
}

/// HRK's census: the calls OUTSIDE lexscope of every entry by (file, fn, entry) with a count —
/// hrk_census_of, a filter over SiteV's events (S11-H).
fn hrk_census(entries: &BTreeSet<String>) -> BTreeMap<String, usize> {
    let simple: Vec<&str> = entries
        .iter()
        .filter(|e| !e.contains("::"))
        .map(String::as_str)
        .collect();
    let qual: Vec<(String, String)> = entries
        .iter()
        .filter_map(|e| e.split_once("::"))
        .map(|(t, f)| (t.to_string(), f.to_string()))
        .collect();
    hrk_census_of(&load_src(), &simple, &qual)
}

/// HRK_UNWALKED's check (S11-H made it a fn for its fixture): per unwalked entry, its sites `unw`
/// against the pinned `pinned` — NOT AN ENTRY, NEW ROW, ROSE (a row may only fall), CHANGED, GONE ROW.
fn hrk_unwalked_check(
    unwalked: &[&str],
    unw: &BTreeMap<String, usize>,
    pinned: &BTreeMap<String, usize>,
    entries: &BTreeSet<String>,
) -> Vec<String> {
    let mut msgs = Vec::new();
    for e in unwalked {
        let n = unw.get(*e).copied().unwrap_or(0);
        if !entries.iter().any(|x| x.rsplit("::").next() == Some(*e)) {
            msgs.push(format!(
                "HRK_UNWALKED NOT AN ENTRY  {e} — no entry of HRK has that name (renamed? rename it with its unit)"
            ));
        }
        match pinned.get(*e) {
            None => msgs.push(format!(
                "HRK_UNWALKED NEW ROW  {e}  [{n}] — an unwalked entry with no row: pin its sites"
            )),
            Some(p) if n > *p => msgs.push(format!(
                "HRK_UNWALKED ROSE  {e}  table [{p}]  code [{n}] — an unwalked row may only fall: a new \
                 spelling taken as a routine key without the scope walk (NP20-2) is not the row's end"
            )),
            Some(p) if n < *p => msgs.push(format!(
                "HRK_UNWALKED CHANGED  {e}  table [{p}]  code [{n}] — the row fell: set it in the same commit"
            )),
            _ => {}
        }
    }
    for e in pinned.keys() {
        if !unwalked.contains(&e.as_str()) {
            msgs.push(format!(
                "HRK_UNWALKED GONE ROW {e}  [{}] — not an unwalked entry: remove the row",
                pinned[e]
            ));
        }
    }
    msgs
}

#[test]
fn hrk_the_routine_key_entries_callers_are_pinned() {
    // §5.2 Q-RTNSCOPE RS1 u9 (RS-13 ; PLAN20:273, DELTA20B:368-369, DELTA21F F2.2 R-C): one table of
    // every birth, compare, cut, leave and scope entry of the routine key -> its callers outside
    // lexscope (file, fn, entry, count) ; a new caller fails NEW ROW, a row with no call is STALE.
    // The entry set is DERIVED from lexscope's text (hrk_entries_of): a new crate-visible entry of
    // lexscope/rtn.rs, or of another lexscope file with `RtnKey` in its signature, is watched from
    // the commit that writes it (HRK_ENTRIES is printed). HRK_UNWALKED: the unwalked entries' sites
    // per entry may only fall. S11-H: the calls are hrk_census_of's, a filter over SiteV's events —
    // every expression position syn parses is read, relative to X1-X3 and outside SITE_CUT (cfg(test)
    // items), a pattern's own paths (C9, T30) and literal contents (C10) ; spellings as FORM_MATRIX
    // lists them (THE PROMISE, HRK's head in scope_home.tables).
    let mut entries = hrk_entries_of(&lexscope_texts());
    for (n, _) in HRK_NAMED {
        entries.insert(n.to_string());
    }
    let listed: Vec<String> = entries.iter().cloned().collect();
    dump("HRK_ENTRIES", "entry", &listed);
    let rows = hrk_census(&entries);
    let simple: Vec<&str> = entries
        .iter()
        .map(|e| e.rsplit("::").next().unwrap_or(e))
        .collect();
    let mut msgs = outside_calls_check(
        "HRK",
        &simple,
        &rows,
        "a new caller outside lexscope of a routine-key entry (a birth, a compare, a cut, a leave, a \
         scope entry or the spelling index): name the unit, read whether the walk or the spelling was \
         wanted (NP20-2), add the row",
    );
    let mut unw: BTreeMap<String, usize> = BTreeMap::new();
    for (k, n) in &rows {
        let e = k.rsplit('\t').next().unwrap_or("");
        if HRK_UNWALKED.contains(&e) {
            *unw.entry(e.to_string()).or_default() += n;
        }
    }
    let dumped: Vec<String> = HRK_UNWALKED
        .iter()
        .map(|e| format!("{e}\t{}", unw.get(*e).copied().unwrap_or(0)))
        .collect();
    dump("HRK_UNWALKED", "entry\tcount", &dumped);
    let mut pinned: BTreeMap<String, usize> = BTreeMap::new();
    for row in table(&tables::get("HRK_UNWALKED")) {
        assert_eq!(
            row.len(),
            2,
            "HRK_UNWALKED row has {} columns, not 2: {row:?}",
            row.len()
        );
        pinned.insert(row[0].clone(), row[1].parse().expect("HRK_UNWALKED count"));
    }
    msgs.extend(hrk_unwalked_check(HRK_UNWALKED, &unw, &pinned, &entries));
    finish("HRK", &msgs);
}

/// u9's fixture of HRK's entry set (RS-13): a crate-visible fn of lexscope/rtn.rs is an entry
/// whatever its signature, an associated fn with no receiver as `Type::fn` ; in another lexscope
/// file only a crate-visible fn whose signature names `RtnKey` ; a private fn, a `pub(super)`
/// fn, a `#[cfg(test)]` fn and tests.rs are not.
#[test]
fn hrk_entries_fixture() {
    let t = |r: &str, s: &str| (r.to_string(), s.to_string());
    let got = hrk_entries_of(&[
        t(
            "lexscope/rtn.rs",
            "pub(crate) fn rtn_a(s: &str) -> bool { true }\n\
             fn rtn_private(k: &RtnKey) {}\n\
             pub(super) fn rtn_super(k: &RtnKey) {}\n\
             #[cfg(test)] pub(crate) fn rtn_test() {}\n\
             pub(crate) struct M<V>(V);\n\
             impl<V> M<V> { pub(crate) fn new() -> M<V> { todo!() } pub(crate) fn put(&mut self, k: &RtnKey) {} }",
        ),
        t(
            "lexscope/disp.rs",
            "impl Scopes { pub(crate) fn takes(&mut self, k: &RtnKey) {} pub(crate) fn gives(&self) -> Option<RtnKey> { None } \
             pub(crate) fn text(&self, s: &str) {} }",
        ),
        t("lexscope/tests.rs", "pub(crate) fn rtn_in_tests(k: &RtnKey) {}"),
    ]);
    let want: BTreeSet<String> = ["M::new", "gives", "put", "rtn_a", "takes"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(got, want, "HRK FIXTURE: the derived entry set");
}

/// HTWO (DELTA20B K2.3 T1 / T5, DELTA21F F5.2 item 1): the two-form holders kept as an enum of the
/// row's end — every arm of the enum's definition is a form ; a producer is a use of the arm as a
/// value, a call or a struct literal at a site SiteV reads in crates/elaborate/src (htwo_census_of).
const HTWO_ENUMS: &[(&str, &str)] = &[("T1", "InlineEntry"), ("T5", "DisableLabel")];

/// HTWO (DELTA20B K2.3 T2): the two-form holder kept as TWO HEADS — each head is a form ; a producer
/// is a call of the head (or the head named as a value).
const HTWO_HEADS: &[(&str, &[&str])] = &[(
    "T2",
    &["with_default_arg_scope", "with_default_arg_scope_keyed"],
)];

/// HTWO's forms: every arm of each listed enum (found in `srcs`) and every head.
fn htwo_forms(srcs: &[Src]) -> usize {
    HTWO_HEADS.iter().map(|(_, h)| h.len()).sum::<usize>()
        + htwo_arms(srcs).values().map(Vec::len).sum::<usize>()
}

#[test]
fn htwo_the_two_form_holders_are_pinned() {
    // §5.2 Q-RTNSCOPE RS1 u9 (RS-13 ; DELTA20B K2.3, :369 "the TWO-FORM table (T1-T12: holder, forms,
    // producers per form — a new producer of a form FAILS)") by (holder, form, file, fn) with a
    // count: T1 inline_stack's InlineEntry and T5 disable_stack's DisableLabel by their arms (a new
    // arm is a new form, its producers NEW ROWs), T2 the default-argument scope by its two heads.
    // T3 T4 T6 T7-T9 T10 T11 T12 are no rows: at the row's end each holds one form by its type, or
    // is a message name (HTWO's head).
    let srcs = load_src();
    let mut rows = htwo_census_of(&srcs);
    rows.extend(head_census_of(&srcs));
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HTWO", "holder\tform\tfile\tfn\tcount", &dumped);
    let mut want = BTreeMap::new();
    for row in table(&tables::get("HTWO")) {
        assert_eq!(
            row.len(),
            5,
            "HTWO table row has {} columns, not 5: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4].clone());
    }
    let mut msgs = diff_rows(
        "HTWO",
        &got,
        &want,
        "a new producer of a form of a two-form holder (an arm built, a head called): name the unit, \
         read which form the site hands, add the row",
        "STALE: a producer with no site — name the unit that removed it, remove the row",
    );
    let counts = format!(
        "holders={} forms={} producers={}",
        HTWO_ENUMS.len() + HTWO_HEADS.len(),
        htwo_forms(&srcs),
        rows.values().sum::<usize>()
    );
    let want_counts = tables::get("HTWO_COUNTS");
    if counts != want_counts {
        msgs.push(format!("HTWO COUNTS table [{want_counts}] now [{counts}]"));
    }
    finish("HTWO", &msgs);
}

/// u9's fixture of HTWO (RS-13): a third arm of a listed enum is a form, and its producer a row
/// (NP21E-2's shape, read by the arms of the definition).
#[test]
fn htwo_fixture() {
    let text = "pub(crate) enum InlineEntry { Text(String), Key(RtnKey), Other(String) }\n\
                fn produce(x: String) {\n    let _e = InlineEntry::Other(x);\n}\n";
    let src = Src {
        rel: "lib.rs".to_string(),
        text: text.to_string(),
        file: syn::parse_file(text).expect("parse the fixture"),
    };
    let rows = htwo_census_of(std::slice::from_ref(&src));
    let got: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    assert_eq!(
        got,
        vec!["T1\tInlineEntry::Other\tlib.rs\tproduce\t1".to_string()],
        "HTWO FIXTURE: the third arm's producer"
    );
    assert_eq!(
        htwo_forms(std::slice::from_ref(&src)),
        5,
        "HTWO FIXTURE: 3 arms + 2 heads"
    );
}

/// u9's fixture of HTWO's forms after `Enum::Arm` (S11-F, agy_g4b B-1): `Self::Arm` inside an
/// impl of the enum, inherent and trait ; a bare arm a `use` of the same file imports (by name, by
/// glob) ; an arm a `use .. as` rename imports (S11-H: SiteNames reads it) ; an arm in a macro
/// call's arguments ; an arm in a const item's value. Not: `Self::Arm` in another type's impl, a
/// bare name the file does not import, `matches!`'s pattern.
#[test]
fn htwo_self_use_fixture() {
    let src = |rel: &str, text: &str| Src {
        rel: rel.to_string(),
        text: text.to_string(),
        file: syn::parse_file(text).expect("parse the fixture"),
    };
    let a = src(
        "lib.rs",
        "pub(crate) enum InlineEntry { Text(String), Key(RtnKey) }\n\
         pub(crate) enum DisableLabel { Text(String), Key(RtnKey) }\n\
         use crate::InlineEntry::Key;\n\
         use crate::InlineEntry::Text as Tx;\n\
         impl InlineEntry { fn text(s: String) -> Self { Self::Text(s) } }\n\
         impl From<RtnKey> for InlineEntry { fn from(k: RtnKey) -> Self { Self::Key(k) } }\n\
         impl Other { fn o(s: String) -> Self { Self::Text(s) } }\n\
         fn bare(k: RtnKey, s: String, t: String) { let _a = Key(k); let _b = Text(s); let _c = Tx(t); }\n\
         fn mac(s: String) { let _v = vec![InlineEntry::Text(s)]; }\n\
         fn pat(e: &InlineEntry) -> bool { matches!(e, InlineEntry::Text(_)) }\n\
         const C: InlineEntry = InlineEntry::Text(String::new());\n",
    );
    let b = src(
        "stmt_main.rs",
        "use crate::DisableLabel::*;\nfn lab(s: String) { let _l = Text(s); }\n",
    );
    let got: Vec<String> = htwo_census_of(&[a, b])
        .iter()
        .map(|(k, n)| format!("{k}\t{n}"))
        .collect();
    assert_eq!(
        got,
        [
            "T1\tInlineEntry::Key\tlib.rs\tbare\t1",
            "T1\tInlineEntry::Key\tlib.rs\tfrom\t1",
            "T1\tInlineEntry::Text\tlib.rs\tbare\t1",
            "T1\tInlineEntry::Text\tlib.rs\tconst C\t1",
            "T1\tInlineEntry::Text\tlib.rs\tmac\t1",
            "T1\tInlineEntry::Text\tlib.rs\ttext\t1",
            "T5\tDisableLabel::Text\tstmt_main.rs\tlab\t1",
        ],
        "HTWO FIXTURE: Self::Arm, a use-imported arm, a renamed arm, a macro's argument, a const"
    );
}

/// u9's fixture of HRK's census (S11-F, the sweep of u9's engines ; hrk_census_of since S11-H): outside
/// lexscope, `Type::fn` with a turbofish, in a macro call's arguments, through a qualified self type,
/// and `Self::fn` inside an impl of `Type` are each a call of the entry ; so are a `Type::fn` and a
/// simple entry in a const or static item's value. Not: `Self::fn` in another type's impl,
/// `Other::fn`, a call inside lexscope.
#[test]
fn hrk_more_fixture() {
    let src = |rel: &str, text: &str| Src {
        rel: rel.to_string(),
        text: text.to_string(),
        file: syn::parse_file(text).expect("parse the fixture"),
    };
    let a = src(
        "lexscope/rtn.rs",
        "impl<V> RtnSpelledMap<V> { pub(crate) fn new() -> Self { todo!() } fn z() -> Self { Self::new() } }\n",
    );
    let b = src(
        "user.rs",
        "fn a() { let _m = RtnSpelledMap::<u32>::new(); }\n\
         fn b() { let _v = vec![lexscope::RtnSpelledMap::<u32>::new()]; }\n\
         fn c() { let _m = <RtnSpelledMap<u32>>::new(); }\n\
         impl<V> RtnSpelledMap<V> { fn d() -> Self { Self::new() } }\n\
         impl Other { fn e() -> Self { Self::new() } }\n\
         fn f() { let _x = Other::new(); }\n\
         const M: () = { let _m = RtnSpelledMap::<u32>::new(); };\n\
         static K: std::sync::LazyLock<RtnKey> = std::sync::LazyLock::new(|| lexscope::rtn_key_unwalked(\"np\"));\n",
    );
    let qual = [("RtnSpelledMap".to_string(), "new".to_string())];
    let got: Vec<String> = hrk_census_of(&[a, b], &["rtn_key_unwalked"], &qual)
        .iter()
        .map(|(k, n)| format!("{k}\t{n}"))
        .collect();
    assert_eq!(
        got,
        [
            "user.rs\ta\tRtnSpelledMap::new\t1",
            "user.rs\tb\tRtnSpelledMap::new\t1",
            "user.rs\tc\tRtnSpelledMap::new\t1",
            "user.rs\tconst M\tRtnSpelledMap::new\t1",
            "user.rs\td\tRtnSpelledMap::new\t1",
            "user.rs\tstatic K\trtn_key_unwalked\t1",
        ],
        "HRK FIXTURE: the census outside lexscope"
    );
}

/// HWRAP's groups (DELTA21F F2.2 R-B): for each table whose callers OUTSIDE lexscope it pins by a
/// list of callee / entry names, the names, read from the list the table itself reads (no copy).
fn hwrap_groups() -> Vec<(&'static str, Vec<String>)> {
    let s = |v: &[&str]| -> Vec<String> { v.iter().map(|n| n.to_string()).collect() };
    let mut hout = s(HOUT_CALLEES);
    hout.extend(HOUT_SAVE_ENTRIES.iter().map(|(n, _)| n.to_string()));
    hout.extend(HOUT_RESTORE_ENTRIES.iter().map(|(n, _)| n.to_string()));
    let mut hc: Vec<String> = surf_rows("SURF_ENTER")
        .iter()
        .filter(|r| r[2] == "to-scope")
        .map(|r| item_simple(&r[0]))
        .collect();
    hc.extend(carried_params().into_iter().map(|(n, _, _)| n));
    let mut lex = s(LEX_OPENERS);
    lex.extend(s(LEX_CLOSERS));
    let mut walk: Vec<String> = WALK_ENTRIES.iter().map(|(n, _)| n.to_string()).collect();
    walk.extend(entries().keys().cloned());
    let hbr: Vec<String> = surf_rows("SURF_LEAVE")
        .iter()
        .filter(|r| r[0] != "L0")
        .map(|r| item_simple(&r[1]))
        .collect();
    let scopeq: Vec<String> = table(&tables::get("W12_SCOPEQ"))
        .iter()
        .map(|r| r[0].clone())
        .collect();
    vec![
        (
            "HK",
            HK_ENTRY_ARG.iter().map(|(n, _)| n.to_string()).collect(),
        ),
        ("HOUT", hout),
        ("HC_ARGS", hc),
        ("LEX", lex),
        ("WALK", walk),
        ("HBR", hbr),
        ("HSHOW", s(HSHOW_ENTRIES)),
        ("HCALL", s(HCALL_ENTRIES)),
        ("HC_CARRY", s(&["scope_carry"])),
        ("HXF", s(&["extend_found"])),
        ("HKI", s(&["key_in"])),
        ("HSTAY", s(&["keys_under_cur"])),
        ("HC_SCOPEQ", scopeq),
    ]
}

/// HWRAP's WHY check of one table row (S11-H made it a fn for its fixture): `PINNED-BY:<TABLE>` with
/// the row's fn a watched name of that table, `NP:<id>` or `BASE`.
fn hwrap_why_check(row: &[String], pin: &[(&str, Vec<String>)]) -> Vec<String> {
    let mut msgs = Vec::new();
    let why = row[5].as_str();
    if let Some(t) = why.strip_prefix("PINNED-BY:") {
        match pin.iter().find(|(g, _)| *g == t) {
            Some((_, names)) if names.contains(&row[2]) => {}
            Some(_) => msgs.push(format!(
                "HWRAP WHY  {} · {} · {} · {}  {why} — {} is no watched name of {t}",
                row[0], row[1], row[2], row[3], row[2]
            )),
            None => msgs.push(format!(
                "HWRAP WHY  {} · {} · {} · {}  {why} — {t} is no table of HWRAP's groups or HRK",
                row[0], row[1], row[2], row[3]
            )),
        }
    } else if why != "BASE" && !why.starts_with("NP:") {
        msgs.push(format!(
            "HWRAP WHY  {} · {} · {} · {}  [{why}] — WHY is PINNED-BY:<TABLE>, NP:<id> or BASE",
            row[0], row[1], row[2], row[3]
        ));
    }
    msgs
}

#[test]
fn hwrap_the_lexscope_wrappers_are_listed() {
    // §5.2 Q-RTNSCOPE RS1 u9 (RS-13 ; DELTA21F F2.2 R-B, DELTA21G G3): a crate-visible lexscope fn
    // that calls a callee whose OUTSIDE callers a table pins (the groups of hwrap_groups) is a row
    // (group, file, fn, callee, count, WHY ; S11-H: the calls at every site SiteV reads, a nested
    // fn's call its outermost crate-visible fn's) ; WHY is `PINNED-BY:<TABLE>` (checked: the fn's own name
    // is a watched name of that table, HRK's derived entries included), `NP:<id>` or `BASE` (the row
    // exists at 27582f49). A row the table lacks fails NEW ROW.
    let groups = hwrap_groups();
    let rows = hwrap_census_of(&load_src(), &groups);
    let mut pin: Vec<(&str, Vec<String>)> = groups.clone();
    let hrk: Vec<String> = {
        let mut e = hrk_entries_of(&lexscope_texts());
        for (n, _) in HRK_NAMED {
            e.insert(n.to_string());
        }
        e.iter()
            .map(|x| x.rsplit("::").next().unwrap_or(x).to_string())
            .collect()
    };
    pin.push(("HRK", hrk));
    let mut pins_of: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for k in rows.keys() {
        let f = k.split('\t').nth(2).unwrap_or("").to_string();
        let by: Vec<&str> = pin
            .iter()
            .filter(|(_, n)| n.contains(&f))
            .map(|(t, _)| *t)
            .collect();
        pins_of.insert(f, by);
    }
    let pdump: Vec<String> = pins_of
        .iter()
        .map(|(f, by)| {
            format!(
                "{f}\t{}",
                if by.is_empty() {
                    "-".to_string()
                } else {
                    by.join(",")
                }
            )
        })
        .collect();
    dump("HWRAP_PIN", "fn\tpinned_by", &pdump);
    let got: BTreeMap<String, String> = rows
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string()))
        .collect();
    let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
    dump("HWRAP", "group\tfile\tfn\tcallee\tcount", &dumped);
    let mut want = BTreeMap::new();
    let mut msgs = Vec::new();
    for row in table(&tables::get("HWRAP")) {
        assert_eq!(
            row.len(),
            6,
            "HWRAP table row has {} columns, not 6: {row:?}",
            row.len()
        );
        want.insert(row[..4].join("\t"), row[4].clone());
        msgs.extend(hwrap_why_check(&row, &pin));
    }
    msgs.extend(diff_rows(
        "HWRAP",
        &got,
        &want,
        "a crate-visible lexscope fn calls a callee whose outside callers <TABLE> pins and is on no \
         list: add its name to the list (HK_ENTRY_ARG with its argument index ; HOUT_SAVE_ENTRIES \
         with its field) or name the table that pins its callers",
        "STALE: a wrapper row with no call — name the unit that removed it, remove the row",
    ));
    let counts = format!(
        "groups={} rows={} calls={}",
        groups.len(),
        rows.len(),
        rows.values().sum::<usize>()
    );
    let want_counts = tables::get("HWRAP_COUNTS");
    if counts != want_counts {
        msgs.push(format!("HWRAP COUNTS table [{want_counts}] now [{counts}]"));
    }
    finish("HWRAP", &msgs);
}

/// u9's fixture of HWRAP (DELTA21F F2.2 R-B FIXTURE): (a) a crate-visible fn that calls `with_scope`
/// is a row of group HK ; (b) the same fn named `with_scope` is none ; (c) `pub(super)` is none ;
/// (d) a body calling no listed name is none ; (e) to (h) §5.2 Q-NAMERES S5.3's qualified members.
#[test]
fn hwrap_fixture() {
    let groups = hwrap_groups();
    let one = |src: &str| {
        let s = Src {
            rel: "lexscope/fx.rs".to_string(),
            text: src.to_string(),
            file: syn::parse_file(src).expect("parse the fixture"),
        };
        hwrap_census_of(std::slice::from_ref(&s), &groups)
    };
    let a = one(
        "impl Scopes { pub(crate) fn w(&mut self, k: &K, f: impl FnOnce(&mut Self)) { self.with_scope(&format!(\"$x${}\", k.0), f) } }",
    );
    assert!(
        a.contains_key("HK\tlexscope/fx.rs\tw\twith_scope"),
        "HWRAP FIXTURE (a): {a:?}"
    );
    let b = one(
        "impl Scopes { pub(crate) fn with_scope(&mut self, k: &K, f: impl FnOnce(&mut Self)) { self.with_scope(&format!(\"$x${}\", k.0), f) } }",
    );
    assert!(
        !b.keys().any(|k| k.starts_with("HK\t")),
        "HWRAP FIXTURE (b): {b:?}"
    );
    let c = one(
        "impl Scopes { pub(super) fn w(&mut self, k: &K, f: impl FnOnce(&mut Self)) { self.with_scope(&format!(\"$x${}\", k.0), f) } }",
    );
    assert!(c.is_empty(), "HWRAP FIXTURE (c): {c:?}");
    let d = one("impl Scopes { pub(crate) fn w(&mut self) -> usize { 1 } }");
    assert!(d.is_empty(), "HWRAP FIXTURE (d): {d:?}");
    // §5.2 Q-NAMERES S5.3: a member of HBR that SURF_LEAVE names `Type::m` -- (e) a parameter of its simple name read as a
    // value is no row ; (f) a method call of it is one ; (g) so is its path ; (h) a member with no type (`rtn_bare_name`)
    // is one as a value too
    let hbr = |src: &str, member: &str| {
        let s = Src {
            rel: "lexscope/fx.rs".to_string(),
            text: src.to_string(),
            file: syn::parse_file(src).expect("parse the fixture"),
        };
        let qual = [("Use".to_string(), "spelling".to_string())];
        let groups = [("HBR", vec![member.to_string()])];
        hwrap_census_q(std::slice::from_ref(&s), &groups, &qual)
            .into_keys()
            .collect::<Vec<_>>()
    };
    for (cell, member, src, want) in [
        ("e", "spelling", "impl Q { pub(crate) fn w(&self, spelling: &str) -> usize { take(spelling) } }", ""),
        ("f", "spelling", "impl Q { pub(crate) fn w(&self, u: &Use<'_>) -> usize { u.spelling().len() } }", "HBR\tlexscope/fx.rs\tw\tspelling"),
        ("g", "spelling", "impl Q { pub(crate) fn w(&self, u: Option<&Use<'_>>) -> usize { take(u.map(Use::spelling)) } }", "HBR\tlexscope/fx.rs\tw\tspelling"),
        ("h", "bare", "impl Q { pub(crate) fn w(&self, k: &[&str]) -> usize { k.iter().map(bare).count() } }", "HBR\tlexscope/fx.rs\tw\tbare"),
    ] {
        assert_eq!(hbr(src, member).join(" ; "), want, "HWRAP FIXTURE ({cell})");
    }
}

/// u9's fixture of `HBR END DUP` (RS-13 ; judge_g4 D7 / N3): an end list naming one read twice
/// fails by name, whatever the census.
#[test]
fn hbr_end_dup_fixture() {
    let end: &[(&str, &str, &str, &str, usize)] =
        &[("L13", "a.rs", "f", "e", 1), ("L13", "a.rs", "f", "e", 1)];
    let mut rows = BTreeMap::new();
    rows.insert("a.rs\tf\te\tLOCAL:x#1".to_string(), 1);
    let leave = [vec!["L13".to_string(), "e".to_string(), "x".to_string()]];
    let msgs = hbr_end_check_with(end, &rows, &leave);
    assert!(
        msgs.iter().any(|m| m.starts_with("HBR END DUP")),
        "HBR END DUP FIXTURE: {msgs:?}"
    );
}

// =====================================================================================
// §5.2 Q-RTNSCOPE RS1 u9 S11-H (DELTA21I I2 / I-TABLE, DELTA21J J1-J4, R-M27..R-M29): u9's
// engines read their sites through ONE reader, syn's own traversal (SiteV), with ONE macro
// reading (site_mac) and ONE spelling resolver (SiteNames) ; each engine is a filter over the
// reader's events (no use-site traversal, macro parse or `use` reading of its own ; two
// DEFINITION scans stay: HTWO's enum scan and hrk_entries_of). SITE-ALL checks the reader
// against a bare syn visitor (RefV) on every loaded file and a fixture ; FORM_MATRIX tests every
// (form, engine) pair cell by cell with a negative twin. HoutW, Kids, mac_exprs, flatten_use,
// watched_calls and outside_calls are not edited: the tables landed before u9 read what they
// read before (filing f1).
// =====================================================================================

/// The one item cut of SiteV and RefV: an item under `#[cfg(test)]` (has_cfg_test's rule).
fn site_cut(attrs: &[syn::Attribute]) -> bool {
    has_cfg_test(attrs)
}

/// A cut item's cfg attribute text, for SITE_CUT.
fn site_cut_text(attrs: &[syn::Attribute]) -> String {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .map(|a| match &a.meta {
            syn::Meta::List(l) => format!("cfg({})", l.tokens),
            _ => "cfg".to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn mac_name(m: &syn::Macro) -> String {
    m.path
        .segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

/// A token stream split at top-level punctuation `at` (a group is one token).
fn top_split(ts: &proc_macro2::TokenStream, at: &[char]) -> Vec<proc_macro2::TokenStream> {
    let mut parts = vec![proc_macro2::TokenStream::new()];
    for t in ts.clone() {
        match &t {
            proc_macro2::TokenTree::Punct(p) if at.contains(&p.as_char()) => {
                parts.push(proc_macro2::TokenStream::new())
            }
            _ => parts.last_mut().expect("a part").extend(std::iter::once(t)),
        }
    }
    parts
}

/// The identifiers of a token stream, groups included (OPQ's input).
fn token_idents(ts: &proc_macro2::TokenStream, out: &mut Vec<String>) {
    for t in ts.clone() {
        match t {
            proc_macro2::TokenTree::Ident(i) => out.push(i.to_string()),
            proc_macro2::TokenTree::Group(g) => token_idents(&g.stream(), out),
            _ => {}
        }
    }
}

/// The LEAF tokens of a stream (proc_macro2 Ident / Punct / Literal ; a group's two delimiters
/// are not leaves): SITE_MAC's count for a `macro_rules!` body (premise21j N-8's rule).
fn token_leaves(ts: &proc_macro2::TokenStream) -> usize {
    ts.clone()
        .into_iter()
        .map(|t| match t {
            proc_macro2::TokenTree::Group(g) => token_leaves(&g.stream()),
            _ => 1,
        })
        .sum()
}

/// SV-2, the ONE macro reading of u9's engines, in this order: 0 `macro_rules` by name: no
/// expression, unread ; 1 `matches` by name, matches_parts -> [scrutinee, guard] (the pattern is
/// not read: neither its own path, T30, nor an expression inside it such as a range end — S11-I,
/// judge u9b N4 ; a `matches!` that does not parse is unread) ; 2 a comma list ; 3 split at
/// top-level `;`, each part a comma list -> every part's list (`vec![e; n]`) ; 4 else the first
/// expression, unread unless the tokens are empty. -> (expressions, read).
fn site_mac(m: &syn::Macro) -> (Vec<Expr>, bool) {
    if m.path.is_ident("macro_rules") {
        return (Vec::new(), false);
    }
    let comma =
        |t: proc_macro2::TokenStream| Punctuated::<Expr, Token![,]>::parse_terminated.parse2(t);
    if mac_name(m) == "matches" {
        return match m.parse_body_with(matches_parts) {
            Ok((e, _, guard)) => (std::iter::once(e).chain(guard).collect(), true),
            Err(_) => (Vec::new(), false),
        };
    }
    if let Ok(l) = comma(m.tokens.clone()) {
        return (l.into_iter().collect(), true);
    }
    let parts = top_split(&m.tokens, &[';']);
    if parts.len() > 1 {
        let mut out = Vec::new();
        let ok = parts
            .into_iter()
            .filter(|p| !p.is_empty())
            .all(|p| match comma(p) {
                Ok(l) => {
                    out.extend(l);
                    true
                }
                Err(_) => false,
            });
        if ok {
            return (out, true);
        }
    }
    let first = |input: ParseStream| -> syn::Result<Expr> {
        let e: Expr = input.parse()?;
        let _: proc_macro2::TokenStream = input.parse()?;
        Ok(e)
    };
    (
        first.parse2(m.tokens.clone()).into_iter().collect(),
        m.tokens.is_empty(),
    )
}

/// SITE-ALL C's count for a read macro, by tokens and no parse: `matches!` 1 + (a top-level `if`
/// after the first top-level `,`) ; else the non-empty runs of the top-level tokens split at `,`
/// and `;`.
fn site_segments(m: &syn::Macro) -> usize {
    if mac_name(m) == "matches" {
        let toks: Vec<proc_macro2::TokenTree> = m.tokens.clone().into_iter().collect();
        let comma = toks
            .iter()
            .position(|t| matches!(t, proc_macro2::TokenTree::Punct(p) if p.as_char() == ','));
        let guard = comma.is_some_and(|c| {
            toks[c + 1..]
                .iter()
                .any(|t| matches!(t, proc_macro2::TokenTree::Ident(i) if i == "if"))
        });
        return 1 + usize::from(guard);
    }
    top_split(&m.tokens, &[',', ';'])
        .iter()
        .filter(|p| !p.is_empty())
        .count()
}

/// The name of an expression's variant (syn 2.0.119's 40 ; `Other` for a later one).
fn expr_variant(e: &Expr) -> &'static str {
    match e {
        Expr::Array(_) => "Array",
        Expr::Assign(_) => "Assign",
        Expr::Async(_) => "Async",
        Expr::Await(_) => "Await",
        Expr::Binary(_) => "Binary",
        Expr::Block(_) => "Block",
        Expr::Break(_) => "Break",
        Expr::Call(_) => "Call",
        Expr::Cast(_) => "Cast",
        Expr::Closure(_) => "Closure",
        Expr::Const(_) => "Const",
        Expr::Continue(_) => "Continue",
        Expr::Field(_) => "Field",
        Expr::ForLoop(_) => "ForLoop",
        Expr::Group(_) => "Group",
        Expr::If(_) => "If",
        Expr::Index(_) => "Index",
        Expr::Infer(_) => "Infer",
        Expr::Let(_) => "Let",
        Expr::Lit(_) => "Lit",
        Expr::Loop(_) => "Loop",
        Expr::Macro(_) => "Macro",
        Expr::Match(_) => "Match",
        Expr::MethodCall(_) => "MethodCall",
        Expr::Paren(_) => "Paren",
        Expr::Path(_) => "Path",
        Expr::Range(_) => "Range",
        Expr::RawAddr(_) => "RawAddr",
        Expr::Reference(_) => "Reference",
        Expr::Repeat(_) => "Repeat",
        Expr::Return(_) => "Return",
        Expr::Struct(_) => "Struct",
        Expr::Try(_) => "Try",
        Expr::TryBlock(_) => "TryBlock",
        Expr::Tuple(_) => "Tuple",
        Expr::Unary(_) => "Unary",
        Expr::Unsafe(_) => "Unsafe",
        Expr::Verbatim(_) => "Verbatim",
        Expr::While(_) => "While",
        Expr::Yield(_) => "Yield",
        _ => "Other",
    }
}

/// A path's own segments (no qself).
fn path_own(p: &syn::Path) -> Vec<String> {
    p.segments.iter().map(|s| s.ident.to_string()).collect()
}

/// An event's segments (premise21i N13): a qself whose self type is a path puts that path's last
/// segment first ; any other self type (a slice, a tuple, a reference) adds nothing.
fn path_segs(q: Option<&syn::QSelf>, p: &syn::Path) -> Vec<String> {
    let mut s = path_own(p);
    if let Some(syn::Type::Path(tp)) = q.map(|q| &*q.ty) {
        if let Some(l) = tp.path.segments.last() {
            s.insert(0, l.ident.to_string());
        }
    }
    s
}

/// The TRACE tag of an expression node: variant, in-macro depth, and for a Path its own
/// segments, a MethodCall its method, a Struct its path, a Macro its name.
fn site_tag(e: &Expr, depth: usize) -> String {
    let d = match e {
        Expr::Path(p) => path_own(&p.path).join("::"),
        Expr::MethodCall(m) => m.method.to_string(),
        Expr::Struct(s) => path_own(&s.path).join("::"),
        Expr::Macro(m) => mac_name(&m.mac),
        _ => String::new(),
    };
    format!("{}@{depth}:{d}", expr_variant(e))
}

/// One site event of SiteV: kind (call / value / method / lit), the segments (qself rule), the
/// node's own segments or method (SITE-ALL B's projection), and its context.
struct Ev {
    kind: &'static str,
    segs: Vec<String>,
    own: String,
    file: String,
    /// the fn stack, outermost first: (bare ident, hf_fns' qual, crate-visible)
    fns: Vec<(String, String, bool)>,
    /// the innermost fn's qual ; outside every fn `const <NAME>` / `static <NAME>` ; else `-`
    owner: String,
    impl_ty: Option<String>,
}

#[derive(Default)]
struct SiteRead {
    events: Vec<Ev>,
    trace: BTreeMap<String, Vec<String>>,
    /// SITE_MAC: `unread <macro> <file> calls` -> calls ; `def macro_rules <file> leaves` -> the body's
    /// leaf tokens ; `split <macro> <file> <expressions>/<segments>` -> calls
    mac: BTreeMap<String, usize>,
    /// SITE_CUT: `<file> <kind> <name> <attribute>` -> items
    cut: BTreeMap<String, usize>,
    /// SITE_OPAQUE: `attr <name>` -> meta lists ; `verbatim -` -> non-empty Verbatim streams
    opaque: BTreeMap<String, usize>,
    /// every unread token stream's identifiers (OPQ's input), with what it is
    unread: Vec<(String, Vec<String>)>,
    /// `<file> <fn>`: a fn with a body hf_fns does not hold and site_cut does not cut
    nofn: Vec<String>,
    names: SiteNames,
}

/// SV-1, the ONE site reader of u9's engines: syn's generated traversal with these overrides
/// and no other — visit_expr (the TRACE tag ; a Call whose func is a Path marks that node `call` ;
/// a Path, MethodCall or Struct is an EVENT ; then the default), visit_macro (site_mac's
/// expressions, each through visit_expr at depth + 1 ; `macro_rules` and an unread macro to
/// SITE_MAC, their tokens to OPQ), visit_token_stream (SITE_OPAQUE + OPQ: reached only for a meta
/// list or a Verbatim node, visit_macro not calling its default), visit_meta_list (the
/// attribute's name), the three fn kinds (site_cut -> SITE_CUT, not entered ; else the fn pushed
/// with hf_fns' qual by its body's address, crate-visible from its own `vis` ; a bodiless fn is
/// the default with the enclosing owner), visit_item_impl (site_cut ; the impl's type pushed),
/// visit_item_mod (site_cut), the four const / static kinds (site_cut ; with no fn on the stack
/// the item is the owner `const <NAME>` / `static <NAME>`). A pattern's own path never reaches
/// visit_expr (syn's visit_pat calls the five visit_expr_* of DELTA21J J1.0 G1 directly).
struct SiteV<'q> {
    file: String,
    quals: &'q BTreeMap<usize, String>,
    fns: Vec<(String, String, bool)>,
    owners: Vec<String>,
    impls: Vec<Option<String>>,
    depth: usize,
    calls: BTreeSet<usize>,
    meta: Option<String>,
    trace: Vec<String>,
    r: &'q mut SiteRead,
}

impl SiteV<'_> {
    fn event(&mut self, kind: &'static str, segs: Vec<String>, own: String) {
        let owner = match (self.fns.last(), self.owners.last()) {
            (Some(f), _) => f.1.clone(),
            (None, Some(o)) => o.clone(),
            (None, None) => "-".to_string(),
        };
        self.r.events.push(Ev {
            kind,
            segs,
            own,
            file: self.file.clone(),
            fns: self.fns.clone(),
            owner,
            impl_ty: self.impls.last().cloned().flatten(),
        });
    }
    fn cut(&mut self, kind: &str, name: &str, attrs: &[syn::Attribute]) {
        *self
            .r
            .cut
            .entry(format!(
                "{}\t{kind}\t{name}\t{}",
                self.file,
                site_cut_text(attrs)
            ))
            .or_default() += 1;
    }
    /// Pushes a fn with a body (true) ; a bodiless fn pushes nothing (false).
    fn enter(&mut self, ident: &syn::Ident, body: Option<&syn::Block>, vis: bool) -> bool {
        let Some(b) = body else { return false };
        let qual = match self.quals.get(&(b as *const syn::Block as usize)) {
            Some(q) => q.clone(),
            None => {
                self.r.nofn.push(format!("{}\t{ident}", self.file));
                ident.to_string()
            }
        };
        self.fns.push((ident.to_string(), qual, vis));
        true
    }
    fn owned(&mut self, owner: String, f: impl FnOnce(&mut Self)) {
        if self.fns.is_empty() {
            self.owners.push(owner);
            f(self);
            self.owners.pop();
        } else {
            f(self);
        }
    }
}

fn crate_visible(v: &syn::Visibility) -> bool {
    let s = vis_str(v);
    s == "pub" || s == "pub(crate)"
}

impl<'a> Visit<'a> for SiteV<'_> {
    fn visit_expr(&mut self, e: &'a Expr) {
        self.trace.push(site_tag(e, self.depth));
        match e {
            Expr::Call(c) => {
                if let Expr::Path(_) = &*c.func {
                    self.calls.insert(&*c.func as *const Expr as usize);
                }
            }
            Expr::Path(p) => {
                let call = self.calls.remove(&(e as *const Expr as usize));
                let kind = if call { "call" } else { "value" };
                self.event(
                    kind,
                    path_segs(p.qself.as_ref(), &p.path),
                    path_own(&p.path).join("::"),
                );
            }
            Expr::MethodCall(m) => {
                let n = m.method.to_string();
                self.event("method", vec![n.clone()], n);
            }
            Expr::Struct(s) => self.event(
                "lit",
                path_segs(s.qself.as_ref(), &s.path),
                path_own(&s.path).join("::"),
            ),
            _ => {}
        }
        visit::visit_expr(self, e);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        let name = mac_name(m);
        let (es, read) = site_mac(m);
        let mut idents = Vec::new();
        if m.path.is_ident("macro_rules") {
            *self
                .r
                .mac
                .entry(format!("def\tmacro_rules\t{}\tleaves", self.file))
                .or_default() += token_leaves(&m.tokens);
            token_idents(&m.tokens, &mut idents);
            self.r
                .unread
                .push((format!("macro_rules {}", self.file), idents));
        } else if read {
            let segs = site_segments(m);
            if segs != es.len() {
                *self
                    .r
                    .mac
                    .entry(format!("split\t{name}\t{}\t{}/{segs}", self.file, es.len()))
                    .or_default() += 1;
            }
        } else {
            *self
                .r
                .mac
                .entry(format!("unread\t{name}\t{}\tcalls", self.file))
                .or_default() += 1;
            token_idents(&m.tokens, &mut idents);
            self.r
                .unread
                .push((format!("{name}! {}", self.file), idents));
        }
        for e in &es {
            self.depth += 1;
            self.visit_expr(e);
            self.depth -= 1;
        }
    }
    fn visit_token_stream(&mut self, t: &'a proc_macro2::TokenStream) {
        let k = match &self.meta {
            Some(n) => format!("attr\t{n}"),
            None => "verbatim\t-".to_string(),
        };
        if self.meta.is_some() || !t.is_empty() {
            *self.r.opaque.entry(k.clone()).or_default() += 1;
        }
        let mut idents = Vec::new();
        token_idents(t, &mut idents);
        self.r.unread.push((format!("{k} {}", self.file), idents));
    }
    fn visit_meta_list(&mut self, l: &'a syn::MetaList) {
        let n = l
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let prev = self.meta.replace(n);
        visit::visit_meta_list(self, l);
        self.meta = prev;
    }
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        if site_cut(&f.attrs) {
            return self.cut("fn", &f.sig.ident.to_string(), &f.attrs);
        }
        let pushed = self.enter(&f.sig.ident, Some(&f.block), crate_visible(&f.vis));
        visit::visit_item_fn(self, f);
        if pushed {
            self.fns.pop();
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if site_cut(&f.attrs) {
            return self.cut("fn", &f.sig.ident.to_string(), &f.attrs);
        }
        let pushed = self.enter(&f.sig.ident, Some(&f.block), crate_visible(&f.vis));
        visit::visit_impl_item_fn(self, f);
        if pushed {
            self.fns.pop();
        }
    }
    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
        if site_cut(&f.attrs) {
            return self.cut("fn", &f.sig.ident.to_string(), &f.attrs);
        }
        let pushed = self.enter(&f.sig.ident, f.default.as_ref(), false);
        visit::visit_trait_item_fn(self, f);
        if pushed {
            self.fns.pop();
        }
    }
    fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
        let ty = match &*i.self_ty {
            syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
            _ => None,
        };
        if site_cut(&i.attrs) {
            return self.cut("impl", ty.as_deref().unwrap_or("-"), &i.attrs);
        }
        self.impls.push(ty);
        visit::visit_item_impl(self, i);
        self.impls.pop();
    }
    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
        if site_cut(&m.attrs) {
            return self.cut("mod", &m.ident.to_string(), &m.attrs);
        }
        visit::visit_item_mod(self, m);
    }
    fn visit_item_const(&mut self, c: &'a syn::ItemConst) {
        if site_cut(&c.attrs) {
            return self.cut("const", &c.ident.to_string(), &c.attrs);
        }
        self.owned(format!("const {}", c.ident), |s| {
            visit::visit_item_const(s, c)
        });
    }
    fn visit_item_static(&mut self, c: &'a syn::ItemStatic) {
        if site_cut(&c.attrs) {
            return self.cut("static", &c.ident.to_string(), &c.attrs);
        }
        self.owned(format!("static {}", c.ident), |s| {
            visit::visit_item_static(s, c)
        });
    }
    fn visit_impl_item_const(&mut self, c: &'a syn::ImplItemConst) {
        if site_cut(&c.attrs) {
            return self.cut("const", &c.ident.to_string(), &c.attrs);
        }
        self.owned(format!("const {}", c.ident), |s| {
            visit::visit_impl_item_const(s, c)
        });
    }
    fn visit_trait_item_const(&mut self, c: &'a syn::TraitItemConst) {
        if site_cut(&c.attrs) {
            return self.cut("const", &c.ident.to_string(), &c.attrs);
        }
        self.owned(format!("const {}", c.ident), |s| {
            visit::visit_trait_item_const(s, c)
        });
    }
}

/// SITE-ALL's reference (DELTA21J J1.3): syn's traversal with visit_expr (the TRACE tag, then the
/// default), visit_macro (every expression site_mac returns, at depth + 1) and site_cut on the
/// same nine item fns — no context, no event, no engine word. What it SHARES with SiteV (premise21j
/// N-5): load_src (the file set and the parse), syn's default traversal, site_mac (looked at from
/// outside only by SITE-ALL C, by count), site_cut (SITE_CUT), matches_parts, and site_tag (a
/// projection of the node) ; B compares SiteV's events with the node's OWN path segments, so the
/// qself rule of an event's segments (path_segs) is FORM_MATRIX S11's cell, not B's.
struct RefV {
    depth: usize,
    trace: Vec<String>,
}

impl<'a> Visit<'a> for RefV {
    fn visit_expr(&mut self, e: &'a Expr) {
        self.trace.push(site_tag(e, self.depth));
        visit::visit_expr(self, e);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        for e in site_mac(m).0 {
            self.depth += 1;
            self.visit_expr(&e);
            self.depth -= 1;
        }
    }
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        if !site_cut(&f.attrs) {
            visit::visit_item_fn(self, f);
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if !site_cut(&f.attrs) {
            visit::visit_impl_item_fn(self, f);
        }
    }
    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
        if !site_cut(&f.attrs) {
            visit::visit_trait_item_fn(self, f);
        }
    }
    fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
        if !site_cut(&i.attrs) {
            visit::visit_item_impl(self, i);
        }
    }
    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
        if !site_cut(&m.attrs) {
            visit::visit_item_mod(self, m);
        }
    }
    fn visit_item_const(&mut self, c: &'a syn::ItemConst) {
        if !site_cut(&c.attrs) {
            visit::visit_item_const(self, c);
        }
    }
    fn visit_item_static(&mut self, c: &'a syn::ItemStatic) {
        if !site_cut(&c.attrs) {
            visit::visit_item_static(self, c);
        }
    }
    fn visit_impl_item_const(&mut self, c: &'a syn::ImplItemConst) {
        if !site_cut(&c.attrs) {
            visit::visit_impl_item_const(self, c);
        }
    }
    fn visit_trait_item_const(&mut self, c: &'a syn::TraitItemConst) {
        if !site_cut(&c.attrs) {
            visit::visit_trait_item_const(self, c);
        }
    }
}

type NameSets = BTreeMap<String, BTreeSet<Vec<String>>>;

/// SV-3, the ONE spelling resolver of u9's engines (flatten_use is Pass's and is not edited):
/// per file, every `use` at any depth and every `type Z = <path>` (an impl's associated type
/// too) at any depth binds a name to a SET of paths — `n` -> prefix + n ; `self` -> last(prefix)
/// -> prefix ; `x as z` -> z -> prefix + x ; `self as z` -> z -> prefix ; `as _` nothing ; a glob
/// adds its prefix to the glob set ; an item that carries a visibility binds crate-wide (a
/// visible glob adds its prefix to EVERY file's glob set). FILE-WIDE UNION, MULTI-VALUED: a name
/// bound twice in a file keeps both paths ; it over-reads (a false hit is a loud NEW ROW) and
/// does not under-read on what it models.
#[derive(Default)]
struct SiteNames {
    per: BTreeMap<String, (NameSets, BTreeSet<Vec<String>>)>,
    krate: (NameSets, BTreeSet<Vec<String>>),
}

fn site_use(t: &UseTree, pre: &mut Vec<String>, out: &mut (NameSets, BTreeSet<Vec<String>>)) {
    match t {
        UseTree::Path(p) => {
            pre.push(p.ident.to_string());
            site_use(&p.tree, pre, out);
            pre.pop();
        }
        UseTree::Name(n) => {
            if n.ident == "self" {
                if let Some(l) = pre.last() {
                    out.0.entry(l.clone()).or_default().insert(pre.clone());
                }
            } else {
                let mut v = pre.clone();
                v.push(n.ident.to_string());
                out.0.entry(n.ident.to_string()).or_default().insert(v);
            }
        }
        UseTree::Rename(r) => {
            if r.rename != "_" {
                let mut v = pre.clone();
                if r.ident != "self" {
                    v.push(r.ident.to_string());
                }
                out.0.entry(r.rename.to_string()).or_default().insert(v);
            }
        }
        UseTree::Glob(_) => {
            out.1.insert(pre.clone());
        }
        UseTree::Group(g) => {
            for t in &g.items {
                site_use(t, pre, out);
            }
        }
    }
}

fn site_names(srcs: &[Src]) -> SiteNames {
    struct N<'o> {
        file: &'o mut (NameSets, BTreeSet<Vec<String>>),
        krate: &'o mut (NameSets, BTreeSet<Vec<String>>),
    }
    impl N<'_> {
        fn bind(&mut self, vis: &syn::Visibility, name: String, ty: &syn::Type) {
            if let syn::Type::Path(p) = ty {
                let to = if matches!(vis, syn::Visibility::Inherited) {
                    &mut *self.file
                } else {
                    &mut *self.krate
                };
                to.0.entry(name).or_default().insert(path_own(&p.path));
            }
        }
    }
    impl<'a> Visit<'a> for N<'_> {
        fn visit_item_use(&mut self, u: &'a syn::ItemUse) {
            let to = if matches!(u.vis, syn::Visibility::Inherited) {
                &mut *self.file
            } else {
                &mut *self.krate
            };
            site_use(&u.tree, &mut Vec::new(), to);
        }
        fn visit_item_type(&mut self, t: &'a syn::ItemType) {
            self.bind(&t.vis, t.ident.to_string(), &t.ty);
            visit::visit_item_type(self, t);
        }
        fn visit_impl_item_type(&mut self, t: &'a syn::ImplItemType) {
            self.bind(&t.vis, t.ident.to_string(), &t.ty);
            visit::visit_impl_item_type(self, t);
        }
    }
    let mut n = SiteNames::default();
    for s in srcs {
        let mut file = Default::default();
        N {
            file: &mut file,
            krate: &mut n.krate,
        }
        .visit_file(&s.file);
        n.per.insert(s.rel.clone(), file);
    }
    n
}

/// premise21i N12: every leading `crate` / `self` / `super` segment dropped.
fn strip_head(p: &[String]) -> Vec<String> {
    p.iter()
        .skip_while(|s| matches!(s.as_str(), "crate" | "self" | "super"))
        .cloned()
        .collect()
}

impl SiteNames {
    /// Is `name` bound by a `use` / `type` of `rel` or crate-wide ?
    fn binds(&self, rel: &str, name: &str) -> bool {
        self.krate.0.contains_key(name) || self.per.get(rel).is_some_and(|f| f.0.contains_key(name))
    }
    /// Is the first segment after the leading `crate` / `self` / `super` heads (N12) `Self` or bound
    /// by a `use` / `type` of `rel` or crate-wide ? (canon's shortcut: a path whose first name is not
    /// bound resolves only to itself.)
    fn binds_head(&self, rel: &str, segs: &[String]) -> bool {
        strip_head(segs)
            .first()
            .is_some_and(|f| f == "Self" || self.binds(rel, f))
    }
    /// canon(segs): the segments themselves, then (heads dropped, a first `Self` taken as the
    /// impl's type) every expansion of the first segment through the file's and the crate's
    /// names, and for one segment each glob prefix + it — to a fixpoint, 4 steps at most.
    fn canon(&self, rel: &str, segs: &[String], self_ty: Option<&str>) -> Vec<Vec<String>> {
        let none = (NameSets::new(), BTreeSet::new());
        let (fm, fg) = self.per.get(rel).unwrap_or(&none);
        let (km, kg) = &self.krate;
        let mut start = strip_head(segs);
        if let (Some(f), Some(t)) = (start.first_mut(), self_ty) {
            if *f == "Self" {
                *f = t.to_string();
            }
        }
        let mut seen: BTreeSet<Vec<String>> = BTreeSet::new();
        seen.insert(segs.to_vec());
        let mut front = vec![start];
        for step in 0..5 {
            let mut next = Vec::new();
            for p in front {
                if p.is_empty() || (!seen.insert(p.clone()) && step > 0) {
                    continue;
                }
                if step == 4 {
                    continue;
                }
                for m in [fm, km] {
                    for t in m.get(&p[0]).into_iter().flatten() {
                        let mut n = strip_head(t);
                        n.extend_from_slice(&p[1..]);
                        next.push(n);
                    }
                }
                if p.len() == 1 {
                    for g in fg.iter().chain(kg.iter()) {
                        let mut n = strip_head(g);
                        n.push(p[0].clone());
                        next.push(n);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            front = next;
        }
        seen.into_iter().collect()
    }
}

/// One walk of SiteV over `srcs` (fn quals from hf_fns by body address ; names from SiteNames).
fn site_walk(srcs: &[Src]) -> SiteRead {
    let fns = hf_fns(srcs);
    let quals: BTreeMap<usize, String> = fns
        .iter()
        .filter_map(|f| {
            f.body
                .map(|b| (b as *const syn::Block as usize, f.qual.clone()))
        })
        .collect();
    let mut r = SiteRead {
        names: site_names(srcs),
        ..SiteRead::default()
    };
    for s in srcs {
        let mut v = SiteV {
            file: s.rel.clone(),
            quals: &quals,
            fns: Vec::new(),
            owners: Vec::new(),
            impls: Vec::new(),
            depth: 0,
            calls: BTreeSet::new(),
            meta: None,
            trace: Vec::new(),
            r: &mut r,
        };
        v.visit_file(&s.file);
        let t = std::mem::take(&mut v.trace);
        r.trace.insert(s.rel.clone(), t);
    }
    r
}

/// RefV's TRACE per file.
fn ref_trace(srcs: &[Src]) -> BTreeMap<String, Vec<String>> {
    srcs.iter()
        .map(|s| {
            let mut v = RefV {
                depth: 0,
                trace: Vec::new(),
            };
            v.visit_file(&s.file);
            (s.rel.clone(), v.trace)
        })
        .collect()
}

impl SiteRead {
    fn canon(&self, ev: &Ev) -> Vec<Vec<String>> {
        self.names.canon(&ev.file, &ev.segs, ev.impl_ty.as_deref())
    }
    /// (k1) a simple name: a method of that name, or a call / value some canon of which ENDS in
    /// it ; the name hit (one event, one hit).
    fn k1(&self, ev: &Ev, names: &[String]) -> Option<String> {
        match ev.kind {
            "method" => names
                .iter()
                .find(|n| ev.segs[..] == [n.to_string()])
                .cloned(),
            "call" | "value" => {
                let last = ev.segs.last()?;
                if names.contains(last) {
                    return Some(last.clone());
                }
                if !self.names.binds_head(&ev.file, &ev.segs) {
                    return None;
                }
                let c = self.canon(ev);
                names
                    .iter()
                    .find(|n| c.iter().any(|p| p.last() == Some(*n)))
                    .cloned()
            }
            _ => None,
        }
    }
    /// (k2 / k3) a pair `A::b`: a call / value (and a lit when `lit`) some canon of which ends in
    /// the two segments.
    fn k2(&self, ev: &Ev, pairs: &[(String, String)], lit: bool) -> Option<(String, String)> {
        if !(ev.kind == "call" || ev.kind == "value" || (lit && ev.kind == "lit")) {
            return None;
        }
        let last = ev.segs.last()?;
        if !pairs.iter().any(|(_, b)| b == last) && !self.names.binds_head(&ev.file, &ev.segs) {
            return None;
        }
        let c = self.canon(ev);
        pairs
            .iter()
            .find(|(a, b)| {
                c.iter()
                    .any(|p| p.len() >= 2 && &p[p.len() - 2] == a && &p[p.len() - 1] == b)
            })
            .cloned()
    }
}

/// HRK's census (HRK1 + HRKQ, SV-5) over `srcs` OUTSIDE lexscope: (file, fn, entry) -> calls — a
/// simple entry by k1, a `Type::fn` entry by its last two segments (k2) ; fn = the event's owner.
fn hrk_census_of(
    srcs: &[Src],
    simple: &[&str],
    qual: &[(String, String)],
) -> BTreeMap<String, usize> {
    let r = site_walk(srcs);
    let simple: Vec<String> = simple.iter().map(|s| s.to_string()).collect();
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for ev in &r.events {
        if in_lexscope(&ev.file) {
            continue;
        }
        let hit = r
            .k1(ev, &simple)
            .or_else(|| r.k2(ev, qual, false).map(|(a, b)| format!("{a}::{b}")));
        if let Some(h) = hit {
            *rows
                .entry(format!("{}\t{}\t{h}", ev.file, ev.owner))
                .or_default() += 1;
        }
    }
    rows
}

/// HTWO's arms (the DEFINITION scan, kept): every arm of each listed enum found in `srcs`.
fn htwo_arms(srcs: &[Src]) -> BTreeMap<String, Vec<String>> {
    let mut arms: BTreeMap<String, Vec<String>> = BTreeMap::new();
    struct E<'o>(&'o mut BTreeMap<String, Vec<String>>);
    impl<'a> Visit<'a> for E<'_> {
        fn visit_item_enum(&mut self, e: &'a syn::ItemEnum) {
            let n = e.ident.to_string();
            if HTWO_ENUMS.iter().any(|(_, x)| *x == n) {
                self.0
                    .entry(n)
                    .or_default()
                    .extend(e.variants.iter().map(|v| v.ident.to_string()));
            }
        }
    }
    for s in srcs {
        E(&mut arms).visit_file(&s.file);
    }
    arms
}

/// HTWO's census of the arms (k3, SV-5) over `srcs`: (holder, form, file, fn) -> producers — a
/// call, a value or a struct literal some canon of which ends in `Enum::Arm`, Arm an arm of the
/// enum's definition.
fn htwo_census_of(srcs: &[Src]) -> BTreeMap<String, usize> {
    let arms = htwo_arms(srcs);
    let pairs: Vec<(String, String)> = arms
        .iter()
        .flat_map(|(e, v)| v.iter().map(move |a| (e.clone(), a.clone())))
        .collect();
    let r = site_walk(srcs);
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for ev in &r.events {
        if let Some((t, a)) = r.k2(ev, &pairs, true) {
            let h = HTWO_ENUMS
                .iter()
                .find(|(_, x)| *x == t)
                .map(|(h, _)| *h)
                .unwrap_or("?");
            *rows
                .entry(format!("{h}\t{t}::{a}\t{}\t{}", ev.file, ev.owner))
                .or_default() += 1;
        }
    }
    rows
}

/// HTWO's census of the heads (HEAD, k1, SV-5) over `srcs`: (holder, head, file, fn) -> calls.
fn head_census_of(srcs: &[Src]) -> BTreeMap<String, usize> {
    let r = site_walk(srcs);
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for (h, heads) in HTWO_HEADS {
        let watch: Vec<String> = heads.iter().map(|x| x.to_string()).collect();
        for ev in &r.events {
            if let Some(c) = r.k1(ev, &watch) {
                *rows
                    .entry(format!("{h}\t{c}\t{}\t{}", ev.file, ev.owner))
                    .or_default() += 1;
            }
        }
    }
    rows
}

/// HWRAP's HBR members that SURF_LEAVE names `Type::m`: (Type, m) (§5.2 Q-NAMERES S5.3, premise 2 F1). Such a member is a
/// method: a method call `.m(..)` reaches it, and a path only as `Type::m` (k2: `Self::m`, an alias, through canon) ; a
/// one-segment path `m` (a parameter, a local, a free fn of that name) is not it. By the simple name alone, L16's
/// `Use::spelling` made rtn.rs's parameter `spelling`, read as a value, three rows of fns that call no such method.
fn hwrap_qualified() -> Vec<(String, String)> {
    surf_rows("SURF_LEAVE")
        .iter()
        .filter(|r| r[0] != "L0")
        .filter_map(|r| {
            let (t, m) = r[1].rsplit_once("::")?;
            Some((
                t.rsplit("::").next().unwrap_or(t).to_string(),
                m.to_string(),
            ))
        })
        .collect()
}

/// HWRAP's census (k1, SV-5 ; premise21i N4 / N6) over the lexscope files of `srcs` (tests.rs
/// out): an event whose fn stack holds a crate-visible fn is that fn's — the OUTERMOST one, by its
/// bare ident (a nested fn's call is the visible fn's) — and a call of a group's name, the fn's own
/// name not one of the group: (group, file, fn, callee) -> calls.
fn hwrap_census_of(srcs: &[Src], groups: &[(&str, Vec<String>)]) -> BTreeMap<String, usize> {
    hwrap_census_q(srcs, groups, &hwrap_qualified())
}

/// HWRAP's census with the qualified members `qual` of its group HBR
fn hwrap_census_q(
    srcs: &[Src],
    groups: &[(&str, Vec<String>)],
    qual: &[(String, String)],
) -> BTreeMap<String, usize> {
    let r = site_walk(srcs);
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    for ev in &r.events {
        if !in_lexscope(&ev.file) || ev.file.ends_with("tests.rs") {
            continue;
        }
        let Some((f, _, _)) = ev.fns.iter().find(|f| f.2) else {
            continue;
        };
        for (g, names) in groups {
            if names.contains(f) {
                continue;
            }
            if let Some(c) = r.k1(ev, names) {
                if *g == "HBR" && ev.kind != "method" {
                    let pairs: Vec<(String, String)> =
                        qual.iter().filter(|(_, m)| *m == c).cloned().collect();
                    if !pairs.is_empty() && r.k2(ev, &pairs, false).is_none() {
                        continue;
                    }
                }
                *rows
                    .entry(format!("{g}\t{}\t{f}\t{c}", ev.file))
                    .or_default() += 1;
            }
        }
    }
    rows
}

/// FORMS (DELTA21I I2.5, DELTA21J S14 ; S11-H S15 ; S11-I S16 S17): the spellings and positions u9's engines are tested on,
/// one cell per (form, engine) pair.
const FORMS: &[(&str, &str)] = &[
    ("K1", "a call"),
    ("K2", "a method call"),
    ("K3", "`T::f(x)`"),
    ("K4", "the name as a value"),
    ("K5", "a brace-built arm"),
    ("S1", "`Self::`"),
    ("S2", "a `use` of the item"),
    ("S3", "a `use` group"),
    ("S4", "a `use` glob"),
    ("S5", "`use .. as` at file level"),
    ("S6", "`use .. as` in the fn"),
    ("S7", "`{self as Z}`"),
    (
        "S8",
        "an alias bound twice in the file, the other target first and last",
    ),
    ("S9", "a `type` alias"),
    ("S10", "a crate-visible alias used in another file"),
    ("S11", "`<T>::`"),
    ("S12", "a turbofish"),
    (
        "S13",
        "a crate-visible import used through a glob in another file",
    ),
    ("S14", "a `super::` head"),
    ("S15", "a crate-visible alias named by its path `crate::Z`"),
    (
        "S16",
        "a crate-visible alias of the parent module named by its path `super::Z`",
    ),
    ("S17", "a file's alias named by its path `self::Z`"),
    ("M0", "a comma macro's argument"),
    ("M1", "`matches!`'s scrutinee"),
    ("M2", "`matches!`'s guard"),
    ("M3e", "`m![e; n]`'s e"),
    ("M3n", "`m![e; n]`'s n"),
    ("M4", "a non-comma macro's first expression"),
    ("P1", "a closure"),
    ("P2", "a nested fn"),
    ("P3", "a file-level const"),
    ("P4", "an impl const"),
    ("P5", "a fn-local const"),
    ("P6", "a paren callee"),
    ("P7", "an item in a `const { }` block"),
];

/// One engine of FORM_ENGINES: its target kind (k1 a simple name, k2 `Type::fn`, k3
/// `Enum::Arm`), the target, and where the target lives.
struct FormEng {
    id: &'static str,
    kind: &'static str,
    item: &'static str,
    qual: &'static str,
    qpath: &'static str,
}

/// FORM_ENGINES (DELTA21I I2.5): u9's five engines, each by one target of its kind ; the census
/// fn of each is form_census's arm.
const FORM_ENGINES: &[FormEng] = &[
    FormEng {
        id: "HRK1",
        kind: "k1",
        item: "rtn_show",
        qual: "",
        qpath: "crate::lexscope",
    },
    FormEng {
        id: "HRKQ",
        kind: "k2",
        item: "new",
        qual: "RtnSpelledMap",
        qpath: "crate::lexscope",
    },
    FormEng {
        id: "HTWO",
        kind: "k3",
        item: "Text",
        qual: "InlineEntry",
        qpath: "crate",
    },
    FormEng {
        id: "HEAD",
        kind: "k1",
        item: "with_default_arg_scope",
        qual: "",
        qpath: "crate::lexscope",
    },
    FormEng {
        id: "HWRAP",
        kind: "k1",
        item: "with_scope",
        qual: "",
        qpath: "crate::lexscope",
    },
];

/// admit(form, engine), the ONE rule of which pairs are cells ; Err is the reason a pair is `n/a`
/// (J1.4: every pair has a row). S11-I: a reason is either the error rustc prints for the form
/// written on the engine's REAL target at its real path (rtn_show in crate::lexscope ;
/// RtnSpelledMap::new ; InlineEntry::Text ; with_default_arg_scope and with_scope, inherent
/// methods of Elaborator — the compile probes named in the reason), or what
/// form_matrix_every_pair_is_pinned measures on every run (K3 for a pair target ; P3 / P4 for
/// HWRAP).
fn admit(form: &str, e: &FormEng) -> Result<(), &'static str> {
    match (e.id, form) {
        ("HRK1", "K5") => Err("rustc E0574 \"expected struct, variant or union type, found function \
             `crate::lexscope::rtn_show`\" (probe K5-k1-HRK1)"),
        ("HEAD" | "HWRAP" | "HRKQ", "K5") => Err("rustc E0223 \"ambiguous associated type\" (probes \
             K5-k1-HEAD, K5-k1-HWRAP, K5-k2-HRKQ)"),
        ("HRK1", "S9") => Err("rustc E0573 \"expected type, found function `crate::lexscope::rtn_show`\", \
             and of its module \"expected type, found module `crate::lexscope`\" (probes S9fn-k1-HRK1, \
             S9-k1-HRK1)"),
        ("HRK1", "S12") => Err("rustc E0107 \"function takes 0 generic arguments but 1 generic argument \
             was supplied\" (probe S12-k1-HRK1)"),
        ("HRKQ", "K2") => Err("rustc E0599 \"no method named `new` found for reference \
             `&RtnSpelledMap<u8>` in the current scope\" (probe K2-k2-HRKQ)"),
        ("HTWO", "K2") => Err("rustc E0599 \"no method named `Text` found for reference `&InlineEntry` \
             in the current scope\" (probe K2-k3-HTWO)"),
        ("HRKQ" | "HTWO", "K3") => Err("measured: for a pair target `T::f(x)` is K1's template text \
             (`Type::item(x)`), the K1 cell (form_matrix checks it)"),
        ("HRKQ", "S2" | "S3" | "S4" | "S13") => Err("rustc E0432 \"unresolved import \
             `crate::lexscope::RtnSpelledMap`\": `RtnSpelledMap` is a struct, not a module (probes \
             S2-k2-HRKQ, S3-k2-HRKQ, S4-k2-HRKQ, S13-k2-HRKQ)"),
        ("HTWO", "S12") => Err("rustc E0107 \"enum takes 0 generic arguments but 1 generic argument was \
             supplied\" (probe S12-k3-HTWO)"),
        ("HWRAP", "P3" | "P4") => Err("measured: hwrap_census_of on the template gives no row, HWRAP's \
             row being the outermost crate-visible fn and a const outside every fn having none \
             (form_matrix checks it) ; rustc E0015 was measured for a call of with_scope in a \
             `const fn` body (probe P3c-k1-HWRAP), not on this template"),
        _ => Ok(()),
    }
}

/// The files of one cell (the user file first) and the owner its row must carry: the form's
/// template with the engine's target, or (`decoy`) the negative twin — the same template with
/// `<item>_zz`, a name of the same shape that is no target.
fn form_plant(form: &str, e: &FormEng, decoy: bool) -> (Vec<(String, String)>, String) {
    let it = if decoy {
        format!("{}_zz", e.item)
    } else {
        e.item.to_string()
    };
    let k1 = e.kind == "k1";
    let q = e.qual;
    let qp = format!("{}::{q}", e.qpath);
    let callee = if k1 { it.clone() } else { format!("{q}::{it}") };
    let call = format!("{callee}(x)");
    let xp = if k1 {
        format!("{}::{it}", e.qpath)
    } else {
        format!("{qp}::{it}")
    };
    let z = if k1 { "zq" } else { "Zq" };
    let at = if k1 { xp.clone() } else { qp.clone() };
    let acall = if k1 {
        "zq(x)".to_string()
    } else {
        format!("Zq::{it}(x)")
    };
    let other = if k1 {
        "crate::m::other"
    } else {
        "crate::m::Other"
    };
    let host_ty = if k1 { "Host" } else { q };
    let user = if e.id == "HWRAP" {
        "lexscope/user.rs"
    } else {
        "user.rs"
    };
    let host = |body: &str| format!("pub(crate) fn host(x: u32) {{\n    {body}\n}}\n");
    let mut owner = "host".to_string();
    let inner = if e.id == "HWRAP" {
        "host"
    } else {
        "host::inner"
    };
    let mut extra: Vec<(String, String)> = Vec::new();
    let text = match form {
        "K1" => host(&format!("let _ = {call};")),
        "K2" => host(&format!("let _ = x.{it}();")),
        "K3" => host(&format!("let _ = Host::{it}(x);")),
        "K4" => host(&format!("let _f = {callee};")),
        "K5" => host(&format!("let _ = {q}::{it} {{ 0: x }};")),
        "S1" => format!(
            "impl {host_ty} {{\n    pub(crate) fn host(x: u32) {{\n        let _ = Self::{it}(x);\n    }}\n}}\n"
        ),
        "S2" => format!("use {xp};\n{}", host(&format!("let _ = {it}(x);"))),
        "S3" => {
            let g = if k1 {
                format!("{}::{{other, {it}}}", e.qpath)
            } else {
                format!("{qp}::{{Key, {it}}}")
            };
            format!("use {g};\n{}", host(&format!("let _ = {it}(x);")))
        }
        "S4" => {
            let g = if k1 { e.qpath.to_string() } else { qp.clone() };
            format!("use {g}::*;\n{}", host(&format!("let _ = {it}(x);")))
        }
        "S5" => format!("use {at} as {z};\n{}", host(&format!("let _ = {acall};"))),
        "S6" => host(&format!("use {at} as {z};\n    let _ = {acall};")),
        "S7" => {
            // the target's parent imported by `{self as Zq}`: k1 its module (qpath), a pair its type
            let pa = if k1 { e.qpath.to_string() } else { qp.clone() };
            format!(
                "use {pa}::{{self as Zq}};\n{}",
                host(&format!("let _ = Zq::{it}(x);"))
            )
        }
        "S8" => format!(
            "fn f0() {{\n    use {other} as {z};\n}}\n{}fn f2() {{\n    use {other} as {z};\n}}\n",
            host(&format!("use {at} as {z};\n    let _ = {acall};"))
        ),
        "S9" => {
            // a `type` alias of the target's type: k1 the Host type its method lives in, a pair its type
            let ty = if k1 { format!("crate::{host_ty}") } else { qp.clone() };
            format!(
                "type Zq = {ty};\n{}",
                host(&format!("let _ = Zq::{it}(x);"))
            )
        }
        "S10" => {
            extra.push((
                "alias.rs".to_string(),
                format!("pub(crate) use {at} as {z};\n"),
            ));
            format!(
                "use crate::alias::{z};\n{}",
                host(&format!("let _ = {acall};"))
            )
        }
        "S15" => {
            extra.push((
                "lib.rs".to_string(),
                format!("pub(crate) use {at} as {z};\n"),
            ));
            host(&format!("let _ = crate::{acall};"))
        }
        "S16" => {
            // the alias in the user file's PARENT module file, named through `super::`
            let parent = if e.id == "HWRAP" {
                "lexscope/mod.rs"
            } else {
                "lib.rs"
            };
            extra.push((parent.to_string(), format!("pub(crate) use {at} as {z};\n")));
            host(&format!("let _ = super::{acall};"))
        }
        "S17" => format!(
            "use {at} as {z};\n{}",
            host(&format!("let _ = self::{acall};"))
        ),
        "S11" => host(&format!("let _ = <{host_ty}>::{it}(x);")),
        "S12" => {
            if k1 {
                host(&format!("let _ = {it}::<u8>(x);"))
            } else {
                host(&format!("let _ = {q}::<u8>::{it}(x);"))
            }
        }
        "S13" => {
            extra.push(("alias.rs".to_string(), format!("pub(crate) use {xp};\n")));
            format!(
                "use crate::alias::*;\n{}",
                host(&format!("let _ = {it}(x);"))
            )
        }
        "S14" => {
            let p = if k1 {
                format!("super::lexscope::{it}")
            } else if e.qpath == "crate" {
                format!("super::{q}::{it}")
            } else {
                format!("super::lexscope::{q}::{it}")
            };
            host(&format!("let _ = {p}(x);"))
        }
        "M0" => host(&format!("println!(\"{{}}\", {call});")),
        "M1" => host(&format!("let _ = matches!({call}, _);")),
        "M2" => host(&format!("let _ = matches!(x, _ if {call} == 0);")),
        "M3e" => host(&format!("let _ = vec![{call}; 2];")),
        "M3n" => host(&format!("let _ = vec![0u8; {call}];")),
        "M4" => host(&format!("zq!({call} => x);")),
        "P1" => host(&format!("let _c = |x: u32| {call};")),
        "P2" => {
            owner = inner.to_string();
            host(&format!("fn inner(x: u32) {{\n        let _ = {call};\n    }}"))
        }
        "P3" => {
            owner = "const C".to_string();
            format!("const C: u32 = {callee}(1);\n")
        }
        "P4" => {
            owner = "const C".to_string();
            format!("impl {host_ty} {{\n    const C: u32 = {callee}(1);\n}}\n")
        }
        "P5" => host(&format!("const C: u32 = {callee}(1);")),
        "P6" => host(&format!("let _ = ({callee})(x);")),
        "P7" => {
            owner = inner.to_string();
            host(&format!(
                "let _ = const {{\n        fn inner(x: u32) -> u32 {{\n            let _ = {call};\n            0\n        }}\n        0\n    }};"
            ))
        }
        f => panic!("FORM_MATRIX: no template for form {f}"),
    };
    let mut files = vec![(user.to_string(), text)];
    files.extend(extra);
    (files, owner)
}

/// The row a READ cell must give: exactly this key, count 1.
fn form_row(e: &FormEng, file: &str, owner: &str) -> String {
    match e.id {
        "HRK1" => format!("{file}\t{owner}\t{}", e.item),
        "HRKQ" => format!("{file}\t{owner}\t{}::{}", e.qual, e.item),
        "HTWO" => format!("T1\t{}::{}\t{file}\t{owner}", e.qual, e.item),
        "HEAD" => format!("T2\t{}\t{file}\t{owner}", e.item),
        "HWRAP" => format!("HK\t{file}\t{owner}\t{}", e.item),
        x => panic!("FORM_MATRIX: no row shape for engine {x}"),
    }
}

/// The matrix's defs file: InlineEntry's definition (HTWO's arms come from the definition scan).
const FORM_DEFS: &str = "pub(crate) enum InlineEntry {\n    Text(String),\n    Key(RtnKey),\n}\n";

fn form_srcs(files: &[(String, String)]) -> Vec<Src> {
    std::iter::once(("lib.rs".to_string(), FORM_DEFS.to_string()))
        .chain(files.iter().cloned())
        .map(|(rel, text)| Src {
            file: syn::parse_file(&text).unwrap_or_else(|err| {
                panic!("FORM_MATRIX: the template of {rel} does not parse: {err}\n{text}")
            }),
            rel,
            text,
        })
        .collect()
}

/// Every (form, engine) pair: (form, engine, verdict) — READ, MISS, EXTRA <rows>, n/a: <reason>,
/// each admitted cell with ` TWIN-LOUD <rows>` when its negative twin gives a row.
/// One engine's census over a cell's sources: (row key -> count).
type FormCensus = dyn Fn(&FormEng, &[Src]) -> BTreeMap<String, usize>;

fn form_cells(census: &FormCensus) -> Vec<String> {
    let mut out = Vec::new();
    for (form, _) in FORMS {
        for e in FORM_ENGINES {
            let v = match admit(form, e) {
                Err(why) => format!("n/a: {why}"),
                Ok(()) => {
                    let (files, owner) = form_plant(form, e, false);
                    let want = form_row(e, &files[0].0, &owner);
                    let got = census(e, &form_srcs(&files));
                    let show = |m: &BTreeMap<String, usize>| {
                        m.iter()
                            .map(|(k, n)| format!("[{} {n}]", k.replace('\t', " · ")))
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    let mut v = if got.len() == 1 && got.get(&want) == Some(&1) {
                        "READ".to_string()
                    } else if got.is_empty() {
                        "MISS".to_string()
                    } else {
                        format!("EXTRA {}", show(&got))
                    };
                    let (tf, _) = form_plant(form, e, true);
                    let twin = census(e, &form_srcs(&tf));
                    if !twin.is_empty() {
                        v.push_str(&format!(" TWIN-LOUD {}", show(&twin)));
                    }
                    v
                }
            };
            out.push(format!("{form}\t{}\t{v}", e.id));
        }
    }
    out
}

/// FORM_MATRIX's COUNTS line, printed from admit() (no hand total).
fn form_counts() -> String {
    let pairs = FORMS.len() * FORM_ENGINES.len();
    let cells = FORMS
        .iter()
        .flat_map(|(f, _)| FORM_ENGINES.iter().map(move |e| admit(f, e).is_ok()))
        .filter(|ok| *ok)
        .count();
    format!(
        "forms={} engines={} pairs={pairs} cells={cells} na={}",
        FORMS.len(),
        FORM_ENGINES.len(),
        pairs - cells
    )
}

/// SITE-ALL (DELTA21J J1.3) over `srcs`: the A / B / NOFN difference lines (none = equal) and the walk.
fn site_all(srcs: &[Src]) -> (Vec<String>, SiteRead) {
    let r = site_walk(srcs);
    let rt = ref_trace(srcs);
    let mut msgs = Vec::new();
    let at = |v: &[String], i: usize| {
        v.iter()
            .skip(i)
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let first = |a: &[String], b: &[String]| {
        (0..a.len().max(b.len()))
            .find(|&i| a.get(i) != b.get(i))
            .unwrap_or(0)
    };
    for s in srcs {
        let a = &rt[&s.rel];
        let b = &r.trace[&s.rel];
        if a != b {
            let i = first(a, b);
            msgs.push(format!(
                "SITE-ALL A DIFF {} @{i} ref [{}] site [{}]",
                s.rel,
                at(a, i),
                at(b, i)
            ));
        }
        let proj = |t: &String| -> Option<String> {
            let (v, rest) = t.split_once('@')?;
            if !matches!(v, "Path" | "MethodCall" | "Struct") {
                return None;
            }
            Some(format!("{v}:{}", rest.split_once(':')?.1))
        };
        let rb: Vec<String> = a.iter().filter_map(proj).collect();
        let eb: Vec<String> = r
            .events
            .iter()
            .filter(|e| e.file == s.rel)
            .map(|e| {
                let v = match e.kind {
                    "method" => "MethodCall",
                    "lit" => "Struct",
                    _ => "Path",
                };
                format!("{v}:{}", e.own)
            })
            .collect();
        if rb != eb {
            let i = first(&rb, &eb);
            msgs.push(format!(
                "SITE-ALL B DIFF {} @{i} ref [{}] site [{}]",
                s.rel,
                at(&rb, i),
                at(&eb, i)
            ));
        }
    }
    for n in &r.nofn {
        msgs.push(format!("SITE-ALL NOFN {}", n.replace('\t', " ")));
    }
    (msgs, r)
}

/// OPQ's name set (premise21j N-6), built from the engines' own sources: HRK's derived entries and
/// HRK_NAMED, HTWO_HEADS, HTWO_ENUMS, hwrap_groups ; a pair target (`Type::fn`, `Enum::Arm`)
/// meets an identifier by its type.
fn opq_names() -> BTreeSet<String> {
    let mut n = BTreeSet::new();
    let mut e = hrk_entries_of(&lexscope_texts());
    for (x, _) in HRK_NAMED {
        e.insert(x.to_string());
    }
    for x in e {
        match x.split_once("::") {
            Some((t, _)) => n.insert(t.to_string()),
            None => n.insert(x),
        };
    }
    for (_, hs) in HTWO_HEADS {
        n.extend(hs.iter().map(|s| s.to_string()));
    }
    for (_, x) in HTWO_ENUMS {
        n.insert(x.to_string());
    }
    for (_, g) in hwrap_groups() {
        n.extend(g);
    }
    n
}

/// OPQ (premise21j N-6): every (where, identifier) of a walk's unread token streams (SITE_MAC's
/// unread macros and `macro_rules` bodies, SITE_OPAQUE's streams ; token_idents, groups included)
/// that is a name of `names`, as `<where>\t<ident>`.
fn opq_hits_of(r: &SiteRead, names: &BTreeSet<String>) -> Vec<String> {
    r.unread
        .iter()
        .flat_map(|(w, ids)| ids.iter().map(move |i| (w, i)))
        .filter(|(_, i)| names.contains(*i))
        .map(|(w, i)| format!("{w}\t{i}"))
        .collect()
}

/// form_census: FORM_ENGINES' census fns, each over the cell's `&[Src]` (the real engines, called
/// with the cell's one target).
fn form_census(e: &FormEng, srcs: &[Src]) -> BTreeMap<String, usize> {
    match e.id {
        "HRK1" => hrk_census_of(srcs, &[e.item], &[]),
        "HRKQ" => hrk_census_of(srcs, &[], &[(e.qual.to_string(), e.item.to_string())]),
        "HTWO" => htwo_census_of(srcs),
        "HEAD" => head_census_of(srcs),
        "HWRAP" => hwrap_census_of(srcs, &[("HK", vec![e.item.to_string()])]),
        x => panic!("FORM_MATRIX: no census for engine {x}"),
    }
}

/// SITE-ALL's fixture (DELTA21J J1.3): one text holding the expression variants the parser makes
/// from source, a `#[cfg(test)]` item, an unread macro, a guard, `vec![e; n]`, a nested fn, consts,
/// an impl and a stray `;` (premise21j N-10: syn may make a Verbatim node from source) ; the variant set of its RefV trace is pinned (SITE_FIXTURE_VARIANTS, a hand list,
/// with the syn version it was read on).
const SITE_ALL_FIXTURE: &str = "use crate::InlineEntry as E;\n\
const C: u32 = f(1);\n\
static S: u32 = 2;\n\
#[derive(Debug)]\n\
struct P { a: u32 }\n\
trait T { const K: u32 = 3; fn d(&self) -> u32 { self.k() } fn n(&self); }\n\
impl P { const Q: u32 = 4; pub(crate) fn m(&mut self, x: u32) -> u32 { self.a = x; self.a } }\n\
mod inner { pub(crate) fn g() {} }\n\
#[cfg(test)]\n\
mod tests { fn t() { cut(); } }\n\
async fn h(v: Vec<u32>, mut x: u32) -> Result<u32, ()> {\n\
    let a = [1, 2];\n\
    let b = (a[0] + 1) as u32;\n\
    let c = |y: u32| y * 2;\n\
    let p = P { a: b };\n\
    let r = &p;\n\
    let _ = &raw const b;\n\
    let _ = -b;\n\
    if let Some(z) = v.first() { let _ = z; }\n\
    for i in 0..2 { if i == 1 { continue; } else { break; } }\n\
    while b > 0 { break; }\n\
    loop { break; }\n\
    let m = match b { 0 => 1, n if f(n) == 2 => n, _ => 0 };\n\
    let _ = matches!(b, 1 | 2 if f(b) > 0);\n\
    let _ = vec![f(1); g(2)];\n\
    let _ = format!(\"{} {}\", vec![1, 2].len(), m);\n\
    zz!(f(3) => b);\n\
    let _ = <P>::m;\n\
    let _ = E::Text(String::new());\n\
    let _ = async { 1 }.await;\n\
    let _ = unsafe { 1 };\n\
    let _ = const { 1 };\n\
    let _ = { fn nested() -> u32 { k() } nested() };\n\
    let _ = h2()?;\n\
    let _ = (1, 2);;\n\
    let _ = 1..=2;\n\
    let _ = r.a + c(1);\n\
    x = 1;\n\
    return Ok(x);\n\
}\n";

/// The syn versions Cargo.lock holds (SITE-ALL's fixture is read against them).
fn syn_versions() -> BTreeSet<String> {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let text = std::fs::read_to_string(&lock).expect("read Cargo.lock");
    let lines: Vec<&str> = text.lines().collect();
    lines
        .windows(2)
        .filter(|w| w[0] == "name = \"syn\"")
        .filter_map(|w| w[1].strip_prefix("version = \""))
        .map(|v| v.trim_end_matches('"').to_string())
        .collect()
}

fn site_fixture_src() -> Src {
    Src {
        rel: "fixture.rs".to_string(),
        text: SITE_ALL_FIXTURE.to_string(),
        file: syn::parse_file(SITE_ALL_FIXTURE).expect("parse SITE-ALL's fixture"),
    }
}

#[test]
fn site_all_the_reader_is_syns_traversal() {
    // §5.2 Q-RTNSCOPE RS1 u9 S11-H (DELTA21J J1.3, TW21J-1): on every file load_src loads and on
    // the fixture, SiteV's pre-order TRACE equals RefV's (A), its events equal RefV's Path /
    // MethodCall / Struct sub-trace (B), and every fn with a body SiteV enters is one of hf_fns'
    // (NOFN). C is SITE_MAC's `split` rows (site_tables_are_pinned).
    let srcs = load_src();
    let (mut msgs, r) = site_all(&srcs);
    let fx = site_fixture_src();
    let (fm, fr) = site_all(std::slice::from_ref(&fx));
    msgs.extend(fm.into_iter().map(|m| format!("FIXTURE {m}")));
    for k in fr.mac.keys().filter(|k| k.starts_with("split")) {
        msgs.push(format!("FIXTURE SITE-ALL C {}", k.replace('\t', " ")));
    }
    let variants: BTreeSet<String> = ref_trace(std::slice::from_ref(&fx))
        .values()
        .flatten()
        .map(|t| t.split('@').next().unwrap_or("").to_string())
        .collect();
    let syn = syn_versions();
    let got = format!(
        "syn={} variants={}",
        syn.iter().cloned().collect::<Vec<_>>().join(","),
        variants.iter().cloned().collect::<Vec<_>>().join(",")
    );
    let lines = vec![
        format!(
            "files={} events={} trace={} fixture_trace={}",
            srcs.len(),
            r.events.len(),
            r.trace.values().map(Vec::len).sum::<usize>(),
            fr.trace.values().map(Vec::len).sum::<usize>()
        ),
        got.clone(),
    ];
    dump("SITE_ALL", "line", &lines);
    let want = tables::get("SITE_FIXTURE_VARIANTS");
    if got != want {
        msgs.push(format!(
            "SITE_FIXTURE_VARIANTS table [{want}] now [{got}] — a syn update or a fixture edit: re-run G1 G2 \
             G3 (DELTA21J J1.0) on the new gen/visit.rs, then set the line"
        ));
    }
    finish("SITE-ALL", &msgs);
}

#[test]
fn site_tables_are_pinned() {
    // §5.2 Q-RTNSCOPE RS1 u9 S11-H (DELTA21J J1.1 C3 C4 C5 C6 OPQ, J1.3): what SiteV does not read,
    // by name and count — SITE_MAC (an unread macro by name, a `macro_rules!` body by its leaf
    // tokens, a `split` row where site_mac's expressions are not the top-level segments: SITE-ALL C),
    // SITE_CUT (every item not entered), SITE_OPAQUE (attribute arguments by name ; a non-empty
    // Verbatim ; OPQ, a target name in any unread token stream).
    let srcs = load_src();
    let r = site_walk(&srcs);
    let names = opq_names();
    let mut opaque: BTreeMap<String, usize> = r.opaque.clone();
    opaque.entry("verbatim\t-".to_string()).or_default();
    let opq_hits = opq_hits_of(&r, &names);
    opaque.insert(
        "opq\ttarget names in unread tokens".to_string(),
        opq_hits.len(),
    );
    let mut msgs = Vec::new();
    for (name, rows, cols) in [
        ("SITE_MAC", &r.mac, 5),
        ("SITE_CUT", &r.cut, 5),
        ("SITE_OPAQUE", &opaque, 3),
    ] {
        let dumped: Vec<String> = rows.iter().map(|(k, n)| format!("{k}\t{n}")).collect();
        dump(name, "row\tn", &dumped);
        let got: BTreeMap<String, String> = rows
            .iter()
            .map(|(k, n)| (k.clone(), n.to_string()))
            .collect();
        let mut want = BTreeMap::new();
        for row in table(&tables::get(name)) {
            assert_eq!(
                row.len(),
                cols,
                "{name} row has {} columns, not {cols}: {row:?}",
                row.len()
            );
            want.insert(row[..cols - 1].join("\t"), row[cols - 1].clone());
        }
        msgs.extend(diff_rows(
            name,
            &got,
            &want,
            "a site SiteV does not read: read its tokens — a watched name inside is a hidden site (name \
             it in the engine's table or make the shape readable) ; else set the row with its reason",
            "STALE: the unread site is gone — remove the row",
        ));
    }
    dump("SITE_OPQ_HITS", "where\tident", &opq_hits);
    finish("SITE", &msgs);
}

#[test]
fn form_matrix_every_pair_is_pinned() {
    // §5.2 Q-RTNSCOPE RS1 u9 S11-H (DELTA21I I2.5, DELTA21J J1.4, C8 C14): every (form, engine) pair
    // is a row — READ (the planted site is exactly one row, count 1, the expected owner, and the
    // negative twin gives none) or `n/a: <admit()'s reason>` ; an admitted cell that is not READ
    // fails whatever the table says.
    let cells = form_cells(&form_census);
    dump("FORM_MATRIX", "form\tengine\tverdict", &cells);
    let mut msgs = Vec::new();
    for c in &cells {
        let v = c.rsplit('\t').next().unwrap_or("");
        if v != "READ" && !v.starts_with("n/a: ") {
            msgs.push(format!(
                "FORM_MATRIX CELL  {}  — an admitted cell is not READ (MISS: the engine does not read the \
                 form ; EXTRA: another row or count ; TWIN-LOUD: the decoy name gives a row): the reader or \
                 the filter is wrong",
                c.replace('\t', " · ")
            ));
        }
    }
    let got: BTreeMap<String, String> = cells
        .iter()
        .map(|c| {
            let (k, v) = c.rsplit_once('\t').expect("a cell line");
            (k.to_string(), v.to_string())
        })
        .collect();
    let mut want = BTreeMap::new();
    for row in table(&tables::get("FORM_MATRIX")) {
        assert_eq!(
            row.len(),
            3,
            "FORM_MATRIX row has {} columns, not 3: {row:?}",
            row.len()
        );
        want.insert(row[..2].join("\t"), row[2].clone());
    }
    msgs.extend(diff_rows(
        "FORM_MATRIX",
        &got,
        &want,
        "a new (form, engine) pair: write its row (READ, or n/a with admit()'s reason)",
        "STALE: a pair no longer in FORMS x FORM_ENGINES — remove the row",
    ));
    // S11-I: the two n/a reasons that are measurements, measured here — K3 for a pair target is
    // K1's template text ; P3 / P4 give HWRAP no row.
    for e in FORM_ENGINES.iter().filter(|e| e.kind != "k1") {
        let k1 = &form_plant("K1", e, false).0[0].1;
        let k3 = format!("let _ = {}::{}(x);", e.qual, e.item);
        if !k1.contains(&k3) {
            msgs.push(format!(
                "FORM_MATRIX NA-MEASURE K3 {}: K1's template [{k1}] does not hold [{k3}] — K3's n/a reason is false",
                e.id
            ));
        }
    }
    for e in FORM_ENGINES.iter().filter(|e| e.id == "HWRAP") {
        for f in ["P3", "P4"] {
            let got = form_census(e, &form_srcs(&form_plant(f, e, false).0));
            if !got.is_empty() {
                msgs.push(format!(
                    "FORM_MATRIX NA-MEASURE {f} HWRAP: the census gives {got:?} — the n/a reason is false"
                ));
            }
        }
    }
    let counts = form_counts();
    let want_counts = tables::get("FORM_MATRIX_COUNTS");
    if counts != want_counts {
        msgs.push(format!(
            "FORM_MATRIX COUNTS table [{want_counts}] now [{counts}]"
        ));
    }
    finish("FORM_MATRIX", &msgs);
}

/// u9's fixture of HWRAP's WHY check (DELTA21H judge N8): three bad rows fail by name — a
/// `PINNED-BY:` whose fn is no watched name of that table, a `PINNED-BY:` of no table, a WHY of no
/// form ; `PINNED-BY:` with a watched fn, `NP:<id>` and `BASE` pass.
#[test]
fn hwrap_why_fixture() {
    let pin: Vec<(&str, Vec<String>)> = vec![("HK", vec!["with_scope".to_string()])];
    let row = |f: &str, why: &str| -> Vec<String> {
        ["HK", "lexscope/fx.rs", f, "with_scope", "1", why]
            .iter()
            .map(|s| s.to_string())
            .collect()
    };
    let bad = [
        row("w", "PINNED-BY:HK"),
        row("with_scope", "PINNED-BY:NOPE"),
        row("w", "because"),
    ];
    let msgs: Vec<String> = bad.iter().flat_map(|r| hwrap_why_check(r, &pin)).collect();
    assert_eq!(msgs.len(), 3, "HWRAP WHY FIXTURE: {msgs:?}");
    assert!(
        msgs.iter().all(|m| m.starts_with("HWRAP WHY ")),
        "HWRAP WHY FIXTURE: {msgs:?}"
    );
    for good in [
        row("with_scope", "PINNED-BY:HK"),
        row("w", "NP:NP21F-4"),
        row("w", "BASE"),
    ] {
        let m = hwrap_why_check(&good, &pin);
        assert!(m.is_empty(), "HWRAP WHY FIXTURE (good {good:?}): {m:?}");
    }
}

/// u9's fixture of HRK_UNWALKED's check (DELTA21H judge): a row whose sites rose fails ROSE ; one
/// that fell fails CHANGED ; equal passes.
#[test]
fn hrk_unwalked_rose_fixture() {
    let entries: BTreeSet<String> = ["rtn_key_unwalked".to_string()].into_iter().collect();
    let m = |code: usize, table: usize| {
        let unw: BTreeMap<String, usize> = [("rtn_key_unwalked".to_string(), code)]
            .into_iter()
            .collect();
        let pinned: BTreeMap<String, usize> = [("rtn_key_unwalked".to_string(), table)]
            .into_iter()
            .collect();
        hrk_unwalked_check(&["rtn_key_unwalked"], &unw, &pinned, &entries)
    };
    let rose = m(4, 3);
    assert!(
        rose.len() == 1 && rose[0].starts_with("HRK_UNWALKED ROSE "),
        "HRK_UNWALKED FIXTURE (rose): {rose:?}"
    );
    let fell = m(2, 3);
    assert!(
        fell.len() == 1 && fell[0].starts_with("HRK_UNWALKED CHANGED "),
        "HRK_UNWALKED FIXTURE (fell): {fell:?}"
    );
    assert!(m(3, 3).is_empty(), "HRK_UNWALKED FIXTURE (equal)");
}

/// u9's fixture of OPQ (judge u9b N2): a target name of u9's engines sitting inside a NESTED group
/// of an unread macro's tokens is one OPQ hit ; the same text with `<name>_zz` gives none
/// (token_idents' Group arm is what reaches it).
#[test]
fn opq_nested_group_fixture() {
    let names = opq_names();
    assert!(
        names.contains("rtn_show"),
        "OPQ FIXTURE: rtn_show is not in opq_names()"
    );
    let hits = |name: &str| {
        let text = format!("pub(crate) fn host() {{\n    zq!(a => {{ [({name}, 1)] }});\n}}\n");
        opq_hits_of(
            &site_walk(&form_srcs(&[("user.rs".to_string(), text)])),
            &names,
        )
    };
    let got = hits("rtn_show");
    assert_eq!(
        got,
        vec!["zq! user.rs\trtn_show".to_string()],
        "OPQ FIXTURE (a name in a nested group of an unread macro)"
    );
    let twin = hits("rtn_show_zz");
    assert!(twin.is_empty(), "OPQ FIXTURE (negative twin): {twin:?}");
}

// =====================================================================================
// §5.2 Q-SCOPEBIND B1-0: HT-GATHER (g1, g2) and HT-HAND (c1-c9, c5')
// =====================================================================================

/// §5.2 Q-SCOPEBIND B1-0's two home tests of the gathered bodies and of the certifies' hands.
///
/// HT-GATHER — what feeds the scoped set. g1: a syn census of non-test `src` for the calls of
/// the callees its pinned section names (less the fns defined in `block_local/certify.rs`, whose
/// calls are HT-HAND's) and for the uses of the names its name rows name, one row per use keyed
/// (kind, name, file, enclosing fn, access or enclosing loop), compared as a MULTISET with the
/// sections `SB_GATHER` (the rows copied from the grounding's T6 table, its cut) and
/// `SB_GATHER_U0` (the rows the unit's own first commit writes: its new certify fn, and the tokens
/// handed to it at a compute site). A use is one row per outermost node: an access nested inside a
/// row of the same name (a `let` whose initializer reads the field, a struct field whose type is
/// the type) is that row. g2, a token census of the same files (macro bodies included): (i) the
/// identifier tokens of the name-row names keyed (name, file, token before, token after) ==
/// `SB_GATHER_TOKENS` ; (ii) every token of a callee defined by a `fn` outside certify.rs is its
/// definition, a call row of g1 or a `use` ; (iii) inside the fn holding the calls of a callee
/// with no `fn` (a closure local), every token of it is its `let` or a call row of g1.
///
/// HT-HAND — a certify reads no Elaborator state. Over certify.rs: c1 no fn with a receiver ; c2
/// no `self` token ; c3 no `Elaborator` token but an `impl` header's self type and no `Self`
/// token but the head of a call path `Self::name(` ; c4 no fn with a type or const generic, an
/// `impl` / `dyn` / fn-pointer type or an Fn bound (a lifetime is allowed) ; c5 no
/// `thread_local` / `unsafe` token and no `static` token but a lifetime's. c5' the static items
/// and `thread_local!` calls of non-test src of elaborate and of the crates its `[dependencies]`
/// name by path == `SB_STATICS` (empty). c6 no `Elaborator` token in lexscope/body.rs and
/// block_local/decl_count.rs. c7 over non-test src, for the fns defined in certify.rs: no `self`
/// token and no closure in what a call hands one, no mention that is not a call or the
/// definition. c8 the calls outside certify.rs, (callee, file, enclosing fn, handed tokens) ==
/// `SB_HANDED`. c9 the enclosing fn of each of them is, exactly, a fn holding a compute call of
/// `SB_GATHER` or the fn its feed rows call.
///
/// NOT SEEN (REVIEW-ONLY): ambient state through std or an external crate ; an Elaborator-holding
/// alias, struct or closure built on purpose ; a local re-bound from `self` under a pinned name.
mod sb_b10 {
    use super::{dump, finish, load_src, src_dir, tables, Src};
    use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};
    use syn::visit::{self, Visit};
    use syn::{Expr, Pat};

    pub(super) const CERTIFY_RS: &str = "block_local/certify.rs";
    /// The compute fn whose call sites hold the gathered bodies, and the fn feeding one more.
    const COMPUTE: &str = "compute_scoped_block_locals";
    const FEED: &str = "feed_scoped_block_locals";

    // ---------------------------------------------------------------- token text
    /// A token for display, as proc_macro2 prints a stream (a space between tokens but after a
    /// joint punct).
    #[derive(Clone)]
    pub(super) enum Pt {
        W(String),
        P(char, bool),
        G(char, Vec<Pt>),
    }
    use Pt::{G, P, W};

    pub(super) fn show(v: &[Pt]) -> String {
        let mut s = String::new();
        let mut joint = false;
        for (i, t) in v.iter().enumerate() {
            if i != 0 && !joint {
                s.push(' ');
            }
            joint = false;
            match t {
                W(w) => s.push_str(w),
                P(c, j) => {
                    s.push(*c);
                    joint = *j;
                }
                G(d, inner) => {
                    let (o, c) = match d {
                        '(' => ("(", ")"),
                        '[' => ("[", "]"),
                        '{' => ("{ ", "}"),
                        _ => ("", ""),
                    };
                    s.push_str(o);
                    s.push_str(&show(inner));
                    if *d == '{' && !inner.is_empty() {
                        s.push(' ');
                    }
                    s.push_str(c);
                }
            }
        }
        s
    }

    fn short(s: String, n: usize) -> String {
        let s = s.replace(['\n', '\t'], " ");
        if s.chars().count() > n {
            format!("{}…", s.chars().take(n).collect::<String>())
        } else {
            s
        }
    }

    fn punct(o: &mut Vec<Pt>, s: &str) {
        let n = s.chars().count();
        for (i, c) in s.chars().enumerate() {
            o.push(P(c, i + 1 < n));
        }
    }

    fn comma_list<T>(
        items: impl Iterator<Item = T>,
        mut f: impl FnMut(T, &mut Vec<Pt>),
    ) -> Vec<Pt> {
        let mut o = Vec::new();
        for (i, it) in items.enumerate() {
            if i > 0 {
                o.push(P(',', false));
            }
            f(it, &mut o);
        }
        o
    }

    fn ts_pt(ts: &TokenStream) -> Vec<Pt> {
        ts.clone()
            .into_iter()
            .map(|tt| match tt {
                TokenTree::Ident(i) => W(i.to_string()),
                TokenTree::Punct(p) => P(p.as_char(), p.spacing() == Spacing::Joint),
                TokenTree::Literal(l) => W(l.to_string()),
                TokenTree::Group(g) => G(
                    match g.delimiter() {
                        Delimiter::Parenthesis => '(',
                        Delimiter::Bracket => '[',
                        Delimiter::Brace => '{',
                        Delimiter::None => ' ',
                    },
                    ts_pt(&g.stream()),
                ),
            })
            .collect()
    }

    fn path_pt(p: &syn::Path, o: &mut Vec<Pt>) {
        if p.leading_colon.is_some() {
            punct(o, "::");
        }
        for (i, s) in p.segments.iter().enumerate() {
            if i > 0 {
                punct(o, "::");
            }
            o.push(W(s.ident.to_string()));
            if let syn::PathArguments::AngleBracketed(a) = &s.arguments {
                if a.colon2_token.is_some() {
                    punct(o, "::");
                }
                generic_args_pt(a, o);
            }
        }
    }

    fn generic_args_pt(a: &syn::AngleBracketedGenericArguments, o: &mut Vec<Pt>) {
        o.push(P('<', false));
        for (i, g) in a.args.iter().enumerate() {
            if i > 0 {
                o.push(P(',', false));
            }
            match g {
                syn::GenericArgument::Lifetime(l) => {
                    o.push(P('\'', true));
                    o.push(W(l.ident.to_string()));
                }
                syn::GenericArgument::Type(t) => ty_pt(t, o),
                _ => o.push(W("<arg>".into())),
            }
        }
        o.push(P('>', false));
    }

    pub(super) fn ty_pt(t: &syn::Type, o: &mut Vec<Pt>) {
        match t {
            syn::Type::Path(p) => path_pt(&p.path, o),
            syn::Type::Reference(r) => {
                o.push(P('&', false));
                if let Some(l) = &r.lifetime {
                    o.push(P('\'', true));
                    o.push(W(l.ident.to_string()));
                }
                if r.mutability.is_some() {
                    o.push(W("mut".into()));
                }
                ty_pt(&r.elem, o);
            }
            syn::Type::Tuple(t) => o.push(G('(', comma_list(t.elems.iter(), ty_pt))),
            syn::Type::Slice(s) => {
                let mut i = Vec::new();
                ty_pt(&s.elem, &mut i);
                o.push(G('[', i));
            }
            syn::Type::Paren(p) => {
                let mut i = Vec::new();
                ty_pt(&p.elem, &mut i);
                o.push(G('(', i));
            }
            _ => o.push(W("<type>".into())),
        }
    }

    /// A type's token text with the spaces taken out (the grounding's `in_fn` form).
    pub(super) fn ty_ns(t: &syn::Type) -> String {
        let mut o = Vec::new();
        ty_pt(t, &mut o);
        show(&o).replace(' ', "")
    }

    fn bin_op(op: &syn::BinOp) -> &'static str {
        use syn::BinOp as B;
        match op {
            B::Add(_) => "+",
            B::Sub(_) => "-",
            B::Mul(_) => "*",
            B::Div(_) => "/",
            B::Rem(_) => "%",
            B::And(_) => "&&",
            B::Or(_) => "||",
            B::BitXor(_) => "^",
            B::BitAnd(_) => "&",
            B::BitOr(_) => "|",
            B::Shl(_) => "<<",
            B::Shr(_) => ">>",
            B::Eq(_) => "==",
            B::Lt(_) => "<",
            B::Le(_) => "<=",
            B::Ne(_) => "!=",
            B::Ge(_) => ">=",
            B::Gt(_) => ">",
            B::AddAssign(_) => "+=",
            B::SubAssign(_) => "-=",
            B::MulAssign(_) => "*=",
            B::DivAssign(_) => "/=",
            B::RemAssign(_) => "%=",
            B::BitXorAssign(_) => "^=",
            B::BitAndAssign(_) => "&=",
            B::BitOrAssign(_) => "|=",
            B::ShlAssign(_) => "<<=",
            B::ShrAssign(_) => ">>=",
            _ => "<op>",
        }
    }

    pub(super) fn expr_pt(e: &Expr, o: &mut Vec<Pt>) {
        match e {
            Expr::Path(p) => path_pt(&p.path, o),
            Expr::Lit(l) => o.push(W(match &l.lit {
                syn::Lit::Str(x) => x.token().to_string(),
                syn::Lit::Int(x) => x.token().to_string(),
                syn::Lit::Bool(x) => x.value.to_string(),
                syn::Lit::Char(x) => x.token().to_string(),
                syn::Lit::Float(x) => x.token().to_string(),
                syn::Lit::ByteStr(x) => x.token().to_string(),
                syn::Lit::Byte(x) => x.token().to_string(),
                _ => "<lit>".into(),
            })),
            Expr::Reference(r) => {
                o.push(P('&', false));
                if r.mutability.is_some() {
                    o.push(W("mut".into()));
                }
                expr_pt(&r.expr, o);
            }
            Expr::Field(f) => {
                expr_pt(&f.base, o);
                o.push(P('.', false));
                match &f.member {
                    syn::Member::Named(i) => o.push(W(i.to_string())),
                    syn::Member::Unnamed(i) => o.push(W(i.index.to_string())),
                }
            }
            Expr::MethodCall(m) => {
                expr_pt(&m.receiver, o);
                o.push(P('.', false));
                o.push(W(m.method.to_string()));
                if let Some(t) = &m.turbofish {
                    punct(o, "::");
                    generic_args_pt(t, o);
                }
                o.push(G('(', comma_list(m.args.iter(), expr_pt)));
            }
            Expr::Call(c) => {
                expr_pt(&c.func, o);
                o.push(G('(', comma_list(c.args.iter(), expr_pt)));
            }
            Expr::Paren(p) => {
                let mut i = Vec::new();
                expr_pt(&p.expr, &mut i);
                o.push(G('(', i));
            }
            Expr::Tuple(t) => {
                let mut i = comma_list(t.elems.iter(), expr_pt);
                if t.elems.len() == 1 {
                    i.push(P(',', false));
                }
                o.push(G('(', i));
            }
            Expr::Array(a) => o.push(G('[', comma_list(a.elems.iter(), expr_pt))),
            Expr::Index(x) => {
                expr_pt(&x.expr, o);
                let mut i = Vec::new();
                expr_pt(&x.index, &mut i);
                o.push(G('[', i));
            }
            Expr::Unary(u) => {
                o.push(P(
                    match u.op {
                        syn::UnOp::Deref(_) => '*',
                        syn::UnOp::Not(_) => '!',
                        _ => '-',
                    },
                    false,
                ));
                expr_pt(&u.expr, o);
            }
            Expr::Binary(b) => {
                expr_pt(&b.left, o);
                punct(o, bin_op(&b.op));
                expr_pt(&b.right, o);
            }
            Expr::Range(r) => {
                if let Some(s) = &r.start {
                    expr_pt(s, o);
                }
                punct(
                    o,
                    match r.limits {
                        syn::RangeLimits::HalfOpen(_) => "..",
                        syn::RangeLimits::Closed(_) => "..=",
                    },
                );
                if let Some(s) = &r.end {
                    expr_pt(s, o);
                }
            }
            Expr::Cast(c) => {
                expr_pt(&c.expr, o);
                o.push(W("as".into()));
                ty_pt(&c.ty, o);
            }
            Expr::Try(t) => {
                expr_pt(&t.expr, o);
                o.push(P('?', false));
            }
            Expr::Macro(m) => {
                path_pt(&m.mac.path, o);
                o.push(P('!', false));
                let d = match m.mac.delimiter {
                    syn::MacroDelimiter::Paren(_) => '(',
                    syn::MacroDelimiter::Bracket(_) => '[',
                    syn::MacroDelimiter::Brace(_) => '{',
                };
                o.push(G(d, ts_pt(&m.mac.tokens)));
            }
            Expr::Closure(c) => {
                if c.capture.is_some() {
                    o.push(W("move".into()));
                }
                o.push(P('|', false));
                let ps = comma_list(c.inputs.iter(), pat_pt);
                o.extend(ps);
                o.push(P('|', false));
                expr_pt(&c.body, o);
            }
            _ => o.push(W("<expr>".into())),
        }
    }

    pub(super) fn pat_pt(p: &Pat, o: &mut Vec<Pt>) {
        match p {
            Pat::Ident(i) => {
                if i.by_ref.is_some() {
                    o.push(W("ref".into()));
                }
                if i.mutability.is_some() {
                    o.push(W("mut".into()));
                }
                o.push(W(i.ident.to_string()));
            }
            Pat::Wild(_) => o.push(W("_".into())),
            Pat::Tuple(t) => o.push(G('(', comma_list(t.elems.iter(), pat_pt))),
            Pat::Reference(r) => {
                o.push(P('&', false));
                if r.mutability.is_some() {
                    o.push(W("mut".into()));
                }
                pat_pt(&r.pat, o);
            }
            Pat::TupleStruct(t) => {
                path_pt(&t.path, o);
                o.push(G('(', comma_list(t.elems.iter(), pat_pt)));
            }
            Pat::Path(x) => path_pt(&x.path, o),
            Pat::Type(t) => {
                pat_pt(&t.pat, o);
                o.push(P(':', false));
                ty_pt(&t.ty, o);
            }
            Pat::Rest(_) => punct(o, ".."),
            _ => o.push(W("<pat>".into())),
        }
    }

    /// The identifier and literal words of a token list, at every depth.
    fn pt_words(v: &[Pt]) -> Vec<String> {
        let mut out = Vec::new();
        for t in v {
            match t {
                W(w) => out.push(w.clone()),
                G(_, i) => out.extend(pt_words(i)),
                P(..) => {}
            }
        }
        out
    }

    fn ex(e: &Expr) -> String {
        let mut o = Vec::new();
        expr_pt(e, &mut o);
        show(&o)
    }

    fn pt_of_pat(p: &Pat) -> String {
        let mut o = Vec::new();
        pat_pt(p, &mut o);
        show(&o)
    }

    fn is_test_attr(attrs: &[syn::Attribute]) -> bool {
        super::has_cfg_test(attrs) || attrs.iter().any(|a| a.path().is_ident("test"))
    }

    fn unref(e: &Expr) -> &Expr {
        match e {
            Expr::Reference(r) => unref(&r.expr),
            Expr::Paren(p) => unref(&p.expr),
            _ => e,
        }
    }

    fn has_word(text: &str, w: &str) -> bool {
        let b = text.as_bytes();
        let wc = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let mut from = 0;
        while let Some(i) = text[from..].find(w) {
            let s = from + i;
            let e = s + w.len();
            if (s == 0 || !wc(b[s - 1])) && (e >= b.len() || !wc(b[e])) {
                return true;
            }
            from = s + 1;
        }
        false
    }

    fn tokens_have(t: &TokenStream, id: &str) -> usize {
        t.clone()
            .into_iter()
            .map(|tt| match tt {
                TokenTree::Ident(i) if i == id => 1,
                TokenTree::Group(g) => tokens_have(&g.stream(), id),
                _ => 0,
            })
            .sum()
    }

    fn parse_list(m: &syn::Macro) -> Option<syn::punctuated::Punctuated<Expr, syn::Token![,]>> {
        m.parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated)
            .ok()
    }

    // ---------------------------------------------------------------- the fn stack
    #[derive(Default)]
    struct Stack {
        fns: Vec<String>,
        imp: Vec<String>,
        test: usize,
    }
    impl Stack {
        fn at(&self) -> String {
            self.fns.join("::")
        }
        fn item_fn(&mut self, f: &syn::ItemFn) -> bool {
            let t = is_test_attr(&f.attrs);
            self.test += usize::from(t);
            self.fns.push(f.sig.ident.to_string());
            t
        }
        fn impl_fn(&mut self, f: &syn::ImplItemFn) -> bool {
            let t = is_test_attr(&f.attrs);
            self.test += usize::from(t);
            self.fns.push(format!(
                "{}::{}",
                self.imp.last().cloned().unwrap_or_default(),
                f.sig.ident
            ));
            t
        }
        fn pop_fn(&mut self, t: bool) {
            self.fns.pop();
            self.test -= usize::from(t);
        }
    }

    // ---------------------------------------------------------------- g1: calls
    /// One g1 row: (kind, name, file, enclosing fn, access, loops) — the grounding's T6 key with
    /// its line numbers cut.
    pub(super) type Row = [String; 6];

    struct CallV<'n> {
        file: String,
        names: &'n BTreeSet<String>,
        st: Stack,
        ctx: Vec<String>,
        out: Vec<Row>,
    }
    impl CallV<'_> {
        fn hit(&mut self, kind: &str, name: &str) {
            if self.st.test > 0 || kind == "closure-def" || kind == "path-mention" {
                return;
            }
            let loops: Vec<String> = self.ctx.iter().rev().cloned().collect();
            self.out.push([
                "call".into(),
                name.into(),
                self.file.clone(),
                self.st.at(),
                kind.into(),
                format!("[{}", loops.join(" < ")),
            ]);
        }
    }
    impl<'a> Visit<'a> for CallV<'_> {
        fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
            let t = is_test_attr(&m.attrs);
            self.st.test += usize::from(t);
            visit::visit_item_mod(self, m);
            self.st.test -= usize::from(t);
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            self.st.imp.push(ty_ns(&i.self_ty));
            visit::visit_item_impl(self, i);
            self.st.imp.pop();
        }
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            let t = self.st.item_fn(f);
            let saved = std::mem::take(&mut self.ctx);
            visit::visit_item_fn(self, f);
            self.ctx = saved;
            self.st.pop_fn(t);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            let t = self.st.impl_fn(f);
            let saved = std::mem::take(&mut self.ctx);
            visit::visit_impl_item_fn(self, f);
            self.ctx = saved;
            self.st.pop_fn(t);
        }
        fn visit_expr_for_loop(&mut self, f: &'a syn::ExprForLoop) {
            self.visit_expr(&f.expr);
            self.ctx.push(format!(
                "for {} in {}",
                short(pt_of_pat(&f.pat), 30),
                short(ex(&f.expr), 50)
            ));
            self.visit_block(&f.body);
            self.ctx.pop();
        }
        fn visit_expr_while(&mut self, w: &'a syn::ExprWhile) {
            self.ctx.push("while".into());
            visit::visit_expr_while(self, w);
            self.ctx.pop();
        }
        fn visit_expr_loop(&mut self, w: &'a syn::ExprLoop) {
            self.ctx.push("loop".into());
            visit::visit_expr_loop(self, w);
            self.ctx.pop();
        }
        fn visit_local(&mut self, l: &'a syn::Local) {
            if let (Pat::Ident(pi), Some(init)) = (&l.pat, &l.init) {
                if let Expr::Closure(c) = unref(&init.expr) {
                    let n = pi.ident.to_string();
                    if self.names.contains(&n) {
                        self.hit("closure-def", &n);
                    }
                    self.ctx.push(format!("closure-let:{n}"));
                    self.visit_expr(&c.body);
                    self.ctx.pop();
                    return;
                }
            }
            visit::visit_local(self, l);
        }
        fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
            let callee = if let Expr::Path(p) = &*c.func {
                p.path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            if self.names.contains(&callee) {
                self.hit("call", &callee);
            } else {
                self.visit_expr(&c.func);
            }
            for a in &c.args {
                if let Expr::Closure(cl) = unref(a) {
                    self.ctx.push(format!("closure-arg:{callee}"));
                    self.visit_expr(&cl.body);
                    self.ctx.pop();
                } else {
                    self.visit_expr(a);
                }
            }
        }
        fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
            let n = m.method.to_string();
            self.visit_expr(&m.receiver);
            if self.names.contains(&n) {
                self.hit("method", &n);
            }
            for a in &m.args {
                if let Expr::Closure(cl) = unref(a) {
                    self.ctx.push(format!(
                        "closure-arg:.{n} on {}",
                        short(ex(&m.receiver), 40)
                    ));
                    self.visit_expr(&cl.body);
                    self.ctx.pop();
                } else {
                    self.visit_expr(a);
                }
            }
        }
        fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
            if let Some(s) = p.path.segments.last() {
                let n = s.ident.to_string();
                if self.names.contains(&n) {
                    self.hit("path-mention", &n);
                }
            }
            visit::visit_expr_path(self, p);
        }
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            if let Some(list) = parse_list(m) {
                for e in &list {
                    self.visit_expr(e);
                }
            } else {
                for n in self.names.clone() {
                    if tokens_have(&m.tokens, &n) > 0 {
                        self.hit("macro-unread", &n);
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- g1: names
    /// The grounding's typeuse census for one (type, field) pair ; each use is a (node, access,
    /// text) hit, the node the outermost syntax node of the row.
    struct TypeV<'s> {
        file: String,
        ty: &'s str,
        field: &'s str,
        names: &'s [String],
        st: Stack,
        mutctx: usize,
        aliases: Vec<String>,
        /// names a row of an enclosing node already holds (a nested access is that row)
        held: Vec<BTreeSet<String>>,
        out: &'s mut Vec<(usize, String, Row)>,
    }
    impl TypeV<'_> {
        /// The names the row's text holds, less those an enclosing row holds ; returns them.
        fn row(
            &mut self,
            node: usize,
            access: &str,
            text: &str,
            in_fn: Option<String>,
        ) -> BTreeSet<String> {
            let mut got = BTreeSet::new();
            if self.st.test > 0 {
                return got;
            }
            let held: BTreeSet<String> = self.held.iter().flatten().cloned().collect();
            for n in self.names {
                if has_word(text, n) && !held.contains(n) {
                    got.insert(n.clone());
                    self.out.push((
                        node,
                        n.clone(),
                        [
                            "name".into(),
                            n.clone(),
                            self.file.clone(),
                            in_fn.clone().unwrap_or_else(|| self.st.at()),
                            access.into(),
                            "-".into(),
                        ],
                    ));
                }
            }
            got
        }
        fn nested(&mut self, held: BTreeSet<String>, f: impl FnOnce(&mut Self)) {
            self.held.push(held);
            f(self);
            self.held.pop();
        }
    }
    fn addr<T>(t: &T) -> usize {
        t as *const T as usize
    }
    impl<'a> Visit<'a> for TypeV<'_> {
        fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
            let t = is_test_attr(&m.attrs);
            self.st.test += usize::from(t);
            visit::visit_item_mod(self, m);
            self.st.test -= usize::from(t);
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            self.st.imp.push(ty_ns(&i.self_ty));
            visit::visit_item_impl(self, i);
            self.st.imp.pop();
        }
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            let t = self.st.item_fn(f);
            let sa = std::mem::take(&mut self.aliases);
            visit::visit_item_fn(self, f);
            self.aliases = sa;
            self.st.pop_fn(t);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            let t = self.st.impl_fn(f);
            let sa = std::mem::take(&mut self.aliases);
            visit::visit_impl_item_fn(self, f);
            self.aliases = sa;
            self.st.pop_fn(t);
        }
        fn visit_local(&mut self, l: &'a syn::Local) {
            if let (Pat::Ident(pi), Some(init)) = (&l.pat, &l.init) {
                let mut o = Vec::new();
                expr_pt(&init.expr, &mut o);
                if pt_words(&o).iter().any(|w| w == self.field) {
                    let n = pi.ident.to_string();
                    let txt = short(show(&o), 60);
                    let held = self.row(addr(l), &format!("alias-def {n}"), &txt, None);
                    self.aliases.push(n);
                    self.nested(held, |s| visit::visit_local(s, l));
                    return;
                }
            }
            visit::visit_local(self, l);
        }
        fn visit_field(&mut self, f: &'a syn::Field) {
            let mut o = Vec::new();
            ty_pt(&f.ty, &mut o);
            if pt_words(&o).iter().any(|i| i == self.ty) {
                let txt = format!(
                    "{}: {}",
                    f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                    ty_ns(&f.ty)
                );
                let held = self.row(addr(f), "struct-field", &txt, Some(String::new()));
                self.nested(held, |s| visit::visit_field(s, f));
                return;
            }
            visit::visit_field(self, f);
        }
        fn visit_type_path(&mut self, p: &'a syn::TypePath) {
            if p.path.segments.iter().any(|s| s.ident == self.ty) {
                let mut o = Vec::new();
                path_pt(&p.path, &mut o);
                let txt = show(&o).replace(' ', "");
                self.row(addr(p), "type", &txt, None);
            }
            visit::visit_type_path(self, p);
        }
        fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
            if p.path.segments.len() == 1
                && self.aliases.iter().any(|a| p.path.segments[0].ident == a)
            {
                let a = p.path.segments[0].ident.to_string();
                self.row(addr(p), &format!("alias-use {a}"), &a, None);
            }
            if p.path.segments.iter().any(|s| s.ident == self.ty) {
                let mut o = Vec::new();
                path_pt(&p.path, &mut o);
                let txt = show(&o).replace(' ', "");
                self.row(addr(p) + 1, "expr-path", &txt, None);
            }
            visit::visit_expr_path(self, p);
        }
        fn visit_expr_assign(&mut self, a: &'a syn::ExprAssign) {
            if let Expr::Field(f) = &*a.left {
                if matches!(&f.member, syn::Member::Named(i) if *i == self.field) {
                    let txt = short(ex(&a.left), 60);
                    let held = self.row(addr(a), "assign", &txt, None);
                    self.nested(held, |s| {
                        s.visit_expr(&f.base);
                        s.visit_expr(&a.right);
                    });
                    return;
                }
            }
            visit::visit_expr_assign(self, a);
        }
        fn visit_expr_struct(&mut self, s: &'a syn::ExprStruct) {
            let mut held = BTreeSet::new();
            for fv in &s.fields {
                if matches!(&fv.member, syn::Member::Named(i) if *i == self.field) {
                    let mut o = Vec::new();
                    path_pt(&s.path, &mut o);
                    let txt = format!("{} {{ {}: .. }}", show(&o).replace(' ', ""), self.field);
                    held.extend(self.row(addr(fv), "struct-init", &txt, None));
                }
            }
            if s.path.segments.iter().any(|x| x.ident == self.ty) {
                let mut o = Vec::new();
                path_pt(&s.path, &mut o);
                let txt = show(&o);
                held.extend(self.row(addr(s), "struct-literal", &txt, None));
            }
            self.nested(held, |v| visit::visit_expr_struct(v, s));
        }
        fn visit_expr_reference(&mut self, r: &'a syn::ExprReference) {
            let m = r.mutability.is_some();
            self.mutctx += usize::from(m);
            visit::visit_expr_reference(self, r);
            self.mutctx -= usize::from(m);
        }
        fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
            if let Expr::Field(f) = &*m.receiver {
                if matches!(&f.member, syn::Member::Named(i) if *i == self.field) {
                    let txt = short(ex(&m.receiver), 60);
                    let held =
                        self.row(addr(f), &format!("receiver-of .{}()", m.method), &txt, None);
                    self.nested(held, |s| {
                        s.visit_expr(&f.base);
                        for a in &m.args {
                            s.visit_expr(a);
                        }
                    });
                    return;
                }
            }
            visit::visit_expr_method_call(self, m);
        }
        fn visit_expr_field(&mut self, f: &'a syn::ExprField) {
            if matches!(&f.member, syn::Member::Named(i) if *i == self.field) {
                let txt = short(ex(&Expr::Field(f.clone())), 60);
                let acc = if self.mutctx > 0 { "&mut" } else { "read" };
                let held = self.row(addr(f), acc, &txt, None);
                self.nested(held, |s| visit::visit_expr_field(s, f));
                return;
            }
            visit::visit_expr_field(self, f);
        }
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            if let Some(list) = parse_list(m) {
                for e in &list {
                    self.visit_expr(e);
                }
            }
            // an unread macro's row text is its path: it holds no name, so it makes no row
        }
    }

    // ---------------------------------------------------------------- the census
    /// The section rows: `kind name file in_fn access loops`, tab-separated.
    pub(super) fn section_rows(name: &str) -> Vec<Row> {
        super::table(&tables::get(name))
            .into_iter()
            .map(|r| {
                let mut a: [String; 6] = Default::default();
                for (i, c) in r.into_iter().take(6).enumerate() {
                    a[i] = c;
                }
                a
            })
            .collect()
    }

    /// The fns defined in certify.rs (non-test).
    pub(super) fn certify_fns(srcs: &[Src]) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for s in srcs.iter().filter(|s| s.rel == CERTIFY_RS) {
            struct D<'o>(&'o mut BTreeSet<String>, usize);
            impl<'a> Visit<'a> for D<'_> {
                fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
                    let t = is_test_attr(&m.attrs);
                    self.1 += usize::from(t);
                    visit::visit_item_mod(self, m);
                    self.1 -= usize::from(t);
                }
                fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
                    if self.1 == 0 && !is_test_attr(&f.attrs) {
                        self.0.insert(f.sig.ident.to_string());
                    }
                    visit::visit_item_fn(self, f);
                }
                fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
                    if self.1 == 0 && !is_test_attr(&f.attrs) {
                        self.0.insert(f.sig.ident.to_string());
                    }
                    visit::visit_impl_item_fn(self, f);
                }
            }
            D(&mut out, 0).visit_file(&s.file);
        }
        out
    }

    /// Struct names defined in non-test src (which of the name-row names is a type).
    fn struct_names(srcs: &[Src]) -> BTreeSet<String> {
        struct D<'o>(&'o mut BTreeSet<String>);
        impl<'a> Visit<'a> for D<'_> {
            fn visit_item_struct(&mut self, s: &'a syn::ItemStruct) {
                self.0.insert(s.ident.to_string());
            }
        }
        let mut out = BTreeSet::new();
        for s in srcs {
            D(&mut out).visit_file(&s.file);
        }
        out
    }

    /// g1's census over `srcs` for the callees and names its sections name.
    pub(super) fn g1_census(
        srcs: &[Src],
        callees: &BTreeSet<String>,
        names: &[String],
    ) -> Vec<Row> {
        let mut rows = Vec::new();
        let structs = struct_names(srcs);
        let tys: Vec<&String> = names.iter().filter(|n| structs.contains(*n)).collect();
        let fields: Vec<&String> = names.iter().filter(|n| !structs.contains(*n)).collect();
        for s in srcs {
            let file = format!("elaborate/src/{}", s.rel);
            let mut v = CallV {
                file: file.clone(),
                names: callees,
                st: Stack::default(),
                ctx: Vec::new(),
                out: Vec::new(),
            };
            v.visit_file(&s.file);
            rows.extend(v.out);
            // one (type, field) run per field name and per type, as the grounding's two runs ;
            // a row the same node made in an earlier run is that row (first access kept)
            let mut seen: BTreeSet<(usize, String)> = BTreeSet::new();
            for ty in &tys {
                for field in &fields {
                    let mut out = Vec::new();
                    let mut tv = TypeV {
                        file: file.clone(),
                        ty,
                        field,
                        names,
                        st: Stack::default(),
                        mutctx: 0,
                        aliases: Vec::new(),
                        held: Vec::new(),
                        out: &mut out,
                    };
                    tv.visit_file(&s.file);
                    for (node, n, r) in out {
                        if seen.insert((node, n)) {
                            rows.push(r);
                        }
                    }
                }
            }
        }
        rows.sort();
        rows
    }

    fn multiset_msgs(test: &str, got: &[Row], want: &[Row], what: &str) -> Vec<String> {
        let mut g: BTreeMap<&Row, i64> = BTreeMap::new();
        for r in got {
            *g.entry(r).or_default() += 1;
        }
        for r in want {
            *g.entry(r).or_default() -= 1;
        }
        g.into_iter()
            .filter(|(_, n)| *n != 0)
            .map(|(r, n)| {
                format!(
                    "{test} {} x{}  {}  — {what}",
                    if n > 0 { "NEW ROW" } else { "GONE ROW" },
                    n.abs(),
                    r.join(" · ")
                )
            })
            .collect()
    }

    fn row_line(r: &Row) -> String {
        r.join("\t")
    }

    pub(super) fn g1_sections() -> (Vec<Row>, Vec<Row>) {
        (section_rows("SB_GATHER"), section_rows("SB_GATHER_U0"))
    }

    pub(super) fn g1_keys(
        want: &[Row],
        certify: &BTreeSet<String>,
    ) -> (BTreeSet<String>, Vec<String>) {
        let callees: BTreeSet<String> = want
            .iter()
            .filter(|r| r[0] == "call" && !certify.contains(&r[1]))
            .map(|r| r[1].clone())
            .collect();
        let names: BTreeSet<String> = want
            .iter()
            .filter(|r| r[0] == "name")
            .map(|r| r[1].clone())
            .collect();
        (callees, names.into_iter().collect())
    }

    #[test]
    fn sb_g1_the_gathered_bodies_calls_and_names_are_pinned() {
        let srcs = load_src();
        let certify = certify_fns(&srcs);
        let (base, delta) = g1_sections();
        let want: Vec<Row> = base.iter().chain(&delta).cloned().collect();
        let (callees, names) = g1_keys(&want, &certify);
        let got = g1_census(&srcs, &callees, &names);
        dump(
            "SB_GATHER",
            "kind\tname\tfile\tin_fn\taccess\tloops",
            &got.iter().map(row_line).collect::<Vec<_>>(),
        );
        let mut msgs = Vec::new();
        for r in &want {
            if r[0] == "call" && certify.contains(&r[1]) {
                msgs.push(format!(
                    "SB_GATHER a call row of a certify.rs fn `{}`: its calls are HT-HAND's (c7-c9)",
                    r[1]
                ));
            }
        }
        assert!(
            !callees.is_empty() && !names.is_empty(),
            "SB_GATHER: no callee or no name row (no population)"
        );
        msgs.extend(multiset_msgs(
            "SB_GATHER",
            &got,
            &want,
            "one more (or one less) call of a pinned callee, or use of a pinned name, in non-test src: \
             a feed of the scoped set moved — name the unit, read the site, set the row in the same commit",
        ));
        finish("SB_GATHER", &msgs);
    }

    // ---------------------------------------------------------------- tokens
    /// A file's token stream with every `#[cfg(test)]` / `#[test]` item left out.
    pub(super) fn live_tokens(text: &str) -> Vec<TokenTree> {
        let ts: TokenStream = text.parse().expect("the file lexes");
        strip_tests(ts)
    }

    fn attr_is_test(g: &proc_macro2::Group) -> bool {
        let toks: Vec<TokenTree> = g.stream().into_iter().collect();
        match toks.first() {
            Some(TokenTree::Ident(i)) if i == "test" && toks.len() == 1 => true,
            Some(TokenTree::Ident(i)) if i == "cfg" => {
                let s = g.stream().to_string();
                s.contains("test") && !s.contains("not")
            }
            _ => false,
        }
    }

    fn strip_tests(ts: TokenStream) -> Vec<TokenTree> {
        let toks: Vec<TokenTree> = ts.into_iter().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            if let (TokenTree::Punct(p), Some(TokenTree::Group(g))) = (&toks[i], toks.get(i + 1)) {
                if p.as_char() == '#' && g.delimiter() == Delimiter::Bracket && attr_is_test(g) {
                    // skip the attributes that follow, then the item to its body or `;`
                    let mut j = i + 2;
                    while j < toks.len() {
                        match &toks[j] {
                            TokenTree::Group(b) if b.delimiter() == Delimiter::Brace => {
                                j += 1;
                                break;
                            }
                            TokenTree::Punct(q) if q.as_char() == ';' => {
                                j += 1;
                                break;
                            }
                            _ => j += 1,
                        }
                    }
                    i = j;
                    continue;
                }
            }
            out.push(match &toks[i] {
                TokenTree::Group(g) => {
                    let inner: TokenStream = strip_tests(g.stream()).into_iter().collect();
                    let mut ng = proc_macro2::Group::new(g.delimiter(), inner);
                    ng.set_span(g.span());
                    TokenTree::Group(ng)
                }
                t => t.clone(),
            });
            i += 1;
        }
        out
    }

    fn tok_repr(t: Option<&TokenTree>, edge: &str) -> String {
        match t {
            None => edge.into(),
            Some(TokenTree::Ident(i)) => i.to_string(),
            Some(TokenTree::Punct(p)) => p.as_char().to_string(),
            Some(TokenTree::Literal(_)) => "L".into(),
            Some(TokenTree::Group(g)) => format!(
                "G{}",
                match g.delimiter() {
                    Delimiter::Parenthesis => '(',
                    Delimiter::Bracket => '[',
                    Delimiter::Brace => '{',
                    Delimiter::None => ' ',
                }
            ),
        }
    }

    /// Every identifier token of `names`, as (name, prev, next), at every depth.
    pub(super) fn ident_tokens(
        toks: &[TokenTree],
        names: &BTreeSet<String>,
        out: &mut Vec<(String, String, String)>,
    ) {
        for (k, t) in toks.iter().enumerate() {
            match t {
                TokenTree::Ident(i) if names.contains(&i.to_string()) => out.push((
                    i.to_string(),
                    tok_repr(k.checked_sub(1).and_then(|p| toks.get(p)), "^"),
                    tok_repr(toks.get(k + 1), "$"),
                )),
                TokenTree::Group(g) => {
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    ident_tokens(&inner, names, out);
                }
                _ => {}
            }
        }
    }

    /// g2 (i)'s rows over `srcs`: (name, file, prev, next).
    pub(super) fn g2_name_tokens(srcs: &[Src], names: &BTreeSet<String>) -> Vec<Row> {
        let mut rows = Vec::new();
        for s in srcs {
            let mut out = Vec::new();
            ident_tokens(&live_tokens(&s.text), names, &mut out);
            for (n, p, q) in out {
                rows.push([
                    "token".into(),
                    n,
                    format!("elaborate/src/{}", s.rel),
                    p,
                    q,
                    "-".into(),
                ]);
            }
        }
        rows.sort();
        rows
    }

    /// The `use` trees' identifiers of a file.
    fn use_idents(toks: &[TokenTree], out: &mut BTreeMap<String, usize>) {
        let mut i = 0;
        while i < toks.len() {
            if matches!(&toks[i], TokenTree::Ident(u) if u == "use") {
                let mut j = i + 1;
                while j < toks.len()
                    && !matches!(&toks[j], TokenTree::Punct(p) if p.as_char() == ';')
                {
                    count_idents(&toks[j], out);
                    j += 1;
                }
                i = j;
            } else {
                if let TokenTree::Group(g) = &toks[i] {
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    use_idents(&inner, out);
                }
                i += 1;
            }
        }
    }
    fn count_idents(t: &TokenTree, out: &mut BTreeMap<String, usize>) {
        match t {
            TokenTree::Ident(i) => *out.entry(i.to_string()).or_default() += 1,
            TokenTree::Group(g) => {
                for x in g.stream() {
                    count_idents(&x, out);
                }
            }
            _ => {}
        }
    }

    /// `fn <name>` definitions (token `fn` then the name), counted per name.
    fn fn_defs(toks: &[TokenTree], out: &mut BTreeMap<String, usize>) {
        for (k, t) in toks.iter().enumerate() {
            if let (TokenTree::Ident(f), Some(TokenTree::Ident(n))) = (t, toks.get(k + 1)) {
                if f == "fn" {
                    *out.entry(n.to_string()).or_default() += 1;
                }
            }
            if let TokenTree::Group(g) = t {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                fn_defs(&inner, out);
            }
        }
    }

    /// The body group of `fn <name>` (the first brace group after it at its level), if one.
    fn fn_body(toks: &[TokenTree], name: &str, out: &mut Vec<Vec<TokenTree>>) {
        for (k, t) in toks.iter().enumerate() {
            if let (TokenTree::Ident(f), Some(TokenTree::Ident(n))) = (t, toks.get(k + 1)) {
                if f == "fn" && n == name {
                    if let Some(TokenTree::Group(b)) = toks[k + 2..].iter().find(
                        |x| matches!(x, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace),
                    ) {
                        out.push(b.stream().into_iter().collect());
                    }
                }
            }
            if let TokenTree::Group(g) = t {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                fn_body(&inner, name, out);
            }
        }
    }

    /// `let [mut] <name>` bindings of `name` in a token list.
    fn let_bindings(toks: &[TokenTree], name: &str) -> usize {
        let mut n = 0;
        for (k, t) in toks.iter().enumerate() {
            if let TokenTree::Ident(i) = t {
                if i == name {
                    let p1 = k.checked_sub(1).and_then(|p| toks.get(p));
                    let p2 = k.checked_sub(2).and_then(|p| toks.get(p));
                    let is_let = |x: Option<&TokenTree>| matches!(x, Some(TokenTree::Ident(l)) if l == "let");
                    let is_mut = |x: Option<&TokenTree>| matches!(x, Some(TokenTree::Ident(l)) if l == "mut");
                    if is_let(p1) || (is_mut(p1) && is_let(p2)) {
                        n += 1;
                    }
                }
            }
            if let TokenTree::Group(g) = t {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                n += let_bindings(&inner, name);
            }
        }
        n
    }

    pub(super) struct G2 {
        pub(super) unclassed_ii: Vec<String>,
        pub(super) unclassed_iii: Vec<String>,
        pub(super) lines: Vec<String>,
    }

    /// g2 (ii) and (iii) over `srcs`, given g1's call rows.
    pub(super) fn g2_mentions(srcs: &[Src], callees: &BTreeSet<String>, calls: &[Row]) -> G2 {
        let mut toks_of: BTreeMap<String, Vec<TokenTree>> = BTreeMap::new();
        for s in srcs {
            toks_of.insert(format!("elaborate/src/{}", s.rel), live_tokens(&s.text));
        }
        let mut defs: BTreeMap<String, usize> = BTreeMap::new();
        let mut defs_out: BTreeMap<String, usize> = BTreeMap::new();
        let mut uses: BTreeMap<String, usize> = BTreeMap::new();
        let mut all: BTreeMap<String, usize> = BTreeMap::new();
        for (f, t) in &toks_of {
            let mut d = BTreeMap::new();
            fn_defs(t, &mut d);
            for (k, v) in d {
                *defs.entry(k.clone()).or_default() += v;
                if f != &format!("elaborate/src/{CERTIFY_RS}") {
                    *defs_out.entry(k).or_default() += v;
                }
            }
            use_idents(t, &mut uses);
            for x in t {
                count_idents(x, &mut all);
            }
        }
        let mut g = G2 {
            unclassed_ii: Vec::new(),
            unclassed_iii: Vec::new(),
            lines: Vec::new(),
        };
        for c in callees {
            let n_calls = calls
                .iter()
                .filter(|r| r[0] == "call" && &r[1] == c)
                .count();
            if defs_out.get(c).copied().unwrap_or(0) > 0 {
                let tok = all.get(c).copied().unwrap_or(0);
                let d = defs.get(c).copied().unwrap_or(0);
                let u = uses.get(c).copied().unwrap_or(0);
                let unc = tok as i64 - (d + n_calls + u) as i64;
                g.lines.push(format!(
                    "SB_G2II {c} tokens={tok} def={d} call={n_calls} use={u} unclassed={unc}"
                ));
                if unc != 0 {
                    g.unclassed_ii.push(format!("{c}: {unc}"));
                }
            } else if defs.get(c).copied().unwrap_or(0) == 0 {
                // a closure local: inside each fn holding its call rows
                let holders: BTreeSet<(String, String)> = calls
                    .iter()
                    .filter(|r| r[0] == "call" && &r[1] == c)
                    .map(|r| (r[2].clone(), r[3].clone()))
                    .collect();
                for (file, in_fn) in holders {
                    let simple = in_fn.rsplit("::").next().unwrap_or("").to_string();
                    let mut bodies = Vec::new();
                    if let Some(t) = toks_of.get(&file) {
                        fn_body(t, &simple, &mut bodies);
                    }
                    let n_in = calls
                        .iter()
                        .filter(|r| r[0] == "call" && &r[1] == c && r[2] == file && r[3] == in_fn)
                        .count();
                    let mut tok = 0;
                    let mut lets = 0;
                    for b in &bodies {
                        let mut m = BTreeMap::new();
                        for x in b {
                            count_idents(x, &mut m);
                        }
                        tok += m.get(c).copied().unwrap_or(0);
                        lets += let_bindings(b, c);
                    }
                    let unc = tok as i64 - (lets + n_in) as i64;
                    g.lines.push(format!(
                        "SB_G2III {c} in {file} {in_fn} bodies={} tokens={tok} let={lets} call={n_in} unclassed={unc}",
                        bodies.len()
                    ));
                    if unc != 0 || bodies.len() != 1 {
                        g.unclassed_iii
                            .push(format!("{c} in {in_fn}: {unc} (bodies {})", bodies.len()));
                    }
                }
            }
        }
        g
    }

    #[test]
    fn sb_g2_the_gathered_names_and_callees_are_mentioned_only_as_pinned() {
        let srcs = load_src();
        let certify = certify_fns(&srcs);
        let (base, delta) = g1_sections();
        let want: Vec<Row> = base.iter().chain(&delta).cloned().collect();
        let (callees, names) = g1_keys(&want, &certify);
        let names: BTreeSet<String> = names.into_iter().collect();
        // (i)
        let got = g2_name_tokens(&srcs, &names);
        dump(
            "SB_GATHER_TOKENS",
            "kind\tname\tfile\tprev\tnext\t-",
            &got.iter().map(row_line).collect::<Vec<_>>(),
        );
        let pinned = section_rows("SB_GATHER_TOKENS");
        let mut msgs = multiset_msgs(
            "SB_GATHER_TOKENS",
            &got,
            &pinned,
            "one more (or one less) token of a gathered name: a feed may reach the map by a way g1 \
             does not row — read it, set the row in the same commit",
        );
        // (ii) (iii)
        let calls = g1_census(&srcs, &callees, &[]);
        let g = g2_mentions(&srcs, &callees, &calls);
        dump("SB_G2", "line", &g.lines);
        for u in &g.unclassed_ii {
            msgs.push(format!(
                "SB_G2 (ii) UNCLASSED {u} — a fn-defined callee used as a value or inside an unread macro"
            ));
        }
        for u in &g.unclassed_iii {
            msgs.push(format!(
                "SB_G2 (iii) UNCLASSED {u} — the closure handed on, aliased or named in a macro inside its fn"
            ));
        }
        assert!(
            !pinned.is_empty(),
            "SB_GATHER_TOKENS is empty (no population)"
        );
        finish("SB_G2", &msgs);
    }

    // ---------------------------------------------------------------- HT-HAND
    #[derive(Default)]
    pub(super) struct Hand {
        pub(super) c1: Vec<String>,
        pub(super) c2: usize,
        pub(super) c3: Vec<String>,
        pub(super) c4: Vec<String>,
        pub(super) c5: Vec<String>,
        pub(super) c6: Vec<String>,
        pub(super) c7: Vec<String>,
        pub(super) calls_inside: usize,
        pub(super) c8: Vec<Row>,
        pub(super) lines: Vec<String>,
    }

    fn flat(toks: &[TokenTree], out: &mut Vec<TokenTree>) {
        for t in toks {
            match t {
                TokenTree::Group(g) => {
                    out.push(t.clone());
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    flat(&inner, out);
                }
                _ => out.push(t.clone()),
            }
        }
    }

    /// `Self` tokens that are not the head of `Self::name(`, at every depth.
    fn self_not_call_head(toks: &[TokenTree]) -> usize {
        let mut n = 0;
        for (k, t) in toks.iter().enumerate() {
            match t {
                TokenTree::Ident(i) if i == "Self" => {
                    let head = matches!(toks.get(k + 1), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Joint)
                        && matches!(toks.get(k + 2), Some(TokenTree::Punct(p)) if p.as_char() == ':')
                        && matches!(toks.get(k + 3), Some(TokenTree::Ident(_)))
                        && matches!(toks.get(k + 4), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis);
                    if !head {
                        n += 1;
                    }
                }
                TokenTree::Group(g) => {
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    n += self_not_call_head(&inner);
                }
                _ => {}
            }
        }
        n
    }

    fn sig_door(sig: &syn::Signature) -> Option<String> {
        for g in &sig.generics.params {
            match g {
                syn::GenericParam::Lifetime(_) => {}
                syn::GenericParam::Type(t) => return Some(format!("type parameter {}", t.ident)),
                syn::GenericParam::Const(c) => return Some(format!("const parameter {}", c.ident)),
            }
        }
        if sig.generics.where_clause.is_some() {
            return Some("a where clause".into());
        }
        struct T(Option<String>);
        impl<'a> Visit<'a> for T {
            fn visit_type_impl_trait(&mut self, _: &'a syn::TypeImplTrait) {
                self.0 = Some("an `impl` type".into());
            }
            fn visit_type_trait_object(&mut self, _: &'a syn::TypeTraitObject) {
                self.0 = Some("a `dyn` type".into());
            }
            fn visit_type_bare_fn(&mut self, _: &'a syn::TypeBareFn) {
                self.0 = Some("a fn pointer".into());
            }
            fn visit_path_segment(&mut self, s: &'a syn::PathSegment) {
                if s.ident == "Fn" || s.ident == "FnMut" || s.ident == "FnOnce" {
                    self.0 = Some(format!("an {} bound", s.ident));
                }
                visit::visit_path_segment(self, s);
            }
        }
        let mut t = T(None);
        for i in &sig.inputs {
            t.visit_fn_arg(i);
        }
        t.visit_return_type(&sig.output);
        t.0
    }

    /// The calls (and other mentions) of the certify fns, with their enclosing fn and what they
    /// are handed.
    struct CertV<'n> {
        file: String,
        names: &'n BTreeSet<String>,
        st: Stack,
        calls: Vec<(String, String, String, usize, usize)>,
        defs: usize,
    }
    fn count_self_and_closures(args: &[&Expr]) -> (usize, usize) {
        struct C(usize, usize);
        impl<'a> Visit<'a> for C {
            fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) {
                self.1 += 1;
                visit::visit_expr_closure(self, c);
            }
            fn visit_path(&mut self, p: &'a syn::Path) {
                for s in &p.segments {
                    if s.ident == "self" {
                        self.0 += 1;
                    }
                }
                visit::visit_path(self, p);
            }
            fn visit_macro(&mut self, m: &'a syn::Macro) {
                self.0 += tokens_have(&m.tokens, "self");
            }
        }
        let mut c = C(0, 0);
        for a in args {
            c.visit_expr(a);
        }
        (c.0, c.1)
    }
    impl CertV<'_> {
        fn call(&mut self, callee: &str, args: &[&Expr]) {
            if self.st.test > 0 {
                return;
            }
            let text = show(&comma_list(args.iter(), |a, o| expr_pt(a, o)));
            let (s, c) = count_self_and_closures(args);
            self.calls.push((callee.into(), self.st.at(), text, s, c));
        }
    }
    impl<'a> Visit<'a> for CertV<'_> {
        fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
            let t = is_test_attr(&m.attrs);
            self.st.test += usize::from(t);
            visit::visit_item_mod(self, m);
            self.st.test -= usize::from(t);
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            self.st.imp.push(ty_ns(&i.self_ty));
            visit::visit_item_impl(self, i);
            self.st.imp.pop();
        }
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            let t = self.st.item_fn(f);
            if self.st.test == 0 && self.names.contains(&f.sig.ident.to_string()) {
                self.defs += 1;
            }
            visit::visit_item_fn(self, f);
            self.st.pop_fn(t);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            let t = self.st.impl_fn(f);
            if self.st.test == 0 && self.names.contains(&f.sig.ident.to_string()) {
                self.defs += 1;
            }
            visit::visit_impl_item_fn(self, f);
            self.st.pop_fn(t);
        }
        fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
            if let Expr::Path(p) = &*c.func {
                if let Some(s) = p.path.segments.last() {
                    if self.names.contains(&s.ident.to_string()) {
                        let args: Vec<&Expr> = c.args.iter().collect();
                        self.call(&s.ident.to_string(), &args);
                        for a in &c.args {
                            self.visit_expr(a);
                        }
                        return;
                    }
                }
            }
            visit::visit_expr_call(self, c);
        }
        fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
            if self.names.contains(&m.method.to_string()) {
                let mut args: Vec<&Expr> = vec![&m.receiver];
                args.extend(m.args.iter());
                self.call(&m.method.to_string(), &args);
            }
            visit::visit_expr_method_call(self, m);
        }
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            if let Some(list) = parse_list(m) {
                for e in &list {
                    self.visit_expr(e);
                }
            }
        }
    }

    /// The `[dependencies]` of elaborate's Cargo.toml that are workspace crates (`path = "../x"`).
    pub(super) fn dep_crates() -> Vec<String> {
        let toml =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
                .expect("Cargo.toml");
        let mut out = Vec::new();
        let mut in_deps = false;
        for l in toml.lines() {
            let t = l.trim();
            if t.starts_with('[') {
                in_deps = t == "[dependencies]";
                continue;
            }
            if in_deps {
                if let Some(i) = t.find("path = \"../") {
                    let rest = &t[i + "path = \"../".len()..];
                    if let Some(e) = rest.find('"') {
                        out.push(rest[..e].to_string());
                    }
                }
            }
        }
        out
    }

    /// The `.rs` files of a crate's `src`, `#[cfg(test)] mod x;` files left out.
    pub(super) fn crate_srcs(dir: &Path) -> Vec<Src> {
        super::load_dir(dir)
    }

    /// c5' over (crate, files): static items (module level, in a fn, a nested block, an extern
    /// block) and `thread_local!` calls of non-test code.
    pub(super) fn statics(crates: &[(String, Vec<Src>)]) -> Vec<Row> {
        struct S<'o> {
            krate: String,
            file: String,
            test: usize,
            out: &'o mut Vec<Row>,
        }
        impl S<'_> {
            fn row(&mut self, n: String) {
                if self.test == 0 {
                    self.out.push([
                        "static".into(),
                        self.krate.clone(),
                        self.file.clone(),
                        n,
                        "-".into(),
                        "-".into(),
                    ]);
                }
            }
        }
        impl<'a> Visit<'a> for S<'_> {
            fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
                let t = is_test_attr(&m.attrs);
                self.test += usize::from(t);
                visit::visit_item_mod(self, m);
                self.test -= usize::from(t);
            }
            fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
                let t = is_test_attr(&f.attrs);
                self.test += usize::from(t);
                visit::visit_item_fn(self, f);
                self.test -= usize::from(t);
            }
            fn visit_item_static(&mut self, s: &'a syn::ItemStatic) {
                self.row(s.ident.to_string());
                visit::visit_item_static(self, s);
            }
            fn visit_foreign_item_static(&mut self, s: &'a syn::ForeignItemStatic) {
                self.row(format!("extern {}", s.ident));
                visit::visit_foreign_item_static(self, s);
            }
            fn visit_macro(&mut self, m: &'a syn::Macro) {
                if m.path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident == "thread_local")
                {
                    self.row("thread_local!".into());
                }
                if let Some(list) = parse_list(m) {
                    for e in &list {
                        self.visit_expr(e);
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (k, srcs) in crates {
            for s in srcs {
                S {
                    krate: k.clone(),
                    file: s.rel.clone(),
                    test: 0,
                    out: &mut out,
                }
                .visit_file(&s.file);
            }
        }
        out.sort();
        out
    }

    /// HT-HAND's census of the certifies over `srcs` (elaborate's src).
    pub(super) fn hand_census(srcs: &[Src]) -> Hand {
        let mut h = Hand::default();
        let certify = certify_fns(srcs);
        for s in srcs {
            let toks = live_tokens(&s.text);
            let mut fl = Vec::new();
            flat(&toks, &mut fl);
            let count = |id: &str| {
                fl.iter()
                    .filter(|t| matches!(t, TokenTree::Ident(i) if i == id))
                    .count()
            };
            if s.rel == CERTIFY_RS {
                // c1 c4
                struct F<'o>(&'o mut Hand, usize);
                impl<'a> Visit<'a> for F<'_> {
                    fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
                        let t = is_test_attr(&m.attrs);
                        self.1 += usize::from(t);
                        visit::visit_item_mod(self, m);
                        self.1 -= usize::from(t);
                    }
                    fn visit_signature(&mut self, sig: &'a syn::Signature) {
                        if self.1 == 0 {
                            if sig.receiver().is_some() {
                                self.0.c1.push(sig.ident.to_string());
                            }
                            if let Some(d) = sig_door(sig) {
                                self.0.c4.push(format!("{}: {d}", sig.ident));
                            }
                        }
                        visit::visit_signature(self, sig);
                    }
                }
                F(&mut h, 0).visit_file(&s.file);
                // c2
                h.c2 = count("self");
                // c3: Elaborator tokens less the impl headers' self types ; Self not a call head
                let impl_heads = s
                    .file
                    .items
                    .iter()
                    .filter(|i| matches!(i, syn::Item::Impl(im) if ty_ns(&im.self_ty).starts_with("Elaborator")))
                    .count();
                let el = count("Elaborator");
                if el != impl_heads {
                    h.c3.push(format!("Elaborator tokens={el} impl headers={impl_heads}"));
                }
                let sn = self_not_call_head(&toks);
                if sn != 0 {
                    h.c3.push(format!("Self tokens not a call head={sn}"));
                }
                // c5
                for id in ["thread_local", "unsafe"] {
                    let n = count(id);
                    if n != 0 {
                        h.c5.push(format!("{id}={n}"));
                    }
                }
                let mut st = 0;
                for (k, t) in fl.iter().enumerate() {
                    if matches!(t, TokenTree::Ident(i) if i == "static")
                        && !matches!(k.checked_sub(1).and_then(|p| fl.get(p)), Some(TokenTree::Punct(p)) if p.as_char() == '\'')
                    {
                        st += 1;
                    }
                }
                if st != 0 {
                    h.c5.push(format!("static={st}"));
                }
                h.lines.push(format!(
                    "SB_HAND certify.rs fns={} receivers={} self={} Elaborator={el} impl_heads={impl_heads} \
                     Self={} Self_not_call_head={sn} c4={} c5={}",
                    certify.len(),
                    h.c1.len(),
                    h.c2,
                    count("Self"),
                    h.c4.len(),
                    h.c5.len()
                ));
            }
            // c6
            if s.rel == "lexscope/body.rs" || s.rel == "block_local/decl_count.rs" {
                let n = count("Elaborator");
                h.lines.push(format!("SB_HAND c6 {} Elaborator={n}", s.rel));
                if n != 0 {
                    h.c6.push(format!("{}: {n}", s.rel));
                }
            }
            // c7 c8
            let mut v = CertV {
                file: s.rel.clone(),
                names: &certify,
                st: Stack::default(),
                calls: Vec::new(),
                defs: 0,
            };
            v.visit_file(&s.file);
            let mut tok = 0;
            for n in &certify {
                tok += count(n);
            }
            let mentions = tok as i64 - (v.defs + v.calls.len()) as i64;
            if mentions != 0 {
                h.c7.push(format!(
                    "{}: {mentions} mention(s) of a certify fn that are no call and no definition",
                    s.rel
                ));
            }
            for (callee, in_fn, text, selfs, closures) in v.calls {
                if selfs != 0 || closures != 0 {
                    h.c7.push(format!(
                        "{} {in_fn}: `{callee}({text})` hands self x{selfs}, closure x{closures}",
                        s.rel
                    ));
                }
                if s.rel == CERTIFY_RS {
                    h.calls_inside += 1;
                } else {
                    h.c8.push([
                        "call".into(),
                        callee,
                        format!("elaborate/src/{}", v.file),
                        in_fn,
                        text,
                        "-".into(),
                    ]);
                }
            }
        }
        h.c8.sort();
        h.lines.push(format!(
            "SB_HAND c7 calls_inside={} calls_outside={} findings={}",
            h.calls_inside,
            h.c8.len(),
            h.c7.len()
        ));
        h
    }

    /// c9's allowed enclosing fns: the fns holding a compute call of g1's pinned rows, and the
    /// fn(s) the pinned feed rows call (found by their definition in `srcs`).
    pub(super) fn c9_allowed(srcs: &[Src], g1: &[Row]) -> BTreeSet<String> {
        let mut ok: BTreeSet<String> = g1
            .iter()
            .filter(|r| r[0] == "call" && r[1] == COMPUTE)
            .map(|r| r[3].clone())
            .collect();
        let feed: BTreeSet<String> = g1
            .iter()
            .filter(|r| r[0] == "call" && r[1] == FEED)
            .map(|r| r[1].clone())
            .collect();
        struct D<'o> {
            st: Stack,
            want: &'o BTreeSet<String>,
            out: &'o mut BTreeSet<String>,
        }
        impl<'a> Visit<'a> for D<'_> {
            fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
                self.st.imp.push(ty_ns(&i.self_ty));
                visit::visit_item_impl(self, i);
                self.st.imp.pop();
            }
            fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
                let t = self.st.item_fn(f);
                if self.want.contains(&f.sig.ident.to_string()) {
                    self.out.insert(self.st.at());
                }
                visit::visit_item_fn(self, f);
                self.st.pop_fn(t);
            }
            fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
                let t = self.st.impl_fn(f);
                if self.want.contains(&f.sig.ident.to_string()) {
                    self.out.insert(self.st.at());
                }
                visit::visit_impl_item_fn(self, f);
                self.st.pop_fn(t);
            }
        }
        for s in srcs {
            D {
                st: Stack::default(),
                want: &feed,
                out: &mut ok,
            }
            .visit_file(&s.file);
        }
        ok
    }

    pub(super) fn hand_msgs(h: &Hand, allowed: &BTreeSet<String>) -> Vec<String> {
        let mut m = Vec::new();
        for f in &h.c1 {
            m.push(format!("SB_HAND c1 `{f}` in certify.rs takes a receiver"));
        }
        if h.c2 != 0 {
            m.push(format!(
                "SB_HAND c2 certify.rs holds {} `self` token(s)",
                h.c2
            ));
        }
        for f in &h.c3 {
            m.push(format!("SB_HAND c3 certify.rs: {f}"));
        }
        for f in &h.c4 {
            m.push(format!(
                "SB_HAND c4 certify.rs fn {f}: a caller can hand a closure or a type in"
            ));
        }
        for f in &h.c5 {
            m.push(format!("SB_HAND c5 certify.rs: {f}"));
        }
        for f in &h.c6 {
            m.push(format!(
                "SB_HAND c6 the record or the counter names Elaborator: {f}"
            ));
        }
        for f in &h.c7 {
            m.push(format!("SB_HAND c7 {f}"));
        }
        for r in &h.c8 {
            if !allowed.contains(&r[3]) {
                m.push(format!(
                    "SB_HAND c9 `{}` is called in `{}` ({}), not in a fn holding a compute call nor the feed fn",
                    r[1], r[3], r[2]
                ));
            }
        }
        m
    }

    #[test]
    fn sb_hand_the_certifies_read_no_elaborator_state() {
        let srcs = load_src();
        let h = hand_census(&srcs);
        let (base, delta) = g1_sections();
        let g1: Vec<Row> = base.iter().chain(&delta).cloned().collect();
        let allowed = c9_allowed(&srcs, &g1);
        let mut lines = h.lines.clone();
        lines.push(format!(
            "SB_HAND c9 allowed={}",
            allowed.iter().cloned().collect::<Vec<_>>().join(" | ")
        ));
        dump("SB_HAND", "line", &lines);
        dump(
            "SB_HANDED",
            "kind\tcallee\tfile\tin_fn\thanded\t-",
            &h.c8.iter().map(row_line).collect::<Vec<_>>(),
        );
        let mut msgs = hand_msgs(&h, &allowed);
        // c8
        msgs.extend(multiset_msgs(
            "SB_HANDED",
            &h.c8,
            &section_rows("SB_HANDED"),
            "a certify call added, removed or handed other tokens outside certify.rs: read what it is \
             handed (no `self`, no local made from `self`), then set the row in the same commit",
        ));
        assert!(
            !h.c8.is_empty(),
            "SB_HANDED: no certify call outside certify.rs (no population)"
        );
        finish("SB_HAND", &msgs);
    }

    #[test]
    fn sb_hand_no_static_item_in_elaborate_or_its_crates() {
        let mut crates = vec![("elaborate".to_string(), load_src())];
        for c in dep_crates() {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(&c)
                .join("src");
            crates.push((c, crate_srcs(&dir)));
        }
        let got = statics(&crates);
        dump(
            "SB_STATICS",
            "kind\tcrate\tfile\titem\t-\t-",
            &got.iter().map(row_line).collect::<Vec<_>>(),
        );
        let want = section_rows("SB_STATICS");
        assert!(
            crates.len() >= 2 && crates.iter().all(|(_, s)| !s.is_empty()),
            "SB_STATICS: a crate with no source (no population)"
        );
        let msgs = multiset_msgs(
            "SB_STATICS",
            &got,
            &want,
            "a static item or thread_local: ambient state a certify could read — a row that needs one \
             adds it with a diff read",
        );
        finish("SB_STATICS", &msgs);
    }

    fn fixture(rel: &str, text: &str) -> Src {
        Src {
            rel: rel.into(),
            text: text.into(),
            file: syn::parse_file(text).expect("fixture parses"),
        }
    }

    /// The planted controls of HT-HAND, in fixture text: each MUST be counted, and the three
    /// lines after them MUST NOT.
    #[test]
    fn sb_hand_fixtures() {
        let cert = |body: &str| {
            fixture(
                CERTIFY_RS,
                &format!(
                    "impl Elaborator<'_> {{\n    pub(crate) fn certify_body(body: &ast::Stmt, e: &str, n: usize) {{ let _ = (body, e, n); }}\n    pub(crate) fn certify_scoped_set(m: &ast::ModuleDecl, r: &[&ast::Stmt], map: &M, g: &G) {{ let _ = (m, r, map, g); }}\n{body}\n}}\n"
                ),
            )
        };
        let site = |body: &str| {
            fixture(
                "instance.rs",
                &format!(
                    "impl Elaborator<'_> {{\n    fn elaborate_instance(&mut self, module: &ast::ModuleDecl) {{\n        let (m, g) = Self::compute_scoped_block_locals(module, &x, &[]);\n{body}\n    }}\n}}\n"
                ),
            )
        };
        let g1 = vec![[
            "call".to_string(),
            COMPUTE.to_string(),
            "elaborate/src/instance.rs".to_string(),
            "Elaborator<'_>::elaborate_instance".to_string(),
            "call".to_string(),
            "[".to_string(),
        ]];
        let run = |srcs: Vec<Src>| {
            let h = hand_census(&srcs);
            let allowed = c9_allowed(&srcs, &g1);
            (hand_msgs(&h, &allowed), h)
        };
        // MU-H1 a Self-typed parameter (c3)
        let (m, _) = run(vec![cert("    fn certify_x(el: &Self) { let _ = el; }")]);
        assert!(
            m.iter().any(|x| x.contains(" c3 ")),
            "MU-H1 not counted: {m:?}"
        );
        // MU-H2 self handed to a certify (c7)
        let (m, _) = run(vec![
            cert(""),
            site("        Self::certify_scoped_set(self, module, &refs, &m, &g);"),
        ]);
        assert!(
            m.iter()
                .any(|x| x.contains(" c7 ") && x.contains("hands self x1")),
            "MU-H2 not counted: {m:?}"
        );
        // MU-H3 a Self-typed binding of self in certify.rs (c2, c3)
        let (m, _) = run(vec![cert(
            "    fn certify_y() { let me: &Self = &*self; let _ = me; }",
        )]);
        assert!(
            m.iter().any(|x| x.contains(" c2 ")) && m.iter().any(|x| x.contains(" c3 ")),
            "MU-H3 not counted: {m:?}"
        );
        // MU-H4 a helper outside certify.rs that calls a certify fn (c9 ; c8 a new row)
        let (m, h) = run(vec![
            cert(""),
            site("        Self::helper(&m);"),
            fixture(
                "instance2.rs",
                "impl Elaborator<'_> { fn helper(m: &u32) { Self::certify_body(b, \"h\", 0); } }",
            ),
        ]);
        assert!(
            m.iter().any(|x| x.contains(" c9 ") && x.contains("helper")),
            "MU-H4 not counted: {m:?}"
        );
        assert!(
            h.c8.iter().any(|r| r[3].ends_with("::helper")),
            "MU-H4: c8 has no new row"
        );
        // MU-H6 a certify call in a nested fn item of a compute-site fn (c9)
        let (m, _) = run(vec![
            cert(""),
            site("        fn nested(b: &ast::Stmt) { Elaborator::certify_body(b, \"n\", 0); }\n        nested(b);"),
        ]);
        assert!(
            m.iter()
                .any(|x| x.contains(" c9 ") && x.contains("::nested")),
            "MU-H6 not counted: {m:?}"
        );
        // c4: a closure parameter
        let (m, _) = run(vec![cert(
            "    fn certify_z(f: &mut impl FnMut(u32)) { f(0); }",
        )]);
        assert!(
            m.iter().any(|x| x.contains(" c4 ")),
            "c4 (impl FnMut) not counted: {m:?}"
        );
        // MU-H5 / MU-H5b / MU-H5c (c5')
        for (name, text) in [
            (
                "MU-H5",
                "static A: u32 = 0;\nfn f() -> &'static str { \"x\" }\n",
            ),
            ("MU-H5b", "extern \"C\" { static D: u32; }\n"),
            ("MU-H5c", "thread_local! { static G: u32 = 0; }\n"),
            (
                "MU-H5 (in a fn)",
                "fn f() { static E: u32 = 0; let _ = E; }\n",
            ),
        ] {
            let got = statics(&[("elaborate".into(), vec![fixture("x.rs", text)])]);
            assert!(!got.is_empty(), "{name} not counted");
        }
        // MUST NOT: a doc line saying self, a `&'static str`, a fn with a lifetime parameter only
        let (m, _) = run(vec![cert(
            "    /// reads no self\n    fn certify_ok<'a>(b: &'a ast::Stmt) -> &'static str { let _ = b; \"\" }",
        )]);
        assert!(m.is_empty(), "a MUST-NOT line was counted: {m:?}");
        let got = statics(&[(
            "elaborate".into(),
            vec![fixture("x.rs", "fn f() -> &'static str { \"\" }\n")],
        )]);
        assert!(
            got.is_empty(),
            "a `&'static str` was counted as a static item: {got:?}"
        );
    }

    /// The source dir this census reads (for a planted copy: `SCOPE_HOME_SRC`).
    #[allow(dead_code)]
    pub(super) fn src_root() -> PathBuf {
        src_dir()
    }
}

/// PIN1 INPUT (PLAN-pinform C2): the rule-input / ruled rows of `scope_home.tables` this commit changed (roles from tests/pinform/roles.tsv),
/// a section or file the parent lacks (PF_NEWSECTION / PF_NEWFILE, RULED) and the fallback that reads it. No difference when
/// $PIN_OLD is unset.
#[test]
fn pin_inputs_scope_home() {
    let mut lines =
        pinform::input_lines("scope_home", "scope_home.tables", "scope_home", &src_dir());
    lines.extend(pinform::newsection_fallback_lines(
        "scope_home",
        "scope_home.tables",
        "scope_home",
    ));
    assert!(
        lines.is_empty(),
        "pin_inputs scope_home.tables: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

/// PIN1 INPUT (PLAN-pinform C2): the rule-input / ruled rows of `structure_ratchet.baseline` this commit changed (roles from tests/pinform/roles.tsv),
/// a section or file the parent lacks (PF_NEWSECTION / PF_NEWFILE, RULED) and the fallback that reads it. No difference when
/// $PIN_OLD is unset.
#[test]
fn pin_inputs_structure_ratchet() {
    let mut lines = pinform::input_lines(
        "scope_home",
        "structure_ratchet.baseline",
        "structure_ratchet",
        &src_dir(),
    );
    lines.extend(pinform::newsection_fallback_lines(
        "scope_home",
        "structure_ratchet.baseline",
        "structure_ratchet",
    ));
    assert!(
        lines.is_empty(),
        "pin_inputs structure_ratchet.baseline: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

/// PIN1 INPUT (PLAN-pinform C2): the rule-input / ruled rows of `pretag_ratchet.baseline` this commit changed (roles from tests/pinform/roles.tsv),
/// a section or file the parent lacks (PF_NEWSECTION / PF_NEWFILE, RULED) and the fallback that reads it. No difference when
/// $PIN_OLD is unset.
#[test]
fn pin_inputs_pretag_ratchet() {
    let mut lines = pinform::input_lines(
        "scope_home",
        "pretag_ratchet.baseline",
        "pretag_ratchet",
        &src_dir(),
    );
    lines.extend(pinform::newsection_fallback_lines(
        "scope_home",
        "pretag_ratchet.baseline",
        "pretag_ratchet",
    ));
    assert!(
        lines.is_empty(),
        "pin_inputs pretag_ratchet.baseline: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}
