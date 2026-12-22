//! port wiring / interfaces — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// ONE port connection as it was written in the parent: the actual expression
/// and the span of the connection that carries it.
///
/// A struct rather than two locals because the pair must not drift. Both halves
/// answer "which connection is this port's", the span half feeds a `kind:"port"`
/// profile row's `file:line:col` (R3), and a row pointing at a DIFFERENT port's
/// text reads as correct while sending the reader to the wrong line — a failure
/// with no symptom. Resolved once, carried together.
///
/// `span` is `None` for a connection with no source text of its own: a `.*`
/// wildcard synthesizes one actual per unnamed port, and the synthesized
/// `ast::Expr` is stamped with a span that belongs to something else entirely.
/// See `push_cont_assign_port` for why that reports `("", 0, 0)` instead.
#[derive(Clone, Copy)]
pub(crate) struct ConnSite<'a> {
    pub(crate) expr: &'a ast::Expr,
    pub(crate) span: Option<ast::Span>,
}

/// A module's ports as `(local_name, dir)` in HEADER declaration order. ANSI
/// ports read dir inline; non-ANSI merges the body `PortDecl` directions over the
/// header name list (an undeclared header name defaults to Input + is rare).
/// Port wiring walks this in order, so a named connection list in any source
/// order produces a deterministic cont-assign sequence.
/// v5 ⑥ (D): the `IfaceRef` of an ANSI interface-typed port, by name.
pub(crate) fn ansi_iface_ref<'m>(
    module: &'m ast::ModuleDecl,
    pname: &str,
) -> Option<&'m ast::IfaceRef> {
    match &module.ports {
        ast::PortList::Ansi(list) => list
            .iter()
            .find(|p| p.name.name == pname)
            .and_then(|p| p.iface.as_ref()),
        _ => None,
    }
}

pub(crate) fn port_list_dirs(module: &ast::ModuleDecl) -> Vec<(String, ir::PortDir)> {
    match &module.ports {
        ast::PortList::Ansi(list) => list
            .iter()
            .map(|p| (p.name.name.clone(), map_port_dir(p.dir)))
            .collect(),
        ast::PortList::NonAnsi(names) => {
            // find each header name's direction in a body PortDecl.
            names
                .iter()
                .map(|n| {
                    let dir = module
                        .body
                        .iter()
                        .find_map(|it| match it {
                            ast::ModuleItem::PortDecl(pd)
                                if pd.names.iter().any(|x| x.name == n.name) =>
                            {
                                Some(map_port_dir(pd.dir))
                            }
                            _ => None,
                        })
                        .unwrap_or(ir::PortDir::Input);
                    (n.name.clone(), dir)
                })
                .collect()
        }
        ast::PortList::None => Vec::new(),
    }
}

pub(crate) fn map_port_dir(d: ast::PortDir) -> ir::PortDir {
    match d {
        ast::PortDir::Input => ir::PortDir::Input,
        ast::PortDir::Output => ir::PortDir::Output,
        ast::PortDir::Inout => ir::PortDir::Inout,
    }
}

/// N1: net kind for a subroutine FORMAL, accounting for direction. A `string`
/// INPUT formal keeps the classic 1-bit Wire slot (`map_net_kind_or_wire`): the
/// body only reads it, and the call-site materializes the actual into the slot via
/// the `str_params` mask (byte-identical to the proven input path). A `string`
/// OUTPUT / INOUT formal, however, is WRITTEN in the body (`s = $sformatf(...)`) —
/// a Wire target would fail the procedural-assign check (E3018), so it becomes a
/// real `NetKind::String` slot (heap-backed, procedurally assignable); the frame
/// copy-out then moves the string Value onto the caller's `string` actual. Any
/// non-string formal is unchanged.
pub(crate) fn formal_net_kind(k: ast::NetVarKind, dir: ast::PortDir) -> ir::NetKind {
    if matches!(k, ast::NetVarKind::String)
        && matches!(dir, ast::PortDir::Output | ast::PortDir::Inout)
    {
        ir::NetKind::String
    } else {
        map_net_kind_or_wire(k)
    }
}

/// ⓑ-breadth (§25.9): collect the instance names a virtual-interface handle is
/// bound to (`vif = inst;` blocking assigns), recursing through procedural control
/// flow. Only a plain `vif = bare_ident` shape counts as a binding.
pub(crate) fn collect_vif_bindings(s: &ast::Stmt, vif: &str, out: &mut Vec<String>) {
    use ast::Stmt::*;
    match s {
        Blocking {
            lhs: ast::Lvalue::Ident(p),
            rhs,
            ..
        } if p.segments.len() == 1 && p.segments[0].name == vif => {
            if let ast::ExprKind::Ident(rp) = &rhs.kind {
                if rp.segments.len() == 1 {
                    out.push(rp.segments[0].name.clone());
                }
            }
        }
        Block { stmts, .. } | Fork { stmts, .. } => {
            for st in stmts {
                collect_vif_bindings(st, vif, out);
            }
        }
        If { then_s, else_s, .. } => {
            collect_vif_bindings(then_s, vif, out);
            if let Some(e) = else_s {
                collect_vif_bindings(e, vif, out);
            }
        }
        For { body, .. } | While { body, .. } | Repeat { body, .. } | Forever { body, .. } => {
            collect_vif_bindings(body, vif, out)
        }
        Case { items, .. } => {
            for it in items {
                let b = match it {
                    ast::CaseItem::Match { body, .. } => body,
                    ast::CaseItem::Default { body, .. } => body,
                };
                collect_vif_bindings(b, vif, out);
            }
        }
        DelayCtrl { body: Some(b), .. } | EventCtrl { body: Some(b), .. } => {
            collect_vif_bindings(b, vif, out)
        }
        _ => {}
    }
}

impl Elaborator<'_> {
    /// Q-NAMERES S3: does named connection `c` connect port `pname` of `ports`? A
    /// `.p(expr)` asks the record and is read at its entry's spelling ; a connection with
    /// no formal occurrence (an instance array's rebuilt positional connection carries the
    /// child's port declarator) keeps the text.
    fn conn_is_port(
        &self,
        c: &ast::PortConn,
        pname: &str,
        ports: &[(String, ir::PortDir)],
    ) -> bool {
        if self.nr.is_formal(c.name.id) {
            self.nr
                .formal(c.name.id, ports)
                .is_some_and(|(n, _)| n == pname)
        } else {
            c.name.name == pname
        }
    }

    /// v5 ⑥ (D), extended v6 ②: flatten interface instances (`intf i();`)
    /// into plain nets under `cur_prefix.i` — interface signals ARE nets
    /// (spike: no new IR). v6 adds `#(parameter)` overrides and ANSI header
    /// ports (`interface bus(input logic c)`). Header-port CONNECTIONS wire
    /// in the LATE pass only (`wire_phase` — pass 8, when every parent net
    /// exists); the early 4c pass flattens for parent-body visibility.
    /// Non-ANSI / interface-typed header ports stay loud.
    /// ⓑ-breadth (§25.9): resolve a `virtual INTERFACE vif;` handle as a STATIC
    /// ALIAS. Scan the module body for the single binding `vif = inst;`, validate
    /// the interface type, and alias every `vif.member` symbol to the bound
    /// instance's flattened member net. 0 bindings / dynamic re-binding / a
    /// non-instance rhs are loud (never silent).
    pub(crate) fn elaborate_virtual_iface(
        &mut self,
        d: &ast::NetVarDecl,
        body: &[ast::ModuleItem],
    ) {
        let Some(iface_ty) = d.class_type.as_ref().map(|i| i.name.clone()) else {
            return;
        };
        for n in &d.names {
            let vif = &n.name.name;
            let k = self.mint_key(&Decl::of(&n.name));
            self.vif_handles.insert_new(k);
            // collect the distinct instances `vif` is bound to.
            let mut bound: Vec<String> = Vec::new();
            for it in body {
                if let ast::ModuleItem::Proc(p) = it {
                    collect_vif_bindings(&p.body, vif, &mut bound);
                    self.dual_seen(
                        crate::DualQ::B19Vif,
                        || (),
                        |_| crate::lexscope::BodyDecls::of(&p.body).guard_pre(vif),
                    );
                }
            }
            bound.dedup();
            let inst = match bound.as_slice() {
                [one] => one.clone(),
                [] => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!("virtual interface `{vif}` is never bound (`{vif} = instance;`)"),
                    );
                    continue;
                }
                _ => {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "virtual interface `{vif}` is bound to more than one instance \
                             (dynamic re-binding is outside v1)"
                        ),
                    );
                    continue;
                }
            };
            // resolve the bound instance + verify its interface type.
            let inst_path = self.lex.at_cur(&inst);
            let Some(actual_iface) = self.iface_insts.get_at(&inst_path).cloned() else {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!("virtual interface `{vif}` is bound to `{inst}`, which is not an interface instance"),
                );
                continue;
            };
            if actual_iface != iface_ty {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!("virtual interface `{vif}` is typed `{iface_ty}` but `{inst}` is `{actual_iface}`"),
                );
                continue;
            }
            // alias each interface member: `<mod>.vif.member` → the bound net.
            let members = self.iface_member_names(&actual_iface);
            for m in members {
                let src = key_in(&inst_path, &m);
                let dst = self.lex.new_key(&Decl::alias(&format!("{vif}.{m}")));
                if let Some(&net) = self.symbols.get_at(&src) {
                    self.symbols.insert_new(dst, net);
                    if let Some(c) = self.net_class.get(&net).cloned() {
                        self.net_class.insert(net, c);
                    }
                }
            }
        }
    }

    /// The signal member names of an interface declaration (for vif aliasing).
    pub(crate) fn iface_member_names(&self, iface: &str) -> Vec<String> {
        let Some(decl) = self.ifaces.get(iface) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for it in &decl.body {
            if let ast::ModuleItem::NetVar(nv) = it {
                for n in &nv.names {
                    out.push(n.name.name.clone());
                }
            }
        }
        out
    }

    /// v5 ⑥ (D): bind an interface-typed module port by SYMBOL ALIASING —
    /// every net under the connected interface instance becomes visible as
    /// `<child>.<port>.<sig>` (net creation 0; canonical VCD naming is the
    /// lexicographically-smallest FQ, the established multi-FQ rule).
    pub(crate) fn bind_iface_port(
        &mut self,
        iref: &ast::IfaceRef,
        pname: &str,
        conn_expr: &ast::Expr,
        parent_prefix: &crate::ScopeRef,
    ) {
        let inst = match &conn_expr.kind {
            ast::ExprKind::Ident(p) if p.segments.len() == 1 => &p.segments[0],
            _ => {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!(
                        "interface port `{pname}` must be connected to an interface instance name"
                    ),
                );
                return;
            }
        };
        // v6 ② (D): resolve the instance name with the SAME outward scope
        // walk nets use, so a child inside a generate block binds an iface
        // declared in the enclosing module body. The walk runs in the PARENT
        // scope (cur_prefix is the child's during port binding).
        let saved_for_lookup = self.lex.scope_swap(parent_prefix);
        let found = self.walk_key_iface_inst(&crate::lexscope::Use::of(inst));
        self.lex.scope_restore(saved_for_lookup);
        let Some(parent_fq) = found else {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "interface port `{pname}`: `{}` is not an interface instance in the parent scope",
                    inst.name
                ),
            );
            return;
        };
        let actual = self.iface_insts.index_found(&parent_fq).clone();
        if actual != iref.iface.name {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "interface port `{pname}` is typed `{}` but `{}` is an instance of `{actual}`",
                    iref.iface.name, inst.name
                ),
            );
            return;
        }
        // v6 ②: with a modport, only the LISTED members are visible through
        // the port (§25.5) and `input` members are read-only. Without one,
        // every member aliases with full access.
        let mp_dirs: Option<BTreeMap<String, bool>> = match &iref.modport {
            Some(mp) => {
                let decl = self.ifaces.get(&actual).and_then(|d| {
                    d.body.iter().find_map(|it| match it {
                        ast::ModuleItem::Modport(m) if m.name.name == mp.name => Some(m.clone()),
                        _ => None,
                    })
                });
                let Some(m) = decl else {
                    self.error(
                        MsgCode::ElabPortMismatch,
                        &format!("interface `{actual}` has no modport `{}`", mp.name),
                    );
                    return;
                };
                Some(
                    m.ports
                        .iter()
                        .map(|(d, id)| (id.name.clone(), matches!(d, ast::PortDir::Input)))
                        .collect(),
                )
            }
            None => None,
        };
        // Alias the visible symbols under the instance into the child port scope.
        self.alias_iface_port(&parent_fq, pname, mp_dirs.as_ref());
    }

    /// v6 ②: error on a WRITE that resolves through a modport `input` alias.
    /// Called once per lvalue root; mirrors the symbol lookup exactly via
    /// `walk_scopes_key` (through `walk_key_net`), so name-level granularity is preserved (the
    /// same net stays writable through the parent or an `output` modport).
    pub(crate) fn check_modport_write(&mut self, path: &ast::HierPath) {
        if self.modport_readonly.has_no_key() {
            return;
        }
        let joined = path
            .segments
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(".");
        let key = self.walk_key_net(&if path.segments.len() == 1 {
            crate::lexscope::Use::of(&path.segments[0])
        } else {
            crate::lexscope::Use::spelt(&joined)
        });
        if let Some(k) = key {
            if self.modport_readonly.contains_found(&k) {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!("cannot write `{joined}` through a modport `input` (read-only)"),
                );
            }
        }
    }

    // ── port wiring (parent expr ↔ child port net) ─────────────────
    /// Emit one cont-assign per CONNECTED port. Called from inside the child
    /// instance, where the current scope (`self.lex`) is the child's path; the connection
    /// expr must be lowered in the PARENT scope, so we temporarily re-enter the carried
    /// `parent_prefix: &ScopeRef` (`self.lex.scope_swap`, undone by `scope_restore`)
    /// around each connection lowering.
    ///
    /// Direction wiring (doc-04):
    ///  - INPUT  : child port net DRIVEN by the parent expr  → `child_port = parent_expr`
    ///  - OUTPUT : child net DRIVES the parent lvalue         → `parent_lval = child_port`
    ///  - INOUT  : approximated child→parent (one-directional) + warn
    ///
    /// Unconnected ports: an INPUT floats (z, the net's time-0 default, no
    /// assign); an OUTPUT/INOUT is allowed + warns. Ports are walked in HEADER
    /// declaration order, so the cont-assign sequence is deterministic regardless
    /// of connection source order.
    /// Connect one UNPACKED ARRAY port, one element per cont-assign.
    ///
    /// The actual must be a plain name bound to an array of the SAME length. A
    /// length mismatch, a non-array actual, or an expression that is not a bare name
    /// is loud: connecting the elements that happen to line up and leaving the rest
    /// floating would be a partial wiring with no diagnostic, and reading word 0 for
    /// the whole array (what a single whole-net cont-assign does) is worse still.
    fn wire_array_port(
        &mut self,
        child_id: u32,
        child_len: u32,
        dir: ir::PortDir,
        pname: &str,
        conn: ConnSite<'_>,
        parent_prefix: &crate::ScopeRef,
    ) {
        let saved = self.lex.scope_swap(parent_prefix);
        // §2 🆕 O: `lookup_net_unshadowed` — a bare actual whose name binds a CONSTANT
        // is not the outer array, whatever `lookup_net_scoped` sails out to. Without
        // this `ch u (.p(V))` under `generate begin : g localparam int V = 99;` wired
        // the OUTER `int V[0:1]` element by element and printed its values, where both
        // oracles reject the connection (iverilog "Net V is not defined in this context
        // … Found a parameter with this name here"; verilator "Illegal input port
        // connection 'p', mismatch between port which is an array, and expression which
        // is not"). A constant has no unpacked-array surface to connect, so the shadow
        // is named rather than left to the generic "an expression has no array value".
        if let ast::ExprKind::Ident(p) = &conn.expr.kind {
            if p.segments.len() == 1 && self.bare_const_shadows_net(&p.segments[0].name, p.span) {
                let name = p.segments[0].name.clone();
                self.lex.scope_restore(saved);
                self.error_const_shadows_net(
                    &name,
                    "a constant has no unpacked-array value to connect to an array port",
                );
                return;
            }
        }
        let actual = match &conn.expr.kind {
            ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                self.lookup_net_unshadowed(&p.segments[0].name, p.span)
            }
            _ => None,
        };
        let Some(actual_id) = actual else {
            self.lex.scope_restore(saved);
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "unpacked array port `{pname}` must be connected to a declared \
                     array of the same length (an expression has no array value)"
                ),
            );
            return;
        };
        let actual_len = self
            .nets
            .get(actual_id as usize)
            .map(|n| n.array_len)
            .unwrap_or(1);
        let actual_w = self.nets.get(actual_id as usize).map(|n| n.width);
        let child_w = self.nets.get(child_id as usize).map(|n| n.width);
        let actual_dims = self.array_dims.get(&actual_id).cloned();
        let child_dims = self.array_dims.get(&child_id).cloned();
        let actual_desc = self.array_dim_desc.get(&actual_id).cloned();
        let child_desc = self.array_dim_desc.get(&child_id).cloned();
        self.lex.scope_restore(saved);
        // IEEE 1800 §7.6 makes an unpacked array connection correspond by POSITION,
        // not by index — for `[3:0]` the FIRST element is index 3. This wiring is
        // flat-index to flat-index, which is the same thing only when both sides run
        // the same way: measured, child `[0:3]` into parent `[3:0]` gave 4 where
        // iverilog gives 1, silently. Refuse rather than reverse, because reversing
        // is a second correspondence rule and this one has no test corpus yet.
        if actual_desc != child_desc {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "unpacked array port `{pname}` and the connected signal have \
                     opposite dimension directions (IEEE 1800 §7.6 pairs elements by \
                     POSITION, so `[0:3]` into `[3:0]` reverses them — declare both \
                     the same way)"
                ),
            );
            return;
        }
        // The GEOMETRY must match, not just the flattened element count: `o [4]`
        // connected to `b [2][2]` has eight elements on both sides and wired silently,
        // where iverilog says "Unpacked dimensions are not compatible".
        if actual_dims != child_dims {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "unpacked array port `{pname}` and the connected signal have \
                     different unpacked dimensions (same element count is not enough — \
                     the shapes must match)"
                ),
            );
            return;
        }
        // …and so must the ELEMENT width. The scalar port path truncates silently
        // here, but an array is a new shape and iverilog rejects it outright
        // ("Element types are not compatible in array assignment"), so this one is
        // loud rather than bug-compatible with the scalar path.
        if actual_w != child_w {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "unpacked array port `{pname}` has {}-bit elements but the connected \
                     signal has {}-bit elements",
                    child_w.unwrap_or(0),
                    actual_w.unwrap_or(0)
                ),
            );
            return;
        }
        if actual_len != child_len {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "unpacked array port `{pname}` has {child_len} elements but the \
                     connected signal has {actual_len}"
                ),
            );
            return;
        }
        // An `inout` ARRAY port takes the input direction, exactly as the scalar path
        // does — but the scalar path SAYS so (W3056 "approximated as one-directional")
        // and this one took its `continue` before that arm, so a known approximation
        // became silent on the new shape. iverilog refuses `inout` unpacked ports
        // outright, so the warning is already more than the oracle offers.
        if matches!(dir, ir::PortDir::Inout) {
            self.warn(&format!(
                "inout array port `{pname}` approximated as one-directional (parent→child)"
            ));
        }
        for w in 0..child_len {
            let (dst, src) = match dir {
                ir::PortDir::Output => (actual_id, child_id),
                _ => (child_id, actual_id),
            };
            let widx_r = self.const_u32_expr(w, 32);
            let widx_l = self.const_u32_expr(w, 32);
            let rhs = self.push_expr(ir::Expr::Signal {
                net: src,
                word: Some(widx_r),
            });
            if matches!(dir, ir::PortDir::Inout) {
                self.inout_actual_exprs.push(rhs);
            }
            // R14: a per-element port hookup vita synthesized — `port` is the
            // honest kind (there is no `assign` keyword in the source).
            //
            // R3: every element row carries the SAME `conn.span`, and that is
            // honest rather than a shortcut: the source really does contain one
            // connection here (`.p(arr)`), and the split into `child_len` rows
            // is vita's — this IR has no whole-array value, so "connect the
            // array" IS N cont-assigns (see this function's doc). A reader
            // seeing N rows at one `file:line:col` is reading the truth; the
            // element index is the row's `index`, not its location.
            self.push_cont_assign_port(
                ir::ContAssign {
                    lhs: ir::Lvalue {
                        chunks: vec![ir::LvalChunk {
                            net: dst,
                            word: Some(widx_l),
                            offset: None,
                            width: None,
                            kind: ir::SelKind::Bit,
                        }],
                    },
                    rhs,
                    delay: None,
                },
                conn.span,
            );
        }
    }

    /// `is_root` — this instance is a TOP, nothing instantiated it. A top's ports are
    /// unconnected BY DEFINITION (that is what being a top means), so the dangling-output
    /// warning below is noise there, not a finding: neither iverilog (even `-Wall`) nor
    /// verilator says anything. ⚠️ The binding is NOT a usable proxy for this — a CHILD
    /// written `dut u();` reaches here with an empty binding too, and for that one the
    /// warning is real information. The caller knows which it is (`parent_inst.is_none()`).
    pub(crate) fn wire_ports(
        &mut self,
        module: &ast::ModuleDecl,
        binding: PortBinding<'_>,
        parent_prefix: &crate::ScopeRef,
        is_root: bool,
        inst_span: Option<ast::Span>,
    ) {
        let ports = port_list_dirs(module);
        // H15v (§5.2 Q-WEXTPOS fix F1, P5 ; fix S, U2): this instance's located connections,
        // one per port as (port index, the connection's expression as an address, span) — a
        // debug run only ; an array port's element rows share their one entry, and two
        // ports a repeated name resolves to one connection share its node
        let mut wext_conns: Vec<(usize, usize, ast::Span)> = Vec::new();
        // `.*` wildcard (IEEE §23.3.2.5): connect every port the explicit list
        // does not name to a same-named NET or VARIABLE in the instantiating
        // scope. A same-named NET is connected; a same-named constant
        // (parameter/enum-label/function) or no match at all is a LOUD error
        // (iverilog: "did not find a matching identifier") — never a silent
        // connect-to-constant or float. Built once before the loop so the loop
        // can borrow the synthesized expressions.
        let wildcard_conns: Vec<(String, ast::Expr)> = match &binding {
            PortBinding::Named(v, true) => {
                // Decide each port in the PARENT scope (where a connection actual
                // resolves). `self.symbols` holds nets/variables only, so a hit
                // means a real signal — a parameter/enum-label is absent here.
                let saved = self.lex.scope_swap(parent_prefix);
                let mut synth = Vec::new();
                let mut missing = Vec::new();
                for (pname, _) in ports.iter() {
                    if v.iter().any(|c| self.conn_is_port(c, pname, &ports)) {
                        continue; // explicitly named (incl. an open `.p()`)
                    }
                    if self
                        .walk_key_net(&crate::lexscope::Use::spelt(pname))
                        .is_some()
                    {
                        synth.push(pname.clone());
                    } else {
                        missing.push(pname.clone());
                    }
                }
                self.lex.scope_restore(saved);
                for pname in missing {
                    self.error(
                        MsgCode::ElabPortMismatch,
                        &format!("`.*` wildcard found no net or variable matching port `{pname}`"),
                    );
                }
                synth
                    .into_iter()
                    .map(|pname| {
                        let id = ast::Ident {
                            id: hdl_ast::UseId::FORGED,
                            name: pname.clone(),
                            span: module.name.span,
                        };
                        let e = ast::Expr {
                            span: module.name.span,
                            kind: ast::ExprKind::Ident(ast::HierPath {
                                segments: vec![id],
                                span: module.name.span,
                            }),
                        };
                        (pname, e)
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        for (i, (pname, dir)) in ports.iter().enumerate() {
            // find the connection expr for this port (None ⇒ unconnected), and
            // WITH IT the span of that connection in the PARENT's instantiation
            // (R3: what a `kind:"port"` profile row reports as `file:line:col`).
            //
            // The two are resolved by ONE match on purpose. A separate lookup
            // for the span would be a second copy of the "which connection is
            // this port's" rule — including the `.*` fallback — and the failure
            // mode of drifting is a row pointing at a DIFFERENT port's text,
            // which reads as correct and sends the reader to the wrong line.
            let conn: Option<ConnSite<'_>> = match &binding {
                PortBinding::None => None,
                // A positional connection has no `.name` wrapper, so the
                // connection expression IS the whole of what was written and
                // its own span is the location.
                PortBinding::Positional(v) => v.get(i).and_then(|o| o.as_ref()).map(|e| ConnSite {
                    expr: e,
                    span: Some(e.span),
                }),
                PortBinding::Named(v, _) => {
                    match v.iter().find(|c| self.conn_is_port(c, pname, &ports)) {
                        // `PortConn::span` covers `.p(expr)` (and the `.p`
                        // shorthand) from the `.` onward, so the COLUMN names the
                        // PORT. That is what tells apart several connections
                        // written on one line — the actual's span cannot, because
                        // `.a(x)` and `.b(x)` would both point at the same `x`.
                        Some(c) => c.value.as_ref().map(|e| ConnSite {
                            expr: e,
                            span: Some(c.span),
                        }),
                        // Not explicitly named → a `.*` wildcard same-name
                        // reference, if one was synthesized for this port. Those
                        // carry NO span of their own: the `ast::Expr` above is
                        // built HERE and stamped with `module.name.span`, which is
                        // the CHILD MODULE's declared name — one location shared by
                        // every instance of the module and by every port of each.
                        // Reporting it would be a location that does not survive
                        // being followed, so a `.*` row stays honestly unlocated.
                        None => wildcard_conns
                            .iter()
                            .find(|(n, _)| n == pname)
                            .map(|(_, e)| ConnSite {
                                expr: e,
                                span: None,
                            }),
                    }
                }
            };
            // v5 ⑥ (D): interface-typed port → symbol aliasing, not wiring.
            if let Some(iref) = ansi_iface_ref(module, pname) {
                match conn {
                    Some(c) => self.bind_iface_port(iref, pname, c.expr, parent_prefix),
                    None => self.error(
                        MsgCode::ElabPortMismatch,
                        &format!("interface port `{pname}` left unconnected"),
                    ),
                }
                continue;
            }
            let Some(conn) = conn else {
                // unconnected port.
                // §3 ⑥: silent for a ROOT. Measured on serv: auto-top elaborates the
                // library modules `serv_rf_top` and `servile_rf_mem_if` as independent
                // roots — which is what IEEE 1364 and iverilog both do, so the ROOT
                // SELECTION is not the defect the queue line took it for — and every one
                // of their output ports then reported as "left unconnected", 19 warnings
                // that say nothing an author can act on. Pinning `--top tb` hid it only
                // because that testbench happens to have no ports; a single explicitly
                // pinned top WITH one warns just the same.
                if !is_root {
                    match dir {
                        ir::PortDir::Output => {
                            self.warn(&format!("output port `{pname}` left unconnected"));
                        }
                        ir::PortDir::Inout => {
                            self.warn(&format!("inout port `{pname}` left unconnected"));
                        }
                        // ⭐ The asymmetry ran OPPOSITE to the consequence. A dangling
                        // OUTPUT discards a value; a dangling INPUT *manufactures* one
                        // — `z` at time 0 — and propagates it through everything the
                        // child computes. The first was warned about and the second was
                        // silent, so the only unconnected port that can produce a wrong
                        // answer was the one nothing said anything about, and the
                        // author learned about it as a mismatching digest much later.
                        _ => {
                            self.warn(&format!(
                                "input port `{pname}` left unconnected — it floats at \
                                 `z`, and every value the instance derives from it is \
                                 unknown (tie it off explicitly)"
                            ));
                        }
                    }
                }
                continue;
            };
            if cfg!(debug_assertions) {
                if let Some(sp) = conn.span {
                    wext_conns.push((i, crate::wext::conn_expr_addr(conn.expr), sp));
                }
            }

            // child port net id (current scope is the child).
            let child_id = {
                let key = self.lex.at_cur(pname);
                *self.symbols.get_at(&key).unwrap_or(&POISON_NET)
            };
            let child_witness = self.lex.scope_witness();

            // An UNPACKED ARRAY port connects ELEMENT BY ELEMENT. There is no
            // whole-array value in this IR — a single `ContAssign` over the whole net
            // would read (or write) word 0 only — so one cont-assign per element is
            // what "connect the array" means here. Both sides must be arrays of the
            // same length; anything else is loud, never a partial wiring.
            let child_len = self
                .nets
                .get(child_id as usize)
                .map(|n| n.array_len)
                .unwrap_or(1);
            if child_len > 1 {
                self.wire_array_port(child_id, child_len, *dir, pname, conn, parent_prefix);
                self.lex.scope_witness_check(&child_witness);
                continue;
            }
            match dir {
                // INPUT: child_port = parent_expr  (rhs lowered in PARENT scope).
                ir::PortDir::Input | ir::PortDir::Inout => {
                    if matches!(dir, ir::PortDir::Inout) {
                        self.warn(&format!(
                            "inout port `{pname}` approximated as one-directional (parent→child)"
                        ));
                    }
                    self.lex.scope_witness_check(&child_witness);
                    let saved = self.lex.scope_swap(parent_prefix);
                    // §11.6: the actual is in the child port's width context, so a
                    // fill grows to it (non-fill ⇒ byte-identical via lower_expr).
                    let pw = self
                        .nets
                        .get(child_id as usize)
                        .map(|n| n.width)
                        .unwrap_or(32);
                    let rhs = self.lower_ctx_or_plain(conn.expr, pw);
                    if matches!(dir, ir::PortDir::Inout) {
                        // The child may drive what it is connected to, and no IR says
                        // so: the sole-writer check reads this (`cont_array.rs`).
                        self.inout_actual_exprs.push(rhs);
                    }
                    self.lex.scope_restore(saved);
                    let lhs = whole_net_lvalue(child_id);
                    self.push_cont_assign_port(
                        ir::ContAssign {
                            lhs,
                            rhs,
                            delay: None,
                        },
                        conn.span,
                    );
                }
                // OUTPUT: parent_lval = child_port  (lval lowered in PARENT scope).
                ir::PortDir::Output => {
                    self.lex.scope_witness_check(&child_witness);
                    let saved = self.lex.scope_swap(parent_prefix);
                    let lhs = match expr_to_lvalue(conn.expr) {
                        Some(lv) => self.lower_lvalue(&lv),
                        None => {
                            self.error(
                                MsgCode::ElabPortMismatch,
                                &format!(
                                    "output port `{pname}` connected to a non-lvalue expression"
                                ),
                            );
                            ir::Lvalue {
                                chunks: vec![whole_net_chunk(POISON_NET)],
                            }
                        }
                    };
                    self.lex.scope_restore(saved);
                    let rhs = self.push_expr(ir::Expr::Signal {
                        net: child_id,
                        word: None,
                    });
                    self.push_cont_assign_port(
                        ir::ContAssign {
                            lhs,
                            rhs,
                            delay: None,
                        },
                        conn.span,
                    );
                }
                ir::PortDir::Internal => {
                    // a non-port net in the header list — module-decl bug.
                    self.error(MsgCode::ElabPortMismatch, "connection to a non-port net");
                }
            }
        }

        // H15v (§5.2 Q-WEXTPOS fix F1, P5 (i), (ii)): each connection its own text, never the
        // instance item's (a debug run only)
        crate::wext::check_conn_spans(&wext_conns, inst_span);

        // Fix 2 (Finding M2): detect connections that match NO declared port.
        // Symmetric with bind_params' surplus-positional / unknown-named checks.
        match &binding {
            PortBinding::None => {}
            PortBinding::Positional(v) => {
                if v.len() > ports.len() {
                    self.error(
                        MsgCode::ElabPortMismatch,
                        &format!(
                            "instance of `{}` has {} positional connection(s) but the module declares {} port(s)",
                            module.name.name,
                            v.len(),
                            ports.len()
                        ),
                    );
                }
            }
            PortBinding::Named(v, _) => {
                for c in v.iter() {
                    let unknown = if self.nr.is_formal(c.name.id) {
                        self.nr.formal(c.name.id, &ports).is_none()
                    } else {
                        !ports.iter().any(|(pname, _)| pname == &c.name.name)
                    };
                    if unknown {
                        self.error(
                            MsgCode::ElabPortMismatch,
                            &format!(
                                "connection `.{}(...)` names no port of module `{}`",
                                c.name.name, module.name.name
                            ),
                        );
                    }
                }
            }
        }
    }

    // ── PASS 1a: ANSI ports → nets ─────────────────────────────────
    /// `scope`: `Module` for a module instance's header, `Iface` for an interface's (the
    /// declaration fact, `wext.rs` A1, is recorded for a module's ports only).
    pub(crate) fn elaborate_ports(&mut self, ports: &ast::PortList, scope: wext::DeclScope) {
        if let ast::PortList::Ansi(list) = ports {
            // Each port's type text, `[start, name)`. A continuation port (`output logic
            // [1:0] a, b`) inherits its range from the port that wrote it.
            let type_texts: Vec<(u32, u32)> =
                list.iter().map(|p| (p.span.lo, p.name.span.lo)).collect();
            for p in list {
                if p.iface.is_some() {
                    // v5 ⑥ (D): an interface-typed port creates NO net — its
                    // members alias the connected instance's nets at binding.
                    continue;
                }
                // An omitted kind is the default net type.
                let kind = self.port_net_kind(p.dtype.port(), &p.shape_param);
                // §7.4.2 / §4.5.359: a port declared with a negative bound
                // (`input logic [-3:0] p`) is sized `|msb-lsb|+1` like any other net.
                // The opt-in and `record_declared_bounds` below are one unit.
                let odd_bound = self.declared_odd_bound(p.dtype.range.as_ref()).is_some();
                let (mut width, mut msb, lsb, signed) = self.range_to_dims_opt(
                    self.shape_kind(kind, &p.shape_param),
                    p.dtype.range.as_ref(),
                    self.shape_signed(p.dtype.signed, &p.shape_param),
                    odd_bound,
                );
                // A packed multi-dim port (`input [1:0][7:0] m`) is a flat vector.
                let packed_ext = self.packed_extents(p.dtype.range.as_ref(), p.dtype.packed_dims());
                if !p.dtype.packed_dims().is_empty() {
                    width =
                        hdl_ast::range_rules::dims_width_sat(packed_ext.iter().map(|&(_, w, _)| w));
                    msb = width.saturating_sub(1);
                }
                let dir = map_port_dir(p.dir);
                let init = default_init(kind, width);
                // UNPACKED dims (`output logic [7:0] o [4]`, IEEE 1800 §23.2.2.3) —
                // same computation and same cap as `elaborate_netvar_decl`, because
                // a port array IS a net array; only the declaration site differs.
                let dim_extents = self.array_dim_extents(&p.unpacked);
                let array_len =
                    hdl_ast::range_rules::dims_width_sat(dim_extents.iter().map(|&(_, n)| n));
                if (array_len as u64) > MAX_ARRAY_LEN {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "unpacked array port `{}` has {} elements (cap {MAX_ARRAY_LEN})",
                            p.name.name, array_len
                        ),
                    );
                    continue;
                }
                let net = self.nets.len() as u32;
                self.add_net_decl(
                    &p.name.name,
                    &Decl::of(&p.name),
                    ir::NetVar {
                        kind: map_net_kind_or_wire(kind),
                        width,
                        msb,
                        lsb,
                        signed,
                        array_len: array_len.max(1),
                        dir,
                        init,
                    },
                );
                // §5.2 Q-WREXT C2 (A1): what this port declaration knew (`wext.rs`).
                // Q-NETSHAPE: the declared shape is that row's record; kept here until it is.
                self.record_decl_fact(
                    net,
                    (scope == wext::DeclScope::Module).then_some(wext::DeclSite::AnsiPort),
                    kind,
                    dir,
                    p.shape_param.is_some(),
                );
                self.record_declared_bounds(&p.name.name, p.dtype.range.as_ref());
                // §3.a ⑤ⓚ: an ANSI struct port other than `inout` (`struct_arm.rs`).
                if p.unpacked.is_empty() && p.dir != ast::PortDir::Inout {
                    self.record_pattern_target(&p.name.name, &p.pattern_members);
                }
                if p.unpacked.is_empty()
                    && p.shape_param.is_none()
                    && type_texts.iter().any(|&(lo, first)| {
                        packed_pattern::first_dim_written(lo, first, p.dtype.range.as_ref())
                    })
                {
                    if let Some(&(_, n, _)) = packed_ext.first() {
                        self.record_packed_default_target(&p.name.name, n);
                    }
                }
                if !p.dtype.packed_dims().is_empty() {
                    if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&p.name.name)) {
                        self.packed_dims.insert(id, packed_ext);
                    }
                }
                if !p.unpacked.is_empty() {
                    if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&p.name.name)) {
                        if cont_array::inline_elem_type(
                            p.span.lo,
                            p.name.span.lo,
                            p.dtype.range.as_ref(),
                            p.dtype.packed_dims(),
                            p.shape_param.is_some(),
                        ) {
                            self.inline_elem_arrays.insert(id);
                        } else if cont_array::typedef_elem_type(
                            p.integral_typedef,
                            p.shape_param.is_some(),
                        ) {
                            self.typedef_elem_arrays.insert(id);
                        }
                    }
                }
                // MULTI-DIM (or non-zero-based) unpacked geometry, exactly as
                // `elaborate_netvar_decl` registers it. `array_len` alone is the
                // flattened count; without the per-dim extents a two-index write
                // `o[i][0]` cannot compute its flat element and the port read all-X
                // while the same array declared as an ordinary net worked.
                if dim_extents.len() >= 2 || dim_extents.iter().any(|&(lo, _)| lo != 0) {
                    if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&p.name.name)) {
                        self.array_dims.insert(id, dim_extents.clone());
                    }
                }
                // Declared per-dim DIRECTION, exactly as `elaborate_netvar_decl`
                // records it. A port array needs it for the same reason an ordinary
                // array does — and `wire_array_port` needs it to refuse a connection
                // whose two sides run in opposite directions.
                let pdesc: Vec<bool> = p
                    .unpacked
                    .iter()
                    .map(|d| match d {
                        ast::Dim::Range(r) => self.range_facts_pair(r).is_ok_and(|f| f.desc()),
                        _ => false,
                    })
                    .collect();
                if pdesc.iter().any(|&d| d) {
                    if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&p.name.name)) {
                        self.array_dim_desc.insert(id, pdesc);
                    }
                }
                // SYS-INTRO descriptor for the port. Without this a multi-dim packed
                // port would fall back to a single derived dim (silent-wrong
                // $size/$dimensions) — and the UNPACKED half was `&[]` because ports
                // could not carry unpacked dims at all until they parsed.
                if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&p.name.name)) {
                    self.record_dim_desc(
                        id,
                        kind,
                        p.dtype.range.as_ref(),
                        p.dtype.packed_dims(),
                        &p.unpacked,
                    );
                }
                // WAND/WOR: a port net declared `output wand`/`wor` (etc.) also
                // needs its resolution-kind sidecar — multi-driven INSIDE the
                // module (≥2 internal `assign`s) resolves wired-AND/OR, not wire.
                if matches!(kind, ast::NetVarKind::Wand | ast::NetVarKind::Wor) {
                    if let Some(&id) = self.symbols.get_at(&self.lex.at_cur(&p.name.name)) {
                        if matches!(kind, ast::NetVarKind::Wand) {
                            self.wired_and_nets.insert(id);
                        } else {
                            self.wired_or_nets.insert(id);
                        }
                    }
                }
                if !net_kind_supported(kind) {
                    self.error(
                        MsgCode::ElabUnsupported,
                        "unsupported net/var kind on port (v1)",
                    );
                }
            }
        }
        // NonAnsi/None: dir comes from body PortDecls; v1 leaves ports Internal
        // unless ANSI. (Body PortDecl dir-merge is a small follow-up.)
    }

    /// Direction of a body-declared net: Input/Output/Inout if it appears in the
    /// port list, else Internal.
    pub(crate) fn dir_for_name(
        &mut self,
        name: &str,
        ports: &ast::PortList,
        body: &[ast::ModuleItem],
    ) -> ir::PortDir {
        match ports {
            ast::PortList::Ansi(list) => list
                .iter()
                .find(|p| p.name.name == name)
                .map(|p| map_port_dir(p.dir))
                .unwrap_or(ir::PortDir::Internal),
            ast::PortList::NonAnsi(names) => {
                if names.iter().any(|i| i.name == name) {
                    // Fix 4: merge the body PortDecl direction (`output reg y;`)
                    // just like `port_list_dirs` does — no more silent Input
                    // default for a non-ANSI `output`/`inout` port.
                    body.iter()
                        .find_map(|it| match it {
                            ast::ModuleItem::PortDecl(pd)
                                if pd.names.iter().any(|x| x.name == name) =>
                            {
                                Some(map_port_dir(pd.dir))
                            }
                            _ => None,
                        })
                        .unwrap_or(ir::PortDir::Input)
                } else {
                    ir::PortDir::Internal
                }
            }
            ast::PortList::None => ir::PortDir::Internal,
        }
    }

    /// If `base` is a direct single-segment net `Ident`, normalize the offset by its
    /// declared range; otherwise (a computed/concat base, range `[?:0]`) leave it raw.
    /// If `path` is a multi-segment KNOWN dotted symbol — an interface-member alias
    /// (`bi.data`, inserted at port-binding) — return its net. `None` for a
    /// hierarchical cross-instance ref (NOT in `lookup_net_scoped`; it defers via
    /// `hier_chain`) or a non-net dotted access (a class field). Confines the
    /// offset-normalization multi-seg arms below to interface members.
    pub(crate) fn iface_member_net(&self, path: &ast::HierPath) -> Option<u32> {
        if path.segments.len() < 2 {
            return None;
        }
        let joined = path
            .segments
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>()
            .join(".");
        self.lookup_net_scoped(&if path.segments.len() == 1 {
            crate::lexscope::Use::of(&path.segments[0])
        } else {
            crate::lexscope::Use::spelt(&joined)
        })
    }

    /// Peel a TOP-LEVEL named-sequence reference (a bare-ident `Boolean` or an
    /// `Instance`) to its declared body, recursing through a chain (`s1`→`s2`→body),
    /// so the materialize dispatch sees the real top-level shape (notably a top-level
    /// `within`). Returns an owned clone; non-name shapes (Delay/Repeat/literal
    /// Within/…) and unknown names are returned as-is (their nested named references
    /// are still resolved later by `expand_sequence`). Cycle-guarded: a recursive top
    /// sequence is loud and collapses to `1'b0`.
    pub(crate) fn resolve_named_top(&mut self, seq: &ast::Sequence) -> ast::Sequence {
        let name = match seq {
            ast::Sequence::Boolean(e) => match &e.kind {
                ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                    Some(p.segments[0].name.clone())
                }
                _ => None,
            },
            ast::Sequence::Instance { name, args, .. } if args.is_empty() => {
                Some(name.name.clone())
            }
            _ => None,
        };
        let Some(name) = name else {
            return seq.clone();
        };
        let Some(decl) = self.seq_table.get(&name).cloned() else {
            return seq.clone(); // a real net / unknown name — leave it for expand_sequence
        };
        // A bare top-level reference (`s |-> …`) passes ZERO actuals; a parameterized
        // sequence needs its formals bound. Mirror `inline_named_sequence`'s arity
        // error (review 2026-06-16: this path was peeling `decl.body` with the formals
        // left as net references — silent-wrong when a formal name shadowed a real
        // net). Every sibling path (expand_sequence Boolean/Call/Instance, property
        // collect) already arity-checks; close the hole here too.
        if !decl.formals.is_empty() {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "named sequence `{}` expects {} formal argument(s), got 0",
                    name,
                    decl.formals.len()
                ),
            );
            return ast::Sequence::Boolean(sva_zero(decl.span));
        }
        if self.sva_inline_stack.iter().any(|n| n == &name) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!("recursive sequence `{}` is illegal (IEEE 1800 §16.8)", name),
            );
            return ast::Sequence::Boolean(sva_zero(decl.span));
        }
        self.sva_inline_stack.push(name);
        let r = self.resolve_named_top(&decl.body);
        self.sva_inline_stack.pop();
        r
    }
}
