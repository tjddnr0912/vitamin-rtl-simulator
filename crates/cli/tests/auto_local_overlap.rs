//! Two calls of one static task that are alive at the same time have two `automatic` locals.
//!
//! IEEE 1800-2017 6.21: each activation has its own. vita lowers a static task into its callers. Where
//! every call of the task stands in a safe place (`elaborate/src/auto_calls.rs`) each calling process and
//! each arm of its fork has nets of its own, started anew at each entry. Every other task that can wait
//! keeps one set, which a further call leaves alone (`static-task-auto-local`): the programs here that
//! are right that way stay right.
//!
//! `want` is what verilator 5.054 prints, and what both it and iverilog 13.0 print for the same task
//! declared `automatic` (iverilog 13.0 refuses the lifetime in a static task ; it aborts on a
//! `join_none` in an automatic one, so that shape has verilator alone).
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// `(what, source, what is printed)`.
type Shape = (&'static str, &'static str, &'static [&'static str]);

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run(src: &str, flags: &[&str]) -> (Vec<String>, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_alo_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(flags)
        .arg("t.sv")
        .current_dir(&d)
        .output()
        .expect("run vita");
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(out.status.success(), "{src}: {err}");
    let vcd = std::fs::read_to_string(d.join("w.vcd")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&d);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let lines = (text.lines())
        .filter(|l| !l.starts_with("simulation ") && !l.starts_with("errors="))
        .map(String::from)
        .collect();
    (lines, vcd)
}

fn check(shapes: &[Shape]) {
    for (what, src, want) in shapes {
        for backend in ["native", "interp"] {
            let (got, _) = run(src, &["--backend", backend]);
            assert_eq!(got, *want, "{what}, {backend}");
        }
    }
}

/// A call that counts until a second one stops it.
const CTL: &str = "logic clk = 0; always #5 clk = ~clk; logic done = 0; initial #200 $finish;
 task ctl(input bit start); automatic int cyc;
  if (start) begin while (!done) begin @(posedge clk); cyc++; end $display(\"%0d\", cyc); end else done = 1;
 endtask";

fn stop(what: &str, calls: &str) {
    let src = format!("module top; {CTL}\n {calls}\nendmodule");
    for backend in ["native", "interp"] {
        let (got, _) = run(&src, &["--backend", backend]);
        assert_eq!(got, ["5"], "{what}, {backend}");
    }
}

#[test]
fn a_call_that_stops_another_leaves_its_count_alone() {
    stop("two processes", "initial ctl(1); initial #42 ctl(0);");
    stop("two arms", "initial fork ctl(1); #42 ctl(0); join");
    stop(
        "two arms that are blocks",
        "initial fork begin ctl(1); end begin #42; ctl(0); end join",
    );
    stop(
        "through another static task",
        "task mid(input bit s); ctl(s); endtask initial mid(1); initial #42 mid(0);",
    );
}

/// One lowered call that is alive twice: the second activation must not start the first one's count anew.
#[test]
fn a_place_that_is_not_safe() {
    let go = "initial begin st = 1; ->go; #42 st = 0; ->go; end";
    stop(
        "the arm of a join_none",
        &format!("event go; bit st; always @(go) fork ctl(st); join_none {go}"),
    );
    stop(
        "a block in it",
        &format!("event go; bit st; always @(go) fork #1; begin ctl(st); end join_none {go}"),
    );
    stop(
        "the arm of a join_any",
        "initial for (int i = 0; i < 2; i++) begin fork ctl(i == 0); #1; join_any #41; end",
    );
    stop(
        "the arm of a join_none and its process",
        "initial begin fork ctl(1); join_none #42 ctl(0); end",
    );
    stop(
        "a join_none of a void function",
        "function void f(input bit s); fork ctl(s); join_none endfunction initial begin f(1); #42 f(0); end",
    );
    stop(
        "an automatic task",
        "task automatic w(input bit s, input int d); #d ctl(s); endtask initial w(1, 0); initial w(0, 42);",
    );
    stop(
        "a static task that an automatic one calls",
        "task mid(input bit s); ctl(s); endtask task automatic w(input bit s, input int d); #d mid(s); endtask
 initial w(1, 0); initial w(0, 42);",
    );
    stop(
        "a static task that is called in the arm of a join_none",
        &format!("task mid(input bit s); ctl(s); endtask event go; bit st; always @(go) fork mid(st); join_none {go}"),
    );
    stop(
        "a static task with an array for a formal, which runs in a frame",
        "task mid(input bit s, input byte q [2]); ctl(s); endtask byte z [2]; initial mid(1, z); initial #42 mid(0, z);",
    );
    stop(
        "the arm of a join_none in a static task that a process calls",
        "task mid(input bit s); fork ctl(s); join_none endtask initial begin mid(1); #42 mid(0); end",
    );
    let far = |call: &str| {
        format!(
            "module m; {CTL}\n task mid(input bit s); ctl(s); endtask\nendmodule
module top; m u(); initial u.{call}(1); initial #42 u.{call}(0); endmodule"
        )
    };
    for call in ["ctl", "mid"] {
        let (got, _) = run(&far(call), &[]);
        assert_eq!(got, ["5"], "a hierarchical call of {call}");
    }
}

#[test]
fn each_process_and_each_arm_counts_for_itself() {
    check(&[
        (
            "two processes, one beside a static local, which they share",
            "module top;
 task t(input int id, input int n); int all = 0; automatic int c = 0; automatic int me = id; repeat (n) begin #10 c++; all++; end $display(\"t%0t %0d %0d %0d\", $time, me, c, all); endtask
 initial t(0, 4);
 initial #5 t(1, 4);
endmodule",
            &["t40 0 4 7", "t45 1 4 8"],
        ),
        (
            "a package's task, three processes, one of which calls twice",
            "package p; task t(input int id, input int n); automatic int k = id, m = n; for (int i = 0; i < m; i++) begin automatic int s = 1; #10 s += k; k = s; end $display(\"%0d\", k); endtask endpackage
module top; import p::*;
 initial begin t(10, 3); t(20, 2); end
 initial #3 t(30, 3);
 initial begin #6 t(40, 4); end
endmodule",
            &["13", "33", "44", "22"],
        ),
        (
            "the arms of a fork",
            "module top;
 task t(input int id, input int n); automatic int k = id; automatic int c; repeat (n) begin #(10 + k) c += k; end $display(\"%0d %0d\", k, c); endtask
 initial fork t(1, 3); #1 t(2, 3); begin #2 t(3, 2); end join
endmodule",
            &["3 6", "1 3", "2 6"],
        ),
        (
            "a callee that waits, two steps down",
            "module top;
 task w(input int d); #d; endtask task v(input int d); w(d); endtask
 task t(input int n); automatic int c = 0; repeat (n) begin v(10); c++; end $display(\"%0d %0t\", c, $time); endtask
 initial t(3);
 initial #5 t(2);
endmodule",
            &["2 25", "3 30"],
        ),
        (
            "a task of the compilation unit",
            "task t(input int n); automatic int c = 0; repeat (n) begin #10 c++; end $display(\"%0t %0d\", $time, c); endtask
module top; initial t(3); initial #5 t(2); endmodule",
            &["25 2", "30 3"],
        ),
        (
            "locals with the names of variables of the module",
            "module top; int c = 100, z = 7;
 task a(input int n); automatic int c; automatic int k = n; while (c < 3) begin #10 c += 1; end $display(\"a%0d %0d\", k, c); endtask
 task b(input int n); automatic int c; automatic int k = n; begin automatic int z; while (z < k) begin #7 z += 1; c += z; end $display(\"b%0d %0d %0d\", k, c, z); end endtask
 initial a(1);
 initial #1 b(2);
 initial #3 a(3);
 initial #4 b(4);
 initial #200 $display(\"%0d %0d\", c, z);
endmodule",
            &["b2 3 2", "a1 3", "b4 10 4", "a3 3", "100 7"],
        ),
    ]);
}

/// What a call leaves behind still uses the locals: the next call leaves them alone.
#[test]
fn something_that_outlives_the_call() {
    check(&[
        (
            "a process of the task's own",
            "module top;
 task t(input bit start); automatic int c = 0; if (start) fork begin repeat (4) #10 c++; $display(\"c %0d\", c); end join_none endtask
 initial begin t(1); end initial #25 t(0);
endmodule",
            &["c 4"],
        ),
        (
            "and a local that its arm declares",
            "module top; bit clk = 0, done = 0; always #5 clk = ~clk;
 task mon(input bit s);
  fork begin automatic int cyc = 0; if (s) begin while (!done) begin @(posedge clk); cyc++; end $display(\"%0t %0d\", $time, cyc); end else done = 1; end join_none
 endtask
 initial begin mon(1); #42 mon(0); #20 $finish; end
endmodule",
            &["45 5"],
        ),
        (
            "an arm that reads the local in the `iff` of an event only",
            "module top; bit clk = 0; always #5 clk = ~clk; initial #60 $finish;
 task t(input bit start); automatic bit en = 0; if (start) begin en = 1; fork begin @(posedge clk iff en); $display(\"%0t ok\", $time); end join_none end endtask
 initial begin #16 t(1); #2 t(0); end
endmodule",
            &["25 ok"],
        ),
        (
            "a process of a task that got the local as an output",
            "module top;
 task b(output int o); o = 7; fork #5 $display(\"b %0d\", o); join_none endtask
 task a(input bit k); automatic int x; if (k) b(x); $display(\"a %0d %0d\", k, k ? x : 0); endtask
 initial begin a(1); #2 a(0); #10 a(1); end
endmodule",
            &["a 1 7", "a 0 0", "b 7", "a 1 7", "b 7"],
        ),
        (
            "a process of a task that got the local as an input",
            "module top; typedef struct { int x; int y; } st;
 task b(input st s); fork #5 $display(\"b %0d %0d\", s.x, s.y); join_none endtask
 task m(input st s); b(s); endtask
 task a(input bit k); automatic st x; if (k) begin x.x = 8; x.y = 9; m(x); end endtask
 initial begin a(1); #2 a(0); end
endmodule",
            &["b 8 9"],
        ),
        (
            "a force",
            "module top; wire [7:0] y;
 task drv(input int n); automatic logic [7:0] k = 0; if (n != 0) begin k = n; force y = k; end endtask
 initial begin #1 drv(5); #1 drv(0); #1 $display(\"%0d\", y); end
endmodule",
            &["5"],
        ),
        (
            "a procedural `assign`, one routine further down",
            "module top; logic [7:0] y;
 task hold(input logic [7:0] v); assign y = v; endtask task h2(input logic [7:0] v); hold(v); endtask
 task drv(input int n); automatic logic [7:0] k = 0; if (n != 0) begin k = n; h2(k); end endtask
 initial begin #1 drv(5); #1 drv(0); #1 $display(\"%0d\", y); end
endmodule",
            &["5"],
        ),
        (
            "a task without a rule that one with its own nets would call",
            "module top;
 task b(input bit s); automatic int c = 0; if (s) fork begin repeat (4) #10 c++; $display(\"c %0d\", c); end join_none endtask
 task a(input bit s, input int n); automatic int k = n; b(s); #1 k++; $display(\"k %0d\", k); endtask
 initial #1 a(0, 6);
 initial begin #3; for (int i = 0; i < 2; i++) begin a(i == 0, 7 + i); #19; end end
endmodule",
            &["k 7", "k 8", "k 9", "c 4"],
        ),
    ]);
}

/// `$strobe` and `$monitor` print at the end of the time step (21.2.2, 21.2.3). No simulator runs these: iverilog 13.0 refuses
/// the lifetime and verilator 5.054 stops with an internal fault. The value is the one the call wrote.
#[test]
fn a_strobe_that_a_second_call_overtakes() {
    check(&[
        (
            "$strobe",
            "module top;
 task a(input bit k); automatic int x = 0; if (k) begin x = 9; $strobe(\"s %0d\", x); end endtask
 initial begin a(1); a(0); end
endmodule",
            &["s 9"],
        ),
        (
            "$monitor",
            "module top;
 task a(input bit k); automatic int x = 0; if (k) begin x = 9; $monitor(\"m %0d\", x); end endtask
 initial begin a(1); a(0); end
endmodule",
            &["m 9"],
        ),
    ]);
}

/// A task that keeps its one set of nets runs the initial values at the first call that is lowered, once
/// for an entry: a program with one call relies on them.
#[test]
fn an_initial_value_at_the_one_call() {
    check(&[
        ("at the top of the body, in a frame", "module top; logic clk = 0; always #5 clk = ~clk; logic done = 0; initial #200 $finish;
 task c(input bit start); automatic bit s = start; automatic int cyc;
  if (s) begin while (!done) begin @(posedge clk); cyc++; end $display(\"%0d\", cyc); end else done = 1;
 endtask
 task automatic w(input bit s, input int d); #d c(s); endtask initial w(1, 0); initial w(0, 42);
endmodule", &["5"]),
        ("in a block of it", "module top; logic clk = 0; always #5 clk = ~clk; logic done = 0; initial #200 $finish;
 task c(input bit start); begin automatic bit s = start; automatic int cyc;
  if (s) begin while (!done) begin @(posedge clk); cyc++; end $display(\"%0d\", cyc); end else done = 1;
 end endtask
 task automatic w(input bit s, input int d); #d c(s); endtask initial w(1, 0); initial w(0, 42);
endmodule", &["5"]),
        (
            "in a block that a second process enters three times",
            "module top;
 task t; #2; begin automatic int k = 7; #5 $display(\"%0t k %0d\", $time, k); end endtask
 initial t;
 initial begin #20; for (int i = 0; i < 3; i++) begin fork t; join_none #1; end end
endmodule",
            &["7 k 7", "27 k 7", "28 k 7", "29 k 7"],
        ),
        (
            "with a method of a queue in it",
            "module top; int q[$] = '{10, 20, 30, 40, 50};
 task t; begin automatic int c = q.pop_front(); fork #1 $display(\"c %0d\", c); join_none end endtask
 initial begin t; #5 $display(\"left %0d\", q.size()); end
endmodule",
            &["c 10", "left 4"],
        ),
        (
            "beside a process of an earlier call",
            "module top;
 task t(input bit start); automatic bit m = start; fork if (m) begin #20 $display(\"go %0t\", $time); end join_none endtask
 initial for (int i = 0; i < 3; i++) begin t(i != 1); #(i == 0 ? 5 : 30); end
endmodule",
            &["go 20", "go 55"],
        ),
    ]);
}

#[test]
fn no_further_names() {
    let task = |wait: &str| {
        format!(
            "module top; int q;
 task t(input int n); automatic int c = 0; while (c < n) begin {wait} c++; end q = c; endtask
 initial begin $dumpfile(\"w.vcd\"); $dumpvars(0, top); fork t(2); #1 t(1); join #30 t(2); end
 initial #7 t(3);
endmodule"
        )
    };
    let names = |src: &str| {
        let (_, vcd) = run(src, &[]);
        let mut v: Vec<String> = (vcd.lines())
            .filter(|l| l.starts_with("$var"))
            .map(|l| l.split_whitespace().nth(4).unwrap_or("").to_string())
            .collect();
        v.sort();
        v
    };
    let (fixed, waits) = (names(&task("")), names(&task("#2")));
    assert!(!fixed.is_empty(), "no wave");
    assert!(!waits.iter().any(|n| n.contains("ia_tmp")), "{waits:?}");
    // A task that cannot wait is never alive twice: one local. One that can has a set for the process, for
    // each arm and for the second process.
    let count = |v: &[String]| v.iter().filter(|n| n.as_str() == "c").count();
    assert_eq!(count(&waits), count(&fixed) + 3, "{fixed:?} {waits:?}");
}

/// A large array is not written at an entry. What one process wrote is what the next one reads, in one set of
/// nets: `t(0)` clears the array, and the last call of the other process reads the cleared element.
#[test]
fn a_large_array_of_a_task_that_waits() {
    for size in ["[0:16]", "[17]", "[0:N]", "[0:2][0:5]"] {
        let last = if size.contains("][") { "[0][3]" } else { "[3]" };
        let clear = match size.contains("][") {
            true => "foreach (m[i, j]) m[i][j] = 0;",
            false => "foreach (m[i]) m[i] = 0;",
        };
        let src = format!(
            "module top; localparam int N = 16;
 task t(input int id, input int v); automatic int m {size}; if (id == 0) {clear}
  #1; if (v != 0) m{last} = v; $display(\"%0t %0d %0d\", $time, id, m{last}); endtask
 initial #10 t(0, 0);
 initial begin t(1, 5); #19 t(1, 0); end
endmodule"
        );
        for backend in ["native", "interp"] {
            let (got, _) = run(&src, &["--backend", backend]);
            assert_eq!(got, ["1 1 5", "11 0 0", "21 1 0"], "{size}, {backend}");
        }
    }
}

/// A write of a large array is a statement for each element: the initial value stands in the program once, not
/// at each call, and the default of the type nowhere.
#[test]
fn a_large_array_costs_nothing_at_each_call() {
    let size = |calls: usize, init: &str| {
        let d = std::env::temp_dir().join(format!(
            "vita_alo_big_{}_{calls}_{}",
            std::process::id(),
            init.len()
        ));
        std::fs::create_dir_all(&d).unwrap();
        let src = format!(
            "module top; int sum; task t(input int n); automatic int m [0:999]{init}; sum += m[n]; endtask
 initial begin {} $display(\"%0d\", sum); end
endmodule",
            "t(1);".repeat(calls)
        );
        std::fs::write(d.join("t.sv"), src).unwrap();
        for args in [
            ["vcmp", "t.sv", "-o", "t.vu"],
            ["velab", "t.vu", "-o", "t.velab"],
        ] {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_vita"))
                .args(args)
                .current_dir(&d)
                .output()
                .expect("run vita");
            assert!(out.status.success(), "{args:?}");
        }
        let len = std::fs::metadata(d.join("t.velab")).unwrap().len();
        let _ = std::fs::remove_dir_all(&d);
        len
    };
    for init in [" = '{default: 1}", ""] {
        let (one, ten) = (size(1, init), size(10, init));
        assert!(ten < one + 1000, "`{init}`: {one} {ten}");
    }
}

/// Two files with a task of one name at one offset: what the first one's does is nothing the second one's
/// may be taken for.
#[test]
fn two_files_with_a_task_at_one_offset() {
    let d = std::env::temp_dir().join(format!("vita_alo_two_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let a = "module aa; task t(input int n); automatic int c = 0; c += n; $display(\"a %0d\", c); endtask
 initial #1 t(2); initial #2 t(3); endmodule\n";
    let b = "module bb; task t(input int n); automatic int c = 0; repeat (n) begin #10 c++; end $display(\"b %0d\", c); endtask
 initial t(2); initial #5 t(3); endmodule\n";
    let top = "module top; aa u(); bb v(); endmodule\n";
    for (f, src) in [("a.sv", a), ("b.sv", b), ("t.sv", top)] {
        std::fs::write(d.join(f), src).unwrap();
    }
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["a.sv", "b.sv", "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let got: Vec<&str> = (text.lines())
        .filter(|l| l.starts_with("a ") || l.starts_with("b "))
        .collect();
    assert_eq!(got, ["a 2", "a 3", "b 2", "b 3"]);
}

/// A static task that waits in a callee named by a path through an instance (`u.w`): that call can
/// wait, so the two calls of `t` are alive together and each keeps its own `c` (2 and 4). The
/// formal `n` is static and the second call's 2 does not reach the first call's loop.
/// Verilator 5.054 prints this ; iverilog 13.0 refuses the lifetime in a static task.
#[test]
fn a_call_through_a_path_is_taken_for_one_that_can_wait() {
    check(&[(
        "a static task that calls a task of an instance",
        "module sub; task automatic w(input int d); #d; endtask endmodule
module top; sub u();
 task t(input int n); automatic int c = 0; repeat (n) begin u.w(10); c++; end $display(\"%0t %0d\", $time, c); endtask
 initial t(4);
 initial #5 t(2);
endmodule",
        &["25 2", "40 4"],
    )]);
}
