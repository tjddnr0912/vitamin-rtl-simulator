//! The write contract of the nine FQ parameter maps (ROADMAP §5.2 BIND-1a, ER §5.1).
//!
//! Each map is a field of type [`Bound<T>`]: every reader reads it through `Deref`
//! exactly as it read the bare map, and the one mutable accessor [`Bound::w`] is
//! visible inside this module alone, so a write outside `crate::bound` does not
//! compile. The compiler, not a grep, lists the writers: they are the moved funnel
//! bodies and the one-statement primitives of `write.rs`, the declaration tail
//! [`crate::Elaborator::bind_decl`], and the undo lanes of `undo.rs`. Nothing here changes
//! what is written, when, or in which order: each primitive is the statement its call
//! site spelled and returns what `insert` / `remove` returned.
//!
//! # The store (map, key, what an absent entry means, lifetime)
//!
//! | field | value | absent means | lifetime |
//! |---|---|---|---|
//! | `params` | `i64` | not an integral constant here (a > 64-bit value is never here) | unwound at the scope's exit (U1) |
//! | `param_meta` | `(width, signed)` | value-inferred (32 / 64 / real) | kept (META-STALE: [`crate::Elaborator::bind_decl`] never removes) ; U2, U5, U7, U8 put it back |
//! | `param_range` | [`DeclRange`] | zero-LSB raw offset, or not a declared fact (two meanings) | cleared by the value funnel ; unwound with the value |
//! | `hier_param_range` | [`DeclRange`] | as `param_range` | HIER-IMMORTAL: written and cleared with `param_range`, never unwound |
//! | `hier_params` | `i64` | no hierarchical read | HIER-IMMORTAL ; a real twin publishes here at generate scope only |
//! | `str_param_raw` | raw string literal | not a string constant | kept ; U3, U4, U7 put it back |
//! | `real_param_val` | `f64` | not a real constant | kept ; U5 suspends it, U3, U4, U7 put it back |
//! | `wide_param_bits` | `ir::ConstVal` | not a > 64-bit constant | kept ; U8 writes and never puts back |
//! | `param_type_guessed` | what is known beside the recorded meta ([`TypeMark`]) | the meta is a fact, and the constant has no other type and no real value to read | cleared by the value funnel |
//!
//! The package store (`pkg_consts`, `pkg_const_meta`, …) is not guarded here: its maps
//! have one `insert` each, in `elaborate_package` (pinned by `bound_home.rs` W3). Its
//! `$pkg$<pkg>.<name>` twins in the nine maps are FQ keys and go through this module.
//! `pkg_var_aliases` is another store with several writers and is out of W3.
//!
//! # W: the writers (write.rs)
//!
//! - The value funnel, moved verbatim: [`crate::Elaborator::bind_param_value`] (clears both
//!   ranges and the guessed mark, then binds), [`crate::Elaborator::unbind_param`] (clears the
//!   local range only), [`crate::Elaborator::bind_param_range`] (set or clear both ranges),
//!   [`crate::Elaborator::bind_wide_param`].
//! - One-statement primitives, each one map verb: `set_meta` / `clear_meta`,
//!   `set_range_raw` / `clear_range_raw` (no hierarchical twin: the package lane),
//!   `publish_hier`, `set_real` / `clear_real`, `set_str`, `set_wide_raw`
//!   / `clear_wide_raw`, `mark_guessed`.
//! - Two write orders, kept as two named sequences:
//!   - DECL-ORDER (module body, generate scope, header): hier copy, meta if `Some`,
//!     RANGE FOLD, value, range, guessed test -> [`crate::Elaborator::bind_decl`]. The range
//!     fold runs with the hier copy and the meta written and the value not (the
//!     declaration window, reachable at the generate scope), and the guessed test runs
//!     after the value write cleared the old mark; both are closures run at those
//!     positions.
//!   - PKG-ORDER (`elaborate_package`): value, RANGE FOLD, range raw set-or-clear, meta
//!     set-or-clear, each pushed on its own saved list. No hier copy, no guessed mark.
//!     It stays at its site on primitives (one caller, three out-lists). The callers of
//!     `set_range_raw` and `clear_range_raw` are counted per (file, fn) by `bound_home.rs`
//!     W6 (one call each, in `elaborate_package`).
//!
//! # U: the undo lanes (undo.rs ; map set per path, none merged)
//!
//! | lane | path | maps |
//! |---|---|---|
//! | U1 | `restore_params` | value via the funnel (re-bind clears range, hier range, guessed ; unbind clears the range only) |
//! | U2 | the enum labels of a routine's body (`push_body_enum_labels`, `put_consts_back`) | every map a declaration writes, taken whole and given back whole |
//! | U3 | SIDE8, `side_snapshot` / `side_restore` (instance array prepass) | every map but `params`, whole-map clone (quadratic: filing F-c) |
//! | U4 | `decl_keep_restore` (`$pkg$` keys) | value (raw), meta, real, str, wide, range raw: insert-if-kept, never removes |
//! | U5 | an open genvar, `open_genvar` / `close_genvar` (frames_reserve.rs: a generate loop, a routine's own genvars, a caller's while a routine's text is lowered) | as U2 ; a string and a wide constant stay readable under the genvar (`genvar_over`) |
//! | U7 | package unwind (package.rs) | value via the funnel, then real, str, meta, range raw, wide put back |
//! | U8 | routine-body package constants (package.rs push, frames_body.rs unwind) | value via the funnel, meta put back ; wide written and never put back (lane "wide not restored", reach unmeasured) |
//!
//! `put_back_{meta,range_raw,real,str,wide}` is the `match prev { Some => insert, None
//! => remove }` each lane spelled. One snapshot type is NOT built: the lanes' map sets
//! differ, and one type would restore a map a lane leaves (cells p07, p13 read the
//! leftovers).
//!
//! # Presence lanes (unchanged)
//!
//! VALUE-ABSENT, META-ABSENT, META-STALE, RANGE-ABSENT (two meanings), HIER-IMMORTAL,
//! REAL-TWIN-NO-HIER (body, header) vs REAL-TWIN-HIER (generate), STR-KEEPS-VALUE,
//! GUESSED. The meta walk (the outward walk over `param_meta` alone, `walk_key_meta`)
//! can take a name's value and its type from different keys (cell p16): `name_meta` names it.
//!
//! # R: the read lanes (read.rs, BIND-1b ; §5.2 Q-DECLKEY DK2)
//!
//! `name_meta` (META-WALK) and `name_real` (REAL-WALK) are the two one-map walks ;
//! thirteen `hit_*` lanes are the scope walk's hit tests over a map set that names one
//! of the nine maps, one per set, each in the `||` order its sites spelled (`read.rs`'s
//! head note tables the lanes, their map sets, their named entries and their sites).
//! A walk site calls its set's named entry (`lexscope/walk.rs`), which delegates to
//! `resolve_use`, whose arm's closure calls the lane. They read ; they write nothing and
//! change no presence lane. `bound_home.rs` W5 pins them: W5a-W5c a walk or closure spelled
//! at a site, W5d each lane's calls per (file, fn) (the thirteen `hit_*` rows are
//! `resolve_use`'s calls, one each ; a lane call replaced by a bare-key read is a direct
//! read, which W5a does not see), and no token of the nine maps in `lexscope/walk.rs`.
//!
//! # What the pins see, and what they do not (REVIEW-ONLY)
//!
//! The compiler refuses a raw `insert` / `remove` / `&mut` through a `Bound` field
//! outside this module. It does NOT refuse a whole-field replacement: `self.x = ..`,
//! `std::mem::swap` / `replace` of two `Bound` fields (also spelled through `use
//! std::mem::swap`), or a destructuring of the struct that moves a field out
//! (`mem::take` is refused: no `Default`). `bound_home.rs` W2 counts the field-place
//! forms it can see (`&mut <recv>.<field>`, `<recv>.<field> =`, a tuple left-hand side
//! naming a field, a `Self {` / `Elaborator {` literal) ; a write through a reference
//! bound earlier, a macro body, and a receiver spelled another way are review-only.
//! Four spellings of a whole-map replacement compile outside this module and no W rule
//! counts them (REVIEW-ONLY, batch 4 soundness lens N-S3a): `&mut (self.params)`
//! (parenthesised: F1 wants `&mut <recv>.`), `[self.params] = [..]` or another
//! struct's destructuring assignment (F3 wants `( .. ) =`), `*self.params.borrow_mut()
//! = ..` (the blanket `BorrowMut`), and W1's constructor spelled `Bound::<_>::new_empty(`
//! (W1 wants `Bound :: new_empty (`). Inside this module the tuple field `.0` is
//! reachable as well, and W0 counts `.w()` calls only (N-S3b).
//!
//! Not built here (said plainly): one storage record per name (first reader S1v-V),
//! the (`params`, `param_range`) pair as one value, one snapshot type, an accessor per
//! reader (the direct reads in their own combined orders stay at their sites).

mod frame;
mod read;
mod undo;
mod write;

pub(crate) use frame::ConstFrame;
pub(crate) use undo::{ConstAt, GENVAR_RANGE};

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;

use crate::{ir, DeclRange};

/// A map written only inside `crate::bound`. Reads go through `Deref` ; there is no
/// `Clone`, `Default` or `DerefMut`, so a write elsewhere does not compile.
#[repr(transparent)]
pub(crate) struct Bound<T>(T);

impl<T> Deref for Bound<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> Bound<T> {
    /// The constructor's empty map (`driver.rs`, nine times: `bound_home.rs` W1).
    pub(crate) fn new_empty() -> Self
    where
        T: Default,
    {
        Bound(T::default())
    }

    /// The only mutable accessor, visible in this module alone.
    #[inline]
    pub(in crate::bound) fn w(&mut self) -> &mut T {
        &mut self.0
    }
}

// `repr(transparent)`: a `Bound<T>` is the size of its `T` (asserted on the std maps the stores wrap).
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Bound<BTreeMap<String, i64>>>() == size_of::<BTreeMap<String, i64>>());
    assert!(
        size_of::<Bound<BTreeMap<String, (u32, bool)>>>()
            == size_of::<BTreeMap<String, (u32, bool)>>()
    );
    assert!(
        size_of::<Bound<BTreeMap<String, DeclRange>>>() == size_of::<BTreeMap<String, DeclRange>>()
    );
    assert!(size_of::<Bound<BTreeMap<String, String>>>() == size_of::<BTreeMap<String, String>>());
    assert!(size_of::<Bound<BTreeMap<String, f64>>>() == size_of::<BTreeMap<String, f64>>());
    assert!(
        size_of::<Bound<BTreeMap<String, ir::ConstVal>>>()
            == size_of::<BTreeMap<String, ir::ConstVal>>()
    );
    assert!(size_of::<Bound<BTreeSet<String>>>() == size_of::<BTreeSet<String>>());
};
