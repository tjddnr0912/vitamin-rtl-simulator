//! A locator method's `with` condition (IEEE 1800-2017 7.12.1) that names a
//! variable of the enclosing scope: `r = q.find() with (item > lim);`.
//!
//! The condition is evaluated once per element, so `lim` must be read where the
//! process wrote it. On the native back end it was read from the engine's own
//! store, which that back end never writes: a module variable read as 0 and the
//! locator returned every element. Frame variables, class members and constants
//! were right, which is why the neighbours of the module-variable cases below are
//! pinned too.
//!
//! Every program runs on all three back ends and must print the same bytes.
//! Oracle: Verilator 5 `--binary --timing` prints the same lines for every program
//! here, except the one line where the bound is `4'bx` (Verilator is two-state and
//! reads it as 0; 11.4.4: a relational operator with an x operand is x, so no element
//! matches, which is what is pinned). Icarus 13 has no `with` clause.

use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run(src: &str, backend: &str) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_locvar_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend])
        .arg(&path)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    assert!(
        out.status.success(),
        "expected exit 0 on {backend}, got:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut text = String::new();
    for l in String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.starts_with("simulation ended"))
    {
        text.push_str(l);
        text.push('\n');
    }
    text
}

fn on_all_backends(src: &str, want: &str) {
    for backend in ["native", "interp", "vm"] {
        assert_eq!(run(src, backend), want, "backend {backend}");
    }
}

/// {5,12,7,30,12,3} against `lim = 10`: elements 12, 30, 12 at positions 1, 3, 4.
const SHOW: &str = "foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());";

fn six(decl: &str, fill: &str, method: &str, tail: &str) -> String {
    format!(
        "module top; {decl} int r[$]; int lim;\n\
         initial begin {fill} lim = 10; r = src.{method}() with (item > lim); {SHOW} {tail} end\n\
         endmodule\n"
    )
}

#[test]
fn every_find_form_reads_a_module_variable_on_a_queue() {
    let fill = "src = '{5,12,7,30,12,3};";
    for (m, want) in [
        ("find", "12 30 12 |3\n"),
        ("find_index", "1 3 4 |3\n"),
        ("find_first", "12 |1\n"),
        ("find_last", "12 |1\n"),
        ("find_first_index", "1 |1\n"),
        ("find_last_index", "4 |1\n"),
    ] {
        on_all_backends(&six("int src[$];", fill, m, ""), want);
    }
}

#[test]
fn a_dynamic_array_receiver_reads_a_module_variable() {
    let fill = "src = new[6]; src = '{5,12,7,30,12,3};";
    on_all_backends(&six("int src[];", fill, "find", ""), "12 30 12 |3\n");
    on_all_backends(&six("int src[];", fill, "find_index", ""), "1 3 4 |3\n");
}

#[test]
fn an_associative_receiver_reads_a_module_variable() {
    let fill = "src[3] = 5; src[9] = 12; src[12] = 7; src[20] = 30;";
    on_all_backends(&six("int src[int];", fill, "find", ""), "12 30 |2\n");
    on_all_backends(&six("int src[int];", fill, "find_last", ""), "30 |1\n");
}

#[test]
fn a_changed_variable_is_read_again_at_the_next_call() {
    let src = "module top; int src[$] = '{5,12,7,30,12,3}; int r[$]; int lim = 6;\n\
         initial begin\n\
           r = src.find() with (item > lim); $display(\"%0d\", r.size());\n\
           lim = 20; r = src.find() with (item > lim); $display(\"%0d\", r.size());\n\
           lim = 40; r = src.find() with (item > lim); $display(\"%0d\", r.size());\n\
         end endmodule\n";
    on_all_backends(src, "4\n1\n0\n");
}

#[test]
fn the_condition_may_use_the_variable_in_any_position() {
    let src = "module top; int src[$] = '{5,12,7,30,12,3}; int r[$]; int lim = 10;\n\
         initial begin\n\
           r = src.find_index() with (item == lim + 2); $display(\"%0d\", r.size());\n\
           r = src.find() with (item > lim && item < lim * 2); $display(\"%0d\", r.size());\n\
           r = src.find_first_index() with (lim < item); $display(\"%0d\", r[0]);\n\
         end endmodule\n";
    on_all_backends(src, "2\n2\n1\n");
}

#[test]
fn signed_narrow_four_state_and_string_variables() {
    // A negative signed bound, a 4-bit 4-state bound (an x bound makes the test x:
    // no match), and a string bound.
    let src = "module top;\n\
           shortint s[$] = '{5,-12,7,-30,12,3}; shortint r[$]; shortint ls = -10;\n\
           logic [3:0] n[$] = '{1,4'bx,5,4'bz,7}; logic [3:0] r4[$]; logic [3:0] lx = 4'bx; logic [3:0] l4 = 4;\n\
           string t[$] = '{\"ab\",\"cd\",\"ab\"}; string rs[$]; string nm = \"ab\";\n\
         initial begin\n\
           r = s.find() with (item > ls); $display(\"%0d\", r.size());\n\
           r4 = n.find() with (item > lx); $display(\"%0d\", r4.size());\n\
           r4 = n.find() with (item > l4); $display(\"%0d\", r4.size());\n\
           rs = t.find() with (item == nm); $display(\"%0d\", rs.size());\n\
         end endmodule\n";
    on_all_backends(src, "4\n0\n2\n2\n");
}

#[test]
fn frame_variables_and_package_variables_read_the_same() {
    // Statement calls: the routine's own `lim` (an argument, or a local of a
    // static function / task), against a package variable. A class method's
    // queue is refused by elaboration, so no class case exists.
    let src = "package P; int plim = 10; endpackage\n\
         module top;\n\
           int src[$] = '{5,12,7,30,12,3}; int r[$]; int lim = 10;\n\
           function automatic void fa(int lim); r = src.find() with (item > lim); endfunction\n\
           function void fs(); int lim; lim = 10; r = src.find() with (item > lim); endfunction\n\
           task ta(); int lim; lim = 10; r = src.find() with (item > lim); endtask\n\
         initial begin\n\
           fa(10); $display(\"auto %0d\", r.size()); r.delete();\n\
           fs(); $display(\"static %0d\", r.size()); r.delete();\n\
           ta(); $display(\"task %0d\", r.size());\n\
           r = src.find() with (item > P::plim); $display(\"pkg %0d\", r.size());\n\
         end endmodule\n";
    on_all_backends(src, "auto 3\nstatic 3\ntask 3\npkg 3\n");
}

#[test]
fn a_generate_block_variable_and_a_struct_member() {
    let src = "module top;\n\
           typedef struct { int lim; } cfg_t; cfg_t cfg;\n\
           int src[$] = '{5,12,7,30,12,3}; int r[$];\n\
           for (genvar g = 0; g < 2; g++) begin : G\n\
             int lim; initial begin lim = 4 + g * 6; r = src.find() with (item > lim); $display(\"g%0d %0d\", g, r.size()); end\n\
           end\n\
           initial begin #1 cfg.lim = 10; r = src.find() with (item > cfg.lim); $display(\"s %0d\", r.size()); end\n\
         endmodule\n";
    on_all_backends(src, "g0 5\ng1 3\ns 3\n");
}

#[test]
fn reductions_with_a_clause_read_the_variable_too() {
    let src = "module top; int src[$] = '{5,12,7,30,12,3}; int lim = 10; int s;\n\
         initial begin\n\
           s = src.sum() with (item > lim ? item : 0); $display(\"%0d\", s);\n\
           s = src.product() with (item > lim ? 2 : 1); $display(\"%0d\", s);\n\
           s = src.or() with (item > lim ? 1 : 0); $display(\"%0d\", s);\n\
         end endmodule\n";
    on_all_backends(src, "54\n8\n1\n");
}
