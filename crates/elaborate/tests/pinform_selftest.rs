//! The selftest of `tests/pinform/mod.rs` (PLAN-pinform C1 PF-CORE ; owner R10-7): the neutral syn counter every home
//! test's PIN1 evidence comes from, pinned on fixture sources whose every count is read by hand.
//!
//! Oracle: syn 2.0.119 / proc-macro2 1.0.106 (the workspace's lockfile) parse the fixtures under
//! `tests/pinform/selftest_src` ; each expected count below is the hand count of that fixture's tokens in the counter's
//! documented positions (mod.rs header): CALL (a call, method call, macro, or `x(` inside macro / attribute tokens ; never
//! `x[` or `x {`), FIELD, PARAM (fn / closure parameter, struct field declaration), VALUE (a one-segment path as a value),
//! WORD (every identifier, macro and attribute tokens included), TYPE (a type path's last segment), ATTR (an attribute's
//! last segment), BODY (FNV-1a of syn's Debug: layout-free). A subject is found by scope_home's qual convention (nested fn
//! `outer::inner`, `#n` = the n-th of one key, a method by name or `Type::method`), or any named item.
//!
//! The fixture root is read at RUN time: `$ST_ROOT` when set, else `CARGO_MANIFEST_DIR/tests/pinform/selftest_src`
//! (premise round 1 B7: a compile-time `env!("ST_ROOT")` broke `cargo build --tests`).
mod pinform;

use std::path::{Path, PathBuf};

fn st_root() -> PathBuf {
    match std::env::var("ST_ROOT") {
        Ok(d) if !d.is_empty() => PathBuf::from(d),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pinform/selftest_src"),
    }
}

/// the count of `tok` at `pos` inside `item` of `file` ; None = the subject is absent
fn count(file: &str, item: Option<&str>, pos: &str, tok: &str) -> Option<usize> {
    pinform::subject_counts(&st_root(), file, item).map(|c| pinform::get(&c, pos, tok))
}

fn body(file: &str, item: &str) -> u64 {
    pinform::subject_counts(&st_root(), file, Some(item))
        .unwrap_or_else(|| panic!("{file}: no subject {item}"))
        .body
}

#[test]
fn counts() {
    let g = |item: Option<&str>, pos: &str, tok: &str| count("rtn.rs", item, pos, tok);
    assert_eq!(g(Some("get_unwalked"), "PARAM", "spelling"), Some(1));
    assert_eq!(g(Some("get_unwalked"), "CALL", "spelling"), Some(0));
    assert_eq!(g(Some("get_unwalked"), "VALUE", "spelling"), Some(2));
    assert_eq!(
        g(Some("idx"), "CALL", "spelling"),
        Some(0),
        "x[..] is no call"
    );
    assert_eq!(
        g(Some("real"), "CALL", "spelling"),
        Some(3),
        "method + UFCS + inside format!"
    );
    assert_eq!(
        g(Some("outer"), "CALL", "walk_key_net"),
        Some(1),
        "the nested fn's call is its own subject"
    );
    assert_eq!(g(Some("outer::inner"), "CALL", "walk_key_net"), Some(1));
    assert_eq!(
        g(Some("outer"), "PARAM", "spelling"),
        Some(1),
        "closure param"
    );
    assert_eq!(g(Some("outer"), "FIELD", "names"), Some(1));
    assert_eq!(g(Some("outer#2"), "CALL", "dup"), Some(1));
    assert_eq!(g(Some("outer#3"), "CALL", "dup"), None, "only two `outer`");
    assert_eq!(g(Some("RtnTable::real"), "CALL", "spelling"), Some(3));
    assert_eq!(g(Some("RtnKey"), "PARAM", "x"), Some(0));
    assert_eq!(g(Some("nope"), "CALL", "x"), None);
    assert_eq!(g(None, "CALL", "walk_key_net"), Some(2));
}

#[test]
fn items_and_attrs() {
    let g = |item: Option<&str>, pos: &str, tok: &str| count("items.rs", item, pos, tok);
    assert_eq!(
        g(Some("Want"), "WORD", "Spelt"),
        Some(1),
        "an enum is a subject"
    );
    assert_eq!(
        g(Some("Want"), "WORD", "Ord"),
        Some(1),
        "derive tokens are words"
    );
    assert_eq!(g(Some("Want"), "ATTR", "derive"), Some(1));
    assert_eq!(g(Some("Want"), "CALL", "Ord"), Some(0));
    assert_eq!(
        g(None, "WORD", "debug_assertions"),
        Some(2),
        "cfg tokens are words"
    );
    assert_eq!(
        g(None, "ATTR", "cfg"),
        Some(1),
        "`cfg!` is a macro, not an attribute"
    );
    assert_eq!(g(None, "CALL", "cfg"), Some(1));
    assert_eq!(
        g(Some("outer"), "CALL", "inner_call"),
        Some(0),
        "a nested fn's calls are its own"
    );
    assert_eq!(g(Some("outer::inner"), "CALL", "inner_call"), Some(1));
}

/// every POS on one method (pos.rs `Row::shapes`), and the shapes that are no call: `x[`, `x {` (in the syntax and inside
/// macro tokens), a called path is no VALUE, a two-segment path is no VALUE
#[test]
fn every_pos() {
    for item in ["shapes", "Row::shapes"] {
        let g = |pos: &str, tok: &str| count("pos.rs", Some(item), pos, tok).unwrap();
        assert_eq!(
            g("CALL", "clone"),
            2,
            "{item}: method calls, one in a closure"
        );
        assert_eq!(g("CALL", "to_string"), 1, "{item}: `x(` inside vec! tokens");
        assert_eq!(g("CALL", "lookup"), 1, "{item}: `x(` inside format! tokens");
        assert_eq!(g("CALL", "vec"), 1, "{item}: a macro");
        assert_eq!(g("CALL", "format"), 1);
        assert_eq!(g("CALL", "Some"), 1);
        assert_eq!(g("CALL", "width_of"), 1);
        assert_eq!(
            g("CALL", "iter") + g("CALL", "map") + g("CALL", "collect"),
            3
        );
        assert_eq!(
            g("CALL", "Row"),
            0,
            "{item}: `Row {{` is no call, in the syntax or in vec! tokens"
        );
        assert_eq!(
            g("CALL", "rows"),
            0,
            "{item}: `rows[` is no call, in the syntax or in format! tokens"
        );
        assert_eq!(
            g("FIELD", "name"),
            1,
            "{item}: `rows[0].name` ; a struct literal's `name:` is no access"
        );
        assert_eq!(
            g("FIELD", "width"),
            1,
            "{item}: `self.width` ; format! tokens hold no FIELD"
        );
        assert_eq!(g("PARAM", "rows"), 1);
        assert_eq!(g("PARAM", "key"), 1);
        assert_eq!(g("PARAM", "r"), 1, "{item}: a closure parameter");
        assert_eq!(g("VALUE", "rows"), 2);
        assert_eq!(
            g("VALUE", "first"),
            1,
            "{item}: a struct literal's field value"
        );
        assert_eq!(g("VALUE", "made"), 1);
        assert_eq!(g("VALUE", "key"), 0, "{item}: inside macro tokens only");
        assert_eq!(g("VALUE", "width_of"), 0, "{item}: called, not a value");
        assert_eq!(
            g("VALUE", "helper"),
            0,
            "{item}: `Self::helper` has two segments"
        );
        assert_eq!(g("WORD", "helper"), 1);
        assert_eq!(
            g("WORD", "Row"),
            4,
            "{item}: 2 types + the literal + the vec! token"
        );
        assert_eq!(
            g("WORD", "key"),
            3,
            "{item}: the parameter + 2 macro tokens"
        );
        assert_eq!(g("TYPE", "Row"), 2);
        assert_eq!(g("TYPE", "Vec"), 1);
        assert_eq!(g("TYPE", "str"), 1);
        assert_eq!(g("TYPE", "Option"), 1);
        assert_eq!(g("TYPE", "u32"), 1);
        assert_eq!(g("ATTR", "inline"), 0, "{item}: another fn's attribute");
    }
    // a fn subject counts its signature and body: its own outer attributes are not inside it
    assert_eq!(count("pos.rs", Some("width_of"), "ATTR", "inline"), Some(0));
    assert_eq!(count("pos.rs", Some("width_of"), "FIELD", "width"), Some(1));
    assert_eq!(
        count("pos.rs", Some("Row"), "PARAM", "width"),
        Some(1),
        "a struct field declaration"
    );
    assert_eq!(count("pos.rs", Some("Row"), "TYPE", "String"), Some(1));
    let f = |pos: &str, tok: &str| count("pos.rs", None, pos, tok).unwrap();
    assert_eq!(f("ATTR", "inline"), 1);
    assert_eq!(f("ATTR", "cfg_attr"), 1);
    assert_eq!(f("WORD", "dead_code"), 1, "attribute tokens are words");
    assert_eq!(f("CALL", "allow"), 1, "`x(` inside attribute tokens");
    assert_eq!(f("PARAM", "width"), 1);
    assert_eq!(f("FIELD", "width"), 2);
}

/// a trait, a trait method (by name and as `Trait::method`), a const, a static, a type alias, a union, a macro_rules! and
/// two same-named methods of two impls (`Type::method` and `#n` tell them apart: premise round 1 B2)
#[test]
fn item_subjects() {
    let g = |item: &str, pos: &str, tok: &str| count("subjects.rs", Some(item), pos, tok);
    assert_eq!(
        g("Walker", "CALL", "step"),
        Some(1),
        "a trait: its default bodies"
    );
    assert_eq!(g("walk", "CALL", "step"), Some(1));
    assert_eq!(g("Walker::walk", "CALL", "step"), Some(1));
    assert_eq!(
        g("Walker::name", "CALL", "step"),
        Some(0),
        "a method with no default is present"
    );
    assert_eq!(g("Walker::name", "TYPE", "str"), Some(1));
    assert_eq!(g("NAMES", "TYPE", "str"), Some(1), "a const");
    assert_eq!(g("NAMES", "WORD", "NAMES"), Some(1));
    assert_eq!(g("LIMIT", "TYPE", "u32"), Some(1), "a static");
    assert_eq!(
        g("Map", "TYPE", "BTreeMap"),
        Some(1),
        "a type alias: the last segment"
    );
    assert_eq!(g("Map", "TYPE", "collections"), Some(0));
    assert_eq!(g("Map", "WORD", "collections"), Some(1));
    assert_eq!(g("Map", "TYPE", "String"), Some(1));
    assert_eq!(g("Bits", "PARAM", "b"), Some(1), "a union");
    assert_eq!(g("Bits", "TYPE", "f32"), Some(1));
    assert_eq!(g("twice", "CALL", "macro_rules"), Some(1), "a macro_rules!");
    assert_eq!(g("twice", "WORD", "e"), Some(3), "its tokens are words");
    assert_eq!(g("twice", "CALL", "e"), Some(0));
    assert_eq!(g("new", "CALL", "make_a"), Some(1), "the first `new`");
    assert_eq!(g("new", "CALL", "make_b"), Some(0));
    assert_eq!(g("new#2", "CALL", "make_b"), Some(1));
    assert_eq!(g("A::new", "CALL", "make_a"), Some(1));
    assert_eq!(g("A::new", "CALL", "make_b"), Some(0));
    assert_eq!(g("B::new", "CALL", "make_b"), Some(1));
    assert_eq!(g("B::new", "CALL", "make_a"), Some(0));
    assert_eq!(g("C::new", "CALL", "make_a"), None, "no impl C");
}

/// BODY is the syntax, not its layout: the same fn in one line, rustfmt'd with a comment, and after another fn hashes alike ;
/// one literal changed hashes otherwise
#[test]
fn body_is_layout_free() {
    let a = body("layout_a.rs", "pick");
    assert_eq!(
        a,
        body("layout_b.rs", "pick"),
        "layout, a comment and the fn's position are no syntax"
    );
    assert_ne!(a, body("layout_c.rs", "pick"), "`3` -> `4` is syntax");
    assert_ne!(a, body("layout_b.rs", "before"));
}

/// the crate subject `*` sums every file of the root
#[test]
fn crate_subject_sums_files() {
    let all = |pos: &str, tok: &str| count("*", None, pos, tok).unwrap();
    assert_eq!(all("CALL", "walk_key_net"), 2);
    assert_eq!(all("CALL", "clone"), 2);
    assert_eq!(all("ATTR", "cfg"), 1);
    assert_eq!(all("CALL", "pick"), 0);
    assert_eq!(
        all("PARAM", "rows"),
        4,
        "pos.rs 1 + layout_a / b / c 1 each"
    );
}

/// the form: 10 TAB-separated fields, tabs and newlines inside a field flattened ; a refusal is a CODE line whose rows are
/// `refused:<rule> (<why>)`
#[test]
fn line_form() {
    let l = pinform::line(
        "st",
        "H6",
        "TABLE",
        "NEW",
        "src:a.rs::f",
        "CALL:g=0->1",
        "-",
        "x\ty",
        "a.tables#H6:k",
    );
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 10, "{l}");
    assert_eq!(f[0], "PIN1");
    assert!(f[1].starts_with("st::"), "{l}");
    assert_eq!(
        f[2..].join("|"),
        "H6|TABLE|NEW|src:a.rs::f|CALL:g=0->1|-|x y|a.tables#H6:k"
    );
    let r = pinform::refused("st", "HKC", "the reader refuses 3 forms");
    let f: Vec<&str> = r.split('\t').collect();
    assert_eq!(f.len(), 10, "{r}");
    assert_eq!(
        f[2..].join("|"),
        "HKC|CODE|FAIL|-|-|-|-|refused:HKC (the reader refuses 3 forms)"
    );
}
