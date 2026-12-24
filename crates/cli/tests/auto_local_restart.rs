//! An `automatic` local of a static task or void function starts anew each time control enters its
//! block.
//!
//! IEEE 1800-2017 6.21: "automatic variables [...] are initialized on each entry to the" block ; one
//! without an initial value has its type's default then (Table 6-7). A local without `automatic`
//! keeps its one value (13.3.2).
//!
//! `want` is what verilator 5.054 prints ; iverilog 13.0 refuses `automatic` in a static task. A
//! 4-state variable is x by Table 6-7 where verilator prints 0: such a shape says so.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

/// `(what, source, what is printed)`.
type Shape = (&'static str, &'static str, &'static [&'static str]);

static NEXT: AtomicU64 = AtomicU64::new(0);

fn check(shapes: &[Shape]) {
    for (what, src, want) in shapes {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vita_alr_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("t.sv"), src).unwrap();
        for backend in ["native", "interp"] {
            let out = Command::new(env!("CARGO_BIN_EXE_vita"))
                .args(["--backend", backend, "t.sv"])
                .current_dir(&d)
                .output()
                .expect("run vita");
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            assert!(out.status.success(), "{what}, {backend}: {err}");
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            let got: Vec<&str> = (text.lines())
                .filter(|l| !l.starts_with("simulation ") && !l.starts_with("errors="))
                .collect();
            assert_eq!(got, *want, "{what}, {backend}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn beside_a_static_local_in_one_task() {
    check(&[
        (
            "module task: the static local counts on, the automatic one starts anew",
            "module top;
 task t(input int n); int s = 10; automatic int a = 10; int u; automatic int v; s += n; a += n; u += n; v += n; $display(\"%0d %0d %0d %0d\", s, a, u, v); endtask
 initial begin t(1); t(2); #1 t(3); end
endmodule",
            &["11 11 1 1", "13 12 3 2", "16 13 6 3"],
        ),
        (
            "in a loop's block",
            "module top;
 task t(input int n); for (int i = 0; i < n; i++) begin int q = 5; automatic int b = 5; q++; b++; $display(\"%0d %0d\", q, b); end endtask
 initial begin t(2); t(1); end
endmodule",
            &["6 6", "7 6", "8 6"],
        ),
        (
            "package task and generate-block task",
            "package p; task t(input int n); int s = 1; automatic int a = 1; s += n; a += n; $display(\"p %0d %0d\", s, a); endtask endpackage
module top; import p::*;
 generate for (genvar g = 0; g < 2; g++) begin : gg
  task gt(input int n); int s = g; automatic int a = g; s += n; a += n; $display(\"g%0d %0d %0d\", g, s, a); endtask
  initial begin #(g + 5) gt(2); gt(3); end
 end endgenerate
 initial begin t(1); t(2); end
endmodule",
            &["p 2 2", "p 4 3", "g0 2 2", "g0 5 3", "g1 3 3", "g1 6 4"],
        ),
    ]);
}

#[test]
fn the_initial_value_at_each_entry() {
    check(&[
        (
            "it reads a formal, a local before it, the loop's variable, a function's result",
            "module top; int g = 3; function automatic int ff(input int z); g++; return z + g; endfunction
 task t(input int n);
  automatic int a = n; automatic int b = a + 1; automatic int c = ff(b), d = c + 1, e;
  e += d; $display(\"%0d %0d %0d %0d %0d\", a, b, c, d, e); a = 50;
  for (int i = 0; i < 2; i++) begin automatic int x = i + a, y = x * 2; $display(\" %0d %0d\", x, y); x = 0; end
 endtask
 initial begin t(1); t(2); end
endmodule",
            &[
                "1 2 6 7 7", " 50 100", " 51 102", "2 3 8 9 9", " 50 100", " 51 102",
            ],
        ),
        (
            "an array, a string, a real, a value that reads its own local",
            "module top;
 task t(input int n); automatic int v [0:3] = '{4,5,6,7}; automatic string s = \"ab\"; automatic real r = n / 2; automatic int me = me + 1;
  $display(\"%0d %0d %s %0.2f %0d\", v[0], v[3], s, r, me); v[0] = 9; v[3] += n; s = {s, \"x\"}; r += 0.25; endtask
 initial begin t(3); t(5); end
endmodule",
            &["4 7 ab 1.00 1", "4 7 ab 2.00 1"],
        ),
        (
            "the declaration of a fork",
            "module top;
 task f(input int n); for (int i = 0; i < n; i++) begin fork automatic int k = i * 2; $display(\"%0d\", k); join end endtask
 initial begin f(3); f(2); end
endmodule",
            &["0", "2", "4", "0", "2"],
        ),
    ]);
}

#[test]
fn the_default_at_each_entry() {
    check(&[
        (
            "2-state, real and string ; one of a 16-element array",
            "module top;
 task t(input int n); automatic bit [70:0] w; automatic real r; automatic string s; automatic int m [0:15]; automatic int k [2:4]; int sum;
  w += n; r += 0.5; s = {s, \"k\"}; for (int i = 0; i < n; i++) m[i * 3] += i; k[4] += n; sum = 0; foreach (m[i]) sum += m[i];
  $display(\"%0d %0.1f %s %0d %0d\", w, r, s, sum, k[4]); endtask
 initial begin t(5); t(4); end
endmodule",
            &["5 0.5 k 10 5", "4 0.5 k 6 4"],
        ),
        (
            "4-state: x (verilator 0), also where only one arm writes it",
            "module top;
 task t(input int n); automatic logic [3:0] v; automatic logic [3:0] a [0:1]; if (n[0]) begin v = n; a[1] = n; end $display(\"%b %b\", v, a[1]); endtask
 initial begin t(1); t(2); t(3); end
endmodule",
            &["0001 0001", "xxxx xxxx", "0011 0011"],
        ),
        (
            "read by a later initial value, before the first write",
            "module top;
 task t(input int n); automatic int a; automatic int b = a + n; a = 7; $display(\"%0d %0d\", a, b); endtask
 initial begin t(1); t(2); end
endmodule",
            &["7 1", "7 2"],
        ),
        (
            "a block inside writes a local of the same name",
            "module top;
 task t(input int n); automatic int x; begin automatic int x; x = 9; end for (int i = 0; i < 2; i++) begin automatic int x; x++; $display(\"i %0d\", x); end $display(\"%0d\", x); x = n; endtask
 initial begin t(1); t(2); end
endmodule",
            &["i 1", "i 1", "0", "i 1", "i 1", "0"],
        ),
        (
            "an unpacked struct that a call reads whole",
            "module top; typedef struct { int x; int y; } st;
 task show(input int k, input st s); $display(\"%0d %0d %0d\", k, s.x, s.y); endtask
 task io(inout st s); $display(\"io %0d %0d\", s.x, s.y); s.x = 3; endtask
 task t(input int n); automatic st v; show(.s(v), .k(n)); v.x = n; v.y = n; endtask
 task t2(input int n); automatic st v; io(v); v.x = n; v.y = n; endtask
 initial begin t(1); t(2); t2(1); t2(2); end
endmodule",
            &["1 0 0", "2 0 0", "io 0 0", "io 0 0"],
        ),
        (
            "two blocks that declare one name",
            "module top;
 task t(input int n); automatic int x = n; begin automatic int x; x += 5; $display(\"i %0d\", x); x = 99; end begin automatic int x = 40; x++; $display(\"j %0d\", x); end begin automatic int q; q++; $display(\"q %0d\", q); end begin automatic int q; q += 2; $display(\"q %0d\", q); end $display(\"%0d\", x); x = 0; endtask
 initial begin t(1); t(2); end
endmodule",
            &["i 5", "j 41", "q 1", "q 2", "1", "i 5", "j 41", "q 1", "q 2", "2"],
        ),
    ]);
}

#[test]
fn after_a_jump_and_in_a_nested_call() {
    check(&[
        (
            "`disable`, `return`, `break`, `continue`",
            "module top;
 task t(input int n); automatic int s;
  begin : blk automatic int c; for (int i = 0; i < 9; i++) begin automatic int d; d += i; c += d; if (i == n) disable blk; if (i == 7) return; end end
  begin automatic int c = 5; c += n; s += c; if (n > 1) begin $display(\"ret %0d\", s); return; end end
  $display(\"s %0d\", s); endtask
 task u(input int n); for (int i = 0; i < 5; i++) begin automatic int d; d += i; if (i == 1) continue; if (i == n) break; $display(\"d %0d\", d); end endtask
 initial begin t(1); t(2); t(8); t(0); u(3); end
endmodule",
            &["s 6", "ret 7", "s 5", "d 0", "d 2"],
        ),
        (
            "a static task that calls another one, and an automatic task that does",
            "module top;
 task in(input int n, output int o); automatic int c; repeat (n) c++; o = c; endtask
 task mid(input int n, output int o); automatic int s; for (int i = 0; i < n; i++) begin automatic int l; in(i + 1, l); s += l; end o = s; endtask
 task s1(input int a, output int o); automatic int acc; for (int i = 0; i < a; i++) begin automatic int h = i; h++; acc += h; end o = acc; endtask
 task automatic au(input int a); int o; s1(a, o); $display(\"au %0d\", o); endtask
 int q; initial begin mid(2, q); $display(\"%0d\", q); mid(3, q); $display(\"%0d\", q); au(2); au(3); end
endmodule",
            &["3", "6", "au 3", "au 6"],
        ),
        (
            "a void function called by two always_comb",
            "module top; logic [3:0] a, b; int x, y;
 function void cnt(input logic [3:0] v, output int o); automatic int k; for (int i = 0; i < 4; i++) if (v[i]) k++; o = k; endfunction
 always_comb cnt(a, x);
 always_comb cnt(b, y);
 initial begin a = 3; b = 7; #1 $display(\"%0d %0d\", x, y); a = 1; #1 $display(\"%0d %0d\", x, y); b = 15; #1 $display(\"%0d %0d\", x, y); end
endmodule",
            &["2 3", "1 3", "1 4"],
        ),
    ]);
}

#[test]
fn past_every_way_out_that_skips_the_write() {
    check(&[(
        "`break`, `continue`, `disable` of a block around it, `return`",
        "module top;
 task b(input int n); automatic int a; do begin if (n == 0) break; a = n; end while (0); $display(\"b %0d\", a); endtask
 task c(input int n); automatic int a; begin for (int i = 0; i < 3; i++) begin if (i >= n) continue; a = i + 5; end end $display(\"c %0d\", a); endtask
 task d(input int n); automatic int a; begin : k if (n == 0) disable k; a = n; end $display(\"d %0d\", a); endtask
 task r(input int n); for (int i = 0; i < 1; i++) begin automatic int a; if (n == 1) return; a += n; $display(\"r %0d\", a); end endtask
 initial begin b(2); b(0); c(2); c(0); d(2); d(0); r(2); r(1); r(3); end
endmodule",
        &["b 2", "b 0", "c 6", "c 0", "d 2", "d 0", "r 2", "r 3"],
    )]);
}

#[test]
fn shapes_that_only_the_default_write_makes_right() {
    check(&[
        (
            "the local of a fork, without an initial value",
            "module top;
 task t(input int n); fork automatic int k; begin k += n; $display(\"%0d\", k); end join endtask
 initial begin t(1); t(2); t(3); end
endmodule",
            &["1", "2", "3"],
        ),
        (
            "the last element of an array",
            "module top;
 task t(input int n); automatic int m [0:15]; automatic int w [2]; automatic byte d [3][5]; m[0] += n; m[15] += n; w[1] += n; d[2][4] += n; $display(\"%0d %0d %0d %0d\", m[0], m[15], w[1], d[2][4]); endtask
 initial begin t(1); t(2); end
endmodule",
            &["1 1 1 1", "2 2 2 2"],
        ),
        (
            "blocks that come after a call of another static task, in a process and in a frame",
            "module top;
 task in(input int n); for (int i = 0; i < n; i++) begin automatic int h; h += n; $display(\"in %0d\", h); end endtask
 task t(input int n); in(1); begin automatic int k; k += n; $display(\"k %0d\", k); end for (int i = 0; i < 2; i++) begin automatic int z; z++; $display(\"z %0d\", z); end endtask
 task automatic a(input int n); in(n); t(n); endtask
 initial begin t(1); t(2); a(2); a(1); end
endmodule",
            &[
                "in 1", "k 1", "z 1", "z 1", "in 1", "k 2", "z 1", "z 1", "in 2", "in 2", "in 1",
                "k 2", "z 1", "z 1", "in 1", "in 1", "k 1", "z 1", "z 1",
            ],
        ),
    ]);
}

/// An entry writes no large array element by element: 200,000 calls stay inside the limit of steps that a
/// run has between two time controls. Its other locals start anew.
#[test]
fn a_large_array_costs_no_steps() {
    check(&[(
        "256 elements, 200,000 calls",
        "module top; int sum = 0;
 task crc(input int n); automatic byte unsigned w [0:255]; automatic int c; for (int i = 0; i < 4; i++) w[i] = n + i; for (int i = 0; i < 4; i++) c += w[i]; sum += c; endtask
 initial begin for (int k = 0; k < 200000; k++) crc(k); $display(\"sum %0d\", sum); end
endmodule",
        &["sum 101975808"],
    )]);
}

/// The `iff` of an event reads the local, before the block has written it.
#[test]
fn a_local_that_the_iff_of_an_event_reads() {
    check(&[(
        "iff",
        "module top; bit clk = 0; always #5 clk = ~clk;
 task t(input int n); automatic int k; @(posedge clk iff k == 0) $display(\"%0t n %0d\", $time, n); k = 1; endtask
 initial begin t(1); t(2); $display(\"end\"); $finish; end
 initial #100 $finish;
endmodule",
        &["5 n 1", "15 n 2", "end"],
    )]);
}

/// The other side of it, a known wrong answer (`static-task-auto-local` in the ledger): the large array keeps
/// what the last call left, verilator 5.054 prints `1 1 | 2 2`. Its other locals start anew.
#[test]
fn a_large_array_keeps_its_value_still() {
    check(&[(
        "17 elements",
        "module top;
 task t(input int n); automatic int m [0:16]; automatic int c; m[16] += n; c += n; $display(\"%0d %0d\", m[16], c); endtask
 initial begin t(1); t(2); end
endmodule",
        &["1 1", "3 2"],
    )]);
}
