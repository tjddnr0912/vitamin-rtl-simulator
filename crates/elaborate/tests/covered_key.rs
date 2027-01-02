//! What an open genvar covers, table by table (IEEE 1800-2017 27.4, 23.9).
//!
//! A genvar stands at the key `<instance>.<name>` while its loop is open. A constant function of the
//! module that reads `<name>` means what stood there before, and finds it under the covered key
//! (`NewKey::covered`): `open_genvar` moves it there, `close_genvar` takes it away. A table that is
//! forgotten there loses a fact without a message: an array constant without its element type gives a
//! part select no width, and the value is not cut.
//!
//! So EVERY table of the elaborator whose keys are names of a scope (`Keyed`, `KeyedSet`) has a row
//! here: it is moved, and the calls that move it are named, or a constant function cannot reach it by
//! a name it reads, and the reason is named. A new table without a row fails.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// (table, the call in `take_const_at`, the call in `put_const_at`), in bound/undo.rs.
const CONSTANT: &[(&str, &str, &str)] = &[
    (
        "params",
        "self.params.w().remove_new(",
        "self.params.w().insert_new(",
    ),
    (
        "param_range",
        "self.param_range.w().remove_new(",
        "self.param_range.w().insert_new(",
    ),
    (
        "hier_param_range",
        "self.hier_param_range.w().remove_new(",
        "self.hier_param_range.w().insert_new(",
    ),
    ("param_meta", "self.clear_meta(", "self.set_meta("),
    (
        "real_param_val",
        "self.clear_real(",
        "self.real_param_val.w().insert_new(",
    ),
    (
        "str_param_raw",
        "self.str_param_raw.w().remove_new(",
        "self.set_str(",
    ),
    (
        "wide_param_bits",
        "self.clear_wide_raw(",
        "self.set_wide_raw(",
    ),
    (
        "array_const_vals",
        "self.array_const_vals.remove_new(",
        "self.array_const_vals.insert_new(",
    ),
    (
        "array_const_meta",
        "self.array_const_meta.remove_new(",
        "self.array_const_meta.insert_new(",
    ),
    (
        "param_type_guessed",
        "self.param_type_guessed.w().remove_new(",
        "self.mark_guessed(",
    ),
];

/// A table that holds no genvar: what it has at the key stays there, and is copied.
const COPIED: &[&str] = &["symbols", "pkg_var_aliases"];

/// A table that a constant function reaches by no name it reads, and why.
const NOT_REACHED: &[(&str, &str)] = &[
    (
        "array_param_overrides",
        "read at the key a parameter is declared at, by its declaration",
    ),
    (
        "cover_insts",
        "the methods of a coverpoint: a constant function calls none",
    ),
    (
        "cross_insts",
        "the methods of a cross: a constant function calls none",
    ),
    (
        "enum_label_prepass",
        "read while the labels of a scope are declared",
    ),
    (
        "enum_label_types",
        "an enum's methods, asked after the instances: a constant function calls none",
    ),
    (
        "fixed_string_dyn_key",
        "an array of strings: refused in a constant function, with nothing hidden too",
    ),
    (
        "frame_nonhoistable",
        "read while a frame's static initial values are placed",
    ),
    (
        "gen_loop_labels",
        "the label of a generate loop: a hierarchical name, which 13.4.3 forbids",
    ),
    (
        "gen_singleton_labels",
        "the label of a generate block: a hierarchical name, which 13.4.3 forbids",
    ),
    (
        "genvar_decls",
        "says that the name is a genvar: that is the genvar's fact, not the covered name's",
    ),
    ("hier_funcs", "a hierarchical name, which 13.4.3 forbids"),
    ("hier_params", "a hierarchical name, which 13.4.3 forbids"),
    ("hier_tasks", "a hierarchical name, which 13.4.3 forbids"),
    (
        "hoisted_block_local",
        "the local of a procedural block: its key is a block's, where no genvar stands",
    ),
    (
        "iface_insts",
        "an interface: reached by a hierarchical name, which 13.4.3 forbids",
    ),
    (
        "implicit_nets",
        "read while the nets of a scope are declared",
    ),
    (
        "modport_readonly",
        "a write through a modport: a constant function makes none",
    ),
    (
        "string_array_elems",
        "an array of strings: refused in a constant function, with nothing hidden too",
    ),
    (
        "vif_handles",
        "the assignment of a virtual interface: a constant function makes none",
    ),
];

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn stream(path: &Path) -> TokenStream {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.parse()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("a source folder")
        .map(|e| e.expect("an entry").path())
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

/// The tokens of `ts` without a space between them ; comments are no tokens.
fn tight(ts: TokenStream) -> String {
    ts.to_string().split_whitespace().collect()
}

/// `keyword name .. { body }` anywhere in `ts`: the body of each, by name.
fn bodies(ts: TokenStream, keyword: &str, out: &mut Vec<(String, TokenStream)>) {
    let t: Vec<TokenTree> = ts.into_iter().collect();
    for (i, tree) in t.iter().enumerate() {
        if let TokenTree::Group(g) = tree {
            bodies(g.stream(), keyword, out);
        }
        let (TokenTree::Ident(k), Some(TokenTree::Ident(name))) = (tree, t.get(i + 1)) else {
            continue;
        };
        if k != keyword {
            continue;
        }
        for rest in &t[i + 2..] {
            match rest {
                TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {
                    out.push((name.to_string(), g.stream()));
                    break;
                }
                TokenTree::Punct(p) if p.as_char() == ';' => break,
                _ => {}
            }
        }
    }
}

/// The names of the fields of a struct's body whose type is a table keyed by the names of a scope.
fn keyed_fields(body: TokenStream) -> Vec<String> {
    const TABLES: [&str; 4] = ["Keyed", "KeyedSet", "ExplicitImports", "WildcardOrigins"];
    let (mut out, mut depth) = (Vec::new(), 0i32);
    let (mut last, mut field) = (String::new(), None::<String>);
    for tree in body {
        match &tree {
            TokenTree::Punct(p) => match p.as_char() {
                '<' => depth += 1,
                '>' => depth -= 1,
                ':' if field.is_none() => field = Some(last.clone()),
                ',' if depth == 0 => field = None,
                _ => {}
            },
            TokenTree::Ident(i) => {
                last = i.to_string();
                if let Some(f) = field.as_ref().filter(|_| TABLES.contains(&last.as_str())) {
                    out.push(f.clone());
                }
            }
            _ => {}
        }
    }
    out
}

fn fn_body(file: &str, name: &str) -> String {
    let mut all = Vec::new();
    bodies(stream(&src().join(file)), "fn", &mut all);
    let mut found = all.into_iter().filter(|(n, _)| n == name);
    let (_, body) = found
        .next()
        .unwrap_or_else(|| panic!("{file}: no fn {name}"));
    assert!(found.next().is_none(), "{file}: two fns {name}");
    tight(body)
}

#[test]
fn every_keyed_table_is_moved_or_out_of_reach() {
    let mut files = Vec::new();
    rs_files(&src(), &mut files);
    let mut have: BTreeMap<String, String> = BTreeMap::new();
    for f in &files {
        let mut structs = Vec::new();
        bodies(stream(f), "struct", &mut structs);
        for (owner, body) in structs {
            for field in keyed_fields(body) {
                assert_eq!(
                    owner,
                    "Elaborator",
                    "{}: `{owner}.{field}` is a table keyed by the names of a scope outside the \
                     elaborator: this test does not see what an open genvar does to it",
                    f.display()
                );
                have.insert(field, owner.clone());
            }
        }
    }
    let mut rows: BTreeSet<String> = BTreeSet::new();
    let named = (CONSTANT.iter().map(|r| r.0))
        .chain(COPIED.iter().copied())
        .chain(NOT_REACHED.iter().map(|r| r.0));
    for name in named {
        assert!(rows.insert(name.to_string()), "two rows for `{name}`");
    }
    let have: BTreeSet<String> = have.into_keys().collect();
    assert_eq!(
        have, rows,
        "left: the tables of the source, right: the rows of this test. A table that is new: can a \
         constant function of a module reach it by a name it reads, while a genvar of that name is \
         open? Then `ConstAt` (bound/undo.rs) or `open_genvar` moves it. If not, say why not."
    );
}

#[test]
fn each_moved_table_is_taken_and_put() {
    let take = fn_body("bound/undo.rs", "take_const_at");
    let put = fn_body("bound/undo.rs", "put_const_at");
    for (table, taken, given) in CONSTANT {
        assert_eq!(take.matches(taken).count(), 1, "`{table}` in take_const_at");
        assert_eq!(put.matches(given).count(), 1, "`{table}` in put_const_at");
    }
    let open = fn_body("frames_reserve.rs", "open_genvar");
    let close = fn_body("frames_reserve.rs", "close_genvar");
    assert!(open.contains("self.put_const_at(&covered,"), "{open}");
    assert!(close.contains("self.take_const_at(&covered)"), "{close}");
    for table in COPIED {
        let (w, r) = (
            format!("self.{table}.insert_new(covered"),
            format!("self.{table}.remove_new(&covered)"),
        );
        assert!(open.contains(&w), "`{table}` in open_genvar");
        assert!(close.contains(&r), "`{table}` in close_genvar");
    }
}
