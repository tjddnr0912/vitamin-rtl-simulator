#[derive(Clone, Ord)]
pub enum Want { Spelt, Numbered }
#[cfg(debug_assertions)]
fn dbg_only() { if cfg!(debug_assertions) {} }
fn outer() { fn inner() { inner_call(); } }
