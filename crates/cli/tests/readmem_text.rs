//! What `$readmemh` / `$readmemb` take from a data file around its comments.
//!
//! IEEE 1800-2017 21.4: "White space and/or comments shall be used to separate the
//! numbers", so a comment alone separates two of them ; 5.4: "A block comment shall start
//! with /* and end with */".
//!
//! Expected values: a file that 21.4 allows loads what Icarus Verilog 13.0 loads, and
//! Verilator 5.054 too except for `/*/`, which it takes for a closed comment. `@/*a*/2`
//! and a finish of -1 load what Verilator loads (Icarus stops). The cases with a character
//! that 21.4 does not allow (a comma, a byte order mark, `@1g`, `@+1`, a byte that is not
//! UTF-8) pin how vita reads such a file; both simulators refuse it.
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The program's own lines joined with one blank, and its W4023 messages.
fn run_on(src: &str, data: &[u8]) -> (String, Vec<String>) {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vita_rmt_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("m.dat"), data).unwrap();
    std::fs::write(d.join("t.sv"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vita"))
        .arg("t.sv")
        .current_dir(&d)
        .output()
        .expect("run vita");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(0), "{src}\n{err}");
    let warns = err
        .lines()
        .filter_map(|l| l.split_once("W-RUN-READMEM: "))
        .map(|(_, m)| m.split(" [in ").next().unwrap())
        .map(|m| m.split(" [at time").next().unwrap().to_string())
        .collect();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with("simulation ended") && !l.starts_with("errors="))
        .map(str::trim)
        .collect();
    let _ = std::fs::remove_dir_all(&d);
    (lines.join(" ").trim().to_string(), warns)
}

/// `call` over `logic [7:0] m [range]`, every element 8'hee before ; prints the elements
/// from the lowest address up.
fn load(range: &str, call: &str, data: &[u8]) -> (String, Vec<String>) {
    let src = format!(
        "module top;\n  logic [7:0] m [{range}]; logic [1:0] sx;\n  \
         initial begin\n    foreach (m[i]) m[i] = 8'hee;\n    \
         {call}\n    for (int i = $low(m); i <= $high(m); i++) $write(\"%h \", m[i]);\n    \
         $display; $finish;\n  end\nendmodule\n"
    );
    run_on(&src, data)
}

/// The load prints `want` and warns with exactly the messages of `warns` (each a part).
fn check(range: &str, call: &str, data: &[u8], want: &str, warns: &[&str]) {
    let (got, w) = load(range, call, data);
    let what = format!("[{range}] {call} {:?}", String::from_utf8_lossy(data));
    assert_eq!(got, want, "{what}\n{w:?}");
    assert_eq!(w.len(), warns.len(), "{what}\n{w:?}");
    for (w, part) in w.iter().zip(warns) {
        assert!(w.contains(part), "{what}\n{w} / {part}");
    }
}

const H: &str = "$readmemh(\"m.dat\", m);";
const FEW: &str = "not enough words for the range";
const OUT: &str = "outside the load range; stopped";

#[test]
fn a_comment_alone_separates_two_numbers() {
    let full = "11 22 33 44";
    for text in [
        "11/*a*/22\n33/**/44\n",
        "11//a\n22// b\n33 44\n",
        "11/***/22/** x **/33/****/44",
        "11/*a\n b\n*/22 33 44\n",
        "11/*a*//*b*/22//c\n33/*d*/ /*e*/44\n",
        "/*a*/11\t/*b*/22\r\n\x0c33/*c*/\n44/*d*/",
    ] {
        check("0:3", H, text.as_bytes(), full, &[]);
    }
    check("0:3", H, b"1/*a*/1 22 33\n", "01 01 22 33", &[]);
    check("0:3", H, b"1_/*a*/_1 22 33\n", "01 01 22 33", &[]);
    check("0:3", H, b"@1/*a*/11 22\n", "ee 11 22 ee", &[]);
    check("0:3", H, b"11/*a*/@3/*b*/44\n", "11 ee ee 44", &[]);
    check("0:3", H, b"@0/*a*/2 33 44\n", "02 33 44 ee", &[]);
    // `@` and its number are one token (21.4: no white space between them).
    check(
        "0:3",
        H,
        b"@/*a*/2 33 44\n",
        "02 33 44 ee",
        &["bad address token '@'"],
    );
    check(
        "0:3",
        "$readmemh(\"m.dat\", m, 1, 2);",
        b"11/*a*/22\n",
        "ee 11 22 ee",
        &[],
    );
    check(
        "0:3",
        "$readmemh(\"m.dat\", m, 3, 1);",
        b"11/*a*/22/*b*/33\n",
        "ee 33 22 11",
        &[],
    );
    check(
        "0:3",
        H,
        b"11/*a*/22 33/*b*/44 55/*c*/66 77/*d*/88\n",
        full,
        &[OUT],
    );
    check("0:3", H, b"11/*a*/22", "11 22 ee ee", &[FEW]);
    // Only the new line ends a line comment: a carriage return does not.
    check("0:3", H, b"11 // a\r22 33\n44\n", "11 44 ee ee", &[FEW]);
    check(
        "0:3",
        "$readmemb(\"m.dat\", m);",
        b"01/*a*/10/**/11//c\n00/*d*/",
        "01 02 03 00",
        &[],
    );
}

#[test]
fn a_block_comment_ends_behind_its_opening() {
    let full = "11 22 33 44";
    check("0:3", H, b"11/*/ 99 */22 33 44\n", full, &[]);
    check("0:3", H, b"11/*/ 99 /*/22 33 44\n", full, &[]);
    check("0:3", H, b"11 22 /*/ 33 44\n", "11 22 ee ee", &[FEW]);
    check("0:3", H, b"11/*//*/22 33 44\n", full, &[]);
    check("0:3", H, b"11 /* a\n// b */ 22\n33 44\n", full, &[]);
    check("0:3", H, b"11//*\n22 33 44\n", full, &[]);
    check("0:3", H, b"11 22 33 44/* never closed", full, &[]);
    check("0:3", H, b"11 22 33 44 //", full, &[]);
    check("0:3", H, b"11 22 33 44 /*", full, &[]);
}

#[test]
fn a_comment_may_hold_any_byte() {
    let full = "11 22 33 44";
    check("0:3", H, b"// \xa9 2020\n11 22 33 44\n", full, &[]);
    check("0:3", H, b"11/* \xb5s */22 33 44\n", full, &[]);
    check("0:3", H, "// \u{e9}\n11 22 33 44\n".as_bytes(), full, &[]);
    // Outside a comment the file is refused as before.
    check(
        "0:3",
        H,
        b"11 \xb5 22\n",
        "ee ee ee ee",
        &["unable to open 'm.dat' for reading"],
    );
}

#[test]
fn an_associative_array_reads_the_same_text() {
    let src = |decl: &str, task: &str, keys: &str| {
        format!(
            "module top;\n  {decl}\n  initial begin {task}(\"m.dat\", m); \
             $display(\"%0d {}\", m.num(), {keys}); $finish; end\nendmodule\n",
            "%h ".repeat(keys.split(", ").count())
        )
    };
    let s = src("bit [7:0] m [int];", "$readmemh", "m[5], m[6], m[9], m[10]");
    let r = run_on(&s, b"@5/*a*/11/**/22\n@9//x\n33/* \xb5 */44");
    assert_eq!(r, ("4 11 22 33 44".to_string(), vec![]));
    let s = src(
        "bit [7:0] m [bit [7:0]];",
        "$readmemh",
        "m[0], m[1], m[2], m[3]",
    );
    let r = run_on(&s, b"11/*a*/22/*/ 99 */33 44\n");
    assert_eq!(r, ("4 11 22 33 44".to_string(), vec![]));
    let s = src(
        "bit [3:0] m [bit [7:0]];",
        "$readmemb",
        "m[0], m[1], m[2], m[3]",
    );
    let r = run_on(&s, b"0001/*a*/0010//b\n0011/**/0100\n");
    assert_eq!(r, ("4 1 2 3 4".to_string(), vec![]));
}

/// What the loader does with the text between the comments: it skips a character that is
/// no digit, reads an x argument as none and a negative one as unsigned.
#[test]
fn what_stands_between_comments_is_read_as_before() {
    let full = "11 22 33 44";
    check("0:3", H, b"11, 22, 33, 44\n", full, &[]);
    check("0:3", H, b"\xef\xbb\xbf11 22 33 44\n", full, &[]);
    check(
        "0:3",
        H,
        b"@1g 11 22\n",
        "11 22 ee ee",
        &["bad address token '@1g'"],
    );
    check("0:3", H, b"@+1 11\n", "ee 11 ee ee", &[]);
    check(
        "0:3",
        H,
        b"11 @4 22\n",
        "11 ee ee ee",
        &["address 4 outside the load range"],
    );
    check(
        "0:3",
        "$readmemh(\"m.dat\", m, sx);",
        b"11 22\n",
        "11 22 ee ee",
        &[FEW],
    );
    let c = "$readmemh(\"m.dat\", m, 2, -1);";
    check(
        "0:3",
        c,
        b"11 22\n",
        "ee ee 11 22",
        &["range [2:4294967295] (2 of 4294967294)"],
    );
    // The finish argument ends the load inside the memory too.
    let c = "$readmemh(\"m.dat\", m, 1, 2);";
    check(
        "0:3",
        c,
        b"11 22 33\n",
        "ee 11 22 ee",
        &["address 3 outside the load range"],
    );
    check("4:7", H, b"11 22 33 44\n", full, &[]);
    check(
        "7:4",
        "$readmemh(\"m.dat\", m, 6, 5);",
        b"11 22\n",
        "ee 22 11 ee",
        &[],
    );
}
