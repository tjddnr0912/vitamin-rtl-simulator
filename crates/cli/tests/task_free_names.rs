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
