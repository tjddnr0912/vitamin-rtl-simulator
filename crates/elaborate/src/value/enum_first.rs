//! A design whose constant text holds a cast to a keyword-based enum is elaborated without such casts first.
//!
//! The cast has a type, and what stands beside it is then computed and compared by types where the numbers
//! alone decided before (`enum_cast.rs`). A design that evaluates none of them (they stand in a module it
//! does not use, in the arm of `EN ? 3 : e_t'(1)` or of a generate construct that is not taken) has no use for
//! that. So the first elaboration is of the unit with every such cast, those of its statements, ranges and
//! routines too, written as a cast to a class ([`Hide`]). No constant walk has a value for one and no
//! statement takes it, as none did with a cast to an enum before that ran. Where that was no error it is the
//! design's elaboration.
//!
//! In one place it was none: a label of a generate `case` without a value was passed over in silence. So a
//! `case` that holds a hidden cast is compared by types in the first elaboration too
//! ([`Elaborator::enum_case_hits`]), the only reader there of the second type that each constant has. Without
//! such a `case` no constant has one. And a real parameter takes no override there that has no 64-bit number
//! (`#(.R($signed(8'd200)))`): that was an error before such a cast ran.
//!
//! Where the first elaboration has an error the unit is elaborated as it is written, and the first one and
//! its messages are dropped. Its constants have types if the text of the design itself holds such a cast in
//! one ([`design_holds`]).
//!
//! An override that begins with a cast to an enum or a struct (`#(.P(e_t'(2)))`) was a syntax error, in a
//! module that the design does not use too. The parser marks it ([`take_mark`]), and there is no first
//! elaboration of a unit that has one.

use super::enum_cast::{holds_enum_cast, keyword_enum_cast, EnumReads};
use crate::respell::{Elaborated, Kept};
use crate::*;
use hdl_ast::number::{UseWalk, Visit};
use std::rc::Rc;

/// What the constants of one elaboration have for the casts of the constant text.
#[derive(Clone, Copy)]
pub(crate) enum Casts {
    /// No constant of the design holds one.
    None,
    /// They are hidden. Where a `case` holds one, that `case` reads the second types.
    Hidden {
        case: bool,
    },
    Written,
}

impl Casts {
    pub(crate) fn reads(self) -> EnumReads {
        match self {
            Casts::None => EnumReads::new(false, false),
            Casts::Hidden { case } => EnumReads::new(case, true),
            Casts::Written => EnumReads::new(true, false),
        }
    }
}

/// Elaborate `unit`, where `once` is one elaboration. `unit` keeps its text.
pub(crate) fn elaborate(
    unit: &mut ast::SourceUnit,
    sink: &dyn LogSink,
    mut once: impl FnMut(&mut ast::SourceUnit, &dyn LogSink, Casts) -> Elaborated,
) -> Elaborated {
    let (mut marked, mut held, mut case) = (false, false, false);
    for it in &mut unit.items {
        each_constant_text(it, &mut |e, place| {
            marked |= place == Place::Override && take_mark(e);
            if holds_enum_cast(e) {
                held = true;
                case |= place == Place::Case;
            }
        });
    }
    if !held {
        return once(unit, sink, Casts::None);
    }
    if marked {
        return once(unit, sink, Casts::Written);
    }
    let log = Kept {
        events: Default::default(),
        sink,
        live: Rc::default(),
    };
    let mut hide = Hide::default();
    unit.walk_ids(&mut hide);
    let first = once(unit, &log, Casts::Hidden { case });
    unit.walk_ids(&mut Show(hide.0.into_iter()));
    if first.0.is_none() {
        let typed = design_holds(unit, &first.1.instances_info);
        drop(first);
        return once(unit, sink, if typed { Casts::Written } else { Casts::None });
    }
    log.events.take().into_iter().for_each(|e| sink.emit(e));
    first
}

/// Takes the parentheses off an override that the parser put into ones of the override's own span
/// (`hdl-parser/src/type_params.rs`), which no written ones have. Were there any?
fn take_mark(e: &mut ast::Expr) -> bool {
    let span = e.span;
    match &mut e.kind {
        ast::ExprKind::Paren { inner } if inner.span == span => {
            *e = std::mem::replace(&mut **inner, hole(span));
            true
        }
        _ => false,
    }
}

/// Does a constant text of the design whose instances are `rows` hold such a cast? To the design belong
/// its tops, and each module, interface, package and class whose name the text of one of them spells, as
/// that of a net too. `velab -L` loads fewer, and none that this leaves out.
fn design_holds(unit: &mut ast::SourceUnit, rows: &[InstanceInfo]) -> bool {
    let tops = rows.iter().filter(|r| r.parent.is_none());
    let mut named: BTreeSet<String> = tops.map(|r| r.module.clone()).collect();
    let mut rest: Vec<_> = unit.items.iter_mut().collect();
    loop {
        let (own, others): (Vec<_>, Vec<_>) = rest.into_iter().partition(|it| match it {
            ast::TopItem::Module(m) | ast::TopItem::Interface(m) | ast::TopItem::Package(m) => {
                named.contains(&m.name.name)
            }
            ast::TopItem::Class(c) => named.contains(&c.name.name),
            ast::TopItem::Bind(b) => named.contains(&b.target.name),
            ast::TopItem::Import(_) | ast::TopItem::Error(_) | ast::TopItem::InsideNameUse(_) => {
                true
            }
        });
        if own.is_empty() {
            return false;
        }
        for it in own {
            let mut held = false;
            each_constant_text(it, &mut |e, _| held = held || holds_enum_cast(e));
            if held {
                return true;
            }
            it.walk_ids(&mut |i: &mut ast::Ident| _ = named.insert(i.name.clone()));
        }
        rest = others;
    }
}

/// What stands where an expression was taken out.
fn hole(span: ast::Span) -> ast::Expr {
    ast::Expr {
        kind: ast::ExprKind::Error,
        span,
    }
}

/// Writes each such cast as one to a class, and keeps what stood there without its operand.
#[derive(Default)]
struct Hide(Vec<ast::ExprKind>);

impl Visit for Hide {
    fn ident(&mut self, _: &mut ast::Ident) {}

    fn enter_cast(&mut self, e: &mut ast::Expr) {
        let Some((_, p, signed)) = keyword_enum_cast(e) else {
            return;
        };
        let target = ast::CastTarget::Named(ast::HierPath {
            segments: vec![ast::Ident::new(class_name(p, signed), e.span)],
            span: e.span,
        });
        let mut written = std::mem::replace(&mut e.kind, ast::ExprKind::Error);
        let x = std::mem::replace(operand(&mut written), hole(e.span));
        let expr = Box::new(x);
        e.kind = ast::ExprKind::Cast { target, expr };
        self.0.push(written);
    }
}

/// Puts back what [`Hide`] kept. Both walks meet a cast before those in its operand.
struct Show(std::vec::IntoIter<ast::ExprKind>);

impl Visit for Show {
    fn ident(&mut self, _: &mut ast::Ident) {}

    fn enter_cast(&mut self, e: &mut ast::Expr) {
        if hidden_enum_cast(e).is_none() {
            return;
        }
        let written = self.0.next().expect("a cast that was hidden");
        if let ast::ExprKind::Cast { expr, .. } = std::mem::replace(&mut e.kind, written) {
            *operand(&mut e.kind) = *expr;
        }
    }
}

/// `x` in the four casts `signed'|unsigned'(W'(K'(W'(x))))` ([`keyword_enum_cast`]).
fn operand(cast: &mut ast::ExprKind) -> &mut ast::Expr {
    let mut at = cast;
    for _ in 0..3 {
        at = &mut under(at).kind;
    }
    under(at)
}

fn under(cast: &mut ast::ExprKind) -> &mut ast::Expr {
    match cast {
        ast::ExprKind::Cast { expr, .. } => expr,
        _ => unreachable!("a cast"),
    }
}

/// The class that stands for the enums of base `p`. The spaces: no name of a source has one (IEEE
/// 1800-2017 5.6, 5.6.1).
fn class_name(p: ast::CastPrim, signed: bool) -> String {
    format!("enum {p:?} {signed}")
}

/// [`keyword_enum_cast`] of one that is hidden.
pub(super) fn hidden_enum_cast(e: &ast::Expr) -> Option<(&ast::Expr, ast::CastPrim, bool)> {
    use ast::CastPrim::{Bit, Byte, Int, Integer, Logic, Longint, Reg, Shortint, Time};
    let ast::ExprKind::Cast {
        target: ast::CastTarget::Named(path),
        expr,
    } = &e.kind
    else {
        return None;
    };
    let bases = [Int, Integer, Byte, Shortint, Longint, Bit, Logic, Reg, Time];
    let mut each = bases.into_iter().flat_map(|p| [(p, false), (p, true)]);
    let (p, signed) = each.find(|(p, sign)| class_name(*p, *sign) == path.segments[0].name)?;
    Some((expr, p, signed))
}

pub(super) fn holds_hidden(e: &ast::Expr) -> bool {
    let mut found = hidden_enum_cast(e).is_some();
    if !found {
        e.for_each_child(|_, c| found = found || holds_hidden(c));
    }
    found
}

/// Where a constant text stands.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Override,
    /// The expression or a label of a generate `case`.
    Case,
    Elsewhere,
}

type Reader<'a> = &'a mut dyn FnMut(&mut ast::Expr, Place);

/// Every expression of the constant text of `it` that such a cast has a type in: the value of a
/// parameter, an override, and what a generate construct asks.
fn each_constant_text(it: &mut ast::TopItem, f: Reader) {
    match it {
        ast::TopItem::Module(m) | ast::TopItem::Interface(m) | ast::TopItem::Package(m) => {
            let params = m.params.iter_mut();
            params.for_each(|p| f(&mut p.value, Place::Elsewhere));
            m.body.iter_mut().for_each(|it| in_item(it, f));
        }
        ast::TopItem::Bind(b) => in_overrides(&mut b.inst, f),
        ast::TopItem::Class(_)
        | ast::TopItem::Import(_)
        | ast::TopItem::Error(_)
        | ast::TopItem::InsideNameUse(_) => {}
    }
}

fn in_item(it: &mut ast::ModuleItem, f: Reader) {
    match it {
        ast::ModuleItem::Param(p) => f(&mut p.value, Place::Elsewhere),
        ast::ModuleItem::Instance(i) => in_overrides(i, f),
        ast::ModuleItem::Defparam(d) => {
            let values = d.assigns.iter_mut();
            values.for_each(|(_, e)| f(e, Place::Elsewhere));
        }
        ast::ModuleItem::Generate(g) => in_generate(&mut g.items, f),
        _ => {}
    }
}

fn in_overrides(i: &mut ast::ModuleInstance, f: Reader) {
    for o in &mut i.param_overrides {
        match o {
            ast::ParamConn::Named { value, .. } => {
                value.iter_mut().for_each(|e| f(e, Place::Override));
            }
            ast::ParamConn::Positional(e) => f(e, Place::Override),
        }
    }
}

fn in_generate(items: &mut [ast::GenItem], f: Reader) {
    for it in items {
        match it {
            ast::GenItem::For {
                init,
                cond,
                step,
                body,
                ..
            } => {
                let texts = [&mut init.value, cond, &mut step.value];
                texts.into_iter().for_each(|e| f(e, Place::Elsewhere));
                in_generate(body, f);
            }
            ast::GenItem::If {
                cond,
                then_b,
                else_b,
                ..
            } => {
                f(cond, Place::Elsewhere);
                in_generate(then_b, f);
                in_generate(else_b, f);
            }
            ast::GenItem::Case {
                scrutinee, items, ..
            } => {
                f(scrutinee, Place::Case);
                for ci in items {
                    match ci {
                        ast::GenCaseItem::Match { labels, body, .. } => {
                            labels.iter_mut().for_each(|e| f(e, Place::Case));
                            in_generate(body, f);
                        }
                        ast::GenCaseItem::Default { body, .. } => in_generate(body, f),
                    }
                }
            }
            ast::GenItem::Block { items, .. } => in_generate(items, f),
            ast::GenItem::Item(it) => in_item(it, f),
        }
    }
}
