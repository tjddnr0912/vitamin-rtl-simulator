//! A task that calls a task which waits, whatever the two are called.
//!
//! Bodies are lowered in name order. A call to a task whose name sorts after its caller's
//! was emitted while the callee's entry block was still the reservation's 0, so the
//! classification of the tasks that wait missed the call: the caller ran on the
//! synchronous executor and stopped at the callee's first `#`/`@`/`wait`.
//! `task automatic v(input int k); w(k); endtask` did nothing, at exit 0, while the same
//! program with `w` renamed to `a` ran.
//!
//! Every program here is run on the three back ends and, one-shot against staged, with
//! both orders of the names. ORACLE: Icarus 13.0 and Verilator 5.054 print each expected
//! text.
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn tool(bin: &str, dir: &Path, args: &[&str]) -> String {
    let out = Command::new(bin)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run");
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
        .collect::<Vec<_>>()
        .join("|")
}

/// `src` names the caller `X` and the callee `Y`: both orders of the names must print `want`.
fn both_orders(src: &str, want: &str) {
    for (x, y) in [("v", "w"), ("w", "v")] {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vita_twco_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let text = src.replace('X', x).replace('Y', y);
        std::fs::write(d.join("t.sv"), format!("`timescale 1ns/1ns\n{text}\n")).unwrap();
        let vita = env!("CARGO_BIN_EXE_vita");
        for b in ["native", "vm", "interp"] {
            assert_eq!(
                tool(vita, &d, &["--backend", b, "t.sv"]),
                want,
                "{b}, {x} calls {y}: {text}"
            );
        }
        tool(vita, &d, &["vcmp", "t.sv", "-o", "t.vu"]);
        tool(vita, &d, &["velab", "t.vu", "-o", "t.velab"]);
        assert_eq!(
            tool(vita, &d, &["vrun", "t.velab"]),
            want,
            "staged, {x} calls {y}: {text}"
        );
        std::fs::remove_dir_all(&d).ok();
    }
}

const SHOW: &str = "task automatic Y(input int k); #1 $display(\"%0t k%0d\", $time, k); endtask";

#[test]
fn a_task_whose_whole_body_is_a_call_that_waits() {
    for body in ["X(5);", "begin X(5); end"] {
        both_orders(
            &format!(
                "module top; task automatic X(input int k); Y(k); endtask {SHOW} \
                 initial begin {body} $display(\"%0t end\", $time); end endmodule"
            ),
            "1 k5|1 end",
        );
    }
}

#[test]
fn a_neighbour_statement_that_cannot_wait_does_not_decide() {
    for (body, want) in [
        ("int c; c = k * 2; Y(c);", "1 k10|1 end"),
        ("int c; Y(k); c = k;", "1 k5|1 end"),
        ("if (k > 2) Y(k); else Y(1);", "1 k5|1 end"),
        ("case (k) 5: Y(50); default: Y(k); endcase", "1 k50|1 end"),
        (
            "for (int i = 0; i < 3; i++) Y(k + i);",
            "1 k5|2 k6|3 k7|3 end",
        ),
        ("begin : b int c; c = k + 1; Y(c); end", "1 k6|1 end"),
        ("if (k == 9) return; Y(k); Y(k + 1);", "1 k5|2 k6|2 end"),
    ] {
        both_orders(
            &format!(
                "module top; task automatic X(input int k); {body} endtask {SHOW} \
                 initial begin X(5); $display(\"%0t end\", $time); end endmodule"
            ),
            want,
        );
    }
}

#[test]
fn every_kind_of_wait_in_the_callee() {
    for (decl, wait, want) in [
        ("event e; initial #3 -> e;", "@e", "3 k5"),
        ("reg c = 0; initial #2 c = 1;", "@(posedge c)", "2 k5"),
        ("reg g = 0; initial #4 g = 1;", "wait (g)", "4 k5"),
        ("", "repeat (k) #1;", "5 k5"),
        ("", "fork #1; #2; join", "2 k5"),
    ] {
        both_orders(
            &format!(
                "module top; {decl} task automatic X(input int k); Y(k); endtask \
                 task automatic Y(input int k); {wait}; $display(\"%0t k%0d\", $time, k); endtask \
                 initial X(5); endmodule"
            ),
            want,
        );
    }
}

/// The output comes back after the callee's wait, through three levels in all six orders.
#[test]
fn three_levels_and_an_output() {
    for (a, b, c) in [
        ("p", "q", "r"),
        ("p", "r", "q"),
        ("q", "p", "r"),
        ("q", "r", "p"),
        ("r", "p", "q"),
        ("r", "q", "p"),
    ] {
        both_orders(
            &format!(
                "module top; task automatic {a}(input int k, output int o); {b}(k + 1, o); endtask \
                 task automatic {b}(input int k, output int o); int t; {c}(k + 1, t); o = t * 2; endtask \
                 task automatic {c}(input int k, output int o); #1 o = k; endtask \
                 int z; initial begin {a}(5, z); $display(\"%0t z%0d\", $time, z); end endmodule"
            ),
            "1 z14",
        );
    }
}

#[test]
fn recursion_and_two_tasks_that_call_each_other() {
    both_orders(
        &format!(
            "module top; task automatic X(input int k); if (k > 0) X(k - 1); else Y(9); endtask \
             {SHOW} initial X(3); endmodule"
        ),
        "1 k9",
    );
    both_orders(
        "module top; task automatic X(input int k); if (k > 0) Y(k - 1); endtask \
         task automatic Y(input int k); #1 if (k > 0) X(k - 1); endtask \
         initial begin X(6); $display(\"%0t end\", $time); end endmodule",
        "3 end",
    );
}

#[test]
fn activations_that_overlap() {
    both_orders(
        "module top; task automatic X(input int k); Y(k); endtask \
         task automatic Y(input int k); #(k) $display(\"%0t k%0d\", $time, k); endtask \
         initial fork X(3); X(1); X(2); join endmodule",
        "1 k1|2 k2|3 k3",
    );
}

#[test]
fn a_package_an_interface_a_program_an_instance_a_generate_block() {
    let pair = format!("task automatic X(input int k); Y(k); endtask {SHOW}");
    for src in [
        format!("package P; {pair} endpackage module top; import P::*; initial X(5); endmodule"),
        format!("{pair} module top; initial X(5); endmodule"),
        format!("interface I; {pair} endinterface module top; I i(); initial i.X(5); endmodule"),
        format!("program pr; {pair} initial X(5); endprogram module top; pr p(); endmodule"),
        format!("module m; {pair} endmodule module top; m u(); initial u.X(5); endmodule"),
        format!(
            "module top; generate if (1) begin : g {pair} initial X(5); end endgenerate endmodule"
        ),
        "module top; task automatic \\X+ (input int k); \\Y- (k); endtask \
         task automatic \\Y- (input int k); #1 $display(\"%0t k%0d\", $time, k); endtask \
         initial \\X+ (5); endmodule"
            .to_string(),
    ] {
        both_orders(&src, "1 k5");
    }
}

/// A callee that waits for nothing but writes a module net needs the same executor: the
/// missed call ended the run with F-RUN-FATAL.
#[test]
fn a_callee_that_writes_a_module_net() {
    both_orders(
        "module top; int g = 0; task automatic X(input int k); Y(k); endtask \
         task automatic Y(input int k); g = k; endtask \
         initial begin X(5); $display(\"g%0d\", g); end endmodule",
        "g5",
    );
}

/// A queue the caller declares and never uses does not refuse it, in either order: before,
/// `X` with a callee that sorts later ran, because the call was missed. One it does use is
/// refused in both ($size of a local queue printed 32 for an empty one).
#[test]
fn an_unsupported_array_local_counts_only_where_it_is_used() {
    let show = "task automatic Y(input int k); $display(\"k%0d\", k); endtask";
    for body in [
        "int q[$]; Y(k);",
        "real r[2]; Y(k);",
        "int h[int]; begin : b int q[$]; Y(k); end",
        "int q[$]; #0 Y(k);",
    ] {
        both_orders(
            &format!(
                "module top; task automatic X(input int k); {body} endtask {show} \
                 initial X(5); endmodule"
            ),
            "k5",
        );
    }
    // Any identifier of its name in the text is a use, an event's `iff` included (where the
    // task ran, that `iff` never let it go on).
    for body in [
        "int q[$]; Y($size(q));",
        "int q[$]; Y($size(\\q ));",
        "int q[$]; @(posedge c iff $size(q) == 0); Y(k);",
        "int q[$]; assert (k == 6) else Y($size(q));",
    ] {
        for (x, y) in [("v", "w"), ("w", "v")] {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let d = std::env::temp_dir().join(format!("vita_twcr_{}_{n}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            let text = format!(
                "module top; reg c = 0; task automatic X(input int k); {body} endtask {show} \
                 initial X(5); endmodule"
            );
            std::fs::write(d.join("t.sv"), text.replace('X', x).replace('Y', y)).unwrap();
            let out = Command::new(env!("CARGO_BIN_EXE_vita"))
                .arg("t.sv")
                .current_dir(&d)
                .output()
                .expect("run vita");
            let err = String::from_utf8_lossy(&out.stderr).into_owned();
            assert!(
                !out.status.success() && err.contains("unpacked ARRAY declared local"),
                "{x} calls {y}: {err}"
            );
            std::fs::remove_dir_all(&d).ok();
        }
    }
}

/// R10-77: `src` (caller `X`, callee `Y`) is refused as a task with an unsupported array
/// local, in both orders of the names.
fn refused_both_orders(src: &str) {
    for (x, y) in [("v", "w"), ("w", "v")] {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vita_twcf_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let text = src.replace('X', x).replace('Y', y);
        std::fs::write(d.join("t.sv"), format!("`timescale 1ns/1ns\n{text}\n")).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .arg("t.sv")
            .current_dir(&d)
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(
            !out.status.success() && err.contains("unpacked ARRAY declared local"),
            "{x} calls {y}: {err}"
        );
        std::fs::remove_dir_all(&d).ok();
    }
}

/// The module around a caller `X` of a callee `Y` that waits for a call with `k = 1`.
fn wrap(body: &str, extra: &str) -> String {
    format!(
        "module top; typedef struct {{ int q; int z; }} st; {extra} \
         task automatic Y(input int k, output int r); if (k > 100) #5; r = k + 1; endtask \
         task automatic X(input int k, output int r); {body} endtask \
         int r; initial begin X(1, r); $display(\"%0t %0d\", $time, r); end endmodule"
    )
}

/// R10-77: an array local the task never uses is no reason to refuse it because a block
/// inside declares another variable of the same name: what stands in that block is the inner
/// one's. ORACLE: Verilator 5.054 prints each text (Icarus 13.0 has no unpacked structs).
#[test]
fn an_inner_declaration_of_the_array_name_is_not_a_use_of_the_array() {
    let head = "int q[$]; int t; Y(k, t); r = t;";
    for (inner, want) in [
        ("begin int q; q = 3; r += q; end", "0 5"),
        ("begin : blk int q; q = 3; r += q; end", "0 5"),
        ("fork int q; q = 3; r += q; join", "0 5"),
        ("for (int q = 0; q < 3; q++) r += q;", "0 5"),
        ("begin byte q; q = 3; r += q; end", "0 5"),
        ("begin logic [7:0] q; q = 3; r += q; end", "0 5"),
        (
            "begin int q; q = 3; r += q; end begin int q; q = 4; r += q; end",
            "0 9",
        ),
        // the field of a struct variable (the parser flattens it, no `q` is spelled), the
        // formal of a named argument
        ("begin st s; s.q = 2; r += s.q; end", "0 4"),
        ("xx(.q(t), .o(r));", "0 3"),
    ] {
        let xx = "task automatic xx(input int q, output int o); o = q + 1; endtask";
        both_orders(&wrap(&format!("{head} {inner}"), xx), want);
    }
}

/// R10-77: the array itself named once beside the inner declaration keeps the refusal: a use
/// between two inner blocks, an initializer that reads the outer one, a hierarchical name
/// after the inner block, an inner array that is used.
#[test]
fn the_array_named_beside_the_inner_declaration_stays_refused() {
    let head = "int q[$]; int t; Y(k, t); r = t;";
    for body in [
        "begin int q; q = 3; r += q; end r += $size(q); begin int q; q = 3; r += q; end",
        "begin int q = q.size(); q = 3; r += q; end",
        "begin int q; q = 3; r += q; end r += X.q.size();",
        "begin int q[$]; q.push_back(1); r += q.size(); end",
    ] {
        refused_both_orders(&wrap(&format!("{head} {body}"), ""));
    }
}

/// R10-77 guards (review round, s5/a_hier.sv, s5/w_window.sv). A callee named by a path
/// through an instance is one that can wait ; and the check of one task does not let go of
/// another task's array (`b` never names `q`, `a` does). ORACLE for the first: Verilator
/// 5.054 (Icarus 13.0 refuses a static task's `automatic` local).
#[test]
fn a_callee_named_by_a_path_waits_and_one_tasks_check_stays_in_its_window() {
    let d = std::env::temp_dir().join(format!("vita_twcg_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("a.sv"),
        "module sub; task automatic w(input int d); #d; endtask endmodule \
         module top; sub u(); \
         task automatic t(input int id, input int n); automatic int c = 0; \
         repeat (n) begin u.w(10); c++; end $display(\"%0t t%0d %0d\", $time, id, c); endtask \
         initial t(0, 4); initial #5 t(1, 2); endmodule",
    )
    .unwrap();
    let vita = env!("CARGO_BIN_EXE_vita");
    assert_eq!(tool(vita, &d, &["a.sv"]), "25 t1 2|40 t0 4");
    std::fs::write(
        d.join("w.sv"),
        "module top; task automatic a(input int k); int q[$]; w($size(q)); endtask \
         task automatic b(input int k); int z[$]; w(k); endtask \
         task automatic w(input int k); #1 $display(\"%0t %0d\", $time, k); endtask \
         initial begin a(4); b(5); end endmodule",
    )
    .unwrap();
    let out = Command::new(vita)
        .arg("w.sv")
        .current_dir(&d)
        .output()
        .expect("run vita");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !out.status.success() && err.contains("frame task `a` body uses an unpacked ARRAY"),
        "{err}"
    );
    std::fs::remove_dir_all(&d).ok();
}

/// R10-77: the check of one task stays in that task's own window: `a` declares an array it never
/// names, `b` declares one and names it. The refusal is `b`'s ; `a`'s unused array is no reason to
/// let `b`'s go. Both simulators run this (Verilator 5.054 prints `1 4|2 0`, Icarus 13.0 aborts):
/// vita refuses it: an array local of a task that waits is not supported, and where it was let
/// through `$size` of an empty queue printed 32.
#[test]
fn the_unused_array_of_one_task_does_not_let_go_of_the_used_array_of_another() {
    let src = "module top; \
         task automatic a(input int k); int z[$]; w(k); endtask \
         task automatic b(input int k); int q[$]; w($size(q)); endtask \
         task automatic w(input int k); #1 $display(\"%0t %0d\", $time, k); endtask \
         initial begin a(4); b(5); end endmodule";
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_twcw_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), format!("`timescale 1ns/1ns\n{src}\n")).unwrap();
    let vita = env!("CARGO_BIN_EXE_vita");
    let refused = |args: &[&str]| {
        let out = Command::new(vita)
            .args(args)
            .current_dir(&d)
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(
            !out.status.success() && err.contains("frame task `b` body uses an unpacked ARRAY"),
            "{args:?}: {err}"
        );
    };
    for b in ["native", "vm", "interp"] {
        refused(&["--backend", b, "t.sv"]);
    }
    tool(vita, &d, &["vcmp", "t.sv", "-o", "t.vu"]);
    refused(&["velab", "t.vu", "-o", "t.velab"]);
    std::fs::remove_dir_all(&d).ok();
}

/// R10-77: a block inside a block that declares the array's name again: what each of them
/// declares is taken off the count of the names, so the task's own array is named nowhere and the
/// task runs (the inner block's `q` is the one read).
#[test]
fn an_array_name_declared_in_two_nested_blocks_is_no_use_of_the_array() {
    let head = "int q[$]; int t; Y(k, t); r = t;";
    both_orders(
        &wrap(
            &format!("{head} begin int q; begin int q; q = 3; r += q; end end"),
            "",
        ),
        "0 5",
    );
}
