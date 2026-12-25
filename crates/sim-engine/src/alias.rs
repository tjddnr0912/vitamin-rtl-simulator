//! The RENAME set: continuous drivers that MOVE bits instead of computing them.
//!
//! `assign n = m;` between two whole nets of the same width is not a
//! computation — it is a second name for `m`. `n` has no state of its own, so
//! there is no instant at which it holds a value `m` never held, and in
//! particular no instant at which it is still `z`/`x` because a driver "has not
//! run yet". The same is true one slice at a time: `assign n[1] = a;
//! assign n[0] = b;` gives `n` no state either, and a bus assembled that way is
//! how every vector port in a fabric design is wired.
//!
//! vita builds `n` as an ordinary net and drives it from the t0 structural
//! settle, which runs BEFORE the declaration initializers (`arm_t0` /
//! `arm_processes_after_seed`). So the settle reads the source while it is still
//! at its declared default, and the run loop's first delta then moves `n` again
//! once the initializer has landed — **a transition the source never made**.
//! Measured against iverilog 13:
//!
//! ```text
//! module sub (input wire p, output wire o);
//!   reg r; always @* r = p; assign o = r;
//! endmodule
//! reg  pr = 1'b0;             sub u1 (.p(pr), .o(o1));   // ivl x  vita 0  ← the defect
//! wire pw; assign pw = 1'b0;  sub u2 (.p(pw), .o(o2));   // ivl 0  vita 0  ← must keep firing
//! ```
//!
//! The second row is why "suppress the port bind's dirt" is the WRONG fix: a
//! constant driver really does move its net off `z` at time zero, and both tools
//! wake the level waiter for it (`run.rs` carries the measurement — 49 of 270
//! generated cont-assign designs diverged when that dirt was dropped wholesale).
//! The separating property is not "is it a port bind" but **did the SOURCE
//! move**.
//!
//! So a copy net is repaired after static initialization, and its time-zero event
//! is then SUPPRESSED if no source of it moved. A driver that COMPUTES — an
//! operator, a concatenation, a replication, a width change, a runtime index — is
//! not a copy; its output has an initial state of its own and the settle's first
//! evaluation is a real transition out of it.
//!
//! ⚠️⚠️ **Suppression only, and TRANSITIVE.** Both halves were found by adversarial
//! review, one per round, and they pull in opposite directions.
//!
//! The first version wrote `dirty[n] := OR over its sources`, which reads as the
//! same rule and is not: in vita `n` and `m` are two nets with their OWN storage
//! defaults (a driven `wire` starts `z`, a `logic`/`reg` starts `x`), where
//! iverilog collapses them into one net with one default. So a source can move
//! while the destination provably never does, and the OR arm then invented an
//! event on a net that holds `x` for the whole run:
//!
//! ```text
//! wire [1:0] m; assign m = {1'b1, 1'bx};
//! module sub (input logic p); always @(p) $display("sub woke"); endmodule
//! sub u (.p(m[0]));            // iverilog silent · the OR arm woke the child
//! ```
//!
//! Sixteen of fifty-six generated cells regressed on that. But plain suppression
//! — asking only the IMMEDIATE sources' dirt — is wrong in the other direction,
//! because a copy can stay put for a reason that has nothing to do with its
//! source: its own default already equals the copied value.
//!
//! ```text
//! wire [1:0] vv; assign vv = 2'b1z;   // vv MOVES, zz -> 1z
//! wire  s; assign s = vv[0];          // z default already matches: s never moves
//! logic d; assign d = s;              // x default does not: d moves x -> z
//! always @(d) …                       // iverilog fires · plain suppression did not
//! ```
//!
//! So `moved` is carried along the chain: a copy forwards its sources' movement
//! whether or not it moved itself, and only a net with NOTHING moving behind it is
//! suppressed. ⚠️ Its `x` twin (`2'b1x`, so `d` never moves either) is the control
//! that stops this from becoming the OR arm again — iverilog is silent there, and
//! so is vita. Both spellings are pinned in
//! `cli/tests/copy_net_no_t0_transition.rs`.
//!
//! The settle's own record still decides whether `n` moved; this pass only decides
//! whether it was allowed to.
//!
//! ⚠️ That boundary is where iverilog stops being self-consistent: it collapses
//! `assign w = pr & 1'b1;` (its elaborator folds the identity away) but not
//! `assign w = pr | 1'b0;`, two spellings of the same function of the same
//! variable, and it reports a t0 event for one and not the other. vita takes the
//! half that is a tautology rather than the half that is an elaborator artifact,
//! so those folded-identity spellings stay as they are — see ROADMAP §2.

use sim_ir::SimIr;
use std::collections::BTreeMap;

/// A net whose every continuous driver moves bits: `cas` are those drivers (in
/// declaration order) and `srcs` the distinct nets they read.
pub(crate) struct CopyNet {
    pub dst: u32,
    pub cas: Vec<usize>,
    pub srcs: Vec<u32>,
}

/// A `LvalChunk`/`Select` width or offset edge, folded. Both are ExprIds in the
/// frozen IR (`Select.width` is a const-expr edge such as `Add(Sub(msb,lsb),1)`),
/// so this is the same fold `eval_select` and `write_chunk` run.
fn const_of(ir: &SimIr, eid: u32) -> Option<u32> {
    crate::width::const_u32_of_expr(ir, eid)
}

/// `net → (its constant value at the net's own width, that width, its declared
/// sign)` — see [`const_driven_nets`]. Empty for every design without an
/// unpacked array, which is what keeps the fold's cost where its answers are.
type NetConsts = BTreeMap<u32, (u128, u32, bool)>;

/// The nets whose VALUE is decided before the run starts: a `wire` driven by
/// exactly ONE undelayed, whole-net continuous assign whose rhs folds.
///
/// `assign k = 2'd1; assign c = m[k];` reads the word both oracles read
/// (`a5`) — the index is a constant, so `c` is a second name for `m[1]` exactly
/// as the literal spelling is, and vita alone kept the settle's stale value
/// (§2 🆕 I ⓒ). The property that separates it is "one constant continuous
/// driver", NOT "the index is a wire": a `buf`-driven net is the §7.3 `z`→`x`
/// coercion and COMPUTES (`oracle_split_rulings.rs` pins that ruling), and its
/// desugared `~~in` rhs declines here for the same reason any operator does.
///
/// Every OTHER producer of a value disqualifies the net, because the driver's
/// rhs is then only part of the account:
///
/// * a procedural write (`initial k = …`) — the value changes mid-run;
/// * a `force` / `release` — measured, and load-bearing in both directions: with
///   `force k = 0` all three tools read `m[0]` through this very copy, so the
///   alias must keep EVALUATING the index at the read (it does — the fold gates
///   admission only). The net is excluded anyway, so the forced design keeps
///   byte-identically the behaviour it has today;
/// * a second continuous driver of any shape, including a partial-slice one
///   (`assign k[0] = …`) and a gate on one bit.
///
/// TRANSITIVE, by fixpoint: `assign k2 = 2'd1; assign k = k2;` is the same read
/// spelled through one more name, and both oracles read it through. Splitting
/// the two spellings would be the "one read, two answers" hazard `copy_alias`
/// already warns about for the flat/word bases.
///
/// NOT closed by this: a PROCEDURALLY assigned index, a delayed constant driver,
/// a gate-driven one and a `buf` bit — all four are the wider "a computed
/// continuous driver settles one delta after a same-time procedural read" class
/// (`assign c = r + 8'd0;` with no array at all reproduces it), which is
/// ROADMAP §2 🆕 I ⓐ and is held deliberately: the store-side forward that would
/// close it re-ordered every settle consumer (picorv32 / UDP / keccak).
fn const_driven_nets(ir: &SimIr) -> NetConsts {
    let mut out: NetConsts = BTreeMap::new();
    if !ir.nets.iter().any(|n| n.array_len > 1) {
        return out;
    }
    // The producer census: every statement kind that can put a value on a net.
    let mut blocked: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for st in &ir.stmts {
        let lv = match st {
            sim_ir::Stmt::BlockingAssign { lhs, .. }
            | sim_ir::Stmt::NonblockingAssign { lhs, .. }
            | sim_ir::Stmt::Force { lhs, .. }
            | sim_ir::Stmt::Release { lhs } => lhs,
            _ => continue,
        };
        blocked.extend(lv.chunks.iter().map(|c| c.net));
    }
    // net → `Some(rhs)` while its ONLY driver is one admissible whole-net assign;
    // `None` as soon as a second driver of any shape touches it. An all-`z`
    // whole-net constant beside it is not a second driver — `z` is the identity
    // of every resolution kind, which is the same account [`null_driver`] gives
    // `copy_nets`, and the two must agree or one spelling of the read renames
    // while the other does not.
    let mut cand: BTreeMap<u32, Option<u32>> = BTreeMap::new();
    for ca in &ir.cont_assigns {
        if null_driver(ir, ca) {
            continue;
        }
        let whole = ca.delay.is_none()
            && ca.lhs.chunks.len() == 1
            && ca.lhs.chunks[0].word.is_none()
            && ca.lhs.chunks[0].offset.is_none()
            && ca.lhs.chunks[0].width.is_none();
        for c in &ca.lhs.chunks {
            cand.entry(c.net)
                .and_modify(|e| *e = None)
                .or_insert(whole.then_some(ca.rhs));
        }
    }
    cand.retain(|net, rhs| {
        if rhs.is_none() || blocked.contains(net) {
            return false;
        }
        let nv = &ir.nets[*net as usize];
        matches!(nv.kind, sim_ir::NetKind::Wire)
            && nv.array_len <= 1
            && nv.width > 0
            && nv.width <= 64
    });
    // Fixpoint, so a chain of names folds whichever order the nets are numbered
    // in. Each round adds at least one net or stops, and the SOURCES a round
    // resolves are what the next round's readers need — so the direction is
    // alternated: a chain declared source-first settles in one ascending round
    // and one declared reader-first in one descending round. (Both orders occur;
    // measured, a 3,000-link reverse chain cost 0.4 s of re-walking without the
    // alternation. An arbitrarily shuffled chain still costs a round per link,
    // which is the honest bound on this shape.)
    let mut pending: Vec<(u32, u32)> = cand
        .iter()
        .filter_map(|(&net, rhs)| rhs.map(|r| (net, r)))
        .collect();
    for _ in 0..=pending.len() {
        let mut changed = false;
        for &(net, rhs) in &pending {
            if out.contains_key(&net) {
                continue;
            }
            let Some((pat, w, s)) = word_self(ir, rhs, &out) else {
                continue;
            };
            let nv = &ir.nets[net as usize];
            // The assignment context (`coerce_assign`): the rhs lands at the
            // net's own width, sign-extended only when the SOURCE is signed.
            let m = mask(nv.width);
            let v = if w >= nv.width {
                pat & m
            } else if s && w > 0 && (pat >> (w - 1)) & 1 == 1 {
                (pat | (m & !mask(w))) & m
            } else {
                pat & m
            };
            out.insert(net, (v, nv.width, nv.signed));
            changed = true;
        }
        if !changed {
            break;
        }
        pending.reverse();
    }
    out
}

/// The value of a constant array-WORD index, or `None` when the index is not a
/// constant expression of the shapes the lowering builds for one.
///
/// A word index is not a bare `Const`: `m[-2]` on `m[-2:1]` lowers to
/// `(-2) + 2` (the `lo`-normalised coordinate, `dim_coord`), a narrow unsigned
/// index is sealed as `{1'b0, i}` and a narrow signed one as `{{n{i[msb]}}, i}`
/// (`seal_index_unsigned`), and the index itself may be arithmetic (`2-4`,
/// `4'd14 + 4'd4 - 18`). The width-tree folder (`const_u32_of_expr`) saturates
/// instead of wrapping, so `0xFFFF_FFFE + 2` came out as WIDTH_MAX and the copy
/// was declined — the read stayed stale where both oracles read the word through
/// (§2 🆕 I residue, 13 cells).
///
/// This folds the tree the way the engine evaluates it (IEEE §11.6 / §11.8.1):
/// the arithmetic operators are context-determined — every operand is extended
/// to the widest operand of the whole tree, sign-extended only when EVERY operand
/// is signed — and computed modulo that width; `Concat` / `Replicate` / a bit
/// `Select` / `Const` are self-determined leaves, and so is a net whose value is
/// settled before the run ([`const_driven_nets`] — `assign k = 2'd1;` then
/// `m[k]`). Anything else (`Ternary`, a net with any other producer, a
/// wider-than-64-bit or x/z constant) declines. The fold gates
/// ADMISSION only: the alias carries the index expression itself and the engine
/// evaluates it at the read, so a fold that disagreed with the engine could at
/// most admit an out-of-range copy (whose read is `x` either way, plus a repeated
/// E4002) — never a different word.
fn word_const(ir: &SimIr, eid: u32, nc: &NetConsts) -> Option<u32> {
    let (w, signed) = word_ctx(ir, eid, nc)?;
    if w == 0 || w > 66 {
        return None;
    }
    let v = word_eval(ir, eid, w, signed, nc)?;
    u32::try_from(v).ok()
}

/// A self-determined leaf of a word-index tree: its bit pattern, width and sign.
fn word_leaf(ir: &SimIr, eid: u32, nc: &NetConsts) -> Option<(u128, u32, bool)> {
    match ir.exprs.get(eid as usize)? {
        sim_ir::Expr::Const { val } => {
            let c = ir.consts.get(*val as usize)?;
            if !matches!(c.repr, sim_ir::ConstRepr::Numeric)
                || c.width == 0
                || c.width > 64
                || c.bits.unk.iter().any(|&u| u != 0)
                || c.bits.val.iter().skip(1).any(|&v| v != 0)
            {
                return None;
            }
            let word0 = c.bits.val.first().copied().unwrap_or(0) as u128;
            Some((word0 & mask(c.width), c.width, c.signed))
        }
        sim_ir::Expr::Concat { parts } => {
            let mut pat: u128 = 0;
            let mut w: u32 = 0;
            for &p in parts {
                let (pp, pw, _) = word_self(ir, p, nc)?;
                w = w.checked_add(pw)?;
                if w > 66 {
                    return None;
                }
                pat = (pat << pw) | pp;
            }
            Some((pat, w, false))
        }
        sim_ir::Expr::Replicate { count, value } => {
            let n = const_of(ir, *count)?;
            let (vp, vw, _) = word_self(ir, *value, nc)?;
            let w = vw.checked_mul(n)?;
            if w > 66 {
                return None;
            }
            let mut pat: u128 = 0;
            for _ in 0..n {
                pat = (pat << vw) | vp;
            }
            Some((pat, w, false))
        }
        sim_ir::Expr::Select {
            base,
            offset,
            width,
            kind: sim_ir::SelKind::Bit,
        } => {
            let (bp, bw, _) = word_self(ir, *base, nc)?;
            let off = const_of(ir, *offset)?;
            if const_of(ir, *width)? != 1 || off >= bw {
                return None;
            }
            Some(((bp >> off) & 1, 1, false))
        }
        // A net whose value is settled before the run ([`const_driven_nets`]) is
        // a leaf like a literal of the same width and declared sign — which is
        // what the index SEAL the lowering wrapped around it expects to find
        // (`{1'b0, k}` / `{{n{k[msb]}}, k}` reach here through `word_self`).
        sim_ir::Expr::Signal { net, word: None } => nc.get(net).copied(),
        _ => None,
    }
}

/// A SELF-DETERMINED subtree: an arithmetic tree evaluated in its own context
/// (a concatenation operand, a replicated bit, a select base — §11.6), or a leaf.
fn word_self(ir: &SimIr, eid: u32, nc: &NetConsts) -> Option<(u128, u32, bool)> {
    match ir.exprs.get(eid as usize)? {
        sim_ir::Expr::Binary {
            op: sim_ir::BinOp::Add | sim_ir::BinOp::Sub | sim_ir::BinOp::Mul,
            ..
        }
        | sim_ir::Expr::Unary {
            op: sim_ir::UnOp::Minus,
            ..
        } => {
            let (w, signed) = word_ctx(ir, eid, nc)?;
            if w == 0 || w > 66 {
                return None;
            }
            Some((word_eval(ir, eid, w, signed, nc)?, w, signed))
        }
        _ => word_leaf(ir, eid, nc),
    }
}

/// The context of a word-index tree: the widest operand and whether every
/// operand is signed, through the context-determined operators only.
fn word_ctx(ir: &SimIr, eid: u32, nc: &NetConsts) -> Option<(u32, bool)> {
    match ir.exprs.get(eid as usize)? {
        sim_ir::Expr::Binary {
            op: sim_ir::BinOp::Add | sim_ir::BinOp::Sub | sim_ir::BinOp::Mul,
            lhs,
            rhs,
        } => {
            let (lw, ls) = word_ctx(ir, *lhs, nc)?;
            let (rw, rs) = word_ctx(ir, *rhs, nc)?;
            Some((lw.max(rw), ls && rs))
        }
        sim_ir::Expr::Unary {
            op: sim_ir::UnOp::Minus,
            operand,
        } => word_ctx(ir, *operand, nc),
        _ => {
            let (_, w, s) = word_leaf(ir, eid, nc)?;
            Some((w, s))
        }
    }
}

/// Evaluate a word-index tree at context width `w` (modulo `2^w`).
fn word_eval(ir: &SimIr, eid: u32, w: u32, signed: bool, nc: &NetConsts) -> Option<u128> {
    let m = mask(w);
    match ir.exprs.get(eid as usize)? {
        sim_ir::Expr::Binary { op, lhs, rhs } => {
            let l = word_eval(ir, *lhs, w, signed, nc)?;
            let r = word_eval(ir, *rhs, w, signed, nc)?;
            match op {
                sim_ir::BinOp::Add => Some(l.wrapping_add(r) & m),
                sim_ir::BinOp::Sub => Some(l.wrapping_sub(r) & m),
                sim_ir::BinOp::Mul => Some(l.wrapping_mul(r) & m),
                _ => None,
            }
        }
        sim_ir::Expr::Unary {
            op: sim_ir::UnOp::Minus,
            operand,
        } => Some(word_eval(ir, *operand, w, signed, nc)?.wrapping_neg() & m),
        _ => {
            let (pat, lw, ls) = word_leaf(ir, eid, nc)?;
            if lw > w {
                return None;
            }
            let neg = signed && ls && lw > 0 && (pat >> (lw - 1)) & 1 == 1;
            Some(if neg {
                (pat | (m & !mask(lw))) & m
            } else {
                pat
            })
        }
    }
}

#[inline]
fn mask(w: u32) -> u128 {
    if w >= 128 {
        u128::MAX
    } else {
        (1u128 << w) - 1
    }
}

/// Flat packed storage of one element — asked of the DESTINATION, and of a source
/// that is reached through a `Select` (a slice of a heap handle is not a slice).
/// Heap kinds are string / queue / dynamic and associative arrays / class handles
/// / events.
///
/// ⚠️ A whole-net source is NOT asked, deliberately: `assign w = <real net>;`
/// then rides the repair, and it should — the store's `coerce_assign` makes the
/// destination a pure function of the source with no state of its own, which is
/// the whole predicate. Measured: six real-source cells, POST matches iverilog on
/// all six and PRE matched two. Adding the check here would move four of them
/// AWAY from the oracle.
fn flat(ir: &SimIr, n: u32) -> bool {
    let nv = &ir.nets[n as usize];
    matches!(
        nv.kind,
        sim_ir::NetKind::Wire
            | sim_ir::NetKind::Reg
            | sim_ir::NetKind::Logic
            | sim_ir::NetKind::Integer
    ) && nv.array_len <= 1
}

/// The `(lsb, width)` a constant-offset slice of `net_w` bits covers, or `None`
/// if the offset is not a literal or the slice leaves the net.
///
/// In-range is required for two separate reasons. The stated one: a slice that
/// runs off the end FABRICATES `x` bits rather than moving them. The load-bearing
/// one: the repair pass re-evaluates each admitted driver, and an out-of-range
/// read re-emits its `E4002` on every visit — `native/dirty.rs` records the
/// measurement (picorv32 6 errors → 9). Refusing them keeps the diagnostic stream
/// byte-identical.
fn const_slice(
    ir: &SimIr,
    kind: sim_ir::SelKind,
    offset: Option<u32>,
    width: Option<u32>,
    net_w: u32,
) -> Option<(u32, u32)> {
    let Some(off) = offset else {
        // No offset edge ⇒ the whole net, whatever `kind` nominally says.
        return width.is_none().then_some((0, net_w));
    };
    let w = match width {
        Some(e) => const_of(ir, e)?,
        None => net_w,
    };
    let (lsb, w) = crate::eval::binops::select_lsb_width(kind, const_of(ir, off)? as i64, w);
    (lsb >= 0 && (lsb as u64) + (w as u64) <= net_w as u64).then_some((lsb as u32, w))
}

/// The source this driver's rhs copies, if it copies one: a whole-net read, a
/// constant, in-range slice of one, or a constant, in-range WORD of a flat
/// unpacked array (`assign c = m[1];`, §2 🆕 I ⓒ — both oracles read the word
/// through). `want` is the bit count the lvalue takes, so a widening or
/// truncating driver is refused — padding and truncation are computed, not moved.
/// The second half is the word's index expression when the source is an array
/// word (`None` for a whole net or a slice).
fn copied_source(ir: &SimIr, rhs: u32, want: u32, nc: &NetConsts) -> Option<(u32, Option<u32>)> {
    match ir.exprs.get(rhs as usize)? {
        sim_ir::Expr::Signal { net, word: None } => {
            (want == ir.nets[*net as usize].width).then_some((*net, None))
        }
        sim_ir::Expr::Signal {
            net,
            word: Some(weid),
        } => {
            // An array WORD: the element is flat packed storage like any scalar,
            // but the array net itself is not (`flat` refuses it as a destination
            // and as a slice base). A runtime index computes; an out-of-range
            // constant fabricates `x` (and re-emits its E4002 on every repair).
            let nv = &ir.nets[*net as usize];
            let flat_kind = matches!(
                nv.kind,
                sim_ir::NetKind::Wire
                    | sim_ir::NetKind::Reg
                    | sim_ir::NetKind::Logic
                    | sim_ir::NetKind::Integer
            );
            if !flat_kind || nv.array_len <= 1 || want != nv.width {
                return None;
            }
            let idx = word_const(ir, *weid, nc)?;
            (idx < nv.array_len).then_some((*net, Some(*weid)))
        }
        sim_ir::Expr::Select {
            base,
            offset,
            width,
            kind,
        } => {
            // The base is either a flat net (`assign c = v[7:0]`) or an array WORD
            // (`assign c = m[1][7:0]`, §2 🆕 I ⓒ). The word carries the SAME
            // admission the whole-word arm above applies — flat element kind, a
            // constant in-range index — because the slice is taken of the element,
            // whose storage is flat packed like any scalar's. Without this the
            // select spelling of a word read stays computed while `assign c = m[1]`
            // renames, and a same-delta procedural read of `c` sees the settle's
            // stale value (both oracles read the word).
            let (net, word) = match ir.exprs.get(*base as usize)? {
                sim_ir::Expr::Signal { net, word: None } => {
                    if !flat(ir, *net) {
                        return None;
                    }
                    (*net, None)
                }
                sim_ir::Expr::Signal {
                    net,
                    word: Some(weid),
                } => {
                    let nv = &ir.nets[*net as usize];
                    let flat_kind = matches!(
                        nv.kind,
                        sim_ir::NetKind::Wire
                            | sim_ir::NetKind::Reg
                            | sim_ir::NetKind::Logic
                            | sim_ir::NetKind::Integer
                    );
                    if !flat_kind || nv.array_len <= 1 {
                        return None;
                    }
                    let idx = word_const(ir, *weid, nc)?;
                    if idx >= nv.array_len {
                        return None;
                    }
                    (*net, Some(*weid))
                }
                _ => return None,
            };
            let (_, w) = const_slice(
                ir,
                *kind,
                Some(*offset),
                Some(*width),
                ir.nets[net as usize].width,
            )?;
            (w == want).then_some((net, word))
        }
        _ => None,
    }
}

/// A driver that contributes NOTHING to its net's resolution: no delay, the whole
/// net, and a constant that is `z` in every bit at the net's own width (`assign c
/// = 8'hzz;` beside `assign c = v;`, §2 🆕 I ⓑ). `z` is the identity of every
/// resolution kind (wire / wand / wor), so the net is a copy of its other driver
/// exactly as if this one were not written — both oracles read `v` through it.
/// A narrower constant is NOT one: `4'hz` on an 8-bit net zero-extends and the
/// high half drives 0 (iverilog `X5` against an `a5` source). A partial
/// `8'hzx` computes a conflict. Both stay computed, as they were.
fn null_driver(ir: &SimIr, ca: &sim_ir::ContAssign) -> bool {
    if ca.delay.is_some() || ca.lhs.chunks.len() != 1 {
        return false;
    }
    let c = &ca.lhs.chunks[0];
    if c.word.is_some() || c.offset.is_some() || c.width.is_some() {
        return false;
    }
    let Some(sim_ir::Expr::Const { val }) = ir.exprs.get(ca.rhs as usize) else {
        return false;
    };
    let Some(k) = ir.consts.get(*val as usize) else {
        return false;
    };
    let w = ir.nets[c.net as usize].width;
    if k.width != w || w == 0 || !matches!(k.repr, sim_ir::ConstRepr::Numeric) {
        return false;
    }
    (0..w as usize).all(|b| {
        let (wi, bi) = (b / 64, b % 64);
        let v = (k.bits.val.get(wi).copied().unwrap_or(0) >> bi) & 1;
        let u = (k.bits.unk.get(wi).copied().unwrap_or(0) >> bi) & 1;
        v == 1 && u == 1
    })
}

/// Every copy net in `ir`, in DEPENDENCY ORDER — a copy net whose source is
/// itself a copy net comes after it, so one forward pass both propagates values
/// and mirrors event status along a chain.
///
/// A driver is admitted only when it is a bit move, which needs all of:
///
/// * no delay — `assign #d n = m;` has its own inertial register, iverilog-pinned
///   to hold `x` over `[0, d)`;
/// * a single-chunk lvalue on this net with no array word, and either the whole
///   net or a CONSTANT-offset slice;
/// * an rhs that is a whole-net read or a constant-offset slice of one, of
///   exactly the width the lvalue takes;
/// * flat packed storage on both sides.
///
/// The net must have at least one driver, ALL of them must be admitted, and it
/// must not be a multi-driver group (≥2 whole-net drivers is a resolution, and
/// vita's `E3001` already refuses overlapping partial ones, so the surviving
/// multi-driver copy nets are disjoint slices of one bus). A whole-net all-`z`
/// constant driver ([`null_driver`]) is not counted on either side: it is neither
/// a move nor a computation, and a net with one move beside it is still a copy.
///
/// A cycle has no source to order from, so its own members are dropped. A copy
/// net READING a cycle member is kept — whatever value the settle's fixpoint left
/// there, the copy of it made no independent transition.
///
/// ⚠️ That last sentence is a property of the code, not a hope, and it was not
/// until review: the back-edge arm marked the WHOLE stack, so a reader was
/// dropped whenever its own walk happened to be in flight when the cycle was
/// found — which made coverage depend on net-id order. Two independent lenses
/// found it by swapping two `wire` declarations and watching the same cell go
/// from fixed to not fixed. Only the members from the back-edge target upwards
/// are the cycle.
/// T0 X-DROP predicate, shared by `arm_processes` and `arm_t0`: does the net's
/// settled value hold a definite (0/1) bit in ANY element?
///
/// An unpacked array is ONE net with `array_len` element words, and
/// `read_net(net, None)` answers element 0 alone — a review cell with
/// `assign a[1] = 4'd5;` and `a[0]` undriven lost the whole array's time-0 wake
/// that way (`always @* q = a[1];` never ran, both oracles ran it once). So the
/// question is asked of every element and the wake is kept if any one answers.
/// A handle net (`array_len` 0) cannot be on the settle's list; `max(1)` keeps
/// the scalar reading for it anyway.
pub(crate) fn settled_has_definite_bit<N: crate::eval::NetReader + ?Sized>(
    nets: &N,
    ir: &SimIr,
    net: u32,
) -> bool {
    let elems = ir.nets.get(net as usize).map_or(1, |n| n.array_len.max(1));
    (0..elems).any(|w| nets.read_net(net, Some(w)).any_definite())
}

pub(crate) fn copy_nets(ir: &SimIr) -> Vec<CopyNet> {
    copy_nets_landed(ir, &[])
}

/// ENG-1b (E1-b-t0): the source of a same-kind REAL move, if `ca` is one — a whole
/// `NetKind::Real` scalar destination (no word, offset or width) driven by a whole
/// `Real` scalar net other than itself, or by a constant, in-range word of a `Real`
/// array (`assign c = ra[1];`, the `@(ra[1])` holder, a `real` port). Such a driver
/// moves bits like an integral copy, so it is a copy net for the time-0 rule: its
/// destination takes its source's time-0 status (IEEE 1800-2017 §6.8 — an
/// initializer is no event; iverilog prints no `t=0` line for `real ra[2] =
/// '{0.0, 0.5}; always @(ra[1])`, where the holder's `+0.0` start read as a move to
/// `0.5`).
///
/// A SEPARATE arm, deliberately not a widening of [`flat`] or [`copied_source`]:
/// `flat()` also feeds `sign_extending_copies` (no real-root check: `real -> wider
/// int` would join the read alias unconverted) and `copied_source`'s whole-net arm
/// checks width only (`real c = logic [63:0] lv` would become a copy of an integral
/// root). Both kinds must be `Real` here, so a conversion copy (`real <- int`,
/// `int <- real`) is never admitted; those keep their own time-0 split (queued). The
/// read alias is untouched: `copy_alias` meets a `Real` root and skips it, so only
/// the two time-0 consumers (repair and suppression) see the arm.
fn real_move(ir: &SimIr, ca: &sim_ir::ContAssign, nc: &NetConsts) -> Option<u32> {
    let [c] = ca.lhs.chunks.as_slice() else {
        return None;
    };
    if c.word.is_some() || c.offset.is_some() || c.width.is_some() {
        return None;
    }
    let dv = ir.nets.get(c.net as usize)?;
    if dv.kind != sim_ir::NetKind::Real || dv.array_len > 1 {
        return None;
    }
    match ir.exprs.get(ca.rhs as usize)? {
        sim_ir::Expr::Signal { net, word: None } => {
            let sv = ir.nets.get(*net as usize)?;
            (sv.kind == sim_ir::NetKind::Real && sv.array_len <= 1 && *net != c.net).then_some(*net)
        }
        sim_ir::Expr::Signal {
            net,
            word: Some(weid),
        } => {
            let sv = ir.nets.get(*net as usize)?;
            if sv.kind != sim_ir::NetKind::Real || sv.array_len <= 1 {
                return None;
            }
            let idx = word_const(ir, *weid, nc)?;
            (idx < sv.array_len).then_some(*net)
        }
        _ => None,
    }
}

/// `copy_nets` for the TIME-0 phase: a delayed driver whose time-0 write
/// landed inside the settle (`landed`, indexed by cont-assign — see
/// `Scheduler::delayed_landed_in_settle`) is a bit move there like an undelayed one,
/// so `assign #0 w = r;` gets the copy repair and the event suppression its
/// undelayed twin gets (`reg r = 0;` gave it `L 0` and `N 0` where the twin
/// prints nothing, both oracles silent on the edge). Only the two t0 callers
/// pass a set; the read alias (`copy_alias`) never admits a delayed driver,
/// because past time 0 that driver's write is an Inactive-region event.
pub(crate) fn copy_nets_landed(ir: &SimIr, landed: &[bool]) -> Vec<CopyNet> {
    if ir.cont_assigns.is_empty() {
        return Vec::new();
    }
    // Built ONCE here: the word fold below asks it per driver, and it is the same
    // answer for every one of them.
    let nc = const_driven_nets(ir);
    let nulls: std::collections::BTreeSet<usize> = ir
        .cont_assigns
        .iter()
        .enumerate()
        .filter(|(_, ca)| null_driver(ir, ca))
        .map(|(ci, _)| ci)
        .collect();
    // A multi-driver group whose members are one real driver plus null ones is
    // not a resolution of anything.
    let md: BTreeMap<u32, Vec<usize>> = crate::sched::multi_driver_groups(ir)
        .into_iter()
        .filter(|(_, cis)| cis.iter().filter(|ci| !nulls.contains(ci)).count() >= 2)
        .collect();
    // net → (its move drivers, the distinct nets they read, "every driver that
    // touches this net is a move"). A net touched by one driver that computes is
    // out whatever its other drivers look like.
    let mut by_dst: BTreeMap<u32, (Vec<usize>, Vec<u32>, bool)> = BTreeMap::new();
    for (ci, ca) in ir.cont_assigns.iter().enumerate() {
        if nulls.contains(&ci) {
            continue;
        }
        // `Some(src)` ⇒ this whole driver is one bit move from `src`. Only a
        // single-chunk lvalue can be, so the multi-chunk case falls to the loop
        // below and disqualifies every net it touches.
        let undelayed = ca.delay.is_none() || landed.get(ci).copied().unwrap_or(false);
        let moved = (undelayed && ca.lhs.chunks.len() == 1)
            .then(|| {
                let c = &ca.lhs.chunks[0];
                if c.word.is_some() || !flat(ir, c.net) {
                    return None;
                }
                let (_, took) =
                    const_slice(ir, c.kind, c.offset, c.width, ir.nets[c.net as usize].width)?;
                copied_source(ir, ca.rhs, took, &nc)
                    .map(|(s, _)| s)
                    .filter(|&s| s != c.net)
            })
            .flatten()
            .or_else(|| {
                (undelayed && ca.lhs.chunks.len() == 1)
                    .then(|| real_move(ir, ca, &nc))
                    .flatten()
            });
        match moved {
            Some(src) => {
                let e =
                    by_dst
                        .entry(ca.lhs.chunks[0].net)
                        .or_insert((Vec::new(), Vec::new(), true));
                e.0.push(ci);
                if !e.1.contains(&src) {
                    e.1.push(src);
                }
            }
            None => {
                for c in &ca.lhs.chunks {
                    by_dst
                        .entry(c.net)
                        .or_insert((Vec::new(), Vec::new(), true))
                        .2 = false;
                }
            }
        }
    }
    by_dst.retain(|dst, e| e.2 && !e.0.is_empty() && !md.contains_key(dst));
    if by_dst.is_empty() {
        return Vec::new();
    }
    // DEPENDENCY ORDER, depth-first with an explicit stack. `state`: 1 = on the
    // stack, 2 = placed, 3 = placed but NOT emitted. A back-edge to `s` means the
    // stack from `s` UPWARDS is a cycle; a cycle has no source to order from, so
    // those are placed unemitted and simply keep the behaviour they had before
    // this pass existed. Everything BELOW `s` on the stack merely reads the cycle
    // and is emitted normally when its own walk finishes — marking the whole
    // stack instead made that depend on which net id the walk started from.
    let mut state: BTreeMap<u32, u8> = BTreeMap::new();
    let mut ordered: Vec<CopyNet> = Vec::new();
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for root in by_dst.keys().copied().collect::<Vec<u32>>() {
        if state.contains_key(&root) {
            continue;
        }
        state.insert(root, 1);
        stack.push((root, 0));
        while let Some(top) = stack.len().checked_sub(1) {
            let (net, next) = stack[top];
            if next < by_dst[&net].1.len() {
                let s = by_dst[&net].1[next];
                stack[top].1 = next + 1;
                if by_dst.contains_key(&s) {
                    match state.get(&s).copied() {
                        None => {
                            state.insert(s, 1);
                            stack.push((s, 0));
                        }
                        Some(1) => {
                            // `rposition`, not `position`: with nested cycles the
                            // innermost occurrence of `s` is the one this edge
                            // closes.
                            let at = stack.iter().rposition(|e| e.0 == s).unwrap_or(0);
                            for e in stack[at..].iter() {
                                state.insert(e.0, 3);
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            }
            if state.insert(net, 2) != Some(3) {
                let e = &by_dst[&net];
                ordered.push(CopyNet {
                    dst: net,
                    cas: e.0.clone(),
                    srcs: e.1.clone(),
                });
            }
            stack.pop();
        }
    }
    ordered
}

/// The WIDTH-CHANGING drivers the READ alias admits, as `(dst, src)`: a whole-net
/// continuous assign that SIGN-EXTENDS its source (`logic signed [7:0] v;
/// logic [15:0] c; assign c = v;`).
///
/// These are NOT copy nets. A copy net is a bit MOVE, which is what lets the
/// settle repair one by writing the source's bits into it; an extension computes,
/// and [`copy_nets`] must keep refusing it or the runtime rename set would move
/// eight bits into a sixteen-bit net. The read alias asks a different question —
/// what does a procedural read of `c` after the writer's own `v = 8'hA5;` see —
/// and there both oracles read `ffa5` where vita kept the settle's `xxxx`
/// (§2 🆕 I ⓖ residue, measured in the process body, in a called task or
/// function, in a call's in-bind actual, and through a nested callee).
///
/// ⚠️ ONLY the sign-extending shape, and that boundary is measured, not derived.
/// iverilog builds this driver as an `.extend/s` functor, which propagates on the
/// store, and it reads `ffa5` for every spelling of the read (a direct
/// `$display(c)`, an assignment to a local, two reads, a later re-write). It
/// builds the ZERO-extending one (`logic [7:0] v`) as a `.concat` with a constant
/// and the TRUNCATING one as a select, neither of which propagates there, and it
/// reads the stale value for both — so vita keeps its own stale value for both
/// too, and they stay outside this set. verilator is NOT an oracle for this cell:
/// it answers the SAME read `ffa5` with one read of `c` in the design and `0000`
/// with two (`y = c; $display(c);` — a later read changing what an earlier one
/// returned), so where the two tools split here the ruling is iverilog's.
///
/// A full-range part-select rhs (`assign c = v[7:0]` into 16 bits) is deliberately
/// NOT admitted: a part-select is unsigned, so the driver zero-extends, which is
/// the shape above that stays computed.
fn sign_extending_copies(ir: &SimIr) -> Vec<(u32, u32)> {
    if ir.cont_assigns.is_empty() {
        return Vec::new();
    }
    // Every continuous driver that TOUCHES a net, whatever it does to it: the
    // alias may rename `c` only when this driver is the whole story about `c`.
    // (`copy_nets` says the same thing with `multi_driver_groups` plus its
    // "every driver on this net is a move" flag; here one driver is the whole
    // admission, so the count is the same rule at its own site.)
    let mut drivers: BTreeMap<u32, u32> = BTreeMap::new();
    for ca in &ir.cont_assigns {
        for c in &ca.lhs.chunks {
            *drivers.entry(c.net).or_insert(0) += 1;
        }
    }
    let mut out = Vec::new();
    for ca in &ir.cont_assigns {
        // `assign #d c = v;` has its own inertial register (`copy_nets` refuses a
        // delay for the same reason); a multi-chunk or partial lvalue is not a
        // whole-net copy at all.
        if ca.delay.is_some() || ca.lhs.chunks.len() != 1 {
            continue;
        }
        let c = &ca.lhs.chunks[0];
        if c.word.is_some() || c.offset.is_some() || c.width.is_some() {
            continue;
        }
        if drivers.get(&c.net).copied().unwrap_or(0) != 1 || !flat(ir, c.net) {
            continue;
        }
        let Some(sim_ir::Expr::Signal {
            net: src,
            word: None,
        }) = ir.exprs.get(ca.rhs as usize)
        else {
            continue;
        };
        if *src == c.net || !flat(ir, *src) {
            continue;
        }
        let (sv, dv) = (&ir.nets[*src as usize], &ir.nets[c.net as usize]);
        if !sv.signed || sv.width == 0 || dv.width <= sv.width {
            continue;
        }
        out.push((c.net, *src));
    }
    out
}

/// Does an aliased read need the interpreter? `true` when the COPY differs from
/// the net the alias substitutes in declared width or declared sign.
///
/// The one home of that question. `eval_core`'s `Signal` arm re-stamps both (it
/// resizes the source's value to the copy's width with the SOURCE's sign, then
/// carries it at the copy's); a compiled load — `native_eval::compile` and the
/// tier-3 `wprog` — takes width and sign from the SOURCE's slot and has nowhere
/// to put the re-stamp, so it declines and the expression evaluates on the
/// interpreter. Declining is never a diagnostic and never a different value; the
/// hazard this guards is the opposite one, two lanes answering one read
/// differently (§4.5.442 found exactly that for the sign half).
///
/// Fails CLOSED: an out-of-range net id declines.
pub(crate) fn alias_read_needs_restamp(ir: &SimIr, copy: u32, root: u32) -> bool {
    match (ir.nets.get(copy as usize), ir.nets.get(root as usize)) {
        (Some(c), Some(r)) => c.signed != r.signed || c.width != r.width,
        _ => true,
    }
}

/// A copy net that is a second NAME for its source: one driver, the whole net on
/// both sides (or one whole array word). See [`whole_copy`].
struct WholeCopy {
    ci: usize,
    src: u32,
    word: Option<u32>,
}

/// Is `cn` a rename of a whole net (or of one constant array word), and of which?
/// The one test behind [`copy_alias`] (what a read of the copy reads) and
/// [`ArmCopies`] (how far the copy has moved when a wait on it begins).
fn whole_copy(ir: &SimIr, cn: &CopyNet) -> Option<WholeCopy> {
    let [ci] = cn.cas.as_slice() else {
        return None;
    };
    let [src] = cn.srcs.as_slice() else {
        return None;
    };
    let ca = &ir.cont_assigns[*ci];
    let [c] = ca.lhs.chunks.as_slice() else {
        return None;
    };
    if c.word.is_some() || c.offset.is_some() || c.width.is_some() {
        return None;
    }
    let word: Option<u32> = match ir.exprs.get(ca.rhs as usize) {
        Some(sim_ir::Expr::Signal { word, .. }) => *word,
        // A full-range part-select of the (flat, non-array) source is the whole
        // net: `copied_source` already admitted it to the rename set on width;
        // the alias asks that the slice start at bit 0 and cover every bit.
        Some(sim_ir::Expr::Select {
            base,
            offset,
            width,
            kind,
        }) => {
            // The two base shapes `copied_source` admits: a flat net (the
            // alias is the whole net, word `None`) and an array WORD
            // (`assign c = m[1][7:0]`), whose alias carries the SAME word
            // expression the plain `assign c = m[1]` spelling would.
            //
            // ⚠️ The lockstep that matters is FLAT vs WORD, not this function
            // against `copied_source`. Those two ask different questions and are
            // deliberately not equal: `copied_source` decides membership in
            // `copy_nets` (is this driver a pure bit MOVE — a same-width slice
            // at any offset is one), this decides RENAMING (is the destination a
            // second NAME for the source — only the whole element is). A
            // narrower `assign c = v[15:8]` into an 8-bit `c` has sat on that
            // boundary since the flat arm existed, and the word arm inherits it
            // for the same reason (measured: `m[1][15:8]` into 8 bits is
            // PRE == POST == iverilog). What must not diverge is the two BASE
            // shapes: whatever the flat spelling does with a given
            // (offset, width), the word spelling must do too, or one read has
            // two answers depending on how it is written.
            let (b, word) = match ir.exprs.get(*base as usize) {
                Some(sim_ir::Expr::Signal { net: b, word: None }) if flat(ir, *b) => (*b, None),
                Some(sim_ir::Expr::Signal {
                    net: b,
                    word: Some(weid),
                }) if ir.nets[*b as usize].array_len > 1 => (*b, Some(*weid)),
                _ => return None,
            };
            if b != *src {
                return None;
            }
            // The slice must start at bit 0 and cover every bit OF THE ELEMENT
            // (`nets[b].width` is the element width for an array net), which is
            // what makes it the word under another spelling. A partial slice
            // stays computed — an oracle split.
            let nw = ir.nets[b as usize].width;
            match const_slice(ir, *kind, Some(*offset), Some(*width), nw) {
                Some((0, w)) if w == nw => word,
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(WholeCopy {
        ci: *ci,
        src: *src,
        word,
    })
}

/// For every net that is a second name for another ([`whole_copy`]): the assign that
/// moves it and the net it follows. A wait that begins on such a net asks how far the
/// SOURCE has moved (`Scheduler::catch_up_copy` and its tier-3 twin), because the
/// copy itself moves only in the settle after the batch.
///
/// Wider than [`copy_alias`] on purpose: a 2-state copy and a forced one are members.
/// The assign is evaluated through the ordinary write funnel, which coerces the one
/// and leaves the other pinned, where a renamed READ would do neither.
pub(crate) struct ArmCopies {
    /// net → `(assign, source)`; `u32::MAX` = not a copy. Empty without any copy.
    via: Vec<(u32, u32)>,
}

impl ArmCopies {
    pub(crate) fn build(ir: &SimIr, copies: &[CopyNet]) -> ArmCopies {
        let mut via = Vec::new();
        for cn in copies {
            if let Some(w) = whole_copy(ir, cn) {
                if via.is_empty() {
                    via = vec![(u32::MAX, u32::MAX); ir.nets.len()];
                }
                via[cn.dst as usize] = (w.ci as u32, w.src);
            }
        }
        ArmCopies { via }
    }

    #[inline]
    fn step(&self, net: u32) -> Option<(u32, u32)> {
        self.via
            .get(net as usize)
            .copied()
            .filter(|v| v.0 != u32::MAX)
    }

    /// The net at the head of `net`'s chain of copies (`net` itself when it is none).
    pub(crate) fn root(&self, net: u32) -> u32 {
        let mut n = net;
        while let Some((_, src)) = self.step(n) {
            n = src;
        }
        n
    }

    /// The assigns that carry `net`'s root to it, root first, if any of them is
    /// `dirty` (its source moved and it has not run since); empty otherwise, which
    /// is nearly every wait and allocates nothing. No cycle: [`copy_nets`] drops
    /// the members of one.
    #[inline]
    pub(crate) fn behind(&self, net: u32, dirty: impl Fn(usize) -> bool) -> Vec<u32> {
        let Some(first) = self.step(net) else {
            return Vec::new();
        };
        let mut at = Some(first);
        while let Some((ci, src)) = at {
            if dirty(ci as usize) {
                return self.chain(first);
            }
            at = self.step(src);
        }
        Vec::new()
    }

    #[cold]
    fn chain(&self, first: (u32, u32)) -> Vec<u32> {
        let mut out = Vec::new();
        let mut at = Some(first);
        while let Some((ci, src)) = at {
            out.push(ci);
            at = self.step(src);
        }
        out.reverse();
        out
    }
}

/// `net → the net it is a WHOLE-NET copy of` (its root source), identity elsewhere —
/// the runtime half of the rename set (ROADMAP §2 row 33) — and, beside it, `net →
/// the index expression of the array WORD it copies` (`u32::MAX` = a whole net),
/// for a copy of a constant word (`assign c = m[1];`, §2 🆕 I ⓒ). A chain through
/// such a copy carries the word down (`d = c` reads `m[1]` too).
///
/// Only the strictest members of [`copy_nets`] qualify: ONE driver, ONE source, both
/// sides the whole net, and an rhs that is a bare read (of a net or of a constant
/// word of an array). A chain resolves to its root (`copy_nets` is in dependency
/// order, so `alias[src]` is final when `dst` asks).
/// Excluded, deliberately: a 2-state destination (the settle's write coerces x/z
/// to 0 and a read-through would not) and any net that is ever a `force` /
/// `release` target (a forced destination holds a value its source never held).
///
/// §4.5.441 (§2 🆕 I ⓖ): a destination whose declared SIGN differs from its
/// source's IS a member. The read substitutes the NET, and a read carries the
/// net's declared sign into its extension — `wire signed [7:0] c; assign c = v;`
/// with an unsigned `v` then `r = c;` (32-bit) is 4294967295 in both oracles —
/// so the interpreter re-stamps the COPY's declared sign on the aliased read
/// (`eval_core`), and the compiled paths (the VM and tier-3 `wprog`), which take
/// the sign from the SLOT, decline such a read and fall back to it. Until this
/// slice the mismatch was excluded (a backend split found by review, the value
/// stale on all three); both oracles read it through with the copy's sign.
/// Width is required equal by `copied_source`; a FULL-range part-select of the
/// source (`assign c = v[7:0]`) is that whole net under another spelling and is
/// admitted too (both oracles `a5`); a partial slice stays computed (oracle
/// split: iverilog `x`, verilator the slice).
///
/// §2 🆕 I ⓒ residue: the same is true of an array WORD — `assign c = m[1][7:0]`
/// is `assign c = m[1]` under another spelling, and its alias carries the same
/// word index. The two arms of the select (here and in `copied_source`) must be
/// opened together: this one supplies `alias_word`, that one supplies membership
/// in `copy_nets`, and a net in one without the other is a value/event split.
///
/// §2 🆕 I ⓖ (this slice): a SIGN-EXTENDING driver `logic signed [7:0] v;
/// logic [15:0] c; assign c = v;` joins the READ alias through
/// [`sign_extending_copies`] — it is not a bit move, so it is not in
/// [`copy_nets`] and the runtime rename set is untouched; only a procedural read
/// that follows the writer's own write of `v` is redirected.
pub(crate) fn copy_alias(
    ir: &SimIr,
    two_state: &[bool],
    copies: &[CopyNet],
) -> (Vec<u32>, Vec<u32>) {
    let mut alias: Vec<u32> = (0..ir.nets.len() as u32).collect();
    let mut alias_word: Vec<u32> = vec![u32::MAX; ir.nets.len()];
    let forced: std::collections::BTreeSet<u32> = ir
        .stmts
        .iter()
        .filter_map(|st| match st {
            sim_ir::Stmt::Force { lhs, .. } | sim_ir::Stmt::Release { lhs } => Some(lhs),
            _ => None,
        })
        .flat_map(|lv| lv.chunks.iter().map(|c| c.net))
        .collect();
    // BEFORE the `copy_nets` loop, and that order is the rule, not a preference:
    // a same-width copy OF a sign-extending copy (`assign c = v; assign d = c;`)
    // chains through `alias[src]` below, and the collapse `d → v` is exact only
    // because `d` and `c` have the SAME width — so the extension `v → d` is the
    // one `c` already performed. Run this arm after, and `d` would name `c`,
    // whose net the writer never writes, and the tail would stay stale (both
    // oracles read it through).
    for (dst, src) in sign_extending_copies(ir) {
        if two_state.get(dst as usize).copied().unwrap_or(false) || forced.contains(&dst) {
            continue;
        }
        alias[dst as usize] = src;
    }
    for cn in copies {
        let Some(WholeCopy { src, word, .. }) = whole_copy(ir, cn) else {
            continue;
        };
        if two_state.get(cn.dst as usize).copied().unwrap_or(false) || forced.contains(&cn.dst) {
            continue;
        }
        let root = alias[src as usize];
        // A REAL root is not a second name for an integral copy: the store
        // converts (`coerce_assign`'s round arm), so a read redirected to the
        // root would hand back the IEEE-754 word. Measured: `real rv = 300.0;
        // wire [63:0] cw = rv;` with a later `rv = -2.5;` in the design read
        // `cw` as `4072c00000000000` where both oracles read `12c` (the
        // width-changing `[31:0]` twin, not a copy, was right; without the
        // procedural write the repair lane answered and it was right too). The
        // copy stays in `copy_nets` and rides the repair, as its doc says.
        if matches!(ir.nets[root as usize].kind, sim_ir::NetKind::Real) {
            continue;
        }
        alias[cn.dst as usize] = root;
        // An array word's index is validated by `copied_source` (constant, in
        // range); an array net is never itself a copy, so the chain's word is
        // either this driver's or the source's.
        alias_word[cn.dst as usize] = match word {
            Some(weid) => weid,
            None => alias_word[src as usize],
        };
    }
    (alias, alias_word)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(kind: sim_ir::NetKind, width: u32) -> sim_ir::NetVar {
        sim_ir::NetVar {
            kind,
            width,
            msb: width - 1,
            lsb: 0,
            signed: false,
            array_len: 1,
            dir: sim_ir::PortDir::Internal,
            init: sim_ir::BitPacked {
                val: vec![0],
                unk: vec![0],
            },
        }
    }

    fn whole(n: u32) -> sim_ir::Lvalue {
        sim_ir::Lvalue {
            chunks: vec![sim_ir::LvalChunk {
                net: n,
                word: None,
                offset: None,
                width: None,
                kind: sim_ir::SelKind::Bit,
            }],
        }
    }

    fn empty_ir() -> SimIr {
        SimIr {
            instances: Vec::new(),
            nets: Vec::new(),
            processes: Vec::new(),
            cont_assigns: Vec::new(),
            funcs: Vec::new(),
            exprs: Vec::new(),
            stmts: Vec::new(),
            blocks: Vec::new(),
            consts: Vec::new(),
        }
    }

    /// nets `0..n` all 1-bit `Wire`; `exprs[i] = Signal(i)` for `i < n`.
    fn ir_with(n: u32, cas: Vec<(u32, u32, Option<u32>)>) -> SimIr {
        let mut ir = empty_ir();
        for _ in 0..n {
            ir.nets.push(net(sim_ir::NetKind::Wire, 1));
        }
        for i in 0..n {
            ir.exprs.push(sim_ir::Expr::Signal { net: i, word: None });
        }
        for (dst, src, delay) in cas {
            ir.cont_assigns.push(sim_ir::ContAssign {
                lhs: whole(dst),
                rhs: src,
                delay,
            });
        }
        ir
    }

    /// A literal `k` as an ExprId — `const_u32_of_expr` folds through the pool,
    /// so a bare `Expr::Const` with no `ConstVal` behind it folds to nothing.
    fn konst(ir: &mut SimIr, k: u64) -> u32 {
        let val = ir.consts.len() as u32;
        ir.consts.push(sim_ir::ConstVal {
            width: 32,
            signed: false,
            repr: sim_ir::ConstRepr::Numeric,
            bits: sim_ir::BitPacked {
                val: vec![k],
                unk: vec![0],
            },
        });
        let e = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Const { val });
        e
    }

    fn shape(r: &[CopyNet]) -> Vec<(u32, Vec<u32>)> {
        r.iter().map(|c| (c.dst, c.srcs.clone())).collect()
    }

    #[test]
    fn chain_is_ordered_source_first() {
        // assign 2 = 1;  assign 1 = 0;   ⇒ net 1 must be repaired before net 2.
        let ir = ir_with(3, vec![(2, 1, None), (1, 0, None)]);
        assert_eq!(shape(&copy_nets(&ir)), vec![(1, vec![0]), (2, vec![1])]);
    }

    /// ⭐ The reader's own net id must not decide whether it is emitted. Both
    /// spellings put a cycle `{1,2}` next to a reader of it; in the first the
    /// reader is walked FIRST (so the back edge is found with the reader on the
    /// stack), in the second it is walked last. Marking the whole stack on a back
    /// edge dropped the reader in the first spelling only — two review lenses
    /// found that by swapping two `wire` declarations in one design.
    #[test]
    fn a_reader_of_a_cycle_is_kept_whichever_end_the_walk_starts_from() {
        // reader is net 0, walked first: 0 -> 1 -> 2 -> 1 (back edge).
        let below = ir_with(3, vec![(0, 1, None), (1, 2, None), (2, 1, None)]);
        assert_eq!(shape(&copy_nets(&below)), vec![(0, vec![1])]);
        // reader is net 2, walked last: 0 -> 1 -> 0 (back edge), then 2.
        let above = ir_with(3, vec![(0, 1, None), (1, 0, None), (2, 0, None)]);
        assert_eq!(shape(&copy_nets(&above)), vec![(2, vec![0])]);
    }

    #[test]
    fn cycle_members_are_dropped_but_a_later_reader_is_kept() {
        // assign 0 = 1; assign 1 = 0; — neither has a source to order from, so
        // neither is emitted. `assign 2 = 0` still is: net 2 copies whatever the
        // settle left on net 0, and copies its event status with it.
        let ir = ir_with(3, vec![(0, 1, None), (1, 0, None), (2, 0, None)]);
        assert_eq!(shape(&copy_nets(&ir)), vec![(2, vec![0])]);
    }

    /// `assign c = m[IDX];` — a constant, in-range word of a flat array is a
    /// copy (§2 🆕 I ⓒ); the alias carries the word's index expression.
    fn ir_word_copy(idx: u64, array_len: u32, c_width: u32) -> (SimIr, u32) {
        let mut ir = empty_ir();
        let mut m = net(sim_ir::NetKind::Reg, 8);
        m.array_len = array_len;
        ir.nets.push(m);
        ir.nets.push(net(sim_ir::NetKind::Wire, c_width));
        let k = konst(&mut ir, idx);
        let rhs = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Signal {
            net: 0,
            word: Some(k),
        });
        ir.cont_assigns.push(sim_ir::ContAssign {
            lhs: whole(1),
            rhs,
            delay: None,
        });
        (ir, k)
    }

    #[test]
    fn a_constant_in_range_array_word_is_a_copy_and_the_alias_names_the_word() {
        let (ir, k) = ir_word_copy(1, 4, 8);
        assert_eq!(shape(&copy_nets(&ir)), vec![(1, vec![0])]);
        let (alias, words) = copy_alias(&ir, &[false, false], &copy_nets(&ir));
        assert_eq!(alias, vec![0, 0]);
        assert_eq!(words, vec![u32::MAX, k]);
    }

    #[test]
    fn an_out_of_range_word_a_widened_word_and_a_scalar_word_are_not_copies() {
        assert!(copy_nets(&ir_word_copy(4, 4, 8).0).is_empty());
        assert!(copy_nets(&ir_word_copy(1, 4, 9).0).is_empty());
        // `word: Some(_)` on a non-array net is a class field / assoc read.
        assert!(copy_nets(&ir_word_copy(0, 1, 8).0).is_empty());
    }

    /// `assign c = v; assign c = <z>;` — an all-`z` whole-net constant driver at
    /// the net's width contributes nothing (§2 🆕 I ⓑ) and the net stays a copy;
    /// a narrower or partial `z` constant computes, as before.
    fn ir_with_z(width: u32, val: u64, unk: u64) -> SimIr {
        let mut ir = ir_with(2, vec![(1, 0, None)]);
        for n in &mut ir.nets {
            n.width = 8;
            n.msb = 7;
        }
        let cv = ir.consts.len() as u32;
        ir.consts.push(sim_ir::ConstVal {
            width,
            signed: false,
            repr: sim_ir::ConstRepr::Numeric,
            bits: sim_ir::BitPacked {
                val: vec![val],
                unk: vec![unk],
            },
        });
        let e = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Const { val: cv });
        ir.cont_assigns.push(sim_ir::ContAssign {
            lhs: whole(1),
            rhs: e,
            delay: None,
        });
        ir
    }

    #[test]
    fn an_all_z_whole_net_constant_driver_is_ignored() {
        let ir = ir_with_z(8, 0xff, 0xff);
        assert_eq!(shape(&copy_nets(&ir)), vec![(1, vec![0])]);
        let (alias, words) = copy_alias(&ir, &[false, false], &copy_nets(&ir));
        assert_eq!(alias, vec![0, 0]);
        assert_eq!(words, vec![u32::MAX, u32::MAX]);
        // narrower (`4'hz` zero-extends), partial (`8'hzx`) and `x` all compute
        assert!(copy_nets(&ir_with_z(4, 0xf, 0xf)).is_empty());
        assert!(copy_nets(&ir_with_z(8, 0xf0, 0xff)).is_empty());
        assert!(copy_nets(&ir_with_z(8, 0x00, 0xff)).is_empty());
    }

    #[test]
    fn delayed_and_multidriven_are_not_copies() {
        assert!(copy_nets(&ir_with(2, vec![(1, 0, Some(7))])).is_empty());
        // two WHOLE-net drivers on net 1 ⇒ a resolution, not a copy.
        assert!(copy_nets(&ir_with(3, vec![(1, 0, None), (1, 2, None)])).is_empty());
    }

    #[test]
    fn width_change_is_not_a_copy() {
        let mut ir = ir_with(2, vec![(1, 0, None)]);
        ir.nets[1].width = 4;
        ir.nets[1].msb = 3;
        assert!(copy_nets(&ir).is_empty());
    }

    #[test]
    fn computed_rhs_is_not_a_copy() {
        let mut ir = ir_with(2, vec![(1, 0, None)]);
        let e = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Unary {
            op: sim_ir::UnOp::BitNot,
            operand: 0,
        });
        ir.cont_assigns[0].rhs = e;
        assert!(copy_nets(&ir).is_empty());
    }

    /// `assign bus[1] = a; assign bus[0] = b;` — the bus has no state either, and
    /// its event status is the OR of both sources'.
    #[test]
    fn disjoint_constant_slices_of_one_bus_are_a_copy() {
        let mut ir = ir_with(2, vec![]);
        let bus = ir.nets.len() as u32;
        ir.nets.push(net(sim_ir::NetKind::Wire, 2));
        let k0 = konst(&mut ir, 0);
        let k1 = konst(&mut ir, 1);
        let w1 = konst(&mut ir, 1);
        for (off, src) in [(k0, 0u32), (k1, 1u32)] {
            ir.cont_assigns.push(sim_ir::ContAssign {
                lhs: sim_ir::Lvalue {
                    chunks: vec![sim_ir::LvalChunk {
                        net: bus,
                        word: None,
                        offset: Some(off),
                        width: Some(w1),
                        kind: sim_ir::SelKind::PartConst,
                    }],
                },
                rhs: src,
                delay: None,
            });
        }
        assert_eq!(shape(&copy_nets(&ir)), vec![(bus, vec![0, 1])]);
    }

    /// A RUNTIME offset selects different bits at different times and leaves the
    /// rest behind — that is state, so it is not a copy.
    #[test]
    fn runtime_offset_slice_is_not_a_copy() {
        let mut ir = ir_with(2, vec![]);
        let bus = ir.nets.len() as u32;
        ir.nets.push(net(sim_ir::NetKind::Wire, 2));
        ir.cont_assigns.push(sim_ir::ContAssign {
            lhs: sim_ir::Lvalue {
                chunks: vec![sim_ir::LvalChunk {
                    net: bus,
                    word: None,
                    offset: Some(1), // exprs[1] = Signal(1), not a literal
                    width: Some(1),
                    kind: sim_ir::SelKind::PartIdxUp,
                }],
            },
            rhs: 0,
            delay: None,
        });
        assert!(copy_nets(&ir).is_empty());
    }

    /// `assign w = v[0];` is a copy; one computed driver anywhere on the net
    /// disqualifies the whole net.
    #[test]
    fn constant_slice_rhs_is_a_copy_until_a_sibling_computes() {
        let mut ir = ir_with(1, vec![]);
        let v = ir.nets.len() as u32;
        ir.nets.push(net(sim_ir::NetKind::Wire, 2));
        let sig_v = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Signal { net: v, word: None });
        let k0 = konst(&mut ir, 0);
        let w1 = konst(&mut ir, 1);
        let sel = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Select {
            base: sig_v,
            offset: k0,
            width: w1,
            kind: sim_ir::SelKind::Bit,
        });
        ir.cont_assigns.push(sim_ir::ContAssign {
            lhs: whole(0),
            rhs: sel,
            delay: None,
        });
        assert_eq!(shape(&copy_nets(&ir)), vec![(0, vec![v])]);

        // …now give net 0 a second, computed driver on a slice of it.
        let not_v = ir.exprs.len() as u32;
        ir.exprs.push(sim_ir::Expr::Unary {
            op: sim_ir::UnOp::BitNot,
            operand: sig_v,
        });
        ir.cont_assigns.push(sim_ir::ContAssign {
            lhs: sim_ir::Lvalue {
                chunks: vec![sim_ir::LvalChunk {
                    net: 0,
                    word: None,
                    offset: Some(k0),
                    width: Some(w1),
                    kind: sim_ir::SelKind::PartConst,
                }],
            },
            rhs: not_v,
            delay: None,
        });
        assert!(copy_nets(&ir).is_empty());
    }

    /// `assign dst = src;` alone: `src` is net 0 (`sw` bits, `ssigned`), `dst` is
    /// net 1 (`dw` bits, unsigned), and `exprs[0]` is the whole-net read of `src`.
    fn ir_widen(sw: u32, ssigned: bool, dw: u32) -> SimIr {
        let mut ir = empty_ir();
        let mut s = net(sim_ir::NetKind::Logic, sw);
        s.signed = ssigned;
        ir.nets.push(s);
        ir.nets.push(net(sim_ir::NetKind::Wire, dw));
        ir.exprs.push(sim_ir::Expr::Signal { net: 0, word: None });
        ir.cont_assigns.push(sim_ir::ContAssign {
            lhs: whole(1),
            rhs: 0,
            delay: None,
        });
        ir
    }

    /// The READ alias admits the sign-EXTENDING driver and nothing else on that
    /// axis — the zero-extending and truncating shapes are oracle splits and keep
    /// the settle's value. ⭐ None of them is a copy net: the runtime rename set
    /// would otherwise move 8 bits into a 16-bit net.
    #[test]
    fn only_a_signed_source_widening_joins_the_read_alias() {
        assert_eq!(sign_extending_copies(&ir_widen(8, true, 16)), vec![(1, 0)]);
        assert!(copy_nets(&ir_widen(8, true, 16)).is_empty());
        for ir in [
            ir_widen(8, false, 16), // zero-extending
            ir_widen(16, true, 8),  // truncating
            ir_widen(8, true, 8),   // same width — `copy_nets`'s own arm
        ] {
            assert!(sign_extending_copies(&ir).is_empty());
        }
        // A second driver: this one is not the whole story about the destination.
        let mut two = ir_widen(8, true, 16);
        two.cont_assigns.push(sim_ir::ContAssign {
            lhs: whole(1),
            rhs: 0,
            delay: None,
        });
        assert!(sign_extending_copies(&two).is_empty());
        // `assign #d c = v;` has its own inertial register.
        let mut dly = ir_widen(8, true, 16);
        dly.cont_assigns[0].delay = Some(0);
        assert!(sign_extending_copies(&dly).is_empty());
    }

    /// The admitted pair reaches the alias table as a WHOLE-net rename (no array
    /// word), and a 2-state destination still declines (the settle's write coerces
    /// x/z to 0 and a read-through would not).
    #[test]
    fn a_sign_extending_copy_lands_in_the_alias_table() {
        let ir = ir_widen(8, true, 16);
        let (alias, word) = copy_alias(&ir, &[false, false], &copy_nets(&ir));
        assert_eq!(alias, vec![0, 0]);
        assert_eq!(word, vec![u32::MAX, u32::MAX]);
        let (alias, _) = copy_alias(&ir, &[false, true], &copy_nets(&ir));
        assert_eq!(alias, vec![0, 1]);
    }

    /// The compiled lanes' decline predicate: both halves of the re-stamp, and
    /// out-of-range fails CLOSED.
    #[test]
    fn a_compiled_alias_read_declines_on_either_half_of_the_restamp() {
        let mut ir = empty_ir();
        ir.nets.push(net(sim_ir::NetKind::Logic, 8)); // 0: 8-bit unsigned
        ir.nets.push(net(sim_ir::NetKind::Wire, 16)); // 1: 16-bit unsigned
        let mut s = net(sim_ir::NetKind::Logic, 8);
        s.signed = true;
        ir.nets.push(s); // 2: 8-bit signed
        assert!(alias_read_needs_restamp(&ir, 1, 0)); // width
        assert!(alias_read_needs_restamp(&ir, 2, 0)); // sign
        assert!(!alias_read_needs_restamp(&ir, 0, 0)); // neither
        assert!(alias_read_needs_restamp(&ir, 9, 0)); // out of range
    }
}
