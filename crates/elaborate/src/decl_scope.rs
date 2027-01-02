//! IEEE 1800-2017 §13.4 / §26.3: a package routine's own TEXT — its return and
//! formal ranges, its formals' defaults, its body-local declaration ranges and the
//! constant calls in its body — names what its DECLARING package names, never what
//! the calling module binds under the same spelling.
//!
//! vita folds the text of a package's function where the call is (that of a function
//! of a module, an interface or a generate block is read where it is declared:
//! `in_function_text`, `at_header_text`, `with_function_scope`): the constant
//! interpreter folds a callee's header before it switches to the callee's package
//! (`eval_const_call`), and the frame reserve, the inline lane and the call-typing
//! sites fold it at the caller's prefix with the caller's constant-function table
//! live. A package routine `function automatic logic [f(2):0] h(...)` whose package `f` returns 3
//! was therefore 8 bits wide, not 4 (and printed `v=232`), from a module declaring its
//! own `f` returning 7 — iverilog and verilator print `v=8` (§2 🆕 AD).
//!
//! The WINDOW here is a FIRST PROBE, never a replacement scope: while it is armed
//! and its half of a split runs, a bare constant name first tries the declaring
//! package's binding (`$pkg$<pkg>.<name>`, kept live after `elaborate_package`; a
//! constant the package imports is bound there too, to the same value) and a bare
//! callee a FUNCTION the package itself declares (`pkg_owns(.., RtnKind::Func)`; a
//! function it only imports misses, see `decl_probe_fn`); a miss takes the pre-slice branch verbatim,
//! so a `$unit` copy or the caller's lenient free name still answers where it did. A
//! name the routine declares itself (formal, local, block-local, body enum label, its
//! own name) is never probed.
//!
//! CORRECTIONS ONLY. Each unit of routine text (a range bound, a default, a constant
//! call in a body being lowered) is folded twice: first with the window off and
//! nested arming suppressed — the pre-slice fold, exactly — and only when that
//! answered, again with the window on; the window's value replaces PRE's
//! (`win.or(pre)`). A unit PRE could not fold stays PRE's decline and diagnostic:
//! opening it would hand a value to consumers that inherit known silent defects
//! (🆕 AE's never-assigned 0, 🆕 AC's fallback sinks, the constant domain's OPEN
//! lines; ROADMAP §3.b `pkg-text-open`).
//!
//! Who is armed: only a routine its package DECLARES, as that kind of routine
//! (`pkg_owns`, the positive set: a function's text needs a declared function, a
//! task's a declared task). A module, generate, `$unit`, interface or class routine, and a routine
//! imported into another package, arms `Cleared` — explicitly, so a window an
//! enclosing fold opened never leaks into their text. Bodies run cleared: the
//! interpreter body keeps its own package rule (`const_call_pkg`). The window code
//! itself never writes `const_call_pkg`; a callee the probe answers runs its body
//! under the probe's tag — the package that declares the callee — because
//! `eval_const_call` writes every resolved callee's tag there, as for `p::f`.

use super::*;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

/// Which routine table a name is asked in. A package's functions and tasks are
/// separate tables (`pkg_funcs` / `pkg_tasks`) and separate ownership sets
/// (`pkg_own_funcs` / `pkg_own_tasks`); every ownership question names one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum RtnKind {
    Func,
    Task,
}

/// One owned routine whose text is being folded.
pub(crate) struct DeclWin {
    /// The declaring package.
    pub(crate) pkg: String,
    /// The routine's declared name.
    pub(crate) rtn: String,
    /// Function or task: which table holds its declaration.
    kind: RtnKind,
    /// The names the routine declares itself (`rtn_declared_names`), computed on the
    /// first probe hit. `None` = not found: every name counts as declared, so the
    /// probe never answers (fail-closed).
    declared: OnceCell<Option<Rc<BTreeSet<String>>>>,
}

impl DeclWin {
    pub(crate) fn declares(&self, el: &Elaborator<'_>, name: &str) -> bool {
        self.declared
            .get_or_init(|| {
                el.decl_names_of(&self.pkg, &self.rtn, self.kind)
                    .map(Rc::new)
            })
            .as_ref()
            .is_none_or(|s| s.contains(name))
    }
}

/// The windows of the owned routines, one per `(package, name, kind)`, so a routine's
/// declared-name set is computed once. Its map is private: a window is asked for by its key.
pub(crate) struct DeclWins(RefCell<BTreeMap<(String, String, RtnKind), Rc<DeclWin>>>);

impl DeclWins {
    /// No window yet.
    pub(crate) fn new() -> DeclWins {
        DeclWins(RefCell::new(BTreeMap::new()))
    }

    /// The window kept under `key`.
    fn win_of(&self, key: &(String, String, RtnKind)) -> Option<Rc<DeclWin>> {
        self.0.borrow().get(key).cloned()
    }

    /// Keeps `w` under `key`.
    fn win_keep(&self, key: (String, String, RtnKind), w: Rc<DeclWin>) {
        self.0.borrow_mut().insert(key, w);
    }
}

/// Whose text is being folded. Three states, because "no routine text" and "a
/// routine no package is known to declare" differ for the body lane: only the
/// former may arm a body window.
pub(crate) enum DeclArm {
    /// No routine text: an ordinary fold.
    Off,
    /// A non-owned routine's text, an interpreter body, or the PRE half of a split.
    Cleared,
    /// An owned routine's text.
    On(Rc<DeclWin>),
}

/// Which half of a split is running (`decl_split`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DeclPhase {
    /// No split is running.
    Idle,
    /// The PRE half: no window, nested arming suppressed.
    Pre,
    /// The window half: the probes answer.
    Win,
}

/// One package binding kept live after `elaborate_package` for the window's probe:
/// the six tables a bare constant walk reads, at one `$pkg$<pkg>.<name>` key, as the
/// package's own fold left them.
pub(crate) struct DeclKept {
    pub(crate) key: NewKey,
    pub(crate) value: Option<i64>,
    pub(crate) meta: Option<(u32, bool)>,
    pub(crate) real: Option<f64>,
    pub(crate) string: Option<String>,
    pub(crate) wide: Option<ir::ConstVal>,
    pub(crate) range: Option<DeclRange>,
}

/// What `decl_enter` displaced, for `decl_exit`. `prev: None` = the arming was
/// suppressed (PRE half), nothing to restore.
pub(crate) struct DeclSaved {
    prev: Option<DeclArm>,
    pushed: bool,
    reentered: bool,
}

impl Elaborator<'_> {
    /// Does package `pkg` itself DECLARE a `kind` routine named `rtn`? The one
    /// ownership predicate: the window, the callee probe, the body lane and
    /// `pkg_fn_own` all ask it.
    pub(crate) fn pkg_owns(&self, pkg: &str, rtn: &str, kind: RtnKind) -> bool {
        let own = match kind {
            RtnKind::Func => &self.pkg_own_funcs,
            RtnKind::Task => &self.pkg_own_tasks,
        };
        own.get(pkg).is_some_and(|s| s.contains(rtn))
    }

    /// The window for `kind` routine `rtn` filed under `pkg`, when `pkg` DECLARES it as
    /// that kind (`pkg_owns`). `None` for every other routine — module, generate,
    /// `$unit`, interface, class, and one imported into another package (filed under
    /// the importer, which does not declare it).
    pub(crate) fn decl_win(
        &self,
        pkg: Option<&str>,
        rtn: &str,
        kind: RtnKind,
    ) -> Option<Rc<DeclWin>> {
        let p = pkg?;
        if !self.pkg_owns(p, rtn, kind) {
            return None;
        }
        let key = (p.to_string(), rtn.to_string(), kind);
        if let Some(w) = self.decl_wins.win_of(&key) {
            return Some(w);
        }
        let w = Rc::new(DeclWin {
            pkg: key.0.clone(),
            rtn: key.1.clone(),
            kind,
            declared: OnceCell::new(),
        });
        self.decl_wins.win_keep(key, w.clone());
        Some(w)
    }

    /// The window of the function the constant interpreter is running, when its
    /// package declares it (`pkg_fn_own`) — the body-local declaration ranges' owner.
    pub(crate) fn decl_local_win(&self) -> Option<Rc<DeclWin>> {
        let pkg = self.pkg_fn_own()?;
        let f = self.const_call_fn.borrow().clone()?;
        self.decl_win(Some(&pkg), &f, RtnKind::Func)
    }

    fn decl_names_of(&self, pkg: &str, rtn: &str, kind: RtnKind) -> Option<BTreeSet<String>> {
        if kind == RtnKind::Func {
            let f = self.pkg_funcs.get(pkg)?.get(rtn)?;
            return Some(pkg_body_scope::rtn_declared_names(
                &f.ports,
                &f.body_decls,
                &f.body_enums,
                &f.body,
                Some(&f.name.name),
            ));
        }
        let t = self.pkg_tasks.get(pkg)?.get(rtn)?;
        Some(pkg_body_scope::rtn_declared_names(
            &t.ports,
            &t.body_decls,
            &t.body_enums,
            &t.body,
            None,
        ))
    }

    /// Arm `win` (`None` clears) around a unit of routine text; paired with
    /// [`Self::decl_exit`]. `hdr` marks the routine's HEADER (return range, formal
    /// ranges, defaults, and the reserve / inline twins of those): a header armed
    /// again while its own header is being folded in the window half is a cycle
    /// the window opened (`function [f(1):0] f` reached through the package's `f`),
    /// so the arming clears instead and flags the enclosing split to keep PRE.
    /// Suppressed in the PRE half, which must be the pre-slice fold exactly.
    pub(crate) fn decl_enter(&self, win: &Option<Rc<DeclWin>>, hdr: bool) -> DeclSaved {
        let phase = self.decl_phase.get();
        if phase == DeclPhase::Pre {
            return DeclSaved {
                prev: None,
                pushed: false,
                reentered: false,
            };
        }
        let mut reentered = false;
        let mut pushed = false;
        let new = match win {
            None => DeclArm::Cleared,
            Some(w) => {
                if hdr
                    && phase == DeclPhase::Win
                    && self
                        .decl_hdr
                        .borrow()
                        .iter()
                        .any(|h| h.pkg == w.pkg && h.rtn == w.rtn && h.kind == w.kind)
                {
                    self.decl_reentered.set(true);
                    reentered = true;
                    DeclArm::Cleared
                } else {
                    if hdr {
                        self.decl_hdr.borrow_mut().push(w.clone());
                        pushed = true;
                    }
                    DeclArm::On(w.clone())
                }
            }
        };
        let prev = std::mem::replace(&mut *self.decl_arm.borrow_mut(), new);
        DeclSaved {
            prev: Some(prev),
            pushed,
            reentered,
        }
    }

    pub(crate) fn decl_exit(&self, saved: DeclSaved) {
        if let Some(prev) = saved.prev {
            *self.decl_arm.borrow_mut() = prev;
            if saved.pushed {
                self.decl_hdr.borrow_mut().pop();
            }
        }
    }

    /// [`Self::decl_enter`] around `f` for an owned routine's header. `None` on a
    /// re-entry: the caller declines (the enclosing split then keeps PRE).
    pub(crate) fn with_decl_hdr<T>(
        &self,
        win: &Option<Rc<DeclWin>>,
        f: impl FnOnce(&Self) -> T,
    ) -> Option<T> {
        let saved = self.decl_enter(win, true);
        if saved.reentered {
            self.decl_exit(saved);
            return None;
        }
        let r = f(self);
        self.decl_exit(saved);
        Some(r)
    }

    /// Fold one unit of routine text twice — PRE, then (only if PRE answered) the
    /// window — and keep the window's answer where it has one (`win.or(pre)`).
    /// Unarmed, or inside a PRE half, it is `f()` once.
    pub(crate) fn decl_split<T>(&self, f: impl Fn() -> Option<T>) -> Option<T> {
        let phase = self.decl_phase.get();
        if phase == DeclPhase::Pre || !matches!(*self.decl_arm.borrow(), DeclArm::On(_)) {
            return f();
        }
        let win = std::mem::replace(&mut *self.decl_arm.borrow_mut(), DeclArm::Cleared);
        self.decl_phase.set(DeclPhase::Pre);
        let pre = f();
        *self.decl_arm.borrow_mut() = win;
        let Some(pre) = pre else {
            self.decl_phase.set(phase);
            return None;
        };
        self.decl_phase.set(DeclPhase::Win);
        let w = f();
        self.decl_phase.set(phase);
        let reentered = self.decl_reentered.get();
        if phase == DeclPhase::Idle {
            self.decl_reentered.set(false);
        }
        match w {
            Some(v) if !reentered => Some(v),
            _ => Some(pre),
        }
    }

    /// The window package's OWN function for bare callee `f`, tagged with that package,
    /// while the window half runs; `const_fn_def` asks it before its pre-slice branches.
    ///
    /// Only a FUNCTION the package DECLARES answers (`pkg_owns(.., RtnKind::Func)`; a
    /// task of that name does not make an imported function its own). `pkg_funcs[pkg]`
    /// also holds every function the package imports (`elaborate_package`'s import arm
    /// files them there), and the tag returned here is what `eval_const_call` writes
    /// into `const_call_pkg` for the callee's body — so an imported `r::g` answered
    /// from here ran its body under the IMPORTER's constants (§4.5.589 review round 1:
    /// `K` read the importer's 3 where both oracles read `r`'s 8). An imported callee
    /// misses and keeps the pre-slice resolution; binding it to its origin package
    /// needs that origin recorded at the import (ROADMAP §2 "Scoping").
    pub(crate) fn decl_probe_fn(&self, f: &str) -> Option<(&ast::FunctionDef, Option<String>)> {
        if self.decl_phase.get() != DeclPhase::Win {
            return None;
        }
        let arm = self.decl_arm.borrow();
        let DeclArm::On(w) = &*arm else {
            return None;
        };
        if !self.pkg_owns(&w.pkg, f, RtnKind::Func) {
            return None;
        }
        let def = self.pkg_funcs.get(&w.pkg)?.get(f)?;
        Some((def, Some(w.pkg.clone())))
    }

    /// The body lane: a top-level constant call (not inside the interpreter, no
    /// routine text armed, no split running) made while an owned package routine's
    /// BODY is being lowered folds as a unit of that routine's text.
    pub(crate) fn decl_body_win(&self) -> Option<Rc<DeclWin>> {
        if self.decl_phase.get() != DeclPhase::Idle
            || !matches!(*self.decl_arm.borrow(), DeclArm::Off)
            || self.const_call_fn.borrow().is_some()
        {
            return None;
        }
        let sc = self.cur_rtn_pkg.last().filter(|s| s.owned)?;
        Some(Rc::new(DeclWin {
            pkg: sc.pkg.clone(),
            rtn: sc.rtn.clone(),
            kind: sc.kind,
            declared: OnceCell::from(Some(sc.declared.clone())),
        }))
    }

    /// Snapshot, before `elaborate_package` unwinds them, the bindings its fold made
    /// under the current scope (`$pkg$<pkg>`): every key the fold saved for restore.
    pub(crate) fn decl_keep_snapshot(&self, keys: Vec<&NewKey>) -> Vec<DeclKept> {
        self.lex
            .keys_under_cur(keys)
            .into_iter()
            .map(|k| DeclKept {
                key: k.clone(),
                value: self.params.get_new(k).copied(),
                meta: self.param_meta.get_new(k).copied(),
                real: self.real_param_val.get_new(k).copied(),
                string: self.str_param_raw.get_new(k).cloned(),
                wide: self.wide_param_bits.get_new(k).cloned(),
                range: self.param_range.get_new(k).copied(),
            })
            .collect()
    }

    /// Run `f`, a reading of the header of the routine filed under `key` (a formal's range or its
    /// default), where the routine is declared ([`Self::with_function_scope`]). The formals of the
    /// routine the call stands in and the iterator of a `with` clause around the call are bound then:
    /// they are no names of the routine.
    pub(crate) fn at_header_text<R>(&mut self, key: &RtnKey, f: impl FnOnce(&mut Self) -> R) -> R {
        let iter = std::mem::replace(&mut self.array_iter, lexscope::IterName::fr_none());
        let r = self.without_formals(|s| s.with_function_scope(key, f));
        self.array_iter = iter;
        r
    }

    /// Run `f`, a reading of the text of the constant function `func` (its result's range, its formals',
    /// its body), filed under package `pkg`: a name in it is looked up in the instance that declares the
    /// function (23.9). For a package's or a `$unit`'s function: at the current scope.
    /// `f` is given where the text around the call looks its names up, for the call's arguments
    /// ([`Self::in_text_at`]).
    pub(crate) fn in_function_text<R>(
        &self,
        func: &ast::FunctionDef,
        pkg: Option<&str>,
        f: impl FnOnce(&Self, &Option<ScopeRef>) -> R,
    ) -> R {
        let at = match pkg {
            Some(_) => None,
            None => self.instance_of_function(func),
        };
        let outer = self.const_text_at.borrow().clone();
        self.in_text_at(&at, |s| f(s, &outer))
    }

    /// Run `f` with names looked up at `at`: an argument of a call, in the middle of the callee's text.
    pub(crate) fn in_text_at<R>(&self, at: &Option<ScopeRef>, f: impl FnOnce(&Self) -> R) -> R {
        let inner = self.const_text_at.replace(at.clone());
        let r = f(self);
        self.const_text_at.replace(inner);
        r
    }

    /// A call's declared return `(width, signed)`, its return range folded as the
    /// callee's header text (`pkg` = the package `const_fn_def` filed it under).
    pub(crate) fn const_fn_ret_wsign_in(
        &self,
        f: &ast::FunctionDef,
        pkg: Option<&str>,
    ) -> Option<(u32, bool)> {
        let win = self.decl_win(pkg, &f.name.name, RtnKind::Func);
        let saved = self.decl_enter(&win, true);
        // A result type with no range names nothing: there is no scope to read it at.
        let r = match f.dtype.range {
            None => self.const_fn_ret_wsign(f),
            Some(_) => self.in_function_text(f, pkg, |s, _| s.const_fn_ret_wsign(f)),
        };
        self.decl_exit(saved);
        r
    }
}
