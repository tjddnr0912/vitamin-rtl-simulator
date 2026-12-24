//! A static function's comparison, reduction, logical operator or one-bit system
//! predicate, used as an operand of an arithmetic or bitwise operator, takes the
//! WIDTH OF THE ASSIGNMENT (IEEE 1800-2017 §11.6.1 / §11.8.2): the operand is
//! context-determined, so its one-bit result is extended to the return width
//! BEFORE the operator runs.
//!
//! The inline lane (a static function that reads a module variable) has no net
//! write for the engine to size the body against, so the elaborator carries the
//! declared width into the expression itself (`inline_body_ctx.rs`). That walk
//! widened a LEAF to the context but stopped at a node whose own result is
//! self-determined, so `cnt = (a == 1) + (b == 1) + (c == 1)` into `[3:0]` added at
//! one bit and extended afterwards: two true conditions summed to `0`. The same
//! mechanism gave `~(a == c)` = `1` for `ff`, `-(b < a)` = `1` for `ff`, a
//! shift of a comparison `0` for `08`, and a `case` selector, a formal bound to
//! such a sum, a body local and a generate or instance scope the same way. The
//! `automatic` spelling (frame path), the same expression outside any function,
//! and a one-bit `$onehot` / `$onehot0` / `$isunknown` predicate in a `8'(...)` size
//! cast were the other places where the context stopped.
//!
//! ORACLES: iverilog 13.0 (-g2012) and verilator 5.054 (--binary --timing). Every
//! value below was printed by BOTH unless its test says otherwise (verilator is
//! 2-state, so only iverilog is an oracle for the x rows; iverilog does not run
//! `inside` or the string/handle row, so verilator alone is the oracle there). The
//! PRE value of each row was measured on the release build before this change.

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_args(src: &str, args: &[&str]) -> String {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_isdw_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("t.sv");
    std::fs::write(&f, src).unwrap();
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_vita"));
    for a in args {
        c.arg(a);
    }
    let out = c
        .arg(f.to_str().unwrap())
        .current_dir(&d)
        .output()
        .expect("run vita");
    let so = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.contains("simulation ended"))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = std::fs::remove_dir_all(&d);
    so
}

/// The same source on all three backends; diverging is the failure.
fn agrees_across_backends(src: &str) -> String {
    let mut first: Option<String> = None;
    for be in ["native", "vm", "interp"] {
        let s = run_args(src, &["--backend", be]);
        match &first {
            None => first = Some(s),
            Some(f) => assert_eq!(f, &s, "backend {be} diverged"),
        }
    }
    first.unwrap()
}

/// The row that started it, with its `automatic` and no-function twins beside it.
/// PRE: `cnt=0 inv=0001 red=1 sh=0000  automatic cnt=2  no function=2`.
#[test]
fn counting_conditions_in_a_static_function_sums_at_the_return_width() {
    let o = agrees_across_backends(
        r#"module t;
  logic [3:0] a = 1, b = 1, c = 2;
  function logic [3:0] cnt(input logic en); cnt = (a == 1) + (b == 1) + (c == 1); endfunction
  function logic [3:0] inv(input logic en); inv = ~(a == c); endfunction
  function logic [3:0] red(input logic en); red = (|a) + (|b) + (|c); endfunction
  function logic [3:0] sh(input logic en);  sh = (a == b) << 2; endfunction
  function automatic logic [3:0] acnt(input logic en); acnt = (a == 1) + (b == 1) + (c == 1); endfunction
  logic [3:0] y;
  initial begin
    y = (a == 1) + (b == 1) + (c == 1);
    $display("cnt=%0d inv=%b red=%0d sh=%b  automatic cnt=%0d  no function=%0d", cnt(1), inv(1), red(1), sh(1), acnt(1), y);
  end
endmodule
"#,
    );
    assert_eq!(
        o,
        "cnt=2 inv=1111 red=3 sh=0100  automatic cnt=2  no function=2"
    );
}

/// Every kind of one-bit-result operand, at return widths 8, 16, 80, signed and
/// unsigned, as the operand of + - * ~ unary- << >> ?: . Both oracles agree on
/// every value; PRE printed the left value of each pair marked below.
#[test]
fn every_one_bit_operand_kind_takes_the_return_width() {
    let o = agrees_across_backends(
        r#"module t;
  logic [3:0] a = 4'd9, b = 4'd3, c = 4'd9, w = 4'd15, z = 4'd0, d = 4'd7;
  logic signed [3:0] sa = -4'sd3, sb = 4'sd2;
  function logic [7:0] e_eq(input logic en);    e_eq = (a == c) + (a == c);      endfunction
  function logic [7:0] e_ne(input logic en);    e_ne = ~(a != b);                endfunction
  function logic [7:0] e_lt(input logic en);    e_lt = -(b < a);                 endfunction
  function logic [7:0] e_slt(input logic en);   e_slt = (sa < sb) << 3;          endfunction
  function logic [7:0] e_ceq(input logic en);   e_ceq = (a === c) + (a === c);   endfunction
  function logic [7:0] e_cne(input logic en);   e_cne = (a !== c) + (b !== a) + (c !== b); endfunction
  function logic [7:0] e_wq(input logic en);    e_wq = (a ==? 4'b1x01) + (a ==? 4'b1x01); endfunction
  function logic [7:0] e_land(input logic en);  e_land = (a && b) + (a && d);    endfunction
  function logic [7:0] e_lor(input logic en);   e_lor = (z || b) + (z || d);     endfunction
  function logic [7:0] e_lnot(input logic en);  e_lnot = (!z) + (!z) + (!z);     endfunction
  function logic [7:0] e_ror(input logic en);   e_ror = (|a) + (|b);             endfunction
  function logic [7:0] e_rand(input logic en);  e_rand = (&w) + (&w);            endfunction
  function logic [7:0] e_rxor(input logic en);  e_rxor = (^d) + (^d);            endfunction
  function logic [7:0] e_rnand(input logic en); e_rnand = (~&a) + (~&a);         endfunction
  function logic [7:0] e_rnor(input logic en);  e_rnor = ~(~|z);                 endfunction
  function logic [7:0] e_rxnor(input logic en); e_rxnor = (~^a) + (~^a);         endfunction
  function logic [7:0] e_ins(input logic en);   e_ins = (a inside {9, 10}) + (a inside {9, 10}); endfunction
  function logic [7:0] e_oh(input logic en);    e_oh = $onehot(d) + $onehot(a) + $onehot(4'd4); endfunction
  function logic [7:0] e_oh0(input logic en);   e_oh0 = $onehot0(z) + $onehot0(z); endfunction
  function logic [7:0] e_iu(input logic en);    e_iu = ~$isunknown(a);           endfunction
  function logic [7:0] e_sub(input logic en);   e_sub = (z == 4'd1) - (a == c);  endfunction
  function logic [7:0] e_mul(input logic en);   e_mul = (a == c) * w * w;        endfunction
  function logic [7:0] e_shr(input logic en);   e_shr = ((a == c) + (a == c)) >> 1; endfunction
  function logic [7:0] e_mix(input logic en);   e_mix = w + (a == c);            endfunction
  function logic [7:0] e_tern(input logic en);  e_tern = (a == c) ? (a == c) + (a == c) : 8'd0; endfunction
  function logic signed [7:0] s_neg(input logic en);  s_neg = -(a == c);         endfunction
  function logic signed [7:0] s_mix(input logic en);  s_mix = sa + (a == c);     endfunction
  function logic [15:0] u16_not(input logic en);      u16_not = ~(a == c);       endfunction
  function logic [79:0] u80_not(input logic en);      u80_not = ~(a == c);       endfunction
  function logic signed [79:0] s80_neg(input logic en); s80_neg = -(a == c);     endfunction
  initial begin
    $display("eq=%0d ne=%0d lt=%0d slt=%0d ceq=%0d cne=%0d wq=%0d", e_eq(1), e_ne(1), e_lt(1), e_slt(1), e_ceq(1), e_cne(1), e_wq(1));
    $display("land=%0d lor=%0d lnot=%0d ror=%0d rand=%0d rxor=%0d rnand=%0d rnor=%0d rxnor=%0d", e_land(1), e_lor(1), e_lnot(1), e_ror(1), e_rand(1), e_rxor(1), e_rnand(1), e_rnor(1), e_rxnor(1));
    $display("ins=%0d oh=%0d oh0=%0d iu=%0d", e_ins(1), e_oh(1), e_oh0(1), e_iu(1));
    $display("sub=%0d mul=%0d shr=%0d mix=%0d tern=%0d", e_sub(1), e_mul(1), e_shr(1), e_mix(1), e_tern(1));
    $display("s_neg=%0d s_mix=%0d u16_not=%0d u80_not=%h s80_neg=%0d", s_neg(1), s_mix(1), u16_not(1), u80_not(1), s80_neg(1));
  end
endmodule
"#,
    );
    let l: Vec<&str> = o.lines().collect();
    // PRE: eq=0 ne=0 lt=1 slt=0 ceq=0 cne=0 wq=0
    assert_eq!(l[0], "eq=2 ne=254 lt=255 slt=8 ceq=2 cne=2 wq=2");
    // PRE: land=0 lor=0 lnot=1 ror=0 rand=0 rxor=0 rnand=0 rnor=0 rxnor=0
    assert_eq!(
        l[1],
        "land=2 lor=2 lnot=3 ror=2 rand=2 rxor=2 rnand=2 rnor=254 rxnor=2"
    );
    // PRE: ins=0 oh=1 oh0=0 iu=1 ; `inside` is verilator-only
    assert_eq!(l[2], "ins=2 oh=1 oh0=2 iu=255");
    // PRE: sub=1 mul=225 shr=0 mix=16 tern=2 (mul, mix and tern were right)
    assert_eq!(l[3], "sub=255 mul=225 shr=1 mix=16 tern=2");
    // PRE: s_neg=1 s_mix=14 u16_not=0 u80_not=0000..0 s80_neg=1
    assert_eq!(
        l[4],
        "s_neg=-1 s_mix=14 u16_not=65534 u80_not=fffffffffffffffffffe s80_neg=-1"
    );
}

/// What must NOT widen: a comparison operand, a concatenation operand, a shift
/// amount, a ternary condition and a reduction operand are self-determined
/// (Table 11-21) and keep one bit; these cells were right before and stay. The
/// x cells (iverilog only) are the width-of-the-assignment rule on 4-state
/// values: PRE printed `0000000x`, `00000000`, `00000001` for the first, second
/// and fifth.
#[test]
fn self_determined_positions_stay_one_bit_and_x_fills_the_width() {
    let o = agrees_across_backends(
        r#"// controls: positions that stay self-determined, and 4-state values
module t;
  logic [3:0] a = 4'd9, c = 4'd9, w = 4'd15, x4 = 4'b10x1;
  function logic [7:0] k_cmp(input logic en);   k_cmp = ((a == c) + (a == c)) == 2;        endfunction
  function logic [7:0] k_cat(input logic en);   k_cat = {(a == c) + (a == c)};             endfunction
  function logic [7:0] k_amt(input logic en);   k_amt = w << ((a == c) + (a == c));         endfunction
  function logic [7:0] k_cnd(input logic en);   k_cnd = ((a == c) + (a == c)) ? 8'd1 : 8'd2; endfunction
  function logic [7:0] k_sc(input logic en);    k_sc = 8'((a == c) + (a == c));             endfunction
  function logic [7:0] k_red(input logic en);   k_red = |((a == c) + (a == c));             endfunction
  function logic [7:0] x_eq(input logic en);    x_eq = (x4 == 4'd9) + (a == c);             endfunction
  function logic [7:0] x_and(input logic en);   x_and = (x4 && a) + (a == c);               endfunction
  function logic [7:0] x_cne(input logic en);   x_cne = (x4 !== a) + (x4 === x4);           endfunction
  function logic [7:0] x_rxor(input logic en);  x_rxor = (^x4) + 8'd1;                      endfunction
  function logic [7:0] x_not(input logic en);   x_not = ~(x4 == 4'd1);                      endfunction
  function logic [7:0] x_neg(input logic en);   x_neg = -(x4 == 4'd1);                      endfunction
  initial $display("cmp=%0d cat=%0d amt=%0d cnd=%0d sc=%0d red=%0d | x_eq=%b x_and=%b x_cne=%b x_rxor=%b x_not=%b x_neg=%b",
    k_cmp(1), k_cat(1), k_amt(1), k_cnd(1), k_sc(1), k_red(1), x_eq(1), x_and(1), x_cne(1), x_rxor(1), x_not(1), x_neg(1));
endmodule
"#,
    );
    assert_eq!(
        o,
        "cmp=1 cat=0 amt=15 cnd=2 sc=2 red=0 | x_eq=xxxxxxxx x_and=00000010 x_cne=00000010 x_rxor=xxxxxxxx x_not=11111111 x_neg=00000000"
    );
}

/// The other places the same walk is entered: a formal bound to a sum of
/// comparisons, a body local, a nested call, a ternary arm, a `case` selector, a
/// parameterised instance, a generate block, a continuous assignment and an
/// `always_comb`. PRE: `form=0 loc=1 nested=1 tern=0 nestc=0 plain=2 case=0
/// sub8=0 sub16=0 gen=0 wc=0 ac=0`.
#[test]
fn the_other_inline_hosts_take_the_same_width() {
    let o = agrees_across_backends(
        r#"// the other inline hosts: a formal bound to a cmp sum, a body local, a nested call, a ternary, a case selector, an instance, a generate block, always_comb, continuous assign
module sub #(parameter int W = 8) ();
  logic [3:0] sa = 4'd9;
  function logic [W-1:0] sf(input logic en); sf = (sa == 4'd9) + (sa == 4'd9); endfunction
  logic [W-1:0] sr; initial sr = sf(1'b1);
endmodule
module t;
  logic [3:0] a = 4'd9, b = 4'd9;
  logic [7:0] y1, ac; logic [3:0] cs;
  function logic [7:0] id8(input logic [7:0] p); id8 = p; endfunction
  function logic [7:0] fform(input logic en); fform = id8((a == b) + (a == b)); endfunction
  function logic [7:0] floc(input logic en); logic [7:0] t; t = (a == b) + (a == b) + (a == b); floc = t; endfunction
  function logic [7:0] fcnt2(input logic en); fcnt2 = (a == b) + (a == b); endfunction
  function logic [7:0] fnested(input logic en); fnested = fcnt2(en) + (a == b); endfunction
  function logic [7:0] ftern(input logic en); ftern = (a == b) ? (a == b) + (a == b) : (a == b); endfunction
  function logic [7:0] fnestc(input logic en); fnestc = ((a == b) + (a == b)) * ((a == b) + (a == b) + (a == b)); endfunction
  wire [7:0] wc = fcnt2(1'b1);
  always_comb ac = fcnt2(1'b1);
  sub #(8) u8 ();
  sub #(16) u16 ();
  generate if (1) begin : g
    logic [3:0] ga = 4'd9;
    function logic [7:0] gf(input logic en); gf = (ga == 4'd9) + (ga == 4'd9); endfunction
    logic [7:0] gr; initial gr = gf(1'b1);
  end endgenerate
  initial begin
    #1;
    y1 = (a == b) + (a == b);
    case ((a == b) + (a == b)) 8'd2: cs = 1; default: cs = 0; endcase
    $display("form=%0d loc=%0d nested=%0d tern=%0d nestc=%0d plain=%0d case=%0d sub8=%0d sub16=%0d gen=%0d wc=%0d ac=%0d",
      fform(1), floc(1), fnested(1), ftern(1), fnestc(1), y1, cs, u8.sr, u16.sr, g.gr, wc, ac);
  end
endmodule
"#,
    );
    assert_eq!(
        o,
        "form=2 loc=3 nested=3 tern=2 nestc=6 plain=2 case=1 sub8=2 sub16=2 gen=2 wc=2 ac=2"
    );
}

/// Neighbours: a real operand inside a comparison, a 2-state local, a narrower
/// and a wider integral local, a real return and a real addend. PRE:
/// `real=1 rmix=0 bit=1 int=0 sint=1 rtgt=1.5 ru=0 auto=3 stat=1`.
#[test]
fn real_and_two_state_neighbours() {
    let o = agrees_across_backends(
        r#"// neighbours: real operands inside comparisons, string and handle compares, 2-state locals, a real target, tasks
module t;
  real r = 1.5;
  logic [3:0] a = 4'd9, c = 4'd9;
  function logic [7:0] n_real(input logic en);  n_real = (r > 1.0) + (r < 2.0) + (r == 1.5); endfunction
  function logic [7:0] n_rmix(input logic en);  n_rmix = (r > 1.0) + (a == c);                endfunction
  function logic [7:0] n_bit(input logic en);   bit [7:0] t; t = (a == c) + (a == c) + (a == c); n_bit = t; endfunction
  function logic [7:0] n_int(input logic en);   int t; t = (a == c) + (a == c); n_int = t;       endfunction
  function logic [7:0] n_sint(input logic en);  shortint t; t = -(a == c); n_sint = t;           endfunction
  function real n_rtgt(input logic en);         n_rtgt = (a == c) + (a == c) + r;                endfunction
  function logic [7:0] n_ru(input logic en);    n_ru = (a == c) + (a == c) + 0.4;                endfunction
  function automatic logic [7:0] n_auto(input logic en); n_auto = (a == c) + (a == c) + (a == c); endfunction
  function logic [7:0] n_stat(input logic en);  n_stat = (a == c) + (a == c) + (a == c);          endfunction
  initial begin
    $display("real=%0d rmix=%0d bit=%0d int=%0d sint=%0d rtgt=%0.1f ru=%0d auto=%0d stat=%0d", n_real(1), n_rmix(1), n_bit(1), n_int(1), n_sint(1), n_rtgt(1), n_ru(1), n_auto(1), n_stat(1));
  end
endmodule
"#,
    );
    assert_eq!(
        o,
        "real=3 rmix=2 bit=3 int=2 sint=255 rtgt=1.5 ru=0 auto=3 stat=3"
    );
}

/// A string compare and a handle compare have no bit width of their own and are
/// one-bit results too (verilator is the only oracle: iverilog's code generator
/// refuses both inside a function). PRE: `str=1 hnd=1`.
#[test]
fn string_and_handle_compares_take_the_return_width() {
    let o = agrees_across_backends(
        r#"module t;
  string s1 = "ab", s2 = "ab";
  class K; endclass
  K h1, h2;
  function logic [7:0] n_str(input logic en);   n_str = (s1 == s2) + (s1 == s2) + (s1 != "zz"); endfunction
  function logic [7:0] n_hnd(input logic en);   n_hnd = (h1 == h2) + (h1 == h2) + (h1 != null); endfunction
  initial begin
    h1 = new; h2 = h1;
    $display("str=%0d hnd=%0d", n_str(1), n_hnd(1));
  end
endmodule
"#,
    );
    assert_eq!(o, "str=3 hnd=3");
}

/// The `8'(...)` size cast over the one-bit predicates, in a process and in a
/// static function. PRE: `1 0 1 | 1 0 1` (the sign walk declined the whole
/// region at a `$isunknown` / `$onehot` / `$onehot0`, so the cast operand was
/// computed at one bit).
#[test]
fn size_cast_over_one_bit_predicates_takes_the_cast_width() {
    let o = agrees_across_backends(
        r#"module t;
  logic [3:0] d = 4'd7, w = 4'd15, z = 4'd0;
  logic [15:0] y1, y2, y3;
  function logic [15:0] k1(input logic en); k1 = 8'($isunknown(d) - w); endfunction
  function logic [15:0] k2(input logic en); k2 = 8'(~$onehot0(z)); endfunction
  function logic [15:0] k3(input logic en); k3 = 8'($onehot(d) + $onehot(d) + $onehot(4'd4)); endfunction
  initial begin
    y1 = 8'($isunknown(d) - w); y2 = 8'(~$onehot0(z)); y3 = 8'($onehot(d) + $onehot(d) + $onehot(4'd4));
    $display("%0d %0d %0d | %0d %0d %0d", y1, y2, y3, k1(1), k2(1), k3(1));
  end
endmodule
"#,
    );
    assert_eq!(o, "241 254 1 | 241 254 1");
}

/// A function that writes a SELECT of its return variable merges each select
/// into a running value; the written part is its own assignment width. PRE:
/// `fs=0 fs2=4`.
#[test]
fn a_select_write_of_the_return_variable_takes_the_select_width() {
    let o = agrees_across_backends(
        r#"module t;
  function logic [7:0] fs(input logic [3:0] p); fs[3:0] = (p == 1) + (p == 1); fs[7:4] = 4'd0; endfunction
  function logic [7:0] fs2(input logic [3:0] p); fs2 = 8'd0; fs2[5:2] = (p == 1) + (p == 1) + (p == 1); endfunction
  logic [3:0] q = 1;
  initial $display("fs=%0d fs2=%0d", fs(q), fs2(q));
endmodule
"#,
    );
    assert_eq!(o, "fs=2 fs2=12");
}

/// An `inside` element with don't-care bits is a comparison of its own kind (`==?`, 11.4.13), and its one-bit result
/// takes the return width too. verilator is the only oracle (iverilog refuses `inside`).
#[test]
fn an_inside_with_dont_care_bits_takes_the_return_width() {
    let o = agrees_across_backends(
        r#"module t;
  logic [3:0] a = 4'd9; logic [1:0] n = 2'd1;
  function logic [7:0] w1(input logic en); w1 = (a inside {4'b1?01}) + (a inside {4'b1?01}); endfunction
  function logic [7:0] w2(input logic en); w2 = ~(a inside {4'b0??1}); endfunction
  function logic [7:0] w3(input logic en); w3 = (a inside {4'b1??1, 4'd3}) + (a inside {4'd2, 4'b1???}) + (n inside {2'b?1}); endfunction
  initial begin #1 $display("%0d %0d %0d", w1(1), w2(1), w3(1)); end
endmodule
"#,
    );
    assert_eq!(o, "2 255 3");
}

/// A cast narrower than its operand computes the operand at its own width (11.6.1), and one x bit of a wide addend makes
/// the whole sum x (11.4.3), the low bits that the cast keeps too. The one-bit predicate beside it does not hide that
/// width. iverilog is the only oracle (verilator is two-state).
#[test]
fn a_narrow_cast_of_a_wide_sum_with_a_predicate_sees_every_bit() {
    let o = agrees_across_backends(
        r#"module t;
  logic [3:0] a = 4'd8; logic [7:0] x8 = 8'b1x000001; logic [3:0] y1, y2, y4;
  function logic [3:0] k(input logic en); k = 2'(x8 + $onehot(a)); endfunction
  initial begin #1
    y1 = 2'(x8 + $onehot(a)); y2 = 2'(x8 - $onehot0(a)); y4 = 2'(x8 & $onehot(a));
    $display("%b %b %b %b", y1, y2, y4, k(1));
  end
endmodule
"#,
    );
    assert_eq!(o, "00xx 00xx 0001 00xx");
}
