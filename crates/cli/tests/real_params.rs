//! REAL-valued parameters and localparams — `localparam real R = 1.5`.
//!
//! Every form was loud ("parameter `R` value is not a foldable constant expression")
//! even for a plain literal, while a real VARIABLE (`real r = 1.5;`) already worked.
//! `parameter real` is a common RTL idiom (clock periods, scaling constants), and
//! iverilog supports all of these forms, so this is a straight oracle-backed gap.
//!
//! Mechanism mirrors the existing STRING-parameter precedent exactly: a real has no
//! i64 value, so it is kept out of `params` and held in a `real_param_raw` side map
//! as its RAW literal text, then folded on read to the same const the literal itself
//! would produce. The read rides the same innermost-wins re-derivation over the
//! COMBINED binding set that the string path uses — an independent walk over the side
//! map alone would match an OUTER real param even when an inner net or numeric param
//! shadows it, resolving one name two different ways.
//!
//! ⚠️ This header's "deliberately still loud" list has been overtaken twice and is
//! kept as written history, not as current behaviour. Real ARITHMETIC in the
//! initializer folds (§4.5.232 built the real const domain the old text says does not
//! exist), a real PACKAGE parameter binds (§4.5.377), and a real reaching an INTEGER
//! context converts at an explicit boundary (§4.5.381).
//!
//! What is still loud, and why, now lives in ROADMAP §0 T2 item 8 and in
//! `real_int_context.rs`'s header. The short version: OVERRIDING a real parameter
//! (`#(.R(2.5))` — the override channel is i64), and an IMPLICIT conversion in a width
//! bound or a replication count, where the two oracles disagree in opposite
//! directions and there is no answer to match.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_raw(src: &str) -> (String, bool, String) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_rparam_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(&path)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    let so = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut s = String::new();
    for l in so.lines().filter(|l| !l.starts_with("simulation ended")) {
        s.push_str(l);
        s.push('\n');
    }
    (
        s,
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn run(src: &str) -> String {
    let (out, ok, err) = run_raw(src);
    assert!(ok, "expected success, stderr:\n{err}");
    out
}

fn loud(src: &str, needle: &str) {
    let (_, ok, err) = run_raw(src);
    assert!(!ok, "expected a loud reject");
    assert!(err.contains(needle), "unexpected diagnostic:\n{err}");
}

#[test]
fn localparam_real_literal() {
    let out = run("module t;\n\
           localparam real R = 1.5;\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n");
    assert_eq!(out, "1.5\n");
}

#[test]
fn body_parameter_real() {
    let out = run("module t;\n\
           parameter real R = 2.25;\n\
           initial $display(\"%0.2f\", R);\n\
         endmodule\n");
    assert_eq!(out, "2.25\n");
}

#[test]
fn header_parameter_real() {
    let out = run("module t #(parameter real R = 1.5) ();\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n");
    assert_eq!(out, "1.5\n");
}

#[test]
fn untyped_localparam_with_a_real_value() {
    // IEEE §6.20.2: the type follows the value, so this is a real parameter.
    let out = run("module t;\n\
           localparam R = 1.5;\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n");
    assert_eq!(out, "1.5\n");
}

#[test]
fn negative_and_scientific_literals() {
    let out = run("module t;\n\
           localparam real N = -1.5;\n\
           localparam real S = 1.5e3;\n\
           initial $display(\"%0.1f %0.1f\", N, S);\n\
         endmodule\n");
    assert_eq!(out, "-1.5 1500.0\n");
}

#[test]
fn real_param_in_a_runtime_expression() {
    let out = run("module t;\n\
           localparam real R = 1.5;\n\
           real x;\n\
           initial begin x = R * 2.0; $display(\"%0.1f\", x); end\n\
         endmodule\n");
    assert_eq!(out, "3.0\n");
}

#[test]
fn real_param_matches_the_same_literal_written_inline() {
    // The vita-internal equivalence: reading the param must fold to exactly what the
    // literal itself folds to.
    let out = run("module t;\n\
           localparam real R = 2.5;\n\
           real a, b;\n\
           initial begin\n\
             a = R; b = 2.5;\n\
             $display(\"%0.1f %0.1f %0d\", a, b, a == b);\n\
           end\n\
         endmodule\n");
    assert_eq!(out, "2.5 2.5 1\n");
}

#[test]
fn inner_binding_shadows_an_outer_real_param() {
    // The read must re-derive the innermost binding over the COMBINED set. Resolving
    // the side map independently would return the outer 1.5 inside the function.
    let out = run("module t;\n\
           localparam real R = 1.5;\n\
           function automatic real f();\n\
             real R;\n\
             R = 9.5;\n\
             return R;\n\
           endfunction\n\
           initial $display(\"%0.1f %0.1f\", R, f());\n\
         endmodule\n");
    assert_eq!(out, "1.5 9.5\n");
}

#[test]
fn per_instance_real_parameter_defaults() {
    let out = run("module m #(parameter real R = 1.5) ();\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n\
         module t;\n\
           m a();\n\
           m b();\n\
           initial #1 $finish;\n\
         endmodule\n");
    assert_eq!(out, "1.5\n1.5\n");
}

// ── integer parameters must be completely unaffected ─────────────────────────

#[test]
fn integer_parameters_and_overrides_unaffected() {
    let out = run("module m #(parameter int W = 4) ();\n\
           initial $display(\"%0d\", W);\n\
         endmodule\n\
         module t;\n\
           m #(.W(9)) u();\n\
           localparam int L = 3;\n\
           initial begin #1 $display(\"%0d\", L); $finish; end\n\
         endmodule\n");
    assert_eq!(out, "9\n3\n");
}

// ── shapes that must stay loud ───────────────────────────────────────────────

#[test]
fn real_arithmetic_initializer_folds_in_the_real_domain() {
    // There is a real const-fold path now: `+ - * / **`, comparisons and a ternary
    // all evaluate in f64, and an INTEGER operand promotes (§11.8.1), so `10 / 4.0`
    // is 2.5 rather than 2. Every value pinned to LIVE iverilog 13.0.
    let out = run("module t;\n\
           localparam real A = 2.0 + 3.0, B = 2.0 * 3.5, C = 7.0 / 2.0;\n\
           localparam real D = 9.0 - 1.5, E = 2.0 ** 3.0, F = 10 / 4.0;\n\
           localparam real G = A + B, H = (2.0 > 1.0) ? 1.5 : 2.5;\n\
           initial $display(\"R=%0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f\", \
                            A, B, C, D, E, F, G, H);\n\
         endmodule\n");
    assert!(
        out.contains("R=5.0000 7.0000 3.5000 7.5000 8.0000 2.5000 12.0000 1.5000"),
        "real arithmetic folds; got:\n{out}"
    );
}

#[test]
fn overriding_a_real_parameter_is_loud() {
    // The override machinery is i64-only. Before this slice the real param decl was
    // itself loud so the design never ran; without an explicit reject it would now
    // run with the DECLARED DEFAULT (1.5) where iverilog gives 2.5 — wrong output at
    // exit 0. Reject instead.
    loud(
        "module m #(parameter real R = 1.5) ();\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n\
         module t;\n\
           m #(.R(2.5)) u();\n\
           initial #1 $finish;\n\
         endmodule\n",
        "with a real value is unsupported",
    );
}

#[test]
fn a_package_real_parameter_folds_through_the_scope_operator() {
    // ⚠️ This test asserted the OPPOSITE until §3 ⑨. The package fold was the FOURTH
    // copy of the parameter-declaration fold and the only one that never learned the
    // real or string domains, so `localparam real R = 2.5;` was loud on its own bare
    // LITERAL inside a package while the identical line at module scope was correct.
    // Both oracles accept it.
    let out = run("package pk;\n\
           localparam real R = 2.5;\n\
         endpackage\n\
         module t;\n\
           initial $display(\"%0.1f\", pk::R);\n\
         endmodule\n");
    assert_eq!(out, "2.5\n");
}

#[test]
fn a_package_real_parameter_keeps_its_domain_across_the_boundary() {
    // The silent-wrong half of the same root, and the reason this is not merely a
    // loud-to-supported promotion: the VALUE crossed correctly (`pk::PR` rendered
    // 3.000000) while the DOMAIN did not, so `pk::PR / 2` divided in the integer domain
    // and answered 1 where iverilog and verilator both say 1.5 — at exit 0. Recorded in
    // ROADMAP §2 and in the user manual's limitations page, both now corrected.
    let out = run("package pk;\n\
           parameter real PR = 3;\n\
         endpackage\n\
         module t;\n\
           initial $display(\"%0.1f\", pk::PR / 2);\n\
         endmodule\n");
    assert_eq!(out, "1.5\n");
}

#[test]
fn a_wildcard_imported_real_parameter_is_still_loud() {
    // The one shape §3 ⑨ deliberately did NOT open, pinned so the next attempt starts
    // from a measured statement. `pk::R` above resolves through the package's own maps;
    // a WILDCARD import instead re-binds each package constant into the importing
    // scope, and that machinery (`apply_import_consts`) binds `params` — i64 — with the
    // §26.8 wildcard-origin and ambiguity bookkeeping threaded through two call sites.
    // Giving the string and real side maps the same treatment is real plumbing, not a
    // routing note, so it is its own item. It stays LOUD, never silent.
    let (_, ok, err) = run_raw(
        "package pk;\n\
           localparam real R = 2.5;\n\
         endpackage\n\
         module t;\n\
           import pk::*;\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n",
    );
    assert!(!ok, "the wildcard-imported form must stay loud");
    assert!(
        err.contains("R") && !err.contains("not a foldable constant"),
        "the old message named the FOLD, which now succeeds; the remaining gap is the \
         import binding and the diagnostic should not claim otherwise:\n{err}"
    );
}

/// A whole package real read through an import is its INTEGER twin in every operator, KNOWN
/// WRONG in the first line: Icarus 13.0 and Verilator 5.054 print `3 2` there (5 / 2 = 2.5
/// and 9 / 5 = 1.8, rounded by `%0d`), and `p::R / 2` is 3 here too. Neither simulator takes
/// the whole program (`{R}` is not legal for a real), so the other lines are this tool's own.
#[test]
fn a_whole_real_parameter_through_an_import_reads_as_an_integer_known_wrong() {
    for import in ["import p::*;", "import p::R;"] {
        let out = run(&format!(
            "package p; localparam real R = 5; endpackage\n\
             module top;\n\
               {import}\n\
               int a[0:7] = '{{10, 11, 12, 13, 14, 15, 16, 17}};\n\
               int n = 9;\n\
               initial begin\n\
                 $display(\"%0d %0d\", R / 2, n / R);\n\
                 $display(\"%0d\", n % R);\n\
                 $display(\"%0d %0d\", $bits({{R}}), {{8'd1, R}});\n\
                 $display(\"%0d\", a[R]);\n\
                 $display(\"%0d %0d\", p::R / 2, R);\n\
               end\n\
             endmodule\n"
        ));
        assert_eq!(out, "2 1\n4\n32 4294967301\n15\n3 5\n", "{import}");
    }
}

#[test]
fn real_param_in_a_replication_count_converts_at_the_cast() {
    // ⚠️ This pin asserted a loud reject, and it was right to at the time: a real
    // param is kept out of `params`, so a constant-required context without its own
    // gate folded it to a SILENT 0 — `{int'(R){1'b1}}` printed `0` where iverilog
    // prints `11` — and the gate that stopped that was the ladder's only move then.
    //
    // §0 T2 gave the gate a boundary instead of a blanket. `int'(R)` is an EXPLICIT
    // conversion (§6.24.1), so the count folds through the real domain and the f64
    // never reaches the IR. Both oracles: `11`.
    //
    // The BARE spelling is still loud, and that is not a leftover — see
    // `a_bare_real_replication_count_stays_loud` in `real_int_context.rs`, where
    // iverilog rejects and verilator replicates.
    let out = run("module t;\n\
           localparam real R = 2.0;\n\
           initial $display(\"%b\", {int'(R){1'b1}});\n\
         endmodule\n");
    assert_eq!(out, "11\n");
}

#[test]
fn integer_replication_counts_unaffected() {
    let out = run("module t;\n\
           localparam int N = 2;\n\
           initial $display(\"%b\", {N{1'b1}});\n\
         endmodule\n");
    assert_eq!(out, "11\n");
}

#[test]
fn a_bare_real_param_in_a_width_bound_is_loud() {
    // A real param has no integral value here, and three wrong answers were tried
    // before: folding to None left `$clog2(R)` with NO diagnostic and a silent 1-bit
    // width; converting at the const-eval LEAF destroyed the real value before the
    // enclosing expression chose its context; and an i64 twin for an exactly-integral
    // real let the INTEGER domain answer real expressions at four other const-eval
    // sites (wrong generate branch, truncated generate-scope real param).
    //
    // ⚠️ This used to cover the `$clog2(R)` spelling too. §0 T2 converts THAT one —
    // it is an explicit conversion, and both oracles agree on the result — so the
    // sibling below pins it by value. What stays loud is the IMPLICIT bound, and the
    // reason is no longer "vita cannot": the oracles split (iverilog sizes it 4,
    // verilator rejects the whole design), so this is the rung to stand on.
    loud(
        "module t;\n  localparam real R = 4.0;\n  \
         logic [R-1:0] x; initial begin x=0; $display(\"%0d\", $bits(x)); end\nendmodule\n",
        "real parameter is not an integral constant",
    );
}

#[test]
fn an_explicitly_converted_real_param_sizes_a_width() {
    // The sibling of the cell above: `$clog2(4.0)` is 2 on both oracles, and a real
    // has no bit pattern for §20.8.1 to read, so the call converts (§6.24.1) and
    // takes the log of that. `8.5` rounds to 9 first ⇒ 4, which is what makes this a
    // conversion rather than a truncation (a truncating read would give 3).
    let out = run("module t;\n\
           localparam real R = 4.0, S = 8.5;\n\
           logic [$clog2(R)-1:0] y;\n\
           logic [$clog2(S)-1:0] z;\n\
           initial $display(\"%0d %0d\", $bits(y), $bits(z));\n\
         endmodule\n");
    assert_eq!(out, "2 4\n");
}

#[test]
fn a_non_integral_real_never_folds_into_the_integer_domain() {
    // THE invariant: converting at the const-eval LEAF destroyed the real value
    // before the enclosing expression chose its context — `R > 2` with R = 2.4 took
    // the wrong generate branch and `R == 2` folded TRUE. A real is converted at the
    // CONTEXT boundary or nowhere, so a non-integral one in an integer context stays
    // loud (iverilog rounds; that is a recorded capability gap, not a correctness
    // one). An integer parameter initialized from a real comparison has no boundary
    // to convert at, so it stays loud too.
    // ⚠️ The invariant is about the LEAF, and two of the three cells that used to
    // stand here were not testing it. `localparam int A = (R == 2);` and
    // `logic [$clog2(R)-1:0]` both have a context boundary — a declared-integral type
    // and an explicit conversion — so §0 T2 converts them AT that boundary, whole
    // expression first, and both agree with iverilog (0 and 4). Converting there is
    // what the invariant PRESCRIBES; only a leaf conversion violates it. They moved
    // to `real_int_context.rs`. What is left here is the shape with no boundary at
    // all: a bare real in a width bound, where the oracles also split.
    let (_, ok, _) = run_raw(
        "module t;\n  localparam real R = 2.5;\n  logic [R-1:0] x;\n           \
         initial begin x=0; $display(\"%0d\", $bits(x)); end\nendmodule\n",
    );
    assert!(!ok, "a bare real in a width bound must stay loud");
    // …and the leaf itself never converts: `R > 2` with R = 2.4 must still be decided
    // in the REAL domain (true), not on a truncated 2, and `R == 2` must stay false.
    let out = run("module t;\n\
           parameter real R = 2.4;\n\
           localparam int A = (R == 2), B = (R > 2);\n\
           initial $display(\"E=%0d %0d\", A, B);\n\
         endmodule\n");
    assert!(
        out.contains("E=0 1"),
        "real comparison stays real; got:\n{out}"
    );
    // …while the real-to-real shapes that were loud only for lack of machinery now
    // fold, and agree with iverilog.
    let out = run("module t;\n\
           localparam real A = 1.5, B = A;\n\
           localparam real CLK = 5.0, HALF = CLK/2;\n\
           initial $display(\"V=%0.2f %0.2f\", B, HALF);\n\
         endmodule\n");
    assert!(
        out.contains("V=1.50 2.50"),
        "real alias / expression; got:\n{out}"
    );
}

#[test]
fn same_named_real_params_in_different_modules_do_not_bleed() {
    // The side map is FQ-keyed and the read re-derives the FQ key from the current
    // prefix, so distinct instances get distinct entries without the save/restore
    // that `params` needs.
    let out = run("module a;\n\
           localparam real R = 1.5;\n\
           initial $display(\"a=%0.1f\", R);\n\
         endmodule\n\
         module b;\n\
           localparam int R = 7;\n\
           initial $display(\"b=%0d\", R);\n\
         endmodule\n\
         module t;\n\
           a ia();\n\
           b ib();\n\
           initial #1 $finish;\n\
         endmodule\n");
    assert_eq!(out, "a=1.5\nb=7\n");
}

#[test]
fn real_param_survives_real_math_and_formats() {
    let out = run("module t;\n\
           localparam real R = 2.25;\n\
           initial $display(\"%0.2f %e %g %0d\", R, R, R,\n\
                            $realtobits(R) == $realtobits(2.25));\n\
         endmodule\n");
    assert_eq!(out, "2.25 2.250000e+00 2.25 1\n");
}

#[test]
fn nested_sign_on_a_real_literal() {
    // Negating the raw TEXT built "--1.25", which parses to a silent 0.0. The value is
    // negated instead, so nesting works.
    let out = run("module t;\n\
           localparam real A = -(-1.25);\n\
           localparam real B = -(-(-4.5));\n\
           initial $display(\"%0.2f %0.1f\", A, B);\n\
         endmodule\n");
    assert_eq!(out, "1.25 -4.5\n");
}

#[test]
fn integer_literal_initializing_a_real_param() {
    // Keyed on the DECLARED type, not the initializer's literal form: `parameter real
    // R = 3` is a real parameter, so `R/2` is 1.5 and `$realtobits` is the f64 pattern.
    // Keying on the literal made it bind as an i64 param that integer-divided to 1.0.
    let out = run("module t;\n\
           parameter real R = 3;\n\
           initial $display(\"%0.1f %h\", R/2, $realtobits(R));\n\
         endmodule\n");
    assert_eq!(out, "1.5 4008000000000000\n");
}

#[test]
fn real_select_index_is_loud() {
    // IEEE §11.5.1 wants an integral index. A real one folded to 0, so `v[R]` read the
    // wrong bit, a real part-select bound produced a multi-megabit X, and a real lvalue
    // index silently DROPPED the write.
    //
    // A NON-INTEGRAL value is the loud case. An exactly-integral real (`R = 4`) is
    // instead CONVERTED at this boundary — see `lower_index_expr` — because a real
    // param with an exact i64 twin lowers as real yet has an unambiguous integral
    // meaning. Rejecting those took 13 oracle-correct designs loud.
    for body in [
        "$display(\"%b\", v[R]);",
        "$display(\"%b\", v[T:R]);",
        "$display(\"%b\", v[R+:2]);",
        "v[R] = 1'b1;",
    ] {
        loud(
            &format!(
                "module t;\n\
                   parameter real R = 1.5, T = 2.5;\n\
                   logic [7:0] v = 8'b0000_0110;\n\
                   initial begin {body} end\n\
                 endmodule\n"
            ),
            "must be integral, not real",
        );
    }
}

#[test]
fn integer_selects_are_unaffected() {
    let out = run("module t;\n\
           localparam int I = 1;\n\
           logic [7:0] v = 8'b0000_0110;\n\
           int q[];\n\
           initial begin\n\
             q = new[3]; q[1] = 7;\n\
             $display(\"%b %b %b %0d\", v[I], v[2:1], v[I+:2], q[I]);\n\
             v[I] = 1'b0; $display(\"%b\", v);\n\
           end\n\
         endmodule\n");
    assert_eq!(out, "1 11 11 7\n00000100\n");
}

#[test]
fn unfoldable_override_of_a_real_target_is_loud() {
    // Not just a real LITERAL override: any override that fails to fold against a
    // real-typed target must reject, or the design runs with the declared default —
    // the wrong value at exit 0, where before this slice the decl itself was loud.
    for ovr in ["1.5 + 0.5", "sig"] {
        loud(
            &format!(
                "module m #(parameter real R = 1.5) ();\n\
                   initial $display(\"R=%0.2f\", R);\n\
                 endmodule\n\
                 module t;\n\
                   logic [3:0] sig;\n\
                   m #(.R({ovr})) u();\n\
                   initial begin sig = 1; #1 $finish; end\n\
                 endmodule\n"
            ),
            "the override of real parameter",
        );
    }
}

/// A real parameter stays real under a string or under a constant of more than 64 bits: a generate
/// `if` and an integer constant divide it as one. Both simulators.
#[test]
fn an_override_without_an_i64_is_divided_as_a_real() {
    let out = run(
        r#"module n #(parameter real P = 2.5, parameter int ID = 0)(); localparam int I = P / 7;
if (P / 7 > 3561.5) initial #(ID) $display("%0d gt %0d", ID, I); else initial #(ID) $display("%0d le %0d", ID, I);
endmodule
module top; n #("ac", 1) a(); n #(.P("ab"), .ID(2)) b(); n #(.ID(3)) c(); defparam c.P = "ac"; n #(.P({64'd0, 24'd24931}), .ID(4)) d(); endmodule
"#,
    );
    assert_eq!(out, "1 gt 3562\n2 le 3561\n3 gt 3562\n4 gt 3562\n");
}

#[test]
fn positional_real_override_is_loud() {
    loud(
        "module m #(parameter real R = 1.5) ();\n\
           initial $display(\"%0.1f\", R);\n\
         endmodule\n\
         module t;\n\
           m #(2.5) u();\n\
           initial #1 $finish;\n\
         endmodule\n",
        "overriding a parameter with a real value",
    );
}

#[test]
fn empty_named_override_still_keeps_the_default() {
    // `.W()` legally means "keep the default" and must NOT be mistaken for an override
    // that failed to fold.
    let out = run("module m #(parameter int W = 5) ();\n\
           initial $display(\"W=%0d\", W);\n\
         endmodule\n\
         module t;\n\
           m #(.W()) u();\n\
           initial #1 $finish;\n\
         endmodule\n");
    assert_eq!(out, "W=5\n");
}

#[test]
fn non_real_unfoldable_override_is_loud() {
    // ⚠️ This test used to assert the OPPOSITE — that a non-constant override of an
    // integer param warns ("default kept") and the child runs on with its declared
    // default at exit 0. The aes_top report named that as the silent risk it is: a
    // parameter chosen by the instantiator decides port widths and generate branches,
    // so quietly substituting a different one is a different design, not a smaller
    // one. iverilog rejects this source too ("A reference to a net or variable (`sig')
    // is not allowed in a constant expression"), so loud is also the oracle's answer.
    let (_o, ok, err) = run_raw(
        "module m #(parameter int W = 5) ();\n\
           initial $display(\"W=%0d\", W);\n\
         endmodule\n\
         module t;\n\
           logic [3:0] sig;\n\
           m #(.W(sig)) u();\n\
           initial begin sig = 1; #1 $finish; end\n\
         endmodule\n",
    );
    assert!(!ok, "a non-constant override must not be silently dropped");
    assert!(
        err.contains("VITA-E3009") && err.contains("declared default"),
        "the diagnostic must say what was substituted: {err}"
    );
}

#[test]
fn an_exact_integer_real_param_keeps_every_integral_capability() {
    // `parameter real R = 4;` const-folds to an exact i64, so it is registered in BOTH
    // `real_param_val` and `params`: the two representations agree. Binding it real-ONLY
    // took eight byte-correct designs loud — a descent down the accuracy ladder, since
    // every one of these worked before real params were supported at all.
    for (body, want) in [
        (
            "logic [R-1:0] v; initial begin v=5; $display(\"%0d %0d\", $bits(v), v); end",
            "4 5",
        ),
        (
            "logic [7:0] arr [R]; initial $display(\"%0d\", $size(arr));",
            "4",
        ),
        ("localparam int W = R; initial $display(\"%0d\", W);", "4"),
        (
            "generate if (R > 2) begin initial $display(\"gt\"); end \
             else begin initial $display(\"le\"); end endgenerate",
            "gt",
        ),
    ] {
        let src = format!("module t;\n  parameter real R = 4;\n  {body}\nendmodule\n");
        let (out, ok, _) = run_raw(&src);
        assert!(ok, "expected support, got a reject for:\n{src}");
        assert!(out.contains(want), "want {want:?} in {out:?}\n{src}");
    }
    // …and it still divides in the REAL domain, which is why it is bound real at all.
    let (out, ok, _) = run_raw(
        "module t;\n  parameter real R = 3;\n  initial $display(\"%0.4f\", R/2);\nendmodule\n",
    );
    assert!(ok);
    assert!(out.contains("1.5000"), "R/2 must be 1.5, got {out:?}");
}

#[test]
fn an_override_that_folds_applies_to_a_real_formal() {
    // `#(.R(i+2))` on a real formal is legal and the oracle answers it; rejecting it
    // was a false-loud. Only an override that does NOT fold stays unsupported.
    let (out, ok, _) = run_raw(
        "module sub #(parameter real R = 1.5) ();\n  initial $display(\"R=%0.2f\", R);\n\
         endmodule\nmodule t;\n  genvar i;\n  generate for (i=0;i<2;i=i+1) begin : g\n    \
         sub #(.R(i+2)) u();\n  end endgenerate\nendmodule\n",
    );
    assert!(ok, "folded override must apply, got:\n{out}");
    assert!(
        out.contains("R=2.00") && out.contains("R=3.00"),
        "got {out:?}"
    );
}

#[test]
fn a_real_param_reached_through_a_const_function_call_is_loud() {
    // `count_reads_real_param` had no `Call` arm and `nonconst_bound_reason` does not
    // descend into call args either, so a real param smuggled through a const function
    // hit NEITHER net: `logic [f(R)-1:0]` folded to None and silently became 1 bit.
    let pre = "module t;\n  parameter real R = 8.0;\n  \
               function automatic int f(input int x); return x; endfunction\n  ";
    for body in [
        "logic [f(R)-1:0] v; initial begin v=5; $display(\"%0d\", $bits(v)); end",
        "logic [7:0] arr [f(R)]; initial $display(\"%0d\", $size(arr));",
        "initial $display(\"%b\", {f(R){1'b1}});",
    ] {
        let src = format!("{pre}{body}\nendmodule\n");
        let (_, ok, _) = run_raw(&src);
        assert!(!ok, "expected a loud reject for:\n{src}");
    }
}

#[test]
fn a_real_valued_override_of_an_integral_formal_is_loud() {
    // The sibling guard tested a real LITERAL; this slice newly made real-VALUED
    // override expressions reachable, and those fell into warn-and-keep-default —
    // the child silently ran with the wrong parameter (and the wrong port width).
    for ovr in ["#(R)", "#(.W(R))", "#(.W(R+1))"] {
        let src = format!(
            "module sub #(parameter W = 8) (output logic [31:0] o);\n  assign o = W;\n\
             endmodule\nmodule t;\n  parameter real R = 4.5;\n  logic [31:0] o;\n  \
             sub {ovr} u(o);\n  initial #1 $display(\"W=%0d\", o);\nendmodule\n"
        );
        let (_, ok, _) = run_raw(&src);
        assert!(!ok, "expected a loud reject for:\n{src}");
    }
    // …but an EXACT integer twin still folds and applies, matching the oracle.
    let (out, ok, _) = run_raw(
        "module sub #(parameter W = 8) (output logic [31:0] o);\n  assign o = W;\nendmodule\n\
         module t;\n  parameter real R = 4;\n  logic [31:0] o;\n  sub #(.W(R)) u(o);\n  \
         initial #1 $display(\"W=%0d\", o);\nendmodule\n",
    );
    assert!(ok, "exact integer twin must still apply");
    assert!(out.contains("W=4"), "got {out:?}");
}

#[test]
fn a_lowered_real_count_or_width_cannot_reach_the_ir() {
    // `lower_expr` PREFERS `real_param_val` over `params`, so a real param with an
    // exact i64 twin still lowers to a real Const. A gate keyed on the const-FOLD
    // resolver said "integral" and waved it through: `{R{1'b1}}` emitted 2^24 bits
    // and `v[0 +: R]` 2^24 x-bits, both at exit 0. Same predicate, two resolvers —
    // each consumer must ask the one matching how IT resolves the name.
    for body in [
        "initial $display(\"%b\", {R{1'b1}});",
        "logic [15:0] x; initial begin x = {R{1'b1}}; $display(\"%h\", x); end",
        "logic [31:0] v; initial begin v='1; $display(\"%b\", v[0 +: R]); end",
        "logic [31:0] v; initial begin v='1; $display(\"%b\", v[15 -: R]); end",
        "logic [31:0] v; initial begin v=0; v[0 +: R] = '1; $display(\"%h\", v); end",
        "string s = \"abc\"; initial $display(\"%c\", s[R]);",
    ] {
        let src = format!("module t;\n  parameter real R = 4.5;\n  {body}\nendmodule\n");
        let (_, ok, _) = run_raw(&src);
        assert!(!ok, "expected a loud reject for:\n{src}");
    }
}

#[test]
fn a_real_param_cannot_reach_a_size_count_or_position_argument() {
    // Round 3 gated the SELECT/INDEX axis but not the size / count / position argument
    // of a method or system task, which still called raw `lower_expr`. A real `Const`
    // reached the engine and its raw f64 BIT PATTERN was read as an integer:
    // `new[R]` with R=3 allocated 2^24 elements (1.22 GB) and reported size 16777216,
    // `s.substr(R,3)` returned empty, `s.putc(R,"Z")` dropped the write silently, and
    // `q.insert(R,…)` / `q.delete(R)` hit the wrong slot — all at exit 0.
    for body in [
        "logic [7:0] d[]; initial begin d = new[R]; $display(\"%0d\", d.size()); end",
        "string s = \"hello\"; initial $display(\"%s\", s.substr(R, 3));",
        "string s = \"hello\"; initial $display(\"%0d\", s.getc(R));",
        "string s = \"hello\"; initial begin s.putc(R, \"Z\"); $display(\"%s\", s); end",
        "int q[$] = '{1,2}; initial begin q.insert(R, 9); $display(\"%0d\", q.size()); end",
        "int q[$] = '{1,2}; initial begin q.delete(R); $display(\"%0d\", q.size()); end",
    ] {
        let src = format!("module t;\n  parameter real R = 1.5;\n  {body}\nendmodule\n");
        let (_, ok, _) = run_raw(&src);
        assert!(!ok, "expected a loud reject for:\n{src}");
    }
    // ⚠️ `{$clog2(R){1'b1}}` used to sit in that list, guarding a real bug: the gate
    // re-entered the const-FOLD resolver through one syntactic layer and answered
    // "integral" for a real param with an exact i64 twin, folding to a silent 0. The
    // guard is now a BOUNDARY rather than a blanket — `$clog2` of a real converts and
    // the f64 never reaches the count — so the cell has a value. R = 1.5 rounds to 2,
    // `$clog2(2)` is 1, one replication: iverilog prints 1.
    let (rout, rok, _) = run_raw(
        "module t;\n  parameter real R = 1.5;\n  \
         initial $display(\"C=%0d\", {$clog2(R){1'b1}});\nendmodule\n",
    );
    assert!(
        rok && rout.contains("C=1"),
        "clog2 count converts; got:\n{rout}"
    );
    // The same shapes with an INTEGER param must be untouched.
    let (out, ok, _) = run_raw(
        "module t;\n  parameter int P = 4;\n  logic [7:0] d[];\n  string s = \"hello\";\n  \
         int q[$] = '{1,2};\n  initial begin\n    d = new[P]; q.insert(1, 9);\n    \
         $display(\"%0d %s %0d %0d\", d.size(), s.substr(1,3), q.size(), {$clog2(P){1'b1}});\n  \
         end\nendmodule\n",
    );
    assert!(ok, "integer params must be unaffected");
    assert!(out.contains("4 ell 3 3"), "got {out:?}");
}

#[test]
fn every_write_hier_and_array_element_index_routes_through_the_index_gate() {
    // The fifth review round found eleven shapes that never reached
    // `lower_index_expr`, so a real param arrived at the engine as an f64 bit
    // pattern read as an integer: `v[7:R] = ...` dropped the write, `u.v[R]` read
    // the wrong bit, `m[1][R]` hit the wrong element. `lower_index_expr` converts an
    // exactly-integral real at the boundary, so these are now correct rather than
    // merely loud — the oracle rejects them all, so these are hand-IEEE pins.
    for (body, want) in [
        ("v[7:R] = 5'h1F; $display(\"%0h\", v);", "f8"),
        ("v[R] = 1'b1; $display(\"%0h\", v);", "8"),
        ("m[1] = 0; m[1][R] = 1'b1; $display(\"%0h\", m[1]);", "8"),
        (
            "g[0][1] = 0; g[0][1][R] = 1'b1; $display(\"%0h\", g[0][1]);",
            "8",
        ),
        ("m[1] = 8'ha5; $display(\"%0d\", m[1][R]);", "0"),
    ] {
        let src = format!(
            "module t;\n  parameter real R = 3;\n  logic [7:0] v = 0;\n  \
             logic [7:0] m [0:3];\n  logic [7:0] g [0:1][0:1];\n  \
             initial begin {body} end\nendmodule\n"
        );
        let (out, ok, err) = run_raw(&src);
        assert!(ok, "expected support for:\n{src}\n{err}");
        assert!(out.contains(want), "want {want:?} in {out:?}\n{src}");
    }
    // A non-integral value has no integral meaning and must stay loud, never silent.
    let (_, ok, _) = run_raw(
        "module t;\n  parameter real R = 3.5;\n  logic [7:0] v = 0;\n  \
         initial v[7:R] = 5'h1F;\nendmodule\n",
    );
    assert!(!ok, "a fractional bound must be loud");
}

#[test]
fn hierarchical_selects_route_through_the_index_gate_too() {
    for (body, want) in [
        ("u.v[R] = 1'b1; $display(\"%0h\", u.v);", "ad"),
        ("$display(\"%0d\", u.v[R]);", "0"),
    ] {
        let src = format!(
            "module sub;\n  logic [7:0] v;\n  initial v = 8'ha5;\nendmodule\n\
             module t;\n  parameter real R = 3;\n  sub u();\n  \
             initial begin #1 {body} end\nendmodule\n"
        );
        let (out, ok, err) = run_raw(&src);
        assert!(ok, "expected support for:\n{src}\n{err}");
        assert!(out.contains(want), "want {want:?} in {out:?}\n{src}");
    }
}

#[test]
fn a_min_typ_max_replication_count_cannot_spin_forever() {
    // `{(R:R:R){1'b1}}` fell through every arm of the AST predicate, reached
    // ir::Expr::Replicate as a real Const, and spun forever building a replication
    // of the f64 bit pattern — with RSS at 16 MB, so a memory cap would not catch
    // it. Deciding on the LOWERED count is complete by construction where
    // enumerating ExprKind arms is not.
    let (out, ok, err) = run_raw(
        "module t;\n  parameter real R = 3;\n  initial $display(\"%0d\", {(R:R:R){1'b1}});\n\
         endmodule\n",
    );
    assert!(ok, "expected support:\n{err}");
    assert!(out.contains('7'), "3 ones is 7, got {out:?}");
    // fractional has no integral meaning -> loud, never a spin
    let (_, ok, _) = run_raw(
        "module t;\n  parameter real R = 3.5;\n  initial $display(\"%0d\", {(R:R:R){1'b1}});\n\
         endmodule\n",
    );
    assert!(!ok, "a fractional count must be loud");
    // and the integer forms the gate shares must be untouched
    let (out, ok, _) = run_raw(
        "module t;\n  parameter int P = 3;\n  \
         initial $display(\"%b %b %b\", {P{1'b1}}, {(P:P:P){1'b1}}, {$clog2(P){1'b1}});\n\
         endmodule\n",
    );
    assert!(ok);
    assert!(out.contains("111 111 11"), "got {out:?}");
}

#[test]
fn readmem_address_arguments_are_gated_by_position() {
    // `$readmem*` address args took the f64 BIT PATTERN as an address ("address
    // 4607182418800017408 outside the load range"), so the load silently did
    // nothing and `$writemem*` silently wrote no file. The lowering site handles
    // EVERY system-task argument, so gating it wholesale would false-loud
    // `$display("%f", R)` — only args 2..  of the readmem family are addresses.
    let dir = std::env::temp_dir().join(format!("vita_rm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let hex = dir.join("mm.hex");
    std::fs::write(&hex, "11\n22\n33\n44\n").unwrap();
    let f = hex.display().to_string().replace('\\', "\\\\");

    let (out, ok, err) = run_raw(&format!(
        "module t;\n  parameter real R = 1;\n  logic [7:0] m [0:3];\n  \
         initial begin m[1]=0; m[2]=0; $readmemh(\"{f}\", m, R);\n    \
         $display(\"%0h %0h\", m[1], m[2]);\n  end\nendmodule\n"
    ));
    assert!(ok, "expected support:\n{err}");
    assert!(out.contains("11 22"), "want 11 22, got {out:?}");

    // a fractional address has no integral meaning -> loud, never a bogus address
    let (_, ok, _) = run_raw(&format!(
        "module t;\n  parameter real R = 1.5;\n  logic [7:0] m [0:3];\n  \
         initial $readmemh(\"{f}\", m, R);\nendmodule\n"
    ));
    assert!(!ok, "a fractional address must be loud");

    // …and a real in a NON-address position is untouched
    let (out, ok, _) = run_raw(
        "module t;\n  parameter real R = 2.5;\n  initial $display(\"%0.2f\", R);\nendmodule\n",
    );
    assert!(ok);
    assert!(out.contains("2.50"), "got {out:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
