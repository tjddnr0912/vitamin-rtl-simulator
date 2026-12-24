//! A declaration initializer inside a generate block that reads an ARRAY PARAMETER of
//! the enclosing module (`localparam`, header `parameter`, an override, a whole-array
//! default) sees the parameter's value (IEEE 1800-2017 6.20.1: a parameter is a
//! constant). Before, such an element read was x (or 0 for a 2-state type): the
//! parameter's own elements were stored by the module's initializer process, which
//! ran after the generate blocks' (the order a generate scope initializes ahead of its
//! module is kept: it is measured against iverilog for ordinary variables).
//!
//! Oracle: Verilator 5.054 prints every expected line below. Icarus 13.0 refuses
//! unpacked array parameters ("sorry: unpacked array parameters are not supported
//! yet"), so it gives no second answer. Every program prints at #1 so that no
//! initializer ordering is part of the expectation.

use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The `R:` lines of one run.
fn run(src: &str) -> Vec<String> {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_aparam_gen_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("t.sv");
    std::fs::write(&f, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(f.to_str().unwrap())
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.starts_with("R:"))
        .map(str::to_string)
        .collect()
}

/// Sorted: two instances print at one time in a scheduling order the program does not decide.
fn expect(src: &str, want: &[&str]) {
    let mut got = run(src);
    got.sort();
    let mut want: Vec<&str> = want.to_vec();
    want.sort();
    assert_eq!(got, want, "program:\n{src}");
}

#[test]
fn body_localparam_read_by_generate_for() {
    // the program of the report: 4-state byte vector
    expect(
        "module top;
           localparam logic [7:0] INIT [4] = '{8'h11, 8'h22, 8'h33, 8'h44};
           for (genvar i = 0; i < 4; i++) begin : g logic [7:0] r = INIT[i]; end
           initial #1 $display(\"R:%h %h %h %h\", g[0].r, g[1].r, g[2].r, g[3].r);
         endmodule",
        &["R:11 22 33 44"],
    );
}

#[test]
fn element_types_two_state_four_state_signed_wide() {
    // 2-state int (before: 0, not x), signed byte, signed 4-bit, 33 and 64 bits
    expect(
        "module top;
           localparam int A [2] = '{100, -200};
           localparam byte B [2] = '{8'sh7f, -8'sh80};
           localparam logic signed [3:0] C [2] = '{4'sd3, -4'sd2};
           localparam logic [32:0] D [2] = '{33'h1_0000_0001, 33'h1_ffff_ffff};
           localparam longint E [2] = '{64'h1122334455667788, -5};
           for (genvar i = 0; i < 2; i++) begin : g
             int a = A[i]; byte b = B[i]; logic signed [3:0] c = C[i];
             logic [32:0] d = D[i]; longint e = E[i];
           end
           initial #1 begin
             $display(\"R:%0d %0d %0d %0d %0d\", g[0].a, g[0].b, g[0].c, g[0].d, g[0].e);
             $display(\"R:%0d %0d %0d %0d %0d\", g[1].a, g[1].b, g[1].c, g[1].d, g[1].e);
           end
         endmodule",
        &[
            "R:100 127 3 4294967297 1234605616436508552",
            "R:-200 -128 -2 8589934591 -5",
        ],
    );
}

#[test]
fn header_parameter_and_override_and_whole_array_default() {
    expect(
        "module sub #(parameter int A [3] = '{1,2,3}, parameter int Q [3] = A);
           for (genvar i = 0; i < 3; i++) begin : g int r = A[i]; int s = Q[2 - i]; end
           initial #1 $display(\"R:%m %0d %0d %0d %0d %0d %0d\",
             g[0].r, g[1].r, g[2].r, g[0].s, g[1].s, g[2].s);
         endmodule
         module top; sub u(); sub #(.A('{7,8,9})) w(); endmodule",
        &["R:top.u 1 2 3 3 2 1", "R:top.w 7 8 9 9 8 7"],
    );
}

#[test]
fn generate_if_case_nested_and_children() {
    expect(
        "module top #(parameter int A [3] = '{3,4,5});
           if (A[0] == 3) begin : y int r = A[1]; end else begin : n int r = 99; end
           case (A[2]) 5: begin : c int s = A[0]; end default: begin : c int s = 0; end endcase
           for (genvar i = 0; i < 2; i++) begin : g
             for (genvar j = 0; j < 2; j++) begin : h int r = A[i+j]; end
           end
           initial #1 $display(\"R:%0d %0d %0d %0d %0d %0d\",
             y.r, c.s, g[0].h[0].r, g[0].h[1].r, g[1].h[0].r, g[1].h[1].r);
         endmodule",
        &["R:4 3 3 4 4 5"],
    );
    // a child's own generate reads the child's parameter: default, override, and a
    // child inside a generate block; read from the parent so no print order matters
    expect(
        "module ch #(parameter int A [2] = '{1,2}); for (genvar i = 0; i < 2; i++) begin : g int r = A[i]; end endmodule
         module top;
           ch u(); ch #(.A('{20,30})) w();
           for (genvar k = 0; k < 2; k++) begin : gg ch #(.A('{k, k+5})) y(); end
           initial #1 $display(\"R:%0d %0d %0d %0d %0d %0d %0d %0d\",
             u.g[0].r, u.g[1].r, w.g[0].r, w.g[1].r, gg[0].y.g[0].r, gg[0].y.g[1].r, gg[1].y.g[0].r, gg[1].y.g[1].r);
         endmodule",
        &["R:1 2 20 30 0 5 1 6"],
    );
}

#[test]
fn neighbours_that_were_right_stay() {
    // a localparam array of the generate block itself, a package array, the module's own
    // variable and a process of the block
    expect(
        "package pk; localparam int P [2] = '{5,6}; endpackage
         module top;
           localparam int Q [2] = '{7,8};
           int own = Q[1];
           for (genvar i = 0; i < 2; i++) begin : g
             localparam int L [2] = '{i+10, i+20};
             int a = L[1]; int b = pk::P[i]; int c; initial c = Q[i];
           end
           initial #1 $display(\"R:%0d %0d %0d %0d %0d %0d %0d\", own, g[0].a, g[1].a, g[0].b, g[1].b, g[0].c, g[1].c);
         endmodule",
        &["R:8 20 21 5 6 7 8"],
    );
}

#[test]
fn a_parameter_element_is_evaluated_once() {
    // the function counts its calls in a static variable: a second evaluation of the
    // elements would store 21 (13.4.3: a constant function call leaves no effect behind)
    expect(
        "module top;
           function int f(input int k); int n; n = n + 1; return n * 10 + k; endfunction
           localparam int A [2] = '{f(1), 7};
           int c [2] = '{A[0], A[1]};
           if (1) begin : g int d [2] = '{A[1], A[0]}; end
           initial #1 $display(\"R:%0d %0d %0d %0d %0d\", A[0], A[1], c[0], g.d[1], g.d[0]);
         endmodule",
        &["R:11 7 11 11 7"],
    );
}
