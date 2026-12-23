//! Q-NAMERES S5: the funnel's debug dual, outside lexscope (HDBG) -- every simple-name door (the 23 named walk
//! entries, bare_ident_route, lookup_scoped, lookup_net_scoped) shows its use and its answer here. Two bodies, as
//! escatom.rs `dual_seen`: a debug build gives each call one verdict and drains the counts and rows into
//! `Sidecars::name_dual` ; release does nothing and drains an empty record. What the dual keeps besides the id-class
//! counts ([`NameDual`], [`NameDualOut`]) is no part of a release build's types, so no field behind the log or the record
//! moves there. Nothing printed, no env var or file read.
//!
//! The verdict compares the door's answer with two records: the binder's map (`lexscope::UseBinds`, S5.4: which
//! declaration the source binds the occurrence to) and the frame record (`frame_dual.rs`: which key text each
//! declaration was minted under, per frame). It asks no door, walk or table itself: what the door found is what the door
//! hands over ([`Answer`]). In order, the first that holds:
//! 1. the use: no occurrence in hand `NO-OCC` ; one elaborate built `FORGED` ; not numbered `UNNUMB` ;
//! 2. the binder: no row `UNBOUND` ; a name nothing declares, for which an entry found a key all the same,
//!    `DISAGREE(UNDECLARED)` ; left to a later slice, or to none, `DEFERRED(..)` ;
//! 3. a wrapper that answered before its walk went by the text alone (an inline substitution, an iterator, a package
//!    routine's own name): `DISAGREE(SUBST)` when no such map or window can hold the declaration (a task's local, a name
//!    from around the routine), else `SUBST`, or `SUBST(OFFCHAIN)` when the declaration was minted only in frames off the
//!    active chain ; which of a function's own names a map held is not told ; a wrapper that answered through its inner
//!    entry `WRAP` (the entry's own call holds the verdict) ;
//! 4. an entry's key against the frame record on the active chain:
//!    - the declaration was never minted and the door found nothing: `INLINE-RETVAR` for a function's return variable (an
//!      inlined function mints none), else `MISS` ;
//!    - it was minted only off the chain: `MISS(OFFCHAIN)` if the door found nothing ; if it found one of those keys,
//!      `OFFCHAIN(PKG-WINDOW)` for a package's (decl_scope.rs's window of a package routine is a text),
//!      `OFFCHAIN(REENTRY)` when the current scope has no object (`scope_reenter_init` goes back into a block by its
//!      text), else `DISAGREE(INSTANCE)` ;
//!    - its pair is not one to one (several texts, or a text another pair holds), and the door found one of them or
//!      nothing: `ALIAS`, the frame certificate's failure: which of them is not told ;
//!    - the door found nothing: `DECLINE` when its hit set holds no such kind of declaration, `DECLINE(TYPE)` when that
//!      depends on the type, `SIZED-PARAM` when it depends on a width an expression gives, `UNTYPED-PARAM` when the type
//!      is the value's (6.20.2), else `DISAGREE(NONE)` ;
//!    - the door found the pair's text: `AGREE` ;
//!    - it found another key, whether or not the declaration has a pair on the chain: one no pair holds `UNHELD` ; a name
//!      vita made `MINTED` ; `this` `TEXT` ; a declaration whose scope the use is outside of `DISAGREE(LEAK)` ; one
//!      written behind the use, where 26.3 means one in front of it, `DISAGREE(ORDER)` ; this declaration's kind is not
//!      in the door's hit set `DISAGREE(KIND)` ; one of a scope around this declaration's `DISAGREE(SHADOW)` ; else
//!      `DISAGREE(OTHER)`.

use std::cell::RefCell;
use std::collections::BTreeMap;
#[cfg(debug_assertions)]
use std::collections::BTreeSet;

#[cfg(debug_assertions)]
use crate::lexscope::{DKind, DType, DeclInfo, DeclTag, DeferTo, FrameKey, ScopeKind, UseKey};
use crate::lexscope::{DeclKey, Use, UseBinds, Want};
use crate::Elaborator;

/// The id class of a use at a door.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[allow(dead_code)] // read by the debug record only
enum IdClass {
    Of,
    Spelt,
    Forged,
    Unnumbered,
}

/// What a door hands the dual: a named entry the key it found, a wrapper which way it answered.
#[derive(Clone, Copy)]
#[allow(dead_code)] // read by the debug record only
pub(crate) enum Answer<'k> {
    Entry(Option<&'k DeclKey>),
    /// A wrapper, before any walk.
    NoWalk,
    /// A wrapper, through its inner entry.
    Walked,
}

/// One row: door, verdict, the use's span, the key the door found, the record's key(s), and the class (the
/// declaration's kind and shape ; for a key found off the chain the frames that hold it).
#[cfg(debug_assertions)]
type Row = (Want, &'static str, String, String, String, String);

/// A numbered use the binder has no row for: door, spelling, occurrence.
#[cfg(debug_assertions)]
type Unbound = (Want, String, UseKey);

/// The log an elaboration keeps (filled in a debug build only).
#[derive(Default)]
pub(crate) struct NameLog {
    #[allow(dead_code)] // read by the debug record only
    seen: RefCell<BTreeMap<(Want, IdClass), u64>>,
    #[cfg(debug_assertions)]
    judge: NameDual,
}

/// What the dual keeps besides the counts.
#[cfg(debug_assertions)]
#[derive(Default)]
struct NameDual {
    /// The binder's map.
    binds: UseBinds,
    verdicts: RefCell<BTreeMap<(Want, &'static str), u64>>,
    rows: RefCell<BTreeMap<Row, u64>>,
    unbound: RefCell<BTreeSet<Unbound>>,
    /// The numbered occurrences that reached a door.
    asked: RefCell<BTreeSet<UseKey>>,
    /// The occurrence the last named entry was asked (a wrapper's inner entry).
    inner: RefCell<Option<UseKey>>,
    /// The wrappers that reached their walk and have not answered yet.
    walks: RefCell<BTreeSet<Want>>,
}

impl NameLog {
    /// Keep the binder's map.
    #[cfg(debug_assertions)]
    fn keep(&mut self, binds: UseBinds) {
        self.judge.binds = binds;
    }
    /// Release: there is no map to keep.
    #[cfg(not(debug_assertions))]
    fn keep(&mut self, _binds: UseBinds) {}
}

/// One drained row of the dual ([`NameDualOut::rows`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameRow {
    pub door: String,
    pub verdict: String,
    /// the use's span (`lo..hi`, bytes)
    pub at: String,
    /// the key the door found (`-`: none)
    pub found: String,
    /// the key text(s) the frame record holds the declaration under
    pub record: String,
    pub class: String,
    pub calls: u64,
}

/// The drained record (empty in a release build). Read by tests only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameOut {
    /// (door, id class, count)
    pub seen: Vec<(String, String, u64)>,
    #[cfg(debug_assertions)]
    pub judged: NameDualOut,
}

/// The dual's part of the drained record ([`NameOut::dual`], a debug build's).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameDualOut {
    /// (door, verdict, count): one verdict per call
    pub verdicts: Vec<(String, String, u64)>,
    /// every `ALIAS`, `DISAGREE(..)`, `OFFCHAIN(..)`, `UNHELD`, `SIZED-PARAM` and `UNTYPED-PARAM` call, by row
    pub rows: Vec<NameRow>,
    /// (door, spelling, occurrence) of each numbered use the binder has no row for
    pub unbound: Vec<(String, String, String)>,
    /// (site class, first minting site, pairs): a declaration minted whose declarator the binder does not know
    pub frame_unknown: Vec<(String, String, u64)>,
    /// How much of the unit the doors see.
    pub reach: NameReach,
}

/// Numbered occurrences of one unit, at a value position (read or written as an object) and at a door.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameReach {
    /// at a value position
    pub value: u64,
    /// of them, asked at a door
    pub value_asked: u64,
    /// asked at a door
    pub asked: u64,
}

/// Whether a door's hit set can hold a declaration: by its kind alone (`No`, `Yes`), by its type, by a width its syntax
/// leaves to an expression, or by the type its value gives it.
#[cfg(debug_assertions)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Admit {
    No,
    Yes,
    ByType,
    ByWidth,
    ByValue,
}

/// What door `w`'s hit set says of the declaration `i`.
#[cfg(debug_assertions)]
fn admits(w: Want, i: &DeclInfo) -> Admit {
    let konst = match i.decl_kind() {
        DKind::Param | DKind::Genvar | DKind::EnumLabel | DKind::ConstVar => true,
        DKind::Var
        | DKind::Port
        | DKind::Instance
        | DKind::Typedef
        | DKind::Routine
        | DKind::Label
        | DKind::Implicit
        | DKind::RetVar
        | DKind::Other
        | DKind::Absent => false,
    };
    let net = match i.decl_kind() {
        DKind::Var | DKind::Port | DKind::Implicit | DKind::RetVar | DKind::ConstVar => true,
        DKind::Param
        | DKind::Genvar
        | DKind::EnumLabel
        | DKind::Instance
        | DKind::Typedef
        | DKind::Routine
        | DKind::Label
        | DKind::Other
        | DKind::Absent => false,
    };
    let is = |held: bool| if held { Admit::Yes } else { Admit::No };
    let by_type = |held: bool| match (held, i.decl_type()) {
        (false, _) => Admit::No,
        (true, DType::Untyped) => Admit::ByValue,
        (true, _) => Admit::ByType,
    };
    // `params`: an integral constant of 64 bits at most that is no array (a wider one stands in `wide_param_bits` when
    // its value needs it) ; `symbols`: every object but an array of string
    let value = match (konst, i.decl_type()) {
        (false, _) => Admit::No,
        (true, DType::Untyped) => Admit::ByValue,
        (true, DType::Integral) if !i.has_dims() => Admit::Yes,
        (true, DType::Sized) if !i.has_dims() => Admit::ByWidth,
        (
            true,
            DType::Integral
            | DType::Wide
            | DType::Sized
            | DType::Real
            | DType::Text
            | DType::Unknown,
        ) => Admit::ByType,
    };
    let object = match (net, i.decl_type()) {
        (false, _) => Admit::No,
        (true, DType::Text) if i.has_dims() => Admit::ByType,
        // a constant array is a table of its own
        (true, _) if i.has_dims() && matches!(i.decl_kind(), DKind::ConstVar) => Admit::ByType,
        (true, DType::Unknown) => Admit::ByType,
        (
            true,
            DType::Integral
            | DType::Wide
            | DType::Sized
            | DType::Real
            | DType::Text
            | DType::Untyped,
        ) => Admit::Yes,
    };
    let either = |a: Admit, b: Admit| match (a, b) {
        (Admit::Yes, _) | (_, Admit::Yes) => Admit::Yes,
        (Admit::ByValue, _) | (_, Admit::ByValue) => Admit::ByValue,
        (Admit::ByWidth, _) | (_, Admit::ByWidth) => Admit::ByWidth,
        (Admit::ByType, _) | (_, Admit::ByType) => Admit::ByType,
        (Admit::No, Admit::No) => Admit::No,
    };
    // every constant table but the array one: an unpacked array is in none
    let any_const = if konst && !i.has_dims() {
        Admit::Yes
    } else {
        value
    };
    // `params` and one more table, which holds the constant (`held`) or does not
    let also = |held: bool| if konst && held { Admit::Yes } else { value };
    match w {
        Want::KeyValue | Want::Scoped => value,
        Want::KeyAnyConst => any_const,
        Want::KeyMeta | Want::KeyReal | Want::KeyWide => by_type(konst),
        Want::KeyValueOrNet | Want::KeyNetOrValue => either(value, object),
        Want::KeyAnyConstOrNet
        | Want::KeyStrRealValueWideOrNet
        | Want::KeyValueOrOtherKind
        | Want::Bare => either(any_const, object),
        // `params` and the one more table the door asks
        Want::KeyWideValueOrNet => {
            let wide = matches!(i.decl_type(), DType::Wide | DType::Sized);
            either(also(wide && !i.has_dims()), object)
        }
        Want::KeyRealValueOrNet => {
            let real = matches!(i.decl_type(), DType::Real);
            either(also(real && !i.has_dims()), object)
        }
        Want::KeyArrayConstValueOrNet => {
            let integral = matches!(i.decl_type(), DType::Integral);
            either(also(integral && i.has_dims()), object)
        }
        Want::KeyNet | Want::NetScoped | Want::FromNetOrRefusedClk => object,
        Want::ShadowedStringArrayElem | Want::ShadowedFixedStringDyn | Want::KeyPkgVarAlias => {
            by_type(net)
        }
        Want::KeyGenvar => is(matches!(i.decl_kind(), DKind::Genvar)),
        Want::KeyIfaceInst => is(matches!(i.decl_kind(), DKind::Instance)),
        Want::AboveGenSingletonLabel | Want::AboveGenLoopLabel => {
            is(matches!(i.decl_kind(), DKind::Label))
        }
        Want::AboveEnumLabelType => is(matches!(i.decl_kind(), DKind::EnumLabel)),
    }
}

/// A declaration's kind and shape, as a row's class.
#[cfg(debug_assertions)]
fn shape(i: &DeclInfo) -> String {
    let dims = if i.has_dims() { "[]" } else { "" };
    format!("{:?} {:?}{dims}", i.decl_kind(), i.decl_type())
}

/// The verdict of a use the binder leaves to a later slice, or to none.
#[cfg(debug_assertions)]
fn deferred(to: DeferTo) -> &'static str {
    match to {
        DeferTo::S6 => "DEFERRED(S6)",
        DeferTo::S7 => "DEFERRED(S7)",
        DeferTo::S8 => "DEFERRED(S8)",
        DeferTo::S9 => "DEFERRED(S9)",
        DeferTo::S10 => "DEFERRED(S10)",
        DeferTo::Unruled => "DEFERRED(UNRULED)",
        DeferTo::Outside => "DEFERRED(outside)",
    }
}

/// A scope kind's name in a row's class.
#[cfg(debug_assertions)]
fn scope_kind(k: ScopeKind) -> &'static str {
    match k {
        ScopeKind::Empty => "Empty",
        ScopeKind::Definition => "Definition",
        ScopeKind::Package => "Package",
        ScopeKind::RootInstance => "RootInstance",
        ScopeKind::Instance => "Instance",
        ScopeKind::InstanceArrayElem => "InstanceArrayElem",
        ScopeKind::InterfaceInstance => "InterfaceInstance",
        ScopeKind::GenLoopIter => "GenLoopIter",
        ScopeKind::GenSingleton => "GenSingleton",
        ScopeKind::Block => "Block",
        ScopeKind::FrameRoutine => "FrameRoutine",
        ScopeKind::InlineTask => "InlineTask",
        ScopeKind::ClassMethod => "ClassMethod",
    }
}

/// The texts of one pair, as a row shows them.
#[cfg(debug_assertions)]
fn texts_of(t: &[String]) -> String {
    t.join("|")
}

impl Elaborator<'_> {
    /// Bind the simple names of the numbered unit and keep the map (driver.rs, before anything asks a name). A release
    /// build does neither.
    pub(crate) fn keep_name_binds(&mut self, unit: &hdl_ast::SourceUnit, n: u32) {
        if cfg!(debug_assertions) {
            self.name_uses.keep(crate::lexscope::bind_names(unit, n));
        }
    }

    /// The hook of a named entry: door `w` was asked use `u` and found `ans`.
    #[cfg(debug_assertions)]
    pub(crate) fn name_seen(&self, w: Want, u: &Use<'_>, ans: &Option<DeclKey>) {
        self.name_call(w, u, Answer::Entry(ans.as_ref()));
        *self.name_uses.judge.inner.borrow_mut() = u.is_numbered().then(|| u.key_of());
    }

    /// The hook at the point where wrapper `w` turns to its walk: whatever it answers from here comes through its inner
    /// entry.
    #[cfg(debug_assertions)]
    pub(crate) fn name_walks(&self, w: Want) {
        self.name_uses.judge.walks.borrow_mut().insert(w);
    }

    /// The hook of a wrapper: door `w` was asked use `u` and has answered, before its walk or through it.
    #[cfg(debug_assertions)]
    pub(crate) fn name_wrap_seen(&self, w: Want, u: &Use<'_>) {
        let walked = self.name_uses.judge.walks.borrow_mut().remove(&w);
        self.name_call(
            w,
            u,
            if walked {
                Answer::Walked
            } else {
                Answer::NoWalk
            },
        );
    }

    /// Count one call: its id class and its verdict.
    #[cfg(debug_assertions)]
    fn name_call(&self, w: Want, u: &Use<'_>, ans: Answer<'_>) {
        let c = if u.is_spelt() {
            IdClass::Spelt
        } else if u.is_forged() {
            IdClass::Forged
        } else if u.is_numbered() {
            IdClass::Of
        } else {
            IdClass::Unnumbered
        };
        let log = &self.name_uses;
        *log.seen.borrow_mut().entry((w, c)).or_default() += 1;
        if c == IdClass::Of {
            log.judge.asked.borrow_mut().insert(u.key_of());
        }
        let v = self.name_verdict(w, u, c, ans);
        *log.judge.verdicts.borrow_mut().entry((w, v)).or_default() += 1;
    }

    /// The one verdict of a call (the module doc's order).
    #[cfg(debug_assertions)]
    fn name_verdict(&self, w: Want, u: &Use<'_>, c: IdClass, ans: Answer<'_>) -> &'static str {
        // 1. the use
        match c {
            IdClass::Spelt => return "NO-OCC",
            IdClass::Forged => return "FORGED",
            IdClass::Unnumbered => return "UNNUMB",
            IdClass::Of => {}
        }
        // 2. the binder
        let log = &self.name_uses.judge;
        let binds = &log.binds;
        let id = u.key_of();
        let found = match ans {
            Answer::Entry(k) => {
                k.map(|k| crate::lexscope::scope_out(crate::lexscope::show_found(k)))
            }
            Answer::NoWalk | Answer::Walked => None,
        };
        let row = |v: &'static str, record: String, class: String| {
            let f = found.clone().unwrap_or_else(|| "-".to_string());
            *log.rows
                .borrow_mut()
                .entry((
                    w,
                    v,
                    crate::lexscope::scope_out(binds.show_use(id)),
                    f,
                    record,
                    class,
                ))
                .or_default() += 1;
            v
        };
        let Some(decl) = binds.use_decl(id) else {
            let Some(to) = binds.use_defer(id) else {
                let r = (w, u.spelling().to_string(), id);
                log.unbound.borrow_mut().insert(r);
                return "UNBOUND";
            };
            return match (to, &found) {
                (DeferTo::Outside, Some(f)) => {
                    let of = self.frame_holders(f).first().map(|(_, d)| *d);
                    let class = of.map_or("-".to_string(), |d| shape(&binds.decl_info(d)));
                    row("DISAGREE(UNDECLARED)", "-".to_string(), class)
                }
                _ => deferred(to),
            };
        };
        // 3. a wrapper: its walk is its entry's call
        if let Answer::Walked = ans {
            let entry = *log.inner.borrow() == Some(id);
            return if entry { "WRAP" } else { "WRAP(NO-ENTRY)" };
        }
        let info = binds.decl_info(decl);
        // the pair the nearest frame on the chain holds, and whether any frame holds one
        let chain = self.lex.frame_chain();
        let held = chain.into_iter().find_map(|f| self.frame_texts(f, decl));
        let minted = self.frame_first(decl);
        let Answer::Entry(_) = ans else {
            let by_map = matches!(w, Want::Bare) && binds.map_holds(decl);
            if !by_map && !binds.window_holds(decl) {
                let record = held.map_or("-".to_string(), |t| texts_of(&t));
                return row("DISAGREE(SUBST)", record, shape(&info));
            }
            let off = held.is_none() && minted.is_some();
            return if off { "SUBST(OFFCHAIN)" } else { "SUBST" };
        };
        // 4. an entry's key against the frame record
        let Some(texts) = held else {
            let Some(f) = &found else {
                return if minted.is_some() {
                    "MISS(OFFCHAIN)"
                } else if matches!(info.decl_kind(), DKind::RetVar) {
                    "INLINE-RETVAR"
                } else {
                    "MISS"
                };
            };
            let texts_in = |f: FrameKey| {
                self.frame_texts(f, decl)
                    .map_or("-".to_string(), |t| texts_of(&t))
            };
            // the frames that hold the declaration under the found key
            let mut same = self.frame_holders(f);
            same.retain(|(_, d)| *d == decl);
            let Some((one, _)) = same.first() else {
                let record = minted.map_or("-".to_string(), texts_in);
                return self.name_other(w, id, decl, f, |v| row(v, record.clone(), shape(&info)));
            };
            let frames: BTreeSet<String> = same.iter().map(|(f, _)| self.frame_class(f)).collect();
            let here = self.frame_class(&self.lex.frame_key());
            let class = format!(
                "{} from {}",
                frames.into_iter().collect::<Vec<_>>().join("+"),
                here
            );
            let pkg = |f: &FrameKey| matches!(self.lex.frame_kind(f), ScopeKind::Package);
            let v = if same.iter().all(|(f, _)| pkg(f)) {
                "OFFCHAIN(PKG-WINDOW)"
            } else if self.lex.frame_key().no_object() {
                "OFFCHAIN(REENTRY)"
            } else {
                "DISAGREE(INSTANCE)"
            };
            return row(v, texts_in(*one), class);
        };
        let record = texts_of(&texts);
        // a key that is none of the declaration's is another's, however many this one has
        if let Some(f) = found.as_ref().filter(|f| !texts.contains(f)) {
            return self.name_other(w, id, decl, f, |v| row(v, record.clone(), shape(&info)));
        }
        let one = texts.len() == 1 && self.frame_holders(&texts[0]).len() == 1;
        if !one {
            return row("ALIAS", record, shape(&info));
        }
        if found.is_none() {
            return match admits(w, &info) {
                Admit::No => "DECLINE",
                Admit::ByType => "DECLINE(TYPE)",
                Admit::ByWidth => row("SIZED-PARAM", record, shape(&info)),
                Admit::ByValue => row("UNTYPED-PARAM", record, shape(&info)),
                Admit::Yes => row("DISAGREE(NONE)", record, shape(&info)),
            };
        }
        "AGREE"
    }

    /// An entry asked use `id` of declaration `decl` found key `f`, which is not that declaration's: whose it is. `row`
    /// keeps the verdicts a reader looks into.
    #[cfg(debug_assertions)]
    fn name_other(
        &self,
        w: Want,
        id: UseKey,
        decl: DeclTag,
        f: &str,
        row: impl Fn(&'static str) -> &'static str,
    ) -> &'static str {
        let binds = &self.name_uses.judge.binds;
        let mut holders = self.frame_holders(f);
        if holders.is_empty() {
            return row("UNHELD");
        }
        if holders.iter().all(|(_, d)| d.is_mint()) {
            return "MINTED";
        }
        if holders.iter().all(|(_, d)| d.is_text()) {
            return "TEXT";
        }
        // the declaration the found key names: the one nearest on the chain, else any
        holders.retain(|(_, d)| binds.decl_known(*d));
        let mut chain = self.lex.frame_chain().into_iter();
        let near = chain.find_map(|c| holders.iter().find(|(h, _)| *h == c));
        let Some((_, other)) = near.or(holders.first()).copied() else {
            return row("DISAGREE(OTHER)");
        };
        row(if !binds.use_within(id, other) {
            "DISAGREE(LEAK)"
        } else if binds.use_before(id, other) && !binds.use_before(id, decl) {
            "DISAGREE(ORDER)"
        } else if matches!(admits(w, &binds.decl_info(decl)), Admit::No) {
            "DISAGREE(KIND)"
        } else if binds.scope_around(other, decl) {
            "DISAGREE(SHADOW)"
        } else {
            "DISAGREE(OTHER)"
        })
    }

    /// A frame, as an off-chain row's class: an object or a text, and its scope's kind.
    #[cfg(debug_assertions)]
    fn frame_class(&self, f: &FrameKey) -> String {
        let at = if f.no_object() { "Text" } else { "Obj" };
        format!("{at} {}", scope_kind(self.lex.frame_kind(f)))
    }

    /// Release: nothing is evaluated.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn name_seen(&self, _w: Want, _u: &Use<'_>, _ans: &Option<DeclKey>) {}

    /// Release: nothing is evaluated.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn name_wrap_seen(&self, _w: Want, _u: &Use<'_>) {}

    /// Release: nothing is evaluated.
    #[cfg(not(debug_assertions))]
    #[inline(always)]
    pub(crate) fn name_walks(&self, _w: Want) {}

    /// The record, taken (a release build drains an empty record).
    pub(crate) fn name_drain(&self) -> NameOut {
        #[cfg(debug_assertions)]
        {
            let log = &self.name_uses.judge;
            let asked = std::mem::take(&mut *log.asked.borrow_mut());
            let values = log.binds.value_uses();
            let mut unknown: BTreeMap<(String, String), u64> = BTreeMap::new();
            for (d, class, site) in self.frame_tags() {
                if log.binds.decl_lacks(d) {
                    *unknown.entry((class.to_string(), site)).or_default() += 1;
                }
            }
            let judged = NameDualOut {
                reach: NameReach {
                    value: values.len() as u64,
                    value_asked: values.iter().filter(|u| asked.contains(u)).count() as u64,
                    asked: asked.len() as u64,
                },
                verdicts: std::mem::take(&mut *log.verdicts.borrow_mut())
                    .into_iter()
                    .map(|((w, v), n)| (format!("{w:?}"), v.to_string(), n))
                    .collect(),
                rows: std::mem::take(&mut *log.rows.borrow_mut())
                    .into_iter()
                    .map(|((w, v, at, found, record, class), calls)| NameRow {
                        door: format!("{w:?}"),
                        verdict: v.to_string(),
                        at,
                        found,
                        record,
                        class,
                        calls,
                    })
                    .collect(),
                unbound: std::mem::take(&mut *log.unbound.borrow_mut())
                    .into_iter()
                    .map(|(w, s, id)| {
                        (
                            format!("{w:?}"),
                            s,
                            crate::lexscope::scope_out(log.binds.show_use(id)),
                        )
                    })
                    .collect(),
                frame_unknown: unknown.into_iter().map(|((c, s), n)| (c, s, n)).collect(),
            };
            NameOut {
                seen: std::mem::take(&mut *self.name_uses.seen.borrow_mut())
                    .into_iter()
                    .map(|((w, c), n)| (format!("{w:?}"), format!("{c:?}"), n))
                    .collect(),
                judged,
            }
        }
        #[cfg(not(debug_assertions))]
        NameOut::default()
    }
}
