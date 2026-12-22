//! PIN1 -- Q-PINFORM's difference form (PLAN-pinform C1 PF-CORE ; owner R10-7, R10-8), the one module every home test of
//! this crate prints its differences through, and the one neutral syn counter their evidence comes from.
//!
//! Every difference a home test prints is ONE line, TAB-separated, 10 fields:
//!   PIN1 <TAB> test <TAB> rule <TAB> class <TAB> kind <TAB> subject <TAB> evidence <TAB> old <TAB> new <TAB> rows
//! test     `<file stem>::<#[test] fn>` (the thread name libtest gives the test)
//! rule     the table / check (H6, HWRAP, HT-SURF:OUT-C, SURF_ROWS, HSR, N1, W5d, ...)
//! class    TABLE (a pinned data row) | AGG (a count over the rule's rows) | DERIVED (its constituents are its evidence) |
//!          RULED (an exit / allow-list row: a ruling, never re-pinned by evidence) | INPUT (a rule-input row) |
//!          CODE (a predicate: never re-pinnable)
//! kind     NEW | GONE | CHANGED | FAIL
//! subject  `src:<rel>::<item>` | `src:<rel>` (a file) | `src:*` (the crate) | `data:<file>#<section>` | `-` (CODE, AGG)
//! evidence `;`-joined `<POS>:<token>=<pre>-><post>` counted by syn inside the subject on the parent's tree (PIN_PRE_SRC) and
//!          on this tree ; `x` = the subject is absent on that side ; `?` = no parent tree given. POS: CALL (a call, method
//!          call, macro, or `x(` inside macro / attribute tokens ; never `x[` or `x {`) | FIELD (a field access) | PARAM (a fn /
//!          closure parameter or a struct field declaration) | VALUE (a one-segment path used as a value, not called) | WORD
//!          (any identifier, attribute and macro tokens included) | TYPE (a type path's last segment) | ATTR (an attribute's
//!          last path segment) | BODY (the subject's own syntax, layout-free: `h<FNV-1a of syn's Debug>`) ; `SUBJECT=a->b`
//!          (s present, x absent) ; for AGG `ROWS:<new>-<gone>`.
//! old/new  the pinned value (the parent's pin when PIN_OLD is set) / the census value ; `-` = absent
//! rows     the data row(s) compared, `<file>#<section>:<key>` ; `msg:<text>` (CODE) ; `refused:<rule> (<why>)` (CODE: a
//!          comparison the test skipped, see `refused`) ; `-` when the pin is in no data file
//! A failing home test's panic message is `<name>: <n> difference(s):` and exactly its n PIN1 lines.
//!
//! Data routing: `roles.tsv` beside this file names the role of every section of every data file the home tests read, per
//! reader (PIN | INPUT | RULED | SPLIT:<cols> | FIXTURE ; CODEPIN / VOCAB for the in-code consts) ; `routed` reads by it.
//! Environment (all unset in the ordinary run, which then reads this tree's own copies): PIN_OLD (the parent's tests dir),
//! PIN_CUR (this commit's tests dir), PIN_PRE_SRC (the parent's src: the evidence's left side), PIN_SRC (the census root:
//! the gate's pass 2 points it at the parent's `crates/elaborate/src`, so every line it prints is made by this commit's rules).
#![allow(dead_code)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

pub fn test_name() -> String {
    std::thread::current().name().unwrap_or("?").to_string()
}

pub fn clean(s: &str) -> String {
    s.replace(['\t', '\n'], " ")
}

#[allow(clippy::too_many_arguments)]
pub fn line(
    stem: &str,
    rule: &str,
    class: &str,
    kind: &str,
    subject: &str,
    evidence: &str,
    old: &str,
    new: &str,
    rows: &str,
) -> String {
    format!(
        "PIN1\t{stem}::{}\t{}\t{class}\t{kind}\t{}\t{}\t{}\t{}\t{}",
        test_name(),
        clean(rule),
        clean(subject),
        clean(evidence),
        clean(old),
        clean(new),
        clean(rows)
    )
}

/// A comparison a reader skipped (its rule refuses the source it was given: the parent's src in pass 2, or a form it cannot
/// read) is never silent: one CODE line whose rows are `refused:<rule> (<why>)` (the gate's F9 reads it: a refusal pass 1 lacks
/// makes pass 2 blind for that test).
pub fn refused(stem: &str, rule: &str, why: &str) -> String {
    line(
        stem,
        rule,
        "CODE",
        "FAIL",
        "-",
        "-",
        "-",
        "-",
        &format!("refused:{rule} ({why})"),
    )
}

/// The census root every home test reads: `$PIN_SRC` (the gate's pass 2: the parent's `crates/elaborate/src`) else this
/// crate's `src` (PLAN-pinform C2).
pub fn src_root() -> PathBuf {
    match std::env::var("PIN_SRC") {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
    }
}

/// The workspace `src_root()` is `crates/elaborate/src` of (the readers of other crates' sources and manifests read there,
/// so pass 2 reads the parent's workspace whole) ; a `$PIN_SRC` that is not `<workspace>/crates/elaborate/src` panics.
pub fn workspace_root() -> PathBuf {
    let src = src_root();
    let root = src
        .join("../../..")
        .canonicalize()
        .unwrap_or_else(|e| panic!("pinform: no workspace above {}: {e}", src.display()));
    let back = root.join("crates/elaborate/src").canonicalize().ok();
    assert!(
        back.is_some() && back == src.canonicalize().ok(),
        "pinform: {} is not <workspace>/crates/elaborate/src",
        src.display()
    );
    root
}

pub fn pre_root() -> Option<PathBuf> {
    match std::env::var("PIN_PRE_SRC") {
        Ok(p) if !p.is_empty() => Some(PathBuf::from(p)),
        _ => None,
    }
}

fn cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && matches!(&a.meta, syn::Meta::List(l) if { let s = l.tokens.to_string(); s.contains("test") && !s.contains("not") })
    })
}

/// One fn-like item of a file: its scope_home qual (enclosing fns joined by `::`, a method by its own name, `#n` for the
/// n-th of one key), its impl type, and the syntax to count in.
pub enum Node<'a> {
    Fn(&'a syn::ItemFn),
    Method(&'a syn::ImplItemFn),
    TraitFn(&'a syn::TraitItemFn),
}

struct Collect<'a> {
    stack: Vec<String>,
    ty: Vec<Option<String>>,
    out: Vec<(String, Option<String>, Node<'a>)>,
}

fn ty_name(t: &syn::Type) -> Option<String> {
    match t {
        syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        syn::Type::Reference(r) => ty_name(&r.elem),
        _ => None,
    }
}

impl<'a> Collect<'a> {
    fn items(&mut self, items: &'a [syn::Item]) {
        for it in items {
            self.item(it);
        }
    }
    fn item(&mut self, it: &'a syn::Item) {
        match it {
            syn::Item::Fn(f) if !cfg_test(&f.attrs) => {
                let q = self.qual(&f.sig.ident.to_string());
                self.out.push((q, None, Node::Fn(f)));
                self.stack.push(f.sig.ident.to_string());
                self.block(&f.block);
                self.stack.pop();
            }
            syn::Item::Impl(i) if !cfg_test(&i.attrs) => {
                let t = ty_name(&i.self_ty);
                for ii in &i.items {
                    if let syn::ImplItem::Fn(m) = ii {
                        if cfg_test(&m.attrs) {
                            continue;
                        }
                        let q = self.qual(&m.sig.ident.to_string());
                        self.out.push((q, t.clone(), Node::Method(m)));
                        self.stack.push(m.sig.ident.to_string());
                        self.block(&m.block);
                        self.stack.pop();
                    }
                }
            }
            syn::Item::Trait(t) if !cfg_test(&t.attrs) => {
                for ti in &t.items {
                    if let syn::TraitItem::Fn(m) = ti {
                        let q = self.qual(&m.sig.ident.to_string());
                        self.out
                            .push((q, Some(t.ident.to_string()), Node::TraitFn(m)));
                        if let Some(b) = &m.default {
                            self.stack.push(m.sig.ident.to_string());
                            self.block(b);
                            self.stack.pop();
                        }
                    }
                }
            }
            syn::Item::Mod(m) if !cfg_test(&m.attrs) => {
                if let Some((_, its)) = &m.content {
                    self.items(its);
                }
            }
            _ => {}
        }
    }
    fn qual(&self, name: &str) -> String {
        let mut v = self.stack.clone();
        v.push(name.to_string());
        v.join("::")
    }
    fn block(&mut self, b: &'a syn::Block) {
        let mut bv = BlockItems { found: Vec::new() };
        bv.visit_block(b);
        for it in bv.found {
            self.item(it);
        }
    }
}

/// the items declared inside a block (nested fns / impls), not descending into them
struct BlockItems<'a> {
    found: Vec<&'a syn::Item>,
}
impl<'a> Visit<'a> for BlockItems<'a> {
    fn visit_item(&mut self, i: &'a syn::Item) {
        self.found.push(i);
    }
}

/// the fn of `item` in `file` (scope_home's qual ; or `Type::method` ; `#n` = the n-th) ; for a struct / enum / union the item
pub enum Subject<'a> {
    Node(Node<'a>),
    Item(&'a syn::Item),
    File(&'a syn::File),
}

fn item_ident(it: &syn::Item) -> Option<&proc_macro2::Ident> {
    match it {
        syn::Item::Struct(x) => Some(&x.ident),
        syn::Item::Enum(x) => Some(&x.ident),
        syn::Item::Union(x) => Some(&x.ident),
        syn::Item::Type(x) => Some(&x.ident),
        syn::Item::Trait(x) => Some(&x.ident),
        syn::Item::Const(x) => Some(&x.ident),
        syn::Item::Static(x) => Some(&x.ident),
        syn::Item::Macro(x) => x.ident.as_ref(),
        _ => None,
    }
}

fn find_item<'a>(items: &'a [syn::Item], name: &str) -> Option<&'a syn::Item> {
    for it in items {
        if item_ident(it).is_some_and(|i| i == name) {
            return Some(it);
        }
        if let syn::Item::Mod(m) = it {
            if let Some((_, its)) = &m.content {
                if let Some(x) = find_item(its, name) {
                    return Some(x);
                }
            }
        }
    }
    None
}

pub fn find<'a>(file: &'a syn::File, item: Option<&str>) -> Option<Subject<'a>> {
    let Some(item) = item else {
        return Some(Subject::File(file));
    };
    let (base, nth) = match item.rsplit_once('#') {
        Some((b, n)) if n.chars().all(|c| c.is_ascii_digit()) => {
            (b, n.parse::<usize>().unwrap_or(1))
        }
        _ => (item, 1),
    };
    let mut c = Collect {
        stack: Vec::new(),
        ty: Vec::new(),
        out: Vec::new(),
    };
    c.items(&file.items);
    let hits: Vec<_> = c.out.iter().filter(|(q, _, _)| q == base).collect();
    if hits.len() >= nth {
        return Some(Subject::Node(clone_node(&hits[nth - 1].2)));
    }
    if let Some((ty, m)) = base.rsplit_once("::") {
        let ty = ty.rsplit("::").next().unwrap_or(ty);
        let hits: Vec<_> = c
            .out
            .iter()
            .filter(|(q, t, _)| q.rsplit("::").next() == Some(m) && t.as_deref() == Some(ty))
            .collect();
        if hits.len() >= nth {
            return Some(Subject::Node(clone_node(&hits[nth - 1].2)));
        }
    }
    find_item(&file.items, base).map(Subject::Item)
}

fn clone_node<'a>(n: &Node<'a>) -> Node<'a> {
    match n {
        Node::Fn(f) => Node::Fn(f),
        Node::Method(m) => Node::Method(m),
        Node::TraitFn(t) => Node::TraitFn(t),
    }
}

/// typed counts inside one subject
#[derive(Default)]
pub struct Counts {
    pub call: BTreeMap<String, usize>,
    pub field: BTreeMap<String, usize>,
    pub param: BTreeMap<String, usize>,
    pub value: BTreeMap<String, usize>,
    pub word: BTreeMap<String, usize>,
    pub ty: BTreeMap<String, usize>,
    pub attr: BTreeMap<String, usize>,
    pub body: u64,
}

struct Counter<'c> {
    c: &'c mut Counts,
    nested: bool,
    depth: usize,
}

fn bump(m: &mut BTreeMap<String, usize>, k: String) {
    *m.entry(k).or_default() += 1;
}

impl<'a> Visit<'a> for Counter<'_> {
    fn visit_expr_call(&mut self, e: &'a syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            if let Some(s) = p.path.segments.last() {
                bump(&mut self.c.call, s.ident.to_string());
            }
            for seg in &p.path.segments {
                bump(&mut self.c.word, seg.ident.to_string());
            }
            for a in &e.args {
                self.visit_expr(a);
            }
            return;
        }
        visit::visit_expr_call(self, e);
    }
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        bump(&mut self.c.call, e.method.to_string());
        visit::visit_expr_method_call(self, e);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        if let Some(s) = m.path.segments.last() {
            bump(&mut self.c.call, s.ident.to_string());
        }
        // a macro's tokens: identifiers count as WORD ; `x(` inside as CALL (the token form)
        let toks: Vec<proc_macro2::TokenTree> = m.tokens.clone().into_iter().collect();
        self.macro_tokens(&toks);
        visit::visit_macro(self, m);
    }
    fn visit_expr_field(&mut self, e: &'a syn::ExprField) {
        if let syn::Member::Named(i) = &e.member {
            bump(&mut self.c.field, i.to_string());
        }
        visit::visit_expr_field(self, e);
    }
    fn visit_expr_path(&mut self, e: &'a syn::ExprPath) {
        if e.path.segments.len() == 1 && e.qself.is_none() {
            bump(&mut self.c.value, e.path.segments[0].ident.to_string());
        }
        visit::visit_expr_path(self, e);
    }
    fn visit_fn_arg(&mut self, a: &'a syn::FnArg) {
        if let syn::FnArg::Typed(t) = a {
            if let syn::Pat::Ident(i) = &*t.pat {
                bump(&mut self.c.param, i.ident.to_string());
            }
        }
        visit::visit_fn_arg(self, a);
    }
    fn visit_expr_closure(&mut self, e: &'a syn::ExprClosure) {
        for p in &e.inputs {
            let p = if let syn::Pat::Type(t) = p {
                &*t.pat
            } else {
                p
            };
            if let syn::Pat::Ident(i) = p {
                bump(&mut self.c.param, i.ident.to_string());
            }
        }
        visit::visit_expr_closure(self, e);
    }
    fn visit_field(&mut self, f: &'a syn::Field) {
        if let Some(i) = &f.ident {
            bump(&mut self.c.param, i.to_string());
        }
        visit::visit_field(self, f);
    }
    fn visit_type_path(&mut self, t: &'a syn::TypePath) {
        if let Some(s) = t.path.segments.last() {
            bump(&mut self.c.ty, s.ident.to_string());
        }
        visit::visit_type_path(self, t);
    }
    fn visit_attribute(&mut self, a: &'a syn::Attribute) {
        if let Some(s) = a.path().segments.last() {
            bump(&mut self.c.attr, s.ident.to_string());
        }
        if let syn::Meta::List(l) = &a.meta {
            let toks: Vec<proc_macro2::TokenTree> = l.tokens.clone().into_iter().collect();
            self.macro_tokens(&toks);
        }
        visit::visit_attribute(self, a);
    }
    fn visit_ident(&mut self, i: &'a proc_macro2::Ident) {
        bump(&mut self.c.word, i.to_string());
    }
    fn visit_item(&mut self, i: &'a syn::Item) {
        // a nested fn is its own subject (scope_home's qual `outer::inner`): not counted in the outer
        if self.nested && self.depth > 0 && matches!(i, syn::Item::Fn(_)) {
            return;
        }
        self.depth += 1;
        visit::visit_item(self, i);
        self.depth -= 1;
    }
}

impl Counter<'_> {
    fn macro_tokens(&mut self, toks: &[proc_macro2::TokenTree]) {
        for (k, t) in toks.iter().enumerate() {
            match t {
                proc_macro2::TokenTree::Ident(i) => {
                    bump(&mut self.c.word, i.to_string());
                    if let Some(proc_macro2::TokenTree::Group(g)) = toks.get(k + 1) {
                        if g.delimiter() == proc_macro2::Delimiter::Parenthesis {
                            bump(&mut self.c.call, i.to_string());
                        }
                    }
                }
                proc_macro2::TokenTree::Group(g) => {
                    let inner: Vec<_> = g.stream().into_iter().collect();
                    self.macro_tokens(&inner);
                }
                _ => {}
            }
        }
    }
}

fn hash_str(s: &str) -> u64 {
    // FNV-1a: stable across runs and builds
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn counts_of(s: &Subject<'_>, text: &str) -> Counts {
    let mut c = Counts::default();
    {
        let mut v = Counter {
            c: &mut c,
            nested: true,
            depth: 0,
        };
        match s {
            Subject::Node(Node::Fn(f)) => {
                v.depth = 1;
                v.visit_signature(&f.sig);
                v.visit_block(&f.block);
            }
            Subject::Node(Node::Method(m)) => {
                v.depth = 1;
                v.visit_signature(&m.sig);
                v.visit_block(&m.block);
            }
            Subject::Node(Node::TraitFn(m)) => {
                v.depth = 1;
                v.visit_signature(&m.sig);
                if let Some(b) = &m.default {
                    v.visit_block(b);
                }
            }
            Subject::Item(it) => v.visit_item(it),
            Subject::File(f) => {
                v.nested = false;
                v.visit_file(f);
            }
        }
    }
    // BODY: the subject's syntax as syn's Debug (extra-traits), spans excluded -> layout-free
    let dbg = match s {
        Subject::Node(Node::Fn(f)) => format!("{:?}{:?}", f.sig, f.block),
        Subject::Node(Node::Method(m)) => format!("{:?}{:?}", m.sig, m.block),
        Subject::Node(Node::TraitFn(m)) => format!("{:?}{:?}", m.sig, m.default),
        Subject::Item(it) => format!("{it:?}"),
        Subject::File(_) => text.to_string(),
    };
    c.body = hash_str(&dbg);
    c
}

/// one file's text and parse ; None = unreadable or unparsable
type Parsed = Option<std::rc::Rc<(String, syn::File)>>;

thread_local! {
    static PARSED: std::cell::RefCell<BTreeMap<PathBuf, Parsed>> =
        const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// a file's parse, cached per path (per thread: syn's trees are not Send)
pub fn parse(root: &Path, rel: &str) -> Parsed {
    let p = root.join(rel);
    if let Some(hit) = PARSED.with(|m| m.borrow().get(&p).cloned()) {
        return hit;
    }
    let got = std::fs::read_to_string(&p).ok().and_then(|text| {
        syn::parse_file(&text)
            .ok()
            .map(|f| std::rc::Rc::new((text, f)))
    });
    PARSED.with(|m| m.borrow_mut().insert(p, got.clone()));
    got
}

/// the rel path of the first file under `root` (sorted) that holds `item` ; None when no file does
pub fn item_file(root: &Path, item: &str) -> Option<String> {
    let mut files = Vec::new();
    rs_all(root, &mut files);
    for p in files {
        let rel = p.strip_prefix(root).ok()?.to_string_lossy().to_string();
        if let Some(rc) = parse(root, &rel) {
            if find(&rc.1, Some(item)).is_some() {
                return Some(rel);
            }
        }
    }
    None
}

pub fn get(c: &Counts, pos: &str, tok: &str) -> usize {
    let m = match pos {
        "CALL" => &c.call,
        "FIELD" => &c.field,
        "PARAM" => &c.param,
        "VALUE" => &c.value,
        "WORD" => &c.word,
        "TYPE" => &c.ty,
        "ATTR" => &c.attr,
        _ => return 0,
    };
    m.get(tok).copied().unwrap_or(0)
}

/// the counts of one subject on a root: None = the subject is absent there
pub fn subject_counts(root: &Path, rel: &str, item: Option<&str>) -> Option<Counts> {
    if rel == "*" {
        // the whole crate: every file's counts summed
        let mut files = Vec::new();
        rs_all(root, &mut files);
        let mut sum = Counts::default();
        for p in files {
            let rel = p.strip_prefix(root).ok()?.to_string_lossy().to_string();
            if let Some(c) = subject_counts(root, &rel, None) {
                for (a, b) in [
                    (&mut sum.call, &c.call),
                    (&mut sum.field, &c.field),
                    (&mut sum.param, &c.param),
                    (&mut sum.value, &c.value),
                    (&mut sum.word, &c.word),
                    (&mut sum.ty, &c.ty),
                    (&mut sum.attr, &c.attr),
                ] {
                    for (k, v) in b {
                        *a.entry(k.clone()).or_default() += v;
                    }
                }
            }
        }
        return Some(sum);
    }
    let rc = parse(root, rel)?;
    let s = find(&rc.1, item)?;
    Some(counts_of(&s, &rc.0))
}

/// `<POS>:<tok>=<pre>-><post>` for each (pos, tok) ; BODY gives `BODY:h<pre>->h<post>`
pub fn evidence(post_root: &Path, rel: &str, item: Option<&str>, items: &[(&str, &str)]) -> String {
    let post = subject_counts(post_root, rel, item);
    let pre_root = pre_root();
    let pre = pre_root.as_ref().map(|r| subject_counts(r, rel, item));
    let side = |c: &Option<Counts>, pos: &str, tok: &str| -> String {
        match c {
            None => "x".into(),
            Some(c) if pos == "BODY" => format!("h{:x}", c.body),
            Some(c) => get(c, pos, tok).to_string(),
        }
    };
    let mut out = Vec::new();
    for (pos, tok) in items {
        if *pos == "SUBJECT" {
            let a = match &pre {
                None => "?",
                Some(None) => "x",
                Some(Some(_)) => "s",
            };
            out.push(format!(
                "SUBJECT={a}->{}",
                if post.is_none() { "x" } else { "s" }
            ));
            continue;
        }
        let a = match &pre {
            None => "?".to_string(),
            Some(p) => side(p, pos, tok),
        };
        let b = side(&post, pos, tok);
        out.push(if *pos == "BODY" {
            format!("BODY:{tok}={a}->{b}")
        } else {
            format!("{pos}:{tok}={a}->{b}")
        });
    }
    if out.is_empty() {
        let a = match &pre {
            None => "?",
            Some(None) => "x",
            Some(Some(_)) => "s",
        };
        let b = if post.is_none() { "x" } else { "s" };
        out.push(format!("SUBJECT={a}->{b}"));
    }
    out.join(";")
}

fn rs_all(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            rs_all(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// the rows of section `name` in a `== NAME` data text (header and `#` lines left out)
pub fn section_rows(data: &str, name: &str) -> Vec<String> {
    let open = format!("== {name}");
    let mut it = data.lines().skip_while(|l| l.trim_end() != open);
    if it.next().is_none() {
        return Vec::new();
    }
    it.take_while(|l| !l.starts_with("== "))
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .skip(1)
        .map(|l| l.trim_end().to_string())
        .collect()
}

/// this tree's own rows of a section, whatever its role: for what is written by hand in a pinned table and steers another table's census
/// (H5's code decides which fields H5_V holds ; the names W4_ORDER watches) -- never for a value a census compares
pub fn cur_rows(file: &str, section: &str) -> Vec<Vec<String>> {
    assert!(
        has_section(cur_text(file), section),
        "pinform: {file} has no section `{section}`, and its rows are still read"
    );
    section_rows(cur_text(file), section)
        .iter()
        .map(|r| r.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

/// the rows of `file#section` read through `routed` (PLAN-pinform C5: a pin moved out of a test's code is read back by this),
/// PF-DATA v1's inverse: the header and `#` / blank lines left out, each row split at TAB, every cell trimmed
pub fn data_rows(file: &str, section: &str, reader: &str) -> Vec<Vec<String>> {
    section_rows(routed(file, section, reader), section)
        .iter()
        .map(|r| r.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

// ---------------------------------------------------------------- fold 1 (premise round 1 B4 / B5a): ONE role file
/// tests/pinform/roles.tsv: every section of every data file the home tests read, its role per reader (PIN | INPUT | RULED |
/// SPLIT:<cols> | FIXTURE ; CODEPIN / VOCAB for in-code consts ; a PIN may carry a form, PIN:COUNT / PIN:ORDER / PIN:LABEL=<cols>). Read by `routed` (every data read), `input_lines` (every
/// pin_inputs_<file> test) and the gate's F8 (pfgate.py --roles) -- no hand copy anywhere else.
pub const ROLES: &str = include_str!("roles.tsv");

/// the role of `file#section` for `reader`: the most specific row wins ((section, reader) > (section, *) > (*, reader) >
/// (*, *)) ; no row -> panic (fail-closed: the role file names every section, F1 prints the unformed failure)
pub fn role(file: &str, section: &str, reader: &str) -> String {
    let mut best: Option<(u8, String)> = None;
    for l in ROLES.lines() {
        if l.starts_with('#') || l.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 4 || c[0] != file {
            continue;
        }
        let s = if c[1] == section {
            2
        } else if c[1] == "*" {
            0
        } else {
            continue;
        };
        let r = if c[2] == reader {
            1
        } else if c[2] == "*" {
            0
        } else {
            continue;
        };
        if best.as_ref().is_none_or(|(b, _)| s + r > *b) {
            best = Some((s + r, c[3].to_string()));
        }
    }
    let r = best.map(|b| b.1).unwrap_or_else(|| {
        panic!("pinform/roles.tsv names no role for {file}#{section} (reader {reader})")
    });
    // a role's forms (PLAN-pinform C5, C8) ; any other suffix is no role (fail-closed)
    let cols = |c: &str| !c.is_empty() && c.split(',').all(|x| x.parse::<usize>().is_ok());
    let hand = |f: &str| {
        f.strip_prefix("LABEL=").is_some_and(cols)
            || f.strip_prefix("HAND=")
                .and_then(|h| h.split_once('='))
                .is_some_and(|(c, w)| c.parse::<usize>().is_ok() && !w.is_empty())
    };
    let ok = match r.split_once(':') {
        Some(("PIN", f)) => f == "COUNT" || f == "ORDER" || f.split(':').all(hand),
        Some(("SPLIT", f)) => {
            let mut f = f.split(':');
            f.next().is_some_and(cols) && f.all(hand)
        }
        _ => true,
    };
    assert!(
        ok,
        "pinform/roles.tsv: role {r} of {file}#{section} is no role (PIN[:COUNT | :ORDER] | SPLIT:<cols>, then :LABEL=<cols> :HAND=<col>=<word>)"
    );
    r
}

/// the key columns of a SPLIT role
fn split_cols(role: &str) -> Option<Vec<usize>> {
    let c = role.strip_prefix("SPLIT:")?.split(':').next()?;
    Some(c.split(',').filter_map(|x| x.parse().ok()).collect())
}

/// a role read as PIN: `PIN` and its forms (`role` refuses any other)
pub fn is_pin(role: &str) -> bool {
    role == "PIN" || role.starts_with("PIN:")
}

/// `$<env>/<file>` (else the tree's tests dir), read once ; None when the file does not exist there
pub fn env_text(env: &str, file: &str) -> Option<&'static str> {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<BTreeMap<String, Option<&'static str>>>> = OnceLock::new();
    let dir = match std::env::var(env) {
        Ok(d) if !d.is_empty() => d,
        _ => format!("{}/tests", env!("CARGO_MANIFEST_DIR")),
    };
    let p = format!("{dir}/{file}");
    let mut g = CACHE
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap();
    if let Some(s) = g.get(&p) {
        return *s;
    }
    let s: Option<&'static str> = std::fs::read_to_string(&p)
        .ok()
        .map(|s| &*Box::leak(s.into_boxed_str()));
    g.insert(p, s);
    s
}

pub fn has_section(text: &str, name: &str) -> bool {
    let open = format!("== {name}");
    text.lines().any(|l| l.trim_end() == open)
}

fn cur_text(file: &str) -> &'static str {
    env_text("PIN_CUR", file)
        .unwrap_or_else(|| panic!("pinform: {file} not found under $PIN_CUR / the tests dir"))
}

/// the text a reader parses `file#section` from (`section` `*` / `-`: the whole file), routed by the role file:
///   PIN      (and its forms) the parent's copy ($PIN_OLD) ; a file or a section the parent lacks falls back to this tree's copy (B5a:
///            PF_NEWFILE / PF_NEWSECTION, printed by pin_inputs_<file> as RULED and judged by F4 + F8's moved-pin equality)
///   INPUT | RULED | FIXTURE  this tree's copy ($PIN_CUR)
///   SPLIT:<cols>  this tree's key set, each key's row taken from the parent's copy when the parent has that key
/// With PIN_OLD / PIN_CUR unset both copies are the tree's own (the ordinary run is unchanged).
pub fn routed(file: &str, section: &str, reader: &str) -> &'static str {
    let r = role(file, section, reader);
    // a section no copy has: the check that read it leaves with it (owner R10-13 Q3) -- compared with nothing, it would only look green
    let has = |v: &str| env_text(v, file).is_some_and(|t| has_section(t, section));
    assert!(
        matches!(section, "*" | "-") || has("PIN_CUR") || is_pin(&r) && has("PIN_OLD"),
        "pinform: {file} has no section `{section}`, and {reader} still reads it"
    );
    if is_pin(&r) {
        return match env_text("PIN_OLD", file) {
            Some(own)
                if section == "*"
                    || section == "-"
                    || has_section(own, section)
                    || !has_section(cur_text(file), section) =>
            {
                own
            }
            _ => cur_text(file),
        };
    }
    if let Some(cols) = split_cols(&r) {
        return split_text(file, section, &cols);
    }
    if matches!(r.as_str(), "INPUT" | "RULED" | "FIXTURE") {
        return cur_text(file);
    }
    panic!("pinform/roles.tsv: role {r} of {file}#{section} is not a data role")
}

/// the raw lines of section `name` (its `#` notes and header kept, as the readers parse them)
fn section_block(text: &str, name: &str) -> Vec<String> {
    let open = format!("== {name}");
    text.lines()
        .skip_while(|l| l.trim_end() != open)
        .skip(1)
        .take_while(|l| !l.starts_with("== "))
        .map(|l| l.to_string())
        .collect()
}

fn split_key(row: &str, cols: &[usize]) -> String {
    let c: Vec<&str> = row.split('\t').map(|x| x.trim()).collect();
    cols.iter()
        .map(|i| c.get(*i).copied().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\t")
}

fn split_text(file: &str, section: &str, cols: &[usize]) -> &'static str {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<BTreeMap<String, &'static str>>> = OnceLock::new();
    let k = format!("{file}#{section}");
    if let Some(s) = CACHE
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap()
        .get(&k)
    {
        return s;
    }
    let cur = section_block(cur_text(file), section);
    let own: BTreeMap<String, String> = match env_text("PIN_OLD", file) {
        Some(o) => section_block(o, section)
            .into_iter()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .skip(1)
            .map(|l| (split_key(&l, cols), l))
            .collect(),
        None => BTreeMap::new(),
    };
    let mut out = vec![format!("== {section}")];
    let mut header = true;
    for l in cur {
        if l.starts_with('#') || l.trim().is_empty() {
            out.push(l);
        } else if header {
            header = false;
            out.push(l);
        } else {
            out.push(own.get(&split_key(&l, cols)).cloned().unwrap_or(l));
        }
    }
    let s: &'static str = Box::leak(out.join("\n").into_boxed_str());
    CACHE
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap()
        .insert(k, s);
    s
}

fn sections_of(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("== "))
        .map(|s| s.trim().to_string())
        .collect()
}

/// INPUT lines of one data file (the pin_inputs_<file> test): with $PIN_OLD set, every row this tree changed in a section
/// whose role (for `reader`) is INPUT (class INPUT) or RULED (class RULED), every key a SPLIT section added or dropped (INPUT),
/// and one RULED line per section (PF_NEWSECTION) or file (PF_NEWFILE) the parent lacks (B5a: EXPECT cites the plan unit, F8
/// claims the rows by pf_moved_pins.py's equality). No difference when $PIN_OLD is unset.
pub fn input_lines(stem: &str, file: &str, reader: &str, src: &Path) -> Vec<String> {
    if std::env::var("PIN_OLD")
        .ok()
        .filter(|d| !d.is_empty())
        .is_none()
    {
        return Vec::new();
    }
    let cur = cur_text(file);
    let Some(old) = env_text("PIN_OLD", file) else {
        return vec![line(
            stem,
            "PF_NEWFILE",
            "RULED",
            "NEW",
            &format!("data:{file}"),
            "-",
            "-",
            file,
            file,
        )];
    };
    let mut out = Vec::new();
    let old_secs = sections_of(old);
    let mut names = sections_of(cur);
    for s in &old_secs {
        if !names.contains(s) {
            names.push(s.clone());
        }
    }
    for name in &names {
        if !old_secs.contains(name) {
            out.push(line(
                stem,
                "PF_NEWSECTION",
                "RULED",
                "NEW",
                &format!("data:{file}#{name}"),
                "-",
                "-",
                name,
                &format!("{file}#{name}"),
            ));
            continue;
        }
        let r = role(file, name, reader);
        let (class, key_cols): (&str, Option<Vec<usize>>) = match r.as_str() {
            "INPUT" => ("INPUT", None),
            "RULED" => ("RULED", None),
            x => match split_cols(x) {
                Some(c) => ("INPUT", Some(c)),
                None => continue,
            },
        };
        let a = section_rows(old, name);
        let b = section_rows(cur, name);
        let mut ca: BTreeMap<String, i64> = BTreeMap::new();
        match &key_cols {
            None => {
                for r in &a {
                    *ca.entry(r.clone()).or_default() -= 1;
                }
                for r in &b {
                    *ca.entry(r.clone()).or_default() += 1;
                }
            }
            Some(cols) => {
                // a SPLIT section: only its key set is an input ; the row printed is the side that holds the key
                let ka: BTreeMap<String, &String> =
                    a.iter().map(|r| (split_key(r, cols), r)).collect();
                let kb: BTreeMap<String, &String> =
                    b.iter().map(|r| (split_key(r, cols), r)).collect();
                for (k, r) in &ka {
                    if !kb.contains_key(k) {
                        ca.insert((*r).clone(), -1);
                    }
                }
                for (k, r) in &kb {
                    if !ka.contains_key(k) {
                        ca.insert((*r).clone(), 1);
                    }
                }
            }
        }
        for (row, d) in ca {
            if d == 0 {
                continue;
            }
            let kind = if d > 0 { "NEW" } else { "GONE" };
            // the row's subject: the first column naming an item of the crate (this tree's, else the parent's)
            let mut subject = format!("data:{file}#{name}");
            let mut ev = "-".to_string();
            let is_word = |x: &str| {
                !x.is_empty()
                    && x.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                    && x.chars()
                        .next()
                        .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
            };
            for col in row.split('\t') {
                let c = col.trim();
                if c.is_empty() || c == "-" || c.contains(' ') {
                    continue;
                }
                let f = item_file(src, c).or_else(|| pre_root().and_then(|r| item_file(&r, c)));
                if let Some(f) = f {
                    let words: Vec<String> = row
                        .split('\t')
                        .map(|x| x.trim())
                        .filter(|x| {
                            *x != c
                                && !x.is_empty()
                                && x.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                                && x.chars()
                                    .next()
                                    .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
                        })
                        .map(|x| x.to_string())
                        .collect();
                    let mut items: Vec<(&str, &str)> = vec![("SUBJECT", "")];
                    for w in &words {
                        items.push(("WORD", w.as_str()));
                    }
                    ev = evidence(src, &f, Some(c), &items);
                    subject = format!("src:{f}::{c}");
                    break;
                }
            }
            if subject.starts_with("data:") {
                // no column names an item: the subject is the crate, each identifier column a WORD counted crate-wide (C2)
                let words: Vec<&str> = row
                    .split('\t')
                    .map(|x| x.trim())
                    .filter(|x| is_word(x))
                    .collect();
                if !words.is_empty() {
                    let items: Vec<(&str, &str)> = words.iter().map(|w| ("WORD", *w)).collect();
                    ev = evidence(src, "*", None, &items);
                    subject = "src:*".to_string();
                }
            }
            out.push(line(
                stem,
                name,
                class,
                kind,
                &subject,
                &ev,
                if d < 0 { &row } else { "-" },
                if d > 0 { &row } else { "-" },
                &format!("{file}#{name}:{}", row.replace('\t', " · ")),
            ));
        }
    }
    out
}

/// B5a's fallback, checked in the commit's own binary: every section this tree adds over the parent reads, through `routed`,
/// exactly this tree's rows (a CODE line per section that does not -- the fallback is rule code)
pub fn newsection_fallback_lines(stem: &str, file: &str, reader: &str) -> Vec<String> {
    let (Some(old), Some(cur)) = (env_text("PIN_OLD", file), env_text("PIN_CUR", file)) else {
        return Vec::new();
    };
    if std::env::var("PIN_OLD")
        .ok()
        .filter(|d| !d.is_empty())
        .is_none()
    {
        return Vec::new();
    }
    let mut out = Vec::new();
    for name in sections_of(cur) {
        if has_section(old, &name) || !is_pin(&role(file, &name, reader)) {
            continue;
        }
        if section_rows(routed(file, &name, reader), &name) != section_rows(cur, &name) {
            out.push(line(
                stem,
                "PF_NEWSECTION",
                "CODE",
                "FAIL",
                "-",
                "-",
                "-",
                "-",
                &format!("msg:the fallback of {file}#{name} does not read this tree's rows"),
            ));
        }
    }
    out
}
