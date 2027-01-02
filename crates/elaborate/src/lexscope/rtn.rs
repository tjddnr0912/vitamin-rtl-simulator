//! The routine key (§5.2 Q-RTNSCOPE RS1): `RtnKey`, the text a routine is filed under in its module's routine tables, and its
//! named entries — births (b1 b3 b5), compares, cuts, leaves, scope entries, message text and the spelling index `RtnSpelledMap`
//! — with `resolve_rtn_key`, the key a bare callee name resolves to, and `rtn_key_bare`, the bare name inside a key's text.

use std::collections::BTreeSet;

use super::{key::key_text, NewKey};
use super::{wrap_shown, Shown};
use super::{AmbigCounts, Atom, NameAns, PkgAns, ReadSet};
use crate::Elaborator;
use hdl_ast as ast;

/// A routine-table key. Ordered and hashed as its text ; the text is read or built only inside lexscope (the field).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct RtnKey(pub(super) String);

/// §5.2 Q-ESCATOM EA1: where a routine-table entry was born — a record, never text (zn! in mod.rs).
/// `Ambiguous`: a birth rule (R1 R1' R2) found the key's identity in doubt.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum RtnOrigin {
    Bound,
    Gen,
    Pkg,
    Import,
    Ambiguous,
}

/// EA1: how a birth files its entry, as the site did before the door: `Insert` / `Overwrite` replace
/// a present entry, `KeepExisting` keeps it (the `or_insert` form).
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum BirthMode {
    Insert,
    KeepExisting,
    Overwrite,
}

/// EA1: a routine-table entry: the definition PRE files under the key and its record beside it —
/// the origin (`born`), the scope node current at the birth (`at`), the package of a Pkg / Import birth,
/// the door's birth serial (`id`, round c: what a read set names) and, for a copy of a `$unit`
/// routine, the compilation unit it is declared in (`unit`).
/// Private fields, Clone only: an entry is born only in the door [`Elaborator::rtn_birth_func`] /
/// [`Elaborator::rtn_birth_task`], and a reader asks for the definition by name (`filed`).
#[derive(Clone)]
pub(crate) struct RtnEntry<D> {
    def: D,
    born: RtnOrigin,
    at: super::ScopeId,
    pkg: Option<Atom>,
    id: u32,
    unit: Option<u32>,
}

impl<D> RtnEntry<D> {
    /// The definition PRE filed under the key.
    pub(crate) fn filed(&self) -> &D {
        &self.def
    }

    /// The scope that declares this routine, for a definition named `name` that is lowered where it is
    /// `seen` so.
    fn home(&self, name: &ast::Ident, seen: Seen) -> RtnHome {
        let decl = name.name.clone();
        RtnHome(match (&self.pkg, self.unit) {
            (Some(p), _) => HomeOf::Pkg(p.0.clone(), decl, seen),
            (None, Some(cu)) => HomeOf::Unit(cu, name.span.lo, decl, seen),
            (None, None) => HomeOf::Inst(self.at.0, decl),
        })
    }

    /// Is this routine declared outside every instance: in a package or in `$unit` ?
    fn outside(&self) -> bool {
        self.pkg.is_some() || self.unit.is_some()
    }
}

/// The scope that declares a static routine, and the routine's name there: the owner of the
/// routine's one storage (IEEE 1800-2017 13.3.1, 13.3.2, 13.4.2). Every call of the routine reaches
/// one home, wherever the call stands ; two instances of one module are two homes.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RtnHome(HomeOf);

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum HomeOf {
    /// The scope of an instance or of a generate block in one.
    Inst(u32, String),
    /// A package: one home for every scope that imports the routine.
    Pkg(String, String, Seen),
    /// A compilation unit and the place of the declaration in it: the parser puts a copy of a
    /// `$unit` routine into every module of the unit, and the copies are one routine (3.12.1).
    Unit(u32, u32, String, Seen),
}

impl RtnHome {
    /// The home of the routine's formals: one for every caller, whatever the routine's names mean to
    /// it and whatever its time unit is. They are the variables of one declaration, and their ranges
    /// are its text ; a caller that declares a name of a range itself must not give the routine a
    /// second set.
    pub(crate) fn of_formals(&self) -> RtnHome {
        RtnHome(match &self.0 {
            HomeOf::Inst(at, n) => HomeOf::Inst(*at, n.clone()),
            HomeOf::Pkg(p, n, _) => HomeOf::Pkg(p.clone(), n.clone(), Seen::default()),
            HomeOf::Unit(cu, lo, n, _) => HomeOf::Unit(*cu, *lo, n.clone(), Seen::default()),
        })
    }

    /// The time unit and precision the routine counts in there, where they are its caller's.
    fn callers_unit(&self) -> Option<(u64, u64)> {
        match &self.0 {
            HomeOf::Pkg(_, _, seen) | HomeOf::Unit(_, _, _, seen) => seen.unit,
            HomeOf::Inst(..) => None,
        }
    }

    /// Is the home a package or a compilation unit: its routines' storage is one for the design ?
    pub(crate) fn outside_instances(&self) -> bool {
        matches!(self.0, HomeOf::Pkg(..) | HomeOf::Unit(..))
    }
}

/// What the free names of a package's or a `$unit`'s routine mean in the scope that lowers it, for
/// those that mean something there.
///
/// Such a routine is lowered where it is used. A name that its package does not declare is looked up
/// in the using scope, and a compilation unit's item is there as a copy, unless the module declares
/// the name itself. So one routine can come out as two: two scopes share its storage only when its
/// names, and those of the routines it calls, mean the same in both.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Meaning(Vec<(String, Means)>);

/// What a package's or a `$unit`'s routine takes from the place that lowers it. Two places share its
/// variables, and its frame, only when they give it the same.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Seen {
    means: Meaning,
    /// The time unit and precision, where the body, or one it calls, counts time in its caller's: a
    /// `$unit` routine, one of a package with no unit of its own (`time_unit.rs`). A time literal in
    /// an initial value or a delay is another number in each.
    unit: Option<(u64, u64)>,
}

/// What a routine that a package or `$unit` declares depends on, seen from one instance.
#[derive(Clone)]
pub(crate) struct Reach {
    /// What the names it does not declare mean there, those of the routines it calls included.
    means: Meaning,
    /// Can every static routine it calls answer every scope from one frame ?
    one: bool,
    /// Does it, or a routine it calls, count time in its caller's unit (`time_unit.rs`) ?
    callers_unit: bool,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Means {
    /// A constant, by its value and type.
    Const(String),
    /// A net or a variable.
    Net(u32),
    /// A routine declared outside every instance: its package or its unit, and the place of its name.
    Rtn(Option<String>, Option<u32>, u32),
    /// Something of the using scope itself.
    Here(u32),
}

/// A routine's definition of either kind.
#[derive(Clone, Copy)]
enum Def<'a> {
    Func(&'a ast::FunctionDef),
    Task(&'a ast::TaskDef),
}

impl Def<'_> {
    fn kind(&self) -> crate::decl_scope::RtnKind {
        match self {
            Def::Func(_) => crate::decl_scope::RtnKind::Func,
            Def::Task(_) => crate::decl_scope::RtnKind::Task,
        }
    }

    fn name(&self) -> &ast::Ident {
        match self {
            Def::Func(f) => &f.name,
            Def::Task(t) => &t.name,
        }
    }

    fn automatic(&self) -> bool {
        match self {
            Def::Func(f) => f.automatic,
            Def::Task(t) => t.automatic,
        }
    }

    fn body(&self) -> super::body::BodyDecls<'_> {
        match self {
            Def::Func(f) => super::body::BodyDecls::of_function(f),
            Def::Task(t) => super::body::BodyDecls::of_task(t),
        }
    }

    fn free_names(&self) -> std::collections::BTreeMap<String, bool> {
        self.body().free_names()
    }
}

/// The door's one body over either table (`own`, the birth's ; `other`, the other kind's).
/// Returns PRE's same-table result ; the rules write the records only.
#[allow(clippy::too_many_arguments)]
fn birth_in<D, E>(
    own: &mut std::collections::BTreeMap<RtnKey, RtnEntry<D>>,
    other: &mut std::collections::BTreeMap<RtnKey, RtnEntry<E>>,
    marks: &mut u32,
    marked: &mut BTreeSet<u32>,
    key: RtnKey,
    mut entry: RtnEntry<D>,
    mode: BirthMode,
    r2: bool,
) -> bool {
    let mut ambiguous = r2;
    // R1: the other table holds the key.
    if let Some(o) = other.get_mut(&key) {
        if o.born != RtnOrigin::Ambiguous {
            o.born = RtnOrigin::Ambiguous;
            *marks += 1;
            marked.insert(o.id);
        }
        ambiguous = true;
    }
    let present = match own.get_mut(&key) {
        Some(p) => {
            // R1: the present entry was born in another scope node, or with another origin (P5-10).
            // A package routine's entry (`Pkg`) is one routine wherever it is born from (a scoped call
            // re-births its callees at the caller's scope node, review N2): its place is its package.
            let elsewhere = if entry.born == RtnOrigin::Pkg {
                p.pkg != entry.pkg
            } else {
                p.at != entry.at
            };
            if elsewhere || p.born != entry.born {
                if p.born != RtnOrigin::Ambiguous {
                    p.born = RtnOrigin::Ambiguous;
                    *marks += 1;
                    marked.insert(p.id);
                }
                ambiguous = true;
            }
            // R1': a generate Insert onto a present key. The present entry is replaced, so it is
            // marked as R1 marks one: its serial joins `marked`, for a read of it before this birth
            // (round d, agy F2-3).
            if mode == BirthMode::Insert && entry.born == RtnOrigin::Gen {
                if p.born != RtnOrigin::Ambiguous {
                    p.born = RtnOrigin::Ambiguous;
                    *marks += 1;
                    marked.insert(p.id);
                }
                ambiguous = true;
            }
            true
        }
        None => false,
    };
    if ambiguous {
        entry.born = RtnOrigin::Ambiguous;
    }
    match mode {
        BirthMode::Insert | BirthMode::Overwrite => {
            if ambiguous {
                *marks += 1;
            }
            own.insert(key, entry).is_some()
        }
        BirthMode::KeepExisting => {
            if !present {
                if ambiguous {
                    *marks += 1;
                }
                own.insert(key, entry);
            }
            present
        }
    }
}

/// b1: the key a module scope BINDS a bare name under (a declaration, an import, a modport / import probe).
pub(crate) fn rtn_key_bound(name: &str) -> RtnKey {
    RtnKey(name.to_string())
}

/// b3: the key of `bare` declared in package `pkg` (`pkg::bare`).
pub(crate) fn rtn_key_scoped(pkg: &str, bare: &str) -> RtnKey {
    RtnKey(format!("{pkg}::{bare}"))
}

/// b5: a call SPELLING taken as a module key WITHOUT the scope walk.
pub(crate) fn rtn_key_unwalked(spelling: &str) -> RtnKey {
    RtnKey(spelling.to_string())
}

/// b5, owned: the spelling's String becomes the key (no copy).
pub(crate) fn rtn_key_unwalked_owned(spelling: String) -> RtnKey {
    RtnKey(spelling)
}

/// Compare: does key `k` spell `s` (text == text).
pub(crate) fn rtn_spells(k: &RtnKey, s: &str) -> bool {
    k.0 == s
}

/// Compare: is key `k`'s text one of the spellings in `set`.
pub(crate) fn rtn_spelled_in(k: &RtnKey, set: &BTreeSet<String>) -> bool {
    set.contains(&k.0)
}

/// Values filed by routine key, read by a call SPELLING taken unwalked (b5's question, asked of a fn-local index).
pub(crate) struct RtnSpelledMap<V>(std::collections::HashMap<String, V>);

impl<V> RtnSpelledMap<V> {
    /// The empty index.
    pub(crate) fn new() -> RtnSpelledMap<V> {
        RtnSpelledMap(std::collections::HashMap::new())
    }

    /// `v` is filed under key `k`: the key's text copied once.
    pub(crate) fn put_key(&mut self, k: &RtnKey, v: V) {
        self.0.insert(k.0.clone(), v);
    }

    /// b5 asked of the index: the value filed under the key `spelling` names, taken unwalked.
    pub(crate) fn get_unwalked(&self, spelling: &str) -> Option<&V> {
        self.0.get(spelling)
    }
}

/// Cut: is `k` a package-scoped key (its text holds `::`).
pub(crate) fn is_pkg_scoped(k: &RtnKey) -> bool {
    k.0.contains("::")
}

/// Cut: is `k` a generate-scoped key (its text holds `$`).
pub(crate) fn is_gen_scoped(k: &RtnKey) -> bool {
    k.0.contains('$')
}

/// Cut: the package of a scoped key (`rtn_key_pkg`'s `split_once("::")`).
pub(crate) fn rtn_scoped_pkg(k: &RtnKey) -> Option<&str> {
    k.0.split_once("::").map(|(pkg, _)| pkg)
}

/// Cut: the bare declared name of a key — `rsplit("::")` then the tail after the last `$`, in today's order
/// (pkg_body_scope.rs:257-258).
pub(crate) fn rtn_bare_name(k: &RtnKey) -> &str {
    let bare = k.0.rsplit("::").next().unwrap_or(&k.0);
    Elaborator::rtn_key_bare(bare)
}

/// The variable of one formal of a static task or void function, and the key it stands under in the
/// scope that declares the routine.
#[derive(Clone)]
pub(crate) struct FormalVar {
    net: u32,
    key: String,
}

/// The formals of the routine whose body is being lowered at a call: names of the body's own scope
/// (IEEE 1800-2017 23.9). A block of the body that declares one again is an inner scope and goes
/// first ; a routine that the body calls does not see them.
pub(crate) struct BodyFormals {
    /// The text of the scope the body is lowered in.
    at: String,
    vars: Vec<(String, FormalVar)>,
    /// Can a block of the body declare one of them again ?
    hidden: bool,
}

impl BodyFormals {
    /// The key of the formal `name`, for a walk that has come to the scope text `scope`.
    pub(super) fn key(&self, scope: &str, name: &str) -> Option<&str> {
        if scope != self.at {
            return None;
        }
        let v = self.vars.iter().find(|(n, _)| n == name)?;
        Some(&v.1.key)
    }

    /// Is `net` the variable of one of them ?
    pub(crate) fn has(&self, net: u32) -> bool {
        self.vars.iter().any(|(_, v)| v.net == net)
    }
}

impl Elaborator<'_> {
    /// Count time as the routine of `home` does, where it counts in its caller's unit.
    pub(crate) fn count_as_home(&mut self, home: &RtnHome) {
        if let Some(unit) = home.callers_unit() {
            self.restore_unit(unit);
        }
    }

    /// The variable `net` of a formal, just declared in the current scope as `lname`.
    pub(crate) fn formal_var(&self, net: u32, lname: &str) -> FormalVar {
        let key = self.lex.at_cur(lname).0;
        FormalVar { net, key }
    }

    /// Does a block of the inlined body, around the text that is being lowered, declare the name of the
    /// formal `name` again ? The name means that declaration there (IEEE 1800-2017 23.9).
    pub(crate) fn formal_is_hidden(&self, name: &str) -> bool {
        let body = self.body_formals.as_ref().filter(|b| b.hidden);
        let formal = body.and_then(|b| b.key(&b.at, name));
        formal.is_some_and(|k| {
            let found = self.walk_key_net_or_value(&super::Use::spelt(name));
            found.is_some_and(|f| f.0 != k)
        })
    }

    /// Is `name` a formal's name in the inlined body that is being lowered ? Then no use of it there
    /// means the module's declaration of the name, whether a block of the body hides the formal or not.
    pub(crate) fn names_body_formal(&self, name: &str) -> bool {
        (self.body_formals.as_ref()).is_some_and(|b| b.vars.iter().any(|(n, _)| n == name))
    }

    /// Run `f`, the lowering of a body in the current scope, with `vars` as the names of its formals.
    /// `hidden`: a block of the body may declare one of them again.
    pub(crate) fn with_body_formals<R>(
        &mut self,
        vars: Vec<(String, FormalVar)>,
        hidden: bool,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let at = self.lex.names[self.lex.cur.0 as usize].to_string();
        let outer = self.body_formals.replace(BodyFormals { at, vars, hidden });
        let r = f(self);
        self.body_formals = outer;
        r
    }
}

/// D4: the IR net name of a static task's argument local (`__taskarg_{key}_{port}_{local}`).
pub(crate) fn taskarg_net_name(k: &RtnKey, port: &str, local: u32) -> String {
    format!("__taskarg_{}_{}_{}", k.0, port, local)
}

/// D7: the OBS name of a routine (the key's bytes).
pub(crate) fn rtn_obs_name(k: &RtnKey) -> String {
    k.0.clone()
}

/// D8: a routine key as message text.
pub(crate) fn rtn_show(k: &RtnKey) -> Shown {
    wrap_shown(k.0.clone())
}

impl Elaborator<'_> {
    /// R2 (a) / (b) of a birth: the key spells `P::N` with `N` one of package `P`'s routines and the
    /// origin is not `Pkg` ; or the origin is not `Gen` and the key's text has a `[` before a `$`.
    fn birth_r2(&self, key: &RtnKey, origin: &RtnOrigin) -> bool {
        let a = *origin != RtnOrigin::Pkg
            && key.0.split_once("::").is_some_and(|(p, n)| {
                self.pkg_funcs.get(p).is_some_and(|m| m.contains_key(n))
                    || self.pkg_tasks.get(p).is_some_and(|m| m.contains_key(n))
            });
        let b = *origin != RtnOrigin::Gen
            && match (key.0.find('['), key.0.find('$')) {
                (Some(i), Some(j)) => i < j,
                _ => false,
            };
        a || b
    }

    /// THE BIRTH DOOR of a function entry (§5.2 Q-ESCATOM EA1): files `def` under `key` as the site
    /// did (`mode`) and returns PRE's same-table result ; the record (`origin`, the current scope
    /// node, `pkg`) is written beside it, and R1 R1' R2 mark records ambiguous (never the def, never
    /// the return).
    pub(crate) fn rtn_birth_func(
        &mut self,
        key: RtnKey,
        def: ast::FunctionDef,
        mode: BirthMode,
        origin: RtnOrigin,
        pkg: Option<&str>,
    ) -> bool {
        let r2 = self.birth_r2(&key, &origin);
        let unit = self.unit_of_rtn(&def.name);
        let entry = RtnEntry {
            def,
            born: origin,
            at: self.lex.cur.clone(),
            pkg: pkg.map(|p| Atom(p.to_string())),
            id: self.lex.rtn_births,
            unit,
        };
        self.lex.rtn_births += 1;
        birth_in(
            &mut self.func_table,
            &mut self.task_table,
            &mut self.lex.rtn_ambig_marks,
            &mut self.lex.rtn_marked,
            key,
            entry,
            mode,
            r2,
        )
    }

    /// [`Self::rtn_birth_func`] for a task entry.
    pub(crate) fn rtn_birth_task(
        &mut self,
        key: RtnKey,
        def: ast::TaskDef,
        mode: BirthMode,
        origin: RtnOrigin,
        pkg: Option<&str>,
    ) -> bool {
        let r2 = self.birth_r2(&key, &origin);
        let unit = self.unit_of_rtn(&def.name);
        let entry = RtnEntry {
            def,
            born: origin,
            at: self.lex.cur.clone(),
            pkg: pkg.map(|p| Atom(p.to_string())),
            id: self.lex.rtn_births,
            unit,
        };
        self.lex.rtn_births += 1;
        birth_in(
            &mut self.task_table,
            &mut self.func_table,
            &mut self.lex.rtn_ambig_marks,
            &mut self.lex.rtn_marked,
            key,
            entry,
            mode,
            r2,
        )
    }

    /// The record of the entry at `k` (either table), read into `reads` (`None`: no entry).
    fn rec_entry(
        &self,
        k: &RtnKey,
        reads: &mut ReadSet,
    ) -> Option<(&RtnOrigin, Option<&Atom>, &str)> {
        let e = self
            .func_table
            .get(k)
            .map(|e| (&e.born, e.pkg.as_ref(), e.def.name.name.as_str(), e.id))
            .or_else(|| {
                self.task_table
                    .get(k)
                    .map(|e| (&e.born, e.pkg.as_ref(), e.def.name.name.as_str(), e.id))
            });
        if let Some((o, _, _, id)) = e {
            if *o != RtnOrigin::Ambiguous {
                reads.read_rtn(id);
            }
        }
        e.map(|(o, p, n, _)| (o, p, n))
    }

    /// Q-D's record answer for `rtn_key_pkg`: the package a Pkg / Import birth recorded, none for a
    /// Bound / Gen one (`None`: no entry, or ambiguous).
    pub(crate) fn rtn_pkg_rec(&self, k: &RtnKey, reads: &mut ReadSet) -> Option<PkgAns> {
        self.rec_entry(k, reads).and_then(|(o, p, _)| match o {
            RtnOrigin::Pkg | RtnOrigin::Import => Some(PkgAns(p.cloned())),
            RtnOrigin::Bound | RtnOrigin::Gen => Some(PkgAns(None)),
            RtnOrigin::Ambiguous => None,
        })
    }

    /// Q-D's record answer for `is_pkg_scoped`: was the entry born in its package's lane.
    pub(crate) fn rtn_rec_is_pkg(&self, k: &RtnKey, reads: &mut ReadSet) -> Option<bool> {
        self.rec_entry(k, reads)
            .and_then(|(o, _, _)| (*o != RtnOrigin::Ambiguous).then_some(*o == RtnOrigin::Pkg))
    }

    /// Q-D's record answer for `is_gen_scoped`: was the entry born in a generate scope.
    pub(crate) fn rtn_rec_is_gen(&self, k: &RtnKey, reads: &mut ReadSet) -> Option<bool> {
        self.rec_entry(k, reads)
            .and_then(|(o, _, _)| (*o != RtnOrigin::Ambiguous).then_some(*o == RtnOrigin::Gen))
    }

    /// Q-D's record answer for a key's bare name: the declared name of the entry's definition.
    pub(crate) fn rtn_name_rec(&self, k: &RtnKey, reads: &mut ReadSet) -> Option<NameAns> {
        self.rec_entry(k, reads).and_then(|(o, _, n)| {
            (*o != RtnOrigin::Ambiguous).then(|| NameAns(Atom(n.to_string())))
        })
    }

    /// TW-LATE: how many nodes and routine entries whose record `r` used are now marked ambiguous
    /// (a routine entry by its birth serial, in the marks the birth door kept: the drain runs after
    /// every instance window restored its tables, review N1).
    fn reads_now_ambiguous(&self, r: &ReadSet) -> usize {
        self.lex.reads_nodes_ambiguous(r) + self.lex.reads_rtns_marked(r)
    }

    /// The dual's counts at the drain, leaving through the boundary ([`super::scope_out`]): the
    /// used records now ambiguous (TW-LATE), scope nodes marked, routine records marked.
    pub(crate) fn ambig_counts(&self, r: &ReadSet) -> AmbigCounts {
        AmbigCounts(
            self.reads_now_ambiguous(r) as u32,
            self.lex.ambig_marks,
            self.lex.rtn_ambig_marks,
        )
    }
}

impl Elaborator<'_> {
    /// The `func_table`/`task_table` key a BARE callee name resolves to.
    ///
    /// Normally the name itself. Inside the body of a routine declared in
    /// package `p`, `p::name` wins when it exists — that is the whole point
    /// of the scoped injection in `apply_import_routines`: a package
    /// routine's body must see its OWN siblings, not whatever the importing
    /// module gave the same name. Without this, `import p::f2;` in a module
    /// that also declares its own `helper` made `f2`'s body call the
    /// module's `helper` at exit 0 (measured: 1002 where iverilog says 4 —
    /// an earlier note said 2002, which the design as written does not
    /// produce).
    ///
    /// IEEE 1800-2017 §27.3: a routine declared inside a GENERATE block lives in
    /// that block's scope, so a bare callee resolves innermost-first — the
    /// enclosing generate scopes outward, then the module. That is what makes a
    /// generate `f` shadow a module `f`, and what keeps the two branches of a
    /// generate-if (or two iterations of a generate-for) from ever seeing each
    /// other's `f`. The walk sits AFTER the package check (a package routine's body
    /// is not inside any generate scope of the instantiating module) and BEFORE the
    /// bare fallback.
    pub(crate) fn resolve_rtn_key(&self, bare: &str) -> RtnKey {
        if let Some(pkg) = self.cur_rtn_pkg.last().map(|s| s.pkg.as_str()) {
            let scoped = rtn_key_scoped(pkg, bare);
            if self.func_table.contains_key(&scoped) || self.task_table.contains_key(&scoped) {
                return scoped;
            }
        }
        // Nothing to walk when this module declares no generate-scoped routine at
        // all, which is every design that predates §27.3 support.
        if !self.rtn_decl_scope.is_empty() {
            if let Some(k) = self.walk_rtn_scopes(bare, |k| {
                self.func_table.contains_key(k) || self.task_table.contains_key(k)
            }) {
                return k;
            }
        }
        rtn_key_bound(bare)
    }

    /// The bare routine name inside a table key: the tail after the last `$`.
    /// Byte-identical to the input for a module key (no `$`), so callers that hold
    /// either kind can use it unconditionally.
    pub(super) fn rtn_key_bare(key: &str) -> &str {
        match key.rfind('$') {
            Some(i) => &key[i + 1..],
            None => key,
        }
    }

    /// The home of the static task (or void function) filed under `key` in the current tables.
    pub(crate) fn task_home(&mut self, key: &RtnKey) -> Option<RtnHome> {
        let seen = if self.task_table.get(key)?.outside() {
            self.seen(key)
        } else {
            Seen::default()
        };
        let e = self.task_table.get(key)?;
        Some(e.home(&e.def.name, seen))
    }

    /// [`Self::task_home`] of a task that is lowered as a frame. `None` for one of a package or of
    /// `$unit` that keeps a frame in every scope ([`Self::one_frame`]).
    pub(crate) fn task_frame_home(&mut self, key: &RtnKey) -> Option<RtnHome> {
        let outside = self.task_table.get(key)?.outside();
        if outside && !self.one_frame(key) {
            return None;
        }
        self.task_home(key)
    }

    /// [`Self::task_frame_home`] of the static function filed under `key`.
    pub(crate) fn func_home(&mut self, key: &RtnKey) -> Option<RtnHome> {
        let outside = self.func_table.get(key)?.outside();
        if outside && !self.one_frame(key) {
            return None;
        }
        let seen = if outside {
            self.seen(key)
        } else {
            Seen::default()
        };
        let e = self.func_table.get(key)?;
        let mut home = e.home(&e.def.name, seen);
        if let HomeOf::Pkg(p, ..) = &mut home.0 {
            *p = self.declaring_pkg(p, &Def::Func(&e.def))?;
        }
        Some(home)
    }

    /// Has the static routine filed under `key`, declared in a package or in `$unit`, one frame for
    /// every scope that uses it ? A frame's body calls one frame of each routine it names, so every
    /// static routine it reaches must have one frame too ([`Self::keeps_one_frame`]).
    pub(crate) fn one_frame(&mut self, key: &RtnKey) -> bool {
        let fixed = self
            .def_of(key)
            .is_some_and(|(pkg, unit, def)| (pkg.is_some() || unit.is_some()) && !def.automatic());
        fixed && self.reach(key).one
    }

    /// What the routine filed under `key`, declared outside every instance, takes from the place that is
    /// being lowered.
    fn seen(&mut self, key: &RtnKey) -> Seen {
        let r = self.reach(key);
        let unit = (r.callers_unit).then_some((self.cur_time_mult, self.cur_prec_mult));
        Seen {
            means: r.means,
            unit,
        }
    }

    /// Can the static routine `def`, filed under package `pkg` or a `$unit` copy, answer every scope
    /// from one frame ? Not a function with a way out that gives no result, where that is what the call
    /// before left in the return variable: no other scope's call may set it. Nor an imported one
    /// whose body does not mean the same in every scope ([`Self::declaring_pkg`]).
    fn keeps_one_frame(&self, pkg: Option<&str>, def: &Def<'_>) -> bool {
        let result = match def {
            Def::Func(f) => crate::frames_body::result_restarts(f) || self.result_on_every_path(f),
            Def::Task(_) => true,
        };
        result && pkg.is_none_or(|p| self.declaring_pkg(p, def).is_some())
    }

    /// The package that declares the routine `def` filed under package `pkg`: `pkg`, or the one `pkg`
    /// imports it from. `None` for an imported one that names something outside itself: the body of
    /// such a copy is lowered in the scope that uses `pkg`, where the name can mean another thing. A
    /// package of which it calls a routine by its full name is no such thing.
    fn declaring_pkg(&self, pkg: &str, def: &Def<'_>) -> Option<String> {
        let scoped = |n: &str| !self.scoped_callees(n, def).is_empty();
        let closed = || {
            def.free_names()
                .iter()
                .all(|(n, dotted)| *dotted && scoped(n))
        };
        (self.pkg_owns(pkg, &def.name().name, def.kind()) || closed())
            .then(|| self.pkg_of(pkg, def))
    }

    /// The [`Reach`] of the routine filed under `key`, taken once per instance: every call in one
    /// instance finds one answer, whatever its place and time.
    fn reach(&mut self, key: &RtnKey) -> Reach {
        let at = (self.lex.mark_id(super::Mark::Inst), key.clone());
        if let Some(r) = self.rtn_reach.get(&at) {
            return r.clone();
        }
        let saved = self.lex.swap_to_mark(super::Mark::Inst);
        let r = self.without_formals(|s| s.reach_here(key));
        self.lex.scope_restore(saved);
        self.rtn_reach.insert(at, r.clone());
        r
    }

    fn reach_here(&self, key: &RtnKey) -> Reach {
        let mut out: std::collections::BTreeMap<String, Means> = std::collections::BTreeMap::new();
        let mut one = true;
        let mut callers_unit = false;
        let mut seen: BTreeSet<(Option<String>, u32)> = BTreeSet::new();
        let mut todo: Vec<(Option<String>, Def<'_>)> = Vec::new();
        todo.extend(self.def_of(key).map(|(p, _, d)| (p, d)));
        while let Some((pkg, def)) = todo.pop() {
            if !seen.insert((pkg.clone(), def.name().span.lo)) {
                continue;
            }
            one &= def.automatic() || self.keeps_one_frame(pkg.as_deref(), &def);
            callers_unit |= !(pkg.as_ref())
                .is_some_and(|p| self.mod_unit_exp.contains_key(&self.pkg_of(p, &def)));
            let own = (pkg.as_ref()).filter(|p| self.pkg_owns(p, &def.name().name, def.kind()));
            for (n, dotted) in def.free_names() {
                // A routine of the package, or one it imports: a call in this body finds it in every
                // scope ([`Self::resolve_rtn_key`]). It is followed.
                let of_pkg = pkg
                    .as_ref()
                    .map(|p| self.pkg_defs(p, &n))
                    .unwrap_or_default();
                if !of_pkg.is_empty() {
                    todo.extend(of_pkg.into_iter().map(|d| (pkg.clone(), d)));
                    continue;
                }
                // The package's own value: the same in every scope. The body of a function that the
                // package only imports is lowered with the names of the using scope.
                if own.is_some_and(|p| self.pkg_declares_value(p, &n)) {
                    continue;
                }
                let means = if let Some((p, unit, d)) = self.def_of(&rtn_key_bound(&n)) {
                    if p.is_none() && unit.is_none() {
                        Some(Means::Here(self.lex.cur.0))
                    } else {
                        let lo = d.name().span.lo;
                        let from = p.as_ref().map(|p| self.pkg_of(p, &d));
                        todo.push((p, d));
                        Some(Means::Rtn(from, unit, lo))
                    }
                } else {
                    // An object goes before a package of the name, as in the lowering of the call.
                    let m = self.value_means(&n, def.name().span);
                    let called = match (&m, dotted) {
                        (None, true) => self.scoped_callees(&n, &def),
                        _ => Vec::new(),
                    };
                    let here = m.is_none() && dotted && called.is_empty();
                    todo.extend(called.into_iter().map(|d| (Some(n.clone()), d)));
                    m.or(here.then_some(Means::Here(self.lex.cur.0)))
                };
                if let Some(m) = means {
                    out.insert(n, m);
                }
            }
        }
        Reach {
            means: Meaning(out.into_iter().collect()),
            one,
            callers_unit,
        }
    }

    /// What the name `n` of no routine means in the current scope.
    fn value_means(&self, n: &str, at: ast::Span) -> Option<Means> {
        use crate::ident_route::BareIdentRoute as R;
        let u = super::Use::spelt(n);
        match self.bare_ident_route(&u, at) {
            R::Str(s) => return Some(Means::Const(format!("s{s}"))),
            R::Wide(v) => return Some(Means::Const(format!("w{v:?}"))),
            R::Real(r) => {
                return Some(Means::Const(format!("r{:x}", r.to_bits())));
            }
            R::Param { v, meta, guessed } => {
                return Some(Means::Const(format!("p{v} {meta:?} {guessed}")))
            }
            R::ArrayItem { .. } | R::Subst(_) | R::OutSubst(_) | R::Other => {}
        }
        self.lookup_net_scoped(&u).map(Means::Net)
    }

    /// The routines of package `pkg` that `def` calls by their full names (`pkg::f(..)`). None when the
    /// name is no such package, or when one of its uses is something else: it is then the head of a
    /// hierarchical name, found from the using scope.
    fn scoped_callees(&self, pkg: &str, def: &Def<'_>) -> Vec<Def<'_>> {
        let names = def.body().called_through(pkg).unwrap_or_default();
        let defs = names.iter().map(|f| self.pkg_defs(pkg, f));
        let defs: Vec<_> = defs.collect();
        if defs.iter().any(Vec::is_empty) {
            return Vec::new();
        }
        defs.into_iter().flatten().collect()
    }

    /// The definition filed under `key`, with its package and its unit.
    fn def_of(&self, key: &RtnKey) -> Option<(Option<String>, Option<u32>, Def<'_>)> {
        let pkg = |p: &Option<Atom>| p.as_ref().map(|p| p.0.clone());
        if let Some(e) = self.func_table.get(key) {
            return Some((pkg(&e.pkg), e.unit, Def::Func(&e.def)));
        }
        let e = self.task_table.get(key)?;
        Some((pkg(&e.pkg), e.unit, Def::Task(&e.def)))
    }

    /// The name of the routine filed under `key` when a package or `$unit` declares it: `pkg::name` or
    /// `$unit::name` (IEEE 1800-2017 37.39). No instance is part of it. `None` for every other routine.
    pub(super) fn outside_name(&self, key: &RtnKey) -> Option<String> {
        let (pkg, unit, def) = self.def_of(key)?;
        let name = &def.name().name;
        let scope = match (pkg, unit) {
            (Some(p), _) => self.pkg_of(&p, &def),
            (None, Some(_)) => "$unit".to_string(),
            (None, None) => return None,
        };
        Some(format!("{scope}::{name}"))
    }

    /// The package that declares the routine `def` filed under package `pkg`: `pkg`, or the one an
    /// import takes the function from.
    fn pkg_of(&self, pkg: &str, def: &Def<'_>) -> String {
        let from = match def {
            Def::Func(f) => (self.pkg_fn_from).get(&(pkg.to_string(), f.name.name.clone())),
            Def::Task(_) => None,
        };
        from.map_or(pkg, String::as_str).to_string()
    }

    /// The routines a body of package `pkg` finds under the name `n` in the package: its own, or a
    /// function it imports.
    fn pkg_defs(&self, pkg: &str, n: &str) -> Vec<Def<'_>> {
        let f = self.pkg_funcs.get(pkg).and_then(|m| m.get(n));
        let t = self.pkg_tasks.get(pkg).and_then(|m| m.get(n));
        f.map(Def::Func)
            .into_iter()
            .chain(t.map(Def::Task))
            .collect()
    }

    /// The compilation unit of a routine declared as `name` outside the module (or interface)
    /// whose tables it enters: a copy of a `$unit` routine. `None` for the scope's own.
    fn unit_of_rtn(&self, name: &ast::Ident) -> Option<u32> {
        let m = self.cur_module_span?;
        (name.span.lo < m.lo || name.span.hi > m.hi).then_some(self.cur_cu)
    }

    /// D1: run `f` inside the `$func${key}` scope segment of a frame body.
    pub(crate) fn with_func_scope<R>(&mut self, key: &RtnKey, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_scope(
            crate::ScopeKind::FrameRoutine,
            &format!("$func${}", key.0),
            f,
        )
    }

    /// Run `f`, the lowering of a call's copy of the body of the static task filed under `key`, in the
    /// scope that declares the task (IEEE 1800-2017 23.9, 13.3): the instance, or the generate block in
    /// it with its genvars, wherever the call stands. A package's or a `$unit`'s task (`home`) stays
    /// where the call stands: its names are looked up there ([`Meaning`]).
    pub(crate) fn with_task_scope<R>(
        &mut self,
        key: &RtnKey,
        home: &RtnHome,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if home.outside_instances() {
            return f(self);
        }
        let caller = self.lex.swap_to_mark(super::Mark::Inst);
        let r = self.with_rtn_decl_scope(key, |s| {
            let outer = s.lex.call_tag.len();
            if s.lex.cur != caller.id {
                s.lex.call_tag.push_str(&format!("${}", caller.id.0));
            }
            let r = f(s);
            s.lex.call_tag.truncate(outer);
            r
        });
        self.lex.scope_restore(caller);
        r
    }

    /// Is the routine filed under `key` declared in the instance whose tables are
    /// current (not a package's or `$unit`'s copy)?
    pub(crate) fn rtn_declared_inside(&self, key: &RtnKey) -> bool {
        (self.func_table.get(key).map(RtnEntry::outside))
            .or_else(|| self.task_table.get(key).map(RtnEntry::outside))
            == Some(false)
    }

    /// Run `f`, a reading of the text of the routine filed under `key`, in the scope that declares
    /// the routine (IEEE 1800-2017 23.9) when this instance declares it, else as it stands: the body
    /// of a call's copy of a static function, or a header ([`Self::at_header_text`]).
    /// [`Self::with_task_scope`]'s rule ; a copied function has no storage, so nothing is told apart
    /// by the calling place.
    pub(crate) fn with_function_scope<R>(
        &mut self,
        key: &RtnKey,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if !self.rtn_declared_inside(key) {
            return f(self);
        }
        let caller = self.lex.swap_to_mark(super::Mark::TfDecl);
        let r = self.with_rtn_decl_scope(key, f);
        self.lex.scope_restore(caller);
        r
    }

    /// The scope whose names the constant function `func` of no package reads: the instance. `None` for
    /// one of `$unit`, whose names are looked up where the call stands.
    pub(crate) fn instance_of_function(&self, func: &ast::FunctionDef) -> Option<super::ScopeRef> {
        (self.unit_of_rtn(&func.name).is_none()).then(|| self.lex.mark_tf_decl.clone())
    }

    /// Run `f` in the scope of an inlined body's locals. `per_call`: some are variables of the call
    /// (declared `automatic`, a loop variable), and two processes that call the task from two scopes
    /// must not share them. The scope is then one for each such place. `each_runner`: and one for each
    /// process, or arm of a fork, that calls from there (`auto_calls.rs`) ; the first has the plain name.
    pub(crate) fn with_call_scope<R>(
        &mut self,
        key: &RtnKey,
        per_call: bool,
        each_runner: bool,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let tag = if per_call { &*self.lex.call_tag } else { "" };
        let mut seg = format!("$itask${}$L{tag}", key.0);
        if each_runner {
            let nth = self.runner_number(self.lex.cur.0, &seg);
            if nth > 0 {
                seg = format!("{seg}$p{nth}");
            }
        }
        self.with_scope(crate::ScopeKind::InlineTask, &seg, f)
    }

    /// D2: run `f` inside the `$itask${key}$L` scope segment of an inlined task body's locals.
    pub(crate) fn with_itask_scope<R>(
        &mut self,
        key: &RtnKey,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.with_scope(
            crate::ScopeKind::InlineTask,
            &format!("$itask${}$L", key.0),
            f,
        )
    }
}

impl super::Scopes {
    /// Can a name in the text of a routine of this instance reach a constant at `key` ? The walk of
    /// a name starts in the instance that declares the routine ([`super::Mark::TfDecl`]), or in a
    /// generate block of it, and goes outward past a `[..]` segment only: it ends at the instance,
    /// or above it for an element of an instance array.
    pub(crate) fn rtn_text_reaches(&self, key: &NewKey) -> bool {
        let mut top = self.mark_text(super::Mark::TfDecl);
        while Elaborator::is_gen_scope_segment(top.rsplit('.').next().unwrap_or(top)) {
            top = top.rfind('.').map_or("", |i| &top[..i]);
        }
        let below = |rest: &str| rest.starts_with('.');
        top.is_empty() || key_text(key).strip_prefix(top).is_some_and(below)
    }
}

/// §5.2 Q-ESCATOM EA1 build round d (agy gem_diff2 F2-3): the birth door's rules at unit level
/// (`rtn/birth_tests.rs`).
#[cfg(test)]
mod birth_tests;
