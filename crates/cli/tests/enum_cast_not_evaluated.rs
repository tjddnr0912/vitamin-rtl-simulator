//! The two elaborations of a design with a cast to a keyword-based enum (`enum {…}`, `enum byte {…}`)
//! in its constant text (IEEE 1800-2017 §6.24.1). Where no cast to such an enum is evaluated, a statement's
//! and a range's among them, the design answers as it does without them, and where only a label of a
//! generate `case` is one, that `case` alone compares by types (§12.5). Else each constant has its type
//! and value from its text, and every generate `case` compares by them.
//!
//! Oracles: iverilog 13.0 and verilator 5.054, on the programs each of them runs.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// What `src` prints under `args`, and whether it ran.
fn run(src: &str, args: &[&str]) -> (String, String, bool) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_enumidle_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let r = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--top", "top"])
        .args(args)
        .arg("t.sv")
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (text(&r.stdout), text(&r.stderr), r.status.success())
}

fn prints(src: &str, args: &[&str], want: &[&str]) {
    let (out, err, ok) = run(src, args);
    assert!(ok, "{src}\n{out}{err}");
    let got: Vec<&str> = out
        .lines()
        .filter(|l| !l.starts_with("simulation ended"))
        .collect();
    assert_eq!(got, want, "{src}\n{err}");
}

/// The types every program has, and a module that says which way a `case` compares: the signed -1 is
/// no `32'hFFFF_FFFF` as a number, and is one as 32 bits beside an unsigned label.
const HEAD: &str = r#"typedef enum int {A0} e_t; localparam EN = 1;
module probe #(parameter P = -1)(); case (P) 32'hFFFF_FFFF: initial $display("by type"); default: initial $display("by number"); endcase endmodule
module c #(parameter K = 4)(); initial #1 $display("%0d", K); endmodule
module t(); endmodule
interface i #(parameter K = 4)(); initial #1 $display("%0d", K); endinterface
"#;

/// Every place of the constant text: what stands outside `top`, and in it. `@` is the cast.
const PLACES: &[(&str, &str)] = &[
    (
        "module h #(parameter K = @)(); initial #1 $display(\"%0d\", K); endmodule",
        "h u();",
    ),
    (
        "interface j #(parameter K = @)(); initial #1 $display(\"%0d\", K); endinterface",
        "j u();",
    ),
    (
        "package pk; localparam K = @; endpackage",
        "initial #1 $display(\"%0d\", pk::K);",
    ),
    (
        "localparam K = @;",
        "initial #1 $display(\"%0d\", K);",
    ),
    ("", "localparam K = @; initial #1 $display(\"%0d\", K);"),
    ("", "c #(.K(@)) u();"),
    ("", "c #(@) u();"),
    ("", "i #(.K(@)) u();"),
    ("", "c u(); defparam u.K = @;"),
    ("bind t c #(.K(@)) b();", "t u();"),
    ("", "t u(); bind t c #(.K(@)) b();"),
    (
        "",
        "if (@ == 3) initial #1 $display(\"3\"); else initial #1 $display(\"no\");",
    ),
    (
        "",
        "for (genvar g = @; g < 4; g = g + 1) begin : b initial #1 $display(\"%0d\", g); end",
    ),
    (
        "",
        "for (genvar g = 3; g <= @; g = g + 1) begin : b initial #1 $display(\"%0d\", g); end",
    ),
    (
        "",
        "for (genvar g = 3; g < 5; g = g + @) begin : b initial #1 $display(\"%0d\", g); end",
    ),
    (
        "",
        "case (@) 3: initial #1 $display(\"3\"); default: initial #1 $display(\"no\"); endcase",
    ),
    (
        "",
        "case (3) @: initial #1 $display(\"3\"); default: initial #1 $display(\"no\"); endcase",
    ),
    (
        "",
        "if (EN) begin : g localparam K = @; initial #1 $display(\"%0d\", K); end",
    ),
    (
        "",
        "if (!EN) initial $display(\"no\"); else begin : g localparam K = @; initial #1 $display(\"%0d\", K); end",
    ),
    (
        "",
        "for (genvar g = 0; g < 1; g = g + 1) begin : b localparam K = @; initial #1 $display(\"%0d\", K); end",
    ),
    (
        "",
        "case (1) 1: begin : g localparam K = @; initial #1 $display(\"%0d\", K); end endcase",
    ),
    (
        "",
        "case (1) 2: initial $display(\"no\"); default: begin : g localparam K = @; initial #1 $display(\"%0d\", K); end endcase",
    ),
];

fn program((outside, inside): (&str, &str), cast: &str) -> String {
    format!("{HEAD}{outside}\nmodule top; probe p(); {inside} endmodule\n").replace('@', cast)
}

/// One cast that is evaluated, in any place, gives the constants of the design their types. Both
/// simulators (iverilog has no `bind`, and asserts on the step of a loop). In a label it does so for the
/// `case` that it stands in: the design had an answer before such a cast had a value, and the rest of that
/// stands.
#[test]
fn one_evaluated_cast_types_every_constant() {
    for place in PLACES {
        let label = place.1.starts_with("case (3) @");
        let probe = if label { "by number" } else { "by type" };
        prints(&program(*place, "e_t'(3)"), &[], &[probe, "3"]);
    }
}

/// A cast in the arm that is not taken changes nothing, wherever it stands: the output is the one of
/// the program with a number in its place.
#[test]
fn a_cast_in_the_arm_not_taken_changes_nothing() {
    for place in PLACES {
        let with = |other: &str| run(&program(*place, &format!("(1 ? 3 : {other})")), &[]);
        let plain = with("1");
        assert!(plain.2, "{place:?} {}", plain.1);
        assert_eq!(with("e_t'(1)"), plain, "{place:?}");
    }
}

/// Three constants whose type comes from a cast in the arm that is not taken or in the default that is
/// overridden: which way a generate `if` goes, half of a real parameter, and a width. With `outside` and
/// `inside` of `top` beside them.
fn three(outside: &str, inside: &str) -> String {
    format!(
        r#"typedef enum int {{A0}} e_t; typedef enum int unsigned {{U0}} u_t; typedef enum longint {{L0}} l_t;
typedef enum logic [3:0] {{Q0}} q_t; typedef enum bit [3:0] {{Z0}} z_t; typedef struct packed {{logic [7:0] a;}} s_t;
module r #(parameter real R = e_t'(1))(); initial #1 $display("%0.3f", R / 2); endmodule
module t #(parameter P = 1)(); endmodule
module p #(parameter W = 1)(input logic [e_t'(3):0] a); endmodule
{outside}
module top; localparam EN = 1; localparam X = EN ? 3 : l_t'(1); int k = 2;
{inside}
if ((EN ? -1 : u_t'(1)) > 0) initial $display("big"); else initial $display("small");
r #(.R(3)) u(); initial #2 $display("%0d", $bits(X)); endmodule
"#
    )
}

/// A design that evaluates such a cast outside its constants had no answer before one ran, so its constants
/// have the types of the casts that they hold. Both simulators.
#[test]
fn a_cast_outside_the_constants_gives_them_their_types() {
    for inside in [
        "e_t v; initial v = e_t'(k);",
        "wire [31:0] n = e_t'(k);",
        "logic [e_t'(3):0] n;",
        "logic n [e_t'(3)];",
        "typedef logic [e_t'(3):0] w_t; w_t n;",
        "localparam logic [e_t'(3):0] T = 1;",
        "typedef enum int {E0 = e_t'(1)} g_t; g_t v;",
        "t w [e_t'(1):0] ();",
        "p w (4'd1);",
        "function automatic int f(input logic [e_t'(3):0] a); return a; endfunction\ninitial k = f(1);",
        "function automatic int f(input int a); return e_t'(a); endfunction\ninitial k = f(1);",
    ] {
        prints(&three("", inside), &[], &["big", "1.500", "64"]);
    }
}

/// So does an override that begins with a cast to an enum or a struct, which was a syntax error, in a branch that
/// is not taken and in a module without an instance too. Both simulators.
#[test]
fn an_override_that_begins_with_a_cast_gives_the_constants_their_types() {
    for inside in [
        "if (!EN) begin : d t #(.P(e_t'(2))) w(); end",
        "if (!EN) begin : d t #(e_t'(2)) w(); end",
        "if (!EN) begin : d t #(.P(e_t'(2) + 1)) w(); end",
        "t #(q_t'(5)) w();",
        "t #(.P(z_t'(5))) w();",
        "t #(.P(s_t'(5))) w();",
    ] {
        prints(&three("", inside), &[], &["big", "1.500", "64"]);
    }
    let outside = "module h(); t #(.P(e_t'(2))) w(); endmodule";
    prints(&three(outside, ""), &[], &["big", "1.500", "64"]);
}

/// So does an override of a real parameter that has no 64-bit number, which was refused in every design. Both
/// simulators.
#[test]
fn a_real_override_that_was_refused_gives_the_constants_their_types() {
    let outside = r#"module q #(parameter real R = 1.0)(); initial #3 $display("%0.3f", R); endmodule
module h #(parameter real P = e_t'(1))(); q #(.R(P / 2)) w(); endmodule"#;
    for (inside, real) in [
        ("q #(.R($signed(8'd200))) w();", "-56.000"),
        ("q w(); defparam w.R = $signed(8'd200);", "-56.000"),
        ("q #(.R({64'd3, 8'h5A})) w();", "858.000"),
        ("q #(.R(8'b1x01)) w();", "9.000"),
        ("h #(.P(-72'sd5)) w();", "-2.500"),
    ] {
        prints(&three(outside, inside), &[], &["big", "1.500", "64", real]);
    }
    let had_one = three(outside, "q #(.R(-72'sd5)) w();");
    prints(&had_one, &[], &["small", "1.000", "32", "-5.000"]);
}

/// Everything else had an answer, and has it still (`enum-cast-arm-not-taken`): no cast that is evaluated, one in
/// a statement of a module without an instance, and overrides that begin with a parenthesis, an
/// operator, a keyword or a vector type.
#[test]
fn a_design_that_had_an_answer_keeps_it() {
    for inside in [
        "",
        "if (!EN) begin : d t #(.P((e_t'(2)))) w(); end",
        "if (!EN) begin : d t #(.P(-e_t'(2))) w(); end",
        "t #(.P(int'(2))) w();",
        "typedef logic [7:0] w_t; t #(.P(w_t'(5))) w();",
    ] {
        prints(&three("", inside), &[], &["small", "1.000", "32"]);
    }
    let outside = "module h(); e_t v; int k; initial v = e_t'(k); endmodule";
    prints(&three(outside, ""), &[], &["small", "1.000", "32"]);
}

/// What the files of `parts` print where each is a unit of one library.
fn by_library(parts: &[&str]) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_enumlib_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let vita = |args: &[&str]| {
        let r = Command::new(env!("CARGO_BIN_EXE_vita"))
            .args(args)
            .current_dir(&d)
            .output()
            .expect("run vita");
        let err = String::from_utf8_lossy(&r.stderr);
        assert!(r.status.success(), "{args:?}\n{err}");
        String::from_utf8_lossy(&r.stdout).into_owned()
    };
    for (i, part) in parts.iter().enumerate() {
        let file = format!("{i}.sv");
        std::fs::write(d.join(&file), part).unwrap();
        vita(&["vcmp", "--work", "work=wl", &file]);
    }
    vita(&["velab", "-L", "work=wl", "--top", "top", "-o", "t.velab"]);
    let out = vita(&["vrun", "t.velab"]);
    let _ = std::fs::remove_dir_all(&d);
    out
}

/// A constant with such a cast gives no type to those of a design that does not name its module or package:
/// `velab -L` does not load that unit, and the answers are one.
#[test]
fn what_the_design_does_not_name_types_nothing() {
    let un = "module un; typedef enum int {B0} b_t; localparam X = b_t'(1); endmodule\n";
    let pk = "package pk; typedef enum int {B0} b_t; localparam X = b_t'(1); endpackage\n";
    let top = |inside: &str| {
        let cast = "int k = 2; e_t v; initial v = e_t'(k);";
        format!("{HEAD}module top; probe p(); {cast} {inside} endmodule\n")
    };
    for (other, inside, want) in [
        (un, "", "by number"),
        (pk, "", "by number"),
        (un, "if (!EN) begin : d un u(); end", "by type"),
    ] {
        let top = top(inside);
        prints(&format!("{other}{top}"), &[], &[want]);
        let out = by_library(&[&top, other]);
        assert_eq!(out.lines().next(), Some(want), "{top}{other}");
    }
    prints(
        &format!("{pk}{}", top("localparam Y = pk::X;")),
        &[],
        &["by type"],
    );
}

/// A message of the elaboration that is taken comes out, and once: of the first, where no cast is evaluated,
/// and of the second.
#[test]
fn a_message_comes_out_once() {
    for cast in ["(1 ? 3 : e_t'(1))", "e_t'(3)"] {
        let body = r#"localparam K = @; if (K == 3) $warning("K is %0d", K);"#;
        let (out, err, ran) = run(&program(("", body), cast), &[]);
        assert!(ran, "{err}");
        assert_eq!((out + &err).matches("K is 3").count(), 1, "{cast}: {err}");
    }
}

/// The same for one that no elaboration reads: in a module without an instance, in the default of an
/// overridden parameter, in a generate branch that is not taken, in a label behind the one that hits.
#[test]
fn a_cast_that_nothing_reads_changes_nothing() {
    for (outside, inside) in [
        (
            "module un #(parameter K = @)(); localparam X = @; c #(.K(1 + @)) u(); endmodule",
            "",
        ),
        (
            "module h #(parameter K = @)(); initial #1 $display(\"%0d\", K); endmodule",
            "h #(.K(3)) u();",
        ),
        (
            "",
            "if (!EN) begin : g localparam K = @; end else initial #1 $display(\"3\");",
        ),
        (
            "",
            "case (3) 3: initial #1 $display(\"3\"); @: initial #1 $display(\"no\"); endcase",
        ),
        (
            "",
            "case (1) 1: initial #1 $display(\"3\"); 2: begin : g localparam K = @; end endcase",
        ),
    ] {
        let with = |x: &str| run(&program((outside, inside), x), &[]);
        let plain = with("1");
        assert!(plain.2, "{inside} {}", plain.1);
        assert_eq!(with("e_t'(1)"), plain, "{outside} {inside}");
    }
}

/// A label without a value is no hit, and no error: these took `one`, `other` and `other`. Verilator (iverilog
/// asserts).
#[test]
fn a_label_that_was_passed_over() {
    prints(
        r#"typedef enum int {IDLE, RUN, HALT} st_t; typedef enum byte unsigned {Z0} z_t;
module m #(parameter MODE = 0, parameter int ID = 0)(); case (MODE) st_t'(1): initial #(ID) $display("%0d run", ID); 1: initial #(ID) $display("%0d one", ID); default: initial #(ID) $display("%0d other", ID); endcase endmodule
module top; m #(.MODE(1), .ID(1)) a(); m #(.ID(2)) b();
if (1) begin : g case (3) 1, z_t'(2) + 1: initial #3 $display("3 hit"); default: initial #3 $display("3 other"); endcase end
endmodule
"#,
        &[],
        &["1 run", "2 other", "3 hit"],
    );
}

/// Beside something without a size, a string or a constant from a real, numbers decide. A label with a cast
/// was passed over in a design that ran, and it is a hit now where it equals the expression in every type.
/// Both simulators.
#[test]
fn a_case_with_something_without_a_size() {
    prints(
        r#"typedef enum {Q0} q_t; typedef enum byte unsigned {Z0} z_t;
module top #(parameter S = "X"); localparam K = int'(9.4);
case (9) q_t'(8): initial #1 $display("1 C"); K: initial #1 $display("1 A"); default: initial #1 $display("1 D"); endcase
case (5) q_t'(5): initial #2 $display("2 A"); S: initial #2 $display("2 S"); default: initial #2 $display("2 D"); endcase
case (5) S: initial #3 $display("3 S"); z_t'(5): initial #3 $display("3 A"); default: initial #3 $display("3 D"); endcase
endmodule
"#,
        &[],
        &["1 A", "2 A", "3 A"],
    );
    prints(
        r#"typedef enum {Q0} q_t; localparam LIVE = q_t'(1);
module top #(parameter S = "X"); localparam K = int'(9.4);
case (88) S: initial #1 $display("1 A"); default: initial #1 $display("1 D"); endcase
case (K) 9: initial #2 $display("2 A"); default: initial #2 $display("2 D"); endcase
case (9) S: initial #3 $display("3 S"); K: initial #3 $display("3 A"); default: initial #3 $display("3 D"); endcase
endmodule
"#,
        &[],
        &["1 A", "2 A", "3 A"],
    );
}

/// The sign that an untyped constant states is not read (`unsigned-param-signed-override`), beside a cast
/// that no elaboration evaluates as well.
#[test]
fn a_stated_sign_beside_a_cast_that_is_not_evaluated() {
    let with = |x: &str| {
        let src = format!("typedef enum int {{A0}} e_t; module top; localparam C = 1 ? 3 : {x}; localparam unsigned Q = -8'sd5; localparam signed R = 8'd200; initial $display(\"%0d %0d %0d\", C, Q, R); endmodule\n");
        run(&src, &[])
    };
    assert!(with("1").2);
    assert_eq!(with("e_t'(1)"), with("1"));
}

/// A real parameter whose default is such a cast takes the integer of an integral override, with its sign,
/// and `u.P` reads it: what it did before the default had a value. Both simulators.
#[test]
fn an_integral_override_of_a_real_parameter() {
    prints(
        r#"typedef enum {Q0} q_t; typedef enum longint unsigned {M0} m_t;
module r #(parameter real P = m_t'(-1), parameter int ID = 0)(); localparam Q = 1 ? P : 4; if (P > 3) initial #(ID) $display("%0d big %0d", ID, Q); else initial #(ID) $display("%0d small %0d", ID, Q); endmodule
module w #(parameter real P = q_t'(3), parameter int ID = 0)(); if (P > 100) initial #(ID) $display("%0d big %f", ID, P); else initial #(ID) $display("%0d small %f", ID, P); endmodule
module i #(parameter int P = 9, parameter int ID = 0)(); initial #(ID) $display("%0d %0d", ID, P); endmodule
module h #(parameter real P = q_t'(3), parameter int ID = 0)(); i #(.P(P), .ID(ID)) u(); endmodule
module top; localparam int SI = -56;
r #(SI, 1) a(); r #($signed(8'd200), 2) b(); r #(5, 3) c(); w #(-72'sd5, 4) d(); h #(-72'sd5, 5) e(); h #("abcd", 6) f();
initial #7 $display("7 %0d", c.P);
endmodule
"#,
        &[],
        &[
            "1 small -56",
            "2 small -56",
            "3 big 5",
            "4 small -5.000000",
            "5 -5",
            "6 1633837924",
            "7 5",
        ],
    );
}

/// `-GMODE=1` is an override by a 32-bit literal, and compares with a cast as one. Both simulators.
#[test]
fn a_top_level_override_has_a_type() {
    let src = r#"module top #(parameter MODE = 0, parameter W = 4, parameter int unsigned N = 9);
typedef enum int {IDLE, RUN, HALT} st_t; typedef enum longint {L0} l_t; localparam st_t DEF = st_t'(2);
case (MODE) st_t'(1): initial #1 $display("run"); DEF: initial #1 $display("halt"); default: initial #1 $display("other"); endcase
case (W) l_t'(-3): initial #2 $display("A"); default: initial #2 $display("D"); endcase
localparam X = W + st_t'(0); initial #3 $display("%0d %0d %0d", X, $bits(X), N);
endmodule
"#;
    prints(src, &[], &["other", "D", "4 32 9"]);
    prints(
        src,
        &["-GMODE=1", "-GW=-3", "-GN=12"],
        &["run", "A", "-3 32 12"],
    );
    prints(src, &["-GMODE=8'd2"], &["halt", "D", "4 32 9"]);
}

/// A constant that has no typed value (a real under a cast, a fill as an override) is read as it was: by
/// number, and not by the type recorded for it. Both simulators.
#[test]
fn a_constant_without_a_typed_value() {
    prints(
        r#"package pk; typedef enum longint {L0} l_t; localparam unsigned K = shortint'(-2.5); endpackage
import pk::l_t;
module tp #(parameter type T = int, parameter T P = -2.5)(); case (P) l_t'(-3): initial #2 $display("2 A"); default: initial #2 $display("2 D"); endcase endmodule
module n #(parameter P = 1)(); localparam shortint S = -3; case (S) P: initial #4 $display("4 A"); -3: initial #4 $display("4 B"); default: initial #4 $display("4 D"); endcase endmodule
module top; localparam unsigned K = int'(-2.5);
case (K) l_t'(-3): initial #1 $display("1 A"); default: initial #1 $display("1 D"); endcase
tp #(.T(int unsigned)) t(); case (pk::K) l_t'(-3): initial #3 $display("3 A"); default: initial #3 $display("3 D"); endcase
n #(.P('1)) u();
endmodule
"#,
        &[],
        &["1 D", "2 D", "3 D", "4 B"],
    );
}

/// A `case` with a cast and something without a size is refused in a design that had no answer before, for
/// its own constant or for a statement: that size decides what the label is. Such a constant, a string, and a
/// call of a function whose body holds a cast. Both simulators print `A`.
#[test]
fn a_case_with_something_without_a_size_where_nothing_ran() {
    for (src, at) in [
        (
            r#"module leaf #(parameter P = 0)(); typedef enum int {S0, S1, S2} st_t; localparam st_t DEF = st_t'(2);
case (P) st_t'(3): initial $display("A"); DEF: initial $display("D"); default: initial $display("Z"); endcase endmodule
module top; leaf #(.P(int'(3.0))) u(); endmodule
"#,
            "t.sv:2:7",
        ),
        (
            r#"typedef enum int {Q0, Q1, Q2} q_t; module n #(parameter S = "X")();
case (9) q_t'(8) + 1: initial $display("A"); S: initial $display("S"); default: initial $display("D"); endcase endmodule
module top; q_t v; int k = 2; initial v = q_t'(k); n #(.S("IDL")) u(); endmodule
"#,
            "t.sv:2:46",
        ),
        (
            r#"typedef enum int {P0} p_t; module top; function automatic int g(input int x); g = p_t'(x); endfunction
case (3) g(3): initial $display("A"); p_t'(9): initial $display("B"); default: initial $display("D"); endcase endmodule
"#,
            "t.sv:2:10",
        ),
    ] {
        let (out, err, ok) = run(src, &[]);
        assert!(!ok, "{out}");
        assert!(err.contains("VITA-E3009") && err.contains(at), "{err}");
    }
}

/// A size cast over an untyped constant whose value is a cast, of an overridden parameter or as an
/// override itself, computes at its own width: `16'(G + G)` over 254 is 508. In a design without a cast
/// to an enum and in one with it. Both simulators.
#[test]
fn a_size_cast_over_a_constant_over_a_cast() {
    let vector = r#"module n #(parameter P = 1, parameter int ID = 0)(); localparam G = b_t'(P); initial #(ID) $display("%0d %h", ID, 16'(G + G)); endmodule
module v #(parameter V = 1, parameter int ID = 0)(); initial #(ID) $display("%0d %h", ID, 16'(V + V)); endmodule
module top; localparam OFF = off_t'(100); localparam G = q_t'(5); localparam signed H = ~G; n #(.P(254), .ID(1)) a(); v #(.V(OFF), .ID(2)) b(); initial #3 $display("3 %h", int'(H));
"#;
    let types = "package gon; typedef enum shortint {G0} g_t; typedef logic [7:0] b_t; typedef logic signed [7:0] off_t; typedef logic [3:0] q_t;";
    prints(
        &format!("{types} endpackage\nimport gon::*;\n{vector}endmodule\n"),
        &[],
        &["1 01fc", "2 00c8", "3 fffffffa"],
    );
    prints(
        &format!(
            r#"{types} localparam LIVE = g_t'(5); endpackage
import gon::*;
module e #(parameter P = 1, parameter int ID = 0)(); typedef enum byte unsigned {{Z0}} z_t; localparam G = z_t'(P); localparam signed H = ~G; initial #(ID) $display("%0d %h %h", ID, 16'(G + G), int'(H)); endmodule
{vector}e #(.P(254), .ID(4)) c(); endmodule
"#
        ),
        &[],
        &["1 01fc", "2 00c8", "3 fffffffa", "4 01fc 00000001"],
    );
}
