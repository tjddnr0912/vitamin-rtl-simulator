//! A static function's 2-state or real result starts at 0 on every call, not from the value the
//! last call left (both oracles do the same, and a static function keeps its frame between calls).
//! Pinned on native, vm and interp. Oracles: Icarus Verilog 13.0 `-g2012`, Verilator 5.054.
use std::collections::BTreeMap;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_on(src: &str, backend: &str) -> (Vec<String>, String, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_frr_{backend}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend, "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let lines = stdout
        .lines()
        .filter(|l| !l.starts_with("simulation ended"))
        .map(str::to_string)
        .collect();
    (lines, stderr, out.status.code().unwrap_or(-1))
}

/// Every backend runs `src` to a clean exit and prints exactly `want`.
fn pin(src: &str, want: &[&str]) {
    for be in ["native", "vm", "interp"] {
        let (lines, err, code) = run_on(src, be);
        assert_eq!(code, 0, "{be}: exit {code}\n{err}");
        assert_eq!(lines, want, "backend {be}");
    }
}

/// integral and real results of a static function and of an automatic one, a result read before it is written and one written on some paths only. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn r01_static_result_restarts_on_every_call() {
    pin(
        r#"module top;
  function int s1(input int k); s1 += k; endfunction
  function int s2(input int k); if (k == 1) s2 = 10; endfunction
  function automatic int s3(input int k); if (k == 1) s3 = 10; endfunction
  function bit [7:0] s4(input int k); s4 = s4 + k; endfunction
  function real s5(input int k); for (int i = 0; i < 2; i++) s5 += k; endfunction
  initial begin
    $display("%0d %0d %0d", s1(1), s1(2), s1(3));
    $display("%0d %0d %0d", s2(1), s2(2), s2(1));
    $display("%0d %0d %0d", s3(1), s3(2), s3(1));
    $display("%0d %0d", s4(5), s4(6));
    $display("%0.1f %0.1f", s5(1), s5(2));
  end
endmodule
"#,
        &["1 2 3", "10 0 10", "10 0 10", "5 6", "2.0 4.0"],
    );
}

/// two calls of the same static function in a generate block, a package, a continuous assignment and a class method. Icarus Verilog 13.0; Verilator 5.054 agrees on the first line and does not converge the continuous assignment.
#[test]
fn r02_restart_in_package_generate_and_class() {
    pin(
        r#"package pk; function int pf(input int k); pf += k; endfunction endpackage
interface I; function int f(input int k); f += k; endfunction endinterface
class C; function int m(input int k); m += k; endfunction function bit [7:0] n(); n += 5; endfunction endclass
module top; import pk::*;
  C c; I i();
  generate if (1) begin : g
    function int gf(input int k); gf += k; endfunction
    initial $display("gen %0d %0d", gf(5), gf(6));
  end endgenerate
  wire [7:0] w = pf(4);
  initial begin c = new; #1 $display("pkg %0d %0d scoped %0d w=%0d", pf(2), pf(3), pk::pf(7), w); $display("cls %0d %0d %0d", c.m(4), c.m(5), c.n()); end
endmodule
"#,
        &["gen 5 6", "pkg 2 3 scoped 7 w=4", "cls 4 5 5"],
    );
}

/// The IR of `src`: how many statements assign a constant zero to a whole net. A reset of
/// the result is one; these programs hold no other.
fn zero_assigns(src: &str) -> usize {
    let (toks, le) = hdl_lexer::lex(src);
    assert!(le.is_empty());
    let (unit, pe) = hdl_parser::parse(&toks, src);
    assert!(pe.is_empty());
    let (ir, _) = elaborate::elaborate_with_timescale(&unit.unwrap(), &Quiet, &BTreeMap::new(), -9);
    let ir = ir.expect("elaborates");
    ir.stmts
        .iter()
        .filter(|st| match st {
            sim_ir::Stmt::BlockingAssign { lhs, rhs } => {
                lhs.chunks.len() == 1
                    && lhs.chunks[0].word.is_none()
                    && match &ir.exprs[*rhs as usize] {
                        sim_ir::Expr::Const { val } => {
                            let c = &ir.consts[*val as usize];
                            c.bits.val.iter().chain(&c.bits.unk).all(|w| *w == 0)
                        }
                        _ => false,
                    }
            }
            _ => false,
        })
        .count()
}

struct Quiet;
impl diag::LogSink for Quiet {
    fn emit(&self, _: diag::LogEvent) {}
}

/// A static function whose result is written first, without being read: no reset of the result is emitted and each of three calls prints the oracles' values. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn d1_first_statement_assigns_the_result() {
    let src = r#"module top;
  function int f(input int k); f = k * 2; f += 1; endfunction
  initial $display("%0d %0d %0d", f(1), f(2), f(3));
endmodule
"#;
    pin(src, &["3 5 7"]);
    assert_eq!(zero_assigns(src), 0, "resets of the result in the IR");
}

/// A static function whose result is written first, without being read: no reset of the result is emitted and each of three calls prints the oracles' values. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn d2_first_statement_returns() {
    let src = r#"module top;
  function int f(input int k); return k + 1; endfunction
  initial $display("%0d %0d %0d", f(1), f(2), f(3));
endmodule
"#;
    pin(src, &["2 3 4"]);
    assert_eq!(zero_assigns(src), 0, "resets of the result in the IR");
}

/// A static function whose result is written first, without being read: no reset of the result is emitted and each of three calls prints the oracles' values. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn d3_first_statement_after_a_local_declaration() {
    let src = r#"module top;
  function int f(input int k); int t = 3; f = t + k; endfunction
  initial $display("%0d %0d %0d", f(1), f(2), f(3));
endmodule
"#;
    pin(src, &["4 5 6"]);
    assert_eq!(zero_assigns(src), 0, "resets of the result in the IR");
}

/// A static function whose result is not written first, or read first: the reset of the result stays and each of three calls prints the oracles' values. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn k1_compound_assignment_keeps_the_reset() {
    let src = r#"module top;
  function int f(input int k); f += k; endfunction
  initial $display("%0d %0d %0d", f(1), f(2), f(3));
endmodule
"#;
    pin(src, &["1 2 3"]);
    assert_eq!(zero_assigns(src), 1, "resets of the result in the IR");
}

/// A static function whose result is not written first, or read first: the reset of the result stays and each of three calls prints the oracles' values. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn k2_first_write_under_an_if_keeps_the_reset() {
    let src = r#"module top;
  function int f(input int k); if (k == 1) f = 10; endfunction
  initial $display("%0d %0d %0d", f(1), f(2), f(3));
endmodule
"#;
    pin(src, &["10 0 0"]);
    assert_eq!(zero_assigns(src), 1, "resets of the result in the IR");
}

/// A static function whose result is not written first, or read first: the reset of the result stays and each of three calls prints the oracles' values. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn k3_first_statement_reading_the_result_keeps_the_reset() {
    let src = r#"module top;
  function int f(input int k); f = f + k; if (k > 5) f = 7; endfunction
  initial $display("%0d %0d %0d", f(1), f(2), f(3));
endmodule
"#;
    pin(src, &["1 2 3"]);
    assert_eq!(zero_assigns(src), 1, "resets of the result in the IR");
}
