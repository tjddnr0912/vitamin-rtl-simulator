//! §5.2 Q-PKGBLKLEAK: a block-local that has the name of an outer declaration is a declaration of its
//! own. The outer one keeps its value, its width and its sign (IEEE 1800-2017 6.21, 23.9, 26.3), in a
//! constant call and in a call at run time.
//!
//! The lanes that run a routine find its variables by name. A design that uses a routine whose
//! block-local shares a name is elaborated a second time with every such local respelled, and that
//! elaboration is taken unless it has an error, a constant call in it lost the value it had, it met a
//! value that another defect decides, or it uses a routine that is left as it is
//! (`elaborate/src/respell.rs`). Else today's answer stands, whole.
//! Every wanted line is what iverilog 13.0 and verilator 5.054 print, except where the test says so.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(0);

fn scratch() -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_blkleak_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).expect("scratch dir");
    d
}

fn vita(d: &Path, args: &[&str]) -> (String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(args)
        .current_dir(d)
        .output()
        .expect("run vita");
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    (s, out.status.code())
}

/// The value lines (`R=..`) of a transcript.
fn values(o: &str) -> Vec<&str> {
    let value = |l: &&str| l.as_bytes().get(1) == Some(&b'=');
    o.lines().filter(value).collect()
}

/// A clean run of `src` with `args`, and its value lines.
fn run(src: &str, args: &[&str], want: &[&str]) -> String {
    let d = scratch();
    std::fs::write(d.join("t.sv"), src).expect("write design");
    let (o, code) = vita(&d, args);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(code, Some(0), "expected a clean run:\n{o}");
    assert_eq!(values(&o), want, "in:\n{o}");
    o
}

fn prints(src: &str, want: &[&str]) {
    run(src, &["t.sv"], want);
}

/// A refused design: exit 1, no value line, the diagnostic `code`.
fn refused(src: &str, code: &str) {
    let d = scratch();
    std::fs::write(d.join("t.sv"), src).expect("write design");
    let (o, rc) = vita(&d, &["t.sv"]);
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(rc, Some(1), "expected a refusal:\n{o}");
    assert!(values(&o).is_empty() && o.contains(code), "in:\n{o}");
}

// ---- the ruling's three witnesses (R10-4 Q3)

/// A localparam: 101 before.
#[test]
fn ruling_pf03() {
    prints(
        r#"package pf3; function automatic int f(int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module t; localparam int L = pf3::f(6); initial begin $display("L=%0d", L); $finish; end endmodule
"#,
        &["L=7"],
    );
}

/// One function in both lanes: 101 101 before.
#[test]
fn ruling_pf07() {
    prints(
        r#"package pf7; function automatic int f(int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module t; int r; localparam int L = pf7::f(6); initial begin r = pf7::f(6); $display("R=%0d %0d", r, L); $finish; end endmodule
"#,
        &["R=7 7"],
    );
}

/// A call at run time: 101 before.
#[test]
fn ruling_pf10() {
    prints(
        r#"package pf10; function automatic int f(int n); int x; x = n; begin : b int x; x = 100; end return x + 1; endfunction endpackage
module t; int r; initial begin r = pf10::f(6); $display("R=%0d", r); $finish; end endmodule
"#,
        &["R=7"],
    );
}

// ---- a constant call: what the block hid comes back: value, width, sign

/// A block-local named like the function.
#[test]
fn return_variable() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); f = n; begin int f; f = 100; n = f; end f = f + n; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=106"],
    );
}

/// A wider 4-state outer.
#[test]
fn four_state_outer() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); logic [7:0] x; x = n; begin logic [3:0] x; x = 15; n = x; end return x * 100 + n; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=615"],
    );
}

/// The outer's sign.
#[test]
fn inner_signed() {
    prints(
        r#"package pk; function automatic int f(logic [7:0] n); logic [7:0] x; x = n; begin logic signed [7:0] x; x = 1; end return x; endfunction endpackage
module top; localparam int L = pk::f(8'hFF); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=255"],
    );
}

/// d6: an unused `byte x` beside an outer `int x = 300`. 0 before ; the name-keyed gate refuses it.
#[test]
fn unused_wide_outer_const() {
    prints(
        r#"package pk; function int g; begin : o int x = 300; begin : i byte x; end g = x; end endfunction endpackage
module top; localparam int L = pk::g(); initial $display("R=%0d", L); endmodule
"#,
        &["R=300"],
    );
}

/// hijack: an unused narrow inner does not set the outer's context width. 1 before.
#[test]
fn unused_narrow_context_const() {
    prints(
        r#"package pk; function [31:0] fv(input logic [7:0] a8, input logic [7:0] b8); logic [31:0] v; begin begin : n logic [7:0] v; end v = a8 * b8; end fv = v; endfunction endpackage
module top; localparam L = pk::fv(8'hFF,8'hFF); initial begin #1 $display("R=%0h", L); end endmodule
"#,
        &["R=fe01"],
    );
}

/// q12: the body's root statement is the enclosing block.
#[test]
fn root_block_is_outer_const() {
    prints(
        r#"package pk; function [31:0] fv(input logic [7:0] a8, input logic [7:0] b8); logic [7:0] v; begin : outer logic [31:0] v; begin : inner logic [7:0] v; end v = a8 * b8; fv = v; end endfunction endpackage
module top; localparam L = pk::fv(8'hFF,8'hFF); initial begin #1 $display("R=%0h", L); end endmodule
"#,
        &["R=fe01"],
    );
}

/// The outer's width decides the read (backlog witness).
#[test]
fn seed_width() {
    prints(
        r#"package q; function automatic logic [7:0] f(input int a); logic [3:0] t; t = 4'd5; begin int t; end f = t; endfunction endpackage
module top; localparam logic [7:0] P = q::f(2); initial begin #1 $display("P=%b", P); end endmodule
"#,
        &["P=00000101"],
    );
}

/// The same, a wider outer.
#[test]
fn narrow_seed() {
    prints(
        r#"package q; function automatic logic [7:0] g(input int a); logic [7:0] t = 8'hff; begin logic [3:0] t; end t[0]=1'b1; t[1]=1'b1; t[2]=1'b1; t[3]=1'b1; return t; endfunction endpackage
module top; localparam logic [7:0] P = q::g(1); initial begin #1 $display("P=%b", P); end endmodule
"#,
        &["P=11111111"],
    );
}

/// The same, a formal.
#[test]
fn narrow_formal() {
    prints(
        r#"package q; function automatic logic [7:0] g(input logic [7:0] t); begin logic [3:0] t; end t[0]=1'b1; t[1]=1'b1; return t; endfunction endpackage
module top; localparam logic [7:0] P = q::g(8'hf0); initial begin #1 $display("P=%b", P); end endmodule
"#,
        &["P=11110011"],
    );
}

/// The parked cell of Q-CONSTSELLSB.
#[test]
fn park_witness() {
    prints(
        r#"package q; function automatic logic [7:0] f(input int a); logic [3:0] t; t = 4'd1; begin logic [3:0] t; t = 4'hF; end f = t; endfunction endpackage
module top; localparam logic [7:0] P = q::f(2); initial begin #1 $display("P=%b", P); end endmodule
"#,
        &["P=00000001"],
    );
}

// ---- a constant call: nested, siblings, loops, branches, exits

/// Three nested declarations.
#[test]
fn three_levels() {
    prints(
        r#"package pk; function automatic int f(int n); int x, y; x = n; y = 0; begin int x; x = 10; begin int x; x = 20; y = y + x; end y = y + x; end y = y + x; return y; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=36"],
    );
}

/// Two sibling blocks, a third one nested.
#[test]
fn sib_deep_const() {
    prints(
        r#"package pk; function automatic int f(input int n); int m; begin int z = 33; m = z; end begin int w; begin int z; m = m * 100 + z; begin int z; z = 9; end m = m * 100 + z; end end return m; endfunction endpackage
module top; localparam int L = pk::f(0); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=330000"],
    );
}

/// An earlier block reads the outer name that a later sibling declares.
#[test]
fn later_sibling_name() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); int x, y; x = n; begin int z = x; y = z; end begin int x = 50; y = y + x; end return y * 100 + x; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=5606"],
    );
}

/// The block runs once per turn: each turn sees the outer value again.
#[test]
fn loop_reentry() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); int x; int s; x = 1; s = 0; for (int i = 0; i < 3; i++) begin s = s + x; begin int x; x = 100 + i; s = s + x; end end return s * 10 + x; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=3061"],
    );
}

/// Blocks under `if` and `else`.
#[test]
fn branch_blocks() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); int x; x = n; if (n > 5) begin int x; x = 40; n = x + 1; end else begin int x; x = 50; n = x + 2; end return x * 1000 + n; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=6041"],
    );
}

/// A `return` out of the block.
#[test]
fn exit_return() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); int x; x = n; begin int x; x = 100; if (n > 5) return x + n; end return x; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=106"],
    );
}

/// A callee that leaves by a `return` after the block.
#[test]
fn exit_return_outer() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int g(input int n); int x; x = n; begin int x; x = 100; if (n > 50) return x; end return x; endfunction function automatic int f(input int n); return g(n) * 10 + g(n + 1); endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=67"],
    );
}

/// Each activation has its own.
#[test]
fn recursion() {
    prints(
        r#"package pk; function automatic int f(int n); int x; x = n; if (n > 0) begin int x; x = f(n - 1); end return x; endfunction endpackage
module top; localparam int L = pk::f(3); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=3"],
    );
}

/// The action of an immediate assertion, as a constant: 101 before.
#[test]
fn assertion_action() {
    prints(
        r#"package pk;
  localparam int W = 8;
  typedef struct packed { int a; int b; } st_t;
  st_t pv = '{40, 2};
  function automatic int g(input int n); return n + 2; endfunction
  function automatic int f(input int n); int r; int x; x = n; assert (n > 50) else begin int x; x = 100; end r = x + 1; return r; endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=7"],
    );
}

// ---- a constant call: the package's and the module's own names

/// A block-local named like a localparam: after the block it is the localparam again.
#[test]
fn package_constant_after_block() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); begin int PP; PP = 100; n = n + PP; end return PP * 1000 + n; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=5106"],
    );
}

/// A package enum's label.
#[test]
fn body_enum_label() {
    prints(
        r#"package pk; typedef enum int {A=1, B=2} e; function automatic int f(int n); begin int A; A = 100; end return A + n; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=7"],
    );
}

/// A module function: 106 before.
#[test]
fn module_parameter_shadowed() {
    prints(
        r#"module top;
localparam int PP = 5; int pv = 5;
function automatic int f(int n); begin int PP; PP = 100; end return PP + n; endfunction
localparam int L = f(6);
initial begin $display("R=%0d", L); end
endmodule
"#,
        &["R=11"],
    );
}

// ---- every way to a constant call

/// Another package's function calls it.
#[test]
fn call_through_package() {
    prints(
        r#"package pk; localparam int PP = 5; int pv = 11; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
package q2; function automatic int g(input int n); return pk::f(n) * 2; endfunction endpackage
module top; localparam int L = q2::g(6); initial #1 $display("L=%0d", L); endmodule
"#,
        &["L=14"],
    );
}

/// The imported spelling: the gate exempts two sibling blocks.
#[test]
fn import_const_lane() {
    prints(
        r#"package pk; localparam int PP = 5; int pv = 11; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end begin int x; x = 50; end return x + 1; endfunction endpackage
module top; import pk::*; localparam int L = f(6); initial #1 $display("L=%0d", L); endmodule
"#,
        &["L=7"],
    );
}

/// The same in a module: 51 before.
#[test]
fn module_function_two_siblings() {
    prints(
        r#"module top;
localparam int PP = 5; int pv = 5;
function automatic int f(int n); begin int n; n = 100; end begin int n; n = 50; end return n + 1; endfunction
localparam int L = f(6);
initial begin $display("R=%0d", L); end
endmodule
"#,
        &["R=7"],
    );
}

/// The same in `$unit`, the return variable: 50 before.
#[test]
fn unit_function_two_siblings() {
    prints(
        r#"localparam int PP = 5;
function automatic int f(int n); f = n; begin int f; f = 100; end begin int f; f = 50; end endfunction
module top;
localparam int L = f(6);
initial begin $display("R=%0d", L); end
endmodule
"#,
        &["R=6"],
    );
}

/// An interface.
#[test]
fn interface_function() {
    prints(
        r#"package pk; localparam int PP = 5; int pv = 5;
function automatic int f(int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction

endpackage
interface ii; localparam int L = pk::f(6); endinterface
module top;
ii u();
initial begin $display("R=%0d", u.L); end
endmodule
"#,
        &["R=7"],
    );
}

/// A packed range and a generate bound.
#[test]
fn range_and_generate() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; logic [pk::f(6):0] v; genvar i; generate for (i = 0; i < pk::f(2); i++) begin : g initial #(i + 1) $display("R=%0d", i); end endgenerate initial #9 $display("R=%0d", $bits(v)); endmodule
"#,
        &["R=0", "R=1", "R=2", "R=8"],
    );
}

/// A parameter override.
#[test]
fn parameter_override() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module m #(parameter int P = 0) (); initial #1 $display("R=%0d", P); endmodule
module top; m #(.P(pk::f(6))) u(); endmodule
"#,
        &["R=7"],
    );
}

/// A module function that reads its instance's parameter.
#[test]
fn two_instances() {
    prints(
        r#"module m #(parameter int P = 0) (); function automatic int f(input int n); begin int n; n = P; end begin int n; n = 50; end return n + P; endfunction localparam int L = f(6); initial #(P) $display("R=%0d", L); endmodule
module top; m #(.P(1)) a(); m #(.P(2)) b(); endmodule
"#,
        &["R=7", "R=8"],
    );
}

/// 102 101 before.
#[test]
fn array_dimension() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
module top;
  int v;
  logic [pk::f(3):0] a; int m [pk::f(1)];
  initial begin v = 6; #1 $display("R=%0d", $bits(a)); $display("R=%0d", $size(m)); end
endmodule
"#,
        &["R=5", "R=2"],
    );
}

/// A repeat count and a replication in a statement.
#[test]
fn repeat_count() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
module top;
  int v;
  int c;
  initial begin v = 6; #1 c = 0; repeat (pk::f(2)) c++; $display("R=%0d", c); $display("R=%0d", {pk::f(1){1'b1}}); end
endmodule
"#,
        &["R=3", "R=3"],
    );
}

// ---- a call at run time: value, width, sign, type

/// A block-local named like the function, at run time and as a constant: 51 51 before.
#[test]
fn named_like_the_function() {
    prints(
        r#"package pk;
  function automatic int f(input int n); f = n; begin int f; f = 50; end f = f + 1; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=7", "R=7"],
    );
}

/// Nothing names the return variable after the block: 50 50 before.
#[test]
fn named_like_the_function_no_return() {
    prints(
        r#"package pk;
  function automatic int f(input int n); f = n; begin int f; f = 50; end endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=6", "R=6"],
    );
}

/// 106 106 before.
#[test]
fn named_like_a_formal() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int r; r = n; begin int n; n = 50; r = r + n; end return r + n; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=62", "R=62"],
    );
}

/// The outer keeps its sign: 2 2 before.
#[test]
fn inner_unsigned() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n - 9; begin int unsigned x; x = 5; end return (x < 2) ? 1 : 2; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=1", "R=1"],
    );
}

/// The outer keeps its width: 5 5 before.
#[test]
fn inner_narrow() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n + 300; begin byte x; x = 5; end return x; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=306", "R=306"],
    );
}

/// 5 5 before.
#[test]
fn inner_wide() {
    prints(
        r#"package pk;
  function automatic int f(input int n); byte x; x = n + 300; begin int x; x = 5; end return x; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=50", "R=50"],
    );
}

/// 200 before.
#[test]
fn outer_real() {
    prints(
        r#"package pk;
  function automatic int f(input int n); real x; x = n / 4.0; begin int x; x = 100; end return int'(x * 2.0); endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=3"],
    );
}

/// 6382377 before.
#[test]
fn outer_string() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; real z; x = n; z = 1.5; begin string x; real z; x = "abc"; z = 99.0; end return x + int'(z * 2.0); endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=9"],
    );
}

/// The outer one is declared and never used: at run time the inner one had its width, 50 306 before.
#[test]
fn outer_never_used_narrow() {
    prints(
        r#"package pk;
  localparam byte PP = 5;
  function automatic int f(input int n); byte x; int r; begin int x; x = n + 300; r = x; end return r; endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=306", "R=306"],
    );
}

/// And its sign: 2 1 before.
#[test]
fn outer_never_used_unsigned() {
    prints(
        r#"package pk;
  localparam byte PP = 5;
  function automatic int f(input int n); int unsigned x; int r; begin int x; x = n - 9; r = (x < 2) ? 1 : 2; end return r; endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=1", "R=1"],
    );
}

/// 44 300 before.
#[test]
fn formal_never_used() {
    prints(
        r#"package pk;
  localparam byte PP = 5;
  function automatic int f(input int n, input byte m = 1); int r; begin int m; m = 300; r = m; end return r; endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=300", "R=300"],
    );
}

/// 101 101 before.
#[test]
fn time_return() {
    prints(
        r#"package pk;
  function automatic time f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=7", "R=7"],
    );
}

/// A `real` result of a static function that is lowered as a frame starts each call at 0.0, not at
/// what the last call left there.
#[test]
fn a_real_result_starts_each_call_anew() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function real rr(input int n); int i; for (i = 0; i < n; i = i + 1) if (i > 5) rr = i + 0.5; endfunction
endpackage
module top; int v;
  initial begin v = 7; #1 $display("R=%0d", pk::f(v)); $display("R=%0.1f", pk::rr(v)); v = 3; $display("R=%0.2f", pk::rr(v) + 1.25); end
endmodule
"#,
        &["R=8", "R=6.5", "R=1.25"],
    );
}

/// The same for a four-state result, which starts at x (IEEE 1800-2017 6.8, Table 6-7). iverilog 13.0
/// prints the lines ; verilator 5.054, which has two states, prints 00000000 for the last.
#[test]
fn a_four_state_result_starts_each_call_at_x() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function logic [7:0] fl(input int n); int i; for (i = 0; i < n; i = i + 1) if (i > 5) fl = i; endfunction
endpackage
module top; int v;
  initial begin v = 7; #1 $display("R=%0d", pk::f(v)); $display("R=%b", pk::fl(v));
    v = 3; $display("R=%b", pk::fl(v)); end
endmodule
"#,
        &["R=8", "R=00000110", "R=xxxxxxxx"],
    );
}

/// `$bits` of the inner and of the outer one: 64 before.
#[test]
fn bits_of_both() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin byte x; x = $bits(x); end return x + $bits(x); endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=38"],
    );
}

/// A struct member spelled like the block-local is no use of it: 118 before.
#[test]
fn member_of_that_name() {
    prints(
        r#"package pk;
  typedef struct packed { logic [7:0] x; logic [7:0] y; } st;
  function automatic int f(input int n); int x; st s; x = n; s.x = n; s.y = 2; begin int x; x = s.x + 50; s.y = x; end return x + s.x + s.y; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=68"],
    );
}

/// `pv.a`: 140 before.
#[test]
fn member_of_a_package_variable() {
    prints(
        r#"package pk;
  localparam int W = 8;
  typedef struct packed { int a; int b; } st_t;
  st_t pv = '{40, 2};
  function automatic int g(input int n); return n + 2; endfunction
  function automatic int f(input int n); int r; int a; a = n; begin int a; a = 100; end r = pv.a + a; return r; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=46"],
    );
}

/// 86 before.
#[test]
fn enum_label() {
    prints(
        r#"package pk;
  typedef enum int { A = 3, B = 5 } en;
  function automatic int f(input int n); int r; r = A; begin int A; A = 40; r = r + A; end return r + A + n; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=52"],
    );
}

/// 9 before.
#[test]
fn enum_method() {
    prints(
        r#"package pk;
  typedef enum int { A = 3, B = 5 } en;
  function automatic int f(input int n); en x; x = B; begin en x; x = A; end return x + n; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=11"],
    );
}

/// A default value of a formal: 71 68 before.
#[test]
fn formal_default() {
    prints(
        r#"package pk;
  localparam int K = 4;
  function automatic int f(input int n, input int m = K); int r; r = n; begin int K; K = 60; r = r + 1; end return r + m + K; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(v, 1)); end
endmodule
"#,
        &["R=15", "R=12"],
    );
}

/// A module's function: 50 before.
#[test]
fn module_outer_never_used() {
    prints(
        r#"module top;
  function automatic int f(input int n);
    byte x; int r; begin int x; x = n + 300; r = x; end return r;
  endfunction
  int v;
  initial begin v = 6; #1 $display("R=%0d", f(v)); end
endmodule
"#,
        &["R=306"],
    );
}

/// A module's function with an inner variable named like itself: 50 before.
#[test]
fn module_return_never_named() {
    prints(
        r#"module top;
  function automatic int f(input int n);
    begin int f; f = 50; end
  endfunction
  int v;
  initial begin v = 6; #1 $display("R=%0d", f(v)); end
endmodule
"#,
        &["R=0"],
    );
}

/// A static one.
#[test]
fn module_static_return_never_named() {
    prints(
        r#"module top;
  function int f(input int n);
    begin int f; f = 50; end
  endfunction
  int v;
  initial begin v = 6; #1 $display("R=%0d", f(v)); end
endmodule
"#,
        &["R=0"],
    );
}

// ---- a call at run time: nested, siblings, branches, recursion

/// 75 before.
#[test]
fn siblings_and_nested() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int r; r = 0; begin int x; x = 5; r = r + x; end begin int x; x = 7; begin int x; x = 70; end r = r + x; end return r; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=12"],
    );
}

/// 113 113 before.
#[test]
fn four_deep() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 1; begin int x; x = 2; begin int x; x = 3; end x = x + 10; end x = x + 100; end return x; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=6", "R=6"],
    );
}

/// 300 300 before.
#[test]
fn two_declarators() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x, y; x = n; y = 2; begin int x, y; x = 100; y = 200; end return x + y; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=8", "R=8"],
    );
}

/// 36 50 before.
#[test]
fn a_macro_twice() {
    prints(
        r#"`define TMP(v) begin int t; t = v; r = r + t; end
package pk;
  function automatic int f(input int n); int r, t; r = 0; t = n; `TMP(10) `TMP(20) return r + t; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=36", "R=36"],
    );
}

/// 1092 39 before.
#[test]
fn recursion_at_run_time() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; if (n > 0) begin int x; x = f(n - 1); x = x + 1; end return x * 3; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(3)); end
endmodule
"#,
        &["R=18", "R=9"],
    );
}

/// 190 190 before.
#[test]
fn recursion_through_the_block() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; if (n > 0) begin int x; x = f(n - 1); f = x + 2; end else f = 1; f = f + x; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=34", "R=34"],
    );
}

/// 101 100 before.
#[test]
fn return_in_the_block() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; if (n > 90) return x; end return x + 1; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(95)); end
endmodule
"#,
        &["R=7", "R=100"],
    );
}

/// 309 309 before.
#[test]
fn case_labels() {
    prints(
        r#"package pk;
  localparam int K = 2;
  function automatic int f(input int n); int r; r = 0; begin int K; K = 9; r = K; end case (n) K: r = r + 1; K + 4: r = r + 20; default: r = r + 300; endcase return r; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(2)); end
endmodule
"#,
        &["R=29", "R=10"],
    );
}

/// 206 207 before.
#[test]
fn called_in_always_comb() {
    prints(
        r#"package pk;
  int x = 3;
  function automatic int f(input int n); int r; r = n + x; begin int x; x = 100; r = r + x; end return r + x; endfunction
endpackage
module top;
  int v;
  int w; always_comb w = pk::f(v);
  initial begin v = 6; #1 #1 $display("R=%0d", w); v = 7; #1 $display("R=%0d", w); end
endmodule
"#,
        &["R=112", "R=113"],
    );
}

/// 101 101 before.
#[test]
fn static_function() {
    prints(
        r#"package pk;
  function int f(input int n); int x; x = n; begin int x; x = 100; end f = x + 1; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(8)); end
endmodule
"#,
        &["R=7", "R=9"],
    );
}

/// 101 101 before.
#[test]
fn static_function_in_two_modules() {
    prints(
        r#"package pk;
  function int f(input int n); int x; x = n; begin int x; x = 100; end f = x + 1; endfunction
endpackage
module sub(input int a); initial #2 $display("R=%0d", pk::f(a)); endmodule
module top;
  int v;
  sub u(v);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=7", "R=7"],
    );
}

/// `for (int i ..)` beside an outer `i` and an inner one: 12 12 before.
#[test]
fn loop_variable() {
    prints(
        r#"package pk;
  localparam int W = 8;
  function automatic int f(input int n); int i, r; r = 0; i = 50; for (int i = 0; i < 3; i++) begin r = r + i; end begin int i; i = 9; end return r + i; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=53", "R=53"],
    );
}

/// 101 101 101 before.
#[test]
fn static_function_local_kept() {
    prints(
        r#"package pk;
  function int f(input int n);
    int x; x = n; begin int x; x = 100; end f = x + 1;
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(v + 1)); $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=7", "R=8", "R=7"],
    );
}

/// A static function's block-local keeps its value between two calls: 0 9 0 before.
#[test]
fn static_local_kept_between_calls() {
    prints(
        r#"package pk;
  function int f(input int n);
    int x; x = 0; begin int x; if (n > 6) x = 9; f = x; end
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::f(v + 1)); $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=0", "R=9", "R=9"],
    );
}

/// Written at every turn before it is read: 6788 6788 before.
#[test]
fn entered_again_written_first() {
    prints(
        r#"package pk;
  function automatic int f(input int n);
    int x, r; r = 0; x = 5; for (int i = 0; i < 3; i++) begin int x; x = n + i; r = r * 10 + x; end return r * 10 + x;
  endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=6785", "R=6785"],
    );
}

// ---- one function in both lanes, and two functions that must agree

/// The program shows no more than that the constant and the run-time answer are the same: 1 before
/// too, by 101 == 101.
#[test]
fn agree_frame() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; initial begin v = 6; #1 $display("R=%0d", pk::f(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// A static function.
#[test]
fn agree_inline_fold() {
    prints(
        r#"package pk; function int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; initial begin v = 6; #1 $display("R=%0d", pk::f(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// A call with constant arguments in a statement is a run-time call.
#[test]
fn agree_constant_arguments() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", pk::f(6) == L); endmodule
"#,
        &["R=1"],
    );
}

/// A range.
#[test]
fn agree_width() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; logic [pk::f(6)-1:0] a; int v; initial begin v = 6; #1 $display("R=%0d", $bits(a) == pk::f(v)); end endmodule
"#,
        &["R=1"],
    );
}

/// A continuous assignment.
#[test]
fn agree_assign() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; wire ok; assign ok = pk::f(v) == L; initial begin v = 6; #1 $display("R=%0d", ok); end endmodule
"#,
        &["R=1"],
    );
}

/// The constant is a limit in another module.
#[test]
fn agree_through_a_parameter() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module dut #(parameter int D = 6)(input int i, output int o); localparam int LIM = pk::f(D); assign o = (i == LIM) ? 1 : 0; endmodule
module top; int i, o; dut u(i, o); initial begin i = pk::f(6 + 0 * i); #1 $display("R=%0d", o); end endmodule
"#,
        &["R=1"],
    );
}

/// A caller with no block of its own, both ways.
#[test]
fn agree_through_a_caller() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int g(input int k); return f(k) * 2; endfunction endpackage
module top; localparam int L = pk::g(6); int v; initial begin v = 6; #1 $display("R=%0d", pk::g(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// The run-time call is in a task.
#[test]
fn agree_in_a_task() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v, r; task automatic t(input int a, output int b); b = pk::f(a); endtask initial begin v = 6; t(v, r); #1 $display("R=%0d", r == L); end endmodule
"#,
        &["R=1"],
    );
}

/// In a function of the module.
#[test]
fn agree_in_a_module_function() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; function automatic int g(input int a); return pk::f(a); endfunction initial begin v = 6; #1 $display("R=%0d", g(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// In a class method.
#[test]
fn agree_in_a_class_method() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int g(input int a); int y; y = f(a); return y; endfunction function automatic int gs(input int a); return f(a); endfunction endpackage
module top; class C; function int m(input int a); return pk::f(a); endfunction endclass localparam int L = pk::f(6); C c; int v; initial begin v = 6; c = new; #1 $display("R=%0d", c.m(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// In a function of an interface.
#[test]
fn agree_in_an_interface_function() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int g(input int a); int y; y = f(a); return y; endfunction function automatic int gs(input int a); return f(a); endfunction endpackage
interface ifc; function automatic int q(input int a); return pk::f(a); endfunction endinterface
module top; ifc i(); localparam int L = pk::f(6); int v; initial begin v = 6; #1 $display("R=%0d", i.q(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// In a function of a package that imports it.
#[test]
fn agree_in_another_package() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int g(input int a); int y; y = f(a); return y; endfunction function automatic int gs(input int a); return f(a); endfunction endpackage
package qk; import pk::*; function automatic int h(input int a); return f(a) + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; initial begin v = 6; #1 $display("R=%0d", qk::h(v) == L + 1); end endmodule
"#,
        &["R=1"],
    );
}

/// A call with an output is a statement (verilator ; iverilog refuses the program).
#[test]
fn agree_call_statement() {
    prints(
        r#"module top; function automatic int f(input int n); int s; s = 0; for (int i = 0; i < 3; i++) begin int t = t + 1; if (i == 0) t = 10; s = s + t; end return s; endfunction function automatic int h(input int n, output int o); int s; s = 0; for (int i = 0; i < 3; i++) begin int t = t + 1; if (i == 0) t = 10; s = s + t; end o = s; return 0; endfunction localparam int L = f(6); int v, r, z; initial begin v = 6; z = h(v, r); #1 $display("R=%0d", r == L); end endmodule
"#,
        &["R=1"],
    );
}

/// The same in a task (verilator).
#[test]
fn agree_call_statement_in_a_task() {
    prints(
        r#"module top; function automatic int f(input int n); int s; s = 0; for (int i = 0; i < 3; i++) begin int t = t + 1; if (i == 0) t = 10; s = s + t; end return s; endfunction function automatic int h(input int n, output int o); int s; s = 0; for (int i = 0; i < 3; i++) begin int t = t + 1; if (i == 0) t = 10; s = s + t; end o = s; return 0; endfunction localparam int L = f(6); int v, r; task automatic t(input int a, output int b); int z; z = h(a, b); endtask initial begin v = 6; t(v, r); #1 $display("R=%0d", r == L); end endmodule
"#,
        &["R=1"],
    );
}

/// 101 101 before.
#[test]
fn both_lanes_print() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; initial begin v = 6; #1 $display("R=%0d %0d", L, pk::f(v)); end endmodule
"#,
        &["R=7 7"],
    );
}

/// The repaired constant picks the other arm: 101 before.
#[test]
fn generate_picks_another() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function automatic int g(input int n); int x; x = n; begin int x; x = 50; end return x + 1; endfunction
endpackage
module top;
  int v;
  int r; if (pk::f(6) == 7) begin : a initial #1 r = pk::g(v); end else begin : b initial #1 r = pk::f(v); end
  initial begin v = 6; #1 #1 $display("R=%0d", r); end
endmodule
"#,
        &["R=7"],
    );
}

/// 101 8 before.
#[test]
fn two_packages() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
package qk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 50; end return x + 2; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", qk::f(v)); end
endmodule
"#,
        &["R=7", "R=8"],
    );
}

/// Two functions with the same block, one automatic and one static: 0 before.
#[test]
fn two_functions_agree() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function automatic int g(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v) == pk::g(v)); end
endmodule
"#,
        &["R=1"],
    );
}

/// 101 101 1 before.
#[test]
fn const_and_run() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
module top;
  int v;
  localparam int L = pk::f(6);
  initial begin v = 6; #1 $display("R=%0d", L); $display("R=%0d", pk::f(v)); $display("R=%0d", L == pk::f(v)); end
endmodule
"#,
        &["R=7", "R=7", "R=1"],
    );
}

// ---- a task: its variables, its arguments, and the names around it

/// An imported task whose top initializer reads the package's variable: 7 before.
#[test]
fn package_task() {
    prints(
        r#"package p;
  int x = 3;
  task automatic t(output int r);
    int b = x;
    begin
      int x;
      x = 7;
      b = b + x;
    end
    r = b;
  endtask
endpackage
module top;
  import p::t;
  int r;
  initial begin
    t(r);
    $display("R=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("pi2 TIMEOUT"); $finish; end
endmodule
"#,
        &["R=10"],
    );
}

/// A static one, called by another task.
#[test]
fn package_task_static() {
    prints(
        r#"// each callee ; tsc3's shape) ; the top-level initializer reads the package variable x, a nested block declares x
package p;
  int x = 3;
  task automatic leaf(output int r);
    int b = x;
    begin
      int x;
      x = 7;
      b = b + x;
    end
    r = b;
  endtask
  task automatic root(output int r);
    leaf(r);
  endtask
endpackage
module top;
  import p::root;
  int r;
  initial begin
    root(r);
    $display("R=%0d", r);
    #1 $finish;
  end
  initial #50 begin $display("pi2s TIMEOUT"); $finish; end
endmodule
"#,
        &["R=10"],
    );
}

/// A static task binds an input by substitution over its whole body: a block's variable of its name
/// used to be the argument (`static-task-arg-subst`).
#[test]
fn task_argument_static() {
    prints(
        r#"module top;
  int a1;
  task tk(input int a);
    begin int a; a = 7; $display("R=%0d", a); end
  endtask
  initial begin a1 = 3; tk(a1); $display("R=%0d", a1); end
endmodule
"#,
        &["R=7", "R=3"],
    );
}

/// In an automatic task it used to be the input's slot.
#[test]
fn task_argument_automatic() {
    prints(
        r#"module top;
  int a1; int g;
  task automatic tk(input int a);
    begin int a; g = a; a = 7; end
  endtask
  initial begin a1 = 16; tk(a1); $display("R=%0d", g); $display("R=%0d", a1); end
endmodule
"#,
        &["R=0", "R=16"],
    );
}

/// A task of a package.
#[test]
fn task_argument_package() {
    prints(
        r#"package pk;
  task tk(input int a);
    begin int a; a = 7; $display("R=%0d", a); end
  endtask
endpackage
module top;
  import pk::*;
  int a1;
  initial begin a1 = 3; tk(a1); $display("R=%0d", a1); end
endmodule
"#,
        &["R=7", "R=3"],
    );
}

/// A task of a generate block.
#[test]
fn task_argument_generate() {
    prints(
        r#"module top;
  int g;
  if (1) begin : gg
    int a1;
    task tk(input int a);
      begin int a; g = a; a = 257; end
    endtask
    initial begin a1 = 16; tk(a1); $display("R=%0d", g); $display("R=%0d", a1); end
  end
endmodule
"#,
        &["R=0", "R=16"],
    );
}

/// And an automatic one: the input used to be the block's slot there (16 16 before).
#[test]
fn task_argument_automatic_generate() {
    prints(
        r#"module top;
  int g;
  if (1) begin : gg
    int a1;
    task automatic tk(input int a);
      begin int a; g = a; a = 257; end
    endtask
    initial begin a1 = 16; tk(a1); $display("R=%0d", g); $display("R=%0d", a1); end
  end
endmodule
"#,
        &["R=0", "R=16"],
    );
}

/// A static task's own variable, not its input, under a block's variable of that name: the block's int is
/// declared in the block and hides the other (IEEE 1800-2017 23.9). It used to have the four bits of the
/// other, 12. iverilog 13.0 and verilator 5.054 print 300.
#[test]
fn static_task_local_under_a_wider_block_local() {
    prints(
        r#"module top;
  int r;
  task tk(output int o);
    logic [3:0] x;
    begin int x; x = 300; o = x; end
  endtask
  initial begin tk(r); $display("R=%0d", r); end
endmodule
"#,
        &["R=300"],
    );
}

/// The input's four bits used to hold the block's int.
#[test]
fn task_argument_width() {
    prints(
        r#"module top;
  int g;
  task tk(input logic [3:0] a);
    begin int a; a = 257; g = a; end
  endtask
  initial begin tk(4'd3); $display("R=%0d", g); end
endmodule
"#,
        &["R=257"],
    );
}

/// A delay after the block reads the input (`auto-local-input-slot`): the module's gate looks at
/// statements, not at timing controls.
#[test]
fn task_delay_after_the_block() {
    prints(
        r#"module top;
  task automatic tk(input int k);
    begin int k; k = 20; end
    #(k) $display("R=%0t", $time);
  endtask
  initial tk(3);
endmodule
"#,
        &["R=3"],
    );
}

/// A block's variable named like the package's constant used to hide it in the whole routine, so the
/// caller's constant of that name answered (`pkg-local-drops-const`).
#[test]
fn package_constant_in_two_routines() {
    prints(
        r#"package pk;
  localparam int C = 5;
  task tk(output int o);
    begin int C; C = 9; end
    o = C;
  endtask
  function int f(input int n);
    begin int C; C = 9; end
    return C + n;
  endfunction
endpackage
module top;
  import pk::tk; import pk::f;
  localparam int C = 77;
  int c;
  initial begin tk(c); $display("R=%0d", c); $display("R=%0d", f(1)); end
endmodule
"#,
        &["R=5", "R=6"],
    );
}

/// The package's variable read after such a block: the caller's used to answer (`pkg-body-shadow-
/// fallthrough`).
#[test]
fn package_variable_after_the_block() {
    prints(
        r#"package pk;
  int v = 5;
  function automatic int f(input int n);
    begin int v; v = 9; end
    return v + n;
  endfunction
endpackage
module top;
  int v;
  initial begin v = 70; $display("R=%0d", pk::f(1)); end
endmodule
"#,
        &["R=6"],
    );
}

/// Its caller's name sorts before its own, so the caller is lowered before the callee has a body. The
/// call names the callee all the same. 5 before.
#[test]
fn package_task_by_an_earlier_name() {
    prints(
        r#"package p;
  int y = 4;
  task automatic leaf(output int r);
    int b = y;
    begin
      int y;
      y = 5;
      b = b + y;
    end
    r = b;
  endtask
  task automatic by_name(output int r);
    leaf(r);
  endtask
endpackage
module top;
  import p::by_name;
  int r;
  initial begin
    by_name(r);
    #1 $display("R=%0d", r);
  end
endmodule
"#,
        &["R=9"],
    );
}

// ---- the return variable starts a call at its first value in the second elaboration: the leak hid that it does not

/// A static function that adds to its own return variable starts again at every call: 101 0 6 12
/// before.
#[test]
fn static_return() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function int cnt(input int n); cnt = cnt + n; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::cnt(v)); $display("R=%0d", pk::cnt(v)); $display("R=%0d", pk::cnt(v)); end
endmodule
"#,
        &["R=7", "R=6", "R=6", "R=6"],
    );
}

/// 101 6 6 before.
#[test]
fn static_return_written_in_an_arm() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function int last(input int n); if (n > 5) last = n; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); $display("R=%0d", pk::last(v)); $display("R=%0d", pk::last(3)); end
endmodule
"#,
        &["R=7", "R=6", "R=0"],
    );
}

/// No leak, so no second elaboration: the one elaboration starts the return variable as well.
#[test]
fn static_return_without_a_leak() {
    prints(
        r#"package pk;
  function int cnt(input int n); cnt = cnt + n; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::cnt(v)); $display("R=%0d", pk::cnt(v)); end
endmodule
"#,
        &["R=6", "R=6"],
    );
}

/// A 2-state return variable that no statement writes: 0 today by the leaked 0, x in a frame of today
/// without it.
#[test]
fn two_state_return_never_written() {
    prints(
        r#"package pk;
  function automatic int f(input int n);
    if (n > 50) f = 1; begin int f; f = 0; end
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=0"],
    );
}

/// 1 before.
#[test]
fn two_state_return_never_written_hidden() {
    prints(
        r#"package pk;
  function automatic int f(input int n);
    int x; x = n; begin int x; x = 100; end if (x > 50) f = 1;
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=0"],
    );
}

/// A 2-state one: 0 is its value. 51 before.
#[test]
fn inline_two_state_without_a_return_value() {
    prints(
        r#"module top;
  function int f(input int n);
    int x; x = n; begin int f; f = 50; end
  endfunction
  int v, r;
  initial begin v = 6; #1 r = f(v) + 1; $display("R=%0d", r); end
endmodule
"#,
        &["R=1"],
    );
}

/// A function of such a type that always writes its return value is repaired. 2 before.
#[test]
fn enum_return_written() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic e_t f(input int n);
    int x;
    x = 1;
    begin int x; x = n; end
    if (x > 1) f = BC;
    else f = BB;
  endfunction
endpackage
module top;
  int v = 6;
  initial $display("R=%0d", pk::f(v));
endmodule
"#,
        &["R=1"],
    );
}

// ---- an unwritten 4-state variable: in the second elaboration such a call has no value (the interpreter has no x), so today's answer stands

/// The shadowed name itself.
#[test]
fn unwritten_outer() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] t; begin logic [3:0] t; t = 5; end if (t != 5) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// Another variable: the leaked 0 took the arm an x takes.
#[test]
fn unwritten_other_ne() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] u; int t; t = 1; begin int t; t = 0; end if (u != t) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// The same with `==`.
#[test]
fn unwritten_other_eq() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] u; int t; t = 0; begin int t; t = 3; end if (u == t) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// Written on one arm only.
#[test]
fn unwritten_on_one_arm() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] t; if (n > 9) t = 1; begin logic [3:0] t; t = 5; end if (t != 5) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// Written by a select only.
#[test]
fn unwritten_by_a_select() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] t; t[0] = 1; begin logic [3:0] t; t = 5; end if (t != 5) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// Written in a loop that runs no turn.
#[test]
fn unwritten_in_a_loop() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] u; int t; t = 0; for (int i = 0; i < n - 6; i++) u = 0; begin int t; t = 3; end if (u == t) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// Read in a function it calls.
#[test]
fn unwritten_in_a_callee() {
    prints(
        r#"package pk; function automatic int g(input int k); logic [3:0] u; if (u != k) g = 1; else g = 2; endfunction function automatic int f(input int n); int t; t = 1; begin int t; t = 0; end f = g(t); endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// The return variable (verilator ; iverilog refuses the program).
#[test]
fn unwritten_return_hidden() {
    prints(
        r#"package pk; function automatic logic [3:0] f(input int n); begin logic [3:0] f; f = 5; end endfunction endpackage
module top; localparam int L = (pk::f(6) != 5) ? 1 : 2; initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// The leaky function is another one than the one that reads the x.
#[test]
fn caller_reads_x() {
    prints(
        r#"package pk; function automatic int g(input int n); int t; t = 1; begin int t; t = 0; end return t; endfunction function automatic int f(input int n); logic [3:0] u; if (u != g(n)) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// The x goes through a parameter (verilator ; iverilog refuses the program).
#[test]
fn through_a_parameter() {
    prints(
        r#"package pk; function automatic int g(input int n); int t; t = 1; begin int t; t = 0; end return t; endfunction function automatic logic [3:0] h(input int n); if (n > 9) h = 1; endfunction endpackage
module top; localparam logic [3:0] H = pk::h(2); localparam int L = (H != pk::g(6)) ? 1 : 2; initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// A top-level local named like a package constant is unwritten, not the constant.
#[test]
fn top_local_hides_a_constant() {
    prints(
        r#"package pk; localparam int PP = 5; function automatic int f(input int n); logic [3:0] PP; int t; t = 1; begin int t; t = 0; end if (PP != t) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// Both oracles print 7. A constant of another module reads an x, so the whole design keeps today's
/// answer.
#[test]
fn x_elsewhere() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int g(input int k); logic [3:0] u; if (u == k) g = 1; else g = 2; endfunction endpackage
module other; localparam int M = pk::g(0); endmodule
module top; other o(); localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=101"],
    );
}

// ---- every other call that loses its value, in every place that folds one

/// `6 / x` where the leak had put a 1: the second elaboration has an error.
#[test]
fn error_of_the_scope() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// A case label.
#[test]
fn silent_case() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 1; else f = 2; endfunction endpackage
module top; int a; initial begin a = 2; #1 case (a) pk::f(6): $display("R=2"); default: $display("R=0"); endcase end endmodule
"#,
        &["R=2"],
    );
}

/// A cast width.
#[test]
fn silent_cast() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 1; else f = 2; endfunction endpackage
module top; int a; initial begin a = 255; #1 $display("R=%0d", (pk::f(6))'(a)); end endmodule
"#,
        &["R=-1"],
    );
}

/// A generate condition.
#[test]
fn silent_generate() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 1; else f = 2; endfunction endpackage
module top; if (pk::f(6) == 2) begin initial #1 $display("R=2"); end else begin initial #1 $display("R=1"); end endmodule
"#,
        &["R=2"],
    );
}

/// A replication count.
#[test]
fn silent_replicate() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 1; else f = 2; endfunction endpackage
module top; wire [7:0] w = {pk::f(6){2'b01}}; initial #1 $display("R=%b", w); endmodule
"#,
        &["R=00000101"],
    );
}

/// A range.
#[test]
fn silent_width() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 1; else f = 2; endfunction endpackage
module top; logic [pk::f(6):0] v; initial #1 $display("R=%0d", $bits(v)); endmodule
"#,
        &["R=3"],
    );
}

/// A repeat count is left to the run time without a word, where an unwritten 2-state return variable
/// is x.
#[test]
fn decline_repeat() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end if (n / x == 5) f = 3; endfunction endpackage
module top; int c; initial begin c = 0; repeat (pk::f(6) + 2) c++; #1 $display("R=%0d", c); end endmodule
"#,
        &["R=2"],
    );
}

/// The same through a caller with no block of its own.
#[test]
fn decline_caller_repeat() {
    prints(
        r#"package pk; function automatic int g(input int n); int x; x = 0; begin int x; x = 1; end return x; endfunction function automatic int f(input int n); if (n / g(n) == 5) f = 3; endfunction endpackage
module top; int c; initial begin c = 0; repeat (pk::f(6) + 2) c++; #1 $display("R=%0d", c); end endmodule
"#,
        &["R=2"],
    );
}

/// The same in a module.
#[test]
fn decline_module_repeat() {
    prints(
        r#"module top; function automatic int f(input int n); begin int n; n = 0; end begin int n; n = 1; end if (6 / n == 5) f = 3; endfunction int c; initial begin c = 0; repeat (f(0) + 2) c++; #1 $display("R=%0d", c); end endmodule
"#,
        &["R=2"],
    );
}

/// The value is lost in an argument: no body runs.
#[test]
fn arg_repeat() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end return x; endfunction function automatic int h(input int n); if (n == 77) h = 3; endfunction endpackage
module top; int c; initial begin c = 0; repeat (pk::h(6 / pk::f(6)) + 2) c++; #1 $display("R=%0d", c); end endmodule
"#,
        &["R=2"],
    );
}

/// Only the second elaboration makes the call: the other generate arm.
#[test]
fn call_the_scopes_reach_first() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end return x; endfunction function automatic int h(input int n); if (6 / n == 77) h = 3; endfunction endpackage
module top; int c; if (pk::f(6) == 1) begin initial begin c = 2; #1 $display("R=%0d", c); end end else begin initial begin c = 0; repeat (pk::h(0) + 2) c++; #1 $display("R=%0d", c); end end endmodule
"#,
        &["R=2"],
    );
}

/// One call text, with a value in one instance and never in the other.
#[test]
fn call_with_and_without_a_value() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = 0; begin int x; x = 1; end return x; endfunction function automatic int h(input int i, input int v); if (6 / i / v == 77) h = 3; endfunction endpackage
module top; for (genvar i = 1; i >= 0; i--) begin : g int c; initial begin c = 0; repeat (pk::h(i, pk::f(6)) + 2) c++; #1 if (i == 1) $display("R=%0d", c); end end endmodule
"#,
        &["R=2"],
    );
}

// ---- and what does not keep today's answer

/// 2 before.
#[test]
fn written_on_both_arms() {
    prints(
        r#"package pk; function automatic int f(input int n); logic [3:0] u; int t; t = 1; if (n > 9) u = 1; else u = 0; begin int t; t = 0; end if (u != t) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=1"],
    );
}

/// An `integer` loop variable.
#[test]
fn written_by_the_loop_head() {
    prints(
        r#"package pk; function automatic int f(input int n); integer i; int t; t = 1; for (i = 0; i < 3; i = i + 1) begin int t; t = 0; end if (i != 3 * t) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=2"],
    );
}

/// A 4-state return, left by `return`.
#[test]
fn return_is_a_write() {
    prints(
        r#"package pk; function automatic integer f(input int n); int t; t = n; begin int t; t = 100; end return t + 1; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=7"],
    );
}

/// A call that never had a value has none to lose.
#[test]
fn unrelated_body_never_folds() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int bad(input int n); real r; r = n; return r > 2.5 ? 2 : 1; endfunction endpackage
module top; localparam int L = pk::f(6); logic [7:0] v; int c; initial begin v = 8'h04; c = 0; repeat (pk::bad(3)) c++; #1 $display("R=%0d %0d %b", L, c, v[pk::bad(4)]); end endmodule
"#,
        &["R=7 2 1"],
    );
}

/// Nor has one with a run-time argument.
#[test]
fn unrelated_run_time_argument() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int h(input int n); return n; endfunction endpackage
module top; localparam int L = pk::f(6); int i; int c; initial begin i = 1; c = 0; repeat (pk::h(i)) c++; #1 $display("R=%0d", L); end endmodule
"#,
        &["R=7"],
    );
}

/// A function without such a block is called at run time.
#[test]
fn another_function_at_run_time() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction function automatic int h(input int n); return n + 2; endfunction endpackage
module top; localparam int L = pk::f(6); int v; initial begin v = 6; #1 $display("R=%0d %0d", L, pk::h(v)); end endmodule
"#,
        &["R=7 8"],
    );
}

/// The one run-time call is in the generate arm that the repaired constant does not take.
#[test]
fn run_time_arm_not_taken() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); int v; if (L > 50) begin initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end end else begin initial #1 $display("R=%0d", L); end endmodule
"#,
        &["R=7"],
    );
}

/// A module's own function has a frame, but nothing calls it.
#[test]
fn module_constant_only() {
    prints(
        r#"module top; function automatic int f(int n); begin int n; n = 100; end begin int n; n = 50; end return n + 1; endfunction localparam int L = f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=7"],
    );
}

// ---- what the leak hides beside its own fault

/// The same defect, right today: the leaked `int unsigned` made the comparison unsigned.
#[test]
fn unsigned_return_hidden() {
    prints(
        r#"package pk; function automatic int unsigned f(input int n); int m; m = 2; f = 5; begin int unsigned m; m = 2; end if (f - 9 > m) f = 1; else f = 2; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=1"],
    );
}

/// A width that names the package's constant does not fold in a call: no value in the second
/// elaboration. Right today by the leaked width.
#[test]
fn range_by_package_constant() {
    prints(
        r#"package pk;
  localparam int PP = 3;
  function automatic int f(input int n);
    bit [PP:0] x; begin bit [3:0] x; x = 1; end x = n; return x;
  endfunction
endpackage
module top;
  localparam int L = pk::f(100);
  initial begin #1 $display("R=%0d", L); end
endmodule
"#,
        &["R=4"],
    );
}

/// The same: `bit [PP:0] z = x`, and an unused argument reads it.
#[test]
fn unbound_by_package_constant() {
    prints(
        r#"package pk; localparam int PP = 6; function automatic int g(input int k, input int m); if (k > 15) return k; return m; endfunction
function automatic int f(input int n); int x; x = n; begin bit [PP:0] z = x; begin bit [PP:0] z; z = 1; end return g(31, z); end endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=31"],
    );
}

/// An `int unsigned` return of a caller with no block of its own is read as signed (`unsigned-return-
/// read-signed`): such a call has no value in the second elaboration. Both oracles 1.
#[test]
fn unsigned_downstream() {
    prints(
        r#"package pk; function automatic int lim(input int n); int x; x = n; begin int x; x = -100; end return x + 1; endfunction function automatic int unsigned d(input int n); return lim(n) - 20; endfunction endpackage
module top; localparam int L = pk::d(2) > 0; initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=0"],
    );
}

/// A signed `time`: the same defect. Both oracles 1.
#[test]
fn signed_time_beside_a_leak_that_goes() {
    prints(
        r#"package pk; function automatic time signed big(input int n); return -n; endfunction function automatic int lim(input int n); int x; x = n; begin int x; x = 4; end return x + 1; endfunction endpackage
module top; localparam int L = pk::big(6) < pk::lim(2); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=0"],
    );
}

/// 6 > 3 ; the leak makes it -99, and 6 > -99 holds as long as the 6 is read as signed.
#[test]
fn unsigned_beside_a_leak_that_stays() {
    prints(
        r#"package pk; function automatic int unsigned size(input int n); return n; endfunction function automatic int lim(input int n); int x; x = n; begin int x; x = -100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::size(6) > pk::lim(2); int v, r; initial begin v = 2; r = pk::lim(v); #1 $display("R=%0d", L); end endmodule
"#,
        &["R=1"],
    );
}

/// The same in a range.
#[test]
fn unsigned_range_beside_a_leak_that_stays() {
    prints(
        r#"package pk; function automatic int unsigned size(input int n); return n; endfunction function automatic int lim(input int n); int x; x = n; begin int x; x = -100; end return x + 1; endfunction endpackage
module top; logic [(pk::size(6) > pk::lim(2) ? 7 : 3):0] w; int v, r; initial begin v = 2; r = pk::lim(v); #1 $display("R=%0d", $bits(w)); end endmodule
"#,
        &["R=8"],
    );
}

/// -6 < -10 ; the leak makes it 5.
#[test]
fn signed_time_beside_a_leak_that_stays() {
    prints(
        r#"package pk; function automatic time signed big(input int n); return -n; endfunction function automatic int lim(input int n); int x; x = n; begin int x; x = 4; end return x + 1; endfunction endpackage
module top; localparam int L = pk::big(6) < pk::lim(-11); int v, r; initial begin v = -11; r = pk::lim(v); #1 $display("R=%0d", L); end endmodule
"#,
        &["R=0"],
    );
}

/// `#(.P(g(171) / f(5)))`: the fold outside a routine reads no sign (`const-fn-signed-return-
/// unsigned-context`): both oracles 1, 2 with g repaired alone. Right today.
#[test]
fn mixed_sign_override() {
    prints(
        r#"package pk; function automatic byte g(input int n); byte x; x = n; begin byte x; x = 10; end return x; endfunction function automatic byte t(input int n); byte x; x = n; begin byte u; u = 10; end return x; endfunction function automatic bit [11:0] f(input int n); return n; endfunction endpackage
module m #(parameter int P = 0) (); initial #1 $display("R=%0d", P > 0 ? 1 : 2); endmodule
module top; m #(.P(pk::g(171) / pk::f(5))) u(); endmodule
"#,
        &["R=1"],
    );
}

/// A module's static function that writes no return value: folded into its caller it says 0 for the x
/// of a 4-state type (W3056), where its frame says x. Right today: x + 1 into an `int` (6.8) ;
/// iverilog 0, verilator has no x.
#[test]
fn inline_without_a_return_value() {
    prints(
        r#"module top;
  localparam int PP = 14;
  function logic [31:0] f(input bit [7:0] n, input int m);
    bit [7:0] x; bit [3:0] z;
    x = PP < m; z = 18 * (m > n ? 25 : 12); n = z - (x < PP);
    begin int PP; end
  endfunction
  int v, r;
  initial begin v = 6; #1 r = f(v, 7) + 1; $display("R=%0d", r); end
endmodule
"#,
        &["R=0"],
    );
}

/// `(f(3) - w(5)) % w(5)`, both unsigned: 4294967294 % 5 (11.8.1). That walk makes it -2 ; right
/// today, by the leaked 9.
#[test]
fn unsigned_difference() {
    prints(
        r#"package pk;
  function automatic logic [31:0] f(input int n);
    logic [31:0] x; x = n; begin int x; x = 9; end return x;
  endfunction
  function automatic logic [31:0] w(input int n); return n; endfunction
endpackage
module top;
  localparam int P = (pk::f(3) - pk::w(5)) % pk::w(5);
  initial $display("R=%0d", P);
endmodule
"#,
        &["R=4"],
    );
}

/// The same at 64 bits, where the walk's own container is no wider.
#[test]
fn unsigned_difference_64() {
    prints(
        r#"package pk;
  function automatic logic [63:0] f(input int n);
    logic [63:0] x; x = n; begin int x; x = 9; end return x;
  endfunction
  function automatic logic [63:0] w(input int n); return n; endfunction
endpackage
module top;
  localparam int P = (pk::f(3) - pk::w(5)) % pk::w(5);
  initial $display("R=%0d", P);
endmodule
"#,
        &["R=4"],
    );
}

/// `100 / (f(3) - w(5))`: the right operand. -50 there ; right today, by the leaked 900.
#[test]
fn unsigned_divisor() {
    prints(
        r#"package pk;
  function automatic logic [31:0] f(input int n);
    logic [31:0] x; x = n; begin int x; x = 900; end return x;
  endfunction
  function automatic logic [31:0] w(input int n); return n; endfunction
endpackage
module top;
  localparam int P = 100 / (pk::f(3) - pk::w(5));
  initial $display("R=%0d", P);
endmodule
"#,
        &["R=0"],
    );
}

/// `(f(-1) + 5) % 7`: 4294967295 + 5 is 4 at 32 bits (11.6.1). 1 there ; right today, by the leaked
/// 6.
#[test]
fn value_past_its_width() {
    prints(
        r#"package pk;
  function automatic logic [31:0] f(input int n);
    logic [31:0] x; x = n; begin int x; x = 6; end return x;
  endfunction
  function automatic logic [31:0] w(input int n); return n; endfunction
endpackage
module top;
  localparam int P = (pk::f(-1) + 5) % 7;
  initial $display("R=%0d", P);
endmodule
"#,
        &["R=4"],
    );
}

/// `f(6) > 50 ? 8'd253 : y(-3)`, y a byte: the arms are unsigned together (11.4.11). -3 there ; right
/// today, by the leaked 100.
#[test]
fn arm_of_two_signs() {
    prints(
        r#"package pk;
  function automatic logic [31:0] f(input int n);
    logic [31:0] x; x = n; begin int x; x = 100; end return x;
  endfunction
  function automatic logic [31:0] w(input int n); return n; endfunction
  function automatic byte y(input int n); return n; endfunction
endpackage
module top;
  localparam int P = pk::f(6) > 50 ? 8'd253 : pk::y(-3);
  initial $display("R=%0d", P);
endmodule
"#,
        &["R=253"],
    );
}

/// The interpreter holds 64 bits, so an unsigned local of 65 keeps a negative value as it is. The
/// leaked one had eight. In the second elaboration such a variable has no value.
#[test]
fn variable_past_64_bits() {
    prints(
        r#"package pk;
  function automatic int f(input int n);
    logic [64:0] x;
    x = n;
    begin logic [7:0] x; x = n; end
    return x > 5;
  endfunction
endpackage
module top;
  localparam int K = pk::f(-3);
  initial $display("R=%0d", K);
endmodule
"#,
        &["R=1"],
    );
}

/// A formal of 70 bits.
#[test]
fn formal_past_64_bits() {
    prints(
        r#"package pk;
  function automatic int f(input logic [69:0] x);
    begin int x; x = 9; end
    return x > 5;
  endfunction
endpackage
module top;
  localparam int K = pk::f(-3);
  initial $display("R=%0d", K);
endmodule
"#,
        &["R=1"],
    );
}

/// A return of 70 bits, of a function that has no block.
#[test]
fn return_past_64_bits() {
    prints(
        r#"package pk;
  function automatic logic [69:0] w(input int n); return n; endfunction
  function automatic int f(input int n);
    begin int n; n = 7; end
    if (w(n) > 5) return 1;
    return 2;
  endfunction
endpackage
module top;
  localparam int K = pk::f(-3);
  initial $display("R=%0d", K);
endmodule
"#,
        &["R=1"],
    );
}

/// An unwritten variable of an `enum bit [2:0]` type is 0, the enum's first name here (6.8). Right
/// before too, by the leaked 0.
#[test]
fn enum_two_state_local() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic int f(input int n);
    e_t x;
    begin e_t x; x = BA; end
    if (x == BA) return n + 1;
    return 0;
  endfunction
endpackage
module top;
  int v = 6;
  initial $display("R=%0d", pk::f(v));
endmodule
"#,
        &["R=7"],
    );
}

/// The block's variable is the unwritten one.
#[test]
fn enum_two_state_inner() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic int f(input int n);
    e_t x;
    x = BA;
    begin e_t x; if (x == BA) return n + 1; end
    if (x == BB) return 5;
    return 0;
  endfunction
endpackage
module top;
  int v = 6;
  initial $display("R=%0d", pk::f(v));
endmodule
"#,
        &["R=7"],
    );
}

/// A function of such a type that writes no return value for 0.
#[test]
fn enum_two_state_return() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic e_t f(input int n);
    begin e_t f; f = BA; end
    if (n > 0) f = BC;
  endfunction
endpackage
module top;
  int v0 = 0, v6 = 6;
  initial begin $display("R=%0d", pk::f(v0)); $display("R=%0d", pk::f(v6)); end
endmodule
"#,
        &["R=0", "R=2"],
    );
}

/// One that returns the cast of an unknown value: a type of two states makes it a 0 (6.11.2).
#[test]
fn enum_two_state_return_unknown() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic e_t f(input logic [2:0] l);
    f = e_t'(l);
    begin e_t f; f = BA; end
  endfunction
endpackage
module top;
  logic [2:0] l;
  initial $display("R=%0d", pk::f(l));
endmodule
"#,
        &["R=0"],
    );
}

/// And one whose return value has nothing to do with the leaking name: the leaked 6 made it write a
/// 0, 0 is what it returns when it writes nothing.
#[test]
fn enum_two_state_return_skipped() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic e_t f(input int n);
    int x;
    x = 0;
    begin int x; x = n; end
    if (x > 0) f = BA;
  endfunction
endpackage
module top;
  int v = 6;
  initial $display("R=%0d", pk::f(v));
endmodule
"#,
        &["R=0"],
    );
}

/// A formal of such a type, given an unknown value.
#[test]
fn enum_two_state_formal() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic int f(input int n, input e_t x);
    begin e_t x; x = BA; end
    if (x == BA) return n + 1;
    return 0;
  endfunction
endpackage
module top;
  int v = 6;
  logic [2:0] l;
  initial $display("R=%0d", pk::f(v, pk::e_t'(l)));
endmodule
"#,
        &["R=7"],
    );
}

/// Such a variable that is written first. 0 2 before.
#[test]
fn enum_two_state_written() {
    prints(
        r#"package pk;
  typedef enum bit [2:0] {BA, BB, BC} e_t;
  function automatic e_t f(input int n);
    e_t x;
    x = BB;
    begin e_t x; x = BC; end
    if (n > 0) f = x; else f = BA;
  endfunction
endpackage
module top;
  int v0 = 0, v6 = 6;
  initial begin $display("R=%0d", pk::f(v0)); $display("R=%0d", pk::f(v6)); end
endmodule
"#,
        &["R=0", "R=1"],
    );
}

// ---- a routine that is left as it is, and with it the design

/// `int x = x + 1`: its own initializer reads the new variable, and the interpreter has no value for
/// it yet. Both oracles 61.
#[test]
fn own_initializer() {
    prints(
        r#"package pk; function automatic int f(int n); int x, y; x = n; begin int x = x + 1; y = x; end return x * 10 + y; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=77"],
    );
}

/// The same, 4-state: right today by the mask.
#[test]
fn masked_4state() {
    prints(
        r#"package pk; function automatic int f(int n); logic [3:0] x; int y; x = n; begin logic [3:0] x = x & 4'h0; y = x; end return y * 10 + n; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=6"],
    );
}

/// `int b = a, a = 50;`: an earlier initializer reads the name (26.3: the outer one). Both oracles
/// 607.
#[test]
fn two_names_one_declaration() {
    prints(
        r#"package pk; function automatic int f(input int n); int a, b; a = n; b = n + 1; begin int b = a, a = 50; b = b + a; end return a * 100 + b; endfunction endpackage
module top; localparam int L = pk::f(6); initial #1 $display("R=%0d", L); endmodule
"#,
        &["R=5056"],
    );
}

/// `int z = x; int x = 50;`: the same. The oracles split: iverilog at run time 5606, both constant
/// folders 5006.
#[test]
fn later_name_const() {
    prints(
        r#"package pk;
function automatic int f(int n);
int x, y; x = n; begin int z = x; int x = 50; y = z + x; end return y * 100 + x;
endfunction
endpackage
module top; localparam int L = pk::f(6); initial #1 $display("L=%0d", L); endmodule
"#,
        &["L=5650"],
    );
}

/// The second function is a method with the same block: 7 == 7.
#[test]
fn agree_with_a_method() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
class C; function int g(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endclass
module top; localparam int L = pk::f(6); int v; C c; initial begin v = 6; c = new; #1 $display("R=%0d", c.g(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// A method that dispatch alone reaches.
#[test]
fn agree_with_a_virtual_method() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
class A; virtual function int g(input int n); return n + 1; endfunction endclass
class D extends A; virtual function int g(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endclass
module top; localparam int L = pk::f(6); int v; A a; D d; initial begin v = 6; d = new; a = d; #1 $display("R=%0d", a.g(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// A constructor.
#[test]
fn agree_with_a_constructor() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
class C; int q; function new(input int n); int x; x = n; begin int x; x = 100; end q = x + 1; endfunction endclass
module top; localparam int L = pk::f(6); int v; C c; initial begin v = 6; c = new(v); #1 $display("R=%0d", c.q == L); end endmodule
"#,
        &["R=1"],
    );
}

/// A lifetime of its own is lost past slot 63. Right today.
#[test]
fn slot_64() {
    prints(
        r#"package pk; function int g(int n); int x; int v0; int v1; int v2; int v3; int v4; int v5; int v6; int v7; int v8; int v9; int v10; int v11; int v12; int v13; int v14; int v15; int v16; int v17; int v18; int v19; int v20; int v21; int v22; int v23; int v24; int v25; int v26; int v27; int v28; int v29; int v30; int v31; int v32; int v33; int v34; int v35; int v36; int v37; int v38; int v39; int v40; int v41; int v42; int v43; int v44; int v45; int v46; int v47; int v48; int v49; int v50; int v51; int v52; int v53; int v54; int v55; int v56; int v57; int v58; int v59;
 x = n; v0 = n + 0; v1 = n + 1; v2 = n + 2; v3 = n + 3; v4 = n + 4; v5 = n + 5; v6 = n + 6; v7 = n + 7; v8 = n + 8; v9 = n + 9; v10 = n + 10; v11 = n + 11; v12 = n + 12; v13 = n + 13; v14 = n + 14; v15 = n + 15; v16 = n + 16; v17 = n + 17; v18 = n + 18; v19 = n + 19; v20 = n + 20; v21 = n + 21; v22 = n + 22; v23 = n + 23; v24 = n + 24; v25 = n + 25; v26 = n + 26; v27 = n + 27; v28 = n + 28; v29 = n + 29; v30 = n + 30; v31 = n + 31; v32 = n + 32; v33 = n + 33; v34 = n + 34; v35 = n + 35; v36 = n + 36; v37 = n + 37; v38 = n + 38; v39 = n + 39; v40 = n + 40; v41 = n + 41; v42 = n + 42; v43 = n + 43; v44 = n + 44; v45 = n + 45; v46 = n + 46; v47 = n + 47; v48 = n + 48; v49 = n + 49; v50 = n + 50; v51 = n + 51; v52 = n + 52; v53 = n + 53; v54 = n + 54; v55 = n + 55; v56 = n + 56; v57 = n + 57; v58 = n + 58; v59 = n + 59;
 begin int x; end
 begin automatic int q; q = q + 1; x = x + q; end
 return x + (v0+v1+v2+v3+v4+v5+v6+v7+v8+v9+v10+v11+v12+v13+v14+v15+v16+v17+v18+v19+v20+v21+v22+v23+v24+v25+v26+v27+v28+v29+v30+v31+v32+v33+v34+v35+v36+v37+v38+v39+v40+v41+v42+v43+v44+v45+v46+v47+v48+v49+v50+v51+v52+v53+v54+v55+v56+v57+v58+v59) - (v0+v1+v2+v3+v4+v5+v6+v7+v8+v9+v10+v11+v12+v13+v14+v15+v16+v17+v18+v19+v20+v21+v22+v23+v24+v25+v26+v27+v28+v29+v30+v31+v32+v33+v34+v35+v36+v37+v38+v39+v40+v41+v42+v43+v44+v45+v46+v47+v48+v49+v50+v51+v52+v53+v54+v55+v56+v57+v58+v59); endfunction endpackage
module top; int a; initial begin a = 6; #1 $display("R=%0d", pk::g(a)); #1 $display("R=%0d", pk::g(a)); #1 $display("R=%0d", pk::g(a+1)); end endmodule
"#,
        &["R=7", "R=7", "R=8"],
    );
}

/// The method has the function's name.
#[test]
fn method_and_function_agree() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
class C; function int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endclass
module top;
  int v;
  C c;
  initial begin v = 6; #1 c = new; $display("R=%0d", c.f(v) == pk::f(v)); end
endmodule
"#,
        &["R=1"],
    );
}

/// A method that nothing calls.
#[test]
fn method_elsewhere() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
class C; function int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endclass
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=7"],
    );
}

/// The repaired constant picks a routine whose variable in a loop starts anew (IEEE 1800-2017 6.21).
/// verilator 6, iverilog 14.
#[test]
fn second_uses_one_that_starts_anew() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function automatic int k1(input int n); int t; t = 5; for (int i = 0; i < 3; i++) begin int t; if (i == 0) t = n; t = t + 1; k1 = t; end k1 = k1 + t; endfunction
endpackage
module top;
  int v;
  int r; if (pk::f(6) == 7) begin : a initial #1 r = pk::k1(v); end else begin : b initial #1 r = -1; end
  initial begin v = 6; #1 #1 $display("R=%0d", r); end
endmodule
"#,
        &["R=6"],
    );
}

/// The repaired constant picks a routine that is left for a doubt, so the first design stands.
/// -1 before and after.
#[test]
fn second_uses_a_left_one() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
  function automatic int k1(input int n); int t; t = 5; for (int i = 0; i < 3; i++) begin int t = t + 1; k1 = t; end k1 = k1 + t; endfunction
endpackage
module top;
  int v;
  int r; if (pk::f(6) == 7) begin : a initial #1 r = pk::k1(v); end else begin : b initial #1 r = -1; end
  initial begin v = 6; #1 #1 $display("R=%0d", r); end
endmodule
"#,
        &["R=-1"],
    );
}

/// A range that names the package's constant in a nested block is refused when the name is its own.
/// Both oracles 11.
#[test]
fn twin_is_refused() {
    prints(
        r#"package a; localparam int K = 5; endpackage
package pk; import a::*;
  function automatic int f(input int n); int x; x = n; begin int x; int K; x = 100; K = 9; end return x + K; endfunction
endpackage
module top; int v; initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end endmodule
"#,
        &["R=109"],
    );
}

/// An unwritten one in a loop: each turn starts it at its first value (IEEE 1800-2017 6.21).
/// verilator ; iverilog 0.
#[test]
fn in_a_loop_with_a_constant() {
    prints(
        r#"package pk;
  function automatic int f(input int n);
    int x, r; r = 0; for (int i = 0; i < 3; i++) begin x = 0; begin int x; if (i == 0) x = n; r = r * 10 + x; end end return r;
  endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v) == L); end
endmodule
"#,
        &["R=1"],
    );
}

/// A block label of that spelling: which of the two a use means is not ruled here. Right today.
#[test]
fn use_not_ruled() {
    prints(
        r#"package pk;
  function automatic int f(input int n);
    int x, r; x = 1; r = x; begin : b begin : x r = r + 1; end end begin byte x; x = n + 300; r = x; end return r;
  endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=50"],
    );
}

/// A routine that only such a caller calls is used as well: it is repaired beside one that the process
/// calls itself. 7 5 before.
#[test]
fn used_by_an_earlier_named_task() {
    prints(
        r#"package p;
  int x = 3;
  int y = 3;
  task automatic sure(output int r);
    int b = x;
    begin
      int x;
      x = 7;
      b = b + x;
    end
    r = b;
  endtask
  task automatic doubt(output int r);
    int b = y;
    begin
      int y = y + 5;
      b = b + y;
    end
    r = b;
  endtask
  task automatic by_name(output int r);
    doubt(r);
  endtask
endpackage
module top;
  import p::sure;
  import p::by_name;
  int r1, r2;
  initial begin
    sure(r1);
    by_name(r2);
    #1 $display("R=%0d %0d", r1, r2);
  end
endmodule
"#,
        &["R=10 8"],
    );
}

/// The class stands in a module: 7 == 7.
#[test]
fn agree_with_a_method_of_a_module_class() {
    prints(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; class C; function int g(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endclass
  localparam int L = pk::f(6); int v; C c; initial begin v = 6; c = new; #1 $display("R=%0d", c.g(v) == L); end endmodule
"#,
        &["R=1"],
    );
}

/// An unknown value for a formal of such a type is 0 (6.3.1). The 0 that the block wrote into the
/// formal said so too.
#[test]
fn enum_two_state_formal_cleared() {
    prints(
        r#"package pk; typedef enum bit [7:0] {A, B = 7} en;
function automatic int f(input en e); begin int e; e = 0; end return e + 1; endfunction endpackage
module top; logic [7:0] u; initial begin #1 $display("R=%0d", pk::f(pk::en'(u))); end endmodule
"#,
        &["R=1"],
    );
}

// ---- an error of today stands

/// The leak makes the divisor 0: E3009 before too, both oracles print 7 0. No second elaboration.
#[test]
fn error_of_the_leak() {
    refused(
        r#"package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top; localparam int L = pk::f(6); localparam int M = 40 / (L - 101); initial #1 $display("R=%0d %0d", L, M); endmodule
"#,
        "VITA-E3009",
    );
}

// ---- names

/// A variable whose name only looks like a new spelling.
#[test]
fn made_name_taken() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; int x__blk1_, x__blk2_, x__blk3_, x__blk4_, x__blk5_, x__blk6_, x__blk7_, x__blk8_, x__blk9_, x__blk10_, x__blk11_, x__blk12_, x__blk13_, x__blk14_, x__blk15_, x__blk16_, x__blk17_, x__blk18_, x__blk19_, x__blk20_, x__blk21_, x__blk22_, x__blk23_, x__blk24_, x__blk25_, x__blk26_, x__blk27_, x__blk28_, x__blk29_, x__blk30_; x = n; x__blk30_ = 5; begin int x; x = 100; end return x + x__blk30_; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=11"],
    );
}

/// A name of the source that looks like a new spelling is a name like another: a new one has a space
/// in it.
#[test]
fn name_with_the_mark() {
    prints(
        r#"package pk;
  function automatic int f(input int n); int x; int x__blkvar1_; x = n; x__blkvar1_ = 5; begin int x; x = 100; end return x + x__blkvar1_; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=11"],
    );
}

// ---- a range that is not kept: a select of `[8:1]` or `[0:7]` finds another bit than the one
// meant. Alone it is wrong today ; behind a leak that writes the right value it is not, so such a
// design keeps today's answer

/// A select write in a constant call (Q-CONSTSELLSB): a local. 2 without the leak.
#[test]
fn select_write_lowest_index_1_const() {
    prints(
        r#"package pk;
  function automatic int f(input int n); logic [8:1] x; x = 0; x[n] = 1; begin int x; x = 1; end return x; endfunction
endpackage
module top;
  localparam int L = pk::f(1);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=1"],
    );
}

/// An ascending range.
#[test]
fn select_write_ascending_const() {
    prints(
        r#"package pk;
  function automatic int f(input int n); logic [0:3] m; int r; m = 0; r = 0; m[3] = 1; begin int m; m = 1; while (m < n) begin m = m * 2; r = r + 1; end m = 1; end return r * 10 + m; endfunction
endpackage
module top;
  localparam int L = pk::f(4);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=21"],
    );
}

/// A formal.
#[test]
fn select_write_formal_const() {
    prints(
        r#"package pk;
  function automatic int f(input logic [8:1] n); n = 0; n[5] = 1; begin int n; n = 16; end return n; endfunction
endpackage
module top;
  localparam int L = pk::f(3);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=16"],
    );
}

/// An element of a packed array.
#[test]
fn select_write_packed_2d_const() {
    prints(
        r#"package pk;
  function automatic int f(input int n); logic [1:0][3:0] x; x = 0; x[1] = n; begin int x; x = n * 16; end return x; endfunction
endpackage
module top;
  localparam int L = pk::f(3);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=48"],
    );
}

/// A part of an unpacked struct, by 7.2 (neither simulator folds the program).
#[test]
fn select_write_part_of_a_struct_const() {
    prints(
        r#"package pk;
  typedef struct { int a; logic [8:1] m; } u_t;
  function automatic int f(input int n); u_t s; int x; s.a = 0; s.m = 0; s.m[n] = 1; x = s.m; begin int x; x = 16; end return x; endfunction
endpackage
module top;
  localparam int L = pk::f(5);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=16"],
    );
}

/// In a function that the leaking one calls.
#[test]
fn select_write_in_a_callee_const() {
    prints(
        r#"package pk;
  function automatic int g(input int n); logic [8:1] y; y = 0; y[n] = 1; return y; endfunction
  function automatic int f(input int n); int x; x = g(n); begin int x; x = 16; end return x; endfunction
endpackage
module top;
  localparam int L = pk::f(5);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=16"],
    );
}

/// `[7:0]` is right, so the leak goes: 1 before.
#[test]
fn select_write_from_0_const() {
    prints(
        r#"package pk;
  function automatic int f(input int n); logic [7:0] x; x = 0; x[n] = 1; begin int x; x = 1; end return x; endfunction
endpackage
module top;
  localparam int L = pk::f(5);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=32"],
    );
}

/// A `[8:1]` that no select writes: 105 before.
#[test]
fn select_write_elsewhere_from_0_const() {
    prints(
        r#"package pk;
  function automatic int f(input int n); logic [8:1] y; logic [7:0] z; int x; y = n; z = 0; z[n] = 1; x = z; begin int x; x = 100; end return x + y; endfunction
endpackage
module top;
  localparam int L = pk::f(5);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=37"],
    );
}

/// A frame keeps the range: at run time the leak goes. 100 before.
#[test]
fn select_write_run() {
    prints(
        r#"package pk;
  function automatic int f(input int n); logic [8:1] x; x = 0; x[n] = 1; begin int x; x = 100; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 5; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=16"],
    );
}

/// The result of a function (`result-range`), at run time.
#[test]
fn result_lowest_index_1_run() {
    prints(
        r#"package pk;
  function automatic logic [8:1] f(input int n); f = 0; f[n] = 1; begin int f; f = 32; end endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=32"],
    );
}

/// As a constant.
#[test]
fn result_lowest_index_1_const() {
    prints(
        r#"package pk;
  function automatic logic [8:1] f(input int n); f = 0; f[n] = 1; begin int f; f = 32; end endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=32"],
    );
}

/// An ascending one.
#[test]
fn result_ascending_run() {
    prints(
        r#"package pk;
  function automatic logic [0:7] f(input int n); f = 0; f[n] = 1; begin int f; f = 2; end endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=2"],
    );
}

/// Of a function that the leaking one calls.
#[test]
fn result_of_a_callee_run() {
    prints(
        r#"package pk;
  typedef logic [8:1] u_t;
  function automatic u_t h(input int a); h = 0; h[3] = 1; endfunction
  function automatic int f(input int n); int x; x = h(n); begin int x; x = 4; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=4"],
    );
}

/// The same as a constant.
#[test]
fn result_of_a_callee_const() {
    prints(
        r#"package pk;
  typedef logic [8:1] u_t;
  function automatic u_t h(input int a); h = 0; h[3] = 1; endfunction
  function automatic int f(input int n); int x; x = h(n); begin int x; x = 4; end return x; endfunction
endpackage
module top;
  localparam int L = pk::f(6);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=4"],
    );
}

/// `[7:0]`: 100 before.
#[test]
fn result_from_0_run() {
    prints(
        r#"package pk;
  function automatic logic [7:0] f(input int n); f = 0; f[n] = 1; begin int f; f = 100; end endfunction
endpackage
module top;
  int v;
  initial begin v = 5; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=32"],
    );
}

/// An output of a static task, read by a select (`static-formal-range`).
#[test]
fn output_of_a_static_task_run() {
    prints(
        r#"module top;
  task t(input int n, output logic [8:1] y, output int o); y = 8'hB1; o = y[n]; begin int o; o = 0; end endtask
  int v, o; logic [7:0] z;
  initial begin v = 7; #1 t(v, z, o); $display("R=%0d %0d", o, z); end
endmodule
"#,
        &["R=0 177"],
    );
}

/// An input of one, by a part select.
#[test]
fn input_of_a_static_task_run() {
    prints(
        r#"module top;
  task t(input int n, input logic [8:1] y, output int o); o = y[3:1]; begin int o; o = 1; end endtask
  int v, o; logic [7:0] w;
  initial begin v = 5; w = 8'hB1; #1 t(v, w, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=1"],
    );
}

/// And `[0:7]`, by a bit select.
#[test]
fn input_of_a_static_task_ascending_run() {
    prints(
        r#"module top;
  task t(input int n, input logic [0:7] y, output int o); o = y[n]; begin int o; o = 0; end endtask
  int v, o; logic [7:0] w;
  initial begin v = 5; w = 8'hB1; #1 t(v, w, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=0"],
    );
}

/// A constant of the package, read by a select (`pkg-const-range`).
#[test]
fn package_constant_bit_run() {
    prints(
        r#"package pk;
  localparam logic [8:1] CV = 8'hA5;
  function automatic int f(input int n); int x; x = CV[n]; begin int x; x = 1; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=1"],
    );
}

/// A part of it.
#[test]
fn package_constant_part_run() {
    prints(
        r#"package pk;
  localparam logic [8:1] CV = 8'hA5;
  function automatic int f(input int n); int x; x = CV[4:2]; begin int x; x = 2; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=2"],
    );
}

/// One of an enum type: verilator's line ; iverilog 0.
#[test]
fn package_enum_constant_run() {
    prints(
        r#"package pk;
  typedef enum logic [8:1] {EA = 8'hB1, EB = 8'h00} e_t;
  localparam e_t C = EA;
  function automatic int f(input int n); int x; x = C[n]; begin int x; x = 1; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=1"],
    );
}

/// `[7:0]`: 100 before.
#[test]
fn package_constant_from_0_run() {
    prints(
        r#"package pk;
  localparam logic [7:0] CV = 8'hA5;
  function automatic int f(input int n); int x; x = CV[n]; begin int x; x = 100; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 5; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=1"],
    );
}

/// No select: 100 before.
#[test]
fn package_constant_whole_run() {
    prints(
        r#"package pk;
  localparam logic [8:1] CV = 8'hA5;
  function automatic int f(input int n); int x; x = CV; begin int x; x = 100; end return x; endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=165"],
    );
}

/// A variable of an overridden type parameter (`overridable-type-param-range`).
/// Wrong: 16 is right (`overridable-type-param-range`). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn type_parameter_local_run() {
    prints(
        r#"module sub #(parameter type T = logic [7:0]) ();
  task t(input int n, output int o); T y; y = 0; y[n] = 1; o = y; begin int o; o = 16; end endtask
  int v, o;
  initial begin v = 5; #1 t(v, o); $display("R=%0d", o); end
endmodule
module top;
  sub #(.T(logic [8:1])) i();
endmodule
"#,
        &["R=32"],
    );
}

/// The parameter stands in the module's body.
/// Wrong: 16 is right (`overridable-type-param-range`). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn body_type_parameter() {
    prints(
        r#"module sub ();
  parameter type T = logic [8:1];
  task t(input int n, output int o); T y; y = 0; y[n] = 1; o = y; begin int o; o = 16; end endtask
  int v, o;
  initial begin v = 5; #1 t(v, o); $display("R=%0d", o); end
endmodule
module top; sub i(); endmodule
"#,
        &["R=32"],
    );
}

/// The module's own variable of that type.
/// Wrong: 0 is right (`overridable-type-param-range`). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn type_parameter_outside_run() {
    prints(
        r#"module sub #(parameter type T = logic [7:0]) ();
  T y;
  task t(input int n, output int o); y = 8'hA1; o = y[n]; begin int o; o = 0; end endtask
  int v, o;
  initial begin v = 5; #1 t(v, o); $display("R=%0d", o); end
endmodule
module top;
  sub #(.T(logic [8:1])) i();
endmodule
"#,
        &["R=1"],
    );
}

/// In a function that the leaking task calls.
/// Wrong: 16 is right (`overridable-type-param-range`). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn type_parameter_callee_run() {
    prints(
        r#"module sub #(parameter type T = logic [7:0]) ();
  function automatic int g(input int n); T y; y = 0; y[n] = 1; return y; endfunction
  task t(input int n, output int o); o = g(n); begin int o; o = 16; end endtask
  int v, o;
  initial begin v = 5; #1 t(v, o); $display("R=%0d", o); end
endmodule
module top;
  sub #(.T(logic [8:1])) i();
endmodule
"#,
        &["R=32"],
    );
}

// ---- a name that another scope answers: an item of `$unit` finds the module's declaration of the
// name (backlog AF), and a package's routine finds its caller's (`inlined-body-free-name`)

/// A task of `$unit` that reads its constant, beside the module's own of that name.
/// Wrong: 11 is right (AF of docs/backlog/frozen-silent-wrong.md). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_constant_read_before() {
    prints(
        r#"localparam int W = 8;
task t(input int n, output int o); o = n + W; begin int o; o = 11; end endtask
module top;
  localparam int W = 4;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=7"],
    );
}

/// In a function that it calls.
/// Wrong: 11 is right (AF of docs/backlog/frozen-silent-wrong.md). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_constant_in_a_callee() {
    prints(
        r#"localparam int W = 8;
function automatic int g(input int n); return n + W; endfunction
task t(input int n, output int o); o = g(n); begin int o; o = 11; end endtask
module top;
  localparam int W = 4;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=7"],
    );
}

/// In a range.
/// Wrong: 203 is right (AF of docs/backlog/frozen-silent-wrong.md). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_constant_in_a_range() {
    prints(
        r#"localparam int W = 8;
task t(input int n, output int o); logic [W-1:0] y; y = n + 200; o = y; begin int o; o = 203; end endtask
module top;
  localparam int W = 4;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=11"],
    );
}

/// In a cast.
/// Wrong: -53 is right (AF of docs/backlog/frozen-silent-wrong.md). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_constant_in_a_cast() {
    prints(
        r#"localparam int W = 8;
task t(input int n, output int o); o = W'(n + 200); begin int o; o = -53; end endtask
module top;
  localparam int W = 4;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=-5"],
    );
}

/// A function of that name.
/// Wrong: 11 is right (AF of docs/backlog/frozen-silent-wrong.md). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_function_the_module_has() {
    prints(
        r#"function automatic int g(input int n); return n + 8; endfunction
task t(input int n, output int o); o = g(n); begin int o; o = 11; end endtask
module top;
  function automatic int g(input int n); return n + 4; endfunction
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=7"],
    );
}

/// The module's is an import.
/// Wrong: 11 is right (AF of docs/backlog/frozen-silent-wrong.md). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_constant_of_a_wildcard() {
    prints(
        r#"package q; localparam int W = 4; endpackage
localparam int W = 8;
task t(input int n, output int o); o = n + W; begin int o; o = 11; end endtask
module top;
  import q::*;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=7"],
    );
}

/// As a constant.
#[test]
fn unit_constant_the_module_has_const() {
    prints(
        r#"localparam int W = 8;
function automatic int f(input int n); int r; begin int W; W = 8; r = W + n; end return r + W; endfunction
module top;
  localparam int W = 4;
  localparam int L = f(3);
  initial #1 $display("R=%0d", L);
endmodule
"#,
        &["R=19"],
    );
}

/// The module has none: the leak goes.
#[test]
fn unit_constant_const() {
    prints(
        r#"localparam int W = 8;
function automatic int f(input int n); int r; begin int W; W = 8; r = W + n; end return r + W; endfunction
module top;
  localparam int L = f(3);
  int v;
  initial begin v = 3; #1 $display("R=%0d", f(v)); $display("R=%0d", L); end
endmodule
"#,
        &["R=19", "R=19"],
    );
}

/// The same at run time: 100 before.
#[test]
fn unit_constant_kept() {
    prints(
        r#"localparam int W = 8;
task t(input int n, output int o); o = n + W; begin int o; o = 100; end endtask
module top;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=11"],
    );
}

/// A constant, an enum's label, a function, a task and a type, all of `$unit`: 100 before.
#[test]
fn unit_task_uses_what_the_unit_declares() {
    prints(
        r#"localparam int W = 8;
typedef enum int {E3 = 3, E5 = 5} e_t;
typedef logic [3:0] n_t;
function automatic int g(input int n); return n + 1; endfunction
task automatic h(output int o); o = 7; endtask
task automatic t(input int n, output int o); int k; h(k); o = n + W + E5 + g(k) + n_t'(n + 16); begin int o; o = 100; end endtask
module top;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=27"],
    );
}

/// A generate block's constant is another's too.
/// Wrong: 11 is right (`inlined-body-free-name`). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn unit_constant_in_a_generate() {
    prints(
        r#"localparam int W = 8;
task t(input int n, output int o); o = n + W; begin int o; o = 11; end endtask
module top;
  int v, o;
  if (1) begin : g
    localparam int W = 4;
    initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
  end
endmodule
"#,
        &["R=7"],
    );
}

/// A static task that reads the module's variable, called where a local has that name.
/// `W` is the one of the scope that declares the task, not the caller's (IEEE 1800-2017 23.9).
#[test]
fn static_task_reads_a_module_variable() {
    prints(
        r#"module top;
  int W = 8;
  task t(input int n, output int o); o = n + W; begin int o; o = 11; end endtask
  int v, o;
  initial begin : b int W; W = 4; v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=11"],
    );
}

/// The same in an interface.
/// `W` is the one of the scope that declares the task, not the caller's (IEEE 1800-2017 23.9).
#[test]
fn interface_static_task() {
    prints(
        r#"interface I;
  int W = 8;
  task t(input int n, output int o); o = n + W; begin int o; o = 11; end endtask
  int v, o;
  initial begin : b int W; W = 4; v = 3; #1 t(v, o); $display("R=%0d", o); end
endinterface
module top; I i(); endmodule
"#,
        &["R=11"],
    );
}

/// It reads nothing outside: 100 before.
#[test]
fn static_task_reads_nothing_outside() {
    prints(
        r#"module top;
  int W = 8;
  task t(input int n, output int o); o = n + 8; begin int o; o = 100; end endtask
  int v, o;
  initial begin : b int W; W = 4; v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=11"],
    );
}

/// It calls a function: 100 before.
#[test]
fn module_static_task_calls_a_function() {
    prints(
        r#"module top;
  function automatic int g(input int n); return n + 1; endfunction
  task t(input int n, output int o); o = n + g(n); begin int o; o = 100; end endtask
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=7"],
    );
}

/// The function it calls reads the module's constant, from a frame: 100 before.
#[test]
fn automatic_task_leaks_its_output_beside() {
    prints(
        r#"module top;
  localparam int W = 8;
  task t(input int n, output int o); o = n + g(n); begin int o; o = 100; end endtask
  function automatic int g(input int n); return n + W; endfunction
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=14"],
    );
}

/// A package's task that reads a name its package imports, called where the module has one.
/// Wrong: 11 is right (`inlined-body-free-name`). The block's own `o` had that very value and wrote
/// it over the argument until the block had a variable of its own.
#[test]
fn package_task_reads_an_import() {
    prints(
        r#"package q; localparam int W = 8; endpackage
package p; import q::*;
  task t(input int n, output int o); o = n + W; begin int o; o = 11; end endtask
endpackage
module top; import p::*;
  localparam int W = 4;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=7"],
    );
}

/// Its package's own constant: 100 before.
#[test]
fn package_task_reads_its_own() {
    prints(
        r#"package p; localparam int W = 8;
  task t(input int n, output int o); o = n + W; begin int o; o = 100; end endtask
endpackage
module top; import p::*;
  localparam int W = 4;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=11"],
    );
}

/// Every kind of name its package declares: 100 before.
#[test]
fn package_task_uses_what_it_declares() {
    prints(
        r#"package p;
localparam int W = 8;
typedef enum int {E3 = 3, E5 = 5} e_t;
typedef logic [3:0] n_t;
int G = 2;
function automatic int g(input int n); return n + 1; endfunction
task automatic h(output int o); o = 7; endtask
task t(input int n, output int o); int k; h(k); o = n + W + E5 + G + g(k) + n_t'(n + 16); begin int o; o = 100; end endtask
endpackage
module top;
  import p::t;
  int v, o;
  initial begin v = 3; #1 t(v, o); $display("R=%0d", o); end
endmodule
"#,
        &["R=29"],
    );
}

// ---- an initializer that reads its own variable: the new one, which has its first value (6.21)

/// At run time: 7 4 before.
#[test]
fn own_initializer_run() {
    prints(
        r#"package p;
  function automatic int f(input int n);
    int r; int x;
    x = n;
    begin int x = x + 1; r = x; end
    return r;
  endfunction
endpackage
module top;
  int v;
  initial begin
    v = 6; $display("R=%0d", p::f(v));
    v = 3; $display("R=%0d", p::f(v));
  end
endmodule
"#,
        &["R=1", "R=1"],
    );
}

/// 4-state, masked: 0 before.
#[test]
fn own_initializer_4state() {
    prints(
        r#"package pk;
  function automatic int f(int n);
    logic [3:0] x;
    int y;
    x = n;
    y = 0;
    begin logic [3:0] x = x & 4'h0; y = x; end
    return y * 10 + x;
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=6"],
    );
}

/// In a loop a frame keeps the variable from one turn to the next, so it is left. Both oracles 1236.
#[test]
fn own_initializer_in_a_loop() {
    prints(
        r#"package pk;
  function automatic int f(int n);
    int x, y;
    x = n;
    y = 0;
    for (int i = 0; i < 3; i++) begin int x = x + 1; y = y * 10 + x; end
    return y * 10 + x;
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &["R=7899"],
    );
}

// ---- a class method: in the first elaboration a block-local that leaks has no slot in the
// method's frame (it would stand for the property in the whole method), in the second it has a name
// and a slot of its own

/// The block does not run: the name is the property in the rest of the method. 0 where the block-
/// local took its place.
#[test]
fn class_property_block_not_run() {
    prints(
        r#"module top;
  class c;
    int n;
    bit dbg;
    function void add(int k);
      n = n + k;
      if (dbg) begin
        int n;
        n = k * 100;
        $display("dbg %0d", n);
      end
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    o.add(3);
    o.add(4);
    $display("n=%0d", o.n);
  end
endmodule
"#,
        &["n=7"],
    );
}

/// It runs: 301 401 400 before.
#[test]
fn class_property_block_run() {
    prints(
        r#"module top;
  class c;
    int n;
    function int add(int k);
      n = n + k;
      begin int n; n = k * 100; end
      return n + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.add(3));
    $display("R=%0d", o.add(4));
    $display("R=%0d", o.n);
  end
endmodule
"#,
        &["R=4", "R=8", "R=7"],
    );
}

/// Five methods, a loop and a task among them: refused before, for a variable of the loop
/// (verilator).
#[test]
fn class_five_methods() {
    prints(
        r#"module top;
  class c;
    int n = 1, m = 2; bit dbg;
    function void a(int k); n = n + k; if (dbg) begin int n; n = 5; end endfunction
    function int b(int k); int r; r = m; for (int i = 0; i < 2; i++) begin int m; m = i; r += m; end return r + m + k; endfunction
    task t(int k); m = m + k; if (k > 100) begin automatic int m = 7; $display("%0d", m); end endtask
    function int d(); begin int n; n = 50; end return n; endfunction
    function int e(); return n * 10 + m; endfunction
  endclass
  c o;
  initial begin o = new; o.a(3); $display("R=a %0d", o.n); $display("R=b %0d m %0d", o.b(10), o.m); o.t(4); $display("t %0d", o.m); $display("R=d %0d", o.d()); $display("R=e %0d", o.e()); end
endmodule
"#,
        &["R=a 4", "R=b 15 m 2", "R=d 4", "R=e 46"],
    );
}

/// A property of the base class: 301 300 before.
#[test]
fn class_property_of_a_base() {
    prints(
        r#"module top;
  class b;
    int n;
  endclass
  class c extends b;
    function int add(int k);
      n = n + k;
      begin int n; n = k * 100; end
      return n + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.add(3));
    $display("R=%0d", o.n);
  end
endmodule
"#,
        &["R=4", "R=3"],
    );
}

/// The same in a block that does not run.
#[test]
fn class_property_of_a_base_not_run() {
    prints(
        r#"module top;
  class b;
    int n;
  endclass
  class c extends b;
    function int add(int k);
      n = n + k;
      if (k > 50) begin int n; n = k * 100; end
      return n + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.add(3));
    $display("R=%0d", o.n);
  end
endmodule
"#,
        &["R=4", "R=3"],
    );
}

/// A method that nothing calls.
#[test]
fn class_method_never_called() {
    prints(
        r#"module top;
  class c;
    int n;
    function int add(int k);
      n = n + k;
      begin int n; n = k * 100; end
      return n + 1;
    endfunction
    function int get(); return n; endfunction
  endclass
  c o;
  initial begin
    o = new;
    o.n = 5;
    $display("R=%0d", o.get());
  end
endmodule
"#,
        &["R=5"],
    );
}

/// Called by a method of a derived class and by the module (verilator): 602 401 400 before.
#[test]
fn class_called_from_a_class_and_the_module() {
    prints(
        r#"module top;
  class c;
    int n;
    function int add(int k);
      n = n + k;
      begin int n; n = k * 100; end
      return n + 1;
    endfunction
  endclass
  class d extends c;
    function int go(int k); return add(k) * 2; endfunction
  endclass
  d q;
  initial begin
    q = new;
    $display("R=%0d", q.go(3));
    $display("R=%0d", q.add(4));
    $display("R=%0d", q.n);
  end
endmodule
"#,
        &["R=8", "R=8", "R=7"],
    );
}

/// A constructor: 301 before.
#[test]
fn class_new() {
    prints(
        r#"module top;
  class c;
    int n;
    function new(int k);
      n = k;
      begin int n; n = k * 100; end
      n = n + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new(3);
    $display("R=%0d", o.n);
  end
endmodule
"#,
        &["R=4"],
    );
}

/// Two blocks of one name.
#[test]
fn class_two_siblings() {
    prints(
        r#"module top;
  class c;
    function int f(int k);
      int r;
      r = 0;
      begin int t; t = k; r = r + t; end
      begin int t; t = k * 10; r = r + t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(3));
  end
endmodule
"#,
        &["R=33"],
    );
}

/// The property has the name too: 63 30 before.
#[test]
fn class_two_siblings_and_a_property() {
    prints(
        r#"module top;
  class c;
    int t = 7;
    function int f(int k);
      int r;
      r = 0;
      begin int t; t = k; r = r + t; end
      begin int t; t = k * 10; r = r + t; end
      return r + t;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(3));
    $display("R=%0d", o.t);
  end
endmodule
"#,
        &["R=40", "R=7"],
    );
}

/// A block in a block: 3000 before.
#[test]
fn class_nested_blocks() {
    prints(
        r#"module top;
  class c;
    int n;
    function int f(int k);
      int r;
      n = k;
      begin int n; n = 100; begin int n; n = 1000; r = n; end r = r + n; end
      return r + n;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
  end
endmodule
"#,
        &["R=1106"],
    );
}

/// A loop variable of the property's name.
#[test]
fn class_loop_variable() {
    prints(
        r#"module top;
  class c;
    int i;
    function int f(int k);
      int r;
      i = k; r = 0;
      for (int i = 0; i < 3; i++) begin int t; t = i; r = r + t; end
      return r + i;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
  end
endmodule
"#,
        &["R=9"],
    );
}

/// `this.n` is the property wherever it stands: 600 before.
#[test]
fn class_this_beside_the_local() {
    prints(
        r#"module top;
  class c;
    int n;
    function int f(int k);
      n = k;
      begin int n; n = k * 100; this.n = this.n + n; end
      return n;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(3));
  end
endmodule
"#,
        &["R=303"],
    );
}

/// `super.g` is the method beside a local `g`.
#[test]
fn class_super_beside_the_local() {
    prints(
        r#"module top;
  class b;
    int n;
    function int g(int k); return n + k; endfunction
  endclass
  class c extends b;
    function int f(int k);
      n = k;
      begin int g; g = k * 100; n = n + g; end
      return super.g(1);
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(3));
  end
endmodule
"#,
        &["R=304"],
    );
}

/// A formal: 101 before.
#[test]
fn class_formal() {
    prints(
        r#"module top;
  class c;
    function int f(int k);
      begin int k; k = 100; end
      return k + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
  end
endmodule
"#,
        &["R=7"],
    );
}

/// A local of the method's top: 101 before.
#[test]
fn class_top_local() {
    prints(
        r#"module top;
  class c;
    function int f(int k);
      int x;
      x = k;
      begin int x; x = 100; end
      return x + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
  end
endmodule
"#,
        &["R=7"],
    );
}

/// The return variable: 100 before.
#[test]
fn class_method_name() {
    prints(
        r#"module top;
  class c;
    function int f(int k);
      f = k + 1;
      begin int f; f = 100; end
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
  end
endmodule
"#,
        &["R=7"],
    );
}

/// A narrower local: 200 before.
#[test]
fn class_local_of_another_width() {
    prints(
        r#"module top;
  class c;
    int n;
    function int f(int k);
      n = k;
      begin byte n; n = 100; n = n + 100; end
      return n;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(600));
  end
endmodule
"#,
        &["R=600"],
    );
}

/// The action of an assertion: 100 before.
#[test]
fn class_assertion_action() {
    prints(
        r#"module top;
  class c;
    int n;
    function int f(int k);
      n = k;
      assert (k > 0) begin int n; n = 100; end
      return n;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(5));
  end
endmodule
"#,
        &["R=5"],
    );
}

/// Two overrides, each with such a block: verilator's line (iverilog calls the base's). 3000 300
/// before.
#[test]
fn class_virtual_methods() {
    prints(
        r#"module top;
  class b;
    int n;
    virtual function int f(int k);
      n = n + k;
      begin int n; n = k * 100; end
      return n;
    endfunction
  endclass
  class c extends b;
    virtual function int f(int k);
      n = n + 2 * k;
      begin int n; n = k * 1000; end
      return n;
    endfunction
  endclass
  b p;
  c o;
  initial begin
    o = new;
    p = o;
    $display("R=%0d", p.f(3));
    p = new;
    $display("R=%0d", p.f(3));
  end
endmodule
"#,
        &["R=6", "R=3"],
    );
}

/// A function of a package in the same design: 101 101 before.
#[test]
fn class_and_a_function() {
    prints(
        r#"package p; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction endpackage
module top;
  class c;
    int n;
    function int f(int k);
      n = k;
      begin int n; n = 100; end
      return n + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
    $display("R=%0d", p::f(6));
  end
endmodule
"#,
        &["R=7", "R=7"],
    );
}

/// A class of `$unit`: 11 before.
#[test]
fn class_in_the_unit_alone() {
    prints(
        r#"class c;
  int n;
  function int f(int k);
    n = k + 1;
    begin int n; n = 11; end
    return n;
  endfunction
endclass
module top;
  c o;
  initial begin o = new;
    $display("R=%0d", o.f(3));
  end
endmodule
"#,
        &["R=4"],
    );
}

/// A result `[8:1]` puts a method in doubt as it does a function.
#[test]
fn class_result_range() {
    prints(
        r#"module top;
  class c;
    function logic [8:1] f(int k);
      f = 0; f[k] = 1;
      begin logic [8:1] f; f = 16; end
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(5));
  end
endmodule
"#,
        &["R=16"],
    );
}

/// Another method is in doubt, so the first elaboration stands, where the property is itself.
#[test]
fn class_property_beside_a_doubt() {
    prints(
        r#"package p;
  localparam int W = 8;
endpackage
module top;
  class c;
    int n;
    function void add(int k);
      n = n + k;
      if (k > 50) begin int n; n = k * 100; end
    endfunction
    function logic [8:1] g(int k); g = 0; g[k] = 1; begin logic [8:1] g; g = 16; end endfunction
  endclass
  c o;
  initial begin
    o = new;
    o.add(3);
    o.add(4);
    $display("R=%0d", o.n);
    $display("R=%0d", o.g(5));
  end
endmodule
"#,
        &["R=7", "R=16"],
    );
}

/// Two blocks declare one name with two types: each has its own. -56 72 where they shared the first
/// one's.
#[test]
fn class_sibling_types() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      if (a > 0) begin byte t; t = a * 100; r = t; end
      else begin int t; t = a * 1000; r = t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
    $display("R=%0d", o.f(-3));
  end
endmodule
"#,
        &["R=-56", "R=-3000"],
    );
}

/// The wider one first: 200 -200 where they shared it.
#[test]
fn class_sibling_types_wide_first() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      if (a > 0) begin int t; t = a * 100; r = t; end
      else begin byte t; t = a * 100; r = t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
    $display("R=%0d", o.f(-2));
  end
endmodule
"#,
        &["R=200", "R=56"],
    );
}

/// Three blocks: 20020 where they shared one.
#[test]
fn class_three_siblings() {
    prints(
        r#"module top;
  class c;
    function int g(int a);
      int r;
      r = 0;
      begin logic [3:0] t; t = a; r = t; end
      begin logic [11:0] t; t = a; r = r * 10000 + t; end
      begin real t; t = a / 2.0; r = r + $rtoi(t * 2); end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.g(1234));
  end
endmodule
"#,
        &["R=22468"],
    );
}

/// In two loops: -112 where they shared one.
#[test]
fn class_sibling_loop_blocks() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      for (int i = 0; i < 2; i++) begin byte t; t = i * 200; r = r + t; end
      for (int i = 0; i < 2; i++) begin int t; t = i * 200; r = r + t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
  end
endmodule
"#,
        &["R=144"],
    );
}

/// Each with an initializer.
#[test]
fn class_sibling_initializers() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      begin byte t = 100; t = t + 100; r = t; end
      begin int t = 5; t = t + a; r = r * 1000 + t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(1));
  end
endmodule
"#,
        &["R=-55994"],
    );
}

/// Both `automatic`.
#[test]
fn class_sibling_automatic() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      if (a > 0) begin automatic byte t = a * 100; r = t; end
      else begin automatic int t = a * 1000; r = t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
    $display("R=%0d", o.f(-3));
  end
endmodule
"#,
        &["R=-56", "R=-3000"],
    );
}

/// One of them `automatic`.
#[test]
fn class_sibling_one_automatic() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      if (a > 0) begin automatic byte t = a * 100; r = t; end
      else begin int t; t = a * 1000; r = t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
    $display("R=%0d", o.f(-3));
  end
endmodule
"#,
        &["R=-56", "R=-3000"],
    );
}

/// The blocks of a task.
#[test]
fn class_siblings_of_a_task() {
    prints(
        r#"module top;
  class c;
    int r;
    task f(int a);
      if (a > 0) begin byte t; t = a * 100; r = t; end
      else begin int t; t = a * 1000; r = t; end
    endtask
  endclass
  c o;
  initial begin
    o = new;
    o.f(2); $display("R=%0d", o.r);
    o.f(-3); $display("R=%0d", o.r);
  end
endmodule
"#,
        &["R=-56", "R=-3000"],
    );
}

/// One in the other, the name declared nowhere else: -528 where they shared one.
#[test]
fn class_nested_blocks_alone() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      begin byte t; t = a * 100; begin int t; t = a * 1000; r = t; end r = r * 10 + t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
  end
endmodule
"#,
        &["R=19944"],
    );
}

/// And a third one beside them: -464 where they shared one.
#[test]
fn class_nested_blocks_and_a_sibling() {
    prints(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      begin byte t; t = a * 100; begin int t; t = a * 1000; r = t; end r = r * 10 + t; end
      begin shortint t; t = a * 20000; r = r + t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
  end
endmodule
"#,
        &["R=-5592"],
    );
}

/// The property has the name too: -112 144 0 where they took its place.
#[test]
fn class_sibling_types_and_a_property() {
    prints(
        r#"module top;
  class c;
    int r;
    int t;
    function int f(int a);
      t = a;
      if (a > 0) begin byte t; t = a * 100; r = t; end
      else begin int t; t = a * 1000; r = t; end
      return r + t;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
    $display("R=%0d", o.f(-3));
    $display("R=%0d", o.t);
  end
endmodule
"#,
        &["R=-54", "R=-3003", "R=-3"],
    );
}

/// Beside another name that leaks: 44 172 where they shared one.
#[test]
fn class_siblings_and_a_leak() {
    prints(
        r#"module top;
  class c;
    int r;
    int n;
    function int f(int a);
      n = a;
      begin int n; n = 100; end
      if (a > 0) begin byte t; t = a * 100; r = t; end
      else begin int t; t = a * 1000; r = t; end
      return r + n;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
    $display("R=%0d", o.f(-3));
  end
endmodule
"#,
        &["R=-54", "R=-3003"],
    );
}

/// A loop whose block writes its variable first.
#[test]
fn class_loop_writes_its_variable() {
    prints(
        r#"module top;
  class c;
    function int f(int n);
      int s;
      s = 0;
      for (int i = 0; i < n; i++) begin int t; t = i + 1; s = s + t; end
      return s;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(4));
  end
endmodule
"#,
        &["R=10"],
    );
}

/// A static property: the parser has none.
#[test]
fn class_static_property() {
    refused(
        r#"module top;
  class c;
    static int n;
    function int add(int k);
      n = n + k;
      begin int n; n = k * 100; end
      return n + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.add(3));
  end
endmodule
"#,
        "E2002",
    );
}

/// A variable of the module, written beside a block-local of its name: refused as every such write
/// is ; 101 0 without a word where the block-local took its place. Both oracles 7 6.
#[test]
fn class_name_of_the_module() {
    refused(
        r#"module top;
  int g;
  class c;
    function int f(int k);
      g = k;
      begin int g; g = 100; end
      return g + 1;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(6));
    $display("R=%0d", g);
  end
endmodule
"#,
        "E3010",
    );
}

/// One `automatic` block-local in another of its name: refused, -528 where they shared one slot.
/// Both oracles 19944.
#[test]
fn class_nested_blocks_alone_automatic() {
    refused(
        r#"module top;
  class c;
    function int f(int a);
      int r;
      r = 0;
      begin automatic byte t = a * 100; begin automatic int t = a * 1000; r = t; end r = r * 10 + t; end
      return r;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(2));
  end
endmodule
"#,
        "E3010",
    );
}

/// A block in a loop reads its variable before it writes it, and each entry of the block starts it
/// anew (IEEE 1800-2017 6.21). verilator 10 ; iverilog 20.
#[test]
fn class_loop_starts_its_variable_anew() {
    prints(
        r#"module top;
  class c;
    function int f(int n);
      int i;
      int s;
      i = 0;
      s = 0;
      while (i < n) begin int t; t = t + i + 1; s = s + t; i = i + 1; end
      return s;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(4));
  end
endmodule
"#,
        &["R=10"],
    );
}

/// Another block of the name keeps its own variable. verilator 15, iverilog 25.
#[test]
fn class_loop_starts_it_anew_beside_a_sibling() {
    prints(
        r#"module top;
  class c;
    function int f(int n);
      int i;
      int s;
      i = 0;
      s = 0;
      begin int t; t = 5; s = t; end
      while (i < n) begin int t; t = t + i + 1; s = s + t; i = i + 1; end
      return s;
    endfunction
  endclass
  c o;
  initial begin
    o = new;
    $display("R=%0d", o.f(4));
  end
endmodule
"#,
        &["R=15"],
    );
}

/// A method that waits is refused as before. Both oracles 4 9.
#[test]
fn class_task_that_waits() {
    refused(
        r#"module top;
  class c;
    int n;
    task t(int k);
      n = n + k;
      begin int n; n = k * 100; end
      #5 n = n + 1;
    endtask
  endclass
  c o;
  initial begin
    o = new;
    o.t(3);
    $display("R=%0d", o.n);
    o.t(4);
    $display("R=%0d", o.n);
  end
endmodule
"#,
        "E3009",
    );
}

// ---- still wrong

// ---- units compiled apart

/// Two units of a library have overlapping spans: the inner block starts at the same offset in both,
/// and needs a scope in one of them only. What was worked out for one function is not the other's.
#[test]
fn two_library_units_with_the_same_offsets() {
    let unit = |pk: &str, m: &str, outer: &str| {
        format!(
            "package {pk}; function automatic int f(int n); int {outer}; {outer} = n; \
             begin int x; x = 100; n = n + x; end return {outer} * 1000 + n; endfunction endpackage\n\
             module {m}; localparam int L = {pk}::f(6); initial #1 $display(\"R=%0d\", L); endmodule\n"
        )
    };
    for (first, second) in [("y", "x"), ("x", "y")] {
        let d = scratch();
        std::fs::write(d.join("a.sv"), unit("pka", "ma", first)).expect("write unit");
        std::fs::write(d.join("b.sv"), unit("pkb", "mb", second)).expect("write unit");
        std::fs::write(d.join("top.sv"), "module top; ma a(); mb b(); endmodule\n").expect("write");
        for f in ["a.sv", "b.sv", "top.sv"] {
            let (o, code) = vita(&d, &["vcmp", "--work", "work=wl", f]);
            assert_eq!(code, Some(0), "vcmp {f}:\n{o}");
        }
        let (o, code) = vita(
            &d,
            &["velab", "-L", "work=wl", "--top", "top", "-o", "t.velab"],
        );
        assert_eq!(code, Some(0), "velab:\n{o}");
        let (o, code) = vita(&d, &["vrun", "t.velab"]);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(code, Some(0), "vrun:\n{o}");
        assert_eq!(
            values(&o),
            ["R=6106", "R=6106"],
            "{first} then {second}:\n{o}"
        );
    }
}

// ---- one log

/// One elaboration speaks, the one that is taken: the design's own warning comes once, whether the
/// second is taken (7) or the first stands (101, `x_elsewhere`'s shape).
#[test]
fn a_design_warns_once() {
    let design = |extra: &str| {
        format!(
            "package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end \
             return x + 1; endfunction function automatic int g(input int k); logic [3:0] u; \
             if (u == k) g = 1; else g = 2; endfunction endpackage\n\
             module top; {extra} localparam int L = pk::f(6); \
             initial #1 begin $display(\"R=%0d\", L); $display(\"\\q\"); end endmodule\n"
        )
    };
    for (extra, want) in [("", "R=7"), ("localparam int M = pk::g(0);", "R=101")] {
        let d = scratch();
        std::fs::write(d.join("t.sv"), design(extra)).expect("write design");
        let (o, code) = vita(&d, &["t.sv"]);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(code, Some(0), "expected a clean run:\n{o}");
        assert_eq!(values(&o), [want], "in:\n{o}");
        assert_eq!(o.matches("VITA-W3059").count(), 1, "one warning in:\n{o}");
    }
}

/// And its messages are the taken one's: the constant that is right picks the arm without the warning.
#[test]
fn the_messages_are_the_taken_ones() {
    let src = r#"package pk;
  function automatic int f(input int n); int x; x = n; begin int x; x = 100; end return x + 1; endfunction
endpackage
module top;
  if (pk::f(6) > 50) initial $display("R=1\q");
  else initial $display("R=2");
endmodule
"#;
    let o = run(src, &["t.sv"], &["R=2"]);
    assert!(
        !o.contains("VITA-W3059"),
        "a warning of the arm that is gone:\n{o}"
    );
}

// ---- in this process

struct Quiet;
impl diag::LogSink for Quiet {
    fn emit(&self, _: diag::LogEvent) {}
}

/// Elaborate `src`: is its unit as it was?
fn elaborated(
    src: String,
    sink: &dyn diag::LogSink,
    places: Option<&dyn diag::SpanResolver>,
) -> bool {
    let sources = vec![("t.sv".to_string(), src)];
    let opts = hdl_preprocess::PreOpts::default();
    let ((mut unit, rt, _), _) =
        cli::frontend_sources_mapped(&sources, &Quiet, &opts).expect("the front end accepts it");
    let before = unit.clone();
    let (ir, _) = elaborate::elaborate_located_params(
        &mut unit,
        sink,
        &rt.unit_exp,
        &rt.prec_exp,
        rt.global_prec_exp,
        None,
        places,
        &[],
    );
    assert!(ir.is_some(), "a design");
    unit == before
}

/// The caller's unit is as it was, whichever elaboration is taken.
#[test]
fn the_unit_keeps_its_spelling() {
    for left in ["", "x = 1; begin int x = x + 1; end"] {
        let src = format!(
            "package pk; function automatic int f(input int n); int x; x = n; begin int x; x = 100; end \
             {left} return x + 1; endfunction endpackage\n\
             module top; localparam int L = pk::f(6); endmodule\n"
        );
        assert!(elaborated(src, &Quiet, None));
    }
}

/// What an elaboration does, in its order: `m` a message goes out, `.` it asks where a text stands.
struct Order(std::cell::RefCell<String>);

impl diag::LogSink for Order {
    fn emit(&self, _: diag::LogEvent) {
        self.0.borrow_mut().push('m');
    }
}

impl diag::SpanResolver for Order {
    fn resolve(&self, byte_start: u32, byte_end: u32) -> diag::SourceLoc {
        self.0.borrow_mut().push('.');
        diag::SourceLoc {
            file: String::new(),
            line: 1,
            col: 1,
            byte_start,
            byte_end,
        }
    }
}

/// Where nothing leaks there is one elaboration, and a message of it does not wait for its end ; where
/// something does, it waits: whose messages the design's are is not known before.
#[test]
fn a_message_goes_out_at_once_where_nothing_leaks() {
    for (inner, waits) in [("y", false), ("x", true)] {
        let src = format!(
            "package pk; function automatic int f(input int n); int x; x = n; \
             begin int {inner}; {inner} = 100; end return x + 1; endfunction endpackage\n\
             module a; initial $display(\"\\q\"); endmodule\n\
             module b; initial $display(\"%0d\", pk::f(6)); endmodule\n"
        );
        let order = Order(std::cell::RefCell::default());
        assert!(elaborated(src, &order, Some(&order)));
        let o = order.0.into_inner();
        let message = o.find('m').expect("a message");
        let last = o.rfind('.').expect("a place");
        assert_eq!(message > last, waits, "{inner}: {o}");
    }
}

// ---- the waves

/// A block has the scope in the wave file (`$blk$12`: two blocks declare the name, or it hides a name of
/// the module) that it has where nothing is elaborated twice: the respelled local's, and another block's
/// that declares the same name.
#[test]
fn the_waves_keep_their_scopes() {
    let one = "function int m(input int n); int x; begin int x; x = n + 1; m = x; end endfunction \
               initial begin #2; begin automatic int x = 3; #1 w = x; end end";
    let nested = "int x; function int m(input int n); \
                  begin int x; x = n; begin int x; x = 100; end m = x + 1; end endfunction";
    for body in [one, nested] {
        let d = scratch();
        let src = format!(
            "module top; int w; {body}\n\
             initial begin $dumpfile(\"w.vcd\"); $dumpvars(0, top); #1 $display(\"R=%0d\", m(6)); end endmodule\n"
        );
        std::fs::write(d.join("t.sv"), src).expect("write design");
        let (o, code) = vita(&d, &["t.sv"]);
        let waves = std::fs::read_to_string(d.join("w.vcd")).expect("the waves");
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!((values(&o), code), (vec!["R=7"], Some(0)), "in:\n{o}");
        let lines: Vec<&str> = waves
            .lines()
            .filter(|l| l.starts_with("$scope") || l.starts_with("$var"))
            .collect();
        let blocks = lines.iter().filter(|l| l.contains(" $blk$")).count();
        let own = lines.iter().filter(|l| l.contains(" x ")).count();
        assert_eq!((blocks, own), (2, 1), "{lines:#?}");
    }
}

// ---- a net's name

/// The second elaboration's own spelling stays inside: `--probe` finds the block-local under the
/// source's name.
#[test]
fn a_probe_finds_the_respelled_local() {
    let args = ["t.sv", "--obs-dir", ".", "--probe", "top.$func$pk::f.PP"];
    run(
        r#"package pk;
  localparam int PP = 3;
  function int f(input int n);
    int r; r = PP; begin int PP; PP = n; r = r + PP; end return r + PP;
  endfunction
endpackage
module top;
  int v;
  initial begin v = 6; #1 $display("R=%0d", pk::f(v)); end
endmodule
"#,
        &args,
        &["R=12"],
    );
}

/// A `disable` that can jump over the write of a loop's block-local, and never does: the question whether
/// the block can read the last turn's value takes a `disable` as running on, so the local is respelled.
#[test]
fn a_jump_over_the_write_keeps_the_respelling() {
    prints(
        r#"class C;
  int x = 1000;
  function int f(input int n, input int lim);
    f = 0;
    for (int i = 0; i < n; i++) begin
      int x;
      begin : b if (i > lim) disable b; x = i + 1; end
      f = f + x;
    end
    f = f + x;
  endfunction
endclass
module top;
  C c;
  initial begin c = new; $display("R=%0d", c.f(4, 9)); $display("R=%0d", c.f(3, 9)); $display("X=%0d", c.x); end
endmodule
"#,
        &["R=1010", "R=1006", "X=1000"],
    );
}
