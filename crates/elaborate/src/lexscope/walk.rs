//! The outward scope walk (§5.2 Q-DECLKEY DK1-4a): the key-returning walk of a name from the current
//! scope (or a carried one) outward through the transparent generate / `$func$` / `$itask$` / `$blk$`
//! scopes, its saved-prefix forms, the package window's probe it asks first, and the generate-segment
//! test it stops on — moved here whole from `scope.rs`, `generate.rs` and `decl_scope.rs`. They are
//! Elaborator methods, tier E at DK1-4a and private to this file since DK2 (the segment test:
//! `pub(super)` ; THE HIT SETS below) ; inside, they read the current scope's text and a carried
//! scope's text as this module's own fields, not through the bridges. Since DK1-4b they are typed:
//! `hit` is handed each candidate as an [`AtKey`] (the walk's one scratch text, re-written per
//! scope level ; DK1-4b-1) and the walk returns the candidate it accepted as a [`DeclKey`], the
//! scratch text moved into it, so a hit allocates nothing the text walk did not (DK1-4b-2).
//!
//! THE HIT SETS (§5.2 Q-DECLKEY DK2): the four generic walks are private to this file ; code outside
//! asks one of the named entries at its foot, one per hit set, `walk_<kind>_<set>` (kind `key`,
//! `shadowed`, `from`, `above`: the walk its arm calls), with a [`Use`]: the occurrence it asks about
//! and its spelling (§5.2 Q-NAMERES S5.3). An entry asks the private `resolve_use` for its own door, a
//! constant [`Want`], and shows the answer to the debug record (`name_dual.rs`). The walks are
//! `resolve_use`'s arms, one per entry: ONE call of a generic walk with a closure literal, the closure
//! the entry's sites spelled before DK2 (the same probes in the same `||` order: an inline
//! `contains_at` over a store that is none of the nine FQ parameter maps ; a `hit_*` lane of
//! `bound/read.rs` for a set that names one ; `held.rs`'s `hit_clk_refused` for the refused clocking
//! items), so no fn outside this file takes a predicate over declaration keys or picks a hit set. The
//! generic value walk over one caller's store (`scope.rs`) is deleted: its three callers ask an entry
//! and read the store's entry at the found key themselves (`lookup_scoped`, `name_meta`, `name_real`).

use super::{AtKey, DeclKey, UseKey};
use crate::decl_scope::{DeclArm, DeclPhase};
use crate::Elaborator;
use hdl_ast::UseId;

/// Q-NAMERES S5.3: one simple-name use handed to a door -- the occurrence (its UseId, `None` for a text
/// with no occurrence in hand) and its spelling. Opaque: the walk reads the text, code outside asks the
/// bool accessors, and the fns that still ask by text the spelling.
#[derive(Clone, Copy)]
pub(crate) struct Use<'a> {
    id: Option<UseId>,
    name: &'a str,
}

impl<'a> Use<'a> {
    /// The use `i` (its occurrence and its spelling).
    pub(crate) fn of(i: &'a hdl_ast::Ident) -> Self {
        Use {
            id: Some(i.id),
            name: &i.name,
        }
    }
    /// A spelling with no occurrence in hand.
    pub(crate) fn spelt(name: &'a str) -> Self {
        Use { id: None, name }
    }
    /// The spelling, for the fns outside that still ask by text (SURF_LEAVE's L16 ; scope_home.tables
    /// HBR_END lists each read).
    pub(crate) fn spelling(&self) -> &'a str {
        self.name
    }
    /// The occurrence in hand, for the name dual (a text's is the sentinel, which no map holds).
    pub(crate) fn key_of(&self) -> UseKey {
        UseKey(self.id.unwrap_or(UseId::UNNUMBERED))
    }
    /// No occurrence in hand.
    pub(crate) fn is_spelt(&self) -> bool {
        self.id.is_none()
    }
    /// An occurrence elaborate built itself.
    pub(crate) fn is_forged(&self) -> bool {
        self.id == Some(UseId::FORGED)
    }
    /// A numbered occurrence.
    pub(crate) fn is_numbered(&self) -> bool {
        self.id.is_some_and(|i| i.is_numbered())
    }
}

/// Q-NAMERES S5.3: the door a use came in through: the 23 named entries, then the three wrappers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Want {
    KeyValue,
    KeyValueOrNet,
    KeyWide,
    KeyWideValueOrNet,
    KeyRealValueOrNet,
    KeyAnyConst,
    KeyAnyConstOrNet,
    KeyMeta,
    KeyReal,
    KeyArrayConstValueOrNet,
    KeyStrRealValueWideOrNet,
    KeyValueOrOtherKind,
    KeyNetOrValue,
    KeyNet,
    KeyPkgVarAlias,
    KeyIfaceInst,
    KeyGenvar,
    ShadowedStringArrayElem,
    ShadowedFixedStringDyn,
    FromNetOrRefusedClk,
    AboveGenSingletonLabel,
    AboveGenLoopLabel,
    AboveEnumLabelType,
    Bare,
    Scoped,
    NetScoped,
}

impl Elaborator<'_> {
    /// The innermost key `<scope>.<name>` whose candidate satisfies `hit`, searching the current
    /// scope and every scope enclosing it while the stripped segment is transparent — ONE source of
    /// truth for the visibility rule, so key-level consumers (the modport read-only check, the
    /// iface-instance lookup) can never drift from the value-level lookups.
    #[inline(always)]
    fn walk_scopes_key(&self, name: &str, hit: impl Fn(&AtKey) -> bool) -> Option<DeclKey> {
        self.walk_scopes_key_inner(name, hit, false)
    }

    /// [`Self::walk_scopes_key`]'s shape for a SAVED prefix: the innermost key
    /// `<scope>.<name>` that satisfies `hit`, searching `prefix` and every scope
    /// enclosing it.
    ///
    /// The deferred hierarchical resolvers run after `cur_prefix` has moved on, so they
    /// carry the prefix that was live when the reference was LOWERED and cannot use the
    /// ambient walk. Diagnostic-only today (V33-3's enum-label receiver test).
    #[inline(always)]
    fn scoped_key_at_or_above(
        &self,
        prefix: &crate::ScopeRef,
        name: &str,
        hit: impl Fn(&AtKey) -> bool,
    ) -> Option<DeclKey> {
        let prefix = self.lex.names[prefix.0 .0 as usize].as_str();
        let mut scope = prefix;
        loop {
            let key = AtKey(if scope.is_empty() {
                name.to_string()
            } else {
                format!("{scope}.{name}")
            });
            if hit(&key) {
                return Some(DeclKey(key.0));
            }
            let next = match scope.rfind('.') {
                Some(i) => &scope[..i],
                None if scope.is_empty() => return None,
                None => "",
            };
            self.dual_seen(
                crate::DualQ::WalkAbove,
                || self.lex.pre_node_of(next),
                |r| self.lex.rec_parent_of_text(scope, r),
            );
            scope = next;
        }
    }

    /// r19: [`Self::walk_scopes_key`], but the outward walk STOPS as soon as a scope
    /// level binds `name` as a NET without `hit` matching there.
    ///
    /// The plain walk is innermost-wins only WITHIN the single map `hit` probes. A
    /// function/task/block/generate local is a net (in `symbols`), so a consumer that
    /// probes a SIDE-map (`string_array_elems`) sailed straight past an inner local
    /// and resolved it to an OUTER side-map entry — silently, and for non-string
    /// locals too: a task-local `logic [7:0] sa[2]` write landed on a module `string
    /// sa[2]` element, and a generate-local `logic [15:0] sa` read was even
    /// range-checked against the outer array's declared `[0:1]`.
    ///
    /// Deliberately NOT the default. The shadow test keys on `symbols`, which is
    /// populated DURING elaboration, so it is only sound where the lookup cannot run
    /// before the shadowing net exists. `elaborate_gen_item` re-folds every generate
    /// control expression once per phase but reports a fold failure only in the Nets
    /// phase, so making the param lookup (`lookup_scoped`) shadow-aware let a nested
    /// generate fold in Nets and fail in Logic — silently deleting the whole generate
    /// body, exit 0. The `params`/`param_meta` consumers therefore keep the plain
    /// walk; that leaves an inner net failing to shadow an outer param (ROADMAP §2,
    /// its own slice — it needs an order-INDEPENDENT, AST-gathered name set).
    ///
    /// **Precondition for opting a consumer in:** both the probed map AND `symbols`
    /// must be fully populated before that consumer can run. The three string-array
    /// sites qualify because they are reachable only from expression/lvalue lowering,
    /// which starts after the Nets passes that fill both. **Never opt in a consumer
    /// reachable from `const_eval_in_scope`** — that runs during param folding and
    /// during every generate phase, so it would reproduce the silent generate-body
    /// deletion verbatim. `array_const_vals` (`const_eval.rs`) is exactly such a
    /// consumer: it sits INSIDE `const_eval_in_scope` and must keep the plain walk.
    #[inline(always)]
    fn walk_scopes_key_shadowed(
        &self,
        name: &str,
        hit: impl Fn(&AtKey) -> bool,
    ) -> Option<DeclKey> {
        self.walk_scopes_key_inner(name, hit, true)
    }

    #[inline(always)]
    fn walk_scopes_key_inner(
        &self,
        name: &str,
        hit: impl Fn(&AtKey) -> bool,
        stop_at_net_binding: bool,
    ) -> Option<DeclKey> {
        // GEN-3X-STR (part b): reuse ONE scratch String across the outward walk
        // instead of a fresh `format!` allocation per scope level (byte-identical
        // keys; on a hit the scratch is moved out as the owned return).
        let mut key = AtKey(String::new());
        // §4.5.589: an owned package routine's text, in a split's window half, binds
        // its declaring package's constant first; a miss walks exactly as before
        // (`decl_scope.rs`).
        if self.decl_probe_key(name, &mut key, &hit) {
            return Some(DeclKey(key.0));
        }
        let at = (self.const_text_at.borrow().as_ref()).map(|at| at.0.clone());
        // With no loop open nothing is covered: the walk is the plain one, from the text's scope.
        let covers = at.is_some() && !self.gen_genvars.is_empty();
        let at = at.unwrap_or_else(|| self.lex.cur.clone());
        if !covers {
            return self.walk_out_from(at, name, &hit, stop_at_net_binding, key);
        }
        // The text of a function of the instance. The genvar of a loop around the call stands at the
        // instance's key, over what the function names: the covered constant is asked for instead
        // (`open_genvar` ; 27.4 puts the genvar in the loop's block).
        let beneath = |k: &str| {
            (self.gen_genvars.iter().any(|g| g.key.is_at(k)))
                .then(|| AtKey(super::NewKey::covered_text(k)))
        };
        let hit = |k: &AtKey| beneath(&k.0).map_or_else(|| hit(k), |b| hit(&b));
        let found = self.walk_out_from(at, name, &hit, stop_at_net_binding, key)?;
        Some(beneath(&found.0).map_or(found, |b| DeclKey(b.0)))
    }

    /// [`Self::walk_scopes_key`]'s outward walk from a SAVED `prefix` (a deferred
    /// reference's lowering scope): the same scope-transparency rule, without the
    /// package-routine probe. ENG-1b: a refused clocking item is found with it from a
    /// function or generate block exactly as `lookup_net_scoped` finds its alias.
    #[inline(always)]
    fn walk_scopes_key_from(
        &self,
        prefix: &crate::ScopeRef,
        name: &str,
        hit: impl Fn(&AtKey) -> bool,
    ) -> Option<DeclKey> {
        self.walk_out_from(prefix.0.clone(), name, &hit, false, AtKey(String::new()))
    }

    /// The outward walk from the scope `start`: at each scope the key `<scope>.<name>` (the name
    /// itself at the empty scope) is tested, and the walk strips the scope TEXT's last `.`-segment
    /// while that segment is a generate, `$itask$`, `$func$` or `$blk$` segment (the text step).
    /// The producer-entry record (§5.2 Q-SCOPEBIND B3k: each scope's kind and the scope it was
    /// entered from) is built but not read here: owner R7-5 (2026-12-11) turned its reading off,
    /// one scope text standing for two scopes. In a debug build the dual `WalkStep` compares each
    /// text step with the record's own step at the text's node (`Scopes::walk_next`).
    #[inline(always)]
    fn walk_out_from(
        &self,
        start: super::ScopeId,
        name: &str,
        hit: &impl Fn(&AtKey) -> bool,
        stop_at_net_binding: bool,
        mut key: AtKey,
    ) -> Option<DeclKey> {
        let mut prefix = self.lex.names[start.0 as usize].as_str();
        // The text of an inlined task's body: its formals are declared here. They are no names of a
        // function that is read from there.
        let formals =
            (self.body_formals.as_ref()).filter(|_| self.const_text_at.borrow().is_none());
        loop {
            if let Some(k) = formals.and_then(|b| b.key(prefix, name)) {
                key.0.clear();
                key.0.push_str(k);
                return hit(&key).then_some(DeclKey(key.0));
            }
            key.0.clear();
            if prefix.is_empty() {
                key.0.push_str(name);
            } else {
                key.0.reserve(prefix.len() + 1 + name.len());
                key.0.push_str(prefix);
                key.0.push('.');
                key.0.push_str(name);
            }
            if hit(&key) {
                return Some(DeclKey(key.0));
            }
            if stop_at_net_binding && self.symbols.contains_at(&key) {
                return None;
            }
            if prefix.is_empty() {
                return None;
            }
            // The innermost segment about to be stripped: only continue walking
            // outward if it is a generate-block scope (`label[idx]`), an inline-task
            // body-local scope (`$itask$…`), or a frame function/task scope
            // (`$func$…`) — all of which must see the enclosing module's nets (a
            // function/task body may read a module signal; SV §13.4 functions are
            // not pure). A formal/local is registered UNDER the `$func$…`/`$itask$…`
            // segment, so it is still found FIRST (innermost-wins) and correctly
            // shadows a same-named module net; only a NON-local name falls through.
            // Stopping at an instance-boundary segment preserves per-instance name
            // isolation. (A frame body WRITING a module net is still rejected by
            // `validate_frame_body` — the frame-call subset only writes its own
            // locals — so this widens reads without enabling an unsupported write.)
            let last_seg = match prefix.rfind('.') {
                Some(i) => &prefix[i + 1..],
                None => prefix,
            };
            let goes_on = Self::is_gen_scope_segment(last_seg)
                || last_seg.starts_with("$itask$")
                || last_seg.starts_with("$func$")
                // DUP (round-5): a per-block `$blk$<span>` scope is transparent for
                // outward reads exactly like `$func$`/`$itask$` — a scoped block-local
                // is found FIRST (innermost-wins) while a non-scoped name in the same
                // block still falls through to the enclosing module net.
                || last_seg.starts_with("$blk$");
            self.dual_seen(
                crate::DualQ::WalkStep,
                || goes_on,
                |r| {
                    self.lex
                        .pre_node_of(prefix)
                        .and_then(|n| self.lex.rec_walk_continues(&n, r))
                },
            );
            if !goes_on {
                return None;
            }
            prefix = match prefix.rfind('.') {
                Some(i) => &prefix[..i],
                None => "",
            };
        }
    }

    /// The declaring package's key for bare constant `name`, written into `key`,
    /// while the window half runs and the routine does not declare `name` itself.
    /// `walk_scopes_key_inner` asks it before its outward walk.
    #[inline(always)]
    fn decl_probe_key(&self, name: &str, key: &mut AtKey, hit: &impl Fn(&AtKey) -> bool) -> bool {
        if self.decl_phase.get() != DeclPhase::Win {
            return false;
        }
        let arm = self.decl_arm.borrow();
        let DeclArm::On(w) = &*arm else {
            return false;
        };
        key.0.clear();
        key.0.reserve(5 + w.pkg.len() + 1 + name.len());
        key.0.push_str("$pkg$");
        key.0.push_str(&w.pkg);
        key.0.push('.');
        key.0.push_str(name);
        hit(key) && !w.declares(self, name)
    }

    /// Q-NAMERES S5.3: the one private answer of the 23 named entries (each entry's walk and hit set, as
    /// DK2 spelled them: PRE's text walk unchanged) ; `prefix` is the saved scope of the `from` / `above` walks.
    #[inline(always)]
    fn resolve_use(
        &self,
        u: &Use<'_>,
        w: Want,
        prefix: Option<&crate::ScopeRef>,
    ) -> Option<DeclKey> {
        let name = u.name;
        match w {
            Want::KeyValue => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_value(k),
            ),
            Want::KeyValueOrNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_value_or_net(k),
            ),
            Want::KeyWide => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_wide(k),
            ),
            Want::KeyWideValueOrNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_wide_value_or_net(k),
            ),
            Want::KeyRealValueOrNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_real_value_or_net(k),
            ),
            Want::KeyAnyConst => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_any_const(k),
            ),
            Want::KeyAnyConstOrNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_any_const_or_net(k),
            ),
            Want::KeyMeta => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_meta(k),
            ),
            Want::KeyReal => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_real(k),
            ),
            Want::KeyArrayConstValueOrNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_array_const_value_or_net(k),
            ),
            Want::KeyStrRealValueWideOrNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_str_real_value_wide_or_net(k),
            ),
            Want::KeyValueOrOtherKind => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_value_or_other_kind(k),
            ),
            Want::KeyNetOrValue => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.hit_net_or_value(k),
            ),
            Want::KeyNet => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.symbols.contains_at(k),
            ),
            Want::KeyPkgVarAlias => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.pkg_var_aliases.contains_at(k),
            ),
            Want::KeyIfaceInst => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.iface_insts.contains_at(k),
            ),
            Want::KeyGenvar => self.walk_scopes_key(
                name,
                #[inline(always)]
                |k| self.genvar_decls.contains_at(k),
            ),
            Want::ShadowedStringArrayElem => self.walk_scopes_key_shadowed(
                name,
                #[inline(always)]
                |k| self.string_array_elems.contains_at(k),
            ),
            Want::ShadowedFixedStringDyn => self.walk_scopes_key_shadowed(
                name,
                #[inline(always)]
                |k| self.fixed_string_dyn_key.contains_at(k),
            ),
            Want::FromNetOrRefusedClk => self.walk_scopes_key_from(
                prefix?,
                name,
                #[inline(always)]
                |k| self.symbols.contains_at(k) || self.hit_clk_refused(k),
            ),
            Want::AboveGenSingletonLabel => self.scoped_key_at_or_above(
                prefix?,
                name,
                #[inline(always)]
                |k| self.gen_singleton_labels.contains_at(k),
            ),
            Want::AboveGenLoopLabel => self.scoped_key_at_or_above(
                prefix?,
                name,
                #[inline(always)]
                |k| self.gen_loop_labels.contains_at(k),
            ),
            Want::AboveEnumLabelType => self.scoped_key_at_or_above(
                prefix?,
                name,
                #[inline(always)]
                |k| self.enum_label_types.contains_at(k),
            ),
            Want::Bare | Want::Scoped | Want::NetScoped => None,
        }
    }

    // ── the named entries (§5.2 Q-DECLKEY DK2): one per hit set, each its own door of `resolve_use` ──

    /// [`Self::walk_scopes_key`] over the hit set `params` (`hit_value`).
    #[inline]
    pub(crate) fn walk_key_value(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyValue, None);
        self.name_seen(Want::KeyValue, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `params || symbols` (`hit_value_or_net`).
    #[inline]
    pub(crate) fn walk_key_value_or_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyValueOrNet, None);
        self.name_seen(Want::KeyValueOrNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `wide_param_bits` (`hit_wide`).
    #[inline]
    pub(crate) fn walk_key_wide(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyWide, None);
        self.name_seen(Want::KeyWide, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `wide_param_bits || params || symbols`
    /// (`hit_wide_value_or_net`).
    #[inline]
    pub(crate) fn walk_key_wide_value_or_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyWideValueOrNet, None);
        self.name_seen(Want::KeyWideValueOrNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `real_param_val || params || symbols`
    /// (`hit_real_value_or_net`).
    #[inline]
    pub(crate) fn walk_key_real_value_or_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyRealValueOrNet, None);
        self.name_seen(Want::KeyRealValueOrNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `str_param_raw || real_param_val || params ||
    /// wide_param_bits` (`hit_any_const`).
    #[inline]
    pub(crate) fn walk_key_any_const(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyAnyConst, None);
        self.name_seen(Want::KeyAnyConst, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `str_param_raw || wide_param_bits ||
    /// real_param_val || params || symbols` (`hit_any_const_or_net`).
    #[inline]
    pub(crate) fn walk_key_any_const_or_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyAnyConstOrNet, None);
        self.name_seen(Want::KeyAnyConstOrNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `param_meta` (`hit_meta`: META-WALK,
    /// `name_meta`).
    #[inline]
    pub(crate) fn walk_key_meta(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyMeta, None);
        self.name_seen(Want::KeyMeta, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `real_param_val` (`hit_real`: REAL-WALK,
    /// `name_real`).
    #[inline]
    pub(crate) fn walk_key_real(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyReal, None);
        self.name_seen(Want::KeyReal, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `array_const_vals || params || symbols`
    /// (`hit_array_const_value_or_net`).
    #[inline]
    pub(crate) fn walk_key_array_const_value_or_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyArrayConstValueOrNet, None);
        self.name_seen(Want::KeyArrayConstValueOrNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `str_param_raw || real_param_val || params ||
    /// wide_param_bits || symbols` (`hit_str_real_value_wide_or_net`).
    #[inline]
    pub(crate) fn walk_key_str_real_value_wide_or_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyStrRealValueWideOrNet, None);
        self.name_seen(Want::KeyStrRealValueWideOrNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `params || wide_param_bits || real_param_val ||
    /// str_param_raw || symbols` (`hit_value_or_other_kind`).
    #[inline]
    pub(crate) fn walk_key_value_or_other_kind(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyValueOrOtherKind, None);
        self.name_seen(Want::KeyValueOrOtherKind, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `symbols || params` (`hit_net_or_value`).
    #[inline]
    pub(crate) fn walk_key_net_or_value(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyNetOrValue, None);
        self.name_seen(Want::KeyNetOrValue, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `symbols`.
    #[inline]
    pub(crate) fn walk_key_net(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyNet, None);
        self.name_seen(Want::KeyNet, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `pkg_var_aliases`.
    #[inline]
    pub(crate) fn walk_key_pkg_var_alias(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyPkgVarAlias, None);
        self.name_seen(Want::KeyPkgVarAlias, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `iface_insts`.
    #[inline]
    pub(crate) fn walk_key_iface_inst(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyIfaceInst, None);
        self.name_seen(Want::KeyIfaceInst, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key`] over the hit set `genvar_decls`.
    #[inline]
    pub(crate) fn walk_key_genvar(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::KeyGenvar, None);
        self.name_seen(Want::KeyGenvar, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key_shadowed`] over the hit set `string_array_elems`.
    #[inline]
    pub(crate) fn walk_shadowed_string_array_elem(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::ShadowedStringArrayElem, None);
        self.name_seen(Want::ShadowedStringArrayElem, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key_shadowed`] over the hit set `fixed_string_dyn_key`.
    #[inline]
    pub(crate) fn walk_shadowed_fixed_string_dyn(&self, u: &Use<'_>) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::ShadowedFixedStringDyn, None);
        self.name_seen(Want::ShadowedFixedStringDyn, u, &ans);
        ans
    }

    /// [`Self::walk_scopes_key_from`] over the hit set `symbols ||` a refused clocking item's alias
    /// (`held.rs` `hit_clk_refused`).
    #[inline]
    pub(crate) fn walk_from_net_or_refused_clk(
        &self,
        prefix: &crate::ScopeRef,
        u: &Use<'_>,
    ) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::FromNetOrRefusedClk, Some(prefix));
        self.name_seen(Want::FromNetOrRefusedClk, u, &ans);
        ans
    }

    /// [`Self::scoped_key_at_or_above`] over the hit set `gen_singleton_labels`.
    #[inline]
    pub(crate) fn walk_above_gen_singleton_label(
        &self,
        prefix: &crate::ScopeRef,
        u: &Use<'_>,
    ) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::AboveGenSingletonLabel, Some(prefix));
        self.name_seen(Want::AboveGenSingletonLabel, u, &ans);
        ans
    }

    /// [`Self::scoped_key_at_or_above`] over the hit set `gen_loop_labels`.
    #[inline]
    pub(crate) fn walk_above_gen_loop_label(
        &self,
        prefix: &crate::ScopeRef,
        u: &Use<'_>,
    ) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::AboveGenLoopLabel, Some(prefix));
        self.name_seen(Want::AboveGenLoopLabel, u, &ans);
        ans
    }

    /// [`Self::scoped_key_at_or_above`] over the hit set `enum_label_types`.
    #[inline]
    pub(crate) fn walk_above_enum_label_type(
        &self,
        prefix: &crate::ScopeRef,
        u: &Use<'_>,
    ) -> Option<DeclKey> {
        let ans = self.resolve_use(u, Want::AboveEnumLabelType, Some(prefix));
        self.name_seen(Want::AboveEnumLabelType, u, &ans);
        ans
    }

    /// True iff `seg` is a GENERATE-block scope segment (`label[idx]`), as opposed
    /// to an instance-boundary segment (a plain identifier). Generate prefixes
    /// always carry the `[idx]` suffix, so a `[` unambiguously marks them.
    pub(super) fn is_gen_scope_segment(seg: &str) -> bool {
        seg.contains('[')
    }
}
