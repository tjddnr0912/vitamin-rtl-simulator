//! A fill literal beside a ternary (or inside a ternary arm) that holds a fill of its
//! own takes the width of the whole region, not one bit (IEEE 1800-2017 5.7.1, 11.6.1).
//!
//! 5.7.1: an unsized unbased literal "shall have the width of the expression" it is
//! used in, and 11.6.1 makes the operands of a comparison one region, sized to the
//! wider of the two, and the arms of `?:` context-determined at the wider arm. A
//! comparison or bitwise operator whose two operands each hold a fill used to size
//! both to the 1 bit the fills alone have, so a sized arm (`v ? be : '0`) came out
//! four bits wide beside a one-bit `'1`: `(v ? be : '0) != '1` said "different" for
//! `4'hF`, and `(v ? w : '0) ^ '1` was `fffffffe`. A fill on the LEFT of `==?` / `!=?`
//! had the same shape (`'1 ==? 4'b1?11` was 0, in a process and in a `localparam`).
//!
//! The expected text of each program is what BOTH simulators print (Icarus Verilog
//! 13.0 and Verilator 5.050; the 4-state program only Icarus, Verilator being 2-state).
//! Every program is run on the default backend, the interpreter and the VM.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_with(src: &str, extra: &[&str]) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("vita_fillreg_{}_{n}.sv", std::process::id()));
    std::fs::write(&p, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(extra)
        .arg(&p)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&p);
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "expected success:\n{all}");
    let mut kept = String::new();
    for l in String::from_utf8_lossy(&out.stdout).lines() {
        if !l.starts_with("simulation ended") {
            kept.push_str(l);
            kept.push('\n');
        }
    }
    kept
}

/// The program's text on the default backend, the interpreter and the VM; the three
/// have to agree before the one text is compared with the simulators'.
fn run(src: &str) -> String {
    let d = run_with(src, &[]);
    assert_eq!(d, run_with(src, &["--backend", "interp"]), "interp differs");
    assert_eq!(d, run_with(src, &["--backend", "vm"]), "vm differs");
    d
}

#[test]
fn process_compares_and_bitwise_beside_a_ternary_that_holds_a_fill() {
    // oracle: Icarus 13.0 and Verilator 5.050 print these 24 lines
    let src = r#"module top;
  logic v = 1, u = 0;
  logic [3:0] be = 4'hF; logic [7:0] bt = 8'hA5; logic [31:0] w = 32'hFFFF_FFFF;
  logic signed [3:0] sb = 4'shF; logic [64:0] wd = {65{1'b1}}; logic [79:0] w80 = {80{1'b1}};
  logic [3:0] bz = 4'b10xz;
  initial begin
    $display("a %b", (v ? be : '0) != '1);
    $display("b %b", (v ? w : '0) === '1);
    $display("c %h", (v ? w : '0) ^ '1);
    $display("d %b", (v ? be : '0) == '1);
    $display("e %b", '1 == (v ? be : '0));
    $display("f %b", (v ? be : '0) < '1);
    $display("g %h", (v ? be : '0) & '1);
    $display("h %h", (v ? be : '0) | (u ? '1 : '0));
    $display("i %h", (v ? '1 : be) & (u ? bt : '1));
    $display("j %h", v ? (u ? be : '0) : '1);
    $display("k %h", u ? '1 : (v ? '0 : bt));
    $display("l %b", (v ? wd : '0) == '1);
    $display("m %b", (v ? w80 : '0) == '1);
    $display("n %b %b", '1 ==? 4'b1111, '1 !=? 4'b1?11);
    $display("o %b", (v ? '1 : '0) == be);
    $display("p %b", (v ? sb : '0) == '1);
    $display("q %b", (v ? bz : '0) === '1);
    $display("r %b", (v ? bt : '0) >= '1);
    $display("s %h", (v ? bt : '0) ^ (u ? '0 : '1));
    $display("t %b", (u ? bt : '1) !== (v ? '1 : be));
    $display("u %b", ((v ? be : '0) & '1) == 4'hF);
    $display("ta %h", u ? (v ? be : '0) : '1);
    $display("tb %h", v ? '1 : (u ? '0 : bt));
    $display("tc %h", u ? (v ? be : '0) : (v ? '1 : '0));
  end
endmodule
"#;
    let expected = "\
a 0\n\
b 1\n\
c 00000000\n\
d 1\n\
e 1\n\
f 0\n\
g f\n\
h f\n\
i ff\n\
j 0\n\
k 00\n\
l 1\n\
m 1\n\
n 1 0\n\
o 1\n\
p 1\n\
q 0\n\
r 0\n\
s 5a\n\
t 0\n\
u 1\n\
ta f\n\
tb ff\n\
tc f\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn continuous_assign_function_and_localparam_agree_with_the_process() {
    // oracle: Icarus 13.0 and Verilator 5.050 print these 3 lines
    let src = r#"module top;
  logic v = 1, u = 0;
  logic [3:0] be = 4'hF; logic [7:0] bt = 8'hA5; logic [31:0] w = 32'hFFFF_FFFF;
  wire y1 = (v ? be : '0) == '1;
  wire [15:0] y2 = (v ? be : '0) ^ '1;
  wire [7:0] y3 = (v ? '1 : be) & (u ? bt : '1);
  wire [3:0] y4 = (v ? be : '0) | (u ? '1 : '0);
  wire y5 = (u ? bt : '1) != (v ? '1 : be);
  function automatic logic f1(); return (v ? be : '0) != '1; endfunction
  function automatic logic [31:0] f2(); return (v ? w : '0) ^ '1; endfunction
  function automatic logic [7:0] f3(logic [3:0] a, logic b); return (b ? a : '0) | (b ? '0 : '1); endfunction
  localparam logic [3:0] LB = 4'hF; localparam logic LV = 1'b1;
  localparam logic p1 = (LV ? LB : '0) == '1;
  localparam logic [15:0] p2 = (LV ? LB : '0) ^ '1;
  localparam logic [7:0] p3 = (LV ? '1 : LB) & (!LV ? 8'hA5 : '1);
  initial begin #1;
    $display("y %b %h %h %h %b", y1, y2, y3, y4, y5);
    $display("f %b %h %h", f1(), f2(), f3(4'hF, 1'b1));
    $display("p %b %h %h", p1, p2, p3);
  end
endmodule
"#;
    let expected = "\
y 1 fff0 ff f 0\n\
f 0 00000000 0f\n\
p 1 fff0 ff\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn every_width_signedness_and_the_self_determined_positions_hold() {
    // oracle: Icarus 13.0 and Verilator 5.050 print these 15 lines
    let src = r#"module top;
  logic v = 1, u = 0;
  logic a1 = {1{1'b1}};
  logic z1 = 1'd0;
  logic signed s1 = {1{1'b1}};
  logic [1:0] a2 = {2{1'b1}};
  logic [1:0] z2 = 2'd0;
  logic signed [1:0] s2 = {2{1'b1}};
  logic [2:0] a3 = {3{1'b1}};
  logic [2:0] z3 = 3'd0;
  logic signed [2:0] s3 = {3{1'b1}};
  logic [6:0] a7 = {7{1'b1}};
  logic [6:0] z7 = 7'd0;
  logic signed [6:0] s7 = {7{1'b1}};
  logic [7:0] a8 = {8{1'b1}};
  logic [7:0] z8 = 8'd0;
  logic signed [7:0] s8 = {8{1'b1}};
  logic [30:0] a31 = {31{1'b1}};
  logic [30:0] z31 = 31'd0;
  logic signed [30:0] s31 = {31{1'b1}};
  logic [31:0] a32 = {32{1'b1}};
  logic [31:0] z32 = 32'd0;
  logic signed [31:0] s32 = {32{1'b1}};
  logic [32:0] a33 = {33{1'b1}};
  logic [32:0] z33 = 33'd0;
  logic signed [32:0] s33 = {33{1'b1}};
  logic [62:0] a63 = {63{1'b1}};
  logic [62:0] z63 = 63'd0;
  logic signed [62:0] s63 = {63{1'b1}};
  logic [63:0] a64 = {64{1'b1}};
  logic [63:0] z64 = 64'd0;
  logic signed [63:0] s64 = {64{1'b1}};
  logic [64:0] a65 = {65{1'b1}};
  logic [64:0] z65 = 65'd0;
  logic signed [64:0] s65 = {65{1'b1}};
  logic [79:0] a80 = {80{1'b1}};
  logic [79:0] z80 = 80'd0;
  logic signed [79:0] s80 = {80{1'b1}};
  initial begin
    $display("1 %b %b %b %b %b %b %b", (v ? a1 : '0) == '1, (v ? a1 : '0) != '1, (u ? a1 : '0) == '1, (v ? '1 : z1) === (v ? a1 : '0), (v ? s1 : '0) == '1, (v ? a1 : '0) > '1, (v ? '1 : a1) <= (u ? z1 : '1));
    $display("2 %b %b %b %b %b %b %b", (v ? a2 : '0) == '1, (v ? a2 : '0) != '1, (u ? a2 : '0) == '1, (v ? '1 : z2) === (v ? a2 : '0), (v ? s2 : '0) == '1, (v ? a2 : '0) > '1, (v ? '1 : a2) <= (u ? z2 : '1));
    $display("3 %b %b %b %b %b %b %b", (v ? a3 : '0) == '1, (v ? a3 : '0) != '1, (u ? a3 : '0) == '1, (v ? '1 : z3) === (v ? a3 : '0), (v ? s3 : '0) == '1, (v ? a3 : '0) > '1, (v ? '1 : a3) <= (u ? z3 : '1));
    $display("7 %b %b %b %b %b %b %b", (v ? a7 : '0) == '1, (v ? a7 : '0) != '1, (u ? a7 : '0) == '1, (v ? '1 : z7) === (v ? a7 : '0), (v ? s7 : '0) == '1, (v ? a7 : '0) > '1, (v ? '1 : a7) <= (u ? z7 : '1));
    $display("8 %b %b %b %b %b %b %b", (v ? a8 : '0) == '1, (v ? a8 : '0) != '1, (u ? a8 : '0) == '1, (v ? '1 : z8) === (v ? a8 : '0), (v ? s8 : '0) == '1, (v ? a8 : '0) > '1, (v ? '1 : a8) <= (u ? z8 : '1));
    $display("31 %b %b %b %b %b %b %b", (v ? a31 : '0) == '1, (v ? a31 : '0) != '1, (u ? a31 : '0) == '1, (v ? '1 : z31) === (v ? a31 : '0), (v ? s31 : '0) == '1, (v ? a31 : '0) > '1, (v ? '1 : a31) <= (u ? z31 : '1));
    $display("32 %b %b %b %b %b %b %b", (v ? a32 : '0) == '1, (v ? a32 : '0) != '1, (u ? a32 : '0) == '1, (v ? '1 : z32) === (v ? a32 : '0), (v ? s32 : '0) == '1, (v ? a32 : '0) > '1, (v ? '1 : a32) <= (u ? z32 : '1));
    $display("33 %b %b %b %b %b %b %b", (v ? a33 : '0) == '1, (v ? a33 : '0) != '1, (u ? a33 : '0) == '1, (v ? '1 : z33) === (v ? a33 : '0), (v ? s33 : '0) == '1, (v ? a33 : '0) > '1, (v ? '1 : a33) <= (u ? z33 : '1));
    $display("63 %b %b %b %b %b %b %b", (v ? a63 : '0) == '1, (v ? a63 : '0) != '1, (u ? a63 : '0) == '1, (v ? '1 : z63) === (v ? a63 : '0), (v ? s63 : '0) == '1, (v ? a63 : '0) > '1, (v ? '1 : a63) <= (u ? z63 : '1));
    $display("64 %b %b %b %b %b %b %b", (v ? a64 : '0) == '1, (v ? a64 : '0) != '1, (u ? a64 : '0) == '1, (v ? '1 : z64) === (v ? a64 : '0), (v ? s64 : '0) == '1, (v ? a64 : '0) > '1, (v ? '1 : a64) <= (u ? z64 : '1));
    $display("65 %b %b %b %b %b %b %b", (v ? a65 : '0) == '1, (v ? a65 : '0) != '1, (u ? a65 : '0) == '1, (v ? '1 : z65) === (v ? a65 : '0), (v ? s65 : '0) == '1, (v ? a65 : '0) > '1, (v ? '1 : a65) <= (u ? z65 : '1));
    $display("80 %b %b %b %b %b %b %b", (v ? a80 : '0) == '1, (v ? a80 : '0) != '1, (u ? a80 : '0) == '1, (v ? '1 : z80) === (v ? a80 : '0), (v ? s80 : '0) == '1, (v ? a80 : '0) > '1, (v ? '1 : a80) <= (u ? z80 : '1));
    $display("s %b %h %b", 8'd1 << (v ? '1 : '0), 8'd1 << (v ? '1 : '0), (v ? '1 : '0) == (u ? '1 : '0));
    $display("t %h %h %h", (v ? '1 : '0) & (u ? '1 : '0), (v ? '1 : '0) | 8'h00, (v ? '1 : '0) ? 8'h5 : 8'h6);
    $display("u %h %h", (v ? '1 : '0) ^ (u ? '1 : '0), {(v ? 4'h3 : 4'h0)} & (v ? '1 : 4'hF));
  end
endmodule
"#;
    let expected = "\
1 1 0 0 1 1 0 1\n\
2 1 0 0 1 1 0 1\n\
3 1 0 0 1 1 0 1\n\
7 1 0 0 1 1 0 1\n\
8 1 0 0 1 1 0 1\n\
31 1 0 0 1 1 0 1\n\
32 1 0 0 1 1 0 1\n\
33 1 0 0 1 1 0 1\n\
63 1 0 0 1 1 0 1\n\
64 1 0 0 1 1 0 1\n\
65 1 0 0 1 1 0 1\n\
80 1 0 0 1 1 0 1\n\
s 00000010 02 0\n\
t 0 ff 05\n\
u 1 3\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn four_state_arms_keep_their_unknown_bits() {
    // oracle: Icarus 13.0 alone (Verilator is 2-state)
    let src = r#"module top;
  logic v = 1, u = 0;
  logic [7:0] x8 = 8'b1x0z1x0z; logic [3:0] n4 = 4'b1010;
  initial begin
    $display("x %b %b %b", (v ? x8 : '0) === '1, (v ? x8 : 'x) !== 'x, (u ? x8 : 'z) == 'z);
    $display("y %b %b", (v ? n4 : 'x) === 4'b1010, (u ? n4 : 'x) === (u ? 4'bx : 'x));
    $display("z %b %b", (u ? n4 : 'x) === 'x, (u ? 'z : n4) !== (v ? 'x : 4'hf));
  end
endmodule
"#;
    let expected = "\
x 0 1 x\n\
y 1 1\n\
z 1 1\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn the_other_operand_may_be_any_kind_of_sized_expression() {
    // oracle: Icarus 13.0 and Verilator 5.050 print these 15 lines
    let src = r#"module top;
  typedef struct packed { logic [3:0] a; logic [3:0] b; } st_t;
  logic v = 1, u = 0; int i = 0;
  logic [3:0] be = 4'hF; logic [7:0] bt = 8'hFF; logic [3:0] arr [0:1];
  st_t s = 8'hFF;
  function automatic logic [3:0] f4(input logic [3:0] x); return x; endfunction
  initial begin
    arr[0] = 4'hF; arr[1] = 4'hF;
    $display("call %b", (v ? f4(be) : '0) != '1);
    $display("memb %b", (v ? s.a : '0) != '1);
    $display("elem %b", (v ? arr[i] : '0) != '1);
    $display("vsel %b", (v ? bt[i +: 4] : '0) != '1);
    $display("psel %b", (v ? bt[7:4] : '0) != '1);
    $display("cast %b", (v ? 4'(bt) : '0) != '1);
    $display("sgnd %b", (v ? $signed(be) : '0) != '1);
    $display("unsg %b", (v ? $unsigned(be) : '0) != '1);
    $display("rep  %b", (v ? {2{be}} : '0) != '1);
    $display("pre  %b", (v ? ~be : '0) != '1);
    $display("red  %b", (v ? &be : '0) != '1);
    $display("shl  %b", (v ? be << 1 : '0) != '1);
    $display("add  %b", (v ? be + 4'd0 : '0) != '1);
    $display("tern %b", (v ? (u ? be : 4'h0) : '0) != '1);
    $display("str  %b", (v ? $bits(be) : '0) != '1);
  end
endmodule
"#;
    let expected = "\
call 0\n\
memb 0\n\
elem 0\n\
vsel 0\n\
psel 0\n\
cast 0\n\
sgnd 0\n\
unsg 0\n\
rep  0\n\
pre  1\n\
red  0\n\
shl  1\n\
add  0\n\
tern 1\n\
str  1\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn an_operand_the_elaborator_cannot_size_up_front_is_measured() {
    // oracle: Verilator 5.050 prints these 14 lines (Icarus 13.0 does not take the type-name cast)
    let src = r#"module top;
  logic v = 1; logic [3:0] be = 4'hF; logic [7:0] bt = 8'h01; int ii = 1;
  logic [3:0] mem [0:3]; logic [3:0] q [$]; logic [3:0] aa [string];
  function automatic logic [3:0] f4(input logic [3:0] x); return x; endfunction
  typedef enum logic [3:0] {A = 4'h1, B = 4'hF} e_t; e_t en = B;
  class C; logic [3:0] m = 4'hF; function logic [3:0] g(); return m; endfunction endclass
  C c;
  initial begin
    c = new; q.push_back(4'hF); aa["k"] = 4'hF; mem[0] = 4'hF;
    $display("fn   %b", (v ? f4(be) : '0) != '1);
    $display("cnt  %b", (v ? $countones(bt) : '0) != '1);
    $display("clog %b", (v ? $clog2(ii) : '0) != '1);
    $display("enum %b", (v ? en : '0) != '1);
    $display("encast %b", (v ? e_t'(be) : '0) != '1);
    $display("cfld %b", (v ? c.m : '0) != '1);
    $display("cmth %b", (v ? c.g() : '0) != '1);
    $display("queue %b", (v ? q[0] : '0) != '1);
    $display("assoc %b", (v ? aa["k"] : '0) != '1);
    $display("memb  %b", (v ? mem[0] : '0) != '1);
    $display("int  %b", (v ? ii : '0) != '1);
    $display("tick %b", (v ? ii + 1 : '0) != '1);
    $display("neg  %b", (v ? -be : '0) != '1);
    $display("size %b", (v ? $size(be) : '0) != '1);
  end
endmodule
"#;
    let expected = "\
fn   0\n\
cnt  1\n\
clog 1\n\
enum 0\n\
encast 0\n\
cfld 0\n\
cmth 0\n\
queue 0\n\
assoc 0\n\
memb  0\n\
int  1\n\
tick 1\n\
neg  1\n\
size 1\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn a_call_in_the_ternary_runs_once_per_evaluation() {
    // oracle: Icarus 13.0 and Verilator 5.050 print these 4 lines
    let src = r#"module top;
  int n = 0; logic v = 1; logic [3:0] x; logic [7:0] y;
  function logic [3:0] f(); n = n + 1; return 4'hF; endfunction
  function automatic logic [3:0] g(); n = n + 10; return 4'hF; endfunction
  initial begin
    x = (v ? f() : '1);
    $display("a n=%0d x=%h", n, x);
    y = (v ? g() : '1);
    $display("b n=%0d y=%h", n, y);
    y = (v ? g() : '1) & '1;
    $display("c n=%0d y=%h", n, y);
    if ((v ? f() : '1) == '1) $display("d n=%0d", n);
  end
endmodule
"#;
    let expected = "\
a n=1 x=f\n\
b n=11 y=0f\n\
c n=21 y=0f\n\
d n=22\n\
";
    assert_eq!(run(src), expected);
}

#[test]
fn a_constant_wildcard_compare_with_a_fill_on_the_left() {
    // oracle: Icarus 13.0 and Verilator 5.050 print these 2 lines
    let src = r#"module top;
  localparam logic [3:0] K = 4'b1111;
  localparam logic a1 = '1 ==? 4'b1?11;
  localparam logic a2 = '1 ==? 4'b1111;
  localparam logic a3 = '1 !=? 4'b1?11;
  localparam logic a4 = 4'b1111 ==? 4'b1?11;
  localparam logic a5 = K ==? 4'b1?11;
  localparam logic a6 = '1 ==? 8'b1?11_1111;
  localparam logic a7 = '1 ==? 8'b1111_1111;
  localparam logic a8 = '0 ==? 4'b0?00;
  if ('1 ==? 4'b1?11) begin : g localparam int Y = 1; end else begin : g localparam int Y = 0; end
  initial begin
    $display("%b %b %b %b %b %b %b %b %0d", a1, a2, a3, a4, a5, a6, a7, a8, g.Y);
    $display("%b", '1 ==? 4'b1?11);
  end
endmodule
"#;
    let expected = "\
1 1 0 1 1 1 1 1 1\n\
1\n\
";
    assert_eq!(run(src), expected);
}
