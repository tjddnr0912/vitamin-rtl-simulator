//! The block declarations of one body (§5.2 Q-LEXWALK): every `begin … end` / `fork … join` of
//! a process or subroutine body (a carrier, with its parent carrier) and every `NetVarDecl` it
//! declares, borrowed from the parsed tree, in visit order.
//!
//! One reader is in every build: `free_names`, for the routines that several scopes share
//! (`rtn_store.rs`). The record is read otherwise in a debug build only, from two places. The certifies of
//! `block_local/certify.rs`: each of the four lexical collectors (`collect_block_local_decls_spanned`,
//! `gather_nested_block_locals`, `gather_auto_block_locals`, `decl_scopes`) is a view of it
//! (`agrees_*`), and a derive-serde traversal of the same body counts the same declarations and
//! carriers (`agrees_total`). And the record side of the B1a dual hooks (`Elaborator::dual_seen`,
//! whose release build evaluates neither closure): its answers `guard_pre`, `guard_root`,
//! `guard_stmts` and `flat_exact_*` read the name index the record holds (`index: NameIndex`,
//! filled by `index_names` at the end of each root constructor), `declares_stmts_k01` its rows
//! (`names`). Those two hold no lowering decision.
//!
//! THE DESCENT is its own: one `match` over every `ast::Stmt` variant with every field named and
//! no rest pattern, entering every statement-typed field in field order — the assertion action
//! blocks and the `for` header's init / step included, which `for_each_nested_stmt` does not
//! enter. A carrier reached through one of those six places, or below one, is not `in_descent`.
//!
//! §5.2 Q-SCOPEBIND B1-0 (the use side): the descent enters every field of every type that can
//! hold an identifier, below a root — a process (`of_proc`), a routine definition (`of_function`,
//! `of_task`) or a bare body (`of`) — and rows
//!   USES — every struct `Ident` at a position that holds an `Ident` or a `HierPath` (a path's
//!     segments one row each, with the segment's index and count), with its innermost carrier
//!     and its POSITION (`hdl_ast::walk::IdentPos`) ;
//!   DECLARED NAMES — every declared-name and label leaf, with its KIND (`hdl_ast::walk::NameKind`),
//!     its carrier, its position and `in_descent` ; and the implicit `item` of a `with` clause that
//!     names no iterator (IEEE 1800-2017 7.12), a row with no leaf.
//! A carrier of the use side is a `begin … end`, a `fork … join`, a concurrent assertion (Sva), an
//! array method's `with` expression (With: its iterator, its `with` expression and that
//! expression's children ; the receiver and the method name row under the carrier outside it, 7.12)
//! or a routine definition (Body). An expression is entered
//! by `Expr::for_each_child` and its own name leaves by `Expr::for_each_name_leaf` (hdl-ast's
//! walk.rs, the one place that knows an `ExprKind`'s fields) ; a `DataType`, whose fields are
//! private to hdl-ast, by `walk::data_type_parts` alone. The use side is read by C-USES and
//! C-KINDS (a derive-serde count of the same root) and C-RTN (`rtn_declared_names`). The four
//! views and `agrees_total` read the Block / Fork carriers and their declarations as before.

use hdl_ast as ast;
use hdl_ast::walk::{IdentPos, NameKind, NameLeaf};
use std::collections::{BTreeMap, BTreeSet};

/// The block declarations of one body: its carriers and their declaration rows, in visit order ;
/// and its use-side rows (§5.2 Q-SCOPEBIND B1-0).
pub(crate) struct BodyDecls<'a> {
    carriers: Vec<Carrier<'a>>,
    decls: Vec<DeclRow<'a>>,
    /// the use side's carriers: Block, Fork, Sva, With, Body
    ucarriers: Vec<UCarrier>,
    uses: Vec<UseRow<'a>>,
    names: Vec<NameRow<'a>>,
    /// E06 (§5.2 Q-SCOPEBIND B1a): the declared names by carrier and by spelling, built once by each
    /// root constructor
    index: NameIndex<'a>,
}

/// One `begin … end` (`fork == false`) or `fork … join` of the body.
struct Carrier<'a> {
    node: &'a ast::Stmt,
    fork: bool,
    decls: &'a [ast::NetVarDecl],
    stmts: &'a [ast::Stmt],
    parent: Option<CarrierIx>,
    /// reached by `for_each_nested_stmt`'s descent: not under a `for` header's init / step or an
    /// assertion's action block
    in_descent: bool,
}

/// One declaration of a carrier ; its declarators are `decl.names`.
struct DeclRow<'a> {
    decl: &'a ast::NetVarDecl,
    carrier: CarrierIx,
}

/// A carrier's visit ordinal.
#[derive(Clone)]
struct CarrierIx(u32);

/// A chain key: (fork, lo, hi) per carrier, root first.
type ChainKey = Vec<(bool, u32, u32)>;

/// The form of a use-side carrier (the CARRIER RULE).
enum Form {
    Block,
    Fork,
    Sva,
    With,
    Body,
}

impl Form {
    fn as_word(&self) -> &'static str {
        match self {
            Form::Block => "Block",
            Form::Fork => "Fork",
            Form::Sva => "Sva",
            Form::With => "With",
            Form::Body => "Body",
        }
    }
}

/// A use-side carrier: its form, its node's span and its parent.
struct UCarrier {
    form: Form,
    lo: u32,
    hi: u32,
    parent: Option<u32>,
}

/// One struct `Ident` at a position: its innermost carrier, its position, and (index, count)
/// for a segment of a `HierPath` holder.
struct UseRow<'a> {
    leaf: &'a ast::Ident,
    at: Option<u32>,
    pos: IdentPos,
    seg: Option<(u32, u32)>,
    slot: Slot,
}

/// One declared name: its kind, its leaf and position (none for the implicit `item`), its
/// carrier and `in_descent`.
struct NameRow<'a> {
    kind: NameKind,
    leaf: Option<(&'a ast::Ident, IdentPos)>,
    at: Option<u32>,
    in_descent: bool,
}

/// Where the descent is: the shipped carrier parent, the use-side carrier, `in_descent`.
#[derive(Clone)]
struct Cx {
    parent: Option<CarrierIx>,
    up: Option<u32>,
    live: bool,
    slot: Slot,
}

impl<'a> BodyDecls<'a> {
    fn empty() -> BodyDecls<'a> {
        BodyDecls {
            carriers: Vec::new(),
            decls: Vec::new(),
            ucarriers: Vec::new(),
            uses: Vec::new(),
            names: Vec::new(),
            index: NameIndex::new(),
        }
    }

    /// The record of `body` (a `ProceduralBlock`'s, `FunctionDef`'s or `TaskDef`'s `body`).
    pub(crate) fn of(body: &'a ast::Stmt) -> BodyDecls<'a> {
        let mut r = BodyDecls::empty();
        r.descend(body, Self::top());
        r.index_names();
        r
    }

    /// The record of a process, its sensitivity included (R-PROC).
    pub(crate) fn of_proc(p: &'a ast::ProceduralBlock) -> BodyDecls<'a> {
        let mut r = BodyDecls::empty();
        let ast::ProceduralBlock {
            kind: _,
            sensitivity,
            body,
            span: _,
        } = p;
        if let Some(sn) = sensitivity {
            r.sensitivity(sn, &Self::top());
        }
        r.descend(body, Self::top());
        r.index_names();
        r
    }

    /// The record of a function definition, its header included (R-RTN).
    pub(crate) fn of_function(d: &'a ast::FunctionDef) -> BodyDecls<'a> {
        let mut r = BodyDecls::empty();
        let ast::FunctionDef {
            automatic: _,
            dtype,
            ret_packed,
            ret_type: _,
            ret_two_state: _,
            ret_string: _,
            name,
            ports,
            body_decls,
            body_enums,
            body,
            span,
        } = d;
        let cx = r.open_body(*span);
        r.data_type(dtype, &cx);
        for rg in ret_packed {
            r.range(rg, &cx);
        }
        r.name_row(NameKind::FunctionName, name, IdentPos::FunctionDefName, &cx);
        r.routine_parts(ports, body_decls, body_enums, &cx);
        r.descend(body, cx);
        r.index_names();
        r
    }

    /// The record of a task definition, its header included (R-RTN).
    pub(crate) fn of_task(d: &'a ast::TaskDef) -> BodyDecls<'a> {
        let mut r = BodyDecls::empty();
        let ast::TaskDef {
            automatic: _,
            name,
            ports,
            body_decls,
            body_enums,
            body,
            span,
            is_void_fn: _,
        } = d;
        let cx = r.open_body(*span);
        r.name_row(NameKind::TaskName, name, IdentPos::TaskDefName, &cx);
        r.routine_parts(ports, body_decls, body_enums, &cx);
        r.descend(body, cx);
        r.index_names();
        r
    }

    /// The record of one declaring block given by its parts (plan pass 3, RULE-ROW: B01Hoist's asker
    /// reads the block's statements AND its sibling declarations' initializers, X01 ; its frame holds
    /// `decls`, `stmts` and the block's span, not the statement): one Block carrier at the root, its
    /// declaration rows, their initializers and the statements under it.
    pub(crate) fn of_block_parts(
        decls: &'a [ast::NetVarDecl],
        stmts: &'a [ast::Stmt],
        span: ast::Span,
    ) -> BodyDecls<'a> {
        let mut r = BodyDecls::empty();
        let up = r.open_use_carrier(Form::Block, span, &Self::top());
        let cx = Cx {
            parent: None,
            up: Some(up),
            live: true,
            slot: Slot::Body,
        };
        for d in decls {
            r.net_var_decl(d, NameKind::DeclStmt, &cx);
        }
        for st in stmts {
            r.descend(st, cx.clone());
        }
        r.index_names();
        r
    }

    fn top() -> Cx {
        Cx {
            parent: None,
            up: None,
            live: true,
            slot: Slot::Body,
        }
    }

    fn open_body(&mut self, span: ast::Span) -> Cx {
        let up = self.open_use_carrier(Form::Body, span, &Self::top());
        Cx {
            parent: None,
            up: Some(up),
            live: true,
            slot: Slot::Body,
        }
    }

    /// A use-side carrier opens under `cx`.
    fn open_use_carrier(&mut self, form: Form, span: ast::Span, cx: &Cx) -> u32 {
        let ix = u32::try_from(self.ucarriers.len()).expect("carrier count fits u32");
        self.ucarriers.push(UCarrier {
            form,
            lo: span.lo,
            hi: span.hi,
            parent: cx.up,
        });
        ix
    }

    fn routine_parts(
        &mut self,
        ports: &'a [ast::TfPort],
        body_decls: &'a [ast::NetVarDecl],
        body_enums: &'a [ast::TypedefDecl],
        cx: &Cx,
    ) {
        for p in ports {
            let ast::TfPort {
                dir: _,
                dir_spelling: _,
                dtype,
                name,
                unpacked,
                default,
                shape_param,
                span: _,
            } = p;
            self.data_type(dtype, cx);
            self.name_row(NameKind::TfPort, name, IdentPos::TfPortName, cx);
            for d in unpacked {
                self.dim(d, cx);
            }
            if let Some(e) = default {
                // R3: a formal's default is evaluated in the routine's declaring scope (13.5.3)
                let fd = Cx {
                    slot: Slot::FormalDefault,
                    ..cx.clone()
                };
                self.expr(e, &fd);
            }
            if let Some(i) = shape_param {
                self.use_ident(i, IdentPos::TfPortShapeParam, cx);
            }
        }
        for d in body_decls {
            self.net_var_decl(d, NameKind::DeclRoot, cx);
        }
        for td in body_enums {
            let ast::TypedefDecl {
                name,
                kind,
                span: _,
            } = td;
            self.name_row(NameKind::TypedefName, name, IdentPos::TypedefDeclName, cx);
            match kind {
                ast::TypedefKind::Enum {
                    base,
                    signed: _,
                    labels,
                } => {
                    if let Some(rg) = base {
                        self.range(rg, cx);
                    }
                    for lab in labels {
                        let ast::EnumLabel { name, value } = lab;
                        self.name_row(NameKind::EnumLabel, name, IdentPos::EnumLabelName, cx);
                        if let Some(e) = value {
                            self.expr(e, cx);
                        }
                    }
                }
                ast::TypedefKind::Alias { dtype } => self.data_type(dtype, cx),
                ast::TypedefKind::Struct { members } => {
                    for m in members {
                        let ast::StructMember {
                            name,
                            dtype,
                            span: _,
                        } = m;
                        self.name_row(NameKind::StructMember, name, IdentPos::StructMemberName, cx);
                        self.data_type(dtype, cx);
                    }
                }
            }
        }
    }

    fn descend(&mut self, s: &'a ast::Stmt, cx: Cx) {
        match s {
            ast::Stmt::Blocking {
                lhs,
                delay,
                event,
                rhs,
                span: _,
            }
            | ast::Stmt::NonBlocking {
                lhs,
                delay,
                event,
                rhs,
                span: _,
            } => {
                self.lvalue_leaves(lhs, &cx);
                if let Some(d) = delay {
                    self.delay(d, &cx);
                }
                if let Some(ev) = event {
                    let ast::IntraEvent { repeat, ctrl } = ev;
                    if let Some(e) = repeat {
                        self.expr(e, &cx);
                    }
                    self.sensitivity(ctrl, &cx);
                }
                self.expr(rhs, &cx);
            }
            ast::Stmt::If {
                cond,
                then_s,
                else_s,
                span: _,
                assertion: _,
            } => {
                self.expr(cond, &cx);
                self.descend(then_s, cx.clone());
                if let Some(e) = else_s {
                    self.descend(e, cx);
                }
            }
            ast::Stmt::Return { value, span: _ } => {
                if let Some(e) = value {
                    self.expr(e, &cx);
                }
            }
            ast::Stmt::Case {
                kind: _,
                scrutinee,
                items,
                span: _,
            } => {
                self.expr(scrutinee, &cx);
                for it in items {
                    match it {
                        ast::CaseItem::Match {
                            labels,
                            body,
                            span: _,
                        } => {
                            for e in labels {
                                self.expr(e, &cx);
                            }
                            self.descend(body, cx.clone());
                        }
                        ast::CaseItem::Default { body, span: _ } => {
                            self.descend(body, cx.clone());
                        }
                    }
                }
            }
            ast::Stmt::For {
                init,
                cond,
                step,
                body,
                span: _,
            } => {
                let masked = Cx {
                    live: false,
                    ..cx.clone()
                };
                self.descend(init, masked.clone());
                self.expr(cond, &cx);
                self.descend(step, masked);
                self.descend(body, cx);
            }
            ast::Stmt::While {
                cond: e,
                body,
                span: _,
            }
            | ast::Stmt::Repeat {
                count: e,
                body,
                span: _,
            } => {
                self.expr(e, &cx);
                self.descend(body, cx);
            }
            ast::Stmt::Forever { body, span: _ } => self.descend(body, cx),
            ast::Stmt::Block {
                label,
                decls,
                stmts,
                span,
            } => self.carrier(s, false, label, decls, stmts, *span, cx),
            ast::Stmt::Fork {
                label,
                decls,
                stmts,
                join: _,
                span,
            } => self.carrier(s, true, label, decls, stmts, *span, cx),
            ast::Stmt::SysTaskCall {
                name,
                args,
                span: _,
            } => {
                self.use_ident(name, IdentPos::StmtSysTaskCallName, &cx);
                for e in args {
                    self.expr(e, &cx);
                }
            }
            ast::Stmt::UserTaskCall {
                name,
                args,
                span: _,
            } => {
                self.use_path(name, IdentPos::StmtUserTaskCallName, &cx);
                for e in args {
                    self.expr(e, &cx);
                }
            }
            ast::Stmt::RandomizeWith {
                name,
                args,
                constraints,
                span: _,
            } => {
                self.use_path(name, IdentPos::StmtRandomizeWithName, &cx);
                // R7 (E04): the arguments and constraints look in the object's class first (18.7)
                let rw = Cx {
                    slot: Slot::RandWith,
                    ..cx.clone()
                };
                for e in args.iter().chain(constraints) {
                    self.expr(e, &rw);
                }
            }
            ast::Stmt::DelayCtrl {
                delay,
                body,
                span: _,
            } => {
                self.delay(delay, &cx);
                if let Some(b) = body {
                    self.descend(b, cx);
                }
            }
            ast::Stmt::EventCtrl {
                ctrl,
                body,
                span: _,
            } => {
                self.sensitivity(ctrl, &cx);
                if let Some(b) = body {
                    self.descend(b, cx);
                }
            }
            ast::Stmt::Wait {
                cond,
                body,
                span: _,
            } => {
                self.expr(cond, &cx);
                if let Some(b) = body {
                    self.descend(b, cx);
                }
            }
            ast::Stmt::EventTrigger { name, span: _ } => {
                self.use_path(name, IdentPos::StmtEventTriggerName, &cx)
            }
            ast::Stmt::Disable { target, span: _ } => {
                self.use_path(target, IdentPos::StmtDisableTarget, &cx)
            }
            ast::Stmt::WaitFork { span: _ } => {}
            ast::Stmt::ConcurrentAssert {
                clock,
                disable_iff,
                antecedent,
                implication_kind: _,
                consequent,
                consequent_clock,
                pass,
                fail,
                prop_expr,
                local_vars,
                span,
            } => {
                let up = self.open_use_carrier(Form::Sva, *span, &cx);
                let inner = Cx {
                    up: Some(up),
                    ..cx.clone()
                };
                self.sensitivity(clock, &inner);
                if let Some(e) = disable_iff {
                    self.expr(e, &inner);
                }
                self.sequence(antecedent, &inner);
                self.sequence(consequent, &inner);
                if let Some(c) = consequent_clock {
                    self.sensitivity(c, &inner);
                }
                let masked = Cx {
                    live: false,
                    ..inner.clone()
                };
                if let Some(p) = pass {
                    self.descend(p, masked.clone());
                }
                if let Some(f) = fail {
                    self.descend(f, masked);
                }
                if let Some(pe) = prop_expr {
                    self.prop(pe, &inner);
                }
                for v in local_vars {
                    let ast::SvaLocalDecl {
                        name,
                        width: _,
                        signed: _,
                        unsupported_type: _,
                        init,
                        span: _,
                    } = v;
                    self.name_row(NameKind::SvaLocal, name, IdentPos::SvaLocalDeclName, &inner);
                    if let Some(e) = init {
                        self.expr(e, &inner);
                    }
                }
            }
            ast::Stmt::Assign { lhs, rhs, span: _ } | ast::Stmt::Force { lhs, rhs, span: _ } => {
                self.lvalue_leaves(lhs, &cx);
                self.expr(rhs, &cx);
            }
            ast::Stmt::Deassign { lhs, span: _ } | ast::Stmt::Release { lhs, span: _ } => {
                self.lvalue_leaves(lhs, &cx)
            }
            ast::Stmt::DeferredAssert {
                region: _,
                cond,
                then_s,
                else_s,
                span: _,
                directive: _,
            } => {
                self.expr(cond, &cx);
                let masked = Cx {
                    live: false,
                    ..cx.clone()
                };
                self.descend(then_s, masked.clone());
                self.descend(else_s, masked);
            }
            ast::Stmt::CoverProperty {
                clock,
                disable_iff,
                seq,
                span: _,
            } => {
                self.sensitivity(clock, &cx);
                if let Some(e) = disable_iff {
                    self.expr(e, &cx);
                }
                self.sequence(seq, &cx);
            }
            ast::Stmt::Null(_) | ast::Stmt::Error(_) => {}
        }
    }

    /// Push the carrier `node`, its declaration rows, then descend its statements.
    #[allow(clippy::too_many_arguments)] // the six parts of a Block / Fork and where it is
    fn carrier(
        &mut self,
        node: &'a ast::Stmt,
        fork: bool,
        label: &'a Option<ast::Ident>,
        decls: &'a [ast::NetVarDecl],
        stmts: &'a [ast::Stmt],
        span: ast::Span,
        cx: Cx,
    ) {
        let ix = u32::try_from(self.carriers.len()).expect("carrier count fits u32");
        self.carriers.push(Carrier {
            node,
            fork,
            decls,
            stmts,
            parent: cx.parent.clone(),
            in_descent: cx.live,
        });
        let form = if fork { Form::Fork } else { Form::Block };
        let up = self.open_use_carrier(form, span, &cx);
        let inner = Cx {
            parent: Some(CarrierIx(ix)),
            up: Some(up),
            live: cx.live,
            slot: cx.slot.clone(),
        };
        if let Some(l) = label {
            let (kind, pos) = if fork {
                (NameKind::ForkLabel, IdentPos::StmtForkLabel)
            } else {
                (NameKind::BlockLabel, IdentPos::StmtBlockLabel)
            };
            self.name_row(kind, l, pos, &inner);
        }
        for decl in decls {
            self.decls.push(DeclRow {
                decl,
                carrier: CarrierIx(ix),
            });
            self.net_var_decl(decl, NameKind::DeclStmt, &inner);
        }
        for st in stmts {
            self.descend(st, inner.clone());
        }
    }

    fn net_var_decl(&mut self, d: &'a ast::NetVarDecl, kind: NameKind, cx: &Cx) {
        let ast::NetVarDecl {
            dtype,
            delay,
            names,
            lifetime: _,
            class_type,
            class_args,
            const_param: _,
            shape_param,
            integral_typedef: _,
            pattern_members,
            span: _,
        } = d;
        self.data_type(dtype, cx);
        if let Some(dl) = delay {
            self.delay(dl, cx);
        }
        for n in names {
            let ast::DeclName {
                name,
                unpacked,
                init,
                span: _,
            } = n;
            self.name_row(kind, name, IdentPos::DeclNameName, cx);
            for dm in unpacked {
                self.dim(dm, cx);
            }
            if let Some(e) = init {
                self.expr(e, cx);
            }
        }
        if let Some(i) = class_type {
            self.use_ident(i, IdentPos::NetVarDeclClassType, cx);
        }
        for e in class_args {
            self.expr(e, cx);
        }
        if let Some(i) = shape_param {
            self.use_ident(i, IdentPos::NetVarDeclShapeParam, cx);
        }
        for pm in pattern_members {
            // a pattern member's name is a String: no position
            let ast::PatternMember {
                name: _,
                width: _,
                two_state: _,
            } = pm;
        }
    }

    fn data_type(&mut self, t: &'a ast::DataType, cx: &Cx) {
        let (range, packed) = ast::walk::data_type_parts(t);
        if let Some(rg) = range {
            self.range(rg, cx);
        }
        for rg in packed.into_iter().flatten() {
            self.range(rg, cx);
        }
    }

    fn range(&mut self, r: &'a ast::Range, cx: &Cx) {
        let ast::Range { msb, lsb, span: _ } = r;
        self.expr(msb, cx);
        self.expr(lsb, cx);
    }

    fn delay(&mut self, d: &'a ast::Delay, cx: &Cx) {
        let ast::Delay { values, span: _ } = d;
        for e in values {
            self.expr(e, cx);
        }
    }

    fn dim(&mut self, d: &'a ast::Dim, cx: &Cx) {
        match d {
            ast::Dim::Range(rg) => self.range(rg, cx),
            ast::Dim::Size(e) => self.expr(e, cx),
            ast::Dim::Dyn => {}
            ast::Dim::Queue(e) => {
                if let Some(e) = e {
                    self.expr(e, cx);
                }
            }
            ast::Dim::Assoc(k) => match k {
                ast::AssocKey::Typed(t) => {
                    let ast::AssocKeyType {
                        dtype,
                        named: _,
                        span: _,
                    } = &**t;
                    self.data_type(dtype, cx);
                }
                ast::AssocKey::Time | ast::AssocKey::Str => {}
            },
        }
    }

    fn sensitivity(&mut self, sn: &'a ast::Sensitivity, cx: &Cx) {
        match sn {
            ast::Sensitivity::Star => {}
            ast::Sensitivity::List(evs) => {
                for ev in evs {
                    let ast::EventExpr {
                        edge: _,
                        expr,
                        iff,
                        span: _,
                    } = ev;
                    self.expr(expr, cx);
                    if let Some(e) = iff {
                        self.expr(e, cx);
                    }
                }
            }
        }
    }

    fn lvalue_leaves(&mut self, lv: &'a ast::Lvalue, cx: &Cx) {
        match lv {
            ast::Lvalue::Ident(p) => self.use_path(p, IdentPos::LvalueIdent, cx),
            ast::Lvalue::BitSelect {
                base,
                index,
                span: _,
            } => {
                self.lvalue_leaves(base, cx);
                self.expr(index, cx);
            }
            ast::Lvalue::PartSelect {
                base,
                msb,
                lsb,
                span: _,
            } => {
                self.lvalue_leaves(base, cx);
                self.expr(msb, cx);
                self.expr(lsb, cx);
            }
            ast::Lvalue::IndexedPart {
                base,
                offset,
                width,
                dir: _,
                span: _,
            } => {
                self.lvalue_leaves(base, cx);
                self.expr(offset, cx);
                self.expr(width, cx);
            }
            ast::Lvalue::Concat { parts, span: _ } => {
                for p in parts {
                    self.lvalue_leaves(p, cx);
                }
            }
            ast::Lvalue::Error(_) => {}
        }
    }

    fn sequence(&mut self, sq: &'a ast::Sequence, cx: &Cx) {
        match sq {
            ast::Sequence::Boolean(e) => self.expr(e, cx),
            ast::Sequence::Delay {
                min: _,
                max: _,
                lhs,
                rhs,
            } => {
                self.sequence(lhs, cx);
                self.sequence(rhs, cx);
            }
            ast::Sequence::Repeat {
                seq,
                min: _,
                max: _,
                kind: _,
            } => self.sequence(seq, cx),
            ast::Sequence::Throughout { cond, seq } => {
                self.expr(cond, cx);
                self.sequence(seq, cx);
            }
            ast::Sequence::Within { seq1, seq2 } => {
                self.sequence(seq1, cx);
                self.sequence(seq2, cx);
            }
            ast::Sequence::Clocked { clock, seq } => {
                self.sensitivity(clock, cx);
                self.sequence(seq, cx);
            }
            ast::Sequence::Instance {
                name,
                args,
                span: _,
            } => {
                self.use_ident(name, IdentPos::SequenceInstanceName, cx);
                for e in args {
                    self.expr(e, cx);
                }
            }
            ast::Sequence::MatchItem { seq, assigns } => {
                self.sequence(seq, cx);
                for (i, e) in assigns {
                    self.use_ident(i, IdentPos::SequenceMatchItemAssigns, cx);
                    self.expr(e, cx);
                }
            }
        }
    }

    fn prop(&mut self, pe: &'a ast::PropExpr, cx: &Cx) {
        match pe {
            ast::PropExpr::Seq(sq) => self.sequence(sq, cx),
            ast::PropExpr::Impl {
                ante,
                kind: _,
                cons,
            } => {
                self.sequence(ante, cx);
                self.prop(cons, cx);
            }
            ast::PropExpr::And(a, b) | ast::PropExpr::Or(a, b) => {
                self.prop(a, cx);
                self.prop(b, cx);
            }
            ast::PropExpr::Until {
                lhs: a,
                rhs: b,
                strong: _,
            } => {
                self.prop(a, cx);
                self.prop(b, cx);
            }
            ast::PropExpr::Not(a)
            | ast::PropExpr::Always(a)
            | ast::PropExpr::Eventually { strong: _, prop: a } => self.prop(a, cx),
        }
    }

    /// An expression: its own name leaves (hdl-ast's leaf fn), then its children. The `with`
    /// expression of an array method opens a With carrier over its iterator leaf, its `with`
    /// expression and its children ; the receiver and the method name stay under the outer carrier
    /// (IEEE 1800-2017 7.12: the scope of the iterator argument is the `with` expression). An absent
    /// iterator is the implicit `item`.
    fn expr(&mut self, e: &'a ast::Expr, cx: &Cx) {
        let mut leaves: Vec<(IdentPos, NameLeaf<'a>)> = Vec::new();
        e.for_each_name_leaf(|pos, leaf| leaves.push((pos, leaf)));
        let mut inner = cx.clone();
        if leaves
            .iter()
            .any(|(pos, _)| *pos == IdentPos::ArrayMethodWithExprIterVar)
        {
            inner.up = Some(self.open_use_carrier(Form::With, e.span, cx));
        }
        // R7: the children of a randomize-with expression (its arguments and constraints) look in the
        // object's class first (18.7) ; its name path keeps the carrier's slot
        let child = if leaves.iter().any(|(pos, _)| is_rand_with_name(*pos)) {
            Cx {
                slot: Slot::RandWith,
                ..inner.clone()
            }
        } else {
            inner.clone()
        };
        for (pos, leaf) in leaves {
            let decl = pos == IdentPos::ArrayMethodWithExprIterVar;
            let here = if pos == IdentPos::ArrayMethodWithExprRecv
                || pos == IdentPos::ArrayMethodWithExprMethod
            {
                cx
            } else {
                &inner
            };
            match leaf {
                NameLeaf::Ident(i) if decl => self.name_row(NameKind::WithIter, i, pos, here),
                NameLeaf::Ident(i) => self.use_ident(i, pos, here),
                NameLeaf::Path(p) => self.use_path(p, pos, here),
                NameLeaf::Absent => self.names.push(NameRow {
                    kind: NameKind::WithIter,
                    leaf: None,
                    at: here.up,
                    in_descent: here.live,
                }),
            }
        }
        e.for_each_child(|_, c| self.expr(c, &child));
    }

    fn use_ident(&mut self, i: &'a ast::Ident, pos: IdentPos, cx: &Cx) {
        self.uses.push(UseRow {
            leaf: i,
            at: cx.up,
            pos,
            seg: None,
            slot: cx.slot.clone(),
        });
    }

    fn use_path(&mut self, p: &'a ast::HierPath, pos: IdentPos, cx: &Cx) {
        let ast::HierPath { segments, span: _ } = p;
        let n = u32::try_from(segments.len()).expect("a path fits u32");
        for (k, i) in (0u32..).zip(segments) {
            self.uses.push(UseRow {
                leaf: i,
                at: cx.up,
                pos,
                seg: Some((k, n)),
                slot: cx.slot.clone(),
            });
        }
    }

    fn name_row(&mut self, kind: NameKind, i: &'a ast::Ident, pos: IdentPos, cx: &Cx) {
        self.names.push(NameRow {
            kind,
            leaf: Some((i, pos)),
            at: cx.up,
            in_descent: cx.live,
        });
    }

    /// The use-side chain of `at`, root first, as (form, lo, hi).
    fn uchain(&self, at: Option<u32>) -> Vec<(&'static str, u32, u32)> {
        let mut k = Vec::new();
        let mut cur = at;
        while let Some(i) = cur {
            let c = &self.ucarriers[i as usize];
            k.push((c.form.as_word(), c.lo, c.hi));
            cur = c.parent;
        }
        k.reverse();
        k
    }

    fn row_key(pos: IdentPos) -> (&'static str, &'static str, String) {
        let (t, v, f) = pos.row();
        (t, v, f.to_string())
    }

    /// C-USES: the multiset of (spelling, lo, hi, carrier chain, position row, segment) over the
    /// use rows and the declared-name rows that have a leaf equals `rows`, the derive-serde
    /// count's over the struct `Ident`s of the same root.
    #[allow(clippy::type_complexity)] // the counter's row, std types only (MF5) ; an alias would hide the `String` from H7's census
    pub(crate) fn agrees_uses(
        &self,
        rows: &[(
            String,
            u32,
            u32,
            Vec<(&'static str, u32, u32)>,
            (&'static str, &'static str, String),
            Option<(u32, u32)>,
        )],
    ) -> bool {
        let mut mine: Vec<(
            String,
            u32,
            u32,
            Vec<(&'static str, u32, u32)>,
            (&'static str, &'static str, String),
            Option<(u32, u32)>,
        )> = self
            .uses
            .iter()
            .map(|u| {
                (
                    u.leaf.name.clone(),
                    u.leaf.span.lo,
                    u.leaf.span.hi,
                    self.uchain(u.at),
                    Self::row_key(u.pos),
                    u.seg,
                )
            })
            .collect();
        for n in &self.names {
            if let Some((i, pos)) = n.leaf {
                mine.push((
                    i.name.clone(),
                    i.span.lo,
                    i.span.hi,
                    self.uchain(n.at),
                    Self::row_key(pos),
                    None,
                ));
            }
        }
        let mut theirs: Vec<(
            String,
            u32,
            u32,
            Vec<(&'static str, u32, u32)>,
            (&'static str, &'static str, String),
            Option<(u32, u32)>,
        )> = rows.to_vec();
        mine.sort();
        theirs.sort();
        mine == theirs
    }

    /// C-KINDS: the multiset of (key, spelling, lo, hi) over the declared-name rows that have a
    /// leaf equals the count's over its DECL / LABEL frames, each given as (type, variant or "",
    /// field, boundary class, spelling, lo, hi) — the key `type[::variant].field@class` (RULE KEY) ;
    /// and the implicit `item` rows are as many as `implicit`.
    #[allow(clippy::type_complexity)] // the counter's row, std types only (MF5) ; an alias would hide the `String` from H7's census
    pub(crate) fn agrees_kinds(
        &self,
        rows: &[(&str, &str, &str, &str, String, u32, u32)],
        implicit: usize,
    ) -> bool {
        let mut mine: Vec<(&str, &str, &str, &str, &str, u32, u32)> = Vec::new();
        let mut none = 0usize;
        for n in &self.names {
            match n.leaf {
                Some((i, _)) => {
                    let (head, class) = n.kind.key().split_once('@').unwrap_or(("", ""));
                    let (tyvar, field) = head.split_once('.').unwrap_or(("", ""));
                    let (ty, variant) = tyvar.split_once("::").unwrap_or((tyvar, ""));
                    mine.push((
                        ty,
                        variant,
                        field,
                        class,
                        i.name.as_str(),
                        i.span.lo,
                        i.span.hi,
                    ));
                }
                None => none += 1,
            }
        }
        let mut theirs: Vec<(&str, &str, &str, &str, &str, u32, u32)> = rows
            .iter()
            .map(|(t, v, f, c, s, lo, hi)| (*t, *v, *f, *c, s.as_str(), *lo, *hi))
            .collect();
        mine.sort();
        theirs.sort();
        mine == theirs && none == implicit
    }

    /// C-RTN: the spellings of the declared-name rows whose cell (kind, in_descent) `cells` classes
    /// IN — the implicit `item` spelled `item` — are the set `want` ; every row's cell is in `cells`
    /// (a row of a cell `cells` lacks is a mismatch). `cells` is the projection's table, handed in.
    pub(crate) fn agrees_rtn(
        &self,
        cells: &[(NameKind, bool, bool)],
        want: &std::collections::BTreeSet<String>,
    ) -> bool {
        let mut mine: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for n in &self.names {
            let cell = cells.iter().find(|c| c.0 == n.kind && c.1 == n.in_descent);
            let Some(cell) = cell else {
                return false;
            };
            if cell.2 {
                mine.insert(match n.leaf {
                    Some((i, _)) => i.name.as_str(),
                    None => "item",
                });
            }
        }
        mine.len() == want.len() && want.iter().all(|w| mine.contains(w.as_str()))
    }

    fn carrier_at(&self, ix: &CarrierIx) -> &Carrier<'a> {
        &self.carriers[ix.0 as usize]
    }

    /// The carrier chain of `ix`, root first, the carrier itself last.
    fn chain(&self, ix: &CarrierIx) -> Vec<&Carrier<'a>> {
        let mut cur = self.carrier_at(ix);
        let mut out = vec![cur];
        while let Some(p) = &cur.parent {
            cur = self.carrier_at(p);
            out.push(cur);
        }
        out.reverse();
        out
    }

    fn chain_key(&self, ix: &CarrierIx) -> ChainKey {
        self.chain(ix)
            .iter()
            .map(|c| {
                let sp = c.node.span();
                (c.fork, sp.lo, sp.hi)
            })
            .collect()
    }

    /// `collect_block_local_decls_spanned`'s output equals, in order and by value, one row per
    /// declaration of an `in_descent` carrier: (the spans of its chain, root first, the
    /// declaration).
    pub(crate) fn agrees_spanned(&self, out: &[(Vec<ast::Span>, ast::NetVarDecl)]) -> bool {
        let view: Vec<(Vec<ast::Span>, &ast::NetVarDecl)> = self
            .decls
            .iter()
            .filter(|r| self.carrier_at(&r.carrier).in_descent)
            .map(|r| {
                let spans = self
                    .chain(&r.carrier)
                    .iter()
                    .map(|c| c.node.span())
                    .collect();
                (spans, r.decl)
            })
            .collect();
        view.len() == out.len()
            && view
                .iter()
                .zip(out)
                .all(|((vs, vd), (os, od))| vs == os && *vd == od)
    }

    /// `gather_nested_block_locals(body, false, ..)`'s output equals one row per `in_descent`
    /// carrier holding a declarator: (its span, per declarator (the name, the declaration's span)).
    pub(crate) fn agrees_nested(&self, out: &[(ast::Span, Vec<(String, ast::Span)>)]) -> bool {
        let view: Vec<(ast::Span, Vec<(&str, ast::Span)>)> = self
            .carriers
            .iter()
            .filter(|c| c.in_descent)
            .map(|c| {
                let names: Vec<(&str, ast::Span)> = c
                    .decls
                    .iter()
                    .flat_map(|d| d.names.iter().map(|n| (n.name.name.as_str(), d.span)))
                    .collect();
                (c.node.span(), names)
            })
            .filter(|(_, names)| !names.is_empty())
            .collect();
        view.len() == out.len()
            && view.iter().zip(out).all(|((vs, vn), (os, on))| {
                vs == os
                    && vn.len() == on.len()
                    && vn
                        .iter()
                        .zip(on)
                        .all(|((a, asp), (b, bsp))| *a == b.as_str() && asp == bsp)
            })
    }

    /// `gather_auto_block_locals(body, EMPTY, true, ..)`'s map, as (name, block lo, block hi) in
    /// the map's order, equals every declarator of an `in_descent` `begin … end` carrier (a fork's
    /// own declarations are not the collector's), stably sorted by name.
    pub(crate) fn agrees_auto(&self, out: &[(&str, u32, u32)]) -> bool {
        let mut view: Vec<(&str, u32, u32)> = Vec::new();
        for r in &self.decls {
            let c = self.carrier_at(&r.carrier);
            if c.in_descent && !c.fork {
                let sp = c.node.span();
                for n in &r.decl.names {
                    view.push((n.name.name.as_str(), sp.lo, sp.hi));
                }
            }
        }
        view.sort_by(|a, b| a.0.cmp(b.0));
        view.as_slice() == out
    }

    /// `decl_scopes`'s output equals, by value, one (declarations, statements) pair per
    /// `in_descent` carrier, a carrier with no declaration included.
    pub(crate) fn agrees_scopes(&self, out: &[(&[ast::NetVarDecl], &[ast::Stmt])]) -> bool {
        let view: Vec<(&[ast::NetVarDecl], &[ast::Stmt])> = self
            .carriers
            .iter()
            .filter(|c| c.in_descent)
            .map(|c| (c.decls, c.stmts))
            .collect();
        view.len() == out.len()
            && view
                .iter()
                .zip(out)
                .all(|((vd, vs), (od, os))| vd == od && vs == os)
    }

    /// The record holds every declarator and every carrier the derive-serde count of the same body
    /// met: the multiset of (declarator name, its `DeclName` span lo, hi, the chain key of its
    /// carrier) and the multiset of carrier chain keys, each equal to the counter's.
    pub(crate) fn agrees_total(
        &self,
        rows: &[(String, u32, u32, ChainKey)],
        carriers: &[ChainKey],
    ) -> bool {
        let mut mine: Vec<(&str, u32, u32, ChainKey)> = Vec::new();
        for r in &self.decls {
            let key = self.chain_key(&r.carrier);
            for n in &r.decl.names {
                mine.push((n.name.name.as_str(), n.span.lo, n.span.hi, key.clone()));
            }
        }
        let mut theirs: Vec<(&str, u32, u32, ChainKey)> = rows
            .iter()
            .map(|(n, lo, hi, k)| (n.as_str(), *lo, *hi, k.clone()))
            .collect();
        mine.sort();
        theirs.sort();
        let mut my_c: Vec<ChainKey> = (0..self.carriers.len())
            .map(|i| self.chain_key(&CarrierIx(i as u32)))
            .collect();
        let mut their_c: Vec<ChainKey> = carriers.to_vec();
        my_c.sort();
        their_c.sort();
        mine == theirs && my_c == their_c
    }

    /// Whether a declared-name row of key `DeclName.name@Stmt` declares `name` on a carrier whose
    /// span is (`lo`, `hi`) — PA-R of `block_local/certify.rs` (§5.2 Q-SCOPEBIND).
    pub(crate) fn declares_on(&self, name: &str, lo: u32, hi: u32) -> bool {
        self.names.iter().any(|n| {
            n.kind == NameKind::DeclStmt
                && n.leaf.is_some_and(|(i, _)| i.name == name)
                && n.at.is_some_and(|a| {
                    let c = &self.ucarriers[a as usize];
                    c.lo == lo && c.hi == hi
                })
        })
    }
}

// ── §5.2 Q-SCOPEBIND B1a: the binding of a use and the record questions over the value in hand ──
//
// RULE-ROW (plan pass 3): a question is asked of a record holding every AST part its asker reads, in
// one of five forms. GUARD-OUT (`guard_pre`, `guard_stmts`): over `of(stmt)` for one statement or
// body, one record per statement for a slice ; the asked spelling is declared outside the record, so
// a declaration of `s` on any carrier of it, the root included, answers None. GUARD-ROOT
// (`guard_root`): over `of_block_parts`, `of_function` or `of_task` ; the asked spelling's own
// declaration IS in the record, as its one root row, and every use of it must bind that row.
// GUARD-SET (`flat_exact_routine` over a routine record, `flat_exact_rtn` over `of(body)` with the
// routine's header): a flat name set over the whole value. GUARD-MOD (`flat_exact_bodies`): the
// module's process bodies against the module's names, declarations only. DECL-K01
// (`declares_stmts_k01`): a Block / Fork declaration of `s` in the slice's statements, the asker's own
// row. A GUARD answers `Some(())` ("the flat test is the lexical one") or None ; never a binding.

/// A use row's index in ONE record (obtained only by iterating that record ; it never leaves
/// lexscope, TW-SB-IDENT).
struct UseIx(u32);

/// A declared-name row's index in ONE record.
struct DeclIx(u32);

/// The edge a use sits under (R12): its carrier (`Body`), a formal's default expression
/// (`FormalDefault`, R3: the routine's declaring scope, 13.5.3), or a randomize-with's arguments and
/// constraints (`RandWith`, R7: the object's class scope first, 18.7).
#[derive(Clone)]
enum Slot {
    Body,
    FormalDefault,
    RandWith,
}

/// A use's position class (R11, PLAN-SB2 2.3): `Var` is looked up ; `CallHead` names a routine ;
/// `Tail` is a segment k >= 1 of a name a `Var` or a call holds (never looked up ; a hierarchical
/// name's scope is not held, R8) ; `Other` and `DeclName` are no use.
enum PosClass {
    Var,
    CallHead,
    Tail,
    Other,
    DeclName,
}

/// Why a use is not ruled (R10: a question touching it answers None).
pub(super) enum Unruled {
    RandWith,
    BeforeDecl,
    NoClause,
}

/// Q-NAMERES S5.4: what the record answers for one use row ([`BodyDecls::bind_rows`]) ; the `bool`: the
/// position names a routine (`CallHead`).
pub(super) enum BodyBind<'a> {
    /// A declaration of the record ; no leaf: the implicit `item` (7.12).
    Decl(Option<(&'a ast::Ident, NameKind)>, bool),
    /// Declared outside the record.
    Outside(bool),
    /// Not ruled (R10).
    NotRuled(Unruled),
    Tail,
    /// A position that is no use of an object or a routine.
    Other(IdentPos),
    DeclName,
}

/// One use row for the binder of simple names (`names.rs`).
pub(super) struct UseBind<'a> {
    pub(super) leaf: &'a ast::Ident,
    pub(super) bind: BodyBind<'a>,
    /// Under a concurrent assertion.
    pub(super) sva: bool,
    /// Looked up as an object (`Var`).
    pub(super) value: bool,
    /// The head of a dotted path.
    pub(super) dotted: bool,
}

/// One declared name for the binder: its leaf, its kind, its carrier's span (`None`: no carrier).
pub(super) struct DeclBind<'a> {
    pub(super) leaf: &'a ast::Ident,
    pub(super) kind: NameKind,
    pub(super) at: Option<(u32, u32)>,
}

/// A use's binding: a declaration of this record, outside this record (R9: "not declared in this
/// value", what it denotes stays the caller's), or not ruled.
enum Binds {
    Decl(DeclIx),
    Outside,
    Unruled(Unruled),
}

/// E06: the declared names of the block name space (every `NameKind` but `StructMember`, 3.13 f),
/// by (carrier, spelling) and by spelling ; the label spellings ; whether any use or declared name
/// is escaped (R13). Built once at the end of each root constructor from the rows (no cell).
struct NameIndex<'a> {
    at: BTreeMap<(u32, &'a str), Vec<DeclIx>>,
    named: BTreeMap<&'a str, Vec<DeclIx>>,
    labels: BTreeSet<&'a str>,
    escaped: bool,
}

impl<'a> NameIndex<'a> {
    fn new() -> NameIndex<'a> {
        NameIndex {
            at: BTreeMap::new(),
            named: BTreeMap::new(),
            labels: BTreeSet::new(),
            escaped: false,
        }
    }
}

/// The names a flat view's header holds (P26 / P27), read in place: a routine's own names
/// (formals, top-level body declarations, typedef names and enum labels, a function's name, 13.4.1)
/// or a module's declared names.
enum Header<'h> {
    Routine(
        &'h [ast::TfPort],
        &'h [ast::NetVarDecl],
        &'h [ast::TypedefDecl],
        Option<&'h ast::Ident>,
    ),
    Names(&'h BTreeSet<String>),
}

impl Header<'_> {
    fn has(&self, s: &str) -> bool {
        match self {
            Header::Routine(ports, decls, enums, name) => {
                ports.iter().any(|p| p.name.name == s)
                    || decls
                        .iter()
                        .any(|d| d.names.iter().any(|n| n.name.name == s))
                    || enums
                        .iter()
                        .any(|td| td.name.name == s || enum_label_named(td, s))
                    || name.is_some_and(|i| i.name == s)
            }
            Header::Names(set) => set.contains(s),
        }
    }
}

/// Does an enum typedef declare a label spelled `s`?
fn enum_label_named(td: &ast::TypedefDecl, s: &str) -> bool {
    match &td.kind {
        ast::TypedefKind::Enum {
            base: _,
            signed: _,
            labels,
        } => labels.iter().any(|l| l.name.name == s),
        ast::TypedefKind::Alias { dtype: _ } => false,
        ast::TypedefKind::Struct { members: _ } => false,
    }
}

/// R11: one arm per `IdentPos` variant ; the segment key (k, n) splits a path holder.
/// R7's leaf test (G-W1): the name leaf of a randomize-with EXPRESSION, whose children (arguments and
/// constraints) take the RandWith slot. Every IdentPos is named, no `_`: a new position fails the build here
/// instead of reading as "not a randomize-with" unnamed (E-W1' (iii)'s intent). The statement form
/// (StmtRandomizeWithName) is ruled by descend's Stmt::RandomizeWith arm, not by this leaf.
fn is_rand_with_name(pos: IdentPos) -> bool {
    match pos {
        IdentPos::RandomizeWithExprName => true,
        IdentPos::ArrayMethodWithExprIterVar
        | IdentPos::ArrayMethodWithExprMethod
        | IdentPos::ArrayMethodWithExprRecv
        | IdentPos::CastTargetNamed
        | IdentPos::CastTargetSigningParamShapeParam
        | IdentPos::DeclNameName
        | IdentPos::EnumLabelName
        | IdentPos::ExprKindCallName
        | IdentPos::ExprKindIdent
        | IdentPos::ExprKindMethodCallMethod
        | IdentPos::ExprKindNamedArgFormal
        | IdentPos::ExprKindPkgScopedName
        | IdentPos::ExprKindPkgScopedPkg
        | IdentPos::ExprKindSysCallName
        | IdentPos::FunctionDefName
        | IdentPos::LvalueIdent
        | IdentPos::NetVarDeclClassType
        | IdentPos::NetVarDeclShapeParam
        | IdentPos::SequenceInstanceName
        | IdentPos::SequenceMatchItemAssigns
        | IdentPos::StmtBlockLabel
        | IdentPos::StmtDisableTarget
        | IdentPos::StmtEventTriggerName
        | IdentPos::StmtForkLabel
        | IdentPos::StmtRandomizeWithName
        | IdentPos::StmtSysTaskCallName
        | IdentPos::StmtUserTaskCallName
        | IdentPos::StructMemberName
        | IdentPos::SvaLocalDeclName
        | IdentPos::TaskDefName
        | IdentPos::TfPortName
        | IdentPos::TfPortShapeParam
        | IdentPos::TypedefDeclName => false,
    }
}

/// Does the position name a type, or a parameter that gives a declaration its type ?
fn names_a_type(pos: IdentPos) -> bool {
    match pos {
        IdentPos::CastTargetNamed
        | IdentPos::CastTargetSigningParamShapeParam
        | IdentPos::NetVarDeclClassType
        | IdentPos::NetVarDeclShapeParam
        | IdentPos::TfPortShapeParam => true,
        IdentPos::ArrayMethodWithExprIterVar
        | IdentPos::ArrayMethodWithExprMethod
        | IdentPos::ArrayMethodWithExprRecv
        | IdentPos::DeclNameName
        | IdentPos::EnumLabelName
        | IdentPos::ExprKindCallName
        | IdentPos::ExprKindIdent
        | IdentPos::ExprKindMethodCallMethod
        | IdentPos::ExprKindNamedArgFormal
        | IdentPos::ExprKindPkgScopedName
        | IdentPos::ExprKindPkgScopedPkg
        | IdentPos::ExprKindSysCallName
        | IdentPos::FunctionDefName
        | IdentPos::LvalueIdent
        | IdentPos::RandomizeWithExprName
        | IdentPos::SequenceInstanceName
        | IdentPos::SequenceMatchItemAssigns
        | IdentPos::StmtBlockLabel
        | IdentPos::StmtDisableTarget
        | IdentPos::StmtEventTriggerName
        | IdentPos::StmtForkLabel
        | IdentPos::StmtRandomizeWithName
        | IdentPos::StmtSysTaskCallName
        | IdentPos::StmtUserTaskCallName
        | IdentPos::StructMemberName
        | IdentPos::SvaLocalDeclName
        | IdentPos::TaskDefName
        | IdentPos::TfPortName
        | IdentPos::TypedefDeclName => false,
    }
}

fn pos_class(pos: IdentPos, seg: Option<(u32, u32)>) -> PosClass {
    let head = seg.is_none_or(|(k, _)| k == 0);
    let dotted = seg.is_some_and(|(_, n)| n >= 2);
    let as_var = if head { PosClass::Var } else { PosClass::Tail };
    let as_call = if !head {
        PosClass::Tail
    } else if dotted {
        PosClass::Var
    } else {
        PosClass::CallHead
    };
    match pos {
        IdentPos::ExprKindIdent => as_var,
        IdentPos::LvalueIdent => as_var,
        IdentPos::StmtEventTriggerName => as_var,
        IdentPos::ArrayMethodWithExprRecv => as_var,
        IdentPos::SequenceMatchItemAssigns => as_var,
        IdentPos::ExprKindCallName => as_call,
        IdentPos::StmtUserTaskCallName => as_call,
        IdentPos::StmtRandomizeWithName => as_call,
        IdentPos::RandomizeWithExprName => as_call,
        IdentPos::SequenceInstanceName => PosClass::CallHead,
        IdentPos::ArrayMethodWithExprMethod => PosClass::Other,
        IdentPos::CastTargetNamed => PosClass::Other,
        IdentPos::CastTargetSigningParamShapeParam => PosClass::Other,
        IdentPos::ExprKindMethodCallMethod => PosClass::Other,
        IdentPos::ExprKindNamedArgFormal => PosClass::Other,
        IdentPos::ExprKindPkgScopedName => PosClass::Other,
        IdentPos::ExprKindPkgScopedPkg => PosClass::Other,
        IdentPos::ExprKindSysCallName => PosClass::Other,
        IdentPos::NetVarDeclClassType => PosClass::Other,
        IdentPos::NetVarDeclShapeParam => PosClass::Other,
        IdentPos::StmtDisableTarget => PosClass::Other,
        IdentPos::StmtSysTaskCallName => PosClass::Other,
        IdentPos::TfPortShapeParam => PosClass::Other,
        IdentPos::ArrayMethodWithExprIterVar => PosClass::DeclName,
        IdentPos::DeclNameName => PosClass::DeclName,
        IdentPos::EnumLabelName => PosClass::DeclName,
        IdentPos::FunctionDefName => PosClass::DeclName,
        IdentPos::StmtBlockLabel => PosClass::DeclName,
        IdentPos::StmtForkLabel => PosClass::DeclName,
        IdentPos::StructMemberName => PosClass::DeclName,
        IdentPos::SvaLocalDeclName => PosClass::DeclName,
        IdentPos::TaskDefName => PosClass::DeclName,
        IdentPos::TfPortName => PosClass::DeclName,
        IdentPos::TypedefDeclName => PosClass::DeclName,
    }
}

/// R1': `Some(true)` a data declaration of the block name space, `Some(false)` a name of it that
/// declares no data, `None` not in it (3.13 f)).
fn captures(k: NameKind) -> Option<bool> {
    match k {
        NameKind::WithIter
        | NameKind::DeclRoot
        | NameKind::DeclStmt
        | NameKind::EnumLabel
        | NameKind::FunctionName
        | NameKind::SvaLocal
        | NameKind::TfPort => Some(true),
        NameKind::BlockLabel | NameKind::ForkLabel | NameKind::TaskName | NameKind::TypedefName => {
            Some(false)
        }
        NameKind::StructMember => None,
    }
}

/// A Block / Fork declaration row (K01: the kind a04's asker counts).
fn is_decl_stmt(k: NameKind) -> bool {
    match k {
        NameKind::DeclStmt => true,
        NameKind::WithIter
        | NameKind::DeclRoot
        | NameKind::EnumLabel
        | NameKind::FunctionName
        | NameKind::SvaLocal
        | NameKind::TfPort
        | NameKind::BlockLabel
        | NameKind::ForkLabel
        | NameKind::TaskName
        | NameKind::TypedefName
        | NameKind::StructMember => false,
    }
}

/// A label row (P24: a use spelled like any label of the value is not ruled).
fn is_label(k: NameKind) -> bool {
    match k {
        NameKind::BlockLabel | NameKind::ForkLabel => true,
        NameKind::WithIter
        | NameKind::DeclRoot
        | NameKind::DeclStmt
        | NameKind::EnumLabel
        | NameKind::FunctionName
        | NameKind::SvaLocal
        | NameKind::TfPort
        | NameKind::TaskName
        | NameKind::TypedefName
        | NameKind::StructMember => false,
    }
}

impl<'a> BodyDecls<'a> {
    /// E06: fill the name index from the rows (the last step of each root constructor).
    fn index_names(&mut self) {
        let mut ix = NameIndex::new();
        for (k, n) in (0u32..).zip(&self.names) {
            let s: &'a str = match n.leaf {
                Some((i, _)) => i.name.as_str(),
                None => "item",
            };
            ix.escaped |= s.starts_with('\\');
            if is_label(n.kind) {
                ix.labels.insert(s);
            }
            if captures(n.kind).is_some() {
                ix.named.entry(s).or_default().push(DeclIx(k));
                if let Some(c) = n.at {
                    ix.at.entry((c, s)).or_default().push(DeclIx(k));
                }
            }
        }
        for u in &self.uses {
            ix.escaped |= u.leaf.name.starts_with('\\');
        }
        self.index = ix;
    }

    /// bind (R1' R2 R5 R6 R7 R8 R10 R13 ; R3 under a formal default): the innermost carrier on the
    /// use's chain with a block-name-space row of its spelling decides it.
    fn bind(&self, u: &UseIx) -> Binds {
        let Some(r) = self.uses.get(u.0 as usize) else {
            return Binds::Unruled(Unruled::NoClause);
        };
        let s = r.leaf.name.as_str();
        match r.slot {
            Slot::RandWith => return Binds::Unruled(Unruled::RandWith),
            Slot::FormalDefault => return Binds::Outside,
            Slot::Body => {}
        }
        if self.index.escaped || self.index.labels.contains(s) {
            return Binds::Unruled(Unruled::NoClause);
        }
        let mut at = r.at;
        while let Some(c) = at {
            if let Some(ds) = self.index.at.get(&(c, s)) {
                let mut data: Option<u32> = None;
                let mut other = false;
                for d in ds {
                    let Some(n) = self.names.get(d.0 as usize) else {
                        continue;
                    };
                    if n.leaf.is_some_and(|(i, _)| i.span.lo > r.leaf.span.lo) {
                        return Binds::Unruled(Unruled::BeforeDecl);
                    }
                    match captures(n.kind) {
                        Some(true) => data = data.or(Some(d.0)),
                        Some(false) => other = true,
                        None => {}
                    }
                }
                if other {
                    return Binds::Unruled(Unruled::NoClause);
                }
                if let Some(d) = data {
                    return Binds::Decl(DeclIx(d));
                }
            }
            at = self.ucarriers.get(c as usize).and_then(|k| k.parent);
        }
        Binds::Outside
    }

    /// P06: does use `u` bind one of `ds` (`Some(false)`: another declaration, or outside the value ;
    /// `None`: not ruled, R10)?
    fn binds_in(&self, u: &UseIx, ds: &[DeclIx]) -> Option<bool> {
        match self.bind(u) {
            Binds::Decl(d) => Some(ds.iter().any(|x| x.0 == d.0)),
            Binds::Outside => Some(false),
            Binds::Unruled(why) => match why {
                Unruled::RandWith | Unruled::BeforeDecl | Unruled::NoClause => None,
            },
        }
    }

    /// Q-NAMERES S5.4: every use row with the record's answer ([`Self::bind`]), in visit order.
    pub(super) fn bind_rows(&self) -> Vec<UseBind<'a>> {
        let mut out = Vec::with_capacity(self.uses.len());
        for (k, u) in (0u32..).zip(&self.uses) {
            let ruled = |rtn: bool| match self.bind(&UseIx(k)) {
                Binds::Decl(d) => BodyBind::Decl(
                    self.names
                        .get(d.0 as usize)
                        .and_then(|n| n.leaf.map(|(i, _)| (i, n.kind))),
                    rtn,
                ),
                Binds::Outside => BodyBind::Outside(rtn),
                Binds::Unruled(why) => BodyBind::NotRuled(why),
            };
            let (bind, value) = match pos_class(u.pos, u.seg) {
                PosClass::Var => (ruled(false), true),
                PosClass::CallHead => (ruled(true), false),
                PosClass::Tail => (BodyBind::Tail, false),
                PosClass::Other => (BodyBind::Other(u.pos), false),
                PosClass::DeclName => (BodyBind::DeclName, false),
            };
            let mut sva = false;
            let mut at = u.at;
            while let Some(c) = at.and_then(|c| self.ucarriers.get(c as usize)) {
                sva = sva
                    || match c.form {
                        Form::Sva => true,
                        Form::Block | Form::Fork | Form::With | Form::Body => false,
                    };
                at = c.parent;
            }
            out.push(UseBind {
                leaf: u.leaf,
                bind,
                sva,
                value,
                dotted: u.seg.is_some_and(|(_, n)| n >= 2),
            });
        }
        out
    }

    /// The names the body uses and does not declare, each once ; `true` when one of its uses is the
    /// head of a dotted path. A use the record does not rule counts as free. The names of a package's
    /// item (`p::x`), a member, a method, a named formal and a system routine are no free names. The
    /// head of a dotted call is one ([`Self::called_through`]).
    pub(super) fn free_names(&self) -> BTreeMap<String, bool> {
        let mut out: BTreeMap<String, bool> = BTreeMap::new();
        for u in self.bind_rows() {
            let free = match u.bind {
                BodyBind::Outside(_) | BodyBind::NotRuled(_) => true,
                BodyBind::Other(pos) => names_a_type(pos),
                BodyBind::Decl(_, _) | BodyBind::Tail | BodyBind::DeclName => false,
            };
            if free {
                *out.entry(u.leaf.name.clone()).or_default() |= u.dotted;
            }
        }
        out
    }

    /// The routines that the body calls through the free name `head` (`p::f(..)`, `u.t(..)`) ; `None`
    /// when it uses `head` in another way too.
    pub(super) fn called_through(&self, head: &str) -> Option<BTreeSet<String>> {
        let mut out = BTreeSet::new();
        for (k, u) in (0u32..).zip(&self.uses) {
            let tail = u.seg.is_some_and(|(at, _)| at > 0);
            let own = match self.bind(&UseIx(k)) {
                Binds::Decl(_) => true,
                Binds::Outside | Binds::Unruled(_) => false,
            };
            if tail || own || u.leaf.name != head {
                continue;
            }
            let call = match pos_class(u.pos, None) {
                PosClass::CallHead => true,
                PosClass::Var | PosClass::Tail | PosClass::Other | PosClass::DeclName => false,
            };
            let name = self
                .uses
                .get(k as usize + 1)
                .filter(|v| call && v.pos == u.pos);
            out.insert(name.filter(|v| v.seg == Some((1, 2)))?.leaf.name.clone());
        }
        Some(out)
    }

    /// Q-NAMERES S5.4: every declared name that has a leaf, in visit order.
    pub(super) fn decl_binds(&self) -> Vec<DeclBind<'a>> {
        self.names
            .iter()
            .filter_map(|n| {
                let (leaf, _) = n.leaf?;
                let c = n.at.and_then(|c| self.ucarriers.get(c as usize));
                Some(DeclBind {
                    leaf,
                    kind: n.kind,
                    at: c.map(|c| (c.lo, c.hi)),
                })
            })
            .collect()
    }

    /// Q-NAMERES S5.4: the block declarations, for the shape each declarator writes.
    pub(super) fn block_decls(&self) -> impl Iterator<Item = &'a ast::NetVarDecl> + '_ {
        self.decls.iter().map(|d| d.decl)
    }

    /// DECL (P02): does a carrier of this record — the root included — declare `s` in the block
    /// name space? `None`: a name of it that declares no data spells `s`, or a spelling is escaped.
    pub(crate) fn declares_in(&self, s: &str) -> Option<bool> {
        if self.index.escaped {
            return None;
        }
        let Some(ds) = self.index.named.get(s) else {
            return Some(false);
        };
        let mut data = false;
        for d in ds {
            match self.names.get(d.0 as usize).map(|n| captures(n.kind)) {
                Some(Some(true)) => data = true,
                Some(Some(false)) => return None,
                Some(None) | None => {}
            }
        }
        Some(data)
    }

    /// GUARD (P03): `Some(())` when a flat test of `s` over this value is the lexical one — no
    /// declaration of `s` in it, and every use spelled `s` binds outside it, none a tail.
    pub(crate) fn guard_pre(&self, s: &str) -> Option<()> {
        match self.declares_in(s) {
            Some(false) => {}
            Some(true) | None => return None,
        }
        for (k, u) in (0u32..).zip(&self.uses) {
            if u.leaf.name != s {
                continue;
            }
            match pos_class(u.pos, u.seg) {
                PosClass::Tail => return None,
                PosClass::Var | PosClass::CallHead => match self.bind(&UseIx(k)) {
                    Binds::Outside => {}
                    Binds::Decl(_) | Binds::Unruled(_) => return None,
                },
                PosClass::Other | PosClass::DeclName => {}
            }
        }
        Some(())
    }

    /// The declaration side of a flat view (P26 / P27): no escaped spelling ; per spelling at most
    /// one data declaration of the block name space, none spelled like a `header` name, and none
    /// sharing its spelling with a name of the space that declares no data (a label, a type, a task).
    fn decls_flat(&self, header: &Header<'_>) -> Option<()> {
        if self.index.escaped {
            return None;
        }
        for (s, ds) in &self.index.named {
            let mut data = 0u32;
            let mut other = 0u32;
            for d in ds {
                match self.names.get(d.0 as usize).map(|n| captures(n.kind)) {
                    Some(Some(true)) => data += 1,
                    Some(Some(false)) => other += 1,
                    Some(None) | None => {}
                }
            }
            if data > 1 || (data == 1 && (other > 0 || header.has(s))) {
                return None;
            }
        }
        Some(())
    }

    /// GUARD-SET (P26): `Some(())` when a flat name set over this value plus `header` (the routine's
    /// own names) is the lexical one: the declaration side is flat (`decls_flat`), every Var /
    /// CallHead use of a declared spelling binds its declaration, every use of a header spelling
    /// binds outside the value, and none of either is a tail.
    fn flat_exact(&self, header: &Header<'_>) -> Option<()> {
        self.decls_flat(header)?;
        for (k, u) in (0u32..).zip(&self.uses) {
            let s = u.leaf.name.as_str();
            let declared = self.index.named.get(s);
            if declared.is_none() && !header.has(s) {
                continue;
            }
            match pos_class(u.pos, u.seg) {
                PosClass::Tail => return None,
                PosClass::Var | PosClass::CallHead => {
                    let none: &[DeclIx] = &[];
                    let ds = declared.map_or(none, Vec::as_slice);
                    if self.binds_in(&UseIx(k), ds)? != declared.is_some() {
                        return None;
                    }
                }
                PosClass::Other | PosClass::DeclName => {}
            }
        }
        Some(())
    }

    /// Does a declaration row set hold a data declaration (R1')?
    fn has_data(&self, ds: &[DeclIx]) -> bool {
        ds.iter().any(|d| {
            self.names
                .get(d.0 as usize)
                .is_some_and(|n| captures(n.kind) == Some(true))
        })
    }

    /// Do this record and `o` both hold a data declaration of one spelling?
    fn shares_data(&self, o: &BodyDecls<'_>) -> bool {
        self.index.named.iter().any(|(s, ds)| {
            self.has_data(ds) && o.index.named.get(s).is_some_and(|od| o.has_data(od))
        })
    }

    /// P12 (a slice, D-ALL): the guard of `s` holds on every statement's own record.
    pub(crate) fn guard_stmts(stmts: &'a [ast::Stmt], s: &str) -> Option<()> {
        stmts
            .iter()
            .try_for_each(|st| BodyDecls::of(st).guard_pre(s))
    }

    /// DECL-K01 (plan pass 3, RULE-ROW ; a B1a certificate, no B1b answer): does a statement of the
    /// slice declare `s` in a Block / Fork? — a04's asker's own row (stmt_redeclares, proofs.rs:62:
    /// Block / Fork `decls` over the statement tree, K01 only), so it restates that asker on every cell.
    pub(crate) fn declares_stmts_k01(stmts: &'a [ast::Stmt], s: &str) -> Option<bool> {
        Some(stmts.iter().any(|st| {
            BodyDecls::of(st)
                .names
                .iter()
                .any(|n| is_decl_stmt(n.kind) && n.leaf.is_some_and(|(i, _)| i.name == s))
        }))
    }

    /// GUARD-ROOT (plan pass 3, RULE-ROW): `Some(())` when a flat test of `s` over this record is the
    /// lexical one for the record's ROOT declaration of `s` (the asked local of `of_block_parts`, the
    /// formal or the function's name of `of_function` / `of_task`): `s` spells exactly one row, a data
    /// row of the root carrier, no spelling is escaped, and every Var / CallHead use spelled `s` binds
    /// that row, none a tail.
    pub(crate) fn guard_root(&self, s: &str) -> Option<()> {
        if self.index.escaped {
            return None;
        }
        let [d] = self.index.named.get(s)?.as_slice() else {
            return None;
        };
        let n = self.names.get(d.0 as usize)?;
        if captures(n.kind) != Some(true) || n.at != Some(0) {
            return None;
        }
        for (k, u) in (0u32..).zip(&self.uses) {
            if u.leaf.name != s {
                continue;
            }
            match pos_class(u.pos, u.seg) {
                PosClass::Tail => return None,
                PosClass::Var | PosClass::CallHead => match self.bind(&UseIx(k)) {
                    Binds::Decl(x) if x.0 == d.0 => {}
                    Binds::Decl(_) | Binds::Outside | Binds::Unruled(_) => return None,
                },
                PosClass::Other | PosClass::DeclName => {}
            }
        }
        Some(())
    }

    /// GUARD-SET over a ROUTINE record (plan pass 3, RULE-ROW: a15 / a16's askers read the top-level
    /// initializers, H05): the routine's own names are this record's root rows, so no header is added.
    pub(crate) fn flat_exact_routine(&self) -> Option<()> {
        self.flat_exact(&Header::Names(&BTreeSet::new()))
    }

    /// P27 (SK-MOD, D-ALL): the module collectors' flat key (one flattened net per spelling) is
    /// exact — each body's declaration side is flat against the module's declared names (`names`),
    /// and no data spelling is declared in two of the bodies. Uses are not read (the collectors key
    /// declarations by block).
    pub(crate) fn flat_exact_bodies(
        bodies: &[&'a ast::Stmt],
        names: &BTreeSet<String>,
    ) -> Option<()> {
        let h = Header::Names(names);
        let recs: Vec<BodyDecls<'a>> = bodies.iter().map(|b| BodyDecls::of(b)).collect();
        for (i, r) in recs.iter().enumerate() {
            r.decls_flat(&h)?;
            if recs.iter().skip(i + 1).any(|o| r.shares_data(o)) {
                return None;
            }
        }
        Some(())
    }

    /// GUARD-SET (P26) for a routine's body: the flat view over this value plus the routine's own
    /// names (`flat_exact` with the routine's header).
    pub(crate) fn flat_exact_rtn(
        &self,
        ports: &[ast::TfPort],
        body_decls: &[ast::NetVarDecl],
        body_enums: &[ast::TypedefDecl],
        name: Option<&ast::Ident>,
    ) -> Option<()> {
        self.flat_exact(&Header::Routine(ports, body_decls, body_enums, name))
    }
}

// ── §5.2 Q-PKGBLKLEAK: the block-locals whose name means something else in the routine too ──

/// Every occurrence that means a block-local whose name leaks, with the occurrence that declares it.
/// Opaque: it answers with a bool or with the caller's own entry.
#[derive(Default)]
pub(crate) struct BlockLeaks(BTreeMap<ast::UseId, ast::UseId>);

impl BlockLeaks {
    /// Does the occurrence `i` declare or mean one?
    pub(crate) fn holds(&self, i: ast::UseId) -> bool {
        self.0.contains_key(&i)
    }

    /// The caller's entry at the occurrence that declares what `i` means.
    pub(crate) fn meant<'t, V>(
        &self,
        i: ast::UseId,
        own: &'t BTreeMap<ast::UseId, V>,
    ) -> Option<&'t V> {
        own.get(self.0.get(&i)?)
    }
}

impl BodyDecls<'_> {
    /// Does this ROUTINE record use a constant, a variable or a routine that it does not declare and
    /// whose name is one of `names` (`among`), or is none of them?
    pub(crate) fn uses_outer(&self, names: &BTreeSet<String>, among: bool) -> bool {
        (0u32..).zip(&self.uses).any(|(k, u)| {
            let value = match pos_class(u.pos, u.seg) {
                PosClass::Var | PosClass::CallHead => true,
                PosClass::Other => u.pos == IdentPos::CastTargetNamed,
                PosClass::Tail | PosClass::DeclName => false,
            };
            let own = match self.bind(&UseIx(k)) {
                Binds::Decl(_) => true,
                Binds::Outside | Binds::Unruled(_) => false,
            };
            value && !own && names.contains(&u.leaf.name) == among
        })
    }

    /// Add to `out` the block-locals of this ROUTINE record whose name leaks in a flat table: the
    /// routine itself (a formal, a body-top local, the return variable) or a block around it declares
    /// the name too, or a variable's use of the name means something outside the record (a package's
    /// constant). Every block-local of such a name is added. True: one of them is in doubt, an
    /// occurrence is not bound with certainty (a label, §6.21's initializers).
    pub(crate) fn block_leaks(&self, out: &mut BlockLeaks) -> bool {
        // A cast's target, a type, a member and a call are not a variable's use: they stay as they are.
        let mut uses: BTreeMap<&str, Vec<UseIx>> = BTreeMap::new();
        for (k, u) in (0u32..).zip(&self.uses) {
            if let PosClass::Var = pos_class(u.pos, u.seg) {
                uses.entry(&u.leaf.name).or_default().push(UseIx(k));
            }
        }
        let row = |d: &DeclIx| &self.names[d.0 as usize];
        let around = |c: u32| self.ucarriers[c as usize].parent;
        let mut any_doubt = false;
        for (s, rows) in &self.index.named {
            let (mut leaky, mut doubt) = (false, false);
            // A block-local's row -> its declarator, then the uses that bind to it.
            let mut mean: BTreeMap<u32, Vec<ast::UseId>> = BTreeMap::new();
            for (d, r) in rows.iter().map(|d| (d, row(d))) {
                let (true, Some((i, _))) = (is_decl_stmt(r.kind), r.leaf) else {
                    continue;
                };
                mean.insert(d.0, vec![i.id]);
                leaky |= std::iter::successors(r.at.and_then(around), |&c| around(c))
                    .filter_map(|c| self.index.at.get(&(c, *s)))
                    .any(|ds| ds.iter().any(|d| captures(row(d).kind) == Some(true)));
            }
            if mean.is_empty() {
                continue;
            }
            for u in uses.get(s).into_iter().flatten() {
                let i = &self.uses[u.0 as usize].leaf;
                match self.bind(u) {
                    Binds::Decl(d) => {
                        if let Some(m) = mean.get_mut(&d.0) {
                            m.push(i.id);
                        }
                    }
                    Binds::Outside => leaky = true,
                    Binds::Unruled(_) => {
                        leaky = true;
                        doubt = true;
                    }
                }
            }
            if leaky {
                let all = mean.values().flat_map(|m| m.iter().map(|&i| (i, m[0])));
                out.0.extend(all);
                any_doubt |= doubt;
            }
        }
        any_doubt
    }
}
