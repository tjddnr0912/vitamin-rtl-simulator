//! The cast to an enum type, `e_t'(expr)` (IEEE 1800-2017 §6.24.1), and which of a
//! constant and a type of one name a cast's `T'` denotes.

use super::*;
use std::cell::OnceCell;
use std::rc::Rc;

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

/// The constants a module, package or generate block declares, as slices of the source: a
/// declaration copies nothing.
#[derive(Clone, Default)]
pub(crate) struct ScopeConsts<'s> {
    own: Vec<&'s str>,
    /// `own` sorted, made by the first import by name from the package that ended with it.
    sorted: OnceCell<Vec<&'s str>>,
}

impl ScopeConsts<'_> {
    fn declares(&self, n: &str) -> bool {
        let sorted = self.sorted.get_or_init(|| {
            let mut v = self.own.clone();
            v.sort_unstable();
            v
        });
        sorted.binary_search_by(|x| (*x).cmp(n)).is_ok()
    }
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
    ///   `longint` for `K`, whose sign extension the outer size cast takes off again, and
    ///   the whole cast's span on `K'`.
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
        // The span tells `enum bit [63:0]` from `enum longint`, which have the same casts:
        // elaborate takes `K'` and the size cast in it for a keyword base's only where they
        // share one.
        let (base, known_span) = if info.range.is_some() {
            (CastPrim::Longint, start.to(end))
        } else {
            (base_keyword(info.kind)?, start)
        };
        let known = cast(CastTarget::Prim(base), sized(operand.clone()), known_span);
        let signed = info.signed;
        Some(cast(
            CastTarget::Signing { signed },
            sized(known),
            start.to(end),
        ))
    }

    /// `n` is declared as a constant in the scope being parsed (a parameter, a genvar, an
    /// enum label).
    pub(crate) fn declare_const(&mut self, n: &Ident) {
        let written = &self.src[n.span.lo as usize..n.span.hi as usize];
        debug_assert_eq!(written, n.name);
        Rc::make_mut(self.scope_consts.get_or_insert_default())
            .own
            .push(written);
        self.note_const_over_type(&n.name);
    }

    /// `n` denotes a constant from here on. Only a name that is also a type needs a mark.
    pub(crate) fn note_const_over_type(&mut self, n: &str) {
        if self.names_a_type(n) {
            let reg = self.next_type_reg();
            self.const_over_type.insert(n.to_string(), reg);
        }
    }

    /// The bare name `n` denotes a constant and not the type it also names: the constant
    /// was declared (or imported) later, so in an inner scope or over an outer one.
    pub(crate) fn constant_hides_type(&self, n: &str) -> bool {
        let Some(c) = self.const_over_type.get(n) else {
            return false;
        };
        let td = self.td(n).map_or(0, |i| i.bind);
        *c > td.max(self.record_bind(n).unwrap_or(0))
    }

    /// A wildcard import brought the types `names`: a constant this scope declares is
    /// nearer than a wildcard's type (IEEE 1800-2017 §26.3).
    pub(crate) fn wildcard_types_under_consts(&mut self, names: &[String]) {
        let Some(here) = self.scope_consts.clone() else {
            return;
        };
        let names: std::collections::HashSet<&str> = names.iter().map(String::as_str).collect();
        for n in here.own.iter().copied() {
            if names.contains(n) {
                self.note_const_over_type(n);
            }
        }
    }

    /// An import of the constants the package `of` declares: all of them for a wildcard
    /// (`item` `None`), else the named one. A wildcard's constant hides a type of an
    /// enclosing scope, never one this scope declares or imports itself (IEEE 1800-2017
    /// §26.3).
    pub(crate) fn import_consts(&mut self, of: &ScopeConsts<'_>, item: Option<&str>) {
        if let Some(i) = item {
            if of.declares(i) {
                self.note_const_over_type(i);
            }
            return;
        }
        let outer = |n: &str| self.td(n).is_none_or(|i| i.bind <= self.scope_reg_floor);
        // The names that are types here: walk the shorter of the two tables.
        let hidden: Vec<String> = if of.own.len() <= self.type_names.len() {
            let all = of.own.iter().copied();
            all.filter(|n| self.type_names.contains_key(*n) && outer(n))
                .map(str::to_string)
                .collect()
        } else {
            let types = self.type_names.keys().filter(|n| of.declares(n));
            types.filter(|n| outer(n)).cloned().collect()
        };
        for n in &hidden {
            self.note_const_over_type(n);
        }
    }
}
