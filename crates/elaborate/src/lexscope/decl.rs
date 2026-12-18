//! Q-NAMERES S4.4a: a declaration's identity at the point its key is minted. A [`Decl`] is the
//! handle [`super::Scopes::new_key`] takes: the identity ([`DeclId`]), the local text the key
//! spells (the same bytes as before: the key text is unchanged) and the site class. No profile
//! code here (HDBG): the record that reads it lives in `frame_dual.rs`.

use hdl_ast::{Ident, UseId};

/// The identity of the declaration a minted key stands for. Lexscope's own (inside the module: the
/// frame record outside reads it only through [`Decl`]).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum DeclId {
    /// The declarator's occurrence (a user declaration, a named label, a clocking item).
    Decl(UseId),
    /// A declaration with no declarator, by the occurrence that implies it: an implicit net
    /// (6.10: the identifier that implies it), a routine's return variable (13.4.1: the
    /// routine's name). UseIds only.
    Implicit(UseId),
    /// An unnamed generate construct's block (27.6 `genblk<n>`), by the lo of the construct's
    /// span: its own id space, never a UseId (a byte offset and an occurrence number can meet).
    Construct(u32),
    /// A name vita makes itself (no source declaration): the minting site's code.
    Mint(u16),
    /// Not recorded: a key minted to read or deduplicate (declares nothing).
    Probe,
    /// Not recorded: a 26.3 import's binding (S9's).
    Import,
    /// Not recorded: a second name for a declaration made elsewhere (vif member, package constant
    /// made live under a routine's prefix).
    Alias,
}

impl DeclId {
    /// The kinds the frame record keeps.
    pub(super) fn recorded(self) -> bool {
        matches!(
            self,
            DeclId::Decl(_) | DeclId::Implicit(_) | DeclId::Construct(_) | DeclId::Mint(_)
        )
    }
}

/// The site class of a mint (PLAN 1.2 / 3.2), counted by the record.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum MintClass {
    Decl,
    Label,
    ForInit,
    Clocking,
    Implicit,
    Mint,
    /// A source-visible name no declaration declares (8.11 `this`): minted as a Mint, classed apart
    /// so a use that finds it is not read as a frame miss.
    Text,
    Probe,
    Import,
    Alias,
}

/// A declaration handle: identity + the local text its key spells + the site class (each read inside
/// lexscope only: the text the key spells stays here, as a NewKey's does).
#[derive(Clone, Copy)]
pub(crate) struct Decl<'a> {
    pub(super) id: DeclId,
    pub(super) local: &'a str,
    pub(super) class: MintClass,
}

impl<'a> Decl<'a> {
    /// A user declaration: the declarator `i`.
    pub(crate) fn of(i: &'a Ident) -> Self {
        Decl {
            id: DeclId::Decl(i.id),
            local: &i.name,
            class: MintClass::Decl,
        }
    }
    /// A declaration whose declarator is `id`, spelled `local` (a flow that carries the text apart).
    pub(crate) fn with(id: UseId, local: &'a str, class: MintClass) -> Self {
        Decl {
            id: DeclId::Decl(id),
            local,
            class,
        }
    }
    /// A declaration with no declarator, implied by the occurrence `by` (6.10, 13.4.1).
    pub(crate) fn implicit(by: UseId, local: &'a str) -> Self {
        Decl {
            id: DeclId::Implicit(by),
            local,
            class: MintClass::Implicit,
        }
    }
    /// An unnamed generate construct's block (27.6), by the lo of the construct's span.
    pub(crate) fn construct(lo: u32, local: &'a str) -> Self {
        Decl {
            id: DeclId::Construct(lo),
            local,
            class: MintClass::Label,
        }
    }
    /// A source-visible name with no declaration (8.11 `this`).
    pub(crate) fn text(local: &'a str) -> Self {
        Decl {
            id: DeclId::Mint(1),
            local,
            class: MintClass::Text,
        }
    }
    /// A name vita makes, minted at site `site`.
    pub(crate) fn mint(site: u16, local: &'a str) -> Self {
        Decl {
            id: DeclId::Mint(site),
            local,
            class: MintClass::Mint,
        }
    }
    /// A read / dedup key (declares nothing).
    pub(crate) fn probe(local: &'a str) -> Self {
        Decl {
            id: DeclId::Probe,
            local,
            class: MintClass::Probe,
        }
    }
    /// An import's binding (S9's).
    pub(crate) fn import(local: &'a str) -> Self {
        Decl {
            id: DeclId::Import,
            local,
            class: MintClass::Import,
        }
    }
    /// A second name for a declaration made elsewhere.
    pub(crate) fn alias(local: &'a str) -> Self {
        Decl {
            id: DeclId::Alias,
            local,
            class: MintClass::Alias,
        }
    }
    /// The same identity, another class (a label, a for-init, a clocking item).
    pub(crate) fn classed(mut self, class: MintClass) -> Self {
        self.class = class;
        self
    }
}
