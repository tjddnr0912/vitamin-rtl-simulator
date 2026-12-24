//! A time literal is a real constant in the unit of its scope (IEEE 1800-2017 §5.8: "The
//! time literal is interpreted as a realtime value scaled to the current time unit and
//! rounded to the current time precision"), so a parameter that takes its value is real
//! (§6.20.2), an operator over it is real (§11.3.1) and an integral target rounds (§6.12.2).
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
    let dir = std::env::temp_dir().join(format!("vita_tlc_{}_{name}", std::process::id()));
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

/// The declarations and statements in each scope that can hold them. `own` is the time
/// scale of that scope, `top` the one of the module around it.
fn hosts(name: &str, own: &str, top: &str, decl: &str, stmt: &str, want: &[&str]) {
    let (o, t) = (format!("`timescale {own}\n"), format!("`timescale {top}\n"));
    let init = format!("initial begin {stmt} end");
    for (host, src) in [
        ("module", format!("{o}module sub; {decl} {init} endmodule\n{t}module top; sub u(); endmodule\n")),
        ("generate", format!("{o}module sub; if (1) begin : g {decl} {init} end endmodule\n{t}module top; sub u(); endmodule\n")),
        ("import", format!("{o}package p; {decl} endpackage\n{t}module top; import p::*; {init} endmodule\n")),
        ("package", format!("{o}package p; {decl} task go(); {stmt} endtask endpackage\n{t}module top; import p::*; initial go(); endmodule\n")),
        ("interface", format!("{o}interface ib; {decl} {init} endinterface\n{t}module top; ib u(); endmodule\n")),
    ] {
        check(&format!("{name}_{host}"), &src, want);
    }
}

#[test]
fn a_quotient_of_time_literals_is_real() {
    for (own, top) in [
        ("1ns/1ps", "1ns/1ps"),
        ("1ns/1ps", "10ns/100ps"),
        ("1ns/1ns", "1us/1ns"),
    ] {
        hosts(
            &format!("half{}{}", own.len(), top.len()),
            own,
            top,
            "localparam PER = 5ns; localparam HALF = PER/2; localparam int CNT = 100ns/HALF; \
             localparam A = 5ns/100ns; localparam int B = PER/2; localparam C = HALF > 2;",
            r#"$display("> %g %0d %g %0d %0d", HALF, CNT, A, B, C);"#,
            &["2.5 40 0.05 3 1"],
        );
    }
}

#[test]
fn a_literal_scales_to_its_scopes_unit() {
    hosts(
        "unit",
        "10ns/100ps",
        "1ns/1ps",
        "localparam P = 5ns; localparam real R = 25ns; localparam int I = 25ns; \
         localparam time T = 24ns;",
        r#"$display("> %g %g %0d %0d", P, R, I, T);"#,
        &["0.5 2.5 3 2"],
    );
}

/// §5.8 rounds to the precision. Icarus prints this ; Verilator keeps 2.5 and 0.4.
#[test]
fn a_literal_rounds_to_the_precision() {
    let src = r#"`timescale 1ns/1ns
module top; localparam real A = 2.5ns; localparam real B = 0.4ns; localparam real C = 2499ps;
  initial $display("> %g %g %g", A, B, C); endmodule
"#;
    check("prec", src, &["3 0 2"]);
}

/// Where only an integer stands, a whole literal is one, as it was. Table 11-1 allows no real
/// under `%`, a shift, a bitwise operator or a replication. Each use was run on its own: `%`,
/// `repeat`, the case label and the formats by Icarus and Verilator, the range and the
/// unpacked dimension by Icarus alone, the shift and the replication by Verilator alone.
#[test]
fn an_integral_position_reads_a_whole_literal() {
    let src = r#"`timescale 1ns/1ps
module top; localparam W = 4ns; logic [W-1:0] v; int a [W]; int k;
  localparam M = 7ns % 4; localparam S = W >> 1;
  initial begin v = {W{1'b1}}; k = 0; repeat (W) k++;
    $display("> %b %0d %0d %0d %0d %0d", v, $size(a), k, M, S, k % W);
    case (k) W: $display("> hit"); default: $display("> miss"); endcase
    $display("> %0d %0t", W, 4ns); end endmodule
"#;
    check("whole", src, &["1111 4 4 3 2 0", "hit", "4 4000"]);
}

#[test]
fn a_procedural_operator_over_a_literal_is_real() {
    let src = r#"`timescale 1ns/1ps
module top; localparam P = 5ns; int k; real r; time t;
  initial begin k = 3; r = k * (P/2); $display("> %g %g %g", r, 5ns/2, k/P);
    k = -1; $display("> %0d %0d %g", k < 5ns, -P < k, -(5ns/2));
    k = 5ns/2; t = 2.5ns; $display("> %0d %0d %g", k, t, k ? P/2 : 1);
    #(P/2) $display("> %g", $realtime); #2.5ns $display("> %g", $realtime); end endmodule
"#;
    check(
        "proc",
        src,
        &["7.5 2.5 0.6", "1 1 -2.5", "3 3 2.5", "2.5", "5"],
    );
}

/// A package function folds in its package's unit from a module of another.
#[test]
fn a_constant_function_folds_the_literal() {
    let src = r#"`timescale 1ns/1ps
package p; localparam H = 5ns/2;
  function automatic int f(int k); return k * (5ns/2); endfunction
  function automatic int g(int n); int s; s = 0;
    for (int i = 0; i < n; i++) if (i < H) s = s + 5ns; return s; endfunction endpackage
`timescale 10ns/100ps
module top; import p::*; localparam int A = f(3); localparam int B = g(6);
  initial $display("> %0d %0d %0d %0d", A, f(3), B, g(6)); endmodule
"#;
    check("cfn", src, &["8 8 15 15"]);
}

#[test]
fn an_override_by_a_literal_is_real() {
    for kind in ["module", "interface"] {
        let src = format!(
            r#"`timescale 1ns/1ps
{kind} sub #(parameter P = 1, parameter H = P/2, parameter real R = 1.0, parameter int I = 1)();
  initial $display("> %g %g %g %0d", P, H, R, I); end{kind}
module top; sub #(.P(5ns), .R(5ns/2), .I(2.5ns)) u(); initial #1 $display("> %0d", u.P); endmodule
"#
        );
        check(kind, &src, &["5 2.5 2.5 3", "5"]);
    }
}

/// With a sign keyword Icarus rounds and prints this ; Verilator prints 2.5 twice.
#[test]
fn a_sign_keyword_keeps_the_integer() {
    let src = r#"`timescale 1ns/1ps
module top; localparam signed P = 5ns; localparam unsigned Q = 5ns;
  initial $display("> %g %g", P/2, Q/2); endmodule
"#;
    check("sign", src, &["2 2"]);
}

/// The other operand converts from its own value: its x bits are 0 (§6.12.2), it folds at its
/// own width and with its own operators (§11.8.1).
#[test]
fn the_other_operand_is_self_determined() {
    let src = r#"`timescale 1ns/1ns
module top; logic [((1ns < 4'bx) + 1):0] d; logic [7:0] a, b; int i;
  localparam int A = ((1ns < 2) + 2) / 2; localparam int B = ((1ns/2 < 1) + 3) / 2;
  initial begin $display("> %0d %0d %0d", $bits(d), A, B);
    a = 8'hff; b = 8'hff; i = a + b + 0ns; $display("> %0d %g", i, a + b + 0ns); end endmodule
"#;
    check("own", src, &["2 1 2", "254 254"]);
}

#[test]
fn a_literal_finer_than_the_unit_folds() {
    let src = r#"`timescale 1ns/1ps
module top; localparam int A = 2ns/4; localparam B = (2ns/4) > 0; localparam C = 1500ps*2;
  parameter PT = 3ns/2; localparam real R = PT; localparam logic [3:0] N = 300ns;
  localparam shortint E = 5ns*-3; localparam integer F = 1us;
  initial $display("> %0d %0d %g %g %g %0d %0d %0d", A, B, C, PT*2, R, N, E, F); endmodule
"#;
    check("fine", src, &["1 1 3 3 1.5 12 -15 1000"]);
}

#[test]
fn an_actual_or_an_arm_is_real() {
    let src = r#"`timescale 1ns/1ps
module top; logic c; real r; int k;
  function automatic real h(real x); return x/2; endfunction
  task automatic t(input int a, input real b, input time d);
    $display("> %0d %g %0d", a, b, d); endtask
  initial begin c = 1; k = 3; r = c ? 5ns/2 : k; $display("> %g", r);
    $display("> %g %g", (c ? k : 5ns)/2, (c ? 5ns : 2.5ns)/2);
    t(5ns/2, 5ns/2, 5ns/2); $display("> %g", h(5ns)); end endmodule
"#;
    check("arms", src, &["2.5", "1.5 2.5", "3 2.5 3", "2.5"]);
}

/// A class of a module counts in the module's unit.
#[test]
fn a_class_body_counts_in_its_modules_unit() {
    let src = r#"`timescale 1ns/1ps
module sub; class c; function real half(int k); return k * (5ns/2); endfunction
  task go(); int n; n = 100ns/(5ns/2); $display("> %g %0d %0d", half(3), n, 5ns/2 > 2); endtask
endclass c o; initial begin o = new; o.go(); end endmodule
`timescale 10ns/100ps
module top; sub u(); endmodule
"#;
    check("class", src, &["7.5 40 1"]);
}

/// A constant and a class of `$unit` in a design of one unit. Verilator prints this ; Icarus
/// has no unit for `$unit` and prints 0.
#[test]
fn the_compilation_unit_counts_in_the_designs_unit() {
    let src = r#"`timescale 1ns/1ps
localparam U = 5ns/2;
class c; function real half(int k); return k * (5ns/2); endfunction
  task go(); $display("> %g", half(3)); endtask endclass
module top; c o; initial begin o = new; o.go(); $display("> %g", U); end endmodule
"#;
    check("cunit", src, &["7.5", "2.5"]);
}

/// The conversion is asked only in a design that needs it, and finds the constant by name:
/// an escaped name with a dot in it is found too.
#[test]
fn an_escaped_name_with_a_dot_is_found() {
    let src = r#"`timescale 1ns/1ps
module top; localparam \a.b = 5ns; localparam int N = 100ns/(\a.b /2);
  initial $display("> %g %0d", \a.b /2, N); endmodule
"#;
    check("esc", src, &["2.5 40"]);
}

/// The only literals of the design are in delays, one of them under an operator that is
/// lowered.
#[test]
fn a_literal_under_an_operator_of_a_delay_is_real() {
    let src = r#"`timescale 1ns/1ps
module top; int k = 3; initial begin #(5ns/2) $display("> %g", $realtime);
  #(k*1500ps) $display("> %g", $realtime); #5ns $display("> %g", $realtime); end endmodule
"#;
    check("dly", src, &["2.5", "7", "12"]);
}

/// Integer operators beside, around and under an operator that holds the constant.
#[test]
fn a_mixed_operator_tree_is_real_where_the_constant_is() {
    let src = r#"`timescale 1ns/1ps
module top; localparam P = 5ns; int k = 2; logic [7:0] v = 8'hA5;
  initial begin $display("> %g", k + k*2 + (k - (P/2 + k)));
    $display("> %g", (k + 1) * (k + 2) + P/2);
    $display("> %0d", v[k + 1] + k + int'(P/2 + k)); end endmodule
"#;
    check("nest", src, &["3.5", "14.5", "7"]);
}

/// What the numbering walk reports: a literal that is a whole delay value is not one.
#[test]
fn a_whole_delay_value_does_not_ask_for_the_conversion() {
    let found = |item: &str| {
        let src = format!("module top; int k; {item} endmodule\n");
        let (toks, _) = hdl_lexer::lex(&src);
        let (unit, errs) = hdl_parser::parse(&toks, &src);
        assert!(errs.is_empty(), "{item}: {errs:?}");
        hdl_ast::number::number_walk(&mut unit.expect("unit")).time_lit
    };
    assert!(!found("initial #5ns k = 1;"));
    assert!(!found("initial begin #(1.5us); k = #2ps 3; end"));
    assert!(!found("wire #(1ns, 2ns) w = 1;"));
    assert!(found("initial #(5ns/2) k = 1;"));
    assert!(found("initial begin #5ns; k = 5ns; end"));
    assert!(found("localparam P = 5ns;"));
}

/// A condition does not round (§12.4: a nonzero value is true), so 0.4 is true in every
/// statement of a constant function, as it is in the same call at run time. Verilator prints
/// each line ; Icarus the `if` ones (it cannot call the loops in a constant).
#[test]
fn a_fraction_is_true_in_a_constant_functions_condition() {
    let src = r#"`timescale 1ns/1ps
module top; int k = 1;
  function automatic int fi(int n); if (n * 400ps) return 1; return 2; endfunction
  function automatic int fn(int n); if (-(n * 400ps)) return 1; return 2; endfunction
  function automatic int fw(int n); int i; i = 0; while (n * 400ps * (i < 1)) i++; return i; endfunction
  function automatic int fd(int n); int i; i = 0; do i++; while (n * 400ps * (i < 2)); return i; endfunction
  function automatic int ff(int n); int i, c; c = 0; for (i = 0; n * 400ps * (i < 3); i++) c++; return c; endfunction
  localparam int I = fi(1), N = fn(1), W = fw(1), D = fd(1), F = ff(1), Z = fi(0);
  initial begin $display("> %0d %0d %0d %0d %0d %0d", I, N, W, D, F, Z);
    $display("> %0d %0d %0d %0d %0d", fi(k), fn(k), fw(k), fd(k), ff(k)); end endmodule
"#;
    check("fncond", src, &["1 1 1 2 3 2", "1 1 1 2 3"]);
}

/// The same outside a function. Verilator prints it ; Icarus refuses a real condition of a
/// generate.
#[test]
fn a_fraction_is_true_in_a_constant_condition() {
    let src = r#"`timescale 1ns/1ps
module top; localparam P = 400ps; localparam int A = P ? 1 : 2;
  if (P) initial $display("> yes %0d", A); else initial $display("> no %0d", A); endmodule
"#;
    check("cond", src, &["yes 1"]);
}

/// `%` takes integers alone: an operand read at run time gives its rounded value.
#[test]
fn an_integral_operator_reads_a_run_time_operand() {
    let src = r#"`timescale 1ns/1ps
module top; localparam P = 5ns; int k = 3; initial $display("> %0d", (k + P) % 5); endmodule
"#;
    check("mod", src, &["3"]);
}

/// §11.8.1: an unsigned 64-bit operand with its top bit set is a large value, not a negative one.
#[test]
fn an_unsigned_operand_of_a_function_stays_unsigned() {
    let src = r#"`timescale 1ns/1ps
module top; function automatic int f(logic [63:0] x); if (x * 1ns > 0) return 1; return 2; endfunction
  localparam int A = f(64'hC000_0000_0000_0401); initial $display("> %0d", A); endmodule
"#;
    check("uns", src, &["1"]);
}
