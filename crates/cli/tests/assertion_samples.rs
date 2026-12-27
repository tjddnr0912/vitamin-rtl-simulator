//! What a concurrent assertion reads, and when its action runs (IEEE 1800-2017 §16.5.1, §16.12,
//! §16.14.1, §16.9.3).
//!
//! A checker takes its values ahead of the bodies that its clock wakes, so it does not see what a
//! test bench writes with `=` behind `@(posedge clk)`. Its action runs behind the clocked bodies,
//! before the nonblocking updates. The condition of a `disable iff` is no sampled value: it is read
//! where the action runs, and it ends the attempts under way at any time.
//!
//! Oracle: verilator 5.054, each cell run on it (iverilog has no concurrent assertions). Every cell
//! runs on all three backends.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn vita_on(src: &str, backend: &str) -> (String, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_asmp_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(&path)
        .args(["--backend", backend])
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
        .collect();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    (lines.join("|"), err)
}

/// `a`, a reset and data that the bench drives ; a clocked body that prints when it sees `a`, and
/// counts with `<=`.
fn design(checks: &str, bench: &str) -> String {
    format!(
        "`timescale 1ns/1ns
module top; reg clk = 0, rst = 0, a = 0, b = 0; reg [3:0] n = 0, d = 3; always #5 clk = ~clk;
always @(posedge clk) begin n <= n + 1; if (a) $display(\"%0t a\", $time); end
{checks}
{bench} initial #48 $finish; endmodule
"
    )
}

fn check(checks: &str, bench: &str, want: &str) {
    let src = design(checks, bench);
    for b in ["interp", "vm", "native"] {
        assert_eq!(vita_on(&src, b).0, want, "backend {b}, design:\n{src}");
    }
}

const FAIL: &str = r#"else $display("%0t F%0d", $time, n);"#;

/// `a` is 1 from the first edge to the second, `b` from the second on.
const PULSE: &str = "initial begin @(posedge clk); a = 1; @(posedge clk); a = 0; b = 1; end";

#[test]
fn a_checker_does_not_see_what_the_bench_writes_at_the_edge() {
    // Until this rule: `5 F0|15 a` for the first one. The counter in the action is the old one.
    for (property, want) in [
        ("!a", "5 a|15 F1"),
        ("a |-> b", "5 a|15 F1"),
        ("a |=> !b", "5 a|25 F2"),
        ("$rose(a) |-> b", "5 a|15 F1"),
        ("a |-> ##1 !b", "5 a|25 F2"),
        ("(!a) or (n > 3)", "5 a|15 F1"),
    ] {
        let assert = format!("assert property (@(posedge clk) {property}) {FAIL}");
        check(&assert, PULSE, want);
    }
    // A local variable of the property.
    check(
        &format!(
            "property p; logic [3:0] v; @(posedge clk) (a, v = d) |=> d != v; endproperty
assert property (p) {FAIL}"
        ),
        PULSE,
        "5 a|25 F2",
    );
    check(
        &format!(r#"assert property (@(posedge clk) !a) $display("%0t P%0d", $time, n); {FAIL}"#),
        PULSE,
        "5 a|5 P0|15 F1|25 P2|35 P3|45 P4",
    );
}

#[test]
fn a_checker_of_two_clocks() {
    // verilator does not take this property. By hand: `a` is 1 at the edge of `clk` at 15, `b` is
    // read at the next edge of `c2`, at 21.
    let src = design(
        "reg c2 = 0; always #7 c2 = ~c2;
assert property (@(posedge clk) a |=> @(posedge c2) b);",
        "initial begin @(posedge clk); a = 1; @(posedge clk); a = 0; @(posedge c2); b = 1; end",
    );
    for b in ["interp", "vm", "native"] {
        let (out, err) = vita_on(&src, b);
        assert_eq!(out, "5 a", "backend {b}");
        let at: Vec<&str> = err.matches("[at time 21]").collect();
        assert_eq!(at.len(), 1, "backend {b}:\n{err}");
        assert_eq!(err.matches("violation").count(), 1, "backend {b}:\n{err}");
    }
}

#[test]
fn the_condition_of_a_disable_iff_is_no_sampled_value() {
    let on =
        "initial begin a = 1; @(posedge clk); @(posedge clk); rst = 1; @(posedge clk); a = 0; end";
    let off =
        "initial begin a = 1; rst = 1; @(posedge clk); @(posedge clk); rst = 0; @(posedge clk); a = 0; end";
    // Between two edges of the clock, and at an edge with `<=`.
    let pulse = "initial begin a = 1; @(posedge clk); a = 0; #2 rst = 1; #2 rst = 0; end";
    let late =
        "initial begin a = 1; @(posedge clk); @(posedge clk); rst <= 1; @(posedge clk); rst <= 0;
@(posedge clk); a = 0; end";
    for (property, bench, want) in [
        ("a |-> b", on, "5 a|5 F0|15 a"),
        ("a |=> b", on, "5 a|15 a"),
        ("a |-> ##2 b", on, "5 a|15 a"),
        ("a |-> b", off, "5 a|15 a|15 F1|25 F2"),
        ("a |=> b", off, "5 a|15 a|25 F2|35 F3"),
        ("a |-> ##2 b", off, "5 a|15 a|35 F3|45 F4"),
        ("a |-> b", pulse, "5 F0"),
        ("a |=> b", pulse, ""),
        ("a |-> ##2 b", pulse, ""),
        ("a |-> b", late, "5 a|5 F0|15 a|15 F1|25 a|35 F3"),
        ("a |=> b", late, "5 a|15 a|15 F1|25 a|45 F4"),
        ("a |-> ##2 b", late, "5 a|15 a|25 a"),
    ] {
        let assert =
            format!("assert property (@(posedge clk) disable iff (rst) {property}) {FAIL}");
        check(&assert, bench, want);
    }
    check(
        &format!(
            r#"assert property (@(posedge clk) disable iff (rst) !a) $display("%0t P", $time); {FAIL}"#
        ),
        on,
        "5 a|5 F0|15 a",
    );
    check(
        &format!(
            "default disable iff (rst || n == 2); assert property (@(posedge clk) a |=> b) {FAIL}"
        ),
        "initial a = 1;",
        "5 a|15 a|15 F1|25 a|35 a|45 a|45 F4",
    );
    // An x does not disable (§16.13.5).
    check(
        &format!("reg r; assert property (@(posedge clk) disable iff (r) a |-> b) {FAIL}"),
        "initial begin a = 1; @(posedge clk); a = 0; end",
        "5 F0",
    );
}

#[test]
fn a_cover_counts_by_the_same_rules() {
    // By hand: verilator prints no count. `a` is 1 at 15, and at 15, 25 and 35 in the second one,
    // where `rst` rises at the edge at 25.
    check(
        "cover property (@(posedge clk) a);",
        PULSE,
        "5 a|Cover property hits: 1",
    );
    check(
        "cover property (@(posedge clk) disable iff (rst) a);",
        "initial begin @(posedge clk); a = 1; repeat (2) @(posedge clk); rst = 1; @(posedge clk); a = 0; end",
        "5 a|15 a|25 a|Cover property hits: 1",
    );
    // The attempt of the edge at 5 began under `rst`, which falls at 12.
    check(
        "cover property (@(posedge clk) disable iff (rst) a ##1 b);",
        "initial begin rst = 1; a = 1; b = 1; #12 rst = 0; end",
        "5 a|15 a|25 a|35 a|45 a|Cover property hits: 3",
    );
}

#[test]
fn sampled_in_an_action_is_what_the_clock_found() {
    let regs = "reg [11:4] w = 1; reg [0:7] u = 1; reg signed [3:0] g = -3; parameter K = 5;
logic [1:0][3:0] p = 8'h5a;";
    let bench = "initial begin @(posedge clk); a = 1; d = 7; w = 8'h5a; u = 8'h5a;
@(posedge clk); d = 9; w = 8'hc3; u = 8'hc3; @(posedge clk); a = 0; d = 1; end";
    for (e, want) in [
        ("$sampled(d)", ["7", "9"]),
        ("$sampled(d + n)", ["8", "11"]),
        ("$sampled(d[2:0])", ["7", "1"]),
        ("$sampled(w[7:4])", ["10", "3"]),
        ("$sampled(w[n+3])", ["0", "1"]),
        ("$sampled(w[4+:4])", ["10", "3"]),
        ("$sampled(u[0:3])", ["5", "12"]),
        ("$sampled({d, w[5:4]})", ["30", "39"]),
        ("$sampled(d == 7 ? w : 8'd0)", ["90", "0"]),
        ("$sampled(K + d)", ["12", "14"]),
        ("$sampled(g)", ["-3", "-3"]),
        ("$sampled(p[1])", ["5", "5"]),
        ("d", ["9", "1"]),
    ] {
        check(
            &format!(
                r#"{regs} assert property (@(posedge clk) !a) else $display("%0t %0d", $time, {e});"#
            ),
            bench,
            &format!("5 a|15 a|15 {}|25 {}", want[0], want[1]),
        );
    }
    // §16.9.3 and the type of `r`. verilator rounds it: 1.00 and 3.00.
    check(
        r#"real r = 0.5; assert property (@(posedge clk) !a) else $display("%0t %0.2f", $time, $sampled(r));"#,
        "initial begin @(posedge clk); a = 1; r = 1.25; @(posedge clk); r = 2.5; @(posedge clk); a = 0; end",
        "5 a|15 a|15 1.25|25 2.50",
    );
}

#[test]
fn what_an_action_writes_no_body_of_its_clock_sees_at_that_edge() {
    let shown = r#"always @(posedge clk) $display("%0t e%b", $time, e);"#;
    for action in [
        "else e = 1;",
        "e = 0; else e = 1;",
        "else t;",
        "else begin e = 0; e = 1; end",
    ] {
        check(
            &format!(
                "reg e = 0; task t; e = 1; endtask {shown} assert property (@(posedge clk) !a) {action}"
            ),
            PULSE,
            if action.starts_with("e = 0") {
                "5 a|5 e0|15 e0|25 e1|35 e0|45 e0"
            } else {
                "5 a|5 e0|15 e0|25 e1|35 e1|45 e1"
            },
        );
    }
    // By the standard: §4.4.2.7 puts the action into the Reactive region, behind the flop. In
    // verilator a flop takes the new `e` at 15, although a `$display` beside it prints the old one.
    check(
        r#"reg e = 0, q = 0; always @(posedge clk) q <= e;
always @(negedge clk) $display("%0t q%b", $time, q); assert property (@(posedge clk) !a) else e = 1;"#,
        PULSE,
        "5 a|10 q0|20 q0|30 q1|40 q1",
    );
}

/// §19.3: "a coverage point is sampled the instant the clocking event takes place".
#[test]
fn a_clocked_covergroup_samples_at_its_event() {
    for (item, bench, want) in [
        // By the standard: 0, 1 and 2; 0 and 3. verilator samples behind the bench: 50.00, 25.00.
        (
            "a",
            "@(posedge clk); a = 1; @(posedge clk); a = 2; @(posedge clk);",
            "75.00",
        ),
        ("a", "@(posedge clk); a = 3; @(posedge clk);", "50.00"),
        // = verilator.
        (
            "q",
            "@(posedge clk); a = 1; @(posedge clk); a = 2; @(posedge clk);",
            "75.00",
        ),
        (
            "a",
            "@(posedge clk); a <= 1; @(posedge clk); a <= 2; @(posedge clk);",
            "75.00",
        ),
        (
            "a",
            "@(negedge clk); a = 1; @(negedge clk); a = 2; @(posedge clk);",
            "75.00",
        ),
    ] {
        let src = format!(
            "`timescale 1ns/1ns
module top; reg clk = 0; reg [1:0] a = 0, q = 0; always #5 clk = ~clk;
covergroup cg @(posedge clk); cp: coverpoint {item} {{ bins b[] = {{[0:3]}}; }} endgroup
cg c = new; always @(posedge clk) q <= a;
initial begin {bench} #1 $display(\"%0.2f\", c.get_coverage()); $finish; end endmodule
"
        );
        for b in ["interp", "vm", "native"] {
            assert_eq!(vita_on(&src, b).0, want, "backend {b}, design:\n{src}");
        }
    }
}

#[test]
fn the_nets_between_the_bodies_of_a_checker_stay_out_of_a_wave_file() {
    let dir = std::env::temp_dir().join(format!("vita_asmp_vcd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = design(
        "initial $dumpvars; assert property (@(posedge clk) disable iff (rst) !a) else $display(\"%0d\", $sampled(d));",
        "",
    );
    std::fs::write(dir.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&dir)
        .output()
        .expect("run vita");
    assert!(out.status.success());
    let wave = std::fs::read_to_string(dir.join("dump.vcd")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let names: Vec<&str> = wave
        .lines()
        .filter(|l| l.starts_with("$var"))
        .map(|l| l.split_whitespace().nth(4).unwrap())
        .collect();
    assert_eq!(names, ["clk", "rst", "a", "b", "n", "d"]);
}
