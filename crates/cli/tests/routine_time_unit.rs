//! A routine's body counts time in the unit of the scope that DECLARES the routine, from
//! wherever it is called (IEEE 1800-2017 §3.14.2.1: a `` `timescale `` sets the unit "for
//! all design elements that follow this directive"; §3.14.2.3 b; §20.3.1: `$time` is
//! "scaled to the time unit of the module that invoked it").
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
    let dir = std::env::temp_dir().join(format!("vita_rtu_{}_{name}", std::process::id()));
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

#[test]
fn a_package_task_waits_in_the_packages_unit() {
    for (life, name) in [("", "pkg_static"), ("automatic", "pkg_auto")] {
        let src = format!(
            r#"
`timescale 1ns/1ps
package p;
  task {life} a(input int k);
    real r; int i;
    #3;     $display("> lit %0.4f", $realtime);
    #(k);   $display("> var %0.4f", $realtime);
    #2.6;   $display("> real %0.4f", $realtime);
    r = 1.4;
    #(r);   $display("> rvar %0.4f", $realtime);
    #(5ns); $display("> tlit %0.4f", $realtime);
    i = #(k + 1) 7; $display("> intra %0.4f", $realtime);
  endtask
endpackage
`timescale 100ns/1ns
module top;
  import p::*;
  initial begin a(4); $display("> top %0.4f", $realtime); end
endmodule
"#
        );
        // 3 + 4 + 2.6 + 1.4 + 5 + 5 ns, one fifth of the caller's unit.
        check(
            name,
            &src,
            &[
                "lit 3.0000",
                "var 7.0000",
                "real 9.6000",
                "rvar 11.0000",
                "tlit 16.0000",
                "intra 21.0000",
                "top 0.2100",
            ],
        );
    }
}

/// The other direction: the callee's unit and precision are the coarser ones, so 2.6 of
/// them is 2600 of the caller's and rounds at the callee's precision (2.64 is 2.6, §3.14.1:
/// Icarus 13.0; Verilator 5.054 does not round it and agrees on every other step).
#[test]
fn a_module_task_called_by_name_waits_in_its_own_unit_and_precision() {
    let src = r#"
`timescale 1us/100ns
module drv;
  int q = 0;
  task s(input int k); #3; #(k) $display("> s %0.4f", $realtime); endtask
  task automatic a(input int k);
    #(k); #2.64;
    $display("> a %0.4f", $realtime);
    q <= #(k) 5;
    @(q) $display("> nba %0.4f q=%0d", $realtime, q);
    fork
      #(k) $display("> arm1 %0.4f", $realtime);
      begin #0.7; $display("> arm2 %0.4f", $realtime); end
    join
  endtask
endmodule
`timescale 1ns/1ps
module top;
  drv u();
  initial begin u.a(2); u.s(1); $display("> top %0.4f", $realtime); end
endmodule
"#;
    check(
        "module",
        src,
        &[
            "a 4.6000",
            "nba 6.6000 q=5",
            "arm2 7.3000",
            "arm1 8.6000",
            "s 12.6000",
            "top 12600.0000",
        ],
    );
}

#[test]
fn a_clock_read_in_a_function_counts_in_the_functions_unit() {
    let src = r#"
`timescale 1ns/1ps
package p;
  function int s(input int k); return $time + k; endfunction
  function automatic int a(input int k); if ($time > 150) return $stime + k; return -k; endfunction
  function int r(input int k); return $rtoi($realtime * 10.0) + k; endfunction
endpackage
module drv;
  function automatic int h(input int k); return $time * k; endfunction
endmodule
`timescale 100ns/1ns
module top;
  import p::*;
  drv u();
  initial begin
    #2 $display("> %0d %0d %0d %0d %0d", s(1), a(1), r(1), u.h(3), $time);
    if (s(0) == 200) $display("> cond");
    $display("> %0d", s($time));
  end
endmodule
"#;
    // `s($time)`: the actual is the caller's (2), the body's own read is not (200).
    check("clock", src, &["201 201 2001 600 2", "cond", "202"]);
}

/// §21.2.1.3: `%t` scales its argument from the unit of the scope that displays it.
#[test]
fn percent_t_in_a_routine_scales_from_the_routines_unit() {
    let src = r#"
`timescale 1ns/1ps
package p;
  task automatic a(input int k);
    string s;
    #(k);
    $display("> d %0t %0t", k, $realtime);
    s = $sformatf("%0t", 7);
    $display("> sf %s", s);
    $strobe("> st %0t %0d", $time, $time);
    #1;
  endtask
endpackage
`timescale 100ns/1ns
module top;
  import p::*;
  initial begin
    a(3);
    $timeformat(-9, 3, " ns", 0);
    #1 a(2);
    $display("> top %0t", 1);
  end
endmodule
"#;
    check(
        "pct_t",
        src,
        &[
            "d 3000 3000",
            "sf 7000",
            "st 3000 3",
            "d 2.000 ns 106.000 ns",
            "sf 7.000 ns",
            "st 106.000 ns 106",
            "top 100.000 ns",
        ],
    );
}

/// §21.2.3: a `$monitor` prints when an argument changes, except for `$time`, `$stime` and `$realtime`.
/// In a routine that counts in another unit than its caller they are the same three calls: a step
/// of the clock alone prints no line.
#[test]
fn a_monitor_in_a_routine_does_not_print_for_the_time_alone() {
    let src = r#"
`timescale 1ns/1ps
package p;
  int v = 1;
  task watch(input int a); $monitor("> m %0d %0t %0.1f %0d %0d", $time, $time, $realtime, $stime, v); endtask
endpackage
`timescale 100ns/1ns
module top;
  import p::*;
  logic clk = 0;
  always #1 clk = ~clk;
  initial begin
    #2 watch(1);
    #5 v = 2;
    #4 v = 3;
    #3 $finish;
  end
endmodule
"#;
    check(
        "monitor",
        src,
        &[
            "m 200 200000 200.0 200 1",
            "m 700 700000 700.0 700 2",
            "m 1100 1100000 1100.0 1100 3",
        ],
    );
}

/// Three units: a function imported into a second package keeps the unit of the package
/// that declares it, under the importer's body and the module's call.
#[test]
fn a_nested_call_counts_each_body_in_its_own_unit() {
    let src = r#"
`timescale 1ns/1ps
package a;
  function int fs(input int k); return $time + k; endfunction
  function automatic int fa(input int k); if (k > 0) return $time + k; return 0; endfunction
endpackage
`timescale 10ns/1ns
package b;
  import a::*;
  function automatic int g(input int k); return fs(k) * 1000 + $time; endfunction
  function int h(input int k); return fa(k) * 1000 + $time; endfunction
endpackage
`timescale 100ns/1ns
module top;
  import b::*;
  initial #2 $display("> %0d %0d %0d", g(1), h(2), $time);
endmodule
"#;
    check("nested", src, &["201020 202020 2"]);
}

/// §13.5.3: a default is evaluated "in the scope containing the subroutine declaration".
/// Verilator 5.054 prints this; Icarus 13.0 prints 2, the caller's clock.
#[test]
fn the_default_of_a_package_routines_formal_is_in_the_packages_unit() {
    let src = r#"
`timescale 1ns/1ps
package p;
  function automatic int f(input int t = $time); return t; endfunction
endpackage
`timescale 100ns/1ns
module top;
  import p::*;
  initial #2 $display("> %0d %0d", f(), f($time));
endmodule
"#;
    check("default", src, &["200 2"]);
}

/// A continuous assign that calls such a function is evaluated when an operand changes and
/// not when another net does: 202 is the value of the change of `k` at 200 ns. Icarus 13.0
/// prints this; Verilator 5.054 re-evaluates the call at every step.
#[test]
fn a_continuous_assign_keeps_the_clock_value_of_its_last_change() {
    let src = r#"
`timescale 1ns/1ps
package p;
  function int now(input int k); return $time + k; endfunction
endpackage
`timescale 100ns/1ns
module top;
  import p::*;
  int k = 1, other = 0;
  wire [31:0] y = now(k);
  wire [31:0] z = other + 1;
  initial begin
    #1 other = 1;
    #1 k = 2;
    #1 other = 5;
    #1 $display("> %0d %0d", y, z);
  end
endmodule
"#;
    check("cont_assign", src, &["202 6"]);
}

/// A class method is one more routine: its clock is its module's.
#[test]
fn a_class_method_counts_in_the_unit_of_its_module() {
    let src = r#"
`timescale 1ns/1ps
module drv;
  class C;
    function int f(input int k); $display("> m %0t %0d", $time, $time); return $time + k; endfunction
  endclass
  C c;
  initial c = new;
  task t; $display("> c %0d", c.f(1)); endtask
endmodule
`timescale 100ns/1ns
module top;
  drv u();
  initial #2 u.t();
endmodule
"#;
    check("class", src, &["m 200000 200", "c 201"]);
}

/// §3.14.3: the global precision is the finest of the design, a package's included, so
/// `%0t` prints picoseconds here.
#[test]
fn a_package_has_a_unit_and_a_precision_of_its_own() {
    let src = r#"
`timescale 1ns/1ps
package p;
  parameter time T = 3;
endpackage
`timescale 1ns/1ns
module top;
  import p::*;
  initial begin #T; $display("> %0d %0t %0d", T, $time, $time); end
endmodule
"#;
    check("pkg_precision", src, &["3 3000 3"]);
}

/// A time literal folds to a whole number of units, so `5ns / 2` would be 2 in the unit of its
/// package. A design that uses a time literal as a value in a package, an interface or a class
/// therefore gives them no unit of their own, and a package's constant counts in global ticks:
/// the ratio and the delay of the package's own task are right, and `T` itself is KNOWN WRONG
/// (both simulators print 5 for it, 3 for `H` with `%0d`, and 7.5 at the end).
#[test]
fn a_time_literal_in_a_packages_constant_counts_in_ticks_known_wrong() {
    let src = r#"
`timescale 1ns/1ps
package p;
  localparam T = 5ns; localparam H = T/2; localparam int R = 100ns/H; localparam S = 2500ps;
  task automatic a; #H $display("> own %0.3f", $realtime); endtask
endpackage
module top;
  import p::*;
  initial begin
    $display("> %0d %0d %0d %0d %0d", T, H, R, H > 2, S);
    a();
    #T $display("> top %0.3f", $realtime);
  end
endmodule
"#;
    check(
        "pkg_ticks",
        src,
        &["5000 2500 40 1 2500", "own 2500.000", "top 7500.000"],
    );
}

/// The same for a class, whose methods are lowered in ticks: a literal anywhere in it. The
/// ratio is right ; both simulators print 5 and 40.
#[test]
fn a_time_literal_in_a_class_counts_in_ticks_known_wrong() {
    let src = r#"
`timescale 1ns/1ps
module top;
  class C;
    task go; int n; n = 100ns/(5ns/2); $display("> %0d %0d %0d", 5ns, n, $time); endtask
  endclass
  C c;
  initial begin c = new; #3 c.go(); end
endmodule
"#;
    check("class_ticks", src, &["5000 40 3"]);
}

/// A literal that is a whole delay value is scaled exactly, and one in a module counts in the
/// module's unit: the package keeps its own.
#[test]
fn a_time_literal_as_a_whole_delay_leaves_the_packages_unit() {
    let src = r#"
`timescale 1ns/1ps
package p;
  logic d;
  task automatic a(input int k); #(k); #1ns; d = #1ns 1; $display("> in %0d", $time); endtask
endpackage
`timescale 100ns/1ns
module top;
  import p::*;
  localparam T = 100ns;
  initial begin a(3); #T $display("> out %0.2f", $realtime); end
endmodule
"#;
    check("pkg_keeps_unit", src, &["in 5", "out 1.05"]);
}

/// The same in an interface: `#5ns` and `= #5ns` are exact, so `#5` keeps its 50 ns. The
/// lines are Icarus's ; Verilator counts an interface in the unit of its module.
#[test]
fn a_time_literal_as_a_whole_delay_leaves_the_interfaces_unit() {
    let src = r#"
`timescale 10ns/1ns
interface ib;
  logic d;
  task automatic w();
    #5ns; #5; $display("> num %0t", $time);
    d = #5ns 1; $display("> intra %0t %0d", $realtime, $time);
  endtask
endinterface
`timescale 1ns/1ns
module top;
  ib u();
  initial begin u.w(); $display("> out %0t", $time); end
endmodule
"#;
    check("ifc_keeps_unit", src, &["num 60", "intra 60 6", "out 60"]);
}

/// A literal used as a value in a routine, a process or a continuous assignment turns it as
/// one in a constant does: the code counts in the unit of the module. 100 ns are 20 times
/// 5 ns whatever the units, and the finer unit of the module makes the quotient of 2.5 ns
/// right.
#[test]
fn a_ratio_of_time_literals_holds_in_a_finer_module() {
    for (own, top, expr, want) in [
        ("1ns/1ps", "1ps/1ps", "100ns / (5ns / 2)", "40"),
        ("10ns/1ns", "1ns/1ns", "100ns / 5ns", "20"),
        ("1us/1ns", "1ns/1ns", "100ns / 5ns", "20"),
    ] {
        let f = format!("function automatic int f(); return {expr}; endfunction");
        for (n, (kind, body, using, read)) in [
            ("package", f.clone(), "import p::*;", "f()"),
            ("interface", f, "p u();", "u.f()"),
            (
                "interface",
                format!("int n; initial n = {expr};"),
                "p u();",
                "u.n",
            ),
            (
                "interface",
                format!("wire [31:0] n; assign n = {expr};"),
                "p u();",
                "u.n",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let head = if kind == "package" {
                "package p;"
            } else {
                "interface p;"
            };
            let src = format!(
                "`timescale {own}\n{head} {body} end{kind}\n`timescale {top}\n\
                 module top; {using} initial #1 $display(\"> %0d\", {read}); endmodule\n"
            );
            check(
                &format!("ratio_{n}_{}", own.replace('/', "_")),
                &src,
                &[want],
            );
        }
    }
}

/// The precision of a package without a unit does not count: the tick is the module's 1 ns,
/// for the elaboration and for what prints `%t` alike.
#[test]
fn the_tick_is_the_modules_beside_a_time_literal_in_a_finer_package() {
    let src = r#"
`timescale 1ns/1ps
package p; function automatic int f(); return 100ns / 20ns; endfunction endpackage
`timescale 10ns/1ns
module top;
  import p::*;
  initial begin
    #3 $display("> %0d %0t %0d", f(), $time, $time);
    #0.3 $display("> %0t %0.2f", $realtime, $realtime);
  end
endmodule
"#;
    check("tick_of_modules", src, &["5 30 3", "33 3.30"]);
}

/// The tick the run is told is the one the design was elaborated in: `$timeformat` divides
/// by it and a waveform file names it, one-shot, staged and through a library. The text is
/// both simulators' ; their waveform files count in the package's 1 ps.
#[test]
fn the_run_is_told_the_tick_of_the_elaboration() {
    let src = r#"
`timescale 1ns/1ps
package p; function automatic int f(); return 100ns / 20ns; endfunction endpackage
`timescale 10ns/1ns
module top;
  import p::*;
  logic a = 0;
  initial begin
    $dumpfile("o.vcd"); $dumpvars(0, top); $timeformat(-9, 1, "ns", 8);
    #3 a = 1; $display("> %0d %t", f(), $time);
    #1 $finish;
  end
endmodule
"#;
    let dir = std::env::temp_dir().join(format!("vita_rtu_{}_tick", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.sv"), src).unwrap();
    let staged: [&[&str]; 3] = [
        &["vcmp", "t.sv", "-o", "t.vu"],
        &["velab", "t.vu", "-o", "t.velab"],
        &["vrun", "t.velab"],
    ];
    let library: [&[&str]; 3] = [
        &["vcmp", "--work", "work=wl", "t.sv"],
        &["velab", "-L", "work=wl", "--top", "top", "-o", "l.velab"],
        &["vrun", "l.velab"],
    ];
    for (route, cmds) in [
        ("one-shot", &[&["t.sv"][..]][..]),
        ("staged", &staged),
        ("library", &library),
    ] {
        let _ = std::fs::remove_file(dir.join("o.vcd"));
        // Every command of the route runs, in order; the last one's output is checked.
        let (last, before) = cmds.split_last().unwrap();
        for c in before {
            vita(&dir, c);
        }
        let out = vita(&dir, last);
        assert_eq!(lines(&out), ["5   30.0ns"], "{route}");
        let vcd = std::fs::read_to_string(dir.join("o.vcd")).unwrap();
        assert!(vcd.contains("$timescale 1ns $end"), "{route}:\n{vcd}");
        assert!(vcd.contains("\n#30\n"), "{route}:\n{vcd}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A sleeping process of a module asks its condition in the module's unit in such a design too.
#[test]
fn a_sleeper_keeps_its_modules_unit_beside_a_time_literal_in_a_package() {
    let src = r#"
`timescale 1ns/1ps
package p; localparam T = 5ns; endpackage
`timescale 10ns/1ns
module slp(input logic go);
  initial begin wait (go && $time < 5) $display("> woke %0d", $time); end
endmodule
`timescale 1ns/1ns
module top;
  import p::*;
  logic go = 0;
  slp u(go);
  initial begin #20 go = 1; #5 $display("> %0d %0d", $time, T); end
endmodule
"#;
    check("sleeper_ticks", src, &["woke 2", "25 5"]);
}

/// A package before the first `` `timescale `` has no unit: §3.14.2.3 calls the design an
/// error and leaves the default to the tool (Icarus 13.0 takes 1 s, Verilator 5.054 the next
/// directive's). It is counted in its caller's; the governed package beside it is not.
#[test]
fn a_package_before_the_first_timescale_is_counted_in_its_callers_unit() {
    let src = r#"
package n;
  task automatic a; #0.5; #3; $display("> n %0.3f %0t", $realtime, $realtime); endtask
endpackage
`timescale 10ns/10ps
package p;
  function int now(input int k); return $time * 100 + k; endfunction
endpackage
`timescale 100ns/1ps
module top;
  import n::*;
  import p::*;
  initial begin a(); $display("> p %0d", now(1)); end
endmodule
"#;
    check("no_timescale", src, &["n 3.500 350000", "p 3501"]);
}

/// Its caller can be a method of a class at file scope, which has no unit either: both count in the
/// finest precision of the modules, 1 ns, not in the 1 ps tick that `p` alone asks for. As above the
/// design is an error by §3.14.2.3 and the default is the tool's: Verilator 5.054 prints this line,
/// Icarus 13.0 `2 1` (1 s).
#[test]
fn a_package_before_the_first_timescale_called_from_a_class_counts_in_the_modules_precision() {
    let src = r#"
package n;
  function automatic int f(); return int'($time) + 2; endfunction
endpackage
`timescale 1ns/1ps
package p; localparam int K = 1; endpackage
`timescale 1ns/1ns
class C;
  function int g(); return n::f(); endfunction
endclass
module top;
  C c;
  initial begin c = new; #5 $display("> %0d %0d", c.g(), p::K); end
endmodule
"#;
    check("no_timescale_class", src, &["7 1"]);
}

/// The compilation-unit scope and such a package count as they did without `p`, whose finer
/// precision only makes the global tick finer. Verilator 5.054 prints the same.
#[test]
fn a_finer_package_does_not_move_the_literals_of_a_scope_without_a_unit() {
    let src = r#"
package n;
  parameter time T = 3ns;
endpackage
`timescale 1ns/1ps
package p;
  localparam int K = 1;
endpackage
`timescale 1ns/1ns
class C;
  function int f(input int k); if ($time > 5ns) return 100 + k; return k; endfunction
endclass
module top;
  C c;
  initial begin
    c = new;
    #(n::T) $display("> %0d %0d %0d", n::T, $time, c.f(1));
    #4 $display("> %0d", c.f(1));
  end
endmodule
"#;
    check("unitless", src, &["3 3 1", "101"]);
}

/// §3.14.2.3 names the interface beside the module: its routine and its processes count in
/// its own unit, and its precision is part of the design's. Icarus 13.0 prints this;
/// Verilator 5.054 ignores the interface's directive and prints `rt 3.0000` in `top`.
#[test]
fn an_interface_has_a_unit_of_its_own() {
    let src = r#"
`timescale 1ns/1ps
interface bus;
  task a(input int k); #(k) $display("> in %0d %0t", $time, $time); endtask
  initial #5.25 $display("> own %0.2f", $realtime);
endinterface
`timescale 100ns/1ns
module top;
  bus b();
  initial begin
    b.a(3);
    $display("> rt %0.4f", $realtime);
    #1 $display("> rt %0.4f", $realtime);
  end
endmodule
"#;
    check(
        "interface",
        src,
        &["in 3 3000", "rt 0.0300", "own 5.25", "rt 1.0300"],
    );
}

/// A design that uses a time literal as a value in a package counts every scope in ticks, and a
/// task of a MODULE called from another module counts its `#3` in the caller's unit: `3 3` here.
/// Both simulators print `3 3000`, the 3 ns of the task's own unit. The text is the released
/// build's, kept because giving the modules their own unit back here lost answers that the
/// released build gets right for the packages, interfaces and classes of such a design.
#[test]
fn a_module_task_beside_a_time_literal_in_a_package_counts_in_the_callers_unit_known_wrong() {
    let src = r#"
`timescale 1ns/1ns
package p;
  localparam time LT = 5ns;
endpackage
`timescale 1ns/1ps
module sub;
  task automatic wait3(output int t); #3; t = $time; endtask
endmodule
`timescale 1ps/1ps
module top;
  sub s();
  int t;
  initial begin s.wait3(t); $display("> %0d %0t", t, $time); end
endmodule
"#;
    check("module_task_ticks", src, &["3 3"]);
}

/// A class at file scope is one more place for the time literal that turns the design to ticks:
/// the package's 1 ps does not make the tick, and `%0t` of 3 ns prints 3. Verilator 5.054 prints
/// `5 3000` (Icarus 13.0 `0 3000`). The text is the released build's, kept because counting a
/// class, a package and an interface in their own unit lost answers the released build gets right.
#[test]
fn a_time_literal_in_a_class_at_file_scope_counts_in_ticks_known_wrong() {
    let src = r#"
`timescale 1ns/1ps
package p;
  localparam int K = 1;
endpackage
`timescale 1ns/1ns
class C;
  function int val(); return int'(5ns); endfunction
endclass
module top;
  C c;
  initial begin c = new; #3 $display("> %0d %0t", c.val(), $time); end
endmodule
"#;
    check("file_class_ticks", src, &["5 3"]);
}
