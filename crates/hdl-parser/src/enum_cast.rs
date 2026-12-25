//! The cast to an enum type, `e_t'(expr)` (IEEE 1800-2017 §6.24.1), and which of a
//! constant and a type of one name a cast's `T'` denotes.

use super::*;

/// The keyword cast to an enum's base type, a keyword with no range.
fn base_keyword(kind: NetVarKind) -> Option<CastPrim> {
    Some(match kind {
        NetVarKind::Int => CastPrim::Int,
        NetVarKind::Integer => CastPrim::Integer,
        NetVarKind::Byte => CastPrim::Byte,
        NetVarKind::Shortint => CastPrim::Shortint,
        NetVarKind::Longint => CastPrim::Longint,
        NetVarKind::Time => CastPrim::Time,
        NetVarKind::Bit => CastPrim::Bit,
        NetVarKind::Logic => CastPrim::Logic,
        NetVarKind::Reg => CastPrim::Reg,
        _ => return None,
    })
}

impl Parser<'_, '_> {
    /// `e_t'(operand)` for an enum type (or an alias of one), composed of the built-in
    /// casts. The size cast comes first in every shape, so the operand runs at the
    /// enum's width on the runtime and the constant side alike (`int'(4'd15 + 4'd1)` is
    /// 0 in the constant domain and 16 at run time).
    ///
    /// * a keyword base with no range (`enum {…}`, which is `int`; `enum byte unsigned`):
    ///   `signing'(W'(K'(W'(e))))` with `K` the base's own keyword.
    /// * a 2-state vector base of at most 64 bits (`enum bit [2:0]`): the same with
    ///   `longint` for `K`, whose sign extension the outer size cast takes off again.
    ///
    /// `K'` turns x and z into 0 for a 2-state base. The outer casts stay even where
    /// `K'(W'(e))` alone has the type: the constant domain knows this shape as an enum
    /// cast and evaluates the expression around it by width and sign
    /// (`elaborate/src/value/enum_cast.rs`), which it does not do for a keyword cast
    /// (`Q-PRIMCAST`).
    ///
    /// `None` leaves the name to the vector path: a type that is not an enum, a 4-state
    /// vector base (`signing'(W'(e))` needs no `K`), a range that does not fold at parse
    /// time, and a 2-state base wider than 64 bits.
    pub(crate) fn enum_type_cast(
        &mut self,
        key: &str,
        operand: &Expr,
        start: Span,
        end: Span,
    ) -> Option<Expr> {
        let info = self.td(key)?;
        if !info.enum_type
            || info.class_name.is_some()
            || !info.packed.is_empty()
            || !info.unpacked.is_empty()
        {
            return None;
        }
        let two_state = Self::member_kind_two_state(info.kind);
        if info.range.is_some() && !two_state {
            return None;
        }
        let w = match &info.range {
            None => self.member_width_kind(info.kind, &None)?,
            Some(_) => u32::try_from(self.simple_typedef_cast(key)?.0).ok()?,
        };
        if !(1..=64).contains(&w) {
            return None;
        }
        self.note_uncarried_shape_use(&info);
        let cast = |target: CastTarget, e: Expr, span: Span| Expr {
            kind: ExprKind::Cast {
                target,
                expr: Box::new(e),
            },
            span,
        };
        let sized = |e: Expr| {
            cast(
                CastTarget::Size(Box::new(Self::dec_lit(w, start))),
                e,
                start,
            )
        };
        let base = if info.range.is_some() {
            CastPrim::Longint
        } else {
            base_keyword(info.kind)?
        };
        let known = cast(CastTarget::Prim(base), sized(operand.clone()), start);
        let signed = info.signed;
        Some(cast(
            CastTarget::Signing { signed },
            sized(known),
            start.to(end),
        ))
    }

    /// `n` is declared as a constant here: a parameter, a genvar or an enum label.
    pub(crate) fn note_const_bind(&mut self, n: &str) {
        let reg = self.next_type_reg();
        std::rc::Rc::make_mut(&mut self.const_binds).insert(n.to_string(), reg);
    }

    /// The bare name `n` denotes a constant and not the type it also names: the constant
    /// was declared (or imported) later, so in an inner scope or over an outer one.
    pub(crate) fn constant_hides_type(&self, n: &str) -> bool {
        let Some(c) = self.const_binds.get(n) else {
            return false;
        };
        let td = self.td(n).map_or(0, |i| i.bind);
        *c > td.max(self.record_bind(n).unwrap_or(0))
    }

    /// The module or generate block being parsed itself declares or imports `n` as a
    /// constant.
    pub(crate) fn const_in_this_scope(&self, n: &str) -> bool {
        self.const_binds
            .get(n)
            .is_some_and(|c| *c > self.scope_reg_floor)
    }

    /// An import of a package's constants `names`: all of them for a wildcard (`item`
    /// `None`), else the named one. A wildcard's constant hides a type of an enclosing
    /// scope, never one this scope declares or imports itself (IEEE 1800-2017 §26.3).
    pub(crate) fn import_const_binds(&mut self, names: &[String], item: Option<&str>) {
        for n in names {
            let lands = match item {
                Some(i) => i == n,
                None => self.td(n).is_none_or(|i| i.bind <= self.scope_reg_floor),
            };
            if lands {
                self.note_const_bind(n);
            }
        }
    }
}
