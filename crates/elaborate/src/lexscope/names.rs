//! Q-NAMERES S5.4: the syntactic binder of simple names, a record of a debug build (name_dual.rs `keep_name_binds`
//! asks for it there and nothing else does: nameres_home.rs N10). One binding ([`NameBind`]) per numbered occurrence of
//! the unit, decided from the AST alone (no elaborated scope, no value and no type evaluated): a declarator binds to
//! itself, and a simple-name use to the innermost declaration of its spelling (IEEE 1800-2017 23.9) over a scope tree
//! this file builds:
//! - a definition's scope (module, interface, package) with its header's parameters and ports ;
//! - each branch of a generate `if` / `case`, each loop's body and each block (27.4, 27.5) ; a branch that is one conditional
//!   construct with no begin-end is no scope of its own ; every branch's block name is a name of the scope around the
//!   construct ; inside a loop the genvar's name is the loop's own (27.4: the localparam each block instance holds) ;
//! - a process's and a routine's body through the B1a record ([`BodyDecls::bind_rows`]): its blocks' declarations and
//!   formals first, then the scope the body is DECLARED in ; inside a function its own name is the variable it
//!   returns (13.4.1: [`NameBind::Implicit`] of the function's declarator) ; a process's labelled block in no other
//!   block's scope is a name of the scope around the process (3.13, 9.3.4) ;
//! - genvars, and the implicit nets of 6.10, each in the scope its first net position stands in (a generate block's too:
//!   elaborate's `declare_implicit_nets` makes the definition's only) when nothing in front of that place declares the
//!   name ; a port's own net or variable declaration stands for both, from the port's place on (23.2.2.1) ;
//! - an import (26.3) ends the chain from where it stands: a name its scope does not declare may be the package's, so it is
//!   S9's, whatever a scope further out declares and whether or not the occurrence stands where a net could be implied. In
//!   front of itself it supplies nothing (3.12.1 for the unit's) ;
//! - a declaration written behind the use is not meant when a scope further out has the name (26.3: the names "defined at
//!   the point of the reference") ; the walks may still take it, which is the dual's to say. When none has, it is a
//!   forward reference and binds. A nested scope, a labelled block's or a routine's name, is seen in the whole of its
//!   scope (26.3 a) ; an instance is not one (23.7) ;
//! - text the parser copied into a scope from in front of it (a compilation unit's item into a module, 3.12.1 ; a type's
//!   range into a declaration) stands before the scope: a name in it is never one that scope declares. What nothing
//!   further out declares is S9's then.
//!
//! Every other position is deferred to the design 1 slice that binds it: routine names S6, SVA, `let` and
//! clocking S7, classes S8, packages, imports, definitions, named formals, type names, covergroups, modports and a
//! `bind`'s actuals (23.11: the target's names) S9, hierarchical names S10. `Unruled` is a region this walk does not
//! rule (a body with an escaped spelling, a block label's spelling, a `with` clause outside a body) ; `Outside` is a name
//! nothing in the unit declares, or a position that names no object. No occurrence is left with no row
//! ([`NameBind::Unset`]): the name dual counts one that is.
//!
//! What leaves this module is opaque: an occurrence as a [`UseKey`], a declaration as the frame record's [`DeclTag`]. No
//! occurrence number, span or spelling does ; the name dual asks where two stand to each other.
//!
//! Positions are compared as byte offsets with no number of the compilation unit (`UseBinds::use_within`, `use_before`
//! and `scope_around`, `Named::seen_at`, `NameBinder::look`, `body_order` and `unit_names_of`), so a comparison means
//! something inside one compilation unit only: the offsets of the units of a library compose (`elaborate_located_units`)
//! overlap.

use super::body::{BodyBind, BodyDecls, DeclBind, Unruled, UseBind};
use super::decl::DeclTag;
use super::Shown;
use hdl_ast as ast;
use hdl_ast::walk::{IdentPos, NameKind, NameLeaf};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

/// Why an occurrence binds to no declaration here: the design 1 slice that binds it (S6-S10), a region neither B1a nor this
/// walk rules (`Unruled`), or nothing to bind to (`Outside`).
#[derive(Clone, Copy, Debug)]
pub(crate) enum DeferTo {
    S6,
    S7,
    S8,
    S9,
    S10,
    Unruled,
    Outside,
}

/// One occurrence's binding.
#[derive(Clone, Copy)]
enum NameBind {
    /// No row (the binder never visited the occurrence): the dual's UNBOUND.
    Unset,
    /// The declaration whose declarator is this occurrence.
    Decl(ast::UseId),
    /// The declaration with no declarator this occurrence implies: an implicit net (6.10), or the variable a function
    /// returns (13.4.1: the occurrence is the function's name).
    Implicit(ast::UseId),
    Deferred(DeferTo),
}

/// An occurrence as the name dual holds it ([`UseBinds::show_use`]: its display form).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct UseKey(pub(super) ast::UseId);

/// A declaration's kind, as coarse as the name dual's test needs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DKind {
    Param,
    Genvar,
    EnumLabel,
    ConstVar,
    Var,
    Port,
    Instance,
    Typedef,
    Routine,
    Label,
    /// An implicit net (6.10).
    Implicit,
    /// The variable a function returns (13.4.1).
    RetVar,
    Other,
    /// No declaration of the unit is recorded there.
    Absent,
}

/// What a declarator's own syntax says of its type (no name in it is looked up).
#[derive(Clone, Copy, Debug)]
pub(crate) enum DType {
    Integral,
    /// A parameter whose range is written with two decimal literals and holds more than 64 bits.
    Wide,
    /// A parameter whose range is written with another bound (no bound is evaluated here): its width is not known.
    Sized,
    Real,
    Text,
    /// A parameter written with no type and no range (a sign at most): its value gives it one (6.20.2).
    Untyped,
    /// The parser's record holds no kind (a type parameter's name, an enum- or struct-typed parameter), or the
    /// declaration is no integral, real or string object (a handle, an event).
    Unknown,
}

/// One declaration's record.
#[derive(Clone)]
pub(crate) struct DeclInfo {
    kind: DKind,
    ty: DType,
    dims: bool,
    /// The span of the scope that declares it.
    at: (u32, u32),
    /// Where it begins to stand: its first text (a port declared twice, 23.2.2.1 ; an implied net, 6.10).
    from: u32,
}

#[allow(dead_code)] // read by the debug record only (name_dual.rs)
impl DeclInfo {
    pub(crate) fn decl_kind(&self) -> DKind {
        self.kind
    }
    pub(crate) fn decl_type(&self) -> DType {
        self.ty
    }
    /// Unpacked dimensions are written.
    pub(crate) fn has_dims(&self) -> bool {
        self.dims
    }
}

/// The binder's map.
#[derive(Default)]
pub(crate) struct UseBinds {
    b: Vec<NameBind>,
    /// Each occurrence's source span (`(0, 0)`: no row).
    at: Vec<(u32, u32)>,
    /// A declarator's record, by its occurrence.
    decls: BTreeMap<u32, DeclInfo>,
    /// The record of a declaration with no declarator, by the occurrence that implies it.
    implied: BTreeMap<u32, DeclInfo>,
    /// The occurrences at a value position (a path head or a bare name read or written as an object).
    value: BTreeSet<ast::UseId>,
    /// The declarations a map may answer for by their text: a routine's formal, a function's own local, an iterator of a
    /// `with`.
    mapped: BTreeSet<u32>,
    /// The packages' spans: a routine's body there reads their items through a window, by their text.
    windows: BTreeSet<(u32, u32)>,
}

impl UseBinds {
    fn bind_of(&self, id: ast::UseId) -> NameBind {
        // a sentinel is past every map
        self.b
            .get(id.0 as usize)
            .copied()
            .unwrap_or(NameBind::Unset)
    }
    /// The source span of occurrence `id` (`(0, 0)`: no row).
    fn at_of(&self, id: ast::UseId) -> (u32, u32) {
        self.at.get(id.0 as usize).copied().unwrap_or((0, 0))
    }
    fn info_of(&self, d: DeclTag) -> Option<&DeclInfo> {
        let (id, implied) = d.tag_source()?;
        if implied {
            self.implied.get(&id.0)
        } else {
            self.decls.get(&id.0)
        }
    }
    /// The declaration occurrence `u` means (`None`: it binds to none here).
    pub(crate) fn use_decl(&self, u: UseKey) -> Option<DeclTag> {
        match self.bind_of(u.0) {
            NameBind::Decl(d) => Some(DeclTag::of_use(d, false)),
            NameBind::Implicit(d) => Some(DeclTag::of_use(d, true)),
            NameBind::Unset | NameBind::Deferred(_) => None,
        }
    }
    /// Why occurrence `u` binds to none here (`None`: it binds to one, or the map has no row for it).
    pub(crate) fn use_defer(&self, u: UseKey) -> Option<DeferTo> {
        match self.bind_of(u.0) {
            NameBind::Deferred(to) => Some(to),
            NameBind::Unset | NameBind::Decl(_) | NameBind::Implicit(_) => None,
        }
    }
    /// Occurrence `u` as a row of the record shows it: its source span, or its number when the map has no row for it.
    pub(crate) fn show_use(&self, u: UseKey) -> Shown {
        Shown(match self.bind_of(u.0) {
            NameBind::Unset => format!("#{}", u.0 .0),
            NameBind::Decl(_) | NameBind::Implicit(_) | NameBind::Deferred(_) => {
                let (lo, hi) = self.at_of(u.0);
                format!("{lo}..{hi}")
            }
        })
    }
    /// The occurrences at a value position.
    pub(crate) fn value_uses(&self) -> Vec<UseKey> {
        self.value.iter().copied().map(UseKey).collect()
    }
    /// The record of declaration `d` ([`DKind::Absent`]: the unit writes none such).
    pub(crate) fn decl_info(&self, d: DeclTag) -> DeclInfo {
        self.info_of(d).cloned().unwrap_or(DeclInfo {
            kind: DKind::Absent,
            ty: DType::Unknown,
            dims: false,
            at: (0, 0),
            from: 0,
        })
    }
    /// Whether the unit writes declaration `d`: a declarator of it, or an occurrence that implies it.
    pub(crate) fn decl_known(&self, d: DeclTag) -> bool {
        self.info_of(d).is_some()
    }
    /// Whether `d` names a numbered occurrence of which the map has no declaration.
    pub(crate) fn decl_lacks(&self, d: DeclTag) -> bool {
        d.tag_source().is_some_and(|(id, _)| id.is_numbered()) && !self.decl_known(d)
    }
    /// Whether the maps of an inlined body or of a `with` may answer for declaration `d`. A task's own locals and whatever
    /// stands around a routine are in none: a map that answers there took another declaration of that spelling.
    pub(crate) fn map_holds(&self, d: DeclTag) -> bool {
        match d.tag_source() {
            Some((id, false)) => self.mapped.contains(&id.0),
            Some((_, true)) => matches!(self.decl_info(d).kind, DKind::RetVar),
            None => false,
        }
    }
    /// Whether the window of a package's routines may answer for declaration `d`: an item of the package.
    pub(crate) fn window_holds(&self, d: DeclTag) -> bool {
        self.info_of(d)
            .is_some_and(|i| self.windows.contains(&i.at))
    }
    /// Whether occurrence `u` stands inside the scope that declares `d`.
    pub(crate) fn use_within(&self, u: UseKey, d: DeclTag) -> bool {
        let at = self.at_of(u.0);
        self.info_of(d)
            .is_some_and(|i| i.at.0 <= at.0 && at.1 <= i.at.1)
    }
    /// Whether occurrence `u` stands in front of the first text that declares, or implies, `d`.
    pub(crate) fn use_before(&self, u: UseKey, d: DeclTag) -> bool {
        self.info_of(d).is_some_and(|i| self.at_of(u.0).0 < i.from)
    }
    /// Whether the scope that declares `d` is another one, around the scope that declares `e`.
    pub(crate) fn scope_around(&self, d: DeclTag, e: DeclTag) -> bool {
        match (self.info_of(d), self.info_of(e)) {
            (Some(o), Some(i)) => o.at.0 <= i.at.0 && i.at.1 <= o.at.1 && o.at != i.at,
            (None, _) | (_, None) => false,
        }
    }
}

/// A declarator's shape: its type as written, and whether unpacked dimensions are.
type Shape = (DType, bool);

/// The shape of a name that is no object (an instance, a label, a type).
const NO_SHAPE: Shape = (DType::Unknown, false);

/// A genvar's shape (27.4: an integer).
const GENVAR: Shape = (DType::Integral, false);

/// A net or variable kind's type class.
fn net_ty(k: ast::NetVarKind) -> DType {
    use ast::NetVarKind as K;
    match k {
        K::Real | K::Realtime => DType::Real,
        K::String => DType::Text,
        K::Event | K::ClassHandle | K::VirtualIface => DType::Unknown,
        K::Wire
        | K::Tri
        | K::Wand
        | K::Triand
        | K::Wor
        | K::Trior
        | K::Tri0
        | K::Tri1
        | K::Supply0
        | K::Supply1
        | K::Trireg
        | K::Uwire
        | K::Reg
        | K::Logic
        | K::Integer
        | K::Time
        | K::Bit
        | K::Byte
        | K::Shortint
        | K::Int
        | K::Longint => DType::Integral,
    }
}

/// A declaration's type class ; `shape_param`: its type is a type parameter's (each instance folds it).
fn decl_ty(ty: &ast::DataType, shape_param: bool) -> DType {
    match ty.kind() {
        _ if shape_param => DType::Unknown,
        ast::TypeKind::Implicit => DType::Integral,
        ast::TypeKind::Kind(k) => net_ty(k),
        ast::TypeKind::NotRecorded => DType::Unknown,
    }
}

/// A declarator's shape: type `ty` with unpacked dimensions `dims` ; a dynamic array, a queue or an associative array is
/// a handle's object.
fn shape_of(ty: DType, dims: &[ast::Dim]) -> Shape {
    let handle = dims.iter().any(|d| match d {
        ast::Dim::Dyn | ast::Dim::Queue(_) | ast::Dim::Assoc(_) => true,
        ast::Dim::Range(_) | ast::Dim::Size(_) => false,
    });
    (if handle { DType::Unknown } else { ty }, !dims.is_empty())
}

/// A parameter's type class.
fn param_ty(p: &ast::ParamDecl) -> DType {
    match p.ty {
        ast::ParamType::Real | ast::ParamType::Realtime => DType::Real,
        ast::ParamType::Integer | ast::ParamType::Time => DType::Integral,
        ast::ParamType::Implicit => match (p.dtype.kind(), &p.dtype.range) {
            // 6.20.2: no range, whether a sign is written or not -> the range is the value's
            (ast::TypeKind::Implicit, None) => DType::Untyped,
            (_, r) => match decl_ty(&p.dtype, false) {
                DType::Integral => r.as_ref().map_or(DType::Integral, range_ty),
                other => other,
            },
        },
    }
}

/// An integral parameter's class by its written range: a value of more than 64 bits stands in the wide table.
fn range_ty(r: &ast::Range) -> DType {
    let dec_lit = |e: &ast::Expr| match &e.kind {
        ast::ExprKind::IntLit {
            kind: ast::IntLitKind::Decimal,
            raw,
            ..
        } => ast::value_rules::decimal_i64(raw),
        _ => None,
    };
    // two literals: nothing is folded, so there is no evaluation order to keep (range_rules.rs's record is the
    // elaborator's, built by its accessors)
    match (dec_lit(&r.msb), dec_lit(&r.lsb)) {
        (Some(m), Some(l)) if ast::range_rules::Lane::Wide64.width_u64(m, l) > 64 => DType::Wide,
        (Some(_), Some(_)) => DType::Integral,
        (None, _) | (_, None) => DType::Sized,
    }
}

/// One scope of the binder's tree.
struct Scope {
    parent: Option<usize>,
    names: BTreeMap<String, Named>,
    span: (u32, u32),
    imports: Imports,
}

/// A name of a scope: the declaration it means, and where the first text that declares it stands.
struct Named {
    id: ast::UseId,
    kind: DKind,
    from: u32,
}

impl Named {
    /// 26.3: whether a use at `at` sees it. A nested scope (a labelled block, a routine) is visible in the whole of its scope
    /// (item a) ; anything else from its declaration on (item b), an instance too (23.7: "not yet visible").
    fn seen_at(&self, at: Option<u32>) -> bool {
        matches!(self.kind, DKind::Label | DKind::Routine) || at.is_none_or(|a| self.from <= a)
    }
}

/// What a search of 26.3 met.
#[derive(Default)]
struct Seen {
    /// What the name means in front of the use (S9's: an import there may supply it).
    front: Option<NameBind>,
    /// The innermost declaration written behind the use.
    behind: Option<NameBind>,
    /// The use stands in front of the outermost scope: text the parser copied into it, to which the scope's names are
    /// strangers.
    copied: bool,
}

/// What the imports of one scope may supply (26.3): any name (`p::*`), or the names explicit ones list ; each from where
/// its first import stands.
#[derive(Default)]
struct Imports {
    any: Option<u32>,
    named: BTreeMap<String, u32>,
}

impl Imports {
    fn add(&mut self, imp: &ast::ImportDecl) {
        let at = imp.pkg.span.lo;
        match &imp.item {
            Some(i) => {
                let from = self.named.entry(i.name.clone()).or_insert(at);
                *from = at.min(*from);
            }
            None => self.any = Some(self.any.map_or(at, |from| at.min(from))),
        }
    }
    /// 26.3, 3.12.1: whether an import in front of a use at `at` may supply `name`.
    fn may_supply(&self, name: &str, at: Option<u32>) -> bool {
        let mut from = self.any.iter().chain(self.named.get(name));
        from.any(|p| at.is_none_or(|a| *p < a))
    }
}

/// The binder: the map it fills, its scopes, and the region it is in.
struct NameBinder {
    m: UseBinds,
    /// The compilation unit's imports: a scope around every definition (driver.rs gives each module all of them).
    unit_imports: Imports,
    /// The compilation unit's own names, as the parser's copies in the modules show them (3.12.1): a package holds none.
    unit_names: BTreeSet<String>,
    scopes: Vec<Scope>,
    /// Every use of this region is deferred to one slice (a class, an SVA declaration).
    force: Option<NameBind>,
    /// The definition implies no net (22.8).
    nettype_none: bool,
}

/// Fill the map over a numbered unit of `n` occurrences.
pub(crate) fn bind_names(unit: &ast::SourceUnit, n: u32) -> UseBinds {
    let mut b = NameBinder {
        m: UseBinds {
            b: vec![NameBind::Unset; n as usize],
            at: vec![(0, 0); n as usize],
            decls: BTreeMap::new(),
            implied: BTreeMap::new(),
            value: BTreeSet::new(),
            mapped: BTreeSet::new(),
            windows: BTreeSet::new(),
        },
        unit_imports: Imports::default(),
        unit_names: BTreeSet::new(),
        scopes: Vec::new(),
        force: None,
        nettype_none: false,
    };
    for it in &unit.items {
        if let ast::TopItem::Import(imp) = it {
            b.unit_imports.add(imp);
        }
    }
    for it in &unit.items {
        match it {
            ast::TopItem::Module(m) | ast::TopItem::Interface(m) => {
                let root = b.definition(m);
                b.unit_names_of(root);
            }
            // after the modules, whose copies tell the unit's names
            ast::TopItem::Package(_) => {}
            ast::TopItem::Import(imp) => b.import(imp),
            ast::TopItem::Class(c) => b.class_decl(c),
            ast::TopItem::Bind(bd) => {
                b.defer(&bd.target, DeferTo::S9);
                // 23.11: the actuals are names of the target's scope
                let saved = b.force.replace(NameBind::Deferred(DeferTo::S9));
                let root = b.new_scope(None, (bd.span.lo, bd.span.hi));
                for i in &bd.inst.instances {
                    b.defer(&i.name, DeferTo::S9);
                }
                b.instance(&bd.inst, root);
                b.force = saved;
            }
            ast::TopItem::Error(_) | ast::TopItem::InsideNameUse(_) => {}
        }
    }
    for it in &unit.items {
        if let ast::TopItem::Package(m) = it {
            b.m.windows.insert(span(&m.span));
            b.definition(m);
        }
    }
    b.m
}

fn span(s: &ast::Span) -> (u32, u32) {
    (s.lo, s.hi)
}

/// Where a generate branch's text begins: at its first item.
fn branch_lo(b: &[ast::GenItem]) -> Option<u32> {
    use ast::ModuleItem as M;
    let s = match b.first()? {
        ast::GenItem::For { span, .. }
        | ast::GenItem::If { span, .. }
        | ast::GenItem::Case { span, .. }
        | ast::GenItem::Block { span, .. } => span,
        ast::GenItem::Item(it) => match &**it {
            M::NetVar(d) => &d.span,
            M::Param(d) => &d.span,
            M::PortDecl(d) => &d.span,
            M::ContAssign(d) => &d.span,
            M::Proc(d) => &d.span,
            M::Instance(d) => &d.span,
            M::Generate(d) => &d.span,
            M::Genvar { span, .. } | M::Error(span) => span,
            M::Func(d) => &d.span,
            M::Task(d) => &d.span,
            M::Defparam(d) => &d.span,
            M::Typedef(d) => &d.span,
            M::Import(d) => &d.span,
            M::Modport(d) => &d.span,
            M::SequenceDecl(d) => &d.span,
            M::PropertyDecl(d) => &d.span,
            M::Covergroup(d) => &d.span,
            M::CoverInstance(d) => &d.span,
            M::Class(d) => &d.span,
            M::LetDecl(d) => &d.span,
            M::DefaultDisableIff(e) => &e.span,
            M::Clocking(d) => &d.span,
        },
    };
    Some(s.lo)
}

/// One branch of a conditional generate construct (27.5).
struct Branch<'a> {
    /// Its block's name: a name of the scope around the construct.
    label: Option<&'a ast::Ident>,
    items: &'a [ast::GenItem],
    at: (u32, u32),
    /// One conditional construct with no begin-end around it: "not treated as a separate scope", its blocks' names are
    /// names of the scope around the OUTER construct.
    direct: bool,
}

/// Where `b` ends when it is one conditional construct and nothing else.
fn conditional_end(b: &[ast::GenItem]) -> Option<u32> {
    match b {
        [ast::GenItem::If { span, .. } | ast::GenItem::Case { span, .. }] => Some(span.hi),
        _ => None,
    }
}

/// The branches of construct `g` in text order (none: it is not a conditional one).
fn branches(g: &ast::GenItem) -> Vec<Branch<'_>> {
    match g {
        ast::GenItem::If {
            cond,
            then_b,
            else_b,
            label,
            span: sp,
        } => {
            // the tree keeps no extent of the first branch: it ends where the other one begins
            let lo = cond.span.hi;
            let mid = branch_lo(else_b).filter(|m| *m >= lo).unwrap_or(sp.hi);
            // nor whether an unnamed `begin` stood around it: one did when text follows its one construct. In front of an
            // `else` that is not told: it is read as a block, whose labels stay its own
            let bare = else_b.is_empty() && conditional_end(then_b) == Some(sp.hi);
            let first = Branch {
                label: label.as_ref(),
                items: then_b,
                at: (lo, mid),
                direct: label.is_none() && bare,
            };
            let other = match else_b.as_slice() {
                // the parser keeps the `begin` of an `else` as a block
                [ast::GenItem::Block { label, items, span }] => Branch {
                    label: label.as_ref(),
                    items,
                    at: (span.lo, span.hi),
                    direct: false,
                },
                b => Branch {
                    label: None,
                    items: b,
                    at: (mid, sp.hi),
                    direct: conditional_end(b).is_some(),
                },
            };
            vec![first, other]
        }
        ast::GenItem::Case { items, .. } => items.iter().map(case_branch).collect(),
        ast::GenItem::For { .. } | ast::GenItem::Block { .. } | ast::GenItem::Item(_) => Vec::new(),
    }
}

/// The branch of one item of a generate `case`: the item's expressions stand outside its scope.
fn case_branch(ci: &ast::GenCaseItem) -> Branch<'_> {
    let (body, sp, lo) = match ci {
        ast::GenCaseItem::Match { labels, body, span } => {
            (body, span, labels.last().map_or(span.lo, |l| l.span.hi))
        }
        ast::GenCaseItem::Default { body, span } => (body, span, span.lo),
    };
    let at = (lo, sp.hi);
    match body.as_slice() {
        // the parser wraps a named item in a block that begins where the item does
        [ast::GenItem::Block { label, items, span }] if span.lo == sp.lo => Branch {
            label: label.as_ref(),
            items,
            at,
            direct: false,
        },
        b => Branch {
            label: None,
            items: b,
            at,
            direct: conditional_end(b) == Some(sp.hi),
        },
    }
}

/// The names of the blocks of process statement `s` that are names of the scope around the process (3.13 e): those not
/// inside a block that is a scope itself, a named one or one with a declaration (9.3.4).
fn block_labels<'a>(s: &'a ast::Stmt, out: &mut Vec<&'a ast::Ident>) {
    if let ast::Stmt::Block { label, decls, .. } | ast::Stmt::Fork { label, decls, .. } = s {
        if let Some(l) = label {
            out.push(l);
            return;
        }
        if !decls.is_empty() {
            return;
        }
    }
    crate::block_local::for_each_nested_stmt(s, |c, _| block_labels(c, out));
}

/// One occurrence at a net position of 6.10. `sole`: it is the position's one name, as `declare_implicit_nets` takes it.
struct NetPos<'a> {
    name: &'a ast::Ident,
    sole: bool,
}

/// The names of a connection's expression ("used in the .. port connection list") ; a `with` clause's are the clause's.
fn connection_names<'a>(e: &'a ast::Expr, sole: bool, out: &mut Vec<NetPos<'a>>) {
    match &e.kind {
        ast::ExprKind::ArrayMethodWith(_) => {}
        ast::ExprKind::Ident(p) => {
            if let [name] = p.segments.as_slice() {
                out.push(NetPos { name, sole });
            }
        }
        _ => e.for_each_child(|_, c| connection_names(c, false, out)),
    }
}

/// The nets a continuous assignment's left side writes.
fn target_names<'a>(lv: &'a ast::Lvalue, sole: bool, out: &mut Vec<NetPos<'a>>) {
    match lv {
        ast::Lvalue::Ident(p) => {
            if let [name] = p.segments.as_slice() {
                out.push(NetPos { name, sole });
            }
        }
        ast::Lvalue::BitSelect { base, .. }
        | ast::Lvalue::PartSelect { base, .. }
        | ast::Lvalue::IndexedPart { base, .. } => target_names(base, false, out),
        ast::Lvalue::Concat { parts, .. } => parts.iter().for_each(|p| target_names(p, false, out)),
        ast::Lvalue::Error(_) => {}
    }
}

/// The occurrences of `items` at the net positions of 6.10, in text order.
fn net_positions<'a>(items: &[&'a ast::ModuleItem]) -> Vec<NetPos<'a>> {
    let mut out = Vec::new();
    for it in items {
        match it {
            ast::ModuleItem::ContAssign(ca) => {
                for (lv, rhs) in &ca.assigns {
                    target_names(lv, true, &mut out);
                    if ca.from_gate {
                        let (mut bare, from) = (Vec::new(), out.len());
                        crate::net_util::collect_bare_idents(rhs, &mut bare);
                        connection_names(rhs, true, &mut out);
                        for n in out.iter_mut().skip(from) {
                            n.sole = bare.iter().any(|(_, id)| *id == n.name.id);
                        }
                    }
                }
            }
            ast::ModuleItem::Instance(mi) => {
                for inst in &mi.instances {
                    match &inst.conns {
                        // 23.3.2.3: `.name` asks for a declaration, it implies none
                        ast::PortConnList::Named(v, _) => v
                            .iter()
                            .filter(|c| !c.implicit_name)
                            .filter_map(|c| c.value.as_ref())
                            .for_each(|e| connection_names(e, true, &mut out)),
                        ast::PortConnList::Positional(v) => {
                            let given = v.iter().flatten();
                            given.for_each(|e| connection_names(e, true, &mut out));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// `it`, or the bare items of a generate region: they stand in the region's own scope.
fn bare_items<'a>(it: &'a ast::ModuleItem, out: &mut Vec<&'a ast::ModuleItem>) {
    match it {
        ast::ModuleItem::Generate(g) => g.items.iter().for_each(|g| bare_gen_items(g, out)),
        _ => out.push(it),
    }
}

fn bare_gen_items<'a>(g: &'a ast::GenItem, out: &mut Vec<&'a ast::ModuleItem>) {
    if let ast::GenItem::Item(it) = g {
        bare_items(it, out);
    }
}

impl NameBinder {
    /// An occurrence's binding (the first visit wins ; a forced region overrides the answer ; a sentinel is past the map).
    fn set(&mut self, i: &ast::Ident, v: NameBind) {
        let v = self.force.unwrap_or(v);
        let k = i.id.0 as usize;
        if let (Some(s), Some(at)) = (self.m.b.get_mut(k), self.m.at.get_mut(k)) {
            if matches!(s, NameBind::Unset) {
                *s = v;
                *at = span(&i.span);
            }
        }
    }

    fn defer(&mut self, i: &ast::Ident, to: DeferTo) {
        self.set(i, NameBind::Deferred(to));
    }

    fn mark_value(&mut self, i: &ast::Ident) {
        if (i.id.0 as usize) < self.m.b.len() {
            self.m.value.insert(i.id);
        }
    }

    /// A declarator: it binds to itself and is recorded with its kind and scope span.
    fn record(&mut self, i: &ast::Ident, k: DKind, sh: Shape, at: (u32, u32)) {
        if !i.id.is_numbered() {
            return;
        }
        self.m.decls.entry(i.id.0).or_insert(DeclInfo {
            kind: k,
            ty: sh.0,
            dims: sh.1,
            at,
            from: i.span.lo,
        });
        self.set(i, NameBind::Decl(i.id));
    }

    /// Declare `i` in scope `sc` (the first of a spelling wins the scope's name, but for a port's twin).
    fn put(&mut self, sc: usize, i: &ast::Ident, k: DKind, sh: Shape) {
        let at = self.scopes.get(sc).map_or((0, 0), |s| s.span);
        self.record(i, k, sh, at);
        if i.id.is_numbered() {
            if let Some(s) = self.scopes.get_mut(sc) {
                let first = s.names.entry(i.name.clone()).or_insert(Named {
                    id: i.id,
                    kind: k,
                    from: i.span.lo,
                });
                // 23.2.2.1: a port's own net or variable declaration completes it ; that one is minted, and the name
                // stands from the port's on
                if matches!((first.kind, k), (DKind::Port, DKind::Var)) {
                    (first.id, first.kind) = (i.id, k);
                    if let Some(d) = self.m.decls.get_mut(&i.id.0) {
                        d.from = first.from;
                    }
                }
            }
        }
    }

    /// Declare `i` in scope `sc`, its uses and its own occurrence deferred to `to` (a declaration design 1 leaves to
    /// that slice: the map knows the declarator, no use binds to it).
    fn put_deferred(&mut self, sc: usize, i: &ast::Ident, to: DeferTo) {
        let saved = self.force.replace(NameBind::Deferred(to));
        self.put(sc, i, DKind::Other, NO_SHAPE);
        self.force = saved;
    }

    fn new_scope(&mut self, parent: Option<usize>, span: (u32, u32)) -> usize {
        self.scopes.push(Scope {
            parent,
            names: BTreeMap::new(),
            span,
            imports: Imports::default(),
        });
        self.scopes.len() - 1
    }

    /// 23.9, 26.3: what `name`, written at `at` in scope `sc`, binds to: the innermost scope on the chain that declares it
    /// in front of the use, or S9's when an import there may supply it. `at` is `None` where the text's order says nothing
    /// (a path's head).
    fn resolve(&self, name: &str, sc: usize, at: Option<u32>) -> NameBind {
        self.resolve_past(name, sc, at, None)
    }

    /// [`Self::resolve`] for a use that has passed `after`, the innermost declaration written behind it: a forward
    /// reference, which binds when nothing further out has the name.
    fn resolve_past(
        &self,
        name: &str,
        sc: usize,
        at: Option<u32>,
        after: Option<NameBind>,
    ) -> NameBind {
        let seen = self.look(name, sc, at);
        match seen.front.or(after).or(seen.behind) {
            Some(b) => b,
            None if seen.copied || self.unit_names.contains(name) => {
                NameBind::Deferred(DeferTo::S9)
            }
            None => NameBind::Deferred(DeferTo::Outside),
        }
    }

    /// The search of 26.3 from scope `sc` outward.
    fn look(&self, name: &str, sc: usize, at: Option<u32>) -> Seen {
        let s9 = Some(NameBind::Deferred(DeferTo::S9));
        let mut seen = Seen::default();
        let mut next = Some(sc);
        while let Some(s) = next.and_then(|i| self.scopes.get(i)) {
            seen.copied = at.is_some_and(|a| a < s.span.0);
            let own = s.names.get(name);
            if let Some(o) = own.filter(|o| !seen.copied || o.from < s.span.0) {
                // 26.3: an explicit import of a name "declared in the same scope" is illegal: the imports' slice is to say so.
                // A unit's name the parser copied in stands outside the scope: an import in front of the use is nearer
                let import = if o.from < s.span.0 {
                    s.imports.may_supply(name, at)
                } else {
                    s.imports.named.contains_key(name)
                };
                if !seen.copied && import {
                    seen.front = s9;
                    return seen;
                }
                let d = Some(self.declared(o.id, o.kind));
                if o.seen_at(at) {
                    seen.front = d;
                    return seen;
                }
                seen.behind = seen.behind.or(d);
            }
            if s.imports.may_supply(name, at) {
                seen.front = s9;
                return seen;
            }
            // the parser gives a definition no copy of a unit's constant that the definition's own import may supply: in
            // front of that import the name may be the unit's (3.12.1)
            if s.parent.is_none() && s.imports.may_supply(name, None) {
                seen.behind = seen.behind.or(s9);
            }
            next = s.parent;
        }
        if self.unit_imports.may_supply(name, at) {
            seen.front = s9;
        }
        seen
    }

    /// A body's use `u` that meets a declaration written behind it, which B1a does not rule: [`Self::resolve`] over the
    /// body's own declarations `all` (each in its carrier, `root` for one with none), then the chain from `sc`.
    fn body_order(
        &self,
        u: &UseBind<'_>,
        all: &[DeclBind<'_>],
        root: (u32, u32),
        sc: usize,
    ) -> NameBind {
        let at = u.leaf.span.lo;
        let mut own: Vec<(u32, &DeclBind<'_>)> = Vec::new();
        for x in all {
            let (lo, hi) = x.at.unwrap_or(root);
            let named = x.leaf.name == u.leaf.name && !matches!(x.kind, NameKind::StructMember);
            if named && (lo..=hi).contains(&at) {
                own.push((hi - lo, x));
            }
        }
        // the carriers nest: the shortest is the innermost
        own.sort_by_key(|x| x.0);
        let bind = |x: &&(u32, &DeclBind<'_>)| match x.1.kind {
            NameKind::FunctionName => NameBind::Implicit(x.1.leaf.id),
            _ => NameBind::Decl(x.1.leaf.id),
        };
        let first = own.iter().find(|x| u.dotted || x.1.leaf.span.lo < at);
        match first {
            Some(x) => bind(&x),
            None => self.resolve_past(&u.leaf.name, sc, Some(at), own.first().as_ref().map(bind)),
        }
    }

    /// The binding a use of declaration `d` of kind `k` gets: a declarator deferred with its slice defers its uses.
    fn declared(&self, d: ast::UseId, k: DKind) -> NameBind {
        if matches!(k, DKind::Implicit) {
            return NameBind::Implicit(d);
        }
        match self.m.bind_of(d) {
            NameBind::Deferred(to) => NameBind::Deferred(to),
            NameBind::Unset | NameBind::Decl(_) | NameBind::Implicit(_) => NameBind::Decl(d),
        }
    }

    fn is_instance(&self, d: ast::UseId) -> bool {
        let k = self.m.decls.get(&d.0).map(|x| x.kind);
        matches!(k, Some(DKind::Instance))
    }

    /// The head `i` of a path from scope `sc`: 23.9 ; a dotted head that names an instance, or nothing here, is S10's.
    fn head(&self, i: &ast::Ident, sc: usize, dotted: bool) -> NameBind {
        match self.resolve(&i.name, sc, (!dotted).then_some(i.span.lo)) {
            NameBind::Decl(d) if dotted && self.is_instance(d) => NameBind::Deferred(DeferTo::S10),
            NameBind::Deferred(DeferTo::S9 | DeferTo::Outside) if dotted => {
                NameBind::Deferred(DeferTo::S10)
            }
            other => other,
        }
    }

    /// A path holder at a value position: the head by 23.9 (a dotted head naming an instance, or
    /// naming nothing, is S10's), every tail S10's.
    fn path_use(&mut self, p: &ast::HierPath, sc: usize, value: bool) {
        let dotted = p.segments.len() > 1;
        for (k, seg) in p.segments.iter().enumerate() {
            if k == 0 {
                if value {
                    self.mark_value(seg);
                }
                let v = self.head(seg, sc, dotted);
                self.set(seg, v);
            } else {
                self.defer(seg, DeferTo::S10);
            }
        }
    }

    /// The names of definition scope `root` that stand in front of its text are the compilation unit's.
    fn unit_names_of(&mut self, root: usize) {
        if let Some(s) = self.scopes.get(root) {
            let own = s.names.iter().filter(|(_, d)| d.from < s.span.0);
            self.unit_names.extend(own.map(|(n, _)| n.clone()));
        }
    }

    /// Bind a module, an interface or a package ; its scope.
    fn definition(&mut self, m: &ast::ModuleDecl) -> usize {
        let root = self.new_scope(None, span(&m.span));
        self.record(&m.name, DKind::Other, NO_SHAPE, span(&m.span));
        for p in &m.params {
            // a header array parameter is parsed as two declarators of one spelling: the array, a body item, is
            // the declaration ; this twin holds the override
            let array = m.body.iter().any(|it| match it {
                ast::ModuleItem::NetVar(d) => {
                    d.const_param && d.names.iter().any(|n| n.name.name == p.name.name)
                }
                _ => false,
            });
            if array {
                self.record(&p.name, DKind::ConstVar, (param_ty(p), true), span(&m.span));
            } else {
                self.put(root, &p.name, DKind::Param, (param_ty(p), false));
            }
        }
        match &m.ports {
            ast::PortList::Ansi(list) => {
                for p in list {
                    let ty = decl_ty(&p.dtype, p.shape_param.is_some());
                    self.put(root, &p.name, DKind::Port, shape_of(ty, &p.unpacked));
                }
            }
            ast::PortList::NonAnsi(names) => {
                // 23.2.2.1: the body's port declaration declares the port ; the header's name refers to it
                for n in names {
                    let declared = m.body.iter().any(|it| match it {
                        ast::ModuleItem::PortDecl(pd) => pd.names.iter().any(|x| x.name == n.name),
                        _ => false,
                    });
                    if declared {
                        self.record(n, DKind::Port, NO_SHAPE, span(&m.span));
                    } else {
                        self.put(root, n, DKind::Port, NO_SHAPE);
                    }
                }
            }
            ast::PortList::None => {}
        }
        self.collect(root, &m.body);
        self.nettype_none = m.nettype_none;
        let mut own = Vec::new();
        m.body.iter().for_each(|it| bare_items(it, &mut own));
        self.implicit(root, &own);
        for p in &m.params {
            self.dtype(&p.dtype, root);
            self.expr(&p.value, root);
        }
        if let ast::PortList::Ansi(list) = &m.ports {
            for p in list {
                self.dtype(&p.dtype, root);
                self.dims(&p.unpacked, root);
                if let Some(e) = &p.default {
                    self.expr(e, root);
                }
                if let Some(r) = &p.iface {
                    self.defer(&r.iface, DeferTo::S9);
                    if let Some(mp) = &r.modport {
                        self.defer(mp, DeferTo::S9);
                    }
                }
                if let Some(s) = &p.shape_param {
                    self.defer(s, DeferTo::S9);
                }
            }
        }
        for it in &m.body {
            self.item(root, it);
        }
        root
    }

    /// The declarations `items` make in scope `sc` (generate arms open their own).
    fn collect(&mut self, sc: usize, items: &[ast::ModuleItem]) {
        for it in items {
            self.collect_one(sc, it);
        }
    }

    fn collect_one(&mut self, sc: usize, it: &ast::ModuleItem) {
        match it {
            ast::ModuleItem::NetVar(d) => {
                let k = if d.const_param {
                    DKind::ConstVar
                } else {
                    DKind::Var
                };
                let ty = decl_ty(&d.dtype, d.shape_param.is_some());
                for n in &d.names {
                    self.put(sc, &n.name, k, shape_of(ty, &n.unpacked));
                }
            }
            ast::ModuleItem::Param(p) => self.put(sc, &p.name, DKind::Param, (param_ty(p), false)),
            ast::ModuleItem::PortDecl(pd) => {
                let ty = decl_ty(&pd.dtype, pd.shape_param.is_some());
                for (k, n) in pd.names.iter().enumerate() {
                    let dims = pd.unpacked.get(k).map_or(&[][..], |d| d.as_slice());
                    self.put(sc, n, DKind::Port, shape_of(ty, dims));
                }
            }
            ast::ModuleItem::Instance(mi) => {
                for ii in &mi.instances {
                    self.put(sc, &ii.name, DKind::Instance, NO_SHAPE);
                }
            }
            ast::ModuleItem::Genvar { names, .. } => {
                for n in names {
                    self.put(sc, n, DKind::Genvar, GENVAR);
                }
            }
            ast::ModuleItem::Func(f) => self.put(sc, &f.name, DKind::Routine, NO_SHAPE),
            ast::ModuleItem::Task(t) => self.put(sc, &t.name, DKind::Routine, NO_SHAPE),
            ast::ModuleItem::Typedef(td) => {
                self.put(sc, &td.name, DKind::Typedef, NO_SHAPE);
                if let ast::TypedefKind::Enum { labels, .. } = &td.kind {
                    for l in labels {
                        self.put(sc, &l.name, DKind::EnumLabel, (DType::Integral, false));
                    }
                }
            }
            ast::ModuleItem::LetDecl(l) => self.put_deferred(sc, &l.name, DeferTo::S7),
            ast::ModuleItem::SequenceDecl(d) => self.put_deferred(sc, &d.name, DeferTo::S7),
            ast::ModuleItem::PropertyDecl(d) => self.put_deferred(sc, &d.name, DeferTo::S7),
            ast::ModuleItem::Clocking(c) => {
                if let Some(n) = &c.name {
                    self.put_deferred(sc, n, DeferTo::S7);
                }
            }
            ast::ModuleItem::Covergroup(c) => self.put_deferred(sc, &c.name, DeferTo::S9),
            ast::ModuleItem::CoverInstance(c) => self.put_deferred(sc, &c.name, DeferTo::S9),
            ast::ModuleItem::Generate(g) => self.collect_gen_labels(sc, &g.items),
            ast::ModuleItem::Import(imp) => {
                if let Some(s) = self.scopes.get_mut(sc) {
                    s.imports.add(imp);
                }
            }
            ast::ModuleItem::Proc(p) => {
                let mut own = Vec::new();
                block_labels(&p.body, &mut own);
                for l in own {
                    self.put(sc, l, DKind::Label, NO_SHAPE);
                }
            }
            ast::ModuleItem::ContAssign(_)
            | ast::ModuleItem::Defparam(_)
            | ast::ModuleItem::Modport(_)
            | ast::ModuleItem::Class(_)
            | ast::ModuleItem::DefaultDisableIff(_)
            | ast::ModuleItem::Error(_) => {}
        }
    }

    /// The names of a generate construct's blocks, every branch's, are names of the enclosing scope (27.4, 27.5) ; a bare
    /// item of a generate region declares in that region.
    fn collect_gen_labels(&mut self, sc: usize, items: &[ast::GenItem]) {
        for g in items {
            match g {
                ast::GenItem::For { label, .. } | ast::GenItem::Block { label, .. } => {
                    if let Some(l) = label {
                        self.put(sc, l, DKind::Label, NO_SHAPE);
                    }
                }
                ast::GenItem::If { .. } | ast::GenItem::Case { .. } => {
                    for b in branches(g) {
                        if let Some(l) = b.label {
                            self.put(sc, l, DKind::Label, NO_SHAPE);
                        }
                        if b.direct {
                            self.collect_gen_labels(sc, b.items);
                        }
                    }
                }
                ast::GenItem::Item(it) => self.collect_one(sc, it),
            }
        }
    }

    /// 6.10: a simple name at a net position of scope `sc`, whose own `items` these are (a generate block's too, where
    /// elaborate declares none), that "has not been declared previously" in the scope or around it, implies a net that
    /// belongs to `sc`. The net stands from the first such position on ; its identity is the occurrence elaborate mints
    /// it by, the first one that is a whole actual, terminal or target, or that first one when there is none.
    fn implicit(&mut self, sc: usize, items: &[&ast::ModuleItem]) {
        if self.nettype_none {
            return;
        }
        let mut want: BTreeMap<&str, (u32, NetPos<'_>)> = BTreeMap::new();
        for n in net_positions(items) {
            if !n.name.id.is_numbered() {
                continue;
            }
            let at = n.name.span.lo;
            match want.entry(n.name.name.as_str()) {
                Entry::Vacant(e) => {
                    e.insert((at, n));
                }
                Entry::Occupied(mut e) => {
                    let (from, known) = e.get_mut();
                    *from = at.min(*from);
                    if n.sole && !known.sole {
                        *known = n;
                    }
                }
            }
        }
        let Some(at) = self.scopes.get(sc).map(|s| s.span) else {
            return;
        };
        for (name, (from, n)) in want {
            let own = self
                .scopes
                .get(sc)
                .is_some_and(|s| s.names.contains_key(name));
            let seen = self.look(name, sc, Some(from));
            // a name another slice binds keeps its owner: the net is known if one is minted, no use binds to it
            let to = match seen.front {
                Some(NameBind::Deferred(to)) => to,
                Some(_) => continue,
                None if self.unit_names.contains(name) => DeferTo::S9,
                None if matches!(seen.behind, Some(NameBind::Deferred(_))) => DeferTo::S9,
                // the scope's own later declaration makes two of one name (3.13): the written one stands
                None if own => continue,
                None => DeferTo::Outside,
            };
            self.m.implied.entry(n.name.id.0).or_insert(DeclInfo {
                kind: DKind::Implicit,
                ty: DType::Integral,
                dims: false,
                at,
                from,
            });
            if matches!(to, DeferTo::Outside) {
                if let Some(s) = self.scopes.get_mut(sc) {
                    s.names.entry(name.to_string()).or_insert(Named {
                        id: n.name.id,
                        kind: DKind::Implicit,
                        from,
                    });
                }
            }
        }
    }

    fn item(&mut self, sc: usize, it: &ast::ModuleItem) {
        match it {
            ast::ModuleItem::NetVar(d) => self.netvar(d, sc),
            ast::ModuleItem::Param(p) => {
                self.dtype(&p.dtype, sc);
                self.expr(&p.value, sc);
            }
            ast::ModuleItem::PortDecl(pd) => {
                self.dtype(&pd.dtype, sc);
                for d in &pd.unpacked {
                    self.dims(d, sc);
                }
                if let Some(s) = &pd.shape_param {
                    self.defer(s, DeferTo::S9);
                }
            }
            ast::ModuleItem::ContAssign(ca) => {
                if let Some(d) = &ca.delay {
                    for e in &d.values {
                        self.expr(e, sc);
                    }
                }
                for (lv, e) in &ca.assigns {
                    self.lv_target(lv, sc);
                    self.expr(e, sc);
                }
            }
            ast::ModuleItem::Proc(p) => {
                let r = BodyDecls::of_proc(p);
                self.body(&r, sc, span(&p.span), &[], &[]);
            }
            ast::ModuleItem::Func(f) => self.function(f, sc),
            ast::ModuleItem::Task(t) => {
                let r = BodyDecls::of_task(t);
                self.body(&r, sc, span(&t.span), &t.ports, &t.body_decls);
            }
            ast::ModuleItem::Instance(mi) => self.instance(mi, sc),
            ast::ModuleItem::Generate(g) => self.gen(&g.items, sc),
            ast::ModuleItem::Genvar { .. } => {}
            ast::ModuleItem::Defparam(dp) => {
                for (p, e) in &dp.assigns {
                    for s in &p.segments {
                        self.defer(s, DeferTo::S10);
                    }
                    self.expr(e, sc);
                }
            }
            ast::ModuleItem::Typedef(td) => self.typedef(td, sc),
            ast::ModuleItem::Import(imp) => self.import(imp),
            ast::ModuleItem::LetDecl(l) => {
                let saved = self.force.replace(NameBind::Deferred(DeferTo::S7));
                for f in &l.formals {
                    self.record(f, DKind::Other, NO_SHAPE, span(&l.span));
                }
                self.expr(&l.body, sc);
                self.force = saved;
            }
            ast::ModuleItem::DefaultDisableIff(e) => {
                let saved = self.force.replace(NameBind::Deferred(DeferTo::S7));
                self.expr(e, sc);
                self.force = saved;
            }
            ast::ModuleItem::Clocking(c) => {
                let saved = self.force.replace(NameBind::Deferred(DeferTo::S7));
                self.sens(&c.clock, sc);
                for ci in &c.items {
                    self.record(&ci.name, DKind::Other, NO_SHAPE, span(&c.span));
                    if let Some(e) = &ci.expr {
                        self.expr(e, sc);
                    }
                }
                self.force = saved;
            }
            ast::ModuleItem::Class(c) => self.class_decl(c),
            ast::ModuleItem::SequenceDecl(d) => {
                let saved = self.force.replace(NameBind::Deferred(DeferTo::S7));
                for f in &d.formals {
                    self.record(f, DKind::Other, NO_SHAPE, span(&d.span));
                }
                self.sequence(&d.body, sc);
                self.force = saved;
            }
            ast::ModuleItem::PropertyDecl(d) => self.property(d, sc),
            ast::ModuleItem::Covergroup(c) => self.covergroup(c, sc),
            ast::ModuleItem::CoverInstance(c) => self.defer(&c.cg_type, DeferTo::S9),
            ast::ModuleItem::Modport(m) => {
                self.defer(&m.name, DeferTo::S9);
                for (_, n) in &m.ports {
                    self.defer(n, DeferTo::S9);
                }
            }
            ast::ModuleItem::Error(_) => {}
        }
    }

    /// A function: its header in the scope around it, its body with the variable its name is inside it (13.4.1).
    fn function(&mut self, f: &ast::FunctionDef, sc: usize) {
        for r in &f.ret_packed {
            self.range(r, sc);
        }
        self.dtype(&f.dtype, sc);
        let ty = match f.ret_type {
            _ if f.ret_string => DType::Text,
            ast::ParamType::Real | ast::ParamType::Realtime => DType::Real,
            ast::ParamType::Implicit | ast::ParamType::Integer | ast::ParamType::Time => {
                DType::Integral
            }
        };
        if f.name.id.is_numbered() {
            self.m.implied.entry(f.name.id.0).or_insert(DeclInfo {
                kind: DKind::RetVar,
                ty,
                dims: false,
                at: span(&f.span),
                from: f.name.span.lo,
            });
        }
        let r = BodyDecls::of_function(f);
        self.body(&r, sc, span(&f.span), &f.ports, &f.body_decls);
    }

    /// A named property: every name in it is S7's.
    fn property(&mut self, d: &ast::PropDecl, sc: usize) {
        let saved = self.force.replace(NameBind::Deferred(DeferTo::S7));
        for f in &d.formals {
            self.record(f, DKind::Other, NO_SHAPE, span(&d.span));
        }
        for v in &d.local_vars {
            self.record(&v.name, DKind::Other, NO_SHAPE, span(&d.span));
            if let Some(e) = &v.init {
                self.expr(e, sc);
            }
        }
        self.sens(&d.clock, sc);
        if let Some(e) = &d.disable_iff {
            self.expr(e, sc);
        }
        self.sequence(&d.antecedent, sc);
        self.sequence(&d.consequent, sc);
        if let Some(c) = &d.consequent_clock {
            self.sens(c, sc);
        }
        if let Some(p) = &d.prop_expr {
            self.prop(p, sc);
        }
        self.force = saved;
    }

    fn prop(&mut self, p: &ast::PropExpr, sc: usize) {
        match p {
            ast::PropExpr::Seq(s) => self.sequence(s, sc),
            ast::PropExpr::Impl { ante, cons, .. } => {
                self.sequence(ante, sc);
                self.prop(cons, sc);
            }
            ast::PropExpr::And(a, b)
            | ast::PropExpr::Or(a, b)
            | ast::PropExpr::Until { lhs: a, rhs: b, .. } => {
                self.prop(a, sc);
                self.prop(b, sc);
            }
            ast::PropExpr::Not(a)
            | ast::PropExpr::Always(a)
            | ast::PropExpr::Eventually { prop: a, .. } => self.prop(a, sc),
        }
    }

    fn sequence(&mut self, s: &ast::Sequence, sc: usize) {
        match s {
            ast::Sequence::Boolean(e) => self.expr(e, sc),
            ast::Sequence::Delay { lhs: a, rhs: b, .. }
            | ast::Sequence::Within { seq1: a, seq2: b } => {
                self.sequence(a, sc);
                self.sequence(b, sc);
            }
            ast::Sequence::Repeat { seq, .. } => self.sequence(seq, sc),
            ast::Sequence::Throughout { cond, seq } => {
                self.expr(cond, sc);
                self.sequence(seq, sc);
            }
            ast::Sequence::Clocked { clock, seq } => {
                self.sens(clock, sc);
                self.sequence(seq, sc);
            }
            ast::Sequence::Instance { name, args, .. } => {
                self.defer(name, DeferTo::S7);
                for e in args {
                    self.expr(e, sc);
                }
            }
            ast::Sequence::MatchItem { seq, assigns } => {
                self.sequence(seq, sc);
                for (i, e) in assigns {
                    self.defer(i, DeferTo::S7);
                    self.expr(e, sc);
                }
            }
        }
    }

    /// A covergroup: every name in it is S9's.
    fn covergroup(&mut self, c: &ast::CovergroupDecl, sc: usize) {
        let to = NameBind::Deferred(DeferTo::S9);
        let saved = self.force.replace(to);
        if let Some(k) = &c.clock {
            self.sens(k, sc);
        }
        if let Some(e) = &c.at_least {
            self.expr(e, sc);
        }
        for p in &c.points {
            if let Some(l) = &p.label {
                self.record(l, DKind::Other, NO_SHAPE, span(&c.span));
            }
            self.expr(&p.expr, sc);
            for e in [&p.iff, &p.at_least, &p.weight].into_iter().flatten() {
                self.expr(e, sc);
            }
            for b in &p.bins {
                self.record(&b.name, DKind::Other, NO_SHAPE, span(&c.span));
                if let ast::BinArray::Fixed(e) = &b.array {
                    self.expr(e, sc);
                }
                for v in &b.values {
                    for end in [&v.lo, &v.hi] {
                        if let ast::RangeEnd::Val(e) = end {
                            self.expr(e, sc);
                        }
                    }
                }
                if let Some(e) = &b.iff {
                    self.expr(e, sc);
                }
            }
        }
        for x in &c.crosses {
            if let Some(n) = &x.name {
                self.record(n, DKind::Other, NO_SHAPE, span(&c.span));
            }
            for p in &x.points {
                self.defer(p, DeferTo::S9);
            }
        }
        self.force = saved;
    }

    fn netvar(&mut self, d: &ast::NetVarDecl, sc: usize) {
        self.dtype(&d.dtype, sc);
        if let Some(dl) = &d.delay {
            for e in &dl.values {
                self.expr(e, sc);
            }
        }
        if let Some(c) = &d.class_type {
            self.defer(c, DeferTo::S8);
        }
        if let Some(s) = &d.shape_param {
            self.defer(s, DeferTo::S9);
        }
        for e in &d.class_args {
            self.expr(e, sc);
        }
        for n in &d.names {
            self.dims(&n.unpacked, sc);
            if let Some(e) = &n.init {
                self.expr(e, sc);
            }
        }
    }

    fn typedef(&mut self, td: &ast::TypedefDecl, sc: usize) {
        match &td.kind {
            ast::TypedefKind::Enum { base, labels, .. } => {
                if let Some(r) = base {
                    self.range(r, sc);
                }
                for l in labels {
                    if let Some(v) = &l.value {
                        self.expr(v, sc);
                    }
                }
            }
            ast::TypedefKind::Alias { dtype } => self.dtype(dtype, sc),
            ast::TypedefKind::Struct { members } => {
                for m in members {
                    self.defer(&m.name, DeferTo::Outside);
                    self.dtype(&m.dtype, sc);
                }
            }
        }
    }

    fn sens(&mut self, s: &ast::Sensitivity, sc: usize) {
        if let ast::Sensitivity::List(v) = s {
            for ev in v {
                self.expr(&ev.expr, sc);
                if let Some(e) = &ev.iff {
                    self.expr(e, sc);
                }
            }
        }
    }

    fn import(&mut self, imp: &ast::ImportDecl) {
        self.defer(&imp.pkg, DeferTo::S9);
        if let Some(i) = &imp.item {
            self.defer(i, DeferTo::S9);
        }
    }

    /// A class: every name in it is S8's.
    fn class_decl(&mut self, c: &ast::ClassDecl) {
        let saved = self.force.replace(NameBind::Deferred(DeferTo::S8));
        let sc = self.new_scope(None, span(&c.span));
        self.defer(&c.name, DeferTo::S8);
        for p in &c.params {
            self.record(&p.name, DKind::Param, NO_SHAPE, span(&c.span));
            if let Some(e) = &p.default {
                self.expr(e, sc);
            }
        }
        if let Some(e) = &c.extends {
            self.defer(e, DeferTo::S8);
        }
        for it in &c.items {
            match it {
                ast::ClassItem::Property(_, d) | ast::ClassItem::RandProperty { decl: d, .. } => {
                    for n in &d.names {
                        self.record(&n.name, DKind::Var, NO_SHAPE, span(&c.span));
                    }
                    self.netvar(d, sc);
                }
                ast::ClassItem::Constraint(cd) => {
                    self.defer(&cd.name, DeferTo::S8);
                    for e in &cd.exprs {
                        self.expr(e, sc);
                    }
                }
                ast::ClassItem::Func { def, .. } => {
                    self.function(def, sc);
                }
                ast::ClassItem::Task { def, .. } => {
                    let r = BodyDecls::of_task(def);
                    self.body(&r, sc, span(&def.span), &def.ports, &def.body_decls);
                }
                ast::ClassItem::Error(_) => {}
            }
        }
        self.force = saved;
    }

    fn gen(&mut self, items: &[ast::GenItem], sc: usize) {
        for g in items {
            match g {
                ast::GenItem::For {
                    init,
                    cond,
                    step,
                    label: _,
                    body,
                    span: sp,
                } => {
                    // 27.4: inside the loop's block the genvar's name is the block's own localparam ; the loop's
                    // header is where it gets its value, so its name there stands for it
                    let cs = self.new_scope(Some(sc), span(sp));
                    self.put(cs, &init.lvalue, DKind::Genvar, GENVAR);
                    self.expr(&init.value, sc);
                    self.expr(cond, cs);
                    self.genvar_use(&step.lvalue, cs);
                    self.expr(&step.value, cs);
                    self.gen_body(body, cs);
                }
                ast::GenItem::If { cond, .. } => {
                    self.expr(cond, sc);
                    self.branch_bodies(g, sc);
                }
                ast::GenItem::Case {
                    scrutinee, items, ..
                } => {
                    self.expr(scrutinee, sc);
                    for ci in items {
                        if let ast::GenCaseItem::Match { labels, .. } = ci {
                            labels.iter().for_each(|l| self.expr(l, sc));
                        }
                    }
                    self.branch_bodies(g, sc);
                }
                ast::GenItem::Block {
                    items, span: sp, ..
                } => {
                    let cs = self.new_scope(Some(sc), span(sp));
                    self.gen_body(items, cs);
                }
                ast::GenItem::Item(it) => self.item(sc, it),
            }
        }
    }

    /// 27.5: each branch of a conditional construct is a scope of its own, but for a construct nested directly in it.
    fn branch_bodies(&mut self, g: &ast::GenItem, sc: usize) {
        for b in branches(g) {
            if b.direct {
                self.gen(b.items, sc);
            } else {
                let cs = self.new_scope(Some(sc), b.at);
                self.gen_body(b.items, cs);
            }
        }
    }

    fn genvar_use(&mut self, i: &ast::Ident, sc: usize) {
        self.mark_value(i);
        let r = self.resolve(&i.name, sc, Some(i.span.lo));
        self.set(i, r);
    }

    fn gen_body(&mut self, items: &[ast::GenItem], sc: usize) {
        self.collect_gen_labels(sc, items);
        let mut own = Vec::new();
        items.iter().for_each(|g| bare_gen_items(g, &mut own));
        self.implicit(sc, &own);
        self.gen(items, sc);
    }

    fn instance(&mut self, mi: &ast::ModuleInstance, sc: usize) {
        self.defer(&mi.module_name, DeferTo::S9);
        for pc in &mi.param_overrides {
            match pc {
                ast::ParamConn::Named { name, value, .. } => {
                    self.defer(name, DeferTo::S9);
                    if let Some(e) = value {
                        self.expr(e, sc);
                    }
                }
                ast::ParamConn::Positional(e) => self.expr(e, sc),
            }
        }
        for ii in &mi.instances {
            self.dims(&ii.unpacked, sc);
            match &ii.conns {
                ast::PortConnList::Named(list, _star) => {
                    for c in list {
                        self.defer(&c.name, DeferTo::S9);
                        if let Some(e) = &c.value {
                            self.expr(e, sc);
                        }
                    }
                }
                ast::PortConnList::Positional(v) => {
                    for e in v.iter().flatten() {
                        self.expr(e, sc);
                    }
                }
            }
        }
    }

    fn dtype(&mut self, ty: &ast::DataType, sc: usize) {
        let (r, packed) = hdl_ast::walk::data_type_parts(ty);
        if let Some(r) = r {
            self.range(r, sc);
        }
        for r in packed.unwrap_or(&[]) {
            self.range(r, sc);
        }
    }

    fn range(&mut self, r: &ast::Range, sc: usize) {
        self.expr(&r.msb, sc);
        self.expr(&r.lsb, sc);
    }

    fn dims(&mut self, dims: &[ast::Dim], sc: usize) {
        for d in dims {
            match d {
                ast::Dim::Range(r) => self.range(r, sc),
                ast::Dim::Size(e) => self.expr(e, sc),
                ast::Dim::Queue(Some(e)) => self.expr(e, sc),
                ast::Dim::Assoc(ast::AssocKey::Typed(k)) => self.dtype(&k.dtype, sc),
                ast::Dim::Assoc(ast::AssocKey::Time | ast::AssocKey::Str)
                | ast::Dim::Queue(None)
                | ast::Dim::Dyn => {}
            }
        }
    }

    fn other_pos(&mut self, pos: IdentPos, leaf: &ast::Ident) {
        let to = match pos {
            IdentPos::ExprKindSysCallName | IdentPos::StmtSysTaskCallName => DeferTo::Outside,
            IdentPos::ExprKindNamedArgFormal => DeferTo::S6,
            IdentPos::ExprKindMethodCallMethod | IdentPos::ArrayMethodWithExprMethod => DeferTo::S8,
            IdentPos::NetVarDeclClassType => DeferTo::S8,
            IdentPos::CastTargetNamed
            | IdentPos::CastTargetSigningParamShapeParam
            | IdentPos::NetVarDeclShapeParam
            | IdentPos::TfPortShapeParam => DeferTo::S9,
            IdentPos::StmtDisableTarget => DeferTo::S10,
            IdentPos::RandomizeWithExprName | IdentPos::StmtRandomizeWithName => DeferTo::S8,
            IdentPos::ExprKindPkgScopedPkg | IdentPos::ExprKindPkgScopedName => DeferTo::S9,
            _ => DeferTo::Outside,
        };
        self.defer(leaf, to);
    }

    /// An expression outside a body: its own name leaves, then its children.
    fn expr(&mut self, e: &ast::Expr, sc: usize) {
        if let ast::ExprKind::ArrayMethodWith(_) = &e.kind {
            // 7.12: a `with` clause outside a body opens a scope this tree does not model
            let saved = self.force;
            self.force = saved.or(Some(NameBind::Deferred(DeferTo::Unruled)));
            self.leaves(e, sc);
            self.force = saved;
            return;
        }
        self.leaves(e, sc);
    }

    /// `e`'s own name leaves, then its children.
    fn leaves(&mut self, e: &ast::Expr, sc: usize) {
        let mut leaves: Vec<(IdentPos, NameLeaf<'_>)> = Vec::new();
        e.for_each_name_leaf(|p, l| leaves.push((p, l)));
        for (pos, leaf) in leaves {
            match (pos, leaf) {
                (_, NameLeaf::Absent) => {}
                (IdentPos::ExprKindIdent, NameLeaf::Path(p)) => self.path_use(p, sc, true),
                (IdentPos::ExprKindCallName, NameLeaf::Path(p)) => {
                    let dotted = p.segments.len() > 1;
                    for (k, s) in p.segments.iter().enumerate() {
                        if k == 0 && !dotted {
                            self.defer(s, DeferTo::S6);
                        } else {
                            self.defer(s, DeferTo::S10);
                        }
                    }
                }
                (pos, NameLeaf::Ident(i)) => self.other_pos(pos, i),
                (pos, NameLeaf::Path(p)) => {
                    for s in &p.segments {
                        self.other_pos(pos, s);
                    }
                }
            }
        }
        e.for_each_child(|_, c| self.expr(c, sc));
    }

    fn lv_target(&mut self, lv: &ast::Lvalue, sc: usize) {
        match lv {
            ast::Lvalue::Ident(p) => self.path_use(p, sc, true),
            ast::Lvalue::BitSelect { base, index, .. } => {
                self.lv_target(base, sc);
                self.expr(index, sc);
            }
            ast::Lvalue::PartSelect { base, msb, lsb, .. } => {
                self.lv_target(base, sc);
                self.expr(msb, sc);
                self.expr(lsb, sc);
            }
            ast::Lvalue::IndexedPart {
                base,
                offset,
                width,
                ..
            } => {
                self.lv_target(base, sc);
                self.expr(offset, sc);
                self.expr(width, sc);
            }
            ast::Lvalue::Concat { parts, .. } => {
                for p in parts {
                    self.lv_target(p, sc);
                }
            }
            ast::Lvalue::Error(_) => {}
        }
    }

    /// A process / routine body through B1a: a body declaration binds by B1a's innermost-wins
    /// chain ; a use B1a answers `Outside` continues on the binder's chain from `sc`, the body's
    /// DECLARATION scope (23.9: a routine's free name is bound where the routine is declared).
    fn body(
        &mut self,
        r: &BodyDecls<'_>,
        sc: usize,
        root: (u32, u32),
        ports: &[ast::TfPort],
        top: &[ast::NetVarDecl],
    ) {
        let mut shapes: BTreeMap<ast::UseId, Shape> = BTreeMap::new();
        for p in ports {
            let ty = decl_ty(&p.dtype, p.shape_param.is_some());
            shapes.insert(p.name.id, shape_of(ty, &p.unpacked));
        }
        for d in top.iter().chain(r.block_decls()) {
            let ty = decl_ty(&d.dtype, d.shape_param.is_some());
            for n in &d.names {
                shapes.insert(n.name.id, shape_of(ty, &n.unpacked));
            }
        }
        let decls = r.decl_binds();
        let fun = decls.iter().any(|d| d.kind == NameKind::FunctionName);
        for d in &decls {
            let k = match d.kind {
                NameKind::EnumLabel => DKind::EnumLabel,
                NameKind::FunctionName | NameKind::TaskName => DKind::Routine,
                NameKind::BlockLabel | NameKind::ForkLabel => DKind::Label,
                NameKind::TypedefName => DKind::Typedef,
                NameKind::StructMember => DKind::Other,
                NameKind::WithIter
                | NameKind::DeclRoot
                | NameKind::DeclStmt
                | NameKind::SvaLocal
                | NameKind::TfPort => DKind::Var,
            };
            let sh = match k {
                DKind::EnumLabel => (DType::Integral, false),
                _ => shapes.get(&d.leaf.id).copied().unwrap_or(NO_SHAPE),
            };
            self.record(d.leaf, k, sh, d.at.unwrap_or(root));
            // an inlined task binds its formals alone, an inlined function its locals too
            if fun || matches!(d.kind, NameKind::TfPort | NameKind::WithIter) {
                self.m.mapped.insert(d.leaf.id.0);
            }
        }
        for u in r.bind_rows() {
            if u.value {
                self.mark_value(u.leaf);
            }
            let saved = self.force;
            if u.sva {
                self.force = saved.or(Some(NameBind::Deferred(DeferTo::S7)));
            }
            match u.bind {
                BodyBind::Decl(_, true) | BodyBind::Outside(true) => {
                    self.defer(u.leaf, DeferTo::S6)
                }
                // 13.4.1: the function's name inside it is the variable it returns
                BodyBind::Decl(Some((d, NameKind::FunctionName)), false) => {
                    self.set(u.leaf, NameBind::Implicit(d.id))
                }
                BodyBind::Decl(Some((d, _)), false) if d.id.is_numbered() => {
                    self.set(u.leaf, NameBind::Decl(d.id))
                }
                BodyBind::Decl(Some(_), false) => self.defer(u.leaf, DeferTo::Unruled),
                BodyBind::Decl(None, false) => self.defer(u.leaf, DeferTo::Outside),
                BodyBind::Outside(false) => {
                    let v = self.head(u.leaf, sc, u.dotted);
                    self.set(u.leaf, v)
                }
                BodyBind::NotRuled(Unruled::RandWith) => self.defer(u.leaf, DeferTo::S8),
                // B1a rules no use written before the declaration it meets ; a call sees the whole scope (26.3)
                BodyBind::NotRuled(Unruled::BeforeDecl) if u.value => {
                    let v = self.body_order(&u, &decls, root, sc);
                    self.set(u.leaf, v)
                }
                BodyBind::NotRuled(Unruled::BeforeDecl) => self.defer(u.leaf, DeferTo::S6),
                BodyBind::NotRuled(Unruled::NoClause) => self.defer(u.leaf, DeferTo::Unruled),
                BodyBind::Tail => self.defer(u.leaf, DeferTo::S10),
                BodyBind::DeclName => {}
                BodyBind::Other(pos) => self.other_pos(pos, u.leaf),
            }
            self.force = saved;
        }
    }
}
