//! A real constant that an integral position may read: a time literal, a parameter that
//! takes its value from one, and a real parameter an import brings in.
//!
//! IEEE 1800-2017 §11.3.1 makes an operator with a real operand real, so `R / 2` divides
//! as reals wherever it is folded or lowered; §6.12.2 converts by rounding where the
//! result meets an integer. Both are asked HERE, once, for a tree whose result is real
//! because of such a constant ([`Elaborator::conv_real`]):
//!
//! * a constant position: [`Elaborator::conv_int`], in front of the integer walks
//!   (`const_eval_in_scope`, `fold_ctx`), which read the constant's integer twin;
//! * a truth value: [`Elaborator::conv_truth`];
//! * lowering: [`Elaborator::lower_conv`]. A constant that stands alone with a whole
//!   value lowers as that integer, so a replication count, a shift, a `%` or a `%h` reads
//!   it as any integer; under an arithmetic or relational operator it is the real it is
//!   ([`Elaborator::conv_leaves_real`]).

use crate::const_fn_width::CFold;
use crate::value::arms::ArmLane;
use crate::*;

/// A real constant's value, and whether an integral position may read it (module doc).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct RealConst {
    pub(crate) v: f64,
    pub(crate) converts: bool,
}

impl From<f64> for RealConst {
    fn from(v: f64) -> Self {
        RealConst { v, converts: false }
    }
}

/// The bit of `name` in `Elaborator::converting`.
pub(crate) fn name_bit(name: &str) -> u64 {
    let h = name
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    1 << (h % 64)
}

/// `+ - * / **`: real when an operand is (§11.3.1).
fn real_arith(op: ast::BinOp) -> bool {
    use ast::BinOp as B;
    matches!(op, B::Add | B::Sub | B::Mul | B::Div | B::Pow)
}

/// The operators that take a real operand and give one bit (§11.3.1, Table 11-1).
fn real_test(op: ast::BinOp) -> bool {
    use ast::BinOp as B;
    matches!(
        op,
        B::Lt | B::Le | B::Gt | B::Ge | B::Eq | B::Ne | B::LogAnd | B::LogOr | B::InsideEq
    )
}

/// A binary operator over two real operands (§11.3.1). A test gives 0.0 or 1.0.
pub(crate) fn real_binary(op: ast::BinOp, a: f64, b: f64) -> Option<f64> {
    use ast::BinOp as B;
    let fin = |v: f64| v.is_finite().then_some(v);
    match op {
        B::Add => fin(a + b),
        B::Sub => fin(a - b),
        B::Mul => fin(a * b),
        // A real division by zero is ±inf / NaN in IEEE-754, which is
        // not a usable parameter value — stay loud.
        B::Div if b != 0.0 => fin(a / b),
        B::Pow => fin(a.powf(b)),
        // Relational / equality operators yield a 1-bit INTEGER result,
        // which the real domain carries as 0.0 / 1.0 so a ternary or a
        // generate condition built from reals still folds.
        B::Lt => Some((a < b) as i64 as f64),
        B::Le => Some((a <= b) as i64 as f64),
        B::Gt => Some((a > b) as i64 as f64),
        B::Ge => Some((a >= b) as i64 as f64),
        // An `inside` element on a real is §11.4.13's `==` (non-integral).
        B::Eq | B::CaseEq | B::InsideEq => Some((a == b) as i64 as f64),
        B::Ne | B::CaseNe => Some((a != b) as i64 as f64),
        B::LogAnd => Some(((a != 0.0) && (b != 0.0)) as i64 as f64),
        B::LogOr => Some(((a != 0.0) || (b != 0.0)) as i64 as f64),
        // Bit-wise / shift / modulus are not defined on a real operand
        // (§11.4) — loud, never a silently coerced bit pattern.
        _ => None,
    }
}

impl Elaborator<'_> {
    /// Is `e`'s RESULT real because of a constant of this kind? Descends only where the
    /// result is real when an operand is, so the walk ends at the first other operator.
    /// `fr`: a name a constant function declares is its own, never the constant.
    pub(crate) fn conv_real(&self, e: &ast::Expr, fr: &ConstFrame) -> bool {
        self.conv_may(e) && self.result_is_real_by(e, Some(fr))
    }

    /// The gate in front of every question here, asked by the caller (a call per folded
    /// node is measurable): a design without such a constant pays this test alone. A time literal that is a whole delay value does not open it, so it is
    /// let through by itself.
    #[inline]
    pub(crate) fn conv_may(&self, e: &ast::Expr) -> bool {
        self.any_converting || matches!(e.kind, ast::ExprKind::TimeLit { .. })
    }

    /// Before `e` is lowered: note its operands when `e` holds no constant of this kind, so
    /// that each level of a long operator chain does not walk the rest of it again. Gives the
    /// note to put back once `e` is lowered.
    ///
    /// The note is by address, and no other node can have a noted address: `e` is borrowed
    /// until its lowering returns, so its operands stay allocated for as long as they are
    /// noted, and an operand rebuilt or cloned meanwhile (`conv_operands`, an inlined
    /// argument) is allocated elsewhere. A rebuilt operator is noted in its own lowering,
    /// which puts this note back before the rebuilt tree is dropped.
    pub(crate) fn conv_free_below(&mut self, e: &ast::Expr) -> [usize; 2] {
        use ast::ExprKind as K;
        let outer = self.conv_free;
        let (a, b) = match &e.kind {
            K::Binary { op, lhs, rhs } if real_arith(*op) => (lhs, rhs),
            K::Paren { inner: x } => (x, x),
            _ => return outer,
        };
        // Each of these is real when an operand is.
        if !self.conv_real(e, &ConstFrame::new()) {
            self.conv_free = [
                crate::wext::conn_expr_addr(a),
                crate::wext::conn_expr_addr(b),
            ];
        }
        outer
    }

    /// Is `e` an operand [`Self::conv_free_below`] noted? Not asked inside a constant
    /// function's call, whose body reads its names in another scope.
    pub(crate) fn conv_is_free(&self, e: &ast::Expr, fr: &ConstFrame) -> bool {
        self.conv_free.contains(&crate::wext::conn_expr_addr(e))
            && fr.is_empty()
            && self.const_call_fn.borrow().is_none()
            && self.const_call_pkg.borrow().is_none()
    }

    /// May `name` be a constant of this kind? (`false` is sure, `true` is not.)
    pub(crate) fn conv_name(&self, name: &str) -> bool {
        self.converting & name_bit(name) != 0
    }

    /// The value of a leaf of this kind.
    pub(crate) fn conv_leaf(&self, e: &ast::Expr, fr: &ConstFrame) -> Option<f64> {
        use ast::ExprKind as K;
        let c = match &e.kind {
            K::Ident(p) if p.segments.len() == 1 => {
                let n = p.segments[0].name.as_str();
                if !self.conv_name(n) {
                    return None;
                }
                let pkg = self.const_call_pkg.borrow().clone();
                match pkg {
                    _ if fr.is_declared(n) => return None,
                    // The body of a package's function, folded at a call from anywhere: the
                    // package's own constant, as an import would bring it.
                    Some(pkg) => return self.pkg_real_val.get(&pkg)?.get(n).map(|c| c.v),
                    None => match self
                        .bare_ident_route(&crate::lexscope::Use::of(&p.segments[0]), e.span)
                    {
                        BareIdentRoute::Real(c) => c,
                        _ => return None,
                    },
                }
            }
            K::PkgScoped { pkg, name } if self.conv_name(&name.name) => {
                *self.nr.pkg_get(&self.pkg_real_val, &pkg.name, &name.name)?
            }
            _ => return None,
        };
        c.converts.then_some(c.v)
    }

    /// §5.8: "The time literal is interpreted as a realtime value scaled to the current
    /// time unit and rounded to the current time precision." (A delay keeps the fraction
    /// of a real literal to its own rounding: `delay_units_in_scope`.)
    fn time_lit_units(&self, num: &ast::Expr, unit_exp: i8) -> Option<f64> {
        let x = match self.const_unsigned_selfdet(num, &ConstFrame::new(), 0) {
            Some(v) => crate::const_real::u64_to_real(v),
            None => self.const_eval_real_in_scope(num)?,
        };
        let e = i32::from(unit_exp) - i32::from(self.global_prec_exp);
        // A power of ten is exact as a factor, its reciprocal is not.
        let p = 10f64.powi(e.abs());
        let ticks = if e < 0 { x / p } else { x * p };
        // The body of a package's function counts in the package's unit, folded from anywhere.
        let (unit, grain) = match &*self.const_call_pkg.borrow() {
            Some(p) if self.mod_unit_exp.contains_key(p) => {
                (self.module_mult(p), self.module_prec_mult(p))
            }
            _ => (self.cur_time_mult, self.cur_prec_mult),
        };
        let (unit, grain) = (unit.max(1) as f64, grain.max(1) as f64);
        let v = (ticks / grain).round() * grain / unit;
        v.is_finite().then_some(v)
    }

    /// The real value of `e`, an operand of a tree [`Self::conv_real`] holds for. An
    /// operand whose own result is integral folds at its own width and converts (§11.8.1).
    pub(crate) fn conv_value(&self, e: &ast::Expr, fr: &ConstFrame, depth: u32) -> Option<f64> {
        if !self.conv_real(e, fr) {
            if fr.is_empty() && self.expr_result_is_real(e) {
                return self.const_eval_real_in_scope(e);
            }
            let v = match self.fold_self(e, fr, depth) {
                CFold::Val(v) if !fr.is_empty() => v,
                // §6.12.2: an x or z bit is zero upon conversion.
                CFold::Four { v, x, .. } => v & !(x as i64),
                _ if fr.is_empty() => {
                    return match self.fold_self_wide(e) {
                        Some((b, w, sg)) => Some(sim_ir::mw::int_to_real(&b.val, &b.unk, w, sg)),
                        None => self.const_selfdet_real(e),
                    };
                }
                _ => return None,
            };
            return if v < 0 && !self.const_signed_env(e, fr.widths()) {
                self.const_unsigned_selfdet(e, fr, depth)
                    .map(crate::const_real::u64_to_real)
            } else {
                Some(crate::const_real::i64_to_real(v))
            };
        }
        self.conv_leaf(e, fr)
            .or_else(|| self.real_node(e, Some((fr, depth))))
    }

    /// The REAL value of a constant subtree with no real in it — the §11.8.1 crossing
    /// of its self-determined integral value into the real domain, converted at its own
    /// width and sign by the engine's conversion ([`sim_ir::mw::int_to_real`]: set bits
    /// added LSB first, as iverilog does). Every elaborate-time int→real crossing of an
    /// EXPRESSION reads this, through [`Self::const_eval_real_in_scope`]'s real-free arm: a
    /// real-free operand of a real operator, a declared-real parameter's integral
    /// initializer (`param_real_value`).
    ///
    /// The width and sign come from the wide bit domain, which keeps both; the i64 walk
    /// keeps neither, and reading its value as a signed 64-bit number made every
    /// unsigned 64-bit constant with the top bit set NEGATIVE: `localparam real R =
    /// 64'hC000_0000_0000_0401;` was -4611686018427386880.0 where iverilog, verilator and
    /// sv2v → iverilog bind 13835058055282163712.0 (so `generate if (… > 1.0e19)` took
    /// the other branch), and `65'd5 - 65'd7` was the i64 wrap -2.0 for the oracles'
    /// 36893488147419103232.0. An x/z bit declines here as everywhere else in this
    /// domain (§6.12.2 reads it as 0 and the oracles agree, `4'bx011` is 3.0; the run-time
    /// conversion does that), so such a constant stays loud.
    ///
    /// A shape the wide domain declines keeps the i64 walk's value, read signed — except
    /// a top whose DECLARED type is unsigned, whose value the i64 holds as its
    /// two's-complement image: a constant function call's return type (§13.4.1;
    /// `function logic [63:0] f(…)` returning `64'hC000_0000_0000_0401` binds
    /// 13835058055282163712.0 in all three oracles, not -4611686018427386880.0) and a
    /// primitive cast's type (§6.24.1; `time'(-5) + 0.0` is 18446744073709551616.0 in
    /// iverilog, not -5.0).
    pub(crate) fn const_selfdet_real(&self, e: &ast::Expr) -> Option<f64> {
        if let Some((b, w, sg)) = self.fold_self_wide(e) {
            if bp_any_unknown(&b, w) {
                return None;
            }
            return Some(sim_ir::mw::int_to_real(&b.val, &b.unk, w, sg));
        }
        let v = self.const_int_selfdet(e)?;
        if v < 0 {
            let declared = match &Self::peel_parens(e).kind {
                ast::ExprKind::Call { name, .. } => self
                    .const_fn_def(name)
                    .and_then(|(f, p)| self.const_fn_ret_wsign_in(f, p.as_deref())),
                ast::ExprKind::Cast {
                    target: ast::CastTarget::Prim(p),
                    ..
                } => crate::expr_cast::cast_prim_wsign(*p).map(|(w, s, _)| (w, s)),
                _ => None,
            };
            if let Some((w @ 1..=64, false)) = declared {
                let mask = if w == 64 { u64::MAX } else { (1u64 << w) - 1 };
                return Some(crate::const_real::u64_to_real(v as u64 & mask));
            }
        }
        Some(crate::const_real::i64_to_real(v))
    }

    /// One node of the real fold. With `conv`, the operands are read by
    /// [`Self::conv_value`] in that frame.
    pub(crate) fn real_node(&self, e: &ast::Expr, conv: Option<(&ConstFrame, u32)>) -> Option<f64> {
        use ast::ExprKind as K;
        let f = |x: &ast::Expr| match conv {
            Some((fr, depth)) => self.conv_value(x, fr, depth),
            None => self.const_eval_real_in_scope(x),
        };
        match &e.kind {
            K::RealLit { raw, .. } => Some(parse_real_f64(raw)),
            K::TimeLit { num, unit_exp } => self.time_lit_units(num, *unit_exp),
            // An integer literal inside a real expression promotes (§11.8.1).
            // (Reached only for a literal the gate above declined to claim — kept
            // for the day `expr_mentions_real` learns a form this arm models.)
            K::IntLit { .. } => self.const_selfdet_real(e),
            K::Paren { inner } | K::MinTypMax { typ: inner, .. } => f(inner),
            K::Unary { op, operand } => {
                let v = f(operand)?;
                match op {
                    ast::UnOp::Plus => Some(v),
                    ast::UnOp::Minus => Some(-v),
                    // `!r` is defined (§11.4.7) but a real has no bit operators;
                    // keep the rest loud rather than inventing a bit pattern.
                    ast::UnOp::LogNot => Some((v == 0.0) as i64 as f64),
                    _ => None,
                }
            }
            // A single-segment name: its INNERMOST binding, real or integral — the
            // binding the lowering reads (`bare_ident_route`) and the override's domain
            // was classified by (`override_domain`). Walking the real map alone first
            // read an outer `real N = 2.5` through an inner `localparam N = 3`: `N + X`
            // with `real X = 5` folded 7.5 where both oracles give 8.0.
            K::Ident(p) if p.segments.len() == 1 => {
                let n = &p.segments[0].name;
                if self.real_param_lowers_real(n) {
                    self.name_real(&crate::lexscope::Use::of(&p.segments[0]))
                } else {
                    self.lookup_scoped(&crate::lexscope::Use::of(&p.segments[0]))
                        .map(crate::const_real::i64_to_real)
                }
            }
            // The package twin, in the same precedence order (real map first, then the
            // integer one promoted). Its absence is what made a MODULE-LOCAL
            // `localparam real` fold and a byte-identical `pkg::` one go loud — the
            // value was in `pkg_real_val` the whole time and this walk had no arm to
            // read it with.
            K::PkgScoped { pkg, name } => self
                .nr
                .pkg_get(&self.pkg_real_val, &pkg.name, &name.name)
                .map(|r| r.v)
                .or_else(|| {
                    self.nr
                        .pkg_get(&self.pkg_consts, &pkg.name, &name.name)
                        .map(|&v| crate::const_real::i64_to_real(v))
                }),
            K::Binary { op, lhs, rhs } => {
                let a = f(lhs)?;
                let b = f(rhs)?;
                real_binary(*op, a, b)
            }
            K::Ternary {
                cond,
                then_e,
                else_e,
            } => {
                // The condition is a truth value in a SELF-DETERMINED position
                // (§11.4.11) — integer first (the common `P > 2 ? …` spelling),
                // but at the condition's own width: the unlimited fold read
                // `(4'd15 + 4'd1) ? 1.5 : 2.5` as 16 ⇒ 1.5 where the 4-bit sum
                // wraps to 0 ⇒ 2.5 (iverilog agrees). A real-mentioning
                // condition declines in the integer walk and folds here.
                let c = match conv {
                    Some((fr, d)) => self.selfdet_truth_arm(ArmLane::Ctx, cond, fr, d)?,
                    None => match self.const_int_selfdet(cond) {
                        Some(v) => v != 0,
                        None => f(cond)? != 0.0,
                    },
                };
                if c {
                    f(then_e)
                } else {
                    f(else_e)
                }
            }
            _ => None,
        }
    }

    /// The integer a constant position reads from `e`: the rounded real result, or the one
    /// bit of a test on such an operand. `None`: not such a tree. `Some(None)`: one that
    /// does not fold, which the integer walk must not answer from its parts.
    pub(crate) fn conv_int(
        &self,
        e: &ast::Expr,
        fr: &ConstFrame,
        depth: u32,
    ) -> Option<Option<i64>> {
        use ast::ExprKind as K;
        let e = Self::peel_parens(e);
        let (real, value) = (
            |x: &ast::Expr| self.conv_real(x, fr),
            |x: &ast::Expr| self.conv_value(x, fr, depth),
        );
        if real(e) {
            return Some(value(e).and_then(crate::const_real::real_round_to_i64));
        }
        // An operator that takes integers alone (Table 11-1) reads a whole operand.
        let split = |x: &ast::Expr| real(x) && value(x).is_none_or(|v| v.fract() != 0.0);
        match &e.kind {
            K::Binary { op, lhs, rhs } if real_test(*op) => (real(lhs) || real(rhs))
                .then(|| real_binary(*op, value(lhs)?, value(rhs)?).map(|v| v as i64)),
            K::Binary { op, lhs, rhs } if !real_arith(*op) => {
                (split(lhs) || split(rhs)).then_some(None)
            }
            K::Unary { op, operand } if !matches!(op, ast::UnOp::LogNot) => {
                split(operand).then_some(None)
            }
            _ => None,
        }
    }

    /// Does an integral position read `e`, a tree of this kind, as a whole constant?
    pub(crate) fn conv_int_folds(&self, e: &ast::Expr) -> bool {
        let fr = ConstFrame::new();
        self.conv_real(e, &fr) && self.conv_value(e, &fr, 0).is_some_and(|v| v.fract() == 0.0)
    }

    /// The truth of `e` (a condition does not round: 0.4 is true).
    pub(crate) fn conv_truth(&self, e: &ast::Expr, fr: &ConstFrame, depth: u32) -> Option<bool> {
        if !self.conv_real(e, fr) {
            return None;
        }
        Some(self.conv_value(e, fr, depth)? != 0.0)
    }

    /// Lower a tree of this kind whose leaves are all constants to its value: an integer
    /// where it is whole, else a real.
    pub(crate) fn lower_conv(&mut self, e: &ast::Expr) -> Option<u32> {
        let fr = ConstFrame::new();
        if !self.conv_real(e, &fr) || !self.index_provably_constant(e) {
            return None;
        }
        let v = self.conv_value(e, &fr, 0)?;
        Some(match crate::const_real::real_round_to_i64(v) {
            Some(i) if i as f64 == v => {
                if let ast::ExprKind::TimeLit { .. } = &e.kind {
                    let cid = self.intern_const(make_const_i64(i, 64, false));
                    return Some(self.push_expr(ir::Expr::Const { val: cid }));
                }
                self.const_param_expr_w(i, None)
            }
            _ => {
                let cid = self.intern_const(make_const_real(v));
                self.push_expr(ir::Expr::Const { val: cid })
            }
        })
    }

    /// Is `e` an operator that reads such an operand as a real (so hands down no width)?
    pub(crate) fn conv_operator(&self, e: &ast::Expr) -> bool {
        let ast::ExprKind::Binary { op, lhs, rhs } = &e.kind else {
            return false;
        };
        let fr = ConstFrame::new();
        (real_arith(*op) || real_test(*op))
            && (self.conv_real(lhs, &fr) || self.conv_real(rhs, &fr))
    }

    /// `e`, an operator with an operand of this kind, with every such constant written as
    /// the real it is; an operator that takes integers alone reads the operand's rounded
    /// value instead. `None` when there is nothing to rewrite.
    pub(crate) fn conv_operands(&self, e: &ast::Expr) -> Option<ast::Expr> {
        let ast::ExprKind::Binary { op, lhs, rhs } = &e.kind else {
            return None;
        };
        let fr = ConstFrame::new();
        let (l, r) = (self.conv_real(lhs, &fr), self.conv_real(rhs, &fr));
        let real = real_arith(*op) || real_test(*op);
        let side = |x: &ast::Expr, hit: bool| match hit {
            true if real => self.conv_leaves_real(x),
            true if !self.index_provably_constant(x) => ast::Expr {
                kind: ast::ExprKind::Cast {
                    target: ast::CastTarget::Prim(ast::CastPrim::Longint),
                    expr: Box::new(x.clone()),
                },
                span: x.span,
            },
            _ => x.clone(),
        };
        let kept = |x: &ast::Expr, hit: bool| !hit || !real && self.index_provably_constant(x);
        if kept(lhs, l) && kept(rhs, r) {
            return None;
        }
        Some(ast::Expr {
            kind: ast::ExprKind::Binary {
                op: *op,
                lhs: Box::new(side(lhs, l)),
                rhs: Box::new(side(rhs, r)),
            },
            span: e.span,
        })
    }

    /// `e` with every constant subtree of this kind written as the real it is. The walk ends
    /// where the result is not real, so an index or an argument is kept.
    fn conv_leaves_real(&self, e: &ast::Expr) -> ast::Expr {
        let fr = ConstFrame::new();
        rewrite_expr(e, &|x| {
            if !self.conv_real(x, &fr) {
                return Some(x.clone());
            }
            if !self.index_provably_constant(x) {
                return None;
            }
            let v = self.conv_value(x, &fr, 0)?;
            // The shortest text that reads back as the same f64.
            let kind = ast::ExprKind::RealLit {
                kind: ast::RealLitKind::Fixed,
                raw: format!("{v:?}"),
            };
            Some(ast::Expr { kind, span: x.span })
        })
    }
}
