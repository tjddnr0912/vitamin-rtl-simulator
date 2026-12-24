//! Q-NAMERES S1, the home test of the identifier occurrence id (`hdl_ast::UseId`,
//! `Ident::id`, `hdl_ast::number`). No tool oracle: the id is vita-internal ; the rules it
//! must keep are the ones that make it invisible (owner R8-3 (a): off the wire, out of the
//! schema shape, out of every compare) plus what the binder needs (total, unique, stable
//! under clone).
//!
//! - U1 `==` and `Debug` ignore the id: two `Ident`s that differ only in `id` are equal and
//!   print the same text, the derived text `Ident { name: .., span: .. }` ; name and span
//!   still decide `==`. Checked by `check_eq` / `check_debug`, each with planted mutants
//!   that must fail (a compare that reads the id, a compare that drops the span, a Debug
//!   that prints the id).
//! - U2 numbering (`number_walk`) is total, dense and unique on a hand-built unit: the ids
//!   are exactly `0..n` in walk order, `n` is the count of `Ident`s the unit holds, a clone
//!   keeps every id, and the numbered unit is `==` and serializes byte-equal to the
//!   unnumbered one (postcard: the id is `skip`) ; a round trip reads every id back
//!   UNNUMBERED (no `Default` makes a valid-looking id).
//! - U3 coverage, by `syn` over `src/lib.rs` (+ `src/number.rs`'s hand impls): every type
//!   that holds an `Ident` (transitively, through `Vec` / `Option` / `Box` / tuples /
//!   `BTreeMap` values) derives `UseWalk` or has a hand `impl UseWalk`, and every field
//!   holding one is a container the walk descends (no array, no 5+-tuple, no other
//!   generic). The derive's autoref dispatch SKIPS a field whose type lacks `UseWalk`
//!   silently, so this is what sees a holder that lost its derive (planted: `ModportDecl`
//!   without `UseWalk` must fail). The population count (walk count == serde `Ident` count
//!   over parsed designs) is `cli/tests/nameres_s1.rs`.
//!
//! The schema shape (the id leaves it) is `tests/schema_hash.rs`'s golden, unchanged by S1.

use hdl_ast::number::{number_walk, UseWalk};
use hdl_ast::*;
use std::collections::{BTreeMap, BTreeSet};

fn sp(lo: u32, hi: u32) -> Span {
    Span::new(lo, hi)
}

fn with_id(name: &str, span: Span, id: UseId) -> Ident {
    let mut i = Ident::new(name.to_string(), span);
    i.id = id;
    i
}

// ---------------------------------------------------------------------------------------
// U1

/// The violations of U1's `==` half by `eq` (empty: `eq` ignores the id and reads name +
/// span).
fn check_eq(eq: fn(&Ident, &Ident) -> bool) -> Vec<String> {
    let mut v = Vec::new();
    let ids = [
        UseId::UNNUMBERED,
        UseId::FORGED,
        UseId(0),
        UseId(1),
        UseId(41),
    ];
    for a in ids {
        for b in ids {
            let x = with_id("a", sp(3, 4), a);
            let y = with_id("a", sp(3, 4), b);
            if !eq(&x, &y) {
                v.push(format!("ids {a:?} / {b:?} made two equal Idents unequal"));
            }
        }
    }
    if eq(
        &with_id("a", sp(3, 4), UseId(1)),
        &with_id("b", sp(3, 4), UseId(1)),
    ) {
        v.push("a different name compared equal".to_string());
    }
    if eq(
        &with_id("a", sp(3, 4), UseId(1)),
        &with_id("a", sp(3, 5), UseId(1)),
    ) {
        v.push("a different span compared equal".to_string());
    }
    v
}

/// The violations of U1's `Debug` half by `dbg` (empty: the id is not printed and the text
/// is the derived one).
fn check_debug(dbg: fn(&Ident) -> String) -> Vec<String> {
    let mut v = Vec::new();
    let want = "Ident { name: \"a\", span: Span { lo: 3, hi: 4 } }";
    for id in [UseId::UNNUMBERED, UseId::FORGED, UseId(0), UseId(7)] {
        let got = dbg(&with_id("a", sp(3, 4), id));
        if got != want {
            v.push(format!("id {id:?} printed {got:?}, not {want:?}"));
        }
    }
    v
}

#[test]
fn u1_eq_and_debug_ignore_the_id() {
    assert_eq!(check_eq(|a, b| a == b), Vec::<String>::new());
    assert_eq!(check_debug(|a| format!("{a:?}")), Vec::<String>::new());
    // through a derived container too
    let x = HierPath {
        segments: vec![with_id("u", sp(0, 1), UseId(5))],
        span: sp(0, 1),
    };
    let y = HierPath {
        segments: vec![with_id("u", sp(0, 1), UseId::UNNUMBERED)],
        span: sp(0, 1),
    };
    assert_eq!(x, y);
    assert_eq!(format!("{x:?}"), format!("{y:?}"));
}

#[test]
fn u1_controls_planted_mutants_fail() {
    let reads_id: fn(&Ident, &Ident) -> bool =
        |a, b| a.name == b.name && a.span == b.span && a.id == b.id;
    let r = check_eq(reads_id);
    assert!(
        r.iter()
            .any(|m| m.contains("made two equal Idents unequal")),
        "a compare reading the id must fail U1: {r:?}"
    );
    let drops_span: fn(&Ident, &Ident) -> bool = |a, b| a.name == b.name;
    let r = check_eq(drops_span);
    assert!(
        r.iter().any(|m| m == "a different span compared equal"),
        "a compare dropping the span must fail U1: {r:?}"
    );
    let prints_id: fn(&Ident) -> String = |a| format!("{a:?} {:?}", a.id);
    let r = check_debug(prints_id);
    assert_eq!(r.len(), 4, "a Debug printing the id must fail U1: {r:?}");
}

// ---------------------------------------------------------------------------------------
// U2

/// A unit holding 15 `Ident`s, in walk (field) order: import `p`::`x` (2), bind target `t`
/// (1), checker `chk` (1), port `.a(b.c)` (`a`, `b`, `c` = 3), the instance `i1` (1), a
/// second import `q` (1), and module `m` (1) whose module-level `assert property (@(posedge
/// c1) pk::k |=> @(posedge c2) d)` holds the two boxed holders (`c1`, `pk`, `k`, `d`, `c2` =
/// 5): `PkgScoped.pkg` (`pk`, a `Box<Ident>`) and `ConcurrentAssert.consequent_clock`
/// (`c2`, an `Option<Box<Sensitivity>>`). A walk that skips either leaves its `Ident`
/// UNNUMBERED and the count at 14 (no parsed cell under P-COUNT holds a `|=>`, so this unit
/// is the consequent clock's only numbering observer).
fn unit15() -> SourceUnit {
    let id = |n: &str, lo: u32| Ident::new(n.to_string(), sp(lo, lo + 1));
    let conn = PortConn {
        name: id("a", 20),
        value: Some(Expr {
            kind: ExprKind::Ident(HierPath {
                segments: vec![id("b", 22), id("c", 24)],
                span: sp(22, 25),
            }),
            span: sp(22, 25),
        }),
        span: sp(19, 26),
        implicit_name: false,
    };
    let inst = ModuleInstance {
        module_name: id("chk", 12),
        param_overrides: Vec::new(),
        instances: vec![InstanceItem {
            name: id("i1", 16),
            unpacked: Vec::new(),
            conns: PortConnList::Named(vec![conn], false),
            span: sp(16, 27),
        }],
        span: sp(12, 28),
    };
    let name = |n: &str, lo: u32| Expr {
        kind: ExprKind::Ident(HierPath {
            segments: vec![id(n, lo)],
            span: sp(lo, lo + 1),
        }),
        span: sp(lo, lo + 1),
    };
    let posedge = |n: &str, lo: u32| {
        Sensitivity::List(vec![EventExpr {
            edge: Edge::Posedge,
            expr: name(n, lo),
            iff: None,
            span: sp(lo - 2, lo + 1),
        }])
    };
    let sva = Stmt::ConcurrentAssert {
        clock: posedge("c1", 50),
        disable_iff: None,
        antecedent: Sequence::Boolean(Expr {
            kind: ExprKind::PkgScoped {
                pkg: Box::new(id("pk", 53)),
                name: id("k", 56),
            },
            span: sp(53, 57),
        }),
        implication_kind: ImplicationKind::NonOverlap,
        consequent: Sequence::Boolean(name("d", 66)),
        consequent_clock: Some(Box::new(posedge("c2", 62))),
        pass: None,
        fail: None,
        prop_expr: None,
        local_vars: Vec::new(),
        span: sp(40, 68),
    };
    let m = ModuleDecl {
        is_macromodule: false,
        name: id("m", 36),
        params: Vec::new(),
        ports: PortList::None,
        body: vec![ModuleItem::Proc(ProceduralBlock {
            kind: ProcKind::Initial,
            sensitivity: None,
            body: Box::new(sva),
            span: sp(40, 68),
        })],
        span: sp(34, 70),
        nettype_none: false,
    };
    SourceUnit {
        items: vec![
            TopItem::Import(ImportDecl {
                pkg: id("p", 0),
                item: Some(id("x", 3)),
                span: sp(0, 5),
            }),
            TopItem::Bind(BindDecl {
                target: id("t", 8),
                inst,
                span: sp(6, 29),
            }),
            TopItem::Import(ImportDecl {
                pkg: id("q", 30),
                item: None,
                span: sp(30, 33),
            }),
            TopItem::Module(m),
        ],
        span: sp(0, 70),
    }
}

/// (name, id) of every `Ident` of `u`, in walk order.
fn ids_of(u: &mut SourceUnit) -> Vec<(String, UseId)> {
    let mut v = Vec::new();
    u.walk_ids(&mut |i: &mut Ident| v.push((i.name.clone(), i.id)));
    v
}

#[test]
fn u2_numbering_is_total_dense_unique_and_clone_stable() {
    let plain = unit15();
    let mut u = plain.clone();
    let before = ids_of(&mut u);
    assert!(before.iter().all(|(_, id)| *id == UseId::UNNUMBERED));
    let n = number_walk(&mut u).uses;
    assert_eq!(n, 15);
    let after = ids_of(&mut u);
    let names: Vec<&str> = after.iter().map(|(s, _)| s.as_str()).collect();
    assert_eq!(
        names,
        ["p", "x", "t", "chk", "i1", "a", "b", "c", "q", "m", "c1", "pk", "k", "d", "c2"]
    );
    let got: Vec<u32> = after.iter().map(|(_, id)| id.0).collect();
    assert_eq!(got, (0..15).collect::<Vec<u32>>(), "dense, in walk order");
    assert!(after.iter().all(|(_, id)| id.is_numbered()));
    let uniq: BTreeSet<u32> = got.iter().copied().collect();
    assert_eq!(uniq.len(), 15);
    // clone-stable
    let mut c = u.clone();
    assert_eq!(ids_of(&mut c), after);
    // invisible: ==, Debug and the wire
    assert_eq!(u, plain);
    assert_eq!(format!("{u:?}"), format!("{plain:?}"));
    let wire_n = postcard::to_allocvec(&u).unwrap();
    let wire_p = postcard::to_allocvec(&plain).unwrap();
    assert_eq!(wire_n, wire_p, "the id is not on the wire");
    let mut back: SourceUnit = postcard::from_bytes(&wire_n).unwrap();
    assert!(ids_of(&mut back)
        .iter()
        .all(|(_, id)| *id == UseId::UNNUMBERED));
    // numbering twice gives the same ids
    let mut again = u.clone();
    assert_eq!(number_walk(&mut again).uses, 15);
    assert_eq!(ids_of(&mut again), after);
}

#[test]
fn u2_sentinels() {
    assert!(!UseId::UNNUMBERED.is_numbered());
    assert!(!UseId::FORGED.is_numbered());
    assert!(UseId(0).is_numbered());
    assert!(UseId(u32::MAX - 2).is_numbered());
    assert_eq!(UseId::unnumbered(), UseId::UNNUMBERED);
    assert_eq!(Ident::new("a".into(), sp(0, 1)).id, UseId::UNNUMBERED);
    assert_eq!(Ident::forged("a".into(), sp(0, 1)).id, UseId::FORGED);
}

// ---------------------------------------------------------------------------------------
// U3

const LEAVES: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "bool", "char", "String",
];
const CONTAINERS: &[&str] = &["Vec", "Option", "Box"];

/// Every type name a field type spells (path segments' last names, generics included).
fn names_in(t: &syn::Type, out: &mut Vec<String>) {
    match t {
        syn::Type::Path(p) => {
            if let Some(s) = p.path.segments.last() {
                out.push(s.ident.to_string());
                if let syn::PathArguments::AngleBracketed(a) = &s.arguments {
                    for g in &a.args {
                        if let syn::GenericArgument::Type(t) = g {
                            names_in(t, out);
                        }
                    }
                }
            }
        }
        syn::Type::Tuple(tt) => tt.elems.iter().for_each(|e| names_in(e, out)),
        syn::Type::Array(a) => {
            out.push("[array]".to_string());
            names_in(&a.elem, out)
        }
        syn::Type::Reference(r) => names_in(&r.elem, out),
        syn::Type::Paren(p) => names_in(&p.elem, out),
        _ => out.push("[other]".to_string()),
    }
}

/// Whether the walk descends a field of type `t` to every `Ident` it holds: `ok` (a type
/// that implements `UseWalk`: a holder, an identifier-free type that derives it, a leaf),
/// or a `Vec` / `Option` / `Box` / `BTreeMap` (value) / 2..4-tuple of such. A tuple with
/// one part off `ok` has no `UseWalk` impl, so the autoref skips the WHOLE tuple.
fn walkable(t: &syn::Type, ok: &BTreeSet<String>) -> bool {
    match t {
        syn::Type::Path(p) => {
            let Some(s) = p.path.segments.last() else {
                return false;
            };
            let head = s.ident.to_string();
            let args: Vec<&syn::Type> = match &s.arguments {
                syn::PathArguments::AngleBracketed(a) => a
                    .args
                    .iter()
                    .filter_map(|g| match g {
                        syn::GenericArgument::Type(t) => Some(t),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            if args.is_empty() {
                return ok.contains(&head) || LEAVES.contains(&head.as_str());
            }
            if CONTAINERS.contains(&head.as_str()) && args.len() == 1 {
                return walkable(args[0], ok);
            }
            if head == "BTreeMap" && args.len() == 2 {
                return walkable(args[1], ok);
            }
            false
        }
        syn::Type::Tuple(tt) => {
            (2..=4).contains(&tt.elems.len()) && tt.elems.iter().all(|e| walkable(e, ok))
        }
        _ => false,
    }
}

/// U3's violations over the source texts of lib.rs and number.rs (empty: covered).
fn coverage(lib_rs: &str, number_rs: &str) -> Vec<String> {
    let lib = syn::parse_file(lib_rs).expect("lib.rs parses");
    let num = syn::parse_file(number_rs).expect("number.rs parses");
    // type -> (derives UseWalk, field types)
    let mut types: BTreeMap<String, (bool, Vec<syn::Type>)> = BTreeMap::new();
    let derives_usewalk = |attrs: &[syn::Attribute]| {
        attrs.iter().any(|a| {
            a.path().is_ident("derive")
                && a.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
                )
                .is_ok_and(|ps| ps.iter().any(|p| p.is_ident("UseWalk")))
        })
    };
    for it in &lib.items {
        match it {
            syn::Item::Struct(s) => {
                let f = s.fields.iter().map(|f| f.ty.clone()).collect();
                types.insert(s.ident.to_string(), (derives_usewalk(&s.attrs), f));
            }
            syn::Item::Enum(e) => {
                let f = e
                    .variants
                    .iter()
                    .flat_map(|v| v.fields.iter().map(|f| f.ty.clone()))
                    .collect();
                types.insert(e.ident.to_string(), (derives_usewalk(&e.attrs), f));
            }
            _ => {}
        }
    }
    let mut hand: BTreeSet<String> = BTreeSet::new();
    for it in lib.items.iter().chain(num.items.iter()) {
        if let syn::Item::Impl(i) = it {
            let is_uw = i
                .trait_
                .as_ref()
                .is_some_and(|(_, p, _)| p.segments.last().is_some_and(|s| s.ident == "UseWalk"));
            if let (true, syn::Type::Path(p)) = (is_uw, &*i.self_ty) {
                if let Some(s) = p.path.segments.last() {
                    hand.insert(s.ident.to_string());
                }
            }
        }
    }
    // holders: the fixpoint of "spells Ident or a holder"
    let mut holders: BTreeSet<String> = ["Ident".to_string()].into();
    loop {
        let mut grew = false;
        for (n, (_, fields)) in &types {
            if holders.contains(n) {
                continue;
            }
            let mut ns = Vec::new();
            fields.iter().for_each(|t| names_in(t, &mut ns));
            if ns.iter().any(|x| holders.contains(x)) {
                holders.insert(n.clone());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    let ok: BTreeSet<String> = types
        .iter()
        .filter(|(n, (dv, _))| *dv || hand.contains(*n))
        .map(|(n, _)| n.clone())
        .chain(holders.iter().cloned())
        .collect();
    let mut v = Vec::new();
    for h in &holders {
        let Some((dv, fields)) = types.get(h) else {
            v.push(format!("{h}: a holder with no lib.rs definition"));
            continue;
        };
        if !*dv && !hand.contains(h) {
            v.push(format!(
                "{h}: holds an Ident but neither derives nor implements UseWalk"
            ));
        }
        for t in fields {
            let mut ns = Vec::new();
            names_in(t, &mut ns);
            if ns.iter().any(|x| holders.contains(x)) && !walkable(t, &ok) {
                v.push(format!(
                    "{h}: field type `{}` holds an Ident in a form the walk skips",
                    quote_ty(t)
                ));
            }
        }
    }
    v.push(format!("#holders={}", holders.len()));
    v
}

fn quote_ty(t: &syn::Type) -> String {
    let mut ns = Vec::new();
    names_in(t, &mut ns);
    ns.join("/")
}

fn src(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()))
}

#[test]
fn u3_every_ident_holder_walks() {
    let r = coverage(&src("lib.rs"), &src("number.rs"));
    // the census at Q-NAMERES S1: `Ident` + the 72 types that hold one (PREMISE b9-n1 P2:
    // 101 types, 72 hold an Ident transitively)
    assert_eq!(r, vec!["#holders=73".to_string()]);
}

#[test]
fn u3_controls_planted_holders_fail() {
    let lib = src("lib.rs");
    let num = src("number.rs");
    // ModportDecl (name: Ident, ports: Vec<(PortDir, Ident)>) loses its derive
    let at = lib.find("pub struct ModportDecl").expect("ModportDecl");
    let line_start = lib[..at].rfind("#[derive(").expect("its derive");
    let mut planted = lib.clone();
    let seg = &lib[line_start..at];
    planted.replace_range(line_start..at, &seg.replace(", UseWalk", ""));
    assert_ne!(planted, lib);
    let r = coverage(&planted, &num);
    assert!(
        r.iter()
            .any(|m| m == "ModportDecl: holds an Ident but neither derives nor implements UseWalk"),
        "{r:?}"
    );
    // a holder field in a form the walk skips (an array)
    let planted = lib.replacen(
        "pub struct ModportDecl {\n    pub name: Ident,",
        "pub struct ModportDecl {\n    pub name: [Ident; 2],",
        1,
    );
    assert_ne!(planted, lib);
    let r = coverage(&planted, &num);
    assert!(
        r.iter().any(|m| m.starts_with("ModportDecl: field type")),
        "{r:?}"
    );
    // the hand impl of Ident removed from number.rs
    let planted_num = num.replacen("impl UseWalk for Ident {", "impl Clone2 for Ident {", 1);
    assert_ne!(planted_num, num);
    let r = coverage(&lib, &planted_num);
    assert!(
        r.iter()
            .any(|m| m == "Ident: holds an Ident but neither derives nor implements UseWalk"),
        "{r:?}"
    );
}
