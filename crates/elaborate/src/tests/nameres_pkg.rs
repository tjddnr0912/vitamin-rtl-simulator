//! Q-NAMERES S2: the record's package name space on a hand-built unit (moved here from
//! lexscope/tests.rs: wext_home R4 counts a built `ModuleDecl` / `ModuleItem` in every src file
//! but `src/tests/`).

use std::collections::BTreeMap;

use hdl_ast::LitOrigin;

/// Q-NAMERES S2: the record's package name space (`bind_unit` -> `Bindings::pkg_get`) on a
/// hand-built unit (elaborate has no parser dependency). The filing is `run`'s item loop
/// (driver.rs): a duplicate package keeps the FIRST ; a package named like a module, or after
/// an interface of its name, is not filed, while one BEFORE an interface of its name is ; a
/// filed package's own names are its parameters, its enum labels and its net / variable names
/// (a `const_param` array included), raw text ; an imported name is not its own (PREMISE b9-n2
/// C5: the record-Unbound half of an import, which no output observes) and a typedef's own
/// name is not filed.
#[test]
fn nr_pkg_get_files_packages_in_item_order() {
    use hdl_ast as ast;
    const SP: ast::Span = ast::Span { lo: 0, hi: 1 };
    let id = |n: &str| ast::Ident {
        id: ast::UseId::UNNUMBERED,
        name: n.to_string(),
        span: SP,
    };
    let par = |n: &str| {
        ast::ModuleItem::Param(ast::ParamDecl {
            kind: ast::ParamKind::Parameter,
            dtype: ast::DataType::new_param(
                ast::TypeKind::Implicit,
                ast::Signing::Implicit,
                false,
                None,
            ),
            ty: ast::ParamType::Implicit,
            name: id(n),
            value: ast::Expr {
                kind: ast::ExprKind::IntLit {
                    kind: ast::IntLitKind::Decimal,
                    raw: "1".to_string(),
                    origin: LitOrigin::Source,
                },
                span: SP,
            },
            span: SP,
        })
    };
    let var = |n: &str, const_param: bool| {
        ast::ModuleItem::NetVar(ast::NetVarDecl {
            integral_typedef: false,
            pattern_members: Vec::new(),
            shape_param: None,
            dtype: ast::DataType::new_net(ast::NetVarKind::Logic, false, None, Vec::new()),
            delay: None,
            names: vec![ast::DeclName {
                name: id(n),
                unpacked: Vec::new(),
                init: None,
                span: SP,
            }],
            lifetime: None,
            class_type: None,
            class_args: Vec::new(),
            const_param,
            span: SP,
        })
    };
    let labels = |ty: &str, ls: &[&str]| {
        ast::ModuleItem::Typedef(ast::TypedefDecl {
            name: id(ty),
            kind: ast::TypedefKind::Enum {
                base: None,
                signed: false,
                labels: ls
                    .iter()
                    .map(|l| ast::EnumLabel {
                        name: id(l),
                        value: None,
                    })
                    .collect(),
            },
            span: SP,
        })
    };
    let import = |p: &str, item: Option<&str>| {
        ast::ModuleItem::Import(ast::ImportDecl {
            pkg: id(p),
            item: item.map(id),
            span: SP,
        })
    };
    let decl = |n: &str, body: Vec<ast::ModuleItem>| ast::ModuleDecl {
        is_macromodule: false,
        name: id(n),
        params: Vec::new(),
        ports: ast::PortList::None,
        body,
        span: SP,
        nettype_none: false,
    };
    let unit = ast::SourceUnit {
        items: vec![
            ast::TopItem::Package(decl("q", vec![par("QX"), labels("qe_t", &["QL"])])),
            ast::TopItem::Package(decl(
                "p",
                vec![
                    import("q", None),
                    import("q", Some("QX")),
                    par("X"),
                    labels("e_t", &["EA", "EB"]),
                    var("V", false),
                    var("PA", true),
                ],
            )),
            ast::TopItem::Package(decl("p", vec![par("Z")])),
            ast::TopItem::Module(decl("m", Vec::new())),
            ast::TopItem::Package(decl("m", vec![par("MX")])),
            ast::TopItem::Interface(decl("i", Vec::new())),
            ast::TopItem::Package(decl("i", vec![par("IX")])),
            ast::TopItem::Package(decl("j", vec![par("JX")])),
            ast::TopItem::Interface(decl("j", Vec::new())),
        ],
        span: SP,
    };
    let b = crate::lexscope::bind_unit(&unit, 0, true);
    // the caller's table holds every asked pair, filed or not: the record decides
    let mut table: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    let asked = [
        ("p", "X"),
        ("p", "EA"),
        ("p", "EB"),
        ("p", "V"),
        ("p", "PA"),
        ("q", "QX"),
        ("q", "QL"),
        ("j", "JX"),
        ("p", "QX"),
        ("p", "QL"),
        ("p", "e_t"),
        ("p", "Z"),
        ("m", "MX"),
        ("i", "IX"),
        ("P", "X"),
        ("p", "x"),
        ("z", "X"),
    ];
    for (k, (p, n)) in asked.iter().enumerate() {
        table
            .entry(p.to_string())
            .or_default()
            .insert(n.to_string(), k as u32);
    }
    let hit = |p: &str, n: &str| b.pkg_get(&table, p, n).copied();
    let filed = |p: &str, n: &str| b.pkg_filed(p, n);
    let at = |p: &str, n: &str| table[p][n];
    for (p, n) in [
        ("p", "X"),
        ("p", "EA"),
        ("p", "EB"),
        ("p", "V"),
        ("p", "PA"),
        ("q", "QX"),
        ("q", "QL"),
        ("j", "JX"),
    ] {
        assert_eq!(hit(p, n), Some(at(p, n)), "{p}::{n} is filed");
    }
    for (p, n, why) in [
        (
            "p",
            "QX",
            "an explicit import is not the package's own name",
        ),
        ("p", "QL", "a wildcard import is not the package's own name"),
        ("p", "e_t", "a typedef's own name is not filed"),
        ("p", "Z", "a duplicate package keeps the first"),
        ("m", "MX", "a package named like a module is not filed"),
        (
            "i",
            "IX",
            "a package after an interface of its name is not filed",
        ),
        ("P", "X", "names compare as raw text"),
        ("p", "x", "names compare as raw text"),
        ("z", "X", "no such package"),
    ] {
        assert!(!filed(p, n), "{p}::{n}: {why}");
    }
    // An Elaborator that never ran has the empty record.
    assert!(!crate::lexscope::Bindings::default().pkg_filed("p", "X"));
}

/// Q-NAMERES S4.1 (MP2's killer): a table hit on a pair the filing refuses panics in a debug
/// build, on the certificate's own message (a foreign panic in the body cannot pass it).
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "Q-NAMERES S4.1")]
fn nr_pkg_get_refuses_an_unfiled_table_hit_in_debug() {
    let mut table: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    table
        .entry("p".to_string())
        .or_default()
        .insert("X".to_string(), 7);
    let _ = crate::lexscope::Bindings::default().pkg_get(&table, "p", "X");
}
