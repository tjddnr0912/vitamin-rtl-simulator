//! Constants over a cast to an enum type (IEEE 1800-2017 §6.24.1, §11.6.1, §11.8): the value,
//! width and sign of an operator over `e_t'(x)`, what types an untyped parameter, what a
//! constant hides, and what stays refused because no width is known.
//!
//! Oracles: iverilog 13.0 and verilator 5.054. iverilog asserts on many of these designs, so a
//! test says which of the two its lines are from.
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Runs `src`, for at most 20 s.
fn run(src: &str) -> (String, String, Option<i32>) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_enumconst_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let file = |f: &str| std::fs::File::create(d.join(f)).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&d)
        .stdin(Stdio::null())
        .stdout(file("out"))
        .stderr(file("err"))
        .spawn()
        .expect("run vita");
    let end = Instant::now() + Duration::from_secs(20);
    let code = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s.code();
        }
        if Instant::now() > end {
            child.kill().unwrap();
            child.wait().unwrap();
            break None;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let read = |f: &str| std::fs::read_to_string(d.join(f)).unwrap();
    let r = (read("out"), read("err"), code);
    let _ = std::fs::remove_dir_all(&d);
    r
}

fn prints(src: &str, want: &[&str]) {
    let (out, err, code) = run(src);
    assert_eq!(code, Some(0), "{out}{err}");
    let got: Vec<&str> = out
        .lines()
        .filter(|l| !l.starts_with("simulation ended"))
        .collect();
    assert_eq!(got, want, "{err}");
}

/// An arm that is not taken, or a side `&&` does not need, is not read: the walks that know no
/// enum cast answer as they do without one. Both simulators.
#[test]
fn the_answer_without_the_cast_stays() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t; typedef enum logic [2:0] {X0, X1} x_t; typedef logic signed [2:0] v_t;
module top; parameter EN = 0; localparam P = EN ? u_t'(1) : -1; localparam M = EN ? u_t'(1) : ~8'h0; localparam Q = 1 ? 64'h8000_0000_0000_0000 : l_t'(1);
 localparam N = EN && (q_t'(3) > 1); localparam W = signed'(32'(int'(32'(5)))) + 1;
 initial begin $display("%h %0d %h %b %0d", P, $bits(P), M, P < 0, M); $display("%h %0d %0d %0d", Q, $bits(Q), N, W); end endmodule
"#,
        &[
            "ffffffff 32 ffffffff 0 4294967295",
            "8000000000000000 64 0 6",
        ],
    );
}

/// `signed'(32'(int'(32'(x))))` written out is four casts and folds beside a constant whose type is
/// inferred, which the fold of an enum cast does not read. Both simulators.
#[test]
fn a_written_cast_is_not_an_enum_cast() {
    prints(
        r#"module top; localparam N = 1.5 > 1; localparam int P = signed'(32'(int'(32'(5)))) + N; localparam Q = signed'(32'(int'(32'(5)))) + N; localparam R = N ? signed'(32'(int'(32'(5)))) : 7;
 initial $display("%0d %0d %0d", P, Q, R); endmodule
"#,
        &["6 6 5"],
    );
}

/// The arm that is not taken has no value the fold could name. Both simulators.
#[test]
fn an_arm_without_a_value_does_not_matter() {
    prints(
        r#"typedef enum {Q0} q_t; module top; localparam N = 1.5 > 1; localparam P = N ? 5 : q_t'(N); initial $display("%0d", P); endmodule
"#,
        &["5"],
    );
}

/// Width and sign of an untyped constant are those of the whole expression (IEEE 1800-2017
/// §6.20.2): `$signed`, `$unsigned`, `signed'`, a concatenation, `?:`, a comparison. Verilator.
#[test]
fn an_untyped_parameter_has_the_type_of_its_value() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t; typedef enum logic [2:0] {X0, X1} x_t; typedef logic signed [2:0] v_t;
module top; localparam P = $signed(u_t'(-5)) / 2; localparam int Q = P / 2; localparam R = {b_t'(-3), 1'b1}; localparam S = b_t'(3) * 2; localparam U = b_t'(-3) + 16'd1; localparam V = 1 ? b_t'(-1) : 16'sd0; localparam C = q_t'(-2) < 32'd1; localparam D = u_t'(-2) >>> 1;
 localparam SI = signed'(g_t'(16'hfffe)); localparam UN = $unsigned(b_t'(-2)); localparam CO = $signed(g_t'(-5)) + 1;
 initial begin $display("%0d %0d %b %0d", P, $bits(P), P < 0, Q); $display("%h %0d %h %0d %h %0d", R, $bits(R), S, $bits(S), U, $bits(U)); $display("%h %0d %h %0d %h %0d", V, $bits(V), C, $bits(C), D, $bits(D)); $display("%0d %0d %0d %0d %0d %0d", SI, $bits(SI), UN, $bits(UN), CO, $bits(CO)); end endmodule
"#,
        &[
            "-2 32 1 -1",
            "1fb 9 00000006 32 00fe 16",
            "ffff 16 0 1 7fffffff 32",
            "-2 16 254 8 -4 32",
        ],
    );
}

/// An operator over a cast is evaluated at the width of the declaration (§11.6.1): `-g_t'(5)`
/// over a 16-bit unsigned enum is 4294967291 there, and its remainder by 7 is 6. Verilator.
#[test]
fn the_value_at_the_declared_width() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t; typedef enum logic [2:0] {X0, X1} x_t; typedef logic signed [2:0] v_t;
module top; localparam int P = (-g_t'(5)) % 16'd7; localparam int Q = -g_t'(5); localparam shortint R = (-g_t'(5)) / 2; localparam longint W = b_t'(100) * b_t'(100); localparam int V = q_t'(-2) * 3;
 localparam logic [79:0] Z = q_t'(-2) + 0; localparam logic [79:0] Y = u_t'(-2) + 1; logic [(g_t'(20) - 16'd13):0] r; if (b_t'(-1) + 1 == 0) begin : g initial #1 $display("cond"); end
 initial begin $display("%0d %0d %0d %0d %0d", P, Q, R, W, V); $display("%h %h %0d", Z, Y, $bits(r)); end endmodule
"#,
        &[
            "6 -5 -3 10000 -6",
            "fffffffffffffffffffe 000000000000ffffffff 8",
            "cond",
        ],
    );
}

/// A call has its function's declared type (`int unsigned` is unsigned) and an element its
/// array's. Verilator.
#[test]
fn the_type_of_a_call_and_an_element() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t; typedef enum logic [2:0] {X0, X1} x_t; typedef logic signed [2:0] v_t;
function automatic int unsigned fu(int x); return x; endfunction
function automatic byte fb(int x); return x; endfunction
module top; localparam P = q_t'(-2) / fu(5); localparam int Q = q_t'(7) + fb(200); localparam R = b_t'(1) + fb(3); localparam i_t A [0:1] = '{i_t'(5), i_t'(-6)}; localparam E = A[1] + b_t'(2); localparam F = q_t'(fb(200)); localparam G = q_t'(fu(1) + 3) + 1;
 initial begin $display("%0d %0d %0d %0d %0d", P, $bits(P), Q, R, $bits(R)); $display("%0d %0d %0d %0d", E, $bits(E), F, G); end endmodule
"#,
        &["858993458 32 -49 4 8", "-4 32 -56 5"],
    );
}

/// A constant typed by an enum cast is read with that type in the next one (§11.8.2). Verilator.
#[test]
fn the_type_is_a_fact_for_the_next_constant() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t; typedef enum logic [2:0] {X0, X1} x_t; typedef logic signed [2:0] v_t;
module top; localparam P = ~q_t'(0); localparam [63:0] S = P | 64'd0; localparam N = -b_t'(5); localparam [31:0] M = N + 16'd0; localparam K = u_t'(1) + 1; localparam [63:0] KK = -K;
 initial $display("%h %h %0d %h", S, M, $bits(N), KK); endmodule
"#,
        &["00000000ffffffff 000000fb 8 fffffffffffffffe"],
    );
}

/// A cast in the range of a formal, a variable or the result of a constant function: the range is an
/// expression of its own inside the call. Both simulators.
#[test]
fn a_range_in_a_function_called_as_a_constant() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef logic [q_t'(2):0] w_t;
module top;
function automatic int formal(input logic [q_t'(2):0] x); return x; endfunction
function automatic int sformal(input logic signed [q_t'(2):0] x); return x; endfunction
function automatic int named(input w_t x); return x; endfunction
function automatic int sum(input logic [q_t'(1)+q_t'(1):0] x); return x; endfunction
function automatic int local_v(int x); logic [q_t'(2):0] r; r = x; return r; endfunction
function automatic int two(int x); logic [3:0][q_t'(2):0] r; r = x; return r; endfunction
function automatic logic [q_t'(2):0] result(int x); return x; endfunction
function automatic int def(input logic [q_t'(2):0] x = 9); return x; endfunction
localparam A = formal(9); localparam B = sformal(5); localparam C = named(9); localparam D = sum(9);
localparam E = local_v(9); localparam F = two(16383); localparam G = result(9); localparam H = def();
localparam [79:0] W = formal(9) + 80'd1;
logic [result(12):0] v;
initial begin $display("%0d %0d %0d %0d", A, B, C, D); $display("%0d %0d %0d %0d", E, F, G, H); $display("%0d %0d", W, $bits(v)); end
endmodule
"#,
        &["1 -3 1 1", "1 4095 1 1", "2 5"],
    );
}

/// The type of a default that is an enum cast goes with the default (§6.20.2). Both simulators.
#[test]
fn an_override_replaces_the_type_of_the_default() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t; typedef enum logic [2:0] {X0, X1} x_t; typedef logic signed [2:0] v_t;
module a #(parameter P = q_t'(5), parameter int id = 1); localparam A = P[6:4]; initial #(id) $display("%h %0d %0d", P, $bits(P), A); endmodule
module d #(parameter P = b_t'(5)); localparam C = {P, P}; initial #4 $display("%h %0d", C, $bits(C)); endmodule
module d2 #(parameter P = b_t'(5) + 1); localparam C = {P, P}; initial #5 $display("%h %0d", C, $bits(C)); endmodule
module top; a #(.P(100)) u1(); d #(.P(16'h1234)) u4(); d2 #(.P(16'h1234)) u5(); a #(.P(8'd100), .id(2)) u6(); endmodule
"#,
        &["00000064 32 6", "64 8 6", "12341234 32", "12341234 32"],
    );
}

/// An override whose type nothing states (a call, `|` or `?:` over calls) over a default that is a
/// written cast: the width is the cast's, and right here by that. Both simulators.
#[test]
fn a_call_over_a_default_that_is_a_written_cast() {
    prints(
        r#"function automatic longint fl(input int n); return 64'h1_0000_0000 * (n + 1); endfunction
function automatic byte fb(input int n); return n - 5; endfunction
module a #(parameter P = longint'(5), parameter int id = 0); initial #(id) $display("%0d: %h %0d", id, P, $bits(P)); endmodule
module b #(parameter P = 64'(0), parameter int id = 0); localparam A = P[34:32]; initial #(id) $display("%0d: %h %0d %0d", id, P, $bits(P), A); endmodule
module c #(parameter P = byte'(5), parameter int id = 0); initial #(id) $display("%0d: %h %0d %b", id, P, $bits(P), P < 0); endmodule
module g #(parameter P = 64'(0)); if (P > 64'hFFFF_FFFF) begin : t initial #9 $display("big"); end else begin : f initial #9 $display("small"); end endmodule
module top; a #(fl(2), 1) u1(); a #(fl(2) | fl(3), 2) u2(); a #(1 ? fl(2) : fl(3), 3) u3(); b #(fl(2), 4) u4(); b #(fl(2) | fl(3), 5) u5(); b #(1 ? fl(2) : fl(3), 6) u6(); c #(fb(2), 7) u7(); c #(1 ? fb(2) : fb(3), 8) u8(); g #(fl(2)) u9(); endmodule
"#,
        &[
            "1: 0000000300000000 64",
            "2: 0000000700000000 64",
            "3: 0000000300000000 64",
            "4: 0000000300000000 64 3",
            "5: 0000000700000000 64 7",
            "6: 0000000300000000 64 3",
            "7: fd 8 1",
            "8: fd 8 1",
            "big",
        ],
    );
}

/// The same override over a default that is, or holds, an enum cast: the default's own value does
/// not size or sign it. Both simulators.
#[test]
fn a_call_over_a_default_that_is_an_enum_cast() {
    prints(
        r#"typedef enum {Q0} q_t; typedef enum longint {L0} l_t; typedef enum bit [63:0] {W0} w_t; typedef enum logic [2:0] {X0} x_t;
function automatic int fi(input int n); return n; endfunction
function automatic longint fl(input int n); return 64'h1_0000_0000 * (n + 1); endfunction
function automatic int unsigned fu(input int unsigned n); return n; endfunction
module a #(parameter P = l_t'(5)); initial #1 $display("%0d %b", P, P == 64'h3_0000_0000); endmodule
module b #(parameter P = q_t'(5) + 1); initial #2 $display("%0d %b", P, P == 64'h3_0000_0000); endmodule
module c #(parameter P = $clog2(q_t'(9))); initial #3 $display("%0d", P); endmodule
module d #(parameter P = w_t'(5)); initial #4 $display("%0d", P); endmodule
module e #(parameter EN = 0, parameter P = EN ? q_t'(5) : 1); initial #5 $display("%0d %b", P, P < 0); endmodule
module f #(parameter P = x_t'(5)); initial #6 $display("%0d %0d", P, $bits(P)); endmodule
module top; a #(.P(fl(2))) u1(); b #(.P(fl(2))) u2(); c #(.P(fl(2))) u3(); d #(.P(fl(2))) u4(); e #(.P(fu(32'hffff_fff0))) u5(); f #(.P(fi(100))) u6(); endmodule
"#,
        &[
            "12884901888 1",
            "12884901888 1",
            "12884901888",
            "12884901888",
            "4294967280 0",
            "100 32",
        ],
    );
}

/// `enum bit [63:0]` is no `enum longint`: a value with bit 63 set has a condition, an operator and
/// a real over it, as a vector type's has. Both simulators.
#[test]
fn a_cast_to_a_64_bit_vector_enum() {
    prints(
        r#"typedef enum bit [63:0] {W0, W1} w_t; typedef enum bit signed [63:0] {S0, S1} s_t;
module top; if (w_t'(-1)) begin : a initial #1 $display("a"); end if (~w_t'(5)) begin : b initial #2 $display("b"); end if (s_t'(-1)) begin : c initial #3 $display("c"); end if (~s_t'(5)) begin : d initial #4 $display("d"); end
 if (!w_t'(-1)) begin : e initial #5 $display("wrong"); end else begin : f initial #5 $display("e"); end if (w_t'(-1) > 5) begin : g initial #6 $display("f"); end if (s_t'(-1) > 5) begin : h initial #7 $display("wrong"); end else begin : i initial #7 $display("g"); end
 localparam real R = w_t'(-1); localparam real S = s_t'(-1); localparam w_t T = ~w_t'(5); initial #8 $display("%f %f %h", R, S, T); endmodule
"#,
        &[
            "a",
            "b",
            "c",
            "d",
            "e",
            "f",
            "g",
            "18446744073709551616.000000 -1.000000 fffffffffffffffa",
        ],
    );
}

/// A fill in an enum cast has the enum's width (§5.7.1), and `$signed` and `$unsigned` keep it
/// (§11.7). Beside the cast it takes the width of the region. Verilator; iverilog alike on A to E,
/// each in a program of its own.
#[test]
fn a_fill_in_a_cast_under_a_signing_call() {
    prints(
        r#"typedef enum shortint unsigned {G0} g_t; typedef enum byte {Y0} y_t; typedef enum {Q0} q_t; typedef enum longint unsigned {M0} m_t;
module top; localparam A = $signed(g_t'('1)); localparam B = $unsigned(y_t'('1)); localparam C = $signed(q_t'('1)); localparam D = $signed(m_t'('1)); localparam E = y_t'('1) | '1; localparam F = 0 ? q_t'(5) : '1 & 4'h7;
 initial begin $display("%h %0d %b", A, $bits(A), A < 0); $display("%h %0d %b", B, $bits(B), B < 0); $display("%h %0d %b", C, $bits(C), C < 0); $display("%h %0d %b", D, $bits(D), D < 0); $display("%h %0d %b", E, $bits(E), E < 0); $display("%h", F); end endmodule
"#,
        &[
            "ffff 16 1",
            "ff 8 0",
            "ffffffff 32 1",
            "ffffffffffffffff 64 1",
            "ff 8 0",
            "00000007",
        ],
    );
}

/// Where a block variable of a function hides another name of it, the fold of an enum cast runs
/// no constant call: which elaboration is the design is decided by the calls it ran
/// (`respell.rs`). A constant that needs the call is refused (both simulators: 7), what has
/// a value without the cast keeps it, and in a unit without such a function the call runs.
#[test]
fn a_call_where_a_block_variable_hides_a_name() {
    const PK: &str = r#"
package pk;
  typedef enum {BA, BB, BC} e_t;
  function automatic int f(input int n, input int x);
    @B@ if (x == 0) return n + 1; return 50 + x;
  endfunction
  function automatic int u(input int n, input int x);
    logic [7:0] q; @B@ if (x == 0) return n + q; return 50 + x;
  endfunction
endpackage
module s #(parameter int ID = 0, parameter P = 1);
  initial #(ID) $display("%0d %0d %0d", ID, P, $bits(P));
endmodule
module top;
  localparam int K = pk::f(6, @X@);
  localparam J = 1 ? 5 : pk::u(6, pk::e_t'(0));
  s #(2, 0 ? pk::e_t'(pk::u(6, 0)) : 1) a();
  initial #1 $display("1 %0d %0d", K, J);
endmodule
"#;
    let hides = PK.replace("@B@", "begin int x; x = 2; end");
    prints(&hides.replace("@X@", "0"), &["1 7 5", "2 1 32"]);
    let (out, err, code) = run(&hides.replace("@X@", "pk::e_t'(0)"));
    assert_eq!((&*out, code), ("", Some(1)), "{err}");
    assert!(err.contains("VITA-E3009"), "{err}");
    let hides_none = PK.replace("@B@", "").replace("@X@", "pk::e_t'(0)");
    prints(&hides_none, &["1 7 5", "2 1 32"]);
}

/// A constant walk that ends at an enum cast leaves no doubt behind about an operand it took
/// before: neither where the cast's fold answers, nor where an override replaces the
/// default it was. `pk::f` reads its own formal. The first is verilator's (iverilog asserts),
/// the second both simulators'.
#[test]
fn a_walk_that_ends_at_an_enum_cast_leaves_no_doubt() {
    const PK: &str = r#"
package pk;
  typedef enum {BA, BB, BC} e_t;
  function automatic int f(input int n, input int x);
    begin int x; x = 2; end if (x == 0) return n + 1; return 50 + x;
  endfunction
  function automatic longint fl(input int n); return 64'sd3 << (30 + n); endfunction
endpackage
"#;
    let run = |rest: &str, want: &[&str]| prints(&format!("{PK}{rest}"), want);
    run(
        r#"module top;
  localparam int K = pk::f(6, 0);
  localparam longint J = (32'hffffffff + 32'd1) + pk::e_t'(0);
  initial #1 $display("1 %0d %0d", K, J);
endmodule
"#,
        &["1 7 4294967296"],
    );
    run(
        r#"module s #(parameter int ID = 0, parameter P = (32'hffffffff + 32'd1) + pk::e_t'(0));
  initial #(ID) $display("%0d %0d", ID, P);
endmodule
module top;
  localparam int K = pk::f(6, 0);
  s #(2, pk::fl(2)) b();
  initial #1 $display("1 %0d", K);
endmodule
"#,
        &["1 7", "2 12884901888"],
    );
}

/// The type of an override that is an enum cast comes with its own range: with the 8 bits of a
/// default like `byte'(9)` beside it, `P | 64'd0` sign-extended. Verilator (iverilog gives a
/// cast's sum one bit more).
#[test]
fn an_enum_override_does_not_keep_the_range_of_the_default() {
    let modules = r#"typedef enum {Q0} q_t; typedef enum byte {B0} b_t; typedef enum shortint {H0} h_t; typedef enum longint {L0} l_t;
module a #(parameter P = byte'(9), parameter int ID = 0)(); localparam [63:0] A = P | 64'd0; initial #(ID) $display("%0d: %h %0d", ID, A, $bits(P)); endmodule
module b #(parameter P = 8'(9), parameter int ID = 0)(); localparam [63:0] A = P | 64'd0; initial #(ID) $display("%0d: %h %0d", ID, A, $bits(P)); endmodule
module c #(parameter P = $clog2(300), parameter int ID = 0)(); localparam [63:0] A = P | 64'd0; initial #(ID) $display("%0d: %h %0d", ID, A, $bits(P)); endmodule
"#;
    let want = [
        "00000000fffffffc 32",
        "00000000000000fb 8",
        "00000000fffffffc 32",
        "ffffffffffffffff 64",
        "00000000fffffffb 32",
    ];
    let want: Vec<String> = (1..=20)
        .map(|n| format!("{n}: {}", want[(n - 1) % 5]))
        .collect();
    let mut top = String::from("module top;\n");
    let ovr = [
        "q_t'(5) - 9",
        "b_t'(-2) - b_t'(3)",
        "h_t'(-2) * 2",
        "l_t'(-2) + 1",
        "q_t'(-5)",
    ];
    for (i, m) in ["a", "b", "c"].iter().enumerate() {
        for (j, x) in ovr.iter().enumerate() {
            let n = i * 5 + j + 1;
            top += &format!("{m} #({x}, {n}) u{n}();\n");
        }
    }
    for (j, x) in ovr.iter().enumerate() {
        let n = 16 + j;
        top += &format!("a #(.ID({n})) u{n}(); defparam u{n}.P = {x};\n");
    }
    let want: Vec<&str> = want.iter().map(String::as_str).collect();
    prints(&format!("{modules}{top}endmodule\n"), &want);
}

/// Without an enum cast an override is typed as before it: it brings its own sign, and a
/// default's written cast still sizes what the override does not state. Both simulators (the
/// last line verilator).
#[test]
fn an_override_without_an_enum_cast_is_typed_as_before() {
    prints(
        r#"typedef logic signed [11:0] ps_t;
module m #(parameter unsigned P = 12'd5)(); if (P > 100) begin initial $display("big %0d %0d", P, $bits(P)); end else begin initial $display("small %0d %0d", P, $bits(P)); end endmodule
module top; m #(.P(ps_t'(-3) >>> 1)) u(); endmodule
"#,
        &["big 4094 12"],
    );
    prints(
        r#"module lf #(parameter P = 3)(); initial $display("lf %h %0d", {P, 4'h0}, $bits(P)); endmodule
module m #(parameter P = int'(5))(); lf #(.P(P | 0)) u(); endmodule
module d #(parameter Q = longint'(10))(); m #(.P(Q | 0)) u(); endmodule
module top; function automatic int fi(input int i); return i; endfunction d #(.Q(fi(7))) u(); endmodule
"#,
        &["lf 000000070 32"],
    );
    prints(
        r#"typedef logic signed [2:0] d_t; typedef logic [6:0] pv_t;
module m #(parameter P = 3, parameter int ID = 0)(); initial #(ID) $display("%0d: %h %0d", ID, P, $bits(P)); endmodule
module d2 #(parameter Q = pv_t'(32'hFFFF_FFF0), parameter int ID = 0)(); m #(.P(Q >> 1), .ID(ID)) u(); endmodule
module d4 #(parameter Q = 32'd5, parameter int ID = 0)(); m #(.P(Q >> 1), .ID(ID)) u(); endmodule
module top; localparam int NT = -5; d2 #(.Q(NT | d_t'('1)), .ID(2)) u2(); d4 #(.Q(d_t'(-1) + 1 - 3), .ID(6)) u6(); endmodule
"#,
        &["2: 7fffffff 32", "6: 7ffffffe 32"],
    );
}

/// A generate-case label over an enum cast that has no `i64` value is compared by its bits; it was
/// passed over, and `default` was taken. Verilator (the first both).
#[test]
fn a_generate_case_label_over_an_enum_cast() {
    prints(
        r#"typedef enum longint unsigned {M} m_t; typedef enum byte {Y} y_t; typedef enum byte unsigned {Z} z_t; typedef enum logic [7:0] {V} v_t;
module top;
localparam P1 = m_t'('1); case (P1) m_t'('1): initial #1 $display("A"); default: initial #1 $display("wrong"); endcase
localparam P2 = $unsigned(-m_t'(5)); case (P2) $unsigned(-m_t'(5)): initial #2 $display("B"); default: initial #2 $display("wrong"); endcase
localparam P3 = y_t'(200) + v_t'(100); case (P3) y_t'(200) + v_t'(100): initial #3 $display("C"); default: initial #3 $display("wrong"); endcase
localparam P4 = y_t'(200) + 8'd100; case (P4) y_t'(200) + 8'd100: initial #4 $display("D"); default: initial #4 $display("wrong"); endcase
case (P4) 45, y_t'(200) + 8'd101: initial #5 $display("wrong"); y_t'(200) + 8'd99, 7: initial #5 $display("wrong"); default: initial #5 $display("E"); endcase
case (8'd44) y_t'(200) + 8'd100: initial #6 $display("F"); default: initial #6 $display("wrong"); endcase
endmodule
"#,
        &["A", "B", "C", "D", "E", "F"],
    );
    // A label wider than the expression, and labels of the other sign. Verilator.
    prints(
        r#"typedef enum longint unsigned {M0} m_t; typedef enum longint {L0} l_t; typedef enum int {I0} i_t;
module a #(parameter P = 8'hff)(); case (P) m_t'('1): initial $display("a ones"); default: initial $display("a other"); endcase endmodule
module b #(parameter int P = -1)(); case (P) m_t'('1): initial #1 $display("b ones"); default: initial #1 $display("b other"); endcase endmodule
module c #(parameter int P = -1)(); case (P) 128'(l_t'(-1)): initial #2 $display("c ones"); default: initial #2 $display("c other"); endcase endmodule
module d #(parameter logic [63:0] P = '1)(); case (P) m_t'('1): initial #3 $display("d ones"); default: initial #3 $display("d other"); endcase endmodule
module f #(parameter longint P = -1)(); case (P) m_t'('1): initial #4 $display("f ones"); default: initial #4 $display("f other"); endcase endmodule
module g #(parameter int P = -1)(); case (P) 128'(i_t'(-1)): initial #5 $display("g ones"); default: initial #5 $display("g other"); endcase endmodule
module top; a a(); b b(); c c(); d d(); f f(); g g(); endmodule
"#,
        &["a other", "b other", "c ones", "d ones", "f ones", "g ones"],
    );
}

/// The expression and all the labels of a generate `case` are one region: as long as the longest
/// of them, a label behind the one that hits too, and signed if all are (§12.5). Both simulators,
/// but `h` (iverilog keeps 8 bits).
#[test]
fn a_generate_case_over_enum_casts_is_one_region() {
    prints(
        r#"typedef enum byte unsigned {Z0} z_t; typedef enum byte {Y0} y_t; typedef enum logic {O0} o_t;
module top; localparam logic [15:0] MASK = 16'hFFFB; localparam z_t SZ = z_t'(-1);
case (MASK) ~z_t'(4): initial #1 $display("wrong"); 0: initial #1 $display("wrong"); default: initial #1 $display("a"); endcase
case (MASK) 0: initial #2 $display("wrong"); ~z_t'(4): initial #2 $display("wrong"); default: initial #2 $display("b"); endcase
case (9'd388) z_t'(30) * z_t'(30), 7: initial #3 $display("wrong"); default: initial #3 $display("c"); endcase
case (-16'sd200) y_t'(-100) + y_t'(-100): initial #4 $display("wrong"); 16'd7: initial #4 $display("wrong"); default: initial #4 $display("d"); endcase
case (SZ) 0: initial #5 $display("wrong"); ~o_t'(0): initial #5 $display("wrong"); default: initial #5 $display("e"); endcase
case (MASK) ~z_t'(4), "abc": initial #6 $display("wrong"); default: initial #6 $display("f"); endcase
case (8'hFB) ~z_t'(4): initial #7 $display("g"); 8'd0: initial #7 $display("wrong"); default: initial #7 $display("wrong"); endcase
case (MASK) ~z_t'(4): initial #8 $display("h"); 16'd0: initial #8 $display("wrong"); default: initial #8 $display("wrong"); endcase
endmodule
"#,
        &["a", "b", "c", "d", "e", "f", "g", "h"],
    );
    // One unsigned label makes all unsigned, and a label that a number would hit does not. Verilator.
    prints(
        r#"typedef enum shortint {H0} h_t; typedef enum byte {Y0} y_t; typedef enum byte unsigned {Z0} z_t; typedef enum {Q0, Q1, Q2} q_t; typedef enum longint {L0} l_t;
module top; localparam longint SL = -1; localparam int SI = -1; localparam logic [31:0] SW = 32'hFFFF_FFFF;
case (SL) h_t'(-1): initial #1 $display("wrong"); 64'd7: initial #1 $display("wrong"); default: initial #1 $display("a"); endcase
case (0) 32'd7: initial #2 $display("wrong"); ~y_t'(-1): initial #2 $display("wrong"); default: initial #2 $display("b"); endcase
case (SI) y_t'(-1): initial #3 $display("wrong"); 32'd7: initial #3 $display("wrong"); default: initial #3 $display("c"); endcase
case (SI) z_t'(-1): initial #4 $display("wrong"); y_t'(-1): initial #4 $display("wrong"); default: initial #4 $display("d"); endcase
case (SI) y_t'(-1): initial #5 $display("e"); default: initial #5 $display("wrong"); endcase
case (SW) q_t'(-1): initial #6 $display("f"); default: initial #6 $display("wrong"); endcase
case (9'd256) z_t'(255) + z_t'(1): initial #7 $display("g"); 7: initial #7 $display("wrong"); default: initial #7 $display("wrong"); endcase
case (0) q_t'(-1) + 32'd1, 64'd9: initial #8 $display("wrong"); default: initial #8 $display("h"); endcase
case (0) q_t'(-1) + 32'd1: initial #9 $display("i"); default: initial #9 $display("wrong"); endcase
case (SL) '1: initial #10 $display("j"); q_t'(3): initial #10 $display("wrong"); default: initial #10 $display("wrong"); endcase
case (q_t'(1)) Q2: initial #11 $display("wrong"); Q1: initial #11 $display("k"); default: initial #11 $display("wrong"); endcase
case (l_t'(-5)) q_t'(-7) + 2: initial #12 $display("l"); default: initial #12 $display("wrong"); endcase
endmodule
"#,
        &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"],
    );
    // No cast to an enum: each label is compared by number, as before. Iverilog; Verilator takes the
    // unsigned label into account (backlog `gen-case-i64-compare`).
    prints(
        r#"module top; localparam longint SL = -1;
case (SL) shortint'(-1): initial #1 $display("by number"); 64'd7: initial #1 $display("wrong"); default: initial #1 $display("by region"); endcase
endmodule
"#,
        &["by number"],
    );
    // Over a genvar. Both simulators.
    prints(
        r#"typedef enum {IDLE, RUN, DONE} st_t; module top; genvar i;
for (i = 0; i < 4; i = i + 1) begin : g case (st_t'(i)) IDLE: initial #(i) $display("%0d idle", i); st_t'(1): initial #(i) $display("%0d run", i); DONE: initial #(i) $display("%0d done", i); default: initial #(i) $display("%0d other", i); endcase end
endmodule
"#,
        &["0 idle", "1 run", "2 done", "3 other"],
    );
}

/// An expression that vita gives no size (a constant computed over a call, a cast to an enum over
/// such a constant, a string parameter, an unsized number that needs more bits than the others
/// have): a `case` that ran before one of its expressions could hold an enum cast answers as it did. A
/// label where such a cast is read is passed over, and the others are compared by number. Verilator
/// (iverilog asserts).
#[test]
fn a_generate_case_that_ran_with_something_without_a_size() {
    prints(
        r#"typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t; typedef enum byte {Y0} y_t; typedef enum shortint {H0} h_t; typedef enum int unsigned {U0} u_t; typedef enum time {T0} t_t; typedef enum bit {B0} b_t;
module m #(parameter S = "X")(); case (-1) y_t'(-1): initial #7 $display("wrong"); default: initial #7 $display("g"); S: initial #7 $display("wrong"); endcase endmodule
module top #(parameter type T = int, parameter type B = byte, parameter type W = logic [39:0]);
function automatic int f(input int a); return a; endfunction
function automatic logic [63:0] fu(input int a); return a; endfunction
localparam P = f(9) + 0; localparam N = f(-1) + 0; localparam U = ~fu(0); localparam EN = 1; localparam string E = "";
localparam S = integer'(268435456) <<< 64'h4;
case (9) (1 ? T'(9) : q_t'(0) + 0): initial #1 $display("a"); default: initial #1 $display("wrong"); endcase
case (9) (EN ? P : q_t'(0) + 0): initial #2 $display("b"); default: initial #2 $display("wrong"); endcase
case (N) (1 ? -1 : z_t'(0)): initial #3 $display("c"); default: initial #3 $display("wrong"); endcase
case (byte'(-3)) -8'd3: initial #4 $display("d"); B'(5): initial #4 $display("wrong"); y_t'(9): initial #4 $display("wrong"); default: initial #4 $display("wrong"); endcase
case (U) q_t'(-1): initial #5 $display("wrong"); default: initial #5 $display("e"); endcase
case (~W'(0)) q_t'(-1): initial #6 $display("wrong"); default: initial #6 $display("f"); endcase
m #(.S("IDL")) u();
case (65535) E: initial #8 $display("wrong"); h_t'(65535) + 0: initial #8 $display("wrong"); default: initial #8 $display("h"); endcase
case (-100) 4294967296: initial #9 $display("wrong"); u_t'(-100): initial #9 $display("wrong"); default: initial #9 $display("i"); endcase
case (S) t_t'(4), ~(32'shFFFFFFFE ^ b_t'(1)): initial #10 $display("wrong"); S: initial #10 $display("j"); 80'sh1: initial #10 $display("wrong"); default: initial #10 $display("wrong"); endcase
endmodule
"#,
        &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"],
    );
    // The constants are 3 and 4294967295; the arm with a cast is not taken.
    prints(
        r#"typedef enum int unsigned {U0} u_t; typedef enum longint unsigned {M0} m_t; typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t;
module top;
function automatic int f(input int a); return a; endfunction
function automatic int unsigned g(input int a); return a; endfunction
localparam W = f(2) + 1; localparam U = g(-1) + 0; localparam int EN = 1;
case (64'hFFFFFFFFFFFFFFFF) m_t'(U): initial #1 $display("wrong"); default: initial #1 $display("a"); endcase
case (32'd0) u_t'(U / 2): initial #2 $display("wrong"); default: initial #2 $display("b"); endcase
case (EN ? W : q_t'(7) + 0) 5: initial #4 $display("wrong"); 3: initial #4 $display("d"); default: initial #4 $display("wrong"); endcase
case (EN ? 9 : q_t'(7) + 0) W: initial #5 $display("wrong"); 9: initial #5 $display("e"); default: initial #5 $display("wrong"); endcase
case (EN ? 9 : q_t'(7) + 0) W: initial #6 $display("wrong"); z_t'(5) + 0: initial #6 $display("wrong"); default: initial #6 $display("f"); endcase
endmodule
"#,
        &["a", "b", "d", "e", "f"],
    );
}

/// Such a `case` reads a label with a cast in the arm that is not taken as it did: by the number of
/// the other arm, under a `$rtoi` over a real operator too, and without the sign of the cast
/// (`-16'(…)` is no 3). Verilator.
#[test]
fn a_generate_case_without_sizes_and_the_cast_in_the_arm_not_taken() {
    prints(
        r#"typedef enum longint {L0} l_t; typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t;
module m #(parameter int EN = 1)(); function automatic int f(input int a); return a; endfunction localparam W = f(2) + 1; localparam byte KB = -3; localparam byte unsigned KU = 9;
case (W) $rtoi(1.0 * (EN ? 3 : 16'(q_t'(0)))): initial #1 $display("a"); 3: initial #1 $display("b"); default: initial #1 $display("other"); endcase
case (W) -16'(EN ? KB : l_t'(0)): initial #2 $display("a"); (EN ? 3 : (z_t'(0) + 1)) / 1: initial #2 $display("b"); default: initial #2 $display("other"); endcase
case (W + 0) EN ? 3 : q_t'(0) + 1: initial #3 $display("a"); W: initial #3 $display("b"); default: initial #3 $display("other"); endcase
endmodule
module top; m u(); endmodule
"#,
        &["a", "b", "a"],
    );
}

/// In a design with an enum cast among its constants a constant has the type of its text beside the
/// recorded one, which is no fact over a call: a guess, the default's under an override, or the sign
/// that the declaration states. The `case` compared by number or by that type, and took another
/// branch or refused. Both simulators.
#[test]
fn a_generate_case_reads_a_constant_by_the_type_of_its_text() {
    let modules = r#"typedef enum int {IDLE, RUN, HALT} st_t; typedef enum byte {Y0} y_t; typedef enum int unsigned {U0} u_t; typedef enum longint {L0} l_t; typedef enum shortint {H0} h_t;
module dec #(parameter MODE = 0, parameter SPECIAL = 9, parameter int ID = 0)(); case (MODE) SPECIAL: initial #(ID) $display("%0d special", ID); st_t'(1): initial #(ID) $display("%0d run", ID); default: initial #(ID) $display("%0d other", ID); endcase endmodule
module leaf #(parameter P = 5, parameter int ID = 0)(); case (P) u_t'(-3): initial #(ID) $display("%0d A", ID); default: initial #(ID) $display("%0d D", ID); endcase endmodule
module mid #(parameter P = 5, parameter int ID = 0)(); leaf #(.P(P), .ID(ID)) u(); endmodule
module sc #(parameter P = 5, parameter int ID = 0)(); case (u_t'(-3)) P: initial #(ID) $display("%0d A", ID); default: initial #(ID) $display("%0d D", ID); endcase endmodule
"#;
    prints(
        &format!(
            r#"{modules}module top;
function automatic int f(input int a); return a; endfunction function automatic byte fb(input int a); return a; endfunction
function automatic shortint fs(input int a); return a; endfunction function automatic int unsigned fu(input int a); return a; endfunction
localparam MODE = st_t'(1); localparam st_t TYPED = st_t'(1); localparam W = f(7) + 1; localparam K = st_t'(2); localparam P = fb(-1) | fb(0); localparam T = f(2) + 1; localparam L = fu(-5);
case (MODE) st_t'(1): initial #1 $display("1 run"); W: initial #1 $display("1 W"); default: initial #1 $display("1 other"); endcase
case (TYPED) st_t'(1): initial #2 $display("2 run"); W: initial #2 $display("2 W"); default: initial #2 $display("2 other"); endcase
case (2) st_t'(K): initial #3 $display("3 halt"); W: initial #3 $display("3 W"); default: initial #3 $display("3 other"); endcase
case (y_t'(-3)) -8'd3: initial #4 $display("4 A"); P: initial #4 $display("4 B"); default: initial #4 $display("4 D"); endcase
case (y_t'(3)) 16'd3: initial #5 $display("5 A"); u_t'(T): initial #5 $display("5 B"); endcase
case (L) l_t'(-5): initial #6 $display("6 A"); default: initial #6 $display("6 D"); endcase
dec #(.MODE(st_t'(1)), .ID(7)) a(); dec #(.MODE(st_t'(1)), .SPECIAL(f(9)), .ID(8)) b(); dec #(.MODE(f(9)), .ID(9)) c();
mid #(.P(fs(-3)), .ID(10)) d(); mid #(.P(fu(-3)), .ID(11)) e(); sc #(.P(fs(-3)), .ID(12)) g(); sc #(.P(f(-3)), .ID(13)) h();
endmodule
"#
        ),
        &[
            "1 run",
            "2 run",
            "3 halt",
            "4 A",
            "5 A",
            "6 D",
            "7 run",
            "8 run",
            "9 special",
            "10 D",
            "11 A",
            "12 D",
            "13 A",
        ],
    );
    // A stated sign: 200 as eight signed bits is no 200 in sixteen.
    prints(
        r#"typedef enum shortint {H0} h_t;
module top; localparam signed Q = 8'd200; case (Q) h_t'(200): initial #1 $display("A"); default: initial #1 $display("D"); endcase
localparam logic [7:0] B = 200; localparam signed R = B; case (R) h_t'(-56): initial #2 $display("A"); default: initial #2 $display("D"); endcase
endmodule
"#,
        &["D", "A"],
    );
}

/// A `case` without an enum cast beside a constant over one: by the types as well. Both simulators.
#[test]
fn a_generate_case_without_an_enum_cast_beside_one() {
    prints(
        r#"typedef enum longint {L0} l_t; typedef enum {Q0} q_t;
module top; parameter int EN = 1; localparam LIVE = q_t'(1); localparam byte KB = -3; localparam unsigned P = EN ? KB : l_t'(1); localparam logic [7:0] B = 253; localparam W = 8'd200;
case (P) KB: initial #1 $display("1 A"); default: initial #1 $display("1 D"); endcase
case (P) 253: initial #2 $display("2 A"); default: initial #2 $display("2 D"); endcase
case (KB) B: initial #3 $display("3 A"); 9: initial #3 $display("3 B"); default: initial #3 $display("3 D"); endcase
case (W) 8'sd3, -8'sd56: initial #4 $display("4 A"); default: initial #4 $display("4 D"); endcase
endmodule
"#,
        &["1 D", "2 D", "3 A", "4 A"],
    );
}

/// The same for the constants of a package, read by its name, an import, a wildcard, and by its own
/// later constants, and for those of the unit. Both simulators.
#[test]
fn a_generate_case_reads_a_package_constant_by_the_type_of_its_text() {
    prints(
        r#"package pk; typedef enum {Q0} q_t; function automatic shortint fs(input int a); return a; endfunction localparam byte KB = -3; localparam unsigned U = KB; localparam signed S = 8'd200; localparam V = U; endpackage
localparam unsigned UU = pk::KB;
module n; import pk::U; import pk::S; typedef enum {Z0} q_t; case (U) q_t'(253): initial #1 $display("1 A"); default: initial #1 $display("1 D"); endcase case (S) q_t'(-56): initial #2 $display("2 A"); default: initial #2 $display("2 D"); endcase endmodule
module w; import pk::*; case (V) q_t'(253): initial #3 $display("3 A"); default: initial #3 $display("3 D"); endcase case (S) q_t'(200): initial #4 $display("4 A"); default: initial #4 $display("4 D"); endcase endmodule
module top; case (pk::U) pk::q_t'(253): initial #5 $display("5 A"); default: initial #5 $display("5 D"); endcase case (UU) pk::q_t'(253): initial #6 $display("6 A"); default: initial #6 $display("6 D"); endcase
localparam X = pk::V; case (X) pk::q_t'(-3): initial #7 $display("7 A"); default: initial #7 $display("7 D"); endcase n a(); w b(); endmodule
"#,
        &["1 A", "2 A", "3 A", "4 D", "5 A", "6 A", "7 D"],
    );
}

/// The same in a `case` over an enum cast, which was refused and is: the size of such an expression
/// decides what the others are. Both simulators run them.
#[test]
fn a_generate_case_over_an_enum_cast_and_something_without_a_size() {
    for (src, at) in [
        // a call in a design where a block variable of a routine hides another name
        (
            r#"package pk; function automatic int g(input int n, input int x); begin int x; x = 2; end if (x == 0) return n + 1; return 50 + x; endfunction endpackage module top; localparam P = pk::g(2, 0) | 0;
case (y_t'(3)) P: initial $display("1"); default: initial $display("3"); endcase endmodule
"#,
            "3:16",
        ),
        (
            r#"module top;
case (u_t'(4)) $unsigned('0): initial $display("1"); u_t'(6) & ~2: initial $display("2"); endcase endmodule
"#,
            "3:16",
        ),
        // a real is no operand of an enum cast here
        (
            r#"module top;
case (y_t'(3)) 16'd4: initial $display("1"); u_t'(3.0): initial $display("2"); endcase endmodule
"#,
            "3:46",
        ),
        (
            r#"module top;
case (y_t'(-1)) 'hF00000000: initial $display("1"); 16'shFFFF: initial $display("2"); endcase endmodule
"#,
            "3:17",
        ),
        (
            r#"module m #(parameter S = "X")();
case (l_t'("IDL")) S: initial $display("1"); endcase endmodule module top; m #(.S("IDL")) u(); endmodule
"#,
            "3:20",
        ),
    ] {
        let src = format!("typedef enum byte {{Y0}} y_t; typedef enum int unsigned {{U0}} u_t; typedef enum longint {{L0}} l_t;\n{src}");
        let (out, err, code) = run(&src);
        assert_eq!(code, Some(1), "{src}{out}{err}");
        let want = format!("t.sv:{at}: error[VITA-E3009]");
        assert!(
            err.contains(&want) && err.contains("has no size here"),
            "{src}{err}"
        );
    }
}

/// An untyped constant has the type and the value of one fold: a negative constant in the arm that
/// is taken is extended by the sign of both arms, 4294967293 beside an unsigned enum of 64 bits. A
/// sign that the declaration states is the constant's. In a module, a package, an interface, a
/// generate block and an override; iverilog.
#[test]
fn an_untyped_constant_with_the_cast_in_the_arm_not_taken() {
    prints(
        r#"typedef enum longint unsigned {M0} m_t; typedef enum longint {L0} l_t; typedef enum int unsigned {U0} u_t; typedef enum shortint unsigned {H0} h_t; typedef enum {Q0} q_t; typedef enum shortint {S0} s_t;
package pk; localparam int KI = -3; localparam PP = 1 ? KI : m_t'(250); localparam LIVE = q_t'(1); endpackage
interface ii #(parameter P = 1, parameter R = 1 ? pk::KI : m_t'(1))(); localparam S = 0 ? m_t'(1) : pk::KI; initial #3 $display("i %0d %0d %0d", P, R, S); endinterface
module c #(parameter P = 1, parameter R = 1 ? pk::KI : m_t'(1), parameter unsigned U = 1 ? pk::KI : q_t'(1))(); initial #2 $display("c %0d %0d %0d %0d", P, R, U, U > 5); endmodule
module top;
localparam int KI = -3; localparam byte KB = -3; localparam int EN = 1;
localparam A = EN ? KI : m_t'(250); localparam B = EN ? KI : {m_t'(1), 8'd0}; localparam C = EN ? KB : h_t'(1); localparam signed D = EN ? KI : m_t'(250); localparam unsigned E = EN ? KI : q_t'(250); localparam unsigned F = EN ? KB : l_t'(1); localparam signed G = EN ? KB : h_t'(1); localparam H = EN ? KB : s_t'(1);
initial begin $display("%0d %0d %0d %0d", A, B, C, D); $display("%0d %0d %0d %0d", E, F, G, H); $display("%0d %0d %0d %0d %0d %0d %0d %0d", $bits(A), $bits(B), $bits(C), $bits(D), $bits(E), $bits(F), $bits(G), $bits(H)); $display("%0d %0d %0d %0d %0d %0d", A > 5, C > 5, D > 5, E > 5, F > 5, H > 5); $display("%0d %0d", pk::PP, longint'(A)); end
c #(.P(EN ? KI : m_t'(250))) u(); c w(); ii #(.P(A)) x();
if (A == 64'd4294967293) initial #4 $display("eq"); else initial #4 $display("ne");
if (E > 5) begin : g localparam L = EN ? KI : m_t'(2); logic [(L >> 28):0] r; initial #5 $display("r %0d %0d", $bits(r), L); end
endmodule
"#,
        &[
            "4294967293 4294967293 253 4294967293",
            "4294967293 18446744073709551613 253 -3",
            "64 72 16 64 32 64 16 16",
            "1 1 1 1 1 0",
            "4294967293 4294967293",
            "c 4294967293 4294967293 4294967293 1",
            "c 1 4294967293 4294967293 1",
            "i 4294967293 4294967293 4294967293",
            "eq",
            "r 16 4294967293",
        ],
    );
}

/// A constant of a declared type takes the type of both arms too, wherever it stands: the other arm of
/// `EN ? KB : u_t'(5)` makes a negative `KB` unsigned. Both simulators, with vector types.
#[test]
fn a_declared_constant_with_the_cast_in_the_arm_not_taken() {
    prints(
        r#"typedef enum int unsigned {U0} u_t; typedef enum longint unsigned {M0} m_t; typedef enum byte unsigned {Z0} z_t; typedef enum longint {L0} l_t;
package pk; localparam byte KB = -3; localparam int PP = 1 ? KB : u_t'(5); localparam LIVE = u_t'(1); endpackage
module c #(parameter int P = 1, parameter int ID = 0)(); initial #(ID) $display("%0d %0d", ID, P); endmodule
module cl #(parameter longint P = 1, parameter int ID = 0)(); initial #(ID) $display("%0d %0d", ID, P); endmodule
interface bus #(parameter int ID = 0)(); localparam byte KB = -3; localparam longint P = !ID ? u_t'(5) : KB; initial #(ID) $display("%0d %0d", ID, P); endinterface
module top; localparam byte KB = -3; localparam int KI = -7; localparam EN = 1;
localparam int A = EN ? KB : u_t'(5); initial #1 $display("1 %0d", A);
localparam longint B = EN ? KI : m_t'(7); localparam logic [71:0] W = EN ? KB : z_t'(5); initial #2 $display("2 %0d %h", B, W);
localparam logic [15:0] C = (EN ? KB : z_t'(5)) >>> 1; initial #3 $display("3 %h", C);
localparam real R = EN ? KB : u_t'(5); localparam real R64 = -(EN ? 8'd3 : m_t'(5)); initial #4 $display("4 %f %f", R, R64);
initial #5 $display("5 %0d", pk::PP);
if (1) begin : g localparam int G = EN ? KB : z_t'(5); initial #6 $display("6 %0d", G); end
c #(.P(EN ? KB : u_t'(5)), .ID(7)) i7(); cl #(.ID(8)) i8(); defparam i8.P = EN ? KB : u_t'(5); bus #(.ID(9)) i9();
if ((EN ? KB : u_t'(5)) > 5) initial #10 $display("10 T"); else initial #10 $display("10 F");
localparam int U = EN ? KB : u_t'(5); localparam int D = (EN ? KI : u_t'(2)) / 2; initial #11 $display("11 %0d %0d", U + 1, D);
endmodule
"#,
        &[
            "1 253",
            "2 4294967289 0000000000000000fd",
            "3 007e",
            "4 253.000000 18446744073709551616.000000",
            "5 253",
            "6 253",
            "7 253",
            "8 253",
            "9 253",
            "10 T",
            "11 254 2147483644",
        ],
    );
}

/// A cast to a type parameter has the size and sign of the type that the instance has, and `$rtoi(…)`
/// and `$bits` of a net those of an `integer`. A long unsized number does not matter where another
/// expression is as long. Both simulators.
#[test]
fn a_generate_case_over_a_cast_to_a_type_parameter() {
    prints(
        r#"typedef enum int unsigned {U0} u_t; typedef enum byte unsigned {Z0} z_t; typedef enum {Q0} q_t; typedef enum longint {L0} l_t; typedef enum longint unsigned {M0} m_t; typedef enum byte {Y0} y_t;
module top #(parameter type T = int); localparam int OFS = -8; localparam int KI = -7; localparam logic [15:0] MASK = 16'hFFFB; localparam byte B = -3;
case (OFS / 4) -2: initial #1 $display("a"); z_t'(1): initial #1 $display("wrong"); default: initial #1 $display("wrong"); endcase
case (9) z_t'(T'(9)): initial #2 $display("b"); default: initial #2 $display("wrong"); endcase
case ($rtoi(4.0)) q_t'(6) & ~2: initial #5 $display("e"); default: initial #5 $display("wrong"); endcase
case (MASK) $rtoi(9.0): initial #6 $display("wrong"); ~z_t'(4): initial #6 $display("wrong"); default: initial #6 $display("f"); endcase
case (y_t'(-1)) $rtoi(9.0): initial #7 $display("wrong"); 16'shFFFF: initial #7 $display("g"); default: initial #7 $display("wrong"); endcase
case (l_t'(5000000000)) 5000000000: initial #8 $display("h"); default: initial #8 $display("wrong"); endcase
case (z_t'(9)) z_t'(T'(9)): initial #9 $display("i"); default: initial #9 $display("wrong"); endcase
case (255) z_t'(T'(-1)): initial #10 $display("j"); default: initial #10 $display("wrong"); endcase
case (1) ^q_t'(T'(7)): initial #11 $display("k"); default: initial #11 $display("wrong"); endcase
case (7) {q_t'(T'(7))}: initial #12 $display("l"); default: initial #12 $display("wrong"); endcase
case (KI) m_t'($rtoi(-7.0)): initial #13 $display("wrong"); default: initial #13 $display("m"); endcase
case (KI) m_t'(T'(-7)): initial #14 $display("wrong"); default: initial #14 $display("n"); endcase
case (l_t'(-7)) m_t'(T'(-7)): initial #15 $display("o"); default: initial #15 $display("wrong"); endcase
case (9) B ** 2: initial #16 $display("p"); u_t'(1): initial #16 $display("wrong"); default: initial #16 $display("wrong"); endcase
case (9) (B ** 2) + 0: initial #17 $display("q"); u_t'(1): initial #17 $display("wrong"); default: initial #17 $display("wrong"); endcase
case (q_t'(6)) q_t'({1'b0, z_t'(5)} + T'(1)): initial #18 $display("r"); default: initial #18 $display("wrong"); endcase
case (q_t'(255)) q_t'(T'(0) | z_t'(-1 * T'(1))): initial #19 $display("s"); default: initial #19 $display("wrong"); endcase
endmodule
"#,
        &[
            "a", "b", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
        ],
    );
    // Verilator (iverilog asserts).
    prints(
        r#"typedef enum int unsigned {U0} u_t; typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t;
module m #(parameter P = 0)(); case (P) {1'd0, z_t'(-1)}: initial #4 $display("d"); default: initial #4 $display("wrong"); endcase endmodule
module w #(parameter P = 0)(); m #(.P(P)) u(); endmodule
module top #(parameter type T = int); localparam int x = 9;
function automatic int f(input int x); f = x; endfunction
case (0) u_t'(-1) + $rtoi(1.0): initial #1 $display("a"); default: initial #1 $display("wrong"); endcase
case (5) f(q_t'(T'(5))): initial #2 $display("b"); default: initial #2 $display("wrong"); endcase
case (9'd256) z_t'(255) + $rtoi(1.0): initial #3 $display("c"); default: initial #3 $display("wrong"); endcase
w #(z_t'(255)) u();
endmodule
"#,
        &["a", "b", "c", "d"],
    );
    // Four instances with other types, eight lines each. Verilator (iverilog asserts).
    prints(
        r#"typedef enum int unsigned {U0} u_t; typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t; typedef enum byte {Y0} y_t;
module m #(parameter type T = int, parameter type B = logic [7:0], parameter type L = logic [39:0], parameter int N = 0)(); wire [3:0] n;
case (32'hFFFFFFFF) u_t'(~L'(0) >> 16): initial #(N+1) $display("a"); default: initial #(N+1) $display("other"); endcase
case (32'hFFFFFFFF) u_t'(~B'(0)): initial #(N+2) $display("b"); default: initial #(N+2) $display("other"); endcase
case (8'd255) u_t'(~B'(0)): initial #(N+3) $display("c"); default: initial #(N+3) $display("other"); endcase
case (32'd2147483647) u_t'(-B'(1)) >> 1: initial #(N+4) $display("d"); default: initial #(N+4) $display("other"); endcase
case (y_t'(-1)) T'(9): initial #(N+5) $display("wrong"); 16'shFFFF: initial #(N+5) $display("e"); default: initial #(N+5) $display("other"); endcase
case (4) q_t'($bits(n)): initial #(N+6) $display("f"); default: initial #(N+6) $display("wrong"); endcase
case (32'hFFFFFFF7) y_t'(-9) | T'(-9): initial #(N+7) $display("g"); default: initial #(N+7) $display("other"); endcase
case (T'(-1)) z_t'(255) + 0: initial #(N+8) $display("h"); 9'h0FF: initial #(N+8) $display("i"); default: initial #(N+8) $display("other"); endcase
endmodule
module top; m u(); m #(.T(byte), .B(logic signed [7:0]), .L(logic signed [63:0]), .N(10)) v(); m #(.T(bit [15:0]), .B(logic signed [3:0]), .L(integer), .N(20)) w(); m #(.T(bit [7:0]), .N(30)) x(); endmodule
"#,
        &[
            "other", "b", "other", "d", "e", "f", "g", "other", "a", "b", "other", "d", "e", "f",
            "other", "h", "other", "b", "other", "d", "other", "f", "other", "other", "other", "b",
            "other", "d", "other", "f", "other", "h",
        ],
    );
}

/// A parameter whose override has a type that is not known here (a call) has its default's, a
/// guess: a `case` that ran without the casts is answered as it was (`a`, `b`), and one over a
/// cast of the parameter runs (`d`). A literal or an operator states its type (`c`, `e`). Verilator
/// (iverilog asserts).
#[test]
fn a_generate_case_over_a_parameter_with_a_guessed_type() {
    prints(
        r#"typedef enum int unsigned {U0} u_t; typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t;
package pk; function automatic longint fl(input longint a); return a; endfunction function automatic int fi(input int a); return a; endfunction endpackage
module c1 #(parameter P = 5)(); case (P) u_t'(-1): initial #1 $display("wrong"); default: initial #1 $display("a"); endcase endmodule
module c2 #(parameter P = 64'd5)(); localparam Q = P; case (Q) z_t'(253) + 0: initial #2 $display("wrong"); default: initial #2 $display("b"); endcase endmodule
module c3 #(parameter P = 5)(); case (P) q_t'(3): initial #3 $display("wrong"); u_t'(-3): initial #3 $display("c"); default: initial #3 $display("wrong"); endcase endmodule
module c4 #(parameter P = 5)(); case (q_t'(P)) q_t'(3): initial #4 $display("d"); default: initial #4 $display("wrong"); endcase endmodule
module c5 #(parameter P = 5)(); case (P) q_t'(3): initial #5 $display("e"); default: initial #5 $display("wrong"); endcase endmodule
module top; import pk::*; c1 #(.P(fl(-1))) u1(); c2 #(.P(fi(-3))) u2(); c3 #(.P(-3)) u3(); c4 #(.P(fi(3))) u4(); c5 #(.P(1 + 2)) u5(); endmodule
"#,
        &["a", "b", "c", "d", "e"],
    );
}

/// A parameter with a declared range or type has that type under every override, a call included.
/// Verilator (iverilog asserts).
#[test]
fn a_generate_case_over_an_overridden_parameter_with_a_declared_type() {
    prints(
        r#"typedef enum shortint {H0} h_t; typedef enum byte unsigned {M0, M1, M2, M3} m_t; typedef enum {Q0} q_t;
module c1 #(parameter logic [3:0] MODE = 0)(); case (MODE) m_t'(3): initial #1 $display("a"); default: initial #1 $display("wrong"); endcase endmodule
module c2 #(parameter [1:0] MODE = 0)(); case (MODE) m_t'(1): initial #2 $display("wrong"); h_t'(2): initial #2 $display("b"); default: initial #2 $display("wrong"); endcase endmodule
module c3 #(parameter longint P = 1)(); case (P) q_t'(-3): initial #3 $display("c"); default: initial #3 $display("wrong"); endcase endmodule
module c4 #(parameter time P = 1)(); case (P) h_t'(250) + 1: initial #4 $display("d"); default: initial #4 $display("wrong"); endcase endmodule
module c5 #(parameter byte P = 1)(); localparam logic [7:0] Q = P; case (Q) m_t'(251): initial #5 $display("e"); default: initial #5 $display("wrong"); endcase endmodule
module top; function automatic int f(input int a); return a; endfunction c1 #(.MODE(3)) u1(); c2 #(.MODE(f(6))) u2(); c3 #(.P(f(-3))) u3(); c4 #(.P(251)) u4(); c5 #(.P(-5)) u5(); endmodule
"#,
        &["a", "b", "c", "d", "e"],
    );
}

/// `parameter T P` records the sign of the default of `T` ; a `case` over an enum cast takes the one of
/// the type the instance gives, for a constant that is another name for `P` as well (`c`, `d`), and for
/// one over an enum cast of it (`e`). Both simulators (iverilog asserts on the type of `c6`).
#[test]
fn a_generate_case_over_a_parameter_declared_by_a_type_parameter() {
    prints(
        r#"typedef enum byte unsigned {M0, M1, M2, M3} m_t; typedef enum {Q0} q_t; typedef enum byte {B0} b_t;
module c1 #(parameter type T = logic [7:0], parameter T MODE = 0)(); case (MODE) m_t'(2): initial #1 $display("a"); default: initial #1 $display("wrong"); endcase endmodule
module c2 #(parameter type T = int unsigned, parameter T P = 8'hFD)(); case (P) q_t'(253): initial #2 $display("wrong"); q_t'(-3): initial #2 $display("b"); default: initial #2 $display("wrong"); endcase endmodule
module c3 #(parameter type T = byte, parameter T P = 1)(); localparam T Q = P; case (Q) q_t'(-3): initial #3 $display("wrong"); q_t'(253): initial #3 $display("c"); default: initial #3 $display("wrong"); endcase endmodule
module c4 #(parameter type T = logic [3:0], parameter T P = 1)(); localparam Q = (P); case (Q) q_t'(13): initial #4 $display("wrong"); -4'sd3: initial #4 $display("d"); default: initial #4 $display("wrong"); endcase endmodule
module c5 #(parameter type T = logic [3:0], parameter T P = 1)(); localparam Q = b_t'(P); case (Q[0] ? P : Q) -3: initial #5 $display("wrong"); m_t'(253): initial #5 $display("e"); default: initial #5 $display("wrong"); endcase endmodule
module c6 #(parameter type T = logic [1:0][3:0], parameter T P = 1)(); case (P) q_t'(253): initial #6 $display("wrong"); q_t'(-3): initial #6 $display("f"); default: initial #6 $display("wrong"); endcase endmodule
module top; function automatic int f(input int a); return a; endfunction c1 #(.T(int), .MODE(2)) u1(); c2 #(.T(byte)) u2(); c3 #(.T(byte unsigned), .P(-3)) u3(); c4 #(.T(logic signed [3:0]), .P(f(-3))) u4(); c5 #(.T(int), .P(8'hFD)) u5(); c6 #(.T(logic signed [1:0][3:0]), .P(8'hFD)) u6(); endmodule
"#,
        &["a", "b", "c", "d", "e", "f"],
    );
}

/// An operator computes at the common size and sign. A `/` or `%` keeps its expression's own sign if
/// every operand of the whole expression has the common size already, and the base of a `**` keeps
/// its own always. Both simulators.
#[test]
fn a_division_and_a_power_in_a_generate_case() {
    prints(
        r#"typedef enum {Q0} q_t; typedef enum int unsigned {U0} u_t; typedef enum longint unsigned {M0} m_t; typedef enum shortint {H0} h_t;
module top; localparam int M8 = -8; localparam byte B = -3; localparam byte unsigned V = 253; localparam logic [63:0] W = 9;
case ((int'(800) / (-2)) >>> 1) q_t'(-199), 1'h1 + (-1): initial #1 $display("wrong"); default: initial #1 $display("a"); endcase
case ((M8 / 4) + 0) u_t'(-2): initial #2 $display("b"); default: initial #2 $display("wrong"); endcase
case ((M8 + 1) % 4) u_t'(-3): initial #3 $display("c"); default: initial #3 $display("wrong"); endcase
case (-(M8 / 4)) u_t'(2): initial #4 $display("d"); default: initial #4 $display("wrong"); endcase
case (1 ? M8 / 4 : 0) u_t'(-2): initial #5 $display("e"); default: initial #5 $display("wrong"); endcase
case ((M8 / 4) ** 3) u_t'(-8): initial #6 $display("f"); default: initial #6 $display("wrong"); endcase
case ((W ** 0) - (1 ? 4'hF : 72'sh0)) h_t'(-14), -8: initial #7 $display("wrong"); default: initial #7 $display("g"); endcase
case (m_t'(64009)) (B + V) ** 2: initial #8 $display("wrong"); (B - V) ** 2: initial #8 $display("wrong"); default: initial #8 $display("h"); endcase
case (m_t'(9)) (B + 8'sd0) ** 2: initial #9 $display("i"); default: initial #9 $display("wrong"); endcase
case (u_t'(-27)) (B ** 3) | 0: initial #10 $display("j"); default: initial #10 $display("wrong"); endcase
case ((B ** 2) + (M8 / 4)) u_t'(7): initial #11 $display("k"); default: initial #11 $display("wrong"); endcase
case (((B / 3) ** 3) + M8) u_t'(-9): initial #12 $display("l"); default: initial #12 $display("wrong"); endcase
endmodule
"#,
        &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"],
    );
    // One narrower operand (`8'sd5`, `y_t'(-7)`) and every division runs with the common sign.
    // Verilator; iverilog keeps the own sign here too (the last two with `int'` and `byte'` for the
    // casts it asserts on).
    prints(
        r#"typedef enum {Q0} q_t; typedef enum byte {Y0} y_t; typedef enum int unsigned {U0} u_t;
module top; localparam int M5 = -5, L = 7, I = 3; localparam byte unsigned H = 253;
case (M5 / (1'b0 ? I : 2) / 8'sd5) u_t'(429496729): initial #1 $display("a"); default: initial #1 $display("other"); endcase
case (1'b1 ? (L / -5) : (I % y_t'(-7))) u_t'(0): initial #2 $display("b"); default: initial #2 $display("other"); endcase
case ((M5 % q_t'(-7)) / (y_t'(-7) >>> 1)) u_t'(0): initial #3 $display("c"); u_t'(1): initial #3 $display("other"); default: initial #3 $display("other"); endcase
endmodule
"#,
        &["a", "b", "c"],
    );
}

/// Each `**` of a long chain reads the sign of the innermost base, which is found once: 2,400 of them
/// took five seconds over an unsigned base. Both simulators.
#[test]
fn a_long_chain_of_powers_in_a_generate_case() {
    let chain = " ** 1".repeat(2400);
    let start = Instant::now();
    prints(
        &format!("typedef enum int unsigned {{U0}} u_t; module top; localparam N = 32'd1; case (N{chain}) u_t'(1): initial $display(\"A\"); default: initial $display(\"D\"); endcase endmodule\n"),
        &["A"],
    );
    assert!(start.elapsed() < Duration::from_secs(15));
}

/// A constant function that a label calls reads its own names: the cast in its body, or in a default
/// argument, is no part of the `case`. Both simulators (the default argument: verilator).
#[test]
fn a_constant_function_that_a_label_calls() {
    prints(
        r#"package pk; typedef enum {P0} p_t; function automatic int f(input int x); f = {p_t'(x)}; endfunction endpackage
module top; localparam int x = 5;
case (5) pk::f(3): initial #1 $display("wrong"); pk::p_t'(9): initial #1 $display("wrong"); default: initial #1 $display("a"); endcase
endmodule
"#,
        &["a"],
    );
    prints(
        r#"typedef enum {Q0} q_t;
module top; localparam int x = 5;
function automatic int f(input int x, input int k = {q_t'(x)}); f = k; endfunction
case (5) f(3): initial #1 $display("wrong"); q_t'(9): initial #1 $display("wrong"); default: initial #1 $display("a"); endcase
endmodule
"#,
        &["a"],
    );
}

/// The bound of a declared range is one self-determined expression, a system function of an enum cast
/// in it too. Both simulators.
#[test]
fn a_declared_range_over_a_system_function() {
    prints(
        r#"typedef enum integer {G0} g_t; typedef enum byte {B0} b_t; typedef enum byte unsigned {U0} u_t; typedef enum {E0} e_t;
module top; localparam int OFS = -1;
wire [~$onehot0(g_t'(15)):12] a; wire [($onehot(g_t'(8)) + 1'b1):12] b; wire [($unsigned(b_t'(-1)) + 8'd1):0] c; wire [~$unsigned(u_t'(250)):0] d; logic [7:0] e [~$onehot(g_t'(15)):12]; wire [(OFS / $unsigned(e_t'(3))) >> 28:0] f; wire [~$isunknown(u_t'(0)):12] g;
initial #1 $display("%0d %0d %0d %0d %0d %0d %0d", $bits(a), $bits(b), $bits(c), $bits(d), $size(e), $bits(f), $bits(g));
endmodule
"#,
        &["12 13 1 6 12 6 12"],
    );
}

/// A constant declared with more than 64 bits over an enum cast has its number too, where a generate
/// `case` or `if` or an override reads it. Verilator (iverilog asserts).
#[test]
fn a_long_constant_over_an_enum_cast_as_a_number() {
    // Not where it is 2^63 or more: that is no negative number.
    prints(
        r#"typedef enum longint unsigned {T0} t_t;
module top; localparam logic [71:0] T = t_t'(-1), U = t_t'(64'h8000_0000_0000_0000); localparam logic signed [71:0] S = t_t'(-1);
if (T > 5) initial #1 $display("a"); else initial #1 $display("wrong");
if (U > 5) initial #2 $display("b"); else initial #2 $display("wrong");
if (S < 0) initial #3 $display("wrong"); else initial #3 $display("c");
initial #4 $display("%h %h %h", T, U, S);
endmodule
"#,
        &[
            "a",
            "b",
            "c",
            "00ffffffffffffffff 008000000000000000 00ffffffffffffffff",
        ],
    );
    prints(
        r#"typedef enum {Q0} q_t; typedef enum longint {L0} l_t; typedef enum bit [7:0] {C0} c_t;
module top;
  localparam logic signed [71:0] T = q_t'(3);
  localparam logic [71:0] U = l_t'(3);
  localparam logic [71:0] V = c_t'(3);
  localparam logic signed [71:0] W = q_t'(3) + 0;
  case (3) T: initial #1 $display("1 A"); default: initial #1 $display("1 D"); endcase
  case (3) U: initial #2 $display("2 A"); default: initial #2 $display("2 D"); endcase
  case (3) V: initial #3 $display("3 A"); default: initial #3 $display("3 D"); endcase
  case (3) W: initial #4 $display("4 A"); default: initial #4 $display("4 D"); endcase
  if (T == 3) initial #5 $display("5 A"); else initial #5 $display("5 D");
endmodule
"#,
        &["1 A", "2 A", "3 A", "4 A", "5 A"],
    );
    prints(
        r#"typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t;
module s #(parameter logic [71:0] P = 1, parameter int ID = 0)(); case (3) P: initial #(ID) $display("%0d A", ID); default: initial #(ID) $display("%0d D", ID); endcase endmodule
module r #(parameter logic [71:0] P = q_t'(3), parameter int ID = 0)(); case (3) P: initial #(ID) $display("%0d A", ID); default: initial #(ID) $display("%0d D", ID); endcase endmodule
module top;
  localparam logic [71:0] T = q_t'(3);
  s #(.P(q_t'(3)), .ID(1)) a();
  s #(.P(z_t'(3)), .ID(2)) b();
  s #(.P(q_t'(1) + 2), .ID(3)) c();
  r #(.ID(4)) d();
  s #(.P(T), .ID(5)) e();
  localparam logic [71:0] V = T;
  case (3) V: initial #6 $display("6 A"); default: initial #6 $display("6 D"); endcase
  localparam logic [71:0] X = T + 0;
  case (3) X: initial #7 $display("7 A"); default: initial #7 $display("7 D"); endcase
  case (3) q_t'(3): initial #8 $display("8 A"); T: initial #8 $display("8 B"); default: initial #8 $display("8 D"); endcase
  case (3) q_t'(4), T: initial #9 $display("9 A"); default: initial #9 $display("9 D"); endcase
  localparam longint Y = T; case (3) Y: initial #10 $display("10 A"); default: initial #10 $display("10 D"); endcase
endmodule
"#,
        &[
            "1 A", "2 A", "3 A", "4 A", "5 A", "6 A", "7 A", "8 A", "9 A", "10 A",
        ],
    );
}

/// The operand of a unary plus is extended by the sign of its region (§11.6.1), without an enum cast as
/// well. Verilator (iverilog asserts).
#[test]
fn a_unary_plus_extends_its_operand() {
    prints(
        r#"typedef enum byte {Z0} z_t; typedef enum {Q0} q_t;
module top; localparam logic [71:0] A = +4'sd9, B = +4'b1x01; localparam C = z_t'(+4'sd9), D = q_t'(+3'd4) + 1;
case (z_t'(4)) z_t'(+4'sd4): initial #1 $display("a"); default: initial #1 $display("wrong"); endcase
initial #2 $display("%h %h %h %0d", A, B, C, D);
endmodule
"#,
        &["a", "fffffffffffffffff9 00000000000000000X f9 5"],
    );
}

/// A constant whose override states no type, `f(0)`, is signed by its record and unsigned by the call: a
/// unary plus over it keeps the number (`override-leaf-default-type`). Both simulators.
#[test]
fn a_unary_plus_over_an_override_without_a_stated_type() {
    prints(
        r#"function automatic longint unsigned f(int x); return x - 1; endfunction
module n #(parameter P = 1, parameter int ID = 0)(); localparam Q = P; localparam logic [71:0] X = +P, Y = +(+Q); initial #(ID) $display("%h %h", X, Y); endmodule
module top; n #(f(0), 1) a(); n #(~f(5), 2) b(); endmodule
"#,
        &[
            "00ffffffffffffffff 00ffffffffffffffff",
            "00fffffffffffffffb 00fffffffffffffffb",
        ],
    );
}

/// An override computes at the type that its parameter declares, a type parameter's as well, and has that
/// type for a generate `case` (§23.10.2). Iverilog 13.0; verilator 5.054 on 1 and 2 (it computes `~8'd3`
/// in 8 bits).
#[test]
fn an_override_computes_at_the_type_of_its_parameter() {
    prints(
        r#"typedef enum longint {L0} l_t; typedef enum byte unsigned {Z0} z_t; typedef enum {Q0} q_t;
module k #(parameter int X = 1, parameter int ID = 0)(); case (X) l_t'(253): initial #(ID) $display("%0d A", ID); 16'd65533: initial #(ID) $display("%0d B", ID); 255: initial #(ID) $display("%0d C", ID); default: initial #(ID) $display("%0d Z", ID); endcase endmodule
module n #(parameter type T = logic signed [7:0], parameter T P = -3, parameter int EN = 1, parameter int ID = 0)(); localparam logic [7:0] Q = P; k #(.X(EN ? P : Q), .ID(ID)) u(); endmodule
module s #(parameter type T = logic signed [4:0], parameter type U = T, parameter U P = 5, parameter int ID = 0)(); localparam Q = P + 1; case (Q) z_t'(-3): initial #(ID) $display("%0d A", ID); Q: initial #(ID) $display("%0d B", ID); default: initial #(ID) $display("%0d Z", ID); endcase endmodule
module r #(parameter real P = q_t'(-2), parameter int ID = 0)(); initial #(ID) $display("%0d %f", ID, P); endmodule
module w #(parameter int X = 8'd3, parameter int ID = 0)(); r #(.P(X), .ID(ID)) u(); endmodule
module top; n #(.ID(1)) a(); n #(.T(byte), .P('1), .ID(2)) b(); s #(.T(longint), .P(~8'd3), .ID(3)) c(); w #(.X(~8'd5), .ID(4)) d(); endmodule
"#,
        &["1 A", "2 C", "3 B", "4 -6.000000"],
    );
}

/// A real parameter whose default is an enum cast takes any constant that fits a real: more than 64
/// bits, a string, a signing call. A whole number of 64 bits is handed on to a second module. Both simulators.
#[test]
fn an_override_of_a_real_parameter() {
    prints(
        r#"typedef enum int unsigned {O0} o_t; typedef enum byte {Y0} y_t; typedef enum {Q0} q_t;
module m #(parameter real P = y_t'(8'shF0), parameter int ID = 0)(); initial #(ID) $display("%0d %f", ID, P); endmodule
module n #(parameter real P = 2.5, parameter int ID = 0)(); initial #(ID) $display("%0d %f", ID, P); endmodule
module w #(parameter realtime P = q_t'(3), parameter int ID = 0)(); m #(.P(P), .ID(ID)) u(); endmodule
module top;
m #(.ID(1)) a(); m #({64'd3, 8'h5A}, 2) b(); m #(.P($signed(8'd200)), .ID(3)) c(); m #(80'(7), 4) d(); m #(65'h1_0000_0000_0000_0000, 5) e(); m #("ab", 6) f(); m #(3, 7) g();
n #({64'd3, 8'h5A}, 8) h(); n #($signed(8'd200), 9) i(); m #(.ID(10)) j(); defparam j.P = {64'd3, 8'h5A};
w #(.ID(11)) k(); w #(-5, 12) l();
endmodule
"#,
        &[
            "1 -16.000000",
            "2 858.000000",
            "3 -56.000000",
            "4 7.000000",
            "5 18446744073709551616.000000",
            "6 24930.000000",
            "7 3.000000",
            "8 858.000000",
            "9 -56.000000",
            "10 858.000000",
            "11 3.000000",
            "12 -5.000000",
        ],
    );
}

/// Under an override such a parameter is a real as any other: what an operator reads and what a child
/// gets. An x digit of the override is 0 (§6.12.1), a fill one bit. Both simulators.
#[test]
fn the_real_value_of_a_real_parameter_over_an_enum_cast() {
    prints(
        r#"typedef enum int {E0} e_t; typedef enum longint unsigned {M0} m_t;
module s #(parameter real R = 0.5, parameter int ID = 0)(); initial #(ID) $display("%0d %0.2f", ID, R); endmodule
module i #(parameter R = 1, parameter int ID = 0)(); initial #(ID) $display("%0d %0.2f", ID, R * 1.0); endmodule
module n #(parameter real P = e_t'(3), parameter int ID = 0)(); s #(.R(P / 2), .ID(ID)) u(); initial #(ID + 1) $display("%0d %0.2f", ID + 1, P / 4); i #(.R(P), .ID(ID + 2)) w(); endmodule
module q #(parameter real P = m_t'(3), parameter int ID = 0)(); initial #(ID) $display("%0d %0.2f", ID, 8'd3 + P); endmodule
module r #(parameter real P = e_t'(3), parameter int ID = 0)(); initial #(ID) $display("%0d %0.2f", ID, P); endmodule
module top; localparam int SI = -5; localparam LIVE = e_t'(1);
n #(.P(-72'sd5), .ID(1)) a(); n #(.P(-5), .ID(4)) b(); n #(.P(8'd7), .ID(7)) c();
q #(.P(SI), .ID(10)) d(); r #(.P(4'b1x01), .ID(11)) e(); r #(.P('1), .ID(12)) f(); r #(.P({8'd1, 64'd0}), .ID(13)) g();
endmodule
"#,
        &[
            "1 -2.50",
            "2 -1.25",
            "3 -5.00",
            "4 -2.50",
            "5 -1.25",
            "6 -5.00",
            "7 3.50",
            "8 1.75",
            "9 7.00",
            "10 -2.00",
            "11 9.00",
            "12 1.00",
            "13 18446744073709551616.00",
        ],
    );
}

/// A real parameter that an integral override binds has its real value for the parameter it is handed to,
/// through any number of modules. Both simulators.
#[test]
fn a_real_parameter_handed_on_under_an_integral_override() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum byte unsigned {Z0} z_t; localparam logic signed [71:0] SW = -5;
module n #(parameter real P = q_t'(1) + 1, parameter int ID = 0)(); initial #(ID) $display("%0d %f", ID, P / 2); endmodule
module w #(parameter real X = q_t'(1), parameter int ID = 0)(); n #(.P(X), .ID(ID)) u(); endmodule
module v #(parameter realtime X = z_t'(200), parameter int ID = 0)(); w #(.X(X), .ID(ID)) u(); endmodule
module top;
w #(.X(-72'sd5), .ID(1)) a(); w #(.X(SW), .ID(2)) b(); v #(.X(72'd5), .ID(3)) c(); w #(.X(-100'sd7), .ID(4)) d(); w #(.ID(5)) e(); v #(.ID(6)) f(); v #(.X(3), .ID(7)) g();
endmodule
"#,
        &[
            "1 -2.500000",
            "2 -2.500000",
            "3 2.500000",
            "4 -3.500000",
            "5 0.500000",
            "6 100.000000",
            "7 1.500000",
        ],
    );
}

/// The type of an override that states none is a guess, and a size cast over it, or over an untyped
/// constant that reads it, does not extend by it; a declared type is none, whatever its value reads.
/// Beside a cast that is evaluated as in any other design. Both simulators.
#[test]
fn a_size_cast_over_an_override_without_a_stated_type() {
    for live in ["", "localparam LIVE = q_t'(1);"] {
        prints(
            &format!(
                r#"typedef enum {{Q0}} q_t; package pk; localparam longint KL = -6; endpackage
module n #(parameter P = -16'sd2)(); localparam int R = P; initial $display("%h %h", 64'(~(P + 32'd1)), 64'(~(R + 32'd1))); if (1) begin : g localparam Q = P; logic [79:0] x = 64'(~(Q + 32'd1)); initial #2 $display("%h", x); end endmodule
module t #(parameter time P = 16'd5, parameter int Q = (P ^ -8'sd3) - 6)(); initial #1 $display("%h", 128'(Q >> 1)); endmodule
module top; {live} n #(.P(pk::KL)) a(); t #(.P(8'sh85)) b(); endmodule
"#
            ),
            &[
                "0000000000000004 ffffffff00000004",
                "00000000000000000000000000000039",
                "00000000000000000004",
            ],
        );
    }
}

/// An override converted to a wider constant is read there at its own sign: the arm of a `?:` with the sign of
/// both, a fill at the width of the type given, one bit past its operands. Both simulators.
#[test]
fn a_case_over_a_converted_override() {
    prints(
        r#"typedef enum longint {L0} l_t; typedef enum byte {S0} s_t;
module k #(parameter int X = 1, parameter int ID = 0)(); case (X) l_t'(253): initial #(ID) $display("%0d A", ID); 255: initial #(ID) $display("%0d B", ID); s_t'(-3): initial #(ID) $display("%0d C", ID); 16'd65533: initial #(ID) $display("%0d D", ID); default: initial #(ID) $display("%0d Z", ID); endcase endmodule
module n #(parameter type T = longint, parameter T P = -3, parameter int EN = 1, parameter int ID = 0)(); localparam logic [7:0] Q = P; k #(.X(EN ? P : Q), .ID(ID)) u(); endmodule
module w #(parameter type T = logic signed [3:0], parameter T P = '1, parameter int ID = 0)(); k #(.X(P), .ID(ID)) u(); endmodule
module top; n #(.T(byte), .P('1), .ID(1)) a(); n #(.T(logic signed [7:0]), .ID(2)) b(); n #(.T(logic signed [7:0]), .P(8'h07), .ID(3)) c();
w #(.T(logic [11:0]), .P(1 ? -3 : 5), .ID(4)) d(); w #(.P(4'sd5 + 4'sd3), .ID(5)) e(); endmodule
"#,
        &["1 B", "2 A", "3 Z", "4 Z", "5 Z"],
    );
}

/// A part of a constant of more than 64 bits, its own value and an override, has a type too: a signed one
/// is all ones beside an unsigned label. Verilator (iverilog compares each label alone).
#[test]
fn a_case_over_a_part_of_a_long_constant() {
    prints(
        r#"typedef enum {Q0} q_t;
module k #(parameter X = 1, parameter int ID = 0)(); case (X) 16'hFFFF: initial #(ID) $display("%0d A", ID); q_t'(-1): initial #(ID) $display("%0d B", ID); default: initial #(ID) $display("%0d Z", ID); endcase endmodule
module w #(parameter type T = logic [79:0], parameter T P = 80'hFFFF_0000_0000_0000_0003, parameter int ID = 0)(); k #(.X(P >>> 64), .ID(ID)) u(); endmodule
module top; w #(.ID(1)) a(); w #(.T(logic signed [79:0]), .ID(2)) b(); w #(.P(80'hFFFF_0000_0000_0000_0005), .ID(3)) c();
w #(.T(logic signed [79:0]), .P(80'hFFFF_0000_0000_0000_0005), .ID(4)) d(); w #(.T(logic [71:0]), .P(80'hFFFF_0000_0000_0000_0005), .ID(5)) e(); endmodule
"#,
        &["1 A", "2 Z", "3 A", "4 Z", "5 Z"],
    );
}

/// A declaration of more than 64 bits over an enum cast whose value a number holds is a constant like one
/// of 64: for the next constant, `$bits` and a generate `case`. Verilator (iverilog asserts).
#[test]
fn a_long_declaration_over_a_short_value() {
    prints(
        r#"typedef enum {Q0} q_t; typedef enum integer {I0} i_t; typedef enum longint unsigned {M0} m_t;
module m #(parameter logic [71:0] P = 8'd9 * q_t'(5) | 2)(); localparam Q = P + 1; initial #2 $display("%0d %0d", Q, $bits(Q)); endmodule
module top; localparam int EN = 1; localparam logic [71:0] P = 0 ? i_t'(-3) : 5; localparam Q = P; localparam logic signed [71:0] S = EN ? -3 : m_t'(q_t'(-1)); localparam logic signed [71:0] T = EN ? -3 : q_t'(1);
initial #1 $display("%h %0d", Q, $bits(Q)); m u();
case (P) -5: initial #3 $display("A"); 5: initial #3 $display("B"); default: initial #3 $display("Z"); endcase
case (T) -3: initial #4 $display("A"); 5: initial #4 $display("B"); default: initial #4 $display("Z"); endcase
initial #5 $display("%h %h", S, T);
endmodule
"#,
        &[
            "000000000000000005 72",
            "48 72",
            "B",
            "A",
            "fffffffffffffffffd fffffffffffffffffd",
        ],
    );
}

/// `signed` and `unsigned` on an untyped declaration hold over a value of the other sign, an enum cast in
/// the arm that is not taken too: what the next constant, a comparison, a division and a wider context
/// make of it. Verilator (iverilog keeps an unsized context).
#[test]
fn a_stated_sign_over_a_value_of_the_other_sign() {
    prints(
        r#"typedef enum int {E0} e_t; typedef enum byte unsigned {Z0} z_t; typedef enum longint unsigned {M0} m_t; typedef enum byte {Y0} y_t; localparam LIVE = e_t'(0);
module m #(parameter int EN = 1, parameter P = EN ? -3 : e_t'(1), parameter unsigned U = P, parameter signed S = EN ? 8'd200 : z_t'(1), parameter unsigned V = EN ? -8'sd3 : y_t'(1), parameter unsigned W = -P, parameter unsigned X = P >>> 1)(); int s = -1;
initial begin $display("%0d %0d %0d %0d %0d %0d", P, U, S, V, W, X); $display("%0d %0d %0d %0d %0d", U < 0, S < 0, V < 0, s < U, s < S); $display("%h %h %h", 64'(U), 64'(S), 64'(V)); $display("%0d %0d %0d", U / 2, S / 2, V / 2); end endmodule
module top; localparam int EN = 1; m u(); localparam P = EN ? 8'hF5 : m_t'(1); localparam signed Q = {P}; localparam unsigned R = P - 300; localparam signed T = ~P; initial #1 $display("%0d %0d %0d %0d %0d", Q, R, T, Q < 0, T < 0);
if (1) begin : g localparam unsigned G = EN ? -3 : e_t'(1); localparam signed H = EN ? 8'd200 : z_t'(1); initial #2 $display("%0d %0d %0d %0d", G, H, G < 0, H < 0); end endmodule
"#,
        &[
            "-3 4294967293 -56 253 3 4294967294",
            "0 1 0 0 0",
            "00000000fffffffd ffffffffffffffc8 00000000000000fd",
            "2147483646 -28 126",
            "245 18446744073709551561 -246 0 1",
            "4294967293 -56 0 1",
        ],
    );
}

/// A real constant over an enum cast whose value no 64-bit number holds, as a parameter's value and as
/// a default that an override replaces. Both simulators.
#[test]
fn a_real_parameter_over_a_long_constant() {
    prints(
        r#"typedef enum byte unsigned {Z0} z_t; typedef enum longint {L0} l_t; typedef enum longint unsigned {M0} m_t; typedef enum integer {I0} i_t;
module m #(parameter real P = i_t'(8) + 65'h1fffffffffffffffe, parameter int N = 0)(); initial #N $display("%.3f %.3f", P, P / 4); endmodule
module n #(parameter real P = z_t'(4) ? 16'o43073 : 72'shffffffffffffffffff, parameter int N = 0)(); initial #N $display("%.3f %.3f", P, P / 4); endmodule
module top; localparam real A = m_t'(-1); localparam real C = {l_t'(1), 32'd5};
initial #1 $display("%.3f %.3f", A, C);
m #(.P(-1), .N(2)) u2(); n #(.N(3)) u3(); n #(.P(-1), .N(4)) u4();
endmodule
"#,
        &[
            "18446744073709551616.000 4294967301.000",
            "-1.000 -0.250",
            "17979.000 4494.750",
            "-1.000 -0.250",
        ],
    );
}

/// `parameter unsigned P` keeps its sign under a signed override (§6.20.2). Verilator (iverilog
/// does not run it).
#[test]
fn an_unsigned_parameter_stays_unsigned() {
    prints(
        r#"typedef enum byte {B0} b_t; typedef enum {Q0} q_t; typedef enum longint {L0} l_t; typedef enum byte unsigned {G0} g_t;
module s #(parameter unsigned P = 'h1F, parameter int id = 0); localparam A = P >>> 1; localparam longint C = P; initial #(id) $display("%0d: %h %0d %0d %b %h %0d", id, P, P, $bits(P), P < 0, A, C); endmodule
module h #(parameter unsigned P = 5, parameter signed R = 5); initial #11 $display("h: %0d %0d %0d %0d", P, $bits(P), R, $bits(R)); endmodule
module b; parameter unsigned P = 12'd5; if (P > 100) initial #12 $display("b: big %0d", P); else initial #12 $display("b: small %0d", P); endmodule
module w #(parameter unsigned P = 5); localparam [63:0] A = 64'(P); initial #13 $display("w: %h", A); endmodule
module top;
s #(b_t'(-3), 1) a(); s #(.P(q_t'('1) - 1), .id(2)) c(); s #(.id(3)) d(); defparam d.P = q_t'(-2) * 2; s #(l_t'(-3), 4) e(); s #(g_t'(-3), 5) f(); s #(b_t'(3), 6) g();
s #(b_t'(-6) + b_t'(3), 7) i(); s #(-q_t'(4), 8) j(); s #(1 ? b_t'(-5) : b_t'(1), 9) k(); s #($signed(b_t'(-1)), 10) l();
h #(q_t'(-2), g_t'(200)) m(); b n(); defparam n.P = int'(q_t'(-4)) / 2; w #(q_t'(-3)) o();
endmodule
"#,
        &[
            "1: fd 253 8 0 7e 253",
            "2: fffffffe 4294967294 32 0 7fffffff 4294967294",
            "3: fffffffc 4294967292 32 0 7ffffffe 4294967292",
            "4: fffffffffffffffd 18446744073709551613 64 0 7ffffffffffffffe -3",
            "5: fd 253 8 0 7e 253",
            "6: 03 3 8 0 01 3",
            "7: fd 253 8 0 7e 253",
            "8: fffffffc 4294967292 32 0 7ffffffe 4294967292",
            "9: fb 251 8 0 7d 251",
            "10: ff 255 8 0 7f 255",
            "h: 4294967294 32 -56 8",
            "b: big 4294967294",
            "w: 00000000fffffffd",
        ],
    );
    // `64'(-P)` needs bits above those of `P`: refused, as over any other unsigned `P`.
    for ovr in ["q_t'(-3)", "-q_t'(3)"] {
        let (out, err, code) = run(&format!(
            r#"typedef enum {{Q0}} q_t; module m #(parameter unsigned P = 5)(); localparam X = 64'(-P); initial $display("%h", X); endmodule
module top; m #(.P({ovr})) a(); endmodule
"#
        ));
        assert_eq!(code, Some(1), "{ovr}: {out}{err}");
        assert!(err.contains("VITA-E3009"), "{ovr}: {err}");
    }
    // Its type is known then: `64'(-Q)` read in a process has the bits above those of `Q`.
    prints(
        r#"typedef enum shortint {H0} h_t; typedef enum byte {B0} b_t; typedef enum {Q0} q_t;
interface bus #(parameter unsigned Q = 5, parameter int ID = 0)(); initial #(ID) $display("%0d %h", ID, 64'(-Q)); endinterface
module sib #(parameter unsigned Q = 5, parameter R = Q, parameter int ID = 0)(); initial #(ID) $display("%0d %h", ID, 64'(-R)); endmodule
module loc #(parameter unsigned Q = 5, parameter int ID = 0)(); localparam L = Q; initial #(ID) $display("%0d %h", ID, 64'(-L)); endmodule
module cnt #(parameter unsigned STEP = 1, parameter int ID = 0)(); logic [63:0] acc = 100; initial begin #(ID) acc = acc + 64'(-STEP); $display("%0d %0d", ID, acc); end endmodule
module top; bus #(.Q(h_t'(1)), .ID(1)) a(); sib #(.Q(h_t'(1)), .ID(2)) b(); loc #(.Q(h_t'(1)), .ID(3)) c(); cnt #(.STEP(q_t'(4)), .ID(4)) d(); cnt #(.STEP(b_t'(-4)), .ID(5)) e(); endmodule
"#,
        &[
            "1 ffffffffffffffff",
            "2 ffffffffffffffff",
            "3 ffffffffffffffff",
            "4 96",
            "5 18446744073709551464",
        ],
    );
    // An interface, by place and by name.
    prints(
        r#"typedef enum {Q0} q_t; typedef enum byte {B0} b_t;
interface bus #(parameter unsigned P = 5, parameter R = byte'(9)); localparam longint C = P; localparam [63:0] A = R | 64'd0; logic x; endinterface
module top; bus #(q_t'(-2), q_t'(5) - 9) b1(); bus #(.P(q_t'(-2)), .R(q_t'(5) - 9)) b2(); bus #(.P(b_t'(3) - b_t'(9)), .R(b_t'(-2) - b_t'(3))) b3();
initial begin $display("%0d %0d %h %0d", b1.P, b1.C, b1.A, $bits(b1.P)); $display("%0d %0d %h %0d", b2.P, b2.C, b2.A, $bits(b2.R)); $display("%0d %0d %h %0d", b3.P, b3.C, b3.A, $bits(b3.R)); end endmodule
"#,
        &[
            "4294967294 4294967294 00000000fffffffc 32",
            "4294967294 4294967294 00000000fffffffc 32",
            "250 250 00000000000000fb 8",
        ],
    );
}

/// A declared type or range keeps its size under an enum override, and a `defparam` without an
/// enum cast after one is typed by the rule for it. Both simulators for the twins without an enum.
#[test]
fn a_declared_size_and_a_later_defparam() {
    prints(
        r#"typedef enum byte {B0} b_t; typedef logic signed [2:0] d_t;
module i #(parameter int P = 1, parameter int id = 0); initial #(id) $display("%0d: %h %0d %h", id, P, $bits(P), P[31:8]); endmodule
module r #(parameter [15:0] P = 1, parameter int id = 0); initial #(id) $display("%0d: %h %0d %h", id, P, $bits(P), P[15:8]); endmodule
module m #(parameter P = 3, parameter int ID = 0)(); initial #(ID) $display("%0d: %h %0d", ID, P, $bits(P)); endmodule
module d4 #(parameter Q = 32'd5, parameter int ID = 0)(); m #(.P(Q >> 1), .ID(ID)) u(); endmodule
module top; i #(.P(b_t'(-3)), .id(1)) a(); r #(.P(b_t'(-3)), .id(2)) b(); i #(.P(-b_t'(3)), .id(3)) c(); r #(.P(-b_t'(3)), .id(4)) d();
d4 #(.Q(b_t'(3)), .ID(5)) e(); defparam e.Q = d_t'(-1) + 1 - 3; d4 #(.ID(6)) f(); defparam f.Q = d_t'(-1) + 1 - 3; endmodule
"#,
        &[
            "1: fffffffd 32 ffffff",
            "2: fffd 16 ff",
            "3: fffffffd 32 ffffff",
            "4: fffd 16 ff",
            "5: 7ffffffe 32",
            "6: 7ffffffe 32",
        ],
    );
    // A declared range that does not end at 0 is the one a select counts by. Verilator.
    prints(
        r#"typedef enum byte {B0} b_t; typedef logic [11:4] w_t;
module q #(parameter [11:4] P = 8'h5A, parameter int id = 0); initial #(id) $display("%0d: %h %0d %h", id, P, $bits(P), P[11:8]); endmodule
module t #(parameter w_t P = 8'h5A, parameter int id = 0); initial #(id) $display("%0d: %h %0d %h", id, P, $bits(P), P[11:8]); endmodule
module top; q #(.P(b_t'(-3)), .id(1)) a(); q #(.P(-b_t'(3)), .id(2)) b(); t #(.P(b_t'(-3)), .id(3)) c(); t #(.P(-b_t'(3)), .id(4)) d(); endmodule
"#,
        &["1: fd 8 f", "2: fd 8 f", "3: fd 8 f", "4: fd 8 f"],
    );
    // The `defparam` takes the place of the override by name, and of what it was. Iverilog.
    prints(
        r#"typedef enum byte {B0} b_t; typedef logic signed [2:0] d_t; typedef logic [6:0] pv_t;
module m #(parameter P = 3, parameter int ID = 0)(); initial #(ID) $display("%0d: %h %0d", ID, P, $bits(P)); endmodule
module d2 #(parameter Q = pv_t'(32'hFFFF_FFF0), parameter int ID = 0)(); m #(.P(Q >> 1), .ID(ID)) u(); endmodule
module top; localparam int NT = -5; d2 #(.Q(b_t'(3)), .ID(1)) u1(); defparam u1.Q = NT | d_t'('1); d2 #(.Q(NT | d_t'('1)), .ID(2)) u2(); endmodule
"#,
        &["1: 7fffffff 32", "2: 7fffffff 32"],
    );
    prints(
        r#"typedef enum byte {B0} b_t; module lf #(parameter P = 3)(); initial $display("lf %h %0d", {P, 4'h0}, $bits(P)); endmodule
module m #(parameter P = int'(5))(); lf #(.P(P | 0)) u(); endmodule
module d #(parameter Q = longint'(10))(); m #(.P(Q | 0)) u(); endmodule
module top; function automatic int fi(input int i); return i; endfunction d #(.Q(b_t'(3))) u(); defparam u.Q = fi(7); endmodule
"#,
        &["lf 000000070 32"],
    );
}

/// An override of an untyped parameter brings value, width and sign, for an operator over an enum
/// cast as well. Verilator.
#[test]
fn an_override_brings_its_type() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0, B1} b_t; typedef enum shortint unsigned {G0, G1} g_t; typedef enum longint unsigned {L0, L1} l_t; typedef enum integer {I0, I1} i_t;
module s #(parameter P = 1, parameter int id = 0); initial #(id) $display("%0d: %h %0d %0d", id, P, P, $bits(P)); endmodule
module top; s #(b_t'(-3), 1) a(); s #(-b_t'(-3), 2) b(); s #(l_t'(64'h1_0000_0000) + 4096, 3) c(); s #(q_t'(5) == 5, 4) d(); s #({b_t'(5), b_t'(3)}, 5) e(); s #(b_t'(-5) + 8'd0, 6) f(); s #(1 ? b_t'(-5) : 16'd0, 7) j(); endmodule
"#,
        &[
            "1: fd -3 8",
            "2: 03 3 8",
            "3: 0000000100001000 4294971392 64",
            "4: 1 1 1",
            "5: 0503 1283 16",
            "6: fb 251 8",
            "7: 00fb 251 16",
        ],
    );
}

/// A 64-bit unsigned value with its top bit set. Both simulators.
#[test]
fn an_override_above_the_i64_range() {
    prints(
        r#"typedef enum longint unsigned {M0} m_t; module s #(parameter P = 1, parameter int id = 0); initial #(id) $display("%0d: %h %0d %0d", id, P, P, $bits(P)); endmodule module w #(parameter logic [63:0] P = 1); initial #2 $display("%h", P); endmodule
module top; s #(m_t'(16'shffff), 1) a(); w #(m_t'(-1)) b(); endmodule
"#,
        &[
            "1: ffffffffffffffff 18446744073709551615 64",
            "ffffffffffffffff",
        ],
    );
}

/// `$signed` and `$unsigned` over a cast as an override. Verilator (iverilog has one bit more).
#[test]
fn a_signing_call_as_an_override() {
    prints(
        r#"typedef enum byte {B0} b_t; module s #(parameter P = 1, parameter int id = 0); initial #(id) $display("%0d: %h %0d", id, P, $bits(P)); endmodule
module top; s #($signed(b_t'(-1)), 3) c(); s #($unsigned(b_t'(-1)) + 1, 4) d(); endmodule
"#,
        &["3: ff 8", "4: 00000100 32"],
    );
}

/// A generate-case or a label gives the fold no width: it answers where no operator leaves its
/// own width. Both simulators.
#[test]
fn a_place_without_a_width() {
    prints(
        r#"typedef enum {Q0, Q1} q_t; typedef enum shortint unsigned {G0} g_t;
module top; case (q_t'(3) + 4) 7: initial #1 $display("seven"); default: initial #1 $display("none"); endcase
 case (1 ? g_t'(9) : -g_t'(1)) 9: initial #2 $display("nine"); default: initial #2 $display("none"); endcase
 case (-g_t'(5) == 16'hfffb) 1: initial #3 $display("eq"); default: initial #3 $display("none"); endcase
 typedef enum {L = q_t'(2) * 3, M} e_t; initial #4 $display("%0d", M); endmodule
"#,
        &["seven", "nine", "eq", "7"],
    );
}

/// Counts, exponents, shift amounts, sizes and select bases are self-determined. Both simulators.
#[test]
fn self_determined_places() {
    prints(
        r#"typedef enum int unsigned {U0, U1} u_t; typedef enum byte {B0} b_t; typedef enum {Q0} q_t;
module top; logic [7:0] v = 8'ha5; localparam A = $clog2(u_t'(9)); localparam int B = 2 ** q_t'(3); localparam C = q_t'(1) << b_t'(3); localparam int D = 1 << (q_t'(2) & 3); localparam E = {3{b_t'(1)}}; localparam F = {q_t'(2){1'b1}}; localparam int G = !q_t'(0) + 1; localparam H = $bits(q_t'(1) + 8'd1); localparam I = 5'(q_t'(-1)) + 5'd0; localparam J = &b_t'(-1); localparam int K = $countones(b_t'(7)) + 1; localparam M = b_t'(q_t'(300) + 1);
 initial #1 $display("%0d %0d %0d %0d %h %h %0d %0d %0d %0d %0d %0d %h", A, B, C, D, E, F, G, H, I, J, K, M, v[q_t'(2) +: 3]); endmodule
"#,
        &["4 8 8 4 010101 3 2 32 31 1 4 45 1"],
    );
}

/// x and z are 0 in a 2-state type. Both simulators.
#[test]
fn unknown_bits_of_a_two_state_vector_enum() {
    prints(
        r#"typedef enum bit [7:0] {T0} t_t; typedef enum bit signed [7:0] {S0} s_t; typedef enum logic [7:0] {L0} l_t;
module top; if (t_t'(8'b1x10_0001) + 0 == 8'ha1) begin : g initial $display("yes"); end else begin : h initial $display("no"); end endmodule
"#,
        &["yes"],
    );
}

/// The same for a keyword base. Both simulators.
#[test]
fn unknown_bits_of_a_two_state_keyword_enum() {
    prints(
        r#"typedef enum byte {B0} b_t; typedef enum integer {I0} i_t; typedef enum {Q0} q_t;
module top; if (b_t'(8'b1x10_0001) + 0 == 8'ha1) begin : g initial $display("yes"); end else begin : h initial $display("no"); end endmodule
"#,
        &["yes"],
    );
}

/// One name for a constant and a type (§26.3): a constant declared before a wildcard import that
/// brings the type, a generate block's constant that ends with it, a package's constants and
/// labels by wildcard and by name, and a constant it only imported, which it does not export.
/// Verilator.
#[test]
fn constants_and_types_of_one_name() {
    prints(
        r#"package q; localparam int n_t = 6; endpackage
package r; localparam int t_t = 4; typedef enum {l_t = 5, z_t} e_t; import q::n_t; localparam int own = n_t; endpackage
package p; typedef enum {A, B} c_t; typedef enum {C, D} k3; endpackage
typedef enum {A0, B0} t_t; typedef enum {A1, B1} l_t; typedef enum {A3, B3} n_t;
module a; localparam int c_t = 8; import p::*; logic [31:0] x = 32'h1ff; initial #1 $display("%h", c_t'(x)); if (1) begin : g localparam int t_t = 4; initial #2 $display("%h %h", t_t'(x), c_t'(x)); end initial #3 $display("%h", t_t'(x)); endmodule
module b; import p::*; logic [31:0] x = 32'h1ff; initial #4 $display("%h", k3'(x)); endmodule
module c; import r::*; logic [31:0] x = 32'h1ff; initial #5 $display("%h %h %h", t_t'(x), l_t'(x), n_t'(x)); endmodule
module d; import r::t_t; logic [31:0] x = 32'h1ff; initial #6 $display("%h %h", t_t'(x), l_t'(x)); endmodule
module top; a u1(); b u2(); c u3(); d u4(); endmodule
"#,
        &[
            "ff",
            "f ff",
            "000001ff",
            "000001ff",
            "f 1f 000001ff",
            "f 000001ff",
        ],
    );
}

/// A wildcard's type is nearer than a constant of the compilation unit, and a constant imported by
/// name is nearer than a wildcard's type (§26.3). Both simulators.
#[test]
fn a_constant_of_the_unit_or_imported_by_name() {
    prints(
        r#"localparam int c_t = 8; localparam int i_t = 8;
package p; typedef enum {A, B} c_t; typedef enum {C, D} d_t; endpackage
package r; localparam int d_t = 4; endpackage
module a; import p::*; logic [31:0] x = 32'h1ff; initial #1 $display("%h", c_t'(x)); endmodule
module b; import r::d_t; import p::*; logic [31:0] x = 32'h1ff; initial #2 $display("%h", d_t'(x)); endmodule
module top; a u1(); b u2(); endmodule
"#,
        &["000001ff", "f"],
    );
}

/// Refused, as without the cast: no value can be named without guessing.
#[test]
fn refused_where_the_width_or_type_is_not_known() {
    for src in [
        // the width of the generate-case decides (iverilog and verilator differ)
        r#"typedef enum {Q0, Q1} q_t; typedef enum shortint unsigned {G0} g_t; typedef enum byte {B0} b_t;
module top; if (1) begin : a
 case (-g_t'(5)) 65531: initial #1 $display("narrow"); -5: initial #1 $display("wide"); default: initial #1 $display("none"); endcase end endmodule
"#,
        // the same, a carry
        r#"typedef enum shortint unsigned {G0} g_t;
module top; case (g_t'(40000) + 16'd30000) 4464: initial #1 $display("narrow"); 70000: initial #1 $display("wide"); default: initial #1 $display("none"); endcase endmodule
"#,
        // the same, a product
        r#"typedef enum shortint unsigned {G0} g_t;
module top; case (g_t'(300) * 16'd300) 24464: initial #1 $display("narrow"); 90000: initial #1 $display("wide"); default: initial #1 $display("none"); endcase endmodule
"#,
        // the same, below another operator
        r#"typedef enum shortint unsigned {G0} g_t;
module top; case ((g_t'(40000) + 16'd30000) >> 1) 2232: initial #1 $display("narrow"); 35000: initial #1 $display("wide"); default: initial #1 $display("none"); endcase endmodule
"#,
        // the same, where the remainder is right at two widths and not at 64 bits
        r#"typedef enum int unsigned {U0} u_t; module top; case ((-u_t'(5)) % 32'd7) 64'd4: initial $display("wide"); 6: initial $display("narrow"); default: initial $display("none"); endcase endmodule
"#,
        // a function body: its argument hides the constant `K`, whose 9 would give -7 for 1
        r#"typedef enum {Q0, Q1} q_t; module top; localparam int K = 9; function automatic int f(int K); return (q_t'(4))'(K) + q_t'(0); endfunction localparam P = f(1) + q_t'(0); initial $display("%0d", P); endmodule
"#,
        // the same, in a condition
        r#"typedef enum {Q0, Q1} q_t; module top; localparam int K = 9; function automatic int f(int K); if ((q_t'(4))'(K) + q_t'(0) == -7) return 7; return 8; endfunction localparam P = f(1) + q_t'(0); initial $display("%0d", P); endmodule
"#,
        // a function of more than 64 bits
        r#"typedef enum {Q0} q_t; module top; function automatic logic [79:0] fw(int x); return x; endfunction localparam P = 80'd1 * fw(-1) + q_t'(0); initial $display("%h", P); endmodule
"#,
        // no enum cast in it: a call beside a wide operand
        r#"module top; function automatic int fi(int x); return x; endfunction function automatic int unsigned fu(int x); return x; endfunction localparam logic [79:0] P = (80'd7 << 70) + fu(2); initial $display("%h", P); endmodule
"#,
        // an override of a typed parameter
        r#"typedef enum shortint unsigned {G0} g_t; module s #(parameter int P = 1); initial $display("%0d", P); endmodule
module top; s #(.P(-g_t'(5))) u(); endmodule
"#,
        // a constant whose type is only inferred
        r#"typedef enum {Q0} q_t; module top; localparam N = 1.5 > 1; localparam P = N ? q_t'(2) : N; localparam Q = {4{N}}; initial $display("%0d %0d", P, $bits(P)); endmodule
"#,
        // a fill beside a constant whose type is only inferred
        r#"typedef enum {Q0} q_t; module top; localparam N = 1.5 > 1; localparam P = (q_t'(2) + N) | '1; initial $display("%0d %0d", P, $bits(P)); endmodule
"#,
        // x bits in a 4-state enum
        r#"typedef enum integer {I0} i_t; module top; localparam P = i_t'(4'b1x10); initial $display("%b", P); endmodule
"#,
    ] {
        let (out, err, code) = run(src);
        assert_eq!(code, Some(1), "{src}{out}{err}");
        assert!(err.contains("VITA-E30"), "{src}{err}");
    }
}

/// 200 operators: folded where the place decides its own width, refused where the fold would have
/// to ask at each one whether a wider context changes it. Both simulators print `long` for both.
#[test]
fn a_long_expression_and_the_width_of_its_place() {
    let sum = " + 1".repeat(200);
    prints(
        &format!("typedef enum {{Q0}} q_t; module top; case (q_t'(1{sum})) 201: initial $display(\"long\"); endcase endmodule\n"),
        &["long"],
    );
    let (out, err, code) = run(&format!(
        "typedef enum {{Q0}} q_t; module top; case (q_t'(1){sum}) 201: initial $display(\"long\"); endcase endmodule\n"
    ));
    assert_eq!(code, Some(1), "{out}{err}");
}

/// Nested operands that decide their own width: each level folds the one below more than once,
/// so a deep nest is refused at once, and a shallow one folds.
#[test]
fn a_deep_nest_ends() {
    let nest = |open: &str, close: &str, n: usize| {
        format!(
            "typedef enum {} q_t; module top; localparam int P = {}q_t'(3){}; initial $display(\"%0d\", P); endmodule\n",
            "{Q0}",
            open.repeat(n),
            close.repeat(n)
        )
    };
    for (open, close) in [
        ("(1 << ", ")"),
        ("(2 ** ", ")"),
        ("(", " ? 1 : 2)"),
        ("(", " < 5)"),
        ("q_t'(", " + 1)"),
        ("{", " + 1}"),
    ] {
        let start = Instant::now();
        let (out, err, code) = run(&nest(open, close, 60));
        assert_eq!(code, Some(1), "{open} {out}{err}");
        assert!(start.elapsed() < Duration::from_secs(10), "{open}");
        let (out, err, code) = run(&nest(open, close, 3));
        assert_eq!(code, Some(0), "{open} {out}{err}");
    }
}
