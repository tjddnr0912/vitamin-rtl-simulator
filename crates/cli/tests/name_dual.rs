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
        let bound: u64 = o.judged.bound.iter().map(|r| r.2).sum();
        let of: u64 = o.seen.iter().filter(|r| r.1 == "Of").map(|r| r.2).sum();
        assert!(of > 0 && o.judged.reach.value_asked > 0, "{name}: {o:?}");
        assert_eq!(bound, of, "{name}: one binder answer per numbered use");
        bad.extend(o.judged.unbound.iter().map(|u| format!("{name}: {u:?}")));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
