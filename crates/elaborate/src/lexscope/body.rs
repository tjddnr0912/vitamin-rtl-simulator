//! The block declarations of one body (§5.2 Q-LEXWALK): every `begin … end` / `fork … join` of
//! a process or subroutine body (a carrier, with its parent carrier) and every `NetVarDecl` it
//! declares, borrowed from the parsed tree, in visit order.
//!
//! The record is read by the debug-only certifies of `block_local/certify.rs` and by nothing
//! else: each of the four lexical collectors (`collect_block_local_decls_spanned`,
//! `gather_nested_block_locals`, `gather_auto_block_locals`, `decl_scopes`) is a view of it
//! (`agrees_*`), and a derive-serde traversal of the same body counts the same declarations and
//! carriers (`agrees_total`). It holds no name index and no lowering decision.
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
//! array method's `with` expression (With) or a routine definition (Body). An expression is entered
//! by `Expr::for_each_child` and its own name leaves by `Expr::for_each_name_leaf` (hdl-ast's
//! walk.rs, the one place that knows an `ExprKind`'s fields) ; a `DataType`, whose fields are
//! private to hdl-ast, by `walk::data_type_parts` alone. The use side is read by C-USES and
//! C-KINDS (a derive-serde count of the same root) and C-RTN (`rtn_declared_names`). The four
//! views and `agrees_total` read the Block / Fork carriers and their declarations as before.

use hdl_ast as ast;
use hdl_ast::walk::{IdentPos, NameKind, NameLeaf};

/// The block declarations of one body: its carriers and their declaration rows, in visit order ;
/// and its use-side rows (§5.2 Q-SCOPEBIND B1-0).
pub(crate) struct BodyDecls<'a> {
    carriers: Vec<Carrier<'a>>,
    decls: Vec<DeclRow<'a>>,
    /// the use side's carriers: Block, Fork, Sva, With, Body
    ucarriers: Vec<UCarrier>,
    uses: Vec<UseRow<'a>>,
    names: Vec<NameRow<'a>>,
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
}

impl<'a> BodyDecls<'a> {
    fn empty() -> BodyDecls<'a> {
        BodyDecls {
            carriers: Vec::new(),
            decls: Vec::new(),
            ucarriers: Vec::new(),
            uses: Vec::new(),
            names: Vec::new(),
        }
    }

    /// The record of `body` (a `ProceduralBlock`'s, `FunctionDef`'s or `TaskDef`'s `body`).
    pub(crate) fn of(body: &'a ast::Stmt) -> BodyDecls<'a> {
        let mut r = BodyDecls::empty();
        r.descend(body, Self::top());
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
        r
    }

    fn top() -> Cx {
        Cx {
            parent: None,
            up: None,
            live: true,
        }
    }

    fn open_body(&mut self, span: ast::Span) -> Cx {
        let up = self.open_use_carrier(Form::Body, span, &Self::top());
        Cx {
            parent: None,
            up: Some(up),
            live: true,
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
                self.expr(e, cx);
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
                for e in args.iter().chain(constraints) {
                    self.expr(e, &cx);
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
    /// expression of an array method opens a With carrier over its leaves and children ; an
    /// absent iterator is the implicit `item`.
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
        for (pos, leaf) in leaves {
            let decl = pos == IdentPos::ArrayMethodWithExprIterVar;
            match leaf {
                NameLeaf::Ident(i) if decl => self.name_row(NameKind::WithIter, i, pos, &inner),
                NameLeaf::Ident(i) => self.use_ident(i, pos, &inner),
                NameLeaf::Path(p) => self.use_path(p, pos, &inner),
                NameLeaf::Absent => self.names.push(NameRow {
                    kind: NameKind::WithIter,
                    leaf: None,
                    at: inner.up,
                    in_descent: inner.live,
                }),
            }
        }
        e.for_each_child(|_, c| self.expr(c, &inner));
    }

    fn use_ident(&mut self, i: &'a ast::Ident, pos: IdentPos, cx: &Cx) {
        self.uses.push(UseRow {
            leaf: i,
            at: cx.up,
            pos,
            seg: None,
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
