//! FB: the funnel's own unit tests (§5.2 Q-LEXSCOPE LS2a): every entry keeps the legacy text
//! rule and the id agrees with the text after each call.

use super::{
    scope_out, shown_from_spelling, wrap_ctx, DeclKey, Mark, Node, ScopeId, ScopeKeyed, ScopeKind,
    Scopes,
};

/// The node a test's text entry gets (the text entered whole, as a definition is: §5.2
/// Q-SCOPEBIND B3k) ; the tests of the text rules below read no node.
fn rec() -> Node {
    Node {
        seg: super::SegRec::norec(),
        kind: ScopeKind::Definition,
        parent: ScopeId(0),
        dot_blocks: false,
    }
}

#[test]
fn fb_new_is_the_empty_path() {
    let s = Scopes::new();
    assert_eq!(s.cur_prefix_text(), "");
}

#[test]
fn fb_enter_and_restore() {
    let mut s = Scopes::new();
    let a = s.scope_enter(ScopeKind::Definition, "top");
    assert_eq!(s.cur_prefix_text(), "top");
    let b = s.scope_enter(ScopeKind::GenLoopIter, "g[0]");
    assert_eq!(s.cur_prefix_text(), "top.g[0]");
    s.scope_restore(b);
    assert_eq!(s.cur_prefix_text(), "top");
    s.scope_restore(a);
    assert_eq!(s.cur_prefix_text(), "");
}

#[test]
fn fb_swap_take_pkg_repoint_hold() {
    let mut s = Scopes::new();
    let a = s.scope_swap_text("top.u".to_string(), rec());
    let b = s.scope_swap_empty();
    assert_eq!(s.cur_prefix_text(), "");
    let c = s.scope_swap_pkg("p");
    assert_eq!(s.cur_prefix_text(), "$pkg$p");
    s.scope_restore(c);
    s.scope_restore(b);
    assert_eq!(s.cur_prefix_text(), "top.u");
    let u = s.scope_carry();
    let v0 = s.scope_swap_text("top.v".to_string(), rec());
    let v = s.scope_carry();
    s.scope_restore(v0);
    let h = s.scope_hold();
    s.scope_repoint(&v);
    assert_eq!(s.cur_prefix_text(), "top.v");
    s.scope_repoint(&u);
    s.scope_restore(h);
    assert_eq!(s.cur_prefix_text(), "top.u");
    s.scope_restore(a);
    assert_eq!(s.cur_prefix_text(), "");
}

// LS3: the carried scope — carry, re-entry, the two text exits.

#[test]
fn fb_scope_text_of_carry_is_the_current_text_after_each_opener() {
    let mut s = Scopes::new();
    let check = |s: &Scopes| assert_eq!(s.scope_text(&s.scope_carry()), s.cur_prefix_text());
    check(&s);
    let a = s.scope_enter(ScopeKind::Definition, "top");
    check(&s);
    let b = s.scope_swap_text("top.u.g[0]".to_string(), rec());
    check(&s);
    let c = s.scope_swap_empty();
    check(&s);
    let d = s.scope_swap_pkg("p");
    check(&s);
    let e = s.scope_hold();
    check(&s);
    s.scope_restore(e);
    s.scope_restore(d);
    s.scope_restore(c);
    check(&s);
    s.scope_restore(b);
    s.scope_restore(a);
    check(&s);
}

#[test]
fn fb_scope_swap_reenters_the_carried_scope_without_interning() {
    let mut s = Scopes::new();
    let a = s.scope_swap_text("top.u".to_string(), rec());
    let u = s.scope_carry();
    s.scope_restore(a);
    let n = s.names.len();
    let b = s.scope_swap(&u);
    assert_eq!(s.cur_prefix_text(), "top.u");
    assert_eq!(s.names.len(), n);
    let c = s.scope_enter(ScopeKind::Block, "x");
    let ux = s.scope_carry();
    s.scope_restore(c);
    s.scope_restore(b);
    assert_eq!(s.cur_prefix_text(), "");
    let d = s.scope_swap(&ux);
    assert_eq!(s.cur_prefix_text(), "top.u.x");
    s.scope_restore(d);
}

#[test]
fn fb_key_under_and_scope_debug() {
    let mut s = Scopes::new();
    let root = s.scope_carry();
    assert_eq!(s.key_under(&root, "n").0, "n");
    let a = s.scope_swap_text("top.u".to_string(), rec());
    let u = s.scope_carry();
    s.scope_restore(a);
    assert_eq!(s.key_under(&u, "n").0, "top.u.n");
    assert_eq!(s.scope_text(&u), "top.u");
    // Debug writes no text: two different scopes print the same
    assert_eq!(format!("{root:?}"), format!("{u:?}"));
    assert_eq!(format!("{u:?}"), "ScopeRef(..)");
}

#[test]
fn fb_reentry_reuses_the_id() {
    let mut s = Scopes::new();
    let a = s.scope_swap_text("x".to_string(), rec());
    s.scope_restore(a);
    let n = s.names.len();
    let b = s.scope_swap_text("x".to_string(), rec());
    assert_eq!(s.names.len(), n);
    let w = s.scope_witness();
    s.scope_witness_check(&w);
    s.scope_restore(b);
}

// LS2-d: the display chain's entries and the door's text exit.

#[test]
fn fb_disp_chain_take_push_pop_restore() {
    let mut s = Scopes::new();
    assert!(s.disp_chain_is_empty());
    s.disp_chain_push("a".to_string());
    s.disp_chain_push("b".to_string());
    assert_eq!(s.disp_chain, ["a", "b"]);
    let saved = s.disp_chain_take();
    assert!(s.disp_chain_is_empty());
    s.disp_chain_push("x".to_string());
    s.disp_chain_pop();
    s.disp_chain_pop();
    assert!(s.disp_chain_is_empty());
    s.disp_restore_chain(saved);
    assert_eq!(s.disp_chain, ["a", "b"]);
    let single = s.disp_chain_swap_single("t");
    assert_eq!(s.disp_chain, ["t"]);
    s.disp_restore_chain(single);
    assert_eq!(s.disp_chain, ["a", "b"]);
}

#[test]
fn fb_disp_root_and_method_swap_restore() {
    let mut s = Scopes::new();
    s.disp_root = Some("top.u".to_string());
    let r = s.disp_root_swap_empty();
    assert_eq!(s.disp_root.as_deref(), Some(""));
    s.disp_restore_root(r);
    assert_eq!(s.disp_root.as_deref(), Some("top.u"));
    assert!(s.class_method_is_none());
    let m = s.disp_class_method_swap("C.f".to_string());
    assert!(!s.class_method_is_none());
    assert_eq!(s.disp_method.as_deref(), Some("C.f"));
    s.disp_restore_method(m);
    assert!(s.class_method_is_none());
}

#[test]
fn fb_shown_leaves_only_through_scope_out() {
    let a = shown_from_spelling("C.f".to_string());
    let b = shown_from_spelling("D.g".to_string());
    // Debug writes no text: two different spellings print the same
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert_eq!(format!("{a:?}"), "Shown(..)");
    assert_eq!(scope_out(a.clone()), "C.f");
    assert_eq!(scope_out(a), "C.f");
}

#[test]
fn fb_shown_ctx_debug_writes_no_text() {
    let frame = |l: &str| diag::Frame {
        label: l.to_string(),
        location: None,
    };
    let a = wrap_ctx(vec![frame("top.u")]);
    let b = wrap_ctx(Vec::new());
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert_eq!(format!("{a:?}"), "ShownCtx(..)");
    let out = scope_out(a);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].label, "top.u");
}

/// DELTA13 D3's truth table for `hier_leaf_scope`'s guard (expr_size_hier.rs:579-590 on
/// ffc2171f): `cur_is_inst_top_or_synth_below` over (cur, the instance mark).
#[test]
fn fb_cur_is_inst_top_or_synth_below_truth_table() {
    let rows: [(&str, &str, bool); 7] = [
        ("top.u1", "top.u1", true),
        ("top.u1", "top.u1.$blk$a.$func$f", true),
        ("top.u1", "top.u1.g[0]", false),
        ("top.u1", "top.u10", false),
        ("top.u1", "top.x", false),
        ("", "", true),
        ("", "$func$f", false),
    ];
    for (mark, cur, want) in rows {
        let mut s = Scopes::new();
        let m0 = s.scope_swap_text(mark.to_string(), rec());
        let old = s.mark_swap_here(Mark::Inst);
        let c0 = s.scope_swap_text(cur.to_string(), rec());
        assert_eq!(
            s.cur_is_inst_top_or_synth_below(),
            want,
            "mark `{mark}` cur `{cur}`"
        );
        s.scope_restore(c0);
        s.mark_put(Mark::Inst, old);
        s.scope_restore(m0);
    }
}

/// The marks: a swap returns what the mark held, a put restores it, the tests read the
/// mark's text, `swap_to_mark` re-enters it.
#[test]
fn fb_marks_swap_put_exchange_and_ask() {
    let mut s = Scopes::new();
    assert!(
        !s.cur_is_inst_top(),
        "the empty instance mark is never the top"
    );
    assert!(s.cur_is_tf_decl(), "both empty");
    let a = s.scope_swap_text("top.u".to_string(), rec());
    let u = s.scope_carry();
    let old_inst = s.mark_swap_here(Mark::Inst);
    let old_tf = s.mark_swap(Mark::TfDecl, &u);
    assert!(s.cur_is_inst_top());
    assert!(s.cur_is_tf_decl());
    let g = s.scope_swap_text("top.u.g[0]".to_string(), rec());
    assert!(!s.cur_is_inst_top());
    assert!(!s.cur_is_tf_decl());
    let back = s.swap_to_mark(Mark::TfDecl);
    assert_eq!(s.cur_prefix_text(), "top.u");
    s.scope_restore(back);
    assert_eq!(s.cur_prefix_text(), "top.u.g[0]");
    let mut other = s.scope_carry();
    s.mark_exchange(Mark::Inst, &mut other);
    assert!(s.cur_is_inst_top(), "the mark now holds top.u.g[0]");
    s.mark_exchange(Mark::Inst, &mut other);
    assert_eq!(s.scope_text(&other), "top.u.g[0]");
    s.scope_restore(g);
    s.mark_put(Mark::TfDecl, old_tf);
    s.mark_put(Mark::Inst, old_inst);
    assert!(!s.cur_is_inst_top());
    s.scope_restore(a);
}

/// `scope_child` is `child_prefix`'s text (a child of the empty scope is its name), and a
/// re-entry of it interns nothing new.
#[test]
fn fb_scope_child_text_and_reentry() {
    let mut s = Scopes::new();
    let top = s.scope_child(ScopeKind::RootInstance, "top", "m");
    assert_eq!(s.scope_text(&top), "top");
    let a = s.scope_swap(&top);
    let u = s.scope_child(ScopeKind::InstanceArrayElem, "u[3]", "m");
    assert_eq!(s.scope_text(&u), "top.u[3]");
    let n = s.names.len();
    let again = s.scope_child(ScopeKind::InstanceArrayElem, "u[3]", "m");
    assert_eq!(s.names.len(), n);
    assert_eq!(scope_out(s.scope_shown(&again)), "top.u[3]");
    s.scope_restore(a);
}

/// The open generate scopes: a binding is enclosed by the genvar's construct, by the
/// instance's own scope, or by an open scope whose construct holds the position.
#[test]
fn fb_gen_binding_encloses() {
    let sp = |lo, hi| hdl_ast::Span { lo, hi };
    // a found key as the walk would return it (DK1-4b-2: the entry takes a DeclKey)
    let k = |t: &str| DeclKey(t.to_string());
    let mut s = Scopes::new();
    let a = s.scope_swap_text("top".to_string(), rec());
    let old = s.mark_swap_here(Mark::Inst);
    let gv = s.new_key(&super::Decl::mint(0, "i"));
    assert!(
        s.gen_binding_encloses(&k("top.P"), "P", sp(5, 6)),
        "the instance's own scope"
    );
    let b = s.scope_swap_text("top.g[0]".to_string(), rec());
    s.gen_text_push(sp(10, 20), Some(gv));
    assert!(
        s.gen_binding_encloses(&k("top.i"), "i", sp(12, 13)),
        "the genvar, inside"
    );
    assert!(
        !s.gen_binding_encloses(&k("top.i"), "i", sp(30, 31)),
        "the genvar, outside"
    );
    assert!(
        s.gen_binding_encloses(&k("top.g[0].K"), "K", sp(11, 12)),
        "the open scope"
    );
    assert!(!s.gen_binding_encloses(&k("top.g[0].K"), "K", sp(25, 26)));
    assert!(
        !s.gen_binding_encloses(&k("top.h[0].K"), "K", sp(11, 12)),
        "no such open scope"
    );
    s.gen_text_pop();
    assert!(
        !s.gen_binding_encloses(&k("top.g[0].K"), "K", sp(11, 12)),
        "closed"
    );
    s.scope_restore(b);
    s.mark_put(Mark::Inst, old);
    s.scope_restore(a);
}

/// ScopeKeyed: keyed by the scope's text, the instance-name slot is `<cur>.<name>` even
/// under the empty scope, the drain is in text order and leaves the store empty.
#[test]
fn fb_scope_keyed_take_put_entry_drain() {
    let mut s = Scopes::new();
    let mut m: ScopeKeyed<Vec<u32>> = ScopeKeyed::new();
    m.entry_under_cur(&s, "u").push(1);
    let a = s.scope_swap_text("top".to_string(), rec());
    m.entry_under_cur(&s, "v").push(2);
    m.entry_under_cur(&s, "v").push(3);
    let v = s.scope_child(ScopeKind::Instance, "v", "m");
    assert_eq!(m.take_at(&s, &v), Some(vec![2, 3]));
    assert_eq!(m.take_at(&s, &v), None);
    m.put_at(&s, &v, vec![4]);
    let b = s.scope_child(ScopeKind::Instance, "b", "m");
    m.put_at(&s, &b, vec![5]);
    let keys: Vec<String> = m.drain_keys_shown().into_iter().map(scope_out).collect();
    assert_eq!(keys, [".u", "top.b", "top.v"]);
    assert!(m.drain_keys_shown().is_empty());
    s.scope_restore(a);
}

/// LS3b-2: `cur_shown` is the current scope's raw text (a profile row's scope), the empty
/// path included ; `cur_shown_quoted_or` backquotes it, or gives its argument under the empty
/// path ; `Shown::default()` is the empty text.
#[test]
fn fb_cur_shown_and_quoted_or() {
    let mut s = Scopes::new();
    assert_eq!(scope_out(s.cur_shown()), "");
    assert_eq!(
        scope_out(s.cur_shown_quoted_or("the enclosing scope")),
        "the enclosing scope"
    );
    let a = s.scope_swap_text("top.g[0].$blk$12".to_string(), rec());
    assert_eq!(scope_out(s.cur_shown()), s.cur_prefix_text());
    assert_eq!(scope_out(s.cur_shown_quoted_or("x")), "`top.g[0].$blk$12`");
    s.scope_restore(a);
    assert_eq!(scope_out(super::Shown::default()), "");
}

/// LS3b-2: `push_here` appends to the list stored at the CURRENT scope's text (the empty
/// path's key is ``), the store keeps text order.
#[test]
fn fb_scope_keyed_push_here() {
    let mut s = Scopes::new();
    let mut m: ScopeKeyed<Vec<u32>> = ScopeKeyed::new();
    m.push_here(&s, 1);
    let a = s.scope_swap_text("top".to_string(), rec());
    m.push_here(&s, 2);
    m.push_here(&s, 3);
    let here = s.scope_carry();
    assert_eq!(m.take_at(&s, &here), Some(vec![2, 3]));
    s.scope_restore(a);
    let top = s.scope_carry();
    assert_eq!(m.take_at(&s, &top), Some(vec![1]));
    assert!(m.drain_keys_shown().is_empty());
}

/// LS4: the scope questions, each a bool over the text the site tested before (PLAN7 LS4) —
/// a truth table per entry, the current scope (or the carried one) entered by its text.
#[test]
fn fb_scope_questions_truth_tables() {
    let ask = |cur: &str, q: &dyn Fn(&Scopes) -> bool| {
        let mut s = Scopes::new();
        let a = s.scope_swap_text(cur.to_string(), rec());
        let got = q(&s);
        s.scope_restore(a);
        got
    };
    // scope_is_pkg (lexscope/hier.rs hier_resolve): the carried scope's text starts with `$pkg$`
    for (cur, want) in [
        ("$pkg$p", true),
        ("$pkg$p.$func$f", true),
        ("top", false),
        ("", false),
        ("top.$pkg$p", false),
    ] {
        let got = ask(cur, &|s: &Scopes| s.scope_is_pkg(&s.scope_carry()));
        assert_eq!(got, want, "scope_is_pkg `{cur}`");
    }
    // cur_under_func_or_itask (struct_arm.rs): any segment starts with `$func$` / `$itask$`
    for (cur, want) in [
        ("top.$func$f", true),
        ("top.$itask$t.$blk$1", true),
        ("$func$f", true),
        ("top.g[0]", false),
        ("top.x$func$f", false),
        ("", false),
    ] {
        let got = ask(cur, &|s: &Scopes| s.cur_under_func_or_itask());
        assert_eq!(got, want, "cur_under_func_or_itask `{cur}`");
    }
    // in_block_local_scope (string_array_route.rs): the LAST segment starts with `$blk$`
    for (cur, want) in [
        ("top.$blk$12", true),
        ("$blk$3", true),
        ("top.$blk$1.g[0]", false),
        ("top.x$blk$1", false),
        ("", false),
    ] {
        let got = ask(cur, &|s: &Scopes| s.in_block_local_scope());
        assert_eq!(got, want, "in_block_local_scope `{cur}`");
    }
    // cur_frame_routine_is_any (frames_call/emit.rs): the trailing `$func$<n>` / `$itask$<n>`
    // name is one of the targets' names
    let f = vec![(7, "f".to_string())];
    let t = vec![(1, "g".to_string()), (2, "t".to_string())];
    for (cur, fids, want) in [
        ("top.$func$f", &f, true),
        ("top.$itask$t", &t, true),
        ("top.$func$g", &f, false),
        ("top.$func$f.$blk$1", &f, false),
        ("top.f", &f, false),
        ("", &f, false),
    ] {
        let got = ask(cur, &|s: &Scopes| s.cur_frame_routine_is_any(fids));
        assert_eq!(got, want, "cur_frame_routine_is_any `{cur}` {fids:?}");
    }
    assert!(!ask("top.$func$f", &|s: &Scopes| s.cur_frame_routine_is_any(&[])));
    // hier_path_is_self (hoist): some segment of the path, its `[..]` cut, is the head's name
    let id = |n: &str| hdl_ast::Ident {
        id: hdl_ast::UseId::UNNUMBERED,
        name: n.to_string(),
        span: hdl_ast::Span::new(0, 0),
    };
    for (cur, segs, want) in [
        ("top.u1.blk", vec![id("u1"), id("o")], true),
        ("top.u1.blk", vec![id("top"), id("o")], true),
        ("top.u1.blk", vec![id("sub"), id("o")], false),
        ("top.g[0]", vec![id("g"), id("o")], true),
        ("top.g[0]", vec![id("g[0]"), id("o")], false),
        ("top", vec![], false),
        ("", vec![id("o")], false),
    ] {
        let got = ask(cur, &|s: &Scopes| s.hier_path_is_self(&segs));
        assert_eq!(got, want, "hier_path_is_self `{cur}` {segs:?}");
    }
}

/// §5.2 Q-DECLKEY DK1-3: the read key a current-scope read forms (`at_cur`) probes the bytes the
/// declaration key (`new_key`) stored in the same scope — the current scope's, not an outer one's ;
/// a miss names the same text through `show_miss` (display), and the read key's text is that text.
#[test]
fn fb_read_key_meets_the_declared_key() {
    use super::{Keyed, KeyedSet};
    let mut s = Scopes::new();
    let mut m: Keyed<u32> = Keyed::default();
    let mut set = KeyedSet::default();
    m.insert_new(s.new_key(&super::Decl::mint(0, "a")), 1);
    assert_eq!(m.get_at(&s.at_cur("a")), Some(&1));
    assert_eq!(s.at_cur("a").0, "a");
    assert_eq!(scope_out(s.show_miss("a")), "a");
    let r = s.scope_swap_text("top.u".to_string(), rec());
    assert_eq!(
        m.get_at(&s.at_cur("a")),
        None,
        "the outer scope's key is not the current one's"
    );
    m.insert_new(s.new_key(&super::Decl::mint(0, "a")), 2);
    set.insert_new(s.new_key(&super::Decl::mint(0, "w")));
    assert_eq!(m.get_at(&s.at_cur("a")), Some(&2));
    assert!(m.contains_at(&s.at_cur("a")));
    assert!(set.contains_at(&s.at_cur("w")));
    assert!(!m.contains_at(&s.at_cur("b")));
    assert_eq!(s.at_cur("a").0, "top.u.a");
    assert_eq!(scope_out(s.show_miss("b")), "top.u.b");
    s.scope_restore(r);
    assert_eq!(m.get_at(&s.at_cur("a")), Some(&1));
    assert!(!set.contains_at(&s.at_cur("w")));
}

/// §5.2 Q-DECLKEY DK1-5b (DELTA18 G1, S7-J5): `keys_under_cur` hands a package fold's saved keys
/// back in KEY-TEXT order, each text once, whatever order and repetition the caller's chained
/// lists hold — the order `decl_keep_snapshot` builds its records in and `decl_keep_restore`
/// replays them in. Two saved tables (as `elaborate_package` chains its six), one name in both,
/// neither list in text order ; and the empty list.
#[test]
fn fb_keys_under_cur_orders_and_dedups() {
    use super::key_text;
    let mut s = Scopes::new();
    let p = s.scope_swap_pkg("pk");
    // the value table saved W, B, N ; the meta table saved B (again) and A
    let saved = [
        s.new_key(&super::Decl::mint(0, "W")),
        s.new_key(&super::Decl::mint(0, "B")),
        s.new_key(&super::Decl::mint(0, "N")),
    ];
    let saved_meta = [
        s.new_key(&super::Decl::mint(0, "B")),
        s.new_key(&super::Decl::mint(0, "A")),
    ];
    let keys: Vec<_> = saved.iter().chain(saved_meta.iter()).collect();
    let got: Vec<&str> = s.keys_under_cur(keys).into_iter().map(key_text).collect();
    assert_eq!(
        got,
        ["$pkg$pk.A", "$pkg$pk.B", "$pkg$pk.N", "$pkg$pk.W"],
        "text order, B once"
    );
    // the other chain order gives the same list
    let keys: Vec<_> = saved_meta.iter().chain(saved.iter()).collect();
    let again: Vec<&str> = s.keys_under_cur(keys).into_iter().map(key_text).collect();
    assert_eq!(again, got);
    assert!(
        s.keys_under_cur(Vec::new()).is_empty(),
        "no key saved: none back"
    );
    s.scope_restore(p);
}

// §5.2 Q-SCOPEBIND B3k: the producer-entry record (kind, parent, dot_blocks) and the record's step
// (`walk_next`), which the outward walk does not read (the text step: owner R7-5, 2026-12-11).

/// The id of `text` (it must be interned).
fn id_of(s: &Scopes, text: &str) -> u32 {
    s.ids.get(text).expect("interned").0
}

/// Each producer entry records its kind and the scope current at the entry ; the empty swap
/// makes no node and leaves id 0 the Empty node.
#[test]
fn fb_kind_and_parent_per_entry() {
    let mut s = Scopes::new();
    assert_eq!(s.nodes.len(), s.names.len());
    assert!(matches!(s.nodes[0].kind, ScopeKind::Empty));
    let d = s.scope_swap_def("top".to_string());
    let top = id_of(&s, "top");
    assert!(matches!(s.nodes[top as usize].kind, ScopeKind::Definition));
    assert_eq!(s.nodes[top as usize].parent.0, 0);
    let g = s.scope_enter(ScopeKind::GenLoopIter, "g[0]");
    let gi = id_of(&s, "top.g[0]");
    assert!(matches!(s.nodes[gi as usize].kind, ScopeKind::GenLoopIter));
    assert_eq!(s.nodes[gi as usize].parent.0, top);
    let u = s.scope_child(ScopeKind::InstanceArrayElem, "u[1]", "m");
    let ui = id_of(&s, "top.g[0].u[1]");
    assert_eq!(u.0 .0, ui);
    assert!(matches!(
        s.nodes[ui as usize].kind,
        ScopeKind::InstanceArrayElem
    ));
    assert_eq!(s.nodes[ui as usize].parent.0, gi);
    s.scope_restore(g);
    let p = s.scope_swap_pkg("pk");
    let pi = id_of(&s, "$pkg$pk");
    assert!(matches!(s.nodes[pi as usize].kind, ScopeKind::Package));
    assert_eq!(s.nodes[pi as usize].parent.0, 0);
    let n = s.nodes.len();
    let e = s.scope_swap_empty();
    assert_eq!(s.cur.0, 0);
    assert_eq!(s.cur_prefix_text(), "");
    assert_eq!(s.nodes.len(), n, "the empty swap makes no node");
    assert!(matches!(s.nodes[0].kind, ScopeKind::Empty));
    assert_eq!(s.nodes[0].parent.0, 0);
    s.scope_restore(e);
    s.scope_restore(p);
    s.scope_restore(d);
    assert_eq!(s.nodes.len(), s.names.len());
}

/// A joined block-local prefix enters N Block nodes, each under the one before, and one
/// restore leaves all of them.
#[test]
fn fb_chain_is_n_nodes() {
    let mut s = Scopes::new();
    let d = s.scope_swap_def("top".to_string());
    let top = id_of(&s, "top");
    let n = s.nodes.len();
    let c = s.scope_enter_chain(&["$blk$1".to_string(), "$blk$2".to_string()]);
    assert_eq!(s.cur_prefix_text(), "top.$blk$1.$blk$2");
    assert_eq!(s.nodes.len(), n + 2);
    let b1 = id_of(&s, "top.$blk$1");
    let b2 = id_of(&s, "top.$blk$1.$blk$2");
    assert!(matches!(s.nodes[b1 as usize].kind, ScopeKind::Block));
    assert!(matches!(s.nodes[b2 as usize].kind, ScopeKind::Block));
    assert_eq!(s.nodes[b1 as usize].parent.0, top);
    assert_eq!(s.nodes[b2 as usize].parent.0, b1);
    s.scope_restore(c);
    assert_eq!(s.cur_prefix_text(), "top");
    s.scope_restore(d);
}

/// C4: a stored init key entered before is re-entered by its id (no node) ; one never
/// entered becomes a Block node under its prefix's scope.
#[test]
fn fb_reenter_init_is_lookup_or_block() {
    let mut s = Scopes::new();
    let d = s.scope_swap_def("top".to_string());
    let top = id_of(&s, "top");
    let b = s.scope_enter(ScopeKind::Block, "$blk$5");
    s.scope_restore(b);
    let n = s.nodes.len();
    let r = s.scope_reenter_init("top.$blk$5".to_string());
    assert_eq!(s.cur_prefix_text(), "top.$blk$5");
    assert_eq!(s.nodes.len(), n, "entered before: no node");
    s.scope_restore(r);
    let r = s.scope_reenter_init("top.$blk$9".to_string());
    assert_eq!(s.cur_prefix_text(), "top.$blk$9");
    assert_eq!(s.nodes.len(), n + 1);
    let b9 = id_of(&s, "top.$blk$9");
    assert!(matches!(s.nodes[b9 as usize].kind, ScopeKind::Block));
    assert_eq!(s.nodes[b9 as usize].parent.0, top);
    s.scope_restore(r);
    s.scope_restore(d);
}

/// Two producers of one text share its id: the first producer's node is kept.
#[test]
fn fb_first_producer_keeps_the_node() {
    let mut s = Scopes::new();
    let d = s.scope_swap_def("top".to_string());
    let g = s.scope_enter(ScopeKind::GenSingleton, "u");
    s.scope_restore(g);
    let n = s.nodes.len();
    let u = s.scope_child(ScopeKind::Instance, "u", "m");
    assert_eq!(s.nodes.len(), n);
    assert!(matches!(
        s.nodes[u.0 .0 as usize].kind,
        ScopeKind::GenSingleton
    ));
    s.scope_restore(d);
}

/// `dot_blocks`: a segment with a `.` some piece of which the text walk stopped on.
#[test]
fn fb_dotted_segment_is_recorded() {
    for (seg, want) in [
        ("g[0]", false),
        ("u", false),
        ("\\g.h ", true),
        ("\\g.h [0]", true),
        ("\\g[0].h [0]", false),
        ("$func$\\f.g", true),
        ("$itask$\\t.u$L", true),
        ("$blk$1.$blk$2", false),
        ("$func$f.$blk$3", false),
        ("", false),
    ] {
        assert_eq!(Scopes::dot_blocks(seg), want, "dot_blocks `{seg}`");
    }
    let mut s = Scopes::new();
    let d = s.scope_swap_def("top".to_string());
    let e = s.scope_enter(ScopeKind::GenLoopIter, "\\g.h [0]");
    let i = id_of(&s, "top.\\g.h [0]");
    assert!(s.nodes[i as usize].dot_blocks);
    s.scope_restore(e);
    s.scope_restore(d);
}

/// IEEE 1800-2017 23.9's continue set, one row per kind.
#[test]
fn fb_walk_continues_table() {
    for (k, want) in [
        (ScopeKind::Empty, false),
        (ScopeKind::Definition, false),
        (ScopeKind::Package, false),
        (ScopeKind::RootInstance, false),
        (ScopeKind::Instance, false),
        (ScopeKind::InstanceArrayElem, false),
        (ScopeKind::InterfaceInstance, false),
        (ScopeKind::GenLoopIter, true),
        (ScopeKind::GenSingleton, true),
        (ScopeKind::Block, true),
        (ScopeKind::FrameRoutine, true),
        (ScopeKind::InlineTask, true),
        (ScopeKind::ClassMethod, false),
    ] {
        assert_eq!(k.walk_continues(), want);
    }
}

/// The record's step (`Scopes::walk_next`, which the outward walk does not read: it takes the
/// text step, owner R7-5): a continuing kind passes to its parent ; a stopping kind, or a
/// blocking dotted segment, stops.
#[test]
fn fb_walk_steps_to_the_parent() {
    let mut s = Scopes::new();
    let d = s.scope_swap_def("top".to_string());
    let top = id_of(&s, "top");
    let g = s.scope_enter(ScopeKind::GenLoopIter, "g[0]");
    let gi = id_of(&s, "top.g[0]");
    let b = s.scope_enter(ScopeKind::Block, "$blk$1");
    let bi = id_of(&s, "top.g[0].$blk$1");
    s.scope_restore(b);
    let u = s.scope_child(ScopeKind::InstanceArrayElem, "u[0]", "m");
    let x = s.scope_enter(ScopeKind::GenSingleton, "\\a.b ");
    let xi = id_of(&s, "top.g[0].\\a.b ");
    s.scope_restore(x);
    s.scope_restore(g);
    assert_eq!(s.walk_next(&ScopeId(bi)).map(|p| p.0), Some(gi));
    assert_eq!(s.walk_next(&ScopeId(gi)).map(|p| p.0), Some(top));
    assert!(s.walk_next(&ScopeId(top)).is_none(), "a definition stops");
    assert!(s.walk_next(&u.0).is_none(), "an array element stops");
    assert!(
        s.walk_next(&ScopeId(xi)).is_none(),
        "a blocking dotted segment stops"
    );
    assert!(s.walk_next(&ScopeId(0)).is_none(), "the empty scope stops");
    s.scope_restore(d);
}
