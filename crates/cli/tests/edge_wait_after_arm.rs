//! An event control waits for an edge that comes AFTER the wait began (IEEE 1800-2017
//! §9.4.2), in the time step of an edge as anywhere else.
//!
//! The mechanism (`sim-engine/src/sched/arm_point.rs`): every change and every edge of a net is
//! stamped with the run's change sequence, a wait records the sequence it began at, and it takes
//! a later event only. Until then the edges of a batch went to every edge wait armed by the end
//! of the batch.
//!
//! The exception is a TIED edge, made by a body whose order against the waiting one nothing
//! fixes (`Scheduler::tied`): vita ran the writer first, an oracle let the wait begin first,
//! so the wait takes what its batch has made so far. `not_yet` holds the forms where both
//! oracles go the other way.
//!
//! In a design in which a delay can be zero or a clocked body can wake somebody at once, and in one
//! with a `fork` (`wake_order_modes.rs`), an edge wait still takes every edge of its batch: the cells
//! with an "in one class" note, `a_design_with_a_fork_takes_every_edge_of_its_batch` and the last of
//! `not_yet` (backlog: `one-class-design-runs-ahead-of-its-bench`, `fork-arm-takes-past-edge`).
//!
//! Oracles: iverilog 13.0 and verilator 5.054, each cell run on both; where they part the test
//! says whose answer is pinned. Every cell runs on all three backends.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn vita_on(src: &str, backend: &str) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_ewaa_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(&path)
        .args(["--backend", backend])
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "backend {backend} failed on:\n{src}\n{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
        .collect();
    lines.join("|")
}

/// A clock, `s` with its copy `w`, and `body`. `s` is 0 at the start and moves on its own from 23 on:
/// a wait that took an edge of `body` prints its time, one that missed it prints 23 or 24.
fn frame(body: &str) -> String {
    format!(
        "`timescale 1ns/1ns
module top; reg clk = 0, s = 0, z = 0; wire w; assign w = s; always #5 clk = ~clk;
{body}
initial begin #23 s = 0; #1 s = 1; #1 s = 0; #1 s = 1; end
initial #40 $finish; endmodule
"
    )
}

fn check(cells: &[(&str, &str)]) {
    for (src, want) in cells {
        for b in ["interp", "vm", "native"] {
            assert_eq!(vita_on(src, b), *want, "backend {b}, design:\n{src}");
        }
    }
}

#[test]
fn a_wait_that_begins_after_the_edge_takes_the_next_one() {
    // `@(negedge clk); #5; @(posedge clk);`: the `#5` was scheduled after the clock's own delay, so
    // the wait begins after the edge at 15 and goes on at 25. Both oracles. Until this rule: 15,
    // 15, 5, `56 3`, `25 35`, `late 5`, `saw 0`, `P 5 N 5`, `5 n 5`.
    check(&[
        // a1
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
"#,
            "25",
        ),
        // p13forever
        (
            r#"`timescale 1ns/1ns
module t; parameter P=10; logic clk; initial begin clk=0; forever #(P/2) clk=~clk; end initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
"#,
            "25",
        ),
        // same_FD_W
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; initial forever #5 clk=~clk; initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
"#,
            "15",
        ),
        // a4
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic v=0; int n=0; always @(posedge clk) if(v) n++; initial begin repeat(3) begin @(posedge clk); #1 v=1; #4; #5; @(posedge clk); #1 v=0; end $display("%0t %0d",$time,n); $finish; end endmodule
"#,
            "86 6",
        ),
        // q9rep
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic a; initial begin @(negedge clk); #5; repeat(2) @(posedge clk); $display("%0t",$time); #5; #5; a = @(posedge clk) 1; $display("%0t",$time); $finish; end endmodule
"#,
            "35|55",
        ),
        // q2late
        (
            r#"`timescale 1ns/1ns
module t; reg r=0; initial #5 r=1; initial begin #5 @(posedge r); $display("late %0t",$time); end initial #20 $finish; endmodule
"#,
            "",
        ),
        // q4t0
        (
            r#"`timescale 1ns/1ns
module t; reg clk; initial clk=1; initial begin @(posedge clk); $display("saw %0t",$time); end initial #20 $finish; endmodule
"#,
            "",
        ),
        // q6mix
        (
            r#"`timescale 1ns/1ns
module t; reg c=0; initial begin #5 c=1; c=0; end initial begin #5 @(posedge c); $display("P %0t",$time); end initial begin #5 @(negedge c); $display("N %0t",$time); end initial #20 c=1; initial #30 $finish; endmodule
"#,
            "P 20",
        ),
        // m3, in one class (iverilog: 5)
        (
            r#"`timescale 1ns/1ns
module t; logic c=0; initial begin #5 c=1; #0 c=0; #0 c=1; end initial begin #5; @(posedge c) $display("%0t",$time); #0 @(negedge c) $display("n %0t",$time); end initial #30 $finish; endmodule
"#,
            "5|n 5",
        ),
    ]);
}

#[test]
fn an_always_that_returns_after_the_edge_waits_for_the_next_one() {
    // The event control of an `always` whose body suspended is a wait like any other: ten rounds
    // in 200, not nineteen. Both oracles. Until this rule: 19, 18, 9, 22.
    check(&[
        // a2
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; int n=0; always @(posedge clk) begin #5; #5; n=n+1; end initial #200 begin $display("%0d",n); $finish; end endmodule
"#,
            "10",
        ),
        // a3
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; int n=0; always @(negedge clk) begin #5; #5; n=n+1; end initial #200 begin $display("%0d",n); $finish; end endmodule
"#,
            "9",
        ),
        // m1
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; int n=0; logic d=0; always @(posedge clk) begin d<=~d; repeat(2) @(negedge clk); #5 n=n+1; end initial #200 begin $display("%0d",n); $finish; end endmodule
"#,
            "6",
        ),
        // m2
        (
            r#"`timescale 1ns/1ns
module t; logic c=0; int n=0; initial begin #5 c=1; c=0; c=1; #5 c=0; #5 c=1; end always @(posedge c) begin n++; #5; #5; n+=10; end initial #40 $display("%0d",n); endmodule
"#,
            "11",
        ),
        // p12always
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); int n=0; always @(posedge clk) begin #5; #5; n=n+1; end initial #200 begin $display("%0d",n); $finish; end endmodule
module t; logic clk=0; always #5 clk=~clk; c u(clk); endmodule
"#,
            "10",
        ),
        // lvl_copy_own, edge_copy_own: the body moves the source of the copy that it waits for, at
        // time 0. Until this rule: 2.
        (
            r#"`timescale 1ns/1ns
module top; reg s = 0, b = 0; wire w; assign w = s; integer n = 0;
always @(w) begin n = n + 1; @(posedge b); s = ~s; end
always @(w) b <= 1;
initial s <= 1;
initial #1 $display("%0d", n); initial #2 $finish; endmodule
"#,
            "1",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg s = 0, b = 0; wire w; assign w = s; integer n = 0;
always @(posedge w or negedge w) begin n = n + 1; @(posedge b); s = ~s; end
always @(w) b <= 1;
initial s <= 1;
initial #1 $display("%0d", n); initial #2 $finish; endmodule
"#,
            "1",
        ),
    ]);
}

#[test]
fn a_port_or_a_plain_assign_is_a_second_name_for_the_clock() {
    // The copy moves in the settle after the batch, but its edge is as old as the source's
    // (`After::began`). Both oracles, the last cell for a level wait. Until this rule: 15 for each.
    check(&[
        // p1port
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module t; logic clk=0; always #5 clk=~clk; c u(clk); endmodule
"#,
            "25",
        ),
        // p2port2
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module m(input wire clk); c u(clk); endmodule
module t; logic clk=0; always #5 clk=~clk; m u(clk); endmodule
"#,
            "25",
        ),
        // p4assign
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; wire w; assign w=clk; initial begin @(negedge w); #5; @(posedge w); $display("%0t",$time); $finish; end endmodule
"#,
            "25",
        ),
        // p8iface
        (
            r#"`timescale 1ns/1ns
interface i(input logic clk); logic a; endinterface
module t; logic clk=0; always #5 clk=~clk; i x(clk); initial begin @(negedge x.clk); #5; @(posedge x.clk); $display("%0t",$time); $finish; end endmodule
"#,
            "25",
        ),
        // p11lvlport
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin @(negedge clk); #5; @(clk); $display("%0t",$time); $finish; end endmodule
module t; logic clk=0; always #5 clk=~clk; c u(clk); endmodule
"#,
            "20",
        ),
    ]);
}

#[test]
fn waits_that_were_right_stay_right() {
    // A wait armed ahead of the edge in the same step, an edge an NBA makes, a `#0` between the
    // delay and the wait, a wait the design schedules ahead of its clock, a level wait. Both oracles.
    check(&[
        // q1stim
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic rst=1; initial begin #15; @(posedge clk); rst=0; $display("R %0t",$time); $finish; end endmodule
"#,
            "R 15",
        ),
        // q3early
        (
            r#"`timescale 1ns/1ns
module t; reg r=0; initial begin #5 @(posedge r); $display("early %0t",$time); end initial #5 r=1; initial #20 $finish; endmodule
"#,
            "early 5",
        ),
        // p10nba
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk<=~clk; initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
"#,
            "15",
        ),
        // q13zero
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; initial begin @(negedge clk); #5; #0; @(posedge clk); $display("%0t",$time); @(posedge clk); #10; @(posedge clk); $display("%0t",$time); $finish; end endmodule
"#,
            "25|45",
        ),
        // h5
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end always #5 clk=~clk; endmodule
"#,
            "5",
        ),
        // h7
        (
            r#"`timescale 1ns/1ns
module t; logic clk; initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end initial begin clk=0; forever #5 clk=~clk; end endmodule
"#,
            "5",
        ),
        // v4
        (
            r#"`timescale 1ns/1ns
module t; logic [1:0] v=0; always #5 v=v+1; initial begin @(negedge v); #5; #5; @(posedge v); $display("%0t",$time); #10; @(v); $display("%0t",$time); $finish; end endmodule
"#,
            "25|35",
        ),
        // q14prog
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; wire c1=clk; wire c2=c1; int n=0; always @(posedge c2) begin #10 n++; end initial #200 begin $display("%0d",n); $finish; end endmodule
"#,
            "19",
        ),
    ]);
}

#[test]
fn a_driver_that_computes_stays_on_iverilogs_side() {
    // `assign w = clk & en;`, `~clk`, one bit of a vector clock: iverilog 15 (5 for the
    // `always_comb`), verilator 25. An oracle split, left where it was.
    check(&[
        // p5and
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic en=1; wire w; assign w=clk&en; initial begin @(negedge w); #5; @(posedge w); $display("%0t",$time); $finish; end endmodule
"#,
            "15",
        ),
        // p6inv
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; wire w; assign w=~clk; initial begin @(posedge w); #5; @(negedge w); $display("%0t",$time); $finish; end endmodule
"#,
            "15",
        ),
        // p9comb
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic w; always_comb w=clk; initial begin @(negedge w); #5; @(posedge w); $display("%0t",$time); $finish; end endmodule
"#,
            "5",
        ),
        // v1
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module t; logic [3:0] ck=0; always #5 ck[2]=~ck[2]; c u(ck[2]); endmodule
"#,
            "15",
        ),
        // v2
        (
            r#"`timescale 1ns/1ns
module c(input logic [1:0] ck); wire clk=ck[1]; initial begin @(negedge clk); #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module t; logic [1:0] ck=0; always #5 ck=~ck; c u(ck); endmodule
"#,
            "15",
        ),
    ]);
}

#[test]
fn the_time_zero_start_order_of_two_scopes_costs_no_edge() {
    // `always #5 clk = ~clk;` in one scope, `initial begin #5; @(posedge clk); ..` in another: the
    // two started at time 0 and scheduled the same delay in the same batch, in an order IEEE
    // 1800-2017 4.7 leaves open. Both oracles give the wait the edge at 5. The last cell parts them:
    // inside one scope the declaration order stands, 15 as iverilog (verilator 5).
    check(&[
        // h1
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module t; logic clk=0; always #5 clk=~clk; c u(clk); endmodule
"#,
            "5",
        ),
        // h3
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; for(genvar i=0;i<1;i++) begin:b initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end end endmodule
"#,
            "5",
        ),
        // h4
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module t; logic clk=0; c u(clk); always #5 clk=~clk; endmodule
"#,
            "5",
        ),
        // child_AB_W
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
module t; logic clk; always begin clk=0; #5; clk=1; #5; end c u(clk); endmodule
"#,
            "5",
        ),
        // h6
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; initial begin #5; @(posedge clk); $display("%0t",$time); $finish; end endmodule
"#,
            "15",
        ),
    ]);
}

#[test]
fn bodies_that_kept_step_since_time_zero_are_still_tied() {
    // The same after two equal delays, and for a level wait. Both oracles.
    check(&[
        // alw_d2_child
        (
            r#"`timescale 1ns/1ns
module wt(input logic clk); logic a=0; task tt; #5; @(posedge clk); endtask initial begin #5; #5; @(negedge clk); $display("w %0t",$time); end endmodule
module top; logic clk=0; always #5 clk = ~clk; wt u(clk);
initial #60 $finish; endmodule
"#,
            "w 10",
        ),
        // level
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin #5; @(clk); $display("%0t", $time); $finish; end endmodule
module top; logic clk = 0; always #5 clk = ~clk; c u(clk); endmodule
"#,
            "5",
        ),
    ]);
}

#[test]
fn a_wait_takes_the_edge_of_a_body_the_same_event_woke() {
    // One event wakes the writer, which stands first, and the waiter. Both oracles let the wait
    // begin first, so it takes the edge. Here the waiter runs first too (`wake_group_order.rs`), or
    // the two are tied (`Scheduler::tied`). Else `done_hang` never ends. Both oracles.
    check(&[
        // divider
        (
            r#"`timescale 1ns/1ns
module top;
  reg clk = 0, clk2 = 0;
  always #5 clk = ~clk;
  always @(posedge clk) clk2 = ~clk2;
  initial begin @(posedge clk); $display("a %0t", $time); @(posedge clk2); $display("b %0t", $time); @(negedge clk2); $display("c %0t", $time); $finish; end
endmodule
"#,
            "a 5|b 5|c 15",
        ),
        // div_wf
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk;  reg s=0;
always @(posedge clk) s=~s;
initial begin #20; @(posedge clk); @(posedge s); $display("w %0t",$time); #11; @(posedge clk); @(posedge s); $display("x %0t",$time); end
initial #150 $finish; endmodule
"#,
            "w 25|x 45",
        ),
        // done_hang
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, done=0; integer c=0; always #5 clk=~clk;
always @(posedge clk) begin c=c+1; if(c==3) done=1; end
initial begin repeat(3) @(posedge clk); @(posedge done); $display("done %0t",$time); $finish; end
endmodule
"#,
            "done 25",
        ),
        // sib_req_ack
        (
            r#"`timescale 1ns/1ns
module dut(input clk, input req, output reg ack); initial ack=0; always @(posedge clk) ack=req; endmodule
module tb(input clk, output reg req, input ack); initial begin req=0; @(negedge clk); req=1; @(posedge clk); @(posedge ack); $display("ack %0t",$time); req=0; $finish; end initial #500 begin $display("timeout"); $finish; end endmodule
module top; reg clk=0; wire req,ack; always #5 clk=~clk; dut d(clk,req,ack); tb t(clk,req,ack); endmodule
"#,
            "ack 15",
        ),
        // ripple
        (
            r#"`timescale 1ns/1ns
module d0(input wire a, output wire y); reg q=0; assign y=q; always @(posedge a) q=~q; endmodule
module d1(input wire a, output wire y); reg q=0; assign y=q; always @(negedge a) q=~q; endmodule
module tb0(input wire clk, input wire s0, input wire s1, input wire cw);
initial begin #5;
  @(posedge cw);
  $display("T0.0 %0t",$time);
  @(negedge clk); @(negedge s0);
  $display("T0.1 %0t",$time);
  @(posedge s1);
  $display("T0.2 %0t",$time);
  #5; @(posedge cw);
  $display("T0.3 %0t",$time);
  @(posedge clk); @(posedge cw);
  $display("T0.4 %0t",$time);
  @(posedge clk); @(posedge cw);
  $display("T0.5 %0t",$time);
end
endmodule
module top;
reg clk=0;
wire s0;
wire s1;
wire cw=clk;
always begin #5 clk=1; #5 clk=0; end
d0 u0(clk,s0);
d1 u1(s0,s1);
tb0 t0(clk,s0,s1,cw);
initial #242 $finish;
endmodule
"#,
            "T0.0 5|T0.1 15|T0.2 15|T0.3 25|T0.4 45|T0.5 65",
        ),
        // always_comes_back
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; integer n = 0; always #5 clk = ~clk;
always @(posedge clk) s = ~s;
always @(posedge s) begin @(negedge s); @(posedge clk); n = n + 1; end
initial #202 begin $display("%0d", n); $finish; end endmodule
"#,
            "9",
        ),
        // earlier_write: tied, but the write is of an earlier batch
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; integer c = 0; always #5 clk = ~clk;
always @(posedge clk) begin c = c + 1; if (c == 1) s = 1; if (c == 4) s = 0; end
initial begin repeat (2) @(posedge clk); @(s); $display("s %0t", $time); $finish; end endmodule
"#,
            "s 35",
        ),
    ]);
}

#[test]
fn bodies_one_event_woke_stay_tied_over_equal_delays() {
    // Woken by one event, then the same delay from the same batch. Both oracles.
    check(&[
        // ord_multi
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk; reg a=0; 
always @(posedge clk) begin #5 a=~a; end
initial begin @(posedge clk); #5; @(posedge a); $display("a %0t",$time); #10; @(negedge a); $display("na %0t",$time); $finish; end
initial #300 $finish; endmodule
"#,
            "a 10|na 20",
        ),
        // ord_pulsegen
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,p=0; always #5 clk=~clk; 
always @(posedge clk) begin p=1; #10; p=0; end
initial begin @(posedge clk); #10; @(negedge p); $display("np %0t",$time); #20; @(posedge p); $display("pp %0t",$time); $finish; end
initial #300 $finish; endmodule
"#,
            "np 15|pp 35",
        ),
        // both_child
        (
            r#"`timescale 1ns/1ns
module a(input clk, output reg q); initial q=0; always @(posedge clk) begin #5; q=~q; end endmodule
module b(input clk, input q); initial begin @(posedge clk); #5; @(posedge q); $display("q %0t",$time); #10; @(negedge clk); $display("n %0t",$time); #20; @(q); $display("cq %0t",$time); end endmodule
module top; reg clk=0; wire q; always #5 clk=~clk; a ia(clk,q); b ib(clk,q); initial #300 $finish; endmodule
"#,
            "q 10|n 20|cq 40",
        ),
        // delayed_clk
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, dclk=0; always #5 clk=~clk; always @(posedge clk) begin #2 dclk=1; #5 dclk=0; end
initial begin @(posedge clk); #2; @(posedge dclk); $display("d %0t",$time); #20; @(posedge clk); #7; @(negedge dclk); $display("nd %0t",$time); $finish; end endmodule
"#,
            "d 7|nd 42",
        ),
    ]);
}

#[test]
fn a_wait_that_is_not_tied_to_the_writer_misses_its_edge() {
    // The writer runs ahead of the wait in both oracles: a delay that was scheduled in a later
    // batch, and the waiting body itself, which wrote `s` and waits for its copy. Until this rule: 15,
    // a5.
    check(&[
        // later_delay
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
initial begin @(posedge clk); #5; #5; s = 1; #8 s = 0; #8 s = 1; end
initial begin @(posedge clk); #7; #3; @(posedge s); $display("%0t", $time); $finish; end initial #60 $finish; endmodule
"#,
            "31",
        ),
        // self
        (
            &frame(r#"initial begin @(posedge clk); s = ~s; @(w); $display("a%0t", $time); end"#),
            "a23",
        ),
    ]);
}

#[test]
fn bodies_in_step_since_time_zero_in_one_scope_run_in_declaration_order() {
    // Both oracles run them so, and the wait misses the edge. Until this rule each took it.
    check(&[
        // procs_dl
        (
            &frame(
                r#"initial begin #7; s = ~s; end
initial begin #7; @(posedge s); $display("a%0t", $time); end"#,
            ),
            "a24",
        ),
        // procs_t0
        (
            &frame(
                r#"initial s = ~s;
initial begin @(posedge s); $display("a%0t", $time); end"#,
            ),
            "a24",
        ),
    ]);
}

#[test]
fn the_author_and_the_batch_of_an_edge_are_asked() {
    // `s` is forced, not its source; a level writer of another bit comes after the tied one; the
    // writer is woken by a named event; the waiting process wrote after the tied one. Both oracles;
    // each is main's answer.
    check(&[
        // C_frc_wx
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk; wire s; reg r=0; assign s=r;  always @(posedge clk) if(s) force s=0; else force s=1; initial begin @(posedge clk); @(posedge s); $display("w %0t",$time); end initial #150 $finish; endmodule
"#,
            "w 5",
        ),
        // other_bit
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0; reg [1:0] v = 0; always #5 clk = ~clk; always @(posedge clk) v[0] = ~v[0]; always @(clk) v[1] = clk;
initial begin @(posedge clk); @(posedge v); $display("w %0t", $time); $finish; end endmodule
"#,
            "w 5",
        ),
        // e_scoreb
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk; event sample; reg [7:0] cnt=0; reg full=0; always @(sample) begin cnt=cnt+1; if(cnt==3) full=1; end initial begin repeat(4) begin @(negedge clk); -> sample; end end initial begin repeat(3) @(sample); @(posedge full); $display("full %0t",$time); $finish; end initial #300 $finish; endmodule
"#,
            "full 30",
        ),
        // m41
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0; reg [1:0] s = 0; wire [1:0] w; assign w = s; always #5 clk = ~clk; always @(posedge clk) s[0] = ~s[0];
initial begin @(posedge clk); s[1] = ~s[1]; @(w); $display("a%0t", $time); $finish; end endmodule
"#,
            "a5",
        ),
    ]);
    // `a`'s last edge (change) was made by a tied body in an earlier batch: it says nothing of the
    // one of `b` in this. Both oracles; main n 2.
    check(&[
        // m37
        (
            r#"`timescale 1ns/1ns
module top; reg a = 0, b = 0; wire a2; assign a2 = ~a; int n = 0;
initial begin #5 a = 1; @(a2); #5; end
always @(posedge a or posedge b) begin n = n + 1; #5; end
initial begin #1; #9 b = 1; end
initial begin #20 $display("n %0d", n); $finish; end endmodule
"#,
            "n 1",
        ),
        // m40
        (
            r#"`timescale 1ns/1ns
module top; reg a = 0, b = 0; wire a2, w; assign a2 = ~a; assign w = b; int n = 0;
initial begin #5 a = 1; @(a2); #5; end
initial begin #1; #9 b = 1; end
initial begin #3; forever begin @(a or w); n = n + 1; #5; end end
initial begin #20 $display("n %0d", n); $finish; end endmodule
"#,
            "n 1",
        ),
    ]);
}

#[test]
fn a_tied_edge_is_taken_also_if_the_waiting_body_made_the_next_one() {
    // The simulators part: iverilog and main print these, verilator a23, a24.
    for (event, want) in [("w", "a5"), ("posedge w", "a5")] {
        let body = format!(
            r#"initial begin @(posedge clk); s = ~s; end
initial begin @(posedge clk); s = ~s; s = ~s; @({event}); $display("a%0t", $time); end"#
        );
        check(&[(&frame(&body), want)]);
    }
}

#[test]
fn another_word_of_an_array_does_not_date_the_copy_of_one() {
    // `assign c = m[1];`: `m[0]` rises before the wait, `m[1]` after it. Both oracles; an array keeps
    // no edges of its single words (`ArmCopies::edge_source`).
    check(&[
        // w1
        (
            r#"`timescale 1ns/1ns
module top; reg m [0:1]; wire c; assign c = m[1]; reg clk=0; always #5 clk=~clk;
initial begin m[0]=0; m[1]=0; #7 m[0]=1; m[0]=1; #0; end
initial begin #7; @(posedge c); $display("c %0t",$time); $finish; end
initial begin #7; #0; end
initial begin #4 #3 m[1]=1; end
initial #40 $finish; endmodule
"#,
            "c 7",
        ),
        // w5
        (
            r#"`timescale 1ns/1ns
module leaf(input [3:0] c, input integer k); initial begin #3; #2; #2; @(posedge c); $display("p%0d %0t",k,$time); end
initial begin #3; #2; #2; @(c); $display("l%0d %0t",k,$time); end endmodule
module top; reg [3:0] m [0:1]; leaf u(m[1],1);
initial begin m[0]=0; m[1]=0; #3; #4 m[0]=1; end
initial begin #3; #2; #1; #1 m[1]=1; #10 m[1]=0; #1 m[1]=1; end
initial #40 $finish; endmodule
"#,
            "p1 7|l1 7",
        ),
    ]);
}

#[test]
fn a_copy_that_a_force_moved_does_not_ask_its_source() {
    // `s` copies `r`, which rose before the wait began; the edge of `s` comes after it, from a `force`
    // and from a `release`. Both oracles.
    check(&[
        // m48
        (
            r#"`timescale 1ns/1ns
module top; reg r = 0; wire s; assign s = r;
initial begin force s = 0; #5 r = 1; end
initial begin #2; #3; @(posedge s); $display("a%0t", $time); end
initial begin #3; #2; force s = 1; #9 $display("end"); $finish; end endmodule
"#,
            "a5|end",
        ),
        // m49
        (
            r#"`timescale 1ns/1ns
module top; reg r = 0; wire s; assign s = r;
initial begin force s = 0; #1 r = 1; end
initial begin #2; #3; @(posedge s); $display("a%0t", $time); end
initial begin #3; #2; release s; #9 $display("end"); $finish; end endmodule
"#,
            "a5|end",
        ),
    ]);
}

#[test]
fn a_level_wait_on_a_copy_takes_the_moves_of_its_source_after_it_began() {
    // `@(w)` begins behind the move of `s`, `w`'s source: it misses the settle's move of `w` and takes
    // the next one, on a wait (main `a7 2` too) and on an `always` (main `r 7` too). An element of an
    // array waits in the same way (main `got 10 at 1`). `lvl_other` stands beside a tied writer. Both
    // oracles.
    check(&[
        // lvl_next, in one class (both oracles: a7 1)
        (
            r#"`timescale 1ns/1ns
module top; reg s = 0; wire w; assign w = s; int n = 0;
initial begin #7 s = 1; #0; #0 s = 0; end
initial begin #3; #2; #2; forever begin @(w); n = n + 1; $display("a%0t %0d", $time, n); end end
initial #20 $finish; endmodule
"#,
            "a7 1|a7 2",
        ),
        // lvl_other
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; wire w; assign w = s; always #5 clk = ~clk; always @(posedge clk) s = ~s;
initial begin @(posedge clk); @(w); $display("a%0t", $time); $finish; end endmodule
"#,
            "a5",
        ),
        // lvl_always
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; wire w; assign w = s; always #3 clk = ~clk;
always @(w) begin $display("r %0t", $time); #2; end
initial begin #5 s = 1; end
initial begin #4; #3; s = 0; end
initial begin #25 s = 1; #4 $finish; end endmodule
"#,
            "r 5|r 25",
        ),
        // o_word
        (
            r#"`timescale 1ns/1ns
module top; reg [7:0] m [0:1]; initial begin #1 m[1] = 8'h10; @(m[1]); $display("got %h at %0t", m[1], $time); end
initial begin #9 m[1] = 8'h20; #5 $finish; end endmodule
"#,
            "got 20 at 9",
        ),
    ]);
    // `c` copies `m[1]`; two others write `m[0]`, before the wait and after it. Both oracles.
    check(&[
        // m46b
        (
            r#"`timescale 1ns/1ns
module top; reg [7:0] m [0:1]; wire [7:0] c; assign c = m[1];
initial begin m[0] = 0; m[1] = 0; end
initial #5 m[0] = 1;
initial begin #2; #3; @(c); $display("a%0t", $time); end
initial begin #3; #2; m[0] = 2; end
initial begin #9 m[1] = 1; #1 $finish; end endmodule
"#,
            "a9",
        ),
    ]);
}

#[test]
fn equal_delays_from_one_step_are_tied_whichever_events_led_there() {
    // An `always_comb` costs vita a batch, a continuous assign none; the writer behind two assigns and
    // the wait behind an `always_comb` begin their delays in one step all the same. Both oracles.
    check(&[
        // two assigns against an `always_comb`
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,en=1,v=0; reg [1:0] st=0; logic done; wire go; 
always #5 clk=~clk;
always @(posedge clk) st<=st+1;
wire hit; assign hit=(st==1); assign go=hit&en;
always_comb done=(st==1);
always @(posedge go) #1 v=~v;
initial begin @(posedge done); #1; @(posedge v); $display("a%0t",$time); end
initial #113 $finish; endmodule
"#,
            "a6",
        ),
        // one assign
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,en=1,v=0; reg [1:0] st=0; logic done; wire go; 
always #5 clk=~clk;
always @(posedge clk) st<=st+1;
assign go=(st==1)&en;
always_comb done=(st==1);
always @(posedge go) #1 v=~v;
initial begin @(posedge done); #1; @(posedge v); $display("a%0t",$time); end
initial #113 $finish; endmodule
"#,
            "a6",
        ),
        // `always @(st)`
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,en=1,v=0; reg [1:0] st=0; logic done; wire go; 
always #5 clk=~clk;
always @(posedge clk) st<=st+1;
wire hit; assign hit=(st==1); assign go=hit&en;
always @(st) done=(st==1);
always @(posedge go) #1 v=~v;
initial begin @(posedge done); #1; @(posedge v); $display("a%0t",$time); end
initial #113 $finish; endmodule
"#,
            "a6",
        ),
        // `#0`
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,en=1,v=0; reg [1:0] st=0; logic done; wire go; 
always #5 clk=~clk;
always @(posedge clk) st<=st+1;
wire hit; assign hit=(st==1); assign go=hit&en;
always_comb done=(st==1);
always @(posedge go) #0 v=~v;
initial begin @(posedge done); #0; @(posedge v); $display("a%0t",$time); end
initial #013 $finish; endmodule
"#,
            "a5",
        ),
    ]);
}

#[test]
fn a_wait_behind_a_change_made_at_the_edge_before_it() {
    // One event wakes the body and the `always` that writes q. `@(q)` begins before the write
    // (`wake_group_order.rs`) and ends in the same step, so the body is at 10 behind it and waits from
    // 15 on for the edge at 25. Both oracles; main too, but for the cells with a "main" note.
    check(&[
        // a delay, then the wait
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, q=0; always #5 clk=~clk;
always @(negedge clk) q=~q;
initial begin @(negedge clk); @(q); #5; @(posedge clk); $display("a%0t",$time); $finish; end endmodule
"#,
            "a25",
        ),
        // another edge wait between them
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, q=0; always #5 clk=~clk;
always @(negedge clk) q=~q;
initial begin @(negedge clk); @(q); @(negedge clk); #5; @(posedge clk); $display("a%0t",$time); $finish; end endmodule
"#,
            "a35",
        ),
        // the edge came through a port
        (
            r#"`timescale 1ns/1ns
module w(input clk); reg q=0; always @(negedge clk) q=~q;
initial begin @(negedge clk); @(q); #5; @(posedge clk); $display("a%0t",$time); end endmodule
module top; reg clk=0; always #5 clk=~clk; w u(clk); initial #30 $finish; endmodule
"#,
            "a25",
        ),
        // the body makes an edge itself
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, q=0, s=0; always #5 clk=~clk;
always @(negedge clk) q=~q;
always @(negedge clk) begin #1 s=0; #1 s=1; #5 s=0; end
initial begin @(negedge clk); @(q); s=1; @(posedge s); #3; @(posedge clk); $display("a%0t",$time); $finish; end endmodule
"#,
            "a25",
        ),
        // the wait for any change of a copy
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, q=0, r=0; wire w; assign w=r; always #5 clk=~clk;
always @(negedge clk) q=~q;
initial #25 r=1;
initial begin @(negedge clk); @(q); #5; @(w); $display("a%0t",$time); $finish; end
initial #90 $finish; endmodule
"#,
            "a25",
        ),
        // twice, in one class (both oracles: b45)
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, q=0; always #5 clk=~clk;
always @(negedge clk) q=~q;
initial begin @(negedge clk); @(q); #5; @(posedge clk); $display("a%0t",$time); #5; #5; @(posedge clk); $display("b%0t",$time); $finish; end endmodule
"#,
            "a25|b35",
        ),
        // on a copy the wait takes the change of the tied writer (main: b10)
        (
            r#"`timescale 1ns/1ns
module w(input clk); initial begin #5; @(clk); $display("a%0t",$time); #5; @(clk); $display("b%0t",$time); end endmodule
module top; reg clk=0; always #5 clk=~clk; w u(clk); initial #24 $finish; endmodule
"#,
            "a5|b15",
        ),
        // no change beside `@(done)`: it ends three edges later in one class (both
        // oracles: a55)
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, done=0; reg [2:0] n=0; always #5 clk=~clk;
always @(negedge clk) begin n=n+1; done=(n==4); end
initial begin @(negedge clk); @(done); #5; @(posedge clk); $display("a%0t",$time); $finish; end endmodule
"#,
            "a45",
        ),
    ]);
}

#[test]
fn a_body_one_clock_later_reads_what_it_read_before() {
    // The body leaves out the edge at 15 and goes on at 25 and at 35. A body that waits runs before the
    // `always` of its edge (`wake_group_order.rs`), so it reads there what it read when it took the edge
    // at 15 and stood one clock earlier, behind the `always`. Both oracles; main too, but for the cells
    // with a "main" note.
    check(&[
        // a value that the `always` changes
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
always @(posedge clk) n=n+1;
initial begin @(negedge clk); #5; repeat(2) @(posedge clk); $display("n%0d",n); $finish; end endmodule
"#,
            "n3",
        ),
        // a value that the body changes for the `always`
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
reg en=1; reg [3:0] c=0;
always @(posedge clk) if(en) c=c+1;
initial begin @(negedge clk); #5; repeat(2) @(posedge clk); en=0; $display("c%0d",c); #1; $display("d%0d",c); $finish; end endmodule
"#,
            "c3|d3",
        ),
        // the order of the lines (main: the last `k` is missing)
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
always @(posedge clk) begin n=n+1; $display("k%0d",n); end
initial begin @(negedge clk); #5; repeat(2) @(posedge clk); $display("n%0d",n); $finish; end endmodule
"#,
            "k1|k2|k3|n3|k4",
        ),
        // `@(s)` begins before the write
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, s=0; always #5 clk=~clk;
always @(posedge clk) s=~s;
initial begin @(negedge clk); #5; repeat(2) @(posedge clk); @(s); $display("b%0t",$time); @(posedge clk); $display("c%0t",$time); $finish; end endmodule
"#,
            "b35|c45",
        ),
        // again and again
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, s=0; always #5 clk=~clk;
always @(posedge clk) s=~s;
initial begin repeat(3) begin @(negedge clk); #5; repeat(2) @(posedge clk); @(s); $display("b%0t",$time); end $finish; end endmodule
"#,
            "b35|b65|b95",
        ),
        // a named event
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; event e; always #5 clk=~clk;
always @(posedge clk) -> e;
initial begin @(negedge clk); #5; repeat(2) @(posedge clk); @(e); $display("b%0t",$time); $finish; end endmodule
"#,
            "b35",
        ),
        // the body changes the same variable
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
reg s=0; always @(posedge clk) s=~s;
initial begin @(negedge clk); #5; repeat(2) @(posedge clk); s=~s; @(s); $display("b%0t",$time); $finish; end endmodule
"#,
            "b35",
        ),
        // q moves between the two edges
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
reg q=0; always @(negedge clk) q=~q;
always @(posedge clk) n=n+1;
initial begin @(negedge clk); #5; @(posedge clk); @(q); @(posedge clk); $display("n%0d",n); $finish; end endmodule
"#,
            "n3",
        ),
        // `done` does not: the body goes on after the `always @*`
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
reg done=0; reg [3:0] y; always @(posedge clk) begin n<=n+1; if(n==4) done<=1; end
always @* y=n+3;
initial begin @(negedge clk); #5; @(posedge clk); @(posedge done); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t45 y8",
        ),
        // the edge that the body itself makes does not count
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
reg done=0; reg [3:0] y; always @(posedge clk) begin n<=n+1; if(n==4) done<=1; end
always @* y=n+3;
initial begin @(negedge clk); #5; @(posedge clk); done=1; done=0; @(posedge done); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t45 y8",
        ),
        // q moves, `done` does not
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
reg done=0; reg [3:0] y; always @(posedge clk) begin n<=n+1; if(n==4) done<=1; end
always @* y=n+3;
reg q=0; always @(negedge clk) q=~q;
initial begin @(negedge clk); #5; @(posedge clk); @(q); @(posedge done); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t45 y8",
        ),
        // x rose with the edge that is left out, not since
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,s=0,x=0; reg [3:0] n=0,y;
always #5 begin clk=~clk; if(clk) begin n=n+1; s=~s; if(s) x=~x; end end
always @* y=n+3;
initial begin #2; #3; @(posedge s); @(posedge x); @(posedge s); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t65 y10",
        ),
        // the same, all three through ports
        (
            r#"`timescale 1ns/1ns
module sub(input c,s,x, input [3:0] n); reg [3:0] y; always @* y=n+3; initial begin #2; #3; @(posedge s); @(posedge x); @(posedge s); $display("t%0t y%0d",$time,y); $finish; end endmodule
module top; reg clk=0,s=0,x=0; reg [3:0] n=0,y;
always #5 begin clk=~clk; if(clk) begin n=n+1; s=~s; if(s) x=~x; end end
always @* y=n+3;
sub u(clk,s,x,n); endmodule
"#,
            "t65 y10",
        ),
        // the edge is one of another net (main: `t25 y6`)
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,s=0,x=0; reg [3:0] n=0,y;
always #5 begin clk=~clk; if(clk) begin n=n+1; s=~s; if(s) x=~x; end end
always @* y=n+3;
initial begin @(negedge clk); #5; @(posedge clk); @(posedge s); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t45 y8",
        ),
        // `go` has not risen when the `always` returns
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,s=0,x=0; reg [3:0] n=0,y;
always #5 begin clk=~clk; if(clk) begin n=n+1; s=~s; if(s) x=~x; end end
always @* y=n+3;
reg go=0; reg [1:0] k=0; initial begin #1 go=1; #1 go=0; #39 go=1; end
always @(posedge go) begin k=k+1; if(k==1) begin #4; @(posedge s); end else begin @(posedge s); $display("t%0t y%0d",$time,y); $finish; end end endmodule
"#,
            "t45 y8",
        ),
        // x rose at 31, behind the edge of s at 25: the body waits for the same edge at 45
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,s=0,x=0; reg [3:0] n=0,y;
always #5 begin clk=~clk; if(clk) begin n=n+1; s=~s; end end
always @* y=n+3;
initial begin #31 x=1; #5 x=0; #5 x=1; end
initial begin #2; #3; @(posedge s); #8; @(posedge x); @(posedge s); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t45 y8",
        ),
        // the rise of x that the body itself made is none
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,s=0,x=0; reg [3:0] n=0,y;
always #5 begin clk=~clk; if(clk) begin n=n+1; s=~s; end end
always @* y=n+3;
initial #48 x=1;
initial begin #2; #3; @(posedge s); x=1; x=0; @(posedge x); @(posedge s); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t65 y10",
        ),
        // through a port
        (
            r#"`timescale 1ns/1ns
module sub(input c); reg [3:0] n=0; always @(posedge c) n=n+1;
initial begin @(negedge c); #5; @(posedge c); @(posedge c); $display("n%0d",n); $finish; end endmodule
module top; reg clk=0; always #5 clk=~clk; sub u(clk); endmodule
"#,
            "n3",
        ),
        // `@(q)` between the two
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0,q=0; reg [3:0] n=0,y;
always #5 begin if(!clk) n=n+1; clk=~clk; end
always @* y=n+3;
always @(negedge clk) q=~q;
initial begin @(negedge clk); @(q); #5; @(posedge clk); $display("t%0t y%0d",$time,y); $finish; end endmodule
"#,
            "t25 y6",
        ),
    ]);
}

#[test]
fn a_copy_that_a_force_or_a_release_names_is_dated_by_its_own_edge() {
    // The release, or the force, makes the edge of `w` after the wait began, though the source moved
    // before it. Both oracles.
    check(&[
        // a `release` in the step of the edge
        (
            r#"`timescale 1ns/1ns
module top; reg s=0; wire w; assign w=s;
initial begin #10 s=1; @(posedge w); $display("a%0t",$time); end
initial #10 release w;
initial force w=0;
initial begin #30 s=0; #10 s=1; end
initial #113 $finish; endmodule
"#,
            "a10",
        ),
        // a `force` in the step of the edge
        (
            r#"`timescale 1ns/1ns
module top; reg s=0,t=0; wire w; assign w=t;
initial begin #1 force w=s; end
initial begin #2 #8 t=1; end
initial begin #3 #7 @(posedge w) $display("a%0t",$time); end
initial begin #4 #6 s=1; #10 s=0; #10 s=1; end
initial #100 $finish; endmodule
"#,
            "a10",
        ),
    ]);
}

#[test]
fn a_design_with_a_fork_takes_every_edge_of_its_batch() {
    // It has one class (`wake_order_modes.rs`), so nothing asks when a wait began. That is right
    // where the body that made the edge and the waiting one were woken by one event, in arms, in
    // their parent and beside them. Both oracles; `not_yet` has the others.
    check(&[
        (
            r#"`timescale 1ns/1ns
module tb(input clk); initial begin #5; fork begin @(posedge clk); $display("g %0t", $time); end join $finish; end endmodule
module top; reg clk = 0; always #5 clk = ~clk; tb t(clk); endmodule
"#,
            "g 5",
        ),
        (
            r#"`timescale 1ns/1ns
module tb(input clk); initial begin fork #5; join @(posedge clk); $display("g %0t", $time); $finish; end endmodule
module top; reg clk = 0; always #5 clk = ~clk; tb t(clk); endmodule
"#,
            "g 5",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
always @(posedge clk) #2 s = ~s;
initial begin @(posedge clk); fork begin #2; @(posedge s); $display("w %0t", $time); $finish; end join end endmodule
"#,
            "w 7",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
always @(posedge clk) #2 s = ~s;
initial begin @(posedge clk); fork #2; join @(posedge s); $display("w %0t", $time); $finish; end endmodule
"#,
            "w 7",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, s=0; always #5 clk=~clk;
initial begin
  fork #1; #2; join
  fork
    begin @(posedge clk); @(posedge s); $display("arm1 %0t",$time); end
    begin @(posedge clk); s = 1; #20 s = 0; end
  join_any
  #60 $display("end %0t",$time); $finish; end
endmodule
"#,
            "arm1 5|end 65",
        ),
        (
            &frame(
                r#"initial begin @(posedge clk); fork s = ~s; join_none fork z = 1; join @(posedge s); $display("a%0t", $time); end"#,
            ),
            "a5",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0, z = 0; always #5 clk = ~clk;
initial begin @(posedge clk); fork s = ~s; join_none fork z = 1; #9; join_any @(posedge s); $display("a%0t", $time); end
initial begin #23 s = 0; #1 s = 1; #1 $finish; end endmodule
"#,
            "a5",
        ),
        (
            &frame(
                r#"initial begin @(posedge clk); fork s = ~s; join_none end
initial begin @(posedge clk); @(posedge s); $display("a%0t", $time); end"#,
            ),
            "a5",
        ),
        (
            &frame(
                r#"initial begin @(posedge clk); fork begin #2; s = ~s; end join_none fork z = 1; join #2; @(posedge s); $display("a%0t", $time); end"#,
            ),
            "a7",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg ck2=0; integer n=0; reg s=0; reg [3:0] v=0;
always @(posedge clk) fork begin #2; v[0]=~v[0]; end join_none
always #5 clk=~clk;
initial begin @(ck2); fork begin #2; @(posedge v[0]); $display("b%0t",$time); end #3; join end
always @* v[3]=clk;
always @(posedge clk) n<=n+1;
always @(posedge clk) ck2=~ck2;
initial #60 $finish; endmodule
"#,
            "b7",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg s = 0; reg clk = 0; always #7 clk = ~clk; initial begin @(posedge clk); fork s = ~s; join_none end
initial begin #2; #5; @(posedge s); $display("a%0t", $time); end
initial begin #23 s = 0; #1 s = 1; #1 $finish; end endmodule
"#,
            "a7",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk; reg s=0; reg x=0; always @(posedge clk) fork s=~s; join always @(posedge clk) fork x=~x; join_none initial begin @(posedge clk); @(posedge s); $display("w %0t",$time); end initial #150 $finish; endmodule
"#,
            "w 5",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk; reg a=0,b=0; integer c=0; always @(posedge clk) begin c=c+1; if(c==2) a=1; if(c==4) a=0; end initial begin fork begin repeat(3) @(posedge clk); b=1; end begin repeat(3) @(posedge clk); @(a or b); $display("w %0t",$time); end join end initial #100 $finish; endmodule
"#,
            "w 35",
        ),
        (
            r#"`timescale 1ns/1ns
module dut(input clk, input start, output reg done); integer n=0; initial done=0;
always @(posedge clk) if(start) begin n<=n+1; if(n==2) done<=1; end
endmodule
module top; reg clk=0,start=0,busy=0; wire done;
always #5 clk=~clk;
dut u(clk,start,done);
initial begin
  repeat(2) @(negedge clk);
  fork
    begin busy = 1; end
    begin @(posedge start); $display("start seen %0t",$time); @(posedge done); $display("done seen %0t",$time); end
  join_any
  start = 1;
  #60 $display("end %0t",$time); $finish;
end
endmodule
"#,
            "start seen 20|done seen 45|end 80",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg s=0,z=0;
task automatic mon; begin @(posedge s); $display("a%0t",$time); end endtask
initial begin #4; fork z=1; mon; join_any s=1; #20 s=0; #10 s=1; end
initial #60 $finish; endmodule
"#,
            "a4",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg s=0,z=0; wire w; assign w=s;
initial begin #4; fork z=1; begin #3; @(posedge w); $display("a%0t",$time); end join_any #3; s=1; #20 s=0; #10 s=1; end
initial #60 $finish; endmodule
"#,
            "a7",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, s=0; event e; always #5 clk=~clk;
always @(negedge clk) -> e;
initial begin @(negedge clk); @(e); #5; fork begin @(posedge clk); s=~s; end begin @(posedge s); $display("a%0t",$time); end join $finish; end endmodule
"#,
            "a25",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, q=0; always #5 clk=~clk;
always @(negedge clk) q=~q;
initial begin fork begin @(negedge clk); @(q); end #1; join #5; @(posedge clk); $display("a%0t",$time); $finish; end endmodule
"#,
            "a25",
        ),
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; reg [3:0] n=0; always #5 clk=~clk;
always @(posedge clk) n=n+1;
initial begin @(negedge clk); #5; @(posedge clk); fork begin @(posedge clk); $display("n%0d",n); end join $finish; end endmodule
"#,
            "n3",
        ),
    ]);
}

#[test]
fn not_yet() {
    // Main's answer, kept; both oracles print the second one (docs/backlog/frozen-silent-wrong.md,
    // from `level-wait-through-a-port-beside-its-writer` on, and `sibling-scopes-t0-edge`).
    let cells: &[(&str, &str, &str)] = &[
        // fork1_same
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, s=0; always #5 clk=~clk;
initial begin
  fork
    begin @(posedge clk); s = 1; #20 s = 0; end
    begin @(posedge clk); @(posedge s); $display("arm2 %0t",$time); end
  join_any
  #60 $display("end %0t",$time); $finish; end
endmodule
"#,
            "arm2 5|end 65",
            "end 85",
        ),
        // l2
        (
            r#"`timescale 1ns/1ns
module c(input logic s, input logic clk); initial begin @(posedge clk); #3; @(s); $display("%0t", $time); $finish; end endmodule
module top; logic clk = 0, s = 0; always #5 clk = ~clk; initial begin @(posedge clk); #3 s = 1; #9 s = 0; end c u(s, clk); initial #40 $finish; endmodule
"#,
            "8",
            "17",
        ),
        // c_concat
        (
            r#"`timescale 1ns/1ns
module top; logic clk = 0; always #5 clk = ~clk; wire w; assign w = {clk};
initial begin @(negedge clk); #5; @(posedge w); $display("%0t", $time); $finish; end endmodule
"#,
            "15",
            "25",
        ),
        // genc
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; if(1) begin:g initial forever #5 clk=~clk; end initial begin #5; @(posedge clk); $display("w %0t",$time); end initial #100 $finish; endmodule
"#,
            "w 5",
            "w 15",
        ),
        // equal delays behind different logic
        (
            r#"`timescale 1ns/1ns

module top; reg clk=0,r=0,en=1,sel=0; logic q; wire g;
always #5 clk=~clk;
assign g=clk&en;
initial forever begin @(posedge g); #1; r=~r; end
initial begin @(posedge q); #1; @(posedge r); $display("a%0t",$time); @(posedge q); #1; @(negedge r); $display("b%0t",$time); end
always_comb q=clk;
initial #60 $finish; endmodule
"#,
            "a6|b16",
            "a26|b56",
        ),
        // a `release` before the wait
        (
            r#"`timescale 1ns/1ns
module top; reg s=0; wire w; assign w=s;
initial #10 release w;
initial begin #10 s=1; @(posedge w); $display("a%0t",$time); end
initial begin #30 s=0; #10 s=1; end
initial force w=0;
initial #113 $finish; endmodule
"#,
            "a10",
            "a40",
        ),
        // an arm that begins behind the edge of its parent, in a design with a `fork`
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0,req=0; initial begin #1 clk=1; req=1; fork begin @(posedge clk) req=0; $display("arm %0t",$time); end join_none #5 clk=0; #5 clk=1; #1 $finish; end endmodule
"#,
            "arm 1",
            "arm 11",
        ),
        // a delay that ends on the edge, then the wait, in arms
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; task automatic tk(int k); #5; @(posedge clk); $display("%0d %0t",k,$time); endtask initial begin @(negedge clk); tk(1); @(negedge clk); fork tk(2); tk(3); join $finish; end endmodule
"#,
            "1 15|2 25|3 25",
            "1 25|2 45|3 45",
        ),
        // a parent that writes behind its `join`
        (
            &frame(
                r#"initial begin @(posedge clk); fork #2; join s = ~s; end
initial begin @(posedge clk); #1; #1; @(posedge s); $display("a%0t", $time); end"#,
            ),
            "a7",
            "a24",
        ),
        // delays from two steps
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
initial begin @(posedge clk); fork begin #4; s = ~s; end join_none end
initial begin #6; #3; @(posedge s); $display("a%0t", $time); end
initial begin #23 s = 0; #1 s = 1; #1 $finish; end endmodule
"#,
            "a9",
            "a24",
        ),
        // behind a `#0`
        (
            r#"`timescale 1ns/1ns
module top; reg s=0;
initial begin fork begin #1; #1; s=~s; end join_none fork begin #0; end join #1; #1; @(posedge s); $display("a%0t",$time); end
initial begin #23; s=0; #1; s=1; end
initial #40 $finish; endmodule
"#,
            "a2",
            "a24",
        ),
        // the arm of `a <= @(ev) b;`
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic a=0; initial begin @(negedge clk); #5; a <= @(posedge clk) 1; #40 $finish; end always @(a) $display("a %0d %0t",a,$time); endmodule
"#,
            "a 1 15",
            "a 1 25",
        ),
        // an arm of `join_none`, and its parent goes on
        (
            r#"`timescale 1ns/1ns
module t; logic c=0,a=0; initial begin #1; fork begin @(posedge c) $display("k %0t",$time); end join_none c = 1; #1 c=0; #1 c=1; #1 $finish; end endmodule
"#,
            "k 1",
            "k 3",
        ),
    ];
    for (src, vita, oracles) in cells {
        assert_ne!(vita, oracles);
        check(&[(src, vita)]);
    }
}

#[test]
fn a_nonblocking_event_assign_takes_an_edge_behind_it() {
    // IEEE 1800-2017 9.4.5: `a <= @(posedge c) 1; c = 1;` takes that edge, though its arm runs only
    // after the body yields. iverilog and verilator (n5: verilator alone). An edge before the
    // statement is not its event: `not_yet`.
    check(&[
        // n2
        (
            r#"`timescale 1ns/1ns
module t; logic c=0; logic a=0; initial begin #1; a <= @(posedge c) 1; c = 1; #1 c=0; #1 c=1; end always @(a) $display("a %0d %0t",a,$time); initial #40 $finish; endmodule
"#,
            "a 1 1",
        ),
        // n5
        (
            r#"`timescale 1ns/1ns
module t; logic c=0,e=1,a=0; initial begin #1; a <= @(posedge c iff e) 1; c = 1; #1 c=0; #1 c=1; end always @(a) $display("a %0d %0t",a,$time); initial #40 $finish; endmodule
"#,
            "a 1 1",
        ),
        // n7
        (
            r#"`timescale 1ns/1ns
module t; logic c=0; int a=0; task automatic k(int v); a <= @(posedge c) v; c = 1; #1; endtask initial begin #1; k(7); #1 c=0; #1 c=1; end always @(a) $display("a %0d %0t",a,$time); initial #40 $finish; endmodule
"#,
            "a 7 1",
        ),
        // tied: a wait of the assigning body itself would take the edge
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0, a = 0; always #5 clk = ~clk; always @(posedge clk) s = ~s;
initial begin @(posedge clk); a <= @(posedge s) 1; end always @(a) $display("a %0t", $time); initial #60 $finish; endmodule
"#,
            "a 5",
        ),
    ]);
}

#[test]
fn a_clocking_block_event_comes_after_its_clock() {
    // IEEE 1800-2017 14.13: the event of the block is triggered in the Observed region, so a wait that
    // begins after the clock edge of its own time step still takes it. verilator (iverilog has no
    // clocking blocks).
    check(&[
        // q12cb
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic d=0; clocking cb @(posedge clk); input d; endclocking initial begin @(negedge clk); #5; @(cb); $display("%0t",$time); $finish; end endmodule
"#,
            "15",
        ),
        // k1
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic d=0; clocking cb @(posedge clk); input d; endclocking int n=0; always @(cb) begin #5; #5; n=n+1; end initial #200 begin $display("%0d",n); $finish; end endmodule
"#,
            "19",
        ),
        // k4
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); logic d=0; clocking cb @(posedge clk); input d; endclocking initial begin @(negedge clk); #5; @(cb); $display("%0t",$time); #10 @(cb); $display("%0t",$time); $finish; end endmodule
module t; logic clk=0; always #5 clk=~clk; c u(clk); endmodule
"#,
            "15|25",
        ),
    ]);
}
