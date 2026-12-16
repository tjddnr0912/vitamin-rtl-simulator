//! §5.2 Q-SCOPEBIND B3k with its walk turned off (owner R7-5, 2026-12-11): the outward walk of a
//! bare name takes PRE's text step (it strips the scope text's last `.`-segment while that segment
//! is a generate, `$itask$`, `$func$` or `$blk$` segment) ; B3k's producer-entry record (each
//! scope's kind and the scope it was entered from) is built and read by no production path, since
//! one scope text can stand for two scopes and a record keyed by the text cannot answer for both.
//! IEEE 1800-2017 23.9: the search goes upward "until a module, interface, program, or checker
//! boundary is encountered" ; an instance-array element `u[i]` and an escaped instance name holding
//! `[` are such boundaries, and the text step reads their `[` as a generate segment and binds the
//! parent's object in silence. B3k k1 (ee4bf330) moved these cells ; with its walk off they keep
//! PRE's answer, wrong by 23.9, and are inputs of the B1b re-entry (scope identity beyond text).
//!
//! Each `walk_keeps_pre_<cell>` test pins the built binary's whole output (`rc=` line, stdout,
//! stderr), PRE's (vita-post a69aa920 from 0e33da12 and batch 6's e863a60f print it byte for byte) ;
//! its doc names B3k k1's output (6a78e60f), iverilog 13.0's and verilator 5.054's verbatim and the
//! clause. The three control tests pin cells whose output B3k k1 did not move (PRE == B3k k1).
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// `rc=<code>`, then stdout, then stderr, of `vita t.sv` run in a fresh directory.
fn run(src: &str) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_sbw_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    format!(
        "rc={}\n{}{}",
        out.status
            .code()
            .map_or("signal".to_string(), |c| c.to_string()),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn check(cell: &str, src: &str, want: &str) {
    let got = run(src);
    assert_eq!(got, want, "cell {cell}: got\n{got}");
}

/// ia1: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[1].P` [in top.u[1]] | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[0].P` [in top.u[0]] | errors=2 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.u[1] P=7 | top.u[0] P=7 | simulation ended (Finish) at time 10 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind wire/reg/memory `P' in `top.u[0]' | t.sv:3: error: Unable to bind wire/reg/memory `P' in `top.u[1]' | 2 error(s) during elaboration.
/// verilator: %Error: t.sv:3:35: Can't find definition of variable: 'P' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ia1() {
    check(
        "ia1",
        r##"// CELL-IA ia1: a parent localparam read by BARE name inside an instance-array element (IEEE 23.9: illegal)
module sub;
  initial #1 $display("%m P=%0d", P);
endmodule
module top;
  localparam int P = 7;
  sub u[1:0] ();
  initial #10 $finish;
endmodule
"##,
        r##"rc=0
top.u[1] P=7
top.u[0] P=7
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ia2: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[1].w` [in top.u[1]] | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[0].w` [in top.u[0]] | errors=2 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.u[1] w=5 | top.u[0] w=5 | simulation ended (Finish) at time 10 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind wire/reg/memory `w' in `top.u[0]' | t.sv:3: error: Unable to bind wire/reg/memory `w' in `top.u[1]' | 2 error(s) during elaboration.
/// verilator: %Error: t.sv:3:35: Can't find definition of variable: 'w' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ia2() {
    check(
        "ia2",
        r##"// CELL-IA ia2: a parent variable read by BARE name inside an instance-array element (IEEE 23.9: illegal, a variable stops at the module boundary)
module sub;
  initial #1 $display("%m w=%0d", w);
endmodule
module top;
  logic [7:0] w = 8'd5;
  sub u[1:0] ();
  initial #10 $finish;
endmodule
"##,
        r##"rc=0
top.u[1] w=5
top.u[0] w=5
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ia7: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[1].w` [in top.u[1]] | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[0].w` [in top.u[0]] | errors=2 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 w=9 | simulation ended (Finish) at time 10 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Could not find variable ``w'' in ``top.u[0]'' | t.sv:3: error: Could not find variable ``w'' in ``top.u[1]'' | 2 error(s) during elaboration.
/// verilator: %Error: t.sv:3:14: Can't find definition of variable: 'w' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ia7() {
    check(
        "ia7",
        r##"// CELL-IA ia7: a parent variable WRITTEN by bare name inside an instance-array element (IEEE 23.9: illegal)
module sub;
  initial #1 w = 8'd9;
endmodule
module top;
  logic [7:0] w = 8'd5;
  sub u[1:0] ();
  initial #2 $display("w=%0d", w);
  initial #10 $finish;
endmodule
"##,
        r##"rc=0
w=9
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ia8: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:8:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[1].w` [in top.u[1]] | t.sv:8:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[0].w` [in top.u[0]] | errors=2 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.u[1] q=6 | top.u[0] q=6 | simulation ended (Finish) at time 10 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind wire/reg/memory `w' in `top.u[0]' | t.sv:3: error: Unable to elaborate r-value: (w)+(8'd1) | t.sv:3: error: Unable to bind wire/reg/memory `w' in `top.u[1]' | t.sv:3: error: Unable to elaborate r-value: (w)+(8'd1) | 4 error(s) during elaboration.
/// verilator: %Error: t.sv:3:18: Can't find definition of variable: 'w' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ia8() {
    check(
        "ia8",
        r##"// CELL-IA ia8: a parent net read by bare name in a child continuous assign, instance-array element (illegal, 23.9)
module sub;
  wire [7:0] q = w + 8'd1;
  initial #1 $display("%m q=%0d", q);
endmodule
module top;
  wire [7:0] w = 8'd5;
  sub u[1:0] ();
  initial #10 $finish;
endmodule
"##,
        r##"rc=0
top.u[1] q=6
top.u[0] q=6
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ia11: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:3:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `Q` value is not a constant: undefined name `P` is not a constant [in top.u[1]] | t.sv:3:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `Q` value is not a constant: undefined name `P` is not a constant [in top.u[0]] | errors=2 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.u[1] Q=8 | top.u[0] Q=8 | simulation ended (Finish) at time 2 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind parameter `P' in `top.u[0]' | t.sv:3: error: Unable to bind parameter `P' in `top.u[1]' | 2 error(s) during elaboration.
/// verilator: %Error: t.sv:3:22: Can't find definition of variable: 'P' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ia11() {
    check(
        "ia11",
        r##"// B3k plan1 None-arm: a child localparam folds a parent localparam by bare name (instance-array element) — 23.9: illegal
module sub;
  localparam int Q = P + 1;
  initial #1 $display("%m Q=%0d", Q);
endmodule
module top;
  localparam int P = 7;
  sub u[1:0] ();
  initial #2 $finish;
endmodule
"##,
        r##"rc=0
top.u[1] Q=8
top.u[0] Q=8
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ia12: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:3:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: generate-if condition is not a constant: undefined name `P` is not a constant [in top.u[1]] | t.sv:3:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: generate-if condition is not a constant: undefined name `P` is not a constant [in top.u[0]] | errors=2 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.u[1].g big | top.u[0].g big | simulation ended (Finish) at time 2 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind parameter `P' in `top.u[0]' | t.sv:3: error: Cannot evaluate genvar conditional expression: (P)>('sd3) | t.sv:3: error: Unable to bind parameter `P' in `top.u[0]' | t.sv:3: error: Cannot evaluate genvar conditional expression: (P)>('sd3) | t.sv:3: error: Unable to bind parameter `P' in `top.u[1]' | t.sv:3: error: Cannot evaluate genvar conditional expression: (P)>('sd3) | t.sv:3: error: Unable to bind parameter `P' in `top.u[1]' | t.sv:3: error: Cannot evaluate genvar conditional expression: (P)>('sd3) | 8 error(s) during elaboration.
/// verilator: %Error: t.sv:3:7: Can't find definition of variable: 'P' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ia12() {
    check(
        "ia12",
        r##"// B3k plan1 None-arm: a child generate-if on a parent localparam by bare name (instance-array element) — 23.9: illegal
module sub;
  if (P > 3) begin : g
    initial #1 $display("%m big");
  end else begin : g
    initial #1 $display("%m small");
  end
endmodule
module top;
  localparam int P = 7;
  sub u[1:0] ();
  initial #2 $finish;
endmodule
"##,
        r##"rc=0
top.u[1].g big
top.u[0].g big
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ie1: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 + 5.6.1 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\u[1].P` [in top.\u[1]] | errors=1 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.\u[1] P=7 | simulation ended (Finish) at time 10 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind wire/reg/memory `P' in `top.u[1]' | 1 error(s) during elaboration.
/// verilator: %Error: t.sv:3:35: Can't find definition of variable: 'P' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_ie1() {
    check(
        "ie1",
        r##"// X k6: a plain instance whose ESCAPED name holds `[` ; the child reads a parent localparam by bare name (IEEE 23.9: illegal)
module sub;
  initial #1 $display("%m P=%0d", P);
endmodule
module top;
  localparam int P = 7;
  sub \u[1] ();
  initial #10 $finish;
endmodule
"##,
        r##"rc=0
top.\u[1] P=7
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// l2_ifesc: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 + 5.6.1 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:5:8: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\i[1].w` [in top.\i[1]] | errors=1 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 q=6 | simulation ended (Finish) at time 2 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:3: error: Unable to bind wire/reg/memory `w' in `top.i[1]' | t.sv:3: error: Unable to elaborate r-value: (w)+(8'd1) | 2 error(s) during elaboration.
/// verilator: %Error: t.sv:3:18: Can't find definition of variable: 'w' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_l2_ifesc() {
    check(
        "l2_ifesc",
        r##"// B3k plan1 L2: a plain interface instance whose ESCAPED name holds `[` ; its body reads a parent net by bare name (23.9: illegal)
interface intf;
  wire [7:0] q = w + 8'd1;
endinterface
module top;
  wire [7:0] w = 8'd5;
  intf \i[1] ();
  initial #1 $display("q=%0d", \i[1] .q);
  initial #2 $finish;
endmodule
"##,
        r##"rc=0
q=6
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// ia9: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> right by
/// IEEE 1800-2017 6.10 + 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=0 | w=z | simulation ended (Finish) at time 2 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:7:7: warning[VITA-W2003] W-PARSE-IMPLICIT-NET: implicit net `top.u[1].w` inferred as a 1-bit wire (IEEE 1364-2005 §3.5); declare it explicitly, or use ``default_nettype none`` to make this an error [in top.u[1]] | t.sv:7:7: warning[VITA-W2003] W-PARSE-IMPLICIT-NET: implicit net `top.u[0].w` inferred as a 1-bit wire (IEEE 1364-2005 §3.5); declare it explicitly, or use ``default_nettype none`` to make this an error [in top.u[0]] | errors=0 warnings=3 notes=0
/// PRE (a69aa920 = e863a60f = this build): rc=0 w=9 | simulation ended (Finish) at time 2 | errors=0 warnings=1 notes=0
/// iverilog: w=z | t.sv:9: $finish called at 2 (1s)
/// verilator: %Warning-IMPLICIT: t.sv:3:10: Signal definition not found, creating implicitly: 'w' | %Warning-WIDTHTRUNC: t.sv:3:12: Operator ASSIGNW expects 1 bits on the Assign RHS, but Assign RHS's CONST '8'h9' generates 8 bits. | w=0
#[test]
fn walk_keeps_pre_ia9() {
    check(
        "ia9",
        r##"// B3k plan1 None-arm: a child's continuous assign DRIVES a parent net by bare name (instance-array element) — IEEE 6.10: an implicit net in the child ; the parent's w is not driven
module sub;
  assign w = 8'd9;
endmodule
module top;
  wire [7:0] w;
  sub u[1:0] ();
  initial #1 $display("w=%0d", w);
  initial #2 $finish;
endmodule
"##,
        r##"rc=0
w=9
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// n1_dotgen: right by IEEE 1800-2017 5.6.1 alone (Q-NETBIND U2, owner R9-13 U2-E): `\g ` IS `g`,
/// so the made iteration text `top.\g[0]` is gone and `w` is the module's. Owner R7-5 (2026-12-11)
/// kept PRE's `w=5` because B3k's walk is off ; that walk stays off -- this move is the lexer's,
/// not the walk's (B3k k1's 23.9 move stays with the B1b re-entry).
/// B3k k1 (6a78e60f): rc=0 | w=4 | simulation ended (Finish) at time 2 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | errors=0 warnings=1 notes=0
/// PRE (a69aa920 = e863a60f, and U1 89d5681b): rc=0 w=5 | simulation ended (Finish) at time 2 | errors=0 warnings=1 notes=0
/// iverilog: w=4 | t.sv:10: $finish called at 2 (1s)
/// verilator: w=4
#[test]
fn walk_keeps_pre_n1_dotgen() {
    check(
        "n1_dotgen",
        r##"// premise1 N1: l4_2ph's dotted escaped gen label beside an escaped gen-for `\g ` whose iteration text top.\g[0] is MADE and declares w=5
module top;
  int w = 4;
  for (genvar i = 0; i < 1; i++) begin : \g
    int w = 5;
  end
  for (genvar i = 0; i < 1; i++) begin : \g[0].h
    initial #1 $display("w=%0d", w);
  end
  initial #2 $finish;
endmodule
"##,
        r##"rc=0
w=4
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// iso_arr: PRE's answer, kept (owner R7-5, 2026-12-11: B3k's walk is off) ; wrong -> loud by
/// IEEE 1800-2017 23.9 is B3k k1's move, left to the B1b re-entry.
/// B3k k1 (6a78e60f): rc=1 | warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base | t.sv:2:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[1].W` [in top.u[1]] | t.sv:2:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u[0].W` [in top.u[0]] | errors=2 warnings=1 notes=0
/// The source is the cell text
/// crates/testdata/cells/AD/s589__g__c3__iso_arr.sv (md5 99ac91cb) byte for byte ; that cell's
/// `.expect` is read by no test, so this pin is the gate's only reader of its output.
/// PRE (a69aa920 = e863a60f = this build): rc=0 top.u[1] W=7 | top.u[0] W=7 | simulation ended (Finish) at time 2 | errors=0 warnings=1 notes=0
/// iverilog: t.sv:2: error: Unable to bind wire/reg/memory `W' in `top.u[0]' | t.sv:2: error: Unable to bind wire/reg/memory `W' in `top.u[1]' | 2 error(s) during elaboration.
/// verilator: %Error: t.sv:2:35: Can't find definition of variable: 'W' | %Error: Exiting due to 1 error(s)
#[test]
fn walk_keeps_pre_iso_arr() {
    check(
        "iso_arr",
        r##"module child (input logic [3:0] p);
  initial #1 $display("%m W=%0d", W);
endmodule
module top;
  localparam int W = 7;
  logic [7:0] bus = 8'hA5;
  child u[1:0] (.p(bus));
  initial #2 $finish;
endmodule
"##,
        r##"rc=0
top.u[1] W=7
top.u[0] W=7
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
    );
}

/// the twins of the moves, the cells whose walk agrees on both readings, the collisions, the C4 / C5 blocks and frames, and the redeclared inline-task block-local reported from inside its block chain (inline_task_locals.rs, L-2): PRE == B3k k1 == this build.
#[test]
fn walk_controls_keep_their_answer() {
    let cells: &[(&str, &str, &str)] = &[
        (
            "ia1c",
            r##"// CELL-IA ia1c: control — the same read inside a plain (non-array) instance
module sub;
  initial #1 $display("%m P=%0d", P);
endmodule
module top;
  localparam int P = 7;
  sub u ();
  initial #10 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u.P` [in top.u]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "ia2c",
            r##"// CELL-IA ia2c: control — plain instance
module sub;
  initial #1 $display("%m w=%0d", w);
endmodule
module top;
  logic [7:0] w = 8'd5;
  sub u ();
  initial #10 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u.w` [in top.u]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "ia7c",
            r##"// B3k plan1: control twin of g4 ia7 — a parent variable WRITTEN by bare name inside a PLAIN instance (IEEE 23.9: illegal)
module sub;
  initial #1 w = 8'd9;
endmodule
module top;
  logic [7:0] w = 8'd5;
  sub u ();
  initial #2 $display("w=%0d", w);
  initial #10 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:3:14: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u.w` [in top.u]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "ia8c",
            r##"// B3k plan1: control twin of g4 ia8 — a parent net read by bare name in a child continuous assign, PLAIN instance (23.9: illegal)
module sub;
  wire [7:0] q = w + 8'd1;
  initial #1 $display("%m q=%0d", q);
endmodule
module top;
  wire [7:0] w = 8'd5;
  sub u ();
  initial #10 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:8:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.u.w` [in top.u]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "ia11c",
            r##"// B3k plan1 None-arm: a child localparam folds a parent localparam by bare name (PLAIN instance) — 23.9: illegal
module sub;
  localparam int Q = P + 1;
  initial #1 $display("%m Q=%0d", Q);
endmodule
module top;
  localparam int P = 7;
  sub u ();
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:3:22: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `Q` value is not a constant: undefined name `P` is not a constant [in top.u]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "ia12c",
            r##"// B3k plan1 None-arm: a child generate-if on a parent localparam by bare name (PLAIN instance) — 23.9: illegal
module sub;
  if (P > 3) begin : g
    initial #1 $display("%m big");
  end else begin : g
    initial #1 $display("%m small");
  end
endmodule
module top;
  localparam int P = 7;
  sub u ();
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:3:7: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: generate-if condition is not a constant: undefined name `P` is not a constant [in top.u]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l2_ifplain",
            r##"// B3k plan1 control: the same read inside a PLAIN interface instance (23.9: illegal)
interface intf;
  wire [7:0] q = w + 8'd1;
endinterface
module top;
  wire [7:0] w = 8'd5;
  intf i ();
  initial #1 $display("q=%0d", i.q);
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:8: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.i.w` [in top.i]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "ia9c",
            r##"// B3k plan1 None-arm: a child's continuous assign DRIVES a parent net by bare name (PLAIN instance) — IEEE 6.10: an implicit net in the child ; the parent's w is not driven
module sub;
  assign w = 8'd9;
endmodule
module top;
  wire [7:0] w;
  sub u ();
  initial #1 $display("w=%0d", w);
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
w=z
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:7:7: warning[VITA-W2003] W-PARSE-IMPLICIT-NET: implicit net `top.u.w` inferred as a 1-bit wire (IEEE 1364-2005 §3.5); declare it explicitly, or use ``default_nettype none`` to make this an error [in top.u]
errors=0 warnings=2 notes=0
"##,
        ),
        (
            "ia3",
            r##"// CELL-IA ia3: legal twin — the parent localparam read by an UPWARD name `top.P` inside an instance-array element (IEEE 23.8)
module sub;
  initial #1 $display("%m P=%0d", top.P);
endmodule
module top;
  localparam int P = 7;
  sub u[1:0] ();
  initial #10 $finish;
endmodule
"##,
            r##"rc=0
top.u[1] P=7
top.u[0] P=7
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "ia4",
            r##"// CELL-IA ia4: legal twin — the child declares its own P ; the element must read its own (7 in parent, 3 in child)
module sub;
  localparam int P = 3;
  initial #1 $display("%m P=%0d", P);
endmodule
module top;
  localparam int P = 7;
  sub u[1:0] ();
  initial #10 $finish;
endmodule
"##,
            r##"rc=0
top.u[1] P=3
top.u[0] P=3
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "ie3",
            r##"// X k6 legal twin: escaped instance name holding `[`, child reads its own P
module sub;
  localparam int P = 3;
  initial #1 $display("%m P=%0d", P);
endmodule
module top;
  localparam int P = 7;
  sub \u[1] ();
  initial #10 $finish;
endmodule
"##,
            r##"rc=0
top.\u[1] P=3
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "gsame",
            r##"// B3k plan1 identity: the same label on both branches of one generate-if (LEGAL, 27.5) — two producers, one is instantiated
module top;
  localparam P = 1;
  if (P == 0) begin : g
    wire [7:0] x = 8'd1;
  end else begin : g
    wire [7:0] x = 8'd2;
  end
  initial #1 $display("x=%0d", g.x);
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
x=2
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "c6m",
            r##"// B3k plan1 Q3 control: a MODULE function's free name `w`, first called from a block that declares its own `w` (IEEE: the module's w -> r=9)
module top;
  int w = 7;
  function automatic int f(int a);
    int s;
    s = a + w;
    begin
      int x;
      x = 1;
      s = s + x;
    end
    return s;
  endfunction
  int r;
  initial begin
    begin
      int w = 3;
      r = f(1);
    end
    $display("c6m r=%0d", r);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=0
c6m r=9
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "p7_c5c",
            r##"module top;
  int w = 4;
  function int fg (input int a); int t; t = a + w; return t; endfunction
  initial begin #1 $display("r=%0d", fg (3)); $finish; end
endmodule
"##,
            r##"rc=0
r=7
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "l4_gen_c",
            r##"// B3k plan1 L4 control: the same generate block with a plain label
module top;
  int w = 4;
  if (1) begin : gh
    initial #1 $display("w=%0d", w);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
w=4
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "l4_genfor_c",
            r##"// B3k plan1 L4 control: the same generate-for block with a plain label
module top;
  int w = 4;
  for (genvar i = 0; i < 1; i++) begin : gh
    initial #1 $display("w=%0d i=%0d", w, i);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
w=4 i=0
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "l4_task_c",
            r##"// B3k plan1 L4 control: the same task with a plain name
module top;
  int w = 4;
  int r;
  task tu (input int a, output int o); int t; t = a + w; o = t; endtask
  initial begin #1 tu (3, r); $display("r=%0d", r); $finish; end
endmodule
"##,
            r##"rc=0
r=7
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "q2_join_fn",
            r##"// B3k ground Q2 (C5): nested scoped block-locals in a frame function (sibling outer `x`, sibling inner `y`) -> block_local_scope_prefix joins >= 2 `$blk$` segments ?
module top;
  function automatic int f(int a);
    int s;
    s = 0;
    begin
      int x;
      x = a + 1;
      s = s + x;
      begin
        int y;
        y = x + 1;
        s = s + y;
      end
    end
    begin
      int x;
      x = a + 2;
      s = s + x;
      begin
        int y;
        y = x + 2;
        s = s + y;
      end
    end
    return s;
  endfunction
  int r;
  initial begin
    r = f(1);
    $display("r=%0d", r);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=0
r=13
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "q2_join_static",
            r##"// B3k ground Q2 (C5): nested scoped blocks with static locals in a frame task -> block_wrap_prefix joins >= 2 segments (emit_frame_static_prologue) ?
module top;
  int r;
  task automatic t(input int a);
    begin
      int x = 3;
      r = r + x + a;
      begin
        int x = 5;
        r = r + x;
      end
    end
    begin
      int x = 11;
      r = r + x;
    end
  endtask
  initial begin
    r = 0;
    t(1);
    $display("r=%0d", r);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=0
r=20
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "q2_join_task",
            r##"// B3k ground Q2 (C5): the same nesting in an inlined (static) task -> inline_task_locals block_local_scope_prefix
module top;
  int r;
  task t(input int a);
    begin
      int x;
      x = a + 1;
      r = r + x;
      begin
        int y;
        y = x + 1;
        r = r + y;
      end
    end
    begin
      int x;
      x = a + 2;
      r = r + x;
      begin
        int y;
        y = x + 2;
        r = r + y;
      end
    end
  endtask
  initial begin
    r = 0;
    t(1);
    $display("r=%0d", r);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=0
r=13
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "q2_stored",
            r##"// B3k ground Q2 (C4): a block-local with a static initializer shadowing a module variable -> `$blk$` scope ; its init is replayed by flush_block_local_inits (elab.rs:362)
module top;
  int x = 1;
  initial begin
    begin
      int x = 7;
      $display("in x=%0d", x);
    end
    $display("out x=%0d", x);
  end
  initial #10 $finish;
endmodule
"##,
            r##"rc=0
in x=7
out x=1
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "q2_join_proc",
            r##"// B3k ground Q2 (C4/C5): nested scoped blocks with initialized locals in a module process (stored key with two `$blk$` segments ?)
module top;
  int x = 1;
  initial begin
    begin
      int x = 7;
      begin
        int x = 9;
        $display("inner x=%0d", x);
      end
      $display("mid x=%0d", x);
    end
    $display("out x=%0d", x);
  end
  initial #10 $finish;
endmodule
"##,
            r##"rc=0
inner x=9
mid x=7
out x=1
simulation ended (Finish) at time 10
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "pf_c5",
            r##"package pk;
  function automatic int f(int a);
    int s;
    s = 0;
    begin
      int x;
      x = a + 1;
      s = s + x;
    end
    begin
      int x;
      x = a + 2;
      s = s + x;
    end
    return s;
  endfunction
endpackage
module top;
  int y = 4;
  int r;
  initial begin
    begin
      int y = 9;
      r = pk::f(y);
    end
    $display("c5 r=%0d y=%0d", r, y);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=0
c5 r=21 y=4
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "pf_c5b",
            r##"package pk;
  function automatic int f(int a);
    int s;
    s = 0;
    begin
      int x;
      x = a + 1;
      s = s + x;
    end
    begin
      int x;
      s = s + x;
    end
    return s;
  endfunction
endpackage
module top;
  int y = 4;
  int r, q;
  initial begin
    begin
      int y = 9;
      r = pk::f(y);
    end
    q = pk::f(3);
    $display("c5b r=%0d q=%0d y=%0d", r, q, y);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=0
c5b r=10 q=4 y=4
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "c1L",
            r##"// B3k plan1 identity: implicit genblk1 + explicit genblk1, distinct declared names, no cross reference, no %m (LEGAL, 27.6)
module top;
  if (1) begin
    wire [7:0] x = 8'd9;
    initial #1 $display("x=%0d", x);
  end
  if (1) begin : genblk1
    wire [7:0] y = 8'd7;
    initial #1 $display("y=%0d", y);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
x=9
y=7
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "c2L",
            r##"// B3k plan1 identity: `\a.b` and `\a` -> `b`, distinct declared names, no cross reference, no %m (LEGAL, 5.6.1)
module sub;  wire [7:0] v = 8'd1; initial #1 $display("sub v=%0d", v); endmodule
module sub2; wire [7:0] q = 8'd2; initial #1 $display("sub2 q=%0d", q); endmodule
module mid; sub2 b (); endmodule
module top;
  sub \a.b ();
  mid \a ();
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
sub v=1
sub2 q=2
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "c6b",
            r##"// B3k plan1 Q3: a package function's FREE name `g` declared ONLY in the caller's block (IEEE 26.3 / 23.9: not visible to the package -> error)
package pk;
  function automatic int f(int a);
    int s;
    s = a + g;
    begin
      int x;
      x = 1;
      s = s + x;
    end
    return s;
  endfunction
endpackage
module top;
  int r;
  initial begin
    begin
      int g = 9;
      r = pk::f(1);
    end
    $display("c6b r=%0d", r);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:19:7: error[VITA-E3009] E-ELAB-UNSUPPORTED: package-scoped call `pk::f(...)` needs a body that references only its own formals/locals, same-package constants, variables and subroutines — this one names something else (a name the package does not declare, or a construct outside the subset); `import pk::*` and call `f` by its bare name instead [in top]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "c6b2",
            r##"// B3k plan1 Q3: a package function's FREE name `g` declared ONLY in the calling module (not in the package -> error)
package pk;
  function automatic int f(int a);
    int s;
    s = a + g;
    begin
      int x;
      x = 1;
      s = s + x;
    end
    return s;
  endfunction
endpackage
module top;
  int g = 100;
  int r;
  initial begin
    begin
      r = pk::f(1);
    end
    $display("c6b2 r=%0d", r);
    #1 $finish;
  end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:19:7: error[VITA-E3009] E-ELAB-UNSUPPORTED: package-scoped call `pk::f(...)` needs a body that references only its own formals/locals, same-package constants, variables and subroutines — this one names something else (a name the package does not declare, or a construct outside the subset); `import pk::*` and call `f` by its bare name instead [in top]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "cls2",
            r##"// B3k plan1 identity: two modules each declare their own class C (LEGAL) — one text `$class$C$m` for two classes
module a;
  class C; int v = 1; function int m(); return v; endfunction endclass
  C c;
  initial begin c = new; #1 $display("a %0d", c.m()); end
endmodule
module b;
  class C; int v = 2; function int m(); return v; endfunction endclass
  C c;
  initial begin c = new; #1 $display("b %0d", c.m()); end
endmodule
module top; a ua (); b ub (); initial #2 $finish; endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
error[VITA-E2001] E-DUP-UNIT: class `C` declared more than once
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "itl73",
            r##"// B3k L-2: inline_task_locals.rs:73 — a redeclared block-local of an inlined task, reported from inside the block's chain
module top;
  task t;
    integer x;
    begin
      integer x;
      integer x;
      x = 3;
      $display("x=%0d", x);
    end
  endtask
  initial t;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:7:15: error[VITA-E3009] E-ELAB-UNSUPPORTED: net/variable `top.$itask$t$L.$blk$166.x` redeclared (duplicate declaration) [in top.$itask$t$L.$blk$166]
errors=1 warnings=1 notes=0
"##,
        ),
    ];
    for (cell, src, want) in cells {
        check(cell, src, want);
    }
}

/// a dotted escaped segment: the text step's answer, which B3k k1 kept where some piece stops (NP-K2) and printed too where all its pieces continue (l4_2ph, c5_2ph): PRE == B3k k1 == this build.
#[test]
fn walk_keeps_pre_on_a_dotted_scope() {
    let cells: &[(&str, &str, &str)] = &[
        (
            "l4_gen",
            r##"// B3k plan1 L4: a generate-if block whose ESCAPED label holds `.`, its body reading a module variable (LEGAL: a generate block continues)
module top;
  int w = 4;
  if (1) begin : \g.h
    initial #1 $display("w=%0d", w);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:16: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].w` [in top.\g.h]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_genfor",
            r##"// B3k plan1 L4: a generate-for block whose ESCAPED label holds `.`, its body reading a module variable (LEGAL)
module top;
  int w = 4;
  for (genvar i = 0; i < 1; i++) begin : \g.h
    initial #1 $display("w=%0d i=%0d", w, i);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:16: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].w` [in top.\g.h[0]]
t.sv:5:16: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].i` [in top.\g.h[0]]
errors=2 warnings=1 notes=0
"##,
        ),
        (
            "l4_task",
            r##"// B3k plan1 L4: a task whose ESCAPED name holds `.`, its body reading a module variable (LEGAL: 23.9, a task continues to search the module)
module top;
  int w = 4;
  int r;
  task \t.u (input int a, output int o); int t; t = a + w; o = t; endtask
  initial begin #1 \t.u (3, r); $display("r=%0d", r); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:49: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.$itask$\t.u$L.w` [in top.$itask$\t.u$L]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "p7_c5",
            r##"module top;
  int w = 4;
  function int \f.g (input int a); int t; t = a + w; return t; endfunction
  initial begin #1 $display("r=%0d", \f.g (3)); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:3:43: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.$func$\f.g.w` [in top.$func$\f.g]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "c5_m",
            r##"// B3k plan1 L4 downstream: `%m` and a free name inside a function whose ESCAPED name holds `.` (LEGAL)
module top;
  int w = 4;
  function int \f.g (input int a); int t; t = a + w; $display("%m"); return t; endfunction
  initial begin #1 $display("r=%0d", \f.g (3)); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:4:43: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.$func$\f.g.w` [in top.$func$\f.g]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_gen_m",
            r##"// B3k plan1 L4 downstream: `%m` and a free name inside a generate-if block whose ESCAPED label holds `.` (LEGAL)
module top;
  int w = 4;
  if (1) begin : \g.h
    initial #1 $display("%m w=%0d", w);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:16: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].w` [in top.\g.h]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_task_m",
            r##"// B3k plan1 L4 downstream: `%m` and a free name inside a task whose ESCAPED name holds `.` (LEGAL)
module top;
  int w = 4;
  int r;
  task \t.u (input int a, output int o); int t; t = a + w; o = t; $display("%m"); endtask
  initial begin #1 \t.u (3, r); $display("r=%0d", r); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:49: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.$itask$\t.u$L.w` [in top.$itask$\t.u$L]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_gen_f",
            r##"// B3k plan1 L4 downstream: a function DECLARED inside a generate-if block whose ESCAPED label holds `.`, reading a module variable (LEGAL)
module top;
  int w = 4;
  if (1) begin : \g.h
    function int f(input int a); return a + w; endfunction
    initial #1 $display("f=%0d", f(3));
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:5:34: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].$func$h[0]$f.w` [in top.\g.h.$func$h[0]$f]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_gen_n",
            r##"// B3k plan1 L4 downstream: a NESTED generate-if inside a generate-if whose ESCAPED label holds `.`, the inner body reading both levels (LEGAL)
module top;
  int w = 4;
  if (1) begin : \g.h
    int v = 3;
    if (1) begin : k
      initial #1 $display("w=%0d v=%0d", w, v);
    end
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:7:18: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].k[0].w` [in top.\g.h.k]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_gen_h",
            r##"// B3k plan1 L4 downstream: a hierarchical read INTO a generate-if block whose ESCAPED label holds `.`, and the block reads a module variable (LEGAL)
module top;
  int w = 4;
  if (1) begin : \g.h
    int v;
    initial v = w + 1;
  end
  initial #1 $display("v=%0d", \g.h .v);
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:6:13: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].w` [in top.\g.h]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_ph",
            r##"// B3k plan1 L4 phantom HIT: an escaped generate label `\g.h` whose text prefix `top.\g` spells a REAL instance `\g` ; a free name in the block (LEGAL: top's w, IEEE 23.9)
module sub;
  int w = 5;
endmodule
module top;
  int w = 4;
  sub \g ();
  for (genvar i = 0; i < 1; i++) begin : \g.h
    initial #1 $display("w=%0d", w);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:9:16: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `top.\g.h[0].w` [in top.\g.h[0]]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "l4_2ph",
            r##"// B3k plan1 L4 two-step phantom: an escaped generate label `\g[0].h` that spells vita's own `[i].` path syntax ; a free name (LEGAL: top's w)
module top;
  int w = 4;
  for (genvar i = 0; i < 1; i++) begin : \g[0].h
    initial #1 $display("w=%0d", w);
  end
  initial #2 $finish;
endmodule
"##,
            r##"rc=0
w=4
simulation ended (Finish) at time 2
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
        (
            "c5_2ph",
            r##"// B3k plan1 L4 two-step phantom: a function whose ESCAPED name `\f.g[0]` ends in `[0]` ; a free name in its body (LEGAL: top's w)
module top;
  int w = 4;
  function int \f.g[0] (input int a); return a + w; endfunction
  initial begin #1 $display("r=%0d", \f.g[0] (3)); $finish; end
endmodule
"##,
            r##"rc=0
r=7
simulation ended (Finish) at time 1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
errors=0 warnings=1 notes=0
"##,
        ),
    ];
    for (cell, src, want) in cells {
        check(cell, src, want);
    }
}

/// a class method's body is lowered at the empty prefix (K4), where the walk stops: PRE == B3k k1 == this build.
#[test]
fn walk_stops_at_a_class_method() {
    let cells: &[(&str, &str, &str)] = &[
        (
            "p7_c3c",
            r##"module top;
  int w = 5;
  class C;
    function int m(); return w + 1; endfunction
  endclass
  C h;
  initial begin h = new; #1 $display("m=%0d", h.m()); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:4:23: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `$class$C$m.w` [in $class$C$m]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "p7_c3w",
            r##"module top;
  int w = 5;
  class \C[1] ;
    function int m(); return w + 1; endfunction
  endclass
  initial begin #1 $display("ok"); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:4:23: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `$class$\C[1]$m.w` [in $class$\C[1]$m]
errors=1 warnings=1 notes=0
"##,
        ),
        (
            "p7_c3wc",
            r##"module top;
  int w = 5;
  class C;
    function int m(); return w + 1; endfunction
  endclass
  initial begin #1 $display("ok"); $finish; end
endmodule
"##,
            r##"rc=1
warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base
t.sv:4:23: error[VITA-E3010] E-ELAB-UNRESOLVED-NAME: undeclared net/variable `$class$C$m.w` [in $class$C$m]
errors=1 warnings=1 notes=0
"##,
        ),
    ];
    for (cell, src, want) in cells {
        check(cell, src, want);
    }
}
