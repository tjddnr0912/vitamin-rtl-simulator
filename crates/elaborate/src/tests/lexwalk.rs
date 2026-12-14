//! §5.2 Q-LEXWALK: the certifies on hand-built bodies, for the two slots no parser site fills
//! (S1 (b): `For.init` / `For.step` hold an assignment, never a Block), and one hand-built design
//! for the slot no other gate test fills (`DeferredAssert.then_s`, R-LW5) ; each name's spans are
//! its own (N9: >= 2 distinct spans per compared view) ; and Q-NAMERES S0 (F-9): the receiver of a
//! `with` array method binds outside the implicit iterator (IEEE 1800-2017 7.12).

use crate::Elaborator;
use hdl_ast as ast;

fn lw_sp(lo: u32, hi: u32) -> ast::Span {
    ast::Span { lo, hi }
}
fn lw_decl(name: &str, lo: u32) -> ast::NetVarDecl {
    ast::NetVarDecl {
        dtype: ast::DataType::new_net(ast::NetVarKind::Reg, false, None, Vec::new()),
        delay: None,
        names: vec![ast::DeclName {
            name: ast::Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: name.to_string(),
                span: lw_sp(lo + 1, lo + 2),
            },
            unpacked: Vec::new(),
            init: None,
            span: lw_sp(lo + 1, lo + 3),
        }],
        lifetime: None,
        class_type: None,
        class_args: Vec::new(),
        const_param: false,
        shape_param: None,
        integral_typedef: false,
        pattern_members: Vec::new(),
        span: lw_sp(lo, lo + 4),
    }
}
fn lw_block(decls: Vec<ast::NetVarDecl>, stmts: Vec<ast::Stmt>, lo: u32, hi: u32) -> ast::Stmt {
    ast::Stmt::Block {
        label: None,
        decls,
        stmts,
        span: lw_sp(lo, hi),
    }
}
fn lw_cond() -> ast::Expr {
    ast::Expr {
        kind: ast::ExprKind::Ident(ast::HierPath {
            segments: vec![ast::Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: "c".to_string(),
                span: lw_sp(2, 3),
            }],
            span: lw_sp(2, 3),
        }),
        span: lw_sp(2, 3),
    }
}

/// `begin int a; for (begin int i; ... end ; c ; begin int s; begin int t; end end) begin int b; end end`
/// — a declaring block in `For.init` and in `For.step` (two deep), beside the loop body's and the
/// outer block's: the certifies agree, the masked carriers are counted (the spike's MASKED_ROWS).
#[test]
fn lexwalk_for_init_and_step_blocks_certify() {
    let for_s = ast::Stmt::For {
        init: Box::new(lw_block(vec![lw_decl("i", 110)], vec![], 100, 199)),
        cond: lw_cond(),
        step: Box::new(lw_block(
            vec![lw_decl("s", 210)],
            vec![lw_block(vec![lw_decl("t", 260)], vec![], 250, 290)],
            200,
            299,
        )),
        body: Box::new(lw_block(vec![lw_decl("b", 310)], vec![], 300, 399)),
        span: lw_sp(90, 400),
    };
    let body = lw_block(vec![lw_decl("a", 20)], vec![for_s], 10, 500);
    Elaborator::certify_body(&body, "unit", 0);
}

/// `module top; reg c; initial assert #0 (c) begin reg t; end else begin reg u; end endmodule`
/// — a declaring block in `DeferredAssert.then_s` and in `.else_s`, elaborated whole, so the
/// certify runs at its own site (`elaborate_instance`) on a process body that holds both: the
/// gate's population for those two slots (§5.2 Q-LEXWALK, R-LW5).
#[test]
fn lexwalk_deferred_action_blocks_certify() {
    let assert_s = ast::Stmt::DeferredAssert {
        region: ast::AssertDefer::Observed,
        cond: lw_cond(),
        then_s: Box::new(lw_block(vec![lw_decl("t", 110)], vec![], 100, 199)),
        else_s: Box::new(lw_block(vec![lw_decl("u", 210)], vec![], 200, 299)),
        span: lw_sp(90, 300),
        directive: ast::AssertDirective::Assert,
    };
    let unit = super::module(
        "top",
        vec![
            super::netvar(ast::NetVarKind::Reg, None, false, &["c"]),
            super::proc_item(ast::ProcKind::Initial, None, assert_s),
        ],
    );
    // the certify's guard reads `had_error`: what the test needs is no error before the site (the
    // action block's own lowering limit, VITA-W3056, is a warning and is not pinned here)
    let sink = super::CollectSink::default();
    let ir = crate::elaborate(&unit, &sink);
    assert!(ir.is_some(), "elaborate returned None");
    assert_eq!(super::err_codes(&sink), Vec::<diag::MsgCode>::new());
}

/// The same shape with `For.init` / `For.step` as plain statements: only the in-descent rows.
#[test]
fn lexwalk_for_without_blocks_certify() {
    let for_s = ast::Stmt::For {
        init: Box::new(ast::Stmt::Null(lw_sp(100, 101))),
        cond: lw_cond(),
        step: Box::new(ast::Stmt::Null(lw_sp(200, 201))),
        body: Box::new(lw_block(vec![lw_decl("b", 310)], vec![], 300, 399)),
        span: lw_sp(90, 400),
    };
    let body = lw_block(vec![lw_decl("a", 20)], vec![for_s], 10, 500);
    Elaborator::certify_body(&body, "unit", 1);
}

// ---------------------------------------------------------------------------------------------
// §5.2 Q-SCOPEBIND B1-0: HT-ROUTE and HT-COVER v1-v4 over HAND-BUILT values (this crate has no
// parser). The pinned sections are read from tests/scope_home.tables by this file's own reader.
// ---------------------------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};

/// The data rows of a pinned section of tests/scope_home.tables (comment and header lines dropped).
fn sb_section(name: &str) -> Vec<Vec<String>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/scope_home.tables");
    let text = std::fs::read_to_string(path).expect("scope_home.tables reads");
    let head = ["== ", name].concat();
    let mut rows = Vec::new();
    let mut inside = false;
    let mut header = false;
    for line in text.lines() {
        if line.starts_with("== ") {
            inside = line == head;
            header = inside;
            continue;
        }
        if !inside || line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        if header {
            header = false;
            continue;
        }
        rows.push(line.split('\t').map(str::to_string).collect());
    }
    assert!(!rows.is_empty(), "section {name} is empty or missing");
    rows
}

/// The pinned non-String position rows [T2.i] and kind keys [T1.k], with each key's boundary class.
#[allow(clippy::type_complexity)] // two pinned sections, std types ; an alias would hide the `String` from H7's census
fn sb_pinned() -> (
    BTreeSet<(String, String, String)>,
    BTreeMap<String, &'static str>,
) {
    let rows = sb_section("AST_T2")
        .into_iter()
        .filter(|r| r[4] != "String")
        .map(|r| (r[0].clone(), r[1].clone(), r[2].clone()))
        .collect();
    let mut keys = BTreeMap::new();
    for r in sb_section("AST_T1") {
        let class = match r[2].as_str() {
            "Stmt" => "Stmt",
            "Expr" => "Expr",
            "FunctionDef" | "TaskDef" | "ProceduralBlock" => "ROOT",
            other => panic!("AST_T1: boundary {other} is no class this test knows"),
        };
        keys.insert([r[0].as_str(), "@", class].concat(), class);
    }
    (rows, keys)
}

/// A span source: every span it hands out is new ; `open` / `close` bracket a node's children.
struct Mk(u32);
impl Mk {
    fn tick(&mut self) -> u32 {
        self.0 += 2;
        self.0
    }
    fn sp(&mut self) -> ast::Span {
        let lo = self.tick();
        lw_sp(lo, lo + 1)
    }
    fn close(&mut self, lo: u32) -> ast::Span {
        let hi = self.tick();
        lw_sp(lo, hi)
    }
    fn id(&mut self, n: &str) -> ast::Ident {
        ast::Ident {
            id: hdl_ast::UseId::UNNUMBERED,
            name: n.to_string(),
            span: self.sp(),
        }
    }
    fn path(&mut self, segs: &[&str]) -> ast::HierPath {
        let lo = self.tick();
        let segments = segs.iter().map(|s| self.id(s)).collect();
        ast::HierPath {
            segments,
            span: self.close(lo),
        }
    }
    fn ex(&mut self, lo: u32, kind: ast::ExprKind) -> ast::Expr {
        ast::Expr {
            kind,
            span: self.close(lo),
        }
    }
    fn var(&mut self, segs: &[&str]) -> ast::Expr {
        let lo = self.tick();
        let p = self.path(segs);
        self.ex(lo, ast::ExprKind::Ident(p))
    }
    fn rg(&mut self, a: &str, b: &str) -> ast::Range {
        let lo = self.tick();
        ast::Range {
            msb: self.var(&[a]),
            lsb: self.var(&[b]),
            span: self.close(lo),
        }
    }
    /// A declaration of `n`: its type holds an identifier in `range` and in a further packed
    /// dimension (the opaque type's two parts, MU-DT) ; `extra` adds a class type and a shape
    /// parameter.
    fn decl(&mut self, n: &str, extra: bool) -> ast::NetVarDecl {
        let lo = self.tick();
        let dtype = ast::DataType::new_net(
            ast::NetVarKind::Logic,
            false,
            Some(self.rg("dw", "dz")),
            vec![self.rg("pw", "pz")],
        );
        let nlo = self.tick();
        let name = self.id(n);
        let init = Some(self.var(&["ini"]));
        let dn = ast::DeclName {
            name,
            unpacked: vec![ast::Dim::Size(self.var(&["un"]))],
            init,
            span: self.close(nlo),
        };
        ast::NetVarDecl {
            dtype,
            delay: None,
            names: vec![dn],
            lifetime: None,
            class_type: extra.then(|| self.id("C1")),
            class_args: Vec::new(),
            const_param: false,
            shape_param: extra.then(|| self.id("S1")),
            integral_typedef: false,
            pattern_members: Vec::new(),
            span: self.close(lo),
        }
    }
    fn sb_carrier(
        &mut self,
        lo: u32,
        fork: bool,
        label: Option<&str>,
        decls: Vec<ast::NetVarDecl>,
        stmts: Vec<ast::Stmt>,
    ) -> ast::Stmt {
        let label = label.map(|l| self.id(l));
        let span = self.close(lo);
        if fork {
            ast::Stmt::Fork {
                label,
                decls,
                stmts,
                join: ast::JoinKind::Join,
                span,
            }
        } else {
            ast::Stmt::Block {
                label,
                decls,
                stmts,
                span,
            }
        }
    }
    /// `x.y = q.r.sum() with (… <iter> …)` — `iter` None is the implicit `item`.
    fn with_assign(&mut self, iter: Option<&str>) -> ast::Stmt {
        let lo = self.tick();
        let lhs = ast::Lvalue::Ident(self.path(&["x", "y"]));
        let elo = self.tick();
        let recv = self.path(&["q", "r"]);
        let method = self.id("sum");
        let iter_var = iter.map(|i| self.id(i));
        let with_expr = self.var(&["wv"]);
        let rhs = self.ex(
            elo,
            ast::ExprKind::ArrayMethodWith(Box::new(ast::ArrayMethodWithExpr {
                recv,
                method,
                iter_var,
                with_expr,
            })),
        );
        ast::Stmt::Blocking {
            lhs,
            delay: None,
            event: None,
            rhs,
            span: self.close(lo),
        }
    }
    fn clock(&mut self) -> ast::Sensitivity {
        let lo = self.tick();
        let expr = self.var(&["clk"]);
        ast::Sensitivity::List(vec![ast::EventExpr {
            edge: ast::Edge::Posedge,
            expr,
            iff: None,
            span: self.close(lo),
        }])
    }
    /// A concurrent assertion that declares the local `local`, names a sequence instance and
    /// assigns the local in a match item.
    fn sva(&mut self, local: &str) -> ast::Stmt {
        let lo = self.tick();
        let clock = self.clock();
        let ilo = self.tick();
        let name = self.id("seq1");
        let antecedent = ast::Sequence::Instance {
            name,
            args: Vec::new(),
            span: self.close(ilo),
        };
        let b = self.var(&["sb"]);
        let assigned = self.id(local);
        let val = self.var(&["sc"]);
        let consequent = ast::Sequence::MatchItem {
            seq: Box::new(ast::Sequence::Boolean(b)),
            assigns: vec![(assigned, val)],
        };
        let vlo = self.tick();
        let vname = self.id(local);
        let local_vars = vec![ast::SvaLocalDecl {
            name: vname,
            width: 4,
            signed: false,
            unsupported_type: false,
            init: None,
            span: self.close(vlo),
        }];
        ast::Stmt::ConcurrentAssert {
            clock,
            disable_iff: None,
            antecedent,
            implication_kind: ast::ImplicationKind::Overlap,
            consequent,
            consequent_clock: None,
            pass: None,
            fail: None,
            prop_expr: None,
            local_vars,
            span: self.close(lo),
        }
    }
    /// `$sb_task(…)` over every expression form whose node holds a name leaf.
    fn names_call(&mut self) -> ast::Stmt {
        let lo = self.tick();
        let name = self.id("$sb_task");
        let mut args = Vec::new();
        let l = self.tick();
        let (t, e) = (
            ast::CastTarget::Named(self.path(&["pk", "t_t"])),
            self.var(&["c0"]),
        );
        args.push(self.ex(
            l,
            ast::ExprKind::Cast {
                target: t,
                expr: Box::new(e),
            },
        ));
        let l = self.tick();
        let t = ast::CastTarget::SigningParam {
            shape_param: self.id("T$s"),
        };
        let e = self.var(&["c1"]);
        args.push(self.ex(
            l,
            ast::ExprKind::Cast {
                target: t,
                expr: Box::new(e),
            },
        ));
        let l = self.tick();
        let (n, a) = (self.path(&["pk", "fn1"]), self.var(&["c2"]));
        args.push(self.ex(
            l,
            ast::ExprKind::Call {
                name: n,
                args: vec![a],
            },
        ));
        let l = self.tick();
        let r = self.var(&["c3"]);
        let m = self.id("atoi");
        args.push(self.ex(
            l,
            ast::ExprKind::MethodCall {
                recv: Box::new(r),
                method: m,
                args: Vec::new(),
            },
        ));
        let l = self.tick();
        let (f, v) = (self.id("fa"), self.var(&["c4"]));
        args.push(self.ex(
            l,
            ast::ExprKind::NamedArg {
                formal: f,
                value: Some(Box::new(v)),
            },
        ));
        let l = self.tick();
        let (pkg, n) = (self.id("pk"), self.id("k1"));
        args.push(self.ex(
            l,
            ast::ExprKind::PkgScoped {
                pkg: Box::new(pkg),
                name: n,
            },
        ));
        let l = self.tick();
        let (n, a) = (self.id("$sb_fn"), self.var(&["c5"]));
        args.push(self.ex(
            l,
            ast::ExprKind::SysCall {
                name: n,
                args: vec![a],
            },
        ));
        let l = self.tick();
        let (n, a, c) = (
            self.path(&["ob", "rz"]),
            self.var(&["c6"]),
            self.var(&["c7"]),
        );
        args.push(self.ex(
            l,
            ast::ExprKind::RandomizeWith(Box::new(ast::RandomizeWithExpr {
                name: n,
                args: vec![a],
                constraints: vec![c],
            })),
        ));
        ast::Stmt::SysTaskCall {
            name,
            args,
            span: self.close(lo),
        }
    }
    /// The statements that hold a name leaf of their own: a user task call, a randomize
    /// statement, an event trigger, a disable — each name two segments.
    fn name_stmts(&mut self) -> Vec<ast::Stmt> {
        let lo = self.tick();
        let (n, a) = (self.path(&["u", "tk"]), self.var(&["c8"]));
        let s1 = ast::Stmt::UserTaskCall {
            name: n,
            args: vec![a],
            span: self.close(lo),
        };
        let lo = self.tick();
        let (n, c) = (self.path(&["ob", "rq"]), self.var(&["c9"]));
        let s2 = ast::Stmt::RandomizeWith {
            name: n,
            args: Vec::new(),
            constraints: vec![c],
            span: self.close(lo),
        };
        let lo = self.tick();
        let n = self.path(&["u", "ev"]);
        let s3 = ast::Stmt::EventTrigger {
            name: n,
            span: self.close(lo),
        };
        let lo = self.tick();
        let n = self.path(&["blk1", "inner"]);
        let s4 = ast::Stmt::Disable {
            target: n,
            span: self.close(lo),
        };
        vec![s1, s2, s3, s4]
    }
    /// A tf-port `name` whose type came from a `parameter type` (a shape parameter).
    fn port(&mut self, name: &str) -> ast::TfPort {
        let lo = self.tick();
        let dtype = ast::DataType::new_tf_port(None, false, Some(self.rg("tw", "tz")));
        let name = self.id(name);
        let default = Some(self.var(&["dflt"]));
        let shape_param = Some(self.id("T$s"));
        ast::TfPort {
            dir: ast::PortDir::Input,
            dir_spelling: ast::TfDirSpelling::Declared,
            dtype,
            name,
            unpacked: Vec::new(),
            default,
            shape_param,
            span: self.close(lo),
        }
    }
    /// An enum, a struct and an alias typedef (the struct and the alias only as hand-built values:
    /// the parser keeps enums alone in `body_enums`).
    fn typedefs(&mut self) -> Vec<ast::TypedefDecl> {
        let lo = self.tick();
        let name = self.id("e_t");
        let base = Some(self.rg("ew", "ez"));
        let label = ast::EnumLabel {
            name: self.id("L1"),
            value: Some(self.var(&["lv"])),
        };
        let e = ast::TypedefDecl {
            name,
            kind: ast::TypedefKind::Enum {
                base,
                signed: false,
                labels: vec![label],
            },
            span: self.close(lo),
        };
        let lo = self.tick();
        let name = self.id("s_t");
        let mlo = self.tick();
        let mname = self.id("m1");
        let mdt = ast::DataType::new_net(
            ast::NetVarKind::Logic,
            false,
            Some(self.rg("mw", "mz")),
            Vec::new(),
        );
        let member = ast::StructMember {
            name: mname,
            dtype: mdt,
            span: self.close(mlo),
        };
        let s = ast::TypedefDecl {
            name,
            kind: ast::TypedefKind::Struct {
                members: vec![member],
            },
            span: self.close(lo),
        };
        let lo = self.tick();
        let name = self.id("a_t");
        let adt = ast::DataType::new_net(
            ast::NetVarKind::Logic,
            false,
            Some(self.rg("aw", "az")),
            Vec::new(),
        );
        let a = ast::TypedefDecl {
            name,
            kind: ast::TypedefKind::Alias { dtype: adt },
            span: self.close(lo),
        };
        vec![e, s, a]
    }
    fn func(
        &mut self,
        lo: u32,
        name: &str,
        ports: Vec<ast::TfPort>,
        body_decls: Vec<ast::NetVarDecl>,
        body_enums: Vec<ast::TypedefDecl>,
        body: ast::Stmt,
    ) -> ast::FunctionDef {
        let name = self.id(name);
        let rp = self.rg("rw", "rz");
        ast::FunctionDef {
            automatic: true,
            dtype: ast::DataType::new_function_return(false, None),
            ret_packed: vec![rp],
            ret_type: ast::ParamType::Implicit,
            ret_two_state: false,
            ret_string: false,
            name,
            ports,
            body_decls,
            body_enums,
            body: Box::new(body),
            span: self.close(lo),
        }
    }
    fn task(
        &mut self,
        lo: u32,
        name: &str,
        ports: Vec<ast::TfPort>,
        body_decls: Vec<ast::NetVarDecl>,
        body: ast::Stmt,
    ) -> ast::TaskDef {
        let name = self.id(name);
        ast::TaskDef {
            automatic: true,
            name,
            ports,
            body_decls,
            body_enums: Vec::new(),
            body: Box::new(body),
            span: self.close(lo),
            is_void_fn: false,
        }
    }
    fn proc_of(&mut self, lo: u32, body: ast::Stmt) -> ast::ProceduralBlock {
        let sensitivity = Some(self.clock());
        ast::ProceduralBlock {
            kind: ast::ProcKind::Always,
            sensitivity,
            body: Box::new(body),
            span: self.close(lo),
        }
    }
    /// `for (<init> ; c ; <step>) <body>`
    fn for_s(&mut self, lo: u32, init: ast::Stmt, body: ast::Stmt) -> ast::Stmt {
        let cond = self.var(&["fc"]);
        let slo = self.tick();
        let step = ast::Stmt::Null(self.close(slo));
        ast::Stmt::For {
            init: Box::new(init),
            cond,
            step: Box::new(step),
            body: Box::new(body),
            span: self.close(lo),
        }
    }
}

/// The hand-built population of HT-COVER: one function with every declared-name key, in descent
/// and (below `For.init`) not, the implicit `item` below the skip ; one task with the implicit
/// `item` in descent ; a process with J4's Expr-below-a-skip shape ; a bare body.
fn sb_cover_values() -> (
    Vec<ast::FunctionDef>,
    Vec<ast::TaskDef>,
    Vec<ast::ProceduralBlock>,
    Vec<ast::Stmt>,
) {
    let mut mk = Mk(1000);
    // function f1
    let flo = mk.tick();
    let ports = vec![mk.port("p1")];
    let body_decls = vec![mk.decl("r1", true)];
    let body_enums = mk.typedefs();
    let blo = mk.tick();
    let d1 = mk.decl("d1", false);
    let mut stmts = Vec::new();
    let klo = mk.tick();
    let inner = mk.with_assign(Some("it1"));
    stmts.push(mk.sb_carrier(klo, true, Some("frk1"), Vec::new(), vec![inner]));
    stmts.push(mk.sva("sv1"));
    stmts.push(mk.names_call());
    stmts.extend(mk.name_stmts());
    // below the skipped route For.init: every Stmt / Expr key again, and the implicit `item`
    let olo = mk.tick();
    let ilo = mk.tick();
    let d2 = mk.decl("d2", false);
    let klo = mk.tick();
    let fk = mk.sb_carrier(klo, true, Some("frk2"), Vec::new(), Vec::new());
    let masked = vec![
        fk,
        mk.sva("sv2"),
        mk.with_assign(Some("it2")),
        mk.with_assign(None),
    ];
    let init = mk.sb_carrier(ilo, false, Some("blk2"), vec![d2], masked);
    let bbl = mk.tick();
    let fbody = mk.sb_carrier(bbl, false, None, Vec::new(), Vec::new());
    stmts.push(mk.for_s(olo, init, fbody));
    let body = mk.sb_carrier(blo, false, Some("blk1"), vec![d1], stmts);
    let f1 = mk.func(flo, "f1", ports, body_decls, body_enums, body);
    // task t1: the implicit `item` in descent
    let tlo = mk.tick();
    let ports = vec![mk.port("q1")];
    let body_decls = vec![mk.decl("r2", false)];
    let blo = mk.tick();
    let w = mk.with_assign(None);
    let body = mk.sb_carrier(blo, false, None, Vec::new(), vec![w]);
    let t1 = mk.task(tlo, "t1", ports, body_decls, body);
    // a process: a `with` below For.init, a declaration in descent
    let plo = mk.tick();
    let blo = mk.tick();
    let d3 = mk.decl("d3", false);
    let olo = mk.tick();
    let ilo = mk.tick();
    let w = mk.with_assign(Some("it3"));
    let init = mk.sb_carrier(ilo, false, None, Vec::new(), vec![w]);
    let bbl = mk.tick();
    let fbody = mk.sb_carrier(bbl, false, None, Vec::new(), Vec::new());
    let fs = mk.for_s(olo, init, fbody);
    let body = mk.sb_carrier(blo, false, None, vec![d3], vec![fs]);
    let p1 = mk.proc_of(plo, body);
    // a bare body
    let blo = mk.tick();
    let d4 = mk.decl("d4", true);
    let s = mk.names_call();
    let b1 = mk.sb_carrier(blo, false, Some("blk4"), vec![d4], vec![s]);
    (vec![f1], vec![t1], vec![p1], vec![b1])
}

type SbRows = BTreeSet<(String, String, String)>;

/// Every value of the population through the certifies at each root form it is.
fn sb_certify_all(
    fs: &[ast::FunctionDef],
    ts: &[ast::TaskDef],
    ps: &[ast::ProceduralBlock],
    bs: &[ast::Stmt],
) {
    for (k, f) in fs.iter().enumerate() {
        Elaborator::certify_function(f, k);
        Elaborator::certify_body(&f.body, "unit-fn", k);
    }
    for (k, t) in ts.iter().enumerate() {
        Elaborator::certify_task(t, k);
        Elaborator::certify_body(&t.body, "unit-task", k);
    }
    for (k, p) in ps.iter().enumerate() {
        Elaborator::certify_proc(p, k);
        Elaborator::certify_body(&p.body, "unit-proc", k);
    }
    for (k, b) in bs.iter().enumerate() {
        Elaborator::certify_body(b, "unit-body", k);
    }
}

/// HT-COVER v1: the position rows and kind keys the serde counter observed == the pinned T2
/// non-String rows and T1 keys. The record's rows carry the same rows and keys: every value runs
/// through C-USES and C-KINDS first, which hold the record's multiset equal to the counter's.
#[test]
fn sb_ht_cover_v1_rows_and_keys_on_both_sides() {
    let (fs, ts, ps, bs) = sb_cover_values();
    sb_certify_all(&fs, &ts, &ps, &bs);
    let (pinned_rows, pinned_keys) = sb_pinned();
    let mut rows: SbRows = BTreeSet::new();
    let mut keys: BTreeSet<String> = BTreeSet::new();
    let mut seen = Vec::new();
    seen.extend(fs.iter().map(Elaborator::sb_seen_function));
    seen.extend(ts.iter().map(Elaborator::sb_seen_task));
    seen.extend(ps.iter().map(Elaborator::sb_seen_proc));
    seen.extend(bs.iter().map(Elaborator::sb_seen_body));
    for (r, k, _, _) in seen {
        rows.extend(
            r.into_iter()
                .map(|(t, v, f)| (t.to_string(), v.to_string(), f)),
        );
        keys.extend(k.into_iter().map(|(key, _)| key));
    }
    let want_keys: BTreeSet<String> = pinned_keys.keys().cloned().collect();
    assert_eq!(rows, pinned_rows, "HT-COVER v1: the position rows observed");
    assert_eq!(keys, want_keys, "HT-COVER v1: the kind keys observed");
}

/// HT-COVER v2-v4: the (key, in_descent) cells computed from the pinned T1 section by its
/// boundary class (Stmt or Expr: true and false ; ROOT: true ; the implicit `item` is a row of its
/// node's key) == the cells the routine roots' records populate ; each met by a WITNESS, a row
/// whose spelling no other declared-name row of the same definition carries. Which spellings a
/// definition's rows carry, and how often, is the counter's (equal to the record's by C-KINDS) ;
/// which cell a row sits in is asked of the record through C-RTN's compare (`sb_holds_*`).
#[test]
fn sb_ht_cover_v2_v4_cells_by_rule_each_with_a_witness() {
    let (fs, ts, _, _) = sb_cover_values();
    let (_, pinned_keys) = sb_pinned();
    let mut want: BTreeSet<(String, bool)> = BTreeSet::new();
    let mut never: BTreeSet<(String, bool)> = BTreeSet::new();
    for (key, class) in &pinned_keys {
        want.insert((key.clone(), true));
        if *class == "ROOT" {
            never.insert((key.clone(), false));
        } else {
            want.insert((key.clone(), false));
        }
    }
    let none = BTreeSet::new();
    let mut met: BTreeSet<(String, bool)> = BTreeSet::new();
    let mut witnessed: BTreeSet<(String, bool)> = BTreeSet::new();
    #[allow(clippy::type_complexity)]
    // per definition: its spellings, its index, its one-cell query
    let mut defs: Vec<(
        Vec<(String, String)>,
        usize,
        Box<dyn Fn(&str, bool, &BTreeSet<String>) -> bool + '_>,
    )> = Vec::new();
    for f in &fs {
        let (_, k, n, _) = Elaborator::sb_seen_function(f);
        defs.push((
            k,
            n,
            Box::new(move |key: &str, d: bool, w: &BTreeSet<String>| {
                Elaborator::sb_holds_function(f, key, d, w)
            }),
        ));
    }
    for t in &ts {
        let (_, k, n, _) = Elaborator::sb_seen_task(t);
        defs.push((
            k,
            n,
            Box::new(move |key: &str, d: bool, w: &BTreeSet<String>| {
                Elaborator::sb_holds_task(t, key, d, w)
            }),
        ));
    }
    for (kinds, implicit, ask) in &defs {
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for (_, sp) in kinds {
            *count.entry(sp.clone()).or_default() += 1;
        }
        *count.entry("item".to_string()).or_default() += implicit;
        for cell in want.iter().chain(never.iter()) {
            if ask(&cell.0, cell.1, &none) {
                continue;
            }
            met.insert(cell.clone());
            let mut cands: BTreeSet<String> = kinds
                .iter()
                .filter(|(k, _)| *k == cell.0)
                .map(|(_, sp)| sp.clone())
                .collect();
            if *implicit > 0 && cell.0 == "ArrayMethodWithExpr.iter_var@Expr" {
                cands.insert("item".to_string());
            }
            // the cell's spellings: the one subset of the key's spellings the record answers to
            let cands: Vec<String> = cands.into_iter().collect();
            assert!(
                cands.len() < 16,
                "a key with {} spellings in one definition",
                cands.len()
            );
            let held: Vec<BTreeSet<String>> = (1u32..1 << cands.len())
                .map(|m| {
                    (0..cands.len())
                        .filter(|i| (m >> i) & 1 == 1)
                        .map(|i| cands[i].clone())
                        .collect()
                })
                .filter(|x: &BTreeSet<String>| ask(&cell.0, cell.1, x))
                .collect();
            assert_eq!(held.len(), 1, "HT-COVER: cell {cell:?} answers to {held:?}");
            if held[0].iter().any(|sp| count[sp] == 1) {
                witnessed.insert(cell.clone());
            }
        }
    }
    let not_run: Vec<_> = want.difference(&met).collect();
    let not_unique: Vec<_> = want
        .iter()
        .filter(|c| met.contains(*c) && !witnessed.contains(*c))
        .collect();
    println!(
        "COVER_CELLS parsed=0 hand_built={} not_run={} not_unique={}",
        want.iter().filter(|c| witnessed.contains(*c)).count(),
        not_run.len(),
        not_unique.len()
    );
    assert!(
        not_run.is_empty(),
        "HT-COVER v3: cells no value populated: {not_run:?}"
    );
    assert!(
        not_unique.is_empty(),
        "HT-COVER v4: cells with no witness: {not_unique:?}"
    );
    assert_eq!(
        met, want,
        "HT-COVER v2: the cells the routine roots populate"
    );
}

/// One value per pinned route: a marker Block in that field of its root.
enum SbRoot {
    F(ast::FunctionDef),
    T(ast::TaskDef),
    P(ast::ProceduralBlock),
    B(ast::Stmt),
}

fn sb_route_values() -> Vec<(SbRoot, ast::Span)> {
    let mut mk = Mk(50_000);
    let mut out = Vec::new();
    let marker = |mk: &mut Mk| {
        let lo = mk.tick();
        let d = mk.decl("mkd", false);
        let s = mk.sb_carrier(lo, false, None, vec![d], Vec::new());
        let sp = s.span();
        (s, sp)
    };
    // the three root routes
    let lo = mk.tick();
    let (m, sp) = marker(&mut mk);
    out.push((
        SbRoot::F(mk.func(lo, "rf", Vec::new(), Vec::new(), Vec::new(), m)),
        sp,
    ));
    let lo = mk.tick();
    let (m, sp) = marker(&mut mk);
    out.push((SbRoot::T(mk.task(lo, "rt", Vec::new(), Vec::new(), m)), sp));
    let lo = mk.tick();
    let (m, sp) = marker(&mut mk);
    out.push((SbRoot::P(mk.proc_of(lo, m)), sp));
    // the statement routes, each a bare body whose root statement holds the marker
    let null = |mk: &mut Mk| {
        let lo = mk.tick();
        ast::Stmt::Null(mk.close(lo))
    };
    for which in 0..19 {
        let lo = mk.tick();
        let (m, sp) = marker(&mut mk);
        let bm = Box::new(m);
        let s = match which {
            0 => mk.sb_carrier(lo, false, None, Vec::new(), vec![*bm]),
            1 => mk.sb_carrier(lo, true, None, Vec::new(), vec![*bm]),
            2 | 3 => {
                let scrutinee = mk.var(&["cs"]);
                let ilo = mk.tick();
                let item = if which == 2 {
                    ast::CaseItem::Default {
                        body: bm,
                        span: mk.close(ilo),
                    }
                } else {
                    let l = mk.var(&["cl"]);
                    ast::CaseItem::Match {
                        labels: vec![l],
                        body: bm,
                        span: mk.close(ilo),
                    }
                };
                ast::Stmt::Case {
                    kind: ast::CaseKind::Case,
                    scrutinee,
                    items: vec![item],
                    span: mk.close(lo),
                }
            }
            4 | 5 => {
                let clock = mk.clock();
                let a = mk.var(&["sa"]);
                let c = mk.var(&["sc"]);
                let (pass, fail) = if which == 4 {
                    (Some(bm), None)
                } else {
                    (None, Some(bm))
                };
                ast::Stmt::ConcurrentAssert {
                    clock,
                    disable_iff: None,
                    antecedent: ast::Sequence::Boolean(a),
                    implication_kind: ast::ImplicationKind::Overlap,
                    consequent: ast::Sequence::Boolean(c),
                    consequent_clock: None,
                    pass,
                    fail,
                    prop_expr: None,
                    local_vars: Vec::new(),
                    span: mk.close(lo),
                }
            }
            6 | 7 => {
                let cond = mk.var(&["dc"]);
                let other = Box::new(null(&mut mk));
                let (then_s, else_s) = if which == 6 { (bm, other) } else { (other, bm) };
                ast::Stmt::DeferredAssert {
                    region: ast::AssertDefer::Observed,
                    cond,
                    then_s,
                    else_s,
                    span: mk.close(lo),
                    directive: ast::AssertDirective::Assert,
                }
            }
            8 => {
                let dlo = mk.tick();
                let v = mk.var(&["dl"]);
                let delay = ast::Delay {
                    values: vec![v],
                    span: mk.close(dlo),
                };
                ast::Stmt::DelayCtrl {
                    delay,
                    body: Some(bm),
                    span: mk.close(lo),
                }
            }
            9 => {
                let ctrl = mk.clock();
                ast::Stmt::EventCtrl {
                    ctrl,
                    body: Some(bm),
                    span: mk.close(lo),
                }
            }
            10..=12 => {
                let cond = mk.var(&["fc"]);
                let (a, b) = (Box::new(null(&mut mk)), Box::new(null(&mut mk)));
                let (init, step, body) = match which {
                    10 => (a, b, bm),
                    11 => (bm, a, b),
                    _ => (a, bm, b),
                };
                ast::Stmt::For {
                    init,
                    cond,
                    step,
                    body,
                    span: mk.close(lo),
                }
            }
            13 => ast::Stmt::Forever {
                body: bm,
                span: mk.close(lo),
            },
            14 | 15 => {
                let cond = mk.var(&["ic"]);
                let (then_s, else_s) = if which == 15 {
                    (bm, None)
                } else {
                    (Box::new(null(&mut mk)), Some(bm))
                };
                ast::Stmt::If {
                    cond,
                    then_s,
                    else_s,
                    span: mk.close(lo),
                    assertion: None,
                }
            }
            16 => {
                let count = mk.var(&["rc"]);
                ast::Stmt::Repeat {
                    count,
                    body: bm,
                    span: mk.close(lo),
                }
            }
            17 => {
                let cond = mk.var(&["wc"]);
                ast::Stmt::Wait {
                    cond,
                    body: Some(bm),
                    span: mk.close(lo),
                }
            }
            _ => {
                let cond = mk.var(&["hc"]);
                ast::Stmt::While {
                    cond,
                    body: bm,
                    span: mk.close(lo),
                }
            }
        };
        out.push((SbRoot::B(s), sp));
    }
    out
}

/// Whether `for_each_nested_stmt`'s descent from `root` reaches the statement of span `sp`.
fn sb_visits(root: &ast::Stmt, sp: ast::Span) -> bool {
    let mut work = vec![root];
    while let Some(s) = work.pop() {
        if s.span() == sp {
            return true;
        }
        let mut next = Vec::new();
        crate::block_local::for_each_nested_stmt(s, |c, _| next.push(c));
        work.extend(next);
    }
    false
}

/// HT-ROUTE: for each pinned statement route [T3.r] one constructed value with a marker Block in
/// that field ; the route is COMPUTED (the serde counter's frames from the nearest statement or
/// root down to the marker) and the multiset of computed routes == the pinned section ; the real
/// `for_each_nested_stmt` reaches each marker iff the real record marks it in_descent.
#[test]
fn sb_ht_route_every_pinned_route_by_a_computed_value() {
    let values = sb_route_values();
    let mut routes: Vec<String> = Vec::new();
    for (root, sp) in &values {
        // the marker's declaration `mkd` is the value's one declared name: the cell it sits in is the
        // record's in_descent of the marker
        let mkd: BTreeSet<String> = ["mkd".to_string()].into_iter().collect();
        let key = "DeclName.name@Stmt";
        let (seen, on, off, visited) = match root {
            SbRoot::F(f) => (
                Elaborator::sb_seen_function(f),
                Elaborator::sb_holds_function(f, key, true, &mkd),
                Elaborator::sb_holds_function(f, key, false, &mkd),
                sb_visits(&f.body, *sp),
            ),
            SbRoot::T(t) => (
                Elaborator::sb_seen_task(t),
                Elaborator::sb_holds_task(t, key, true, &mkd),
                Elaborator::sb_holds_task(t, key, false, &mkd),
                sb_visits(&t.body, *sp),
            ),
            SbRoot::P(p) => (
                Elaborator::sb_seen_proc(p),
                Elaborator::sb_holds_proc(p, key, true, &mkd),
                Elaborator::sb_holds_proc(p, key, false, &mkd),
                sb_visits(&p.body, *sp),
            ),
            SbRoot::B(b) => (
                Elaborator::sb_seen_body(b),
                Elaborator::sb_holds_body(b, key, true, &mkd),
                Elaborator::sb_holds_body(b, key, false, &mkd),
                sb_visits(b, *sp),
            ),
        };
        assert!(
            on != off,
            "HT-ROUTE: the marker's declaration sits in exactly one cell"
        );
        let rec_in = Some(on);
        let route = seen
            .3
            .iter()
            .find(|(_, lo, hi)| *lo == sp.lo && *hi == sp.hi)
            .map(|(r, _, _)| r.clone())
            .expect("the marker's frame is counted");
        assert_eq!(
            rec_in,
            Some(visited),
            "HT-ROUTE {route}: for_each_nested_stmt visits the marker iff the record marks it in_descent"
        );
        routes.push(route);
    }
    routes.sort();
    let mut pinned: Vec<String> = sb_section("AST_ROUTES")
        .into_iter()
        .map(|r| r[0].clone())
        .collect();
    pinned.sort();
    assert_eq!(routes, pinned, "HT-ROUTE: the computed routes");
    // each value runs through the certifies as well
    for (k, (root, _)) in values.iter().enumerate() {
        match root {
            SbRoot::F(f) => Elaborator::certify_function(f, k),
            SbRoot::T(t) => Elaborator::certify_task(t, k),
            SbRoot::P(p) => Elaborator::certify_proc(p, k),
            SbRoot::B(b) => Elaborator::certify_body(b, "route", k),
        }
    }
}

/// S0 F-9 probe (IEEE 1800-2017 §7.12: "The scope for the iterator_argument is the with expression"):
/// `n = <recv>.sum() with (item)` in a function `g`, `<recv>` declared outside it.
fn s0_fn(mk: &mut Mk, recv: &str) -> ast::FunctionDef {
    let flo = mk.tick();
    let blo = mk.tick();
    let slo = mk.tick();
    let lhs = ast::Lvalue::Ident(mk.path(&["n"]));
    let elo = mk.tick();
    let recv = mk.path(&[recv]);
    let method = mk.id("sum");
    let with_expr = mk.var(&["item"]);
    let rhs = mk.ex(
        elo,
        ast::ExprKind::ArrayMethodWith(Box::new(ast::ArrayMethodWithExpr {
            recv,
            method,
            iter_var: None,
            with_expr,
        })),
    );
    let st = ast::Stmt::Blocking {
        lhs,
        delay: None,
        event: None,
        rhs,
        span: mk.close(slo),
    };
    let body = mk.sb_carrier(blo, false, None, Vec::new(), vec![st]);
    mk.func(flo, "g", Vec::new(), Vec::new(), Vec::new(), body)
}

#[test]
fn s0_with_receiver_binds_outside_the_iterator() {
    let mut mk = Mk(7000);
    let g = s0_fn(&mut mk, "item");
    let ctl = s0_fn(&mut mk, "q");
    for (k, f) in [&g, &ctl].into_iter().enumerate() {
        Elaborator::certify_function(f, k);
        Elaborator::certify_body(&f.body, "s0", k);
    }
    let rec = crate::lexscope::BodyDecls::of_function(&g);
    assert_eq!(
        rec.flat_exact_routine(),
        None,
        "S0-A: the receiver `item` binds outside g, not the implicit iterator"
    );
    let r2 = crate::lexscope::BodyDecls::of(&g.body);
    assert_eq!(
        r2.flat_exact_rtn(&g.ports, &g.body_decls, &g.body_enums, Some(&g.name)),
        None,
        "S0-B: the same over of(body) with g's header"
    );
    let c = crate::lexscope::BodyDecls::of_function(&ctl);
    assert_eq!(
        c.flat_exact_routine(),
        Some(()),
        "S0-C control: the with expression's `item` binds the iterator"
    );
}
