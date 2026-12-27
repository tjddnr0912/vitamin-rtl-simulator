//! hdl-ast — the parsed AST for the vitamin front-end (preprocess → lex → PARSE → …).
//!
//! Produced by `hdl-parser`, consumed by `elaborate` (which lowers it to the
//! span-free `sim-ir`, dropping spans into a side-table). Unlike sim-ir, **every
//! node carries a source span** (doc-14 §1: the `.vu` body = "hdl-ast 단위 트리 …
//! + 소스 스팬"). Spans are `u32` byte offsets → deterministic, `.vu`-safe.
//!
//! ## Serialization decision (load-bearing — verified against the derive source)
//! These types derive `Serialize + Deserialize` so elaborate can write the `.vu`
//! body, AND `SchemaHash` so the `.vu` container can gate staleness against the
//! `SourceUnit` shape. The `Box`-recursive AST is hashable because the derive
//! carries a transparent `("Box", 1)` arm (`vita-artifact-derive`) that renders a
//! `Box<T>` as its inner `T` — alongside the `Option`/`Vec`/`BTreeSet` arms —
//! instead of emitting a bare `<Box as SchemaShape>::register`. The shapes obey
//! the determinism rules (no usize/HashMap/float; `Span` = two `u32`), so the
//! `schema_hash::<SourceUnit>()` root is pinned by the golden gate in
//! `tests/schema_hash.rs`. Field add/remove/reorder flips that root, which
//! invalidates every `.vu` on disk (intentional — a `format_version` bump and a
//! golden update must accompany any deliberate change).

use serde::{Deserialize, Serialize};
use vita_artifact_derive::{SchemaHash, UseWalk};

pub mod case_inside;
pub mod number;
pub use number::UseId;
pub mod range_rules;
pub mod sysfn;
pub mod value_rules;
pub mod walk;

/// System-task name the parser synthesizes for a `unique`/`priority` violation
/// report (IEEE 1800-2017 §12.4.2/§12.5.3). NOT user-writable in spirit — it
/// lives here only because the name is the one channel a synthesized
/// `Stmt::SysTaskCall` has, and the producer (`hdl-parser`) and the consumer
/// (`elaborate::map_severity`) must agree on exactly one spelling.
///
/// It exists because a violation report is a fact the SIMULATOR produces while
/// `$warning` is a task the DESIGN called. Desugaring the report to a literal
/// `$warning` made the two one diagnostic code, so neither could be suppressed
/// or promoted without the other.
///
/// A `const`, not a type: `SchemaHash` hashes type SHAPES, so this does not
/// touch the `.vu` root.
pub const UNIQUE_VIOLATION_TASK: &str = "$__vita_unique_violation";

/// §4.5.428: an ELABORATION system task (IEEE 1800-2017 §20.11 — `$info` / `$warning`
/// / `$error` / `$fatal` written as a MODULE ITEM, incl. inside a generate) is parsed as
/// a synthetic `initial` whose single statement is the call under this prefix
/// (`$__vita_elab_fatal` …). Same channel and reason as [`UNIQUE_VIOLATION_TASK`]: the
/// name is the only marker a `SysTaskCall` can carry without a new AST variant, and
/// elaborate runs the call at ELABORATION (no process is created) — the message is
/// rendered from constant arguments and `$fatal`/`$error` fail elaboration.
pub const ELAB_TASK_PREFIX: &str = "$__vita_elab_";

/// The parser makes an `always` of a sequential UDP (IEEE 1800-2017 §29.5) that keeps the last
/// value of every input in a variable of its own. The names of these variables begin so, and only
/// they tell elaborate where such an `always` comes from.
pub const UDP_SHADOW_PREFIX: &str = "__p_udp_";

/// System-FUNCTION name the parser synthesizes for a right-to-left streaming
/// concatenation `{<<N{…}}` (IEEE 1800-2017 §11.4.14), same reserved `$__vita_`
/// channel and same reason as [`UNIQUE_VIOLATION_TASK`]: the producer
/// (`hdl-parser::stream_expr`) and the consumer (`elaborate::stream_concat`) must
/// agree on exactly one spelling, and a name is all a `SysCall` can carry without
/// adding an `ExprKind` variant — which would flip the frozen `.vu` root.
///
/// The parser CANNOT expand this itself: the result is `$bits(operand)/N` blocks and
/// the operand's width is not known until elaborate. Args are `[slice_size,
/// operand]`. The left-to-right form `{>>N{…}}` needs no marker — for a packed
/// operand it is the identity, so the parser emits a plain `Concat`.
pub const STREAM_REV_FUNC: &str = "$__vita_stream_rev";

/// The left-to-right twin, `{>>N{…}}`. Its VALUE is just the concatenation of the
/// stream expressions (§11.4.14: `>>` ignores the slice size, and for a packed
/// operand the order is unchanged — measured, verilator 5.050), so the marker looks
/// redundant. It is not: **§11.4.14.3 pads a streaming rhs on the RIGHT** when the
/// assignment target is wider, where an ordinary concatenation zero-extends on the
/// left. Measured, verilator 5.050:
///
/// ```text
///   logic [63:0] w;  w = {>>{32'hAABBCCDD}};  // aabbccdd00000000
///                    w = {  32'hAABBCCDD  };  // 00000000aabbccdd
/// ```
///
/// Desugaring `>>` to a bare `Concat` would erase exactly the fact that separates
/// those two, so the marker survives to the assignment funnel. Args are `[operand]`.
pub const STREAM_FWD_FUNC: &str = "$__vita_stream_fwd";

// ───────────────────────────── Span ─────────────────────────────
/// Half-open byte range `[lo, hi)` into the preprocessed source. `u32` (not the
/// lexer's `Range<usize>`) so the serialized shape is deterministic across OSes.
/// The parser narrows each `Spanned.span: Range<usize>` at node construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct Span {
    pub lo: u32,
    pub hi: u32,
}
impl Span {
    #[inline]
    pub fn new(lo: u32, hi: u32) -> Self {
        Self { lo, hi }
    }
    /// Span union: `self.lo .. max(other.hi, self.lo)`. The normal case is a
    /// strictly-monotonic cursor (`start.to(prev_span())`), where `other.hi >=
    /// self.lo` already holds and the union is `self.lo .. other.hi` byte for byte.
    #[inline]
    pub fn to(self, other: Span) -> Span {
        // CLAMP (verdict M2): a recovery path that composes spans out of order —
        // a parser header whose tokens never advanced past `start` (e.g.
        // `generate for endgenerate`, or PR2's `initial for end`) — would otherwise
        // yield an inverted `[lo, hi)` with `hi < lo`. The old `debug_assert!`
        // PANICKED there (a debug/test-only DoS on truncated input); release
        // silently produced a wrong span. Flooring `hi` at `lo` makes the union
        // total and non-panicking on EVERY input while preserving the normal
        // monotonic-cursor case byte for byte (where `other.hi >= self.lo` already
        // holds), so the determinism / golden-hash contract is unchanged.
        Span {
            lo: self.lo,
            hi: other.hi.max(self.lo),
        }
    }
}

/// An identifier reference: raw lexeme (re-sliced from source by the parser) + span.
/// An escaped identifier whose body is a simple identifier and no Table B.1 keyword
/// arrives as that identifier, `\` dropped (IEEE 1800-2017 5.6.1, `hdl_lexer::lex`:
/// `\w ` is `w`) ; any other escaped identifier keeps its raw `\…` form (`\a.b`,
/// `\int`), the terminating white space not included. Interning to a `u32 Symbol` is
/// a later optimization (Residual 9); `String` keeps PR1 simple, determinism-safe.
#[derive(Clone, Serialize, Deserialize, SchemaHash)]
pub struct Ident {
    pub name: String,
    pub span: Span,
    /// Q-NAMERES S1: this occurrence's identity ([`UseId`]). The parser leaves it
    /// [`UseId::UNNUMBERED`], elaborate's run entry numbers the caller's unit in
    /// place ([`number::number_walk`]), and a node elaborate builds itself is
    /// [`UseId::FORGED`]. Not on the wire (`skip`: a `.vu` load reads it back
    /// UNNUMBERED), out of the schema shape (owner R8-3 (a): the derive drops a
    /// skipped field), and `==` / `Debug` ignore it (hand impls below), so no
    /// output and no compare can move with it.
    #[serde(skip, default = "UseId::unnumbered")]
    pub id: UseId,
}

impl Ident {
    /// A parser-built occurrence (numbered later, at elaborate's run entry).
    pub fn new(name: String, span: Span) -> Ident {
        Ident {
            name,
            span,
            id: UseId::UNNUMBERED,
        }
    }
    /// A node elaborate builds itself (B5-1's class): never numbered, never bound.
    pub fn forged(name: String, span: Span) -> Ident {
        Ident {
            name,
            span,
            id: UseId::FORGED,
        }
    }
}

impl PartialEq for Ident {
    fn eq(&self, o: &Ident) -> bool {
        self.name == o.name && self.span == o.span
    }
}
impl Eq for Ident {}
impl std::fmt::Debug for Ident {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ident")
            .field("name", &self.name)
            .field("span", &self.span)
            .finish()
    }
}

/// Hierarchical name `a` | `a.b.c`. One-segment is the common case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct HierPath {
    pub segments: Vec<Ident>,
    pub span: Span,
}

// ──────────────────────────── SourceUnit ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct SourceUnit {
    pub items: Vec<TopItem>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum TopItem {
    Module(ModuleDecl),
    /// `interface name; … endinterface` (v5 ⑥). The body SHAPE reuses
    /// `ModuleDecl` (params/signals/cont-assigns/procs come for free);
    /// elaborate keeps interfaces in their own map and flattens an instance
    /// into plain nets + symbol aliases (spike 2026-06-10: no new IR).
    Interface(ModuleDecl),
    /// `package name; … endpackage` (v7 P2-D). Body shape reuses
    /// `ModuleDecl` like interfaces (params/typedefs/funcs/tasks); elaborate
    /// flattens imported symbols by name — no IR.
    Package(ModuleDecl),
    /// Compilation-unit-scope `import pkg::*;` / `import pkg::sym;` (v7) —
    /// one item per comma-separated term.
    Import(ImportDecl),
    /// `class NAME [extends BASE]; … endclass` (N7). Top-level OOP class
    /// declaration. Elaborate lowers to an engine-side heap (`class_heap`) +
    /// sidecar layout/vtable tables — pure IR-0 (no sim-ir/format_version
    /// change), like interfaces/packages.
    Class(ClassDecl),
    /// `bind <target> <checker> <inst> (.p(sig), …);` (round-9). Attaches an
    /// extra child instance (the checker) inside every instantiation of the
    /// target module, wiring its ports in the TARGET instance's scope. Elaborate
    /// reuses the ordinary child-instantiation path (no new IR); the checker's
    /// `assert property` materializes as it would for any instance.
    Bind(BindDecl),
    /// Recovery placeholder for an unparseable top-level construct.
    Error(Span),
    /// Not an item: the parser's record that this unit uses the word `inside` as a NAME
    /// (an identifier token spelled `inside`, escaped or not, other than the `inside`
    /// operator and the `case … inside` keyword), at its first such use. `case (e)
    /// inside` is refused in any design that carries one (IEEE 1364 does not reserve
    /// `inside`, so its items could also be plain labels reading that name). Pushed
    /// last, at most once per parsed unit. APPENDED LAST so postcard's positional
    /// discriminants of every existing `TopItem` are unchanged.
    InsideNameUse(Span),
}

/// `bind <target_module> <checker_inst>;` (round-9). `target` is the module
/// whose instances receive the bound child; `inst` is an ordinary module
/// instantiation of the checker (its `module_name` = the checker module),
/// reused verbatim so the parser and elaborator need no bind-specific wiring.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct BindDecl {
    pub target: Ident,
    pub inst: ModuleInstance,
    pub span: Span,
}

/// One `import` term (v7 P2-D): `pkg::*` (`item: None`) or `pkg::sym`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ImportDecl {
    pub pkg: Ident,
    pub item: Option<Ident>,
    pub span: Span,
}

/// `class NAME [extends BASE]; … endclass` (N7). Data members (`Property`) and
/// methods (`Func`/`Task`, possibly `virtual`). Lowered by elaborate to a
/// `class_heap` (engine side) + layout/vtable sidecars — pure IR-0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ClassDecl {
    pub name: Ident,
    /// `class C #(int W = 8, …)` value parameters (ⓑ-breadth, §8.25). Empty for a
    /// non-parameterized class. Elaborate MONOMORPHIZES: each distinct `C #(args)`
    /// specialization is a concrete class with the params substituted by value.
    pub params: Vec<ClassParam>,
    /// `extends BASE` single-inheritance base name (`None` = root class).
    pub extends: Option<Ident>,
    pub items: Vec<ClassItem>,
    pub span: Span,
}

/// A class value parameter `#(int NAME = DEFAULT)` (ⓑ-breadth, §8.25). v1 supports
/// value parameters (no `type` parameters); `default` is `None` for a parameter
/// with no default (every specialization must then override it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ClassParam {
    pub name: Ident,
    pub default: Option<Expr>,
}

/// Member access control (IEEE §8.18). `Public` is the default (no qualifier);
/// `Local`/`Protected` are the `local`/`protected` qualifiers. `static`/`const`/
/// `pure`/`extern` remain loud-rejected at the parser (separate slices).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, Default, UseWalk,
)]
pub enum Visibility {
    /// No qualifier — accessible everywhere (the default).
    #[default]
    Public,
    /// `local` — accessible only from within the SAME class's own methods.
    Local,
    /// `protected` — accessible from the same class AND derived classes.
    Protected,
}

/// A member of a [`ClassDecl`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ClassItem {
    /// A data member: `int x;`, `logic [7:0] b;`, a class-typed handle, etc.
    /// `vis` is the `local`/`protected`/public access control (IEEE §8.18).
    Property(Visibility, NetVarDecl),
    /// A `rand`/`randc` data member (N7-REST). `randc` = cyclic random. The
    /// declaration is an ordinary data member; the flag drives `randomize()`.
    RandProperty { randc: bool, decl: NetVarDecl },
    /// A `constraint NAME { expr; … }` block (N7-REST). Each expr is a boolean
    /// constraint over the class's rand members.
    Constraint(ConstraintDecl),
    /// A method `[virtual] function … endfunction` (the constructor is a
    /// function named `new`). `is_virtual` drives the vtable; `vis` is the
    /// `local`/`protected`/public access control (IEEE §8.18).
    Func {
        is_virtual: bool,
        vis: Visibility,
        def: FunctionDef,
    },
    /// A method `[virtual] task … endtask`.
    Task {
        is_virtual: bool,
        vis: Visibility,
        def: TaskDef,
    },
    /// Recovery placeholder for an unparseable class item.
    Error(Span),
}

/// `constraint NAME { constraint_expr ; … }` (N7-REST). The body is a list of
/// boolean constraint expressions over the enclosing class's `rand` members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ConstraintDecl {
    pub name: Ident,
    pub exprs: Vec<Expr>,
    /// Parallel to `exprs`: whether each constraint expression was declared `soft`
    /// (IEEE §18.5.14). A soft constraint is satisfied if feasible, else dropped.
    pub soft: Vec<bool>,
    pub span: Span,
}

// ──────────────────────────── Module ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ModuleDecl {
    pub is_macromodule: bool, // `module` vs `macromodule`
    pub name: Ident,
    pub params: Vec<ParamDecl>, // ANSI `#( … )` param port list (empty if none)
    pub ports: PortList,
    pub body: Vec<ModuleItem>,
    pub span: Span,
    /// Was `` `default_nettype none `` in effect where this module was declared?
    ///
    /// The PARSER cannot answer this — the preprocessor strips directives — so it
    /// always writes `false` (the IEEE default, `wire`) and the driver overwrites it
    /// from `hdl_preprocess::resolve_module_nettype` before elaborate. It lives on the
    /// AST rather than in an elaborate side table so that it rides the `.vu` artifact
    /// automatically: the staged `velab` never sees the source text, and a policy that
    /// changed between `vcmp` and `velab` would silently change what elaborates.
    pub nettype_none: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum PortList {
    /// ANSI: header carries dir + type + range inline.
    Ansi(Vec<AnsiPort>),
    /// non-ANSI: header = bare names; dir/type come from body `PortDecl`s.
    NonAnsi(Vec<Ident>),
    /// `module m;` — no port parenthesis at all.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct AnsiPort {
    pub dir: PortDir,
    /// The port's data type ([`DataType::new_port`]): kind `Implicit` ⇒ no net/var
    /// keyword (default wire), `range` the FIRST/outer packed dim, `packed_dims()` the
    /// ADDITIONAL ones (`[3:0][7:0]` ⇒ `range=[3:0]`, `packed=[[7:0]]`).
    pub dtype: DataType,
    pub name: Ident,
    /// UNPACKED dims, written AFTER the name: `output logic [7:0] o [4]`
    /// (IEEE 1800 §23.2.2.3). Same type and role as `DeclName::unpacked` and
    /// `TfPort::unpacked` — the port is an array of `array_dim_extents` elements.
    pub unpacked: Vec<Dim>,
    pub default: Option<Expr>, // ANSI default value slot (rare)
    /// Interface-typed port `intf p` / `intf.mp p` (v5 ⑥). When set, `dir`
    /// is a placeholder (interface ports carry no direction) and elaborate
    /// binds the port by SYMBOL ALIASING instead of cont-assign wiring.
    pub iface: Option<IfaceRef>,
    /// §3 ⑤ⓕ: when this declaration's type came from an OVERRIDABLE `parameter
    /// type T`, the name of the synthesized shape parameter (`T$s`). `None` for
    /// every declaration written with an explicit type, which is every declaration
    /// that predates the carrier. `signed` / the 2-state half of the kind are
    /// parse-time scalars stamped from the DEFAULT type (`dtype.signed`, `dtype`'s
    /// kind); elaborate folds `T$s` per INSTANCE (bit 0 = signed, bit 1 = 2-state) and
    /// lets the override's shape win, the same way `dtype.range` already names `T$w` so
    /// the WIDTH follows.
    pub shape_param: Option<Ident>,
    /// §3.b cont-array-typedef-elem: the data type is a user typedef of an integral
    /// packed type other than an enum — a packed struct or union, or an alias of a
    /// vector or packed array — whose every part has the state its recorded `kind`
    /// says (no `enum bit [N]`, whose layout is never recorded exact, anywhere in it,
    /// and no 2-state member beside a 4-state one), whose every bound — its own, its
    /// member types', and any written after the type name — is written as an integer
    /// literal (a name or a `$bits(T)` is read where the parser folds it, not where the
    /// type was declared), and which is neither a type parameter nor an unpacked-array
    /// typedef.
    /// Such a type is equivalent (IEEE 1800 §6.22.2) to every integral packed type of
    /// its width, state and signedness, so a whole array of it can be copied element
    /// by element. `false` for every declaration written with a built-in type, which
    /// is every declaration that predates the field.
    pub integral_typedef: bool,
    /// §3.a ⑤ⓚ: as `NetVarDecl::pattern_members`.
    pub pattern_members: Vec<PatternMember>,
    pub span: Span,
}

/// The interface type of an ANSI port: `intf` or `intf.modport`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct IfaceRef {
    pub iface: Ident,
    pub modport: Option<Ident>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum PortDir {
    Input,
    Output,
    Inout,
}

/// R6: how a subroutine formal's direction was SPELLED in the source, when that
/// spelling desugars to a different `PortDir`. The parser maps `ref` and
/// `const ref` onto `PortDir::Inout` (copy-in/copy-out — observationally the same
/// for straight-line code with no aliasing), which leaves `dir` unable to echo the
/// user's own keyword back: a diagnostic about `ref string s` said "inout formal"
/// for code that contains no such word, sending the reader hunting for a direction
/// they never wrote. Recorded for message fidelity ONLY — nothing branches on it
/// semantically, so `Declared` (every non-`ref` formal) keeps the prior behaviour
/// exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum TfDirSpelling {
    /// Written as `input` / `output` / `inout`, or inherited from the previous
    /// formal in a comma list.
    Declared,
    /// Written `ref`.
    Ref,
    /// Written `const ref`.
    ConstRef,
}

// ──────────────────────────── ModuleItem ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ModuleItem {
    NetVar(NetVarDecl),
    Param(ParamDecl),   // body-level parameter/localparam
    PortDecl(PortDecl), // non-ANSI body port-direction decl
    ContAssign(ContinuousAssign),
    Proc(ProceduralBlock),       // [A] type defined; body stub-parsed in PR1
    Instance(ModuleInstance),    // [A]
    Generate(GenerateConstruct), // [A]
    Genvar {
        names: Vec<Ident>,
        span: Span,
    }, // [A]
    Func(FunctionDef),           // [A]
    Task(TaskDef),               // [A]
    Defparam(DefparamItem),      // [A] defparam path = expr;
    Typedef(TypedefDecl),        // SV `typedef enum/struct/<type> name;` (Phase-2)
    Import(ImportDecl),          // v7 P2-D module-scope `import pkg::…;`
    /// `modport mp (input a, output b);` (v5 ⑥ — parsed and ACCEPTED; the
    /// per-member direction checks are a follow-on increment).
    Modport(ModportDecl),
    /// Named SVA `sequence NAME; …; endsequence` (Phase-3 named-SVA slice). Inlined
    /// at use sites by elaborate; pure IR-0.
    SequenceDecl(SeqDecl),
    /// Named SVA `property NAME; …; endproperty` (Phase-3 named-SVA slice). Spliced
    /// at `assert property(NAME)` by elaborate; pure IR-0.
    PropertyDecl(PropDecl),
    /// `covergroup NAME; coverpoint EXPR; … endgroup` — functional coverage model
    /// (N5). Lowered to a CoverageModel side-table (out-of-band, golden-free).
    Covergroup(CovergroupDecl),
    /// `cg c = new;` — a covergroup instance; registers a coverage tracker.
    CoverInstance(CoverInstance),
    /// `class NAME …; … endclass` declared inside a module/package body (N7).
    Class(ClassDecl),
    /// `let NAME [(formals)] = expr;` (SVA-REST, IEEE 1800 §11.13) — a named
    /// expression macro. Substituted at each use site by elaborate (a use is a plain
    /// `Ident` / `Call` that resolves against the let table); pure IR-0.
    LetDecl(LetDecl),
    /// `default disable iff (expr);` (IEEE 1800-2017 §16.15) — the reset condition
    /// every concurrent assertion in this scope inherits unless it writes its own
    /// `disable iff`. A scope-level DECLARATION, not a statement: it contributes no
    /// IR of its own, only a default the assertion drain reads.
    DefaultDisableIff(Expr),
    /// `clocking NAME @(event); input/output sig; endclocking` (N4, IEEE 1800 §14).
    /// Elaborate synthesizes preponed-sampled holding nets for the inputs + a marked
    /// clocking-commit handler; `cb.sig` resolves to the holding net, `@(cb)` to the
    /// clocking event. Out-of-band sidecars (golden-free for non-clocking designs).
    Clocking(ClockingDecl),
    /// Recovery placeholder for an unparseable item.
    Error(Span),
}

/// A `clocking [NAME] @(event); { [default] input/output [skew] sig [= expr]; }
/// endclocking` block (N4, IEEE 1800 §14). v1 supports default-skew INPUT sampling
/// + `@(cb)`; output drivers and explicit skews are honest-loud at elaborate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ClockingDecl {
    /// `None` for an anonymous `clocking @(clk); … endclocking` (rare).
    pub name: Option<Ident>,
    /// `true` for `default clocking …`.
    pub is_default: bool,
    /// The clocking event, e.g. `@(posedge clk)`.
    pub clock: Sensitivity,
    pub items: Vec<ClockingItem>,
    pub span: Span,
}

/// One `input/output [skew] sig [= expr];` member of a clocking block. `skew_raw`
/// holds any explicit skew text (`#1`, `#1step`, …) so elaborate can honest-loud it
/// (v1 = default skew only); `None` is the default skew.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ClockingItem {
    pub dir: ClockingDir,
    pub skew_raw: Option<String>,
    pub name: Ident,
    /// The bound expression for `input sig = dut.q;`; `None` ⇒ the signal `name`
    /// itself (`input q;` binds to the net `q` in scope).
    pub expr: Option<Expr>,
    pub span: Span,
}

/// Clocking-item direction (IEEE 1800 §14.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ClockingDir {
    Input,
    Output,
    Inout,
}

/// A `let NAME [(formals)] = expr;` declaration (SVA-REST, IEEE 1800 §11.13). The
/// body is substituted (with positional formal→actual binding) at each use site by
/// elaborate — pure IR-0 (no sim-ir change). Mirrors [`SeqDecl`] but for a plain
/// expression rather than a sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct LetDecl {
    pub name: Ident,
    pub formals: Vec<Ident>,
    pub body: Expr,
    pub span: Span,
}

/// A functional-coverage model `covergroup NAME [@(event)]; (coverpoint EXPR;)*
/// endgroup` (N5). `clock` is the optional sampling event (slice F): each instance
/// auto-samples on it (`always @(clock) inst.sample();`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct CovergroupDecl {
    pub name: Ident,
    pub points: Vec<Coverpoint>,
    pub crosses: Vec<CrossSpec>,
    pub clock: Option<Sensitivity>,
    /// Covergroup-level `option.at_least = N` — the default `at_least` for every
    /// coverpoint that does not override it (slice D). `None` ⇒ 1.
    pub at_least: Option<Expr>,
    pub span: Span,
}

/// `[LABEL:] cross cp_a, cp_b [, …];` — a cross of named coverpoints (N5 slice C).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct CrossSpec {
    pub name: Option<Ident>,
    /// The crossed coverpoint names (labels, or the implicit single-ident name).
    pub points: Vec<Ident>,
    pub span: Span,
}

/// A `[LABEL:] coverpoint EXPR [iff (G)] [{ bin* }];` inside a covergroup.
/// `bins` EMPTY ⇒ auto-bins (the byte-identical legacy path). `iff` is reserved
/// for the guard slice (parsed now, elaborate loud-rejects until implemented).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct Coverpoint {
    pub label: Option<Ident>,
    pub expr: Expr,
    /// Coverpoint-level `iff (G)` sampling guard (slice B).
    pub iff: Option<Expr>,
    /// Explicit bin list. EMPTY ⇒ auto-bins fallback (byte-identical).
    pub bins: Vec<BinSpec>,
    /// `option.at_least = N` — a bin is covered only after N hits (slice D). `None`
    /// ⇒ inherit the covergroup default (else 1).
    pub at_least: Option<Expr>,
    /// `option.weight = N` — this coverpoint's weight in the covergroup average
    /// (slice D). `None` ⇒ 1.
    pub weight: Option<Expr>,
    pub span: Span,
}

/// One explicit bin inside a coverpoint body: `KIND NAME[array] = RHS [iff (G)];`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct BinSpec {
    pub name: Ident,
    pub kind: BinKind,
    pub array: BinArray,
    /// Value set (range list). EMPTY iff `is_default` (a `default` catch-all bin).
    pub values: Vec<CoverRange>,
    pub is_default: bool,
    /// Per-bin `iff (G)` guard (slice B).
    pub iff: Option<Expr>,
    pub span: Span,
}

/// `bins` (regular, counts), `ignore_bins` (excluded), `illegal_bins` (runtime error).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum BinKind {
    Regular,
    Ignore,
    Illegal,
}

/// Bin array form: `b` (scalar), `b[]` (one bin per value), `b[N]` (fixed N bins).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum BinArray {
    Scalar,
    Unsized,
    Fixed(Expr),
}

/// One open_range_list entry: a single value (`lo==hi`) or inclusive `[lo:hi]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct CoverRange {
    pub lo: RangeEnd,
    pub hi: RangeEnd,
}

/// A range endpoint: a constant expression, or `$` (the coverpoint type extreme).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum RangeEnd {
    Val(Expr),
    TypeExtreme,
}

/// A covergroup instance declaration `CG_TYPE NAME = new;` (N5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct CoverInstance {
    pub cg_type: Ident,
    pub name: Ident,
    pub span: Span,
}

/// An interface modport: a named direction view over interface members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ModportDecl {
    pub name: Ident,
    /// `(dir, member)` pairs in source order; the direction is sticky across
    /// commas (`input a, b` ⇒ both inputs).
    pub ports: Vec<(PortDir, Ident)>,
    pub span: Span,
}

/// `typedef <kind> name;` (SV user-defined type, Phase-2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct TypedefDecl {
    pub name: Ident,
    pub kind: TypedefKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum TypedefKind {
    /// `typedef enum [base] { RED, GREEN=5, … } color_t;` — labels become module
    /// constants; the type is the (default int) base. `base` is the optional packed
    /// base range (`enum logic [1:0] {…}`); `signed` is the base's DECLARED signedness
    /// (`enum byte {…}` / `enum logic signed [N] {…}` → true), so a label reference is
    /// lowered with the enum's sign — a POSITIVE label of a signed enum stays SIGNED in
    /// a relational/collective context (§4.5.158), not the value-inferred unsigned.
    Enum {
        base: Option<Range>,
        signed: bool,
        labels: Vec<EnumLabel>,
    },
    /// `typedef logic [7:0] byte_t;` — a plain type alias. The parser resolves
    /// `byte_t x;` to this underlying net/var type directly; elaborate is a no-op.
    Alias {
        /// The aliased type ([`DataType::new_net`]): kind, effective sign, first packed
        /// dim and the further ones, as a `NetVarDecl` of the type would carry them.
        dtype: DataType,
    },
    /// `typedef struct packed { logic [7:0] a; logic [3:0] b; } pkt_t;` — a packed
    /// struct. The parser lays members MSB-first into one flat `logic` vector and
    /// desugars `s.a` to a constant part-select; elaborate is a no-op.
    Struct { members: Vec<StructMember> },
}

/// One enum label: `RED` or `GREEN = 5`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct EnumLabel {
    pub name: Ident,
    pub value: Option<Expr>,
}

/// One packed-struct member: `logic [7:0] a;`. v1 members are scalar/vector
/// net/var types with a constant-literal range (no nested struct / param width).
/// `dtype.packed_dims()` carries the INNER packed dims of a multi-dimensional packed
/// member (`logic [1:0][3:0] m` → `range = [1:0]`, packed dims `[[3:0]]`); it is empty
/// for an ordinary single-dim member. The member's flat bit width is `range` width ×
/// ∏(packed dim widths); each first-level element (`m[i]`) is ∏(packed dims) bits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct StructMember {
    pub name: Ident,
    /// The member's data type ([`DataType::new_net`]).
    pub dtype: DataType,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct DefparamItem {
    pub assigns: Vec<(HierPath, Expr)>,
    pub span: Span,
}

// ──────────────────── PortDecl (non-ANSI body dir) ────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct PortDecl {
    pub dir: PortDir,
    /// The declaration's data type ([`DataType::new_port`]; `output reg` ⇒ kind
    /// `Kind(Reg)`, no keyword ⇒ `Implicit`). One packed dim: `packed_dims()` is empty
    /// (a multi-dimensional typedef is refused here).
    pub dtype: DataType,
    pub names: Vec<Ident>, // `input [3:0] a, b;`
    /// UNPACKED dims per name, parallel to `names` (empty vec = scalar). A
    /// separate vector rather than a declarator type so the frozen `names`
    /// shape is untouched; `parse_port_decl` always pushes one entry per name.
    pub unpacked: Vec<Vec<Dim>>,
    /// §3 ⑤ⓕ: when this declaration's type came from an OVERRIDABLE `parameter
    /// type T`, the name of the synthesized shape parameter (`T$s`). `None` for
    /// every declaration written with an explicit type, which is every declaration
    /// that predates the carrier. `signed` / the 2-state half of the kind are
    /// parse-time scalars stamped from the DEFAULT type (`dtype.signed`, `dtype`'s
    /// kind); elaborate folds `T$s` per INSTANCE (bit 0 = signed, bit 1 = 2-state) and
    /// lets the override's shape win, the same way `dtype.range` already names `T$w` so
    /// the WIDTH follows.
    pub shape_param: Option<Ident>,
    pub span: Span,
}

// ──────────────────────────── ParamDecl ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ParamDecl {
    pub kind: ParamKind,
    /// The declared type ([`DataType::new_param`]): the signing keyword and the
    /// declared kind as written (a record no reader trusts yet — Q-PARAM2STATE), the
    /// effective sign, and the range (the product range of a multi-dimensional packed
    /// prefix: the packed dims are not recorded here).
    pub dtype: DataType,
    /// The parameter's VALUE class (`int` = `integer` = `Integer`; `bit` / `logic` /
    /// `reg` / `byte` … = `Implicit` + a range). Not the declared kind: see
    /// `dtype.kind()`. The two disagree by construction (the header array twin keeps
    /// `Implicit` here while `dtype` records `parameter int A [2]`'s `Kind(Int)`).
    pub ty: ParamType,
    pub name: Ident,
    pub value: Expr, // RHS const-expr (required)
    pub span: Span,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ParamKind {
    Parameter,
    Localparam,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ParamType {
    Implicit,
    Integer,
    Real,
    Realtime,
    Time,
}

// ──────────────────────────── NetVarDecl ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct NetVarDecl {
    /// The declaration's data type ([`DataType::new_net`]): kind, effective sign,
    /// `range` the packed/vector `[msb:lsb]` (the FIRST/outer packed dim) and
    /// `packed_dims()` the ADDITIONAL ones (`logic [3:0][7:0]` ⇒ `packed=[[7:0]]`).
    pub dtype: DataType,
    /// IEEE §6.1.3 net declaration delay (`wire #3 w = a;` / `wire #(2,3) w = a;`).
    /// Applies to EVERY net-declaration-assignment in this decl, identical to a
    /// delay on the equivalent `assign #d net = expr;`. `None` = no delay (the
    /// common case → byte-identical). Parsed only for NET kinds (a `#` after a
    /// variable range stays a loud error). Var kinds always carry `None`.
    pub delay: Option<Delay>,
    pub names: Vec<DeclName>, // one decl, possibly many names
    /// B4: per-declaration lifetime OVERRIDE (`automatic int x;` / `static int y;`).
    /// `Some(true)` = automatic, `Some(false)` = static, `None` = follow the
    /// enclosing function/task default. Honored only on a frame function/task
    /// body_decl (IEEE §6.21; iverilog rejects the override outright).
    pub lifetime: Option<bool>,
    /// N7: when `dtype`'s kind is `ClassHandle`, the declared class name (`Packet p;` ⇒
    /// `Some("Packet")`). `None` for every non-class declaration.
    pub class_type: Option<Ident>,
    /// ⓑ-breadth (§8.25): a parameterized class handle's specialization arguments
    /// (`C #(16) h;` ⇒ `[16]`). Empty = the default specialization (or a
    /// non-parameterized class). Elaborate folds these to the monomorphized class.
    pub class_args: Vec<Expr>,
    /// A2a: this decl was DESUGARED from a body `localparam <type> NAME [dims] =
    /// '{…}` (an array parameter, IEEE §6.20.2). The storage is an ordinary
    /// variable array, but elaborate registers the net as an elaboration
    /// constant so any later write (assignment / force / $readmem / …) is a
    /// loud error — a parameter must never be silently mutable. `false` for
    /// every genuine net/variable declaration.
    pub const_param: bool,
    /// §3 ⑤ⓕ: when this declaration's type came from an OVERRIDABLE `parameter
    /// type T`, the name of the synthesized shape parameter (`T$s`). `None` for
    /// every declaration written with an explicit type, which is every declaration
    /// that predates the carrier. `signed` / the 2-state half of the kind are
    /// parse-time scalars stamped from the DEFAULT type (`dtype.signed`, `dtype`'s
    /// kind); elaborate folds `T$s` per INSTANCE (bit 0 = signed, bit 1 = 2-state) and
    /// lets the override's shape win, the same way `dtype.range` already names `T$w` so
    /// the WIDTH follows.
    pub shape_param: Option<Ident>,
    /// §3.b cont-array-typedef-elem: the data type is a user typedef of an integral
    /// packed type other than an enum — a packed struct or union, or an alias of a
    /// vector or packed array — whose every part has the state its recorded `kind`
    /// says (no `enum bit [N]`, whose layout is never recorded exact, anywhere in it,
    /// and no 2-state member beside a 4-state one), whose every bound — its own, its
    /// member types', and any written after the type name — is written as an integer
    /// literal (a name or a `$bits(T)` is read where the parser folds it, not where the
    /// type was declared), and which is neither a type parameter nor an unpacked-array
    /// typedef.
    /// Such a type is equivalent (IEEE 1800 §6.22.2) to every integral packed type of
    /// its width, state and signedness, so a whole array of it can be copied element
    /// by element. `false` for every declaration written with a built-in type, which
    /// is every declaration that predates the field.
    pub integral_typedef: bool,
    /// §3.a ⑤ⓚ: the members of the packed-struct type this declaration names, as the
    /// parser resolved the type AT the declaration — from the typedef entry that gave
    /// the declaration its range, never from a table keyed by the type's name. Set
    /// only when that type is a packed struct laid out exactly (every member's bounds
    /// literal, one state throughout) with no packed-struct member, and nothing is
    /// written after the type name. Elaborate reads it to type an assignment pattern
    /// that is an arm of `?:` (IEEE 1800-2017 §10.8). Empty for every other
    /// declaration, which is every declaration that predates the field.
    pub pattern_members: Vec<PatternMember>,
    pub span: Span,
}
/// One member of a packed struct, in declaration order (the first is the MSB):
/// its name, its width and whether it is 2-state. See `NetVarDecl::pattern_members`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct PatternMember {
    pub name: String,
    pub width: u32,
    pub two_state: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct DeclName {
    pub name: Ident,
    pub unpacked: Vec<Dim>, // memory dims: reg [7:0] mem [0:255] / mem [256]
    pub init: Option<Expr>, // net/var initializer `= expr`
    pub span: Span,
}
/// An unpacked array dimension. `[msb:lsb]` (V2005) OR `[size]` (SV size-form).
/// (verdict M3: the AST must represent both; the parser accepts `[size]` too.)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum Dim {
    Range(Range), // [hi:lo]
    Size(Expr),   // [N]
    /// `[]` — dynamic array (v5 ⑥).
    Dyn,
    /// `[$]` queue; `[$:N]` bounded queue (bound PARSED, elaborate loud-rejects
    /// it — bounded queues are outside the MVP).
    Queue(Option<Expr>),
    /// `[int]` / `[bit [31:0]]` / `[time]` / `[string]` — associative array key
    /// type (integral keys live in the engine's signed-i64 domain; string keys in
    /// the byte-string domain, v6).
    Assoc(AssocKey),
}

/// Assoc-array key type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum AssocKey {
    /// §5.2 row 20: an integral key written as a data type — a keyword atom
    /// (`[int]`, `[int unsigned]`, `[integer]`, `[byte]`), a vector
    /// (`[bit [31:0]]`, `[logic signed [7:0]]`, `[bit [1:0][3:0]]`) or a typedef
    /// name resolved by the parser (`[addr_t]`, an enum). Elaborate folds its
    /// width and sign and converts every index expression to that type (IEEE
    /// 1800-2017 §7.8.4) before the engine's signed-i64 key domain sees it; a
    /// type the domain cannot hold exactly (wider than 64 bits, or 64-bit
    /// unsigned) is refused by name.
    Typed(Box<AssocKeyType>),
    /// `[time]` — the i64 engine domain with no conversion (the pre-row-20
    /// behaviour, kept: `time` is 64-bit unsigned, so a key at or above 2^63
    /// orders as negative; ROADMAP §2).
    Time,
    /// `[string]` (v6) — byte-string keys (contextual keyword: `string` stays
    /// a plain identifier everywhere else).
    Str,
}

/// §5.2 row 20: the integral type of an associative-array key, as written (or as
/// the typedef it names resolved to). `dtype` ([`DataType::new_assoc_key`]) holds the
/// data-type keyword as its kind (`Bit`, `Logic`, `Reg`, `Int`, `Integer`, `Byte`,
/// `Shortint`, `Longint`, `Time`), the effective sign, the packed dimensions, and the
/// signing keyword as written (`Implicit` when none was, which a typedef-named key
/// always is); `named` says whether the key was spelled by a typedef name
/// (`[addr_t]`) rather than by keywords. A bare keyword atom with no signing keyword
/// (`[int]`, `[byte]`, …) is the spelling that predates row 20, and elaborate keeps
/// that spelling's pre-row-20 index, `foreach`, iteration-variable, copy and `%p`
/// behaviour; `[int signed]` was never accepted before and is a typed key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct AssocKeyType {
    pub dtype: DataType,
    pub named: bool,
    pub span: Span,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum NetVarKind {
    // nets
    Wire,
    Tri,
    Wand,
    Triand,
    Wor,
    Trior,
    Tri0,
    Tri1,
    Supply0,
    Supply1,
    Trireg,
    Uwire,
    // variables
    Reg,
    Logic,
    Integer,
    Real,
    Realtime,
    Time,
    /// `event e;` (v5 batch B — elaborate desugars it to a 64-bit counter reg).
    Event,
    /// SV `string` variable (v7 P2-C — heap-handle storage, dyn precedent).
    String,
    // SV 2-state integer types (SVPART): X-free — they default-initialise to 0,
    // never X. `bit` carries an optional packed range (default 1-bit, unsigned);
    // `byte`/`shortint`/`int`/`longint` are signed atom types of fixed width
    // (8/16/32/64). Stored like a `reg` in the IR; only the init differs.
    Bit,
    Byte,
    Shortint,
    Int,
    Longint,
    /// SV class-typed handle variable (N7). The declared class NAME rides the
    /// sibling `NetVarDecl.class_type` field (this enum stays `Copy`). Lowered by
    /// elaborate to a 32-bit `NetKind::Integer` net holding an object-id (0 =
    /// `null`) + a `class_handle_nets` sidecar entry; the object itself lives in
    /// the engine `class_heap`. Pure IR-0 (no sim-ir change).
    ClassHandle,
    /// SV `virtual INTERFACE vif;` handle (ⓑ-breadth, §25.9). The interface type
    /// name rides `NetVarDecl.class_type`. Elaborate resolves it as a STATIC ALIAS:
    /// when `vif` is bound once to a concrete interface instance (`vif = bif;`),
    /// every `vif.member` access is symbol-aliased to that instance's flattened net.
    /// Dynamic / conditional re-binding is a v1 loud-reject (never silent).
    VirtualIface,
}

/// IEEE 1800-2017 A.2.2.1 `signing ::= signed | unsigned`, as written on a
/// declaration: `Implicit` when no keyword was written. The EFFECTIVE sign is
/// [`DataType::signed`]; this only says which keyword the source spelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum Signing {
    Implicit,
    Signed,
    Unsigned,
}

impl Signing {
    /// The keyword a parser's `Option<bool>` signing slot read: `None` ⇒ none was
    /// written, `Some(true)` ⇒ `signed`, `Some(false)` ⇒ `unsigned`.
    pub fn from_written(written: Option<bool>) -> Signing {
        match written {
            None => Signing::Implicit,
            Some(true) => Signing::Signed,
            Some(false) => Signing::Unsigned,
        }
    }
}

/// The kind half of a declaration's [`DataType`]: three answers a reader can tell
/// apart. Read it through [`TypeKind::net`] / [`TypeKind::port`] where the container
/// always records one, and match it exhaustively anywhere else (no `_` arm: a
/// `NotRecorded` read as `Implicit` is a wrong answer, not a default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum TypeKind {
    /// No data-type keyword and no type name (A.2.2.1 `implicit_data_type`): a port
    /// or formal with no net/var keyword, an untyped parameter.
    Implicit,
    /// The kind as the parser keeps it — resolved through a typedef where the
    /// declaration names one. On nets this is the NET TYPE (`wire`, `tri`, …), which
    /// A.2.2.1's `data_type` does not hold (A.2.1.3 `net_type`).
    Kind(NetVarKind),
    /// The parser keeps no kind a reader may trust: a parameter typed by an enum, a
    /// struct (exact, symbolic or a chained alias of one), a union or a type
    /// parameter, and every function return.
    NotRecorded,
}

impl TypeKind {
    /// The kind of a container that always records one (a net or variable, a struct
    /// member, an associative key, a typedef alias).
    pub fn net(self) -> NetVarKind {
        match self {
            TypeKind::Kind(k) => k,
            TypeKind::Implicit | TypeKind::NotRecorded => {
                unreachable!("a net / variable / member / key data type records its kind")
            }
        }
    }

    /// A port's or formal's net/var keyword: `None` when none was written.
    pub fn port(self) -> Option<NetVarKind> {
        match self {
            TypeKind::Implicit => None,
            TypeKind::Kind(k) => Some(k),
            TypeKind::NotRecorded => unreachable!("a port data type records its keyword"),
        }
    }
}

/// The data type of one declaration, held whole by every declaration container
/// (`NetVarDecl`, `AnsiPort`, `PortDecl`, `TfPort`, `StructMember`, `AssocKeyType`,
/// `ParamDecl`, `FunctionDef`'s return, `TypedefKind::Alias`). IEEE 1800-2017
/// A.2.2.1: `data_type ::= integer_vector_type [signing] {packed_dimension} | …`;
/// unpacked dimensions belong to the declarator (`DeclName::unpacked`,
/// `AnsiPort::unpacked`, …), not here.
///
/// Built only through one constructor per container family, each admitting only
/// that family's states: a net, member, key or alias always has `Kind(_)`; only a
/// parameter and an associative key record a signing keyword; only a parameter can be
/// `NotRecorded`, and a function return always is.
///
/// * `kind` — [`TypeKind`]. On a `ParamDecl` it is the declared-kind record
///   (`int` ≠ `integer`, `bit` ≠ `logic` ≠ `reg`). Elsewhere it is the parser's
///   resolved kind, which for `enum bit [N]` is `Bit` with a layout never
///   recorded exact — nothing here says so. On an `AnsiPort` whose `iface` is
///   set, `Implicit` is a placeholder (an interface port has no data type).
/// * `signing` — the keyword written ([`Signing`]), `None` = NOT RECORDED: recorded
///   on `ParamDecl` and `AssocKeyType` only.
/// * `signed` — the EFFECTIVE sign every reader reads. It is NOT a function of
///   (`signing`, `kind`): `typedef logic signed [3:0] st; st v;` writes no keyword on
///   `v` and `v` is signed; a struct's `packed signed` and a type parameter's default
///   type stamp it too.
/// * `range` — the first (outer) packed dimension as the declaration carries it; the
///   PRODUCT range where the parser flattened a multi-dimensional packed type
///   (`ParamDecl`, `TfPort`, a `FunctionDef` return).
/// * packed dims ([`DataType::packed_dims`]) — the further packed dimensions, outer
///   first: `Some` on every container that keeps them (empty = one dimension), `None`
///   = NOT RECORDED where the parser flattened (`ParamDecl`, `TfPort`, `FunctionDef`:
///   the dims live in the parser's `packed_md` binding, and a return's in
///   `FunctionDef::ret_packed`).
///
/// Type facts kept OUTSIDE this record: `shape_param` (a type parameter's override
/// replaces the default-stamped `signed` and 2-state kind per instance — `kind` /
/// `signed` here are the DEFAULT's), `integral_typedef`, `pattern_members`, `iface`,
/// `class_type` / `class_args`, `ParamDecl::ty` (the value class; it disagrees with
/// `kind` by construction at the header array twin, which keeps `ty: Implicit`),
/// `FunctionDef::{ret_packed, ret_type, ret_two_state, ret_string}`,
/// `TypedefKind::Enum`'s base, and the parser's unpacked-array typedef dims: those
/// are part of the named type (IEEE 1800-2017 §6.18 `typedef data_type
/// type_identifier { variable_dimension }`) but reach the declaration as its
/// declarator's unpacked dims, so for such a typedef `DataType` is not the whole type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
#[non_exhaustive]
pub struct DataType {
    kind: TypeKind,
    signing: Option<Signing>,
    pub signed: bool,
    pub range: Option<Range>,
    packed: Option<Vec<Range>>,
}

impl DataType {
    /// A net / variable declaration, a struct member or a typedef alias: the kind is
    /// always recorded, the signing keyword never is, the packed dims always are.
    pub fn new_net(
        kind: NetVarKind,
        signed: bool,
        range: Option<Range>,
        packed: Vec<Range>,
    ) -> DataType {
        DataType {
            kind: TypeKind::Kind(kind),
            signing: None,
            signed,
            range,
            packed: Some(packed),
        }
    }

    /// A module port (`AnsiPort`, `PortDecl`): `net_or_var` is the net/var keyword
    /// (`None` ⇒ none written ⇒ `Implicit`).
    pub fn new_port(
        net_or_var: Option<NetVarKind>,
        signed: bool,
        range: Option<Range>,
        packed: Vec<Range>,
    ) -> DataType {
        DataType {
            kind: net_or_var.map_or(TypeKind::Implicit, TypeKind::Kind),
            signing: None,
            signed,
            range,
            packed: Some(packed),
        }
    }

    /// A task / function formal: as [`DataType::new_port`], with its packed dims
    /// flattened into `range` by the parser (not recorded).
    pub fn new_tf_port(
        net_or_var: Option<NetVarKind>,
        signed: bool,
        range: Option<Range>,
    ) -> DataType {
        DataType {
            kind: net_or_var.map_or(TypeKind::Implicit, TypeKind::Kind),
            signing: None,
            signed,
            range,
            packed: None,
        }
    }

    /// An associative-array key type: the kind is always recorded, and so is the
    /// signing keyword as written (`Implicit` for a typedef-named key).
    pub fn new_assoc_key(
        kind: NetVarKind,
        signing: Signing,
        signed: bool,
        range: Option<Range>,
        packed: Vec<Range>,
    ) -> DataType {
        DataType {
            kind: TypeKind::Kind(kind),
            signing: Some(signing),
            signed,
            range,
            packed: Some(packed),
        }
    }

    /// A value parameter: every kind state is legal, the signing keyword is always
    /// recorded, the packed dims never are (`range` is the product range).
    pub fn new_param(
        kind: TypeKind,
        signing: Signing,
        signed: bool,
        range: Option<Range>,
    ) -> DataType {
        DataType {
            kind,
            signing: Some(signing),
            signed,
            range,
            packed: None,
        }
    }

    /// A function return: neither the kind nor the signing keyword nor the packed
    /// dims are recorded (`FunctionDef`'s `ret_*` fields carry them).
    pub fn new_function_return(signed: bool, range: Option<Range>) -> DataType {
        DataType {
            kind: TypeKind::NotRecorded,
            signing: None,
            signed,
            range,
            packed: None,
        }
    }

    /// The kind record (match it exhaustively).
    pub fn kind(&self) -> TypeKind {
        self.kind
    }

    /// The kind of a container that always records one ([`TypeKind::net`]).
    pub fn net(&self) -> NetVarKind {
        self.kind.net()
    }

    /// A port's or formal's net/var keyword ([`TypeKind::port`]).
    pub fn port(&self) -> Option<NetVarKind> {
        self.kind.port()
    }

    /// The signing keyword as written; `None` = not recorded for this container.
    pub fn signing(&self) -> Option<Signing> {
        self.signing
    }

    /// The packed dims record: `None` where the parser flattened them.
    pub fn packed_record(&self) -> Option<&[Range]> {
        self.packed.as_deref()
    }

    /// The further packed dims of a container that keeps them (outer first).
    pub fn packed_dims(&self) -> &[Range] {
        match &self.packed {
            Some(p) => p,
            None => unreachable!("the packed dims of a flattened declaration are not recorded"),
        }
    }

    /// Mutable [`DataType::packed_dims`] (a monomorphizer substituting bounds).
    pub fn packed_dims_mut(&mut self) -> &mut Vec<Range> {
        match &mut self.packed {
            Some(p) => p,
            None => unreachable!("the packed dims of a flattened declaration are not recorded"),
        }
    }
}

impl NetVarKind {
    /// True for the wire-family NET kinds (as opposed to variable kinds). Only a
    /// net kind may carry an IEEE §6.1.3 net-declaration delay (`wire #3 w = a`).
    pub fn is_net(self) -> bool {
        use NetVarKind::*;
        matches!(
            self,
            Wire | Tri
                | Wand
                | Triand
                | Wor
                | Trior
                | Tri0
                | Tri1
                | Supply0
                | Supply1
                | Trireg
                | Uwire
        )
    }
}

/// `[msb:lsb]`. Bounds are exprs (usually const), NOT pre-evaluated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct Range {
    pub msb: Expr,
    pub lsb: Expr,
    pub span: Span,
}

// ─────────────────────── ContinuousAssign ───────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ContinuousAssign {
    pub delay: Option<Delay>,
    pub assigns: Vec<(Lvalue, Expr)>, // assign a=b, c=d;
    pub span: Span,
    /// Did this come from a GATE primitive desugar (`not (Ax, AN);`) rather than a
    /// user `assign`? IEEE 1364-2005 §3.5 makes every gate TERMINAL an implicit-net
    /// position — both the driven one and the read ones — while a user `assign`
    /// implies a net only on its LHS (an undeclared name in an ordinary rhs is an
    /// error, iverilog-pinned). The desugar erases that distinction, so it is
    /// recorded here.
    pub from_gate: bool,
}
/// `#d` | `#(d)` | `#(rise,fall)` | `#(rise,fall,turnoff)`. Each value is a
/// `MinTypMax`-or-plain expr (verdict M2 — `#(1:2:3)` is legal). The parser stores
/// each delay value via `Expr` (mintypmax surfaces as `ExprKind::MinTypMax`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash)]
pub struct Delay {
    pub values: Vec<Expr>,
    pub span: Span,
}

// ───────────────── ProceduralBlock + Sensitivity [A] ─────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ProceduralBlock {
    pub kind: ProcKind,
    pub sensitivity: Option<Sensitivity>, // only general `always @(…)`
    pub body: Box<Stmt>,                  // usually Block; stub-parsed in PR1
    pub span: Span,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ProcKind {
    Initial,
    Always,
    AlwaysFf,
    AlwaysComb,
    AlwaysLatch,
    /// `final` (P2-E): a zero-time one-shot at end of simulation (IEEE
    /// §9.2.3 — timing controls inside are illegal, loud at elaborate).
    Final,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum Sensitivity {
    Star,                 // @(*) / @* (both map here; M5 note)
    List(Vec<EventExpr>), // @(posedge clk or negedge rst or a)
}
/// Intra-assignment EVENT control after `=`/`<=` (IEEE 1800 §9.4.5): `@(event)` or
/// `repeat(n) @(event)`. The RHS (and any LHS index) is captured at the statement,
/// then the value is written after the event occurs (`repeat` times when present).
/// On `Stmt::Blocking` the process BLOCKS until the write; on `Stmt::NonBlocking`
/// (slice N1) it does NOT block — a detached helper performs the NBA write later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct IntraEvent {
    /// `repeat(n)` count; `None` is a plain `@(event)` (one occurrence).
    pub repeat: Option<Expr>,
    pub ctrl: Sensitivity,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct EventExpr {
    pub edge: Edge,
    pub expr: Expr,
    /// G7 (IEEE 1800 §9.4.2.3): an optional `iff <expr>` guard — the event fires only
    /// when this condition is true at the edge instant. Elaborate desugars a single
    /// guarded term `@(posedge clk iff en) S` to `@(posedge clk) if (en) S`.
    pub iff: Option<Expr>,
    pub span: Span,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum Edge {
    Posedge,
    Negedge,
    NoEdge,
}

// ──────────────────────────── Statement [A] ────────────────────────────
// FULL variant set frozen NOW (verdict M7): SchemaHash will eventually hash this
// enum, so adding `Fork`/`Assign`/`Deassign`/`Force`/`Release` later would flip the
// schema. The grammar §2.7 superset is adopted; parsing of all of these is deferred
// to PR2 (PR1 only constructs `Block`/`Error`/`Null` via the recovering stub).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
// Q-NAMERES S1: an explicit one-byte tag. Without it the wider `Ident` (+8, `id`) moved
// this enum's tag into a String capacity niche, and every `match` on it in the
// elaborator's evaluators paid a 64-bit decode (COSTATTR Q2). Not on the wire (serde
// does not read `repr`), not in the schema shape. `ConcurrentAssert.consequent_clock` is
// boxed so the enum stays 464 bytes with that tag: `ConcurrentAssert` is the widest
// variant (463 bytes with the tag) ; with the clock inline and `PkgScoped.pkg` inline
// the enum is 512. The `hdl-ast` test `layout_ratchet` pins the sizes.
#[repr(u8)]
pub enum Stmt {
    Blocking {
        lhs: Lvalue,
        delay: Option<Delay>,
        /// Intra-assignment event control `= @(ev) rhs` / `= repeat(n) @(ev) rhs`
        /// (mutually exclusive with `delay`). `None` for a plain `=`.
        event: Option<IntraEvent>,
        rhs: Expr,
        span: Span,
    }, // =
    NonBlocking {
        lhs: Lvalue,
        delay: Option<Delay>,
        /// Intra-assignment event control `<= @(ev) rhs` / `<= repeat(n) @(ev) rhs`
        /// (mutually exclusive with `delay`). `None` for a plain `<=`. (Slice N1.)
        event: Option<IntraEvent>,
        rhs: Expr,
        span: Span,
    }, // <=
    If {
        cond: Expr,
        then_s: Box<Stmt>,
        else_s: Option<Box<Stmt>>,
        span: Span,
        /// `Some` when this `if` is the parser's desugar of a simple immediate
        /// assertion (`assert (c) …` / `assume (c) …`, IEEE 1800-2017 §16.3): the
        /// directive it was written with. Elaborate reads it for the implicit
        /// sensitivity only: both arms are lowered as the assertion's action blocks
        /// (`read_set::MARK_ACTION`, §9.2.2.2.1), the condition as an `if` condition;
        /// the hoist and SVA rebuilders carry it. Gating the statement on the runtime
        /// assertion enable (§20.11) is not built (ROADMAP §5.2 row 73). Every other
        /// `if`, user-written or synthesized, is `None`.
        assertion: Option<AssertDirective>,
    },
    /// SV `return [expr];` (N7 — used pervasively by class methods). In a value
    /// function/method, `expr` assigns the return var; in a void task/method,
    /// `expr` is absent. Lowers to a return-var assign + a jump to the body exit.
    Return {
        value: Option<Expr>,
        span: Span,
    },
    /// `case`/`casez`/`casex (e) …` and `case (e) inside …` (`kind`); the labels of an
    /// `Inside` case have the shape [`case_inside`] defines.
    Case {
        kind: CaseKind,
        scrutinee: Expr,
        items: Vec<CaseItem>,
        span: Span,
    },
    For {
        init: Box<Stmt>,
        cond: Expr,
        step: Box<Stmt>,
        body: Box<Stmt>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    Repeat {
        count: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    Forever {
        body: Box<Stmt>,
        span: Span,
    },
    Block {
        label: Option<Ident>,
        decls: Vec<NetVarDecl>,
        stmts: Vec<Stmt>,
        span: Span,
    },
    Fork {
        label: Option<Ident>,
        decls: Vec<NetVarDecl>,
        stmts: Vec<Stmt>,
        join: JoinKind,
        span: Span,
    },
    SysTaskCall {
        name: Ident,
        args: Vec<Expr>,
        span: Span,
    }, // $display(...); name retains `$`
    UserTaskCall {
        name: HierPath,
        args: Vec<Expr>,
        span: Span,
    },
    /// `obj.randomize() with { … };` as a void statement (result discarded). The
    /// inline constraints ride a per-call `randomize_with` sidecar (B-CRV final).
    RandomizeWith {
        name: HierPath,
        args: Vec<Expr>,
        constraints: Vec<Expr>,
        span: Span,
    },
    DelayCtrl {
        delay: Delay,
        body: Option<Box<Stmt>>,
        span: Span,
    }, // #d stmt
    EventCtrl {
        ctrl: Sensitivity,
        body: Option<Box<Stmt>>,
        span: Span,
    }, // @(…) stmt
    EventTrigger {
        name: HierPath,
        span: Span,
    }, // -> ev ;
    Wait {
        cond: Expr,
        body: Option<Box<Stmt>>,
        span: Span,
    },
    Disable {
        target: HierPath,
        span: Span,
    },
    /// `wait fork;` (IEEE §9.6.1) — block until all child processes forked by
    /// the current process complete. v8 AST flip; parser/elaborate wired in the
    /// wait-fork feature slice (the bump leaves it shape-only).
    WaitFork {
        span: Span,
    },
    /// Concurrent assertion subset (SVA, Phase-3): `assert property(@(clk) a
    /// |-> b)` / `|=>`. The antecedent is a `Sequence` (slice S4 added bounded
    /// `##n` cycle-delay + `[*n]` consecutive repetition; a flat boolean is
    /// `Sequence::Boolean`); the consequent stays a flat boolean `Expr`. The
    /// parser/elaborate desugar (shift-register pipeline + clocked `$error`)
    /// lands in the SVA feature slices.
    ConcurrentAssert {
        clock: Sensitivity,
        /// Optional `disable iff (expr)` reset (slice S12, IEEE 1800 §16.12.7):
        /// when the (clock-sampled) condition is true the attempt is aborted (no
        /// pass/fail) and in-flight pipeline/pending state is cleared.
        disable_iff: Option<Expr>,
        antecedent: Sequence,
        implication_kind: ImplicationKind,
        /// The consequent. Slice S14 generalized this from a flat boolean `Expr`
        /// to a `Sequence` (`a |-> b ##1 c`); a plain boolean consequent is
        /// `Sequence::Boolean(_)` and keeps the byte-identical lowering.
        consequent: Sequence,
        /// Optional CONSEQUENT clocking event (slice A3, multi-clock): the leading
        /// `@(c2)` of `@(c1) ante |=> @(c2) cons`. `None` = single-clock (the byte-
        /// identical lowering). `Some(c2)` selects the two-process handoff synthesis
        /// (a c1-clocked sampler + a c2-clocked consumer); only valid with `|=>`.
        consequent_clock: Option<Box<Sensitivity>>,
        /// Optional action block (slice S11, IEEE 1800 §16.14.1):
        /// `assert property(...) [pass] [else fail]`. `pass` runs on a
        /// non-vacuous success, `fail` (the `else` statement) replaces the
        /// default `$error` on a violation. A bare `assert property(...);` leaves
        /// both `None` (default $error, no pass action).
        pass: Option<Box<Stmt>>,
        fail: Option<Box<Stmt>>,
        /// Property-expression tree (slice N2d): the `and`/`or`/recursive-property
        /// layer above a flat implication. `None` (the common case) means the
        /// property is a single flat implication carried by the
        /// `antecedent/implication_kind/consequent` fields above — the byte-
        /// identical lowering. `Some(_)` means the body uses property-level
        /// `and`/`or` (or a legal tail-`|=>` recursion); the flat fields then hold
        /// placeholders and elaborate's `synth_prop_expr` reduces the tree to a
        /// per-clock boolean violation check. Pure IR-0 (no sim-ir change).
        prop_expr: Option<PropExpr>,
        /// Sequence/property LOCAL VARIABLE declarations (slice N2c, IEEE §16.10):
        /// the `int x;` at the body start. Empty (the common case) keeps the
        /// byte-identical lowering — the data-tracking machinery only activates when
        /// a declaration (and a `MatchItem` capture) is present. Out-of-band of the
        /// frozen sim-ir (elaborate lowers it to extra regs + NBA shifts, pure IR-0).
        local_vars: Vec<SvaLocalDecl>,
        span: Span,
    },
    // procedural-continuous family (§2.7):
    Assign {
        lhs: Lvalue,
        rhs: Expr,
        span: Span,
    }, // procedural `assign lv = e;`
    Deassign {
        lhs: Lvalue,
        span: Span,
    },
    Force {
        lhs: Lvalue,
        rhs: Expr,
        span: Span,
    },
    Release {
        lhs: Lvalue,
        span: Span,
    },
    /// Deferred immediate assertion (IEEE 1800-2017 §16.4): `assert #0 (c)` is
    /// the Observed-deferred form, `assert final (c)` the Reactive-deferred form.
    /// Unlike a plain immediate `assert` (which stays `Stmt::If`), the condition
    /// is sampled WHEN REACHED but the pass/fail action MATURES in a later
    /// scheduling region with flush-on-re-reach (§4.4). The desugar mirrors `If`:
    /// `then_s` is the pass action (`Null` when none), `else_s` the fail action
    /// (the synthesized `$error("Assertion failed")` when there is no `else`).
    DeferredAssert {
        region: AssertDefer,
        cond: Expr,
        then_s: Box<Stmt>,
        else_s: Box<Stmt>,
        span: Span,
        /// The directive the assertion was written with (`assert` or `assume`).
        directive: AssertDirective,
    },
    /// Cover property (SVA-REST, IEEE 1800 §16.13): `cover property(@(clk) seq);`.
    /// In simulation this COUNTS sequence matches and reports the hit count at
    /// end-of-sim (a coverage statement, not a pass/fail assertion). The desugar is a
    /// synthesized clocked counter + a `final` `$display` of the hit count — pure
    /// IR-0. A bare boolean `seq` is `Sequence::Boolean`.
    CoverProperty {
        clock: Sensitivity,
        disable_iff: Option<Expr>,
        seq: Sequence,
        span: Span,
    },
    Null(Span), // bare ;
    /// Recovery placeholder for an unparseable / not-yet-implemented statement.
    Error(Span),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum JoinKind {
    Join,
    JoinAny,
    JoinNone,
}
/// Maturation region of a deferred immediate assertion (IEEE 1800 §16.4 / §4.4).
/// `assert #0` → Observed, `assert final` → Reactive. The plain immediate
/// `assert` carries no `AssertDefer` (it stays `Stmt::If`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum AssertDefer {
    /// `assert #0` — matures in the Observed region.
    Observed,
    /// `assert final` — matures in the Reactive region.
    Reactive,
}
/// The directive of an immediate or deferred assertion (IEEE 1800-2017 §16.3,
/// Table 20-7's directive types). Only `assert` and `assume` parse as an immediate
/// or deferred assertion; an immediate `cover` is not parsed (loud).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum AssertDirective {
    /// `assert (c) …` / `assert #0 (c) …` / `assert final (c) …`.
    Assert,
    /// `assume (c) …` and its deferred forms.
    Assume,
}
/// SVA implication operator (Phase-3 subset). `|->` checks the consequent in the
/// SAME clock tick as the antecedent match (overlapping); `|=>` checks it on the
/// NEXT tick (non-overlapping).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ImplicationKind {
    /// `|->` overlapping — consequent evaluated in the same tick.
    Overlap,
    /// `|=>` non-overlapping — consequent evaluated on the next clock tick.
    NonOverlap,
}
/// SVA sequence (Phase-3 subset, slice S4). A sequence describes a multi-clock
/// match pattern in a concurrent assertion's antecedent. Slice S4 supports only
/// bounded compile-time-constant forms (`min == max`); ranges (`##[m:n]`,
/// `[*m:n]`), unbounded (`[*0:$]`), goto/nonconsecutive (`[->n]`/`[=n]`),
/// `throughout`/`within` and multi-clock are deferred (loud parse errors). The
/// elaborate desugar lowers a `Sequence` to a synthesized shift-register pipeline
/// of 1-bit pending registers inside the clocked checker — pure IR-0, no sim-ir
/// change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum Sequence {
    /// A boolean leaf term. A flat property antecedent (`a |-> b`) is
    /// `Boolean(a)`.
    Boolean(Expr),
    /// `lhs ##min rhs` cycle-delay concatenation. Slice S4 emits only
    /// `min == max` (a constant delay; `max` is `Some(min)`); `##0` is
    /// same-cycle fusion, `##1` next cycle. The range form keeps `max` for
    /// forward compatibility but the parser rejects `min != max` (deferred).
    Delay {
        min: u32,
        max: Option<u32>,
        lhs: Box<Sequence>,
        rhs: Box<Sequence>,
    },
    /// Repetition. `Consec` (`[*n]`/`[*m:n]`, slices S4/S5) is consecutive;
    /// `Goto` (`[->n]`, slice S8) ends ON the n-th (gap-allowed) occurrence;
    /// `Nonconsec` (`[=n]`, slice S8) allows the match to extend past the n-th.
    /// Goto/Nonconsec require a boolean `seq` operand and a single count
    /// (`min == max`); their ranges are deferred (loud).
    Repeat {
        seq: Box<Sequence>,
        min: u32,
        max: Option<u32>,
        kind: RepeatKind,
    },
    /// `cond throughout seq` (slice S7) — the boolean `cond` must hold at every
    /// clock of `seq`'s match window. Lowered by ANDing `cond` into the seed and
    /// every shift stage of the synthesized pipeline (bounded inner only).
    Throughout { cond: Box<Expr>, seq: Box<Sequence> },
    /// `seq1 within seq2` (slice S9) — `seq1` must match entirely inside a match
    /// of `seq2`. Lowered (bounded both) to `match(seq2) & OR over the seq2
    /// window of registered `match(seq1)`. Top-level antecedent only.
    Within {
        seq1: Box<Sequence>,
        seq2: Box<Sequence>,
    },
    /// A multi-clock re-clocking boundary (slice N2a): `@(clock) seq`. Emitted by
    /// the parser at a `##`-boundary clocking event inside a sequence (e.g.
    /// `a ##1 @(c2) b`), where `clock` re-establishes the sampling clock for `seq`
    /// from that boundary onward (IEEE 1800 §16.13/§16.16 clock flow). Lowered by a
    /// dedicated cross-clock handoff synthesis (`synth_crossclock`); a `Clocked`
    /// node reaching the single-clock sequence pipeline is a routing bug → loud.
    Clocked {
        clock: Sensitivity,
        seq: Box<Sequence>,
    },
    /// A NAMED property/sequence instance: `assert property(NAME)` (a property
    /// instance) or a future parameterized reference. The parser emits this ONLY
    /// at the property-instance position (a bare `NAME` inside a sequence body
    /// still parses as `Boolean(Ident)` and is resolved against the sequence
    /// table at elaborate). `args` is reserved for the formal-arguments follow-on
    /// (the current subset rejects a non-empty list loud); carrying the field now
    /// means that slice adds NO further `.vu` AST-hash re-pin. Elaborate inlines
    /// the named declaration's body, so this is pure IR-0 (no sim-ir change).
    Instance {
        name: Ident,
        args: Vec<Expr>,
        span: Span,
    },
    /// A sequence MATCH-ITEM with local-variable assignments (slice N2c, IEEE
    /// 1800-2017 §16.10): `(b, x = e {, y = f})` — a boolean term `b` that, when it
    /// matches, CAPTURES one or more local variables. The capture is a
    /// data-tracking idiom (`(req, d=data) ##1 grant |-> (rdata == d)`): the value
    /// is read at a LATER term/consequent within the same match attempt. Elaborate
    /// lowers a FIXED-DELAY single-capture carrier to a parallel DATA shift register
    /// shifted in lockstep with the liveness pipeline (the shift register has at
    /// most one attempt per stage → no collision); ranged delays (which let two
    /// attempts CONVERGE on one stage, a data collision) are loud-rejected.
    MatchItem {
        seq: Box<Sequence>,
        /// `(name, expr)` captures — the assigned local variable(s) and the value
        /// expression captured when `seq` matches. v1 supports a single capture.
        assigns: Vec<(Ident, Expr)>,
    },
}

/// A sequence/property LOCAL VARIABLE declaration (slice N2c, IEEE 1800-2017
/// §16.10): a typed `int x;` / `bit [7:0] y;` at the body start of a
/// `property`/`assert property`. The declared width/sign governs the synthesized
/// DATA-tracking shift register storage and the read. `init` is the optional `= e`
/// (carried for completeness; the v1 subset loud-rejects a non-`None` initializer
/// since it would need per-attempt re-seeding state).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct SvaLocalDecl {
    pub name: Ident,
    /// Storage width in bits, resolved at parse time from the type keyword
    /// (`int`/`integer` = 32, `byte` = 8, `shortint` = 16, `longint` = 64,
    /// `bit`/`logic`/`reg` = 1 unless a packed range widens it).
    pub width: u32,
    /// Signedness: `int`/`byte`/`shortint`/`longint`/`integer` are signed;
    /// `bit`/`logic`/`reg` are unsigned (matching the 2-state/4-state defaults).
    pub signed: bool,
    /// `true` when the declared type is NOT a synthesizable fixed-width integral
    /// var (`real`/`realtime`/`string`/`event`/class/a net kind). Such a type has
    /// no fixed-width data-tracking shift register in this subset; the parser sets
    /// this flag (the `width`/`signed` fields are a 1-bit placeholder) and elaborate
    /// loud-rejects the capture (`synth_local_var_assert`) — NEVER a silent 1-bit
    /// truncation that would flip the assertion verdict.
    pub unsupported_type: bool,
    pub init: Option<Expr>,
    pub span: Span,
}

/// SVA property expression (slice N2d) — the property-level `and`/`or` /
/// recursive-property layer above a flat implication. A property whose body is a
/// single flat implication (`a |-> b`) does NOT use this enum (it stays in the
/// flat `antecedent/implication_kind/consequent` fields with `prop_expr: None`,
/// byte-identical). A body using `and`/`or`, a parenthesized property, or a
/// (legal tail-`|=>`) self-reference parses to a `PropExpr` tree, and elaborate's
/// `synth_prop_expr` reduces it to a per-clock boolean violation check (pure IR-0).
///
/// A bare property/recursion reference is NOT a dedicated variant — it parses as
/// `Seq(Sequence::Boolean(Ident))` and elaborate resolves the identifier against
/// the property table / the recursive self-name. Precedence (loosest→tightest):
/// `or` < `and` < implication (`|->`/`|=>`, whose LHS is a sequence per IEEE 1800
/// §16.12) < primary (a sequence leaf or a parenthesized property).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum PropExpr {
    /// A bare sequence used as a property — it holds iff the sequence matches this
    /// clock. The subset restricts the operand to a boolean leaf (a multi-term
    /// sequence operand of `and`/`or` is loud-rejected at elaborate).
    Seq(Sequence),
    /// An implication leaf `ante |-> cons` / `ante |=> cons`. Per IEEE the
    /// antecedent is a sequence; the consequent is itself a property expression, so
    /// `1'b1 |=> p` can reference a property name `p` (the recursion site).
    Impl {
        ante: Sequence,
        kind: ImplicationKind,
        cons: Box<PropExpr>,
    },
    /// `lhs and rhs` — both must hold (violation = either side violates).
    And(Box<PropExpr>, Box<PropExpr>),
    /// `lhs or rhs` — at least one must hold (violation = both sides violate).
    Or(Box<PropExpr>, Box<PropExpr>),
    /// `not p` (SVA-REST) — holds iff `p` does NOT hold (violation = `p` holds).
    /// The operand must reduce to a same-clock (skew-0) verdict (a boolean / `|->`
    /// leaf); `not` of a multi-clock-skew (`|=>`) operand is loud-rejected.
    Not(Box<PropExpr>),
    /// `lhs until rhs` / `lhs s_until rhs` (SVA-REST, IEEE 1800 §16.12.9). The
    /// (skew-0) safety obligation is "`lhs` holds at every clock up to and
    /// including the clock before `rhs` first holds" → per-clock violation =
    /// `!held(lhs) && !held(rhs)`. `strong` (`s_until`) ADDS the liveness
    /// obligation that `rhs` eventually holds (checked by an end-of-sim `final`
    /// block); weak `until` (the default) does not. Both operands must be skew-0.
    Until {
        lhs: Box<PropExpr>,
        rhs: Box<PropExpr>,
        strong: bool,
    },
    /// `s_eventually p` (SVA-REST, IEEE 1800 §16.12.10) — the strong liveness
    /// obligation that `p` (a skew-0 verdict) eventually holds. There is no
    /// per-clock safety violation; an unfulfilled obligation is reported by an
    /// end-of-sim `final` block. Unbounded only (`strong` is always true; the
    /// bounded `s_eventually [m:n]` / weak unbounded `eventually` forms are loud).
    Eventually { strong: bool, prop: Box<PropExpr> },
    /// `always p` (SVA-REST, IEEE 1800 §16.12.10) — `p` holds at every clock from
    /// the attempt start. At the TOP level of a per-clock-re-attempted assertion
    /// this is exactly `p` (every clock re-checks `p`), so elaborate reduces a
    /// top-level `Always(p)` to `p`'s per-clock violation. A NESTED `always` (e.g.
    /// `a |-> always b`, which needs a "once armed, forever" latch) is loud-rejected.
    Always(Box<PropExpr>),
}

/// A named SVA sequence declaration: `sequence NAME [(formals)]; <seq>; endsequence`
/// (IEEE 1800 §16.8). Stored at elaborate and INLINED at each use site (reusing the
/// existing sequence desugar). `formals` is reserved for the parameterized follow-on
/// (the current subset rejects a non-empty list loud).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct SeqDecl {
    pub name: Ident,
    pub formals: Vec<Ident>,
    pub body: Sequence,
    pub span: Span,
}

/// A named SVA property declaration: `property NAME [(formals)]; <property_spec>;
/// endproperty` (IEEE 1800 §16.12). The body mirrors a `Stmt::ConcurrentAssert`'s
/// property spec (clock + optional `disable iff` + `antecedent impl consequent`); a
/// `assert property(NAME)` instance splices these fields at elaborate. `formals`
/// reserved (see [`SeqDecl`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct PropDecl {
    pub name: Ident,
    pub formals: Vec<Ident>,
    pub clock: Sensitivity,
    pub disable_iff: Option<Expr>,
    pub antecedent: Sequence,
    pub implication_kind: ImplicationKind,
    pub consequent: Sequence,
    /// Optional consequent clocking event (slice A3, multi-clock) — see
    /// [`Stmt::ConcurrentAssert`]'s `consequent_clock`. `None` = single-clock.
    pub consequent_clock: Option<Sensitivity>,
    /// Property-expression tree (slice N2d) — see [`Stmt::ConcurrentAssert`]'s
    /// `prop_expr`. `None` = a flat implication (the byte-identical path).
    pub prop_expr: Option<PropExpr>,
    /// Sequence/property LOCAL VARIABLE declarations (slice N2c) — see
    /// [`Stmt::ConcurrentAssert`]'s `local_vars`. Empty keeps the byte-identical path.
    pub local_vars: Vec<SvaLocalDecl>,
    pub span: Span,
}
/// SVA repetition operator (slices S4/S5/S8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum RepeatKind {
    /// `[*n]` / `[*m:n]` — consecutive.
    Consec,
    /// `[->n]` — goto: the n-th (gap-allowed) occurrence, ending on it.
    Goto,
    /// `[=n]` — nonconsecutive: n occurrences, match may extend past the n-th.
    Nonconsec,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum CaseKind {
    Case,
    Casez,
    Casex,
    /// `case (e) inside` (IEEE 1800-2017 §12.5.4): each item is compared with the
    /// set-membership `inside` operator (§11.4.13). Every label is
    /// `InsideEq(P, v)` or `LogAnd(Ge(P, lo), Le(P, hi))` with `P` an inert bare
    /// `Dollar` that is never lowered ([`case_inside`]). APPENDED LAST so postcard's
    /// positional discriminants of `Case`/`Casez`/`Casex` are unchanged.
    Inside,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum CaseItem {
    Match {
        labels: Vec<Expr>,
        body: Box<Stmt>,
        span: Span,
    },
    Default {
        body: Box<Stmt>,
        span: Span,
    },
}

// ──────────────────────────── Expr [P] ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

/// Boxed payload of `ExprKind::RandomizeWith` (`obj.randomize() with { … }`). Held
/// behind a `Box` so the variant stays pointer-sized (see the variant's note).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct RandomizeWithExpr {
    pub name: HierPath,
    pub args: Vec<Expr>,
    pub constraints: Vec<Expr>,
}

/// Boxed payload of `ExprKind::ArrayMethodWith` — an array reduction/locator
/// method call carrying a `with (expr)` iterator clause (IEEE 1800 §7.12).
/// BOXED for the same reason as `RandomizeWithExpr` (keep `ExprKind` pointer-
/// sized so the expr-recursion depth cap is unaffected). `recv` is the source
/// handle path, `method` the method name. `iter_var` is the optional named
/// iterator declared in the method's parens (`find(x) with (x>2)`); `None` means
/// the default `item`. `with_expr` is the per-element expression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ArrayMethodWithExpr {
    pub recv: HierPath,
    pub method: Ident,
    pub iter_var: Option<Ident>,
    pub with_expr: Expr,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
// Q-NAMERES S1: an explicit one-byte tag, as `Stmt` (else rustc hides the tag in a
// String capacity niche). `PkgScoped.pkg` is boxed so the enum stays 80 bytes with that
// tag: the widest variant is then `MethodCall` (79 bytes with the tag) ; an inline
// two-`Ident` `PkgScoped` would make it 88. The `hdl-ast` test `layout_ratchet` pins the
// sizes.
#[repr(u8)]
pub enum ExprKind {
    // literals: raw lexeme + kind; value parse deferred to elaborate.
    IntLit {
        kind: IntLitKind,
        raw: String,
        /// Which code constructed this node (`LitOrigin`). Appended LAST: postcard is
        /// positional. Never read in production; compared by no `==` (`LitOrigin`'s
        /// `PartialEq` is always true).
        origin: LitOrigin,
    },
    RealLit {
        kind: RealLitKind,
        raw: String,
    },
    StrLit {
        raw: String,
    }, // includes quotes; unescape deferred
    /// `pkg::name` package-scoped value reference (v7 P2-D).
    PkgScoped {
        pkg: Box<Ident>,
        name: Ident,
    },
    // names
    Ident(HierPath), // a, a.b.c
    // operators (precedence table §4 → Pratt binding powers)
    Unary {
        op: UnOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Ternary {
        cond: Box<Expr>,
        then_e: Box<Expr>,
        else_e: Box<Expr>,
    },
    // postfix / structural
    BitSelect {
        base: Box<Expr>,
        index: Box<Expr>,
    }, // a[i]
    PartSelect {
        base: Box<Expr>,
        msb: Box<Expr>,
        lsb: Box<Expr>,
    }, // a[m:l]
    IndexedPart {
        base: Box<Expr>,
        offset: Box<Expr>,
        width: Box<Expr>,
        dir: PartDir,
    }, // a[b+:w] (M6: `offset`)
    /// `{a,b,c}` concatenation.
    Concat {
        parts: Vec<Expr>,
    },
    /// `{n{x,y}}` replication. NOTE (verdict M5): `value` holds the repeated
    /// element list DIRECTLY (the concat parts), NOT a wrapper `Concat` node, so
    /// `{n{x}}` ⇒ `Replicate{count:n, value:[x]}`. No `ExprKind::Concat` wrapper.
    Replicate {
        count: Box<Expr>,
        value: Vec<Expr>,
    },
    Call {
        name: HierPath,
        args: Vec<Expr>,
    }, // func(args)
    /// `obj.randomize() with { c1; c2; … }` (IEEE 1800 §18.7) — a per-call
    /// constrained-random draw. The payload is BOXED so this rare variant does not
    /// enlarge `ExprKind`: the expression parser recurses through `ExprKind`-sized
    /// frames and a fat inline variant shrinks the recursion-depth-cap margin (it
    /// tipped `depth_guard.rs`'s deep-nesting test into a stack overflow). B-CRV
    /// final slice. `constraints` are extra constraint expressions ADDED to the
    /// object's class constraints for this one call.
    RandomizeWith(Box<RandomizeWithExpr>),
    /// `q.sum() with (item*2)` / `q.find() with (item>2)` (IEEE §7.12) — an array
    /// reduction or locator method with a `with` iterator clause. BOXED (see the
    /// payload note). Reductions yield a scalar; locators yield a queue (only
    /// valid as the direct rhs of a blocking assign, intercepted at statement
    /// level like the queue pops).
    ArrayMethodWith(Box<ArrayMethodWithExpr>),
    /// `$time`, `$signed(x)`. NOTE (verdict M6): `name.name` retains the leading
    /// `$` (the lexer's `SystemTask` lexeme includes it), parallel to EscapedIdent.
    SysCall {
        name: Ident,
        args: Vec<Expr>,
    },
    Paren {
        inner: Box<Expr>,
    }, // (e) — span fidelity
    MinTypMax {
        min: Box<Expr>,
        typ: Box<Expr>,
        max: Box<Expr>,
    }, // a:b:c
    /// `new[n]` / `new[n](src)` — dynamic-array allocation (v5 ⑥). Parsed
    /// CONTEXTUALLY (the ident `new` immediately followed by `[`); elaborate
    /// falls back to an ordinary array read when a net named `new` is in
    /// scope, preserving V2005 programs that use `new` as an identifier.
    New {
        size: Box<Expr>,
        src: Option<Box<Expr>>,
    },
    /// `new` / `new(args)` — class object allocation (N7). Distinct from the
    /// dynamic-array `New{size,src}` (which is `new[n]`). The class is inferred
    /// from the assignment LHS handle's declared type at elaborate.
    ClassNew {
        args: Vec<Expr>,
    },
    /// `null` — the null class handle literal (N7). Lowers to a 0-valued
    /// 32-bit handle; dereferencing it yields X + a warn-once diagnostic.
    Null,
    /// G7-family G11: a time-unit literal `1ns` / `10ps` / `1.5us` (IEEE §5.8) —
    /// `num` is the numeric literal and `unit_exp` its base-10 second exponent
    /// (`s`=0, `ms`=-3, `us`=-6, `ns`=-9, `ps`=-12, `fs`=-15). Elaborate folds it to a
    /// value in the current module's time unit (`num × 10^(unit_exp − module_unit_exp)`)
    /// so a `#(…)` delay scales correctly; a sub-precision literal is loud.
    TimeLit {
        num: Box<Expr>,
        unit_exp: i8,
    },
    /// G10 (IEEE §13.5.4): a named argument in a subroutine call — `.formal(value)` or
    /// `.formal()` (empty ⇒ use the formal's default). Appears ONLY as a direct element
    /// of a `Call`'s `args`; elaborate reorders named args to positional using the
    /// callee's formal list (`resolve_named_args`) before lowering, so a `NamedArg`
    /// reaching `lower_expr` is a misuse (loud).
    NamedArg {
        formal: Ident,
        value: Option<Box<Expr>>,
    },
    /// G8 (IEEE §8.13): a method call chained on a CALL / method RESULT —
    /// `s.substr(2,4).atoi()`. The `recv` is a call/method result (a plain `a.b.c` is a
    /// hier path, not this). Elaborate lowers `recv` to a handle and dispatches the
    /// method on it (a string method chains as a nested `SysFunc` — a `.substr()` result
    /// is itself a string handle, so no temporary is needed).
    MethodCall {
        recv: Box<Expr>,
        method: Ident,
        args: Vec<Expr>,
    },
    /// Bare `$` — the queue last-index (`q[$]`, `q[$-1]`). Only meaningful
    /// inside a queue element select; elaborate substitutes `size()-1` there
    /// and loud-rejects it anywhere else.
    Dollar,
    /// `value dist { item, … }` — weighted-distribution constraint (IEEE §18.5.4),
    /// valid only inside a constraint. The `randomize()` solver samples `value`
    /// from the weighted distribution (a SAMPLER, not a boolean predicate).
    Dist {
        value: Box<Expr>,
        items: Vec<DistItem>,
    },
    /// SV static cast `casting_type'(expr)` (IEEE 1800 §6.24). `target` carries
    /// the casting type (a primitive type keyword, a `signed`/`unsigned` signing,
    /// a size expression `N'(e)`, or a typedef/class name); `expr` is the operand.
    /// BOXED to keep this rare variant from enlarging `ExprKind` and shrinking the
    /// expr-parser recursion-depth margin (same rationale as `RandomizeWith`).
    Cast {
        target: CastTarget,
        expr: Box<Expr>,
    },
    /// SV §10.9 POSITIONAL assignment pattern `'{e0, e1, …, eN}`. v1 supports only
    /// the positional form bound to a 1-D unpacked array (`int a[N] = '{…};` /
    /// `a = '{…};`), where each element is assigned to the corresponding array
    /// slot in order. A named / `default:` / replicated pattern, a packed-array or
    /// struct target, or any non-array context is loud-rejected at elaborate.
    AssignPattern(Vec<Expr>),
    /// SV §10.9.1/§10.9.2 KEYED assignment pattern `'{ key: value, … }` — the
    /// SIBLING of the positional `AssignPattern` above, NOT a widening of it. The
    /// positional payload is read as "one expression per position" at ~46 match
    /// sites across 19 files; a keyed pattern is position-INDEPENDENT, so folding
    /// the two together would have made every one of those sites re-derive an
    /// order it has no type information to derive.
    ///
    /// A key only means something against the TARGET's declared shape, so key
    /// resolution lives with whoever owns that shape: a packed-struct MEMBER key
    /// is resolved in the PARSER (which owns `StructLayout` and its field names)
    /// and never reaches elaborate; an unpacked-array `default:` is resolved in
    /// ELABORATE (which owns the dimensions). Every other position is loud.
    AssignPatternKeyed(Vec<(AssignPatternKey, Expr)>),
    /// Recovery placeholder so the Pratt loop can keep folding past an error.
    Error,
}

/// One key of an `AssignPatternKeyed` element (IEEE 1800 §10.9.1/§10.9.2).
///
/// Only the two spellings vita resolves are representable. An INTEGER key
/// (`'{0: a, 1: b}`) and a TYPE key (`'{int: 0}`) are rejected in the parser
/// rather than carried here: iverilog 13 rejects both (it rejects EVERY keyed
/// pattern — measured, see `parse_assign_pattern`), so verilator is the only
/// tool that would have to be trusted alone for their ordering/priority rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum AssignPatternKey {
    /// `default: v` — fills every member/element not given by another key
    /// (§10.9.1). Its value expression is used once PER filled slot.
    Default,
    /// `name: v` — a packed-struct member name (§10.9.2).
    Member(String),
}

/// The single segment a `string'(e)` cast (IEEE §6.16 / §6.24.1) is spelled with
/// inside [`CastTarget::Named`].
///
/// `string` is a KEYWORD, so no user typedef, class, net or parameter can carry
/// this name and the reserved spelling cannot collide with a real `Named` cast —
/// which is why the cast needs no new `CastTarget` variant (a variant would flip
/// the frozen hdl-ast schema hash and invalidate every `.vu`). Every consumer of
/// `Named` that resolves the path through a scope lookup already declines here,
/// because there is nothing in any scope to find; the consumers that must ACT on
/// it (the elaborate lowering, and the two constant folds that must not mistake it
/// for a size cast) test this constant by name.
pub const STRING_CAST_NAME: &str = "string";

/// The casting type in `casting_type'(expr)` (IEEE 1800 §6.24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum CastTarget {
    /// A primitive integral/real type keyword: `int'(e)`, `byte'(e)`, `real'(e)`…
    Prim(CastPrim),
    /// A signing cast: `signed'(e)` (`signed:true`) / `unsigned'(e)`. Width is
    /// PRESERVED; only the operand's sign interpretation flips.
    Signing { signed: bool },
    /// A size cast `N'(e)` / `(W+1)'(e)`: the result is `N` bits wide. Signedness
    /// is INHERITED from the operand (sign-extend iff operand signed). The width
    /// expression is constant-folded at elaborate.
    Size(Box<Expr>),
    /// A typedef/class-name cast `name'(e)`. Numeric typedefs are resolved at
    /// elaborate; class casts `Base'(d)` are loud-rejected (no oracle yet).
    Named(HierPath),
    /// §3 ⑤ⓕ: the signing half of a `T'(e)` cast — or of a whole-member read of a
    /// packed struct/union member declared `T` — where `T` is an OVERRIDABLE
    /// `parameter type`. The sign is NOT a parse-time scalar: it is bit 0 of the
    /// named synthesized `T$s` value parameter, folded per instance by elaborate
    /// (`Elaborator::shape_signed`), exactly as `T$w` already carries the width.
    /// Appended LAST so postcard's positional discriminants leave every existing
    /// `CastTarget` value decoding unchanged. A reader that cannot resolve `T$s`
    /// in its scope DECLINES exactly as it declines an unknown today — it never
    /// guesses the default.
    SigningParam { shape_param: Ident },
}

impl CastTarget {
    /// Is this the reserved `string'(e)` spelling (IEEE §6.16 / §6.24.1)?
    ///
    /// THE home of the question — the parser writes the spelling
    /// (`Parser::string_cast_target`) and four consumers read it (the elaborate
    /// lowering, the AST string-domain classifier, and the two constant folds that
    /// must not mistake it for a size cast). A second `matches!` would be a second
    /// rule about one construct.
    pub fn is_string_cast(&self) -> bool {
        matches!(self, CastTarget::Named(p)
            if p.segments.len() == 1 && p.segments[0].name == STRING_CAST_NAME)
    }
}

/// Primitive casting-type keywords for `CastTarget::Prim`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum CastPrim {
    Int,      // 32-bit signed 2-state
    Integer,  // 32-bit signed 4-state
    Byte,     // 8-bit signed 2-state
    Shortint, // 16-bit signed 2-state
    Longint,  // 64-bit signed 2-state
    Bit,      // 1-bit unsigned 2-state
    Logic,    // 1-bit unsigned 4-state
    Reg,      // 1-bit unsigned 4-state (alias of logic)
    Time,     // 64-bit unsigned 4-state
    Real,     // double-precision real (also `realtime'`)
}

/// One weighted item of a `dist { … }`: a single value (`hi == None`) or a
/// `[lo:hi]` range, with a weight applied PER-VALUE (`:=`, `per_range == false`)
/// or SPREAD across the range (`:/`, `per_range == true`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct DistItem {
    pub lo: Box<Expr>,
    pub hi: Option<Box<Expr>>,
    pub weight: Box<Expr>,
    pub per_range: bool,
}

/// Unary / reduction operators — names mirror sim-ir `UnOp` 1:1 (verified
/// sim-ir/src/lib.rs:97) for a clean lowering name-map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum UnOp {
    Plus,
    Minus,
    LogNot,
    BitNot,
    RedAnd,
    RedNand,
    RedOr,
    RedNor,
    RedXor,
    RedXnor,
}
/// Binary operators — names mirror sim-ir `BinOp` 1:1 (verified sim-ir/src/lib.rs:112):
/// `AShl`/`AShr` = `<<<`/`>>>`;  `Le`/`Ge`/`Ne`; `CaseEq`/`CaseNe` = `===`/`!==`. Three
/// have no sim-ir twin and lower to compositions: `WildEq`/`WildNe` and `InsideEq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Shl,
    Shr,
    AShl,
    AShr,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    CaseEq,
    CaseNe,
    /// `==?` wildcard equality (§11.4.6): x/z bits of the RHS pattern are
    /// don't-care; an LHS x/z in a compared position propagates x (unlike
    /// `CasexEq`, which wildcards EITHER side). Lowered by elaborate's
    /// `lower_wildcard_eq` (const-RHS mask & compare), never via `map_binop`.
    WildEq,
    /// `!=?` wildcard inequality — the §11.4.6 negation of `WildEq`.
    WildNe,
    BitAnd,
    BitXor,
    BitXnor,
    BitOr,
    LogAnd,
    LogOr,
    /// ONE value element of an `inside` set (IEEE 1800-2017 §11.4.13): `lhs` is the
    /// set's left operand, `rhs` the element. The parser's `inside` desugar emits it
    /// where it used to emit `Eq` (a range element stays `Ge`/`Le` under `LogAnd`).
    /// §11.4.13 compares an integral element with `==?` — the element's x/z bits are
    /// don't-cares, the left operand's are not — and a non-integral one with `==`.
    /// Elaborate lowers it EXACTLY as `Eq` unless the lowered element is a constant
    /// carrying x/z bits, which takes the `==?` builder (`inside_value_cmp`); every
    /// constant-fold domain treats it as `Eq` only where an x/z element cannot reach
    /// it. APPENDED LAST so postcard's positional discriminants of every existing
    /// variant are unchanged.
    InsideEq,
}
/// Indexed part-select direction. Lowers to sim-ir `SelKind::PartIdxUp/Down`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum PartDir {
    PlusColon,
    MinusColon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum IntLitKind {
    Decimal,
    Sized,
    UnsizedBased,
}

/// Which code constructed an `ExprKind::IntLit` (§5.2 PARSE-1, the provenance piece). A
/// property of WHERE the node is constructed, checkable by reading one fn or one path
/// (`hdl-ast/tests/lit_origin_home.rs` enforces it by path):
/// - `Source`: constructed by `Parser::lit_int` (`hdl-parser/src/expr_primary.rs`), whose
///   `raw` is one lexer token's text, verbatim.
/// - `Parser`: constructed by any other code that runs at parse time: a file under
///   `crates/hdl-parser/src`, or `hdl-ast`'s `range_rules::dec_lit` (part 5, called only
///   from the parser).
/// - `Elab`: constructed by a file under `crates/elaborate/src`.
///
/// Nothing else is claimed: which fold, table, keyword or count stood behind a `Parser`
/// number is not recorded, and no tag's truth beyond the constructing fn is claimed.
///
/// What a consumer may conclude: `Parser` / `Elab` => vita computed this number; a reader
/// that cannot vouch for that computation declines. `Source` => the digits are a lexer
/// token of the preprocessed text. NOT "written at this position", NOT "in this scope",
/// NOT "in this declaration": a clone carries a `Source` literal to a place where the user
/// wrote a NAME. Examples, not a census: a typedef's range cloned into a declaration
/// (`decls.rs`, `functask.rs`, `params.rs`, `type_params.rs`, `structs/member_array.rs`,
/// `typedefs.rs`); a class value parameter's actual (`monomorph.rs`); an SVA actual
/// (elaborate `ast_query.rs` `subst_expr`); the package respell's `other => other`
/// (`packed_md.rs`); the symbolic member bound (`sym_struct.rs` -> `range_rules.rs`
/// `sym_*`, `struct_sel.rs`); a macro body's token; `__LINE__` (computed by the
/// preprocessor, lexed as a token). So the field is a one-way mark for DECLINING: no
/// reader may trust a value because its leaves are `Source`.
///
/// `PartialEq` is written by hand and always true, so every `==` over an `IntLit`, an
/// `Expr` or any holder compares exactly the fields it compared before the field existed.
/// No `Default`, `Hash`, `PartialOrd` or `Ord`.
#[derive(Debug, Clone, Copy, Eq, Serialize, Deserialize, SchemaHash)]
pub enum LitOrigin {
    Source,
    Parser,
    Elab,
}

/// Always true: the tag is provenance, not identity (see `LitOrigin`).
impl PartialEq for LitOrigin {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum RealLitKind {
    Fixed,
    Exp,
}

// ──────────────────────────── Lvalue [P] ────────────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum Lvalue {
    Ident(HierPath),
    BitSelect {
        base: Box<Lvalue>,
        index: Box<Expr>,
        span: Span,
    },
    PartSelect {
        base: Box<Lvalue>,
        msb: Box<Expr>,
        lsb: Box<Expr>,
        span: Span,
    },
    IndexedPart {
        base: Box<Lvalue>,
        offset: Box<Expr>,
        width: Box<Expr>,
        dir: PartDir,
        span: Span,
    },
    Concat {
        parts: Vec<Lvalue>,
        span: Span,
    }, // {cout, sum} = …
    Error(Span),
}
impl Lvalue {
    pub fn span(&self) -> Span {
        match self {
            Lvalue::Ident(h) => h.span,
            Lvalue::BitSelect { span, .. }
            | Lvalue::PartSelect { span, .. }
            | Lvalue::IndexedPart { span, .. }
            | Lvalue::Concat { span, .. }
            | Lvalue::Error(span) => *span,
        }
    }
}

impl Stmt {
    /// `true` for the parser's desugar of a compound assignment — `lv op= e`, `lv++`,
    /// `lv--`, `++lv`, `--lv` — into `lv = lv op e` (`try_compound_assign`,
    /// `parse_pre_incdec`). The desugar is recognized by span identity: its rhs is the
    /// `Binary` spanning the whole statement, and that `Binary`'s left operand is the
    /// lvalue's own copy (same span). A written `lv = lv op e` cannot match: its rhs
    /// starts after the `=`, and its read of `lv` sits at another position (spans are
    /// positions in the preprocessed text). IEEE 1800-2017 §9.4.2.2 leaves the copy out
    /// of an `@*` (an identifier that appears only in the lvalue).
    pub fn is_compound_assign_desugar(&self) -> bool {
        match self {
            Stmt::Blocking { lhs, rhs, span, .. } => {
                rhs.span == *span
                    && matches!(&rhs.kind, ExprKind::Binary { lhs: copy, .. } if copy.span == lhs.span())
            }
            _ => false,
        }
    }

    /// The delay of the statement itself: `#d ..`, `q = #d e`, `q <= #d e`. Not one inside its body.
    pub fn own_delay(&self) -> Option<&Delay> {
        match self {
            Stmt::Blocking { delay, .. } | Stmt::NonBlocking { delay, .. } => delay.as_ref(),
            Stmt::DelayCtrl { delay, .. } => Some(delay),
            _ => None,
        }
    }

    /// The source span of this statement — the anchor an elaborate-time diagnostic
    /// points at (`Elaborator::with_span`). Every variant carries one.
    pub fn span(&self) -> Span {
        match self {
            Stmt::Null(span) | Stmt::Error(span) => *span,
            Stmt::Blocking { span, .. }
            | Stmt::NonBlocking { span, .. }
            | Stmt::If { span, .. }
            | Stmt::Return { span, .. }
            | Stmt::Case { span, .. }
            | Stmt::For { span, .. }
            | Stmt::While { span, .. }
            | Stmt::Repeat { span, .. }
            | Stmt::Forever { span, .. }
            | Stmt::Block { span, .. }
            | Stmt::Fork { span, .. }
            | Stmt::SysTaskCall { span, .. }
            | Stmt::UserTaskCall { span, .. }
            | Stmt::RandomizeWith { span, .. }
            | Stmt::DelayCtrl { span, .. }
            | Stmt::EventCtrl { span, .. }
            | Stmt::EventTrigger { span, .. }
            | Stmt::Wait { span, .. }
            | Stmt::Disable { span, .. }
            | Stmt::WaitFork { span, .. }
            | Stmt::ConcurrentAssert { span, .. }
            | Stmt::DeferredAssert { span, .. }
            | Stmt::Assign { span, .. }
            | Stmt::Deassign { span, .. }
            | Stmt::Force { span, .. }
            | Stmt::Release { span, .. }
            | Stmt::CoverProperty { span, .. } => *span,
        }
    }
}

// ──────────────────── ModuleInstance / Generate / TF [A] ────────────────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct ModuleInstance {
    pub module_name: Ident,
    pub param_overrides: Vec<ParamConn>, // #(.W(8)) | #(8)
    pub instances: Vec<InstanceItem>,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct InstanceItem {
    pub name: Ident,
    pub unpacked: Vec<Dim>,
    pub conns: PortConnList,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum ParamConn {
    Named {
        name: Ident,
        value: Option<Expr>,
        span: Span,
    },
    Positional(Expr),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum PortConnList {
    /// `.p(e)` / `.p` connections. The trailing `bool` is the `.*` wildcard
    /// flag (IEEE §23.3.2.5): when set, every port the explicit list does not
    /// name is connected to a same-named signal in the instantiating scope.
    Named(Vec<PortConn>, bool),
    Positional(Vec<Option<Expr>>),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct PortConn {
    pub name: Ident,
    pub value: Option<Expr>,
    pub span: Span,
    /// Was this written as the `.name` SHORTHAND (IEEE 1800 §23.3.2.2) rather than an
    /// explicit `.name(expr)`? The parser desugars the shorthand to `.name(name)`, which
    /// erases a distinction §3.5 cares about: `.a(a)` is a terminal-list position and so
    /// creates an implicit net for an undeclared `a`, while `.a` "shall connect the port
    /// to a net or variable of the same name DECLARED in the instantiating module" — no
    /// declaration, no connection, hard error. iverilog draws exactly this line, and the
    /// `dotname_missing_signal_is_loud` pin holds it.
    pub implicit_name: bool,
} // .a(x) / .a() / .a

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct GenerateConstruct {
    pub items: Vec<GenItem>,
    pub span: Span,
}
// Boxing the large variant would change the AST shape and its schema hash.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum GenItem {
    For {
        init: GenAssign,
        cond: Expr,
        step: GenAssign,
        label: Option<Ident>,
        body: Vec<GenItem>,
        span: Span,
    },
    If {
        cond: Expr,
        then_b: Vec<GenItem>,
        else_b: Vec<GenItem>,
        label: Option<Ident>,
        span: Span,
    },
    Case {
        scrutinee: Expr,
        items: Vec<GenCaseItem>,
        span: Span,
    },
    Block {
        label: Option<Ident>,
        items: Vec<GenItem>,
        span: Span,
    },
    Item(Box<ModuleItem>),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct GenAssign {
    pub lvalue: Ident,
    pub value: Expr,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub enum GenCaseItem {
    Match {
        labels: Vec<Expr>,
        body: Vec<GenItem>,
        span: Span,
    },
    Default {
        body: Vec<GenItem>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct FunctionDef {
    pub automatic: bool,
    /// The return type ([`DataType::new_function_return`]): the effective sign and
    /// the range (the product range of a multi-dimensional return). Its kind is not
    /// recorded (`ret_type`, `ret_two_state` and `ret_string` carry it) and neither are
    /// its packed dims (`ret_packed` holds them).
    pub dtype: DataType,
    /// §3 ⑤ⓖ: the packed dimensions of a return type that has more than one
    /// (`function logic [2:0][3:0] f`, or a typedef that declares them), outer
    /// first. The parser declares the return FLAT — `dtype.range` is then the product
    /// range — and rewrites the body's selects on the return variable against these
    /// dims (`packed_md.rs`), so nothing that sizes the return reads this field.
    /// Elaborate reads it for one purpose: a select on a CALL of such a function
    /// (`f(x)[1]`, a vita extension) would index the flat bits where verilator
    /// names the outer element, so it is refused (`md_return.rs`). Empty for every
    /// other function.
    pub ret_packed: Vec<Range>,
    pub ret_type: ParamType,
    /// The return type is a 2-state integral (`int`/`byte`/`shortint`/`longint`/
    /// `bit`) — it can never hold X/Z (§6.11.3), so the return assignment coerces
    /// any unknown to 0. `ParamType` cannot carry this (`int` shares
    /// `ParamType::Integer` with 4-state `integer`; byte/shortint/longint reach
    /// elaborate as a bare range like `reg [N]`), so the parser records it here.
    pub ret_two_state: bool,
    /// G4: the return type is `string` (IEEE §6.16). `ParamType` has no String
    /// variant, so — like `ret_two_state` — the parser records it here. Elaborate
    /// makes the return net a `NetKind::String` and recognizes a call to this
    /// function as a string operand (`expr_is_string_ast`).
    pub ret_string: bool,
    pub name: Ident,
    pub ports: Vec<TfPort>,
    pub body_decls: Vec<NetVarDecl>,
    /// Body-local `typedef enum` definitions (IEEE §6.18). The type NAME and its
    /// label VALUES are already registered in the parser's scratch maps (so `e v;`
    /// and `e'(x)` casts resolve at parse time), but elaborate needs the labels to
    /// register their integer constants scoped to this function — carry the enum
    /// nodes here (an alias/struct/union body typedef needs nothing from elaborate,
    /// so only enums are collected). Empty for the common no-body-enum function.
    pub body_enums: Vec<TypedefDecl>,
    pub body: Box<Stmt>,
    pub span: Span,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct TaskDef {
    pub automatic: bool,
    pub name: Ident,
    pub ports: Vec<TfPort>,
    pub body_decls: Vec<NetVarDecl>,
    /// Body-local `typedef enum` definitions (see [`FunctionDef::body_enums`]).
    pub body_enums: Vec<TypedefDecl>,
    pub body: Box<Stmt>,
    pub span: Span,
    /// Written `function void` (the parser reuses the task machinery for it,
    /// `parse_function_item`). Elaborate reads it for the implicit sensitivity of
    /// `always_comb` / `always_latch` (IEEE 1800-2017 §9.2.2.2.1): a called FUNCTION
    /// adds its body's reads, a called task only its arguments. `false` for a task.
    pub is_void_fn: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, SchemaHash, UseWalk)]
pub struct TfPort {
    pub dir: PortDir,
    /// R6: the source spelling of `dir` when it desugars (`ref`/`const ref` →
    /// `Inout`). Diagnostics only — see `TfDirSpelling`.
    pub dir_spelling: TfDirSpelling,
    /// The formal's data type ([`DataType::new_tf_port`]): kind `Implicit` ⇒ no
    /// net/var keyword ; `range` is the product range of a multi-dimensional packed
    /// formal (flattened by the parser: the packed dims are not recorded here).
    pub dtype: DataType,
    pub name: Ident,
    /// IEEE §13.3: an unpacked-array formal (`input logic [63:0] words [0:7]`).
    /// The dims that follow the port NAME. Empty for a scalar/vector formal.
    pub unpacked: Vec<Dim>,
    /// IEEE §13.5.3 default argument value (`function f(int a, int b = 10)`). Only
    /// an ANSI tf-port carries one; a call omitting trailing args fills them in.
    pub default: Option<Expr>,
    /// §3 ⑤ⓕ: when this declaration's type came from an OVERRIDABLE `parameter
    /// type T`, the name of the synthesized shape parameter (`T$s`). `None` for
    /// every declaration written with an explicit type, which is every declaration
    /// that predates the carrier. `signed` / the 2-state half of the kind are
    /// parse-time scalars stamped from the DEFAULT type (`dtype.signed`, `dtype`'s
    /// kind); elaborate folds `T$s` per INSTANCE (bit 0 = signed, bit 1 = 2-state) and
    /// lets the override's shape win, the same way `dtype.range` already names `T$w` so
    /// the WIDTH follows.
    pub shape_param: Option<Ident>,
    pub span: Span,
}

// ──────────────────────────── Tests ────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    /// Each `DataType` constructor admits only its family's states (the type has no
    /// other producer: private fields, `#[non_exhaustive]`, no `Default`).
    #[test]
    fn each_data_type_constructor_admits_only_its_familys_states() {
        let span = Span::new(0, 1);
        let e = || Expr {
            kind: ExprKind::Ident(HierPath {
                segments: vec![Ident {
                    id: crate::UseId::UNNUMBERED,
                    name: "W".to_string(),
                    span,
                }],
                span,
            }),
            span,
        };
        let r = || {
            Some(Range {
                msb: e(),
                lsb: e(),
                span,
            })
        };
        // net / variable / member / alias: a kind always, no keyword, packed kept.
        let n = DataType::new_net(NetVarKind::Bit, true, r(), vec![]);
        assert_eq!(n.kind(), TypeKind::Kind(NetVarKind::Bit));
        assert_eq!(n.net(), NetVarKind::Bit);
        assert_eq!(n.signing(), None);
        assert_eq!(n.packed_record(), Some(&[][..]));
        assert!(n.signed && n.range.is_some());
        // port: the keyword or none, never NotRecorded ; no signing ; packed kept.
        let p = DataType::new_port(None, false, None, vec![]);
        assert_eq!((p.kind(), p.port()), (TypeKind::Implicit, None));
        let p = DataType::new_port(Some(NetVarKind::Wire), false, None, vec![]);
        assert_eq!(p.port(), Some(NetVarKind::Wire));
        assert_eq!(p.signing(), None);
        assert!(p.packed_record().is_some());
        // formal: as a port, packed dims not recorded.
        let t = DataType::new_tf_port(None, false, r());
        assert_eq!(
            (t.kind(), t.signing(), t.packed_record()),
            (TypeKind::Implicit, None, None)
        );
        // associative key: a kind and a keyword always.
        let a = DataType::new_assoc_key(NetVarKind::Int, Signing::Unsigned, false, None, vec![]);
        assert_eq!(a.kind(), TypeKind::Kind(NetVarKind::Int));
        assert_eq!(a.signing(), Some(Signing::Unsigned));
        assert!(a.packed_record().is_some());
        // parameter: every kind state, a keyword always, packed never.
        for kind in [
            TypeKind::Implicit,
            TypeKind::Kind(NetVarKind::Logic),
            TypeKind::NotRecorded,
        ] {
            let q = DataType::new_param(kind, Signing::Implicit, false, None);
            assert_eq!(
                (q.kind(), q.signing(), q.packed_record()),
                (kind, Some(Signing::Implicit), None)
            );
        }
        // function return: nothing but the sign and the range.
        let f = DataType::new_function_return(true, r());
        assert_eq!(
            (f.kind(), f.signing(), f.packed_record()),
            (TypeKind::NotRecorded, None, None)
        );
        assert!(f.signed && f.range.is_some());
        assert_eq!(Signing::from_written(None), Signing::Implicit);
        assert_eq!(Signing::from_written(Some(true)), Signing::Signed);
        assert_eq!(Signing::from_written(Some(false)), Signing::Unsigned);
    }

    #[test]
    #[should_panic(expected = "records its kind")]
    fn a_kind_reader_refuses_a_parameter_record() {
        DataType::new_param(TypeKind::NotRecorded, Signing::Implicit, false, None).net();
    }

    #[test]
    #[should_panic(expected = "not recorded")]
    fn a_packed_dims_reader_refuses_a_flattened_declaration() {
        let _ = DataType::new_tf_port(None, false, None).packed_dims();
    }

    /// Round-trip a Box-recursive `Expr` tree through postcard (proves serde works
    /// on the Box-recursive AST — the primary goal of the dev-dep).
    #[test]
    fn postcard_roundtrip_expr() {
        let span = Span::new(0, 4);
        // Build:  -(a + b)
        let a = Expr {
            kind: ExprKind::Ident(HierPath {
                segments: vec![Ident {
                    id: crate::UseId::UNNUMBERED,
                    name: "a".to_string(),
                    span,
                }],
                span,
            }),
            span,
        };
        let b = Expr {
            kind: ExprKind::Ident(HierPath {
                segments: vec![Ident {
                    id: crate::UseId::UNNUMBERED,
                    name: "b".to_string(),
                    span,
                }],
                span,
            }),
            span,
        };
        let add = Expr {
            kind: ExprKind::Binary {
                op: BinOp::Add,
                lhs: Box::new(a),
                rhs: Box::new(b),
            },
            span,
        };
        let neg = Expr {
            kind: ExprKind::Unary {
                op: UnOp::Minus,
                operand: Box::new(add),
            },
            span,
        };

        let bytes = postcard::to_stdvec(&neg).expect("serialize");
        let decoded: Expr = postcard::from_bytes(&bytes).expect("deserialize");
        assert_eq!(neg, decoded);
    }

    /// §5.2 PARSE-1: `IntLit.origin` rides postcard. The compare above cannot see it
    /// (`LitOrigin`'s `PartialEq` is always true), so each decoded tag is read by pattern,
    /// with a wrong-variant control on each.
    #[test]
    fn lit_origin_rides_postcard() {
        let span = Span::new(0, 1);
        let rt = |kind: ExprKind| {
            let bytes = postcard::to_stdvec(&Expr { kind, span }).expect("serialize");
            postcard::from_bytes::<Expr>(&bytes)
                .expect("deserialize")
                .kind
        };
        let s = rt(ExprKind::IntLit {
            kind: IntLitKind::Decimal,
            raw: "1".into(),
            origin: LitOrigin::Source,
        });
        let p = rt(ExprKind::IntLit {
            kind: IntLitKind::Decimal,
            raw: "1".into(),
            origin: LitOrigin::Parser,
        });
        let e = rt(ExprKind::IntLit {
            kind: IntLitKind::Decimal,
            raw: "1".into(),
            origin: LitOrigin::Elab,
        });
        assert!(matches!(
            s,
            ExprKind::IntLit {
                origin: LitOrigin::Source,
                ..
            }
        ));
        assert!(matches!(
            p,
            ExprKind::IntLit {
                origin: LitOrigin::Parser,
                ..
            }
        ));
        assert!(matches!(
            e,
            ExprKind::IntLit {
                origin: LitOrigin::Elab,
                ..
            }
        ));
        assert!(!matches!(
            s,
            ExprKind::IntLit {
                origin: LitOrigin::Parser,
                ..
            }
        ));
        assert!(!matches!(
            p,
            ExprKind::IntLit {
                origin: LitOrigin::Elab,
                ..
            }
        ));
        assert!(!matches!(
            e,
            ExprKind::IntLit {
                origin: LitOrigin::Source,
                ..
            }
        ));
    }

    /// The tag is not identity: two literals equal but for `origin` compare equal, so
    /// every `==` over an `Expr` compares what it compared before the field (the field's
    /// own compare is always true) ; a different raw still differs.
    #[test]
    fn origin_is_not_identity() {
        let span = Span::new(0, 1);
        let s = Expr {
            kind: ExprKind::IntLit {
                kind: IntLitKind::Decimal,
                raw: "7".into(),
                origin: LitOrigin::Source,
            },
            span,
        };
        let p = Expr {
            kind: ExprKind::IntLit {
                kind: IntLitKind::Decimal,
                raw: "7".into(),
                origin: LitOrigin::Parser,
            },
            span,
        };
        let e = Expr {
            kind: ExprKind::IntLit {
                kind: IntLitKind::Decimal,
                raw: "7".into(),
                origin: LitOrigin::Elab,
            },
            span,
        };
        let p8 = Expr {
            kind: ExprKind::IntLit {
                kind: IntLitKind::Decimal,
                raw: "8".into(),
                origin: LitOrigin::Parser,
            },
            span,
        };
        assert_eq!(s, p);
        assert_eq!(p, e);
        assert_ne!(p, p8);
    }

    /// Part 5's literal (`range_rules::dec_lit`, called only from the parser) is `Parser`,
    /// and a clone keeps it.
    #[test]
    fn range_rules_dec_lit_is_parser() {
        let d = range_rules::dec_lit(3, Span::new(0, 1));
        assert!(
            matches!(&d.kind, ExprKind::IntLit { raw, origin: LitOrigin::Parser, .. } if raw == "3")
        );
        assert!(!matches!(
            d.kind,
            ExprKind::IntLit {
                origin: LitOrigin::Elab,
                ..
            }
        ));
        assert!(matches!(
            d.clone().kind,
            ExprKind::IntLit {
                origin: LitOrigin::Parser,
                ..
            }
        ));
    }
}
