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

use crate::{Ident, SourceUnit};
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

/// Number every `Ident` of `u` in place, `0..n` in walk (serde field) order. Returns n.
pub fn number_walk(u: &mut SourceUnit) -> u32 {
    let mut n: u32 = 0;
    u.walk_ids(&mut |i: &mut Ident| {
        i.id = UseId(n);
        n += 1;
    });
    n
}

/// Visit every `Ident` of a value mutably, in field (serde) order. Derived on the AST
/// (`#[derive(UseWalk)]`) ; the impls below are the leaves and containers.
pub trait UseWalk {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident));
}

impl UseWalk for Ident {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        f(self);
    }
}

macro_rules! leaf {
    ($($t:ty),*) => { $( impl UseWalk for $t { #[inline] fn walk_ids(&mut self, _f: &mut dyn FnMut(&mut Ident)) {} } )* };
}
leaf!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, bool, char, String);

impl<T: UseWalk> UseWalk for Vec<T> {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        for x in self.iter_mut() {
            x.walk_ids(f);
        }
    }
}
impl<T: UseWalk> UseWalk for Option<T> {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        if let Some(x) = self {
            x.walk_ids(f);
        }
    }
}
impl<T: UseWalk + ?Sized> UseWalk for Box<T> {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        (**self).walk_ids(f);
    }
}
impl<K, V: UseWalk> UseWalk for BTreeMap<K, V> {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        for v in self.values_mut() {
            v.walk_ids(f);
        }
    }
}
impl<T> UseWalk for BTreeSet<T> {
    fn walk_ids(&mut self, _f: &mut dyn FnMut(&mut Ident)) {}
}
impl<A: UseWalk, B: UseWalk> UseWalk for (A, B) {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        self.0.walk_ids(f);
        self.1.walk_ids(f);
    }
}
impl<A: UseWalk, B: UseWalk, C: UseWalk> UseWalk for (A, B, C) {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        self.0.walk_ids(f);
        self.1.walk_ids(f);
        self.2.walk_ids(f);
    }
}
impl<A: UseWalk, B: UseWalk, C: UseWalk, D: UseWalk> UseWalk for (A, B, C, D) {
    fn walk_ids(&mut self, f: &mut dyn FnMut(&mut Ident)) {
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
    fn walk(&mut self, f: &mut dyn FnMut(&mut Ident));
}
impl<T: UseWalk> WalkYes for W<'_, T> {
    fn walk(&mut self, f: &mut dyn FnMut(&mut Ident)) {
        self.0.walk_ids(f)
    }
}
pub trait WalkNo {
    fn walk(&mut self, f: &mut dyn FnMut(&mut Ident));
}
impl<T> WalkNo for &mut W<'_, T> {
    fn walk(&mut self, _f: &mut dyn FnMut(&mut Ident)) {}
}
