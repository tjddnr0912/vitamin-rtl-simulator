//! The order in which the bodies run that one event woke (IEEE 1800-2017 §4.7 leaves it open).
//!
//! The rule (`sim-engine/src/sched/wake_order.rs`): bodies that only compute values, then bodies
//! that wait, then every other body; the continuous assigns settle between two of these classes.
//! So a test bench that writes `@(posedge clk); en = 1;` reaches `always @(posedge clk) if (en) ..`
//! at that edge. In a design in which a clocked body can wake somebody at once or a delay can be
//! zero, and in one with a `fork`, declaration order decides alone (`wake_order_modes.rs` has more of
//! these), and so it did in every design until this rule: a design written before its bench saw `en`
//! one clock late.
//!
//! Oracles: iverilog 13.0 and verilator 5.054, each cell run on both. verilator keeps one order;
//! iverilog changes its own from edge to edge, so the cells that hold for both look at the first
//! edge only. Every cell runs on all three backends.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn vita_on(src: &str, backend: &str) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_wgo_{}_{n}.sv", std::process::id()));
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
    lines(&text)
}

fn lines(text: &str) -> String {
    let lines = text.lines();
    let lines: Vec<&str> = lines
        .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
        .collect();
    lines.join("|")
}

fn check(src: &str, want: &str) {
    for b in ["interp", "vm", "native"] {
        assert_eq!(vita_on(src, b), want, "backend {b}, design:\n{src}");
    }
}

/// A design that counts the clock edges at which `w` is 1, before a bench that sets `en` behind the
/// first edge. `w` follows `en` as `path` says. `n1`: the design saw `en` at that edge.
fn bench(path: &str) -> String {
    format!(
        "`timescale 1ns/1ns
module top; reg clk = 0; always #5 clk = ~clk; reg en = 0; reg [3:0] n = 0;
{path}
always @(posedge clk) if (w) n <= n + 1;
initial begin @(posedge clk); en = 1; #1 $display(\"n%0d\", n); $finish; end endmodule
"
    )
}

#[test]
fn a_bench_reaches_the_design_at_the_edge_it_waited_for() {
    // Both oracles. Until this rule: n0 for each.
    for path in [
        "wire w = en;",
        "wire w; assign w = en;",
        "wire w; bufif1 (w, en, 1'b1);",
        "wire w; assign w = en; assign w = 1'bz;",
        "wor w; assign w = en; assign w = 1'b0;",
        "if (1) begin : g wire w; assign w = top.en; end wire w; assign w = g.w;",
    ] {
        check(&bench(path), "n1");
    }
    // The design in a module of its own, two levels down, and written behind the bench.
    let dut = "module d(input clk, input en, output reg [3:0] n); initial n = 0;
always @(posedge clk) if (en) n <= n + 1; endmodule
module m(input clk, input en, output [3:0] n); d u(clk, en, n); endmodule";
    let go = "initial begin @(posedge clk); en = 1; #1 $display(\"n%0d\", n); $finish; end";
    let head = "module top; reg clk = 0, en = 0; wire [3:0] n; always #5 clk = ~clk;";
    for body in [
        format!("m u(clk, en, n); {go}"),
        format!("{go} m u(clk, en, n);"),
    ] {
        check(
            &format!("`timescale 1ns/1ns\n{dut}\n{head} {body} endmodule\n"),
            "n1",
        );
    }
}

#[test]
fn a_reset_of_one_clock_edge() {
    // Released with `=` on the edge, the design sees `rst` 0 there, as in verilator, which hides it:
    // its registers start at 0. iverilog: x or 3, by the order of the text. The other three resets
    // work in both; with two edges iverilog counts 3, for there it runs the design first.
    for (release, want) in [
        ("@(posedge clk); rst = 0;", "35 x"),
        ("@(posedge clk); rst <= 0;", "35 3"),
        ("repeat (2) @(posedge clk); rst = 0;", "45 4"),
        ("@(negedge clk); rst = 0;", "35 3"),
    ] {
        check(
            &format!(
                "`timescale 1ns/1ns
module d(input clk, input rst, output reg [3:0] q);
always @(posedge clk) if (rst) q <= 0; else q <= q + 1; endmodule
module top; reg clk = 0, rst; wire [3:0] q; always #5 clk = ~clk; d u(clk, rst, q);
initial begin rst = 1; {release} repeat (3) @(posedge clk); $strobe(\"%0t %0d\", $time, q);
#1 $finish; end endmodule
"
            ),
            want,
        );
    }
}

#[test]
fn a_textbook_bench_with_a_task() {
    // `send` writes `en` and `d` behind an edge. Both oracles; until this rule `25 first q3|26 q3 v1`:
    // each value one clock late.
    check(
        r#"`timescale 1ns/1ns
module dut(input clk, input rst, input en, input [3:0] d, output reg [3:0] q, output reg v);
always @(posedge clk or posedge rst) if(rst) begin q<=0; v<=0; end else begin v<=en; if(en) q<=d; end endmodule
module tb; reg clk=0, rst=1, en=0; reg [3:0] d=0; wire [3:0] q; wire v; dut u(clk,rst,en,d,q,v); always #5 clk=~clk;
task send(input [3:0] x); begin @(posedge clk); en=1; d=x; @(posedge clk); en=0; end endtask
initial begin #12 rst=0; send(3); #1 $display("%0t q%0d v%b",$time,q,v); $finish; end
initial begin wait(v); $display("%0t first q%0d",$time,q); end endmodule
"#,
        "15 first q3|26 q3 v0",
    );
}

#[test]
fn the_styles_of_a_clocked_body() {
    // Both oracles, first edge. A call of a task that cannot wait leaves the body where it is.
    // Until this rule: n0 for each.
    for (decl, body) in [
        ("", "n <= n + en;"),
        ("", "if (en) n = n + 1;"),
        ("task st; if (en) n <= n + 1; endtask", "begin st; end"),
        ("task automatic st; if (en) n <= n + 1; endtask", "begin st; end"),
        (
            "task automatic st(input integer k); if (k > 0) st(k - 1); else if (en) n <= n + 1; endtask",
            "begin st(2); end",
        ),
        ("", "case (en) 1: n <= n + 1; default: ; endcase"),
        ("", "begin if (en) n <= n + 1; if (n > 9) $display(\"late\"); end"),
    ] {
        check(
            &format!(
                "`timescale 1ns/1ns
module top; reg clk = 0; always #5 clk = ~clk; reg en = 0; reg [3:0] n = 0;
{decl}
always @(posedge clk) {body}
initial begin @(posedge clk); en = 1; #1 $display(\"n%0d\", n); $finish; end endmodule
"
            ),
            "n1",
        );
    }
}

/// `body` beside a clock that rises at 5, 15, ..
fn clocked(body: &str) -> String {
    format!(
        "`timescale 1ns/1ns
module top; reg clk = 0; always #5 clk = ~clk;
{body}
initial #60 $finish; endmodule
"
    )
}

#[test]
fn an_always_with_a_timing_control_runs_before_the_clocked_ones() {
    // What it writes behind the edge reaches them, as a bench's write does. Both oracles, first
    // edge. Until this rule: n0 for each.
    for body in [
        "begin s = 1; #3 s = 0; end",
        "begin s = 1; s = #3 0; end",
        "begin s = 1; s <= #3 0; end",
        "begin s = 1; @(negedge clk) s = 0; end",
        "begin s = 1; wait (!clk) s = 0; end",
        "begin s = 1; t; end",
        "begin s = 1; u; end",
        "if (n > 9) #3 s = 0; else s = 1;",
    ] {
        check(
            &clocked(&format!(
                "reg s = 0; integer n = 0; task automatic t; if (s) #3 s = 0; endtask
task automatic u; t; endtask
always @(posedge clk) if (s) n = n + 1;
always @(posedge clk) {body}
initial #9 $display(\"n%0d\", n);"
            )),
            "n1",
        );
    }
}

#[test]
fn a_clocked_body_that_writes_a_clock_runs_in_declaration_order() {
    // Two waits, one behind the other, and a body that divides the clock with `=`: a sensitivity
    // list depends on what it writes. Both oracles. With this body in the last class: x0, x0, ..,
    // and 5 for the last one.
    let waits = r#"initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); $display("x%b", x); end"#;
    let head = "reg x = 0, z = 0, a = 0; integer n = 0; always @(posedge clk)";
    for (body, list) in [
        ("x = ~x;", "always @(posedge x) n = n + 1;"),
        ("x = ~x;", "always @(x) if (x) n = n + 1;"),
        ("x = ~x;", "wire y = ~x; always @(negedge y) n = n + 1;"),
        (
            "x = ~x;",
            "reg y; always_comb y = ~x; always @(negedge y) n = n + 1;",
        ),
        (
            "tick;",
            "task tick; x = ~x; endtask always @(posedge x) n = n + 1;",
        ),
        (
            "tick;",
            "task automatic tick; x = ~x; endtask always @(posedge x) n = n + 1;",
        ),
        // `x` itself is no clock: the body that writes it writes one.
        ("begin z = ~z; x = z; end", "always @(posedge z) n = n + 1;"),
        (
            "begin z = ~z; x = z; end",
            "always @(posedge z) n = n + 1; always @(negedge clk) x = 0;",
        ),
        // The body that a list wakes only computes, with a `<=`.
        (
            "x = ~x;",
            "reg y; always @* y <= x; always @(posedge y) n = n + 1;",
        ),
        // Other ways to write at once: what a call hands back, and a `force`.
        (
            "inv(x);",
            "task automatic inv(inout y); y = ~y; endtask always @(posedge x) n = n + 1;",
        ),
        (
            "inv(x, x);",
            "task automatic inv(input v, output y); y = ~v; endtask always @(posedge x) n = n + 1;",
        ),
        (
            "outer;",
            "task automatic inv(input v, output y); y = ~v; endtask
task automatic outer; inv(x, x); endtask always @(posedge x) n = n + 1;",
        ),
        (
            "begin z = ~z; force x = z; end",
            "always @(posedge x) n = n + 1;",
        ),
        // The clock of an assertion or of a covergroup (verilator; iverilog runs neither).
        (
            "x = ~x;",
            "integer k = 0; always @(negedge clk) k = k + 1; initial #54 n = n + 3;
assert property (@(posedge x) k < 100) else n = 9;",
        ),
        (
            "x = ~x;",
            "covergroup cg @(posedge x); coverpoint clk; endgroup cg c = new; initial #54 n = n + 3;",
        ),
        // No list: an assign, a net and a gate with a delay.
        (
            "x = ~x;",
            "wire y; assign #2 y = x; initial forever @(posedge y) n = n + 1;",
        ),
        (
            "x = ~x;",
            "wire #2 y = ~x; initial forever @(negedge y) n = n + 1;",
        ),
        (
            "x = ~x;",
            "wire y; and #2 (y, x, x); initial forever @(posedge y) n = n + 1;",
        ),
    ] {
        check(
            &clocked(&format!(
                "{head} {body} {list}\n{waits}\ninitial #55 $display(\"n%0d\", n);"
            )),
            "x1|n3",
        );
    }
    check(
        &clocked(&format!(
            r#"{head} x = ~x; always @(posedge x) n = n + 1;
initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); @(posedge x); $display("%0t", $time); end
initial #55 $display("n%0d", n);"#
        )),
        "25|n3",
    );
    // A system task that fills a variable, and a `release` that gives a net its driver back.
    for (body, more) in [
        ("void'($sscanf(\"1\", \"%b\", x));", ""),
        ("$cast(x, 1);", ""),
        (
            "release w;",
            "reg one = 1; wire w = one; initial #1 force w = 0;",
        ),
    ] {
        let x = if more.is_empty() { "x" } else { "w" };
        check(
            &clocked(&format!(
                "{more} {head} {body} always @(posedge {x}) n = n + 1;
{}\ninitial #55 $display(\"n%0d\", n);",
                waits.replace("\", x)", &format!("\", {x})"))
            )),
            "x1|n1",
        );
    }
    // A `$monitor` waits for a change of `x`; a `$strobe` does not (verilator).
    for (task, want) in [("$monitor", "x1|n0|m0"), ("$strobe", "x0|n0|m0")] {
        check(
            &clocked(&format!(
                "{head} x = ~x; {waits}\ninitial #55 $display(\"n%0d\", n);
initial #56 {task}(\"m%b\", x);"
            )),
            want,
        );
    }
    // Another writer of what such a body writes: `x` is no clock, and yet the third body runs with
    // the second. Both.
    check(
        &clocked(
            r#"reg z = 0, x = 0, r = 0, y = 0, a = 0; integer n = 0; initial #52 r = 1;
always @(posedge z) n = n + 1;
always @(posedge clk) begin z = ~z; x = z; end
always @(posedge clk) begin x = r; y = x | ~y; end
initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); $display("y%b", y); end
initial #55 $display("n%0d", n);"#,
        ),
        "y1|n3",
    );
    // Only a wait or logic depends on `x`: iverilog (verilator: x0).
    for (list, want) in [
        ("initial forever @(posedge x) n = n + 1;", "x1|n3"),
        ("reg y; always_comb y = x;", "x1|n0"),
        ("reg y; always @(x) y = x;", "x1|n0"),
        ("always @(posedge x) begin #1; n = n + 1; end", "x1|n3"),
    ] {
        check(
            &clocked(&format!(
                "{head} x = ~x; {list}\n{waits}\ninitial #55 $display(\"n%0d\", n);"
            )),
            want,
        );
    }
    // Its body writes the clock with `<=`: verilator, and for `x <= ~x` both.
    for (body, list, want) in [
        ("x <= ~x;", "always @(posedge x) n = n + 1;", "x0|n3"),
        (
            "begin z <= ~z; x = ~x; end",
            "always @(posedge z) n = n + 1;",
            "x0|n3",
        ),
    ] {
        check(
            &clocked(&format!(
                "{head} {body} {list}\n{waits}\ninitial #55 $display(\"n%0d\", n);"
            )),
            want,
        );
    }
}

#[test]
fn the_waits_of_two_events_do_not_share_a_batch() {
    // `y` follows the clock in the first class, so its wait is woken while the wait for the clock is
    // still held. The assigns settle between the two. Both oracles.
    check(
        &clocked(
            r#"reg a = 0; reg y; always_comb y = clk; wire w = a;
initial begin @(posedge clk); a = 1; end
initial begin @(posedge y); $display("w%b", w); end"#,
        ),
        "w1",
    );
}

#[test]
fn a_gate_sees_the_bench_and_the_source_of_a_clock_as_one() {
    // A clock divided with `=`, gated with a signal of the bench. Both oracles run the two bodies
    // before the gate moves. With a settle between them the gate rose for the new `en` and the old
    // `half`: n2.
    for gate in [
        "wire g = half & en; always @(posedge g)",
        "reg g; always_comb g = half & en; always @(posedge g)",
        "wire g; and (g, half, en); always @(posedge g)",
        "wire g; nand (g, half, en); always @(negedge g)",
        "wire g = en ? half : 1'b0; always @(posedge g)",
        "wire h = half, e = en, g = h & e; always @(posedge g)",
        "initial #0; wire g = half & en; always @(posedge g)",
    ] {
        check(
            &clocked(&format!(
                r#"reg half = 0, en = 0; integer n = 0;
always @(posedge clk) half = ~half;
{gate} n = n + 1;
initial begin repeat (2) @(posedge clk); en = 1; repeat (3) @(posedge clk); en = 0; end
initial #58 $display("n%0d", n);"#
            )),
            "n1",
        );
    }
    // The serial clock behind a chip select, in a module of its own.
    check(
        r#"`timescale 1ns/1ns
module dut(input clk, input cs, output [7:0] q, output [3:0] n);
reg sck = 0; reg [7:0] sh = 0; reg [3:0] nb = 0; wire sclk = sck & cs; assign q = sh, n = nb;
always @(posedge clk) sck = ~sck;
always @(posedge sclk) begin sh <= {sh[6:0], 1'b1}; nb <= nb + 1; end endmodule
module top; reg clk = 0; always #5 clk = ~clk; reg cs = 0; wire [7:0] q; wire [3:0] n;
dut u(clk, cs, q, n);
initial begin repeat (4) @(posedge clk); cs = 1; repeat (8) @(posedge clk); cs = 0;
#1 $display("%b %0d", q, n); $finish; end endmodule
"#,
        "00001111 4",
    );
}

/// A child that divides its clock with `=` while `port` is 1, before a bench that sets `en` behind
/// the first edge.
fn divided(decl: &str, port: &str, en: &str) -> String {
    format!(
        r#"`timescale 1ns/1ns
module dut(input clk, input en); reg [3:0] c = 0, n = 0;
always @(posedge clk) if (en) c = c + 1; always @(posedge c[0]) n = n + 1; endmodule
module top; reg clk = 0; always #5 clk = ~clk; {decl} dut u(clk, {port});
initial begin @(posedge clk); {en} = 1; #1 $display("c%0d", u.c); $finish; end endmodule
"#
    )
}

#[test]
fn what_the_source_of_a_clock_reads_at_the_edge() {
    // The bench stands behind the design. What computes a value moves behind the body: iverilog in
    // every order (verilator puts the logic into the body and takes the new one).
    for wires in ["wire w = en & 1'b1;", "reg w; always_comb w = en;"] {
        check(&divided(&format!("reg en = 0; {wires}"), "w", "en"), "c0");
    }
    // Logic that verilator leaves where it is: a latch behind a `$monitor`, and an arbiter with a
    // loop in a design in which a delay can be zero. Both.
    check(
        r#"`timescale 1ns/1ns
module dut(input clk, input en, output [7:0] cnt); reg [7:0] c = 0; reg go = 0; assign cnt = c;
always @(posedge clk) if (go) c = c + 1;
always_latch if (clk) go = en; endmodule
module top; reg clk = 0; always #5 clk = ~clk; reg en = 0; wire [7:0] cnt; dut u(clk, en, cnt);
initial begin @(posedge clk); en = 1; repeat (3) @(posedge clk); #1 $display("cnt %0d", cnt); $finish; end
initial $monitor("m %0t %0d", $time, cnt); endmodule
"#,
        "m 0 0|m 15 1|m 25 2|m 35 3|cnt 3",
    );
    check(
        r#"`timescale 1ns/1ns
module dut(input clk, input [3:0] req, output reg [3:0] gnt); reg [3:0] g; reg f;
always_comb begin g = 0; f = 0;
for (int i = 0; i < 4; i++) if (req[i] && !f) begin g[i] = 1; f = 1; end end
always @(posedge clk) gnt <= g; endmodule
module top; reg clk = 0; always #5 clk = ~clk; reg [3:0] req = 0; wire [3:0] gnt; dut u(clk, req, gnt);
task automatic pause(input integer n); #(n); endtask
initial begin @(posedge clk); req = 4'b0110; pause(1); $display("gnt %b", gnt);
@(posedge clk); #1 $display("gnt %b", gnt); $finish; end endmodule
"#,
        "gnt 0000|gnt 0010",
    );
}

#[test]
fn a_zero_delay_moves_the_clocked_bodies_forward() {
    // Two waits, one behind the other, and a clocked body on the first event. verilator runs the
    // clocked body last, but not in a design where a `#0` can run right behind the first wait, and so
    // does this. iverilog: `x1` for each.
    let bodies = r#"reg x = 0, a = 0, d = 0, q = 0; integer k = 2; real per = 10.0; reg c2 = 0; wire w;
always @(posedge clk) x = ~x;
initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); $display("x%b", x); end
initial begin #52 k = 3; end"#;
    for (delay, want) in [
        ("", "x0"),
        ("initial #2;", "x0"),
        ("always @(d) q <= #2 d;", "x0"),
        ("assign #2 w = d;", "x0"),
        ("nand #(2, 3) (w, d, d);", "x0"),
        ("parameter real H = 2.5; assign #(H) w = d;", "x0"),
        ("localparam H = 5; always #(H * 2 - 1) c2 = ~c2;", "x0"),
        (
            "genvar g; for (g = 1; g < 3; g = g + 1) initial #(g);",
            "x0",
        ),
        ("initial #(1:2:3);", "x0"),
        ("initial #(2ns + 1);", "x0"),
        ("reg z; initial #(1.5) z = #3 1;", "x0"),
        ("initial begin #1; #0; end", "x1"),
        ("parameter Z = 0; initial #(Z);", "x1"),
        ("always @(d) q = #0 d;", "x1"),
        ("always @(d) q <= #0 d;", "x1"),
        ("assign #0 w = d;", "x1"),
        ("buf #(1, 0) (w, d);", "x1"),
        ("task z; #0; endtask initial z;", "x1"),
        // vita lowers a task that nobody calls. verilator: x0.
        ("task automatic t; #0; endtask", "x1"),
        (
            "task automatic u; #0; endtask task automatic t; u; endtask initial t;",
            "x1",
        ),
        ("parameter real H = 0.3; initial #(H);", "x1"),
        ("initial #(per - 10.0);", "x1"),
        ("integer z = 0; assign #(z) w = d;", "x1"),
        ("initial #(1:0:3);", "x1"),
        (
            "genvar g; for (g = 0; g < 3; g = g + 1) initial #(g);",
            "x1",
        ),
        // All but literals and names of constants can be 0, as far as the text shows, also a
        // variable that nobody writes again. verilator: x0 for the first two.
        ("always #(per / 2) c2 = ~c2;", "x1"),
        ("reg [3:0] s = 1; wire [3:0] m = s + 1; initial #(m);", "x1"),
        ("initial #($urandom_range(3, 1));", "x1"),
        ("initial #(k);", "x1"),
        ("assign #(k) w = d;", "x1"),
        ("wire [3:0] m = k; initial #(m);", "x1"),
        ("integer j [0:1]; initial #(j[0] + 1);", "x1"),
        ("integer j [0:1] = '{2, 2}; initial #(j[0]);", "x1"),
        ("wire [3:0] m = $urandom_range(3, 1); initial #(m);", "x1"),
        ("always @(d) q <= #(k + 1) d;", "x1"),
        (
            "task automatic t(input integer n); #(n); endtask initial t(3);",
            "x1",
        ),
    ] {
        check(&clocked(&format!("{bodies}\n{delay}")), want);
    }
    // The name of a constant is another thing where a variable, a formal or a genvar hides it.
    for (body, want) in [
        ("initial #(P);", "x0"),
        ("if (1) begin : g initial #(P); end", "x0"),
        ("if (1) begin : g localparam P = 2; initial #(P); end", "x0"),
        ("if (1) begin : g localparam P = 0; initial #(P); end", "x1"),
        ("if (1) begin : g integer P = 0; initial #(P); end", "x1"),
        (
            "if (1) begin : g integer P = 0; assign #(P) w = d; end",
            "x1",
        ),
        (
            "task automatic t(input integer P); #(P); endtask initial t(0);",
            "x1",
        ),
        ("initial begin : b integer P; P = 0; #(P); end", "x1"),
        (
            "if (1) begin : g genvar P; for (P = 0; P < 2; P = P + 1) begin : h initial #(P); end end",
            "x1",
        ),
    ] {
        check(
            &clocked(&format!("parameter P = 3;\n{bodies}\n{body}")),
            want,
        );
    }
    // A routine of a package or of `$unit` shows only its literals: its names are looked up where
    // it is called.
    for (outside, want) in [
        ("package pk; task automatic t; #2; endtask endpackage", "x0"),
        (
            "package pk; localparam P = 0; task automatic t; #(P); endtask endpackage",
            "x1",
        ),
    ] {
        let body = format!("parameter P = 3; import pk::t; initial t;\n{bodies}");
        check(&format!("{outside}\n{}", clocked(&body)), want);
    }
    // A delay in a task, wherever it stands.
    for body in [
        "if (q) #(j) q = 0; else #1 q = 0;",
        "#1; #(j);",
        "@(posedge clk); #(j);",
        "u; #(j);",
    ] {
        check(
            &clocked(&format!(
                "{bodies}\ninteger j = 2; initial #52 j = 3; task automatic u; endtask
task automatic t; begin {body} end endtask initial t;"
            )),
            "x1",
        );
    }
    // 0.3 is no step of 1 ns, and 300 of 1 ps: in the unit of the module, that of a task too.
    let tail = "initial #(H);\ninitial #60 $finish; endmodule";
    let fine = clocked(&format!("{bodies}\nparameter real H = 0.3; initial #(H);"));
    assert!(fine.contains(tail));
    let fine = fine.replace("1ns/1ns", "1ns/1ps");
    check(&fine, "x0");
    let in_task = "task automatic t; #(H); endtask initial t;";
    check(&fine.replace("initial #(H);", in_task), "x0");
    let child = "c u(); initial #60 $finish; endmodule
`timescale 1ns/1ps
module c; parameter real H = 0.3; task automatic t; #(H); endtask initial t; endmodule";
    let mixed = fine.replace("1ns/1ps", "1ps/1ps").replace(tail, child);
    check(&mixed, "x0");
    // The bodies of the edge wake into the group of its waits: the wait for `x` stands first.
    // verilator; iverilog: a|x.
    check(
        &clocked(
            r#"reg a = 0, x = 0; initial begin #52; #0; end always @(posedge clk) x = 1;
initial begin @(posedge clk); a = 1; end
initial begin @(posedge x); $display("x"); end
initial begin @(posedge a); $display("a"); end"#,
        ),
        "x|a",
    );
}

#[test]
fn with_a_clocking_block_declaration_order_decides() {
    // The samples of the block come with the clock edge and not in the Observed region (IEEE
    // 1800-2017 14.13), so a bench that reads them may not run ahead of the design. verilator, and
    // so before this rule (iverilog has no clocking blocks). With the classes: `A15 1 1|B25 1 2|C35
    // 0 2`, one clock early.
    for wait in ["@(cb)", "@(posedge clk)"] {
        let go = format!(
            r#"initial begin {wait}; en = 1; d = 1; {wait}; $display("A%0t %b %0d", $time, cb.v, cb.q); d = 2; {wait};
  $display("B%0t %b %0d", $time, cb.v, cb.q); en = 0; {wait}; $display("C%0t %b %0d", $time, cb.v, cb.q); end"#
        );
        check(
            &format!(
                "`timescale 1ns/1ns
module dut(input clk, input en, input [3:0] d, output reg [3:0] q, output reg v);
initial begin q = 0; v = 0; end always @(posedge clk) begin v <= en; if (en) q <= d; end endmodule
module top; reg clk = 0, en = 0; reg [3:0] d = 0; wire [3:0] q; wire v; always #5 clk = ~clk;
clocking cb @(posedge clk); input q; input v; endclocking
dut u(clk, en, d, q, v);
{go}
initial #60 $finish; endmodule
"
            ),
            "A15 0 0|B25 1 1|C35 1 2",
        );
    }
    // The same with the bench in front, which runs first then.
    check(
        "`timescale 1ns/1ns
module top; reg clk = 0, en = 0; reg [3:0] d = 0, q = 0; always #5 clk = ~clk;
clocking cb @(posedge clk); input q; endclocking
initial begin @(posedge clk); en = 1; d = 1; #1 $display(\"q%0d\", q); $finish; end
always @(posedge clk) if (en) q <= d; endmodule
",
        "q1",
    );
    // A block without inputs takes no samples: the classes hold if nobody waits for its event.
    // verilator prints the first text for both. Before: the second one for both.
    for (wait, want) in [("@(posedge clk)", "15 q1|25 q2"), ("@(cb)", "15 q0|25 q1")] {
        check(
            &format!(
                "`timescale 1ns/1ns
module top; reg clk = 0, en = 0, z = 0; reg [3:0] d = 0, q; always #5 clk = ~clk;
clocking cb @(posedge clk); output z; endclocking
initial q = 0; always @(posedge clk) if (en) q <= d;
initial begin {wait}; en = 1; d = 1; {wait}; $display(\"%0t q%0d\", $time, q); d = 2; {wait};
$display(\"%0t q%0d\", $time, q); $finish; end endmodule
"
            ),
            want,
        );
    }
    // An `always` on the event that a delay keeps on its way: with the classes it would run ahead of
    // the flop (n4). verilator, and so before.
    check(
        "`timescale 1ns/1ns
module top; reg clk = 0, en = 0; reg [3:0] n = 0; always #5 clk = ~clk;
clocking cb @(posedge clk); endclocking
always @(posedge clk) if (en) n <= n + 1;
always @(cb) begin en = 1; #1 en = 0; end
initial #38 begin $display(\"n%0d\", n); $finish; end endmodule
",
        "n0",
    );
}

#[test]
fn at_time_0_declaration_order_decides_in_every_design() {
    // The classes begin with the first step after 0. Both oracles; with the classes: n1. In the last
    // two the oracles have no edge of `w`.
    for (body, want) in [
        (
            "always @(w) if (en) n = n + 1;
initial begin @(go); en = 1; end
initial go = 1;",
            "n0",
        ),
        (
            "initial begin @(e); en = 1; end
initial -> e;
always @(posedge w) if (en) n = n + 1;",
            "n0",
        ),
        (
            "wire v; assign v = en; always @(posedge w) en = 1;
always @(go) if (v) n = n + 1;
initial go = 1;",
            "n0",
        ),
        (
            "wire v; assign v = en; initial go = 1;
always @(go) if (v) n = n + 1;
always @(posedge w) en = 1;",
            "n0",
        ),
    ] {
        check(&at_time_0(body), want);
    }
}

/// `w` settles to 1 at time 0; `n` is shown at 1.
fn at_time_0(body: &str) -> String {
    format!(
        "`timescale 1ns/1ns
module top; reg s = 0, s2 = 0, go = 0, en = 0; event e; integer n = 0; wire w; assign w = ~s;
{body}
initial begin #1 $display(\"n%0d\", n); $finish; end endmodule
"
    )
}

#[test]
fn a_clocked_body_that_a_wait_wakes_runs_behind_a_settle() {
    // Both oracles, with the bodies in any order; main has it too. The clocked body moves `x` at the
    // edge. The other one is woken by a wait of the same edge and reads `v`, a copy of `x`.
    let count = "always @(posedge clk) x = x + 1;";
    for (wait, late, want) in [
        (
            "initial forever begin @(posedge clk); -> e; end",
            "always @(e) if (v[0]) n = n + 1;",
            "n1|n2",
        ),
        (
            "always begin @(posedge clk); t = ~t; end",
            "always @(t) n <= v;",
            "n2|n3",
        ),
    ] {
        for bodies in [
            [count, wait, late],
            [late, wait, count],
            [wait, late, count],
        ] {
            check(
                &format!(
                    "`timescale 1ns/1ns
module top; reg clk = 0, t = 0; event e; reg [3:0] x = 0; wire [3:0] v; assign v = x;
always #5 clk = ~clk; integer n = 0;
{}
initial begin #17 $display(\"n%0d\", n); #10 $display(\"n%0d\", n); $finish; end endmodule
",
                    bodies.join("\n")
                ),
                want,
            );
        }
    }
}

const STAR_WITH_DISPLAY: &str = r#"reg [3:0] n = 0, y; always @(posedge clk) $display("q y%0d", y);
always @* begin y = {3'b0, clk} + 3; if (n > 9) $display("late"); end
initial begin @(posedge clk); $display("p y%0d", y); #1 $finish; end"#;
const EVENT_LIST: &str = r#"event e; reg [3:0] y = 0; always @(e) y = 5; initial #3 -> e;
initial begin @(e); $display("y%0d", y); #1 $display("y%0d", y); $finish; end"#;

#[test]
fn a_body_that_only_computes_runs_first() {
    // The waits behind it read the new value, and an edge that it makes comes before them. Both
    // oracles. Until this rule: 5 for the first, `q y3|p y4` for the two that print twice.
    for (body, want) in [
        (
            r#"reg q = 0; always @(clk) q = clk;
initial begin @(posedge clk); @(posedge q); $display("%0t", $time); end"#,
            "15",
        ),
        (
            r#"reg [3:0] n = 0, b = 2, y; always @(n or b) y = n + b; initial #7 n = 1;
initial begin @(n); $display("y%0d", y); end"#,
            "y3",
        ),
        (
            r#"reg [3:0] y; always @(posedge clk) $display("q y%0d", y); always_comb y = {3'b0, clk} + 3;
initial begin @(posedge clk); $display("p y%0d", y); #1 $finish; end"#,
            "p y4|q y4",
        ),
        // With a `$display` in it.
        (
            r#"reg [3:0] n = 0, y; always @(posedge clk) $display("q y%0d", y);
always_comb begin y = {3'b0, clk} + 3; if (n > 9) $display("late"); end
initial begin @(posedge clk); $display("p y%0d", y); #1 $finish; end"#,
            "p y4|q y4",
        ),
        // `always @*` is one, whatever is in it.
        (STAR_WITH_DISPLAY, "p y4|q y4"),
        (
            r#"reg [3:0] n = 0, y; always @(posedge clk) $display("q y%0d", y);
always @* begin y = {3'b0, clk} + 3; n = n + 1; end
initial begin @(posedge clk); $display("p y%0d", y); #1 $finish; end"#,
            "p y4|q y4",
        ),
        // A list may leave out what the body has written before it reads it.
        (
            r#"reg [3:0] t, y; integer i; always @(posedge clk) $display("q y%0d", y);
always @(clk) begin t = 0; for (i = 0; i < 3; i = i + 1) t = t + 1; y = {3'b0, clk} + t; end
initial begin @(posedge clk); $display("p y%0d", y); #1 $finish; end"#,
            "p y4|q y4",
        ),
        // A list that names an event is no combinational body.
        (EVENT_LIST, "y0|y5"),
        // A list that leaves out `b` is no combinational body: it runs behind the wait. iverilog;
        // verilator prints the 2-state start value, y0.
        (
            r#"reg [3:0] n = 0, b = 2, y; always @(n) y = n + b; initial #7 n = 1;
initial begin @(n); $display("y%0d", y); end"#,
            "yx",
        ),
        // Nor is one that leaves out an index or a condition. Both.
        (
            r#"reg [3:0] n = 0, y = 0; reg [1:0] i = 1; always @(n) y[i] = n[0];
initial #7 n = 1; initial #50 i = 2;
initial begin @(n); $display("y%0d", y); #1 $display("y%0d", y); end"#,
            "y0|y2",
        ),
        (
            r#"reg [3:0] n = 0, y = 0; reg b = 1; always @(n) if (b) y = n; else y = 0;
initial #7 n = 1; initial #50 b = 0;
initial begin @(n); $display("y%0d", y); #1 $display("y%0d", y); end"#,
            "y0|y1",
        ),
        // Nor one that reads `t` before it writes it. Both.
        (
            r#"reg en = 0; reg [3:0] y = 0, t = 0; initial begin @(posedge clk); en = 1; end
always @(clk or en) begin y = t; t = y + 1; end initial #7 $display("t%0d y%0d", t, y);"#,
            "t1 y0",
        ),
    ] {
        check(&clocked(body), want);
    }
}

#[test]
fn the_class_of_a_list_rides_the_velab() {
    // The IR alone would make a clocked body of the first and a combinational one of the second.
    for (body, want) in [(STAR_WITH_DISPLAY, "p y4|q y4"), (EVENT_LIST, "y0|y5")] {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("vita_wgo_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("t.sv"), clocked(body)).unwrap();
        let mut text = String::new();
        for args in [
            &["vcmp", "t.sv", "-o", "t.vu"][..],
            &["velab", "t.vu", "-o", "t.velab"],
            &["vrun", "t.velab"],
        ] {
            let vita = Command::new(env!("CARGO_BIN_EXE_vita"))
                .args(args)
                .current_dir(&dir)
                .output()
                .expect("run vita");
            assert!(vita.status.success(), "{args:?}: {vita:?}");
            text = String::from_utf8_lossy(&vita.stdout).into_owned();
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(lines(&text), want, "staged, design:\n{body}");
    }
}

#[test]
fn a_chain_of_udp_flops_shifts() {
    // The output of each one stands in the sensitivity list of the next. Both oracles.
    let flop = "primitive dff(q, clk, d); output reg q; input clk, d; initial q = 0; table
(01) 0 : ? : 0; (01) 1 : ? : 1; (?0) ? : ? : -; ? (??) : ? : -; endtable endprimitive\n";
    let show = r#"initial begin #17 $write("%b%b%b ", q1, q2, q3); #10 $write("%b%b%b ", q1, q2, q3);
#10 $display("%b%b%b", q1, q2, q3); end"#;
    for (bodies, want) in [
        (
            "reg d = 0; always @(posedge clk) d <= ~d;
dff a(q1, clk, d); dff b(q2, clk, q1); dff c(q3, clk, q2);",
            "100 010 101",
        ),
        (
            "wire n = ~q1, cb; buf g(cb, clk);
dff c(q3, cb, q2); dff b(q2, clk, q1); dff a(q1, cb, n);",
            "010 101 010",
        ),
        // A UDP that makes a clock.
        (
            "wire n = ~q1; dff a(q1, clk, n); reg [1:0] k = 0; always @(posedge q1) k <= k + 1;
assign {q3, q2} = k;",
            "010 101 001",
        ),
    ] {
        let out = clocked(&format!("wire q1, q2, q3;\n{bodies}\n{show}"));
        check(&format!("{flop}{out}"), want);
    }
    // It wakes nobody at once: `q1` and `q2`, that an `always` waits for, change behind the second
    // wait. verilator.
    let out = clocked(
        r#"wire q1, q2; reg a = 0; wire n = ~q1; dff u(q1, clk, n); dff v(q2, clk, q1);
integer k = 0; always @(posedge q2) k = k + 1; initial begin repeat (2) @(posedge clk); a = 1; end
initial begin @(posedge a); $display("%b%b", q1, q2); end initial #57 $display("%0d", k);"#,
    );
    check(&format!("{flop}{out}"), "10|3");
}

#[test]
fn the_clocked_bodies_of_two_events_run_in_one_go() {
    // `go` rises behind the edge of `clk`. Its body runs before the wait that the first one ends.
    // Both oracles.
    check(
        &clocked(
            r#"reg go = 0, a = 0, x = 0; always @(posedge clk) a = 1; always @(posedge go) x = 1;
initial begin @(posedge clk); go = 1; end
initial begin @(posedge a); $display("x%b", x); end"#,
        ),
        "x1",
    );
}

#[test]
fn a_wait_begins_before_the_change_of_a_clocked_body() {
    // One edge wakes the writer, written first, and the waiting body. Both oracles.
    for (body, want) in [
        (
            r#"reg clk2 = 0; always @(posedge clk) clk2 <= ~clk2;
initial begin @(posedge clk); @(clk2); $display("b%0t", $time); end"#,
            "b5",
        ),
        // A loop and a condition on what the `always` writes.
        (
            r#"reg q = 0; always @(negedge clk) q = ~q;
initial begin @(negedge clk); while (q) @(negedge clk); #5; @(posedge clk); $display("%0t", $time); end"#,
            "25",
        ),
        (
            r#"reg q = 0; always @(negedge clk) q = ~q;
initial begin @(negedge clk); wait (!q); #5; @(posedge clk); $display("%0t", $time); end"#,
            "25",
        ),
    ] {
        check(&clocked(body), want);
    }
}

#[test]
fn verilators_order_at_every_edge() {
    // iverilog changes its order from edge to edge: `n0|n2|n2`, and `n1|n1|n3` with the `initial`
    // first; `y0|y2|y2`; p y3 for the last one. verilator: these lines.
    for (body, want) in [
        (
            r#"integer n = 0; always @(posedge clk) n = n + 1;
initial repeat (3) begin @(posedge clk); $display("n%0d", n); end"#,
            "n0|n1|n2",
        ),
        (
            r#"integer n = 0; initial repeat (3) begin @(posedge clk); $display("n%0d", n); end
always @(posedge clk) n = n + 1;"#,
            "n0|n1|n2",
        ),
        (
            r#"reg [3:0] n = 0, y = 0; initial repeat (3) begin @(posedge clk); n = n + 1; end
always @(posedge clk) y <= n; always @(negedge clk) if ($time < 35) $display("y%0d", y);"#,
            "y1|y2|y3",
        ),
        (
            r#"reg [3:0] y; initial begin @(posedge clk); $display("p y%0d", y); #1 $finish; end
function [3:0] f(input x); f = {3'b0, x} + 3; endfunction always_comb y = f(clk);"#,
            "p y4",
        ),
    ] {
        check(&clocked(body), want);
    }
}

#[test]
fn not_yet() {
    // vita's answer until these rules, kept, and what both oracles print
    // (docs/backlog/frozen-silent-wrong.md).
    let clocked_writes = |body: &str| clocked(&format!("integer n = 0;\n{body}"));
    for (src, vita, oracles) in [
        // `timed-always-beside-a-bench`
        (
            clocked(
                r#"reg en = 0; reg [3:0] q = 0; always @(posedge clk) if (en) q = #1 5;
initial begin @(posedge clk); en = 1; #2 $display("q%0d", q); end"#,
            ),
            "q0",
            "q5",
        ),
        (
            clocked(
                r#"reg en = 0; reg [3:0] q = 0; always @(posedge clk) if (en) q <= #1 5;
initial begin @(posedge clk); en = 1; #2 $display("q%0d", q); end"#,
            ),
            "q0",
            "q5",
        ),
        // `one-class-design-runs-ahead-of-its-bench`: a divided clock, a wait for what a clocked
        // body writes at once, a `#0`.
        (divided("reg en = 0;", "en", "en"), "c0", "c1"),
        (
            divided("reg en = 0; wire w; assign w = en;", "w", "en"),
            "c0",
            "c1",
        ),
        (
            divided("reg en = 0; wire w1 = en, w = w1;", "w", "en"),
            "c0",
            "c1",
        ),
        (
            divided("reg m [0:1]; initial m[1] = 0;", "m[1]", "m[1]"),
            "c0",
            "c1",
        ),
        (
            clocked_writes(
                r#"reg en = 0, c2 = 0, c3 = 0; integer k = 0;
always @(posedge c2) n = n + 1; always @(posedge c3) k = k + 1;
always @(posedge clk) if (en) c3 = ~c3;
always @(posedge clk) begin c2 = ~c2; en = 1; #1 en = 0; end
initial #55 $display("n%0d k%0d", n, k);"#,
            ),
            "n3 k0",
            "n3 k3",
        ),
        (
            clocked_writes(
                r#"reg en = 0; wire w; assign w = en; initial #0;
always @(posedge clk) if (w) n = n + 1;
initial begin @(posedge clk); en = 1; #1 $display("n%0d", n); end"#,
            ),
            "n0",
            "n1",
        ),
        (
            clocked_writes(
                r#"reg clk2 = 0; always @(posedge clk) clk2 = ~clk2;
initial begin @(posedge clk); @(clk2); $display("b%0t", $time); end"#,
            ),
            "b15",
            "b5",
        ),
        (
            clocked_writes(
                r#"event tk; always @(posedge clk) -> tk;
initial begin @(posedge clk); @(tk); $display("t%0t", $time); end"#,
            ),
            "t15",
            "t5",
        ),
        (
            clocked_writes(
                r#"reg done = 0; always @(posedge clk) begin n = n + 1; if (n == 3) done = 1; end
initial begin repeat (3) @(posedge clk); @(done); $display("d%0t", $time); end"#,
            ),
            "",
            "d25",
        ),
        // A bench that waits for an edge at time 0.
        (
            at_time_0(
                "initial begin @(go); en = 1; end
wire v; assign v = en; always @(posedge go) if (v) n = n + 1;
initial forever begin go = ~go; #5; end
always @(w) s2 = 1;",
            ),
            "n0",
            "n1",
        ),
        // A clocked loop and an `always @*` that share the variable of their loops, which the list of
        // the second one has.
        (
            clocked_writes(
                r#"reg en = 0; integer i; reg [3:0] m = 0, y; always @(posedge clk) if (en) n <= n + 1;
always @(posedge clk) for (i = 0; i < 4; i = i + 1) m[i] <= en;
always @* for (i = 0; i < 4; i = i + 1) y[i] = ~m[i];
initial begin @(posedge clk); en = 1; #1 $display("n%0d", n); end"#,
            ),
            "n0",
            "n1",
        ),
        // `event-controlled-assignment-waits-behind-its-statement`
        (
            clocked_writes(
                r#"reg z = 0; always @(posedge clk) z = ~z; always @(posedge z) n = n + 1;
reg s = 0, a = 0; initial begin @(posedge clk); a <= @(s) 1; s = 1; end
initial begin #23 s = 0; #1 s = 1; end always @(a) $display("a%0t", $time);"#,
            ),
            "a23",
            "a5",
        ),
        // `join-none-arm-runs-right-behind-its-parent`: two bodies of one class, a wait beside the
        // arm, a wait of the arm.
        (
            clocked_writes(
                r#"reg s = 0; always @(posedge clk) fork s = ~s; join_none
always @(posedge clk) if ($time < 30) $display("%0t s%b", $time, s);"#,
            ),
            "5 s1|15 s0|25 s1",
            "5 s0|15 s1|25 s0",
        ),
        (
            clocked_writes(
                r#"reg s = 0; initial forever @(posedge clk) fork s = ~s; join_none
initial forever @(posedge clk) if ($time < 30) $display("%0t s%b", $time, s);"#,
            ),
            "5 s1|15 s0|25 s1",
            "5 s0|15 s1|25 s0",
        ),
        (
            clocked_writes(
                r#"reg s = 0; initial begin @(posedge clk); s = 1; #18 s = 0; #1 s = 1; end
initial begin @(posedge clk); fork begin @(posedge s); $display("a%0t", $time); end join_none end"#,
            ),
            "a5",
            "a24",
        ),
        (
            clocked_writes(
                r#"reg s = 0; initial begin #23 s = 0; #1 s = 1; end
initial begin @(posedge clk); fork s = 1; join_none
fork begin @(s); $display("a%0t", $time); end join end"#,
            ),
            "a23",
            "a5",
        ),
        // A `#0` in the body that starts an arm.
        (
            clocked_writes(
                r#"reg s = 0; wire w = s;
always @(posedge clk) begin fork s = ~s; join_none #0; end
always @(posedge clk) if ($time < 30) $display("%0t s%b w%b", $time, s, w);"#,
            ),
            "5 s1 w0|15 s0 w1|25 s1 w0",
            "5 s0 w0|15 s1 w1|25 s0 w0",
        ),
    ] {
        assert_ne!(vita, oracles);
        check(&src, vita);
    }
}
