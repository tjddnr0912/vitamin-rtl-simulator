//! Two spellings the parser refused with E2002:
//!
//! * `q = {};`, the empty unpacked array concatenation (IEEE 1800-2017 7.10.4, 10.10,
//!   A.8.1), which empties a queue or a dynamic array. It takes the node of `'{}`, so
//!   every program that runs here is run in both spellings.
//! * `foreach (p::A[k])`, a package-scoped array (12.7.3, A.6.8
//!   `ps_or_hierarchical_array_identifier`).
//!
//! Every program that runs is run on all three back ends. Oracle: Verilator 5.052
//! `--binary --timing` prints the same lines for each of them, except the `{}` actual,
//! which it does not support and Icarus 13.0 runs. Icarus agrees on the queue programs it
//! takes and has no package scope in `foreach`.

use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn vita(src: &str, backend: &str) -> Output {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_emptycat_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend])
        .arg(&path)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    out
}

fn prints(src: &str, want: &str) {
    for backend in ["native", "interp", "vm"] {
        let out = vita(src, backend);
        assert!(
            out.status.success(),
            "expected exit 0 on {backend} for\n{src}\ngot:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        let got: Vec<&str> = stdout
            .lines()
            .filter(|l| !l.starts_with("simulation ended"))
            .collect();
        let want: Vec<&str> = want.lines().collect();
        assert_eq!(got, want, "backend {backend} for\n{src}");
    }
}

/// `src` spells the empty value `{}`; run it so and with `'{}`.
fn both_empties(src: &str, want: &str) {
    prints(src, want);
    prints(&src.replace("{}", "'{}"), want);
}

fn refused(src: &str, needle: &str) {
    let out = vita(src, "native");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "for\n{src}\ngot:\n{err}");
    assert!(err.contains(needle), "no `{needle}` for\n{src}\nin:\n{err}");
}

#[test]
fn an_empty_concatenation_empties_a_queue_and_a_dynamic_array() {
    both_empties(
        "module top; int q[$] = {1, 2}; int d[]; initial begin q = {}; \
         $display(\"%0d\", q.size()); q.push_back(4); d = new[2]; d = {}; \
         $display(\"%0d %0d\", q.size(), d.size()); end endmodule",
        "0\n1 0\n",
    );
    // The braces may hold white space and a comment.
    prints(
        "module top; int q[$:3] = {1}; logic [199:0] w[$];\n\
         initial begin q = { /* none */ }; w.push_back(1); w = {\n}; \
         $display(\"%0d %0d\", q.size(), w.size()); end endmodule",
        "0 0\n",
    );
}

#[test]
fn an_empty_concatenation_by_element_type_and_place() {
    // string and real elements, and an unpacked struct
    both_empties(
        "module top; string q[$]; real r[]; initial begin q.push_back(\"a\"); q = {}; \
         $display(\"%0d\", q.size()); q.push_back(\"b\"); $display(\"%s\", q[0]); \
         r = new[2]; r = {}; $display(\"%0d\", r.size()); end endmodule",
        "0\nb\n0\n",
    );
    both_empties(
        "module top; typedef struct {int a; int b;} t; t q[$]; t v; initial begin \
         v.a = 1; v.b = 2; q.push_back(v); q = {}; $display(\"%0d\", q.size()); \
         q.push_back(v); $display(\"%0d %0d\", q.size(), q[0].b); end endmodule",
        "0\n1 2\n",
    );
    // a declaration, a typedef, a static task, a dynamic local of a function
    both_empties(
        "module top; typedef int q_t[$]; q_t t = {}; int q[$] = {}; int d[] = {}; \
         string s[$] = {}; task clear(); q = {}; endtask \
         function automatic int f(); int l[]; l = new[3]; l = {}; return l.size(); \
         endfunction initial begin $display(\"%0d %0d %0d %0d\", t.size(), q.size(), \
         d.size(), s.size()); q.push_back(1); clear(); $display(\"%0d %0d\", q.size(), \
         f()); end endmodule",
        "0 0 0 0\n0 0\n",
    );
    // a block-local is emptied on each entry; a generate block; an edge process
    both_empties(
        "module top; logic c = 0; int e[$] = '{1}; always @(posedge c) e = {}; \
         initial for (int i = 0; i < 2; i++) begin automatic int q[$] = {}; \
         q.push_back(i); $display(\"%0d\", q.size()); end \
         if (1) begin : g int q[$] = {}; initial begin #1 q.push_back(1); q = {}; \
         $display(\"%0d\", q.size()); c = 1; #1 $display(\"%0d\", e.size()); end end \
         endmodule",
        "1\n1\n0\n0\n",
    );
}

/// Icarus 13.0 prints 0; Verilator 5.052 does not support it.
#[test]
fn an_empty_concatenation_is_an_actual_of_a_dynamic_array_formal() {
    both_empties(
        "module top; function automatic int f(input int d[]); return d.size(); \
         endfunction initial $display(\"%0d\", f({})); endmodule",
        "0\n",
    );
}

/// It has no width, so it is no operand and no value of anything but a queue or a
/// dynamic array.
#[test]
fn an_empty_concatenation_is_refused_everywhere_else() {
    const EMPTY: &str = "an empty `{}` or `'{}` is supported only as";
    let decls = "int x; string s; logic [15:0] v; int q[$]; int m[int]; real r;";
    for body in [
        "x = {};",
        "s = {};",
        "r = {};",
        "m = {};",
        "v = {8'h1, {}};",
        "q = {1, {}};",
        "q.push_back({});",
        "x += {};",
        "v[3:0] = {};",
        "if ({}) x = 1;",
        "if (s == {}) x = 1;",
        "$display(\"%0d\", {});",
        "x = $bits({});",
        "x = x ? {} : 1;",
        "q <= {};",
    ] {
        refused(
            &format!("module top; {decls} initial begin {body} end endmodule"),
            EMPTY,
        );
    }
    refused("module top; wire [3:0] w; assign w = {}; endmodule", EMPTY);
    refused(
        "module top; localparam int P = {}; initial $display(\"%0d\", P); endmodule",
        "is not a constant",
    );
    refused(
        "module top; int a[2]; initial a = {}; endmodule",
        "assignment pattern has 0 element(s)",
    );
    refused(
        "module top; typedef struct packed {logic a; logic b;} t; t v; initial v = {}; endmodule",
        "VITA-E2002",
    );
    refused("module top; int x; initial {} = x; endmodule", "VITA-E2002");
    refused(
        "module top; logic [7:0] v; initial v = {2{}}; endmodule",
        "VITA-E2002",
    );
}

/// A range bound and a dimension have no type to give a pattern, so neither spelling of the
/// empty one is a bound (it was silently one bit, or 32 elements).
#[test]
fn an_empty_concatenation_is_no_range_bound() {
    for item in [
        "logic [{}:0] z;",
        "logic [3:{}] z;",
        "wire [{} + 1:0] z;",
        "int z [{}];",
        "int z [0:{}];",
        "int z [{}][2];",
        "typedef logic [{}:0] t; t z;",
        "typedef enum logic [{}:0] {A, B} t; t z;",
        "parameter [{}:0] P = 5;",
        "function [{}:0] f(input a); f = 5; endfunction initial $display(\"%0d\", f(0));",
        "task automatic t(input logic [{}:0] k); $display(\"%b\", k); endtask initial t(3);",
    ] {
        for spelling in ["{}", "'{}", "'{1}"] {
            refused(
                &format!("module top; {} endmodule", item.replace("{}", spelling)),
                "an empty `{}` is not allowed in a constant range bound",
            );
        }
    }
    refused(
        "module sub(input [{}:0] a); initial #1 $display(\"%b\", a); endmodule \
         module top; sub u(4'd9); endmodule",
        "an empty `{}` is not allowed in a constant range bound",
    );
}

#[test]
fn foreach_walks_a_package_scoped_array() {
    prints(
        "package p; int A [0:2] = '{4,5,6}; endpackage\n\
         module top; int s; initial begin #1 s = 0; foreach (p::A[k]) s = s + p::A[k]; \
         $display(\"%0d\", s); end endmodule",
        "15\n",
    );
    // the declared bounds and direction
    prints(
        "package p; int A [3:1] = '{4,5,6}; int B [-1:1] = '{7,8,9}; endpackage\n\
         module top; initial begin #1; foreach (p::A[k]) $display(\"%0d %0d\", k, p::A[k]); \
         foreach (p::B[k]) $display(\"%0d %0d\", k, p::B[k]); end endmodule",
        "3 4\n2 5\n1 6\n-1 7\n0 8\n1 9\n",
    );
    // several dimensions, `continue`, `break`, a constant array
    prints(
        "package p; int A [2][3] = '{'{1,2,3},'{4,5,6}}; \
         localparam int B [3] = '{7,8,9}; endpackage\n\
         module top; initial begin #1; foreach (p::A[i,j]) begin if (j == 1) continue; \
         $display(\"%0d%0d=%0d\", i, j, p::A[i][j]); end \
         foreach (p::B[k]) begin if (k == 2) break; $display(\"%0d\", p::B[k]); end \
         end endmodule",
        "00=1\n02=3\n10=4\n12=6\n7\n8\n",
    );
}

/// The array is the package's, whatever the loop's scope calls by its name, and two
/// packages may hold one name each.
#[test]
fn foreach_over_a_package_scoped_array_ignores_a_local_of_that_name() {
    prints(
        "package p; int A [3] = '{4,5,6}; endpackage\n\
         package r; int A [2] = '{1,2}; endpackage\n\
         module top; int A [1] = '{9}; int k = 7; initial begin #1; \
         foreach (p::A[k]) foreach (r::A[j]) $display(\"%0d\", p::A[k] * r::A[j]); \
         foreach (A[k]) $display(\"%0d\", A[k]); $display(\"k=%0d\", k); end endmodule",
        "4\n8\n5\n10\n6\n12\n9\nk=7\n",
    );
    // `q` here is a queue of records, which `foreach (q[k])` walks by its first field
    prints(
        "package p; typedef struct {int a; int b;} t; int q [3] = '{1,2,3}; endpackage\n\
         module top; p::t q[$]; p::t v; initial begin #1; v.a = 1; v.b = 2; q.push_back(v); \
         foreach (p::q[k]) $display(\"%0d\", p::q[k]); \
         foreach (q[k]) $display(\"%0d\", q[k].b); end endmodule",
        "1\n2\n3\n2\n",
    );
}

#[test]
fn foreach_over_a_package_scoped_array_by_place() {
    prints(
        "package p; int A [3] = '{4,5,6}; endpackage\n\
         module top; int s; logic [2:0] e = 1; \
         always_comb begin s = 0; foreach (p::A[k]) if (e[k]) s += p::A[k]; end \
         function automatic int f(); int t; t = 0; foreach (p::A[k]) t += p::A[k]; return t; \
         endfunction \
         function int g(); int t; t = 0; foreach (p::A[k]) t += k; return t; endfunction \
         class C; int s; function void go(); foreach (p::A[k]) s += p::A[k]; endfunction \
         endclass C c; \
         task automatic w(input int n); foreach (p::A[k]) begin #1; \
         $display(\"%0d %0d %0d\", n, k, p::A[k]); end endtask \
         initial begin #1 $display(\"%0d\", s); e = 7; #1 $display(\"%0d\", s); \
         $display(\"%0d %0d\", f(), g()); c = new; c.go(); $display(\"%0d\", c.s); \
         fork w(1); w(2); join end endmodule",
        "4\n15\n15 3\n15\n1 0 4\n2 0 4\n1 1 5\n2 1 5\n1 2 6\n2 2 6\n",
    );
}

#[test]
fn foreach_over_what_is_no_package_array_is_refused_once() {
    for (decl, target) in [
        ("int A [3];", "p::Z"),
        ("int A [3];", "zz::A"),
        ("int x = 5;", "p::x"),
        ("logic [3:0] x = 5;", "p::x"),
        ("parameter int C = 5;", "p::C"),
    ] {
        let src = format!(
            "package p; {decl} endpackage\n\
             module top; initial foreach ({target}[k]) $display(\"%0d\", k); endmodule"
        );
        refused(
            &src,
            "to be a fixed-size unpacked array declared in package",
        );
        refused(&src, "errors=1 ");
    }
    refused(
        "package p; int A [2]; endpackage\n\
         module top; initial foreach (p::A[i,j]) $display(\"%0d\", j); endmodule",
        "exceeds the array's unpacked dimensions",
    );
}

/// In the body of a loop over `k`, the user's own `p::e.next(k)` (the enum method, 6.19.5.3)
/// is no step of the walk, though it has the index as its argument. Icarus 13.0 runs the first
/// program and prints 0, 1 ; vita has no enum method on a package-scoped variable, so it says
/// so and does not drop the statement. An array has no such method at all.
#[test]
fn a_method_of_a_package_variable_in_a_foreach_body_is_no_step_of_the_loop() {
    for (body, needle) in [
        ("r = p::e.next(k);", "a chained method call"),
        ("r = p::e.first(k);", "a chained method call"),
        ("x = p::A.next(k);", "a whole unpacked array has no value"),
        ("x = p::A.first(k);", "a whole unpacked array has no value"),
    ] {
        for (decl, over) in [("int a [2];", "a[k]"), ("int a [2][2];", "a[k,j]")] {
            refused(
                &format!(
                    "package p; typedef enum {{N, O, P}} e_t; e_t e = N; int A [2]; endpackage\n\
                     module top; {decl} p::e_t r; int x; initial foreach ({over}) begin {body} \
                     $display(\"%0d %0d\", r, x); end endmodule"
                ),
                needle,
            );
        }
        refused(
            &format!(
                "package p; typedef enum {{N, O, P}} e_t; e_t e = N; int A [2]; endpackage\n\
                 module top; p::e_t r; int x; initial foreach (p::A[k]) begin {body} \
                 $display(\"%0d %0d\", r, x); end endmodule"
            ),
            needle,
        );
    }
}
