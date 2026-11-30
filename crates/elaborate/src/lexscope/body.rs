//! The block declarations of one body (§5.2 Q-LEXWALK): every `begin … end` / `fork … join` of
//! a process or subroutine body (a carrier, with its parent carrier) and every `NetVarDecl` it
//! declares, borrowed from the parsed tree, in visit order.
//!
//! The record is read by the debug-only certifies of `block_local/certify.rs` and by nothing
//! else: each of the four lexical collectors (`collect_block_local_decls_spanned`,
//! `gather_nested_block_locals`, `gather_auto_block_locals`, `decl_scopes`) is a view of it
//! (`agrees_*`), and a derive-serde traversal of the same body counts the same declarations and
//! carriers (`agrees_total`). It holds no name index, no identifier use and no lowering decision.
//!
//! THE DESCENT is its own: one `match` over every `ast::Stmt` variant with every field named and
//! no rest pattern, entering every statement-typed field in field order — the assertion action
//! blocks and the `for` header's init / step included, which `for_each_nested_stmt` does not
//! enter. A carrier reached through one of those six places, or below one, is not `in_descent`.

use hdl_ast as ast;

/// The block declarations of one body: its carriers and their declaration rows, in visit order.
pub(crate) struct BodyDecls<'a> {
    carriers: Vec<Carrier<'a>>,
    decls: Vec<DeclRow<'a>>,
}

/// One `begin … end` (`fork == false`) or `fork … join` of the body.
struct Carrier<'a> {
    node: &'a ast::Stmt,
    fork: bool,
    decls: &'a [ast::NetVarDecl],
    stmts: &'a [ast::Stmt],
    parent: Option<CarrierIx>,
    /// reached by `for_each_nested_stmt`'s descent: not under a `for` header's init / step or an
    /// assertion's action block
    in_descent: bool,
}

/// One declaration of a carrier ; its declarators are `decl.names`.
struct DeclRow<'a> {
    decl: &'a ast::NetVarDecl,
    carrier: CarrierIx,
}

/// A carrier's visit ordinal.
#[derive(Clone)]
struct CarrierIx(u32);

/// A chain key: (fork, lo, hi) per carrier, root first.
type ChainKey = Vec<(bool, u32, u32)>;

impl<'a> BodyDecls<'a> {
    /// The record of `body` (a `ProceduralBlock`'s, `FunctionDef`'s or `TaskDef`'s `body`).
    pub(crate) fn of(body: &'a ast::Stmt) -> BodyDecls<'a> {
        let mut r = BodyDecls {
            carriers: Vec::new(),
            decls: Vec::new(),
        };
        r.descend(body, None, true);
        r
    }

    fn descend(&mut self, s: &'a ast::Stmt, parent: Option<CarrierIx>, live: bool) {
        match s {
            ast::Stmt::Blocking {
                lhs: _,
                delay: _,
                event: _,
                rhs: _,
                span: _,
            }
            | ast::Stmt::NonBlocking {
                lhs: _,
                delay: _,
                event: _,
                rhs: _,
                span: _,
            } => {}
            ast::Stmt::If {
                cond: _,
                then_s,
                else_s,
                span: _,
                assertion: _,
            } => {
                self.descend(then_s, parent.clone(), live);
                if let Some(e) = else_s {
                    self.descend(e, parent, live);
                }
            }
            ast::Stmt::Return { value: _, span: _ } => {}
            ast::Stmt::Case {
                kind: _,
                scrutinee: _,
                items,
                span: _,
            } => {
                for it in items {
                    let (ast::CaseItem::Match {
                        labels: _,
                        body,
                        span: _,
                    }
                    | ast::CaseItem::Default { body, span: _ }) = it;
                    self.descend(body, parent.clone(), live);
                }
            }
            ast::Stmt::For {
                init,
                cond: _,
                step,
                body,
                span: _,
            } => {
                self.descend(init, parent.clone(), false);
                self.descend(step, parent.clone(), false);
                self.descend(body, parent, live);
            }
            ast::Stmt::While {
                cond: _,
                body,
                span: _,
            }
            | ast::Stmt::Repeat {
                count: _,
                body,
                span: _,
            }
            | ast::Stmt::Forever { body, span: _ } => self.descend(body, parent, live),
            ast::Stmt::Block {
                label: _,
                decls,
                stmts,
                span: _,
            } => self.carrier(s, false, decls, stmts, parent, live),
            ast::Stmt::Fork {
                label: _,
                decls,
                stmts,
                join: _,
                span: _,
            } => self.carrier(s, true, decls, stmts, parent, live),
            ast::Stmt::SysTaskCall {
                name: _,
                args: _,
                span: _,
            } => {}
            ast::Stmt::UserTaskCall {
                name: _,
                args: _,
                span: _,
            } => {}
            ast::Stmt::RandomizeWith {
                name: _,
                args: _,
                constraints: _,
                span: _,
            } => {}
            ast::Stmt::DelayCtrl {
                delay: _,
                body,
                span: _,
            }
            | ast::Stmt::EventCtrl {
                ctrl: _,
                body,
                span: _,
            }
            | ast::Stmt::Wait {
                cond: _,
                body,
                span: _,
            } => {
                if let Some(b) = body {
                    self.descend(b, parent, live);
                }
            }
            ast::Stmt::EventTrigger { name: _, span: _ }
            | ast::Stmt::Disable { target: _, span: _ }
            | ast::Stmt::WaitFork { span: _ } => {}
            ast::Stmt::ConcurrentAssert {
                clock: _,
                disable_iff: _,
                antecedent: _,
                implication_kind: _,
                consequent: _,
                consequent_clock: _,
                pass,
                fail,
                prop_expr: _,
                local_vars: _,
                span: _,
            } => {
                if let Some(p) = pass {
                    self.descend(p, parent.clone(), false);
                }
                if let Some(f) = fail {
                    self.descend(f, parent, false);
                }
            }
            ast::Stmt::Assign {
                lhs: _,
                rhs: _,
                span: _,
            }
            | ast::Stmt::Force {
                lhs: _,
                rhs: _,
                span: _,
            } => {}
            ast::Stmt::Deassign { lhs: _, span: _ } | ast::Stmt::Release { lhs: _, span: _ } => {}
            ast::Stmt::DeferredAssert {
                region: _,
                cond: _,
                then_s,
                else_s,
                span: _,
                directive: _,
            } => {
                self.descend(then_s, parent.clone(), false);
                self.descend(else_s, parent, false);
            }
            ast::Stmt::CoverProperty {
                clock: _,
                disable_iff: _,
                seq: _,
                span: _,
            } => {}
            ast::Stmt::Null(_) | ast::Stmt::Error(_) => {}
        }
    }

    /// Push the carrier `node`, its declaration rows, then descend its statements.
    fn carrier(
        &mut self,
        node: &'a ast::Stmt,
        fork: bool,
        decls: &'a [ast::NetVarDecl],
        stmts: &'a [ast::Stmt],
        parent: Option<CarrierIx>,
        live: bool,
    ) {
        let ix = u32::try_from(self.carriers.len()).expect("carrier count fits u32");
        self.carriers.push(Carrier {
            node,
            fork,
            decls,
            stmts,
            parent,
            in_descent: live,
        });
        for decl in decls {
            self.decls.push(DeclRow {
                decl,
                carrier: CarrierIx(ix),
            });
        }
        for st in stmts {
            self.descend(st, Some(CarrierIx(ix)), live);
        }
    }

    fn carrier_at(&self, ix: &CarrierIx) -> &Carrier<'a> {
        &self.carriers[ix.0 as usize]
    }

    /// The carrier chain of `ix`, root first, the carrier itself last.
    fn chain(&self, ix: &CarrierIx) -> Vec<&Carrier<'a>> {
        let mut cur = self.carrier_at(ix);
        let mut out = vec![cur];
        while let Some(p) = &cur.parent {
            cur = self.carrier_at(p);
            out.push(cur);
        }
        out.reverse();
        out
    }

    fn chain_key(&self, ix: &CarrierIx) -> ChainKey {
        self.chain(ix)
            .iter()
            .map(|c| {
                let sp = c.node.span();
                (c.fork, sp.lo, sp.hi)
            })
            .collect()
    }

    /// `collect_block_local_decls_spanned`'s output equals, in order and by value, one row per
    /// declaration of an `in_descent` carrier: (the spans of its chain, root first, the
    /// declaration).
    pub(crate) fn agrees_spanned(&self, out: &[(Vec<ast::Span>, ast::NetVarDecl)]) -> bool {
        let view: Vec<(Vec<ast::Span>, &ast::NetVarDecl)> = self
            .decls
            .iter()
            .filter(|r| self.carrier_at(&r.carrier).in_descent)
            .map(|r| {
                let spans = self
                    .chain(&r.carrier)
                    .iter()
                    .map(|c| c.node.span())
                    .collect();
                (spans, r.decl)
            })
            .collect();
        view.len() == out.len()
            && view
                .iter()
                .zip(out)
                .all(|((vs, vd), (os, od))| vs == os && *vd == od)
    }

    /// `gather_nested_block_locals(body, false, ..)`'s output equals one row per `in_descent`
    /// carrier holding a declarator: (its span, per declarator (the name, the declaration's span)).
    pub(crate) fn agrees_nested(&self, out: &[(ast::Span, Vec<(String, ast::Span)>)]) -> bool {
        let view: Vec<(ast::Span, Vec<(&str, ast::Span)>)> = self
            .carriers
            .iter()
            .filter(|c| c.in_descent)
            .map(|c| {
                let names: Vec<(&str, ast::Span)> = c
                    .decls
                    .iter()
                    .flat_map(|d| d.names.iter().map(|n| (n.name.name.as_str(), d.span)))
                    .collect();
                (c.node.span(), names)
            })
            .filter(|(_, names)| !names.is_empty())
            .collect();
        view.len() == out.len()
            && view.iter().zip(out).all(|((vs, vn), (os, on))| {
                vs == os
                    && vn.len() == on.len()
                    && vn
                        .iter()
                        .zip(on)
                        .all(|((a, asp), (b, bsp))| *a == b.as_str() && asp == bsp)
            })
    }

    /// `gather_auto_block_locals(body, EMPTY, true, ..)`'s map, as (name, block lo, block hi) in
    /// the map's order, equals every declarator of an `in_descent` `begin … end` carrier (a fork's
    /// own declarations are not the collector's), stably sorted by name.
    pub(crate) fn agrees_auto(&self, out: &[(&str, u32, u32)]) -> bool {
        let mut view: Vec<(&str, u32, u32)> = Vec::new();
        for r in &self.decls {
            let c = self.carrier_at(&r.carrier);
            if c.in_descent && !c.fork {
                let sp = c.node.span();
                for n in &r.decl.names {
                    view.push((n.name.name.as_str(), sp.lo, sp.hi));
                }
            }
        }
        view.sort_by(|a, b| a.0.cmp(b.0));
        view.as_slice() == out
    }

    /// `decl_scopes`'s output equals, by value, one (declarations, statements) pair per
    /// `in_descent` carrier, a carrier with no declaration included.
    pub(crate) fn agrees_scopes(&self, out: &[(&[ast::NetVarDecl], &[ast::Stmt])]) -> bool {
        let view: Vec<(&[ast::NetVarDecl], &[ast::Stmt])> = self
            .carriers
            .iter()
            .filter(|c| c.in_descent)
            .map(|c| (c.decls, c.stmts))
            .collect();
        view.len() == out.len()
            && view
                .iter()
                .zip(out)
                .all(|((vd, vs), (od, os))| vd == od && vs == os)
    }

    /// The record holds every declarator and every carrier the derive-serde count of the same body
    /// met: the multiset of (declarator name, its `DeclName` span lo, hi, the chain key of its
    /// carrier) and the multiset of carrier chain keys, each equal to the counter's.
    pub(crate) fn agrees_total(
        &self,
        rows: &[(String, u32, u32, ChainKey)],
        carriers: &[ChainKey],
    ) -> bool {
        let mut mine: Vec<(&str, u32, u32, ChainKey)> = Vec::new();
        for r in &self.decls {
            let key = self.chain_key(&r.carrier);
            for n in &r.decl.names {
                mine.push((n.name.name.as_str(), n.span.lo, n.span.hi, key.clone()));
            }
        }
        let mut theirs: Vec<(&str, u32, u32, ChainKey)> = rows
            .iter()
            .map(|(n, lo, hi, k)| (n.as_str(), *lo, *hi, k.clone()))
            .collect();
        mine.sort();
        theirs.sort();
        let mut my_c: Vec<ChainKey> = (0..self.carriers.len())
            .map(|i| self.chain_key(&CarrierIx(i as u32)))
            .collect();
        let mut their_c: Vec<ChainKey> = carriers.to_vec();
        my_c.sort();
        their_c.sort();
        mine == theirs && my_c == their_c
    }

    /// Whether a declaration row of the record declares `name` on a carrier whose span is
    /// (`lo`, `hi`) — PA-R of `block_local/certify.rs` (§5.2 Q-SCOPEBIND).
    pub(crate) fn declares_on(&self, name: &str, lo: u32, hi: u32) -> bool {
        self.decls.iter().any(|d| {
            let sp = self.carrier_at(&d.carrier).node.span();
            sp.lo == lo && sp.hi == hi && d.decl.names.iter().any(|n| n.name.name == name)
        })
    }
}
