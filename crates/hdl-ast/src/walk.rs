//! The children of an [`Expr`] — the one place that knows which sub-expressions each
//! [`ExprKind`] variant holds, in which order they are evaluated, and under what
//! condition.
//!
//! Every walker that descends an expression filters this enumeration rather than
//! spelling its own match over the variants. Seven walkers used to spell their own,
//! and a rule added to one walk did not reach the others. The match in [`children`]
//! has no wildcard arm, so a new variant does not compile until its children are
//! listed here, and every walker built on [`Expr::for_each_child`] then sees them.
//!
//! Functions and plain enums only: nothing here derives `SchemaHash`, so the `.vu`
//! root is untouched by this module.

use crate::{BinOp, CastTarget, Expr, ExprKind};

/// How one child is evaluated relative to its parent.
///
/// The classes are the ones the general hoister models (`elaborate`'s `hoist::Shape`).
/// Children are visited in the left-to-right order iverilog evaluates them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildPos {
    /// Evaluated unconditionally, exactly once, in visit order.
    Uncond,
    /// The left operand of `&&` / `||`: unconditional; its truth decides whether the
    /// right operand runs (IEEE 1800 §11.4.7).
    ShortCircuitLhs,
    /// The right operand of `&&` / `||`: evaluated only when the left operand does
    /// not decide the result.
    ShortCircuitRhs,
    /// `c` in `c ? t : e`: unconditional.
    TernaryCond,
    /// `t` in `c ? t : e`: evaluated unless `c` is definitely false. An x `c`
    /// evaluates both arms (§11.4.11).
    TernaryThen,
    /// `e` in `c ? t : e`: evaluated unless `c` is definitely true.
    TernaryElse,
    /// Evaluated, but not exactly once in source order: one of `min:typ:max` is
    /// chosen, a `with` clause runs per element, a `dist` and a `randomize() with`
    /// argument or constraint belong to the solver.
    NoHoist,
    /// Not evaluated at all: an operand of a system function that reports a property
    /// of its operand's type ([`crate::sysfn::does_not_evaluate`]).
    Unevaluated,
}

/// How a node evaluates its children as a whole — [`ChildPos`] for the node rather
/// than for one child, so it is defined for a node with no children too (an empty
/// `randomize() with {}` is still a solver node).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Regime {
    /// Every child is [`ChildPos::Uncond`]. Every leaf has this regime.
    Uncond,
    /// `&&` / `||`. `short_on` is the left operand's truth that skips the right
    /// operand: `false` for `&&`, `true` for `||`.
    ShortCircuit { short_on: bool },
    /// `c ? t : e`.
    Ternary,
    /// Every child is [`ChildPos::NoHoist`].
    NoHoist,
    /// Every child is [`ChildPos::Unevaluated`].
    Unevaluated,
}

impl Expr {
    /// Calls `f` once for each direct child sub-expression, in evaluation order, with
    /// the child's [`ChildPos`]. A caller that needs a subset filters on the position
    /// or on its own `self.kind`; it does not list children itself.
    pub fn for_each_child<'a>(&'a self, mut f: impl FnMut(ChildPos, &'a Expr)) {
        children(self, &mut f);
    }

    /// This node's [`Regime`].
    pub fn regime(&self) -> Regime {
        children(self, &mut |_, _| {})
    }
}

/// The single exhaustive match. Visits `e`'s children through `f` and returns the
/// node's regime. NO wildcard arm: a new `ExprKind` variant fails to compile here.
fn children<'a, F: FnMut(ChildPos, &'a Expr)>(e: &'a Expr, f: &mut F) -> Regime {
    use ChildPos as P;
    use ExprKind as K;
    match &e.kind {
        K::IntLit { .. }
        | K::RealLit { .. }
        | K::StrLit { .. }
        | K::PkgScoped { .. }
        | K::Ident(_)
        | K::Null
        | K::Dollar
        | K::Error => Regime::Uncond,
        K::Unary { operand, .. } => {
            f(P::Uncond, operand);
            Regime::Uncond
        }
        K::Binary { op, lhs, rhs } => match op {
            BinOp::LogAnd | BinOp::LogOr => {
                f(P::ShortCircuitLhs, lhs);
                f(P::ShortCircuitRhs, rhs);
                Regime::ShortCircuit {
                    short_on: matches!(op, BinOp::LogOr),
                }
            }
            _ => {
                f(P::Uncond, lhs);
                f(P::Uncond, rhs);
                Regime::Uncond
            }
        },
        K::Ternary {
            cond,
            then_e,
            else_e,
        } => {
            f(P::TernaryCond, cond);
            f(P::TernaryThen, then_e);
            f(P::TernaryElse, else_e);
            Regime::Ternary
        }
        K::BitSelect { base, index } => {
            f(P::Uncond, base);
            f(P::Uncond, index);
            Regime::Uncond
        }
        K::PartSelect { base, msb, lsb } => {
            f(P::Uncond, base);
            f(P::Uncond, msb);
            f(P::Uncond, lsb);
            Regime::Uncond
        }
        K::IndexedPart {
            base,
            offset,
            width,
            ..
        } => {
            f(P::Uncond, base);
            f(P::Uncond, offset);
            f(P::Uncond, width);
            Regime::Uncond
        }
        K::Concat { parts } => {
            parts.iter().for_each(|c| f(P::Uncond, c));
            Regime::Uncond
        }
        // `{n{x,y}}`: the count, then the repeated elements.
        K::Replicate { count, value } => {
            f(P::Uncond, count);
            value.iter().for_each(|c| f(P::Uncond, c));
            Regime::Uncond
        }
        K::Call { args, .. } | K::ClassNew { args } => {
            args.iter().for_each(|c| f(P::Uncond, c));
            Regime::Uncond
        }
        K::SysCall { name, args } => {
            if crate::sysfn::does_not_evaluate(&name.name) {
                args.iter().for_each(|c| f(P::Unevaluated, c));
                Regime::Unevaluated
            } else {
                args.iter().for_each(|c| f(P::Uncond, c));
                Regime::Uncond
            }
        }
        K::MethodCall { recv, args, .. } => {
            f(P::Uncond, recv);
            args.iter().for_each(|c| f(P::Uncond, c));
            Regime::Uncond
        }
        K::Paren { inner } => {
            f(P::Uncond, inner);
            Regime::Uncond
        }
        // `N'(e)`: the width expression is a child too, ahead of the operand.
        K::Cast { target, expr } => {
            if let CastTarget::Size(n) = target {
                f(P::Uncond, n);
            }
            f(P::Uncond, expr);
            Regime::Uncond
        }
        K::AssignPattern(parts) => {
            parts.iter().for_each(|c| f(P::Uncond, c));
            Regime::Uncond
        }
        // The keys are names, not expressions; only the values are children.
        K::AssignPatternKeyed(kv) => {
            kv.iter().for_each(|(_, c)| f(P::Uncond, c));
            Regime::Uncond
        }
        K::NamedArg { value, .. } => {
            if let Some(v) = value {
                f(P::Uncond, v);
            }
            Regime::Uncond
        }
        K::New { size, src } => {
            f(P::Uncond, size);
            if let Some(s) = src {
                f(P::Uncond, s);
            }
            Regime::Uncond
        }
        K::TimeLit { num, .. } => {
            f(P::Uncond, num);
            Regime::Uncond
        }
        K::MinTypMax { min, typ, max } => {
            f(P::NoHoist, min);
            f(P::NoHoist, typ);
            f(P::NoHoist, max);
            Regime::NoHoist
        }
        // The sampled value, then each item's `lo`, optional `hi` and weight.
        K::Dist { value, items } => {
            f(P::NoHoist, value);
            for it in items {
                f(P::NoHoist, &it.lo);
                if let Some(hi) = &it.hi {
                    f(P::NoHoist, hi);
                }
                f(P::NoHoist, &it.weight);
            }
            Regime::NoHoist
        }
        K::RandomizeWith(rw) => {
            rw.args.iter().for_each(|c| f(P::NoHoist, c));
            rw.constraints.iter().for_each(|c| f(P::NoHoist, c));
            Regime::NoHoist
        }
        K::ArrayMethodWith(am) => {
            f(P::NoHoist, &am.with_expr);
            Regime::NoHoist
        }
    }
}

// ── §5.2 Q-SCOPEBIND B1-0: where a name sits ─────────────────────────────────────────
// The position of every identifier holder, the kind of every declared-name leaf, the name
// leaves an `ExprKind` node holds in its own fields (beside the sub-expressions `children`
// lists), and the one destructuring of the opaque `DataType`. Plain enums and fns: no
// `SchemaHash`, no serde. Read by `elaborate`'s debug-only record (lexscope/body.rs) and
// its certifies (block_local/certify.rs), which compare them with a derive-serde count of
// the same tree ; no production walk reads them.

use crate::{DataType, HierPath, Ident, Range};

/// A position row: the (type, variant, field) of hdl-ast that holds an `Ident` or a
/// `HierPath`, one variant per such field (the `String` holders are not positions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdentPos {
    ArrayMethodWithExprIterVar,
    ArrayMethodWithExprMethod,
    ArrayMethodWithExprRecv,
    CastTargetNamed,
    CastTargetSigningParamShapeParam,
    DeclNameName,
    EnumLabelName,
    ExprKindCallName,
    ExprKindIdent,
    ExprKindMethodCallMethod,
    ExprKindNamedArgFormal,
    ExprKindPkgScopedName,
    ExprKindPkgScopedPkg,
    ExprKindSysCallName,
    FunctionDefName,
    LvalueIdent,
    NetVarDeclClassType,
    NetVarDeclShapeParam,
    RandomizeWithExprName,
    SequenceInstanceName,
    SequenceMatchItemAssigns,
    StmtBlockLabel,
    StmtDisableTarget,
    StmtEventTriggerName,
    StmtForkLabel,
    StmtRandomizeWithName,
    StmtSysTaskCallName,
    StmtUserTaskCallName,
    StructMemberName,
    SvaLocalDeclName,
    TaskDefName,
    TfPortName,
    TfPortShapeParam,
    TypedefDeclName,
}

impl IdentPos {
    /// The row as the grounding prints it: (type, variant or `-`, field ; a tuple or newtype
    /// variant's field is its index).
    pub fn row(self) -> (&'static str, &'static str, &'static str) {
        use IdentPos as P;
        match self {
            P::ArrayMethodWithExprIterVar => ("ArrayMethodWithExpr", "-", "iter_var"),
            P::ArrayMethodWithExprMethod => ("ArrayMethodWithExpr", "-", "method"),
            P::ArrayMethodWithExprRecv => ("ArrayMethodWithExpr", "-", "recv"),
            P::CastTargetNamed => ("CastTarget", "Named", "0"),
            P::CastTargetSigningParamShapeParam => ("CastTarget", "SigningParam", "shape_param"),
            P::DeclNameName => ("DeclName", "-", "name"),
            P::EnumLabelName => ("EnumLabel", "-", "name"),
            P::ExprKindCallName => ("ExprKind", "Call", "name"),
            P::ExprKindIdent => ("ExprKind", "Ident", "0"),
            P::ExprKindMethodCallMethod => ("ExprKind", "MethodCall", "method"),
            P::ExprKindNamedArgFormal => ("ExprKind", "NamedArg", "formal"),
            P::ExprKindPkgScopedName => ("ExprKind", "PkgScoped", "name"),
            P::ExprKindPkgScopedPkg => ("ExprKind", "PkgScoped", "pkg"),
            P::ExprKindSysCallName => ("ExprKind", "SysCall", "name"),
            P::FunctionDefName => ("FunctionDef", "-", "name"),
            P::LvalueIdent => ("Lvalue", "Ident", "0"),
            P::NetVarDeclClassType => ("NetVarDecl", "-", "class_type"),
            P::NetVarDeclShapeParam => ("NetVarDecl", "-", "shape_param"),
            P::RandomizeWithExprName => ("RandomizeWithExpr", "-", "name"),
            P::SequenceInstanceName => ("Sequence", "Instance", "name"),
            P::SequenceMatchItemAssigns => ("Sequence", "MatchItem", "assigns"),
            P::StmtBlockLabel => ("Stmt", "Block", "label"),
            P::StmtDisableTarget => ("Stmt", "Disable", "target"),
            P::StmtEventTriggerName => ("Stmt", "EventTrigger", "name"),
            P::StmtForkLabel => ("Stmt", "Fork", "label"),
            P::StmtRandomizeWithName => ("Stmt", "RandomizeWith", "name"),
            P::StmtSysTaskCallName => ("Stmt", "SysTaskCall", "name"),
            P::StmtUserTaskCallName => ("Stmt", "UserTaskCall", "name"),
            P::StructMemberName => ("StructMember", "-", "name"),
            P::SvaLocalDeclName => ("SvaLocalDecl", "-", "name"),
            P::TaskDefName => ("TaskDef", "-", "name"),
            P::TfPortName => ("TfPort", "-", "name"),
            P::TfPortShapeParam => ("TfPort", "-", "shape_param"),
            P::TypedefDeclName => ("TypedefDecl", "-", "name"),
        }
    }
}

/// The kind of a declared-name leaf: (the leaf's type.field, its boundary class), one
/// variant per key. A kind carries no spelling, span or carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameKind {
    WithIter,
    DeclRoot,
    DeclStmt,
    EnumLabel,
    FunctionName,
    BlockLabel,
    ForkLabel,
    StructMember,
    SvaLocal,
    TaskName,
    TfPort,
    TypedefName,
}

impl NameKind {
    /// The key text: `type.field` (a struct variant `type::variant.field`) `@` the class of the
    /// nearest enclosing boundary node (`ROOT` for a root definition, `Stmt`, `Expr`).
    pub fn key(self) -> &'static str {
        use NameKind as N;
        match self {
            N::WithIter => "ArrayMethodWithExpr.iter_var@Expr",
            N::DeclRoot => "DeclName.name@ROOT",
            N::DeclStmt => "DeclName.name@Stmt",
            N::EnumLabel => "EnumLabel.name@ROOT",
            N::FunctionName => "FunctionDef.name@ROOT",
            N::BlockLabel => "Stmt::Block.label@Stmt",
            N::ForkLabel => "Stmt::Fork.label@Stmt",
            N::StructMember => "StructMember.name@ROOT",
            N::SvaLocal => "SvaLocalDecl.name@Stmt",
            N::TaskName => "TaskDef.name@ROOT",
            N::TfPort => "TfPort.name@ROOT",
            N::TypedefName => "TypedefDecl.name@ROOT",
        }
    }
}

/// What a name position holds: an `Ident` holder's `Ident`, a `HierPath` holder's path (its
/// segments are the leaves), or nothing for an `Option<Ident>` that is `None`.
#[derive(Debug, Clone, Copy)]
pub enum NameLeaf<'a> {
    Ident(&'a Ident),
    Path(&'a HierPath),
    Absent,
}

impl Expr {
    /// Calls `f` once for each name position this node holds in its own fields and in the
    /// non-`Expr` values `children` flattens on the way to its sub-expressions (a cast target,
    /// a `randomize() with`, an array method's `with`), with the position. It yields no
    /// sub-expression: those are [`Expr::for_each_child`]'s. An array method's `iter_var` comes
    /// first, `Absent` when the iterator is the implicit `item`.
    pub fn for_each_name_leaf<'a>(&'a self, mut f: impl FnMut(IdentPos, NameLeaf<'a>)) {
        use ExprKind as K;
        use IdentPos as P;
        match &self.kind {
            K::IntLit {
                kind: _,
                raw: _,
                origin: _,
            }
            | K::RealLit { kind: _, raw: _ }
            | K::StrLit { raw: _ } => {}
            K::PkgScoped { pkg, name } => {
                f(P::ExprKindPkgScopedPkg, NameLeaf::Ident(pkg));
                f(P::ExprKindPkgScopedName, NameLeaf::Ident(name));
            }
            K::Ident(p) => f(P::ExprKindIdent, NameLeaf::Path(p)),
            K::Unary { op: _, operand: _ }
            | K::Binary {
                op: _,
                lhs: _,
                rhs: _,
            }
            | K::Ternary {
                cond: _,
                then_e: _,
                else_e: _,
            }
            | K::BitSelect { base: _, index: _ }
            | K::PartSelect {
                base: _,
                msb: _,
                lsb: _,
            }
            | K::IndexedPart {
                base: _,
                offset: _,
                width: _,
                dir: _,
            }
            | K::Concat { parts: _ }
            | K::Replicate { count: _, value: _ } => {}
            K::Call { name, args: _ } => f(P::ExprKindCallName, NameLeaf::Path(name)),
            K::RandomizeWith(rw) => f(P::RandomizeWithExprName, NameLeaf::Path(&rw.name)),
            K::ArrayMethodWith(am) => {
                match &am.iter_var {
                    Some(i) => f(P::ArrayMethodWithExprIterVar, NameLeaf::Ident(i)),
                    None => f(P::ArrayMethodWithExprIterVar, NameLeaf::Absent),
                }
                f(P::ArrayMethodWithExprRecv, NameLeaf::Path(&am.recv));
                f(P::ArrayMethodWithExprMethod, NameLeaf::Ident(&am.method));
            }
            K::SysCall { name, args: _ } => f(P::ExprKindSysCallName, NameLeaf::Ident(name)),
            K::Paren { inner: _ }
            | K::MinTypMax {
                min: _,
                typ: _,
                max: _,
            }
            | K::New { size: _, src: _ }
            | K::ClassNew { args: _ }
            | K::Null
            | K::TimeLit {
                num: _,
                unit_exp: _,
            } => {}
            K::NamedArg { formal, value: _ } => {
                f(P::ExprKindNamedArgFormal, NameLeaf::Ident(formal))
            }
            K::MethodCall {
                recv: _,
                method,
                args: _,
            } => f(P::ExprKindMethodCallMethod, NameLeaf::Ident(method)),
            K::Dollar | K::Dist { value: _, items: _ } => {}
            K::Cast { target, expr: _ } => match target {
                CastTarget::Prim(_) | CastTarget::Signing { signed: _ } | CastTarget::Size(_) => {}
                CastTarget::Named(p) => f(P::CastTargetNamed, NameLeaf::Path(p)),
                CastTarget::SigningParam { shape_param } => f(
                    P::CastTargetSigningParamShapeParam,
                    NameLeaf::Ident(shape_param),
                ),
            },
            K::AssignPattern(_) | K::AssignPatternKeyed(_) | K::Error => {}
        }
    }
}

/// The one destructuring of `DataType`, whose `kind`, `signing` and `packed` are private to
/// hdl-ast: every field named, no rest, so a new field does not compile here until it is
/// named. Hands on the parts that hold an expression: the range and the further packed
/// dimensions.
pub fn data_type_parts(ty: &DataType) -> (Option<&Range>, Option<&[Range]>) {
    let DataType {
        kind: _,
        signing: _,
        signed: _,
        range,
        packed,
    } = ty;
    (range.as_ref(), packed.as_deref())
}
