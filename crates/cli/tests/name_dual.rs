//! Q-NAMERES S5.3: what each simple-name door is asked with (`Sidecars.name_dual`, filled in a debug
//! build ; the gate runs debug ; a release test run builds none of these). A door is asked by an
//! occurrence (`Of`: the identifier the source wrote, with its use id) or by a text (`Spelt`: no
//! identifier of the source stands behind it, or the caller lost it). A caller that hands a text
//! where it holds the identifier changes no answer, so no output test sees it: it moves a count here
//! where a witness reaches the call, and a row of the elaborate crate's list of such calls
//! (`scope_home.tables` HSPELT) wherever it stands.
//! Pinned per witness: the doors asked by an occurrence, and every other (door, class) with its
//! count. Oracles: none (the record is vita's own structure).
#![cfg(debug_assertions)]
use diag::{LogEvent, LogSink};
use std::collections::{BTreeMap, BTreeSet};

struct Quiet;
impl LogSink for Quiet {
    fn emit(&self, _: LogEvent) {}
}

/// The drained record of one elaboration.
fn names_of(src: &str) -> elaborate::NameOut {
    let (toks, le) = hdl_lexer::lex(src);
    assert!(le.is_empty(), "lex");
    let (su, pe) = hdl_parser::parse(&toks, src);
    assert!(pe.is_empty(), "parse");
    let unit = su.expect("unit");
    let (ir, sc) = elaborate::elaborate_with_timescale(&unit, &Quiet, &BTreeMap::new(), -9);
    assert!(ir.is_some(), "a witness elaborates with no error");
    sc.name_dual
}

/// The drained record of a source vita may refuse.
fn names_of_any(src: &str) -> elaborate::NameOut {
    let (toks, _) = hdl_lexer::lex(src);
    let (su, _) = hdl_parser::parse(&toks, src);
    let unit = su.expect("unit");
    elaborate::elaborate_with_timescale(&unit, &Quiet, &BTreeMap::new(), -9)
        .1
        .name_dual
}

struct Witness {
    name: &'static str,
    src: &'static str,
    /// the doors asked by an occurrence
    of: &'static [&'static str],
    /// every other (door, class, count)
    other: &'static [(&'static str, &'static str, u64)],
}
const WITNESSES: &[Witness] = &[
    // a parameter in a range, a value parameter's sign and width, a generate condition
    Witness {
        name: "n1_const",
        src: include_str!("name_dual/n1_const.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyMeta",
            "KeyNet",
            "KeyValue",
            "KeyValueOrNet",
            "KeyWideValueOrNet",
            "NetScoped",
            "Scoped",
        ],
        other: &[("Bare", "Spelt", 1), ("KeyAnyConstOrNet", "Spelt", 1)],
    },
    // a constant function that reads a module's localparam
    Witness {
        name: "n2_constfn",
        src: include_str!("name_dual/n2_constfn.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyArrayConstValueOrNet",
            "KeyMeta",
            "KeyNet",
            "KeyValue",
            "KeyValueOrNet",
            "NetScoped",
            "Scoped",
            "ShadowedFixedStringDyn",
            "ShadowedStringArrayElem",
        ],
        other: &[
            ("Bare", "Spelt", 15),
            ("KeyAnyConstOrNet", "Spelt", 15),
            ("KeyMeta", "Spelt", 7),
            ("KeyNet", "Spelt", 4),
            ("KeyValue", "Spelt", 14),
            ("NetScoped", "Spelt", 4),
            ("Scoped", "Spelt", 7),
        ],
    },
    // a dynamic array and a queue: allocated, indexed, asked for their size
    Witness {
        name: "n3_dyn",
        src: include_str!("name_dual/n3_dyn.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyIfaceInst",
            "KeyNet",
            "NetScoped",
            "ShadowedFixedStringDyn",
            "ShadowedStringArrayElem",
        ],
        other: &[
            ("Bare", "Spelt", 18),
            ("KeyAnyConstOrNet", "Spelt", 18),
            ("KeyNet", "Spelt", 16),
            ("NetScoped", "Spelt", 16),
        ],
    },
    // a real, a string and a wide parameter read as values
    Witness {
        name: "n4_real",
        src: include_str!("name_dual/n4_real.sv"),
        of: &["Bare", "KeyAnyConstOrNet", "KeyNet", "NetScoped"],
        other: &[
            ("Bare", "Spelt", 4),
            ("KeyAnyConstOrNet", "Spelt", 4),
            ("KeyNet", "Spelt", 1),
            ("NetScoped", "Spelt", 1),
        ],
    },
    // an unpacked array of string, by a variable and by a constant index
    Witness {
        name: "n5_strarr",
        src: include_str!("name_dual/n5_strarr.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyNet",
            "KeyValue",
            "NetScoped",
            "Scoped",
            "ShadowedFixedStringDyn",
            "ShadowedStringArrayElem",
        ],
        other: &[
            ("Bare", "Spelt", 10),
            ("KeyAnyConstOrNet", "Spelt", 10),
            ("KeyNet", "Spelt", 5),
            ("KeyValue", "Spelt", 4),
            ("KeyWideValueOrNet", "Spelt", 1),
            ("NetScoped", "Spelt", 5),
            ("Scoped", "Spelt", 4),
            ("ShadowedFixedStringDyn", "Spelt", 1),
        ],
    },
    // an interface instance and a port of its type
    Witness {
        name: "n6_iface",
        src: include_str!("name_dual/n6_iface.sv"),
        of: &["KeyIfaceInst"],
        other: &[
            ("Bare", "Spelt", 3),
            ("KeyAnyConstOrNet", "Spelt", 3),
            ("KeyNet", "Spelt", 7),
            ("KeyValue", "Spelt", 3),
            ("NetScoped", "Spelt", 7),
            ("Scoped", "Spelt", 3),
        ],
    },
    // a generate loop's label and a generate block's, read from outside
    Witness {
        name: "n7_genlabel",
        src: include_str!("name_dual/n7_genlabel.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyMeta",
            "KeyNet",
            "KeyValue",
            "KeyValueOrNet",
            "NetScoped",
            "Scoped",
            "ShadowedFixedStringDyn",
            "ShadowedStringArrayElem",
        ],
        other: &[
            ("Bare", "Spelt", 18),
            ("KeyAnyConstOrNet", "Spelt", 18),
            ("KeyMeta", "Spelt", 12),
            ("KeyNet", "Spelt", 8),
            ("KeyValue", "Spelt", 27),
            ("NetScoped", "Spelt", 8),
            ("Scoped", "Spelt", 15),
        ],
    },
    // a clocking block's input, read through the block
    Witness {
        name: "n8_clk",
        src: include_str!("name_dual/n8_clk.sv"),
        of: &["KeyNet", "NetScoped"],
        other: &[
            ("Bare", "Spelt", 11),
            ("KeyAnyConstOrNet", "Spelt", 11),
            ("KeyNet", "Spelt", 8),
            ("KeyValue", "Spelt", 1),
            ("NetScoped", "Spelt", 8),
            ("Scoped", "Spelt", 1),
        ],
    },
    // a package's variable, constant and enumeration label, imported by a wildcard
    Witness {
        name: "n9_pkg",
        src: include_str!("name_dual/n9_pkg.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyGenvar",
            "KeyMeta",
            "KeyNet",
            "KeyValue",
            "NetScoped",
            "Scoped",
            "ShadowedFixedStringDyn",
        ],
        other: &[
            ("Bare", "Spelt", 8),
            ("KeyAnyConstOrNet", "Spelt", 8),
            ("KeyMeta", "Spelt", 2),
            ("KeyNet", "Spelt", 2),
            ("KeyValue", "Spelt", 4),
            ("NetScoped", "Spelt", 2),
            ("Scoped", "Spelt", 2),
        ],
    },
    // a static task's and a function's formals, a block's variable over a module's
    Witness {
        name: "n10_task",
        src: include_str!("name_dual/n10_task.sv"),
        of: &[
            "Bare",
            "KeyAnyConstOrNet",
            "KeyNet",
            "NetScoped",
            "ShadowedFixedStringDyn",
        ],
        other: &[
            ("Bare", "Spelt", 19),
            ("KeyAnyConstOrNet", "Spelt", 17),
            ("KeyNet", "Spelt", 11),
            ("NetScoped", "Spelt", 11),
        ],
    },
];

#[test]
fn each_door_is_asked_with_the_listed_classes() {
    let mut bad = Vec::new();
    for w in WITNESSES {
        let seen = names_of(w.src).seen;
        let of: BTreeSet<&str> = seen
            .iter()
            .filter(|r| r.1 == "Of")
            .map(|r| r.0.as_str())
            .collect();
        let other: BTreeSet<(&str, &str, u64)> = seen
            .iter()
            .filter(|r| r.1 != "Of")
            .map(|r| (r.0.as_str(), r.1.as_str(), r.2))
            .collect();
        let (want_of, want_other): (BTreeSet<&str>, BTreeSet<_>) = (
            w.of.iter().copied().collect(),
            w.other.iter().copied().collect(),
        );
        for d in of.symmetric_difference(&want_of) {
            let how = if of.contains(d) {
                "is now"
            } else {
                "is no longer"
            };
            bad.push(format!("{}: {d} {how} asked by an occurrence", w.name));
        }
        for (d, c, n) in other.symmetric_difference(&want_other) {
            let how = if other.contains(&(*d, *c, *n)) {
                "now"
            } else {
                "listed"
            };
            bad.push(format!("{}: {d} {c} {n} ({how})", w.name));
        }
    }
    assert!(
        bad.is_empty(),
        "{} difference(s)\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// S5.4: the binder has a row for every numbered use that reaches a door, on every witness and on a module that
/// declares each kind of name left to a later slice (sequences, properties, a covergroup, a clocking block, a `let`).
/// Kills MB6 (an SVA body left unwalked).
#[test]
fn every_use_at_a_door_has_a_binding() {
    let sva = ("n11_sva", include_str!("name_dual/n11_sva.sv"));
    let mut bad = Vec::new();
    for (name, src) in WITNESSES.iter().map(|w| (w.name, w.src)).chain([sva]) {
        let o = names_of(src);
        total(name, &o);
        let of: u64 = o.seen.iter().filter(|r| r.1 == "Of").map(|r| r.2).sum();
        assert!(of > 0 && o.judged.reach.value_asked > 0, "{name}: {o:?}");
        bad.extend(o.judged.unbound.iter().map(|u| format!("{name}: {u:?}")));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ── S5.5: the verdicts (name_dual.rs's module doc) ──

const W01: &str = "module t;
  localparam int W = 4;
  if (1) begin : g
    wire [7:0] W = 8'd3;
    wire [W-1:0] v = '1;
    initial #1 $display(\"w01 v=%b bits=%0d\", v, $bits(v));
  end
  initial #5 $finish;
endmodule
";

const W06: &str = "module m #(parameter int D = 1, parameter bit EN = 1) (output int y);
  task tk(input bit e, input int a, output int o);
    if (e) o = a + 1;
  endtask
  initial begin #D tk(EN, 5, y); end
endmodule
module top;
  int y1, y2;
  m #(.D(1), .EN(1)) u1(.y(y1));
  m #(.D(2), .EN(0)) u2(.y(y2));
  initial begin #3 $display(\"y1=%0d y2=%0d\", y1, y2); $finish; end
endmodule
";

const CONTROLS: [(&str, &str); 8] = [
    (
        "w02",
        "module t;
  int x = 1;
  int r;
  initial begin
    begin
      int x;
      x = 5;
    end
    r = x;
    $display(\"w02 r=%0d\", r);
  end
  initial #5 $finish;
endmodule
",
    ),
    (
        "w03",
        "module t;
  int x = 1;
  function automatic int f();
    return x;
  endfunction
  if (1) begin : g
    int x = 7;
    initial #1 $display(\"w03 f=%0d gx=%0d\", f(), x);
  end
  initial #5 $finish;
endmodule
",
    ),
    (
        "w04",
        "module t;
  localparam int P = 1;
  if (1) begin : g
    localparam int P = 2;
    initial #1 $display(\"w04 in=%0d\", P);
  end
  initial #2 $display(\"w04 out=%0d\", P);
  initial #5 $finish;
endmodule
",
    ),
    (
        "w05",
        "module t;
  assign n = 1'b1;
  wire o = n;
  initial #1 $display(\"w05 o=%b\", o);
  initial #5 $finish;
endmodule
",
    ),
    (
        "w07",
        "module t;
  int x = 1;
  initial begin : b
    int x;
    x = 9;
    $display(\"w07 in=%0d\", x);
  end
  initial #1 $display(\"w07 out=%0d\", x);
  initial #5 $finish;
endmodule
",
    ),
    (
        "w08",
        "module t;
  localparam int p = 3;
  wire [1:0] o;
  for (genvar i = 0; i < 2; i++) begin : g
    wire p = i[0];
    assign o[i] = p;
  end
  initial #1 $display(\"w08 o=%b p=%0d\", o, p);
  initial #5 $finish;
endmodule
",
    ),
    (
        "w09",
        "module t;
  localparam int W = 4;
  function automatic int f(int W);
    return W + 1;
  endfunction
  initial #1 $display(\"w09 f=%0d W=%0d\", f(9), W);
  initial #5 $finish;
endmodule
",
    ),
    (
        "w10",
        "module t;
  int x = 1;
  int r;
  task automatic tk(output int o);
    o = x;
  endtask
  if (1) begin : g
    int x = 7;
    initial begin #1 tk(r); $display(\"w10 r=%0d gx=%0d\", r, x); end
  end
  initial #5 $finish;
endmodule
",
    ),
];

/// Every call has exactly one verdict: per door, the calls by id class and by verdict are as many.
fn total(name: &str, o: &elaborate::NameOut) {
    let sum = |rows: &[(String, String, u64)]| {
        let mut m: BTreeMap<String, u64> = BTreeMap::new();
        for (d, _, n) in rows {
            *m.entry(d.clone()).or_default() += n;
        }
        m
    };
    assert_eq!(sum(&o.seen), sum(&o.judged.verdicts), "{name}: {o:?}");
}

/// The calls with verdict `v`, all doors.
fn calls(o: &elaborate::NameOut, v: &str) -> u64 {
    o.judged
        .verdicts
        .iter()
        .filter(|r| r.1 == v)
        .map(|r| r.2)
        .sum()
}

/// The calls whose verdict is no agreement, no deferral and no answer of a wrapper: (door, verdict, count).
fn odd(o: &elaborate::NameOut) -> Vec<(&str, &str, u64)> {
    let plain = |v: &str| {
        ["AGREE", "NO-OCC", "WRAP", "DECLINE", "SUBST"].contains(&v) || v.starts_with("DEFERRED")
    };
    o.judged
        .verdicts
        .iter()
        .filter(|r| !plain(&r.1))
        .map(|r| (r.0.as_str(), r.1.as_str(), r.2))
        .collect()
}

/// w01: a generate block's net W hides the module's localparam W (23.9). The two doors whose hit sets hold no net went
/// past it and found the localparam: a kind disagreement each, the wrapper around one of them no row of its own.
/// Kills MB1 (outermost wins), MB2 (a generate block opens no scope), MD3 (rows not logged).
#[test]
fn w01_is_one_kind_disagreement_per_entry() {
    let o = names_of(W01);
    total("w01", &o);
    let rows: Vec<_> = o
        .judged
        .rows
        .iter()
        .map(|r| {
            let (d, v) = (r.door.as_str(), r.verdict.as_str());
            (d, v, r.found.as_str(), r.record.as_str(), r.calls)
        })
        .collect();
    let kind = "DISAGREE(KIND)";
    assert_eq!(
        rows,
        [
            ("KeyValue", kind, "t.W", "t.g[0].W", 5),
            ("KeyMeta", kind, "t.W", "t.g[0].W", 20),
        ],
        "{o:?}"
    );
    assert_eq!(odd(&o).len(), 2, "{o:?}");
}

/// w06 (F-TASKARGINST): the second instance's reads of a static task's formals are answered by the inliner, and the
/// formal was minted in the first instance's frame only. Kills MD2 (the frame chain ignored).
#[test]
fn w06_formal_reads_are_substituted_off_the_chain() {
    let o = names_of(W06);
    total("w06", &o);
    assert_eq!(odd(&o), [("Bare", "SUBST(OFFCHAIN)", 2)], "{o:?}");
    assert_eq!(calls(&o, "SUBST"), 2, "{o:?}");
}

/// The eight controls: each use the binder declares is found where the record holds it. Kills MB3 (a routine's free name
/// bound at the call: w03, w10).
#[test]
fn controls_agree() {
    for (n, src) in CONTROLS {
        let o = names_of(src);
        total(n, &o);
        assert!(calls(&o, "AGREE") > 0, "{n}: {o:?}");
        let bad: Vec<_> = odd(&o)
            .into_iter()
            .filter(|r| r.1 != "DECLINE(TYPE)")
            .collect();
        assert!(bad.is_empty(), "{n}: {bad:?}");
    }
}

/// A block's variable the flatten puts on a string array's key (refused, E3009): two declarations under one text, the
/// frame certificate's failure. Kills MD1 (ALIAS never classified).
#[test]
fn a_flattened_block_local_is_an_alias() {
    let o = names_of_any(
        "module top;
  if (1) begin : g
    string sa[2] = '{\"zz\", \"yy\"};
    initial begin
      string sa;
      sa = \"q\";
      $display(\"%s\", sa);
    end
  end
endmodule
",
    );
    total("alias", &o);
    assert!(calls(&o, "ALIAS") > 0, "{o:?}");
    assert!(o.judged.rows.iter().all(|r| r.verdict == "ALIAS"), "{o:?}");
}

/// ALIAS is said of a key that is one of the meant declaration's texts, or of none. A key of another declaration is told
/// first: the genvar `i` of the loop `a` has two texts, and the walk finds the block's later constant (iverilog 1 9, vita
/// 9 9). Kills MD17 (the pair asked before the found key).
#[test]
fn a_found_key_of_another_declaration_is_told_in_front_of_an_alias() {
    let o = names_of(
        "module t;
  for (genvar i = 1; i < 2; i++) begin : a
    if (1) begin : b
      localparam int P = i;
      localparam int i = 9;
      initial #1 $display(\"%0d %0d\", P, i);
    end
  end
  for (genvar i = 5; i < 6; i++) begin : c
    initial #2 $display(\"%0d\", i);
  end
  initial #5 $finish;
endmodule
",
    );
    total("alias order", &o);
    assert!(calls(&o, "ALIAS") > 0, "{o:?}");
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .filter(|r| r.verdict != "ALIAS")
        .map(|r| (r.verdict.as_str(), r.found.as_str()))
        .collect();
    let want = ("DISAGREE(ORDER)", "t.a[1].b[0].i");
    assert_eq!(rows, BTreeSet::from([want]), "{o:?}");
}

/// 13.4.1: a function's reads of its own name. A frame function mints the variable: they agree. An inlined one mints
/// none (vita refuses the read, E3010): the counted class. Kills MB4 (13.4.1 dropped).
#[test]
fn a_function_reads_its_return_variable() {
    let frame = names_of(
        "module top;
  function automatic [7:0] g(input [7:0] a);
    integer i;
    g = 0;
    for (i = 0; i < 3; i = i + 1) g = g + a;
  endfunction
  initial begin $display(\"g=%0d\", g(8'd5)); $finish; end
endmodule
",
    );
    total("frame", &frame);
    assert!(odd(&frame).is_empty(), "{frame:?}");
    let inline = names_of_any(
        "module top;
  function [7:0] f(input [7:0] a);
    f = a;
    f = f + 8'd1;
  endfunction
  initial begin $display(\"f=%0d\", f(8'd3)); $finish; end
endmodule
",
    );
    total("inline", &inline);
    let v = "INLINE-RETVAR";
    assert_eq!(
        odd(&inline),
        [
            ("KeyValue", v, 2),
            ("KeyAnyConstOrNet", v, 2),
            ("KeyNet", v, 2)
        ],
        "{inline:?}"
    );
}

/// 27.4: a loop's genvar is the block's own parameter. Two loops over one declared genvar mint it under one text in one
/// frame: aliases, nothing else. Kills MB5 (27.4 dropped).
#[test]
fn a_loop_reads_its_own_genvar() {
    let own = names_of(
        "module top;
  for (genvar m = 0; m < 2; m = m + 1) begin : L
    localparam int S = m + 5;
    initial #1 $display(\"S%0d=%0d\", m, S);
  end
  initial #2 $finish;
endmodule
",
    );
    total("own", &own);
    assert!(odd(&own).is_empty(), "{own:?}");
    let two = names_of(
        "module top;
  genvar i;
  for (i = 0; i < 2; i = i + 1) begin : a
    localparam int P = i * 2;
    initial #1 $display(\"a%0d P=%0d\", i, P);
  end
  for (i = 0; i < 2; i = i + 1) begin : b
    localparam int Q = i + 10;
    initial #1 $display(\"b%0d Q=%0d\", i, Q);
  end
  initial #2 $finish;
endmodule
",
    );
    total("two", &two);
    assert!(
        two.judged.rows.iter().all(|r| r.record == "top.i"),
        "{two:?}"
    );
    assert!(odd(&two).iter().all(|r| r.1 == "ALIAS"), "{two:?}");
    assert!(calls(&two, "ALIAS") > 0, "{two:?}");
    // a loop inside a loop: the block instance's own parameter stands under the outer block, the genvar's declaration
    // under the module
    let nested = names_of(
        "module top;
  genvar i, j;
  for (i = 0; i < 2; i = i + 1) begin : a
    for (j = 0; j < 2; j = j + 1) begin : b
      localparam int P = i * 10 + j;
      initial #1 $display(\"%0d%0d P=%0d\", i, j, P);
    end
  end
  initial #2 $finish;
endmodule
",
    );
    total("nested", &nested);
    assert!(calls(&nested, "AGREE") > 0, "{nested:?}");
    let own: Vec<_> = nested
        .judged
        .rows
        .iter()
        .filter(|r| r.record.ends_with(".j"))
        .collect();
    assert!(own.is_empty(), "{own:?}");
}

/// A door that found nothing: the declaration's own type says whether its table could hold it. A constant array at the
/// value door and an array of string at the net door are declined by type ; an untyped parameter by its value (6.20.2).
/// Kills MD5 (the shape test dropped).
#[test]
fn a_shape_the_door_does_not_hold_is_declined() {
    let o = names_of(
        "module child (input int i);
  string s [0:2];
  localparam logic [3:0] CA [0:1] = '{4'd12, 4'd3};
  initial begin
    s[0] = \"a\"; s[1] = \"bb\"; s[2] = \"ccc\";
    #1 $display(\"s=%s CA=%0d\", s[i], CA[i]);
  end
endmodule
module top;
  child u(.i(1));
endmodule
",
    );
    total("shape", &o);
    let got = odd(&o);
    assert!(got.contains(&("KeyValue", "DECLINE(TYPE)", 1)), "{o:?}");
    assert!(got.contains(&("KeyNet", "DECLINE(TYPE)", 3)), "{o:?}");
    assert!(got.iter().all(|r| r.1 == "DECLINE(TYPE)"), "{o:?}");
    let o = names_of(
        "module top;
  localparam W = 80'h1_0000_0000_0000_0001;
  localparam signed S = 80'sh1_0000_0000_0000_0001;
  initial begin $display(\"%0d %0d\", $bits(W), W[0] + S[0]); $finish; end
endmodule
",
    );
    total("untyped", &o);
    assert!(calls(&o, "UNTYPED-PARAM") > 0, "{o:?}");
    assert!(odd(&o).iter().all(|r| r.1 == "UNTYPED-PARAM"), "{o:?}");
    for key in ["top.W", "top.S"] {
        assert!(
            o.judged.rows.iter().any(|r| r.record == key),
            "{key}: {o:?}"
        );
    }
}

/// A parameter over 64 bits stands in the wide table. Two literal bounds name it so: the value doors decline it by its
/// type. A bound an expression gives is not evaluated: the class says the width is not known (`SIZED-PARAM`), which is no
/// disagreement. The narrow one is found.
#[test]
fn a_wide_parameter_is_declined_by_its_written_range() {
    let src = |lo: &str| {
        format!(
            "module top;
  localparam int B = 128;
  localparam logic {lo} P = 128'h1_0000_0000_0000_0001;
  initial begin $display(\"%0d %0d\", $bits(P), P[0]); $finish; end
endmodule
"
        )
    };
    let odd_of = |lo: &str| {
        let o = names_of(&src(lo));
        total(lo, &o);
        let v: BTreeSet<String> = odd(&o).iter().map(|r| r.1.to_string()).collect();
        (v, o)
    };
    let (lit, o) = odd_of("[127:0]");
    assert_eq!(lit, BTreeSet::from(["DECLINE(TYPE)".to_string()]), "{o:?}");
    let (sized, o) = odd_of("[B-1:0]");
    assert!(sized.contains("SIZED-PARAM"), "{o:?}");
    assert!(
        o.judged
            .rows
            .iter()
            .all(|r| r.verdict == "SIZED-PARAM" && r.class == "Param Sized"),
        "{o:?}"
    );
    assert!(calls(&o, "DISAGREE(NONE)") == 0, "{o:?}");
}

/// The two ways a door finds a declaration through a frame the cursor does not name: a block entered again by its text
/// (its variables' initial values, `scope_reenter_init`), and a package routine's window, which holds the package by its
/// text (26.3, `decl_probe_key`). Each is counted under its own name ; neither is a wrong instance. The window's program
/// asks the same use outside the window too, and is answered by the caller's W: a key found for a declaration with no pair
/// on the chain is judged like any other. Kills MD9 (such a key passed over as a miss).
#[test]
fn a_frame_the_cursor_holds_as_text_is_a_named_class() {
    let o = names_of(
        "module t;
  initial begin automatic int k = 1; int j = 5; #1 $display(\"a %0d %0d\", k, j); end
  initial begin automatic int k = 2; #2 $display(\"b %0d\", k); end
endmodule
",
    );
    total("reentry", &o);
    assert!(calls(&o, "OFFCHAIN(REENTRY)") > 0, "{o:?}");
    assert!(
        o.judged
            .rows
            .iter()
            .all(|r| r.verdict == "OFFCHAIN(REENTRY)"),
        "{o:?}"
    );
    let o = names_of(
        "package q;
  localparam int W = 3;
  function automatic int h(input int x); logic [W:0] t; t = x; return t; endfunction
endpackage
module top;
  import q::*;
  localparam int W = 7;
  int v;
  initial begin v = h(1000); $display(\"v=%0d\", v); #1 $finish; end
endmodule
",
    );
    total("window", &o);
    assert!(calls(&o, "OFFCHAIN(PKG-WINDOW)") > 0, "{o:?}");
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
        .collect();
    let want = [
        ("OFFCHAIN(PKG-WINDOW)", "$pkg$q.W", "$pkg$q.W"),
        ("DISAGREE(LEAK)", "top.W", "$pkg$q.W"),
    ];
    assert_eq!(rows, BTreeSet::from(want), "{o:?}");
}

/// A package's constant that vita copies into the frame of the routine reading it stands under a key no mint recorded: the
/// dual says so and does not guess whose it is (S9 owns package routines).
#[test]
fn a_key_no_mint_recorded_is_unheld() {
    let o = names_of(
        "package q;
  localparam int W = 3;
  function automatic int h(input int x); return (W*2)'(x); endfunction
endpackage
module top;
  int v;
  initial begin v = q::h(1000); $display(\"v=%0d\", v); #1 $finish; end
endmodule
",
    );
    total("copied constant", &o);
    let rows = o.judged.rows.iter().filter(|r| r.verdict == "UNHELD");
    let keys: BTreeSet<_> = rows
        .map(|r| (r.found.as_str(), r.record.as_str()))
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from([("top.$func$q::h.W", "$pkg$q.W")]),
        "{o:?}"
    );
}

/// What the binder does not tell: the head of a dotted name is bound by its scope alone. 23.7 resolves it as a simple
/// identifier, so `s.len()` in front of the block's own `s` means the outer block's, and that is the one the walk finds ;
/// the record says the later one, as iverilog and verilator bind a method's head. S10 owns dotted names.
#[test]
fn a_dotted_head_is_bound_by_its_scope_alone() {
    let o = names_of_any(
        "module top;
  initial begin
    begin
      string s;
      s = \"xyz\";
      begin
        automatic int n = s.len();
        string s;
        s = \"ab\";
        $display(\"%0d %s\", n, s);
      end
    end
  end
endmodule
",
    );
    total("dotted head", &o);
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .filter(|r| r.verdict.starts_with("DISAGREE"))
        .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
        .collect();
    assert_eq!(
        rows,
        BTreeSet::from([("DISAGREE(SHADOW)", "top.s", "-")]),
        "{o:?}"
    );
}

/// What the binder does not tell: a compilation unit's name in front of a module that declares the name behind the use.
/// 26.3 gives the unit's `K` (iverilog prints 15) ; the walk finds the module's (255, as verilator), and the record says
/// the module's as well, so no row stands. The parser copies a unit constant only into a module that does not declare
/// its name: nothing in the tree says that the unit has this `K` unless another module holds a copy. S9 owns the unit's
/// names.
#[test]
fn a_unit_name_in_front_of_a_later_module_name_is_not_told() {
    for other in ["", "module other;\n  localparam int J = K;\nendmodule\n"] {
        let o = names_of(&format!(
            "localparam K = 4;
{other}module top;
  wire [K-1:0] w = '1;
  localparam K = 8;
  initial begin #1 $display(\"%0d\", w); $finish; end
endmodule
"
        ));
        total("unit name", &o);
        assert!(calls(&o, "AGREE") > 0, "{o:?}");
        assert_eq!(calls(&o, "DEFERRED(S9)"), 0, "{o:?}");
        // the use of `K` is told as the module's, not left to a slice that does not own it
        assert_eq!(calls(&o, "DEFERRED(UNRULED)"), 0, "{o:?}");
        assert!(o.judged.rows.is_empty(), "{o:?}");
    }
}

/// What the binder does not tell: a `with` clause that names no iterator calls its variable `item` (7.12), and no text
/// declares that one. So the use is told as outside what the binder knows ; and where a door finds the module's constant
/// `item` for it, as a key found for an undeclared name. Both are right as far as they go: neither names the clause.
#[test]
fn an_iterator_without_an_argument_is_told_as_outside() {
    let src = |own: &str| {
        format!(
            "module t;
  {own}
  int q[$];
  int n;
  initial begin
    q.push_back(3);
    n = q.sum() with (item > 1 ? item : 0);
    #1 $display(\"%0d\", n);
    $finish;
  end
endmodule
"
        )
    };
    let o = names_of(&src(""));
    total("iterator", &o);
    assert_eq!(calls(&o, "DEFERRED(outside)"), 2, "{o:?}");
    assert!(o.judged.rows.is_empty(), "{o:?}");
    let o = names_of(&src("localparam int item = 5;"));
    total("iterator and constant", &o);
    assert_eq!(calls(&o, "DEFERRED(outside)"), 1, "{o:?}");
    assert_eq!(calls(&o, "DISAGREE(UNDECLARED)"), 1, "{o:?}");
}

/// What the binder does not tell: the label of a block inside an assertion's action (16.14). The descent that collects a
/// process's labels leaves actions out (`for_each_nested_stmt`), so the `a` of `a.v` is taken for the module's struct
/// although the block `a` of the same scope is the nearer one (9.3.4, 26.3 a). vita refuses that block's own variable.
/// The label of the assertion itself is a scope as well (23.6: `top.m_i.C1.A2` ; 16.14), and the parser drops it: the `a`
/// of `a.b.v` is the module's struct for the walk and for the binder.
#[test]
fn a_label_in_an_assertions_action_is_not_told() {
    let of = |ty: &str, read: &str, label: &str, block: &str| {
        names_of_any(&format!(
            "module t;
  typedef struct packed {{ int v; }} in_t;
  typedef struct packed {{ in_t b; }} out_t;
  {ty} a;
  reg c = 0;
  if (1) begin : g
    initial #1 $display(\"%0d\", {read});
    {label} assert property (@(posedge c) 1'b1) begin : {block} int v; v = 9; end
  end
endmodule
"
        ))
    };
    for (n, o) in [
        ("action label", of("in_t", "a.v", "", "a")),
        ("assertion label", of("out_t", "a.b.v", "a:", "b")),
    ] {
        total(n, &o);
        assert!(calls(&o, "AGREE") > 0, "{n}: {o:?}");
        // the head `a` of the path is told as the module's, not left to a slice that does not own it
        assert_eq!(calls(&o, "DEFERRED(UNRULED)"), 0, "{n}: {o:?}");
        assert!(o.judged.rows.is_empty(), "{n}: {o:?}");
    }
}

/// What neither side sees: a name the parser answers itself, so that the tree holds a number in its place. It folds the
/// index of a path and the bounds of a type that is handed over or only asked for from its own table of constants
/// (hdl-parser's const_fold.rs), answers a dimension query of a packed name (packed_md.rs) and `first`, `last`, `num`
/// of an enum variable (enums.rs), and writes the values of a class's own parameters into the class's copy
/// (monomorph.rs, 8.25). No door is asked for such a name and it stands in no count.
#[test]
fn a_name_the_parser_answers_has_no_occurrence() {
    let of = |index: &str, bound: &str, query: &str, label: &str, own: &str| {
        names_of(&format!(
            "module m #(parameter type t_t = logic) ();
  t_t x;
endmodule
module t;
  localparam int i = 0;
  parameter [1:0][3:0] pm = 8'h5a;
  typedef enum {{A = 3, B}} e_t;
  typedef logic [7:0] d_t [0:{bound}];
  e_t e = B;
  class c_t #(int w = 2);
    function int f();
      return {own};
    endfunction
  endclass
  c_t #(3) c;
  m #(.t_t(logic [{bound}:0])) u ();
  for (genvar q = 0; q < 2; q++) begin : g int v = q + 7; end
  initial begin
    c = new;
    #1 $display(\"%0d %0d %0d\", g[{index}].v, {query}, {label});
    #1 $display(\"%0d %0d\", c.f(), $bits(d_t));
    $finish;
  end
endmodule
"
        ))
    };
    let numbers = of("0", "0", "1", "3", "3");
    total("numbers", &numbers);
    for (what, o) in [
        ("a path's index", of("i", "0", "1", "3", "3")),
        ("a type's bound", of("0", "i", "1", "3", "3")),
        ("a dimension query", of("0", "0", "$left(pm)", "3", "3")),
        ("an enum's method", of("0", "0", "1", "e.first", "3")),
        ("a class's own parameter", of("0", "0", "1", "3", "w")),
    ] {
        assert_eq!(o.seen, numbers.seen, "{what}");
        assert_eq!(o.judged.verdicts, numbers.judged.verdicts, "{what}");
    }
    // a sixth place: the index key of an array's pattern is a constant expression (10.9.1), and the tree keeps the name in
    // front of a `:` as a member's text. vita refuses the pattern (E3009), so the occurrences themselves are counted
    let occurrences = |pattern: &str| {
        let src = format!(
            "module t;
  localparam int K = 2;
  int a [0:3] = '{{{pattern}}};
endmodule
"
        );
        let (toks, _) = hdl_lexer::lex(&src);
        let (su, errs) = hdl_parser::parse(&toks, &src);
        assert!(errs.is_empty(), "{pattern}: {errs:?}");
        hdl_ast::number::number_walk(&mut su.expect("unit")).uses
    };
    let plain = occurrences("default: 1");
    assert_eq!(occurrences("K: 5, default: 1"), plain);
    assert_eq!(occurrences("default: K"), plain + 1);
}

/// What the binder tells wrong and no door asks: an argument of a `randomize` call. `o.randomize(x)` names a variable of
/// the object's class (18.11) and is given the module's `x` ; `randomize(x) with {..}` names one of the scope around the
/// call (18.12) and is left to the class slice. vita refuses both calls (E3009) before it reads the argument, so a call
/// that names nothing leaves the same counts.
#[test]
fn a_randomize_argument_is_asked_at_no_door() {
    let of = |call: &str| {
        names_of_any(&format!(
            "module t;
  int x = 100, r;
  class c_t; rand int x; endclass
  c_t o;
  initial begin
    o = new;
    r = {call};
    #1 $display(\"%0d\", r);
    $finish;
  end
endmodule
"
        ))
    };
    for (named, plain) in [
        ("o.randomize(x)", "o.randomize(null)"),
        (
            "randomize(x) with { x > 2; }",
            "randomize() with { 2 > 1; }",
        ),
    ] {
        let (o, p) = (of(named), of(plain));
        total(named, &o);
        assert_eq!(o.seen, p.seen, "{named}");
        assert_eq!(o.judged.verdicts, p.judged.verdicts, "{named}");
        assert!(o.judged.rows.is_empty(), "{o:?}");
    }
}

/// What the binder does not tell: a loop's own variable where the parser forgot to rename it. The parser gives a typed
/// `for` variable a name of its own and rewrites the body, but not the event of an intra-assignment control, so the `i`
/// of `x <= @(i) 7` reaches the walk and the binder as the module's `i` and no row stands (12.7.1 gives the loop's:
/// iverilog and verilator print 7, vita 0). With no `i` outside the loop the use has no declaration at all.
#[test]
fn a_loop_name_the_parser_leaves_is_not_told() {
    let src = |outer: &str| {
        format!(
            "module top;
  {outer}
  int x;
  initial begin
    for (int i = 0; i < 1; i++) begin
      x <= @(i) 7;
      #1 i = 5;
      #1 $display(\"%0d\", x);
    end
    $finish;
  end
endmodule
"
        )
    };
    let o = names_of(&src("int i = 100;"));
    total("loop name", &o);
    assert!(o.judged.rows.is_empty(), "{o:?}");
    assert_eq!(calls(&o, "DEFERRED(outside)"), 0, "{o:?}");
    let o = names_of_any(&src(""));
    total("loop name alone", &o);
    assert!(calls(&o, "DEFERRED(outside)") > 0, "{o:?}");
    // two more places the rewrite gets wrong, both silent: it goes into a `with` clause whose iterator is spelled like the
    // loop's variable (7.12: 120, vita 30), and it stops in front of the loop's block where that block declares the name
    // again behind a use (6.21: 207, vita 300)
    let with = "int q[3] = '{1, 2, 3};
  int s = 0;
  initial begin
    for (int i = 0; i < 2; i++) s = s + q.sum(i) with (i * 10);";
    let again = "int s = 0;
  initial begin
    for (int i = 3; i < 5; i++) begin
      automatic int j = i;
      automatic int i = 100;
      s = s + j + i;
    end";
    for (n, body) in [("with", with), ("again", again)] {
        let o = names_of(&format!(
            "module t;\n  {body}\n    #1 $display(\"%0d\", s);\n    $finish;\n  end\nendmodule\n"
        ));
        total(n, &o);
        assert!(o.judged.rows.is_empty(), "{n}: {o:?}");
        assert_eq!(calls(&o, "DEFERRED(outside)"), 0, "{n}: {o:?}");
    }
}

/// What the binder does not tell: a variable of an unpacked struct read whole. The parser keeps such a variable as its
/// members, so no declarator of its name is in the tree ; where it does not split the read as well (a delayed copy, a
/// `%u` argument, a queue of structs) the name has nothing to bind to. vita refuses each of these programs ("undeclared").
#[test]
fn a_struct_variable_read_whole_has_no_declaration() {
    let o = names_of_any(
        "module top;
  typedef struct { int a; logic [7:0] b; } s_t;
  s_t p, q;
  initial begin
    q.a = 1;
    p = #2 q;
    $display(\"%0d\", p.a);
    $finish;
  end
endmodule
",
    );
    total("struct whole", &o);
    assert!(calls(&o, "DEFERRED(outside)") > 0, "{o:?}");
    assert!(calls(&o, "AGREE") > 0, "{o:?}");
    assert!(o.judged.rows.is_empty(), "{o:?}");
}

/// What the binder does not tell: a type's name where an expression may stand (`$bits(s_t)`, 20.6.2 ; `m [T]`, 7.8). The
/// tree does not keep the declaration of the type, so the binder looks past it. With an outer variable or constant of the
/// spelling the use is told as that one, as the walk finds it, and no row stands (23.9 gives the function's type and the
/// block's: by hand and verilator 5.054 16 and 9, vita 32 and x) ; with none it is told as declared nowhere, and vita refuses.
#[test]
fn a_type_name_at_a_value_position_is_not_told() {
    let record = |outer: &str| {
        names_of_any(&format!(
            "module t;
  {outer}
  function automatic int f();
    typedef struct {{ logic [7:0] a; logic [7:0] b; }} s_t;
    return $bits(s_t);
  endfunction
  initial begin #1 $display(\"%0d\", f()); $finish; end
endmodule
"
        ))
    };
    let key = |outer: &str| {
        names_of_any(&format!(
            "module t;
  {outer}
  if (1) begin : g
    localparam type T = byte;
    bit [7:0] m [T];
    initial begin m[8'sd100] = 8'd9; #1 $display(\"%0d\", m[8'sd100]); end
  end
endmodule
"
        ))
    };
    for (n, hidden, alone) in [
        ("$bits", record("int s_t = 5;"), record("")),
        ("a key type", key("localparam int T = 4;"), key("")),
    ] {
        total(n, &hidden);
        assert!(calls(&hidden, "AGREE") > 0, "{n}: {hidden:?}");
        assert_eq!(calls(&hidden, "DEFERRED(outside)"), 0, "{n}: {hidden:?}");
        assert_eq!(calls(&hidden, "DEFERRED(S9)"), 0, "{n}: {hidden:?}");
        assert!(hidden.judged.rows.is_empty(), "{n}: {hidden:?}");
        total(n, &alone);
        assert!(calls(&alone, "DEFERRED(outside)") > 0, "{n}: {alone:?}");
        assert!(alone.judged.rows.is_empty(), "{n}: {alone:?}");
    }
}

/// Told too wide: a net implied in front of an import of the same scope. The import supplies nothing in front of itself
/// (26.3), so `n` is the net its own assignment implies (6.10) ; the binder leaves it to the imports' slice, for there the
/// name may be one of the compilation unit's that the parser copied into no scope. Never wrong: it names no declaration.
#[test]
fn a_net_implied_in_front_of_an_import_is_left_to_the_imports() {
    let of = |import: &str| {
        let o = names_of(&format!(
            "package pk;
  localparam int K = 9;
endpackage
module top;
  assign n = 1'b1;
  wire y = n;
  {import}
  initial #1 $display(\"%b %b\", y, n);
endmodule
"
        ));
        total(import, &o);
        assert!(odd(&o).is_empty(), "{import}: {o:?}");
        o
    };
    let (with, without) = (of("import pk::*;"), of(""));
    assert_eq!(calls(&without, "DEFERRED(S9)"), 0, "{without:?}");
    assert!(calls(&with, "DEFERRED(S9)") > 0, "{with:?}");
    assert!(calls(&with, "AGREE") < calls(&without, "AGREE"), "{with:?}");
}

/// Told too wide, by one reading of 26.2: a name in a package that an import of the compilation unit offers. "A package
/// shall not refer to items defined in the compilation unit scope" ; if that covers what the unit only imports, nothing
/// declares `U` in `pb`. 26.3 searches the compilation unit last, its imports included (3.12.1), and iverilog and verilator
/// both print 42. The binder asks the unit's imports for a package as for a module and leaves the name to their slice, which
/// has to settle it. Never wrong: it names no declaration, and vita refuses the program.
#[test]
fn a_package_name_a_unit_import_offers_is_left_to_the_imports() {
    let of = |front: &str, behind: &str| {
        let o = names_of_any(&format!(
            "package pa;
  localparam int U = 42;
endpackage
{front}
package pb;
  localparam int Z = U;
endpackage
{behind}
module top;
  initial #1 $display(\"%0d\", pb::Z);
endmodule
"
        ));
        total(front, &o);
        assert!(o.judged.rows.is_empty(), "{o:?}");
        o
    };
    let o = of("import pa::*;", "");
    assert!(calls(&o, "DEFERRED(S9)") > 0, "{o:?}");
    assert_eq!(calls(&o, "DEFERRED(outside)"), 0, "{o:?}");
    let o = of("", "import pa::*;");
    assert_eq!(calls(&o, "DEFERRED(S9)"), 0, "{o:?}");
    assert!(calls(&o, "DEFERRED(outside)") > 0, "{o:?}");
}

/// A `.*` port's connection is an identifier elaborate builds (23.3.2.4): its doors are asked with a forged use, which
/// names no occurrence.
#[test]
fn a_wildcard_port_asks_with_a_forged_use() {
    let o = names_of(
        "module sub(input logic a, output logic y); assign y = ~a; endmodule
module top;
  logic a, y;
  sub s(.*);
  initial begin a = 1'b0; #1 $display(\"%b\", y); $finish; end
endmodule
",
    );
    total("wild", &o);
    let forged: Vec<_> = o
        .seen
        .iter()
        .filter(|r| r.1 == "Forged")
        .map(|r| (r.0.as_str(), r.2))
        .collect();
    let want = [
        ("KeyAnyConstOrNet", 1),
        ("KeyNet", 2),
        ("Bare", 1),
        ("NetScoped", 2),
    ];
    assert_eq!(forged, want, "{o:?}");
    assert_eq!(calls(&o, "FORGED"), 6, "{o:?}");
}

/// 26.3: a name an import may supply (its scope's, the compilation unit's, a generate block's beside the module's own
/// declaration) is left to its slice: the binder names no declaration, so no call is judged by a wrong one. Kills MB7
/// (an import does not end the chain).
#[test]
fn a_name_an_import_may_supply_is_left_to_its_slice() {
    let port = |unit: &str, own: &str| {
        format!(
            "package p; localparam int K = 5; logic [7:0] pv; endpackage
{unit}
module sub(input int a, output logic [7:0] y); assign y = a + 1; endmodule
module t;
  {own}
  logic [7:0] q;
  sub s(.a(K), .y(pv));
  assign q = K + 1;
  initial begin #1 $display(\"%0d %0d %0d\", pv, q, K); $finish; end
endmodule
"
        )
    };
    let block = "package p; localparam int V = 7; endpackage
module t;
  import p::*;
  localparam int V = 1;
  if (1) begin : g
    import p::*;
    initial begin #1 $display(\"%0d\", V); end
  end
  initial #2 $finish;
endmodule
";
    for (n, src) in [
        ("scope", port("", "import p::*;")),
        ("unit", port("import p::*;", "")),
        ("block", block.to_string()),
    ] {
        let o = names_of(&src);
        total(n, &o);
        assert!(calls(&o, "DEFERRED(S9)") > 0, "{n}: {o:?}");
        assert!(odd(&o).is_empty(), "{n}: {o:?}");
    }
}

/// 26.3: a use written in front of a declaration of its block means the one further out ; the walks take the later one
/// (`gen-param-later-walk`, and the same with a variable): `DISAGREE(ORDER)`. With no other declaration of the name the
/// later one is meant. Kills MB8 (the order not asked) and MD10 (such a key is no class of its own).
#[test]
fn a_later_declaration_found_for_an_earlier_use_is_an_order_disagreement() {
    let src = |outer: &str| {
        format!(
            "module t;
  {outer}
  int r;
  if (1) begin : b
    initial begin #1 r = x; end
    int x = 9;
  end
  initial begin #2 $display(\"%0d\", r); $finish; end
endmodule
"
        )
    };
    let o = names_of(&src("int x = 5;"));
    total("outer", &o);
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
        .collect();
    assert_eq!(
        rows,
        BTreeSet::from([("DISAGREE(ORDER)", "t.b[0].x", "t.x")]),
        "{o:?}"
    );
    let o = names_of(&src(""));
    total("alone", &o);
    assert!(o.judged.rows.is_empty(), "{o:?}");
    assert!(odd(&o).iter().all(|r| r.1 == "DECLINE(TYPE)"), "{o:?}");
}

/// Programs whose use means another declaration than the one written last or outermost, by one rule each, and the row
/// (verdict, found, meant ; `-`: vita mints no net for it) of the doors that found the wrong one.
const PLACED: &[(&str, &str, [&str; 3])] = &[
    // 6.10: `n` in the block is a net of the block, not the module's later one (iverilog: 1 z ; vita: 1 1)
    (
        "net in front of a net",
        "module t;
  logic a = 1'b1;
  wire y, z;
  if (1) begin : g
    assign n = a;
    assign y = n;
  end
  buf b0(z, n);
  initial #1 begin $display(\"%b %b\", y, z); $finish; end
endmodule
",
        ["DISAGREE(ORDER)", "t.n", "-"],
    ),
    // the same in front of a declared net (vita refuses: E3010)
    (
        "net in front of a wire",
        "module t;
  logic a = 1'b1;
  wire y;
  if (1) begin : g
    assign n = a;
    assign y = n;
  end
  wire n;
  initial #1 begin $display(\"%b\", y); $finish; end
endmodule
",
        ["DISAGREE(ORDER)", "t.n", "-"],
    ),
    // 27.5: the name of a case item's block hides the module's net, though the case item is the construct's second
    (
        "case item's label",
        "module t;
  wire [3:0] sel = 4'd9;
  if (1) begin : o
    case (2)
      1: begin : one logic q = 1; end
      2: begin : sel logic q = 1; end
    endcase
    initial begin #1 $display(\"%0d\", sel + 0); $finish; end
  end
endmodule
",
        ["DISAGREE(KIND)", "t.sel", "t.o[0].sel"],
    ),
    // 27.5: an else branch's
    (
        "else branch's label",
        "module t;
  wire [3:0] sel = 4'd9;
  if (1) begin : o
    if (0) begin : one end
    else begin : sel logic q = 1; end
    initial begin #1 $display(\"%0d\", sel + 0); $finish; end
  end
endmodule
",
        ["DISAGREE(KIND)", "t.sel", "t.o[0].sel"],
    ),
    // 26.3 a): a nested scope is visible in front of itself
    (
        "later label",
        "module t;
  wire [3:0] sel = 4'd9;
  if (1) begin : o
    initial begin #1 $display(\"%0d\", sel + 0); $finish; end
    if (1) begin : sel logic q = 1; end
  end
endmodule
",
        ["DISAGREE(KIND)", "t.sel", "t.o[0].sel"],
    ),
    // 26.3 a), 9.3.4: a process's labelled block is such a scope
    (
        "later process's label",
        "module t;
  wire [3:0] sel = 4'd9;
  if (1) begin : o
    initial begin #1 $display(\"%0d\", sel + 0); $finish; end
    initial begin : sel #1; end
  end
endmodule
",
        ["DISAGREE(KIND)", "t.sel", "-"],
    ),
    // 26.3 a): so is a routine
    (
        "later function",
        "module t;
  parameter int W = 6;
  if (1) begin : g
    logic [W-1:0] v = '1;
    function automatic int W(input int x); return x; endfunction
    initial begin #1 $display(\"%0d\", $bits(v)); $finish; end
  end
endmodule
",
        ["DISAGREE(KIND)", "t.W", "-"],
    ),
    // 23.2.2.1: the port is declared from its first declaration on (iverilog 1 ; vita 12)
    (
        "port declared twice",
        "module sub(en, q);
  input [3:0] en;
  output [3:0] q;
  if (1) begin : g
    assign q = en;
    localparam logic [3:0] en = 4'd12;
  end
  wire [3:0] en;
endmodule
module t;
  logic [3:0] e = 1;
  wire [3:0] q;
  sub s(e, q);
  initial begin #1 $display(\"%0d\", q); $finish; end
endmodule
",
        ["DISAGREE(ORDER)", "t.s.g[0].en", "t.s.en"],
    ),
];

/// 6.10, 23.2.2.1, 26.3, 27.5: the place and the kind of a declaration decide what a use means. Kills MB19 (the net
/// position not asked for what stands in front of it), MB20 (the first branch's label only), MB21 (a nested scope by its
/// place), MB23 (a port from its second declaration on).
#[test]
fn a_rule_of_place_or_kind_puts_a_row() {
    for (n, src, want) in PLACED {
        let o = names_of_any(src);
        total(n, &o);
        let rows: BTreeSet<_> = o
            .judged
            .rows
            .iter()
            .map(|r| [r.verdict.as_str(), r.found.as_str(), r.record.as_str()])
            .collect();
        assert_eq!(rows, BTreeSet::from([*want]), "{n}: {o:?}");
    }
}

/// The same rules on programs vita reads right: no row. The port's first declaration, a type of its name in the block
/// behind the use (23.2.2.1) ; an import behind the use, in its scope's and in the compilation unit's (26.3, 3.12.1: it
/// supplies nothing there, so the constant further out is told as found) ; a label inside begin-end (27.5: a name of that
/// block alone). Kills MB22 (an import from the start of its scope).
#[test]
fn a_rule_of_place_or_kind_leaves_a_right_read_alone() {
    let twin = "module sub(en, q);
  input en;
  output q;
  if (1) begin : g
    assign q = en;
    typedef logic en;
  end
  wire en;
endmodule
module t;
  logic e = 1;
  wire q;
  sub s(e, q);
  initial begin #1 $display(\"%0d\", q); $finish; end
endmodule
";
    let import = "package p; localparam int J = 40; endpackage
module t;
  localparam int K = 3;
  if (1) begin : h
    localparam int A = K;
    initial begin #1 $display(\"%0d\", A); $finish; end
  end
endmodule
import p::*;
";
    let label = "module t;
  wire [3:0] sel = 4'd9;
  if (1) begin : o
    if (1) begin if (1) begin : sel logic q = 1; end end
    initial begin #1 $display(\"%0d\", sel + 0); $finish; end
  end
endmodule
";
    for (n, src) in [("twin", twin), ("import", import), ("label", label)] {
        let o = names_of(src);
        total(n, &o);
        assert!(calls(&o, "AGREE") > 0, "{n}: {o:?}");
        assert_eq!(calls(&o, "DEFERRED(S9)"), 0, "{n}: {o:?}");
        assert!(odd(&o).is_empty(), "{n}: {o:?}");
    }
}

/// A clocking event's `iff` is a value position like its edge: each name in it has an answer (form 11 left it with none).
/// Kills MB24 (the condition not walked).
#[test]
fn a_clocking_events_condition_is_bound() {
    let o = names_of(
        "module t;
  logic ck = 0, en = 1, d = 1;
  clocking cb @(posedge ck iff en);
    input d;
  endclocking
  always #1 ck = ~ck;
  initial begin @(cb); $display(\"%0d\", cb.d); $finish; end
endmodule
",
    );
    total("clocking", &o);
    assert!(calls(&o, "DEFERRED(S7)") > 0, "{o:?}");
    assert!(o.judged.unbound.is_empty(), "{o:?}");
}

/// The found declaration stands in a scope around the meant one's (23.9 upside down): a wide parameter passed by for the
/// narrow one outside, also when both are written behind the use (the order decides nothing there), and a constant
/// function's formal, which the evaluator mints nowhere, for the module's constant array. Kills MD12 (no class of its
/// own) and MD14 (any later declaration a question of order).
#[test]
fn an_outer_declaration_found_for_an_inner_name_is_a_shadow_disagreement() {
    let wide = "module top;
  localparam P = 3;
  if (1) begin : b
    localparam [64:0] P = 65'h1_0000_0000_0000_0009;
    initial #1 $display(\"%0d %0d\", (P > 65'd100), (P == 3));
  end
  initial #2 $finish;
endmodule
";
    let later = "module top;
  if (1) begin : b
    localparam Z = P;
    localparam [64:0] P = 65'h1_0000_0000_0000_0009;
    initial #1 $display(\"%0d\", Z);
  end
  localparam P = 3;
  initial #2 $finish;
endmodule
";
    let formal = "module t;
  localparam logic [7:0] A [0:1] = '{8'hFC, 8'h02};
  function automatic logic f(input logic [15:0] A); f = ((A[1] - 1'b1) == 1'b1); endfunction
  localparam L = f(16'h0000);
  initial #1 $display(\"%0d\", L);
  initial #2 $finish;
endmodule
";
    let v = "DISAGREE(SHADOW)";
    for (n, src, want) in [
        ("wide", wide, vec![(v, "top.P", "top.b[0].P")]),
        // the first walk comes before the inner P is minted
        (
            "later",
            later,
            vec![(v, "top.P", "-"), (v, "top.P", "top.b[0].P")],
        ),
        ("formal", formal, vec![(v, "t.A", "-")]),
    ] {
        let o = names_of_any(src);
        total(n, &o);
        let hit = |r: &&elaborate::NameRow| r.verdict.starts_with("DISAGREE");
        let rows: BTreeSet<_> = o
            .judged
            .rows
            .iter()
            .filter(hit)
            .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
            .collect();
        assert_eq!(rows, want.into_iter().collect(), "{n}: {o:?}");
    }
}

/// The branches of a conditional generate may share a label (27.5), so one key text names a net of each. A name of the
/// other branch is outside the use: `DISAGREE(LEAK)`, no shadow. The walk gets there because the condition reads the
/// later K (the `DISAGREE(ORDER)` rows). Kills MB18 (a branch taken for the whole construct).
#[test]
fn a_name_of_the_other_generate_branch_is_a_leak() {
    let src = "module top;
  localparam K = 99;
  if (1) begin : gb
    if (K == 99) begin : g wire [7:0] w = 8'd200; initial #1 $display(\"%0d\", w); end
    else begin : g wire [3:0] w = 4'd9; initial #1 $display(\"%0d\", w); end
    localparam K = 1;
  end
  initial #2 $finish;
endmodule
";
    let o = names_of(src);
    total("branch", &o);
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .map(|r| (r.verdict.as_str(), r.found.as_str()))
        .collect();
    assert_eq!(
        rows,
        BTreeSet::from([
            ("DISAGREE(ORDER)", "top.gb[0].K"),
            ("DISAGREE(LEAK)", "top.gb[0].g[0].w")
        ]),
        "{o:?}"
    );
}

/// The maps of an inlined task answer by text (13.5): a block's local of a formal's spelling is answered by the formal,
/// and a free name of a task the body calls by the caller's formal. Both programs run wrong (3 for 40, 6 for 12) ; the
/// verdict is `DISAGREE(SUBST)`, and the formal's own uses stay `SUBST`. The block is in a loop and reads its `x`
/// before it writes it: §5.2 Q-PKGBLKLEAK leaves such a design as it is, where it gives any other block's `x` a name of its own.
/// Kills MD13 (such an answer counted as `SUBST`).
#[test]
fn a_map_that_answers_for_another_declaration_is_a_subst_disagreement() {
    let local = "module t;
  task k(input int x, output int y);
    repeat (1) begin : m int x; y = x; x = 40; y = x; end
  endtask
  int r;
  initial begin #1 k(3, r); $display(\"%0d\", r); $finish; end
endmodule
";
    let free = "module t;
  int x = 9;
  task g(input int q, output int o); o = x + q; endtask
  task k(input int x, output int y); g(x, y); endtask
  int r;
  initial begin #1 k(3, r); $display(\"%0d\", r); $finish; end
endmodule
";
    for (n, src, end) in [("local", local, ".x"), ("free", free, "t.x")] {
        let o = names_of(src);
        total(n, &o);
        let rows: Vec<_> = o.judged.rows.iter().collect();
        assert!(!rows.is_empty(), "{n}: {o:?}");
        for r in rows {
            assert_eq!(r.verdict, "DISAGREE(SUBST)", "{n}: {r:?}");
            assert_eq!(r.found, "-", "{n}: {r:?}");
            assert!(r.record.ends_with(end), "{n}: {r:?}");
        }
    }
}

/// A module's name that nothing in its scope chain declares (23.9: an instance's border ends the search), answered from
/// the instantiating module. Kills MD11 (a key found for an undeclared name passed over as a deferral).
#[test]
fn a_key_found_for_an_undeclared_name_is_a_disagreement() {
    let o = names_of_any(
        "module child (input logic [3:0] p);
  initial #1 $display(\"%m W=%0d\", W);
endmodule
module top;
  localparam int W = 7;
  logic [7:0] bus = 8'hA5;
  child u[1:0] (.p(bus));
  initial #2 $finish;
endmodule
",
    );
    total("undeclared", &o);
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
        .collect();
    assert_eq!(
        rows,
        BTreeSet::from([("DISAGREE(UNDECLARED)", "top.W", "-")]),
        "{o:?}"
    );
}

/// A type's range is text of the type's scope (6.18): the parser copies it to each use, and vita folds it there. A
/// block that declares a name of the range gives it another value: the found declaration's scope does not hold the use.
#[test]
fn a_type_range_read_in_an_inner_scope_is_a_leak() {
    let o = names_of(
        "module t;
  localparam int W = 8;
  typedef logic [W-1:0] b_t;
  if (1) begin : g
    localparam int W = 3;
    b_t x = 8'hFF;
    initial begin #1 $display(\"%0d %0d\", x, $bits(x)); end
  end
  initial #2 $finish;
endmodule
",
    );
    total("range", &o);
    let rows: BTreeSet<_> = o
        .judged
        .rows
        .iter()
        .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
        .collect();
    let want = BTreeSet::from([("DISAGREE(LEAK)", "t.g[0].W", "t.W")]);
    assert_eq!(rows, want, "{o:?}");
}

/// 23.2.2.1: a non-ANSI port and its own variable declaration are one declaration. Kills MB10 (the port's declarator
/// stands for both: elaborate mints the variable's).
#[test]
fn a_port_and_its_variable_are_one_declaration() {
    let o = names_of(
        "module sub(a, y);
  input [3:0] a;
  output [3:0] y;
  reg [3:0] y;
  always @(a) y = a + 1;
endmodule
module t;
  reg [3:0] a;
  wire [3:0] y;
  sub s(a, y);
  initial begin a = 0; #1 a = 3; #1 $display(\"%0d\", y); $finish; end
endmodule
",
    );
    total("twin", &o);
    assert!(odd(&o).is_empty(), "{o:?}");
}

// ── S5b: what the record tells inexactly (each program below is right or refused by the standard ; the record's
// verdict is the one pinned) ──

/// What the binder tells wrong: a name the compilation unit declares and a scope declares as well. The parser copies the
/// unit's item into the scope only for the kinds it lists, so an enum label of the scope (`X` here, a typedef in the unit)
/// stands beside the copy and the first is kept. The use means the scope's own declaration (23.9, 26.3: the unit is searched
/// last ; iverilog, verilator and vita print 2). The record says the unit's typedef, which mints no object, and the walk's
/// find, the label, is a disagreement of kind. A process's body and a function's body.
#[test]
fn a_unit_item_copied_beside_the_scopes_own_declaration_stands_for_it() {
    let process = "typedef int X;
module top;
  typedef enum { X = 2 } e_t;
  initial begin #1 $display(\"X=%0d\", X); $finish; end
endmodule
";
    let routine = "typedef int X;
module top;
  typedef enum { X = 2 } e_t;
  int r;
  function automatic int f(); return X; endfunction
  initial begin r = f(); #1 $display(\"X=%0d\", r); $finish; end
endmodule
";
    for (n, src) in [("process", process), ("routine", routine)] {
        let o = names_of(src);
        total(n, &o);
        let rows: BTreeSet<_> = o
            .judged
            .rows
            .iter()
            .map(|r| (r.verdict.as_str(), r.found.as_str(), r.record.as_str()))
            .collect();
        assert_eq!(
            rows,
            BTreeSet::from([("DISAGREE(KIND)", "top.X", "-")]),
            "{n}: {o:?}"
        );
        assert_eq!(calls(&o, "DISAGREE(KIND)"), 4, "{n}: {o:?}");
    }
}

/// What the record tells inexactly: a name that nothing declares, answered by the map of an inlined task (13.5). `g` reads
/// an `x` that no scope around it declares (23.9), and the program is refused (iverilog and verilator) ; vita prints 42,
/// because the caller `f`'s formal `x` answers by its text. The door's answer is told as left to no slice (`outside`: the
/// binder names no declaration) ; `DISAGREE(UNDECLARED)` is the verdict of a key a walk found for such a name.
#[test]
fn a_map_that_answers_a_name_nothing_declares_is_told_as_outside() {
    let o = names_of(
        "module top;
  int v = 42;
  int r;
  task g(output int o); o = x; endtask
  task f(input int x, output int o); g(o); endtask
  initial begin #1 f(v, r); $display(\"r=%0d\", r); $finish; end
endmodule
",
    );
    total("undeclared", &o);
    assert!(
        o.judged
            .verdicts
            .iter()
            .any(|(w, v, _)| w == "Bare" && v == "DEFERRED(outside)"),
        "{o:?}"
    );
    assert_eq!(calls(&o, "DEFERRED(outside)"), 2, "{o:?}");
    assert_eq!(calls(&o, "DISAGREE(UNDECLARED)"), 0, "{o:?}");
}

/// What the record tells inexactly: a package item that a caller's argument answers (13.5, 26.3). The package's function
/// `g` reads the package's `x` ; the task `f` that calls it has a formal `x` of the same spelling, and the map of the
/// formal answers the read by its text (vita prints 99 ; iverilog and verilator 10). The binder binds the read to the
/// package's declaration, which is right, and the answer is told as one given off the chain (`SUBST(OFFCHAIN)`), not as
/// a substitution of the formal for another declaration (`DISAGREE(SUBST)`: the words of a function's own names).
#[test]
fn a_callers_argument_that_answers_a_package_item_is_told_off_the_chain() {
    let o = names_of(
        "package p;
  localparam int x = 10;
  function int g(input int dummy); return x + dummy; endfunction
endpackage
module top;
  int v = 99;
  int r;
  task f(input int x, output int o); o = p::g(0); endtask
  initial begin #1 f(v, r); $display(\"r=%0d\", r); $finish; end
endmodule
",
    );
    total("package item", &o);
    assert_eq!(calls(&o, "SUBST(OFFCHAIN)"), 1, "{o:?}");
    assert_eq!(calls(&o, "DISAGREE(SUBST)"), 0, "{o:?}");
}

/// What the record tells inexactly: a door that finds nothing for a declaration its own table holds is told as declined
/// by type whenever the type is not a plain one, so the miss stands in no count of misses. A real parameter in a block
/// whose escaped label carries a dot (vita refuses the program): the door of plain values declines it by type (`KeyReal`),
/// and the one door that holds it, `KeyRealValueOrNet`, says `DISAGREE(NONE)`.
#[test]
fn a_real_parameter_a_door_misses_is_told_by_type_at_that_door() {
    let o = names_of_any(
        "module top;
  localparam real R = 1.5;
  if (1) begin : \\a.b 
    localparam real R2 = R + 1.0;
    initial #1 $display(\"%0f\", R2);
  end
endmodule
",
    );
    total("real", &o);
    let by = |door: &str, verdict: &str| {
        o.judged
            .rows
            .iter()
            .any(|r| r.door == door && r.verdict == verdict)
    };
    assert!(
        o.judged
            .verdicts
            .iter()
            .any(|(w, v, _)| w == "KeyReal" && v == "DECLINE(TYPE)"),
        "{o:?}"
    );
    assert!(!by("KeyReal", "DISAGREE(NONE)"), "{o:?}");
    assert!(by("KeyRealValueOrNet", "DISAGREE(NONE)"), "{o:?}");
}

/// The same for a dynamic array: a static task's formal `b` (13.5: an input formal is a variable of the task ; iverilog
/// and verilator accept the program, vita refuses `b`) stands in the table of nets under the task's own key, and the net
/// doors that find nothing for it say `DECLINE(TYPE)`: no call of the program is a `DISAGREE(NONE)`.
#[test]
fn a_dynamic_array_formal_no_door_finds_is_told_by_type() {
    let o = names_of_any(
        "module t;
byte arr[];
task consume(input byte b[]); b[0]=9; endtask
initial begin arr=new[2]; consume(arr); $finish; end endmodule
",
    );
    total("dynamic formal", &o);
    assert!(
        o.judged
            .verdicts
            .iter()
            .any(|(w, v, _)| w == "KeyNet" && v == "DECLINE(TYPE)"),
        "{o:?}"
    );
    assert_eq!(calls(&o, "DISAGREE(NONE)"), 0, "{o:?}");
}

/// What the record tells wrong: two compilation units of a library share one text. 3.12.1: an import of the unit stands in
/// the unit's own text and in no other unit's. The library's compose puts the items of several units in one tree
/// whose spans each start at 0 (the units' texts overlap), so the binder takes the second unit's `K` for a name that the
/// first unit's `import p::*;` stands in front of. `K` is the second unit's own implicit net (6.10: alone, every call
/// agrees) ; with the first unit before it, 18 calls are left to the imports' slice. The compose is the merge of the units'
/// items that the staged elaboration does.
#[test]
fn two_library_units_are_not_one_coordinate_space() {
    let a = "package p; localparam int K = 5; endpackage
import p::*;
module a(output logic [7:0] o); assign o = K; endmodule
";
    // the padding puts the second unit's uses at places behind the first unit's import
    let b = "// a second compilation unit: the import of the first is not one of this unit
// padding padding padding padding padding padding padding padding padding padding padding padding
module top;
  wire [7:0] o;
  a u(.o(o));
  assign K = 1'b1;
  wire y;
  assign y = K;
  initial begin #1 $display(\"o=%0d y=%b K=%b\", o, y, K); end
endmodule
";
    let alone = names_of_any(b);
    total("second unit alone", &alone);
    assert_eq!(calls(&alone, "DEFERRED(S9)"), 0, "{alone:?}");
    assert!(calls(&alone, "AGREE") > 0, "{alone:?}");
    let parse = |src: &str| {
        let (toks, le) = hdl_lexer::lex(src);
        assert!(le.is_empty(), "lex");
        let (su, pe) = hdl_parser::parse(&toks, src);
        assert!(pe.is_empty(), "parse");
        su.expect("unit")
    };
    let mut merged = hdl_ast::SourceUnit {
        items: Vec::new(),
        span: hdl_ast::Span { lo: 0, hi: 0 },
    };
    for src in [a, b] {
        merged.items.extend(parse(src).items);
    }
    let o = elaborate::elaborate_with_timescale(&merged, &Quiet, &BTreeMap::new(), -9)
        .1
        .name_dual;
    total("two units", &o);
    assert_eq!(calls(&o, "DEFERRED(S9)"), 18, "{o:?}");
}
