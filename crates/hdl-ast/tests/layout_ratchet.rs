//! Q-NAMERES S1 cost fix, the AST layout ratchet. No tool oracle: the sizes are rustc's
//! layout of this crate's types under the pinned toolchain (`rust-toolchain.toml`, rustc
//! 1.85.0, 64-bit targets), measured by `-Zprint-type-sizes` and `size_of` (PREMISE b9-n1
//! fix round 1 and delta D4).
//!
//! `Ident` grew by its `id` (+8) in S1. Two choices keep the hot enums' tag a plain byte and
//! their size where the cost fix measured it (`crates/hdl-ast/src/lib.rs`, the comments
//! above `Stmt` and `ExprKind`):
//!
//! - `#[repr(u8)]` on `ExprKind` and on `Stmt`: without it rustc moves the tag into a
//!   `String` capacity niche, and every `match` decodes it with a 64-bit compare (COSTATTR
//!   Q2). Dropping `ExprKind`'s repr gives (40, 72, 80, 432, 488) ; dropping `Stmt`'s gives a
//!   `Stmt` of 456.
//! - `PkgScoped.pkg: Box<Ident>` (`ExprKind` stays 80, the widest variant is then
//!   `MethodCall`) and `ConcurrentAssert.consequent_clock: Option<Box<Sensitivity>>`
//!   (`Stmt` stays 464, `ConcurrentAssert` is the widest). S1's layout (no repr, no box)
//!   gives a `Stmt` of 472 ; the reprs with neither box give (40, 88, 96, 512, 552).
//!
//! A size that moves is a layout decision: re-measure the cost (COSTATTR's instruction and
//! RSS runs) before re-pinning here.

use std::mem::size_of;

#[test]
fn layout_ratchet() {
    let got = (
        size_of::<hdl_ast::Ident>(),
        size_of::<hdl_ast::ExprKind>(),
        size_of::<hdl_ast::Expr>(),
        size_of::<hdl_ast::Stmt>(),
        size_of::<hdl_ast::ModuleItem>(),
    );
    assert_eq!(
        got,
        (40, 80, 88, 464, 520),
        "(Ident, ExprKind, Expr, Stmt, ModuleItem) sizes"
    );
}
