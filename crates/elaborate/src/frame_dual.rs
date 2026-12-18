//! Q-NAMERES S4.4a: the frame record's home, beside the escatom dual (outside lexscope: HDBG).
//! Every key mint goes through [`Elaborator::mint_key`] ; the hook is a no-op until S4.4b.

use crate::lexscope::{Decl, NewKey, RtnKey};
use crate::Elaborator;

impl Elaborator<'_> {
    /// Mint the key `d` declares in the current scope (the same text `Scopes::new_key` gives) and
    /// show it to the frame record.
    #[inline]
    pub(crate) fn mint_key(&self, d: &Decl<'_>) -> NewKey {
        let k = self.lex.new_key(d);
        self.frame_seen(d, &k);
        k
    }

    /// [`Self::mint_key`] for a routine's declared name (`new_key_of_rtn`).
    #[inline]
    pub(crate) fn mint_key_of_rtn(&self, r: &RtnKey, d: &Decl<'_>) -> NewKey {
        let k = self.lex.new_key_of_rtn(r, d);
        self.frame_seen(d, &k);
        k
    }

    /// The hook (S4.4b fills it, in a debug build).
    #[inline(always)]
    pub(crate) fn frame_seen(&self, _d: &Decl<'_>, _k: &NewKey) {}
}
