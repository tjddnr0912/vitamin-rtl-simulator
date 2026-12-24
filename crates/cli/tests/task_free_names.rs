//! A static task's and a void function's body names what the scope that declares the routine can see
//! (IEEE 1800-2017 23.9, 13.3), wherever the call stands: a local, a genvar or a constant of the
//! caller's that has the name of a module variable is another object.
//!
//! `want` is what verilator 5.054 prints, and iverilog 13.0 where nothing else is said.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The design's own lines and the errors, on one backend.
fn vita(src: &str, backend: &str) -> Vec<String> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_tfn_{}_{n}", std::process::id()));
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

/// A caller's local has the name of a module variable the task reads and writes: through nested static
/// tasks that have such locals of their own, from a block, and in the task's own loop bounds.
#[test]
fn a_read_and_a_write_of_a_module_variable() {
    prints(
        "nested tasks",
        r#"module top; int x = 1; int log = 0;
 task C; int y; y = x; x = x + 1; log = log * 10 + y; endtask
 task B; int x; x = 5; C; x = x + 1; log = log * 10 + x; endtask
 task A; int x; int y; x = 8; y = 9; B; C; log = log * 10 + x + y; endtask
 initial begin : cb int x; int log; x = 3; log = 4; A; $display("%0d %0d %0d %0d", x, log, top.x, top.log); end
endmodule
"#,
        &["3 4 3 1637"],
    );
    prints(
        "loop bounds",
        r#"module top; int n = 2; int s = 0;
 task T; repeat (n) s = s + n; for (int k = 0; k < n; k++) s = s * 2; do n = n + 1; while (n < 5); endtask
 task ct; int n; n = 40; T; $display("%0d", n); endtask
 initial begin ct; $display("%0d %0d", n, s); end
endmodule
"#,
        &["40", "5 16"],
    );
    prints(
        "a port of the module",
        r#"module dut(input logic [3:0] a, output logic [3:0] y); task T; y = a + 1; endtask
 initial begin : cb logic [3:0] a, y; a = 9; y = 8; #1 T; $display("%0d %0d", a, y); end endmodule
module top; logic [3:0] a = 2; wire [3:0] y; dut d(a, y); initial #2 $display("%0d", y); endmodule
"#,
        &["9 8", "3"],
    );
    prints(
        "an output argument",
        r#"module top; int o = 5; int r = 0;
 task get(output int v); v = o + 1; o = o * 2; endtask
 task T; int o; o = 50; get(o); r = r + o; endtask
 initial begin : cb int o; o = 60; get(o); T; $display("%0d %0d %0d", o, r, top.o); end
endmodule
"#,
        &["6 11 20"],
    );
    prints(
        "three processes",
        r#"module top; int x = 1;
 task T(input int v); x = x + v; endtask
 initial begin : a int x; x = 10; T(1); $display("a %0d", x); end
 initial begin : b logic [2:0] x; #1 x = 3; T(1); $display("b %0d", x); end
 initial begin #2 T(1); $display("c %0d", x); end
 always @(x) begin : d string x; x = "s"; $display("d %s %0d", x, top.x); end
endmodule
"#,
        &["a 10", "d s 2", "b 3", "d s 3", "c 4", "d s 4"],
    );
    prints(
        "a jump out of the body",
        r#"module top; int n = 0; bit stop = 0;
 task T; begin : body int k; k = 0; forever begin #2 n = n + 1; k = k + 1; if (k == 3) disable body; end end endtask
 initial begin : cb int n; int k; n = 50; k = 60; T; $display("%0t %0d %0d %0d", $time, n, k, top.n); T; $display("%0t %0d", $time, top.n); end
endmodule
"#,
        &["6 50 60 3", "12 6"],
    );
}

/// The scope that declares the task: not the generate block the call stands in, and that block when it
/// declares the task itself.
#[test]
fn the_scope_that_declares_the_task_is_a_generate_block_or_an_interface() {
    prints(
        "an interface",
        r#"interface bus; int beats = 0; task beat(input int n); beats = beats + n; endtask task two; int beats; beats = 9; beat(1); beat(2); $display("%0d", beats); endtask initial begin : q int beats; beats = 4; two; beat(5); $display("%0d", beats); end endinterface
module top; bus b(); bus c(); initial #1 $display("%0d %0d", b.beats, c.beats); endmodule
"#,
        &["9", "4", "9", "4", "8 8"],
    );
    prints(
        "a constant of the calling block",
        r#"module top; int r = 0; localparam int Q = 5;
 task T; r = r + Q; endtask
 if (1) begin : g localparam int Q = 9; initial begin T; $display("%0d %0d", Q, r); end end
endmodule
"#,
        &["9 5"],
    );
    prints(
        "tasks of one name",
        r#"module top; int x = 1;
 task U; $display("mod U %0d", x); endtask
 task T; U; endtask
 if (1) begin : g int x = 40; task U; $display("gen U %0d", x); endtask task V; U; T; endtask initial begin : q int x; x = 9; V; T; U; end end
endmodule
"#,
        &["gen U 40", "mod U 1", "mod U 1", "gen U 40"],
    );
    prints(
        "an instance of the calling block",
        r#"module sub; int v = 3; endmodule
module other; int v = 1000; endmodule
module top; sub u(); int r = 0;
 task T; r = r + u.v; u.v = u.v + 1; endtask
 if (1) begin : g other u(); int r; initial begin r = 5; T; $display("%0d %0d %0d %0d", r, u.v, top.r, top.u.v); end end
endmodule
"#,
        &["5 1000 3 4"],
    );
    prints(
        "a local with an instance's name",
        r#"module sub; int v = 3; endmodule
module top; sub u(); int r = 0;
 task T; r = r + u.v; endtask
 initial begin : cb int u; int r; u = 9; r = 4; T; $display("%0d %0d %0d", u, r, top.r); end
endmodule
"#,
        &["9 4 3"],
    );
}

/// A genvar is a name of its loop: a task outside the loop reads the module's variable, one inside it the
/// genvar.
#[test]
fn a_genvar_of_the_calling_loop() {
    prints(
        "read",
        r#"module top; int i = 70; int r = 0;
 task T; r = r + i; endtask
 for (genvar i = 0; i < 2; i++) begin : gg initial begin #(i + 1) T; $display("%0d %0d", i, r); end end
endmodule
"#,
        &["0 70", "1 140"],
    );
    prints(
        "written",
        r#"module top; int i = 70; int r = 0;
 task T; int z; z = i; i = i + 1; r = r + z; endtask
 for (genvar i = 0; i < 2; i++) begin : gg initial begin #(i + 1) T; $display("%0d %0d", i, r); end end
 initial #5 $display("%0d", i);
endmodule
"#,
        &["0 70", "1 141", "72"],
    );
    prints(
        "through a second task",
        r#"module top; int i = 70; int r = 0;
 task T; r = r + i; endtask
 for (genvar i = 0; i < 2; i++) begin : gg
  task ct; T; endtask
  task automatic au; T; $display("au %0d %0d", i, r); endtask
  initial begin #(i + 1) ct; au; $display("%0d %0d", i, r); end end
endmodule
"#,
        &["au 0 140", "0 140", "au 1 280", "1 280"],
    );
    prints(
        "two loops",
        r#"module top; int i = 70; int j = 30; int r = 0;
 for (genvar i = 1; i < 3; i++) begin : gg
  task T; r = r + i * 100 + j; endtask
  for (genvar j = 0; j < 2; j++) begin : hh
   initial begin #(i * 3 + j) T; $display("%0d %0d %0d", i, j, r); end end end
endmodule
"#,
        &["1 0 130", "1 1 260", "2 0 490", "2 1 720"],
    );
}

/// A constant that a genvar of a loop around the call covers is what the task reads: its value, its declared
/// range, its shape, and also when a task in between is declared in the loop.
#[test]
fn a_genvar_over_a_constant() {
    prints(
        "an integer",
        r#"module top; localparam int N = 7; int r = 0;
 task T(input int a); if (a > 5) r = N; else r = r + 1; endtask
 task U; logic [N-1:0] v; v = '1; r = r + v + $bits(v); endtask
 for (genvar N = 0; N < 2; N++) begin : g
  initial begin #(N + 1) T(N); $display("%0d %0d", N, r); T(N + 6); $display("%0d", r); U; $display("%0d", r); end end
 initial #5 $display("%0d", N);
endmodule
"#,
        &["0 1", "7", "141", "1 142", "7", "141", "7"],
    );
    prints(
        "a range that does not end at 0",
        r#"module top; localparam logic [11:4] N = 8'ha6; int r = 0;
 function void f(input int k); r = r + N[11:8] * 100 + N[4] + $bits(N) + k; endfunction
 for (genvar N = 1; N < 3; N++) begin : g
  function automatic int own(input int k); return k + N; endfunction
  initial begin #(N) f(own(N)); $display("%0d %0d", N, r); end end
 initial #5 $display("%0d %0d", N[11:8], $bits(N));
endmodule
"#,
        &["1 1010", "2 2022", "10 8"],
    );
    prints(
        "a real",
        r#"module top; localparam real N = 2.5; real r = 0;
 task T; r = r + N; endtask
 for (genvar N = 0; N < 2; N++) begin : g initial begin #(N + 1) T; $display("%0d %.2f", N, r); end end
 initial #5 $display("%.2f", N);
endmodule
"#,
        &["0 2.50", "1 5.00", "2.50"],
    );
    prints(
        "a string, and a constant over 64 bits",
        r#"module top; localparam string S = "abc"; localparam logic [99:0] W = 100'hF_0000_0000_0000_0000_0021; int r = 0;
 task T; string s; s = {S, "x"}; r = r + s.len() * 100 + W[99:96] + W[7:0]; endtask
 for (genvar S = 0; S < 2; S++) begin : g for (genvar W = 0; W < 2; W++) begin : h
  initial begin #20 T; end end end
 initial #30 $display("%0d %0d %h", r, S.len(), W);
endmodule
"#,
        &["1732 3 0000f00000000000000000021"],
    );
    prints(
        "a label and an imported constant",
        r#"package p; localparam logic [7:0] K = 77; endpackage
module top; import p::*; typedef enum {A, B, C} e_t; e_t s = A; int r = 0;
 task T; if (s == B) r = r + 10; r = r + K; s = B; endtask
 for (genvar B = 0; B < 2; B++) begin : g for (genvar K = 0; K < 2; K++) begin : h
  initial begin #(B * 2 + K + 1) T; $display("%0d %0d %0d", B, K, r); end end end
 initial #9 $display("%0d %0d %s", K, $bits(K), s.name());
endmodule
"#,
        &["0 0 77", "0 1 164", "1 0 251", "1 1 338", "77 8 B"],
    );
    prints(
        "a task between, and the block's own constant",
        r#"module top; int r = 0;
 if (1) begin : b localparam int N = 7;
  task T; r = r + N; endtask
  for (genvar N = 1; N < 3; N++) begin : g
   task V; r = r + N * 100; T; r = r + N * 1000; endtask
   initial begin #(N) V; $display("%0d %0d", N, r); end end end
endmodule
"#,
        &["1 1107", "2 3314"],
    );
    prints(
        "the range of a formal",
        r#"module top; localparam W = 8; int r = 0;
 task T(input logic [W-1:0] v); r = v; endtask
 for (genvar W = 2; W < 4; W++) begin : g initial begin #(W) T(200 + W); $display("%0d %0d", W, r); end end
endmodule
"#,
        &["2 202", "3 203"],
    );
}

/// The genvar is whole again after a call in the same iteration: its selects decide the blocks that follow,
/// and give widths, parameters and ports.
#[test]
fn a_genvar_after_a_call() {
    prints(
        "a block under a bit of it",
        r#"module top;
 for (genvar i = 0; i < 2; i++) begin : g
  int r = 0;
  task T; r = r + 1; endtask
  initial #(i + 1) T;
  if (i[0]) begin : odd initial #5 $display("odd %0d %0d", i, r); end
  else begin : even initial #4 $display("even %0d %0d", i, r); end
 end
endmodule
"#,
        &["even 0 1", "odd 1 1"],
    );
    prints(
        "the ranges of the routine",
        r#"module top;
 for (genvar i = 1; i < 3; i++) begin : g
  task T(input logic [i[1:0]+2:0] a, output int o); logic [i[1:0]+1:0] v; v = '1; o = v * 100 + a; endtask
  int q; initial begin #(i) T(8'hff, q); $display("%0d %0d", i, q); end
 end
endmodule
"#,
        &["1 715", "2 1531"],
    );
    prints(
        "a case over two bits of it, and an assignment",
        r#"module top; logic [3:0] y;
 for (genvar i = 0; i < 4; i++) begin : g
  function void put(input logic v); y[i] = v; endfunction
  logic en;
  always_comb put(en);
  case (i[1:0]) 0: begin : c0 assign en = 1; end 2: begin : c2 assign en = i[1]; end default: begin : cx assign en = 0; end endcase
 end
 initial #1 $display("%b", y);
endmodule
"#,
        &["0101"],
    );
    // iverilog answers 2 for `$bits(i)`, against 27.4.
    prints(
        "a parameter, a port and a local constant",
        r#"module sub #(parameter A = 1, W = 1)(input logic [3:0] x); logic [W-1:0] s; initial begin s = '1; #9 $display("%0d %0d %0d %0d", A, $bits(A), s, x); end endmodule
module top; localparam int i = 9; int r = 0; task T; r = r + i; endtask
 for (genvar i = 0; i < 2; i++) begin : g
  initial #(i + 1) T;
  localparam P = i << 2;
  initial #(20 + i) $display("%0d %0d %0d %0d", i[1:0], $bits(i), P, r);
 end
 for (genvar i = 2; i < 3; i++) begin : h initial #3 T; sub #(.A(i - 3), .W(i[1:0] + 1)) u (.x(i[3:0])); end
endmodule
"#,
        &["-1 32 7 2", "0 32 0 27", "1 32 4 27"],
    );
}

/// A loop variable is a variable of the call: two processes that are in the task's loop at one time from
/// two scopes do not share it, also when a task in between stands in the declaring scope (verilator;
/// iverilog shares the variable). An automatic caller's locals are not seen either.
#[test]
fn a_variable_of_the_call_stays_with_the_call() {
    prints(
        "the loop in the called task",
        r#"module top; int s = 0;
 task T; for (int i = 0; i < 3; i++) begin #10 s = s + 1; $display("%0t %0d", $time, i); end endtask
 task ct; T; endtask
 initial begin : a int s; s = 9; ct; $display("a %0d", s); end
 initial begin : b int s; s = 7; #1 ct; $display("b %0d", s); end
endmodule
"#,
        &["10 0", "11 0", "20 1", "21 1", "30 2", "a 9", "31 2", "b 7"],
    );
    prints(
        "a package's task under a module's",
        r#"package p; int pv = 0; task pt; for (int i = 0; i < 3; i++) begin #10 pv = pv + 1; $display("%0t %0d", $time, i); end endtask endpackage
module top; import p::*; int s = 0;
 task ct; s = s + 1; pt; endtask
 initial begin : a int s; s = 9; ct; $display("a %0d", s); end
 initial begin : b int s; s = 7; #1 ct; $display("b %0d", s); end
 initial #100 $display("%0d", s);
endmodule
"#,
        &[
            "10 0", "11 0", "20 1", "21 1", "30 2", "a 9", "31 2", "b 7", "2",
        ],
    );
    prints(
        "declared automatic",
        r#"module top; int s = 0;
 task T; begin automatic int i = $time; #10 s = s + 1; $display("%0t %0d", $time, i); end endtask
 task c1; T; endtask
 initial begin : a int s; s = 9; c1; $display("a %0d", s); end
 initial begin : b int s; s = 7; #1 c1; $display("b %0d", s); end
endmodule
"#,
        &["10 0", "a 9", "11 1", "b 7"],
    );
    prints(
        "an automatic caller",
        r#"module top; int s = 0;
 task T(input int k); int z; for (int i = 0; i < 2; i++) begin #1 s = s + k; end endtask
 task automatic au(input int k); int s; s = k; T(k); $display("au %0d %0d", k, s); endtask
 initial begin au(1); au(5); $display("%0d", s); end
endmodule
"#,
        &["au 1 1", "au 5 5", "12"],
    );
}

/// `always_comb` waits for what the function reads, which is the module's variable.
#[test]
fn what_a_combinational_block_waits_for() {
    prints(
        "always_comb",
        r#"module top; int a = 1, k = 10, y;
 function void upd(input int v); y = v + k; endfunction
 always_comb begin : c int k; k = a * 2; upd(k); end
 initial begin #1 $display("%0d", y); k = 20; #1 $display("%0d", y); a = 3; #1 $display("%0d", y); end
endmodule
"#,
        &["12", "22", "26"],
    );
}

/// A label of the task's own enumeration hides the module's variable in the body and nowhere else
/// (verilator; iverilog does not find the labels).
#[test]
fn labels_of_the_body() {
    prints(
        "a label",
        r#"module top; int A = 77; int r = 0; typedef enum {Z0, Z1} zz;
 task T; typedef enum {A = 3, B = 4} e; e v; v = B; r = r + A + v; endtask
 initial begin : b int r; r = 1; T; $display("%0d %0d %0d", r, A, top.r); end
endmodule
"#,
        &["1 77 7"],
    );
    prints(
        "beside the caller's local",
        r#"module top; int r = 0;
 task T; typedef enum {A = 3, B = 4} e; r = r + A * 10 + B; endtask
 initial begin : b int r; int A; A = 9; r = 1; T; $display("%0d %0d %0d", r, A, top.r); end
endmodule
"#,
        &["1 9 34"],
    );
}

/// A label of the body hides a constant of the module, of whatever kind, and the constant is whole again
/// after the call (verilator; iverilog does not find the labels).
#[test]
fn a_label_over_a_constant() {
    prints(
        "a range that does not end at 0",
        r#"module top; localparam logic [7:4] ID = 4'b0101; int s = 0;
 task T; typedef enum {IDLE, ID} e; s = s + ID; endtask
 if (1) begin : g initial #1 T; end
 if (ID[6]) begin : z initial #2 $display("z %0d", s); end
 initial #3 $display("%0d %b %b", s, ID[6], ID[5:4]);
endmodule
"#,
        &["z 1", "1 1 01"],
    );
    prints(
        "a real",
        r#"module top; localparam real K = 2.5; int s = 0;
 task T; typedef enum {J, K} e; s = s + 10 * K; endtask
 if (1) begin : g initial begin #1 T; $display("%0d %.1f", s, K); end end
endmodule
"#,
        &["10 2.5"],
    );
    prints(
        "a string",
        r#"module top; localparam string A = "st"; int s = 0;
 task T(input int k); typedef enum int {A = 3, B = 4} e; e v; v = A; s = s + A * 10 + v + k; endtask
 if (1) begin : g initial begin #1 T(1); $display("%0d %s", s, A); end end
endmodule
"#,
        &["34 st"],
    );
    prints(
        "a constant over 64 bits, from the module's level",
        r#"module top; localparam logic [71:0] A = 72'hAA_0000_0000_0000_0001; int s = 0;
 function void f(input int k); typedef enum int {A = 3, B = 4} e; e v; v = A; s = s + A * 10 + v + k; endfunction
 initial begin #1 f(1); $display("%0d %h", s, A); end
 if (A[71]) begin : z initial #5 $display("z %0d", s); end
endmodule
"#,
        &["34 aa0000000000000001", "z 34"],
    );
    prints(
        "a genvar of the calling loop",
        r#"module sub #(parameter A = 1)(input logic x); initial #9 $display("%0d %0d %b", A, $bits(A), x); endmodule
module top; localparam logic [4:1] N = 4'b0110; int s = 0;
 task T; typedef enum logic [7:0] {M, N = 9} e; s = s + N + $bits(N); endtask
 for (genvar N = 0; N < 2; N++) begin : g initial begin #(N + 1) T; $display("%0d %0d", N, s); end
  if (N[0]) initial #5 $display("odd %0d", N); end
 sub #(.A(N)) u (.x(N[2]));
endmodule
"#,
        &["0 17", "1 34", "odd 1", "6 4 1"],
    );
}

/// A package's task called from the body, and the names the module imports.
#[test]
fn a_package_task_in_the_body() {
    prints(
        "beside the caller's local",
        r#"package p; int gx = 5; task ut; gx = gx + 1; endtask endpackage
module top; import p::*; int r = 0; task T; int l; l = 1; ut; r = r + gx + l; endtask initial begin : cb int r; int gx; gx = 400; r = 9; T; T; $display("%0d %0d %0d", r, top.r, gx); end endmodule
"#,
        &["9 15 400"],
    );
}
