//! A `foreach` loop whose index is named `st`, or `st0`, `st1`, .. over several indices, runs as
//! it does with any other index name (IEEE 1800-2017 §12.7.3).
//!
//! Expected values are what verilator 5.054 prints, and iverilog 13.0 where it takes the text.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// `(what, source, what is printed)`.
type Shape = (&'static str, &'static str, &'static [&'static str]);

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A fresh directory holding `src` as `t.sv`.
fn dir(src: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_fein_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    d
}

/// Runs `vita args..` in `d`, for at most 20 s: a loop may not end. It must exit with code 0.
/// Returns what it prints, without the `simulation ended` line.
fn run(what: &str, d: &Path, args: &[&str]) -> Vec<String> {
    let file = |f: &str| std::fs::File::create(d.join(f)).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(args)
        .current_dir(d)
        .stdin(Stdio::null())
        .stdout(file("out"))
        .stderr(file("err"))
        .spawn()
        .expect("run vita");
    let end = Instant::now() + Duration::from_secs(20);
    let code = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s.code();
        }
        // A loop that prints and does not end is stopped before it fills the disk.
        let printed = std::fs::metadata(d.join("out")).unwrap().len();
        if Instant::now() > end || printed > 1 << 20 {
            child.kill().unwrap();
            child.wait().unwrap();
            let _ = std::fs::remove_dir_all(d);
            panic!("{what}, {args:?}: did not end");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let read = |f: &str| std::fs::read_to_string(d.join(f)).unwrap();
    assert_eq!(
        code,
        Some(0),
        "{what}, {args:?}: {}{}",
        read("out"),
        read("err")
    );
    (read("out").lines())
        .filter(|l| !l.starts_with("simulation ended"))
        .map(String::from)
        .collect()
}

fn check(shapes: &[Shape]) {
    for (what, src, want) in shapes {
        let d = dir(src);
        assert_eq!(run(what, &d, &["t.sv"]), *want, "{what}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// An index named `st` in a function or a task.
const ROUTINES: &[Shape] = &[
    (
        "two automatic tasks over a counter for each state",
        r#"// an everyday form: a counter for each state of a machine, cleared and printed in a task
module top; typedef enum {IDLE, RUN, DONE} st_t; int hits [3];
  task automatic clear(); foreach (hits[st]) hits[st] = 0; endtask
  task automatic show(); foreach (hits[st]) $display("state %0d: %0d", st, hits[st]); endtask
  initial begin hits[0] = 3; hits[1] = 5; hits[2] = 7; #1 show(); clear(); show(); end
endmodule
"#,
        &[
            "state 0: 3",
            "state 1: 5",
            "state 2: 7",
            "state 0: 0",
            "state 1: 0",
            "state 2: 0",
        ],
    ),
    (
        "a static and an automatic function",
        r#"module top; int a [4] = '{1,2,3,4};
  function int sum(); sum = 0; foreach (a[st]) sum += a[st]; endfunction
  function automatic int sum2(); sum2 = 0; foreach (a[st]) sum2 += a[st]; endfunction
  initial begin #1; $display("%0d %0d", sum(), sum2()); end
endmodule
"#,
        &["10 10"],
    ),
    (
        "an automatic function that reads the index",
        r#"module top; int a[3] = '{4,5,6}; function automatic int f(); int n; n = 0; foreach (a[st]) begin n += a[st] + 100*st; if (n > 5000) return -9; end return n; endfunction initial begin #1; $display("n=%0d", f()); end endmodule
"#,
        &["n=315"],
    ),
    (
        "an automatic task with a delay in the body",
        r#"module top; int a[3] = '{4,5,6}; task automatic f(); int n; n = 0; foreach (a[st]) begin n++; if (n > 9) return; #1 $display("%0d %0d", st, a[st]); end endtask initial begin #1; f(); end endmodule
"#,
        &["0 4", "1 5", "2 6"],
    ),
    (
        "static and automatic functions and tasks",
        r#"module top; int a[4] = '{1,2,3,4}; int r;
  function int fs(int k); fs = k; foreach (a[st]) fs += a[st] * st; endfunction
  function automatic int fa(int k); int n = k; foreach (a[st]) begin int t; t = a[st] + st; n += t; end return n; endfunction
  function void fv(); foreach (a[st]) r += a[st] * 10; endfunction
  task ts(input int k); foreach (a[st]) r += a[st] * k; endtask
  task automatic ta(input int k); foreach (a[st]) begin #1; r += a[st] + st * k; end endtask
  initial begin #1; $display("%0d %0d", fs(100), fa(1000)); r = 0; fv(); $display("%0d", r); ts(3); $display("%0d", r); ta(2); $display("%0d t=%0t", r, $time); end
endmodule
"#,
        &["120 1016", "100", "130", "152 t=5"],
    ),
    (
        "two calls alive at once, and a recursion",
        r#"module top; int a[3] = '{1,2,3}; int r[2];
  task automatic t(input int id, input int d); foreach (a[st]) begin #(d); r[id] = r[id] * 10 + a[st] + st; end endtask
  function automatic int fr(int n); fr = 0; if (n > 0) foreach (a[st]) fr += fr_in(n) + st; endfunction
  function automatic int fr_in(int n); fr_in = n * a[0]; if (n > 1) begin foreach (a[st]) fr_in += st; fr_in += fr(n - 1); end endfunction
  initial begin fork t(0, 1); t(1, 2); join $display("%0d %0d %0t", r[0], r[1], $time); $display("%0d", fr(3)); end
endmodule
"#,
        &["135 135 6", "129"],
    ),
];

/// An index named `st` in a process.
const PROCESSES: &[Shape] = &[
    (
        "an initial block",
        r#"module top; int a [2] = '{1,2}; initial foreach (a[st]) $display("%0d", a[st]); endmodule
"#,
        &["1", "2"],
    ),
    (
        "always_comb, always_ff, a named block, a generate block, final",
        r#"module top; int a[3] = '{4,5,6}; int s0, s1, s2, s3; logic clk = 0; logic [7:0] q[3];
  int d[3]; always_comb foreach (d[st]) d[st] = a[st] * 2;
  always_ff @(posedge clk) foreach (q[st]) q[st] <= 8'(a[st] + st);
  initial begin : nm foreach (a[st]) s0 += a[st] * (st + 1); end
  generate if (1) begin : g int e[2]; initial begin foreach (e[st]) e[st] = 10 + st; #3 foreach (e[st]) $display("g %0d %0d", st, e[st]); end end endgenerate
  initial begin #1 clk = 1; #1; begin int k; k = 0; foreach (a[st]) begin k += st; s1 += k * a[st]; end end
    #2 foreach (d[st]) $display("d %0d %0d q %0d", st, d[st], q[st]); $display("%0d %0d", s0, s1); end
  final foreach (a[st]) $display("final %0d %0d", st, a[st]);
endmodule
"#,
        &[
            "g 0 10",
            "g 1 11",
            "d 0 8 q 4",
            "d 1 10 q 6",
            "d 2 12 q 8",
            "32 23",
            "final 0 4",
            "final 1 5",
            "final 2 6",
        ],
    ),
    (
        "an interface",
        r#"interface ifc; int a[3]; int r; initial foreach (a[st]) a[st] = st + 1;
  function automatic int sum(); sum = 0; foreach (a[st]) sum = sum * 10 + a[st]; endfunction
endinterface
module top; ifc u(); initial begin #1; $display("%0d", u.sum()); end endmodule
"#,
        &["123"],
    ),
    (
        "two instances",
        r#"module sub #(parameter int K = 1)(output int o); int a[2]; initial begin foreach (a[st]) a[st] = K + st; #1; o = 0; foreach (a[st]) o = o * 10 + a[st]; end endmodule
module top; int x, y; sub #(2) u1(x); sub #(5) u2(y); initial begin #2; $display("%0d %0d", x, y); end endmodule
"#,
        &["23 56"],
    ),
    (
        "an event control, fork arms with delays, if and case",
        r#"module top; int a[3] = '{4,5,6}; event e; int n;
  always @(e) foreach (a[st]) n += a[st] * (st + 1);
  initial begin #1; ->e; #1; ->e; #1; $display("%0d", n); fork begin foreach (a[st]) begin #2; n += st; end end begin foreach (a[st]) begin #3; n += 10 * st; end end join $display("%0d %0t", n, $time);
   if (n > 0) foreach (a[st]) n++; else foreach (a[st]) n--; case (1) 1: foreach (a[st]) n += 2; default: ; endcase $display("%0d", n); end
endmodule
"#,
        &["64", "97 12", "106"],
    ),
    (
        "a label, while, repeat and forever",
        r#"module top; int a[3] = '{4,5,6}; int n;
  initial begin #1; n = 0; lp: foreach (a[st]) n = n * 10 + a[st] - st; $display("%0d", n); end
  initial begin #2; if (n > 0) begin while (n > 440) foreach (a[st]) n -= st; end repeat (2) foreach (a[st]) n += st; forever begin foreach (a[st]) n += a[st]; if (n > 470) break; end $display("%0d", n); end endmodule
"#,
        &["444", "474"],
    ),
];

/// An index named `st` over each kind of array.
const KINDS: &[Shape] = &[
    (
        "dynamic, queue, associative, string and offset ranges",
        r#"module top; int d[]; int q[$]; int m[int]; string s[3] = '{"a","bb","ccc"}; int n[1:3] = '{7,8,9}; int dn[3:1] = '{7,8,9};
  function automatic int f(); f = 0; foreach (d[st]) f = f * 10 + d[st] + st; endfunction
  function automatic int g(); g = 0; foreach (q[st]) g = g * 10 + q[st] + st; endfunction
  function automatic int h(); h = 0; foreach (m[st]) h = h * 10 + m[st] + st; endfunction
  function automatic int k(); k = 0; foreach (n[st]) k = k * 100 + n[st] + st; foreach (dn[st]) k = k * 10 + st; endfunction
  function automatic int l(); l = 0; foreach (s[st]) l = l * 10 + s[st].len() + st; endfunction
  initial begin d = new[3]; d[0] = 1; d[1] = 2; d[2] = 3; q.push_back(4); q.push_back(5); m[1] = 3; m[4] = 2; #1;
    $display("%0d %0d %0d %0d %0d", f(), g(), h(), k(), l());
    foreach (d[st]) $display("d %0d %0d", st, d[st]); foreach (q[st]) $display("q %0d %0d", st, q[st]);
    foreach (m[st]) $display("m %0d %0d", st, m[st]); foreach (s[st]) $display("s %0d %s", st, s[st]); end
endmodule
"#,
        &[
            "135 46 46 81012321 135",
            "d 0 1",
            "d 1 2",
            "d 2 3",
            "q 0 4",
            "q 1 5",
            "m 1 3",
            "m 4 2",
            "s 0 a",
            "s 1 bb",
            "s 2 ccc",
        ],
    ),
    (
        "a package's array",
        r#"package p; int t[3] = '{5,6,7}; int u[2][2] = '{'{1,2},'{3,4}}; int r;
  function int s1(); s1 = 0; foreach (t[st]) s1 = s1 * 10 + t[st] + st; endfunction
  function automatic int s2(); s2 = 0; foreach (t[st]) s2 = s2 * 10 + t[st] + st; endfunction
  task tk(); foreach (t[st]) r = r * 10 + t[st]; endtask
endpackage
module top; import p::*; int r1;
  function automatic int f(); f = 0; foreach (p::t[st]) f = f * 10 + p::t[st] + st; endfunction
  function automatic int g(); g = 0; foreach (p::u[st1,st0]) g = g * 10 + p::u[st1][st0]; endfunction
  initial begin #1; $display("%0d %0d %0d %0d", s1(), s2(), f(), g()); r = 0; tk(); $display("%0d", r); r1 = 0; foreach (p::t[st]) r1 = r1 * 10 + p::t[st] - st; $display("%0d", r1); end
endmodule
"#,
        &["579 579 579 1234", "567", "555"],
    ),
    (
        "an enum-keyed associative array",
        r#"module top; typedef enum {IDLE, RUN, DONE} st_t; int hits[st_t]; int n; string s; int m[bit [3:0]];
  initial begin hits[IDLE] = 3; hits[DONE] = 7; n = 0; #1; foreach (hits[st]) $display("%0d", hits[st]); end
endmodule
"#,
        &["3", "7"],
    ),
    (
        "a queue of records",
        r#"module top; typedef struct { int x; string s; } r_t; r_t q[$]; r_t t;
  function automatic int f(); f = 0; foreach (q[st]) f = f * 10 + q[st].x + st; endfunction
  initial begin t.x = 3; t.s = "a"; q.push_back(t); t.x = 4; q.push_back(t); #1; $display("%0d", f()); end endmodule
"#,
        &["35"],
    ),
    (
        "2-state, real and negative ranges",
        r#"module top; logic [3:0] v[2:0]; byte b[4]; real x[2] = '{1.5, 2.5}; real s; logic g[-1:1];
  function automatic real rs(); rs = 0; foreach (x[st]) rs += x[st] * (st + 1); endfunction
  initial begin foreach (v[st]) v[st] = 4'(st); foreach (b[st]) b[st] = -st; foreach (g[st]) g[st] = st[0]; #1;
   foreach (v[st]) $display("%0d %h", st, v[st]); foreach (b[st]) $display("%0d", b[st]); foreach (g[st]) $display("%0d %b", st, g[st]); $display("%0.2f", rs()); end
endmodule
"#,
        &[
            "2 2", "1 1", "0 0", "0", "-1", "-2", "-3", "-1 1", "0 0", "1 1", "6.50",
        ],
    ),
];

/// Indices named like the status variables of a loop over several indices.
const LEVELS: &[Shape] = &[
    (
        "the second index named st1",
        r#"module top; int a[2][2] = '{'{1,2},'{3,4}}; function automatic int f(); int n; n = 0; foreach (a[i,st1]) begin n += a[i][st1] + 100*st1; if (n > 5000) return -9; end return n; endfunction initial begin #1; $display("n=%0d", f()); end endmodule
"#,
        &["n=210"],
    ),
    (
        "two loops over several indices in one scope, one inside the other",
        r#"module top; int a[2][2] = '{'{1,2},'{3,4}}; int s;
  function automatic int f(); f = 0; foreach (a[i,j]) foreach (a[k,l]) f = f * 2 + a[i][j] * a[k][l] + k; endfunction
  initial begin #1; $display("%0d", f()); foreach (a[i,j]) s += a[i][j]; foreach (a[k,l]) s += k * 10 + l; $display("%0d", s); end
endmodule
"#,
        &["134267", "32"],
    ),
    (
        "st0, st1 and st2 in any order, and a skipped dimension",
        r#"module top; int a[2][3] = '{'{1,2,3},'{4,5,6}}; int b[2][2][2] = '{'{'{1,2},'{3,4}},'{'{5,6},'{7,8}}};
  function automatic int f0(); f0 = 0; foreach (a[st0,st1]) f0 = f0 * 7 + a[st0][st1] + st0 * 2 + st1; endfunction
  function automatic int f1(); f1 = 0; foreach (a[st1,st0]) f1 = f1 * 7 + a[st1][st0] + st1 * 2 + st0; endfunction
  function automatic int f2(); f2 = 0; foreach (b[st0,,st2]) f2 = f2 * 3 + b[st0][1][st2] + st2; endfunction
  function automatic int f3(); f3 = 0; foreach (b[i,st1,st]) f3 = f3 * 3 + b[i][st1][st]; endfunction
  function automatic int f4(); f4 = 0; foreach (b[st0,j,k]) f4 = f4 * 3 + b[st0][j][k]; endfunction
  function int f5(); f5 = 0; foreach (b[st2,st1,st0]) f5 = f5 * 3 + b[st2][st1][st0]; endfunction
  initial begin #1; $display("%0d %0d %0d %0d %0d %0d", f0(), f1(), f2(), f3(), f4(), f5()); foreach (a[st0,st1]) $display("%0d %0d %0d", st0, st1, a[st0][st1]); end
endmodule
"#,
        &[
            "26085 26085 156 4916 4916 4916",
            "0 0 1",
            "0 1 2",
            "0 2 3",
            "1 0 4",
            "1 1 5",
            "1 2 6",
        ],
    ),
];

/// Loops in loops, hidden names and loops left early.
const NESTED: &[Shape] = &[
    (
        "two loops with one index name",
        r#"module top; int a[2] = '{1,2}; int b[3] = '{10,20,30};
  function automatic int f(); f = 0; foreach (a[st]) begin foreach (b[st]) f += b[st] * st; f = f * 2 + a[st]; end endfunction
  function automatic int g(); g = 0; foreach (a[st]) foreach (b[st1]) g = g * 2 + a[st] * b[st1]; endfunction
  function automatic int h(); h = 0; foreach (a[i]) foreach (b[st]) h = h * 2 + a[i] * b[st]; endfunction
  initial begin #1; $display("%0d %0d %0d", f(), g(), h()); foreach (a[st]) begin foreach (b[st]) $display("in %0d", st); $display("out %0d", st); end end
endmodule
"#,
        &[
            "484 1100 1100",
            "in 0",
            "in 1",
            "in 2",
            "out 0",
            "in 0",
            "in 1",
            "in 2",
            "out 1",
        ],
    ),
    (
        "block locals beside the loop",
        r#"module top; int a[3] = '{4,5,6}; int x = 1;
  function automatic int f(int n); int x; x = n; f = 0; foreach (a[st]) begin int x; x = a[st] * 100; f += x + st; end f += x; endfunction
  initial begin #1; $display("%0d %0d", f(7), x); end endmodule
"#,
        &["1510 1"],
    ),
    (
        "continue, break and return",
        r#"module top; int a[6] = '{1,2,3,4,5,6};
  function automatic int f(); f = 0; foreach (a[st]) begin if (st == 1) continue; if (st == 4) break; f = f * 10 + a[st]; end endfunction
  function automatic int g(); foreach (a[st]) if (a[st] > 3) return st; return -1; endfunction
  initial begin #1; $display("%0d %0d", f(), g()); foreach (a[st]) begin if (st == 1) continue; if (st == 4) break; $display("%0d", a[st]); end end
endmodule
"#,
        &["134 3", "1", "3", "4"],
    ),
    (
        "a signal, a formal and a local named st",
        r#"module top; int a[2] = '{1,2}; int st = 77; int r;
  function automatic int f(int st); f = 0; foreach (a[st]) f += a[st] * 10 + st; f = f * 1000 + st; endfunction
  task automatic t(); int st; st = 55; foreach (a[st]) r += a[st]; r += st; endtask
  initial begin #1; $display("%0d", f(9)); r = 0; t(); $display("%0d %0d", r, st); foreach (a[st]) r += st; $display("%0d %0d", r, st); end
endmodule
"#,
        &["31009", "58 77", "59 77"],
    ),
    (
        "a variable of the body that hides the index",
        r#"module top; int a[3] = '{4,5,6};
  function automatic int f(); f = 0; foreach (a[st]) begin int st; st = 5; f = f * 10 + st; end endfunction
  initial begin #1; $display("%0d", f()); foreach (a[st]) begin : q int st; st = a[0] + 1; $display("%0d", st); end end endmodule
"#,
        &["555", "5", "5", "5"],
    ),
];

/// Escaped names, macros, and one statement that stands twice.
const COPIES: &[Shape] = &[
    (
        "escaped index names",
        r#"module top; int a[2] = '{3,4}; int m[2][2] = '{'{1,2},'{3,4}};
  function automatic int f(); f = 0; foreach (a[\st ]) f = f * 10 + a[\st ] + \st ; foreach (a[\0 ]) f = f * 10 + a[\0 ]; foreach (a[\a.b ]) f = f * 10 + a[\a.b ]; foreach (m[\0 ,\1 ]) f = f * 3 + m[\0 ][\1 ]; endfunction
  initial begin #1; $display("%0d", f()); end endmodule
"#,
        &["28628212"],
    ),
    (
        "a loop from a macro used twice",
        r#"`define SUM(A, R) foreach (A[st]) R += A[st];
`define TWO(A, B, R) foreach (A[st]) begin foreach (B[st]) R += B[st]; R = R * 2 + A[st]; end
module top; int a[2] = '{3,4}; int b[2] = '{5,6}; int r;
  function automatic int f(); f = 0; `SUM(a, f) `SUM(b, f) `TWO(a, b, f) endfunction
  initial begin #1; $display("%0d", f()); r = 0; `SUM(a, r) `SUM(b, r) `TWO(a, b, r) $display("%0d", r); end endmodule
"#,
        &["148", "148"],
    ),
    (
        "a loop in a do-while body",
        r#"module top; int a[3] = '{1,2,3};
  function automatic int f(); int k; f = 0; k = 0; do begin foreach (a[st]) f += a[st] + st; k++; end while (k < 2); endfunction
  initial begin #1; $display("%0d", f()); end endmodule
"#,
        &["18"],
    ),
    (
        "a loop in a generate loop",
        r#"module top; int r[3]; for (genvar g = 0; g < 3; g++) begin : gb int a[2]; initial begin foreach (a[st]) a[st] = g * 10 + st; #1; foreach (a[st]) r[g] += a[st]; end end
  initial #2 $display("%0d %0d %0d", r[0], r[1], r[2]); endmodule
"#,
        &["1 21 41"],
    ),
];

/// Names that were right already.
const OTHER_NAMES: &[Shape] = &[
    (
        "other index names, and an array named st",
        r#"module top; int a[2] = '{3,4}; int st[2] = '{5,6}; int m[2][2] = '{'{1,2},'{3,4}};
  function automatic int f(); f = 0; foreach (a[state]) f += a[state] * 2; foreach (a[st_1]) f = f * 10 + a[st_1]; foreach (a[st0]) f = f * 10 + a[st0]; foreach (st[i]) f = f * 10 + st[i]; foreach (m[st,i]) f = f * 3 + m[st][i]; endfunction
  function automatic int g(); g = 0; foreach (a[status]) g = g * 10 + a[status]; foreach (a[stx]) g = g * 10 + stx; foreach (m[st2,i]) g = g * 3 + m[st2][i]; foreach (a[st$]) g = g * 10 + a[st$]; foreach (a[_st]) g = g * 10 + _st; endfunction
  initial begin #1; $display("%0d %0d", f(), g()); foreach (a[state]) $display("%0d", state); end endmodule
"#,
        &["1161819994 -1539573895", "0", "1"],
    ),
    (
        "for and repeat",
        r#"module top; int a[3] = '{3,4,5}; int s;
  function automatic int f(int n); f = 0; for (int st = 0; st < 3; st++) f = f * 10 + a[st]; for (int cnt = 0; cnt < 2; cnt++) repeat (n) f++; endfunction
  initial begin #1; $display("%0d", f(2)); s = 0; for (int st = 0; st < 3; st++) begin repeat (st) s++; end for (int foreach_st = 0; foreach_st < 2; foreach_st++) s++; $display("%0d", s); end endmodule
"#,
        &["349", "5"],
    ),
    (
        "a variable of the design named st",
        r#"module top; int a[3] = '{4,5,6}; logic [1:0] st = 2; int st0 = 9; int r;
  function automatic int f(); f = 0; foreach (a[i]) if (i == int'(st)) f = a[i] + st0; endfunction
  initial begin #1; foreach (a[i]) begin st = 2'(i); r += st * a[i]; end $display("%0d %0d %0d", r, st, f()); end endmodule
"#,
        &["17 2 15"],
    ),
];

/// For the three backends and the staged tools.
const BACKENDS: &[Shape] = &[
    (
        "static and automatic functions and tasks",
        r#"module top; int a[4] = '{1,2,3,4}; int r;
  function int fs(int k); fs = k; foreach (a[st]) fs += a[st] * st; endfunction
  function automatic int fa(int k); int n = k; foreach (a[st]) begin int t; t = a[st] + st; n += t; end return n; endfunction
  function void fv(); foreach (a[st]) r += a[st] * 10; endfunction
  task ts(input int k); foreach (a[st]) r += a[st] * k; endtask
  task automatic ta(input int k); foreach (a[st]) begin #1; r += a[st] + st * k; end endtask
  initial begin #1; $display("%0d %0d", fs(100), fa(1000)); r = 0; fv(); $display("%0d", r); ts(3); $display("%0d", r); ta(2); $display("%0d t=%0t", r, $time); end
endmodule
"#,
        &["120 1016", "100", "130", "152 t=5"],
    ),
    (
        "st0, st1 and st2 in any order, and a skipped dimension",
        r#"module top; int a[2][3] = '{'{1,2,3},'{4,5,6}}; int b[2][2][2] = '{'{'{1,2},'{3,4}},'{'{5,6},'{7,8}}};
  function automatic int f0(); f0 = 0; foreach (a[st0,st1]) f0 = f0 * 7 + a[st0][st1] + st0 * 2 + st1; endfunction
  function automatic int f1(); f1 = 0; foreach (a[st1,st0]) f1 = f1 * 7 + a[st1][st0] + st1 * 2 + st0; endfunction
  function automatic int f2(); f2 = 0; foreach (b[st0,,st2]) f2 = f2 * 3 + b[st0][1][st2] + st2; endfunction
  function automatic int f3(); f3 = 0; foreach (b[i,st1,st]) f3 = f3 * 3 + b[i][st1][st]; endfunction
  function automatic int f4(); f4 = 0; foreach (b[st0,j,k]) f4 = f4 * 3 + b[st0][j][k]; endfunction
  function int f5(); f5 = 0; foreach (b[st2,st1,st0]) f5 = f5 * 3 + b[st2][st1][st0]; endfunction
  initial begin #1; $display("%0d %0d %0d %0d %0d %0d", f0(), f1(), f2(), f3(), f4(), f5()); foreach (a[st0,st1]) $display("%0d %0d %0d", st0, st1, a[st0][st1]); end
endmodule
"#,
        &[
            "26085 26085 156 4916 4916 4916",
            "0 0 1",
            "0 1 2",
            "0 2 3",
            "1 0 4",
            "1 1 5",
            "1 2 6",
        ],
    ),
    (
        "a package's array",
        r#"package p; int t[3] = '{5,6,7}; int u[2][2] = '{'{1,2},'{3,4}}; int r;
  function int s1(); s1 = 0; foreach (t[st]) s1 = s1 * 10 + t[st] + st; endfunction
  function automatic int s2(); s2 = 0; foreach (t[st]) s2 = s2 * 10 + t[st] + st; endfunction
  task tk(); foreach (t[st]) r = r * 10 + t[st]; endtask
endpackage
module top; import p::*; int r1;
  function automatic int f(); f = 0; foreach (p::t[st]) f = f * 10 + p::t[st] + st; endfunction
  function automatic int g(); g = 0; foreach (p::u[st1,st0]) g = g * 10 + p::u[st1][st0]; endfunction
  initial begin #1; $display("%0d %0d %0d %0d", s1(), s2(), f(), g()); r = 0; tk(); $display("%0d", r); r1 = 0; foreach (p::t[st]) r1 = r1 * 10 + p::t[st] - st; $display("%0d", r1); end
endmodule
"#,
        &["579 579 579 1234", "567", "555"],
    ),
];

#[test]
fn an_index_named_st_in_a_routine() {
    check(ROUTINES);
}

#[test]
fn an_index_named_st_in_a_process() {
    check(PROCESSES);
}

#[test]
fn an_index_named_st_over_each_kind_of_array() {
    check(KINDS);
}

#[test]
fn indices_named_like_the_levels() {
    check(LEVELS);
}

#[test]
fn nested_hidden_and_left_early() {
    check(NESTED);
}

#[test]
fn escaped_names_macros_and_copies() {
    check(COPIES);
}

#[test]
fn other_names_stay() {
    check(OTHER_NAMES);
}

#[test]
fn the_three_backends_and_the_staged_tools_agree() {
    for (what, src, want) in BACKENDS {
        let d = dir(src);
        for backend in ["interp", "vm", "native"] {
            let got = run(what, &d, &["--backend", backend, "t.sv"]);
            assert_eq!(got, *want, "{what}, {backend}");
        }
        run(what, &d, &["vcmp", "t.sv", "-o", "t.vu"]);
        run(what, &d, &["velab", "t.vu", "-o", "t.velab"]);
        let got = run(what, &d, &["vrun", "t.velab"]);
        assert_eq!(got, *want, "{what}, staged");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// The index and the status variable of a loop in a process are two variables in the waves too,
/// and neither name holds the white space that separates the words of a `$var` line (§21.7.2).
#[test]
fn the_waves_name_both_variables() {
    let d = dir(
        r#"module top; int a[3] = '{4,5,6}; int s; initial begin $dumpfile("v.vcd"); $dumpvars(0, top); s = 0; foreach (a[st]) begin #1 s += a[st]; end $finish; end endmodule"#,
    );
    run("waves", &d, &["t.sv"]);
    let vcd = std::fs::read_to_string(d.join("v.vcd")).unwrap();
    let vars: Vec<Vec<&str>> = (vcd.lines())
        .filter(|l| l.starts_with("$var "))
        .map(|l| l.split_whitespace().collect())
        .collect();
    for v in &vars {
        assert_eq!(v.len(), 7, "{v:?}");
    }
    let loops: Vec<&str> = (vars.iter().map(|v| v[4]))
        .filter(|n| n.starts_with("__foreach_"))
        .collect();
    assert_eq!(loops.len(), 2, "{vcd}");
    assert_ne!(loops[0], loops[1], "{vcd}");
    let _ = std::fs::remove_dir_all(&d);
}
