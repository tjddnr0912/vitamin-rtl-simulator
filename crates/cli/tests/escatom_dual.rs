//! §5.2 Q-ESCATOM EA1: the dual lane. Every cell of `tests/escatom/` (the L3 cells, each copied
//! from W/escatom/*/cells, the sources listed in plan9/probes/p1b/cells_manifest.tsv, and the EA1
//! build's own cells: `b1_*` from W/escatom/build1/cells, `b1c_*` from build1/cells_c, round c's
//! measured claims, and `b1d_f12_anc` from build1/cells_d/d_f12_anc.sv, round d's) is lexed,
//! parsed and elaborated in-process as `vita` does (`elaborate_with_timescale`), and the dual's
//! drained log `Sidecars::escatom_dual` is read.
//! The dual runs in a debug build only, so the asserts are debug-only:
//! - E-SEEN / DUAL_PIN: per (cell, question) how often the record answered (`compared`) and how
//!   often it differed from PRE (`rows`), every pair with either > 0 listed ; a cell that does not
//!   lex, parse or elaborate is listed in OUTCOME with what the PRE path gives it, not dropped.
//! - TWLATE_PIN: per (cell, question) how many records an answer used are ambiguous at the drain
//!   (a record used before a later producer of the same text) ; every pair not listed is 0.
//! - (H-MINT, EA1 round d: retired in EA1f — x3, x4 and f1's minted names met only the Hier
//!   question, which left for §5.2 Q-NETBIND ; the three cells stay, pinned in DUAL_PIN.)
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
//! §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`, so read by `hdl_lexer::lex`) dissolves
//! the collisions of a simple-body escaped name (`\a `) with `\a.b ` / `\a[0] ` that 48 of the
//! cells were written for. Each of the 48 keeps a `<cell>_pt.sv` twin (W/batch9/nb/u2/proto/ptwin.py:
//! every simple body `s` that prefixes another escaped name becomes `s+`, `\s ` -> `\s+ `,
//! `\s.b ` -> `\s+.b `, code only), U2-invariant and pinned at its original's 89d5681b rows ; the
//! six H-ORDER pairs whose members both have a twin are checked on the twins too (14 pairs). The
//! lane holds 176 cells: 128 + 48 twins.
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
// §5.2 Q-SCOPEBIND B3k-off (2026-12-11, owner R7-5): WalkStep now compares the walk's TEXT step with the
// record's step (`walk_next`) ; two rows moved, as this test printed them: c08 (2, 0) -> (4, 4), p09 (10, 0) -> (13, 2)
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: 53 rows of 38
//  cells moved (28 changed, 25 new: every one a collision of `\a ` with `\a.b ` / `\a[0] ` gone)
// A formal of an inlined task is a name of the body's own scope, found at the walk's first step ; the
//  walk that went out past it, to a miss, is no longer made: j1 (9, 1) -> (8, 0), its one row that
//  walk's step out of the label `\g.h ` ; k8t 3 -> 1 ; n07b 2 -> gone. A package's static function is
//  one frame for its imported and its scoped call: b1c_pk2imp's RtnPkg 13 -> 9 (and one object less).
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
    ("b1_h6p", "WalkStep", 6, 0),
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
    ("b1c_pk2imp", "RtnPkg", 9, 0),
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
    ("c01", "WalkStep", 10, 0),
    ("c02", "WalkStep", 4, 0),
    ("c03", "WalkStep", 37, 0),
    ("c04", "WalkStep", 26, 0),
    ("c05", "WalkStep", 7, 0),
    ("c06", "WalkStep", 4, 0),
    ("c07", "WalkStep", 13, 6),
    ("c08", "WalkStep", 7, 2),
    ("c09", "WalkAbove", 7, 0),
    ("c09", "WalkStep", 5, 0),
    ("c10", "WalkStep", 4, 0),
    ("c11", "GenCur", 2, 0),
    ("c11", "RtnPkg", 6, 0),
    ("c11", "RtnIsPkg", 2, 0),
    ("c11", "RtnIsGen", 2, 0),
    ("c11", "RtnBare", 4, 0),
    ("c12", "WalkStep", 2, 0),
    ("c14", "WalkStep", 19, 0),
    ("c15", "WalkStep", 7, 0),
    ("c16", "WalkStep", 17, 0),
    ("c16", "WalkAbove", 7, 0),
    ("c17", "WalkStep", 7, 0),
    ("c18", "WalkStep", 23, 8),
    ("c19", "WalkStep", 10, 4),
    ("f1", "WalkStep", 4, 0),
    ("f13", "WalkStep", 19, 0),
    ("f13", "GenCur", 2, 0),
    ("f3", "WalkStep", 17, 0),
    ("f3", "RtnIsGen", 2, 0),
    ("f3", "RtnIsPkg", 3, 2),
    ("f3", "RtnPkg", 8, 4),
    ("f3s", "WalkStep", 17, 0),
    ("f3s", "RtnIsGen", 2, 0),
    ("f3s", "RtnIsPkg", 3, 2),
    ("f3s", "RtnPkg", 8, 4),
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
    ("ground_n07", "WalkStep", 8, 0),
    ("h1", "WalkStep", 7, 0),
    ("h2", "WalkStep", 7, 0),
    ("h5", "WalkStep", 5, 0),
    ("h6", "WalkStep", 5, 0),
    ("j1", "WalkStep", 8, 0),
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
    ("k8t", "WalkStep", 1, 0),
    ("k8t", "RtnPkg", 2, 2),
    ("k8t", "RtnIsPkg", 1, 1),
    ("lnt1", "WalkStep", 1, 0),
    ("mcut_hp", "WalkStep", 24, 0),
    ("mcut_hp", "RtnPkg", 3, 0),
    ("mcut_hp", "RtnIsPkg", 2, 0),
    ("mcut_hp", "RtnIsGen", 1, 0),
    ("n07b", "RtnPkg", 3, 3),
    ("n07b", "RtnIsPkg", 1, 1),
    ("n07f", "RtnIsGen", 1, 0),
    ("n07f", "RtnIsPkg", 2, 2),
    ("n07f", "RtnPkg", 4, 4),
    ("n07f", "WalkStep", 8, 0),
    ("p05", "WalkStep", 7, 0),
    ("p07", "WalkStep", 5, 0),
    ("p07L", "WalkStep", 5, 0),
    ("p07x", "WalkStep", 7, 0),
    ("p08", "WalkStep", 8, 0),
    ("p09", "WalkStep", 14, 3),
    ("plan2_k5w", "WalkStep", 5, 0),
    ("plan2_mcut_h", "WalkStep", 24, 0),
    ("plan2_mcut_h", "RtnPkg", 3, 0),
    ("plan2_mcut_h", "RtnIsPkg", 2, 0),
    ("plan2_mcut_h", "RtnIsGen", 1, 1),
    ("plan2_p07w", "WalkStep", 5, 0),
    ("plan4_gc1", "GenCur", 1, 0),
    ("plan4_gc1", "GenWalk", 2, 0),
    ("plan4_gc1", "RtnBare", 2, 0),
    ("plan4_gc1", "RtnIsGen", 1, 0),
    ("plan4_gc1", "RtnIsPkg", 1, 0),
    ("plan4_gc1", "RtnPkg", 4, 0),
    ("plan4_lnt1u", "WalkStep", 4, 0),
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
    ("premise4_gc1", "RtnBare", 2, 0),
    ("premise4_gc1", "RtnIsGen", 1, 0),
    ("premise4_gc1", "RtnIsPkg", 1, 0),
    ("premise4_gc1", "RtnPkg", 4, 0),
    ("premise4_k5w", "WalkStep", 5, 0),
    ("premise4_lnt1u", "WalkStep", 4, 0),
    ("premise4_n07", "RtnPkg", 4, 4),
    ("premise4_n07", "RtnIsPkg", 2, 2),
    ("premise4_n07", "RtnIsGen", 1, 0),
    ("premise4_n07", "WalkStep", 8, 0),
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
    ("sv4", "WalkStep", 7, 0),
    ("sv4b", "WalkStep", 1, 0),
    ("sv4u", "WalkStep", 4, 0),
    ("sv4w", "WalkStep", 4, 0),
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
    // §5.2 Q-NETBIND U1: the 16 nb cells + nb5_reent / nb5_reent0, as measured
    ("d_f11_trip0", "WalkStep", 4, 0),
    ("g01_upfn", "RtnIsGen", 1, 0),
    ("g01_upfn", "RtnIsPkg", 2, 0),
    ("g01_upfn", "RtnPkg", 3, 0),
    ("g02_uptask", "RtnIsPkg", 1, 0),
    ("g03_up2", "RtnIsGen", 1, 0),
    ("g03_up2", "RtnIsPkg", 2, 0),
    ("g03_up2", "RtnPkg", 3, 0),
    ("g04_upnear", "RtnIsGen", 2, 0),
    ("g04_upnear", "RtnIsPkg", 4, 0),
    ("g04_upnear", "RtnPkg", 6, 0),
    ("g11_upmod", "RtnIsGen", 1, 0),
    ("g11_upmod", "RtnIsPkg", 2, 0),
    ("g11_upmod", "RtnPkg", 3, 0),
    ("g11_upmod", "WalkStep", 19, 0),
    ("ja_pd", "RtnIsGen", 1, 0),
    ("ja_pd", "RtnIsPkg", 2, 2),
    ("ja_pd", "RtnPkg", 4, 4),
    ("ja_pd", "WalkStep", 14, 0),
    ("ja_pv", "RtnIsGen", 1, 0),
    ("ja_pv", "RtnIsPkg", 2, 2),
    ("ja_pv", "RtnPkg", 4, 4),
    ("ja_pv", "WalkStep", 4, 0),
    ("n1_nest", "WalkStep", 20, 0),
    ("n2_a3", "WalkAbove", 3, 0),
    ("n2_a3", "WalkStep", 4, 0),
    ("n4_genblk", "WalkStep", 4, 0),
    ("nb5_reent", "WalkStep", 65, 0),
    ("nb5_reent0", "WalkStep", 65, 0),
    ("r2_arrx1", "WalkStep", 4, 0),
    ("r2_glx1", "WalkStep", 32, 0),
    ("r2_rootz", "WalkStep", 8, 0),
    ("r2_upmod", "WalkAbove", 3, 0),
    ("r2_upmod", "WalkStep", 4, 0),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("b1_f5v_pt", "WalkStep", 10, 0),
    ("b1_f5vr_pt", "WalkStep", 10, 0),
    ("b1_h5p_pt", "WalkStep", 6, 0),
    ("b1_h6p_pt", "WalkStep", 5, 0),
    ("c01_pt", "WalkStep", 1, 0),
    ("c02_pt", "WalkStep", 1, 0),
    ("c03_pt", "WalkStep", 24, 0),
    ("c04_pt", "WalkStep", 18, 0),
    ("c05_pt", "WalkStep", 1, 0),
    ("c06_pt", "WalkStep", 1, 0),
    ("c07_pt", "WalkStep", 1, 0),
    ("c08_pt", "WalkStep", 4, 4),
    ("c10_pt", "WalkStep", 1, 0),
    ("c14_pt", "WalkStep", 5, 0),
    ("c15_pt", "WalkStep", 1, 0),
    ("c16_pt", "WalkStep", 12, 0),
    ("c17_pt", "WalkStep", 1, 0),
    ("c18_pt", "WalkStep", 21, 6),
    ("c19_pt", "WalkStep", 9, 3),
    ("f3_pt", "WalkStep", 17, 0),
    ("f3s_pt", "WalkStep", 17, 0),
    ("f5_pt", "WalkStep", 8, 0),
    ("ground_n07_pt", "RtnIsGen", 1, 0),
    ("ground_n07_pt", "RtnIsPkg", 2, 2),
    ("ground_n07_pt", "RtnPkg", 4, 4),
    ("h1_pt", "WalkStep", 6, 0),
    ("h2_pt", "WalkStep", 6, 0),
    ("h5_pt", "WalkStep", 5, 0),
    ("h6_pt", "WalkStep", 5, 0),
    ("ja_pd_pt", "RtnIsGen", 1, 0),
    ("ja_pd_pt", "RtnIsPkg", 2, 2),
    ("ja_pd_pt", "RtnPkg", 4, 4),
    ("ja_pd_pt", "WalkStep", 12, 0),
    ("ja_pv_pt", "RtnIsGen", 1, 0),
    ("ja_pv_pt", "RtnIsPkg", 2, 2),
    ("ja_pv_pt", "RtnPkg", 4, 4),
    ("n1_nest_pt", "WalkStep", 19, 0),
    ("nb5_reent_pt", "WalkStep", 63, 0),
    ("p05_pt", "WalkStep", 6, 0),
    ("p09_pt", "WalkStep", 13, 2),
    ("plan4_gc1_pt", "GenCur", 1, 0),
    ("plan4_gc1_pt", "GenWalk", 2, 0),
    ("plan4_lnt1u_pt", "WalkStep", 1, 0),
    ("premise4_gc1_pt", "GenCur", 1, 0),
    ("premise4_gc1_pt", "GenWalk", 2, 0),
    ("premise4_lnt1u_pt", "WalkStep", 1, 0),
    ("premise4_n07_pt", "RtnIsGen", 1, 0),
    ("premise4_n07_pt", "RtnIsPkg", 2, 2),
    ("premise4_n07_pt", "RtnPkg", 4, 4),
    ("sv4_pt", "WalkStep", 1, 0),
    ("sv4u_pt", "WalkStep", 1, 0),
    ("sv4w_pt", "WalkStep", 2, 0),
];

/// (cell, question, tw_late): every pair with tw_late > 0 ; every other pair is 0.
// §5.2 Q-ESCATOM EA1 (build): written from the measured run (debug)
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: the 9 rows of 9
//  cells left (no record is used before a later producer of its text)
const TWLATE_PIN: &[(&str, &str, u32)] = &[
    ("av8_bb4", "RtnIsPkg", 1),
    ("pm8_bb1", "RtnIsPkg", 1),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("b1_f5v_pt", "WalkStep", 1),
    ("b1_f5vr_pt", "WalkStep", 1),
    ("b1_h5p_pt", "WalkStep", 1),
    ("h1_pt", "WalkStep", 1),
    ("h2_pt", "WalkStep", 1),
    ("n1_nest_pt", "WalkStep", 1),
    ("nb5_reent_pt", "WalkStep", 1),
    ("p05_pt", "WalkStep", 1),
    ("p09_pt", "WalkStep", 1),
];

/// (cell, ambig_scopes, ambig_rtns): every cell where a producer marked a record ambiguous (the
/// interner's text collisions, the birth door's R1 / R1' / R2) ; every cell not listed is (0, 0).
// §5.2 Q-ESCATOM EA1 (build): written from the measured run
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: 19 cells left,
//  plan4_gc1 / premise4_gc1 (0, 2) -> (0, 1)
const AMBIG_PIN: &[(&str, u32, u32)] = &[
    ("av8_bb4", 0, 2),
    ("b1_b13_g", 1, 0),
    ("b1_b13_gs", 1, 0),
    ("b1d_f12_anc", 1, 0),
    ("f13", 0, 2),
    ("gc2", 0, 2),
    ("j2", 0, 2),
    ("plan4_gc1", 0, 1),
    ("pm8_bb1", 0, 2),
    ("premise4_gc1", 0, 1),
    ("sv1", 0, 2),
    ("sv3", 0, 2),
    ("sv3c", 0, 1),
    ("sv3h", 0, 2),
    ("sv3s", 0, 2),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("b1_f5v_pt", 1, 0),
    ("b1_f5vr_pt", 1, 0),
    ("b1_h5p_pt", 1, 0),
    ("b1_h6p_pt", 1, 0),
    ("f3_pt", 0, 1),
    ("f3s_pt", 0, 1),
    ("f5_pt", 1, 0),
    ("f6_pt", 1, 0),
    ("h1_pt", 1, 0),
    ("h2_pt", 1, 0),
    ("h3_pt", 1, 0),
    ("h4_pt", 1, 0),
    ("h5_pt", 1, 0),
    ("h6_pt", 1, 0),
    ("n07f_pt", 0, 1),
    ("n1_nest_pt", 1, 0),
    ("nb5_reent_pt", 1, 0),
    ("p05_pt", 1, 0),
    ("p09_pt", 1, 0),
    ("plan4_gc1_pt", 0, 2),
    ("premise4_gc1_pt", 0, 2),
];

/// §5.2 Q-NETBIND U1 (measured): (cell, scope text, objects) for every text held by more
/// than one scope object ; every other text of every cell is held by one.
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: the 19 rows of
//  16 cells left (`\a ` and `\a.b ` no longer share a text)
const OBJ_PIN: &[(&str, &str, u32)] = &[
    ("b1_b13_g", "top.g[0]", 2),
    ("b1_b13_gs", "top.g[0]", 2),
    ("b1d_f12_anc", "top.g[0]", 2),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("b1_f5v_pt", "top.\\a+[0]", 2),
    ("b1_f5vr_pt", "top.\\a+[0]", 2),
    ("b1_h5p_pt", "top.\\a+.b", 2),
    ("b1_h6p_pt", "top.\\a+.b", 2),
    ("f5_pt", "top.\\a+[0]", 2),
    ("f6_pt", "top.\\a+.b", 2),
    ("h1_pt", "top.\\a+.b", 2),
    ("h2_pt", "top.\\a+.b", 2),
    ("h3_pt", "top.\\a+.b", 2),
    ("h4_pt", "top.\\a+.b", 2),
    ("h5_pt", "top.\\a+.b", 2),
    ("h6_pt", "top.\\a+.b", 2),
    ("n1_nest_pt", "top.\\a+.b", 2),
    ("n1_nest_pt", "top.\\a+.b.g[0]", 2),
    ("nb5_reent_pt", "top.\\a+.b", 2),
    ("nb5_reent_pt", "top.\\a+.b.$blk$272", 2),
    ("nb5_reent_pt", "top.\\a+.b.$blk$325", 2),
    ("p05_pt", "top.\\a+.b", 2),
    ("p09_pt", "top.\\a+[1]", 2),
];

/// U1: (cell, label text, index set) for every label object (a generate-for label, an instance
/// array's name) ; an empty set is a 0-trip loop (IEEE 1800-2017 27.4).
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: f1 / p09 name
//  their labels without `\` (`top.a$b`, `top.a`)
const LABEL_PIN: &[(&str, &str, &[i64])] = &[
    ("b1_b13_g", "top.g", &[0]),
    ("b1_b13_gs", "top.g", &[0]),
    ("b1_u04_is", "top.gl", &[0, 1]),
    ("b1_u04_wa", "top.gl", &[0, 1]),
    ("b1c_arrx", "top.u.gl", &[0, 1]),
    ("b1c_escdot", "top.g[0].\\a.b", &[0, 1]),
    ("b1c_glx", "top.u.gl", &[0, 1]),
    ("b1d_f12_anc", "top.g", &[0]),
    ("b1d_f12_anc", "top.g[0].gl", &[0, 1]),
    ("c03", "top.g", &[0, 1]),
    ("c04", "top.g", &[0, 1]),
    ("c07", "top.u", &[0, 1]),
    ("c08", "top.u", &[0, 1]),
    ("d_f11_trip0", "top.u.gl", &[]),
    ("f1", "top.a$b", &[0, 1]),
    ("j3", "top.\\a.b", &[0]),
    ("p09", "top.a", &[0, 1]),
    ("r2_arrx1", "top.u.gl", &[1, 2]),
    ("r2_glx1", "top.u.gl", &[1, 2]),
    ("x3", "top.\\a.b", &[0, 1]),
    ("x4", "top.ab", &[0, 1]),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("c03_pt", "top.g", &[0, 1]),
    ("c04_pt", "top.g", &[0, 1]),
    ("c07_pt", "top.u", &[0, 1]),
    ("c08_pt", "top.u", &[0, 1]),
    ("p09_pt", "top.\\a+", &[0, 1]),
];

/// U1: (cell, instance text, definition) for every instance object of the listed cells (DEF_CELLS).
const DEF_CELLS: &[&str] = &[
    "r2_upmod",
    "n2_a3",
    "g01_upfn",
    "g02_uptask",
    "g03_up2",
    "g04_upnear",
    "g11_upmod",
    "b1_h5p",
    "b1_h5p_pt",
];
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: b1_h5p's
//  instance `\a ` is `top.a` (two rows) ; b1_h5p_pt joins DEF_CELLS
const DEF_PIN: &[(&str, &str, &str)] = &[
    ("b1_h5p", "top", "top"),
    ("b1_h5p", "top.\\a.b", "leafy"),
    ("b1_h5p", "top.a", "mid"),
    ("b1_h5p", "top.a.b", "leafx"),
    ("g01_upfn", "top", "top"),
    ("g01_upfn", "top.u", "leaf"),
    ("g02_uptask", "top", "top"),
    ("g02_uptask", "top.u", "leaf"),
    ("g03_up2", "top", "top"),
    ("g03_up2", "top.m", "mid"),
    ("g03_up2", "top.m.l", "leaf"),
    ("g04_upnear", "top", "top"),
    ("g04_upnear", "top.m", "mid"),
    ("g04_upnear", "top.m.l", "leaf"),
    ("g11_upmod", "top", "top"),
    ("g11_upmod", "top.u", "leaf"),
    ("n2_a3", "top", "top"),
    ("n2_a3", "top.m", "mid"),
    ("n2_a3", "top.m.l", "leaf"),
    ("n2_a3", "top.m.u", "s1"),
    ("n2_a3", "top.u", "s2"),
    ("r2_upmod", "top", "top"),
    ("r2_upmod", "top.u", "mid"),
    ("r2_upmod", "top.u.l", "leaf"),
    // §5.2 Q-NETBIND U2: b1_h5p's `_pt` twin, its original's 89d5681b rows, `+` in the names
    ("b1_h5p_pt", "top", "top"),
    ("b1_h5p_pt", "top.\\a+", "mid"),
    ("b1_h5p_pt", "top.\\a+.b", "leafx"),
    ("b1_h5p_pt", "top.\\a+.b", "leafy"),
];

/// U1: (cell, object count) for every lane cell -- scope and label objects, the root included ; a
/// carried scope that drops its object (`scope_carry`) opens nothing under it, so the count moves.
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: f3 f3s
//  plan4_gc1 premise4_gc1 4 -> 5
const OBJN: &[(&str, u32)] = &[
    ("av8_bb1", 5),
    ("av8_bb2", 5),
    ("av8_bb3", 5),
    ("av8_bb4", 4),
    ("b1_b13_g", 6),
    ("b1_b13_gs", 6),
    ("b1_f5v", 5),
    ("b1_f5vr", 5),
    ("b1_h5p", 8),
    ("b1_h6p", 8),
    ("b1_u04_fs", 3),
    ("b1_u04_is", 6),
    ("b1_u04_wa", 6),
    ("b1c_arrx", 10),
    ("b1c_escdot", 6),
    ("b1c_escleaf", 3),
    ("b1c_glx", 9),
    ("b1c_pk2gg", 7),
    ("b1c_pk2imp", 6),
    ("b1c_r1pk2", 6),
    ("b1c_r1pk2g", 6),
    ("b1c_root", 5),
    ("b1c_subx", 4),
    ("b1d_f12_anc", 9),
    ("c01", 6),
    ("c02", 7),
    ("c03", 9),
    ("c04", 12),
    ("c05", 7),
    ("c06", 8),
    ("c07", 10),
    ("c08", 8),
    ("c09", 6),
    ("c10", 6),
    ("c11", 7),
    ("c12", 4),
    ("c13", 4),
    ("c14", 5),
    ("c15", 5),
    ("c16", 7),
    ("c17", 8),
    ("c18", 6),
    ("c19", 6),
    ("d_f11_trip0", 7),
    ("f1", 6),
    ("f13", 4),
    ("f2", 4),
    ("f3", 5),
    ("f3s", 5),
    ("f4", 5),
    ("f5", 5),
    ("f6", 10),
    ("f7", 8),
    ("f9", 3),
    ("g01_upfn", 5),
    ("g02_uptask", 4),
    ("g03_up2", 7),
    ("g04_upnear", 8),
    ("g11_upmod", 5),
    ("gc2", 5),
    ("ground_n07", 4),
    ("h1", 7),
    ("h2", 7),
    ("h3", 10),
    ("h4", 10),
    ("h5", 8),
    ("h6", 8),
    ("j1", 4),
    ("j2", 5),
    ("j3", 5),
    ("j4", 4),
    ("j5", 4),
    ("j6", 5),
    ("ja_pd", 5),
    ("ja_pv", 4),
    ("k3", 5),
    ("k5", 5),
    ("k6", 4),
    ("k8t", 3),
    ("lnt1", 4),
    ("mcut_hp", 5),
    ("n07b", 2),
    ("n07f", 4),
    ("n1_nest", 9),
    ("n2_a3", 10),
    ("n3_root", 0),
    ("n4_genblk", 3),
    ("nb5_reent", 11),
    ("nb5_reent0", 11),
    ("p05", 7),
    ("p07", 5),
    ("p07L", 6),
    ("p07x", 5),
    ("p08", 6),
    ("p09", 7),
    ("plan2_k5w", 5),
    ("plan2_mcut_h", 5),
    ("plan2_p07w", 5),
    ("plan4_gc1", 5),
    ("plan4_lnt1u", 6),
    ("pm8_bb0", 5),
    ("pm8_bb1", 4),
    ("pm8_bb2", 5),
    ("premise3_mcut_h", 5),
    ("premise4_gc1", 5),
    ("premise4_k5w", 5),
    ("premise4_lnt1u", 6),
    ("premise4_n07", 4),
    ("premise4_p07w", 5),
    ("r2_arrx1", 10),
    ("r2_glx1", 9),
    ("r2_rootz", 5),
    ("r2_upmod", 6),
    ("sv1", 5),
    ("sv3", 4),
    ("sv3c", 5),
    ("sv3h", 6),
    ("sv3s", 4),
    ("sv4", 5),
    ("sv4b", 5),
    ("sv4u", 6),
    ("sv4w", 5),
    ("x1", 11),
    ("x2", 11),
    ("x3", 6),
    ("x4", 6),
    ("x5", 9),
    ("x5s", 9),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("b1_f5v_pt", 5),
    ("b1_f5vr_pt", 5),
    ("b1_h5p_pt", 8),
    ("b1_h6p_pt", 8),
    ("b1c_escleaf_pt", 3),
    ("c01_pt", 6),
    ("c02_pt", 7),
    ("c03_pt", 9),
    ("c04_pt", 12),
    ("c05_pt", 7),
    ("c06_pt", 8),
    ("c07_pt", 10),
    ("c08_pt", 8),
    ("c09_pt", 6),
    ("c10_pt", 6),
    ("c14_pt", 5),
    ("c15_pt", 5),
    ("c16_pt", 7),
    ("c17_pt", 8),
    ("c18_pt", 6),
    ("c19_pt", 6),
    ("f3_pt", 4),
    ("f3s_pt", 4),
    ("f5_pt", 5),
    ("f6_pt", 10),
    ("ground_n07_pt", 4),
    ("h1_pt", 7),
    ("h2_pt", 7),
    ("h3_pt", 10),
    ("h4_pt", 10),
    ("h5_pt", 8),
    ("h6_pt", 8),
    ("ja_pd_pt", 5),
    ("ja_pv_pt", 4),
    ("lnt1_pt", 4),
    ("n07f_pt", 4),
    ("n1_nest_pt", 9),
    ("nb5_reent_pt", 11),
    ("p05_pt", 7),
    ("p09_pt", 7),
    ("plan4_gc1_pt", 4),
    ("plan4_lnt1u_pt", 6),
    ("premise4_gc1_pt", 4),
    ("premise4_lnt1u_pt", 6),
    ("premise4_n07_pt", 4),
    ("sv4_pt", 5),
    ("sv4u_pt", 6),
    ("sv4w_pt", 5),
];

/// Cells whose PRE-path outcome is not `ok`.
// §5.2 Q-ESCATOM EA1 (build): the PRE path's outcome of each cell that does not elaborate
// §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1: `\w ` IS `w`), as this test printed it: 10 cells
//  elaborate now (b1_f5v b1_f5vr b1c_escleaf f5 h1 h2 n1_nest nb5_reent p05 p09)
const OUTCOME: &[(&str, &str)] = &[
    ("b1_b13_g", "elab-refused"),
    ("b1_b13_gs", "elab-refused"),
    ("b1_u04_is", "elab-refused"),
    ("b1_u04_wa", "elab-refused"),
    ("b1c_arrx", "elab-refused"),
    ("b1c_escdot", "elab-refused"),
    ("b1c_glx", "elab-refused"),
    ("b1c_subx", "elab-refused"),
    ("b1d_f12_anc", "elab-refused"),
    ("c09", "elab-refused"),
    ("c11", "elab-refused"),
    ("c16", "elab-refused"),
    ("f13", "elab-refused"),
    ("f4", "elab-refused"),
    ("plan2_mcut_h", "elab-refused"),
    ("premise3_mcut_h", "elab-refused"),
    ("sv3h", "elab-refused"),
    ("x5", "elab-refused"),
    ("x5s", "elab-refused"),
    // §5.2 Q-NETBIND U1: the 16 nb cells + nb5_reent / nb5_reent0, as measured
    ("g01_upfn", "elab-refused"),
    ("g02_uptask", "elab-refused"),
    ("g03_up2", "elab-refused"),
    ("g04_upnear", "elab-refused"),
    ("n2_a3", "elab-refused"),
    ("n3_root", "parse-error"),
    ("r2_upmod", "elab-refused"),
    // §5.2 Q-NETBIND U2: the 48 `_pt` twins (W/batch9/nb/u2/proto/ptwin.py), U2-invariant: their
    // originals' 89d5681b rows, `+` in the names
    ("b1_f5v_pt", "elab-refused"),
    ("b1_f5vr_pt", "elab-refused"),
    ("b1c_escleaf_pt", "elab-refused"),
    ("c09_pt", "elab-refused"),
    ("c16_pt", "elab-refused"),
    ("f5_pt", "elab-refused"),
    ("h1_pt", "elab-refused"),
    ("h2_pt", "elab-refused"),
    ("n1_nest_pt", "elab-refused"),
    ("nb5_reent_pt", "elab-refused"),
    ("p05_pt", "elab-refused"),
    ("p09_pt", "elab-refused"),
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
/// order, measured ; f3 / f3s, b1_f5v / b1_f5vr, b1_b13_g / b1_b13_gs do not, see the module doc) ;
/// the six `_pt` pairs are their originals' twins (Q-NETBIND U2).
const H_ORDER: [(&str, &str); 14] = [
    ("f3", "f3s"),
    ("x5", "x5s"),
    ("h1", "h2"),
    ("h3", "h4"),
    ("h5", "h6"),
    ("b1_h5p", "b1_h6p"),
    ("b1_f5v", "b1_f5vr"),
    ("b1_b13_g", "b1_b13_gs"),
    // §5.2 Q-NETBIND U2: the `_pt` twins of six pairs (both members twinned), the same check
    ("f3_pt", "f3s_pt"),
    ("h1_pt", "h2_pt"),
    ("h3_pt", "h4_pt"),
    ("h5_pt", "h6_pt"),
    ("b1_h5p_pt", "b1_h6p_pt"),
    ("b1_f5v_pt", "b1_f5vr_pt"),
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
    msgs.extend(obj_checks(logs));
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

/// §5.2 Q-NETBIND U1's pins: OBJ_PIN, LABEL_PIN, DEF_PIN (DEF_CELLS), OBJN, each both ways
/// (`got`: measured and not pinned ; `stale`: pinned and not measured).
fn obj_checks(logs: &BTreeMap<String, DualOut>) -> Vec<String> {
    fn both<K: Ord + std::fmt::Debug>(
        msgs: &mut Vec<String>,
        pin: &str,
        got: &std::collections::BTreeSet<K>,
        want: &std::collections::BTreeSet<K>,
    ) {
        for k in got.difference(want) {
            msgs.push(format!("{pin} got {k:?}"));
        }
        for k in want.difference(got) {
            msgs.push(format!("{pin} stale {k:?}"));
        }
    }
    let mut msgs = Vec::new();
    let mut g_obj = std::collections::BTreeSet::new();
    let mut g_lab = std::collections::BTreeSet::new();
    let mut g_def = std::collections::BTreeSet::new();
    let mut g_n = std::collections::BTreeSet::new();
    for (c, d) in logs {
        for (t, n) in &d.obj.multi {
            g_obj.insert((c.clone(), t.clone(), *n));
        }
        for (t, ix) in &d.obj.labels {
            g_lab.insert((c.clone(), t.clone(), ix.clone()));
        }
        if DEF_CELLS.contains(&c.as_str()) {
            for (t, df) in &d.obj.defs {
                g_def.insert((c.clone(), t.clone(), df.clone()));
            }
        }
        g_n.insert((c.clone(), d.obj.objs));
    }
    let w_obj = OBJ_PIN
        .iter()
        .map(|(c, t, n)| (c.to_string(), t.to_string(), *n))
        .collect();
    let w_lab = LABEL_PIN
        .iter()
        .map(|(c, t, ix)| (c.to_string(), t.to_string(), ix.to_vec()))
        .collect();
    let w_def = DEF_PIN
        .iter()
        .map(|(c, t, df)| (c.to_string(), t.to_string(), df.to_string()))
        .collect();
    let w_n = OBJN.iter().map(|(c, n)| (c.to_string(), *n)).collect();
    both(&mut msgs, "OBJ_PIN", &g_obj, &w_obj);
    both(&mut msgs, "LABEL_PIN", &g_lab, &w_lab);
    both(&mut msgs, "DEF_PIN", &g_def, &w_def);
    both(&mut msgs, "OBJN", &g_n, &w_n);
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
        println!("OBJ {name}\tobjs={}\tmulti={:?}", d.obj.objs, d.obj.multi);
        for (t, ix) in &d.obj.labels {
            println!("LABEL {name}\t{t}\t{ix:?}");
        }
        for (t, df) in &d.obj.defs {
            println!("DEF {name}\t{t}\t{df}");
        }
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
