//! IEEE 1800-2017 7.12.1 and 7.12.4: over an associative array the index locators
//! (`find_index`, `find_first_index`, `find_last_index`, `unique_index`) and
//! `item.index` in a `with` clause answer the element's KEY, not its position, and
//! `item.index` has the key's type (an `int` for every other array).
//!
//! Before, both answered the 0-based position (a 32-bit `int`, cut at `i32::MAX`),
//! silently: `src.find_index() with (item > 5)` listed 1 2 3 4 5 for the keys
//! 3 12 100 ..., and a typed key (`[bit [11:0]]`, `[int unsigned]`) was refused.
//!
//! Every program runs on all three back ends and must print the same bytes.
//! Oracle: Verilator 5 `--binary --timing` prints the same lines for each program
//! here (a queue of the key's own type takes the index locators, as 7.12.1 wants),
//! except where a NEGATIVE key is listed or picked first: Verilator walks an
//! `int` key in unsigned order (-2 after 9), where 7.8.4 orders a signed key as
//! signed; those lines (`unique_index`, the task's `show(-9)`) are pinned to the
//! signed order. Icarus 13 has no associative locators.

use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn run_full(src: &str, backend: &str) -> (String, String, bool) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("vita_aaidx_{}_{n}.sv", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .args(["--backend", backend])
        .arg(&path)
        .output()
        .expect("run vita");
    let _ = std::fs::remove_file(&path);
    let mut text = String::new();
    for l in String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.starts_with("simulation ended"))
    {
        text.push_str(l);
        text.push('\n');
    }
    (
        text,
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

fn on_all_backends(src: &str, want: &str) {
    for backend in ["native", "interp", "vm"] {
        let (text, err, ok) = run_full(src, backend);
        assert!(ok, "expected exit 0 on {backend}, got:\n{err}");
        assert_eq!(text, want, "backend {backend}");
    }
}

fn refused(src: &str, needle: &str) {
    let (_, err, ok) = run_full(src, "native");
    assert!(!ok, "expected a refusal containing {needle:?}");
    assert!(err.contains(needle), "want {needle:?} in:\n{err}");
}

const SHOW: &str = "foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());";

/// Keys -1000 -7 0 3 12 100 hold 3 5 7 12 30 12 (key order).
fn int_keys(key: &str, rq: &str, fill_keys: [&str; 6], body: &str) -> String {
    let fill = fill_keys
        .iter()
        .zip([5, 12, 7, 30, 12, 3])
        .map(|(k, v)| format!("src[{k}] = {v};"))
        .collect::<Vec<_>>()
        .concat();
    format!(
        "module top; {rq} r[$]; int src[{key}]; int lim;\n\
         initial begin lim = 0; {fill} {body} end\nendmodule\n"
    )
}

#[test]
fn every_index_locator_answers_the_key_of_an_int_keyed_array() {
    let keys = ["-7", "3", "0", "12", "100", "-1000"];
    // Keys in order: -1000 -7 0 3 12 100 -> 3 5 7 12 30 12.
    for (m, want) in [
        ("find_index", "3 12 100 |3\n"),
        ("find_first_index", "3 |1\n"),
        ("find_last_index", "100 |1\n"),
    ] {
        let body = format!("r = src.{m}() with (item.index > lim); {SHOW}");
        on_all_backends(&int_keys("int", "int", keys, &body), want);
    }
    let body = format!("r = src.find_index() with (item.index < lim); {SHOW}");
    on_all_backends(&int_keys("int", "int", keys, &body), "-1000 -7 |2\n");
    // The value locators and the reductions read the key too.
    let body = format!("r = src.find() with (item.index > lim); {SHOW}");
    on_all_backends(&int_keys("int", "int", keys, &body), "12 30 12 |3\n");
    let body = "$display(\"%0d %0d\", src.sum() with (item.index), \
                src.sum() with (item.index * item));";
    // -1000 -7 0 3 12 100 = -892 ; 3*-1000 + 5*-7 + 0 + 12*3 + 30*12 + 12*100 = -1439
    on_all_backends(&int_keys("int", "int", keys, body), "-892 -1439\n");
}

#[test]
fn unique_index_answers_the_key_of_the_first_of_each_value() {
    let src = "module top; int r[$]; int src[int];\n\
               initial begin src[9] = 4; src[-2] = 4; src[5] = 7; src[1] = 7; src[0] = 1;\n\
               r = src.unique_index(); foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());\n\
               end endmodule\n";
    // Key order -2 0 1 5 9 -> 4 1 7 7 4: the first of each value is -2, 0, 1.
    on_all_backends(src, "-2 0 1 |3\n");
}

#[test]
fn item_index_has_the_type_of_the_key() {
    let keys = ["-7", "3", "0", "12", "100", "-1000"];
    // A byte key: signed, 8 bits.
    let b = int_keys(
        "byte",
        "byte",
        ["-7", "3", "0", "12", "100", "-128"],
        &format!("r = src.find_index() with (item.index > lim); {SHOW}"),
    );
    on_all_backends(&b, "3 12 100 |3\n");
    // A shortint key.
    let s = int_keys(
        "shortint",
        "shortint",
        ["-7", "3", "0", "12", "1000", "-30000"],
        &format!("r = src.find_last_index() with (item.index < lim); {SHOW}"),
    );
    on_all_backends(&s, "-7 |1\n");
    // An unsigned key: 4000000000 is no negative int.
    let u = int_keys(
        "int unsigned",
        "int unsigned",
        ["7", "3", "0", "12", "100", "4000000000"],
        &format!("r = src.find_index() with (item.index > lim); {SHOW}"),
    );
    on_all_backends(&u, "3 7 12 100 4000000000 |5\n");
    // A 12-bit key.
    let t = int_keys(
        "bit [11:0]",
        "bit [11:0]",
        ["7", "3", "0", "12", "100", "4000"],
        &format!("r = src.find_index() with (item.index > 12'd7); {SHOW}"),
    );
    on_all_backends(&t, "12 100 4000 |3\n");
    // A signed 12-bit key.
    let g = int_keys(
        "bit signed [11:0]",
        "bit signed [11:0]",
        ["-7", "3", "0", "12", "100", "-2000"],
        &format!("r = src.find_index() with (item.index < lim); {SHOW}"),
    );
    on_all_backends(&g, "-2000 -7 |2\n");
    // A longint key a 32-bit int would cut.
    let l = "module top; longint r[$]; int src[longint]; longint lim;\n\
             initial begin lim = 5000000000; src[-6000000000] = 1; src[3] = 2;\n\
             src[5000000001] = 3; src[9000000000000] = 4;\n\
             r = src.find_index() with (item.index > lim);\n\
             foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());\n\
             r = src.find_first_index() with (item.index < 0);\n\
             foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());\n\
             end endmodule\n";
    on_all_backends(l, "5000000001 9000000000000 |2\n-6000000000 |1\n");
    let _ = keys;
}

#[test]
fn a_function_a_task_and_a_named_iterator_read_the_key() {
    // Keys -4 5 9 20 hold 1 12 3 4. A function reduces with the key, a task
    // locates it, and the iterator carries its own name.
    let src = "module top; int src[int]; int r[$];\n\
               function automatic int big(int lim);\n\
                 return src.sum() with (item.index > lim ? item : 0);\n\
               endfunction\n\
               task automatic show(int lim);\n\
                 r = src.find_index(x) with (x.index > lim && x != 12);\n\
                 foreach (r[i]) $write(\"%0d \", r[i]); $display(\"|%0d\", r.size());\n\
               endtask\n\
               initial begin src[-4] = 1; src[5] = 12; src[9] = 3; src[20] = 4;\n\
               $display(\"%0d %0d %0d\", big(0), big(6), big(-9)); show(0); show(6); show(-9);\n\
               end endmodule\n";
    on_all_backends(src, "19 7 20\n9 20 |2\n9 20 |2\n-4 9 20 |3\n");
}

#[test]
fn a_queue_and_a_dynamic_array_still_answer_the_position() {
    let src = "module top; int q[$] = '{5, 12, 7, 30}; int d[]; int r[$]; int lim;\n\
               initial begin lim = 1; d = new[4]; d = '{9, 8, 7, 6};\n\
               r = q.find_index() with (item.index > lim); foreach (r[i]) $write(\"%0d \", r[i]); $display(\"\");\n\
               r = d.find_index() with (item.index > lim); foreach (r[i]) $write(\"%0d \", r[i]); $display(\"\");\n\
               $display(\"%0d %0d\", q.sum() with (item.index), d.sum() with (item.index)); end endmodule\n";
    on_all_backends(src, "2 3 \n2 3 \n6 6\n");
}

#[test]
fn a_string_keyed_array_answers_its_keys_and_refuses_item_index() {
    let src = "module top; string r[$]; int src[string];\n\
               initial begin src[\"x\"] = 3; src[\"yy\"] = 9; src[\"a\"] = 12; src[\"bcd\"] = 1;\n\
               r = src.find_index() with (item > 2);\n\
               foreach (r[i]) $write(\" [%s]\", r[i]); $display(\" |%0d\", r.size());\n\
               r = src.find_last_index() with (item > 2);\n\
               foreach (r[i]) $write(\" [%s]\", r[i]); $display(\" |%0d\", r.size());\n\
               end endmodule\n";
    on_all_backends(src, " [a] [x] [yy] |3\n [yy] |1\n");
    refused(
        "module top; int r[$]; int src[string]; initial begin src[\"x\"] = 3; \
         r = src.find() with (item.index == \"x\"); end endmodule\n",
        "keyed by `string`",
    );
    refused(
        "module top; int r[$]; int src[string]; initial begin src[\"x\"] = 3; \
         r = src.find_index() with (item > 2); end endmodule\n",
        "must be a `string` queue",
    );
}

#[test]
fn a_result_queue_narrower_than_the_key_is_refused() {
    refused(
        "module top; int r[$]; int src[longint]; initial begin src[5000000001] = 3; \
         r = src.find_index() with (item > 0); end endmodule\n",
        "narrower than the key type",
    );
    refused(
        "module top; byte r[$]; int src[int]; initial begin src[3] = 3; \
         r = src.unique_index(); end endmodule\n",
        "narrower than the key type",
    );
}

#[test]
fn a_time_keyed_array_answers_its_key() {
    // Keys 0 10 20 .. 50 hold 0 3 6 9 12 15 (`[time]` is a 64-bit unsigned key).
    let src = "module top; int m[time]; time q[$];\n\
               initial begin for (int i = 0; i < 6; i++) begin m[$time] = i * 3; #10; end\n\
               q = m.find_index() with (item > 6); $display(\"%0d %0d\", q.size(), q[0]);\n\
               q = m.find_index() with (item.index > 25); $display(\"%0d %0d\", q.size(), q[0]);\n\
               end endmodule\n";
    on_all_backends(src, "3 30\n3 30\n");
    // A key a 32-bit `int` would cut.
    let wide = "module top; int m[time]; time q[$];\n\
                initial begin m[3] = 2; m[64'd5000000000] = 1; m[64'd6000000000] = 4;\n\
                q = m.find_index() with (item.index > 4000000000);\n\
                foreach (q[i]) $write(\"%0d \", q[i]); $display(\"|%0d\", q.size()); end endmodule\n";
    on_all_backends(wide, "5000000000 6000000000 |2\n");
}

#[test]
fn a_reduction_keeps_the_element_wide_result_and_reads_the_key() {
    // Dense keys 0..5 equal the positions: the released answer, 18 and 3. Sparse
    // keys 0 16 .. 80 hold the same elements: key < 64 picks 0 3 6 9, key > 32 three.
    let dense = "module top; logic [7:0] mem[int]; int s, n;\n\
                 initial begin for (int i = 0; i < 6; i++) mem[i] = i * 3;\n\
                 s = mem.sum() with (item.index < 4 ? item : 0);\n\
                 n = mem.sum() with (item.index > 2 ? 1 : 0); $display(\"%0d %0d\", s, n); end\n\
                 endmodule\n";
    on_all_backends(dense, "18 3\n");
    let sparse = dense
        .replace("mem[i] =", "mem[i * 16] =")
        .replace("< 4", "< 64")
        .replace("> 2", "> 32");
    on_all_backends(&sparse, "18 3\n");
}

#[test]
fn the_context_extends_the_index_by_the_keys_own_sign() {
    // `item.index | 64'd0` is unsigned, so the 8-bit `byte` key -100 reads as 156
    // (verilator 5: 263 = 156 + 7 + 100), not as the 64-bit -100 the engine holds.
    let src = "module top; longint src[byte];\n\
               initial begin src[-100] = 1; src[7] = 2; src[100] = 3;\n\
               $display(\"%0d %0d\", src.sum() with (item.index | 64'd0), \
               src.sum() with (item.index + 64'sd0)); end endmodule\n";
    on_all_backends(src, "263 7\n");
}
