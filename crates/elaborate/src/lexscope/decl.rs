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
    /// A source-visible name no declaration declares (8.11 `this`): its own identity, never a minting
    /// site's (NB-S3-1: `this` and an add_net mint shared `Mint(1)`).
    Text,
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
            DeclId::Decl(_)
                | DeclId::Implicit(_)
                | DeclId::Construct(_)
                | DeclId::Mint(_)
                | DeclId::Text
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
    /// A source-visible name no declaration declares (8.11 `this`): `DeclId::Text`, neither a declarator nor a
    /// name vita made, so a use that finds it is not read as a frame miss.
    Text,
    /// A declaration that joins a key already minted in its scope (no mint of its own).
    Coalesce,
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
            id: DeclId::Text,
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

/// The frame a mint is recorded in (opaque: compared by the record, its text only through
/// [`super::scope_out`]): the current scope's object, or (no object: a block-local initializer's
/// re-entry, `scope_reenter_init`) the current scope's interned text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(dead_code)] // read by the debug record only (frame_dual.rs)
pub(crate) struct FrameKey(FrameAt);

/// [`FrameKey`]'s two kinds (lexscope's own).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FrameAt {
    Obj(u32),
    Text(u32),
}

/// The frame record's handle of a declaration's [`DeclId`] (opaque: compared by the record, its
/// text only through [`super::scope_out`] ; the DeclId stays lexscope's own).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[allow(dead_code)] // read by the debug record only (frame_dual.rs)
pub(crate) struct DeclTag(DeclId);

// release-dead outside the debug record: named in conf/r8_expected.tsv (R8), no allow (b10-s4-plan5)
impl FrameKey {
    /// No object: a mint under `scope_reenter_init` (the frame is the scope's text).
    pub(crate) fn no_object(self) -> bool {
        matches!(self.0, FrameAt::Text(_))
    }
}

// release-dead outside the debug record: named in conf/r8_expected.tsv (R8), no allow (b10-s4-plan5)
impl DeclTag {
    /// The kinds the frame record keeps ([`DeclId::recorded`]).
    pub(crate) fn recorded(self) -> bool {
        self.0.recorded()
    }
    /// A Mint id: a minting site, not one declaration (FRAME-SPLIT does not count its pair).
    pub(crate) fn is_mint(self) -> bool {
        matches!(self.0, DeclId::Mint(_))
    }
    /// A Text id (8.11 `this`): recorded, counted apart from the minted pairs.
    pub(crate) fn is_text(self) -> bool {
        matches!(self.0, DeclId::Text)
    }
    /// The declaration of declarator `u` ; `implied`: the one with no declarator that occurrence `u` implies.
    pub(super) fn of_use(u: UseId, implied: bool) -> DeclTag {
        DeclTag(if implied {
            DeclId::Implicit(u)
        } else {
            DeclId::Decl(u)
        })
    }
    /// The occurrence it is known by, and whether that one implies it (`None`: no occurrence of the source does).
    pub(super) fn tag_source(self) -> Option<(UseId, bool)> {
        match self.0 {
            DeclId::Decl(u) => Some((u, false)),
            DeclId::Implicit(u) => Some((u, true)),
            DeclId::Construct(_)
            | DeclId::Mint(_)
            | DeclId::Text
            | DeclId::Probe
            | DeclId::Import
            | DeclId::Alias => None,
        }
    }
}

// release-dead outside the debug record: named in conf/r8_expected.tsv (R8), no allow (b10-s4-plan5)
impl Decl<'_> {
    /// The identity the frame record keys this declaration by.
    pub(crate) fn tag(&self) -> DeclTag {
        DeclTag(self.id)
    }
    /// The site class the record counts.
    pub(crate) fn class(&self) -> MintClass {
        self.class
    }
}

/// The frame's text in the record's report (the text a derived `Debug` gave).
impl super::Outgoing for FrameKey {
    type Plain = String;
    fn plain(self) -> String {
        match self.0 {
            FrameAt::Obj(n) => format!("Obj({n})"),
            FrameAt::Text(n) => format!("Text({n})"),
        }
    }
}

/// The id's text in the record's report (the text a derived `Debug` gave).
impl super::Outgoing for DeclTag {
    type Plain = String;
    fn plain(self) -> String {
        match self.0 {
            DeclId::Decl(u) => format!("Decl({u:?})"),
            DeclId::Implicit(u) => format!("Implicit({u:?})"),
            DeclId::Construct(lo) => format!("Construct({lo})"),
            DeclId::Mint(m) => format!("Mint({m})"),
            DeclId::Text => "Text".to_string(),
            DeclId::Probe => "Probe".to_string(),
            DeclId::Import => "Import".to_string(),
            DeclId::Alias => "Alias".to_string(),
        }
    }
}

#[allow(dead_code)] // read by the debug record only (frame_dual.rs)
impl super::Scopes {
    /// The frame the current scope records its mints in.
    pub(crate) fn frame_key(&self) -> FrameKey {
        FrameKey(match self.cur_obj {
            Some(o) => FrameAt::Obj(o.raw()),
            None => FrameAt::Text(self.cur.0),
        })
    }

    /// The active frame chain, the innermost first: the current object and its parents (when the scope has one), then the
    /// current scope text and the texts around it. The cursor names each by an id: no key or scope text is read.
    pub(crate) fn frame_chain(&self) -> Vec<FrameKey> {
        let mut out = Vec::new();
        let mut o = self.cur_obj;
        while let Some(x) = o {
            out.push(FrameKey(FrameAt::Obj(x.raw())));
            o = self.objs.parent_of(x);
        }
        let mut t = self.cur.0;
        while let Some(d) = self.nodes.get(t as usize) {
            out.push(FrameKey(FrameAt::Text(t)));
            if d.parent.0 == t {
                break;
            }
            t = d.parent.0;
        }
        out
    }

    /// The kind of a recorded frame's scope.
    pub(crate) fn frame_kind(&self, f: &FrameKey) -> super::ScopeKind {
        let t = match f.0 {
            FrameAt::Obj(o) => self.objs.text_of(o),
            FrameAt::Text(t) => t,
        };
        self.nodes[t as usize].kind
    }
}
