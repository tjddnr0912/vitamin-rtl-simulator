//! When the three classes of `wake_group_order.rs` hold, and when declaration order alone decides.
//!
//! verilator runs a clocked body behind the waits only if no clocked body can wake somebody at once
//! and no delay can be zero (`sim-engine/src/sched/wake_order.rs`). Each table holds one way to do so,
//! or one that looks like it. A design with a `fork` keeps declaration order for the sake of its arms.
//!
//! Oracles: iverilog 13.0 and verilator 5.054, each cell run on both and both print the wanted lines,
//! but where a comment says so. Every cell runs on all three backends, but for the two that ask in
//! which order arms wake (backlog: `native-wait-order`).
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn check(src: &str, want: &str) {
    check_on(&["interp", "vm", "native"], src, want);
}

fn check_on(backends: &[&str], src: &str, want: &str) {
    for backend in backends {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("vita_wom_{}_{n}.sv", std::process::id()));
        std::fs::write(&path, src).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .arg(&path)
            .args(["--backend", backend])
            .output()
            .expect("run vita");
        let _ = std::fs::remove_file(&path);
        let text = String::from_utf8_lossy(&out.stdout);
        let lines = text.lines();
        let lines: Vec<&str> = lines
            .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
            .collect();
        assert_eq!(lines.join("|"), want, "backend {backend}, design:\n{src}");
    }
}

/// `body` beside a clock that rises at 5, 15, .., behind the modules of `before`.
fn clocked(before: &str, body: &str) -> String {
    format!(
        "`timescale 1ns/1ns
{before}module top; reg clk = 0; always #5 clk = ~clk;
{body}
initial #60 $finish; endmodule
"
    )
}

const DFF: &str = "primitive dff(q, clk, d); output reg q; input clk, d; initial q = 0; table
(01) 0 : ? : 0; (01) 1 : ? : 1; (?0) ? : ? : -; ? (??) : ? : -; endtable endprimitive
";
const LATCH: &str = "primitive lat(q, e, d); output reg q; input e, d; initial q = 0; table
1 0 : ? : 0; 1 1 : ? : 1; 0 ? : ? : -; endtable endprimitive
";
const INOUT: &str = "module io(inout p, input a); assign p = a; endmodule\n";
const COUNTER: &str = "module cnt(input clk, output reg [3:0] c); initial c = 0;
always @(posedge clk) c = c + 1; endmodule
module mid(input clk, output [3:0] c); cnt u(clk, c); endmodule\n";

/// Two waits, one behind the other. The second one shows `x`, which a clocked body has moved by then
/// if one class holds.
const WAITS: &str = r#"initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); $display("x%b", x); end"#;

#[test]
fn a_clocked_body_that_wakes_somebody_at_once_runs_in_declaration_order() {
    // `x = ~x;` reaches a list, a loop of logic, a `force`, .. With the classes: x0.
    let seen = "always @(negedge clk) if (q) n = 3;";
    let flop = |wires: &str| format!("{wires} {seen}");
    for (before, listener) in [
        (
            "",
            "reg y; initial assign y = x; always @(posedge y) n = n + 1;",
        ),
        (
            "",
            "wire y = 0; initial force y = x; always @(posedge y) n = n + 1;",
        ),
        ("", &flop("wire q; assign q = x ? 1'b1 : q;")),
        ("", &flop("wire q; assign #2 q = x;")),
        ("", &flop("wire p, q; nand (p, 1'b1, q); nand (q, ~x, p);")),
        ("", &flop("reg q; always @* q = x ? 1'b1 : q;")),
        (
            "",
            &flop("logic q, r; always_comb q = x ? 1'b1 : r; always_comb r = q;"),
        ),
        (
            "",
            &flop(
                "function m(input s, b); m = s ? 1'b1 : b; endfunction wire q; assign q = m(x, q);",
            ),
        ),
        (
            "module mx(input s, a, b, output o); assign o = s ? a : b; endmodule\n",
            &flop("wire q; mx u(x, 1'b1, q, q);"),
        ),
        (DFF, &flop("wire q; dff u(q, x, 1'b1);")),
        (
            DFF,
            &flop("wire q, y; assign y = x & 1'b1; dff u(q, y, 1'b1);"),
        ),
        (
            LATCH,
            "wire q; lat u(q, 1'b1, x); reg s = 0; always @(posedge q) s <= 1;
always @(negedge clk) if (s) n = 3;",
        ),
        // vita does not drive `y` from the port of `u`, so `n` counts beside it.
        (
            INOUT,
            "wire y; io u(y, x); always @(negedge clk) if (x) n = 3;",
        ),
    ] {
        check(
            &clocked(
                before,
                &format!(
                    "reg x = 0, a = 0; integer n = 0; always @(posedge clk) x = ~x;
{listener}\n{WAITS}\ninitial #55 $display(\"n%0d\", n);"
                ),
            ),
            "x1|n3",
        );
    }
    // The body in a module of its own, and in a task; in tasks with frames: behind a branch, behind the
    // end of one, in a task that the task calls, and behind that call.
    for (before, body) in [
        (
            "module tog(input clk, output reg x); initial x = 0; always @(posedge clk) x = ~x; endmodule\n",
            "wire x; tog u(clk, x);",
        ),
        ("", "reg x = 0; task t; x = ~x; endtask always @(posedge clk) t;"),
        ("", "reg x = 0, b = 1; task automatic t; if (b) x = ~x; endtask always @(posedge clk) t;"),
        (
            "",
            "reg x = 0, b = 1, k; task automatic t; begin if (b) k = 1; else k = 0; x = ~x; end endtask
always @(posedge clk) t;",
        ),
        (
            "",
            "reg x = 0; task automatic u; x = ~x; endtask task automatic t; u; endtask
always @(posedge clk) t;",
        ),
        (
            "",
            "reg x = 0, k; task automatic u; k = 1; endtask
task automatic t; begin u; x = ~x; end endtask
always @(posedge clk) t;",
        ),
    ] {
        check(
            &clocked(
                before,
                &format!(
                    "reg a = 0; integer n = 0; {body} always @(posedge x) n = n + 1;
{WAITS}\ninitial #55 $display(\"n%0d\", n);"
                ),
            ),
            "x1|n3",
        );
    }
    // A function that reads `x`, though no argument names it.
    check(
        &clocked(
            "",
            &format!(
                "reg x = 0, a = 0, b = 1; always @(posedge clk) x = ~x;
function automatic g(input i); reg t; begin t = x; g = t & i; end endfunction
wire w; assign #1 w = g(b);\n{WAITS}"
            ),
        ),
        "x1",
    );
    // Two clocked bodies, and somebody hears the one: the wait sees both changes or none.
    for (more, listener) in [
        ("", "reg k; always @(posedge x) k <= 1;"),
        ("", "always @(posedge x) ;"),
        ("", "always @(posedge x) if (0) $display(\"never\");"),
        ("h = ~h;", "always @(posedge h) k <= k + 1;"),
        ("", "initial if (0) #0;"),
    ] {
        let k = if more.is_empty() {
            ""
        } else {
            "integer k = 0;"
        };
        check(
            &clocked(
                "",
                &format!(
                    "reg x = 0, z = 0, a = 0, h = 0; {k}
always @(posedge clk) begin x = ~x; {more} end always @(posedge clk) z = ~z; {listener}
initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); $display(\"%b\", x === z); end"
                ),
            ),
            "1",
        );
    }
}

#[test]
fn a_clocked_body_that_ends_a_wait_runs_in_declaration_order() {
    // The wait for `n`, which the clocked body moves, ends before the `<=` to `v` of the same edge.
    // With the classes: a5.
    let count = "always @(posedge clk) n = n + 1;";
    let module = "module c(input clk); always @(posedge clk) top.n = top.n + 1; endmodule\n";
    for (before, body, wait) in [
        ("", count, "@(n);"),
        (
            "",
            "task t; @(n); endtask always @(posedge clk) n = n + 1;",
            "t;",
        ),
        (
            "",
            "task u; @(n); endtask task t; u; endtask always @(posedge clk) n = n + 1;",
            "t;",
        ),
        (
            "",
            "task automatic t; @(n); endtask always @(posedge clk) n = n + 1;",
            "t;",
        ),
        ("", "event e; always @(posedge clk) -> e;", "@(e);"),
        ("", count, "b = @(n) 1;"),
        ("", count, "repeat (1) @(n);"),
        ("", count, "@(n or m);"),
        (module, "c u(clk);", "@(n);"),
        (COUNTER, "wire [3:0] q; cnt u(clk, q);", "@(q);"),
    ] {
        check(
            &clocked(
                before,
                &format!(
                    r#"integer n = 0, m = 0; reg z = 0, b = 0; reg [3:0] v = 0; {body}
initial forever begin @(posedge clk); v <= v + 1; z = ~z; end
initial begin @(z); {wait} @(v); $display("a%0t", $time); end"#
                ),
            ),
            "a15",
        );
    }
    // A `$monitor` beside it, of a net that no clocked body writes at once.
    check(
        &clocked(
            "",
            r#"integer n = 0; reg z = 0; reg [3:0] v = 0; initial $monitor("m%0d", v);
always @(posedge clk) n = n + 1;
initial forever begin @(posedge clk); v <= v + 1; z = ~z; end
initial begin @(z); @(n); @(v); $display("a%0t", $time); end"#,
        ),
        "m0|m1|a15|m2|m3|m4|m5|m6",
    );
}

#[test]
fn a_clocked_body_that_wakes_nobody_at_once_runs_behind_the_bench() {
    // What stands beside `n` here writes with `<=`, or what it writes is only read. In declaration
    // order: n0.
    for (before, body) in [
        ("", "integer c = 0; always @(posedge clk) c = c + 1; always @(negedge clk) if (c == 99) $display(\"c\");"),
        ("", "reg [3:0] c = 0; wire [3:0] w = c; always @(posedge clk) c = c + 1;
always @(negedge clk) if (w == 9) $display(\"c\");"),
        ("", "always @(posedge clk) begin : b integer j; for (j = 0; j < 4; j = j + 1) if (j == 9) $display(\"c\"); end"),
        ("", "reg [3:0] m [0:3]; integer i; initial for (i = 0; i < 4; i = i + 1) m[i] = 0;
always @(posedge clk) m[1] = m[1] + 1; always @(negedge clk) if (m[1] == 9) $display(\"c\");"),
        ("", "integer c = 0; task t; c = c + 1; endtask always @(posedge clk) t;
always @(negedge clk) if (c == 99) $display(\"c\");"),
        (COUNTER, "wire [3:0] c; cnt u(clk, c); always @(negedge clk) if (c == 9) $display(\"c\");"),
        (COUNTER, "wire [3:0] c; mid u(clk, c); always @(negedge clk) if (c == 9) $display(\"c\");"),
        ("", "reg x = 0; integer k = 0; always @(posedge clk) x <= ~x; always @(posedge x) k = k + 1;"),
        // A bench may write as it likes.
        ("", "reg x = 0; integer k = 0; initial forever begin @(posedge clk); x = ~x; end
always @(posedge x) k <= k + 1;"),
        // Logic, a `force`, an `inout` port and a UDP of other nets.
        ("", "reg s = 1, r = 1, x = 0; wire p, q; nand (p, s, q); nand (q, r, p);
always @(posedge clk) x = ~x; initial #2 s = 0;"),
        ("", "reg s = 1, r = 1; wire p, q; nand (p, s, q); nand (q, r, p); reg [1:0] c = 0;
always @(posedge clk) c = c + p; initial #2 s = 0;"),
        ("", "reg x = 0; wire y = 0; always @(posedge clk) x = ~x; initial #2 force y = en;"),
        (INOUT, "wire y; io u(y, en); reg x = 0; always @(posedge clk) x = ~x;"),
        (DFF, "reg x = 0; wire q; dff u(q, clk, en); always @(posedge clk) x = ~x;"),
    ] {
        check(
            &clocked(
                before,
                &format!(
                    "reg en = 0; integer n = 0; always @(posedge clk) if (en) n <= n + 1;
{body}
initial begin @(posedge clk); en = 1; #1 $display(\"n%0d\", n); end"
                ),
            ),
            "n1",
        );
    }
    // A `$strobe` waits for no change.
    check(
        &clocked(
            "",
            "reg en = 0, x = 0; integer n = 0; always @(posedge clk) if (en) n <= n + 1;
always @(posedge clk) x = ~x; initial #56 $strobe(\"x%b\", x);
initial begin @(posedge clk); en = 1; #1 $display(\"n%0d\", n); end",
        ),
        "n1|x0",
    );
}

/// `x` counts the clock; the wait behind a wait shows it.
fn counted(clock: &str, body: &str) -> String {
    format!(
        "`timescale 1ns/1ns
module top; reg clk = 0, a = 0, b = 0; reg [3:0] x = 0; wire w;
function integer half(input integer p); half = p / 2; endfunction
{body}
always {clock} clk = ~clk;
always @(posedge clk) x = x + 1;
initial begin @(posedge clk); a = 1; end
initial begin @(posedge a); $display(\"x%0d\", x); end
initial #60 $finish; endmodule
"
    )
}

#[test]
fn a_delay_that_verilator_cannot_compute_may_be_zero() {
    // vita folds a call of a function of the design; verilator does not. With the classes: x0.
    for (clock, body) in [
        ("#(half(10))", ""),
        ("#h", "integer h = half(10);"),
        ("#h", "integer g = half(10); integer h = g;"),
        ("#5", "assign #(half(4)) w = a;"),
        ("#5", "wire #(half(4)) v = a;"),
        ("#5", "buf #(half(4)) (w, a);"),
        ("#5", "always @(b) b <= #(half(4)) a;"),
        ("#5", "initial #($clog2(half(64)));"),
        // An initializer that only the run knows.
        ("#5", "integer v = $urandom_range(3, 1); initial #v;"),
        ("#5", "integer v = ($random & 3) + 1; initial #v;"),
        (
            "#5",
            "integer v = $test$plusargs(\"slow\") ? 9 : 2; initial #v;",
        ),
        // What nobody gives a value.
        ("#5", "int h; initial #(h + 2);"),
        ("#5", "wire [3:0] u; initial #(u);"),
        // A member of a packed `struct` and an element of a packed array.
        (
            "#(h.a)",
            "typedef struct packed {logic [3:0] a, b;} s_t; s_t h = '{4'd5, 4'd1};",
        ),
        ("#(h[1])", "logic [1:0][3:0] h = 8'h51;"),
        (
            "#(g)",
            "typedef struct packed {logic [3:0] a, b;} s_t; s_t h = '{4'd5, 4'd1}; wire [3:0] g = h.a;",
        ),
    ] {
        check(&counted(clock, body), "x1");
    }
    // The `P` of a package or of `$unit` is 0, that of the module 3: vita waits 3 there.
    for (before, body) in [
        (
            "package pk; localparam real P = 0.0; task automatic t; #(P); endtask endpackage\n",
            "parameter real P = 3.0; import pk::t; initial t;",
        ),
        (
            "localparam P = 0; task automatic t; #(P); endtask\n",
            "parameter P = 3; initial t;",
        ),
    ] {
        let src = counted("#5", body).replacen("module top", &format!("{before}module top"), 1);
        check(&src, "x1");
    }
}

#[test]
fn a_monitor_anywhere_in_the_source_keeps_declaration_order() {
    // verilator makes a body of its own of a `$monitor` before it drops text that nobody reaches.
    // With the classes: x0.
    for body in [
        "initial if (b) $monitor(\"m%0d\", x);",
        "initial if (0) $monitor(\"m%0d\", x);",
        "initial repeat (0) $monitor(\"m%0d\", x);",
        "localparam N = 0; initial repeat (N) $fmonitorh(1, \"m%0d\", x);",
        "task show; $monitor(\"m%0d\", x); endtask",
        "task show; $fmonitor(1, \"m%0d\", x); endtask",
        "function void show; $monitor(\"m%0d\", x); endfunction",
        "if (1) begin : g task show; if (b) begin #1; $monitor(\"m%0d\", x); end endtask end",
    ] {
        check(&counted("#5", body), "x1");
    }
    // iverilog. verilator prints x0 where the `$monitor` shows another net: not told apart.
    check(&counted("#5", "initial if (b) $monitor(\"m%b\", b);"), "x1");
    // A `$strobe` does not listen. verilator; iverilog: x1.
    check(
        &counted("#5", "task show; $strobe(\"m%0d\", x); endtask"),
        "x0",
    );
}

#[test]
fn a_design_with_a_fork_keeps_declaration_order() {
    // On the native back end an arm that ends gives its number to the next one, and the numbers are
    // the order of the arms that one event wakes. So the order hangs on which arm ended before which
    // `fork` ran, and the classes would change that. Both oracles, with the processes in any order.
    let loops = "integer c = 0; always @(posedge clk) if (c < 3) begin c <= c + 1; fork
begin #3; repeat (2) @(posedge clk); $display(\"a%0t\", $time); end
begin #4; repeat (3) @(posedge clk); $display(\"b%0t\", $time); end join_none end";
    // With the classes: a45|b45.
    check_on(&["native"], &clocked("", loops), "a25|b35|a35|b45|a45|b55");
    // Two arms end at one time, one of them behind an `always @*`. With the classes: n|v.
    let arms = "initial begin fork @(y); begin repeat (3) @(posedge clk); $display(\"v\"); end @(z); join_none
#8 fork begin repeat (2) @(posedge clk); $display(\"n\"); end join_none end";
    let logic = "always @* z = x ^ 3;";
    let write = "initial begin @(x); y = 1; end";
    for bodies in [
        [arms, logic, write],
        [write, logic, arms],
        [logic, write, arms],
    ] {
        let bodies = bodies.join("\n");
        let src = format!("reg [3:0] x = 0, y = 0, z; initial #7 x = 1;\n{bodies}");
        check_on(&["native"], &clocked("", &src), "v|n");
    }
    // Every `fork` does that, and the one that `a <= @(ev) b;` makes. iverilog (it ends on an
    // assertion of its own at the task); verilator, which has the classes here: x0.
    for body in [
        "initial fork #1; join",
        "initial fork #1; join_none",
        "task automatic t; fork #1; #2; join_any endtask initial t;",
        "initial b <= @(posedge clk) 1;",
    ] {
        check(&counted("#5", body), "x1");
    }
    check(&counted("#5", "initial #1;"), "x0");
}

#[test]
fn an_assertion_samples_before_the_clocked_bodies_of_every_design() {
    // verilator; iverilog runs no concurrent assertions.
    let clock = "reg [3:0] c = 0; wire o; assign o = c[0]; integer k = 0;
always @(posedge o) k = k + 1;";
    let property =
        "assert property (@(posedge clk) c < 3) else if ($time < 40) $display(\"f%0t\", $time);";
    let count = "always @(posedge clk) c = c + 1;";
    for bodies in [[property, count], [count, property]] {
        check(
            &clocked("", &format!("{clock}\n{}", bodies.join("\n"))),
            "f35",
        );
    }
    check(
        &clocked(
            "",
            &format!(
                "reg [3:0] c = 0; initial begin wait (c == 2); $display(\"w%0t\", $time); end
assert property (@(posedge clk) c != 2) else $display(\"f%0t\", $time);\n{count}"
            ),
        ),
        "w15|f25",
    );
}

#[test]
fn declaration_order_where_the_simulators_part() {
    // As iverilog, but for the third, where it prints `x1` at each edge. verilator: 0, n0,
    // x1|x0|x1|x0|n2|x1|x0, x0, x0.
    for (before, body, want) in [
        (
            DFF,
            r#"wire q1; reg x = 0, a = 0; dff u(q1, x, 1'b1); always @(posedge clk) x = ~x;
initial begin @(posedge clk); a = 1; end initial begin @(posedge a); $display("%b", x); end"#,
            "1",
        ),
        (
            "",
            r#"integer n = 0; initial #0; always @(posedge clk) fork n = n + 1; join_none
initial begin @(posedge clk); fork $display("n%0d", n); join_none end"#,
            "n1",
        ),
        (
            "",
            r#"reg x = 0; integer n = 0; always @(posedge clk) $display("x%b", x);
always @(posedge clk) x = ~x; always @(posedge x) n = n + 1; initial #38 $display("n%0d", n);"#,
            "x0|x1|x0|x1|n2|x0|x1",
        ),
        (
            "",
            r#"reg x = 0, a = 0; always @(posedge clk) x = ~x; initial wait (x);
initial begin @(posedge clk); a = 1; end initial begin @(posedge a); $display("x%b", x); end"#,
            "x1",
        ),
        (
            "",
            r#"reg x = 0, a = 0; wire [1:0] v; assign v[0] = x; always @(posedge clk) x = ~x;
initial begin @(posedge clk); a = 1; end initial begin @(posedge a); $display("x%b", x); end"#,
            "x1",
        ),
    ] {
        check(&clocked(before, body), want);
    }
}
