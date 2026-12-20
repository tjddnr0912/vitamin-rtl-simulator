//! §5.2 Q-SCOPEBIND B1-0, HT-AST: the home test of hdl-ast's shape as the scoped-set certifies read it.
//!
//! From `crates/hdl-ast/src/lib.rs` by syn: the type graph (a field's child types are the lib.rs types and `String` its type
//! names, `Box` transparent) ; the types reachable from the three root structs not through an identifier holder ; the rule
//! R-DECL over every reachable identifier field ; the descent types (a reachable type that holds such a field or reaches one) ;
//! the local paths from each boundary to each declared-name and label holder ; and the statement routes (every path of field
//! edges from `Stmt` or a root to a nested `Stmt` through no other `Stmt`). Each is compared with a section of
//! `scope_home.tables` (its `AST_*` sections) COPIED from the static columns of the grounding's tables (T1_decl_holders, T2_ident_positions,
//! T2_descent_types, T3_stmt_edges), never typed: red, with no design, when hdl-ast gains a key, a position, a descent type
//! or a route. a1 (hygiene) and a2 (serde) hold what the serde side's "enters every field" rests on.
//!
//! RULE R-DECL: DECL = a field `name` of type `Ident` on a struct, or a field `iter_var` ; LABEL = a field `label` of type
//! `Option<Ident>` on an enum variant ; USE = every other `Ident` / `HierPath` field ; STRING = a `String` field.
//!
//! NOT SEEN (REVIEW-ONLY): a type reached through a macro or a type alias (a1 holds both at 0) ; a field whose serde form
//! differs from its Rust form (a2 holds the serde attributes at 0, but the ONE it admits: Q-NAMERES S1's
//! `#[serde(skip, default = "UseId::unnumbered")]` on `Ident.id`, the occurrence id, which is off the wire — serde enters
//! every other field, and the id carries no name).

/// a2's one admitted serde attribute (Q-NAMERES S1, owner R8-3 (a)): (struct, field, the attribute's tokens).
const A2_ADMITTED: (&str, &str, &str) = (
    "Ident",
    "id",
    "serde skip , default = \"UseId::unnumbered\"",
);

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};

mod pinform;

const ROOTS: [&str; 3] = ["ProceduralBlock", "FunctionDef", "TaskDef"];
const BOUND: [&str; 5] = ["ProceduralBlock", "FunctionDef", "TaskDef", "Stmt", "Expr"];
const LEAFT: [&str; 2] = ["Ident", "HierPath"];
const MAXLEN: usize = 12;

fn section(name: &str) -> Vec<Vec<String>> {
    let open = format!("== {name}");
    let mut lines = pinform::routed("scope_home.tables", name, "scope_ast_home")
        .lines()
        .skip_while(|l| l.trim_end() != open);
    assert!(
        lines.next().is_some(),
        "scope_home.tables has no section `{name}`"
    );
    lines
        .take_while(|l| !l.starts_with("== "))
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .skip(1)
        .map(|l| l.split('\t').map(|c| c.trim().to_string()).collect())
        .collect()
}

fn lib_path() -> PathBuf {
    match std::env::var("SCOPE_AST_LIB") {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("../hdl-ast/src/lib.rs"),
    }
}

fn lib() -> syn::File {
    let p = lib_path();
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
    syn::parse_file(&text).unwrap_or_else(|e| panic!("syn cannot parse {}: {e}", p.display()))
}

fn is_test_attr(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("test")
            || (a.path().is_ident("cfg")
                && matches!(&a.meta, syn::Meta::List(l) if {
                    let s = l.tokens.to_string();
                    s.contains("test") && !s.contains("not")
                }))
    })
}

fn dump(name: &str, header: &str, rows: &[String]) {
    if let Ok(dir) = std::env::var("SCOPE_HOME_DUMP") {
        if dir.is_empty() {
            return;
        }
        let mut s = format!("{header}\n");
        for r in rows {
            s.push_str(r);
            s.push('\n');
        }
        std::fs::create_dir_all(&dir).expect("dump dir");
        std::fs::write(Path::new(&dir).join(format!("{name}.tsv")), s).expect("dump");
    }
}

fn type_words(t: &syn::Type) -> Vec<String> {
    struct V(Vec<String>);
    impl<'a> Visit<'a> for V {
        fn visit_path_segment(&mut self, s: &'a syn::PathSegment) {
            self.0.push(s.ident.to_string());
            visit::visit_path_segment(self, s);
        }
    }
    let mut v = V(Vec::new());
    v.visit_type(t);
    v.0
}

/// A type's text with no space: path segments, `<`, `>`, `,`, `&`, tuples.
fn ty_text(t: &syn::Type) -> String {
    match t {
        syn::Type::Path(p) => p
            .path
            .segments
            .iter()
            .map(|s| match &s.arguments {
                syn::PathArguments::AngleBracketed(a) => format!(
                    "{}<{}>",
                    s.ident,
                    a.args
                        .iter()
                        .map(|g| match g {
                            syn::GenericArgument::Type(t) => ty_text(t),
                            _ => "?".into(),
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                _ => s.ident.to_string(),
            })
            .collect::<Vec<_>>()
            .join("::"),
        syn::Type::Reference(r) => format!("&{}", ty_text(&r.elem)),
        syn::Type::Tuple(t) => format!(
            "({})",
            t.elems.iter().map(ty_text).collect::<Vec<_>>().join(",")
        ),
        _ => "?".into(),
    }
}

#[derive(Default)]
struct Graph {
    /// type name -> "struct" | "enum" | "alias"
    kinds: BTreeMap<String, &'static str>,
    /// (type, variant or "-", field or index) -> (type text, child types)
    rows: BTreeMap<(String, String, String), (String, BTreeSet<String>)>,
    /// every field-type word of a lib.rs type
    words: BTreeSet<String>,
}

fn graph(file: &syn::File) -> Graph {
    let mut raw: Vec<(String, String, String, String, Vec<String>)> = Vec::new();
    let mut g = Graph::default();
    fn add(
        raw: &mut Vec<(String, String, String, String, Vec<String>)>,
        t: &str,
        v: &str,
        f: &syn::Fields,
    ) {
        for (i, fd) in f.iter().enumerate() {
            let n = fd
                .ident
                .as_ref()
                .map(|x| x.to_string())
                .unwrap_or_else(|| i.to_string());
            raw.push((t.into(), v.into(), n, ty_text(&fd.ty), type_words(&fd.ty)));
        }
        if f.is_empty() {
            raw.push((t.into(), v.into(), "<unit>".into(), "-".into(), Vec::new()));
        }
    }
    fn items(
        its: &[syn::Item],
        g: &mut Graph,
        raw: &mut Vec<(String, String, String, String, Vec<String>)>,
    ) {
        for it in its {
            match it {
                syn::Item::Struct(s) if !is_test_attr(&s.attrs) => {
                    g.kinds.insert(s.ident.to_string(), "struct");
                    add(raw, &s.ident.to_string(), "-", &s.fields);
                }
                syn::Item::Enum(e) if !is_test_attr(&e.attrs) => {
                    g.kinds.insert(e.ident.to_string(), "enum");
                    for v in &e.variants {
                        add(raw, &e.ident.to_string(), &v.ident.to_string(), &v.fields);
                    }
                }
                syn::Item::Type(t) if !is_test_attr(&t.attrs) => {
                    g.kinds.insert(t.ident.to_string(), "alias");
                }
                syn::Item::Mod(m) if !is_test_attr(&m.attrs) => {
                    if let Some((_, inner)) = &m.content {
                        items(inner, g, raw);
                    }
                }
                _ => {}
            }
        }
    }
    items(&file.items, &mut g, &mut raw);
    for (t, v, f, s, ids) in raw {
        g.words.extend(ids.iter().cloned());
        let ch = ids
            .into_iter()
            .filter(|x| g.kinds.contains_key(x) || x == "String")
            .collect();
        g.rows.insert((t, v, f), (s, ch));
    }
    g
}

fn holder_of(ch: &BTreeSet<String>) -> Option<&'static str> {
    ["HierPath", "Ident", "String"]
        .into_iter()
        .find(|h| ch.contains(*h))
}

fn role(g: &Graph, t: &str, f: &str, ty: &str, ch: &BTreeSet<String>) -> Option<&'static str> {
    let h = holder_of(ch)?;
    let kind = g.kinds.get(t).copied();
    Some(if h == "String" {
        "STRING"
    } else if h == "Ident"
        && ((kind == Some("struct") && f == "name" && ty.replace("Box<", "") == "Ident")
            || f == "iter_var")
    {
        "DECL"
    } else if f == "label" && h == "Ident" && kind == Some("enum") && ty.starts_with("Option<") {
        "LABEL"
    } else {
        "USE"
    })
}

fn edges(g: &Graph) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut e: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for ((t, _, _), (_, ch)) in &g.rows {
        for c in ch {
            e.entry(t.as_str()).or_default().insert(c.as_str());
        }
    }
    e
}

fn reach_noleaf(g: &Graph) -> BTreeSet<String> {
    let e = edges(g);
    let mut seen = BTreeSet::new();
    let mut st: Vec<&str> = ROOTS.to_vec();
    while let Some(x) = st.pop() {
        if seen.contains(x) || LEAFT.contains(&x) {
            continue;
        }
        seen.insert(x.to_string());
        if let Some(n) = e.get(x) {
            st.extend(n.iter().copied());
        }
    }
    seen
}

type Step = (String, String, String, String);
/// A type's field rows: (variant, field, child types).
type ByType<'g> = BTreeMap<&'g str, Vec<(&'g str, &'g str, &'g BTreeSet<String>)>>;

fn local_paths(
    g: &Graph,
    start: &str,
    targets: &BTreeSet<&str>,
    boundary: &BTreeSet<&str>,
) -> Vec<Vec<Step>> {
    let mut byt: ByType = BTreeMap::new();
    for ((t, v, f), (_, ch)) in &g.rows {
        byt.entry(t.as_str())
            .or_default()
            .push((v.as_str(), f.as_str(), ch));
    }
    for v in byt.values_mut() {
        v.sort();
    }
    #[allow(clippy::too_many_arguments)]
    fn go(
        byt: &ByType,
        t: &str,
        path: &mut Vec<Step>,
        seen: &mut Vec<String>,
        targets: &BTreeSet<&str>,
        boundary: &BTreeSet<&str>,
        out: &mut Vec<Vec<Step>>,
    ) {
        if path.len() > MAXLEN {
            return;
        }
        for (v, f, ch) in byt.get(t).cloned().unwrap_or_default() {
            for c in ch {
                path.push((t.into(), v.into(), f.into(), c.clone()));
                if targets.contains(c.as_str()) {
                    out.push(path.clone());
                }
                if !(boundary.contains(c.as_str()) || seen.contains(c)) {
                    seen.push(c.clone());
                    go(byt, c, path, seen, targets, boundary, out);
                    seen.pop();
                }
                path.pop();
            }
        }
    }
    let mut out = Vec::new();
    go(
        &byt,
        start,
        &mut Vec::new(),
        &mut vec![start.to_string()],
        targets,
        boundary,
        &mut out,
    );
    out
}

fn fmt_step(s: &Step) -> String {
    if s.1 == "-" {
        format!("{}.{}", s.0, s.2)
    } else {
        format!("{}::{}.{}", s.0, s.1, s.2)
    }
}

fn fmt_path(p: &[Step]) -> String {
    let mut s: Vec<String> = p.iter().map(fmt_step).collect();
    s.push(p.last().expect("a path has a step").3.clone());
    s.join(">")
}

struct Census {
    t1: Vec<Vec<String>>,
    t2: Vec<Vec<String>>,
    descent: Vec<Vec<String>>,
    routes: Vec<Vec<String>>,
    std_words: Vec<Vec<String>>,
}

fn census(file: &syn::File) -> Census {
    let g = graph(file);
    let r = reach_noleaf(&g);
    let mut pos: BTreeMap<(String, String, String), (&str, &str)> = BTreeMap::new();
    for ((t, v, f), (ty, ch)) in &g.rows {
        if !r.contains(t) {
            continue;
        }
        if let Some(ro) = role(&g, t, f, ty, ch) {
            pos.insert(
                (t.clone(), v.clone(), f.clone()),
                (ro, holder_of(ch).expect("a role has a holder")),
            );
        }
    }
    let e = edges(&g);
    let mut reaches: BTreeSet<String> = pos.keys().map(|k| k.0.clone()).collect();
    loop {
        let mut grew = false;
        for (t, es) in &e {
            if r.contains(*t)
                && !reaches.contains(*t)
                && es
                    .iter()
                    .any(|x| !LEAFT.contains(x) && reaches.contains(*x))
            {
                reaches.insert(t.to_string());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    let descent = r
        .iter()
        .filter(|t| reaches.contains(*t))
        .map(|t| vec![t.clone()])
        .collect();
    let bound: BTreeSet<&str> = BOUND.into_iter().collect();
    let mut t1 = BTreeSet::new();
    for ((t, v, f), (ro, _)) in &pos {
        if *ro != "DECL" && *ro != "LABEL" {
            continue;
        }
        let leaf = fmt_step(&(t.clone(), v.clone(), f.clone(), String::new()));
        if bound.contains(t.as_str()) {
            t1.insert(vec![leaf.clone(), ro.to_string(), t.clone(), leaf]);
            continue;
        }
        let targets: BTreeSet<&str> = [t.as_str()].into_iter().collect();
        for b in BOUND {
            for p in local_paths(&g, b, &targets, &bound) {
                let mut key: Vec<String> = p.iter().map(fmt_step).collect();
                key.push(leaf.clone());
                t1.insert(vec![
                    leaf.clone(),
                    ro.to_string(),
                    b.to_string(),
                    key.join(">"),
                ]);
            }
        }
    }
    let t2 = pos
        .iter()
        .map(|((t, v, f), (ro, h))| {
            vec![
                t.clone(),
                v.clone(),
                f.clone(),
                ro.to_string(),
                h.to_string(),
            ]
        })
        .collect();
    let stmt: BTreeSet<&str> = ["Stmt"].into_iter().collect();
    let mut routes = Vec::new();
    for top in ["Stmt", "ProceduralBlock", "FunctionDef", "TaskDef"] {
        for p in local_paths(&g, top, &stmt, &stmt) {
            routes.push(vec![fmt_path(&p)]);
        }
    }
    routes.sort();
    let std_words = g
        .words
        .iter()
        .filter(|w| !g.kinds.contains_key(*w))
        .map(|w| vec![w.clone()])
        .collect();
    Census {
        t1: t1.into_iter().collect(),
        t2,
        descent,
        routes,
        std_words,
    }
}

fn compare(test: &str, got: &[Vec<String>], want: &[Vec<String>], msgs: &mut Vec<String>) {
    let mut n: BTreeMap<&Vec<String>, i64> = BTreeMap::new();
    for r in got {
        *n.entry(r).or_default() += 1;
    }
    for r in want {
        *n.entry(r).or_default() -= 1;
    }
    for (r, k) in n {
        if k != 0 {
            msgs.push(format!(
                "{test} {} x{}  {} — hdl-ast moved: a key, a position, a descent type or a route the certifies do not know \
                 (re-ground the row's tables, then the section)",
                if k > 0 { "NEW ROW" } else { "GONE ROW" },
                k.abs(),
                r.join(" · ")
            ));
        }
    }
}

fn lines(rows: &[Vec<String>]) -> Vec<String> {
    rows.iter().map(|r| r.join("\t")).collect()
}

#[test]
fn ht_ast_the_shape_of_hdl_ast_is_pinned() {
    let c = census(&lib());
    dump("AST_T1", "leaf\trole\tboundary\tlocal_path", &lines(&c.t1));
    dump(
        "AST_T2",
        "type\tvariant\tfield\trole\tholder",
        &lines(&c.t2),
    );
    dump("AST_DESCENT", "type", &lines(&c.descent));
    dump("AST_ROUTES", "route", &lines(&c.routes));
    dump("AST_STD_WORDS", "word", &lines(&c.std_words));
    let mut msgs = Vec::new();
    for (name, got) in [
        ("AST_T1", &c.t1),
        ("AST_T2", &c.t2),
        ("AST_DESCENT", &c.descent),
        ("AST_ROUTES", &c.routes),
        ("AST_STD_WORDS", &c.std_words),
    ] {
        let want = section(name);
        assert!(!want.is_empty(), "{name} is empty (no population)");
        compare(name, got, &want, &mut msgs);
    }
    assert!(
        msgs.is_empty(),
        "HT-AST: {} difference(s):\n{}",
        msgs.len(),
        msgs.join("\n")
    );
}

/// a1 hygiene and a2 serde over lib.rs, each 0 (the std words are AST_STD_WORDS, above).
#[test]
fn ht_ast_hygiene_and_serde() {
    let f = lib();
    struct V {
        test: usize,
        alias: Vec<String>,
        macro_rules: usize,
        cfg: Vec<String>,
        serde: usize,
        admitted: usize,
        cur_struct: String,
        impl_ser: usize,
    }
    impl V {
        fn attrs(&mut self, attrs: &[syn::Attribute], at: &str) {
            for a in attrs {
                let p = a.path();
                if self.test == 0 && (p.is_ident("cfg") || p.is_ident("cfg_attr")) {
                    self.cfg.push(at.to_string());
                }
                let toks = match &a.meta {
                    syn::Meta::Path(p) => p
                        .segments
                        .iter()
                        .map(|s| s.ident.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                    syn::Meta::List(l) => format!(
                        "{} {}",
                        l.path
                            .segments
                            .iter()
                            .map(|s| s.ident.to_string())
                            .collect::<Vec<_>>()
                            .join(" "),
                        l.tokens
                    ),
                    syn::Meta::NameValue(n) => n
                        .path
                        .segments
                        .iter()
                        .map(|s| s.ident.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),
                };
                if toks
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .any(|w| w == "serde")
                {
                    let (st, fl, tk) = A2_ADMITTED;
                    if self.cur_struct == st && at == format!("field {fl}") && toks == tk {
                        self.admitted += 1;
                    } else {
                        self.serde += 1;
                    }
                }
            }
        }
    }
    impl<'a> Visit<'a> for V {
        fn visit_item_mod(&mut self, m: &'a syn::ItemMod) {
            let t = is_test_attr(&m.attrs);
            if !t {
                self.attrs(&m.attrs, &format!("mod {}", m.ident));
            }
            self.test += usize::from(t);
            visit::visit_item_mod(self, m);
            self.test -= usize::from(t);
        }
        fn visit_item_struct(&mut self, s: &'a syn::ItemStruct) {
            self.attrs(&s.attrs, &format!("struct {}", s.ident));
            let saved = std::mem::replace(&mut self.cur_struct, s.ident.to_string());
            visit::visit_item_struct(self, s);
            self.cur_struct = saved;
        }
        fn visit_item_enum(&mut self, e: &'a syn::ItemEnum) {
            self.attrs(&e.attrs, &format!("enum {}", e.ident));
            let saved = std::mem::take(&mut self.cur_struct);
            visit::visit_item_enum(self, e);
            self.cur_struct = saved;
        }
        fn visit_variant(&mut self, v: &'a syn::Variant) {
            self.attrs(&v.attrs, &format!("variant {}", v.ident));
            visit::visit_variant(self, v);
        }
        fn visit_field(&mut self, f: &'a syn::Field) {
            let n = f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default();
            self.attrs(&f.attrs, &format!("field {n}"));
            visit::visit_field(self, f);
        }
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.attrs(&f.attrs, &format!("fn {}", f.sig.ident));
            visit::visit_item_fn(self, f);
        }
        fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
            self.attrs(&i.attrs, "impl");
            if self.test == 0 {
                if let Some((_, p, _)) = &i.trait_ {
                    if p.segments
                        .last()
                        .is_some_and(|s| s.ident == "Serialize" || s.ident == "Deserialize")
                    {
                        self.impl_ser += 1;
                    }
                }
            }
            visit::visit_item_impl(self, i);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.attrs(&f.attrs, &format!("fn {}", f.sig.ident));
            visit::visit_impl_item_fn(self, f);
        }
        fn visit_item_type(&mut self, t: &'a syn::ItemType) {
            if self.test == 0 {
                self.alias.push(t.ident.to_string());
            }
            visit::visit_item_type(self, t);
        }
        fn visit_item_use(&mut self, u: &'a syn::ItemUse) {
            self.attrs(&u.attrs, "use");
        }
        fn visit_item_const(&mut self, c: &'a syn::ItemConst) {
            self.attrs(&c.attrs, &format!("const {}", c.ident));
            visit::visit_item_const(self, c);
        }
        fn visit_item_macro(&mut self, m: &'a syn::ItemMacro) {
            if self.test == 0 && m.mac.path.is_ident("macro_rules") {
                self.macro_rules += 1;
            }
            visit::visit_item_macro(self, m);
        }
    }
    let mut v = V {
        test: 0,
        alias: Vec::new(),
        macro_rules: 0,
        cfg: Vec::new(),
        serde: 0,
        admitted: 0,
        cur_struct: String::new(),
        impl_ser: 0,
    };
    v.attrs(&f.attrs, "crate");
    v.visit_file(&f);
    dump(
        "AST_A1A2",
        "line",
        &[format!(
            "A1 alias={} macro_rules={} cfg_outside_tests={} ; A2 serde_attr_tokens={} admitted={} impl_serialize={}",
            v.alias.len(),
            v.macro_rules,
            v.cfg.len(),
            v.serde,
            v.admitted,
            v.impl_ser
        )],
    );
    let mut msgs = Vec::new();
    if !v.alias.is_empty() {
        msgs.push(format!("a1 type alias(es) in hdl-ast: {:?}", v.alias));
    }
    if v.macro_rules != 0 {
        msgs.push(format!("a1 macro_rules! in hdl-ast: {}", v.macro_rules));
    }
    if !v.cfg.is_empty() {
        msgs.push(format!(
            "a1 cfg / cfg_attr outside the tests module: {:?}",
            v.cfg
        ));
    }
    if v.serde != 0 {
        msgs.push(format!(
            "a2 a `serde` token in an attribute of hdl-ast: {}",
            v.serde
        ));
    }
    if v.admitted != 1 {
        msgs.push(format!(
            "a2 the admitted `Ident.id` serde attribute {:?} found {} time(s), want 1",
            A2_ADMITTED, v.admitted
        ));
    }
    if v.impl_ser != 0 {
        msgs.push(format!(
            "a2 a hand impl Serialize / Deserialize: {}",
            v.impl_ser
        ));
    }
    assert!(msgs.is_empty(), "HT-AST a1 / a2:\n{}", msgs.join("\n"));
}

// ---------------------------------------------------------------------------------------------
// a3 (u1): the opaque descent types and their ONE destructuring fn ; v5: the projection's signature.
// ---------------------------------------------------------------------------------------------

fn src_path(var: &str, rel: &str) -> PathBuf {
    match std::env::var(var) {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join(rel),
    }
}

fn parse_at(p: &Path) -> syn::File {
    let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
    syn::parse_file(&text).unwrap_or_else(|e| panic!("syn cannot parse {}: {e}", p.display()))
}

fn walk_rs() -> syn::File {
    parse_at(&src_path("SCOPE_AST_WALK", "../hdl-ast/src/walk.rs"))
}

fn body_rs() -> syn::File {
    parse_at(&src_path("SCOPE_AST_BODY", "src/lexscope/body.rs"))
}

fn last_seg(t: &syn::Type) -> Option<String> {
    match t {
        syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        syn::Type::Reference(r) => last_seg(&r.elem),
        _ => None,
    }
}

/// a3: an OPAQUE descent type (a field with no `pub`, or `#[non_exhaustive]`) — computed from
/// lib.rs — is destructured in walk.rs by exactly one fn whose FIRST statement is an irrefutable
/// `let` struct pattern of the type, with no rest and every field named ; body.rs calls no method
/// of an `impl <opaque>` of lib.rs that returns a descent type, and reads no `pub` field of an
/// opaque type whose type holds a descent type.
#[test]
fn ht_ast_a3_opaque_types_have_one_destructuring_fn() {
    let descent: BTreeSet<String> = section("AST_DESCENT")
        .into_iter()
        .map(|r| r[0].clone())
        .collect();
    let lib = lib();
    // the opaque types, their field counts, their descent-holding pub fields
    let mut opaque: BTreeMap<String, usize> = BTreeMap::new();
    let mut pub_fields: BTreeSet<String> = BTreeSet::new();
    for item in &lib.items {
        let (name, attrs, fields): (String, &[syn::Attribute], Vec<&syn::Field>) = match item {
            syn::Item::Struct(s) => (s.ident.to_string(), &s.attrs, s.fields.iter().collect()),
            syn::Item::Enum(e) => (e.ident.to_string(), &e.attrs, Vec::new()),
            _ => continue,
        };
        if !descent.contains(&name) {
            continue;
        }
        let ne = attrs.iter().any(|a| a.path().is_ident("non_exhaustive"));
        let private = fields
            .iter()
            .any(|f| !matches!(f.vis, syn::Visibility::Public(_)));
        if ne || private {
            opaque.insert(name, fields.len());
            for f in &fields {
                let holds = type_words(&f.ty).iter().any(|w| descent.contains(w));
                if matches!(f.vis, syn::Visibility::Public(_)) && holds {
                    if let Some(id) = &f.ident {
                        pub_fields.insert(id.to_string());
                    }
                }
            }
        }
    }
    assert!(
        !opaque.is_empty(),
        "a3: no opaque descent type (no population)"
    );
    // methods of `impl <opaque>` in lib.rs returning a descent type
    let mut methods: BTreeSet<String> = BTreeSet::new();
    for item in &lib.items {
        if let syn::Item::Impl(i) = item {
            if i.trait_.is_some() || !last_seg(&i.self_ty).is_some_and(|n| opaque.contains_key(&n))
            {
                continue;
            }
            for ii in &i.items {
                if let syn::ImplItem::Fn(f) = ii {
                    if let syn::ReturnType::Type(_, t) = &f.sig.output {
                        if type_words(t).iter().any(|w| descent.contains(w)) {
                            methods.insert(f.sig.ident.to_string());
                        }
                    }
                }
            }
        }
    }
    // (i) walk.rs: the fns whose first statement is a `let` struct pattern
    struct Fns(Vec<(String, String, bool, usize)>);
    impl Fns {
        fn take(&mut self, name: String, block: &syn::Block) {
            if let Some(syn::Stmt::Local(l)) = block.stmts.first() {
                if let syn::Pat::Struct(ps) = &l.pat {
                    let ty = ps
                        .path
                        .segments
                        .last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default();
                    self.0.push((name, ty, ps.rest.is_some(), ps.fields.len()));
                }
            }
        }
    }
    impl<'a> Visit<'a> for Fns {
        fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
            self.take(f.sig.ident.to_string(), &f.block);
            visit::visit_item_fn(self, f);
        }
        fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
            self.take(f.sig.ident.to_string(), &f.block);
            visit::visit_impl_item_fn(self, f);
        }
    }
    let mut fns = Fns(Vec::new());
    fns.visit_file(&walk_rs());
    let mut msgs = Vec::new();
    for (ty, n) in &opaque {
        let mine: Vec<_> = fns.0.iter().filter(|f| &f.1 == ty).collect();
        if mine.len() != 1 {
            msgs.push(format!(
                "a3 (i) {ty}: {} destructuring fn(s) in walk.rs, not 1",
                mine.len()
            ));
        }
        for (f, _, rest, k) in mine {
            if *rest {
                msgs.push(format!("a3 (i) {ty}: fn {f} has a rest pattern"));
            }
            if k != n {
                msgs.push(format!(
                    "a3 (i) {ty}: fn {f} names {k} field(s), lib.rs declares {n}"
                ));
            }
        }
    }
    for (f, ty, _, _) in &fns.0 {
        if descent.contains(ty) && !opaque.contains_key(ty) {
            msgs.push(format!(
                "a3 (i) {ty}: fn {f} destructures a type that is not opaque"
            ));
        }
    }
    // (ii) body.rs: no way round the fn
    struct Round<'s>(&'s BTreeSet<String>, &'s BTreeSet<String>, Vec<String>);
    impl<'a> Visit<'a> for Round<'_> {
        fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
            if self.0.contains(&m.method.to_string()) {
                self.2.push(format!("call .{}(", m.method));
            }
            visit::visit_expr_method_call(self, m);
        }
        fn visit_expr_field(&mut self, e: &'a syn::ExprField) {
            if let syn::Member::Named(id) = &e.member {
                if self.1.contains(&id.to_string()) {
                    self.2.push(format!("read .{id}"));
                }
            }
            visit::visit_expr_field(self, e);
        }
    }
    let mut round = Round(&methods, &pub_fields, Vec::new());
    round.visit_file(&body_rs());
    for r in &round.2 {
        msgs.push(format!(
            "a3 (ii) lexscope/body.rs: {r} reaches an opaque type's part outside its walk.rs fn"
        ));
    }
    println!(
        "A3 opaque={:?} methods={} pub_fields={:?} walk_fns={}",
        opaque,
        methods.len(),
        pub_fields,
        fns.0.len()
    );
    assert!(msgs.is_empty(), "HT-AST a3:\n{}", msgs.join("\n"));
}

/// v5: the kind enum (the self type of the impl in walk.rs that defines `key`) has unit variants
/// only ; every fn of block_local/certify.rs with a parameter of that enum's type (by value, by
/// reference or inside a tuple) has no other parameter than `bool`s, and one such fn exists.
#[test]
fn ht_cover_v5_the_projection_reads_its_cell_alone() {
    let walk = walk_rs();
    let mut kind: Option<String> = None;
    for item in &walk.items {
        if let syn::Item::Impl(i) = item {
            let defines_key = i
                .items
                .iter()
                .any(|ii| matches!(ii, syn::ImplItem::Fn(f) if f.sig.ident == "key"));
            if i.trait_.is_none() && defines_key {
                kind = last_seg(&i.self_ty);
            }
        }
    }
    let kind = kind.expect("v5: walk.rs defines no `key` (no kind enum)");
    let mut msgs = Vec::new();
    let mut variants = 0usize;
    for item in &walk.items {
        if let syn::Item::Enum(e) = item {
            if e.ident == kind {
                for v in &e.variants {
                    variants += 1;
                    if !matches!(v.fields, syn::Fields::Unit) {
                        msgs.push(format!("v5 (a) {kind}::{} is not a unit variant", v.ident));
                    }
                }
            }
        }
    }
    assert!(variants > 0, "v5: no enum {kind} in walk.rs");
    let certify = parse_at(&src_path("SCOPE_AST_CERTIFY", "src/block_local/certify.rs"));
    fn holds_kind(t: &syn::Type, kind: &str) -> bool {
        match t {
            syn::Type::Tuple(tt) => tt.elems.iter().any(|e| holds_kind(e, kind)),
            syn::Type::Reference(r) => holds_kind(&r.elem, kind),
            _ => last_seg(t).as_deref() == Some(kind),
        }
    }
    struct Sigs(Vec<syn::Signature>);
    impl<'a> Visit<'a> for Sigs {
        fn visit_signature(&mut self, s: &'a syn::Signature) {
            self.0.push(s.clone());
            visit::visit_signature(self, s);
        }
    }
    let mut sigs = Sigs(Vec::new());
    sigs.visit_file(&certify);
    let mut projections = 0usize;
    for s in &sigs.0 {
        let tys: Vec<&syn::Type> = s
            .inputs
            .iter()
            .filter_map(|a| match a {
                syn::FnArg::Typed(t) => Some(&*t.ty),
                syn::FnArg::Receiver(_) => None,
            })
            .collect();
        if !tys.iter().any(|t| holds_kind(t, &kind)) {
            continue;
        }
        projections += 1;
        let receiver = s
            .inputs
            .iter()
            .any(|a| matches!(a, syn::FnArg::Receiver(_)));
        let others: Vec<String> = tys
            .iter()
            .filter(|t| !holds_kind(t, &kind) && last_seg(t).as_deref() != Some("bool"))
            .map(|t| ty_text(t))
            .collect();
        if receiver || !others.is_empty() {
            msgs.push(format!(
                "v5 (b) fn {}: a parameter beside the kind that is no bool: {others:?}",
                s.ident
            ));
        }
    }
    if projections == 0 {
        msgs.push(format!("v5 (b) no fn of certify.rs takes a {kind}"));
    }
    assert!(msgs.is_empty(), "HT-COVER v5:\n{}", msgs.join("\n"));
}
