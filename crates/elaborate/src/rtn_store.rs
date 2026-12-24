//! The storage of the static routines vita lowers INTO their callers: a static task's, and a
//! static void function's.
//!
//! IEEE 1800-2017 13.3.2: "All variables of a static task shall be static in that there shall be a
//! single variable corresponding to each declared local variable in a module instance, regardless
//! of the number of concurrent activations of the task. However, static tasks in different instances
//! of a module shall have separate storage from each other." The formals are variables of the task
//! too (13.3.2: "Variables declared in static tasks, including input, output, and inout type
//! arguments, shall retain their values between invocations").
//!
//! The body is lowered once per call, but the variables are not: they live in one record per HOME
//! ([`lexscope::RtnHome`]: the instance, the generate block, the package or the compilation unit
//! that declares the routine). The first call that is lowered makes the nets, in the scope that
//! declares the routine: a range and an initial value are the declaration's text, not the call's.
//! Every later call finds them here, whatever scope it stands in, and binds the local's name to the
//! recorded net. The body's names are looked up in the home too ([`Elaborator::with_task_scope`]),
//! but for a package's or a compilation unit's routine: there the lookup stays where the call stands.

use super::*;
use crate::lexscope::{FormalVar, RtnHome};

/// A formal of a static task: its net, and the variable its name means in the body.
pub(crate) type TaskFormal = (u32, FormalVar);

/// The nets of one static routine in one home.
#[derive(Default)]
pub(crate) struct RtnStore {
    /// One net per formal, in port order ; `None` until the first call is lowered.
    formals: Option<Vec<TaskFormal>>,
    /// The net of each static local, by its declaration, with its key under the scope that declares
    /// the routine: the name a wave shows (a calling scope's key is another name of the same net).
    locals: BTreeMap<LocalDecl, (u32, lexscope::AtKey)>,
    /// A package's or a compilation unit's routine that is lowered as a FRAME: the FuncId of its
    /// one frame.
    fid: Option<u32>,
}

/// A local's declaration: the offset of its name in the source, and the name (the parser may split
/// one declaration into several nets) as the source spells it: `respell.rs` gives the local another
/// spelling in each module's copy of a `$unit` routine, and the copies are one routine.
///
/// Not the scope text of its block: whether a block gets a `$blk$` segment of its own depends on
/// the names of the module that is being lowered, so two importers of one package can differ.
type LocalDecl = (u32, String);

fn decl_of(name: &ast::Ident) -> LocalDecl {
    let source = respell::source_name(&name.name);
    (name.span.lo, source.to_string())
}

/// Static locals with an initializer whose nets were just made: the initializers run once, before
/// any process starts ([`Elaborator::flush_static_inits`]).
pub(crate) struct StaticInits {
    home: RtnHome,
    rtn: RtnKey,
    decls: Vec<(Vec<String>, ast::NetVarDecl)>,
}

/// Is this declaration of a static routine's body one of the routine's static variables ? Not one
/// declared `automatic` (13.3.1: such an item is allocated per call), nor a loop variable (12.7.1,
/// 12.7.3: automatic by default ; the parser declares one under a name of its own).
pub(crate) fn is_static_item(d: &ast::NetVarDecl) -> bool {
    d.lifetime != Some(true)
        && !d
            .names
            .iter()
            .any(|n| n.name.name.starts_with("__forvar_") || n.name.name.starts_with("__foreach_"))
}

/// Has this declaration work to do before any process starts: an initializer, or the elements of a
/// fixed `string` array.
fn has_static_init(d: &ast::NetVarDecl) -> bool {
    d.names.iter().any(|n| {
        n.init.is_some()
            || (matches!(d.dtype.net(), ast::NetVarKind::String) && !n.unpacked.is_empty())
    })
}

impl Elaborator<'_> {
    /// The nets of the formals of `home`'s static task, filed under `tname`: made by the first call
    /// that is lowered.
    pub(crate) fn static_task_formals(
        &mut self,
        home: &RtnHome,
        tname: &RtnKey,
        task: &ast::TaskDef,
    ) -> Vec<TaskFormal> {
        let home = home.of_formals();
        if let Some(v) = self.rtn_stores.get(&home).and_then(|s| s.formals.clone()) {
            return v;
        }
        let v = self.with_home_scope(tname, |s| s.mint_task_formals(tname, task));
        self.rtn_stores.entry(home).or_default().formals = Some(v.clone());
        v
    }

    /// Run `f` in the scope that declares the static task filed under `key`: the instance, or the
    /// generate block in it, with its genvars. A package's or a `$unit`'s task is declared in none ;
    /// `f` then runs at the top of the instance, where its free names were asked for
    /// (`Meaning`, lexscope/rtn.rs). No enclosing routine's formal is visible.
    fn with_home_scope<R>(&mut self, key: &RtnKey, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = self.lex.swap_to_mark(lexscope::Mark::Inst);
        let r = self.without_formals(|s| s.with_rtn_decl_scope(key, f));
        self.lex.scope_restore(saved);
        r
    }

    /// Run `f` with no formal of an inlined routine bound.
    pub(crate) fn without_formals<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let ins = std::mem::replace(&mut self.subst, lexscope::NameStack::fr_new());
        let outs = std::mem::replace(&mut self.out_subst, lexscope::NameStack::fr_new());
        let dyns = std::mem::replace(&mut self.dyn_subst, lexscope::NameStack::fr_new());
        let strs = std::mem::replace(&mut self.formal_str, lexscope::NameStack::fr_new());
        let body = self.body_formals.take();
        let r = f(self);
        self.subst = ins;
        self.out_subst = outs;
        self.dyn_subst = dyns;
        self.formal_str = strs;
        self.body_formals = body;
        r
    }

    /// Run `f`, the lowering of a part of `task`'s text outside a call (a range or an initial value of
    /// its locals), with the task's formals as the names they are in its body.
    fn with_static_formals<R>(
        &mut self,
        task: &ast::TaskDef,
        formals: &[TaskFormal],
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let subst_base = self.subst.fr_depth();
        let out_base = self.out_subst.fr_depth();
        let mut names = Vec::with_capacity(formals.len());
        for (p, (net, v)) in task.ports.iter().zip(formals) {
            let net = *net;
            if matches!(p.dir, ast::PortDir::Input) {
                let rd = self.push_expr(ir::Expr::Signal { net, word: None });
                self.subst.fr_bind(p.name.name.clone(), rd);
            } else {
                self.out_subst.fr_bind(p.name.name.clone(), net);
            }
            names.push((p.name.name.clone(), v.clone()));
        }
        let r = self.with_body_formals(names, true, f);
        self.subst.fr_unwind(subst_base);
        self.out_subst.fr_unwind(out_base);
        r
    }

    /// One formal-width net per formal, in the current scope. The net's `init` (X for 4-state, 0 for
    /// 2-state) is the value before the first call. A 2-state net is registered for the X/Z to 0
    /// coercion.
    fn mint_task_formals(&mut self, tname: &RtnKey, task: &ast::TaskDef) -> Vec<TaskFormal> {
        let mut v = Vec::with_capacity(task.ports.len());
        // §4.5.589: the formals' ranges are the task's own text.
        let hdr_win = self.decl_win(
            self.rtn_key_pkg(tname).as_deref(),
            &task.name.name,
            decl_scope::RtnKind::Task,
        );
        for p in &task.ports {
            let kind = self.shape_kind(
                p.dtype.port().unwrap_or(ast::NetVarKind::Reg),
                &p.shape_param,
            );
            let armed = self.decl_enter(&hdr_win, true);
            let (w, msb, lsb, signed) = self.range_to_dims(
                self.shape_kind(kind, &p.shape_param),
                p.dtype.range.as_ref(),
                self.shape_signed(p.dtype.signed, &p.shape_param),
            );
            self.decl_exit(armed);
            let local = self.nets.len() as u32;
            let lname = lexscope::taskarg_net_name(tname, &p.name.name, local);
            self.add_net_decl(
                &lname,
                &Decl::with(p.name.id, &lname, MintClass::Decl),
                ir::NetVar {
                    // `frame_local_net_kind`, not `map_net_kind_or_wire`: a `string` formal needs
                    // a real heap-backed `NetKind::String` slot here. The FRAME path can leave it
                    // a 1-bit Wire because it has a `FuncMeta` and the engine reads the
                    // `str_params` mask to know the slot holds a handle — an inlined task has no
                    // `FuncMeta`, so nothing would carry that fact and the copy-in truncated the
                    // actual to one bit. Every non-string kind maps identically.
                    kind: frame_local_net_kind(kind),
                    width: w,
                    msb,
                    lsb,
                    signed,
                    array_len: 1,
                    dir: ir::PortDir::Internal,
                    init: default_init(kind, w),
                },
            );
            if net_kind_is_two_state(kind) {
                self.intro_kind.insert(local, kind);
            }
            v.push((local, self.formal_var(local, &lname)));
        }
        v
    }
}

impl Elaborator<'_> {
    /// Has an earlier call from the current scope bound every static local of `d` here ?
    pub(crate) fn home_locals_are_bound(&self, d: &ast::NetVarDecl) -> bool {
        let bound =
            (d.names.iter()).all(|n| self.symbols.contains_at(&self.lex.at_cur(&n.name.name)));
        if bound {
            for n in &d.names {
                self.frame_coalesce(&Decl::of(&n.name));
            }
        }
        bound
    }

    /// Bind the static locals of `d`, declared under the `$blk$` segments `segs`, in the current
    /// scope to their nets in `home`.
    pub(crate) fn bind_home_locals(
        &mut self,
        home: &RtnHome,
        segs: &[String],
        d: &ast::NetVarDecl,
    ) {
        self.with_scope_chain(segs, |s| {
            for n in &d.names {
                if s.symbols.contains_at(&s.lex.at_cur(&n.name.name)) {
                    s.frame_coalesce(&Decl::of(&n.name));
                    continue;
                }
                let net = s
                    .rtn_stores
                    .get(home)
                    .and_then(|r| r.locals.get(&decl_of(&n.name)));
                if let Some(&(net, _)) = net {
                    let key = s.mint_key(&Decl::alias(&n.name.name));
                    s.symbols.insert_new(key, net);
                }
            }
        });
    }

    /// Make the nets of the static locals `decls` of `home`'s task, each with its block's segments,
    /// in the scope that declares the task: none for a local that has its net. Their initializers
    /// wait for the end of the instance.
    pub(crate) fn make_home_locals(
        &mut self,
        home: &RtnHome,
        tname: &RtnKey,
        task: &ast::TaskDef,
        decls: &[(Vec<String>, &ast::NetVarDecl)],
    ) {
        let have = |s: &Self, d: &ast::NetVarDecl| {
            s.rtn_stores.get(home).is_some_and(|r| {
                d.names
                    .iter()
                    .all(|n| r.locals.contains_key(&decl_of(&n.name)))
            })
        };
        let new: Vec<_> = decls
            .iter()
            .filter(|(_, d)| !have(self, d))
            .cloned()
            .collect();
        if new.is_empty() {
            return;
        }
        // The ranges are the task's own text (the formals' twin in `mint_task_formals`).
        let win = self.decl_win(
            self.rtn_key_pkg(tname).as_deref(),
            &task.name.name,
            decl_scope::RtnKind::Task,
        );
        let formals = self.static_task_formals(home, tname, task);
        self.with_home_scope(tname, |s| {
            let labels = s.push_body_enum_labels(&task.body_enums, &task.body);
            s.with_itask_scope(tname, |s| {
                s.with_static_formals(task, &formals, |s| {
                    for (segs, d) in &new {
                        s.with_scope_chain(segs, |s| {
                            let armed = s.decl_enter(&win, true);
                            s.hoist_one_inline_local(d);
                            s.decl_exit(armed);
                            for n in &d.names {
                                let key = s.lex.at_cur(&n.name.name);
                                if let Some(&net) = s.symbols.get_at(&key) {
                                    let r = s.rtn_stores.entry(home.clone()).or_default();
                                    r.locals.insert(decl_of(&n.name), (net, key));
                                }
                            }
                        });
                    }
                });
            });
            s.restore_params(labels.0);
            s.restore_param_meta(labels.1);
        });
        let decls: Vec<_> = new
            .into_iter()
            .filter(|(_, d)| has_static_init(d))
            .map(|(segs, d)| (segs, d.clone()))
            .collect();
        if !decls.is_empty() {
            self.static_inits.push(StaticInits {
                home: home.clone(),
                rtn: tname.clone(),
                decls,
            });
        }
    }

    /// Each static local's net with its key under the scope that declares the routine.
    pub(crate) fn home_local_keys(&self) -> impl Iterator<Item = (u32, &lexscope::AtKey)> {
        self.rtn_stores
            .values()
            .flat_map(|s| s.locals.values().map(|(net, key)| (*net, key)))
    }

    /// The offsets of the names that are static locals among a body's declarations.
    pub(crate) fn static_decl_offsets(
        decls: &[(Vec<ast::Span>, ast::NetVarDecl)],
    ) -> BTreeSet<u32> {
        decls
            .iter()
            .filter(|(_, d)| is_static_item(d))
            .flat_map(|(_, d)| d.names.iter().map(|n| n.name.span.lo))
            .collect()
    }

    /// Lower the static locals' initializers recorded since `from`, one synthesized process per
    /// declaring block: each runs once, before any process starts (6.21). Called when the current
    /// instance's own processes are lowered, with its tables still in place.
    pub(crate) fn flush_static_inits(&mut self, from: usize) {
        for si in self.static_inits.split_off(from) {
            self.lower_static_inits(si);
        }
    }

    fn lower_static_inits(&mut self, si: StaticInits) {
        let Some(task) = self.task_table.get(&si.rtn).map(|e| e.filed().clone()) else {
            self.static_inits.push(si); // told by `assert_static_inits_drained`
            return;
        };
        let home = si.home.clone();
        let rtn = si.rtn.clone();
        let formals = self.static_task_formals(&home, &rtn, &task);
        self.with_home_scope(&rtn, |s| {
            s.lower_static_inits_here(si, &home, &task, &formals)
        });
    }

    fn lower_static_inits_here(
        &mut self,
        si: StaticInits,
        home: &RtnHome,
        task: &ast::TaskDef,
        formals: &[TaskFormal],
    ) {
        // The instance that is ending may count in another unit than the call that made the variables.
        let outer_unit = (self.cur_time_mult, self.cur_prec_mult);
        self.count_as_home(home);
        let (saved_labels, saved_meta) = self.push_body_enum_labels(&task.body_enums, &task.body);
        let pushed_pkg = self.rtn_key_pkg(&si.rtn);
        if let Some(pk) = pushed_pkg.clone() {
            let declared = pkg_body_scope::rtn_declared_names(
                &task.ports,
                &task.body_decls,
                &task.body_enums,
                &task.body,
                None,
            );
            self.push_rtn_pkg_scope(pk, &task.name.name, decl_scope::RtnKind::Task, declared);
        }
        let outer = std::mem::take(&mut self.pending_var_inits);
        self.with_itask_scope(&si.rtn, |s| {
            s.with_static_formals(task, formals, |s| {
                for (segs, d) in &si.decls {
                    s.with_scope_chain(segs, |s| {
                        s.pending_var_inits = s.static_init_pairs(d);
                        s.flush_static_init_process(home);
                    });
                }
            });
        });
        self.pending_var_inits = outer;
        if pushed_pkg.is_some() {
            self.pop_rtn_pkg_scope();
        }
        self.restore_params(saved_labels);
        self.restore_param_meta(saved_meta);
        self.restore_unit(outer_unit);
    }

    /// Every static local's initializer has its process (the end of the elaboration): one that is
    /// left would be a variable without its initial value.
    pub(crate) fn assert_static_inits_drained(&mut self) {
        if let Some(si) = self.static_inits.first() {
            let m = format!(
                "the static locals of `{}` were not initialized (an internal error)",
                scope_out(lexscope::rtn_show(&si.rtn))
            );
            self.error(MsgCode::ElabUnsupported, &m);
        }
    }

    /// The writes of one static declaration's initializers, a fixed `string` array's length first.
    fn static_init_pairs(&self, d: &ast::NetVarDecl) -> Vec<(ast::Lvalue, ast::Expr)> {
        let mut out = Vec::new();
        for n in &d.names {
            let span = n.name.span;
            let lhs = ast::Lvalue::Ident(ast::HierPath {
                segments: vec![n.name.clone()],
                span,
            });
            if let Some(count) = self
                .lookup_net_scoped(&crate::lexscope::Use::of(&n.name))
                .and_then(|net| self.fixed_string_dyn_geom(net))
                .map(|g| g.elem_count())
            {
                let size = ast::Expr {
                    kind: ast::ExprKind::IntLit {
                        kind: ast::IntLitKind::Decimal,
                        raw: count.to_string(),
                        origin: LitOrigin::Elab,
                    },
                    span,
                };
                out.push((
                    lhs.clone(),
                    ast::Expr {
                        kind: ast::ExprKind::New {
                            size: Box::new(size),
                            src: None,
                        },
                        span,
                    },
                ));
            }
            if let Some(init) = &n.init {
                out.push((lhs, init.clone()));
            }
        }
        out
    }

    /// The process of the pending writes, ranked where `home`'s own variables stand: after an
    /// instance's variables, or with the packages, which come before every instance.
    fn flush_static_init_process(&mut self, home: &RtnHome) {
        if !home.outside_instances() {
            self.flush_ranked(Self::RANK_MOD_BLOCK_LOCAL);
            return;
        }
        if self.pending_var_inits.is_empty() {
            return;
        }
        let pid = self.processes.len() as u32;
        self.flush_pending_var_inits();
        self.init_ranks
            .insert(pid, vec![Self::RANK_PACKAGE, Self::RANK_PKG_ROUTINES + pid]);
    }
}

/// The static routines that are lowered as frames. A frame holds its routine's variables, and a
/// module, an interface and a program lower their own routines once per instance: that is one
/// storage per instance already. A package's routine (13.4.2, 26.2) and a `$unit` one are lowered
/// where they are called, so every calling scope must take the one frame.
impl Elaborator<'_> {
    /// The frame an earlier scope made for the static routine whose home is `home`, if the home's
    /// routines have one storage for the design.
    fn home_frame(&self, home: &RtnHome) -> Option<u32> {
        if !home.outside_instances() {
            return None;
        }
        self.rtn_stores.get(home)?.fid
    }

    /// `fid` was reserved for the static routine whose home is `home`: later scopes take it.
    pub(crate) fn keep_home_frame(&mut self, home: Option<RtnHome>, fid: u32) {
        let Some(home) = home.filter(RtnHome::outside_instances) else {
            return;
        };
        self.rtn_stores
            .entry(home)
            .or_default()
            .fid
            .get_or_insert(fid);
    }

    /// The static function filed under `name` has its frame: this scope's calls take it.
    pub(crate) fn adopt_home_func(&mut self, name: &RtnKey, func: &ast::FunctionDef) -> bool {
        if func.automatic {
            return false;
        }
        let Some(fid) = self.func_home(name).and_then(|h| self.home_frame(&h)) else {
            return false;
        };
        self.frame_idx.insert(name.clone(), fid);
        self.note_hier_func(name, func, fid);
        true
    }

    /// [`Self::adopt_home_func`] for a static task (or void function).
    pub(crate) fn adopt_home_task(&mut self, name: &RtnKey, task: &ast::TaskDef) -> bool {
        if task.automatic {
            return false;
        }
        let Some(fid) = self.task_frame_home(name).and_then(|h| self.home_frame(&h)) else {
            return false;
        };
        self.task_frame_idx.insert(name.clone(), fid);
        self.note_hier_task(name, task, fid);
        true
    }
}
