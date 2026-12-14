//! The second producer of §5.2 Q-LEXWALK's C-DECLS and of §5.2 Q-SCOPEBIND's C-USES / C-KINDS: a
//! counting `serde::Serializer` run over a body's (or a root's) derive-generated `Serialize` impl.
//! It is not the record's descent: serde_derive's traversal is generated from the type definitions
//! and enters EVERY field, element and variant payload (no key is skipped), so a statement, a
//! declaration or an identifier under a field the record's descent does not enter is still met here.
//!
//! C-DECLS (`count_decls`): it counts STRUCTS named `NetVarDecl` / `DeclName` and the struct VARIANTS
//! `Stmt::Block` / `Stmt::Fork`, by the names serde hands it. Per declarator: its name (the `name`
//! field of the `Ident` that is `DeclName.name`), its `DeclName.span` (the key `span` at `DeclName`'s
//! own depth, not the `Ident`'s), and its carrier ; per carrier: its own `span` (serialized after its
//! `decls` / `stmts`, so chains are resolved when the traversal ends) and its parent carrier.
//!
//! C-USES / C-KINDS (`count_names`, §5.2 Q-SCOPEBIND B1-0): every struct `Ident` frame, with
//!   - its POSITION ROW by the HOLDER RULE: the (type, variant or `-`, field) of the nearest
//!     enclosing frame that is a field of a named type — a struct, a struct variant, a tuple variant
//!     or a newtype variant — passing over sequence and tuple frames, and over the frame of the holder
//!     type itself where that is a `HierPath` (the `Ident` is then one of its segments: the segment's
//!     index is the sequence's own element count, its count serde's length) ; a tuple or newtype
//!     variant's field is its index ;
//!   - its ROLE by R-DECL: the field `name` of a STRUCT frame, or the field `iter_var` -> DECL ; the
//!     field `label` of a struct-VARIANT frame -> LABEL ; any other -> USE ; a DECL / LABEL row's KIND
//!     key is (the frame's type, or type::variant, `.` the field) `@` the boundary class: walking the
//!     stack up from that frame to the first frame whose type is `Stmt` (-> `Stmt`), `Expr` (->
//!     `Expr`) or a root definition `FunctionDef` / `TaskDef` / `ProceduralBlock` (-> `ROOT`) ;
//!   - its CARRIER: the innermost carrier frame of the stack — `Stmt::Block`, `Stmt::Fork`,
//!     `Stmt::ConcurrentAssert` (Sva), the `Expr` whose kind is `ArrayMethodWith` (With, the
//!     expression's span) and a root `FunctionDef` / `TaskDef` (Body) — each carrier's chain key the
//!     (kind, lo, hi) of every carrier from the root down to it ; an `Ident` below the
//!     `ArrayMethodWithExpr` fields `recv` and `method` takes the With carrier's parent instead
//!     (IEEE 1800-2017 7.12: the iterator's scope is the `with` expression), as the record's walk.
//!
//! It also counts the `ArrayMethodWithExpr` frames whose `iter_var` serializes as none (the implicit
//! `item`, IEEE 1800-2017 §7.12). A frame keeps its serde form, its type and variant name and the
//! field key it is serializing (N2): no frame depth and no list of keys, holders or paths is held.

use super::*;
use serde::ser::{self, Serialize};

/// Count the declarators and carriers of `body`: (declarator name, `DeclName.span` lo, hi, the chain
/// key of its carrier) per declarator, and the chain key of every carrier ; a chain key is (fork,
/// lo, hi) per carrier, root first.
#[allow(clippy::type_complexity)] // two lists, one caller ; an alias would hide the `String` from H7's census
pub(crate) fn count_decls(body: &ast::Stmt) -> (Vec<(String, u32, u32, ChainKey)>, Vec<ChainKey>) {
    let mut c = Counter::default();
    body.serialize(&mut c).expect("the counter does not fail");
    let key = |mut ix: Option<usize>| -> ChainKey {
        let mut k = Vec::new();
        while let Some(i) = ix {
            let (fork, span, parent) = &c.carriers[i];
            let (lo, hi) = span.expect("a carrier's span is serialized");
            k.push((*fork, lo, hi));
            ix = *parent;
        }
        k.reverse();
        k
    };
    let rows = c
        .rows
        .iter()
        .map(|(name, span, carrier)| {
            let (lo, hi) = span.expect("a declarator's span is serialized");
            (name.clone(), lo, hi, key(*carrier))
        })
        .collect();
    let carriers = (0..c.carriers.len()).map(|i| key(Some(i))).collect();
    (rows, carriers)
}

/// A chain key: (fork, lo, hi) per carrier, root first.
type ChainKey = Vec<(bool, u32, u32)>;
/// A `Span` read as (lo, hi), once its `hi` is met.
type Lohi = Option<(u32, u32)>;

/// Count the struct `Ident`s of `root` (a `ProceduralBlock`, a `FunctionDef` / `TaskDef` or a bare
/// body `Stmt`): see the module doc. Returns (every struct `Ident` row — spelling, lo, hi, the carrier
/// chain as (form, lo, hi) root first, the position row by the HOLDER RULE, the segment (index,
/// count) —, the DECL / LABEL rows — the frame's type, its variant or "", its field, the boundary
/// class, spelling, lo, hi: the kind key is `type[::variant].field@class` (RULE KEY) —, the
/// count of `ArrayMethodWithExpr` frames whose `iter_var` serialized as none, and per `Stmt::Block`
/// / `Stmt::Fork` frame its ROUTE — the named frames from the nearest enclosing `Stmt` or root
/// frame down to it, `>`-joined, ending `>Stmt` — with its span ; the routes are read by HT-ROUTE).
#[allow(clippy::type_complexity)] // four lists, one caller ; an alias would hide the `String` from H7's census
pub(crate) fn count_names<T: ?Sized + Serialize>(
    root: &T,
) -> (
    Vec<(
        String,
        u32,
        u32,
        Vec<(&'static str, u32, u32)>,
        (&'static str, &'static str, String),
        Option<(u32, u32)>,
    )>,
    Vec<(
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        String,
        u32,
        u32,
    )>,
    usize,
    Vec<(String, u32, u32)>,
) {
    let mut c = Counter::default();
    root.serialize(&mut c).expect("the counter does not fail");
    let chain = |mut ix: Option<usize>| -> Vec<(&'static str, u32, u32)> {
        let mut k = Vec::new();
        while let Some(i) = ix {
            let (kind, span, parent) = &c.ucarriers[i];
            let (lo, hi) = span.expect("a carrier's span is serialized");
            k.push((kind.kind_word(), lo, hi));
            ix = *parent;
        }
        k.reverse();
        k
    };
    let mut uses = Vec::new();
    let mut kinds = Vec::new();
    for r in &c.idents {
        let (lo, hi) = r.span.expect("an Ident's span is serialized");
        uses.push((
            r.spelling.clone(),
            lo,
            hi,
            chain(r.carrier),
            r.pos.clone(),
            r.seg,
        ));
        if let Some((ty, variant, field, class)) = r.key {
            kinds.push((ty, variant, field, class, r.spelling.clone(), lo, hi));
        }
    }
    let routes = c
        .routes
        .iter()
        .map(|(route, carrier)| {
            let (lo, hi) = c.carriers[*carrier]
                .1
                .expect("a carrier's span is serialized");
            (route.clone(), lo, hi)
        })
        .collect();
    (uses, kinds, c.implicit_iters, routes)
}

/// The kind of a use-side carrier (the CARRIER RULE).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CarrierKind {
    Block,
    Fork,
    Sva,
    With,
    Body,
}

impl CarrierKind {
    fn kind_word(self) -> &'static str {
        match self {
            CarrierKind::Block => "Block",
            CarrierKind::Fork => "Fork",
            CarrierKind::Sva => "Sva",
            CarrierKind::With => "With",
            CarrierKind::Body => "Body",
        }
    }
}

/// The serde form of a frame (N2).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Form {
    #[default]
    Seq,
    Tuple,
    TupleStruct,
    Map,
    Struct,
    StructVariant,
    TupleVariant,
    NewtypeVariant,
}

/// One compound frame of the traversal: its form, the type (and variant) serde names, the field
/// being serialized, and the row / carrier it opened.
#[derive(Default)]
struct SerFrame {
    /// a struct's name or a struct variant's VARIANT name, "" for every other form (C-DECLS' reading)
    name: &'static str,
    form: Form,
    /// the type serde names: a struct's, or the enum of a variant ; "" for a sequence / tuple / map
    ty: &'static str,
    /// the variant of a struct / tuple / newtype variant frame
    variant: &'static str,
    key: &'static str,
    /// the element (sequence, tuple) or field (tuple variant) being serialized
    idx: u32,
    /// a sequence's length, serde's
    len: Option<usize>,
    carrier: Option<usize>,
    row: Option<usize>,
    /// the use-side carrier this frame opens
    ucarrier: Option<usize>,
    /// the innermost use-side carrier in force at this frame, set at the push: its own `ucarrier`,
    /// else the parent frame's `uin` (no frame's `ucarrier` or `uin` changes once pushed)
    uin: Option<usize>,
    /// the use-side carrier whose span is this frame's `span` field (a With carrier's `Expr`)
    span_of: Option<usize>,
    /// the ident row this `Ident` frame opened
    ident: Option<usize>,
}

impl SerFrame {
    fn named(&self) -> bool {
        matches!(
            self.form,
            Form::Struct | Form::StructVariant | Form::TupleVariant | Form::NewtypeVariant
        )
    }
    /// the field this frame is serializing, as T2 prints it
    fn field(&self) -> String {
        match self.form {
            Form::Struct | Form::StructVariant => self.key.to_string(),
            Form::TupleVariant | Form::NewtypeVariant => self.idx.to_string(),
            Form::Seq | Form::Tuple | Form::TupleStruct | Form::Map => String::new(),
        }
    }
}

/// An `Ident` row being read.
struct IdentAcc {
    spelling: String,
    span: Lohi,
    carrier: Option<usize>,
    pos: (&'static str, &'static str, String),
    seg: Option<(u32, u32)>,
    /// (type, variant or "", field, boundary class) of a DECL / LABEL frame
    key: Option<(&'static str, &'static str, &'static str, &'static str)>,
}

#[derive(Default)]
struct Counter {
    frames: Vec<SerFrame>,
    /// (fork, own span, parent carrier)
    carriers: Vec<(bool, Lohi, Option<usize>)>,
    /// (name, `DeclName.span`, carrier)
    rows: Vec<(String, Lohi, Option<usize>)>,
    /// the `lo` of a `Span` being read, until its `hi`
    lo: Option<u32>,
    /// (kind, own span, parent) of every use-side carrier
    ucarriers: Vec<(CarrierKind, Lohi, Option<usize>)>,
    idents: Vec<IdentAcc>,
    implicit_iters: usize,
    /// (route, shipped carrier) per `Stmt::Block` / `Stmt::Fork` frame
    routes: Vec<(String, usize)>,
}

#[derive(Debug)]
struct CountErr;
impl std::fmt::Display for CountErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("count error")
    }
}
impl std::error::Error for CountErr {}
impl ser::Error for CountErr {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        CountErr
    }
}

impl Counter {
    fn innermost_carrier(&self) -> Option<usize> {
        self.frames.iter().rev().find_map(|f| f.carrier)
    }
    /// The top frame's carried `uin`: O(1), the value a scan of the stack for the nearest
    /// `ucarrier` would find.
    fn innermost_ucarrier(&self) -> Option<usize> {
        self.frames.last().and_then(|f| f.uin)
    }
    /// The use-side carrier of a frame or ident opening now: under an `ArrayMethodWithExpr`'s
    /// `recv` or `method` field, the With carrier's parent (IEEE 1800-2017 7.12: the scope of the
    /// iterator argument is the `with` expression, not the receiver or the method name) ; else
    /// `innermost_ucarrier`.
    fn ucarrier_here(&self) -> Option<usize> {
        match self.frames.last() {
            Some(t)
                if t.form == Form::Struct
                    && t.ty == "ArrayMethodWithExpr"
                    && (t.key == "recv" || t.key == "method") =>
            {
                t.uin.and_then(|c| self.ucarriers[c].2)
            }
            _ => self.innermost_ucarrier(),
        }
    }
    /// The frame below the top, skipping sequence / option / tuple frames (named "").
    fn named_below(&self, depth: usize) -> Option<&SerFrame> {
        self.frames
            .iter()
            .rev()
            .filter(|f| !f.name.is_empty())
            .nth(depth)
    }
    fn push_ucarrier(&mut self, kind: CarrierKind) -> usize {
        let parent = self.innermost_ucarrier();
        self.ucarriers.push((kind, None, parent));
        self.ucarriers.len() - 1
    }
    fn open(&mut self, form: Form, ty: &'static str, variant: &'static str, len: Option<usize>) {
        let name = match form {
            Form::Struct => ty,
            Form::StructVariant => variant,
            Form::Seq
            | Form::Tuple
            | Form::TupleStruct
            | Form::Map
            | Form::TupleVariant
            | Form::NewtypeVariant => "",
        };
        let fork = match (form, ty, variant) {
            (Form::StructVariant, "Stmt", "Block") => Some(false),
            (Form::StructVariant, "Stmt", "Fork") => Some(true),
            _ => None,
        };
        let ukind = match (form, ty, variant) {
            (Form::StructVariant, "Stmt", "Block") => Some(CarrierKind::Block),
            (Form::StructVariant, "Stmt", "Fork") => Some(CarrierKind::Fork),
            (Form::StructVariant, "Stmt", "ConcurrentAssert") => Some(CarrierKind::Sva),
            (Form::NewtypeVariant, "ExprKind", "ArrayMethodWith") => Some(CarrierKind::With),
            (Form::Struct, "FunctionDef" | "TaskDef", _) if self.frames.is_empty() => {
                Some(CarrierKind::Body)
            }
            _ => None,
        };
        let mut f = SerFrame {
            name,
            form,
            ty,
            variant,
            len,
            ..SerFrame::default()
        };
        if let Some(fork) = fork {
            let parent = self.innermost_carrier();
            self.carriers.push((fork, None, parent));
            f.carrier = Some(self.carriers.len() - 1);
            let route = self.route();
            self.routes.push((route, self.carriers.len() - 1));
        }
        if let Some(kind) = ukind {
            let c = self.push_ucarrier(kind);
            f.ucarrier = Some(c);
            if kind == CarrierKind::With {
                // the carrier's span is the span of the `Expr` whose `kind` this is
                if let Some(e) = self
                    .frames
                    .iter_mut()
                    .rev()
                    .find(|f| f.form == Form::Struct && f.ty == "Expr")
                {
                    e.span_of = Some(c);
                }
            } else {
                f.span_of = Some(c);
            }
        }
        if name == "DeclName"
            && self
                .frames
                .iter()
                .rev()
                .find(|f| !f.name.is_empty())
                .is_some_and(|f| f.name == "NetVarDecl")
        {
            let carrier = self.innermost_carrier();
            self.rows.push((String::new(), None, carrier));
            f.row = Some(self.rows.len() - 1);
        }
        if form == Form::Struct && ty == "Ident" {
            f.ident = Some(self.open_ident());
        }
        f.uin = f.ucarrier.or_else(|| self.ucarrier_here());
        self.frames.push(f);
    }
    /// The route to a `Stmt` frame about to open: the named frames from the nearest enclosing `Stmt`
    /// or root frame down, each `type[::variant].field`, `>`-joined, then `>Stmt`.
    fn route(&self) -> String {
        let mut hops: Vec<&SerFrame> = Vec::new();
        for g in self.frames.iter().rev() {
            if !g.named() {
                continue;
            }
            hops.push(g);
            if matches!(g.ty, "Stmt" | "FunctionDef" | "TaskDef" | "ProceduralBlock") {
                break;
            }
        }
        let mut r = String::new();
        for g in hops.iter().rev() {
            r.push_str(g.ty);
            if g.form == Form::StructVariant {
                r.push_str("::");
                r.push_str(g.variant);
            }
            r.push('.');
            r.push_str(&g.field());
            r.push('>');
        }
        r.push_str("Stmt");
        r
    }
    /// An `Ident` frame opens (the frame itself not yet pushed): its row, by the HOLDER RULE, R-DECL
    /// and RULE KEY over the stack as it stands.
    fn open_ident(&mut self) -> usize {
        // R-DECL: the nearest frame that is not a sequence / tuple / map
        let direct = self.frames.iter().rposition(|f| f.named());
        let decl_frame = direct.filter(|&i| {
            let f = &self.frames[i];
            matches!(
                (f.form, f.key),
                (Form::Struct, "name" | "iter_var") | (Form::StructVariant, "label")
            )
        });
        let key = decl_frame.map(|fi| {
            let f = &self.frames[fi];
            let variant = if f.form == Form::StructVariant {
                f.variant
            } else {
                ""
            };
            // the boundary class: from the key's frame up to the first boundary-typed frame
            let class = self.frames[..=fi]
                .iter()
                .rev()
                .find_map(|g| match g.ty {
                    "Stmt" => Some("Stmt"),
                    "Expr" => Some("Expr"),
                    "FunctionDef" | "TaskDef" | "ProceduralBlock" => Some("ROOT"),
                    _ => None,
                })
                .unwrap_or("?");
            (f.ty, variant, f.key, class)
        });
        // the HOLDER RULE
        let mut seg = None;
        let mut pos = ("?", "?", String::new());
        let mut seen_named = false;
        let mut last_seq: Option<&SerFrame> = None;
        for g in self.frames.iter().rev() {
            if !g.named() {
                if last_seq.is_none() && g.form == Form::Seq {
                    last_seq = Some(g);
                }
                continue;
            }
            if !seen_named && g.form == Form::Struct && g.ty == "HierPath" {
                seen_named = true;
                if let Some(s) = last_seq {
                    let len = u32::try_from(s.len.unwrap_or(0)).expect("a path fits u32");
                    seg = Some((s.idx, len));
                }
                continue;
            }
            let variant = match g.form {
                Form::Struct => "-",
                Form::StructVariant | Form::TupleVariant | Form::NewtypeVariant => g.variant,
                Form::Seq | Form::Tuple | Form::TupleStruct | Form::Map => "?",
            };
            pos = (g.ty, variant, g.field());
            break;
        }
        let carrier = self.ucarrier_here();
        self.idents.push(IdentAcc {
            spelling: String::new(),
            span: None,
            carrier,
            pos,
            seg,
            key,
        });
        self.idents.len() - 1
    }
    fn field(&mut self, key: &'static str, v: &(impl Serialize + ?Sized)) -> Result<(), CountErr> {
        if let Some(top) = self.frames.last_mut() {
            top.key = key;
        }
        v.serialize(&mut *self)
    }
    /// One element (sequence, tuple) or positional field (tuple variant) at the top frame's index.
    fn element(&mut self, v: &(impl Serialize + ?Sized)) -> Result<(), CountErr> {
        v.serialize(&mut *self)?;
        if let Some(top) = self.frames.last_mut() {
            top.idx += 1;
        }
        Ok(())
    }
    fn str_leaf(&mut self, v: &str) {
        // the `name` of an `Ident` (C-USES) ; of the `Ident` that is a `DeclName`'s `name` (C-DECLS)
        if let Some(top) = self.frames.last() {
            if top.form == Form::Struct && top.ty == "Ident" && top.key == "name" {
                if let Some(i) = top.ident {
                    self.idents[i].spelling = v.to_string();
                }
            }
        }
        let (Some(top), Some(below)) = (self.named_below(0), self.named_below(1)) else {
            return;
        };
        if top.name == "Ident"
            && top.key == "name"
            && below.name == "DeclName"
            && below.key == "name"
        {
            if let Some(r) = below.row {
                self.rows[r].0 = v.to_string();
            }
        }
    }
    fn u32_leaf(&mut self, v: u32) {
        // the `lo` / `hi` of a `Span` that is the `span` field of a `DeclName`, a carrier or an `Ident`
        let (Some(top), Some(below)) = (self.named_below(0), self.named_below(1)) else {
            return;
        };
        if top.name != "Span" || below.key != "span" {
            return;
        }
        let (row, carrier, ident, ucarrier) =
            (below.row, below.carrier, below.ident, below.span_of);
        let owner_is_decl = below.name == "DeclName";
        match top.key {
            "lo" => self.lo = Some(v),
            "hi" => {
                let lo = self.lo.take().expect("a Span's lo before its hi");
                if owner_is_decl {
                    if let Some(r) = row {
                        self.rows[r].1 = Some((lo, v));
                    }
                } else if let Some(c) = carrier {
                    self.carriers[c].1 = Some((lo, v));
                }
                if let Some(i) = ident {
                    self.idents[i].span = Some((lo, v));
                }
                if let Some(c) = ucarrier {
                    self.ucarriers[c].1 = Some((lo, v));
                }
            }
            _ => {}
        }
    }
    fn none_leaf(&mut self) {
        if let Some(top) = self.frames.last() {
            if top.form == Form::Struct && top.ty == "ArrayMethodWithExpr" && top.key == "iter_var"
            {
                self.implicit_iters += 1;
            }
        }
    }
}

impl ser::Serializer for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, _: bool) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i8(self, _: i8) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i16(self, _: i16) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i32(self, _: i32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i64(self, _: i64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i128(self, _: i128) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u8(self, _: u8) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u16(self, _: u16) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u32(self, v: u32) -> Result<(), CountErr> {
        self.u32_leaf(v);
        Ok(())
    }
    fn serialize_u64(self, _: u64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u128(self, _: u128) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_f32(self, _: f32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_f64(self, _: f64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_char(self, _: char) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_str(self, v: &str) -> Result<(), CountErr> {
        self.str_leaf(v);
        Ok(())
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_none(self) -> Result<(), CountErr> {
        self.none_leaf();
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
    ) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        self.open(Form::NewtypeVariant, name, variant, None);
        v.serialize(&mut *self)?;
        self.frames.pop();
        Ok(())
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self, CountErr> {
        self.open(Form::Seq, "", "", len);
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, CountErr> {
        self.open(Form::Tuple, "", "", None);
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, CountErr> {
        self.open(Form::TupleStruct, "", "", None);
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, CountErr> {
        self.open(Form::TupleVariant, name, variant, None);
        Ok(self)
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, CountErr> {
        self.open(Form::Map, "", "", None);
        Ok(self)
    }
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, CountErr> {
        self.open(Form::Struct, name, "", None);
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, CountErr> {
        self.open(Form::StructVariant, name, variant, None);
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        self.element(v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeTuple for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        self.element(v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeTupleStruct for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        self.element(v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeTupleVariant for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        self.element(v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeMap for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), CountErr> {
        k.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeStruct for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        self.field(key, v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeStructVariant for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        self.field(key, v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
