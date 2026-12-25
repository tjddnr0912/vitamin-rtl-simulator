//! An event control waits for an edge that comes AFTER the wait began (IEEE 1800-2017
//! §9.4.2), in the time step of an edge as anywhere else.
//!
//! The mechanism: every edge of a watched net is stamped with the run's change sequence, per
//! kind (`SimState::last_edge_seq`, `DirtyChannel::last_edge_seq`), a wait records the
//! sequence it began at, and it fires on a later edge only. Until then the edges of a batch
//! went to every edge wait armed by the end of the batch.
//!
//! A wait beside a writer that one event woke with it is the one exception: vita runs the two in
//! declaration order, and where the writer stands first both oracles still let the wait begin
//! first, so it takes the edges its batch has made so far (`Scheduler::tied_writer`).
//!
//! Oracles: iverilog 13.0 and verilator 5.052, each cell run on both; where they part the test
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
    // 15, 5, `56 3`, `arm 1`, `25 35`, `late 5`, `saw 0`, `P 5 N 5`, `5 n 5`.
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
        // a5
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0,req=0; initial begin #1 clk=1; req=1; fork begin @(posedge clk) req=0; $display("arm %0t",$time); end join_none #5 clk=0; #5 clk=1; #1 $finish; end endmodule
"#,
            "arm 11",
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
        // m3
        (
            r#"`timescale 1ns/1ns
module t; logic c=0; initial begin #5 c=1; #0 c=0; #0 c=1; end initial begin #5; @(posedge c) $display("%0t",$time); #0 @(negedge c) $display("n %0t",$time); end initial #30 $finish; endmodule
"#,
            "5",
        ),
        // q7task
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; task automatic tk(int k); #5; @(posedge clk); $display("%0d %0t",k,$time); endtask initial begin @(negedge clk); tk(1); @(negedge clk); fork tk(2); tk(3); join $finish; end endmodule
"#,
            "1 25|2 45|3 45",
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
    ]);
}

#[test]
fn a_port_or_a_plain_assign_is_a_second_name_for_the_clock() {
    // The copy moves in the settle after the batch, but it is the source's edge: `Scheduler::
    // catch_up_copy`. Both oracles, the last cell for a level wait. Until this rule: 15 for each.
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
    // The same after two equal delays, in an arm of a `fork .. join`, in a parent its join resumed, in
    // the helper of `a <= @(ev) b;`, and for a level wait. Both oracles; `wait fork` splits them, 5 as
    // iverilog (verilator 15).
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
        // arm
        (
            r#"`timescale 1ns/1ns
module tb(input clk); initial begin #5; fork begin @(posedge clk); $display("g %0t", $time); end join $finish; end endmodule
module top; reg clk = 0; always #5 clk = ~clk; tb t(clk); endmodule
"#,
            "g 5",
        ),
        // joined
        (
            r#"`timescale 1ns/1ns
module tb(input clk); initial begin fork #5; join @(posedge clk); $display("g %0t", $time); $finish; end endmodule
module top; reg clk = 0; always #5 clk = ~clk; tb t(clk); endmodule
"#,
            "g 5",
        ),
        // alw_jf_child
        (
            r#"`timescale 1ns/1ns
module wt(input logic clk); logic a=0; task tt; #5; @(posedge clk); endtask initial begin fork #5; join @(posedge clk); $display("w %0t",$time); end endmodule
module top; logic clk=0; always #5 clk = ~clk; wt u(clk);
initial #60 $finish; endmodule
"#,
            "w 5",
        ),
        // helper
        (
            r#"`timescale 1ns/1ns
module tb(input clk); reg a = 0;
  initial begin #5 a <= @(posedge clk) 1; end
  always @(a) $display("a %b %0t", a, $time);
endmodule
module top; reg clk = 0; always #5 clk = ~clk; tb t(clk); initial #40 $finish; endmodule
"#,
            "a 1 5",
        ),
        // alw_nb_child
        (
            r#"`timescale 1ns/1ns
module wt(input logic clk); logic a=0; task tt; #5; @(posedge clk); endtask initial begin #5; a <= @(posedge clk) 1; @(a); $display("w %0t",$time); end endmodule
module top; logic clk=0; always #5 clk = ~clk; wt u(clk);
initial #60 $finish; endmodule
"#,
            "w 5",
        ),
        // level
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin #5; @(clk); $display("%0t", $time); $finish; end endmodule
module top; logic clk = 0; always #5 clk = ~clk; c u(clk); endmodule
"#,
            "5",
        ),
        // wait_fork
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); initial begin fork #1; #5; join_any wait fork; @(posedge clk); $display("w %0t", $time); $finish; end endmodule
module top; logic clk = 0; always #5 clk = ~clk; c u(clk); endmodule
"#,
            "w 5",
        ),
    ]);
}

#[test]
fn a_wait_takes_the_edge_of_a_body_the_same_event_woke() {
    // One event wakes the writer, which stands first, and the waiter. vita runs them in declaration
    // order, both oracles let the wait begin first, so the wait takes the edge (`Scheduler::tied_writer`). When the wait was
    // only stamped, `done_hang` never ended. Both oracles.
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
        // level_divider
        (
            r#"`timescale 1ns/1ns
module top;
  reg clk = 0, clk2 = 0;
  always #5 clk = ~clk;
  always @(posedge clk) clk2 = ~clk2;
  initial begin @(posedge clk); $display("a %0t", $time); @(clk2); $display("b %0t", $time); $finish; end
endmodule
"#,
            "a 5|b 5",
        ),
        // lvl_flag
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, done=0; integer c=0; always #5 clk=~clk;
always @(posedge clk) begin c=c+1; if(c==3) done=1; end
initial begin repeat(3) @(posedge clk); @(done); $display("done %0t",$time); $finish; end
initial #400 begin $display("timeout"); $finish; end
endmodule
"#,
            "done 25",
        ),
        // evt_tick
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0; always #5 clk=~clk; event tk; always @(posedge clk) ->tk; initial begin @(posedge clk); @(tk); $display("t %0t",$time); $finish; end endmodule
"#,
            "t 5",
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
fn bodies_one_event_woke_stay_tied_over_equal_delays_and_forks() {
    // Woken by one event, then the same delay from the same batch; an arm, and a parent its join
    // resumed. Both oracles.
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
        // arm
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
always @(posedge clk) #2 s = ~s;
initial begin @(posedge clk); fork begin #2; @(posedge s); $display("w %0t", $time); $finish; end join end endmodule
"#,
            "w 7",
        ),
        // joined
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
always @(posedge clk) #2 s = ~s;
initial begin @(posedge clk); fork #2; join @(posedge s); $display("w %0t", $time); $finish; end endmodule
"#,
            "w 7",
        ),
    ]);
}

#[test]
fn a_wait_that_is_not_tied_to_the_writer_misses_its_edge() {
    // The writer runs ahead of the wait in both oracles: a delay that was scheduled later, a
    // level-sensitive writer, and an arm of `join_none`, which starts on its own. The last one splits
    // them, 25 as iverilog (verilator 5).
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
        // level_writer
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, q = 0; always #5 clk = ~clk;
always @(clk) q = clk;
initial begin @(posedge clk); @(posedge q); $display("%0t", $time); $finish; end endmodule
"#,
            "15",
        ),
        // join_none
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, s = 0; always #5 clk = ~clk;
always @(posedge clk) s = ~s;
initial begin @(posedge clk); fork begin @(posedge s); $display("arm %0t", $time); $finish; end join_none end endmodule
"#,
            "arm 25",
        ),
    ]);
}

#[test]
fn the_arms_of_one_process_run_in_source_order() {
    // Two arms that one event woke, or an arm and its parent, are not tied: both oracles run them in
    // source order. The native back end took the arms of a second `fork` last to first. Both oracles, but for
    // `fork_twice` (iverilog never ends its first `check`) and `other_order` (iverilog misses the edge):
    // verilator.
    check(&[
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
            "end 85",
        ),
        // fork_drvmon
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, v=0; reg [7:0] d=0; integer i; always #5 clk=~clk;
initial begin
  for(i=0;i<3;i=i+1) fork
      begin @(posedge clk); d = d+1; v = 1; #12 v = 0; end
      begin @(posedge clk); @(posedge v); $display("mon %0d %0t",d,$time); end
      begin repeat(4) @(posedge clk); end
    join_any
  #100 $display("end %0t",$time); $finish; end
endmodule
"#,
            "mon 2 25|mon 3 45|end 157",
        ),
        // arm_after_parent
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, c = 0; always #5 clk = ~clk;
initial begin @(posedge clk); c = 1; fork begin @(posedge c); $display("arm %0t", $time); end join $finish; end
initial begin #20 c = 0; #7 c = 1; end initial #60 $finish; endmodule
"#,
            "arm 27",
        ),
        // parent_after_arm
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0, c = 0; always #5 clk = ~clk;
initial begin @(posedge clk); fork c = 1; join @(posedge c); $display("par %0t", $time); $finish; end
initial begin #20 c = 0; #7 c = 1; end initial #60 $finish; endmodule
"#,
            "par 27",
        ),
        // fork2_apart_r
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
        // fork_twice
        (
            r#"`timescale 1ns/1ns
module top; reg clk=0, v=0; reg [7:0] d=0; always #5 clk=~clk;
task automatic check(input integer k); begin @(posedge clk); @(posedge v); $display("check %0d d=%0d %0t",k,d,$time); end endtask
task automatic drive(input [7:0] x); begin @(posedge clk); d = x; v = 1; @(posedge clk); v = 0; end endtask
initial begin
  fork check(1); drive(8'd11); join
  fork check(2); drive(8'd22); join
  fork check(3); drive(8'd33); join
  $display("done %0t",$time); $finish; end
initial #500 begin $display("timeout"); $finish; end
endmodule
"#,
            "check 1 d=11 5|check 2 d=22 25|check 3 d=33 45|done 55",
        ),
        // second_fork
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0; always #5 clk = ~clk;
  task automatic t(input int k); @(posedge clk); $display("t%0d %0t", k, $time); endtask
  initial begin fork #1; #2; join fork t(3); t(4); join $finish; end
endmodule
"#,
            "t3 5|t4 5",
        ),
        // second_fork_wait
        (
            r#"`timescale 1ns/1ns
module top; reg clk = 0; always #5 clk = ~clk;
  int tick = 0, tl = 1000;
  always @(posedge clk) tick = tick + 1;
  initial begin
    fork #1; #2; join
    fork
      begin wait (tick >= 3); tl = 3; $display("a %0d", tick); end
      begin wait (tick >= 3); $display("b %0d %0d", tick, tl); end
      begin wait (tick >= tl); $display("c %0d", tick); end
    join_none
    #60 $finish;
  end
endmodule
"#,
            "a 3|b 3 3|c 3",
        ),
        // other_order
        (
            r#"`timescale 1ns/1ns
module top;
  reg c = 0, x = 0;
  initial begin #2 fork begin @(posedge c); x = 1; end join end
  initial begin #1 fork begin @(posedge c); @(posedge x); $display("hit %0t", $time); end join end
  initial begin #5 c = 1; #5 $display("end"); $finish; end
endmodule
"#,
            "hit 5|end",
        ),
    ]);
}

#[test]
fn a_nonblocking_event_assign_waits_from_the_assignment() {
    // IEEE 1800-2017 9.4.5: `a <= @(posedge c) 1; c = 1;` takes that edge, though its helper runs only
    // after the body yields; an edge before the statement is not its event, and a user's `fork`
    // arm begins to wait when it runs. iverilog and verilator (n5: verilator alone).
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
        // n3
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic a=0; initial begin @(negedge clk); #5; a <= @(posedge clk) 1; #40 $finish; end always @(a) $display("a %0d %0t",a,$time); endmodule
"#,
            "a 1 25",
        ),
        // n4
        (
            r#"`timescale 1ns/1ns
module t; logic clk=0; always #5 clk=~clk; logic a=0; initial begin @(negedge clk); #5; a <= repeat(2) @(posedge clk) 1; #60 $finish; end always @(a) $display("a %0d %0t",a,$time); endmodule
"#,
            "a 1 35",
        ),
        // x1
        (
            r#"`timescale 1ns/1ns
module t; logic c=0,a=0; initial begin #1; fork begin @(posedge c) $display("k %0t",$time); end join_none c = 1; #1 c=0; #1 c=1; #1 $finish; end endmodule
"#,
            "k 3",
        ),
        // port
        (
            r#"`timescale 1ns/1ns
module c(input logic clk); logic a = 0; initial begin @(negedge clk); #5; a <= @(posedge clk) 1; end always @(a) $display("a %0t", $time); endmodule
module top; logic clk = 0; always #5 clk = ~clk; c u(clk); initial #60 $finish; endmodule
"#,
            "a 25",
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
