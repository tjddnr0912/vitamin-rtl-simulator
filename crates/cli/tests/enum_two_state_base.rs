//! An enum whose base is a 2-state vector (`enum bit [1:0]`, or a typedef of `bit [N]`) is a 2-state type: it starts at the
//! base type's default, 0, the label of value 0 (IEEE 1800-2017 Table 6-7: "Enumeration: Base type default initial value"),
//! and an x written into it becomes 0 (6.11.2). It started as x. Pinned on native, vm and interp. Oracles: Icarus Verilog
//! 13.0 `-g2012`, Verilator 5.054; each cell names who agrees.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_on(src: &str, backend: &str) -> (Vec<String>, String, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_e2s_{backend}_{}_{n}", std::process::id()));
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

/// a module variable and a local copy start at 0 and IDLE, the equality with the first label holds, `next` steps on. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn a01_a_two_state_enum_starts_at_its_zero_label() {
    pin(
        r#"module top;
  typedef enum bit [1:0] {IDLE, RUN, DONE} st_t;
  st_t s;
  initial begin
    st_t t;
    t = s;
    $display("%b %0d %s", s, s, t.name());
    if (s == IDLE) $display("idle"); else $display("not idle");
    s = RUN; $display("%b", s);
    s = s.next(); $display("%b %s", s, s.name());
  end
endmodule
"#,
        &["00 0 IDLE", "idle", "01", "10 DONE"],
    );
}

/// base widths 1, 8, 33, 64, 65, the range `[7:4]` and a signed base all start at 0. Verilator 5.054 (Icarus Verilog 13.0 stops on a base over 64 bits).
#[test]
fn a02_every_width_of_the_base() {
    pin(
        r#"module top;
  typedef enum bit [0:0] {A1, B1} e1_t;
  typedef enum bit [7:0] {A8, B8} e8_t;
  typedef enum bit [32:0] {A33, B33} e33_t;
  typedef enum bit [63:0] {A64, B64} e64_t;
  typedef enum bit [64:0] {A65, B65} e65_t;
  typedef enum bit [7:4] {AH, BH} eh_t;
  typedef enum bit signed [3:0] {AS, BS} es_t;
  e1_t v1; e8_t v8; e33_t v33; e64_t v64; e65_t v65; eh_t vh; es_t vs;
  initial $display("%b %b %b %b %b %b %b", v1, v8, v33, v64, v65, vh, vs);
endmodule
"#,
        &["0 00000000 000000000000000000000000000000000 0000000000000000000000000000000000000000000000000000000000000000 00000000000000000000000000000000000000000000000000000000000000000 0000 0000"],
    );
}

/// a packed struct member, a class property, an array, dynamic array, queue and associative element, a static and an automatic function result, a task output, a block local and a generate-block variable. Verilator 5.054 (Icarus Verilog 13.0 refuses a type name as an expression in the cell).
#[test]
fn a03_every_host_of_the_type() {
    pin(
        r#"module top;
  typedef enum bit [1:0] {IDLE, RUN, DONE} E;
  typedef struct packed { E e; bit [1:0] q; } sp_t;
  class K; E p; endclass
  sp_t sp; K k; E arr [2]; E da []; E q [$]; E aa [int]; E o1, o2;
  function E fs(); endfunction
  function automatic E fa(); endfunction
  function E fl(); E l; return l; endfunction
  task automatic ta(output E o); endtask
  task ts(output E o); endtask
  generate if (1) begin : g E v; end endgenerate
  initial begin
    E loc;
    k = new; da = new[2]; q.push_back(E'(0));
    ta(o1); ts(o2);
    $display("%b %b %b %b", sp, k.p, arr[1], da[1]);
    $display("%b %b %b %b %b", q[0], aa[3], fs(), fa(), fl());
    $display("%b %b %b %b", o1, o2, loc, g.v);
  end
endmodule
"#,
        &["0000 00 00 00", "00 00 00 00 00", "00 00 00 00"],
    );
}

/// the base named by a typedef, an alias of the enum and an enum of a package. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn a04_typedef_base_alias_and_package() {
    pin(
        r#"package pk;
  typedef bit [2:0] b3_t;
  typedef enum b3_t {P0, P1} pe_t;
  pe_t pv;
endpackage
module top;
  typedef bit [1:0] b_t;
  typedef enum b_t {IDLE, RUN} E;
  typedef E E2;
  E e; E2 e2; pk::pe_t pe;
  initial begin pk::pe_t t; t = pk::pv; $display("%b %b %b %b %s", e, e2, pe, pk::pv, t.name()); end
endmodule
"#,
        &["00 00 000 000 P0"],
    );
}

/// `enum logic` and `enum reg` start at x, `enum int` at 0, `enum byte` at 0, `enum integer` at x. Icarus Verilog 13.0 prints these; Verilator prints the 4-state ones as 0 (its model is 2-state).
#[test]
fn a05_four_state_and_atom_bases_keep_their_start() {
    pin(
        r#"module top;
  typedef enum logic [1:0] {L0, L1} el_t;
  typedef enum reg [1:0] {R0, R1} er_t;
  typedef enum int {I0, I1} ei_t;
  typedef enum byte {Y0, Y1} ey_t;
  typedef enum integer {G0, G1} eg_t;
  el_t l; er_t r; ei_t i; ey_t y; eg_t g;
  initial $display("%b %b %b %b %b", l, r, i, y, g);
endmodule
"#,
        &["xx xx 00000000000000000000000000000000 00000000 xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"],
    );
}

/// a cast to the enum still lowers, and an x bit written into it reads 0 (the 3-bit value 1x1 becomes 101). Verilator 5.054 (Icarus Verilog 13.0 stops on the cast of the x literal).
#[test]
fn a06_casts_and_an_x_written_into_the_enum() {
    pin(
        r#"module top;
  typedef enum bit [2:0] {A, B, C, D} E;
  typedef bit [2:0] b3_t;
  typedef enum b3_t {P, Q} F;
  E e; F f; bit [2:0] raw;
  initial begin
    raw = 3'b010;
    e = E'(raw); f = F'(1);
    $display("%b %s %b %s", e, e.name(), f, f.name());
    e = E'(3'b1x1); $display("%b", e);
    e = E'(raw + 1); $display("%b %s", e, e.name());
  end
endmodule
"#,
        &["010 C 001 Q", "101", "011 D"],
    );
}

/// `always_comb` over `s == IDLE` sees the start value 0 and takes the first branch. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn a07_a_reader_of_the_start_value() {
    pin(
        r#"module top;
  typedef enum bit [1:0] {IDLE, RUN, DONE} E;
  E s;
  int n;
  always_comb n = (s == IDLE) ? 10 : 20;
  initial begin
    #1 $display("%0d", n);
    s = DONE; #1 $display("%0d %b", n, s);
  end
endmodule
"#,
        &["10", "20 10"],
    );
}

/// a base whose width is a parameter of the module, 3 and 5 bits: the cast to the enum lowers in each instance. Icarus Verilog 13.0 = Verilator 5.054.
#[test]
fn a08_a_cast_to_a_base_whose_width_is_a_parameter() {
    pin(
        r#"module top;
  sub #(.W(3)) u3(); sub #(.W(5)) u5();
endmodule
module sub #(parameter int W = 2);
  typedef enum bit [W-1:0] {A, B, C} E;
  E e; logic [W:0] raw;
  initial begin
    raw = 2; e = E'(raw); if (W == 5) #1;
    $display("%0d %b %s", W, e, e.name());
    e = E'(raw + 1'b1 + (1 << W)); $display("%0d %b", W, e);
  end
endmodule
"#,
        &["3 010 C", "3 011", "5 00010 C", "5 00011"],
    );
}

/// a cast to a 2-state vector type that is no enum is refused: the size cast an enum takes would keep the x. Icarus Verilog 13.0 = Verilator 5.054 run it and print 101 (6.24.1, 6.11.2).
#[test]
fn a09_a_cast_to_a_two_state_vector_type_is_refused() {
    for be in ["native", "vm", "interp"] {
        let (lines, err, code) = run_on(
            r#"module top;
  typedef bit [2:0] b3_t;
  logic [2:0] l;
  initial begin l = b3_t'(3'b1x1); $display("%b", l); end
endmodule
"#,
            be,
        );
        assert_ne!(code, 0, "{be}: {lines:?}");
        assert!(lines.is_empty(), "{be}: {lines:?}");
        assert!(err.contains("typedef/class cast"), "{be}: {err}");
    }
}
