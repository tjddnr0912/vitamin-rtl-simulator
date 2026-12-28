//! Q-NAMERES S4.4b: the frame record's pins (`Sidecars.frame_dual`, filled in a debug build ; the
//! gate runs debug ; a release test run builds none of them). PROJECTION-COLLIDE by class on named witnesses, FRAME-SPLIT 0 and no mint under
//! no object on every witness, and the class of the two names a class method mints for itself.
//! IEEE 1800-2017: 23.9 (one declaration per identifier per scope), 27.6 (genblk<n>), 27.4 (genvar in
//! a loop header), 14.3 (clocking items), 13.4.1 (a function's return variable is named after it),
//! 8.11 (`this`), 6.10 (implicit nets). Oracles: none (the record is vita's own structure).
#![cfg(debug_assertions)]
use diag::{LogEvent, LogSink};
use elaborate::FrameOut;
use std::collections::{BTreeMap, BTreeSet};

struct Quiet;
impl LogSink for Quiet {
    fn emit(&self, _: LogEvent) {}
}

fn unit_of(src: &str) -> hdl_ast::SourceUnit {
    let (toks, le) = hdl_lexer::lex(src);
    assert!(le.is_empty(), "lex");
    let (su, pe) = hdl_parser::parse(&toks, src);
    assert!(pe.is_empty(), "parse");
    su.expect("unit")
}

fn frame_of(src: &str) -> FrameOut {
    let unit = unit_of(src);
    let (_ir, sc) = elaborate::elaborate_with_timescale(&unit, &Quiet, &BTreeMap::new(), -9);
    sc.frame_dual
}

/// The library compose's shape (cli staged.rs): every CU parsed on its own, their items merged into
/// ONE unit, elaborated once.
fn frame_of_units(srcs: &[&str]) -> FrameOut {
    let mut merged = hdl_ast::SourceUnit {
        items: Vec::new(),
        span: hdl_ast::Span { lo: 0, hi: 0 },
    };
    for s in srcs {
        merged.items.extend(unit_of(s).items);
    }
    let (_ir, sc) = elaborate::elaborate_with_timescale(&merged, &Quiet, &BTreeMap::new(), -9);
    sc.frame_dual
}

/// Column `i` of each pair of the COLLIDE row at `text` (`frame|declid|class|file:line`).
fn col_at(o: &FrameOut, text: &str, i: usize) -> Vec<String> {
    o.collide
        .iter()
        .filter(|c| c.text == text)
        .flat_map(|c| {
            c.pairs
                .iter()
                .map(move |p| p.split('|').nth(i).unwrap_or("").to_string())
        })
        .collect()
}

fn mints(o: &FrameOut, class: &str) -> u64 {
    o.mints
        .iter()
        .find(|(c, _)| c == class)
        .map_or(0, |(_, n)| *n)
}

const GENBLK: &str = include_str!("frame_dual/k1_genblk27_6.sv");
const TWO_FOR_GENVAR: &str = "module t;\n  for (genvar i = 0; i < 2; i++) begin : g\n    wire w = 1'b1;\n  end\n  for (genvar i = 0; i < 2; i++) begin : h\n    wire w = 1'b0;\n  end\n  initial $finish;\nendmodule\n";
const CLK_ALIAS: &str = include_str!("frame_dual/t13_cbalias.sv");
const K02_A: &str = include_str!("frame_dual/k02_a.sv");
const K02_B: &str = include_str!("frame_dual/k02_b.sv");
const DOWHILE: &str = include_str!("frame_dual/dowhile.sv");
/// cli decl_name_collisions_review `a_nested_block_may_shadow_a_subroutine_body_local` (unnamed arm). A
/// block in a loop reads its `x` before it writes it: §5.2 Q-PKGBLKLEAK leaves such a design as it is,
/// where it gives the `x` of any other nested block a net of its own.
const ITASK: &str = "module top;\n  task tk;\n    integer x;\n    repeat (1) begin\n      integer x;\n      if (x == 5) $display(\"no\");\n      x = 3;\n      $display(\"inner x=%0d\", x);\n    end\n  endtask\n  initial tk();\nendmodule\n";
/// D3 (method B's row inline_task.rs:444): a static task with ports called three times, twice from
/// one block ; its output formal is the net `__taskarg_<task>_<port>_<n>` (vita's spelling).
const TASKARG: &str = include_str!("frame_dual/taskarg3.sv");
/// method B's row `sva_clocking.rs` `lower_clocking_blocks`: an unnamed DEFAULT clocking block's
/// item (14.3 ; verilator `q=3`, iverilog has no clocking), keyed under vita's block name
/// `__anon_clk_0`.
const ANON_CLK: &str = include_str!("frame_dual/anon_default_clocking.sv");
const CLASS_RET: &str = "module top;\n  class C;\n    int k;\n    function int get(int a);\n      get = a + k;\n      get = get + 1;\n    endfunction\n  endclass\n  C c;\n  initial begin\n    c = new;\n    c.k = 10;\n    $display(\"get=%0d\", c.get(5));\n  end\nendmodule\n";

/// The unnamed-construct family (premise round 1, C2): an unnamed `if` at a fixed lo, `k` fillers
/// after it, then an unnamed loop and an implicit net, whose occurrence numbers grow with `k`.
fn family(k: usize) -> String {
    let fillers: Vec<String> = (1..=k).map(|i| format!("f{i}")).collect();
    let wires = if k == 0 {
        String::new()
    } else {
        format!("  wire {};\n", fillers.join(", "))
    };
    format!(
        "module top;\n  if (1) begin wire a; end\n{wires}  for (genvar i = 0; i < 1; i++) begin wire b; end\n  assign n = 1'b1;\nendmodule\n"
    )
}

#[test]
fn genblk_27_6_collides_in_one_frame() {
    let o = frame_of(GENBLK);
    assert_eq!(
        col_at(&o, "top.genblk2", 2),
        vec!["Label", "Label"],
        "{:?}",
        o.collide
    );
    let frames: BTreeSet<String> = col_at(&o, "top.genblk2", 0).into_iter().collect();
    assert_eq!(frames.len(), 1, "same frame: {:?}", o.collide);
    let ids: BTreeSet<String> = col_at(&o, "top.genblk2", 1)
        .iter()
        .map(|d| d.split('(').next().unwrap_or("").to_string())
        .collect();
    assert_eq!(
        ids.into_iter().collect::<Vec<_>>(),
        vec!["Construct", "Decl"]
    );
}

#[test]
fn two_header_genvars_collide() {
    let o = frame_of(TWO_FOR_GENVAR);
    assert_eq!(
        col_at(&o, "t.i", 2),
        vec!["ForInit", "ForInit"],
        "{:?}",
        o.collide
    );
}

#[test]
fn clocking_alias_collides_across_frames() {
    let o = frame_of(CLK_ALIAS);
    let mut cl = col_at(&o, "top.cb.sig", 2);
    cl.sort();
    assert_eq!(cl, vec!["Clocking", "Decl"], "{:?}", o.collide);
    let frames: BTreeSet<String> = col_at(&o, "top.cb.sig", 0).into_iter().collect();
    assert_eq!(
        frames.len(),
        2,
        "the clocking item's frame and the child instance's: {:?}",
        o.collide
    );
}

/// MC1a's killer: two sibling blocks each declare `int a` (k02, through the library compose's
/// merge) ; the second joins the first's key in block_local/hoist.rs's coalesce branch.
#[test]
fn k02_compose_collides_through_the_hoist_coalesce() {
    let o = frame_of_units(&[K02_A, K02_B]);
    let cl = col_at(&o, "t.a", 2);
    let sites = col_at(&o, "t.a", 3);
    assert_eq!(cl.len(), 2, "{:?}", o.collide);
    assert!(
        cl.iter()
            .zip(&sites)
            .any(|(c, s)| c == "Coalesce" && s.contains("block_local/hoist.rs")),
        "{:?}",
        o.collide
    );
}

/// MC1b's killer: the do-while desugar clones its body block (same spans) inside an automatic task ;
/// the clone's `int arr[2]` joins the first's frame slot in frames_blocal.rs.
#[test]
fn dowhile_clone_collides_through_the_frame_local_coalesce() {
    let o = frame_of(DOWHILE);
    let rows: Vec<_> = o
        .collide
        .iter()
        .filter(|c| c.text.starts_with("t.$func$tk.") && c.text.ends_with(".arr"))
        .collect();
    assert_eq!(rows.len(), 1, "{:?}", o.collide);
    assert!(
        rows[0]
            .pairs
            .iter()
            .any(|p| p.contains("|Coalesce|") && p.contains("frames_blocal.rs")),
        "{:?}",
        rows[0]
    );
}

/// MC1c's killer: a task-body `integer x` and a nested block's `integer x` of an inlined static task
/// share one flattened key ; the second joins it in inline_task_locals.rs.
#[test]
fn inline_task_shadow_collides_through_the_itask_coalesce() {
    let o = frame_of(ITASK);
    let cl = col_at(&o, "top.$itask$tk$L.x", 2);
    let sites = col_at(&o, "top.$itask$tk$L.x", 3);
    assert_eq!(cl.len(), 2, "{:?}", o.collide);
    assert!(
        cl.iter()
            .zip(&sites)
            .any(|(c, s)| c == "Coalesce" && s.contains("inline_task_locals.rs")),
        "{:?}",
        o.collide
    );
}

/// C1 / N1: a class method's return variable is the method's own (13.4.1: Implicit, by the
/// method's name) and `this` (8.11) is a source-visible name no declaration declares (Text).
#[test]
fn class_method_return_is_implicit_and_this_is_text() {
    let o = frame_of(CLASS_RET);
    assert_eq!(mints(&o, "Implicit"), 1, "{:?}", o.mints);
    assert_eq!(mints(&o, "Text"), 1, "{:?}", o.mints);
}

/// D3: a static task's formal is one declaration per formal per task scope (13.3.2: a static
/// task's storage is per module instance ; one instance here ; inline_task.rs:420's cache, filled
/// at the first call for every port, is keyed by the task only, so PRE shares the net across
/// instances: F-TASKARGINST, filed for main, not S4's), minted under a vita name and recorded as
/// the port's declaration: three calls give one Decl mint for `a` and one for `o` beside r1 r2 r3
/// (5 ; a mint per call would be 9, and split), and no split.
#[test]
fn a_static_task_formal_is_one_declaration_for_every_call() {
    let o = frame_of(TASKARG);
    assert!(o.split.is_empty(), "{:?}", o.split);
    assert_eq!(mints(&o, "Decl"), 5, "{:?}", o.mints);
}

/// An unnamed clocking block's item is the item's declaration (Clocking), one text per item.
#[test]
fn an_unnamed_clocking_item_is_one_clocking_pair() {
    let o = frame_of(ANON_CLK);
    assert!(o.split.is_empty(), "{:?}", o.split);
    assert_eq!(mints(&o, "Clocking"), 1, "{:?}", o.mints);
}

/// C2: an unnamed construct's label has an id space of its own ; no `k` makes it meet an
/// occurrence number (FRAME-SPLIT 0, and no genblk text collides, for every k).
#[test]
fn unnamed_construct_ids_never_meet_occurrence_ids() {
    for k in 0..=48 {
        let o = frame_of(&family(k));
        assert!(o.split.is_empty(), "k={k}: {:?}", o.split);
        assert!(
            !o.collide
                .iter()
                .any(|c| c.text.starts_with("top.genblk") || c.text == "top.n"),
            "k={k}: {:?}",
            o.collide
        );
        assert!(mints(&o, "Label") >= 2, "k={k}: {:?}", o.mints);
    }
}

#[test]
fn no_frame_split_and_no_none_frame_on_the_witnesses() {
    let compose = frame_of_units(&[K02_A, K02_B]);
    let mut all = vec![("compose", compose)];
    for (n, s) in [
        ("genblk", GENBLK),
        ("two_for", TWO_FOR_GENVAR),
        ("clk", CLK_ALIAS),
        ("dowhile", DOWHILE),
        ("itask", ITASK),
        ("class_ret", CLASS_RET),
        ("taskarg", TASKARG),
        ("anon_clk", ANON_CLK),
    ] {
        all.push((n, frame_of(s)));
    }
    for (n, o) in all {
        assert!(o.split.is_empty(), "{n}: {:?}", o.split);
        assert_eq!((o.none_mints, o.none_frames), (0, 0), "{n}");
        assert!(o.pairs > 0, "{n}: the record saw no pair");
    }
}
