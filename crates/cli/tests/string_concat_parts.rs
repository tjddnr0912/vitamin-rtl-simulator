//! A string method on a routine's own `string` is a string part of a concatenation and a
//! string operand of a comparison (IEEE 1800-2017 §6.16, §11.4.12.2).
//!
//! The question was answered for a method on a string NET only. A routine's `string`
//! formal is no net, so `{"<", s.toupper(), ">"}` in a function went into the packed
//! concatenation, where a string method counts 8 bits, and printed `CD>` for `<ABCD>` at
//! exit 0; `s.toupper() < "B"` compared the packed bits. A chain of methods on a formal or
//! local was missed the same way.
//!
//! What a nested concatenation, a replication, a `?:` and a `let` make of such a value is
//! left as it was (Q-NESTCAT, Q-STRTERN, Q-LETSTR); `held_nodes_keep_one_character_values`
//! pins that a value which was right in them stays right.
//!
//! Every program runs on the three back ends and staged. ORACLE: Verilator 5.054 prints
//! each expected text. Icarus 13.0 has no `toupper`/`tolower` ("not a string method");
//! it was asked with `substr` and with the operands of a comparison stored in string
//! variables first (its compiler aborts on most direct forms), and prints the same.
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn tool(bin: &str, dir: &Path, args: &[&str]) -> String {
    let out = Command::new(bin)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run");
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The module body `body` prints `want` on every back end and staged.
fn prints(body: &str, want: &str) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_strcat_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("t.sv"),
        format!("`timescale 1ns/1ns\nmodule top;\n{body}\nendmodule\n"),
    )
    .unwrap();
    let vita = env!("CARGO_BIN_EXE_vita");
    for b in ["native", "vm", "interp"] {
        assert_eq!(
            tool(vita, &d, &["--backend", b, "t.sv"]),
            want,
            "{b}: {body}"
        );
    }
    tool(vita, &d, &["vcmp", "t.sv", "-o", "t.vu"]);
    tool(vita, &d, &["velab", "t.vu", "-o", "t.velab"]);
    assert_eq!(tool(vita, &d, &["vrun", "t.velab"]), want, "staged: {body}");
    std::fs::remove_dir_all(&d).ok();
}

/// `expr` over the formals `string s = "Abcd"`, `int a = 5`, returned, assigned and shown.
fn in_frames(expr: &str, want: &str) {
    prints(
        &format!(
            "function automatic string r(string s, int a); return {expr}; endfunction\n\
             function automatic string v(string s, int a); string x; x = {expr}; return x; endfunction\n\
             function string st(string s, int a); st = {expr}; endfunction\n\
             task automatic t(string s, int a); #1 $display(\"[%s]\", {expr}); endtask\n\
             initial begin $display(\"[%s]\", r(\"Abcd\", 5)); $display(\"[%s]\", v(\"Abcd\", 5));\n\
             $display(\"[%s]\", st(\"Abcd\", 5)); t(\"Abcd\", 5); end"
        ),
        &vec![format!("[{want}]"); 4].join(" "),
    );
}

#[test]
fn a_method_on_a_formal_is_a_string_part() {
    in_frames(r#"{"<", s.toupper(), ">"}"#, "<ABCD>");
    in_frames(r#"{s.toupper(), "_", s.tolower()}"#, "ABCD_abcd");
    in_frames("{s.substr(2, 3), s.substr(0, 1)}", "cdAb");
    in_frames(r#"{(s.toupper()), 8'h41, 24'h610062}"#, "ABCDAab");
    // an empty part is nothing, not a character
    in_frames(r#"{s.substr(3, 1), ">"}"#, ">");
    // a zero replication beside it, and a concatenation inside the string one
    in_frames(r#"{s.toupper(), {0{8'h41}}, "x"}"#, "ABCDx");
    in_frames(r#"{s.toupper(), {s.tolower(), "x"}}"#, "ABCDabcdx");
}

#[test]
fn a_chain_of_methods_on_a_formal_or_local() {
    in_frames(r#"{s.substr(0, 2).toupper(), ">"}"#, "ABC>");
    in_frames(
        r#"{"<", s.substr(0, 2).toupper().substr(1, 2), ">"}"#,
        "<BC>",
    );
    prints(
        "function automatic string f(int n); string l; l = \"wxyz\"; return {\"<\", l.substr(0, n).toupper(), \">\"}; endfunction\n\
         initial begin $display(\"[%s]\", f(2)); $display(\"[%s]\", f(0)); end",
        "[<WXY>] [<W>]",
    );
    // a static task, expanded where it is called
    prints(
        "task t(input string s, output string o, inout string io); o = {\"<\", s.substr(0, 2).toupper(), \">\"};\n\
         io = {io.substr(1, 2).toupper(), \"-\", s.toupper().tolower()}; endtask\n\
         string a, b; initial begin b = \"qrs\"; t(\"aBcd\", a, b); $display(\"[%s] [%s]\", a, b); end",
        "[<ABC>] [RS-abcd]",
    );
}

#[test]
fn a_comparison_of_such_a_value_is_lexicographic() {
    prints(
        "function automatic string f(string s, string t); string r; r = \"\";\n\
         if (s.toupper() < t.toupper()) r = {r, \"a\"}; if (s.toupper() >= \"AC\") r = {r, \"b\"};\n\
         if (\"B\" > s.toupper()) r = {r, \"c\"}; if (s.toupper() != t) r = {r, \"d\"};\n\
         if (s.substr(0, 1).toupper() < \"B\") r = {r, \"e\"}; return r; endfunction\n\
         initial begin $display(\"[%s]\", f(\"ab\", \"b\")); $display(\"[%s]\", f(\"b\", \"abc\"));\n\
         $display(\"[%s]\", f(\"ABC\", \"ABC\")); end",
        "[acde] [bde] [ce]",
    );
    // a concatenation that is a string by such a part: `AAx` < `BB`, `Bx` > `AZ`
    prints(
        "function automatic int f(string s); return ({s.toupper(), \"x\"} < \"BB\") * 2 + ({s.toupper(), \"x\"} > \"AZ\"); endfunction\n\
         initial $display(\"%0d %0d %0d\", f(\"aa\"), f(\"b\"), f(\"bbb\"));",
        "2 1 1",
    );
}

#[test]
fn a_comparison_beside_a_fill_literal() {
    prints(
        "function automatic int f(string s); return (s.toupper() < {\"a\", '1}) + 32'd4; endfunction\n\
         function automatic int g(string s); return ({s.toupper(), \"z\"} < \"B\") ? '1 : '0; endfunction\n\
         function int h(input string s, input int a); h = (s.toupper() < \"B\") + a; endfunction\n\
         initial $display(\"%0d %0d %0d %0d %0d %0d\", f(\"ab\"), f(\"b\"), g(\"abc\"), g(\"c\"), h(\"abc\", 5), h(\"c\", 7));",
        "5 5 -1 0 6 7",
    );
}

/// A value one character long is right as packed bits too, also where a node sizes a
/// string by its placeholder width: such a node keeps the packed reading.
#[test]
fn held_nodes_keep_one_character_values() {
    prints(
        "function automatic string n(string s); return {{s.toupper(), \"x\"}, \"y\"}; endfunction\n\
         function automatic string c(string s, int k); return {(k ? {s.toupper(), \"x\"} : \"ef\"), \"y\"}; endfunction\n\
         function automatic string r(string s); return {2{{s.toupper(), \"x\"}}}; endfunction\n\
         function automatic int q(string s, int k); string t = \"Ax\"; return (k ? {s.toupper(), \"x\"} : t) == t; endfunction\n\
         initial begin $display(\"%s %s %s\", n(\"a\"), c(\"a\", 1), r(\"a\"));\n\
         $display(\"%0d\", q(\"a\", 1)); end",
        "Axy Axy AxAx 1",
    );
}

/// A `string` formal of a static task or static void function is a net, so a method on it is
/// known to the classifier; in a nested concatenation, a replication, a `?:` arm or a `let` the
/// value is held to its packed reading, where a one-character result is right
/// (Q-NESTCAT, Q-STRTERN, Q-LETSTR).
/// ORACLE: Verilator 5.054 prints each expected text (Icarus 13.0 has no `toupper`).
#[test]
fn a_method_on_a_static_formal_in_a_held_node_keeps_one_character_values() {
    prints(
        "task show(input string u); $display(\"[%s]\", {\"<\", {u.toupper(), \"b\"}, \">\"}); endtask\n\
         task rep(input string u); $display(\"[%s]\", {\"=\", {2{u.substr(0, 0)}}, \"=\"}); endtask\n\
         initial begin show(\"h\"); rep(\"h\"); end",
        "[<Hb>] [=hh=]",
    );
    prints(
        "function void show(input string u); $display(\"[%s]\", {\"<\", {u.toupper(), \"b\"}, \">\"}); endfunction\n\
         function void rep(input string u); $display(\"[%s]\", {\"=\", {2{u.substr(0, 0)}}, \"=\"}); endfunction\n\
         initial begin show(\"h\"); rep(\"h\"); end",
        "[<Hb>] [=hh=]",
    );
    // two deep, a `?:` arm and a `let`
    prints(
        "let L(x) = {\"(\", x, \")\"};\n\
         task inner(input string u, input bit c); $display(\"[%s]\", {\"<\", (c ? {u.tolower(), \"x\"} : \"no\"), \">\"}); endtask\n\
         task show(input string w); inner(w, 1'b1); endtask\n\
         task lt(input string u); $display(\"[%s]\", L({u.toupper(), \"y\"})); endtask\n\
         initial begin show(\"H\"); lt(\"h\"); end",
        "[<hx>] [(Hy)]",
    );
}

/// The top level of a concatenation stays a string one for any length, in the same routines.
#[test]
fn a_method_on_a_static_formal_at_the_top_level_is_a_string_part() {
    prints(
        "task show(input string u); $display(\"[%s] [%s]\", {\"<\", u.toupper(), \">\"}, {u.substr(1, 2), \"!\"}); endtask\n\
         function void fshow(input string u); $display(\"[%s]\", {\"<\", u.toupper(), \">\"}); endfunction\n\
         initial begin show(\"hEllO\"); fshow(\"hEllO\"); show(\"h\"); end",
        "[<HELLO>] [El!] [<HELLO>] [<H>] [!]",
    );
}

/// A `let` whose actual holds such a concatenation keeps its released text (Q-LETSTR): the
/// second line sizes the string by 8 bits (IEEE says `ABx`). NO ORACLE: Icarus 13.0 has no
/// `let`, Verilator 5.054 stops on it with an internal error. The text is what the released
/// build and the build before NESTBACK print; it guards the held flag at the `let`
/// (`with_concat_held` in `sva_decl.rs`), not a meaning.
#[test]
fn a_let_with_such_an_actual_keeps_the_released_text() {
    prints(
        "let l(a) = a;\n\
         let m(a, b) = {a, b};\n\
         task automatic ta(input string u); $display(\"[%s] [%s]\", l({u.toupper(), \"x\"}), m(u.toupper(), \"x\")); endtask\n\
         initial begin ta(\"a\"); ta(\"ab\"); end",
        "[Ax] [Ax] [Bx] [Bx]",
    );
}

/// The arms of a `?:` whose other arm is a call with an output (the hoisted form) keep the
/// released text. NO OTHER BUILD AND NO SIMULATOR RUNS IT: the released build refuses the call
/// (VITA-E3009), Icarus 13.0 and Verilator 5.054 refuse or stop, so the text is only that of the
/// build before NESTBACK. It pins no meaning; measured: taking the held flag out of
/// `lower_ternary_rhs` (`hoist/arms.rs`) leaves it green.
#[test]
fn the_arms_of_a_hoisted_ternary_keep_the_text_of_the_base() {
    prints(
        "function automatic logic [15:0] o(input int k, output int n); n = k + 1; return 16'h4243; endfunction\n\
         int n; logic [15:0] r;\n\
         task t(input string s, input int k); n = 0; r = k ? {s.toupper(), \"x\"} : o(k, n); $display(\"%h %0d\", r, n); r = k ? o(k, n) : {s.toupper(), \"x\"}; $display(\"%h %0d\", r, n); endtask\n\
         initial begin t(\"a\", 1); t(\"a\", 0); end",
        "4178 0 4243 2 4243 1 4178 1",
    );
}

#[test]
fn a_concatenation_of_bytes_stays_packed() {
    prints(
        "function automatic logic [15:0] f(string s); return {s.getc(0), s.getc(1)}; endfunction\n\
         function automatic logic [63:0] g(string s); return {s.len(), s.atoi()}; endfunction\n\
         initial $display(\"%h %h\", f(\"Ab\"), g(\"12\"));",
        "4162 000000020000000c",
    );
}
