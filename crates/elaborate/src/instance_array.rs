//! instance arrays — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

impl Elaborator<'_> {
    /// Unroll an instance array `child u[L:R](conns)` (IEEE 1364-2005
    /// §12.1.2-3) into N = |L−R|+1 children named `u[idx]`, idx walking the
    /// DECLARED order L→R. Connection rule (iverilog-pinned live 2026-06-12):
    /// a conn whose width equals the child port width P fans out to every
    /// instance; width N×P slices into P-bit chunks with the FIRST-named
    /// index taking the MOST significant chunk (both `[3:0]` and `[0:3]`);
    /// any other width is a loud error.
    ///
    /// v1 cuts (all loud E3009): exactly one constant range; ANSI-port or PORTLESS
    /// child (port widths must fold under the instance's param overrides);
    /// non-interface ports; sliced/shared conns must be plain identifiers
    /// (part-select synthesis needs the parent net's declared `[msb:lsb]`).
    pub(crate) fn elaborate_instance_array(
        &mut self,
        child: &ast::ModuleDecl,
        item: &ast::InstanceItem,
        overrides: &[ResolvedOverride],
        parent_inst: u32,
        map: &ModuleMap<'_>,
    ) {
        const INST_ARRAY_CAP: u64 = 4096;
        let iname = item.name.name.clone();
        // ── range: exactly one constant [msb:lsb] ──
        let range = match item.unpacked.as_slice() {
            [ast::Dim::Range(r)] => r,
            _ => {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!("instance array `{iname}` needs exactly one [msb:lsb] range"),
                );
                return;
            }
        };
        let Ok(f) = self.range_facts_pair(range) else {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("instance array `{iname}` range is not a constant"),
            );
            return;
        };
        let (left, right) = (f.msb, f.lsb);
        let n64 = hdl_ast::range_rules::Lane::Wide64.width_u64(left, right);
        if n64 > INST_ARRAY_CAP {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("instance array `{iname}` has {n64} elements (cap {INST_ARRAY_CAP})"),
            );
            return;
        }
        let n = n64 as u32;

        // ── child port widths, folded in the CHILD param scope (Fix-1 recipe) ──
        // An EMPTY port list is trivially ANSI, whichever way it was written: the
        // v1 cut is "the header must state each port's width inline", and a child
        // with no ports states nothing either way. `module ch;` parses as
        // `PortList::None` and `module ch();` as `PortList::Ansi([])` — the same
        // module — so reading "no ANSI list" as "non-ANSI" refused the first and
        // admitted the second (both oracles run both). The refusal belongs to a
        // NON-EMPTY non-ANSI header alone, whose port widths live in body
        // `PortDecl`s this lane does not read.
        const NO_PORTS: &[ast::AnsiPort] = &[];
        let ports: &[ast::AnsiPort] = match &child.ports {
            ast::PortList::Ansi(v) => v,
            ast::PortList::None => NO_PORTS,
            ast::PortList::NonAnsi(v) if v.is_empty() => NO_PORTS,
            ast::PortList::NonAnsi(_) => {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "instance array `{iname}`: child `{}` has non-ANSI ports (v1: ANSI only)",
                        child.name.name
                    ),
                );
                return;
            }
        };
        if ports.iter().any(|p| p.iface.is_some()) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("instance array `{iname}`: interface-typed ports are unsupported"),
            );
            return;
        }
        // Pre-pass: header params only, to const-fold the child's PORT widths for the
        // per-element slice plan. A module with no ANSI header binds its body
        // parameters per element (`elaborate_instance`), so a port width that depends
        // on one does not fold here — `widths_ok` catches that and is loud, which is
        // where that shape already was.
        //
        // ⚠️ This binds the CHILD's header parameters at the PARENT's prefix, and
        // `restore_params` unwinds only the i64 values: every other table
        // `bind_one_param` writes kept the child's entry on the parent's key. A child's
        // `logic [23:16] P` left its value and range under the parent's `logic [15:8]
        // P`, so `dut.P` read `c3` and `dut.P[15:8]` `xx` (both oracles `5a`, `5a`), and a
        // child's >64-bit `P` shadowed the parent's own value in every later read.
        // Everything the prepass binds is scratch; the tables are put back.
        // U3 (SIDE8, `bound/undo.rs`).
        let side = self.side_snapshot();
        // The functions the header can call are the parent's (the child's are in no table
        // here), and one reads its names in this scope, where the child's constants stand.
        let saved_decl_scope = self.lex.mark_swap_here(Mark::TfDecl);
        let (saved, _) = self.bind_params(child, overrides);
        let mut port_widths: Vec<(String, u32)> = Vec::with_capacity(ports.len());
        let mut widths_ok = true;
        for p in ports {
            let mut w: u64 = match &p.dtype.range {
                Some(r) => match self.range_facts_pair(r) {
                    Ok(f) => hdl_ast::range_rules::Lane::Wide64.width_u64(f.msb, f.lsb),
                    Err(_) => {
                        widths_ok = false;
                        0
                    }
                },
                None => 1,
            };
            for r in p.dtype.packed_dims() {
                match self.range_facts_pair(r) {
                    Ok(f) => {
                        w = w.saturating_mul(
                            hdl_ast::range_rules::Lane::Wide64.width_u64(f.msb, f.lsb),
                        )
                    }
                    Err(_) => widths_ok = false,
                }
            }
            port_widths.push((p.name.name.clone(), w.min(u32::MAX as u64) as u32));
        }
        self.lex.mark_put(Mark::TfDecl, saved_decl_scope);
        self.restore_params(saved);
        self.side_restore(side);
        if !widths_ok {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("instance array `{iname}`: a child port width does not const-fold"),
            );
            return;
        }
        let port_w = |name: &str| -> Option<u32> {
            port_widths.iter().find(|(n, _)| n == name).map(|x| x.1)
        };

        // ── per-connection slice plan ──
        // Shared = same expr to every instance; Slice carries the parent net's
        // declared (msb, lsb) so chunk part-selects follow its direction.
        enum Plan {
            Open,
            Shared,
            Slice { p: u32, msb: i64, lsb: i64 },
        }
        let conns: Vec<(ast::Ident, Option<&ast::Expr>, ast::Span)> = match &item.conns {
            ast::PortConnList::Named(v, wc) => {
                // v1: `.*` across an instance array would need per-element
                // same-name resolution (and possibly slicing) — keep loud. On a
                // PORTLESS child there is nothing for the wildcard to match, so it
                // connects nothing and there is no per-element resolution to do
                // (the same reading `iface_inst.rs` already takes: "`.*` alone
                // matches zero ports on a port-less module").
                if *wc && !ports.is_empty() {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "`.*` wildcard on an instance array is not yet supported",
                    );
                }
                v.iter()
                    .map(|pc| (pc.name.clone(), pc.value.as_ref(), pc.span))
                    .collect()
            }
            ast::PortConnList::Positional(v) => v
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    let pname = ports.get(i).map(|p| p.name.clone()).unwrap_or(ast::Ident {
                        id: hdl_ast::UseId::FORGED,
                        name: format!("<positional {i}>"),
                        span: item.span,
                    });
                    // §5.2 Q-WEXTPOS fix F1 (X1): the connection's own text, as a plain
                    // instance's positional connection has it (`ports.rs` `wire_ports`) ;
                    // an open one wires no row and keeps the item's.
                    (pname, e.as_ref(), e.as_ref().map_or(item.span, |e| e.span))
                })
                .collect(),
        };
        let mut plans: Vec<Plan> = Vec::with_capacity(conns.len());
        for (pname, value, _) in &conns {
            let Some(expr) = value else {
                plans.push(Plan::Open);
                continue;
            };
            // Q-NAMERES S3: a `.p(expr)` asks the record (read at its entry's spelling) ;
            // a rebuilt positional connection (the child's port declarator) keeps the text.
            let bound = if self.nr.is_formal(pname.id) {
                self.nr
                    .formal(pname.id, &port_widths)
                    .and_then(|(n, _)| port_w(n))
            } else {
                port_w(&pname.name)
            };
            let Some(p) = bound else {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "instance array `{iname}`: no port `{}` on child",
                        pname.name
                    ),
                );
                return;
            };
            // Width the connection ACTUALLY has: plain identifiers only (the
            // slice must be a part-select of a declared net).
            let net_id = match &expr.kind {
                ast::ExprKind::Ident(hp) if hp.segments.len() == 1 => {
                    // §2 🆕 O: a bare actual whose name binds a CONSTANT is not the
                    // outer net. `ch u [1:0] (.p(V))` under `generate begin : g
                    // localparam int V = 3;` sliced the OUTER `logic [1:0] V` and
                    // printed `O=11`, where both oracles read the 32-bit CONSTANT and
                    // reject on width ("Port expression width 32 does not match
                    // expected width 2 or 1"). Named here rather than reported as an
                    // undeclared name, which it is not.
                    if self.bare_const_shadows_net(&hp.segments[0].name, hp.span) {
                        let name = hp.segments[0].name.clone();
                        self.error_const_shadows_net(
                            &name,
                            "a constant is not a net an instance-array port can be \
                             wired to or sliced from",
                        );
                        return;
                    }
                    match self.lookup_net_unshadowed(&hp.segments[0].name, hp.span) {
                        Some(id) => id,
                        None => {
                            self.error(
                                MsgCode::ElabUnresolvedName,
                                &format!(
                                    "undeclared net/variable `{}`",
                                    scope_out(self.lex.show_miss(&hp.segments[0].name))
                                ),
                            );
                            return;
                        }
                    }
                }
                _ => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "instance array `{iname}`: connection for port `{}` must be a \
                             plain identifier (v1)",
                            pname.name
                        ),
                    );
                    return;
                }
            };
            let nv = &self.nets[net_id as usize];
            let (w, nmsb, nlsb) = (nv.width, nv.msb as i64, nv.lsb as i64);
            if w == p {
                plans.push(Plan::Shared);
            } else if (w as u64) == (n as u64) * (p as u64) {
                plans.push(Plan::Slice {
                    p,
                    msb: nmsb,
                    lsb: nlsb,
                });
            } else {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "instance array `{iname}`: port `{}` width {p} expects a connection \
                         of width {p} or {}, got {w}",
                        pname.name,
                        (n as u64) * (p as u64)
                    ),
                );
                return;
            }
        }

        // ── unroll, slicing MSB-first in declared order ──
        let dec_lit = |v: i64, span: ast::Span| ast::Expr {
            kind: ast::ExprKind::IntLit {
                kind: ast::IntLitKind::Decimal,
                raw: v.to_string(),
                origin: LitOrigin::Elab,
            },
            span,
        };
        // §5.2 Q-NETBIND U1: the array's label object, before its elements.
        let arr_label = self.lex.label_open(&iname);
        for k in 0..n {
            let idx = hdl_ast::range_rules::instance_index(left, right, k as i64);
            let inst_conns: Vec<ast::PortConn> = conns
                .iter()
                .zip(&plans)
                .map(|((pname, value, span), plan)| {
                    let value = match plan {
                        Plan::Open => None,
                        Plan::Shared => value.map(|e| (*e).clone()),
                        Plan::Slice { p, msb, lsb } => {
                            let e = value.expect("Slice plan implies a conn expr");
                            // Chunk k (MSB-first): walk from the net's declared
                            // MSB end toward the LSB end, P bits at a time.
                            let (hi, lo) = hdl_ast::range_rules::instance_chunk(
                                *msb, *lsb, k as i64, *p as i64,
                            );
                            Some(ast::Expr {
                                kind: ast::ExprKind::PartSelect {
                                    base: Box::new((*e).clone()),
                                    msb: Box::new(dec_lit(hi, *span)),
                                    lsb: Box::new(dec_lit(lo, *span)),
                                },
                                span: *span,
                            })
                        }
                    };
                    ast::PortConn {
                        name: pname.clone(),
                        value,
                        span: *span,
                        // A per-index SLICE of an array instantiation is a rebuilt
                        // explicit connection, never the `.name` shorthand.
                        implicit_name: false,
                    }
                })
                .collect();
            let child_path = self.lex.scope_child_idx(
                crate::ScopeKind::InstanceArrayElem,
                &format!("{iname}[{idx}]"),
                &iname,
                idx,
                &child.name.name,
                &arr_label,
            );
            self.elaborate_instance(
                child,
                &child_path,
                Some(parent_inst),
                overrides,
                PortBinding::Named(&inst_conns, false),
                map,
                // §4.5.261: the element index is part of the key. Sharing one key does not
                // fall back to a ProcId tie-break — an element's child scopes and its own
                // variables have DIFFERENT rank vectors, so equal keys made the sort group
                // by slot ACROSS elements and interleave their subtrees.
                (self.rank_band, item.name.span.lo, idx as u32),
                Some(item.span),
            );
        }
    }

    /// Resolve a `$` (type extreme) / constant range endpoint to its integer value.
    /// `$` clamps to the coverpoint domain extreme (signed: ±2^(W-1); unsigned:
    /// 0..2^W-1, clamped to the i64 domain at W≥63). A non-constant `Val` → `None`.
    pub(crate) fn resolve_range_end(
        &self,
        end: &ast::RangeEnd,
        w: u32,
        signed: bool,
        is_hi: bool,
    ) -> Option<i64> {
        match end {
            ast::RangeEnd::TypeExtreme => {
                let ww = w.min(63);
                Some(if signed {
                    let bits = ww.saturating_sub(1);
                    if is_hi {
                        (1i64 << bits) - 1
                    } else {
                        -(1i64 << bits)
                    }
                } else if is_hi {
                    if ww >= 63 {
                        i64::MAX
                    } else {
                        (1i64 << ww) - 1
                    }
                } else {
                    0
                })
            }
            ast::RangeEnd::Val(e) => self.const_eval_in_scope(e),
        }
    }
}
