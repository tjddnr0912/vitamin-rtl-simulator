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
