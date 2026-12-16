//! Q-NAMERES S2: the binder files each package's own names once at run entry (`lexscope/bind.rs`
//! `Bindings::pkg_get`: the package name space in `run`'s item order -- a package named like a
//! module, like an EARLIER interface or like an earlier package is not filed -- and per filed
//! package its parameters, enum labels and net / variable names, raw text, no imports), and the
//! 41 package-scoped `p::x` reads in 22 files ask that record and read their own table at its
//! spelling of the pair. No output moves ; these pins hold the PRE output of each cell (PRE =
//! vita c6115da5, the binary before S1 and S2 ; every stdout / stderr line, sorted, and the exit
//! code) so a record or a reader that answers otherwise is red. The cells and their PRE outputs
//! are the premise judge's (PREMISE b9-n2 P3-P5 ; iverilog 13.0 -g2012 and verilator 5.054 per
//! cell there) ; each pin names the read or the binder rule it holds.
//!
//! Measured killers (the S2 build's mutants, one release build each): a duplicate package that
//! REPLACES the first -> `k_dp2` ; a package excluded by ANY interface of its name (not only an
//! earlier one) -> `k_pi` ; enum labels not filed -> `k_label` ; package variables not filed ->
//! `k_var` ; `const_param` NetVars not filed -> `nr3_pkg_arr_param` ; the expr_main.rs reads
//! dropped to a miss: `pkg_consts` -> `k_param`, `pkg_real_val` -> `k_real`, `pkg_vars` -> `k_var`.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Run `vita t.sv` in a fresh directory ; stdout + stderr lines (sorted) and the exit code.
fn run(src: &str) -> (Vec<String>, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("vita_nrs2_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&dir)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&dir);
    let s =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let mut v: Vec<String> = s.lines().map(|l| l.trim_end().to_string()).collect();
    v.sort();
    (v, out.status.code().unwrap_or(-1))
}

fn pin(src: &str, want: &[&str], rc: i32) {
    let (got, code) = run(src);
    let mut w: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    w.sort();
    assert_eq!((got, code), (w, rc), "{src}");
}

const TS: &str = "warning[VITA-W1017] W-PP-TIMESCALE-DEFAULT: no `timescale in the design; assuming the 1ns/1ns base";

/// A package parameter (expr_main.rs `pkg_consts` read). PRE: rc=0.
#[test]
fn s2_k_param() {
    pin(
        r##"package p; parameter int P = 5; endpackage
module t; initial begin $display("R p=%0d", p::P); $finish; end endmodule
"##,
        &[
            TS,
            "R p=5",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A real parameter `3.0` (expr_main.rs `pkg_real_val` read). PRE: rc=0.
#[test]
fn s2_k_real() {
    pin(
        r##"package p; parameter real R = 3.0; endpackage
module t; initial begin $display("R r=%0.2f h=%0.2f", p::R, p::R/2); $finish; end endmodule
"##,
        &[
            TS,
            "R r=3.00 h=1.50",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A real parameter with an integral initializer (`3`): `pkg_real_val` first, so `p::R/2` is 1.50
/// (a kind -> table reader that asks `pkg_consts` first prints 1.00). PRE: rc=0.
#[test]
fn s2_k_real3() {
    pin(
        r##"package p; parameter real R = 3; endpackage
module t; initial begin $display("R r=%0.2f h=%0.2f", p::R, p::R/2); $finish; end endmodule
"##,
        &[
            TS,
            "R r=3.00 h=1.50",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A string parameter (expr_main.rs `pkg_str_raw` read). PRE: rc=0.
#[test]
fn s2_k_str() {
    pin(
        r##"package p; parameter S = "abc"; endpackage
module t; initial begin $display("R s=%s", p::S); $finish; end endmodule
"##,
        &[
            TS,
            "R s=abc",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A >64-bit parameter (expr_main.rs `pkg_wide_bits` read). PRE: rc=0.
#[test]
fn s2_k_wide() {
    pin(
        r##"package p; parameter logic [99:0] W = 100'h8_0000_0000_0000_0000_0001; endpackage
module t; initial begin $display("R w=%h", p::W); $finish; end endmodule
"##,
        &[
            TS,
            "R w=0000800000000000000000001",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// An enum label of a package typedef (binder files `.labels`). PRE: rc=0.
#[test]
fn s2_k_label() {
    pin(
        r##"package p; typedef enum {EA, EB = 5} e_t; endpackage
module t; initial begin $display("R eb=%0d", p::EB); $finish; end endmodule
"##,
        &[
            TS,
            "R eb=5",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A package variable (binder files a NetVar ; expr_main.rs `pkg_vars` read). PRE: rc=0.
#[test]
fn s2_k_var() {
    pin(
        r##"package p; int V = 7; endpackage
module t; initial begin #1 $display("R v=%0d", p::V); $finish; end endmodule
"##,
        &[
            TS,
            "R v=7",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A typed parameter at its declared width (expr_main.rs `pkg_const_meta` read) and a typedef'd
/// name. PRE: rc=0.
#[test]
fn s2_k_typed() {
    pin(
        r##"package p; typedef logic [3:0] n_t; localparam n_t Q = 4'hC; function automatic int g(); return 2; endfunction endpackage
module t; initial begin $display("R q=%h g=%0d", p::Q, p::g()); $finish; end endmodule
"##,
        &[
            TS,
            "R q=c g=2",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// `p::EB.name()` on an enum label: the message names the label (expr_main.rs `pkg_enum_labels`
/// read). PRE: rc=1.
#[test]
fn s2_k_lname() {
    pin(
        r##"package p; typedef enum {EA, EB} e_t; endpackage
module t; initial begin $display("R n=%s", p::EB.name()); $finish; end endmodule
"##,
        &[
            TS,
            "t.sv:2:25: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::EB.name()` calls an enum method on the enum LABEL `EB` of package `p` (a named constant of `p::e_t`), which vita does not support — and neither oracle accepts it either (iverilog aborts, verilator reports no such function). vita's enum methods (`name`/`next`/`prev`/`first`/`last`/`num`) work on a VARIABLE of the enum type: declare one and assign the label first — `p::e_t v = p::EB; v.name()` [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// P:: in a generate scope, a function default and a packed dimension (const_fn.rs `pkg_consts`
/// read). PRE: rc=0.
#[test]
fn s2_k_gen() {
    pin(
        r##"package p; localparam int N = 3; parameter logic [7:0] M = 8'hA5; endpackage
module t;
  logic [p::N:0] v;
  for (genvar g = 0; g < p::N; g++) begin : gb
    localparam int K = p::N + g;
  end
  function automatic int f(int a = p::N); return a + 1; endfunction
  initial begin v = '1; $display("R w=%0d k=%0d f=%0d m=%h", $bits(v), gb[1].K, f(), p::M[3:0]); $finish; end
endmodule
"##,
        &[
            TS,
            "R w=4 k=4 f=4 m=5",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// P:: inside a class method and its default argument. PRE: rc=0.
#[test]
fn s2_k_clsm() {
    pin(
        r##"package p; localparam int X = 6; endpackage
class C; int v; function int f(int a = p::X); return a + p::X; endfunction endclass
module t; C c; initial begin c = new; $display("R f=%0d", c.f()); $finish; end endmodule
"##,
        &[
            TS,
            "R f=12",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A duplicate package (E2001): the FIRST is filed, `X` (only in the first) resolves. PRE: rc=1.
#[test]
fn s2_k_dp2() {
    pin(
        r##"package p; localparam int X = 1; endpackage
package p; localparam int Z = 9; endpackage
module t; initial begin $display("R x=%0d", p::X); $finish; end endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `p` declared more than once",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// A package BEFORE an interface of its name: filed (only an EARLIER interface excludes). PRE:
/// rc=0.
#[test]
fn s2_k_pi() {
    pin(
        r##"package p; localparam int X = 4; endpackage
interface p; endinterface
module t; initial begin $display("R x=%0d", p::X); $finish; end endmodule
"##,
        &[
            TS,
            "R x=4",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A package named like a module: not filed (E2001 + E3009). PRE: rc=1.
#[test]
fn s2_k_mp() {
    pin(
        r##"module p; endmodule
package p; localparam int X = 4; endpackage
module t; initial begin $display("R x=%0d", p::X); $finish; end endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `p` declared more than once",
            "warning[VITA-W3057] W-ELAB-AUTOTOP-AMBIGUOUS: auto-top selected 2 uninstantiated roots (p, t); all are elaborated as independent tops — pin one with `--top <module>` for a deterministic single top",
            "t.sv:3:25: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::X` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "errors=2 warnings=2 notes=0",
        ],
        1,
    );
}

/// A package after an interface of its name: not filed (E2001 + E3009). PRE: rc=1.
#[test]
fn s2_k_ip() {
    pin(
        r##"interface p; endinterface
package p; localparam int X = 4; endpackage
module t; initial begin $display("R x=%0d", p::X); $finish; end endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `p` declared more than once",
            "t.sv:3:25: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::X` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// A package used before its declaration: the table is empty when q folds (a bound answer never
/// replaces a table read). PRE: rc=1.
#[test]
fn s2_k_late() {
    pin(
        r##"package q; localparam int Y = p::X + 1; endpackage
package p; localparam int X = 2; endpackage
module t; initial begin $display("R y=%0d", q::Y); $finish; end endmodule
"##,
        &[
            TS,
            "error[VITA-E3009] E-ELAB-UNSUPPORTED: package parameter `Y` value is not a foldable constant [in q]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// The package's own fold reading `p::A`: the tables are written at the end of the body. PRE: rc=1.
#[test]
fn s2_k_self() {
    pin(
        r##"package p; localparam int A = 3; localparam int B = p::A + 1; endpackage
module t; initial begin $display("R b=%0d", p::B); $finish; end endmodule
"##,
        &[
            TS,
            "error[VITA-E3009] E-ELAB-UNSUPPORTED: package parameter `B` value is not a foldable constant [in p]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// An escaped package name `\p `: IEEE 1800-2017 5.6.1, `\p ` IS `p`, so `\p ::X` and `p::X`
/// name one package constant. PRE: rc=1 (`p::X` named no package, E3009) ; Q-NETBIND U2: rc=0.
/// iverilog 13.0: `R x=6` `R y=6` ; verilator 5.054: `R x=6` `R y=6`.
#[test]
fn s2_k_esc() {
    pin(
        r##"package \p ; localparam int X = 6; endpackage
module t; initial begin $display("R x=%0d", \p ::X); $display("R y=%0d", p::X); $finish; end endmodule
"##,
        &[
            TS,
            "R x=6",
            "R y=6",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A local named like the package: `::` is the package name space only. PRE: rc=0.
#[test]
fn s2_k_shadow() {
    pin(
        r##"package p; localparam int X = 8; endpackage
module t; localparam int p = 1; initial begin $display("R x=%0d p=%0d", p::X, p); $finish; end endmodule
"##,
        &[
            TS,
            "R x=8 p=1",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A name the package only imports: not among its own items (E3009). PRE: rc=1.
#[test]
fn s2_pkg_import_copy() {
    pin(
        r##"// Q-NAMERES spike cell (PKG explicit): p::X where X is imported into p from q, not declared in p.
// IEEE 1800-2017 26.3 / 26.6: an imported name is not visible through p:: unless p exports it.
package q;
  localparam int X = 7;
endpackage
package p;
  import q::*;
  localparam int Y = X + 1;
endpackage
module t;
  initial begin
    $display("R y=%0d", p::Y);
    $display("R x=%0d", p::X);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:13:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::X` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// An imported variable read through the importing package (E3009). PRE: rc=1.
#[test]
fn s2_m6b_v() {
    pin(
        r##"package q;
  int V = 3;
  typedef enum {EA, EB} e_t;
endpackage
package p;
  import q::*;
  int W = V + 1;
endpackage
module t;
  initial begin
    #1 $display("R w=%0d", p::W);
    $display("R v=%0d", p::V);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:12:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::V` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// An imported constant and label read through the importing package (E3009 x2). PRE: rc=1.
#[test]
fn s2_m6b_x() {
    pin(
        r##"package q;
  localparam int X = 7;
  typedef enum {EA, EB} e_t;
endpackage
package p;
  import q::X;
  import q::EB;
  localparam int Y = X + EB;
endpackage
module t;
  initial begin
    $display("R y=%0d", p::Y);
    $display("R x=%0d", p::X);
    $display("R eb=%0d", p::EB);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:13:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::X` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "t.sv:14:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::EB` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// A duplicate package with `X` in both copies: E2001 + E3009 on a name of the second copy. PRE:
/// rc=1.
#[test]
fn s2_m7b_dp() {
    pin(
        r##"package p; localparam int X = 1; endpackage
package p; localparam int X = 2; localparam int Z = 9; endpackage
module t;
  initial begin $display("R x=%0d", p::X); $display("R z=%0d", p::Z); $finish; end
endmodule
"##,
        &[
            TS,
            "error[VITA-E2001] E-DUP-UNIT: design unit `p` declared more than once",
            "t.sv:4:44: error[VITA-E3009] E-ELAB-UNSUPPORTED: `p::Z` does not name a package constant or variable (v7 supports param/enum-label and plain-variable references) [in t]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}

/// An unpacked-array localparam: a `const_param` NetVar (const_array.rs `pkg_array_const_vals`,
/// package.rs `pkg_vars`). PRE: rc=0.
#[test]
fn s2_nr3_pkg_arr_param() {
    pin(
        r##"// b9-spike3 cell (F1 instrument): an unpacked array localparam read through p:: ; the parser files it as a const_param
// NetVar, PRE reads the constant index from pkg_array_const_vals (const_array.rs:130, PREMISE M1 repro) and the
// variable index from pkg_vars (expr_main.rs:240) -- the two tables P8's "one insert per table" does not cover.
package p;
  localparam logic [7:0] PA [0:1] = '{8'hFC, 8'h02};
endpackage
module t;
  localparam logic [15:0] L = p::PA[1];
  logic i = 1'b0;
  initial begin
    #1 $display("R L=%0d e=%0d", L, p::PA[i]);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "R L=2 e=252",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A select of a wide and a narrow parameter in a cast (expr_size_ctx.rs `pkg_consts` /
/// `pkg_wide_bits`). PRE: rc=0.
#[test]
fn s2_nr3_cast_sel() {
    pin(
        r##"// b9-spike3 cell: expr_size_ctx.rs:424 / :428 / :430 via a sized cast of a bit-select of a package constant (narrow and wide).
package p;
  localparam logic [95:0] WP = {1'b1, 95'd5};
  localparam logic [7:0] NP = 8'h81;
endpackage
module t;
  logic [1:0] a, b;
  initial begin
    a = 2'(p::WP[95] + 1'b1);
    b = 2'(p::NP[7] + 1'b1);
    $display("R a=%0d b=%0d", a, b);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "R a=2 b=2",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A parameter fold through an override's width (const_fn_width.rs / param_query.rs
/// `pkg_const_decl_width`). PRE: rc=1.
#[test]
fn s2_nr3_foldx_pkg() {
    pin(
        r##"// b9-spike3 cell: const_fn_width/fold_x.rs:56 (names_real_binding's package arm) via a parameter whose 8-bit
// self-determined fold has x bits (the `'1 + 1'b1` divisor wraps to 0) while the width-unlimited fold has a 1
// under them, beside a declared-width package constant.
package p;
  localparam logic [7:0] N = 8'd3;
endpackage
module t;
  localparam logic [7:0] L = (8'd5 % ('1 + 1'b1)) + p::N;
  initial begin
    $display("R l=%b", L);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:8:30: error[VITA-E3009] E-ELAB-UNSUPPORTED: parameter `L` value is `x`: the divisor of the `%` (the `+` operation) is 0 in its 8-bit context, so the `%` is `x` (IEEE 1800-2017 §11.4.3), and a parameter has no x/z plane [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// P:: in packed / unpacked dimensions (const_fn.rs `pkg_consts`). PRE: rc=0.
#[test]
fn s2_nr3_dim_pkgconst() {
    pin(
        r##"// b9-spike3 cell (F2 position): p:: reads in a declaration's packed and unpacked ranges, a cast type width and a
// port width (positions the spike-1 use pass never walked: Deferred(unvisited)).
package p;
  localparam int W = 6;
  localparam int D = 3;
endpackage
module m (input logic [p::W-1:0] i, output logic [p::W-1:0] o);
  assign o = i + 1'b1;
endmodule
module t;
  logic [p::W-1:0] a [0:p::D-1];
  logic [p::W-1:0] o;
  m u (.i(a[1]), .o(o));
  initial begin
    a[1] = 6'd9;
    #1 $display("R o=%0d n=%0d m=%0d c=%0d", o, $bits(a[0]), $size(a), $bits((p::W+2)'(o)));
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "R o=10 n=6 m=3 c=8",
            "simulation ended (Finish) at time 1",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A package variable in a range bound (const_eval.rs `pkg_vars`). PRE: rc=1.
#[test]
fn s2_nr3_range_pkgvar() {
    pin(
        r##"// b9-spike3 cell: const_eval.rs:1202 (pkg_vars) via a range bound naming a package variable.
package p;
  int V = 3;
endpackage
module t;
  logic [p::V:0] x;
  initial begin
    x = '1;
    $display("R x=%0d", x);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:6:10: error[VITA-E3009] E-ELAB-UNSUPPORTED: a reference to package variable `p::V` is not allowed in a constant range bound [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// A string parameter in a range bound (const_eval.rs `pkg_str_raw`). PRE: rc=1.
#[test]
fn s2_nr3_range_pkgstr() {
    pin(
        r##"// b9-spike3 cell: const_eval.rs:1225 (pkg_str_raw) via a range bound naming a string package parameter.
package p;
  parameter S = "RED";
endpackage
module t;
  logic [p::S-1:0] v;
  initial begin
    $display("R n=%0d", $bits(v));
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:6:10: error[VITA-E3009] E-ELAB-UNSUPPORTED: a string package parameter (`p::S`) is not allowed in a constant range bound [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// A real parameter in a range bound (const_eval.rs `pkg_real_val`). PRE: rc=1.
#[test]
fn s2_nr3_range_mtm_real() {
    pin(
        r##"// b9-spike3 cell: const_eval.rs:1235 (pkg_real_val in nonconst_bound_reason) via a range bound whose real package
// parameter sits in a min:typ:max expression (a shape the real-parameter gate does not walk).
package p;
  parameter real R = 2.5;
endpackage
module t;
  logic [(p::R:p::R:p::R):0] v;
  initial begin
    $display("R n=%0d", $bits(v));
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:7:10: error[VITA-E3009] E-ELAB-UNSUPPORTED: a real package parameter (`p::R`) is not allowed in a constant range bound [in t]",
            "errors=1 warnings=1 notes=0",
        ],
        1,
    );
}

/// A real fold of p:: (const_real.rs `pkg_real_val`, strings.rs `pkg_real_val`). PRE: rc=0.
#[test]
fn s2_nr3_real_fold() {
    pin(
        r##"// b9-spike3 cell: const_real.rs:217 / :222 (pkg_real_val, then pkg_consts) via module real localparams folding package constants.
package p;
  localparam real R = 1.5;
  localparam int N = 3;
endpackage
module t;
  localparam real X = p::R * 2.0;
  localparam real Z = p::R + p::N;
  initial begin
    $display("R x=%0.2f z=%0.2f", X, Z);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "R x=3.00 z=4.50",
            "simulation ended (Finish) at time 0",
            "errors=0 warnings=1 notes=0",
        ],
        0,
    );
}

/// A replication count reading a package array element (array_geom.rs `pkg_vars`). PRE: rc=1.
#[test]
fn s2_nr3_rep_pkgvar_arr() {
    pin(
        r##"// b9-spike3 cell: array_geom.rs:287 (base_is_array_net, pkg_vars) via a replication count reading a package array variable element.
package p;
  int A [0:1] = '{2, 3};
endpackage
module t;
  logic [7:0] y;
  initial begin
    y = {p::A[1]{1'b1}};
    $display("R y=%b", y);
    $finish;
  end
endmodule
"##,
        &[
            TS,
            "t.sv:8:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: a replication count that reads an unpacked-array element must be a foldable, non-negative constant (an out-of-range / negative / non-constant index, or a descending / non-zero-based / multi-dimensional array shape, is unsupported) [in t]",
            "t.sv:8:5: error[VITA-E3009] E-ELAB-UNSUPPORTED: a replication count of zero is only legal as a direct operand of a concatenation (IEEE §11.4.12.1) [in t]",
            "errors=2 warnings=1 notes=0",
        ],
        1,
    );
}
