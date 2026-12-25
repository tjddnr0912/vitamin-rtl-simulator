//! A `force` or procedural `assign` in an automatic task whose right side reads one of the
//! task's own dynamic arrays and anything outside the call is an error (IEEE 1800-2017
//! 13.3.2, ieee1800-2017.txt:14424-14430: a variable of an automatic task "shall not be
//! referenced by procedural continuous assignments or procedural force statements").
//!
//! The right side is evaluated again when something it reads changes. The task may wait then,
//! and a waiting task's dynamic arrays are put away: `force x = a[0] + g` gave 0 for 6.
//! iverilog 13.0 refuses the same programs. The running programs' values are the ones vita
//! printed before the check ; a test says where a simulator prints them too.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// `(success, stdout lines, stderr)` of `src` on one back end.
fn run(src: &str, backend: &str) -> (bool, Vec<String>, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_fa_{}_{n}", std::process::id()));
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

/// The program around one statement `stmt` (it writes `x`) of an automatic task.
fn program(stmt: &str) -> String {
    format!(
        r#"module top; int g = 1; int x; int m[4];
 function automatic int f(input int v); return v + 1; endfunction
 function automatic int h(input int d[]); return d[0]; endfunction
 task automatic w1(); #1; endtask
 task automatic t(input int k); int a[]; byte b[]; string s[2]; int v;
  a = new[2]; a[0] = k; a[1] = 3; b = new[3]; b[0] = 2; v = 4;
  {stmt}
  w1(); g = 2; w1(); $display("x %0d", x);
 endtask
 initial begin for (int i = 0; i < 4; i++) m[i] = 10 * i; t(1); $finish; end
endmodule
"#
    )
}

/// The statement is refused with one error, on its right side `rhs`, which names `var`.
fn refused(kind: &str, rhs: &str, var: &str) {
    let stmt = format!("{kind} x = {rhs};");
    let src = program(&stmt);
    let col = 3 + format!("{kind} x = ").len();
    let (ok, _, err) = run(&src, "native");
    assert!(!ok, "{stmt}: accepted");
    let errs: Vec<&str> = err.lines().filter(|l| l.contains("error[")).collect();
    assert_eq!(errs.len(), 1, "{stmt}:\n{err}");
    for part in [
        format!("t.sv:7:{col}: error[VITA-E3009]"),
        format!("`{kind}` reads `{var}`, a dynamic array of an automatic task:"),
        "IEEE 1800-2017 13.3.2".to_string(),
        "Copy what is needed into a module variable first".to_string(),
    ] {
        assert!(errs[0].contains(&part), "{stmt}: missing `{part}`:\n{err}");
    }
}

/// The statement runs and the task prints `x <want>` on the three back ends.
fn prints(stmt: &str, want: i32) {
    for backend in ["native", "interp", "vm"] {
        let (ok, got, err) = run(&program(stmt), backend);
        assert!(ok && !err.contains("error["), "{backend} {stmt}:\n{err}");
        assert_eq!(got, [format!("x {want}")], "{backend} {stmt}");
    }
}

#[test]
fn an_element_and_a_module_variable() {
    refused("force", "a[0] + g", "a");
    refused("assign", "a[0] + g", "a");
}

#[test]
fn a_byte_array() {
    refused("force", "g + b[0]", "b");
}

#[test]
fn the_size_and_a_module_variable() {
    refused("force", "a.size() + g", "a");
    refused("assign", "g + a.size()", "a");
}

/// The array is the index of a module array, or the module variable is the array's index.
#[test]
fn in_an_index() {
    refused("force", "m[a[1]]", "a");
    refused("assign", "a[g]", "a");
}

#[test]
fn in_an_arm_of_a_conditional() {
    refused("force", "g == 7 ? a[0] : k", "a");
}

/// What a called function reads is not looked into: a call is something outside the frame.
#[test]
fn beside_a_function_call() {
    refused("force", "f(a[0])", "a");
    refused("assign", "a[0] + f(k)", "a");
}

/// The engine evaluates a force again at every change when the right side holds one of six
/// system functions (`walk_force_reads`): beside one of them the frame's array is refused too.
const SIX: [&str; 6] = [
    "$time & 0",
    "$stime & 0",
    "int'($realtime) * 0",
    "$random & 0",
    "$urandom & 0",
    "$urandom_range(0, 0)",
];

#[test]
fn beside_one_of_the_six_system_functions() {
    for f in SIX {
        refused("force", &format!("a[0] + ({f})"), "a");
        refused("assign", &format!("a[0] + ({f})"), "a");
    }
}

/// The same six beside a module variable alone: no array of the frame, the statement runs
/// and follows `g`.
#[test]
fn the_six_beside_a_module_variable_alone() {
    for f in SIX {
        prints(&format!("force x = g + ({f});"), 2);
        prints(&format!("assign x = g + ({f});"), 2);
    }
}

/// A `force` whose right side reads the call's own variables alone is not evaluated again.
#[test]
fn the_frame_alone_stays() {
    prints("force x = a[0];", 1);
    prints("force x = a.size() + v;", 6);
    prints("force x = b[0];", 2);
}

/// An `assign` is started again when a `force` on its target is released (`k_release`), so
/// the frame's array alone is refused too.
#[test]
fn an_assign_of_the_frame_alone() {
    refused("assign", "a[1] + k", "a");
    refused("assign", "b[0]", "b");
    refused("assign", "a.size() + 5", "a");
    refused("assign", "a[0]", "a");
}

/// The assign waits in a callee while another process forces and releases its target: seen at
/// the release (7 on iverilog 13.0 and the released build). A `force` of the same right side
/// is not started again by the release: `x` keeps the 9 until it is written. verilator 5.054
/// and vita print it ; iverilog 13.0 refuses a `force` of an array element.
#[test]
fn a_release_starts_an_assign_again() {
    let prog = |stmt: &str| {
        format!(
            r#"module top; int x;
 task automatic w1(input int n); #(n); endtask
 task automatic t(input int k); int a[]; a = new[2]; a[0] = k; {stmt} w1(4); $display("t %0d", x); endtask
 initial t(4); initial begin #1 force x = 9; #1 $display("f %0d", x); release x; #1 $display("r %0d", x); end
endmodule
"#
        )
    };
    for rhs in ["a.size() + 5", "a[0]"] {
        let (ok, _, err) = run(&prog(&format!("assign x = {rhs};")), "native");
        assert!(!ok, "assign x = {rhs}: accepted");
        assert_eq!(err.matches("error[VITA-E3009]").count(), 1, "{rhs}:\n{err}");
        assert!(err.contains("`assign` reads `a`, a dynamic array of an automatic task"));
        assert!(err.contains("a `force` on the target is released"));
        for backend in ["native", "interp", "vm"] {
            let (ok, got, err) = run(&prog(&format!("force x = {rhs};")), backend);
            assert!(ok && !err.contains("error["), "{backend} {rhs}:\n{err}");
            assert_eq!(got, ["f 9", "r 9", "t 9"], "{backend} {rhs}");
        }
    }
}

/// A scalar of the task, a module variable, `release` and `deassign`.
#[test]
fn other_statements_stay() {
    prints("force x = v;", 4);
    prints("assign x = k;", 1);
    prints("force x = g + 5;", 7);
    prints("assign x = m[g];", 20);
    prints("force x = a[0]; release x; x = 9;", 9);
    prints("assign x = k; deassign x; x = 8;", 8);
}

/// The way out the message names. iverilog 13.0 and verilator 5.054 print it too.
#[test]
fn a_copy_in_a_module_variable() {
    prints("m[3] = a[0]; force x = m[3] + g;", 3);
}

/// A static task and a module process read a module array, which is there for the whole run: the
/// right side is evaluated again when `g` changes, and both statements follow it. (vita refuses
/// `a = new[2]` in a static task's own array, so the array is the module's.) verilator 5.054
/// prints the same ; iverilog 13.0 does not evaluate a `force` with an array element again
/// (`x 5`, `y 4`).
#[test]
fn a_static_task_and_a_module_process_stay() {
    let src = r#"module top; int g = 1; int x, y; int d[];
 task t(input int k); force x = d[0] + g + k; #1; g = 5; #1; $display("x %0d", x); endtask
 initial begin d = new[1]; d[0] = 3; force y = d[0] + g; t(1); $display("y %0d", y); $finish; end
endmodule
"#;
    for backend in ["native", "interp", "vm"] {
        let (ok, got, err) = run(src, backend);
        assert!(ok && !err.contains("error["), "{backend}:\n{err}");
        assert_eq!(got, ["x 9", "y 8"], "{backend}");
    }
}
