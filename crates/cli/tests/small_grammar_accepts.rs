//! Three legal spellings the parser refused with E2002:
//!
//! * `function integer unsigned f(…)` (IEEE 1800-2017 A.2.2.1 `integer_atom_type [ signing ]`,
//!   A.2.6), and `integer signed` with it.
//! * `priority0` as a name: Table B.1 does not reserve it. vita's own qualifier of that
//!   spelling stays, right before `if` / `case` / `casez` / `casex` only.
//! * `b` in the current-state field of a sequential UDP (Table 29-1).
//!
//! Oracle: every value below is what Icarus 13.0 and Verilator 5.052 print, but for the lines
//! that say otherwise. Every program that runs is run on all three back ends.

use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn vita(src: &str, backend: &str) -> Output {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_smallgram_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend])
        .arg(&path)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    out
}

fn prints(src: &str, want: &str) {
    for backend in ["native", "interp", "vm"] {
        let out = vita(src, backend);
        assert!(
            out.status.success(),
            "expected exit 0 on {backend} for\n{src}\ngot:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        let got: Vec<&str> = stdout
            .lines()
            .filter(|l| !l.starts_with("simulation ended"))
            .collect();
        let want: Vec<&str> = want.lines().collect();
        assert_eq!(got, want, "{backend} for\n{src}");
    }
}

fn refused(src: &str, needle: &str) {
    let out = vita(src, "native");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && err.contains("VITA-E2002") && err.contains(needle),
        "expected E2002 `{needle}` for\n{src}\ngot:\n{err}"
    );
}

/// The result is unsigned in a constant and at run time: it zero-extends, `>>>` shifts zeros in,
/// and it is never below 0. The constant interpreter reads the sign of an `int unsigned` return
/// wrong (`unsigned-return-read-signed`); this spelling must not join it.
#[test]
fn an_integer_unsigned_return_is_unsigned() {
    prints(
        "package pk; function automatic integer unsigned f(input int n); \
         f = 32'hFFFF_FFF0; f = f + n; endfunction endpackage\n\
         module top;\n\
         localparam longint Q = pk::f(1) >>> 4; localparam longint W = pk::f(1);\n\
         localparam bit C = pk::f(1) > 0;\n\
         function integer unsigned s(input int n); return n - 10; endfunction\n\
         function integer unsigned v; input integer unsigned a; input b; v = a + b; endfunction\n\
         function automatic integer unsigned r(input int n);\n\
           return n <= 0 ? 32'hffff_0000 : r(n - 1) + 1; endfunction\n\
         longint x; int n; real re;\n\
         initial begin n = 1; $display(\"%0d %0d %b\", Q, W, C);\n\
           x = pk::f(n); $display(\"%0d %0d\", x, pk::f(n) >>> 4);\n\
           x = s(n); $display(\"%0d %0d %b %0d\", x, s(n), s(n) < 0, $bits(s(n)));\n\
           x = v(-1, 0); $display(\"%0d %0d\", x, r(3)); re = s(n); $display(\"%0.1f\", re);\n\
           case (s(9)) 33'h1ffffffff: $display(\"signed\"); 33'h0ffffffff: $display(\"unsigned\");\n\
           endcase end endmodule",
        "268435455 4294967281 1\n4294967281 268435455\n4294967287 4294967287 0 32\n\
         4294967295 4294901763\n4294967287.0\nunsigned",
    );
}

/// `integer` is 4-state, so an `x` bit is kept (Verilator, 2-state, prints 0 for it), and
/// `integer signed` is `integer`. A method takes the same header.
#[test]
fn integer_with_a_signing_keyword_keeps_x_and_its_sign() {
    prints(
        "module top; class K; function integer unsigned m(int k); return k - 10; endfunction \
         endclass\n\
         function automatic integer unsigned u(input int n); u = 32'bx; u[0] = n[0]; endfunction\n\
         function integer signed s(input int n); return n; endfunction\n\
         longint x; K k; initial begin k = new; $display(\"%b\", u(1)); x = s(-4);\n\
         $display(\"%0d\", x); x = k.m(1); $display(\"%0d\", x); end endmodule",
        "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx1\n-4\n4294967287",
    );
}

#[test]
fn a_second_signing_keyword_or_a_range_after_integer_unsigned_is_refused() {
    for (header, needle) in [
        ("integer unsigned signed", "found keyword 'signed'"),
        ("integer signed unsigned", "found keyword 'unsigned'"),
        ("integer unsigned [3:0]", "found '['"),
    ] {
        refused(
            &format!(
                "module top; function {header} f(input int a); return a; endfunction\n\
                 initial $display(\"%0d\", f(1)); endmodule"
            ),
            needle,
        );
    }
}

#[test]
fn priority0_is_a_name() {
    prints(
        "module priority0(input logic [3:0] a, output logic [3:0] y); assign y = a + 1; \
         endmodule\n\
         module top; typedef struct packed { logic [3:0] priority0; } st; st s;\n\
         logic [3:0] priority0; wire [3:0] o; logic [1:0] r; priority0 u(.a(priority0), .y(o));\n\
         function int f(int priority0); if (priority0 > 1) return priority0;\n\
           else priority0 = 9; return priority0; endfunction\n\
         initial begin r = 3; priority0 = 7; s.priority0 = 4;\n\
           #1 $display(\"%0d %0d %0d\", priority0, o, s.priority0);\n\
           priority0 += 2; priority0[0] = 0; $display(\"%0d %0d %0d\", priority0, f(1), f(5));\n\
           if (r == 3) priority0 = 1; else priority0 = 2; $display(\"%0d\", priority0);\n\
           priority0 <= 5; #1 $display(\"%0d\", top.priority0); end endmodule",
        "7 8 4\n8 9 5\n1\n5",
    );
    prints(
        "module top; typedef logic [3:0] priority0; priority0 v;\n\
         function priority0 f(priority0 a); priority0 z; z = a + 1; return z; endfunction\n\
         initial begin priority0 q; q = 4; v = f(q); $display(\"%0d %0d\", v, priority0'(18)); \
         end endmodule",
        "5 2",
    );
}

/// vita's qualifier and the name in one scope (both oracles refuse the qualifier). An escaped
/// name is never the qualifier (IEEE 1800-2017 5.6.1).
#[test]
fn priority0_before_if_or_case_is_still_the_qualifier() {
    prints(
        "module top; int priority0; logic [1:0] r; int y; initial begin\n\
         priority0 if (r === 2'bxx) y = 1; $display(\"%0d\", y); r = 3; priority0 = 5;\n\
         priority0 case (r) 0: y = 2; endcase $display(\"%0d %0d\", y, priority0);\n\
         if (r == 0) y = 3; else priority0 casez (r) 2'b1?: y = 4; endcase $display(\"%0d\", y);\n\
         L: priority0 casex (r) 2'b0x: y = 6; endcase #1 priority0 if (r == 0) y = 7;\n\
         $display(\"%0d\", y); end endmodule",
        "1\n1 5\n4\n4",
    );
    refused(
        "module top; int y; initial \\priority0 if (1) y = 1; endmodule",
        "found keyword 'if'",
    );
}

/// `b` is 0 or 1 and no `x`: from the power-on `x` the output takes the `x` row, not the `b` row.
/// Verilator 5.052 is not asked: it has no `x`.
#[test]
fn b_in_the_current_state_field_of_a_udp_is_zero_or_one() {
    let udp = |hold: &str, set: &str| {
        format!(
            "primitive p(q, c, d); output q; reg q; input c, d; table\n\
             {hold} 0 ? : x : 0 ; 1 0 : ? : 0 ; {set} 1 1 : x : x ; endtable endprimitive\n\
             module top; reg c, d; wire q; p u(q, c, d);\n\
             initial begin c = 0; d = 0; #1 $write(\"%b\", q); c = 1; #1 $write(\"%b\", q);\n\
             d = 1; #1 $write(\"%b\", q); c = 0; #1 $write(\"%b\", q);\n\
             c = 1'bx; #1 $write(\"%b\", q); c = 1; #1 $write(\"%b\", q);\n\
             c = 0; #1 $display(\"%b\", q); end endmodule"
        )
    };
    let want = "0011xx0";
    prints(&udp("0 ? : b : - ;", "1 1 :B: 1 ;"), want);
    prints(
        &udp("0 ? : 0 : - ; 0 ? : 1 : - ;", "1 1 : 0 : 1 ; 1 1 : 1 : 1 ;"),
        want,
    );
}

/// `b` stands in the input fields and the current-state field only (Table 29-1).
#[test]
fn b_as_a_next_state_is_refused() {
    refused(
        "primitive p(q, c); output q; reg q; input c; table 0 : ? : b ; 1 : b : 1 ; endtable \
         endprimitive\nmodule top; reg c; wire q; p u(q, c); endmodule",
        "a UDP next-state symbol (0 1 x -)",
    );
}
