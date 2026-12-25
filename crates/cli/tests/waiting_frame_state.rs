//! What a waiting activity takes off the engine's shared state: the dynamic arrays of EVERY
//! task it is in, and its entries on the stack `%m` reads.
//!
//! The arrays of a task live in a heap slot per declared net. Only those of the innermost task
//! left the heap at a wait, so in a chain `a` -> `b` a second activation of `a` overwrote the
//! first one's array while `b` waited. The stack of running tasks was one for the whole
//! simulation, so after a wait `%m` named whoever waited last, and a process that is in no task
//! printed a waiting task's name.
//!
//! An activity that ends the run in the middle of a task leaves the same way: after a `$finish`
//! the others run on to the end of the time step, and the `final` blocks follow a `$stop` or a
//! fatal too. The second half of the file is about them.
//!
//! `want` is what iverilog 13.0 and verilator 5.054 print, except where a test says otherwise.
//! Each program runs with the callee's name before and after the caller's.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The lines of stdout of `src` on one back end, and stderr.
fn output(src: &str, backend: &str) -> (Vec<String>, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_wfs_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend, "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let lines = (String::from_utf8_lossy(&out.stdout).lines())
        .filter(|l| !l.starts_with("simulation "))
        .map(str::to_string)
        .collect();
    (lines, String::from_utf8_lossy(&out.stderr).into_owned())
}

/// [`output`] of a program that reports nothing on stderr.
fn run(src: &str, backend: &str) -> Vec<String> {
    let (lines, err) = output(src, backend);
    assert!(
        !err.contains("F4004") && !err.contains("panicked") && !err.contains("error["),
        "{backend}:\n{err}"
    );
    lines
}

/// `AA` is the outer task of `src`, `BB` the one it calls ; both orders of the two names.
fn check(src: &str, want: &[&str]) {
    for (a, b) in [("t_a", "t_b"), ("t_b", "t_a")] {
        let src = src.replace("AA", a).replace("BB", b);
        let want: Vec<String> = (want.iter())
            .map(|w| w.replace("AA", a).replace("BB", b))
            .collect();
        for backend in ["native", "interp", "vm"] {
            assert_eq!(run(&src, backend), want, "{backend} {a}");
        }
    }
}

#[test]
fn the_arrays_of_a_task_that_calls_a_waiting_task_are_its_own() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int d[], input int k, output int r); BB(k); r = d[0] + d.size(); endtask
 int g[], h[];
 initial begin int x; g = new[2]; g[0] = 30; AA(g, 2, x); $display("%0t x%0d", $time, x); end
 initial begin int y; h = new[3]; h[0] = 50; AA(h, 3, y); $display("%0t y%0d", $time, y); end
endmodule
"#,
        &["2 x32", "3 y53"],
    );
}

#[test]
fn output_and_inout_arrays_come_back_from_their_own_activation() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(output int d[], inout int s[], input int k);
  d = new[k]; d[0] = k * 10; s[0] = s[0] + 1; BB(k); d[0] = d[0] + 1; s[0] = s[0] * 2; endtask
 int g[], h[], p[], q[];
 initial begin p = new[1]; p[0] = 6; AA(g, p, 2); $display("%0t %0d %0d %0d", $time, g.size(), g[0], p[0]); end
 initial begin q = new[1]; q[0] = 9; AA(h, q, 3); $display("%0t %0d %0d %0d", $time, h.size(), h[0], q[0]); end
endmodule
"#,
        &["2 2 21 14", "3 3 31 20"],
    );
}

#[test]
fn a_recursion_with_a_waiting_helper_keeps_each_level() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int n, input int k);
  int d[]; d = new[n]; d[0] = k * 10 + n; BB(k); if (n > 1) AA(n - 1, k); BB(2);
  $display("%0t %0d %0d", $time, d[0], d.size()); endtask
 initial AA(2, 1);
 initial AA(2, 4);
endmodule
"#,
        &["4 11 1", "6 12 2", "10 41 1", "12 42 2"],
    );
}

/// A task that forks and its caller both take their arrays off the heap while they wait, as any
/// other frame does ; the arm that runs brings the forker's back (`DynStash::Shared`) and the
/// last one to end drops them. Here the caller `AA` of the forking `BB` keeps its own array.
#[test]
fn the_caller_of_a_task_that_forks_keeps_its_array() {
    check(
        r#"module top;
 task automatic BB(input int k);
  int e[]; e = new[1]; e[0] = k; fork begin #1 if (e[0] != k) $display("arm %0d", e[0]); end #(k); join endtask
 task automatic AA(input int k);
  int d[]; d = new[k]; d[0] = k * 10; if (k == 2) BB(4); else #5; $display("%0t %0d %0d", $time, d[0], d.size()); endtask
 initial AA(2);
 initial begin #2 AA(3); end
 task automatic w(input int k); fork #(k); #1; join endtask
 task automatic c(input int k); int d[]; d = new[k]; d[0] = k * 10; w(k); $display("%0t c %0d %0d", $time, d[0], d.size()); endtask
 initial begin #10 c(3); end
 initial begin #11 c(4); end
endmodule
"#,
        &["4 20 2", "7 30 3", "13 c 30 3", "15 c 40 4"],
    );
}

/// The arm's own activation of its parent's task takes the slot the parent's array is in ; while
/// it waits, the other arm reads the parent's array.
#[test]
fn an_arm_that_calls_its_own_task_gives_the_parents_array_back() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int k);
  int d[]; d = new[k + 1]; d[0] = 100 + k;
  if (k > 0) fork
   begin AA(k - 1); $display("%0t armA %0d %0d", $time, d[0], d.size()); end
   begin #1 $display("%0t armB %0d %0d", $time, d[0], d.size()); end
  join else BB(2);
  $display("%0t end %0d %0d", $time, d[0], d.size()); endtask
 initial AA(1);
endmodule
"#,
        &["1 armB 101 2", "2 end 100 1", "2 armA 101 2", "2 end 101 2"],
    );
}

/// An arm reads the arrays of its parent when it runs although the parent waits in a call: the
/// arm and the parent hold one stash, whichever of them runs has the arrays in the heap.
#[test]
fn an_arm_reads_the_array_of_a_parent_that_waits_in_a_call() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int k);
  int d[]; d = new[k]; d[0] = 100 + k;
  fork begin #2 $display("%0t arm %0d %0d", $time, d[0], d.size()); end join_none
  BB(5); $display("%0t end %0d %0d", $time, d[0], d.size()); endtask
 initial AA(3);
endmodule
"#,
        &["2 arm 103 3", "5 end 103 3"],
    );
}

#[test]
fn the_scope_name_after_a_wait_is_the_running_tasks() {
    check(
        r#"module leaf #(parameter int P = 0);
 task automatic BB(input int k); #(k); $display("%0t %m", $time); endtask
 task automatic AA; BB(1 + P); $display("%0t %m", $time); #4 $display("%0t %m", $time); endtask
 initial begin AA; $display("%0t %m", $time); end
endmodule
module top; leaf #(0) u(); leaf #(1) v(); endmodule
"#,
        &[
            "1 top.u.BB",
            "1 top.u.AA",
            "2 top.v.BB",
            "2 top.v.AA",
            "5 top.u.AA",
            "5 top.u",
            "6 top.v.AA",
            "6 top.v",
        ],
    );
}

#[test]
fn a_process_beside_a_waiting_task_prints_its_own_name() {
    check(
        r#"module top;
 bit s = 0;
 task automatic BB; #5 s = 1; #5 s = 0; endtask
 task automatic AA; BB; $display("%0t %m", $time); endtask
 always @(posedge s) $display("%0t %m saw", $time);
 initial begin : ib AA; $display("%0t %m", $time); end
endmodule
"#,
        &["5 top saw", "10 top.AA", "10 top.ib"],
    );
}

/// An arm of a fork in a task is in that task: from its first statement, after its own wait, and
/// after the parent has returned. `AA` has no automatic variable, so no window tells that it
/// waits. iverilog 13.0 aborts on `join_any` here ; verilator 5.054.
#[test]
fn an_arm_of_a_tasks_fork_prints_the_tasks_name() {
    check(
        r#"module top;
 task automatic BB; #1; endtask
 task automatic AA;
  fork
   begin $display("%0t %m a", $time); #1 $display("%0t %m a", $time); #3 $display("%0t %m a", $time); end
   begin #2 $display("%0t %m b", $time); end
  join_any
  $display("%0t %m p", $time); BB; endtask
 initial begin AA; $display("%0t %m", $time); #5 $display("%0t %m", $time); end
endmodule
"#,
        &[
            "0 top.AA a",
            "1 top.AA a",
            "2 top.AA b",
            "2 top.AA p",
            "3 top",
            "4 top.AA a",
            "8 top",
        ],
    );
}

/// The depth guard counts the calls of the activity that runs, not those of every task that
/// waits. verilator 5.054 (iverilog 13.0 has no `automatic` variable in a static block).
#[test]
fn nine_thousand_waiting_tasks_are_no_recursion() {
    check(
        r#"module top;
 int done = 0;
 function automatic int f(input int x); return x + 1; endfunction
 task automatic BB(input int k); #(100 + k % 7) done = done + 1; endtask
 task automatic AA(input int k); BB(k); endtask
 initial begin
  for (int i = 0; i < 9000; i++) begin automatic int j = i; fork AA(j); join_none end
  #50 $display("f %0d", f(4)); #100 $display("done %0d", done);
 end
endmodule
"#,
        &["f 5", "done 9000"],
    );
}

/// Two activations of one task, both fork, and the arms use the array: the arms of each bring
/// the arrays of their own activation. iverilog 13.0 and verilator 5.054.
#[test]
fn two_activations_that_both_fork_keep_their_arrays_for_their_arms() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int id, input int d1);
  int q[]; q = new[id]; q[0] = id * 10;
  fork begin #(d1) q[0] = q[0] + 1; end begin BB(1); q[0] = q[0] + 2; end join
  BB(1); $display("%0t id%0d %0d %0d", $time, id, q[0], q.size());
 endtask
 initial AA(1, 3);
 initial AA(2, 5);
endmodule
"#,
        &["4 id1 13 1", "6 id2 23 2"],
    );
}

/// The same with a dynamic-array `input` formal that the arm and the parent read after waits,
/// and an `output` ; three activations at once (frames/f of the hunt, 01370 of the corpus).
#[test]
fn three_activations_that_fork_read_their_input_array_after_the_join() {
    check(
        r#"module top;
 task automatic BB(input int n); #(n); endtask
 task automatic AA(input int k, input int id, output int r, input int f[]);
  int v;
  v = k * 3 + id;
  BB(id * 2 + 1);
  fork begin BB(2); v = v + f[0]; end begin #1; end join
  v = v + f[0] + f.size();
  r = v;
 endtask
 initial begin int r1; int da1[]; da1 = new[2]; da1[0] = 22; AA(2, 1, r1, da1); $display("r1 %0d t%0t", r1, $time); end
 initial begin int r2; int da2[]; da2 = new[5]; da2[0] = 55; AA(5, 2, r2, da2); $display("r2 %0d t%0t", r2, $time); end
 initial begin int r3; int da3[]; da3 = new[3]; da3[0] = 33; AA(2, 3, r3, da3); $display("r3 %0d t%0t", r3, $time); end
endmodule
"#,
        &["r1 53 t5", "r2 132 t7", "r3 78 t9"],
    );
}

/// An arm that outlives its parent (`join_none`) reads and writes the array while the next
/// activation of the task runs. verilator 5.054 (iverilog 13.0 aborts on this program).
#[test]
fn an_arm_that_outlives_its_parent_keeps_the_array_while_the_next_activation_runs() {
    check(
        r#"module top;
 int log_[$];
 task automatic AA(input int id);
  int a[]; a = new[2]; a[0] = id;
  fork begin #3 a[1] = a[0] * 2; #1 log_.push_back(a[1] + a.size()); end join_none
  #1 a[0] = a[0] + 100;
 endtask
 initial begin AA(1); AA(2); AA(3); #20 foreach (log_[i]) $display("%0d", log_[i]); $finish; end
endmodule
"#,
        &["204", "206", "208"],
    );
}

/// The same, the arm waits in a call of its own between its two uses of the array.
/// verilator 5.054 (iverilog 13.0 aborts on this program).
#[test]
fn a_surviving_arm_that_waits_in_a_call_gets_its_array_back() {
    check(
        r#"module top;
 task automatic BB(input int n); #(n); endtask
 task automatic AA(input int id);
  int a[]; a = new[2]; a[0] = id;
  fork begin #3 a[1] = a[0] * 2; BB(1); a[0] = a[0] + a[1]; $display("%0t arm%0d %0d %0d %0d", $time, id, a[0], a[1], a.size()); end join_none
  #1 a[0] = a[0] + 100;
 endtask
 initial begin AA(1); AA(2); AA(3); #20 $finish; end
endmodule
"#,
        &["4 arm1 303 202 2", "5 arm2 306 204 2", "6 arm3 309 206 2"],
    );
}

/// An arm replaces the array by a larger copy (`d = new[4](d)`) while the parent waits at the
/// join ; the parent reads size and content after it, and two other activations are in the
/// same state. iverilog 13.0 and verilator 5.054.
#[test]
fn an_arm_that_resizes_the_array_hands_it_to_the_parent_after_the_join() {
    check(
        r#"module top;
 task automatic BB(input int n); #(n); endtask
 task automatic AA(input int id, input int w);
  int d[]; d = new[2]; d[0] = id; d[1] = id + 1;
  fork begin BB(w); d = new[4](d); d[3] = id * 3; end join
  $display("%0t id%0d size%0d %0d %0d %0d", $time, id, d.size(), d[0], d[1], d[3]);
 endtask
 initial AA(1, 2);
 initial AA(2, 3);
 initial #1 AA(3, 4);
endmodule
"#,
        &[
            "2 id1 size4 1 2 3",
            "3 id2 size4 2 3 6",
            "5 id3 size4 3 4 9",
        ],
    );
}

/// Two arms: one resizes, the other writes a slot and waits for the join, in two activations.
/// iverilog 13.0 and verilator 5.054.
#[test]
fn a_resizing_arm_beside_a_writing_arm_leaves_one_array_to_the_parent() {
    check(
        r#"module top;
 task automatic BB(input int n); #(n); endtask
 task automatic AA(input int id, input int w);
  int d[]; d = new[3]; d[0] = id; d[1] = id + 1; d[2] = id + 2;
  fork begin BB(w); d = new[5](d); d[4] = id * 3; end begin BB(1); d[1] = d[1] + 10; end join
  $display("%0t id%0d size%0d %0d %0d %0d %0d", $time, id, d.size(), d[0], d[1], d[2], d[4]);
 endtask
 initial AA(1, 2);
 initial AA(2, 3);
endmodule
"#,
        &["2 id1 size5 1 12 3 3", "3 id2 size5 2 13 4 6"],
    );
}

/// Recursion through an arm: one arm waits in the task's own next activation, the other
/// replaces the array of the activation that forked ; two forking activations at once.
/// iverilog 13.0 and verilator 5.054.
#[test]
fn an_arm_that_waits_in_the_next_activation_beside_an_arm_that_changes_the_array() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int k, input int w);
  int d[]; d = new[k + 1]; d[0] = 100 + k + w;
  if (k > 0) fork
   begin AA(k - 1, w); $display("%0t armA %0d %0d", $time, d[0], d.size()); end
   begin #2 d[0] = d[0] + 5; d = new[k + 3](d); d[k + 2] = 7; $display("%0t armB %0d %0d %0d", $time, d[0], d.size(), d[k + 2]); end
  join else BB(w);
  $display("%0t end %0d %0d", $time, d[0], d.size()); endtask
 initial AA(1, 5);
 initial #1 AA(1, 3);
endmodule
"#,
        &[
            "2 armB 111 4 7",
            "3 armB 109 4 7",
            "4 end 103 1",
            "4 armA 109 4",
            "4 end 109 4",
            "5 end 105 1",
            "5 armA 111 4",
            "5 end 111 4",
        ],
    );
}

/// `disable fork` in an initial block kills an activity that waits two tasks deep, both with
/// arrays, and the same tasks run again ; nothing of the killed frames stays in the heap.
/// iverilog 13.0 and verilator 5.054.
#[test]
fn a_killed_activity_two_tasks_deep_leaves_the_arrays_to_the_next_activation() {
    check(
        r#"module top;
 task automatic BB(input int id, input int d, output int r);
  int b[]; b = new[3]; b[0] = id; #(d) b[2] = id + 1; r = b[0] + b[2] + b.size();
 endtask
 task automatic AA(input int id, input int d, output int r);
  int a[]; int q; a = new[2]; a[0] = id; BB(id * 2, d, q); a[1] = q; r = a[0] + a[1] + a.size();
 endtask
 int r1 = -1, r2 = -1, r3 = -1, r4 = -1;
 initial begin
  fork AA(5, 10, r1); AA(7, 2, r2); join_any
  disable fork;
  $display("after %0d %0d t%0t", r1, r2, $time);
  AA(9, 3, r3); $display("r3 %0d t%0t", r3, $time);
  BB(9, 3, r4); $display("r4 %0d t%0t", r4, $time);
  #20 $display("end %0d", r1); $finish;
 end
endmodule
"#,
        &["after -1 41 t2", "r3 51 t5", "r4 22 t8", "end -1"],
    );
}

// ── an activity that ends the run in the middle of a task ──
//
// IEEE 1800-2017 20.2 does not say what of the time step still runs after a `$finish`. vita runs
// it to its end ; iverilog 13.0 and verilator 5.054 drop some or all of it. A line that only vita
// prints has its expected value from the program: the values the variables were given.

/// verilator 5.054 prints both lines ; iverilog 13.0 too, `b` first (an order of its own).
#[test]
fn an_arm_that_finishes_leaves_the_array_to_the_other_arm() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA; int d[]; d = new[3]; d[0] = 7;
  fork
   begin BB(5); $display("a %0d", d[0]); $finish; end
   begin BB(5); $display("b %0d %0d", d.size(), d[0]); end
  join
 endtask
 initial AA;
endmodule
"#,
        &["a 7", "b 3 7"],
    );
}

/// The parent runs after its arm's `$finish`. verilator 5.054 stops at the `$finish`, iverilog
/// 13.0 aborts ; the parent set the size 3 and the element 7, nobody else writes.
#[test]
fn an_arm_that_finishes_leaves_the_array_to_the_parent() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA; int d[]; d = new[3]; d[0] = 7;
  fork begin BB(5); d[1] = 8; $finish; end join_none
  #5 #0 $display("p %0d %0d %0d %m", d.size(), d[0], d[1]);
 endtask
 initial AA;
endmodule
"#,
        &["p 3 7 8 top.AA"],
    );
}

/// The `$finish` is three tasks down, each with an array of its own. The simulators print the
/// first line and `final top` ; `b` reads what `AA(2)` stored, `u` what it stores itself.
#[test]
fn a_finish_three_tasks_down_takes_every_level_off() {
    check(
        r#"module top;
 task automatic t3(input int k); int d[]; d = new[k]; d[0] = 300 + k; #5; $display("t3 %0d %0d", d.size(), d[0]); $finish; endtask
 task automatic BB(input int k); int d[]; d = new[k]; d[0] = 200 + k; t3(k + 1); $display("no"); endtask
 task automatic AA(input int k); int d[]; d = new[k]; d[0] = 100 + k;
  fork
   begin BB(k + 1); $display("no"); end
   begin #5; #0; $display("b %0d %0d %m", d.size(), d[0]); end
  join
 endtask
 task automatic u(input int k); int d[]; $display("u %0d", d.size()); d = new[k]; d[0] = 400 + k; #0; $display("u %0d %0d", d.size(), d[0]); endtask
 initial AA(2);
 initial begin #5; #0; #0; BB(6); $display("no"); end
 initial begin #5; #0; #0; u(6); $display("i %m"); end
 final $display("final %m");
endmodule
"#,
        &[
            "t3 4 304",
            "b 2 102 top.AA",
            "u 0",
            "u 6 406",
            "i top",
            "final top",
        ],
    );
}

/// The parent has returned: the two arms alone hold the window and the arrays, and the first one
/// ends the run. verilator 5.054 prints the first two lines, iverilog 13.0 aborts.
#[test]
fn an_arm_whose_parent_returned_leaves_the_array_to_the_last_arm() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int k); int d[]; int v; d = new[k]; d[0] = 10 * k; v = k;
  fork
   begin BB(5); d[1] = 5; $display("a %0d %0d %0d", d.size(), d[0], v); $finish; end
   begin BB(5); #0; $display("b %0d %0d %0d %0d %m", d.size(), d[0], d[1], v); end
  join_none
  #1 d[0] = d[0] + 1;
 endtask
 initial begin AA(3); $display("ret %m"); end
 initial begin #5; #0; #0; $display("i %m"); end
endmodule
"#,
        &["ret top", "a 3 31 3", "b 3 31 5 3 top.AA", "i top"],
    );
}

/// The task is entered again, and resumed in another activation, after a `$finish` in it. The
/// simulators stop after the first line ; each activation reads its own size and element.
/// interp and vm ended in F4004 "internal:" at the second entry.
#[test]
fn a_task_is_entered_again_after_a_finish_in_it() {
    check(
        r#"module top;
 task automatic BB(input int k); #(k); endtask
 task automatic AA(input int k, input bit f); int d[]; if (k == 9) BB(1);
  d = new[k]; d[0] = 10 * k; $display("t %0d %0d", d.size(), d[0]);
  if (f) $finish; else begin #0 $display("b %0d %0d", d.size(), d[0]); end endtask
 initial begin #5; AA(3, 1); $display("no"); end
 initial begin #5; #0; AA(4, 0); $display("%m"); end
 initial begin #5; #0; #0; #0; AA(5, 1); $display("no"); end
 final $display("final %m");
endmodule
"#,
        &["t 3 30", "t 4 40", "b 4 40", "top", "t 5 50", "final top"],
    );
}

/// iverilog 13.0 ; verilator 5.054 stops after the first line.
#[test]
fn the_scope_name_after_a_finish_is_the_running_process() {
    check(
        r#"module top;
 task automatic BB(input int k); int v; v = k; #5; $display("t %0d %m", v); $finish; endtask
 task automatic AA(input int k); BB(k); endtask
 initial AA(3);
 initial begin #5; #0; $display("i1 %m"); end
 initial begin #5; #0; begin : nb $display("i2 %m"); end end
 initial begin #5; $strobe("s %m"); end
endmodule
"#,
        &["t 3 top.BB", "i1 top", "i2 top.nb", "s top"],
    );
}

/// A function with an `output` that a task calls is a frame of the activity. verilator 5.054
/// prints `final top` (iverilog 13.0 refuses the `output`) ; `AA(4)` reads its own values.
#[test]
fn a_finish_in_a_function_with_an_output_takes_the_calling_task_off() {
    check(
        r#"module top;
 function automatic int BB(input int x, output int y); int e[]; e = new[x]; e[0] = x; y = e[0]; if (x == 3) $finish; return e.size(); endfunction
 task automatic AA(input int k); int d[]; int a, b; d = new[k]; d[0] = 7; #5;
  if (k == 4) #0; a = BB(k, b); $display("t %0d %0d %0d %0d", a, b, d.size(), d[0]); endtask
 initial AA(3);
 initial AA(4);
 initial begin #5; #0; #0; $display("i %m"); end
 final $display("final %m");
endmodule
"#,
        &["t 4 4 4 7", "i top", "final top"],
    );
}

/// The depth guard does not count the 5000 frames of the activity that ended, and their arrays,
/// all in one slot, are out of it: `AA(-1)` enters as if first. iverilog 13.0 ; verilator 5.054
/// prints the last line. It ended in F4004 "recursion exceeded the depth limit".
#[test]
fn the_calls_of_a_finished_activity_are_no_recursion() {
    check(
        r#"module top;
 function automatic int f(input int n); if (n == 0) return 0; return 1 + f(n - 1); endfunction
 task automatic BB; #5; $finish; endtask
 task automatic AA(input int n); int d[]; d = new[2]; d[0] = n;
  if (n < 0) $display("d %0d %0d", d.size(), d[0]); else if (n == 0) BB; else AA(n - 1); endtask
 initial AA(5000);
 initial begin #5; #0; $display("f %0d", f(5000)); AA(-1); end
 final $display("final %0d", f(5000));
endmodule
"#,
        &["f 5000", "d 2 -1", "final 5000"],
    );
}

/// A `$finish` in a task that a `final` block calls ends that block ; the next one runs, enters
/// the task again and has its own name. verilator 5.054 (which goes on in the first block too) ;
/// iverilog 13.0 refuses a task in a `final` block.
#[test]
fn a_finish_in_a_final_block_leaves_the_next_final_block_its_state() {
    check(
        r#"module top;
 task automatic BB(input int k); if (k == 3) $finish; endtask
 task automatic AA(input int k); int d[]; $display("t %0d", d.size()); d = new[k]; d[0] = k; BB(k); $display("t %0d %0d %m", d.size(), d[0]); endtask
 initial #1 $finish;
 final begin $display("f1 %m"); AA(3); $display("no"); end
 final begin $display("f2 %m"); AA(4); $display("f2 %m"); end
endmodule
"#,
        &["f1 top", "t 0", "f2 top", "t 0", "t 4 4 top.AA", "f2 top"],
    );
}

/// `$stop` and the ways to a run-time fatal, two tasks down: the `final` block has its own name
/// and enters the tasks as if for the first time. After a `$fatal` or `$stop` iverilog 13.0
/// prints `final top`, verilator 5.054 nothing.
#[test]
fn a_stop_or_a_fatal_in_a_task_leaves_the_final_block_its_state() {
    // A fatal latched inside an expression stays latched, and a `final` block then ends after
    // its first statement (older than these tests) ; the last two have one that long.
    let long = r#"begin $display("final %m"); AA(2); $display("final %m"); end"#;
    let short = r#"$display("final %m");"#;
    let ends = [
        ("$stop;", "", long),
        (r#"$fatal(1, "bad");"#, "bad", long),
        (r#"assert (d[0] == 9) else $fatal(1, "bad");"#, "bad", long),
        ("d[0] = f(k);", "f 3", short),
        ("d[0] = f(9000);", "depth limit", short),
    ];
    for (end, report, last) in ends {
        let src = r#"module top;
 function automatic int f(input int n); if (n == 3) $fatal(1, "f 3"); if (n < 100) return 0; return 1 + f(n - 1); endfunction
 task automatic BB(input int k); int d[]; $display("b %0d", d.size()); d = new[k]; d[0] = k; if (k == 3) begin #5; END end $display("b %0d %0d %m", d.size(), d[0]); endtask
 task automatic AA(input int k); int d[]; $display("a %0d", d.size()); d = new[k + 1]; BB(k); $display("a %0d %m", d.size()); endtask
 initial AA(3);
 final LAST
endmodule
"#
        .replace("END", end)
        .replace("LAST", last);
        let mut want = vec!["a 0", "b 0", "final top"];
        if last == long {
            want.extend(["a 0", "b 0", "b 2 2 top.BB", "a 3 top.AA", "final top"]);
        }
        for backend in ["native", "interp", "vm"] {
            let (lines, err) = output(&src, backend);
            assert_eq!(lines, want, "{backend} {end}\n{err}");
            assert!(
                err.contains(report) && !err.contains("internal:") && !err.contains("panicked"),
                "{backend} {end}\n{err}"
            );
        }
    }
}
