//! A routine's body reads a module variable from the store the run writes, on every back end:
//! in the index of a write to its own local, and in the arguments of a severity message.
//!
//! The native back end keeps the module's variables in a store of its own. The write of a frame's
//! slot evaluated its index against the engine's store, which a native run never writes, so
//! `a[m] = k` wrote bit or element 0 ; `$info`, `$warning` and `$error` in a function printed 0.
//!
//! `want` is what iverilog 13.0 and verilator 5.054 print, except where a test says otherwise.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The lines of stdout and of stderr of `src` on one back end.
fn run(src: &str, backend: &str) -> (Vec<String>, Vec<String>) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_fwi_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend, "t.sv"])
        .current_dir(&d)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_dir_all(&d);
    let lines = |b: &[u8]| -> Vec<String> {
        (String::from_utf8_lossy(b).lines())
            .filter(|l| !l.starts_with("simulation "))
            .map(str::to_string)
            .collect()
    };
    (lines(&out.stdout), lines(&out.stderr))
}

fn check(src: &str, want: &[&str]) {
    for backend in ["native", "interp", "vm"] {
        assert_eq!(run(src, backend).0, want, "{backend}");
    }
}

#[test]
fn the_index_of_a_local_reads_the_running_module_variable() {
    check(
        r#"package pk; int pm = 0; endpackage
module top;
 import pk::*;
 int m = 0; int r;
 function automatic int fm(input int x); return m + x; endfunction
 task automatic w(input int k); if (k > 100000) #5; endtask
 task automatic bitw(input int k, output int r); logic [7:0] a; a = 0; a[m] = k; r = a; w(k); endtask
 task automatic part(input int k, output int r); logic [15:0] a; a = 0; a[m +: 3] = k; a[m + 9 -: 2] = k; r = a; w(k); endtask
 task automatic elem(input int k, output int r); logic [7:0] a [0:3]; for (int i = 0; i < 4; i++) a[i] = 0; a[pm] = k; a[fm(1)][m] = 1; a[m]++; r = {a[3], a[2], a[1], a[0]}; w(k); endtask
 task automatic pack2(input int k, output int r); logic [3:0][7:0] a; a = 0; a[top.m] = k; a[m] ^= 5; r = a; w(k); endtask
 task automatic late(input int k, output int r); logic [7:0] a; a = 0; #2 a[m] = k; #2 a[m] = k; r = a; endtask
 task automatic rec(input int n, output int r); logic [7:0] a; int t; a = 0; a[m + n] = 1; t = 0; if (n > 0) rec(n - 1, t); r = t * 256 + a; w(n); endtask
 initial begin
  #1 m = 2; pm = 2;
  bitw(1, r); $display("bit %0h", r); part(5, r); $display("part %0h", r); elem(9, r); $display("elem %0h", r);
  pack2(9, r); $display("pack2 %0h", r); rec(2, r); $display("rec %0h", r);
  m = 1; pm = 1;
  bitw(1, r); $display("bit %0h", r); part(5, r); $display("part %0h", r); elem(9, r); $display("elem %0h", r);
  pack2(9, r); $display("pack2 %0h", r); rec(2, r); $display("rec %0h", r);
  fork late(1, r); #3 m = 5; join $display("late %0h", r);
 end
endmodule"#,
        &[
            "bit 4",
            "part 414",
            "elem 40a0000",
            "pack2 c0000",
            "rec 40810",
            "bit 2",
            "part 20a",
            "elem 20a00",
            "pack2 c00",
            "rec 20408",
            "late 22",
        ],
    );
}

/// The statement's effect (a pop, a scan, a cast) runs before the index is read, so the index sees
/// what it changed. iverilog 13.0 has no `$cast`: the last shape is verilator's.
#[test]
fn the_index_is_read_after_the_effect_of_the_right_side() {
    check(
        r#"module top;
  int q[$];
  task automatic t;
    int a[8]; int n;
    for (int k=0;k<8;k++) a[k]=0;
    q.push_back(11); q.push_back(22); q.push_back(33);
    while (q.size() > 0) a[q.size()] = q.pop_front();
    $display("A %0d %0d %0d %0d", a[0],a[1],a[2],a[3]);
  endtask
  initial t;
endmodule"#,
        &["A 33 22 11 0"],
    );
    check(
        r#"module top;
  task automatic t;
    int a[8]; int i; int r;
    for (int k=0;k<8;k++) a[k]=-1;
    i = 1;
    a[i] = $sscanf("5","%d",i);
    $display("B %0d %0d %0d i=%0d", a[1],a[5],a[0],i);
  endtask
  initial t;
endmodule"#,
        &["B -1 1 -1 i=5"],
    );
    check(
        r#"module top;
  int n; int q[$];
  task automatic t;
    logic [7:0] a;
    a = 0; q.push_back(1); q.push_back(1); q.push_back(1);
    a[q.size()] = q.pop_back();
    a[q.size()+3] = q.pop_front();
    $display("F %b", a);
  endtask
  initial begin t; #1 $finish; end
endmodule"#,
        &["F 00010100"],
    );
    check(
        r#"module top;
  task automatic t;
    logic [7:0] ok; int i;
    ok = 0; i = 1;
    ok[i] = $cast(i, 4);
    $display("H %b i=%0d", ok,i);
  endtask
  initial t;
endmodule"#,
        &["H 00010000 i=4"],
    );
}

/// IEEE 1800-2017 7.4.6 and 11.5.1: a write at an x or out-of-range index is dropped, of a
/// part-select only the bits outside. `want` is iverilog's ; verilator has no x and wraps.
#[test]
fn an_unknown_or_out_of_range_index_drops_the_write() {
    check(
        r#"module top;
 logic [31:0] m = 0; int r;
 task automatic v(input int k, output int r); logic [7:0] a; logic [7:0] b [0:3]; a = 0; for (int i = 0; i < 4; i++) b[i] = 0; a[m +: 4] = k; b[m] = k; $display("in"); r = a * 256 + b[0] + b[1] + b[2] + b[3]; endtask
 initial begin #1 m = 6; v(15, r); $display("%0h", r); m = 100; v(15, r); $display("%0h", r); m = 'x; v(15, r); $display("%0h", r); m = -2; v(15, r); $display("%0h", r); m = 1; v(15, r); $display("%0h", r); end
endmodule"#,
        &["in", "c000", "in", "0", "in", "0", "in", "0", "in", "1e0f"],
    );
}

/// The message, its place, its scope and its time are those of the interpreter.
#[test]
fn a_severity_message_reads_the_running_module_variable() {
    let src = r#"module top;
 int m = 0; int r;
 function automatic int f(input int k); if (k == 1) $info("i m=%0d k=%0d", m, k); if (k == 2) $warning("w m=%0d k=%0d", m, k); if (k == 3) $error("e m=%0d k=%0d", m, k); f = m; endfunction
 task automatic v(input int k, output int r); if (k == 1) $info("ti m=%0d", m); if (k == 2) $warning("tw m=%0d", m); if (k == 3) $error("te m=%0d", m); r = m; endtask
 initial begin for (int i = 1; i < 4; i++) begin #1 m = i * 7; r = f(i); v(i, r); end end
endmodule"#;
    let want = run(src, "interp").1;
    let said: Vec<&str> = (want.iter())
        .filter_map(|l| l.split("USER-").nth(1)?.split(" [in ").next())
        .collect();
    assert_eq!(
        said,
        [
            "INFO: i m=7 k=1",
            "INFO: ti m=7",
            "WARNING: w m=14 k=2",
            "WARNING: tw m=14",
            "ERROR: e m=21 k=3",
            "ERROR: te m=21",
        ]
    );
    for backend in ["native", "vm"] {
        assert_eq!(run(src, backend).1, want, "{backend}");
    }
}
