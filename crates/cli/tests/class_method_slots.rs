//! The frame slots a class method needs, as a function or task of a module has them: the `case`
//! scrutinee temporary, loop variables, `repeat` counters and concatenation targets. `case (nxt())`
//! in a method called `nxt()` again for every label, and a loop variable in a method was refused.
//! Pinned on native, vm and interp. Oracles: Icarus Verilog 13.0 `-g2012`, Verilator 5.054.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_on(src: &str, backend: &str) -> (Vec<String>, String, i32) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_cms_{backend}_{}_{n}", std::process::id()));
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

/// `case (nxt())` in a class method (function, task, derived class) calls nxt() once, not once per label (12.5). Verilator 5.054; Icarus Verilog 13.0 refuses the derived-class call of a base method.
#[test]
fn b01_case_scrutinee_of_a_method_is_evaluated_once() {
    pin(
        r#"class C; int n;
  function int nxt(); n++; return n; endfunction
  function int pick(); case (nxt()) 3: return 30; 2: return 20; 1: return 10; default: return 99; endcase endfunction
  task tpick(); case (nxt()) 3: n += 300; 2: n += 200; 1: n += 100; default: n += 1000; endcase endtask
endclass
class D extends C; function int dpick(); case (nxt()) 2: return 2; 1: return 1; default: return 9; endcase endfunction endclass
module top; C c; D d; int r;
  initial begin c = new; r = c.pick(); $display("%0d %0d", r, c.n);
    c.n = 0; c.tpick(); $display("%0d", c.n);
    d = new; r = d.dpick(); $display("%0d %0d", r, d.n); end
endmodule
"#,
        &["10 1", "101", "1 1"],
    );
}

/// a `for (int i ...)` variable, sibling block locals, a runtime `repeat`, a concatenation target and a `case` inside a loop in a class method. Verilator 5.054 (Icarus Verilog 13.0 does not run the class method that writes a concatenation target).
#[test]
fn b02_locals_of_a_class_method() {
    pin(
        r#"class C; int n; int r; logic [7:0] h, l;
  function int sumloop(); int s; for (int i = 0; i < 4; i++) s += i; return s; endfunction
  function int nested(); int s; for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) s += i * j; return s; endfunction
  function int blocks(); int s; begin int t; t = 5; s += t; end begin int t; t = 7; s += t; end return s; endfunction
  function int rep(int k); int s; repeat (k) s += 2; return s; endfunction
  function int cat(); {h, l} = 16'h12ab; return h + l; endfunction
  task tloop(); for (int i = 0; i < 3; i++) n += i; endtask
  task trep(int k); repeat (k) n++; endtask
  function int nxt(); n++; return n; endfunction
  function int loopcase(); int s; for (int i = 0; i < 3; i++) case (nxt()) 1: s += 1; 2: s += 20; default: s += 300; endcase return s; endfunction
endclass
class D extends C; function int dsum(); int s; for (int i = 1; i <= 3; i++) s += i; return s; endfunction endclass
module top; C c; D d; int r;
  initial begin c = new; d = new;
    $display("%0d %0d %0d %0d %0d", c.sumloop(), c.nested(), c.blocks(), c.rep(3), c.cat());
    c.tloop(); $display("%0d", c.n); c.n = 0; c.trep(5); $display("%0d", c.n);
    c.n = 0; $display("%0d %0d", c.loopcase(), c.n); $display("%0d", d.dsum()); end
endmodule
"#,
        &["6 9 12 6 189", "3", "5", "321 3", "6"],
    );
}
