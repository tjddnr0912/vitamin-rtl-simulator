//! A `$strobe` or `$monitor` of an automatic task's own variable is an error (IEEE 1800-2017
//! 13.3.2, ieee1800-2017.txt:14424-14430: a variable of an automatic task "shall not be traced
//! with system tasks such as $monitor and $dumpvars").
//!
//! Before, vita read the variable at the end of the time step, when no task runs: a scalar
//! panicked (`frame read: no active call window`), a dynamic array printed `x`, and another
//! task's `$finish` in the same step made it print THAT task's variable. iverilog 13.0 refuses
//! the same programs (`$strobe argument "v" is an automatic variable`).
//!
//! The refused programs are pinned by their message, the number of errors and the line:column
//! of the argument the caret stands on ; the running ones by the values iverilog 13.0 and
//! verilator 5.054 print (`python3 W/tools/tri.py` on the same sources ; where one tool differs a
//! test says so). `AA` / `BB` are task
//! names, each program runs with the two spellings in both orders.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// `(success, stdout lines, stderr)` of `src` on one back end.
fn run(src: &str, backend: &str) -> (bool, Vec<String>, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_sa_{}_{n}", std::process::id()));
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

/// The `t.sv:line:col` of the first `needle` in `src`.
fn at(src: &str, needle: &str) -> String {
    // `ctx|arg`: the argument starts where `|` stands, in the first `ctxarg` of the source.
    let (ctx, arg) = needle.split_once('|').expect("ctx|arg");
    let off = src
        .find(&format!("{ctx}{arg}"))
        .unwrap_or_else(|| panic!("no {needle}"))
        + ctx.len();
    let line = src[..off].matches('\n').count() + 1;
    let col = off - src[..off].rfind('\n').map_or(0, |i| i + 1) + 1;
    format!("t.sv:{line}:{col}: error[VITA-E3009]")
}

/// `src` is refused with exactly `want.len()` errors ; error `i` stands on the argument `want[i].0` (`ctx|arg`, see `at`)
/// and says `want[i].1` of `want[i].2` in an automatic task. Both orders of the names.
fn refused(src: &str, want: &[(&str, &str, &str)]) {
    for (a, b) in [("t_a", "t_b"), ("t_b", "t_a")] {
        let src = src.replace("AA", a).replace("BB", b);
        let (ok, _, err) = run(&src, "native");
        assert!(!ok, "{a}: accepted:\n{err}");
        assert!(
            !err.contains("panicked") && !err.contains("F4004"),
            "{a}:\n{err}"
        );
        let errs: Vec<&str> = err.lines().filter(|l| l.contains("error[")).collect();
        assert_eq!(errs.len(), want.len(), "{a}:\n{err}");
        for (e, (arg, task, var)) in errs.iter().zip(want) {
            assert!(e.starts_with(&at(&src, arg)), "{a}: caret of {arg}:\n{e}");
            for part in [
                format!("`{task}` of `{var}`, a variable of an automatic task:"),
                "the variable ends with the call".to_string(),
                "prints at the end of the time step".to_string(),
                "IEEE 1800-2017 13.3.2".to_string(),
                "Print it with `$display`, or copy it into a module variable".to_string(),
            ] {
                assert!(e.contains(&part), "{a}: missing `{part}`:\n{e}");
            }
        }
    }
}

/// `src` prints `want` on the three back ends, both orders of the names.
fn prints(src: &str, want: &[&str]) {
    for (a, b) in [("t_a", "t_b"), ("t_b", "t_a")] {
        let src = src.replace("AA", a).replace("BB", b);
        let want: Vec<String> = (want.iter())
            .map(|w| w.replace("AA", a).replace("BB", b))
            .collect();
        for backend in ["native", "interp", "vm"] {
            let (ok, got, err) = run(&src, backend);
            assert!(
                ok && !err.contains("error[") && !err.contains("panicked"),
                "{backend} {a}:\n{err}"
            );
            assert_eq!(got, want, "{backend} {a}");
        }
    }
}

#[test]
fn a_scalar_local_of_a_task_that_waits_is_refused() {
    refused(
        r#"module top;
 task automatic AA(input int n);
  int v;
  for (int i = 0; i < n; i++) begin v = i * 3; $strobe("m %0d", v); #5; end
 endtask
 initial AA(3);
endmodule
"#,
        &[("\"m %0d\", |v", "$strobe", "v")],
    );
}

#[test]
fn a_scalar_local_of_a_task_that_does_not_wait_is_refused() {
    refused(
        r#"module top;
 task automatic AA(input int k); int v; v = k + 1; $strobe("s %0d", v); endtask
 initial begin AA(5); #1 AA(6); #1 $finish; end
endmodule
"#,
        &[("\"s %0d\", |v", "$strobe", "v")],
    );
}

#[test]
fn a_formal_is_refused() {
    refused(
        r#"module top;
 task automatic AA(input int k); $strobe("s %0d", k); endtask
 initial begin AA(5); #1 AA(6); #1 $finish; end
endmodule
"#,
        &[("\"s %0d\", |k", "$strobe", "k")],
    );
}

#[test]
fn an_element_of_a_local_dynamic_array_is_refused() {
    // Before: printed `x` at the end of the step (`s 5` only when a `$finish` ran in the task).
    refused(
        r#"module top;
 task automatic AA(input int k);
  int a[];
  a = new[2]; a[0] = k;
  $strobe("s %0d", a[0]);
  #1;
 endtask
 initial begin AA(5); #1 $finish; end
endmodule
"#,
        &[("\"s %0d\", |a[0]", "$strobe", "a")],
    );
}

#[test]
fn a_local_that_only_indexes_a_module_array_is_refused() {
    refused(
        r#"module top;
 int m[4];
 task automatic AA(input int k); m[k] = k * 7; $strobe("i %0d", m[k]); #1; endtask
 initial begin AA(2); #1 $finish; end
endmodule
"#,
        &[("\"i %0d\", |m[k]", "$strobe", "k")],
    );
}

#[test]
fn a_local_in_a_select_bound_or_a_call_argument_is_refused() {
    refused(
        r#"module top;
 reg [15:0] g;
 function int f(input int a); return a + 1; endfunction
 task automatic AA(input int k);
  $strobe("%h", g[k +: 4]);
  $strobe("%0d", f(k));
  $strobe("%0d", g);
  #1;
 endtask
 initial begin g = 16'hbeef; AA(4); #1 $finish; end
endmodule
"#,
        &[
            ("\"%h\", |g[k +: 4]", "$strobe", "k"),
            ("\"%0d\", |f(k)", "$strobe", "k"),
        ],
    );
}

#[test]
fn one_error_for_each_argument_that_reads_a_local() {
    refused(
        r#"module top;
 int g;
 task automatic AA(input int k);
  int v;
  v = k;
  $strobe("%0d %0d %0d %0d", v, g, k + 1, v + k);
  #1;
 endtask
 initial begin AA(1); #1 $finish; end
endmodule
"#,
        &[
            ("\"%0d %0d %0d %0d\", |v", "$strobe", "v"),
            ("v, g, |k + 1", "$strobe", "k"),
            ("k + 1, |v + k", "$strobe", "k"),
        ],
    );
}

#[test]
fn a_fork_arms_own_variable_is_refused() {
    refused(
        r#"module top;
 task automatic AA(input int k);
  fork begin automatic int w; w = k; $strobe("w %0d", w); #1; end join
 endtask
 initial begin AA(2); #1 $finish; end
endmodule
"#,
        &[("\"w %0d\", |w", "$strobe", "w")],
    );
}

#[test]
fn a_package_tasks_local_is_refused() {
    refused(
        r#"package p;
 task automatic AA(input int k); int v; v = k; $strobe("p %0d", v); #1; endtask
endpackage
module top; import p::*; initial begin AA(5); #1 $finish; end endmodule
"#,
        &[("\"p %0d\", |v", "$strobe", "v")],
    );
}

#[test]
fn monitor_is_refused() {
    refused(
        r#"module top;
 task automatic AA(input int k);
  int v;
  v = k; $monitor("m %0d", v); #1 v = v + 1; #1;
 endtask
 initial begin AA(5); #1 $finish; end
endmodule
"#,
        &[("\"m %0d\", |v", "$monitor", "v")],
    );
}

#[test]
fn fstrobe_is_refused_for_a_value_and_for_the_descriptor() {
    refused(
        r#"module top;
 task automatic AA(input int k);
  int v;
  v = k; $fstrobe(1, "f %0d", v); #1;
 endtask
 initial begin AA(5); #1 $finish; end
endmodule
"#,
        &[("\"f %0d\", |v", "$fstrobe", "v")],
    );
    // The descriptor is read late too.
    refused(
        r#"module top;
 task automatic AA(input int fd); $fstrobe(fd, "f %0d", 7); #1; endtask
 initial begin AA(1); #1 $finish; end
endmodule
"#,
        &[("$fstrobe(|fd", "$fstrobe", "fd")],
    );
}

#[test]
fn all_sixteen_spellings_are_refused() {
    let names = [
        "$monitor",
        "$monitorb",
        "$monitoro",
        "$monitorh",
        "$fmonitor",
        "$fmonitorb",
        "$fmonitoro",
        "$fmonitorh",
        "$strobe",
        "$strobeb",
        "$strobeo",
        "$strobeh",
        "$fstrobe",
        "$fstrobeb",
        "$fstrobeo",
        "$fstrobeh",
    ];
    for n in names {
        let fd = if n.starts_with("$f") { "1, " } else { "" };
        let src = format!(
            "module top;\n task automatic AA(input int k);\n  int v;\n  v = k; {n}({fd}\"%0d\", v); #1;\n endtask\n initial begin AA(5); #1 $finish; end\nendmodule\n"
        );
        refused(&src, &[("\"%0d\", |v", n, "v")]);
    }
}

#[test]
fn module_variables_stay() {
    prints(
        r#"module top;
 int g;
 task automatic AA(input int k); g = k; $strobe("s %0d", g); #1; endtask
 initial begin AA(5); AA(6); #1 $finish; end
endmodule
"#,
        &["s 5", "s 6"],
    );
}

#[test]
fn a_static_tasks_variables_stay_also_in_a_frame() {
    // A recursive static task runs in a frame, its variables are static: one slot for all calls.
    // iverilog 13.0: the three lines below ; verilator 5.054 prints the one line `s 1 3` once.
    prints(
        r#"module top;
 int g;
 task AA(input int k);
  int v;
  v = k + 1; $strobe("s %0d %0d", v, g); g = g + 1; if (k > 0) AA(k - 1);
 endtask
 initial begin AA(2); #1 $finish; end
endmodule
"#,
        &["s 1 3", "s 1 3", "s 1 3"],
    );
}

#[test]
fn a_strobe_in_a_static_task_stays() {
    prints(
        r#"module top;
 task AA(input int k); int v; v = k + 1; $strobe("s %0d", v); endtask
 initial begin AA(5); #1 AA(6); #1 $finish; end
endmodule
"#,
        &["s 6", "s 7"],
    );
}

#[test]
fn an_automatic_local_of_an_initial_block_stays() {
    prints(
        r#"module top;
 initial begin
  automatic int k; k = 3; $strobe("b %0d", k); k = 4; #1;
  begin automatic int j; j = 8; $strobe("b %0d", j); end
  #1 $finish;
 end
endmodule
"#,
        &["b 4", "b 8"],
    );
}

#[test]
fn percent_m_and_time_stay() {
    // iverilog 13.0 `top.AA` ; verilator 5.054 prints `top`.
    prints(
        r#"module top;
 task automatic AA(input int k); $strobe("%m at %0t", $time); #(k); endtask
 initial begin AA(5); #1 $finish; end
endmodule
"#,
        &["top.AA at 0"],
    );
}

#[test]
fn display_and_write_of_the_same_variables_stay() {
    prints(
        r#"module top;
 task automatic AA(input int k);
  int v; int a[];
  v = k * 2; a = new[1]; a[0] = k;
  $display("d %0d %0d", v, a[0]);
  $write("w %0d\n", v);
  #1;
  $display("d %0d", v);
 endtask
 initial begin AA(3); #1 $finish; end
endmodule
"#,
        &["d 6 3", "w 6", "d 6"],
    );
}

#[test]
fn a_task_without_variables_before_or_after_the_task_with_the_strobe_changes_nothing() {
    // Two routines may share one `base_net` when one has no slot : the refused one is found by
    // its own frame whichever of the two is declared first.
    refused(
        r#"module top;
 task automatic BB; #1; endtask
 task automatic AA(input int k); $strobe("s %0d", k); #1; endtask
 initial begin BB; AA(5); #1 $finish; end
endmodule
"#,
        &[("\"s %0d\", |k", "$strobe", "k")],
    );
    refused(
        r#"module top;
 task automatic AA(input int k); $strobe("s %0d", k); #1; endtask
 task automatic BB; #1; endtask
 initial begin BB; AA(5); #1 $finish; end
endmodule
"#,
        &[("\"s %0d\", |k", "$strobe", "k")],
    );
}
