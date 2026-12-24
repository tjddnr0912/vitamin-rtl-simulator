//! A variable that a `fork` block of an automatic task declares takes its initial value where
//! control enters the fork.
//!
//! IEEE 1800-2017 9.3.2: each entry into the fork's scope initializes its variables, before the
//! fork starts a process. It read 0 in every process of the fork.
//!
//! `want` is what verilator 5.054 prints, and iverilog 13.0 where it runs the program.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Runs a module `top` with `items` on the three back ends ; `warned`: is W3056 printed?
fn check(what: &str, items: &str, want: &[&str], warned: bool) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_fls_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), format!("module top;\n{items}\nendmodule\n")).unwrap();
    for backend in ["native", "interp", "vm"] {
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .args(["--backend", backend, "t.sv"])
            .current_dir(&d)
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(out.status.success(), "{what}, {backend}: {err}");
        assert_eq!(err.contains("W3056"), warned, "{what}, {backend}: {err}");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let got: Vec<&str> = (text.lines())
            .filter(|l| !l.starts_with("simulation ") && !l.starts_with("errors="))
            .collect();
        assert_eq!(got, want, "{what}, {backend}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn each_kind_of_fork_starts_its_variables() {
    for join in ["join", "join_any", "join_none"] {
        check(
            join,
            &format!(
                " task automatic t(input int k);
  fork automatic int a = k, b = a * 2; string s = \"ab\";
   begin #1 $display(\"%0d %0d %s\", a, b, s); end
  {join} #3;
 endtask
 initial begin t(3); t(4); end"
            ),
            &["3 6 ab", "4 8 ab"],
            false,
        );
    }
}

#[test]
fn each_entry_of_a_loop_starts_them_anew() {
    check(
        "join: the process of the entry before has written the variable",
        " task automatic t(input int k);
  for (int i = 0; i < 3; i++)
   fork automatic int n = k + i; begin n += 10; #1 $display(\"%0d\", n); end join
 endtask
 initial t(3);",
        &["13", "14", "15"],
        false,
    );
}

#[test]
fn a_running_process_keeps_what_it_wrote() {
    check(
        "the fork is entered again between the process's write and its read",
        " task automatic t(input int k);
  for (int i = 0; i < 3; i++) begin
   fork automatic int n = 8; begin #2 n = k; #2 $display(\"%0d\", n); end join_none
   #3;
  end
  #5;
 endtask
 initial t(5);",
        &["5", "5", "5"],
        true,
    );
}

/// All scopes of a task that declare one name share one variable.
#[test]
fn a_name_that_another_scope_declares_is_not_started() {
    check(
        "a block of a running process",
        " task automatic t(input int k);
  fork begin automatic int a = k; #4 $display(\"%0d\", a); end join_none
  #2;
  fork automatic int a = 7; begin #1 $display(\"two\"); end join_none
  #6;
 endtask
 initial t(5);",
        &["two", "5"],
        true,
    );
    check(
        "two forks",
        " task automatic t(input int k);
  fork automatic int n = 0; begin n = k; #4 $display(\"%0d\", n); end join_none
  #1;
  fork automatic int n = 7; begin #1 $display(\"two\"); end join_none
  #5;
 endtask
 initial t(5);",
        &["two", "5"],
        true,
    );
}

#[test]
fn a_formal_or_a_task_variable_of_the_name_is_another_variable() {
    check(
        "an output formal",
        " int z;
 task automatic t(input int k, output int a);
  fork automatic int a = 7; begin #1 a = a + k; $display(\"%0d %0d\", k, a); end join
 endtask
 initial begin t(5, z); $display(\"z %0d\", z); end",
        &["5 12", "z 0"],
        false,
    );
    check(
        "a variable of the task's own",
        " task automatic t(input int k);
  int a;
  fork automatic int a = 7; begin #1 $display(\"%0d %0d\", k, a); end join
 endtask
 initial t(5);",
        &["5 7"],
        false,
    );
}

#[test]
fn the_name_is_looked_up_in_the_task_that_runs() {
    check(
        "two activations at once, and an initial value that calls",
        " function automatic int dbl(input int x); return x * 2; endfunction
 task automatic t(input int k);
  #1; fork automatic int a = dbl(k); begin #3 $display(\"%0d %0t\", a, $time); end join
 endtask
 initial t(5);
 initial #1 t(6);",
        &["10 4", "12 5"],
        false,
    );
}

#[test]
fn what_is_not_started_says_so() {
    check(
        "a variable without an initial value in a loop",
        " task automatic t(input int k);
  for (int i = 0; i < 2; i++)
   fork int b; automatic int a = k + i; begin b = a; #1 $display(\"%0d\", b); end join
 endtask
 initial t(3);",
        &["3", "4"],
        true,
    );
    check(
        "an unpacked array",
        " task automatic t(input int k);
  fork automatic int m[2] = '{0, 0}; begin m[1] += k; #1 $display(\"%0d %0d\", m[0], m[1]); end join
 endtask
 initial t(3);",
        &["0 3"],
        true,
    );
}
