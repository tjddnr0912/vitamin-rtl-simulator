//! Which open genvars a routine's text is read without (IEEE 1800-2017 27.4, 23.9).
//!
//! A genvar of an open loop stands at the key of the scope around the loop, over a constant of the
//! same name there. Before the text of a routine is read, the loops that a name of the text can
//! reach are closed; the other loops stay as they are. Each program here reaches a genvar from the
//! text of a routine by a way that is not the plain one: if that loop stayed open, the name would
//! read the genvar.
use std::process::Command;

fn run(tag: &str, src: &str) -> (String, Option<i32>) {
    let d = std::env::temp_dir().join(format!("vita_plg_{}_{tag}", std::process::id()));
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
        out.status.code(),
    )
}

/// A port expression is the parent's text, read while the child's tables are the current ones.
/// The default of the parent's function reads the parent's `P`, not the genvar of the loop around
/// the child.
#[test]
fn a_port_expression_reads_the_parents_function_without_the_parents_loop() {
    let (out, code) = run(
        "port",
        "module child(input int a); initial #1 $display(\"%m a=%0d\", a); endmodule\n\
         module top;\n\
           localparam P = 70;\n\
           int v = 0;\n\
           function int f(input int k, input int d = P + v); f = d + k; endfunction\n\
           for (genvar P = 0; P < 2; P++) begin : g child u(.a(f(v))); end\n\
           initial #5 $finish;\n\
         endmodule\n",
    );
    assert_eq!(code, Some(0), "{out}");
    for line in ["top.g[0].u a=70", "top.g[1].u a=70"] {
        assert!(out.contains(line), "{out}");
    }
}

/// An element of an instance array is spelled `u[0]`, and the walk of a name goes on past such a
/// segment into the parent. `P` is declared nowhere the child's function may name it, so the
/// design is refused; the parent's loop around the array must not answer for it.
#[test]
fn a_parents_genvar_is_no_name_of_a_function_in_an_instance_array() {
    let (out, code) = run(
        "array",
        "module child; function int f(); return P; endfunction\n\
           initial #1 $display(\"%m fn=%0d\", f());\n\
         endmodule\n\
         module top;\n\
           for (genvar P = 0; P < 2; P++) begin : g child u[1:0] (); end\n\
           initial #5 $finish;\n\
         endmodule\n",
    );
    assert_eq!(code, Some(1), "{out}");
    assert!(!out.contains("fn="), "{out}");
}
