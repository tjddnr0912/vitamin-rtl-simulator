//! The home test of §5.2 Q-ESCATOM EA1 (the typed records beside PRE's text, and the dual that logs
//! where they disagree), computed by `syn` over the source on every build of the tests:
//!
//! - HB8a H-BIRTH8 B-a: every `func_table` / `task_table` WRITE (a method `insert`, `entry`,
//!   `get_mut`, `append`, `extend`, `retain`, `clear` or `or_insert*` on a receiver whose last field
//!   is one of the two tables) in `elaborate/src` is 0 — an entry is born only in the door
//!   (`lexscope/rtn.rs`: `rtn_birth_func` / `rtn_birth_task`, whose shared body writes through
//!   parameters) ; the moves (`remove`, `mem::take` / `mem::swap` / `mem::replace` of a table) are
//!   listed (`HB8_MOVES`), not writes. Each `rtn_birth_*` call's mode and origin per (file, fn) is the
//!   table `HB8_BIRTHS` (the 13 births). B-c: a fn holding a `Pkg` birth calls `rtn_key_scoped`.
//! - HDP H-DUALPURE: every closure passed to `dual_seen`, and the body of every record-answer fn of
//!   lexscope (`rec_*`, `*_rec`, `pre_*`, `pkg_ans`, `name_ans`, `of_key`, `read_node`, `read_rtn`),
//!   holds no `& mut self`, no `?`, `return`, `panic!`, `unwrap`, `expect`, index expression, no
//!   read of `.sink`, no read of a field of `HDP_CELL_FIELDS` (the Elaborator's interior-mutable
//!   fields ; `dual` only inside `escatom.rs`), and no call of `HDP_CALLS` ; a record fn's `loop` /
//!   `while` that follows `.parent` names `ScopeId(0)`. `HDP_CELL_FIELDS` equals the fields of
//!   `struct Elaborator` whose type reaches a `Cell` / `RefCell` / `OnceCell` / `UnsafeCell`,
//!   directly or through a struct / enum of the crate (derived on every run). The word
//!   `debug_assertions` (an identifier, or text inside a literal or a doc comment) occurs twice in
//!   `escatom.rs` and 0 times in `lexscope/` ; its other files' counts are T's (`HDP_DBG_OTHER`, a
//!   ratchet: the clause "only in escatom.rs" is false on T ; two of T's 14 are doc text).
//! - HSR the syn ratchet: text cuts with a separator literal (`'.'`, `'['`, `']'`, `'$'`, `"::"`,
//!   `'@'`, char or one-char string) by `split` / `rsplit` / `split_once` / `rsplit_once` / `splitn`
//!   / `rsplitn` / `find` / `rfind` / `strip_prefix` / `strip_suffix`, counted per (crate, file, fn)
//!   over `elaborate/src` and `hdl-parser/src` against `escatom_home.baseline` ; a count that rises,
//!   or a (crate, file, fn) not in the baseline, fails ; a count that falls fails until the baseline
//!   row is lowered (or removed at 0) in the same commit: the baseline is the measured state.
//!
//! - HREL (Q-NAMERES S4.3, structure review W2 / T3 ; plan pass 4, E2: every list derived): a record
//!   with no release reader is gated or names what it is owed. The members are derived on every run:
//!   the fields of `struct Sidecars` ; for a field no release code reads, the fields of the struct its
//!   drain returns (and of the structs inside it). A release read is `<sc>.<field>` in the production
//!   code of a crate whose `[dependencies]` name `elaborate`, `<sc>` a parameter typed `Sidecars` or a
//!   `let` of an elaborate fn's `Sidecars`, outside test / debug-only items, files, statements and
//!   `cfg!` branches. A reader-less member is gated when its drain's release body is a value that holds
//!   nothing, when the drain's literal gives it one, or when every access of its store (the one
//!   Elaborator field the `Sidecars` literal takes it from ; `.<store>` anywhere in `elaborate/src`
//!   production code) is debug / test code. Any other member holds one `REL_ROWS` row: `KNOWN_DEBT D1`
//!   / `D2` naming the reader to come (a third id fails), `DEBUG-FILLED <store>` (the store's release
//!   accesses outside the drain derived none) or `NAMED <reader>` ; the drains such a member comes out
//!   of are pinned by body (`REL_DRAINS`) and the debts' stores by their release accesses per file
//!   (`REL_STORES`). A member with neither fails ; a row whose member is read or gated fails. Every
//!   drain's own record -- an Elaborator field it reads whose type is a struct of the drain's file
//!   (`dual`, `frames`, `name_uses`), and every Elaborator field a drain whose release value holds nothing reads
//!   -- has no release access outside the drain, and no `Sidecars` stays writable after its literal
//!   (`let mut`, a `&mut Sidecars` parameter): both derived, both fail. A record that holds nothing
//!   in release (a gated store ; a drain's record with no release access outside the drain) has its
//!   feeders derived too: every Elaborator field its writers (the fns touching it under the switch)
//!   read and, to closure, every field read by a switched-off builder of a struct a feeder holds. A
//!   feeder holding a struct of elaborate holds nothing in release when every literal of that struct
//!   is debug / test code and no release `derive(Default)` / `derive(Deserialize)` makes one ; any
//!   other feeder is a `REL_FEEDER_ROWS` row naming why it stays (shared state, a count that stays
//!   0), diffed both ways. The census line `HREL feeder` prints them.
//!   Spellings HREL reads (each planted, PLAN-s4 sec 7 / sec 9): a field access `<base>.<name>` in a
//!   parsed expression, and `. name` in a macro it cannot parse ; `self.<m>(..)` -- a feeder walk
//!   follows it into `Elaborator::<m>` ; a struct literal `T { .. }`, `a::T { .. }`, `Self { .. }`
//!   (the impl's self type), `X { .. }` for `type X = T ;` or `use .. T as X` (to closure), and
//!   `T` before a `{ .. }` group in a macro it cannot parse ; a release `derive(Default)` /
//!   `derive(Deserialize)` (on the struct, or inside a `cfg_attr`).
//!
//! NOT-PROMISED (what the token shapes do not see): a cut or a write inside a macro's tokens ; a
//! table reached through a local reference or a parameter ; a closure bound to a name and passed
//! later ; a cell field read through a method ; a separator held in a `const` or a variable. HREL: a
//! `Sidecars` field of interior-mutable type written after the literal (none today) ; a read
//! through a binding it does not derive (a `Sidecars` in a struct field, a destructuring `let`) is
//! no read (the failing side) ; a macro it cannot parse is read by its `. name` tokens, and a `T {`
//! in it is a literal of T ; a held struct's value made with no literal (a foreign constructor,
//! `unsafe`) is not seen ; a builder in inline test code is followed (the failing side). HREL
//! feeders do not see: a field's value handed to a fn as an argument (a parameter's flow) ; a
//! method called on anything but `self`, of another type than `Elaborator`, through a trait, or
//! inside a macro it cannot parse ; a field reached by destructuring the Elaborator
//! (`let Elaborator { x, .. } = self`) ; `Self { .. }` with no impl type around it (a trait's
//! default fn) ; an alias spelled other than `type` / `use .. as` (a macro that names a type). Filed
//! at S4.3's review, none of these shapes in the tree: a macro whose definition spells the field, the
//! struct or the mint by a metavariable while its call parses as expressions, and a macro of ours
//! named `debug_assert..` (NB-S2-1) ; an inherent impl on an alias of `Elaborator`, or a `Deref` to
//! it: its `self.<field>` is read as another type's (NB-S2-2) ; a helper called by a path
//! (`Self::h(self)`), and HMINT's `(Scopes::new_key)(..)` in parentheses (NB-S2-4) ; in a consumer
//! crate a read under a `cfg!` joined by `&&`, after an early return on `cfg!`, under
//! `cfg(feature)`, or through a closure parameter that hides `sc` counts as a release read, and a
//! `Sidecars` a closure takes by `&mut` is not seen (NB-S2-5). A drain's helper that something else
//! calls too is no part of the drain: its reads are not the drain's record.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::visit::Visit;

mod pinform;

const BASELINE: &str = "tests/escatom_home.baseline";

/// The workspace the census reads (`PIN_SRC`'s, the PIN1 gate's pass 2, else this one).
fn root() -> PathBuf {
    pinform::workspace_root()
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut es: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|e| e.expect("dir entry").path())
        .collect();
    es.sort();
    for p in es {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// (path relative to the crate's `src`, parsed file) of one crate.
fn crate_files(krate: &str) -> Vec<(String, syn::File)> {
    let src = root().join("crates").join(krate).join("src");
    let mut ps = Vec::new();
    rs_files(&src, &mut ps);
    ps.into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&src)
                .expect("under src")
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(&p).expect("read");
            let f = syn::parse_file(&text).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
            (rel, f)
        })
        .collect()
}

/// A visitor that knows the innermost fn it is in.
trait InFn {
    fn set_fn(&mut self, name: Option<String>) -> Option<String>;
}

macro_rules! fn_scoped {
    () => {
        fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
            let old = self.set_fn(Some(i.sig.ident.to_string()));
            syn::visit::visit_item_fn(self, i);
            self.set_fn(old);
        }
        fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
            let old = self.set_fn(Some(i.sig.ident.to_string()));
            syn::visit::visit_impl_item_fn(self, i);
            self.set_fn(old);
        }
        fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
            let old = self.set_fn(Some(i.sig.ident.to_string()));
            syn::visit::visit_trait_item_fn(self, i);
            self.set_fn(old);
        }
    };
}

fn last_field_is(e: &syn::Expr, names: &[&str]) -> Option<String> {
    let e = match e {
        syn::Expr::Reference(r) => &*r.expr,
        syn::Expr::Paren(p) => &*p.expr,
        e => e,
    };
    match e {
        syn::Expr::Field(f) => match &f.member {
            syn::Member::Named(i) if names.iter().any(|n| i == n) => Some(i.to_string()),
            _ => None,
        },
        _ => None,
    }
}

fn path_last(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

const TABLES: [&str; 2] = ["func_table", "task_table"];
const WRITE_VERBS: [&str; 10] = [
    "insert",
    "entry",
    "get_mut",
    "append",
    "extend",
    "retain",
    "clear",
    "or_insert",
    "or_insert_with",
    "or_default",
];

#[derive(Default)]
struct Hb8 {
    file: String,
    cur: Option<String>,
    writes: BTreeMap<String, usize>,
    moves: BTreeMap<String, usize>,
    births: BTreeMap<String, usize>,
    scoped_calls: BTreeMap<String, usize>,
}

impl InFn for Hb8 {
    fn set_fn(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.cur, name)
    }
}

impl Hb8 {
    fn key(&self) -> String {
        format!("{}\t{}", self.file, self.cur.clone().unwrap_or_default())
    }
}

impl<'ast> Visit<'ast> for Hb8 {
    fn_scoped!();
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let verb = m.method.to_string();
        if let Some(t) = last_field_is(&m.receiver, &TABLES) {
            if WRITE_VERBS.contains(&verb.as_str()) {
                *self
                    .writes
                    .entry(format!("{}\t{t}.{verb}", self.key()))
                    .or_default() += 1;
            } else if verb == "remove" {
                *self
                    .moves
                    .entry(format!("{}\t{t}.{verb}", self.key()))
                    .or_default() += 1;
            }
        }
        if verb == "rtn_birth_func" || verb == "rtn_birth_task" {
            let mode = m.args.iter().nth(2).and_then(path_last).unwrap_or_default();
            let origin = m.args.iter().nth(3).and_then(path_last).unwrap_or_default();
            *self
                .births
                .entry(format!("{}\t{verb}\t{mode}\t{origin}", self.key()))
                .or_default() += 1;
        }
        if verb == "rtn_key_scoped" {
            *self.scoped_calls.entry(self.key()).or_default() += 1;
        }
        syn::visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        let callee = path_last(&c.func).unwrap_or_default();
        if ["take", "swap", "replace"].contains(&callee.as_str()) {
            for a in &c.args {
                if let Some(t) = last_field_is(a, &TABLES) {
                    *self
                        .moves
                        .entry(format!("{}\t{t}.mem::{callee}", self.key()))
                        .or_default() += 1;
                }
            }
        }
        if callee == "rtn_key_scoped" {
            *self.scoped_calls.entry(self.key()).or_default() += 1;
        }
        syn::visit::visit_expr_call(self, c);
    }
}

fn hb8_census(files: &[(String, syn::File)]) -> Hb8 {
    let mut v = Hb8::default();
    for (rel, f) in files {
        v.file = rel.clone();
        v.visit_file(f);
    }
    v
}

// PLAN-pinform C5 PF-PINS: the pins this file held as consts are sections of escatom_home.tables (role `escatom_home.tables
// * * PIN`, REL_STORES PIN:LABEL=0), each read back by a reader fn named after its section through the role file.

/// The rows of a section of escatom_home.tables, each of `width` cells (PF-DATA v1's inverse: the header left out, cells
/// trimmed).
fn esc_rows(section: &str, width: usize) -> Vec<Vec<String>> {
    let rows = pinform::data_rows("escatom_home.tables", section, "escatom_home");
    for r in &rows {
        assert_eq!(
            r.len(),
            width,
            "escatom_home.tables#{section}: row {r:?} has {} cells, not {width}",
            r.len()
        );
    }
    rows
}

/// a row's count cell
fn esc_n(section: &str, r: &[String], i: usize) -> usize {
    r[i].parse()
        .unwrap_or_else(|e| panic!("escatom_home.tables#{section}: row {r:?} column {i}: {e}"))
}

/// a (key columns.., count) section as (the key columns rejoined by TAB, count) -- the census's key form
fn esc_keyed(section: &str) -> Vec<(String, usize)> {
    pinform::data_rows("escatom_home.tables", section, "escatom_home")
        .into_iter()
        .map(|r| {
            assert!(r.len() >= 2, "escatom_home.tables#{section}: row {r:?}");
            let n = esc_n(section, &r, r.len() - 1);
            (r[..r.len() - 1].join("\t"), n)
        })
        .collect()
}

/// The 13 births: (file, fn, door, mode, origin) and their count (escatom_home.tables#HB8_BIRTHS).
fn hb8_births() -> Vec<(String, usize)> {
    esc_keyed("HB8_BIRTHS")
}

/// The table moves (not writes), listed (escatom_home.tables#HB8_MOVES: (file, fn, move) and its count).
/// §5.2 Q-ESCATOM EA1 (probe P1'): B-c's shape on T — a Pkg birth whose key is a parameter, built by
/// its one caller with `lexscope::rtn_key_scoped` (inline_fn.rs:679 -> :682). (birth fn, caller fn).
const HB8C_KEY_PARAM: &[(&str, &str)] = &[(
    "pkg_scoped_frames.rs\tframe_scoped_pkg_routines",
    "inline_fn.rs\tinline_pkg_function",
)];
fn hb8_moves() -> Vec<(String, usize)> {
    esc_keyed("HB8_MOVES")
}

// =====================================================================================
// PIN1 (PLAN-pinform C4 PF-REST): every check of this file in the one form of tests/pinform/mod.rs. A pinned row of
// HB8_BIRTHS / HB8_MOVES / HMINT_DIRECT / HDP_DBG_OTHER / REL_STORES / REL_DRAINS / the baseline (HSR) is a TABLE line (its
// subject and the counter's typed evidence) ; HDP_CELL_FIELDS a DERIVED line (the field's declarations, crate-wide) ; a
// REL_ROWS / REL_FEEDER_ROWS row (a member owed or kept by ruling) a RULED line ; every other message a CODE line. Since
// PLAN-pinform C5 those pins are sections of escatom_home.tables and a line's rows name the section's row (`<section>:<key>` ;
// REL_STORES keyed `<store> · <file>`, its debt column a label).
// =====================================================================================

/// the cut methods HSR counts, as the evidence of an HSR row
const PF_CUTS: &[&str] = &[
    "split",
    "split_once",
    "rsplit",
    "rsplit_once",
    "splitn",
    "rsplitn",
    "find",
    "rfind",
    "strip_prefix",
    "strip_suffix",
    "trim_start_matches",
    "trim_end_matches",
    "split_terminator",
    "char_indices",
    "starts_with",
    "ends_with",
];

/// a key's (file, item) ; a key's typed evidence tokens (POS, token)
type PfSite = (String, Option<String>);
type PfItems = Vec<(String, String)>;

/// the census root of elaborate (`PIN_SRC`'s under the gate's pass 2)
fn esc_src() -> PathBuf {
    root().join("crates/elaborate/src")
}

/// a predicate's failure: one CODE line
fn esc_code(rule: &str, msg: &str) -> String {
    pinform::line(
        "escatom_home",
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

/// one pinned table's rows (`<file>\t<fn>\t..` -> count, or `<file>` alone) against its const: a TABLE line per moved key,
/// subject `src:<file>[::<fn>]`, evidence the typed tokens `ev` names for that key
fn esc_table(
    rule: &str,
    cnst: &str,
    got: &BTreeMap<String, usize>,
    want: &[(String, usize)],
    at: &dyn Fn(&[&str]) -> PfSite,
    ev: &dyn Fn(&[&str]) -> PfItems,
) -> Vec<String> {
    let want: BTreeMap<String, usize> = want.iter().cloned().collect();
    let mut keys: Vec<&String> = got.keys().chain(want.keys()).collect();
    keys.sort();
    keys.dedup();
    let src = esc_src();
    let mut out = Vec::new();
    for k in keys {
        let (n, w) = (got.get(k).copied(), want.get(k).copied());
        if n == w {
            continue;
        }
        let kind = match (w, n) {
            (None, _) => "NEW",
            (_, None) => "GONE",
            _ => "CHANGED",
        };
        let cols: Vec<&str> = k.split('\t').collect();
        let (file, item) = at(&cols);
        let items = ev(&cols);
        let items: Vec<(&str, &str)> = items
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let subject = match &item {
            Some(i) => format!("src:{file}::{i}"),
            None => format!("src:{file}"),
        };
        let s = |x: Option<usize>| x.map_or_else(|| "-".to_string(), |v| v.to_string());
        out.push(pinform::line(
            "escatom_home",
            rule,
            "TABLE",
            kind,
            &subject,
            &pinform::evidence(&src, &file, item.as_deref(), &items),
            &s(w),
            &s(n),
            &format!("escatom_home.tables#{cnst}:{}", k.replace('\t', " · ")),
        ));
    }
    out
}

/// `<file>\t<fn>\t..` -> (file, fn)
fn esc_at_fn(c: &[&str]) -> PfSite {
    (c[0].to_string(), c.get(1).map(|s| s.to_string()))
}

/// HSR: the baseline's rows (an owned pin, PIN_OLD's copy under the gate) against the census, a TABLE line per moved row ;
/// a message no row explains stays a CODE line
fn esc_hsr_lines(
    got: &BTreeMap<String, usize>,
    want: &BTreeMap<String, usize>,
    msgs: &[String],
) -> Vec<String> {
    let mut out = Vec::new();
    let mut keys: Vec<&String> = got.keys().chain(want.keys()).collect();
    keys.sort();
    keys.dedup();
    for k in keys {
        let n = got.get(k).copied().unwrap_or(0);
        let w = want.get(k).copied();
        let kind = match w {
            None if n > 0 => "NEW",
            Some(w) if n > w => "CHANGED",
            Some(w) if n < w && n == 0 => "GONE",
            Some(w) if n < w => "CHANGED",
            _ => continue,
        };
        let c: Vec<&str> = k.split('\t').collect();
        let (krate, file, f) = (
            c[0],
            c.get(1).copied().unwrap_or(""),
            c.get(2).copied().unwrap_or(""),
        );
        let items: Vec<(&str, &str)> = PF_CUTS.iter().map(|m| ("CALL", *m)).collect();
        // the evidence's parent side is elaborate's (PIN_PRE_SRC) ; another crate's row has none (`?`: F5 cannot admit it)
        let ev = if krate == "elaborate" {
            pinform::evidence(&esc_src(), file, Some(f), &items)
        } else {
            "?".to_string()
        };
        let ev: Vec<&str> = ev.split(';').filter(|x| !x.ends_with("=0->0")).collect();
        let ev = if ev.is_empty() {
            "NONE".to_string()
        } else {
            ev.join(";")
        };
        out.push(pinform::line(
            "escatom_home",
            "HSR",
            "TABLE",
            kind,
            &format!("src:{file}::{f}"),
            &ev,
            &w.map_or_else(|| "-".to_string(), |x| x.to_string()),
            &n.to_string(),
            &format!("escatom_home.baseline#-:{}", k.replace('\t', " · ")),
        ));
    }
    if out.is_empty() {
        out.extend(msgs.iter().map(|m| esc_code("HSR", m)));
    }
    out
}

/// HDP: HDP_CELL_FIELDS DERIVED (a field's declarations crate-wide) ; every other message CODE
fn esc_hdp_lines(msgs: &[String]) -> Vec<String> {
    let src = esc_src();
    let mut out = Vec::new();
    for m in msgs {
        let tick = |s: &str| s.split('`').nth(1).unwrap_or("").to_string();
        if m.starts_with("HDP_CELL_FIELDS misses") || m.starts_with("HDP_CELL_FIELDS stale") {
            let f = tick(m);
            let (kind, old, new) = if m.contains("misses") {
                ("NEW", "-".to_string(), f.clone())
            } else {
                ("GONE", f.clone(), "-".to_string())
            };
            out.push(pinform::line(
                "escatom_home",
                "HDP_CELL_FIELDS",
                "DERIVED",
                kind,
                "src:*",
                &pinform::evidence(&src, "*", None, &[("PARAM", &f)]),
                &old,
                &new,
                &format!("escatom_home.tables#HDP_CELL_FIELDS:{f}"),
            ));
        } else {
            out.push(esc_code("HDP", m));
        }
    }
    out
}

/// HREL: a REL_ROWS / REL_FEEDER_ROWS row (a member owed or kept by ruling) is a RULED line naming its struct and field ;
/// every other message CODE
fn esc_rel_lines(msgs: &[String]) -> Vec<String> {
    let src = esc_src();
    let mut out = Vec::new();
    for m in msgs {
        let ruled = [
            ("HREL NEW RECORD ", "REL_ROWS", "NEW"),
            ("HREL STALE row ", "REL_ROWS", "GONE"),
            ("HREL NEW FEEDER `", "REL_FEEDER_ROWS", "NEW"),
            ("HREL STALE feeder row ", "REL_FEEDER_ROWS", "GONE"),
        ]
        .into_iter()
        .find_map(|(p, c, k)| m.strip_prefix(p).map(|r| (r, c, k)));
        let Some((rest, cnst, kind)) = ruled else {
            out.push(esc_code("HREL", m));
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '`')
            .collect();
        // a member `Struct.field` is declared in its struct ; a feeder is an Elaborator field
        let (ty, field) = name
            .split_once('.')
            .unwrap_or(("Elaborator", name.as_str()));
        let file = pinform::item_file(&src, ty);
        let (subject, ev) = match &file {
            Some(f) => (
                format!("src:{f}::{ty}"),
                pinform::evidence(&src, f, Some(ty), &[("PARAM", field)]),
            ),
            None => (
                "src:*".to_string(),
                pinform::evidence(&src, "*", None, &[("PARAM", field)]),
            ),
        };
        let (old, new) = if kind == "NEW" {
            ("-", name.as_str())
        } else {
            (name.as_str(), "-")
        };
        out.push(pinform::line(
            "escatom_home",
            cnst,
            "RULED",
            kind,
            &subject,
            &ev,
            old,
            new,
            &format!("escatom_home.tables#{cnst}:{name}"),
        ));
    }
    out
}

/// the failing test's message: its header and exactly its PIN1 lines
fn esc_finish(name: &str, lines: &[String]) {
    assert!(
        lines.is_empty(),
        "{name}: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

#[test]
fn hb8_a_table_entry_is_born_only_in_the_door() {
    let files = crate_files("elaborate");
    let v = hb8_census(&files);
    let mut lines: Vec<String> = v
        .writes
        .iter()
        .map(|(k, n)| {
            esc_code(
                "HB8a",
                &format!("HB8a a write of a routine table outside the door: {k}\t{n}"),
            )
        })
        .collect();
    lines.extend(esc_table(
        "HB8_BIRTHS",
        "HB8_BIRTHS",
        &v.births,
        &hb8_births(),
        &esc_at_fn,
        &|c| vec![("CALL".to_string(), c.get(2).unwrap_or(&"").to_string())],
    ));
    lines.extend(esc_table(
        "HB8_MOVES",
        "HB8_MOVES",
        &v.moves,
        &hb8_moves(),
        &esc_at_fn,
        &|c| {
            let (t, verb) = c.get(2).and_then(|s| s.split_once('.')).unwrap_or(("", ""));
            vec![
                (
                    "CALL".to_string(),
                    verb.trim_start_matches("mem::").to_string(),
                ),
                ("FIELD".to_string(), t.to_string()),
            ]
        },
    ));
    // B-c: a Pkg birth's fn calls rtn_key_scoped — or, a row of HB8C_KEY_PARAM, takes its key as a
    // parameter from a named caller that does (the caller is checked).
    for (birth, caller) in HB8C_KEY_PARAM {
        if !v.scoped_calls.contains_key(*caller) {
            lines.push(esc_code(
                "HB8c",
                &format!(
                    "HB8c HB8C_KEY_PARAM's caller calls no rtn_key_scoped: {birth} <- {caller}"
                ),
            ));
        }
    }
    for k in v.births.keys() {
        if k.ends_with("\tPkg") {
            let f = k.split('\t').take(2).collect::<Vec<_>>().join("\t");
            if !v.scoped_calls.contains_key(&f) && !HB8C_KEY_PARAM.iter().any(|(b, _)| *b == f) {
                lines.push(esc_code(
                    "HB8c",
                    &format!("HB8c a Pkg birth's fn calls no rtn_key_scoped: {f}"),
                ));
            }
        }
    }
    esc_finish("HB8", &lines);
}

#[test]
fn hb8_negative_control() {
    let f: syn::File = syn::parse_str(
        "impl E { fn bad(&mut self) { self.func_table.insert(k, v); self.task_table.entry(k).or_insert(v); \
         std::mem::take(&mut self.func_table); self.rtn_birth_func(k, d, BirthMode::Insert, RtnOrigin::Pkg, None); } }",
    )
    .expect("fixture");
    let v = hb8_census(&[("x.rs".to_string(), f)]);
    assert_eq!(v.writes.len(), 2, "{:?}", v.writes);
    assert_eq!(v.moves.len(), 1, "{:?}", v.moves);
    assert_eq!(v.births.len(), 1, "{:?}", v.births);
    assert!(v.scoped_calls.is_empty());
}

// ── HDP ──

fn hdp_cell_fields() -> Vec<String> {
    esc_rows("HDP_CELL_FIELDS", 1)
        .into_iter()
        .map(|r| r[0].clone())
        .collect()
}

const HDP_CALLS: [&str; 30] = [
    "add_net",
    "push_expr",
    "push_stmt",
    "push_stmt_id",
    "new_block",
    "alloc_dyn_snapshot",
    "intern_const",
    "intern_str_literal",
    "str_const_from_bytes",
    "intern",
    "scope_enter",
    "scope_enter_chain",
    "scope_child",
    "scope_child_idx",
    "scope_swap_def",
    "scope_swap_pkg",
    "scope_swap_text",
    "scope_reenter_init",
    "with_scope",
    "with_gen_loop_scope",
    "with_gen_singleton_scope",
    "error",
    "error_at",
    "note_at",
    "warn",
    "warn_code",
    "warn_code_at",
    "emit",
    "scope_enter_seg",
    "swap_to",
];

/// The cell types a field can reach (interior mutability).
const CELL_ROOTS: [&str; 4] = ["Cell", "RefCell", "OnceCell", "UnsafeCell"];

/// Every identifier of a type.
#[derive(Default)]
struct Idents(std::collections::BTreeSet<String>);

impl<'ast> Visit<'ast> for Idents {
    fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
        self.0.insert(i.to_string());
    }
}

/// struct / enum name -> the identifiers of its fields' types (every file of the crate ; a name
/// declared twice is the union of both).
#[derive(Default)]
struct TypeDefs(BTreeMap<String, std::collections::BTreeSet<String>>);

impl<'ast> Visit<'ast> for TypeDefs {
    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        let mut v = Idents::default();
        for f in &i.fields {
            v.visit_type(&f.ty);
        }
        self.0.entry(i.ident.to_string()).or_default().extend(v.0);
        syn::visit::visit_item_struct(self, i);
    }
    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        let mut v = Idents::default();
        for var in &i.variants {
            for f in &var.fields {
                v.visit_type(&f.ty);
            }
        }
        self.0.entry(i.ident.to_string()).or_default().extend(v.0);
        syn::visit::visit_item_enum(self, i);
    }
}

/// HDP's field list FOLLOWS FIELD TYPES (gem_prem9 F3-B09 / F5-5): the fields of `struct Elaborator`
/// (lib.rs) whose type reaches a [`CELL_ROOTS`] type, directly or through a struct / enum of the crate.
fn derived_cell_fields(files: &[(String, syn::File)]) -> std::collections::BTreeSet<String> {
    let mut defs = TypeDefs::default();
    for (_, f) in files {
        defs.visit_file(f);
    }
    let mut reach: std::collections::BTreeSet<String> =
        CELL_ROOTS.iter().map(|s| s.to_string()).collect();
    loop {
        let more: Vec<String> = defs
            .0
            .iter()
            .filter(|(n, ids)| !reach.contains(*n) && ids.iter().any(|i| reach.contains(i)))
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        reach.extend(more);
    }
    let mut out = std::collections::BTreeSet::new();
    for (rel, f) in files {
        if rel != "lib.rs" {
            continue;
        }
        for it in &f.items {
            let syn::Item::Struct(st) = it else { continue };
            if st.ident != "Elaborator" {
                continue;
            }
            for fl in &st.fields {
                let mut v = Idents::default();
                v.visit_type(&fl.ty);
                if v.0.iter().any(|i| reach.contains(i)) {
                    if let Some(n) = &fl.ident {
                        out.insert(n.to_string());
                    }
                }
            }
        }
    }
    out
}

/// HDP's outward-walk rule (DELTA-EA9 F1-2): a `loop` / `while` of a record-answer fn that follows
/// a `.parent` link names `ScopeId(0)` (the empty scope, whose parent is itself) in the loop.
#[derive(Default)]
struct WalkStop {
    parent: bool,
    zero: bool,
}

impl<'ast> Visit<'ast> for WalkStop {
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if matches!(&f.member, syn::Member::Named(i) if i == "parent") {
            self.parent = true;
        }
        syn::visit::visit_expr_field(self, f);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        let zero = c.args.len() == 1
            && matches!(c.args.first(), Some(syn::Expr::Lit(l))
                if matches!(&l.lit, syn::Lit::Int(n) if n.base10_digits() == "0"));
        if zero && path_last(&c.func).as_deref() == Some("ScopeId") {
            self.zero = true;
        }
        syn::visit::visit_expr_call(self, c);
    }
}

/// The loops of one fn body that follow `.parent` without naming `ScopeId(0)`.
#[derive(Default)]
struct Loops(usize);

impl<'ast> Visit<'ast> for Loops {
    fn visit_expr_loop(&mut self, e: &'ast syn::ExprLoop) {
        let mut w = WalkStop::default();
        w.visit_expr_loop(e);
        self.0 += usize::from(w.parent && !w.zero);
        syn::visit::visit_expr_loop(self, e);
    }
    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        let mut w = WalkStop::default();
        w.visit_expr_while(e);
        self.0 += usize::from(w.parent && !w.zero);
        syn::visit::visit_expr_while(self, e);
    }
}

fn is_record_fn(name: &str) -> bool {
    name.starts_with("rec_")
        || name.ends_with("_rec")
        || name.starts_with("pre_")
        || ["pkg_ans", "name_ans", "of_key", "read_node", "read_rtn"].contains(&name)
}

/// The impurities of one closure or fn body.
#[derive(Default)]
struct Impure {
    in_escatom: bool,
    /// HDP_CELL_FIELDS (escatom_home.tables), read once per visitor
    cells: Vec<String>,
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for Impure {
    fn visit_expr_try(&mut self, e: &'ast syn::ExprTry) {
        self.found.push("?".into());
        syn::visit::visit_expr_try(self, e);
    }
    fn visit_expr_return(&mut self, e: &'ast syn::ExprReturn) {
        self.found.push("return".into());
        syn::visit::visit_expr_return(self, e);
    }
    fn visit_expr_index(&mut self, e: &'ast syn::ExprIndex) {
        self.found.push("index".into());
        syn::visit::visit_expr_index(self, e);
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if m.path.segments.last().is_some_and(|s| s.ident == "panic") {
            self.found.push("panic!".into());
        }
        let toks: Vec<String> = m
            .tokens
            .clone()
            .into_iter()
            .map(|t| t.to_string())
            .collect();
        if toks
            .windows(3)
            .any(|w| w[0] == "&" && w[1] == "mut" && w[2] == "self")
        {
            self.found.push("&mut self".into());
        }
    }
    fn visit_expr_reference(&mut self, r: &'ast syn::ExprReference) {
        if r.mutability.is_some()
            && matches!(&*r.expr, syn::Expr::Path(p) if p.path.is_ident("self"))
        {
            self.found.push("&mut self".into());
        }
        syn::visit::visit_expr_reference(self, r);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let n = m.method.to_string();
        if n == "unwrap" || n == "expect" {
            self.found.push(n.clone());
        }
        if HDP_CALLS.contains(&n.as_str()) {
            self.found.push(format!("call {n}"));
        }
        syn::visit::visit_expr_method_call(self, m);
    }
    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if let Some(n) = path_last(&c.func) {
            if HDP_CALLS.contains(&n.as_str()) {
                self.found.push(format!("call {n}"));
            }
        }
        syn::visit::visit_expr_call(self, c);
    }
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if let syn::Member::Named(i) = &f.member {
            let n = i.to_string();
            if n == "sink" {
                self.found.push(".sink".into());
            }
            if self.cells.contains(&n) && !(n == "dual" && self.in_escatom) {
                self.found.push(format!("cell field {n}"));
            }
        }
        syn::visit::visit_expr_field(self, f);
    }
}

fn impure(e: &dyn Fn(&mut Impure), in_escatom: bool) -> Vec<String> {
    let mut v = Impure {
        in_escatom,
        cells: hdp_cell_fields(),
        found: Vec::new(),
    };
    e(&mut v);
    v.found
}

#[derive(Default)]
struct Hdp {
    file: String,
    cur: Option<String>,
    rows: Vec<String>,
    hooks: usize,
    rec_fns: usize,
}

impl InFn for Hdp {
    fn set_fn(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.cur, name)
    }
}

impl Hdp {
    fn judge_fn(&mut self, name: &str, receiver_mut: bool, body: &syn::Block) {
        if self.file.starts_with("lexscope/") && is_record_fn(name) {
            self.rec_fns += 1;
            let mut found = impure(&|v: &mut Impure| v.visit_block(body), false);
            let mut lp = Loops::default();
            lp.visit_block(body);
            if lp.0 > 0 {
                found.push(format!("{} parent walk(s) without ScopeId(0)", lp.0));
            }
            // the ReadSet helpers mutate the ReadSet they are lent (their receiver), nothing else
            if receiver_mut && !["read_node", "read_rtn"].contains(&name) {
                found.push("&mut self receiver".into());
            }
            for x in found {
                self.rows.push(format!("{}\t{name}\t{x}", self.file));
            }
        }
    }
}

impl<'ast> Visit<'ast> for Hdp {
    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        let n = i.sig.ident.to_string();
        let m = i
            .sig
            .receiver()
            .is_some_and(|r| r.mutability.is_some() && r.reference.is_some());
        self.judge_fn(&n, m, &i.block);
        let old = self.set_fn(Some(n));
        syn::visit::visit_item_fn(self, i);
        self.set_fn(old);
    }
    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        let n = i.sig.ident.to_string();
        let m = i
            .sig
            .receiver()
            .is_some_and(|r| r.mutability.is_some() && r.reference.is_some());
        self.judge_fn(&n, m, &i.block);
        let old = self.set_fn(Some(n));
        syn::visit::visit_impl_item_fn(self, i);
        self.set_fn(old);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        if m.method == "dual_seen" {
            self.hooks += 1;
            for a in m.args.iter().skip(1) {
                let esc = self.file == "escatom.rs";
                for x in impure(&|v: &mut Impure| v.visit_expr(a), esc) {
                    self.rows.push(format!(
                        "{}\t{}\tdual_seen closure\t{x}",
                        self.file,
                        self.cur.clone().unwrap_or_default()
                    ));
                }
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

fn hdp_census(files: &[(String, syn::File)]) -> Hdp {
    let mut v = Hdp::default();
    for (rel, f) in files {
        v.file = rel.clone();
        v.visit_file(f);
    }
    v
}

/// `debug_assertions` per file of `elaborate/src`, on T (ee4bf330) — the other users the clause
/// "only in escatom.rs" does not hold for.
fn hdp_dbg_other() -> Vec<(String, usize)> {
    esc_keyed("HDP_DBG_OTHER")
}

fn count_ident(ts: proc_macro2::TokenStream, name: &str) -> usize {
    ts.into_iter()
        .map(|t| match t {
            proc_macro2::TokenTree::Ident(i) => usize::from(i == name),
            proc_macro2::TokenTree::Group(g) => count_ident(g.stream(), name),
            proc_macro2::TokenTree::Literal(l) => l.to_string().matches(name).count(),
            _ => 0,
        })
        .sum()
}

#[test]
fn hdp_the_dual_is_pure() {
    let files = crate_files("elaborate");
    let v = hdp_census(&files);
    let mut msgs: Vec<String> = v.rows.iter().map(|r| format!("HDP impure: {r}")).collect();
    // the field list follows the Elaborator's field types
    let derived = derived_cell_fields(&files);
    let listed: std::collections::BTreeSet<String> = hdp_cell_fields().into_iter().collect();
    for f in derived.difference(&listed) {
        msgs.push(format!(
            "HDP_CELL_FIELDS misses `{f}`: its type reaches a cell"
        ));
    }
    for f in listed.difference(&derived) {
        msgs.push(format!(
            "HDP_CELL_FIELDS stale `{f}`: its type reaches no cell"
        ));
    }
    if v.hooks == 0 || v.rec_fns == 0 {
        msgs.push(format!(
            "HDP saw hooks={} record fns={} (no observation)",
            v.hooks, v.rec_fns
        ));
    }
    // debug_assertions
    let src = root().join("crates/elaborate/src");
    let mut ps = Vec::new();
    rs_files(&src, &mut ps);
    let mut got: BTreeMap<String, usize> = BTreeMap::new();
    for p in ps {
        let rel = p.strip_prefix(&src).unwrap().to_string_lossy().into_owned();
        let ts: proc_macro2::TokenStream = std::fs::read_to_string(&p).unwrap().parse().unwrap();
        let n = count_ident(ts, "debug_assertions");
        if n > 0 {
            got.insert(rel, n);
        }
    }
    if got.get("escatom.rs") != Some(&2) {
        msgs.push(format!(
            "HDP `debug_assertions` in escatom.rs: {:?}, not 2",
            got.get("escatom.rs")
        ));
    }
    for (k, n) in &got {
        if k.starts_with("lexscope/") {
            msgs.push(format!("HDP `debug_assertions` in lexscope: {k} {n}"));
        }
    }
    got.retain(|k, _| k != "escatom.rs" && !k.starts_with("lexscope/"));
    let mut lines = esc_hdp_lines(&msgs);
    lines.extend(esc_table(
        "HDP_DBG_OTHER",
        "HDP_DBG_OTHER",
        &got,
        &hdp_dbg_other(),
        &|c| (c[0].to_string(), None),
        &|_| vec![("WORD".to_string(), "debug_assertions".to_string())],
    ));
    println!("HDP hooks={} record_fns={}", v.hooks, v.rec_fns);
    esc_finish("HDP", &lines);
}

#[test]
fn hdp_negative_control() {
    // the fixture's cell field is the table's first row: a commit that renames a field moves its row, not this control
    let cell = format!("cell field {}", hdp_cell_fields()[0]);
    let f: syn::File = syn::parse_str(
        &"impl E { fn rec_x(&self, r: &mut ReadSet) -> Option<bool> { let a = self.v[0]; let b = self.m.get(1)?; \
         self.decl_phase.get(); self.lex.intern(t); Some(a.unwrap()) } \
         fn f(&self) { self.dual_seen(Q, || self.sink.x, |r| { return None; }); } \
         fn rec_ok(&self) -> bool { self.n.get(0).is_some() } \
         fn rec_up(&self, mut n: ScopeId) -> bool { loop { n = self.p(n).parent; } } \
         fn rec_up_ok(&self, mut n: ScopeId) -> bool { while n != ScopeId(0) { n = self.p(n).parent; } true } }"
            .replace("decl_phase", &hdp_cell_fields()[0]),
    )
    .expect("fixture");
    let mut v = Hdp {
        file: "lexscope/x.rs".into(),
        ..Default::default()
    };
    v.visit_file(&f);
    let joined = v.rows.join("\n");
    for want in [
        "index",
        "?",
        cell.as_str(),
        "call intern",
        "unwrap",
        ".sink",
        "return",
        "rec_up\t1 parent walk(s) without ScopeId(0)",
    ] {
        assert!(
            v.rows.iter().any(|r| r.ends_with(want)),
            "missing {want}: {joined}"
        );
    }
    assert!(!joined.contains("rec_ok"), "{joined}");
    assert!(!joined.contains("rec_up_ok"), "{joined}");
    assert_eq!((v.hooks, v.rec_fns), (1, 4));
    // the field derivation: a field whose type reaches a cell directly or through a struct of the crate
    let lib: syn::File = syn::parse_str(
        "struct Elaborator { a: Vec<u32>, b: std::cell::RefCell<u32>, c: Log, d: Option<Wrap> } \
         struct Log { r: RefCell<Vec<u8>> } struct Wrap(Log);",
    )
    .expect("fixture");
    let got = derived_cell_fields(&[("lib.rs".to_string(), lib)]);
    assert_eq!(got.into_iter().collect::<Vec<_>>(), ["b", "c", "d"]);
}

// ── HSR ──

const CUT_VERBS: [&str; 10] = [
    "split",
    "rsplit",
    "split_once",
    "rsplit_once",
    "splitn",
    "rsplitn",
    "find",
    "rfind",
    "strip_prefix",
    "strip_suffix",
];
const SEPS: [&str; 6] = [".", "[", "]", "$", "::", "@"];

fn sep_lit(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::Lit(l) => match &l.lit {
            syn::Lit::Char(c) => SEPS.contains(&c.value().to_string().as_str()),
            syn::Lit::Str(s) => SEPS.contains(&s.value().as_str()),
            _ => false,
        },
        _ => false,
    }
}

#[derive(Default)]
struct Hsr {
    krate: String,
    file: String,
    cur: Option<String>,
    rows: BTreeMap<String, usize>,
}

impl InFn for Hsr {
    fn set_fn(&mut self, name: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.cur, name)
    }
}

impl<'ast> Visit<'ast> for Hsr {
    fn_scoped!();
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        let n = m.method.to_string();
        if CUT_VERBS.contains(&n.as_str()) {
            let arg = if n.ends_with("splitn") {
                m.args.iter().nth(1)
            } else {
                m.args.first()
            };
            if arg.is_some_and(sep_lit) {
                *self
                    .rows
                    .entry(format!(
                        "{}\t{}\t{}",
                        self.krate,
                        self.file,
                        self.cur.clone().unwrap_or_default()
                    ))
                    .or_default() += 1;
            }
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

fn hsr_census(sets: &[(&str, Vec<(String, syn::File)>)]) -> BTreeMap<String, usize> {
    let mut v = Hsr::default();
    for (k, files) in sets {
        for (rel, f) in files {
            v.krate = k.to_string();
            v.file = rel.clone();
            v.visit_file(f);
        }
    }
    v.rows
}

#[test]
fn hsr_text_cuts_only_fall() {
    let got = hsr_census(&[
        ("elaborate", crate_files("elaborate")),
        ("hdl-parser", crate_files("hdl-parser")),
    ]);
    // the baseline through the role file (`pinform::routed`: an owned pin, the parent's copy under the gate)
    let text = pinform::routed(BASELINE.trim_start_matches("tests/"), "-", "escatom_home");
    let mut want: BTreeMap<String, usize> = BTreeMap::new();
    for l in text.lines() {
        let l = l.split(" #").next().unwrap_or(l).trim_end();
        if l.is_empty() || l.starts_with('#') || l.starts_with("crate\t") {
            continue;
        }
        let cols: Vec<&str> = l.split('\t').collect();
        assert_eq!(cols.len(), 4, "baseline row: {l}");
        want.insert(cols[..3].join("\t"), cols[3].parse().expect("count"));
    }
    let mut msgs = Vec::new();
    for (k, n) in &got {
        match want.get(k) {
            None => msgs.push(format!(
                "HSR a new text cut on a name: {k}\t{n} (name it in the baseline with its unit)"
            )),
            Some(w) if n > w => msgs.push(format!("HSR text cuts rose: {k}\t{w} -> {n}")),
            _ => {}
        }
    }
    // the ratchet is exact: a count that fell (or a row whose fn cuts no more) is lowered in the
    // baseline in the same commit, so no slack lets a cut come back (gem_prem9 F3-B05)
    for (k, w) in &want {
        let n = got.get(k).copied().unwrap_or(0);
        if n < *w {
            msgs.push(format!(
                "HSR a count fell: {k}\t{w} -> {n} (lower the baseline row)"
            ));
        }
    }
    println!(
        "HSR rows={} cuts={}",
        got.len(),
        got.values().sum::<usize>()
    );
    esc_finish("HSR", &esc_hsr_lines(&got, &want, &msgs));
}

#[test]
fn hsr_negative_control() {
    let f: syn::File = syn::parse_str(
        "fn a(s: &str) { s.split('.'); s.rsplit_once(\"::\"); s.splitn(2, '$'); s.find('x'); s.split(','); \
         s.strip_prefix(\"$\"); }",
    )
    .expect("fixture");
    let got = hsr_census(&[("c", vec![("f.rs".to_string(), f)])]);
    assert_eq!(got.get("c\tf.rs\ta"), Some(&4), "{got:?}");
}

// =====================================================================================
// HREL: a record with no release reader is gated or names what it is owed (Q-NAMERES S4.3,
// structure review W2 / T3). Plan pass 4 (E2): the members, their readers and their writers
// are derived from the source on every run ; the tables below hold what a member is owed.
// =====================================================================================

/// One row per derived member that is neither read in release nor gated: (member, class, note).
/// `KNOWN_DEBT D1` / `KNOWN_DEBT D2`: written in every profile, no release reader yet, the note
/// names the reader to come (T3: a third id fails). `DEBUG-FILLED <store>`: the drain hands out
/// what `<store>` holds, and every release access of `<store>` outside the drain is debug / test
/// code (derived on every run). `NAMED <reader>`: a release reader the syntax does not see.
fn rel_rows() -> Vec<(String, String, String)> {
    esc_rows("REL_ROWS", 3)
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone(), r[2].clone()))
        .collect()
}

/// The drains a row's member comes out of: (fn, file, FNV-1a 64 of the token text of its bodies
/// in that file). A changed drain re-opens its rows' claims: re-read them, then re-pin.
fn rel_drains() -> Vec<(String, String, String)> {
    esc_rows("REL_DRAINS", 3)
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone(), r[2].clone()))
        .collect()
}

/// The release accesses (`.<store>` outside debug / test code and the `Sidecars` literal) of the
/// stores behind the KNOWN_DEBT rows, per file: (debt, store, file, count). D1's stores are
/// lexscope's own (private to it ; every lexscope body is ht_surf's BODY row), D2's the
/// Elaborator's `wext` (the store a `Sidecars` field is taken from is derived ; this pins it).
fn rel_stores() -> Vec<(String, String, String, usize)> {
    esc_rows("REL_STORES", 4)
        .into_iter()
        .map(|r| {
            let n = esc_n("REL_STORES", &r, 3);
            (r[0].clone(), r[1].clone(), r[2].clone(), n)
        })
        .collect()
}

/// The feeders (`hrel_feeders`) nothing derived shows to hold nothing in release -- shared state the
/// record's code reads for its own purpose, or a count that stays 0: (Elaborator field, why it stays
/// in every profile). A row on a feeder the derivation already clears, or on no feeder, is stale.
fn rel_feeder_rows() -> Vec<(String, String)> {
    esc_rows("REL_FEEDER_ROWS", 2)
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone()))
        .collect()
}

#[derive(Clone, Debug)]
struct HrelSite {
    file: String,
    func: String,
    gated: bool,
    in_lit: bool,
    /// the impl's self type when the access is `self.<name>` ; None for any other base (unknown)
    owner: Option<String>,
}

#[derive(Clone, Debug)]
struct HrelMember {
    via: String,
    gated: bool,
    drain: Option<String>,
    why: String,
}

/// A field read by the code that fills a gated store: the store, where it is read, the structs of
/// elaborate its type holds, and where those are built in every profile.
#[derive(Clone, Debug)]
struct HrelFeeder {
    store: String,
    by: String,
    held: Vec<String>,
    rel: Vec<String>,
}

#[derive(Default)]
struct HrelOut {
    /// every `Sidecars` field -> its release readers ("crate/file fn")
    read: BTreeMap<String, Vec<String>>,
    /// the members of the reader-less fields
    member: BTreeMap<String, HrelMember>,
    /// `elaborate/src` production code: `.<name>` accesses by name
    sites: BTreeMap<String, Vec<HrelSite>>,
    /// the drains of the members that are not gated: fn -> (file, body hash)
    drains: BTreeMap<String, (String, String)>,
    /// every drain's record stores (an Elaborator field the drain reads whose type is a struct of
    /// the drain's own file): store -> (drain, type, its release accesses outside the drain)
    rec_stores: BTreeMap<String, (String, String, Vec<String>)>,
    /// the feeders of every record that holds nothing in release (a gated store, a drain's record
    /// with no release access outside the drain), to closure: Elaborator field -> its record
    feeders: BTreeMap<String, HrelFeeder>,
    msgs: Vec<String>,
}

/// Whether a `cfg` predicate holds in a release, non-test build (`test` and `debug_assertions`
/// are off ; any other name or `key = "value"` holds).
fn hrel_pred(toks: &[proc_macro2::TokenTree], i: &mut usize) -> bool {
    use proc_macro2::{Delimiter, TokenTree};
    let Some(TokenTree::Ident(id)) = toks.get(*i) else {
        *i += 1;
        return true;
    };
    *i += 1;
    let name = id.to_string();
    match toks.get(*i) {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
            *i += 1;
            let inner: Vec<TokenTree> = g.stream().into_iter().collect();
            let mut vals = Vec::new();
            let mut j = 0;
            while j < inner.len() {
                vals.push(hrel_pred(&inner, &mut j));
                while j < inner.len()
                    && !matches!(&inner[j], TokenTree::Punct(p) if p.as_char() == ',')
                {
                    j += 1;
                }
                j += 1;
            }
            match name.as_str() {
                "not" => !vals.first().copied().unwrap_or(true),
                "all" => vals.iter().all(|v| *v),
                "any" => vals.iter().any(|v| *v),
                _ => true,
            }
        }
        Some(TokenTree::Punct(p)) if p.as_char() == '=' => {
            *i += 2;
            true
        }
        _ => name != "test" && name != "debug_assertions",
    }
}

fn hrel_cfg_holds(ts: proc_macro2::TokenStream) -> bool {
    let toks: Vec<proc_macro2::TokenTree> = ts.into_iter().collect();
    let mut i = 0;
    hrel_pred(&toks, &mut i)
}

/// Whether the attributes keep their item / statement / expression in a release, non-test build.
fn hrel_release(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().all(|a| match &a.meta {
        syn::Meta::List(l) if a.path().is_ident("cfg") => hrel_cfg_holds(l.tokens.clone()),
        _ => true,
    })
}

/// `cfg!(..)` (or its negation) as an `if` condition: its value in a release build.
fn hrel_cfg_cond(e: &syn::Expr) -> Option<bool> {
    match e {
        syn::Expr::Macro(m) if m.mac.path.is_ident("cfg") => {
            Some(hrel_cfg_holds(m.mac.tokens.clone()))
        }
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Not(_)) => {
            hrel_cfg_cond(&u.expr).map(|v| !v)
        }
        syn::Expr::Paren(p) => hrel_cfg_cond(&p.expr),
        _ => None,
    }
}

fn hrel_expr_attrs(e: &syn::Expr) -> &[syn::Attribute] {
    use syn::Expr as E;
    match e {
        E::Array(x) => &x.attrs,
        E::Assign(x) => &x.attrs,
        E::Async(x) => &x.attrs,
        E::Await(x) => &x.attrs,
        E::Binary(x) => &x.attrs,
        E::Block(x) => &x.attrs,
        E::Break(x) => &x.attrs,
        E::Call(x) => &x.attrs,
        E::Cast(x) => &x.attrs,
        E::Closure(x) => &x.attrs,
        E::Const(x) => &x.attrs,
        E::Continue(x) => &x.attrs,
        E::Field(x) => &x.attrs,
        E::ForLoop(x) => &x.attrs,
        E::Group(x) => &x.attrs,
        E::If(x) => &x.attrs,
        E::Index(x) => &x.attrs,
        E::Let(x) => &x.attrs,
        E::Lit(x) => &x.attrs,
        E::Loop(x) => &x.attrs,
        E::Macro(x) => &x.attrs,
        E::Match(x) => &x.attrs,
        E::MethodCall(x) => &x.attrs,
        E::Paren(x) => &x.attrs,
        E::Path(x) => &x.attrs,
        E::Range(x) => &x.attrs,
        E::Reference(x) => &x.attrs,
        E::Repeat(x) => &x.attrs,
        E::Return(x) => &x.attrs,
        E::Struct(x) => &x.attrs,
        E::Try(x) => &x.attrs,
        E::TryBlock(x) => &x.attrs,
        E::Tuple(x) => &x.attrs,
        E::Unary(x) => &x.attrs,
        E::Unsafe(x) => &x.attrs,
        E::While(x) => &x.attrs,
        E::Yield(x) => &x.attrs,
        _ => &[],
    }
}

fn hrel_item_attrs(i: &syn::Item) -> &[syn::Attribute] {
    use syn::Item as I;
    match i {
        I::Const(x) => &x.attrs,
        I::Enum(x) => &x.attrs,
        I::ExternCrate(x) => &x.attrs,
        I::Fn(x) => &x.attrs,
        I::ForeignMod(x) => &x.attrs,
        I::Impl(x) => &x.attrs,
        I::Macro(x) => &x.attrs,
        I::Mod(x) => &x.attrs,
        I::Static(x) => &x.attrs,
        I::Struct(x) => &x.attrs,
        I::Trait(x) => &x.attrs,
        I::TraitAlias(x) => &x.attrs,
        I::Type(x) => &x.attrs,
        I::Union(x) => &x.attrs,
        I::Use(x) => &x.attrs,
        _ => &[],
    }
}

fn hrel_stmt_release(s: &syn::Stmt) -> bool {
    match s {
        syn::Stmt::Local(l) => hrel_release(&l.attrs),
        syn::Stmt::Item(i) => hrel_release(hrel_item_attrs(i)),
        syn::Stmt::Expr(e, _) => hrel_release(hrel_expr_attrs(e)),
        syn::Stmt::Macro(m) => hrel_release(&m.attrs),
    }
}

/// The value a block ends with in a release build (its statements off in release dropped).
fn hrel_release_tail(b: &syn::Block) -> Option<&syn::Expr> {
    match b.stmts.iter().filter(|s| hrel_stmt_release(s)).last() {
        Some(syn::Stmt::Expr(e, None)) => Some(e),
        _ => None,
    }
}

fn hrel_strip(e: &syn::Expr) -> &syn::Expr {
    match e {
        syn::Expr::Reference(r) => hrel_strip(&r.expr),
        syn::Expr::Paren(p) => hrel_strip(&p.expr),
        syn::Expr::Group(g) => hrel_strip(&g.expr),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => hrel_strip(&u.expr),
        e => e,
    }
}

fn hrel_ident(e: &syn::Expr) -> Option<String> {
    match hrel_strip(e) {
        syn::Expr::Path(p) if p.qself.is_none() && p.path.segments.len() == 1 => {
            Some(p.path.segments[0].ident.to_string())
        }
        _ => None,
    }
}

/// A value that holds nothing: `T::default()` / `T::new()` with no argument, 0, `false`, `None`,
/// `vec![]`, and a struct / tuple / block of those.
fn hrel_default(e: &syn::Expr) -> bool {
    use syn::Expr as E;
    match e {
        E::Call(c) if c.args.is_empty() => matches!(&*c.func, E::Path(p)
            if p.path.segments.last().is_some_and(|s| s.ident == "default" || s.ident == "new")),
        E::Lit(l) => match &l.lit {
            syn::Lit::Int(i) => i.base10_digits() == "0",
            syn::Lit::Bool(b) => !b.value,
            _ => false,
        },
        E::Path(p) => p.path.is_ident("None"),
        E::Struct(s) => {
            s.fields.iter().all(|f| hrel_default(&f.expr))
                && s.rest.as_deref().is_none_or(hrel_default)
        }
        E::Tuple(t) => t.elems.iter().all(hrel_default),
        E::Paren(p) => hrel_default(&p.expr),
        E::Block(b) => {
            matches!(hrel_release_tail(&b.block), Some(x) if hrel_default(x))
                && b.block.stmts.len() == 1
        }
        E::Macro(m) => m.mac.path.is_ident("vec") && m.mac.tokens.is_empty(),
        _ => false,
    }
}

struct IdentIs<'a>(&'a str, bool);

impl<'ast> Visit<'ast> for IdentIs<'_> {
    fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
        if i == self.0 {
            self.1 = true;
        }
    }
}

fn hrel_names(t: &syn::Type, name: &str) -> bool {
    let mut v = IdentIs(name, false);
    v.visit_type(t);
    v.1
}

/// The struct a plain path type names (`&T`, `T`, `a::T`), None for a generic one.
fn hrel_type_name(t: &syn::Type) -> Option<String> {
    match t {
        syn::Type::Reference(r) => hrel_type_name(&r.elem),
        syn::Type::Path(p) => p
            .path
            .segments
            .last()
            .filter(|s| s.arguments.is_none())
            .map(|s| s.ident.to_string()),
        _ => None,
    }
}

/// The walk HREL makes over a crate: field accesses (with the switch they sit under), the
/// `Sidecars` literal, the bindings of a `Sidecars` in a fn and the reads through them, struct
/// definitions and the impl fns by `Self::name`.
#[derive(Default)]
struct HrelWalk {
    file: String,
    off: usize,
    fns: Vec<String>,
    in_lit: usize,
    impl_self: Vec<String>,
    locals: Vec<BTreeMap<String, syn::Expr>>,
    binds: Vec<std::collections::BTreeSet<String>>,
    /// elaborate fns whose return type holds a `Sidecars`: name -> tuple position (None: whole)
    sc_fns: BTreeMap<String, Option<usize>>,
    sites: BTreeMap<String, Vec<HrelSite>>,
    reads: BTreeMap<String, Vec<String>>,
    structs: BTreeMap<String, Vec<(String, syn::Type)>>,
    struct_file: BTreeMap<String, String>,
    dup_structs: std::collections::BTreeSet<String>,
    fns_of: BTreeMap<String, Vec<(String, bool, syn::ImplItemFn)>>,
    lits: Vec<(String, syn::ExprStruct, BTreeMap<String, syn::Expr>)>,
    /// where a `Sidecars` stays writable after its literal (`let mut` of the literal, a `&mut
    /// Sidecars` or `mut` Sidecars parameter): a field written there is a record HREL cannot derive
    sc_mut: Vec<String>,
    /// struct literals (`T { .. }`, in a macro `T` before a `{ .. }` group) by struct name
    built: BTreeMap<String, Vec<HrelSite>>,
    /// a struct's release `derive(Default)` / `derive(Deserialize)`: a value of it with no literal
    derives: BTreeMap<String, Vec<String>>,
    /// `self.<m>(..)` calls per (file, fn): a feeder walk follows them into `Elaborator::<m>`
    mcalls: BTreeMap<(String, String), std::collections::BTreeSet<String>>,
    /// `new_key` / `new_key_of_rtn` calls (HMINT)
    calls: Vec<HmintCall>,
}

impl HrelWalk {
    fn cur(&self) -> String {
        self.fns.last().cloned().unwrap_or_else(|| "-".to_string())
    }

    fn field(&mut self, base: Option<String>, name: String) {
        let owner = match base.as_deref() {
            Some("self") => self.impl_self.last().cloned(),
            _ => None,
        };
        let site = HrelSite {
            file: self.file.clone(),
            func: self.cur(),
            gated: self.off > 0,
            in_lit: self.in_lit > 0,
            owner,
        };
        if self.off == 0 && base.is_some_and(|b| self.binds.last().is_some_and(|s| s.contains(&b)))
        {
            let at = format!("{} {}", self.file, self.cur());
            self.reads.entry(name.clone()).or_default().push(at);
        }
        self.sites.entry(name).or_default().push(site);
    }

    fn built_at(&mut self, name: String) {
        // `Self { .. }` is a literal of the impl's self type
        let name = match (name.as_str(), self.impl_self.last()) {
            ("Self", Some(me)) => me.clone(),
            _ => name,
        };
        let site = HrelSite {
            file: self.file.clone(),
            func: self.cur(),
            gated: self.off > 0,
            in_lit: self.in_lit > 0,
            owner: None,
        };
        self.built.entry(name).or_default().push(site);
    }

    fn enter_fn(&mut self, sig: &syn::Signature) {
        self.fns.push(sig.ident.to_string());
        self.locals.push(BTreeMap::new());
        let mut b = std::collections::BTreeSet::new();
        for a in &sig.inputs {
            if let syn::FnArg::Typed(pt) = a {
                if let (true, syn::Pat::Ident(pi)) = (hrel_names(&pt.ty, "Sidecars"), &*pt.pat) {
                    b.insert(pi.ident.to_string());
                    let by_mut =
                        matches!(&*pt.ty, syn::Type::Reference(r) if r.mutability.is_some());
                    if self.off == 0 && (by_mut || pi.mutability.is_some()) {
                        self.sc_mut.push(format!(
                            "{} {} parameter `{}`",
                            self.file, sig.ident, pi.ident
                        ));
                    }
                }
            }
        }
        self.binds.push(b);
    }

    fn leave_fn(&mut self) {
        self.fns.pop();
        self.locals.pop();
        self.binds.pop();
    }

    /// A macro's tokens HREL could not parse as expressions: `. name` is an access, `x . name`
    /// a read when `x` is a `Sidecars` binding.
    fn macro_tokens(&mut self, ts: proc_macro2::TokenStream) {
        use proc_macro2::TokenTree;
        let toks: Vec<TokenTree> = ts.into_iter().collect();
        for (i, t) in toks.iter().enumerate() {
            match t {
                TokenTree::Ident(n) if matches!(toks.get(i + 1), Some(TokenTree::Group(g)) if g.delimiter() == proc_macro2::Delimiter::Brace) =>
                {
                    self.built_at(n.to_string());
                }
                TokenTree::Group(g) => self.macro_tokens(g.stream()),
                TokenTree::Ident(n) if n == "new_key" || n == "new_key_of_rtn" => {
                    self.calls.push(HmintCall {
                        file: self.file.clone(),
                        func: self.cur(),
                        method: n.to_string(),
                        gated: self.off > 0,
                        ctor: None,
                    });
                }
                TokenTree::Punct(p) if p.as_char() == '.' => {
                    if let Some(TokenTree::Ident(f)) = toks.get(i + 1) {
                        let base = match i.checked_sub(1).and_then(|j| toks.get(j)) {
                            Some(TokenTree::Ident(b)) => Some(b.to_string()),
                            _ => None,
                        };
                        self.field(base, f.to_string());
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for HrelWalk {
    fn visit_item(&mut self, i: &'ast syn::Item) {
        let on = hrel_release(hrel_item_attrs(i));
        self.off += usize::from(!on);
        syn::visit::visit_item(self, i);
        self.off -= usize::from(!on);
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        if let syn::ReturnType::Type(_, t) = &i.sig.output {
            if hrel_names(t, "Sidecars") {
                let pos = match &**t {
                    syn::Type::Tuple(tt) => tt.elems.iter().position(|e| hrel_names(e, "Sidecars")),
                    _ => None,
                };
                self.sc_fns.insert(i.sig.ident.to_string(), pos);
            }
        }
        self.enter_fn(&i.sig);
        syn::visit::visit_item_fn(self, i);
        self.leave_fn();
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        self.impl_self
            .push(hrel_type_name(&i.self_ty).unwrap_or_else(|| {
                match &*i.self_ty {
                    syn::Type::Path(p) => p
                        .path
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default(),
                    _ => String::new(),
                }
            }));
        syn::visit::visit_item_impl(self, i);
        self.impl_self.pop();
    }

    fn visit_impl_item(&mut self, i: &'ast syn::ImplItem) {
        let attrs: &[syn::Attribute] = match i {
            syn::ImplItem::Const(x) => &x.attrs,
            syn::ImplItem::Fn(x) => &x.attrs,
            syn::ImplItem::Type(x) => &x.attrs,
            syn::ImplItem::Macro(x) => &x.attrs,
            _ => &[],
        };
        let on = hrel_release(attrs);
        self.off += usize::from(!on);
        syn::visit::visit_impl_item(self, i);
        self.off -= usize::from(!on);
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        let me = self.impl_self.last().cloned().unwrap_or_default();
        self.fns_of
            .entry(format!("{me}::{}", i.sig.ident))
            .or_default()
            .push((self.file.clone(), self.off == 0, i.clone()));
        self.enter_fn(&i.sig);
        syn::visit::visit_impl_item_fn(self, i);
        self.leave_fn();
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        let on = hrel_release(&i.attrs);
        self.off += usize::from(!on);
        self.enter_fn(&i.sig);
        syn::visit::visit_trait_item_fn(self, i);
        self.leave_fn();
        self.off -= usize::from(!on);
    }

    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        if self.off == 0 {
            if let syn::Fields::Named(n) = &i.fields {
                let v: Vec<(String, syn::Type)> = n
                    .named
                    .iter()
                    .filter(|f| hrel_release(&f.attrs))
                    .filter_map(|f| f.ident.as_ref().map(|x| (x.to_string(), f.ty.clone())))
                    .collect();
                if self.structs.insert(i.ident.to_string(), v).is_some() {
                    self.dup_structs.insert(i.ident.to_string());
                }
                self.struct_file
                    .insert(i.ident.to_string(), self.file.clone());
            }
            for a in &i.attrs {
                let (d, c) = (a.path().is_ident("derive"), a.path().is_ident("cfg_attr"));
                if let (true, syn::Meta::List(l)) = (d || c, &a.meta) {
                    let t = l.tokens.to_string();
                    for k in ["Default", "Deserialize"] {
                        if t.split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                            .any(|w| w == k)
                        {
                            self.derives
                                .entry(i.ident.to_string())
                                .or_default()
                                .push(k.to_string());
                        }
                    }
                }
            }
        }
        syn::visit::visit_item_struct(self, i);
    }

    fn visit_stmt(&mut self, s: &'ast syn::Stmt) {
        let on = match s {
            syn::Stmt::Local(l) => hrel_release(&l.attrs),
            syn::Stmt::Macro(m) => hrel_release(&m.attrs),
            _ => true,
        };
        self.off += usize::from(!on);
        syn::visit::visit_stmt(self, s);
        self.off -= usize::from(!on);
    }

    fn visit_local(&mut self, l: &'ast syn::Local) {
        if let Some(init) = &l.init {
            let pat = match &l.pat {
                syn::Pat::Type(pt) => {
                    if let (true, syn::Pat::Ident(pi)) = (hrel_names(&pt.ty, "Sidecars"), &*pt.pat)
                    {
                        if let Some(b) = self.binds.last_mut() {
                            b.insert(pi.ident.to_string());
                        }
                    }
                    &*pt.pat
                }
                p => p,
            };
            if let (syn::Pat::Ident(pi), Some(m)) = (pat, self.locals.last_mut()) {
                m.insert(pi.ident.to_string(), (*init.expr).clone());
            }
            let lit = matches!(hrel_strip(&init.expr), syn::Expr::Struct(x) if x.path.segments.last().is_some_and(|y| y.ident == "Sidecars"));
            if let (true, 0, syn::Pat::Ident(pi)) = (lit, self.off, pat) {
                if pi.mutability.is_some() {
                    self.sc_mut.push(format!(
                        "{} {} `let mut {}`",
                        self.file,
                        self.cur(),
                        pi.ident
                    ));
                }
            }
            let call = match hrel_strip(&init.expr) {
                syn::Expr::Try(t) => match hrel_strip(&t.expr) {
                    syn::Expr::Call(c) => path_last(&c.func),
                    _ => None,
                },
                syn::Expr::Call(c) => path_last(&c.func),
                _ => None,
            };
            if let Some(pos) = call.and_then(|n| self.sc_fns.get(&n).copied()) {
                let hit = match (pos, pat) {
                    (None, syn::Pat::Ident(pi)) => Some(pi.ident.to_string()),
                    (Some(k), syn::Pat::Tuple(t)) => match t.elems.iter().nth(k) {
                        Some(syn::Pat::Ident(pi)) => Some(pi.ident.to_string()),
                        _ => None,
                    },
                    _ => None,
                };
                if let (Some(h), Some(b)) = (hit, self.binds.last_mut()) {
                    b.insert(h);
                }
            }
        }
        syn::visit::visit_local(self, l);
    }

    fn visit_expr(&mut self, e: &'ast syn::Expr) {
        let on = hrel_release(hrel_expr_attrs(e));
        self.off += usize::from(!on);
        if let syn::Expr::Struct(s) = e {
            if let Some(n) = s.path.segments.last() {
                self.built_at(n.ident.to_string());
            }
        }
        if let syn::Expr::MethodCall(mc) = e {
            if hrel_ident(&mc.receiver).as_deref() == Some("self") {
                let k = (self.file.clone(), self.cur());
                self.mcalls
                    .entry(k)
                    .or_default()
                    .insert(mc.method.to_string());
            }
        }
        match e {
            syn::Expr::If(x) if hrel_cfg_cond(&x.cond).is_some() => {
                let v = hrel_cfg_cond(&x.cond).unwrap_or(true);
                self.off += usize::from(!v);
                self.visit_block(&x.then_branch);
                self.off -= usize::from(!v);
                if let Some((_, other)) = &x.else_branch {
                    self.off += usize::from(v);
                    self.visit_expr(other);
                    self.off -= usize::from(v);
                }
            }
            syn::Expr::Field(f) => {
                if let syn::Member::Named(m) = &f.member {
                    self.field(hrel_ident(&f.base), m.to_string());
                }
                syn::visit::visit_expr(self, e);
            }
            syn::Expr::Struct(s)
                if s.path
                    .segments
                    .last()
                    .is_some_and(|x| x.ident == "Sidecars") =>
            {
                if self.off == 0 {
                    let at = format!("{} {}", self.file, self.cur());
                    let locals = self.locals.last().cloned().unwrap_or_default();
                    self.lits.push((at, s.clone(), locals));
                }
                self.in_lit += 1;
                syn::visit::visit_expr(self, e);
                self.in_lit -= 1;
            }
            syn::Expr::MethodCall(mc)
                if mc.method == "new_key" || mc.method == "new_key_of_rtn" =>
            {
                self.calls.push(HmintCall {
                    file: self.file.clone(),
                    func: self.cur(),
                    method: mc.method.to_string(),
                    gated: self.off > 0,
                    ctor: hmint_ctor(&mc.args),
                });
                syn::visit::visit_expr(self, e);
            }
            // the same mint as a path call: `Scopes::new_key(&self.lex, &Decl::of(..))`
            syn::Expr::Call(c) if hmint_path_mint(&c.func).is_some() => {
                self.calls.push(HmintCall {
                    file: self.file.clone(),
                    func: self.cur(),
                    method: hmint_path_mint(&c.func).unwrap_or_default(),
                    gated: self.off > 0,
                    ctor: hmint_ctor(&c.args),
                });
                syn::visit::visit_expr(self, e);
            }
            _ => syn::visit::visit_expr(self, e),
        }
        self.off -= usize::from(!on);
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let name = m
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let dbg = name.starts_with("debug_assert");
        self.off += usize::from(dbg);
        let parsed = syn::parse::Parser::parse2(
            syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
            m.tokens.clone(),
        );
        match parsed {
            Ok(es) => {
                for x in &es {
                    self.visit_expr(x);
                }
            }
            Err(_) => self.macro_tokens(m.tokens.clone()),
        }
        self.off -= usize::from(dbg);
    }
}

/// The source files of `crates/<krate>/src`: (path under src, text).
fn hrel_read_src(krate: &str) -> Vec<(String, String)> {
    let src = root().join("crates").join(krate).join("src");
    let mut ps = Vec::new();
    rs_files(&src, &mut ps);
    ps.into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&src)
                .expect("under src")
                .to_string_lossy()
                .into_owned();
            (rel, std::fs::read_to_string(&p).expect("read"))
        })
        .collect()
}

/// The crates whose `[dependencies]` name `elaborate`: where a sidecar's release reader can be.
fn hrel_consumers() -> Vec<String> {
    let mut ds: Vec<PathBuf> = std::fs::read_dir(root().join("crates"))
        .expect("crates")
        .map(|e| e.expect("entry").path())
        .collect();
    ds.sort();
    let mut out = Vec::new();
    for d in ds {
        let Ok(toml) = std::fs::read_to_string(d.join("Cargo.toml")) else {
            continue;
        };
        let mut sect = "";
        for l in toml.lines().map(str::trim) {
            if l.starts_with('[') {
                sect = l;
            } else if sect == "[dependencies]"
                && ["elaborate ", "elaborate=", "elaborate."]
                    .iter()
                    .any(|p| l.starts_with(p))
            {
                out.push(d.file_name().expect("name").to_string_lossy().into_owned());
            }
        }
    }
    out
}

/// The files a release, non-test build does not compile: the files of `mod x;` items under a
/// `cfg` that is off (x.rs, x/mod.rs and everything under x/ ; `#[path = "f"] mod x;`: the file f, read from the
/// directory of the file that names it, and the files its own `mod`s name beside it).
fn hrel_off_files(files: &[(String, syn::File)]) -> std::collections::BTreeSet<String> {
    fn path_of(m: &syn::ItemMod) -> Option<String> {
        m.attrs.iter().find_map(|a| match &a.meta {
            syn::Meta::NameValue(v) if a.path().is_ident("path") => match &v.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
    }
    /// `dir` (`` or `a/b/`) and a relative path with `.` / `..` steps, joined
    fn join(dir: &str, p: &str) -> String {
        let mut v: Vec<&str> = dir.split('/').filter(|x| !x.is_empty()).collect();
        for x in p.split('/') {
            match x {
                "." | "" => {}
                ".." => {
                    v.pop();
                }
                x => v.push(x),
            }
        }
        v.join("/")
    }
    // `at`: the directory of the file the items stand in ; `named`: the files `#[path]` names, off and on
    fn mods(
        items: &[syn::Item],
        dir: &str,
        at: &str,
        off: bool,
        out: &mut Vec<String>,
        named: &mut Vec<(String, bool)>,
    ) {
        for i in items {
            if let syn::Item::Mod(m) = i {
                let o = off || !hrel_release(&m.attrs);
                let p = format!("{dir}{}", m.ident);
                match (&m.content, path_of(m)) {
                    (None, Some(f)) => named.push((join(at, &f), o)),
                    (None, None) if o => out.push(p),
                    (None, None) => {}
                    (Some((_, inner)), _) => {
                        let d = format!("{p}/");
                        mods(inner, &d, &d, o, out, named)
                    }
                }
            }
        }
    }
    let mut pre = Vec::new();
    let mut named = Vec::new();
    for (rel, f) in files {
        let dir = match rel.rsplit_once('/') {
            Some((d, "mod.rs")) => format!("{d}/"),
            Some((d, b)) => format!("{d}/{}/", b.trim_end_matches(".rs")),
            None if rel == "lib.rs" || rel == "main.rs" => String::new(),
            None => format!("{}/", rel.trim_end_matches(".rs")),
        };
        let at = rel
            .rsplit_once('/')
            .map_or(String::new(), |x| format!("{}/", x.0));
        mods(&f.items, &dir, &at, false, &mut pre, &mut named);
    }
    // a file `#[path]` names has its own modules beside it (it is a mod.rs file) ; one an item names in every
    // profile too is compiled
    let on: Vec<String> = named.iter().filter(|x| !x.1).map(|x| x.0.clone()).collect();
    let mut work: Vec<String> = named.into_iter().filter(|x| x.1).map(|x| x.0).collect();
    let mut off_named: std::collections::BTreeSet<String> = Default::default();
    while let Some(n) = work.pop() {
        if on.contains(&n) || !off_named.insert(n.clone()) {
            continue;
        }
        if let Some((_, f)) = files.iter().find(|x| x.0 == n) {
            let at = n
                .rsplit_once('/')
                .map_or(String::new(), |x| format!("{}/", x.0));
            let mut more = Vec::new();
            mods(&f.items, &at, &at, true, &mut pre, &mut more);
            work.extend(more.into_iter().map(|x| x.0));
        }
    }
    files
        .iter()
        .map(|x| x.0.clone())
        .filter(|r| {
            off_named.contains(r)
                || pre
                    .iter()
                    .any(|p| *r == format!("{p}.rs") || r.starts_with(&format!("{p}/")))
        })
        .collect()
}

fn hrel_walk(
    files: &[(String, String)],
    prefix: &str,
    sc_fns: &BTreeMap<String, Option<usize>>,
) -> HrelWalk {
    let parsed: Vec<(String, syn::File)> = files
        .iter()
        .map(|(rel, text)| {
            let f = syn::parse_file(text).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
            (rel.clone(), f)
        })
        .collect();
    let off = hrel_off_files(&parsed);
    let mut w = HrelWalk {
        sc_fns: sc_fns.clone(),
        ..Default::default()
    };
    for (rel, f) in parsed.iter().filter(|x| !off.contains(&x.0)) {
        w.file = format!("{prefix}{rel}");
        w.visit_file(f);
    }
    // a struct's other names -- `type X = T ;`, `use .. T as X` -- build T: X's literals are T's
    // too (to closure ; X keeps its own)
    struct Alias(BTreeMap<String, String>);
    impl<'ast> Visit<'ast> for Alias {
        fn visit_item_type(&mut self, t: &'ast syn::ItemType) {
            if let syn::Type::Path(tp) = &*t.ty {
                if let Some(l) = tp.path.segments.last() {
                    self.0.insert(t.ident.to_string(), l.ident.to_string());
                }
            }
            syn::visit::visit_item_type(self, t);
        }
        fn visit_use_rename(&mut self, r: &'ast syn::UseRename) {
            self.0.insert(r.rename.to_string(), r.ident.to_string());
        }
    }
    let mut al = Alias(BTreeMap::new());
    for (_, f) in &parsed {
        al.visit_file(f);
    }
    let built = w.built.clone();
    for (a, t) in &al.0 {
        let Some(v) = built.get(a) else {
            continue;
        };
        let mut t = t.clone();
        let mut seen = std::collections::BTreeSet::from([a.clone()]);
        while t != *a && seen.insert(t.clone()) {
            w.built
                .entry(t.clone())
                .or_default()
                .extend(v.iter().cloned());
            match al.0.get(&t) {
                Some(n) => t = n.clone(),
                None => break,
            }
        }
    }
    w
}

fn hrel_fnv(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The token text of every body of `fn <name>` in a token stream (nested groups included).
fn hrel_fn_bodies(ts: proc_macro2::TokenStream, name: &str, out: &mut Vec<String>) {
    use proc_macro2::{Delimiter, TokenTree};
    let toks: Vec<TokenTree> = ts.into_iter().collect();
    for (i, t) in toks.iter().enumerate() {
        match t {
            TokenTree::Group(g) => hrel_fn_bodies(g.stream(), name, out),
            TokenTree::Ident(id) if id == "fn" => {
                if matches!(toks.get(i + 1), Some(TokenTree::Ident(n)) if n == name) {
                    for u in &toks[i + 2..] {
                        match u {
                            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {
                                out.push(g.stream().to_string());
                                break;
                            }
                            TokenTree::Punct(p) if p.as_char() == ';' => break,
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// A member for each field of struct `t` (a field whose type is a struct of the crate: its
/// fields), gated when the drain's literal gives it a value that holds nothing.
fn hrel_expand(
    w: &HrelWalk,
    t: &str,
    lit: Option<&syn::ExprStruct>,
    d: &str,
    via: &str,
    out: &mut HrelOut,
    depth: usize,
) {
    if w.dup_structs.contains(t) {
        out.msgs.push(format!(
            "HREL: struct {t} is defined twice in elaborate/src"
        ));
    }
    for (f, ty) in w.structs.get(t).cloned().unwrap_or_default() {
        let init = lit.and_then(|l| {
            l.fields
                .iter()
                .find(|x| matches!(&x.member, syn::Member::Named(n) if *n == f))
                .map(|x| &x.expr)
        });
        let gated = init.is_some_and(hrel_default);
        let sub = hrel_type_name(&ty).filter(|s| w.structs.contains_key(s) && s != t && depth < 4);
        if let (Some(s), false) = (sub, gated) {
            let inner = match init.map(hrel_strip) {
                Some(syn::Expr::Struct(x)) => Some(x),
                _ => None,
            };
            hrel_expand(w, &s, inner, d, &format!("{via}.{f}"), out, depth + 1);
            continue;
        }
        out.member.entry(format!("{t}.{f}")).or_insert(HrelMember {
            via: format!("{via}.{f} <- {d}"),
            gated,
            drain: Some(d.to_string()),
            why: if gated {
                String::new()
            } else {
                format!("`{d}` fills it in every profile")
            },
        });
    }
}

/// A drain's record stores: the Elaborator fields it reads whose type is a struct of the drain's
/// own file (escatom.rs's DualLog, frame_dual.rs's FrameLog) ; for a drain whose release value
/// holds nothing, every Elaborator field it reads (all it reads is record), itself or in a method it calls on
/// `self` (to closure ; NB-S2-3). A release access of one outside the drain is a record written in every profile
/// that no release code reads ; a helper something else calls too stands outside.
fn hrel_rec_stores(w: &HrelWalk, d: &str, file: &str, gated: bool, out: &mut HrelOut) {
    let mine = |s: &HrelSite| s.owner.as_deref().is_none_or(|o| o == "Elaborator");
    let fields = w.structs.get("Elaborator").cloned().unwrap_or_default();
    let mut inside: std::collections::BTreeSet<(String, String)> =
        [(file.to_string(), d.to_string())].into();
    let mut work: Vec<(String, String)> = inside.iter().cloned().collect();
    while let Some(at) = work.pop().filter(|_| gated) {
        for m in w.mcalls.get(&at).into_iter().flatten() {
            let defs = w.fns_of.get(&format!("Elaborator::{m}"));
            for (mf, _, _) in defs.into_iter().flatten() {
                let h = (mf.clone(), m.clone());
                let others = w
                    .mcalls
                    .iter()
                    .any(|(by, ms)| ms.contains(m) && !inside.contains(by) && *by != h);
                if !others && inside.insert(h.clone()) {
                    work.push(h);
                }
            }
        }
    }
    let in_drain = |s: &HrelSite| inside.contains(&(s.file.clone(), s.func.clone()));
    for (x, ty) in fields {
        let sites = w.sites.get(&x).cloned().unwrap_or_default();
        if !sites.iter().any(|s| in_drain(s) && mine(s)) {
            continue;
        }
        let t = match &ty {
            syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
            _ => None,
        };
        let own = t
            .as_ref()
            .is_some_and(|t| w.struct_file.get(t).map(String::as_str) == Some(file));
        if !gated && !own {
            continue;
        }
        // `self.<x>` in an impl of another type is that type's field, not the Elaborator's ;
        // any other base is counted (the failing side)
        let outside: Vec<String> = sites
            .iter()
            .filter(|s| !in_drain(s) && !s.gated && !s.in_lit && mine(s))
            .map(|s| format!("{} {}", s.file, s.func))
            .collect();
        if outside.is_empty() {
            hrel_feeders(w, &x, out);
        }
        out.rec_stores.insert(
            x,
            (d.to_string(), t.unwrap_or_else(|| "-".to_string()), outside),
        );
    }
}

/// The feeders of a record `x` that holds nothing in release (a gated store ; a drain's record with
/// no release access outside the drain): every Elaborator field read by a fn that accesses `x`
/// under the switch (its writers), and -- for a feeder whose type holds a struct of elaborate --
/// every field read by a fn that builds that struct under the switch, to closure. A feeder holding
/// a struct of elaborate holds nothing in release when every literal of the struct is debug / test
/// code and no release `derive(Default)` / `derive(Deserialize)` makes one ; `rel` lists what
/// breaks that.
fn hrel_feeders(w: &HrelWalk, x: &str, out: &mut HrelOut) {
    let mine = |s: &HrelSite| s.owner.as_deref().is_none_or(|o| o == "Elaborator");
    let fields = w.structs.get("Elaborator").cloned().unwrap_or_default();
    let mut work: Vec<(String, String)> = w
        .sites
        .get(x)
        .map(|v| {
            v.iter()
                .filter(|s| s.gated && !s.in_lit && mine(s))
                .map(|s| (s.file.clone(), s.func.clone()))
                .collect()
        })
        .unwrap_or_default();
    let mut seen: std::collections::BTreeSet<(String, String)> = work.iter().cloned().collect();
    while let Some((file, func)) = work.pop() {
        // a method a writer calls on `self` is the writer's code too: what it reads feeds (queued
        // after the writers found so far)
        for m in w
            .mcalls
            .get(&(file.clone(), func.clone()))
            .into_iter()
            .flatten()
        {
            for (mf, _, _) in w
                .fns_of
                .get(&format!("Elaborator::{m}"))
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                if seen.insert((mf.clone(), m.clone())) {
                    work.insert(0, (mf.clone(), m.clone()));
                }
            }
        }
        for (f, ty) in &fields {
            if f == x || out.feeders.contains_key(f) {
                continue;
            }
            let sites = w.sites.get(f).map(Vec::as_slice).unwrap_or(&[]);
            if !sites
                .iter()
                .any(|s| mine(s) && s.file == file && s.func == func)
            {
                continue;
            }
            let held: Vec<String> = w
                .structs
                .keys()
                .filter(|t| t.as_str() != "Elaborator" && hrel_names(ty, t))
                .cloned()
                .collect();
            let mut rel = Vec::new();
            for t in &held {
                for b in w.built.get(t).map(Vec::as_slice).unwrap_or(&[]) {
                    if !b.gated {
                        rel.push(format!("{t} built at {} {}", b.file, b.func));
                    } else if seen.insert((b.file.clone(), b.func.clone())) {
                        work.push((b.file.clone(), b.func.clone()));
                    }
                }
                for d in w.derives.get(t).map(Vec::as_slice).unwrap_or(&[]) {
                    rel.push(format!("{t} by derive({d})"));
                }
            }
            let by = format!("{file} {func}");
            out.feeders.insert(
                f.clone(),
                HrelFeeder {
                    store: x.to_string(),
                    by,
                    held,
                    rel,
                },
            );
        }
    }
}

/// HREL's derivation over `elab` (elaborate/src) and the consumer crates' sources.
fn hrel_analyze(elab: &[(String, String)], cons: &[(String, Vec<(String, String)>)]) -> HrelOut {
    let mut out = HrelOut::default();
    let w = hrel_walk(elab, "", &BTreeMap::new());
    out.sites = w.sites.clone();
    let Some(fields) = w.structs.get("Sidecars").cloned() else {
        out.msgs
            .push("HREL: no `struct Sidecars` in elaborate/src".to_string());
        return out;
    };
    let mut reads: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (c, files) in cons {
        let r = hrel_walk(files, &format!("{c}/"), &w.sc_fns);
        for (k, v) in r.reads {
            reads.entry(k).or_default().extend(v);
        }
    }
    for m in &w.sc_mut {
        out.msgs.push(format!(
            "HREL: a `Sidecars` is writable after its literal at {m} -- a field written there is a record HREL \
             does not derive ; give the field its value in the literal"
        ));
    }
    if w.lits.len() != 1 {
        out.msgs.push(format!(
            "HREL: {} `Sidecars {{ .. }}` literals in elaborate/src production code, want 1",
            w.lits.len()
        ));
        return out;
    }
    let (lit_at, lit, locals) = &w.lits[0];
    let el = locals.iter().find_map(|(n, e)| match hrel_strip(e) {
        syn::Expr::Call(c) => match &*c.func {
            syn::Expr::Path(p) if p.path.segments.iter().any(|s| s.ident == "Elaborator") => {
                Some(n.clone())
            }
            _ => None,
        },
        _ => None,
    });
    let Some(el) = el else {
        out.msgs
            .push(format!("HREL: no `Elaborator` binding in {lit_at}"));
        return out;
    };
    for (f, _) in &fields {
        let rr = reads.get(f).cloned().unwrap_or_default();
        out.read.insert(f.clone(), rr.clone());
        if !rr.is_empty() {
            continue;
        }
        let via = format!("Sidecars.{f}");
        let Some(fv) = lit
            .fields
            .iter()
            .find(|x| matches!(&x.member, syn::Member::Named(m) if m == f))
        else {
            out.msgs
                .push(format!("HREL: {via} has no value in {lit_at}"));
            continue;
        };
        let init = match (&fv.colon_token, locals.get(f)) {
            (None, Some(e)) => e.clone(),
            _ => fv.expr.clone(),
        };
        if let syn::Expr::MethodCall(mc) = hrel_strip(&init) {
            if hrel_ident(&mc.receiver).as_deref() == Some(el.as_str()) {
                let d = mc.method.to_string();
                let defs = w
                    .fns_of
                    .get(&format!("Elaborator::{d}"))
                    .cloned()
                    .unwrap_or_default();
                let rel: Vec<&(String, bool, syn::ImplItemFn)> =
                    defs.iter().filter(|x| x.1).collect();
                if rel.is_empty() {
                    out.msgs.push(format!(
                        "HREL: {via}'s drain `{d}` has no release definition"
                    ));
                    continue;
                }
                let gated = rel
                    .iter()
                    .all(|x| hrel_release_tail(&x.2.block).is_some_and(hrel_default));
                hrel_rec_stores(&w, &d, &rel[0].0, gated, &mut out);
                if gated {
                    out.member.insert(
                        via.clone(),
                        HrelMember {
                            via: format!("{via} <- {d} (release: a value that holds nothing)"),
                            gated: true,
                            drain: Some(d),
                            why: String::new(),
                        },
                    );
                    continue;
                }
                let file = rel[0].0.clone();
                let text = elab
                    .iter()
                    .find(|x| x.0 == file)
                    .map(|x| x.1.as_str())
                    .unwrap_or("");
                let mut bodies = Vec::new();
                hrel_fn_bodies(text.parse().expect("tokens"), &d, &mut bodies);
                out.drains
                    .insert(d.clone(), (file, hrel_fnv(&bodies.join("\n"))));
                let ty = match &rel[0].2.sig.output {
                    syn::ReturnType::Type(_, t) => hrel_type_name(t),
                    syn::ReturnType::Default => None,
                };
                let tail = hrel_release_tail(&rel[0].2.block).map(hrel_strip);
                let lit2 = match tail {
                    Some(syn::Expr::Struct(s)) => Some(s),
                    _ => None,
                };
                match ty {
                    Some(t) if w.structs.contains_key(&t) => {
                        hrel_expand(&w, &t, lit2, &d, &via, &mut out, 0)
                    }
                    _ => {
                        out.member.insert(
                            via.clone(),
                            HrelMember {
                                via: format!("{via} <- {d}"),
                                gated: false,
                                drain: Some(d.clone()),
                                why: format!("`{d}` returns no struct of elaborate"),
                            },
                        );
                    }
                }
                continue;
            }
        }
        // a store: the one field of the Elaborator the value is taken from
        let mut fx = HrelElField(el.clone(), Vec::new(), 0);
        fx.visit_expr(&init);
        let member = if fx.2 == 0 && fx.1.len() == 1 {
            let x = fx.1[0].clone();
            let ungated: Vec<String> = w
                .sites
                .get(&x)
                .map(|v| {
                    v.iter()
                        .filter(|s| !s.gated && !s.in_lit)
                        .map(|s| format!("{} {}", s.file, s.func))
                        .collect()
                })
                .unwrap_or_default();
            if ungated.is_empty() {
                hrel_feeders(&w, &x, &mut out);
            }
            HrelMember {
                via: format!("{via} <- store `{x}`"),
                gated: ungated.is_empty(),
                drain: None,
                why: if ungated.is_empty() {
                    String::new()
                } else {
                    format!(
                        "`{x}` is accessed in every profile at {}",
                        ungated.join(", ")
                    )
                },
            }
        } else {
            HrelMember {
                via: via.clone(),
                gated: false,
                drain: None,
                why: "its value is neither one store of the Elaborator nor a drain".to_string(),
            }
        };
        out.member.insert(via, member);
    }
    out
}

/// The Elaborator fields an expression takes (`el.<f>`) and the Elaborator methods it calls.
struct HrelElField(String, Vec<String>, usize);

impl<'ast> Visit<'ast> for HrelElField {
    fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
        if let (Some(b), syn::Member::Named(m)) = (hrel_ident(&f.base), &f.member) {
            if b == self.0 {
                self.1.push(m.to_string());
            }
        }
        syn::visit::visit_expr_field(self, f);
    }
    fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
        if hrel_ident(&m.receiver).as_deref() == Some(self.0.as_str()) {
            self.2 += 1;
        }
        syn::visit::visit_expr_method_call(self, m);
    }
}

fn hrel_now() -> (HrelOut, Vec<String>) {
    let elab = hrel_read_src("elaborate");
    let names = hrel_consumers();
    let cons: Vec<(String, Vec<(String, String)>)> = names
        .iter()
        .map(|c| (c.clone(), hrel_read_src(c)))
        .collect();
    (hrel_analyze(&elab, &cons), names)
}

#[test]
fn hrel_every_record_is_read_gated_or_owed() {
    let (out, consumers) = hrel_now();
    let mut msgs = out.msgs.clone();
    let rel_rows = rel_rows();
    let rows: BTreeMap<&str, &str> = rel_rows
        .iter()
        .map(|r| (r.0.as_str(), r.1.as_str()))
        .collect();
    if rows.len() != rel_rows.len() {
        msgs.push("HREL: a member has two REL_ROWS rows".to_string());
    }
    for (m, x) in &out.member {
        match (x.gated, rows.get(m.as_str())) {
            (true, Some(c)) => msgs.push(format!("HREL STALE row {m} ({c}): derived gated ({}) -- drop the row", x.via)),
            (false, None) => msgs.push(format!(
                "HREL NEW RECORD {m} ({}): no release reader in the production code of {consumers:?}, and not gated: {} -- \
                 gate the write under debug_assertions, or give it a REL_ROWS row naming its reader",
                x.via, x.why
            )),
            _ => {}
        }
    }
    let mut debts = std::collections::BTreeSet::new();
    for (m, class) in &rows {
        let Some(x) = out.member.get(*m) else {
            msgs.push(format!("HREL STALE row {m} ({class}): no reader-less member of that name (read in release, or gone) -- drop the row"));
            continue;
        };
        if let Some(id) = class.strip_prefix("KNOWN_DEBT ") {
            debts.insert(id);
        } else if let Some(store) = class.strip_prefix("DEBUG-FILLED ") {
            let drain = x.drain.clone().unwrap_or_default();
            let sites = out.sites.get(store).cloned().unwrap_or_default();
            let outside: Vec<String> = sites
                .iter()
                .filter(|s| s.func != drain && !s.gated && !s.in_lit)
                .map(|s| format!("{} {}", s.file, s.func))
                .collect();
            if !outside.is_empty() || !sites.iter().any(|s| s.func == drain) {
                msgs.push(format!(
                    "HREL DEBUG-FILLED {m}: `{store}` accessed in every profile outside `{drain}` {outside:?}, or never by it"
                ));
            }
        } else if !class.starts_with("NAMED ") {
            msgs.push(format!(
                "HREL row {m}: class `{class}` is none of KNOWN_DEBT / DEBUG-FILLED / NAMED"
            ));
        }
    }
    for (x, (d, t, outside)) in &out.rec_stores {
        if !outside.is_empty() {
            msgs.push(format!(
                "HREL RECORD STORE `{x}` ({t}, `{d}`'s record) is accessed in every profile outside its drain: {outside:?} -- \
                 gate the access under debug_assertions, or give the record a release reader"
            ));
        }
    }
    let rel_feeder_rows = rel_feeder_rows();
    let frows: BTreeMap<&str, &str> = rel_feeder_rows
        .iter()
        .map(|(f, why)| (f.as_str(), why.as_str()))
        .collect();
    let owed = |x: &HrelFeeder| x.held.is_empty() || !x.rel.is_empty();
    for (f, x) in &out.feeders {
        if frows.contains_key(f.as_str()) {
            continue;
        }
        if x.held.is_empty() {
            msgs.push(format!(
                "HREL NEW FEEDER `{f}` (read by {}, which fills the reader-less store `{}`) holds no struct of elaborate, so \
                 nothing shows it holds nothing in release -- gate its writes under debug_assertions, or give it a \
                 REL_FEEDER_ROWS row naming why it stays",
                x.by, x.store
            ));
        } else if !x.rel.is_empty() {
            msgs.push(format!(
                "HREL FEEDER `{f}` (read by {}, which fills the reader-less store `{}`) is filled in every profile: {:?} -- \
                 build it under debug_assertions only, or give `{}` a release reader",
                x.by, x.store, x.rel, x.store
            ));
        }
    }
    for (f, why) in &rel_feeder_rows {
        if !out.feeders.get(f.as_str()).is_some_and(owed) {
            msgs.push(format!(
                "HREL STALE feeder row {f} ({why}): no feeder of that name, or one the derivation shows holds nothing in \
                 release -- drop the row"
            ));
        }
    }
    if !debts.iter().all(|d| ["D1", "D2"].contains(d)) {
        msgs.push(format!("HREL KNOWN_DEBT ids {debts:?}: T3 holds two (D1 Objs + EA1 counters, D2 WriteView), a third fails"));
    }
    let drains: BTreeMap<String, usize> = out
        .drains
        .iter()
        .map(|(d, (f, h))| (format!("{d}\t{f}\t{h}"), 1))
        .collect();
    let want_drains: Vec<(String, usize)> = rel_drains()
        .iter()
        .map(|(d, f, h)| (format!("{d}\t{f}\t{h}"), 1))
        .collect();
    // a changed drain: re-read its members' rows, then re-pin
    let mut tables = esc_table(
        "REL_DRAINS",
        "REL_DRAINS",
        &drains,
        &want_drains,
        &|c| (c.get(1).unwrap_or(&"").to_string(), Some(c[0].to_string())),
        &|_| vec![("BODY".to_string(), String::new())],
    );
    let rel_stores = rel_stores();
    let mut stores: std::collections::BTreeSet<&str> =
        rel_stores.iter().map(|r| r.1.as_str()).collect();
    for (m, x) in &out.member {
        if let (Some(s), Some(c)) = (x.via.split('`').nth(1), rows.get(m.as_str())) {
            if c.starts_with("KNOWN_DEBT") && x.drain.is_none() && !stores.contains(s) {
                msgs.push(format!("HREL {m}: its store `{s}` has no REL_STORES row"));
                stores.insert(s);
            }
        }
    }
    let mut got: BTreeMap<String, usize> = BTreeMap::new();
    for s in &stores {
        for site in out.sites.get(*s).map(Vec::as_slice).unwrap_or(&[]) {
            if !site.gated && !site.in_lit {
                *got.entry(format!("{s}\t{}", site.file)).or_default() += 1;
            }
        }
    }
    let want_stores: Vec<(String, usize)> = rel_stores
        .iter()
        .map(|r| (format!("{}\t{}", r.1, r.2), r.3))
        .collect();
    tables.extend(esc_table(
        "REL_STORES",
        "REL_STORES",
        &got,
        &want_stores,
        &|c| (c.get(1).unwrap_or(&"").to_string(), None),
        &|c| vec![("FIELD".to_string(), c[0].to_string())],
    ));
    let read = out.read.values().filter(|v| !v.is_empty()).count();
    println!(
        "HREL Sidecars fields {} (read in release {read}) ; reader-less members {} (gated {}) ; rows {} ; consumers {consumers:?}",
        out.read.len(),
        out.member.len(),
        out.member.values().filter(|m| m.gated).count(),
        rel_rows.len()
    );
    for (m, x) in &out.member {
        println!("HREL member {m}\tgated={}\t{}", x.gated, x.via);
    }
    for (x, (d, t, _)) in &out.rec_stores {
        println!("HREL record store {x}\t{t}\t{d}");
    }
    for (f, x) in &out.feeders {
        println!(
            "HREL feeder {f}\t{}\theld={:?}\tby {}",
            x.store, x.held, x.by
        );
    }
    let mut lines = esc_rel_lines(&msgs);
    lines.extend(tables);
    esc_finish("HREL", &lines);
}

#[test]
fn hrel_negative_control() {
    let tables =
        "pub struct Sidecars { pub a: u32, pub b: Set, pub c: Out, pub d: u32, pub e: Set }\n\
                  pub struct Out { pub x: u32, pub y: Vec<u32>, pub z: In }\n\
                  pub struct In { pub p: u32 }\n";
    let lib = |put: &str| {
        format!(
            "pub struct Elaborator<'a> {{ b: Set, n: u32, q: u32, dn: u32, dlog: DLog, p: &'a u32, k: Set, fd: Vec<Rec>, fs: u32, fq: u32 }}\n\
             struct DLog {{ v: Vec<u32> }}\n\
             struct Rec {{ a: u32 }}\n\
             impl Elaborator<'_> {{\n\
             #[cfg(debug_assertions)] fn put_k(&self) {{ self.k.insert(self.fd.len() + self.fs); }}\n\
             fn c_drain(&self) -> Out {{ Out {{ x: self.n, y: Vec::new(), z: In {{ p: self.q }} }} }}\n\
             fn d_drain(&self) -> u32 {{ #[cfg(debug_assertions)] {{ return self.dlog.v.len() as u32 + self.dn; }} #[cfg(not(debug_assertions))] 0 }}\n\
             {put}\n}}\n#[cfg(test)]\nmod tests;\n"
        )
    };
    let api = "pub fn go() -> (u32, Sidecars) { let mut el = Elaborator::new(); \
               let sc = Sidecars { a: el.a_table(), b: el.b.take(), c: el.c_drain(), d: el.d_drain(), e: el.k.take() }; (0, sc) }\n";
    let run = |put: &str, body: &str| {
        let elab = vec![
            ("tables.rs".to_string(), tables.to_string()),
            ("lib.rs".to_string(), lib(put)),
            ("api.rs".to_string(), api.to_string()),
            (
                "tests.rs".to_string(),
                "fn t(el: &Elaborator) { el.b.borrow_mut().insert(9); }".to_string(),
            ),
        ];
        let cli = vec![
            ("lib.rs".to_string(), format!("fn f() {{ let (_x, sc) = elaborate::go(); {body} }}\n#[cfg(test)]\nmod tests;\n")),
            ("tests.rs".to_string(), "fn g(sc: &elaborate::Sidecars) { let _ = &sc.b; let _ = sc.c.x; }".to_string()),
        ];
        hrel_analyze(&elab, &[("cli".to_string(), cli)])
    };
    let gated = |o: &HrelOut, m: &str| o.member.get(m).map(|x| x.gated);
    // b is written in every profile and read by no release code: a new record, found with no row
    // naming it ; c's x and z.p likewise ; y and d hold nothing in release.
    let o = run(
        "fn put(&self) { self.b.borrow_mut().insert(1); }",
        "let _ = sc.a;",
    );
    assert!(o.msgs.is_empty(), "{:?}", o.msgs);
    assert_eq!(o.read.get("a").map(Vec::len), Some(1));
    assert_eq!(
        o.read.get("b").map(Vec::len),
        Some(0),
        "a cfg(test) file's read is no release read"
    );
    assert_eq!(gated(&o, "Sidecars.b"), Some(false));
    assert_eq!(gated(&o, "Out.x"), Some(false));
    assert_eq!(gated(&o, "In.p"), Some(false));
    assert_eq!(gated(&o, "Out.y"), Some(true));
    assert_eq!(gated(&o, "Sidecars.d"), Some(true));
    assert!(o.drains.contains_key("c_drain") && !o.drains.contains_key("d_drain"));
    // d_drain's record store `dlog` (a struct of its own file): no release access outside it
    assert_eq!(o.rec_stores.get("dlog").map(|x| x.2.len()), Some(0));
    let o = run("fn put(&self) { self.dlog.v.push(1); }", "");
    assert_eq!(
        o.rec_stores.get("dlog").map(|x| x.2.len()),
        Some(1),
        "a release write of a gated drain's record"
    );
    let o = run(
        "#[cfg(debug_assertions)] fn put(&self) { self.dlog.v.push(1); }",
        "",
    );
    assert_eq!(o.rec_stores.get("dlog").map(|x| x.2.len()), Some(0));
    // another type's own `dlog` field (`self.dlog` in its impl) is not the Elaborator's store
    let o = run(
        "} struct Other { dlog: Vec<u32> } impl Other { fn put(&mut self) { self.dlog.push(1); }",
        "",
    );
    assert_eq!(o.rec_stores.get("dlog").map(|x| x.2.len()), Some(0));
    // a gated drain's store of any type (`dn: u32`) is its record too: a release write is flagged
    assert_eq!(o.rec_stores.get("dn").map(|x| x.2.len()), Some(0));
    let o = run("fn put(&mut self) { self.dn += 1; }", "");
    assert_eq!(
        o.rec_stores.get("dn").map(|x| x.2.len()),
        Some(1),
        "a release write of a gated drain's u32 store"
    );
    // e's store `k` is filled under the switch: its feeders are what put_k reads -- fd holds Rec,
    // built nowhere (nothing in release), fs holds no struct (a REL_FEEDER_ROWS row's business)
    let o = run("", "");
    assert_eq!(gated(&o, "Sidecars.e"), Some(true));
    assert_eq!(
        o.feeders.get("fd").map(|x| (x.held.clone(), x.rel.len())),
        Some((vec!["Rec".to_string()], 0))
    );
    assert_eq!(o.feeders.get("fs").map(|x| x.held.len()), Some(0));
    assert!(!o.feeders.contains_key("k") && !o.feeders.contains_key("fq"));
    // a Rec built in every profile fills fd in release ; in a macro HREL cannot parse too
    for put in [
        "fn mk(&self) { self.fd.push(Rec { a: 1 }); }",
        "fn mk(&self) { m!(=> Rec { a: 1 }); }",
    ] {
        assert_eq!(
            run(put, "").feeders.get("fd").map(|x| x.rel.len()),
            Some(1),
            "{put}"
        );
    }
    // a Rec's other spellings in every profile: `Self { .. }` in its impl, a `type` alias, a
    // `use .. as` rename -- each fills fd in release ; an alias of another struct does not
    for put in [
        "} impl Rec { fn new() -> Self { Self { a: 1 } } } impl Elaborator<'_> {",
        "} type RecQ = Rec; impl Elaborator<'_> { fn mk(&self) { self.fd.push(RecQ { a: 1 }); }",
        "} use self::Rec as RecR; impl Elaborator<'_> { fn mk(&self) { self.fd.push(RecR { a: 1 }); }",
        "} type RecQ2 = RecQ; type RecQ = Rec; impl Elaborator<'_> { fn mk(&self) { let _ = RecQ2 { a: 1 }; }",
    ] {
        assert_eq!(
            run(put, "").feeders.get("fd").map(|x| x.rel.len()),
            Some(1),
            "{put}"
        );
    }
    let o = run(
        "} struct Other { a: u32 } type Oq = Other; impl Other { fn new() -> Self { Self { a: 1 } } } impl Elaborator<'_> { fn mk(&self) -> Oq { Oq { a: 1 } }",
        "",
    );
    assert_eq!(o.feeders.get("fd").map(|x| x.rel.len()), Some(0));
    // a field the writer reads through a method of its own (`self.now()`) feeds too
    let o = run(
        "#[cfg(debug_assertions)] fn put2(&self) { self.k.insert(self.now()); } fn now(&self) -> u32 { self.fq }",
        "",
    );
    assert_eq!(
        o.feeders.get("fq").map(|x| x.by.clone()),
        Some("lib.rs now".to_string())
    );
    // built under the switch: fd holds nothing in release, and what the builder reads feeds too
    let o = run(
        "#[cfg(debug_assertions)] fn mk(&self) { self.fd.push(Rec { a: self.fq }); }",
        "",
    );
    assert_eq!(o.feeders.get("fd").map(|x| x.rel.len()), Some(0));
    assert_eq!(
        o.feeders.get("fq").map(|x| x.by.clone()),
        Some("lib.rs mk".to_string())
    );
    // a drain's record filled under the switch (dlog, by a gated put) has feeders too
    let o = run(
        "#[cfg(debug_assertions)] fn put(&self) { self.dlog.v.push(self.fq); }",
        "",
    );
    assert_eq!(
        o.feeders.get("fq").map(|x| (x.store.clone(), x.by.clone())),
        Some(("dlog".to_string(), "lib.rs put".to_string()))
    );
    // a release derive(Default) makes a Rec with no literal
    let o = run(
        "} #[derive(Clone, Default)] struct Rec { a: u32 } impl Elaborator<'_> {",
        "",
    );
    assert_eq!(
        o.feeders.get("fd").map(|x| x.rel.clone()),
        Some(vec!["Rec by derive(Default)".to_string()])
    );
    // the write under the switch (an item attribute, a statement attribute, a cfg! branch): gated
    for put in [
        "#[cfg(debug_assertions)] fn put(&self) { self.b.borrow_mut().insert(1); }",
        "fn put(&self) { #[cfg(debug_assertions)] self.b.borrow_mut().insert(1); }",
        "fn put(&self) { if cfg!(debug_assertions) { self.b.borrow_mut().insert(1); } }",
        "fn put(&self) { if !cfg!(debug_assertions) {} else { self.b.borrow_mut().insert(1); } }",
        "fn put(&self) { debug_assert!(self.b.borrow_mut().insert(1)); }",
    ] {
        assert_eq!(gated(&run(put, ""), "Sidecars.b"), Some(true), "{put}");
    }
    // a release write inside a macro HREL cannot parse is still a write ; a cfg(not(test)) one too
    for put in [
        "fn put(&self) { m!(=> self.b.borrow_mut().insert(1)); }",
        "#[cfg(not(test))] fn put(&self) { self.b.borrow_mut().insert(1); }",
        "#[cfg(any(test, feature = \"x\"))] fn put(&self) { self.b.borrow_mut().insert(1); }",
    ] {
        assert_eq!(gated(&run(put, ""), "Sidecars.b"), Some(false), "{put}");
    }
    // a release read makes b no member ; a read under the switch does not
    let o = run(
        "fn put(&self) { self.b.borrow_mut().insert(1); }",
        "let _ = sc.b.len();",
    );
    assert!(!o.member.contains_key("Sidecars.b"));
    let o = run(
        "fn put(&self) { self.b.borrow_mut().insert(1); }",
        "if cfg!(debug_assertions) { let _ = sc.b.len(); } #[cfg(test)] let _ = &sc.b;",
    );
    assert_eq!(gated(&o, "Sidecars.b"), Some(false));
    // NB-S2-3: a gated drain that reads its record in a method of its own: the record is the drain's all the same
    let by_helper = |put: &str| {
        let l = lib(put).replace(
            "return self.dlog.v.len() as u32 + self.dn;",
            "return self.d_inner();",
        );
        let l = l.replace(
            "fn d_drain(&self)",
            "fn d_inner(&self) -> u32 { self.dlog.v.len() as u32 + self.dn } fn d_drain(&self)",
        );
        let elab = vec![
            ("tables.rs".to_string(), tables.to_string()),
            ("lib.rs".to_string(), l),
            ("api.rs".to_string(), api.to_string()),
        ];
        hrel_analyze(&elab, &[])
    };
    let n = |o: &HrelOut, x: &str| o.rec_stores.get(x).map(|x| x.2.len());
    let o = by_helper("");
    assert_eq!((n(&o, "dlog"), n(&o, "dn")), (Some(0), Some(0)));
    let o = by_helper("fn put(&mut self) { self.dlog.v.push(1); self.dn += 1; }");
    assert_eq!(
        (n(&o, "dlog"), n(&o, "dn")),
        (Some(1), Some(1)),
        "a release write of a record the drain reads through its helper"
    );
    // NB-3: `#[path]` names the file a switched-off module is ; the same file named in every profile is compiled
    for (decl, want) in [
        (
            "#[cfg(debug_assertions)] #[path = \"put_dbg.rs\"] mod w;",
            true,
        ),
        (
            "#[cfg(debug_assertions)] #[path = \"x/../put_dbg.rs\"] mod w;",
            true,
        ),
        ("#[path = \"put_dbg.rs\"] mod w;", false),
        ("#[cfg(debug_assertions)] mod w;", false),
    ] {
        let elab = vec![
            ("tables.rs".to_string(), tables.to_string()),
            ("lib.rs".to_string(), format!("{}{decl}\n", lib(""))),
            ("api.rs".to_string(), api.to_string()),
            (
                "put_dbg.rs".to_string(),
                "impl Elaborator<'_> { fn put(&self) { self.b.borrow_mut().insert(1); } }"
                    .to_string(),
            ),
        ];
        let o = hrel_analyze(&elab, &[]);
        assert_eq!(gated(&o, "Sidecars.b"), Some(want), "{decl}");
    }
    // a Sidecars writable after its literal (a `let mut`, a `&mut Sidecars` parameter) fails
    for api2 in [
        api.replace("let sc = Sidecars", "let mut sc = Sidecars"),
        format!("{api}pub fn fill(sc: &mut Sidecars) {{ sc.a = 1; }}\n"),
    ] {
        let elab = vec![
            ("tables.rs".to_string(), tables.to_string()),
            ("lib.rs".to_string(), lib("")),
            ("api.rs".to_string(), api2.clone()),
        ];
        let o = hrel_analyze(&elab, &[]);
        assert!(
            o.msgs
                .iter()
                .any(|m| m.contains("writable after its literal")),
            "{api2}: {:?}",
            o.msgs
        );
    }
}

// =====================================================================================
// HMINT: every key mint goes through the frame record's wrapper (Q-NAMERES S4.4a ; plan pass 4,
// E6: PLAN 3.3's "a pin keeps new_key's callers = the wrapper (and the PROBE form)")
// Spellings HMINT reads (each planted, PLAN-s4 sec 7 / sec 9): a method call `x.new_key(..)` /
// `x.new_key_of_rtn(..)` ; a path call whose last segment is one of them (`Scopes::new_key(&self.lex,
// ..)`) ; either name in the tokens of a macro the walk cannot parse (a `macro_rules` body included:
// a direct mint, no constructor read, so it fails) ; the constructor as the last argument's
// `Decl::<ctor>(..)`. NOT-PROMISED: a mint inside lexscope/ (HT-SURF's BODY rows see a new lexscope
// fn) ; a mint through a fn value (`let f = Scopes::new_key ; f(..)`) ; a trait method of another
// name that mints. The failing side (refused): a Decl held in a local, built by a helper, a
// closure, or a constructor spelled with `Self { .. }`.
// =====================================================================================

#[derive(Clone, Debug)]
struct HmintCall {
    file: String,
    func: String,
    method: String,
    gated: bool,
    ctor: Option<String>,
}

/// The `Decl` constructor of a mint's last argument (`&Decl::<ctor>(..)`), None for any other.
fn hmint_ctor(args: &syn::punctuated::Punctuated<syn::Expr, syn::Token![,]>) -> Option<String> {
    args.last().and_then(|a| match hrel_strip(a) {
        syn::Expr::Call(c) => match &*c.func {
            syn::Expr::Path(p) if p.path.segments.len() >= 2 => {
                let n = p.path.segments.len();
                (p.path.segments[n - 2].ident == "Decl")
                    .then(|| p.path.segments[n - 1].ident.to_string())
            }
            _ => None,
        },
        _ => None,
    })
}

/// A path call's callee when its last segment is `new_key` / `new_key_of_rtn`.
fn hmint_path_mint(f: &syn::Expr) -> Option<String> {
    match f {
        syn::Expr::Path(p) => p
            .path
            .segments
            .last()
            .map(|l| l.ident.to_string())
            .filter(|l| l == "new_key" || l == "new_key_of_rtn"),
        _ => None,
    }
}

/// The direct `Scopes::new_key` / `new_key_of_rtn` calls outside lexscope (production, release),
/// each with an inline `Decl` constructor of a kind the frame record does not keep:
/// (file, fn, constructor) -> count. A new one fails until it is read and entered here.
fn hmint_direct() -> Vec<(String, usize)> {
    esc_keyed("HMINT_DIRECT")
}

/// The `Decl` constructors whose `DeclId` the frame record does not keep, derived from
/// `lexscope/decl.rs`: the variants of `enum DeclId` that `DeclId::recorded`'s `matches!` does not
/// name, and the `impl Decl` fns whose `Decl { id: .. }` literal sets one of them.
fn hmint_unkept_ctors(
    elab: &[(String, String)],
) -> (std::collections::BTreeSet<String>, Vec<String>) {
    fn kept_of(ts: proc_macro2::TokenStream, out: &mut std::collections::BTreeSet<String>) {
        use proc_macro2::TokenTree;
        let toks: Vec<TokenTree> = ts.into_iter().collect();
        for (i, t) in toks.iter().enumerate() {
            match t {
                TokenTree::Group(g) => kept_of(g.stream(), out),
                TokenTree::Ident(id) if id == "DeclId" => {
                    if let (
                        Some(TokenTree::Punct(a)),
                        Some(TokenTree::Punct(b)),
                        Some(TokenTree::Ident(v)),
                    ) = (toks.get(i + 1), toks.get(i + 2), toks.get(i + 3))
                    {
                        if a.as_char() == ':' && b.as_char() == ':' {
                            out.insert(v.to_string());
                        }
                    }
                }
                _ => {}
            }
        }
    }
    struct IdOf(Option<String>);
    impl<'ast> Visit<'ast> for IdOf {
        fn visit_expr_struct(&mut self, s: &'ast syn::ExprStruct) {
            if s.path.segments.last().is_some_and(|x| x.ident == "Decl") {
                for f in &s.fields {
                    if matches!(&f.member, syn::Member::Named(m) if m == "id") {
                        let p = match hrel_strip(&f.expr) {
                            syn::Expr::Path(p) => Some(&p.path),
                            syn::Expr::Call(c) => match &*c.func {
                                syn::Expr::Path(p) => Some(&p.path),
                                _ => None,
                            },
                            _ => None,
                        };
                        self.0 = p
                            .and_then(|p| p.segments.last())
                            .map(|s| s.ident.to_string());
                    }
                }
            }
            syn::visit::visit_expr_struct(self, s);
        }
    }
    let mut msgs = Vec::new();
    let Some((_, text)) = elab.iter().find(|x| x.0 == "lexscope/decl.rs") else {
        return (
            Default::default(),
            vec!["HMINT: no lexscope/decl.rs".to_string()],
        );
    };
    let f = syn::parse_file(text).expect("parse lexscope/decl.rs");
    let mut variants = std::collections::BTreeSet::new();
    let mut kept = std::collections::BTreeSet::new();
    let mut ctors: BTreeMap<String, String> = BTreeMap::new();
    for item in &f.items {
        match item {
            syn::Item::Enum(e) if e.ident == "DeclId" => {
                variants.extend(e.variants.iter().map(|v| v.ident.to_string()));
            }
            syn::Item::Impl(im) => {
                let me = match &*im.self_ty {
                    syn::Type::Path(p) => p
                        .path
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                for ii in &im.items {
                    let syn::ImplItem::Fn(func) = ii else {
                        continue;
                    };
                    if me == "DeclId" && func.sig.ident == "recorded" {
                        for st in &func.block.stmts {
                            if let syn::Stmt::Expr(syn::Expr::Macro(m), _) = st {
                                kept_of(m.mac.tokens.clone(), &mut kept);
                            }
                        }
                    }
                    if me == "Decl" {
                        let mut v = IdOf(None);
                        v.visit_block(&func.block);
                        if let Some(id) = v.0 {
                            ctors.insert(func.sig.ident.to_string(), id);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if variants.is_empty() || kept.is_empty() || ctors.is_empty() {
        msgs.push(format!(
            "HMINT: lexscope/decl.rs read no DeclId ({variants:?}), no recorded() ({kept:?}) or no constructor ({ctors:?})"
        ));
    }
    let unkept = ctors
        .into_iter()
        .filter(|(_, id)| variants.contains(id) && !kept.contains(id))
        .map(|(c, _)| c)
        .collect();
    (unkept, msgs)
}

/// The direct mints by (file, fn, constructor), the wrapper's calls, and every other direct mint.
fn hmint_census(
    calls: &[HmintCall],
    unkept: &std::collections::BTreeSet<String>,
) -> (BTreeMap<String, usize>, usize, Vec<String>) {
    let mut got: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrapper = 0;
    let mut bad = Vec::new();
    for c in calls {
        if c.file.starts_with("lexscope/") || c.gated {
            continue;
        }
        if c.file == "frame_dual.rs" && (c.func == "mint_key" || c.func == "mint_key_of_rtn") {
            wrapper += 1;
            continue;
        }
        match &c.ctor {
            Some(k) if unkept.contains(k) => *got.entry(format!("{}\t{}\t{k}", c.file, c.func)).or_default() += 1,
            k => bad.push(format!(
                "HMINT {} {}: `{}(.., &Decl::{}(..))` mints a key the frame record does not see -- call mint_key / \
                 mint_key_of_rtn (or pass a Decl kind the record does not keep)",
                c.file,
                c.func,
                c.method,
                k.as_deref().unwrap_or("?")
            )),
        }
    }
    (got, wrapper, bad)
}

#[test]
fn hmint_every_mint_goes_through_the_wrapper() {
    let elab = hrel_read_src("elaborate");
    let (unkept, mut msgs) = hmint_unkept_ctors(&elab);
    let w = hrel_walk(&elab, "", &BTreeMap::new());
    let (got, wrapper, bad) = hmint_census(&w.calls, &unkept);
    msgs.extend(bad);
    if wrapper != 2 {
        msgs.push(format!(
            "HMINT: the wrapper's calls {wrapper}, want 2 (mint_key, mint_key_of_rtn)"
        ));
    }
    let mut lines: Vec<String> = msgs.iter().map(|m| esc_code("HMINT", m)).collect();
    lines.extend(esc_table(
        "HMINT_DIRECT",
        "HMINT_DIRECT",
        &got,
        &hmint_direct(),
        &esc_at_fn,
        &|c| vec![("CALL".to_string(), c.get(2).unwrap_or(&"").to_string())],
    ));
    println!(
        "HMINT unkept constructors {unkept:?} ; direct mints {} ; wrapper calls {wrapper}",
        got.values().sum::<usize>()
    );
    esc_finish("HMINT", &lines);
}

#[test]
fn hmint_negative_control() {
    let decl = "pub(crate) enum DeclId { Decl(u32), Probe, Alias }\n\
                impl DeclId { pub(crate) fn recorded(self) -> bool { matches!(self, DeclId::Decl(_)) } }\n\
                impl<'a> Decl<'a> {\n\
                pub(crate) fn of(i: &'a Ident) -> Self { Decl { id: DeclId::Decl(i.id), local: &i.name } }\n\
                pub(crate) fn probe(l: &'a str) -> Self { Decl { id: DeclId::Probe, local: l } }\n\
                }\n";
    let wrap = "impl Elaborator<'_> { fn mint_key(&self, d: &Decl) -> NewKey { self.lex.new_key(d) } \
                fn mint_key_of_rtn(&self, r: &RtnKey, d: &Decl) -> NewKey { self.lex.new_key_of_rtn(r, d) } }";
    let run = |body: &str| {
        let elab = vec![
            ("lexscope/decl.rs".to_string(), decl.to_string()),
            (
                "lexscope/mod.rs".to_string(),
                "impl Scopes { fn k(&self) { self.new_key(&Decl::of(i)); } }".to_string(),
            ),
            ("frame_dual.rs".to_string(), wrap.to_string()),
            (
                "net.rs".to_string(),
                format!("impl Elaborator<'_> {{ fn put(&self) {{ {body} }} }}"),
            ),
        ];
        let (u, m) = hmint_unkept_ctors(&elab);
        assert!(m.is_empty(), "{m:?}");
        assert_eq!(
            u.iter().cloned().collect::<Vec<_>>(),
            vec!["probe".to_string()]
        );
        let w = hrel_walk(&elab, "", &BTreeMap::new());
        hmint_census(&w.calls, &u)
    };
    let (_, wrapper, bad) = run("let k = self.mint_key(&Decl::of(i));");
    assert_eq!((wrapper, bad.len()), (2, 0), "{bad:?}");
    // MB1 / MB2's shape: a declaration minted straight through Scopes::new_key
    let (_, _, bad) = run("let k = self.lex.new_key(&Decl::of(i));");
    assert_eq!(bad.len(), 1, "{bad:?}");
    let (_, _, bad) = run("let d = Decl::probe(n); let k = self.lex.new_key(&d);");
    assert_eq!(bad.len(), 1, "a Decl held in a local is not read: it fails");
    let (got, _, bad) = run("let k = self.lex.new_key(&Decl::probe(n));");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(got.get("net.rs\tput\tprobe"), Some(&1));
    let (_, _, bad) = run("#[cfg(debug_assertions)] let k = self.lex.new_key(&Decl::of(i));");
    assert!(bad.is_empty(), "a debug-only key text is no mint: {bad:?}");
    // premise3 M6: the mint as a path call ; with an unkept constructor it is a direct row
    let (_, _, bad) = run("let k = crate::lexscope::Scopes::new_key(&self.lex, &Decl::of(i));");
    assert_eq!(bad.len(), 1, "{bad:?}");
    let (got, _, bad) = run("let k = Scopes::new_key(&self.lex, &Decl::probe(n));");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(got.get("net.rs\tput\tprobe"), Some(&1));
    // premise3 M7: a macro_rules body that mints (the walk cannot parse it): a mint, no ctor read
    let (_, _, bad) = run(
        "macro_rules! p_mint { ($s:ident => $d:expr) => { $s.lex.new_key(&$d) }; } let k = p_mint!(self => Decl::of(i));",
    );
    assert_eq!(bad.len(), 1, "{bad:?}");
    // a parsed macro's mint is read once, by its expression
    let (_, _, bad) = run("let k = vec![self.lex.new_key(&Decl::of(i))];");
    assert_eq!(bad.len(), 1, "{bad:?}");
}

/// PIN1 INPUT (PLAN-pinform C2): the rule-input / ruled rows of `escatom_home.baseline` this commit changed (roles from tests/pinform/roles.tsv),
/// a section or file the parent lacks (PF_NEWSECTION / PF_NEWFILE, RULED) and the fallback that reads it. No difference when
/// $PIN_OLD is unset.
#[test]
fn pin_inputs_escatom_home() {
    let mut lines = pinform::input_lines(
        "escatom_home",
        "escatom_home.baseline",
        "escatom_home",
        &root().join("crates/elaborate/src"),
    );
    lines.extend(pinform::newsection_fallback_lines(
        "escatom_home",
        "escatom_home.baseline",
        "escatom_home",
    ));
    assert!(
        lines.is_empty(),
        "pin_inputs escatom_home.baseline: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}

/// PLAN-pinform C5: escatom_home.tables (the pins moved out of this file's code) -- with $PIN_OLD set, the rows of its INPUT /
/// RULED sections this commit changed and a file or section the parent lacks (PF_NEWFILE / PF_NEWSECTION) ; none unset.
#[test]
fn pin_inputs_escatom_home_tables() {
    let mut lines = pinform::input_lines(
        "escatom_home",
        "escatom_home.tables",
        "escatom_home",
        &root().join("crates/elaborate/src"),
    );
    lines.extend(pinform::newsection_fallback_lines(
        "escatom_home",
        "escatom_home.tables",
        "escatom_home",
    ));
    assert!(
        lines.is_empty(),
        "pin_inputs escatom_home.tables: {} difference(s):\n{}",
        lines.len(),
        lines.join("\n")
    );
}
