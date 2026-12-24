//! A real parameter keeps its type through an import (IEEE 1800-2017 §6.20.2: "a parameter
//! declaration with no type .. shall default to the type and range of the final value";
//! §26.3), so an operator over it is a real operator (§11.3.1), and an integral target
//! rounds the result (§6.12.2).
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
    let dir = std::env::temp_dir().join(format!("vita_ireal_{}_{name}", std::process::id()));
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

const PKG: &str = "package p; parameter real R = 5; localparam real Q = 2.5; \
     localparam real F = 4.0; localparam int I = 7; endpackage\n";

fn top(name: &str, body: &str, want: &[&str]) {
    for imp in [
        "import p::*;",
        "import p::R; import p::Q; import p::F; import p::I;",
    ] {
        let src = format!("{PKG}module top; {imp} {body} endmodule\n");
        check(&format!("{name}{}", imp.len()), &src, want);
    }
}

#[test]
fn an_operator_over_an_imported_real_is_real() {
    top(
        "ops",
        r#"int k;
  localparam real A = R/2; localparam B = R/2; localparam int C = R/2; localparam G = Q;
  initial begin k = 2; $display("> %g %g %0d %g", A, B, C, G);
    $display("> %g %g %g", R/2, k/R, (R+k)/2);
    $display("> %0d %0d %0d", R/2 > 2, 5/R == 1, k*Q == R); end"#,
        &["2.5 2.5 3 2.5", "2.5 0.4 3.5", "1 1 1"],
    );
}

#[test]
fn a_generate_condition_reads_the_real_quotient() {
    top(
        "gen",
        r#"generate if (R/2 > 2) begin : y initial $display("> y"); end
  else begin : n initial $display("> n"); end endgenerate"#,
        &["y"],
    );
}

/// `%`, a shift, a bitwise operator and a replication take integers alone (Table 11-1). A
/// whole imported real is read there as its integer. Each use was run on its own: `%` by
/// Icarus and Verilator, the range and the unpacked dimension by Icarus alone, the shift,
/// `&` and the replication by Verilator alone.
#[test]
fn an_integral_position_reads_a_whole_imported_real() {
    top(
        "whole",
        r#"localparam int M = 17 % R; localparam int S = R >> 1; logic [R-1:0] v; int a [R]; int k;
  initial begin k = 17; $display("> %0d %0d %0d %0d", M, S, $bits(v), $size(a));
    $display("> %0d %0d %0d %b", k % R, k >> R, k & R, {R{1'b1}}); end"#,
        &["2 2 5 5", "2 0 1 11111"],
    );
}

/// A fraction under an operator that takes integers alone (Table 11-1) is refused. Icarus
/// refuses the shift, `&` and `~` ; both simulators run the `%`.
#[test]
fn an_integral_operator_refuses_a_fraction() {
    for (n, e) in ["Q % 2", "Q >> 1", "Q & 1", "~Q", "(R/2) % 2"]
        .iter()
        .enumerate()
    {
        let src = format!("{PKG}module top; import p::*; localparam int A = {e}; endmodule\n");
        let dir = std::env::temp_dir().join(format!("vita_irealn_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("t.sv"), src).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_vita"))
            .current_dir(&dir)
            .arg("t.sv")
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success() && err.contains("E3009"), "{e}: {err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn an_override_from_an_imported_real_is_real() {
    let src = format!(
        r#"{PKG}module s #(parameter X = 1, parameter real Y = 1.0, parameter int Z = 1)();
  initial $display("> %g %g %0d", X, Y, Z); endmodule
module top; import p::*; s #(.X(R/2), .Y(Q), .Z(R/2)) u(); endmodule
"#
    );
    check("ovr", &src, &["2.5 2.5 3"]);
}

/// A package function's body reads its own package's real, folded and run alike.
#[test]
fn a_constant_function_reads_the_real() {
    let src = r#"package p; localparam real R = 5;
  function int f(int k); return k * (R/2); endfunction
  function int g(int R); return R/2; endfunction endpackage
module top; import p::*; localparam int A = f(3); localparam int B = g(5);
  initial $display("> %0d %0d %0d %0d", A, f(3), B, g(5)); endmodule
"#;
    check("cfn", src, &["8 8 2 2"]);
}

/// A nearer declaration hides the import (§26.3): a block's variable, a genvar, a formal.
#[test]
fn a_local_name_hides_the_imported_real() {
    top(
        "hide",
        r#"generate for (genvar F = 7; F < 8; F++) begin : g initial #1 $display("> %0d", F/2); end
  endgenerate
  function automatic int f(int R); return R/2; endfunction
  initial begin : b int R; R = 7; $display("> %0d %0d", R/2, f(9)); end"#,
        &["3 4", "3"],
    );
}

/// An operand of integral type folds at its own width, its x bits zero (§6.12.2).
#[test]
fn an_integral_operand_converts_at_its_own_width() {
    top(
        "mix",
        r#"localparam real A = R/2 + (4'd15 + 4'd1); localparam int B = F/8 + (16'd1 % ('1 + 1'b1));
  localparam real C = ((R/2 > 2) + 2)/2 + R;
  initial $display("> %g %0d %g", A, B, C);"#,
        &["2.5 1 6"],
    );
}

/// The function reads its package's real, with no import and no time literal in the design.
#[test]
fn a_package_function_called_by_its_scope_reads_the_real() {
    let src = r#"package p; localparam real Q = 2.5; function automatic int f(int n); return n * Q; endfunction endpackage
module top; localparam int A = p::f(3); initial $display("> %0d", A); endmodule
"#;
    check("scoped_fn", src, &["8"]);
}

/// An enum label of the scope hides the wildcard's real of the same name (§26.3).
#[test]
fn an_enum_label_hides_the_imported_real() {
    let src = r#"package p; localparam real R = 2.5; endpackage
module top; import p::*; typedef enum int {A, R = 3} e; localparam int N = R * 2; e v = R;
  initial $display("> %0d %0d %0d", R, N, v); endmodule
"#;
    check("label", src, &["3 6 3"]);
}

/// An explicit import of an integer replaces the real a wildcard brought in (§26.3). Icarus
/// prints this ; Verilator folds `R * 2` with the other package's 2.5.
#[test]
fn an_explicit_integer_replaces_the_wildcards_real() {
    let src = r#"package pa; localparam real R = 2.5; endpackage
package pb; localparam int R = 3; endpackage
module top; import pa::*; import pb::R; localparam int N = R * 2;
  initial $display("> %0d %0d %0d", R, N, R / 2); endmodule
"#;
    check("explicit", src, &["3 6 1"]);
}
