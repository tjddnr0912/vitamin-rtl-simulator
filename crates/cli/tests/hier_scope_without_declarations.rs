//! An instance or a generate block is a scope of its own whether it declares anything or not
//! (IEEE 1800-2017 23.6): a hierarchical name whose first part names it is looked up in it, and does
//! not go on to another scope of that name further out.
//!
//! `want` is what iverilog 13.0 and verilator 5.054 print ; a shape that one of them does not run says
//! so. A routine that a module only imports is no member of it by the letter (26.3), and both tools run
//! the call as vita does.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The design's own lines and the errors, on one backend.
fn vita(src: &str, backend: &str) -> Vec<String> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_hswd_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend, "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let all = [out.stdout, out.stderr].concat();
    (String::from_utf8_lossy(&all).lines())
        .filter(|l| {
            !(l.starts_with("warning[")
                || l.starts_with("errors=")
                || l.starts_with("simulation ")
                || l.contains(": warning["))
        })
        .map(str::to_string)
        .collect()
}

fn prints(what: &str, src: &str, want: &[&str]) {
    for backend in ["native", "interp"] {
        assert_eq!(vita(src, backend), *want, "{what}, {backend}");
    }
}

fn refuses(what: &str, src: &str, name: &str) {
    let got = vita(src, "native").join("\n");
    let want = format!("undeclared hierarchical name `{name}`");
    assert!(got.contains(&want), "{what}: {got}");
}

const LIB: &str = "package p; \
    task t(input int d); $display(\"package %0d\", d); endtask \
    function int f(input int d); f = d + 1; endfunction \
    endpackage\n\
    module other; int k = 77; \
    task t(input int d); $display(\"other %0d\", d); endtask \
    function int f(input int d); f = d + 1000; endfunction \
    endmodule\n";

/// The second instance that imports a package's static routine declares nothing of its own (the
/// routine's variables are the package's). An outer instance has the name too.
#[test]
fn a_routine_is_called_through_an_instance_that_declares_nothing() {
    let top = |inner: &str, call: &str, outer: &str| {
        format!(
            "{LIB}module bfm; import p::t; import p::f; endmodule\n\
             module mid; bfm first(); {inner}\n\
             initial begin #1 first.t(1); {call}.t(10); end endmodule\n\
             module top; {outer} mid m(); endmodule\n"
        )
    };
    let shapes = [
        ("an instance", "bfm u();", "u", "u"),
        ("an array element", "bfm u[0:1]();", "u[1]", "u"),
        (
            "in a generate block",
            "if (1) begin : g bfm u(); end",
            "g.u",
            "g",
        ),
        (
            "in a generate loop",
            "for (genvar i = 0; i < 2; i++) begin : u bfm x(); end",
            "u[1].x",
            "u",
        ),
    ];
    for (what, inner, call, name) in shapes {
        for outer in [String::new(), format!("other {name}();")] {
            prints(
                &format!("{what} [{outer}]"),
                &top(inner, call, &outer),
                &["package 1", "package 10"],
            );
        }
    }
    // verilator only: iverilog finds no imported function through an instance.
    prints(
        "a function",
        &format!(
            "{LIB}module bfm; import p::f; endmodule\n\
             module mid; bfm u1(); bfm u2(); int r;\n\
             initial begin #1 r = u1.f(1); $display(\"%0d\", r); r = u2.f(10); $display(\"%0d\", r); end endmodule\n\
             module top; other u2(); mid m(); endmodule\n"
        ),
        &["2", "11"],
    );
}

/// The root of the design is a scope by the instances in it alone.
#[test]
fn a_path_from_the_root_passes_scopes_without_declarations() {
    prints(
        "root, instance, instance",
        &format!(
            "{LIB}module bfm; import p::t; endmodule\n\
             module mid; bfm a(); bfm b(); endmodule\n\
             module leaf; initial begin #1 top.m.a.t(1); top.m.b.t(2); end endmodule\n\
             module top; mid m(); leaf l(); endmodule\n"
        ),
        &["package 1", "package 2"],
    );
}

/// The inner scope has the name and not the member: both tools refuse it, and vita read the outer
/// instance's.
#[test]
fn a_missing_member_is_not_taken_from_an_outer_scope() {
    let top = |inner: &str| {
        format!(
            "{LIB}module nul; endmodule\n\
             module mid; {inner} initial #1 $display(\"%0d\", u.k); endmodule\n\
             module top; other u(); mid m(); endmodule\n"
        )
    };
    refuses("an empty instance", &top("nul u();"), "u.k");
    refuses("an empty block", &top("if (1) begin : u end"), "u.k");
}

/// What goes outward still does: no scope of the name stands between. The bare name of an ARRAY of
/// scopes that declare nothing is read as iverilog reads it (verilator refuses the last two).
#[test]
fn a_name_that_no_inner_scope_has_is_the_outer_one() {
    for inner in [
        "nul n();",
        "if (1) begin : g nul n(); end",
        "if (0) begin : u int k; end",
        "for (genvar i = 0; i < 2; i++) begin : u end",
        "nul u[0:1]();",
    ] {
        prints(
            inner,
            &format!(
                "{LIB}module nul; endmodule\n\
                 module mid; {inner} initial #1 $display(\"%0d\", u.k); endmodule\n\
                 module top; other u(); mid m(); endmodule\n"
            ),
            &["77"],
        );
    }
}
