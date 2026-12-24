//! `case` over a string (IEEE 1800-2017 6.16, 12.5): the label whose text equals the string is
//! taken wherever the string lives. A string formal of a function, an automatic task or a class
//! method, and a call that returns a string (`e.name()` too), were kept in a vector temporary of
//! one bit, so every such `case` took its default. Pinned on native, vm and interp. Oracle:
//! Verilator 5.054; Icarus Verilog 13.0 aborts the compile of a `case` over a string
//! (`draw_eval_vec4`).
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_on(src: &str, backend: &str) -> (Vec<String>, String, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_cos_{backend}_{}_{n}", std::process::id()));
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

/// A string formal in every kind of routine: static and automatic function, automatic task, a function of a generate block and of a package, a class method (function and task). Several labels in an item, "", a default in front, strings of other lengths.
#[test]
fn a_string_formal_takes_its_label() {
    pin(
        r#"package pk; function automatic int pf(input string s); case (s) "add": return 1; "sub", "neg": return 2; "": return 3; default: return 0; endcase endfunction endpackage
module top; import pk::*;
  class C; int n;
    function int f(string s); case (s) default: return 0; "add": return 1; "subtract", "neg": return 2; "": return 3; endcase endfunction
    task t(string s); case (s) "a": n = 1; "bb": n = 2; "": n = 3; default: n = 9; endcase endtask
  endclass
  function automatic int af(input string s); case (s) "add": return 1; "sub", "neg": return 2; "": return 3; default: return 0; endcase endfunction
  function int sf(input string s); case (s) "add": return 1; "sub", "neg": return 2; "": return 3; default: return 0; endcase endfunction
  task automatic at(input string s, output int r); case (s) "add": r = 1; "sub", "neg": r = 2; "": r = 3; default: r = 0; endcase endtask
  C c; int r; string v = "sub";
  if (1) begin : g
    function automatic int gf(input string s); case (s) "add": return 1; "sub", "neg": return 2; "": return 3; default: return 0; endcase endfunction
    initial #1 $display("g %0d %0d %0d %0d", gf("add"), gf("neg"), gf(""), gf("addd"));
  end
  initial begin
    $display("p %0d %0d %0d %0d", pf("add"), pf("neg"), pf(""), pf("addd"));
    $display("a %0d %0d %0d %0d %0d", af("add"), af("neg"), af(""), af("addd"), af(v));
    $display("s %0d %0d %0d %0d %0d", sf("add"), sf("neg"), sf(""), sf("ad"), sf(v));
    at("add", r); $display("t %0d", r); at("neg", r); $display("t %0d", r); at("", r); $display("t %0d", r); at("Add", r); $display("t %0d", r);
    c = new; $display("c %0d %0d %0d %0d %0d", c.f("add"), c.f("neg"), c.f("subtract"), c.f(""), c.f("sub"));
    c.t("bb"); $display("%0d", c.n); c.t(""); $display("%0d", c.n); c.t("b"); $display("%0d", c.n);
  end
endmodule
"#,
        &[
            "p 1 2 3 0",
            "a 1 2 3 0 2",
            "s 1 2 3 0 2",
            "t 1",
            "t 2",
            "t 3",
            "t 0",
            "c 1 2 2 3 0",
            "2",
            "3",
            "9",
            "g 1 2 3 0",
        ],
    );
}

/// The temporary belongs to one activation: a recursive function, and three calls of one task that wait inside their `case`.
#[test]
fn each_activation_keeps_its_own_string() {
    pin(
        r#"module top;
  function automatic int rec(input string s, input int d);
    case (s) "a": rec = d == 0 ? 1 : 10 * rec("b", d - 1) + 1; "b": rec = d == 0 ? 2 : 10 * rec("a", d - 1) + 2; default: rec = 9; endcase
  endfunction
  task automatic tk(input string s, input int d, output int r);
    #d case (s) "one": begin #5; case (s) "one": r = 1; default: r = 99; endcase end "two": r = 2; default: r = 3; endcase
    $display("%0t %s %0d", $time, s, r);
  endtask
  int a, b, c;
  initial begin
    $display("%0d %0d %0d", rec("a", 0), rec("a", 3), rec("q", 2));
    fork tk("one", 1, a); tk("two", 2, b); tk("a longer string", 3, c); join
    $display("%0d %0d %0d", a, b, c);
  end
endmodule
"#,
        &[
            "1 2121 9",
            "2 two 2",
            "3 a longer string 3",
            "6 one 1",
            "1 2 3",
        ],
    );
}

/// A call that returns a string, `e.name()` and a conditional with a string arm, in a module process, an `always_comb`, a function and a task.
#[test]
fn a_string_result_takes_its_label() {
    pin(
        r#"module top; typedef enum {add, sub} e_t; e_t e; logic [1:0] z = 0; int y, r; bit one = 1;
  function automatic string sel(input int v); return v == 1 ? "add" : v == 2 ? "sub" : ""; endfunction
  function automatic int f(input int v); case (sel(v)) "add": return 1; "sub": return 2; "": return 3; default: return 0; endcase endfunction
  function automatic int g(input string s, input bit b); case (b ? s : "zz") "add": return 1; "zz": return 2; default: return 0; endcase endfunction
  task automatic t(input e_t k, output int q); case (k.name()) "add": q = 1; "sub": q = 2; default: q = 0; endcase endtask
  always_comb case (sel(z)) "add": y = 1; "sub": y = 2; "": y = 3; default: y = 0; endcase
  initial begin
    #1 $display("%0d", y); z = 1; #1 $display("%0d", y); z = 2; #1 $display("%0d", y);
    e = sub; case (e.name()) "add": $display("add"); "sub": $display("sub"); default: $display("none"); endcase
    $display("%0d %0d %0d", f(1), f(2), f(3)); $display("%0d %0d %0d", g("add", 1), g("add", 0), g("ad", 1));
    t(add, r); $display("%0d", r); t(sub, r); $display("%0d", r);
  end
endmodule
"#,
        &["3", "1", "2", "sub", "1 2 3", "1 2 0", "1", "2"],
    );
}

/// The string is read once, before the labels (12.5): a call with a side effect runs one time, with a match, without one and with a `default` alone.
#[test]
fn a_string_scrutinee_is_read_once() {
    pin(
        r#"module top; int cnt; string m;
  function automatic string nxt(); cnt++; return cnt == 1 ? "a" : cnt == 2 ? "b" : "c"; endfunction
  function automatic string say(input string s); $display("say %s", s); return s; endfunction
  function automatic int f(input string s); case (say(s)) "x": return 1; "y": return 2; "z": return 3; default: return 0; endcase endfunction
  task automatic t(); case (nxt()) "c": $display("c"); "b": $display("b"); "a": $display("a"); default: $display("d"); endcase endtask
  initial begin
    case (nxt()) "c": $display("c"); "b": $display("b"); "a": $display("a"); default: $display("d"); endcase
    $display("%0d", cnt); t(); $display("%0d", cnt);
    case (nxt()) default: $display("only"); endcase
    $display("%0d", cnt);
    $display("%0d", f("z")); $display("%0d", f("q"));
    case (string'(say("k"))) "a": $display("a"); "k": $display("k"); default: $display("none"); endcase
  end
endmodule
"#,
        &[
            "a", "1", "b", "2", "only", "3", "say z", "3", "say q", "0", "say k", "k",
        ],
    );
}

/// `casez`, `casex`, `unique case` and labels that are string variables, over a formal; and the neighbours that keep their vector temporary: a packed vector against string literals, a signed value, x/z bits, a real.
#[test]
fn other_forms_and_other_types() {
    pin(
        r#"module top; string la = "add";
  function automatic int z(input string s); casez (s) "add": return 1; "sub": return 2; "": return 3; default: return 0; endcase endfunction
  function automatic int x(input string s); casex (s) "add": return 1; "sub": return 2; "": return 3; default: return 0; endcase endfunction
  function automatic int u(input string s); unique case (s) "add": return 1; "sub": return 2; "": return 3; default: return 0; endcase endfunction
  function automatic int l(input string s, input string t); case (s) t: return 1; la: return 2; default: return 0; endcase endfunction
  function automatic int v(input logic [23:0] w); case (w) "add": return 1; "sub": return 2; default: return 0; endcase endfunction
  function automatic int n(input logic signed [3:0] w); case (w) -1: return 1; -8: return 2; default: return 0; endcase endfunction
  function automatic int r(input real w); case (w) 1.5: return 1; 2.5: return 2; default: return 0; endcase endfunction
  initial begin
    $display("%0d %0d %0d %0d", z("add"), z("sub"), z(""), z("addd")); $display("%0d %0d %0d %0d", x("add"), x("sub"), x(""), x("addd"));
    $display("%0d %0d %0d %0d", u("add"), u("sub"), u(""), u("addd")); $display("%0d %0d %0d", l("zz", "zz"), l("add", "zz"), l("zzz", "zz"));
    $display("%0d %0d %0d", v("add"), v("sub"), v("")); $display("%0d %0d %0d", n(-1), n(8), n(7));
    $display("%0d %0d %0d", r(1.5), r(2.5), r(0.5));
  end
endmodule
"#,
        &[
            "1 2 3 0", "1 2 3 0", "1 2 3 0", "1 2 0", "1 2 0", "1 2 0", "1 2 0",
        ],
    );
    // Icarus Verilog 13.0 (Verilator has no z argument).
    pin(
        r#"module top;
  function automatic int b(input logic [1:0] w); case (w) 2'b1x: return 1; 2'bz0: return 2; default: return 0; endcase endfunction
  initial $display("%0d %0d %0d", b(2'b1x), b(2'bz0), b(2'b10));
endmodule
"#,
        &["1 2 0"],
    );
}

/// Labels that are string parameters or concatenations, a default argument, a void function, a `case` inside a loop, a literal and a packed scrutinee.
#[test]
fn labels_and_calls_around_a_string_case() {
    pin(
        r#"module top;
  parameter string P = "sub"; localparam string Q = "add"; reg [8*3:1] rv = "sub"; string v = "sub";
  function automatic int f(input string s); case (s) Q: return 1; P: return 2; default: return 0; endcase endfunction
  function automatic int g(input string s); case (s) {"a", "dd"}: return 1; {P, "x"}: return 2; default: return 0; endcase endfunction
  function automatic int h(input string s = "add"); case (s) "add": return 1; default: return 0; endcase endfunction
  function automatic void vf(input string s, ref int r); case (s) "add": r = 1; "sub": r = 2; default: r = 0; endcase endfunction
  function automatic int k(input string s); for (int i = 0; i < s.len(); i++) begin case (s.substr(i, i)) "b": return i; default: ; endcase end return -1; endfunction
  int r;
  initial begin case (P) "sub": $display("P"); default: $display("no"); endcase
    $display("%0d %0d %0d", f("add"), f("sub"), f(P)); $display("%0d %0d %0d", g("add"), g("subx"), g("x")); $display("%0d %0d", h(), h("b"));
    vf("sub", r); $display("%0d", r); $display("%0d %0d", k("aab"), k("aaa"));
    case ("sub") v: $display("lit"); default: $display("nolit"); endcase
    case (rv) "sub": $display("rv"); default: $display("norv"); endcase
  end
endmodule
"#,
        &["P", "1 2 2", "1 2 0", "1 0", "2", "2 -1", "lit", "rv"],
    );
}

/// `case (...) inside` over a string that is computed: read once, then compared (it was refused because it could not be read once).
#[test]
fn case_inside_reads_a_computed_string_once() {
    pin(
        r#"module top; string m = "sub"; int cnt, r;
  function automatic string say(input string s); $display("say %s", s); return s; endfunction
  function automatic int f(input string s); string l; l = s; case (l) inside "add": return 1; "sub", "neg": return 2; "": return 3; default: return 0; endcase endfunction
  initial begin
    case (string'(say("sub"))) inside "add": r = 1; "sub": r = 2; default: r = 0; endcase $display("%0d", r);
    case (m.substr(0, 1)) inside "su": r = 1; "sub": r = 2; default: r = 0; endcase $display("%0d", r);
    $display("%0d %0d %0d %0d", f("add"), f("neg"), f(""), f("x"));
    fork begin case (m) "sub": begin #1; $display("w"); end default: $display("n"); endcase end begin m = "q"; end join
  end
endmodule
"#,
        &["say sub", "2", "1", "1 2 3 0", "w"],
    );
}

/// A conditional whose arms are strings, calls that return a string among them, nested and in parentheses.
#[test]
fn a_conditional_string_takes_its_label() {
    pin(
        r#"module top; bit one = 1; string m = "longer";
  function automatic string gsa(input string z); return z; endfunction
  function automatic int f(input string s, input string t, input bit b); case (b ? s : t) "add": return 1; "sub": return 2; "longer": return 3; default: return 0; endcase endfunction
  function automatic int g(input string s, input bit b); case (b ? s : "zz") "add": return 1; "zz": return 2; "longer": return 3; default: return 0; endcase endfunction
  function automatic int h(input string s, input bit b); case (b ? gsa(s) : "z") "add": return 1; "z": return 2; "longer": return 3; default: return 0; endcase endfunction
  function automatic int k(input string s, input bit b); case ((b ? (one ? s : "q") : gsa("add"))) "add": return 1; "z": return 2; "longer": return 3; default: return 0; endcase endfunction
  initial begin
    $display("%0d %0d %0d", f("add", "sub", 1), f("add", "sub", 0), f("longer", "x", 1));
    $display("%0d %0d %0d", g("add", 1), g("add", 0), g("longer", 1));
    $display("%0d %0d %0d", h("add", 1), h("add", 0), h("longer", 1));
    $display("%0d %0d", k("longer", 1), k("longer", 0));
    case (one ? gsa("add") : gsa("b")) "add": $display("a"); default: $display("d"); endcase
    case (one ? m : "b") "longer": $display("a"); default: $display("d"); endcase
  end
endmodule
"#,
        &["1 2 3", "1 2 3", "1 2 3", "3 1", "a", "a"],
    );
}

/// A `\000` in a string literal is no character of the string (6.16), so the label "a\000b" is the text "ab".
#[test]
fn a_nul_character_of_a_label_does_not_count() {
    pin(
        r#"module top;
  function automatic int f(input string s); case (s) "a\000b": return 1; "ab": return 2; default: return 0; endcase endfunction
  string v = "ab";
  initial begin #1 $display("%0d %0d", f("ab"), f("a")); case (v) "a\000b": $display("m"); default: $display("d"); endcase end
endmodule
"#,
        &["1 0", "m"],
    );
}

/// A conditional whose first arm is a literal: the other arm alone, a formal or a call, says that it is a string.
#[test]
fn a_conditional_with_a_literal_first_is_a_string() {
    pin(
        r#"module top;
  function automatic int f(input string s, input bit b); case (b ? "zz" : s) "add": return 1; "zz": return 2; "longer": return 3; default: return 0; endcase endfunction
  function automatic string sel(input int v); return v == 1 ? "add" : "longer"; endfunction
  function automatic int h(input int v, input bit b); case (b ? "x" : sel(v)) "add": return 1; "x": return 2; "longer": return 3; default: return 0; endcase endfunction
  bit o = 0;
  initial begin
    #1 $display("%0d %0d %0d %0d", f("longer", 0), f("add", 0), f("add", 1), f("dd", 0)); $display("%0d %0d %0d", h(1, 0), h(2, 0), h(2, 1));
    case (o ? "zz" : sel(2)) "longer": $display("m"); default: $display("d"); endcase
  end
endmodule
"#,
        &["3 1 2 0", "1 3 2", "m"],
    );
}

/// The 65th variable of a function whose first argument is a string is no string: 353 is not the 97 of its last byte.
#[test]
fn a_variable_past_the_sixty_fourth_is_no_string() {
    let vars: Vec<String> = (0..70).map(|i| format!("int a{i};")).collect();
    let vars = vars.join(" ");
    let src = format!(
        r#"module top;
  function automatic int f(input string s, input int k);
    {vars}
    a62 = k; a63 = k;
    case (a62) 97: return 1; 353: return 2; default: ; endcase
    case (a63) 97: return 3; 98: return 4; 353: return 5; default: return 0; endcase
  endfunction
  initial #1 $display("%0d %0d %0d", f("a", 97), f("a", 353), f("a", 98));
endmodule
"#
    );
    pin(&src, &["1 2 4"]);
}
