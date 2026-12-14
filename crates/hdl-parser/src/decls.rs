//! net & variable declarations — split out of the original `hdl-parser` lib.rs (mechanical move).

use super::*;

/// The default signedness of a declared kind when no `signed`/`unsigned` is given:
/// the 2-state integer atom types (and `integer`) default SIGNED (IEEE §6.11.1);
/// nets / `reg` / `logic` / `bit` default unsigned.
pub(crate) fn atom_default_signed(kind: Option<NetVarKind>) -> bool {
    matches!(
        kind,
        Some(
            NetVarKind::Byte
                | NetVarKind::Shortint
                | NetVarKind::Int
                | NetVarKind::Longint
                | NetVarKind::Integer
        )
    )
}

impl Parser<'_, '_> {
    /// Parse an optional signing qualifier. Returns `Some(true)` for `signed`,
    /// `Some(false)` for `unsigned`, `None` for neither — so the caller can apply
    /// the TYPE's default (2-state atom types default signed, reg/wire/logic/bit
    /// default unsigned). Conflating `unsigned` with "absent" lost the distinction
    /// for atom types (`int unsigned` was treated as signed).
    pub(crate) fn opt_signed(&mut self) -> Option<bool> {
        if self.eat_kw(Kw::Unsigned) {
            return Some(false);
        }
        if self.eat_kw(Kw::Signed) {
            return Some(true);
        }
        None
    }

    pub(crate) fn net_var_kind(&self) -> Option<NetVarKind> {
        use Kw::*;
        match self.peek() {
            Some(TokenKind::Word(WordKind::Keyword(k))) => Some(match k {
                Wire => NetVarKind::Wire,
                Tri => NetVarKind::Tri,
                Wand => NetVarKind::Wand,
                Triand => NetVarKind::Triand,
                Wor => NetVarKind::Wor,
                Trior => NetVarKind::Trior,
                Tri0 => NetVarKind::Tri0,
                Tri1 => NetVarKind::Tri1,
                Supply0 => NetVarKind::Supply0,
                Supply1 => NetVarKind::Supply1,
                Trireg => NetVarKind::Trireg,
                Uwire => NetVarKind::Uwire,
                Reg => NetVarKind::Reg,
                Logic => NetVarKind::Logic,
                Integer => NetVarKind::Integer,
                Real => NetVarKind::Real,
                Realtime => NetVarKind::Realtime,
                Time => NetVarKind::Time,
                Event => NetVarKind::Event,
                String => NetVarKind::String,
                Bit => NetVarKind::Bit,
                Byte => NetVarKind::Byte,
                Shortint => NetVarKind::Shortint,
                Int => NetVarKind::Int,
                Longint => NetVarKind::Longint,
                _ => return None,
            }),
            _ => None,
        }
    }

    /// Decide ANSI vs non-ANSI by the FIRST token inside `(`: a direction keyword
    /// ⇒ ANSI. A bare identifier ⇒ non-ANSI name list. (Documented PR1 limitation,
    /// verdict H2/M1: a malformed ANSI header beginning with a bare net/var kind —
    /// e.g. illegal `module m(reg x)` — is routed to non-ANSI and errors in the body.
    /// Strict V2005 non-ANSI headers are bare-name-only, so this is correct for scope.)
    pub(crate) fn parse_port_list(&mut self) -> PortList {
        self.ansi_prev_struct = None;
        if self.peek() != Some(TokenKind::LParen) {
            return PortList::None;
        }
        self.bump(); // '('
        if self.peek() == Some(TokenKind::RParen) {
            self.bump();
            return PortList::Ansi(Vec::new());
        }
        let ansi = matches!(
            self.peek(),
            Some(TokenKind::Word(WordKind::Keyword(
                Kw::Input | Kw::Output | Kw::Inout
            )))
        ) ||
            // v5 ⑥: `module m(intf bus, …)` — an interface-typed first port:
            // Ident followed by Ident (`intf bus`) or Dot (`intf.mp bus`).
            (matches!(self.peek(), Some(TokenKind::Word(WordKind::Ident)))
                && matches!(
                    self.peek_at(1),
                    Some(TokenKind::Word(WordKind::Ident) | TokenKind::Dot)
                ));
        if ansi {
            let mut ports: Vec<AnsiPort> = Vec::new();
            loop {
                let prev = ports.last().cloned(); // for dir + type/range inheritance
                let port = self.parse_ansi_port(prev.as_ref());
                ports.push(port);
                if !self.eat(TokenKind::Comma) {
                    break;
                }
            }
            self.expect(TokenKind::RParen, "')'");
            PortList::Ansi(ports)
        } else {
            let mut names = Vec::new();
            loop {
                if let Some(id) = self.ident() {
                    names.push(id);
                }
                if !self.eat(TokenKind::Comma) {
                    break;
                }
            }
            self.expect(TokenKind::RParen, "')'");
            PortList::NonAnsi(names)
        }
    }

    /// `prev = None` ⇒ first ANSI port; a missing direction is then an ERROR
    /// (verdict M4: don't silently default the first port to Input). A comma-continued
    /// port with no direction inherits the previous port's direction; a PURE
    /// continuation (`input [7:0] a, b`) that also omits its own type/range/signed
    /// inherits those too, so both `a` and `b` are `[7:0]` (IEEE 1800 §23.2.2.1).
    pub(crate) fn parse_ansi_port(&mut self, prev: Option<&AnsiPort>) -> AnsiPort {
        let start = self.cur_span();
        // v5 ⑥: interface-typed port `intf p` / `intf.mp p` — an Ident in the
        // type position followed by Ident/Dot. No direction, no range.
        //
        // Guard: if the current Ident is a registered typedef name and the next
        // token is an Ident (port name), this is `typedef_t portname` — a typedef
        // port in a comma-continuation context (e.g. `input byte_t a, word_t c`).
        // Skip the interface heuristic so try_port_typedef() handles it below.
        // (typedef_t followed by `.` cannot be a valid typedef port, so the `.`
        // case is intentionally left to the interface heuristic.)
        let is_typedef_portname_shape = matches!(
            self.peek_at(1),
            Some(TokenKind::Word(WordKind::Ident)) | Some(TokenKind::EscapedIdent)
        ) && self.peek_typedef_name().is_some();
        if !is_typedef_portname_shape
            && matches!(self.peek(), Some(TokenKind::Word(WordKind::Ident)))
            && matches!(
                self.peek_at(1),
                Some(TokenKind::Word(WordKind::Ident) | TokenKind::Dot)
            )
        {
            let iface = self.ident().unwrap();
            let modport = if self.eat(TokenKind::Dot) {
                self.ident()
            } else {
                None
            };
            let name = self.ident().unwrap_or(Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: String::new(),
                span: self.cur_span(),
            });
            let ispan = iface.span;
            return AnsiPort {
                dir: PortDir::Input, // placeholder — iface ports carry no dir
                dtype: hdl_ast::DataType::new_port(None, false, None, Vec::new()),
                name,
                unpacked: Vec::new(),
                default: None,
                shape_param: None,
                integral_typedef: false,
                pattern_members: Vec::new(),
                iface: Some(IfaceRef {
                    iface,
                    modport,
                    span: ispan,
                }),
                span: start.to(self.prev_span()),
            };
        }
        let explicit_dir = match self.peek() {
            Some(TokenKind::Word(WordKind::Keyword(Kw::Input))) => {
                self.bump();
                Some(PortDir::Input)
            }
            Some(TokenKind::Word(WordKind::Keyword(Kw::Output))) => {
                self.bump();
                Some(PortDir::Output)
            }
            Some(TokenKind::Word(WordKind::Keyword(Kw::Inout))) => {
                self.bump();
                Some(PortDir::Inout)
            }
            _ => None,
        };
        let dir = match (explicit_dir, prev.map(|p| p.dir)) {
            (Some(d), _) => d,
            (None, Some(prev_dir)) => prev_dir, // inherit
            (None, None) => {
                self.error("port direction (first ANSI port must specify one)");
                PortDir::Input
            } // recover as Input
        };
        let mut net_or_var = self.net_var_kind();
        if net_or_var.is_some() {
            self.bump();
        }
        // `input mode_e m` — a typedef name as the port type (typedef-recognition
        // family). When no built-in kind keyword matched, a simple vector/enum
        // typedef resolves to its (kind, signed, range); the typedef name carries
        // the range, so the normal signed/range/packed reads are SKIPPED for it
        // (they would otherwise consume the port NAME). Built-in path unchanged.
        let pre_info = self.peek_typedef_name();
        let pre_tyname = self.type_name_key();
        let mut continued = false;
        let pre_shape = pre_info.as_ref().and_then(|i| i.shape_param.clone());
        let alias_ty = if net_or_var.is_none() {
            self.try_alias_port()
        } else {
            None
        };
        let alias_port = alias_ty.is_some();
        let typedef_ty = if alias_port {
            alias_ty
        } else if net_or_var.is_none() {
            self.try_port_typedef()
        } else {
            None
        };
        // §3.b cont-array-typedef-elem: only when the typedef path resolved the type.
        let mut integral_typedef =
            typedef_ty.is_some() && pre_info.as_ref().is_some_and(Self::integral_typedef);
        // §3.a ⑤ⓚ: as `parse_typed_decl` — the resolved struct type's members, when no
        // packed dimension follows the type name (checked below).
        let mut pattern_members = if typedef_ty.is_some() {
            pre_info
                .as_ref()
                .and_then(|i| i.pattern_members.clone())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        // §3 ⑤ⓕ: only when the typedef path actually resolved the port's type.
        let shape_param = typedef_ty
            .is_some()
            .then_some(pre_shape.clone())
            .flatten()
            .map(|n| Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: n,
                span: start,
            });
        // EXT2-E1: a packed-struct typedef port carries a layout name to bind
        // once the port NAME is known (below), so `c.field` desugars.
        let mut port_struct_name: Option<String> = None;
        // §4.5.425 (review B F1): the member desugar on a packed ELEMENT applies to
        // exactly ONE packed dim after the typedef (`cfg_t [1:0] r` — `r[i]` is the
        // struct); with two (`cfg_t [1:0][2:0] r`) `r[i]` is a sub-array and both
        // oracles refuse `r[i].field`, so the name joins no member set (loud).
        let mut typedef_one_dim = false;
        // §3 ⑤: an unpacked-array typedef's own dims, landed on the port below
        // (after its NAME, where a port's dims are read).
        let mut typedef_unpacked: Vec<Dim> = Vec::new();
        let (mut signed, mut range, mut packed) =
            if let Some((k, s, r, sn, extra, unp, inner_packed)) = typedef_ty {
                net_or_var = Some(k);
                port_struct_name = sn;
                typedef_one_dim = extra.len() == 1;
                integral_typedef &= self.bounds_source_literal(None, &extra);
                if !extra.is_empty() {
                    pattern_members.clear();
                }
                typedef_unpacked = unp;
                // §3.a ⑤: the typedef's own INNER packed dims come after whatever
                // the dims written before the port name produced — the same
                // composition `parse_typed_decl` does for `t_t [1:0] v;`.
                let (sg, rg, mut pk) = self.typedef_dims_layout(s, r, extra);
                pk.extend(inner_packed);
                (sg, rg, pk)
            } else {
                (
                    self.signed_eff(net_or_var),
                    self.opt_range(),
                    self.opt_packed_dims(), // additional packed dims `[3:0][7:0]`
                )
            };
        // §4.5.156 (§3 全 site): reject an inline packed range/dim on a non-vector port
        // kind (`input byte [7:0] p`). A typedef-typed port has `net_or_var` set to the
        // typedef's resolved kind with its OWN range (an atom typedef has range=None →
        // no-op; a signed/packed atom typedef was already rejected at its decl), so no
        // valid typedef port over-rejects. A bare continuation has `net_or_var=None`.
        if let Some(k) = net_or_var {
            self.reject_packed_dims_on_nonvector(k, range.is_some() || !packed.is_empty());
        }
        // A pure continuation (no own direction/type/range/signed) inherits the
        // previous port's type — `input [7:0] a, b` ⇒ b is also `[7:0]`.
        if explicit_dir.is_none()
            && net_or_var.is_none()
            && range.is_none()
            && packed.is_empty()
            && !signed
        {
            if let Some(p) = prev {
                net_or_var = p.dtype.port();
                signed = p.dtype.signed;
                range = p.dtype.range.clone();
                packed = p.dtype.packed_dims().to_vec();
                integral_typedef = p.integral_typedef;
                pattern_members = p.pattern_members.clone();
                continued = true;
                // §4.5.425 (review B F3): `input cfg_t [1:0] a, b` — `b` is the same
                // struct (array) as `a`; without this only `a[i].field` desugared.
                if let Some((sn, one)) = self.ansi_prev_struct.clone() {
                    port_struct_name = Some(sn);
                    typedef_one_dim = one;
                }
            }
        } else {
            self.ansi_prev_struct = port_struct_name.clone().map(|sn| (sn, typedef_one_dim));
            self.ansi_prev_alias = alias_port;
        }
        let name = self.ident().unwrap_or(Ident {
            id: hdl_ast::UseId::UNNUMBERED,
            name: String::new(),
            span: self.cur_span(),
        });
        // EXT2-E1: bind a packed-struct port's NAME to its layout (mirrors the
        // tf-port path) so a body `c.field` desugars to a part-select on the
        // port's flat vector. Module-scoped like a `cfg_t c;` var binding.
        if let Some(sn) = &port_struct_name {
            self.bind_tf_port_struct(&name.name, sn);
        }
        // UNPACKED dims follow the NAME (`output logic [7:0] o [4]`) — the same
        // five lines `parse_decl_name_list` uses, so a port and an ordinary
        // declaration cannot disagree about what a dimension is.
        let mut unpacked = Vec::new();
        while self.at_dim_start() {
            match self.parse_dim() {
                Some(d) => unpacked.push(d),
                None => break,
            }
        }
        // §3 ⑤: the typedef's own unpacked dims. Same rule as `parse_typed_decl` —
        // refused when the port ALSO writes dims, because the resulting dimension
        // ORDER is a live oracle split.
        if !typedef_unpacked.is_empty() {
            if unpacked.is_empty() {
                unpacked = typedef_unpacked;
            } else {
                self.error(
                    "a port without its own unpacked dimensions (an unpacked-array typedef \
                     combined with port dimensions is unsupported in v1)",
                );
            }
        }
        if port_struct_name.is_some() {
            self.bind_port_struct_shape(
                &name.name,
                unpacked.len(),
                typedef_one_dim,
                !packed.is_empty(),
            );
            self.note_struct_port(&name.name, unpacked.is_empty() && packed.is_empty());
        }
        self.refuse_alias_port_tail(
            alias_port || (continued && self.ansi_prev_alias),
            !unpacked.is_empty(),
        );
        let default = if self.eat(TokenKind::Eq) {
            Some(self.expr(0))
        } else {
            None
        };
        let ty = if continued {
            self.ansi_prev_pattern_ty.clone().unwrap_or_default()
        } else {
            pre_tyname
        };
        if !pattern_members.is_empty() {
            self.note_pattern_use(&ty, start.lo);
        }
        self.ansi_prev_pattern_ty = Some(ty);
        AnsiPort {
            dir,
            dtype: hdl_ast::DataType::new_port(net_or_var, signed, range, packed),
            name,
            unpacked,
            default,
            iface: None,
            shape_param,
            integral_typedef,
            pattern_members,
            span: start.to(self.prev_span()),
        }
    }

    pub(crate) fn parse_port_decl(&mut self) -> Option<PortDecl> {
        let start = self.cur_span();
        let dir = match self.peek() {
            Some(TokenKind::Word(WordKind::Keyword(Kw::Input))) => {
                self.bump();
                PortDir::Input
            }
            Some(TokenKind::Word(WordKind::Keyword(Kw::Output))) => {
                self.bump();
                PortDir::Output
            }
            _ => {
                self.bump();
                PortDir::Inout
            }
        };
        let mut net_or_var = self.net_var_kind();
        if net_or_var.is_some() {
            self.bump();
        }
        // `input byte_t a;` — a typedef name as a non-ANSI port type (mirrors the
        // ANSI path; typedef-recognition family §4.5.36 ALL-variants).
        let pre_shape = self.peek_typedef_name().and_then(|i| i.shape_param);
        let typedef_ty = if net_or_var.is_none() {
            self.try_port_typedef()
        } else {
            None
        };
        // §3 ⑤ⓕ: the non-ANSI twin of the ANSI port's shape carry.
        let shape_param = typedef_ty
            .is_some()
            .then_some(pre_shape)
            .flatten()
            .map(|n| Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: n,
                span: start,
            });
        let mut port_struct_name: Option<String> = None;
        // §3 ⑤ⓕ: the typedef's own UNPACKED dims, landed on every NAME below —
        // the non-ANSI binder's twin of the ANSI port carry.
        let mut typedef_unpacked: Vec<Dim> = Vec::new();
        let (signed, range) = if let Some((k, s, r, sn, extra, unp, inner_packed)) = typedef_ty {
            net_or_var = Some(k);
            port_struct_name = sn;
            if !extra.is_empty() {
                self.error(
                    "packed dimensions after a typedef name on a non-ANSI port are unsupported \
                     in v1 (write the port ANSI-style)",
                );
            }
            // §3.a ⑤: `PortDecl` has ONE range and no packed list, so a
            // multi-dimensional packed typedef cannot be carried here — the port
            // would silently flatten to its outermost dimension. The ANSI twin
            // carries it; this spelling stays loud, as it was before the slice.
            if !inner_packed.is_empty() {
                self.error(
                    "a multi-dim-packed typedef as a non-ANSI port type is unsupported in v1 \
                     (write the port ANSI-style)",
                );
            }
            typedef_unpacked = unp;
            (s, r)
        } else {
            (self.signed_eff(net_or_var), self.opt_range())
        };
        // §4.5.156 (§3 全 site): reject a packed range on a non-vector non-ANSI port.
        if let Some(k) = net_or_var {
            self.reject_packed_dims_on_nonvector(k, range.is_some());
        }
        let mut names = Vec::new();
        let mut unpacked: Vec<Vec<Dim>> = Vec::new();
        loop {
            if let Some(id) = self.ident() {
                // EXT2-E1: each name of a packed-struct non-ANSI port (`input
                // cfg_t a, b;`) binds to the struct layout so `a.field`/`b.field`
                // desugar (mirrors the ANSI path and `bind_tf_port_struct`).
                if let Some(sn) = &port_struct_name {
                    self.bind_tf_port_struct(&id.name, sn);
                }
                names.push(id);
                // Per-name UNPACKED dims (`output logic [7:0] o [4];` in a
                // non-ANSI body), the same five lines the ANSI path and
                // `parse_decl_name_list` use.
                let mut dims = Vec::new();
                while self.at_dim_start() {
                    match self.parse_dim() {
                        Some(d) => dims.push(d),
                        None => break,
                    }
                }
                // §3 ⑤ⓕ: the typedef's dims, CLONED per name — a comma list
                // (`input a_t a, b;`) gives each name its own list, and moving one
                // vector would leave every name after the first silently scalar.
                // Refused when the name writes dims of its own, the same live
                // oracle SPLIT on dimension order the ANSI twin refuses.
                if !typedef_unpacked.is_empty() {
                    if dims.is_empty() {
                        dims = typedef_unpacked.clone();
                    } else {
                        self.error(
                            "a port without its own unpacked dimensions (an unpacked-array \
                             typedef combined with port dimensions is unsupported in v1)",
                        );
                    }
                }
                if port_struct_name.is_some() {
                    let nm = names.last().map(|i| i.name.clone()).unwrap_or_default();
                    self.bind_port_struct_shape(&nm, dims.len(), false, false);
                }
                unpacked.push(dims);
            }
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::Semi, "';'");
        Some(PortDecl {
            dir,
            dtype: hdl_ast::DataType::new_port(net_or_var, signed, range, Vec::new()),
            names,
            unpacked,
            shape_param,
            span: start.to(self.prev_span()),
        })
    }

    /// `allow_net_delay`: only a MODULE-ITEM / GENERATE-scope net declaration may
    /// carry an IEEE §6.1.3 net-declaration delay (it desugars to a continuous
    /// assign, which only those scopes elaborate). In a procedural block / function
    /// / task / class body a `wire #3 w = a;` is illegal — the caller passes `false`
    /// so the `#` is left to error as before (correct-or-loud: never parse a delay
    /// we would then silently drop).
    /// §4.5.156: a packed range/dimension is legal ONLY on a vector-typed decl — a
    /// NET or `logic`/`reg`/`bit` (IEEE §6.11 `integer_vector_type`). A fixed-width
    /// integer atom (`byte`/`shortint`/`int`/`longint`/`integer`/`time`) and the
    /// dimensionless types (`real`/`string`/`event`) take none. Called at every decl
    /// / type-spec site that parses `kind + opt_range()/opt_packed_dims()` (§3 全
    /// site): module/block/func-body/class-member var, typedef alias, struct/union
    /// member, module port (ANSI + non-ANSI), tf-port (ANSI + non-ANSI), typed
    /// parameter, for-typed-init, enum base, class value-param, and the `int`
    /// function-return type. (`byte`/`shortint`/`longint` in a function-return type
    /// still reject, but via the leftover-`[` parse error, not this helper.) Emits a
    /// loud reject; the caller keeps its parsed decl (elaborate is skipped, errors > 0).
    pub(crate) fn reject_packed_dims_on_nonvector(&mut self, kind: NetVarKind, has_dims: bool) {
        if has_dims
            && !(kind.is_net()
                || matches!(kind, NetVarKind::Logic | NetVarKind::Reg | NetVarKind::Bit))
        {
            self.error(
                "a vector-typed decl (net or `logic`/`reg`/`bit`) for a packed range/dimension — a fixed-width integer atom (`byte`/`int`/…) / `real` / `string` / `event` takes none (IEEE §6.11)",
            );
        }
    }

    /// A LOCAL declaration of `n` shadows whatever struct/enum NAME binding `n`
    /// carried (a wildcard-imported package variable/parameter — §4.5.410's
    /// `pkg_bindings` replay — or an earlier same-scope binding). Every declaration
    /// site that produces a name calls this before binding its own type, so a
    /// module-local `logic [7:0] V [0:1]` after `import p::*` (where `p` has a
    /// struct `V`) is an array again and its `'{…}` is an array pattern, not the
    /// package struct's field concat (measured: PRE ran, the replay made it E3009).
    /// The parser-side twin of elaborate's `gather_local_decl_names` skip.
    pub(crate) fn unbind_struct_enum_name(&mut self, n: &str) {
        self.local_decl_names.insert(n.to_string());
        self.var_struct.remove(n);
        self.struct_scalar_vars.remove(n);
        self.struct_1d_array_vars.remove(n);
        self.var_enum.remove(n);
        self.packed_md_params.remove(n);
        self.wildcard_bound.remove(n);
        // §3 ⑤ ⓓ: any declaration of the name shadows a same-named constant
        // (an imported one, or a localparam of an outer scope) — the parse-time
        // fold must not answer the outer value for this scope's name.
        self.const_locals.remove(n);
        self.var_class.remove(n);
        self.mask_composed_index_name(n);
    }

    /// Drop every variable-keyed binding of `n` (V1–V10: struct / enum / packed-md /
    /// record / class-handle tables). `unbind_struct_enum_name` leaves
    /// `struct_packed_array_vars` and the three record tables bound (a declaration
    /// that writes none of them leaves them alone); a binding re-installed from a
    /// recorded state must start from none (§5.2 row 67a class-record replay), or a
    /// stale entry rides beside the recorded one.
    pub(crate) fn unbind_bindings(&mut self, n: &str) {
        self.var_struct.remove(n);
        self.struct_scalar_vars.remove(n);
        self.struct_1d_array_vars.remove(n);
        self.struct_packed_array_vars.remove(n);
        self.var_enum.remove(n);
        self.packed_md_params.remove(n);
        self.var_unpacked_struct.remove(n);
        self.record_array_vars.remove(n);
        self.record_soa_vars.remove(n);
        self.var_class.remove(n);
    }

    pub(crate) fn parse_net_var(&mut self, allow_net_delay: bool) -> Option<NetVarDecl> {
        let start = self.cur_span();
        let kind = self.net_var_kind().unwrap();
        self.bump();
        let signed = self.signed_eff(Some(kind));
        let range = self.opt_range();
        let packed = self.opt_packed_dims(); // additional packed dims `logic [3:0][7:0]`
                                             // §4.5.156: reject a packed range/dim on a non-vector kind (see the helper).
        self.reject_packed_dims_on_nonvector(kind, range.is_some() || !packed.is_empty());
        // IEEE §6.1.3 net-declaration delay (`wire #3 w = a;` / `wire #(2,3) w = a;`):
        // after the range, before the name list. Only a NET kind in a delay-permitting
        // scope takes one — a `#` after a variable range, or any `#` in a procedural /
        // class scope, stays a loud error (never silently accept `reg #3 r`).
        let delay = if allow_net_delay && kind.is_net() && self.peek() == Some(TokenKind::Hash) {
            self.parse_delay()
        } else {
            None
        };
        let names = self.parse_decl_name_list()?;
        self.expect(TokenKind::Semi, "';'");
        for n in &names {
            self.unbind_struct_enum_name(&n.name.name);
        }
        Some(NetVarDecl {
            integral_typedef: false,
            pattern_members: Vec::new(),
            dtype: hdl_ast::DataType::new_net(kind, signed, range, packed),
            delay,
            shape_param: None,
            names,
            lifetime: None,
            class_type: None,
            class_args: Vec::new(),
            const_param: false,
            span: start.to(self.prev_span()),
        })
    }

    /// Comma-separated declarator list: `a, b[3:0], c = init`. Shared by
    /// `parse_net_var` and the typedef-name decl path. Does NOT consume the `;`.
    pub(crate) fn parse_decl_name_list(&mut self) -> Option<Vec<DeclName>> {
        let mut names = Vec::new();
        loop {
            let n_start = self.cur_span();
            let name = self.ident()?;
            let mut unpacked = Vec::new();
            while self.at_dim_start() {
                match self.parse_dim() {
                    Some(d) => unpacked.push(d),
                    None => break,
                }
            }
            let init = if self.eat(TokenKind::Eq) {
                Some(self.expr(0))
            } else {
                None
            };
            names.push(DeclName {
                name,
                unpacked,
                init,
                span: n_start.to(self.prev_span()),
            });
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        Some(names)
    }

    /// §3.b cont-array-typedef-elem: `NetVarDecl::integral_typedef` for a declaration
    /// whose type resolved to `info` — not an enum, `layout_exact` (every part in its
    /// recorded state, every bound — its own and its member types' — written as an
    /// integer literal), not a class, not an unpacked-array typedef, not a type
    /// parameter, and a vector. The caller adds the dims written after the type name.
    pub(crate) fn integral_typedef(info: &TypeInfo) -> bool {
        !info.enum_type
            && info.layout_exact
            && info.class_name.is_none()
            && info.unpacked.is_empty()
            && info.shape_param.is_none()
            && info.range.is_some()
    }

    /// `T name1, name2 = init, …;` where the leading type-name resolved to `info`.
    /// §3.a ⑤ⓚ: a declaration starting at `lo` recorded the members of the struct
    /// type named `ty` (a scoped `p::t` cannot be bound again by the container).
    pub(crate) fn note_pattern_use(&mut self, ty: &str, lo: u32) {
        if !ty.contains("::") {
            self.pattern_used
                .entry(ty.to_string())
                .or_default()
                .push(lo);
        }
    }

    /// §3.a ⑤ⓚ: `name` is bound as a type again in this container, after declarations
    /// that recorded members under it — which type such a declaration has is an oracle
    /// split (verilator refuses the earlier reference, IEEE 1800-2023 §6.18; sv2v →
    /// iverilog reads the earlier type for a positional pattern and the later one for a
    /// keyed one), so their records are dropped at the container's end.
    pub(crate) fn note_type_rebound(&mut self, name: &str) {
        if let Some(v) = self.pattern_used.remove(name) {
            self.pattern_rebound.extend(v);
        }
    }

    /// §3.a ⑤ⓚ: clear the records `note_type_rebound` marked, in the container's ANSI
    /// ports and top-level declarations (elaborate reads no other).
    pub(crate) fn drop_rebound_pattern_members(
        &mut self,
        ports: &mut PortList,
        body: &mut [ModuleItem],
    ) {
        if self.pattern_rebound.is_empty() {
            return;
        }
        if let PortList::Ansi(ps) = ports {
            for p in ps.iter_mut() {
                if self.pattern_rebound.contains(&p.span.lo) {
                    p.pattern_members.clear();
                }
            }
        }
        for it in body.iter_mut() {
            if let ModuleItem::NetVar(d) = it {
                if self.pattern_rebound.contains(&d.span.lo) {
                    d.pattern_members.clear();
                }
            }
        }
    }

    pub(crate) fn parse_typed_decl(&mut self, info: TypeInfo) -> Option<NetVarDecl> {
        let start = self.cur_span();
        let tyname = self.type_name_key(); // "pkg::t" (scoped twin key) or bare "t"
        self.eat_scope_qualifier(); // skip an optional `pkg::` before the type name
        self.bump(); // the type-name identifier
                     // §4.5.425: `cfg_t [1:0] r;` — packed dims after the type name.
        let extra = self.opt_packed_dims();
        let integral_typedef =
            Self::integral_typedef(&info) && self.bounds_source_literal(None, &extra);
        // Review B F1: ONE extra dim makes `v[i]` the struct; two make it a sub-array
        // (both oracles refuse `v[i].field`) — no member set for it.
        let packed_array = extra.len() == 1;
        let any_packed = !extra.is_empty();
        // §3.a ⑤ⓚ: the members of the struct type that gave this declaration its range,
        // when nothing is written after the type name.
        let pattern_members = if any_packed {
            Vec::new()
        } else {
            info.pattern_members.clone().unwrap_or_default()
        };
        if !pattern_members.is_empty() {
            self.note_pattern_use(&tyname, start.lo);
        }
        let (info_signed, info_range, mut info_packed) =
            self.typedef_dims_layout(info.signed, info.range.clone(), extra);
        info_packed.extend(info.packed.iter().cloned());
        // ⓑ-breadth (§8.25): a parameterized class handle override `C #(16) h;`.
        // Only a class-typed name takes specialization args; for any other type a
        // `#` here is not ours (left for the caller / a loud error downstream).
        let class_args = if info.class_name.is_some() && self.peek() == Some(TokenKind::Hash) {
            self.parse_param_override_args()
        } else {
            Vec::new()
        };
        let mut names = self.parse_decl_name_list()?;
        // §3 ⑤: an UNPACKED-array typedef (`typedef logic [7:0] a_t [0:3]; a_t x;`)
        // lands its dims on every declarator, which is exactly what the explicit
        // spelling produces — the elaborate and engine machinery for it is
        // complete, this is the carry it never had.
        //
        // ⚠️ REFUSED when the declarator brings dims of its own (`a_t y [0:1];`):
        // the two tools disagree about the resulting dimension ORDER (iverilog
        // `$size(y,1)=4 $size(y,2)=2`, verilator `2` and `4` — and iverilog
        // contradicts its own answer for the identical explicit type), so there is
        // no oracle to build on and the honest answer is the one vita gave before.
        if !info.unpacked.is_empty() {
            if names.iter().any(|n| !n.unpacked.is_empty()) {
                self.error_at(
                    start,
                    "a declarator without its own unpacked dimensions (an unpacked-array \
                     typedef combined with declarator dimensions is unsupported in v1)",
                );
                return None;
            }
            for n in &mut names {
                n.unpacked = info.unpacked.clone();
            }
        }
        self.expect(TokenKind::Semi, "';'");
        for n in &names {
            self.unbind_struct_enum_name(&n.name.name);
        }
        // If this is a struct type, bind each declared name → type so `var.field`
        // member accesses can be desugared to part-selects. A scalar (no unpacked
        // dims) struct var is additionally eligible for the `'{…}` pattern
        // desugar, applied here to its decl-init `= '{…}` (§10.9.1).
        // §5.2 row 67b: each binding stores a declaration key, taken in the member
        // reads' order where several entries stand under the name (`var_struct_ref`).
        let packed_ty = if self.packed_layout(&tyname).is_some() {
            self.var_struct_ref(&tyname)
        } else {
            None
        };
        if let Some(ty) = packed_ty {
            let is_union = self.is_union(&tyname);
            for n in &mut names {
                self.var_struct.insert(n.name.name.clone(), ty.clone());
                // A scalar STRUCT (not union, no unpacked dims) is eligible for the
                // `'{…}` pattern desugar; a union overlay is not (kept loud).
                if any_packed {
                    if packed_array && n.unpacked.is_empty() {
                        self.struct_packed_array_vars.insert(n.name.name.clone());
                    }
                } else if n.unpacked.is_empty() && !is_union {
                    self.struct_scalar_vars.insert(n.name.name.clone());
                    if let Some(init) = n.init.take() {
                        let nm = n.name.name.clone();
                        n.init = Some(self.desugar_struct_assign_pattern(&nm, init));
                    }
                } else if n.unpacked.len() == 1 && !is_union {
                    // A 1-D array of struct (`st_t arr[N]`): `arr[i] = '{…}` is a
                    // packed-struct pattern on the element, and a decl-init
                    // `= '{ '{…}, … }` is one per element (§3 ⑤ ⓑ). Multi-dim
                    // arrays stay loud (the indexed lvalue would be a nested
                    // BitSelect).
                    self.struct_1d_array_vars.insert(n.name.name.clone());
                    if let Some(init) = n.init.take() {
                        n.init = Some(self.desugar_struct_array_init(&ty, init));
                    }
                }
            }
        }
        // §3 ⑤ ⓒ: a symbolic-layout struct binds the name for the member desugar
        // (scalar, packed array, 1-D unpacked array) and nothing else — no `'{…}`
        // pattern, no decl-init desugar (both stay loud downstream).
        let sym_ty = if self.sym_layout(&tyname).is_some() {
            self.var_struct_ref(&tyname)
        } else {
            None
        };
        if let Some(ty) = sym_ty {
            for n in &names {
                self.var_struct.insert(n.name.name.clone(), ty.clone());
                if any_packed {
                    if packed_array && n.unpacked.is_empty() {
                        self.struct_packed_array_vars.insert(n.name.name.clone());
                    }
                } else if n.unpacked.len() == 1 {
                    self.struct_1d_array_vars.insert(n.name.name.clone());
                }
            }
        }
        // If this is a (literal-foldable) enum type, bind each name → enum type so
        // `var.first/last/next/prev/name/num` can desugar to its labels (§6.19.5).
        if let Some(ty) = self.enum_ref(&tyname) {
            for n in &names {
                self.var_enum.insert(n.name.name.clone(), ty.clone());
            }
        }
        // §5.2 row 67a (V10): a class-handle variable's class, for the with-block of
        // `h.randomize() with { … }` (`parse_with_constraints_in_class`).
        if let Some(c) = &info.class_name {
            for n in &names {
                self.var_class.insert(n.name.name.clone(), c.clone());
            }
        }
        // N7: a class-typed alias carries the class name through to elaborate.
        let class_type = info.class_name.as_ref().map(|c| Ident {
            id: hdl_ast::UseId::UNNUMBERED,
            name: c.clone(),
            span: start,
        });
        // §3 ⑤ⓕ: a declaration whose type is an OVERRIDABLE `parameter type T`
        // names `T$s` so elaborate folds the INSTANCE's signedness / 2-state kind
        // instead of `info.kind` / `info_signed`, which are the DEFAULT type's.
        let shape_param = self.carried_shape_param(&info, start);
        Some(NetVarDecl {
            dtype: hdl_ast::DataType::new_net(info.kind, info_signed, info_range, info_packed),
            shape_param,
            delay: None,
            names,
            lifetime: None,
            class_type,
            class_args,
            const_param: false,
            integral_typedef,
            pattern_members,
            span: start.to(self.prev_span()),
        })
    }

    pub(crate) fn parse_cont_assign(&mut self) -> Option<ContinuousAssign> {
        let start = self.cur_span();
        self.bump(); // assign
        let delay = if self.peek() == Some(TokenKind::Hash) {
            self.parse_delay()
        } else {
            None
        };
        let mut assigns = Vec::new();
        let outer_assign = std::mem::replace(&mut self.in_cont_assign, true);
        loop {
            self.lval_site = delay.is_none();
            let lv = self.parse_lvalue();
            self.expect(TokenKind::Eq, "'=' in assign");
            let rhs = self.expr(0);
            // §10.9.1 packed-struct `'{…}` pattern on a continuous assign to a
            // whole struct net (same desugar as a procedural assign).
            let rhs = self.maybe_struct_pattern_rhs(&lv, rhs);
            assigns.push((lv, rhs));
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.in_cont_assign = outer_assign;
        self.expect(TokenKind::Semi, "';'");
        Some(ContinuousAssign {
            delay,
            assigns,
            span: start.to(self.prev_span()),
            from_gate: false,
        })
    }

    /// §4.5.425: fold packed dims written AFTER a typedef name into the decl's
    /// `(signed, range, packed)`: `cfg_t [1:0] r` is `range = [1:0]`, `packed =
    /// [the typedef's own range]` — a packed array whose element is the typedef (an
    /// element-typed multi-dim packed net for elaborate, `v[i]` = one element). An
    /// atom typedef (no range of its own) keeps its dims loud downstream.
    pub(crate) fn typedef_dims_layout(
        &mut self,
        signed: bool,
        range: Option<Range>,
        extra: Vec<Range>,
    ) -> (bool, Option<Range>, Vec<Range>) {
        if extra.is_empty() {
            return (signed, range, Vec::new());
        }
        let Some(own) = range else {
            self.error(
                "packed dimensions on a typedef with no range of its own (an atom / class \
                 typedef) are unsupported in v1",
            );
            return (signed, None, Vec::new());
        };
        // Review A F1 (§4.5.425): a SIGNED element type. The flattened net is unsigned
        // (both oracles: `v` is an unsigned array) and each element `v[i]` keeps the
        // typedef's sign — a per-element sign the flat multi-dim representation cannot
        // carry (folding `signed` onto the whole net inverted BOTH: `s_t [1:0] v;
        // v[1]` read 14 where both oracles read −2 and a signed accumulator summed 512
        // for 0). Loud, as it was before this slice.
        if signed {
            self.error(
                "a SIGNED typedef as the element of a packed array (`typedef logic signed \
                 [3:0] s_t; s_t [1:0] v`) is unsupported in v1 (the element's sign cannot \
                 be carried per element) — declare the array with an unsigned element type \
                 or an unpacked array",
            );
            return (false, None, Vec::new());
        }
        let mut it = extra.into_iter();
        let outer = it.next();
        let mut packed: Vec<Range> = it.collect();
        packed.push(own);
        (false, outer, packed)
    }

    /// §4.5.425: a struct-typed PORT's element-access shape, decided once its
    /// unpacked dims (and its typedef-side packed dims) are known: one unpacked dim
    /// ⇒ `arr[i].field` desugars per element (`struct_1d_array_vars`, the variable
    /// declaration's rule — a scoped-type port `pk::cfg_t c [N]` with a genvar index
    /// parsed as a generate-array hierarchical reference before this); a packed
    /// array of the struct ⇒ `struct_packed_array_vars`; either way the name is no
    /// longer a scalar for the `'{…}` desugar.
    pub(crate) fn bind_port_struct_shape(
        &mut self,
        name: &str,
        unpacked: usize,
        one_packed_dim: bool,
        any_packed_dim: bool,
    ) {
        if unpacked == 1 && !any_packed_dim {
            self.struct_scalar_vars.remove(name);
            self.struct_1d_array_vars.insert(name.to_string());
        } else if one_packed_dim && unpacked == 0 {
            self.struct_scalar_vars.remove(name);
            self.struct_packed_array_vars.insert(name.to_string());
        } else if unpacked > 0 || any_packed_dim {
            self.struct_scalar_vars.remove(name);
        }
    }
}
