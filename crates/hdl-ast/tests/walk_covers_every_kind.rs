//! `Expr::for_each_child` / `Expr::regime` against a hand-written table: one row per
//! `ExprKind` variant (plus the edge shapes a walker must not get wrong — an empty
//! list, an absent optional child, the operator- and name-dependent classes), each
//! row naming every child in visit order with its `ChildPos`.
//!
//! No tool oracle: the table is the specification of the AST's child structure, and
//! the evaluation classes are IEEE 1800 §11.4.7 (`&&`/`||`), §11.4.11 (`?:`) and
//! §20.5/§20.6 (`$bits` and the array queries do not evaluate their operand). The
//! visit order is the left-to-right order the general hoister measured against
//! iverilog (`elaborate`'s `hoist::Shape`).
//!
//! A new variant fails to compile `variant_name` below until it gets a row.

use hdl_ast::walk::{data_type_parts, ChildPos, NameLeaf, Regime};
use hdl_ast::*;
use std::collections::BTreeSet;

fn sp() -> Span {
    Span::new(0, 0)
}
fn id(n: &str) -> Ident {
    Ident {
        id: hdl_ast::UseId::UNNUMBERED,
        name: n.to_string(),
        span: sp(),
    }
}
fn path(segs: &[&str]) -> HierPath {
    HierPath {
        segments: segs.iter().map(|s| id(s)).collect(),
        span: sp(),
    }
}
fn ex(kind: ExprKind) -> Expr {
    Expr { kind, span: sp() }
}
/// A named leaf: the table identifies each child by this name.
fn l(n: &str) -> Expr {
    ex(ExprKind::Ident(path(&[n])))
}
fn b(n: &str) -> Box<Expr> {
    Box::new(l(n))
}

/// Exhaustive on purpose (no wildcard): a new variant does not compile here.
fn variant_name(k: &ExprKind) -> &'static str {
    use ExprKind as K;
    match k {
        K::IntLit { .. } => "IntLit",
        K::RealLit { .. } => "RealLit",
        K::StrLit { .. } => "StrLit",
        K::PkgScoped { .. } => "PkgScoped",
        K::Ident(_) => "Ident",
        K::Unary { .. } => "Unary",
        K::Binary { .. } => "Binary",
        K::Ternary { .. } => "Ternary",
        K::BitSelect { .. } => "BitSelect",
        K::PartSelect { .. } => "PartSelect",
        K::IndexedPart { .. } => "IndexedPart",
        K::Concat { .. } => "Concat",
        K::Replicate { .. } => "Replicate",
        K::Call { .. } => "Call",
        K::RandomizeWith(_) => "RandomizeWith",
        K::ArrayMethodWith(_) => "ArrayMethodWith",
        K::SysCall { .. } => "SysCall",
        K::Paren { .. } => "Paren",
        K::MinTypMax { .. } => "MinTypMax",
        K::New { .. } => "New",
        K::ClassNew { .. } => "ClassNew",
        K::Null => "Null",
        K::TimeLit { .. } => "TimeLit",
        K::NamedArg { .. } => "NamedArg",
        K::MethodCall { .. } => "MethodCall",
        K::Dollar => "Dollar",
        K::Dist { .. } => "Dist",
        K::Cast { .. } => "Cast",
        K::AssignPattern(_) => "AssignPattern",
        K::AssignPatternKeyed(_) => "AssignPatternKeyed",
        K::Error => "Error",
    }
}
const VARIANTS: usize = 31;

struct Row {
    e: Expr,
    kids: &'static [(ChildPos, &'static str)],
    regime: Regime,
}

fn row(kind: ExprKind, kids: &'static [(ChildPos, &'static str)], regime: Regime) -> Row {
    Row {
        e: ex(kind),
        kids,
        regime,
    }
}

fn table() -> Vec<Row> {
    use ChildPos::*;
    use ExprKind as K;
    let u = Regime::Uncond;
    vec![
        row(
            K::IntLit {
                kind: IntLitKind::Sized,
                raw: "4'b1010".into(),
                origin: LitOrigin::Source,
            },
            &[],
            u,
        ),
        row(
            K::RealLit {
                kind: RealLitKind::Fixed,
                raw: "1.5".into(),
            },
            &[],
            u,
        ),
        row(
            K::StrLit {
                raw: "\"s\"".into(),
            },
            &[],
            u,
        ),
        row(
            K::PkgScoped {
                pkg: Box::new(id("pkg")),
                name: id("p"),
            },
            &[],
            u,
        ),
        row(K::Ident(path(&["a", "b"])), &[], u),
        row(K::Null, &[], u),
        row(K::Dollar, &[], u),
        row(K::Error, &[], u),
        row(
            K::Unary {
                op: UnOp::Minus,
                operand: b("x"),
            },
            &[(Uncond, "x")],
            u,
        ),
        row(
            K::Binary {
                op: BinOp::Add,
                lhs: b("a"),
                rhs: b("b"),
            },
            &[(Uncond, "a"), (Uncond, "b")],
            u,
        ),
        row(
            K::Binary {
                op: BinOp::LogAnd,
                lhs: b("a"),
                rhs: b("b"),
            },
            &[(ShortCircuitLhs, "a"), (ShortCircuitRhs, "b")],
            Regime::ShortCircuit { short_on: false },
        ),
        row(
            K::Binary {
                op: BinOp::LogOr,
                lhs: b("a"),
                rhs: b("b"),
            },
            &[(ShortCircuitLhs, "a"), (ShortCircuitRhs, "b")],
            Regime::ShortCircuit { short_on: true },
        ),
        row(
            K::Ternary {
                cond: b("c"),
                then_e: b("t"),
                else_e: b("e"),
            },
            &[(TernaryCond, "c"), (TernaryThen, "t"), (TernaryElse, "e")],
            Regime::Ternary,
        ),
        row(
            K::BitSelect {
                base: b("v"),
                index: b("i"),
            },
            &[(Uncond, "v"), (Uncond, "i")],
            u,
        ),
        row(
            K::PartSelect {
                base: b("v"),
                msb: b("m"),
                lsb: b("l"),
            },
            &[(Uncond, "v"), (Uncond, "m"), (Uncond, "l")],
            u,
        ),
        row(
            K::IndexedPart {
                base: b("v"),
                offset: b("o"),
                width: b("w"),
                dir: PartDir::MinusColon,
            },
            &[(Uncond, "v"), (Uncond, "o"), (Uncond, "w")],
            u,
        ),
        row(K::Concat { parts: vec![] }, &[], u),
        row(
            K::Concat {
                parts: vec![l("p0"), l("p1"), l("p2")],
            },
            &[(Uncond, "p0"), (Uncond, "p1"), (Uncond, "p2")],
            u,
        ),
        row(
            K::Replicate {
                count: b("n"),
                value: vec![l("x"), l("y")],
            },
            &[(Uncond, "n"), (Uncond, "x"), (Uncond, "y")],
            u,
        ),
        row(
            K::Call {
                name: path(&["f"]),
                args: vec![],
            },
            &[],
            u,
        ),
        row(
            K::Call {
                name: path(&["f"]),
                args: vec![l("a0"), l("a1")],
            },
            &[(Uncond, "a0"), (Uncond, "a1")],
            u,
        ),
        row(
            K::RandomizeWith(Box::new(RandomizeWithExpr {
                name: path(&["obj", "randomize"]),
                args: vec![],
                constraints: vec![],
            })),
            &[],
            Regime::NoHoist,
        ),
        row(
            K::RandomizeWith(Box::new(RandomizeWithExpr {
                name: path(&["obj", "randomize"]),
                args: vec![l("a0")],
                constraints: vec![l("k0"), l("k1")],
            })),
            &[(NoHoist, "a0"), (NoHoist, "k0"), (NoHoist, "k1")],
            Regime::NoHoist,
        ),
        row(
            K::ArrayMethodWith(Box::new(ArrayMethodWithExpr {
                recv: path(&["q"]),
                method: id("sum"),
                iter_var: Some(id("it")),
                with_expr: l("w"),
            })),
            &[(NoHoist, "w")],
            Regime::NoHoist,
        ),
        row(
            K::SysCall {
                name: id("$display"),
                args: vec![l("a0"), l("a1")],
            },
            &[(Uncond, "a0"), (Uncond, "a1")],
            u,
        ),
        row(
            K::SysCall {
                name: id("$clog2"),
                args: vec![l("a0")],
            },
            &[(Uncond, "a0")],
            u,
        ),
        row(
            K::SysCall {
                name: id("$bits"),
                args: vec![l("a0")],
            },
            &[(Unevaluated, "a0")],
            Regime::Unevaluated,
        ),
        row(
            K::SysCall {
                name: id("$size"),
                args: vec![],
            },
            &[],
            Regime::Unevaluated,
        ),
        row(K::Paren { inner: b("x") }, &[(Uncond, "x")], u),
        row(
            K::MinTypMax {
                min: b("mn"),
                typ: b("ty"),
                max: b("mx"),
            },
            &[(NoHoist, "mn"), (NoHoist, "ty"), (NoHoist, "mx")],
            Regime::NoHoist,
        ),
        row(
            K::New {
                size: b("n"),
                src: None,
            },
            &[(Uncond, "n")],
            u,
        ),
        row(
            K::New {
                size: b("n"),
                src: Some(b("s")),
            },
            &[(Uncond, "n"), (Uncond, "s")],
            u,
        ),
        row(
            K::ClassNew {
                args: vec![l("a0"), l("a1")],
            },
            &[(Uncond, "a0"), (Uncond, "a1")],
            u,
        ),
        row(
            K::TimeLit {
                num: b("n"),
                unit_exp: -9,
            },
            &[(Uncond, "n")],
            u,
        ),
        row(
            K::NamedArg {
                formal: id("f"),
                value: None,
            },
            &[],
            u,
        ),
        row(
            K::NamedArg {
                formal: id("f"),
                value: Some(b("v")),
            },
            &[(Uncond, "v")],
            u,
        ),
        row(
            K::MethodCall {
                recv: b("r"),
                method: id("substr"),
                args: vec![l("a0"), l("a1")],
            },
            &[(Uncond, "r"), (Uncond, "a0"), (Uncond, "a1")],
            u,
        ),
        row(
            K::Dist {
                value: b("v"),
                items: vec![
                    DistItem {
                        lo: b("lo0"),
                        hi: None,
                        weight: b("w0"),
                        per_range: false,
                    },
                    DistItem {
                        lo: b("lo1"),
                        hi: Some(b("hi1")),
                        weight: b("w1"),
                        per_range: true,
                    },
                ],
            },
            &[
                (NoHoist, "v"),
                (NoHoist, "lo0"),
                (NoHoist, "w0"),
                (NoHoist, "lo1"),
                (NoHoist, "hi1"),
                (NoHoist, "w1"),
            ],
            Regime::NoHoist,
        ),
        row(
            K::Cast {
                target: CastTarget::Prim(CastPrim::Int),
                expr: b("x"),
            },
            &[(Uncond, "x")],
            u,
        ),
        row(
            K::Cast {
                target: CastTarget::Size(b("n")),
                expr: b("x"),
            },
            &[(Uncond, "n"), (Uncond, "x")],
            u,
        ),
        row(
            K::Cast {
                target: CastTarget::SigningParam {
                    shape_param: id("T$s"),
                },
                expr: b("x"),
            },
            &[(Uncond, "x")],
            u,
        ),
        row(
            K::AssignPattern(vec![l("p0"), l("p1")]),
            &[(Uncond, "p0"), (Uncond, "p1")],
            u,
        ),
        row(
            K::AssignPatternKeyed(vec![
                (AssignPatternKey::Default, l("d")),
                (AssignPatternKey::Member("m".into()), l("v")),
            ]),
            &[(Uncond, "d"), (Uncond, "v")],
            u,
        ),
    ]
}

#[test]
fn every_kind_lists_its_children_in_order_with_positions() {
    let mut covered = BTreeSet::new();
    for r in table() {
        covered.insert(variant_name(&r.e.kind));
        let mut got: Vec<(ChildPos, String)> = Vec::new();
        r.e.for_each_child(|pos, c| {
            let ExprKind::Ident(p) = &c.kind else {
                panic!("table children are named leaves, got {c:?}");
            };
            got.push((pos, p.segments[0].name.clone()));
        });
        let want: Vec<(ChildPos, String)> =
            r.kids.iter().map(|&(p, n)| (p, n.to_string())).collect();
        assert_eq!(got, want, "children of {:?}", r.e.kind);
        assert_eq!(r.e.regime(), r.regime, "regime of {:?}", r.e.kind);
    }
    assert_eq!(covered.len(), VARIANTS, "a variant has no row: {covered:?}");
}

/// A child is visited once per occurrence, and a leaf child's own walk visits nothing:
/// the enumeration is one level deep.
#[test]
fn enumeration_is_one_level_deep() {
    let inner = ex(ExprKind::Binary {
        op: BinOp::Add,
        lhs: b("a"),
        rhs: b("b"),
    });
    let outer = ex(ExprKind::Paren {
        inner: Box::new(inner),
    });
    let mut n = 0;
    outer.for_each_child(|_, c| {
        n += 1;
        assert!(matches!(c.kind, ExprKind::Binary { .. }));
    });
    assert_eq!(n, 1);
}

// ── §5.2 Q-SCOPEBIND B1-0, E-W3 for `Expr::for_each_name_leaf` and `data_type_parts` ──────────────
// The second producer is serde: a counting serializer over the derive-generated `Serialize` impl,
// which enters every field. Per row: the `Ident` structs of the instance less those of its children
// (`for_each_child`) == the leaves the leaf fn yields (an `Ident` 1, a path its segments, `Absent` 0).

/// Counts the `Ident` structs serde meets.
struct IdentCount(usize);
#[derive(Debug)]
struct CountErr;
impl std::fmt::Display for CountErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("count error")
    }
}
impl std::error::Error for CountErr {}
impl serde::ser::Error for CountErr {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        CountErr
    }
}
impl serde::Serializer for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;
    fn serialize_bool(self, _: bool) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i8(self, _: i8) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i16(self, _: i16) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i32(self, _: i32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i64(self, _: i64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u8(self, _: u8) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u16(self, _: u16) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u32(self, _: u32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u64(self, _: u64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_f32(self, _: f32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_f64(self, _: f64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_char(self, _: char) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_str(self, _: &str) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_none(self) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_some<T: ?Sized + serde::Serialize>(self, v: &T) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
    ) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, CountErr> {
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, CountErr> {
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, CountErr> {
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self, CountErr> {
        Ok(self)
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, CountErr> {
        Ok(self)
    }
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, CountErr> {
        self.0 += usize::from(name == "Ident");
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self, CountErr> {
        Ok(self)
    }
}
impl serde::ser::SerializeSeq for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_element<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}
impl serde::ser::SerializeTuple for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_element<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}
impl serde::ser::SerializeTupleStruct for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}
impl serde::ser::SerializeTupleVariant for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}
impl serde::ser::SerializeMap for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_key<T: ?Sized + serde::Serialize>(&mut self, k: &T) -> Result<(), CountErr> {
        k.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + serde::Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}
impl serde::ser::SerializeStruct for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + serde::Serialize>(
        &mut self,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}
impl serde::ser::SerializeStructVariant for &mut IdentCount {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + serde::Serialize>(
        &mut self,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        Ok(())
    }
}

fn idents_of<T: serde::Serialize>(v: &T) -> usize {
    let mut c = IdentCount(0);
    v.serialize(&mut c).expect("the counter does not fail");
    c.0
}

/// The rows of `table()` plus the name shapes it does not hold: a named cast, an array method
/// with the implicit `item`, a call, a named argument, a method call, a package-scoped name.
fn ew3_rows() -> Vec<Expr> {
    let mut v: Vec<Expr> = table().into_iter().map(|r| r.e).collect();
    use ExprKind as K;
    v.push(ex(K::Cast {
        target: CastTarget::Named(path(&["pkg", "t"])),
        expr: b("x"),
    }));
    v.push(ex(K::ArrayMethodWith(Box::new(ArrayMethodWithExpr {
        recv: path(&["u", "q"]),
        method: id("sum"),
        iter_var: None,
        with_expr: l("w"),
    }))));
    v.push(ex(K::NamedArg {
        formal: id("f"),
        value: Some(b("v")),
    }));
    v.push(ex(K::NamedArg {
        formal: id("f"),
        value: None,
    }));
    v.push(ex(K::MethodCall {
        recv: b("o"),
        method: id("m"),
        args: vec![l("a")],
    }));
    v
}

#[test]
fn ew3_name_leaves_are_the_idents_beside_the_children() {
    let mut covered = BTreeSet::new();
    let mut yielded = 0usize;
    for e in ew3_rows() {
        covered.insert(variant_name(&e.kind));
        let mut kids = 0;
        e.for_each_child(|_, c| kids += idents_of(c));
        let mut leaves = 0;
        e.for_each_name_leaf(|_, leaf| {
            yielded += 1;
            leaves += match leaf {
                NameLeaf::Ident(_) => 1,
                NameLeaf::Path(p) => p.segments.len(),
                NameLeaf::Absent => 0,
            };
        });
        assert_eq!(
            idents_of(&e) - kids,
            leaves,
            "E-W3: the name leaves of {:?} are not the Idents beside its children",
            e.kind
        );
    }
    assert_eq!(covered.len(), VARIANTS, "a variant has no row: {covered:?}");
    // which position each leaf carries is C-USES' and HT-COVER v1's (elaborate), against the pinned rows
    assert!(yielded > 0, "E-W3: no name leaf yielded");
}

/// `data_type_parts` hands on the range and the further packed dimensions, the serde Idents of
/// the type all under them.
#[test]
fn ew3_data_type_parts_hand_on_every_expression() {
    let rg = |m: &str, n: &str| Range {
        msb: l(m),
        lsb: l(n),
        span: sp(),
    };
    let t = DataType::new_net(
        NetVarKind::Logic,
        false,
        Some(rg("a", "b")),
        vec![rg("c", "d")],
    );
    let (range, packed) = data_type_parts(&t);
    let parts = range.map_or(0, idents_of) + packed.map_or(0, |p| p.iter().map(idents_of).sum());
    assert!(parts > 0, "the case holds an identifier in a part");
    assert_eq!(
        idents_of(&t),
        parts,
        "E-W3: a DataType part holds an Ident the fn does not hand on"
    );
}
