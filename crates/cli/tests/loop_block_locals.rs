//! A variable that a block of an automatic routine declares without an initial value starts anew each time
//! control enters the block, in a loop too.
//!
//! IEEE 1800-2017 6.21: "Variables declared in an automatic task, function, or block are local in scope,
//! default to the lifetime of the call or block, and are initialized on each entry to the call or block" ;
//! without an initial value that is the default of the type (6.8, Table 6-7).
//!
//! What is wanted is what verilator 5.054 prints, but x where a 4-state variable has its default
//! (verilator has two states: 0). iverilog 13.0 keeps the last turn's value.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// `(what, source, what is printed)`.
type Shape = (&'static str, &'static str, &'static [&'static str]);

static NEXT: AtomicU64 = AtomicU64::new(0);

fn check(shapes: &[Shape]) {
    for (what, src, want) in shapes {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vita_lbl_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("t.sv"), src).unwrap();
        for backend in ["native", "interp", "vm"] {
            let out = Command::new(env!("CARGO_BIN_EXE_vita"))
                .args(["--backend", backend, "t.sv"])
                .current_dir(&d)
                .output()
                .expect("run vita");
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            assert!(out.status.success(), "{what}, {backend}: {err}");
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            let got: Vec<&str> = (text.lines())
                .filter(|l| !l.starts_with("simulation ") && !l.starts_with("errors="))
                .collect();
            assert_eq!(got, *want, "{what}, {backend}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// `(what, source)`: programs that end with an error.
fn refused(shapes: &[(&'static str, &'static str)]) {
    for (what, src) in shapes {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vita_lbl_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("t.sv"), src).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .arg("t.sv")
            .current_dir(&d)
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(
            !out.status.success() && err.contains("error[VITA-E3010]"),
            "{what}: {err}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// One entry a turn, whatever the loop is; `repeat` with a constant count is written out, with another it counts.
#[test]
fn every_loop() {
    check(&[
        (
            "for",
            r#"module top;
  function automatic int ones(input logic [7:0] v);
    for (int i = 0; i < 2; i++) begin int c; for (int j = 0; j < 4; j++) if (v[i*4+j]) c++; ones += c * (i + 1); end
  endfunction
  initial begin $display("%0d", ones(8'hff)); $display("%0d", ones(8'h37)); end
endmodule"#,
            &["12", "7"],
        ),
        (
            "while",
            r#"module top;
  task automatic t(input int n); int i; i = 0;
    while (i < n) begin int c; c = c + i + 1; $display("%0d %0d", i, c); i++; end
  endtask
  initial begin t(3); t(2); end
endmodule"#,
            &["0 1", "1 2", "2 3", "0 1", "1 2"],
        ),
        (
            "do .. while: the parser writes the body twice",
            r#"module top;
  function automatic int f(int n); int i; i = 0;
    do begin int c; c += i + 1; f = f * 10 + c; i++; end while (i < n);
  endfunction
  initial $display("%0d", f(4));
endmodule"#,
            &["1234"],
        ),
        (
            "repeat, constant count",
            r#"module top;
  function automatic int f(int n);
    repeat (3) begin int c; c += n; f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(2));
endmodule"#,
            &["222"],
        ),
        (
            "repeat, run-time count",
            r#"module top;
  function automatic int f(int n);
    repeat (n) begin int c; c += n; f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["333"],
        ),
        (
            "repeat, more turns than are written out",
            r#"module top;
  function automatic int f; repeat (5000) begin int c; c++; f += c; end endfunction
  initial $display("%0d", f());
endmodule"#,
            &["5000"],
        ),
        (
            "forever and break",
            r#"module top;
  function automatic int f(int n); int i;
    forever begin int c; c += 1; f = f * 10 + c; i++; if (i == n) break; end
  endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["111"],
        ),
        (
            "foreach",
            r#"module top;
  int a[3] = '{4, 5, 6};
  function automatic int f(int n);
    foreach (a[k]) begin int c; c += a[k]; f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["456"],
        ),
        (
            "continue",
            r#"module top;
  function automatic int f(int n);
    for (int i = 0; i < n; i++) begin int c; if (i == 1) continue; c++; f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(4));
endmodule"#,
            &["111"],
        ),
        (
            "disable of the block",
            r#"module top;
  function automatic int f(int n);
    for (int i = 0; i < n; i++) begin : b int c; if (i == 1) disable b; c++; f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(4));
endmodule"#,
            &["111"],
        ),
        (
            "a disable that jumps over the write",
            r#"module top;
  function automatic int f(int n);
    for (int i = 0; i < n; i++) begin int c; begin : w if (i == 1) disable w; c = i + 5; end f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["507"],
        ),
        (
            "nested loops",
            r#"module top;
  function automatic int f(int n);
    for (int i = 0; i < n; i++) begin int c; for (int j = 0; j < 2; j++) begin int d; d++; c += d; end f = f * 10 + c; end
  endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["222"],
        ),
    ]);
}

/// The default is that of the type (Table 6-7): x for a 4-state type, where verilator prints 0.
#[test]
fn every_type() {
    check(&[
        (
            "integers and vectors",
            r#"module top;
  typedef enum {A, B, C} e_t;
  typedef enum logic [1:0] {P = 1, Q = 2} q_t;
  typedef struct packed { logic [3:0] h; bit [3:0] l; } s_t;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin
      logic l; logic [39:0] v; bit [69:0] w; logic signed [7:0] sg; integer ig; byte by; shortint si; longint li; time tm; e_t e; q_t q; s_t s; logic [1:0][3:0] md; reg [4:1] odd;
      $display("%0d %b %h %h %b %0d %0d %0d %0d %0d %0d %b %b %b %b", i, l, v, w, sg, ig, by, si, li, tm, e, q, s, md, odd);
      l = 1; v = 40'h123456789a; w = '1; sg = -3; ig = 9; by = 4; si = 5; li = 6; tm = 7; e = C; q = Q; s = 8'h5a; md = 8'h21; odd = 3;
    end
  endtask
  initial t(2);
endmodule"#,
            &[
                "0 x xxxxxxxxxx 000000000000000000 xxxxxxxx x 0 0 0 x 0 xx xxxxxxxx xxxxxxxx xxxx",
                "1 x xxxxxxxxxx 000000000000000000 xxxxxxxx x 0 0 0 x 0 xx xxxxxxxx xxxxxxxx xxxx",
            ],
        ),
        (
            "real",
            r#"module top;
  function automatic int f(int n); f = 0; for (int i = 0; i < n; i++) begin real r; r += 0.5 * (i + 1); f = f * 10 + int'(r * 2.0); end endfunction
  initial $display("%0d", f(4));
endmodule"#,
            &["1234"],
        ),
        (
            "string",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin string s; s = {s, "x"}; $display("%0d '%s' %0d", i, s, s.len()); end
  endtask
  initial t(3);
endmodule"#,
            &["0 'x' 1", "1 'x' 1", "2 'x' 1"],
        ),
        (
            "dynamic array in a task",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin int d[]; $display("%0d", d.size()); d = new[i + 1]; d[0] = 5; $display("%0d %0d", d.size(), d[0]); end
  endtask
  initial t(3);
endmodule"#,
            &["0", "1 5", "0", "2 5", "0", "3 5"],
        ),
        (
            "dynamic array in a function",
            r#"module top;
  function automatic int f(input int n);
    for (int i = 0; i < n; i++) begin int d[]; f = f * 10 + d.size(); if (i < 2) d = new[i + 1]; end
  endfunction
  initial $display("%0d", f(4));
endmodule"#,
            &["0"],
        ),
        (
            "dynamic array of strings",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin string d[]; $display("%0d", d.size()); d = new[i + 1]; d[0] = "q"; end
  endtask
  initial t(3);
endmodule"#,
            &["0", "0", "0"],
        ),
        (
            "fixed array",
            r#"module top;
  function automatic int f(input int n);
    for (int i = 0; i < n; i++) begin int a[4]; a[i] = i + 1; f = f * 10 + a[0] + a[1] + a[2] + a[3]; end
  endfunction
  initial $display("%0d", f(4));
endmodule"#,
            &["1234"],
        ),
        (
            "fixed array, x and two dimensions",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin logic [3:0] a[0:2]; byte m[2][2]; a[i] = i; m[0][i] = 7; $display("%h %h %h  %0d %0d %0d %0d", a[0], a[1], a[2], m[0][0], m[0][1], m[1][0], m[1][1]); end
  endtask
  initial t(2);
endmodule"#,
            &["0 x x  7 0 0 0", "x 1 x  0 7 0 0"],
        ),
        (
            "fixed array of strings",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin string a[2]; $display("'%s' '%s'", a[0], a[1]); a[i] = "zz"; end
  endtask
  initial t(2);
endmodule"#,
            &["'' ''", "'' ''"],
        ),
        (
            "fixed array numbered from another base",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin int a[3:1]; a[i + 1] = i + 4; $display("%0d %0d %0d", a[1], a[2], a[3]); end
  endtask
  initial t(3);
endmodule"#,
            &["4 0 0", "0 5 0", "0 0 6"],
        ),
        (
            "struct",
            r#"module top;
  typedef struct { int a; logic [3:0] b; } s_t;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin s_t s; $display("%0d %b", s.a, s.b); s.a = i + 1; s.b = 5; end
  endtask
  initial t(2);
endmodule"#,
            &["0 xxxx", "0 xxxx"],
        ),
        (
            "struct with a string",
            r#"module top;
  typedef struct { string n; real r; int a; } s_t;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin s_t s; $display("'%s' %0.1f %0d", s.n, s.r, s.a); s.n = "ab"; s.r = 1.5; s.a = 5; end
  endtask
  initial t(2);
endmodule"#,
            &["'' 0.0 0", "'' 0.0 0"],
        ),
        (
            "packed union",
            r#"module top;
  typedef union packed { logic [7:0] a; logic [7:0] b; } u_t;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin u_t u; $display("%b", u.a); u.b = 8'h3c; end
  endtask
  initial t(2);
endmodule"#,
            &["xxxxxxxx", "xxxxxxxx"],
        ),
        (
            "two names in one declaration",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin int a, b = 4, c; a += b; c += a; b++; $display("%0d %0d %0d", a, b, c); end
  endtask
  initial t(2);
endmodule"#,
            &["4 5 4", "4 5 4"],
        ),
        (
            "a sibling's initial value reads it",
            r#"module top;
  task automatic t(input int n);
    for (int i = 0; i < n; i++) begin int a; int b = a; a = 7; $display("%0d", b); end
  endtask
  initial t(3);
endmodule"#,
            &["0", "0", "0"],
        ),
        (
            "an array of 5000 elements",
            r#"module top;
  function automatic int f(int n); f = 0; for (int i = 0; i < n; i++) begin int a[5000]; a[4999] += i + 1; a[0] += 1; f = f * 10 + a[4999] + a[0]; end endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["234"],
        ),
        (
            "an array of 40 in a task that waits",
            r#"module top;
  task automatic t(int n); for (int i = 0; i < n; i++) begin int a[40]; #1; a[39] += i + 1; a[0] += 1; $display("%0d %0d %0t", a[39], a[0], $time); end endtask
  initial t(3);
  initial #1 t(2);
endmodule"#,
            &["1 1 1", "2 1 2", "1 1 2", "3 1 3", "2 1 3"],
        ),
        (
            "a dynamic array in a do .. while, whose text stands twice",
            r#"module top;
  function automatic int h(int n);
    int i, s; i = 0; s = 0;
    do begin int v []; string w; i = i + 1; if (n % 2 == 1) begin v = new[n]; w = "ab"; end n++; s = s * 100 + v.size() * 10 + w.len(); end while (i < 3);
    return s;
  endfunction
  initial $display("%0d", h(3));
endmodule"#,
            &["320052"],
        ),
        (
            "a string that a method of its own writes",
            r#"module top;
  function automatic void f(int n);
    for (int i = 0; i < n; i++) begin string s; if (i == 0) s.itoa(75); $display("%0d", s.len()); end
  endfunction
  initial f(3);
endmodule"#,
            &["2", "0", "0"],
        ),
        (
            "ranges that do not end at 0, written in part",
            r#"module top;
  typedef bit [5:2] t52;
  typedef struct packed { bit [3:0] a; bit [3:0] b; } st;
  function automatic void f();
    for (int i = 0; i < 3; i++) begin
      t52 v; bit [2:5] u; bit [0:3] z; bit [7:0][1:0] m; bit [1:0][7:0] q; st s; bit [-1:-4] n;
      v[3:2] = 3; v[1:0] = 3; if (i == 0) v[5] = 1;
      u[2:3] = 3; if (i == 0) u[5] = 1;
      z[0:1] = 3; z[2:3] = 0; if (i == 0) z[3] = 1;
      m[0] = 1; m[1] = 1; if (i == 0) m[5] = 3;
      q[0][3:0] = 1; q[1] = 1; if (i == 0) q[0][7:4] = 3;
      s.a = 1; if (i == 0) s.b = 3;
      n[-2] = 1; if (i == 0) n[-4] = 1;
      $display("%b %b %b %h %h %h %b", v, u, z, m, q, s, n);
    end
  endfunction
  initial f();
endmodule"#,
            &[
                "1011 1101 1101 0c05 0131 13 0101",
                "0011 1100 1100 0005 0101 10 0100",
                "0011 1100 1100 0005 0101 10 0100",
            ],
        ),
    ]);
}

/// Module, package, interface, generate block, compilation unit, class; at run time as in a constant call.
#[test]
fn every_scope() {
    check(&[
        (
            "package",
            r#"package pk;
  function automatic int f(int n); f = 0; for (int i = 0; i < n; i++) begin int c; c += i + 1; f = f * 10 + c; end endfunction
  task automatic t(int n); for (int i = 0; i < n; i++) begin string s; s = {s, "a"}; $display("%s", s); end endtask
endpackage
module top; import pk::*;
  int v = 4;
  initial begin $display("%0d %0d", f(v), pk::f(v)); t(2); end
endmodule"#,
            &["1234 1234", "a", "a"],
        ),
        (
            "interface",
            r#"interface ifc;
  function automatic int f(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1; f = f * 10 + c; end endfunction
  task automatic t(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1; $display("%0d", c); end endtask
endinterface
module top;
  ifc x();
  initial begin $display("%0d", x.f(3)); x.t(2); end
endmodule"#,
            &["123", "1", "2"],
        ),
        (
            "constant call and run time",
            r#"module top;
  function automatic int f(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1; f = f * 10 + c; end endfunction
  localparam int P = f(4);
  int v = 4;
  initial $display("%0d %0d", P, f(v));
endmodule"#,
            &["1234 1234"],
        ),
        (
            "generate block",
            r#"module top;
  for (genvar g = 0; g < 2; g++) begin : gg
    function automatic int f(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1 + g; f = f * 10 + c; end endfunction
    initial #g $display("%0d", f(3));
  end
endmodule"#,
            &["123", "234"],
        ),
        (
            "void function",
            r#"module top;
  function automatic void f(int n, output int r); r = 0; for (int i = 0; i < n; i++) begin int c; c += i + 1; r = r * 10 + c; end endfunction
  int z;
  initial begin f(3, z); $display("%0d", z); end
endmodule"#,
            &["123"],
        ),
        (
            "compilation unit",
            r#"function automatic int f(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1; f = f * 10 + c; end endfunction
module top; int v = 3; initial $display("%0d", f(v)); endmodule"#,
            &["123"],
        ),
        (
            "a static task called from an automatic one",
            r#"module top;
  task s(int n); for (int i = 0; i < n; i++) begin automatic int c; c += i + 1; $display("s %0d", c); end endtask
  task automatic a(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1; $display("a %0d", c); s(n); end endtask
  initial begin a(2); end
endmodule"#,
            &["a 1", "s 1", "s 2", "a 2", "s 1", "s 2"],
        ),
        (
            "class method",
            r#"module top;
  class c;
    function int f(int n); int i; int s; i = 0; s = 0;
      while (i < n) begin int t; t = t + i + 1; s = s + t; i = i + 1; end return s; endfunction
  endclass
  c o; initial begin o = new; $display("R=%0d", o.f(4)); end
endmodule"#,
            &["R=10"],
        ),
        (
            "class method left by a disable",
            r#"module top;
  class C; function int f(int n); f = 0; for (int i = 0; i < n; i++) begin int c; begin : w if (i == 1) disable w; c = i + 5; end f = f * 10 + c; end endfunction endclass
  C h;
  initial begin h = new; $display("%0d", h.f(3)); end
endmodule"#,
            &["507"],
        ),
        (
            "a property has the name",
            r#"module top;
  class c; int t = 50;
    function int f(int n); int s; s = 0;
      for (int i = 0; i < n; i++) begin int t; t = t + i + 1; s = s + t; end return s * 100 + t; endfunction
  endclass
  c o; initial begin o = new; $display("R=%0d", o.f(4)); $display("%0d", o.t); end
endmodule"#,
            &["R=1050", "50"],
        ),
        (
            "a variable of the package function has the name",
            r#"package pk;
  function automatic int f(int n); int t; t = 100; for (int i = 0; i < n; i++) begin int t; t += i + 1; f = f * 10 + t; end f = f * 1000 + t; endfunction
endpackage
module top; int v = 3;
  initial $display("%0d", pk::f(v)); endmodule"#,
            &["123100"],
        ),
        (
            "an `automatic` variable of a static function, past slot 64",
            r#"module top;
  function int f(int n);
    int a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,b0,b1,b2,b3,b4,b5,b6,b7,b8,b9,c0,c1,c2,c3,c4,c5,c6,c7,c8,c9,d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,e0,e1,e2,e3,e4,e5,e6,e7,e8,e9,f0,f1,f2,f3,f4,f5,f6,f7,f8,f9,g0,g1,g2,g3,g4,g5;
    int r; r = 0;
    for (int i = 0; i < n; i++) begin automatic int k; k += 2; r = r * 10 + k; end return r;
  endfunction
  int v = 3;
  initial begin $display("%0d", f(v)); $display("%0d", f(v)); end
endmodule"#,
            &["222", "222"],
        ),
    ]);
}

/// Each call has its own variables: recursion, two processes.
#[test]
fn two_activations() {
    check(&[
        (
            "recursion",
            r#"module top;
  function automatic int f(int n);
    if (n == 0) return 0;
    for (int i = 0; i < 2; i++) begin int c; c += n; f = f * 3 + f_(n - 1) + c; end
  endfunction
  function automatic int f_(int n); return f(n); endfunction
  initial $display("%0d", f(3));
endmodule"#,
            &["108"],
        ),
        (
            "a caller's variable stays while the callee runs",
            r#"module top;
  task automatic t(int n);
    for (int i = 0; i < 2; i++) begin int c; c += n; if (n > 0) t(n - 1); $display("%0d %0d %0d", n, i, c); c += 7; end
  endtask
  initial t(2);
endmodule"#,
            &[
                "0 0 0", "0 1 0", "1 0 1", "0 0 0", "0 1 0", "1 1 1", "2 0 2", "0 0 0", "0 1 0",
                "1 0 1", "0 0 0", "0 1 0", "1 1 1", "2 1 2",
            ],
        ),
        (
            "two calls that wait",
            r#"module top;
  task automatic t(int n);
    for (int i = 0; i < 3; i++) begin int c; c += n; #n; c += i; $display("%0d %0d %0d", n, i, c); end
  endtask
  initial t(5);
  initial #1 t(7);
endmodule"#,
            &["5 0 5", "7 0 7", "5 1 6", "7 1 8", "5 2 7", "7 2 9"],
        ),
        (
            "dynamic arrays in recursion",
            r#"module top;
  task automatic t(int n); for (int i = 0; i < 2; i++) begin int d[]; if (n == 1) begin d = new[3]; t(0); $display("o %0d", d.size()); end else $display("i %0d", d.size()); end endtask
  initial t(1);
endmodule"#,
            &["i 0", "i 0", "o 3", "i 0", "i 0", "o 3"],
        ),
        (
            "strings in two processes",
            r#"module top;
  task automatic t(int n); for (int i = 0; i < 2; i++) begin string s; #n; if (n == 2) s = "two"; #3; $display("%0d '%s' %0t", n, s, $time); s = {s, "z"}; end endtask
  initial t(2);
  initial t(1);
endmodule"#,
            &["1 '' 4", "2 'two' 5", "1 '' 8", "2 'two' 10"],
        ),
    ]);
}

#[test]
fn written_by_a_call_or_a_process() {
    check(&[
        (
            "inout argument of a static task",
            r#"module top;
  task acc(inout int x); x = x + 1; endtask
  task automatic t; for (int i = 0; i < 3; i++) begin int k; acc(k); acc(k); $display("%0d", k); end endtask
  initial t;
endmodule"#,
            &["2", "2", "2"],
        ),
        (
            "output argument",
            r#"module top;
  task automatic get(output int x, input int d); x = d * 2; endtask
  task automatic t;
    for (int i = 0; i < 3; i++) begin int k; get(k, i); $display("%0d", k); end
  endtask
  initial t;
endmodule"#,
            &["0", "2", "4"],
        ),
        (
            "struct written by members, in part",
            r#"module top;
  typedef struct packed { logic [7:0] a; logic [15:0] b; } p_t;
  typedef struct packed { logic [3:0] a; bit [3:0] b; } q_t;
  task automatic t; for (int i = 0; i < 3; i++) begin p_t p; q_t q; p.a = i; if (i == 0) p.b = 5; else p.b[3:0] = 1; q.a[1:0] = i; $display("%b %b", p, q); q = '1; end endtask
  initial t;
endmodule"#,
            &[
                "000000000000000000000101 xx00xxxx",
                "00000001xxxxxxxxxxxx0001 xx01xxxx",
                "00000010xxxxxxxxxxxx0001 xx10xxxx",
            ],
        ),
        (
            "a fork .. join of the block",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin int a; fork begin #1 a++; end begin #2 $display("%0d", a); end join end
  endtask
  initial t;
endmodule"#,
            &["1", "1", "1"],
        ),
        (
            "an assertion in the body of a repeat",
            r#"module top;
  bit clk; always #5 clk = ~clk;
  task automatic a; repeat (2) begin int k; k++; $display("%0d", k); assert property (@(posedge clk) 1) else $display("x"); @(posedge clk); end endtask
  initial begin a; $finish; end
endmodule"#,
            &["1", "1"],
        ),
        (
            "a delayed assignment in the body",
            r#"module top;
  int g;
  task automatic t(int n);
    for (int i = 0; i < n; i++) begin int k; k++; g <= #3 k; g = #1 k + 1; $display("%0d %0t", g, $time); end
    #5 $display("%0d", g);
  endtask
  initial t(3);
endmodule"#,
            &["2 1", "2 2", "2 3", "1"],
        ),
        (
            "the `iff` of an event reads it",
            r#"module top; bit clk; int n;
  always #1 clk = !clk;
  task automatic t;
    for (int i = 0; i < 3; i++) begin int k; @(posedge clk iff k == 0); k = i + 1; n++; $display("%0d %0t", k, $time); end
  endtask
  initial t;
  initial #9 begin $display("n %0d", n); $finish; end
endmodule"#,
            &["1 1", "2 3", "3 5", "n 3"],
        ),
        (
            "inout argument of an automatic task",
            r#"module top;
  task automatic add(inout int x, input int d); x = x + d; endtask
  task automatic t; for (int i = 0; i < 3; i++) begin int k; add(k, i + 1); $display("%0d", k); end endtask
  initial t;
endmodule"#,
            &["1", "2", "3"],
        ),
    ]);
}

/// Static routines and processes keep (6.21, 13.3.1); right before and after.
#[test]
fn what_keeps_its_value() {
    check(&[
        (
            "static function",
            r#"module top;
  function int f(int n); int r; r = 0; for (int i = 0; i < n; i++) begin int c; c += i + 1; r = r * 10 + c; end return r; endfunction
  int v = 3;
  initial begin $display("%0d", f(v)); $display("%0d", f(v)); end
endmodule"#,
            &["136", "802"],
        ),
        (
            "static task",
            r#"module top;
  task t(int n); for (int i = 0; i < n; i++) begin int c; c += i + 1; $display("%0d", c); end endtask
  initial begin t(3); t(2); end
endmodule"#,
            &["1", "3", "6", "7", "9"],
        ),
        (
            "a process's block",
            r#"module top;
  initial for (int i = 0; i < 3; i++) begin int c; c++; $display("%0d", c); end
endmodule"#,
            &["1", "2", "3"],
        ),
        (
            "never written",
            r#"module top;
  function automatic int f(int n); for (int i = 0; i < n; i++) begin int t; f = f * 10 + t; end endfunction
  int v = 3;
  initial $display("%0d", f(v));
endmodule"#,
            &["0"],
        ),
    ]);
}

/// A process that outlives its turn reads the variable: there is one for all turns, and no write may come between; right before and after.
#[test]
fn a_process_of_an_entry_before() {
    check(&[
        (
            "an arm of the first turn",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int k; if (i == 0) k = 5;
      if (i == 0) fork begin #1 $display("arm %0d", k); end join_none
    end
    #5;
  endtask
  initial t;
endmodule"#,
            &["arm 5"],
        ),
        (
            "the arms end before the next turn",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int k;
      fork begin #2 $display("arm %0d %0t", k, $time); end join_none
      k = i + 10;
      #3;
    end
  endtask
  initial t;
endmodule"#,
            &["arm 10 2", "arm 11 5", "arm 12 8"],
        ),
        (
            "arms that overlap, one value",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int k;
      fork begin #2 $display("arm %0d %0t", k, $time); end join_none
      k = 10;
      #1;
    end
    #5;
  endtask
  initial t;
endmodule"#,
            &["arm 10 2", "arm 10 3", "arm 10 4"],
        ),
        (
            "arms that overlap, the last turn waits",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 2; i++) begin
      int k;
      fork begin #2 $display("arm %0d %0t", k, $time); end join_none
      if (i == 1) #2;
      k = 10;
      #1;
    end
    #5;
  endtask
  initial t;
endmodule"#,
            &["arm 10 2", "arm 10 3"],
        ),
        (
            "beside it a variable no arm names",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin int a, b; a++; b++; $display("%0d", a == b); fork begin #9; if (a < 0) $display("never"); end join_none end
  endtask
  initial t;
endmodule"#,
            &["1", "1", "1"],
        ),
        (
            "a block of an arm, the arms overlap",
            r#"module top; bit c = 1;
  task automatic t;
    for (int i = 0; i < 2; i++) begin
      fork begin int k; #3 if (c) k = 5; #2 $display("%0d %0t", k, $time); end join_none
      #4;
    end
    #9;
  endtask
  initial t;
endmodule"#,
            &["5 5", "5 9"],
        ),
        (
            "two variables of the name share a slot, and the second elaboration does not stand",
            r#"package pk;
  function automatic int f(int n);
    f = 0;
    for (int i = 0; i < 2; i++) begin
      int t; if (n > 0) t = 7;
      for (int j = 0; j < 2; j++) begin int t; if (n < 0) t = 1; if (n < 0) f = t; end
      f = f * 10 + t;
    end
  endfunction
  function automatic int k1(int n); int t; t = 5; for (int i = 0; i < 3; i++) begin int t = t + 1; k1 = t; end k1 = k1 + t; endfunction
endpackage
module top; int v = 3; initial begin $display("%0d", pk::f(v)); v = pk::k1(v); end endmodule"#,
            &["77"],
        ),
        (
            "the arm names one that is written first, its neighbour adds up",
            r#"module top;
  int last;
  task automatic t(int n);
    for (int i = 0; i < n; i++) begin
      int u, w; u++; w = i; last = u;
      if (i == 0) fork begin #15 $display("%0d", w - last); end join_none
      #10;
    end
    #20;
  endtask
  initial begin t(2); $finish; end
endmodule"#,
            &["-1"],
        ),
        (
            "the same without a variable of the module",
            r#"module top;
  task automatic t(int n);
    int total; total = 0;
    for (int i = 0; i < n; i++) begin
      int cnt, id; cnt++; id = i; total = cnt;
      if (i == 0) fork begin #15 if (id == total - 1) $display("ok"); else $display("BAD"); end join_none
      #10;
    end
    #20;
  endtask
  initial begin t(2); $finish; end
endmodule"#,
            &["ok"],
        ),
    ]);
}

/// What a frame can not write gets no write: an array of packed arrays or of reals (no statement writes one,
/// so it holds its default), a variable in an arm of a static task. Right before and after.
#[test]
fn what_a_frame_can_not_write() {
    check(&[
        (
            "an array of packed arrays",
            r#"module top;
  function automatic int id(int n);
    return n;
  endfunction
  function automatic int f();
    int s = 0;
    for (int i = 0; i < 3; i++) begin
      logic [1:0][3:0] a[2];
      s += id($size(a));
    end
    return s;
  endfunction
  initial $display("R=%0d", f());
endmodule"#,
            &["R=6"],
        ),
        (
            "an array of reals",
            r#"package pk;
  localparam int K = 5;
endpackage
module top;
  function automatic int f();
    int s = 0;
    for (int i = 0; i < 3; i++) begin
      real a[2];
      int y = pk::K;
      s += y;
    end
    return s;
  endfunction
  initial $display("R=%0d", f());
endmodule"#,
            &["R=15"],
        ),
        (
            "an arm of a static task",
            r#"module top;
  int out;
  function automatic int id(int n);
    return n;
  endfunction
  task t(input int a[2]);
    fork
      repeat (2) begin
        automatic int x;
        #1;
        out += id($bits(x));
      end
    join
  endtask
  int arr[2];
  initial begin
    out = 0;
    t(arr);
    $display("R=%0d", out);
  end
endmodule"#,
            &["R=64"],
        ),
    ]);
}

/// Two declarations of a name share a slot, and the routine stays as it is. The output argument below used to
/// be the inner `x`, which is why the program is right: the elaboration that tells the two apart must
/// not be taken then. A method was refused, and is.
#[test]
fn a_slot_that_two_declarations_share() {
    check(&[
        (
            "an output argument writes the inner one",
            r#"module top;
  task automatic set0(output int v);
    v = 0;
  endtask

  task automatic run(input int n, output int r);
    int x;
    r = 0;
    for (int i = 0; i < 3; i++) begin
      set0(.v(x));
      begin
        int x;
        if (i == 0) x = n;
        r = r * 10 + x;
      end
    end
    fork
      int y;
      begin end
    join
    for (int i = 0; i < 2; i++) begin
      begin
        int y;
        if (i == 0) y = 1;
        r = r + y - y;
      end
    end
  endtask

  int r;
  initial begin
    run(6, r);
    $display("R=%0d", r);
  end
endmodule"#,
            &["R=600"],
        ),
        (
            "a process that still runs reads the fork's own one, which has the slot of the loop's block",
            r#"module top;
  int r1, r2;
  task automatic run(input int n);
    for (int i = 0; i < 3; i++) begin
      begin
        int y;
        if (n < 0) y = 1;
        if (n < 0) r2 = y;
      end
      if (i == 0)
        fork
          int y;
          begin
            y = 7;
            #5;
            r1 = y;
          end
        join_none
      #1;
    end
    #5;
  endtask
  initial begin run(3); $display("R=%0d %0d", r1, r2); end
endmodule"#,
            &["R=7 0"],
        ),
        (
            "the same routine in the compilation unit, copied into two modules",
            r#"  task automatic set0(output int v);
    v = 0;
  endtask

  task automatic run(input int n, output int r);
    int x;
    r = 0;
    for (int i = 0; i < 3; i++) begin
      set0(.v(x));
      begin
        int x;
        if (i == 0) x = n;
        r = r * 10 + x;
      end
    end
    fork
      int y;
      begin end
    join
    for (int i = 0; i < 2; i++) begin
      begin
        int y;
        if (i == 0) y = 1;
        r = r + y - y;
      end
    end
  endtask

module sub;
  int r;
  initial begin #1 run(6, r); $display("R=%0d", r); end
endmodule
module other; int q; initial #2 run(6, q); endmodule
module top; sub a(); sub b(); other c(); endmodule"#,
            &["R=600", "R=600"],
        ),
    ]);
    refused(&[
        (
            "nested blocks of a method",
            r#"package pk;
  function automatic int k1(int n); int t; t = 5; for (int i = 0; i < 3; i++) begin int t = t + 1; k1 = t; end k1 = k1 + t; endfunction
endpackage
module top; int kk = 1;
  class c;
    function int f(int n);
      int s; s = 0;
      for (int i = 0; i < n; i++) begin int t; if (i == 0) t = 7; s = s * 10 + t;
        for (int j = 0; j < 2; j++) begin int t; t = j + 3; s = s + t; end end
      return s;
    endfunction
  endclass
  c o; initial begin o = new; $display("R=%0d", o.f(3)); end
  initial #1 kk = pk::k1(kk);
endmodule"#,
        ),
        (
            "nested blocks of a method, both add up",
            r#"package pk;
  function automatic int k1(int n); int t; t = 5; for (int i = 0; i < 3; i++) begin int t = t + 1; k1 = t; end k1 = k1 + t; endfunction
endpackage
module top; int kk = 1;
  class c;
    function int f(int n);
      int s; s = n;
      for (int i = 0; i < 2; i++) begin int x; x = x + 1;
        for (int j = 0; j < 2; j++) begin int x; x = x + 10; s = s + x; end
        s = s + 100 * x; end
      return s;
    endfunction
  endclass
  c o; initial begin o = new; $display("R=%0d", o.f(0)); end
  initial #1 kk = pk::k1(kk);
endmodule"#,
        ),
        (
            "a block of a method hides its input, and another keeps a value",
            r#"module top;
  task show(input [8:1] v); $display("show %0d", v[1]); endtask
  class c;
    function int f(input int t);
      int s; s = 0;
      for (int i = 0; i < 2; i++) begin int u; if (i == 0) u = 8; s = s * 10 + u; end
      begin int t; t = 100; end
      return s * 1000 + t;
    endfunction
  endclass
  c h;
  initial begin show(1); h = new; $display("R=%0d", h.f(1)); end
endmodule"#,
        ),
    ]);
}

/// An inner variable that writes the outer one of its name is an older defect. It is cured where the design
/// can be elaborated again with other names ; where it can not, a value that is kept can agree with the wrong
/// one, and the routine stays as it is. Right before and after.
#[test]
fn beside_an_inner_variable_that_writes_the_outer_one() {
    check(&[
        (
            "a package function beside a task in doubt",
            r#"package pk;
  function automatic int f(input int n);
    int t, s; t = 0; s = 1;
    for (int i = 0; i < 3; i++) begin
      int w;
      if (i == 0) w = n;
      begin int t; t = n; if (i > 5) s = t; end
      s = s * 10 + (i > 0 && w != t);
    end
    return s;
  endfunction
endpackage
module top;
  task show(input [8:1] v); $display("show %0d", v[1]); endtask
  int r = 7;
  initial begin show(1); r = pk::f(r); $display("R=%0d", r); end
endmodule"#,
            &["show 1", "R=1000"],
        ),
        (
            "a method of which only one variable gets a new name",
            r#"module top;
  class c;
    int t;
    function int f(input int w);
      int s; s = 1;
      for (int i = 0; i < 3; i++) begin
        automatic int w; int t;
        if (i == 0) begin w = 7; t = 7; end
        s = s * 10 + w - t;
      end
      return s;
    endfunction
  endclass
  c h;
  initial begin h = new; $display("R=%0d", h.f(1)); end
endmodule"#,
            &["R=1000"],
        ),
        (
            "an inner variable that writes the outer one, beside a slot that two declarations share",
            r#"module top;
  task automatic add(input int v, inout int t);
    t = t + v;
  endtask

  task automatic set50(output int v);
    v = 50;
  endtask

  task automatic run(input int n, output int r);
    int x;
    r = 0;
    set50(.v(x));
    for (int i = 0; i < 3; i++) begin
      begin
        int x;
        x = n + i;
        r = r + x;
      end
      add(.v(x), .t(r));
    end
    fork
      int y;
      begin end
    join
    for (int i = 0; i < 2; i++) begin
      begin
        int y;
        if (i == 0) y = 1;
        r = r + y - y;
      end
    end
  endtask

  int r;
  initial begin
    run(6, r);
    $display("R=%0d", r);
  end
endmodule"#,
            &["R=171"],
        ),
    ]);
}

/// One routine has an inner variable that writes the outer one, so the design is elaborated a second time with
/// names of their own ; a variable of a loop's block starts anew there as well.
#[test]
fn where_the_design_is_elaborated_twice() {
    check(&[
        (
            "a function whose result has another range, beside such a routine",
            r#"package pk;
  function automatic int leak(int n);
    int s;
    s = 0;
    for (int i = 0; i < n; i++) begin
      int x;
      begin
        int x;
        x = i + 10;
        s += x;
      end
      s = s * 3 + x;
      x = 7;
    end
    return s;
  endfunction
  function automatic [1:8] sum(int n);
    sum = n;
    for (int i = 0; i < n; i++) begin
      bit [7:0] q;
      q += i;
      sum = sum + q;
    end
  endfunction
endpackage
module top;
  int unused;
  initial begin
    unused = pk::leak(3);
    $display("R=%0d", pk::sum(4));
  end
endmodule"#,
            &["R=10"],
        ),
        (
            "a static function with an `automatic` variable that has the name of its own",
            r#"package pk;
  function int f(int n); int t; int r; r = 0; t = 100; for (int i = 0; i < n; i++) begin automatic int t; t += i + 1; r = r * 10 + t; end return r * 1000 + t; endfunction
endpackage
module top; int v = 3;
  initial begin $display("%0d", pk::f(v)); $display("%0d", pk::f(v)); end endmodule"#,
            &["123100", "123100"],
        ),
        (
            "an automatic task that waits, with the name of a variable of its package",
            r#"package pk;
  int x = 50;
  task automatic t(int id, int n); for (int i = 0; i < n; i++) begin int x; x = x + id; #1 x = x + 1; $display("%0d %0d %0t", id, x, $time); end x = x + 1; endtask
endpackage
module top; import pk::*; initial begin fork t(10, 2); begin #5 t(20, 2); end join $display("%0d", pk::x); end endmodule"#,
            &["10 11 1", "10 11 2", "20 21 6", "20 21 7", "52"],
        ),
    ]);
}

/// The arms of a `fork .. join` have ended when control goes on, so what one of them writes for certain
/// needs no default ; what one may not write, or reads, or another one reads, does.
#[test]
fn arms_of_a_join() {
    check(&[
        (
            "an arm that a disable ends before its write",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int x;
      fork
        begin : w if (i > 0) disable w; x = 5; end
      join
      $display("%0d %0d", i, x);
    end
  endtask
  initial t;
endmodule"#,
            &["0 5", "1 0", "2 0"],
        ),
        (
            "a write under a condition",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int x, y;
      fork
        begin if (i == 0) x = 5; end
        begin #1 y = i; end
      join
      $display("%0d %0d %0d", i, x, y);
    end
  endtask
  initial t;
endmodule"#,
            &["0 5 0", "1 0 1", "2 0 2"],
        ),
        (
            "other arms read it",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int x;
      fork
        begin #2; if (i == 0) x = 9; end
        begin #1 $display("a %0d", x); end
        begin #3 $display("b %0d", x); end
      join
    end
  endtask
  initial t;
endmodule"#,
            &["a 0", "b 9", "a 0", "b 0", "a 0", "b 0"],
        ),
        (
            "a declaration of the fork reads it",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int x;
      fork
        int y = x + 1;
        begin #1 x = 5; $display("%0d %0d", i, y); end
      join
    end
  endtask
  initial t;
endmodule"#,
            &["0 1", "1 1", "2 1"],
        ),
        (
            "each arm writes a part",
            r#"module top;
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      bit [7:0] x;
      fork
        if (i == 0) x[3:0] = 4'hf;
        x[7:4] = i;
      join
      $display("%0d %h", i, x);
    end
  endtask
  initial t;
endmodule"#,
            &["0 0f", "1 10", "2 20"],
        ),
        (
            "arms that call a task which waits",
            r#"module top;
  task automatic get(input int i, output int v); #1 v = i + 1; endtask
  task automatic io(input int i, inout int v); #1 if (i == 0) v = 9; endtask
  task automatic t;
    for (int i = 0; i < 3; i++) begin
      int x, y, z;
      fork get(i, x); io(i, y); begin get(i, z); if (i == 1) z++; end join
      $display("%0d %0d %0d", x, y, z);
    end
  endtask
  initial t;
endmodule"#,
            &["1 9 1", "2 0 3", "3 0 3"],
        ),
    ]);
}
