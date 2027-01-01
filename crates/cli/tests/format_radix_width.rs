//! A field width between `%` and `h`, `x`, `o` or `b` sizes the digits (IEEE 1800-2017
//! 21.2.1.3): the value is printed without its leading zeros (one digit stays), filled on
//! the left with zeros up to the width, and never cut. Verilator 5.054 agrees (x and z as
//! constant arguments, it has none in variables). Icarus Verilog 13.0 does not: it prints
//! every digit of the type and fills with blanks. The `-` flag is not in the clause.
//!
//! Each program's whole standard output is compared, on all three backends.
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run(src: &str, backend: &str) -> Output {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_rw_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend, "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    std::fs::remove_dir_all(&d).unwrap();
    out
}

fn prints(src: &str, expected: &str) {
    for backend in ["native", "interp", "vm"] {
        let out = run(src, backend);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stdout, expected, "--backend {backend}");
        assert!(
            out.status.success(),
            "--backend {backend}: {:?}",
            out.status
        );
    }
}

const WIDTHS: &str = r#"module top;
  logic [31:0] a; logic [7:0] b; logic [63:0] c; logic signed [7:0] s; logic o; logic [127:0] q; logic [199:0] w;
  initial begin
    a = 5; b = 5; c = 64'h1234; s = -3; o = 1; q = 128'h5; w = 200'h1_0000_0000_0000_0000_0000;
    // the three rows of the table in IEEE 1800-2017 21.2.1.3
    $display("T[%3h][%3h][%3h]", 32'h5, 32'h100, 32'h1234);
    $display("A[%1h][%2h][%3h][%7h][%8h][%9h][%12h]", a, a, a, a, a, a, a);
    $display("B[%1h][%2h][%3h][%6h][%02h][%06h]", b, b, b, b, b, b);
    $display("C[%4h][%8h][%08h][%016h][%18h][%018h]", c, c, c, c, c, c);
    $display("D[%02h][%02h][%2x]", 10, 255, 256);
    $display("E[%1h][%2h][%4h][%3o][%5o][%8b][%10b]", s, s, s, s, s, s, s);
    $display("F[%1b][%4b][%3h][%2o]", o, o, o, o);
    $display("G[%1h][%8h][%32h][%034h][%4b][%3o]", q, q, q, q, q, q);
    $display("H[%4h][%24h][%50h][%52h]", w, w, w, w);
    $display("I[%3b][%6b][%3o][%6o][%12o]", a, a, a, a, a);
    $display("J[%3H][%3X][%3O][%3B][%4X]", a, a, a, a, 32'hBEEF);
    a = 0; b = 0;
    $display("K[%1h][%3h][%8h][%10h][%1o][%3o][%1b][%4b]", a, a, a, a, a, a, a, a);
    $display("L[%1h][%2h][%3h]", b, b, b);
  end
endmodule
"#;

const WIDTHS_OUT: &str = r#"T[005][100][1234]
A[5][05][005][0000005][00000005][000000005][000000000005]
B[5][05][005][000005][05][000005]
C[1234][00001234][00001234][0000000000001234][000000000000001234][000000000000001234]
D[0a][ff][100]
E[fd][fd][00fd][375][00375][11111101][0011111101]
F[1][0001][001][01]
G[5][00000005][00000000000000000000000000000005][0000000000000000000000000000000005][0101][005]
H[100000000000000000000][000100000000000000000000][00000000000000000000000000000100000000000000000000][0000000000000000000000000000000100000000000000000000]
I[101][000101][005][000005][000000000005]
J[005][005][005][101][beef]
K[0][000][00000000][0000000000][0][000][0][0000]
L[0][00][000]
simulation ended (Quiescent) at time 0
"#;

const UNKNOWN: &str = r#"module top;
  logic [15:0] a; logic [31:0] x, z; logic [11:0] m; logic [8:0] n; logic u;
  initial begin
    a = 16'h00x5; x = 'x; z = 'z; m = 12'b0000_xxx1_0101; n = 9'b0_00z1_xxxz; u = 1'bx;
    $display("A[%1h][%2h][%3h][%4h][%6h]", a, a, a, a, a);
    $display("B[%1h][%3h][%8h][%10h]", x, x, x, x);
    $display("C[%1h][%3h][%8h][%10h]", z, z, z, z);
    $display("D[%1h][%3h][%5h][%3o][%6o][%4b][%14b]", m, m, m, m, m, m, m);
    $display("E[%1h][%4h][%1o][%5o][%1b][%12b]", n, n, n, n, n, n);
    $display("F[%1h][%4h][%3b][%2o]", u, u, u, u);
    $display("G[%3h][%3h]", 16'h000x, 16'h000z);
  end
endmodule
"#;

const UNKNOWN_OUT: &str = r#"A[x5][x5][0x5][00x5][0000x5]
B[xxxxxxxx][xxxxxxxx][xxxxxxxx][00xxxxxxxx]
C[zzzzzzzz][zzzzzzzz][zzzzzzzz][00zzzzzzzz]
D[X5][0X5][000X5][XX5][000XX5][xxx10101][000000xxx10101]
E[ZX][00ZX][XX][000XX][z1xxxz][000000z1xxxz]
F[x][000x][00x][0x]
G[00x][00z]
simulation ended (Quiescent) at time 0
"#;

const UNKNOWN_CONST: &str = r#"module top;
  initial begin
    $display("A[%1h][%2h][%3h][%4h][%6h][%h][%0h]", 16'h00x5, 16'h00x5, 16'h00x5, 16'h00x5, 16'h00x5, 16'h00x5, 16'h00x5);
    $display("B[%1h][%3h][%8h][%10h][%h][%0h]", 32'hx, 32'hx, 32'hx, 32'hx, 32'hx, 32'hx);
    $display("C[%1h][%3h][%8h][%10h][%0h]", 32'hz, 32'hz, 32'hz, 32'hz, 32'hz);
    $display("D[%1h][%3h][%5h][%3o][%6o][%4b][%14b][%0b][%0o]", 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101, 12'b0000_xxx1_0101);
    $display("E[%1h][%4h][%1o][%5o][%1b][%12b]", 9'b0_00z1_xxxz, 9'b0_00z1_xxxz, 9'b0_00z1_xxxz, 9'b0_00z1_xxxz, 9'b0_00z1_xxxz, 9'b0_00z1_xxxz);
    $display("F[%1h][%4h][%3b][%2o]", 1'bx, 1'bx, 1'bx, 1'bx);
    $display("G[%3h][%3h][%2h]", 16'h000x, 16'h000z, 16'h0x00);
  end
endmodule
"#;

const UNKNOWN_CONST_OUT: &str = r#"A[x5][x5][0x5][00x5][0000x5][00x5][x5]
B[xxxxxxxx][xxxxxxxx][xxxxxxxx][00xxxxxxxx][xxxxxxxx][xxxxxxxx]
C[zzzzzzzz][zzzzzzzz][zzzzzzzz][00zzzzzzzz][zzzzzzzz]
D[X5][0X5][000X5][XX5][000XX5][xxx10101][000000xxx10101][xxx10101][XX5]
E[ZX][00ZX][XX][000XX][z1xxxz][000000z1xxxz]
F[x][000x][00x][0x]
G[00x][00z][x00]
simulation ended (Quiescent) at time 0
"#;

const TYPES: &str = r#"typedef enum logic [11:0] {P = 12'h5, Q = 12'hABC} en;
typedef struct packed {logic [7:0] a; logic [7:0] b;} st;
typedef union packed {logic [15:0] u; st s;} un;
module top;
  en e; st t; un n; string s; byte y; shortint h; int i; longint l; integer g; bit k; logic [3:0][7:0] p;
  int q[$]; int d[string]; logic [15:0] arr[2];
  initial begin
    e = P; t = '{8'h0, 8'h9}; n.u = 16'h0042; s = "AB"; y = 8'h7; h = 16'h0070; i = -1; l = 3; g = 9; k = 1; p = 32'h0000_0c0d;
    q.push_back(10); d["a"] = 11; arr[1] = 16'h00f0;
    $display("A[%1h][%2h][%5h][%2h]", e, e, e, Q);
    $display("B[%1h][%2h][%6h][%2h]", t, t, t, t.b);
    $display("C[%2h][%5h]", n, n);
    $display("D[%2h][%6h][%2h][%6h]", s, s, "AB", "AB");
    $display("E[%1h][%3h][%2h][%5h]", y, y, h, h);
    $display("F[%4h][%10h][%2h][%18h][%2h][%3h]", i, i, l, l, g, k);
    $display("G[%4h][%2h][%3h]", p, p[1], p[3:1]);
    $display("H[%2h][%02h][%3h][%02h]", q[0], d["a"], arr[1], a_plus(3));
  end
  function automatic int a_plus(int v); return v + 1; endfunction
endmodule
"#;

const TYPES_OUT: &str = r#"A[5][05][00005][abc]
B[9][09][000009][09]
C[42][00042]
D[4142][004142][4142][004142]
E[7][007][70][00070]
F[ffffffff][00ffffffff][03][000000000000000003][09][001]
G[0c0d][0c][00c]
H[0a][0b][0f0][04]
simulation ended (Quiescent) at time 0
"#;

const PLACES: &str = r#"package pk;
  task automatic hex2(input logic [31:0] v, output string s); s = $sformatf("%02h", v); endtask
endpackage
class C;
  int v;
  function new(int x); v = x; endfunction
  task show(); $display("M[%3h]", v); endtask
endclass
interface ifc; logic [31:0] d; task automatic show(); $display("I[%3h]", d); endtask endinterface
module top;
  import pk::*;
  ifc u(); C c; string s, t, f; logic [31:0] a; logic [63:0] w; logic [39:0] p5; int fd;
  initial begin
    a = 32'h5; w = 64'h1234; fd = 1;
    $display("A[%3h]", a);      $displayb("B[%3h]", a);  $displayh("C[%3h]", a);  $displayo("D[%3h]", a);
    $write("E[%3h]\n", a);      $writeb("F[%3b]\n", a);  $writeh("G[%3h]\n", a);  $writeo("H[%3o]\n", a);
    $fdisplay(fd, "J[%3h]", a); $fwrite(fd, "K[%3h]\n", a); $fdisplayh(fd, "L[%3h]", a); $fwriteo(fd, "L[%3h]\n", a);
    $sformat(s, "[%3h]", a);    $display("N%s", s);
    $swrite(s, "[%3h]", a);     $display("O%s", s);
    s = $sformatf("[%3h]", a);  $display("P%s", s);
    f = "[%3h]"; $sformat(t, f, a); $display("Q%s", t);
    $display("R%s|%s", $sformatf("[%3h]", a), $sformatf("%08h", w));
    s = ""; for (int i = 9; i < 12; i++) s = {s, $sformatf("%02x", i)};
    $display("S[%s]", s);
    hex2(a, t); $display("T[%s]", t); hex2(32'h1ff, t); $display("T[%s]", t);
    c = new(10); c.show();
    u.d = 7; u.show();
    s = $sformatf("%02h", a); if (s == "05") $display("V equal"); else $display("V differs");
    $display("W[%3h]", a, "X[%3h]", a);
    $sformat(p5, "%2h", a); $display("Y[%s]", p5);
    fork $display("Z[%3h]", a); join
  end
  final $display("FINAL[%3h]", a);
endmodule
"#;

const PLACES_OUT: &str = r#"A[005]
B[005]
C[005]
D[005]
E[005]
F[101]
G[005]
H[005]
J[005]
K[005]
L[005]
L[005]
N[005]
O[005]
P[005]
Q[005]
R[005]|00001234
S[090a0b]
T[05]
T[1ff]
M[00a]
I[007]
V equal
W[005]X[005]
Y[   05]
Z[005]
FINAL[005]
simulation ended (Quiescent) at time 0
"#;

const LATER: &str = r#"module top;
  logic [31:0] a;
  initial begin
    a = 1; $monitor("MON t=%0t [%3h]", $time, a);
    $strobe("STR [%3h]", a);
    #1 a = 2; $fstrobe(1, "FSTR [%3h]", a);
    #1 a = 3;
    #1 $monitoroff; $finish;
  end
endmodule
"#;

const LATER_OUT: &str = r#"MON t=0 [001]
STR [001]
MON t=1 [002]
FSTR [002]
MON t=2 [003]
simulation ended (Finish) at time 3
"#;

const SEVERITY: &str = r#"module top;
  logic [31:0] a;
  localparam logic [31:0] P = 32'h5; localparam logic [63:0] Q = 64'h1234;
  $info("EL[%3h][%08h][%4o][%6b][%h][%0h]", P, Q, P, P, P, P);
  $warning("EW[%3h][%-3h][%-6h]", P, P, P);
  initial begin
    a = 5;
    $info("RI[%3h]", a); $warning("RW[%3h]", a);
    assert (a == 6) else $display("AD[%3h]", a);
    assert (a == 6) else $warning("AW[%3h]", a);
    #1 $error("RE[%3h]", a);
  end
endmodule
"#;

const SEVERITY_OUT: &str = r#"AD[005]
simulation ended (Quiescent) at time 1
"#;

const PROPERTY: &str = r#"module top;
  logic [31:0] a = 5; logic clk = 0;
  always #1 clk = ~clk;
  initial #4 $finish;
  ap: assert property (@(posedge clk) a == 6) else $display("AP[%3h]", a);
endmodule
"#;

const PROPERTY_OUT: &str = r#"AP[005]
AP[005]
simulation ended (Finish) at time 4
"#;

const FMTVAR: &str = r#"module top;
  string f; logic [31:0] a;
  initial begin
    a = 5; f = "A[%3h]";
    $display(f, a); $write(f, a); $display("");
  end
endmodule
"#;

const FMTVAR_OUT: &str = r#"A[005]
A[005]
simulation ended (Quiescent) at time 0
"#;

const EDGE: &str = r#"module top;
  logic [31:0] a; string s;
  initial begin
    a = 5;
    s = $sformatf("%70000h", a); $display("A %0d [%s][%s]", s.len(), s.substr(0, 1), s.substr(69998, 69999));
    $display("B[%00h][%000h][%0008h][%0h]", a, a, a, a);
    $display("C[%3h%3h][%%%3h]", a, a, a);
  end
endmodule
"#;

const EDGE_OUT: &str = r#"A 70000 [00][05]
B[5][5][00000005][5]
C[005005][%005]
simulation ended (Quiescent) at time 0
"#;

const STAYS: &str = r#"module top;
  logic [31:0] a; logic [7:0] b, x; logic signed [7:0] n; real r; string s; logic [63:0] c; int v; logic [15:0] h; wire w1; assign w1 = 1;
  initial begin
    a = 5; b = 5; x = 'x; n = -3; r = 2.5; s = "ab"; c = "hi";
    $display("A[%h][%0h][%x][%0x][%o][%0o][%b][%0b]", a, a, a, a, b, b, b, b);
    $display("B[%h][%0h][%h][%0h]", x, x, n, n);
    $display("C[%d][%0d][%3d][%03d][%12d][%-5d]", a, a, a, a, a, a);
    $display("D[%d][%0d][%5d][%05d][%d][%4d]", n, n, n, n, x, x);
    $display("E[%s][%5s][%0s][%-5s][%s][%4s][%0s]", s, s, s, s, c, c, c);
    $display("F[%c][%3c]", 8'h41, 8'h41);
    $display("G[%e][%f][%g][%8.2f][%08.2f][%10.3e][%-8.1f]", r, r, r, r, r, r, r);
    $display("H[%t][%0t][%5t]", $time, $time, $time);
    $display("I[%m]");
    $displayh(a, b); $displayo(b); $displayb(b); $displayh("J", a);
    v = $sscanf("1234", "%2h", h); $display("K %0d %h", v, h);
    v = $sscanf("0101", "%3b", h); $display("L %0d %h", v, h);
  end
endmodule
"#;

const STAYS_OUT: &str = r#"A[00000005][5][00000005][5][005][5][00000101][101]
B[xx][xx][fd][fd]
C[         5][5][  5][005][           5][5    ]
D[  -3][-3][   -3][-0003][  x][   x]
E[ab][   ab][ab][ab   ][      hi][  hi][hi]
F[A][  A]
G[2.500000e+00][2.500000][2.5][    2.50][00002.50][ 2.500e+00][2.5     ]
H[                   0][0][    0]
I[top]
0000000505
005
00000101
J00000005
K 1 0012
L 1 0002
simulation ended (Quiescent) at time 0
"#;

const LEFT: &str = r#"module top;
  logic [31:0] a; logic [7:0] b;
  initial begin
    a = 5; b = 5;
    $display("A[%-3h][%-8h][%-10h][%-3o][%-4b]", a, a, a, b, b);
    $display("B[%-2h][%-6h][%-6o][%-12b]", b, b, b, b);
  end
endmodule
"#;

const LEFT_OUT: &str = r#"A[00000005][00000005][00000005  ][005][00000101]
B[05][05    ][005   ][00000101    ]
simulation ended (Quiescent) at time 0
"#;

const VPU: &str = r#"module top;
  typedef struct packed {logic [3:0] a; logic [3:0] c;} t_t;
  logic [7:0] b; wire w; assign w = 1; int q[$]; t_t t;
  initial begin
    b = 8'h05; t = '{4'h1, 4'h2}; q = '{1, 2};
    #1 $display("A[%v]", w);
    $display("C[%u][%z]", b, b);
    $display("B[%p][%0p][%p]", b, b, q);
  end
endmodule
"#;

const VPU_OUT: &str = r#"A[St1]
C[][]
B[5]['h5]['{'h1, 'h2}]
simulation ended (Quiescent) at time 1
"#;

#[test]
fn width_sizes_the_digits() {
    prints(WIDTHS, WIDTHS_OUT);
}

#[test]
fn unknown_digits_are_digits() {
    prints(UNKNOWN, UNKNOWN_OUT);
    prints(UNKNOWN_CONST, UNKNOWN_CONST_OUT);
}

#[test]
fn every_kind_of_value() {
    prints(TYPES, TYPES_OUT);
}

#[test]
fn every_task_that_formats() {
    prints(PLACES, PLACES_OUT);
}

#[test]
fn strobe_and_monitor() {
    prints(LATER, LATER_OUT);
}

#[test]
fn messages() {
    for backend in ["native", "interp", "vm"] {
        let out = run(SEVERITY, backend);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stdout, SEVERITY_OUT, "--backend {backend}");
        // `$error` makes the run fail
        assert_eq!(out.status.code(), Some(1), "--backend {backend}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        for text in [
            "EL[005][00001234][0005][000101][00000005][5]",
            "EW[005][00000005][00000005]",
            "RI[005]",
            "RW[005]",
            "AW[005]",
            "RE[005]",
        ] {
            assert!(
                stderr.contains(text),
                "--backend {backend}: {text} in\n{stderr}"
            );
        }
    }
}

#[test]
fn assertion_action() {
    prints(PROPERTY, PROPERTY_OUT);
}

#[test]
fn format_in_a_variable() {
    prints(FMTVAR, FMTVAR_OUT);
}

#[test]
fn odd_widths() {
    prints(EDGE, EDGE_OUT);
}

/// What the rule does not touch: no width, width 0, `%d` `%s` `%c` `%e` `%f` `%g` `%t`
/// `%m` `%v` `%p` `%u` `%z`, `$sscanf` widths, and the `-` flag.
#[test]
fn other_formats_stay() {
    prints(STAYS, STAYS_OUT);
    prints(LEFT, LEFT_OUT);
    prints(VPU, VPU_OUT);
}
