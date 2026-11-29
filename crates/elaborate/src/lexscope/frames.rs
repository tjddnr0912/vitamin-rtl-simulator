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
