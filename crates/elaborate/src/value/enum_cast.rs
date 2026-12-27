//! A cast to an enum type in the constant domain.
//!
//! The parser spells `e_t'(x)` as `signed'|unsigned'(W'(K'(W'(x))))`
//! (`hdl-parser/src/enum_cast.rs`), where `K` is the enum's own base keyword, or `longint`
//! for a 2-state vector base. A vector base folds as any cast to a vector type does. A
//! cast to a keyword-based enum (`enum {…}`, `enum byte {…}`) has one evaluator, the bit
//! walk (REG, `const_wide.rs`), because the walks beside it lose what the expression
//! around the cast needs: IN has no width and no sign, CTX sizes a name by an inferred
//! width.
//!
//! * IN declines such a cast, and so does every REG name resolver but this file's; each
//!   counts it ([`EnumReads`]).
//! * The HEAD of a walk (the entry no other entry is inside of) asks the bit walk for the whole
//!   expression, with [`Elaborator::enum_leaf_bits`] for its leaves: before the walk
//!   ([`Elaborator::folds_first`]), and in a design whose constants have no types (its casts stand in
//!   a net's range or a function's body) after a walk that declined and did read one. It folds at
//!   the declared width where the place has one, at the expression's own where the place is
//!   self-determined, and elsewhere only if a wider context gives the same value
//!   ([`Elaborator::fits_its_width`]). Where it has no value the walk answers, if it did not read one
//!   (`EN ? q_t'(x) : -1` with EN 0). The bound of a declared range has its own head
//!   ([`Elaborator::apart_from_walks`]); an expression in a function's body has none, since the bit
//!   walk does not see the function's names.
//! * The same fold gives an untyped parameter its type ([`Elaborator::enum_cast_type`]), and any
//!   parameter its value ([`Elaborator::enum_init`]).
//! * It compares the expressions of the generate `case`s of a design whose constants have types, where
//!   each has a size ([`Elaborator::enum_case_hits`]).
//!
//! The type of a constant comes from the text of its declaration, and of the override in the scope it
//! stands in, by the same fold ([`Elaborator::typed_const`]). The recorded one is not a fact everywhere:
//! under an override by a call it is the default's, `int unsigned f(…)` is signed there, `f(2) + 1` has none
//! and a `parameter T P` has the sign of `T`'s default. All other readers keep to it. So a constant has two
//! types in a design whose constant text holds such a cast, and only there. Where the design has an answer
//! without these casts only the `case`s over one read the second (`enum_first.rs`).
//!
//! A leaf without a width and a sign declines, under such a cast too, and the place refuses.

use super::enum_first::{hidden_enum_cast, holds_hidden};
use crate::*;
use std::cell::Cell;

/// The keyword-based enum casts the constant walks met, and whether one is running.
#[derive(Default)]
pub(crate) struct EnumReads {
    met: Cell<u32>,
    walking: Cell<bool>,
    /// The constants have a type and a value for these casts ([`Elaborator::typed_const`]).
    typed: bool,
    /// The casts of the constant text are hidden (`enum_first.rs`): only a generate `case` reads the types.
    hidden: bool,
    /// The marks of the constants of each package.
    pkg: BTreeMap<String, BTreeMap<String, TypeMark>>,
}

/// The type and the value of an override, in the scope it stands in ([`Elaborator::typed_given`]).
#[derive(Clone)]
pub(crate) struct TypedGiven {
    pub(crate) value: WideBits,
    /// It is the same number in a context of any width.
    anywhere: bool,
}

impl TypedGiven {
    /// Those of a literal.
    pub(crate) fn literal(value: WideBits) -> Option<Self> {
        let known = !bp_any_unknown(&value.0, value.1);
        known.then_some(TypedGiven {
            value,
            anywhere: true,
        })
    }
}

impl EnumReads {
    pub(crate) fn new(typed: bool, hidden: bool) -> Self {
        EnumReads {
            typed,
            hidden,
            ..Self::default()
        }
    }

    pub(crate) fn typed(&self) -> bool {
        self.typed
    }

    pub(crate) fn hidden(&self) -> bool {
        self.hidden
    }

    /// What is known of the type of the constant `name` of `pkg`, where that is not the recorded one.
    pub(crate) fn note_of_package(&mut self, pkg: &str, name: &str, mark: &TypeMark) {
        if *mark != TypeMark::default() {
            let of = self.pkg.entry(pkg.to_string()).or_default();
            of.insert(name.to_string(), mark.clone());
        }
    }

    pub(crate) fn of_package(&self, pkg: &str, name: &str) -> Option<&TypeMark> {
        self.pkg.get(pkg)?.get(name)
    }
}

/// The nodes one bit walk may visit. It folds a self-determined operand that is an operator
/// twice per visit, so nesting those doubles its work each time.
const FOLD_LIMIT: u32 = 1 << 14;

/// `K'(W'(x))` under a size cast of the same `W` (`same` answers for the inner width):
/// the inner size cast and `K`.
pub(crate) fn sized_enum_cast(
    operand: &ast::Expr,
    same: impl Fn(&ast::Expr) -> bool,
) -> Option<(&ast::Expr, ast::CastPrim)> {
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Prim(p),
        expr: sized,
    } = &operand.kind
    else {
        return None;
    };
    match &sized.kind {
        ast::ExprKind::Cast {
            target: ast::CastTarget::Size(m),
            ..
        } if same(m) => Some((sized, *p)),
        _ => None,
    }
}

/// `x`, `K` and the sign of a cast to an enum whose base is a keyword type with no range (`enum {…}`,
/// `enum byte {…}`): the two literal widths agree with `K`'s own, and the inner casts have
/// one span. No written `K'(W'(x))` has, nor the cast to `enum bit [63:0]`, whose widths and
/// `K` are those of `enum longint`: the parser gives its `K'` cast another span.
pub(super) fn keyword_enum_cast(e: &ast::Expr) -> Option<(&ast::Expr, ast::CastPrim, bool)> {
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Signing { signed },
        expr,
    } = &e.kind
    else {
        return None;
    };
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Size(n),
        expr: known,
    } = &expr.kind
    else {
        return None;
    };
    // Widths last: reading a literal costs more than the rest of the test.
    let (sized, p) = sized_enum_cast(known, |_| true)?;
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Size(m),
        expr: x,
    } = &sized.kind
    else {
        return None;
    };
    if known.span != sized.span {
        return None;
    }
    let own = Some(i64::from(cast_prim_wsign(p)?.0));
    (const_eval_i64_lit(n) == own && const_eval_i64_lit(m) == own).then_some((x, p, *signed))
}

/// The width and sign of a [`keyword_enum_cast`].
pub(crate) fn keyword_enum_type(e: &ast::Expr) -> Option<(u32, bool)> {
    let (_, p, signed) = keyword_enum_cast(e)?;
    Some((cast_prim_wsign(p)?.0, signed))
}

pub(crate) fn is_keyword_enum_cast(e: &ast::Expr) -> bool {
    keyword_enum_cast(e).is_some()
}

/// A cast to a keyword-based enum anywhere in `e`, a call's arguments included. It is asked of the whole
/// constant text of every design, whose nodes are mostly literals and names: those first.
pub(crate) fn holds_enum_cast(e: &ast::Expr) -> bool {
    if let ast::ExprKind::IntLit { .. } | ast::ExprKind::Ident(_) = e.kind {
        return false;
    }
    let mut found = is_keyword_enum_cast(e);
    if !found {
        e.for_each_child(|_, c| found = found || holds_enum_cast(c));
    }
    found
}

/// Child `i` of `e`, in evaluation order, takes the width and sign of the region `e` is in
/// (IEEE 1800-2017 §11.6.1, Table 11-21).
fn in_region(e: &ast::Expr, i: usize) -> bool {
    match &e.kind {
        ast::ExprKind::Paren { .. } => true,
        ast::ExprKind::Unary { op, .. } => {
            matches!(op, ast::UnOp::Plus | ast::UnOp::Minus | ast::UnOp::BitNot)
        }
        ast::ExprKind::Binary { op, .. } => {
            let own_right = matches!(
                op,
                ast::BinOp::Pow
                    | ast::BinOp::Shl
                    | ast::BinOp::Shr
                    | ast::BinOp::AShl
                    | ast::BinOp::AShr
            );
            binop_result_is_context_determined(*op) && (i == 0 || !own_right)
        }
        ast::ExprKind::Ternary { .. } => i > 0,
        _ => false,
    }
}

/// The operands of `e` in its region.
fn region_operands(e: &ast::Expr) -> Vec<&ast::Expr> {
    let mut v = Vec::new();
    let mut i = 0;
    e.for_each_child(|_, c| {
        if in_region(e, i) {
            v.push(c);
        }
        i += 1;
    });
    v
}

/// A cast to a keyword-based enum that gives the region `e` its type.
pub(crate) fn region_holds_enum_cast(e: &ast::Expr) -> bool {
    is_keyword_enum_cast(e) || region_operands(e).into_iter().any(region_holds_enum_cast)
}

fn is_op(e: &ast::Expr, op: ast::BinOp) -> bool {
    matches!(&e.kind, ast::ExprKind::Binary { op: o, .. } if *o == op)
}

/// Whether every operand of the region `e` is `width` bits wide or under a `**` with a signed base,
/// and whether every one is signed.
fn operands_are(e: &ast::Expr, width: u32, name: WideNameFn) -> (bool, bool) {
    let ops = region_operands(e);
    if ops.is_empty() {
        return fold_bits_at(e, 0, name).map_or((false, false), |(_, w, sg)| (w == width, sg));
    }
    let (mut wide, mut signed) = (true, true);
    for o in ops {
        let (w, sg) = operands_are(o, width, name);
        wide &= w;
        signed &= sg;
    }
    (wide || (is_op(e, ast::BinOp::Pow) && signed), signed)
}

/// The width of the longest unsized literal above 32 bits among the operands of the region `e`.
/// IEEE 1800-2017 §5.7.1 says "at least 32": here and in iverilog a decimal one has a bit for its
/// sign too, in verilator it has not.
fn long_unsized(e: &ast::Expr) -> Option<u32> {
    match &e.kind {
        ast::ExprKind::IntLit { kind, raw, .. } if *kind != ast::IntLitKind::Sized => {
            parse_int_literal(raw, *kind)
                .map(|cv| cv.width)
                .filter(|&w| w > 32)
        }
        _ => region_operands(e)
            .into_iter()
            .filter_map(long_unsized)
            .max(),
    }
}

/// How many nodes a bit walk visits for `e`, from above (saturating).
fn fold_cost(e: &ast::Expr) -> u32 {
    let compares = matches!(&e.kind, ast::ExprKind::Binary { op, .. }
        if !binop_result_is_context_determined(*op));
    let mut n = 1u32;
    let mut i = 0;
    e.for_each_child(|_, c| {
        let again = u32::from(!wide_top_is_self_determined(c)) + u32::from(compares);
        let visits = if in_region(e, i) { 1 } else { 1 + again };
        n = n.saturating_add(fold_cost(c).saturating_mul(visits));
        i += 1;
    });
    n
}

impl Elaborator<'_> {
    /// `e` is a cast to a keyword-based enum: a walk met it, and declines it.
    pub(crate) fn meets_enum_cast(&self, e: &ast::Expr) -> bool {
        let is = is_keyword_enum_cast(e);
        if is {
            let met = &self.enum_reads.met;
            met.set(met.get().wrapping_add(1));
        }
        is
    }

    /// A walk without an arm for `e` (`$signed(…)`, `signed'(…)` over a cast) declines it: an
    /// enum cast in it counts as met.
    #[cold]
    pub(crate) fn declines_over_enum_cast(&self, e: &ast::Expr) -> Option<i64> {
        if holds_enum_cast(e) {
            let met = &self.enum_reads.met;
            met.set(met.get().wrapping_add(1));
        }
        None
    }

    /// Run a constant walk. The flag says that it is the head and declined where it read an enum
    /// cast. The operands it took before that (`(32'hffffffff + 32'd1) + e_t'(0)`) then leave no
    /// doubt for `respell.rs`.
    #[inline]
    pub(crate) fn walk_enum_casts<T>(
        &self,
        walk: impl FnOnce() -> T,
        declined: impl FnOnce(&T) -> bool,
    ) -> (T, bool) {
        let EnumReads { met, walking, .. } = &self.enum_reads;
        let inside = walking.replace(true);
        let (before, doubts) = (met.get(), self.respell.doubts());
        let r = walk();
        walking.set(inside);
        let read = !inside && met.get() != before && declined(&r);
        if read {
            self.respell.walk_unused(doubts);
        }
        (r, read)
    }

    /// Run `walk` over an expression of its own (a declared range's bound), with a head of its
    /// own, inside whatever walk asked for it: a formal's range is no part of the call around it.
    #[inline]
    pub(crate) fn apart_from_walks<T>(&self, walk: impl FnOnce() -> T) -> T {
        let walking = &self.enum_reads.walking;
        let inside = walking.replace(false);
        let r = walk();
        walking.set(inside);
        r
    }

    /// Is `e`, at the head of a walk, one to fold first? In a design whose constants have types, one with
    /// a cast of this file in its text: a walk takes the arm of `EN ? KI : m_t'(7)` without the type of
    /// the other one, and extends a negative `KI` by its own sign.
    #[inline]
    pub(crate) fn folds_first(&self, e: &ast::Expr) -> bool {
        let EnumReads { typed, hidden, .. } = self.enum_reads;
        typed && !hidden && !self.enum_reads.walking.get() && holds_enum_cast(e)
    }

    /// A walk of `e` that asks `read` where it declined for an enum cast it read, if it is the head,
    /// or before it ([`Self::folds_first`]).
    #[inline]
    pub(crate) fn or_enum_fold(
        &self,
        e: &ast::Expr,
        walk: impl FnOnce() -> Option<i64>,
        read: impl Fn() -> Option<i64>,
    ) -> Option<i64> {
        let first = self.folds_first(e);
        if let Some(v) = first.then(&read).flatten() {
            return Some(v);
        }
        match self.walk_enum_casts(walk, Option::is_none) {
            (_, true) if !first => read(),
            (_, true) => None,
            (r, _) => r,
        }
    }

    /// A leaf of a region over an enum cast, at the width and sign its text declares: a constant of
    /// [`Self::typed_const`], what the parameter binder's resolver answers for any other name, a keyword
    /// cast, a keyword-based enum cast, and a call, whose type is its function's declared return type.
    fn enum_leaf_bits(&self, e: &ast::Expr) -> Option<WideBits> {
        if let Some((x, p, signed)) = keyword_enum_cast(e).or_else(|| hidden_enum_cast(e)) {
            return self.keyword_cast_bits(x, p, signed);
        }
        match &e.kind {
            ast::ExprKind::Cast {
                target: ast::CastTarget::Prim(p),
                expr,
            } => self.keyword_cast_bits(expr, *p, cast_prim_wsign(*p)?.1),
            // This fold runs the calls of an arm that is not taken too, and `respell.rs` decides
            // by the calls an elaboration ran: none here where a routine leaks.
            ast::ExprKind::Call { .. } if self.respell.leaks() => None,
            ast::ExprKind::Call { name, args } => {
                let (f, pkg) = self.const_fn_def(name)?;
                let (w, signed) = self.const_fn_ret_wsign_in(f, pkg.as_deref())?;
                // That reader takes `int unsigned` as signed.
                let signed = signed && f.dtype.signed;
                if !(1..=64).contains(&w) {
                    return None;
                }
                let v = self.eval_const_call(name, args, &ConstFrame::new(), 0)?;
                Some((i64_bits(v, w, signed), w, signed))
            }
            _ => self
                .typed_name(e)
                .unwrap_or_else(|| self.param_leaf_bits(e).or_else(|| self.typed_leaf_bits(e))),
        }
    }

    /// What [`Self::typed_const`] gave the constant that `e` names; `Some(None)` where that gave it none
    /// and the recorded type is no fact.
    fn typed_name(&self, e: &ast::Expr) -> Option<Option<WideBits>> {
        let mark = match &e.kind {
            ast::ExprKind::Ident(path) => self.type_mark_of(path)?,
            ast::ExprKind::PkgScoped { pkg, name } => {
                self.nr
                    .pkg_get(&self.enum_reads.pkg, &pkg.name, &name.name)?
            }
            _ => return None,
        };
        let none = mark.typeless || (mark.guess && self.enum_reads.typed);
        (mark.typed.is_some() || none).then(|| mark.typed.clone())
    }

    /// The mark of `p` with the type and the value of [`Self::typed_const`] or [`Self::typed_override`].
    /// Without them the recorded type is a fact where `p` declares it, but no sign of a `parameter T P`.
    pub(crate) fn typed_mark(&self, p: &ast::ParamDecl, typed: Option<WideBits>) -> TypeMark {
        let stated = !Self::param_is_untyped(p) && self.given_type_signed(p).is_none();
        TypeMark {
            guess: false,
            typeless: self.enum_reads.typed && typed.is_none() && !stated,
            typed,
        }
    }

    /// The type and the value of `e` where nothing gives it a context, in a design whose constants have
    /// them for the casts of this file. `None` too for an unsized fill, which takes the type of its
    /// target, and for an x, which the constants of this simulator do not keep.
    pub(crate) fn typed_value(&self, e: &ast::Expr) -> Option<WideBits> {
        if !self.enum_reads.typed || const_eval::fill_literal_ast(Self::peel_parens(e)).is_some() {
            return None;
        }
        self.enum_region_bits(e)
            .filter(|(b, w, _)| !bp_any_unknown(b, *w))
    }

    /// The override `e` holds such a cast.
    pub(crate) fn holds_typed_cast(&self, e: &ast::Expr) -> bool {
        self.enum_reads.typed && holds_enum_cast(e)
    }

    /// Those of `e` as the override of a parameter.
    pub(crate) fn typed_given(&self, e: &ast::Expr) -> Option<TypedGiven> {
        let value = self.typed_value(e)?;
        let name = |n: &ast::Expr, _: bool| self.enum_leaf_bits(n);
        let anywhere =
            wide_top_is_self_determined(e) || region_result_fits(e, value.1, value.2, &name);
        Some(TypedGiven { value, anywhere })
    }

    /// The width and the sign of `p`, declared with a type and bound as `meta`: that of the type given to
    /// `T` for a `parameter T P`. `None` where a select of it counts from another bit than 0.
    fn typed_decl(
        &self,
        p: &ast::ParamDecl,
        default_binds: bool,
        meta: Option<(u32, bool)>,
    ) -> Option<(u32, bool)> {
        let (lo, w, ascending) = self.param_decl_range_opt(p, default_binds)?;
        let signed = self.given_type_signed(p).unwrap_or(meta?.1);
        (lo == 0 && !ascending).then_some((w, signed))
    }

    /// The type and the value of `p`, bound as `meta`, under its own value (IEEE 1800-2017 §6.20.2):
    /// those of its fold with the sign that `p` states, or the declared type.
    pub(crate) fn typed_const(
        &self,
        p: &ast::ParamDecl,
        meta: Option<(u32, bool)>,
    ) -> Option<WideBits> {
        if !self.enum_reads.typed {
            return None;
        }
        if Self::param_is_untyped(p) {
            return Self::with_stated_sign(p, self.typed_value(&p.value)?);
        }
        let (w, signed) = self.typed_decl(p, true, meta)?;
        let b =
            (fold_cost(&p.value) <= FOLD_LIMIT).then(|| self.typed_bits(&p.value, w, signed))??;
        (!bp_any_unknown(&b, w)).then_some((b, w, signed))
    }

    /// Those of `p`, bound as `bound`, under the override `given`.
    pub(crate) fn typed_override(
        &self,
        p: &ast::ParamDecl,
        bound: Option<WideBits>,
        given: Option<&TypedGiven>,
    ) -> Option<WideBits> {
        if !self.enum_reads.typed {
            return None;
        }
        if Self::param_is_untyped(p) {
            return Self::with_stated_sign(p, given?.value.clone());
        }
        let bound = bound?;
        let (w, signed) = self.typed_decl(p, false, Some((bound.1, bound.2)))?;
        // It computes at the declared width where that is the wider one (§11.6.1).
        let bits = match given {
            Some(g) if g.anywhere || w <= g.value.1 => {
                resize_bits(&g.value.0, g.value.1, w, g.value.2)
            }
            _ => bound.0,
        };
        Some((bits, w, signed))
    }

    fn with_stated_sign(p: &ast::ParamDecl, (b, w, signed): WideBits) -> Option<WideBits> {
        Some((b, w, Self::stated_sign(p, signed)))
    }

    /// The type that a fold of this file gives an untyped `p` under its own value: over such a cast, and, in a
    /// design whose constants have types, where `p` states a sign (`localparam unsigned P = -8'sd3;`, of the
    /// width of its value, IEEE 1800-2017 §6.20.2). In any other that keyword is not read
    /// (`unsigned-param-signed-override`, `signed-param-reads-unsigned`).
    pub(crate) fn enum_fold_type(&self, p: &ast::ParamDecl) -> Option<(u32, bool)> {
        let states = matches!(
            p.dtype.signing(),
            Some(ast::Signing::Signed | ast::Signing::Unsigned)
        ) && Self::param_is_untyped(p);
        let of_value = |(_, w, signed): WideBits| (w, signed);
        let (w, signed) = (states && !self.enum_reads.hidden)
            .then(|| self.typed_value(&p.value).map(of_value))
            .flatten()
            .or_else(|| self.enum_cast_type(&p.value))?;
        Some((w, Self::stated_sign(p, signed)))
    }

    /// The sign that `p` states, or else that of its value.
    fn stated_sign(p: &ast::ParamDecl, signed: bool) -> bool {
        match p.dtype.signing() {
            Some(ast::Signing::Signed) => true,
            Some(ast::Signing::Unsigned) => false,
            _ => signed,
        }
    }

    /// A leaf whose type is no part of the text or no value of the bit walk.
    fn typed_leaf_bits(&self, e: &ast::Expr) -> Option<WideBits> {
        match &e.kind {
            // `T'(x)` over a `parameter type T`, which the parser spells with the names of its size
            // and sign. `T` may be 2-state: an x is no value here.
            ast::ExprKind::Cast {
                target: ast::CastTarget::SigningParam { shape_param },
                expr,
            } => {
                let ast::ExprKind::Cast { target, expr } = &expr.kind else {
                    return None;
                };
                let signed = self.cast_shape_signed(shape_param)?;
                let w = u32::try_from(self.cast_size_bits(target)?).ok()?;
                let b = self.typed_bits(expr, w, signed)?;
                (!bp_any_unknown(&b, w)).then_some((b, w, signed))
            }
            // `$rtoi(…)`, `$bits` and `$size` of a net: the bit walk has no value for them, and their
            // result is an `integer` (§20.5 to §20.7). Not as a head, which would ask here again.
            ast::ExprKind::SysCall { name, .. }
                if ast::sysfn::folds_integer(&name.name)
                    || ast::sysfn::is_array_query_function(&name.name) =>
            {
                let (v, _) = self.walk_enum_casts(|| self.const_int_selfdet(e), |_| false);
                let v = i32::try_from(v?).ok()?;
                Some((i64_bits(v.into(), 32, true), 32, true))
            }
            _ => None,
        }
    }

    /// `p'(x)` for a keyword type (IEEE 1800-2017 §6.24.1): `x` evaluated as if assigned to
    /// it, and x and z are 0 in a 2-state one.
    fn keyword_cast_bits(&self, x: &ast::Expr, p: ast::CastPrim, signed: bool) -> Option<WideBits> {
        let (w, _, two_state) = cast_prim_wsign(p)?;
        let mut b = self.typed_bits(x, w, signed)?;
        if two_state {
            clear_unknown(&mut b);
        }
        Some((b, w, signed))
    }

    /// `x` as assigned to `w` bits of the given sign, every leaf typed.
    fn typed_bits(&self, x: &ast::Expr, w: u32, signed: bool) -> Option<ir::BitPacked> {
        let leaf = |n: &ast::Expr, _: bool| self.enum_leaf_bits(n);
        Some(self.param_bits_at_declared(x, w, signed, &leaf)?.bits)
    }

    /// `e` in a context of `ctx` bits (0 = none) with every leaf typed.
    fn enum_bits(&self, e: &ast::Expr, ctx: u32) -> Option<WideBits> {
        (fold_cost(e) <= FOLD_LIMIT)
            .then(|| fold_bits_at(e, ctx, &|n, _| self.enum_leaf_bits(n)))
            .flatten()
    }

    /// `e`'s value in a self-determined place.
    pub(crate) fn enum_value_selfdet(&self, e: &ast::Expr) -> Option<i64> {
        Self::wide_bits_i64(self.enum_bits(e, 0)?)
    }

    /// `e`'s value where the caller has not said what context it is in.
    pub(crate) fn enum_value(&self, e: &ast::Expr) -> Option<i64> {
        let r = self.enum_bits(e, 0)?;
        if !wide_top_is_self_determined(e) && !self.fits_its_width(e, r.1, r.2) {
            return None;
        }
        Self::wide_bits_i64(r)
    }

    /// Every operator of the region `e`, `w` bits wide and of the given sign, has a result
    /// its width holds, so a wider context gives the same number: `-g_t'(5)` over a 16-bit
    /// unsigned enum is 65531, and 4294967291 in an `int`'s initializer.
    fn fits_its_width(&self, e: &ast::Expr, w: u32, signed: bool) -> bool {
        let name = |n: &ast::Expr, _: bool| self.enum_leaf_bits(n);
        let cost = fold_cost(e);
        if cost.saturating_mul(cost) > FOLD_LIMIT {
            return false;
        }
        let e = Self::peel_parens(e);
        if let ast::ExprKind::Ternary {
            cond,
            then_e,
            else_e,
        } = &e.kind
        {
            let c = self
                .enum_bits(cond, 0)
                .and_then(|(b, w, _)| bp_truth(&b, w));
            return c
                .is_some_and(|c| self.fits_its_width(if c { then_e } else { else_e }, w, signed));
        }
        region_result_fits(e, w, signed, &name)
            && region_operands(e)
                .into_iter()
                .all(|o| self.fits_its_width(o, w, signed))
    }

    /// `e` as the value of a declaration of `width` bits and the given sign.
    pub(crate) fn enum_init_bits(
        &self,
        e: &ast::Expr,
        (width, signed): (u32, bool),
    ) -> Option<ir::ConstVal> {
        if !holds_enum_cast(e) || fold_cost(e) > FOLD_LIMIT {
            return None;
        }
        self.param_bits_at_declared(e, width, signed, &|n, _| self.enum_leaf_bits(n))
    }

    /// [`Self::enum_init_bits`] as a number.
    pub(crate) fn enum_init_i64(&self, e: &ast::Expr, meta: (u32, bool)) -> Option<i64> {
        Self::declared_number(&self.enum_init_bits(e, meta)?, meta)
    }

    /// The number in a declaration of `width` bits and the given sign. One of more than 64 bits is a
    /// number too where an i64 holds its value, and so can be a bound or a label.
    pub(crate) fn declared_number(cv: &ir::ConstVal, (width, signed): (u32, bool)) -> Option<i64> {
        if width <= 64 {
            return Self::declared_bits_i64(cv, width, signed);
        }
        let v = cv.bits.val.first().copied()? as i64;
        ((signed || v >= 0) && i64_bits(v, width, signed) == cv.bits).then_some(v)
    }

    /// The type an untyped parameter takes from `e` (IEEE 1800-2017 §6.20.2) when `e` holds a
    /// cast to a keyword-based enum, in an arm that is not taken as well.
    fn enum_cast_type(&self, e: &ast::Expr) -> Option<(u32, bool)> {
        let (_, w, signed) = holds_enum_cast(e).then(|| self.enum_region_bits(e))??;
        Some((w, signed))
    }

    /// The value of `p`, bound as `meta` under its own text, from the fold that reads the casts of this
    /// file: for an untyped one the fold that gives it that type. `None`: no such cast, no value, or an x.
    pub(crate) fn enum_init(
        &self,
        p: &ast::ParamDecl,
        meta: Option<(u32, bool)>,
    ) -> Option<ir::ConstVal> {
        if !self.enum_reads.typed {
            return None;
        }
        self.enum_init_bits(&p.value, meta?)
            .filter(|cv| !bp_any_unknown(&cv.bits, cv.width))
    }

    /// `e` at its own width and sign, an unsized fill in its region at that width.
    fn enum_region_bits(&self, e: &ast::Expr) -> Option<WideBits> {
        let ctx = if crate::param_query::ast_contains_fill(e) {
            self.region_width(e)?
        } else {
            0
        };
        self.enum_bits(e, ctx)
    }

    /// The width of the region `e`, in which an unsized fill counts as one bit (§5.7.1).
    fn region_width(&self, e: &ast::Expr) -> Option<u32> {
        let ops = region_operands(e);
        if ops.is_empty() {
            return match const_eval::fill_literal_ast(e) {
                Some(_) => Some(1),
                None => self.enum_bits(e, 0).map(|(_, w, _)| w),
            };
        }
        let mut w = 1;
        for o in ops {
            w = w.max(self.region_width(o)?);
        }
        Some(w)
    }

    /// The type and value of an override that is an operator over a cast to an enum with a
    /// keyword base, whose width no operand states alone: `#(.P(b_t'(5) >>> 1))` over
    /// `enum byte` is eight bits wide, as `localparam P = b_t'(5) >>> 1` is. An operator over
    /// another cast keeps the declaration's type here.
    pub(crate) fn type_cast_region(&self, e: &ast::Expr) -> Option<((u32, bool), i64)> {
        if !holds_enum_cast(e) {
            return None;
        }
        let (b, w, signed) = self.enum_region_bits(e)?;
        if w > 64 || bp_any_unknown(&b, w) {
            return None;
        }
        let v = coerce_i64_to_width(b.val.first().copied()? as i64, w, signed);
        Some(((w, signed), v))
    }

    /// Which labels of a generate `case` equal its expression, by IEEE 1800-2017 §12.5: all of them,
    /// the labels behind the one that hits too, are extended to the longest of their sizes, and are
    /// signed if all are. `None`: the numbers decide, in a design whose constant text has no cast to an
    /// enum with a keyword base, and over a `case` without one where those casts are hidden or something
    /// here has no size.
    ///
    /// Some have no size here (a string parameter, `$unsigned('0)`, a call in a design with a routine that
    /// leaks), or one that the simulators count differently ([`long_unsized`]) and that none of the others
    /// reaches. A `case` over a hidden cast is then answered as before that had a value: by number, and a
    /// label that has none is passed over, but one that equals the expression in every type is a hit. Over
    /// one that is not hidden it is refused, and `Err` is what has no size.
    pub(crate) fn enum_case_hits<'e>(
        &self,
        scrutinee: &'e ast::Expr,
        labels: impl Iterator<Item = &'e ast::Expr>,
    ) -> Option<Result<Vec<bool>, &'e ast::Expr>> {
        if !self.enum_reads.typed {
            return None;
        }
        let all: Vec<_> = std::iter::once(scrutinee).chain(labels).collect();
        let hidden = all.iter().any(|e| holds_hidden(e));
        if self.enum_reads.hidden && !hidden {
            return None;
        }
        let bits = match self.case_region_bits(&all) {
            Ok(b) => return Some(Ok(b[1..].iter().map(|l| *l == b[0]).collect())),
            Err(e) => e,
        };
        if !hidden {
            let any = all.iter().any(|e| holds_enum_cast(e));
            return any.then_some(Err(bits));
        }
        let n = self.case_label_number(scrutinee)?;
        let hit = |l: &&ast::Expr| {
            self.case_label_number(l) == Some(n) || self.equal_in_every_type(scrutinee, l)
        };
        Some(Ok(all[1..].iter().map(hit).collect()))
    }

    /// Are `a` and `b`, two values and no operators, equal at any size and sign that the expressions
    /// beside them may give a `case`?
    fn equal_in_every_type(&self, a: &ast::Expr, b: &ast::Expr) -> bool {
        let value = |e| {
            wide_top_is_self_determined(e)
                .then(|| self.enum_region_bits(e))
                .flatten()
        };
        let (Some((a, wa, sa)), Some((b, wb, sb))) = (value(a), value(b)) else {
            return false;
        };
        let w = wa.max(wb);
        [(w, false), (w + 1, false), (w + 1, sa && sb)]
            .into_iter()
            .all(|(w, signed)| extend_bits(&a, wa, w, signed) == extend_bits(&b, wb, w, signed))
    }

    /// The expressions of a generate `case` at the longest of their sizes and their common sign, or
    /// one that has no size here.
    fn case_region_bits<'e>(
        &self,
        all: &[&'e ast::Expr],
    ) -> Result<Vec<ir::BitPacked>, &'e ast::Expr> {
        let own = |e: &&'e ast::Expr| self.enum_region_bits(e).ok_or(*e);
        let own: Vec<_> = all.iter().map(own).collect::<Result<_, _>>()?;
        let counted =
            |(e, o): (&&ast::Expr, &WideBits)| (long_unsized(e) != Some(o.1)).then_some(o.1);
        let width = all.iter().zip(&own).filter_map(counted).max().unwrap_or(0);
        if let Some(i) = own.iter().position(|o| o.1 > width) {
            return Err(all[i]);
        }
        let signed = own.iter().all(|o| o.2);
        // An operator computes at the common size and sign, anything else is extended to them (§11.8.2).
        // As in verilator, the base of a `**` keeps its own sign, and a `/` or `%` the expression's own
        // if every operand of the expression has the common size already (`-8 / 4` is -2 beside an
        // unsigned label, in iverilog too).
        let at = |(e, (b, w, own)): (&&'e ast::Expr, &WideBits)| {
            if wide_top_is_self_determined(e) && const_eval::fill_literal_ast(e).is_none() {
                return Ok(extend_bits(b, *w, width, signed));
            }
            let name = |n: &ast::Expr, _: bool| self.enum_leaf_bits(n);
            let sign = RegionSign::Case {
                common: signed,
                division: if operands_are(e, width, &name).0 {
                    *own
                } else {
                    signed
                },
            };
            let (b, w, _) = fold_region(e, width, sign, &name).ok_or(*e)?;
            Ok(extend_bits(&b, w, width, signed))
        };
        all.iter().zip(&own).map(at).collect()
    }

    /// An override `e` that is self-determined and reads an enum cast, for
    /// [`Self::override_bits`]: `m_t'(-1)` over a 64-bit unsigned enum has no i64 reading.
    pub(crate) fn enum_override_bits(&self, e: &ast::Expr) -> Option<WideBits> {
        holds_enum_cast(e).then(|| self.enum_bits(e, 0))?
    }
}
