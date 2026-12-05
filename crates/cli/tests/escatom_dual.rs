//! §5.2 Q-ESCATOM EA1: the dual lane. Every cell of `tests/escatom/` (the L3 cells, each copied
//! from W/escatom/*/cells, the sources listed in plan9/probes/p1b/cells_manifest.tsv, and the EA1
//! build's own cells: `b1_*` from W/escatom/build1/cells, `b1c_*` from build1/cells_c, round c's
//! measured claims) is lexed, parsed and elaborated in-process as `vita`
//! does (`elaborate_with_timescale`), and the dual's drained log `Sidecars::escatom_dual` is read.
//! The dual runs in a debug build only, so the asserts are debug-only:
//! - E-SEEN / DUAL_PIN: per (cell, question) how often the record answered (`compared`) and how
//!   often it differed from PRE (`rows`), every pair with either > 0 listed ; a cell that does not
//!   lex, parse or elaborate is listed in OUTCOME with what the PRE path gives it, not dropped.
//! - TWLATE_PIN: per (cell, question) how many records an answer used are ambiguous at the drain
//!   (a record used before a later producer of the same text) ; every pair not listed is 0.
//! - H-MINT: x3, x4 and f1 are compared at least once and give 0 rows (names vita minted never
//!   meet a record question).
//! - AMBIG_PIN: per cell the records marked ambiguous (scope nodes, routine entries) ; every cell
//!   not listed is (0, 0).
//! - NONE_PIN: per listed (cell, question) the question is asked and the record never answers it
//!   (a key under an escaped atom or an ambiguous node ; round d).
//! - H-ORDER: each pair (the same design, two SOURCE orders) gives the same rows (as a multiset)
//!   and ambiguity counts. Measured in round c (a producer trace, W/escatom/build1/REPORT.txt): five
//!   pairs reverse the two producers' order (x5 / x5s, h1 / h2, h3 / h4, h5 / h6, b1_h5p / b1_h6p) ;
//!   three do not (f3 / f3s: one birth, the two calls' read order differs ; b1_f5v / b1_f5vr and
//!   b1_b13_g / b1_b13_gs: the generate block is interned first in both, the generate passes run
//!   before pass 8's child instances), so those three check source-order invariance only.
//!
//! The Hier question (a hierarchical name's leading element) is not asked here: it left EA1 for
//! §5.2 Q-NETBIND (owner 2026-12-05, RULINGS R-EA28 ; its answer needs each instance's module name,
//! IEEE 1800-2017 23.8, and the generate / array ranges, 27.4, which EA1's records do not hold), with
//! its cells, findings and the H-MINT / B9-1 checks it carried (W/escatom/build1/Q-NETBIND-input.d.txt).
//!
//! `escatom_dual_controls` plants a defect in a copy of the measured logs for each check and
//! asserts the check reports it (test-side mutations: no hook in elaborate, no env var).

use diag::{LogEvent, LogSink};
use elaborate::{DualOut, DualRow};
use std::collections::BTreeMap;
use std::path::Path;

struct Quiet;
impl LogSink for Quiet {
    fn emit(&self, _: LogEvent) {}
}

/// One cell: its outcome (`ok`, `elab-refused`, `lex-error`, `parse-error`) and the dual's log.
fn dual_of(src: &str) -> (&'static str, DualOut) {
    let (toks, le) = hdl_lexer::lex(src);
    if !le.is_empty() {
        return ("lex-error", DualOut::default());
    }
    let (su, pe) = hdl_parser::parse(&toks, src);
    if !pe.is_empty() {
        return ("parse-error", DualOut::default());
    }
    let Some(unit) = su else {
        return ("parse-error", DualOut::default());
    };
    let (ir, sc) = elaborate::elaborate_with_timescale(&unit, &Quiet, &BTreeMap::new(), -9);
    (
        if ir.is_some() { "ok" } else { "elab-refused" },
        sc.escatom_dual,
    )
}

fn cells() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/escatom");
    let mut v: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("tests/escatom")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "sv"))
        .map(|p| {
            (
                p.file_stem().unwrap().to_string_lossy().into_owned(),
                std::fs::read_to_string(&p).expect("read cell"),
            )
        })
        .collect();
    v.sort();
    v
}

/// Every cell's outcome and log.
fn measure() -> (BTreeMap<String, String>, BTreeMap<String, DualOut>) {
    let all = cells();
    assert!(!all.is_empty(), "no cell in tests/escatom");
    let mut out = BTreeMap::new();
    let mut logs = BTreeMap::new();
    for (name, src) in &all {
        let (outcome, d) = dual_of(src);
        out.insert(name.clone(), outcome.to_string());
        logs.insert(name.clone(), d);
    }
    (out, logs)
}

fn rows_q(d: &DualOut) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for r in &d.rows {
        *m.entry(format!("{:?}", r.q)).or_default() += 1;
    }
    m
}

/// (question) -> (compared, rows, tw_late) of one cell, every question with any count > 0.
fn per_q(d: &DualOut) -> BTreeMap<String, (u32, u32, u32)> {
    let rows = rows_q(d);
    let mut m = BTreeMap::new();
    for s in &d.seen {
        let q = format!("{:?}", s.q);
        let r = rows.get(&q).copied().unwrap_or(0) as u32;
        if s.compared > 0 || r > 0 || s.tw_late > 0 {
            m.insert(q, (s.compared, r, s.tw_late));
        }
    }
    m
}

/// (cell, question, compared, rows) measured on the EA1 build tree (debug build): every pair with
/// compared > 0 or rows > 0.
// §5.2 Q-ESCATOM EA1 (build): written from the measured run (debug)
const DUAL_PIN: &[(&str, &str, u32, u32)] = &[
    ("av8_bb1", "GenCur", 1, 0),
    ("av8_bb1", "RtnPkg", 4, 4),
    ("av8_bb1", "RtnIsPkg", 1, 0),
    ("av8_bb1", "RtnIsGen", 1, 0),
    ("av8_bb2", "RtnPkg", 4, 0),
    ("av8_bb2", "RtnIsPkg", 2, 0),
    ("av8_bb2", "RtnIsGen", 1, 0),
    ("av8_bb3", "GenCur", 1, 0),
    ("av8_bb3", "RtnPkg", 4, 4),
    ("av8_bb3", "RtnIsPkg", 1, 0),
    ("av8_bb3", "RtnIsGen", 1, 0),
    ("av8_bb4", "GenCur", 1, 0),
    ("av8_bb4", "RtnIsPkg", 1, 0),
    ("b1_b13_g", "WalkStep", 4, 0),
    ("b1_b13_gs", "WalkStep", 4, 0),
    ("b1_f5v", "WalkStep", 10, 0),
    ("b1_f5vr", "WalkStep", 10, 0),
    ("b1_h5p", "WalkStep", 6, 0),
    ("b1_h6p", "WalkStep", 5, 0),
    ("b1_u04_fs", "WalkStep", 23, 0),
    ("b1_u04_fs", "RtnPkg", 4, 0),
    ("b1_u04_fs", "RtnIsPkg", 2, 0),
    ("b1_u04_fs", "RtnIsGen", 1, 0),
    ("b1_u04_fs", "FuncSegment", 5, 0),
    ("b1_u04_is", "WalkStep", 34, 0),
    ("b1_u04_is", "IndexedSingleton", 3, 0),
    ("b1_u04_wa", "WalkStep", 36, 0),
    ("b1_u04_wa", "WalkAbove", 1, 0),
    ("b1c_arrx", "WalkStep", 4, 0),
    ("b1c_arrx", "WalkAbove", 2, 0),
    ("b1c_escdot", "WalkStep", 26, 20),
    ("b1c_glx", "WalkStep", 32, 0),
    ("b1c_pk2gg", "WalkStep", 68, 0),
    ("b1c_pk2gg", "RtnPkg", 9, 0),
    ("b1c_pk2gg", "RtnIsPkg", 2, 0),
    ("b1c_pk2gg", "RtnIsGen", 2, 0),
    ("b1c_pk2imp", "WalkStep", 34, 0),
    ("b1c_pk2imp", "RtnPkg", 13, 0),
    ("b1c_pk2imp", "RtnIsPkg", 5, 0),
    ("b1c_pk2imp", "RtnIsGen", 3, 0),
    ("b1c_r1pk2", "WalkStep", 55, 0),
    ("b1c_r1pk2", "RtnPkg", 13, 0),
    ("b1c_r1pk2", "RtnIsPkg", 4, 0),
    ("b1c_r1pk2", "RtnIsGen", 3, 0),
    ("b1c_r1pk2g", "WalkStep", 69, 0),
    ("b1c_r1pk2g", "RtnPkg", 9, 0),
    ("b1c_r1pk2g", "RtnIsPkg", 2, 0),
    ("b1c_r1pk2g", "RtnIsGen", 2, 0),
    ("b1c_root", "WalkStep", 8, 0),
    ("b1c_subx", "WalkStep", 4, 0),
    ("b1c_subx", "WalkAbove", 1, 0),
    ("b1d_f12_anc", "WalkStep", 31, 0),
    ("c01", "WalkStep", 1, 0),
    ("c02", "WalkStep", 1, 0),
    ("c03", "WalkStep", 24, 0),
    ("c04", "WalkStep", 18, 0),
    ("c05", "WalkStep", 1, 0),
    ("c06", "WalkStep", 1, 0),
    ("c07", "WalkStep", 1, 0),
    ("c08", "WalkStep", 2, 0),
    ("c10", "WalkStep", 1, 0),
    ("c11", "GenCur", 2, 0),
    ("c11", "RtnPkg", 6, 0),
    ("c11", "RtnIsPkg", 2, 0),
    ("c11", "RtnIsGen", 2, 0),
    ("c11", "RtnBare", 4, 0),
    ("c12", "WalkStep", 2, 0),
    ("c14", "WalkStep", 5, 0),
    ("c15", "WalkStep", 1, 0),
    ("c16", "WalkStep", 12, 0),
    ("c17", "WalkStep", 1, 0),
    ("c18", "WalkStep", 21, 6),
    ("c19", "WalkStep", 9, 3),
    ("f1", "WalkStep", 4, 0),
    ("f13", "WalkStep", 19, 0),
    ("f13", "GenCur", 2, 0),
    ("f3", "WalkStep", 17, 0),
    ("f3s", "WalkStep", 17, 0),
    ("f4", "WalkStep", 34, 0),
    ("f4", "GenCur", 1, 0),
    ("f4", "RtnPkg", 3, 0),
    ("f4", "RtnIsPkg", 1, 0),
    ("f4", "RtnIsGen", 1, 0),
    ("f4", "RtnBare", 2, 0),
    ("f5", "WalkStep", 8, 0),
    ("f7", "WalkStep", 51, 0),
    ("f7", "RtnPkg", 6, 0),
    ("f7", "RtnIsPkg", 1, 0),
    ("f7", "RtnIsGen", 1, 0),
    ("f9", "WalkStep", 1, 0),
    ("gc2", "GenCur", 2, 1),
    ("gc2", "GenWalk", 2, 1),
    ("ground_n07", "RtnPkg", 4, 4),
    ("ground_n07", "RtnIsPkg", 2, 2),
    ("ground_n07", "RtnIsGen", 1, 0),
    ("h1", "WalkStep", 6, 0),
    ("h2", "WalkStep", 6, 0),
    ("h5", "WalkStep", 5, 0),
    ("h6", "WalkStep", 5, 0),
    ("j1", "WalkStep", 9, 1),
    ("j1", "GenCur", 2, 2),
    ("j1", "GenWalk", 7, 7),
    ("j1", "RtnPkg", 6, 0),
    ("j1", "RtnIsPkg", 1, 0),
    ("j1", "RtnIsGen", 1, 0),
    ("j1", "RtnBare", 2, 0),
    ("j2", "WalkStep", 8, 0),
    ("j2", "GenCur", 2, 1),
    ("j2", "GenWalk", 2, 1),
    ("j3", "WalkStep", 4, 0),
    ("j3", "GenCur", 1, 1),
    ("j3", "GenWalk", 1, 1),
    ("j3", "RtnPkg", 4, 0),
    ("j3", "RtnIsPkg", 1, 0),
    ("j3", "RtnIsGen", 1, 0),
    ("j3", "RtnBare", 2, 0),
    ("j4", "WalkStep", 1, 0),
    ("j5", "WalkStep", 1, 0),
    ("j6", "WalkStep", 1, 0),
    ("k5", "WalkStep", 5, 0),
    ("k6", "RtnPkg", 4, 0),
    ("k6", "RtnIsPkg", 2, 0),
    ("k6", "RtnIsGen", 1, 0),
    ("k8t", "WalkStep", 3, 0),
    ("k8t", "RtnPkg", 2, 2),
    ("k8t", "RtnIsPkg", 1, 1),
    ("mcut_hp", "WalkStep", 24, 0),
    ("mcut_hp", "RtnPkg", 3, 0),
    ("mcut_hp", "RtnIsPkg", 2, 0),
    ("mcut_hp", "RtnIsGen", 1, 0),
    ("n07b", "WalkStep", 2, 0),
    ("n07b", "RtnPkg", 3, 3),
    ("n07b", "RtnIsPkg", 1, 1),
    ("p05", "WalkStep", 6, 0),
    ("p07", "WalkStep", 5, 0),
    ("p07L", "WalkStep", 5, 0),
    ("p07x", "WalkStep", 7, 0),
    ("p08", "WalkStep", 8, 0),
    ("p09", "WalkStep", 10, 0),
    ("plan2_k5w", "WalkStep", 5, 0),
    ("plan2_mcut_h", "WalkStep", 24, 0),
    ("plan2_mcut_h", "RtnPkg", 3, 0),
    ("plan2_mcut_h", "RtnIsPkg", 2, 0),
    ("plan2_mcut_h", "RtnIsGen", 1, 1),
    ("plan2_p07w", "WalkStep", 5, 0),
    ("plan4_gc1", "GenCur", 1, 0),
    ("plan4_gc1", "GenWalk", 2, 0),
    ("plan4_lnt1u", "WalkStep", 1, 0),
    ("pm8_bb0", "WalkStep", 8, 0),
    ("pm8_bb0", "RtnPkg", 4, 0),
    ("pm8_bb0", "RtnIsPkg", 2, 0),
    ("pm8_bb0", "RtnIsGen", 1, 0),
    ("pm8_bb1", "GenCur", 1, 0),
    ("pm8_bb1", "RtnIsPkg", 1, 0),
    ("pm8_bb2", "GenCur", 1, 0),
    ("pm8_bb2", "RtnPkg", 4, 4),
    ("pm8_bb2", "RtnIsPkg", 1, 0),
    ("pm8_bb2", "RtnIsGen", 1, 0),
    ("premise3_mcut_h", "WalkStep", 24, 0),
    ("premise3_mcut_h", "RtnPkg", 3, 0),
    ("premise3_mcut_h", "RtnIsPkg", 2, 0),
    ("premise3_mcut_h", "RtnIsGen", 1, 1),
    ("premise4_gc1", "GenCur", 1, 0),
    ("premise4_gc1", "GenWalk", 2, 0),
    ("premise4_k5w", "WalkStep", 5, 0),
    ("premise4_lnt1u", "WalkStep", 1, 0),
    ("premise4_n07", "RtnPkg", 4, 4),
    ("premise4_n07", "RtnIsPkg", 2, 2),
    ("premise4_n07", "RtnIsGen", 1, 0),
    ("premise4_p07w", "WalkStep", 5, 0),
    ("sv1", "GenCur", 2, 1),
    ("sv1", "GenWalk", 2, 1),
    ("sv3", "WalkStep", 2, 0),
    ("sv3", "GenCur", 1, 1),
    ("sv3", "GenWalk", 6, 5),
    ("sv3c", "WalkStep", 2, 0),
    ("sv3c", "GenCur", 1, 1),
    ("sv3c", "GenWalk", 7, 6),
    ("sv3c", "RtnPkg", 3, 0),
    ("sv3c", "RtnIsPkg", 1, 0),
    ("sv3c", "RtnIsGen", 1, 0),
    ("sv3c", "RtnBare", 2, 0),
    ("sv3h", "WalkStep", 19, 0),
    ("sv3h", "GenCur", 1, 1),
    ("sv3h", "GenWalk", 1, 1),
    ("sv3s", "WalkStep", 3, 0),
    ("sv3s", "GenCur", 1, 1),
    ("sv3s", "GenWalk", 12, 6),
    ("sv4", "WalkStep", 1, 0),
    ("sv4b", "WalkStep", 1, 0),
    ("sv4u", "WalkStep", 1, 0),
    ("sv4w", "WalkStep", 2, 0),
    ("x1", "WalkStep", 3, 0),
    ("x1", "RtnPkg", 12, 0),
    ("x1", "RtnIsPkg", 6, 0),
    ("x1", "RtnIsGen", 3, 3),
    ("x2", "WalkStep", 3, 0),
    ("x2", "RtnPkg", 12, 0),
    ("x2", "RtnIsPkg", 6, 0),
    ("x2", "RtnIsGen", 3, 0),
    ("x3", "WalkStep", 4, 0),
    ("x4", "WalkStep", 4, 0),
    ("x5", "WalkStep", 20, 0),
    ("x5", "RtnPkg", 7, 0),
    ("x5", "RtnIsPkg", 4, 0),
    ("x5", "RtnIsGen", 2, 2),
    ("x5s", "WalkStep", 20, 0),
    ("x5s", "RtnPkg", 7, 0),
    ("x5s", "RtnIsPkg", 4, 0),
    ("x5s", "RtnIsGen", 2, 2),
];

/// (cell, question, tw_late): every pair with tw_late > 0 ; every other pair is 0.
// §5.2 Q-ESCATOM EA1 (build): written from the measured run (debug)
const TWLATE_PIN: &[(&str, &str, u32)] = &[
    ("av8_bb4", "RtnIsPkg", 1),
    ("b1_f5v", "WalkStep", 1),
    ("b1_f5vr", "WalkStep", 1),
    ("b1_h5p", "WalkStep", 1),
    ("h1", "WalkStep", 1),
    ("h2", "WalkStep", 1),
    ("p05", "WalkStep", 1),
    ("p09", "WalkStep", 1),
    ("pm8_bb1", "RtnIsPkg", 1),
];

/// (cell, ambig_scopes, ambig_rtns): every cell where a producer marked a record ambiguous (the
/// interner's text collisions, the birth door's R1 / R1' / R2) ; every cell not listed is (0, 0).
// §5.2 Q-ESCATOM EA1 (build): written from the measured run
const AMBIG_PIN: &[(&str, u32, u32)] = &[
    ("av8_bb4", 0, 2),
    ("b1_b13_g", 1, 0),
    ("b1_b13_gs", 1, 0),
    ("b1_f5v", 1, 0),
    ("b1_f5vr", 1, 0),
    ("b1_h5p", 1, 0),
    ("b1_h6p", 1, 0),
    ("b1d_f12_anc", 1, 0),
    ("f13", 0, 2),
    ("f3", 0, 1),
    ("f3s", 0, 1),
    ("f5", 1, 0),
    ("f6", 1, 0),
    ("gc2", 0, 2),
    ("h1", 1, 0),
    ("h2", 1, 0),
    ("h3", 1, 0),
    ("h4", 1, 0),
    ("h5", 1, 0),
    ("h6", 1, 0),
    ("j2", 0, 2),
    ("n07f", 0, 1),
    ("p05", 1, 0),
    ("p09", 1, 0),
    ("plan4_gc1", 0, 2),
    ("pm8_bb1", 0, 2),
    ("premise4_gc1", 0, 2),
    ("sv1", 0, 2),
    ("sv3", 0, 2),
    ("sv3c", 0, 1),
    ("sv3h", 0, 2),
    ("sv3s", 0, 2),
];

/// Cells whose PRE-path outcome is not `ok`.
// §5.2 Q-ESCATOM EA1 (build): the PRE path's outcome of each cell that does not elaborate
const OUTCOME: &[(&str, &str)] = &[
    ("b1_b13_g", "elab-refused"),
    ("b1_b13_gs", "elab-refused"),
    ("b1_f5v", "elab-refused"),
    ("b1_f5vr", "elab-refused"),
    ("b1_u04_is", "elab-refused"),
    ("b1_u04_wa", "elab-refused"),
    ("b1c_arrx", "elab-refused"),
    ("b1c_escdot", "elab-refused"),
    ("b1c_escleaf", "elab-refused"),
    ("b1c_glx", "elab-refused"),
    ("b1c_subx", "elab-refused"),
    ("b1d_f12_anc", "elab-refused"),
    ("c09", "elab-refused"),
    ("c11", "elab-refused"),
    ("c16", "elab-refused"),
    ("f13", "elab-refused"),
    ("f4", "elab-refused"),
    ("f5", "elab-refused"),
    ("h1", "elab-refused"),
    ("h2", "elab-refused"),
    ("p05", "elab-refused"),
    ("p09", "elab-refused"),
    ("plan2_mcut_h", "elab-refused"),
    ("premise3_mcut_h", "elab-refused"),
    ("sv3h", "elab-refused"),
    ("x5", "elab-refused"),
    ("x5s", "elab-refused"),
];

/// (cell, question) where the record must answer nothing: the question is asked (`asked > 0`) and
/// never compared (`compared == 0`). b1c_escdot / b1c_escleaf: a key whose scope chain holds an
/// escaped atom (the scope records cannot tell an escaped name spelling `.` / `[` from a chain ;
/// round c's None ruling, agy F2-3 ; this check, round d, agy gem_diff2 F2-2) ; b1d_f12_anc: a key
/// under an ambiguous node (a generate block and an instance array element share `top.g[0]` ;
/// round d, agy gem_diff2 F1-2).
const NONE_PIN: &[(&str, &str)] = &[
    ("b1c_escdot", "IndexedSingleton"),
    ("b1c_escleaf", "IndexedSingleton"),
    ("b1d_f12_anc", "IndexedSingleton"),
];

/// H-ORDER's pairs: the same design in two source orders (the first five reverse the producers'
/// order, measured ; f3 / f3s, b1_f5v / b1_f5vr, b1_b13_g / b1_b13_gs do not, see the module doc).
const H_ORDER: [(&str, &str); 8] = [
    ("f3", "f3s"),
    ("x5", "x5s"),
    ("h1", "h2"),
    ("h3", "h4"),
    ("h5", "h6"),
    ("b1_h5p", "b1_h6p"),
    ("b1_f5v", "b1_f5vr"),
    ("b1_b13_g", "b1_b13_gs"),
];

/// The checks over the measured logs (debug build): every message names its check.
fn checks(logs: &BTreeMap<String, DualOut>) -> Vec<String> {
    let mut msgs = Vec::new();
    // DUAL_PIN and TWLATE_PIN.
    let mut got_pin: BTreeMap<(String, String), (u32, u32)> = BTreeMap::new();
    let mut got_tw: BTreeMap<(String, String), u32> = BTreeMap::new();
    for (name, d) in logs {
        for (q, (c, r, t)) in per_q(d) {
            if c > 0 || r > 0 {
                got_pin.insert((name.clone(), q.clone()), (c, r));
            }
            if t > 0 {
                got_tw.insert((name.clone(), q), t);
            }
        }
    }
    let want: BTreeMap<(String, String), (u32, u32)> = DUAL_PIN
        .iter()
        .map(|(c, q, s, n)| ((c.to_string(), q.to_string()), (*s, *n)))
        .collect();
    for (k, v) in &got_pin {
        if want.get(k) != Some(v) {
            msgs.push(format!(
                "DUAL_PIN got (\"{}\", \"{}\", {}, {}), pinned {:?}",
                k.0,
                k.1,
                v.0,
                v.1,
                want.get(k)
            ));
        }
    }
    for (k, v) in &want {
        if !got_pin.contains_key(k) {
            msgs.push(format!(
                "DUAL_PIN stale (\"{}\", \"{}\", {}, {})",
                k.0, k.1, v.0, v.1
            ));
        }
    }
    let want_tw: BTreeMap<(String, String), u32> = TWLATE_PIN
        .iter()
        .map(|(c, q, n)| ((c.to_string(), q.to_string()), *n))
        .collect();
    for (k, n) in &got_tw {
        if want_tw.get(k) != Some(n) {
            msgs.push(format!(
                "TWLATE_PIN got (\"{}\", \"{}\", {n}), pinned {:?}",
                k.0,
                k.1,
                want_tw.get(k)
            ));
        }
    }
    for (k, n) in &want_tw {
        if !got_tw.contains_key(k) {
            msgs.push(format!("TWLATE_PIN stale (\"{}\", \"{}\", {n})", k.0, k.1));
        }
    }
    // AMBIG_PIN.
    let got_am: BTreeMap<String, (u32, u32)> = logs
        .iter()
        .filter(|(_, d)| d.ambig_scopes > 0 || d.ambig_rtns > 0)
        .map(|(c, d)| (c.clone(), (d.ambig_scopes, d.ambig_rtns)))
        .collect();
    let want_am: BTreeMap<String, (u32, u32)> = AMBIG_PIN
        .iter()
        .map(|(c, a, b)| (c.to_string(), (*a, *b)))
        .collect();
    for (c, v) in &got_am {
        if want_am.get(c) != Some(v) {
            msgs.push(format!(
                "AMBIG_PIN got (\"{c}\", {}, {}), pinned {:?}",
                v.0,
                v.1,
                want_am.get(c)
            ));
        }
    }
    for (c, v) in &want_am {
        if !got_am.contains_key(c) {
            msgs.push(format!("AMBIG_PIN stale (\"{c}\", {}, {})", v.0, v.1));
        }
    }
    // H-MINT.
    for c in ["x3", "x4", "f1"] {
        match logs.get(c) {
            Some(d) if !d.rows.is_empty() => msgs.push(format!(
                "H-MINT {c}: {} row(s) {:?}",
                d.rows.len(),
                rows_q(d)
            )),
            Some(d) if d.seen.iter().all(|s| s.compared == 0) => {
                msgs.push(format!("H-MINT {c}: no question compared (no observation)"))
            }
            Some(_) => {}
            None => msgs.push(format!("H-MINT {c}: no such cell")),
        }
    }
    // NONE_PIN.
    for (c, q) in NONE_PIN {
        match logs.get(*c) {
            Some(d) => match d.seen.iter().find(|s| format!("{:?}", s.q) == *q) {
                Some(s) if s.asked > 0 && s.compared == 0 => {}
                Some(s) => msgs.push(format!(
                    "NONE_PIN {c}: {q} asked={} compared={} (the record answers nothing: asked > 0, compared 0)",
                    s.asked, s.compared
                )),
                None => msgs.push(format!("NONE_PIN {c}: {q} never asked")),
            },
            None => msgs.push(format!("NONE_PIN {c}: no such cell")),
        }
    }
    // H-ORDER.
    for (a, b) in H_ORDER {
        match (logs.get(a), logs.get(b)) {
            (Some(x), Some(y)) => {
                let kx = (rows_q(x), x.ambig_scopes, x.ambig_rtns);
                let ky = (rows_q(y), y.ambig_scopes, y.ambig_rtns);
                if kx != ky {
                    msgs.push(format!("H-ORDER {a} {kx:?} != {b} {ky:?}"));
                }
            }
            _ => msgs.push(format!("H-ORDER {a} / {b}: missing cell")),
        }
    }
    msgs
}

fn outcome_check(out: &BTreeMap<String, String>) -> Vec<String> {
    let mut msgs = Vec::new();
    let got: BTreeMap<&String, &String> = out.iter().filter(|(_, o)| *o != "ok").collect();
    let want: BTreeMap<String, String> = OUTCOME
        .iter()
        .map(|(c, o)| (c.to_string(), o.to_string()))
        .collect();
    for (c, o) in &got {
        if want.get(*c) != Some(*o) {
            msgs.push(format!(
                "OUTCOME got (\"{c}\", \"{o}\"), pinned {:?}",
                want.get(*c)
            ));
        }
    }
    for c in want.keys() {
        if !got.contains_key(c) {
            msgs.push(format!("OUTCOME stale {c}"));
        }
    }
    msgs
}

#[test]
fn escatom_dual_lane() {
    let (out, logs) = measure();
    for (name, d) in &logs {
        println!(
            "CELL {name}\toutcome={}\trows={}\ttw_late={}\tambig_scopes={}\tambig_rtns={}\tby_q={:?}",
            out[name],
            d.rows.len(),
            d.tw_late,
            d.ambig_scopes,
            d.ambig_rtns,
            rows_q(d)
        );
        let rows = rows_q(d);
        for s in &d.seen {
            let q = format!("{:?}", s.q);
            println!(
                "SEEN {name}\t{q}\tasked={}\tcompared={}\trows={}\ttw_late={}",
                s.asked,
                s.compared,
                rows.get(&q).copied().unwrap_or(0),
                s.tw_late
            );
        }
    }
    let mut msgs = outcome_check(&out);
    if cfg!(debug_assertions) {
        msgs.extend(checks(&logs));
    }
    assert!(msgs.is_empty(), "{}", msgs.join("\n"));
}

/// Planted controls (NB8-3, P9-12, premise9 N9-4): each check is shown to fire on a copy of the
/// measured logs with one planted defect.
#[test]
fn escatom_dual_controls() {
    if !cfg!(debug_assertions) {
        return;
    }
    let (_, logs) = measure();
    assert!(
        checks(&logs).is_empty(),
        "the unplanted logs must pass first"
    );
    // Every plant is tried and the silent ones are listed together (round d: one run shows each).
    let silent = std::cell::RefCell::new(Vec::new());
    let plant = |what: &str, f: &dyn Fn(&mut BTreeMap<String, DualOut>), want: &str| {
        let mut l = logs.clone();
        f(&mut l);
        let m = checks(&l);
        if !m.iter().any(|x| x.starts_with(want)) {
            silent.borrow_mut().push(format!(
                "control {what}: no message starting {want:?} in {m:?}"
            ));
        }
    };
    let row = || DualRow {
        q: elaborate::DualQ::WalkStep,
    };
    // H-MINT: a row on a minted name ; a cell no question is compared on.
    plant(
        "H-MINT row",
        &|l| l.get_mut("x3").unwrap().rows.push(row()),
        "H-MINT x3: 1 row",
    );
    plant(
        "H-MINT seen",
        &|l| {
            l.get_mut("x4")
                .unwrap()
                .seen
                .iter_mut()
                .for_each(|s| s.compared = 0)
        },
        "H-MINT x4: no question compared",
    );
    // H-ORDER: a row on one order only ; an ambiguity count on one order only.
    plant(
        "H-ORDER row",
        &|l| l.get_mut("f3s").unwrap().rows.push(row()),
        "H-ORDER f3 ",
    );
    plant(
        "H-ORDER ambig",
        &|l| l.get_mut("h6").unwrap().ambig_scopes += 1,
        "H-ORDER h5 ",
    );
    // TWLATE_PIN: a late read on a cell pinned 0.
    plant(
        "TWLATE_PIN",
        &|l| {
            let s = l
                .get_mut("c01")
                .unwrap()
                .seen
                .first_mut()
                .expect("c01 asked once");
            s.tw_late += 1;
        },
        "TWLATE_PIN got (\"c01\"",
    );
    // DUAL_PIN: a pinned row gone.
    plant(
        "DUAL_PIN",
        &|l| {
            l.get_mut("j1").unwrap().rows.pop();
        },
        "DUAL_PIN",
    );
    // AMBIG_PIN: a collision unmarked.
    plant(
        "AMBIG_PIN",
        &|l| l.get_mut("b1_b13_g").unwrap().ambig_scopes = 0,
        "AMBIG_PIN stale (\"b1_b13_g\"",
    );
    // NONE_PIN (round d, agy gem_diff2 F2-2): the record answers a None-ruling cell's question ; the
    // question is never put on it.
    plant(
        "NONE_PIN compared",
        &|l| {
            l.get_mut("b1c_escleaf")
                .unwrap()
                .seen
                .iter_mut()
                .filter(|s| s.q == elaborate::DualQ::IndexedSingleton)
                .for_each(|s| s.compared = s.asked)
        },
        "NONE_PIN b1c_escleaf: IndexedSingleton asked=4 compared=4",
    );
    plant(
        "NONE_PIN absent",
        &|l| {
            l.get_mut("b1c_escdot")
                .unwrap()
                .seen
                .retain(|s| s.q != elaborate::DualQ::IndexedSingleton)
        },
        "NONE_PIN b1c_escdot: IndexedSingleton never asked",
    );
    let silent = silent.into_inner();
    assert!(silent.is_empty(), "{}", silent.join("\n"));
}
