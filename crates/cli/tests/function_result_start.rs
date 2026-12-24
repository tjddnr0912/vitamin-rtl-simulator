//! The start value of a function's result variable (13.4.1, Table 6-7). A 2-state result started
//! as x, so `total += a[i]` lost its first term. Each cell names who agrees with the pinned lines.
//! Pinned on native, vm and interp. Oracles: Icarus Verilog 13.0 `-g2012`, Verilator 5.054.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_on(src: &str, backend: &str) -> (Vec<String>, String, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_frs_{backend}_{}_{n}", std::process::id()));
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

/// a 2-state function result is 0 before the body writes it, static and automatic, a loop adding into it. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn a01_two_state_result_starts_at_zero() {
    pin(
        r#"module top;
  int a [4] = '{10, 20, 30, 40};
  function int total(); for (int i = 0; i < 4; i++) total += a[i]; endfunction
  function automatic int total2(); for (int i = 0; i < 4; i++) total2 += a[i]; endfunction
  initial begin $display("%0d %0d %0d", total2(), total2(), total()); end
endmodule
"#,
        &["100 100 100"],
    );
}

/// the 2-state result types (int, byte, shortint, longint, bit, packed bit vectors of 8 and 128 bits, unsigned, signed, a typedef, a package typedef) start at 0, and the 4-state ones (logic, integer, reg: the last line) keep starting at x. Icarus Verilog 13.0 prints all three lines; Verilator prints a 4-state result as 0 (its model is 2-state) and agrees on the first two.
#[test]
fn a02_every_two_state_type_and_four_state_neighbours() {
    pin(
        r#"package pk; typedef bit [7:0] b8_t; typedef int i_t;
  function b8_t pf(); pf += 7; endfunction
  function automatic i_t pg(); pg += 9; endfunction
endpackage
module top; import pk::*;
  typedef byte by_t;
  function int c1(); c1 += 3; endfunction
  function byte c2(); c2 += 3; endfunction
  function shortint c3(); c3 += 3; endfunction
  function longint c4(); c4 += 3; endfunction
  function bit c5(); c5 ^= 1; endfunction
  function bit [7:0] c6(); c6 += 3; endfunction
  function bit [127:0] c7(); c7 += 3; endfunction
  function int unsigned c8(); c8 += 3; endfunction
  function bit signed [15:0] c9(); c9 += 3; endfunction
  function by_t c10(); c10 += 3; endfunction
  function automatic longint unsigned c11(); c11 += 3; endfunction
  function real c12(); for (int i = 0; i < 3; i++) c12 += 0.5; endfunction
  function automatic logic [7:0] x1(); x1 += 3; endfunction
  function automatic integer x2(); x2 += 3; endfunction
  function automatic reg [3:0] x3(); x3 |= 4'h2; endfunction
  initial begin
    $display("%0d %0d %0d %0d %0d %0d %0d %0d %0d %0d %0d", c1(), c2(), c3(), c4(), c5(), c6(), c7(), c8(), c9(), c10(), c11());
    $display("%0d %0d %0.1f", pf(), pg(), c12());
    $display("%0h %0h %0h", x1(), x2(), x3());
  end
endmodule
"#,
        &["3 3 3 3 1 3 3 3 3 3 3", "7 9 1.5", "xx xxxxxxxx X"],
    );
}

/// the same start in a generate block, a package (imported and scoped call), a continuous assignment and a class method. Icarus Verilog 13.0; Verilator 5.054 agrees on the first line and does not converge the continuous assignment.
#[test]
fn a03_result_start_in_package_generate_and_class() {
    pin(
        r#"package pk; function int pf(input int k); pf += k; endfunction function int qf(input int k); qf += k; endfunction function int rf(input int k); rf += k; endfunction endpackage
class C; function int m(input int k); m += k; endfunction function bit [7:0] n(); n += 5; endfunction endclass
module top; import pk::*;
  C c;
  generate if (1) begin : g
    function int gf(input int k); gf += k; endfunction
    initial $display("gen %0d", gf(5));
  end endgenerate
  wire [7:0] w = rf(4);
  initial begin c = new; #1 $display("pkg %0d scoped %0d w=%0d", pf(2), pk::qf(7), w); $display("cls %0d %0d", c.m(4), c.n()); end
endmodule
"#,
        &["gen 5", "pkg 2 scoped 7 w=4", "cls 4 5"],
    );
}
