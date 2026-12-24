//! The variables of a STATIC task or function: one set for the instance, the package or the
//! compilation unit that declares it, whoever calls it.
//!
//! IEEE 1800-2017 13.3.2: "All variables of a static task shall be static in that there shall be a
//! single variable corresponding to each declared local variable in a module instance, regardless
//! of the number of concurrent activations of the task. However, static tasks in different
//! instances of a module shall have separate storage from each other." 13.4.2 says the same of
//! functions, 13.3.1 names packages, and 6.21 sets an initial value once, before any process runs.
//!
//! `want` is what iverilog 13.0 and verilator 5.054 print ; a shape that has one of them only says
//! so. No shape has two processes that touch one variable at one time.
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// `(what, source, what the references print)`.
type Shape = (&'static str, &'static str, &'static [&'static str]);

static NEXT: AtomicU64 = AtomicU64::new(0);

fn dir() -> std::path::PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_srs_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// One run of `vita` in `d`: the design's own lines ; vita's notes are dropped, an error is not.
fn vita(d: &Path, args: &[&str]) -> Vec<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(args)
        .current_dir(d)
        .output()
        .expect("run vita");
    let all = [out.stdout, out.stderr].concat();
    (String::from_utf8_lossy(&all).lines())
        .filter(|l| {
            let note = |p: &str| l.starts_with(p);
            !(note("warning[")
                || note("errors=")
                || note("simulation ")
                || l.contains(": warning["))
        })
        .map(str::to_string)
        .collect()
}

fn check(shapes: &[Shape]) {
    for (what, src, want) in shapes {
        let d = dir();
        std::fs::write(d.join("t.sv"), src).unwrap();
        for backend in ["native", "interp"] {
            let got = vita(&d, &["--backend", backend, "t.sv"]);
            assert_eq!(got, *want, "{what}, {backend}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn instances_keep_their_own_arguments() {
    check(&[
        (
            "two drivers of one module overlap",
            r#"module drv #(parameter int ID = 0) (output logic [7:0] bus);
  task send(input logic [7:0] b); #5 bus = b; endtask
  initial begin #(ID) send(8'h10 + ID); $display("%0t drv%0d %h", $time, ID, bus); end
endmodule
module top; logic [7:0] a, b; drv #(1) u1(a); drv #(2) u2(b); endmodule"#,
            &["6 drv1 11", "7 drv2 12"],
        ),
        (
            "an output and an inout argument",
            r#"module m #(parameter int ID = 0); int r, s;
  task get(input int a, output int o, inout int io); #4 o = a + 1; io = io + a; endtask
  initial begin s = 10 * ID; #(ID) get(ID, r, s); $display("%0t m%0d %0d %0d", $time, ID, r, s); end
endmodule
module top; m #(1) u1(); m #(2) u2(); endmodule"#,
            &["5 m1 2 11", "6 m2 3 22"],
        ),
        (
            "an array of instances",
            r#"module m(input bit b);
  task t(input int a, input bit c); #5 $display("%0t %0d %0d", $time, a, c); endtask
  initial begin #1; if (b) #1; t(b ? 20 : 10, b); end
endmodule
module top; bit [1:0] v = 2'b10; m w[1:0](v); endmodule"#,
            &["6 10 0", "7 20 1"],
        ),
        (
            "a generate loop",
            r#"module m #(parameter int ID = 0);
  task t(input int a); #20 $display("%0t m%0d %0d", $time, ID, a); endtask
  initial #(ID) t(100 + ID);
endmodule
module top; for (genvar g = 1; g < 4; g++) begin : gg m #(g) u(); end endmodule"#,
            &["21 m1 101", "22 m2 102", "23 m3 103"],
        ),
    ]);
}

#[test]
fn two_routines_of_one_name_keep_their_own_arguments() {
    check(&[
        (
            "other widths",
            r#"module a; task check(input bit [3:0] v); $display("a %0d %0d", $bits(v), v); endtask initial #1 check(9); endmodule
module b; task check(input bit [7:0] v); $display("b %0d %0d", $bits(v), v); endtask initial #2 check(200); endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 4 9", "b 8 200"],
        ),
        (
            "other types and another sign",
            r#"module a; function void show(input byte v); $display("a %0d", v); endfunction initial #1 show(200); endmodule
module b; function void show(input int v); $display("b %0d", v); endfunction initial #2 show(200); endmodule
module c; function void show(input real v); $display("c %0.2f", v); endfunction initial #3 show(2.5); endmodule
module top; a u1(); b u2(); c u3(); endmodule"#,
            &["a -56", "b 200", "c 2.50"],
        ),
        (
            "a width that is a parameter",
            r#"module m #(parameter int W = 4); task put(input bit [W-1:0] v); $display("%0d %0d", W, v); endtask
  initial #(W) put(200);
endmodule
module top; m #(4) u1(); m #(8) u2(); endmodule"#,
            &["4 8", "8 200"],
        ),
        (
            "other numbers of arguments",
            r#"module a; int r; task t(input int x); r = x; $display("a %0d", r); endtask initial #1 t(1); endmodule
module b; int r; task t(input int x, input int y); r = x + y; $display("b %0d", r); endtask initial #2 t(2, 3); endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 1", "b 5"],
        ),
    ]);
}

#[test]
fn a_unit_routine_that_two_modules_use_keeps_one_width() {
    check(&[(
        "a module's constant of the same name",
        r#"localparam W = 8;
task t(input logic [W-1:0] a); $display("%0d %0d", a, $bits(a)); endtask
module a; localparam W = 4; initial begin #2 t(255); #10 t(254); end endmodule
module b; initial begin #3 t(255); #10 t(254); end endmodule
module top; initial begin #1 t(255); end a u1(); b u2(); endmodule"#,
        &["255 8", "255 8", "255 8", "254 8", "254 8"],
    )]);
}

#[test]
fn a_block_is_not_woken_by_another_blocks_call() {
    check(&[
        (
            "always @* in two instances",
            r#"module m(input int x); int y;
  task f(input int a); y = a * 2; endtask
  always @* f(x);
endmodule
module top; int p, q; m u1(p); m u2(q);
  initial begin #1 p = 3; q = 4; #5 $display("%0d %0d", u1.y, u2.y); end
endmodule"#,
            &["6 8"],
        ),
        (
            "two blocks of one instance",
            r#"module top; int x, z, y1, y2;
  function void f(input int a, input bit s); if (s) y1 = a * 2; else y2 = a * 3; endfunction
  always @* f(x, 1);
  always @* f(z, 0);
  initial begin #1 x = 3; #1 z = 4; #5 $display("%0d %0d", y1, y2); end
endmodule"#,
            &["6 12"],
        ),
    ]);
}

#[test]
fn an_actual_is_the_callers_text() {
    check(&[
        (
            "an actual with the name of an earlier argument",
            r#"module top; int a = 7;
  task t(input int a, input int b); $display("%0d %0d", a, b); endtask
  initial begin t(5, a); t(.b(a), .a(6)); end
endmodule"#,
            &["5 7", "6 7"],
        ),
        (
            "an output actual with the name of an argument",
            r#"module top; int o = 1, r = 2;
  task t(input int r, output int o); o = r + 10; endtask
  initial begin t(5, r); $display("%0d %0d", r, o); t(6, o); $display("%0d %0d", r, o); end
endmodule"#,
            &["15 1", "15 16"],
        ),
    ]);
}

#[test]
fn a_callee_sees_no_argument_of_its_caller() {
    check(&[
        (
            "a task inside a task",
            r#"module top; int y = 9, r;
  task g(input int q); y = q; endtask
  task k(input int x, output int y); y = 1; g(x); endtask
  initial begin k(3, r); $display("%0d %0d", r, y); end
endmodule"#,
            &["1 3"],
        ),
        (
            "a function inside a task",
            r#"module top; int w = 4; logic [7:0] r;
  function logic [7:0] m(input logic [7:0] v); m = v & ((1 << w) - 1); endfunction
  task f(input logic [7:0] v, input int w); r = m(v) + w; endtask
  initial begin f(8'hff, 2); $display("%0d", r); f(8'hff, 1); $display("%0d", r); end
endmodule"#,
            &["17", "16"],
        ),
        (
            "a function inside a function",
            r#"module top; int k = 100, r;
  function int g(input int a); g = a + k; endfunction
  function int f(input int k); f = g(k) + k; endfunction
  initial begin r = f(5); $display("%0d", r); r = f(6); $display("%0d", r); end
endmodule"#,
            &["110", "112"],
        ),
        (
            "a package's function, first called inside a task",
            r#"package p; localparam int x = 10; function int g(input int d); return x + d; endfunction endpackage
module top; int r;
  task f(input int x, output int o); o = p::g(1) + x; endtask
  initial begin f(99, r); $display("%0d", r); r = p::g(5); $display("%0d", r); end
endmodule"#,
            &["110", "15"],
        ),
        (
            "the caller's argument is a string",
            r#"package p; localparam int K = 65; function int g(input int d); int n; n = {K, 8'h42}; return n + d; endfunction endpackage
module top; int r;
  task f(input string K, output int o); o = p::g(1); $display("%s", K); endtask
  initial begin f("ab", r); $display("%0d", r); end
endmodule"#,
            &["ab", "16707"],
        ),
        (
            "the caller's string is read again after the call that makes the frame",
            r#"package p; function int f(input int s); int n; n = 0; for (int i = 0; i < 2; i++) n = n + s; return n; endfunction endpackage
module top; int r;
  function int g(input string s); g = p::f(3) + (s == "ab") + s.len(); endfunction
  function int h(input string s); h = p::f(300) + (s == "ab") + (s < "b"); endfunction
  initial begin r = g("ab"); $display("g %0d", r); r = h("a"); $display("h %0d", r); r = p::f(256); $display("f %0d", r); end
endmodule"#,
            &["g 9", "h 601", "f 512"],
        ),
    ]);
}

#[test]
fn a_local_is_one_variable_of_its_instance() {
    check(&[
        (
            "two processes of each instance",
            r#"module m #(parameter int ID = 0);
  task t(input int a); int n; n = n + a; $display("%0t m%0d %0d", $time, ID, n); endtask
  initial #(ID) t(1);
  initial #(ID + 10) t(2);
endmodule
module top; m #(1) u1(); m #(2) u2(); endmodule"#,
            &["1 m1 1", "2 m2 1", "11 m1 3", "12 m2 3"],
        ),
        (
            "calls that overlap",
            r#"module top;
  task t(input int a); int k; k = a; #5 $display("%0t %0d %0d", $time, a, k); endtask
  initial #1 t(1);
  initial #2 t(2);
endmodule"#,
            &["6 2 2", "7 2 2"],
        ),
        (
            "called from a generate block, a void function and another task",
            r#"module m #(parameter int ID = 0);
  task t(input int a); int n; n = n + a; $display("%0t m%0d %0d", $time, ID, n); endtask
  task b2(input int a); t(a); endtask
  task z2(input int a); t(a); endtask
  if (1) begin : aa initial #(ID) t(1); end
  if (1) begin : zz initial #(ID + 10) t(1); end
  initial begin #(ID + 20) b2(1); #10 z2(1); #10 t(1); end
endmodule
module top; m #(1) u1(); m #(2) u2(); endmodule"#,
            &[
                "1 m1 1", "2 m2 1", "11 m1 2", "12 m2 2", "21 m1 3", "22 m2 3", "31 m1 4",
                "32 m2 4", "41 m1 5", "42 m2 5",
            ],
        ),
        (
            "called from an automatic task, which is a frame",
            r#"module top;
  task s(input int a); int n; n = n + a; $display("%0t %0d", $time, n); endtask
  task automatic au(input int a); s(a); endtask
  initial begin #1 s(1); #2 au(10); #2 s(100); #2 au(1000); end
endmodule"#,
            &["1 1", "3 11", "5 111", "7 1111"],
        ),
        (
            "two blocks of one body each have a local of one name",
            r#"module top;
  task t(input int d);
    begin : b1 int y; y = y + d; $display("%0t b1 %0d", $time, y); end
    begin : b2 int y; y = y + 10 * d; $display("%0t b2 %0d", $time, y); end
  endtask
  initial begin #1 t(1); #10 t(2); end
  initial begin #2 t(100); #10 t(200); end
endmodule"#,
            &[
                "1 b1 1",
                "1 b2 10",
                "2 b1 101",
                "2 b2 1010",
                "11 b1 103",
                "11 b2 1030",
                "12 b1 303",
                "12 b2 3030",
            ],
        ),
        (
            "the width is that of the scope that declares the task",
            r#"module top; localparam W = 8;
  task t(input logic [W-1:0] a); logic [W-1:0] x; int z = W; x = a; z = z + a; $display("%0t %0d %0d %0d", $time, x, $bits(x), z); endtask
  if (1) begin : g localparam W = 4; initial begin #1 t(255); #10 t(254); end end
  initial begin #2 t(255); #10 t(254); end
endmodule"#,
            &[
                "1 255 8 263",
                "2 255 8 518",
                "11 254 8 772",
                "12 254 8 1026",
            ],
        ),
        (
            "a task that a generate loop declares",
            r#"module m #(parameter int ID = 0);
  for (genvar g = 0; g < 2; g++) begin : gg
    task t(input int a); int n; n = n + a + g; $display("%0t m%0d g%0d %0d", $time, ID, g, n); endtask
    initial #(ID + 5 * g) t(1);
    initial #(ID + 5 * g + 20) t(1);
  end
endmodule
module top; m #(1) u1(); m #(2) u2(); endmodule"#,
            &[
                "1 m1 g0 1",
                "2 m2 g0 1",
                "6 m1 g1 2",
                "7 m2 g1 2",
                "21 m1 g0 2",
                "22 m2 g0 2",
                "26 m1 g1 4",
                "27 m2 g1 4",
            ],
        ),
        (
            "a call by the instance's name",
            r#"module m #(parameter int ID = 0);
  task t(input int a); int n; n = n + a; $display("%0t m%0d %0d", $time, ID, n); endtask
  initial #(ID + 4) t(1);
endmodule
module top; m #(1) u1(); m #(2) u2();
  initial begin #1 u1.t(10); #1 u2.t(20); #10 u1.t(100); u2.t(200); end
endmodule"#,
            &[
                "1 m1 10",
                "2 m2 20",
                "5 m1 11",
                "6 m2 21",
                "12 m1 111",
                "12 m2 221",
            ],
        ),
    ]);
}

#[test]
fn an_automatic_local_is_one_for_each_caller() {
    check(&[
        // Icarus does not compile it.
        (
            "two callers whose calls overlap",
            r#"module top;
  task s; automatic int x = 0; x = $time; #5 $display("%0t %0d", $time, x); endtask
  task automatic au; s; endtask
  initial #1 s;
  initial #3 au;
endmodule"#,
            &["6 1", "8 3"],
        ),
    ]);
}

#[test]
fn a_local_gets_its_initial_value_once() {
    check(&[
        (
            "constants, a parameter and a generate variable",
            r#"module m #(parameter int W = 3);
  for (genvar g = 0; g < 2; g++) begin : gf
    localparam int L = g * 10 + W;
    task t(input int d); int x = g + 1; int y = L; int z = W * 100;
      x = x + d; y = y + d; z = z + d; $display("%0t W%0d g%0d %0d %0d %0d", $time, W, g, x, y, z);
    endtask
    initial begin #(g + W) t(1); #10 t(2); end
    task automatic au; t(3); endtask
    initial #(g + W + 20) au;
  end
endmodule
module top; m #(3) u1(); m #(5) u2(); endmodule"#,
            &[
                "3 W3 g0 2 4 301",
                "4 W3 g1 3 14 301",
                "5 W5 g0 2 6 501",
                "6 W5 g1 3 16 501",
                "13 W3 g0 4 6 303",
                "14 W3 g1 5 16 303",
                "15 W5 g0 4 8 503",
                "16 W5 g1 5 18 503",
                "23 W3 g0 7 9 306",
                "24 W3 g1 8 19 306",
                "25 W5 g0 7 11 506",
                "26 W5 g1 8 21 506",
            ],
        ),
        (
            "a local of a block",
            r#"module top;
  task t(input int d);
    if (d > 0) begin : b int n = 40; n = n + d; $display("%0t %0d", $time, n); end
  endtask
  initial begin #1 t(1); #10 t(1); end
  initial begin #5 t(100); #10 t(100); end
endmodule"#,
            &["1 41", "5 141", "11 142", "15 242"],
        ),
        // Verilator prints another text.
        (
            "the value is that before time 0, not that of the call",
            r#"module top;
  task t(input int a); int y = a; $display("%0d", y); y = y + 1; endtask
  initial begin #1 t(10); t(10); t(10); end
endmodule"#,
            &["0", "1", "2"],
        ),
        (
            "a package's task in two modules",
            r#"package p; task t(input int a); int n = 7; n = n + a; $display("%0t %0d", $time, n); endtask endpackage
module a; import p::*; initial begin #1 t(1); #10 t(1); end endmodule
module b; import p::*; initial begin #2 t(100); #10 t(100); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["1 8", "2 108", "11 109", "12 209"],
        ),
        (
            "called from an automatic task, which is a frame",
            r#"module m; int r;
task t(input int v); int s = 3; begin int k = 5; k = k + v; $display("%0d %0d", s, k); end s = s + 1; endtask
task automatic at(input int v); if (v > 0) begin t(v); at(v - 1); end endtask
initial begin #1 at(2); t(1); #1 at(1); end endmodule
module top; m u(); endmodule"#,
            &["3 7", "4 8", "5 9", "6 10"],
        ),
    ]);
}

#[test]
fn a_packages_static_routine_is_one() {
    check(&[
        (
            "a function that two modules import",
            r#"package p; function int f(input int a); int n; n = n + a; f = n; endfunction endpackage
module a; import p::*; initial begin #1 $display("a %0d", f(1)); #10 $display("a %0d", f(1)); end endmodule
module b; import p::f; initial begin #2 $display("b %0d", f(10)); #10 $display("b %0d", f(10)); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 1", "b 11", "a 12", "b 22"],
        ),
        (
            "a task that calls itself",
            r#"package p; task r(input int d); int n; n = n + 1; if (d > 0) r(d - 1); $display("%0t %0d", $time, n); endtask endpackage
module a; import p::*; initial begin #1 r(1); #4 r(0); end endmodule
module b; import p::*; initial begin #3 r(2); #4 r(0); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["1 2", "1 2", "3 5", "3 5", "3 5", "5 6", "7 7"],
        ),
        (
            "a function that another package calls",
            r#"package p; function int s(input int a); int x; x = x + a; s = x; endfunction endpackage
package q; import p::*; function int w(input int a); int y; y = s(a); w = y; endfunction endpackage
module ma; import p::*; initial begin #1 $display("a %0d", s(1)); #10 $display("a %0d", s(1)); end endmodule
module mb; import q::*; initial begin #2 $display("b %0d", w(10)); #10 $display("b %0d", w(10)); end endmodule
module top; ma a(); mb b(); endmodule"#,
            &["a 1", "b 11", "a 12", "b 22"],
        ),
        (
            "a function that comes through two packages",
            r#"package p; function int s(input int a); int x; x = x + a; s = x; endfunction endpackage
package q; import p::s; function int w(input int a); int y; y = s(a); w = y; endfunction endpackage
package r; import p::*; import q::*; function int z(input int a); int y; y = s(a) + w(a); z = y; endfunction endpackage
module ma; import p::*; int v; initial begin #1 v = s(1); $display("a %0d", v); #10 v = s(1); $display("a %0d", v); end endmodule
module mb; import q::w; int v; initial begin #2 v = w(10); $display("b %0d", v); #10 v = w(10); $display("b %0d", v); end endmodule
module mc; import r::*; int v; initial begin #3 v = z(100); $display("c %0d", v); #10 v = z(100); $display("c %0d", v); end endmodule
module top; mc c(); mb b(); ma a(); endmodule"#,
            &["a 1", "b 11", "c 322", "a 212", "b 222", "c 744"],
        ),
        (
            "a function that calls another package's by its full name",
            r#"package p; function int d(input int a); int n; n = n + a; d = n; endfunction endpackage
package q; function int z(input int a); int n; int y; n = n + 1000; y = p::d(a); z = y + n; endfunction endpackage
module a; import q::*; int r; initial begin #1 r = z(1); $display("a %0d", r); #10 r = z(1); $display("a %0d", r); end endmodule
module b; import q::*; int r; initial begin #2 r = z(10); $display("b %0d", r); #10 r = p::d(10); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 1001", "b 2011", "a 3012", "b 22"],
        ),
        (
            "a function called by its full name, whose callee counts under the same name",
            r#"package p; function int c(input int a); int n; n = n + a; c = n; endfunction
  function int d(input int a); int n; int y; n = n + 1000; y = c(a); d = y + n; endfunction endpackage
module top; int r; function int z(input int a); int y; y = p::d(a); z = y; endfunction
  initial begin r = z(1); $display("%0d", r); r = z(1); $display("%0d", r); end
endmodule"#,
            &["1001", "2002"],
        ),
        (
            "its own constant gives the width of a local",
            r#"package p; localparam int W = 8;
  task t(input int a); bit [W-1:0] x; x = x + a; $display("%0t %0d %0d", $time, x, $bits(x)); endtask
endpackage
module a; localparam int W = 3; import p::t; initial begin #1 t(200); #4 t(7); end endmodule
module b; localparam int W = 5; import p::t; initial begin #3 t(20); #4 t(9); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["1 200 8", "3 220 8", "5 227 8", "7 236 8"],
        ),
    ]);
}

#[test]
fn a_units_static_routine_is_one() {
    check(&[(
        "a function and a task beside the modules",
        r#"function int f(input int a); int n; n = n + a; f = n; endfunction
task t(input int a); int n; n = n + a; $display("%0t t %0d", $time, n); endtask
module a; initial begin #1 $display("a %0d", f(1)); #10 $display("a %0d", f(1)); #10 t(1); end endmodule
module b; initial begin #2 $display("b %0d", f(10)); #10 $display("b %0d", f(10)); #10 t(10); end endmodule
module top; a u1(); b u2(); endmodule"#,
        &["a 1", "b 11", "a 12", "b 22", "21 t 1", "22 t 11"],
    )]);
}

#[test]
fn a_shared_routine_is_shown_under_its_package() {
    check(&[
        // Verilator prints another text.
        (
            "%m",
            r#"package p; function int f(input int a); int n; begin n = n + a; $display("%m %0d", n); f = n; end endfunction endpackage
module a; import p::*; int r; initial #1 r = f(1); endmodule
module b; import p::*; int r; initial #2 r = f(1); endmodule
module top; a u1(); b u2(); endmodule"#,
            &["p::f 1", "p::f 2"],
        ),
        // Verilator prints another text.
        (
            "%m of a function that another package imports",
            r#"package p; function int f(input int a); int n; n = n + a; $display("%m %0d", n); f = n; endfunction endpackage
package q; import p::*; function int w(input int a); int y; y = f(a); w = y; endfunction endpackage
module b; import q::*; int r; initial #1 r = w(1); endmodule
module a; import p::*; int r; initial #2 r = f(1); endmodule
module top; b u1(); a u2(); endmodule"#,
            &["p::f 1", "p::f 2"],
        ),
        // Verilator prints another text.
        (
            "%m of a function that the importing package declares again",
            r#"package p; function int f(input int a); int n; n = n + a; $display("%m %0d", n); f = n; endfunction endpackage
package q; import p::*; function int f(input int a); int n; n = n + 10 * a; $display("%m %0d", n); f = n; endfunction endpackage
module b; import q::*; int r; initial #1 r = f(1); endmodule
module a; import p::*; int r; initial #2 r = f(1); endmodule
module top; b u1(); a u2(); endmodule"#,
            &["q::f 10", "p::f 1"],
        ),
        // Verilator prints another text.
        (
            "tasks and void functions that are lowered into their callers",
            r#"package pk;
  task tt(input int a); int n; n = n + a; #1 $display("%m %0d", n); endtask
  task t0(input int a); $display("%m %0d", a); endtask
  function void v(input int a); string s; s = $sformatf("%m"); $display("%s %0d", s, a); endfunction
endpackage
task ut(input int a); $display("%m %0d", a); endtask
module m; import pk::*; initial begin tt(1); t0(2); v(3); ut(4); end endmodule
module top; m u1(); endmodule"#,
            &["pk::tt 1", "pk::t0 2", "pk::v 3", "$unit::ut 4"],
        ),
    ]);
}

#[test]
fn a_function_without_a_result_gives_no_other_modules_result() {
    check(&[
        (
            "a path assigns nothing",
            r#"package p; function int f(input int a); int n; n = n + a; if (a > 5) f = n; endfunction endpackage
module a; import p::*; int r; initial begin #1 r = f(10); $display("a %0d", r); end endmodule
module b; import p::*; int r; initial begin #2 r = f(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 10", "b 0"],
        ),
        (
            "a function that calls such a function",
            r#"package p; function int f(input int a); if (a > 5) f = a; endfunction
  function int g(input int a); int t; t = f(a); g = t + 1; endfunction endpackage
module a; import p::*; int r; initial begin #1 r = g(10); $display("a %0d", r); end endmodule
module b; import p::*; int r; initial begin #2 r = g(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 11", "b 1"],
        ),
        (
            "a task that calls itself and such a function",
            r#"package p; function int f(input int a); if (a > 5) f = a; endfunction
  task g(input int a, output int o); int t; t = f(a); if (a == 3) begin g(2, o); end else o = t; endtask endpackage
module a; import p::*; int r; initial begin #1 g(10, r); $display("a %0d", r); end endmodule
module b; import p::*; int r; initial begin #2 g(1, r); $display("b %0d", r); #2 g(3, r); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 10", "b 0", "b 0"],
        ),
        (
            "another package's function, called by its full name",
            r#"package p; function int f(input int a); if (a > 5) f = a; endfunction endpackage
package q; function int g(input int a); int t; t = p::f(a); g = t + 1; endfunction endpackage
module a; import q::*; int r; initial begin #1 r = g(10); $display("a %0d", r); end endmodule
module b; import q::*; int r; initial begin #2 r = g(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 11", "b 1"],
        ),
        (
            "a path assigns nothing, a four-state result",
            r#"package p; function integer f(input int a); int n; n = n + a; if (a > 5) f = n; endfunction endpackage
module a; import p::*; int r; initial begin #1 r = f(10); $display("a %0d", r); end endmodule
module b; import p::*; int r; initial begin #2 r = f(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 10", "b 0"],
        ),
        (
            "a function that calls such a function with a four-state result",
            r#"package p; function integer f(input int a); if (a > 5) f = a; endfunction
  function integer g(input int a); int t; t = f(a); g = t + 1; endfunction endpackage
module a; import p::*; int r; initial begin #1 r = g(10); $display("a %0d", r); end endmodule
module b; import p::*; int r; initial begin #2 r = g(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 11", "b 1"],
        ),
        (
            "a task that calls itself and such a function with a four-state result",
            r#"package p; function integer f(input int a); if (a > 5) f = a; endfunction
  task g(input int a, output int o); int t; t = f(a); if (a == 3) begin g(2, o); end else o = t; endtask endpackage
module a; import p::*; int r; initial begin #1 g(10, r); $display("a %0d", r); end endmodule
module b; import p::*; int r; initial begin #2 g(1, r); $display("b %0d", r); #2 g(3, r); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 10", "b 0", "b 0"],
        ),
        (
            "another package's function with a four-state result, called by its full name",
            r#"package p; function integer f(input int a); if (a > 5) f = a; endfunction endpackage
package q; function integer g(input int a); int t; t = p::f(a); g = t + 1; endfunction endpackage
module a; import q::*; int r; initial begin #1 r = g(10); $display("a %0d", r); end endmodule
module b; import q::*; int r; initial begin #2 r = g(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["a 11", "b 1"],
        ),
    ]);
}

#[test]
fn a_write_to_an_argument_stays_in_the_routine() {
    check(&[
        (
            "an input counted down beside a module variable of its name",
            r#"module top; int n = 10; int log = 0;
  task count(input int n); while (n > 0) begin log = log + 1; n = n - 1; end endtask
  function void vcount(input int n); while (n > 0) begin log = log + 10; n--; end endfunction
  initial begin count(3); vcount(2); $display("%0d %0d", n, log); end
endmodule"#,
            &["10 23"],
        ),
        (
            "bits, parts and members of an input",
            r#"module top; typedef struct packed {logic [7:0] a; logic [7:0] b;} st; logic [15:0] n = 16'h1111;
  task t(input logic [15:0] n, input st s); logic [7:0] k; n[0] = 0; n[15:8] = 8'hab; {n[7:4], k} = 12'h5cd; s.a = 8'h77; $display("%h %h %h", n, s, k); endtask
  initial begin t(16'h0f0f, 16'h1234); $display("%h", n); end
endmodule"#,
            &["ab5e 7734 cd", "1111"],
        ),
        (
            "an input that no module variable is named like",
            r#"module top;
  task t(input logic [7:0] v, input int i); v[i] = 1; v = v + 1; i += 2; $display("%h %0d", v, i); endtask
  initial begin t(8'h10, 3); t(8'h20, 0); end
endmodule"#,
            &["19 5", "22 2"],
        ),
        (
            "a module variable that is declared after the task",
            r#"module top;
  task t(input int late); late = late + 1; $display("%0d", late); endtask
  int late = 4; initial begin t(20); $display("%0d", late); end
endmodule"#,
            &["21", "4"],
        ),
        (
            "a dynamic array is a copy",
            r#"module top; int n[]; int a[];
  task t(input int n[]); n[0] = 9; $display("%0d %0d", n[0], n.size()); n = new[1]; $display("%0d", n.size()); endtask
  initial begin n = new[2]; n[0] = 70; a = new[3]; a[0] = 1; t(a); $display("%0d %0d %0d", a[0], n[0], n.size()); end
endmodule"#,
            &["9 3", "1", "1 70 2"],
        ),
        (
            "a task that writes the module's variable, called where an argument has that name",
            r#"module top; int n = 100;
  task bump; n = n + 1; n[8] = 1; endtask
  function int get(input int k); get = n + k; endfunction
  task t(input int n); bump; n = n + 5; $display("%0d %0d", n, get(1000)); endtask
  initial begin t(20); $display("%0d", n); end
endmodule"#,
            &["25 1357", "357"],
        ),
    ]);
}

#[test]
fn an_output_argument_is_written_in_parts_and_handed_on() {
    check(&[
        (
            "in parts, beside a module variable of its name",
            r#"module top; logic [15:0] word = 16'h1234; logic [15:0] w = 0;
  task pack(input logic [7:0] h, input logic [7:0] l, output logic [15:0] word); word[15:8] = h; word[7:0] = l; endtask
  initial begin pack(8'hab, 8'hcd, w); $display("%h %h", word, w); end
endmodule"#,
            &["1234 abcd"],
        ),
        (
            "handed on to an automatic task that waits",
            r#"module top; logic [7:0] d = 8'h11; logic [7:0] got;
  task automatic sample(output logic [7:0] v); #1 v = 8'h77; endtask
  task fetch(output logic [7:0] d); sample(d); endtask
  initial begin fetch(got); $display("%h %h", d, got); end
endmodule"#,
            &["11 77"],
        ),
        (
            "half of it handed on, no module variable of its name",
            r#"module top; logic [15:0] w = 16'h0f0f;
  task automatic a8(inout logic [7:0] q); q = q + 8'h22; endtask
  task s8(inout logic [7:0] q); q = q + 8'h11; endtask
  task t(inout logic [15:0] v); a8(v[7:0]); s8(v[15:8]); endtask
  initial begin t(w); t(w); $display("%h", w); end
endmodule"#,
            &["3153"],
        ),
    ]);
}

#[test]
fn a_block_that_declares_the_name_again_hides_the_argument() {
    check(&[
        (
            "an input and a block of one name",
            r#"module top; int n = 100;
  task u(input int k); $display("u %0d", k); endtask
  task t(input int n); begin : b int n; n = 7; n = n + 1; u(n); end n = n + 1; u(n); endtask
  initial begin t(20); t(30); u(n); end
endmodule"#,
            &["u 8", "u 21", "u 8", "u 31", "u 100"],
        ),
        (
            "a static array of a task's block, its name declared in one block and by no module variable",
            r#"module top; int r;
  task a(input int x, output int y); begin : m int x [0:2]; x[1] = 8; y = x[1] + 1; end endtask
  initial begin a(3, r); $display("%0d", r); end
endmodule"#,
            &["9"],
        ),
        (
            "a string, declared in one block and by no module variable",
            r#"module top;
  task a(input int x); begin : m string x; x = "abc"; $display("%0d", x.len()); end endtask
  function void f(input int w); begin : m string w; w = "abcd"; $display("%0d", w.len()); end endfunction
  initial begin a(3); f(3); end
endmodule"#,
            &["3", "4"],
        ),
        // Icarus does not compile it.
        (
            "an automatic array of the block, and a static one in a void function",
            r#"module top; int r;
  task q(input int x, output int y); begin : m automatic int x [0:1]; x[0] = 4; x[1] = x[0] + 1; y = x[1]; end endtask
  function void f(input int w, output int y); begin : m int w [0:2]; w[2] = 5; y = w[2] + 1; end endfunction
  initial begin q(3, r); $display("%0d", r); f(3, r); $display("%0d", r); end
endmodule"#,
            &["5", "6"],
        ),
        (
            "a static variable of the block keeps its value, and an output argument keeps its own",
            r#"module top; int r;
  task a(input int x); begin : m int x; x = x + 1; $display("m %0d", x); end endtask
  task b(output int w); begin : m int w; w = 40; end endtask
  task c(input logic [3:0] v, output int y); begin : m int v; v = 1000; y = v; end endtask
  initial begin a(3); a(3); a(10); b(r); $display("%0d", r); c(4'd3, r); $display("%0d", r); end
endmodule"#,
            &["m 1", "m 2", "m 3", "0", "1000"],
        ),
    ]);
}

#[test]
fn a_jump_past_the_result_gives_no_other_modules_result() {
    check(&[
        (
            "a disable of the block that writes the result, a string",
            r#"package p; function string f(input logic x); begin : bk if (x) disable bk; f = "seven"; end endfunction endpackage
module a; import p::*; initial begin #1 $display("a [%s]", f(0)); #2 $display("a [%s]", f(0)); end endmodule
module b; import p::*; initial begin #2 $display("b [%s]", f(1)); #2 $display("b [%s]", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a [seven]", "b []", "a [seven]", "b []"],
        ),
        // Icarus alone: verilator has no x.
        (
            "the same with a four-state result",
            r#"package p; function logic [3:0] f(input logic x); begin : bk if (x) disable bk; f = 4'd7; end endfunction endpackage
module a; import p::*; initial begin #1 $display("a %b", f(0)); #2 $display("a %b", f(0)); end endmodule
module b; import p::*; initial begin #2 $display("b %b", f(1)); #2 $display("b %b", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a 0111", "b xxxx", "a 0111", "b xxxx"],
        ),
        // Icarus alone: verilator has no x.
        (
            "a disable of an outer block",
            r#"package p; function logic [3:0] f(input logic x); begin : o begin : bk if (x) disable o; end f = 4'd7; end endfunction endpackage
module a; import p::*; initial begin #1 $display("a %b", f(0)); #2 $display("a %b", f(0)); end endmodule
module b; import p::*; initial begin #2 $display("b %b", f(1)); #2 $display("b %b", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a 0111", "b xxxx", "a 0111", "b xxxx"],
        ),
        // Icarus alone: verilator has no x.
        (
            "a break before the write in a do loop",
            r#"package p; function logic [3:0] f(input logic x); do begin if (x) break; f = 4'd7; end while (0); endfunction endpackage
module a; import p::*; initial begin #1 $display("a %b", f(0)); #2 $display("a %b", f(0)); end endmodule
module b; import p::*; initial begin #2 $display("b %b", f(1)); #2 $display("b %b", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a 0111", "b xxxx", "a 0111", "b xxxx"],
        ),
        // Icarus alone: verilator has no x.
        (
            "a disable in a case item",
            r#"package p; function logic [3:0] f(input logic x); begin : bk case (x) 1: disable bk; default: ; endcase f = 4'd7; end endfunction endpackage
module a; import p::*; initial begin #1 $display("a %b", f(0)); #2 $display("a %b", f(0)); end endmodule
module b; import p::*; initial begin #2 $display("b %b", f(1)); #2 $display("b %b", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a 0111", "b xxxx", "a 0111", "b xxxx"],
        ),
        // Icarus alone: verilator has no x.
        (
            "a function that calls one with such a path",
            r#"package p; function logic [3:0] g(input logic x); begin : bk if (x) disable bk; g = 4'd7; end endfunction
  function logic [3:0] f(input logic x); f = g(x); endfunction endpackage
module a; import p::*; initial begin #1 $display("a %b", f(0)); #2 $display("a %b", f(0)); end endmodule
module b; import p::*; initial begin #2 $display("b %b", f(1)); #2 $display("b %b", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a 0111", "b xxxx", "a 0111", "b xxxx"],
        ),
        // Icarus alone: verilator has no x.
        (
            "a function of the compilation unit",
            r#"function logic [3:0] f(input logic x); begin : bk if (x) disable bk; f = 4'd7; end endfunction
module a; initial begin #1 $display("a %b", f(0)); #2 $display("a %b", f(0)); end endmodule
module b; initial begin #2 $display("b %b", f(1)); #2 $display("b %b", f(1)); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["a 0111", "b xxxx", "a 0111", "b xxxx"],
        ),
    ]);
}

#[test]
fn a_function_whose_jumps_pass_no_write_is_one() {
    check(&[(
        "jumps that pass no write of the result",
        r#"package p;
  function logic [7:0] f(input logic [3:0] x); int k = 0; k++;
    begin : b if (x == 0) disable b; for (int i = 0; i < 4; i++) begin if (i == 2) continue; if (i == 3) break; end end
    f = k; endfunction
  function logic [7:0] g(input logic [3:0] x); int k = 0; k++; g = k; begin : b if (x == 0) disable b; g = k + 100; end endfunction
endpackage
module a; import p::*; initial begin #1 $display("a %0d %0d", f(0), g(0)); #2 $display("a %0d %0d", f(1), g(1)); end endmodule
module b; import p::*; initial begin #2 $display("b %0d %0d", f(1), g(1)); #2 $display("b %0d %0d", f(0), g(0)); end endmodule
module top; a a1(); b b1(); endmodule"#,
        &["a 1 1", "b 2 102", "a 3 103", "b 4 4"],
    )]);
}

#[test]
fn an_initial_value_stays_in_the_block_that_hides_the_argument() {
    check(&[
        (
            "an output argument's name",
            r#"module top; int z = 9;
  task t(output int n, input int q); begin : inner int n = 40; n = n + 1; $display("in %0d", n); end $display("q %0d", q); endtask
  initial begin t(z, 3); $display("%0d", z); end
endmodule"#,
            &["in 41", "q 3", "0"],
        ),
        (
            "the next variable of the block names it",
            r#"module top; int z;
  task t(output int n, input int q); begin : inner int n = 40; int k = n + 1; $display("%0d %0d", n, k); end n = q; endtask
  task u(input int n); begin : inner int n = 40; int k = n + 1; $display("%0d %0d", n, k); end $display("%0d", n); endtask
  initial begin t(z, 3); $display("%0d", z); u(9); end
endmodule"#,
            &["40 41", "3", "40 41", "9"],
        ),
        (
            "blocks in blocks, a string, the module has the names too",
            r#"module top; int z, n; string s, q = "out";
  task t(output int n, inout string s); n = 3; begin string s = "in"; int n = 40;
    begin int k = n + 1; string r = {s, "x"}; $display("%0d %0d %s", n, k, r); end end $display("%0d %s", n, s); endtask
  initial begin t(z, q); $display("%0d %s", z, q); end
endmodule"#,
            &["40 41 inx", "3 out", "3 out"],
        ),
        // Verilator alone: Icarus wants an input.
        (
            "a void function",
            r#"module top; int z, n;
  function void f(output int n); n = 4; begin int n = 50; int a[2] = '{n, n + 1}; $display("%0d %0d", a[0], a[1]); end endfunction
  initial begin f(z); $display("%0d", z); end
endmodule"#,
            &["50 51", "4"],
        ),
        (
            "a package's task",
            r#"package p; task t(output int n); begin int n = 40; int k = n + 1; n++; $display("%0d %0d", n, k); end endtask endpackage
module m; import p::*; int z; initial begin #1 t(z); $display("%0d", z); end endmodule
module top; m u1(); endmodule"#,
            &["41 41", "0"],
        ),
        // Verilator alone: Icarus has no `automatic` here.
        (
            "automatic variables",
            r#"module top; int z;
  task t(output int n); n = 3; begin automatic int n = 40; automatic int k = n + 1; $display("%0d %0d", n, k); n = 9; end $display("%0d", n); endtask
  task u(input int n); begin automatic int n = 40; automatic int k = n + 1; $display("%0d %0d", n, k); n = 9; end $display("%0d", n); endtask
  initial begin t(z); u(3); end
endmodule"#,
            &["40 41", "3", "40 41", "3"],
        ),
        (
            "the range of the next variable names it, the module has the name too",
            r#"module top; logic [2:0] n; int z;
  task t(output int n); begin byte n; logic [$bits(n)-1:0] v; v = '1; $display("%0d %h", $bits(v), v); end n = 1; endtask
  initial begin t(z); $display("%0d", z); end
endmodule"#,
            &["8 ff", "1"],
        ),
    ]);
}

/// `$bits` of an argument in the range of a static local is refused, also when the module has a
/// variable of the argument's name: the range is not that variable's.
#[test]
fn a_range_does_not_take_a_modules_variable_for_the_argument() {
    for (way, n) in [
        ("input", "logic [2:0] n;"),
        ("output", "logic [2:0] n;"),
        ("output", ""),
    ] {
        let d = dir();
        let src = format!(
            "module top; {n} int z;\n  task t({way} int n); logic [$bits(n)-1:0] v = '1; $display(\"%0d\", $bits(v)); endtask\n  initial t(z);\nendmodule"
        );
        std::fs::write(d.join("t.sv"), src).unwrap();
        let got = vita(&d, &["t.sv"]).join("\n");
        assert!(
            got.contains("VITA-E3009") && !got.contains("\n3"),
            "{way} {n}: {got}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn a_time_literal_in_an_initial_value_counts_in_the_callers_unit() {
    check(&[
        // Verilator alone: the unit of such a scope is the tool's default (IEEE 1800-2017 3.14.2.3), 1 s in Icarus.
        (
            "a task of the compilation unit",
            r#"task t; realtime d = 2000ns; #(d); endtask
`timescale 1ns/1ps
module a; initial begin t; $display("a %0.3f", $realtime); end endmodule
`timescale 1us/1ps
module b; initial begin #10 t; $display("b %0.3f", $realtime); end endmodule
`timescale 1ns/1ps
module top; a a1(); b b1(); endmodule"#,
            &["a 2000.000", "b 12.000"],
        ),
        // Verilator alone: the unit of such a scope is the tool's default (IEEE 1800-2017 3.14.2.3), 1 s in Icarus.
        (
            "a task of a package",
            r#"package p; task t; realtime d = 2000ns; #(d); endtask endpackage
`timescale 1ns/1ps
module a; import p::*; initial begin t; $display("a %0.3f", $realtime); end endmodule
`timescale 1us/1ps
module b; import p::*; initial begin #10 t; $display("b %0.3f", $realtime); end endmodule
`timescale 1ns/1ps
module top; a a1(); b b1(); endmodule"#,
            &["a 2000.000", "b 12.000"],
        ),
        // Verilator alone: the unit of such a scope is the tool's default (IEEE 1800-2017 3.14.2.3), 1 s in Icarus.
        (
            "the variable of a block, and one of another type",
            r#"task t; begin : k int d = 3000ns; #(d); end endtask
`timescale 1ns/1ps
module a; initial begin t; $display("a %0.3f", $realtime); end endmodule
`timescale 1us/1ps
module b; initial begin #10 t; $display("b %0.3f", $realtime); end endmodule
`timescale 1ns/1ps
module top; a a1(); b b1(); endmodule"#,
            &["a 3000.000", "b 13.000"],
        ),
        // Verilator alone: the unit of such a scope is the tool's default (IEEE 1800-2017 3.14.2.3), 1 s in Icarus.
        (
            "a task that is lowered as a frame",
            r#"task t; realtime d = 2000ns; #(d); if (d < 0) return; #(d); endtask
`timescale 1ns/1ps
module a; initial begin t; $display("a %0.3f", $realtime); end endmodule
`timescale 1us/1ps
module b; initial begin #10 t; $display("b %0.3f", $realtime); end endmodule
`timescale 1ns/1ps
module top; a a1(); b b1(); endmodule"#,
            &["a 4000.000", "b 14.000"],
        ),
        // No reference: the unit is the tool's default (IEEE 1800-2017 3.14.2.3) and the simulators differ.
        (
            "a void function",
            r#"package p; function void t; realtime d = 2000ns; $display("%0.3f", d); endfunction endpackage
`timescale 1ns/1ps
module a; import p::*; initial begin t; $display("a %0.3f", $realtime); end endmodule
`timescale 1us/1ps
module b; import p::*; initial begin #10 t; $display("b %0.3f", $realtime); end endmodule
`timescale 1ns/1ps
module top; a a1(); b b1(); endmodule"#,
            &["2000.000", "a 0.000", "2.000", "b 10.000"],
        ),
        // Verilator alone: the unit of such a scope is the tool's default (IEEE 1800-2017 3.14.2.3), 1 s in Icarus.
        (
            "two modules of one unit share",
            r#"task t; realtime d = 5ns; int c = 0; c++; #(d) $display("%0d", c); endtask
`timescale 1ns/1ps
module a; initial begin #1 t; #20 t; end endmodule
module b; initial begin #10 t; #20 t; end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["1", "2", "3", "4"],
        ),
        // Verilator alone: the unit of such a scope is the tool's default (IEEE 1800-2017 3.14.2.3), 1 s in Icarus.
        (
            "called from a package that counts in another unit than the module",
            r#"task t; realtime d = 5us; int c = 0; c++; $display("%0d %g", c, d); endtask
`timescale 1us/1ns
package q; task w; t; endtask endpackage
`timescale 1ns/1ns
module a; import q::*; task mt; realtime e = 5ns; $display("mt %g", e); endtask
initial begin #1 w; mt; end endmodule
module top; a a1(); endmodule"#,
            &["1 5", "mt 5"],
        ),
        // `r 5` is Icarus's ; the units are vita's, as the simulators differ in them (3.14.2.3).
        (
            "the arguments are one set for callers of two units",
            r#"task t(input int a, output int o); realtime d = 5us; if (a) o = a; $display("%0d %g", o, d); endtask
`timescale 1ns/1ns
module a; int r; initial #1 t(5, r); endmodule
`timescale 1us/1ns
module b; int r; initial begin #1 t(0, r); $display("r %0d", r); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["5 5000", "5 5", "r 5"],
        ),
    ]);
}

#[test]
fn two_blocks_of_a_packages_task_with_one_name_have_two_variables() {
    check(&[(
        "called from two modules",
        r#"package p; task cnt(input int v); begin int tmp; tmp = tmp + v; $display("A %0d", tmp); end begin int tmp; tmp = tmp + 10; $display("B %0d", tmp); end endtask endpackage
module a; import p::*; initial begin #1 cnt(1); #2 cnt(1); end endmodule
module b; import p::*; initial begin #2 cnt(1); #2 cnt(1); end endmodule
module top; a a1(); b b1(); endmodule"#,
        &["A 1", "B 10", "A 2", "B 20", "A 3", "B 30", "A 4", "B 40"],
    )]);
}

#[test]
fn a_unit_routine_whose_block_hides_a_name_is_one_in_every_module() {
    check(&[
        (
            "a void function: the block hides the argument",
            r#"function void cnt(input int v); begin int v; v = v + 1; $display("A %0d", v); end endfunction
module a; initial begin #1 cnt(1); #2 cnt(1); end endmodule
module b; initial begin #2 cnt(1); #2 cnt(1); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["A 1", "A 2", "A 3", "A 4"],
        ),
        (
            "a frame and a task with a return: the block hides a local",
            r#"function void vf(input int v); int x; x = 100; begin int x; x = x + v; $display("vf %0d", x); end endfunction
task tr(input int v); int x; x = 100; begin int x; x = x + v; $display("tr %0d", x); if (x > 1) return; end $display("one"); endtask
module a; initial begin #1 vf(1); tr(1); end endmodule
module b; initial begin #2 vf(1); tr(1); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &["vf 1", "tr 1", "one", "vf 2", "tr 2"],
        ),
        (
            "two blocks hide one local, a call waits",
            r#"task t(input int v); int x; x = v; begin int x; x = x + v; #1 $display("A %0d", x); end begin int x; x = x + 10; $display("B %0d", x); end $display("x %0d", x); endtask
module a; int x = 77; initial begin #1 t(1); #5 t(1); $display("a %0d", x); end endmodule
module b; initial begin #3 t(1); #7 t(1); end endmodule
module top; a a1(); b b1(); endmodule"#,
            &[
                "A 1", "B 10", "x 1", "A 2", "B 20", "x 1", "A 3", "B 30", "x 1", "a 77", "A 4",
                "B 40", "x 1",
            ],
        ),
        (
            "blocks of other widths, called from generate blocks",
            r#"task t(input logic [3:0] v); logic [7:0] x; x = v; repeat (2) begin logic [5:0] x; x = 3; x = x + v; $display("%h %0d", x, $bits(x)); end begin logic [2:0] x; if (v == 1) x = 0; x = x + 1; $display("%h %0d", x, $bits(x)); end $display("%h", x); endtask
module a #(parameter W = 2); for (genvar g = 0; g < W; g++) begin : gg initial begin #(1 + g) t(1); #10 t(2); end end endmodule
module top; a #(2) a1(); initial begin #5 t(5); end endmodule"#,
            &[
                "04 6", "04 6", "1 3", "01", "04 6", "04 6", "1 3", "01", "08 6", "08 6", "2 3",
                "05", "05 6", "05 6", "3 3", "02", "05 6", "05 6", "4 3", "02",
            ],
        ),
    ]);
}

#[test]
fn a_tasks_ranges_are_not_its_callers_arguments() {
    check(&[
        (
            "the calling task has an argument of the constant's name",
            r#"module m; localparam W = 4; int k = 5; int z;
  task inner(input int a); logic [W-1:0] s = 1; int r [0:W-1]; s += a; $display("%0d %0d %0d", s, $bits(s), $size(r)); endtask
  task outer(input int W, output int g); begin inner(W); g = 3; end endtask
  initial begin #1 outer(1, z); inner(2); $display("%0d", z); end endmodule
module top; m u1(); endmodule"#,
            &["2 4 4", "4 4 4", "3"],
        ),
        (
            "the range of the called task's own argument",
            r#"module top; int r;
  localparam int w = 3;
  task inner(input logic [w:0] a, output int o); logic [w:0] n; int m = w; n = '1; o = n + m + a; endtask
  task outer(input int w, input int m, input int n, output int o); inner(w, o); endtask
  initial begin outer(5, 200, 300, r); $display("%0d", r); inner(0, r); $display("%0d", r); end
endmodule"#,
            &["23", "18"],
        ),
    ]);
}

#[test]
fn a_function_that_a_package_imports_is_one() {
    check(&[(
        "it calls another package by its full name",
        r#"package r; function int g(input int a); return a + 1; endfunction endpackage
package p; function int f(input int a); int c = 0; c = r::g(c); return c + a; endfunction endpackage
package q; import p::f; function int h(input int a); return f(a); endfunction endpackage
module a; import q::*; initial begin #1 $display("a %0d", h(10)); #2 $display("a %0d", h(10)); end endmodule
module b; import q::*; initial begin #2 $display("b %0d", h(20)); #2 $display("b %0d", h(20)); end endmodule
module top; a a1(); b b1(); endmodule"#,
        &["a 11", "b 22", "a 13", "b 24"],
    )]);
}

#[test]
fn a_routine_that_means_two_things_keeps_two_storages() {
    check(&[
        (
            "a function reads a name that one module declares again",
            r#"localparam int k = 5;
function int f(input int a); int n; n = a + k; f = n; endfunction
module a; localparam int k = 100; int r; initial #1 r = f(0); endmodule
module b; int r; initial begin #2 r = f(1); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["b 6"],
        ),
        (
            "one frame of a function would take the first module's constant",
            r#"localparam int k = 5; function int f(input int a); int n; n = 0; for (int i = 0; i < 2; i++) n = n + k; if (a > 100) return 0; return n + a; endfunction
module a; localparam int k = 100; int r; initial begin #1 r = f(0); end endmodule
module b; int r; initial begin #2 r = f(1); $display("b %0d", r); end endmodule
module top; localparam int k = 100; a u1(); b u2(); int r; initial begin #3 r = f(1); end endmodule"#,
            &["b 11"],
        ),
        (
            "the name is a real constant, of another value in each module",
            r#"localparam real k = 1.5;
task t(input int a, output real o); real n = k; o = n + a; endtask
module a; localparam real k = 2.5; real r; initial begin #1 t(0, r); end endmodule
module b; real r; initial begin #2 t(1, r); $display("b %0.2f", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["b 2.50"],
        ),
        (
            "an initial value reads a name that one module declares again",
            r#"localparam int k = 5;
task t(input int a, output int o); int n = k; o = n + a; endtask
module a; localparam int k = 100; int r; initial #1 t(0, r); endmodule
module b; int r; initial begin #2 t(1, r); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["b 6"],
        ),
        (
            "a function reads its package's constant, and another package imports it",
            r#"package p; localparam int K = 100; function int s(input int a); int n; n = a + K; s = n; endfunction endpackage
package q; import p::*; function int w(input int a); int y; y = s(a); w = y; endfunction endpackage
module b; localparam int K = 7; import q::*; int r; initial #1 r = w(1); endmodule
module a; import p::*; int r; initial begin #2 r = s(1); $display("a %0d", r); end endmodule
module top; b u1(); a u2(); endmodule"#,
            &["a 101"],
        ),
        (
            "a caller counts time in another unit",
            r#"`timescale 1us/1ns
package p; function int f(input int a); int n; n = $time; f = n + a; endfunction endpackage
`timescale 1ns/1ns
module a; import p::*; int r; initial #1000 r = f(0); endmodule
`timescale 1us/1ns
module b; import p::*; int r; initial begin #2 r = f(0); $display("b %0d", r); end endmodule
module top; a u1(); b u2(); endmodule"#,
            &["b 2"],
        ),
    ]);
}

#[test]
fn a_packages_static_routine_is_one_for_callers_of_two_time_units() {
    check(&[
        (
            "a function that counts its calls",
            r#"`timescale 1ns/1ns
package pk; function int cnt(input int a); int n; n = n + a; return n; endfunction endpackage
`timescale 1ns/1ns
module a(input bit clk); import pk::*; int r; always @(posedge clk) begin r = cnt(1); $display("a %0d", r); end endmodule
`timescale 1us/1ns
module b(input bit clk); import pk::*; int r; always @(negedge clk) begin r = cnt(1); $display("b %0d", r); end endmodule
`timescale 1ns/1ns
module top; bit clk; a u1(clk); b u2(clk); initial begin repeat (4) #5 clk = ~clk; #5 $finish; end endmodule"#,
            &["a 1", "b 2", "a 3", "b 4"],
        ),
        (
            "a function that reads the time and calls another",
            r#"`timescale 10ns/1ns
package pk;
  function int low(input int a); int k; k = k + a; $display("low %0d %0d", k, $time); return k; endfunction
  function int cnt(input int a); int n; n = n + low(a); return n; endfunction
endpackage
`timescale 1ns/1ns
module a; import pk::*; int r; initial begin #100 r = cnt(1); $display("a %0d", r); #100 r = cnt(1); $display("a %0d", r); end endmodule
`timescale 100ns/1ns
module b; import pk::*; int r; initial begin #5 r = cnt(1); $display("b %0d", r); #5 r = cnt(1); $display("b %0d", r); end endmodule
`timescale 1ns/1ns
module top; a u1(); b u2(); endmodule"#,
            &[
                "low 1 10",
                "a 1",
                "low 2 20",
                "a 3",
                "low 3 50",
                "b 6",
                "low 4 100",
                "b 10",
            ],
        ),
        (
            "a task that waits",
            r#"`timescale 10ns/1ns
package pk; task cnt(input int a, output int o); int n; n = n + a; #2 o = n; $display("in %0d %0d", o, $time); endtask endpackage
`timescale 1ns/1ns
module a; import pk::*; int r; initial begin #100 cnt(1, r); $display("a %0d %0d", r, $time); #100 cnt(1, r); $display("a %0d %0d", r, $time); end endmodule
`timescale 100ns/1ns
module b; import pk::*; int r; initial begin #5 cnt(1, r); $display("b %0d %0d", r, $time); #5 cnt(1, r); $display("b %0d %0d", r, $time); end endmodule
`timescale 1ns/1ns
module top; a u1(); b u2(); endmodule"#,
            &[
                "in 1 12", "a 1 120", "in 2 24", "a 2 240", "in 3 52", "b 3 5", "in 4 104",
                "b 4 10",
            ],
        ),
        (
            "a task that waits and calls itself",
            r#"`timescale 10ns/1ns
package pk; task cnt(input int a, output int o); int n; n = n + 1; if (a > 0) cnt(a - 1, o); #2 o = n; $display("in %0d %0d", o, $time); endtask endpackage
`timescale 1ns/1ns
module a; import pk::*; int r; initial begin #100 cnt(1, r); $display("a %0d %0d", r, $time); #100 cnt(1, r); $display("a %0d %0d", r, $time); end endmodule
`timescale 100ns/1ns
module b; import pk::*; int r; initial begin #5 cnt(1, r); $display("b %0d %0d", r, $time); #5 cnt(1, r); $display("b %0d %0d", r, $time); end endmodule
`timescale 1ns/1ns
module top; a u1(); b u2(); endmodule"#,
            &[
                "in 2 12", "in 2 14", "a 2 140", "in 4 26", "in 4 28", "a 4 280", "in 6 52",
                "in 6 54", "b 6 5", "in 8 106", "in 8 108", "b 8 11",
            ],
        ),
    ]);
}

#[test]
fn a_body_without_a_time_unit_counts_in_its_callers_as_before() {
    check(&[
        // No reference: the unit is the tool's default (IEEE 1800-2017 3.14.2.3) and the simulators differ.
        (
            "a function that reads the time",
            r#"package pk;
  function int now(input int a); int n; n = $time; $display("in %0d", n); return n + a; endfunction
endpackage
`timescale 1ns/1ns
module a; import pk::*; int r; initial begin #100 r = now(1); $display("a %0d", r); end endmodule
`timescale 100ns/1ns
module b; import pk::*; int r; initial begin #5 r = now(1); $display("b %0d", r); end endmodule
`timescale 1ns/1ns
module top; a u1(); b u2(); endmodule"#,
            &["in 100", "a 101", "in 5", "b 6"],
        ),
        // No reference: the unit is the tool's default (IEEE 1800-2017 3.14.2.3) and the simulators differ.
        (
            "a function of a package with a unit calls one of a package without",
            r#"package q; function int low(input int a); int n; n = $time; $display("low %0d", n); return n + a; endfunction endpackage
`timescale 10ns/1ns
package pk; import q::*; function int now(input int a); int n; n = low(a); $display("in %0d", n); return n; endfunction endpackage
`timescale 1ns/1ns
module a; import pk::*; int r; initial begin #100 r = now(1); $display("a %0d", r); end endmodule
`timescale 100ns/1ns
module b; import pk::*; int r; initial begin #5 r = now(1); $display("b %0d", r); end endmodule
`timescale 1ns/1ns
module top; a u1(); b u2(); endmodule"#,
            &["low 100", "in 101", "a 101", "low 5", "in 6", "b 6"],
        ),
    ]);
}

/// Two files compiled on their own declare a task and a function of one name at one place of the
/// text. They are two routines (IEEE 1800-2017 3.12.1), and two instances of one unit share.
#[test]
fn two_compilation_units_have_two_routines_of_one_name() {
    let unit = |m: &str, t: u32, k: u32| {
        format!(
            "task s(input int a); int x; x = x + a; $display(\"%0t {m} %0d\", $time, x); endtask\n\
             function int f(input int a); int n; n = n + a; f = n; endfunction\n\
             module {m}(input int d); int r;\n\
               initial begin #({t} + d) s({k}); #10 s({k}); #10 r = f({k}); #10 r = f({k});\n\
                 $display(\"%0t {m} f %0d\", $time, r); end\n\
             endmodule\n"
        )
    };
    let d = dir();
    for (n, src) in [
        ("a.sv", unit("ma", 1, 1)),
        ("b.sv", unit("mb", 2, 100)),
        (
            "t.sv",
            "module top; ma a(0); mb b(0); mb c(1); endmodule\n".to_string(),
        ),
    ] {
        std::fs::write(d.join(n), src).unwrap();
        assert_eq!(
            vita(&d, &["vcmp", "--work", "la=lib", n]),
            Vec::<String>::new(),
            "{n}"
        );
    }
    let velab = ["velab", "-L", "la=lib", "--top", "top", "-o", "t.velab"];
    assert_eq!(vita(&d, &velab), Vec::<String>::new());
    let want = [
        "1 ma 1",
        "2 mb 100",
        "3 mb 200",
        "11 ma 2",
        "12 mb 300",
        "13 mb 400",
        "31 ma f 2",
        "32 mb f 300",
        "33 mb f 400",
    ];
    assert_eq!(vita(&d, &["vrun", "t.velab"]), want);
    let _ = std::fs::remove_dir_all(&d);
}

/// A wave file shows the variable once, under the scope that declares the task, whoever calls it.
#[test]
fn a_wave_file_shows_a_static_local_once_under_the_tasks_own_scope() {
    let src = r#"module m(output logic [7:0] bus);
  task send(input logic [7:0] d); logic [7:0] x; x = d; #1 bus = x; endtask
  task automatic au(input int a); send(a); endtask
  initial begin #10 au(5); end
  if (1) begin : g initial #20 send(8'h44); end
endmodule
module top; logic [7:0] a, b; m u1(a); m u2(b);
  initial begin $dumpfile("w.vcd"); $dumpvars; #40 $finish; end
endmodule"#;
    let d = dir();
    std::fs::write(d.join("t.sv"), src).unwrap();
    vita(&d, &["t.sv"]);
    let vcd = std::fs::read_to_string(d.join("w.vcd")).unwrap();
    let (mut at, mut got) = (Vec::new(), Vec::new());
    for l in vcd.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        match w.first() {
            Some(&"$scope") => at.push(w[2]),
            Some(&"$upscope") => drop(at.pop()),
            Some(&"$var") if w[4] == "x" => got.push(at.join(".")),
            _ => {}
        }
    }
    got.sort();
    assert_eq!(got, ["top.u1.$itask$send$L", "top.u2.$itask$send$L"]);
    let _ = std::fs::remove_dir_all(&d);
}

/// An initial value may name a label of an `enum` that the task itself declares. The label hides a
/// constant of that name outside the task (IEEE 1800-2017 6.19, 23.9). verilator 5.054 prints the same
/// lines ; iverilog 13.0 reads no `typedef` in a task.
#[test]
fn an_initial_value_may_name_a_label_of_the_tasks_own_enum() {
    check(&[(
        "labels of a package's task and of a module's",
        r#"package p;
  task t(input int d); typedef enum int {A = 3, B = 40} e_t; e_t x = B; int y = A; y = y + d; $display("p %0d %0d", x, y); endtask
endpackage
module a(input int k); import p::*; localparam int B = 7;
  task u(input int d); typedef enum int {A = 30, B = 400} e_t; int y = B; y = y + d; $display("u %0d", y); endtask
  initial begin #(k) t(1); #10 t(B); #10 u(1); #10 u(B); end
endmodule
module top; a u1(1); a u2(2); endmodule"#,
        &[
            "p 40 4", "p 40 5", "p 40 12", "p 40 19", "u 401", "u 401", "u 408", "u 408",
        ],
    )]);
}

/// The initial value of a package task's variable stands before any `initial` block starts (IEEE
/// 1800-2017 6.21), also when the first call comes at time 0 and the value is another variable's.
/// verilator 5.054 prints the same lines ; iverilog 13.0 reads `g` before `g` has its value, and 6.21
/// gives the variables no order among themselves.
#[test]
fn a_package_tasks_variable_has_its_initial_value_before_the_first_call_at_time_0() {
    check(&[(
        "a call at time 0",
        r#"package p; int g = 5; task t(input int d); int n = g; int k = g * 10; n = n + d; k = k + n; $display("n %0d %0d", n, k); endtask
endpackage
module a(input int k); import p::*; initial begin t(1); #(k) t(1); end endmodule
module top; a u1(1); a u2(2); endmodule"#,
        &["n 6 56", "n 7 63", "n 8 71", "n 9 80"],
    )]);
}

/// `f` belongs to `a` however many packages stand between: `c` takes `g` from `b`, which takes `f` from `a` (26.3).
#[test]
fn a_function_reached_through_two_imports_is_one() {
    check(&[(
        "a counter in the first package",
        r#"package a; function int f(input int k); int n; n = n + k; return n; endfunction endpackage
package b; import a::f; function int g(input int k); return f(k); endfunction endpackage
package c; import b::*; function int h(input int k); return g(k); endfunction endpackage
module m1; int r; initial begin #1 r = c::h(1); $display("m1 %0d", r); end endmodule
module m2; int r; initial begin #2 r = a::f(10); $display("m2 %0d", r); end endmodule
module m3; import b::g; int r; initial begin #3 r = g(100); $display("m3 %0d", r); end endmodule
module top; m1 x1(); m2 x2(); m3 x3(); endmodule"#,
        &["m1 1", "m2 11", "m3 111"],
    )]);
}

/// `f` reads its package's `v`, and `b`, which imports `f` and calls it, has a `v` of its own. vita refuses the call ;
/// iverilog and verilator print `m1 6`, `m2 16`, `m3 36`. One frame for the imported and the declared `f` would run
/// with the `v` of `b` (`m1 8`).
#[test]
fn an_imported_function_that_reads_its_package_is_refused_not_misread() {
    let d = dir();
    let src = r#"package a; int v = 5; function int f(input int k); int n; n = n + k; return n + v; endfunction endpackage
package b; import a::f; int v = 7; function int g(input int k); return f(k); endfunction endpackage
module m1; int v = 100; int r; initial begin #1 r = b::g(1); $display("m1 %0d", r); end endmodule
module m2; int v = 200; int r; initial begin #2 r = b::g(10); $display("m2 %0d", r); end endmodule
module m3; int r; initial begin #3 r = a::f(20); $display("m3 %0d", r); end endmodule
module top; m1 x1(); m2 x2(); m3 x3(); endmodule"#;
    std::fs::write(d.join("t.sv"), src).unwrap();
    for backend in ["native", "interp"] {
        let got = vita(&d, &["--backend", backend, "t.sv"]);
        assert!(!got.is_empty(), "{backend}");
        assert!(
            got.iter().all(|l| l.contains("error[VITA-E")),
            "{backend}: {got:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}
