//! Q-NAMERES S5.4: the binder of simple names (`lexscope/names.rs`) on hand-built units: what each occurrence of a
//! spelling binds to, by the order the numbering pass meets it.

use super::*;
use crate::lexscope::{bind_names, Decl, DeclTag, Use, UseBinds};
use hdl_ast::number::{number_walk, UseWalk};

/// A numbered unit, its occurrences in walk order, and the binder's map.
struct Bound {
    idents: Vec<ast::Ident>,
    map: UseBinds,
}

/// What an occurrence is bound to, by the declaring occurrence's rank among those of its spelling.
#[derive(Debug, PartialEq, Eq)]
enum B {
    Decl(usize),
    Implied(usize),
    Deferred(String),
    Unset,
}

/// Left to `to` (a slice, `Unruled` or `Outside`).
fn later(to: &str) -> B {
    B::Deferred(to.to_string())
}

impl Bound {
    fn new(mut unit: ast::SourceUnit) -> Bound {
        let n = number_walk(&mut unit).uses;
        let mut idents = Vec::new();
        unit.walk_ids(&mut |i: &mut ast::Ident| idents.push(i.clone()));
        let map = bind_names(&unit, n);
        let b = Bound { idents, map };
        // total: no occurrence of the tree is without an answer
        let unset = |i: &&ast::Ident| b.binds_of(&i.name).contains(&B::Unset);
        let none = b.idents.iter().find(unset).map(|i| i.name.clone());
        assert_eq!(none, None, "an occurrence with no answer");
        b
    }
    fn of(items: Vec<ast::ModuleItem>) -> Bound {
        Bound::new(module("m", items))
    }
    /// Module m, each identifier at its own place: the walk's order is the text's (m's own name stands at 0). The first
    /// `front` items are text copied into the module: it begins behind them.
    fn laid(front: usize, items: Vec<ast::ModuleItem>) -> Bound {
        Bound::new(Bound::laid_unit(front, items))
    }
    fn laid_unit(front: usize, items: Vec<ast::ModuleItem>) -> ast::SourceUnit {
        let mut copied = module("m", items[..front].to_vec());
        let (mut lo, mut n) = (0, 0);
        copied.walk_ids(&mut |_: &mut ast::Ident| lo += 1);
        let mut unit = module("m", items);
        unit.walk_ids(&mut |i: &mut ast::Ident| {
            i.span = ast::Span::new(n, n + 1);
            n += 1;
        });
        for it in &mut unit.items {
            if let ast::TopItem::Module(m) = it {
                m.span = ast::Span::new(if front == 0 { 0 } else { lo }, n);
            }
        }
        unit
    }
    fn occurrences(&self, name: &str) -> Vec<&ast::Ident> {
        self.idents.iter().filter(|i| i.name == name).collect()
    }
    /// The bindings of every occurrence of `name`, in walk order.
    fn binds_of(&self, name: &str) -> Vec<B> {
        let own = self.occurrences(name);
        let rank =
            |tag: fn(&ast::Ident) -> DeclTag, d: DeclTag| own.iter().position(|i| tag(i) == d);
        own.iter()
            .map(|i| {
                let u = Use::of(i).key_of();
                match (self.map.use_decl(u), self.map.use_defer(u)) {
                    (Some(d), _) => rank(|i| Decl::of(i).tag(), d)
                        .map(B::Decl)
                        .or(rank(|i| Decl::implicit(i.id, &i.name).tag(), d).map(B::Implied))
                        .expect("a binding names an occurrence of the same spelling"),
                    (None, Some(to)) => B::Deferred(format!("{to:?}")),
                    (None, None) => B::Unset,
                }
            })
            .collect()
    }
}

fn wire(n: &str) -> ast::ModuleItem {
    netvar(ast::NetVarKind::Wire, None, false, &[n])
}

fn import_item(item: Option<&str>) -> ast::ImportDecl {
    ast::ImportDecl {
        pkg: ident("p"),
        item: item.map(ident),
        span: SP,
    }
}

fn initial(body: ast::Stmt) -> ast::ModuleItem {
    proc_item(ast::ProcKind::Initial, None, body)
}

fn block(label: Option<&str>, decls: Vec<ast::NetVarDecl>, stmts: Vec<ast::Stmt>) -> ast::Stmt {
    ast::Stmt::Block {
        label: label.map(ident),
        decls,
        stmts,
        span: SP,
    }
}

/// 23.9: the innermost declaration wins ; outside the block the module's does.
#[test]
fn names_shadowing() {
    let b = Bound::of(vec![
        wire("v"),
        initial(block(
            None,
            vec![],
            vec![
                block(
                    Some("b"),
                    vec![netvar_decl_reg("v")],
                    vec![bassign("v", dec("1"))],
                ),
                bassign("v", dec("0")),
            ],
        )),
    ]);
    // module decl, block decl, use in the block, use after it
    assert_eq!(
        b.binds_of("v"),
        [B::Decl(0), B::Decl(1), B::Decl(1), B::Decl(0)]
    );
}

/// 27.6: a generate block is a scope: its own declaration, then the module's.
#[test]
fn names_generate_scopes() {
    let b = Bound::of(vec![
        wire("w"),
        wire("y"),
        generate(vec![ast::GenItem::If {
            cond: dec("1"),
            then_b: vec![
                gitem(wire("w")),
                gitem(cont_assign(lv_id("y"), id_expr("w"))),
            ],
            else_b: vec![gitem(cont_assign(lv_id("y"), id_expr("w")))],
            label: Some(ident("g")),
            span: SP,
        }]),
    ]);
    assert_eq!(
        b.binds_of("w"),
        [B::Decl(0), B::Decl(1), B::Decl(1), B::Decl(0)]
    );
    assert_eq!(b.binds_of("y"), [B::Decl(0), B::Decl(0), B::Decl(0)]);
}

/// 23.9: a routine's free name is the declaring module's, not the caller block's.
#[test]
fn names_routine_free_names_and_formals() {
    let b = Bound::of(vec![
        wire("k"),
        func_def(
            "f",
            Some((7, 0)),
            vec![tf_port(ast::PortDir::Input, Some((7, 0)), "a")],
            vec![],
            bassign("f", binop(ast::BinOp::Add, id_expr("a"), id_expr("k"))),
        ),
        initial(block(
            Some("b"),
            vec![netvar_decl_reg("k"), netvar_decl_reg("a")],
            vec![bassign("a", call("f", vec![id_expr("k")]))],
        )),
    ]);
    assert_eq!(
        b.binds_of("k"),
        [B::Decl(0), B::Decl(0), B::Decl(2), B::Decl(2)]
    );
    // the formal, its use, the block's own `a` and its use
    assert_eq!(
        b.binds_of("a"),
        [B::Decl(0), B::Decl(0), B::Decl(2), B::Decl(2)]
    );
}

/// 13.4.1: a function's name in its body is the variable it returns, also in a nested block ; the call's name is
/// S6's.
#[test]
fn names_return_variable() {
    let b = Bound::of(vec![
        func_def(
            "f",
            Some((7, 0)),
            vec![tf_port(ast::PortDir::Input, Some((7, 0)), "a")],
            vec![],
            blk(vec![
                bassign("f", id_expr("a")),
                block(Some("n"), vec![], vec![bassign("f", id_expr("f"))]),
            ]),
        ),
        wire("y"),
        cont_assign(lv_id("y"), call("f", vec![dec("1")])),
    ]);
    assert_eq!(
        b.binds_of("f"),
        [
            B::Decl(0),
            B::Implied(0),
            B::Implied(0),
            B::Implied(0),
            later("S6"),
        ]
    );
}

/// 27.4: in the loop the genvar's name is the block's own parameter, whether the genvar is declared outside or not.
#[test]
fn names_genvar_copy() {
    let lp = || {
        generate(vec![gen_for(
            "i",
            dec("0"),
            binop(ast::BinOp::Lt, id_expr("i"), dec("3")),
            binop(ast::BinOp::Add, id_expr("i"), dec("1")),
            Some("g"),
            vec![gitem(wire_range_expr(id_expr("i"), &["t"]))],
        )])
    };
    let inline = Bound::of(vec![lp()]);
    // the header's name, the condition, the step's target and value, the body
    assert_eq!(
        inline.binds_of("i"),
        [B::Decl(0), B::Decl(0), B::Decl(0), B::Decl(0), B::Decl(0)]
    );
    let outer = Bound::of(vec![
        ast::ModuleItem::Genvar {
            names: vec![ident("i")],
            span: SP,
        },
        lp(),
    ]);
    assert_eq!(
        outer.binds_of("i"),
        [
            B::Decl(0),
            B::Decl(1),
            B::Decl(1),
            B::Decl(1),
            B::Decl(1),
            B::Decl(1)
        ]
    );
}

/// 6.10: a name first met as an assignment's target or a connection is a net it declares there ; an undeclared name
/// in an expression is none.
#[test]
fn names_implicit_nets() {
    let leaf = module_p(
        "leaf",
        vec![],
        vec![ansi_port(ast::PortDir::Input, None, "a")],
        vec![],
    );
    let top = module_p(
        "top",
        vec![],
        vec![],
        vec![
            cont_assign(lv_id("n"), id_expr("ghost")),
            inst_named("leaf", "u", vec![("a", id_expr("c"))]),
            inst_named("leaf", "v", vec![("a", id_expr("c"))]),
        ],
    );
    let b = Bound::new(unit_of(vec![leaf, top]));
    assert_eq!(b.binds_of("n"), [B::Implied(0)]);
    assert_eq!(b.binds_of("c"), [B::Implied(0), B::Implied(0)]);
    assert_eq!(b.binds_of("ghost"), [later("Outside")]);
    // a generate block's own net, unknown to the block beside it ; a bare item of a region implies the module's
    let arm = |n: &str| {
        let c = vec![("a", id_expr(n))];
        gitem(inst_named("leaf", "u", c))
    };
    let blk = |items: Vec<ast::GenItem>| ast::GenItem::Block {
        label: None,
        items,
        span: SP,
    };
    let b = Bound::of(vec![
        generate(vec![blk(vec![arm("n"), arm("n")]), blk(vec![arm("n")])]),
        generate(vec![arm("r")]),
        cont_assign(lv_id("r"), id_expr("n")),
    ]);
    let none = later("Outside");
    assert_eq!(
        b.binds_of("n"),
        [B::Implied(0), B::Implied(0), B::Implied(2), none]
    );
    assert_eq!(b.binds_of("r"), [B::Implied(0), B::Implied(0)]);
}

/// 6.10: "has not been declared previously": a net position in a block in front of the outer scope's own net implies a
/// net of the block, whether that later one is written or implied itself ; behind it the outer net is meant. With the
/// scope's own declaration behind the position the written one stands (two of one name, 3.13: illegal).
#[test]
fn names_implicit_nets_in_front() {
    let set = |n: &str| cont_assign(lv_id(n), dec("1"));
    let blk = |items: Vec<ast::ModuleItem>| {
        generate(vec![ast::GenItem::Block {
            label: None,
            items: items.into_iter().map(gitem).collect(),
            span: SP,
        }])
    };
    let read = |n: &str| cont_assign(lv_id("y"), id_expr(n));
    let block = || blk(vec![set("n"), read("n")]);
    let own = [B::Implied(0), B::Implied(0)];
    let b = Bound::laid(0, vec![wire("y"), block(), wire("n"), read("n")]);
    assert_eq!(b.binds_of("n")[..2], own);
    assert_eq!(b.binds_of("n")[2..], [B::Decl(2), B::Decl(2)]);
    let b = Bound::laid(0, vec![wire("y"), block(), set("n"), read("n")]);
    assert_eq!(b.binds_of("n")[..2], own);
    assert_eq!(b.binds_of("n")[2..], [B::Implied(2), B::Implied(2)]);
    let b = Bound::laid(0, vec![wire("y"), wire("n"), block()]);
    assert_eq!(b.binds_of("n"), [B::Decl(0), B::Decl(0), B::Decl(0)]);
    let b = Bound::laid(0, vec![wire("y"), set("n"), wire("n")]);
    assert_eq!(b.binds_of("n"), [B::Decl(1), B::Decl(1)]);
}

/// 6.10: each net of a concatenation on the left of a continuous assignment, a select's base there, and each name of a
/// connection's expression is a net position ; a select's index and an ordinary right side are none. The net stands from
/// the first one on and is known by the one elaborate mints it by, a whole target or actual.
#[test]
fn names_implicit_nets_inside() {
    let cat = ast::Lvalue::Concat {
        parts: vec![
            lv_id("p"),
            ast::Lvalue::BitSelect {
                base: Box::new(lv_id("q")),
                index: Box::new(id_expr("i")),
                span: SP,
            },
        ],
        span: SP,
    };
    let sum = binop(ast::BinOp::Add, id_expr("c"), id_expr("d"));
    let b = Bound::laid(
        0,
        vec![
            cont_assign(cat, id_expr("ghost")),
            inst_named("leaf", "u", vec![("a", sum)]),
            cont_assign(lv_id("c"), id_expr("d")),
        ],
    );
    assert_eq!(b.binds_of("p"), [B::Implied(0)]);
    assert_eq!(b.binds_of("q"), [B::Implied(0)]);
    assert_eq!(b.binds_of("i"), [later("Outside")]);
    assert_eq!(b.binds_of("ghost"), [later("Outside")]);
    // `.a(c | d)`, then `c` whole: one net, minted by the second
    assert_eq!(b.binds_of("c"), [B::Implied(1), B::Implied(1)]);
    assert_eq!(b.binds_of("d"), [B::Implied(0), B::Implied(0)]);
}

/// 27.5, 26.3 a): the name of every branch's block, a loop's, a bare block's, a process's and a routine's is a name of the
/// scope around it, seen in the whole of that scope: it hides a declaration further out in front of itself too. An
/// instance's is not ("not yet visible", 23.7).
#[test]
fn names_nested_scopes_are_seen_in_front() {
    let blk = |l: Option<&str>, items: Vec<ast::GenItem>| ast::GenItem::Block {
        label: l.map(ident),
        items,
        span: SP,
    };
    let empty = || vec![gitem(wire("z"))];
    let cond = |l: Option<&str>, then_b, else_b, hi: u32| ast::GenItem::If {
        cond: dec("1"),
        then_b,
        else_b,
        label: l.map(ident),
        span: ast::Span::new(0, hi),
    };
    let named = || blk(Some("x"), empty());
    let case = |body: Vec<ast::GenItem>, hi: u32| ast::GenItem::Case {
        scrutinee: dec("1"),
        items: vec![ast::GenCaseItem::Default {
            body,
            span: ast::Span::new(0, hi),
        }],
        span: SP,
    };
    let proc = |b: ast::Stmt| gitem(initial(b));
    let st = |l: Option<&str>| block(l, vec![], vec![bassign("y", dec("1"))]);
    let labelled = || cond(Some("x"), empty(), vec![], 0);
    let seen: Vec<(&str, ast::GenItem)> = vec![
        ("then", labelled()),
        ("else", cond(None, empty(), vec![named()], 0)),
        ("else if", cond(None, empty(), vec![labelled()], 0)),
        ("direct", cond(None, vec![labelled()], vec![], 0)),
        ("case", case(vec![named()], 0)),
        ("case direct", case(vec![labelled()], 0)),
        ("block", named()),
        ("process", proc(st(Some("x")))),
        (
            "in a process",
            proc(block(None, vec![], vec![st(Some("x"))])),
        ),
        ("task", gitem(task_item("x"))),
    ];
    let hidden: Vec<(&str, ast::GenItem)> = vec![
        // an unnamed begin-end around the construct is a scope: the block's name is a name of that one
        ("in begin-end", cond(None, vec![labelled()], vec![], 9)),
        ("in a case item's", case(vec![labelled()], 9)),
        // not told: in front of an `else` the tree does not say whether a begin-end stood around the construct, so 27.5's
        // direct nesting is read as a block here too
        (
            "direct in front of an else",
            cond(None, vec![labelled()], empty(), 0),
        ),
        ("in a named one", blk(Some("g"), vec![named()])),
        ("in a loop", {
            let k = || dec("1");
            gen_for("i", k(), k(), k(), None, vec![named()])
        }),
        (
            "in a scope block",
            proc(block(None, vec![netvar_decl_reg("k")], vec![st(Some("x"))])),
        ),
        ("instance", gitem(inst_named("leaf", "x", vec![]))),
    ];
    let bind = |g: ast::GenItem| {
        let read = gitem(cont_assign(lv_id("y"), id_expr("x")));
        let b = Bound::laid(0, {
            let items = vec![read, g];
            vec![wire("y"), wire("x"), generate(vec![blk(None, items)])]
        });
        b.binds_of("x")
    };
    for (what, g) in seen {
        assert_eq!(bind(g)[..3], [B::Decl(0), B::Decl(2), B::Decl(2)], "{what}");
    }
    for (what, g) in hidden {
        assert_eq!(bind(g)[..3], [B::Decl(0), B::Decl(0), B::Decl(2)], "{what}");
    }
}

fn task_item(n: &str) -> ast::ModuleItem {
    task_def(n, vec![], vec![], bassign("y", dec("1")))
}

/// 26.3: a name an import may supply is S9's, also where it could imply a net and in front of a declaration further out.
/// An explicit import supplies its own name alone, and a scope's own declaration hides the wildcard import beside it.
#[test]
fn names_an_import_stands_in_front() {
    let s9 = || later("S9");
    let body = || vec![wire("w"), cont_assign(lv_id("n"), id_expr("w"))];
    let beside = |item: Option<&str>| {
        let mut items = body();
        items.insert(0, ast::ModuleItem::Import(import_item(item)));
        Bound::laid(0, items)
    };
    let b = beside(None);
    assert_eq!(b.binds_of("w"), [B::Decl(0), B::Decl(0)]);
    assert_eq!(b.binds_of("n"), [s9()]);
    assert_eq!(beside(Some("k")).binds_of("n"), [B::Implied(0)]);
    // the compilation unit's import is around every definition behind it (3.12.1)
    let beside_unit = |front: bool| {
        let mut unit = Bound::laid_unit(0, body());
        let mut i = import_item(None);
        i.pkg.span = ast::Span::new(if front { 0 } else { 90 }, 91);
        unit.items.push(ast::TopItem::Import(i));
        Bound::new(unit)
    };
    let b = beside_unit(true);
    assert_eq!(b.binds_of("w"), [B::Decl(0), B::Decl(0)]);
    assert_eq!(b.binds_of("n"), [s9()]);
    assert_eq!(beside_unit(false).binds_of("n"), [B::Implied(0)]);
    // a generate block's import, the block beside it
    let read = || gitem(cont_assign(lv_id("y"), id_expr("v")));
    let branch = |then_b: Vec<ast::GenItem>| {
        let g = ast::GenItem::If {
            cond: dec("1"),
            then_b,
            else_b: vec![read()],
            label: Some(ident("g")),
            span: SP,
        };
        Bound::laid(0, vec![wire("v"), wire("y"), generate(vec![g])])
    };
    let import = |item: Option<&str>| gitem(ast::ModuleItem::Import(import_item(item)));
    let b = branch(vec![import(Some("v")), read()]);
    assert_eq!(b.binds_of("v"), [B::Decl(0), s9(), s9(), B::Decl(0)]);
    assert_eq!(b.binds_of("y"), [B::Decl(0), B::Decl(0), B::Decl(0)]);
    // in front of itself an import supplies nothing: the name is the one further out
    for item in [None, Some("v")] {
        let b = branch(vec![read(), import(item), read()]);
        assert_eq!(b.binds_of("v")[..2], [B::Decl(0), B::Decl(0)]);
        assert_eq!(
            b.binds_of("v")[b.binds_of("v").len() - 2..],
            [s9(), B::Decl(0)]
        );
    }
    // an explicit import and a declaration of the same scope (illegal): the imports' slice is to say so
    for own_first in [true, false] {
        let mut items = vec![import(Some("v")), gitem(wire("v"))];
        if own_first {
            items.swap(0, 1);
        }
        items.push(read());
        let b = branch(items).binds_of("v");
        assert_eq!(b[b.len() - 2..], [s9(), B::Decl(0)]);
    }
    // the definition's own import behind the use, nothing else: the parser hides a unit's constant of that name
    let mut items = body();
    items.push(ast::ModuleItem::Import(import_item(None)));
    assert_eq!(Bound::laid(0, items).binds_of("n"), [s9()]);
}

/// 26.3: a use written in front of a declaration of its scope does not mean that one when a scope further out has the
/// name, a body's included. With no other the declaration is a forward reference, and binds.
#[test]
fn names_textual_order() {
    let inner = || {
        generate(vec![ast::GenItem::Block {
            label: Some(ident("g")),
            items: vec![
                gitem(cont_assign(lv_id("y"), id_expr("x"))),
                gitem(wire("x")),
                gitem(cont_assign(lv_id("y"), id_expr("x"))),
            ],
            span: SP,
        }])
    };
    let b = Bound::laid(0, vec![wire("y"), wire("x"), inner()]);
    assert_eq!(
        b.binds_of("x"),
        [B::Decl(0), B::Decl(0), B::Decl(2), B::Decl(2)]
    );
    let b = Bound::laid(0, vec![wire("y"), inner()]);
    assert_eq!(b.binds_of("x"), [B::Decl(1), B::Decl(1), B::Decl(1)]);
    // a body: the module's, the enclosing block's, and with none the later one
    let body = |outer: &[&str]| {
        let mut a = netvar_decl_reg("a");
        a.names[0].init = Some(id_expr("x"));
        // the carriers nest by their spans, as a parsed text's do
        let to = |hi: u32, label: &str, decls, stmts| ast::Stmt::Block {
            label: Some(ident(label)),
            decls,
            stmts,
            span: ast::Span::new(0, hi),
        };
        let inner = to(50, "q", vec![a, netvar_decl_reg("x")], vec![]);
        let decls = outer.iter().map(|n| netvar_decl_reg(n)).collect();
        initial(to(100, "p", decls, vec![inner]))
    };
    let b = Bound::laid(0, vec![wire("x"), body(&[])]);
    assert_eq!(b.binds_of("x"), [B::Decl(0), B::Decl(0), B::Decl(2)]);
    let b = Bound::laid(0, vec![wire("x"), body(&["x"])]);
    assert_eq!(
        b.binds_of("x"),
        [B::Decl(0), B::Decl(1), B::Decl(1), B::Decl(3)]
    );
    let b = Bound::laid(0, vec![body(&[])]);
    assert_eq!(b.binds_of("x"), [B::Decl(1), B::Decl(1)]);
}

/// 3.12.1: text copied into the module from in front of it does not mean the module's own names ; between two copied
/// items the declaration is the copy's.
#[test]
fn names_copied_text() {
    let f = || {
        let e = binop(ast::BinOp::Add, id_expr("k"), id_expr("c"));
        func_def("f", Some((7, 0)), vec![], vec![], bassign("f", e))
    };
    let b = Bound::laid(2, vec![wire("c"), f(), wire("k")]);
    let unit = || later("S9");
    assert_eq!(b.binds_of("k"), [unit(), B::Decl(1)]);
    assert_eq!(b.binds_of("c"), [B::Decl(0), B::Decl(0)]);
    // a package holds no copy: the modules' tell the unit's names
    let p = module("p", vec![wire("w"), cont_assign(lv_id("w"), id_expr("c"))]);
    let m = Bound::laid_unit(2, vec![wire("c"), f(), wire("k")]);
    let mut unit_of_two = m;
    if let Some(ast::TopItem::Module(p)) = p.items.into_iter().next() {
        unit_of_two.items.insert(0, ast::TopItem::Package(p));
    }
    let b = Bound::new(unit_of_two);
    assert_eq!(b.binds_of("w"), [B::Decl(0), B::Decl(0)]);
    assert_eq!(b.binds_of("c"), [unit(), B::Decl(1), B::Decl(1)]);
    // the module's import is nearer than the copy, from its place on
    let read = || cont_assign(lv_id("r"), id_expr("c"));
    for item in [None, Some("c")] {
        let import = ast::ModuleItem::Import(import_item(item));
        let b = Bound::laid(1, vec![wire("c"), wire("r"), read(), import, read()]);
        let c = b.binds_of("c");
        assert_eq!(c[..2], [B::Decl(0), B::Decl(0)]);
        assert_eq!(c[c.len() - 1], unit());
    }
}

/// 23.11: a `bind`'s actuals are names of the target's scope, whatever the unit declares.
#[test]
fn names_bind_actuals() {
    let mut unit = module("m", vec![wire("x")]);
    if let ast::ModuleItem::Instance(inst) = inst_named("chk", "c", vec![("v", id_expr("x"))]) {
        unit.items.push(ast::TopItem::Bind(ast::BindDecl {
            target: ident("m"),
            inst,
            span: SP,
        }));
    }
    let b = Bound::new(unit);
    let s9 = || later("S9");
    assert_eq!(b.binds_of("x"), [B::Decl(0), s9()]);
    assert_eq!(b.binds_of("c"), [s9()]);
}

/// 23.2.2.1: a port and its own variable declaration are one declaration, the one elaborate mints ; a port with none
/// stands for itself.
#[test]
fn names_port_twin() {
    let port = |n: &str| {
        ast::ModuleItem::PortDecl(ast::PortDecl {
            dir: ast::PortDir::Output,
            dtype: ast::DataType::new_port(None, false, None, vec![]),
            names: vec![ident(n)],
            unpacked: vec![vec![]],
            shape_param: None,
            span: SP,
        })
    };
    let b = Bound::of(vec![
        port("q"),
        port("r"),
        ast::ModuleItem::NetVar(netvar_decl_reg("q")),
        cont_assign(lv_id("r"), id_expr("q")),
    ]);
    assert_eq!(b.binds_of("q"), [B::Decl(0), B::Decl(1), B::Decl(1)]);
    assert_eq!(b.binds_of("r"), [B::Decl(0), B::Decl(0)]);
    // the name stands from the port's place on: a use between the two means it, not what the unit's import may supply
    let reg = ast::ModuleItem::NetVar(netvar_decl_reg("q"));
    let read = || cont_assign(lv_id("r"), id_expr("q"));
    let mut unit = Bound::laid_unit(0, vec![port("r"), port("q"), read(), reg, read()]);
    unit.items.push(ast::TopItem::Import(ast::ImportDecl {
        pkg: ident("p"),
        item: None,
        span: SP,
    }));
    let twin = || B::Decl(2);
    assert_eq!(
        Bound::new(unit).binds_of("q")[1..],
        [twin(), twin(), twin()]
    );
}

/// What B1a does not rule in a body is no undeclared name: a body with an escaped spelling, a block label's spelling.
#[test]
fn names_unruled_regions() {
    let un = || later("Unruled");
    let esc = block(None, vec![], vec![bassign("w", id_expr("\\a.b"))]);
    let label = block(Some("w"), vec![], vec![bassign("v", id_expr("w"))]);
    let b = Bound::of(vec![wire("w"), wire("v"), initial(esc)]);
    assert_eq!(b.binds_of("w"), [B::Decl(0), un()]);
    let b = Bound::of(vec![wire("w"), wire("v"), initial(label)]);
    assert_eq!(b.binds_of("w"), [B::Decl(0), B::Decl(1), un()]);
    assert_eq!(b.binds_of("v"), [B::Decl(0), B::Decl(0)]);
}

/// What may answer for a declaration by its text alone (`map_holds`, `window_holds`): a routine's formal, a function's
/// locals and its return variable ; a package's items. A task's own local, a block's in it, and a name from around the
/// routine are in neither. Kills MB16 (a task's locals taken for mapped) and MB17 (a module's items for a package's).
#[test]
fn names_answered_by_their_text() {
    let inner = |uses: &[&str]| {
        let s = uses.iter().map(|u| bassign(u, id_expr("w"))).collect();
        block(Some("m"), vec![netvar_decl_reg("b")], s)
    };
    let arg = |n: &str| vec![tf_port(ast::PortDir::Input, None, n)];
    let reg = |n: &str| vec![netvar_decl_reg(n)];
    let task = task_def("t", arg("a"), reg("l"), inner(&["a", "l", "b"]));
    let func = func_def("f", None, arg("p"), reg("q"), inner(&["p", "q", "b", "f"]));
    let told = |b: &Bound, n: &str| -> BTreeSet<(bool, bool)> {
        let decl = |i: &ast::Ident| b.map.use_decl(Use::of(i).key_of());
        let own = b.occurrences(n).into_iter().filter_map(decl);
        own.map(|d| (b.map.map_holds(d), b.map.window_holds(d)))
            .collect()
    };
    let one = |m: bool, w: bool| BTreeSet::from([(m, w)]);
    let b = Bound::laid(0, vec![wire("w"), task]);
    assert_eq!(told(&b, "a"), one(true, false), "a task's formal");
    assert_eq!(told(&b, "l"), one(false, false), "a task's local");
    assert_eq!(
        told(&b, "b"),
        one(false, false),
        "a block's local in a task"
    );
    assert_eq!(told(&b, "w"), one(false, false), "a module's net");
    let b = Bound::laid(0, vec![wire("w"), func.clone()]);
    assert_eq!(told(&b, "p"), one(true, false), "a function's formal");
    assert_eq!(told(&b, "q"), one(true, false), "a function's local");
    assert_eq!(
        told(&b, "b"),
        one(true, false),
        "a block's local in a function"
    );
    assert!(
        told(&b, "f").contains(&(true, false)),
        "its return variable"
    );
    let mut unit = Bound::laid_unit(0, vec![wire("w"), func]);
    for it in &mut unit.items {
        if let ast::TopItem::Module(m) = it {
            *it = ast::TopItem::Package(m.clone());
        }
    }
    assert_eq!(
        told(&Bound::new(unit), "w"),
        one(false, true),
        "a package's"
    );
}

/// One name of each later slice, with its reason ; every occurrence has a row.
#[test]
fn names_deferred_per_slice() {
    let b = Bound::of(vec![
        wire("w"),
        // S6: a task's name at its call
        task_def("t", vec![], vec![], blk(vec![])),
        initial(task_call("t", vec![])),
        // S7: a sequence, its formal and its body
        ast::ModuleItem::SequenceDecl(ast::SeqDecl {
            name: ident("sq"),
            formals: vec![ident("fm")],
            body: ast::Sequence::Boolean(id_expr("fm")),
            span: SP,
        }),
        // S8: a class and its parameter
        ast::ModuleItem::Class(ast::ClassDecl {
            name: ident("C"),
            params: vec![ast::ClassParam {
                name: ident("CP"),
                default: Some(id_expr("w")),
            }],
            extends: None,
            items: vec![],
            span: SP,
        }),
        // S9: a modport and its member
        ast::ModuleItem::Modport(ast::ModportDecl {
            name: ident("mp"),
            ports: vec![(ast::PortDir::Input, ident("mm"))],
            span: SP,
        }),
        // S10: a path through an instance
        inst_named("leaf", "u", vec![]),
        cont_assign(
            lv_id("w"),
            ex(ast::ExprKind::Ident(ast::HierPath {
                segments: vec![ident("u"), ident("q")],
                span: SP,
            })),
        ),
    ]);
    assert_eq!(b.binds_of("t"), [B::Decl(0), later("S6")]);
    assert_eq!(b.binds_of("sq"), [later("S7")]);
    assert_eq!(b.binds_of("fm"), [later("S7"), later("S7")]);
    assert_eq!(b.binds_of("CP"), [later("S8")]);
    assert_eq!(b.binds_of("mp"), [later("S9")]);
    assert_eq!(b.binds_of("mm"), [later("S9")]);
    assert_eq!(b.binds_of("u"), [B::Decl(0), later("S10")]);
    assert_eq!(b.binds_of("q"), [later("S10")]);
    let names = b.idents.iter().map(|i| i.name.as_str());
    let unset: Vec<&str> = names
        .filter(|n| b.binds_of(n).contains(&B::Unset))
        .collect();
    assert!(unset.is_empty(), "no row: {unset:?}");
}

/// A parameter's type class by its written range: no bound is evaluated.
#[test]
fn names_parameter_type_classes() {
    let ranged = |n: &str, msb: ast::Expr| {
        let mut p = param(n, 0);
        p.dtype.range = Some(ast::Range {
            msb,
            lsb: dec("0"),
            span: SP,
        });
        ast::ModuleItem::Param(p)
    };
    let b = Bound::of(vec![
        ast::ModuleItem::Param(param("U", 0)),
        ranged("N", dec("63")),
        ranged("W", dec("64")),
        ranged("E", binop(ast::BinOp::Sub, id_expr("N"), dec("1"))),
    ]);
    let ty = |n: &str| {
        let i = b.occurrences(n)[0];
        let d = b.map.use_decl(Use::of(i).key_of());
        let i = b.map.decl_info(d.expect("a declarator binds to itself"));
        format!("{:?}", i.decl_type())
    };
    assert_eq!(
        ["U", "N", "W", "E"].map(ty),
        ["Untyped", "Integral", "Wide", "Sized"]
    );
}

/// 23.7, 23.9: the head of a path outside a body is looked up in its whole scope, not from its place: the `u` of `u.x`
/// is the instance `u` that the block declares behind the use, and is left to the path's slice, where a net `u` in front
/// of the block would be the answer by its place. The name written alone is by its place.
#[test]
fn names_a_dotted_head_outside_a_body_is_asked_by_its_scope() {
    let path =
        |segments: Vec<ast::Ident>| ex(ast::ExprKind::Ident(ast::HierPath { segments, span: SP }));
    let bind = |read: ast::Expr| {
        let g = ast::GenItem::Block {
            label: Some(ident("g")),
            items: vec![
                gitem(cont_assign(lv_id("y"), read)),
                gitem(inst_named("leaf", "u", vec![])),
            ],
            span: SP,
        };
        Bound::laid(0, vec![wire("u"), wire("y"), generate(vec![g])]).binds_of("u")
    };
    // the net, the head, the instance
    assert_eq!(
        bind(path(vec![ident("u"), ident("x")])),
        [B::Decl(0), later("S10"), B::Decl(2)]
    );
    assert_eq!(
        bind(path(vec![ident("u")])),
        [B::Decl(0), B::Decl(0), B::Decl(2)]
    );
}

/// 7.12: a `with` clause outside a body opens a scope this tree does not model: the names in it are left unruled, also
/// where a net of the spelling stands in front of the clause.
#[test]
fn names_a_with_clause_outside_a_body_is_not_ruled() {
    let with = ex(ast::ExprKind::ArrayMethodWith(Box::new(
        ast::ArrayMethodWithExpr {
            recv: hpath("q"),
            method: ident("sum"),
            iter_var: None,
            with_expr: id_expr("item"),
        },
    )));
    let b = Bound::laid(
        0,
        vec![
            wire("item"),
            wire("q"),
            wire("y"),
            cont_assign(lv_id("y"), with),
        ],
    );
    assert_eq!(b.binds_of("item"), [B::Decl(0), later("Unruled")]);
    assert_eq!(b.binds_of("y"), [B::Decl(0), B::Decl(0)]);
}

/// A declarator left to a later slice defers its uses with it: the name of a `let` or a sequence is no declaration the
/// binder names, whatever stands in front of the use.
#[test]
fn names_a_use_of_a_deferred_declarator_is_deferred() {
    let b = Bound::laid(
        0,
        vec![
            wire("w"),
            ast::ModuleItem::LetDecl(ast::LetDecl {
                name: ident("L"),
                formals: vec![],
                body: dec("1"),
                span: SP,
            }),
            ast::ModuleItem::SequenceDecl(ast::SeqDecl {
                name: ident("sq"),
                formals: vec![],
                body: ast::Sequence::Boolean(dec("1")),
                span: SP,
            }),
            cont_assign(lv_id("w"), id_expr("L")),
            cont_assign(lv_id("w"), id_expr("sq")),
        ],
    );
    assert_eq!(b.binds_of("L"), [later("S7"), later("S7")]);
    assert_eq!(b.binds_of("sq"), [later("S7"), later("S7")]);
    assert_eq!(b.binds_of("w"), [B::Decl(0), B::Decl(0), B::Decl(0)]);
}
