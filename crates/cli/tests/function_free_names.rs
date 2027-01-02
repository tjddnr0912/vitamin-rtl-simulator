//! A function of a module, an interface or a generate block that is copied into its caller names what
//! the scope that declares it can see (IEEE 1800-2017 23.9), in the ranges of its formals and result, in
//! its locals and its body, and in a constant call; the default of an argument is read there too
//! (13.5.3). The arguments stay the caller's.
//!
//! `want` is what iverilog 13.0 and verilator 5.054 print, or the one of them that runs the program.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The design's own lines and the errors, on one backend.
fn vita(src: &str, backend: &str) -> Vec<String> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_ffn_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend, "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let all = [out.stdout, out.stderr].concat();
    (String::from_utf8_lossy(&all).lines())
        .filter(|l| {
            !(l.starts_with("warning[")
                || l.starts_with("errors=")
                || l.starts_with("simulation ")
                || l.contains(": warning["))
        })
        .map(str::to_string)
        .collect()
}

fn prints(what: &str, src: &str, want: &[&str]) {
    for backend in ["native", "interp"] {
        assert_eq!(vita(src, backend), *want, "{what}, {backend}");
    }
}

/// A function that is copied into its caller reads a free name, the range of its result and of a local,
/// and its own names at the scope that declares it: nested calls, a label and a type parameter.
#[test]
fn a_copy_reads_its_home() {
    prints(
        "first program",
        r#"module top; parameter W = 4; parameter K = 3; bit [7:0] b8 = 8'd200; int glob = 1;
function [W-1:0] f(input int a); f = a; endfunction
function [15:0] h(input [W-1:0] a); h = a; endfunction
function [15:0] b(input int a); b = a + K; endfunction
function [15:0] l(input int a); reg [W-1:0] t; begin t = a; l = t; end endfunction
function [15:0] r(input int a); return a + K; endfunction
function automatic [W-1:0] fa(input int a); fa = a; endfunction
function [15:0] lo(input int a); integer i; begin lo = 0; for (i = 0; i < W; i = i + 1) lo = lo + a; end endfunction
function [15:0] ls(input [15:0] a); ls = a[W-1:0]; endfunction
function [15:0] lc(input [15:0] a); lc = {W{1'b1}}; endfunction
generate if (1) begin : g localparam W = 9; localparam K = 100; wire [15:0] w1; assign w1 = f(-1); wire [15:0] w2 = h(-1);
 initial begin #1;
 $display("a %h %h %0d", f(-1), 16'(f(-1)), $bits(f(-1)));
 $display("b %h", h(-1));
 $display("c %0d", b(1));
 $display("d %h", l(-1));
 $display("e %0d", r(1));
 $display("f %h", fa(-1));
 $display("g %0d", lo(1));
 $display("h %h", ls(16'hffff));
 $display("i %h", lc(16'hffff));
 $display("j %h %h", w1, w2);
 end end endgenerate
initial #5 $finish;
endmodule
"#,
        &[
            "a f 000f 4",
            "b 000f",
            "c 4",
            "d 000f",
            "e 4",
            "f f",
            "g 4",
            "h 000f",
            "i 000f",
            "j 000f 000f",
        ],
    );
    prints(
        "second program",
        r#"module sub #(parameter W = 4) (output [15:0] o); 
function [W-1:0] f(input int a); f = a; endfunction
genvar i;
generate for (i = 0; i < 2; i = i + 1) begin : g localparam W = 7 + i; wire [15:0] x; assign x = f(-1); end endgenerate
assign o = g[0].x;
wire [15:0] o1 = g[1].x;
endmodule
module top; wire [15:0] a, b; sub #(3) u1(a); sub #(5) u2(b);
initial begin #1; $display("a %h %h %h", a, b, u2.o1); $finish; end endmodule
"#,
        &["a 0007 001f 001f"],
    );
    prints(
        "third program",
        r#"module top; parameter W = 4; int cnt = 5; wire [3:0] en = 4'h3; logic [7:0] d = 8'h5a;
function [7:0] rd(input int a); rd = d + a; endfunction
function [7:0] rc(input int a); rc = cnt + a; endfunction
function [7:0] re(input int a); return cnt + a; endfunction
function automatic [7:0] ra(input int a); ra = cnt + a; endfunction
function [7:0] cs(input [1:0] a); case (a) 0: cs = W; 1: cs = W + 1; default: cs = 0; endcase endfunction
function [7:0] ifg(input int a); if (a > W) ifg = 1; else ifg = 2; endfunction
function [7:0] nest(input int a); nest = ifg(a) + W; endfunction
task tk(input int a); $display("tk %0d %0d", W, a + cnt); endtask
genvar i;
generate for (i = 0; i < 2; i = i + 1) begin : g localparam W = 7 + i; int cnt = 50 + i; wire [7:0] d = 8'h11;
 wire [7:0] x1 = rd(1), x2 = rc(1), x3 = cs(1), x4 = ifg(6), x5 = nest(6);
 initial begin #(1 + i);
 $display("a%0d %h %0d %0d %0d", i, rd(1), rc(1), re(1), ra(1));
 $display("b%0d %0d %0d %0d", i, cs(1), ifg(6), nest(6));
 $display("c%0d %h %0d %0d %0d %0d", i, x1, x2, x3, x4, x5);
 tk(1);
 end end endgenerate
initial #9 $finish;
endmodule
"#,
        &[
            "a0 5b 6 6 6",
            "b0 5 1 5",
            "c0 5b 6 5 1 5",
            "tk 4 6",
            "a1 5b 6 6 6",
            "b1 5 1 5",
            "c1 5b 6 5 1 5",
            "tk 4 6",
        ],
    );
    prints(
        "fourth program",
        r#"module top; function int k(input int a); k = a + 1; endfunction function int f(input int a); f = k(a) * 2; endfunction
if (1) begin : g function int k(input int a); k = a + 100; endfunction wire [31:0] w = f(1); initial begin #1 $display("t r %0d %0d %0d", f(1), k(1), w); end end endmodule
"#,
        &["t r 4 101 4"],
    );
    prints(
        "fifth program",
        r#"module top; localparam K = 2; function int f(input int a); f = a + K; endfunction
if (1) begin : g localparam K = 30; function int h(input int a); h = f(a) + K; endfunction if (1) begin : i localparam K = 500; initial #1 $display("t r %0d %0d", f(1), h(1)); end end endmodule
"#,
        &["t r 3 33"],
    );
    prints(
        "sixth program",
        r#"module top; typedef enum {A = 3, B = 4} e; function int f(input int a); f = a + B; endfunction
if (1) begin : g typedef enum {B = 40, C = 50} e2; initial #1 $display("t r %0d", f(1)); end endmodule
"#,
        &["t r 5"],
    );
    prints(
        "seventh program",
        r#"module top; localparam B = 3; function int f(input int a); typedef enum {A = 10, C = 20} e; e x; begin x = C; f = x + a + B; end endfunction
for (genvar B = 1; B < 3; B++) begin : g for (genvar C = 1; C < 2; C++) begin : h initial #(B) $display("t%0d r %0d %0d %0d", B, f(1), B, C); end end endmodule
"#,
        &["t1 r 24 1 1", "t2 r 24 2 1"],
    );
    prints(
        "eighth program",
        r#"module m #(parameter type T = bit [7:0]); function T f(input int a); f = a; endfunction function int g2(input T a); g2 = a; endfunction function int l(input int a); T t; begin t = a; l = t; end endfunction
if (1) begin : g localparam type T = bit [15:0]; initial begin #1 $display("t%0d r %h %0d", $bits(T), f(511), g2(511)); $display("t%0d u %0d", $bits(T), l(511)); end end endmodule
module top; m u(); endmodule
"#,
        &["t16 r ff 255", "t16 u 255"],
    );
    prints(
        "ninth program",
        r#"module top; int V = 5; function int f(input int a); int V; begin V = a * 2; f = V + 1; end endfunction function int h(input int V); h = V + 1; endfunction
if (1) begin : g localparam V = 9; initial #1 $display("t r %0d %0d %0d", f(1), h(2), f(h(V))); end endmodule
"#,
        &["t r 3 3 21"],
    );
    prints(
        "tenth program",
        r#"module top; parameter W = 4; int V = 5; function automatic [W-1:0] f(input int a); int k; k = a + V; if (k > W) return k; else return W; endfunction
if (1) begin : g localparam W = 9; int V = 50; wire [15:0] x = f(-1) + 4'd15; localparam Q = r(3); logic [r(2):0] w; initial #1 $display("t r %h %h %0d %0d", x, f(20), Q, $bits(w)); end function automatic int r(input int a); return a <= 0 ? W : r(a - 1) + 1; endfunction endmodule
"#,
        &["t r 0013 9 7 7"],
    );
}

/// The same wherever the call stands: a generate condition, statements, a port list (of an instance, a
/// gate, an interface, over a genvar), a process, an assertion and a constant in a port list.
#[test]
fn every_place_of_a_call() {
    prints(
        "first program",
        r#"module m #(parameter K = 2); function int f(input int a); f = a + K; endfunction
if (1) begin : g localparam K = 30; if (f(1) > 20) begin : a initial #1 $display("t r big"); end else begin : b initial #1 $display("t r small"); end
 for (genvar i = 0; i < f(0); i++) begin : l initial #2 $display("t l%0d %0d", i, f(i)); end logic [f(1):0] w; initial #1 $display("t w %0d", $bits(w)); sb #(.P(f(5))) u(); end endmodule
module sb #(parameter P = 1); initial #1 $display("t p %0d", P); endmodule
module top; m u(); endmodule
"#,
        &["t r small", "t w 4", "t p 7", "t l0 2", "t l1 3"],
    );
    prints(
        "second program",
        r#"module top; localparam K = 2; int V = 5; function int f(input int a); f = a + K; endfunction function int v(input int a); v = a + V; endfunction
if (1) begin : g localparam K = 30; int V = 50; int z = f(1); int a = 0; logic clk = 0; int n = 0;
 initial begin #(f(1)) $display("t d %0t", $time); case (3) f(1): $display("t c 1"); default: $display("t c 2"); endcase
 repeat (f(1)) n++; $display("t n %0d z %0d", n, z); a <= f(2); #1 $display("t a %0d", a); fork begin wait (v(1) == 9); $display("t w %0t", $time); end begin #3 top.V = 8; end join
 $display("t q %0d", v(1) inside {[9:9]}); if (v(1) > 20) $display("t i 1"); else $display("t i 2"); end end endmodule
"#,
        &[
            "t d 3",
            "t c 1",
            "t n 3 z 3",
            "t a 4",
            "t w 7",
            "t q 1",
            "t i 2",
        ],
    );
    prints(
        "third program",
        r#"module sub #(parameter W = 3) (input [31:0] i, j); function [W-1:0] f(input int a); f = a + 1; endfunction initial #1 $display("t%0d r %h %h %h", W, i, j, f(-2)); endmodule
module top; parameter W = 5; parameter K = 9; int V = 6; function [W-1:0] f(input int a); f = a; endfunction function int q(input int a); q = a + K + V; endfunction
sub #(3) u(.i(f(-1)), .j(q(1))); sub #(.W(f(4))) v(f(-1), {2{f(-1)}}); if (1) begin : g localparam W = 2; localparam K = 1; int V = 0; sub #(.W(f(7))) u(.i(f(-1)), .j(q(1))); end endmodule
"#,
        &[
            "t3 r 0000001f 00000010 7",
            "t4 r 0000001f 000003ff f",
            "t7 r 0000001f 00000010 7f",
        ],
    );
    prints(
        "fourth program",
        r#"module sub (input [31:0] i, j); initial #1 $display("%m r %0d %0d", i, j); endmodule
module top; localparam K = 1; function int f(input int a); f = a + K; endfunction
if (1) begin : g localparam K = 100; function int f(input int a); f = a + K; endfunction sub u(f(1), 32'd7); if (1) begin : h localparam K = 5; sub u(.i(f(2)), .j(K)); end end sub z(f(1), 32'd8); endmodule
"#,
        &["top.g.u r 101 7", "top.g.h.u r 102 5", "top.z r 2 8"],
    );
    prints(
        "fifth program",
        r#"module top; localparam K = 2; function f(input [3:0] a); f = a[K]; endfunction wire y, z, w; bufif1 (y, f(4'b0100), 1'b1);
if (1) begin : g localparam K = 1; wire y, z; and (y, f(4'b0100), 1'b1); or (z, f(4'b0010), 1'b0); initial #1 $display("t g %b %b", y, z); end initial #1 $display("t m %b", y); endmodule
"#,
        &["t g 1 0", "t m 1"],
    );
    prints(
        "sixth program",
        r#"interface ii #(parameter W = 3) (input [31:0] x); localparam K = 50; logic [31:0] y; function int f(input int a); f = a + K; endfunction assign y = f(x); endinterface
module top; localparam K = 2; function int f(input int a); f = a + K; endfunction ii a(.x(f(1))); ii #(.W(f(3))) c(.x(32'd9));
if (1) begin : g localparam K = 30; ii b(.x(f(1))); initial #2 $display("t b %0d %0d", b.x, b.y); end initial #1 $display("t a %0d %0d %0d %0d", a.x, a.y, c.W, c.f(1)); endmodule
"#,
        &["t a 3 53 5 51", "t b 3 53"],
    );
    prints(
        "seventh program",
        r#"module sub (output [7:0] o, input [7:0] i); assign o = i + 1; endmodule
module top; localparam K = 2; function [3:0] f(input [7:0] a); f = a[3:0] + K; endfunction reg [7:0] r = 1; wire [7:0] m [0:15];
for (genvar K = 0; K < 3; K = K + 1) begin : l wire [7:0] o; sub u(o, f(r) + K); initial #(K+1) $display("t%0d o %0d", K, o); end endmodule
"#,
        &["t0 o 4", "t1 o 5", "t2 o 6"],
    );
    prints(
        "eighth program",
        r#"module top; int V = 5; function int f(input int a); f = a + V; endfunction
initial begin : b int V; V = 60; begin : c int a; a = 3; #1 $display("t r %0d %0d", f(a), f(V)); end end
initial begin automatic int V = 70; #2 $display("t s %0d", f(1)); for (int V = 0; V < 2; V++) $display("t u%0d %0d", V, f(V)); end endmodule
"#,
        &["t r 8 65", "t s 6", "t u0 5", "t u1 6"],
    );
    prints(
        "ninth program",
        r#"module top; int V = 5; function int v(input int a); v = a + V; endfunction
if (1) begin : g int V = 50; logic clk = 0; always #5 clk = ~clk; int p = 0, q = 0;
 assert property (@(posedge clk) v(1) == 6) p++; else q++; initial begin #1 assert (v(1) == 6) $display("t i ok"); else $display("t i bad"); #30 $display("t r %0d %0d", p, q); $finish; end end endmodule
"#,
        &["t i ok", "t r 3 0"],
    );
    prints(
        "tenth program",
        r#"module sub #(parameter T = 0) (input [31:0] i); localparam K = 90; initial #(T) $display("t%0d i %h", T, i); endmodule
module top; localparam K = 2; function int q(input int a); q = a + K; endfunction reg [31:0] v = 32'habcd_1234;
if (1) begin : g localparam K = 7; sub #(1) a(.i({q(1){1'b1}})); sub #(2) b(.i(v[q(1):0])); sub #(3) c(.i(v[q(2) +: 4])); sub #(q(2)) d(.i(32'd1)); sub #(5) e(.i(q(1)'(v))); end
for (genvar K = 0; K < 2; K++) begin : l sub #(6 + K) a(.i({q(1 + K){1'b1}})); end endmodule
"#,
        &[
            "t1 i 00000007",
            "t2 i 00000004",
            "t3 i 00000003",
            "t4 i 00000001",
            "t5 i 00000004",
            "t6 i 00000007",
            "t7 i 0000000f",
        ],
    );
}

/// The arguments are the caller's text: the formals of the routine around the call, its actuals and its
/// constants mean what they mean there, and are no names of the callee.
#[test]
fn the_callers_own_names_stay_the_callers() {
    prints(
        "first program",
        r#"module top; parameter W = 12; function automatic [15:0] f(input [W-1:0] a); return a; endfunction reg [3:0] x = 15, y = 1; task t(input int W, input int q); $display("t t %h %0d", f(x + y), W); endtask task automatic u(input int W); $display("t u %h %0d", f(x + y), W); endtask function int h(input int W); h = f(x + y) + W; endfunction
initial begin #1 t(1, 2); u(3); $display("t h %h", h(4)); begin : b int W; W = 5; $display("t b %h %0d", f(x + y), W); end for (int W = 0; W < 2; W++) $display("t l%0d %h", W, f(x + y)); end endmodule
"#,
        &[
            "t t 0010 1",
            "t u 0010 3",
            "t h 00000014",
            "t b 0010 5",
            "t l0 0010",
            "t l1 0010",
        ],
    );
    prints(
        "second program",
        r#"module top; localparam K = 2; int V = 5; function [K+5:0] f(input int a, input [K:0] b); f = a + K + b; endfunction
if (1) begin : g localparam K = 30; int V = 50; initial #1 $display("t r %0d %0d %0d", f(K, V), f(V, K), f(f(K, 1), K[2:0])); end
task t(input int K, input int a); int b; b = 3; $display("t t %0d %0d", f(K, a), f(a, K + b)); endtask initial #2 t(11, 12); endmodule
"#,
        &["t r 34 58 41", "t t 17 20"],
    );
    prints(
        "third program",
        r#"module top; parameter W = 4; function [W-1:0] f(input [W-1:0] a); f = a; endfunction function automatic [W-1:0] h(input [W-1:0] a); return a; endfunction
task t(input int W, input int q); reg [31:0] m; begin m = {f(8'hff), h(8'hff)}; $display("t t %h %0d %0d %0d", m, $bits(f(0)), $bits(h(0)), W); end endtask initial #1 t(9, 1); endmodule
"#,
        &["t t 000000ff 4 4 9"],
    );
    prints(
        "fourth program",
        r#"module top; localparam K = 2; function int q(input int a); q = a + K; endfunction function [K+1:0] h(input int a); h = a; endfunction
task t(input int K, input [31:0] v); reg [31:0] m; begin m = {q(1){1'b1}}; $display("t a %h %h %h %0d", m, v[q(2) +: 4], q(3)'(v), K); m = h(-1) + 1; $display("t b %h %0d", m, $bits({h(0), 1'b1})); repeat (q(0)) m = m + 1; $display("t c %h", m); end endtask
task automatic ta(input int K, input [31:0] v); reg [31:0] m; begin m = {q(1){1'b1}}; $display("t d %h %h %h %0d", m, v[q(2) +: 4], q(3)'(v), K); end endtask
initial begin #1 t(9, 32'habcd_1234); ta(9, 32'habcd_1234); begin : b int K; K = 30; $display("t e %h", {q(1){1'b1}}); end end endmodule
"#,
        &[
            "t a 00000007 3 14 9",
            "t b 00000010 5",
            "t c 00000012",
            "t d 00000007 3 14 9",
            "t e 7",
        ],
    );
    prints(
        "fifth program",
        r#"module top; localparam K = 2; function int q(input int a); q = a + K; endfunction function [K+1:0] h(input int a); h = a; endfunction
task t(input int K, input [31:0] v); $display("t a %h %h %h %0d %0d", {q(1){1'b1}}, v[q(2) +: 4], q(3)'(v), K, $bits(h(0))); endtask
task o(input [31:0] v, output int K); begin K = v[q(2) +: 4]; K = K + $bits({h(0), 1'b1}); end endtask int r;
initial begin #1 t(9, 32'habcd_1234); o(32'habcd_1234, r); $display("t b %0d", r); end endmodule
"#,
        &["t a 7 3 14 9 4", "t b 8"],
    );
}

/// A free name of each kind: a real, a string, a memory, a struct, a dynamic array, a hierarchical
/// name down, through an instance and through the own module.
#[test]
fn every_kind_of_free_name() {
    prints(
        "first program",
        r#"module top; localparam real R = 1.5; real v = 2.5; function real f(input int a); f = a * R + v; endfunction
if (1) begin : g localparam real R = 10.0; real v = 20.0; initial #1 $display("t r %0.2f", f(2)); end endmodule
"#,
        &["t r 5.50"],
    );
    prints(
        "second program",
        r#"module top; localparam string S = "ab"; string q = "xy"; function int f(input string a); f = (a == S) + 2 * (a == q); endfunction
if (1) begin : g localparam string S = "cd"; string q = "zz"; initial #1 $display("t r %0d %0d %0d", f("ab"), f("cd"), f("xy")); end endmodule
"#,
        &["t r 1 0 2"],
    );
    prints(
        "third program",
        r#"module top; reg [7:0] mem [0:3]; function [7:0] f(input [1:0] a); f = mem[a]; endfunction
if (1) begin : g reg [7:0] mem [0:7]; integer k; initial begin for (k = 0; k < 8; k = k + 1) mem[k] = 100 + k; for (k = 0; k < 4; k = k + 1) top.mem[k] = k + 1; #1 $display("t r %0d %0d", f(0), f(3)); end end endmodule
"#,
        &["t r 1 4"],
    );
    prints(
        "fourth program",
        r#"module top; typedef struct packed {logic [3:0] a; logic [3:0] b;} s_t; s_t s = 8'h12; function [7:0] f(input int x); f = s.a + s.b * 2; endfunction
if (1) begin : g typedef struct packed {logic [7:0] b; logic [7:0] a;} r_t; r_t s = 16'h7788; initial #1 $display("t r %0d", f(0)); end endmodule
"#,
        &["t r 5"],
    );
    prints(
        "fifth program",
        r#"module top; localparam K = 1; function int f(input int b[]); f = b[K] + b.size() + K; endfunction
if (1) begin : g localparam K = 2; int d[]; initial begin d = new[4]; d[1] = 10; d[2] = 200; #1 $display("t r %0d", f(d)); end end endmodule
"#,
        &["t r 15"],
    );
    prints(
        "sixth program",
        r#"module top; if (1) begin : g1 int x = 7; end
function int f(input int a); f = a + g1.x; endfunction
if (1) begin : h if (1) begin : g1 int x = 70; end initial #1 $display("t r %0d", f(1)); end endmodule
"#,
        &["t r 8"],
    );
    prints(
        "seventh program",
        r#"module sb; int x = 3; endmodule
module top; sb u(); function int f(input int a); f = a + u.x; endfunction
if (1) begin : h sb u(); initial begin u.x = 30; #1 $display("t r %0d", f(1)); end end endmodule
"#,
        &["t r 4"],
    );
    prints(
        "eighth program",
        r#"module top; function int f(input int a); f = a + g.x; endfunction
if (1) begin : g int x = 7; if (1) begin : k initial #1 $display("t r %0d", f(1)); end end endmodule
"#,
        &["t r 8"],
    );
}

/// A name declared below the function or below the call, an implicit net and a `defparam`.
#[test]
fn declared_later_and_overridden() {
    prints(
        "first program",
        r#"module top; if (1) begin : g localparam W = 9; wire [31:0] y = f(-1); initial begin #1 $display("t r %h", y); $display("t s %h", f(-1)); end end
parameter W = 4; function [W-1:0] f(input int a); f = a; endfunction endmodule
"#,
        &["t r 0000000f", "t s f"],
    );
    prints(
        "second program",
        r#"module top; function [7:0] f(input [7:0] a); f = a ^ M; endfunction if (1) begin : g localparam M = 8'hff; initial #1 $display("t r %h", f(8'h0f)); localparam X = f(8'h01); initial #2 $display("t s %h", X); end localparam M = 8'h3c; endmodule
"#,
        &["t r 33", "t s 3d"],
    );
    prints(
        "third program",
        r#"module top; assign foo = 1'b1; function int f(input int a); f = a + foo; endfunction
if (1) begin : g wire foo = 1'b0; initial #1 $display("t r %0d", f(1)); end endmodule
"#,
        &["t r 2"],
    );
    prints(
        "fourth program",
        r#"module m; parameter W = 4; function [W-1:0] f(input int a); f = a; endfunction if (1) begin : g localparam W = 9; localparam L = f(-1); initial #1 $display("t r %h %h", f(-1), L); end endmodule module top; m u(); defparam u.W = 7; endmodule
"#,
        &["t r 7f 7f"],
    );
}

/// A constant call (a localparam, a range, a condition, a replication, a select) reads the home too, also
/// under a loop whose genvar has a name the function uses; its arguments are read where it stands.
#[test]
fn a_constant_call_reads_its_home() {
    prints(
        "first program",
        r#"package p; localparam K = 7; function int h(input int a); h = a + K; endfunction endpackage
module top; localparam K = 2; function int k(input int a); k = a + K; endfunction function int f(input int a); f = k(a) * p::h(K); endfunction function int l(input int a); int i; begin l = 0; for (i = 0; i < K; i = i + 1) l = l + k(i); end endfunction
function [K:0] rr(input [K+1:0] a); reg [K:0] t; begin t = a; rr = t; end endfunction
if (1) begin : g localparam K = 5; localparam A = f(K); localparam B = l(1); localparam C = rr(8'hff); localparam D = f(k(K)); localparam E = p::h(K); initial #1 $display("t r %0d %0d %0h %0d %0d", A, B, C, D, E); initial #2 $display("t s %0d %0d %0h %0d %0d", f(K), l(1), rr(8'hff), f(k(K)), p::h(K)); end endmodule
"#,
        &["t r 63 5 7 81 12", "t s 63 5 7 81 12"],
    );
    prints(
        "second program",
        r#"module top; localparam [7:0] K = 200; localparam signed [7:0] S = -3; localparam real R = 1.5; function real r(input int a); r = a * R; endfunction function int f(input int a); f = a + K + S; endfunction
for (genvar K = 1; K < 2; K++) for (genvar S = 1; S < 2; S++) for (genvar R = 1; R < 2; R++) begin : g localparam X = f(0); localparam Y = $clog2(f(1)); initial #1 $display("t x %0d %0d %0d %0.2f", X, Y, f(0), r(3)); end initial #2 $display("t y %0d %0d %0.2f", f(0), K + S, r(1)); endmodule
"#,
        &["t x 453 9 453 4.50", "t y 453 197 1.50"],
    );
    prints(
        "third program",
        r#"module top; localparam K = 7; function int f(input int a); f = a + K; endfunction for (genvar K = 1; K < 3; K++) begin : g localparam X = f(0); initial #(K) $display("t%0d x %0d %0d", K, X, f(0)); end endmodule
"#,
        &["t1 x 7 7", "t2 x 7 7"],
    );
    prints(
        "fourth program",
        r#"module m #(parameter N = 3); localparam L = N * 2; function int f(input int a); f = a * L; endfunction if (f(1) > 5) begin : g localparam L = 1; if (f(1) > 5) begin : h localparam L = 0; case (f(2)) 12: begin : c initial #1 $display("t%0d r c12 %0d", N, f(3)); end 16: begin : c initial #1 $display("t%0d r c16 %0d", N, f(3)); end default: begin : c initial #1 $display("t%0d r d", N); end endcase end end endmodule
module top; m a(); m #(4) b(); endmodule
"#,
        &["t3 r c12 18", "t4 r c16 24"],
    );
    prints(
        "fifth program",
        r#"module top; localparam int LIM = 7; function int f(input int a = LIM); f = a; endfunction function automatic int h(input int a = LIM); return a; endfunction for (genvar LIM = 0; LIM < 2; LIM++) begin : g localparam X = f(); localparam Y = h(); initial #(LIM+1) $display("t%0d r %0d %0d", LIM, X, Y); end endmodule
"#,
        &["t0 r 7 7", "t1 r 7 7"],
    );
    prints(
        "sixth program",
        r#"module top; localparam i = 7; if (1) begin : o localparam i = 9; function int f(input int a); f = a + i; endfunction for (genvar i = 1; i < 3; i++) begin : l initial #(i) $display("t%0d r %0d %0d", i, f(1), g(1)); localparam X = g(1); initial #(i+4) $display("t%0d x %0d", i, X); end end
function int g(input int a); g = a + i; endfunction endmodule
"#,
        &["t1 r 10 8", "t2 r 10 8", "t1 x 8", "t2 x 8"],
    );
    prints(
        "seventh program",
        r#"module top; for (genvar o = 0; o < 2; o++) begin : z localparam K = 7 + o; function int f(input int a); f = a + K + o; endfunction for (genvar K = 1; K < 3; K++) begin : g for (genvar o = 5; o < 6; o++) begin : y initial #(z[0].K + K) $display("t%0d%0d x %0d", K, o, f(0)); end end end endmodule
"#,
        &["t15 x 7", "t15 x 9", "t25 x 7", "t25 x 9"],
    );
    prints(
        "eighth program",
        r#"module top; localparam K = 2; function int q(input int a); q = a * 10 + K; endfunction function int r(input int a); r = q(a + K) + q(K); endfunction
if (1) begin : g localparam K = 7; localparam A = q(K); localparam B = q(q(K) + K); localparam C = r(K); initial #1 $display("t a %0d %0d %0d / %0d %0d %0d", A, B, C, q(K), q(q(K) + K), r(K)); end
for (genvar K = 1; K < 3; K++) begin : l localparam A = q(K); localparam B = r(q(K)); initial #(K + 1) $display("t%0d l %0d %0d / %0d %0d", K, A, B, q(K), r(q(K))); end endmodule
"#,
        &[
            "t a 72 792 114 / 72 792 114",
            "t1 l 12 164 / 12 164",
            "t2 l 22 264 / 22 264",
        ],
    );
    prints(
        "ninth program",
        r#"module m #(parameter P = 1); localparam K = 7; function int f(input int a); f = a + K; endfunction
  for (genvar K = 1; K < 3; K++) begin : g localparam X = f(0); logic [f(1):0] w; if (f(0) == 7) begin : y initial #(P*4+K) $display("t%0d%0d x %0d %0d %0d", P, K, X, $bits(w), f(0)); end end endmodule
module top; for (genvar P = 1; P < 3; P++) begin : o for (genvar K = 5; K < 6; K++) begin : q m #(P) u(); end end endmodule
"#,
        &["t11 x 7 9 7", "t12 x 7 9 7", "t21 x 7 9 7", "t22 x 7 9 7"],
    );
    prints(
        "tenth program",
        r#"module top; localparam W = 4; function automatic logic [7:0] r(input int a); logic [7:0] t; t = {W{1'b1}}; r = t; endfunction function automatic logic [7:0] c(input int a); c = W'(8'hFF); endfunction function int l(input int a); int i; begin l = 0; for (i = 0; i < W; i = i + 1) l = l + a; end endfunction function int s(input int a); s = a[W-1:0] + (a > W ? 100 : 200); endfunction
if (1) begin : g localparam W = 8; localparam logic [7:0] R = r(2); localparam logic [7:0] C = c(2); localparam int L = l(3); initial #1 $display("t p %b %b %0d / %b %b %0d %0d", R, C, L, r(2), c(2), l(3), s(23)); end endmodule
"#,
        &["t p 00001111 00001111 12 / 00001111 00001111 12 107"],
    );
}

/// The range of a formal cuts or extends its argument, and `$bits` of a call and the context it gives
/// are those of the home's ranges.
#[test]
fn the_width_of_a_formal_and_of_a_call() {
    prints(
        "first program",
        r#"module top; parameter W = 12; function automatic [15:0] f(input [W-1:0] a); f = a; endfunction function automatic [15:0] s(input signed [W-1:0] a); s = a; endfunction reg [3:0] x = 15, y = 1; reg signed [3:0] n = -3;
function automatic [15:0] o(input [W-1:0] a, output [W-1:0] b); b = a; o = a; endfunction task automatic ta(input [W-1:0] a, input string n); $display("t %s %h", n, a); endtask task ts(input [W-1:0] a, input string n); $display("t %s %h", n, a); endtask
if (1) begin : g localparam W = 2; reg [15:0] r, q; initial begin #1 $display("t a %h %h %h", f(x + y), f(n), s(n)); $display("t b %h %h", f(x << 2), f('1)); r = o(x + y, q); $display("t c %h %h", r, q); ta(x + y, "d"); ts(x + y, "e"); end wire [15:0] w = f(x + y); initial #2 $display("t f %h", w); end endmodule
"#,
        &[
            "t a 0010 0ffd fffd",
            "t b 003c 0fff",
            "t c 0010 0010",
            "t d 010",
            "t e 010",
            "t f 0010",
        ],
    );
    prints(
        "second program",
        r#"module top; parameter W = 12; function [15:0] f(input [W-1:0] a); f = a; endfunction function [15:0] s(input signed [W-1:0] a); s = a; endfunction function [15:0] k(input [W-1:0] a); return a; endfunction reg [3:0] x = 15, y = 1; reg signed [3:0] n = -3;
if (1) begin : g localparam W = 2; initial begin #1 $display("t a %h %h %h %h", f(x + y), f(n), s(n), k(x + y)); $display("t b %h %h %h", f(x << 2), f('1), k('1)); end wire [15:0] w = f(x + y); localparam [15:0] C = f(4'd15 + 4'd1); localparam [15:0] D = k(4'd15 + 4'd1); initial #2 $display("t f %h %h %h", w, C, D); end endmodule
"#,
        &[
            "t a 0010 0ffd fffd 0010",
            "t b 003c 0fff 0fff",
            "t f 0010 0010 0010",
        ],
    );
    prints(
        "third program",
        r#"module top; parameter W = 12; function automatic signed [W-1:0] f(input signed [W-1:0] a); return a; endfunction function signed [W-1:0] g1(input signed [W-1:0] a); g1 = a; endfunction reg signed [3:0] n = -3, m = 7; 
function automatic int cnt(input [W-1:0] a); int c; c = 0; for (int i = 0; i < W; i++) if (a[i]) c++; return c; endfunction function automatic [W-1:0] z(input bit [W-1:0] a = '1); return a; endfunction
if (1) begin : g localparam W = 2; initial begin #1 $display("t a %0d %0d %0d %0d", f(n * m), g1(n * m), f(n) * 3, g1(n) >>> 1); $display("t b %0d %0d", cnt('1), cnt(~4'h0)); $display("t d %0d %0d", f(3.7), g1(-3.7)); end localparam int Q = f(-4'sd5); initial #2 $display("t q %0d", Q); end endmodule
"#,
        &["t a -21 -21 -9 -2", "t b 12 12", "t d 4 -4", "t q -5"],
    );
    prints(
        "fourth program",
        r#"module top; parameter W = 6; function [W+1:2] f(input [0:W-1] a); f = a; endfunction function bit [W-1:0] b2(input logic [W-1:0] a); b2 = a; endfunction if (1) begin : g localparam W = 3; reg [7:0] x = 8'b1x0z10x1; initial #1 $display("t a %b %b %b %b", f(x), b2(x), f('x), f('z)); end endmodule
"#,
        &["t a 0z10x1 001001 xxxxxx zzzzzz"],
    );
    prints(
        "fifth program",
        r#"module top; parameter W = 70; function [W-1:0] f(input [W-1:0] a); f = a + 1; endfunction function automatic [W-1:0] h(input [W-1:0] a); return ~a; endfunction reg [63:0] x = '1;
if (1) begin : g localparam W = 64; wire [79:0] y = f(x); initial #1 $display("t a %h %h %h %h", y, f(x), h(x), h('0)); end if (1) begin : k localparam W = 33; reg [W-1:0] v = '1; initial #2 $display("t b %h %h", f(v), {f(v + 1'b1)}); end endmodule
"#,
        &[
            "t a 00010000000000000000 010000000000000000 3f0000000000000000 3fffffffffffffffff",
            "t b 000000000200000000 000000000200000001",
        ],
    );
    prints(
        "sixth program",
        r#"module top; parameter W = 4; function [W-1:0] f(input int a); f = a; endfunction function signed [W-1:0] s(input int a); s = a; endfunction
if (1) begin : g localparam W = 9; wire [15:0] x = f(-1) + 4'd1; wire [15:0] y = {f(-1), s(-1)}; wire signed [15:0] z = s(-1); wire c = f(-1) == 9'h1ff; wire [15:0] sh = f(-1) << 2; wire [15:0] t = 1'b1 ? s(-1) : 4'sd0; reg [15:0] m;
 initial begin #1 m = ~f(0); $display("t r %h %h %h %b %h %h %h", x, y, z, c, sh, t, m); $display("t s %h %h %0d", f(-1) + 4'd1, {f(-1), 4'h3}, $bits(f(0))); $display("t u", , f(-1), , s(-1)); end end endmodule
"#,
        &[
            "t r 0010 00ff ffff 0 003c ffff ffff",
            "t s 0 f3 4",
            "t u 15 -1",
        ],
    );
    prints(
        "seventh program",
        r#"module top; int V = 5; int W2 = 1; function int f(input int a); f = a + V; endfunction
if (1) begin : g int V = 50; int y; always_comb y = f(W2); int q; always_comb begin : b int V; V = 3; q = f(W2) + V; end
initial begin #1 $display("t a %0d %0d", y, q); top.V = 6; #1 $display("t b %0d %0d", y, q); V = 51; #1 $display("t c %0d %0d", y, q); W2 = 2; #1 $display("t d %0d %0d", y, q); end end endmodule
"#,
        &["t a 6 9", "t b 7 10", "t c 7 10", "t d 8 11"],
    );
}

/// A port list of an instance is the parent's text: a function called there, and its default, are the
/// parent's.
#[test]
fn a_port_list_is_the_parents_text() {
    prints(
        "first program",
        r#"module a_t #(parameter W = 8); logic [W-1:0] s; initial s = 8'hFB; endmodule
module b_t #(parameter W = 8); logic signed [W-1:0] s; initial s = 1; endmodule
module sink(input [31:0] i, input [15:0] j); b_t u1(); initial #1 $display("t p %h %h", i, j); endmodule
module top; a_t u1(); logic signed [7:0] w; initial w = 0; sink u2(.i(16'(u1.s + w)), .j(16'(u1.s + 8'sd0))); endmodule
"#,
        &["t p 000000fb 00fb"],
    );
    prints(
        "second program",
        r#"module a_t; logic [7:0] x = 8'h5a; endmodule
module b_t; logic [15:0] x = 16'h1234; endmodule
module sink(input logic [7:0] a); b_t sub(); initial #1 $display("t p %h", a); endmodule
module top; a_t sub(); sink u(.a(sub.x)); endmodule
"#,
        &["t p 5a"],
    );
    prints(
        "third program",
        r#"module sink #(parameter K = 3)(input int a, input int b); initial #K $display("t p%0d %0d %0d", K, a, b); endmodule
module top; localparam int K = 10; function int f(input int x = K); f = x; endfunction function automatic int h(input int x = K); return x + 1; endfunction
  sink #(4) u(.a(f()), .b(h())); generate if (1) begin : g sink #(5) v(.a(f()), .b(h() + 1)); end endgenerate endmodule
"#,
        &["t p4 10 11", "t p5 10 12"],
    );
    prints(
        "fourth program",
        r#"module sub(input [15:0] a, input [15:0] b); localparam K = 50; function [15:0] f(input [15:0] x); f = x + K; endfunction function [15:0] gg(input [15:0] x); gg = x + 9; endfunction initial #1 $display("t %m %0d %0d %0d", a, b, f(1)); endmodule
module top; localparam K = 7; function [15:0] f(input [7:0] x); f = x + K; endfunction function automatic [15:0] fa(input [7:0] x); return f(x) + K; endfunction
 sub u(.a(f(1)), .b(fa(1))); if (1) begin : g localparam K = 100; function [15:0] gg(input [7:0] x); gg = f(x) + K; endfunction sub v(.a(gg(1)), .b(f(K))); for (genvar i = 0; i < 2; i++) begin : h function [15:0] gg(input [7:0] x); gg = x + i * 1000; endfunction sub w(.a(gg(2)), .b(f(gg(i)))); end end endmodule
"#,
        &[
            "t top.u 8 15 51",
            "t top.g.v 108 107 51",
            "t top.g.h[0].w 2 7 51",
            "t top.g.h[1].w 1002 240 51",
        ],
    );
}

/// An open genvar covers a constant array, a net, a struct and an imported name: a constant function of
/// the module still reads what the genvar covers.
#[test]
fn what_a_genvar_of_its_name_covers() {
    prints(
        "first program",
        r#"module top; localparam int i [0:1] = '{4, 7}; localparam int T [0:2] = '{4, 9, 6};
  function logic [i[1]:0] f(input logic [7:0] x); f = x; endfunction
  function [T[1]-1:0] h(input int a); h = a; endfunction
  for (genvar i = 0; i < 2; i = i + 1) begin : g localparam X = f(8'ha5); initial #(1+i) $display("t i%0d %0d %h", i, $bits(X), X); end
  for (genvar T = 0; T < 2; T = T + 1) begin : q localparam Y = h(4095); initial #(3+T) $display("t T%0d %0d %0d", T, Y, h(4095)); end endmodule
"#,
        &["t i0 8 a5", "t i1 8 a5", "t T0 511 511", "t T1 511 511"],
    );
    prints(
        "second program",
        r#"module top; logic [7:0] i [0:1]; logic [4:0] v;
  function logic [$bits(i)-1:0] f(input logic [31:0] x); f = x; endfunction function [$bits(v)-1:0] h(input int a); h = a; endfunction
  for (genvar i = 0; i < 2; i = i + 1) begin : g localparam X = f(32'h12abcd); initial #(1+i) $display("t i%0d %0d %h", i, $bits(X), X); end
  for (genvar v = 0; v < 2; v = v + 1) begin : q localparam Y = h(255); initial #(3+v) $display("t v%0d %0d %0d", v, Y, h(255)); end endmodule
"#,
        &["t i0 16 abcd", "t i1 16 abcd", "t v0 31 31", "t v1 31 31"],
    );
    prints(
        "third program",
        r#"module top; typedef struct packed {logic [3:0] a; logic [3:0] b;} s_t; localparam s_t C = 8'h53; function [C.a-1:0] f(input int a); f = a; endfunction function int h(input [C.b:0] a); h = a; endfunction
for (genvar C = 0; C < 2; C++) begin : g localparam X = f(255); localparam Y = h(255); initial #(1+C) $display("t r%0d %0d %0d %0d %0d", C, X, Y, f(255), h(255)); end endmodule
"#,
        &["t r0 31 15 31 15", "t r1 31 15 31 15"],
    );
    prints(
        "fourth program",
        r#"package p; logic [6:0] pv; localparam int PA [0:1] = '{3, 5}; endpackage
module top; import p::*; function [$bits(pv)-1:0] f(input int x); f = x; endfunction function [PA[1]-1:0] h(input int x); h = x; endfunction
  for (genvar pv = 0; pv < 2; pv++) begin : g localparam X = f(1023); initial #(1+pv) $display("t v%0d %0d %0d", pv, $bits(X), X); end
  for (genvar PA = 0; PA < 2; PA++) begin : q localparam X = h(1023); initial #(3+PA) $display("t a%0d %0d %0d", PA, $bits(X), X); end endmodule
"#,
        &["t v0 7 127", "t v1 7 127", "t a0 5 31", "t a1 5 31"],
    );
}

/// A function in the header of an instance array or of an instance.
#[test]
fn the_header_of_a_module() {
    prints(
        "first program",
        r#"module ch #(parameter K = 3, parameter X = f(1))(input [X-1:0] i, output [X-1:0] o); function integer f(input integer a); f = a + K; endfunction assign o = i + K; endmodule
module top; localparam K = 7; function integer f(input integer a); f = a + K; endfunction generate if (1) begin : g wire [7:0] a; wire [7:0] o; assign a = 8'h5A; ch u[1:0](.i(a), .o(o)); initial #1 $display("t r %h %0d", o, f(1)); end endgenerate endmodule
"#,
        &["t r 8d 8"],
    );
    prints(
        "second program",
        r#"module ch #(parameter W = 4)(input [lg(W)-1:0] i, output [lg(W)-1:0] o); function integer lg(input integer a); lg = (a > W / 2) ? W / 2 : a; endfunction assign o = ~i; endmodule
module top; parameter W = 16; function integer lg(input integer a); lg = (a > W / 2) ? W / 2 : a; endfunction genvar k; generate for (k = 0; k < 2; k = k + 1) begin : g wire [7:0] a; wire [7:0] o; assign a = 8'h5A + k; ch #(.W(8)) u[1:0](.i(a), .o(o)); initial #(1+k) $display("t r%0d %h", k, o); end endgenerate endmodule
"#,
        &["t r0 a5", "t r1 a4"],
    );
    prints(
        "third program",
        r#"module ch #(parameter K = 3, parameter X = f(1)) (input [X-1:0] i); function integer f(input integer a); f = a + K; endfunction initial #1 $display("t %m %0d %0d %h", X, $bits(i), i); endmodule
module top; localparam K = 6; wire [7:0] a = 8'h5A; function integer f(input integer a); f = a * K; endfunction
  ch u (.i(a)); if (1) begin : g localparam K = 2; ch #(.K(5)) v (.i(a)); end
  for (genvar K = 0; K < 2; K++) begin : h ch #(.K(K + f(1))) w (.i(a)); end endmodule
"#,
        &[
            "t top.u 4 4 a",
            "t top.g.v 6 6 1a",
            "t top.h[0].w 7 7 5a",
            "t top.h[1].w 8 8 5a",
        ],
    );
}

/// An argument that reads a name the function declares or uses is read where the call stands.
#[test]
fn an_argument_is_the_callers_text() {
    prints(
        "first program",
        r#"module top; function real h(input int a); h = a; endfunction function [15:0] r(input int a); r = a; endfunction
  function [15:0] f(input [7:0] a); f = a; endfunction function automatic [15:0] fa(input [7:0] a); return a; endfunction
  if (1) begin : g function [15:0] h(input int a); h = a; endfunction function real r(input int a); r = a + 0.6; endfunction
    initial #1 begin $display("t h %h %h %h %h", f(h(16'h0123)), f(h(16'h0123) + 1), f(-h(3)), fa(h(16'h0123))); $display("t r %h %h %h", f(r(16'h0123)), f(r(16'h0123) + 1), fa(r(16'h0123))); end end endmodule
"#,
        &["t h 0023 0024 00fd 0023", "t r 0024 0025 0024"],
    );
}

/// The range of an array formal, fixed or dynamic, of a function or a task is read at the home.
#[test]
fn the_range_of_an_array_formal() {
    prints(
        "first program",
        r#"module top; localparam W = 8; localparam N = 3; function automatic [15:0] s(input logic [W-1:0] a [0:N-1]); s = 0; for (int i = 0; i < N; i++) s = s + a[i]; endfunction
 if (1) begin : g localparam W = 4; localparam N = 2; logic [7:0] m [0:2]; initial begin m[0] = 200; m[1] = 100; m[2] = 7; #1 $display("t a %0d", s(m)); end end endmodule
"#,
        &["t a 307"],
    );
    prints(
        "second program",
        r#"module top; localparam W = 8; function [15:0] s(input logic [W-1:0] a [0:1]); s = a[0] + a[1]; endfunction
 if (1) begin : g localparam W = 4; logic [7:0] m [0:1]; logic [15:0] r; assign r = s(m); initial begin m[0] = 200; m[1] = 100; #1 $display("t a %0d", r); end end endmodule
"#,
        &["t a 300"],
    );
    prints(
        "third program",
        r#"module top; localparam W = 8; function logic [W-1:0] f(input logic [W-1:0] b[]); return b[0]; endfunction
 if (1) begin : g localparam W = 4; logic [7:0] m []; logic [7:0] r; initial begin m = new[1]; m[0] = 200; r = f(m); $display("t b %0d %0d", r, f(m)); $display("t c %0d", f('{8'd99, 8'd1})); r = f('{8'd77}); $display("t d %0d", r); end end endmodule
"#,
        &["t b 200 200", "t c 99", "t d 77"],
    );
    prints(
        "fourth program",
        r#"module top; localparam W = 8; function automatic int s(input logic [W-1:0] a []); s = 0; foreach (a[i]) s = s + a[i]; endfunction
 if (1) begin : g localparam W = 4; logic [7:0] m []; int r; initial begin m = new[2]; m[0] = 200; m[1] = 100; r = s(m); #1 $display("t a %0d %0d", r, s(m)); m = '{8'd2, 8'd3, 8'd4}; $display("t b %0d", s(m)); end end endmodule
"#,
        &["t a 300 300", "t b 9"],
    );
    prints(
        "fifth program",
        r#"module top; localparam W = 8; localparam N = 3;
 task automatic ta(input int id, input logic [W-1:0] a []); int s; s = 0; foreach (a[i]) s = s + a[i]; $display("t a%0d %0d", id, s); endtask
 task ts(input int id, input logic [W-1:0] a []); int s; s = 0; foreach (a[i]) s = s + a[i]; $display("t s%0d %0d", id, s); endtask
 if (1) begin : g localparam W = 4; logic [7:0] m []; initial begin ta(0, '{8'd200, 8'd3}); #1 ts(0, '{8'd200, 8'd3}); ta(3, '{8'd17}); ts(3, '{8'd17}); end end endmodule
"#,
        &["t a0 203", "t s0 203", "t a3 17", "t s3 17"],
    );
    prints(
        "sixth program",
        r#"module top; localparam W = 8; localparam N = 3;
 task automatic ta(input int id, input logic [W-1:0] a []); int s; s = 0; foreach (a[i]) s = s + a[i]; $display("t a%0d %0d", id, s); endtask
 task ts(input int id, input logic [W-1:0] a []); int s; s = 0; foreach (a[i]) s = s + a[i]; $display("t s%0d %0d", id, s); endtask
 if (1) begin : g localparam W = 4; logic [7:0] m []; initial begin m = new[2]; m[0] = 200; m[1] = 100; ta(1, m); ts(1, m); end end endmodule
"#,
        &["t a1 300", "t s1 300"],
    );
    prints(
        "seventh program",
        r#"module top; localparam W = 8; localparam N = 3;
 task automatic fa(input int id, input logic [W-1:0] a [0:N-1]); int s; s = 0; for (int i = 0; i < N; i++) s = s + a[i]; $display("t f%0d %0d", id, s); endtask
 task automatic oa(output logic [W-1:0] a [0:N-1]); for (int i = 0; i < N; i++) a[i] = 200 + i; endtask
 if (1) begin : g localparam W = 4; localparam N = 2; logic [7:0] m [0:2]; initial begin m[0] = 200; m[1] = 100; m[2] = 7; fa(1, m); oa(m); $display("t o %0d %0d %0d", m[0], m[1], m[2]); end end endmodule
"#,
        &["t f1 307", "t o 200 201 202"],
    );
    prints(
        "eighth program",
        r#"module top;
  localparam int W = 8;
  function logic [W-1:0] f(input logic [W-1:0] b[]);
    return b[0];
  endfunction
  if (1) begin : g
    localparam int W = 4;
    initial $display("t v %02h", f('{8'h15, 8'h20}));
  end
endmodule
"#,
        &["t v 15"],
    );
    prints(
        "ninth program",
        r#"module top;
  localparam int W = 8;
  function automatic logic [W-1:0] f(input logic [W-1:0] a [2]);
    return a[0] + a[1];
  endfunction
  if (1) begin : g
    localparam int W = 4;
    logic [7:0] x [2];
    initial begin
      x[0] = 8'h12;
      x[1] = 8'h34;
      $display("t v %02h", f(x));
    end
  end
endmodule
"#,
        &["t v 46"],
    );
    prints(
        "tenth program",
        r#"module top; localparam W = 8; function automatic [15:0] s(input logic [W-1:0] a [0:1]); s = a[0] + a[1]; endfunction
 if (1) begin : g localparam W = 4; logic [7:0] m [0:1]; initial begin m[0] = 200; m[1] = 100; #1 $display("t a %0d", s(m)); end end endmodule
"#,
        &["t a 300"],
    );
    prints(
        "eleventh program",
        r#"module top; localparam N = 3; function automatic [15:0] s(input logic [7:0] a [0:N-1]); s = 0; for (int i = 0; i < N; i++) s = s + a[i]; endfunction
 if (1) begin : g localparam N = 2; logic [7:0] m [0:2]; initial begin m[0] = 200; m[1] = 100; m[2] = 7; #1 $display("t a %0d", s(m)); end end endmodule
"#,
        &["t a 307"],
    );
    prints(
        "twelfth program",
        r#"module top; localparam W = 8; function [15:0] s(input logic [W-1:0] a [0:1]); s = a[0] + a[1]; endfunction
 if (1) begin : g localparam W = 4; logic [7:0] m [0:1]; logic [15:0] r; assign r = s(m); initial begin m[0] = 200; m[1] = 100; #1 $display("t a %0d", r); end end endmodule
"#,
        &["t a 300"],
    );
    prints(
        "thirteenth program",
        r#"module top; localparam W = 8; function automatic int s(input logic [W-1:0] a []); s = 0; foreach (a[i]) s = s + a[i]; endfunction
 if (1) begin : g localparam W = 4; logic [7:0] m []; initial begin m = new[2]; m[0] = 200; m[1] = 100; #1 $display("t a %0d", s(m)); end end endmodule
"#,
        &["t a 300"],
    );
    prints(
        "fourteenth program",
        r#"module top; localparam W = 8; function [7:0] fi(input logic [W-1:0] a []); fi = a[0]; endfunction if (1) begin : g localparam W = 4; initial #1 $display("t a %h", fi('{})); end endmodule
"#,
        &["t a xx"],
    );
}

/// An array constant that a genvar of its name hides keeps its element type in a constant call: a part
/// select of it and a range made of one.
#[test]
fn an_array_constant_keeps_its_type_under_a_genvar() {
    prints(
        "first program",
        r#"module top; localparam logic [7:0] i [0:1] = '{8'h40, 8'hCD};
  function automatic int ps(); return i[1][7:4]; endfunction
  function automatic int bs(); return i[1][2] * 2 + i[1][1]; endfunction
  function int ix(); return i[1][0 +: 4]; endfunction
  function logic [15:0] rp(); return {2{i[1]}}; endfunction
  function logic [15:0] rn(); return {i[0][7:4]{1'b1}}; endfunction
  for (genvar i = 0; i < 2; i++) begin : g localparam int A = ps(); localparam int B = bs(); localparam int C = ix(); localparam logic [15:0] D = rp(); localparam logic [15:0] E = rn();
    initial #(1+i) $display("t a%0d %0d %0d %0d %h %h", i, A, B, C, D, E); end
endmodule
"#,
        &["t a0 12 2 13 cdcd 000f", "t a1 12 2 13 cdcd 000f"],
    );
    prints(
        "second program",
        r#"module top; localparam logic [7:0] i [0:1] = '{8'h40, 8'hCD};
  function automatic int lo(); logic [i[0][7:4]-1:0] t; t = 8'h5A; return t; endfunction
  function automatic int fo(input logic [i[0][7:4]-1:0] x); return x; endfunction
  function automatic int de(input logic [i[0][7:4]-1:0] x = 8'h5A); return x; endfunction
  function logic [i[0][7:4]-1:0] re(); return 8'h5A; endfunction
  for (genvar i = 0; i < 2; i++) begin : g localparam int A = lo(); localparam int B = fo(8'h5A); localparam int C = de(); localparam int D = re();
    initial #(1+i) $display("t a%0d %0h %0h %0h %0h %0d", i, A, B, C, D, $bits(re())); end
endmodule
"#,
        &["t a0 a a a a 4", "t a1 a a a a 4"],
    );
}

/// The default of an argument that a call leaves out is read where the routine is declared (13.5.3), for
/// functions and tasks, static and automatic, in a constant call and at run time.
#[test]
fn an_omitted_argument_is_read_at_the_home() {
    prints(
        "first program",
        r#"module top;
  localparam int K = 4; localparam real R = 2.5; localparam string S = "home"; localparam logic [71:0] W = 72'hAB_0000_0000_0000_0001; logic [7:0] n = 6; real r = 1.5; string s = "hi";
  function int fk(input int x = K); return x; endfunction
  function int fn(input logic [7:0] x = n); return x; endfunction
  function int fR(input int x = R * 2); return x; endfunction
  function real fr(input real x = r + R); return x; endfunction
  function int fS(input string x = S); return x.len(); endfunction
  function int fs(input string x = s); return x.len(); endfunction
  function logic [71:0] fW(input logic [71:0] x = W); return x; endfunction
  if (1) begin : g
    localparam int K = 9; localparam real R = 7.5; localparam string S = "b"; localparam logic [71:0] W = 72'h5; logic [7:0] n = 60; real r = 9.5; string s = "no";
    initial begin #1 $display("t k %0d %0d", fk(), fn()); $display("t r %0d %0.2f", fR(), fr()); $display("t s %0d %0d", fS(), fs()); $display("t w %h", fW()); top.n = 7; $display("t n %0d %0d", fn(), fn(n)); end
  end
endmodule
"#,
        &[
            "t k 4 6",
            "t r 5 4.00",
            "t s 4 2",
            "t w ab0000000000000001",
            "t n 7 60",
        ],
    );
    prints(
        "second program",
        r#"module top;
  localparam int K = 4; localparam real R = 2.5; localparam string S = "home"; localparam logic [71:0] W = 72'hAB_0000_0000_0000_0001; logic [7:0] n = 6; real r = 1.5; string s = "hi";
  function automatic int fk(input int x = K); return x; endfunction
  function automatic int fn(input logic [7:0] x = n); return x; endfunction
  function automatic int fR(input int x = R * 2); return x; endfunction
  function automatic real fr(input real x = r + R); return x; endfunction
  function automatic int fS(input string x = S); return x.len(); endfunction
  function automatic int fs(input string x = s); return x.len(); endfunction
  function automatic logic [71:0] fW(input logic [71:0] x = W); return x; endfunction
  if (1) begin : g
    localparam int K = 9; localparam real R = 7.5; localparam string S = "b"; localparam logic [71:0] W = 72'h5; logic [7:0] n = 60; real r = 9.5; string s = "no";
    initial begin #1 $display("t k %0d %0d", fk(), fn()); $display("t r %0d %0.2f", fR(), fr()); $display("t s %0d %0d", fS(), fs()); $display("t w %h", fW()); top.n = 7; $display("t n %0d %0d", fn(), fn(n)); end
  end
endmodule
"#,
        &[
            "t k 4 6",
            "t r 5 4.00",
            "t s 4 2",
            "t w ab0000000000000001",
            "t n 7 60",
        ],
    );
    prints(
        "third program",
        r#"module top;
  localparam int K = 4; localparam real R = 2.5; localparam string S = "home"; localparam logic [71:0] W = 72'hAB_0000_0000_0000_0001; logic [7:0] n = 6; real r = 1.5; string s = "hi";
  task tk(input int k = K, input logic [7:0] m = n, input real q = r + R); $display("t k %0d %0d %0.2f", k, m, q); endtask
  task tw(input logic [71:0] x = W, input int y = R * 2); $display("t w %h %0d", x, y); endtask
  task ts(input string x = S, input string y = s); $display("t s %s %s", x, y); endtask
  if (1) begin : g
    localparam int K = 9; localparam real R = 7.5; localparam string S = "b"; localparam logic [71:0] W = 72'h5; logic [7:0] n = 60; real r = 9.5; string s = "no";
    initial begin #1 tk(); tw(); ts(); top.n = 7; tk(K); tk(.m(n)); tk(.k()); end
  end
endmodule
"#,
        &[
            "t k 4 6 4.00",
            "t w ab0000000000000001 5",
            "t s home hi",
            "t k 9 7 4.00",
            "t k 4 60 4.00",
            "t k 4 7 4.00",
        ],
    );
    prints(
        "fourth program",
        r#"module top;
  localparam int K = 4; localparam real R = 2.5; localparam string S = "home"; localparam logic [71:0] W = 72'hAB_0000_0000_0000_0001; logic [7:0] n = 6; real r = 1.5; string s = "hi";
  task automatic tk(input int k = K, input logic [7:0] m = n, input real q = r + R); $display("t k %0d %0d %0.2f", k, m, q); endtask
  task automatic tw(input logic [71:0] x = W, input int y = R * 2); $display("t w %h %0d", x, y); endtask
  task automatic ts(input string x = S, input string y = s); $display("t s %s %s", x, y); endtask
  if (1) begin : g
    localparam int K = 9; localparam real R = 7.5; localparam string S = "b"; localparam logic [71:0] W = 72'h5; logic [7:0] n = 60; real r = 9.5; string s = "no";
    initial begin #1 tk(); tw(); ts(); top.n = 7; tk(K); tk(.m(n)); tk(.k()); end
  end
endmodule
"#,
        &[
            "t k 4 6 4.00",
            "t w ab0000000000000001 5",
            "t s home hi",
            "t k 9 7 4.00",
            "t k 4 60 4.00",
            "t k 4 7 4.00",
        ],
    );
    prints(
        "fifth program",
        r#"module top; localparam int i = 40; wire [7:0] n = 8'd5;
  function int f(input int x = i + n); return x; endfunction
  function automatic int fa(input int x = i + n); return x; endfunction
  task tk(input int x = i); $display("t t%0d %0d", $time, x); endtask
  for (genvar i = 1; i < 3; i++) begin : g localparam int K = 10 * i; wire [7:0] n = 8'd100 + i;
    function int h(input int x = K + i + n); return x; endfunction
    function automatic int ha(input int x = K + i + n); return x; endfunction
    for (genvar j = 1; j < 3; j++) begin : b localparam int K = 1000 * j; wire [7:0] n = 8'd7; wire [31:0] v = h();
      initial begin #(4*i+j) $display("t b%0d%0d %0d %0d %0d %0d %0d", i, j, f(), fa(), h(), ha(), v); tk(); end end end
endmodule
"#,
        &[
            "t b11 45 45 112 112 112",
            "t t5 40",
            "t b12 45 45 112 112 112",
            "t t6 40",
            "t b21 45 45 124 124 124",
            "t t9 40",
            "t b22 45 45 124 124 124",
            "t t10 40",
        ],
    );
    prints(
        "sixth program",
        r#"module c #(parameter int P = 0)(input [7:0] a, output [7:0] y); localparam int K = 77; wire [7:0] n = 8'd78; function int f(input int x = K); return x + 100; endfunction assign y = a + P; endmodule
module top; localparam int K = 4; wire [7:0] n = 8'd6;
  function logic [7:0] f(input int x = K + n); return x; endfunction
  function automatic logic [7:0] fa(input int x = K + n); return x; endfunction
  function int fk(input int x = K); return x; endfunction
  if (1) begin : g localparam int K = 9; wire [7:0] n = 8'd60; wire [7:0] y1, y2, y3, y4, y5;
    function logic [7:0] own(input int x = K + n); return x; endfunction
    c u1(.a(f()), .y(y1)); c u2(.a(fa()), .y(y2)); c #(.P(fk())) u3(.a(8'd1), .y(y3)); c u4(.a(own()), .y(y4));
    if (1) begin : inner localparam int K = 4; c u5(.a(own()), .y(y5)); end
    initial #5 $display("t y %0d %0d %0d %0d %0d", y1, y2, y3, y4, y5); end
endmodule
"#,
        &["t y 10 10 5 69 69"],
    );
    prints(
        "seventh program",
        r#"module top; int n = 5;
  function int f(input int x = n); return x; endfunction
  function automatic int fa(input int x = n); return x; endfunction
  task tk(input int x = n); $display("t t%0d %0d", $time, x); endtask
  function int h(input int n); return f() * 10 + n; endfunction
  function automatic int ha(input int z); int n; n = z; return f() * 100 + fa() * 10 + n; endfunction
  task c1(input int n); $display("t c1 %0d", f() * 100 + fa() * 10 + n); tk(); endtask
  task automatic c2(input int n); $display("t c2 %0d", f() * 100 + fa() * 10 + n); tk(); endtask
  initial begin : b int n; n = 8; #1 $display("t h %0d %0d", h(2), ha(3)); c1(2); #1 c2(3); #1 $display("t b %0d %0d %0d", f(), fa(), n); tk(); for (int n = 1; n < 2; n++) $display("t l %0d %0d", f(), n); end
endmodule
"#,
        &[
            "t h 52 553",
            "t c1 552",
            "t t1 5",
            "t c2 553",
            "t t2 5",
            "t b 5 5 8",
            "t t3 5",
            "t l 5 1",
        ],
    );
    prints(
        "eighth program",
        r#"module top; localparam int K = 4; logic [15:0] v = 16'hab12;
  function int inc(input int q = K); return q + 1; endfunction
  function automatic int ina(input int q = K); return q + 2; endfunction
  function int f(input int x = inc()); return x; endfunction
  function automatic int fa(input int x = ina(K) + inc()); return x; endfunction
  function int sl(input int x = v[K +: 4]); return x; endfunction
  task tk(input int x = inc(), input int y = ina()); $display("t k %0d %0d", x, y); endtask
  if (1) begin : g localparam int K = 9; logic [7:0] v = 8'h77; localparam int C = f();
    function int inc(input int q = K); return q + 100; endfunction function automatic int ina(input int q = K); return q + 200; endfunction
    initial begin #1 $display("t f %0d %0d %0d %0d", f(), fa(), sl(), C); tk(); end end
endmodule
"#,
        &["t f 5 11 1 5", "t k 5 6"],
    );
    prints(
        "ninth program",
        r#"module top; int item = 3; int A [0:2] = '{1, 2, 3};
  function int f(input int x = item); return x; endfunction
  function automatic int fa(input int x = item); return x; endfunction
  if (1) begin : g int item = 70; initial begin #1 $display("t w %0d %0d", A.sum() with (item * f()), A.sum() with (item * fa())); end end
endmodule
"#,
        &["t w 18 18"],
    );
    prints(
        "tenth program",
        r#"module top; logic [7:0] n = 1; logic signed [3:0] m = -1;
  function logic [7:0] f(input logic [7:0] x = n); return x + 1; endfunction
  function automatic logic [7:0] fa(input logic [7:0] x = n); return x + 1; endfunction
  function int w1(input int x = m); return x; endfunction
  if (1) begin : g logic [7:0] n = 50; logic [3:0] m = 4'hf; logic [7:0] a, b; wire [7:0] d = f(), e = fa();
    always_comb a = f(); always_comb b = fa();
    initial begin #1 top.n = 3; #1 $display("t a %0d %0d %0d %0d %0d", a, b, d, e, w1()); n = 60; #1 $display("t b %0d %0d %0d %0d", a, b, d, e); top.n = 9; #1 $display("t c %0d %0d %0d %0d", a, b, d, e); end end
endmodule
"#,
        &["t a 4 4 4 4 -1", "t b 4 4 4 4", "t c 10 10 10 10"],
    );
    prints(
        "eleventh program",
        r#"module top; int n = 3;
  task automatic ta(output int o, input int x = n); o = x + 1; endtask
  task tk(output int o, input int x = n); o = x + 1; endtask
  function automatic void va(output int o, input int x = n); o = x + 2; endfunction
  function void vs(output int o, input int x = n); o = x + 2; endfunction
  function automatic int fo(output int o, input int x = n); o = x + 3; return x; endfunction
  if (1) begin : g int n = 70; int a, b, c, d, e, r;
    initial begin #1 ta(a); tk(b); va(c); vs(d); r = fo(e); $display("t a %0d %0d %0d %0d %0d %0d", a, b, c, d, e, r); ta(n); $display("t b %0d %0d", n, top.n); end end
endmodule
"#,
        &["t a 4 4 5 5 6 3", "t b 4 3"],
    );
    prints(
        "twelfth program",
        r#"package p; localparam int K = 1; int v = 2;
  function int f(input int x = K + v); return x; endfunction
  function automatic int fa(input int x = K + v); return x; endfunction
  function automatic int fo(output int o, input int x = K + v); o = x; return x; endfunction
  task tk(input int x = K + v); $display("t v %0d", x); endtask
  task automatic ta(input int x = K + v); $display("u v %0d", x); endtask
endpackage
module top; import p::*; localparam int K = 4; int v = 5; int r, q;
  if (1) begin : g localparam int K = 9; int v = 50;
  function int f(input int x = K + v); return x; endfunction
  function automatic int fa(input int x = K + v); return x; endfunction
  function automatic int fo(output int o, input int x = K + v); o = x; return x; endfunction
  task tk(input int x = K + v); $display("t v %0d", x); endtask
  task automatic ta(input int x = K + v); $display("u v %0d", x); endtask
  initial begin #1 $display("a v %0d %0d", f(), fa()); tk(); ta(); r = fo(q); $display("b v %0d %0d", r, q); end
  if (1) begin : h localparam int K = 30; int v = 700; initial #1 begin #1 $display("a v %0d %0d", f(), fa()); tk(); ta(); r = fo(q); $display("b v %0d %0d", r, q); end end end
  initial #4 begin #1 $display("a v %0d %0d", f(), fa()); tk(); ta(); r = fo(q); $display("b v %0d %0d", r, q); end
endmodule
"#,
        &[
            "a v 59 59",
            "t v 59",
            "u v 59",
            "b v 59 59",
            "a v 59 59",
            "t v 59",
            "u v 59",
            "b v 59 59",
            "a v 3 3",
            "t v 3",
            "u v 3",
            "b v 3 3",
        ],
    );
    prints(
        "thirteenth program",
        r#"module top;
  function automatic real rf(input int a); return a + 0.7; endfunction
  function automatic int nf(input int a); return a + 40; endfunction
  function int f(input byte x = rf(2)); return x; endfunction
  function int h(input byte x = nf(2)); return x; endfunction
  if (1) begin : g
    function automatic int rf(input int a); return a + 100; endfunction
    function automatic real nf(input int a); return a + 0.5; endfunction
    initial #1 $display("t a %0d %0d", f(), h());
  end
  initial #2 $display("t m %0d %0d", f(), h());
endmodule
"#,
        &["t a 3 42", "t m 3 42"],
    );
}

/// A constant call from the text of a module's or a package's routine finds its function as before, also
/// beside a block that declares one of the name.
#[test]
fn a_constant_beside_a_blocks_function() {
    prints(
        "first program",
        r#"module top;
  function automatic int F(input int a); return a + 5; endfunction
  function automatic int H(input int a = F(1)); return F(a) * 100; endfunction
  if (1) begin : g
    localparam int C = H(3); localparam int D = H(); initial #1 $display("t a %0d %0d", C, D);
    function automatic int F(input int a); return a + 1; endfunction
    initial #2 $display("t b %0d", F(3));
  end
endmodule
"#,
        &["t a 800 1100", "t b 4"],
    );
    prints(
        "second program",
        r#"package p;
  function automatic int F(input int a); return a + 7; endfunction
  function automatic int G(input int a = F(1)); return F(a) * 10; endfunction
endpackage
module top; import p::*;
  if (1) begin : g
    localparam int C = G(3); localparam int D = G(); initial #1 $display("t a %0d %0d", C, D);
    function automatic int F(input int a); return a + 1; endfunction
    initial #2 $display("t b %0d", F(3));
  end
endmodule
"#,
        &["t a 100 150", "t b 4"],
    );
    prints(
        "third program",
        r#"module top;
  function automatic int F(input int a); return a + 5; endfunction
  if (1) begin : o
    function automatic int F(input int a); return a + 1; endfunction
    initial #2 $display("t o %0d", F(3));
  end
  if (1) begin : g
    localparam int C = F(3); logic [F(1)-1:0] v; kid #(.P(F(2))) k(); initial #1 $display("t a %0d %0d %0d", C, $bits(v), F(3));
  end
endmodule
module kid #(parameter int P = 9); initial #3 $display("t kid %0d", P); endmodule
"#,
        &["t a 8 6 8", "t o 4", "t kid 7"],
    );
}

/// A block that declares a function `F` and takes a typedef, a default, a `$unit` or imported routine or
/// a macro from outside: what stands outside keeps its own `F`.
#[test]
fn a_name_from_outside_the_block_is_its_own_scopes() {
    prints(
        "first program",
        r#"module top;
  function automatic int F(input int a); return a + 4; endfunction
  typedef logic [F(3)-1:0] t; typedef int ta [0:F(1)-1]; typedef enum int {A = F(1), BB = F(2)} te;
  typedef enum logic [F(1)-1:0] {C, D} tr; typedef logic [F(-2)-1:0][F(1)-1:0] tm;
  if (1) begin : g
    function automatic int F(input int a); return a + 9; endfunction
    function automatic int H(input t a); return a; endfunction
    function automatic t R(input int a); return a; endfunction
    task automatic T(input t a); t z; z = a; $display("s1 task %b", z); endtask
    t v, e [0:1]; ta w; te x; tr y; tm z; t q[$]; t n; assign n = '1; localparam t L = '1;
    initial begin
      v = '1; w[4] = 3; x = BB; y = D; z = '0; z[1] = '1; e[0] = '1; q.push_back(v);
      #1 $display("s1 vec %b %b %b %b", v, n, e[0], q[0]); $display("s1 arr %0d %0d", $size(w), w[4]);
      $display("s1 enum %0d %0d %b %b %b", x, A, y, C, z); $display("s1 fn %0d %0d %0d", H(-1), R(-1), L); T('1);
      begin : b t u; u = '1; $display("s1 var %b %0d", u, F(0)); end
    end
  end
endmodule
"#,
        &[
            "s1 vec 1111111 1111111 1111111 1111111",
            "s1 arr 5 3",
            "s1 enum 6 5 00001 00000 1111100000",
            "s1 fn 127 127 127",
            "s1 task 1111111",
            "s1 var 1111111 9",
        ],
    );
    prints(
        "second program",
        r#"module top;
  function automatic int F(input int a); return a + 4; endfunction
  typedef logic [F(1)-1:0] t;
  for (genvar i = 0; i < 2; i++) begin : g
    function automatic int F(input int a); return a + 9; endfunction
    for (genvar j = 0; j < 2; j++) begin : h
      function automatic int F(input int a); return a + 11; endfunction
      t x; initial #(i*2+j) $display("s2 in%0d%0d %0d %0d", i, j, $bits(x), F(1));
    end
    t y; initial #9 $display("s2 out%0d %0d %0d", i, $bits(y), F(1));
  end
  if (F(1) == 4) begin : k
    function automatic int F(input int a); return a + 9; endfunction
  end else if (F(1) == 5) begin : k
    function automatic int F(input int a); return a + 9; endfunction
    initial #12 $display("s2 elsif %0d", F(1));
  end
  for (genvar i = F(-4); i < F(-2); i = i + F(-3)) begin : m
    function automatic int F(input int a); return a + 9; endfunction
    initial #(13+i) $display("s2 loop%0d %0d", i, F(1));
  end
endmodule
"#,
        &[
            "s2 in00 5 12",
            "s2 in01 5 12",
            "s2 in10 5 12",
            "s2 in11 5 12",
            "s2 out0 5 10",
            "s2 out1 5 10",
            "s2 elsif 10",
            "s2 loop0 10",
            "s2 loop1 10",
        ],
    );
    prints(
        "third program",
        r#"function automatic int F(input int a); return a + 4; endfunction
function automatic logic [F(1)-1:0] R(input int a); return a; endfunction
function automatic int H(input logic [F(1)-1:0] a); return a; endfunction
function automatic int D(input int b, input int a = F(1)); return a + b; endfunction
function logic [F(1)-1:0] RS(input int a); return a; endfunction
function int DS(input int b, input int a = F(1)); return a + b; endfunction
typedef logic [F(1)-1:0] ut;
module top;
  if (1) begin : g
    function automatic int F(input int a); return a + 9; endfunction
    localparam int A = R(-1); localparam int C = D(1); localparam int E = RS(-1); localparam int G = DS(1); ut u;
    initial begin u = '1; $display("s3 const %0d %0d %0d %0d", A, C, E, G); $display("s3 run %0d %0d %0d %b", R(-1), H(-1), RS(-1), u); #1 $display("s3 block %0d", F(0)); end
  end
endmodule
"#,
        &["s3 const 31 6 31 6", "s3 run 31 31 31 11111", "s3 block 9"],
    );
    prints(
        "fourth program",
        r#"package p; function automatic int F(input int a); return a + 4; endfunction endpackage
function automatic int G(input int a); return a + 6; endfunction
module top; import p::F;
  function automatic int D(input int b, input int a = F(1)); return a + b; endfunction
  function automatic int E(input int b, input int a = G(1)); return a + b; endfunction
  if (1) begin : g
    function automatic int F(input int a); return a + 9; endfunction
    function automatic int G(input int a); return a + 9; endfunction
    localparam int A = D(1); localparam int C = E(1); initial $display("s4 const %0d %0d", A, C); initial #1 $display("s4 run %0d %0d %0d %0d", D(1), E(1), F(0), G(0));
  end
endmodule
"#,
        &["s4 const 6 8", "s4 run 6 8 9 9"],
    );
    prints(
        "fifth program",
        r#"`define TD typedef logic [F(1)-1:0] t;
`define FN(k) function automatic int F(input int a); return a + k; endfunction
`define BLK if (1) begin : g `FN(9) t x; initial $display("s5 mac %0d %0d", $bits(x), F(1)); end
module top; `FN(4) `TD
`BLK
endmodule
"#,
        &["s5 mac 5 10"],
    );
}

/// The default of an array formal, an `output` or an `inout` is still lowered where the call stands, and a
/// name of it that means another object there is refused aloud.
#[test]
fn a_default_that_stays_at_the_call_is_refused() {
    for (what, src) in [
        (
            "first program",
            r#"module top; int A [0:1] = '{11, 12}; int D []; int n = 3; initial begin D = new[2]; D[1] = 12; end
  function automatic int f(input int a [0:1] = A); return a[1]; endfunction
  if (1) begin : g int A [0:1] = '{21, 22}; int D []; int n = 70; int r; initial begin D = new[2]; D[1] = 22; #1 r = f(); $display("t a %0d", r); end end
endmodule
"#,
        ),
        (
            "second program",
            r#"module top; int A [0:1] = '{11, 12}; int D []; int n = 3; initial begin D = new[2]; D[1] = 12; end
  task automatic f(input int a [0:1] = A); $display("t a %0d", a[1]); endtask
  if (1) begin : g int A [0:1] = '{21, 22}; int D []; int n = 70; int r; initial begin D = new[2]; D[1] = 22; #1 f(); end end
endmodule
"#,
        ),
        (
            "third program",
            r#"module top; int A [0:1] = '{11, 12}; int D []; int n = 3; initial begin D = new[2]; D[1] = 12; end
  function int f(input int a [] = D); return a[1]; endfunction
  if (1) begin : g int A [0:1] = '{21, 22}; int D []; int n = 70; int r; initial begin D = new[2]; D[1] = 22; #1 r = f(); $display("t a %0d", r); end end
endmodule
"#,
        ),
        (
            "fourth program",
            r#"module top; int A [0:1] = '{11, 12}; int D []; int n = 3; initial begin D = new[2]; D[1] = 12; end
  task f(input int a [] = D); $display("t a %0d", a[1]); endtask
  if (1) begin : g int A [0:1] = '{21, 22}; int D []; int n = 70; int r; initial begin D = new[2]; D[1] = 22; #1 f(); end end
endmodule
"#,
        ),
        (
            "fifth program",
            r#"module top; int A [0:1] = '{11, 12}; int D []; int n = 3; initial begin D = new[2]; D[1] = 12; end
  task automatic f(output int a = n); a = 5; endtask
  if (1) begin : g int A [0:1] = '{21, 22}; int D []; int n = 70; int r; initial begin D = new[2]; D[1] = 22; #1 f(); $display("t a %0d %0d", n, top.n); end end
endmodule
"#,
        ),
        (
            "sixth program",
            r#"module top; int A [0:1] = '{11, 12}; int D []; int n = 3; initial begin D = new[2]; D[1] = 12; end
  task f(inout int a = n); a = a + 5; endtask
  if (1) begin : g int A [0:1] = '{21, 22}; int D []; int n = 70; int r; initial begin D = new[2]; D[1] = 22; #1 f(); $display("t a %0d %0d", n, top.n); end end
endmodule
"#,
        ),
    ] {
        for backend in ["native", "interp"] {
            let got = vita(src, backend);
            assert!(
                got.iter()
                    .any(|l| l.contains(": error[")
                        && l.contains("bind differently at this call site")),
                "{what}, {backend}: {got:?}"
            );
        }
    }
}
