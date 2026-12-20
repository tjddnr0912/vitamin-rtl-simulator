//! The nine FQ parameter maps are written in one home (ROADMAP §5.2 BIND-1a, ER §5.1):
//! `crates/elaborate/src/bound/`. The compiler is the first pin: the fields are
//! `Bound<T>` and the mutable accessor is `pub(in crate::bound)`, so a raw `insert` /
//! `remove` / `&mut` through a field outside the home does not compile. This test pins
//! what the compiler does NOT refuse, and the home's own shape, counted per (file,
//! enclosing fn) over `crates/elaborate/src/**/*.rs`:
//!
//! - W0 the writer table: `. w ( )` per (file, fn) inside the home, exactly the moved
//!   funnel, the primitives, the restores and the put-backs.
//! - W1 `Bound :: new_empty (` nine times, in `driver.rs` `new` only.
//! - W2 the field-PLACE forms that compile outside the home (premise C2): F1 `& mut
//!   <recv> . <field>`, F2 `<recv> . <field> =` (an assignment, not `==` / `=>`), F3 a
//!   parenthesised left-hand side naming a field (`( .. <recv> . <field> .. ) =`), F4 a
//!   struct literal or pattern `Self {` / `Elaborator {` (not `-> Self {`): 0, 0, 0 and
//!   the one constructor ; F2's two hits on another struct's `params` field
//!   (`ModuleFacts`, `W2_OTHER_STRUCT`) are listed and counted.
//! - W3 the package constant store: each of its ten maps has one write (`insert` /
//!   `remove` / `entry` / `clear` / `extend` / `retain` / `get_mut` / `append` call, or
//!   F1 / F2) in `elaborate_package` (`pkg_var_aliases` is another store, left out).
//! - W4 DECL-ORDER: `bind_decl (` called by the three tails, one per (file, fn), and its
//!   body's calls in PRE's order: `publish_hier`, `set_meta`, `range ( self )`,
//!   `bind_param_value`, `bind_param_range`, `guessed ( self )`, `mark_guessed`.
//! - W5 the read lanes (BIND-1b, `bound/read.rs`), outside the home: W5a no
//!   `walk_scopes(.., &<recv>.<map>)` over a guarded map (its one row, the value walk
//!   `lookup_scoped`, left when DK2 deleted the fn ; meta and real: `name_meta` / `name_real`) ; W5b no
//!   closure whose body names two or more of the nine maps ; W5c no `walk_scopes_key(..)`
//!   whose arguments spell a `<recv>.<map>.contains_at(` / `.contains_found(` /
//!   `.contains_key(` arm (the hit is a `hit_*` rule ; `contains_at` since §5.2 Q-DECLKEY
//!   DK1-4b-1, where the walk's candidate became an `AtKey`, `contains_found` since DK1-4b-2,
//!   where its found key became a `DeclKey`, `contains_key` from when the window w9 let a text
//!   probe a store: kept after DK3-b deleted the window, no store takes text ; W5b names maps, not verbs, so it
//!   reads a `_found` closure as it reads an `_at` one). Each exception is a row with its reason (`W5A_EXCEPT`, `W5B_EXCEPT`,
//!   `W5C_EXCEPT`). What the token shapes do not see is REVIEW-ONLY: a closure bound
//!   to a name and passed later is seen where it is written, not where it is walked ;
//!   a closure opened after another token than `( , = { ; => :`, `move`, `return` ;
//!   a map read through a local reference or a helper fn. W5a sees a walk re-spelled at
//!   its site and nothing else: a lane call replaced by a bare-key read
//!   (`self.param_meta.get(n)`, `self.real_param_val.get(n)`) is a direct read, allowed
//!   outside the home, so W5a cannot see it (of the 12 battery mutants that name W5a,
//!   k17-k28, it kills k27 and k28 and not k17-k26: W/batch4/battery/SUMMARY.txt:807-829 ;
//!   W5d kills k17-k26: W/batch4/pins/out2/SUMMARY.txt:45-54). W5d closes that: each read
//!   lane's calls `. <lane> (` per (lane, file, fn) outside
//!   the home are a table (`W5D_CALLS`), so a lane call dropped, added or swapped for a
//!   neighbouring rule moves a count (battery k01-k28 ; batch 4 pins r1). What W5d does
//!   not see is REVIEW-ONLY (batch 4 pins-judge r1): two lane calls swapped inside one
//!   (file, fn) (ident_route.rs:99 / :122 in `bare_ident_route` until DK2, entry calls since: NP19-1), a UFCS spelling
//!   `Self::hit_value(self, k)`, a changed argument, a move between closures of one fn.
//!   Also REVIEW-ONLY (batch 4 pins-judge r2, W/batch4/pins-judge2/REPORT.txt:12): two fns
//!   of one name in one file share one key (0 of the 24 fns in `W5D_CALLS` share their name
//!   with another fn of their file at f17a0ff6, `fn <name>` counted per file).
//!   Since §5.2 Q-DECLKEY DK2 a walk site calls a named entry of `lexscope/walk.rs` (one per hit
//!   set, its closure calls the lane): W5a and W5c have no row (their readers stay, a trip for a
//!   re-added `walk_scopes` or a closure at a re-widened walk), W5b keeps two, W5d's lane rows
//!   are the named entries' thirteen (the per-site entry is scope_home's H6 / H6A), and
//!   `the_walk_names_no_guarded_map` (P51) counts the nine maps' field tokens in
//!   `lexscope/walk.rs` (0).
//! - W6 the raw primitives' callers (soundness lens N-S3c): `set_range_raw`,
//!   `clear_range_raw` and `drop_value_raw` per (file, fn) outside the home (`W6_CALLS`:
//!   `elaborate_package` for the package lane, the U6 replay for the raw value remove) ;
//!   `bound/mod.rs`'s "one caller" is this table.
//!
//! - F0-F4 the constant-function frame (BIND-2a, `bound/frame.rs`, `ConstFrame`): its two
//!   maps are private fields, so a raw write outside `frame.rs` does not compile ; F0 each
//!   writer method is one map verb on its own field and nothing else in `frame.rs` writes
//!   a field or hands out `&mut` to one ; F1 the writers' calls per (file, fn) ; F2 their
//!   place among the binding calls of `bind_const_decl` / `eval_const_call_at` (PRE's
//!   order) ; F3 `ConstFrame::new(` per (file, fn) (26) and `&mut ConstFrame` in three
//!   signatures ; F4 no signature takes the value map beside `ConstWidths`, and the
//!   width-only fns are a listed table. REVIEW-ONLY: a frame moved by value or swapped
//!   (`mem::swap` / `replace`), a writer reached through a fn pointer, a macro body.
//! - F5 the frame's read lanes (BIND-2b): F5r inside `frame.rs` each lane is its map
//!   verbs on its fields in its sites' `||` / `&&` order ; outside it F5a no `.env()` and
//!   F5b no method on `.widths()`'s result (a raw read verb), except the listed left sites
//!   (`F5_LEFT`, none) ; F5c `fr.<lane>(` per (file, fn), the 17 read sites ; F5d
//!   `.widths()` per (file, fn), the hand-offs to the width-only fns. REVIEW-ONLY: a lane
//!   or a store reached through a receiver not spelled `fr` (a local bound to
//!   `fr.widths()`, a frame named otherwise), a fn pointer, a macro body.
//!
//! What no shape sees is REVIEW-ONLY in `bound/mod.rs`'s head note: a write through a
//! reference bound earlier, a macro body, `mem::swap` / `replace` of two fields reached
//! through locals of a destructured `Elaborator`, a receiver spelled through a call.
//!
//! The walker is `value_arms_home.rs`'s: proc_macro2 tokens (comments dropped, doc
//! comments arrive as `#[doc]` groups), `#[..]` skipped whole, the item after
//! `#[cfg(test)]` skipped, a `Joint` punct joined to the next for `=> == != ::`, a token
//! keyed by its innermost enclosing `fn` (`-` outside any fn).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

mod pinform;

const HOME: &str = "crates/elaborate/src/bound/";
const SRC: &str = "crates/elaborate/src";
const NINE: [&str; 9] = [
    "params",
    "param_meta",
    "param_range",
    "hier_param_range",
    "hier_params",
    "str_param_raw",
    "real_param_val",
    "wide_param_bits",
    "param_type_guessed",
];
const PKG_STORE: [&str; 10] = [
    "pkg_consts",
    "pkg_types",
    "pkg_enum_labels",
    "pkg_const_meta",
    "pkg_const_range",
    "pkg_real_val",
    "pkg_str_raw",
    "pkg_wide_bits",
    "pkg_array_const_vals",
    "pkg_array_const_meta",
];
const WRITE_VERBS: [&str; 8] = [
    "insert", "remove", "entry", "clear", "extend", "retain", "get_mut", "append",
];

/// W0: (file, fn, `.w()` count, what it writes) inside the home.
#[rustfmt::skip]
const WRITERS: &[(&str, &str, usize, &str)] = &[
    ("write.rs", "bind_param_value", 4, "the value funnel: both ranges and the guessed mark cleared, the value bound"),
    ("write.rs", "unbind_param", 2, "the local range and the value"),
    ("write.rs", "bind_param_range", 4, "both ranges, set or cleared"),
    ("write.rs", "bind_wide_param", 3, "the hier range set or cleared, the wide value"),
    ("write.rs", "set_meta", 1, "primitive"),
    ("write.rs", "clear_meta", 1, "primitive"),
    ("write.rs", "set_range_raw", 1, "primitive (PKG-ORDER, no hier twin)"),
    ("write.rs", "clear_range_raw", 1, "primitive (PKG-ORDER, no hier twin)"),
    ("write.rs", "publish_hier", 1, "primitive"),
    ("write.rs", "set_real", 1, "primitive"),
    ("write.rs", "clear_real", 1, "primitive (U5's suspend)"),
    ("write.rs", "set_str", 1, "primitive"),
    ("write.rs", "set_wide_raw", 1, "primitive"),
    ("write.rs", "clear_wide_raw", 1, "primitive"),
    ("write.rs", "mark_guessed", 1, "primitive"),
    ("write.rs", "drop_value_raw", 1, "primitive (U6, RTN-RAW-REMOVE)"),
    ("undo.rs", "restore_param_meta", 2, "U2"),
    ("undo.rs", "decl_keep_restore", 6, "U4 insert-if-kept"),
    ("undo.rs", "side_restore", 8, "U3 SIDE8 whole-map put-back"),
    ("undo.rs", "put_back_meta", 2, "U5-U8"),
    ("undo.rs", "put_back_range_raw", 2, "U7"),
    ("undo.rs", "put_back_real", 2, "U7"),
    ("undo.rs", "put_back_str", 2, "U7"),
    ("undo.rs", "put_back_wide", 2, "U7"),
];

/// W1 / W2-F4: (file, fn, count) of the constructor forms.
const W1_NEW: (&str, &str, usize) = ("crates/elaborate/src/driver.rs", "new", 9);
const W2_F4: (&str, &str, usize) = ("crates/elaborate/src/driver.rs", "new", 1);

/// W2-F2 hits that are another struct's field of a guarded name, each counted: `f.params =`
/// on `ModuleFacts::params` (`Option<Vec<ParamSlot>>`, expr_size_hier.rs), not the
/// Elaborator's map. A new hit anywhere else, or a third here, fails.
#[rustfmt::skip]
const W2_OTHER_STRUCT: &[(&str, &str, usize)] = &[
    ("crates/elaborate/src/expr_size_hier.rs", "build_module_facts", 1),
    ("crates/elaborate/src/expr_size_hier.rs", "module_facts", 1),
];

/// W4: the three DECL-ORDER callers.
#[rustfmt::skip]
const W4_CALLERS: &[(&str, &str, usize, &str)] = &[
    ("crates/elaborate/src/generate.rs", "lower_gen_module_item", 1, "T2 generate scope (result dropped)"),
    ("crates/elaborate/src/instance.rs", "elaborate_instance", 1, "T1 module body"),
    ("crates/elaborate/src/params.rs", "bind_one_param", 1, "T3 header"),
];
/// W4: `bind_decl`'s body, the calls in PRE's order.
const W4_ORDER: [&str; 7] = [
    "publish_hier",
    "set_meta",
    "range",
    "bind_param_value",
    "bind_param_range",
    "guessed",
    "mark_guessed",
];

/// W5a: a `walk_scopes(.., &<recv>.<guarded map>)` outside the home, (file, fn, map,
/// count, reason). `name_meta` / `name_real` (`bound/read.rs`) are the meta and real
/// walks ; the value walk is `lookup_scoped`.
#[rustfmt::skip]
const W5A_EXCEPT: &[(&str, &str, &str, usize, &str)] = &[
    // §5.2 Q-DECLKEY DK2: `walk_scopes` deleted ; lookup_scoped asks `walk_key_value(name)` (H6's SITE row). The reader stays (P60).
];
/// W5b: a closure outside the home whose body names two or more of the nine maps,
/// (file, fn, count, reason).
#[rustfmt::skip]
const W5B_EXCEPT: &[(&str, &str, usize, &str)] = &[
    ("crates/elaborate/src/decl_scope.rs", "decl_keep_snapshot", 1, "U4's `DeclKept` builder: six `get_new`s (DK1-5b), not a membership test"),
    ("crates/elaborate/src/edge_gate.rs", "binding_encloses", 1, "`other_kind` (wide || real || str || symbols): not a rule's set, also asked alone of the value walk's key ; 1 again since §5.2 Q-DECLKEY DK2: `other_kind_at`, its typed twin of DK1-4b-1, left with the walk's candidate (`walk_key_value_or_other_kind`), `other_kind` stays for the found text key"),
];
/// W5c: a `walk_scopes_key(..)` call outside the home whose arguments spell a
/// `<recv>.<guarded map>.contains_at(` (or `.contains_found(`, `.contains_key(`) arm instead of a
/// `hit_*` rule,
/// (file, fn, count, reason).
#[rustfmt::skip]
const W5C_EXCEPT: &[(&str, &str, usize, &str)] = &[
    // §5.2 Q-DECLKEY DK2: a walk site calls a named entry ; the six multi-map closures are lanes of bound/read.rs. The reader stays.
];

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

/// The workspace the census reads (`PIN_SRC`'s, the PIN1 gate's pass 2, else this one).
fn workspace_root() -> PathBuf {
    pinform::workspace_root()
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

/// Every `crates/elaborate/src/**/*.rs`, relative to the workspace root, sorted.
fn src_files(root: &Path) -> Vec<(String, String)> {
    let mut files = Vec::new();
    rs_files(&root.join(SRC), &mut files);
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

/// The index of the `(` that opens the group whose `)` is at `close`.
fn open_of(t: &[Tok], close: usize) -> Option<usize> {
    let mut d = 0usize;
    for j in (0..=close).rev() {
        if t[j].kind != Kind::P {
            continue;
        }
        match t[j].text.as_str() {
            ")" => d += 1,
            "(" => {
                d -= 1;
                if d == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

/// A field access `. <name>` that is not a method call (the next token is not `(`).
fn field_at(t: &[Tok], i: usize, names: &[&str]) -> bool {
    i >= 1
        && t[i - 1].text == "."
        && t[i].kind == Kind::Id
        && names.contains(&t[i].text.as_str())
        && t.get(i + 1).is_none_or(|x| x.text != "(")
}

/// (rule, key) hits of one source. Rules: W0 `.w()`, W1 `Bound::new_empty(`, W2F1-F4,
/// W3 (`W3:<map>` for a package-store write), W4c a `bind_decl (` call, W4o the
/// `bind_decl` body's order (one hit per call in `W4_ORDER`, keyed `W4o:<i>:<name>`).
fn hits(src: &str) -> Vec<(String, String)> {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    for i in 0..t.len() {
        let v = tx(i);
        let key = t[i].key.clone();
        // W0: `. w ( )`
        if v == "w" && i >= 1 && tx(i - 1) == "." && tx(i + 1) == "(" && tx(i + 2) == ")" {
            out.push(("W0".into(), key.clone()));
        }
        // W1: `Bound :: new_empty (`
        if v == "Bound" && tx(i + 1) == "::" && tx(i + 2) == "new_empty" && tx(i + 3) == "(" {
            out.push(("W1".into(), key.clone()));
        }
        // W2 F1: `& mut <recv> . <field>` (the field not called)
        if v == "&" && tx(i + 1) == "mut" && tx(i + 3) == "." && field_at(&t, i + 4, &NINE) {
            out.push(("W2F1".into(), key.clone()));
        }
        // W2 F2: `<recv> . <field> =`
        if field_at(&t, i, &NINE) && tx(i + 1) == "=" {
            out.push(("W2F2".into(), key.clone()));
        }
        // W2 F3: `( .. . <field> .. ) =`
        if v == ")" && tx(i + 1) == "=" {
            if let Some(o) = open_of(&t, i) {
                if (o + 1..i).any(|j| field_at(&t, j, &NINE)) {
                    out.push(("W2F3".into(), key.clone()));
                }
            }
        }
        // W2 F4: `Self {` / `Elaborator {` (not a return type `-> Self {`)
        if matches!(v, "Self" | "Elaborator") && tx(i + 1) == "{" && (i == 0 || tx(i - 1) != ">") {
            out.push(("W2F4".into(), key.clone()));
        }
        // W3: a package-store write: `. <map> . <verb> (`, `& mut <recv> . <map>`,
        // `<recv> . <map> =`
        if field_at(&t, i, &PKG_STORE) {
            let m = t[i].text.clone();
            let call = tx(i + 1) == "." && WRITE_VERBS.contains(&tx(i + 2)) && tx(i + 3) == "(";
            let amut = i >= 4 && tx(i - 4) == "&" && tx(i - 3) == "mut";
            let assign = tx(i + 1) == "=";
            if call || amut || assign {
                out.push((format!("W3:{m}"), key.clone()));
            }
        }
        // W4c: a `bind_decl (` call (not its definition)
        if v == "bind_decl" && tx(i + 1) == "(" && (i == 0 || tx(i - 1) != "fn") {
            out.push(("W4c".into(), key.clone()));
        }
    }
    // W4o: inside `fn bind_decl`'s body, the calls of W4_ORDER's names, in source order.
    let mut n = 0;
    for (i, tok) in t.iter().enumerate() {
        if tok.key == "bind_decl"
            && W4_ORDER.contains(&tx(i))
            && tx(i + 1) == "("
            && (i == 0 || tx(i - 1) != "fn")
            && (!matches!(tx(i), "range" | "guessed") || tx(i + 2) == "self")
        {
            out.push(("W4o".into(), format!("{n}:{}", tx(i))));
            n += 1;
        }
    }
    out
}

/// The index of the token that closes the group opened at `open` (`(`, `{` or `[`).
fn close_of(t: &[Tok], open: usize) -> usize {
    let mut d = 0usize;
    for (j, x) in t.iter().enumerate().skip(open) {
        if x.kind != Kind::P {
            continue;
        }
        match x.text.as_str() {
            "(" | "{" | "[" => d += 1,
            ")" | "}" | "]" => {
                d -= 1;
                if d == 0 {
                    return j;
                }
            }
            _ => {}
        }
    }
    t.len()
}

/// The body span `[lo, hi)` of the closure whose parameter list opens with the `|` at
/// `i`, or `None` when that `|` is an operator. A closure opens after `( , = { ; => :`,
/// `move` or `return` ; its parameters end at the next `|` (`||` = none) ; a `-> T`
/// return type runs to the `{` ; a braced body is its group, any other body runs to
/// the `,` / `;` at its depth or the bracket that closes the enclosing group.
fn closure_body(t: &[Tok], i: usize) -> Option<(usize, usize)> {
    if t[i].kind != Kind::P || t[i].text != "|" {
        return None;
    }
    let prev = if i == 0 { "(" } else { t[i - 1].text.as_str() };
    if !matches!(
        prev,
        "(" | "," | "=" | "{" | ";" | "=>" | ":" | "move" | "return"
    ) {
        return None;
    }
    let mut end = i + 1;
    if !(t[i].joint && t.get(i + 1).is_some_and(|x| x.text == "|")) {
        while end < t.len() && t[end].text != "|" {
            end += 1;
        }
    }
    let mut b = end + 1;
    if t.get(b).is_some_and(|x| x.text == "-") && t.get(b + 1).is_some_and(|x| x.text == ">") {
        while b < t.len() && t[b].text != "{" {
            b += 1;
        }
    }
    if t.get(b).is_some_and(|x| x.text == "{") {
        return Some((b, close_of(t, b)));
    }
    let mut d = 0i32;
    let mut j = b;
    while j < t.len() {
        if t[j].kind == Kind::P {
            match t[j].text.as_str() {
                "(" | "{" | "[" => d += 1,
                ")" | "}" | "]" => {
                    d -= 1;
                    if d < 0 {
                        break;
                    }
                }
                "," | ";" if d == 0 => break,
                _ => {}
            }
        }
        j += 1;
    }
    Some((b, j))
}

/// W5 (rule, key) hits of one source: `W5a:<map>` a `walk_scopes(.., &<recv>.<map>)` ;
/// `W5b` a closure naming two or more of the nine maps ; `W5c` a `walk_scopes_key(..)`
/// whose arguments spell `<recv>.<map>.contains_at(`, `.contains_found(` or `.contains_key(`.
fn hits_w5(src: &str) -> Vec<(String, String)> {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    for i in 0..t.len() {
        let key = t[i].key.clone();
        if tx(i) == "."
            && tx(i + 2) == "("
            && matches!(tx(i + 1), "walk_scopes" | "walk_scopes_key")
        {
            let close = close_of(&t, i + 2);
            if tx(i + 1) == "walk_scopes" {
                let mut d = 0i32;
                for j in i + 2..close {
                    match tx(j) {
                        "(" | "{" | "[" => d += 1,
                        ")" | "}" | "]" => d -= 1,
                        "," if d == 1 => {
                            if tx(j + 1) == "&"
                                && tx(j + 3) == "."
                                && field_at(&t, j + 4, &NINE)
                                && j + 5 == close
                            {
                                out.push((format!("W5a:{}", tx(j + 4)), key.clone()));
                            }
                        }
                        _ => {}
                    }
                }
            } else if (i + 3..close).any(|j| {
                field_at(&t, j, &NINE)
                    && tx(j + 1) == "."
                    && matches!(tx(j + 2), "contains_at" | "contains_found" | "contains_key")
            }) {
                out.push(("W5c".into(), key.clone()));
            }
        }
        if let Some((lo, hi)) = closure_body(&t, i) {
            let mut named: Vec<&str> = (lo..hi.min(t.len()))
                .filter(|&j| field_at(&t, j, &NINE))
                .map(|j| t[j].text.as_str())
                .collect();
            named.sort_unstable();
            named.dedup();
            if named.len() >= 2 {
                out.push(("W5b".into(), key.clone()));
            }
        }
    }
    out
}

fn in_home(rel: &str) -> bool {
    rel.starts_with(HOME)
}

// =====================================================================================
// PIN1 (PLAN-pinform C4 PF-REST): every check of this file in the one form of tests/pinform/mod.rs. Each assert_eq! map is
// diffed per key: a pinned row (WRITERS W1_NEW W2_F4 W2_OTHER_STRUCT PKG_STORE W4_CALLERS W5D_CALLS W6_CALLS F0_WRITES
// F1_CALLS F3_NEW F3_MUT F4_WIDTHS F5C_CALLS F5D_WIDTHS) is a TABLE line (subject `src:<file>::<fn>`, the counter's typed
// evidence for the key), an order (W4_ORDER F2_ORDER F5R_BODIES) a TABLE line on its fn with every listed token as evidence,
// an exception row (W5A_EXCEPT W5B_EXCEPT W5C_EXCEPT F5_LEFT: a reason, never a count's re-pin) a RULED line, a total over a
// table (F3 26, F5c 17) an AGG line ; every other check (a want-0 shape, P51, an unread home) a CODE line.
// =====================================================================================

/// a key's columns -> its value, as text (one compared map)
type PfMap = BTreeMap<Vec<String>, String>;

/// a key's (file, item) ; a key's typed evidence tokens (POS, token)
type PfSite = (String, Option<String>);
type PfItems = Vec<(String, String)>;

/// a predicate's failure: one CODE line
fn bh_code(rule: &str, msg: &str) -> String {
    pinform::line(
        "bound_home",
        rule,
        "CODE",
        "FAIL",
        "-",
        "-",
        "-",
        "-",
        &format!("msg:{msg}"),
    )
}

/// a total over a table's rows: one AGG line
fn bh_agg(rule: &str, cnst: &str, want: usize, got: usize) -> String {
    pinform::line(
        "bound_home",
        &format!("{rule} COUNT"),
        "AGG",
        "CHANGED",
        "-",
        &format!("ROWS:{rule}"),
        &want.to_string(),
        &got.to_string(),
        &format!("code:bound_home.rs#{cnst}"),
    )
}

/// One compared map, key by key. `at` gives a key's file (workspace-relative) and item ; `ev` its typed tokens.
#[allow(clippy::too_many_arguments)]
fn bh_table(
    rule: &dyn Fn(&[String]) -> String,
    class: &str,
    cnst: &dyn Fn(&[String]) -> String,
    got: &PfMap,
    want: &PfMap,
    at: &dyn Fn(&[String]) -> PfSite,
    ev: &dyn Fn(&[String]) -> PfItems,
) -> Vec<String> {
    let src = workspace_root().join(SRC);
    let mut keys: Vec<&Vec<String>> = got.keys().chain(want.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut out = Vec::new();
    for k in keys {
        let (n, w) = (got.get(k), want.get(k));
        if n == w {
            continue;
        }
        let kind = match (w, n) {
            (None, _) => "NEW",
            (_, None) => "GONE",
            _ => "CHANGED",
        };
        let (rel, item) = at(k);
        let items = ev(k);
        let items: Vec<(&str, &str)> = items
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let (subject, evidence) = match rel.strip_prefix("crates/elaborate/src/") {
            Some(r) => (
                match &item {
                    Some(i) => format!("src:{r}::{i}"),
                    None => format!("src:{r}"),
                },
                pinform::evidence(&src, r, item.as_deref(), &items),
            ),
            None => (
                format!("src:{rel}::{}", item.clone().unwrap_or_default()),
                "?".to_string(),
            ),
        };
        let s = |x: Option<&String>| x.cloned().unwrap_or_else(|| "-".to_string());
        out.push(pinform::line(
            "bound_home",
            &rule(k),
            class,
            kind,
            &subject,
            &evidence,
            &s(w),
            &s(n),
            &format!("code:bound_home.rs#{}:{}", cnst(k), k.join(" · ")),
        ));
    }
    out
}

/// (lane, file, fn) / (file, fn) -> count maps as text
fn bh_map3(m: &BTreeMap<(String, String, String), usize>) -> PfMap {
    m.iter()
        .map(|((a, b, c), n)| (vec![a.clone(), b.clone(), c.clone()], n.to_string()))
        .collect()
}

fn bh_map2(m: &BTreeMap<(String, String), usize>) -> PfMap {
    m.iter()
        .map(|((a, b), n)| (vec![a.clone(), b.clone()], n.to_string()))
        .collect()
}

/// an order or a list of names keyed by its fn: the joined list
fn bh_list(m: &BTreeMap<String, Vec<String>>) -> PfMap {
    m.iter()
        .map(|(k, v)| (vec![k.clone()], v.join(",")))
        .collect()
}

/// a set of keys (present = 1)
fn bh_set(v: &[Vec<String>]) -> PfMap {
    v.iter().map(|k| (k.clone(), "1".to_string())).collect()
}

/// the file of a fn named `f` under elaborate's src (an order or a signature names its fn only)
fn bh_fn_file(f: &str) -> String {
    let src = workspace_root().join(SRC);
    match pinform::item_file(&src, f) {
        Some(r) => format!("{SRC}/{r}"),
        None => format!("{SRC}/?"),
    }
}

/// the leading identifier of a listed token (`3:range ( self )` -> `range`, `env.contains_key` -> `env`, `contains_key`)
fn bh_words(list: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in list.split(',') {
        let t = t.split_once(':').map_or(t, |(_, b)| b);
        for w in t.split('.') {
            let w: String = w
                .trim()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !w.is_empty() && !out.contains(&w) {
                out.push(w);
            }
        }
    }
    out
}

/// an order's evidence: every listed name of either side as a CALL (a field of `env.<verb>` as a FIELD)
fn bh_order_ev(got: &PfMap, want: &PfMap) -> impl Fn(&[String]) -> PfItems {
    let (got, want) = (got.clone(), want.clone());
    move |k: &[String]| {
        let mut out: Vec<(String, String)> = Vec::new();
        for side in [got.get(k), want.get(k)].into_iter().flatten() {
            for t in side.split(',') {
                let t = t.split_once(':').map_or(t, |(_, b)| b);
                if let Some((f, v)) = t.split_once('.') {
                    for x in [("FIELD", f), ("CALL", v)] {
                        let x = (x.0.to_string(), x.1.to_string());
                        if !out.contains(&x) {
                            out.push(x);
                        }
                    }
                } else {
                    for w in bh_words(t).into_iter().take(1) {
                        let x = ("CALL".to_string(), w);
                        if !out.contains(&x) {
                            out.push(x);
                        }
                    }
                }
            }
        }
        out
    }
}

/// the failing test's message: its header and exactly its PIN1 lines
fn bh_finish(name: &str, lines: &[String]) {
    assert!(
        lines.is_empty(),
        "{name}: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

/// a key's own column as its rule / its const named once
fn bh_fixed(s: &'static str) -> impl Fn(&[String]) -> String {
    move |_: &[String]| s.to_string()
}

/// (lane, file, fn) -> (file, fn)
fn bh_at3(k: &[String]) -> PfSite {
    (k[1].clone(), Some(k[2].clone()))
}

/// (file, fn) -> (file, fn)
fn bh_at2(k: &[String]) -> PfSite {
    (k[0].clone(), Some(k[1].clone()))
}

/// the lane of a (lane, file, fn) key as the call it counts
fn bh_call0(k: &[String]) -> PfItems {
    vec![("CALL".to_string(), k[0].clone())]
}

/// W5d / W6: a lane's calls per (lane, file, fn) against its table
fn bh_calls(
    rule: &'static str,
    cnst: &'static str,
    prefix: &str,
    rows: &[(&str, &str, &str, usize)],
) -> Vec<String> {
    bh_table(
        &bh_fixed(rule),
        "TABLE",
        &bh_fixed(cnst),
        &bh_map3(&calls_table(prefix)),
        &bh_map3(&want_table(rows)),
        &bh_at3,
        &bh_call0,
    )
}

#[test]
fn the_read_lanes_are_named() {
    let root = workspace_root();
    let mut got: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for (rel, src) in src_files(&root) {
        if in_home(&rel) {
            continue;
        }
        for (rule, key) in hits_w5(&src) {
            *got.entry((rule, rel.clone(), key)).or_insert(0) += 1;
        }
    }
    let mut want: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for (f, k, m, n, _) in W5A_EXCEPT {
        want.insert((format!("W5a:{m}"), f.to_string(), k.to_string()), *n);
    }
    for (f, k, n, _) in W5B_EXCEPT {
        want.insert(("W5b".into(), f.to_string(), k.to_string()), *n);
    }
    for (f, k, n, _) in W5C_EXCEPT {
        want.insert(("W5c".into(), f.to_string(), k.to_string()), *n);
    }
    // W5 outside the home: a meta / real walk, a multi-map closure or a scope-walk hit spelled at its site instead of
    // `bound/read.rs` -- every row is an exception with its reason (RULED)
    let lines = bh_table(
        &|k| k[0].split(':').next().unwrap_or("W5").to_string(),
        "RULED",
        &|k| match k[0].as_str() {
            "W5b" => "W5B_EXCEPT".to_string(),
            "W5c" => "W5C_EXCEPT".to_string(),
            _ => "W5A_EXCEPT".to_string(),
        },
        &bh_map3(&got),
        &bh_map3(&want),
        &bh_at3,
        &|k| match k[0].as_str() {
            "W5b" => NINE
                .iter()
                .map(|m| ("FIELD".to_string(), m.to_string()))
                .collect(),
            "W5c" => vec![("CALL".to_string(), "walk_scopes_key".to_string())],
            _ => vec![("CALL".to_string(), "walk_scopes".to_string())],
        },
    );
    bh_finish("W5", &lines);
}

/// The read lanes of `bound/read.rs` (W5d).
const READ_LANES: [&str; 15] = [
    "name_meta",
    "name_real",
    "hit_value",
    "hit_value_or_net",
    "hit_wide",
    "hit_wide_value_or_net",
    "hit_real_value_or_net",
    "hit_any_const",
    "hit_any_const_or_net",
    "hit_meta",
    "hit_real",
    "hit_array_const_value_or_net",
    "hit_str_real_value_wide_or_net",
    "hit_value_or_other_kind",
    "hit_net_or_value",
];

/// W5d: (lane, file, fn, calls) outside the home, any receiver (`self`, `me`), a closure
/// keyed to its fn: the sites of `bound/read.rs`'s head note. REVIEW-ONLY (the head note's
/// W5d line): two calls swapped inside one (file, fn), a UFCS spelling, a changed
/// argument, a move between closures of one fn ; two fns of one name in one file.
#[rustfmt::skip]
const W5D_CALLS: &[(&str, &str, &str, usize)] = &[
    // §5.2 Q-DECLKEY DK2: each hit lane is called by one named entry's closure ; the per-site entry is scope_home's H6 / H6A (16 site rows -> 13).
    ("hit_any_const", "crates/elaborate/src/lexscope/walk.rs", "walk_key_any_const", 1),
    ("hit_any_const_or_net", "crates/elaborate/src/lexscope/walk.rs", "walk_key_any_const_or_net", 1),
    ("hit_array_const_value_or_net", "crates/elaborate/src/lexscope/walk.rs", "walk_key_array_const_value_or_net", 1),
    ("hit_meta", "crates/elaborate/src/lexscope/walk.rs", "walk_key_meta", 1),
    ("hit_net_or_value", "crates/elaborate/src/lexscope/walk.rs", "walk_key_net_or_value", 1),
    ("hit_real", "crates/elaborate/src/lexscope/walk.rs", "walk_key_real", 1),
    ("hit_real_value_or_net", "crates/elaborate/src/lexscope/walk.rs", "walk_key_real_value_or_net", 1),
    ("hit_str_real_value_wide_or_net", "crates/elaborate/src/lexscope/walk.rs", "walk_key_str_real_value_wide_or_net", 1),
    ("hit_value", "crates/elaborate/src/lexscope/walk.rs", "walk_key_value", 1),
    ("hit_value_or_net", "crates/elaborate/src/lexscope/walk.rs", "walk_key_value_or_net", 1),
    ("hit_value_or_other_kind", "crates/elaborate/src/lexscope/walk.rs", "walk_key_value_or_other_kind", 1),
    ("hit_wide", "crates/elaborate/src/lexscope/walk.rs", "walk_key_wide", 1),
    ("hit_wide_value_or_net", "crates/elaborate/src/lexscope/walk.rs", "walk_key_wide_value_or_net", 1),
    ("name_meta", "crates/elaborate/src/const_bound.rs", "ast_const_leaves_min32", 1),
    ("name_meta", "crates/elaborate/src/const_eval.rs", "const_expr_signed", 1),
    ("name_meta", "crates/elaborate/src/const_fn.rs", "const_placement_wide", 1),
    ("name_meta", "crates/elaborate/src/const_fn_width.rs", "const_self_width", 1),
    ("name_meta", "crates/elaborate/src/const_fn_width.rs", "const_signed_env", 1),
    ("name_meta", "crates/elaborate/src/elab_task.rs", "elab_arg_shape", 1),
    ("name_meta", "crates/elaborate/src/expr_special.rs", "bits_of_view", 1),
    ("name_meta", "crates/elaborate/src/ident_route.rs", "bare_ident_route", 1),
    ("name_real", "crates/elaborate/src/const_real.rs", "const_eval_real_in_scope", 1),
    ("name_real", "crates/elaborate/src/expr_special.rs", "bits_of_view", 1),
    ("name_real", "crates/elaborate/src/select_scope.rs", "signing_operand_admitted", 1),
    ("name_real", "crates/elaborate/src/strings.rs", "expr_mentions_real_opt", 1),
];

/// The raw primitives whose callers are counted (W6).
const RAW_PRIMS: [&str; 3] = ["set_range_raw", "clear_range_raw", "drop_value_raw"];

/// W6: (primitive, file, fn, calls) outside the home.
#[rustfmt::skip]
const W6_CALLS: &[(&str, &str, &str, usize)] = &[
    ("clear_range_raw", "crates/elaborate/src/package.rs", "elaborate_package", 1),
    ("drop_value_raw", "crates/elaborate/src/frames_reserve.rs", "with_rtn_decl_scope", 1),
    ("set_range_raw", "crates/elaborate/src/package.rs", "elaborate_package", 1),
];

/// W5d / W6 hits of one source: `W5d:<lane>` / `W6:<prim>` a `. <name> (` call (the
/// definition `fn <name> (` is not one).
fn hits_calls(src: &str) -> Vec<(String, String)> {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, tok) in t.iter().enumerate() {
        if tok.text != "." || tx(i + 2) != "(" {
            continue;
        }
        let name = tx(i + 1);
        if READ_LANES.contains(&name) {
            out.push((format!("W5d:{name}"), tok.key.clone()));
        } else if RAW_PRIMS.contains(&name) {
            out.push((format!("W6:{name}"), tok.key.clone()));
        }
    }
    out
}

fn calls_table(prefix: &str) -> BTreeMap<(String, String, String), usize> {
    let root = workspace_root();
    let mut got: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for (rel, src) in src_files(&root) {
        if in_home(&rel) {
            continue;
        }
        for (rule, key) in hits_calls(&src) {
            if let Some(n) = rule.strip_prefix(prefix) {
                *got.entry((n.to_string(), rel.clone(), key)).or_insert(0) += 1;
            }
        }
    }
    got
}

fn want_table(rows: &[(&str, &str, &str, usize)]) -> BTreeMap<(String, String, String), usize> {
    rows.iter()
        .map(|(l, f, k, n)| ((l.to_string(), f.to_string(), k.to_string()), *n))
        .collect()
}

/// P51 (§5.2 Q-DECLKEY DK2): the scope walk's file names none of the nine maps as a field
/// (`field_at`, this file's own walker: a doc line is no token), so no named entry's closure and
/// no helper of the file probes one inline ; an entry reaches one only through a `hit_*` lane
/// (scope_home's H6A, `H6 ARM BLIND`, `H6 HIT HOME`).
#[test]
fn the_walk_names_no_guarded_map() {
    let root = workspace_root();
    let mut n = 0;
    let mut files = 0;
    for (rel, src) in src_files(&root) {
        if rel != "crates/elaborate/src/lexscope/walk.rs" {
            continue;
        }
        files += 1;
        let t = tokens(&src);
        n += (0..t.len()).filter(|&i| field_at(&t, i, &NINE)).count();
    }
    let mut lines = Vec::new();
    if (files, n) != (1, 0) {
        lines.push(bh_code(
            "P51",
            &format!("P51: lexscope/walk.rs read {files} time(s), {n} guarded-map field token(s) (want 1, 0) -- a hit set over one of the nine is a `hit_*` lane of {HOME}"),
        ));
    }
    bh_finish("P51", &lines);
}

#[test]
fn the_read_lane_calls_are_counted() {
    // W5d outside the home: a read lane's calls per (lane, file, fn) -- a lane call dropped, added, replaced by a bare-key
    // read or by a neighbouring rule (a new site is a row)
    bh_finish("W5d", &bh_calls("W5d", "W5D_CALLS", "W5d:", W5D_CALLS));
}

#[test]
fn the_raw_primitives_have_their_callers() {
    // W6 outside the home: a caller of `set_range_raw` / `clear_range_raw` / `drop_value_raw` (each lane has its listed
    // callers)
    bh_finish("W6", &bh_calls("W6", "W6_CALLS", "W6:", W6_CALLS));
}

#[test]
fn walker_controls_calls() {
    let n = |rule: &str, src: &str| hits_calls(src).iter().filter(|(r, _)| r == rule).count();
    // W5d: any receiver, multi-line ; not the definition, not a longer name, not a field.
    let src = "fn f() { self.name_meta(n); me\n .name_meta\n (n); self.name_metas(n); self.name_meta; } fn name_meta(&self) {}";
    assert_eq!(n("W5d:name_meta", src), 2);
    // a lane replaced by a bare-key read is a lost call ; a swapped rule moves two counts.
    assert_eq!(
        n(
            "W5d:name_real",
            "fn f() { self.real_param_val.get(n).copied(); }"
        ),
        0
    );
    let sw = "fn f() { self.walk_scopes_key(s, |k| self.hit_value_or_net(k)); }";
    assert_eq!(n("W5d:hit_value_or_net", sw), 1);
    assert_eq!(n("W5d:hit_value", sw), 0);
    // keyed to the enclosing fn, a closure included.
    assert_eq!(
        hits_calls("fn g() { let c = |k: &str| self.hit_wide(k); }"),
        vec![("W5d:hit_wide".to_string(), "g".to_string())]
    );
    // W6: the three primitives ; not a put-back, not the definition.
    let src = "fn p() { self.set_range_raw(k, r); self.clear_range_raw(&k); self.put_back_range_raw(k, None); } fn drop_value_raw() {} fn q() { s.drop_value_raw(&k); }";
    assert_eq!(n("W6:set_range_raw", src), 1);
    assert_eq!(n("W6:clear_range_raw", src), 1);
    assert_eq!(n("W6:drop_value_raw", src), 1);
    // `#[cfg(test)]` items are skipped.
    assert_eq!(
        n(
            "W5d:hit_value",
            "#[cfg(test)]\nmod t { fn f() { self.hit_value(k); } }\nfn h() {}"
        ),
        0
    );
}

#[test]
fn the_nine_maps_are_written_in_the_home() {
    let root = workspace_root();
    let mut w0: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut outside: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    let mut w4o: Vec<String> = Vec::new();
    let mut seen_home = false;
    for (rel, src) in src_files(&root) {
        let home = in_home(&rel);
        seen_home |= home;
        for (rule, key) in hits(&src) {
            if rule == "W0" && home {
                let file = rel.trim_start_matches(HOME).to_string();
                *w0.entry((file, key)).or_insert(0) += 1;
            } else if rule == "W4o" {
                if rel == format!("{HOME}write.rs") {
                    w4o.push(key);
                }
            } else if home && rule != "W1" {
                // inside the home only W0 / W4o are claimed
            } else {
                *outside.entry((rule, rel.clone(), key)).or_insert(0) += 1;
            }
        }
    }
    let mut lines = Vec::new();
    if !seen_home {
        lines.push(bh_code("W0", &format!("no file under {HOME}")));
    }
    let want_w0: BTreeMap<(String, String), usize> = WRITERS
        .iter()
        .map(|(f, k, n, _)| ((f.to_string(), k.to_string()), *n))
        .collect();
    // W0: the home's writer table (a new writer is a row with its reason)
    lines.extend(bh_table(
        &bh_fixed("W0"),
        "TABLE",
        &bh_fixed("WRITERS"),
        &bh_map2(&w0),
        &bh_map2(&want_w0),
        &|k| (format!("{HOME}{}", k[0]), Some(k[1].clone())),
        &|_| vec![("CALL".to_string(), "w".to_string())],
    ));
    let mut want: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    want.insert(("W1".into(), W1_NEW.0.into(), W1_NEW.1.into()), W1_NEW.2);
    want.insert(("W2F4".into(), W2_F4.0.into(), W2_F4.1.into()), W2_F4.2);
    for (f, k, n) in W2_OTHER_STRUCT {
        want.insert(("W2F2".into(), f.to_string(), k.to_string()), *n);
    }
    for m in PKG_STORE {
        want.insert(
            (
                format!("W3:{m}"),
                "crates/elaborate/src/package.rs".into(),
                "elaborate_package".into(),
            ),
            1,
        );
    }
    for (f, k, n, _) in W4_CALLERS {
        want.insert(("W4c".into(), f.to_string(), k.to_string()), *n);
    }
    // W1-W4 outside the home: a pinned row (W1_NEW W2_F4 W2_OTHER_STRUCT PKG_STORE W4_CALLERS) is a TABLE line ; a
    // field written by place with no pin (W2F1, W2F3, W2F2 / W2F4 off their rows) is a CODE line
    let tabled = |r: &str| matches!(r, "W1" | "W2F4" | "W2F2" | "W4c") || r.starts_with("W3:");
    let (t_got, c_got): (Vec<_>, Vec<_>) = outside.iter().partition(|((r, _, _), _)| tabled(r));
    let t_got: BTreeMap<(String, String, String), usize> =
        t_got.into_iter().map(|(k, v)| (k.clone(), *v)).collect();
    for ((r, f, k), n) in c_got {
        lines.push(bh_code(
            r,
            &format!("{r} outside {HOME}: a guarded field written by place: {f} {k} {n}"),
        ));
    }
    lines.extend(bh_table(
        &|k| k[0].split(':').next().unwrap_or("W").to_string(),
        "TABLE",
        &|k| match k[0].as_str() {
            "W1" => "W1_NEW".to_string(),
            "W2F4" => "W2_F4".to_string(),
            "W2F2" => "W2_OTHER_STRUCT".to_string(),
            "W4c" => "W4_CALLERS".to_string(),
            _ => "PKG_STORE".to_string(),
        },
        &bh_map3(&t_got),
        &bh_map3(&want),
        &bh_at3,
        &|k| match k[0].as_str() {
            "W1" => vec![("CALL".to_string(), "new_empty".to_string())],
            "W2F4" => vec![
                ("WORD".to_string(), "Self".to_string()),
                ("WORD".to_string(), "Elaborator".to_string()),
            ],
            "W2F2" => vec![("FIELD".to_string(), "params".to_string())],
            "W4c" => vec![("CALL".to_string(), "bind_decl".to_string())],
            r => vec![("FIELD".to_string(), r.trim_start_matches("W3:").to_string())],
        },
    ));
    let want_o: Vec<String> = W4_ORDER
        .iter()
        .enumerate()
        .map(|(i, s)| format!("{i}:{s}"))
        .collect();
    // W4: bind_decl's body in PRE's order (hier, meta, range fold, value, range, guessed test, mark)
    let order = |v: Vec<String>| -> PfMap {
        [(vec!["bind_decl".to_string()], v.join(","))]
            .into_iter()
            .collect()
    };
    let (g, w) = (order(w4o), order(want_o));
    lines.extend(bh_table(
        &bh_fixed("W4"),
        "TABLE",
        &bh_fixed("W4_ORDER"),
        &g,
        &w,
        &|_| (format!("{HOME}write.rs"), Some("bind_decl".to_string())),
        &bh_order_ev(&g, &w),
    ));
    bh_finish("W0-W4", &lines);
}

fn count(rule: &str, src: &str) -> usize {
    hits(src).iter().filter(|(r, _)| r == rule).count()
}

#[test]
fn walker_controls() {
    // W0: `.w()` counted, `.w(x)`, `w()` without a receiver, a comment and a string not.
    assert_eq!(
        count(
            "W0",
            "fn f() { self.params.w().insert(k, v); self.x\n .w()\n .remove(k); }"
        ),
        2
    );
    assert_eq!(
        count(
            "W0",
            "fn f() { self.params.w(1); w(); let s = \".w()\"; // self.params.w()\n }"
        ),
        0
    );
    // W1: the call counted, a path in a type or a comment not.
    assert_eq!(
        count(
            "W1",
            "fn new() -> E { E { a: Bound::new_empty(), b: Bound :: new_empty () } }"
        ),
        2
    );
    assert_eq!(
        count(
            "W1",
            "fn f(x: Bound<T>) { /* Bound::new_empty() */ Bound::new(); }"
        ),
        0
    );
    // W2 F1: `&mut <recv>.<field>` on each receiver spelling ; not a method call, not
    // another field, not `&self.params`.
    assert_eq!(
        count(
            "W2F1",
            "fn f() { std::mem::swap(&mut self.params, &mut e.hier_params); g(& mut me . param_meta); }"
        ),
        3
    );
    assert_eq!(
        count(
            "W2F1",
            "fn f() { g(&mut self.params_x); g(&self.params); g(&mut self.params()); }"
        ),
        0
    );
    // W2 F2: an assignment ; not a compare, a match arm, a method, another field.
    assert_eq!(
        count(
            "W2F2",
            "fn f() { self.params = Bound::new_empty(); s.param_range\n = x; }"
        ),
        2
    );
    assert_eq!(
        count(
            "W2F2",
            "fn f() { if self.params == x {} let a = self.params_x = 1; match q { self.params => 0 }; self.params(1); }"
        ),
        0
    );
    // W2 F3: the SIDE8 tuple form and a nested one ; not a call followed by `==`, not a
    // tuple of other fields.
    assert_eq!(
        count(
            "W2F3",
            "fn f() { (self.wide_param_bits, self.param_range) = side; (a, (b, self.params)) = z; }"
        ),
        2
    );
    assert_eq!(
        count(
            "W2F3",
            "fn f() { (self.cur_prefix, self.symbols) = side; if g(self.params) == x {} let (a, b) = (self.params.len(), 1); }"
        ),
        0
    );
    // W2 F4: a struct literal / pattern ; not a return type, not a generic impl head.
    assert_eq!(
        count(
            "W2F4",
            "fn new() -> Self { Self { a: 1 } } fn g(e: E) { let Elaborator { params, .. } = e; }"
        ),
        2
    );
    assert_eq!(
        count(
            "W2F4",
            "fn new() -> Self { make() } impl<'s> Elaborator<'s> { fn h() {} }"
        ),
        0
    );
    // W3: a write verb, `&mut`, an assignment on a store map ; not a read, not
    // `pkg_var_aliases`.
    assert_eq!(
        count(
            "W3:pkg_consts",
            "fn f() { self.pkg_consts.insert(p, c); self.pkg_consts.entry(p); g(&mut self.pkg_consts); self.pkg_consts = m; }"
        ),
        4
    );
    assert_eq!(
        count(
            "W3:pkg_consts",
            "fn f() { self.pkg_consts.get(p); self.pkg_var_aliases.insert(k, v); self.pkg_consts.contains_key(p); }"
        ),
        0
    );
    // W4c: a call (multi-line too), not the definition.
    assert_eq!(
        count(
            "W4c",
            "fn bind_decl(&mut self) {} fn g() { self\n .bind_decl(\n &key, v, meta, r, g); }"
        ),
        1
    );
    // W4o: the order is read from the body ; a swapped body reads swapped.
    let order = |src: &str| -> Vec<String> {
        hits(src)
            .into_iter()
            .filter(|(r, _)| r == "W4o")
            .map(|(_, k)| k)
            .collect()
    };
    let pre = "fn bind_decl(&mut self) { self.publish_hier(k, v); if let Some(m) = meta { self.set_meta(k, m); } let r = range(self); let prev = self.bind_param_value(k, v); self.bind_param_range(k, r); if guessed(self) { self.mark_guessed(k); } prev }";
    assert_eq!(
        order(pre),
        vec![
            "0:publish_hier",
            "1:set_meta",
            "2:range",
            "3:bind_param_value",
            "4:bind_param_range",
            "5:guessed",
            "6:mark_guessed"
        ]
    );
    let m1 = "fn bind_decl(&mut self) { self.publish_hier(k, v); if let Some(m) = meta { self.set_meta(k, m); } let prev = self.bind_param_value(k, v); let r = range(self); self.bind_param_range(k, r); if guessed(self) { self.mark_guessed(k); } prev }";
    assert_ne!(order(m1), order(pre));
    // `#[cfg(test)]` items are skipped.
    assert_eq!(
        count(
            "W2F2",
            "#[cfg(test)]\nmod t { fn f() { self.params = x; } }\nfn g() {}"
        ),
        0
    );
}

fn count_w5(rule: &str, src: &str) -> usize {
    hits_w5(src).iter().filter(|(r, _)| r == rule).count()
}

#[test]
fn walker_controls_w5() {
    // W5a: the meta / real walk on each receiver, multi-line ; not the lane, not
    // another table, not a map that is the walk's first argument.
    assert_eq!(
        count_w5(
            "W5a:param_meta",
            "fn f() { self.walk_scopes(&p.segments[0].name, &self.param_meta); me\n .walk_scopes(n,\n &me.param_meta); }"
        ),
        2
    );
    assert_eq!(
        count_w5(
            "W5a:real_param_val",
            "fn f() { self.walk_scopes(n, &self.real_param_val).is_some(); }"
        ),
        1
    );
    assert_eq!(
        hits_w5("fn f() { self.name_meta(n); self.walk_scopes(n, &self.symbols); self.walk_scopes(&self.params, t); self.walk_scopes(n, &self.param_meta.x); }").len(),
        0
    );
    // W5b: a closure (typed, `move`, a return type, a braced body, a struct literal)
    // naming two maps ; not one map, not a logical `||` between two maps, not a rule.
    assert_eq!(
        count_w5(
            "W5b",
            "fn f() { let o = |k: &str| self.params.contains_key(k) || self.wide_param_bits.contains_key(k); g(move |me: &Self| -> bool { me.params.len() > me.param_meta.len() }); h(|k| D { a: self.str_param_raw.get(k), b: self.real_param_val.get(k) }); }"
        ),
        3
    );
    assert_eq!(
        count_w5(
            "W5b",
            "fn f() { let o = |k: &str| self.params.contains_key(k) || self.symbols.contains_key(k); if self.params.contains_key(k) || self.wide_param_bits.contains_key(k) {} g(|k| self.hit_any_const(k)); x.or_else(|| self.name_meta(n)); }"
        ),
        0
    );
    // a closure that ends at its argument's `,` does not take the next argument's maps
    assert_eq!(
        count_w5(
            "W5b",
            "fn f() { g(|k| self.params.contains_key(k), self.wide_param_bits.len()); }"
        ),
        0
    );
    // W5c: an arm spelled in the walk's argument (one map is enough) ; not a rule, not
    // `symbols` alone, not a `contains_key` outside the call ; the typed verb `contains_at`
    // (DK1-4b-1: the walk's candidate is an AtKey) as well as `contains_key`.
    assert_eq!(
        count_w5(
            "W5c",
            "fn f() { self.walk_scopes_key(n, |k| self.params.contains_at(k)); self\n .walk_scopes_key(&seg.name, |k| { self.symbols.contains_at(k) || self.params.contains_key(at_text(k)) }); }"
        ),
        2
    );
    assert_eq!(
        count_w5(
            "W5c",
            "fn f() { self.walk_scopes_key(n, |k| self.params.contains_key(k)); self\n .walk_scopes_key(&seg.name, |k| { self.symbols.contains_key(k) || self.params.contains_key(k) }); }"
        ),
        2
    );
    assert_eq!(
        count_w5(
            "W5c",
            "fn f() { self.walk_scopes_key(n, |k| self.hit_value(k)).is_some_and(|k| self.params.contains_key(&k)); self.walk_scopes_key(n, |k| self.symbols.contains_key(k)); }"
        ),
        0
    );
    // DK1-4b-2: a found key's verb `contains_found` spelled in the walk's argument is an arm
    // too ; the same verb on the walk's result (outside the call) is not
    assert_eq!(
        count_w5(
            "W5c",
            "fn f() { self.walk_scopes_key(n, |k| self.hit_value(k) && !self.params.contains_found(&key)); self.walk_scopes_key(n, |k| self.hit_value(k)).is_some_and(|k| self.params.contains_found(&k)); }"
        ),
        1
    );
    // W5b names maps, not verbs: a found-key closure (`_found`) is read as an `_at` one
    assert_eq!(
        count_w5(
            "W5b",
            "fn f() { let o = |k: &DeclKey| self.params.contains_found(k) || self.wide_param_bits.contains_found(k); let p = |k: &AtKey| self.params.contains_at(k) || self.wide_param_bits.contains_at(k); }"
        ),
        2
    );
}

// ---- BIND-2a: the constant-function frame (`bound/frame.rs`) ----

/// The frame's home file.
const FRAME: &str = "crates/elaborate/src/bound/frame.rs";
/// The frame's four writer methods.
const FRAME_WRITERS: [&str; 4] = ["bind_shape", "bind_value", "unbind_value", "seed_value"];

/// F0: inside `bound/frame.rs`, (fn, field, write verb, count): each writer is one map
/// verb on its own field, and nothing else in the file writes a field. REVIEW-ONLY (F0
/// does not see them, batch 4 soundness lens N-S3b): `self.env = ..` (a whole field
/// assigned), a verb outside `WRITE_VERBS` (`iter_mut`, `values_mut`, `pop_first`,
/// `split_off`, `first_entry`), `let Self { env, .. } = self`, a method returning
/// `Option<&mut ..>` (`F0ret` counts `-> & mut` only) ; in `bound/mod.rs` the tuple field
/// `.0` beside `w()` (W0 counts `.w()` only).
#[rustfmt::skip]
const F0_WRITES: &[(&str, &str, &str, usize)] = &[
    ("bind_shape", "envw", "insert", 1),
    ("bind_value", "env", "insert", 1),
    ("seed_value", "env", "entry", 1),
    ("unbind_value", "env", "remove", 1),
];

/// F1: (writer, file, fn, calls) outside `bound/frame.rs` (W1-W12 of the plan's site
/// table ; `eval_const_call_at`'s `body` closure is keyed to its fn).
#[rustfmt::skip]
const F1_CALLS: &[(&str, &str, &str, usize)] = &[
    ("bind_shape", "crates/elaborate/src/const_fn.rs", "bind_const_decl", 1),
    ("bind_shape", "crates/elaborate/src/const_fn.rs", "eval_const_call_at", 2),
    ("bind_value", "crates/elaborate/src/const_fn.rs", "bind_const_decl", 2),
    ("bind_value", "crates/elaborate/src/const_fn.rs", "eval_const_call_at", 1),
    ("bind_value", "crates/elaborate/src/const_fn.rs", "exec_const_select_write", 1),
    ("bind_value", "crates/elaborate/src/const_fn.rs", "exec_const_stmt", 1),
    ("seed_value", "crates/elaborate/src/const_fn.rs", "eval_const_call_at", 2),
    ("unbind_value", "crates/elaborate/src/const_fn.rs", "bind_const_decl", 2),
];

/// F2: the calls of these names inside the two binding fns, in source order (PRE's
/// order: a declaration's shape is recorded after `const_redeclared` and before its
/// initializer folds ; a formal's shape, then its value ; the package seed after the
/// formals ; the return variable's shape after the body's declarations, then the
/// "already bound" test, then its seed).
const F2_NAMES: [&str; 14] = [
    "decl_enter",
    "const_decl_wsign",
    "decl_exit",
    "const_redeclared",
    "bind_shape",
    "bind_value",
    "unbind_value",
    "seed_value",
    "const_seed",
    "const_written",
    "eval_const_assign",
    "bind_const_decl",
    "has_value",
    "exec_const_stmt",
];
#[rustfmt::skip]
const F2_ORDER: &[(&str, &[&str])] = &[
    ("bind_const_decl", &[
        "decl_enter", "const_decl_wsign", "decl_exit", "const_redeclared", "bind_shape",
        "bind_value", "const_seed", "eval_const_assign", "bind_value", "const_written",
        "unbind_value", "const_seed", "unbind_value",
    ]),
    ("eval_const_call_at", &[
        "const_decl_wsign", "eval_const_assign", "eval_const_assign", "bind_shape", "bind_value",
        "seed_value", "bind_const_decl", "bind_shape", "has_value", "const_seed",
        "seed_value", "exec_const_stmt", "decl_enter", "decl_exit",
    ]),
];

/// F3: `ConstFrame::new(` per (file, fn) outside `#[cfg(test)]` (26: 24 empty frames
/// where PRE passed `&BTreeMap::new(), &ConstWidths::new()`, the count position's one
/// `empty` frame in `const_placement_wide`, and the callee's frame in
/// `eval_const_call_at`).
#[rustfmt::skip]
const F3_NEW: &[(&str, &str, usize)] = &[
    ("crates/elaborate/src/const_array.rs", "select_init_meta", 1),
    ("crates/elaborate/src/const_eval.rs", "delay_plain_units", 1),
    ("crates/elaborate/src/const_eval.rs", "delay_ticks_in_scope", 3),
    ("crates/elaborate/src/const_eval.rs", "delay_units_in_scope", 1),
    ("crates/elaborate/src/const_fn.rs", "const_eval_in_scope", 8),
    ("crates/elaborate/src/const_fn.rs", "const_int_selfdet", 1),
    ("crates/elaborate/src/const_fn.rs", "const_placement_wide", 1),
    ("crates/elaborate/src/const_fn.rs", "eval_const_call_at", 1),
    ("crates/elaborate/src/const_fn_width/fold_x.rs", "range_bound_fold_ev", 1),
    ("crates/elaborate/src/const_select.rs", "const_param_select", 1),
    ("crates/elaborate/src/const_select.rs", "const_select_self_width", 1),
    ("crates/elaborate/src/const_select.rs", "shifted_select_bits", 1),
    ("crates/elaborate/src/param_query.rs", "override_self_value", 1),
    ("crates/elaborate/src/params.rs", "param_decl_width_opt", 1),
    ("crates/elaborate/src/params.rs", "param_init_x", 1),
    ("crates/elaborate/src/value/arms.rs", "const_eval_cast", 1),
    ("crates/elaborate/src/value/arms.rs", "signing_over_size_cast", 1),
];

/// F3: the three fns whose signature takes `&mut ConstFrame` (they write the frame).
const F3_MUT: [&str; 3] = [
    "bind_const_decl",
    "exec_const_select_write",
    "exec_const_stmt",
];

/// F4b: the fns whose signature names `ConstWidths` (they read widths alone ; fed
/// `fr.widths()` by the frame fns, and the certified producers' maps elsewhere).
#[rustfmt::skip]
const F4_WIDTHS: &[(&str, &str)] = &[
    ("crates/elaborate/src/const_fn_width.rs", "const_self_width"),
    ("crates/elaborate/src/const_fn_width.rs", "const_signed_env"),
    ("crates/elaborate/src/const_fn_width.rs", "ctx_width_names_are_evident"),
    ("crates/elaborate/src/const_fn_width.rs", "select_base_is_certified"),
    ("crates/elaborate/src/const_fn_width/fold_x.rs", "names_real_binding"),
    ("crates/elaborate/src/const_fn_width/fold_x.rs", "x_certified"),
    ("crates/elaborate/src/params.rs", "concat_width_is_declared"),
    ("crates/elaborate/src/params.rs", "declared_env_signed"),
];

/// Each `fn <name>`'s parameter list (the tokens of its first `( .. )` group): (name,
/// texts, key of the `fn` token).
fn signatures(t: &[Tok]) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for i in 0..t.len() {
        if t[i].text != "fn" || t.get(i + 1).is_none_or(|x| x.kind != Kind::Id) {
            continue;
        }
        let mut j = i + 2;
        let mut d = 0i32;
        while j < t.len() {
            match t[j].text.as_str() {
                "<" => d += 1,
                ">" => d -= 1,
                "(" if d == 0 => break,
                "{" | ";" => break,
                _ => {}
            }
            j += 1;
        }
        if t.get(j).is_none_or(|x| x.text != "(") {
            continue;
        }
        let close = close_of(t, j);
        let texts = t[j + 1..close.min(t.len())]
            .iter()
            .map(|x| x.text.clone())
            .collect();
        out.push((t[i + 1].text.clone(), texts));
    }
    out
}

/// `BTreeMap < String , i64 >` at `k` in `s` (any path prefix before `BTreeMap`).
fn value_map_at(s: &[String], k: usize) -> bool {
    let w = ["BTreeMap", "<", "String", ",", "i64", ">"];
    k + w.len() <= s.len() && w.iter().enumerate().all(|(o, x)| s[k + o] == *x)
}

/// F (rule, key) hits of one source: `F0:<fn>:<field>:<verb>` a field write inside the
/// frame file, `F0amut` `& mut self . <field>`, `F0ret` `-> & mut` ; `F1:<writer>` a
/// writer call ; `F2:<fn>` one hit per named call, key `<i>:<name>` ; `F3new` a
/// `ConstFrame :: new (` ; `F3mut:<fn>` a signature with `& mut ConstFrame` ; `F4a:<fn>`
/// a signature naming both maps' types ; `F4b:<fn>` a signature naming `ConstWidths`.
fn hits_f(src: &str, frame_file: bool) -> Vec<(String, String)> {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    let mut f2n: BTreeMap<String, usize> = BTreeMap::new();
    for (i, tok) in t.iter().enumerate() {
        let key = tok.key.clone();
        let v = tx(i);
        if frame_file {
            if v == "self"
                && tx(i + 1) == "."
                && matches!(tx(i + 2), "env" | "envw")
                && tx(i + 3) == "."
                && WRITE_VERBS.contains(&tx(i + 4))
                && tx(i + 5) == "("
            {
                out.push((format!("F0:{key}:{}:{}", tx(i + 2), tx(i + 4)), key.clone()));
            }
            if v == "&"
                && tx(i + 1) == "mut"
                && tx(i + 2) == "self"
                && tx(i + 3) == "."
                && matches!(tx(i + 4), "env" | "envw")
            {
                out.push(("F0amut".into(), key.clone()));
            }
            if v == "-" && tx(i + 1) == ">" && tx(i + 2) == "&" && tx(i + 3) == "mut" {
                out.push(("F0ret".into(), key.clone()));
            }
            continue;
        }
        let call = tx(i + 1) == "(" && (i == 0 || tx(i - 1) != "fn");
        if call && i >= 1 && tx(i - 1) == "." && FRAME_WRITERS.contains(&v) {
            out.push((format!("F1:{v}"), key.clone()));
        }
        if call && F2_NAMES.contains(&v) && F2_ORDER.iter().any(|(k, _)| *k == key) {
            let n = f2n.entry(key.clone()).or_insert(0);
            out.push((format!("F2:{key}"), format!("{n}:{v}")));
            *n += 1;
        }
        if v == "ConstFrame" && tx(i + 1) == "::" && tx(i + 2) == "new" && tx(i + 3) == "(" {
            out.push(("F3new".into(), key.clone()));
        }
    }
    for (name, s) in signatures(&t) {
        if (0..s.len()).any(|k| {
            s[k] == "&"
                && s.get(k + 1).is_some_and(|x| x == "mut")
                && s.get(k + 2).is_some_and(|x| x == "ConstFrame")
        }) {
            out.push((format!("F3mut:{name}"), name.clone()));
        }
        let cw = s.iter().any(|x| x == "ConstWidths");
        let vm = (0..s.len()).any(|k| value_map_at(&s, k));
        if cw && vm {
            out.push((format!("F4a:{name}"), name.clone()));
        }
        if cw {
            out.push((format!("F4b:{name}"), name.clone()));
        }
    }
    out
}

#[test]
fn the_const_frame_has_one_writer_set() {
    let root = workspace_root();
    let mut f0: BTreeMap<String, usize> = BTreeMap::new();
    let mut f1: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    let mut f2: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut f3: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut f3m: Vec<String> = Vec::new();
    let mut f4a: Vec<String> = Vec::new();
    let mut f4b: Vec<(String, String)> = Vec::new();
    let mut seen_frame = false;
    for (rel, src) in src_files(&root) {
        let ff = rel == FRAME;
        seen_frame |= ff;
        for (rule, key) in hits_f(&src, ff) {
            if ff {
                *f0.entry(rule).or_insert(0) += 1;
            } else if let Some(w) = rule.strip_prefix("F1:") {
                *f1.entry((w.to_string(), rel.clone(), key)).or_insert(0) += 1;
            } else if let Some(k) = rule.strip_prefix("F2:") {
                f2.entry(k.to_string()).or_default().push(key);
            } else if rule == "F3new" {
                *f3.entry((rel.clone(), key)).or_insert(0) += 1;
            } else if rule.starts_with("F3mut:") {
                f3m.push(key);
            } else if rule.starts_with("F4a:") {
                f4a.push(format!("{rel} {key}"));
            } else if rule.starts_with("F4b:") {
                f4b.push((rel.clone(), key));
            }
        }
    }
    let mut lines = Vec::new();
    if !seen_frame {
        lines.push(bh_code("F0", &format!("no {FRAME}")));
    }
    let want0: BTreeMap<String, usize> = F0_WRITES
        .iter()
        .map(|(k, f, v, n)| (format!("F0:{k}:{f}:{v}"), *n))
        .collect();
    // F0: in frame.rs each writer is one map verb on its own field ; a field written otherwise or `&mut` to a field taken
    // or returned (F0amut / F0ret: no row) is a CODE line
    for (r, n) in f0.iter().filter(|(r, _)| !r.starts_with("F0:")) {
        lines.push(bh_code(
            "F0",
            &format!("F0: in {FRAME} {r} {n} (a field written otherwise, or `&mut` to a field taken or returned)"),
        ));
    }
    let f0k = |m: &BTreeMap<String, usize>| -> PfMap {
        m.iter()
            .filter(|(r, _)| r.starts_with("F0:"))
            .map(|(r, n)| {
                (
                    r.split(':').skip(1).map(str::to_string).collect(),
                    n.to_string(),
                )
            })
            .collect()
    };
    lines.extend(bh_table(
        &bh_fixed("F0"),
        "TABLE",
        &bh_fixed("F0_WRITES"),
        &f0k(&f0),
        &f0k(&want0),
        &|k| (FRAME.to_string(), k.first().cloned()),
        &|k| {
            vec![
                ("CALL".to_string(), k.get(2).cloned().unwrap_or_default()),
                ("FIELD".to_string(), k.get(1).cloned().unwrap_or_default()),
            ]
        },
    ));
    let want1: BTreeMap<(String, String, String), usize> = F1_CALLS
        .iter()
        .map(|(w, f, k, n)| ((w.to_string(), f.to_string(), k.to_string()), *n))
        .collect();
    // F1: a frame writer's calls per (writer, file, fn) (a new writer site is a row)
    lines.extend(bh_table(
        &bh_fixed("F1"),
        "TABLE",
        &bh_fixed("F1_CALLS"),
        &bh_map3(&f1),
        &bh_map3(&want1),
        &bh_at3,
        &bh_call0,
    ));
    let want2: BTreeMap<String, Vec<String>> = F2_ORDER
        .iter()
        .map(|(k, names)| {
            (
                k.to_string(),
                names
                    .iter()
                    .enumerate()
                    .map(|(i, s)| format!("{i}:{s}"))
                    .collect(),
            )
        })
        .collect();
    // F2: a frame write's place in bind_const_decl / eval_const_call_at (PRE's order)
    let (g2, w2) = (bh_list(&f2), bh_list(&want2));
    lines.extend(bh_table(
        &bh_fixed("F2"),
        "TABLE",
        &bh_fixed("F2_ORDER"),
        &g2,
        &w2,
        &|k| (bh_fn_file(&k[0]), Some(k[0].clone())),
        &bh_order_ev(&g2, &w2),
    ));
    let want3: BTreeMap<(String, String), usize> = F3_NEW
        .iter()
        .map(|(f, k, n)| ((f.to_string(), k.to_string()), *n))
        .collect();
    // F3: `ConstFrame::new(` per (file, fn) (an empty frame or a new frame is a row) ; 26 outside #[cfg(test)]
    let f3_rows = bh_table(
        &bh_fixed("F3"),
        "TABLE",
        &bh_fixed("F3_NEW"),
        &bh_map2(&f3),
        &bh_map2(&want3),
        &bh_at2,
        &|_| vec![("CALL".to_string(), "new".to_string())],
    );
    lines.extend(f3_rows);
    let n3 = f3.values().sum::<usize>();
    if n3 != 26 {
        lines.push(bh_agg("F3", "F3_NEW", 26, n3));
    }
    // F3: a signature that takes `&mut ConstFrame` (only the three writers' hosts write the frame)
    f3m.sort();
    let one = |v: &[String]| -> Vec<Vec<String>> { v.iter().map(|s| vec![s.clone()]).collect() };
    let want3m: Vec<String> = F3_MUT.iter().map(|s| s.to_string()).collect();
    lines.extend(bh_table(
        &bh_fixed("F3mut"),
        "TABLE",
        &bh_fixed("F3_MUT"),
        &bh_set(&one(&f3m)),
        &bh_set(&one(&want3m)),
        &|k| (bh_fn_file(&k[0]), Some(k[0].clone())),
        &|_| vec![("TYPE".to_string(), "ConstFrame".to_string())],
    ));
    // F4a: a fn takes `BTreeMap<String, i64>` beside `ConstWidths` (the two maps travel as one `ConstFrame`)
    for f in &f4a {
        lines.push(bh_code(
            "F4a",
            &format!("F4a: a fn takes `BTreeMap<String, i64>` beside `ConstWidths`: {f}"),
        ));
    }
    // F4b: the fns that take `ConstWidths` alone (a frame fn takes `&ConstFrame`)
    f4b.sort();
    let want4b: Vec<(String, String)> = F4_WIDTHS
        .iter()
        .map(|(f, k)| (f.to_string(), k.to_string()))
        .collect();
    let two = |v: &[(String, String)]| -> Vec<Vec<String>> {
        v.iter().map(|(a, b)| vec![a.clone(), b.clone()]).collect()
    };
    lines.extend(bh_table(
        &bh_fixed("F4b"),
        "TABLE",
        &bh_fixed("F4_WIDTHS"),
        &bh_set(&two(&f4b)),
        &bh_set(&two(&want4b)),
        &bh_at2,
        &|_| vec![("TYPE".to_string(), "ConstWidths".to_string())],
    ));
    bh_finish("F0-F4", &lines);
}

fn count_f(rule: &str, src: &str, frame_file: bool) -> usize {
    hits_f(src, frame_file)
        .iter()
        .filter(|(r, _)| r == rule)
        .count()
}

#[test]
fn walker_controls_f() {
    // F0: a field write verb on each field (multi-line) ; not a read, not another
    // receiver's field, not a local named `env`.
    assert_eq!(
        count_f(
            "F0:bind_value:env:insert",
            "impl F { fn bind_value(&mut self) { self.env.insert(n, v); self\n .env\n .insert(m, w); self.env.get(n); env.insert(n, v); x.env.insert(n, v); } }",
            true
        ),
        2
    );
    assert_eq!(
        count_f(
            "F0:seed_value:envw:entry",
            "impl F { fn seed_value(&mut self) { self.envw.entry(k).or_insert(0); } }",
            true
        ),
        1
    );
    assert_eq!(
        count_f(
            "F0amut",
            "impl F { fn a(&mut self) -> &mut BTreeMap<String, i64> { &mut self.env } fn b(&self) -> &ConstWidths { &self.envw } }",
            true
        ),
        1
    );
    assert_eq!(
        count_f(
            "F0ret",
            "impl F { fn a(&mut self) -> &mut BTreeMap<String, i64> { &mut self.env } fn b(&self) -> &ConstWidths { &self.envw } }",
            true
        ),
        1
    );
    // F1: a method call on any receiver, multi-line ; not the definition, not a free fn,
    // not a longer name.
    assert_eq!(
        count_f(
            "F1:bind_value",
            "fn f() { fr.bind_value(n, 0); self.fr\n .bind_value(\n n, v); }",
            false
        ),
        2
    );
    assert_eq!(
        count_f(
            "F1:bind_value",
            "fn bind_value(&mut self) {} fn g() { bind_value(n); fr.bind_values(n); }",
            false
        ),
        0
    );
    // F2: the order is read from the body ; a swapped body reads swapped ; another fn
    // is not read.
    let order = |src: &str| -> Vec<String> {
        hits_f(src, false)
            .into_iter()
            .filter(|(r, _)| r == "F2:bind_const_decl")
            .map(|(_, k)| k)
            .collect()
    };
    let pre = "fn bind_const_decl() { self.const_redeclared(n); fr.bind_shape(n, m); match i { Some(e) => match self.eval_const_assign(e, fr) { Some(v) => { fr.bind_value(n, v); } None => {} }, _ => {} } } fn g() { fr.bind_value(n, 1); }";
    assert_eq!(
        order(pre),
        vec![
            "0:const_redeclared",
            "1:bind_shape",
            "2:eval_const_assign",
            "3:bind_value"
        ]
    );
    let m2 = "fn bind_const_decl() { self.const_redeclared(n); match i { Some(e) => match self.eval_const_assign(e, fr) { Some(v) => { fr.bind_shape(n, m); fr.bind_value(n, v); } None => {} }, _ => {} } }";
    assert_ne!(order(m2), order(pre));
    // F3: the constructor on each spelling ; not `ConstFrame {`, not another type's new.
    assert_eq!(
        count_f(
            "F3new",
            "fn f() { g(&ConstFrame::new()); let mut fr = ConstFrame :: new (); let x = ConstWidths::new(); }",
            false
        ),
        2
    );
    assert_eq!(
        count_f(
            "F3new",
            "fn new() -> Self { ConstFrame { env: BTreeMap::new(), envw: BTreeMap::new() } }",
            false
        ),
        0
    );
    // F3 / F4: a signature's parameter list only (not its return type, not a body) ;
    // generics before the list ; a path prefix on `BTreeMap`.
    assert_eq!(
        count_f(
            "F3mut:w",
            "fn w<'a>(&self, fr: &mut ConstFrame, d: u32) -> &mut ConstFrame { x } fn r(fr: &ConstFrame) { let y: &mut ConstFrame = z; }",
            false
        ),
        1
    );
    assert_eq!(
        count_f(
            "F4a:two",
            "fn two(e: &Expr, env: &std::collections::BTreeMap<String, i64>,\n envw: &ConstWidths) {} fn one(envw: &ConstWidths) -> BTreeMap<String, i64> { x }",
            false
        ),
        1
    );
    assert_eq!(
        hits_f(
            "fn one(envw: &ConstWidths) -> BTreeMap<String, i64> { x } fn v(env: &BTreeMap<String, u32>, w: &ConstWidths) {}",
            false
        )
        .iter()
        .filter(|(r, _)| r.starts_with("F4a:"))
        .count(),
        0
    );
    assert_eq!(
        count_f(
            "F4b:one",
            "fn one(envw: &ConstWidths) -> BTreeMap<String, i64> { x } fn r(fr: &ConstFrame) -> &ConstWidths { y }",
            false
        ),
        1
    );
    // `#[cfg(test)]` items are skipped.
    assert_eq!(
        count_f(
            "F3new",
            "#[cfg(test)]\nmod t { fn f() { g(&ConstFrame::new()); } }\nfn h() {}",
            false
        ),
        0
    );
}

// ---- BIND-2b: the frame's read lanes (`bound/frame.rs`) ----

/// The frame's read lanes (`fr.<lane>(` outside `bound/frame.rs`).
const FRAME_LANES: [&str; 7] = [
    "is_empty",
    "is_local",
    "is_local_w",
    "is_declared",
    "has_value",
    "value",
    "shape",
];

/// F5r: inside `bound/frame.rs`, each lane's body as its `self.<field>.<verb>` reads in
/// source order (the `||` / `&&` order is the site's PRE order: `is_local` env first,
/// `is_local_w` envw first).
#[rustfmt::skip]
const F5R_BODIES: &[(&str, &[&str])] = &[
    ("has_value", &["env.contains_key"]),
    ("is_declared", &["envw.contains_key"]),
    ("is_empty", &["env.is_empty", "envw.is_empty"]),
    ("is_local", &["env.contains_key", "envw.contains_key"]),
    ("is_local_w", &["envw.contains_key", "env.contains_key"]),
    ("shape", &["envw.get"]),
    ("value", &["env.get"]),
];

/// F5c: (lane, file, fn, calls) outside `bound/frame.rs`, receiver `fr` (the 17 read
/// sites of the BIND-2 plan's table 3 ; a closure is keyed to its fn).
#[rustfmt::skip]
const F5C_CALLS: &[(&str, &str, &str, usize)] = &[
    ("has_value", "crates/elaborate/src/const_fn.rs", "eval_const_call_at", 1),
    ("is_declared", "crates/elaborate/src/const_fn.rs", "eval_const_env", 1),
    ("is_empty", "crates/elaborate/src/const_fn.rs", "const_clog2_selfdet", 1),
    ("is_empty", "crates/elaborate/src/const_fn.rs", "eval_const_env", 2),
    ("is_empty", "crates/elaborate/src/const_fn_width/fold.rs", "fold_ctx", 1),
    ("is_local", "crates/elaborate/src/const_fn_width/fold.rs", "fold_ctx", 1),
    ("is_local", "crates/elaborate/src/value/arms.rs", "selfdet_truth_arm", 1),
    ("is_local_w", "crates/elaborate/src/const_fn.rs", "const_placement_wide", 2),
    ("shape", "crates/elaborate/src/const_fn.rs", "const_placement_wide", 1),
    ("shape", "crates/elaborate/src/const_fn.rs", "exec_const_select_write", 1),
    ("shape", "crates/elaborate/src/const_fn.rs", "exec_const_stmt", 1),
    ("value", "crates/elaborate/src/const_fn.rs", "const_placement_wide", 1),
    ("value", "crates/elaborate/src/const_fn.rs", "eval_const_call_at", 1),
    ("value", "crates/elaborate/src/const_fn.rs", "eval_const_env", 1),
    ("value", "crates/elaborate/src/const_fn.rs", "exec_const_select_write", 1),
];

/// F5a / F5b: the sites left at PRE's raw verb (file, fn, count, reason) -- none: every
/// read site re-pointed with its host fn's release asm equal to BIND-2a's
/// (W/bind2/build_b/asm/cmp3.txt). A row here names a site that kept `fr.env()` /
/// `fr.widths().<verb>` and why.
const F5_LEFT: &[(&str, &str, usize, &str)] = &[];

/// F5d: `.widths()` per (file, fn) outside `bound/frame.rs`: each hands `envw` to one of
/// the 8 width-only fns (F4b) and reads nothing itself.
#[rustfmt::skip]
const F5D_WIDTHS: &[(&str, &str, usize)] = &[
    ("crates/elaborate/src/const_fn.rs", "const_pow_exponent_selfdet", 1),
    ("crates/elaborate/src/const_fn.rs", "const_unsigned_selfdet", 1),
    ("crates/elaborate/src/const_fn_width/fold.rs", "fold_assign", 2),
    ("crates/elaborate/src/const_fn_width/fold.rs", "fold_ctx", 7),
    ("crates/elaborate/src/const_fn_width/fold.rs", "fold_self", 2),
    ("crates/elaborate/src/const_fn_width/fold.rs", "fold_shift_count", 3),
    ("crates/elaborate/src/value/arms.rs", "const_size_cast", 1),
];

/// F5 (rule, key) hits of one source: in the frame file `F5r:<fn>` one per
/// `self . <field> . <verb> (` read, key `<field>.<verb>` ; outside it `F5a` a
/// `. env ( )`, `F5b` a `. widths ( ) . <id> (` (a raw verb on the width map), `F5c:<lane>`
/// a `fr . <lane> (`, `F5d` a `. widths ( )`.
fn hits_f5(src: &str, frame_file: bool) -> Vec<(String, String)> {
    let t = tokens(src);
    let tx = |i: usize| t.get(i).map_or("", |x| x.text.as_str());
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, tok) in t.iter().enumerate() {
        let key = tok.key.clone();
        let v = tx(i);
        if frame_file {
            if v == "self"
                && tx(i + 1) == "."
                && matches!(tx(i + 2), "env" | "envw")
                && tx(i + 3) == "."
                && t.get(i + 4).is_some_and(|x| x.kind == Kind::Id)
                && tx(i + 5) == "("
                && FRAME_LANES.contains(&key.as_str())
            {
                out.push((format!("F5r:{key}"), format!("{}.{}", tx(i + 2), tx(i + 4))));
            }
            continue;
        }
        if v == "." && tx(i + 1) == "env" && tx(i + 2) == "(" && tx(i + 3) == ")" {
            out.push(("F5a".into(), key.clone()));
        }
        if v == "." && tx(i + 1) == "widths" && tx(i + 2) == "(" && tx(i + 3) == ")" {
            out.push(("F5d".into(), key.clone()));
            if tx(i + 4) == "."
                && t.get(i + 5).is_some_and(|x| x.kind == Kind::Id)
                && tx(i + 6) == "("
            {
                out.push(("F5b".into(), key.clone()));
            }
        }
        if v == "fr" && tx(i + 1) == "." && FRAME_LANES.contains(&tx(i + 2)) && tx(i + 3) == "(" {
            out.push((format!("F5c:{}", tx(i + 2)), key.clone()));
        }
    }
    out
}

#[test]
fn the_const_frame_reads_through_its_lanes() {
    let root = workspace_root();
    let mut f5r: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut f5ab: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut f5c: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    let mut f5d: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (rel, src) in src_files(&root) {
        let ff = rel == FRAME;
        for (rule, key) in hits_f5(&src, ff) {
            if let Some(k) = rule.strip_prefix("F5r:") {
                f5r.entry(k.to_string()).or_default().push(key);
            } else if rule == "F5a" || rule == "F5b" {
                *f5ab.entry((rel.clone(), key)).or_insert(0) += 1;
            } else if let Some(l) = rule.strip_prefix("F5c:") {
                *f5c.entry((l.to_string(), rel.clone(), key)).or_insert(0) += 1;
            } else if rule == "F5d" {
                *f5d.entry((rel.clone(), key)).or_insert(0) += 1;
            }
        }
    }
    let want_r: BTreeMap<String, Vec<String>> = F5R_BODIES
        .iter()
        .map(|(k, b)| (k.to_string(), b.iter().map(|s| s.to_string()).collect()))
        .collect();
    let mut lines = Vec::new();
    // F5r: in frame.rs a read lane is its one map verb on its fields in its sites' order
    let (gr, wr) = (bh_list(&f5r), bh_list(&want_r));
    lines.extend(bh_table(
        &bh_fixed("F5r"),
        "TABLE",
        &bh_fixed("F5R_BODIES"),
        &gr,
        &wr,
        &|k| (FRAME.to_string(), Some(k[0].clone())),
        &bh_order_ev(&gr, &wr),
    ));
    let want_ab: BTreeMap<(String, String), usize> = F5_LEFT
        .iter()
        .map(|(f, k, n, _)| ((f.to_string(), k.to_string()), *n))
        .collect();
    // F5a / F5b: a raw read verb on the frame's stores outside frame.rs (`.env()` or `.widths().<verb>(`) is a listed
    // left site with its reason (RULED)
    lines.extend(bh_table(
        &bh_fixed("F5ab"),
        "RULED",
        &bh_fixed("F5_LEFT"),
        &bh_map2(&f5ab),
        &bh_map2(&want_ab),
        &bh_at2,
        &|_| {
            vec![
                ("CALL".to_string(), "env".to_string()),
                ("CALL".to_string(), "widths".to_string()),
            ]
        },
    ));
    let want_c: BTreeMap<(String, String, String), usize> = F5C_CALLS
        .iter()
        .map(|(l, f, k, n)| ((l.to_string(), f.to_string(), k.to_string()), *n))
        .collect();
    // F5c: a read lane's calls per (lane, file, fn) (a new read site is a row) ; 17 read sites
    lines.extend(bh_table(
        &bh_fixed("F5c"),
        "TABLE",
        &bh_fixed("F5C_CALLS"),
        &bh_map3(&f5c),
        &bh_map3(&want_c),
        &bh_at3,
        &bh_call0,
    ));
    let n5 = f5c.values().sum::<usize>();
    if n5 != 17 {
        lines.push(bh_agg("F5c", "F5C_CALLS", 17, n5));
    }
    let want_d: BTreeMap<(String, String), usize> = F5D_WIDTHS
        .iter()
        .map(|(f, k, n)| ((f.to_string(), k.to_string()), *n))
        .collect();
    // F5d: `.widths()` per (file, fn) (it only hands `envw` to a width-only fn)
    lines.extend(bh_table(
        &bh_fixed("F5d"),
        "TABLE",
        &bh_fixed("F5D_WIDTHS"),
        &bh_map2(&f5d),
        &bh_map2(&want_d),
        &bh_at2,
        &|_| vec![("CALL".to_string(), "widths".to_string())],
    ));
    bh_finish("F5", &lines);
}

fn count_f5(rule: &str, src: &str, frame_file: bool) -> usize {
    hits_f5(src, frame_file)
        .iter()
        .filter(|(r, _)| r == rule)
        .count()
}

#[test]
fn walker_controls_f5() {
    // F5r: a lane's field reads in order, multi-line ; not a writer, not another fn's
    // read, not a field of another receiver.
    let body = |src: &str, k: &str| -> Vec<String> {
        hits_f5(src, true)
            .into_iter()
            .filter(|(r, _)| r == &format!("F5r:{k}"))
            .map(|(_, v)| v)
            .collect()
    };
    let pre = "impl F { fn is_local(&self, n: &str) -> bool { self.env.contains_key(n) || self\n .envw\n .contains_key(n) } fn other(&self) { self.env.get(n); } fn bind_value(&mut self) { self.env.insert(n, v); x.env.get(n); } }";
    assert_eq!(
        body(pre, "is_local"),
        vec!["env.contains_key", "envw.contains_key"]
    );
    let swapped = "impl F { fn is_local(&self, n: &str) -> bool { self.envw.contains_key(n) || self.env.contains_key(n) } }";
    assert_ne!(body(swapped, "is_local"), body(pre, "is_local"));
    assert_eq!(count_f5("F5r:other", pre, true), 0);
    assert_eq!(count_f5("F5r:bind_value", pre, true), 0);
    // F5a: `.env()` on any receiver, multi-line ; not a field, not `env(` as a free fn,
    // not a longer name.
    assert_eq!(
        count_f5(
            "F5a",
            "fn f() { fr.env().get(n); caller\n .env\n ()\n .is_empty(); env(); fr.envs(); fr.env.get(n); }",
            false
        ),
        2
    );
    // F5b: a method on `widths()`'s result ; the hand-off to a width-only fn is F5d only.
    let src = "fn f() { fr.widths().contains_key(n); fr\n .widths()\n .get(n); self.const_self_width(e, fr.widths()); }";
    assert_eq!(count_f5("F5b", src, false), 2);
    assert_eq!(count_f5("F5d", src, false), 3);
    // F5c: the receiver `fr` and a lane name ; not another receiver, not a longer name,
    // not the definition.
    assert_eq!(
        count_f5(
            "F5c:value",
            "fn f() { fr.value(n); fr\n .value(\n n); x.value(n); fr.values(n); } fn value(&self) {}",
            false
        ),
        2
    );
    assert_eq!(
        count_f5(
            "F5c:is_local_w",
            "fn f() { fr.is_local_w(r); fr.is_local(r); }",
            false
        ),
        1
    );
    // `#[cfg(test)]` items are skipped.
    assert_eq!(
        count_f5(
            "F5a",
            "#[cfg(test)]\nmod t { fn f() { fr.env().get(n); } }\nfn h() {}",
            false
        ),
        0
    );
}
