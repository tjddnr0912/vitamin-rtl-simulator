//! IEEE 1800-2017 20.9: `$countbits` returns an `int`, as `$countones` does. vita lowers it to a
//! sum of one term per bit; the terms were UNSIGNED 32-bit constants, so the count made every
//! expression around it unsigned: `$countbits(v, 1'b1) - 9 < 0` was never true. It also had no
//! constant value, while both simulators run it in a parameter and in a generate condition.
//!
//! ORACLES: Icarus Verilog 13.0 (-g2012) and Verilator 5.054 (--binary); every value below is
//! the same in both, with two exceptions: the count of x and z bits is Icarus's (Verilator is
//! 2-state), and the zeros of `E` are Verilator's 31 (Icarus answers 32; `8'h3 + 1` has the 32
//! bits of its unsized operand, 11.6.1).

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run(src: &str) -> (String, Option<i32>) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_cbint_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("t.sv");
    std::fs::write(&f, src).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(f.to_str().unwrap())
        .current_dir(&d)
        .output()
        .expect("run vita");
    let mut text = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.contains("simulation ended"))
        .flat_map(|l| [l, "\n"])
        .collect::<String>();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&d);
    (text, out.status.code())
}

fn lines(src: &str) -> Vec<String> {
    let (text, code) = run(src);
    assert_eq!(code, Some(0), "{text}");
    text.lines()
        .filter(|l| !l.contains("W-PP-TIMESCALE-DEFAULT") && !l.starts_with("errors="))
        .map(str::to_string)
        .collect()
}

#[test]
fn an_expression_over_the_count_is_signed() {
    // 4 ones in 8 bits, 17 zeros in 33 bits, 75 x-or-z bits in 100 bits.
    let out = lines(
        "module t;\n\
         logic [7:0] v = 8'h0f; logic [32:0] w = 33'h0_aaaa_aaaa; logic [99:0] z = {25{4'b1zx0}};\n\
         int a; longint l; byte s8 = -100;\n\
         initial begin #1;\n\
           a = $countbits(v, 1'b1) - 9; $display(\"%0d\", a);\n\
           if ($countbits(v, 1'b1) - 9 < 0) $display(\"neg\"); else $display(\"pos\");\n\
           l = $countbits(w, 1'b0) - 20; $display(\"%0d %0d\", l, $countbits(z, 1'bx, 1'bz) - 100);\n\
           $display(\"%0d %0d %0d\", ($countbits(v, 1'b1) - 9) / 2, ($countbits(v, 1'b1) - 9) % 3,\n\
                    ($countbits(v, 1'b1) - 9) >>> 1);\n\
           $display(\"%0d %0d %0d\", -$countbits(v, 1'b1), $countbits(v, 1'b1) + s8,\n\
                    $countbits(v, 1'b1) > -1);\n\
           $display(\"[%d]\", $countbits(v, 1'b1));\n\
         end endmodule\n",
    );
    assert_eq!(
        out,
        [
            "-5",
            "neg",
            "-3 -50",
            "-2 -2 -3",
            "-4 -96 1",
            "[          4]"
        ]
    );
}

#[test]
fn an_unsigned_operand_still_makes_the_expression_unsigned() {
    // 11.8.1: one unsigned operand, and the count is extended and compared as unsigned.
    let out = lines(
        "module t;\n\
         logic [7:0] v = 8'h0f; logic [7:0] u = 8'd200;\n\
         initial begin #1;\n\
           $display(\"%0d %0d %0d\", $countbits(v, 1'b1) - 32'd9, $countbits(v, 1'b1) - u,\n\
                    $countbits(v, 1'b1) - 9 < 8'd0);\n\
         end endmodule\n",
    );
    assert_eq!(out, ["4294967291 4294967100 0"]);
}

#[test]
fn casts_cases_and_function_bodies_see_a_signed_32_bit_count() {
    // Each line reads the type of the call from the text, before it is lowered.
    let out = lines(
        "module sub; logic signed [7:0] sg = -8'sd5; endmodule\n\
         module top; sub u();\n\
         logic [7:0] v = 8'h0f; longint l; logic [31:0] g = 32'hFFFF_FFFF;\n\
         int n = -7; bit [63:0] u64; logic signed [31:0] gs = 32'h7FFF_FFFF;\n\
         function automatic [63:0] fb(input [31:0] x); fb = g * x + $countbits(x, 1'b1); endfunction\n\
         initial begin #1;\n\
           l = longint'($countbits(v, 1'b1) - 12); $display(\"%0d\", l);\n\
           $display(\"%0d %0d\", 40'($countbits(v, 1'b1) - 12), $bits($countbits(v, 1'b1)));\n\
           case ($countbits(v, 1'b1) - 12) -64'sd8: $display(\"hit\"); default: $display(\"miss\"); endcase\n\
           u64 = $countbits(v, 1'b1) * n;\n\
           case ($countbits(v, 1'b1) * n) u64: $display(\"hit\"); default: $display(\"miss\"); endcase\n\
           case (u.sg) $countbits(v, 1'b1) - 9: $display(\"hit\"); 8'd77: $display(\"77\");\n\
             default: $display(\"miss\"); endcase\n\
           $display(\"%h\", fb(32'hFFFF_FFFF));\n\
           l = longint'($countbits(v, 1'b1) * gs); $display(\"%0d\", l);\n\
           $display(\"%0d\", 40'(($countbits(v, 1'b1) - 9) >> 1));\n\
           case ($countbits(v, 1'b1) - 9 + u.sg) -10: $display(\"-10\"); 8'd246: $display(\"246\");\n\
             default: $display(\"miss\"); endcase\n\
         end endmodule\n",
    );
    assert_eq!(
        out,
        [
            "-8",
            "-8 32",
            "hit",
            "miss",
            "miss",
            "fffffffe00000021",
            "8589934588",
            "549755813885",
            "246"
        ]
    );
}

#[test]
fn the_count_is_a_constant_in_a_parameter_and_in_a_generate_condition() {
    // The zeros count follows the operand's own width: 4 of the 8 bits of `M`, 31 of the 32 bits
    // of `E` (the value 4), 98 of 100.
    let out = lines(
        "module t;\n\
         localparam [7:0] M = 8'b1011_0010;\n\
         localparam E = 8'h3 + 1;\n\
         localparam int A = $countbits(M, 1'b0) - 9;\n\
         localparam longint B = ($countbits(M, 1'b1) - 9) / 2;\n\
         localparam int C = $countbits(E, 1'b0);\n\
         localparam int D = $countbits(100'h5, 1'b0) + $countbits('1, 1'b1, 1'b0) * 1000;\n\
         localparam longint F = $countbits(M, 1'b1) + 8'sh80;\n\
         if ($countbits(M, 1'b1) - 9 < 0) begin : g initial $display(\"neg\"); end\n\
         else begin : g initial $display(\"pos\"); end\n\
         for (genvar i = 0; i < $countbits(M, 1'b1) - 2; i++) begin : f initial #1 $display(\"i %0d\", i); end\n\
         initial #2 $display(\"%0d %0d %0d %0d %0d\", A, B, C, D, F);\n\
         endmodule\n",
    );
    assert_eq!(out, ["neg", "i 0", "i 1", "-5 -2 31 1098 -124"]);
}

#[test]
fn an_unknown_bit_in_the_value_or_a_control_bit_is_no_constant() {
    for call in [
        "$countbits(4'b10x1, 1'b1)",
        "$countbits(4'b1001, 1'bx)",
        "$countbits(4'b1001, 1'b1, 1'bz)",
    ] {
        let (text, code) = run(&format!(
            "module top; localparam int P = {call}; initial $display(\"%0d\", P); endmodule\n"
        ));
        assert_ne!(code, Some(0), "{call}: {text}");
        assert!(text.contains("VITA-E3009"), "{call}: {text}");
    }
}
