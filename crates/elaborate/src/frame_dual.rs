//! Q-NAMERES S4.4b: the frame record's home, beside the escatom dual (outside lexscope: HDBG).
//! Every key mint goes through [`Elaborator::mint_key`] ; a declaration that joins a key already
//! minted (the three coalesce sites) is shown through [`Elaborator::frame_coalesce`]. In a debug
//! build the hook records, per frame (`Scopes::frame_key`: the current scope's object, or its text
//! under no object), DeclId (as `Decl::tag`) -> key text, and the drain counts PROJECTION-COLLIDE (a key text held
//! by two or more distinct (frame, DeclId) pairs) and FRAME-SPLIT (one pair under two texts ; a Mint pair is a site and
//! a Text pair no declaration, so neither is one). Release: the hooks are no-ops and the drain returns an empty record.
//! Read by `crates/cli/tests/frame_dual.rs` and by the name dual (name_dual.rs, debug).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::lexscope::{Decl, DeclTag, FrameKey, MintClass, NewKey, RtnKey};
use crate::Elaborator;

/// One recorded pair's texts, class and first minting site.
#[allow(dead_code)] // read by the debug record only
struct PairRec {
    texts: BTreeSet<String>,
    class: MintClass,
    site: (&'static str, u32),
}

#[derive(Default)]
#[allow(dead_code)] // read by the debug record only
struct Inner {
    by_class: BTreeMap<MintClass, u64>,
    pairs: BTreeMap<(FrameKey, DeclTag), PairRec>,
    /// Each key text and the pairs holding it (PROJECTION-COLLIDE = a text held by two or more).
    holders: BTreeMap<String, BTreeSet<(FrameKey, DeclTag)>>,
    /// Each declaration and the frame that first minted it (the name dual's lookup).
    #[cfg(debug_assertions)]
    first: BTreeMap<DeclTag, FrameKey>,
    none_mints: BTreeMap<(&'static str, u32), u64>,
}

/// The record an elaboration keeps (filled in a debug build only).
#[derive(Default)]
pub(crate) struct FrameLog {
    #[allow(dead_code)] // read by the debug record only
    inner: RefCell<Inner>,
}

/// One PROJECTION-COLLIDE row: the key text and each pair holding it
/// (`frame|declid|class|file:line`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameCollide {
    pub text: String,
    pub pairs: Vec<String>,
}

/// One FRAME-SPLIT row: the pair and its texts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameSplit {
    pub pair: String,
    pub texts: Vec<String>,
}

/// The drained record (empty in a release build). Read by tests only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameOut {
    pub mints: Vec<(String, u64)>,
    pub pairs: u64,
    pub collide: Vec<FrameCollide>,
    pub split: Vec<FrameSplit>,
    pub none_mints: u64,
    pub none_frames: u64,
    pub none_sites: Vec<(String, u64)>,
    /// Pairs of a Text id (8.11 `this`), counted apart (PLAN-s4 0.3 TEXT).
    pub text_pairs: u64,
}

/// Note `text` under the pair (`fk`, `d.tag()`) and the pair under `text`.
#[cfg(debug_assertions)]
fn note(g: &mut Inner, fk: FrameKey, d: &Decl<'_>, site: (&'static str, u32), text: String) {
    g.holders
        .entry(text.clone())
        .or_default()
        .insert((fk, d.tag()));
    g.first.entry(d.tag()).or_insert(fk);
    g.pairs
        .entry((fk, d.tag()))
        .or_insert_with(|| PairRec {
            texts: BTreeSet::new(),
            class: d.class(),
            site,
        })
        .texts
        .insert(text);
}

#[allow(dead_code)] // read by the debug record only
fn pair_show(f: &FrameKey, d: &DeclTag, r: &PairRec) -> String {
    format!(
        "{}|{}|{}|{}:{}",
        crate::lexscope::scope_out(*f),
        crate::lexscope::scope_out(*d),
        class_name(r.class),
        r.site.0,
        r.site.1
    )
}

/// A site class's name in the record's report (MintClass is payload-free: every variant here).
fn class_name(c: MintClass) -> &'static str {
    match c {
        MintClass::Decl => "Decl",
        MintClass::Label => "Label",
        MintClass::ForInit => "ForInit",
        MintClass::Clocking => "Clocking",
        MintClass::Implicit => "Implicit",
        MintClass::Mint => "Mint",
        MintClass::Text => "Text",
        MintClass::Coalesce => "Coalesce",
        MintClass::Probe => "Probe",
        MintClass::Import => "Import",
        MintClass::Alias => "Alias",
    }
}

impl Elaborator<'_> {
    /// Mint the key `d` declares in the current scope (the same text `Scopes::new_key` gives) and
    /// show it to the frame record.
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn mint_key(&self, d: &Decl<'_>) -> NewKey {
        let k = self.lex.new_key(d);
        self.frame_seen(d, &k);
        k
    }

    /// [`Self::mint_key`] for a routine's declared name (`new_key_of_rtn`).
    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn mint_key_of_rtn(&self, r: &RtnKey, d: &Decl<'_>) -> NewKey {
        let k = self.lex.new_key_of_rtn(r, d);
        self.frame_seen(d, &k);
        k
    }

    /// The hook: record `d`'s key `k` in the current frame.
    #[cfg(debug_assertions)]
    #[track_caller]
    pub(crate) fn frame_seen(&self, d: &Decl<'_>, k: &NewKey) {
        let loc = std::panic::Location::caller();
        let site = (loc.file(), loc.line());
        let fk = self.lex.frame_key();
        let mut g = self.frames.inner.borrow_mut();
        *g.by_class.entry(d.class()).or_default() += 1;
        if fk.no_object() {
            *g.none_mints.entry(site).or_default() += 1;
        }
        if !d.tag().recorded() {
            return;
        }
        note(
            &mut g,
            fk,
            d,
            site,
            crate::lexscope::scope_out(crate::lexscope::key_show(k)),
        );
    }

    /// Release: nothing is recorded.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn frame_seen(&self, _d: &Decl<'_>, _k: &NewKey) {}

    /// A declaration that joins a key already minted in this scope (a coalesce: no mint), shown
    /// to the record under the key text it would mint (class Coalesce).
    #[cfg(debug_assertions)]
    #[track_caller]
    pub(crate) fn frame_coalesce(&self, d: &Decl<'_>) {
        let k = self.lex.new_key(d);
        self.frame_seen(&d.classed(MintClass::Coalesce), &k);
    }

    /// Release: nothing.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn frame_coalesce(&self, _d: &Decl<'_>) {}

    /// Q-NAMERES S5.5: the texts frame `f` holds declaration `tag` under (`None`: it minted none).
    #[cfg(debug_assertions)]
    pub(crate) fn frame_texts(&self, f: FrameKey, tag: DeclTag) -> Option<Vec<String>> {
        let g = self.frames.inner.borrow();
        let r = g.pairs.get(&(f, tag))?;
        Some(r.texts.iter().cloned().collect())
    }

    /// Q-NAMERES S5.5: the frame that first minted declaration `tag` (`None`: none did).
    #[cfg(debug_assertions)]
    pub(crate) fn frame_first(&self, tag: DeclTag) -> Option<FrameKey> {
        self.frames.inner.borrow().first.get(&tag).copied()
    }

    /// Q-NAMERES S5.5: the pairs holding key text `text`.
    #[cfg(debug_assertions)]
    pub(crate) fn frame_holders(&self, text: &str) -> Vec<(FrameKey, DeclTag)> {
        let g = self.frames.inner.borrow();
        g.holders.get(text).into_iter().flatten().copied().collect()
    }

    /// Q-NAMERES S5.5: each recorded pair's declaration, its class name and first minting site.
    #[cfg(debug_assertions)]
    pub(crate) fn frame_tags(&self) -> Vec<(DeclTag, &'static str, String)> {
        let g = self.frames.inner.borrow();
        let site = |r: &PairRec| format!("{}:{}", r.site.0, r.site.1);
        g.pairs
            .iter()
            .map(|((_, d), r)| (*d, class_name(r.class), site(r)))
            .collect()
    }

    /// The record, read (a release build drains an empty one). It stays: `name_drain` asks it for its declarations.
    pub(crate) fn frame_drain(&self) -> FrameOut {
        #[cfg(debug_assertions)]
        {
            let g = self.frames.inner.borrow();
            let mut split = Vec::new();
            let mut none_frames = BTreeSet::new();
            let mut text_pairs = 0u64;
            for ((f, d), r) in &g.pairs {
                if d.is_text() {
                    text_pairs += 1;
                    continue;
                }
                if f.no_object() {
                    none_frames.insert(*f);
                }
                // A Mint id is a site, not an identity: its pair holds every temp the site mints.
                if r.texts.len() > 1 && !d.is_mint() {
                    split.push(FrameSplit {
                        pair: pair_show(f, d, r),
                        texts: r.texts.iter().cloned().collect(),
                    });
                }
            }
            let collide: Vec<FrameCollide> = g
                .holders
                .iter()
                .filter(|(_, p)| p.len() > 1)
                .map(|(t, p)| FrameCollide {
                    text: t.clone(),
                    pairs: p
                        .iter()
                        .map(|k| pair_show(&k.0, &k.1, &g.pairs[k]))
                        .collect(),
                })
                .collect();
            FrameOut {
                mints: g
                    .by_class
                    .iter()
                    .map(|(c, n)| (class_name(*c).to_string(), *n))
                    .collect(),
                pairs: g.pairs.len() as u64,
                collide,
                split,
                none_mints: g.none_mints.values().sum(),
                none_frames: none_frames.len() as u64,
                none_sites: g
                    .none_mints
                    .iter()
                    .map(|((f, l), n)| (format!("{f}:{l}"), *n))
                    .collect(),
                text_pairs,
            }
        }
        #[cfg(not(debug_assertions))]
        FrameOut::default()
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use diag::{LogEvent, LogSink};

    struct Quiet;
    impl LogSink for Quiet {
        fn emit(&self, _: LogEvent) {}
    }

    fn ident(name: &str, id: u32) -> hdl_ast::Ident {
        hdl_ast::Ident {
            id: hdl_ast::UseId(id),
            name: name.to_string(),
            span: hdl_ast::Span { lo: 0, hi: 1 },
        }
    }

    /// MF2's killer (P8's counted fallback): a mint after `scope_reenter_init` has no object
    /// (`FrameKey::no_object`) and is counted under None.
    #[test]
    fn a_mint_under_no_object_is_counted() {
        let sink = Quiet;
        let mut el = Elaborator::new(&sink);
        let saved = el.lex.scope_reenter_init("t.$blk$9".to_string());
        let a = ident("a", 3);
        let _ = el.mint_key(&Decl::of(&a));
        el.lex.scope_restore(saved);
        let o = el.frame_drain();
        assert_eq!((o.none_mints, o.none_frames), (1, 1), "{o:?}");
    }

    /// NB-S3-1 / MT1's killer: `this` (Decl::text) and an add_net mint (Decl::mint(1, ..)) in one frame are two
    /// pairs, one of class Text and one of class Mint (they shared `(frame, Mint(1))` before the fix).
    #[test]
    fn this_and_an_add_net_mint_are_two_pairs() {
        let sink = Quiet;
        let el = Elaborator::new(&sink);
        let _ = el.mint_key(&Decl::text("this"));
        let _ = el.mint_key(&Decl::mint(1, "$discard"));
        let o = el.frame_drain();
        assert_eq!((o.pairs, o.text_pairs), (2, 1), "{o:?}");
        assert!(o.split.is_empty(), "{o:?}");
    }

    /// Q-NAMERES S5.5: the drain leaves the record in place, so the name dual, drained after it (api.rs), still lists a
    /// declaration the binder does not know. A drain that took the record would empty that list in silence.
    #[test]
    fn a_declaration_without_a_binding_is_listed_after_the_drain() {
        let sink = Quiet;
        let el = Elaborator::new(&sink);
        let a = ident("a", 3);
        let _ = el.mint_key(&Decl::of(&a));
        assert_eq!(el.frame_drain().pairs, 1);
        let o = el.name_drain();
        assert_eq!(o.judged.frame_unknown.len(), 1, "{o:?}");
        assert_eq!(o.judged.frame_unknown[0].2, 1, "{o:?}");
    }

    /// MF4's killer: one declaration shown under two key texts in one frame is one FRAME-SPLIT.
    #[test]
    fn a_planted_split_is_counted() {
        let sink = Quiet;
        let el = Elaborator::new(&sink);
        let a = ident("a", 7);
        let b = ident("b", 8);
        let d = Decl::of(&a);
        let ka = el.lex.new_key(&d);
        let kb = el.lex.new_key(&Decl::of(&b));
        el.frame_seen(&d, &ka);
        el.frame_seen(&d, &kb);
        let o = el.frame_drain();
        assert_eq!(o.split.len(), 1, "{o:?}");
        assert_eq!(o.split[0].texts, vec!["a".to_string(), "b".to_string()]);
    }
}
