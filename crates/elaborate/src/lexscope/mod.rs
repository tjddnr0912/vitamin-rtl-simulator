//! The current scope (§5.2 Q-LEXSCOPE, unit LS2a): the dotted path of the scope being
//! lowered, owned here and nowhere else. The Elaborator holds one [`Scopes`] ; code outside
//! this module moves the current scope only through the named entries below (no entry takes a
//! scope argument), and reads no text of it (the bridge [`Scopes::cur_prefix_text`], LEAVE L1, is
//! private since DK1-5b).
//!
//! The representation is the same in every profile: the text `cur_prefix` (the legacy String,
//! written by the legacy rules moved here), the id `cur` of that text in a private interner
//! (one probe per scope entry), and `Saved` / [`ScopeWitness`] carry the id. Debug builds
//! check two things with `debug_assert*!` and nothing else: C-INTERN (the interner is a
//! bijection) and C-PATH (after every entry the id's text is `cur_prefix`).
//!
//! The display chain (unit LS2-d) lives here too: the named-block label chain, the root it is
//! spelled under and the class method being lowered are private fields of [`Scopes`], saved
//! only as the move-only [`SavedChain`] / [`SavedRoot`] / [`SavedMethod`] ; display text made
//! from a scope is a [`Shown`] / [`ShownCtx`], opaque, and leaves as plain data only through
//! [`scope_out`] (the door's one text exit, its sinks counted by the home tests).
//!
//! The questions code outside asks about a scope's kind or place (unit LS4: is it a package's,
//! a block-local one, under a function or inlined task, the frame of one of these routines,
//! named by a self-path) are named entries returning `bool` over the same text ; none returns
//! text, and their call sites are counted by the home tests (HC_SCOPEQ).
//!
//! The outward walk of a name (DK1-4a) is here too, in `walk.rs`: the generic walks
//! (`walk_scopes_key` and its forms, private to `walk.rs` since §5.2 Q-DECLKEY DK2), reading the
//! scope texts as this module's fields, and the named entries every scoped lookup calls, one per
//! hit set ; since DK1-4b the walks hand `hit` an [`AtKey`] and return a [`DeclKey`]. The hierarchical
//! resolver is here too (DK1-5a), in `hier.rs`: `hier_resolve`, the generate-spelling helpers (two it
//! asks ; `key_spells_indexed_singleton`, scope.rs's, since DK3-b) and its scope question `is_hier_scope`.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, DefaultHasher};

use crate::edge_gate::span_holds;

mod bind;
mod body;
mod decl;
mod disp;
mod elab;
mod frames;
mod hier;
mod key;
mod names;
mod obj;
#[cfg(test)]
mod tests;
mod walk;

pub(crate) use bind::{bind_unit, Bindings};
pub(crate) use body::{BlockLeaks, BodyDecls};
pub(crate) use decl::{Decl, DeclTag, FrameKey, MintClass};
pub(crate) use frames::{BlockNames, FrDepth, FrEntered, IterName, NameMap, NameSet, NameStack};
#[allow(unused_imports)] // named by the debug record only
pub(crate) use key::show_found;
pub(crate) use key::{
    at_same, key_in, key_same, key_show, AtKey, DeclKey, Keyed, KeyedSet, NewKey,
};
use key::{found_text, key_text};
pub(crate) use names::{bind_names, UseBinds};
#[allow(unused_imports)] // named by the debug record only
pub(crate) use names::{DKind, DType, DeclInfo, DeferTo, UseKey};
use obj::{ObjId, Objs};
pub(crate) use walk::{Use, Want};

/// An interned scope text. Private to the module: no id leaves it.
#[derive(Clone, PartialEq, Eq)]
struct ScopeId(u32);

/// The kind of scope a producer enters (§5.2 Q-SCOPEBIND B3k): the producer knows what it
/// elaborates, so its entry records it beside the text. No production path reads it: the outward
/// walk takes the text step (`walk.rs`, owner R7-5 2026-12-11) ; the record's step
/// ([`Scopes::walk_next`], by [`Self::walk_continues`]) is read by the debug dual `WalkStep` and
/// the unit tests only.
#[derive(Clone, Copy)]
pub(crate) enum ScopeKind {
    Empty,
    Definition,
    Package,
    RootInstance,
    Instance,
    InstanceArrayElem,
    InterfaceInstance,
    GenLoopIter,
    GenSingleton,
    Block,
    FrameRoutine,
    InlineTask,
    ClassMethod,
}

impl ScopeKind {
    /// Whether the record's step ([`Scopes::walk_next`]) continues past a scope of this kind
    /// (IEEE 1800-2017 23.9: up to a module, interface, program or checker boundary ; a generate
    /// block, a named block and a routine are passed through). A class method stops. The outward
    /// walk does not read it (it takes the text step, `walk.rs`, owner R7-5 2026-12-11).
    pub(crate) fn walk_continues(self) -> bool {
        match self {
            ScopeKind::GenLoopIter
            | ScopeKind::GenSingleton
            | ScopeKind::Block
            | ScopeKind::FrameRoutine
            | ScopeKind::InlineTask => true,
            ScopeKind::Empty
            | ScopeKind::Definition
            | ScopeKind::Package
            | ScopeKind::RootInstance
            | ScopeKind::Instance
            | ScopeKind::InstanceArrayElem
            | ScopeKind::InterfaceInstance
            | ScopeKind::ClassMethod => false,
        }
    }

    /// Whether a scope of this kind is a level of the design's hierarchy: an instance, or a
    /// generate block (IEEE 1800-2017 23.6, 27.4, 27.5).
    fn is_hier_level(self) -> bool {
        matches!(
            self,
            ScopeKind::RootInstance
                | ScopeKind::Instance
                | ScopeKind::InstanceArrayElem
                | ScopeKind::InterfaceInstance
                | ScopeKind::GenLoopIter
                | ScopeKind::GenSingleton
        )
    }
}

/// §5.2 Q-ESCATOM EA1: the identity a scope's own segment names, as its producer passed it (never cut
/// from the scope text ; the text stays the key). Private: no text of it leaves the module.
#[derive(Clone, PartialEq, Eq)]
struct Atom(String);

/// EA1: what made a scope's segment: a source name (`Atom`), a label with its index (`GenIdx`: a
/// generate label, or an instance array's name for one element, [`Scopes::scope_child_idx`]), a
/// name vita minted (`Mint`), or no producer record (`NoRec`: the empty scope, a block-local
/// re-entry the interner never saw).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SegKind {
    Atom,
    GenIdx,
    Mint,
    NoRec,
}

/// EA1: a scope segment's record (opaque: no Debug / Display / text out). `ambiguous` = a later
/// producer of the same text disagreed with the first (kind, parent, or generate index).
#[derive(Clone, PartialEq, Eq)]
struct SegRec {
    kind: SegKind,
    atom: Atom,
    idx: i64,
    ambiguous: bool,
}

/// EA1: the record a producer hands the interner beside the text it formed (borrowed: the one
/// allocation is the new-text branch's).
enum SegIn<'a> {
    Atom(&'a str),
    GenIdx(&'a str, i64),
    Mint,
    NoRec,
}

impl SegIn<'_> {
    /// The kind this producer record names.
    fn kind(&self) -> SegKind {
        match self {
            SegIn::Atom(_) => SegKind::Atom,
            SegIn::GenIdx(..) => SegKind::GenIdx,
            SegIn::Mint => SegKind::Mint,
            SegIn::NoRec => SegKind::NoRec,
        }
    }
}

impl SegRec {
    /// No producer record (the empty scope ; a Node before the interner fills it).
    fn norec() -> SegRec {
        SegRec {
            kind: SegKind::NoRec,
            atom: Atom(String::new()),
            idx: 0,
            ambiguous: false,
        }
    }

    /// The stored record of a producer record (the new-text branch of [`Scopes::intern`]).
    fn of_in(seg: &SegIn<'_>) -> SegRec {
        let (atom, idx) = match seg {
            SegIn::Atom(a) => (Atom(a.to_string()), 0),
            SegIn::GenIdx(l, i) => (Atom(l.to_string()), *i),
            SegIn::Mint | SegIn::NoRec => (Atom(String::new()), 0),
        };
        SegRec {
            kind: seg.kind(),
            atom,
            idx,
            ambiguous: false,
        }
    }
}

/// The record of one interned scope (§5.2 Q-SCOPEBIND B3k): its first producer's kind, the
/// scope current at that entry, and whether its own segment spells a `.` at which the record's
/// step ([`Scopes::walk_next`]) stops ([`Scopes::dot_blocks`]). The outward walk's own step
/// reads none of it (its debug dual `WalkStep` does).
#[derive(Clone)]
struct Node {
    kind: ScopeKind,
    parent: ScopeId,
    dot_blocks: bool,
    seg: SegRec,
}

/// The current scope and the interner of every scope text entered so far.
pub(crate) struct Scopes {
    cur_prefix: String,
    cur: ScopeId,
    /// §5.2 Q-NETBIND U1: the object of the current scope (`None`: a block-local initializer's
    /// re-entry, `scope_reenter_init`, and every scope opened under it).
    cur_obj: Option<ObjId>,
    /// U1: the scope objects (records only: the openers find or open them, no answer reads one ;
    /// `obj_out` drains them).
    objs: Objs,
    names: Vec<String>,
    /// The text -> id half of the interner. A hash map, not a `BTreeMap`: it is probed
    /// once per scope entry and never iterated, so no order of it can reach output ; the
    /// hasher has fixed keys, so a probe does the same work on every run.
    ids: HashMap<String, ScopeId, BuildHasherDefault<DefaultHasher>>,
    /// One [`Node`] per interned id, indexed as `names` (C-INTERN).
    nodes: Vec<Node>,
    /// Per interned id: has a producer opened an instance or a generate block of this text ? Not the
    /// node's `kind`, the first producer's: a module's own checks and its root instance share a text.
    hier_level: Vec<bool>,
    // §4.5.426: the named-block label chain in effect while lowering statements
    // (pushed by the `Stmt::Block`/`Stmt::Fork` arms for a user label; replaced by
    // `[task]` while an inline task body lowers; empty in a frame body), and the two
    // sidecars it records into (`push_stmt` for a SysTask, the `$sformatf` lowering).
    disp_chain: Vec<String>,
    /// §4.5.435: the DECLARING scope the chain is rooted at while a subroutine body
    /// lowers — the module instance (display spelling) for an inlined task, the
    /// frame's own `<inst>.<name>` for a frame body; `None` = the process's own
    /// scope (`display_prefix`). A recorded chain is absolute (`scope_chain_abs`).
    disp_root: Option<String>,
    /// §4.5.437: `<class>.<method>` while a class method body lowers — the
    /// diagnostic context (`record_stmt_loc`) of a statement inside it, stored with
    /// a leading `.` so the engine prefixes the calling process's scope.
    disp_method: Option<String>,
    /// §4.5.435: the path of the module INSTANCE being elaborated — the current scope
    /// without the generate-scope segments `with_scope` appends inside it. A subroutine is
    /// declared by the module, so `%m` in its body names this (IEEE §21.2.1), whatever
    /// generate scope or frame chain called it (mark [`Mark::Inst`] ; LS3b).
    mark_inst: ScopeRef,
    /// The scope in force when `func_table` / `task_table` were collected — the scope every
    /// function / task in them is DECLARED in (mark [`Mark::TfDecl`]). Their keys are relative
    /// to it ; a routine's text is read there (`with_function_scope`, `instance_of_function`),
    /// and `default_binding_matches_decl_scope` compares with it (IEEE 1800-2017 13.5.3).
    mark_tf_decl: ScopeRef,
    /// The instance scope `decl_pos` describes (mark [`Mark::DeclPos`]): the use-before-
    /// declaration check fires only when a name resolved to THAT scope's binding.
    mark_decl_pos: ScopeRef,
    /// The generate scopes the walk has open, innermost last: each one's scope, the source
    /// range of the construct that opened it (the `if` / `case` / `for` / block), and for a
    /// generate-for iteration the genvar key it binds — which sits at the ENCLOSING
    /// scope's key, shadowing a same-named constant there. Read only by the §11.5.1
    /// zero-width claim ([`Self::gen_binding_encloses`]), to tell whether a name binds
    /// where the select's own text does.
    gen_text: Vec<(ScopeId, hdl_ast::Span, Option<NewKey>)>,
    /// Where the inlined bodies around the text that is being lowered were called from: one `$<id>` for
    /// each call that did not stand in the scope declaring its task ([`Elaborator::with_task_scope`]).
    call_tag: String,
    /// EA1: how many times a producer's record disagreed with a stored one (a node marked ambiguous).
    ambig_marks: u32,
    /// EA1: how many routine-table records the birth door marked ambiguous (`rtn.rs`).
    rtn_ambig_marks: u32,
    /// EA1 (round c, review N1): the birth door's serial — each routine-table entry is born with
    /// the next one (`RtnEntry::id`), so a record an answer used is named by its birth, not by the
    /// key's text (two instance windows file one text twice).
    rtn_births: u32,
    /// EA1 (round c, review N1): the serials of the routine-table entries the birth door marked
    /// ambiguous, kept past the instance window that held the entry (the tables are per window).
    rtn_marked: std::collections::BTreeSet<u32>,
}

/// One of the three scalar marks of [`Scopes`] (LS3b): a scope remembered beside the current
/// one, written and read only through the `mark_*` entries.
pub(crate) enum Mark {
    /// The module instance being elaborated (`mark_inst` ; the Elaborator's `inst_prefix` until LS3b).
    Inst,
    /// The scope the routine tables were collected in (`mark_tf_decl` ; the Elaborator's
    /// `tf_decl_scope` until LS3b).
    TfDecl,
    /// The scope `decl_pos` describes (`mark_decl_pos` ; the Elaborator's `decl_pos_scope` until LS3b).
    DeclPos,
}

/// A store keyed by a scope (LS3b): the map is private and ordered by the scope's TEXT (a
/// `BTreeMap<String, V>`), so an order it is drained in is the text order it always was ;
/// no method returns or takes a key text but [`Self::entry_under_cur`]'s instance name and
/// the drained keys as [`Shown`].
pub(crate) struct ScopeKeyed<V>(BTreeMap<String, V>);

/// A re-entry token: the scope that was current before an opener. Move-only ; consumed by
/// [`Scopes::scope_restore`] ; dropping one unrestored is a debug assertion.
#[must_use]
pub(crate) struct Saved {
    id: ScopeId,
    obj: Option<ObjId>,
}

/// A carried scope (unit LS3): a scope held outside the module — a deferred record's lowering
/// scope, a parameter that names one. Clone and an opaque Debug, nothing else: it is re-entered
/// with [`Scopes::scope_swap`] / [`Scopes::scope_repoint`] ; its text does not leave the module
/// (DK1-5a: [`Scopes::scope_text`] is private, [`Scopes::key_under`] returns an [`AtKey`]).
pub(crate) struct ScopeRef(ScopeId, Option<ObjId>);

/// The set of `(span, scope)` pairs [`crate::Elaborator::report_at`] has reported: opaque,
/// made empty by `Default`, read and written only by that entry.
#[derive(Default)]
pub(crate) struct ReportedAt(std::collections::BTreeSet<(u32, u32, String)>);

/// A debug witness of the current scope at one point of a fn, checked later against the
/// current scope by [`Scopes::scope_witness_check`] (wire_ports' parent / child toggles).
#[must_use]
pub(crate) struct ScopeWitness {
    id: ScopeId,
}

/// Display / output text made from a scope (a `%m` path, an `[in …]` label, a frame's
/// path): opaque. It leaves as plain text only through [`scope_out`]. `Default` is the
/// empty text (a profile row's fail-safe default, `ProcIdentRow`).
#[derive(Default)]
pub(crate) struct Shown(String);

/// The diagnostic context of "here" (the `[in …]` frames): opaque. It leaves only through
/// [`scope_out`].
pub(crate) struct ShownCtx(Vec<diag::Frame>);

/// A saved display label chain: move-only, restored by [`Scopes::disp_restore_chain`].
#[must_use]
pub(crate) struct SavedChain(Vec<String>);

/// A saved display root: move-only, restored by [`Scopes::disp_restore_root`].
#[must_use]
pub(crate) struct SavedRoot(Option<String>);

/// A saved class-method display text: move-only, restored by
/// [`Scopes::disp_restore_method`].
#[must_use]
pub(crate) struct SavedMethod(Option<String>);

/// The boundary: a value whose plain form leaves the module through [`scope_out`] (two
/// impls: `Shown` -> `String`, `ShownCtx` -> `Vec<diag::Frame>`).
pub(crate) trait Outgoing {
    type Plain;
    fn plain(self) -> Self::Plain;
}

impl Outgoing for Shown {
    type Plain = String;
    fn plain(self) -> String {
        self.0
    }
}

impl Outgoing for ShownCtx {
    type Plain = Vec<diag::Frame>;
    fn plain(self) -> Vec<diag::Frame> {
        self.0
    }
}

/// §5.2 Q-NETBIND U1: a label object carried from its opener to its iterations / elements
/// (opaque ; `None`: opened under a scope without an object).
pub(crate) struct LabelRef(Option<ObjId>);

/// U1: the object records at the drain, plain only through [`scope_out`].
pub(crate) struct ObjDrain(crate::escatom::ObjOut);

impl Outgoing for ObjDrain {
    type Plain = crate::escatom::ObjOut;
    fn plain(self) -> crate::escatom::ObjOut {
        self.0
    }
}

/// §5.2 Q-ESCATOM EA1: the dual's counts at the drain (TW-LATE, scope nodes marked, routine
/// records marked), plain only through [`scope_out`].
pub(crate) struct AmbigCounts(u32, u32, u32);

impl Outgoing for AmbigCounts {
    type Plain = (u32, u32, u32);
    fn plain(self) -> (u32, u32, u32) {
        (self.0, self.1, self.2)
    }
}

/// THE one way text made from a scope leaves as plain data (a sidecar, a diagnostic's
/// context, a `%m` byte string): it consumes the opaque value.
pub(crate) fn scope_out<T: Outgoing>(t: T) -> T::Plain {
    t.plain()
}

/// The one text -> `Shown` entry: a display text the caller spells itself (a class
/// method's `<class>.<method>`), made from no scope.
pub(crate) fn shown_from_spelling(s: String) -> Shown {
    Shown(s)
}

/// The shims' wrappers (private): a display text, a context, a saved root.
fn wrap_shown(s: String) -> Shown {
    Shown(s)
}

fn wrap_ctx(v: Vec<diag::Frame>) -> ShownCtx {
    ShownCtx(v)
}

fn wrap_root(r: Option<String>) -> SavedRoot {
    SavedRoot(r)
}

impl Clone for Shown {
    fn clone(&self) -> Self {
        Shown(self.0.clone())
    }
}

impl Clone for ShownCtx {
    fn clone(&self) -> Self {
        ShownCtx(self.0.clone())
    }
}

impl std::fmt::Debug for Shown {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Shown(..)")
    }
}

impl std::fmt::Debug for ShownCtx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ShownCtx(..)")
    }
}

impl Clone for ScopeRef {
    fn clone(&self) -> Self {
        ScopeRef(self.0.clone(), self.1)
    }
}

impl std::fmt::Debug for ScopeRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ScopeRef(..)")
    }
}

impl Drop for Saved {
    fn drop(&mut self) {
        debug_assert!(
            std::thread::panicking(),
            "a lexscope `Saved` was dropped without `scope_restore`"
        );
    }
}

/// ZN: asserts at compile time that a type does NOT implement any of the listed traits: with
/// only the `()` impl the `_` below is inferred ; when the type has one of the traits a second
/// impl applies and the inference is ambiguous, so the build fails at that `zn!` line.
macro_rules! zn {
    ($t:ty: $($tr:path),+ $(,)?) => {
        const _: fn() = || {
            trait AmbiguousIfImpl<A> {
                fn some_item() {}
            }
            impl<T: ?Sized> AmbiguousIfImpl<()> for T {}
            $({
                #[allow(dead_code)]
                struct Invalid;
                impl<T: ?Sized + $tr> AmbiguousIfImpl<Invalid> for T {}
            })+
            let _ = <$t as AmbiguousIfImpl<_>>::some_item;
        };
    };
}

zn!(Scopes: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(ScopeKind: PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(Node: PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(Saved: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(ScopeWitness: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(SavedChain: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(SavedRoot: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(SavedMethod: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default);
zn!(Shown: PartialEq, Eq, PartialOrd, Ord, core::hash::Hash, core::fmt::Display, Copy,
    AsRef<str>, core::borrow::Borrow<str>, core::ops::Deref<Target = str>, Into<String>);
zn!(ShownCtx: PartialEq, Eq, PartialOrd, Ord, core::hash::Hash, core::fmt::Display, Copy, Default,
    IntoIterator);
zn!(ScopeRef: Copy, PartialEq, Eq, PartialOrd, Ord, core::hash::Hash, core::fmt::Display, Default,
    AsRef<str>, core::borrow::Borrow<str>, core::ops::Deref<Target = str>, Into<String>);
zn!(ReportedAt: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug);
zn!(ScopeKeyed<()>: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default,
    IntoIterator);
zn!(Keyed<()>: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator);
zn!(KeyedSet: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator);
zn!(NewKey: Copy, PartialEq, Eq, PartialOrd, Ord, core::hash::Hash, core::fmt::Display, core::fmt::Debug,
    Default, AsRef<str>, core::borrow::Borrow<str>, core::borrow::Borrow<String>, core::ops::Deref<Target = str>,
    Into<String>, From<String>);
zn!(AtKey: Clone, Copy, PartialEq, Eq, PartialOrd, Ord, core::hash::Hash, core::fmt::Display, core::fmt::Debug,
    Default, AsRef<str>, core::borrow::Borrow<str>, core::borrow::Borrow<String>, core::ops::Deref<Target = str>,
    Into<String>, From<String>);
zn!(DeclKey: Clone, Copy, PartialEq, Eq, PartialOrd, Ord, core::hash::Hash, core::fmt::Display, core::fmt::Debug,
    Default, AsRef<str>, core::borrow::Borrow<str>, core::borrow::Borrow<String>, core::ops::Deref<Target = str>,
    Into<String>, From<String>);

zn!(NameStack<()>: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator,
    core::ops::Deref<Target = Vec<(String, ())>>, AsRef<Vec<(String, ())>>,
    core::borrow::Borrow<Vec<(String, ())>>, Extend<(String, ())>, FromIterator<(String, ())>,
    From<Vec<(String, ())>>, Into<Vec<(String, ())>>);
zn!(FrDepth: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, Default, From<usize>,
    Into<usize>);
zn!(NameSet: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator,
    core::ops::Deref<Target = std::collections::BTreeSet<String>>, AsRef<std::collections::BTreeSet<String>>,
    core::borrow::Borrow<std::collections::BTreeSet<String>>, Extend<String>, FromIterator<String>,
    From<std::collections::BTreeSet<String>>, Into<std::collections::BTreeSet<String>>);
zn!(FrEntered: Clone, Default, core::fmt::Debug, IntoIterator);
zn!(NameMap<()>: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator,
    core::ops::Deref<Target = BTreeMap<String, ()>>, AsRef<BTreeMap<String, ()>>,
    core::borrow::Borrow<BTreeMap<String, ()>>, Extend<(String, ())>, FromIterator<(String, ())>,
    From<BTreeMap<String, ()>>, Into<BTreeMap<String, ()>>);
zn!(BlockNames: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator,
    core::ops::Deref<Target = BTreeMap<u32, std::collections::BTreeSet<String>>>,
    AsRef<BTreeMap<u32, std::collections::BTreeSet<String>>>,
    core::borrow::Borrow<BTreeMap<u32, std::collections::BTreeSet<String>>>,
    Extend<(u32, std::collections::BTreeSet<String>)>, FromIterator<(u32, std::collections::BTreeSet<String>)>,
    From<BTreeMap<u32, std::collections::BTreeSet<String>>>, Into<BTreeMap<u32, std::collections::BTreeSet<String>>>);
zn!(IterName: Clone, Copy, PartialEq, PartialOrd, core::hash::Hash, core::fmt::Debug, IntoIterator,
    core::ops::Deref<Target = Option<String>>, AsRef<Option<String>>, core::borrow::Borrow<Option<String>>,
    From<Option<String>>, Into<Option<String>>);

impl Scopes {
    /// The empty current scope (the Elaborator's initial value).
    pub(crate) fn new() -> Scopes {
        let mut s = Scopes {
            cur_prefix: String::new(),
            cur: ScopeId(0),
            cur_obj: Some(obj::ROOT),
            objs: Objs::new(),
            names: Vec::new(),
            ids: HashMap::default(),
            disp_chain: Vec::new(),
            disp_root: None,
            disp_method: None,
            mark_inst: ScopeRef(ScopeId(0), Some(obj::ROOT)),
            mark_tf_decl: ScopeRef(ScopeId(0), Some(obj::ROOT)),
            mark_decl_pos: ScopeRef(ScopeId(0), Some(obj::ROOT)),
            gen_text: Vec::new(),
            nodes: Vec::new(),
            call_tag: String::new(),
            hier_level: Vec::new(),
            ambig_marks: 0,
            rtn_ambig_marks: 0,
            rtn_births: 0,
            rtn_marked: std::collections::BTreeSet::new(),
        };
        // The empty text is id 0: the three marks start at the empty scope.
        let empty = Node {
            seg: SegRec::norec(),
            kind: ScopeKind::Empty,
            parent: ScopeId(0),
            dot_blocks: false,
        };
        s.cur = s.intern("", empty, SegIn::NoRec);
        s.c_path();
        s
    }

    /// The current scope's text, read inside this module only (LEAVE L1 closed at DK1-5b: no
    /// reader is left outside).
    fn cur_prefix_text(&self) -> &str {
        &self.cur_prefix
    }

    /// The keys of `keys` formed under the current scope, each once, in text order: a package
    /// fold's saved keys (DK1-5b: `decl_keep_snapshot`'s one scope question). Sorted, deduplicated
    /// and filtered in the caller's Vec: no second collection and no `<prefix>.` text formed.
    pub(crate) fn keys_under_cur<'k>(&self, mut keys: Vec<&'k NewKey>) -> Vec<&'k NewKey> {
        let prefix = self.cur_prefix_text();
        let mine = |k: &NewKey| {
            let k = key_text(k);
            k.len() > prefix.len() && k.starts_with(prefix) && k.as_bytes()[prefix.len()] == b'.'
        };
        keys.sort_unstable_by(|a, b| key_text(a).cmp(key_text(b)));
        keys.dedup_by(|a, b| key_text(a) == key_text(b));
        debug_assert!(
            keys.iter().all(|k| mine(k)),
            "a package fold saved a key outside its own prefix {prefix}"
        );
        keys.retain(|k| mine(k));
        keys
    }

    /// Opener: make `text` the current scope ; the scope that was current is returned. A
    /// text new to the interner gets `node`. No object (U1: its caller is a block-local
    /// initializer's re-entry, which carries none).
    fn scope_swap_text(&mut self, text: String, node: Node) -> Saved {
        let id = self.intern(&text, node, SegIn::NoRec);
        self.swap_to(id, text, None)
    }

    /// The second half of an opener: `id` (the interned `text`) becomes current.
    fn swap_to(&mut self, id: ScopeId, text: String, obj: Option<ObjId>) -> Saved {
        let saved = Saved {
            id: std::mem::replace(&mut self.cur, id),
            obj: std::mem::replace(&mut self.cur_obj, obj),
        };
        self.cur_prefix = text;
        self.c_path();
        saved
    }

    /// Opener: enter the definition scope `name` (a module's or interface's own checks, no
    /// instance path): a Definition node under the empty scope.
    pub(crate) fn scope_swap_def(&mut self, name: String) -> Saved {
        let node = Node {
            seg: SegRec::norec(),
            kind: ScopeKind::Definition,
            parent: ScopeId(0),
            dot_blocks: Self::dot_blocks(&name),
        };
        let id = self.intern(&name, node, SegIn::Atom(&name));
        let o = self.objs.obj_open(
            obj::ROOT,
            &id,
            obj::class(ScopeKind::Definition, SegKind::Atom),
            None,
        );
        self.swap_to(id, name, Some(o))
    }

    /// Opener: re-enter the scope a block-local initializer was recorded under (`key`,
    /// `flush_block_local_inits`). A text entered before is that scope ; a text never
    /// entered is interned as PRE did, as a Block node under its prefix's scope.
    pub(crate) fn scope_reenter_init(&mut self, key: String) -> Saved {
        if let Some(id) = self.ids.get(&key).cloned() {
            let saved = Saved {
                id: std::mem::replace(&mut self.cur, id),
                obj: self.cur_obj.take(),
            };
            self.cur_prefix = key;
            self.c_path();
            return saved;
        }
        let (prefix, seg) = key.rsplit_once('.').unwrap_or(("", key.as_str()));
        let node = Node {
            seg: SegRec::norec(),
            kind: ScopeKind::Block,
            parent: self.ids.get(prefix).cloned().unwrap_or(ScopeId(0)),
            dot_blocks: Self::dot_blocks(seg),
        };
        self.scope_swap_text(key, node)
    }

    /// Opener: make the empty path the current scope (the `mem::take` form): id 0, no intern.
    pub(crate) fn scope_swap_empty(&mut self) -> Saved {
        let saved = Saved {
            id: std::mem::replace(&mut self.cur, ScopeId(0)),
            obj: self.cur_obj.replace(obj::ROOT),
        };
        self.cur_prefix.clear();
        self.c_path();
        saved
    }

    /// Opener: enter the package scope `$pkg$<pkg>`: a Package node under the empty scope.
    pub(crate) fn scope_swap_pkg(&mut self, pkg: &str) -> Saved {
        let text = format!("$pkg${pkg}");
        let node = Node {
            seg: SegRec::norec(),
            kind: ScopeKind::Package,
            parent: ScopeId(0),
            dot_blocks: Self::dot_blocks(&text),
        };
        let id = self.intern(&text, node, SegIn::Atom(pkg));
        let o = self.objs.obj_open(
            obj::ROOT,
            &id,
            obj::class(ScopeKind::Package, SegKind::Atom),
            None,
        );
        self.swap_to(id, text, Some(o))
    }

    /// Opener: enter the child segment `seg` of the current scope (with_scope's rule: a
    /// segment of the empty path is the segment itself, else `<cur>.<seg>`). The child text
    /// is formed in the current text's own buffer, which the restore overwrites in place: no
    /// String per entry (the buffer grows only past its longest text so far ; a text new to
    /// the interner is copied into it).
    /// A text new to the interner gets a `kind` node under the scope current at the entry.
    fn scope_enter(&mut self, kind: ScopeKind, seg: &str) -> Saved {
        self.scope_enter_seg(kind, seg, SegIn::Mint)
    }

    /// [`Self::scope_enter`] with the producer's segment record `rec` (EA1).
    fn scope_enter_seg(&mut self, kind: ScopeKind, seg: &str, rec: SegIn<'_>) -> Saved {
        let node = Node {
            seg: SegRec::norec(),
            kind,
            parent: self.cur.clone(),
            dot_blocks: Self::dot_blocks(seg),
        };
        let mut new_prefix = std::mem::take(&mut self.cur_prefix);
        if !new_prefix.is_empty() {
            new_prefix.push('.');
        }
        new_prefix.push_str(seg);
        let class = obj::class(kind, rec.kind());
        let id = self.intern(&new_prefix, node, rec);
        let o = self
            .cur_obj
            .map(|p| self.objs.obj_open(p, &id, class, None));
        self.swap_to(id, new_prefix, o)
    }

    /// Opener: enter the `$blk$` segments `segs` in order, each a Block node under the one
    /// before (a joined block-local prefix, C5) ; ONE `Saved`, the scope current before the
    /// first.
    fn scope_enter_chain(&mut self, segs: &[String]) -> Saved {
        let saved = self.scope_hold();
        for seg in segs {
            let inner = self.scope_enter(ScopeKind::Block, seg);
            std::mem::forget(inner);
        }
        saved
    }

    /// Opener that does not move: the current scope, saved for a later restore (a loop that
    /// re-points once per item and restores once after it).
    pub(crate) fn scope_hold(&self) -> Saved {
        Saved {
            id: self.cur.clone(),
            obj: self.cur_obj,
        }
    }

    /// Re-point the current scope to the carried scope `at` inside an open pair (its `Saved`
    /// is untouched). No interner probe: the id is `at`'s, its text written in place.
    pub(crate) fn scope_repoint(&mut self, at: &ScopeRef) {
        self.cur = at.0.clone();
        self.cur_obj = at.1;
        self.cur_prefix.clone_from(&self.names[self.cur.0 as usize]);
        self.c_path();
    }

    /// The current scope as a carried value (an id copy, no text).
    pub(crate) fn scope_carry(&self) -> ScopeRef {
        ScopeRef(self.cur.clone(), self.cur_obj)
    }

    /// Opener: re-enter the carried scope `at` ; the scope that was current is returned. No
    /// interner probe: the id is `at`'s, its text written in place as [`Self::scope_restore`]
    /// writes it.
    pub(crate) fn scope_swap(&mut self, at: &ScopeRef) -> Saved {
        let saved = Saved {
            id: std::mem::replace(&mut self.cur, at.0.clone()),
            obj: std::mem::replace(&mut self.cur_obj, at.1),
        };
        self.cur_prefix.clone_from(&self.names[self.cur.0 as usize]);
        self.c_path();
        saved
    }

    /// A carried scope's text, read inside this module only (LEAVE L6 closed at DK1-5a: its last reader
    /// outside, hier_resolve, moved into this module's `hier.rs`). The interner's id -> text read: no
    /// allocation, no probe.
    fn scope_text(&self, at: &ScopeRef) -> &str {
        &self.names[at.0 .0 as usize]
    }

    /// The key a read of `name` probes under the carried scope `at` (the empty scope's key is the
    /// name itself), typed (DK1-5a: LEAVE L5 closed).
    pub(crate) fn key_under(&self, at: &ScopeRef, name: &str) -> AtKey {
        let prefix = &self.names[at.0 .0 as usize];
        if prefix.is_empty() {
            AtKey(name.to_string())
        } else {
            AtKey(format!("{}.{}", prefix, name))
        }
    }

    /// Closer: the scope `saved` was taken from becomes current again.
    pub(crate) fn scope_restore(&mut self, saved: Saved) {
        let id = saved.id.clone();
        let saved_obj = saved.obj;
        std::mem::forget(saved);
        self.cur_prefix.clone_from(&self.names[id.0 as usize]);
        self.cur = id;
        self.cur_obj = saved_obj;
        self.c_path();
    }

    /// A witness of the current scope, for a later [`Self::scope_witness_check`].
    pub(crate) fn scope_witness(&self) -> ScopeWitness {
        ScopeWitness {
            id: self.cur.clone(),
        }
    }

    /// Debug check: the current scope is the one `w` witnessed.
    pub(crate) fn scope_witness_check(&self, w: &ScopeWitness) {
        debug_assert_eq!(
            self.cur.0, w.id.0,
            "the current scope moved since its witness was taken"
        );
    }

    /// The display chain is saved and emptied (a frame / class-method body is its own `%m`
    /// scope).
    pub(crate) fn disp_chain_take(&mut self) -> SavedChain {
        SavedChain(std::mem::take(&mut self.disp_chain))
    }

    /// The display chain is saved and becomes the one label `seg` (an inlined task body).
    pub(crate) fn disp_chain_swap_single(&mut self, seg: &str) -> SavedChain {
        SavedChain(std::mem::replace(
            &mut self.disp_chain,
            vec![seg.to_string()],
        ))
    }

    /// D11: the display chain is saved and becomes the one label of routine key `k` (an inlined task body).
    pub(crate) fn disp_chain_swap_rtn(&mut self, k: &RtnKey) -> SavedChain {
        self.disp_chain_swap_single(&k.0)
    }

    /// A user block label joins the display chain.
    pub(crate) fn disp_chain_push(&mut self, label: String) {
        self.disp_chain.push(label);
    }

    /// The innermost label leaves the display chain.
    pub(crate) fn disp_chain_pop(&mut self) {
        self.disp_chain.pop();
    }

    /// Whether no block label is in the display chain.
    pub(crate) fn disp_chain_is_empty(&self) -> bool {
        self.disp_chain.is_empty()
    }

    /// Closer: the display chain `saved` was taken from is in effect again.
    pub(crate) fn disp_restore_chain(&mut self, saved: SavedChain) {
        self.disp_chain = saved.0;
    }

    /// The display root is saved and becomes the empty root (a class method body).
    pub(crate) fn disp_root_swap_empty(&mut self) -> SavedRoot {
        SavedRoot(self.disp_root.replace(String::new()))
    }

    /// Closer: the display root `saved` was taken from is in effect again.
    pub(crate) fn disp_restore_root(&mut self, saved: SavedRoot) {
        self.disp_root = saved.0;
    }

    /// The class-method display text is saved and becomes `method` (`<class>.<method>`).
    pub(crate) fn disp_class_method_swap(&mut self, method: String) -> SavedMethod {
        SavedMethod(self.disp_method.replace(method))
    }

    /// Whether no class method body is being lowered.
    pub(crate) fn class_method_is_none(&self) -> bool {
        self.disp_method.is_none()
    }

    /// Closer: the class-method display text `saved` was taken from is in effect again.
    pub(crate) fn disp_restore_method(&mut self, saved: SavedMethod) {
        self.disp_method = saved.0;
    }

    /// The child scope `inst_name` of the current scope (a child instance's path),
    /// interned: `child_prefix`'s text.
    pub(crate) fn scope_child(&mut self, kind: ScopeKind, inst_name: &str, def: &str) -> ScopeRef {
        let text = self.child_prefix(inst_name);
        let node = Node {
            seg: SegRec::norec(),
            kind,
            parent: self.cur.clone(),
            dot_blocks: Self::dot_blocks(inst_name),
        };
        let id = self.intern(&text, node, SegIn::Atom(inst_name));
        let class = obj::class(kind, SegKind::Atom);
        let o = self
            .cur_obj
            .map(|p| self.objs.obj_open(p, &id, class, Some(def)));
        ScopeRef(id, o)
    }

    /// [`Self::scope_child`] of an instance-array element `text` (`<label>[<idx>]`, formed by
    /// its producer): the record is the label and the index (EA1).
    pub(crate) fn scope_child_idx(
        &mut self,
        kind: ScopeKind,
        text: &str,
        label: &str,
        idx: i64,
        def: &str,
        arr: &LabelRef,
    ) -> ScopeRef {
        let full = self.child_prefix(text);
        let node = Node {
            seg: SegRec::norec(),
            kind,
            parent: self.cur.clone(),
            dot_blocks: Self::dot_blocks(text),
        };
        let id = self.intern(&full, node, SegIn::GenIdx(label, idx));
        let class = obj::class(kind, SegKind::GenIdx);
        let o = self
            .cur_obj
            .map(|p| self.objs.obj_open(p, &id, class, Some(def)));
        self.attach_to(o, arr, idx);
        ScopeRef(id, o)
    }

    /// §5.2 Q-NETBIND U1: the label object `name` (a generate-for label, an instance array's name)
    /// under the current object, opened before its iterations / elements so a 0-trip loop keeps it
    /// (IEEE 1800-2017 27.4). `None` under a scope without an object.
    pub(crate) fn label_open(&mut self, name: &str) -> LabelRef {
        LabelRef(self.cur_obj.map(|p| self.objs.label_obj_open(p, name)))
    }

    /// U1: the current object (a generate-for iteration just entered) is iteration `idx` of `lab`.
    fn attach_cur(&mut self, lab: &LabelRef, idx: i64) {
        self.attach_to(self.cur_obj, lab, idx);
    }

    /// U1: object `o` (an instance-array element, a generate-for iteration) is index `idx` of the
    /// label `lab` ; nothing when either has no object.
    fn attach_to(&mut self, o: Option<ObjId>, lab: &LabelRef, idx: i64) {
        if let (Some(o), Some(l)) = (o, lab.0) {
            self.objs.attach(o, l, idx);
        }
    }

    /// U1's drain: the object records as plain data (read by the dual lane's pins only).
    pub(crate) fn obj_out(&self) -> ObjDrain {
        ObjDrain(self.objs.out(&self.names))
    }

    /// Child prefix = current prefix + child instance name.
    fn child_prefix(&self, inst_name: &str) -> String {
        if self.cur_prefix.is_empty() {
            inst_name.to_string()
        } else {
            format!("{}.{}", self.cur_prefix, inst_name)
        }
    }

    /// A carried scope as display / output text (its raw path, no display spelling).
    pub(crate) fn scope_shown(&self, at: &ScopeRef) -> Shown {
        Shown(self.names[at.0 .0 as usize].clone())
    }

    /// The current scope as display / output text (its raw path, no display spelling: a
    /// profile row's instance scope, `ProcIdentRow`).
    pub(crate) fn cur_shown(&self) -> Shown {
        Shown(self.cur_prefix.clone())
    }

    /// The current scope for a message: its raw path in backquotes, or `none` when the
    /// current scope is the empty path.
    pub(crate) fn cur_shown_quoted_or(&self, none: &str) -> Shown {
        if self.cur_prefix.is_empty() {
            Shown(none.to_string())
        } else {
            Shown(format!("`{}`", self.cur_prefix))
        }
    }

    /// The slot of mark `m`.
    fn mark_slot(&mut self, m: Mark) -> &mut ScopeRef {
        match m {
            Mark::Inst => &mut self.mark_inst,
            Mark::TfDecl => &mut self.mark_tf_decl,
            Mark::DeclPos => &mut self.mark_decl_pos,
        }
    }

    /// The text of mark `m` (read inside the module only).
    fn mark_text(&self, m: Mark) -> &str {
        let id = match m {
            Mark::Inst => &self.mark_inst,
            Mark::TfDecl => &self.mark_tf_decl,
            Mark::DeclPos => &self.mark_decl_pos,
        };
        &self.names[id.0 .0 as usize]
    }

    /// The scope mark `m` holds, as a number for a record's key.
    fn mark_id(&self, m: Mark) -> u32 {
        match m {
            Mark::Inst => self.mark_inst.0 .0,
            Mark::TfDecl => self.mark_tf_decl.0 .0,
            Mark::DeclPos => self.mark_decl_pos.0 .0,
        }
    }

    /// Mark `m` becomes the carried scope `at` ; the scope it held is returned.
    pub(crate) fn mark_swap(&mut self, m: Mark, at: &ScopeRef) -> ScopeRef {
        std::mem::replace(self.mark_slot(m), at.clone())
    }

    /// Mark `m` becomes the current scope ; the scope it held is returned.
    pub(crate) fn mark_swap_here(&mut self, m: Mark) -> ScopeRef {
        let here = ScopeRef(self.cur.clone(), self.cur_obj);
        std::mem::replace(self.mark_slot(m), here)
    }

    /// Mark `m` becomes `at` (a restore of what a swap returned).
    pub(crate) fn mark_put(&mut self, m: Mark, at: ScopeRef) {
        *self.mark_slot(m) = at;
    }

    /// Mark `m` and `at` exchange their scopes.
    pub(crate) fn mark_exchange(&mut self, m: Mark, at: &mut ScopeRef) {
        std::mem::swap(self.mark_slot(m), at);
    }

    /// Opener: re-enter the scope mark `m` holds ; the scope that was current is returned.
    /// No interner probe (the mark's id, its text written in place).
    pub(crate) fn swap_to_mark(&mut self, m: Mark) -> Saved {
        let at = match m {
            Mark::Inst => self.mark_inst.clone(),
            Mark::TfDecl => self.mark_tf_decl.clone(),
            Mark::DeclPos => self.mark_decl_pos.clone(),
        };
        self.scope_swap(&at)
    }

    /// Is the current scope the module instance's own — not a generate block's or a
    /// routine's below it (and not the empty scope)?
    pub(crate) fn cur_is_inst_top(&self) -> bool {
        let inst = self.mark_text(Mark::Inst);
        !inst.is_empty() && self.cur_prefix == inst
    }

    /// Is the current scope the one the routine tables were collected in?
    pub(crate) fn cur_is_tf_decl(&self) -> bool {
        self.cur_prefix == self.mark_text(Mark::TfDecl)
    }

    /// Is the current scope the module instance's own, or under it only through
    /// SYNTHESIZED segments (`$func$…`, `$blk$…`, a class method's: each one starting with
    /// `$`)? (`hier_leaf_scope`'s guard, `expr_size_hier.rs`.)
    pub(crate) fn cur_is_inst_top_or_synth_below(&self) -> bool {
        let Some(rest) = self.cur_prefix.strip_prefix(self.mark_text(Mark::Inst)) else {
            return false;
        };
        if rest.is_empty() {
            return true;
        }
        let Some(rest) = rest.strip_prefix('.') else {
            return false;
        };
        rest.split('.').all(|s| s.starts_with('$'))
    }

    /// Is the carried scope `at` a package's (a `$pkg$…` path: the package pre-sweep)?
    /// (`hier_resolve`'s guard, this module's `hier.rs` since DK1-5a.)
    pub(crate) fn scope_is_pkg(&self, at: &ScopeRef) -> bool {
        self.names[at.0 .0 as usize].starts_with("$pkg$")
    }

    /// Is the current scope inside a function's or an inlined task's body (a `$func$…` or
    /// `$itask$…` segment anywhere in its path)? (`struct_arm_context`, `struct_arm.rs`.)
    pub(crate) fn cur_under_func_or_itask(&self) -> bool {
        self.cur_prefix
            .split('.')
            .any(|s| s.starts_with("$func$") || s.starts_with("$itask$"))
    }

    /// Is the active prefix a block-local `$blk$<lo>` scope? That is exactly the shape
    /// `flush_block_local_inits` claims, so it is also the test for "this scope's t0 writes
    /// are replayed by that flush, not by the enclosing scope's".
    pub(crate) fn in_block_local_scope(&self) -> bool {
        self.cur_prefix
            .rsplit('.')
            .next()
            .is_some_and(|seg| seg.starts_with("$blk$"))
    }

    /// Is the routine whose frame encloses the current scope (the trailing `$func$<name>` /
    /// `$itask$<name>` segment of its path) one of the call targets `fids` names?
    /// (`emit_dyn_formal_markers_nested`'s recursion refusal, `frames_call/emit.rs`.)
    pub(crate) fn cur_frame_routine_is_any(&self, fids: &[(u32, String)]) -> bool {
        let enclosing = self.cur_prefix.rsplit('.').next().and_then(|s| {
            s.strip_prefix("$func$")
                .or_else(|| s.strip_prefix("$itask$"))
        });
        if let Some(encl) = enclosing {
            if fids.iter().any(|(_, n)| n == encl) {
                return true;
            }
        }
        false
    }

    /// Does the hierarchical path `segs` name something in the CURRENT scope (a self-path
    /// like `t.o` / `t.blk.o`), rather than reaching into a child instance?
    ///
    /// Only a self-path can alias a bare block-local: v1 flattens block-locals to module
    /// nets by bare name, so `t.o` and `o` are one net, while `sub.o` is a different module's
    /// net and cannot be. (`hoist/special.rs` read_roots, `hoist/general.rs` order_walk.)
    pub(crate) fn hier_path_is_self(&self, segs: &[hdl_ast::Ident]) -> bool {
        let Some(head) = segs.first() else {
            return false;
        };
        self.cur_prefix
            .split('.')
            .map(|c| c.split('[').next().unwrap_or(c))
            .any(|c| c == head.name)
    }

    /// A generate scope opens: the current scope, the source range `text` of the construct
    /// that opened it, and the genvar key a generate-for iteration binds.
    pub(crate) fn gen_text_push(&mut self, text: hdl_ast::Span, gv_key: Option<NewKey>) {
        self.gen_text.push((self.cur.clone(), text, gv_key));
    }

    /// The innermost open generate scope closes.
    pub(crate) fn gen_text_pop(&mut self) {
        self.gen_text.pop();
    }

    /// §11.5.1 zero-width claim: does the binding `key` (the innermost binding of `name`)
    /// lie where the source position `at` does — the genvar of an open generate-for whose
    /// construct holds `at`, the module instance's own scope, or an open generate scope
    /// whose construct holds `at`?
    pub(crate) fn gen_binding_encloses(
        &self,
        key: &DeclKey,
        name: &str,
        at: hdl_ast::Span,
    ) -> bool {
        let key = found_text(key);
        let scopes = &self.gen_text;
        if let Some((_, text, _)) = scopes
            .iter()
            .rev()
            .find(|s| s.2.as_ref().map(key_text) == Some(key))
        {
            return span_holds(*text, at);
        }
        let scope = key
            .strip_suffix(name)
            .map(|s| s.strip_suffix('.').unwrap_or(s))
            .unwrap_or_default();
        if scope == self.mark_text(Mark::Inst) {
            return true;
        }
        scopes
            .iter()
            .rev()
            .find(|s| self.names[s.0 .0 as usize] == scope)
            .is_some_and(|(_, text, _)| span_holds(*text, at))
    }

    /// The id of `text`, interned on first sight with `node` and the producer's record `seg` (ids are
    /// never freed ; an existing id keeps the node of its first producer). EA1: a later producer whose
    /// record disagrees with the stored one (its segment's kind, what a record answer reads of the
    /// scope's kind, the parent, or a generate index) marks it ambiguous ; a
    /// `NoRec` on either side marks nothing (the first producer wins).
    fn intern(&mut self, text: &str, mut node: Node, seg: SegIn<'_>) -> ScopeId {
        let hier = node.kind.is_hier_level();
        let id = match self.ids.get(text) {
            Some(id) => {
                let id = id.clone();
                self.hier_level[id.0 as usize] |= hier;
                // What a record answer reads of a scope's kind: whether the record's step passes
                // it, whether it is a singleton generate block, whether it is a frame routine (a
                // Definition and the RootInstance of one module share a text and agree here).
                let kind_read = |k: ScopeKind| {
                    (
                        k.walk_continues(),
                        matches!(k, ScopeKind::GenSingleton),
                        matches!(k, ScopeKind::FrameRoutine),
                    )
                };
                if let Some(stored) = self.nodes.get_mut(id.0 as usize) {
                    let kind = seg.kind();
                    if stored.seg.kind != SegKind::NoRec && kind != SegKind::NoRec {
                        let idx_differs = match &seg {
                            SegIn::GenIdx(_, i) => stored.seg.idx != *i,
                            _ => false,
                        };
                        if stored.seg.kind != kind
                            || kind_read(stored.kind) != kind_read(node.kind)
                            || stored.parent != node.parent
                            || idx_differs
                        {
                            stored.seg.ambiguous = true;
                            self.ambig_marks += 1;
                        }
                    }
                }
                id
            }
            None => {
                let id = ScopeId(self.names.len() as u32);
                self.names.push(text.to_string());
                self.ids.insert(text.to_string(), id.clone());
                node.seg = SegRec::of_in(&seg);
                self.nodes.push(node);
                self.hier_level.push(hier);
                id
            }
        };
        debug_assert_eq!(self.names.len(), self.ids.len(), "C-INTERN: map and vector");
        debug_assert_eq!(
            self.names.len(),
            self.nodes.len(),
            "C-INTERN: one node per id"
        );
        debug_assert_eq!(self.names[id.0 as usize], text, "C-INTERN: text of the id");
        id
    }

    /// Is `text` the path of an instance or of a generate block opened so far ?
    fn is_hier_level(&self, text: &str) -> bool {
        self.ids
            .get(text)
            .is_some_and(|id| self.hier_level[id.0 as usize])
    }

    /// The record's step after `n` (§5.2 Q-SCOPEBIND B3k): the scope its producer entered it
    /// from, or `None` where the record says the search stops: `n`'s kind stops it (IEEE 23.9)
    /// or its own segment spells a `.` the text walk did not pass. The outward walk does not read
    /// it (it takes the text step, owner R7-5 2026-12-11): the dual `WalkStep`
    /// ([`Self::rec_walk_continues`]) and the unit tests do.
    fn walk_next(&self, n: &ScopeId) -> Option<ScopeId> {
        let node = &self.nodes[n.0 as usize];
        (node.kind.walk_continues() && !node.dot_blocks).then(|| node.parent.clone())
    }

    /// A segment that holds `.` (an escaped name) and some `.`-piece of which is not a
    /// generate (`[`), `$itask$`, `$func$` or `$blk$` piece: the text walk stopped inside
    /// such a segment, so the record's step stops at its scope (NP-K2: PRE's answer kept).
    fn dot_blocks(seg: &str) -> bool {
        seg.contains('.')
            && seg.split('.').any(|p| {
                !(crate::Elaborator::is_gen_scope_segment(p)
                    || p.starts_with("$itask$")
                    || p.starts_with("$func$")
                    || p.starts_with("$blk$"))
            })
    }

    /// C-PATH: the current id's text is the current text.
    fn c_path(&self) {
        debug_assert_eq!(
            self.names[self.cur.0 as usize], self.cur_prefix,
            "C-PATH: the current id and the current text"
        );
    }
}

/// §5.2 Q-ESCATOM EA1: the scope nodes and routine entries whose record a record answer USED (read
/// while not ambiguous), deduplicated ; the dual (`crate::escatom`) merges every answer's set into one,
/// so a member marked ambiguous AFTER it was used is seen at the drain (TW-LATE). A routine entry
/// is a member by its birth serial (round c, review N1: the tables are per instance window, so the
/// drain cannot look an entry up by its key's text).
#[derive(Default)]
pub(crate) struct ReadSet {
    nodes: std::collections::BTreeSet<u32>,
    rtns: std::collections::BTreeSet<u32>,
}

impl ReadSet {
    /// Node `n`'s record was used.
    fn read_node(&mut self, n: &ScopeId) {
        self.nodes.insert(n.0);
    }

    /// The record of the routine entry born with serial `id` was used.
    fn read_rtn(&mut self, id: u32) {
        self.rtns.insert(id);
    }

    /// `other`'s members join this set.
    pub(crate) fn merge(&mut self, other: ReadSet) {
        self.nodes.extend(other.nodes);
        self.rtns.extend(other.rtns);
    }
}

/// EA1: a routine key a record answer composed (compared, never shown).
#[derive(PartialEq)]
struct KeyAns(String);

/// EA1: the package a routine key belongs to, as an answer (compared, never shown).
#[derive(PartialEq)]
pub(crate) struct PkgAns(Option<Atom>);

/// EA1: a routine's bare declared name, as an answer (compared, never shown).
#[derive(PartialEq)]
pub(crate) struct NameAns(Atom);

/// EA1: PRE's package text as a [`PkgAns`] (`rtn_key_pkg`'s value, read by the dual only).
pub(crate) fn pkg_ans(pkg: Option<&str>) -> PkgAns {
    PkgAns(pkg.map(|p| Atom(p.to_string())))
}

/// EA1: PRE's bare-name cut as a [`NameAns`] (read by the dual only).
pub(crate) fn name_ans(bare: &str) -> NameAns {
    NameAns(Atom(bare.to_string()))
}

impl KeyAns {
    /// PRE's routine key as an answer.
    fn of_key(k: Option<&RtnKey>) -> Option<KeyAns> {
        k.map(|k| KeyAns(k.0.clone()))
    }
}

impl Scopes {
    /// Whether node `n`'s record is present (a producer's) and not ambiguous.
    fn rec_ok(&self, n: &ScopeId) -> bool {
        self.nodes
            .get(n.0 as usize)
            .is_some_and(|d| d.seg.kind != SegKind::NoRec && !d.seg.ambiguous)
    }

    /// Q-A1's record answer: does the record's step continue past node `n` ([`Self::walk_next`]:
    /// its kind and its own segment ; `None`: no record, or ambiguous). The dual compares it with
    /// the text step the walk takes (owner R7-5, 2026-12-11).
    fn rec_walk_continues(&self, n: &ScopeId, reads: &mut ReadSet) -> Option<bool> {
        self.nodes
            .get(n.0 as usize)
            .filter(|_| self.rec_ok(n))
            .map(|_| {
                reads.read_node(n);
                self.walk_next(n).is_some()
            })
    }

    /// Q-A2's PRE side: the node of the text the cut walk passes to (`None`: no node).
    fn pre_node_of(&self, text: &str) -> Option<ScopeId> {
        self.ids.get(text).cloned()
    }

    /// Q-A2's record answer: the parent link of the node of `text` (`None`: no node, no record,
    /// or ambiguous).
    fn rec_parent_of_text(&self, text: &str, reads: &mut ReadSet) -> Option<Option<ScopeId>> {
        self.ids.get(text).and_then(|n| {
            self.nodes
                .get(n.0 as usize)
                .filter(|_| self.rec_ok(n))
                .map(|d| {
                    reads.read_node(n);
                    Some(d.parent.clone())
                })
        })
    }

    /// Q-C's record answer: the routine key the generate records on the chain from `from` up to
    /// (not past) the instance mark compose for `bare` (`Some(None)`: no generate record on it ;
    /// `None`: a node without a record or ambiguous, or the chain never meets the mark).
    fn rec_gen_key(
        &self,
        from: &ScopeId,
        bare: &str,
        reads: &mut ReadSet,
    ) -> Option<Option<KeyAns>> {
        let mut parts: Vec<String> = Vec::new();
        let mut n = from.clone();
        let mut ok = false;
        loop {
            if n == self.mark_tf_decl.0 {
                ok = true;
                break;
            }
            let Some(d) = self.nodes.get(n.0 as usize) else {
                break;
            };
            if d.seg.kind == SegKind::NoRec || d.seg.ambiguous || n == ScopeId(0) {
                break;
            }
            reads.read_node(&n);
            if d.seg.kind == SegKind::GenIdx {
                parts.push(format!("{}[{}]", d.seg.atom.0, d.seg.idx));
            }
            n = d.parent.clone();
        }
        ok.then(|| {
            (!parts.is_empty()).then(|| {
                parts.reverse();
                KeyAns(format!("{}${bare}", parts.join("$")))
            })
        })
    }

    /// Q-C2's record answer: the walk over the same chain outward, innermost first, the first
    /// composed key `hit` accepts.
    fn rec_gen_walk(
        &self,
        bare: &str,
        hit: &impl Fn(&RtnKey) -> bool,
        reads: &mut ReadSet,
    ) -> Option<Option<KeyAns>> {
        let mut n = self.cur.clone();
        let mut found: Option<Option<KeyAns>> = Some(None);
        while n != self.mark_tf_decl.0 {
            match self.rec_gen_key(&n, bare, reads) {
                None => {
                    found = None;
                    break;
                }
                Some(Some(k)) if hit(&RtnKey(k.0.clone())) => {
                    found = Some(Some(k));
                    break;
                }
                Some(_) => {}
            }
            match self.nodes.get(n.0 as usize) {
                Some(d) if n != ScopeId(0) => n = d.parent.clone(),
                _ => {
                    found = None;
                    break;
                }
            }
        }
        found
    }

    /// Q-G's record step: the node a found key `key` sits under — the longest interned scope text
    /// that `key` continues with `.` and a last segment without `.` (no cut of the key). `None` when
    /// a node on that scope's chain has an escaped segment (its record's atom starts with `\`): an
    /// escaped identifier may spell `.` and `[` (IEEE 1800-2017 5.6.1), so the key may as well be
    /// one escaped name declared at an outer level (`\a[0].x` beside a block `\a`), and the scope
    /// records cannot tell which (round c, agy F2-3 (a) (b)). Every node on that chain is an input of the
    /// answer (its atom is read), so each is read into `reads`, and a node without a record or
    /// ambiguous ends it: `None` (round d, agy gem_diff2 F1-2: an ambiguous ancestor was traversed).
    /// COST (premise9 N9-5): a linear scan of every interned scope text, O(nodes x key length) per
    /// call ; it is reached only from a dual `rec` closure (IndexedSingleton, FuncSegment), which a
    /// release build never evaluates, so the price is a debug run's (tests), not a release run's.
    fn rec_key_scope(&self, key: &str, reads: &mut ReadSet) -> Option<ScopeId> {
        let mut best: Option<(usize, ScopeId)> = None;
        for (i, t) in self.names.iter().enumerate() {
            let fits = !t.is_empty()
                && key.len() > t.len() + 1
                && key.starts_with(t.as_str())
                && key.as_bytes().get(t.len()) == Some(&b'.')
                && key
                    .get(t.len() + 1..)
                    .is_some_and(|leaf| !leaf.contains('.'));
            if fits && best.as_ref().is_none_or(|(l, _)| t.len() > *l) {
                best = Some((t.len(), ScopeId(i as u32)));
            }
        }
        best.and_then(|(_, at)| {
            let mut n = at.clone();
            let mut escaped = Some(false);
            while n != ScopeId(0) {
                match self.nodes.get(n.0 as usize).filter(|_| self.rec_ok(&n)) {
                    Some(d) => {
                        reads.read_node(&n);
                        escaped = escaped.map(|e| e || d.seg.atom.0.starts_with('\\'));
                        n = d.parent.clone();
                    }
                    None => {
                        escaped = None;
                        break;
                    }
                }
            }
            escaped.and_then(|e| (!e).then_some(at))
        })
    }

    /// G1's record answer: does one of the `user_segs - 1` scope levels the source wrote above
    /// `key`'s leaf name a singleton generate block by its storage index (`None`: no node, no
    /// record, or ambiguous on those levels).
    fn rec_indexed_singleton(
        &self,
        key: &str,
        user_segs: usize,
        reads: &mut ReadSet,
    ) -> Option<bool> {
        self.rec_key_scope(key, reads).and_then(|mut n| {
            let mut any = Some(false);
            for _ in 1..user_segs {
                match self.nodes.get(n.0 as usize) {
                    Some(d) if self.rec_ok(&n) => {
                        reads.read_node(&n);
                        if matches!(d.kind, ScopeKind::GenSingleton)
                            && d.seg.kind == SegKind::GenIdx
                            && d.seg.idx == 0
                        {
                            any = any.map(|_| true);
                        }
                        n = d.parent.clone();
                    }
                    _ => {
                        any = None;
                        break;
                    }
                }
            }
            any
        })
    }

    /// G2's record answer: is a frame routine's node on the scope chain `key` sits under (`None`:
    /// no node, or a node without a record or ambiguous on the chain).
    fn rec_has_func_segment(&self, key: &str, reads: &mut ReadSet) -> Option<bool> {
        self.rec_key_scope(key, reads).and_then(|mut n| {
            let mut any = Some(false);
            while n != ScopeId(0) {
                match self.nodes.get(n.0 as usize) {
                    Some(d) if self.rec_ok(&n) => {
                        reads.read_node(&n);
                        if matches!(d.kind, ScopeKind::FrameRoutine) {
                            any = any.map(|_| true);
                        }
                        n = d.parent.clone();
                    }
                    _ => {
                        any = None;
                        break;
                    }
                }
            }
            any
        })
    }

    /// TW-LATE: how many routine entries of `r` (by birth serial) the birth door has marked.
    fn reads_rtns_marked(&self, r: &ReadSet) -> usize {
        r.rtns.intersection(&self.rtn_marked).count()
    }

    /// TW-LATE: how many nodes of `r` are now ambiguous.
    fn reads_nodes_ambiguous(&self, r: &ReadSet) -> usize {
        r.nodes
            .iter()
            .filter(|n| {
                self.nodes
                    .get(**n as usize)
                    .is_some_and(|d| d.seg.ambiguous)
            })
            .count()
    }
}

impl<V> ScopeKeyed<V> {
    /// The empty store.
    pub(crate) fn new() -> ScopeKeyed<V> {
        ScopeKeyed(BTreeMap::new())
    }

    /// The value stored at the carried scope `at`, taken out.
    pub(crate) fn take_at(&mut self, s: &Scopes, at: &ScopeRef) -> Option<V> {
        self.0.remove(&s.names[at.0 .0 as usize])
    }

    /// `v` is stored at the carried scope `at`.
    pub(crate) fn put_at(&mut self, s: &Scopes, at: &ScopeRef, v: V) {
        self.0.insert(s.names[at.0 .0 as usize].clone(), v);
    }

    /// The slot of the instance `name` declared in the current scope, made empty on first
    /// use. The key is `<cur>.<name>` UNCONDITIONALLY (not `scope_child`'s text, which differs
    /// when the current scope is empty): a defparam's target, printed as it was keyed when
    /// it matches no instance.
    pub(crate) fn entry_under_cur(&mut self, s: &Scopes, name: &str) -> &mut V
    where
        V: Default,
    {
        self.0
            .entry(format!("{}.{}", s.cur_prefix, name))
            .or_default()
    }

    /// Every scope still holding a value, in text order, as display text ; the store is
    /// left empty.
    pub(crate) fn drain_keys_shown(&mut self) -> Vec<Shown> {
        let keys = self.0.keys().cloned().map(Shown).collect();
        self.0.clear();
        keys
    }
}

impl<T> ScopeKeyed<Vec<T>> {
    /// `item` joins the list stored at the current scope (made empty on first use).
    pub(crate) fn push_here(&mut self, s: &Scopes, item: T) {
        self.0.entry(s.cur_prefix.clone()).or_default().push(item);
    }
}

mod rtn;
pub(crate) use rtn::{
    is_gen_scoped, is_pkg_scoped, rtn_bare_name, rtn_key_bound, rtn_key_scoped, rtn_key_unwalked,
    rtn_key_unwalked_owned, rtn_obs_name, rtn_scoped_pkg, rtn_show, rtn_spelled_in, rtn_spells,
    taskarg_net_name, BirthMode, BodyFormals, FormalVar, Reach, RtnEntry, RtnHome, RtnKey,
    RtnOrigin, RtnSpelledMap,
};
zn!(RtnKey: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>, core::borrow::Borrow<str>,
    core::borrow::Borrow<String>, AsRef<str>, From<String>, Into<String>, PartialEq<str>, PartialEq<String>,
    From<&'static str>, PartialEq<&'static str>, AsRef<String>, core::str::FromStr);
zn!(RtnHome: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>, core::hash::Hash,
    AsRef<str>, Into<String>, From<String>, From<RtnKey>, serde::Serialize);
zn!(RtnOrigin: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>, AsRef<str>,
    Into<String>, From<String>, serde::Serialize, PartialOrd, Ord, core::hash::Hash);
zn!(BirthMode: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>, AsRef<str>,
    Into<String>, From<String>, serde::Serialize);
zn!(RtnEntry<u8>: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>,
    core::ops::Deref<Target = u8>, AsRef<str>, Into<String>, From<String>, serde::Serialize, PartialEq);
zn!(SegRec: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>, AsRef<str>,
    Into<String>, From<String>, serde::Serialize);
zn!(Atom: Copy, Default, core::fmt::Display, core::fmt::Debug, core::ops::Deref<Target = str>, AsRef<str>,
    Into<String>, From<String>, serde::Serialize);
