//! §5.2 Q-LEXWALK: the certifies on hand-built bodies, for the two slots no parser site fills
//! (S1 (b): `For.init` / `For.step` hold an assignment, never a Block), and one hand-built design
//! for the slot no other gate test fills (`DeferredAssert.then_s`, R-LW5) ; each name's spans are
//! its own (N9: >= 2 distinct spans per compared view).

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
