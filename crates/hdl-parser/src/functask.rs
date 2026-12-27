//! functions / tasks — split out of the original `hdl-parser` lib.rs (mechanical move).

use super::*;

impl<'s> Parser<'_, 's> {
    /// True when the cursor is on `automatic` and the NEXT token begins a
    /// declaration — a net/var kind keyword (`int`, `logic`, …) or a
    /// (possibly user-typedef) identifier. Routes a block-local `automatic
    /// <type> <name>;` lifetime override (GAP-D, IEEE §6.21) through the
    /// decl-collection path instead of the statement region. Mirrors the
    /// keyword set of `net_var_kind`.
    pub(crate) fn lifetime_prefixes_decl(&self) -> bool {
        use Kw::*;
        match self.peek_at(1) {
            Some(TokenKind::Word(WordKind::Keyword(k))) => matches!(
                k,
                Wire | Tri
                    | Wand
                    | Triand
                    | Wor
                    | Trior
                    | Tri0
                    | Tri1
                    | Supply0
                    | Supply1
                    | Trireg
                    | Uwire
                    | Reg
                    | Logic
                    | Integer
                    | Real
                    | Realtime
                    | Time
                    | Event
                    | String
                    | Bit
                    | Byte
                    | Shortint
                    | Int
                    | Longint
            ),
            Some(TokenKind::Word(WordKind::Ident)) | Some(TokenKind::EscapedIdent) => true,
            _ => false,
        }
    }

    /// R22 §3.4: consume an explicit `static` lifetime on a task/function header
    /// (IEEE 1800 §13.3), the sibling of `automatic`. Returns whether one was eaten.
    ///
    /// `static` is NOT a reserved word in this lexer — Verilog-2005 lets it be an
    /// ordinary identifier, and the per-decl lifetime branch below relies on that — so it
    /// arrives as an `Ident` and has to be told apart from a subprogram actually NAMED
    /// `static`. The discriminator is the token AFTER it: a lifetime is always followed by
    /// more header (the subprogram name, or for a function a return type / range), while a
    /// name is immediately followed by `;` or the port-list `(`. So `task static tk (…)` is
    /// a static task named `tk`, and `task static (…)` is a task named `static` — both keep
    /// working.
    ///
    /// The result is deliberately dropped by both callers: `static` IS the default lifetime
    /// for a subprogram declared in a (non-`automatic`) module, so writing it explicitly
    /// asks for the behaviour `automatic = false` already gives. Accepting it is a pure
    /// parse fix, with no downstream semantics to add.
    fn eat_lifetime_static(&mut self) -> bool {
        if self.at_ident_kw("static")
            && !matches!(
                self.peek_at(1),
                Some(TokenKind::Semi) | Some(TokenKind::LParen) | None
            )
        {
            self.bump();
            return true;
        }
        false
    }

    /// Returns the parsed `FunctionDef` plus a `is_void` flag. A `function void`
    /// in module/package scope is task-equivalent (statement-called, output
    /// formals, control flow) — the module-item caller converts it to a `TaskDef`
    /// to reuse the full task machinery. Class methods ignore the flag (a void
    /// method is just a frame-function whose result is discarded at the call).
    pub(crate) fn parse_function_def(&mut self) -> (FunctionDef, bool) {
        let start = self.cur_span();
        self.bump(); // 'function'
        let automatic = self.eat_kw(Kw::Automatic);
        if !automatic {
            self.eat_lifetime_static(); // §13.3 explicit `static` — the default
        }
        // N7/SV: a return-type KIND keyword (`logic`/`reg`/`bit`/`int`/`byte`/
        // `shortint`/`longint`) — `function int f` / `function logic [7:0] g`.
        // `integer`/`real`/`realtime`/`time` stay in `opt_param_type` below.
        // 2-state atoms imply a fixed signed range; `int` maps to the 32-bit
        // signed `Integer` return path (exact width/sign).
        let mut signed = false;
        let mut range = None;
        let mut ret_type = ParamType::Implicit;
        let mut ret_two_state = false;
        let mut ret_string = false;
        // §3 ⑤ⓖ: the packed dimensions after the first one (`logic [2:0][3:0]`, or a
        // typedef that declares them). `FunctionDef` carries one `range`, so the
        // return is declared FLAT (`flatten_packed_md_formal`) and the function name
        // — the body's implicit return variable (IEEE §13.4.1) — is bound in the
        // multi-dim packed rewrite table for the body, exactly like a multi-dim
        // packed formal (§4.5.418).
        let mut ret_md: Vec<Range> = Vec::new();
        // An `integer` return has read its signing keyword: a second one is no header.
        let mut signing_read = false;
        let is_void = self.eat_kw(Kw::Void);
        if is_void {
            // `function void f(...)`: no return value. In module/package scope the
            // caller converts to a TaskDef (task-equivalent); inside a class it is a
            // frame-function whose result is discarded. ret_type stays Implicit with
            // no range (the slot is never read). No AST shape change (IR-0).
        } else if self.at_kw(Kw::String) {
            // G4: `function [automatic] string f(...)` — string return type. `range`/
            // `ret_type` stay default; elaborate keys off `ret_string` to make the
            // return net a `NetKind::String` and treat a call as a string operand.
            self.bump();
            ret_string = true;
        } else {
            let kw_kind = match self.peek() {
                Some(TokenKind::Word(WordKind::Keyword(
                    k @ (Kw::Logic
                    | Kw::Reg
                    | Kw::Bit
                    | Kw::Int
                    | Kw::Byte
                    | Kw::Shortint
                    | Kw::Longint),
                ))) => Some(k),
                _ => None,
            };
            if let Some(k) = kw_kind {
                self.bump(); // the kind keyword
                             // int/byte/shortint/longint/bit are 2-state integral return types.
                ret_two_state =
                    matches!(k, Kw::Int | Kw::Byte | Kw::Shortint | Kw::Longint | Kw::Bit);
                match k {
                    // `int` is 32-bit SIGNED 2-state (defaults signed).
                    Kw::Int => {
                        ret_type = ParamType::Integer;
                        signed = true;
                    }
                    Kw::Byte => {
                        range = Some(Self::dec_range(7));
                        signed = true;
                    }
                    Kw::Shortint => {
                        range = Some(Self::dec_range(15));
                        signed = true;
                    }
                    Kw::Longint => {
                        range = Some(Self::dec_range(63));
                        signed = true;
                    }
                    _ => {} // logic/reg/bit: width from an explicit range below
                }
                // An explicit trailing `unsigned` must override the atom default.
                if let Some(s) = self.opt_signed() {
                    signed = s;
                }
                if range.is_none() {
                    range = self.opt_range();
                    if range.is_some() && matches!(k, Kw::Logic | Kw::Reg | Kw::Bit) {
                        ret_md = self.opt_packed_dims();
                    }
                }
                // §4.5.156 (§3 全 site): `int` is the only non-vector kw-kind that can reach a
                // USER range here (byte/shortint/longint carry a forced width; logic/reg/bit are
                // vectors) — reject `function int [7:0] f`.
                if matches!(k, Kw::Int) && range.is_some() {
                    self.reject_packed_dims_on_nonvector(NetVarKind::Int, true);
                }
            } else if let Some((r, md)) = self.try_composed_return() {
                range = r;
                ret_md = md;
            } else if let Some(info) = self.peek_block_typedef_decl() {
                // §3 ⑤ⓕ: `FunctionDef` has no shape slot, so a `function T f;` keeps
                // `T`'s STRICT shape guard (the design stays loud, never silently
                // returning the DEFAULT type's signedness / 2-state kind).
                self.note_uncarried_shape_use(&info);
                // A user-defined type name as the return type: `function b_t f;`
                // (the `<typedef_name> <function_name>` shape — same disambiguation
                // as a block-local decl). Map the typedef's resolved type onto the
                // return fields, mirroring the built-in-keyword arm above.
                self.eat_scope_qualifier(); // optional `pkg::` before the type name
                self.bump(); // the typedef name
                             // §3 ⑤: an UNPACKED-array typedef return type has no field to
                             // ride — the return would silently be ONE element.
                if !info.unpacked.is_empty() {
                    self.error(
                        "a function return type other than an unpacked-array typedef (the return would be one element in v1)",
                    );
                }
                // §3 ⑤ⓖ: a multi-dim packed typedef is flattened below. A TYPE
                // PARAMETER's dims stay loud: they follow an override per instance,
                // and the return has no slot for the override's shape (§3 ⑤ⓕ).
                if !info.packed.is_empty() && info.shape_param.is_some() {
                    self.error(
                        "a function return type other than a multi-dimensional packed type parameter (an override's dimensions cannot reach a function return in v1)",
                    );
                } else if info.unpacked.is_empty() {
                    ret_md = info.packed.clone();
                }
                signed = info.signed;
                range = info.range.clone();
                ret_two_state = matches!(
                    info.kind,
                    NetVarKind::Bit
                        | NetVarKind::Byte
                        | NetVarKind::Int
                        | NetVarKind::Shortint
                        | NetVarKind::Longint
                );
                // `int`/`integer` carry their 32-bit width via ParamType::Integer;
                // `real`/`realtime` MUST map onto ParamType::Real/Realtime — that enum is the
                // only place the return's realness is recorded, so leaving it `Implicit` made
                // `typedef real myreal; function myreal f(…)` return an INTEGER: the value was
                // rounded (and, through a frame call's return temp, came back 0.0), silently.
                // Every other kind sizes from `range` (a named atom with no explicit range
                // gets its fixed atom width here).
                if matches!(info.kind, NetVarKind::Int | NetVarKind::Integer) {
                    ret_type = ParamType::Integer;
                } else if info.kind == NetVarKind::Real {
                    ret_type = ParamType::Real;
                } else if info.kind == NetVarKind::Realtime {
                    ret_type = ParamType::Realtime;
                } else if range.is_none() {
                    if let Some(w) = Self::atom_member_width(info.kind) {
                        range = Some(Self::dec_range(w - 1));
                    }
                }
            } else {
                // return-type signedness/range/type, V2005 order: [signed] [range] [type]
                let sign_kw = self.opt_signed();
                range = self.opt_range();
                if range.is_some() {
                    ret_md = self.opt_packed_dims(); // §3 ⑤ⓖ: `function [1:0][3:0] f`
                }
                ret_type = self.opt_param_type();
                if !ret_md.is_empty() && !matches!(ret_type, ParamType::Implicit) {
                    self.error("packed dimensions on a vector return type only (IEEE §13.4)");
                    ret_md.clear();
                }
                // `integer` defaults SIGNED; an explicit qualifier wins.
                signed = sign_kw.unwrap_or(matches!(ret_type, ParamType::Integer));
                // `integer unsigned f` (A.2.2.1 `integer_atom_type [ signing ]`) is carried as
                // `logic [31:0]`, the same 4-state 32-bit unsigned value (Table 6-8).
                // `ParamType::Integer` would not do: `const_fn_ret_wsign` reads it as signed.
                // `integer signed f` is `integer f`.
                if sign_kw.is_none() && range.is_none() && matches!(ret_type, ParamType::Integer) {
                    let s = self.opt_signed();
                    signing_read = s.is_some();
                    if s == Some(false) {
                        ret_type = ParamType::Implicit;
                        range = Some(Self::dec_range(31));
                        signed = false;
                    }
                }
            }
            // a second `signed` after an integer-ish return is tolerated.
            signed = signed || (!signing_read && self.opt_signed().unwrap_or(false));
        }
        let name = self.ident().unwrap_or_else(|| Ident {
            id: hdl_ast::UseId::UNNUMBERED,
            name: String::new(),
            span: self.cur_span(),
        });
        let ret_dims = self.flatten_packed_md_formal(&mut range, ret_md);
        // EXT2-C: scope struct-port `var_struct` bindings to this function (see
        // `parse_task_def`) — snapshot before the ports, restore after the body.
        let tf_scope = self.snapshot_scope();
        let outer_ret = self.bind_md_return(&name.name, &ret_dims); // §3 ⑤ⓖ
        let mut ports = self.opt_tf_port_paren_list();
        self.note_tf_formal_names(&ports);
        self.expect(TokenKind::Semi, "';' after function header");
        let (body_decls, body_enums, body) = self.tf_body(BlockEnd2::Endfunction, &mut ports);
        self.md_ret_var = outer_ret;
        self.restore_scope(tf_scope);
        self.expect(
            TokenKind::Word(WordKind::Keyword(Kw::Endfunction)),
            "'endfunction'",
        );
        self.opt_block_label(); // optional `: name` after endfunction → discard
        (
            FunctionDef {
                automatic,
                dtype: hdl_ast::DataType::new_function_return(signed, range),
                ret_packed: ret_dims,
                ret_type,
                ret_two_state,
                ret_string,
                name,
                ports,
                body_decls,
                body_enums,
                body: Box::new(body),
                span: start.to(self.prev_span()),
            },
            is_void,
        )
    }

    /// `task [automatic] name [(tf_ports)] ; {body_decl} body_stmt endtask`
    pub(crate) fn parse_task_def(&mut self) -> TaskDef {
        let start = self.cur_span();
        self.bump(); // 'task'
        let automatic = self.eat_kw(Kw::Automatic);
        if !automatic {
            self.eat_lifetime_static(); // §13.3 explicit `static` — the default
        }
        let name = self.ident().unwrap_or_else(|| Ident {
            id: hdl_ast::UseId::UNNUMBERED,
            name: String::new(),
            span: self.cur_span(),
        });
        // EXT2-C: scope struct-port `var_struct` bindings to this task — snapshot
        // before the port list, restore after the body — so a struct port name never
        // leaks into the module or another tf scope (a stale binding would silently
        // mis-desugar `name.field` elsewhere).
        let tf_scope = self.snapshot_scope();
        let mut ports = self.opt_tf_port_paren_list();
        self.note_tf_formal_names(&ports);
        self.expect(TokenKind::Semi, "';' after task header");
        let (body_decls, body_enums, body) = self.tf_body(BlockEnd2::Endtask, &mut ports);
        self.restore_scope(tf_scope);
        self.expect(TokenKind::Word(WordKind::Keyword(Kw::Endtask)), "'endtask'");
        self.opt_block_label();
        TaskDef {
            automatic,
            name,
            ports,
            body_decls,
            body_enums,
            body: Box::new(body),
            span: start.to(self.prev_span()),
            is_void_fn: false,
        }
    }

    /// Optional ANSI tf-port list `( tf_port {, tf_port} )`. Returns `[]` if there
    /// is no `(` (non-ANSI form — ports come from body input/output decls instead).
    /// Empty `()` ⇒ `[]`. Direction AND type are sticky across comma-grouped
    /// names (a bare `, name` inherits both — see `parse_tf_port`).
    /// Record every FORMAL's name as a local declaration for the enclosing tf body.
    ///
    /// A formal shadows a same-named TYPE inside the body, and the parser's
    /// `$bits(<type>)` folds resolve a bare name with no scope of their own — so
    /// without this a `function f(input logic [11:0] a_t)` beside a module
    /// `typedef … a_t` folded the TYPE's width where verilator reads the formal's
    /// 12 (iverilog rejects the shape, so verilator is the oracle and vita's own
    /// pre-fold answer agreed with it).
    ///
    /// The caller snapshots the scope BEFORE the port list, so these names are
    /// dropped at `restore_scope` and never leak into the module or a sibling tf.
    fn note_tf_formal_names(&mut self, ports: &[TfPort]) {
        for p in ports {
            self.local_decl_names.insert(p.name.name.clone());
        }
    }

    pub(crate) fn opt_tf_port_paren_list(&mut self) -> Vec<TfPort> {
        let mut ports = Vec::new();
        if self.peek() != Some(TokenKind::LParen) {
            return ports;
        }
        self.bump(); // '('
        if self.peek() == Some(TokenKind::RParen) {
            self.bump();
            return ports;
        }
        let mut inherited = PortDir::Input;
        // R6: a bare `, b` continues the previous formal's DIRECTION, so it continues
        // its spelling too — `task t(ref int a, b);` gives `b` the `ref` word as well.
        let mut inherited_spelling = TfDirSpelling::Declared;
        let mut inherited_type: TfPortType =
            (None, false, None, None, None, Vec::new(), Vec::new(), None);
        loop {
            let before = self.pos;
            let (port, dir, ty, unpacked_struct) =
                self.parse_tf_port(inherited, inherited_spelling, &inherited_type);
            // §3 ⑤ ⓐ: a formal named like a multi-dim packed parameter shadows it
            // for the body (the tf scope snapshot restores it — review A-1). A
            // multi-dim packed FORMAL binds its own dims under the same key so the
            // body's `shifts[k]` / `$size(shifts)` are rewritten against the flat
            // declaration (§4.5.418; same snapshot scopes it to this tf).
            self.bind_packed_md_formal(&port.name.name, &ty.5);
            inherited = dir;
            inherited_spelling = port.dir_spelling;
            inherited_type = ty;
            // R5: an unpacked-struct port expands to its N member formals; every
            // other port pushes one (byte-identical to the pre-R5 path).
            match unpacked_struct {
                Some(tyname) => {
                    let members = self.unpacked_struct_member_ports(&port, &tyname);
                    ports.extend(members);
                }
                None => ports.push(port),
            }
            if self.pos == before {
                self.bump(); // forward-progress guard
            }
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::RParen, "')' closing tf-port list");
        ports
    }

    pub(crate) fn parse_tf_port(
        &mut self,
        inherited: PortDir,
        inherited_spelling: TfDirSpelling,
        inherited_type: &TfPortType,
    ) -> (TfPort, PortDir, TfPortType, Option<String>) {
        let start = self.cur_span();
        // N2: SV `ref` (and `const ref`) formal direction. `ref` is NOT a keyword in
        // our lexer — it lexes as a plain identifier — so match it textually here, in
        // the direction slot only (a formal can never be *named* `ref`). Map to INOUT
        // (copy-in / copy-out): for straight-line synthesizable code with no aliasing
        // this is observationally identical to true pass-by-reference, and it is the
        // natural spelling for the in-place block helpers (`ref logic [31:0] H[0:7]`).
        // A `const ref` is input-only; copy-out of its unmodified value is harmless, so
        // it maps to inout as well. iverilog has no `ref` support (sorry) — hand-IEEE.
        // Only consume a leading `const` when it actually precedes `ref`.
        // R6: remember whether a `const` was actually consumed, so a diagnostic can
        // echo the two spellings apart (`ref` vs `const ref`) instead of printing the
        // `Inout` they both desugar to.
        let mut saw_const_ref = false;
        if self.at_ident_kw("const") && self.peek_at(1) == Some(TokenKind::Word(WordKind::Ident)) {
            // Peek the token after `const`: consume the pair only if it is `ref`.
            let save = self.pos;
            self.bump(); // tentatively consume `const`
            if self.at_ident_kw("ref") {
                saw_const_ref = true;
            } else {
                self.pos = save; // not `const ref` — restore
            }
        }
        let (dir, dir_spelling, dir_present) = if self.at_ident_kw("ref") {
            self.bump();
            let sp = if saw_const_ref {
                TfDirSpelling::ConstRef
            } else {
                TfDirSpelling::Ref
            };
            (PortDir::Inout, sp, true)
        } else {
            match self.peek() {
                Some(TokenKind::Word(WordKind::Keyword(Kw::Input))) => {
                    self.bump();
                    (PortDir::Input, TfDirSpelling::Declared, true)
                }
                Some(TokenKind::Word(WordKind::Keyword(Kw::Output))) => {
                    self.bump();
                    (PortDir::Output, TfDirSpelling::Declared, true)
                }
                Some(TokenKind::Word(WordKind::Keyword(Kw::Inout))) => {
                    self.bump();
                    (PortDir::Inout, TfDirSpelling::Declared, true)
                }
                // bare `, b` continues the previous direction AND its spelling
                _ => (inherited, inherited_spelling, false),
            }
        };
        let mut net_or_var = self.net_var_kind();
        if net_or_var.is_some() {
            self.bump();
        }
        let explicit_signed = self.opt_signed();
        let mut range = self.opt_range();
        // §4.5.418: further packed dims (`logic [15:0][3:0] shifts`) — the formal is
        // declared FLAT and the dims are kept for the body's select rewrite.
        let mut md_dims: Vec<Range> = if range.is_some() {
            self.opt_packed_dims()
        } else {
            Vec::new()
        };
        // §4.5.156 (§3 全 site): reject an inline packed range on a non-vector tf-port
        // kind (`task t(byte [7:0] a)`); a typedef-name port is resolved below and was
        // validated at its own decl.
        if let Some(k) = net_or_var {
            self.reject_packed_dims_on_nonvector(k, range.is_some());
        }
        // A tf-port type given as a user-defined type name (`task t(byte_t a)`).
        // Resolve a SIMPLE typedef (vector / enum / atom) to its kind/sign/range,
        // exactly as a built-in keyword type would; a packed struct/union typedef
        // additionally returns its type name so the port var is layout-bound (EXT2-C;
        // class / multi-dim-packed = honest-loud, handled inside the helper).
        let mut typedef_signed: Option<bool> = None;
        // §3 ⑤ⓕ: the `T$s` name when the formal's type is an overridable type parameter.
        let mut typedef_shape: Option<String> = None;
        let mut struct_name: Option<String> = None;
        let mut unpacked_struct: Option<String> = None;
        // r18 (E1): an ENUM-typedef formal (`input e_t m`) — bind the port NAME to its
        // enum type in `var_enum` (below, after the name is parsed) so `m.name()`/
        // `m.next()` desugar in the body exactly like a module-scope enum var. The type
        // name must be captured BEFORE `try_tf_port_typedef` consumes the token; the
        // resolver returns only the underlying vector kind, not the enum-ness.
        let mut enum_name: Option<String> = None;
        // §3 ⑤ⓕ: an unpacked-array typedef's OWN dims, to be carried onto
        // `TfPort.unpacked` below — the same field the declarator spelling fills.
        let mut typedef_unpacked: Vec<Dim> = Vec::new();
        // A `pkg::type` in the type slot whose package/type this run never declared:
        // report it ONCE, naming the package, and consume it so the rest of the header
        // parses. See `reject_unknown_scoped_type` for the cascade this replaces.
        if net_or_var.is_none() && range.is_none() && self.reject_unknown_scoped_type() {
            net_or_var = Some(NetVarKind::Logic);
        }
        if net_or_var.is_none() && range.is_none() {
            let tname = self.type_name_key();
            let is_enum = self.enum_def(&tname).is_some();
            let pre_shape = self.peek_typedef_name().and_then(|i| i.shape_param);
            if let Some((r, md)) = self.try_composed_formal(dir, dir_present) {
                net_or_var = Some(NetVarKind::Logic);
                range = r;
                typedef_signed = Some(false);
                md_dims = md;
            } else if let Some((k, s, r, sn, usn, pd, tu)) = self.try_tf_port_typedef() {
                typedef_shape = pre_shape;
                net_or_var = Some(k);
                range = r;
                typedef_signed = Some(s);
                struct_name = sn;
                unpacked_struct = usn;
                md_dims = pd;
                typedef_unpacked = tu;
                if is_enum {
                    enum_name = Some(tname);
                }
            }
        }
        let dims = self.flatten_packed_md_formal(&mut range, md_dims);
        // A port carries its own type when a direction keyword OR any explicit type
        // token is present; otherwise (a bare `, name`) it inherits the previous
        // type (INCLUDING its struct-ness). The resolved type then propagates on.
        let type_present = net_or_var.is_some() || range.is_some() || explicit_signed.is_some();
        let (
            net_or_var,
            signed,
            range,
            struct_name,
            enum_name,
            dims,
            typedef_unpacked,
            typedef_shape,
        ) = if dir_present || type_present {
            (
                net_or_var,
                explicit_signed
                    .or(typedef_signed)
                    .unwrap_or_else(|| atom_default_signed(net_or_var)),
                range,
                struct_name,
                enum_name,
                dims,
                typedef_unpacked,
                typedef_shape,
            )
        } else {
            inherited_type.clone()
        };
        let name = self.ident().unwrap_or_else(|| Ident {
            id: hdl_ast::UseId::UNNUMBERED,
            name: String::new(),
            span: self.cur_span(),
        });
        // §3 ⑤ ⓓ: a formal shadows a same-named constant inside the body (the
        // tf scope snapshot restores it after `endfunction`/`endtask`).
        self.const_locals.remove(&name.name);
        // IEEE §13.3: unpacked-array formal dims follow the NAME
        // (`input logic [63:0] words [0:7]`). Parsed here so the port list no
        // longer stops at the trailing `[` (was E2002 → a 6-error cascade); the
        // dims ride `TfPort.unpacked` for elaborate to lower / loud-classify.
        let mut unpacked = Vec::new();
        while self.at_dim_start() {
            match self.parse_dim() {
                Some(d) => unpacked.push(d),
                None => break,
            }
        }
        self.carry_typedef_formal_dims(&typedef_unpacked, &mut unpacked, name.span);
        self.reject_packed_md_formal_array(&dims, &unpacked, name.span);
        // EXT2-C: bind a struct/union port NAME to its layout so `name.field`
        // desugars in the body (scoped to this tf by `parse_function_def`/
        // `parse_task_def`). A bare continuation `, b` inherits the struct name too.
        if let Some(sn) = &struct_name {
            if !name.name.is_empty() {
                self.bind_tf_port_struct(&name.name, sn);
            }
        }
        // r18 (E1): bind an enum-typed port NAME to its enum type so `name.name()`/
        // `.next()`/`.first` desugar in the body (scoped to this tf by the snapshot/
        // restore around the port list + body). A bare continuation `, b` inherits the
        // enum name through `inherited_type`, exactly like the struct binding above.
        if let Some(en) = &enum_name {
            if !name.name.is_empty() {
                // §5.2 row 67b: the enum's declaration key, where the formal stands.
                if let Some(ty) = self.enum_ref(en) {
                    self.var_enum.insert(name.name.clone(), ty);
                }
            }
        }
        // IEEE §13.5.3: an ANSI tf-port may carry a default argument value
        // (`int b = 10`), used when a call omits the trailing actual.
        let default = if self.eat(TokenKind::Eq) {
            Some(self.expr(0))
        } else {
            None
        };
        let port = TfPort {
            dir,
            dir_spelling,
            dtype: hdl_ast::DataType::new_tf_port(net_or_var, signed, range),
            name,
            unpacked,
            default,
            shape_param: typedef_shape.as_ref().map(|n| Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: n.clone(),
                span: start,
            }),
            span: start.to(self.prev_span()),
        };
        let next_type = (
            port.dtype.port(),
            port.dtype.signed,
            port.dtype.range.clone(),
            struct_name,
            enum_name,
            dims,
            typedef_unpacked,
            typedef_shape,
        );
        (port, dir, next_type, unpacked_struct)
    }

    /// §3 ⑤ⓕ: carry an unpacked-array TYPEDEF's own dims onto the formal, which is
    /// what the explicit spelling `input logic [7:0] v [0:3]` writes into the same
    /// `TfPort.unpacked` field. Both tf-port binders — the ANSI port list and the
    /// non-ANSI formal declaration — call this at the one point where the
    /// declarator's own dims have just been parsed.
    ///
    /// ⚠️ REFUSED when the declarator brings dims of its own (`a_t v [0:1]`): the
    /// oracles disagree about the resulting dimension ORDER (iverilog reads the
    /// declarator dim as the INNER index, verilator as the OUTER, and iverilog
    /// contradicts its own answer for the identical explicit type), so there is no
    /// oracle to build on. Same rule, same reason, as the declaration binder
    /// (`decls.rs`) — kept in lockstep with it deliberately.
    pub(crate) fn carry_typedef_formal_dims(
        &mut self,
        typedef_unpacked: &[Dim],
        unpacked: &mut Vec<Dim>,
        at: Span,
    ) {
        if typedef_unpacked.is_empty() {
            return;
        }
        if !unpacked.is_empty() {
            self.error_at(
                at,
                "a formal without its own unpacked dimensions (an unpacked-array \
                 typedef combined with declarator dimensions is unsupported in v1)",
            );
            return;
        }
        unpacked.extend_from_slice(typedef_unpacked);
    }

    /// Body of a function/task: a decl prefix (net/var decls AND — for the non-ANSI
    /// form — input/output/inout formal decls, hoisted into `ports`), then exactly
    /// ONE body statement (usually a `begin … end`), up to the endfunction/endtask
    /// closer. `ports` is appended to for non-ANSI formals.
    ///
    /// Every function and task body — module, interface, package, program, `$unit`
    /// and class, constructors included — is parsed here, so this is where
    /// `first_if_arm_only` is set for the whole body and restored after it.
    pub(crate) fn tf_body(
        &mut self,
        end: BlockEnd2,
        ports: &mut Vec<TfPort>,
    ) -> (Vec<NetVarDecl>, Vec<TypedefDecl>, Stmt) {
        let outer_first_if = std::mem::replace(&mut self.first_if_arm_only, true);
        let mut body_decls = Vec::new();
        // Body-local `typedef enum` nodes (round-5 Gap B) — the function/task has a
        // `body_enums` AST slot to carry them to elaborate for label-constant
        // registration. Alias/struct/union body typedefs need no carrier.
        let mut body_enums: Vec<TypedefDecl> = Vec::new();
        // Body-local typedef DEFINITIONs are lexically scoped (see `block_body`):
        // snapshot at the first one, restore when the body ends.
        let mut typedef_scope: Option<ScopeSnapshot<'s>> = None;
        while !self.at_eof() && !self.at_tf_end(end) {
            if matches!(
                self.peek(),
                Some(TokenKind::Word(WordKind::Keyword(
                    Kw::Input | Kw::Output | Kw::Inout
                )))
            ) {
                // non-ANSI formal: `input [7:0] a, b;` → one TfPort per name.
                let before = self.pos;
                self.parse_tf_port_decl_into(ports);
                if self.pos == before {
                    self.bump();
                }
                continue;
            }
            // A body-local typedef DEFINITION (`typedef logic [3:0] t;`).
            if self.at_kw(Kw::Typedef) {
                if typedef_scope.is_none() {
                    typedef_scope = Some(self.snapshot_scope());
                }
                let before = self.pos;
                // allow_enum: a function/task body can carry an enum's labels
                // (via `body_enums`) to elaborate, so accept & collect it here.
                if let Some(td) = self.parse_body_typedef_def(true) {
                    body_enums.push(td);
                }
                if self.pos == before {
                    self.bump();
                }
                continue;
            }
            // B4: a per-decl lifetime override `automatic <kind> <name>;` (only
            // `automatic` — `static` is not a reserved word). The keyword precedes
            // a normal var decl OR a user-typedef decl; consume it and stamp the
            // lifetime on the decl. `lifetime_prefixes_decl` gates the same kind
            // set as `block_body`'s GAP-D branch, so `automatic int unsigned x;`
            // and `automatic my_t s;` both work in a function/task body.
            if self.at_kw(Kw::Automatic) && self.lifetime_prefixes_decl() {
                self.bump(); // 'automatic'
                let before = self.pos;
                if self.net_var_kind().is_some() {
                    if let Some(mut d) = self.parse_net_var(false) {
                        // function/task body decl: no net delay
                        d.lifetime = Some(true);
                        body_decls.push(d);
                    }
                } else if let Some(info) = self.peek_block_typedef_decl() {
                    if typedef_scope.is_none() {
                        typedef_scope = Some(self.snapshot_scope());
                    }
                    if let Some(mut d) = self.parse_typed_decl(info) {
                        d.lifetime = Some(true);
                        body_decls.push(d);
                    }
                } else if let Some(tyname) = self.peek_unpacked_struct_decl() {
                    // R25 §3.1: `automatic <unpacked struct> <name>;` in a SUBROUTINE
                    // body. An unpacked struct type lives in `unpacked_struct_layouts`,
                    // not `typedefs`, so neither arm above sees it — and the fallthrough
                    // below then `bump()`ed the TYPE NAME and left `r;` behind, which
                    // parses as a task enable (`E3010: call to undeclared task \`r\``).
                    //
                    // `block_body` hit exactly this and fixed it (R18 §3.3); the
                    // subroutine twin was left. Same fan-out, same lifetime stamp: each
                    // member becomes its own `$unp$r$field` decl and every one of them
                    // carries `automatic`, so two same-named struct locals in disjoint
                    // subroutine bodies get their own frame slots instead of sharing one
                    // flattened net.
                    if typedef_scope.is_none() {
                        typedef_scope = Some(self.snapshot_scope());
                    }
                    if let Some(member_decls) = self.parse_unpacked_struct_decl(tyname) {
                        let at = body_decls.len();
                        body_decls.extend(member_decls);
                        for d in &mut body_decls[at..] {
                            d.lifetime = Some(true);
                        }
                    }
                }
                if self.pos == before {
                    self.bump();
                }
                continue;
            }
            if self.net_var_kind().is_some() {
                let before = self.pos;
                if let Some(d) = self.parse_net_var(false) {
                    // function/task body decl: no net delay
                    body_decls.push(d);
                }
                if self.pos == before {
                    self.bump();
                }
                continue;
            }
            // A function/task body decl using a user-defined type name
            // (`my_enum_t s; byte_t b;`), same `<typedef_name> <ident>` shape as a
            // block-local decl (see `block_body`). This writes the VAR-name-keyed
            // maps, so — exactly as in `block_body` — it triggers the scope
            // snapshot: a function-local struct var (`inner_s x;`) whose name
            // shadows an outer one must not leak its layout binding past the body
            // (a function need NOT do a struct field assign to clobber it, so the
            // frame-call-subset E3009 does not cover this).
            if let Some(info) = self.peek_block_typedef_decl() {
                if typedef_scope.is_none() {
                    typedef_scope = Some(self.snapshot_scope());
                }
                let before = self.pos;
                if let Some(d) = self.parse_typed_decl(info) {
                    body_decls.push(d);
                }
                if self.pos == before {
                    self.bump();
                }
                continue;
            }
            // §4.5.192: a packable UNPACKED-struct scalar body-local (`rec_t p;`) — the
            // type is in `unpacked_struct_layouts`, not `typedefs`, so it misses the
            // typedef branch above. Lowered to a packed-vector local + scalar-struct
            // registration so `p.field` desugars like a packed-struct member.
            {
                let before = self.pos;
                if let Some(d) = self.parse_body_unpacked_struct_local() {
                    if typedef_scope.is_none() {
                        typedef_scope = Some(self.snapshot_scope());
                    }
                    body_decls.push(d);
                    continue;
                }
                if self.pos != before {
                    // consumed tokens but produced no decl (a loud error path) — do not
                    // re-parse them as a statement; advance the loop.
                    continue;
                }
                // Family B (r17): a NON-packable unpacked-struct scalar body-local at
                // the tf-body TOP LEVEL (e.g. `np_t r;` where `np_t` has a `string`
                // member). `parse_body_unpacked_struct_local`'s PACKABLE gate returned
                // `None` without consuming, and the plain-typedef branch above missed
                // it (unpacked structs live in `unpacked_struct_layouts`, not
                // `typedefs`). Route it through the SAME per-member path the begin/end
                // block-local already uses (`try_block_unpacked_struct_decl` →
                // `parse_unpacked_struct_decl`): each member gets its own frame slot
                // (a `string` member → `NetKind::String` heap slot, integral members →
                // scalar slots), so `r.count`/`r.name` desugar to `$unp$r$field`
                // exactly as at module scope. Array/dyn/loud forms inherit
                // `parse_unpacked_struct_decl`'s existing correct-or-loud behavior,
                // identical to the block-local path. Snapshot BEFORE the parse mutates
                // `var_unpacked_struct` so `restore_scope` at body end is leak-free.
                if let Some(tyname) = self.peek_unpacked_struct_decl() {
                    if typedef_scope.is_none() {
                        typedef_scope = Some(self.snapshot_scope());
                    }
                    if let Some(member_decls) = self.parse_unpacked_struct_decl(tyname) {
                        body_decls.extend(member_decls);
                    }
                    continue;
                }
            }
            break; // first non-decl token starts the body statement
        }
        let body = if self.at_tf_end(end) {
            Stmt::Null(self.cur_span()) // empty body: `function f; endfunction`
        } else {
            // SV: a function/task body may hold MULTIPLE statements with no
            // explicit `begin`/`end` (`function f; a=1; b=2; endfunction`). Collect
            // them all (until the closer) and wrap in an implicit sequential block.
            // A SINGLE statement is returned bare — byte-identical to the V2005
            // one-statement form, so every existing design is unaffected.
            let start = self.cur_span();
            let mut stmts = Vec::new();
            while !self.at_eof() && !self.at_tf_end(end) {
                let before = self.pos;
                stmts.push(self.parse_statement());
                if self.pos == before {
                    self.bump(); // guarantee forward progress
                }
            }
            if stmts.len() == 1 {
                stmts.pop().unwrap()
            } else {
                Stmt::Block {
                    label: None,
                    decls: Vec::new(),
                    stmts,
                    span: start.to(self.prev_span()),
                }
            }
        };
        // Drop body-local typedefs (restore outer scope) after the body is parsed.
        if let Some(scope) = typedef_scope {
            self.restore_scope(scope);
        }
        self.first_if_arm_only = outer_first_if;
        (body_decls, body_enums, body)
    }

    /// True at the `endfunction`/`endtask` closer.
    pub(crate) fn at_tf_end(&self, end: BlockEnd2) -> bool {
        match end {
            BlockEnd2::Endfunction => self.at_kw(Kw::Endfunction),
            BlockEnd2::Endtask => self.at_kw(Kw::Endtask),
        }
    }

    /// §4.5.418: a multi-dimensional packed formal (`logic [15:0][3:0] shifts`, or a
    /// typedef with packed dims). Returns the full dimension list (outer first) and
    /// replaces `range` with the FLAT product range (`packed_md_flat_range`), so the
    /// `TfPort` carries one vector exactly like a multi-dim packed parameter; the
    /// body's selects and `$size`-family queries are rewritten from the dims
    /// (`bind_packed_md_formal`). Empty `inner` ⇒ `range` untouched, empty list.
    pub(crate) fn flatten_packed_md_formal(
        &mut self,
        range: &mut Option<Range>,
        inner: Vec<Range>,
    ) -> Vec<Range> {
        if inner.is_empty() {
            return Vec::new();
        }
        let Some(outer) = range.take() else {
            // Unreachable by construction (`opt_packed_dims` runs only after a first
            // range, and a typedef's `packed` is empty without a `range`); a defect
            // here must be loud, not a scalar formal.
            self.error("a multi-dimensional packed formal without its first dimension");
            return Vec::new();
        };
        let span = outer.span;
        let mut dims = Vec::with_capacity(inner.len() + 1);
        dims.push(outer);
        dims.extend(inner);
        *range = Some(Self::packed_md_flat_range(&dims, span));
        dims
    }

    /// A multi-dim packed formal that is ALSO an unpacked array (`logic [1:0][3:0]
    /// a [2]`) stays loud: the body rewrite keys on the name and would read the
    /// first UNPACKED index as the outer packed dimension (measured: `a[0][1] ^
    /// a[1][0]` answered `x` where both oracles say 5). The array-parameter twin is
    /// not captured either (ROADMAP §3 ⑤); one axis, one queue line.
    fn reject_packed_md_formal_array(&mut self, dims: &[Range], unpacked: &[Dim], at: Span) {
        if !dims.is_empty() && !unpacked.is_empty() {
            self.error_at(
                at,
                "a multi-dimensional packed formal with unpacked dimensions (`logic [1:0][3:0] a [2]`) is unsupported in v1; a packed-only or unpacked-only formal is supported",
            );
        }
    }

    /// Bind (or unbind) a formal's name in the multi-dim packed rewrite table. A
    /// formal ALWAYS drops a same-named parameter's dims (§3 ⑤ ⓐ, review A-1: the
    /// formal shadows the parameter for the body); a multi-dim packed formal then
    /// binds its own. The enclosing tf's scope snapshot restores the table after the
    /// body, so neither the drop nor the binding leaks (a package function's formal
    /// is not exported at `endpackage`).
    pub(crate) fn bind_packed_md_formal(&mut self, name: &str, dims: &[Range]) {
        if name.is_empty() {
            return;
        }
        if dims.is_empty() {
            self.packed_md_params.remove(name);
        } else {
            self.packed_md_params
                .insert(name.to_string(), dims.to_vec());
        }
    }

    /// Non-ANSI formal decl `input [r] a, b;` → one TfPort per name, appended.
    pub(crate) fn parse_tf_port_decl_into(&mut self, ports: &mut Vec<TfPort>) {
        let dir = match self.peek() {
            Some(TokenKind::Word(WordKind::Keyword(Kw::Output))) => {
                self.bump();
                PortDir::Output
            }
            Some(TokenKind::Word(WordKind::Keyword(Kw::Inout))) => {
                self.bump();
                PortDir::Inout
            }
            _ => {
                self.bump();
                PortDir::Input
            }
        };
        let mut net_or_var = self.net_var_kind();
        if net_or_var.is_some() {
            self.bump();
        }
        let mut signed = self.signed_eff(net_or_var);
        let mut range = self.opt_range();
        // §4.5.418: further packed dims — flat declaration + body rewrite (ANSI twin).
        let mut md_dims: Vec<Range> = if range.is_some() {
            self.opt_packed_dims()
        } else {
            Vec::new()
        };
        // §4.5.156 (§3 全 site): reject an inline packed range on a non-vector non-ANSI
        // tf-port kind; a typedef-name port is resolved below (validated at its decl).
        if let Some(k) = net_or_var {
            self.reject_packed_dims_on_nonvector(k, range.is_some());
        }
        // A non-ANSI tf-port type given as a user-defined type name
        // (`input byte_t a;` / `input cfg_t c;`) — resolve a SIMPLE typedef, or a
        // packed struct/union (EXT2-C), exactly as the ANSI path.
        let mut struct_name: Option<String> = None;
        let mut unpacked_struct: Option<String> = None;
        // §3 ⑤ⓕ: the typedef's own unpacked dims, carried onto EVERY declarator in
        // the comma list below — `input a_t a, b;` gives both names the array type,
        // exactly as the declaration binder does for `a_t a, b;`.
        let mut typedef_unpacked: Vec<Dim> = Vec::new();
        let mut typedef_shape: Option<String> = None;
        if net_or_var.is_none() && range.is_none() {
            let pre_shape = self.peek_typedef_name().and_then(|i| i.shape_param);
            if let Some((k, s, r, sn, usn, pd, tu)) = self.try_tf_port_typedef() {
                typedef_shape = pre_shape;
                net_or_var = Some(k);
                signed = s;
                range = r;
                struct_name = sn;
                unpacked_struct = usn;
                md_dims = pd;
                typedef_unpacked = tu;
            }
        }
        let dims = self.flatten_packed_md_formal(&mut range, md_dims);
        loop {
            let n_start = self.cur_span();
            let Some(name) = self.ident() else { break };
            self.const_locals.remove(&name.name);
            // IEEE §13.3: a non-ANSI formal may be an unpacked array too
            // (`input logic [63:0] words [0:7];`). Per-name dims (a comma list can
            // mix `a, mem [0:3]`), mirroring the ANSI path.
            let mut unpacked = Vec::new();
            while self.at_dim_start() {
                match self.parse_dim() {
                    Some(d) => unpacked.push(d),
                    None => break,
                }
            }
            self.carry_typedef_formal_dims(&typedef_unpacked, &mut unpacked, name.span);
            self.reject_packed_md_formal_array(&dims, &unpacked, name.span);
            // Bind a struct/union port name to its layout (scoped by the enclosing
            // tf's snapshot/restore); `input cfg_t a, b;` binds every name.
            if let Some(sn) = &struct_name {
                self.bind_tf_port_struct(&name.name, sn);
            }
            let port = TfPort {
                dir,
                // R6: the non-ANSI formal-decl form has no `ref` spelling to record
                // (the direction slot here only reads `input`/`output`/`inout`).
                dir_spelling: TfDirSpelling::Declared,
                dtype: hdl_ast::DataType::new_tf_port(net_or_var, signed, range.clone()),
                name,
                unpacked,
                default: None, // non-ANSI formals have no default (ANSI-only, §13.5.3)
                shape_param: typedef_shape.as_ref().map(|n| Ident {
                    id: hdl_ast::UseId::UNNUMBERED,
                    name: n.clone(),
                    span: n_start,
                }),
                span: n_start.to(self.prev_span()),
            };
            self.bind_packed_md_formal(&port.name.name, &dims);
            // …and the NON-ANSI formal spelling records its name too (see
            // `note_tf_formal_names`); this list is appended during the body parse.
            self.local_decl_names.insert(port.name.name.clone());
            // R5: an unpacked-struct formal expands to its N member ports (per name in
            // a comma list); every other formal appends one (byte-identical pre-R5).
            match &unpacked_struct {
                Some(tyname) => {
                    let members = self.unpacked_struct_member_ports(&port, tyname);
                    ports.extend(members);
                }
                None => ports.push(port),
            }
            if !self.eat(TokenKind::Comma) {
                break;
            }
        }
        self.expect(TokenKind::Semi, "';' after tf-port declaration");
    }

    /// GAP-D helper: parse a block-local declaration carrying an explicit
    /// `automatic` lifetime override (`automatic <type> <name>;`, IEEE §6.21),
    /// stamping `lifetime = Some(true)`. Split out of `block_body` and marked
    /// `#[inline(never)]` so its locals never enlarge that hot recursive frame
    /// (the MAX_STMT_DEPTH budget is frame-sized — see the call site). Snapshots
    /// `scope` before a user-type decl, exactly like the inline typedef-var
    /// branch, so a block-local shadow does not leak its binding out of the block.
    #[inline(never)]
    pub(crate) fn parse_automatic_block_decl(
        &mut self,
        scope: &mut Option<Box<ScopeSnapshot<'s>>>,
    ) -> Option<NetVarDecl> {
        self.bump(); // 'automatic' — `static` is not reserved, so only this reaches here
        if self.net_var_kind().is_some() {
            let mut d = self.parse_block_plain_decl(scope)?;
            d.lifetime = Some(true);
            Some(d)
        } else if let Some(info) = self.peek_block_typedef_decl() {
            if scope.is_none() {
                *scope = Some(Box::new(self.snapshot_scope()));
            }
            let mut d = self.parse_typed_decl(info)?;
            d.lifetime = Some(true);
            Some(d)
        } else {
            None
        }
    }
}
