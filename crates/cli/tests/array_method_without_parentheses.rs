//! An array method with a `with` clause and no argument list:
//! `r = q.find with (item > 2);` (IEEE 1800-2017 7.12, A.8.2:
//! `array_method_name { attribute_instance } [ ( list_of_arguments ) ]
//! [ with ( expression ) ]`, the list is optional).
//!
//! It was E2002 "expected ';', found identifier 'with'". The parser builds the node
//! that `q.find() with (…)` builds, so every program here is run in both spellings,
//! on all three back ends, and both must print the pinned lines.
//!
//! Oracle: Verilator 5.052 `--binary --timing` prints the same lines for every
//! program that runs here, except the fixed array with a negative low index (named at
//! its test). Icarus 13 has no `with` clause.

use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn vita(src: &str, backend: &str) -> Output {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_noparen_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend])
        .arg(&path)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    out
}

/// `src` spells every method without parentheses. Run it as written and with `()`
/// put before each `with`.
fn both_spellings(src: &str, want: &str) {
    let parens = src.replace(" with (", "() with (");
    assert_ne!(src, parens, "the program has no `with` clause");
    for text in [src, parens.as_str()] {
        for backend in ["native", "interp", "vm"] {
            let out = vita(text, backend);
            assert!(
                out.status.success(),
                "expected exit 0 on {backend} for\n{text}\ngot:\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let stdout = String::from_utf8_lossy(&out.stdout);
            let got: Vec<&str> = stdout
                .lines()
                .filter(|l| !l.starts_with("simulation ended"))
                .collect();
            let want: Vec<&str> = want.lines().collect();
            assert_eq!(got, want, "backend {backend} for\n{text}");
        }
    }
}

/// The refusal's text, which must hold `needle`.
fn refused(src: &str, needle: &str) {
    let out = vita(src, "native");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "for\n{src}\ngot:\n{err}");
    assert!(err.contains(needle), "no `{needle}` in:\n{err}");
}

fn on_queue(body: &str) -> String {
    format!(
        "module top; int q[$] = '{{5,1,9,3,9}}; int r[$]; int s;\n\
         initial begin {body} end\nendmodule\n"
    )
}

#[test]
fn every_find_locator() {
    for (m, want) in [
        ("find", "5 9 3 9 |4\n"),
        ("find_index", "0 2 3 4 |4\n"),
        ("find_first", "5 |1\n"),
        ("find_last", "9 |1\n"),
        ("find_first_index", "0 |1\n"),
        ("find_last_index", "4 |1\n"),
    ] {
        let body = format!(
            "r = q.{m} with (item > 2); \
             foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());"
        );
        both_spellings(&on_queue(&body), want);
    }
}

/// `and`, `or` and `xor` are keywords, so the name after the dot is not an identifier.
#[test]
fn every_reduction() {
    for (m, want) in [
        ("sum", "32\n"),
        ("product", "4800\n"),
        ("and", "0\n"),
        ("or", "14\n"),
        ("xor", "0\n"),
    ] {
        let body = format!("s = q.{m} with (item + 1); $display(\"%0d\", s);");
        both_spellings(&on_queue(&body), want);
    }
}

/// The clause binds to the method and not to the expression around it.
#[test]
fn a_reduction_inside_an_expression() {
    both_spellings(
        &on_queue(
            "if (1 + q.sum with (item) * 2 == 55) $display(\"yes\");\n\
             s = q.sum with (item) > 3 ? q.sum with (item + 1) : 0; $display(\"%0d\", s);\n\
             $display(\"%0d %0d\", q.sum with (item > 2 ? 1 : 0), -q.sum with (item));\n\
             s = q.sum with (item + q.sum with (item)); $display(\"%0d\", s);",
        ),
        "yes\n32\n4 -27\n162\n",
    );
}

#[test]
fn the_other_receivers_and_the_index() {
    both_spellings(
        "module top; int d[]; int m[int]; int q[$] = '{5,1,9,3,9}; int r[$];\n\
         initial begin\n\
           d = new[3]; d = '{4,7,2}; r = d.find with (item < 5); $display(\"%0d %0d %0d\", r.size(), r[0], r[1]);\n\
           m[3] = 30; m[8] = 80; r = m.find_index with (item > 40); $display(\"%0d %0d\", r.size(), r[0]);\n\
           r = q.find with (item.index > 2); $display(\"%0d %0d %0d\", r.size(), r[0], r[1]);\n\
         end endmodule\n",
        "2 4 2\n1 8\n2 3 9\n",
    );
    both_spellings(
        "module top; int a[3] = '{1,2,3}; int s; assign s = a.sum with (item * 2);\n\
         initial #1 $display(\"%0d\", s); endmodule\n",
        "12\n",
    );
}

/// 4 * -1 + 7 * 0 + 2 * 1. Hand-IEEE (7.12.4: `item.index` is the index of the
/// element): Verilator 5.052 prints 0.
#[test]
fn a_fixed_array_with_a_negative_low_index() {
    both_spellings(
        "module top; int a[-1:1] = '{4,7,2}; int s;\n\
         initial begin s = a.sum with (item * item.index); $display(\"%0d\", s); end endmodule\n",
        "-2\n",
    );
}

/// What stays refused: no method before the clause, an unknown method, `find` with
/// no clause at all, and a brace after an array method.
#[test]
fn what_is_not_a_method_call_stays_refused() {
    refused(
        &on_queue("r = q with (item > 2);"),
        "expected ';', found identifier 'with'",
    );
    refused(&on_queue("r = q.foo with (item > 2);"), "VITA-E3009");
    refused(&on_queue("r = q.find;"), "VITA-E3010");
    refused(&on_queue("r = q.find with {item > 2};"), "VITA-E2002");
}
