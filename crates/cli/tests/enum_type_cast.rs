//! `e_t'(expr)` for an enum type (IEEE 1800-2017 §6.24.1), backlog
//! `enum-type-cast-refused`: a module's own enum, one imported from a package, the scoped
//! `pkg::e_t'(…)`, every base type, constant contexts, and a constant that hides the type.
//!
//! Oracles: iverilog 13.0 and verilator 5.054, both wherever both run the design. Values
//! with x or z are iverilog's (verilator is 2-state). iverilog refuses a
//! constant named like a visible type; those cells are verilator's alone, and each says so.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run(src: &str) -> (String, String, Option<i32>) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_enumcast_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("t.sv");
    std::fs::write(&f, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(f.to_str().unwrap())
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

fn prints(src: &str, want: &[&str]) {
    let (out, err, code) = run(src);
    assert_eq!(code, Some(0), "{out}{err}");
    let got: Vec<&str> = out
        .lines()
        .filter(|l| !l.starts_with("simulation ended"))
        .collect();
    assert_eq!(got, want, "{err}");
}

/// The backlog's witness (`pa42`) and its imported and module-own twins. Both oracles.
#[test]
fn own_imported_and_scoped() {
    prints(
        "package pa42; typedef logic [9:0] w_t; typedef enum {Q0, Q1, Q2} q_t; endpackage\n\
         module w; import pa42::*; q_t q; int k = 2; initial begin #1 q = q_t'(k); $display(\"%s %0d\", q.name(), q); end endmodule\n\
         module n; import pa42::q_t; q_t q; int k = 1; initial begin #2 q = q_t'(k); $display(\"%0d\", q); end endmodule\n\
         module o; typedef enum {A, B, C} e_t; typedef e_t al_t; e_t e; al_t a; initial begin #3 e = e_t'(2); a = al_t'(1); $display(\"%s %s\", e.name(), a.name()); end endmodule\n\
         module t; pa42::q_t q; w u1(); n u2(); o u3(); initial begin q = pa42::q_t'(2); $display(\"%0d %s %0d\", $bits(pa42::w_t), q.name(), q); end endmodule\n",
        &["10 Q2 2", "Q2 2", "1", "C B"],
    );
}

/// Width, sign and state of every keyword base. Line 1 and 3: verilator (iverilog asserts
/// on this design); line 2: iverilog's x/z rule, 2-state bases read 0.
#[test]
fn every_base_type() {
    prints(
        "module t; typedef enum byte {A0} b_t; typedef enum shortint {B0} s_t; typedef enum longint {C0} l_t; typedef enum integer {D0} i_t;\n\
         typedef enum int unsigned {E0} u_t; typedef enum byte unsigned {F0} bu_t; typedef enum logic {G0} o_t; typedef enum bit {H0} h_t; typedef enum {I0} q_t;\n\
         logic [71:0] v; logic [7:0] z; logic signed [3:0] n;\n\
         initial begin v = 72'hff_8888_9999_aaaa_bbf1; z = 8'bx1z0_1x1z; n = -3;\n\
         $display(\"%h %h %h %h %h %h %h %h %h\", b_t'(v), s_t'(v), l_t'(v), i_t'(v), u_t'(v), bu_t'(v), o_t'(v), h_t'(v), q_t'(v));\n\
         $display(\"%b %b %b %b %b\", b_t'(z), bu_t'(z), i_t'(z), o_t'(z), h_t'(z));\n\
         $display(\"%0d %0d %0d %0d %0d %0d %0d\", b_t'(n), s_t'(n), l_t'(n), i_t'(n), u_t'(n), bu_t'(n), q_t'(n));\n\
         end endmodule\n",
        &[
            "f1 bbf1 88889999aaaabbf1 aaaabbf1 aaaabbf1 f1 1 1 aaaabbf1",
            "01001010 01001010 000000000000000000000000x1z01x1z z 0",
            "-3 -3 -3 -3 4294967293 253 -3",
        ],
    );
}

/// A 2-state vector base: x and z become 0, where the cast kept them (`x1z`), and the
/// operand is evaluated once. Both oracles (verilator with its x as 0).
#[test]
fn two_state_vector_base() {
    prints(
        "module t; typedef enum bit [2:0] {A, B} b_t; typedef enum bit signed [2:0] {C, D} c_t;\n\
         logic [7:0] z = 8'bx1z0_1x1z; logic signed [1:0] n = -1; int cnt = 0; logic [3:0] a = 9, b = 8;\n\
         function int side(int v); cnt++; return v; endfunction\n\
         initial begin #1 $display(\"%b %b\", b_t'(z), c_t'(z)); $display(\"%0d %0d %0d\", b_t'(n), c_t'(n), b_t'(a + b));\n\
         $display(\"%0d %0d\", b_t'(side(5)), cnt); $display(\"%0d %b\", $bits(b_t'(z)), {b_t'(1), c_t'(-1)}); end endmodule\n",
        &["010 010", "7 -1 1", "5 1", "3 001111"],
    );
}

/// The operand runs at the enum's width (`4'd15 + 4'd1` is 16), at run time and as a
/// constant; the constants size ranges, arrays and generate conditions. Both oracles.
#[test]
fn constant_contexts() {
    prints(
        "module t #(parameter N = 1); typedef enum {Q0, Q1, Q2} q_t; localparam q_t P = q_t'(2); localparam R = q_t'(N + 1); localparam S = q_t'(4'shf);\n\
         localparam int L = q_t'(4'd15 + 4'd1); logic [q_t'(3):0] v; q_t arr [0:q_t'(2)]; logic [3:0] a = 15, b = 1;\n\
         typedef enum int {Z = q_t'(5), Y} r_t;\n\
         generate if (q_t'(N) == Q1) begin : g initial #1 $display(\"gen %0d\", $bits(v)); end endgenerate\n\
         initial begin $display(\"%0d %0d %0d %0d %0d %0d\", P, R, S, $size(arr), L, Y); $display(\"%0d\", $bits(R)); #2 $display(\"%0d\", q_t'(a + b));\n\
         case (a) q_t'(15): $display(\"hit\"); default: $display(\"miss\"); endcase end endmodule\n",
        &["2 2 -1 3 16 6", "32", "gen 4", "16", "hit"],
    );
}

/// A negative enum constant in an unsigned expression is extended with zeros (§11.8.2).
/// The constant domain's 64-bit walk answered -2 for the first. Both oracles on the same
/// design with `logic signed` vector types; verilator on this one.
#[test]
fn negative_constant_in_an_unsigned_region() {
    prints(
        "module t; typedef enum {A} q_t; typedef enum byte {B} y_t; localparam [7:0] N200 = 200;\n\
         localparam [63:0] P0 = q_t'(-2) + 64'd0; localparam [63:0] P1 = q_t'(-1) | 64'd0; localparam [31:0] P2 = q_t'(-7) / 32'd2; localparam P3 = q_t'(-7) / 2;\n\
         localparam [31:0] P4 = y_t'(-2) + 16'd0; localparam [15:0] P5 = y_t'(N200) + 16'd0; localparam [15:0] P6 = 1 ? y_t'(-1) : 16'd0; localparam int P7 = y_t'(-7) + 1;\n\
         logic [y_t'(-1) + 16'd0 - 16'd250:0] v;\n\
         initial begin $display(\"%h %h %h %0d\", P0, P1, P2, P3); $display(\"%h %h %h %0d %0d\", P4, P5, P6, P7, $bits(v)); end endmodule\n",
        &[
            "00000000fffffffe 00000000ffffffff 7ffffffc -3",
            "000000fe 00c8 00ff -6 6",
        ],
    );
}

/// An untyped parameter takes the cast's width and sign, from its own value and from an
/// override; from an override the one of a vector typedef too. Verilator; both oracles for the
/// vector types.
#[test]
fn untyped_parameter_takes_the_type() {
    prints(
        "module s #(parameter P = 1, parameter int id = 0); initial #(id) $display(\"%0d %0d %0d\", P, $bits(P), P < 0); endmodule\n\
         module t; typedef enum {A} q_t; typedef enum int unsigned {C} u_t; typedef enum byte {E} y_t; typedef enum bit [2:0] {F} b_t; typedef logic [31:0] w_t;\n\
         s #(q_t'(-2), 1) a(); s #(.P(u_t'(-2)), .id(2)) b(); s #(y_t'(200), 3) c(); s #(b_t'(13), 4) d(); s #(w_t'(-1), 5) e();\n\
         localparam L = u_t'(-2); localparam G = y_t'(3);\n\
         initial begin $display(\"%0d %0d\", $bits(L), $bits(G)); $display(\"%h\", {G, L, 4'h0}); end endmodule\n",
        &[
            "32 8",
            "03fffffffe0",
            "-2 32 1",
            "4294967294 32 0",
            "-56 8 1",
            "5 3 0",
            "4294967295 32 0",
        ],
    );
}

/// A constant declared nearer than an enum with a keyword base hides it, so `T'(x)` is a size
/// cast there: a module's parameter over a `$unit` type, a generate block's `localparam`, a loop
/// genvar, an enum label. After the block the type is back. Verilator.
#[test]
fn a_nearer_constant_hides_the_type() {
    prints(
        "typedef enum {U0, U1} q_t;\n\
         module m1 #(parameter int q_t = 8); logic [31:0] x = 32'h1ff; initial #1 $display(\"%h\", q_t'(x)); endmodule\n\
         module m2; typedef enum {q_t = 3, Z} e_t; logic [31:0] x = 32'h1ff; initial #2 $display(\"%h %h\", q_t'(x), e_t'(x)); endmodule\n\
         module t; logic [31:0] x = 32'h1ff; m1 u1(); m2 u2();\n\
         generate if (1) begin : g localparam int q_t = 8; initial #3 $display(\"%h\", q_t'(x)); end\n\
         for (genvar q_t = 4; q_t < 6; q_t++) begin : h initial #(q_t) $display(\"%h\", q_t'(x)); end endgenerate\n\
         initial #6 $display(\"%h\", q_t'(x)); endmodule\n",
        &["ff", "7 000001ff", "ff", "f", "1f", "000001ff"],
    );
}

/// Over any other type the cast stays the type's, whose constants fold in more places than a
/// size cast by a name does. Where the constant is the type's width both read the same
/// (both oracles, the last line verilator).
#[test]
fn a_constant_of_a_vector_types_width() {
    prints(
        "package cfg; localparam int W = 8; endpackage\n\
         typedef logic [7:0] W; typedef logic [8:0] T;\n\
         module s #(parameter P = 1); initial #1 $display(\"%h %0d\", P, $bits(P)); endmodule\n\
         module m import cfg::W; (); localparam logic [31:0] Q = W'(-3) | 32'd0; localparam C = {W'(5), W'(6)}; localparam int K = $bits(W'(3));\n\
         s #(.P(W'(5))) u(); initial #2 $display(\"%h %h %0d %0d\", Q, C, $bits(C), K); endmodule\n\
         class K #(int T = 9); function logic [15:0] f(logic [15:0] x); return T'(x); endfunction endclass\n\
         module t; m u(); K k; initial begin k = new; #3 $display(\"%h\", k.f(16'habcd)); end endmodule\n",
        &["05 8", "000000fd 0506 16 8", "01cd"],
    );
    // The same for an enum over a vector.
    prints(
        "package cfg; localparam int W = 8; endpackage\n\
         typedef enum logic [7:0] {A, B} W;\n\
         module m import cfg::W; (); localparam C = {W'(5), W'(6)}; localparam int K = $bits(W'(3)); initial #1 $display(\"%h %0d %0d\", C, $bits(C), K); endmodule\n\
         module t; m u(); endmodule\n",
        &["0506 16 8"],
    );
}

/// The same over package imports (IEEE 1800-2017 §26.3): a local constant or type is
/// nearer than a wildcard's, in either order, and an import is nearer than `$unit`; an
/// inner type is nearer than an outer constant. Verilator.
#[test]
fn imports_and_inner_types() {
    prints(
        "typedef enum {U0, U1} s_t;\n\
         package p; typedef enum {A, B} q_t; typedef enum byte {C} s_t; endpackage\n\
         package r; localparam int q_t = 8; localparam int s_t = 4; endpackage\n\
         module m1; localparam int q_t = 8; import p::*; logic [31:0] x = 32'h1ff; initial #1 $display(\"%h %h\", q_t'(x), s_t'(x)); endmodule\n\
         module m2; typedef enum {A, B} q_t; import r::*; logic [31:0] x = 32'h1ff; initial #2 $display(\"%h %h\", q_t'(x), s_t'(x)); endmodule\n\
         module m3; import r::q_t; import p::*; logic [31:0] x = 32'h1ff; initial #3 $display(\"%h %h %h\", q_t'(x), p::q_t'(x), r::q_t'(x)); endmodule\n\
         module m4; localparam int q_t = 4; logic [31:0] x = 32'h51ff; if (1) begin : g typedef enum byte {C} q_t; initial #4 $display(\"%h\", q_t'(x)); end\n\
         function automatic [31:0] f(input [31:0] v); typedef enum shortint {A} q_t; f = q_t'(v); endfunction initial #5 $display(\"%h %h\", f(x), q_t'(x)); endmodule\n\
         module t; m1 a(); m2 b(); m3 c(); m4 d(); logic [31:0] x = 32'h1ff; initial #6 $display(\"%h\", s_t'(x)); endmodule\n",
        &[
            "ff ff",
            "000001ff f",
            "ff 000001ff ff",
            "ff",
            "000051ff f",
            "000001ff",
        ],
    );
}

/// The cast sits in a self-determined part and the negative operand is another one. Both oracles.
#[test]
fn a_cast_inside_a_comparison_of_an_unsigned_region() {
    prints(
        "module t; typedef enum {A} q_t;\n\
         localparam logic [39:0] P = ((q_t'(7) != 8'sh80) + (-8'sh80)) / 2;\n\
         initial $display(\"%0d\", P); endmodule\n",
        &["549755813824"],
    );
}

/// A long constant expression around a cast costs its length: with the operands evaluated
/// again at every level, 40 operators would not end. Both oracles.
#[test]
fn a_long_constant_expression_ends() {
    let src = format!(
        "module t; typedef enum {{A}} q_t; function automatic int f(int i); return i * 2; endfunction\n\
         localparam P = q_t'(1){}; initial $display(\"%0d\", P); endmodule\n",
        " + f(2)".repeat(40)
    );
    prints(&src, &["161"]);
}

/// Still refused, never guessed: a class parameter that hides the type (verilator sizes
/// by it), a real operand (verilator rounds it) and a 4-state constant with x bits.
#[test]
fn still_refused() {
    for src in [
        "typedef enum byte {A, B} q_t; class C #(int q_t = 8); function int f(int v); return q_t'(v); endfunction endclass\n\
         module t; C#(4) c; initial begin c = new; $display(\"%h\", c.f(5)); end endmodule\n",
        "module t; typedef enum {A, B} q_t; q_t q; initial begin q = q_t'(0.6); $display(\"%0d\", q); end endmodule\n",
        "module t; typedef enum integer {A, B} q_t; localparam P = q_t'(4'b1x10); initial $display(\"%b\", P); endmodule\n",
    ] {
        let (out, err, code) = run(src);
        assert_eq!(code, Some(1), "{out}{err}");
        assert!(err.contains("VITA-E3009"), "{err}");
    }
}
