//! cast expressions — split out of the original `hdl-parser` lib.rs (mechanical move).

use super::*;

impl Parser<'_, '_> {
    /// Finish a size/typedef cast whose casting type is the already-parsed primary
    /// `ty` and whose cursor is at `'(`. A plain `Ident` casting type → `Named`
    /// (resolved at elaborate; class casts loud-reject there); any other primary
    /// (number, `(W+1)`, arithmetic) → `Size`. (SV §6.24.)
    pub(crate) fn parse_size_or_named_cast(&mut self, ty: Expr) -> Expr {
        let start = ty.span;
        self.bump(); // '
        self.expect(TokenKind::LParen, "'(' to open a cast");
        let operand = self.expr(0);
        self.expect(TokenKind::RParen, "')' closing a cast");
        let end = self.prev_span();
        // B2 (§6.24.1): `T'(e)` where T is a simple vector/enum typedef → a numeric
        // cast to T's width and sign. Desugar to the composition of the existing
        // built-in casts `(signed'|unsigned')(W'(e))` — the size cast sets the
        // width (extending with the OPERAND's sign), then the signing cast stamps
        // T's signedness. A struct/union/class/multi-dim/atom/2-state typedef has
        // no simple (width, signed) form and stays loud (the `Named` arm).
        //
        // Round-9 PKG2: the casting type may be package-scoped (`pkg::T'(e)`),
        // which parses as a `PkgScoped` primary. The parser registers a
        // `"pkg::T"` twin of each package typedef (its typedef, packed and union
        // slots, `type_rec.rs`), so `simple_typedef_cast` resolves
        // the scoped key exactly like a bare name. A scoped SIZE cast
        // `pkg::WIDTH'(e)` (WIDTH a localparam, not a typedef) returns `None` here
        // and falls through to the `Size` arm unchanged — a genuine size cast.
        let td_key: Option<String> = match &ty.kind {
            ExprKind::Ident(path) if path.segments.len() == 1 => {
                Some(path.segments[0].name.clone())
            }
            ExprKind::PkgScoped { pkg, name } => Some(format!("{}::{}", pkg.name, name.name)),
            _ => None,
        };
        // A constant declared or imported nearer than an enum with a keyword base hides it: `T`
        // is then a size (`localparam T = 8;` in a generate block, a module's own parameter).
        // Not asked for any other type: a size cast by a name folds in fewer constants than
        // the type's (`{T'(1), T'(2)}`, `$bits(T'(3))`).
        let td_key = td_key.filter(|k| {
            let keyword_enum = |i: TypeInfo| i.enum_type && i.range.is_none();
            !(self.td(k).is_some_and(keyword_enum) && self.constant_hides_type(k))
        });
        if let Some(key) = &td_key {
            if let Some(e) = self.enum_type_cast(key, &operand, start, end) {
                return e;
            }
            // §3 ⑤ ⓒ: a symbolic-layout struct casts to its width EXPRESSION.
            let sized = match self.simple_typedef_cast(key) {
                Some((w, signed)) => Some((
                    Expr {
                        kind: ExprKind::IntLit {
                            kind: IntLitKind::Decimal,
                            raw: w.to_string(),
                            origin: LitOrigin::Parser,
                        },
                        span: start,
                    },
                    signed,
                )),
                None => self
                    .sym_typedef_cast(key)
                    .or_else(|| self.type_param_cast(key)),
            };
            // §3 ⑤ⓕ: `T'(e)` desugars to `signing'(T$w'(e))`. The WIDTH always rode
            // the `T$w` expression; the SIGN used to be the DEFAULT's, baked in as a
            // parse-time bool, so a module that cast to `T` kept `T`'s STRICT shape
            // guard. It is now a `SigningParam` node naming `T$s`, which elaborate
            // folds per instance — so only the 2-STATE axis of this position stays
            // uncarried (a cast node has no kind field for `shape_kind` to move).
            let cast_shape: Option<Ident> = if sized.is_some() {
                match self.td(key) {
                    Some(info) => {
                        let sp = self.carried_shape_param(&info, start);
                        match &sp {
                            Some(_) => self.note_uncarried_axes(&info, SHAPE_AXIS_TWO_STATE),
                            None => self.note_uncarried_shape_use(&info),
                        }
                        sp
                    }
                    None => None,
                }
            } else {
                None
            };
            if let Some((width_expr, signed)) = sized {
                let inner = Expr {
                    kind: ExprKind::Cast {
                        target: CastTarget::Size(Box::new(width_expr)),
                        expr: Box::new(operand),
                    },
                    span: start,
                };
                let target = match cast_shape {
                    Some(shape_param) => CastTarget::SigningParam { shape_param },
                    None => CastTarget::Signing { signed },
                };
                return Expr {
                    kind: ExprKind::Cast {
                        target,
                        expr: Box::new(inner),
                    },
                    span: start.to(end),
                };
            }
        }
        let target = match ty.kind {
            ExprKind::Ident(path) => CastTarget::Named(path),
            _ => CastTarget::Size(Box::new(ty)),
        };
        Expr {
            kind: ExprKind::Cast {
                target,
                expr: Box::new(operand),
            },
            span: start.to(end),
        }
    }

    /// Map a casting-type keyword (`int`/`byte`/…/`signed`/`unsigned`) to its
    /// `CastTarget`, or `None` if the keyword is not a casting type. `realtime'`
    /// folds to `real`. (SV §6.24.)
    pub(crate) fn cast_type_kw(kw: Kw) -> Option<CastTarget> {
        use CastPrim as P;
        use CastTarget as C;
        Some(match kw {
            Kw::Int => C::Prim(P::Int),
            Kw::Integer => C::Prim(P::Integer),
            Kw::Byte => C::Prim(P::Byte),
            Kw::Shortint => C::Prim(P::Shortint),
            Kw::Longint => C::Prim(P::Longint),
            Kw::Bit => C::Prim(P::Bit),
            Kw::Logic => C::Prim(P::Logic),
            Kw::Reg => C::Prim(P::Reg),
            Kw::Time => C::Prim(P::Time),
            Kw::Real | Kw::Realtime => C::Prim(P::Real),
            Kw::Signed => C::Signing { signed: true },
            Kw::Unsigned => C::Signing { signed: false },
            _ => return None,
        })
    }

    /// The casting type of `string'(e)` (IEEE §6.16 / §6.24.1), with the cursor
    /// still ON the `string` keyword so the reserved segment carries its span.
    ///
    /// `string` is a keyword, so it cannot be returned by [`Self::cast_type_kw`]
    /// (which is span-free and maps to the `Prim`/`Signing` targets) and it cannot
    /// reach `parse_size_or_named_cast` (which needs the casting type to have
    /// parsed as a PRIMARY). It rides `CastTarget::Named` under the reserved
    /// spelling `hdl_ast::STRING_CAST_NAME` rather than a new `CastTarget` variant: a
    /// variant flips the frozen hdl-ast schema hash and invalidates every `.vu`,
    /// while the keyword guarantees no user name can collide with the reserved one.
    pub(crate) fn string_cast_target(&self) -> CastTarget {
        let span = self.cur_span();
        CastTarget::Named(HierPath {
            segments: vec![Ident {
                id: hdl_ast::UseId::UNNUMBERED,
                name: STRING_CAST_NAME.to_string(),
                span,
            }],
            span,
        })
    }

    /// Finish a keyword cast `int'(e)` / `signed'(e)` whose cursor is at the type
    /// keyword and where `'(` is already confirmed to follow. (SV §6.24.)
    pub(crate) fn parse_keyword_cast(&mut self, target: CastTarget) -> Expr {
        let start = self.cur_span();
        self.bump(); // type keyword
        self.bump(); // '
        self.expect(TokenKind::LParen, "'(' to open a cast");
        let operand = self.expr(0);
        self.expect(TokenKind::RParen, "')' closing a cast");
        Expr {
            kind: ExprKind::Cast {
                target,
                expr: Box::new(operand),
            },
            span: start.to(self.prev_span()),
        }
    }

    /// The compile-time bit width of a struct/union or simple-typedef TYPE NAME (used
    /// by `$bits(T)`). A packed struct is the SUM of its field widths; a packed union
    /// is the MAX; a simple typedef (`typedef logic [7:0] t` / `typedef int i_t`) is
    /// its base kind/range width times any packed dims. `None` (→ the `$bits` site
    /// stays a normal expression, loud in elaborate) for a class-handle alias or an
    /// unknown name.
    pub(crate) fn bits_of_type_name(&self, name: &str) -> Option<u32> {
        if let Some(layout) = self.packed_layout(name) {
            return Some(if self.is_union(name) {
                layout.fields.iter().map(|f| f.2).max().unwrap_or(0)
            } else {
                layout.fields.iter().map(|f| f.2).sum()
            });
        }
        let info = self.td(name)?;
        // Only an INTEGRAL alias has a fixed `$bits` here. A `real`/`realtime` (64-bit,
        // but `member_width_kind` gives a bogus 1) / `string` (dynamic) / class-handle
        // alias returns None → the site stays a normal expr (loud in elaborate) rather
        // than folding a wrong width. (`$bits(real_var)` uses the elaborate path, which
        // sizes a real variable correctly — this only gates a bare TYPE name.)
        if info.class_name.is_some() || !Self::member_kind_is_integral(info.kind) {
            return None;
        }
        let mut w = self.member_width_kind(info.kind, &info.range)?;
        for d in &info.packed {
            w = hdl_ast::range_rules::dim_mul_u32(w, self.member_width(&Some(d.clone()))?)?;
        }
        // §3 ⑤ⓕ: `$bits(a_t)` of an UNPACKED-array typedef is the element width
        // times every unpacked dim — both oracles say 32 for
        // `typedef logic [7:0] a_t [0:3]`, 64 for a 2-D one. Folded with the same
        // `member_width` / `const_bound` pair the PACKED loop above uses, so a
        // dimension that does not fold declines the whole answer and the site stays
        // loud exactly as it did.
        //
        // ⚠️ `Dyn` / `Queue` / `Assoc` decline on purpose and there is no oracle to
        // move toward: iverilog rejects `$bits` of a `[]` / `[$]` typedef
        // ("Invalid data type for $bits()") and verilator CRASHES on both
        // ("Verilator internal fault"); `[string]` is iverilog-reject vs verilator 0.
        for d in &info.unpacked {
            let n = match d {
                Dim::Range(r) => self.member_width(&Some(r.clone()))?,
                Dim::Size(e) => u32::try_from(self.const_bound(e)?).ok()?,
                Dim::Dyn | Dim::Queue(_) | Dim::Assoc(_) => return None,
            };
            w = hdl_ast::range_rules::dim_mul_u32(w, n)?;
        }
        Some(w)
    }

    /// Parse a `$bits(<type>)` TYPE argument (cursor just AFTER the `(`): a data-type
    /// keyword with optional signedness + packed dims (`logic [15:0]`, `int`), or a
    /// struct/union/simple-typedef NAME (`s_t`). Returns the folded bit width and
    /// consumes through the closing `)`. `None` (the caller then restores the cursor)
    /// when the argument is NOT a bare type — an ordinary `$bits(expr)` (a variable,
    /// `arr[i]`, a `x.field`) then parses normally and the elaborator sizes it.
    pub(crate) fn parse_bits_type_arg(&mut self) -> Option<u32> {
        // A data-type keyword (`logic`/`bit`/`int`/…) is never a valid expression, so
        // this is unambiguously a type. Optional signedness + packed dims fold in.
        if let Some(kind) = self.net_var_kind() {
            // Only an INTEGRAL keyword has a fixed integral `$bits`; `real`/`realtime`/
            // `string`/`event`/… return None so the site stays loud (correct-or-loud),
            // never a silently-wrong 1-bit fold. Checked BEFORE consuming any token.
            if !Self::member_kind_is_integral(kind) {
                return None;
            }
            self.bump(); // kind keyword
            let _ = self.opt_signed(); // signedness does not change the bit width
            let range = self.opt_range();
            let mut w = self.member_width_kind(kind, &range)?;
            while self.peek() == Some(TokenKind::LBracket) {
                let d = self.opt_range()?;
                w = hdl_ast::range_rules::dim_mul_u32(w, self.member_width(&Some(d))?)?;
            }
            if self.peek() == Some(TokenKind::RParen) {
                self.bump(); // )
                return Some(w);
            }
            return None;
        }
        // A bare type NAME (`$bits(s_t)`) — only when it is a KNOWN type AND the very
        // next token is `)`, so `$bits(var)` / `$bits(var.field)` / `$bits(arr[i])`
        // fall through to the expression path.
        if self.is_ident() && self.peek_at(1) == Some(TokenKind::RParen) {
            let w = self.bits_of_type_name(self.cur_name())?;
            self.bump(); // type name
            self.bump(); // )
            return Some(w);
        }
        // §3 ⑤ⓕ: …and its package-SCOPED spelling (`$bits(pkg::T)`). It resolves
        // through the SAME table with no new width rule: the parser registers a
        // `"pkg::T"` twin of every package typedef in `typedefs` / `struct_layouts` /
        // `union_type_names` (the twin `parse_size_or_named_cast` already reads for
        // `pkg::T'(e)`), so `bits_of_type_name` answers a scoped key exactly as it
        // answers a bare one — including the declines (`real` / `string` / class
        // handle / `[]` / `[$]`), which is what keeps the loud cases loud.
        //
        // Both oracles: 32 for `typedef logic [7:0] a_t [0:3]` and 8 for the SCALAR
        // twin `typedef logic [7:0] e_t` — the scalar was loud too, so one gate buys
        // both. Without this the argument falls through to the expression path and
        // elaborate reports `pkg::T` "does not name a package constant or variable".
        if self.is_ident()
            && self.peek_at(1) == Some(TokenKind::ColonColon)
            && matches!(self.peek_at(2), Some(TokenKind::Word(WordKind::Ident)))
            && self.peek_at(3) == Some(TokenKind::RParen)
        {
            let key = format!("{}::{}", self.cur_name(), self.name_at(2));
            // `?` BEFORE any bump — an unknown scoped name must leave the cursor
            // untouched so the expression path sees the whole `pkg::T`.
            let w = self.bits_of_type_name(&key)?;
            self.bump(); // pkg
            self.bump(); // ::
            self.bump(); // T
            self.bump(); // )
            return Some(w);
        }
        None
    }
}
