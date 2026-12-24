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
