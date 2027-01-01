//! A concatenation or replication with a string operand, and a `?:` with a string arm, is a
//! string for everything that reads it, at any depth, also through a `let`, a method, an
//! element, a call or a cast (IEEE 1800-2017 11.4.12.2, 11.4.11, 6.16), and a replicated
//! operand is evaluated once, also for a count of zero (11.4.12.1). The nested part was packed
//! at 8 bits a string, so `{"[",{a,"-",b},"]"}` printed `yz]` for `[ab-wxyz]`.
//!
//! Each program runs on the three back ends and staged. ORACLE: Icarus 13.0 and Verilator
//! 5.054. Of the 122 programs, 93 print what every one of the two that runs them prints ; the
//! others are refused by vita, are run by neither simulator, or print IEEE's text where a
//! simulator differs.
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A program and its output ; `None` is a program that is refused.
struct Program {
    name: &'static str,
    src: &'static str,
    out: Option<&'static str>,
}

/// Runs `vita args` in `dir`: whether it succeeded, what it printed before its closing
/// summary, and its diagnostics.
fn vita(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run");
    let text = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| {
            let end = ["simulation ended", "simulation finished", "errors="]
                .iter()
                .filter_map(|s| l.find(s))
                .min();
            &l[..end.unwrap_or(l.len())]
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim_matches('\n')
        .to_string();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    (out.status.success(), text, err)
}

/// A fresh folder that holds `p` as `t.sv`.
fn folder(p: &Program) -> std::path::PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_strnest_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), p.src).unwrap();
    d
}

/// What `p` does otherwise than it should, on the three back ends and staged.
fn wrong(p: &Program) -> Vec<String> {
    let d = folder(p);
    let mut bad = Vec::new();
    let mut hold = |how: &str, (ok, text, err): (bool, String, String)| {
        let right = match p.out {
            Some(want) => ok && text == want.trim_matches('\n'),
            None => !ok,
        };
        if !right {
            bad.push(format!("{}: {how}: ok={ok} {text:?} {err}", p.name));
        }
    };
    for b in ["native", "vm", "interp"] {
        hold(b, vita(&d, &["--backend", b, "t.sv"]));
    }
    // The first stage that fails is the result of the chain.
    let mut staged = vita(&d, &["vcmp", "t.sv", "-o", "t.vu"]);
    if staged.0 {
        staged = vita(&d, &["velab", "t.vu", "-o", "t.velab"]);
    }
    if staged.0 {
        staged = vita(&d, &["vrun", "t.velab"]);
    }
    hold("staged", staged);
    std::fs::remove_dir_all(&d).ok();
    bad
}

fn check(programs: &[Program]) {
    let bad: Vec<String> = programs.iter().flat_map(wrong).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A literal that is bound to a string, or stands in a string cast, holds no zero byte (6.16).
#[test]
fn a_literal_can_be_a_string() {
    check(&[
        P_TEXT_IS_STRING,
        P_TEXT_OWN_NODE,
        P_TEXT_NUL,
        P_TEXT_EMPTY_ARM,
        P_INDEX_OF_LITERAL,
    ]);
}

/// A cast takes the last characters of a string, zeros in front (6.24.1).
#[test]
fn a_string_cast_to_bits() {
    check(&[P_CAST_TO_BITS, P_CAST_OF_ARMS, P_CAST_XCOND]);
}

/// A formal or local declared `string` holds a string, also where the body is expanded in place.
#[test]
fn a_name_bound_in_an_expanded_function_is_a_string() {
    check(&[
        P_G_BIND_FORMAL,
        P_G_BIND_LOCAL,
        P_G_BIND_METHOD,
        P_CLASS_METHODS,
        P_STATIC_TASKS,
    ]);
}

/// A fill beside a string is one bit, and an arm beside a string is a string (11.4.11).
#[test]
fn fills_and_arms() {
    check(&[
        P_G_ARMS,
        P_G_HOIST_X,
        P_G_LITERAL_FORMAL,
        P_G_CASE_INSIDE,
        P_G_FILL_ARM,
        P_G_FILL_ARM2,
        P_G_FILL_EQ,
        P_G_FILL_LT,
        P_INOUT_ARMS,
    ]);
}

/// A concatenation or replication with a string operand is a string at any depth (11.4.12.2).
#[test]
fn a_nested_string_keeps_its_letters() {
    check(&[
        P_N1, P_N2, P_N3, P_N4, P_N5, P_N6, P_N7, P_Z_E2, P_Z_E3, P_Z_E4, P_Z_E5, P_ROUTINES,
    ]);
}

/// A `?:` with a string arm and a `let` of a string are strings (11.4.11, 11.12).
#[test]
fn a_ternary_and_a_let_are_strings() {
    check(&[
        P_TC1, P_TC2, P_L1, P_L2, P_L3, P_PAIR1, P_PAIR2, P_PAIR3, P_Q1, P_HOISTED, P_XCOND,
    ]);
}

/// A method of a string and an element of a string container, nested.
#[test]
fn methods_and_elements_are_strings() {
    check(&[P_M1, P_M2, P_M3, P_M4]);
}

/// A replicated operand is evaluated once, also for a count of zero (11.4.12.1).
#[test]
fn a_replicated_operand_is_evaluated_once() {
    check(&[
        P_E1,
        P_E2,
        P_E3,
        P_E4,
        P_E5,
        P_E6,
        P_E7,
        P_REP_FLAT,
        P_Z_E8,
        P_Z_F1,
        P_LATE_EFFECT,
    ]);
}

/// The count of a replication of a string: at its own width, late, zero, negative, large.
#[test]
fn counts_of_a_nested_replication() {
    check(&[
        P_Z_G3,
        P_Z_G6,
        P_Z_G7,
        P_Z_GD,
        P_Z_GF,
        P_Z_GG,
        P_Z_GI,
        P_Z_LATE1,
        P_Z_LATE12,
        P_Z_LATE16,
        P_Z_LATE3,
        P_Z_LATE4,
        P_Z_LATE8,
        P_LATE_MORE,
        P_LATE_NEGATIVE,
        P_COUNT_WIDTH,
        P_COUNT_NEGATIVE,
        P_COUNT_LARGE,
        P_ZERO_FORMAT,
        P_ZERO_FLAT,
        P_ZERO_INDEX_CALL,
    ]);
}

/// A select, `$bits`, `case`, a comparison and `wait` read a nested string as a string.
#[test]
fn readers_of_a_string_value() {
    check(&[
        P_S1,
        P_S2,
        P_S3,
        P_S4,
        P_BITS,
        P_BITS_NAMES,
        P_BITS_READS,
        P_CASE_ONCE,
        P_CASES,
        P_CONTEXTS,
        P_JOIN_COMPARE,
        P_W1,
        P_Z_K2,
    ]);
}

/// A reader that goes by the kind of a lowered node takes a string one as it took the packed one.
#[test]
fn readers_of_the_kind_of_a_node() {
    check(&[
        P_K_ARRAY_ASSIGN,
        P_K_CONSTANT_NET,
        P_K_FILL,
        P_K_INDEX,
        P_K_INSIDE_NUL,
        P_K_PART_WRITE,
        P_CONSTANT_NET_CAST,
    ]);
}

/// Literals alone are packed (5.9) ; what was refused stays refused.
#[test]
fn literals_and_refusals_stay() {
    check(&[
        P_LITERALS,
        P_STAY_BITS_CALL,
        P_STAY_BITS_METHOD,
        P_STAY_BITS_SFORMATF,
        P_STAY_BITS_SFORMATF_PART,
        P_STAY_COUNT_LIMIT,
        P_STAY_DELETE_CALL,
        P_STAY_G5,
        P_STAY_GH,
        P_STAY_H1,
        P_STAY_H3,
        P_STAY_ITEM,
        P_STAY_LATE11,
        P_STAY_LATE15,
        P_STAY_MIX,
        P_STAY_NC1,
        P_STAY_PCTU_FORMAL,
        P_STAY_PCTZ_TERN,
        P_STAY_STRING_AS_BITS,
        P_STAY_TEXT_BITS,
        P_STAY_ZERO_REAL,
    ]);
}

/// A late count that is refused is told once: its copies are not counted again.
#[test]
fn a_late_negative_count_is_told_once() {
    let d = folder(&P_LATE_NEGATIVE);
    let (ok, _, err) = vita(&d, &["t.sv"]);
    let told = err.lines().filter(|l| l.contains("error[")).count();
    assert!(!ok && told == 1, "{err}");
    std::fs::remove_dir_all(&d).ok();
}

/// `$bits` may not enclose a function that returns a string (20.6.2), `$sformatf` being one
/// (21.3.3): the refusal says so, also where the `$sformatf` was moved into a temporary.
#[test]
fn the_refusal_of_bits_says_why() {
    for p in [
        P_STAY_BITS_CALL,
        P_STAY_BITS_METHOD,
        P_STAY_BITS_SFORMATF,
        P_STAY_BITS_SFORMATF_PART,
    ] {
        let d = folder(&p);
        let (ok, _, err) = vita(&d, &["t.sv"]);
        let why = "$bits may not enclose a function that returns a string";
        assert!(!ok && err.contains(why), "{}: {err}", p.name);
        std::fs::remove_dir_all(&d).ok();
    }
}

const P_BITS: Program = Program {
    name: "bits",
    src: r#"module top; string a="ab",b="wxyz"; string sa[2]='{"p","qrs"}; bit c=1;
 initial begin #1 $display("%0d %0d %0d %0d",$bits({a,{b}}),$bits(c?a:b),$bits(sa[1]),$bits({2{a}})); $display("%h %h",integer'({a,{b}}),byte'({a,{"c"}})); end endmodule
"#,
    out: Some(
        r#"48 16 24 32
7778797a 63"#,
    ),
};

const P_BITS_NAMES: Program = Program {
    name: "bits_names",
    src: r#"module top;
  string a = "abc", e = "", sa[2]; string q[$]; logic c = 1;
  let La = {a, "x"};
  function automatic int fb(input string s); return $bits(s); endfunction
  function int ib(input string s); ib = $bits(s); endfunction
  task automatic t(input string s); $display("T %0d %0d %0d", $bits(s), $bits((s)), $bits({"<",{s}})); endtask
  initial begin sa[0] = "ab"; sa[1] = "abcd"; q.push_back("abcde");
    $display("%0d %0d %0d %0d %0d", $bits(a), $bits((a)), $bits(e), $bits({a,"xy"}), $bits({"<",{2{{a}}},">"}));
    $display("%0d %0d %0d %0d %0d", $bits(sa[1]), $bits(q[0]), $bits(c ? a : "b"), $bits(c ? "z" : a), $bits(La));
    $display("%0d %0d %0d", fb("ab"), fb(a), ib("ab")); $display("%0d %0d", ib(a), $bits({"ab",{"c"}}));
    t("wxyz"); a = "q"; $display("%0d", $bits(a)); end
endmodule
"#,
    out: Some(
        r#"24 24 0 40 64
32 40 24 8 32
16 24 16
24 24
T 32 32 40
8"#,
    ),
};

const P_BITS_READS: Program = Program {
    name: "bits_reads",
    src: r#"module top;
  // Which operands `$bits` of a string may hold: what only reads (20.6.2).
  string s = "a", da[], sa[2], q[$]; int k = 1; logic [15:0] v = "ax"; logic [3:0] n = 5;
  initial begin
    da = new[2]; da[1] = "qq"; sa[1] = "c"; q.push_back("qrs");
    #1 $display("%0d", $bits({(k > 0 ? "a" : sa[k]), {2{"c"}}}));
    $display("%0d %0d", $bits({s, v[7:0]}), $bits({s, v[k]}));
    $display("%0d %0d", $bits({sa[k], {2{n}}}), $bits({da[1], {q[0], -k}}));
    $display("%0d %0d", $bits(s), $bits({"<", {s, string'("ab")}, ">"}));
  end
endmodule
"#,
    out: Some(
        r#"24
16 8
16 72
8 40"#,
    ),
};

const P_CASE_ONCE: Program = Program {
    name: "case_once",
    src: r#"module top;
  function automatic string f(int k); $write("f%0d ", k); return "ab"; endfunction
  initial begin
    case ({"<", {f(1)}}) "<x": $display("1"); "<y": $display("2"); "<ab": $display("3"); default: $display("0"); endcase
    case ({f(2), {"z"}}) "x": $display("1"); "y": $display("2"); default: $display("0"); endcase
  end
endmodule
"#,
    out: Some(
        r#"f1 3
f2 0"#,
    ),
};

const P_CASES: Program = Program {
    name: "cases",
    src: r#"module top; string a="ab",b="wx"; int m; bit c=1;
 initial begin #1 case({"<",{a,"x"},">"}) "<abx>":$display("1"); default:$display("0"); endcase
 case({"<",c?a:"q"}) "<ab":$display("1"); default:$display("0"); endcase
 case(a) {"a",{"b"}}:$display("1"); default:$display("0"); endcase
 case({a,{"x"}}) inside "abx":$display("1"); default:$display("0"); endcase
 case(1) (a=={"a",{"b"}}):$display("1"); default:$display("0"); endcase
 $display("%0d",({a,{"x"}} inside {"abx","q"})); end endmodule
"#,
    out: Some(
        r#"1
1
1
1
1
1"#,
    ),
};

const P_CAST_OF_ARMS: Program = Program {
    name: "cast_of_arms",
    src: r#"module top;
  // The arms of a `?:` under such a cast.
  typedef logic [63:0] d_t; typedef logic [127:0] q_t; typedef struct packed {logic [31:0] h, l;} p_t;
  string e = "", s = "k"; logic c = 1; d_t d; q_t q; p_t p; longint li;
  initial begin
    #1 d = d_t'(c ? {"<abcdef", {s}} : s); $display("%h", d);
    li = longint'(c ? {"<abcdef", {s}} : s); $display("%h", li);
    p = p_t'(c ? {"<abcdef", {s}} : s); $display("%h", p);
    q = q_t'(c ? {"<abcdefghijklmn", {s}} : s); $display("%h", q);
    d = d_t'(c ? {8{{s}}} : s); $display("%h", d);
    d = d_t'(c ? {"<", {s}, "abcde>"} : {"x", {s}}); $display("%h", d);
    if (d_t'(c ? {"<abcdef", {s}} : s) == "<abcdefk") $display("eq"); else $display("ne");
    $display("%h", longint'(c ? {"abc", {e, "defgh"}} : {"abc", {e, "x"}}));
    $display("%h %h", {4'h1, d_t'(c ? {"abcdefg", {e, "h"}} : "x")}, {4'h1, d_t'(c ? {2{{e, "h"}}} : "x")});
  end
endmodule
"#,
    out: Some(
        r#"3c6162636465666b
3c6162636465666b
3c6162636465666b
3c6162636465666768696a6b6c6d6e6b
6b6b6b6b6b6b6b6b
3c6b61626364653e
eq
6162636465666768
16162636465666768 10000000000006868"#,
    ),
};

const P_CAST_TO_BITS: Program = Program {
    name: "cast_to_bits",
    src: r#"module top;
  // A cast of a string to a vector type takes its last characters, zeros in front (6.24.1).
  typedef logic [15:0] h_t; typedef logic [31:0] w_t; typedef logic [63:0] d_t; typedef logic [127:0] q_t;
  typedef logic signed [15:0] sh_t; typedef struct packed {logic [31:0] h, l;} p_t; typedef enum logic [15:0] {EA = 16'h6162, EB = 16'h6364} e_t;
  string e = "", s = "k", t = "abcdefgh"; string sa[2]; p_t p; q_t q; d_t d; longint li; int i; e_t en; bit c = 1;
  let brace(x) = {"<", x, ">"};
  function automatic string f(input string a); return {a, {a}}; endfunction
  initial begin
    sa[1] = "xy"; #1;
    $display("%h %h", w_t'({"abc", {e, "d"}}), {1'b1, w_t'({"abc", {e, "d"}})});
    $display("%h %h", h_t'({"abc", {e, "d"}}), d_t'({"abc", {e, "d"}}));
    p = p_t'({"abcdefg", {s}}); $display("%h %h", p.h, p.l);
    q = q_t'({16{{s}}}); $display("%h", q); q = q_t'({"<", {t}, ">"}); $display("%h", q);
    d = d_t'({8{{s}}}); $display("%h", d); d = d_t'(t); $display("%h %h", d, {4'h1, w_t'(t)});
    $display("%h %h", w_t'(f("ab")), d_t'({f("ab"), {sa[1]}})); $display("%h %h", w_t'(brace("ab")), w_t'(brace({s, "b"})));
    $display("%h %h %h", h_t'(sa[1]), w_t'(sa[c]), h_t'(t.substr(2, 3)));
    li = longint'({"<abcdef", {s}}); $display("%h", li); i = int'({s, {"ab", s}}); $display("%h", i);
    $display("%0d %0d", sh_t'({"\377", {"a"}, e}), sh_t'(t) < 0); en = e_t'({"c", {"d", e}}); $display("%0d", en == EB);
  end
endmodule
"#,
    out: Some(
        r#"61626364 161626364
6364 0000000061626364
61626364 6566676b
6b6b6b6b6b6b6b6b6b6b6b6b6b6b6b6b
0000000000003c61626364656667683e
6b6b6b6b6b6b6b6b
6162636465666768 165666768
61626162 0000616261627879
3c61623e 3c6b623e
7879 00007879 6364
3c6162636465666b
6b61626b
-159 0
1"#,
    ),
};

const P_CAST_XCOND: Program = Program {
    name: "cast_xcond",
    src: r#"module top;
  // Two strings under an x condition: the one if they are equal, else "" (11.4.11), also under a cast.
  typedef logic [15:0] h_t; typedef logic [31:0] w_t; typedef struct packed {logic [31:0] h, l;} p_t;
  string a = "ab", b = "cd"; logic c = 1'bx, d = 1; w_t w; p_t p;
  function h_t last(input string x); last = h_t'(c ? {"<", x} : "<xab"); endfunction
  initial begin
    $display("%h %h %h", shortint'(c ? a : b), int'(c ? a : b), longint'(c ? a : b));
    $display("%h %h %h", shortint'(d ? a : b), int'(d ? a : b), longint'(d ? {a, {b}} : b));
    $display("%h %h %h", h_t'(c ? {a, {b}} : b), w_t'(c ? {a, {b}} : b), int'(c ? {a, {b}} : {{a}, b}));
    w = w_t'(c ? a : {a, {"x"}}); p = p_t'(c ? (d ? a : b) : {{a}}); $display("%h %h", w, p);
    $display("%h %h", int'(c ? a : "zz"), longint'(c ? (c ? a : b) : ""));
    // Equal strings that are longer than the cast.
    $display("%h %h %h", byte'(c ? a : "ab"), h_t'(c ? {a, {"1"}} : {"a", {"b", "1"}}), byte'(c ? (d ? "ab" : "cd") : a));
    $display("%h %h", byte'(c ? a : string'("ab")), last("xab"));
    $display("%h %h", h_t'(c ? {"x", "ab"} : {"x", a}), h_t'(c ? {"x", a} : {"xa", "b"}));
  end
endmodule
"#,
    out: Some(
        r#"0000 00000000 0000000000000000
6162 00006162 0000000061626364
0000 00000000 61626364
00000000 0000000000006162
00000000 0000000000000000
62 6231 62
62 6162
6162 6162"#,
    ),
};

const P_CLASS_METHODS: Program = Program {
    name: "class_methods",
    src: r#"module top;
  class C;
    function bit lt(input string s); string l; l = "b"; return s < l; endfunction
    function bit lt2(input string s); return {s, {"x"}} < "b"; endfunction
    function int n(input string s); string l; l = {"-", {s, s}}; return l.len(); endfunction
    function bit up(input string s); return s.toupper() == "AB"; endfunction
    function byte at(input string s); string l; l = {"-", {s, s}}; return l[2]; endfunction
  endclass
  C c;
  string r;
  task automatic t(input string s, output string o); string l; l = {"<", {s}, ">"}; o = l.toupper(); endtask
  initial begin
    c = new; #1 $display("%b %b %0d %b %h", c.lt("ab"), c.lt2("ab"), c.n("ab"), c.up("ab"), c.at("ab"));
    t("ab", r); $display("[%s]", r);
  end
endmodule
"#,
    out: Some(
        r#"1 1 5 1 62
[<AB>]"#,
    ),
};

const P_CONTEXTS: Program = Program {
    name: "contexts",
    src: r#"module top; string a="ab",b="cd"; int i=5; logic [39:0] w; logic signed [15:0] sg=-3; bit c=1; logic [7:0] n=1;
 initial begin #1 w=40'(sg)+({a,{"x"}}=="abx"); $display("%h",w); w=i+({a,{"x"}}<{b,{"x"}})+(c?{a,{"x"}}=="abx":1'b0); $display("%h",w); w={8'd0,n}+((c?a:"q")=="ab"); $display("%h",w); w=40'(sg)+({a,{"x"}}<{"b"}); $display("%h",w); w=i+((c?a:"q")<"b"); $display("%h",w); w=i+(({a,{"x"}}<"b")?8'd200:8'd100); $display("%h",w); $display("%s",(c?{a,{"x"}}:"q")); end endmodule
"#,
    out: Some(
        r#"fffffffffe
0000000007
0000000002
fffffffffe
0000000006
00000000cd
abx"#,
    ),
};

const P_COUNT_LARGE: Program = Program {
    name: "count_large",
    src: r#"module top;
  string a = "ab", r;
  initial begin
    #1 r = {"<", {70000{{a, "x"}}}, ">"}; $display("%0d %s", r.len(), r.substr(209995, 210001));
    r = {{33'd70000{{a}}}, "."}; $display("%0d", r.len());
  end
endmodule
"#,
    out: Some(
        r#"210002 abxabx>
140001"#,
    ),
};

const P_COUNT_NEGATIVE: Program = Program {
    name: "count_negative",
    src: r#"// The count is -8 at its own width, which is illegal (11.4.12.1).
module top;
  string s = "a";
  initial $display("%s", {"<", {(4'sd7 + 4'sd1){s}}, ">"});
endmodule
"#,
    out: None,
};

const P_COUNT_WIDTH: Program = Program {
    name: "count_width",
    src: r#"module top;
  string a = "ab";
  initial begin
    $display("[%s] [%s]", {(4'd15 + 4'd2){a}}, {(4'd15 + 4'd2){{a}}});
    $display("[%s] [%s]", {(4'd0 - 4'd1){a}}, {(2'd3){a}});
    $display("[%s]", {"x", {(4'd15 + 4'd1){a}}}); a = {(4'd15 + 4'd2){a, "-"}}; $display("[%s]", a);
  end
endmodule
"#,
    out: Some(
        r#"[ab] [ab]
[ababababababababababababababab] [ababab]
[x]
[ab-]"#,
    ),
};

const P_E1: Program = Program {
    name: "e1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={2{f()}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [aa] 2"#),
};

const P_E2: Program = Program {
    name: "e2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={0{f()}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [] 0"#),
};

const P_E3: Program = Program {
    name: "e3",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={2{a,f()}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [aaaa] 4"#),
};

const P_E4: Program = Program {
    name: "e4",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={0{a,f()}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [] 0"#),
};

const P_E5: Program = Program {
    name: "e5",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={2{{f()}}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [aa] 2"#),
};

const P_E6: Program = Program {
    name: "e6",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={2{a,LF}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [aaaa] 4"#),
};

const P_E7: Program = Program {
    name: "e7",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 $display("[%s]",{2{a,LF}}); end endmodule
"#,
    out: Some(r#"F! [aaaa]"#),
};

const P_G_ARMS: Program = Program {
    name: "g_arms",
    src: r#"module top; string a="abc",r; bit c=0; int i=5; logic [39:0] w; 
 initial begin #1 r={"[",c?"q":a,"]"}; $display("%s",r); r={"[",{c?"q":{a,"!"}},"]"}; $display("%s",r); $display("%0d",(c?"q":a)<"b");
 w=i+((c?"z":{a})<"b"); $display("%h",w); w=i+({{a},"x"}<"b"); $display("%h",w); w=i+((c?"z":{{a},"x"})<"b"); $display("%h",w); end endmodule
"#,
    out: Some(
        r#"[abc]
[abc!]
1
0000000006
0000000006
0000000006"#,
    ),
};

const P_G_BIND_FORMAL: Program = Program {
    name: "g_bind_formal",
    src: r#"// a string formal of a function expanded in place, with a literal: the body reads a string (6.16)
module top;
  function lt(input string s, input string t); begin lt = s < t; end endfunction
  function [31:0] num(input string s); begin num = {s, "7"} == "57"; end endfunction
  function eq(input string s, input bit c); begin eq = (c ? s : "zz") == "ab"; end endfunction
  initial begin
    #1 $display("%b %b %b", lt("b", "ab"), lt("ab", "b"), lt("", "a"));
    $display("%0d %0d", num("5"), num(""));
    $display("%b %b", eq("ab", 1'b1), eq("ab", 1'b0));
  end
endmodule
"#,
    out: Some(
        r#"0 1 1
1 0
1 0"#,
    ),
};

const P_G_BIND_LOCAL: Program = Program {
    name: "g_bind_local",
    src: r#"// a string variable of a function expanded in place holds a literal or a nested text (6.16, 11.4.12.2)
module top;
  function lt(input bit c); string l; begin l = {"b", {"c"}}; lt = l < "abcd"; end endfunction
  function eq(input string s); string l; begin l = {"<", {s, "x"}, ">"}; eq = l == "<abx>"; end endfunction
  function [31:0] n(input bit c); string l; begin l = "abc"; n = $bits({l, "d"}); end endfunction
  initial begin
    #1 $display("%b %b %b", lt(1'b0), eq("ab"), eq("b"));
    $display("%0d", n(1'b0));
  end
endmodule
"#,
    out: Some(
        r#"0 1 0
32"#,
    ),
};

const P_G_BIND_METHOD: Program = Program {
    name: "g_bind_method",
    src: r#"// a string method and a select on a formal and a variable of a function expanded in place (6.16)
module top;
  string v;
  function lt(input string s); begin lt = s.toupper() < "b"; end endfunction
  function [31:0] len(input string s); string l; begin l = {s, {"-", s}}; len = l.len(); end endfunction
  function [7:0] at(input string s); string l; begin l = {s, {"-", s}}; at = l[2]; end endfunction
  initial begin
    v = "abz";
    #1 $display("%b %b", lt("ab"), lt(v));
    $display("%0d %0d", len("ab"), len(v));
    $display("%h %h", at("ab"), at(v));
  end
endmodule
"#,
    out: Some(
        r#"1 1
5 7
2d 7a"#,
    ),
};

const P_G_CASE_INSIDE: Program = Program {
    name: "g_case_inside",
    src: r#"module top; string a="ab",b="abx"; initial begin #1 case(b) inside {{a},"x"}:$display("1"); default:$display("0"); endcase case({{a},"x"}) inside "q",b:$display("1"); default:$display("0"); endcase case(b) inside "q",{2{{a}}}:$display("1"); default:$display("0"); endcase end endmodule
"#,
    out: Some(
        r#"1
1
0"#,
    ),
};

const P_G_FILL_ARM: Program = Program {
    name: "g_fill_arm",
    src: r#"module top; string a="abc",r; bit c=0; logic x; int i=5,n; logic [39:0] w; logic [15:0] v; logic [15:0] q; 
 initial begin #1 r=c?'1:{{a}}; $display("%s",r); end endmodule
"#,
    out: Some(r#"abc"#),
};

const P_G_FILL_ARM2: Program = Program {
    name: "g_fill_arm2",
    src: r#"module top; string a="abc",r; bit c=0; logic x; int i=5,n; logic [39:0] w; logic [15:0] v; logic [15:0] q; 
 initial begin #1 r={"<",(c?'0:{{a}}),">"}; $display("%s",r); end endmodule
"#,
    out: Some(r#"<abc>"#),
};

const P_G_FILL_EQ: Program = Program {
    name: "g_fill_eq",
    src: r#"module top; string a="abc",r; bit c=0; logic x; int i=5,n; logic [39:0] w; logic [15:0] v; logic [15:0] q; 
 initial begin #1 w=i+({{a},'1}!={{a},8'h1}); $display("%h",w); end endmodule
"#,
    out: Some(r#"0000000005"#),
};

const P_G_FILL_LT: Program = Program {
    name: "g_fill_lt",
    src: r#"module top; string a="abc",r; bit c=0; logic x; int i=5,n; logic [39:0] w; logic [15:0] v; logic [15:0] q; 
 initial begin #1 w=i+((c?'1:{{a}})<"b"); $display("%h",w); end endmodule
"#,
    out: Some(r#"0000000006"#),
};

const P_G_HOIST_X: Program = Program {
    name: "g_hoist_x",
    src: r#"module top; string r; int n; logic x; function automatic logic [15:0] o(input int k,output int n); n=k+1; return 16'h6162; endfunction
 task t(input string s); n=0; r=x?{s}:o(1,n); $display("[%s] %0d",r,n); r=x?o(2,n):{s,{"x"}}; $display("[%s] %0d",r,n); endtask
 initial begin t("ab"); t("wx"); end endmodule
"#,
    out: Some(
        r#"[ab] 2
[] 3
[] 2
[] 3"#,
    ),
};

const P_G_LITERAL_FORMAL: Program = Program {
    name: "g_literal_formal",
    src: r#"module top; bit b; string ms="m"; function bit lt(input string s); lt={{s},"z"}<"i"; endfunction task st(input string s); $display("%0d %0d",{{s},"z"}<"i",{{s},"zz"}<"i"); $display({"<",{s,"."},">"}); endtask
 let LT(x)={{x},"z"}<"i";
 initial begin #1 $display("%0d",lt("h")); st("h"); st(ms); $display("%0d",LT(ms)); end endmodule
"#,
    out: Some(
        r#"1
1 1
<h.>
0 0
<m.>
0"#,
    ),
};

const P_HOISTED: Program = Program {
    name: "hoisted",
    src: r#"module top; string r; int n; function automatic logic [15:0] o(input int k,output int n); n=k+1; return 16'h4243; endfunction
 task t(input string s,input int k); n=0; r=k?{s.toupper(),{"x"}}:o(k,n); $display("%s %0d",r,n); r=k?o(k,n):{"<",{s}}; $display("%s %0d",r,n); r={"[",{k?s:"lit"},"]"}; $display("%s",r); endtask
 initial begin t("ab",1); t("ab",0); end endmodule
"#,
    out: Some(
        r#"ABx 0
BC 2
[ab]
BC 1
<ab 1
[lit]"#,
    ),
};

const P_INDEX_OF_LITERAL: Program = Program {
    name: "index_of_literal",
    src: r#"module top;
  // A character and a method of a string made of literals, and an x index.
  string s = "abc", r; int i = 1; logic [1:0] x = 2'bx0; int m[string];
  let up(a) = {a, {a}};
  function automatic string g(input string a); return a; endfunction
  function automatic byte first(input string a); return a[0]; endfunction
  function automatic int size(input string a); string t; t = a; t = {t, {a}}; return t.len(); endfunction
  initial begin
    #1 $display("%0d %0d", first({string'("q"), {s}}), first(string'("zy")));
    $display("%0d %0d", size("four"), size({s, {"x"}}));
    r = g(string'("lit")); $display("[%s] %0d", r, r.len());
    r = up(s); $display("[%s] %c", r, r[i]);
    m[{s, {string'("d")}}] = 7; if (m.exists("abcd")) $display("%0d", m["abcd"]); else $display("none");
  end
endmodule
"#,
    out: Some(
        r#"113 122
8 8
[lit] 3
[abcabc] b
7"#,
    ),
};

const P_INOUT_ARMS: Program = Program {
    name: "inout_arms",
    src: r#"module top;
  // An arm that is a call with an `inout` or an array formal.
  string a = "ab", r; bit c = 1; int n = 5, da[];
  function automatic string up(inout int x); x++; return "yes"; endfunction
  function automatic string size(input int x[]); return x.size() > 1 ? "many" : "few"; endfunction
  initial begin
    da = new[2]; #1;
    r = c ? up(n) : "no"; $display("[%s] %0d", r, n);
    r = c ? "no" : up(n); $display("[%s] %0d", r, n);
    r = {"<", (c ? up(n) : a), ">"}; $display("[%s] %0d", r, n);
    r = {"<", {(c ? up(n) : a), "x"}, ">"}; $display("[%s] %0d", r, n);
    r = {"<", {up(n), "x"}, ">"}; $display("[%s] %0d", r, n);
    r = {"<", {(c ? size(da) : a), "x"}, ">"}; $display("[%s]", r);
  end
endmodule
"#,
    out: Some(
        r#"[yes] 6
[no] 6
[<yes>] 7
[<yesx>] 8
[<yesx>] 9
[<manyx>]"#,
    ),
};

const P_JOIN_COMPARE: Program = Program {
    name: "join_compare",
    src: r#"module top;
  string a = "ab", b = "cd", e = "";
  initial begin
    $display("%b%b%b%b", {a, b} == "abcd", {a, b} != "abcd", {a, b} == "abc", "xabcd" == {"x", {a, b}});
    $display("%b%b%b%b", {a, b} == "ab\000cd", {e, e} == "", {e, e} == "\000", {2{{a}}} != "abab");
    $display("%b%b%b", {a, b} < "abce", {a, b} == 40'h6162006364, {a, b} inside {"zz", "abcd"});
    $display("%b%b", {a, 8'h00, b} == "abcd", "ab" == {a, e});
  end
endmodule
"#,
    out: Some(
        r#"1001
1110
111
11"#,
    ),
};

const P_K_ARRAY_ASSIGN: Program = Program {
    name: "k_array_assign",
    src: r#"module top;
  string a = "b"; logic [7:0] src [0:1]; logic [7:0] dst [0:1]; string r;
  assign dst = src;
  initial begin src[0] = "x"; src[1] = "y"; #1 r = {"<", {a, {a}}, ">"}; $display("%s", r);
    r = (dst[0] == "x") ? {{a}} : "n"; $display("%s", r);
    $display("%b", {{a}, dst[0]} == "bx"); $display("%b", ({{a}} == "b") ? dst[1] : dst[0]); end
endmodule
"#,
    out: Some(
        r#"<bb>
b
1
01111001"#,
    ),
};

const P_K_CONSTANT_NET: Program = Program {
    name: "k_constant_net",
    src: r#"module top;
  function f(input string s); f = byte'(s) == 8'h61; endfunction
  function g(input string s); g = {{s}} == "a"; endfunction
  function h(input string s); string t; begin t = s; h = byte'(t) == 8'h61; end endfunction
  function k(input string s); k = s[0] == 8'h61; endfunction
  function l(input string s); l = {{s}} < "b"; endfunction
  wire w1 = f("a"), w2 = g("a"), w3 = h("a"), w4 = k("a"), w5 = ({"a","b"} == "ab"), w6 = l("a");
  always @(posedge w1) $display("edge w1"); always @(posedge w2) $display("edge w2"); always @(posedge w3) $display("edge w3");
  always @(posedge w4) $display("edge w4"); always @(posedge w5) $display("edge w5");
  always @(posedge w6) $display("edge w6");
  initial #1 $display("%b%b%b%b%b%b", w1, w2, w3, w4, w5, w6);
endmodule
"#,
    out: Some(r#"111111"#),
};

const P_K_FILL: Program = Program {
    name: "k_fill",
    src: r#"module top;
  string u = "a";
  task automatic t(input string s);
    $display("%0d %0d", s.toupper() < '1, s.substr(0, 0) < '1);
    $display("%0d %0d", {"a", s.substr(0, 0)} < '1, '1 > {"a", {s}});
    $display("%0d %0d", s.substr(0, 0) inside {'1}, {{s}} == '1);
  endtask
  initial begin t("a"); t("\001"); $display("%0d %0d", {{u}} != '0, (1 ? u : "b") >= '1); end
endmodule
"#,
    out: Some(
        r#"0 0
0 0
0 0
0 0
0 0
1 1
1 1"#,
    ),
};

const P_K_INDEX: Program = Program {
    name: "k_index",
    src: r#"module top;
  string a = "b"; logic [7:0] tn [-1:1]; logic [7:0] pk = 8'h5a; logic [1:0][7:0] md = 16'h1234;
  function automatic int f(input string s);
    case ({{s}}) inside "b", "c": return 1; default: return 0; endcase
  endfunction
  initial begin
    tn[-1] = 8'h21; tn[0] = 8'h22; tn[1] = 8'h23;
    $display("%h %h", tn[({{a}} == "b") ? 2'sb11 : 2'sd1], tn[({{a}} == "c") ? 2'sb11 : 2'sd1]);
    $display("%b %b %h", pk[({{a}} == "b") ? 2'sd1 : 2'sd0], pk[byte'({{a}}) & 3 +: 2], md[{{a}} == "b"]);
    pk[({{a}} == "b") +: 2] ^= 2'b11; $display("%b %0d %0d", pk, f("b"), f("bb"));
  end
endmodule
"#,
    out: Some(
        r#"21 23
1 10 12
01011100 1 0"#,
    ),
};

const P_K_INSIDE_NUL: Program = Program {
    name: "k_inside_nul",
    src: r#"module top;
  task automatic t(input string s);
    $display("%0d %0d",
      s.substr(0, 1) inside { {"a", {8{'0}}, "b"} },
      s.substr(0, 1) inside { {"a", 8'h00, "b"} });
  endtask
  initial begin
    t("ab");
  end
endmodule
"#,
    out: Some(r#"1 1"#),
};

const P_K_PART_WRITE: Program = Program {
    name: "k_part_write",
    src: r#"module top;
  string a = "b";
  function [15:0] f1(input string s); begin f1[7:0] = byte'(s); f1[15:8] = 8'h55; end endfunction
  function [15:0] f2(input string s, input [7:0] v); string l; begin l = s; f2[7:0] = v; f2[15:8] = 8'h55; end endfunction
  function [15:0] f3(input [7:0] v); string l; begin l = "b"; f3[7:0] = byte'(l); f3[15:8] = v; end endfunction
  function [15:0] f4(input string s); begin f4[7:0] = byte'({{s}}); f4[15:8] = {7'd0, {{s}} == "b"}; end endfunction
  function [15:0] f5(input string s); begin f5[7:0] = s[0]; f5[15:8] = (s == "b") ? 8'h11 : 8'h22; end endfunction
  initial begin
    $display("%h %h %h", f1("b"), f2("ab", 8'h12), f3(8'h55));
    $display("%h %h %h %h", f4("b"), f4(a), f5("b"), f5(a));
  end
endmodule
"#,
    out: Some(
        r#"5562 5512 5562
0162 0162 1162 1162"#,
    ),
};

const P_L1: Program = Program {
    name: "l1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={"<",LB}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[<ax] 3"#),
};

const P_L2: Program = Program {
    name: "l2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={2{LS}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [qq] 2"#),
};

const P_L3: Program = Program {
    name: "l3",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={2{{LF}}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"F! [aa] 2"#),
};

const P_LATE_EFFECT: Program = Program {
    name: "late_effect",
    src: r#"module sub #(parameter int P=2)(); endmodule
module top; string a="abc",r; sub #(3) u1(); let L(x)={x}; function automatic string f(int k); $write("f%0d ",k); return "z"; endfunction
 initial begin #1 r={"<",{u1.P{{f(1)}}},">"}; $display("%s",r); r={"<",{u1.P-3{{f(2)}}},">"}; $display("%s",r); end endmodule
"#,
    out: Some(
        r#"f1 <zzz>
f2 <>"#,
    ),
};

const P_LATE_MORE: Program = Program {
    name: "late_more",
    src: r#"module sub #(parameter int P = 2) (); logic v; endmodule
module top;
  string a = "ab"; sub #(3) u1(); logic [15:0] w = "ab"; int n; string r;
  function automatic string f(int k); n++; return "z"; endfunction
  initial begin
    r = {"<", {u1.P{{a}}}, ">"}; $display("%s", r);
    $display("%0d %0d", {u1.P{{a}}} == "ababab", {u1.P{{a}}} < '1);
    $display("%s", {"<", {u1.P-3{{f(1)}}}, ">"}); $display("%0d", n);
    $display("%s %0d", {u1.P{{f(1)}}}, n);
    $display("%h", int'({u1.P{{a}}})); if ({u1.P{{a}}} != "x") $display("ne");
  end
endmodule
"#,
    out: Some(
        r#"<ababab>
1 0
<>
1
zzz 2
61626162
ne"#,
    ),
};

const P_LATE_NEGATIVE: Program = Program {
    name: "late_negative",
    src: r#"module ch #(parameter int P = -1)(); endmodule
module top; ch u1(); string a = "x"; string s;
  initial begin #1; s = {u1.P{{a}}}; $display("[%s]", s); end
endmodule
"#,
    out: None,
};

const P_LITERALS: Program = Program {
    name: "literals",
    src: r#"module top; logic [31:0] v; initial begin v={"a",{"b"}}; $display("%h %0d",v,$bits({"a",{"bc"}})); $display("%h",{2{"a",8'h42}}); $display("%0d",{"q",{"r"}}); $display("%0d",{"b"}<{"a",{"c"}}); v=1?{"a"}:"bc"; $display("%h",v); end endmodule
"#,
    out: Some(
        r#"00006162 24
61426142
29042
1
00000061"#,
    ),
};

const P_M1: Program = Program {
    name: "m1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={sa[1].toupper(),">"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[ELEM>] 5"#),
};

const P_M2: Program = Program {
    name: "m2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 sq.push_back("Qel"); r={sq[0].toupper(),">"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[QEL>] 4"#),
};

const P_M3: Program = Program {
    name: "m3",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={ms.substr(0,2).toupper(),">"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[ABC>] 4"#),
};

const P_M4: Program = Program {
    name: "m4",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 b=({s,"z"}<"i"); $display("%0d %0d",b,{s,">"}<"B"); end endmodule
"#,
    out: Some(r#"1 0"#),
};

const P_N1: Program = Program {
    name: "n1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{8'h41,a}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[Aa] 2"#),
};

const P_N2: Program = Program {
    name: "n2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{2{a}}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[aa] 2"#),
};

const P_N3: Program = Program {
    name: "n3",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={"<",{8'h41,a},">"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[<Aa>] 4"#),
};

const P_N4: Program = Program {
    name: "n4",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{"A",a}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[Aa] 2"#),
};

const P_N5: Program = Program {
    name: "n5",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={$size(arr){{s}}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[ababab] 6"#),
};

const P_N6: Program = Program {
    name: "n6",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{a},{0{8'h41}}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[a] 1"#),
};

const P_N7: Program = Program {
    name: "n7",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{a},65}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[aA] 2"#),
};

const P_PAIR1: Program = Program {
    name: "pair1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 x={"<",{a,"t"}}; y={"<",(k?{a,"t"}:{a,"e"})}; $display("%s %s %s",x,y,x==y?"eq":"ne"); end endmodule
"#,
    out: Some(r#"<at <at eq"#),
};

const P_PAIR2: Program = Program {
    name: "pair2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 x={"<",{a,"t"},">"}; y={"<",LB,">"}; if(x!=y) $display("ne"); case({"<",{a,"x"},">"}) y:$display("ok"); default:$display("MISMATCH"); endcase end endmodule
"#,
    out: Some(
        r#"ne
ok"#,
    ),
};

const P_PAIR3: Program = Program {
    name: "pair3",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={"<",(k?{{a},"t"}:{{a},"e"}),">"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[<at>] 4"#),
};

const P_Q1: Program = Program {
    name: "q1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 b=({c?s:"xy"}<"b"); $display("%0d",b); end endmodule
"#,
    out: Some(r#"1"#),
};

const P_REP_FLAT: Program = Program {
    name: "rep_flat",
    src: r#"module top; string a="ab",r; int cnt=0; function automatic string f(); cnt++; return $sformatf("z%0d",cnt); endfunction
 initial begin $display("%s %s",{2{a}},{3{"q",a}}); $display("[%s][%s]",{2{f()}},{2{f(),"."}}); r={3{f()}}; $display("%s %0d",r,cnt); r={0{f()}}; $display("[%s] %0d",r,cnt); $display("[%5s][%-5s]",{2{a}},{2{a}}); $display("%s%s",a,a); r=$sformatf("%s|%s",{2{f()}},{2{f()}}); $display("%s %0d",r,cnt); end endmodule
"#,
    out: Some(
        r#"abab qabqabqab
[z1z1][z2.z2.]
z3z3z3 3
[] 4
[ abab][abab ]
abab
z5z5|z6z6 6"#,
    ),
};

const P_ROUTINES: Program = Program {
    name: "routines",
    src: r#"module top; string ms="mod";
 function automatic string f(input string s); string l; l={s,{"-"}}; return {"<",{l,s},">"}; endfunction
 function string g(input string s); g={"<",{s,"."},">"}; endfunction
 task automatic t(input string s); #1 $display("%s %s",{"[",{s},"]"},{"[",{f(s)},"]"}); endtask
 task st(input string s); $display("%s",{"[",{s,{"t"}},"]"}); endtask
 initial begin $display("%s %s %s",f("lit"),f(ms),f("")); $display("%s %s",g("lit"),g({ms,{"x"}})); fork t("one"); t("two"); join st("lit"); st({ms,{"!"}}); end endmodule
"#,
    out: Some(
        r#"<lit-lit> <mod-mod> <->
<lit.> <modx.>
[one] [<one-one>]
[two] [<two-two>]
[litt]
[mod!t]"#,
    ),
};

const P_S1: Program = Program {
    name: "s1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 ki={s,"x"}[0]; $display("%0d",ki); end endmodule
"#,
    out: Some(r#"97"#),
};

const P_S2: Program = Program {
    name: "s2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 ki={{a},"x"}[1]; $display("%0d",ki); end endmodule
"#,
    out: Some(r#"120"#),
};

const P_S3: Program = Program {
    name: "s3",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 ki={2{{a}}}[0]; $display("%0d",ki); end endmodule
"#,
    out: Some(r#"97"#),
};

const P_S4: Program = Program {
    name: "s4",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 ki={a,{0{8'h41}}}[0]; $display("%0d",ki); end endmodule
"#,
    out: Some(r#"97"#),
};

const P_STATIC_TASKS: Program = Program {
    name: "static_tasks",
    src: r#"module top;
  string v, r; int k;
  task t(input string s, input string u); r = {s, {u, "."}}; k = (s < u); endtask
  task m(input string s); r = s.toupper(); k = s.len(); endtask
  task d(input string s); $display("[%s] %b %b", {"<", {s}, ">"}, s < "b", {s, "x"} < "b"); endtask
  task a(input string s); string l; l = {s, {"-"}}; $display("[%s] %0d %h", l, l.len(), l[1]); endtask
  task w(input string s); $display("%h", s[1]); #1 $display("%h", s[0]); endtask
  initial begin
    v = "abz";
    #1 t("ab", "b"); $display("[%s] %0d", r, k);
    t(v, "ab"); $display("[%s] %0d", r, k);
    m("ab"); $display("[%s] %0d", r, k);
    m(v); $display("[%s] %0d", r, k);
    m({v, {"q"}}); $display("[%s] %0d", r, k);
    d("ab"); d(v); a("ab"); a(v); w("ab"); w({"c", v});
  end
endmodule
"#,
    out: Some(
        r#"[abb.] 1
[abzab.] 0
[AB] 2
[ABZ] 3
[ABZQ] 4
[<ab>] 1 1
[<abz>] 1 1
[ab-] 3 62
[abz-] 4 62
62
61
61
63"#,
    ),
};

const P_STAY_BITS_CALL: Program = Program {
    name: "stay_bits_call",
    src: r#"module top; string a="ab"; function automatic string f(string x); return {x,"!"}; endfunction initial $display("%0d",$bits(f(a))); endmodule
"#,
    out: None,
};

const P_STAY_BITS_METHOD: Program = Program {
    name: "stay_bits_method",
    src: r#"module top; string a = "ab"; initial $display("%0d", $bits({"<", {a.toupper()}})); endmodule
"#,
    out: None,
};

const P_STAY_BITS_SFORMATF: Program = Program {
    name: "stay_bits_sformatf",
    src: r#"module top;
  // $bits may not enclose a function that returns a string (20.6.2).
  int i = 7;
  initial $display("%0d", $bits($sformatf("%0d", i)));
endmodule
"#,
    out: None,
};

const P_STAY_BITS_SFORMATF_PART: Program = Program {
    name: "stay_bits_sformatf_part",
    src: r#"module top;
  // The same as a part of a concatenation.
  string a = "ab"; int i = 7;
  initial $display("%0d", $bits({a, $sformatf("%0d", i)}));
endmodule
"#,
    out: None,
};

const P_STAY_COUNT_LIMIT: Program = Program {
    name: "stay_count_limit",
    src: r#"module top;
  string a = "ab", r;
  initial begin r = {"<", {67108865{{a}}}}; $display("%0d", r.len()); end
endmodule
"#,
    out: None,
};

const P_STAY_DELETE_CALL: Program = Program {
    name: "stay_delete_call",
    src: r#"module top;
  // The call is evaluated once although the count is zero, and it writes a module variable.
  string a = "ab"; int ia[string], n;
  function automatic string f(input string x); n++; return {x, "!"}; endfunction
  initial begin ia["ab"] = 1; ia.delete({a, {0{f("k")}}}); $display("%0d %0d", ia.num(), n); end
endmodule
"#,
    out: None,
};

const P_STAY_G5: Program = Program {
    name: "stay_g5",
    src: r#"module top; string a="a",r; parameter int N=-1; initial begin r={N{{a}}}; $display("%s",r); end endmodule
"#,
    out: None,
};

const P_STAY_GH: Program = Program {
    name: "stay_gh",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="a",r; sub #(3) u1(); initial begin r={$bits(u1.v){{a}}}; $display("%s",r); r={u1.P{a}}; $display("%s",r); end endmodule
"#,
    out: None,
};

const P_STAY_H1: Program = Program {
    name: "stay_h1",
    src: r#"module top; class K; int x; endclass K h,o; string a="a",e=""; function automatic K fk(); return {{8'h41,a}}; endfunction initial begin o=new; o.x=99; h={{8'h41,a}}; $display("H %0d",h==null); end endmodule
"#,
    out: None,
};

const P_STAY_H3: Program = Program {
    name: "stay_h3",
    src: r#"module top; class K; int x; endclass K h,o; string a="a",e=""; function automatic K fk(); return {{8'h41,a}}; endfunction initial begin o=new; o.x=99; h={{e},8'h01}; $display("H %0d",h==null); end endmodule
"#,
    out: None,
};

const P_STAY_ITEM: Program = Program {
    name: "stay_item",
    src: r#"module top; string a="ab"; initial begin #1 case(a) inside {{"a"},{"b"}}:$display("1"); default:$display("0"); endcase end endmodule
"#,
    out: None,
};

const P_STAY_LATE11: Program = Program {
    name: "stay_late11",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; sub #(3) u1(); initial begin #1 r={u1.P-3{{a}}}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: None,
};

const P_STAY_LATE15: Program = Program {
    name: "stay_late15",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; int c=0; sub #(3) u1(); function automatic string f(int k); $write("f%0d ",k); return "z"; endfunction initial begin #1 r={"<",{u1.P-4{{a}}},">"}; $display("%s",r); end endmodule
"#,
    out: None,
};

const P_STAY_MIX: Program = Program {
    name: "stay_mix",
    src: r#"module top;
  string s = "ab";
  logic [15:0] v = 16'h6364;
  bit c = 0;
  initial begin
    $display("%s", c ? s : v);
  end
endmodule
"#,
    out: Some(r#"cd"#),
};

const P_STAY_NC1: Program = Program {
    name: "stay_nc1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{n{t}},"x"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: None,
};

const P_STAY_PCTU_FORMAL: Program = Program {
    name: "stay_pctu_formal",
    src: r#"module top;
  function automatic void t(input string s);
    $display("u=%u", s);
  endfunction
  initial t("ab");
endmodule
"#,
    out: None,
};

const P_STAY_PCTZ_TERN: Program = Program {
    name: "stay_pctz_tern",
    src: r#"module top;
  string s = "ab";
  initial $display("z=%z", 1'b1 ? s : "cd");
endmodule
"#,
    out: None,
};

const P_STAY_STRING_AS_BITS: Program = Program {
    name: "stay_string_as_bits",
    src: r#"// A string used as bits without a cast is illegal (6.16, 11.4.6) ; vita runs it and prints this.
module top;
  string sa[2], a = "ab";
  logic [15:0] w, x; logic c1 = 1;
  function string sf(input int k); sf = k ? "ab" : "c"; endfunction
  function automatic logic wild(input string s); return s ==? 16'h616x; endfunction
  initial begin
    sa[0] = "ab";
    $display("%b %b %b", sa[0] ==? 16'h616x, sf(1) ==? 16'h616x, wild("ab"));
    $display("%h %h", sa[0] + 1, sf(1) + 1);
    $display("%h %b %h", sa[0] >> 8, ^sa[0], sf(1) >> 8);
    w = sa[0]; x = sf(1); $display("%h %h", w, x);
    w = c1 ? sa[0] : 16'h0; x = c1 ? a : 16'h0; $display("%h %h", w, x);
    casez (sa[0]) 16'h61zz: $display("hit"); default: $display("miss"); endcase
  end
endmodule
"#,
    out: Some(
        r#"1 1 1
00006163 00006163
0061 0 0061
6162 6162
6162 6162
hit"#,
    ),
};

const P_STAY_TEXT_BITS: Program = Program {
    name: "stay_text_bits",
    src: r#"// A literal bound to a string formal or a string local, or under string'(..), and read as bits.
module top;
  function logic [15:0] r2(input string s); r2 = s; endfunction
  function logic [31:0] r4(input string s); r4 = s; endfunction
  function logic [7:0] r1(input string s); r1 = s; endfunction
  function logic [39:0] lo(input logic c); string t; t = "pq"; lo = t; endfunction
  initial begin
    $display("%h %h %h", {r2("ab"), 8'h00}, {r4("ab"), 8'h00}, {r1("ab"), 8'h00});
    $display("%h %h", {r2("a"), 8'h00}, {lo(1'b1), 8'hff});
    $display("%b %b", string'("ab") ==? 16'h6162, string'("ab") ==? 16'h616x);
  end
endmodule
"#,
    out: Some(
        r#"616200 0000616200 6200
006100 0000007071ff
1 1"#,
    ),
};

const P_STAY_ZERO_REAL: Program = Program {
    name: "stay_zero_real",
    src: r#"module top;
  string a = "ab";
  string s;
  initial begin
    s = {0{a, 1.5}};
    $display("r=[%s]%0d", s, s.len());
  end
endmodule
"#,
    out: None,
};

const P_TC1: Program = Program {
    name: "tc1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={{c?a:t},"!"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[a!] 2"#),
};

const P_TC2: Program = Program {
    name: "tc2",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 r={c?a:t,"!"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[a!] 2"#),
};

const P_TEXT_EMPTY_ARM: Program = Program {
    name: "text_empty_arm",
    src: r#"// The empty text as one arm of a ?: that stands in a concatenation.
module top;
  string a = "ab", b = "", r; logic c0 = 0, cx = 1'bx;
  initial begin
    r = {"<", c0 ? a : string'(""), ">"}; $display("%s %0d", r, r.len());
    r = {"<", cx ? string'("") : b, ">"}; $display("%s %0d", r, r.len());
    r = {"<", c0 ? a : "", ">"}; $display("%s %0d", r, r.len());
  end
endmodule
"#,
    out: Some(
        r#"<> 2
<> 2
<> 2"#,
    ),
};

const P_TEXT_IS_STRING: Program = Program {
    name: "text_is_string",
    src: r#"module top;
  // A literal in a string cast is a string wherever it stands (6.16, 6.24.1).
  string r, s = "a", e = ""; bit c = 1; int ia[string]; wire w;
  let brace(x) = {"<", x, ">"};
  assign w = {string'("b"), "c"} > "abcd";
  function automatic int len(input string a); return a.len(); endfunction
  function automatic string both(input string a); return {a, {"-", a}}; endfunction
  initial begin
    #1 $display({string'("a"), "b"});
    $display("[%s] [%s]", {string'(""), "x"}, {{string'(""), "x"}, "y"});
    $display("[%s] [%s]", {2{string'("ab")}}, {"<", {3{{string'("ab"), "."}}}, ">"});
    $display("[%s] [%s]", brace(string'("ab")), brace({string'("a"), "b"}));
    $display("[%s] [%s]", c ? string'("yes") : "n", {"<", (c ? "n" : string'("yes")), ">"});
    $display("%b %b %b", w, {string'("b")} < {"abc"}, string'("b") inside {["ab" : "cd"]});
    $display("%0d %s", len({string'("a"), "b"}), both(string'("ab")));
    $display("%b %b %b", {string'("a"), ""} == "a", {string'("a"), ""} != "a", string'("") == "");
    r = $sformatf("%s|%5s|%-5s|", {string'("a"), "b"}, string'("a"), string'("a")); $display("%s", r);
    ia[string'("a")] = 3; $display("%0d %0d", ia["a"], ia[{string'(""), "a"}]);
    case ({string'("b"), e}) "b": $display("hit"); default: $display("miss"); endcase
    $display("%s", {"<", $typename(s), {">", $typename(c)}});
    $display({$typename(s), "."}); $display({"<", {$typename(c), ">"}});
  end
endmodule
"#,
    out: Some(
        r#"ab
[x] [xy]
[abab] [<ab.ab.ab.>]
[<ab>] [<ab>]
[yes] [<n>]
1 0 1
2 ab-ab
1 0 1
ab|    a|a    |
3 3
hit
<string>bit
string.
<bit>"#,
    ),
};

const P_TEXT_NUL: Program = Program {
    name: "text_nul",
    src: r#"module top;
  // A literal with a zero byte, bound to a string: the string has no such byte (6.16).
  string s = "ab"; logic [31:0] y;
  let both(x) = {x, size(x)};
  function logic [7:0] size(input string a); size = a.len(); endfunction
  function string twice(input string a); twice = {a, {a}}; endfunction
  function int local_size(input string a); string t; t = "x\000y"; local_size = t.len() * 10 + a.len(); endfunction
  initial begin
    #1 $display("[%s] [%s]", {string'("a\000b"), s}, twice("\000x\000"));
    $display("%0d %0d", {string'("\000"), ""} == "", local_size("\000"));
    y = both("a\000b"); $display("%h", y);
  end
endmodule
"#,
    out: Some(
        r#"[abab] [xx]
1 20
61006202"#,
    ),
};

const P_TEXT_OWN_NODE: Program = Program {
    name: "text_own_node",
    src: r#"module top;
  // One literal, bound to a string name and to a packed name of the same expanded function.
  let twice(x) = {x, code(x)};
  let pair(x) = {8'h00, x, 8'h00};
  function logic [7:0] code(input string s); code = (s < "b") ? 8'h00 : 8'h02; endfunction
  function logic [23:0] mix(input logic [15:0] v, input string s); mix = {v, code(s)}; endfunction
  function string back(input string s); string t; t = s; back = {t, {t}}; endfunction
  typedef logic [15:0] h_t; typedef logic [7:0] b_t;
  logic [23:0] y; logic [31:0] z; string r;
  initial begin
    #1 y = twice("ab"); $display("%h", y);
    y = mix("cd", "cd"); $display("%h", y);
    z = {pair("ab")}; $display("%h", z);
    y = {h_t'(string'("ab")), 8'h00}; $display("%h", y);
    y = {8'h00, b_t'(string'("a")), 8'h00}; $display("%h", y);
    z = {h_t'(string'("a")), h_t'(string'("abc"))}; $display("%h", z);
    r = back("q"); $display("[%s] %0d", r, r.len());
  end
endmodule
"#,
    out: Some(
        r#"616200
636402
00616200
616200
006100
00616263
[qq] 2"#,
    ),
};

const P_W1: Program = Program {
    name: "w1",
    src: r#"module top; string a="a",s="ab",t="q",r,x,y; bit c=1,k=1; int n=0; int arr[3]; string sa[2]='{"no","Elem"}; string sq[$]; string ms="Abcd"; int ki; bit b; let LB={a,"x"}; let LS=fs(); function automatic string f(); $write("F! "); return "a"; endfunction function string fs(); $write("F! "); return "q"; endfunction let LF=f(); 
 initial begin #1 fork begin wait({s,{"!"}}=="zz!"); $display("w"); end #1 s="zz"; join end endmodule
"#,
    out: Some(r#"w"#),
};

const P_XCOND: Program = Program {
    name: "xcond",
    src: r#"module top; string a="ab",b="cd",e="ab",r; logic c;
 initial begin r=c?a:"ab"; $display("[%s]%0d",r,r.len()); r=c?a:e; $display("[%s]",r); r=c?a:b; $display("[%s]",r); r={"<",c?a:b,">"}; $display("%s",r); $display("%s",{"<",{c?{a,"x"}:{e,"x"}},">"}); end endmodule
"#,
    out: Some(
        r#"[ab]2
[ab]
[]
<>
<abx>"#,
    ),
};

const P_Z_E2: Program = Program {
    name: "z_e2",
    src: r#"module top; string a="ab",r; function string inl(input string x); inl={"<",{x,"."},">"}; endfunction function string inl2(input string x,input bit c); if(c) inl2={x,{"1"}}; else inl2={"0",{x}}; endfunction
 function automatic string rec(int n); if(n==0) return ""; return {"(",{rec(n-1),")"}}; endfunction
 function string loc(input string x); string t; t={x,{x}}; t={t,{"!"}}; loc={{t},t.toupper()}; endfunction
 initial begin $display("%s %s %s",inl("lit"),inl(a),inl("")); $display("%s %s",inl2("q",1),inl2(a,0)); $display("%s",rec(4)); $display("%s",loc("xy")); r=inl({a,{"z"}}); $display("%s",r); $display("%0d %0d",inl("")=="<.>",inl("").len()); end endmodule
"#,
    out: Some(
        r#"<lit.> <ab.> <.>
q1 0ab
(((())))
xyxy!XYXY!
<abz.>
1 3"#,
    ),
};

const P_Z_E3: Program = Program {
    name: "z_e3",
    src: r#"module top; string a="a",r; logic [7:0] big[0:3]; string s70; logic [71:0] w72=72'h414243444546474849; logic [64:0] w65=65'h1_4142434445464748; logic [5:0] w6=6'h21; logic [11:0] wx=12'hx41;
 initial begin s70={5{"0123456789",{"abcd"}}}; $display("%0d",s70.len()); r={{a},w72}; $display("%s %0d",r,r.len()); r={{a},w65}; $display("%0d",r.len()); r={{a},w6}; $display("%s",r); r={{a},wx}; $display("[%s] %0d",r,r.len()); r={{a},{a,wx}}; $display("[%s] %0d",r,r.len()); r={{a},8'sd66}; $display("%s",r); r={{a},{w72}}; $display("%s",r); end endmodule
"#,
    out: Some(
        r#"70
aABCDEFGHI 10
10
a!
[aA] 2
[aaA] 3
aB
aABCDEFGHI"#,
    ),
};

const P_Z_E4: Program = Program {
    name: "z_e4",
    src: r#"module top; string a="a",r; let L1(x,y)={x,{y,"."}}; let L2(x)=x?a:"no"; let L3={L1(a,"b"),L2(1)};
 initial begin r=L1(a,"q"); $display("%s",r); r={"<",L3,">"}; $display("%s",r); $display("%0d",L3=="ab.a"); if (L2(0)=="no") $display("ok"); $display("%s|%s",L2(1),L2(0)); end endmodule
"#,
    out: Some(
        r#"aq.
<ab.a>
1
ok
a|no"#,
    ),
};

const P_Z_E5: Program = Program {
    name: "z_e5",
    src: r#"module top; genvar g; string res[3]; generate for(g=0;g<3;g++) begin: b string n="n"; initial begin #1; n={n,{"g",8'(48+g)}}; res[g]={"[",{n},"]"}; end end endgenerate
 initial begin #2 foreach(res[i]) $write("%s",res[i]); $display; $display("%s",{"<",{b[1].n},">"}); end endmodule
"#,
    out: Some(
        r#"[ng0][ng1][ng2]
<ng1>"#,
    ),
};

const P_Z_E8: Program = Program {
    name: "z_e8",
    src: r#"module top; string a="ab",r; int cnt=0;
 function automatic string f(int i); cnt++; return $sformatf("z%0d",cnt); endfunction
 initial begin r={2{f(1)}}; $display("%s %0d",r,cnt); r={"<",{2{f(1)}},">"}; $display("%s %0d",r,cnt); r={"<",{f(1),"."},f(2)}; $display("%s %0d",r,cnt); $display("%s",{"<",{f(1),"."},f(2)}); r={"<",{0{f(1)}},">"}; $display("%s %0d",r,cnt); r={{2{f(1),f(2)}},a}; $display("%s %0d",r,cnt); end endmodule
"#,
    out: Some(
        r#"z1z1 1
<z2z2> 2
<z3.z4 4
<z5.z6
<> 7
z8z9z8z9ab 9"#,
    ),
};

const P_Z_F1: Program = Program {
    name: "z_f1",
    src: r#"module top; string a="ab",b="wx",r; int cnt=0; bit c0=0; logic cx=1'bx; string q[$];
 function automatic string f(int i); $write("f%0d ",i); return "z"; endfunction
 function string sf(int i); $write("s%0d ",i); return i>1?"yy":"y"; endfunction
 function automatic string fr(); return {"(",{3{f(7),"-"}},")"}; endfunction
 function automatic string fz(); return {"(",{0{f(8)}},")"}; endfunction
 function automatic string ft(input bit c); return {"(",(c?f(1):f(2)),")"}; endfunction
 task automatic tt(); string l; l={2{f(3),{sf(4)}}}; $display("%s",l); #1 l={{l},{2{f(5)}}}; $display("%s",l); endtask
 initial begin $display("%s",fr()); $display("%s",fz()); $display("%s %s",ft(1),ft(0)); fork tt(); tt(); join
  $display("%s",{2{f(1)}},{2{sf(2)}}); r={{2{{2{f(1)}}}},{3{"q",{2{f(2)}}}}}; $display("%s",r); 
  r=$sformatf("%s|%s",{2{f(1)}},{2{f(1)}}); $display("%s",r); r=$sformatf("%s%s",f(1),f(1)); $display("%s",r); r={f(1),f(1)}; $display("%s",r);
  r=cx?f(1):f(2); $display("[%s]",r); r={"<",{0{a}},{0{f(9)}},">"}; $display("%s",r); q.push_back("p1"); q.push_back("p2"); q.push_back("p3"); end endmodule
"#,
    out: Some(
        r#"f7 (z-z-z-)
f8 ()
f1 f2 (z) (z)
f3 s4 zyyzyy
f3 s4 zyyzyy
f5 zyyzyyzz
f5 zyyzyyzz
f1 s2 zzyyyy
f1 f2 zzzzqzzqzzqzz
f1 f1 zz|zz
f1 f1 zz
f1 f1 zz
f1 f2 [z]
f9 <>"#,
    ),
};

const P_Z_G3: Program = Program {
    name: "z_g3",
    src: r#"module top; string a="a",r; parameter int N=2; localparam int K[2]='{3,4}; real R=2.0; genvar g;
 function automatic int cf(int x); return x+1; endfunction
 generate for(g=1;g<3;g++) initial #g $display("g%0d %s",g,{"<",{g{{a}}},{N-g{{a}}},">"}); endgenerate
 initial begin r={N*2{{a}}}; $display("%s",r); r={cf(2){{a}}}; $display("%s",r); r={$clog2(8){{a}}}; $display("%s",r); r={(N>1?3:1){{a}}}; $display("%s",r); r={K[0]{{a}}}; $display("%s",r); r={int'(2){{a}}}; $display("%s",r); r={$bits(int)/16{{a}}}; $display("%s",r); r={2'd3{{a}}}; $display("%s",r); end endmodule
"#,
    out: Some(
        r#"aaaa
aaa
aaa
aaa
aaa
aa
aa
aaa
g1 <aa>
g2 <aa>"#,
    ),
};

const P_Z_G6: Program = Program {
    name: "z_g6",
    src: r#"module top; string a="a",r; initial begin r={0{{a}}}; $display("[%s]",r); r={a,{{0{8'h41}}}}; $display("[%s]%0d",r,r.len());  end endmodule
"#,
    out: Some(
        r#"[]
[a]1"#,
    ),
};

const P_Z_G7: Program = Program {
    name: "z_g7",
    src: r#"module top; string a="a",r; initial begin r={{a},{{0{8'h41}}}}; $display("[%s]%0d",r,r.len());  end endmodule
"#,
    out: Some(r#"[a]1"#),
};

const P_Z_GD: Program = Program {
    name: "z_gd",
    src: r#"module top; string a="a",r; localparam logic [3:0] W=15; initial begin r={(W+4'd2){{a}}}; $display("%s",r); r={(4'd0-4'd1){{a}}}; $display("%s",r);  r={8'shff+8'sd3{{a}}}; $display("%s",r); end endmodule
"#,
    out: Some(
        r#"a
aaaaaaaaaaaaaaa
aa"#,
    ),
};

const P_Z_GF: Program = Program {
    name: "z_gf",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="a",r; sub #(3) u1(); initial begin r={top.u1.P{{a}}}; $display("%s",r); end endmodule
"#,
    out: Some(r#"aaa"#),
};

const P_Z_GG: Program = Program {
    name: "z_gg",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="a",r; sub #(3) u1(); initial begin r={"<",{$bits(u1.v){{a}}},">"}; $display("%s",r); end endmodule
"#,
    out: Some(r#"<aaaaaaaa>"#),
};

const P_Z_GI: Program = Program {
    name: "z_gi",
    src: r#"module top; string a="a",r; initial begin r={1000000{{a}}}; $display("%0d",r.len()); r={3{{"x"}}}; $display("%s",r); r={"<",{2{8'h41,{a}}},{0{{a}}},">"}; $display("%s",r); end endmodule
"#,
    out: Some(
        r#"1000000
xxx
<AaAa>"#,
    ),
};

const P_Z_K2: Program = Program {
    name: "z_k2",
    src: r#"module top; string a="ab",r; bit clk=0; always #1 clk=~clk; initial #6 $finish;
 initial $monitor("%0t %s",$time,{"<",{a,"."},">"}); initial begin #2 a="cd"; #2 a="longer"; end
 always @(posedge clk) $strobe("s %s",{"[",{a},"]"}); initial begin wait({a,{"!"}}=="cd!"); $display("woke %0t",$time); end endmodule
"#,
    out: Some(
        r#"0 <ab.>
s [ab]
woke 2
2 <cd.>
s [cd]
4 <longer.>
s [longer]"#,
    ),
};

const P_Z_LATE1: Program = Program {
    name: "z_late1",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; sub #(3) u1(); initial begin #1 r={top.u1.P{{a}}}; $display("%s %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"abcabcabc 9"#),
};

const P_Z_LATE12: Program = Program {
    name: "z_late12",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; sub #(3) u1(); initial begin #1 r={"<",{u1.P-3{{a}}},">"}; $display("[%s] %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"[<>] 2"#),
};

const P_Z_LATE16: Program = Program {
    name: "z_late16",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; int c=0; sub #(3) u1(); function automatic string f(int k); $write("f%0d ",k); return "z"; endfunction initial begin #1 r={"<",{2{{u1.P{{a}}}}},">"}; $display("%s",r); if ({u1.P{{a}}}=={3{{a}}}) $display("eq"); $display("%s",(c==0)?{u1.P{{b}}}:"no"); end endmodule
"#,
    out: Some(
        r#"<abcabcabcabcabcabc>
eq
wxwxwx"#,
    ),
};

const P_Z_LATE3: Program = Program {
    name: "z_late3",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; sub #(3) u1(); initial begin #1 r={u1.P{{a,"-"}}}; $display("%s %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"abc-abc-abc- 12"#),
};

const P_Z_LATE4: Program = Program {
    name: "z_late4",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; sub #(3) u1(); initial begin #1 r={"<",{u1.P{{a,b}}},">"}; $display("%s %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"<abcwxabcwxabcwx> 17"#),
};

const P_Z_LATE8: Program = Program {
    name: "z_late8",
    src: r#"module sub #(parameter int P=2)(); logic [7:0] v; endmodule
module top; string a="abc",b="wx",r; sub #(3) u1(); initial begin #1 r={u1.P{(1?a:b)}}; $display("%s %0d",r,r.len()); end endmodule
"#,
    out: Some(r#"abcabcabc 9"#),
};

const P_ZERO_FLAT: Program = Program {
    name: "zero_flat",
    src: r#"module top;
  // A replication of count zero as a direct operand of a string concatenation (11.4.12.1).
  string a = "ab", s;
  initial begin
    s = {a, {0{8'h41}}};       $display("[%s] %0d", s, s.len());
    s = {2{a, {0{8'h41}}}};    $display("[%s] %0d", s, s.len());
    s = {{0{8'h41}}, a, "c"};  $display("[%s] %0d", s, s.len());
  end
endmodule
"#,
    out: Some(
        r#"[ab] 2
[abab] 4
[abc] 3"#,
    ),
};

const P_ZERO_FORMAT: Program = Program {
    name: "zero_format",
    src: r#"module top; string a="ab",r; int i=10; let L(n)=$sformatf("%0d",n);
 
 initial begin $display("%s",{a,{0{$sformatf("%0d;%02h",i,i)}}}); end endmodule
"#,
    out: Some(r#"ab"#),
};

const P_ZERO_INDEX_CALL: Program = Program {
    name: "zero_index_call",
    src: r#"module top;
  string sa[2], r; int n = 0;
  function automatic int f(int k); $write("f%0d ", k); return k; endfunction
  initial begin sa[0] = "q"; sa[1] = "z";
    r = {"<", {0{{sa[f(1)]}}}, ">"}; $display("%s", r);
    $display("%s", {"<", {0{{sa[f(0)], "x"}}}, ">"});
    r = {"<", {0{{sa[0].toupper()}}}, ">"}; $display("%s", r); end
endmodule
"#,
    out: Some(
        r#"f1 <>
f0 <>
<>"#,
    ),
};

const P_CONSTANT_NET_CAST: Program = Program {
    name: "constant_net_cast",
    src: r#"module top;
  // A constant net through a cast of a joined string has settled before a process waits on it.
  function f(input string s); f = byte'({s, ""}) == 8'h61; endfunction
  wire w = f("a");
  always @(posedge w) $display("edge w");
  initial #1 $display("%b", w);
endmodule
"#,
    out: Some(r#"1"#),
};
