//! Q-NAMERES S1: the identifier occurrence identity [`UseId`] and the one numbering
//! pass, [`number_walk`].
//!
//! Every [`Ident`] carries an `id`. The parser builds it [`UseId::UNNUMBERED`] ;
//! elaborate's run entry numbers the caller's unit in place with [`number_walk`] (`0..n`
//! in walk order) ; a node elaborate builds itself is [`UseId::FORGED`]. The id is not on
//! the wire (`#[serde(skip)]`), out of the schema shape, and ignored by `Ident`'s `==`
//! and `Debug`, so numbering moves no output.
//!
//! The walk is DERIVED (`#[derive(UseWalk)]`, `vita-artifact-derive`): each type visits
//! its fields in declaration order — the serde (postcard) order — so the walk meets
//! every `Ident` serde meets, in the same order. A field whose type has no `UseWalk`
//! impl (an identifier-free leaf such as `LitOrigin`, whose derive line is pinned) is
//! skipped by the autoref dispatch below ; the coverage pin
//! (`tests/use_id_home.rs`: every type holding an `Ident` derives `UseWalk`) and the
//! population count (`cli/tests/nameres_s1.rs`: walk count == serde `Ident` count) are
//! what see a holder that lost its derive.
//!
//! Deterministic: no hash container, no `static` / `thread_local`, field order only.

use crate::{Delay, Expr, ExprKind, Ident, SourceUnit};
use std::collections::{BTreeMap, BTreeSet};

/// One identifier occurrence's identity, born at the AST. Not on the wire.
///
/// No `Default`: a defaulted id would look numbered (`UseId(0)`) ; serde's default for
/// the skipped field is [`UseId::unnumbered`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct UseId(pub u32);

impl UseId {
    /// The parser's sentinel: replaced by the numbering pass.
    pub const UNNUMBERED: UseId = UseId(u32::MAX);
    /// A node elaborate builds itself (`Ident::forged`, B5-1's class): never numbered.
    pub const FORGED: UseId = UseId(u32::MAX - 1);
    /// serde's default for the skipped `Ident::id` (a `.vu` load): [`UseId::UNNUMBERED`].
    pub fn unnumbered() -> UseId {
        UseId::UNNUMBERED
    }
    /// A numbered occurrence (neither sentinel).
    pub fn is_numbered(self) -> bool {
        self.0 < u32::MAX - 1
    }
}

/// What [`number_walk`] learned about the unit.
#[derive(Clone, Copy, Debug)]
pub struct Numbered {
    /// How many identifiers it numbered.
    pub uses: u32,
    /// Is there a time literal other than a whole delay value (`#5ns`)?
    pub time_lit: bool,
}

impl Visit for Numbered {
    fn ident(&mut self, i: &mut Ident) {
        i.id = UseId(self.uses);
        self.uses += 1;
    }
    fn time_lit(&mut self) {
        self.time_lit = true;
    }
}

/// Number every `Ident` of `u` in place, `0..uses` in walk (serde field) order.
pub fn number_walk(u: &mut SourceUnit) -> Numbered {
    let mut n = Numbered {
        uses: 0,
        time_lit: false,
    };
    u.walk_ids(&mut n);
    n
}

/// How many identifiers of `text` spell `name`, wherever they stand and whatever they name:
/// a declaration, a member, a label, a segment of a path. The walk is the numbering's, so
/// nothing is left out that a walker of statements or expressions may skip (an event's `iff`,
/// an assertion's action, a cast's type). An escaped name counts as the name it spells
/// (IEEE 1800-2017 5.6.1). It walks a clone: ask it rarely.
pub fn times_spelled<T: UseWalk + Clone>(text: &T, name: &str) -> usize {
    let mut n = 0;
    (text.clone()).walk_ids(&mut |i: &mut Ident| n += usize::from(i.name == name));
    n
}

/// What the walk hands over. A closure over `&mut Ident` is one.
pub trait Visit {
    fn ident(&mut self, i: &mut Ident);
    /// A time literal, except one that is a whole delay value ([`Delay`]).
    fn time_lit(&mut self) {}
    /// A cast, before what it holds: the walk goes on into what this leaves.
    fn enter_cast(&mut self, _e: &mut Expr) {}
}

impl<F: FnMut(&mut Ident)> Visit for F {
    fn ident(&mut self, i: &mut Ident) {
        self(i)
    }
}

/// Visit every `Ident` of a value mutably, in field (serde) order. Derived on the AST
/// (`#[derive(UseWalk)]`) ; the impls below are the leaves and containers.
pub trait UseWalk {
    fn walk_ids(&mut self, f: &mut dyn Visit);
}

impl UseWalk for Ident {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        f.ident(self);
    }
}

impl UseWalk for Expr {
    #[inline]
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        if matches!(self.kind, ExprKind::Cast { .. }) {
            f.enter_cast(self);
        }
        self.kind.walk_ids(f);
    }
}

/// The AST's one `i8` is a time literal's unit. (Another one would only add a report.)
impl UseWalk for i8 {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        f.time_lit();
    }
}

impl UseWalk for Delay {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        for v in &mut self.values {
            match &mut v.kind {
                ExprKind::TimeLit { num, .. } => num.walk_ids(f),
                _ => v.walk_ids(f),
            }
        }
    }
}

macro_rules! leaf {
    ($($t:ty),*) => { $( impl UseWalk for $t { #[inline] fn walk_ids(&mut self, _f: &mut dyn Visit) {} } )* };
}
leaf!(u8, u16, u32, u64, u128, i16, i32, i64, i128, bool, char, String);

impl<T: UseWalk> UseWalk for Vec<T> {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        for x in self.iter_mut() {
            x.walk_ids(f);
        }
    }
}
impl<T: UseWalk> UseWalk for Option<T> {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        if let Some(x) = self {
            x.walk_ids(f);
        }
    }
}
impl<T: UseWalk + ?Sized> UseWalk for Box<T> {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        (**self).walk_ids(f);
    }
}
impl<K, V: UseWalk> UseWalk for BTreeMap<K, V> {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        for v in self.values_mut() {
            v.walk_ids(f);
        }
    }
}
impl<T> UseWalk for BTreeSet<T> {
    fn walk_ids(&mut self, _f: &mut dyn Visit) {}
}
impl<A: UseWalk, B: UseWalk> UseWalk for (A, B) {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        self.0.walk_ids(f);
        self.1.walk_ids(f);
    }
}
impl<A: UseWalk, B: UseWalk, C: UseWalk> UseWalk for (A, B, C) {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        self.0.walk_ids(f);
        self.1.walk_ids(f);
        self.2.walk_ids(f);
    }
}
impl<A: UseWalk, B: UseWalk, C: UseWalk, D: UseWalk> UseWalk for (A, B, C, D) {
    fn walk_ids(&mut self, f: &mut dyn Visit) {
        self.0.walk_ids(f);
        self.1.walk_ids(f);
        self.2.walk_ids(f);
        self.3.walk_ids(f);
    }
}

// Autoref dispatch used by `#[derive(UseWalk)]`: a field whose type implements
// `UseWalk` is walked (`WalkYes`, found by value) ; any other field type is skipped
// (`WalkNo`, found only through the extra autoref). See the module doc for what sees a
// holder skipped by mistake.
pub struct W<'a, T>(pub &'a mut T);
pub trait WalkYes {
    fn walk(&mut self, f: &mut dyn Visit);
}
impl<T: UseWalk> WalkYes for W<'_, T> {
    fn walk(&mut self, f: &mut dyn Visit) {
        self.0.walk_ids(f)
    }
}
pub trait WalkNo {
    fn walk(&mut self, f: &mut dyn Visit);
}
impl<T> WalkNo for &mut W<'_, T> {
    fn walk(&mut self, _f: &mut dyn Visit) {}
}
