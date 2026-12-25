//! The value that waits inside `y = #3 e;` in an automatic task belongs to the activation
//! (IEEE 1800-2017 9.4.5, Table 9-3 ; 6.21, 13.3.2).
//!
//! Before, the value waited in one module variable per statement (`$ia_tmp$`): two
//! activations that waited there at once shared it, and the first one wrote the second
//! one's value, in silence.
//!
//! Expected values: iverilog 13.0 and verilator 5.054 (`python3 W/tools/tri.py` on the same
//! sources) ; a test says so where one of them does not run the program. Every program runs
//! on the three back ends. `AA` / `BB` are task names, run with the spellings in both orders.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// `(success, stdout lines, stderr)` of `src` on one back end.
fn run(src: &str, backend: &str) -> (bool, Vec<String>, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_iaf_{}_{n}", std::process::id()));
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
    (
        out.status.success(),
        lines,
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// `module top; <body> endmodule` prints `want` on the three back ends, both name orders.
fn prints(body: &str, want: &[&str]) {
    for (a, b) in [("t_a", "t_b"), ("t_b", "t_a")] {
        let src = format!("module top;\n{body}\nendmodule\n")
            .replace("AA", a)
            .replace("BB", b);
        for backend in ["native", "interp", "vm"] {
            let (ok, got, err) = run(&src, backend);
            assert!(ok && !err.contains("error["), "{backend} {a}:\n{err}");
            assert_eq!(got, want, "{backend} {a}");
        }
    }
}

#[test]
fn a_delay() {
    prints(
        r#" task automatic AA(input int k); int y; y = #3 k + 1; $display("k %0d y %0d t %0t", k, y, $time); endtask
 initial AA(1);
 initial begin #1; AA(10); end
 initial #20 $finish;"#,
        &["k 1 y 2 t 3", "k 10 y 11 t 4"],
    );
}

/// The two activations wake at one edge: the simulators print the lines in either order, so
/// the results are read after.
#[test]
fn an_event() {
    prints(
        r#" logic clk = 0; int r[2];
 initial repeat (20) #5 clk = ~clk;
 task automatic AA(input int w, input int k); int y; y = @(posedge clk) k + 1; r[w] = y; endtask
 initial AA(0, 1);
 initial begin #1; AA(1, 10); end
 initial begin #30 $display("%0d %0d", r[0], r[1]); $finish; end"#,
        &["2 11"],
    );
}

/// verilator 5.054 has no `repeat` event control here: iverilog 13.0 alone.
#[test]
fn a_repeated_event() {
    prints(
        r#" logic clk = 0; int r[2];
 initial repeat (20) #5 clk = ~clk;
 task automatic AA(input int w, input int k); int y; y = repeat (2) @(posedge clk) k + 1; r[w] = y; endtask
 initial AA(0, 1);
 initial begin #1; AA(1, 10); end
 initial begin #12 $display("%0d %0d", r[0], r[1]); #10 $display("%0d %0d", r[0], r[1]); $finish; end"#,
        &["0 0", "2 11"],
    );
}

/// An element of a module array, selected by the activation's own variable.
#[test]
fn an_indexed_target() {
    prints(
        r#" int m[4];
 task automatic AA(input int w, input int v); int i; i = w; m[i] = #5 v + i; endtask
 initial begin
  fork AA(0, 10); begin #1; AA(1, 20); end begin #2; AA(2, 30); end join
  $display("%0d %0d %0d t %0t", m[0], m[1], m[2], $time); $finish;
 end"#,
        &["10 21 32 t 7"],
    );
}

/// The everyday bus driver: two channels at one clock.
#[test]
fn a_driver_of_two_channels() {
    prints(
        r#" logic clk = 0; initial repeat (40) #5 clk = ~clk;
 logic [1:0] valid = 0; logic [7:0] data[2];
 task automatic AA(input int ch, input logic [7:0] d);
  @(posedge clk); valid[ch] = #1 1'b1; data[ch] = #1 d; @(posedge clk); valid[ch] = #1 1'b0;
 endtask
 initial begin
  fork AA(0, 8'h11); AA(1, 8'h22); join
  $display("%h %h v %b t %0t", data[0], data[1], valid, $time); $finish;
 end"#,
        &["11 22 v 00 t 16"],
    );
}

/// iverilog 13.0 cannot run the program (`syntax error` in its own output): verilator alone.
#[test]
fn a_real() {
    prints(
        r#" real r[2];
 task automatic AA(input int w, input real v); real x; x = #3 v * 1.5; r[w] = x; endtask
 initial begin
  fork AA(0, 1.0); begin #1; AA(1, 3.0); end join
  $display("%0.2f %0.2f", r[0], r[1]); $finish;
 end"#,
        &["1.50 4.50"],
    );
}

#[test]
fn a_string() {
    prints(
        r#" string s[2];
 task automatic AA(input int w, input string v); string x; x = #3 v; s[w] = x; endtask
 initial begin
  fork AA(0, "ab"); begin #1; AA(1, "cdefghijklmn"); end join
  $display("%s %s", s[0], s[1]); $finish;
 end"#,
        &["ab cdefghijklmn"],
    );
}

#[test]
fn a_struct_and_its_field() {
    prints(
        r#" typedef struct packed {logic [7:0] a; logic [3:0] b;} st; st m[2];
 task automatic AA(input int w, input st v); st x; x = #3 v; x.b = #1 v.b + 1; m[w] = x; endtask
 initial begin
  fork AA(0, 12'h123); begin #1; AA(1, 12'h456); end join
  $display("%h %h", m[0], m[1]); $finish;
 end"#,
        &["124 457"],
    );
}

/// Widths over 64 bits, x and z bits, a signed range that does not end at 0, a part select.
/// verilator 5.054 refuses the z bits (`Unsupported tristate construct`): iverilog 13.0 alone.
#[test]
fn widths_signs_and_unknown_bits() {
    prints(
        r#" logic [99:0] m[2]; int n[2]; logic [7:0] p[2];
 task automatic AA(input int w, input logic [99:0] v);
  logic [99:0] x; logic signed [6:2] y; logic [7:0] z;
  x = #3 v; y = #1 v[4:0]; z = 0; z[5:2] = #1 v[3:0]; m[w] = x; n[w] = y; p[w] = z;
 endtask
 initial begin
  fork AA(0, 100'hf_0000_0000_0000_0000_0000_001f); begin #1; AA(1, 100'h1_xz00_0000_0000_0000_0000_0004); end join
  $display("%h %h", m[0], m[1]); $display("%0d %0d %b %b", n[0], n[1], p[0], p[1]); $finish;
 end"#,
        &[
            "f00000000000000000000001f 1xz0000000000000000000004",
            "-1 4 00111100 00010000",
        ],
    );
}

/// Every level of the recursion waits at the one statement.
#[test]
fn a_recursion() {
    prints(
        r#" task automatic AA(input int k, output int o);
  int y, z; y = #1 k; if (k > 0) AA(k - 1, z); else z = 0; o = y + z;
 endtask
 int r1, r2;
 initial begin fork AA(4, r1); AA(3, r2); join $display("%0d %0d t %0t", r1, r2, $time); $finish; end"#,
        &["10 6 t 5"],
    );
}

/// Two waiting statements in the arms of one activation, and two activations.
#[test]
fn arms_of_a_fork_in_the_task() {
    prints(
        r#" task automatic AA(input int k);
  int y, z;
  fork y = #3 k + 1; z = #2 k + 2; join
  $display("k %0d y %0d z %0d t %0t", k, y, z, $time);
 endtask
 initial AA(1);
 initial begin #1 AA(10); end
 initial #20 $finish;"#,
        &["k 1 y 2 z 3 t 3", "k 10 y 11 z 12 t 4"],
    );
}

/// The arm outlives its activation ; the second one starts while it waits. iverilog 13.0
/// aborts on the program: verilator alone.
#[test]
fn an_arm_that_outlives_the_task() {
    prints(
        r#" int m; int g = 5;
 task automatic AA(); fork m = #5 g; join_none endtask
 initial begin AA(); #1 g = 6; #1 AA(); #4 $display("%0d", m); #5 $display("%0d", m); $finish; end"#,
        &["5", "6"],
    );
}

/// Two arms of the caller's fork: each is an activation of its own.
#[test]
fn four_calls_from_one_fork() {
    prints(
        r#" int m[4];
 task automatic AA(input int w, input int v); m[w] = #(3 + w) v; endtask
 initial begin
  fork AA(0, 10); AA(1, 11); AA(2, 12); AA(3, 13); join
  $display("%0d %0d %0d %0d t %0t", m[0], m[1], m[2], m[3], $time); $finish;
 end"#,
        &["10 11 12 13 t 6"],
    );
}

#[test]
fn two_instances() {
    let src = r#"module sub(input int k);
 task automatic t(input int k); int y; y = #3 k + 1; $display("%m k %0d y %0d t %0t", k, y, $time); endtask
 initial begin #(k) t(k * 10); end
 initial begin #(k + 2) t(k * 10 + 5); end
endmodule
module top; sub u0(1); sub u1(2); initial #20 $finish; endmodule
"#;
    for backend in ["native", "interp", "vm"] {
        let (ok, got, err) = run(src, backend);
        assert!(ok, "{backend}:\n{err}");
        assert_eq!(
            got,
            [
                "top.u0.t k 10 y 11 t 4",
                "top.u1.t k 20 y 21 t 5",
                "top.u0.t k 15 y 16 t 6",
                "top.u1.t k 25 y 26 t 7"
            ],
            "{backend}"
        );
    }
}

/// Through another automatic task ; `prints` runs the names in both orders (one order ended
/// in F4004 "tried to write `$ia_tmp$`" on the released build).
#[test]
fn called_through_another_task() {
    prints(
        r#" task automatic AA(input int k); int y; y = #3 k + 1; $display("k %0d y %0d t %0t", k, y, $time); endtask
 task automatic BB(input int k); AA(k); endtask
 initial BB(1);
 initial begin #1; BB(10); end
 initial #20 $finish;"#,
        &["k 1 y 2 t 3", "k 10 y 11 t 4"],
    );
}

/// The statement is lowered once in the `for` and twice in the unrolled `repeat`.
#[test]
fn a_wait_in_the_middle_of_a_loop() {
    prints(
        r#" int s[2];
 task automatic AA(input int w, input int v);
  int acc, y; acc = 0;
  for (int i = 0; i < 3; i++) begin y = #2 v + i; acc += y; end
  repeat (2) y = #2 y + v;
  s[w] = acc + y;
 endtask
 initial begin fork AA(0, 10); begin #1; AA(1, 100); end join $display("%0d %0d", s[0], s[1]); $finish; end"#,
        &["65 605"],
    );
}

/// A seeded draw is captured by a helper of its own (`emit_blocking_intercept`).
#[test]
fn a_seeded_random() {
    prints(
        r#" int a[2], b[2];
 task automatic AA(input int w, input int s); int sd, x; sd = s; x = #3 $random(sd); a[w] = x; endtask
 initial begin
  int sd; sd = 1; b[0] = $random(sd); sd = 2; b[1] = $random(sd);
  fork AA(0, 1); begin #1; AA(1, 2); end join
  $display("%b %b %b", a[0] == b[0], a[1] == b[1], b[0] == b[1]); $finish;
 end"#,
        &["1 1 0"],
    );
}

/// A target in another instance, whose type is known after the body is lowered. iverilog
/// 13.0 cannot run the program: verilator alone.
#[test]
fn a_real_in_another_instance() {
    let src = r#"module sub; real r; endmodule
module top; sub u0(); sub u1();
 task automatic t(input int w, input real v); if (w == 0) u0.r = #3 v; else u1.r = #3 v; endtask
 task automatic d(input int k); u0.r = #3 k * 1.5; endtask
 initial begin
  fork t(0, 1.5); begin #1 t(1, 2.5); end join $display("%0.2f %0.2f", u0.r, u1.r);
  fork d(3); begin #1 d(5); #0; end begin #3 #0 $display("%0.2f", u0.r); end join
  $display("%0.2f", u0.r); $finish;
 end
endmodule
"#;
    for backend in ["native", "interp", "vm"] {
        let (ok, got, err) = run(src, backend);
        assert!(ok, "{backend}:\n{err}");
        assert_eq!(got, ["1.50 2.50", "4.50", "7.50"], "{backend}");
    }
}

/// A static task keeps one capture for all its calls, as its variables: 13.3.2.
#[test]
fn a_static_task_is_as_before() {
    prints(
        r#" int m[2];
 task AA(input int w, input int v); m[w] = #3 v; endtask
 initial begin fork AA(0, 5); begin #1; AA(1, 7); end join $display("%0d %0d", m[0], m[1]); $finish; end"#,
        &["0 7"],
    );
}

// The copies of one written statement. The lowering writes a body out more than once: a
// constant `repeat (n)` n times, a `do .. while` twice. Where such a statement stands in an
// arm of a `fork .. join_none / join_any`, the arms of the copies wait side by side in one
// activation, so every copy has a slot of its own. Values: verilator 5.054 (iverilog 13.0
// aborts on a fork in a task), except where a test says it derived them by hand.

/// A `repeat` round an arm: three arms wait at once. r1 and r2 of the lens.
#[test]
fn a_repeat_round_the_arm() {
    prints(
        r#" int out;
 always @(out) $display("%0t out %0d", $time, out);
 task automatic AA(input int v);
  repeat (3) begin
   fork out = #20 v; join_none
   #5 v = v + 1;
  end
 endtask
 initial begin AA(10); #100 $finish; end"#,
        &["20 out 10", "25 out 11", "30 out 12"],
    );
    prints(
        r#" task automatic AA(input int v);
  int y;
  repeat (3) begin
   fork begin y = #20 v; $display("%0t y %0d", $time, y); end join_none
   #5 v = v + 1;
  end
  #40;
 endtask
 initial begin AA(10); $finish; end"#,
        &["20 y 10", "25 y 11", "30 y 12"],
    );
}

/// The `do .. while` is written twice (the parser clones its body).
#[test]
fn a_do_while_round_the_arm() {
    prints(
        r#" int out;
 always @(out) $display("%0t out %0d", $time, out);
 task automatic AA(input int v);
  int j; j = 0;
  do begin
   fork out = #20 v; join_none
   #5 v = v + 1; j++;
  end while (j < 2);
 endtask
 initial begin AA(10); #100 $finish; end"#,
        &["20 out 10", "25 out 11"],
    );
}

/// `y = repeat (2) @(posedge clk) d` in the arms of a `repeat`. verilator 5.054 refuses the
/// repeat event control: derived by hand from 9.4.5, Table 9-3 (the right side is read when
/// the statement starts, the arm started at the edge of its round, the write is two edges
/// later: edges at 5, 15, 25, ..., d = 7, 10, 13, 16).
#[test]
fn a_repeat_event_control_round_the_arm() {
    prints(
        r#" logic clk = 0; always #5 clk = ~clk;
 logic [7:0] dout;
 always @(dout) $display("%0t dout %0d", $time, dout);
 task automatic AA(input logic [7:0] d);
  repeat (4) begin
   @(posedge clk);
   fork dout = repeat (2) @(posedge clk) d; join_none
   #1 d = d + 8'd3;
  end
 endtask
 initial begin AA(8'd7); #100 $finish; end"#,
        &["25 dout 7", "35 dout 10", "45 dout 13", "55 dout 16"],
    );
}

/// The same arms in two activations, into two targets.
#[test]
fn two_activations_of_a_repeat_round_the_arm() {
    prints(
        r#" int m[2];
 always @(m[0]) $display("%0t m0 %0d", $time, m[0]);
 always @(m[1]) $display("%0t m1 %0d", $time, m[1]);
 task automatic AA(input int v, input int w);
  repeat (3) begin
   fork m[w] = #20 v; join_none
   #5 v = v + 1;
  end
 endtask
 initial AA(10, 0);
 initial begin #2; AA(100, 1); end
 initial #100 $finish;"#,
        &[
            "20 m0 10",
            "22 m1 100",
            "25 m0 11",
            "27 m1 101",
            "30 m0 12",
            "32 m1 102",
        ],
    );
}

/// The parent goes on when the first arm is done: the other arm is still waiting.
#[test]
fn a_join_any_round_the_arm() {
    prints(
        r#" int out;
 always @(out) $display("%0t out %0d", $time, out);
 task automatic AA(input int v);
  repeat (3) begin
   fork out = #20 v; #1; join_any
   #5 v = v + 1;
  end
 endtask
 initial begin AA(10); #100 $finish; end"#,
        &["20 out 10", "26 out 11", "32 out 12"],
    );
}

/// A `repeat` inside one arm, and a `repeat` round a `fork .. join`: the copies run one after
/// the other in one process and go on sharing a slot. Two activations each.
#[test]
fn a_repeat_that_runs_in_order() {
    let want = [
        "7 m0 10",
        "10 m1 100",
        "14 m0 11",
        "17 m1 101",
        "21 m0 12",
        "24 m1 102",
    ];
    prints(
        r#" int m[2];
 always @(m[0]) $display("%0t m0 %0d", $time, m[0]);
 always @(m[1]) $display("%0t m1 %0d", $time, m[1]);
 task automatic AA(input int v, input int w);
  fork
   begin repeat (3) begin m[w] = #7 v; v = v + 1; end end
  join_none
 endtask
 initial AA(10, 0);
 initial begin #3; AA(100, 1); end
 initial #100 $finish;"#,
        &want,
    );
    prints(
        r#" int m[2];
 always @(m[0]) $display("%0t m0 %0d", $time, m[0]);
 always @(m[1]) $display("%0t m1 %0d", $time, m[1]);
 task automatic AA(input int v, input int w);
  repeat (3) begin
   fork m[w] = #7 v; join
   v = v + 1;
  end
 endtask
 initial AA(10, 0);
 initial begin #3; AA(100, 1); end
 initial #100 $finish;"#,
        &want,
    );
}

/// A `do .. while` inside the arm of a `repeat`: four copies of the statement. The loop runs
/// twice in the arm that starts at 0 (the time is 20 at the test) and once in the other.
/// verilator 5.054 keeps one temp for the statement and prints `20 out 11`: derived by hand
/// (arm one reads 10 at 0, arm two 11 at 5, arm one's second round reads 12 at 20).
#[test]
fn a_do_while_in_the_arm_of_a_repeat() {
    prints(
        r#" int out;
 always @(out) $display("%0t out %0d", $time, out);
 task automatic AA(input int v);
  repeat (2) begin
   fork
    do out = #20 v; while ($time < 25);
   join_none
   #5 v = v + 1;
  end
 endtask
 initial begin AA(10); #200 $finish; end"#,
        &["20 out 10", "25 out 11", "40 out 12"],
    );
}

/// `repeat` in `repeat`: the arm is written 2 * 2 times.
#[test]
fn nested_repeats_round_the_arm() {
    prints(
        r#" int out;
 always @(out) $display("%0t out %0d", $time, out);
 task automatic AA(input int v);
  repeat (2) begin
   repeat (2) begin
    fork out = #20 v; join_none
    #3 v = v + 1;
   end
  end
 endtask
 initial begin AA(10); #100 $finish; end"#,
        &["20 out 10", "23 out 11", "26 out 12", "29 out 13"],
    );
}

/// `repeat (33) repeat (32)`: 1,056 copies of the arm, more than `REPEAT_UNROLL_CAP` (1,024,
/// the cap of ONE repeat). Every copy has its own slot: the 1,025th on shared a module
/// variable, and the second activation's value was printed for the first one's (`id 0 m 20`).
/// Expected lines: verilator 5.054 (`tri.py --vl always`).
#[test]
fn nested_repeats_past_the_unroll_cap() {
    prints(
        r#" int m[2];
 task automatic AA(input int id, input int v);
  repeat (33) repeat (32) begin
   fork m[id] = #2 v; join_none
   #3;
  end
  $display("id %0d m %0d", id, m[id]);
 endtask
 initial AA(0, 10);
 initial begin #1; AA(1, 20); end"#,
        &["id 0 m 10", "id 1 m 20"],
    );
}

/// Two activations of `repeat (2) repeat (2)` whose arms overlap (the first copy of the second
/// activation waits while the first one's copies are written): the slots of the copies are the
/// PRODUCT of the counts, not the count of the innermost repeat. Expected lines: verilator 5.054.
#[test]
fn two_activations_of_nested_repeats_round_the_arm() {
    prints(
        r#" int o[2];
 always @(o[0]) $display("%0t a %0d", $time, o[0]);
 always @(o[1]) $display("%0t b %0d", $time, o[1]);
 task automatic AA(input int w, input int v);
  repeat (2) repeat (2) begin
   fork o[w] = #20 v; join_none
   #3 v = v + 1;
  end
 endtask
 initial AA(0, 10);
 initial begin #1 AA(1, 100); #60 $finish; end"#,
        &[
            "20 a 10", "21 b 100", "23 a 11", "24 b 101", "26 a 12", "27 b 102", "29 a 13",
            "30 b 103",
        ],
    );
}

/// A `for` outside, a `repeat (3)` inside the arm of a `fork .. join_none`: the arms of two turns are alive side by
/// side, and every copy has its own slot (the `repeat` is not round the `fork`, so this is not 48's case).
/// Expected lines: the released build's, worked out from IEEE 1800-2017 9.4.5 (each arm is a process that
/// evaluates, waits and assigns). Verilator 5.054 differs: it keeps one temp per written statement, so two arms
/// that wait at once share it (`10 y 17` for `10 y 14`).
#[test]
fn loop_outside_the_fork_with_a_repeat_inside_the_arm() {
    prints(
        r#" int y; int v;
 always @(y) $display("%0t y %0d", $time, y);
 task automatic AA();
  for (int i = 0; i < 2; i++) begin
   fork repeat (3) y = #5 v; join_none
   #7;
  end
 endtask
 initial begin v = 10; AA(); #60 $finish; end
 always #1 v = v + 1;"#,
        &[
            "5 y 10", "10 y 14", "12 y 16", "15 y 19", "17 y 21", "22 y 26",
        ],
    );
}

/// The same with a `while` outside and a `begin .. end` arm.
/// Expected lines: the released build's, worked out from IEEE 1800-2017 9.4.5 (each arm is a process that
/// evaluates, waits and assigns). Verilator 5.054 differs: it keeps one temp per written statement, so two arms
/// that wait at once share it (`10 y 17` for `10 y 14`).
#[test]
fn while_outside_the_fork_with_a_repeat_inside_the_arm() {
    prints(
        r#" int y; int v;
 always @(y) $display("%0t y %0d", $time, y);
 task automatic AA();
  int k; k = 0;
  while (k < 3) begin
   fork begin repeat (4) y = #4 v; end join_none
   #6 k++;
  end
 endtask
 initial begin v = 10; AA(); #60 $finish; end
 always #1 v = v + 1;"#,
        &[
            "4 y 10", "8 y 13", "10 y 15", "12 y 17", "14 y 19", "16 y 21", "18 y 23", "20 y 25",
            "22 y 27", "24 y 29", "28 y 33",
        ],
    );
}

/// The same with a `join_any` (the first arm to end releases the parent) and a second arm of `#7`.
/// Expected lines: the released build's, worked out from IEEE 1800-2017 9.4.5 (each arm is a process that
/// evaluates, waits and assigns). Verilator 5.054 differs: it keeps one temp per written statement, so two arms
/// that wait at once share it (`10 y 17` for `10 y 14`).
#[test]
fn join_any_outside_the_loop_of_the_arm() {
    prints(
        r#" int y; int v;
 always @(y) $display("%0t y %0d", $time, y);
 task automatic AA();
  for (int i = 0; i < 3; i++) begin
   fork repeat (3) y = #5 v; #7; join_any
  end
 endtask
 initial begin v = 10; AA(); #60 $finish; end
 always #1 v = v + 1;"#,
        &[
            "5 y 10", "10 y 14", "12 y 16", "15 y 19", "17 y 21", "19 y 23", "22 y 26", "24 y 28",
            "29 y 33",
        ],
    );
}

/// The same with a `foreach` outside.
/// Expected lines: the released build's, worked out from IEEE 1800-2017 9.4.5 (each arm is a process that
/// evaluates, waits and assigns). Verilator 5.054 differs: it keeps one temp per written statement, so two arms
/// that wait at once share it (`10 y 17` for `10 y 14`).
#[test]
fn foreach_outside_the_fork_with_a_repeat_inside_the_arm() {
    prints(
        r#" int y; int v;
 always @(y) $display("%0t y %0d", $time, y);
 int q[3];
 task automatic AA();
  foreach (q[i]) begin
   fork repeat (2) y = #5 v; join_none
   #8;
  end
 endtask
 initial begin v = 10; AA(); #60 $finish; end
 always #1 v = v + 1;"#,
        &[
            "5 y 10", "10 y 14", "13 y 17", "18 y 22", "21 y 25", "26 y 30",
        ],
    );
}

/// Two arms of one `fork .. join` that write through the same argument-free macro (the same text, so the same
/// source span in both arms), the second starting 2 later, in `repeat (3)`. The copies of both arms are written
/// side by side and each has its own slot. `v` changes at 1, 3, 6, 8, 11, 13 (never at a sample). Expected, by
/// hand: the first arm samples v at 0, 5, 10 (1, 3, 5) and writes at 5, 10, 15; the second samples at 2, 7, 12
/// (2, 4, 6) and writes at 7, 12, 17. The same lines on iverilog 13.0, verilator 5.054, the released build and
/// the build before this commit.
#[test]
fn two_arms_of_one_fork_through_one_macro() {
    prints(
        r#" int y; int v;
 always @(y) $display("%0t y %0d", $time, y);
`define S y = #5 v;
 task automatic AA();
  fork
   repeat (3) `S
   begin #2; repeat (3) `S end
  join
 endtask
 initial begin v = 1; #1 v = 2; #2 v = 3; #3 v = 4; #2 v = 5; #3 v = 6; #2 v = 7; end
 initial begin AA(); #60 $finish; end"#,
        &["5 y 1", "7 y 2", "10 y 3", "12 y 4", "15 y 5", "17 y 6"],
    );
}

/// A whole source (a package and a module) prints `want` on the three back ends.
fn prints_source(src: &str, want: &[&str]) {
    for backend in ["native", "interp", "vm"] {
        let (ok, got, err) = run(src, backend);
        assert!(ok && !err.contains("error["), "{backend}:\n{err}");
        assert_eq!(got, want, "{backend}");
    }
}

/// A package task's `repeat (N)` counts the PACKAGE's `N` (4), not the module's (2): the walk
/// that reserves the slots folds the count under the constants the body is lowered with
/// (R10-107). With 2 slots the 3rd and 4th copies of both calls shared a module variable.
/// Each call prints what it prints alone (a call shares nothing with the other). Expected
/// lines: verilator 5.054.
#[test]
fn a_package_task_counts_its_own_constant() {
    prints_source(
        r#"package p; int m[4]; localparam int N = 4;
 task automatic t(input int v, input int id);
  repeat (N) begin fork begin m[id] = #2 v; $display("%0t id %0d m %0d", $time, id, m[id]); end join_none #5 v = v + 1; end
 endtask
endpackage
module top; localparam int N = 2; import p::t;
 initial t(10, 0);
 initial begin #1; t(100, 1); end
 initial #400 $finish;
endmodule
"#,
        &[
            "2 id 0 m 10",
            "3 id 1 m 100",
            "7 id 0 m 11",
            "8 id 1 m 101",
            "12 id 0 m 12",
            "13 id 1 m 102",
            "17 id 0 m 13",
            "18 id 1 m 103",
        ],
    );
}

/// The count is an enum label of the task's own body (`B3` = 3): the walk reads it under the
/// body's labels (R10-107). Expected lines: verilator 5.054.
#[test]
fn a_count_that_is_a_label_of_the_body() {
    prints_source(
        r#"module top; int m[4];
 task automatic t(input int v, input int id); typedef enum int {B0, B1, B2, B3} b_t;
  repeat (B3) begin fork begin m[id] = #2 v; $display("%0t id %0d m %0d", $time, id, m[id]); end join_none #5 v = v + 1; end
 endtask
 initial t(10, 0);
 initial begin #1; t(100, 1); end
 initial #400 $finish;
endmodule
"#,
        &[
            "2 id 0 m 10",
            "3 id 1 m 100",
            "7 id 0 m 11",
            "8 id 1 m 101",
            "12 id 0 m 12",
            "13 id 1 m 102",
        ],
    );
}

/// The package's `N` = 2 is the count, the module's `N` = 400 is not: `repeat (N) repeat (N)` is
/// 4 copies, not 160,000 slots (E3009 on a right program). Expected lines: verilator 5.054.
#[test]
fn a_package_count_is_not_the_modules() {
    prints_source(
        r#"package p; localparam int N = 2;
 task automatic t(input int v, input int id);
  repeat (N) repeat (N) begin
   fork begin int z; z = #20 v; $display("%0t id %0d z %0d", $time, id, z); end join_none
   #5 v = v + 1;
  end
 endtask
endpackage
module top; localparam int N = 400; import p::t;
 initial t(10, 0);
endmodule
"#,
        &[
            "20 id 0 z 10",
            "25 id 0 z 11",
            "30 id 0 z 12",
            "35 id 0 z 13",
        ],
    );
}
