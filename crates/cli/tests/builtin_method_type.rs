//! A call of a built-in method (`q.size()`, `m.num()`, `s.len()` ..), of a system
//! function or of a class method, and a class field named bare in a method, inside a cast
//! or a `case` is an operand of a known width and sign.
//!
//! IEEE 1800-2017 6.24.1: a cast "shall return the value that a variable of the casting
//! type would hold after being assigned the expression", so `longint'(hi + q.size())` is a
//! sum of 64 bits; 12.5 makes a case expression and its items as wide as the widest of
//! them. The methods are `int`: 7.5.2, 7.9.1, 7.10.2.1, 6.16.1, 6.16.8, 6.16.9. An element of
//! a dynamic array, a queue or an associative array, and a reduction without a `with` clause
//! (7.12.3), have the type of the elements.
//!
//! The expected values are computed below from the operands; Verilator 5.054
//! (`--binary --timing --assert`) prints every one of the lines. Icarus Verilog 13.0
//! does not run the programs with associative arrays.
use std::process::Command;

/// (call, its value)
const CALLS: &[(&str, i64)] = &[
    ("q.size()", 2),
    ("d.size()", 3),
    ("m.num()", 2),
    ("m.size()", 2),
    ("ms.num()", 1),
    ("s.len()", 4),
    ("LS.len()", 3),
    (r#"s.compare("abce")"#, -1),
    (r#"s.compare("abcd")"#, 0),
    ("n.atoi()", 2000000000),
    ("h.atohex()", -16),
    ("o.atooct()", -3),
    ("b.atobin()", 5),
    ("s.toupper().len()", 4),
    ("h.substr(0, 1).atohex()", 255),
    // the type of the elements, here `int`
    ("q.sum()", 3),
    ("d.product()", 0),
    ("m.sum()", -8),
    ("ms.or()", 6),
    ("fx.sum()", -2),
    ("fx.xor()", -16),
    ("q[0]", 1),
    ("q[$]", 2),
    ("q[q.size() - 1]", 2),
    ("d[1]", -7),
    ("m[-2]", -9),
    (r#"ms["a"]"#, 6),
];

const HI: i64 = 0x7fff_ffff;
const LO: i64 = -0x8000_0000;
const UI: i64 = 0xffff_fff0;

enum Use {
    /// format, expression, printed value
    Show(&'static str, &'static str, String),
    /// value of the longint `l`, case expression, item: the item is taken
    Hit(i64, &'static str, &'static str),
}
use Use::{Hit, Show};

/// `@` is the call, `#` its number, `v` its value.
fn uses(v: i64) -> Vec<Use> {
    let dec = |e, x: i64| Show("%0d", e, x.to_string());
    let hex = |e, x: i64, bits: usize| {
        let s = format!("{x:016x}");
        Show("%h", e, s[16 - bits / 4..].to_string())
    };
    // one unsigned operand makes all of them unsigned: 32 bits are extended by zeros
    let zext = v & 0xffff_ffff;
    vec![
        dec("longint'(@ + hi)", v + HI),
        dec("longint'(hi + @)", HI + v),
        dec("longint'(p * r + @)", 3_000_000_000 + v),
        dec("longint'(lo - @)", LO - v),
        dec("longint'(ui + @)", UI + zext),
        dec("longint'(one ? hi + @ : lo)", HI + v),
        dec("longint'(hi + @) == hi", i64::from(v == 0)),
        hex("64'(hi + @)", HI + v, 64),
        hex("40'(hi + @)", HI + v, 40),
        hex("8'(hi + @)", HI + v, 8),
        // -16 >> 2 is made at the 32 bits of the call, not at 8
        hex("8'(@ + (n16 >> 2))", 0x3fff_fffc + v, 8),
        // the body of a function that is put in place of its call
        dec("f#(hi)", 2 * HI + v),
        dec("l + hi + @", LO + HI + v),
        Hit(HI + v, "hi + @", "l"),
        Hit(HI + v, "l", "hi + @"),
        Hit(v - 12, "@ - 12", "l"),
        Hit(UI + zext, "ui + @", "l"),
    ]
}

/// System functions with a signed type of their own, and queries folded to a constant
/// (IEEE 1800-2017 20.6.2, 20.7).
const SYSTEM_CALLS: &[(&str, i64)] = &[
    ("$countones(u8)", 3),
    ("$clog2(u8)", 8),
    ("$rtoi(-3.5)", -3),
    (r#"$test$plusargs("zz")"#, 0),
    ("$bits(u8)", 8),
    ("$size(u8)", 8),
    ("$size(q)", 2),
    ("$size(d)", 3),
    ("$high(d)", 2),
    ("$left(nm)", -2),
    ("$right(nm, 1)", 1),
    ("$low(nm)", -2),
    ("$high(nm)", 1),
    ("$increment(nm)", -1),
    ("$dimensions(nm)", 1),
    ("$unpacked_dimensions(q)", 1),
    ("$countones(q.sum() with (item))", 2),
];

/// The program and the lines it prints.
fn program(calls: &[(&str, i64)]) -> (String, Vec<String>) {
    let (mut funcs, mut body, mut want) = (String::new(), String::new(), Vec::new());
    for (i, &(call, v)) in calls.iter().enumerate() {
        funcs +=
            &format!("  function longint f{i}(input int a); f{i} = a * 2 + {call}; endfunction\n");
        for u in uses(v) {
            let text = |e: &str| e.replace('@', call).replace('#', &i.to_string());
            let at = want.len();
            let (st, val) = match u {
                Show(f, e, val) => (format!("l = lo; $display(\"{at} {f}\", {});", text(e)), val),
                Hit(l, e, item) => (
                    format!(
                        "l = {}64'sd{}; case ({}) {}: $display(\"{at} hit\"); \
                         default: $display(\"{at} miss\"); endcase",
                        if l < 0 { "-" } else { "" },
                        l.abs(),
                        text(e),
                        text(item)
                    ),
                    "hit".to_string(),
                ),
            };
            body += &format!("    {st}\n");
            want.push(format!("{at} {val}"));
        }
    }
    let src = format!(
        r#"module top;
  localparam string LS = "abc";
  int q[$], d[], m[int], ms[string], fx[3];
  string s = "abcd", n = "2000000000", h = "fffffff0", o = "37777777775", b = "101";
  int hi = 32'h7fffffff, lo = 32'h80000000, p = 60000, r = 50000;
  int unsigned ui = 32'hfffffff0; byte n16 = -16; bit one = 1; longint l; bit [7:0] u8 = 200; logic [-2:1] nm;
{funcs}  initial begin
    q.push_back(1); q.push_back(2); d = new[3]; d[1] = -7;
    m[1] = 1; m[-2] = -9; ms["a"] = 6; fx[0] = 5; fx[1] = -9; fx[2] = 2;
{body}  end
endmodule
"#
    );
    (src, want)
}

/// Runs `src` on the three back ends and names every line that is not as expected.
fn check(tag: &str, src: &str, want: &[String]) {
    let d = std::env::temp_dir().join(format!("vita_method_type_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    for backend in ["native", "interp", "vm"] {
        let o = Command::new(env!("CARGO_BIN_EXE_vita"))
            .args(["--backend", backend, "t.sv"])
            .current_dir(&d)
            .output()
            .expect("run vita");
        let out = String::from_utf8_lossy(&o.stdout);
        let got: Vec<&str> = out.lines().take(want.len()).collect();
        let bad: Vec<String> = (0..want.len())
            .filter(|&i| got.get(i) != Some(&want[i].as_str()))
            .map(|i| {
                let st = src.lines().find(|l| l.contains(&format!("\"{i} ")));
                format!("{:?}, not {:?}: {}", got.get(i), want[i], st.unwrap_or(""))
            })
            .collect();
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(
            bad.is_empty(),
            "{backend}: {} wrong\n{}\n{err}",
            bad.len(),
            bad.join("\n")
        );
        assert_eq!(o.status.code(), Some(0), "{backend}\n{err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn every_method_in_every_place() {
    let (src, want) = program(CALLS);
    check("all", &src, &want);
}

#[test]
fn every_system_function_in_every_place() {
    let (src, want) = program(SYSTEM_CALLS);
    check("system", &src, &want);
}

/// What stands beside the call or in it: a function called once, a real partner, a method
/// typed by the element, `getc`, a string formal, a dynamic array formal.
#[test]
fn neighbours_and_receivers() {
    let src = r#"class c; function int size(); return 3; endfunction
  function longint g(input int x); return longint'(this.size() ? 32'sh7fffffff + x : 0); endfunction
endclass
module sub; function int hf(input int x); return x; endfunction endmodule
module top;
  sub u(); int q[$], dd[], hi = 32'h7fffffff, neg = -5, calls = 0; string s = "abcd"; real r = 2.5; localparam string LS = "abc";
  longint l; int y = -8;
  function int f(input int x); calls = calls + 1; return x; endfunction
  function automatic longint fs(input string t); return 64'(hi + t.len()); endfunction
  function automatic longint fd(input int a[]); return longint'(hi + a.size() + a[0]); endfunction
  shortint a = 1; byte bq[$]; c o;
  function automatic longint fg(input string t);
    return longint'(t.getc(0) == 97 ? hi + t.len() : 0);
  endfunction
  function longint fl(input string z); string t; t = z; fl = 64'(hi + t.len()); endfunction
  int unsigned ui = 32'hfffffff0;
  wire [63:0] w = 64'(hi + s.len());
  initial begin
    q.push_back(1); q.push_back(5); dd = new[4]; dd[0] = -1; o = new;
    bq.push_back(-100); bq.push_back(-1); #1;
    $display("0 %0d %0d", longint'(hi + q.size() + f(1)), calls);
    calls = 0; case (hi + q.size() + f(1)) 64'sd2147483650: l = 1; default: l = 0; endcase
    $display("1 %0d %0d", l, calls);
    $display("2 %0d", longint'(q.size() * r));
    $display("3 %0d", longint'(s.atoreal() + q.size() + r));
    $display("4 %0d", longint'(neg + s.getc(0)));
    $display("5 %0d", longint'(q.sum() + q.size()));
    $display("6 %0d %0d", fs("abc"), fd(dd));
    $display("7 %0d", w);
    l = -8; case (s.len() - 12) l: $display("8 hit"); default: $display("8 miss"); endcase
    case (s.len() - 12) y: $display("9 hit"); default: $display("9 miss"); endcase
    case (s.len() - 12) 40'hfffffff8: $display("10 miss"); 40'hfffffffff8: $display("10 hit"); endcase
    case (s.compare("abce")) inside [-2:-1]: $display("11 hit"); default: $display("11 miss"); endcase
    case (s.len()) inside [5:9]: $display("12 miss"); 4: $display("12 hit"); endcase
    $display("13 %0d", longint'(neg - s.getc(1) < 0 ? 0 : hi + q.size()));
    $display("14 %0d", longint'(q.sum() == 6 ? hi + q.size() : neg));
    $display("15 %0d", longint'(o.size() > 2 ? hi + q.size() : neg));
    $display("16 %0d", longint'((q.sum() with (item * 2)) == 12 ? hi + q.size() : neg));
    $display("17 %0d", longint'((s.toupper().substr(0, 1) == "AB") ? hi + q.size() : neg));
    $display("18 %0d", longint'(u.hf(1) == 1 ? hi + q.size() : neg));
    $display("19 %0d", longint'(hi + bq[0]));
    $display("20 %0d", longint'(neg + bq.sum()));
    $display("21 %0d", 40'(bq.sum() * q.size()));
    $display("22 %0d", longint'(s.getc(0) ? hi + q.size() : neg));
    $display("23 %0d", longint'(q.size() + ui + hi + (s.getc(0) > 1)));
    $display("24 %0d", longint'(q.size() + ui + hi + !s.getc(0)));
    $display("25 %0d", longint'((hi + q.size()) << (s.getc(0) & 1)));
    $display("26 %0d", longint'(q.size() + hi + q[s.getc(0) - 97]));
    $display("27 %0d", longint'(q.size() + ui + hi + y[s.getc(0) - 97 +: 4]));
    $display("28 %0d", fg("abc"));
    $display("29 %0d", fl("abc"));
    $display("30 %0d", o.g(1));
    l = -113; case (bq.sum() - 12) l: $display("31 hit"); default: $display("31 miss"); endcase
    $display("32 %0d", longint'(LS.getc(0) == 97 ? hi + q.size() : neg));
  end
endmodule
"#;
    let want = [
        "0 2147483650 1",
        "1 1 1",
        "2 5",
        "3 5",
        // Verilator reads `getc` as unsigned and prints 4294967388; a `byte` is signed
        // (6.16.3, 6.11.3)
        "4 92",
        "5 8",
        "6 2147483650 2147483650",
        "7 2147483651",
        "8 hit",
        "9 hit",
        "10 hit",
        // refused before: the lowering called `len()` unsigned and the engine signed
        "11 hit",
        "12 hit",
        // from here on: something whose type is not known stands where it cannot reach the sum
        "13 2147483649",
        "14 2147483649",
        "15 2147483649",
        "16 2147483649",
        "17 2147483649",
        "18 2147483649",
        "19 2147483547",
        "20 -106",
        "21 -202",
        "22 2147483649",
        "23 6442450930",
        "24 6442450929",
        "25 4294967298",
        "26 2147483650",
        "27 6442450937",
        "28 2147483650",
        "29 2147483650",
        "30 2147483648",
        "31 hit",
        "32 2147483649",
    ];
    check("near", src, &want.map(String::from));
}

/// A reduction alone in a cast: its width is the element's, wider or narrower than 32 bits.
#[test]
fn a_reduction_alone_in_a_cast() {
    let src = r#"module top;
  byte bq[$] = '{2, 3}, nq[$] = '{-2, 1}; shortint sd[]; longint wq[$] = '{64'sh7_0000_0001, 64'sd1};
  byte unsigned uq[$] = '{200, 5}; byte st[3] = '{1, 2, 3}; logic signed [39:0] q40[$]; int n = 3; byte b = 57;
  function automatic byte sf(input byte a); return a; endfunction
  function longint fm(input longint a); fm = a; endfunction
  function longint fk(); fk = nq.sum(); endfunction
  initial begin
    sd = new[2]; sd[0] = 5; sd[1] = -9; q40.push_back(-40'sd7); #1;
    $display("0 %h %h %h %h", 64'(bq.sum()), 40'(bq.sum()), 16'(bq.sum()), 4'(bq.sum()));
    $display("1 %h %h %h %h", longint'(bq.sum()), int'(bq.sum()), shortint'(bq.sum()), byte'(bq.sum()));
    $display("2 %h %h %h %h", 64'(sd.sum()), 40'(sd.sum()), longint'(sd.sum()), int'(sd.sum()));
    $display("3 %h %h %h %h", 64'(wq.sum()), 40'(wq.sum()), 32'(wq.sum()), 72'(wq.sum()));
    $display("4 %h %h %h %h", 64'(uq.sum()), 40'(uq.sum()), 16'(uq.sum()), longint'(uq.sum()));
    $display("5 %h %h %h %h", 64'(st.sum()), 40'(st.sum()), 16'(st.product()), longint'(st.sum()));
    $display("6 %h %h %h %h", 64'(q40.sum()), 48'(q40.sum()), 32'(q40.sum()), longint'(q40.sum()));
    $display("7 %h %h", 64'($signed(bq.sum())), longint'($signed(sd.sum())));
    $display("8 %h %h", fm(nq.sum()), fk());
    // under `$signed` and beside a call, and in a concatenation
    $display("9 %h", 64'($signed(nq.sum() + sf(56)) + n));
    $display("10 %h", 64'($unsigned(nq.sum() + sf(56)) + n));
    $display("11 %h", 64'({nq.sum(), b} + n));
    $display("12 %h", 64'((nq.sum() >> 1) + n));
  end
endmodule
"#;
    let want = [
        "0 0000000000000005 0000000005 0005 5",
        "1 0000000000000005 00000005 0005 05",
        "2 fffffffffffffffc fffffffffc fffffffffffffffc fffffffc",
        "3 0000000700000002 0700000002 00000002 000000000700000002",
        "4 00000000000000cd 00000000cd 00cd 00000000000000cd",
        "5 0000000000000006 0000000006 0006 0000000000000006",
        "6 fffffffffffffff9 fffffffffff9 fffffff9 fffffffffffffff9",
        "7 0000000000000005 fffffffffffffffc",
        "8 ffffffffffffffff ffffffffffffffff",
        "9 000000000000003a",
        "10 000000000000003a",
        "11 000000000000ff3c",
        "12 8000000000000002",
    ];
    check("bare", src, &want.map(String::from));
}

/// A user function beside a method is called once, in a cast and in a `case`, and the case
/// takes the sign the function declares.
#[test]
fn a_call_beside_a_method_is_made_once() {
    let src = r#"module top;
  int q[$] = '{1, 2, 3}, n = 3; byte bq[$] = '{-1, 2}; longint x; string s = "abc"; longint big = 64'sd3000000000;
  function automatic byte sf(input byte a); $display("call %0d", a); return a; endfunction
  function automatic int si(input int a); $display("icall %0d", a); return a; endfunction
  function longint il(input byte a); il = sf(a) + q.size(); endfunction
  initial begin
    #1;
    $display("0 %0d", longint'(sf(-3) + q.size()));
    $display("1 %0d", 64'(si(-3) * s.len()));
    $display("2 %0d", longint'(si(-3) + bq[0]));
    $display("3 %0d", longint'(si(-3) + bq.sum()));
    $display("4 %0d", il(-9));
    $display("5 %0d", longint'(big + si(q.size())));
    $display("6 %0d", longint'(bq[si(0)] * bq.size()));
    case (sf(-3) + q.size()) 64'sd0: $display("7 hit"); default: $display("7 miss"); endcase
    case (sf(-3) + n) 64'sd0: $display("8 hit"); default: $display("8 miss"); endcase
    case (sf(-3)) -64'sd3: $display("9 hit"); default: $display("9 miss"); endcase
    case (big - big - 3) sf(-3) + 0: $display("10 hit"); default: $display("10 miss"); endcase
    // `getc` keeps the walk from typing the operand: it is still evaluated at 64 bits
    x = -91; case (q.sum() - s.getc(0)) x: $display("11 hit"); default: $display("11 miss"); endcase
    x = 64'sd2147483650; case (32'sh7fffffff + q.size() + (s.getc(0) & 0)) x: $display("12 hit"); default: $display("12 miss"); endcase
  end
endmodule
"#;
    let want = [
        "call -3",
        "0 0",
        "icall -3",
        "1 -9",
        "icall -3",
        "2 -4",
        "icall -3",
        "3 -2",
        "call -9",
        "4 -6",
        "icall 3",
        "5 3000000003",
        "icall 0",
        "6 -2",
        "call -3",
        "7 hit",
        "call -3",
        "8 hit",
        "call -3",
        "9 hit",
        "call -3",
        "10 hit",
        "11 hit",
        "12 hit",
    ];
    check("once", src, &want.map(String::from));
}

/// An element with x and z bits that is given to a function put in place of its call keeps
/// them, and its sign. Icarus Verilog 13.0 prints these lines; Verilator has two states.
#[test]
fn an_element_with_unknown_bits_in_a_function() {
    let src = r#"module top;
  logic signed [7:0] q[$];
  function [15:0] f(input signed [15:0] a); f = a; endfunction
  function [15:0] b16(input bit signed [15:0] a); b16 = a; endfunction
  initial begin
    q.push_back(8'shx5); q.push_back(8'sh8d); q.push_back(8'shz1); q.push_back(8'b1x001101); #1;
    $display("0 %b %b", f(q[0]), f(q[1]));
    $display("1 %b %b", f(q[2]), f(q[3]));
    $display("2 %b", b16(q[3]));
  end
endmodule
"#;
    let want = [
        "0 xxxxxxxxxxxx0101 1111111110001101",
        "1 zzzzzzzzzzzz0001 111111111x001101",
        "2 1111111110001101",
    ];
    check("unknown", src, &want.map(String::from));
}

/// 12.5 with 11.8.1: one unsigned expression makes the case expression and all items
/// unsigned, an operation inside them too, also where no operand has to grow. Verilator
/// 5.054 prints every line, Icarus Verilog 13.0 those without a queue.
#[test]
fn an_unsigned_item_makes_the_whole_case_unsigned() {
    let src = r#"module top;
  int a = -5, b = 3, q[$] = '{1, 2, -9}; longint sl = -64'sd3; bit [63:0] u; byte c = -2; bit [31:0] u32; shortint sh = -7;
  function [79:0] ne(input bit x); ne = (c < sl) + x; endfunction
  initial begin
    #1;
    // -6 is fffffffa: >>> 1 is a logical shift, 7ffffffd
    u32 = 32'h7ffffffd; case (q.sum() >>> 1) u32: $display("0 hit"); default: $display("0 miss"); endcase
    u32 = -3; case (q.sum() >>> 1) u32: $display("1 hit"); default: $display("1 miss"); endcase
    u32 = 32'h7ffffffd; case (a >>> 1) u32: $display("2 hit"); default: $display("2 miss"); endcase
    // fffffffb / 3
    u32 = 32'h55555553; case (a / 3) u32: $display("3 hit"); default: $display("3 miss"); endcase
    // the 32 bit operands are extended by zeros to 64
    u = 64'd4294967288 % 64'hffff_ffff_ffff_fffd; case ((a ^ b) % sl) u: $display("4 hit"); default: $display("4 miss"); endcase
    // 0000fff9 - 3
    u32 = 32'h0000fff6; case (sh - b) u32: $display("5 hit"); default: $display("5 miss"); endcase
    // the unsigned item need not be the one that matches
    case (a / b) -1: $display("6 signed"); 32'd5: $display("6 no"); 32'sh55555553: $display("6 hit"); default: $display("6 miss"); endcase
    case (32'd1431655763) a / b: $display("7 hit"); default: $display("7 miss"); endcase
    case (a > 0 ? a : c) u32: $display("8 no"); 32'h000000fe: $display("8 hit"); default: $display("8 miss"); endcase
    // all signed
    case (a / b) -1: $display("9 hit"); default: $display("9 miss"); endcase
    case (q.sum() >>> 1) -3: $display("10 hit"); default: $display("10 miss"); endcase
    // a comparison is unsigned, its operands keep their sign
    case ((b < -4) + (q.sum() < b)) 64'd1: $display("11 hit"); default: $display("11 miss"); endcase
    $display("12 %0d", ne(1));
  end
endmodule
"#;
    let want = [
        "0 hit", "1 miss", "2 hit", "3 hit", "4 hit", "5 hit", "6 hit", "7 hit", "8 hit", "9 hit",
        "10 hit", "11 hit", "12 1",
    ];
    check("sign", src, &want.map(String::from));
}

/// A name that a later pass resolves (a child's net read in a generate block, an upward name,
/// a named block's net) has a type that is not known when the `case` is lowered: it can be
/// signed, unsigned, a real or a string. Such a case is read as before, also beside an
/// operand that is known to be unsigned (IEEE 1800-2017 11.8.1: one real operand makes the
/// comparison real). Verilator 5.054 prints every line but these: 3 to 7 (2, 2, 1, 2, 2: a
/// sign the lowering takes to be unsigned, beside an operand of the generate block), 9, 10
/// and 11 (2 each: a late name beside an unsigned item) and the last one (1), where a late
/// operation stands as a label beside a late operation as the selector and the pair keeps
/// its own signs.
#[test]
fn a_case_over_a_late_name() {
    let src = r#"module ch;
  logic signed [7:0] hs = 8'h97; logic [7:0] hu = 8'h97; logic signed [7:0] os = 3; logic [7:0] ou = 3;
  logic signed [7:0] s = -5; int h = 7; bit hb = 1; logic signed [11:0] h0 = 12'shfff;
  logic signed [7:0] k = -105; int p = 105;
  function automatic int hf(input int a); return a; endfunction
endmodule
module top;
  ch u1(); int r, n, a = -5, b = 7, t = 32'she9e0f71d; logic signed [7:0] v = -105; logic [7:0] w = 8'h97;
  byte q[$] = '{8'h97}; byte bq[$] = '{-128, 5}; shortint sq[$] = '{-105}; byte bb = -128; logic signed [2:0] en = 3;
  function int f(int x); case (x) 0: f = 0; default: f = 1; endcase endfunction
  function logic signed [7:0] f8(logic signed [7:0] x); case (x) 0: f8 = 0; default: f8 = x; endcase endfunction
  initial n = 7;
  if (1) begin : g
    logic signed [7:0] m = -5;
    initial begin
      #1;
      case (v) -105: r = 1; u1.hu: r = 2; default: r = 9; endcase $display("0 %0d", r);
      case (v) -105: r = 1; u1.ou: r = 2; default: r = 9; endcase $display("1 %0d", r);
      case (q[0]) -105: r = 1; u1.hu: r = 2; default: r = 9; endcase $display("2 %0d", r);
      case (q.sum()) -105: r = 1; u1.hu: r = 2; default: r = 9; endcase $display("3 %0d", r);
      case (v + 0) -105: r = 1; u1.hu: r = 2; default: r = 9; endcase $display("4 %0d", r);
      case (v) -105: r = 1; u1.hs: r = 2; default: r = 9; endcase $display("5 %0d", r);
      case (v) u1.os: r = 1; -105: r = 2; default: r = 9; endcase $display("6 %0d", r);
      case (q[0]) u1.os: r = 1; -105: r = 2; default: r = 9; endcase $display("7 %0d", r);
      case (q.sum()) u1.os: r = 1; -105: r = 2; default: r = 9; endcase $display("8 %0d", r);
      case (u1.hs) -105: r = 1; 8'h97: r = 2; default: r = 9; endcase $display("9 %0d", r);
      case (u1.hs) -105: r = 1; w: r = 2; default: r = 9; endcase $display("10 %0d", r);
      case (u1.hs + 1) -104: r = 1; w + 1: r = 2; default: r = 9; endcase $display("11 %0d", r);
      case (u1.hu) -105: r = 1; 151: r = 2; default: r = 9; endcase $display("12 %0d", r);
      case (u1.hs) -105: r = 1; 151: r = 2; default: r = 9; endcase $display("13 %0d", r);
      case (u1.s) -5: r = 1; default: r = 9; endcase $display("14 %0d", r);
      casez (u1.s) -5: r = 1; default: r = 9; endcase $display("15 %0d", r);
      casex (u1.s) -5: r = 1; default: r = 9; endcase $display("16 %0d", r);
      // a reduction, which has a width now, beside a late name
      case (en + (u1.hf(n) ? bb : sq.sum())) (en + (u1.hf(n) ? bb : sq.sum())): r = 1; default: r = 9; endcase $display("17 %0d", r);
      case (en + (u1.h ? bb : sq.sum())) -125: r = 1; default: r = 9; endcase $display("18 %0d", r);
      case (sq.sum() >>> u1.hb) -53: r = 1; default: r = 9; endcase $display("19 %0d", r);
      case (sq.sum() + 1) u1.h - 111: r = 1; default: r = 9; endcase $display("20 %0d", r);
      case (sq[0] + 0) -105, u1.h: r = 1; default: r = 9; endcase $display("21 %0d", r);
      case (sq.sum()) -105: r = 1; u1.h: r = 2; default: r = 9; endcase $display("22 %0d", r);
      case (sq.sum() + bq.sum()) u1.h - 235: r = 1; default: r = 9; endcase $display("23 %0d", r);
      case (sq.sum() ^ u1.h) -112: r = 1; default: r = 9; endcase $display("24 %0d", r);
      // a late selector that is an operation, unsigned labels: the operation is unsigned
      case (-top.a) 64'h00000000_00000005: r = 1; 64'hffffffff_00000005: r = 2; default: r = 9; endcase $display("25 %0d", r);
      case (top.a >>> 1) 64'h00000000_7ffffffd: r = 1; 64'h00000000_fffffffd: r = 2; default: r = 9; endcase $display("26 %0d", r);
      case (~top.b) 64'h00000000_fffffff8: r = 1; 64'hffffffff_fffffff8: r = 2; default: r = 9; endcase $display("27 %0d", r);
      case (top.a + top.b) 64'h1_00000002: r = 1; 64'h2: r = 2; default: r = 9; endcase $display("28 %0d", r);
      case (u1.h0 - t) 64'h00000000_161f08e2: r = 1; default: r = 9; endcase $display("29 %0d", r);
      // a function with a `case` of its own in the selector and in a label
      case (u1.s + f(0)) f(0) - 5: r = 1; default: r = 9; endcase $display("30 %0d", r);
      case (u1.s + f(0)) f(0) - 5: r = 1; u1.s: r = 2; default: r = 9; endcase $display("31 %0d", r);
      case (u1.k + f8(8'sd1)) f8(8'sd1) - 106: r = 1; u1.k: r = 2; default: r = 9; endcase $display("32 %0d", r);
    end
  end
  initial begin
    #2;
    case (g.m) -5: r = 1; default: r = 9; endcase $display("33 %0d", r);
  end
  // a late operation as a label beside a late operation as the selector: as before
  if (1) begin : g2
    initial begin #3; case (u1.k + 0) -u1.p: r = 2; w: r = 1; default: r = 9; endcase $display("34 %0d", r); end
  end
endmodule
"#;
    let want = [
        "2", "9", "2", "1", "1", "2", "9", "9", "2", "1", "1", "1", "2", "1", "1", "1", "1", "1",
        "1", "1", "1", "1", "1", "1", "1", "2", "1", "2", "1", "9", "1", "1", "9", "1", "2",
    ];
    let want: Vec<String> = want
        .iter()
        .enumerate()
        .map(|(i, v)| format!("{i} {v}"))
        .collect();
    check("late", src, &want);
}

/// A real operand beside a late selector, and a late operation as the selector beside
/// unsigned labels: the case is read as it was (a real is compared as a real, and the
/// selector is not stored wider than it was), so every line is what it was before.
/// Verilator 5.054 prints the two lines of the second program and, of the first, every line
/// but those numbered 6, 7, 8 and 15 (2 each: a real item beside a late operation that is
/// compared with an unsigned item as before).
#[test]
fn a_real_item_and_a_late_operation_are_read_as_before() {
    let src = r#"module ch; real r = 2.5; string s = "ab"; logic signed [7:0] h = -105; real rn = -105.0; endmodule
module top;
  ch u1(); int r; logic [7:0] w = 8'h97; string t = "ab"; real x = 2.5;
  if (1) begin : g
    initial begin #2;
      case (u1.r) 8'd3: r = 1; 2.5: r = 2; default: r = 9; endcase $display("0 %0d", r);
      case (u1.r) 2.5: r = 1; w: r = 2; default: r = 9; endcase $display("1 %0d", r);
      case (u1.rn) w: r = 1; -105.0: r = 2; default: r = 9; endcase $display("2 %0d", r);
      case (u1.s) "ab": r = 1; "c": r = 2; default: r = 9; endcase $display("3 %0d", r);
      case (u1.s) "c": r = 1; t: r = 2; default: r = 9; endcase $display("4 %0d", r);
      case (u1.h + 0) w: r = 1; u1.rn: r = 2; default: r = 9; endcase $display("5 %0d", r);
      case (u1.h + 0) w: r = 1; -105.0: r = 2; default: r = 9; endcase $display("6 %0d", r);
      case (u1.h + 0) w: r = 1; x: r = 3; u1.r - 107.5: r = 2; default: r = 9; endcase $display("7 %0d", r);
      case (x + u1.h) w: r = 1; u1.r: r = 2; default: r = 9; endcase $display("8 %0d", r);
    end
  end
  initial begin #3;
    case (top.x) 8'd3: r = 1; 2.5: r = 2; default: r = 9; endcase $display("9 %0d", r);
    case (top.t) "c": r = 1; "ab": r = 2; default: r = 9; endcase $display("10 %0d", r);
    case (top.w + 0) 8'h1: r = 1; top.x + 148.5: r = 2; 151: r = 3; default: r = 9; endcase $display("11 %0d", r);
    case (top.u1.h + 0) w: r = 1; top.x - 107.5: r = 2; default: r = 9; endcase $display("12 %0d", r);
  end
endmodule
"#;
    let want = [
        "2", "1", "2", "1", "2", "1", "1", "1", "9", "2", "2", "2", "1",
    ];
    let want: Vec<String> = want
        .iter()
        .enumerate()
        .map(|(i, v)| format!("{i} {v}"))
        .collect();
    check("real_late", src, &want);
    let src = r#"module ch; logic signed [11:0] t = -105; endmodule
module top;
  ch u1(); shortint sq[$];
  initial sq.push_back(-105);
  if (1) begin : g
    logic signed [7:0] m = -5; byte c2 = -5; int r;
    initial begin
      #1;
      case (u1.t) 8'h97: r = 1; -105.0: r = 2; default: r = 9; endcase $display("0 %0d", r);
      case ((g.m ? (12'sh97 ^ c2) : -(sq.sum()))) (g.m ? (12'sh97 ^ c2) : -(sq.sum())): r = 1; 40'hff_ffff_fffb: r = 2; default: r = 9; endcase $display("1 %0d", r);
    end
  end
endmodule
"#;
    check("wider_temp", src, &["0 2", "1 1"].map(String::from));
}

/// Each line needs one step of the reading of signs: the temporary, the wrapper, the
/// mirror's answer beside a late name, and `$`, a method and an element that stay untyped
/// there; and
/// the guess of `$bits` of a late name, which is not copied (line 10), and a bare class field
/// (line 11). Verilator 5.054 prints every line but 7 (9: a late name beside an unsigned item,
/// which is read as before).
#[test]
fn each_step_beside_a_late_name() {
    let src = r#"module ch;
  logic signed [7:0] hs = 8'h97; logic [7:0] hu = 8'h97; logic signed [7:0] os = 3; logic signed [7:0] k = -105;
  int p = 105; longint lk = -105; logic signed [7:0] zero = 0; longint m53 = -53;
  longint m98 = 98; logic [11:0] w12 = 12'h801;
endmodule
class C;
  logic signed [3:0] fn4 = -7; logic signed [7:0] v = -105;
  function int m(); int r; r = 9; case (top.u1.m98) fn4 - v: r = 1; default: ; endcase return r; endfunction
endclass
module top;
  ch u1(); C o; int r; logic signed [7:0] v = -105, h = -105; string s = "a"; byte q[$] = '{-105};
  function logic signed [7:0] f8(logic signed [7:0] a); if (a === 8'sh00) f8 = 0; else f8 = a; endfunction
  function int fz(input int a); fz = a + (-8 >>> 1); endfunction
  if (1) begin : g
    initial begin o = new; #1;
      case (f8(v)) -105: r = 1; u1.hu: r = 2; default: r = 9; endcase $display("0 %0d", r);
      case (f8(v) + (q[s.len() - 1] - q[0])) u1.hu: r = 1; 64'sh7: r = 2; default: r = 9; endcase $display("1 %0d", r);
      case (h + h) 8'shfe <<< u1.zero: r = 1; -16'sd210: r = 2; default: r = 9; endcase $display("2 %0d", r);
      case (signed'(f8(v) + u1.lk) >>> 1) 8'sh96: r = 1; 16'sh0096: r = 2; 8'h96: r = 3; 16'hff96: r = 4; u1.os: r = 5; (u1.hs + 8'sd0): r = 6; -64'sd210: r = 7; 64'sd46: r = 8; default: r = 9; endcase $display("3 %0d", r);
      case (q[$] <<< 1) u1.hu: r = 1; 46: r = 5; u1.os: r = 2; default: r = 9; endcase $display("4 %0d", r);
      case (q[0] << q.size()) u1.hu: r = 1; 46: r = 5; u1.os: r = 2; default: r = 9; endcase $display("5 %0d", r);
      case (fz(u1.k) + 8'sd0) 8'h96: r = 3; 16'hff96: r = 4; -64'sd109: r = 7; default: r = 9; endcase $display("6 %0d", r);
      case (u1.k) -u1.p: r = 2; 8'h00: r = 1; default: r = 9; endcase $display("7 %0d", r);
      case (f8(v)) -105.0: r = 1; default: r = 9; endcase $display("8 %0d", r);
      case (u1.m53) q[0] >>> 1: r = 1; default: r = 9; endcase $display("9 %0d", r);
      case ((-$bits(u1.w12)) / $bits(u1.w12)) 32'd357913940: r = 1; 32'hFFFFFFFF: r = 2; default: r = 9; endcase $display("10 %0d", r);
      $display("11 %0d", o.m());
    end
  end
endmodule
"#;
    let want = ["2", "1", "2", "9", "9", "9", "9", "2", "1", "1", "1", "1"];
    let want: Vec<String> = want
        .iter()
        .enumerate()
        .map(|(i, v)| format!("{i} {v}"))
        .collect();
    check("late_steps", src, &want);
}

/// A lowering that only reads a width is thrown away, and what it left for a later pass is
/// forgotten with it. No program sees the nodes it made; the IR must not keep one that
/// still waits for a name (a `u32::MAX` net or function).
#[test]
fn a_width_probe_leaves_no_placeholder() {
    let src = r#"module ch; logic signed [7:0] x = -5; logic [15:0] m[0:3] = '{1, 2, 3, 4}; endmodule
module top;
  function int f(input int a); f = a + 1; endfunction
  logic [31:0] r; logic [31:0] a2[0:1];
  always_comb r = 16'(f(u1.x) * u1.x + u1.m[1]);
  assign a2[0] = 16'(f(u1.m[0]) * u1.x);
  always @* a2[1] = 40'(f(u1.x) * u1.m[3]);
  ch u1();
endmodule
"#;
    let (toks, le) = hdl_lexer::lex(src);
    assert!(le.is_empty(), "{le:?}");
    let (su, pe) = hdl_parser::parse(&toks, src);
    assert!(pe.is_empty(), "{pe:?}");
    let ir = elaborate::elaborate(&su.expect("source unit"), &NoLog).expect("elaborate");
    let waiting = ir.exprs.iter().filter(|e| {
        matches!(
            e,
            sim_ir::Expr::Signal { net: u32::MAX, .. } | sim_ir::Expr::Call { func: u32::MAX, .. }
        )
    });
    assert_eq!(waiting.count(), 0);
}

struct NoLog;

impl diag::LogSink for NoLog {
    fn emit(&self, _: diag::LogEvent) {}
}

/// A real item makes the comparison real (IEEE 1800-2017 11.8.1): an integral selector is
/// evaluated by itself, at its own width and sign, and becomes real (6.12.1), and it is
/// evaluated once (the last line counts the calls). Verilator 5.054 prints every line.
#[test]
fn a_real_item_makes_the_comparison_real() {
    let src = r#"module top;
  logic signed [7:0] h = -105, qq = -105, m1 = -1; byte q[$] = '{-105, -1}; logic [7:0] u = 8'd200, ub = 8'hff; logic [3:0] n = 4'hf; int r;
  real x = -46.0, y = 210.0, z = 144.0, w = 400.0, o = 0.0, t = 16.0, a = -105.0, b = -1.0;
  function byte called(); $display("call"); return -105; endfunction
  initial begin
    case (-h - qq) x: r = 1; y: r = 2; default: r = 9; endcase $display("0 %0d", r);
    case (u + u) z: r = 1; w: r = 2; default: r = 9; endcase $display("1 %0d", r);
    case (n + 4'd1) o: r = 1; t: r = 2; default: r = 9; endcase $display("2 %0d", r);
    case (-h - q[0]) x: r = 1; y: r = 2; default: r = 9; endcase $display("3 %0d", r);
    case (u + u) z: r = 1; n: r = 3; w: r = 2; default: r = 9; endcase $display("4 %0d", r);
    case (h) 8'd5: r = 2; a: r = 1; default: r = 9; endcase $display("5 %0d", r);
    case (q[0]) 8'd5: r = 2; a: r = 1; default: r = 9; endcase $display("6 %0d", r);
    case (h) 8'd5: r = 2; -105.0: r = 1; default: r = 9; endcase $display("7 %0d", r);
    case (m1) ub: r = 2; b: r = 1; default: r = 9; endcase $display("8 %0d", r);
    case (q[1]) ub: r = 2; b: r = 1; default: r = 9; endcase $display("9 %0d", r);
    case (u + u) 16'd400: r = 2; z: r = 1; default: r = 9; endcase $display("10 %0d", r);
    case (-h - q[0]) 210: r = 2; -46: r = 1; 1.5: r = 3; default: r = 9; endcase $display("11 %0d", r);
    case (u << 1) 400.0: r = 2; 144.0: r = 1; default: r = 9; endcase $display("12 %0d", r);
    case (1'b1 ? u + u : 8'd0) 400.0: r = 2; 144.0: r = 1; default: r = 9; endcase $display("13 %0d", r);
    case (8'd1) 1.5: r = 3; '1: r = 1; default: r = 9; endcase $display("14 %0d", r);
    case (u[0] + '0 + 1'b1) 1.5: r = 3; '1: r = 1; default: r = 9; endcase $display("15 %0d", r);
    case ('1) 1.0: r = 1; 255.0: r = 2; default: r = 9; endcase $display("16 %0d", r);
    case (called()) 1.5: r = 3; 2.5: r = 2; a: r = 1; default: r = 9; endcase $display("17 %0d", r);
  end
endmodule
"#;
    let mut want: Vec<String> = (0..17).map(|i| format!("{i} 1")).collect();
    want.push("call".into());
    want.push("17 1".into());
    check("real_item", src, &want);
    // `casez`, `casex` and a string selector beside a real item stay as they were. Verilator 5.054
    // and Icarus Verilog 13.0 print 9 for lines 0 and 1, where 1 is pinned: a real item of `casez`
    // is not compared as a real, before these commits too. Neither runs line 2. Line 3 is what
    // Verilator prints (Icarus prints 9).
    let src = r#"module top;
  logic [7:0] u = 8'd200; string s = "A"; int r;
  initial begin
    casez (u) 1.5: r = 3; 8'b11??????: r = 1; default: r = 9; endcase $display("0 %0d", r);
    casex (u) 1.5: r = 3; 8'b11xxxxxx: r = 1; default: r = 9; endcase $display("1 %0d", r);
    case (s) 65.0: r = 2; "A": r = 1; default: r = 9; endcase $display("2 %0d", r);
    casex (s.len() - 8'd2) 1.5: r = 3; 16'hffff: r = 2; 32'hffffffff: r = 1; default: r = 9; endcase $display("3 %0d", r);
  end
endmodule
"#;
    let want: Vec<String> = (0..4).map(|i| format!("{i} 1")).collect();
    check("real_item_kept", src, &want);
}

/// A name that a later pass resolves can be a real: the comparison is then real (IEEE
/// 1800-2017 11.8.1), also beside an operand that is known to be unsigned. Verilator 5.054
/// and Icarus Verilog 13.0 print every line.
#[test]
fn a_late_real_beside_an_unsigned_operand() {
    let src = r#"module ch; real rn = -5.0; real r = 3.0; real avg = -1.0; endmodule
module top;
  real tr = -5.0; ch u1(); ch ua[1:0]();
  if (1) begin : gn real gr = -5.0; end
  logic signed [7:0] sv = -5; int x;
  if (1) begin : g
    initial begin #1;
      case (u1.rn) 8'd3: x = 1; -5: x = 2; default: x = 9; endcase $display("0 %0d", x);
      case (u1.rn) 8'd3: x = 1; sv: x = 2; default: x = 9; endcase $display("1 %0d", x);
      case (u1.r - 8) 8'd4: x = 1; sv: x = 2; default: x = 9; endcase $display("2 %0d", x);
      case (-u1.r - 2) 8'd4: x = 1; sv: x = 2; default: x = 9; endcase $display("3 %0d", x);
      case (u1.r * 2 - 11) 8'd0: x = 1; -5: x = 2; default: x = 9; endcase $display("4 %0d", x);
      case (gn.gr) 8'd3: x = 1; -5: x = 2; default: x = 9; endcase $display("5 %0d", x);
      case (ua[1].rn) 8'd3: x = 1; -5: x = 2; default: x = 9; endcase $display("6 %0d", x);
      case (top.ua[0].rn) 'h3: x = 1; -5: x = 2; default: x = 9; endcase $display("7 %0d", x);
      case (top.tr) 8'd3: x = 1; -5: x = 2; default: x = 9; endcase $display("8 %0d", x);
      case (gn.gr + 1) 8'd3: x = 1; sv + 1: x = 2; default: x = 9; endcase $display("9 %0d", x);
      case (u1.avg) 2'd1: x = 1; -1: x = 2; default: x = 9; endcase $display("10 %0d", x);
    end
  end
endmodule
"#;
    let want: Vec<String> = (0..11).map(|i| format!("{i} 2")).collect();
    check("late_real", src, &want);
}

/// A string of another instance in a concatenation is compared as a string, whatever the
/// labels are. Verilator 5.054 prints every line; Icarus Verilog 13.0 does not run it.
#[test]
fn a_late_string_in_a_concatenation() {
    let src = r#"module ch; string s = "abc"; endmodule
module top;
  ch u1(); int x;
  if (1) begin : g
    initial begin #1;
      case ({u1.s, "d"}) "abc": x = 1; "abcd": x = 2; default: x = 9; endcase $display("0 %0d", x);
      case ({"z", u1.s}) "zabc": x = 2; default: x = 9; endcase $display("1 %0d", x);
      case ({u1.s, u1.s}) "abcabc": x = 2; default: x = 9; endcase $display("2 %0d", x);
    end
  end
endmodule
"#;
    let want: Vec<String> = (0..3).map(|i| format!("{i} 2")).collect();
    check("late_string", src, &want);
}

/// A `casez` selector that is a reduction, beside an unsigned item and a real item: the
/// comparison is real (IEEE 1800-2017 11.8.1). Verilator 5.054 prints the line.
#[test]
fn a_real_item_of_casez_beside_an_unsigned_item() {
    let src = r#"module top;
  byte q[$] = '{8'hfb, 8'h00}; logic [7:0] uv = 8'd3; int i = -5; real r = 1.0; int x;
  initial begin
    casez (q.sum()) uv: x = 1; i: x = 2; r: x = 3; default: x = 9; endcase $display("0 %0d", x);
  end
endmodule
"#;
    check("casez_real", src, &[String::from("0 2")]);
}

/// A `case` operand or label is lowered a second time where its width or sign is known only
/// then, and an operand under a cast where its width is. A reversed part select in an arm that
/// the parameter never takes is refused for neither lowering. Verilator 5.054 prints both
/// lines.
#[test]
fn a_second_lowering_refuses_no_dead_arm() {
    let src = r#"module sub #(parameter int W = 4) (input logic [15:0] v);
  function automatic int f(input int k); return k + 1; endfunction
  function automatic logic signed [7:0] g(input logic [7:0] k); return k; endfunction
  logic [39:0] w = 0; logic [39:0] cw = 0; logic [39:0] lw = 0; logic [15:0] o; int i = 1; byte q[$] = '{8'h97, 8'h01}; logic [7:0] ub = 8'h97;
  always_comb if (W > 8) o = 16'(g(ub) + v[W-1:8]); else o = 1;
  initial begin
    #W;
    if (W > 8) begin w = 40'(f(i) + v[W-1:8]); end else w = 40'(f(i));
    if (W > 8) case (q.sum() + v[W-1:8]) 40'd3: cw = 1; -5: cw = 2; default: cw = 3; endcase else cw = 8;
    if (W > 8) case (w) v[W-1:8] + 8'd0: lw = 1; default: lw = 3; endcase else lw = 8;
    if (W > 8) case (v[W-1:8] + 8'd0) w: lw = lw + 16; default: lw = lw + 32; endcase
    $display("%0d %h %h %h %h", W, w, o, cw, lw);
  end
endmodule
module top;
  logic [15:0] v = 16'hf5a3;
  sub #(4) a(v); sub #(12) b(v);
endmodule
"#;
    let want = [
        "4 0000000002 0001 0000000008 0000000008",
        "12 0000000007 009c 0000000003 0000000023",
    ];
    check("dead_arm", src, &want.map(String::from));
}

/// A literal takes the sign of the region it stands in (IEEE 1800-2017 11.8.1): in an
/// inlined function with an unsigned operand `>>>` of a signed literal is a logical shift,
/// and the same literal stays signed in the signed function beside it. Verilator 5.054 and
/// Icarus Verilog 13.0 print every line.
#[test]
fn a_literal_takes_the_sign_of_its_region() {
    let src = r#"module top;
  function [31:0] fu(input [31:0] a); fu = (32'shfffffff8 >>> 1) + a; endfunction
  function int fs(input int a); fs = (32'shfffffff8 >>> 1) + a; endfunction
  function [31:0] fv(input [31:0] a); fv = a + (-8 >>> 1); endfunction
  function int ft(input int a); ft = a + (-8 >>> 1); endfunction
  initial begin
    #1;
    $display("0 %h", fu(1)); $display("1 %0d", fs(1)); $display("2 %h", fv(1)); $display("3 %0d", ft(1));
  end
endmodule
"#;
    let want = ["0 7ffffffd", "1 -3", "2 7ffffffd", "3 -3"];
    check("literal", src, &want.map(String::from));
}

/// A cast whose operand is lowered once more for its width says each thing once: the refusal
/// of a name that is not declared, the warning that is said once for a whole run, and the
/// wrong argument count of a child's function, which a later pass reports.
#[test]
fn a_function_beside_a_method_reports_once() {
    let src = r#"module ch; function automatic byte hb(input byte a); return a; endfunction endmodule
module top;
  ch u1(); int q[$]; int x = 5; logic signed [39:0] r;
  function int id(input int a); return a; endfunction
  function automatic logic signed [11:0] fa(input int a); return a; endfunction
  initial $display("%h", 8'(q.size() + id($bits("\q"))));
  initial $display("%h", 8'(q.size() + id(nosuch)));
  initial r = 40'(fa(x) + u1.hb(x, 3));
endmodule
"#;
    let d = std::env::temp_dir().join(format!("vita_method_type_reports_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&d)
        .output()
        .expect("run vita");
    let said = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
    for code in ["VITA-E3010", "VITA-W3059", "passes 2 argument(s)"] {
        assert_eq!(said.matches(code).count(), 1, "{code}\n{said}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A function call has a sign the walk reads and no width it can say: beside a method, in a
/// cast narrower than the other operands, the operation is as wide as the lowered call, not
/// as the cast. So it is where the return width is a parameter's, and where a block hides
/// that parameter. A call that prints is made once. Lines 3 and 10 have no method: the
/// same rule, `int` variable and function. Verilator 5.054 and Icarus Verilog 13.0 print
/// every line but 2 (x bits, where Icarus prints it).
#[test]
fn a_function_beside_a_method_has_its_width() {
    let src = r#"module top;
  parameter V = 4;
  int q[$]; int tq1 = 2; logic [7:0] ix = 8'b1x0z1010;
  function logic signed [3:0] tm4(input int a); return a; endfunction
  function logic signed [V-1:0] pm(input int a); return a; endfunction
  function automatic logic signed [V-1:0] pa(input int a); return a; endfunction
  function logic signed [3:0] say(input int a); $display("say %0d", a); return a; endfunction
  initial begin
    q.push_back(1); #1;
    $display("0 %h", 4'((q.size() - tq1) & (tm4(-2) >> 1)));
    $display("1 %h", 4'((q.size() - tq1) & (pm(-2) >> 1)));
    $display("2 %h", 4'(q.size() + (ix << 3) - tm4(0)));
    $display("3 %h", 4'((tq1 - 4) & (tm4(-2) >> 1)));
    $display("5 %h", 4'((q.size() - tq1) & (say(-2) >> 1)));
  end
  generate if (1) begin : g
    localparam V = 9;
    function logic signed [V-1:0] gm(input int a); return a; endfunction
    initial begin
      #2;
      $display("6 %h", 4'((q.size() - tq1) & (pm(-2) >> 1)));
      $display("7 %h", 4'((q.size() - tq1) & (pa(-2) >> 1)));
      $display("8 %h", 4'((q.size() - tq1) & (gm(-2) >> 1)));
      $display("9 %h %0d", 8'((q.size() - tq1) & (gm(-2) >> 1)), $bits(gm(0)));
      $display("10 %h", 4'((tq1 - 4) & (pm(-2) >> 1)));
    end
  end endgenerate
endmodule
"#;
    let want = [
        "0 f", "1 f", "2 x", "3 e", "say -2", "5 f", "6 f", "7 f", "8 f", "9 ff 9", "10 e",
    ];
    check("width", src, &want.map(String::from));
}

/// The other system functions: an unsigned one makes the operation unsigned; a real one
/// keeps its own route; a query over a dimension that is not there is an `int` x (20.7); a
/// function in an argument or beside one that draws is called as often as written.
/// Verilator 5.054 prints every line but 12 and 16 (x bits, where Icarus Verilog 13.0
/// prints them).
#[test]
fn system_functions_of_other_types() {
    let src = r#"module top;
  int hi = 32'h7fffffff, neg = -5, x, y; bit [7:0] u8 = 200; logic x1; int q[$] = '{1, 2}; longint l;
  function automatic int sf(input int a); $display("call %0d", a); return a; endfunction
  initial begin
    #1;
    $display("0 %0d", longint'($urandom_range(3, 3) + hi));
    $display("1 %0d", longint'(neg + $urandom_range(3, 3)));
    $display("2 %0d", longint'(neg + $stime));
    $display("3 %0d", longint'(neg + $time));
    $display("4 %0d", longint'(($urandom & 0) + neg));
    $display("5 %0d", longint'(($random & 0) + hi + 1));
    $display("6 %0d", longint'(hi + $onehot(u8) + 1));
    $display("7 %0d", longint'($sqrt(4.0) + hi));
    $display("8 %0d", longint'($itor(3) + hi));
    $display("9 %0d", longint'($bitstoreal($realtobits(1.0)) + hi));
    $display("10 %0d", longint'($realtime + hi));
    case ($realtobits(1.0) - 1) 64'h3fefffffffffffff: $display("11 hit"); default: $display("11 miss"); endcase
    l = ~$size(x1, 1); $display("12 %h", longint'(~$size(x1, 1)));
    $display("13 %0d", longint'(hi + $countones(sf(7))));
    $display("14 %0d", 40'(sf(-3) + $clog2(sf(9))));
    case (hi + $clog2(sf(5))) 64'sd2147483650: $display("15 hit"); default: $display("15 miss"); endcase
    $display("16 %h", 40'($size(x1, 1) | neg));
    $display("17 %0d", longint'(hi + $dimensions(x1) + 1));
  end
endmodule
"#;
    let want = [
        "0 2147483650",
        "1 4294967294",
        "2 4294967292",
        "3 4294967292",
        "4 4294967291",
        "5 2147483648",
        "6 2147483648",
        "7 2147483649",
        "8 2147483650",
        "9 2147483648",
        "10 2147483648",
        "11 hit",
        "12 0000000000000000",
        "call 7",
        "13 2147483650",
        "call -3",
        "call 9",
        "14 1",
        "call 5",
        "15 hit",
        "16 fffffffffX",
        "17 2147483648",
    ];
    check("other", src, &want.map(String::from));
}

/// The result of a class method has the declared return type (13.4.1), however the method
/// is named: from outside an object, and inside a method bare, with `this` or `super`. A
/// method that prints is called once. A real result has no integral type. Verilator 5.054
/// prints every line.
#[test]
fn a_class_method_result() {
    let src = r#"class B;
  function int ci(input int a); $display("B.ci %0d", a); return a; endfunction
  function byte cb(input int a); $display("cb %0d", a); return a; endfunction
endclass
class C extends B;
  function int ci(input int a); $display("C.ci %0d", a); return a + 1; endfunction
  function bit [7:0] cu(); return 200; endfunction
  function longint cl(); return -5; endfunction
  function bit signed [39:0] cw(); return -6; endfunction
  function real rf(); return 1.5; endfunction
  function int sum(); return 7; endfunction
  function void run();
    int hi = 32'h7fffffff; longint l;
    $display("0 %0d", longint'(hi + ci(1)));
    $display("1 %0d", longint'(hi + this.ci(1)));
    $display("2 %0d", longint'(hi + super.ci(1)));
    $display("3 %0d", longint'(hi + cb(-3)));
    $display("4 %0d", 64'(cu() + 8'd100));
    $display("5 %0d", longint'(hi + sum()));
    $display("6 %0d", longint'(rf() + hi));
    case (hi + ci(1)) 64'sd2147483649: $display("7 hit"); default: $display("7 miss"); endcase
    case (cb(-3) - 9) -64'sd12: $display("8 hit"); default: $display("8 miss"); endcase
    case (cl() + cw()) -64'sd11: $display("9 hit"); default: $display("9 miss"); endcase
    l = longint'(ci(hi) + 1); $display("10 %0d", l);
  endfunction
  function int f9(input int a); return a; endfunction
endclass
module top;
  C c; int hi = 32'h7fffffff; bit [31:0] u32 = 32'hf0000000;
  initial begin
    c = new; #1;
    c.run();
    $display("11 %0d", longint'(hi + c.ci(1)));
    $display("12 %0d", 40'(c.cb(-2) + 8'sd0));
    $display("13 %0d", longint'(u32 + c.cb(2)));
    $display("14 %0d", longint'(hi + c.cl()));
    $display("15 %0d", 64'(c.cw() * hi));
    case (c.cu() + 8'd100) 64'd300: $display("16 hit"); default: $display("16 miss"); endcase
  end
endmodule
"#;
    let want = [
        "C.ci 1",
        "0 2147483649",
        "C.ci 1",
        "1 2147483649",
        "B.ci 1",
        "2 2147483648",
        "cb -3",
        "3 2147483644",
        "4 300",
        "5 2147483654",
        "6 2147483649",
        "C.ci 1",
        "7 hit",
        "cb -3",
        "8 hit",
        "9 hit",
        "C.ci 2147483647",
        "10 -2147483647",
        "C.ci 1",
        "11 2147483649",
        "cb -2",
        "12 -2",
        "cb 2",
        "13 4026531842",
        "14 2147483642",
        "15 -12884901882",
        "16 hit",
    ];
    check("method", src, &want.map(String::from));
}

/// A class field named bare in a method has its declared type, an inherited one too; a
/// local, a formal or a loop variable of the name comes first. Verilator 5.054 prints every
/// line; Icarus Verilog 13.0 every line but 8 to 11 (bit selects of a class field).
#[test]
fn a_class_field_named_bare() {
    let src = r#"class B; int bv = -4; endclass
class C extends B;
  int v = 1; byte fb = -3; bit [7:0] fu = 200; logic signed [3:0] f4 = -2; int hi = 32'h7fffffff;
  bit [39:0] fw = 40'hff00000001;
  function void run();
    $display("0 %0d", longint'(32'sh7fffffff + v));
    $display("1 %0d", longint'(hi - bv));
    $display("2 %0d", longint'(hi + this.bv));
    $display("3 %0d", 40'(f4 + 1'b1));
    $display("4 %0d", 64'(fu + 8'd100));
    $display("5 %0d", longint'(hi + fb));
    case (32'sh7fffffff + v) 64'sd2147483648: $display("6 hit"); default: $display("6 miss"); endcase
    case (fb - 9) -64'sd12: $display("7 hit"); default: $display("7 miss"); endcase
    // a bit of a field is one unsigned bit, a range of it unsigned too
    $display("8 %0d", longint'(-fb[7]));
    $display("9 %0d", longint'(fb[7] - 12));
    $display("10 %0d", longint'(fb[7] + keep(hi) * 2));
    $display("11 %0d", longint'(fb[3:0] - 14));
  endfunction
  function int keep(input int a); $display("keep %0d", a); return a; endfunction
  function void formal(input byte v);
    $display("12 %0d", longint'(32'sh7fffffff + v));
  endfunction
  function void local_();
    bit [7:0] v; v = 250;
    $display("13 %0d", longint'(32'sh7fffffff + v));
  endfunction
  function void loop();
    longint r; r = 0;
    for (int v = 2; v < 4; v++) r += longint'(32'sh7fffffff + v);
    $display("14 %0d", r);
    // a field wider than the cast is shifted at its own width
    $display("15 %h", 8'(fw >> 32));
    // in a cast narrower than the other operand, a signed field shifted right takes the
    // width of the whole operand, so the sign bits come down
    $display("16 %h", 4'((v - 3) & (f4 >> 1)));
    $display("17 %h", 4'((v - 3) & ($signed(f4[3:0]) >> 1)));
  endfunction
endclass
module top;
  C c;
  initial begin
    c = new; #1;
    c.run(); c.formal(-9); c.local_(); c.loop();
  end
endmodule
"#;
    let want = [
        "0 2147483648",
        "1 2147483651",
        "2 2147483643",
        "3 15",
        "4 300",
        "5 2147483644",
        "6 hit",
        "7 hit",
        "8 -1",
        "9 -11",
        "keep 2147483647",
        "10 4294967295",
        "11 -1",
        "12 2147483638",
        "13 2147483897",
        "14 4294967299",
        "15 ff",
        "16 e",
        "17 e",
    ];
    check("field", src, &want.map(String::from));
}

/// A hierarchical replication count or part bound inside an operand that is lowered a first
/// time for its width: the lowering that is thrown away leaves no width and no count to be
/// decided. `u1.P` is 2 and then 1. `compare` has only a sign (6.16.8): it is printed where
/// its operands are equal, and tested against 0 where they are not. Verilator 5.054 prints
/// every line. 11.4.12.1 keeps the count of zero of `(u1.P - 1)` inside a concatenation.
#[test]
fn a_width_probe_leaves_no_count_to_decide() {
    const SHAPES: &[(&str, &str, i64, i64)] = &[
        // operand at P = 2, operand at P = 1, value at P = 2, value at P = 1
        (
            r#"s.compare({u1.P{"x"}})"#,
            r#"(s.compare({u1.P{"x"}}) > 0)"#,
            2,
            3,
        ),
        (
            r#"s.compare({{(u1.P - 1){"x"}}, "x"})"#,
            r#"(s.compare({{(u1.P - 1){"x"}}, "x"}) > 0)"#,
            2,
            3,
        ),
        (
            r#"am.exists({u1.P{"x"}})"#,
            r#"am.exists({u1.P{"x"}})"#,
            3,
            2,
        ),
        (
            r#"am.exists({{(u1.P - 1){"x"}}, "x"})"#,
            r#"am.exists({{(u1.P - 1){"x"}}, "x"})"#,
            3,
            2,
        ),
        ("bm.exists({u1.P{1'b1}})", "bm.exists({u1.P{1'b1}})", 3, 2),
        ("bm.exists(v[u1.P-1:0])", "bm.exists(v[u1.P-1:0])", 3, 2),
    ];
    for p in [2, 1] {
        let mut src = format!(
            "module ch #(parameter int P = {p})(); endmodule\n\
             module top; ch u1(); string s = \"xx\"; int am[string]; int bm[int]; int r;\n\
             logic [31:0] v = 3;\n\
             function automatic int f(input int k); return k; endfunction\n\
             initial begin am[\"xx\"] = 7; bm[3] = 1; #1;\n"
        );
        let mut want = Vec::new();
        for (two, one, at_two, at_one) in SHAPES {
            let (e, value) = if p == 2 { (two, at_two) } else { (one, at_one) };
            for ty in ["12'", "4'", "longint'"] {
                let i = want.len();
                src += &format!("r = {ty}({e} + f(2)); $display(\"{i} %0d\", r);\n");
                want.push(format!("{i} {value}"));
            }
        }
        src += "end\nendmodule\n";
        check(&format!("count_{p}"), &src, &want);
    }
}

/// The count of such an operand that is zero or negative is refused, and each cast says it
/// once, with the text of the count it is (11.4.12.1, 11.4.12.2).
#[test]
fn a_probed_count_that_is_refused_says_so_once() {
    for (p, text) in [
        (0, "a replication count of zero is only legal"),
        (-1, "this replication count is negative"),
    ] {
        let src = format!(
            "module ch #(parameter int P = {p})(); endmodule\n\
             module top; ch u1(); string s = \"xx\"; int am[string]; int bm[int]; int r;\n\
             function automatic int f(input int k); return k; endfunction\n\
             initial begin\n\
             r = 12'(s.compare({{u1.P{{\"x\"}}}}) + f(2));\n\
             r = 4'(am.exists({{u1.P{{\"x\"}}}}) + f(2));\n\
             r = longint'(bm.exists({{u1.P{{1'b1}}}}) + f(2));\n\
             end\nendmodule\n"
        );
        let d = std::env::temp_dir().join(format!(
            "vita_method_type_refused_{p}_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("t.sv"), src).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_vita"))
            .arg("t.sv")
            .current_dir(&d)
            .output()
            .expect("run vita");
        let said = String::from_utf8_lossy(&o.stdout) + String::from_utf8_lossy(&o.stderr);
        for line in 5..8 {
            let at = format!("t.sv:{line}:");
            let here: Vec<&str> = said.lines().filter(|l| l.contains(&at)).collect();
            assert_eq!(here.len(), 1, "P = {p}, line {line}\n{said}");
            assert!(here[0].contains(text), "P = {p}, line {line}\n{said}");
        }
        assert_eq!(said.matches("error[").count(), 3, "P = {p}\n{said}");
        assert_eq!(o.status.code(), Some(1), "P = {p}\n{said}");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// The body of a routine called by its package name is lowered at the first such call, which
/// can be inside an operand that is lowered for its width alone. The body is not part of
/// that lowering: its casts, part-selects and replications are the ones of any other body.
/// Verilator 5.054 prints every line.
#[test]
fn a_package_body_first_met_by_a_width_probe_keeps_its_widths() {
    let src = r#"package pk;
  localparam int W = 8;
  function automatic int pick(input int v);
    return v[W-1:0] + {W/4{2'b11}};
  endfunction
  function automatic longint g(input int a, input int b);
    return longint'(a * b + 1);
  endfunction
  function automatic int h(input byte a);
    return 16'(a + 8'sd100 + 8'sd100);
  endfunction
  function automatic longint deep(input int v);
    return 40'(low(v) + v[W-1:0]) + longint'(v * 100000);
  endfunction
  function automatic int low(input int v);
    return v[W-1:0] + {W/4{2'b11}};
  endfunction
endpackage
module ch #(parameter int P = 2)(); endmodule
module top;
  ch u1();
  string s = "xx"; int am[string]; int r; longint l;
  initial begin
    am["xx"] = 1; #1;
    l = 64'(s.compare({u1.P{"x"}}) + pk::deep(32'h135) + am.exists({u1.P{"x"}}));
    $display("0 %0d", l);
    r = 12'(pk::pick(32'h135) + 1);
    $display("1 %0d %0d", r, pk::pick(32'h135));
    l = 64'(pk::g(100000, 100000) + 1);
    $display("2 %0d %0d", l, pk::g(100000, 100000));
    r = 20'(pk::h(8'sd100) + 1);
    $display("3 %0d %0d", r, pk::h(8'sd100));
  end
endmodule
"#;
    let want = [
        "0 30900122",
        "1 69 68",
        "2 10000000002 10000000001",
        "3 301 300",
    ];
    check("package", src, &want.map(String::from));
}
