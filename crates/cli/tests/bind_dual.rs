//! §5.2 Q-SCOPEBIND B1a (probe, plan pass 2): the bind dual lane. Every cell of `tests/bind_dual/` is
//! lexed, parsed and elaborated in-process as `vita` does (`elaborate_with_timescale`), and the dual's
//! drained log `Sidecars::bind_dual` (B1's questions only ; `escatom_dual` keeps Q-ESCATOM's) is read.
//! The dual runs in a debug build only, so the asserts are debug-only:
//! - BIND_PIN: per (cell, question) (asked, compared, differ) — every pair asked at least once ;
//!   `none` = asked - compared (the record did not answer: at a GUARD question, the asker's flat test
//!   is not the lexical one on its value — the site's B1b population).
//! - GUARD: every question but `B04Redeclares` compares `()` with `()`, so its `differ` is 0 by
//!   construction ; a row there is a defect of the lane.
//! - REACH: per (cell, question) the root-block cells' claim — the question is asked (`asked > 0`)
//!   and the record's answer is None at least once (`none > 0`) — written BEFORE the lane was run ;
//!   `asked = 0` is no observation, never a pass.
//! - OUTCOME: a cell that does not lex, parse or elaborate is listed with what the PRE path gives it.
//! - DECL_EQ (plan pass 3, RULE-ROW): the DECL question counts its asker's kinds over its asker's extent, so it
//!   restates the asker on every cell ; a differ is a kind or a part the two do not share (B-3's class).
//! - ASK (plan pass 3): every EXTENT column that holds uses (WITNESS) has a cell putting a capture there,
//!   and the question must answer None on it — a record built over less than its asker reads answers Some
//!   there (B-4's class) ; its control without the capture must answer Some.
//! - Not in REACH, PRE-EMPTED (measured by code, asked > 0 elsewhere): B02Inout, B03Inout, B05Inout
//!   (at 2bb2be86 proofs.rs:457-461 and :477 return before them on any declaration of the formal) ;
//!   B03Mdrv at call_body_writes_whole (the body-level declaration check, multidriver.rs:589-595, and
//!   the kept-out `stmt_writes_whole_ident`, :597, answer before a03's walker at :601).
//!
//! `bind_dual_controls` plants a defect in a copy of the measured logs for each check and asserts the
//! check reports it (test-side mutations: no hook in elaborate, no env var).
//! - CALL_ROW / ASKER_SRC / RECORD_SRC / WINDOW / VALUE / EXTENT (premise round 3 N-4,
//!   `bind_dual_askers`): EXTENT's maintenance rule as a check over the source tree, the asker side and
//!   the record side — see the section `G27's maintenance` below ;
//!   `bind_dual_askers_controls` plants each failure in an in-memory copy of the sources.
//!
//! COLUMNS — the parts and kinds an asker may read, the names every EXTENT row and every asker message
//! use (the record question at a call row holds P01-P18 for every question ; the H / M / X columns only
//! as the question's EXTENT rows say):
//! - P01 body statements (sub-statements, case arms) ; P02 statement expressions (rhs, conditions,
//!   arguments, return values) ; P03 lvalues ; P04 timing controls (delay, event, sensitivity, wait) ;
//!   P05 for-loop header init / step ; P06 nested Block / Fork declaration names ; P07 nested Block /
//!   Fork declaration initializers ; P08 nested declaration types / dims ; P09 Block / Fork labels ;
//!   P10 with-clause bodies ; P11 with-clause iterators ; P12 randomize-with arguments / constraints ;
//!   P13 SVA bodies (clock, disable iff, sequences, property) ; P14 SVA local variables ; P15 assertion
//!   action blocks (pass / fail, then / else) ; P16 procedural continuous assigns (assign / force /
//!   deassign / release) ; P17 call targets (task / function call heads) ; P18 disable / event-trigger
//!   targets.
//! - H01 formal names ; H02 formal defaults ; H03 formal types / dims / direction ; H04 top-level
//!   declaration names ; H05 top-level declaration initializers ; H06 top-level declaration types /
//!   dims ; H07 routine enums / typedefs ; H08 routine name (the routine header: what a record holds
//!   only when its constructor takes the routine).
//! - M01 module process bodies ; M02 generate items (what a record holds only when its constructor
//!   takes the module's items).
//! - X01 the asked declaration's own block: its sibling declarations' initializers (outside a stmts
//!   value).
//! - Kinds a DECL counts: K01 DeclStmt (Block / Fork declaration ; for / foreach variables as the
//!   parser wraps them) ; K02 DeclRoot (routine top-level declaration) ; K03 TfPort (formal) ; K04
//!   FunctionName ; K05 TaskName ; K06 TypedefName ; K07 EnumLabel ; K08 StructMember ; K09
//!   BlockLabel ; K10 ForkLabel ; K11 SvaLocal ; K12 WithIter explicit ; K13 WithIter implicit `item`.
//! - EXTENT classes: WITNESS (an initializer the asker reads: the record must hold it, and an ASK
//!   `none` row names a cell with a capture there) ; HELD (names the record holds as rows) ; SPELL
//!   (read to name the asked spelling) ; ATTR (a declaration's type, read per row) ; OUT (a kind the
//!   DECL's set excludes: the asker does not read the field that carries it) ; UNREACHED (a WITNESS
//!   column no design reaches with a capture in it).

use diag::{LogEvent, LogSink};
use elaborate::{DualOut, DualRow};
use std::collections::BTreeMap;
use std::path::Path;

struct Quiet;
impl LogSink for Quiet {
    fn emit(&self, _: LogEvent) {}
}

/// One cell: its outcome (`ok`, `elab-refused`, `lex-error`, `parse-error`) and B1's log.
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
        sc.bind_dual,
    )
}

fn cells() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bind_dual");
    let mut v: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("tests/bind_dual")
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
    assert!(!all.is_empty(), "no cell in tests/bind_dual");
    let mut out = BTreeMap::new();
    let mut logs = BTreeMap::new();
    for (name, src) in &all {
        let (outcome, d) = dual_of(src);
        out.insert(name.clone(), outcome.to_string());
        logs.insert(name.clone(), d);
    }
    (out, logs)
}

/// (cell, question) -> (asked, compared, differ), every pair asked at least once or with a row.
fn table(logs: &BTreeMap<String, DualOut>) -> BTreeMap<(String, String), (u32, u32, u32)> {
    let mut m: BTreeMap<(String, String), (u32, u32, u32)> = BTreeMap::new();
    for (cell, d) in logs {
        for s in &d.seen {
            if s.asked > 0 {
                let e = m.entry((cell.clone(), format!("{:?}", s.q))).or_default();
                e.0 = s.asked;
                e.1 = s.compared;
            }
        }
        for r in &d.rows {
            m.entry((cell.clone(), format!("{:?}", r.q))).or_default().2 += 1;
        }
    }
    m
}

/// The one DECL question (its record answer is compared with PRE's) ; every other one is a GUARD.
const DECL_Q: &str = "B04Redeclares";

/// (cell, question, asked, compared, differ) measured on the probe (debug build), every pair asked.
const BIND_PIN: &[(&str, &str, u32, u32, u32)] = &[
    ("bd1", "B03Hoist", 1, 1, 0),
    ("bd1", "B03Mdrv", 1, 1, 0),
    ("bd1", "B17Module", 1, 0, 0),
    ("bd2", "B01Hoist", 1, 0, 0),
    ("bd2", "B05Da", 1, 0, 0),
    ("bd2", "B17Module", 1, 0, 0),
    ("dl_label", "B17Module", 1, 0, 0),
    ("dl_sv", "B17Module", 2, 2, 0),
    ("dl_up", "B03Mdrv", 1, 1, 0),
    ("dl_up", "B17Module", 3, 3, 0),
    ("ds_same", "B03Mdrv", 1, 1, 0),
    ("ds_same", "B17Module", 1, 1, 0),
    ("dup1", "B17Module", 1, 0, 0),
    ("dw0", "B03Inout", 2, 2, 0),
    ("dw0", "B03Mdrv", 2, 2, 0),
    ("dw0", "B04Redeclares", 2, 2, 0),
    ("dw0", "B05Da", 1, 1, 0),
    ("dw0", "B05Inout", 2, 2, 0),
    ("dw0", "B06InoutCopy", 2, 2, 0),
    ("dw0", "B17Module", 1, 1, 0),
    ("dw1", "B03Inout", 2, 2, 0),
    ("dw1", "B03Mdrv", 2, 2, 0),
    ("dw1", "B04Redeclares", 2, 2, 0),
    ("dw1", "B05Da", 1, 1, 0),
    ("dw1", "B05Inout", 2, 2, 0),
    ("dw1", "B06InoutCopy", 2, 0, 0),
    ("dw1", "B17Module", 1, 1, 0),
    ("dw2", "B03Inout", 2, 2, 0),
    ("dw2", "B03Mdrv", 2, 2, 0),
    ("dw2", "B04Redeclares", 2, 2, 0),
    ("dw2", "B05Da", 1, 1, 0),
    ("dw2", "B05Inout", 2, 2, 0),
    ("dw2", "B06InoutCopy", 2, 0, 0),
    ("dw2", "B17Module", 1, 1, 0),
    // §5.2 Q-NETBIND U2 (IEEE 1800-2017 5.6.1): the block-local `\w ` IS `w`, one net, not two
    ("esc1", "B03Mdrv", 1, 1, 0),
    ("esc1", "B17Module", 1, 0, 0),
    ("f11p", "B17Module", 1, 1, 0),
    ("f11q", "B17Module", 1, 1, 0),
    ("fk1", "B05Da", 1, 1, 0),
    ("fk1", "B17Module", 1, 1, 0),
    ("fn1", "B11FrameSet", 1, 1, 0),
    ("fn1", "B14WritesOut", 1, 1, 0),
    ("fn1", "B17Module", 1, 1, 0),
    ("gf1", "B17Module", 1, 1, 0),
    ("hs_inst", "B03Mdrv", 1, 1, 0),
    ("hs_inst", "B17Module", 2, 1, 0),
    ("hs_mod", "B03Mdrv", 1, 1, 0),
    ("hs_mod", "B17Module", 2, 1, 0),
    ("ic1", "B03Mdrv", 3, 3, 0),
    ("ic1", "B04Redeclares", 1, 1, 0),
    ("ic1", "B06InoutCopy", 1, 0, 0),
    ("ic1", "B17Module", 1, 1, 0),
    ("lb1", "B11FrameSet", 1, 0, 0),
    ("lb1", "B14WritesOut", 1, 0, 0),
    ("lb1", "B17Module", 1, 1, 0),
    ("nb1", "B17Module", 1, 1, 0),
    ("pi1", "B11FrameSet", 1, 1, 0),
    ("pi1", "B14WritesOut", 1, 1, 0),
    ("pi1", "B17Module", 1, 1, 0),
    ("pi1s", "B01RetVar", 1, 1, 0),
    ("pi1s", "B11FrameSet", 1, 1, 0),
    ("pi1s", "B14WritesOut", 1, 1, 0),
    ("pi1s", "B15PkgFunc", 1, 1, 0),
    ("pi1s", "B17Module", 1, 1, 0),
    ("pi2", "B03Mdrv", 2, 2, 0),
    ("pi2", "B17Module", 1, 1, 0),
    ("pi2s", "B03Mdrv", 2, 2, 0),
    ("pi2s", "B16PkgTask", 1, 1, 0),
    ("pi2s", "B17Module", 1, 1, 0),
    ("pi3", "B03Mdrv", 2, 2, 0),
    ("pi3", "B17Module", 1, 1, 0),
    ("pi3s", "B03Mdrv", 2, 2, 0),
    ("pi3s", "B16PkgTask", 1, 0, 0),
    ("pi3s", "B17Module", 1, 1, 0),
    ("rb_auto", "B03Hoist", 1, 0, 0),
    ("rb_auto", "B05Da", 1, 0, 0),
    ("rb_auto", "B17Module", 1, 0, 0),
    ("rb_cb", "B02Callee", 2, 0, 0),
    ("rb_cb", "B03Mdrv", 4, 4, 0),
    ("rb_cb", "B17Module", 1, 1, 0),
    ("rb_defer", "B05Da", 2, 1, 0),
    ("rb_defer", "B07Defer", 2, 1, 0),
    ("rb_defer", "B17Module", 1, 0, 0),
    ("rb_dyn", "B03Mdrv", 2, 2, 0),
    ("rb_dyn", "B10DynRo", 1, 0, 0),
    ("rb_dyn", "B11FrameSet", 1, 0, 0),
    ("rb_dyn", "B14WritesOut", 1, 0, 0),
    ("rb_dyn", "B17Module", 1, 1, 0),
    ("rb_fn", "B11FrameSet", 2, 0, 0),
    ("rb_fn", "B14WritesOut", 2, 0, 0),
    ("rb_fn", "B17Module", 1, 1, 0),
    ("rb_inl", "B03Mdrv", 2, 2, 0),
    ("rb_inl", "B08RetSel", 1, 0, 0),
    ("rb_inl", "B11FrameSet", 1, 0, 0),
    ("rb_inl", "B13Reduce", 1, 0, 0),
    ("rb_inl", "B17Module", 1, 1, 0),
    ("rb_io1", "B04Redeclares", 2, 2, 0),
    ("rb_io1", "B05Da", 1, 1, 0),
    ("rb_io1", "B06InoutCopy", 2, 0, 0),
    ("rb_io1", "B17Module", 1, 1, 0),
    ("rb_io2", "B02Callee", 2, 0, 0),
    ("rb_io2", "B02Inout", 2, 2, 0),
    ("rb_io2", "B03Inout", 4, 4, 0),
    ("rb_io2", "B03Mdrv", 4, 4, 0),
    ("rb_io2", "B04Redeclares", 2, 2, 0),
    ("rb_io2", "B05Da", 1, 1, 0),
    ("rb_io2", "B05Inout", 2, 2, 0),
    ("rb_io2", "B06InoutCopy", 2, 2, 0),
    ("rb_io2", "B17Module", 1, 1, 0),
    ("rb_mdrv", "B02Callee", 2, 2, 0),
    ("rb_mdrv", "B03Mdrv", 7, 7, 0),
    ("rb_mdrv", "B17Module", 1, 1, 0),
    ("rb_mod", "B03Mdrv", 2, 2, 0),
    ("rb_mod", "B17Module", 1, 0, 0),
    ("rb_pkg", "B01RetVar", 1, 0, 0),
    ("rb_pkg", "B03Mdrv", 7, 7, 0),
    ("rb_pkg", "B11FrameSet", 3, 0, 0),
    ("rb_pkg", "B14WritesOut", 2, 0, 0),
    ("rb_pkg", "B15PkgFunc", 1, 0, 0),
    ("rb_pkg", "B16PkgTask", 1, 0, 0),
    ("rb_pkg", "B17Module", 1, 1, 0),
    ("rb_rw", "B03Mdrv", 4, 4, 0),
    ("rb_rw", "B05Da", 2, 0, 0),
    ("rb_rw", "B17Module", 1, 0, 0),
    ("rb_str", "B01Hoist", 2, 1, 0),
    ("rb_str", "B05Da", 1, 0, 0),
    ("rb_str", "B17Module", 1, 0, 0),
    ("rb_tail", "B05Da", 1, 0, 0),
    ("rb_tail", "B17Module", 1, 1, 0),
    ("s1", "B05Da", 1, 1, 0),
    ("s1", "B17Module", 1, 0, 0),
    ("s3", "B05Da", 1, 1, 0),
    ("s3", "B17Module", 1, 0, 0),
    ("sib1", "B17Module", 1, 1, 0),
    ("sib2", "B17Module", 1, 1, 0),
    ("ta1", "B17Module", 1, 1, 0),
    ("tsc2", "B03Mdrv", 2, 2, 0),
    ("tsc2", "B16PkgTask", 1, 1, 0),
    ("tsc2", "B17Module", 1, 1, 0),
    ("tsc3", "B03Mdrv", 2, 2, 0),
    ("tsc3", "B16PkgTask", 1, 1, 0),
    ("tsc3", "B17Module", 1, 1, 0),
    ("uh1", "B17Module", 1, 1, 0),
    ("vf3", "B03Mdrv", 3, 3, 0),
    ("vf3", "B17Module", 2, 1, 0),
    ("vf3", "B19Vif", 3, 2, 0),
    ("vf4", "B03Mdrv", 3, 3, 0),
    ("vf4", "B17Module", 2, 1, 0),
    ("vf4", "B19Vif", 3, 2, 0),
    ("vif1", "B17Module", 2, 2, 0),
    ("vif1", "B19Vif", 1, 1, 0),
    ("w4b", "B03Mdrv", 1, 1, 0),
    ("w4b", "B17Module", 1, 1, 0),
    ("w4q", "B03Mdrv", 2, 2, 0),
    ("w4q", "B17Module", 1, 1, 0),
    ("w9", "B03Mdrv", 4, 4, 0),
    ("w9", "B17Module", 1, 1, 0),
    ("w_hs", "B01Hoist", 1, 0, 0),
    ("w_hs", "B03Mdrv", 2, 2, 0),
    ("w_hs", "B05Da", 1, 0, 0),
    ("w_hs", "B17Module", 1, 0, 0),
    ("w_hs0", "B01Hoist", 1, 1, 0),
    ("w_hs0", "B03Mdrv", 2, 2, 0),
    ("w_hs0", "B05Da", 1, 0, 0),
    ("w_hs0", "B17Module", 1, 0, 0),
    ("w_io", "B03Mdrv", 2, 2, 0),
    ("w_io", "B05Da", 1, 1, 0),
    ("w_io", "B06InoutCopy", 2, 0, 0),
    ("w_io", "B17Module", 1, 1, 0),
    ("w_io0", "B03Mdrv", 2, 2, 0),
    ("w_io0", "B05Da", 1, 1, 0),
    ("w_io0", "B06InoutCopy", 2, 2, 0),
    ("w_io0", "B17Module", 1, 1, 0),
    ("w_rv", "B11FrameSet", 1, 1, 0),
    ("w_rv", "B14WritesOut", 1, 1, 0),
    ("w_rv", "B15PkgFunc", 1, 0, 0),
    ("w_rv", "B17Module", 1, 1, 0),
    ("w_rv0", "B11FrameSet", 1, 1, 0),
    ("w_rv0", "B14WritesOut", 1, 1, 0),
    ("w_rv0", "B15PkgFunc", 1, 1, 0),
    ("w_rv0", "B17Module", 1, 1, 0),
    ("w_rvc", "B11FrameSet", 2, 2, 0),
    ("w_rvc", "B14WritesOut", 2, 2, 0),
    ("w_rvc", "B15PkgFunc", 3, 1, 0),
    ("w_rvc", "B17Module", 1, 1, 0),
];

/// The root-block claim per (cell, question): asked > 0 and none > 0 (written before the run).
const REACH: &[(&str, &str)] = &[
    ("rb_str", "B01Hoist"),
    ("rb_auto", "B05Da"),
    ("rb_auto", "B03Hoist"),
    ("rb_defer", "B07Defer"),
    ("rb_io1", "B06InoutCopy"),
    ("rb_cb", "B02Callee"),
    ("rb_io2", "B02Callee"),
    ("rb_inl", "B08RetSel"),
    ("rb_inl", "B13Reduce"),
    ("rb_fn", "B11FrameSet"),
    ("rb_fn", "B14WritesOut"),
    ("rb_dyn", "B10DynRo"),
    ("rb_pkg", "B15PkgFunc"),
    ("rb_pkg", "B16PkgTask"),
    ("rb_pkg", "B01RetVar"),
    ("rb_mod", "B17Module"),
    ("rb_rw", "B05Da"),
    ("rb_tail", "B05Da"),
    ("vf3", "B19Vif"),
    ("vf4", "B19Vif"),
    // The two owed cells of plan pass 3 (PB40, PB52): the plan claimed their None direction before the
    // cells were written ; these three rows were added after the lane ran on them. bd2 — a sibling
    // initializer's use of `s` before the block's own `s` (R2 BeforeDecl at GUARD-ROOT ; its control
    // with the declaration first answers Some) ; lb1 — the head of `blk.x` spelled like the body's
    // block label (P24 NoClause at GUARD-SET ; its control without that use answers Some).
    ("bd2", "B01Hoist"),
    ("lb1", "B11FrameSet"),
    ("lb1", "B14WritesOut"),
];

/// RULE-ROW (plan pass 3, Q3): each B1 question's asker row outside the statement tree (first derived by
/// the plan's census from the asker matrix ; the columns and classes are this file's COLUMNS):
/// (question, column, file under crates/, asker fn, the read's text, class). `bind_dual_askers` checks every
/// row against the source tree (EXTENT): the fn is an asker of the question pinned here (an ASKER_SRC row
/// naming the question, or a WINDOWS row of the question in a host) ; the read's text is in the fn's text
/// (a host: in the question's windows), `dual_seen` statements left out — for OUT, it is NOT there (the
/// DECL's asker does not read the field that carries the kind: `label` K09 K10, `local_vars` K11,
/// `iter_var` K12 K13, whose `None` is the implicit `item`) ; a WITNESS row has an ASK `none` row.
/// UNREACHED (B01RetVar H05): a with-clause, the one binder an initializer holds that the record rules,
/// makes the package-scoped call refuse before the asker runs, by the root and by a callee — cells w_rv
/// w_rv0 w_rvc, PRE E3009, asked 0.
const EXTENT: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "B01Hoist",
        "X01",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        "nn.init",
        "WITNESS",
    ),
    (
        "B01RetVar",
        "H05",
        "elaborate/src/pkg_scoped_frames.rs",
        "return_var_read_before_write",
        "n.init",
        "UNREACHED",
    ),
    (
        "B01RetVar",
        "H08",
        "elaborate/src/pkg_scoped_frames.rs",
        "return_var_read_before_write",
        "f.name.name",
        "HELD",
    ),
    (
        "B04Redeclares",
        "K01",
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "decls",
        "HELD",
    ),
    (
        "B04Redeclares",
        "K09",
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "label",
        "OUT",
    ),
    (
        "B04Redeclares",
        "K10",
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "label",
        "OUT",
    ),
    (
        "B04Redeclares",
        "K11",
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "local_vars",
        "OUT",
    ),
    (
        "B04Redeclares",
        "K12",
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "iter_var",
        "OUT",
    ),
    (
        "B04Redeclares",
        "K13",
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "iter_var",
        "OUT",
    ),
    (
        "B06InoutCopy",
        "H04",
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        "n.name.name == formal",
        "HELD",
    ),
    (
        "B06InoutCopy",
        "H05",
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        "n.init",
        "WITNESS",
    ),
    (
        "B10DynRo",
        "H01",
        "elaborate/src/inline_fn.rs",
        "func_r2_inlinable",
        "self.is_input_dyn_array_formal(p)",
        "SPELL",
    ),
    (
        "B10DynRo",
        "H03",
        "elaborate/src/inline_fn.rs",
        "func_r2_inlinable",
        "p.dir",
        "SPELL",
    ),
    (
        "B11FrameSet",
        "H01",
        "elaborate/src/frames_classify.rs",
        "body_reads_only_locals",
        "p.name.name",
        "HELD",
    ),
    (
        "B11FrameSet",
        "H03",
        "elaborate/src/inline_fn.rs",
        "body_needs_context_width",
        "p.dtype.port()",
        "ATTR",
    ),
    (
        "B11FrameSet",
        "H04",
        "elaborate/src/frames_classify.rs",
        "body_selects_mdpacked_local",
        "n.name.name",
        "HELD",
    ),
    (
        "B11FrameSet",
        "H06",
        "elaborate/src/frames_classify.rs",
        "body_selects_mdpacked_local",
        "d.dtype.packed_dims()",
        "ATTR",
    ),
    (
        "B11FrameSet",
        "H08",
        "elaborate/src/frames_classify.rs",
        "body_reads_only_locals",
        "f.name.name",
        "HELD",
    ),
    (
        "B13Reduce",
        "H04",
        "elaborate/src/frames_classify.rs",
        "body_selects_mdpacked_local",
        "n.name.name",
        "HELD",
    ),
    (
        "B13Reduce",
        "H06",
        "elaborate/src/frames_classify.rs",
        "body_selects_mdpacked_local",
        "d.dtype.packed_dims()",
        "ATTR",
    ),
    (
        "B14WritesOut",
        "H01",
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "p.name.name",
        "HELD",
    ),
    (
        "B14WritesOut",
        "H04",
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "n.name.name",
        "HELD",
    ),
    (
        "B14WritesOut",
        "H07",
        "elaborate/src/frames_classify_write.rs",
        "ast_func_body_writes_outside",
        "&func.body_enums",
        "HELD",
    ),
    (
        "B14WritesOut",
        "H08",
        "elaborate/src/frames_classify_write.rs",
        "ast_func_body_writes_outside",
        "Some(&func.name.name)",
        "HELD",
    ),
    (
        "B15PkgFunc",
        "H01",
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "p.name.name",
        "HELD",
    ),
    (
        "B15PkgFunc",
        "H04",
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "n.name.name",
        "HELD",
    ),
    (
        "B15PkgFunc",
        "H05",
        "elaborate/src/package.rs",
        "pkg_decls_pure",
        "n.init",
        "WITNESS",
    ),
    (
        "B15PkgFunc",
        "H07",
        "elaborate/src/package.rs",
        "pkg_func_self_contained",
        "&func.body_enums",
        "HELD",
    ),
    (
        "B15PkgFunc",
        "H08",
        "elaborate/src/package.rs",
        "pkg_func_self_contained",
        "Some(&func.name.name)",
        "HELD",
    ),
    (
        "B16PkgTask",
        "H01",
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "p.name.name",
        "HELD",
    ),
    (
        "B16PkgTask",
        "H04",
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "n.name.name",
        "HELD",
    ),
    (
        "B16PkgTask",
        "H05",
        "elaborate/src/package.rs",
        "pkg_decls_pure",
        "n.init",
        "WITNESS",
    ),
    (
        "B16PkgTask",
        "H07",
        "elaborate/src/package.rs",
        "task_self_contained_impl",
        "&task.body_enums",
        "HELD",
    ),
    (
        "B17Module",
        "M01",
        "elaborate/src/block_local_class.rs",
        "compute_per_entry_block_locals",
        "walk(&p.body",
        "HELD",
    ),
    (
        "B17Module",
        "M02",
        "elaborate/src/block_local_class.rs",
        "for_each_proc",
        "ast::GenItem::For",
        "HELD",
    ),
];

/// The witness cells of EXTENT (plan pass 3, Q3), written before the lane ran: (question, column, cell, want).
/// `none`: asked > 0 and none > 0 (the cell puts a capture in the column, so a record holding the column answers
/// None) ; `some`: asked > 0 and compared > 0 (the same cell without the capture) ; `decl`: asked > 0,
/// compared > 0 and differ = 0 (a row of a kind the DECL's asker does not count). Every WITNESS row of EXTENT
/// has a `none` row here, every OUT row a `decl` row or none (a kind no reachable cell holds is said so).
const ASK: &[(&str, &str, &str, &str)] = &[
    ("B01Hoist", "X01", "w_hs", "none"),
    ("B01Hoist", "X01", "w_hs0", "some"),
    ("B06InoutCopy", "H05", "w_io", "none"),
    ("B06InoutCopy", "H05", "w_io0", "some"),
    ("B15PkgFunc", "H05", "pi1s", "some"), // §5.2 Q-PKGBLKLEAK: the capture is respelled
    ("B15PkgFunc", "H05", "w_rv", "none"),
    ("B15PkgFunc", "H05", "w_rv0", "some"),
    ("B15PkgFunc", "H05", "w_rvc", "none"),
    ("B16PkgTask", "H05", "pi2s", "some"), // §5.2 Q-PKGBLKLEAK: the capture is respelled
    ("B16PkgTask", "H05", "pi3s", "none"),
    ("B04Redeclares", "K12", "dw1", "decl"),
    ("B04Redeclares", "K13", "dw2", "decl"),
];

/// A cell that does not elaborate on the PRE path: (cell, outcome).
const OUTCOME: &[(&str, &str)] = &[
    ("bd2", "elab-refused"),
    ("dl_label", "elab-refused"),
    ("dl_up", "elab-refused"),
    ("dup1", "elab-refused"),
    ("fk1", "elab-refused"),
    ("hs_mod", "elab-refused"),
    ("ic1", "elab-refused"),
    ("imp1", "parse-error"),
    ("lb1", "elab-refused"),
    ("nb1", "elab-refused"),
    ("rb_auto", "elab-refused"),
    ("rb_defer", "elab-refused"),
    ("rb_dyn", "elab-refused"),
    ("rb_fn", "elab-refused"),
    ("rb_io1", "elab-refused"),
    ("rb_io2", "elab-refused"),
    ("rb_pkg", "elab-refused"),
    ("rb_rw", "elab-refused"),
    ("rb_str", "elab-refused"),
    ("s1", "elab-refused"),
    ("s3", "elab-refused"),
    ("tsc1", "parse-error"),
    ("tsc2", "elab-refused"),
    ("vf1", "parse-error"),
    ("vf3", "elab-refused"),
    ("vf4", "elab-refused"),
    ("w_hs", "elab-refused"),
    ("w_hs0", "elab-refused"),
    ("w_io", "elab-refused"),
    ("w_io0", "elab-refused"),
    ("w_rv", "elab-refused"),
    ("w_rv0", "elab-refused"),
    ("w_rvc", "elab-refused"),
];

fn checks(out: &BTreeMap<String, String>, logs: &BTreeMap<String, DualOut>) -> Vec<String> {
    let mut msgs = Vec::new();
    let got = table(logs);
    let mut pinned: BTreeMap<(String, String), (u32, u32, u32)> = BTreeMap::new();
    for (c, q, a, k, d) in BIND_PIN {
        pinned.insert((c.to_string(), q.to_string()), (*a, *k, *d));
    }
    for (key, v) in &got {
        match pinned.get(key) {
            Some(p) if p == v => {}
            Some(p) => msgs.push(format!(
                "BIND_PIN {} {} pinned {:?} measured {:?}",
                key.0, key.1, p, v
            )),
            None => msgs.push(format!(
                "BIND_PIN {} {} unpinned, measured {:?}",
                key.0, key.1, v
            )),
        }
        if key.1 != DECL_Q && v.2 > 0 {
            msgs.push(format!(
                "GUARD {} {} differ={} (a guard compares () with ())",
                key.0, key.1, v.2
            ));
        }
        if key.1 == DECL_Q && v.2 > 0 {
            msgs.push(format!(
                "DECL_EQ {} {} differ={} (a DECL over its asker's row restates the asker: a differ is a kind or extent the two do not share)",
                key.0, key.1, v.2
            ));
        }
    }
    for (q, col, cell, want) in ASK {
        let m = got.get(&(cell.to_string(), q.to_string())).copied();
        let ok = match (*want, m) {
            ("none", Some((a, k, _))) => a > 0 && a > k,
            ("some", Some((a, k, _))) => a > 0 && k > 0,
            ("decl", Some((a, k, d))) => a > 0 && k > 0 && d == 0,
            _ => false,
        };
        if !ok {
            msgs.push(format!(
                "ASK {cell} {q} {col} want {want}, measured {m:?} (asked, compared, differ)"
            ));
        }
    }
    for key in pinned.keys() {
        if !got.contains_key(key) {
            msgs.push(format!("BIND_PIN {} {} pinned, not measured", key.0, key.1));
        }
    }
    for (c, q) in REACH {
        match got.get(&(c.to_string(), q.to_string())) {
            Some((a, k, _)) if *a > 0 && a > k => {}
            Some(v) => msgs.push(format!(
                "REACH {c} {q} asked>0 and none>0 wanted, measured {v:?}"
            )),
            None => msgs.push(format!("REACH {c} {q} asked = 0 (no observation)")),
        }
    }
    let listed: BTreeMap<&str, &str> = OUTCOME.iter().copied().collect();
    for (cell, o) in out {
        let want = listed.get(cell.as_str()).copied().unwrap_or("ok");
        if want != o {
            msgs.push(format!("OUTCOME {cell} listed {want} measured {o}"));
        }
    }
    msgs
}

#[test]
fn bind_dual_lane() {
    let (out, logs) = measure();
    let mut lines = Vec::new();
    for ((c, q), (a, k, d)) in table(&logs) {
        lines.push(format!(
            "BIND {c} {} {q} asked={a} compared={k} none={} differ={d}",
            out[&c],
            a - k
        ));
    }
    for (c, o) in &out {
        if !logs[c].seen.iter().any(|s| s.asked > 0) {
            lines.push(format!("BIND {c} {o} asked=0"));
        }
    }
    println!("{}", lines.join("\n"));
    if cfg!(debug_assertions) {
        let msgs = checks(&out, &logs);
        println!("{}", msgs.join("\n"));
        assert!(msgs.is_empty(), "{}", msgs.join("\n"));
    }
}

#[test]
fn bind_dual_controls() {
    if !cfg!(debug_assertions) {
        return;
    }
    let (out, logs) = measure();
    assert!(
        checks(&out, &logs).is_empty(),
        "the lane must pass before its controls"
    );
    let mut silent = Vec::new();
    // GUARD: a row on a guard question.
    if let Some((c, q)) = table(&logs).keys().find(|(_, q)| q != DECL_Q).cloned() {
        let mut l2 = logs.clone();
        let d = l2.get_mut(&c).expect("cell");
        let qv = d
            .seen
            .iter()
            .find(|s| format!("{:?}", s.q) == q)
            .expect("q")
            .q;
        d.rows.push(DualRow { q: qv });
        if !checks(&out, &l2).iter().any(|m| m.starts_with("GUARD")) {
            silent.push("GUARD");
        }
    }
    // REACH: the record answers every ask of a root-block pair.
    if let Some((c, q)) = REACH.first() {
        let mut l2 = logs.clone();
        if let Some(d) = l2.get_mut(*c) {
            for s in d.seen.iter_mut() {
                if format!("{:?}", s.q) == *q {
                    s.compared = s.asked;
                }
            }
        }
        if !checks(&out, &l2).iter().any(|m| m.starts_with("REACH")) {
            silent.push("REACH");
        }
    }
    // BIND_PIN: one count moves.
    if let Some(c) = logs
        .keys()
        .find(|c| logs[*c].seen.iter().any(|s| s.asked > 0))
        .cloned()
    {
        let mut l2 = logs.clone();
        let d = l2.get_mut(&c).expect("cell");
        if let Some(s) = d.seen.iter_mut().find(|s| s.asked > 0) {
            s.asked += 1;
        }
        if !checks(&out, &l2).iter().any(|m| m.starts_with("BIND_PIN")) {
            silent.push("BIND_PIN");
        }
    }
    // OUTCOME: a cell's outcome moves.
    if let Some(c) = out.keys().next().cloned() {
        let mut o2 = out.clone();
        o2.insert(c, "lex-error-planted".to_string());
        if !checks(&o2, &logs).iter().any(|m| m.starts_with("OUTCOME")) {
            silent.push("OUTCOME");
        }
    }
    // DECL_EQ: a row on the DECL question.
    if let Some((c, _)) = table(&logs).keys().find(|(_, q)| q == DECL_Q).cloned() {
        let mut l2 = logs.clone();
        let d = l2.get_mut(&c).expect("cell");
        let qv = d
            .seen
            .iter()
            .find(|s| format!("{:?}", s.q) == DECL_Q)
            .expect("q")
            .q;
        d.rows.push(DualRow { q: qv });
        if !checks(&out, &l2).iter().any(|m| m.starts_with("DECL_EQ")) {
            silent.push("DECL_EQ");
        }
    }
    // ASK: a witness's record answers every ask.
    if let Some((q, _, c, _)) = ASK.iter().find(|(_, _, _, w)| *w == "none") {
        let mut l2 = logs.clone();
        if let Some(d) = l2.get_mut(*c) {
            for s in d.seen.iter_mut() {
                if format!("{:?}", s.q) == *q {
                    s.compared = s.asked;
                }
            }
        }
        if !checks(&out, &l2).iter().any(|m| m.starts_with("ASK")) {
            silent.push("ASK");
        }
    }
    assert!(silent.is_empty(), "{}", silent.join("\n"));
}

// ── G27's maintenance (premise round 3 N-4): what the record's answers depend on is pinned ──
//
// The record question at a call row holds the statement tree (P01-P18, COLUMNS above) for every
// question, so an edit of a free fn over statement-tree or leaf types (Stmt, Expr, Lvalue, a name, a
// literal) can make the PRE question read only parts the record already holds: at most one more None,
// never a wrong Some. What can make it read a part the record does not hold, or count another kind, is
// pinned here and read by the test from the source tree:
// - CALL_ROW: the set of shadow call rows (`DualQ::Bnn` in elaborate's src, its enclosing fn) ;
// - ASKER_SRC: the whole text of each asker fn that reads through `&self` (tables, lookups) or takes a
//   routine or a module value (the header H01-H08, the module M01-M02), and of the DECL's asker
//   `stmt_redeclares` (its kind set) ;
// - WINDOW: in a host — a fn that carries the value to the PRE call and asks nothing itself — the
//   lines from the PRE call to its `dual_seen` statement (hoist_one_block_local's B01Hoist window holds
//   the inline X01 reads), and VALUE: the PRE call's lines and the shadow's closure both name the pinned
//   value, so the shadow reads the value the PRE call reads ;
// - EXTENT: every row's read is in the fn the row names (EXTENT above).
// The record side is pinned in two parts: what lexscope's files compute (the record's constructors and
// questions, `BodyDecls::of*` .. `guard_*` / `flat_exact_*`, and every lexscope fn they reach) by
// elaborate's scope_surface (SURF_BODY, the body of every fn of the lexscope file set) ; what the
// record reads that a fn OUTSIDE lexscope computes for it alone by RECORD_SRC below (process_bodies,
// callee_guard, and hdl-ast's walk fns the record's descent calls). An input both sides read alike
// (is_input_dyn_array_formal, lookup_func / lookup_task, the values in hand) moves both, so it needs no
// pin. Every message says which side changed, what changed, then the re-check from this repo alone,
// then the measured row.
// NOT-PROMISED: a read reached through a call the pins do not see (a trait object, a fn pointer: the
// asker's reads through `call_effect` inside B03Mdrv's `out` closure — the closure's body is in the
// window, its `let out` line and the callee bodies it reads are not), and a type's definition (a new AST variant meets the walkers'
// matches, which the build checks). VALUE checks that the PRE lines and the shadow's closure both NAME
// each pinned value token anywhere in the window (minus the `dual_seen` statements), not that the same
// argument position carries it: a window where the token also stands elsewhere (B17Module's `module`)
// passes VALUE on that name alone, and only the WINDOW digest sees a changed argument.

/// (question, file under crates/, enclosing fn, lines): every shadow call row of B1.
const CALL_ROWS: &[(&str, &str, &str, u32)] = &[
    (
        "B01Hoist",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        1,
    ),
    (
        "B01RetVar",
        "elaborate/src/pkg_scoped_frames.rs",
        "return_var_read_before_write",
        1,
    ),
    (
        "B02Callee",
        "elaborate/src/block_local/gate.rs",
        "callee_body_cannot_touch",
        1,
    ),
    (
        "B02Inout",
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        1,
    ),
    (
        "B03Hoist",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        2,
    ),
    (
        "B03Inout",
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        1,
    ),
    (
        "B03Mdrv",
        "elaborate/src/multidriver.rs",
        "call_body_writes_whole",
        1,
    ),
    (
        "B03Mdrv",
        "elaborate/src/multidriver.rs",
        "check_multidriver_processes",
        1,
    ),
    (
        "B03Mdrv",
        "elaborate/src/multidriver.rs",
        "proc_writes_whole_via_call",
        1,
    ),
    (
        "B04Redeclares",
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        1,
    ),
    (
        "B05Da",
        "elaborate/src/block_local/gate.rs",
        "block_local_definitely_assigned",
        1,
    ),
    (
        "B05Inout",
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        1,
    ),
    (
        "B06InoutCopy",
        "elaborate/src/block_local/gate.rs",
        "call_out_actual_writes",
        1,
    ),
    (
        "B07Defer",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        2,
    ),
    (
        "B08RetSel",
        "elaborate/src/inline_fn.rs",
        "reduce_function_body",
        1,
    ),
    (
        "B10DynRo",
        "elaborate/src/inline_fn.rs",
        "func_r2_inlinable",
        1,
    ),
    (
        "B11FrameSet",
        "elaborate/src/frames_classify.rs",
        "build_frame_set",
        1,
    ),
    (
        "B13Reduce",
        "elaborate/src/inline_fn.rs",
        "reduce_function_body",
        1,
    ),
    (
        "B14WritesOut",
        "elaborate/src/frames_classify_write.rs",
        "func_body_writes_outside_name",
        1,
    ),
    (
        "B15PkgFunc",
        "elaborate/src/inline_fn.rs",
        "inline_pkg_function",
        1,
    ),
    (
        "B15PkgFunc",
        "elaborate/src/package.rs",
        "inject_pkg_callees",
        1,
    ),
    (
        "B16PkgTask",
        "elaborate/src/package.rs",
        "inject_pkg_callees",
        1,
    ),
    (
        "B17Module",
        "elaborate/src/iface_inst.rs",
        "elaborate_iface_instances",
        1,
    ),
    (
        "B17Module",
        "elaborate/src/instance.rs",
        "elaborate_instance",
        1,
    ),
    (
        "B19Vif",
        "elaborate/src/ports.rs",
        "elaborate_virtual_iface",
        1,
    ),
];

/// (file under crates/, fn, the questions whose asker reads through it, digest): the asker fns that read
/// through `&self` or a routine / module value, and `stmt_redeclares` ; the digest is blake3 over the
/// fn's lines (every fn of that name in the file, in order), its first 16 hex digits.
const ASKER_SRC: &[(&str, &str, &str, &str)] = &[
    (
        "elaborate/src/block_local/gate.rs",
        "block_local_definitely_assigned",
        "B01RetVar B05Da",
        "c1467e895f1f6a3d",
    ),
    (
        "elaborate/src/block_local/gate.rs",
        "call_out_actual_writes",
        "B06InoutCopy",
        "2d9dca05eb9a6306",
    ),
    (
        "elaborate/src/block_local/gate.rs",
        "callee_body_cannot_touch",
        "B02Callee",
        "7430dc6ebdc9e36a",
    ),
    (
        "elaborate/src/block_local/proofs.rs",
        "inout_copy_in_is_dead",
        "B02Inout B03Inout B04Redeclares B05Inout B06InoutCopy",
        "e009e74c45b081b8",
    ),
    (
        "elaborate/src/block_local/proofs.rs",
        "stmt_redeclares",
        "B04Redeclares B06InoutCopy",
        "232baeab16e153cc",
    ),
    (
        "elaborate/src/block_local_class.rs",
        "compute_per_entry_block_locals",
        "B17Module",
        "f5d9ff8f0f93f28c",
    ),
    (
        "elaborate/src/block_local_class.rs",
        "compute_timed_blocks",
        "B17Module",
        "12fc3e7e2e5e2426",
    ),
    (
        "elaborate/src/block_local_class.rs",
        "for_each_proc",
        "B17Module",
        "efd97ca120ecf017",
    ),
    (
        "elaborate/src/dynarr.rs",
        "body_readonly_dyn_ok",
        "B10DynRo",
        "fed9a6a3389f9768",
    ),
    (
        "elaborate/src/frames_classify.rs",
        "body_reads_only_locals",
        "B11FrameSet",
        "2b03edaad933d114",
    ),
    (
        "elaborate/src/frames_classify.rs",
        "body_selects_mdpacked_local",
        "B11FrameSet B13Reduce",
        "d6a8133a93f3b2cb",
    ),
    (
        "elaborate/src/frames_classify.rs",
        "build_frame_set",
        "B11FrameSet",
        "932898e01a394dcd",
    ),
    (
        "elaborate/src/frames_classify_write.rs",
        "ast_func_body_writes_outside",
        "B14WritesOut",
        "28cf514e28563276",
    ),
    (
        "elaborate/src/frames_classify_write.rs",
        "func_body_writes_outside_name",
        "B14WritesOut",
        "d966e7262d8b9e60",
    ),
    (
        "elaborate/src/hoist/mod.rs",
        "lval_is_dyn_formal",
        "B10DynRo",
        "634fd7248a2df9ac",
    ),
    (
        "elaborate/src/inline_fn.rs",
        "body_needs_context_width",
        "B11FrameSet",
        "ee17c9846dc9efa5",
    ),
    (
        "elaborate/src/inline_fn.rs",
        "func_r2_inlinable",
        "B10DynRo",
        "39612b5ff56c6c5d",
    ),
    (
        "elaborate/src/lexscope/frames.rs",
        "fr_block_has",
        "B17Module",
        "e7a26ab339087ac0",
    ),
    (
        "elaborate/src/multidriver.rs",
        "call_body_writes_whole",
        "B03Mdrv",
        "81e7d2e2e416789b",
    ),
    (
        "elaborate/src/multidriver.rs",
        "proc_writes_whole_via_call",
        "B03Mdrv",
        "1a487aad802767bc",
    ),
    (
        "elaborate/src/package.rs",
        "pkg_decls_pure",
        "B15PkgFunc B16PkgTask",
        "cd3cc3e8614b43d7",
    ),
    (
        "elaborate/src/package.rs",
        "pkg_func_self_contained",
        "B15PkgFunc",
        "2c335ca7a34bb70e",
    ),
    (
        "elaborate/src/package.rs",
        "pkg_task_self_contained",
        "B16PkgTask",
        "bb04707a244669bf",
    ),
    (
        "elaborate/src/package.rs",
        "task_self_contained_impl",
        "B16PkgTask",
        "8e7beb90f18d506e",
    ),
    (
        "elaborate/src/pkg_body_scope.rs",
        "rtn_declared_names",
        "B14WritesOut B15PkgFunc B16PkgTask",
        "00fd4f58208cc542",
    ),
    (
        "elaborate/src/pkg_scoped_frames.rs",
        "return_var_read_before_write",
        "B01RetVar",
        "f8305bf6dd6d1644",
    ),
];

/// (file under crates/, fn, the questions whose RECORD reads it — `all`: the record's descent, every B
/// question —, what on the asker side it must agree with, digest as ASKER_SRC's): the record-side
/// inputs computed outside lexscope for the record alone (census by call edges from the record
/// questions the 27 shadows call). A change here moves the record's answer without moving the asker's.
const RECORD_SRC: &[(&str, &str, &str, &str, &str)] = &[
    (
        "elaborate/src/block_local/proofs.rs",
        "callee_guard",
        "B06InoutCopy",
        "inout_copy_in_is_dead's routine resolution (one segment ; function, then task)",
        "ff78019566f22aa1",
    ),
    (
        "elaborate/src/block_local_class.rs",
        "process_bodies",
        "B17Module",
        "the process bodies for_each_proc visits (generate arms included)",
        "3ef0d07f3d7ec7fc",
    ),
    (
        "hdl-ast/src/walk.rs",
        "children",
        "all",
        "the sub-expressions the askers walk (P02 and every part an expression holds)",
        "7e20c5b37201650f",
    ),
    (
        "hdl-ast/src/walk.rs",
        "data_type_parts",
        "all",
        "the range and packed dimensions of a declaration's type (P08, H06)",
        "4b20c1c4d7bd0c90",
    ),
    (
        "hdl-ast/src/walk.rs",
        "for_each_child",
        "all",
        "the sub-expressions the askers walk (P02 and every part an expression holds)",
        "cc9cf8eabf0358ac",
    ),
    (
        "hdl-ast/src/walk.rs",
        "for_each_name_leaf",
        "all",
        "the name leaves of an expression and their positions (the uses the record binds)",
        "e129a56bd8e8aa3e",
    ),
];

/// (question, file under crates/, host fn, the PRE call's fns, the value both read, digest): one row per
/// call row in a host, in the order of the host's `DualQ::` lines for that question. The window: the
/// `dual_seen` statement holding the call row's `DualQ::` line, each PRE fn's call nearest to it in the
/// host (its line to the line closing its parenthesis), and every line between ; the digest is blake3
/// over the window's lines, its first 16 hex digits. B03Mdrv's row also names `call_effect`, the call
/// in the `out` closure its PRE call is handed, so that closure's body is in the window (its `let out`
/// line is not: the window starts at the call).
const WINDOWS: &[(&str, &str, &str, &str, &str, &str)] = &[
    (
        "B01Hoist",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        "stmt_reads_ident rvalue_reads_ident",
        "stmts decls nm",
        "77c7ac9e8d927129",
    ),
    (
        "B03Hoist",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        "stmt_never_assigns_ident",
        "stmts nm",
        "25279996611d84ba",
    ),
    (
        "B03Hoist",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        "stmt_never_assigns_ident",
        "stmts nm",
        "958615268c66b63e",
    ),
    (
        "B07Defer",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        "stmts_defer_read",
        "stmts nm",
        "ea48e8339c68fc20",
    ),
    (
        "B07Defer",
        "elaborate/src/block_local/hoist.rs",
        "hoist_one_block_local",
        "stmts_defer_read",
        "stmts nm",
        "0e3e7a8cac4c9c38",
    ),
    (
        "B03Mdrv",
        "elaborate/src/multidriver.rs",
        "check_multidriver_processes",
        "call_effect stmt_never_writes_ident",
        "p.body name",
        "6a686cdf0390c794",
    ),
    (
        "B08RetSel",
        "elaborate/src/inline_fn.rs",
        "reduce_function_body",
        "body_writes_ret_select",
        "func.body func.name.name",
        "8d6f8b42f53cbcba",
    ),
    (
        "B13Reduce",
        "elaborate/src/inline_fn.rs",
        "reduce_function_body",
        "body_selects_mdpacked_local",
        "func",
        "6c291ab814dcece6",
    ),
    (
        "B15PkgFunc",
        "elaborate/src/inline_fn.rs",
        "inline_pkg_function",
        "pkg_func_self_contained",
        "func",
        "b947c6269ba0c955",
    ),
    (
        "B15PkgFunc",
        "elaborate/src/package.rs",
        "inject_pkg_callees",
        "pkg_func_self_contained",
        "f",
        "ebd5c6579110f931",
    ),
    (
        "B16PkgTask",
        "elaborate/src/package.rs",
        "inject_pkg_callees",
        "pkg_task_self_contained",
        "t",
        "5d08367e59559003",
    ),
    (
        "B17Module",
        "elaborate/src/iface_inst.rs",
        "elaborate_iface_instances",
        "compute_per_entry_block_locals compute_timed_blocks",
        "decl local_names",
        "e387a18650a41b97",
    ),
    (
        "B17Module",
        "elaborate/src/instance.rs",
        "elaborate_instance",
        "compute_per_entry_block_locals compute_timed_blocks",
        "module names",
        "7be581b0add90188",
    ),
    (
        "B19Vif",
        "elaborate/src/ports.rs",
        "elaborate_virtual_iface",
        "collect_vif_bindings",
        "p.body vif",
        "a68c8b02fd90be9e",
    ),
];

/// The crates directory's files a check reads: elaborate's src and every file a pin names.
fn asker_sources() -> BTreeMap<String, String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut m = BTreeMap::new();
    let mut todo = vec![crates.join("elaborate/src")];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).expect("src dir") {
            let p = e.expect("entry").path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let rel = p.strip_prefix(&crates).expect("under crates");
                let rel = rel.to_string_lossy().replace('\\', "/");
                m.insert(rel, std::fs::read_to_string(&p).expect("read src"));
            }
        }
    }
    let named = ASKER_SRC
        .iter()
        .map(|r| r.0)
        .chain(RECORD_SRC.iter().map(|r| r.0))
        .chain(WINDOWS.iter().map(|r| r.1))
        .chain(EXTENT.iter().map(|r| r.2));
    for f in named {
        if !m.contains_key(f) {
            let t = std::fs::read_to_string(crates.join(f)).unwrap_or_default();
            m.insert(f.to_string(), t);
        }
    }
    m
}

/// A fn header's name and indentation: `[pub[(..)]] [const] [unsafe] [async] fn NAME(` or `<`.
fn fn_header(line: &str) -> Option<(&str, usize)> {
    let t = line.trim_start();
    let ind = line.len() - t.len();
    let mut r = t;
    loop {
        let before = r;
        for p in ["const ", "unsafe ", "async "] {
            r = r.strip_prefix(p).unwrap_or(r);
        }
        if let Some(x) = r.strip_prefix("pub") {
            if let Some(y) = x.strip_prefix(' ') {
                r = y;
            } else if let Some(y) = x.strip_prefix('(') {
                r = y.split_once(") ").map_or(r, |(_, z)| z);
            }
        }
        if r == before {
            break;
        }
    }
    let rest = r.strip_prefix("fn ")?;
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    let next = rest[end..].trim_start().chars().next()?;
    (end > 0 && (next == '(' || next == '<')).then_some((&rest[..end], ind))
}

/// (name, first line, last line) of every fn of a formatted source: the body ends at the first later
/// line that is the header's indentation followed by `}` (rustfmt's shape) ; a one-line fn ends on its
/// own line ; a declaration ending in `;` has no body.
fn fn_regions(text: &str) -> Vec<(String, usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some((name, ind)) = fn_header(l) else {
            continue;
        };
        let lt = l.trim_end();
        if lt.ends_with('}') && lt.contains('{') {
            out.push((name.to_string(), i, i));
            continue;
        }
        if lt.ends_with(';') {
            continue;
        }
        let close = format!("{}}}", " ".repeat(ind));
        if let Some(j) = (i + 1..lines.len()).find(|j| lines[*j].trim_end() == close) {
            out.push((name.to_string(), i, j));
        }
    }
    out
}

/// blake3 over lines, its first 16 hex digits.
fn lines_digest<'a>(ls: impl Iterator<Item = &'a str>) -> String {
    let mut h = blake3::Hasher::new();
    for l in ls {
        h.update(l.as_bytes());
        h.update(b"\n");
    }
    h.finalize().to_hex()[..16].to_string()
}

/// The digest of every fn named `name` in `text` (None: no fn of that name).
fn fn_digest(text: &str, name: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let regs: Vec<_> = fn_regions(text)
        .into_iter()
        .filter(|(n, ..)| n == name)
        .collect();
    (!regs.is_empty()).then(|| {
        lines_digest(
            regs.iter()
                .flat_map(|(_, a, b)| lines[*a..=*b].iter().copied()),
        )
    })
}

fn ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Every byte offset of `tok` in `s` not glued to an identifier on an identifier edge of `tok`.
fn tok_finds(s: &str, tok: &str) -> Vec<usize> {
    let (b, tb) = (s.as_bytes(), tok.as_bytes());
    let mut v = Vec::new();
    let mut from = 0;
    while let Some(i) = s[from..].find(tok) {
        let (st, en) = (from + i, from + i + tok.len());
        let left = st == 0 || !ident_byte(tb[0]) || !ident_byte(b[st - 1]);
        let right = en == b.len() || !ident_byte(tb[tb.len() - 1]) || !ident_byte(b[en]);
        if left && right {
            v.push(st);
        }
        from = en;
    }
    v
}

/// The line on which the parenthesis opened at (`li`, byte `col`) closes ; `//` comments are skipped.
fn paren_close(lines: &[&str], li: usize, col: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (j, l) in lines.iter().enumerate().skip(li) {
        let from = if j == li { col } else { 0 };
        let code = l[from..].split("//").next().unwrap_or("");
        for c in code.chars() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(j);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// Every `dual_seen` statement of `lines[a..=b]`: (its first line, its last line).
fn dual_spans(lines: &[&str], a: usize, b: usize) -> Vec<(usize, usize)> {
    (a..=b)
        .filter_map(|i| {
            let c = lines[i].find(".dual_seen(")?;
            paren_close(lines, i, c + ".dual_seen".len()).map(|j| (i, j))
        })
        .collect()
}

/// A window: its lines and its `dual_seen` statement's lines.
struct Win {
    lo: usize,
    hi: usize,
    dual: (usize, usize),
}

/// The `k`-th window of question `q` in `host` (see WINDOWS).
fn window(text: &str, host: &str, q: &str, k: usize, pre: &str) -> Result<Win, String> {
    let lines: Vec<&str> = text.lines().collect();
    let (_, a, b) = fn_regions(text)
        .into_iter()
        .find(|(n, ..)| n == host)
        .ok_or_else(|| format!("no fn `{host}`"))?;
    let tag = format!("DualQ::{q}");
    let d = (a..=b)
        .filter(|i| !tok_finds(lines[*i], &tag).is_empty())
        .nth(k)
        .ok_or_else(|| format!("no `{tag}` line #{k} in `{host}`"))?;
    let dual = dual_spans(&lines, a, b)
        .into_iter()
        .find(|(s, e)| *s <= d && d <= *e)
        .ok_or_else(|| format!("the `{tag}` line #{k} is in no `dual_seen` statement"))?;
    let (mut lo, mut hi) = dual;
    for f in pre.split(' ') {
        let call = format!("{f}(");
        let near = (a..=b)
            .filter(|i| *i < dual.0 || *i > dual.1)
            .flat_map(|i| tok_finds(lines[i], &call).into_iter().map(move |c| (i, c)))
            .min_by_key(|(i, _)| i.abs_diff(d))
            .ok_or_else(|| format!("no call `{call}..)` in `{host}`"))?;
        let end = paren_close(&lines, near.0, near.1 + f.len())
            .ok_or_else(|| format!("the call `{call}..)` does not close"))?;
        lo = lo.min(near.0);
        hi = hi.max(end);
    }
    Ok(Win { lo, hi, dual })
}

/// The lines of `[lo, hi]` but those of any `dual_seen` statement, joined.
fn text_without_duals(lines: &[&str], lo: usize, hi: usize) -> String {
    let duals = dual_spans(lines, lo, hi);
    (lo..=hi)
        .filter(|i| !duals.iter().any(|(s, e)| s <= i && i <= e))
        .map(|i| lines[i])
        .collect::<Vec<_>>()
        .join("\n")
}

/// The EXTENT rows of a question set, for a message (`all`: every row).
fn extent_of(qs: &str) -> String {
    let rows: Vec<String> = EXTENT
        .iter()
        .filter(|(q, ..)| qs == "all" || qs.split(' ').any(|x| x == *q))
        .map(|(q, c, _, f, r, k)| format!("{q} {c} {f} `{r}` {k}"))
        .collect();
    if rows.is_empty() {
        "none (P01-P18 only)".to_string()
    } else {
        rows.join(", ")
    }
}

/// Step 1 of every re-check: what to read, on a working tree or a committed one.
const READ_STEP: &str =
    "\n   1. read the fn or window the first line names, as it stands now, against the COLUMNS \
     doc (its history on a committed tree: `git log -p -- crates/<file>`) — what it now reads or \
     hands on ;";

/// Step N: the record must HOLD what the PRE question reads.
fn hold_step(n: u32) -> String {
    format!(
        "\n   {n}. the record question at that call row holds P01-P18 and only the H / M / X columns \
         its constructor takes: `of_function` / `of_task` (asked by `flat_exact_routine` or \
         `guard_root`) the whole routine header — formal names, types, dims and defaults (H01, H02, \
         H03 but the direction), top-level declaration names, initializers, types and dims (H04, H05, \
         H06), enums / typedefs with their names, base ranges, labels, label values, struct members \
         and alias types (H07), the routine name (H08) ; `flat_exact_rtn` (asked over `of` of the \
         body, P01-P18) the routine's NAMES only — formal \
         names (H01), top-level declaration names (H04), typedef and enum-label names (H07's names), \
         the function's name (H08) — and no formal default, formal type / dim / direction, top-level \
         initializer or top-level type / dim (H02, H03, H05, H06): a question that reads one of those \
         needs `of_function` / `of_task` ; `flat_exact_bodies` over `process_bodies` the declaration \
         rows of the module's process bodies, generate arms included (M01, M02 ; no use is read) ; \
         `of_block_parts` the block's sibling declarations with their initializers, types and dims \
         (X01) ; `of` / `guard_stmts` / `declares_stmts_k01` P01-P18 alone. If the PRE question now \
         reads a column the record at that call row does not hold, the record must be made to hold \
         it (its constructor takes that part) — \
         an EXTENT row alone does not make it so — and then the EXTENT row is added (question, column, \
         file, fn, the read's text, class) ; for an initializer (WITNESS) also an ASK `none` row naming a \
         cell under crates/cli/tests/bind_dual/ that puts a capture there, and an ASK `some` row for its \
         control cell without it (the lane must pass with both) ; a read gone: drop or move its \
         EXTENT row ;"
    )
}

/// The re-check every asker message states before any replacement row: from this repo alone, in the
/// terms of this file's COLUMNS doc.
fn remedy(what: &str, qs: &str) -> String {
    format!(
        "\n  WHAT CHANGED (asker side): {what}.\
         \n  RE-CHECK, from this repo alone (columns and classes: the COLUMNS doc at the head of \
         crates/cli/tests/bind_dual.rs), for each question of [{qs}] at its call rows (CALL_ROWS):\
         {READ_STEP}{}\
         \n   3. B04Redeclares (the DECL): stmt_redeclares must count K01 and none of K09-K13 — a kind it \
         now counts or no longer counts moves its EXTENT row (HELD / OUT) and its ASK `decl` row ;\
         \n   4. a PRE call that now goes through another fn reading `&self`, a routine or a module value: \
         pin that fn whole (ASKER_SRC) and do 2 for it ; a call row in a fn that asks nothing itself: a \
         WINDOWS row (its PRE fn and the value both read) ;\
         \n  EXTENT rows of these questions now: {} ;\
         \n  ONLY THEN replace the pinned row with the measured one",
        hold_step(2),
        extent_of(qs)
    )
}

/// The re-check a record-side message states (RECORD_SRC): the record must still be built over what
/// the asker side reads.
fn remedy_record(what: &str, qs: &str, mirrors: &str) -> String {
    format!(
        "\n  WHAT CHANGED (record side): {what}.\
         \n  RE-CHECK, from this repo alone (columns and classes: the COLUMNS doc at the head of \
         crates/cli/tests/bind_dual.rs), for the questions [{qs}] at their call rows (CALL_ROWS):\
         {READ_STEP}\
         \n   2. the record must still be built over all the asker side reads — here: {mirrors}. A part \
         it no longer hands on, or another body or routine it now picks, lets the record answer Some \
         where the asker reads more (a wrong Some, not one more None): change the asker side with it, or \
         not at all ;{}\
         \n  EXTENT rows of these questions now: {} ;\
         \n  ONLY THEN replace the pinned row with the measured one",
        hold_step(3),
        extent_of(qs)
    )
}

fn asker_checks(src: &BTreeMap<String, String>) -> Vec<String> {
    let mut msgs = Vec::new();
    let got = call_rows(src);
    let pinned: BTreeMap<(String, String, String), u32> = CALL_ROWS
        .iter()
        .map(|(q, f, e, n)| ((q.to_string(), f.to_string(), e.to_string()), *n))
        .collect();
    for (key, n) in &got {
        if pinned.get(key) != Some(n) {
            let what = format!(
                "a shadow call row of {} in `{}` ({}) appeared or moved: {n} `DualQ::` line(s) measured, \
                 {:?} pinned",
                key.0,
                key.2,
                key.1,
                pinned.get(key)
            );
            msgs.push(format!(
                "CALL_ROW NEW {} {} {} measured {n} pinned {:?}{}: (\"{}\", \"{}\", \"{}\", {n}),",
                key.0,
                key.1,
                key.2,
                pinned.get(key),
                remedy(&what, &key.0),
                key.0,
                key.1,
                key.2
            ));
        }
    }
    for key in pinned.keys() {
        if !got.contains_key(key) {
            let what = format!(
                "the shadow call row of {} in `{}` ({}) is gone",
                key.0, key.2, key.1
            );
            msgs.push(format!(
                "CALL_ROW GONE {} {} {} pinned, not found{}: remove its CALL_ROWS row",
                key.0,
                key.1,
                key.2,
                remedy(&what, &key.0)
            ));
        }
    }
    for (f, name, qs, d) in ASKER_SRC {
        let m = src.get(*f).and_then(|t| fn_digest(t, name));
        if m.as_deref() != Some(*d) {
            let m = m.unwrap_or_else(|| "NO_FN".to_string());
            let what = format!(
                "the text of `{name}` ({f}), an asker of [{qs}] read whole for its `&self` / routine / \
                 module reads or its kind set"
            );
            msgs.push(format!(
                "ASKER_SRC {f} {name} (asker of {qs}) pinned {d} measured {m}{}:\n    (\"{f}\", \"{name}\", \"{qs}\", \"{m}\"),",
                remedy(&what, qs)
            ));
        }
    }
    for (f, name, qs, mirrors, d) in RECORD_SRC {
        let m = src.get(*f).and_then(|t| fn_digest(t, name));
        if m.as_deref() != Some(*d) {
            let m = m.unwrap_or_else(|| "NO_FN".to_string());
            let what = format!(
                "the text of `{name}` ({f}), a record-side input of [{qs}] computed outside lexscope"
            );
            msgs.push(format!(
                "RECORD_SRC {f} {name} (record side of {qs}) pinned {d} measured {m}{}:\n    (\"{f}\", \"{name}\", \"{qs}\", \"{mirrors}\", \"{m}\"),",
                remedy_record(&what, qs, mirrors)
            ));
        }
    }
    let mut nth: BTreeMap<(&str, &str, &str), usize> = BTreeMap::new();
    for (q, f, host, pre, value, d) in WINDOWS {
        let k = nth.entry((q, f, host)).or_default();
        let kk = *k;
        *k += 1;
        let text = src.get(*f).map_or("", String::as_str);
        let w = match window(text, host, q, kk, pre) {
            Ok(w) => w,
            Err(e) => {
                let what =
                    format!("the window #{kk} of {q} in `{host}` ({f}) cannot be found: {e}");
                msgs.push(format!(
                    "WINDOW {q} {f} {host} #{kk} not found{}: fix the WINDOWS row",
                    remedy(&what, q)
                ));
                continue;
            }
        };
        let lines: Vec<&str> = text.lines().collect();
        let m = lines_digest(lines[w.lo..=w.hi].iter().copied());
        if m != *d {
            let what = format!(
                "the PRE call ({pre}) or the `dual_seen` statement of {q}'s call row #{kk} in `{host}` \
                 ({f}, lines {}-{}): the value passed, the PRE fn called, or the shadow's closure",
                w.lo + 1,
                w.hi + 1
            );
            msgs.push(format!(
                "WINDOW {q} {f} {host} #{kk} pinned {d} measured {m}{}:\n    (\"{q}\", \"{f}\", \"{host}\", \"{pre}\", \"{value}\", \"{m}\"),",
                remedy(&what, q)
            ));
        }
        let shadow = lines[w.dual.0..=w.dual.1].join("\n");
        let shadow = shadow.split_once("|_|").map_or("", |(_, c)| c);
        let pre_text = text_without_duals(&lines, w.lo, w.hi);
        for v in value.split(' ') {
            let (in_pre, in_shadow) = (
                !tok_finds(&pre_text, v).is_empty(),
                !tok_finds(shadow, v).is_empty(),
            );
            if !(in_pre && in_shadow) {
                let what = format!(
                    "the value `{v}` is not named by both the PRE call ({pre}) and the shadow's closure \
                     at {q}'s call row #{kk} in `{host}` ({f}): PRE {in_pre}, shadow {in_shadow} — the \
                     shadow must read the PRE call's value"
                );
                msgs.push(format!(
                    "VALUE {q} {f} {host} #{kk} `{v}` pre={in_pre} shadow={in_shadow}{}: make both read \
                     one value, then the WINDOWS row",
                    remedy(&what, q)
                ));
            }
        }
    }
    for ((q, f, e), n) in &got {
        let whole = ASKER_SRC.iter().any(|(af, an, ..)| af == f && an == e);
        let nw = WINDOWS
            .iter()
            .filter(|(wq, wf, wh, ..)| wq == q && wf == f && wh == e)
            .count();
        if !whole && nw != *n as usize {
            let what = format!(
                "`{e}` ({f}) encloses {n} call row(s) of {q} and is neither pinned whole (ASKER_SRC) \
                 nor windowed for each (WINDOWS: {nw})"
            );
            msgs.push(format!(
                "CALL_ROW UNCOVERED {q} {f} {e}{}: an ASKER_SRC row (an asker) or a WINDOWS row \
                 per call row (a host)",
                remedy(&what, q)
            ));
        }
    }
    msgs
}

/// EXTENT against the source tree and ASK (see EXTENT's doc).
fn extent_checks(
    src: &BTreeMap<String, String>,
    extent: &[(&str, &str, &str, &str, &str, &str)],
    ask: &[(&str, &str, &str, &str)],
) -> Vec<String> {
    let mut msgs = Vec::new();
    for (q, col, f, func, read, class) in extent {
        let text = src.get(*f).map_or("", String::as_str);
        let lines: Vec<&str> = text.lines().collect();
        let whole = ASKER_SRC
            .iter()
            .any(|(af, an, qs, _)| af == f && an == func && qs.split(' ').any(|x| x == *q));
        let mut nth = 0;
        let mut body = Vec::new();
        if whole {
            for (n, a, b) in fn_regions(text) {
                if n == *func {
                    body.push(text_without_duals(&lines, a, b));
                }
            }
        } else {
            for (wq, wf, wh, pre, ..) in WINDOWS {
                if wq == q && wf == f && wh == func {
                    if let Ok(w) = window(text, wh, wq, nth, pre) {
                        body.push(text_without_duals(&lines, w.lo, w.hi));
                    }
                    nth += 1;
                }
            }
        }
        let body = body.join("\n");
        let row = format!("EXTENT {q} {col} {func} `{read}` {class}");
        if !whole && nth == 0 {
            let what = format!(
                "the EXTENT row {q} {col} names `{func}` ({f}), which is not pinned as an asker of {q} \
                 (no ASKER_SRC row naming {q}, no WINDOWS row of {q})"
            );
            msgs.push(format!(
                "{row}: no pinned asker{}: the EXTENT row",
                remedy(&what, q)
            ));
            continue;
        }
        let found = !tok_finds(&body, read).is_empty();
        let what = match *class {
            "WITNESS" | "HELD" | "SPELL" | "ATTR" | "UNREACHED" if !found => format!(
                "`{func}` ({f}) no longer holds the read `{read}` the EXTENT row {q} {col} names"
            ),
            "OUT" if found => format!(
                "`{func}` ({f}) now reads `{read}`, the field that carries {col}, which the EXTENT row \
                 {q} {col} says the DECL's set excludes"
            ),
            "WITNESS" | "HELD" | "SPELL" | "ATTR" | "UNREACHED" | "OUT" => String::new(),
            other => format!("the EXTENT row {q} {col} has an unknown class {other}"),
        };
        if !what.is_empty() {
            msgs.push(format!("{row}{}: the EXTENT row", remedy(&what, q)));
        }
        if *class == "WITNESS"
            && !ask
                .iter()
                .any(|(aq, ac, _, w)| aq == q && ac == col && *w == "none")
        {
            let what = format!("the WITNESS row {q} {col} has no ASK `none` row");
            msgs.push(format!(
                "{row}: no `none` witness{}: the ASK rows",
                remedy(&what, q)
            ));
        }
    }
    msgs
}

/// (question, file, enclosing fn) -> lines: every `DualQ::Bnn` of elaborate's src but its definition.
fn call_rows(src: &BTreeMap<String, String>) -> BTreeMap<(String, String, String), u32> {
    let mut m = BTreeMap::new();
    for (f, text) in src {
        if !f.starts_with("elaborate/src/") || f == "elaborate/src/escatom.rs" {
            continue;
        }
        let regs = fn_regions(text);
        for (k, l) in text.lines().enumerate() {
            let mut rest = l;
            while let Some(i) = rest.find("DualQ::B") {
                let tail = &rest[i + "DualQ::".len()..];
                let end = tail
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(tail.len());
                let encl = regs
                    .iter()
                    .filter(|(_, a, b)| *a <= k && k <= *b)
                    .max_by_key(|(_, a, _)| *a)
                    .map_or("?", |(n, ..)| n.as_str());
                *m.entry((tail[..end].to_string(), f.clone(), encl.to_string()))
                    .or_default() += 1;
                rest = &tail[end..];
            }
        }
    }
    m
}

#[test]
fn bind_dual_askers() {
    let src = asker_sources();
    let mut msgs = asker_checks(&src);
    msgs.extend(extent_checks(&src, EXTENT, ASK));
    println!("{}", msgs.join("\n"));
    assert!(msgs.is_empty(), "{}", msgs.join("\n"));
}

/// `src` with `text` inserted after the header line of the first fn `func` of `f`.
fn plant_line(
    src: &BTreeMap<String, String>,
    f: &str,
    func: &str,
    text: &str,
) -> BTreeMap<String, String> {
    let mut s = src.clone();
    let t = s.get_mut(f).expect("file");
    let (_, a, _) = fn_regions(t)
        .into_iter()
        .find(|(n, ..)| n == func)
        .expect("fn");
    let mut ls: Vec<String> = t.lines().map(str::to_string).collect();
    ls.insert(a + 1, text.to_string());
    *t = ls.join("\n");
    s
}

/// `src` with the first `from` inside the first fn `func` of `f` replaced by `to`.
fn plant_replace(
    src: &BTreeMap<String, String>,
    f: &str,
    func: &str,
    from: &str,
    to: &str,
) -> BTreeMap<String, String> {
    let mut s = src.clone();
    let t = s.get_mut(f).expect("file");
    let (_, a, b) = fn_regions(t)
        .into_iter()
        .find(|(n, ..)| n == func)
        .expect("fn");
    let mut ls: Vec<String> = t.lines().map(str::to_string).collect();
    let i = (a..=b).find(|i| ls[*i].contains(from)).expect("text in fn");
    ls[i] = ls[i].replacen(from, to, 1);
    *t = ls.join("\n");
    s
}

/// The asker checks' planted controls: text-side mutations of an in-memory copy of the sources (no
/// file is written, no hook in elaborate, no env var) ; each must make its check fail.
#[test]
fn bind_dual_askers_controls() {
    let src = asker_sources();
    assert!(
        asker_checks(&src).is_empty() && extent_checks(&src, EXTENT, ASK).is_empty(),
        "the asker checks must pass before their controls"
    );
    let fired = |msgs: &[String], p: &str| msgs.iter().any(|m| m.starts_with(p));
    let mut silent = Vec::new();
    // ASKER_SRC: one line added inside a pinned whole fn (the DECL's asker).
    let proofs = "elaborate/src/block_local/proofs.rs";
    let s = plant_line(&src, proofs, "stmt_redeclares", "    // planted");
    if !fired(
        &asker_checks(&s),
        &format!("ASKER_SRC {proofs} stmt_redeclares "),
    ) {
        silent.push("ASKER_SRC");
    }
    // WINDOW + VALUE: a host's PRE call reads another value than the shadow.
    let s = plant_replace(
        &src,
        "elaborate/src/ports.rs",
        "elaborate_virtual_iface",
        "collect_vif_bindings(&p.body,",
        "collect_vif_bindings(&other.body,",
    );
    let m = asker_checks(&s);
    if !fired(
        &m,
        "WINDOW B19Vif elaborate/src/ports.rs elaborate_virtual_iface #0 pinned",
    ) {
        silent.push("WINDOW");
    }
    if !fired(
        &m,
        "VALUE B19Vif elaborate/src/ports.rs elaborate_virtual_iface #0 `p.body`",
    ) {
        silent.push("VALUE");
    }
    // CALL_ROW: a new asker (one more shadow line in a host's window) — not pinned, not windowed.
    let mut s = src.clone();
    let t = s
        .get_mut("elaborate/src/inline_fn.rs")
        .expect("inline_fn.rs");
    *t = t.replacen(
        "crate::DualQ::B08RetSel,",
        "crate::DualQ::B08RetSel, crate::DualQ::B99Planted,",
        1,
    );
    let m = asker_checks(&s);
    if !fired(&m, "CALL_ROW NEW B99Planted ") {
        silent.push("CALL_ROW new");
    }
    if !fired(
        &m,
        "CALL_ROW UNCOVERED B99Planted elaborate/src/inline_fn.rs reduce_function_body",
    ) {
        silent.push("CALL_ROW not covered");
    }
    // CALL_ROW: a removed asker.
    let mut s = src.clone();
    let t = s.get_mut("elaborate/src/ports.rs").expect("ports.rs");
    *t = t.replacen("crate::DualQ::B19Vif", "crate::DualQ::Removed", 1);
    if !fired(
        &asker_checks(&s),
        "CALL_ROW GONE B19Vif elaborate/src/ports.rs elaborate_virtual_iface ",
    ) {
        silent.push("CALL_ROW removed");
    }
    // RECORD_SRC: the record-side input of B17Module drops the generate arms (one line replaced
    // inside its nested `walk`: the Generate arm's body), and one of hdl-ast's walk fns changes (one
    // line added).
    let bodies = "elaborate/src/block_local_class.rs";
    let s = plant_replace(
        &src,
        bodies,
        "process_bodies",
        "ast::ModuleItem::Generate(g) => gen(&g.items, v),",
        "ast::ModuleItem::Generate(_) => {}",
    );
    if !fired(
        &asker_checks(&s),
        &format!("RECORD_SRC {bodies} process_bodies "),
    ) {
        silent.push("RECORD_SRC process_bodies");
    }
    let s = plant_line(
        &src,
        "hdl-ast/src/walk.rs",
        "data_type_parts",
        "    // planted",
    );
    if !fired(
        &asker_checks(&s),
        "RECORD_SRC hdl-ast/src/walk.rs data_type_parts ",
    ) {
        silent.push("RECORD_SRC data_type_parts");
    }
    // EXTENT: a read the row names is gone from its fn.
    let s = plant_replace(
        &src,
        "elaborate/src/pkg_scoped_frames.rs",
        "return_var_read_before_write",
        "f.name.name",
        "f.planted",
    );
    if !fired(&extent_checks(&s, EXTENT, ASK), "EXTENT B01RetVar H08 ") {
        silent.push("EXTENT read gone");
    }
    // EXTENT: the DECL's asker reads the field of a kind its row says it excludes.
    let s = plant_line(&src, proofs, "stmt_redeclares", "    let _ = st.label;");
    if !fired(&extent_checks(&s, EXTENT, ASK), "EXTENT B04Redeclares K09 ") {
        silent.push("EXTENT OUT read");
    }
    // EXTENT: a WITNESS row without its ASK `none` row.
    let ask: Vec<_> = ASK
        .iter()
        .copied()
        .filter(|(q, c, _, w)| !(*q == "B06InoutCopy" && *c == "H05" && *w == "none"))
        .collect();
    if !fired(
        &extent_checks(&src, EXTENT, &ask),
        "EXTENT B06InoutCopy H05 ",
    ) {
        silent.push("EXTENT no witness");
    }
    // EXTENT: a row naming a fn that is not an asker of its question.
    let ext: Vec<_> = EXTENT
        .iter()
        .copied()
        .map(|r| {
            if (r.0, r.1) == ("B11FrameSet", "H03") {
                (
                    r.0,
                    r.1,
                    "elaborate/src/inline_fn.rs",
                    "func_r2_inlinable",
                    r.4,
                    r.5,
                )
            } else {
                r
            }
        })
        .collect();
    if !extent_checks(&src, &ext, ASK)
        .iter()
        .any(|m| m.starts_with("EXTENT B11FrameSet H03 ") && m.contains(": no pinned asker"))
    {
        silent.push("EXTENT not an asker");
    }
    assert!(silent.is_empty(), "{}", silent.join("\n"));
}
