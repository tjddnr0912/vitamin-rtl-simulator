//! A call, a fork or a hierarchical call that stands in a routine's body belongs to that body, also
//! where control never reaches it (behind a `return`, `break`, `disable`, in a `case` item).
//!
//! What the lowering notes about such a statement is keyed by a block number of the body. The rows
//! of a function's body went to the task that was being lowered around it, or to the process that
//! was lowered last: a task that calls `pk::g(x)` ended in a panic, and a process of ANOTHER module
//! ran the dead call, or did not wait at its own `join`.
//!
//! Every `want` is what iverilog 13.0 and verilator 5.054 both print.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Runs `src` on the three back ends and compares what it prints.
fn check(what: &str, src: &str, want: &[&str]) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_rbr_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    for backend in ["native", "interp", "vm"] {
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .args(["--backend", backend, "t.sv"])
            .current_dir(&d)
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(out.status.success(), "{what}, {backend}: {err}");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let got: Vec<&str> = (text.lines())
            .filter(|l| !l.starts_with("simulation ") && !l.starts_with("errors="))
            .collect();
        assert_eq!(got, want, "{what}, {backend}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

const DEAD: [(&str, &str); 4] = [
    ("return", "if (x > 0) begin return x + 1; @ end return 0;"),
    (
        "case",
        "case (x) 5: begin return x + 1; @ end default: return 0; endcase",
    ),
    ("disable", "begin : blk disable blk; @ end return x + 1;"),
    ("plain", "return x + 1; @"),
];

#[test]
fn a_dead_call_of_a_package_function_called_from_a_task() {
    // A package's body may not hold a `disable` yet (E3009).
    for (how, body) in DEAD.into_iter().filter(|d| d.0 != "disable") {
        let body = body.replace('@', "y = ho(x, y);");
        check(
            how,
            &format!(
                "package pk;
 function automatic int ho(input int k, output int o); o = k; return 700 + k; endfunction
 function automatic int g(input int x); int y; {body} endfunction
endpackage
module top; int r;
 task automatic ab(input int k); #1 $display(\"ab %0d %0t\", k, $time); endtask
 task automatic zc(input int x); ab(1); r = pk::g(x); $display(\"g %0d\", r); ab(2); endtask
 initial begin zc(5); ab(3); end
endmodule"
            ),
            &["ab 1 1", "g 6", "ab 2 2", "ab 3 3"],
        );
    }
}

#[test]
fn a_dead_call_is_not_run_by_a_process_of_another_module() {
    for (how, body) in DEAD {
        let f = |call: &str| {
            let body = body.replace('@', call);
            format!("function automatic int f(input int x); {body} endfunction")
        };
        let vf = "function automatic void vf(); $display(\"HIJACKED\"); endfunction";
        let ma = "module ma; int n;
 task automatic good(input int k); n += k; $display(\"GOOD %0d\", n); endtask
 initial begin good(1); good(1); good(1); good(1); good(1); good(1); end
endmodule";
        let want = [
            "GOOD 1", "GOOD 2", "GOOD 3", "GOOD 4", "GOOD 5", "GOOD 6", "r 6",
        ];
        check(
            &format!("{how}, module"),
            &format!(
                "{ma}
module mb; {vf} {}
 initial #1 $display(\"r %0d\", f(5));
endmodule
module top; ma a(); mb b(); endmodule",
                f("vf();")
            ),
            &want,
        );
        check(
            &format!("{how}, class"),
            &format!(
                "module sub; {vf} endmodule
class C; {} endclass
{ma}
module mb; C c; initial begin #1 c = new; $display(\"r %0d\", c.f(5)); end endmodule
module top; sub u(); ma a(); mb b(); endmodule",
                f("top.u.vf();")
            ),
            &want,
        );
    }
}

#[test]
fn a_dead_fork_does_not_take_the_wait_of_a_live_join() {
    for (how, body) in DEAD {
        let body = body.replace(
            '@',
            "fork $display(\"DEAD\"); join_none fork $display(\"DEAD\"); join_none",
        );
        check(
            how,
            &format!(
                "module ma;
 initial begin
  fork #1 $display(\"in 1\"); join $display(\"after 1 %0t\", $time);
  fork #1 $display(\"in 2\"); join $display(\"after 2 %0t\", $time);
  fork #1 $display(\"in 3\"); join $display(\"after 3 %0t\", $time);
  fork #1 $display(\"in 4\"); join $display(\"after 4 %0t\", $time);
 end
endmodule
module mb; function automatic int f(input int x); {body} endfunction
 initial #9 $display(\"r %0d\", f(5));
endmodule
module top; ma a(); mb b(); endmodule"
            ),
            &[
                "in 1",
                "after 1 1",
                "in 2",
                "after 2 2",
                "in 3",
                "after 3 3",
                "in 4",
                "after 4 4",
                "r 6",
            ],
        );
    }
}

/// `u.vf(x)` in a function's body: the row of a hierarchical call, which is patched when every
/// instance is known. The process and the task around it have calls of their own.
#[test]
fn a_dead_hierarchical_call_stays_in_its_function() {
    for (how, body) in DEAD {
        let body = body.replace('@', "u.vf(x);");
        check(
            how,
            &format!(
                "module sub; int n; function automatic void vf(input int k); n = n + k; $display(\"HIJACKED\"); endfunction endmodule
module ma; task automatic good(input int k); $display(\"GOOD %0d\", k); endtask
 initial begin good(1); good(2); good(3); good(4); good(5); good(6); end
endmodule
module mb; sub u();
 function automatic int f(input int x); {body} endfunction
 initial begin #1 $display(\"r %0d\", f(5)); $display(\"n %0d\", u.n); end
endmodule
module top; ma a(); mb b(); endmodule"
            ),
            &[
                "GOOD 1", "GOOD 2", "GOOD 3", "GOOD 4", "GOOD 5", "GOOD 6", "r 6", "n 0",
            ],
        );
    }
}

/// A call with an output formal: its row carries the callee, whose body stands in the arena later
/// than the caller's (`b` before `zz`).
#[test]
fn a_dead_call_with_an_output_formal() {
    check(
        "a process of another module",
        "module ma; int n; task automatic good(input int k); n += k; $display(\"GOOD %0d\", n); endtask
 initial begin good(1); good(1); good(1); good(1); good(1); good(1); end
endmodule
module mb; function automatic int ho(input int k, output int o); $display(\"HIJACKED\"); o = k; return 700 + k; endfunction
 function automatic int f(input int x); int y; return x + 1; y = ho(x, y); endfunction
 initial #1 $display(\"r %0d\", f(5));
endmodule
module top; ma a(); mb b(); endmodule",
        &[
            "GOOD 1", "GOOD 2", "GOOD 3", "GOOD 4", "GOOD 5", "GOOD 6", "r 6",
        ],
    );
    check(
        "a package's functions, called from a process",
        "package pk;
 function automatic int zz(input int k, output int o); o = k; return 700 + k; endfunction
 function automatic int b(input int k); int y; return k + 1; y = zz(k, y); endfunction
 function automatic int g(input int x); return b(x) + 1; endfunction
endpackage
module top; int r; initial begin r = pk::g(5); $display(\"r %0d\", r); end endmodule",
        &["r 7"],
    );
}
