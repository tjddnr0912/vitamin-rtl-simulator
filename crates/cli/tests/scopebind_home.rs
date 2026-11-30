//! §5.2 Q-SCOPEBIND B1-0: the PARSED home designs (plan 12 section H). Each design is text run
//! through the debug `vita`, so the scoped-set certifies (C-USES, C-KINDS, C-RTN, C-ENUM, PA, and
//! Q-LEXWALK's C-COLL / C-DECLS) run at their own sites on the tree the parser makes. Each test
//! asserts exit code 0, the design's output line and no `certify failed` line on stderr. Which rows
//! a design populates is NOT asserted here (the spike measured it ; the hand-built values of
//! elaborate's src/tests/lexwalk.rs are what HT-COVER counts).
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run(src: &str) -> (String, String, Option<i32>) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_sbhome_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("t.sv");
    std::fs::write(&f, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg(f.to_str().unwrap())
        .current_dir(&d)
        .output()
        .expect("run vita");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

fn check(src: &str, line: &str) {
    let (out, err, code) = run(src);
    assert_eq!(code, Some(0), "exit code ; stderr:\n{err}");
    assert!(
        out.lines().any(|l| l == line),
        "no output line `{line}`:\n{out}"
    );
    assert!(!err.contains("certify failed"), "a certify failed:\n{err}");
}

/// NetVarDecl.class_type (IEEE 8.4).
#[test]
fn a_class_typed_block_declaration() {
    check(
        "class C; int x; endclass
module t;
  initial begin
    begin : b
      C c;
      c = new;
      c.x = 3;
      $display(\"%0d\", c.x);
    end
    $finish;
  end
endmodule
",
        "3",
    );
}

/// RandomizeWithExpr.name, two segments (IEEE 18.7).
#[test]
fn a_randomize_with_expression() {
    check(
        "class P; rand bit [3:0] x; endclass
module t;
  P p; int ok;
  initial begin
    p = new;
    ok = p.randomize() with { x < 5; };
    $display(\"%0d %0d\", ok, p.x < 5);
    $finish;
  end
endmodule
",
        "1 1",
    );
}

/// Stmt::RandomizeWith.name, two segments (IEEE 18.7).
#[test]
fn a_randomize_with_statement() {
    check(
        "class P; rand bit [3:0] x; endclass
module t;
  P p;
  initial begin
    p = new;
    p.randomize() with { x > 2; };
    $display(\"%0d\", p.x > 2);
    $finish;
  end
endmodule
",
        "1",
    );
}

/// Sequence::Instance.name (IEEE 16.12, 16.14.6).
#[test]
fn a_property_instance_in_an_assertion() {
    check(
        "module t;
  logic clk = 0, a = 1, b = 1, c = 1;
  always #1 clk = ~clk;
  property p1; @(posedge clk) a |-> c; endproperty
  always @(posedge clk) begin
    assert property (p1);
  end
  initial #20 $finish;
endmodule
",
        "simulation ended (Finish) at time 20",
    );
}

/// Stmt::EventTrigger.name (IEEE 15.5.1).
#[test]
fn an_event_trigger() {
    check(
        "module t;
  event ev;
  initial begin
    #1 -> ev;
    #1 $finish;
  end
  always @(ev) $display(\"ev\");
endmodule
",
        "ev",
    );
}

/// TfPort.shape_param (IEEE 6.20.3, 13.4).
#[test]
fn a_tf_port_of_a_parameter_type() {
    check(
        "module m #(parameter type T = logic [7:0]) ();
  function automatic T f(input T a);
    return a;
  endfunction
  T v;
  initial begin
    v = f(8'h5a);
    $display(\"%h\", v);
    $finish;
  end
endmodule
module t; m u(); endmodule
",
        "5a",
    );
}
