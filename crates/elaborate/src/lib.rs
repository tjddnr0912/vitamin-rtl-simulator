//! elaborate — lowers a parsed hdl-ast `SourceUnit` into the frozen `sim-ir`.
//!
//! Pipeline position: preprocess → lex → parse → **ELABORATE** → sim-ir →
//! engine → VCD.
//!
//! ## v1 slice (this PR)
//! INPUT: a `SourceUnit` with ONE top `ModuleDecl`, no hierarchy/instances.
//! OUTPUT: a `SimIr` populated with `nets` (from decls), `consts`/`exprs` (from
//! lowered expressions), `cont_assigns` (lowered), and one self-`Instance` for
//! the top. `processes`/`stmts`/`blocks`/`funcs` stay EMPTY — procedural-block →
//! Process/BasicBlock lowering is the NEXT slice.
//!
//! ## What v1 lowers
//! - net/var declarations (wire/reg/logic/integer + ranges/signed/arrays)
//! - 4-state integer literals (see [`literal`])
//! - continuous `assign` statements (incl. concat-LHS, bit/part selects)
//!
//! ## Deferred (NOT v1 — error path + slot noted at each site)
//! - parameter override / module instances / hierarchy flattening
//! - procedural blocks (`always`/`initial`) → Process/SuspendState/BasicBlock
//! - width/type inference + context-determined sizing
//! - generate, function/task, user `Call`
//!
//! ## Determinism (feeds the velab golden hash — see module-level note §end)
//! Nets are appended in declaration order; exprs in a fixed post-order via the
//! single [`Elaborator::push_expr`] choke point; consts are deduped through a
//! lookup-only map that never reorders the arena. No HashMap iteration ever
//! feeds arena order.

mod literal;

use std::collections::{BTreeMap, BTreeSet};

use diag::{Diagnostic, LogEvent, LogSink, MsgCode, Severity};
use hdl_ast as ast;
use hdl_ast::LitOrigin;
use literal::{
    int_literal_shape, make_const_i64, make_const_real, make_const_u32, parse_int_literal,
    parse_real_f64, parse_real_literal, parse_str_literal, parse_str_literal_text,
};
use sim_ir as ir;

/// Const-bounded `repeat`/`for` are UNROLLED (the loop counter cannot live in a
/// `SuspendState.locals` slot — `Stmt`'s `Lvalue` only addresses nets, not
/// locals, and `Stmt` is frozen). This caps the unroll so a `repeat(1_000_000)`
// ---- split modules (mechanical refactor; see the module-size policy note in the crate docs) ----
mod api;
mod bound;
use bound::{Bound, ConstAt, ConstFrame, GENVAR_RANGE};

mod array_formal;
mod array_geom;
mod arrays;
mod assoc_key;
mod ast_query;
mod auto_calls;
mod block_local;
mod block_local_class;
mod block_local_feed;
mod ca_delay_rt;
mod case_inside;
mod class_lower;
mod classes;
mod cond_names;
mod const_array;
mod const_bound;
mod const_decl_width;
mod const_eval;
mod const_fn;
mod const_fn_width;
mod const_level_header;
mod cont_array;
mod cont_var;
mod readmem_assoc;
mod respell;
mod struct_arm;
pub use const_level_header::T0_PULSE_KIND;
mod const_real;
mod const_select;
mod const_str;
mod const_wide;
mod const_wide_num;
mod cover;
mod cover_bins;
mod cover_synth;
mod crv;
mod da;
mod dead_arm;
mod decl_collide;
mod decl_scope;
mod driver;
mod escatom;
mod frame_dual;
mod name_dual;
pub use escatom::{DualOut, DualQ, DualRow, DualSeen, ObjOut};
pub use frame_dual::{FrameCollide, FrameOut, FrameSplit};
pub use name_dual::{NameDualOut, NameOut, NameReach, NameRow};
mod dyn_md_elem;
mod dynarr;
mod dynarr_method;
mod edge_gate;
mod events;
mod expr_cast;
mod expr_ctx;
mod expr_main;
mod expr_size_ctx;
mod expr_size_hier;
mod expr_special;
mod ff_timing;
mod fork_locals;
mod frames_blocal;
mod frames_body;
mod frames_call;
mod frames_classify;
mod frames_classify_fork;
mod frames_classify_write;
mod frames_concat;
mod frames_reserve;
mod frames_static_init;
mod gen_enum;
mod gen_scope_name;
mod generate;
mod held;
mod hier;
mod hier_defer;
pub(crate) use held::{ia_tmp_net, ClkRefused, DeferredCapture, Held};
mod hier_leaf_shape;
mod md_return;
mod method_type;
pub(crate) use hier_leaf_shape::HierLeafShape;
mod hoist;
mod ident_route;
pub(crate) use ident_route::{BareIdentRoute, TypeMark};
mod assert_item_gate;
mod iface_inst;
mod iface_rtn_scope;
mod inline_bind;
mod inline_body_ctx;
mod inline_fn;
mod inline_fold;
mod inline_ret_select;
mod inline_task;
mod inline_task_locals;
mod instance;
mod instance_array;
mod lexscope;
mod loop_locals;
use lexscope::{
    at_same, key_in, key_same, key_show, scope_out, shown_from_spelling, AtKey, DeclKey, Keyed,
    KeyedSet, Mark, NewKey, ReportedAt, ScopeKeyed, ScopeKind, ScopeRef, Shown, ShownCtx,
};
use lexscope::{Decl, MintClass, RtnEntry, RtnKey};
mod limits;
mod lvalue;
mod multidriver;
mod net_util;
mod read_set;
mod select_scope;
pub(crate) use limits::*;
// The deferred-print task list lives with the hoister that must skip those arguments;
// `lower_stmt`'s own `$sformatf` child hoist needs the same answer.
pub(crate) use hoist::is_deferred_print_task;
mod elab_task;
mod netdecl;
mod override_type;
mod package;
pub mod packed;
mod packed_inner;
mod packed_lval;
mod packed_pattern;
mod param_dup;
mod param_query;
mod params;
mod pkg_body_scope;
mod pkg_scoped_frames;
mod ports;
mod proc_builder;
mod proc_ident;
use proc_ident::ProcIdentRow;
mod rtn_decl;
mod rtn_store;
mod scope;
mod single_mention;
mod static_array_method;
mod stmt_flow;
mod stmt_main;
mod stream_concat;
mod string_array_route;
mod strings;
mod sva_ast;
mod sva_check;
mod sva_clocking;
mod sva_decl;
mod sva_fsm;
mod sva_liveness;
mod sva_prop;
mod sva_seq;
mod sys_special;
mod systask;
mod tables;
mod time_unit;
mod toplevel;
mod value;
mod value_shape;
mod var_init;
pub mod wext;
mod wide_param_range;
mod wildcard_eq;
pub use api::*;
pub(crate) use array_formal::*;
pub(crate) use ast_query::*;
pub(crate) use block_local::*;
pub(crate) use block_local_class::AdmitReason;
pub(crate) use block_local_feed::ScopedGather;
pub(crate) use case_inside::case_ctx_operator;
pub(crate) use classes::*;
pub(crate) use const_array::*;
pub(crate) use const_eval::*;
pub(crate) use const_fn::*;
pub(crate) use const_fn_width::*;
pub(crate) use const_wide::*;
pub(crate) use const_wide_num::*;
pub(crate) use cover::*;
pub(crate) use cover_synth::*;
pub(crate) use crv::*;
pub(crate) use da::*;
pub(crate) use decl_collide::UnitKind;
pub(crate) use dynarr::*;
pub(crate) use edge_gate::{EdgeKind, EdgeRec, F2Ctx, UseRec};
pub(crate) use expr_cast::*;
pub(crate) use expr_ctx::*;
pub(crate) use expr_size_ctx::*;
pub(crate) use expr_size_hier::*;
pub(crate) use ff_timing::*;
pub(crate) use frames_classify::*;
pub(crate) use frames_classify_fork::*;
pub(crate) use frames_classify_write::*;
pub(crate) use generate::*;
pub(crate) use hier::*;
pub(crate) use hier_defer::*;
pub(crate) use inline_fn::*;
pub(crate) use lvalue::*;
pub(crate) use method_type::*;
pub(crate) use net_util::*;
pub(crate) use package::*;
pub(crate) use packed::*;
pub(crate) use param_query::{ast_names_any, is_reduction_top, REDUCTION_WIDTH_UNDECLARED};
pub(crate) use ports::*;
pub(crate) use proc_builder::*;
pub(crate) use static_array_method::*;
pub(crate) use string_array_route::*;
pub(crate) use sva_ast::*;
pub(crate) use sva_prop::*;
pub(crate) use sva_seq::*;
pub(crate) use systask::*;
pub use tables::*;
pub use toplevel::instantiated_names;
pub(crate) use toplevel::*;
/// A recorded declaration-time pre-size: `(owner rank path, lvalue, new[n])`.
pub(crate) type PresizeEntry = (Vec<u32>, ast::Lvalue, ast::Expr);
/// A recorded block-local initializer: `(declaration offset, owner rank path, lvalue, rhs)`.
pub(crate) type BlockLocalInit = (u32, Vec<u32>, ast::Lvalue, ast::Expr);
/// One collected `defparam` override: `(target parameter name, parent-side fold of the
/// value, the value VERBATIM when it is a fill literal)`. The third component exists
/// because a fill (`'1`/`'0`/`'x`) has no width of its own — it takes the TARGET's —
/// so the fold in the second is only the 32-bit self-determined default and is wrong
/// for any parameter wider than that. `bind_one_param` re-folds it at the declared
/// width, which is the only place that width is known.
///
/// The fourth component is the expression's SIGN and the fifth its own `(width, sign)`
/// from Table 11-21 (ROADMAP §2 row 25). Both are computed in the collector because the
/// collector is the only place the override EXPRESSION still exists — by the time the
/// record reaches `bind_one_param` it is an `i64`. Both must be here, not just the sign:
/// a `defparam` and a `#()` naming the same expression have to bind the same type, and
/// the two channels diverging silently is the shape ENGINEERING_RULES records for one
/// key with several rules.
///
/// The seventh is the WIDE (`ovr_bits`) channel, from `override_bits` — the same helper
/// the `#()` channel calls. It was hard-coded absent here, so `defparam e.P = 33'h1_0000_0003`
/// onto an untyped `parameter P = 1` lost BOTH columns (`bits=32 val=3`) where the `#()`
/// spelling had at least the width. Two channels, one expression, one binding.
pub(crate) type DefparamOverride = (
    String,
    Option<i64>,
    Option<(ast::IntLitKind, String)>,
    Option<bool>,
    Option<(u32, bool)>,
    Option<i64>,
    Option<ir::ConstVal>,
    // The string channel (`ResolvedOverride::str`), computed as the `#()` collector
    // does.
    Option<String>,
    // The real channel (`ResolvedOverride::real`), likewise.
    Option<f64>,
    // `ResolvedOverride::enum_cast`.
    bool,
    // `ResolvedOverride::typed`.
    Option<value::enum_cast::TypedGiven>,
);

/// The range record and its rules live in `hdl_ast::range_rules` (ER §5.1).
pub(crate) use hdl_ast::range_rules::{DeclRange, RangeFacts, RangeUnfolded};

/// §5.2 Q-RTNSCOPE (B3, C-7 T1): one `inline_stack` entry — the routine's spelling or its key, in push order.
pub(crate) enum InlineEntry {
    Text(String),
    Key(RtnKey),
}

impl InlineEntry {
    pub(crate) fn matches_spelling(&self, s: &str) -> bool {
        match self {
            InlineEntry::Text(t) => t == s,
            InlineEntry::Key(k) => lexscope::rtn_spells(k, s),
        }
    }

    pub(crate) fn matches_key(&self, k: &RtnKey) -> bool {
        match self {
            InlineEntry::Text(t) => lexscope::rtn_spells(k, t),
            InlineEntry::Key(a) => a == k,
        }
    }

    pub(crate) fn shown(&self) -> String {
        match self {
            InlineEntry::Text(t) => t.clone(),
            InlineEntry::Key(k) => scope_out(lexscope::rtn_show(k)),
        }
    }
}

/// §5.2 Q-RTNSCOPE (B3, C-7 T5): one `disable_stack` label — a named block's label or a frame task's key, in push order.
pub(crate) enum DisableLabel {
    Text(String),
    Key(RtnKey),
}

impl DisableLabel {
    pub(crate) fn matches_spelling(&self, s: &str) -> bool {
        match self {
            DisableLabel::Text(t) => t == s,
            DisableLabel::Key(k) => lexscope::rtn_spells(k, s),
        }
    }
}

/// A generate loop that is open: its genvar at `key`, and what it covers there.
struct OpenGenvar {
    key: NewKey,
    value: i64,
    under: ConstAt,
}

struct Elaborator<'s> {
    sink: &'s dyn LogSink,
    /// §4.5.249: resolves an AST byte span back to `file:line:col` for diagnostics.
    /// `None` on the paths that have no `SourceMap` (unit tests, `.velab` replay) —
    /// diagnostics then read exactly as before.
    span_resolver: Option<&'s dyn diag::SpanResolver>,
    /// The span of the construct currently being elaborated. Set by the statement /
    /// declaration walkers and consulted by `error`, so a diagnostic raised deep in a
    /// helper still points at the source the user wrote.
    cur_span: Option<ast::Span>,
    had_error: bool,
    /// ELAB-ERR-CAP: count of error diagnostics emitted so far. Emission is soft-
    /// capped at `MAX_ELAB_ERRORS` so a broken construct unrolled across a large
    /// generate cannot flood unbounded stderr/memory (`had_error` still latches,
    /// so the run stays loud). Parser-side precedent: `error_limit = 50`.
    error_count: usize,
    /// GEN-NET-CAP: latched once the total net arena hits `MAX_TOTAL_NETS`, so the
    /// loud "too many nets" diagnostic fires exactly once (not per subsequent
    /// `add_net`). Past it, `add_net` is a no-op → the arena stops growing.
    net_budget_blown: bool,

    // ── growing sim-ir arenas (insertion-ordered → deterministic) ──
    nets: Vec<ir::NetVar>,
    exprs: Vec<ir::Expr>,
    consts: Vec<ir::ConstVal>,
    cont_assigns: Vec<ir::ContAssign>,
    /// Whole-array `assign`s lowered element by element, for the sole-writer check
    /// (`cont_array.rs`). Never restored.
    whole_array_cas: Vec<cont_array::WholeArrayCa>,
    /// Variables Rule D (`multidriver.rs`) reported — a continuous `assign` beside
    /// another driver — so `check_whole_net_multidriver` does not report the same
    /// net a second time. Empty unless an E3001 was emitted. Never restored.
    cont_var_multidriver_nets: BTreeSet<u32>,
    /// User continuous `assign`s to a variable that is not `logic`, and the variables an
    /// E3001 already reported (`cont_var.rs`).
    cont_var: cont_var::ContVarState,
    /// Unpacked-array nets whose element type is written in their own declaration
    /// (`cont_array::inline_elem_type`). Never restored.
    inline_elem_arrays: BTreeSet<u32>,
    /// Unpacked-array nets whose element type is a typedef the parser marks
    /// `integral_typedef` (`cont_array::typedef_elem_type`): a copy may read or write
    /// them, a pattern may not. Never restored.
    typedef_elem_arrays: BTreeSet<u32>,
    /// Unpacked-array nets declared with a net delay (`wire #2 w [2];`). Never restored.
    delayed_decl_nets: BTreeSet<u32>,
    /// Packed nets whose first packed dimension is written in their declaration → that
    /// dimension's element count, for `'{default: v}` (`packed_pattern.rs`). Never restored.
    packed_default_nets: BTreeMap<u32, u32>,
    /// §3.a ⑤ⓚ (`struct_arm.rs`): each module-body scalar packed-struct variable and ANSI
    /// port whose members the parser recorded at its declaration — its key and members.
    pattern_targets: BTreeMap<u32, (NewKey, Vec<ast::PatternMember>)>,
    /// §3.a ⑤ⓚ: a net recorded twice, which keeps no record.
    pattern_target_twice: BTreeSet<u32>,
    /// §3.a ⑤ⓚ: the design declares an `inout` port somewhere; no arm is rewritten.
    design_inout_port: bool,
    /// The spans of statement right-hand sides `'{default: v}` whose `v` calls something,
    /// noted before a hoist moves the call into a temporary (`packed_pattern.rs`). Never
    /// restored.
    default_pattern_calls: BTreeSet<(u32, u32)>,
    /// The lowered actual of every `inout` port connection, approximated as
    /// parent→child: the child's drive back is in no IR. Never restored.
    inout_actual_exprs: Vec<u32>,
    /// WAND/WOR: NetIds declared `wand`/`wor` — the engine resolves a MULTI-driven
    /// such net by wired-AND / wired-OR instead of the default wire resolution.
    wired_and_nets: BTreeSet<u32>,
    wired_or_nets: BTreeSet<u32>,
    instances: Vec<ir::Instance>,
    /// Static per-instance hierarchy info (path/module/parent) for the design-structure
    /// exports (`--hier-tree` / `--inst-paths`). Parallel to `instances`, index-aligned.
    instances_info: Vec<driver::InstanceRow>,

    // ── v2: procedural lowering arenas ──
    // `processes` is one Process per ProceduralBlock (module-body order).
    // `stmts` is the GLOBAL straight-line Stmt arena (SimIr.stmts); a
    // `BasicBlock.stmts` holds indices into it. The CFG basic blocks themselves
    // live INLINE in each `Process.body` (process-LOCAL indices; SimIr.blocks
    // stays empty — it is reserved for funcs, deferred past v2).
    processes: Vec<ir::Process>,
    stmts: Vec<ir::Stmt>,

    // ── lookup-only maps (NEVER feed arena order) ──
    symbols: Keyed<u32>, // fully-qualified net/var NAME → NetId
    /// Round-9: top-level `bind` decls indexed by TARGET module name → the
    /// checker instances to attach inside every instantiation of that target.
    /// Populated once in `run` (target/checker existence-validated); consumed at
    /// step (8) of `elaborate_instance`. Owned clones keep it independent of the
    /// AST borrow.
    bind_targets: BTreeMap<String, Vec<ast::ModuleInstance>>,
    const_dedup: BTreeMap<ConstKey, u32>,
    // NetId → per-dimension `(lo, size)` extents (source order) for unpacked arrays
    // whose addressing is NOT plain 0-based (`reg [7:0] g[0:1][0:2]` ⇒ [(0,2),(0,3)];
    // `mem[4:7]` ⇒ [(4,4)]). elaborate-LOCAL only — NEVER in the frozen sim-ir (NetVar
    // keeps a scalar `array_len`); a multi-index `g[i][j]` lowers to the row-major flat
    // word `(i-lo0)*s1 + (j-lo1)`, so the IR backbone is untouched. Plain 0-based 1-D
    // arrays are absent (the access path falls back to `[(0, array_len)]`).
    array_dims: BTreeMap<u32, Vec<(i64, u32)>>,
    /// Nets declared with a NEGATIVE packed low bound (`logic [3:-2] x`) → that bound.
    /// `NetVar.msb`/`lsb` are frozen `u32`, so such a net is stored NORMALIZED as
    /// `[w-1:0]` and this is what recovers the declared numbering for a bit/part select
    /// (`norm_offset_for_net`). SPARSE — absent for every ordinary net, so the common
    /// path is one `BTreeMap` miss and the lowering is byte-identical.
    ///
    /// Written ONLY where `range_to_dims_opt(.., allow_neg_lsb = true)` was used: the
    /// width and this record must be turned on together, or the net is wide while its
    /// selects address the wrong bits.
    net_decl_neg_lsb: BTreeMap<u32, i64>,
    /// The ASCENDING twin: nets declared `[m:l]` with `m < l` and `m` NEGATIVE
    /// (`logic [-3:0] x`, and the `[W-1:0]`-with-`W==0` spelling of it) → the
    /// declared RIGHT bound `l`. Stored normalized as `[0:w-1]`, so this is what
    /// recovers the numbering: the right bound is internal bit 0 and indices grow
    /// LEFTWARDS, i.e. `internal = l - i` — the mirror of the descending map's
    /// `internal = i - l`. Disjoint from `net_decl_neg_lsb` by direction.
    net_decl_asc_lsb: BTreeMap<u32, i64>,
    /// The DECLARED `(msb, lsb)` of those same nets, exported as the `net_decl_ranges`
    /// sidecar so the VCD `$var` line can print `x [3:-2]` instead of the normalized
    /// `[5:0]`. Same keys as `net_decl_neg_lsb` and `net_decl_asc_lsb` together; kept
    /// separate because those drive select normalization (each needs only one bound)
    /// and this one drives labelling.
    net_decl_range: BTreeMap<u32, (i64, i64)>,
    /// StmtIds of `$fmonitor`/`$fstrobe` calls — the FILE-directed twins of
    /// `$monitor`/`$strobe`, which share their frozen `SysTaskId`. The engine reads
    /// `args[0]` as a descriptor for these and routes the postponed render through
    /// `file_write`. EMPTY for every design that uses neither.
    file_directed_stmts: std::collections::BTreeSet<u32>,
    /// v7 `$bits` prescan: name → (element bits, unpacked dim lengths, integral) for
    /// the CURRENT module's body decls, recorded in declaration order during the
    /// body param-binding walk (3b) — a `localparam X = $bits(mem[0])` binds
    /// before nets lower, so the real net table can't serve it. Unfoldable
    /// decls are silently skipped (the `$bits` SITE goes loud instead). The first
    /// `bool` says a select of an element is a select of bits: false for a
    /// non-integral declaration and for more than one packed dimension, whose select
    /// is an element (`select_base_is_packed`); the second marks a declaration that is
    /// not integral (`real`, `realtime`, `event`, a class handle, a virtual
    /// interface), which `$signed` does not take and no select reads as bits.
    bits_prescan: lexscope::NameMap<(u64, Vec<u64>, bool, bool)>,
    /// The current module's census for `$bits` of a select (`select_scope.rs`): set
    /// with `bits_prescan` for a module body, `None` in an interface body, where the
    /// select and signing arms decline (and `bits_prescan` stays as it was).
    select_scope: Option<crate::select_scope::SelectScope>,
    /// GAP-G (round-4 shadow guard): the bare names DECLARED locally by the
    /// current module — header (`#(...)`) params, ports, and top-level body
    /// nets/params — gathered from the AST ONCE before any body const-eval. A
    /// local declaration SHADOWS a same-named wildcard-imported package array
    /// (local-wins), so `const_array_vals_of_base` must NOT fold the imported
    /// array for a name in this set (→ loud, correct-or-loud). Gathered upfront
    /// (not decl-order like `bits_prescan`) so it catches a forward reference and
    /// a PORT — declaration forms a decl-order prescan would miss. A pure import
    /// is not a local declaration → absent → the intended fold proceeds.
    /// Saved/restored per module (like `bits_prescan`).
    local_decl_names: lexscope::NameSet,
    /// DUP (round-5): per-block-local scoping decision for `automatic` block-locals
    /// whose bare name COLLIDES across DISJOINT procedural blocks (two `always`
    /// blocks each declaring `automatic int idx;`). v1 flattens block-locals to the
    /// module namespace by bare name, so such a pair would alias → the second was
    /// rejected E3009. Keyed by the declaring `Stmt::Block` span (`span.lo`) → the
    /// set of local NAMES that must be given their own `$blk$<span.lo>` scope
    /// segment (so each block gets a distinct net instead of aliasing). Computed
    /// ONCE per module by `compute_scoped_block_locals` as a pure function of the
    /// AST (both the Nets-phase hoist and the Logic-phase body lowering read it, so
    /// they derive the SAME segment). Tightly guarded (see the compute fn): only
    /// disjoint blocks, no module-net collision, no nested scoped blocks — every
    /// uncovered edge falls through to the pre-existing loud E3009 (correct-or-loud).
    /// Empty for every design with no such collision → byte-identical. Saved/
    /// restored per module.
    scoped_block_locals: lexscope::BlockNames,
    /// §2 Scoping queue row 1: the phase-(1) gather `scoped_block_locals` was
    /// classified from, kept so a package subroutine body bound to this instance
    /// AFTER the step-(3.6a) recompute can be added to the SAME joint gather and
    /// re-classified. A `pk::g()` call spelling whose routine is not in `rtn_pkg`
    /// reserves and lowers its frame on demand (`inline_fn.rs`, pass 7), which is
    /// the only funnel every uncovered spelling passes (module process, generate,
    /// continuous assign, `always_comb`, class method, interface body — all six
    /// measured). Candidacy is a JOINT property of every fed body, so the body is
    /// added to this gather rather than classified on its own. Saved/restored per
    /// module and per interface instance, exactly like `scoped_block_locals`.
    scoped_gather: ScopedGather,
    /// §2 Scoping queue row 1: the package subroutine bodies already fed to
    /// `scoped_gather` for THIS instance, by body span, so a routine reachable both
    /// as a bare import (step 3.6a) and as a `pkg::name` scoped call is never fed
    /// twice — a second feed counts each declaring span again and makes a lone
    /// declaration look like a colliding pair (`instance.rs`'s `rtn_pkg`-key note).
    /// Keyed on the BODY span, not on a table key, because the two spellings reach
    /// the same body under two different keys. Saved/restored with `scoped_gather`.
    scoped_gather_fed: std::collections::BTreeSet<(u32, u32)>,
    /// R18-X1: bare block-local names that share ONE flattened net across two or more
    /// disjoint blocks (see `compute_coalesced_block_locals`). Read wherever the
    /// definite-assignment gate needs to know whether THIS block is the only writer of
    /// the net — the coalesce guard in `hoist` can only answer that for the second and
    /// later declaring blocks, because it keys on the net already existing. Computed
    /// ONCE per module as a pure function of the AST, so every declaring block gets the
    /// same answer regardless of hoist order. Empty for every design with no such
    /// collision ⇒ byte-identical. Saved/restored per module.
    coalesced_block_locals: lexscope::NameSet,
    /// r18 (family D): module-process block-locals that are `automatic` WITH AN
    /// INITIALIZER and are safe to give per-entry (IEEE §6.21) semantics on the single
    /// flattened net — the initializer re-runs at BLOCK ENTRY instead of once at t0. Keyed
    /// by the declaring block's `span.lo` → the set of qualifying NAMES. Computed ONCE per
    /// module by `compute_per_entry_block_locals` (both the Nets-phase hoist and the
    /// Logic-phase Block arm read it, deriving the SAME decision). SAFE iff at most one
    /// activation of the block is live at a time: a module process's loops are sequential,
    /// so ONLY a `fork` ancestor can spawn a concurrent copy — those blocks are EXCLUDED
    /// (kept loud), as are name/module-net collisions and dyn/string decls. Empty for every
    /// design without such a decl → byte-identical. Saved/restored per module.
    per_entry_block_locals: lexscope::BlockNames,
    /// §5.2 row 72: what `compute_timed_blocks` found in this module's processes — the
    /// declaring blocks under a timing control that can be live twice at once, and the
    /// names such blocks declare. Saved/restored per module with
    /// `per_entry_block_locals`.
    timed_blocks: crate::block_local_class::TimedBlocks,
    /// v7 P2-D: package name → its const symbols (params/localparams + enum
    /// labels), folded EAGERLY in declaration order at `run()` entry.
    pkg_consts: BTreeMap<String, BTreeMap<String, i64>>,
    /// Package name → its TYPE names (every `typedef`). The parser resolves an
    /// `import p::my_t` / `p::my_t` type at parse time (it copies the scoped type twin
    /// to the bare name), so elaborate has nothing to BIND for a type import — this set
    /// exists only so `apply_import_consts` can tell a legal type import from an
    /// unknown-symbol error.
    pkg_types: BTreeMap<String, std::collections::BTreeSet<String>>,
    /// V33-3 (DIAGNOSTIC ONLY): package name → (enum LABEL in `pkg_consts` → the enum
    /// TYPE that declared it). The package twin of [`Self::enum_label_types`] — a
    /// `pk::LA` read never binds a scoped key at all (it folds straight out of
    /// `pkg_consts`), so the `pk::LA.name()` message arm has to ask the package.
    pkg_enum_labels: BTreeMap<String, BTreeMap<String, String>>,
    /// Declared `(width, signed)` of each package PARAM const (the package twin
    /// of `param_meta`). A `pkg::x` / bare-imported read materializes at this
    /// DECLARED width (`logic [3:0] x` → 4 bits) instead of the value-inferred
    /// 32 bits, so it carries the right self-width inside a concat/replication
    /// (`{4'h5, p::x}` — otherwise the 32-bit const shoves the high operand out).
    pkg_const_meta: BTreeMap<String, BTreeMap<String, (u32, bool)>>,
    /// Declared `(lo, width, ascending)` of each package PARAM const — the package
    /// twin of `param_range`, and **provenance-filtered exactly as that map is**
    /// (`param_decl_range_opt`, so a value-INFERRED width has no entry).
    ///
    /// ⚠️ Its absence is why a select of a package constant was the one spelling of
    /// that select that did not work. `pkg_const_meta` records widths, but it mixes
    /// declared and inferred ones, so every consumer that has to ask *"is this width
    /// a declared fact?"* — the constant-domain select fold, the wide domain's name
    /// resolver, the runtime offset normalization — had nothing to ask and declined
    /// or, worse, read the raw offset. Measured: `parameter [39:8] B = 32'hAB34;` in
    /// a package, `pk::B[15:8]` printed **171** where both oracles print 52, and
    /// `logic [pk::B[15:8]-1:0]` declared **one bit** where both declare 52.
    pkg_const_range: BTreeMap<String, BTreeMap<String, DeclRange>>,
    // §3 ⑨: the string / real twins of `pkg_consts`. A package parameter has no i64
    // value in either domain, so it is kept OUT of `pkg_consts` (exactly as a
    // module-scope string/real param is kept out of `params`) and read from here —
    // package -> name -> raw literal (delimiters included, the `str_param_raw`
    // convention) / f64. A `real` param whose initializer is wholly integral appears in
    // BOTH, so an integral context still folds it.
    pkg_str_raw: BTreeMap<String, BTreeMap<String, String>>,
    /// The package twin of `wide_param_bits`: a package parameter WIDER than the i64
    /// constant domain, per package.
    ///
    /// ⚠️ Its absence was not a width limit — `wide_param_bits` has always held 128-bit
    /// values, and the same declaration in a MODULE, in a `#()` header, in an unpacked
    /// array or inside a packed struct all worked. Only the package's scalar path had no
    /// fourth domain to fall into, so `localparam logic [127:0] K = 128'he1…;` — the
    /// declaration every crypto IP writes for a field polynomial — was `E3009` in the one
    /// scope that exists to share it.
    pkg_wide_bits: BTreeMap<String, BTreeMap<String, ir::ConstVal>>,
    pkg_real_val: BTreeMap<String, BTreeMap<String, f64>>,
    /// v7 P2-D: package name → its function/task definitions (clones — the
    /// same inline-expansion tables modules use).
    pkg_funcs: BTreeMap<String, BTreeMap<String, ast::FunctionDef>>,
    // Package → the FUNCTIONS it declares, and → the TASKS it declares (not the ones an
    // import merged into `pkg_funcs` / `pkg_tasks`). A routine imported into another
    // package still runs under the importing package's scope (ROADMAP §2); a rule that
    // reads the package's own declarations is only sound for the package's own
    // routines. Two sets, because the two tables are separate: a package that declares
    // `task h` and wildcard-imports a `function h` has that function filed in
    // `pkg_funcs` under its own name (§4.5.589 review round 2). Ask through
    // `pkg_owns`, naming the kind.
    pkg_own_funcs: BTreeMap<String, BTreeSet<String>>,
    pkg_own_tasks: BTreeMap<String, BTreeSet<String>>,
    // (importing package, function) -> the package that declares the function an import merged into
    // the importing package's `pkg_funcs`: its body counts time in that one's unit (`time_unit.rs`).
    pkg_fn_from: BTreeMap<(String, String), String>,
    // The bare name of the function the constant interpreter is running, beside
    // `const_call_pkg` — see `pkg_fn_own`.
    const_call_fn: std::cell::RefCell<Option<String>>,
    /// Where the names of the text that the constant interpreter reads are looked up, when that text is
    /// a function's of the module and not the one at the current scope ([`Self::in_function_text`]).
    const_text_at: std::cell::RefCell<Option<ScopeRef>>,
    /// §5.2 Q-AESINK: the running constant call's fabricated storage: a local's or the return
    /// variable's bits no statement has written, with its declaration. One Vec, a running
    /// call's records from `const_unwritten_base` up. Absent or a zero mask = nothing fabricated.
    const_unwritten: std::cell::RefCell<Vec<const_fn::ConstUnwritten>>,
    /// The casts to a keyword-based enum the constant walks met (`value/enum_cast.rs`).
    enum_reads: value::enum_cast::EnumReads,
    /// §5.2 Q-PKGBLKLEAK: which routines with a leaking block-local this elaboration uses.
    respell: respell::Uses,
    /// Where the running call's records start in `const_unwritten`.
    const_unwritten_base: std::cell::Cell<usize>,
    /// The running call's records with bits: 0 is all the read and write paths test.
    const_unwritten_live: std::cell::Cell<u32>,
    /// §5.2 Q-AESINK: what `const_unwritten` read, for the whole elaboration, never cleared;
    /// drained last into `Sidecars.const_seed_reads` (written in a debug build only).
    const_seed_reads: std::cell::RefCell<BTreeSet<ConstSeedRead>>,
    /// §5.2 Q-ESCATOM EA1: the dual's log (filled in a debug build only), drained into
    /// `Sidecars.escatom_dual`.
    dual: escatom::DualLog,
    /// Q-NAMERES S4.4b: the frame record (filled in a debug build only), drained into
    /// `Sidecars.frame_dual`.
    #[allow(dead_code)] // read by the debug record only (frame_dual.rs)
    frames: frame_dual::FrameLog,
    /// Q-NAMERES S5.3: the funnel's door counts (filled in a debug build only), drained into
    /// `Sidecars.name_dual`.
    #[allow(dead_code)] // read by the debug record only (name_dual.rs)
    name_uses: name_dual::NameLog,
    pkg_tasks: BTreeMap<String, BTreeMap<String, ast::TaskDef>>,
    /// v7 P2-D: compilation-unit-scope `import` items — applied to every
    /// module elaboration (IEEE visibility is decl-order; TBs put them first).
    cu_imports: Vec<ast::ImportDecl>,
    /// The imports applied to the module being elaborated (`cu_imports` + its body
    /// `import`s), so a generate-block `import` can be told REDUNDANT (the same
    /// package, or the same symbol, already imported at module scope — ignoring it
    /// changes nothing) from one that would change resolution (loud, v1).
    scope_imports: Vec<ast::ImportDecl>,
    /// P2-E: ProcIds of `final` blocks — engine side table (never the IR):
    /// skipped at arming, run once at end of simulation.
    pub final_procs: std::collections::BTreeSet<u32>,
    /// `const_level_header.rs`: the design's time-0 pulse net, minted on first use.
    t0_pulse: Option<u32>,
    /// `const_level_header.rs`: why the block being lowered declined the time-0
    /// lane, read by the header lane's constant refusal (`None` outside it).
    t0_decline: Option<const_level_header::T0Decline>,
    /// §4.5.166 HIER twin: ProcIds whose implicit `@(*)`/`always_comb`/
    /// `always_latch` read-set was inferred by `comb_read_set_in` (NOT a bare
    /// self-timed `always`). Recomputed after the deferred hierarchical
    /// indexed read/write resolvers patch real net+index into the arenas, so a
    /// hierarchical index (`y = dut.mem[idx]` / `dut.mem[idx] = v`) — invisible
    /// behind a sentinel at lowering time — enters the sensitivity list.
    comb_inferred_procs: Vec<u32>,
    /// ENG-2: the provenance `comb_read_set_in` reads (`read_set.rs`) — which
    /// expressions, statements and call sites came from an assertion action, an inlined
    /// task / function / void-function body, a compound assignment's lvalue copy; the
    /// void-function frames; every in-body `@(*)`. Lives as long as the arenas.
    rs: read_set::ReadSetMarks,
    /// B1 frame-call metadata, index-aligned to `self.funcs`/`ir.funcs`. Pushed
    /// in `lower_frame_func`; drained into `Sidecars.func_table`. EMPTY until a
    /// frame (automatic/recursive) function lowers.
    func_metas: Vec<FuncMeta>,
    /// N1: subroutine name per FuncId, parallel to `func_metas` (pushed together).
    /// Drained into `Sidecars.func_names` for `%m` inside a frame body.
    frame_func_names: Vec<lexscope::Shown>,
    /// R2 intermediate: per-subroutine frame/inline route + call-site count,
    /// drained into `Sidecars.subroutines`. Written by `note_frame_call` (every
    /// frame emitter) and `note_subroutine_route` (the inline fall-throughs), and
    /// seeded once per module so a DECLARED-but-never-called subroutine still
    /// gets a row.
    subroutine_routes: SubroutineRoutes,
    /// R2 intermediate: the ROUTINE KEY of each reserved frame func/task, parallel
    /// to `funcs`/`func_metas` (pushed beside `frame_func_names`). `frame_func_names`
    /// cannot serve — it holds the `%m` PATH, not the key the route census is
    /// filed under. Lets `note_frame_call` take only a FuncId, so the three
    /// emitters are the whole census and a new call site cannot miss it.
    ///
    /// `None` = a FuncId that owns no route-census row (a class method — see
    /// [`tables::SubroutineRoutes`]'s "NOT counted"). It still occupies its slot:
    /// the entry is the alignment, not the row. Minted only through
    /// [`Self::push_func`], which is what makes that alignment structural.
    frame_keys: Vec<Option<RtnKey>>,
    /// R2 ⓒ: DECLARATION site per FuncId, parallel to `frame_func_names`.
    /// Drained into `Sidecars.func_decl_locs`. `None` = no `SpanResolver`.
    frame_decl_locs: Vec<Option<DeclLoc>>,
    /// B1 frame-call: the GLOBAL `FuncDef` arena (→ `ir.funcs`). Accumulates
    /// across instances; index-aligned to `func_metas`. EMPTY for designs with
    /// no frame functions (golden-neutral: `ir.funcs` stays empty).
    funcs: Vec<ir::FuncDef>,
    /// B1 frame-call: the GLOBAL func-body block arena (→ `ir.blocks`). Each
    /// frame function's lowered CFG is appended here with its `Goto`/`Branch`
    /// targets rebased; `FuncDef.entry` is a global index into it.
    func_blocks: Vec<ir::BasicBlock>,
    /// B1 frame-call: names of functions that need a frame (automatic OR on a
    /// recursion cycle), and their reserved FuncId. PER-INSTANCE (saved/restored
    /// like `func_table`) so a sibling module never diverts to a stale id. The
    /// call-site divert (`inline_function`) consults this; empty ⇒ pure inline.
    frame_idx: BTreeMap<RtnKey, u32>,
    /// B2 frame-call: names of recursive TASKS needing a frame → reserved FuncId.
    /// PER-INSTANCE (saved/restored). The task-call divert (`inline_task`) emits a
    /// `Terminator::Call` + a `TaskCallInfo` when the callee is here.
    task_frame_idx: BTreeMap<RtnKey, u32>,
    /// Round-14 V3/V4: frame-TASK bodies whose reject decision is DEFERRED to a
    /// post-pass — `(fid, name, block_base, net_base, locals_len)`. Once every task is
    /// lowered, `sim_ir::compute_suspendable_tasks` gives the transitive suspendable set,
    /// so a leaf non-suspending task is lifted (the engine routes it) while a
    /// timing/nested/transitively-suspendable one stays loud (E3009). The trailing bool
    /// = the AST had a `repeat(...)` with a timing body (a shared-counter hazard — keep
    /// loud), captured from the AST before it is lost to the IR desugar.
    frame_task_pending: Vec<(u32, RtnKey, u32, u32, bool)>,
    /// B2: accumulated process-body task-call sites (→ `Sidecars.task_calls_proc`).
    task_calls_proc: TaskCallProc,
    /// B2: accumulated nested (task-body) task-call sites (→ `task_calls_func`).
    task_calls_func: TaskCallFunc,
    /// B2: true while lowering a frame-task BODY, and a function's body lowered on demand
    /// inside it. (Where a call, a fork or a read mark is registered asks `in_frame_body`:
    /// the `pending_*` tables below for every body that goes to `func_blocks`, the tables
    /// keyed by `cur_proc` for a process.)
    frame_task_lowering: bool,
    /// B2: nested task-call sites collected during the current body's lowering, keyed by
    /// the body's LOCAL block id (rebased by +base when `file_body` appends the body).
    pending_task_calls: Vec<(u32, TaskCallInfo)>,
    /// Stage-1 fork-in-frame: fork join-modes collected during the current body's
    /// lowering, keyed by process-LOCAL `join_bb` (rebased by +base and inserted into
    /// `fork_modes` under `FRAME_FORK_KEY` when the body appends). Empty for a task body
    /// with no fork ⇒ byte-identical to before.
    pending_fork_modes: Vec<(u32, JoinMode)>,
    /// §4.5.208: deferred hierarchical enables (`u1.tk(...)`) collected during the current
    /// frame body lowering (`func_block` = process-LOCAL block, rebased by +base in
    /// `file_body`, then moved to `deferred_hier_task_calls`).
    pending_hier_task_calls: Vec<DeferredHierTaskCall>,
    // NetId → per-unpacked-dimension DESCENDING flag (`mem[3:0]` ⇒ [true]).
    // Recorded only when some dim is descending (absent = all ascending);
    // array ASSIGNMENT pairs elements positionally left-to-right in DECLARED
    // index order (IEEE 1800 §7.6), so the copy expansion needs the declared
    // direction that `(lo, size)` extents erase. elaborate-LOCAL only.
    array_dim_desc: BTreeMap<u32, Vec<bool>>,
    // NetId → SYS-INTRO dimension descriptor: ordered `(left, right)` endpoints
    // per dimension (UNPACKED dims in declaration order, THEN packed dims), plus
    // the count of leading unpacked dims. Computed from the AST ranges at decl
    // time so `$size`/`$left`/`$right`/`$low`/`$high`/`$increment`/`$dimensions`/
    // `$unpacked_dimensions` const-fold (IR-0). A true scalar (`reg s`) has an
    // EMPTY descriptor (0 dims), distinguishing it from `reg [0:0] x` (1 dim) —
    // which `nv.msb`/`nv.lsb` alone cannot. elaborate-LOCAL only.
    dim_desc: BTreeMap<u32, (Vec<(i64, i64)>, usize)>,
    // SYS-INTRO잔여: the declared base type-kind per net, for `$typename`'s
    // canonical string (reg/logic/wire ⇒ "logic", integer ⇒ "integer", …).
    intro_kind: BTreeMap<u32, ast::NetVarKind>,
    /// The storage of the static routines lowered into their callers, one record per home
    /// (`rtn_store.rs`).
    rtn_stores: BTreeMap<lexscope::RtnHome, rtn_store::RtnStore>,
    /// Static locals of such routines whose initializers are not lowered yet (`rtn_store.rs`).
    static_inits: Vec<rtn_store::StaticInits>,
    /// What the routines of packages and of `$unit` depend on, by the instance (its scope's number)
    /// that lowers them.
    rtn_reach: BTreeMap<(u32, RtnKey), lexscope::Reach>,
    // Heap-handle nets (dyn array/queue/assoc) whose ELEMENT type is 2-state
    // (int/bit/byte/shortint/longint). These skip the regular `record_dim_desc`
    // path (and thus `intro_kind`), so the `two_state_nets` sidecar would miss
    // them — making `new[]` default elements to X instead of the IEEE §7.5.2
    // 2-state default of 0. Recorded separately to avoid leaking the element
    // kind into `$typename`/`$size` for the handle net. elaborate-LOCAL only.
    two_state_heap_handles: std::collections::BTreeSet<u32>,
    // N3 Phase 2: DynArray handle nets whose ELEMENT type is `real` / `string`
    // (`real r[]` / `string s[]`) — the engine needs the element kind for the
    // `new[]` default and the (non-bit-vector) element store. elaborate-LOCAL.
    real_elem_dyn_nets: std::collections::BTreeSet<u32>,
    string_elem_dyn_nets: std::collections::BTreeSet<u32>,
    // §4.5.317: has the "real under a size cast" refusal already fired for the cast
    // currently being lowered? The refusal funnel sits at every OPERAND position, so
    // `8'((r*2)+(r+1))` would report once per leaf where iverilog reports once per
    // cast — and with enough leaves the extra reports eat the `MAX_ELAB_ERRORS` cap
    // and DROP an unrelated later diagnostic (measured). Saved/restored by
    // `lower_size_ctx_entry`, so a nested cast still gets its own report.
    // elaborate-LOCAL only.
    size_cast_real_reported: bool,
    /// Diagnostics kept back while an operand is lowered twice (`Elaborator::emit`).
    held: Option<Vec<LogEvent>>,
    /// Inside a lowering that is only read for its width: a cast in it is as wide
    /// as its target however it is lowered, so its operand is lowered once, plain.
    probing: bool,
    /// Inside such a lowering, the lengths of the lists before and after each routine
    /// body made on first use: what stands between them stays.
    probe_kept: Vec<(hier_defer::DeferredLens, hier_defer::DeferredLens)>,
    /// `const_with_sign`'s answers: a literal's constant id and the sign asked for.
    signed_consts: std::collections::BTreeMap<(u32, bool), u32>,
    /// Inside the typing of a `case` that is read as before (`lower_case`, `CaseSigns`): a
    /// call, a method, an element, an array reduction and `$` are not typed, and the temporary that holds
    /// the selector keeps the mirror's sign.
    case_late: bool,
    // Every net DECLARED with static unpacked dims — including 1-element
    // arrays (`reg x [0:0]`), which `array_len > 1` cannot distinguish from
    // scalars (adversarial find #5). elaborate-LOCAL only.
    unpacked_array_nets: BTreeSet<u32>,
    // NetId → per-PACKED-dimension `(lo, width, ascending)` for multi-dim packed
    // arrays (`logic [3:0][7:0]` ⇒ [(0,4,false),(0,8,false)]). The net is a flat
    // `product(width)`-bit vector; a select `m[i]` is the bit-SLICE
    // `[coord*stride +: elem_width]`. `ascending` records a little-endian `[lo:hi]`
    // dim (msb<lsb): the source index maps to `coord = hi - i` instead of `i - lo`
    // (N3.3 — mirrors `norm_offset_for_net` for plain vectors). elaborate-LOCAL —
    // NEVER in the frozen sim-ir.
    packed_dims: BTreeMap<u32, Vec<(i64, u32, bool)>>,
    // Dynamic-storage HANDLE nets (`q[$]` / `d[]` / `a[int]`) whose ELEMENT type
    // carries an inner packed-dim list, i.e. two or more packed dimensions
    // (`typedef logic [1:0][3:0] t_ex; t_ex q [$]`). The handle is a flat
    // `product(width)`-bit element, so a second index (`q[0][1]`) lowers to a
    // BIT-select of that flat element where the language wants the outer packed
    // ELEMENT — `dyn_md_elem_select.rs` refuses it instead. Only the SELECT is
    // refused; a whole-element read/write (`q[0]`, `push_back`) is correct and
    // keeps working. elaborate-LOCAL — never in the frozen sim-ir.
    dyn_md_elem: BTreeSet<u32>,
    // v5 ⑥: the active `$` substitution while lowering a QUEUE element index —
    // the ExprId of `size(handle)-1`. Save/restore around each queue index so
    // nested selects (`q[$ - r[$]]`) bind each `$` to ITS OWN queue. `None`
    // outside a queue index ⇒ a bare `$` is loud-rejected.
    dollar_subst: Option<u32>,
    /// The first use of `inside` as a NAME in any parsed unit (`TopItem::InsideNameUse`),
    /// read once by `run`; every `case … inside` is refused when it is set.
    inside_name_use: Option<ast::Span>,
    // ⓑ-breadth (v17): the active array-method `with`-clause iterator name
    // (`item` by default, or the named `find(x)` variable). When set, a matching
    // single-segment Ident lowers to `Expr::ArrayItem{index:false}` and `iter.index`
    // to `{index:true}`. `None` outside a with-expr.
    array_iter: lexscope::IterName,
    // The (width, signed) of the iterated array's ELEMENT type, so a bare `item`
    // is sized correctly in the with-expr. `None` ⇒ default int (32, signed).
    array_iter_elem: Option<(u32, bool)>,
    // IEEE §7.12.4: the (width, signed) of an `[integral]` associative array's KEY,
    // the type of its `item.index`. `None` ⇒ `int` (a queue, a dynamic array, a
    // fixed array).
    array_iter_key: Option<(u32, bool)>,
    // V34-4: the DECLARED low index of the array currently being iterated. The
    // engine's `ArrayItem{index:true}` is the FLAT slot number, which equals the
    // §7.12.3 index only for a 0-based array; a non-zero base emits one `Add` so
    // `int a[-1:1]` iterates -1, 0, 1. Always 0 for a dynamic-storage handle
    // (no declared bounds) ⇒ every pre-V34-4 design lowers byte-for-byte.
    array_iter_index_base: i64,
    // v5 ⑥ (D): interface declarations (OWNED clones — avoids threading the
    // unit lifetime) + the registry of elaborated interface INSTANCES
    // (FQ path → interface name) consulted by interface-port binding.
    ifaces: BTreeMap<String, ast::ModuleDecl>,
    /// Q-NAMERES S1: what each module-instantiation name of the unit `run` elaborates
    /// means (`lexscope/bind.rs`), bound once at `run`'s entry from the numbered unit ;
    /// the five instantiation reads ask it instead of the two maps' text keys. Empty
    /// until `run` (an Elaborator built alone reaches no instantiation read).
    nr: lexscope::Bindings,
    iface_insts: Keyed<String>,
    /// §3.b: the STATIC package routines framed inside an interface instance's
    /// window, carried from one instance to the next sibling of the SAME parent
    /// (key = the parent's instance path). See `iface_rtn_scope::StaticScopedCarry`.
    iface_static_scoped: ScopeKeyed<iface_rtn_scope::StaticScopedCarry>,
    /// ⓑ-breadth (§25.9): fully-qualified names of `virtual interface` handles, so
    /// the static binding assignment `vif = inst;` is skipped at statement lowering
    /// (the binding is resolved to a member alias at net-elaboration time).
    vif_handles: KeyedSet,
    /// v6 ②: symbol keys aliased through a modport whose direction is INPUT —
    /// writes through these names are loud (§25.5). Keyed at alias-copy time;
    /// empty unless a modport binding is live (zero steady cost).
    modport_readonly: KeyedSet,

    // ── v3 hierarchy state ──
    // `lex` holds the current scope: its private text `cur_prefix` (`lexscope::Scopes`,
    // an Elaborator field until LS2a) is the dotted instance path of the instance
    // currently being lowered ("tb", then "tb.dut", …). The symbol table is keyed by
    // the FQ name `cur_prefix + "." + local` (`Scopes::new_key`), so `tb.q` and
    // `tb.dut.q` never collide. Empty only transiently (the top is always given its
    // module name as the root path).
    lex: lexscope::Scopes,
    /// The NAME of the module whose body is being lowered — the key into
    /// [`Self::module_facts`]. Saved/restored around each `elaborate_instance`,
    /// like `cur_prefix`; empty outside a module body (an interface, a package).
    cur_module: String,
    /// Source range of the module or interface whose body is being elaborated — the
    /// text whose names bind at the instance mark (`lexscope::Mark::Inst`, the Elaborator's
    /// `inst_prefix` until LS3b). Saved/restored with `cur_module` around
    /// each `elaborate_instance` and interface instance, `None` outside both (a package,
    /// `$unit`). A §11.5.1 zero-width claim reads a width only when its text lies here
    /// (`edge_gate.rs`): an imported typedef's or a `$unit` routine's text is folded at
    /// the user's prefix, where its names may bind to another declaration.
    cur_module_span: Option<ast::Span>,
    /// The compilation unit of each module, when the design was merged from several.
    mod_cu: std::collections::BTreeMap<String, u32>,
    /// The compilation unit of the module (or interface) being elaborated.
    cur_cu: u32,
    /// Per-module static facts for resolving a HIERARCHICAL leaf's declared sign
    /// and width before the child instance exists (`expr_size_hier`). Built once
    /// from the AST in `run`, never mutated afterwards.
    module_facts: lexscope::NameMap<ModuleFacts>,
    // §11.4.12.1: a ZERO replication count is legal only as a direct operand of a
    // concatenation. The Concat arm sets this for a part whose AST kind IS
    // `Replicate` (nothing else), and the Replicate arm `mem::take`s it on entry —
    // before lowering its children — so the permission can never leak into a
    // nested position (an index inside a concat part is not a concat operand).
    repl_zero_ok: bool,
    // FQ param-name → const value, visible while lowering an instance scope.
    // Re-points the v1 free `const_eval_u32` SLOT so `[W-1:0]` folds to a width.
    params: Bound<Keyed<i64>>,
    /// V33-3 (DIAGNOSTIC ONLY): scoped key of every name bound as an enum LABEL →
    /// the NAME of the enum type that declared it. The subset of `params` that came
    /// from a `typedef enum {…}` rather than a `parameter`/`localparam`, plus the one
    /// fact the message needs beyond "it is a label": the type to tell the author to
    /// declare a variable of.
    ///
    /// ⚠️ Nothing in `params` records WHY a name is a constant, and two error sites
    /// need exactly that distinction: `LA.name()` and `pk::LA.name()` are enum-method
    /// spellings on a LABEL, and both used to be described as a different construct
    /// entirely (a hierarchical function call `u1.f(x)`, and a chained string method
    /// `s.substr(a,b).atoi()`). The receiver test the message arms had was
    /// `symbols.contains_key(…)` — NET-only — so a label, which is never a net,
    /// could not reach the enum-method arm at all.
    ///
    /// Deliberately **not** save/restored with `params`: the deferred hierarchical
    /// call resolver runs at the very END of elaboration, after every module's
    /// `restore_params` has already unbound its labels, so a scoped-and-unwound map
    /// would be empty exactly where the message is written. Keys are instance-scoped
    /// (`Scopes::new_key`, the deleted `fq`'s text), so an accumulating set cannot answer
    /// for a different scope's name, and
    /// it feeds a message only — never a value, a width, or a fold decision.
    enum_label_types: Keyed<String>,
    /// What the DECL-ORDER pre-pass bound for an enum label, so the pass that runs
    /// after the walk can check it bound the same thing.
    ///
    /// ⭐⭐ This map is the slice's soundness argument, and it exists because the
    /// argument I first shipped was wrong. Binding labels twice is only safe if the
    /// second binding is identical to the first — otherwise a consumer that folded
    /// BETWEEN the two passes keeps the first answer while everything after keeps
    /// the second, and one label has two values in one elaboration at exit 0. Two
    /// review lenses each measured that independently. The gate in
    /// `bind_enum_labels_of` removes the two mechanisms we know of (an unfoldable
    /// label value, an enum base whose width is not yet a fact); this map is what
    /// catches the ones we do not know of, by making the second pass VERIFY rather
    /// than silently overwrite. Keyed by the label's fully-qualified name.
    enum_label_prepass: Keyed<(i64, Option<u32>, Option<DeclRange>)>,
    // FQ param-name → (DECLARED width, signed), for params with a determinate
    // declared width (an explicit range or `integer`/`int`). A typed-param READ
    // materializes at THIS width — not the value-inferred 32 bits — so
    // `localparam logic [63:0] P = '1` is a 64-bit all-ones const, not `ffffffff`
    // (IEEE §6.20.2). Parallel-keyed to `params`; absent ⇒ value-inference.
    // elaborate-LOCAL (golden-neutral — only changes a typed param's const width).
    param_meta: Bound<Keyed<(u32, bool)>>,
    // FQ param-name → its DECLARED packed range `(lo, width, ascending)` — for a
    // NON-zero-LSB param (`localparam [15:8] P`), so a bit/part-select `P[15:12]`
    // normalizes its offset against the declared LSB like a net (the param twin of
    // the struct/interface `dbase`). `bind_param_range` inserts ANY declared range
    // (a zero-LSB one too) and clears it for an undeclared one, so an absent entry
    // means the classic `[N:0]`/zero-LSB raw offset OR a width that is not a declared
    // fact (RANGE-ABSENT, two meanings: `bound/mod.rs`). Written only in `bound/`. Parallel-keyed
    // to `param_meta`, resolved by the SAME walk (`walk_scopes_key`, as `walk_key_value_or_net`),
    // so the offset range can never drift from the value/meta lookups. elaborate-LOCAL.
    param_range: Bound<Keyed<DeclRange>>,
    // §2 🆕 M ⓒ: the PERSISTENT twin of `param_range` for a HIERARCHICAL select
    // (`u.N[7:4]` on `parameter [11:4] N`), written and cleared exactly where
    // `param_range` is (`bind_param_range` / `bind_param_value`) but never restored
    // out at an instance boundary — the same reason `param_meta` persists. Keyed
    // like `hier_params`; resolved by `hier_resolve`. elaborate-LOCAL.
    hier_param_range: Bound<Keyed<DeclRange>>,
    // N5: FQ param-name → RAW string literal for a `string`-typed / string-valued
    // parameter (`localparam string S = "abc"` and the untyped `localparam S = "abc"`).
    // A string param has NO i64 value, so it is kept out of `self.params` and stored
    // here; an Ident that resolves to such a param re-emits the SAME `StrUtf8` const
    // `parse_str_literal(raw)` would (so `S == "abc"` is byte-identical). elaborate-LOCAL.
    str_param_raw: Bound<Keyed<String>>,
    /// r19: a REAL-valued parameter/localparam, keyed FQ, holding the FOLDED f64.
    /// Mirrors `str_param_raw`'s side-map design: a real has no i64 value, so it is
    /// kept out of `params` and resolved before the numeric param path. Stores the
    /// VALUE, not the raw text — building raw text by concatenation manufactured
    /// non-grammar strings (`-(-1.25)` became `"--1.25"`), which `parse_real_literal`
    /// silently turns into 0.0.
    real_param_val: Bound<Keyed<f64>>,
    /// FQ keys of nets created by the v1 procedural block-local FLATTEN
    /// (`hoist_block_local_nets`) → the SOURCE SPAN of each declaring block.
    ///
    /// Such a net is one process's private variable published under the enclosing
    /// prefix's bare name, so it must not count as a scope shadow of an outer constant
    /// for readers OUTSIDE its block — inside a generate block its key differs from the
    /// module constant's, and treating it as a shadow made every other reader in that
    /// scope (a sibling `initial`, a continuous assign, an inner generate) resolve to
    /// one process's private variable.
    ///
    /// ⚠️ It DOES shadow for readers inside the block, which is what the plain set
    /// could not express: `localparam N = 7; initial begin : blk int N; N = 3;
    /// $display(N); end` printed 7 where iverilog prints 3, while a sibling `initial`
    /// reading `N` must still print 7 (both measured). The span range is the
    /// discriminator, and it is an ORDER-INDEPENDENT AST fact — the property ROADMAP §2
    /// asked for — so nothing here depends on how far elaboration has got.
    ///
    /// A `Vec` per key because same-named locals in DISJOINT blocks coalesce onto one
    /// flattened net (v1 flatten model): each range is one block that declares it.
    hoisted_block_local: Keyed<Vec<(u32, u32)>>,
    /// `repeat` SOURCE SPAN → the frame-local counter net reserved for it. See
    /// `reserve_frame_repeat_counters`; `lower_repeat` consumes it so a runtime count
    /// inside a suspendable task gets a per-activation counter instead of a shared
    /// module net.
    frame_repeat_cnt: BTreeMap<(u32, u32), BTreeMap<u32, u32>>,
    /// `case` SOURCE SPAN → the frame-local capture net reserved for its
    /// scrutinee. §12.5 evaluates a case expression once; the module-scope
    /// lowering captures it into a `$ia_tmp$` net, and a FRAME body cannot write
    /// a module net (`frame_write_lvalue` reaches only the activation window), so
    /// the capture has to live in the frame's own slot range. Reserved by
    /// `reserve_frame_case_tmps` and consumed by `hoist_case_scrutinee`, keyed by
    /// span for the same reason the counter above is: the two walks are two walks
    /// of one tree, and "the Nth case in each" drifts silently.
    frame_case_tmp: BTreeMap<(u32, u32), BTreeMap<u32, u32>>,
    /// §5.2 row 22: a concatenation-target assignment's SOURCE SPAN → the frame-local
    /// capture net its value is written through (`{a, b} = e` in a frame body becomes
    /// `tmp = e` plus one single-chunk write per target — `frame_write_lvalue` writes
    /// one chunk). Reserved by `reserve_frame_concat_tmps`, consumed by
    /// `split_frame_concat_write`, keyed and owner-checked like `frame_case_tmp`.
    frame_concat_tmp: BTreeMap<(u32, u32), BTreeMap<u32, u32>>,
    /// The written destination's SPAN of a delayed blocking assignment (`y = #3 e`) in an
    /// automatic task → the frame-local capture nets its value waits in (one for each copy
    /// the lowering writes of the statement that waits side by side). Reserved by `reserve_frame_captures`, consumed by
    /// `fresh_capture_for` (`held.rs`), keyed and owner-checked like `frame_case_tmp`.
    frame_capture: BTreeMap<(u32, u32), BTreeMap<u32, held::FrameCapture>>,
    /// WHICH frame's window the lowering is currently inside, as that frame's
    /// `base_net` — the second half of the key for the two span maps above.
    ///
    /// ⚠️⚠️ A span alone is NOT a key. One package routine's body is reserved
    /// under TWO frame keys (its bare name and `pkg::name`), so one `case` span
    /// owns two capture nets in two different windows. With a span-only map the
    /// second reservation overwrote the first and the first frame then lowered a
    /// write to a net outside its own window — E3009 on a design that merely
    /// IMPORTED the package, reported once per instance (P0, aes_top round-35).
    ///
    /// `None` outside a frame body. A class method is its own frame: it takes
    /// its own base, so it never borrows an enclosing frame's net.
    cur_frame_owner: Option<u32>,
    /// §4.5.248: the per-entry (`automatic`) block-local NAMES currently in scope
    /// during the Nets-phase hoist walk, so a NESTED block's STATIC initializer can be
    /// checked against an OUTER block's automatic (see
    /// `deny_static_init_reading_per_entry`). Pushed/popped around each block's stmts.
    per_entry_in_scope: lexscope::NameSet,
    /// §4.5.250: the `$sfmt_tmp$<n>` scratch nets the `$sformatf` hoist creates. They
    /// are written and read back within ONE statement sequence with no timing control
    /// between, so no other process can observe or clobber one — which is why the
    /// frame-call subset validator may treat a whole write to one as frame-local.
    /// §4.5.250: true while a FRAME FUNCTION body is being lowered. The `$sformatf`
    /// hoist is suppressed there — its temp is a module net, and the frame-function
    /// executor cannot write one (measured: the engine panics).
    frame_fn_lowering: bool,
    /// §4.5.252: true while lowering an expression that is GUARANTEED to be rendered by
    /// the format-aware evaluator (`format_args_str`) rather than the degenerate `eval`
    /// arm — the direct rhs of a string blocking assign, and a string `return`. Only
    /// there may a `$sformatf` lower as a plain expression node.
    sformatf_expr_ok: bool,
    // N6: FQ name of a FIXED `string` ARRAY (`string files[0:1]`) → (lo, hi, element
    // net ids in index order). A string is heap-backed with no packed width, so a fixed
    // array desugars to N scalar `NetKind::String` element nets; `files[K]` (CONST K)
    // resolves to the K-th net (read + write + `.method()`). A RUNTIME index / dynamic
    // (`string s[]`) / init-pattern is loud (correct-or-loud). elaborate-LOCAL.
    string_array_elems: Keyed<(i64, i64, Vec<u32>)>,
    // T1: DynArray net id → declared GEOMETRY, for a FIXED string array that was
    // ROUTED to the dynamic representation (`string s[n]`, `string s[1:3]`,
    // `string s[3:1]`, `string s[2][2]` … at a scope that runs the t0 var-init flush).
    // The routing is what gives a fixed string array a RUNTIME index and `foreach`,
    // which the per-element-net form above cannot express (the index would have to
    // select among N distinct nets).
    //
    // Membership means "fixed-size storage that merely happens to be dyn-backed", so
    // `new[]` on it stays LOUD — a fixed array is not resizable, and without this the
    // routing would turn today's honest reject into a SILENT resize. elaborate-LOCAL
    // (the engine only needs `string_elem_dyn_nets`, which the routed net also joins).
    fixed_string_dyn: BTreeMap<u32, StrArrayGeom>,
    // T1: FQ name of a routed fixed string array → its DynArray net. The net is
    // registered under a MANGLED name (`<name>$sad`), never the declared one, so the
    // bare name stays FREE in the module namespace — exactly as the per-element-net
    // form leaves it free by storing elements as `<name>$sae$<i>`.
    //
    // That is load-bearing, not cosmetic: v1 flattens block-locals onto module nets by
    // BARE NAME, so putting the array on its own name made a block-local `logic [7:0]
    // sa` collide with a module `string sa[2]` and hit the dynamic-storage collision
    // reject — two designs iverilog runs, and vita ran correctly before the routing,
    // went loud. Keeping the name free restores that namespace exactly.
    fixed_string_dyn_key: Keyed<u32>,
    // PERSISTENT FQ param-name → value, NEVER restored (unlike `params`). Lets a
    // post-elaboration hierarchical READ (`dut.WIDTH`) fold to the sibling
    // instance's param value. Out-of-band (golden-free).
    hier_params: Bound<Keyed<i64>>,
    // Family D (r17): PERSISTENT FULLY-QUALIFIED `<instance-path>.<fname>` → per-instance
    // FuncId, NEVER restored. Only HIER-CALLABLE framed functions (input-only scalar
    // formals, non-string return) are registered — a call resolving to anything else
    // finds no entry → loud (correct-or-loud). Lets a hierarchical call `u1.f(x)` bind to
    // the callee instance's FuncId (which already baked in that instance's nets/params).
    // Reused by `hier_resolve` (the §23.6 commit-to-scope walk) exactly like `symbols`.
    hier_funcs: Keyed<u32>,
    // Family D (r18): the TASK twin of `hier_funcs` — PERSISTENT `<inst-path>.<tname>` →
    // per-instance frame-TASK FuncId. Only HIER-CALLABLE framed tasks (input-only scalar
    // formals) are registered; a hier task enable `u1.tk(x)` resolves through this via
    // `hier_resolve`. An out/inout/array/string formal or a non-framed (static) task gets
    // no entry → loud (correct-or-loud).
    hier_tasks: Keyed<u32>,
    // §4.5.200: task NAMES that appear as the target of a hierarchical enable (`u1.tk(...)`
    // — the last segment of a 2+-segment `UserTaskCall`) ANYWHERE in the design. Such a task
    // must be FORCE-FRAMED (`build_task_frame_set`): a STATIC (non-automatic) task is
    // otherwise inlined and has no per-instance FuncId for the §4.5.197 hier defer/resolve
    // to bind, so a hier call to it stays loud. Collected ONCE (pre-scan in `run`) before any
    // per-module framing; frame ⊇ inline (§4.5.198/199) means force-framing never regresses
    // the task's LOCAL callers, and name-based over-collection is harmless. NEVER restored.
    hier_called_task_names: std::collections::BTreeSet<String>,
    // §3 ⑤ⓖ: the names of every function in the design whose return type has more than
    // one packed dimension (`md_return.rs`). Collected ONCE at the start of `run`; a
    // select on a call of one of these names is loud. NEVER restored.
    md_return_fns: std::collections::BTreeSet<String>,
    // §3 ⑤ⓗ: per module definition, the spans of its generate-block `typedef enum`s
    // whose labels bind (`gen_enum.rs`) — keyed by the definition as well, since a span
    // is an offset into its own compilation unit. Filled per definition in `run` before
    // any instance. NEVER restored.
    gen_enum_carried: BTreeMap<String, std::collections::BTreeSet<(u32, u32)>>,
    // §3 ⑤ⓙ: per module / interface definition, the names a top-level generate condition
    // holding a string literal may read (`cond_names.rs`) — a question about the source,
    // filled per definition in `run` beside `gen_enum_carried`. NEVER restored.
    cond_census: lexscope::NameMap<cond_names::CondCensus>,
    // §4.5.201: per hier-callable frame-TASK FuncId, the declared port DIRECTIONS (parallel
    // to the formals). `resolve_deferred_hier_task_call` reads it to route each deferred arg
    // to an in-bind (input/inout copy-in) and/or an out-bind (output/inout copy-out) — the
    // direction is unknown at the call site (the callee instance isn't elaborated yet).
    hier_task_port_dirs: BTreeMap<u32, Vec<ast::PortDir>>,
    // §3.b: the PROCESSES that reach a body-writing function through a hoisted
    // hierarchical call, per callee FuncId, `(proc, is always_comb)`. The multidriver
    // scan is per module and by name, so it cannot see a driver that reaches the
    // child's net through an instance path; `resolve_deferred_hier_func_call_one`
    // applies Rule B's `always_comb` × `always_comb` pair here instead (measured:
    // verilator MULTIDRIVEN, and the two oracles disagree on the value). EMPTY for
    // any design without such a call.
    hier_body_write_callers: BTreeMap<u32, Vec<(u32, bool)>>,
    // …and the callees that pair has already refused (one diagnostic per callee).
    hier_body_write_refused: std::collections::BTreeSet<u32>,
    // `defparam top.u.N = 7;` overrides, keyed by the FULLY-QUALIFIED target
    // instance path → [(param-name, const value, fill)]. Collected in pass 7 (when
    // the parent's FQ prefix is current) and consumed by the child's `bind_params` in
    // pass 8 — so the override is registered before the child binds. v1 supports a
    // DIRECT-child `inst.param` only (deeper paths / non-const values are loud).
    //
    // See `DefparamOverride` for why the entry carries a fill literal verbatim beside
    // its fold: `defparam u.K = '1` installed `0000_0000_ffff_ffff` in a 64-bit
    // parameter while `#(.K('1))` on the same declaration installed all ones —
    // silently, in one design.
    defparams: ScopeKeyed<Vec<DefparamOverride>>,
    // module names on the active instantiation path — the recursion cycle guard.
    inst_stack: Vec<String>,
    // Instance id of the instance whose body is currently being lowered. Set in
    // `elaborate_instance` step (2) (saved/restored like `cur_prefix`), so a
    // child instance created from *inside* a generate block (`elaborate_generate`
    // → `lower_gen_module_item`) can record the correct `Instance.parent` without
    // threading the id through every generate-walk call.
    cur_inst: u32,

    // ── user function/task inlining (SD2 inline path) ──
    // name → def (OWNED clone), populated per-module from ModuleItem::Func/Task in
    // `elaborate_instance` BEFORE lowering that module's logic. Cleared/restored
    // per instance scope so a child module never sees a parent's functions by bare
    // name (matches the per-instance net isolation of `walk_scopes_key`). Cloning the
    // small defs sidesteps threading an AST lifetime through the whole driver; the
    // tables are point-queried only (BTreeMap), never iterated into arena order.
    func_table: BTreeMap<RtnKey, RtnEntry<ast::FunctionDef>>,
    // §4.5.186 constant-function evaluation: the SAME per-module function defs as
    // `func_table`, but populated EARLIER (before the module's parameter fold) so a
    // `localparam W = f(N)` can interpret `f` at compile time (`func_table` itself is
    // populated in pass 3.5, AFTER the param fold in pass 3). Saved/restored per
    // instance scope alongside `func_table`.
    const_func_table: BTreeMap<String, ast::FunctionDef>,
    /// §2 🆕 L ⓦ: the package a `const_func_table` entry was IMPORTED from (absent =
    /// the module's own function), so its body folds in that package's constant
    /// scope rather than the importer's. Saved/restored with `const_func_table`.
    const_fn_pkg: BTreeMap<String, String>,
    /// The package whose function body the constant interpreter is running, if any
    /// (`eval_const_call`): a bare name inside it resolves to the PACKAGE's sibling
    /// function or constant, never to the calling module's same-named one, and a
    /// name the package does not declare stays unbound (loud).
    const_call_pkg: std::cell::RefCell<Option<String>>,
    /// §4.5.589: whose routine text is being folded (`decl_scope.rs`) — the window a
    /// bare constant or callee probes first, in the window half of a split.
    decl_arm: std::cell::RefCell<decl_scope::DeclArm>,
    /// §4.5.589: which half of a `decl_split` is running.
    decl_phase: std::cell::Cell<decl_scope::DeclPhase>,
    /// §4.5.589: the owned routines whose HEADER is being folded, innermost last —
    /// the re-entry guard's stack.
    decl_hdr: std::cell::RefCell<Vec<std::rc::Rc<decl_scope::DeclWin>>>,
    /// §4.5.589: a header re-entered in a window half; the splits around it keep PRE.
    decl_reentered: std::cell::Cell<bool>,
    /// §4.5.589: one window per owned routine `(package, name, kind)`, so its declared-name
    /// set is computed once.
    decl_wins: decl_scope::DeclWins,
    task_table: BTreeMap<RtnKey, RtnEntry<ast::TaskDef>>,
    // The package a routine in `func_table`/`task_table` was DECLARED in, when it got
    // there through an import. A routine's body must resolve in its own declaring
    // scope (IEEE 1800 §26.3) but vita lowers every body with the caller module's flat
    // tables live, so this side map is how a body recovers its package: it is what
    // `lower_frame_func_body` consults to inject same-package constants for a routine
    // whose frame key is a bare name (an explicit `import p::f;` — the `pkg::name`
    // frame key of a `p::f()` call already carries it in the key). Saved/restored with
    // `func_table`.
    rtn_pkg: BTreeMap<RtnKey, String>,
    // IEEE 1800-2017 §27.3: the GENERATE scope a routine in `func_table`/`task_table`
    // was declared in, keyed by that routine's table key. Twin of `rtn_pkg`, and the
    // marker that a key is generate-scoped at all (a module routine has no entry).
    //
    // Key grammar is `<scope-relative-to-the-module>$<bare>` — `g[0]$f`, `gl[1]$h`,
    // `g[0]$inner[0]$f`. The separator is `$` and NOT `.` on purpose: every scope walk
    // in `scope.rs` splits a prefix on `.` and stops the outward walk at a segment that
    // is neither `label[idx]` nor `$func$…`/`$itask$…`/`$blk$…`, so a `.` inside the
    // key would end the walk at the bare name and cut a frame body off from its own
    // module's nets. `::` is taken (`rtn_key_pkg` reads it as a package).
    //
    // The VALUE is the absolute declaring prefix (`t.u.g[0]`), which is what
    // `lower_frame_funcs` restores around the reserve+lower of that body (so it reads
    // the generate scope's nets and its iteration's genvar) and what `frame_path`
    // spells for `%m`. Saved/restored with `func_table`.
    rtn_decl_scope: BTreeMap<RtnKey, ScopeRef>,
    // The GENVAR bindings in force where a §27.3 generate-scoped routine was
    // registered, keyed like `rtn_decl_scope`: `[(t.u.i, 1)]` for the `gl[1]`
    // iteration. A genvar binding is transient — it lives only for the duration of
    // the generate walk that unrolls the loop — but a frame body is lowered LATER
    // (instance.rs step 6.5), so `function … h = v + 8'(i);` inside a generate-for
    // resolved `i` against nothing and reported an undeclared net. Replayed by
    // `with_rtn_decl_scope` around that body's reserve+lower, which is what gives
    // each iteration's copy its own value. Saved/restored with `func_table`.
    rtn_decl_genvars: BTreeMap<RtnKey, Vec<(NewKey, i64)>>,
    // The genvar bindings the generate walk currently has in force, innermost last.
    // Opened and stepped by the generate-for arm, so a registration inside an
    // iteration's body copies out that iteration's values ; `with_rtn_decl_scope`
    // exchanges them for the routine's own.
    gen_genvars: Vec<OpenGenvar>,
    // The declaring package of the routine whose BODY is being lowered right now
    // (a stack — a package routine may call another). `resolve_rtn_key` consults it
    // so a bare callee inside that body finds its own package's sibling (injected as
    // `pkg::name`) before anything the importing module happens to call the same
    // thing. Empty for ordinary module routines, so every other design is unaffected.
    // Each entry also carries the routine's OWN declared names, so a bare name the
    // routine does not declare binds to the package's variable or constant before
    // the caller's scope (`pkg_body_scope.rs`).
    cur_rtn_pkg: Vec<pkg_body_scope::RtnPkgScope>,
    // Earliest DECLARATION position (byte offset in the expanded buffer) of every
    // bare net/variable name this module declares at module scope; ports and header
    // params get 0 so they are never "later". IEEE 1364-2005 §3.5 / IEEE 1800 §6.10
    // key implicit declaration on "has not been declared PREVIOUSLY in the scope",
    // i.e. a variable used above its declaration is not declared at all — iverilog
    // rejects every shape of it. vita lowers by pass (all nets, then all bodies), so
    // the name resolved anyway and the design ran with no diagnostic at all. This map
    // is the only ordering information elaboration keeps; `resolve_net` is where it
    // is spent. Saved/restored per module, and swapped with the routine tables around
    // `wire_ports` (a port connection is a PARENT expression).
    decl_pos: lexscope::NameMap<u32>,
    // Source range of the module `decl_pos` was gathered from. A use position is only
    // comparable against it if it came from the SAME text: `.*` expands to paths that
    // reuse the CHILD module's port identifiers, whose spans sit wherever that module
    // was written — comparing those against this module's declaration positions
    // reported every implicitly connected port. Gate on the range and the whole class
    // of cross-module span leakage is closed at once.
    decl_pos_range: (u32, u32),
    /// Names this module declares inside a PROCEDURAL block — see
    /// `gather_block_local_names`. Excluded from the use-before-declaration check
    /// because the flatten model puts them on the module key.
    decl_block_locals: lexscope::NameSet,
    // Parameters WIDER than the i64 constant domain, held as their full bit pattern.
    // `const_eval_in_scope` is i64-only (`const_eval_i64_lit` refuses any literal with
    // a set bit above word 0), so `localparam logic [255:0] K = 256'h00112233…;` was
    // E3009 on a value that is perfectly known — the AES-256 key case from the aes_top
    // report. The boundary is the VALUE, not the declared width: `256'h1` always
    // folded. Deliberately NOT registered in `params`: a >64-bit name used as a width,
    // a bound or a generate condition must stay LOUD rather than silently truncate to
    // its low 64 bits, so only the expression reader consults this.
    wide_param_bits: Bound<Keyed<ir::ConstVal>>,
    // R5-B: names of FRAME functions that have an output/inout formal. A call to
    // one carries copy-out (like a task) plus a return value, so it is lowered as a
    // `Terminator::Call` (statement context) via `emit_frame_func_out_call` rather
    // than a pure `Expr::Call`. EMPTY for any design without such a function, so the
    // hoist pre-pass in `lower_stmt` is skipped and all other code is byte-identical.
    inout_func_names: std::collections::BTreeSet<RtnKey>,
    // §3.b: names of FRAMED functions whose own body writes a MODULE net
    // (`func_body_writes_outside_name`). Filled from the AST in `lower_frame_funcs` BEFORE
    // any body is lowered — a caller is lowered before its callee whenever its name sorts
    // first, so a decision taken from lowered blocks would not exist yet. Read by
    // `lower_frame_func_body` (to let `classify_frame_body` accept the write) and by
    // `emit_frame_call` (to refuse a call the hoist could not turn into a statement).
    // EMPTY for any design without such a function, so every other design is byte-identical.
    body_write_func_names: std::collections::BTreeSet<RtnKey>,
    // §3.b, the per-FuncId twin of `body_write_func_names`, and it has to be a SECOND
    // record rather than a lookup: the name set is per-MODULE (rebuilt by each
    // `lower_frame_funcs`, saved/restored in `elaborate_instance`), while a HIERARCHICAL
    // call `u.fw(3)` is resolved by `resolve_deferred_hier_call` after every instance is
    // gone from the stack — with only a FuncId in hand and the child module's name set
    // already restored away. FuncIds are global and never reused, so this one is filled
    // (in `lower_frame_func_body`, where the name and the id are both in scope) and never
    // cleared. EMPTY for any design without a body-writing frame function.
    body_write_fids: std::collections::BTreeSet<u32>,
    // §3.b: does ANY module in the design declare a function whose body writes a module
    // net (`facts_have_body_write_funcs`)? The gate that lets the hoist pre-pass in
    // `lower_stmt` run for a HIERARCHICAL call to one — `inout_func_names` is the
    // CALLING module's own set and cannot see a callee in a child module. Design-wide
    // and read-only; false for every design without such a function (byte-identical).
    hier_body_write_present: bool,
    // §4.5.179: names of FRAMED functions with an `input` dynamic-array formal (the set
    // §4.5.177 blesses on the direct-rhs `x = f(arr)` path). A call to one BURIED in a
    // larger expression (`$display(f(a))`, `r = f(a)+1`, `if (f(a) > 0)`) is hoisted to a
    // temp `__t = f(a)` — itself a direct-rhs blocking assign that re-triggers §4.5.177's
    // snapshot marker. EMPTY for any design without such a function → the hoist pre-pass in
    // `lower_stmt` is skipped and all other code is byte-identical.
    dyn_formal_func_names: std::collections::BTreeSet<RtnKey>,
    // Named SVA declarations (Phase-3 named-SVA slice): bare name → decl, collected
    // per-instance like func_table/task_table (saved/restored so siblings don't
    // inherit). Kept SEPARATE from the net symbol table so a net and a sequence of
    // the same name coexist — only the assert-property-instance position and
    // `expand_sequence`'s bare-ident leaves consult these (the func/task-name
    // namespace precedent). Inlined at use sites → pure IR-0, golden untouched.
    seq_table: BTreeMap<String, ast::SeqDecl>,
    prop_table: BTreeMap<String, ast::PropDecl>,
    /// SVA-REST `let NAME [(formals)] = expr;` declarations, inlined at use sites
    /// (the named-sequence precedent). Pure IR-0.
    let_table: BTreeMap<String, ast::LetDecl>,
    /// The `Const` expr ids lowered from an UNSIZED based literal whose leftmost
    /// digit is x/z (`'bx1`, `'h?`). §5.7.1 pads such a literal with that x/z to the
    /// width of the expression containing it, and the `Const` cannot say so: it is
    /// 32 bits like `32'bx…x1`, which zero-extends. Recorded where the literal is
    /// lowered, so the wildcard builder reads the fact through every route that
    /// delivers the same node — a parenthesis, a `let` body — not from the source
    /// text in front of it. The arena is append-only, so an id never changes owner.
    unsized_xz_lits: BTreeSet<u32>,
    // Recursion guard for named-sequence inlining (separate from `inline_stack`,
    // which is empty by the time SVA checkers materialize, but a dedicated stack
    // keeps SVA correctness independent of func/task inline state).
    sva_inline_stack: Vec<String>,
    /// SEQ-DEPTH: live `expand_sequence` recursion depth, capped so a pathological
    /// 35k-deep nested `##`/`[*]` sequence is a loud reject, not a stack overflow.
    sva_seq_depth: u32,

    // ── N7 class/OOP ──
    // All declared classes, name → resolved metadata. Built by a whole-design
    // prescan (forward-reference safe, like seq_table) before any lowering, so a
    // class used before its textual decl still resolves. `class_order[id]` is the
    // inverse (stable class_id → name), keeping the engine sidecars (layouts/
    // vtable, indexed by id) aligned.
    class_table: BTreeMap<String, ClassInfo>,
    class_order: Vec<String>,
    // A class-handle NetId → its declared (STATIC) class name. Drives `obj.field`
    // / method resolution (the layout + method set come from the static type;
    // virtual dispatch refines to the dynamic type at run time).
    net_class: BTreeMap<u32, String>,
    // While lowering a method body: the `this` handle net + its class name, so a
    // bare field / `this.field` resolves against the enclosing object.
    cur_this: Option<(u32, String)>,
    // While lowering a method/function body: `(Some(return-var net) | None for a
    // void task, exit BB)`. A `return [expr]` assigns the return var and jumps to
    // the exit block. `None` outside any method body (a stray `return` is loud).
    cur_return: Option<(Option<u32>, BlockId)>,
    // Frame-local discard slot for the method body currently lowering (the net a
    // nested void call writes its result into). `None` in a process body, where a
    // fresh module net is used instead.
    cur_discard: Option<u32>,
    // True while lowering a FRAME function/task/method body — executed by
    // `run_frame_call`, which cannot honor the interpreter's sys-read StmtEffect.
    // A bare `$sscanf`/`$fscanf`/`$fgets`/`$fread` in such a body must NOT route
    // through `emit_discarded_call` (it would loud-reject on the module discard
    // net, or silently no-op); it keeps the pre-existing `lower_systask`
    // (warn+skip) path. `false` in a process body AND an INLINE task body (both
    // lowered into the process statement stream, where the sys-read DOES execute).
    in_frame_body: bool,
    // §6.21/§13.4.1: the DEFAULT lifetime of the frame subroutine currently being
    // lowered (`FuncMeta.is_automatic`). A body declarator's EFFECTIVE lifetime is
    // `NetVarDecl.lifetime` when it carries an explicit `automatic`/`static`, else
    // this. `emit_frame_local_inits` needs it at every nesting depth, including the
    // nested-block call from the `Stmt::Block` arm, so it is a field and not an
    // argument. Meaningless (and `false`) outside a frame body.
    frame_body_auto: bool,
    /// §6.21: per-frame ONCE flag net, keyed by the frame's `base_net` owner. Present
    /// only for a frame that owns a static declarator with an initializer
    /// (`reserve_frame_static_guard`); read by `emit_frame_static_prologue`.
    frame_static_guard: BTreeMap<u32, u32>,
    /// The declarators whose initializer `emit_frame_static_prologue` ACTUALLY emitted in
    /// the current frame body, keyed by the declared name's `span.lo` (unique per source
    /// declarator). `emit_frame_local_inits` skips exactly this set — a MEMBERSHIP test, not
    /// a second evaluation of the admission predicate.
    ///
    /// It has to be membership. The predicate resolves NAMES, so it answers differently
    /// under different prefixes, and the prologue and the per-activation emitter do not
    /// always run under the same one; when they disagreed, a declarator was claimed by
    /// NEITHER and its initializer was silently never lowered. With a set, whatever the
    /// prologue did not emit the per-activation emitter emits, by construction.
    ///
    /// Empty outside a frame body. While an INLINED static task's body is lowered it holds that
    /// task's static declarators, whose initializers ran before any process started
    /// (`rtn_store.rs`) ; the others start at their block's entry (`start_auto_locals`), or at the first
    /// call (`first_call`).
    frame_hoisted_decls: BTreeSet<u32>,
    /// The variables of the automatic frame task being lowered that a `fork` block of its own
    /// declares and that start where control enters the fork, by declarator
    /// (`fork_locals::started`).
    frame_fork_locals: BTreeSet<u32>,
    /// The nets of the frame variables that start anew at each entry of their block
    /// (`loop_locals.rs`). It only grows, over all the bodies of the elaboration.
    frame_restarts: BTreeSet<u32>,
    /// The `automatic` locals of the static task whose body is being lowered into its caller, by the
    /// offset of the name (`inline_task_locals.rs`, `auto_locals`). Empty outside such a body.
    inline_autos: BTreeMap<u32, bool>,
    /// The static tasks whose automatic locals start anew at each entry (`auto_calls.rs`).
    auto_rules: auto_calls::Rules,
    /// What runs the calls of such a task from one place ([`Self::runner_number`]).
    runners: BTreeMap<(u32, String), Vec<auto_calls::Runner>>,
    /// What runs the statement that is being lowered.
    runner: auto_calls::Runner,
    /// Resolved symbol keys, inside the frame being lowered, that a STATIC initializer
    /// may NOT read if it is to be hoisted to the once-only prologue: every FORMAL
    /// argument of this frame, plus (transitively) every frame local whose own
    /// initializer was declined. A formal has no value until a CALL binds it, so an
    /// initializer reading one is not a once-only value at all. Empty outside a frame
    /// body and for a frame with no hoisted initializer.
    frame_nonhoistable: KeyedSet,
    // §4.5.177: set ONLY while lowering the rhs of a blessed direct-rhs call
    // `x = f(dynarr)` at module-process level — where `lower_stmt` has already emitted the
    // `handle_copy` snapshot marker that fills the callee's dyn-array formal heap slot.
    // `emit_frame_call` binds a function's `input` dyn-array formal ONLY when this is set;
    // every other call context (nested in a bigger expr, inside a `&self` subroutine body,
    // etc.) has no marker → the formal would read empty → loud (correct-or-loud by
    // construction: no marker ⇒ no support).
    dyn_formal_call_ok: bool,
    // Frame-local nets that came from an UNPACKED-array decl (`reg [7:0] mem [0:3]`).
    // These reserve as a 1-elem net (the array is outside the frame-call subset), so a
    // `mem[k]` select mis-lowers to a bit-select of that 1-elem net — `validate_frame_
    // body` must keep rejecting any such select/write (EXT2-H allows part-selects of a
    // genuine scalar, NOT a collapsed array). Elaborate-transient (not a Sidecar).
    // The value is the declared name; a task that never uses it drops the entry
    // (`forget_unused_array_locals`).
    frame_array_local: std::collections::BTreeMap<u32, String>,
    // §13.3 UARR: nets that are an unpacked-array FUNCTION FORMAL lowered as an
    // md-packed frame slot (`input logic [63:0] words [0:7]` → `[7:0][63:0]`) → its
    // classified `ArrayFormal` shape. A WHOLE read of such a formal (`arr` not
    // `arr[i]`) would return the flat vector — silently wrong for a scalar context —
    // so the whole-name read choke point loud-rejects it (only element reads `arr[i]`
    // are supported). The shape is retained so a SIBLING array-formal ACTUAL (round-7
    // UARR2: `f(a,i)` forwarding `f`'s own formal `a` to `g`) can pass the whole
    // md-packed value through when the caller/callee formals match. Elaborate-transient.
    frame_arr_formal_meta: std::collections::BTreeMap<u32, ArrayFormal>,
    // Sidecar accumulators (drained into `Sidecars`):
    class_handle_nets: std::collections::BTreeSet<u32>,
    class_new_sites: std::collections::BTreeMap<u32, u32>,
    class_vtable: Vec<Vec<u32>>,
    class_calls: std::collections::BTreeMap<u32, (Option<u32>, u32)>,
    class_field_widths: std::collections::BTreeMap<u32, (u32, bool)>,
    /// Hierarchical placeholder ExprId → the declared shape the downward
    /// declaration walk answered when it was created (`hier_leaf_shape.rs`).
    /// Elaborate-transient: every entry is verified against the resolved net /
    /// function by the deferred-hierarchy passes.
    hier_placeholder_shape: std::collections::BTreeMap<u32, HierLeafShape>,
    /// How far `canonical_self_width`'s placeholder scan has got. Everything below
    /// it is known placeholder-free FOREVER: a resolved node is never turned
    /// back into a `POISON_*` placeholder (the deferred-hierarchy passes only
    /// ever patch a placeholder INTO a resolved node), so "clean" is permanent
    /// and the scan is amortized across the whole elaboration instead of being
    /// re-run per indexed select. Measured: without it picorv32 paid 4.3%.
    selfw_scan: u32,
    /// Visit stamps for `collect_subtree_postorder`, one per ExprId, bumped per
    /// query. A shared subexpression (`x+x`, and every level above it) would
    /// otherwise be walked once per path — exponential in the nesting depth,
    /// which is why the walk used to carry a node budget instead. A budget is a
    /// cliff; this is not.
    selfw_seen: Vec<u32>,
    selfw_seen_gen: u32,
    /// Scratch for `canonical_self_width`'s PROVISIONAL path (§4.5.310) — reused
    /// across calls so a design with a hierarchical reference does not allocate
    /// an arena-sized buffer per indexed select. Only the queried subtree's ids
    /// are meaningful in it; every other slot is stale by design.
    selfw_scratch: Vec<sim_ir::selfwidth::SelfWidth>,
    /// Memo for `index_self_signed` (§4.5.309) — one `SelfWidth` per ExprId,
    /// filled forward and never invalidated, because an expression's
    /// self-width cannot change once it is pushed.
    selfw_cache: Vec<sim_ir::selfwidth::SelfWidth>,
    // N7-REST B-CRV final: per-call inline `randomize() with` constraints, pushed
    // (and indexed) as each `obj.randomize() with {…}` is lowered.
    randomize_with: Vec<RandWithCall>,
    // SVA-REST assertion control: StmtIds of synthesized assertion-fire reports +
    // `$assertoff/on/kill` control sites. `in_assert_synth` is true while a
    // synthesized SVA checker body is lowering, so each fire `$error`'s StmtId is
    // captured into `assert_fire`.
    assert_fire: std::collections::BTreeSet<u32>,
    assert_ctl: std::collections::BTreeMap<u32, u8>,
    in_assert_synth: bool,
    // `assert_item_gate.rs`: the module-item deferred assertions and the
    // assertion-control calls this elaboration lowered (spans, with the call's name).
    deferred_assert_items: Vec<ast::Span>,
    assert_control_calls: Vec<(String, ast::Span)>,
    // N4 clocking: source NetIds to snapshot in the preponed buffer + marked
    // commit-handler ProcId → [(holding_net, source_net)]. `clocking_events` maps a
    // clocking-block name to its clocking event so `@(cb)` lowers to `@(clk)`.
    clocking_inputs: std::collections::BTreeSet<u32>,
    clocking_commit: std::collections::BTreeMap<u32, Vec<(u32, u32)>>,
    /// N4 clocking output pairs collected per-clocking-block commit proc.
    /// Flushed into `SimOpts::clocking_outputs` at elaboration end.
    clocking_outputs: std::collections::BTreeMap<u32, Vec<(u32, u32)>>,
    /// S1 gate/assign rise·fall·turnoff delay: cont-assign index → (rise, fall,
    /// turnoff). Populated only when the folded values are not all equal.
    ca_delays: std::collections::BTreeMap<u32, (u32, u32, u32)>,
    /// S1 RUNTIME structural delay: cont-assign index → `(rise_eid, fall_eid,
    /// toff_eid, time_mult, prec_mult)`. Populated ONLY when the delay's FIRST
    /// value does not const-fold, i.e. exactly where `fold_ca_delay` used to
    /// hand the engine a silent no-delay. `toff_eid` is `None` for the 1- and
    /// 2-value specs, where the turnoff is `min(rise, fall)` of the RUNTIME
    /// values. The multipliers are the DECLARING module's, because a
    /// continuous assign has no process whose `cur_time_mult` the engine could
    /// read at the scheduling point.
    ca_delay_exprs: std::collections::BTreeMap<u32, (u32, u32, Option<u32>, u64, u64)>,
    /// The cont-assigns whose uniform delay is `Some(0)` because a
    /// SCOPE-resolved rise folded to zero (`#(ZERO_PARAM)`). Read by
    /// `demote_runtime_delay_on_resolved_nets` alone: on a resolved net such an
    /// assign keeps its pre-slice no-delay shape (the delayed lane cannot drive
    /// one), everywhere else it is a `#0` assign. Elaboration-local.
    ca_zero_scope: std::collections::BTreeSet<u32>,
    clocking_events: std::collections::BTreeMap<String, ast::Sensitivity>,
    /// This module's `default clocking` event (IEEE 1800 §14.12), or `None`.
    /// MODULE-LOCAL: `lower_clocking_blocks` clears it alongside `clocking_events`,
    /// and the only reader (`materialize_sva_checkers`) runs later in the SAME
    /// `elaborate_instance`, so it can never leak a sibling module's clock.
    default_clocking: Option<ast::Sensitivity>,
    /// This module's `default disable iff (expr)` (IEEE 1800-2017 §16.15), or `None`.
    /// MODULE-LOCAL for the same reason as `default_clocking` and cleared beside it.
    default_disable_iff: Option<ast::Expr>,
    /// Holding NetIds of clocking INPUTs (`cb.sig`) — read-only; an lvalue write
    /// to one is loud (you cannot drive a clocking input, §14.3).
    clocking_hold_nets: std::collections::BTreeSet<u32>,
    /// `clocking_hold_nets` → the source spelling (`cb.sig`), for the diagnostic. The
    /// message used to hardcode "`cb.sig`" whatever the design called it, which points
    /// at a name that is not in the source.
    clocking_hold_names: std::collections::BTreeMap<u32, String>,
    /// ENG-1b: clocking items that got no holder (a string, a queue, a dynamic or
    /// associative array, an unpacked array): no `cb.x` alias exists, and a use of the
    /// name is refused with the recorded text (`held.rs`).
    clk_refused: Vec<ClkRefused>,
    /// ENG-1b: capture temps whose destination is a deferred hierarchical write,
    /// verified when the write resolves (`held.rs`).
    deferred_captures: Vec<DeferredCapture>,
    /// R17: NetIds created by FLATTENING an `automatic` procedural block-local into
    /// the module namespace. IEEE 1800 §23.9 forbids a hierarchical reference to an
    /// automatic variable — it has no static address to name — but v1's flatten gives
    /// it one, so `other.tb.a` silently resolved to the block-local's net and read or
    /// wrote per-entry storage from outside. Measured: iverilog rejects the same
    /// program ("Hierarchical reference to automatically allocated item"), vita printed
    /// the poked value. Elaborate-local (never serialized).
    automatic_local_nets: std::collections::BTreeSet<u32>,
    /// A2a: NetIds of DESUGARED array parameters (`localparam int RHO[0:4] =
    /// '{…}` — stored as an ordinary variable array) → the source name. Any
    /// write to one (assignment / force / $readmem / SYS-READ dest / task
    /// output actual) is a loud error: a parameter is an elaboration constant
    /// and must never be silently mutable. Elaborate-local (never serialized).
    const_param_nets: std::collections::BTreeMap<u32, String>,
    /// GAP-G: fq name of a DESUGARED 1-D unpacked array parameter (`localparam
    /// int ROT[0:3] = '{0,1,3,5}`) → its const-folded element values, in
    /// declared index order. Populated when the const-param net is created (its
    /// `'{…}` init elements are all foldable scalars); lets `const_eval_in_scope`
    /// fold an element read `ROT[i]` in a constant context — e.g. a generate-scope
    /// `localparam R = ROT[g]`. A multi-dim / non-foldable array is simply absent
    /// (its element reads stay loud — correct-or-loud). Elaborate-local only.
    array_const_vals: Keyed<Vec<i64>>,
    /// §3 ⑤ ⓔ: the geometry twin of `array_const_vals` (element declared range,
    /// count, packed-dimension count), recorded at the SAME capture site for the
    /// SAME keys — what a select of an element, its bits in a concatenation and
    /// `$size(A)` need beyond the values. Elaborate-local only.
    array_const_meta: Keyed<ArrayConstMeta>,
    /// GAP-G (round-4): package name → (const array parameter name → element
    /// values), the package-scope twin of `array_const_vals`. A package array
    /// param (`package p; localparam int ROT[0:3]='{…}`) lowers to a `$pkg$p`
    /// net, so its elements are not in the module-scope `array_const_vals`;
    /// captured here during `elaborate_package` so a const read of an element
    /// folds whether the array is named by an explicit `p::ROT[i]` or by a bare
    /// `ROT[i]` made visible via `import p::*`. Same shape rules as
    /// `array_const_vals` (0-based ascending single-dim, all-foldable init);
    /// anything else is absent → loud. Elaborate-local only.
    pkg_array_const_vals:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, Vec<i64>>>,
    /// §3 ⑤ ⓔ: package twin of `array_const_meta`, filled beside `pkg_array_const_vals`.
    pkg_array_const_meta:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, ArrayConstMeta>>,
    /// §3 ⑤ ⓒ: fq name of a header ARRAY parameter → the element values an
    /// instance override installs in place of the declared default (recorded by
    /// `bind_array_param`, read by `array_param_vals_src`). One entry per instance
    /// path, so nothing to restore — PRECONDITION: both readers run in the child's
    /// own passes (the decl-order capture, pass 3; the decl-init flush, pass 6),
    /// BEFORE the child recursion of pass 8, so an entry the instance-array
    /// port-width pre-pass writes under the PARENT's prefix (`instance_array.rs`
    /// calls `bind_params` in the parent scope) is never read by the parent, whose
    /// own passes 3/6 are already over (review B note 4). Elaborate-local only.
    array_param_overrides: Keyed<Vec<i64>>,
    /// A2a: true while lowering the synthesized §6.8 decl-init `initial` —
    /// a const param's own initializer is legitimate, so the deny is off.
    lowering_decl_init: bool,
    /// A2b-prereq: package name → (var name → NetId) for package-level
    /// VARIABLES (IEEE §26: one storage instance per elaboration, shared by
    /// every module). The nets live under the reserved `$pkg$<pkg>` scope
    /// (not a spoofable user path — `$pkg$p` is no simple identifier (IEEE 1800-2017 5.6),
    /// so the escaped `\$pkg$p` keeps its `\` in the AST name and never string-matches) and are
    /// excluded from the VCD in v1 (iverilog parity: it dumps no package
    /// vars either). Elaborate-local (never serialized).
    pkg_vars: std::collections::BTreeMap<String, std::collections::BTreeMap<String, u32>>,
    /// A2b-prereq: fq alias key → (origin package, is_explicit) for names
    /// bound into a module scope by an `import pkg::*`/`import pkg::name`
    /// VARIABLE import (the alias itself lives in `symbols`, interface-alias
    /// precedent). Consulted by `add_net`: a LOCAL declaration shadows a
    /// WILDCARD import (iverilog-pinned), colliding with an EXPLICIT import
    /// is an error (iverilog-pinned).
    pkg_var_aliases: Keyed<(String, bool)>,
    /// Fully-qualified label prefixes of scopes minted by a generate-FOR
    /// (`top.u.g` for `for (…) begin : g`), WITHOUT the `[idx]` suffix.
    ///
    /// ⚠️ The bare-label hierarchical spelling (`u.g.x`) is legal only for a
    /// SINGLETON generate scope; §27.4 makes a loop's blocks an ARRAY whose name
    /// must be indexed at any trip count. Storage alone cannot tell the two apart —
    /// a one-trip loop and a conditional block both leave exactly `g[0]` — so
    /// without this set the fallback answered `u.g.x` on `for (i=0;i<1;i++)`
    /// (iverilog REJECTS it) while still refusing the same spelling at two trips.
    /// That is the "which spelling you wrote decides whether it resolves"
    /// inconsistency, and it would silently start failing when a parameter moved
    /// from 1 to 2. Elaborate-side only — never serialized, so `format_version` is
    /// untouched.
    gen_loop_labels: KeyedSet,
    // §4.5.429 (review B B1): the FQ keys of SINGLETON generate scopes (`generate if` /
    // `case` / a bare labelled block), stored as `label[0]` but rendered `label` by
    // `display_prefix`. Keyed positively — an INSTANCE-array element `w[0]` is also a
    // `[0]` segment and must keep its index (both oracles `top.w[0]`).
    gen_singleton_labels: KeyedSet,
    /// IEEE 1800 §27.6: the number of the NEXT generate construct (`if` / `case` /
    /// `for`) in the scope being walked — every construct in a scope is numbered
    /// from 1 in source order, named or not, and an UNNAMED block is `genblk<N>`.
    /// Reset to 0 at each module-scope phase walk and saved around a nested scope
    /// (a generate block body restarts at 1) and around a child instance's
    /// lowering. Each phase re-walks the same items in the same order, so every
    /// phase mints the same names.
    gen_ctr: u32,
    /// A2b-prereq (adversarial sound S2): fq keys of DECLARED genvar names.
    /// A genvar binds into `params` only transiently (during loop unroll), so
    /// the constant-shadow guard needs this persistent record — otherwise a
    /// procedural reference to a genvar-named import alias would silently
    /// resolve to the package variable outside the unroll.
    genvar_decls: KeyedSet,
    /// Spans of range bounds already reported by `check_const_range_bound`. A
    /// declaration's range is folded by more than one pass, so without this the same
    /// bound is reported once per pass.
    reported_bad_bounds: std::collections::BTreeSet<(u32, u32)>,
    /// Spans of range bounds already refused as `x` (§5.2 Q-XFALLBACK) — a set of their own:
    /// sharing `reported_bad_bounds` let a sibling instance whose bound folded to nothing
    /// (and printed nothing) silence a later instance's `x` bound.
    reported_x_bounds: std::collections::BTreeSet<(u32, u32)>,
    /// Every constant edge a funnel built (part-select widths, indexed widths, replication
    /// counts) and how it was decided (`edge_gate.rs`, §4.5.601).
    edge_recs: Vec<EdgeRec>,
    /// String replications that wait for a late count.
    late_string_reps: Vec<u32>,
    /// The constants that are strings (§6.16): `string'("text")`, and a literal bound to a
    /// name declared `string`. A string of any other node is told by the node.
    string_texts: std::collections::BTreeSet<u32>,
    /// Edge root → its record in `edge_recs`.
    edge_index: std::collections::BTreeMap<u32, usize>,
    /// Widths a lowering-time consumer sized something from before they were decided.
    use_recs: Vec<UseRec>,
    /// How many dead `if` arms the statement being lowered sits in (`dead_arm.rs`).
    dead_arm_depth: u32,
    /// Reversed selects lowered in a dead arm, not yet settled (`dead_arm.rs`).
    dead_selects: Vec<dead_arm::DeadSelect>,
    /// `$bits(u.X)` placeholders not yet patched: a tree holding one is undecided.
    undecided_placeholders: std::collections::BTreeSet<u32>,
    /// Constants an error left in place of a value: an edge over one is never decided.
    error_placeholders: std::collections::BTreeSet<u32>,
    /// Fill literals as lowered (`'0`, `'1`, `'x`, `'z`), for the capture rule.
    fill_eids: std::collections::BTreeSet<u32>,
    /// §2 🆕 L ⓢ: NAME-token spans already reported by
    /// [`Elaborator::check_duplicate_param_decls`]. The gate runs from
    /// `bind_params`, i.e. once per INSTANCE, and the defect is a property of
    /// the source declaration — without this, `m #(…) a(); m #(…) b();` printed
    /// one module's duplicate twice.
    reported_dup_params: std::collections::BTreeSet<(u32, u32)>,
    /// §3.13 twin of [`Elaborator::reported_dup_params`]: NAME-token spans already
    /// reported by [`Elaborator::check_decl_name_collisions`]. That walk runs once
    /// per DEFINITION, so this is insurance rather than a live dedupe — but the two
    /// rules must never collapse into one set, because one keys on a `ParamDecl`
    /// name and the other on whichever binder took the name second.
    reported_decl_collisions: std::collections::BTreeSet<(u32, u32)>,
    /// §5.2 row 72: declaration spans already asked by
    /// [`Elaborator::refuse_timing_block_local_hazard`] — a static task is inlined at
    /// every call site, so its body's declarations are met once per call.
    reported_timing_block_locals: std::collections::BTreeSet<(u32, u32)>,
    /// Every clocking-block name in the whole design (never cleared) — diagnostic
    /// only: lets a cross-hierarchy `@(inst.cb)` event control emit an accurate
    /// "unsupported clocking-event" message instead of a generic hier-name error.
    all_clocking_names: std::collections::BTreeSet<String>,
    /// Auto-increment counter for anonymous clocking blocks (N4-v2b).
    anon_clocking_count: u32,

    // Substitution scope: a formal-param NAME currently bound to an actual ExprId
    // (a function/task INPUT formal during inlining). `lower_expr`'s Ident arm
    // consults this FIRST: a bare single-segment Ident matching a key lowers to the
    // bound ExprId, not a net — exactly like `Paren` unwrapping (no new IR node). A
    // Vec used as a stack so nested inlining + shadowing resolve innermost-wins via
    // reverse linear scan. Empty in steady state (one `is_empty`/scan on the hot
    // path costs nothing).
    subst: lexscope::NameStack<u32>,
    // ExprIds `bind_formal_actual` (and the body-local binder) handed to `subst`
    // VERBATIM — an actual whose width was not trustworthy or which may be named
    // only once, or a real/string RHS. Such a node's sign/width MIRROR
    // (`expr_self_signed` / `value_shape(e).bits`) is not the value the engine gives it (a
    // frame call's return sign lives in a sidecar, a class field reads through a
    // 32-bit handle, a hierarchical actual is a placeholder), so the size-cast
    // classifier must answer `None` for it — the pre-slice route. Everything else
    // `subst` carries went through `resize_inline_assign`, whose result's mirror
    // sign is the formal's declared sign by construction.
    verbatim_actuals: BTreeSet<u32>,
    // §11.6.1 opt-in for the INLINE function body's return/local assignment:
    // `Some(ext)` = the rhs being lowered is in that context, and `ext` is the
    // ONE extension sign the whole context-determined region uses (§11.8.1).
    // While it is set, `lower_ctx_or_plain` takes the context-carrying route for
    // a fill-FREE expression too and `lower_expr_ctx`'s leaf arm widens the leaf
    // to the context. Set ONLY by `lower_inline_assign_rhs` (inline_body_ctx.rs)
    // and cleared on every self-determined descent inside `lower_expr_ctx`, so it
    // is honoured exactly along one rhs's context-determined spine. The frame
    // route needs none of it: it writes a real net, and the engine evaluates an
    // assignment's rhs at `max(lvalue_w, self_w)`.
    inline_ctx_ext: Option<bool>,
    // What is known of a constant beside its value and its recorded type (`TypeMark`). Its
    // `guess`: the recorded TYPE is a guess rather than a fact, for an
    // UNTYPED parameter an override reached (its `param_meta` is the DEFAULT
    // literal's — §6.20.2 says the override's, ROADMAP §2 row 25), and every body
    // parameter / localparam whose initializer reads one. The size-cast classifier
    // answers `None` for these (the pre-slice route); everything else that reads
    // `param_meta` is unchanged. Cleared by `bind_param_value` like `param_range`.
    param_type_guessed: Bound<Keyed<TypeMark>>,
    // Output/inout task formal NAME → caller NetId. Consulted in BOTH `lower_expr`
    // (read) and `collect_lval_chunks` (write) so a formal resolves to the caller's
    // net in either position. Symmetric Vec stack with `subst`.
    out_subst: lexscope::NameStack<u32>,
    /// The formals of the inlined body that is being lowered, as names of its scope.
    body_formals: Option<lexscope::BodyFormals>,
    // R2: a READ-ONLY `input` dynamic-array formal NAME → the caller's DynArray NetId
    // (an alias). Consulted ONLY on read paths (`.size()`/`b[i]`) so `b.size()` reads
    // the caller's `dyn_heap[a]` directly. WRITE paths (`b[i]=`/`b=new[]`/`push_back`)
    // never consult this — they miss `symbols` and stay loud, so a read-only input
    // aliases for free while writes/inout/output remain correct-or-loud. Vec stack
    // (pushed at the inline call, popped after the body), mirroring `out_subst`.
    dyn_subst: lexscope::NameStack<u32>,
    // v7 P2-C: FORMAL name → declared `string`-ness, for the FUNCTION body being lowered
    // (inline OR frame). A `string` relational compare (`a < b`) routes through `StrCmp`
    // only if an operand is string-domain; a formal is not otherwise detectable (an
    // inline literal actual is not a string net; a frame formal is not in `subst`), so a
    // `string`-declared formal compare silently did a PACKED compare. A symmetric Vec
    // stack (innermost-wins via `rev`) so nested inline calls / a shadowing inner
    // non-string formal resolve to the correct declared type. (Not populated for TASKs:
    // an inline task copies its formals to `__taskarg_` locals whose string-compare is a
    // SEPARATE pre-existing gap; a frame task would be a clean mirror — a follow-on.)
    formal_str: lexscope::NameStack<bool>,
    // Recursion guard: function/task names on the active inline-expansion stack. A
    // name found here when we try to inline it = direct or mutual recursion =
    // E-ELAB-UNSUPPORTED (SD2: recursive ⇒ frame-call, deferred). Mirrors
    // `inst_stack`.
    inline_stack: Vec<InlineEntry>,

    // ── fork/join concurrency state (engine-facing side channel, NOT in SimIr) ──
    // `fork_modes` maps (cur_proc, join_bb) → JoinMode for every fork lowered; it
    // is threaded into the engine via SimOpts.fork_modes (never the golden root).
    fork_modes: ForkModeTable,
    // `cur_proc` is the ProcId the process currently being lowered WILL occupy when
    // the caller pushes it (== self.processes.len() at lower_proc_block entry). Any
    // record_fork_mode during that body is keyed by exactly this id, so the engine's
    // (template, join_bb) lookup is guaranteed to hit.
    cur_proc: u32,
    // Nesting guard: true while lowering a fork CHILD body. A `Stmt::Fork` seen with
    // `in_fork == true` is the nested case → hard ElabUnsupported error (v1 MVP cut).
    in_fork: bool,
    // `disable` lowering state: (label, exit-BB) per lexically-enclosing NAMED
    // begin-block of the statement being lowered. Exit BBs are allocated LAZILY
    // (pre-scan: only labels some `disable` in the block body actually targets),
    // so designs without disable lower to byte-identical CFGs (golden corpus
    // untouched). `disable_fork_floor` is the stack depth at the current
    // fork-child boundary: a child may only disable blocks INSIDE its own body —
    // a Goto across the fork boundary would bypass the join barrier.
    disable_stack: Vec<(DisableLabel, BlockId)>,
    disable_fork_floor: usize,

    // ── timescale state (engine-facing side channel, NOT in SimIr) ──
    // module NAME → its delay-unit exponent (base-10 of seconds), and the design-wide
    // finest precision exponent (the global tick base). Both supplied by the glue from
    // `hdl_preprocess::resolve_module_timescales`. Empty/`-9` ⇒ the `1ns/1ns` base
    // (multiplier 1 everywhere → byte-identical to the pre-timescale lowering).
    mod_unit_exp: std::collections::BTreeMap<String, i8>,
    // module NAME → its OWN precision exponent (two-stage delay conversion —
    // empty for the legacy 4-arg entry points ⇒ every module's prec == global
    // ⇒ stage-1 is the identity, byte-identical to the single-round behavior).
    mod_prec_exp: std::collections::BTreeMap<String, i8>,
    global_prec_exp: i8,
    // `--top` root override (worklib / multi-top selection): when `Some`, these
    // units are the roots — in the given order — instead of `pick_roots`.
    root_override: Option<Vec<String>>,
    /// CLI parameter overrides for the TOP instance(s) — `-G NAME=VALUE`.
    ///
    /// A configuration sweep otherwise needs a hand-written wrapper module per
    /// combination (`module tb_r1cf; tb #(.RPS(1),.IMPL_CF(1)) u(); endmodule` ×4, ×16
    /// with two more parameters), and the same filelist then cannot be shared with a
    /// tool that DOES support overrides. Every other simulator has this: xrun
    /// `-defparam`, VCS `-pvalue+`, Verilator `-G`.
    top_param_overrides: Vec<(String, String)>,
    /// Is `` `default_nettype none `` in effect for the module being elaborated?
    /// Saved/restored around each `elaborate_instance`, because the directive governs
    /// the module DECLARATION site, not the instantiation site — a `none` module may
    /// instantiate a `wire` one and vice versa.
    /// Literal spans that already reported a `W-ELAB-STR-ESCAPE`, keyed by
    /// `(lo, hi, escape)`. A string literal is SOURCE text, but `lower_expr`
    /// runs once per instance elaboration — without this the same `"\r"` in a
    /// leaf instantiated N times is N warnings about one piece of source.
    pub(crate) escape_warned: std::collections::BTreeSet<(u32, u32, String)>,
    pub(crate) cur_nettype_none: bool,
    /// FQ names of nets created by [`Elaborator::declare_implicit_net`]. Only these get
    /// the width-truncation warning — an explicitly declared 1-bit net driven by a wider
    /// expression is the author's choice, not a §3.5 surprise.
    pub(crate) implicit_nets: KeyedSet,
    // Delay multiplier `M = 10^(unit_exp − global_prec_exp)` of the module CURRENTLY
    // being lowered (saved/restored around each `elaborate_instance`, like cur_prefix).
    // `#delay` literals scale by this; `$time`/`$realtime` divide by it (per process).
    cur_time_mult: u64,
    // `S = 10^(prec_exp − global_prec_exp)` of the module CURRENTLY being lowered:
    // one step of its OWN precision in global ticks (1 when prec == global).
    cur_prec_mult: u64,
    /// Two scopes of this design differ in time unit or precision (`time_unit.rs`).
    units_differ: bool,
    /// Packages, interfaces and classes have no unit of their own in this design
    /// ([`Self::count_as_ticks`]).
    scopes_in_ticks: bool,
    /// How many routine bodies (or defaults of a package routine's formals) enclose the
    /// construct being lowered: above 0 it carries its own unit (`time_unit.rs`).
    rtn_unit_depth: u32,
    stmt_units: std::collections::BTreeMap<u32, u64>,
    expr_units: std::collections::BTreeMap<u32, (u64, u64)>,
    // Per-ProcId multiplier table (parallel to `processes`), threaded to the engine via
    // `SimOpts.proc_multipliers` for `$time`/`$realtime` scaling. NEVER in the golden root.
    proc_multipliers: Vec<u64>,
    // Parallel per-process `S = 10^(prec − global)` table (two-stage `#delay`
    // rounding: real delays = `round(d × M/S) × S`). NEVER in the golden root.
    proc_prec_mults: Vec<u64>,

    // ── severity-task state (engine-facing side channel, NOT in SimIr) ──
    // StmtId → SeverityKind for every `$fatal`/`$error`/`$warning`/`$info` lowered
    // (each as a `SysTaskId::Display` stmt). Threaded via `SimOpts.severities`.
    severities: SeverityTable,
    // StmtId → resolved source location + instance path, for severity statements
    // AND for the statements a runtime diagnostic points at (see `StmtLocTable`).
    // Entry ⟺ a SpanResolver was installed. Threaded via `SimOpts.stmt_locs`.
    stmt_locs: std::collections::BTreeMap<u32, driver::StmtLocRow>,
    // §4.5.426: the two sidecars the named-block label chain (`lexscope`'s display chain)
    // records into (`push_stmt` for a SysTask, the `$sformatf` lowering).
    stmt_scopes: std::collections::BTreeMap<u32, lexscope::Shown>,
    expr_scopes: std::collections::BTreeMap<u32, lexscope::Shown>,
    // V33-8 latch: "an expression lowered since the last `push_stmt` can make the
    // engine emit a located runtime diagnostic" — an array-word index (`W4029`) or
    // a `$fread` (`W4023`). `push_stmt` CONSUMES it and records the statement's
    // span, which is why nothing has to bracket the many non-`lower_stmt` callers
    // that synthesize statements (ports, events, packed lowering): each pushed
    // statement sees exactly the expressions lowered since the previous push.
    // Over-approximating costs one extra table row, never a wrong location.
    stmt_wants_loc: bool,
    // StmtIds of `$timeformat` calls (each a no-op `SysTaskId::Display` stmt —
    // the assert_ctl/severity pattern). Threaded via `SimOpts.timeformat_stmts`.
    timeformat_stmts: std::collections::BTreeSet<u32>,
    stage_stmts: std::collections::BTreeSet<u32>,
    // Whole-handle copy markers (§7.10 `dst = src` deep copy): no-op Display
    // StmtId → (dst_net, src_net). Threaded via `SimOpts.handle_copy_stmts`.
    handle_copy_stmts: std::collections::BTreeMap<u32, (u32, u32)>,
    // Family C (r17): SUBSET of `handle_copy_stmts` that are dyn-array-formal snapshot
    // markers living inside a frame body — the only handle-copy markers the `&self`
    // frame executors run and the subset validator allows. Threaded via SimOpts.
    dyn_formal_marker_stmts: std::collections::BTreeSet<u32>,
    // Family D (r17): StmtIds of GENUINE `$display`/`$write` prints (NOT a severity /
    // timeformat / stage / marker Display — those return early with their own table).
    // `classify_frame_body` admits only these in a subset function/task body, and the
    // `&self` executors render them. Validator-only (no serialization): the engine
    // render arm keys on the plain Display/Write shape reaching it after the marker arm.
    frame_print_stmts: std::collections::BTreeSet<u32>,
    // Queue-slice markers (§7.10.1 `dst = src[a:b]`): no-op Display StmtIds
    // whose args are [dst, src, a, b]. Threaded via `SimOpts.queue_slice_stmts`.
    queue_slice_stmts: std::collections::BTreeSet<u32>,
    // StmtId → default radix (2/8/16) for the b/o/h print-task variants (P1-5).
    radixes: RadixTable,
    // StmtIds of Force/Release stmts that are procedural assign/deassign (§9.3.1
    // weak rank — see [`AssignRankTable`]).
    assign_ranks: AssignRankTable,
    // Bounded-queue bounds (v6 ③): handle NetId → N.
    queue_bounds: QueueBoundTable,
    // §5.2 row 20: assoc handle NetId → its folded key type (`assoc_key.rs`).
    // Elaborate-only: every index is converted to the key type before the IR.
    assoc_key_shapes: std::collections::BTreeMap<u32, assoc_key::AssocKeyShape>,
    // §5.2 row 27: assoc handle NetIds whose element type is integral (the only
    // ones `$readmem*` loads; `readmem_assoc.rs`).
    assoc_integral_elem: std::collections::BTreeSet<u32>,
    // §5.2 row 20 round 2 (differential B2): ExprIds of indexes written as a bare
    // unbased unsized fill literal (`lower_index_expr`).
    bare_fill_index_eids: std::collections::BTreeSet<u32>,
    // NetIds of named events (v5 batch B): each `event e` is a 64-bit counter
    // Reg (init 0). `->e` increments it; `@(e)` is plain AnyEdge sensitivity.
    // The set guards the VALUE surface — an event cannot be read or written.
    event_nets: std::collections::BTreeSet<u32>,
    // Per-ProcId instance path for `%m` (P2-11); lockstep with `processes`.
    proc_scopes: Vec<lexscope::Shown>,
    /// §4.5.440 (§2 🆕 N): per-ProcId INSTANCE path (`disp_inst_top()`, the display
    /// spelling of the instance mark `lexscope::Mark::Inst`, once `display_of(inst_prefix)` ;
    /// no generate scope) — the `%m` prefix of a class method. Parallel to `proc_scopes`.
    proc_inst_scopes: Vec<lexscope::Shown>,
    // R14 (ROADMAP §3 ⑭): per-ProcId construct kind + source location, lockstep
    // with `processes`; and the same for `cont_assigns`. Reporting only — the
    // engine never reads them, they exist so an obs profile row can name a line
    // of RTL. `pending_proc_ident` is how the ONE user-block lowering path
    // (`lower_proc_block`) hands its identity to the ONE append point
    // (`push_process`): every other producer synthesizes a body and leaves it
    // `None`, which is what makes the `synth` default honest rather than a guess.
    proc_idents: Vec<ProcIdentRow>,
    ca_idents: Vec<ProcIdentRow>,
    pending_proc_ident: Option<ProcIdentRow>,
    // §5.2 Q-WREXT (`wext.rs`): the write-extent view, built once in the end phase
    // (`build_write_view`, before the whole-net multidriver check) and handed to
    // `Sidecars::write_view`; no production reader yet (first reader planned: §5.2
    // Q-MDRVMIX (parked)).
    wext: wext::WriteView,
    // §5.2 Q-WREXT C2 (`wext.rs`): the geometry constant, the declaration facts and the
    // statement-id intervals the lowering records for the view, each through its one
    // writer fn there; taken by `build_write_view`.
    wext_rec: wext::WextRecords,
    // §6.8: a VARIABLE declaration initializer whose value is NON-constant
    // (`logic [7:0] b = a;`) is a one-time assignment at time 0, equivalent to
    // `initial b = a;`. A constant init folds into the net's `init` field; a
    // non-constant one is collected here (in declaration order) and drained into
    // ONE synthesized `initial` process after the module's item loop, so `b`
    // sees `a`'s value instead of silently keeping its X/0 default. (lvalue, rhs).
    pending_var_inits: Vec<(ast::Lvalue, ast::Expr)>,
    // A routed string array's decl-time `new[n]` pre-size, which must precede the element
    // writes. Pushed at DECLARATION time with a BARE name, so a declaration inside a
    // GENERATE scope emitted an lvalue that resolved to `t.s` instead of `t.gb[0].s`: the
    // generate walk only isolates `pending_var_inits` during its VarInit phase, and this is
    // pushed during Nets. Keyed by the `cur_prefix` in effect at the declaration, so each
    // scope drains its own at its own flush point (module scope is the `""` key, and its
    // drain order is unchanged — byte-identical for every design without a generate-scope
    // string). Spliced to the FRONT of that scope's collected inits.
    /// `Vec<u32>` = the OWNING scope's rank path. A `case` arm and an unlabeled `if`/`begin`
    /// body share the enclosing prefix, so the key alone cannot say which scope's flush owns
    /// the entry, and a pre-size drained by the WRONG one runs `new[n]` after the element
    /// writes and wipes them. §4.5.265: this was a `bool` (inside a generate body or not),
    /// which cannot separate two NESTED generate scopes that both share a prefix — the rank
    /// path can, and is stable across the elaboration phases by construction.
    pending_scoped_presize: ScopeKeyed<Vec<PresizeEntry>>,
    /// §4.5.254: EVERY block-local declaration initializer, keyed by the FULL prefix it
    /// lives under — the instance/generate prefix for a flattened one, plus a `$blk$<lo>`
    /// segment for one that earned its own scope. `u32` is the declaring name's source
    /// offset, the DECLARATION ORDER key.
    ///
    /// Measured against iverilog: every module-scope static initializer runs before every
    /// block-local one (`int m = $random;` before a `begin int a = $random;` regardless of
    /// which is written first), and block-locals then run in declaration order among
    /// themselves. Both halves need this one list: `hoist_block_local_nets` runs BEFORE
    /// `collect_var_init_drivers`, so a block-local pushed straight into `pending_var_inits`
    /// landed ahead of every module-scope init; and holding only the STRING ones back (what
    /// r19 did) reordered a block against its own non-string declarations.
    /// `Vec<u32>` = the OWNING scope's rank path (see `pending_scoped_presize`).
    pending_block_local_inits: ScopeKeyed<Vec<BlockLocalInit>>,
    /// Is the walk currently inside a generate body? A generate body is a scope to
    /// iverilog even when vita mints no prefix segment for it (`case` arms and unlabeled
    /// `if`/`begin` bodies share the enclosing prefix), and its initializers run BEFORE
    /// the enclosing scope's own. Prefix alone cannot distinguish those, so the flag does.
    in_generate_body: bool,
    /// §4.5.256 — where the scope being elaborated sits in the STATIC-INITIALIZATION
    /// order, as a path of `(slot, seq)` pairs compared lexicographically. Measured
    /// against live iverilog, that order is NOT the order vita creates the processes in:
    ///
    /// - a MODULE initializes ① its generate scopes ② its child instances ③ its own
    ///   variables ④ its own block-locals;
    /// - a GENERATE scope initializes ① its child instances ② its own variables
    ///   ③ its own block-locals ④ its nested generate scopes.
    ///
    /// Expressing it as data is what lets the two axes separate: OWNERSHIP (which flush
    /// drains which pending entry) stays innermost-first, because a scope must claim its
    /// own before an ancestor sees it, while INITIALIZATION order is this path. Trying to
    /// carry both on the elaboration pass order is what made the earlier attempts trade
    /// one wrong order for another.
    rank_path: Vec<u32>,
    /// Which BAND the instance scope being entered belongs to: 0 = declared in the
    /// enclosing scope's own body (or a root), 1 = injected by a `bind`. A bind directive
    /// has no position inside the target module, so the two cannot share a key space.
    rank_band: u32,
    /// Per-SLOT monotonic counters for the CURRENT scope, saved/restored on entry so each
    /// scope numbers its own children. One counter per slot, not one per scope: the four
    /// generate walks visit the same generates, but only the Instances walk visits
    /// `Instance` items, so a shared counter handed a generate a different number in the
    /// VarInit and Instances phases — and a child instance was then filed under a rank
    /// path that no longer matched its own generate's flush.
    rank_seq: [u32; 5],
    /// ProcId → its initialization rank. Only synthesized decl-init processes appear;
    /// everything else runs after all of them (IEEE 1800 §6.21 — a static initializer is
    /// assigned "before any initial or always block starts", which vita had been
    /// approximating with "gets a lower ProcId" and losing across an instance boundary).
    init_ranks: BTreeMap<u32, Vec<u32>>,
    // v8 SVA: concurrent assertions collected during statement lowering, drained
    // into synthesized clocked checker processes after each module's process loop.
    pending_sva: Vec<PendingSva>,
    // SVA-REST: `cover property` statements collected during lowering, drained into
    // synthesized counter + end-of-sim `$display` processes (golden-free).
    pending_cover: Vec<PendingCover>,
    // N3: hierarchical READ references (`tb.dut.x`) collected during expression
    // lowering. A downward ref cannot resolve at lowering time (the child instance's
    // nets are created in pass 8, AFTER the parent body is lowered in pass 7), so each
    // is recorded with a PLACEHOLDER `Signal` expr id + the lowering-time scope prefix
    // and dotted path, then resolved against the now-complete `symbols` table after all
    // instances are elaborated (`resolve_deferred_hier`). Out-of-band (golden-free).
    deferred_hier: Vec<DeferredHier>,
    // §3 ④: the `deferred_hier` eids that sit in a `$readmem*`/`$writemem*` MEMORY
    // argument, where a whole unpacked array is the intended OPERAND rather than a
    // value — so the whole-array arm of the read guard must not fire on them. The
    // guard's question ("does this have a plain readable value?") is the right one
    // for `x = dut.mem;` and the wrong one for a task that wants the array itself.
    // `true` = the task WRITES the memory (`$readmem*`), the only family that must
    // also deny a const array-parameter target; `$writemem*` only reads it.
    hier_mem_args: BTreeMap<u32, bool>,
    // ⭐ The same shape once more, for the rest of the write positions. A destination
    // written inside an `automatic` task — or spelled hierarchically — is lowered
    // BEFORE the clocking desugar installs its alias, so `lower_expr` yields the
    // deferred placeholder and the read-only funnel is handed `POISON_NET` and cannot
    // fire. That is why `$readmem` was loud there (it has `hier_mem_args`) while the
    // seven sibling tasks were silent, and why adding the word `automatic` to a design
    // flipped the same statement from loud to silent-wrong — a review lens measured
    // exactly that. This records "eid E is a WRITE destination, described as `how`",
    // so `resolve_deferred_hier` can ask the question once the net finally exists.
    hier_write_args: BTreeMap<u32, &'static str>,
    // V34-5: the `deferred_hier` eids that sit in a `%p` (§21.2.1.7) ARGUMENT
    // position. Exactly `hier_mem_args`' shape and exactly its reason — the read
    // guard's question ("does this have a plain readable value?") is right for
    // `x = dut.mem;` and wrong for a conversion that renders the aggregate. A
    // named EVENT is still rejected in every position: `%p` has nothing to render
    // from one either.
    hier_pattern_args: std::collections::BTreeSet<u32>,
    // Family D (r17): deferred hierarchical FUNCTION calls (`u1.f(x)`), resolved to a
    // per-instance FuncId after all instances exist (mirrors `deferred_hier`).
    deferred_hier_calls: Vec<DeferredHierCall>,
    // Family D (r18): deferred hierarchical TASK enables (`u1.tk(x);`), resolved to a
    // per-instance frame-TASK FuncId + `TaskCallInfo` after all instances exist.
    deferred_hier_task_calls: Vec<DeferredHierTaskCall>,
    // N3.1: hierarchical INDEXED reads `dut.mem[i]` — resolved (with the lowering
    // scope restored) into an array element / bit select after all instances.
    deferred_hier_sel: Vec<DeferredHierSelect>,
    /// `$bits(u.X)` placeholders patched after every instance exists; see
    /// [`DeferredHierBits`]. Out-of-band (golden-free).
    deferred_hier_bits: Vec<DeferredHierBits>,
    /// Deferred hierarchical WRITE targets (`tb.dut.x = …`); see [`DeferredHierWrite`].
    /// Out-of-band (golden-free) — patched into the statement arena post-elaboration.
    deferred_hier_write: Vec<DeferredHierWrite>,
    /// HIER-REST①: deferred hierarchical ELEMENT/bit-select WRITE targets
    /// (`dut.mem[i] = …`); see [`DeferredHierSelWrite`]. Out-of-band (golden-free).
    deferred_hier_sel_write: Vec<DeferredHierSelWrite>,
    /// §4.5.355: fill literals whose ASSIGNMENT WIDTH is not known yet because the
    /// target is a deferred hierarchical write. See [`PendingFillWidth`].
    pending_fill_width: Vec<PendingFillWidth>,
    /// §4.5.355: sentinel net → the chunk the deferred-hier resolution decided on.
    /// Published by BOTH resolve passes so `resolve_pending_fill_widths` can ask the
    /// SAME `ir_lvalue_width` question it asked at lowering time, only later.
    hier_resolved_chunk: std::collections::BTreeMap<u32, ir::LvalChunk>,
    /// N5 functional coverage: covergroup TYPE name → its declaration (registered in
    /// the prescan so an instance can be lowered regardless of source order).
    cover_types: std::collections::BTreeMap<String, ast::CovergroupDecl>,
    /// N5: FQ instance name → its per-coverpoint trackers (hit-bitmap reg + sampled
    /// expr + auto-bin count). `sample()`/`get_coverage()` synthesize against these —
    /// pure IR-0 (the bitmap regs are ordinary nets; no sim-ir change).
    cover_insts: Keyed<Vec<CoverpointTracker>>,
    /// N5 slice C: FQ instance name → its cross trackers (product hit-bitmap + the
    /// constituent coverpoints' match data). Sampled/averaged alongside `cover_insts`.
    cross_insts: Keyed<Vec<CrossTracker>>,
    /// OBS-1b: per covergroup-instance coverage manifest, built at each `new` site
    /// (resolved bitmap net ids in the correct scope). Threaded to `SimOpts` for the
    /// end-of-run `coverage.json` export. Out-of-band, golden-free.
    coverage_manifest: Vec<CovgInstMeta>,
    // §16.4 deferred immediate asserts (out-of-band, engine-facing): marker
    // StmtId → region, and action StmtId → (marker StmtId, region). See
    // [`DeferMarkTable`]/[`DeferActTable`].
    defer_marks: DeferMarkTable,
    defer_acts: DeferActTable,
    // Set while lowering a deferred assert's pass/fail arms: (marker StmtId,
    // region). The `push_stmt` hook records every SysTask emitted under it into
    // `defer_acts`, path-independently (severity OR plain $display).
    cur_defer: Option<(u32, DeferRegion)>,
    // One-shot W-note: a deferred-assert arm contained no deferrable action
    // (only side-effecting statements), so it ran inline (evaluate-when-reached).
    defer_inline_warned: bool,
}

// ────────────────────────────── Tests ──────────────────────────────
#[cfg(test)]
mod tests;
