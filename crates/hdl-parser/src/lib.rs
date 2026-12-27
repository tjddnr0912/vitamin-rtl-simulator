//! hdl-parser — token-stream → hdl-ast (PARSE stage).
//!
//! Hand-written recursive descent + Pratt expression parser over `&[Spanned]`.
//! Never panics: errors are recorded in `Vec<ParseError>` and recovered via
//! panic-mode sync (to `;` / `end` / `endmodule` / top-level keywords). The driver
//! maps each `ParseError` → `diag::Diagnostic` (E-PARSE-UNEXPECTED-TOKEN/VITA-E2002)
//! and owns the `--error-limit` hard stop (doc-13). PR1 fully parses: module header
//! (ANSI + non-ANSI), parameter/localparam, net/var decls, continuous `assign` —
//! each with the full precedence-correct expression grammar. Procedural blocks /
//! instances / generate recover to a stub `Error` item (their hdl-ast types exist).
//!
//! Technique (decisive): pure hand-RD + Pratt, NO winnow dep — verified absent from
//! `[workspace.dependencies]`. Per doc-02 this slice IS the hand-RD target set
//! (hot + recovery-critical + precedence-heavy); winnow's `TokenSlice` needs a
//! `Location` newtype to surface spans and its recovery is `unstable-recover`-gated.

use hdl_ast::*;
use hdl_lexer::{Kw, Spanned, TokenKind, WordKind};

// ── YELLOW #1/#9: User-Defined Primitive table symbols (module-scope so the
//    `parse_udp_decl` row scanner helpers can name them in their signatures). All
//    purely parser-local — they never reach the AST/IR (the UDP desugars to an
//    ordinary `ModuleDecl`). ──
/// A combinational LEVEL input symbol (single input column).
#[derive(Clone, Copy, PartialEq)]
enum UdpLevSym {
    Zero,
    One,
    X,
    Q, // `?` wildcard
    B, // `b` = 0-or-1
}
/// A sequential-UDP edge ENDPOINT (`(from to)`). `Q` = `?` wildcard endpoint.
#[derive(Clone, Copy, PartialEq)]
enum UdpEnd {
    Zero,
    One,
    X,
    Q,
}
/// One input column: a level symbol, or ONE edge spec (a set of (from,to) pairs).
enum UdpInCol {
    Lev(UdpLevSym),
    Edge(Vec<(UdpEnd, UdpEnd)>),
}
/// A combinational output symbol (`0 1 x`).
#[derive(Clone, Copy)]
enum UdpOutSym {
    Zero,
    One,
    X,
}
/// A sequential current-STATE column symbol (`?` = wildcard, `b` = 0 or 1).
#[derive(Clone, Copy)]
enum UdpStateSym {
    Zero,
    One,
    X,
    Q,
    B,
}
/// A sequential NEXT-state symbol (`-` = no-change / hold).
#[derive(Clone, Copy)]
enum UdpNextSym {
    Zero,
    One,
    X,
    Hold,
}

/// GATE: the 12 gate-level primitive kinds (desugared to continuous assigns).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GateKind {
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
    Buf,
    Not,
    Bufif0,
    Bufif1,
    Notif0,
    Notif1,
}

// ───────────────────────────── errors ─────────────────────────────

// ---- split modules (mechanical refactor; see the module-size policy note in the crate docs) ----
mod api;
mod assertions;
mod assign_pattern;
mod assoc_key;
mod blocks_timing;
mod casts;
mod class_scope;
mod classes;
mod const_fold;
mod cover;
mod decl_key;
mod decls;
mod enum_cast;
mod enums;
mod expr;
mod expr_primary;
mod functask;
mod gates;
mod generate;
mod imports;
mod instances;
mod item_dispatch;
mod lvalue;
mod module_items;
mod monomorph;
mod packed_md;
mod param_signing;
mod params;
mod pkg_type_param;
mod port_typedefs;
mod scope;
mod soa;
mod stmt;
mod stmt_ctl;
mod struct_sel;
mod structs;
mod sva_prop;
mod sva_seq;
mod sym_struct;
mod type_param_packed;
mod type_param_shape;
mod type_params;
mod type_rec;
mod typedefs;
mod udp;
mod udp_table;
mod unions;
pub use api::*;
pub(crate) use blocks_timing::*;
pub(crate) use decl_key::*;
pub(crate) use decls::*;
pub(crate) use expr::*;
pub(crate) use monomorph::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub span: Span, // where to ANCHOR the report (u32)
    /// "expression", "';'", "identifier", … — or, for the few diagnostics that must
    /// name something from the source (an unknown package, a rejected spelling), an
    /// OWNED message. The vast majority stay `Borrowed` and allocate nothing.
    pub expected: std::borrow::Cow<'static, str>,
    pub found: Option<TokenKind>, // None ⇒ EOF
    /// Span of the token in [`Self::found`]. Usually equal to [`Self::span`],
    /// but `error_at` anchors the report at an EARLIER node while `found` stays
    /// the current token — so the two are separate fields and only this one may
    /// be sliced to recover the offending spelling.
    pub found_span: Span,
}

/// A NON-FATAL parse observation: the construct is accepted, but the log has to say
/// something about it — other tools read it differently, or vita skips a check the
/// standard asks for. The parse result is the same with or without it.
///
/// Separate from [`ParseError`] on purpose: an observation must not abort the run, and
/// a severity field on the error type would put "did this stop the parse?" and "how
/// bad is it?" in one place, which is how a gate ends up suppressing something it
/// should not (Error/Fatal are unsuppressible; these are `-Wno-`-able). The kind
/// carries no severity either: the one consumer (the cli frontend) picks it per kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseWarn {
    pub span: Span,
    pub kind: ParseWarnKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseWarnKind {
    /// A bit/part select whose BASE is not a variable reference (IEEE 1800 §11.5.1).
    /// One per source site.
    NonStandardSelectBase,
    /// The FIRST `unique` / `unique0` qualifier of the parse, at its token. At most one
    /// per parse (`Parser::record_unique_qualifier`). vita does not check these for
    /// more than one matching item or condition (IEEE 1800-2017 §12.4.2 / §12.5.3), and
    /// a clean log must not read as "checked". One line says so: the check is missing
    /// for every site alike, so a line per site would add no information. `priority`
    /// never counts (IEEE defines no multiple-match rule for it), nor does vita's
    /// non-standard `priority0`.
    UniqueOverlapUnchecked,
}

impl ParseError {
    /// The offending token as the user SPELLED it, for the `…, found X` tail.
    /// `src` is the same expanded text the parse ran on.
    ///
    /// The `found` field is an internal token enum; rendering it with `Debug`
    /// puts vita's own type names in a user-facing message (`found
    /// Word(Keyword(End))` for `end`), which the reader has to translate back
    /// to source and a log consumer has to know vita's lexer to parse. The
    /// spelling is recoverable from the span, so quote that instead, and name
    /// the word class for the one token shape where the bare spelling is
    /// ambiguous about why it is wrong (a keyword where a name was expected).
    ///
    /// `None` ⇒ say nothing rather than guess: the caller drops the tail. That
    /// arm is unreachable for a real token (`found` is `Some` only when the
    /// cursor is on one, and every token has a non-empty span), but the slice
    /// is fallible and a wrong `found` is worse than no `found`.
    pub fn found_desc(&self, src: &str) -> Option<String> {
        let Some(kind) = self.found else {
            return Some("end of file".to_string());
        };
        let text = src.get(self.found_span.lo as usize..self.found_span.hi as usize)?;
        if text.is_empty() {
            return None;
        }
        // One line, bounded: a string literal may carry newlines and a token
        // has no length limit, and either would break the one-diagnostic-per-line
        // contract the whole stage renders under.
        let mut shown: String = text
            .chars()
            .take(32)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        if text.chars().nth(32).is_some() {
            shown.push('…');
        }
        Some(match kind {
            TokenKind::Word(WordKind::Keyword(_)) => format!("keyword '{shown}'"),
            TokenKind::Word(WordKind::Ident) | TokenKind::EscapedIdent => {
                format!("identifier '{shown}'")
            }
            _ => format!("'{shown}'"),
        })
    }
}

// ───────────────────────────── cursor ─────────────────────────────
/// Resolved underlying type of a `typedef` name, used to lower `T x;` declarations
/// (Phase-2). For `typedef enum {…} color_t;` the underlying storage is `int`
/// (32-bit signed); a future `typedef logic [7:0] byte_t;` would carry its range.
#[derive(Clone)]
struct TypeInfo {
    /// The DECLARED kind a parameter of this type records (`ParamDecl`'s
    /// `dtype.kind()`, through `ParamPrefix::decl_kind`): `Kind(k)` for an alias of a
    /// keyword type (`string` included) and for a composed alias (its members are
    /// `logic`), `NotRecorded` for an enum, a struct (exact or symbolic), a union, a
    /// type parameter and a class — `kind` below is then the storage the parser lays
    /// the type out as, not a kind a reader may trust. Written by the constructor that
    /// knows the family, never inferred from the other fields (a symbolic struct's
    /// flags match a plain alias's), and copied with the entry by every clone (a
    /// chained alias, an import, a package twin). Read only by `parse_param_prefix`.
    decl_kind: TypeKind,
    kind: NetVarKind,
    signed: bool,
    range: Option<Range>,
    packed: Vec<Range>,
    /// N7: for a `NetVarKind::ClassHandle` alias, the class name; else `None`.
    class_name: Option<String>,
    /// §3 ⑤: the UNPACKED dimensions of `typedef logic [7:0] a_t [0:3];`, in
    /// declaration order. Empty for every other typedef — which is why every
    /// consumer that cannot compose them can decline on `!unpacked.is_empty()`
    /// and stay byte-identical for the whole existing corpus.
    ///
    /// ⚠️ Deliberately NOT on `hdl_ast::TypedefKind::Alias`. That node is a frozen
    /// SchemaHash type: a field there flips the golden root hash and invalidates
    /// every `.vu` (the serialised AST ; `.velab` holds sim-ir). These dims only have
    /// to survive from the typedef to the declaration, which is one parse — this
    /// parser-internal map is the whole carrier; the declaration has `DeclName.unpacked`.
    unpacked: Vec<Dim>,
    /// §3 ⑤ⓕ: the name of the shape parameter (`T$s`) when this entry came from an
    /// OVERRIDABLE `parameter type T` (directly, or through a chained alias of one).
    /// `None` for every ordinary typedef. A declaration stamped from such an entry
    /// copies the name into its AST container so elaborate can fold the OVERRIDE's
    /// signedness and 2-state kind per instance instead of the default's literal.
    shape_param: Option<String>,
    /// §3.b cont-array-typedef-elem: an enum, or an alias of one. An enum is
    /// equivalent only to itself (IEEE 1800 §6.22.2), which `kind` and `range` cannot
    /// say.
    enum_type: bool,
    /// §3.b cont-array-typedef-elem: the recorded `kind` / `range` / `packed` are this
    /// type's own width and state for every part. `false` for an enum with a 2-state
    /// vector base (`enum bit [7:0]`, which is recorded as `bit` but never exact); for a type with a
    /// bound — its own, or a member type's, keyword or typedef — not WRITTEN as an
    /// integer literal (`source_literal`): a name, or a `$bits(T)` the parser folds, is
    /// read in the scope that folds it, which need not be where the type was declared
    /// (a `$unit` `[W-1:0]` member type under a module's `localparam W = 8` lays out 8
    /// bits where both oracles read 4); for a struct or union holding an inexact member
    /// or mixing 2-state and 4-state members (a 2-state member of a 4-state struct is
    /// read through a conversion, IEEE §7.2.1); and for a type parameter, whose
    /// default's parts are not tracked here.
    layout_exact: bool,
    /// §3.a ⑤ⓚ: the members (name, width, 2-state) of a packed struct that is
    /// `layout_exact` and has no packed-struct member, in declaration order — what a
    /// declaration of this type records as `NetVarDecl::pattern_members`. It travels
    /// with the entry (a chained alias, an import, a package twin copy it), so a
    /// declaration reads the members of the type that gave it its range. `None` for
    /// every other type.
    pattern_members: Option<Vec<hdl_ast::PatternMember>>,
    /// §5.2 row 36: the `StructLayout::reg` of the packed struct or union layout this
    /// entry was declared with. It travels with the entry (a chained alias, an
    /// import, a package twin copy it); `None` for every other type — a vector, an
    /// enum, a per-instance struct, a type parameter, a class. A typed assignment
    /// pattern `T'{…}` lowers against `T`'s packed layout slot only when the two agree.
    layout_reg: Option<u64>,
    /// §5.2 row 36: when this name was last registered as a type of any kind — a
    /// number from the one counter every type registration draws from
    /// (`Parser::next_type_reg`): a typedef of any kind, an import of the name. A
    /// package twin copies it with the entry, keeping the package's own order. An
    /// unpacked record of the name, which writes no entry here, records its number in
    /// the name's `record_bind` slot (`type_rec.rs`); a typed assignment pattern takes
    /// `T` as the packed struct only when this entry is the fresher of the two. A constant
    /// of the name hides the type from a cast by the same order (`enum_cast.rs`).
    bind: u64,
}

impl TypeInfo {
    /// A 4-state vector kind, or an enum over a 2-state vector base: the types a
    /// `T'(e)` size cast is lowered for. A 2-state vector typedef that is not an enum
    /// stays out (the size cast would not coerce X/Z); an enum over one comes here only
    /// when `enum_type_cast` declines it (a range by name, or past 64 bits).
    fn takes_size_cast(&self) -> bool {
        matches!(self.kind, NetVarKind::Logic | NetVarKind::Reg)
            || (self.enum_type && self.kind == NetVarKind::Bit)
    }
}

/// A parse-time constant (§3 ⑤ ⓓ table): its value, and the WIDTH and sign of the
/// declaration that holds it (`w == 0` ⇒ the width is not known at parse time — a
/// declared range that did not fold; the width-aware twin then declines and the
/// plain i64 fold answers as before).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConstVal {
    pub(crate) v: i64,
    pub(crate) w: u32,
    pub(crate) signed: bool,
}

/// One entry of the parser's constant table (`const_locals`, `pkg_const_scoped`, a
/// package's `PkgBindings::consts`): the value, width and sign `ConstVal` holds, and the
/// `lane` the one writer took (§5.2 PARSE-1). Constructed only where a declaration is
/// recorded (`param_item_to_module_item`, W1) ; an import, a package's export, the
/// generate-for loop's restore and a scope snapshot move the WHOLE entry. No
/// `PartialEq`: the one compare, the wildcard-import ambiguity (`imports.rs`), reads
/// `val()` on both sides, the three fields it compared before the lane existed.
///
/// `lane` belongs to the ENTRY, not to a name in the importing scope: two wildcard
/// imports of the same name with equal values keep the first package's entry, so its
/// lane, and the second package's lane is dropped (`localparam int N = 4` in `p`,
/// `localparam N = 4` in `q`: the name reads `Converted`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ConstEntry {
    pub(crate) v: i64,
    pub(crate) w: u32,
    pub(crate) signed: bool,
    #[allow(dead_code)] // first reader: 68 (b) / Q-TLPCONV
    pub(crate) lane: EntryLane,
}

impl ConstEntry {
    /// The value without its lane: what the wildcard-import compare reads.
    pub(crate) fn val(self) -> ConstVal {
        ConstVal {
            v: self.v,
            w: self.w,
            signed: self.signed,
        }
    }
}

/// Which of W1's paths recorded an entry (`param_item_to_module_item`), by W1's locals
/// `typed`, `w` and `ctx_v`, in this order: total over W1's inserts, nothing else writes
/// one. It says which code decided the number, not that the number is right.
#[derive(Debug, Clone, Copy)]
pub(crate) enum EntryLane {
    /// W1's `(ParamType::Implicit, None)`: no data type and no range was recorded — no
    /// keyword (`localparam X = 5`), a signing keyword only (`localparam signed X = 5`:
    /// "untyped" would not be true of it), the `string` keyword (`params.rs` consumes it
    /// into `Implicit`) or a string typedef (a typedef'd `string` declares `Implicit`).
    /// `localparam [7:0] X` (a range, no keyword) is not in this lane. The value is the
    /// i64 fold or the based literal, the width and sign `param_const_shape`'s.
    NoTypeNoRange,
    /// A type or range with a known width (`w > 0`), and the initializer folded at that
    /// width and converted to the declared type (`ctx_v`, §11.6.1).
    Converted,
    /// A type or range with a known width, the width-aware fold declined, and the i64
    /// fold or the based literal held a value `const_param_fits` admits.
    Fallback,
    /// A type or range whose width is not known here (`w == 0`). Two causes, one lane:
    /// the declared range did not fold, or `param_const_shape` does not know the type.
    WidthUnknown,
}

/// A resolved tf-port type carried through the comma-sticky inheritance:
/// `(net_or_var kind, signed, range, struct-type-name, enum-type-name)`. The struct
/// name is `Some` only for a packed struct/union typedef port (EXT2-C); the enum name
/// (r18/E1) is `Some` for an `enum`-typedef port so `m.name()`/`m.next()` desugar in the
/// body (`var_enum`). Both thread onward so a bare continuation `input e_t a, b` binds
/// every name. The sixth slot is the packed DIMENSION list of a multi-dimensional
/// packed formal (`logic [15:0][3:0] shifts` ⇒ `[[15:0],[3:0]]`, outer first): the
/// formal is declared FLAT (`range` = the product range) and its selects / dimension
/// queries in the body are rewritten by `packed_md.rs`, exactly like a multi-dim
/// packed parameter (§3 ⑤ ⓐ). Empty for every other formal.
///
/// The seventh slot is the UNPACKED dimension list an unpacked-array TYPEDEF brought
/// (§3 ⑤ⓕ). It threads onward for the same reason the struct/enum names do — a bare
/// continuation `input a_t v, w` must give `w` the array type too, not the element.
/// The EIGHTH slot is the shape-parameter name (`T$s`) when the formal's type is an
/// OVERRIDABLE `parameter type T` (§3 ⑤ⓕ). It threads onward for the same reason:
/// a bare continuation `input T a, b` must give `b` the same per-instance shape.
type TfPortType = (
    Option<NetVarKind>,
    bool,
    Option<Range>,
    Option<String>,
    Option<String>,
    Vec<Range>,
    Vec<Dim>,
    Option<String>,
);

/// Flat bit layout of a packed struct: members are placed MSB-first into one
/// `logic [total-1:0]` vector. `fields` carries `(name, lsb_offset, width,
/// ascending, signed, two_state, dbase)` so a `s.field` access desugars to the
/// constant part-select `s[off+w-1 : off]`, and a trailing sub-select (`s.f[i]` /
/// `s.f[a:b]` / `s.f[base±:w]`) can be remapped onto the flat vector with the
/// member's declared direction (`ascending` = `logic [0:N]`, field index 0 = MSB).
/// `signed` is the member's EFFECTIVE signedness (atom types `int`/`byte`/… and
/// `signed`-qualified vectors are signed); the WHOLE-field read is wrapped in a
/// `$signed()` so a signed member reads back negative (a sub-select stays
/// unsigned per §5.4.1, matching iverilog). `two_state` (the member is `bit`/
/// `byte`/`int`/`shortint`/`longint`) drives the `'{…}` pattern desugar to coerce
/// X/Z→0 into that field (§6.11.3), which a 4-state member does not. `dbase` is the
/// member's DECLARED base index — `min(msb, lsb)` of the member's own range (0 for
/// a plain `[N:0]`/`[0:N]`/atom member) — subtracted from a sub-select's source
/// index so a NON-zero-LSB member (`logic [15:8] a; s.a[11:8]`) selects the right
/// field-relative bits instead of reading raw/out-of-range positions (silent X).
/// One packed struct/union member's flat layout: `(name, lsb_offset, width,
/// ascending, signed, two_state, dbase, elem_stride)`. `elem_stride` is the
/// first-level element width of a multi-dim packed member (`logic [1:0][3:0] m` →
/// 4), or 1 for an ordinary single-dim member (so a `s.m[i]` bit-select stays
/// byte-identical). `> 1` marks a multi-dim member whose `m[i]` selects an
/// `elem_stride`-bit element, not a bit. The ninth element (§3 ⑤ ⓓ) is the
/// struct/union TYPE of a NESTED packed-struct member (`perms_t perms;` → the key
/// of the `perms_t` declaration in scope where the member was declared, stored
/// under the name `perms_t`, or `pkg::t` when the member type was scoped — §5.2 row
/// 67b), `None` for every vector/atom/enum member. The member itself is laid out
/// FLAT at the nested type's total width; a chain `s.perms.EX` adds the nested
/// declaration's offsets (`struct_field_chain`), and a nested `'{…}` value recurses
/// into it, wherever the chain or the pattern stands.
type StructFieldLayout = (String, u32, u32, bool, bool, bool, i64, u32, Option<TyRef>);
/// A resolved member's geometry `(lsb_offset, width, ascending, signed, dbase,
/// elem_stride)` — `StructLayout::field`'s answer.
type FieldGeom = (u32, u32, bool, bool, i64, u32);
/// §3 ⑤ ⓒ: a packed-struct member's geometry when the layout is SYMBOLIC —
/// `(lsb_offset, width, signed)` as constant EXPRESSIONS (`SymStructLayout`),
/// folded by elaborate per instance.
type SymGeom = (Expr, Expr, bool, Option<Ident>);
/// §3 ⑤ ⓒ (§4.5.431): a packed struct with at least one member whose width names
/// an OVERRIDABLE parameter — `logic [MemDataWidth-1:0] instr_rdata;` in
/// ibex_lockstep, `MemDataWidth` a header parameter. Both oracles lay the struct
/// out PER INSTANCE, so the parse-time table cannot fold it; the layout is kept
/// as expressions instead — each member's width `msb + 1` (the range must be
/// `[E:0]`), each offset the sum of the widths above it (MSB-first), the total
/// the sum of all — and every emitted part-select / declared range carries them
/// for elaborate to fold with the instance's parameter values. Such a struct is
/// NOT in a packed layout slot: every consumer reading that slot (the `'{…}` pattern, a
/// union, `$bits(T)`, a nested-member chain, a member sub-select) stays loud
/// exactly as before, and only the consumers that take a `SymGeom` see it.
#[derive(Clone)]
struct SymStructLayout {
    /// `(name, lsb_offset, width, signed, shape_param)`, declaration order. §3 ⑤ⓕ:
    /// `shape_param` is `Some("T$s")` for a member declared with an overridable
    /// `parameter type T` — the whole-member READ then emits a per-instance
    /// `CastTarget::SigningParam` and `signed` (the default's) is unused.
    fields: Vec<(String, Expr, Expr, bool, Option<Ident>)>,
    /// The struct's packed width.
    total: Expr,
    /// §5.2 row 67b: the declaration's key (`Parser::next_type_reg`), carried by
    /// every copy of the entry.
    reg: u64,
}
/// Two symbolic layouts are equal when their members and width are (`reg` records
/// where the layout came from).
impl PartialEq for SymStructLayout {
    fn eq(&self, other: &Self) -> bool {
        self.fields == other.fields && self.total == other.total
    }
}
impl SymStructLayout {
    fn field(&self, name: &str) -> Option<SymGeom> {
        self.fields
            .iter()
            .find(|(n, ..)| n == name)
            .map(|(_, o, w, s, sp)| (o.clone(), w.clone(), *s, sp.clone()))
    }
}
/// The member list of one packed struct/union body: the members, each member's
/// NESTED struct/union type (its declaration key, §5.2 row 67b), and — §3 ⑤ⓕ — each
/// member's `T$s` carrier name. The three vectors are index-parallel by construction (`parse_struct_member_list`
/// pushes to all three per declarator). The `bool` is `true` when every member's
/// type is `TypeInfo::layout_exact` (§3.b cont-array-typedef-elem).
type StructMemberList = (
    Vec<StructMember>,
    Vec<Option<TyRef>>,
    Vec<Option<Ident>>,
    bool,
);
/// §3 ⑤ⓕ: bit 0 of `T$s` — the type's SIGNEDNESS. Set in `shape_uncarried` by a
/// use of `T` that cannot follow an override of it.
pub(crate) const SHAPE_AXIS_SIGN: u8 = 1;
/// §3 ⑤ⓕ: bit 1 of `T$s` — the type's 2-STATE kind.
pub(crate) const SHAPE_AXIS_TWO_STATE: u8 = 2;
/// §3 ⑤ⓕ: both shape axes — a position that can follow neither.
pub(crate) const SHAPE_AXIS_ALL: u8 = SHAPE_AXIS_SIGN | SHAPE_AXIS_TWO_STATE;

/// A parsed struct/union member TYPE `(kind, signed, range, packed_dims, nested,
/// shape_param, layout_exact)` (`parse_struct_member_type`). The last is the
/// member type's `TypeInfo::layout_exact`; for a built-in keyword, whether its bounds
/// were written as integer literals (`source_literal`). §3 ⑤ⓕ: `shape_param` is the `T$s`
/// name when the member's type is an OVERRIDABLE `parameter type T` AND the caller
/// lays the member out symbolically, so the member's SIGN can ride a per-instance
/// `CastTarget::SigningParam` node instead of the default's parse-time bool.
type MemberType = (
    NetVarKind,
    bool,
    Option<Range>,
    Vec<Range>,
    Option<TyRef>,
    Option<Ident>,
    bool,
);
/// A member of a packed struct declared `elem_t [hi:0] m`, a packed array of a packed
/// struct (`structs/member_array.rs`). The member is laid out as its keyword twin
/// `logic [hi:0][W-1:0] m`; this marker is what tells it from one, and the element's
/// declaration is read through `elem.key` at each use. `count` is `hi + 1`.
#[derive(Clone)]
struct MemberArray {
    name: String,
    elem: TyRef,
    count: u32,
}

/// How a packed struct member's type was written, recorded at its declaration
/// (§5.2 row 41, `structs/member_array.rs`): what its first token names, and the
/// dimensions written after it. What the field tuple does not keep.
#[derive(Clone, Copy, PartialEq, Eq)]
struct MemberForm {
    ty: FormType,
    dims: usize,
}

/// What the first token of a packed struct member's type names (`MemberForm`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum FormType {
    /// A built-in type keyword with no sign keyword after it: `logic [3:0] q`.
    Keyword(NetVarKind),
    /// The bare name of a `typedef logic [D:0] n;` this container declared (`decl_sites`).
    PageVector,
    /// The bare name of a packed struct typedef this container declared, its typedef
    /// and packed slots one declaration's.
    Struct,
    /// Any other type: a type parameter, an enum, a chained, imported, scoped, escaped or
    /// `$unit` name, a typedef of another form, a keyword with a sign keyword after it.
    Other,
    /// An anonymous `struct packed { … }` or `union packed { … }` with no sign keyword.
    Anonymous,
}

/// Where a declaration a packed-array member's element may name was written
/// (`Parser::decl_sites`).
struct DeclSite {
    container: u64,
    name: String,
    form: SiteForm,
}

/// The two declaration forms a `DeclSite` records.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SiteForm {
    PageVector,
    Struct,
}

/// What a package-level `typedef elem_t [hi:0] name;` stands for: not a typedef (no
/// slot in the name table, so a variable of the type stays refused) but the type of an
/// ANSI port or a package parameter. `outer` is `[hi:0]`, `elem` is `[W-1:0]`, and
/// `elem_key` is the element struct's type key.
#[derive(Clone)]
struct ComposedAlias {
    outer: Range,
    elem: Range,
    elem_key: String,
}

/// What a name in `Parser::idx_scope` is: a loop variable the run-time element index of
/// a composed member may name (`for (int V`, `for (genvar V`), or anything else that
/// binds a name inside a loop body.
#[derive(Clone, Copy, PartialEq, Eq)]
enum IdxKind {
    ForInt,
    Genvar,
    Other,
}

/// What `Parser::module_struct_vars` records of a name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StructVarKind {
    Var,
    Port,
}

#[derive(Clone)]
struct StructLayout {
    fields: Vec<StructFieldLayout>,
    /// The declaration that laid this layout out — its key (§5.2 row 67b,
    /// `Parser::next_type_reg`; 0 for a layout no declaration registers,
    /// `packable_record_layout`'s). Copies (a chained alias, an import, a package
    /// twin, a scope restore) keep it, and the declaration's `TypeInfo::layout_reg`
    /// holds the same number: a variable binding or a nested member stores it, and
    /// reads the layout from `Parser::decl_types` (`decl_key.rs`).
    reg: u64,
    /// The members declared `elem_t [hi:0] m`; empty for every layout that parsed
    /// before such a member existed (`structs/member_array.rs`).
    arrays: Vec<MemberArray>,
    /// How each member's type was written, index-parallel to `fields` for a packed
    /// struct `parse_struct_type` laid out; empty for a union and a record. Read only
    /// through a declaration key (`decl_packed`), never by name, so `PartialEq` leaves
    /// it out and no layout comparison a program already made moves.
    forms: Vec<MemberForm>,
}
/// Two layouts are equal when their members are, a nested member type compared by
/// the name it is stored under: `reg` and the nested keys record where a layout came
/// from, and leave every comparison of layouts (a package body's chained-alias
/// freshness test, `stable_type_key`) exactly as it was.
impl PartialEq for StructLayout {
    fn eq(&self, other: &Self) -> bool {
        self.fields.len() == other.fields.len()
            && self.fields.iter().zip(&other.fields).all(|(a, b)| {
                (&a.0, a.1, a.2, a.3, a.4, a.5, a.6, a.7)
                    == (&b.0, b.1, b.2, b.3, b.4, b.5, b.6, b.7)
                    && a.8.as_ref().map(|t| &t.name) == b.8.as_ref().map(|t| &t.name)
            })
            && self.arrays.len() == other.arrays.len()
            && self
                .arrays
                .iter()
                .zip(&other.arrays)
                .all(|(a, b)| (&a.name, a.count, &a.elem.name) == (&b.name, b.count, &b.elem.name))
    }
}
impl StructLayout {
    fn field(&self, name: &str) -> Option<(u32, u32, bool, bool, i64, u32)> {
        self.fields.iter().find(|(n, ..)| n == name).map(
            |(_, o, w, asc, sgn, _ts, dbase, stride, _nested)| {
                (*o, *w, *asc, *sgn, *dbase, *stride)
            },
        )
    }

    /// The nested struct/union type of member `name` — the declaration its type
    /// named where this layout was declared (`None` for a non-struct member or an
    /// unknown name).
    fn nested_of(&self, name: &str) -> Option<&TyRef> {
        self.fields
            .iter()
            .find(|(n, ..)| n == name)
            .and_then(|f| f.8.as_ref())
    }

    /// The `elem_t [hi:0]` record of member `name`, if it was declared so.
    fn member_array(&self, name: &str) -> Option<&MemberArray> {
        self.arrays.iter().find(|a| a.name == name)
    }
}

/// The struct/enum NAME bindings one package body made (see `Parser::pkg_bindings`).
#[derive(Clone, Default)]
struct PkgBindings<'s> {
    /// `(name, "pkg::t")` for every struct-typed variable/parameter.
    var_struct: Vec<(String, TyRef)>,
    /// Names eligible for the scalar `'{…}` pattern desugar (non-union, no dims).
    struct_scalar: Vec<String>,
    /// Names that are a 1-D array of a struct (`arr[i].member` / `arr[i] = '{…}`
    /// desugar) — the array twin of `struct_scalar`, replayed under the same
    /// landed-binding gate.
    struct_1d_array: Vec<String>,
    /// `(name, "pkg::e")` for every enum-typed variable/parameter.
    var_enum: Vec<(String, TyRef)>,
    /// §3 ⑤ ⓐ: `(name, dims)` for every multi-dimensional packed parameter
    /// (`packed_md_params`), replayed on import like `var_enum`.
    packed_md: Vec<(String, Vec<Range>)>,
    /// §3 ⑤ ⓓ: `(name, value)` for every literal-valued constant the package
    /// DECLARED (`const_locals` ∩ its own declarations — an imported constant is
    /// not re-exported), replayed on import into `const_locals`.
    consts: Vec<(String, ConstEntry)>,
    /// Every constant name the package DECLARES, foldable at parse time or not: an import
    /// of it can hide a type. Shared: each import reads the bindings through a copy.
    const_names: Option<std::rc::Rc<enum_cast::ScopeConsts<'s>>>,
}
/// A snapshot of the parser's lexically-scoped registries, used to give a
/// procedural block its own scope: snapshotted at the block's first body-local
/// typedef DEFINITION or struct/enum-typed VAR declaration and restored when the
/// block ends, so a local name is visible inside the block but does NOT leak out
/// or clobber a same-named outer name (which would be a silent-wrong — iverilog
/// scopes both). The TYPE-name table scopes a body-local `typedef`
/// (§4.5.51); the VAR-name-keyed maps scope a block-local struct/enum variable
/// whose name shadows an outer struct/enum variable (else a later outer
/// `x.field` would desugar against the inner layout — `b` instead of `bb`).
struct ScopeSnapshot<'s> {
    // TYPE-name-keyed (a body-local typedef definition): §5.2 row 66's name table.
    type_names: std::collections::HashMap<String, type_rec::NameSlots>,
    // VAR-name-keyed (a block-local struct/enum variable shadowing an outer one).
    var_struct: std::collections::HashMap<String, TyRef>,
    var_unpacked_struct: std::collections::HashMap<String, TyRef>,
    // N3: a dynamic array of a PACKABLE record (`rec_t arr[]`, all-integral members) →
    // the record type name. `arr` lowers to a single `DynArray` net of the packed-
    // struct total width; `arr[i].field` is a part-select on the element (offsets
    // computed on demand from the name's record slot via `packable_record_layout`).
    record_array_vars: std::collections::HashMap<String, TyRef>,
    // N3 heterogeneous heap (SoA): a dyn array of a NON-uniform record (mixed 2-/4-state,
    // or a string/real member) → the record type name. Each member becomes its own typed
    // dyn array `$unp$arr$field`, so `arr[i].field` = a native dyn element access (per-
    // field 2-state/string/real semantics come for free, unlike the packed single-net).
    record_soa_vars: std::collections::HashMap<String, TyRef>,
    var_enum: std::collections::HashMap<String, TyRef>,
    struct_scalar_vars: std::collections::HashSet<String>,
    struct_1d_array_vars: std::collections::HashSet<String>,
    /// §4.5.425: names declared `struct_t [N:0] v` (a PACKED array of a packed struct,
    /// `NetVarDecl` whose `dtype` has range `[N:0]` and packed dims `[struct flat range]`): `v[i].field` desugars
    /// to a part-select on the packed element exactly as `struct_1d_array_vars` does
    /// on an unpacked element (the geometry is the element's either way).
    struct_packed_array_vars: std::collections::HashSet<String>,
    packed_md_params: std::collections::HashMap<String, Vec<Range>>,
    wildcard_bound: std::collections::HashSet<String>,
    local_decl_names: std::collections::HashSet<String>,
    scope_type_names: std::collections::HashSet<String>,
    const_locals: std::collections::HashMap<String, ConstEntry>,
    const_over_type: std::collections::HashMap<String, u64>,
    scope_consts: Option<std::rc::Rc<enum_cast::ScopeConsts<'s>>>,
    scope_reg_floor: u64,
    // §5.2 row 67a: the class records of the classes this scope declared (and its
    // enclosing scopes', down to the unit's), for an `extends` or a with-block to
    // replay; the class-handle bindings (V10).
    class_records: std::collections::HashMap<String, class_scope::ClassRec>,
    var_class: std::collections::HashMap<String, String>,
    cur_container: Option<u64>,
}

/// What a wildcard import does with one bare type name its package exports, decided
/// once per name for every type map (`wildcard_type_bind`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum WildcardBind {
    /// The importing scope declares the name itself: no map learns the package's.
    Skip,
    /// A unit-scope binding a container's import is nearer than (§4.5.434): overwrite
    /// it in every map the package's type writes.
    Replace,
    /// Anything else: bind only where the map has no entry for the name.
    IfAbsent,
}

/// A trailing READ sub-select on a packed-struct member, normalized to an
/// indexed part-select *relative to the field part-select* `pv = s[off+w-1:off]`
/// (so elaborate's `IndexedPart`-on-`PartSelect` fold keeps it FIELD-bounded —
/// out-of-field bits read X, never leak into an adjacent member). Every form
/// (bit / regular `[a:b]` / indexed `[base±:w]`) collapses to one indexed shape:
/// the offset/width address `pv[w-1:0]`, where `pv[k]` = flat bit `off+k`.
enum FieldSel {
    Whole, // `s.f` — read the whole field
    Indexed {
        offset: Expr,
        width: Expr,
        dir: PartDir,
    },
}

/// A parsed `parameter`/`localparam` declaration. `Scalar` = the ordinary
/// `ParamDecl` (elaborate folds the value). `ConstArrayVar` = an A2a body
/// ARRAY parameter (`localparam int RHO [0:4] = '{…}`) desugared to the
/// equivalent variable-array `NetVarDecl` with `const_param: true`.
enum ParamItem {
    Scalar(ParamDecl),
    ConstArrayVar(NetVarDecl),
}

/// The parsed TYPE PREFIX of a parameter/localparam decl —
/// `[parameter|localparam] [signing] [data_type] [packed_range]` — shared by
/// EVERY name in a comma-list (`localparam [T] A = 1, B = 2` /
/// `#(parameter [T] A = 1, B = 2)`). Split from the name+value tail
/// (`finish_param_assignment`) so the prefix parses ONCE and an unadorned
/// continuation (`, B = 2`) inherits the leading type/width/signedness
/// (IEEE §6.20.1) instead of silently re-defaulting to a value-sized implicit
/// param. `expl0`/`expl1` keep explicit-signing PRESENCE (leading/trailing) for
/// the A2a array desugar's `signed_eff`.
#[derive(Clone)]
struct ParamPrefix {
    start: Span,
    kind: ParamKind,
    signed: bool,
    ty: ParamType,
    var_kind: Option<NetVarKind>,
    forced_range: Option<Range>,
    explicit_range: Option<Range>,
    expl0: Option<bool>,
    expl1: Option<bool>,
    /// §3 ⑤: the typedef NAME (`type_name_key` — `"pkg::t"` or bare `t`) when the
    /// prefix was a user type (`localparam exc_cause_t E = …`). `finish_param_assignment`
    /// binds the parameter name to it exactly like `parse_typed_decl` binds a variable
    /// (struct member desugar, `'{…}` pattern, enum methods). `None` for every keyword
    /// or implicit prefix ⇒ byte-identical.
    tyname: Option<String>,
    /// §3 ⑤ ⓐ: the packed dimensions AFTER `explicit_range` (`logic [3:0][7:0]` ⇒
    /// `[[7:0]]`, a typedef's `TypeInfo::packed`). Non-empty ⇒ the parameter is
    /// declared flat and its selects are rewritten (`packed_md.rs`); empty for
    /// every parameter that parsed before ⇒ byte-identical.
    packed_dims: Vec<Range>,
    /// §3 ⑤ ⓕ: the UNPACKED dimensions of an unpacked-array typedef prefix
    /// (`typedef int a_t [0:2]`, a `TypeInfo::unpacked`). Non-empty ⇒
    /// `finish_param_assignment` desugars the parameter through `parse_array_param`
    /// like the explicit `localparam int P [0:2]` spelling, appending these AFTER
    /// the dims written on the name; empty for every prefix that parsed before ⇒
    /// byte-identical.
    typedef_unpacked: Vec<Dim>,
    /// The declared kind a `ParamDecl` of this prefix records (`param_dtype`): the
    /// keyword's kind (`string` ⇒ `Kind(String)`), the typedef entry's
    /// `TypeInfo::decl_kind` for a user type, `Implicit` when no type keyword was
    /// written. Set in each arm of `parse_param_prefix`.
    decl_kind: TypeKind,
    /// The prefix was the `string` keyword, which leaves no other trace here (`ty` is
    /// `Implicit`, `var_kind` `None`, the same as `parameter [3:0][1:0] P`). §3 ⑤ⓐ's
    /// pattern rewrite reads it: `string` takes no packed dimensions, so such a
    /// declaration keeps its refusal rather than gain a value.
    string_kw: bool,
}

/// The components of a parsed `property_spec` (the body shared by an inline
/// `assert property(<spec>)` and a named `property NAME; <spec>; endproperty`):
/// `(clock, disable_iff, antecedent, implication_kind, consequent,
/// consequent_clock, prop_expr, local_vars)`. A flat implication leaves `prop_expr`
/// `None`; a property-operator tree fills it (the flat fields then hold
/// placeholders). `local_vars` (slice N2c) is the body-start `int x;` declarations.
type PropertySpecParts = (
    Sensitivity,
    Option<Expr>,
    Sequence,
    ImplicationKind,
    Sequence,
    Option<Sensitivity>,
    Option<PropExpr>,
    Vec<SvaLocalDecl>,
);

pub struct Parser<'t, 's> {
    toks: &'t [Spanned],
    src: &'s str,
    pos: usize,
    src_end: u32,
    pub errors: Vec<ParseError>,
    /// Non-fatal observations — see [`ParseWarn`]. Never gates the parse.
    /// Pushed only through `warn_select_base` and `record_unique_qualifier`.
    pub warnings: Vec<ParseWarn>,
    error_limit: usize,
    /// P2-5: live expression-recursion depth; capped so a pathological
    /// `((((…))))` yields a parse error instead of a stack overflow.
    expr_depth: u32,
    /// STMT-DEPTH: live statement-recursion depth; capped so pathological
    /// `begin begin … end end` nesting yields a parse error, not a SIGABRT.
    stmt_depth: u32,
    /// PARSE-CONCAT-CAP: cumulative count of parsed expression nodes (every
    /// `expr()` call). A flat `{a,a,…}` concat / arg list builds one `Expr` (80 B)
    /// per element with no depth, so the expr comma-loops are bounded by this
    /// GLOBAL budget (`MAX_AST_NODES`) rather than per-list — robust against the
    /// many-lists bypass too. Monotonic (never decremented).
    node_count: usize,
    /// Latched once `node_count` passes `MAX_AST_NODES`; the expr comma-loops stop
    /// pushing so the AST cannot exceed the budget, and the diagnostic fires once.
    node_budget_blown: bool,
    /// Token indices taken as the contextual keyword `inside` (the `inside` operator and
    /// `case … inside`); every other identifier token spelled `inside` is a NAME use
    /// (`api.rs`, `TopItem::InsideNameUse`).
    inside_kw_at: Vec<usize>,
    /// §5.2 row 66: every declared type's `TypeInfo`, by its declaration key
    /// (`type_rec.rs`). Never restored with a scope, like `decl_types`.
    type_infos: std::collections::HashMap<DeclKey, TypeInfo>,
    /// §5.2 row 41: the declarations a packed-array struct member's element may name, by
    /// their `TypeInfo` key: a named packed struct typedef, and a vector typedef written
    /// `typedef logic [D:0] n;` (D a decimal literal), each with the container it was
    /// written in and the name it declared. Written only where those parse, outside a
    /// subroutine or block body and for an unescaped name (`note_decl_site`); never
    /// restored with a scope: a key is drawn once, so a slot that copies it finds the
    /// declaration's own site, and the reader compares the container and the name
    /// (`structs/member_array.rs`).
    decl_sites: std::collections::HashMap<DeclKey, DeclSite>,
    /// §5.2 row 41: a body-local `typedef` (`parse_body_typedef_def`) is being parsed:
    /// it records no `decl_sites` entry, holds no packed-array member and declares no
    /// alias of one.
    in_body_typedef: bool,
    /// §5.2 row 66: the type NAMES in scope — per name, one slot per kind of entry
    /// (typedef, packed struct or union, per-instance struct, unpacked record, folding
    /// enum, union flag), each kept by its own rule (`type_rec.rs`). Accumulates
    /// across the source unit; scoped through `ScopeSnapshot`.
    type_names: std::collections::HashMap<String, type_rec::NameSlots>,
    /// §4.5.437: the TYPE parameters of the current module-like (`parameter type T`),
    /// by name — the width parameter each desugars to and the default's signedness.
    type_params: std::collections::HashMap<String, type_params::TypeParam>,
    /// §4.5.437: the compilation-unit scope's type parameters (`type_params` is
    /// reset to these at every module-like).
    cu_type_params: std::collections::HashMap<String, type_params::TypeParam>,
    /// §3.b: the type parameters the CURRENT container declared while `in_package`,
    /// by name — the `endpackage` twin pass's positive record of what this body owns.
    ///
    /// It cannot be read back off `type_params`, which every container seeds from
    /// `cu_type_params`: a compilation-unit `parameter type PT` is in `type_params`
    /// inside every later package, so a user `parameter int PT$w` there would have
    /// satisfied a `<stem>$w` + `type_params` pair and registered a `p::PT` twin for
    /// a type the package never declared (both oracles reject that program; vita
    /// answered a 3-bit type). Cleared at every container start, so a previous
    /// package's names cannot reach this one either.
    pkg_type_param_names: std::collections::BTreeSet<String>,
    /// §3 ⑤ⓕ: the shape-parameter names (`T$s`) of the current module-like whose
    /// group SYNTHESIZED a guard (i.e. an OVERRIDABLE type parameter).
    shape_carriers: std::collections::HashSet<String>,
    /// §3 ⑤ⓕ: for each shape carrier (`T$s`) the OR of the axis bits at least one
    /// use of `T` could not follow — [`SHAPE_AXIS_SIGN`] and
    /// [`SHAPE_AXIS_TWO_STATE`]. PER-AXIS, not a name set: a `T'(e)` cast and a
    /// packed-struct member of type `T` carry the SIGN per instance (a
    /// `CastTarget::SigningParam` node folded from `T$s`) but have nowhere to put a
    /// 2-state KIND, while an enum base / class property / function RETURN type
    /// carry neither. `narrow_shape_guards` keeps exactly the blocked bits in the
    /// compare; an absent name (0) narrows to the arity bits as before.
    shape_uncarried: std::collections::HashMap<String, u8>,
    /// §3 ⑤ⓕ: `U$s` → the ROOT carrier its VALUE names, for `parameter type U = T`
    /// (and its chains). An uncarried use of `U` has to mark `T`'s guard: `U` is not
    /// overridable and synthesizes none, so without the alias nothing would keep the
    /// strict compare on the parameter the user actually overrides.
    shape_alias: std::collections::HashMap<String, String>,
    /// §3 ⑤ ⓒ: the OVERRIDABLE parameters of the current module-like — the ANSI
    /// header's `parameter`s and, in a module with no header, its body
    /// `parameter`s (IEEE §6.20.1; everything else the table can hold is a
    /// localparam). The symbolic struct layout is keyed POSITIVELY on this set: a
    /// member width the table could not fold is laid out per instance only when
    /// it names one of these — a `localparam` the table DECLINED (an `x` bit, a
    /// truncating initializer, a based literal narrower than its type) keeps its
    /// loud refusal, because the decline is what stops a wrong elaborate-side
    /// value (25 census pins). Module-scoped; cleared per module.
    overridable_params: std::collections::HashSet<String>,
    /// Variable name → its struct type name (module-scoped; cleared per module).
    var_struct: std::collections::HashMap<String, TyRef>,
    /// Scalar (no unpacked dims) packed-struct variable names — the subset of
    /// `var_struct` keys eligible for the `'{e0,…}` assignment-pattern desugar
    /// (§10.9.1). An array-of-struct (`st_t a[4]`) is in `var_struct` but NOT
    /// here, so `a = '{…}` is left on the unpacked-array path, never mistaken
    /// for a packed-struct concat. Module-scoped; cleared per module.
    struct_scalar_vars: std::collections::HashSet<String>,
    /// 1-D-array-of-packed-struct variable names (`st_t arr[N]`) — eligible for
    /// the element pattern `arr[i] = '{…}` (the element is a scalar struct). A
    /// scalar struct (0 dims, in `struct_scalar_vars`), a multi-dim array (≥2
    /// dims), and a union array are all excluded. Module-scoped.
    struct_1d_array_vars: std::collections::HashSet<String>,
    struct_packed_array_vars: std::collections::HashSet<String>,
    /// §4.5.425 (review B F3): the struct layout name and "one packed dim after the
    /// typedef" flag of the previous ANSI port, so a pure continuation
    /// (`input cfg_t [1:0] a, b`) binds `b`'s member desugar like `a`'s.
    ansi_prev_struct: Option<(String, bool)>,
    /// §3 ⑤ ⓐ: a multi-dimensional packed PARAMETER name → its packed dims, outer
    /// first (`parameter logic [3:0][4:0] P` ⇒ `[[3:0],[4:0]]`). The parameter is
    /// declared FLAT and a select on the name is rewritten to the flat part-select
    /// (`packed_md.rs`). Module-scoped like `var_struct`; block-scoped through
    /// `ScopeSnapshot`; a same-named declaration unbinds it.
    packed_md_params: std::collections::HashMap<String, Vec<Range>>,
    /// The `pkg::P` twins of `packed_md_params`, captured at `endpackage` for a
    /// scoped read `p::P[i]`. Unit-scoped (never cleared), like the `pkg::` twins'
    /// type slots.
    packed_md_scoped: std::collections::HashMap<String, Vec<Range>>,
    /// §3 ⑤ⓖ: while a function body with a multi-dimensional packed return type is
    /// parsed, the function's name — its return variable (IEEE §13.4.1), bound in
    /// `packed_md_params` like a formal — and whether its dimension bounds are all
    /// decimal literals.
    /// Its selects are held to the shapes the flat twin carries (`packed_md.rs`).
    /// `None` everywhere else.
    md_ret_var: Option<(String, bool)>,
    /// Round-9: variable name → its UNPACKED-struct type name (module-scoped;
    /// cleared per module). Drives the `k.field` → `k$field` member-net desugar.
    var_unpacked_struct: std::collections::HashMap<String, TyRef>,
    record_array_vars: std::collections::HashMap<String, TyRef>,
    /// N3 SoA record arrays (var → typename): a NON-uniform record dyn array whose
    /// members each became a `$unp$arr$field` typed dyn array (module-scoped).
    record_soa_vars: std::collections::HashMap<String, TyRef>,
    /// §3 ⑤ⓓ: how many ANONYMOUS packed struct/union member types this parse has
    /// laid out (`parse_anon_member_type`); the next one's ordinal, so each minted
    /// type key is unique within the parsed unit.
    anon_member_types: u32,
    /// §3 ⑤ⓓ: live nesting depth of anonymous member types (`struct packed { struct
    /// packed { … } m; } n;`), capped like `stmt_depth` so a pathological nest is a
    /// parse error, not a stack overflow.
    anon_member_depth: u32,
    /// §5.2 row 36: the last `StructLayout::reg` handed out (`next_type_reg`). Never
    /// restored with a scope, so a number names one declaration for the whole parse.
    type_reg_last: u64,
    /// §5.2 row 67b: every type declaration's layout by its key (`decl_key.rs`).
    /// Never restored with a scope: a binding or a nested member made in one scope
    /// reads its declaration wherever it is used.
    decl_types: std::collections::HashMap<DeclKey, DeclType>,
    /// §5.2 row 36: a typed assignment pattern `T'{…}` is being lowered
    /// (`parse_typed_assign_pattern`) — the refusals only a typed pattern makes (a
    /// nested `'{…}` for a union member) read it; the untyped pattern never sets it.
    typed_pattern_lowering: bool,
    /// Module-scope `localparam` name → its constant value, but ONLY when the value
    /// is a pure literal constant (no `parameter` dependency). Used to fold a
    /// constant generate-array hier index (`g[P].x`, P a localparam). Safe because a
    /// `localparam` is non-overridable, so a literal value is fixed at parse time; a
    /// `parameter` (overridable) is never recorded → its index stays loud, never
    /// silently folding to a value an instance override could disagree with.
    /// Module-scoped; cleared per module.
    ///
    /// §3 ⑤ ⓓ widened the WRITERS and the READERS. Written also by a package
    /// `parameter` and by a body `parameter` of a module that HAS an ANSI
    /// parameter header (both are localparams by IEEE §6.20.1 — nothing can
    /// override them), only when the value fits the parameter's declared type
    /// (`const_param_fits`); replayed on `import` from `PkgBindings::consts` (a
    /// wildcard never over a local declaration) and read scoped through
    /// `pkg_const_scoped`. Every declaration of the name drops the entry
    /// (`unbind_struct_enum_name`, the header lists), so an overridable header /
    /// body `parameter`, a port or a variable named like an imported constant
    /// shadows it — the read then declines, and the consumer stays loud. Scoped
    /// with `ScopeSnapshot` (a generate block's `localparam` ends with the
    /// block). Read by the packed-struct member layout (`member_width` /
    /// `member_ascending` / `member_dbase`), the constant generate-array index
    /// and the enum-label fold — one evaluator (`try_const_index`) for all. The
    /// entry also carries the constant's declared WIDTH and sign (§4.5.418) so the
    /// width-aware twin `try_const_index_w` can fold a member-width expression at
    /// the width IEEE §11.6 gives it (a 32-bit `W + 2` wraps; the i64 fold did not).
    const_locals: std::collections::HashMap<String, ConstEntry>,
    /// The names in scope that are both a constant (a parameter, a genvar, an enum label,
    /// an imported constant) and a type, with the constant's number from the counter every
    /// type registration draws from (`next_type_reg`): the later of the two is the one the
    /// name denotes (`constant_hides_type`). Empty in almost every design.
    const_over_type: std::collections::HashMap<String, u64>,
    /// The constants the innermost module or generate block declares. Shared, so a
    /// scope snapshot copies nothing.
    scope_consts: Option<std::rc::Rc<enum_cast::ScopeConsts<'s>>>,
    /// The counter's value where the innermost module or generate block began: a
    /// registration above it belongs to that scope.
    scope_reg_floor: u64,
    /// §3 ⑤ ⓓ: `"pkg::W"` → value for every constant a package exported
    /// (`const_locals` at its `endpackage`, own declarations only). Unit-scoped,
    /// like `packed_md_scoped`; read by `try_const_index` for a `pkg::W` operand.
    pkg_const_scoped: std::collections::HashMap<String, ConstEntry>,
    /// §3 ⑤ ⓓ: the current module-like has an ANSI `#(…)` parameter header, so a
    /// body `parameter` is a localparam (IEEE §6.20.1) and may be recorded in
    /// `const_locals`. Set after the header is parsed; false in a package (whose
    /// `parameter`s are localparams by the same clause, via `in_package`).
    has_param_header: bool,
    /// §3 ⑤ ⓓ: the nested struct type of the member an lvalue just resolved to
    /// (`s.perms = …`, `arr[i].perms = …` — a whole-member write of a NESTED
    /// struct member), so `maybe_struct_pattern_rhs` can desugar a `'{…}` on the
    /// right-hand side against that member's layout. Reset at every lvalue
    /// parse; consumed (taken) by the assignment hook.
    member_pattern_ty: Option<TyRef>,
    /// ⓑ-breadth (§8.25): override specializations of parameterized classes,
    /// produced by `monomorphize_param_classes` and appended at top level.
    pending_mono_specs: Vec<ClassDecl>,
    /// §5.2 row 67a: while a class body is parsed, the names it has bound so far —
    /// each property's declarators once its declaration bound them, and every name an
    /// `extends` replayed — in order. `None` outside a class body. Never snapshotted:
    /// `parse_class_decl` swaps it in and out around the body.
    class_decl_names: Option<Vec<String>>,
    /// §5.2 row 67a: class name → what its body bound (`ClassRec`), recorded at
    /// `endclass` after the body's bindings are dropped from the enclosing scope, so a
    /// derived class's `extends` can bind the inherited properties again. Part of
    /// `ScopeSnapshot` and NOT cleared at a container's start: a unit-scope class is a
    /// base for a module's class, and a module's own records go with its scope.
    class_records: std::collections::HashMap<String, class_scope::ClassRec>,
    /// §5.2 row 67a (V10): a class-handle variable → its class (`C h;`), for the
    /// with-block of `h.randomize() with { … }` to resolve in C's record. Scoped with
    /// the other variable-keyed maps (snapshot / restore / per-container clear;
    /// dropped by any declaration of the name, `unbind_struct_enum_name`).
    var_class: std::collections::HashMap<String, String>,
    /// §5.2 row 67a: per open `begin`/`fork` block, the class-handle bindings its plain
    /// block-local declarations shadowed, put back at the block's end. Not
    /// snapshotted: `block_body` pushes and pops it.
    block_handle_shadows: Vec<Vec<(String, String)>>,
    /// §5.2 row 67a: the module / interface / program / package being parsed (a number
    /// from `container_seq`), `None` at the compilation-unit scope. Part of
    /// `ScopeSnapshot`, so a container's end gives the unit's `None` back. A class
    /// record keeps the container it was taken in; one replayed in another container
    /// (a `$unit` class) is a lane this row opened (`replay_class_record`).
    cur_container: Option<u64>,
    container_seq: u64,
    /// §23.11 binds written INSIDE a module/interface body. A bind whose target is a
    /// module NAME means the same thing wherever it is written — elaborate keys the
    /// bind table by target module name alone and wires the checker in each target
    /// INSTANCE's scope (`elaborate/driver.rs`), never consulting the directive's
    /// enclosing scope — so a body bind is hoisted here and appended to the source
    /// unit as an ordinary `TopItem::Bind`. There is no `ModuleItem::Bind`: the AST
    /// is frozen and needs no new variant for a construct whose meaning is
    /// scope-independent. Drained (and asserted empty) in `parse_source_unit`.
    pending_binds: Vec<BindDecl>,
    /// A body parameter/localparam COMMA-LIST (`localparam A=1, B=2;`) yields one
    /// `ModuleItem` per name from a single `parse_module_item` call. The FIRST is
    /// returned inline; the REST queue here (FIFO) and drain at the top of
    /// `parse_module_item` and `parse_gen_item` (which wraps them), plus the
    /// single-item `parse_gen_branch` arm, so every name lands in the SAME scope.
    pending_module_items: Vec<ModuleItem>,
    /// §4.5.434: compilation-unit-scope declarations (IEEE §3.12.1) — a `typedef`,
    /// `localparam`/`parameter` (a unit-scope `parameter` is a localparam, §6.20.1),
    /// `function` or `task` written OUTSIDE any module. The parser registers the
    /// type / constant under the unit scope as it goes (a later module sees the
    /// bare name), and the item itself is replicated into the body of every LATER
    /// module and interface (`inject_cu_items`) so elaborate binds it exactly as a
    /// module-local declaration — minus any name the module declares itself
    /// (the local declaration shadows, §3.12.1).
    cu_items: Vec<ModuleItem>,
    /// §4.5.434: the names each package declares (typedef / parameter / function /
    /// task / variable), recorded at `endpackage`, so a module's `import p::*` can
    /// shadow a unit-scope item of the same name (review B A-2: the import is the
    /// nearer scope, IEEE §26.3 — both oracles read the package's).
    pkg_exports: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    /// §4.5.434: the unit-scope TYPE names, so a module's `import p::*` can rebind a
    /// bare type name the unit declared (review A A-2: the import is the nearer scope,
    /// §26.3 — the wildcard copy otherwise yields to an existing bare entry).
    cu_type_names: std::collections::BTreeSet<String>,
    /// SV §11.5 loop-control context stack (one entry per enclosing for/while/
    /// repeat/forever/foreach being parsed). `break`/`continue` desugar to
    /// `disable <synthetic-label>` of the innermost loop; the loop is wrapped in
    /// a synthetic named block ONLY when the corresponding control was used (so a
    /// loop with no break/continue is byte-identical). The top entry is the
    /// innermost loop.
    loop_labels: Vec<LoopLabels>,
    /// Variable name → its enum type name (module-scoped; cleared per module like
    /// `var_struct`). Lets `x.first/last/next/prev/name/num` desugar to literals /
    /// ternary chains over the enum's labels.
    var_enum: std::collections::HashMap<String, TyRef>,
    /// §3 ⑤: per-PACKAGE struct/enum NAME bindings — `(var_struct, struct_scalar_vars,
    /// var_enum)` entries a package body made for its own variables and parameters,
    /// captured at `endpackage` (the module-scoped maps are cleared at the next
    /// container) with the type spelled as the package's `pkg::t` twin. `import
    /// pkg::X;` / `import pkg::*;` replay them into the importing scope so
    /// `ExcCauseIrqNm.lower_cause` / `ev.name()` desugar in a module exactly as they
    /// do inside the package. Unit-scoped (never cleared), like the `pkg::` twins'
    /// type slots.
    pkg_bindings: std::collections::HashMap<String, PkgBindings<'s>>,
    /// Names whose CURRENT struct/enum binding came from a WILDCARD import replay
    /// (never a local declaration). An explicit `import r::X` may drop only such a
    /// binding of `X` (IEEE §26.8: explicit beats wildcard); a local `X` — a struct
    /// variable that happens to share a package TYPE's name, say — stays bound.
    /// Scoped with the binding maps (snapshot / restore / per-module clear).
    wildcard_bound: std::collections::HashSet<String>,
    /// Every name the current module has DECLARED so far (ports, parameters, nets,
    /// variables) — the parser twin of elaborate's `gather_local_decl_names`, built
    /// incrementally. A wildcard import replay never binds one of these (IEEE §26.3):
    /// a `logic [7:0] V [0:1]` declared BEFORE `import p::*` writes no struct map, so
    /// the replay's `!var_struct.contains_key` test alone could not see it and bound
    /// p's struct `V` over a plain local array (review R1: PRE ran, POST refused).
    local_decl_names: std::collections::HashSet<String>,
    /// The bare TYPE names the current scope binds itself — its `typedef`s (every
    /// kind), its type parameters and its explicit imports. A wildcard import never
    /// binds one of these, in any type map (IEEE §26.3: a wildcard-imported name is
    /// imported only when it is neither declared in the importing scope nor imported
    /// explicitly there). At the unit scope it holds the unit's own; every container
    /// and every generate block starts empty, and `ScopeSnapshot` gives the set back
    /// to the enclosing scope. §5.2 row 1: without it `typedef … st; import p::*;
    /// st s2;` took p's `st` whenever the unit scope also declared an `st` (the
    /// §4.5.434 replacement), and at the unit scope an `import p::*` replaced the
    /// unit's own `typedef st` — `102 bits=12` where both oracles print `06 bits=8`.
    /// §3.a ⑤ⓚ: the type names this container's declarations recorded struct members
    /// under (`NetVarDecl::pattern_members`), with the declarations' start offsets, and
    /// the offsets whose type name a later typedef, type parameter or import of the
    /// container binds again — where the oracles split on which type the earlier
    /// declaration has. `parse_module_like` clears those records at the container's end.
    /// §3.a ⑤ⓚ: the type name the previous ANSI port recorded members under, for a
    /// bare continuation (`output exc_cause_t a, b`).
    ansi_prev_pattern_ty: Option<String>,
    pattern_used: std::collections::HashMap<String, Vec<u32>>,
    pattern_rebound: std::collections::HashSet<u32>,
    scope_type_names: std::collections::HashSet<String>,
    /// SV §6.19.5 `x.name()`: a synthetic `function string $enum_name$<T>(x)` —
    /// a `case(x)` returning each label's string literal — generated on first use
    /// per enum type in the CURRENT container, then injected into its body at the
    /// end (`take_pending_enum_name_fns`). A string-returning function gives the
    /// EXACT label length in every context (assign AND `$display("%s", …)`),
    /// which a packed string-literal ternary cannot (it pads to the widest label).
    /// BTreeMap (not HashMap) so the module-end injection order is DETERMINISTic
    /// (3-OS byte-identical golden — never iterate a HashMap into the AST).
    /// Keyed by function name; the label list beside it tells two same-named types
    /// apart.
    #[allow(clippy::type_complexity)]
    pending_enum_name_fns: std::collections::BTreeMap<String, (Vec<(String, i64)>, FunctionDef)>,
    /// True while parsing a `package … endpackage` body. IEEE §6.20.1: a
    /// `parameter` declared in a package is treated as a `localparam` (a package
    /// is never instantiated, so nothing can override it) — the A2a array-parameter
    /// path reads this to accept `parameter T X[N] = '{…}` there.
    in_package: bool,
    /// True while parsing a `program … endprogram` body. A program has no
    /// deferred immediate assertion item (IEEE 1800-2017 A.1.7
    /// `non_port_program_item`), so `parse_module_item` keeps that form loud there.
    in_program: bool,
    /// True while a function or task body is parsed (`tf_body`): every function and
    /// task — module, interface, package, program, `$unit` and class, constructors
    /// included. A `unique` / `priority if … else if` chain there keeps the
    /// first-`if`-only violation arm, the rule before §4.5.585, so subroutine bodies
    /// keep PRE's tree (`parse_unique_priority`); chains are armed only in procedural
    /// code outside a subroutine (`initial`, `always*`, `final` and the `fork`
    /// branches inside them). Measured reasons, one per route into a body:
    /// - the constant-function interpreter refuses at elaboration (`VITA-E3009`) a
    ///   function whose call reaches an armed tail (ROADMAP §3.b `unique-const-fn`);
    /// - a continuous assign that reaches a class handle re-runs the function it calls
    ///   on every settle pass (ROADMAP §2 🆕 AB (a); §4.5.590 removed only its time-0
    ///   run on `x`), and that run reaches what the function calls: a class method
    ///   through a handle or `this.`, a constructor through `new`, an item
    ///   `function void` with no formals, and a task (a function calling a task is
    ///   accepted). An armed miss there reports more often than verilator does
    ///   (ROADMAP §3.b `unique-if-chain`);
    /// - the package-scoped call closure walk (`elaborate/src/package.rs`
    ///   `pkg_stmt_pure_orig`) treats the synthesized arm as impure, so arming a body
    ///   a `pk::f(…)` call reaches refuses (`VITA-E3009`) a design PRE runs (a lone
    ///   `unique if` there is refused already).
    first_if_arm_only: bool,
    /// While the member list of a package-level, named `struct packed` is parsed: a
    /// member may be declared `elem_t [hi:0] m` (`structs/member_array.rs`).
    composed_ok: bool,
    /// The `(element, count)` of the member type `parse_struct_member_type` just
    /// resolved, taken by the member list for each of its declarators.
    pending_member_array: Option<(TyRef, u32)>,
    /// The `MemberArray` list of the member list that just ended, taken by
    /// `parse_struct_type` for the layout.
    member_arrays_out: Vec<MemberArray>,
    /// The `MemberForm` of each member of the member list that just ended, taken by
    /// `parse_struct_type` for the layout.
    member_forms_out: Vec<MemberForm>,
    /// `typedef elem_t [hi:0] name;` by key: bare while its package body is parsed,
    /// `pkg::name` from `endpackage` on. Unit-scoped, like the `pkg::` twins.
    composed_aliases: std::collections::HashMap<String, ComposedAlias>,
    /// The names bound by the loops around the cursor, innermost last; the fact a
    /// run-time element index of a composed member is admitted on.
    idx_scope: Vec<(String, IdxKind)>,
    /// The body of an `always_comb` is being parsed.
    in_always_comb: bool,
    /// A continuous assign is being parsed.
    in_cont_assign: bool,
    /// Armed by the two assignment forms whose target may take a run-time element
    /// index of a composed member, taken by the next `parse_lvalue`.
    lval_site: bool,
    /// How many generate blocks the cursor is inside.
    gen_depth: u32,
    /// The scalar struct variables declared at the top of the module-like and its ANSI
    /// struct ports. Cleared at every container start.
    module_struct_vars: std::collections::HashMap<String, StructVarKind>,
    /// The previous ANSI port took its type from a `ComposedAlias`, for a bare
    /// continuation.
    ansi_prev_alias: bool,
    /// The `lo` of every `Stmt::If` that `parse_if` parsed as the statement right
    /// after an `else` whose next written token is `if`. `parse_unique_priority`
    /// follows an `else if` series only through these. An immediate `assert` /
    /// `assume` after `else` is a `Stmt::If` too (`parse_assert`) and ends the
    /// series; so does a qualified `unique` / `priority` / `unique0` / `priority0 if`,
    /// which IEEE 1800-2017 Syntax 12-2 makes the series' final `else` statement (it
    /// arms itself by its own qualifier).
    else_if_at: std::collections::BTreeSet<u32>,
}

/// One enclosing-loop entry for `break`/`continue` desugar. The labels name the
/// synthetic blocks the loop is wrapped in (`$break$<lo>` around the whole loop,
/// `$continue$<lo>` around its body); `*_used` records whether that wrap is needed.
struct LoopLabels {
    break_label: String,
    continue_label: String,
    break_used: bool,
    continue_used: bool,
}

impl<'t, 's> Parser<'t, 's> {
    pub fn new(toks: &'t [Spanned], src: &'s str) -> Self {
        Self {
            toks,
            src,
            pos: 0,
            src_end: src.len() as u32,
            errors: Vec::new(),
            warnings: Vec::new(),
            error_limit: 50,
            expr_depth: 0,
            stmt_depth: 0,
            node_count: 0,
            node_budget_blown: false,
            inside_kw_at: Vec::new(),
            type_infos: std::collections::HashMap::new(),
            decl_sites: std::collections::HashMap::new(),
            in_body_typedef: false,
            type_names: std::collections::HashMap::new(),
            type_params: std::collections::HashMap::new(),
            cu_type_params: std::collections::HashMap::new(),
            pkg_type_param_names: std::collections::BTreeSet::new(),
            shape_carriers: std::collections::HashSet::new(),
            shape_uncarried: std::collections::HashMap::new(),
            shape_alias: std::collections::HashMap::new(),
            overridable_params: std::collections::HashSet::new(),
            var_unpacked_struct: std::collections::HashMap::new(),
            record_array_vars: std::collections::HashMap::new(),
            record_soa_vars: std::collections::HashMap::new(),
            var_struct: std::collections::HashMap::new(),
            struct_scalar_vars: std::collections::HashSet::new(),
            struct_1d_array_vars: std::collections::HashSet::new(),
            struct_packed_array_vars: std::collections::HashSet::new(),
            ansi_prev_struct: None,
            packed_md_params: std::collections::HashMap::new(),
            packed_md_scoped: std::collections::HashMap::new(),
            md_ret_var: None,
            anon_member_types: 0,
            anon_member_depth: 0,
            type_reg_last: 0,
            decl_types: std::collections::HashMap::new(),
            typed_pattern_lowering: false,
            const_locals: std::collections::HashMap::new(),
            const_over_type: std::collections::HashMap::new(),
            scope_consts: None,
            scope_reg_floor: 0,
            pkg_const_scoped: std::collections::HashMap::new(),
            has_param_header: false,
            member_pattern_ty: None,
            pending_mono_specs: Vec::new(),
            class_decl_names: None,
            class_records: std::collections::HashMap::new(),
            var_class: std::collections::HashMap::new(),
            block_handle_shadows: Vec::new(),
            cur_container: None,
            container_seq: 0,
            pending_binds: Vec::new(),
            pending_module_items: Vec::new(),
            cu_items: Vec::new(),
            pkg_exports: std::collections::BTreeMap::new(),
            cu_type_names: std::collections::BTreeSet::new(),
            loop_labels: Vec::new(),
            var_enum: std::collections::HashMap::new(),
            pkg_bindings: std::collections::HashMap::new(),
            wildcard_bound: std::collections::HashSet::new(),
            local_decl_names: std::collections::HashSet::new(),
            scope_type_names: std::collections::HashSet::new(),
            ansi_prev_pattern_ty: None,
            pattern_used: std::collections::HashMap::new(),
            pattern_rebound: std::collections::HashSet::new(),
            in_package: false,
            in_program: false,
            pending_enum_name_fns: std::collections::BTreeMap::new(),
            first_if_arm_only: false,
            composed_ok: false,
            pending_member_array: None,
            member_arrays_out: Vec::new(),
            member_forms_out: Vec::new(),
            composed_aliases: std::collections::HashMap::new(),
            idx_scope: Vec::new(),
            in_always_comb: false,
            in_cont_assign: false,
            lval_site: false,
            gen_depth: 0,
            module_struct_vars: std::collections::HashMap::new(),
            ansi_prev_alias: false,
            else_if_at: std::collections::BTreeSet::new(),
        }
    }

    // -- span helpers --
    #[inline]
    fn sp(r: &std::ops::Range<usize>) -> Span {
        Span::new(r.start as u32, r.end as u32)
    }
    #[inline]
    fn cur_span(&self) -> Span {
        self.toks
            .get(self.pos)
            .map(|t| Self::sp(&t.span))
            .unwrap_or(Span::new(self.src_end, self.src_end))
    }
    /// Span of the just-consumed token. VALID ONLY after ≥1 bump (verdict M3-soundness):
    /// at `pos==0` it falls back to `cur_span()` (a safe degenerate), never an
    /// inverted span. Every call site (`start.to(prev_span())`) has bumped first.
    #[inline]
    fn prev_span(&self) -> Span {
        if self.pos == 0 {
            return self.cur_span();
        }
        self.toks
            .get(self.pos - 1)
            .map(|t| Self::sp(&t.span))
            .unwrap_or(Span::new(self.src_end, self.src_end))
    }
    /// Source spelling of the token at `pos` (re-slice — tokens carry no value),
    /// `\` included on a simple escaped identifier (`\x ` reads `\x`). A reader that
    /// asks for an IDENTIFIER takes [`Self::cur_name`] instead.
    fn cur_text(&self) -> &'s str {
        self.text_at(0)
    }
    /// Source spelling of the token `n` past the cursor (0 = current), `\` included
    /// on a simple escaped identifier. Empty past EOF.
    ///
    /// Raw text is what was WRITTEN: a reader of a non-identifier terminal (a UDP table symbol,
    /// the `1step` of a clocking skew) must not take the escaped identifier `\x ` as the symbol
    /// `x` — IEEE 1800-2017 5.6.1 equates identifiers, not terminals. Of the two accessors only
    /// [`Self::name_at`] drops the `\` (so do the direct `&src[span]` reads of an identifier).
    fn text_at(&self, n: usize) -> &'s str {
        self.toks
            .get(self.pos + n)
            .map(|t| &self.src[t.span.start - usize::from(t.escaped)..t.span.end])
            .unwrap_or("")
    }
    /// The identifier the token at `pos` names (IEEE 1800-2017 5.6.1: `\cpu3 ` is
    /// `cpu3`) — the bytes [`Self::ident`] records. For an identifier reader only.
    fn cur_name(&self) -> &'s str {
        self.name_at(0)
    }
    /// The identifier the token `n` past the cursor names (`&src[span]`, 5.6.1).
    /// Empty past EOF. For an identifier reader only: a non-identifier terminal
    /// reads [`Self::text_at`].
    fn name_at(&self, n: usize) -> &'s str {
        self.toks
            .get(self.pos + n)
            .map(|t| &self.src[t.span.clone()])
            .unwrap_or("")
    }

    // -- cursor primitives --
    #[inline]
    fn peek(&self) -> Option<TokenKind> {
        self.toks.get(self.pos).map(|t| t.kind)
    }
    /// Lookahead `n` tokens past the cursor (0 = `peek`).
    #[inline]
    fn peek_at(&self, n: usize) -> Option<TokenKind> {
        self.toks.get(self.pos + n).map(|t| t.kind)
    }
    #[inline]
    fn at_eof(&self) -> bool {
        self.pos >= self.toks.len()
    }
    fn bump(&mut self) -> Option<&'t Spanned> {
        let t = self.toks.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn at_kw(&self, kw: Kw) -> bool {
        matches!(self.peek(), Some(TokenKind::Word(WordKind::Keyword(k))) if k == kw)
    }
    fn is_ident(&self) -> bool {
        matches!(
            self.peek(),
            Some(TokenKind::Word(WordKind::Ident)) | Some(TokenKind::EscapedIdent)
        )
    }
    /// True if the next token is a `Word(Ident)` naming exactly `name` ([`Self::cur_name`]),
    /// for a word the lexer's `Kw` table lacks (`throughout`, `option`). An escaped Table B.1
    /// word (`\throughout `) stays `EscapedIdent` and never matches; `\option ` does (5.6.1).
    fn at_ident_kw(&self, name: &str) -> bool {
        matches!(self.peek(), Some(TokenKind::Word(WordKind::Ident))) && self.cur_name() == name
    }
    /// Is the cursor on vita's non-standard qualifier `priority0`? The word is no keyword
    /// (IEEE 1800-2017 Table B.1), so it is the qualifier only right before `if` / `case` /
    /// `casez` / `casex`, where no statement may have an identifier; an escaped `\priority0 `
    /// is always the name.
    fn at_priority0_qualifier(&self) -> bool {
        matches!(
            self.peek_at(1),
            Some(TokenKind::Word(WordKind::Keyword(
                Kw::If | Kw::Case | Kw::Casez | Kw::Casex
            )))
        ) && matches!(self.peek(), Some(TokenKind::Word(WordKind::Ident)))
            && self.cur_text() == "priority0"
    }
    /// True if the next token is a lexer error sentinel (verdict: dedicated handling —
    /// the lexer already emitted the LexError, so we recover WITHOUT re-reporting).
    fn at_lex_error(&self) -> bool {
        matches!(self.peek(), Some(TokenKind::Error(_)))
    }
    fn eat(&mut self, k: TokenKind) -> bool {
        if self.peek() == Some(k) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn eat_kw(&mut self, kw: Kw) -> bool {
        if self.at_kw(kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    /// Consume a CONTEXTUAL keyword (an `Ident` token whose text is `name`, e.g. the
    /// SVA `until`/`implies`/`s_eventually` operators), returning whether it matched.
    fn eat_ident_kw(&mut self, name: &str) -> bool {
        if self.at_ident_kw(name) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    /// Consume `k` or record an error (does NOT advance — caller decides to sync).
    fn expect(&mut self, k: TokenKind, what: &'static str) -> bool {
        if self.peek() == Some(k) {
            self.pos += 1;
            true
        } else {
            self.error(what);
            false
        }
    }
    /// Record an error. Suppresses re-reporting on a lexer `Error` token (already
    /// diagnosed by the lexer) — we still record nothing for it, just let the caller
    /// recover. Capped at `error_limit`.
    fn error(&mut self, expected: &'static str) {
        if self.at_lex_error() {
            return;
        } // lexer already emitted a LexError here
        if self.errors.len() < self.error_limit {
            let at = self.cur_span();
            self.errors.push(ParseError {
                span: at,
                expected: expected.into(),
                found: self.peek(),
                found_span: at,
            });
        }
    }

    /// [`Self::error`] with a message built from the SOURCE — a package name, a
    /// rejected spelling. Kept separate so the common path stays allocation-free.
    pub(crate) fn error_owned(&mut self, expected: String) {
        if self.at_lex_error() {
            return;
        }
        if self.errors.len() < self.error_limit {
            let at = self.cur_span();
            self.errors.push(ParseError {
                span: at,
                expected: expected.into(),
                found: self.peek(),
                found_span: at,
            });
        }
    }

    /// Record a non-fatal [`ParseWarn`]. Deduplicated by span so one source site is
    /// reported once no matter how many times the parse revisits it.
    ///
    /// ⚠️ The dedup is UNREACHABLE today and measured so (`panic!` probe, 0 hits across
    /// the suite). It is kept because this parser DOES backtrack — `expr_primary`
    /// restores `self.pos` after a speculative `$bits(<type>)` read, and `functask`
    /// does the same for `const ref` — and today neither speculative path reaches
    /// `expr_postfix` before it gives up. The day one does, this latch is the only
    /// thing between a re-parse and the same source line reported twice.
    fn warn_select_base(&mut self, span: Span) {
        if self
            .warnings
            .iter()
            .any(|w| w.span == span && w.kind == ParseWarnKind::NonStandardSelectBase)
        {
            return;
        }
        self.warnings.push(ParseWarn {
            span,
            kind: ParseWarnKind::NonStandardSelectBase,
        });
    }

    /// Record a `unique` / `unique0` qualifier at `span` (the qualifier token) as
    /// [`ParseWarnKind::UniqueOverlapUnchecked`], unless one is recorded already.
    ///
    /// The latch keys on the KIND, not the span, so the first qualifier in token order
    /// wins. That makes this the single home of "once per parse": the frontend renders
    /// whatever it is given. Token order is expanded-buffer order (argv files in order,
    /// an `include`d file's text where it is included), so elaboration never moves it.
    fn record_unique_qualifier(&mut self, span: Span) {
        if self
            .warnings
            .iter()
            .any(|w| w.kind == ParseWarnKind::UniqueOverlapUnchecked)
        {
            return;
        }
        self.warnings.push(ParseWarn {
            span,
            kind: ParseWarnKind::UniqueOverlapUnchecked,
        });
    }

    /// Like [`Self::error`] but reports at an explicit `span` (e.g. a node parsed earlier).
    fn error_at(&mut self, span: Span, expected: &'static str) {
        if self.errors.len() < self.error_limit {
            self.errors.push(ParseError {
                span,
                expected: expected.into(),
                found: self.peek(),
                found_span: self.cur_span(),
            });
        }
    }

    // -- ident extraction --
    fn ident(&mut self) -> Option<Ident> {
        if self.is_ident() {
            let t = self.bump().unwrap();
            Some(Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: self.src[t.span.clone()].to_string(),
                span: Self::sp(&t.span),
            })
        } else {
            self.error("identifier");
            None
        }
    }
    /// Member name after a `.`: a normal identifier, OR one of the array-method
    /// names the lexer classifies as a keyword because it reuses an operator/
    /// qualifier spelling (`and`/`or`/`xor` reductions §7.12.3, `unique` locator
    /// §7.12.1), OR a qualifier keyword accepted defensively so a legacy member
    /// literally named `unique0` keeps parsing in dot position now that it is a
    /// keyword. Reading the source span keeps the segment name intact regardless of
    /// token kind.
    fn member_ident(&mut self) -> Option<Ident> {
        if self.is_ident()
            || self.at_kw(Kw::And)
            || self.at_kw(Kw::Or)
            || self.at_kw(Kw::Xor)
            || self.at_kw(Kw::Unique)
            || self.at_kw(Kw::Unique0)
        {
            let t = self.bump().unwrap();
            Some(Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: self.src[t.span.clone()].to_string(),
                span: Self::sp(&t.span),
            })
        } else {
            self.error("member name");
            None
        }
    }
    fn hier_path(&mut self) -> Option<HierPath> {
        let first = self.ident()?;
        let lo = first.span;
        let mut segs = vec![first];
        while self.peek() == Some(TokenKind::Dot) {
            self.bump();
            match self.member_ident() {
                Some(id) => segs.push(id),
                None => break,
            }
        }
        let hi = segs.last().unwrap().span;
        Some(HierPath {
            segments: segs,
            span: lo.to(hi),
        })
    }

    // ───────────────────────── recovery ─────────────────────────
    /// Panic-mode: skip to a sync anchor. Consumes a `;`; stops AT a top-level
    /// keyword. Note: block-terminator keywords (`end`/`endcase`/`endfunction`/…)
    /// are stop-anchors so PR2 statement recovery lands on the right boundary
    /// (verdict m4 pre-emptive). Always makes ≥0 progress; the body loop's
    /// forward-progress guard (parse_module) handles the no-progress case.
    fn synchronize(&mut self) {
        while let Some(k) = self.peek() {
            match k {
                TokenKind::Semi => {
                    self.bump();
                    return;
                }
                TokenKind::Word(WordKind::Keyword(
                    Kw::End
                    | Kw::Endmodule
                    | Kw::Endcase
                    | Kw::Endfunction
                    | Kw::Endtask
                    | Kw::Endgenerate
                    | Kw::Join
                    | Kw::Module
                    | Kw::Macromodule
                    | Kw::Assign
                    | Kw::Input
                    | Kw::Output
                    | Kw::Inout
                    | Kw::Wire
                    | Kw::Tri
                    | Kw::Wand
                    | Kw::Triand
                    | Kw::Wor
                    | Kw::Trior
                    | Kw::Tri0
                    | Kw::Tri1
                    | Kw::Supply0
                    | Kw::Supply1
                    | Kw::Trireg
                    | Kw::Uwire
                    | Kw::Reg
                    | Kw::Logic
                    | Kw::Integer
                    | Kw::Real
                    | Kw::Realtime
                    | Kw::Time
                    | Kw::Bit
                    | Kw::Byte
                    | Kw::Shortint
                    | Kw::Int
                    | Kw::Longint
                    | Kw::Parameter
                    | Kw::Localparam
                    | Kw::Initial
                    | Kw::Always
                    | Kw::AlwaysFf
                    | Kw::AlwaysComb
                    | Kw::AlwaysLatch
                    | Kw::Generate
                    | Kw::Genvar
                    | Kw::Defparam,
                )) => return,
                _ => {
                    self.bump();
                }
            }
        }
    }
}

// ─────────────────────── Pratt binding powers ───────────────────────
// Verified against hdl-reference/verilog/03-expressions-operators.md (14-level
// table, 1=highest). Higher bp = binds tighter. Left-assoc ⇒ rbp=lbp+1;
// right-assoc ⇒ rbp=lbp-1. Ternary handled specially in `expr` (NOT in infix_bp).

// ───────────── module / port / param / decl / contassign ─────────────

// ════════════════════════ PR3: generate / genvar ════════════════════════
//
// Parse-only: build the hdl-ast `GenerateConstruct`/`GenItem` tree; elaborate
// unrolls it. Mirrors the procedural for/if/case shapes (PR2) but produces
// `GenItem`s, not `Stmt`s. Every loop over a sub-item list carries a
// forward-progress guard (`pos == before → bump`) so malformed input can never
// spin, matching the rest of the parser's recovery discipline.

// ════════════════════════ PR2: statements + procedural blocks ════════════════════════

#[cfg(test)]
mod tests;
