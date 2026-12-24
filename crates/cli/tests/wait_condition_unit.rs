//! The condition of a sleeping process is asked at every wake in that process's own time
//! unit (IEEE 1800-2017 §20.3.1: `$time` returns a time "scaled to the time unit of the
//! program that invoked it"; §9.4.3), whichever process ran last.
//!
//! Every expected line was printed by Icarus Verilog 13.0 and Verilator 5.054 alike,
//! except where a test says which of the two. Each program runs on the three backends and
//! through `vcmp` / `velab` / `vrun`.
use std::path::Path;
use std::process::Command;

fn vita(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run vita");
    assert!(
        out.status.success(),
        "{args:?}:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The program's own lines, all of which start with `> `.
fn lines(out: &str) -> Vec<&str> {
    out.lines().filter_map(|l| l.strip_prefix("> ")).collect()
}

fn check(name: &str, src: &str, want: &[&str]) {
    let dir = std::env::temp_dir().join(format!("vita_wtu_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.sv"), src).unwrap();
    for backend in ["native", "interp", "vm"] {
        let out = vita(&dir, &["--backend", backend, "t.sv"]);
        assert_eq!(lines(&out), want, "{name}, one-shot, {backend}");
    }
    vita(&dir, &["vcmp", "t.sv", "-o", "t.vu"]);
    vita(&dir, &["velab", "t.vu", "-o", "t.velab"]);
    let out = vita(&dir, &["vrun", "t.velab"]);
    assert_eq!(lines(&out), want, "{name}, staged");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A sleeper of unit `su` whose statements are `body`, beside a waker of unit 1 ns that sets
/// `go` at 30 ns and toggles `tick` every 20 ns.
fn sleeper(name: &str, su: &str, body: &str, want: &[&str]) {
    check(
        name,
        &format!(
            "`timescale {su}\nmodule slp(input logic go, input logic tick);\n\
             function automatic logic early(input int z); return $time + z < 5; endfunction\n\
             initial begin {body} end endmodule\n\
             `timescale 1ns/1ns\nmodule top; logic go = 0, tick = 0; slp u(.*);\n\
             initial begin #30 go = 1; end initial repeat (6) #20 tick = ~tick; endmodule\n"
        ),
        want,
    );
}

#[test]
fn the_first_question_at_a_wake_counts_in_the_sleepers_unit() {
    sleeper(
        "first",
        "10ns/1ns",
        "wait (go && $time < 5); $display(\"> %0d\", $time);",
        &["3"],
    );
    sleeper(
        "real",
        "10ns/1ns",
        "wait (go && $realtime < 3.5); $display(\"> %.2f\", $realtime);",
        &["3.00"],
    );
    sleeper(
        "function",
        "10ns/1ns",
        "wait (go && early(0)); $display(\"> %0d\", $time);",
        &["3"],
    );
}

#[test]
fn every_later_question_counts_in_the_sleepers_unit() {
    sleeper(
        "later",
        "10ns/1ns",
        "repeat (2) begin wait (tick && $time < 9); $display(\"> %0d\", $time); \
         wait (!tick); end $display(\"> end %0d\", $time);",
        &["2", "6", "end 8"],
    );
    // Another body writes between the wake and the sleeper's turn, so the condition is
    // asked once more when that body's unit is the one left behind.
    check(
        "again",
        "`timescale 10ns/1ns\nmodule slp(input logic go, input logic [3:0] aux); \
         initial begin wait (go && aux != 9 && $time <= 3); $display(\"> %0d\", $time); end \
         endmodule\n\
         module drv(output logic go); initial begin go = 0; #2 go = 1; end endmodule\n\
         `timescale 1ns/1ps\nmodule top; logic go; logic [3:0] aux = 0; slp s(go, aux); \
         drv d(go); always @(posedge go) aux = 2; \
         initial #101 $display(\"> end %0d\", $time); endmodule\n",
        &["2", "end 101"],
    );
}

/// The other direction: the unit of the waker is the coarse one, so that the sleeper would
/// see too small a time and wake where it must not.
#[test]
fn a_fine_sleeper_beside_a_coarse_waker_stays_asleep() {
    check(
        "fine",
        "`timescale 1ns/1ns\nmodule slp(input logic go); \
         initial begin wait (go && $time < 5); $display(\"> woke\"); end \
         initial begin wait (go && $time > 5); $display(\"> late %0d\", $time); end endmodule\n\
         `timescale 10ns/1ns\nmodule top; logic go = 0; slp u(.*); \
         initial begin #3 go = 1; #1 $display(\"> end %0d\", $time); end endmodule\n",
        &["late 30", "end 4"],
    );
}

/// The question leaves the unit of the process that runs as it was.
#[test]
fn the_question_leaves_the_running_unit_alone() {
    check(
        "left",
        "`timescale 10ns/1ns\nmodule slp(input logic go); \
         initial begin wait (go && $time > 90); $display(\"> no\"); end endmodule\n\
         `timescale 1ns/1ns\nmodule top; logic go = 0; slp u(.*); \
         always @(go) $display(\"> go %0d\", $time); \
         initial begin #30 go = 1; $display(\"> %0d\", $time); #0 $display(\"> %0d\", $time); \
         #5 $display(\"> %0d\", $time); end endmodule\n",
        &["30", "go 30", "30", "35"],
    );
    // A continuous assignment has no body that enters a unit of its own.
    check(
        "assign",
        "`timescale 10ns/1ns\nmodule slp(input logic go); \
         initial begin wait (go && $time > 90); $display(\"> no\"); end endmodule\n\
         `timescale 1ns/1ns\nmodule top; logic go = 0; slp u(.*); \
         wire [31:0] t = go ? $time : 0; initial #30 go = 1; \
         initial #31 $display(\"> %0d\", t); endmodule\n",
        &["30"],
    );
}
