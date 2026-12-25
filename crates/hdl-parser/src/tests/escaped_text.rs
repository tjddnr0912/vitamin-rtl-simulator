//! Raw token text vs identifier name for a simple escaped identifier (W/batch9 F-ESC).
//!
//! IEEE 1800-2017 5.6.1 equates IDENTIFIERS: `\cpu3 ` is the identifier `cpu3`, and
//! hdl-lexer hands it on as `Word(Ident)` over the body. It equates nothing else: a UDP
//! table symbol (29.3.6, Table 29-1) or the `1step` of a skew (A.2.2.3) is a terminal
//! that an escaped identifier never spells. So the parser has two accessors:
//! `cur_text()` / `text_at(n)` give the SOURCE SPELLING (`\x`), `cur_name()` /
//! `name_at(n)` the 5.6.1 name (`x`), and only an identifier reader takes the name.
//!
//! Oracles (W/batch9/fix/replan/cells, PREMISE-fix q1): verilator 5.054 and iverilog
//! 13.0 refuse every escaped UDP table row below and run each spaced twin ; the
//! expected messages are vita PRE c6115da5's (the escape-blind accept is batch 9's U2).
//! The identifier constructs are pinned against their spaced twin: the same text with
//! the `\` replaced by a space, so every span is the same and the two parses compare
//! equal, errors included.
use super::*;

// ─────────────── T-ESC3: the two accessors on one token ───────────────

/// `(cur_text, cur_name)` at the first token of `src`.
fn text_and_name(src: &str) -> (String, String) {
    let (toks, errs) = hdl_lexer::lex(src);
    assert!(errs.is_empty(), "{src:?}: {errs:?}");
    let p = Parser::new(&toks, src);
    (p.cur_text().to_string(), p.cur_name().to_string())
}

#[test]
fn raw_text_keeps_the_backslash_name_drops_it() {
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(text_and_name("\\a "), pair("\\a", "a"));
    assert_eq!(text_and_name("\\a$b\t"), pair("\\a$b", "a$b"));
    assert_eq!(
        text_and_name("\\priority0 "),
        pair("\\priority0", "priority0")
    );
    assert_eq!(text_and_name("a"), pair("a", "a"));
    assert_eq!(text_and_name("1"), pair("1", "1"));
    // A Table B.1 body and a non-simple body stay `EscapedIdent` over the whole
    // spelling: both accessors read the `\`, as before 5.6.1 was applied.
    assert_eq!(text_and_name("\\inside "), pair("\\inside", "\\inside"));
    assert_eq!(text_and_name("\\a.b "), pair("\\a.b", "\\a.b"));
}

#[test]
fn text_at_and_name_at_look_past_the_cursor() {
    let src = "x \\y z";
    let (toks, _) = hdl_lexer::lex(src);
    let p = Parser::new(&toks, src);
    let at = |n| (p.text_at(n), p.name_at(n));
    assert_eq!(at(0), ("x", "x"));
    assert_eq!(at(1), ("\\y", "y"));
    assert_eq!(at(2), ("z", "z"));
    assert_eq!(at(3), ("", ""));
}

// ─────────────── T-ESC1: UDP table symbols read the spelling ───────────────

/// A primitive with `ports`/`decls` and `rows`, and an empty top module.
fn udp(ports: &str, decls: &str, rows: &str) -> String {
    format!(
        "primitive p({ports});\n  {decls}\n  table\n{rows}  endtable\nendprimitive\n\
         module top;\nendmodule\n"
    )
}
const COMB: (&str, &str) = ("o, a, b", "output o; input a, b;");
const SEQ: (&str, &str) = ("q, c, d", "output q; reg q; input c, d;");

const IN_SYM: &str = "a UDP input symbol (0 1 x ? b r f p n * or (vw))";

/// `(expected, found text)` of the first error, and the error count.
fn first_err(src: &str) -> (Option<(String, String)>, usize) {
    let (_, errs) = p(src);
    let first = errs.first().map(|e| {
        let (lo, hi) = (e.found_span.lo as usize, e.found_span.hi as usize);
        (e.expected.to_string(), src[lo..hi].to_string())
    });
    (first, errs.len())
}

/// The escaped rows (refused, PRE's message) and their spaced twins (accepted).
fn udp_cases() -> Vec<(&'static str, String, &'static str, &'static str, usize)> {
    vec![
        // (cell, source, expected, found, error count)
        (
            "udp_in_x0",
            udp(
                COMB.0,
                COMB.1,
                "    0 0 : 0;\n    0 1 : 1;\n    \\x0 : 1;\n    1 0 : 0;\n    1 1 : 1;\n",
            ),
            IN_SYM,
            "1",
            3,
        ),
        (
            "udp_out_x",
            udp(
                COMB.0,
                COMB.1,
                "    0 0 : 0;\n    0 1 : 1;\n    1 0 : 0;\n    1 1 : \\x ;\n",
            ),
            "a UDP next-state symbol (0 1 x -)",
            "endtable",
            1,
        ),
        (
            "udp_edge_r",
            udp(
                SEQ.0,
                SEQ.1,
                "    \\r 0 : ? : 0;\n    r 1 : ? : 1;\n    f ? : ? : -;\n    ? * : ? : -;\n",
            ),
            IN_SYM,
            "r",
            4,
        ),
        (
            "udp_edge_pair",
            udp(
                SEQ.0,
                SEQ.1,
                "    ( \\x1 ) 1 : ? : 1;\n    (01) ? : ? : -;\n    (?0) ? : ? : -;\n    ? (??) : ? : -;\n",
            ),
            "a UDP edge endpoint (0 1 x ?)",
            "(",
            4,
        ),
        (
            "udp_state_x",
            udp(
                SEQ.0,
                SEQ.1,
                "    1 0 : ? : 0;\n    1 1 : ? : 1;\n    0 ? : \\x : 0;\n",
            ),
            "a UDP state symbol (0 1 x ? b)",
            "endtable",
            1,
        ),
        (
            "udp_state_b",
            udp(
                SEQ.0,
                SEQ.1,
                "    1 0 : ? : 0;\n    1 1 : ? : 1;\n    0 ? : \\b : 0;\n",
            ),
            "a UDP state symbol (0 1 x ? b)",
            "endtable",
            1,
        ),
        (
            "q1_udpn_esc",
            udp(
                COMB.0,
                COMB.1,
                "    0 0 : 0;\n    0 1 : 1;\n    1 \\x : 1;\n    1 0 : 0;\n    1 1 : 1;\n",
            ),
            IN_SYM,
            "1",
            3,
        ),
        (
            "q1_udpn_esc_adj",
            udp(
                COMB.0,
                COMB.1,
                "    0 0 : 0;\n    0 1 : 1;\n    1\\x : 1;\n    1 0 : 0;\n    1 1 : 1;\n",
            ),
            IN_SYM,
            "1",
            3,
        ),
    ]
}

#[test]
fn an_escaped_udp_table_symbol_is_refused() {
    for (cell, src, expected, found, n) in udp_cases() {
        assert_eq!(
            first_err(&src),
            (Some((expected.to_string(), found.to_string())), n),
            "{cell}:\n{src}"
        );
    }
}

#[test]
fn the_spaced_twin_of_each_escaped_udp_row_parses() {
    for (cell, src, ..) in udp_cases() {
        let twin = src.replace('\\', " ");
        assert_eq!(first_err(&twin), (None, 0), "{cell}:\n{twin}");
    }
}

/// N2 (filed, not this unit): the initial joiner keeps the LAST character, so the
/// escaped `\x ` reads `x` here exactly as on every earlier bin ; a `\z ` stays refused.
#[test]
fn the_udp_initial_joiner_is_unchanged() {
    let init = |v: &str| {
        let decls = format!("{} initial q = {v};", SEQ.1);
        udp(
            SEQ.0,
            &decls,
            "    1 0 : ? : 0;\n    1 1 : ? : 1;\n    0 ? : ? : -;\n",
        )
    };
    assert_eq!(first_err(&init("\\x ")), (None, 0));
    assert_eq!(first_err(&init("x")), (None, 0));
    assert_eq!(
        first_err(&init("\\z ")).0.map(|(e, _)| e),
        Some("a UDP initial value of 0, 1, or x (1'b0 / 1'b1 / 1'bx)".to_string())
    );
}

// ─────────────── T-ESC4: identifier readers read the name ───────────────

/// `src` parses as its spaced twin (every `\` a space: same spans), with no error.
fn same_as_spaced_twin(src: &str) {
    let twin = src.replace('\\', " ");
    let (esc_su, esc_errs) = p(src);
    let (twin_su, twin_errs) = p(&twin);
    assert_eq!(twin_errs, Vec::new(), "spaced twin:\n{twin}");
    assert_eq!(esc_errs, twin_errs, "escaped:\n{src}");
    assert_eq!(esc_su, twin_su, "escaped:\n{src}");
}

const PKG: &str = "package p;\n  typedef logic [3:0] t_t;\n  \
    typedef struct packed { logic [1:0] q; logic e; } e_t;\n  typedef e_t [3:0] vec_t;\n  \
    parameter \\vec_t D = '0;\nendpackage\n";

#[test]
fn an_escaped_typedef_name_is_the_type() {
    // typedefs.rs peek_typedef_name (bare) and type_name_key.
    same_as_spaced_twin(
        "module m;\n  typedef logic [7:0] t_t;\n  \\t_t v;\n  \
         initial v = 1;\nendmodule\n",
    );
}

#[test]
fn an_escaped_scoped_type_name_is_the_type() {
    // typedefs.rs scoped_type_key, casts.rs `$bits(pkg::T)`.
    same_as_spaced_twin(&format!(
        "{PKG}module m;\n  \\p ::\\t_t v;\n  localparam int W = $bits(\\p ::\\t_t );\nendmodule\n"
    ));
}

#[test]
fn an_escaped_unknown_scoped_type_names_the_package() {
    // typedefs.rs reject_unknown_scoped_type (a tf-port item): the refusal quotes
    // `q::t_t`, as for the plain spelling.
    let src = "module m;\n  function void f(input \\q ::\\t_t a);\n  endfunction\nendmodule\n";
    let twin = src.replace('\\', " ");
    let (_, esc) = p(src);
    let (_, plain) = p(&twin);
    assert_eq!(
        plain.first().map(|e| e.expected.to_string()),
        Some(
            "a type this compilation declares — `q::t_t` names no typedef in any package \
             called `q` (is a source file missing from the file list?)"
                .to_string()
        ),
        "{twin}"
    );
    assert_eq!(esc, plain);
}

#[test]
fn an_escaped_type_name_in_bits_is_the_type() {
    // casts.rs `$bits(T)`, type_params.rs `$bits` of a type parameter.
    same_as_spaced_twin(
        "module m #(parameter type T = logic [5:0]);\n  typedef logic [7:0] t_t;\n  \
         localparam int A = $bits(\\t_t );\n  localparam int B = $bits(\\T );\nendmodule\n",
    );
}

#[test]
fn an_escaped_unpacked_struct_type_is_the_type() {
    // structs/decl.rs: module-level, block-local and tf-body local declarations ; the
    // tf-body local of a PACKABLE record is one packed vector (parse_body_unpacked_struct_local).
    same_as_spaced_twin(
        "module m;\n  typedef struct { logic a; int b; } r_t;\n  \\r_t v;\n  \
         initial begin\n    \\r_t w;\n    w.a = 1;\n  end\n  \
         function automatic int f();\n    \\r_t u;\n    u.b = 2;\n    return u.b;\n  \
         endfunction\nendmodule\n",
    );
    same_as_spaced_twin(
        "module m;\n  typedef struct { logic [3:0] a; logic [3:0] b; } p_t;\n  \
         function automatic int f();\n    \\p_t u;\n    u.b = 2;\n    return u.b;\n  \
         endfunction\nendmodule\n",
    );
}

#[test]
fn an_escaped_assignment_pattern_key_is_the_member() {
    // assign_pattern.rs: `'{name: value}`.
    same_as_spaced_twin(
        "module m;\n  typedef struct packed { logic [3:0] a; logic [3:0] b; } s_t;\n  \
         s_t v;\n  initial v = '{\\a : 4'd1, \\b : 4'd2};\nendmodule\n",
    );
}

#[test]
fn an_escaped_assoc_key_type_is_the_type() {
    // assoc_key.rs: `[T]` reads as a key type ; a `T` that some other scope uses as a
    // value (module n) keeps the size reading `[N]` -- the name decides, not the escape.
    same_as_spaced_twin("module m;\n  typedef logic [3:0] k_t;\n  int a [\\k_t ];\nendmodule\n");
    same_as_spaced_twin(
        "module m;\n  typedef logic [3:0] k_t;\n  int a [\\k_t ];\nendmodule\n\
         module n;\n  int k_t = 4;\nendmodule\n",
    );
}

#[test]
fn an_escaped_composed_alias_is_the_alias() {
    // structs/member_array.rs: the ANSI port `pkg::alias name` and, inside the
    // package, `parameter alias P` (PKG's `\vec_t D`).
    same_as_spaced_twin(&format!(
        "{PKG}module top(input \\p ::\\vec_t pv, output logic o);\n  \
         assign o = pv[0].e;\nendmodule\n"
    ));
}

#[test]
fn an_escaped_contextual_keyword_is_the_keyword() {
    // at_ident_kw: `option` is no Table B.1 word, so `\option ` is the identifier.
    same_as_spaced_twin(
        "module m;\n  logic [3:0] x;\n  covergroup cg;\n    \
         coverpoint x { \\option .at_least = 2; bins a = {5}; }\n  endgroup\nendmodule\n",
    );
}

#[test]
fn an_escaped_clocking_skew_name_keeps_its_name() {
    // assertions.rs: a skew `#d` quotes the name, not its escape.
    same_as_spaced_twin(
        "module m;\n  logic clk, sig;\n  clocking cb @(posedge clk);\n    \
         input #\\d sig;\n  endclocking\nendmodule\n",
    );
}
