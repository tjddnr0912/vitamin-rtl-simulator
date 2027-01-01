//! The result of `exists()` of an associative array is an `int`: 32 bits, signed.
//!
//! IEEE 1800-2017 7.9.3: `function int exists( input index );`. A result of one unsigned
//! bit is right only where its value alone counts (`if`, `==`, an assignment); every use
//! that takes the operand's own size or sign was wrong: a sum of two hits was 0, a
//! `repeat` over that sum never ran, `%h` printed one digit, `-m.exists(k)` was 1.
//!
//! Expected lines: Verilator 5.054 (`--binary --timing --assert`), which prints each of
//! them; Icarus Verilog 13.0 has no associative arrays. `true` in a row = a program whose
//! `exists()` is one unsigned bit everywhere prints another line there; `false` = a use that
//! was right with one bit and must stay right.
//!
//! Three places read the type, and the rows hold two of them: with one bit in the engine's
//! width table (`sim_ir::selfwidth`) 30 rows fail, with one bit in elaborate's two lists
//! (`method_type.rs`, `value_shape.rs`) 5 rows fail (`bits` and the casts of a sum). The value
//! that `eval_sysfunc` builds fails none: its caller sizes it by the engine's table.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn dir() -> std::path::PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_exists_int_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn vita(d: &std::path::Path, args: &[&str]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(args)
        .current_dir(d)
        .output()
        .expect("run vita");
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{args:?}\n{out}\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
    out
}

/// (name, statement, printed line, is it wrong with one unsigned bit)
type Use = (&'static str, &'static str, &'static str, bool);

/// `@a` and `@b` are keys that are present, `@c` and `@z` are not.
const USES: &[Use] = &[
    (
        "add",
        r#"$display("add %0d", m.exists(@a) + m.exists(@b));"#,
        "2",
        true,
    ),
    (
        "addv",
        r#"n = m.exists(@a) + m.exists(@b) + m.exists(@c); $display("addv %0d", n);"#,
        "2",
        false,
    ),
    (
        "hex",
        r#"$display("hex %h", m.exists(@a));"#,
        "00000001",
        true,
    ),
    (
        "dec",
        r#"$display("dec %d|", m.exists(@a));"#,
        "          1|",
        true,
    ),
    (
        "bin",
        r#"$display("bin %b", m.exists(@z));"#,
        "00000000000000000000000000000000",
        true,
    ),
    (
        "bits",
        r#"$display("bits %0d", $bits(m.exists(@a)));"#,
        "32",
        true,
    ),
    (
        "cat",
        r#"w = {m.exists(@a), 8'h5}; $display("cat %h", w);"#,
        "0000000000000105",
        false,
    ),
    (
        "rep",
        r#"w = {2{m.exists(@a)}}; $display("rep %h", w);"#,
        "0000000100000001",
        true,
    ),
    ("inv", r#"$display("inv %0d", ~m.exists(@a));"#, "-2", true),
    ("neg", r#"$display("neg %0d", -m.exists(@a));"#, "-1", true),
    (
        "negv",
        r#"n = -m.exists(@a); $display("negv %0d", n);"#,
        "-1",
        false,
    ),
    ("not", r#"$display("not %0d", !m.exists(@a));"#, "0", false),
    (
        "eq",
        r#"if (m.exists(@a) == 1) $display("eq yes"); else $display("eq no");"#,
        "yes",
        false,
    ),
    (
        "sub",
        r#"$display("sub %0d", m.exists(@z) - 1);"#,
        "-1",
        true,
    ),
    (
        "subself",
        r#"$display("subself %0d", m.exists(@z) - m.exists(@a));"#,
        "-1",
        true,
    ),
    (
        "shift",
        r#"$display("shift %0d", m.exists(@a) << 3);"#,
        "8",
        true,
    ),
    (
        "ushr",
        r#"$display("ushr %0d", (0 - m.exists(@a)) >>> 1);"#,
        "-1",
        true,
    ),
    (
        "case",
        r#"case (m.exists(@a) - 8) -7: $display("case hit"); default: $display("case miss"); endcase"#,
        "hit",
        false,
    ),
    (
        "tern",
        r#"$display("tern %0d", c ? m.exists(@a) : 7);"#,
        "1",
        false,
    ),
    (
        "ternself",
        r#"$display("ternself %0d", c ? m.exists(@a) : m.exists(@b));"#,
        "1",
        false,
    ),
    (
        "lt",
        r#"$display("lt %0d", m.exists(@z) - m.exists(@a) < 0);"#,
        "1",
        true,
    ),
    (
        "ucmp",
        r#"$display("ucmp %0d", m.exists(@z) - 1 < 1'sd0);"#,
        "1",
        true,
    ),
    (
        "fmt",
        r#"s = $sformatf("%h:%b", m.exists(@a), m.exists(@b)); $display("fmt %s", s);"#,
        "00000001:00000000000000000000000000000001",
        true,
    ),
    ("red", r#"$display("red %0d", ^m.exists(@a));"#, "1", false),
    (
        "signed",
        r#"$display("signed %0d", $signed(m.exists(@a)));"#,
        "1",
        true,
    ),
    (
        "idx",
        r#"arr[m.exists(@a) + m.exists(@b)] = 9; $display("idx %0d %0d %0d", arr[0], arr[1], arr[2]);"#,
        "0 0 9",
        true,
    ),
    (
        "rept",
        r#"n = 0; repeat (m.exists(@a) + m.exists(@b)) n++; $display("rept %0d", n);"#,
        "2",
        true,
    ),
    (
        "arg",
        r#"$display("arg %0d", f(m.exists(@a) + m.exists(@b)));"#,
        "20",
        false,
    ),
    (
        "push",
        r#"q.push_back(m.exists(@a)); $display("push %0d", q[0]);"#,
        "1",
        false,
    ),
    (
        "real",
        r#"r = m.exists(@a) / 2.0; $display("real %0.2f", r);"#,
        "0.50",
        false,
    ),
    (
        "div",
        r#"$display("div %0d", (m.exists(@a) + m.exists(@b)) / 2);"#,
        "1",
        false,
    ),
    (
        "cnt",
        r#"n = 0; foreach (k[i]) n += m.exists(k[i]); $display("cnt %0d", n);"#,
        "2",
        false,
    ),
    (
        "num",
        r#"$display("num %h %h", m.num(), m.size());"#,
        "00000002 00000002",
        false,
    ),
    (
        "sel",
        r#"$display("sel %0d", m.exists(@a) ? 10 : 20);"#,
        "10",
        false,
    ),
    (
        "and",
        r#"$display("and %0d", m.exists(@a) && m.exists(@z));"#,
        "0",
        false,
    ),
    (
        "band",
        r#"$display("band %0d", m.exists(@a) & 3);"#,
        "1",
        false,
    ),
    // wider than 32 bits: the sign of the operand decides the upper half
    (
        "cast64",
        r#"w = 64'(m.exists(@z) - m.exists(@a)); $display("cast64 %h", w);"#,
        "ffffffffffffffff",
        true,
    ),
    (
        "castl",
        r#"l = longint'(-m.exists(@a)); $display("castl %0d", l);"#,
        "-1",
        true,
    ),
    (
        "casts",
        r#"$display("casts %0d", shortint'(-m.exists(@a)));"#,
        "-1",
        true,
    ),
    (
        "casew",
        r#"case (-m.exists(@a)) -64'sd1: $display("casew hit"); default: $display("casew miss"); endcase"#,
        "hit",
        true,
    ),
    (
        "uns",
        r#"$display("uns %0d", $unsigned(-m.exists(@a)));"#,
        "4294967295",
        true,
    ),
    (
        "part",
        r#"$display("part %0d", b[m.exists(@a) + m.exists(@b) +: 4]);"#,
        "4",
        true,
    ),
    (
        "ones",
        r#"$display("ones %0d", $countones(m.exists(@a) + m.exists(@b)));"#,
        "1",
        true,
    ),
    (
        "pow",
        r#"$display("pow %0d", m.exists(@a) ** 2 + m.exists(@b));"#,
        "2",
        true,
    ),
    (
        "itor",
        r#"r = $itor(m.exists(@a) + m.exists(@b)); $display("itor %0.1f", r);"#,
        "2.0",
        true,
    ),
    (
        "sumcast",
        r#"$display("sumcast %0d", longint'(hi + m.exists(@a)));"#,
        "2147483648",
        false,
    ),
    (
        "sumfirst",
        r#"$display("sumfirst %0d", longint'(m.exists(@b) + hi));"#,
        "2147483648",
        false,
    ),
    (
        "below",
        r#"$display("below %0d", longint'(lo - m.exists(@a)));"#,
        "-2147483649",
        true,
    ),
    (
        "sum64",
        r#"$display("sum64 %h", 64'(hi + m.exists(@a)));"#,
        "0000000080000000",
        false,
    ),
    (
        "sum40",
        r#"$display("sum40 %h", 40'(hi + m.exists(@z)));"#,
        "007fffffff",
        false,
    ),
    (
        "sum8",
        r#"$display("sum8 %h", 8'(hi + m.exists(@a)));"#,
        "00",
        false,
    ),
    (
        "casel",
        r#"case (hi + m.exists(@a)) 64'sd2147483648: $display("casel hit"); default: $display("casel miss"); endcase"#,
        "hit",
        false,
    ),
    (
        "casei",
        r#"case (64'sd2147483648) hi + m.exists(@a): $display("casei hit"); default: $display("casei miss"); endcase"#,
        "hit",
        false,
    ),
    (
        "caseb",
        r#"case (lo - m.exists(@a)) -64'sd2147483649: $display("caseb hit"); default: $display("caseb miss"); endcase"#,
        "hit",
        true,
    ),
];

fn program(string_key: bool) -> String {
    let (decl, init, keys) = if string_key {
        (
            r#"int m[string]; string k[3] = '{"a", "zz", "b"};"#,
            r#"m["a"] = 1; m["b"] = 2;"#,
            [r#""a""#, r#""b""#, r#""c""#, r#""zz""#],
        )
    } else {
        (
            "int m[int]; int k[3] = '{1, 9, 2};",
            "m[1] = 1; m[2] = 2;",
            ["1", "2", "3", "9"],
        )
    };
    let mut body = String::new();
    for (_, stmt, _, _) in USES {
        let mut s = stmt.to_string();
        for (mark, key) in ["@a", "@b", "@c", "@z"].iter().zip(keys) {
            s = s.replace(mark, key);
        }
        body.push_str(&format!("    {s}\n"));
    }
    format!(
        "module top;\n  {decl}\n  int n; int hi = 32'h7fffffff, lo = 32'h80000000; int arr[4]; int q[$]; logic [63:0] w; longint l;\n  \
         logic [7:0] b = 8'h12; string s; real r; bit c = 1;\n  \
         function automatic int f(int z); return z * 10; endfunction\n  \
         initial begin\n    {init}\n{body}  end\nendmodule\n"
    )
}

/// Every wrong line at once, so one run shows which uses a change broke.
fn check(out: &str, how: &str) {
    let lines: Vec<&str> = out.lines().collect();
    let mut bad = Vec::new();
    for (name, _, want, one_bit_is_wrong) in USES {
        let got = lines
            .iter()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(' '));
        if got != Some(want) {
            bad.push(format!(
                "{name}: {got:?}, not {want:?} (listed {one_bit_is_wrong})"
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{how}: {} wrong\n{}",
        bad.len(),
        bad.join("\n")
    );
}

fn every_way(string_key: bool) {
    let d = dir();
    std::fs::write(d.join("t.sv"), program(string_key)).unwrap();
    for backend in ["native", "interp", "vm"] {
        check(&vita(&d, &["--backend", backend, "t.sv"]), backend);
    }
    vita(&d, &["vcmp", "-o", "t.vu", "t.sv"]);
    vita(&d, &["velab", "-o", "t.velab", "t.vu"]);
    check(&vita(&d, &["vrun", "t.velab"]), "vcmp, velab, vrun");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn string_key() {
    every_way(true);
}

#[test]
fn int_key() {
    every_way(false);
}

/// Beside an operand whose type is not known when the `case` is lowered (a child's net read
/// in a generate block), the case is read from the signs of the lowered nodes, and the
/// `exists()` of the selector is signed there. Verilator 5.054 prints 9 for `g1` and `g2`,
/// where an unsigned item makes the whole case unsigned; 1 is pinned until a late name has a
/// type.
#[test]
fn a_case_beside_a_late_name() {
    let src = r#"module ch; logic signed [11:0] h0 = 12'shfff; int s = -5; endmodule
module top;
  ch u1(); int r, t = 32'she9e0f71d, tv4 = 1; int unsigned c0[int]; longint ls; logic [39:0] lu;
  initial c0[1] = 3;
  if (1) begin : g
    initial begin
      #1;
      ls = (12'sh800 ^ tv4) ^ (-1 - t); lu = 5;
      case ((12'sh800 ^ c0.exists(1)) ^ (u1.h0 - t)) ls: r = 1; lu: r = 2; 6: r = 3; default: r = 9; endcase $display("g1 %0d", r);
      case ((12'sh800 ^ c0.exists(1)) ^ (u1.h0 - t)) ls: r = 1; lu: r = 2; default: r = 9; endcase $display("g2 %0d", r);
      case (c0.exists(9) - u1.s) 64'h00000000_00000005: r = 1; 64'hffffffff_00000005: r = 2; default: r = 9; endcase $display("g3 %0d", r);
    end
  end
endmodule
"#;
    let d = dir();
    std::fs::write(d.join("t.sv"), src).unwrap();
    for backend in ["native", "interp", "vm"] {
        let out = vita(&d, &["--backend", backend, "t.sv"]);
        let got: Vec<&str> = out.lines().filter(|l| l.starts_with('g')).collect();
        assert_eq!(got, ["g1 1", "g2 1", "g3 2"], "{backend}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
