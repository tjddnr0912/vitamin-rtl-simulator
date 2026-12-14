//! Q-SHAPE S1A: the value-shape record (`value_shape.rs`) answers each exit with
//! today's value, and building a record evaluates nothing.
//!
//! Every expected value is a LITERAL written from the language rule, never a
//! comparison with a delegate or with the moved body (both are the same code, so
//! such a test could not fail). Sources: IEEE 1800-2017 §11.8.1 (an operator
//! with a real operand is real-valued; a comparison yields a 1-bit integral
//! value), §11.6.1 / Table 11-21 (self-determined widths: a concatenation is the
//! sum of its operands' widths, a comparison is 1 bit), §11.4.12 (concatenation
//! operands are unsigned as a whole), §6.12 (`real` is 64-bit signed); the same
//! shapes are pinned end to end by the cli real / width suites. No external tool
//! is the oracle here: the fixtures are IR built by hand, which no simulator
//! reads.
//!
//! The fixtures are built on a bare `Elaborator::new` (as `post_lowering_append_*`
//! in `tests/mod.rs` does), with nets and constants appended directly, so each
//! expression id is known.
//!
//! A tag here is only the argument every exit takes (no exit reads it). The
//! realness tests name a production read's tag (`Q002`, `Q010`): S2A deleted
//! the realness compat tags; the width tests still name the width compat tags.
use super::*;
use sim_ir::pretag::PreTag;

fn net(kind: ir::NetKind, width: u32, signed: bool) -> ir::NetVar {
    let words = (width as usize).div_ceil(64).max(1);
    ir::NetVar {
        kind,
        width,
        msb: width.saturating_sub(1),
        lsb: 0,
        signed,
        array_len: 0,
        dir: ir::PortDir::Internal,
        init: ir::BitPacked {
            val: vec![0; words],
            unk: vec![0; words],
        },
    }
}

/// Append `n` as a net and return a whole-net read of it.
fn signal(el: &mut Elaborator<'_>, n: ir::NetVar) -> u32 {
    let id = el.nets.len() as u32;
    el.nets.push(n);
    el.push_expr(ir::Expr::Signal {
        net: id,
        word: None,
    })
}

fn binary(el: &mut Elaborator<'_>, op: ir::BinOp, lhs: u32, rhs: u32) -> u32 {
    el.push_expr(ir::Expr::Binary { op, lhs, rhs })
}

// ── realness exit: `value_shape(e).real.pre(tag)` ──────────────────────────────

#[test]
fn real_exit_answers_the_operand_domain() {
    let sink = CollectSink::default();
    let mut el = Elaborator::new(&sink);
    assert!(
        el.exprs.is_empty(),
        "the fixture's ids assume an empty arena"
    );
    let r = el.real_const_expr("1.5"); // a real literal
    let i = signal(&mut el, net(ir::NetKind::Integer, 32, true)); // `integer`
    let rn = signal(&mut el, net(ir::NetKind::Real, 64, true)); // `real`
    let add = binary(&mut el, ir::BinOp::Add, i, r); // integer + real
    let lt = binary(&mut el, ir::BinOp::Lt, rn, i); // real < integer
    let tag = PreTag::Q002;
    assert!(el.value_shape(r).real.pre(tag));
    assert!(!el.value_shape(i).real.pre(tag));
    assert!(el.value_shape(rn).real.pre(tag));
    assert!(el.value_shape(add).real.pre(tag));
    assert!(!el.value_shape(lt).real.pre(tag));
}

// ── width exit: `value_shape(e).bits.pre(tag)` ─────────────────────────────────

#[test]
fn bits_exit_answers_the_self_determined_width() {
    let sink = CollectSink::default();
    let mut el = Elaborator::new(&sink);
    let wide = signal(&mut el, net(ir::NetKind::Logic, 100, false)); // logic [99:0]
    let byte = el.const_u32_expr(5, 8); // 8'd5
    let cat = el.push_expr(ir::Expr::Concat {
        parts: vec![wide, byte],
    }); // {wide, 8'd5}
    let lt = binary(&mut el, ir::BinOp::Lt, wide, byte);
    let s = signal(&mut el, net(ir::NetKind::String, 0, false)); // `string`
    let tag = PreTag::CompatIrBitsOf;
    assert_eq!(el.value_shape(wide).bits.pre(tag), Some(100));
    assert_eq!(el.value_shape(byte).bits.pre(tag), Some(8));
    assert_eq!(el.value_shape(cat).bits.pre(tag), Some(108));
    assert_eq!(el.value_shape(lt).bits.pre(tag), Some(1));
    // a string's length is dynamic: no width here
    assert_eq!(el.value_shape(s).bits.pre(tag), None);
}

// ── cast-operand realness exit: `cast_shape(operand, e).real.pre(tag)` ─────────

#[test]
fn cast_real_exit_answers_the_operand_domain() {
    let sink = CollectSink::default();
    let mut el = Elaborator::new(&sink);
    let r = el.real_const_expr("2.5");
    let i = signal(&mut el, net(ir::NetKind::Integer, 32, true));
    let tag = PreTag::Q010;
    // `int'(2.5)`: the operand is real
    assert!(el.cast_shape(&dec("2"), r).real.pre(tag));
    // `int'(x)` with `integer x`: the operand is integral and calls nothing
    assert!(!el.cast_shape(&id_expr("x"), i).real.pre(tag));
}

// ── canonical exit: `canon_answer(e).pre(tag)` ──────────────────────────────────

#[test]
fn canonical_exit_answers_width_and_signedness() {
    let sink = CollectSink::default();
    let mut el = Elaborator::new(&sink);
    let byte = el.const_u32_expr(5, 8); // 8'd5: unsigned
    let s16 = signal(&mut el, net(ir::NetKind::Reg, 16, true)); // reg signed [15:0]
    let cat = el.push_expr(ir::Expr::Concat {
        parts: vec![byte, s16],
    });
    let r = el.real_const_expr("1.5");
    let tag = PreTag::CompatCanonicalSelfWidth;
    let sw = |width, signed| Some(sim_ir::selfwidth::SelfWidth { width, signed });
    assert_eq!(el.canon_answer(byte).pre(tag), sw(8, false));
    assert_eq!(el.canon_answer(s16).pre(tag), sw(16, true));
    assert_eq!(el.canon_answer(cat).pre(tag), sw(24, false));
    assert_eq!(el.canon_answer(r).pre(tag), sw(64, true));
}

// ── trusted exit: `canon_answer(e).trusted_pre(tag)` ───────────────────────────

#[test]
fn trusted_exit_answers_only_an_agreed_width() {
    let sink = CollectSink::default();
    let mut el = Elaborator::new(&sink);
    let wide = signal(&mut el, net(ir::NetKind::Logic, 100, false));
    let byte = el.const_u32_expr(5, 8);
    let cat = el.push_expr(ir::Expr::Concat {
        parts: vec![wide, byte],
    });
    let s = signal(&mut el, net(ir::NetKind::String, 0, false));
    let tag = PreTag::CompatTrustedSelfWidth;
    assert_eq!(el.canon_answer(wide).trusted_pre(tag), Some(100));
    assert_eq!(el.canon_answer(cat).trusted_pre(tag), Some(108));
    assert_eq!(el.canon_answer(s).trusted_pre(tag), None);
}

// ── laziness (NB-11): a record holds inputs, never an answer ────────────────────

/// `canonical_self_width` steps a memo (`selfw_scan`, `selfw_cache`,
/// `selfw_seen_gen`); a record that answered when it was BUILT would step it
/// early, or twice. So: building and dropping records leaves the memo exactly
/// where it was, and one exit steps it once, to the values this fixture fixes.
#[test]
fn building_a_record_evaluates_nothing() {
    let sink = CollectSink::default();
    let mut el = Elaborator::new(&sink);
    assert!(
        el.exprs.is_empty(),
        "the fixture's ids assume an empty arena"
    );
    let a = el.const_u32_expr(3, 4); // id 0
    let b = signal(&mut el, net(ir::NetKind::Logic, 12, false)); // id 1
    let c = binary(&mut el, ir::BinOp::Add, a, b); // id 2
    assert_eq!((a, b, c), (0, 1, 2));
    let memo = |el: &Elaborator<'_>| (el.selfw_scan, el.selfw_cache.len(), el.selfw_seen_gen);
    assert_eq!(
        memo(&el),
        (0, 0, 0),
        "a fresh elaborator has stepped nothing"
    );

    // build and drop one record of each kind, answering none
    let _ = el.value_shape(c);
    let _ = el.cast_shape(&id_expr("x"), c);
    let _ = el.canon_answer(c);
    assert_eq!(
        memo(&el),
        (0, 0, 0),
        "building a record must not evaluate it"
    );

    // one canonical exit: the clean-prefix path scans 0..=2 and caches 3 entries
    let got = el.canon_answer(c).pre(PreTag::CompatCanonicalSelfWidth);
    assert_eq!(
        got,
        Some(sim_ir::selfwidth::SelfWidth {
            width: 12,
            signed: false
        })
    );
    assert_eq!(memo(&el), (3, 3, 0));

    // a record built after that still evaluates nothing
    let _ = el.canon_answer(a);
    assert_eq!(memo(&el), (3, 3, 0));
}
