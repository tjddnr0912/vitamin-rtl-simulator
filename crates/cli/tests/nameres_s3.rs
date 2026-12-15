//! Q-NAMERES S3: a named port or parameter connection (`.p(expr)` / `#(.P(v))`) is bound in the
//! TARGET definition's name space (`lexscope/bind.rs` `Bindings::is_formal` / `Bindings::formal`:
//! the first module of a name, else the LAST interface no module names, as the driver files them ;
//! each formal names the first entry of its spelling in the target's parameter or port list), and
//! the readers (params.rs `resolve_param_overrides`, ports.rs `conn_is_port` for the `.*` explicit
//! check, `wire_ports`' connection find and its unknown-connection check, instance_array.rs
//! `elaborate_instance_array`'s `port_w`) take that entry from their own list and match it by its
//! spelling. An instance array's positional rebuild, a `defparam` and a `-G` carry no formal
//! occurrence and keep their text path. No output moves ; these pins hold the PRE output of each
//! cell (PRE = vita c6115da5, the binary before S1, S2 and S3 ; every stdout / stderr line, sorted,
//! and the exit code) so a record or a reader that answers otherwise is red. The cells and their
//! PRE outputs are the premise judge's (PREMISE b9-n3 P3-P5 ; iverilog 13.0 -g2012 and verilator
//! 5.054 per cell there, oracle disagreements N3 / N4 kept as PRE).
//!
//! Measured killers (PREMISE b9-n3 P5, the judge's switch probe ; re-measured by the S3 build's
//! mutants): M1 lexparam -> `a_lexonly`, `a_porder2` ; M2 lexport -> `a_porder`, `a_lex` ; M3
//! iffirst -> `a_dupif_p1`, `a_dupif_p2`, `a_dupif_port` ; M4 modlast -> `a_dupmod_p`,
//! `a_dupmod_port`. A reader that drops the record and reverts to its text is output-equal by
//! construction ; elaborate's `nameres_home` READS rule sees that, not these pins.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Run `vita t.sv` in a fresh directory ; stdout + stderr lines (sorted) and the exit code.
fn run(src: &str) -> (Vec<String>, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vita_nrs3_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&dir)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&dir);
    let s =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let mut v: Vec<String> = s.lines().map(|l| l.trim_end().to_string()).collect();
    v.sort();
    (v, out.status.code().unwrap_or(-1))
}

fn pin(src: &str, want: &[&str], rc: i32) {
    let (got, code) = run(src);
    let mut w: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    w.sort();
    assert_eq!((got, code), (w, rc), "{src}");
}

const TS: &str = "warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base";

/// `a_lexonly`: S3: the parent has P, the target has no P: `#(.P(3))` names no target parameter.
/// Killer of: M1 lexparam (`#(.P(v))` bound in the instantiating definition's parameters) and M2 lexport.
/// PRE: rc=1.
#[test]
fn s3_lexonly() {
    pin(
        r##"// S3: the parent has P, the target has no P: `#(.P(3))` names no target parameter.
module c #(parameter int Q = 1) (output int o);
  assign o = Q;
endmodule
module t;
  localparam int P = 5;
  int o;
  c #(.P(3)) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "t.sv:8:14: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `P` [in t.u]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_porder2`: S3 pin: parameter-order permutation `#(.B(..), .A(..))`.
/// Killer of: M1 lexparam, M6 offby1 (parameter entry k+1).
/// PRE: rc=0.
#[test]
fn s3_porder2() {
    pin(
        r##"// S3 pin: parameter-order permutation `#(.B(..), .A(..))`.
module c #(parameter int A = 1, parameter int B = 2) (output int o);
  assign o = A * 10 + B;
endmodule
module t;
  int o;
  c #(.B(7), .A(3)) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "R o=37",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_porder`: S3 pin: port-order permutation (named connections in an order other than the header's).
/// Killer of: M2 lexport (`.p(expr)` bound in the instantiating definition's ports), M5 portrev.
/// PRE: rc=0.
#[test]
fn s3_porder() {
    pin(
        r##"// S3 pin: port-order permutation (named connections in an order other than the header's).
module c(input logic [3:0] a, input logic [7:0] b, output logic [7:0] y, output logic [3:0] z);
  assign y = b + 8'd1;
  assign z = a + 4'd2;
endmodule
module t;
  logic [3:0] x = 4'd3; logic [7:0] w = 8'd40; logic [7:0] y; logic [3:0] z;
  c u(.z(z), .b(w), .y(y), .a(x));
  initial #1 begin $display("R y=%0d z=%0d", y, z); $finish; end
endmodule
"##,
        &[
            TS,
            "R y=41 z=5",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_lex`: S3 pin: `.P(P+1)` beside a lexical P in the instantiating scope (IEEE 1800-2017 23.10.2.2).
/// Killer of: M2 lexport (through `.o(o)` ; the parameter half is equal here: M1 is NOT killed by this cell).
/// PRE: rc=0.
#[test]
fn s3_lex() {
    pin(
        r##"// S3 pin: `.P(P+1)` beside a lexical P in the instantiating scope (IEEE 1800-2017 23.10.2.2).
module c #(parameter int P = 1) (output int o);
  assign o = P;
endmodule
module t;
  localparam int P = 5;
  int o;
  c #(.P(P + 1)) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "R o=6",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_dupif_p1`: S3: a duplicated interface; P exists only in the FIRST copy (PRE files the LAST copy: driver.rs ifaces.insert).
/// Killer of: M3 iffirst (the FIRST interface of a name).
/// PRE: rc=1.
#[test]
fn s3_dupif_p1() {
    pin(
        r##"// S3: a duplicated interface; P exists only in the FIRST copy (PRE files the LAST copy: driver.rs ifaces.insert).
interface ifc #(parameter int P = 1); int v = P; endinterface
interface ifc #(parameter int Q = 2); int v = Q; endinterface
module t;
  ifc #(.P(5)) u();
  initial #1 begin $display("R v=%0d", u.v); $finish; end
endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `ifc` declared more than once",
            "t.sv:4:8: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `P` [in t.u]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_dupif_p2`: S3: a duplicated interface; P exists only in the LAST copy.
/// Killer of: M3 iffirst.
/// PRE: rc=1.
#[test]
fn s3_dupif_p2() {
    pin(
        r##"// S3: a duplicated interface; P exists only in the LAST copy.
interface ifc #(parameter int Q = 2); int v = Q; endinterface
interface ifc #(parameter int P = 1); int v = P; endinterface
module t;
  ifc #(.P(5)) u();
  initial #1 begin $display("R v=%0d", u.v); $finish; end
endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `ifc` declared more than once",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_dupif_port`: S3: a duplicated interface; port `a` only in the FIRST copy, `b` only in the last.
/// Killer of: M3 iffirst.
/// PRE: rc=1.
#[test]
fn s3_dupif_port() {
    pin(
        r##"// S3: a duplicated interface; port `a` only in the FIRST copy, `b` only in the last.
interface ifc(input logic a); logic v; assign v = a; endinterface
interface ifc(input logic b); logic v; assign v = b; endinterface
module t;
  logic x = 1;
  ifc u(.a(x));
  initial #1 begin $display("R v=%0d", u.v); $finish; end
endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `ifc` declared more than once",
            "t.sv:4:8: warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: input port `b` left unconnected — it floats at `z`, and every value the instance derives from it is unknown (tie it off explicitly) [in t.u]",
            "t.sv:4:8: error[VITA-E3002] E-ELAB-PORT-MISMATCH: connection `.a(...)` names no port of module `ifc` [in t.u]",
            "errors=2 warnings=2 notes=0",
        ],
        1,
    );
}

/// `a_dupmod_p`: S3: a duplicated module; P exists only in the SECOND copy (PRE: modules first-wins).
/// Killer of: M4 modlast (the LAST module of a name).
/// PRE: rc=1.
#[test]
fn s3_dupmod_p() {
    pin(
        r##"// S3: a duplicated module; P exists only in the SECOND copy (PRE: modules first-wins).
module c #(parameter int Q = 1) (output int o); assign o = Q; endmodule
module c #(parameter int P = 1) (output int o); assign o = P; endmodule
module t;
  int o;
  c #(.P(5)) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: module `c` declared 2 times",
            "t.sv:6:14: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `P` [in t.u]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_dupmod_port`: S3: a duplicated module; port `b` only in the SECOND copy.
/// Killer of: M4 modlast.
/// PRE: rc=1.
#[test]
fn s3_dupmod_port() {
    pin(
        r##"// S3: a duplicated module; port `b` only in the SECOND copy.
module c(input logic a, output logic y); assign y = a; endmodule
module c(input logic b, output logic y); assign y = ~b; endmodule
module t;
  logic x = 1, y;
  c u(.b(x), .y(y));
  initial #1 begin $display("R y=%0d", y); $finish; end
endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: module `c` declared 2 times",
            "t.sv:6:5: warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: input port `a` left unconnected — it floats at `z`, and every value the instance derives from it is unknown (tie it off explicitly) [in t.u]",
            "t.sv:6:5: error[VITA-E3002] E-ELAB-PORT-MISMATCH: connection `.b(...)` names no port of module `c` [in t.u]",
            "errors=2 warnings=2 notes=0",
        ],
        1,
    );
}

/// `a_dupport`: S3: a non-ANSI header naming one port twice.
/// Killer of: the index reader (entry k read as port k instead of matched by its spelling).
/// PRE: rc=0.
#[test]
fn s3_dupport() {
    pin(
        r##"// S3: a non-ANSI header naming one port twice.
module c(a, a, y);
  input a; output y;
  assign y = a;
endmodule
module t;
  logic x = 1, y;
  c u(.a(x), .y(y));
  initial #1 begin $display("R y=%0d", y); $finish; end
endmodule
"##,
        &[
            TS,
            "R y=1",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_arr_pos`: S3: an instance array with POSITIONAL connections (instance_array.rs rebuilds them as named conns carrying the child's port declarator).
/// Killer of: a record-only reader (no text arm for the rebuilt positional connection).
/// PRE: rc=0.
#[test]
fn s3_arr_pos() {
    pin(
        r##"// S3: an instance array with POSITIONAL connections (instance_array.rs rebuilds them as named conns carrying the child's port declarator).
module c #(parameter int W = 2) (input logic [W-1:0] a, output logic [W-1:0] y);
  assign y = ~a;
endmodule
module t;
  logic [7:0] x = 8'h5A; logic [7:0] y;
  c #(4) u[1:0] (x, y);
  initial #1 begin $display("R y=%h", y); $finish; end
endmodule
"##,
        &[
            TS,
            "R y=a5",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_arr_named`: S3: an instance array with named connections (instance_array.rs).
/// PRE: rc=0.
#[test]
fn s3_arr_named() {
    pin(
        r##"// S3: an instance array with named connections (instance_array.rs).
module c #(parameter int W = 2) (input logic [W-1:0] a, output logic [W-1:0] y);
  assign y = ~a;
endmodule
module t;
  logic [7:0] x = 8'h5A; logic [7:0] y;
  c #(.W(4)) u[1:0] (.y(y), .a(x));
  initial #1 begin $display("R y=%h", y); $finish; end
endmodule
"##,
        &[
            TS,
            "R y=a5",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_arr_unk`: S3: an instance array with a named connection that names no port.
/// PRE: rc=1.
#[test]
fn s3_arr_unk() {
    pin(
        r##"// S3: an instance array with a named connection that names no port.
module c(input logic a, output logic y);
  assign y = a;
endmodule
module t;
  logic [1:0] x = 2'b10; logic [1:0] y;
  c u[1:0] (.a(x), .q(y));
  initial #1 begin $display("R y=%b", y); $finish; end
endmodule
"##,
        &[
            TS,
            "t.sv:5:8: error[VITA-E3009] E-ELAB-UNSUPPORTED: instance array `u`: no port `q` on child [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_unkport`: S3: two named connections that name no port (error text and order).
/// PRE: rc=1.
#[test]
fn s3_unkport() {
    pin(
        r##"// S3: two named connections that name no port (error text and order).
module c(input logic a, output logic y);
  assign y = a;
endmodule
module t;
  logic x = 1, y, q;
  c u(.zz(q), .a(x), .y(y), .qq(q));
  initial #1 begin $display("R y=%0d", y); $finish; end
endmodule
"##,
        &[
            TS,
            "t.sv:7:5: error[VITA-E3002] E-ELAB-PORT-MISMATCH: connection `.zz(...)` names no port of module `c` [in t.u]",
            "t.sv:7:5: error[VITA-E3002] E-ELAB-PORT-MISMATCH: connection `.qq(...)` names no port of module `c` [in t.u]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_unkparam`: S3: two named overrides that name no parameter (error text and order).
/// PRE: rc=1.
#[test]
fn s3_unkparam() {
    pin(
        r##"// S3: two named overrides that name no parameter (error text and order).
module c #(parameter int P = 1) (output int o);
  assign o = P;
endmodule
module t;
  int o;
  c #(.Z(4), .P(2), .Y(9)) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "t.sv:7:28: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `Z` [in t.u]",
            "t.sv:7:28: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `Y` [in t.u]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_gen`: S3: named association inside generate if / for / case.
/// PRE: rc=0.
#[test]
fn s3_gen() {
    pin(
        r##"// S3: named association inside generate if / for / case.
module c #(parameter int P = 1) (input int a, output int o);
  assign o = P * 100 + a;
endmodule
module t;
  int o1, o2[2], o3;
  if (1) begin : g1 c #(.P(2)) u(.o(o1), .a(7)); end
  for (genvar i = 0; i < 2; i++) begin : g2 c #(.P(i + 3)) u(.a(i), .o(o2[i])); end
  case (2) 2: begin : g3 c #(.P(9)) u(.o(o3), .a(1)); end endcase
  initial #1 begin $display("R o1=%0d o2=%0d,%0d o3=%0d", o1, o2[0], o2[1], o3); $finish; end
endmodule
"##,
        &[
            TS,
            "R o1=207 o2=300,401 o3=901",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_iface`: S3: an interface instance with a named override and a named port (iface_inst.rs).
/// PRE: rc=0.
#[test]
fn s3_iface() {
    pin(
        r##"// S3: an interface instance with a named override and a named port (iface_inst.rs).
interface ifc #(parameter int W = 2) (input logic clk); logic [W-1:0] d; assign d = {W{clk}}; endinterface
module t;
  logic c = 1;
  ifc #(.W(6)) u(.clk(c));
  initial #1 begin $display("R d=%b", u.d); $finish; end
endmodule
"##,
        &[
            TS,
            "R d=111111",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_bind`: S3: a bind directive instance with named connections and a named override.
/// PRE: rc=0.
#[test]
fn s3_bind() {
    pin(
        r##"// S3: a bind directive instance with named connections and a named override.
module chk #(parameter int K = 1) (input logic [3:0] a, input logic [3:0] b);
  initial #2 $display("R chk K=%0d a=%0d b=%0d", K, a, b);
endmodule
module dut(input logic [3:0] p, input logic [3:0] q);
endmodule
module t;
  logic [3:0] p = 4'd3, q = 4'd9;
  dut d(.q(q), .p(p));
  initial #5 $finish;
endmodule
bind dut chk #(.K(7)) u(.b(q), .a(p));
"##,
        &[
            TS,
            "R chk K=7 a=3 b=9",
            "simulation ended (Finish) at time 5",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_typeparam`: S3: a named TYPE-parameter override (the parser desugars `.T(type)` into T$w / T$s carrier overrides).
/// PRE: rc=0.
#[test]
fn s3_typeparam() {
    pin(
        r##"// S3: a named TYPE-parameter override (the parser desugars `.T(type)` into T$w / T$s carrier overrides).
module c #(parameter type T = logic [3:0]) (output int o);
  T v;
  assign o = $bits(v);
endmodule
module t;
  int o;
  c #(.T(logic [11:0])) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "R o=12",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_typeparam_unk`: S3: a named type override on a module without that type parameter.
/// PRE: rc=1.
#[test]
fn s3_typeparam_unk() {
    pin(
        r##"// S3: a named type override on a module without that type parameter.
module c #(parameter int P = 1) (output int o);
  assign o = P;
endmodule
module t;
  int o;
  c #(.T(logic [11:0])) u(.o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "t.sv:7:25: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `T$w` [in t.u]",
            "t.sv:7:25: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `T$s` [in t.u]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// `a_defparam`: S3: a defparam beside a named override of the same parameter (defparam wins, its override has no `.P` occurrence).
/// PRE: rc=0.
#[test]
fn s3_defparam() {
    pin(
        r##"// S3: a defparam beside a named override of the same parameter (defparam wins, its override has no `.P` occurrence).
module c #(parameter int P = 1, parameter int Q = 2) (output int o);
  assign o = P * 10 + Q;
endmodule
module t;
  int o;
  c #(.P(3), .Q(4)) u(.o(o));
  defparam u.P = 8;
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "R o=84",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_esc`: S3: escaped formal names `.\P ` / `.\a ` against declarations spelled plain (IEEE 1800-2017 5.6.1).
/// PRE: rc=1.
#[test]
fn s3_esc() {
    pin(
        r##"// S3: escaped formal names `.\P ` / `.\a ` against declarations spelled plain (IEEE 1800-2017 5.6.1).
module c #(parameter int P = 1) (input logic a, output int o);
  assign o = P + a;
endmodule
module t;
  int o; logic x = 1;
  c #(.\P (6)) u(.\a (x), .o(o));
  initial #1 begin $display("R o=%0d", o); $finish; end
endmodule
"##,
        &[
            TS,
            "t.sv:7:16: error[VITA-E3002] E-ELAB-PORT-MISMATCH: override of unknown parameter `\\P` [in t.u]",
            "t.sv:7:16: warning[VITA-W3056] W-ELAB-FEATURE-LIMIT: input port `a` left unconnected — it floats at `z`, and every value the instance derives from it is unknown (tie it off explicitly) [in t.u]",
            "t.sv:7:16: error[VITA-E3002] E-ELAB-PORT-MISMATCH: connection `.\\a(...)` names no port of module `c` [in t.u]",
            "errors=2 warnings=2 notes=0",
        ],
        1,
    );
}

/// `a_wild`: S3: `.*` beside explicit `.a(x)` (the explicit list decides which ports the wildcard skips).
/// PRE: rc=0.
#[test]
fn s3_wild() {
    pin(
        r##"// S3: `.*` beside explicit `.a(x)` (the explicit list decides which ports the wildcard skips).
module c(input logic a, input logic b, output logic y);
  assign y = a ^ b;
endmodule
module t;
  logic a = 1, b = 1, x = 0, y;
  c u(.a(x), .*);
  initial #1 begin $display("R y=%0d", y); $finish; end
endmodule
"##,
        &[
            TS,
            "R y=1",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `a_dotname`: S3: `.a, .b` shorthand (formal in the target, actual in the parent ; the actual stays PRE).
/// PRE: rc=0.
#[test]
fn s3_dotname() {
    pin(
        r##"// S3: `.a, .b` shorthand (formal in the target, actual in the parent ; the actual stays PRE).
module c(input int a, output int b);
  assign b = a + 1;
endmodule
module t;
  int a = 4;
  int b;
  c u(.a, .b);
  initial #1 begin $display("R b=%0d", b); $finish; end
endmodule
"##,
        &[
            TS,
            "R b=5",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}
