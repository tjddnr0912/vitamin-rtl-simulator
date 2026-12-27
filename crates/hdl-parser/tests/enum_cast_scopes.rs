//! `T'(x)` where `T` names a constant in one scope and a type in another, with the import inside a
//! generate block (IEEE 1800-2017 §26.3): elaborate refuses such an import, so only the parser's
//! reading shows. A cast to a type carries a signing cast, a size cast does not.

/// The one cast of `src`'s module is a cast to a type.
fn casts_to_a_type(src: &str) -> bool {
    let (toks, le) = hdl_lexer::lex(src);
    assert!(le.is_empty(), "lex errors: {le:?}");
    let (su, errs) = hdl_parser::parse(&toks, src);
    assert!(errs.is_empty(), "parse errors: {errs:?}");
    let ast = format!("{:?}", su.expect("a source unit").items);
    assert!(ast.contains("Cast {"), "{ast}");
    ast.contains("Signing {")
}

/// The module's constant is of an outer scope: the block's import brings a nearer type.
#[test]
fn an_import_in_a_generate_block_is_nearer_than_the_modules_constant() {
    let p = "package p; typedef enum {A, B} c_t; endpackage ";
    let outer = "module m; localparam int c_t = 8; int x; if (1) begin : g import p::*; initial x = c_t'(x); end endmodule";
    assert!(casts_to_a_type(&format!("{p}{outer}")));
    let own = "module m; int x; if (1) begin : g localparam int c_t = 8; import p::*; initial x = c_t'(x); end endmodule";
    assert!(!casts_to_a_type(&format!("{p}{own}")));
}

/// The module's type is of an outer scope: the block's import brings a nearer constant.
#[test]
fn an_import_in_a_generate_block_is_nearer_than_the_modules_type() {
    let r = "package r; localparam int c_t = 8; endpackage ";
    let outer = "module m; typedef enum {A, B} c_t; int x; if (1) begin : g import r::*; initial x = c_t'(x); end endmodule";
    assert!(!casts_to_a_type(&format!("{r}{outer}")));
    let own = "module m; int x; if (1) begin : g typedef enum {A, B} c_t; import r::*; initial x = c_t'(x); end endmodule";
    assert!(casts_to_a_type(&format!("{r}{own}")));
}
