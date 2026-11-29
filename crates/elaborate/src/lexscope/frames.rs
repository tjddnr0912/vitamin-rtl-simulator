//! The frames: the name tables the Elaborator keeps per routine body, block and instance,
//! each an opaque carrier of the std collection it holds. Code outside this module asks a
//! frame a question by a named entry (`fr_*`) and never reads its contents: no entry returns
//! a name, a std collection of names or an iterator over them. A frame is saved and put back
//! by moving the carrier whole (`std::mem::replace` / `swap` / `=`), so a save is a value of
//! the carrier type and its restore is a plain assignment.
//!
//! - [`NameStack`]: an innermost-wins stack of (name, value) bindings — a routine's formals
//!   while its body is lowered. [`FrDepth`] is a depth taken before a region and given back at
//!   its end.
//! - [`NameSet`]: a set of names. [`FrEntered`] is what [`NameSet::fr_enter_block`] added,
//!   given back to [`NameSet::fr_leave_block`].
//! - [`NameMap`]: a map from a name to a value ; a hit is `Option<&V>`.
//! - [`BlockNames`]: per block (its span's low offset), the set of names the block declares.
//! - [`IterName`]: the iterator name of the array-method `with` clause being lowered, if any.

use std::collections::{BTreeMap, BTreeSet};

/// An innermost-wins stack of (name, value) bindings.
pub(crate) struct NameStack<V>(Vec<(String, V)>);

/// A depth of a [`NameStack`], taken by [`NameStack::fr_depth`] and given back to
/// [`NameStack::fr_unwind`].
#[must_use]
pub(crate) struct FrDepth(usize);

impl<V> NameStack<V> {
    /// The empty stack.
    pub(crate) fn fr_new() -> NameStack<V> {
        NameStack(Vec::new())
    }

    /// The current depth, to unwind to at the end of a region.
    pub(crate) fn fr_depth(&self) -> FrDepth {
        FrDepth(self.0.len())
    }

    /// Drops every binding made since `depth` was taken.
    pub(crate) fn fr_unwind(&mut self, depth: FrDepth) {
        self.0.truncate(depth.0);
    }

    /// Drops the `n` innermost bindings.
    pub(crate) fn fr_drop_last(&mut self, n: usize) {
        self.0.truncate(self.0.len() - n);
    }

    /// Binds `name` innermost.
    pub(crate) fn fr_bind(&mut self, name: String, v: V) {
        self.0.push((name, v));
    }

    /// Binds each of `binds` in order, the last innermost.
    pub(crate) fn fr_bind_all(&mut self, binds: Vec<(String, V)>) {
        self.0.extend(binds);
    }

    /// The value of the innermost binding of `name`.
    pub(crate) fn fr_innermost(&self, name: &str) -> Option<&V> {
        self.0.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    /// No binding at all.
    pub(crate) fn fr_is_idle(&self) -> bool {
        self.0.is_empty()
    }
}

/// A set of names.
pub(crate) struct NameSet(BTreeSet<String>);

/// The names [`NameSet::fr_enter_block`] added to a set, given back to
/// [`NameSet::fr_leave_block`].
#[must_use]
pub(crate) struct FrEntered(Vec<String>);

impl NameSet {
    /// The empty set.
    pub(crate) fn fr_new() -> NameSet {
        NameSet(BTreeSet::new())
    }

    /// The set of `names`.
    pub(crate) fn fr_of(names: BTreeSet<String>) -> NameSet {
        NameSet(names)
    }

    /// Is `name` in the set?
    pub(crate) fn fr_has(&self, name: &str) -> bool {
        self.0.contains(name)
    }

    /// Is the set empty?
    pub(crate) fn fr_is_idle(&self) -> bool {
        self.0.is_empty()
    }

    /// Adds the names `blocks` holds for block `lo` ; what was not in the set before comes
    /// back, in the block's order, for [`NameSet::fr_leave_block`].
    pub(crate) fn fr_enter_block(&mut self, blocks: &BlockNames, lo: u32) -> FrEntered {
        FrEntered(
            blocks
                .0
                .get(&lo)
                .map(|s| {
                    s.iter()
                        .filter(|n| self.0.insert((*n).clone()))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default(),
        )
    }

    /// Removes the names [`NameSet::fr_enter_block`] added.
    pub(crate) fn fr_leave_block(&mut self, entered: FrEntered) {
        for n in entered.0 {
            self.0.remove(&n);
        }
    }

    /// The set itself, for the lexscope entry that hands the current scope's declared names on.
    pub(super) fn fr_inner(&self) -> &BTreeSet<String> {
        &self.0
    }
}

/// A map from a name to a value.
pub(crate) struct NameMap<V>(BTreeMap<String, V>);

impl<V> NameMap<V> {
    /// The empty map.
    pub(crate) fn fr_new() -> NameMap<V> {
        NameMap(BTreeMap::new())
    }

    /// The map `m`.
    pub(crate) fn fr_of(m: BTreeMap<String, V>) -> NameMap<V> {
        NameMap(m)
    }

    /// The value filed under `name`.
    pub(crate) fn fr_get(&self, name: &str) -> Option<&V> {
        self.0.get(name)
    }

    /// Files `v` under `name`, replacing what was there.
    pub(crate) fn fr_file(&mut self, name: String, v: V) {
        self.0.insert(name, v);
    }
}

/// Per block (its span's low offset), the names the block declares.
pub(crate) struct BlockNames(BTreeMap<u32, BTreeSet<String>>);

impl BlockNames {
    /// No block.
    pub(crate) fn fr_new() -> BlockNames {
        BlockNames(BTreeMap::new())
    }

    /// The blocks of `m`.
    pub(crate) fn fr_of(m: BTreeMap<u32, BTreeSet<String>>) -> BlockNames {
        BlockNames(m)
    }

    /// Does block `lo` declare `name`?
    pub(crate) fn fr_block_has(&self, lo: u32, name: &str) -> bool {
        self.0.get(&lo).is_some_and(|s| s.contains(name))
    }

    /// Is block `lo` one of the blocks?
    pub(crate) fn fr_is_block(&self, lo: u32) -> bool {
        self.0.contains_key(&lo)
    }

    /// Adds `names` to block `lo`'s names (the block is added when it is not one yet).
    pub(crate) fn fr_feed(&mut self, lo: u32, names: BTreeSet<String>) {
        self.0.entry(lo).or_default().extend(names);
    }
}

/// The iterator name of the array-method `with` clause being lowered, if any.
pub(crate) struct IterName(Option<String>);

impl IterName {
    /// No `with` clause.
    pub(crate) fn fr_none() -> IterName {
        IterName(None)
    }

    /// Makes `name` the iterator name ; the one it replaces comes back, to put back after the
    /// clause.
    pub(crate) fn fr_swap_in(&mut self, name: String) -> IterName {
        IterName(self.0.replace(name))
    }

    /// Is `name` the iterator name?
    pub(crate) fn fr_is(&self, name: &str) -> bool {
        self.0.as_deref() == Some(name)
    }

    /// Is a `with` clause being lowered?
    pub(crate) fn fr_is_set(&self) -> bool {
        self.0.is_some()
    }
}
