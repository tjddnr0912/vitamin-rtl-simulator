//! An event control waits for an edge that comes AFTER the wait began (IEEE 1800-2017
//! §9.4.2), in the time step of an edge as anywhere else.
//!
//! The mechanism: every edge of a watched net is stamped with the run's change sequence, per
//! kind (`SimState::last_edge_seq`, `DirtyChannel::last_edge_seq`), a wait records the
//! sequence it began at, and it fires on a later edge only. Until then the edges of a batch
//! went to every edge wait armed by the end of the batch.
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
    // `always #5 clk = ~clk;` in one scope, `initial begin #5; @(posedge clk); ..` in another: both
    // delays were scheduled at time 0, in a start order IEEE 1800-2017 4.7 leaves open. Both oracles
    // give the wait the edge at 5 (`Scheduler::start_order_race`). The last cell is iverilog's
    // answer: inside one scope the declaration order stands (verilator 5).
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
