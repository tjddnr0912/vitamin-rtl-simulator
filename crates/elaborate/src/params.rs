//! parameter binding / overrides — split out of the original `elaborate` lib.rs (mechanical move).

use super::*;

/// One instance's parameter overrides, already resolved against the module's
/// parameter port list by `resolve_param_overrides` — name-keyed, so the ANSI header
/// loop and the module-BODY loop in `instance.rs` bind from the SAME decision about
/// which override targets which declaration.
///
/// The four maps are not interchangeable and each answers a different question:
/// `by_name` = the override folded to an i64 (`Some(None)` = written but did not
/// fold); `fill` = a `'0`/`'1` literal re-folded at the target's declared width;
/// `text` = a string override (`value` is i64-only, so dropping it ran the child with
/// its default at exit 0); `unfoldable` = written and did not fold, which must be
/// loud rather than a silent fallback to the declared default.
#[derive(Default, Clone)]
pub(crate) struct ParamOverrides {
    pub(crate) by_name: BTreeMap<String, Option<i64>>,
    pub(crate) fill: BTreeMap<String, (ast::IntLitKind, String)>,
    pub(crate) text: BTreeMap<String, String>,
    pub(crate) unfoldable: std::collections::BTreeSet<String>,
    /// The wide channel — see `ResolvedOverride::bits`. It carries the override's
    /// WIDTH as well as its value, which is what §6.20.2 gives an untyped parameter.
    pub(crate) bits: BTreeMap<String, ir::ConstVal>,
    /// Is the override EXPRESSION signed — see `ResolvedOverride::signed`. Read only
    /// when the value has to be EXTENDED past the 64-bit integer lane, where the sign
    /// of the i64 is not enough to decide (three expressions with the same i64 extend
    /// two different ways).
    pub(crate) signed: BTreeMap<String, bool>,
    /// The override EXPRESSION's own `(width, signed)` from Table 11-21, for the
    /// operator-topped shapes `bits` declines — see `ResolvedOverride::self_meta` and
    /// `Elaborator::override_self_meta`. Read by `bind_one_param` on the UNTYPED,
    /// unranged lane only, and only after `bits`.
    pub(crate) self_meta: BTreeMap<String, (u32, bool)>,
    /// The same override's value re-folded at `self_meta` — see
    /// `Elaborator::override_self_value`. Read only where `self_meta` is read.
    pub(crate) self_val: BTreeMap<String, i64>,
    /// §3 ⑤ ⓒ: the whole-array channel — see `ResolvedOverride::array`. Consumed
    /// by `bind_array_param` for a header array parameter; a scalar target never
    /// reads it (a scalar override never fills it either).
    pub(crate) arrays: BTreeMap<String, Vec<i64>>,
    /// §3 ⑤ ⓔ: names whose override is a select of an array-parameter element — see
    /// `ResolvedOverride::elem_select`.
    pub(crate) elem_select: std::collections::BTreeSet<String>,
    /// Names whose override reads an enum cast — see `ResolvedOverride::enum_cast`.
    pub(crate) enum_cast: std::collections::BTreeSet<String>,
    /// See `ResolvedOverride::typed`.
    pub(crate) typed: BTreeMap<String, value::enum_cast::TypedGiven>,
    /// The real channel — see `ResolvedOverride::real`. Read by `bind_one_param`'s real
    /// route: it makes an UNTYPED target real, and it is the override's value there.
    pub(crate) real: BTreeMap<String, f64>,
}

impl ParamOverrides {
    /// Does any channel target this declaration? The module-body loop asks this to
    /// decide whether a body parameter is bound by `bind_one_param` (override
    /// applied, or a loud rejection owed) or folded by its own decl-order pass.
    ///
    /// All four terms are checked, but `text` can never decide it alone: a named string
    /// override always sets `unfoldable` too (its `value` is None and `had_value` is
    /// true), and the positional arm always sets `by_name`. `fill` IS sole — for a
    /// NAMED `'x`/`'z`, which `bind_one_param` refuses. (Measured, both ways: dropping
    /// `text` from this list changes no answer in the whole suite; dropping `fill`
    /// used to change none either, until that refusal existed.)
    pub(crate) fn targets(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
            || self.fill.contains_key(name)
            || self.text.contains_key(name)
            || self.unfoldable.contains(name)
            || self.arrays.contains_key(name)
    }

    /// Drop every channel's entry for `name` before a later override writes its own.
    ///
    /// Last write wins ACROSS channels, not merely within one. The overrides arrive in
    /// one list with `defparam` appended after the instance's `#()` (IEEE §23.10.1 —
    /// a `defparam` supersedes the parameter assignment), and each channel used to
    /// insert independently: `sub #(.K('0)) u(); defparam u.K = 6;` wrote `fill` then
    /// `by_name`, and since `bind_one_param` prefers the declared-width fill re-fold,
    /// the `'0` won and the `defparam` was silently ignored (iverilog: 6, vita: 0).
    ///
    /// `had_value` gates it because `.W()` with no expression is not an override at
    /// all — it legally means "keep the default" and must not erase a real one.
    fn clear_target(&mut self, name: &str, had_value: bool) {
        if !had_value {
            return;
        }
        self.by_name.remove(name);
        self.fill.remove(name);
        self.text.remove(name);
        self.unfoldable.remove(name);
        self.bits.remove(name);
        self.signed.remove(name);
        self.self_meta.remove(name);
        self.self_val.remove(name);
        self.elem_select.remove(name);
        self.enum_cast.remove(name);
        self.typed.remove(name);
        self.real.remove(name);
    }
}

impl Elaborator<'_> {
    pub(crate) fn param_decl_width(&self, p: &ast::ParamDecl) -> Option<(u32, bool)> {
        self.param_decl_width_opt(p, false, false)
    }

    /// The width environment a self-determined initializer may be sized in.
    ///
    /// `Some(empty)` on the unrestricted lane — every consumer then reads its leaf
    /// widths out of `param_meta` exactly as it did before, so that lane is unchanged.
    ///
    /// Under `declared_only` it is the CERTIFIED environment or nothing:
    /// [`Elaborator::declared_override_widths`] admits a NAME only when
    /// `narrow_param_bits` proves its width is declared (a `param_range` entry at LSB 0,
    /// descending, AGREEING with `param_meta`), and `ctx_width_names_are_evident` then
    /// requires every name the sizing walk will meet to be one of them. `None` means
    /// "not provable" and the caller must decline, which is what keeps a value-inferred
    /// width (§4.5.363's 263-bit net) out of `param_range`.
    fn declared_env_for(&self, e: &ast::Expr, declared_only: bool) -> Option<ConstWidths> {
        if !declared_only {
            return Some(ConstWidths::new());
        }
        let envw = self.declared_override_widths(e)?;
        Self::ctx_width_names_are_evident(e, &envw).then_some(envw)
    }

    /// The signedness twin of [`Self::declared_env_for`]: the env-aware resolver on the
    /// certified lane (a name's sign must come from the SAME declaration its width did),
    /// and the pre-existing scope resolver on the unrestricted lane, which keeps that
    /// lane byte-identical.
    fn declared_env_signed(&self, e: &ast::Expr, envw: &ConstWidths, declared_only: bool) -> bool {
        if declared_only {
            self.const_signed_env(e, envw)
        } else {
            self.const_expr_signed(e)
        }
    }

    /// Whether a concatenation's width comes from its operands' OWN stated widths,
    /// with nothing inferred anywhere in the tree.
    ///
    /// A SIZED literal qualifies as a leaf outright. An unsized decimal is sized from
    /// its value and never qualifies. A NAME qualifies only when `envw` records a
    /// non-zero width for it — `envw` being `declared_override_widths`' answer, where a
    /// name is present only if `narrow_param_bits` proved its width is a DECLARED fact.
    /// A bare `param_meta` read would not do: that map holds inferred widths beside
    /// declared ones and this predicate cannot see which kind a given name got.
    /// The replication COUNT is deliberately not examined: it scales the width but
    /// contributes none of its own bits.
    fn concat_width_is_declared(e: &ast::Expr, envw: &ConstWidths) -> bool {
        match &e.kind {
            ast::ExprKind::IntLit { kind, .. } => matches!(kind, ast::IntLitKind::Sized),
            ast::ExprKind::Ident(p) if p.segments.len() == 1 => {
                matches!(envw.get(&p.segments[0].name), Some((w, _)) if *w > 0)
            }
            ast::ExprKind::Paren { inner } => Self::concat_width_is_declared(inner, envw),
            ast::ExprKind::Concat { parts } => parts
                .iter()
                .all(|q| Self::concat_width_is_declared(q, envw)),
            ast::ExprKind::Replicate { value, .. } => value
                .iter()
                .all(|q| Self::concat_width_is_declared(q, envw)),
            _ => false,
        }
    }

    /// [`Self::param_decl_width`] for a declaration whose DEFAULT is what binds — no
    /// override reached it.
    ///
    /// Only then may a concatenation initializer supply the width. IEEE §6.20.2 gives
    /// an untyped parameter the range of its FINAL override value, so keying the width
    /// on the declared expression truncates the override: `#(parameter P = {2{8'h1}})`
    /// overridden with `32'hDEADBEEF` came out 16 bits holding `beef`, where both
    /// oracles keep 32 bits and `deadbeef`. A DECLARED TYPE legitimately survives an
    /// override; a self-determined initializer expression does not, because the value
    /// it was determined from has been replaced.
    pub(crate) fn param_decl_width_unoverridden(&self, p: &ast::ParamDecl) -> Option<(u32, bool)> {
        self.param_decl_width_opt(p, false, true)
    }

    /// [`Self::param_decl_width_unoverridden`] restricted to DECLARED provenance — the
    /// `(width, signed)` twin of what `param_decl_range_opt` records, and the only meta the
    /// wide bit domain may resize against.
    ///
    /// ⚠️ The unrestricted wrapper is NOT interchangeable here even on the decline path
    /// it is reached from. Three of its value-inferring arms are already fenced off by
    /// needing a folded value, but its concatenation / ternary / operator / alias arms
    /// are not: they size a leaf NAME through `param_meta`, where inferred widths live,
    /// so they could hand back a width nothing declared. Truncating a folded value to
    /// such a width is the §4.5.363 263-bit-net shape with the sign flipped. Under
    /// `declared_only` those same arms size the leaf through `narrow_param_bits`
    /// instead and decline when it cannot prove the width — see
    /// [`Self::declared_env_for`].
    pub(crate) fn param_decl_width_declared(&self, p: &ast::ParamDecl) -> Option<(u32, bool)> {
        self.param_decl_width_opt(p, true, true)
    }

    /// [`Self::param_decl_width_declared`] for a declaration an OVERRIDE reached — the
    /// declared range / type / sized literal only, with nothing the initializer's own
    /// value could have supplied.
    pub(crate) fn param_decl_width_declared_overridden(
        &self,
        p: &ast::ParamDecl,
    ) -> Option<(u32, bool)> {
        self.param_decl_width_opt(p, true, false)
    }

    /// The override text to apply to `p`: every string override, LITERAL or folded.
    ///
    /// Where it lands is `bind_one_param`'s decision and it is made on the TARGET's
    /// declaration: an untyped one (§6.20.2 — the type follows the value) takes the
    /// width-free string map; a typed or ranged one takes the string's bytes at its
    /// declared width (§5.9), which is what both oracles bind — `#(.P("a"))` onto
    /// `parameter logic [15:0] P` is `0061`, a forwarded `localparam S = "ab"` is
    /// `6162`. The string map carries no width, so a typed target in it lost its
    /// declared one (`61`, 8 bits) and a folded string was refused or, positionally,
    /// dropped for the declared default.
    pub(crate) fn override_text_for(ov: &crate::toplevel::ResolvedOverride) -> Option<String> {
        ov.str.clone()
    }

    /// An UNTYPED declaration: no range and no type keyword (`string` parses as this
    /// too). Only such a parameter takes the type of its VALUE (§6.20.2) — a real
    /// literal makes it `real`, a string literal a string. A declared type or range
    /// is a context the value is converted into (§6.24.1, §5.9).
    pub(crate) fn param_is_untyped(p: &ast::ParamDecl) -> bool {
        p.dtype.range.is_none() && matches!(p.ty, ast::ParamType::Implicit)
    }

    /// The mark of `p`, bound with no override. An untyped `p` whose value reads a guess is one, unless a
    /// fold gave it its type ; a declared type is a fact, which both oracles honour whatever the value was
    /// folded from.
    pub(crate) fn own_mark(
        &self,
        p: &ast::ParamDecl,
        typed: Option<const_wide::WideBits>,
    ) -> TypeMark {
        TypeMark {
            guess: matches!(p.ty, ast::ParamType::Implicit | ast::ParamType::Time)
                && self.ast_reads_guessed_param(&p.value)
                && self.enum_fold_type(p).is_none(),
            ..self.typed_mark(p, typed)
        }
    }

    /// The sign of the type an instance gives `T`, where `p` is a `parameter T P` under a
    /// `parameter type T`: its range is `[T$w-1:0]` or, for several packed dimensions, over their
    /// product, and `T$s` holds the sign. A struct with a member of type `T` has a sign of its own ; its
    /// range is over the width of the member, `|T$w-1| + 1`.
    pub(crate) fn given_type_signed(&self, p: &ast::ParamDecl) -> Option<bool> {
        use ast::ExprKind::{Binary, Ident};
        let Binary { lhs, .. } = &p.dtype.range.as_ref()?.msb.kind else {
            return None;
        };
        let of_type = matches!(p.dtype.kind(), ast::TypeKind::NotRecorded);
        let product = matches!(&lhs.kind, Binary { op, .. } if *op == ast::BinOp::Mul);
        if !of_type || !(product || matches!(lhs.kind, Ident(_))) {
            return None;
        }
        let mut names = Vec::new();
        collect_bare_idents(lhs, &mut names);
        let stem = crate::decl_collide::carrier_stem(&names.first()?.0)?;
        self.cast_shape_signed(&ast::Ident {
            id: hdl_ast::UseId::FORGED,
            name: format!("{stem}$s"),
            span: p.span,
        })
    }

    /// The string value of an UNTYPED parameter's declared default: its LITERAL first,
    /// and only then the widened constant-domain fold.
    ///
    /// The literal question comes first so that every shape which bound a string
    /// before the fold existed still takes byte-identically the same route.
    ///
    /// The gate exists because `str_param_raw` carries **no width**, and the string
    /// route runs BEFORE the width-carrying numeric and wide paths at every consumer.
    /// A declaration that states a width or an integral type would lose it — for a
    /// literal as much as for a fold: `localparam logic [15:0] A = "a";` came out 8
    /// bits `61` and `logic [7:0] D = "ab"` 16 bits `6162`, where both oracles give
    /// `0061` and `62` (§5.9 — the string's bytes at the declared width). Such a
    /// declaration declines here and the numeric fold converts it
    /// (`param_leaf_bits`).
    ///
    /// An untyped, unranged declaration has no width to lose: `localparam Q =
    /// {"A","B"}` measures 16706 at 16 bits on vita *and* on both oracles.
    ///
    /// `overridden` = a NUMERIC override targets this parameter, so the declared
    /// default is not what binds. The folded fallback must stand down then: an untyped
    /// `parameter W = {"A","B"}` is an ordinary numeric parameter whose default happens
    /// to be a string expression, and both oracles apply `#(.W(9))` to it and print 9.
    /// Folding the default into the width-free string map instead makes the override
    /// vanish and the design run at 16706 — a silently different design at exit 0,
    /// which is worse than the false-loud it replaced.
    pub(crate) fn param_str_or_folded(
        &self,
        p: &ast::ParamDecl,
        overridden: bool,
    ) -> Option<String> {
        if !Self::param_is_untyped(p) {
            return None;
        }
        Self::param_str_literal(&p.value).or_else(|| {
            (!overridden)
                .then(|| self.const_str_in_scope(&p.value))
                .flatten()
        })
    }

    /// [`Self::param_decl_width`] with an OPT-IN provenance filter.
    ///
    /// `declared_only` = answer only when the width came from a DECLARED RANGE, a
    /// TYPE, a LITERAL, or a self-determined operator over leaves whose widths are
    /// themselves declared facts — never from inference over the folded value.
    ///
    /// ⚠️ The distinction is not cosmetic, and it was measured the hard way. The
    /// final fallthrough sizes an untyped expression initializer as
    /// `min_signed_bits(v).max(32)`, so `localparam W = ~8'hCB;` records 32 for a
    /// value whose real self width is 8. A consumer that EXTRACTS BITS from that
    /// width invents bits that do not exist: `logic [(W[15:8])+8-1:0] v;` declared a
    /// **263-bit** net where iverilog declares 1. The bound was correct before the
    /// select fold existed, so trusting the inferred width is a correct→silent-wrong
    /// regression, not a residue — which is why the select path opts in here instead
    /// of reading `param_meta` directly.
    ///
    /// ⚠️ What the flag fences off is INFERENCE, not names. The bare-ALIAS, CONCAT,
    /// TERNARY and OPERATOR arms all answer under it when — and only when — every NAME
    /// leaf's width is proved declared by `narrow_param_bits`
    /// (`declared_override_widths` + `ctx_width_names_are_evident`, or
    /// `concat_width_is_declared` for the concatenation family; see
    /// [`Self::declared_env_for`]). That proof is what the 263-bit shape above cannot
    /// pass: `W`'s width there is inferred, so it is not in the environment and the arm
    /// declines exactly as before. One unprovable leaf declines the whole initializer,
    /// so this can only move a declaration from "no recorded range" to a range every
    /// leaf proved. The `pkg::` ALIAS arm still declines outright — its source's
    /// provenance lives in `pkg_const_meta`, which this proof does not cover.
    fn param_decl_width_opt(
        &self,
        p: &ast::ParamDecl,
        declared_only: bool,
        default_binds: bool,
    ) -> Option<(u32, bool)> {
        if matches!(p.ty, ast::ParamType::Real | ast::ParamType::Realtime) {
            return None;
        }
        if let Some(r) = &p.dtype.range {
            match self.range_facts_pair(r) {
                Ok(f) => Some((
                    hdl_ast::range_rules::Lane::ParamRange.width_u32(f.msb, f.lsb),
                    p.dtype.signed,
                )),
                Err(_) => None, // unfoldable bound: leave it value-inferred (loud elsewhere)
            }
        } else if matches!(p.ty, ast::ParamType::Integer) {
            // `int`/`integer` are 32-bit; signedness comes from the decl (signed by
            // default, `int unsigned` / `unsigned integer` flip it — the parser sets
            // `p.dtype.signed` accordingly).
            Some((32, p.dtype.signed))
        } else if matches!(p.ty, ast::ParamType::Time) {
            // §6.11.2: `time` is a 64-bit UNSIGNED integer type, so its width comes
            // from the declaration and never from the initializer — the same rule the
            // `Integer` arm above states for `int`/`integer`. Without this arm a
            // `time` parameter fell through to the untyped tail below, whose SIZED
            // literal case answers "any reaching param type" and handed back the
            // LITERAL's width: `localparam time A = 8'd5` recorded 8 bits where both
            // oracles record 64, and `parameter time TP = 8'd5` overridden with
            // `16'd9` recorded 8 as well. The tail's own comment already stated this
            // rule ("a `time` param's width is its declared 64-bit type, not the
            // literal's") for the DECIMAL case and left the SIZED case unguarded.
            //
            // The signedness half is the one that shows as a wrong VALUE rather than
            // a wrong `$bits`: `localparam time B = -8'sd2` printed `-2` at 8 signed
            // bits where both oracles print `18446744073709551614`, because `time` is
            // unsigned. `p.dtype.signed` is not consulted — the parser cannot produce a
            // signed `time` parameter (`localparam time signed X` is E2002), and the
            // four sibling containers that already carry this rule all spell it the
            // same way: `hdl-parser/src/params.rs:999`/`:960`, `cover_bins.rs:153`,
            // `inline_fn.rs:107`/`:31`. This function was the missing container.
            Some((64, false))
        } else {
            // Untyped/implicit param — IEEE §6.20.2: the type follows the VALUE.
            // A LITERAL initializer carries its own `(width, signedness)`, which
            // `parse_int_literal` computes exactly: a SIZED literal (`8'hAB`) its
            // declared width; a plain DECIMAL (`42`, `3000000000`) a SIGNED width
            // grown to hold value+sign (§3.5.1 — 32, or 33 for ≥2^31); an
            // UNSIZED-BASED literal (`'hFF` unsigned, `'shFF` signed) its base's
            // sign. Without this an untyped decimal fell through to the
            // value-inferred fallback, which makes a NON-NEGATIVE value UNSIGNED
            // (`const_u32_expr`) — so `localparam A=-1, B=2; A < B` compared
            // UNSIGNED (B unsigned) instead of signed (both signed decimals).
            // The SIZED case applies to any reaching param-type (unchanged); the
            // value-determined DECIMAL/UNSIZED-BASED case is restricted to a
            // genuinely untyped (`Implicit`) param — a `time` param's width is its
            // declared 64-bit type, not the literal's. A non-literal EXPRESSION
            // initializer keeps the value-inferred width — None.
            // Peel `(...)` and a leading unary `-`/`+` to reach the inner literal —
            // that tells us the SIGNEDNESS (a `-`/`+` preserves the operand's sign).
            // 🆕 C ⓐ: an initializer holding an unsized fill is sized by the fill's
            // context — the initializer itself — before any literal arm reads the
            // parser's 32-bit container for it. `default_binds` only: an override
            // replaces the initializer, type and all (§6.20.2).
            if default_binds {
                if let Some((_, meta)) = self.untyped_fill_init(p) {
                    return Some(meta);
                }
                // The type of the fold over an enum cast is a fact as a sized literal's is.
                if let Some(t) = self.enum_fold_type(p) {
                    return Some(t);
                }
            }
            let mut e = &p.value;
            loop {
                match &e.kind {
                    ast::ExprKind::Paren { inner } => e = inner,
                    ast::ExprKind::Unary {
                        op: ast::UnOp::Minus | ast::UnOp::Plus,
                        operand,
                    } => e = operand,
                    _ => break,
                }
            }
            if let ast::ExprKind::IntLit {
                kind,
                raw,
                origin: _,
            } = &e.kind
            {
                // ⚠️ DECLARED PROVENANCE ON THE OVERRIDDEN LANE (§6.20.2). Reaching
                // this tail already means the declaration is `Implicit` with no range
                // — the `Integer` and `Time` arms above are declared TYPES and the
                // `p.dtype.range` arm above is a declared RANGE, and all three legitimately
                // survive an override. An initializer literal does not: §6.20.2 gives
                // an untyped, unranged parameter the range of its FINAL override
                // value, and the literal whose width this arm reports has been
                // replaced. Answering it made `param_decl_range_opt` record the
                // DEFAULT's width in `param_range` while the meta chain recorded the
                // OVERRIDE's in `param_meta`; `narrow_param_bits` requires the two to
                // agree (`const_wide.rs`, `mw == w`) and declined on the mismatch, so
                // BOTH forwarding channels (`override_self_meta` and `override_bits`)
                // lost their width and `bind_one_param`'s `else` answered the LEAF's
                // own default. Measured: `mid #(parameter Q = 8'd1)` overridden
                // `#(.Q(4'd3))` forwarding `leaf #(.P(~Q))` bound 32 bits / fffffffc
                // where both oracles bind 4 / c, and the wrong width CASCADED through
                // a three-level chain at each middle module's own default width.
                // Declining here lets the `ovr.bits` / `meta` fallbacks at the range
                // binder supply the override's width instead.
                //
                // Scoped to `declared_only`: the unrestricted wrapper
                // (`param_decl_width`, `(false, false)`) is a legacy spelling used on
                // the DEFAULT lane too and must keep answering the literal's width.
                // The only callers reaching here with `(true, false)` are
                // `param_decl_width_declared_overridden` and
                // `param_decl_range_opt(p, false)` — both by definition "an override
                // reached this declaration".
                let overridden_declared_lane = declared_only && !default_binds;
                let value_determined = !overridden_declared_lane
                    && (matches!(kind, ast::IntLitKind::Sized)
                        || matches!(p.ty, ast::ParamType::Implicit));
                if value_determined {
                    let cv = literal::parse_int_literal(raw, *kind)?;
                    // A plain unsized DECIMAL is signed and sized to its FOLDED
                    // value's minimal signed width (≥32) — NOT the magnitude
                    // literal's, because `-2^k` needs one fewer bit than `+2^k`
                    // (`-2^31` is 32-bit, `+2^31` 33-bit). SIZED / UNSIZED-BASED
                    // literals carry an explicit width — keep parse_int_literal's.
                    if matches!(kind, ast::IntLitKind::Decimal) {
                        if let Some(v) = self.const_eval_in_scope(&p.value) {
                            return Some((min_signed_bits(v).max(32), true));
                        }
                    }
                    return Some((cv.width, cv.signed));
                }
            }
            // The value-determined ident/expression cases below apply ONLY to a
            // genuinely untyped (`Implicit`) param — a `time` param keeps its
            // declared 64-bit UNSIGNED type, so a bare `time C = D;` must NOT
            // inherit D's sign/width through the ident path (the ident-inherit and
            // the expression path share this one `Implicit` gate).
            if matches!(p.ty, ast::ParamType::Implicit) {
                // A bare in-scope param reference (`localparam C = D;`, or a unary
                // `-D`/`+D`/`~D` peeled above) inherits that param's full `(width,
                // signed)` — so an alias of a narrow/typed param keeps its width.
                // On a MISS (the source has no recorded meta — e.g. a `time` param,
                // or an unfoldable-width source), fall to the value-inferred default
                // (`None`) rather than value-sizing the folded i64 below: a bare
                // alias must keep the SOURCE's width, not shrink to its value's.
                //
                // ⚠️ Under `declared_only` the width may NOT come from `param_meta`,
                // which is where value-INFERRED widths are recorded. It comes from
                // `narrow_param_bits`, the resolver that answers only when the source's
                // `param_range` entry exists, starts at LSB 0, is descending, and AGREES
                // with `param_meta` — i.e. only when the source's width is a declared
                // fact. That is the provenance proof this arm used to say it was
                // missing: with it, `localparam R = Q;` forwards Q's 4 declared bits
                // instead of recording nothing, and a source with no `param_range` entry
                // (a `$clog2` initializer) or none in `param_meta` (a >64-bit parent)
                // still declines.
                if let ast::ExprKind::Ident(pth) = &e.kind {
                    if pth.segments.len() == 1 {
                        if declared_only {
                            // §2 "Index sealing": the WIDTH-only twin. This arm kept
                            // `(w, s)` and dropped the bits (`.map(|(_, w, s)| (w, s))`
                            // before this slice), so `narrow_param_bits`' layout decline
                            // (`lo != 0 || ascending`) was refusing a declared width for
                            // a question that never reads a bit position. Same guard
                            // chain otherwise — see `const_decl_width.rs`.
                            return self.narrow_param_decl_width(pth);
                        }
                        return self
                            .param_meta
                            .get_at(&self.lex.at_cur(&pth.segments[0].name))
                            .copied();
                    }
                }
                // Same for a bare `pkg::X` alias — inherit the package constant's
                // full `(width, signed)` (MISS → value-inferred, as above).
                if let ast::ExprKind::PkgScoped { pkg, name } = &e.kind {
                    if declared_only {
                        // §2 "Index sealing" ⓒ: the provenance IS knowable — it is
                        // `pkg_const_narrow_bits`, the package twin of
                        // `narrow_param_bits`, which answers only when
                        // `pkg_const_range` and `pkg_const_meta` AGREE and declines a
                        // value-inferred width, a non-zero LSB and an ascending
                        // declaration exactly as the module resolver does. Before it
                        // was consulted here `localparam R = pk::PW;` over a
                        // `parameter logic [35:0]` recorded nothing, so `#(.P(R))`
                        // bound ONE bit / 0 where both oracles bind 36 / `a`.
                        //
                        // ⭐ Now the WIDTH-only twin `pkg_const_decl_width`: this arm
                        // drops the bits, so the bits twin's ascending / non-zero-LSB
                        // decline was refusing a declared width. `localparam L = pk::PA`
                        // over `logic [0:35] PA` forwarded 32 where both oracles say 36.
                        return self.pkg_const_decl_width(&pkg.name, &name.name);
                    }
                    return self
                        .nr
                        .pkg_get(&self.pkg_const_meta, &pkg.name, &name.name)
                        .copied();
                }
                // §11.4.14 / §11.4.7 / §11.8.1: a REDUCTION and a logical NOT are one bit
                // and unsigned whatever their operand is — a type fact of the operator,
                // not a width read off the value, which is why it answers under
                // `declared_only` like a sized literal does. Without this arm the
                // value-inferred tail sized `localparam R = |4'b1010;` at 32 bits where
                // both oracles say 1 (`$bits(R)`), the moment `const_eval_in_scope`
                // learned to fold it — and `!(|4'b1010)`, loud until then, would have
                // gone the same way. Parens only, like the concatenation arm: a peeled
                // `-(|x)` is a context-determined top and stays with
                // `param_init_kept_loud`.
                if default_binds {
                    let mut red = &p.value;
                    while let ast::ExprKind::Paren { inner } = &red.kind {
                        red = inner;
                    }
                    if is_reduction_top(red)
                        || matches!(
                            red.kind,
                            ast::ExprKind::Unary {
                                op: ast::UnOp::LogNot,
                                ..
                            }
                        )
                    {
                        return Some((1, false));
                    }
                    // §11.5.1 / Table 11-21 (§3 ⑤ ⓔ): a SELECT is self-determined and
                    // unsigned — one bit, `|msb-lsb|+1`, or the indexed width — a type
                    // fact of the operator read from its constant bounds alone, so it
                    // answers under `declared_only` like the reduction above; and an
                    // ELEMENT read of a constant array parameter (`A[1]`, spelled as a
                    // bit-select by the parser) inherits the element's DECLARED type,
                    // as a bare alias inherits its source's. Without this arm the
                    // value-inferred tail recorded 32 for `localparam L = W[3:0];` and
                    // for `localparam L = A[1];` over 8-bit elements, where both
                    // oracles answer 4 and 8 — the scalar spelling was silently wrong
                    // before the element spelling could fold at all.
                    if let Some(m) = self.select_init_meta(red) {
                        return Some(m);
                    }
                }
                // §11.4.12 / §11.4.12.1: a concatenation and a replication are
                // SELF-DETERMINED — their width is the sum of their operands' own
                // widths, and they are unsigned. That width is not recoverable from
                // the value (`{2{32'd2}}` is 64 bits wide and 34 bits of magnitude),
                // so without this arm the fallthrough below sized it from the folded
                // i64 as `min_signed_bits(v).max(32)` and recorded 35 where both
                // oracles say 64 — and 32 where they say 4 for `{2{2'd1}}`.
                //
                // It belongs with the type-determined family around it rather than
                // with the value-inferred tail, and it answers under `declared_only`
                // for the same reason a SIZED literal does: the width comes from the
                // operands' own declared widths, never from the value.
                // ⚠️ Under `declared_only` this must prove provenance LEAF BY LEAF,
                // because the resolver it calls cannot: that resolver sizes a NAME from
                // `param_meta` — exactly where value-INFERRED widths are recorded — and
                // guesses `(32, false)` when there is none. Answering unconditionally
                // made a concatenation a laundering wrapper around the very provenance
                // the flag fences off: `localparam W = ~8'hCB; localparam Q = {W};
                // logic [(Q[15:8])+8-1:0] v;` declared a **263-bit** net where iverilog
                // declares 1 — the identical §4.5.363 regression through the concat
                // door.
                //
                // But refusing outright is not the answer either: `S_THREADS[m*32 +:
                // 32]` — how `axi_crossbar` forwards one port's slice of a per-port
                // vector — IS a select over a concatenation, and denying it a width put
                // the whole design back to loud. A concatenation of SIZED LITERALS
                // states its width as plainly as a sized literal does; a leaf that is a
                // name states it as plainly whenever `declared_override_widths` can
                // PROVE the name's width is declared (`narrow_param_bits`), and only an
                // unprovable leaf has to decline. The `{W}` door above stays shut by the
                // same proof: `W`'s width there is inferred, so it is not in `envw`.
                // Parens only: the loop above also peels unary `+`/`-`, and whether a
                // negated concatenation keeps the operand's width is a separate
                // question that wants its own measurement. Without this, `{2{8'h1}}`
                // recorded 16 and `({2{8'h1}})` recorded 32 — one value, two answers.
                let mut cat = &p.value;
                while let ast::ExprKind::Paren { inner } = &cat.kind {
                    cat = inner;
                }
                if default_binds
                    && matches!(
                        cat.kind,
                        ast::ExprKind::Concat { .. } | ast::ExprKind::Replicate { .. }
                    )
                {
                    // Empty on the unrestricted lane, so that lane is byte-identical:
                    // `const_placement_wide` reads its leaf widths out of `param_meta`
                    // exactly as before. Under `declared_only` the certified widths are
                    // handed in instead, and certification requires `param_range` and
                    // `param_meta` to AGREE, so the two sources cannot disagree here.
                    if declared_only {
                        // Certification only — the map is NOT handed to the folder.
                        // `const_placement_wide`'s `envw` means "this interpreter's
                        // LOCALS", and a name it records must come with a VALUE in the
                        // companion `env`; passing a module parameter through it makes
                        // the fold decline outright. Reading the width back out of
                        // `param_meta`, as the empty-env call already does, is exactly
                        // the certified width: `narrow_param_bits` answers only when
                        // `param_range` and `param_meta` AGREE.
                        match self.declared_override_widths(cat) {
                            Some(m) if Self::concat_width_is_declared(cat, &m) => {}
                            _ => return None,
                        }
                    }
                    if let Some((_, w, _)) = self.const_placement_wide(cat, &ConstFrame::new()) {
                        if w > 0 {
                            return Some((w, false));
                        }
                    }
                }
                // §11.4.11: a CONDITIONAL is not value-determined either — its
                // result is as wide as its WIDER ARM, and both arms then widen to
                // that. Like the concatenation above, that width is not recoverable
                // from the value: `Z ? Z : 64'h0100000000000000` is 64 bits wide and
                // 57 bits of magnitude, so the value-inferred tail recorded 58 where
                // both oracles say 64 — the parameter's top bits then read `x` and
                // `axi_crossbar`'s address decode died on them.
                //
                // ⭐ The RULE is not new here: `const_self_width` has carried the
                // §11.4.11 arm (`max(then, else)`) since the `**` exponent work. What
                // was missing is that this inference never ASKED it — the same shape
                // as the concatenation arm above, one operator over.
                //
                // ⚠️ Under `declared_only` it answers ONLY through the certified
                // environment, for the reason the value-inferred tail declines outright:
                // `const_self_width` sizes a NAME from `param_meta`, which is where
                // value-INFERRED widths are recorded, so reading it there would launder
                // the provenance that flag fences off — the §4.5.363 regression the
                // concatenation arm documents, through a different door. The
                // `declared_override_widths` + `ctx_width_names_are_evident` pair is the
                // same proof `override_self_meta` uses on the override lane: every NAME
                // leaf's width must be a declared fact, and one unprovable leaf declines
                // the whole initializer.
                if default_binds {
                    let mut tern = &p.value;
                    while let ast::ExprKind::Paren { inner } = &tern.kind {
                        tern = inner;
                    }
                    if matches!(tern.kind, ast::ExprKind::Ternary { .. }) {
                        if let Some(envw) = self.declared_env_for(tern, declared_only) {
                            if let Some(w) = self.const_self_width(tern, &envw) {
                                if w > 0 {
                                    return Some((
                                        w,
                                        self.declared_env_signed(tern, &envw, declared_only),
                                    ));
                                }
                            }
                        }
                    }
                }
                // Table 11-21, the rest of the operator table: `~` keeps its operand's
                // width, a bitwise pair takes the WIDER of the two, a shift and `**`
                // take the LEFT operand's, and a comparison / equality / logical
                // operator is ONE bit — none of which is recoverable from the folded
                // value, so the value-inferred tail below recorded 32 for every one of
                // them. Measured against both oracles, which agree on all of it:
                // `localparam E = ~8'h5A` printed `ffffffa5` where they print `a5`,
                // `8'hFF << 8'd9` kept the bits they shift out (`0001fe00` vs `00`),
                // `2'd3 ** 4'd10` answered 59049 where they answer 1, and
                // `8'h5A > 8'h01` was 32 bits wide where they say 1. The unary arm
                // covers `-`/`+` too: the peel loop above reaches a bare literal
                // through them, but not `-{4'h5,4'hA}` or `-DD[3:0]` (both oracles 8
                // and 4), which is the measurement the concatenation arm's comment
                // above left open.
                //
                // ⭐ `+`/`-`/`*` are INCLUDED, and that was the hard call. The two
                // tools bind them differently — `localparam Q = 8'd200 + 8'd100` is
                // `12c` at 9 bits on iverilog, `2c` at 8 on verilator, and Table
                // 11-21 says 8 — so the row was filed as an oracle split. It is not
                // one: iverilog contradicts ITSELF, twice. Its own
                // `$bits(8'd200 + 8'd100)` is 8, the same 8 all three tools give,
                // while the parameter binding grows to 9; and in one design it binds
                // `32'd100000 * 32'd100000` at 64 bits but `32'd1 << 32'd33` at 32.
                // Excluding the three would have made vita inherit exactly that
                // inconsistency — `const_expr_self_consistency` pins the property and
                // catches it — so the accept set is the whole operator table, and it
                // lands on verilator's answer in all 60 measured cells.
                //
                // ⚠️ Under `declared_only` it answers ONLY through the certified
                // environment, for the ternary arm's reason: `const_self_width` sizes a
                // NAME from `param_meta` — where value-INFERRED widths are recorded —
                // and guesses 32 when there is none, which is exactly the provenance
                // that flag fences off. `declared_env_for` replaces that guess with
                // widths `narrow_param_bits` proved, and refuses the whole initializer
                // when any leaf is unprovable, so `localparam W = ~8'hCB` still records
                // the 8 its literal states while `localparam W = ~A` over a
                // `$clog2` source (no `param_range` entry) and `~WBIG` over a >64-bit
                // source (no `param_meta` entry) both still record nothing.
                if default_binds {
                    let mut opx = &p.value;
                    while let ast::ExprKind::Paren { inner } = &opx.kind {
                        opx = inner;
                    }
                    let sized_by_operator = matches!(
                        &opx.kind,
                        ast::ExprKind::Unary {
                            op: ast::UnOp::Plus | ast::UnOp::Minus | ast::UnOp::BitNot,
                            ..
                        } | ast::ExprKind::Binary { .. }
                    );
                    if sized_by_operator {
                        if let Some(envw) = self.declared_env_for(opx, declared_only) {
                            if let Some(w) = self.const_self_width(opx, &envw) {
                                if w > 0 {
                                    return Some((
                                        w,
                                        self.declared_env_signed(opx, &envw, declared_only),
                                    ));
                                }
                            }
                        }
                    }
                }
                // An integer-returning SYSTEM function is type-determined for the same
                // reason the user-function CALL below is: §20.8 fixes `$clog2`'s
                // result at a 32-bit signed integer whatever its argument was, and
                // `const_self_width`/`const_signed_env` have said so (32, signed)
                // since the `**` exponent work. This inference never ASKED — there was
                // no `SysCall` arm in this function at all — so `localparam A =
                // $clog2(300);` reached the value-inferred tail, recorded no
                // `param_range` (`param_decl_range_opt` is built on this answer), and
                // every consumer that requires DECLARED provenance then declined:
                // `logic [(~A)[15:8]+8-1:0] v;` declared ONE bit where both oracles
                // declare 263, and `#(.P(~A))` bound the leaf's own default width.
                //
                // Both lanes, unlike the literal arms above: a system function's
                // return type is not replaced by an override the way an untyped
                // parameter's initializer literal is — §6.20.2 retypes from the
                // OVERRIDE's value, and this arm only ever answers for a declaration
                // whose own initializer is the call. `const_eval_in_scope` must
                // already fold it (the Call arm's rule, and row 30's "correct a value,
                // never create one"), and `ast::sysfn::folds_integer` is a NAMED list so a
                // real-returning call cannot reach the integer width.
                if let ast::ExprKind::SysCall { name, .. } = &p.value.kind {
                    if ast::sysfn::folds_integer(&name.name)
                        && self.default_fold(p, default_binds).is_some()
                    {
                        return Some((32, true));
                    }
                }
                // A constant-function CALL is type-determined too: the parameter
                // takes the function's declared RETURN type (§13.4.1), so
                // `localparam X = fb()` with `function byte fb()` is 8 bits signed,
                // not the value-inferred 32 unsigned. Same trio as the cast below.
                if let ast::ExprKind::Call { name, .. } = &p.value.kind {
                    if self.default_fold(p, default_binds).is_some() {
                        if let Some(m) = self
                            .const_fn_def(name)
                            .and_then(|(f, p)| self.const_fn_ret_wsign_in(f, p.as_deref()))
                        {
                            return Some(m);
                        }
                    }
                }
                // A CAST initializer is type-determined, not value-determined: the
                // casting type states the width outright (§6.24), so `localparam
                // PL = longint'(-1)` is 64 bits and `byte'(-1)` is 8 — the
                // value-inferred `.max(32)` below would call all of them 32, which
                // shows up as a wrong `$bits`, a wrong `%h`, and a concatenation of
                // the wrong LENGTH. This is the third predicate that reads a folded
                // value (after `const_eval_in_scope` and `const_expr_signed`), and
                // all three have to widen together or the trio disagrees.
                if let ast::ExprKind::Cast { target, expr } = &p.value.kind {
                    if self.default_fold(p, default_binds).is_some() {
                        match target {
                            ast::CastTarget::Prim(pr) => {
                                if let Some((w, s, _)) = cast_prim_wsign(*pr) {
                                    return Some((w, s));
                                }
                            }
                            // `N'(e)`: N bits, signedness inherited from the operand.
                            // `RPS'(e)` is the same cast under the other spelling —
                            // `cast_size_bits` owns that rule for every consumer.
                            ast::CastTarget::Size(_) | ast::CastTarget::Named(_) => {
                                if let Some(n) = self.cast_size_bits(target) {
                                    if let Ok(w) = u32::try_from(n) {
                                        return Some((w, self.const_expr_signed(expr)));
                                    }
                                }
                            }
                            // The parser spells a cast to a vector typedef like this over a
                            // size cast: its type is inferred from the value too, and a size
                            // cast of the constant relies on that (`untyped-over-typedef-cast`).
                            ast::CastTarget::Signing { .. } => {}
                            // §3 ⑤ⓕ: same — not folded by `const_eval_cast`.
                            ast::CastTarget::SigningParam { .. } => {}
                        }
                    }
                }
                // Any other constant EXPRESSION initializer (`localparam E = 3 + 4;`)
                // is value-determined (§6.20.2): signedness from the expression
                // (§11.8.1), width from the folded value's minimal signed width.
                // Without this a positive such param was UNSIGNED — inconsistent
                // with the same value written as a bare literal.
                if declared_only {
                    return None; // VALUE-inferred — see the doc on this parameter
                }
                // The predicate's LAST caller, and the only lane it still decides —
                // scoped explicitly rather than left to the arms above to shadow it.
                // On `default_binds` the §4.5.460 operator arm answers first and the
                // four VALUE sites no longer consult the predicate at all; here, on the
                // OVERRIDDEN lane, nothing has answered yet and the tail below would
                // record `(32, unsigned)` from the DEFAULT's value. See
                // `param_init_kept_loud` for the measurement that keeps it.
                if !default_binds && self.param_init_kept_loud(p) {
                    return None;
                }
                if let Some(v) = self.default_fold(p, default_binds) {
                    // An override is not signed by an enum cast of the default, in the arm of
                    // `EN ? q_t'(5) : 1` that is not taken: `f(…)` of `int unsigned` is right.
                    let signed = self.const_expr_signed(&p.value)
                        && (default_binds || !value::enum_cast::region_holds_enum_cast(&p.value));
                    return Some((min_signed_bits(v).max(32), signed));
                }
            }
            None // `time` (64-bit) / unfoldable: keep the full i64
        }
    }

    /// The value of `p`'s default, for its type. Under an override a default that reads a cast
    /// to a keyword-based enum has none: the 32 bits inferred from it would cut an override
    /// whose type nothing states (`#(.P(fl(2)))` with a `longint` call over `l_t'(5)`), which
    /// keeps its whole value where the default does not fold.
    fn default_fold(&self, p: &ast::ParamDecl, default_binds: bool) -> Option<i64> {
        let fold = || self.const_eval_in_scope(&p.value);
        if default_binds {
            return fold();
        }
        self.walk_enum_casts(fold, Option::is_none).0
    }

    /// The param's `(lo, width, ascending)` **whenever that shape is known from a
    /// DECLARATION rather than inferred from the value** — recorded in `param_range`
    /// and read back by [`Self::param_sel_range`]. It answers three groups:
    ///
    /// 1. an explicit packed range (`[15:8]`, `[0:31]`, `[31:0]`);
    /// 2. no range but a TYPE- or LITERAL-determined width (`int`, `localparam
    ///    U = 300`, `byte'(-1)`, a constant-function call) → `(0, w, false)`;
    /// 3. nothing else — notably an untyped EXPRESSION initializer, whose recorded
    ///    width is a value inference (see [`Self::param_decl_width_opt`]).
    ///
    /// ⚠️ Group 2 and the descending zero-LSB half of group 1 SUBTRACT nothing at
    /// runtime, but they are no longer offset NO-OPS: since §4.5.459
    /// `norm_offset_for_range(raw, 0, w, false)` seals a narrow SIGNED index into
    /// the 32-bit domain the engine reads, because "nothing to subtract" was being
    /// read as "nothing to do" and `K[-2'sd1]` on a `[7:0]` param read bit 3 where
    /// iverilog reads `x`. Only a signed-and-narrow index moves; every other index
    /// is still returned verbatim, so the common shape stays byte-identical. What
    /// recording them buys is PROVENANCE: this map becomes the one
    /// place that answers "is this param's width a declared fact?", which is exactly
    /// the question the constant-domain select fold has to ask before it extracts
    /// bits. Group 3 declining is what keeps `localparam W = ~8'hCB; W[15:8]` from
    /// inventing a 263-bit net out of a value-inferred 32.
    ///
    /// ⚠️ The ASCENDING case was missing and `lo == 0` swallowed it: `[0:31]` has
    /// LSB 0 like `[31:0]` does, so an ascending param recorded nothing and every
    /// consumer read the RAW offset. `localparam logic [0:31] A = 32'h34; A[26]`
    /// answered 0 where both oracles answer 1 (ascending index 26 is internal bit
    /// `hi − 26` = 5). Direction, not LSB, is what `norm_offset_for_range` needs.
    ///
    /// Reads the SAME `p.dtype.range` as [`Self::param_decl_width`].
    /// `default_binds` tells [`Self::param_decl_range_opt`] whether this declaration's DEFAULT binds.
    ///
    /// ⚠️ The distinction is §6.20.2's, and it is the same one `param_decl_width_opt`
    /// draws: a width taken from a self-determined INITIALIZER (a concatenation of
    /// sized literals) is a declared fact only while that initializer is the value. An
    /// override replaces it, and then the width came from somewhere that no longer
    /// exists. Passing `false` unconditionally — which is what this did — was safe but
    /// blind: it also refused the un-overridden case, so `parameter M_ISSUE =
    /// {M_COUNT{32'd4}}` recorded no range and `M_ISSUE[n*32 +: 32]`, the way every AXI
    /// generator slices a per-port vector, had nothing to select out of.
    pub(crate) fn param_decl_range_opt(
        &self,
        p: &ast::ParamDecl,
        default_binds: bool,
    ) -> Option<DeclRange> {
        if matches!(p.ty, ast::ParamType::Real | ast::ParamType::Realtime) {
            return None;
        }
        let Some(r) = p.dtype.range.as_ref() else {
            // No declared range: the width is a fact only when a TYPE or a LITERAL
            // states it. `lo = 0`, descending — an offset no-op.
            let (w, _) = self.param_decl_width_opt(p, true, default_binds)?;
            return Some((0, w, false));
        };
        let f = self.range_facts(r).ok()?;
        // ⚠️⚠️ A NEGATIVE declared bound (`[3:-2]`, `[-2:3]`) used to DECLINE, because
        // `DeclRange`'s `lo` was a `u32` and the `min(l).max(0)` written before that
        // recorded a LIE: an ascending `[-2:3]` recorded `(0, 6, true)` and turned
        // `A[0]` / `A[3]` from the correct 0/0 into 1/1 against both oracles. The
        // decline was the right answer for a CLAMP; it is not the right answer for a
        // truthful record. §4.5.448 widened `lo` to `i64`, so the range below is the
        // declaration — and the keys that gain an entry are EXACTLY the ones with a
        // negative bound, every other key being unchanged.
        Some(f.decl_range())
    }

    /// If `base` is a bare param/localparam Ident with a recorded non-zero-LSB declared range,
    /// return `(lo, width, ascending)` — resolved by the SAME walk, `walk_scopes_key` (here as
    /// `walk_key_value_or_net`), as the param's value (`lookup_scoped`: `walk_key_value`) and
    /// meta (`param_meta`: `walk_key_meta`), so the offset range can never drift from the value
    /// lookup. Drives the offset-normalization param arms in `norm_offset_if_net` /
    /// `base_net_ascending` / `norm_offset_ascending`, mirroring a net's `norm_offset_for_net`.
    /// Strip parentheses from a select's base: `(pk::B)[15:8]` names the object
    /// `pk::B[15:8]` names. See [`Self::param_sel_range`] for why that matters.
    pub(crate) fn peel_parens(e: &ast::Expr) -> &ast::Expr {
        match &e.kind {
            ast::ExprKind::Paren { inner } => Self::peel_parens(inner),
            _ => e,
        }
    }

    pub(crate) fn param_sel_range(&self, base: &ast::Expr) -> Option<DeclRange> {
        // A parenthesised base names the same object. Both oracles REJECT the spelling
        // outright (vita keeps the value and says so — `W-PARSE-SELECT-BASE`), so there
        // is no oracle to move toward here; what there is, is vita's own answer to the
        // same select two characters away. Without the peel this slice made a
        // parenthesis change the value: `pk::B[15:8]` normalized to `34` while
        // `(pk::B)[15:8]` still read the raw `ab`, in one file.
        let base = Self::peel_parens(base);
        // `pkg::W` names a package CONSTANT, and its declaration is in the package's
        // own table. Answering here is what makes the three spellings of one select
        // — `pkg::W[m:l]`, the bare name after `import pkg::*`, and the bare name
        // after `import pkg::W` — normalize identically for a NARROW constant: the two
        // bare ones arrive as `Ident` and are answered by the walk below, because
        // `apply_import_consts` binds the range alongside the value.
        //
        // ⚠️ NARROW is the whole claim, and the review measured the boundary. A >64-bit
        // package parameter is bound by the import into `wide_param_bits`, which the
        // walk below does not look in, so `pkg::M[15:8]` normalizes and the
        // bare-imported `M[15:8]` still reads raw internal bits (silent→silent, no
        // ladder move — recorded in ROADMAP §2). Widening the walk is not a two-line
        // change: it would put a range on a key whose value lives in a SECOND map with
        // its own set of binders, and that is exactly the staleness `bind_param_value`
        // exists to make unrepresentable for `params`.
        if let ast::ExprKind::PkgScoped { pkg, name } = &base.kind {
            return self
                .nr
                .pkg_get(&self.pkg_const_range, &pkg.name, &name.name)
                .copied();
        }
        let ast::ExprKind::Ident(path) = &base.kind else {
            return None;
        };
        if path.segments.len() != 1 {
            return None;
        }
        let seg = &path.segments[0].name;
        // A frame-local (inline-function input formal / local, or task output formal)
        // SHADOWS the param — the VALUE resolves to it FIRST, so the offset must not
        // use the param range. Decline when either substitution stack binds the name.
        if self.subst_lookup(seg).is_some() || self.out_subst_lookup(seg).is_some() {
            return None;
        }
        // A package's own constant in its routine: its range is not looked up here, so a select of it is
        // numbered from 0. In the second elaboration (`respell.rs`) the first one stands then.
        if self.respell.respelled()
            && self
                .pkg_body_const_range(seg)
                .is_some_and(|r| r.0 != 0 || r.2)
        {
            self.respell.not_sure();
        }
        // Re-derive the SAME innermost binding key the VALUE resolves to — a shadowing
        // inner net/local (`symbols`) or generate/zero-LSB param (`params`) must WIN —
        // then use the declared range ONLY if that exact key is a recorded non-zero-LSB
        // param. An independent walk over `param_range` alone would silently skip a shadow
        // (`param_range` is a SUBSET of `params`, populated only for non-zero-LSB params
        // at a couple of decl sites) and drift outward to an OUTER param, normalizing
        // the offset against the wrong LSB while the value came from the inner binding.
        let key = self.walk_key_value_or_net(&crate::lexscope::Use::of(&path.segments[0]))?;
        self.param_range.get_found(&key).copied()
    }

    /// Coerce a folded parameter value to its declared width, with that width
    /// ALREADY decided by the caller.
    ///
    /// The caller is the only one who knows whether an override bound, and that
    /// changes the width (see [`Self::param_decl_width_unoverridden`]). Recomputing it
    /// here threw that away: a concatenation default whose width the caller had just
    /// resolved to 64 was re-derived as the value-inferred 35 and the value coerced to
    /// it, which put `axi_crossbar`'s per-port vectors back to loud.
    pub(crate) fn coerce_param_value_with(&mut self, v: i64, meta: Option<(u32, bool)>) -> i64 {
        match meta {
            Some((w, signed)) => coerce_i64_to_width(v, w, signed),
            None => v,
        }
    }

    /// ROADMAP §2 row 14: a DECLARED target of 64 bits or less whose initializer names
    /// another constant folds in the wide walk at its declared width, AHEAD of the i64
    /// walk.
    ///
    /// The i64 walk (`const_eval_in_scope`) is width-unlimited: it holds a narrow
    /// SIGNED leaf as an i64 that is already sign-extended, so an unsigned region
    /// (§11.8.2) never zero-extends it — `localparam logic signed [7:0] NM = -8'sd2;
    /// localparam logic [63:0] X = NM ^ 64'h0;` was `ff…fe` where both oracles give
    /// `0…0fe` — and it never wraps at the region's width, so `/`, `%` and `>>>` read
    /// bits the declared operands do not have (`(P + 8'd100) % 8'd7` with P = 200 was 6
    /// against 2). `fold_bits_at` decides the region's width and sign over the whole
    /// tree (§11.6.1, §11.8.2) and is the walk a constant function's local already folds
    /// through, so a function-local twin always printed the oracles' answer.
    ///
    /// The gate is the fold's own: every NAME leaf resolves through
    /// `param_leaf_bits` → `narrow_param_bits` / `pkg_const_narrow_bits`, which answer
    /// only a DECLARED width that `param_meta` agrees with (an inferred width, a
    /// non-zero LSB, an ascending range, a frame local and a shadowing net decline), and
    /// the innermost binding of the name decides (`walk_scopes_key`), so an inner
    /// declaration without a recorded range declines rather than let an outer one
    /// answer. `param_i64_at_declared` declines above 64 bits and an unknown bit. A
    /// decline falls through to the i64 walk, which is where every such tree was.
    /// Every binder takes it — module header and body, generate scope, package,
    /// interface — so the four lanes that read one declaration stay one answer
    /// (`package_lane_matches_module_lane.rs`).
    pub(crate) fn param_init_at_declared_width(&self, p: &ast::ParamDecl) -> Option<i64> {
        let dm = self.param_decl_width_declared(p)?;
        // The two shapes the i64 walk cannot size: a NAME leaf (its declared width and
        // sign are not in the i64), and an operand wider than 64 bits (the width-aware
        // assignment walk `eval_param_init` opts into clamps its context at 64, so
        // `8'hFF - (-1'sb1) + 65'd0` read the 1-bit `-1` sign-extended: `fe` where both
        // oracles give `00`). Every other initializer keeps its route.
        let names = crate::param_query::ast_any(&p.value, &|x| {
            matches!(
                x.kind,
                ast::ExprKind::Ident(_) | ast::ExprKind::PkgScoped { .. }
            )
        });
        if !names && self.const_ctx_within_i64(&p.value) {
            return None;
        }
        self.param_i64_at_declared(&p.value, Some(dm))
    }

    /// Evaluate a parameter/localparam INITIALIZER to its i64 value, sizing an
    /// unsized fill literal (`'0`/`'1`/`'x`/`'z`) to the DECLARED width (IEEE
    /// §5.7.1 / §11.6 — the fill is context-determined, here by the param type).
    /// Without a fill, this is exactly `const_eval_in_scope`. `'1` into a 64-bit
    /// param therefore yields all-64-ones, not the 32-bit `0xFFFFFFFF`.
    pub(crate) fn eval_param_init(&self, e: &ast::Expr, meta: Option<(u32, bool)>) -> Option<i64> {
        self.param_init_x(e, meta).ok().flatten()
    }

    /// [`Self::eval_param_init`]'s body. `Err(why)` is a REFUSAL (§5.2 Q-XFALLBACK): the
    /// width-aware walk proved an `x` inside the declared width that the width-unlimited
    /// fallback would have bound as a value — see `binder_x_refusal` for the rule. The
    /// binder chain then declines (E3009, `param_value_unfoldable`'s x arm).
    pub(crate) fn param_init_x(
        &self,
        e: &ast::Expr,
        meta: Option<(u32, bool)>,
    ) -> Result<Option<i64>, crate::XWhy> {
        // An enum cast the walks read is folded at the declared width, or not at all.
        let walk = || self.param_init_walk(e, meta);
        match self.walk_enum_casts(walk, |r| matches!(r, Ok(None))) {
            (_, true) => Ok(meta.and_then(|m| self.enum_init_i64(e, m))),
            (r, _) => r,
        }
    }

    fn param_init_walk(
        &self,
        e: &ast::Expr,
        meta: Option<(u32, bool)>,
    ) -> Result<Option<i64>, crate::XWhy> {
        if let (Some((w, _)), Some((kind, raw))) = (meta, expr_as_fill(e)) {
            return Ok(fill_to_i64(kind, raw, w));
        }
        // A fill INSIDE the initializer (`'1 ^ 1'b0`, `'0 - 1'b1`, `('1 > 8'd200)`) is
        // sized by the region it sits in (§5.7.1, §11.6.1), and the region of a sized
        // parameter is its declared width. The unlimited lane below reads a fill at a
        // hard 32 bits, so `localparam logic [39:0] X = '1 ^ 1'b0;` was `00ffffffff`
        // where both oracles give `ffffffffff` (ROADMAP §2 🆕 E). The width-aware
        // assignment walk is the evaluator for that shape — the one a constant
        // function's assignment already uses — and the lane below keeps every
        // fill-free initializer byte-identical. A declined walk (x/z fill, a shape it
        // has no arm for) falls through to the answer the lane always gave.
        // ⚠️ STILL NOT for every sized initializer. §4.5.423's review (A B-1) named two
        // blockers for widening this gate, and they were RE-MEASURED at HEAD rather
        // than inherited ([[revert-reason-is-a-measurement]]):
        //   (a) the walk vouching a module-scope `logic [7:0] NM` for a generate-scope
        //       `localparam time NM` is DEAD — both lanes and both oracles now answer
        //       `12c` for `NM | 64'h0`, so later scope-key work closed it;
        //   (b) the `logic signed [64:0]` leaf is LIVE — `N65 >>> 1` is
        //       `ffff_ffff_ffff_ffce` at HEAD and in iverilog and `7fff…ce` through
        //       this walk, because `eval_const_assign` CLAMPS `ctx` to 64 and the sign
        //       bit lives at bit 64.
        // So the gate opens by an OPT-IN admission that answers (b) — see
        // `param_init_width_aware_ok` — instead of by trusting the evaluator. The fill
        // arm takes the same `const_ctx_within_i64` fence, because (b) reaches it too:
        // `(N65 >>> 1) | '0` is the same silent-wrong at HEAD, through the fill door.
        // Row 14's declared-vs-inferred provenance wall is untouched: a NAME still
        // declines, so nothing reads a width off `param_meta`.
        // §5.2 Q-XFALLBACK: the walk's x evidence, kept for the refusal test below.
        let mut ev = (crate::CFold::No, 0);
        if let Some((w, s)) = meta {
            if w <= 64
                && (crate::param_query::ast_contains_fill(e) || self.param_init_width_aware_ok(e))
                && self.const_ctx_within_i64(e)
            {
                match self.fold_assign(e, &ConstFrame::new(), 0, Some((w, s))) {
                    crate::CFold::Val(v) => return Ok(Some(v)),
                    f => ev = (f, w),
                }
            }
        }
        let u = self.const_eval_in_scope(e);
        match self.binder_x_refusal(e, ev.0, ev.1, u) {
            Some(why) => Err(why),
            None => Ok(u),
        }
    }

    /// The declared default of a parameter whose DECLARED TYPE is integral but whose
    /// initializer mentions a real (`localparam int M = R*2.0;` — both oracles 6).
    ///
    /// A declaration IS a context boundary: §6.24.1 converts the value to the
    /// declared type, so the initializer folds whole in the real domain and only the
    /// rounded result becomes the parameter's value. Reached only after
    /// `param_real_value` has declined, which is what keeps a genuinely real
    /// parameter in the real domain.
    ///
    /// ⚠️ The gate is the declaration AND the result's domain, not `meta`. An UNTYPED
    /// parameter takes its type from its value (§6.20.2), so `localparam M = R*2.0;` is
    /// a REAL parameter and rounding it here is a silent-wrong of the exact family
    /// §4.5.232 withdrew over. `meta` was the gate once, on the claim that it is None
    /// for that shape; it is not — the value-inferred width answers `Some((32, _))` for
    /// `R0 * 2` — and a header `parameter X = R0 * 2` over `real R0 = 2.5` bound 5 with
    /// `X/2` = 2 where both oracles keep the real 5.0 and 2.5. So an untyped
    /// declaration whose RESULT is real declines here and stays loud (ROADMAP §2 owns
    /// binding it real). One whose result is integral — a comparison of reals, a
    /// ternary choosing integers, `$rtoi` — is an integral parameter, and the real fold
    /// computes it exactly (`localparam X = R > 1.0;` is 1 in both oracles).
    pub(crate) fn param_value_via_real(
        &self,
        p: &ast::ParamDecl,
        meta: Option<(u32, bool)>,
    ) -> Option<i64> {
        if Self::param_is_untyped(p) && self.rhs_has_real_domain(&p.value) {
            return None;
        }
        meta?;
        self.const_int_via_real(&p.value)
    }

    /// The module's OVERRIDABLE parameter list — IEEE 1364-2005 §12.2 / IEEE
    /// 1800-2017 §23.2.2.1.
    ///
    /// A module written with an ANSI header (`module m #(parameter W = 8);`) has an
    /// explicit parameter port list, and that list is the whole of it: a `parameter`
    /// declared in the BODY of such a module is not overridable (iverilog agrees —
    /// "Parameter cannot be overridden in the scope it has been declared in"), so
    /// the header list is returned verbatim.
    ///
    /// A module written without one (`module m; parameter W = 8;`, the Verilog-2005
    /// spelling) has an IMPLICIT parameter port list instead: its top-level body
    /// parameter declarations, in declaration order. A `parameter` declared inside a
    /// `generate` block is in a different scope and is not overridable (iverilog:
    /// "parameter `GP` not found") — only `module.body` top level is walked, so
    /// those are never reached.
    ///
    /// `localparam`s are IN this list, so naming one is the precise "cannot override
    /// localparam" and not a misleading "unknown parameter" (iverilog reports the
    /// same). They are not POSITIONAL slots though — see `positional_param_ports`.
    ///
    /// Every override channel resolves names through THIS one list: `#()` named and
    /// positional (`bind_params`), `defparam` (merged into `bind_params` as named
    /// overrides), and `-G` (`cli_overrides_for`). A second spelling would let the
    /// channels disagree about what a module's parameters are. (`defparam` does not
    /// reach an INTERFACE instance at all — it warns and keeps the default, in PRE and
    /// POST alike; that is a separate gap, recorded in ROADMAP §3, not a disagreement
    /// about this list.)
    pub(crate) fn param_ports(module: &ast::ModuleDecl) -> Vec<&ast::ParamDecl> {
        if !module.params.is_empty() {
            return module.params.iter().collect();
        }
        module
            .body
            .iter()
            .filter_map(|it| match it {
                ast::ModuleItem::Param(p) => Some(p),
                _ => None,
            })
            .collect()
    }

    /// The subset of `param_ports` that a POSITIONAL `#(v1, v2)` override binds to,
    /// in order. A `localparam` is not overridable, so it does not occupy a slot —
    /// `parameter A; localparam L; parameter B;` + `#(10, 30)` binds A=10 and B=30
    /// (oracle: iverilog, for the body list AND for an SV header list that mixes the
    /// two). Counting it made the second value land on the localparam and the design
    /// went loud.
    pub(crate) fn positional_param_ports(module: &ast::ModuleDecl) -> Vec<&ast::ParamDecl> {
        Self::param_ports(module)
            .into_iter()
            .filter(|p| matches!(p.kind, ast::ParamKind::Parameter))
            .collect()
    }

    /// The loud refusal for a parameter whose DECLARED value did not fold into the i64
    /// parameter domain. One spelling for the three folds that reach it — the shared
    /// binder here, `instance.rs`'s module-body copy, and `generate.rs`'s — because the
    /// reason is a property of the domain, not of which copy happened to run.
    ///
    /// An `'x`/`'z` fill gets its own sentence: it IS a foldable constant (iverilog
    /// folds `parameter [7:0] A = 'x;` to `xx`), so calling it unfoldable sends the
    /// reader hunting a syntax problem that is not there. What it lacks is a
    /// REPRESENTATION. A declaration wider than 64 bits takes the `wide_param_bits`
    /// route instead and does carry the x's — which is why the narrow case is the only
    /// one that has to say this.
    /// The loud line for a parameter whose value the constant domain cannot produce.
    ///
    /// ⭐ Two things about it were wrong at once, and they are the same defect seen
    /// from two sides: it named the DECLARED thing and not the REJECTED one. The
    /// caret came from `cur_span`, which during module elaboration is the module
    /// header — so N rejections in one module printed the same `file:line:col`, at a
    /// line with no parameter on it. And the text stopped at "not a foldable constant
    /// expression", so three declarations rejected for three unrelated reasons were
    /// indistinguishable. Both are fixed here: the caret goes on the INITIALIZER, and
    /// [`Self::unfoldable_reason`] names the innermost sub-expression that failed.
    ///
    /// §5.2 Q-XFALLBACK: `meta` is the binder's declared `(width, signed)`, so a value the
    /// binder REFUSED as `x` says so — before the specific reasons (see the arm), which a
    /// literal `1 / 0` the value evaluates still reaches ("divides by zero").
    pub(crate) fn param_value_unfoldable(
        &mut self,
        what: &str,
        name: &str,
        value: &ast::Expr,
        meta: Option<(u32, bool)>,
    ) {
        let unknown_fill = const_eval::fill_literal_ast(value)
            .map(|(raw, kind)| (raw.to_string(), kind))
            .filter(|(raw, kind)| literal::fill_is_unknown(raw, *kind));
        let msg = match unknown_fill {
            Some((raw, _)) => format!(
                "{what} `{name}` is declared `{raw}`, which this parameter model cannot \
                 hold — a parameter value has no x/z plane"
            ),
            // ⚠️ The x arm FIRST: `param_x_reason` answers only when the width-unlimited walk
            // FOLDED the value (the binder refused what it would have bound), and that walk
            // evaluates only the taken arm of a `?:` — so any node `unfoldable_reason` (which
            // walks EVERY arm) could name is in an untaken arm, and naming it named an
            // operation the value never evaluates (lens C-W2 / F3: `1'b1 ? (X % 0) : (1 / 0)`
            // said "the `/` operation divides by zero"). A literal `1 / 0` the value DOES
            // evaluate leaves the unlimited walk unfolded, so it keeps the specific reason.
            None => match self.param_x_reason(value, meta) {
                Some(r) => {
                    format!("{what} `{name}` value is `x`: {r}, and a parameter has no x/z plane")
                }
                None => match self.unfoldable_reason(value) {
                    Some(why) => format!("{what} `{name}` value is not a constant: {why}"),
                    None => format!("{what} `{name}` value is not a foldable constant expression"),
                },
            },
        };
        self.error_at(MsgCode::ElabUnsupported, value.span, &msg);
    }

    /// Turn `-G NAME=VALUE` into overrides for one top module.
    ///
    /// A value is a decimal integer (`-G W=8`, `-G N=-1`), a Verilog sized literal
    /// (`-G K=8'hFF`), or a quoted string (`-G MODE="lut"`). Anything else is loud —
    /// a CLI override that silently did not apply would be the same failure mode as
    /// the dropped `#(.W(sig))` this slice made loud.
    pub(crate) fn cli_overrides_for(
        &mut self,
        module: &ast::ModuleDecl,
        used: &mut std::collections::BTreeSet<String>,
    ) -> Vec<ResolvedOverride> {
        let mut out = Vec::new();
        let ports = Self::param_ports(module);
        for (name, raw) in self.top_param_overrides.clone() {
            let Some(p) = ports.iter().find(|p| p.name.name == name) else {
                continue; // another root may declare it; reported once by the caller
            };
            used.insert(name.clone());
            if !matches!(p.kind, ast::ParamKind::Parameter) {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!("`-G {name}=…` targets a localparam, which cannot be overridden"),
                );
                continue;
            }
            let t = raw.trim();
            // EVERY fill literal goes to the `fill` channel — the same one `#(.K('1))`
            // uses — because a fill has no width of its own and takes the target's.
            // `parse_int_literal` below would size it here instead, and it gets both
            // halves wrong: it drops the unknown mask, so `-G K='x` ran the child with
            // `K=0` (`'z`: all-ones) at exit 0; and it sizes `'1` to 32 bits, so
            // `-G K='1` installed `0000_0000_ffff_ffff` in a 64-bit parameter while
            // `#(.K('1))` on the same declaration installed all ones. `bind_one_param`
            // is the only place the target's DECLARED width is known — it re-folds
            // `'0`/`'1` there and refuses `'x`/`'z` outright.
            if literal::is_fill_literal(t, ast::IntLitKind::UnsizedBased) {
                let kind = ast::IntLitKind::UnsizedBased;
                // `value` carries the SAME self-determined 32-bit fold that
                // `const_eval_in_scope` gives the `#(.K('1))` spelling, so the two
                // channels present one shape to `bind_one_param` and take the same
                // arms. It is a fallback, not the answer — `fill` above wins wherever
                // a declared width exists. Sending `None` here instead (as the first
                // cut did) emptied `by_name`, and EVERY guard that decides a fill
                // cannot apply reads `by_name`: `-G S='1` on a `parameter string`,
                // `-G R='1` on a `real`, and `-G T='1` on a width-less `time` all
                // became silent no-ops at exit 0 — output byte-identical to passing
                // no flag at all, where PRE was loud about the string.
                // An UNKNOWN fill deliberately keeps `value: None`: there is no i64 it
                // could fall back to, and the refusal in `bind_one_param` owns it.
                let value = (!literal::fill_is_unknown(t, kind)).then(|| fill_to_i64(kind, t, 32));
                out.push(ResolvedOverride {
                    name: Some(name),
                    formal: None,
                    value: value.flatten(),
                    is_named: true,
                    fill: Some((kind, t.to_string())),
                    had_value: true,
                    // A `-G` fill override carries no text at all, so the flag is
                    // never read — `false` is the honest value.
                    str: None,
                    // A fill has no width of its own — it takes the target's, which is
                    // exactly what the `fill` channel above exists to do.
                    bits: None,
                    // A fill is unsigned and is re-folded at the target width, so the
                    // extension channel never reads this.
                    signed: Some(false),
                    // `-G` carries TEXT, not an expression: a fill, a decimal, a sized
                    // literal or a quoted string, all of which state their own type. An
                    // operator tree cannot be spelled here at all (`-G P=~8'h5A` is
                    // E3002, measured), so there is nothing for Table 11-21 to size.
                    self_meta: None,
                    self_val: None,
                    array: None,
                    elem_select: false,
                    enum_cast: false,
                    typed: None,
                    real: None,
                });
                continue;
            }
            // The SIZED-literal form is parsed once and kept whole: `wide` carries the
            // value at its declared width, which is what a >64-bit `-G` needs and what
            // §6.20.2 wants even when the value fits.
            let sized = crate::literal::parse_int_literal(t, ast::IntLitKind::Sized);
            // A bare decimal is signed; a sized literal states its own signedness.
            let sized_signed = sized.as_ref().map(|c| c.signed).unwrap_or(true);
            let mut wide: Option<ir::ConstVal> = None;
            let (value, text) = if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
                (None, Some(t[1..t.len() - 1].to_string()))
            } else if let Ok(v) = t.parse::<i64>() {
                (Some(v), None)
            } else if let Some(c) = sized {
                wide = Some(c.clone());
                // The i64 channel still takes it when it fits, so every override that
                // applied before applies by the same route.
                let fits = !c.bits.val.iter().skip(1).any(|&w| w != 0);
                (
                    fits.then(|| c.bits.val.first().copied().unwrap_or(0) as i64),
                    None,
                )
            } else {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!(
                        "`-G {name}={raw}`: the value must be a decimal integer, a sized \
                         literal like 8'hFF, or a quoted string"
                    ),
                );
                continue;
            };
            // A bare DECIMAL states its type too (§5.7.1): a signed integer of 32 bits,
            // which is what an UNTYPED target takes (§6.20.2). No channel carried it,
            // so the target bound at its DEFAULT's type — `-G U=100` onto `parameter U
            // = 4'd3` was 4 bits `4` where both oracles bind 32 bits `100`, and onto
            // `parameter R = 2.5` stayed real. It rides the operator channel, whose
            // meta and value `bind_one_param` reads as one answer on the untyped lane
            // only. Past the 32-bit signed range the oracles split (iverilog widens the
            // decimal, verilator truncates it to 32 bits), so such a decimal states
            // nothing and keeps the route it had (ROADMAP §2 Oracle splits).
            let decimal_i32 = (text.is_none() && wide.is_none())
                .then_some(value)
                .flatten()
                .filter(|&v| i32::try_from(v).is_ok());
            let typed = match (&wide, decimal_i32) {
                (Some(c), _) => Some((c.bits.clone(), c.width, c.signed)),
                (None, v) => v.map(|v| (const_wide::i64_bits(v, 32, true), 32, true)),
            };
            let typed = typed.and_then(value::enum_cast::TypedGiven::literal);
            out.push(ResolvedOverride {
                name: Some(name),
                formal: None,
                value,
                is_named: true,
                fill: None,
                had_value: true,
                // `-G NAME="text"` is a literal by construction — the CLI parses the
                // quotes itself, there is no expression to fold.
                str: text,
                bits: wide,
                // A bare decimal on the command line is a SIGNED integer; a sized
                // literal carries its own `s`, which `wide` above already holds.
                signed: Some(sized_signed),
                // As above: the `-G` grammar has no operator form to size — only the
                // decimal's own type rides here.
                self_meta: decimal_i32.map(|_| (32, true)),
                self_val: decimal_i32,
                array: None,
                elem_select: false,
                enum_cast: false,
                typed,
                // `-G` has no real form: a decimal, a sized literal or a string.
                real: None,
            });
        }
        out
    }

    /// An override's value RESIZED to the parameter's declared width, in the wide bit
    /// domain — the one place that can carry a value the 64-bit integer lane cannot.
    ///
    /// Channels in precedence order, which is `chosen_val`'s own order minus the
    /// declared default (this runs only when an override is in flight):
    ///  1. `bits` — the override folded at its own width WITH its signedness.
    ///  2. `fill` — `'1`/`'0` re-folded at the target width (`fill_to_i64` cannot
    ///     represent 128 ones, so the i64 lane answered `…ffffffffffffffff`).
    ///  3. the i64, extended with the EXPRESSION's signedness. `None` signedness (a
    ///     `defparam`) declines, keeping that channel on the route it took before.
    ///
    /// A parameter with no declared width keeps the override's own range (§6.20.2).
    fn override_at_declared_width(
        &self,
        decl: Option<(u32, bool)>,
        ovr_bits: Option<&ir::ConstVal>,
        ovr_fill: Option<&(ast::IntLitKind, String)>,
        chosen_val: Option<i64>,
        ovr_signed: Option<bool>,
    ) -> Option<ir::ConstVal> {
        let (bits, from_w, from_sg) = if let Some(c) = ovr_bits {
            (c.bits.clone(), c.width, c.signed)
        } else if let Some((k, raw)) = ovr_fill {
            let w = decl.map(|(w, _)| w)?;
            if literal::fill_is_unknown(raw, *k) {
                return None;
            }
            let cv = literal::fill_literal_const(raw, *k, w)?;
            (cv.bits, w, false)
        } else {
            let v = chosen_val?;
            (bp_from_limbs(vec![v as u64], 64), 64, ovr_signed?)
        };
        let (w, sg) = decl.unwrap_or((from_w, from_sg));
        Some(ir::ConstVal {
            width: w,
            signed: sg,
            repr: ir::ConstRepr::Numeric,
            bits: resize_bits(&bits, from_w, w, from_sg),
        })
    }

    /// Resolve `#()` / `defparam` / `-G` overrides against a module's parameter port
    /// list (`param_ports`) — the name/position half of `bind_params`, split out so
    /// the module-BODY parameter loop in `instance.rs` binds an overridden body
    /// parameter through the SAME resolution and the same `bind_one_param` below.
    /// A second spelling there would let `#(.W(8))` and `module m; parameter W;`
    /// disagree about which override applies.
    pub(crate) fn resolve_param_overrides(
        &mut self,
        module: &ast::ModuleDecl,
        overrides: &[ResolvedOverride],
    ) -> ParamOverrides {
        // Build name→value from the resolved overrides. Positional binds to the
        // i-th overridable declaration. A fill-literal override (`#(.P('1))`) is
        // carried as `(kind, raw)` and re-folded at the CHILD param's declared width.
        let mut o = ParamOverrides::default();
        let mut pos_i = 0usize;
        // §3 ⑤ⓕ: one report per type parameter, not one per missing `T$d…` half —
        // and none at all for a type parameter that is not overridable HERE, whose
        // `T$w` is equally unknown and whose two reports have already said so.
        let mut dim_arity_reported: std::collections::BTreeSet<String> =
            std::collections::BTreeSet::new();
        // IEEE 1364-2005 §12.2: the overridable list is the ANSI header when there is
        // one, and the top-level body parameter declarations when there is not (see
        // `param_ports`). Positional binding skips localparams (`positional_param_ports`).
        let ports = Self::param_ports(module);
        let pos_ports = Self::positional_param_ports(module);
        for ov in overrides {
            if ov.is_named {
                let Some(n) = ov.name.as_deref() else {
                    continue;
                };
                // Fix 2 (mirror): a named override naming no real param is an error.
                // Q-NAMERES S3: a `#(.P(v))` asks the record which entry it names and reads
                // this list at that entry's spelling ; an override with no occurrence (a
                // `defparam`, a `-G`) keeps the text.
                let found = match ov.formal {
                    Some(id) if self.nr.is_formal(id) => self
                        .nr
                        .formal(id, &ports)
                        .and_then(|d| ports.iter().find(|p| p.name.name == d.name.name)),
                    _ => ports.iter().find(|p| p.name.name == n),
                };
                match found {
                    Some(p) => {
                        o.clear_target(&p.name.name, ov.had_value);
                        if let Some(v) = ov.value {
                            o.by_name.insert(p.name.name.clone(), Some(v));
                        } else if ov.fill.is_none() && ov.had_value {
                            // r19: the override was WRITTEN but did not fold (a real
                            // expression, a signal, …). `by_name` only holds folded
                            // values, so record the attempt — a REAL-typed target must
                            // reject rather than silently run with its declared default.
                            o.unfoldable.insert(p.name.name.clone());
                        }
                        if let Some(f) = &ov.fill {
                            o.fill.insert(p.name.name.clone(), f.clone());
                        }
                        if let Some(b) = &ov.bits {
                            o.bits.insert(p.name.name.clone(), b.clone());
                        }
                        if let Some(sg) = ov.signed {
                            o.signed.insert(p.name.name.clone(), sg);
                        }
                        if let Some(m) = ov.self_meta {
                            o.self_meta.insert(p.name.name.clone(), m);
                        }
                        if let Some(v) = ov.self_val {
                            o.self_val.insert(p.name.name.clone(), v);
                        }
                        if let Some(t) = Self::override_text_for(ov) {
                            o.text.insert(p.name.name.clone(), t);
                        }
                        if let Some(a) = &ov.array {
                            o.arrays.insert(p.name.name.clone(), a.clone());
                        }
                        if ov.elem_select {
                            o.elem_select.insert(p.name.name.clone());
                        }
                        if ov.enum_cast {
                            o.enum_cast.insert(p.name.name.clone());
                        }
                        if let Some(t) = &ov.typed {
                            o.typed.insert(p.name.name.clone(), t.clone());
                        }
                        if let Some(r) = ov.real {
                            o.real.insert(p.name.name.clone(), r);
                        }
                        // `.W()` with no value ⇒ keep default (no insert).
                    }
                    None => {
                        // §3 ⑤ⓕ: `T$d<i>a/b` (unpacked) and `T$p<i>a/b` (packed) are
                        // the extents a type parameter's dims ride. Missing means the
                        // module's `T` has FEWER dims than the override does — an arity the
                        // declarators, stamped once at parse, cannot follow. Name
                        // `T`, not the synthesized carrier, and say which half is
                        // wrong; the reverse mismatch is the shape guard's `$fatal`.
                        if let Some(t) = n.strip_suffix("$w") {
                            // The carrier itself is missing ⇒ `T` is not overridable
                            // in this position (a BODY `parameter type` under a
                            // module that has a header, §12.2). Say nothing more
                            // about its dims; this report is the whole story.
                            dim_arity_reported.insert(t.to_string());
                        }
                        // §3.a ⑤: `T$p<i>a/b` is the PACKED twin of the same story —
                        // the override has MORE packed dimensions than the default.
                        // One report per `T` whichever half is missing (the set is
                        // shared): the two halves are one arity failure, not two.
                        let dim_half = n
                            .split_once("$d")
                            .map(|(t, _)| (t, "unpacked"))
                            .or_else(|| n.split_once("$p").map(|(t, _)| (t, "packed")));
                        match dim_half {
                            Some((t, half)) if !t.is_empty() => {
                                if dim_arity_reported.insert(t.to_string()) {
                                    self.error(
                                        MsgCode::ElabPortMismatch,
                                        &format!(
                                            "type parameter `{t}`: the override has more {half} dimensions than the default, which the module's declarations of `{t}` cannot follow (an override must keep the default type's dimension COUNT; its extents and element width may differ — v1)"
                                        ),
                                    );
                                }
                            }
                            _ => self.error(
                                MsgCode::ElabPortMismatch,
                                &format!("override of unknown parameter `{n}`"),
                            ),
                        }
                    }
                }
            } else {
                match pos_ports.get(pos_i) {
                    Some(p) => {
                        o.clear_target(&p.name.name, ov.had_value);
                        o.by_name.insert(p.name.name.clone(), ov.value);
                        if let Some(f) = &ov.fill {
                            o.fill.insert(p.name.name.clone(), f.clone());
                        }
                        if let Some(b) = &ov.bits {
                            o.bits.insert(p.name.name.clone(), b.clone());
                        }
                        if let Some(sg) = ov.signed {
                            o.signed.insert(p.name.name.clone(), sg);
                        }
                        if let Some(m) = ov.self_meta {
                            o.self_meta.insert(p.name.name.clone(), m);
                        }
                        if let Some(v) = ov.self_val {
                            o.self_val.insert(p.name.name.clone(), v);
                        }
                        if let Some(t) = Self::override_text_for(ov) {
                            o.text.insert(p.name.name.clone(), t);
                        }
                        if let Some(a) = &ov.array {
                            o.arrays.insert(p.name.name.clone(), a.clone());
                        }
                        if ov.elem_select {
                            o.elem_select.insert(p.name.name.clone());
                        }
                        if ov.enum_cast {
                            o.enum_cast.insert(p.name.name.clone());
                        }
                        if let Some(t) = &ov.typed {
                            o.typed.insert(p.name.name.clone(), t.clone());
                        }
                        if let Some(r) = ov.real {
                            o.real.insert(p.name.name.clone(), r);
                        }
                        if ov.value.is_none()
                            && ov.fill.is_none()
                            && ov.str.is_none()
                            && ov.had_value
                        {
                            o.unfoldable.insert(p.name.name.clone());
                        }
                    }
                    None => {
                        self.error(
                            MsgCode::ElabPortMismatch,
                            "more positional parameter overrides than module parameters",
                        );
                    }
                }
                pos_i += 1;
            }
        }
        o
    }

    pub(crate) fn bind_params(
        &mut self,
        module: &ast::ModuleDecl,
        overrides: &[ResolvedOverride],
    ) -> (Vec<(NewKey, Option<i64>)>, ParamOverrides) {
        // §2 🆕 L ⓢ: the duplicate-declaration refusal for this scope is NOT here
        // any more. It ran per INSTANCE, which made it blind to exactly the scopes
        // the P25(a) census found — a module named only under `generate if (0)`,
        // and a module or interface that is never instantiated, neither of which
        // is ever elaborated. It now runs once per DEFINITION from
        // `driver.rs::run`, beside `check_decl_name_collisions`; see `param_dup.rs`.
        let ovr = self.resolve_param_overrides(module, overrides);
        let mut saved = Vec::new();
        for p in &module.params {
            if Self::array_param_twin(module, p).is_some() {
                self.bind_array_param(p, &ovr);
            } else {
                self.bind_one_param(p, &ovr, &mut saved);
            }
        }
        // A module with no ANSI header binds its body parameters in `instance.rs`
        // (decl order, after imports and net prescan) and an interface binds its own
        // in `iface_inst.rs`, so an override that targets one is applied THERE —
        // through `bind_one_param`, with this same set.
        (saved, ovr)
    }

    /// §3 ⑤ ⓒ: is header parameter `p` the scalar TWIN of a header ARRAY parameter?
    /// The parser emits the pair together (`parse_module_like`): the desugared const
    /// array decl at the front of the body and a `ParamDecl` of the same name AND the
    /// same `span` in `params`. A user-written collision (`#(parameter X = 1)` + body
    /// `localparam int X[2]`) has two spans, so it is never taken for a twin.
    pub(crate) fn array_param_twin<'m>(
        module: &'m ast::ModuleDecl,
        p: &ast::ParamDecl,
    ) -> Option<&'m ast::NetVarDecl> {
        module.body.iter().find_map(|it| match it {
            ast::ModuleItem::NetVar(d)
                if d.const_param
                    && d.span == p.span
                    && d.names.len() == 1
                    && d.names[0].name.name == p.name.name =>
            {
                Some(d)
            }
            _ => None,
        })
    }

    /// §3 ⑤ ⓒ: bind a header ARRAY parameter (through its twin `p`). The array net
    /// itself is declared and initialised by the body decl (A2a path); this only
    /// decides which VALUES it gets: an override that folded as a whole array
    /// (`ParamOverrides::arrays`) is recorded under the fq name for the decl's two
    /// init consumers (`const_array_elem_vals` and `collect_var_init_drivers`), and
    /// any other override aimed at it is loud — never "default kept" (the child
    /// would run with the wrong reset table at exit 0). A `-G` / `defparam` value is
    /// scalar by construction and lands on that error.
    pub(crate) fn bind_array_param(&mut self, p: &ast::ParamDecl, ovr: &ParamOverrides) {
        let name = p.name.name.as_str();
        if !matches!(p.kind, ast::ParamKind::Parameter) {
            if ovr.targets(name) {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!("cannot override localparam `{name}`"),
                );
            }
            return;
        }
        if let Some(vals) = ovr.arrays.get(name) {
            let key = self.mint_key(&Decl::of(&p.name));
            self.array_param_overrides.insert_new(key, vals.clone());
        } else if ovr.targets(name) {
            self.error(
                MsgCode::ElabPortMismatch,
                &format!(
                    "the override of array parameter `{name}` is not a constant array \
                     (an assignment pattern of constants, or a constant array parameter \
                     of the parent / a package, is required)"
                ),
            );
        }
    }

    /// Bind ONE parameter declaration: apply an override if one targets it, else fold
    /// its declared default, and register the result in every map a parameter lives in
    /// (`params`, `hier_params`, `param_meta`, `param_range`, or the string / real /
    /// wide side maps). Three callers: `bind_params` for each ANSI header parameter,
    /// the module-body loop in `instance.rs` for an OVERRIDDEN body parameter, and the
    /// interface body loop in `iface_inst.rs` for EVERY interface body parameter.
    /// §4.5.415: a parameter's DECLARED range must fold, loudly — see the note at
    /// `bind_one_param`. Called by all three binders (module/interface header and
    /// body, generate scope, package scope) so the answer does not depend on where
    /// the declaration sits.
    pub(crate) fn check_param_decl_range(&mut self, p: &ast::ParamDecl) {
        if let Some(r) = &p.dtype.range {
            if !matches!(p.ty, ast::ParamType::Real | ast::ParamType::Realtime) {
                self.range_bounds_checked(r);
            }
        }
    }

    /// The real route's override arm: `rv` is the override's value, `ov` the integer
    /// domain's fold of the same expression.
    ///
    /// `real_param_val` is the real view; it serves the BARE read (`lower_expr` prefers
    /// it over `params`). A hierarchical read is not served at all — it is honestly
    /// loud, because neither available representation survives the trip: publishing the
    /// i64 to `hier_params` makes `a.P/2` divide in the INTEGER domain, and patching the
    /// resolved placeholder with a real constant lands after `lower_cast` has already
    /// committed `int'(a.P)` to the integral path. Both were built and measured; each
    /// swaps one silent-wrong for another. ROADMAP §2.
    ///
    /// The LOCAL i64 view is `ov` when the two folds agree — the view every such
    /// override had before — and otherwise the real value when it is exactly integral,
    /// or none: the integer fold of `X / 2` is 2, which is not a reading of 2.5. ⚠️ Its
    /// necessity is NOT established: removing it leaves the packed range, unpacked dim,
    /// `$bits`, genvar bound, case label, array index, `repeat`, delay and cast
    /// contexts still correct — `real_param_val` serves them. It is kept because "no
    /// discriminator" is not "dead"; do not cite it as the mechanism that makes an
    /// exact-integer real usable as a width. (It is also what answers a derived
    /// `localparam L = R/4` and `generate if (R/4 > 1)` in the INTEGER domain — ROADMAP
    /// §2 "Real".)
    ///
    /// Returns the integer a hierarchical twin would carry: the view, or `ov` where
    /// there is none (the value the integer route published).
    fn bind_real_override(
        &mut self,
        key: NewKey,
        rv: f64,
        ov: i64,
        saved: &mut Vec<(NewKey, Option<i64>)>,
    ) -> i64 {
        self.set_real(key.clone(), rv);
        let view = if rv == crate::const_real::i64_to_real(ov) {
            Some(ov)
        } else {
            (rv.fract() == 0.0)
                .then(|| crate::const_real::real_round_to_i64(rv))
                .flatten()
        };
        if let Some(i) = view {
            saved.push((key.clone(), self.bind_param_value(key, i)));
        }
        view.unwrap_or(ov)
    }

    pub(crate) fn bind_one_param(
        &mut self,
        p: &ast::ParamDecl,
        ovr: &ParamOverrides,
        saved: &mut Vec<(NewKey, Option<i64>)>,
    ) {
        // A `localparam` is IN `param_ports` on purpose — naming one must give the
        // precise "cannot override localparam" and not a misleading "unknown
        // parameter" (iverilog reports the same). It is not OVERRIDABLE, though, so
        // answer that HERE, once, and bind the declared value with every channel
        // ignored. Every diagnostic below describes what an override would DO (it did
        // not fold; it is a string where a number is wanted; it has no x/z plane) and
        // none of them is the reason a localparam refuses one. Deciding it lower, per
        // channel, is what reported `#(.L(sig))` as "the override of parameter `L` is
        // not a constant" — the wrong noun AND the wrong reason — while iverilog says
        // "Cannot override localparam `L`".
        let empty = ParamOverrides::default();
        let ovr = if matches!(p.kind, ast::ParamKind::Parameter) {
            ovr
        } else {
            if ovr.targets(&p.name.name) {
                self.error(
                    MsgCode::ElabPortMismatch,
                    &format!("cannot override localparam `{}`", p.name.name),
                );
            }
            &empty
        };
        let ovr_by_name = &ovr.by_name;
        let ovr_fill = &ovr.fill;
        let ovr_unfoldable = &ovr.unfoldable;
        let ovr_str = &ovr.text;
        // §4.5.415: a DECLARED range that does not fold is loud, through the same
        // helper a net's range uses (an undefined name, a real or a >64-bit bound
        // are named; a bound vita merely cannot fold yet stays silent there too).
        // Before this, `parameter logic [Nope-1:0] X = 4'h9` — and every header
        // range naming a constant a header import had not yet made visible — went
        // value-inferred: `$bits(X)` 32 where both oracles refuse the design, at exit
        // 0 (a port's or a net's `[Nope-1:0]` was loud all along). Measured on the
        // suite, the corpus and the examples before landing: no design folded its
        // declared range in one place and refused it here.
        self.check_param_decl_range(p);
        {
            // ★ ORDERING RULE — this block runs for EVERY parameter, before any
            // side-map early `return` below.
            //
            // An override that was WRITTEN but did not fold used to be a warning
            // ("default kept") and the child then ran with the wrong parameter at
            // exit 0. Escalating it is the point of this slice — but the escalation
            // was first placed after the string / wide / real routes, each of which
            // `continue`s, so the very types most likely to carry an unfoldable
            // override skipped it. Two adversarial lenses found that independently:
            // `#(.MODE(sig))` on a `parameter string` kept its default silently, and
            // a NAMED `#(.K(128'h…))` on a >64-bit parameter installed the declared
            // default while the POSITIONAL spelling of the same override was loud.
            //
            // `ovr_by_name` only holds values that folded to i64, so "an override was
            // written and did not fold" is `ovr_unfoldable` (numeric), `ovr_str`
            // covers the string case, and `ovr_fill` the fill case. `.W()` with no
            // expression is untouched: it legally means "keep the default" and never
            // enters `ovr_unfoldable`.
            // An `'x`/`'z` FILL override cannot be carried at all: this channel is i64
            // and has no unknown plane, so there is no width and no declaration type at
            // which it becomes representable. That is why the test is the fill BIT and
            // not `ovr_fill_v.is_none()` — the value-level test only fires on the arm
            // the NAMED spelling happens to take, and the round-1 spelling of this
            // check sat there. `#(.K('x))` was loud while the positional `#('x)` of the
            // same override silently installed `K=0` and `#('z)` installed `K=255`
            // (`fill_to_i64` used to drop the unknown mask; it now declines, so nothing
            // downstream can fold one either). Placed HERE, above the string / real /
            // wide returns, it also covers `#(.K('x))` on a `parameter real`.
            if let Some((k, raw)) = ovr_fill.get(p.name.name.as_str()) {
                if literal::fill_is_unknown(raw, *k) {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "the `{raw}` override of parameter `{}` cannot be applied \
                             — a parameter override carries an integer value and has \
                             no x/z plane, so the declared default would be used \
                             silently",
                            p.name.name
                        ),
                    );
                }
            }
            // ⚠️ The FOURTH channel is `bits`, and it must be here for the same reason
            // it must be in `keeps_default_of`: a wide-literal override IS applied now,
            // so escalating it to *"not a constant, so the declared default would be
            // used instead"* describes the opposite of what happens. The two
            // conjunctions are one rule and drifted apart once already.
            let has_applied_override = ovr_by_name
                .get(p.name.name.as_str())
                .copied()
                .flatten()
                .is_some()
                || ovr_fill.contains_key(p.name.name.as_str())
                || ovr_str.contains_key(p.name.name.as_str())
                || ovr.bits.contains_key(p.name.name.as_str());
            if ovr_unfoldable.contains(&p.name.name) && !has_applied_override {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "the override of parameter `{}` is not a constant, so the \
                         declared default would be used instead — that is a different \
                         design, not a smaller one",
                        p.name.name
                    ),
                );
            }
            // A `string` header parameter has no i64 value, so the numeric fold below
            // reports E3009 on its own declared DEFAULT — measured with no override at
            // all. The module-BODY parameter loop has always routed strings to
            // `str_param_raw` before folding (`instance.rs`); the header path never
            // did, which is why `#(parameter string MODE="X")` was unusable. Do the
            // same here, and apply a string OVERRIDE while we are at it: it is carried
            // in `ResolvedOverride::str` because `value` is i64-only and dropping it
            // ran the child with its default at exit 0.
            let untyped = Self::param_is_untyped(p);
            let str_val = match ovr_str.get(p.name.name.as_str()) {
                Some(t) if untyped => Some(t.to_string()),
                // A typed or ranged target takes the string's BYTES at its declared
                // width (§5.9) — below, through the wide channel (`ovr_text_bits`).
                Some(_) => None,
                None => {
                    // A `string` parameter overridden with a NUMBER: the override
                    // folded, so `ovr_by_name` has it and the escalation above stays
                    // quiet, and then this route installed the declared DEFAULT — a
                    // silently different design. iverilog rejects the assignment.
                    // ⚠️ `param_str_literal`, NOT the widened resolver. This guard asks
                    // *"was this declared as a string?"*, and it approximates that with
                    // *"is its default a string literal?"*. Asking the VALUE domain
                    // instead makes an ordinary untyped parameter whose default happens
                    // to be a string EXPRESSION — `parameter W = {"A","B"}` — refuse a
                    // perfectly legal numeric override: both oracles run `#(.W(9))` and
                    // print 9, and so did this simulator before the widening.
                    // correct-support → loud is a fall down the ladder.
                    //
                    // (The approximation is already too broad for a LITERAL default —
                    // iverilog accepts `#(parameter W="AB")` + `#(.W(9))` — but that
                    // false-loud is pre-existing and recorded in ROADMAP §3; growing it
                    // is what this slice must not do. Same distinction that keeps
                    // `systask.rs` on this helper.)
                    // Untyped only: a TYPED declaration whose default is a string
                    // literal is an integral parameter (§5.9), and both oracles apply
                    // `#(.P(5))` to `parameter logic [15:0] P = "xy"` (`0005`).
                    if untyped
                        && Self::param_str_literal(&p.value).is_some()
                        && ovr_by_name.contains_key(p.name.name.as_str())
                    {
                        self.error(
                            MsgCode::ElabPortMismatch,
                            &format!(
                                "parameter `{}` is a string, so a numeric override \
                                 cannot be applied to it",
                                p.name.name
                            ),
                        );
                    }
                    self.param_str_or_folded(p, ovr_by_name.contains_key(p.name.name.as_str()))
                }
            };
            if let Some(raw) = str_val {
                let key = self.mint_key(&Decl::of(&p.name));
                self.set_str(key, raw);
                return;
            }
            // r19: a REAL-valued header parameter (`#(parameter real R = 1.5)`) has no
            // i64 value — route it to the side map before the numeric fold, exactly as
            // the module-body path does.
            //
            // An OVERRIDE of a real param is NOT supported: the override machinery is
            // i64 throughout, so `#(.R(2.5))` cannot be folded. Falling through to the
            // numeric path there is not safe — it only WARNS (W3056 "override is not a
            // constant; default kept") and runs with the declared default, i.e. the
            // wrong value with exit 0, where before this slice the whole design was
            // loud. Reject explicitly instead (correct-or-loud): a parameter bound to
            // the wrong value poisons everything downstream with no trace.
            // §6.20.2: an UNTYPED parameter takes the type of its FINAL value, so an
            // integral override of `parameter R = 2.5` makes it an integral parameter —
            // both oracles bind `#(.R(3))` as 32 bits with `R/2` 1, and `#(.R('1))` as one
            // bit — and it binds on the numeric route below. "Integral" is the override's
            // TYPE, read off the channels that carry one (a fill, the wide channel's
            // declared width, the operator channel's Table 11-21 meta — which also types
            // a call, a prim cast and a comparison, `override_top_meta`), never off
            // `by_name`: a real parameter with an exact value (`real X = 5`) folds to an
            // i64 too, and `#(.R(X))` keeps R real (both oracles `R/2` 2.5).
            let untyped_integral_override = untyped
                && (ovr_fill.contains_key(p.name.name.as_str())
                    || ovr.bits.contains_key(p.name.name.as_str())
                    || ovr.self_meta.contains_key(p.name.name.as_str()));
            let ovr_real = ovr.real.get(p.name.name.as_str()).copied();
            let real_default = self
                .param_real_value(p)
                .filter(|_| !untyped_integral_override);
            // …and the converse: an override whose RESULT is real makes an untyped
            // target real whatever its default was — `#(.P(X))` with `localparam real X =
            // 5` onto `parameter P = 3` is real 5.0 in both oracles (`P/4` 1.25), where
            // the i64 twin in `by_name` bound it as the integer 5 (`P/4` 1). It binds
            // exactly as the same override binds onto `parameter P = 2.5`, through the
            // real route's override arm below, and keeps the hierarchical twin the integer
            // route published (`u.P`), which the real route does not serve. A SIGN keyword
            // (`parameter signed P`) is left alone: the oracles split on it (iverilog
            // binds the integer, verilator the real). Only an override that also folded to
            // an i64 is taken: one that did not is already loud at the collector.
            if real_default.is_none() && untyped && !p.dtype.signed {
                if let (Some(rv), Some(Some(ov))) =
                    (ovr_real, ovr_by_name.get(p.name.name.as_str()).copied())
                {
                    let key = self.mint_key(&Decl::of(&p.name));
                    let hier = self.bind_real_override(key.clone(), rv, ov, saved);
                    self.publish_hier(key, hier);
                    return;
                }
            }
            if let Some((v, exact)) = real_default {
                let key = self.mint_key(&Decl::of(&p.name));
                // A string override of a DECLARED real (an untyped target took the string route above):
                // the string's integral value (§5.9) converted to real — both oracles bind `#(.R("a"))`
                // onto `real R` as 97.0.
                if let Some(rv) = ovr_str
                    .get(p.name.name.as_str())
                    .and_then(|t| crate::const_wide::str_raw_real(t))
                {
                    self.set_real(key, rv);
                    return;
                }
                // A FILL override is one unsigned bit in this self-determined position
                // (§5.7.1), so a DECLARED real reads 1.0 or 0.0 — both oracles, on every
                // channel. It arrives with a parent-side i64 beside it folded at 32
                // bits, which bound `#(.R('1))` as 4294967295.0. (x and z were refused
                // above.)
                if let Some(fv) = ovr_fill
                    .get(p.name.name.as_str())
                    .and_then(|(k, raw)| fill_to_i64(*k, raw, 1))
                {
                    self.set_real(key.clone(), crate::const_real::i64_to_real(fv));
                    saved.push((key.clone(), self.bind_param_value(key, fv)));
                    return;
                }
                // The value that a real parameter takes from an integral override with a width of its own.
                // It converts at the width and sign its wide channel kept (`ovr.bits`, folded in the
                // parent's scope), as the engine converts (`sim_ir::mw::int_to_real`): the i64 read an
                // unsigned `#(.R(64'hC000_0000_0000_0401))` as negative (-4611686018427386880.0; all three
                // oracles bind 13835058055282163712.0), and a value of more than 64 bits
                // (`#(.R({64'd3, 8'h5A}))`, 858.0) has none.
                // x and z bits are 0 there (§6.12.1).
                let integral = ovr
                    .bits
                    .get(p.name.name.as_str())
                    .map(|c| sim_ir::mw::int_to_real(&c.bits.val, &c.bits.unk, c.width, c.signed));
                // An override that FOLDED applies exactly — `#(.R(i+2))` on a real formal
                // is legal and iverilog answers it. Rejecting it took a byte-correct
                // design loud. Its REAL value where its result is real — the i64 is the
                // integer domain's fold of the same expression, which truncates a real
                // sub-result: `#(.R(X / 2))` with `real X = 5` bound 2.0 where both
                // oracles bind 2.5.
                let ov = ovr_by_name.get(p.name.name.as_str()).copied();
                if let Some(ov) = ov.flatten() {
                    let rv = ovr_real
                        .or(integral)
                        .unwrap_or_else(|| crate::const_real::i64_to_real(ov));
                    self.bind_real_override(key, rv, ov, saved);
                    return;
                }
                // Not in the first elaboration of a design with hidden casts (`value/enum_first.rs`).
                if let Some(i) = integral.filter(|_| !self.enum_reads.hidden()) {
                    self.set_real(key, ovr_real.unwrap_or(i));
                    return;
                }
                // WRITTEN and not folded (a real expression, a signal): falling through would
                // merely WARN and run with the declared default = the wrong value at exit 0.
                if ov.is_some() || ovr_unfoldable.contains(&p.name.name) {
                    self.error(
                        MsgCode::ElabUnsupported,
                        &format!(
                            "the override of real parameter `{}` is not a constant (a \
                             real override cannot be folded) — the declared default \
                             would be used silently",
                            p.name.name
                        ),
                    );
                }
                // Bind the declared default anyway: on the error paths the run already
                // fails, and leaving the name unbound raised a second, misleading
                // "undeclared net/variable" at every downstream read.
                self.set_real(key.clone(), v);
                if let Some(i) = exact {
                    // Twin of the override arm above: the LOCAL integer view, with the
                    // same measured caveat. Nothing here is published for a hierarchical
                    // read — a module/ANSI real parameter is not readable across an
                    // instance boundary at all (the interface fold keeps its own i64
                    // twin; see `iface_inst.rs` for the measured reason).
                    saved.push((key.clone(), self.bind_param_value(key, i)));
                }
                return;
            }
            // The default binds only when nothing overrode it — on ANY channel.
            let default_binds = !ovr_by_name.contains_key(p.name.name.as_str())
                && !ovr_fill.contains_key(p.name.name.as_str())
                && !ovr_str.contains_key(p.name.name.as_str())
                && !ovr_unfoldable.contains(p.name.name.as_str());
            let ovr_typed = ovr.typed.get(p.name.name.as_str());
            // A string override of a TYPED target (the untyped one returned above):
            // its bytes, §5.9, as a wide-channel value the declared width resizes. A
            // literal also arrives in `ovr.bits`; a forwarded string parameter only here.
            let ovr_text_bits = ovr_str
                .get(p.name.name.as_str())
                .and_then(|t| crate::const_wide::str_raw_const(t));
            let ovr_bits = ovr
                .bits
                .get(p.name.name.as_str())
                .or(ovr_text_bits.as_ref());
            let ovr_self_meta = ovr.self_meta.get(p.name.name.as_str()).copied();
            let ovr_self_val = ovr.self_val.get(p.name.name.as_str()).copied();
            // `parameter unsigned P` keeps its sign under an override (§6.20.2). Asked only
            // where the override reads an enum cast: any other binds its own sign, as before,
            // since other signs that are read wrong cancel with that one today
            // (`unsigned-param-signed-override`).
            let says_unsigned = matches!(p.dtype.signing(), Some(ast::Signing::Unsigned));
            let stated_unsigned = says_unsigned && ovr.enum_cast.contains(p.name.name.as_str());
            // Did the meta come from the OPERATOR channel? Then its value must come
            // from there too — the two halves are one answer (`override_self_value`).
            let self_meta_binds = matches!(p.ty, ast::ParamType::Implicit)
                && p.dtype.range.is_none()
                && !default_binds
                && !ovr_fill.contains_key(p.name.name.as_str())
                && ovr_bits.is_none()
                && ovr_self_meta.is_some();
            // The self-determined TWIN of the flag above: did the meta come from the
            // WIDE (`ovr_bits`) channel? Same rule, same reason — the meta arm below
            // that answers `ovr_bits.map(|c| (c.width, ..))` and the value resize at
            // the `!default_binds` block must read ONE width, or the width column reads
            // fixed while the value column is still cut at the default's width.
            // Mirrors that arm's predicate exactly (the `ovr_fill` arm precedes it).
            let ovr_bits_binds = matches!(p.ty, ast::ParamType::Implicit)
                && p.dtype.range.is_none()
                && !default_binds
                && !ovr_fill.contains_key(p.name.name.as_str())
                && ovr_bits.is_some();
            // §3 ⑤ ⓔ (review A F1): an UNTYPED, unranged target overridden by a SELECT of
            // an array-parameter element that no override channel typed. Its meta below
            // would come from the DEFAULT literal, not from the select's own width, so
            // the value would bind at the wrong width — 32 where the oracle has 4. The
            // WIDE channel types the select when it can read the element
            // (`override_bits` → `const_array_elem_bits`: `#(.P(A[0][3:0]))` binds 4
            // bits `5`, verilator's answer), and only an override it declines keeps
            // this refusal.
            if !default_binds
                && matches!(p.ty, ast::ParamType::Implicit)
                && p.dtype.range.is_none()
                && ovr.elem_select.contains(p.name.name.as_str())
                && ovr_bits.is_none()
            {
                self.error(
                    MsgCode::ElabUnsupported,
                    &format!(
                        "the override of untyped parameter `{}` is a select of an array-parameter \
                         element, whose width (IEEE 1800 §6.20.2) this binder cannot record — \
                         declare the parameter's type (e.g. `parameter logic [3:0] {}`)",
                        p.name.name, p.name.name
                    ),
                );
                return;
            }
            let meta = if default_binds {
                self.param_decl_width_unoverridden(p)
            } else {
                // §6.20.2: an UNTYPED parameter takes the range of its FINAL override
                // value. Only the wide channel carries one — `by_name` is a bare i64 —
                // so without this the child re-derived a width from the magnitude:
                // `#(.M_ISSUE(M_ISSUE))` forwarding `{2{32'd4}}` arrived as 35 bits
                // where every other tool has 64, and the per-port slice `M_ISSUE[32 +:
                // 32]` then read past the end. A DECLARED type still wins — it survives
                // an override, and `param_decl_width` answers for it first.
                // Order matters and is §6.20.2's: a DECLARED type survives an override,
                // the override's own width comes next, and only then the width inferred
                // from the folded value. Asking `param_decl_width` first put the
                // inference ahead of the override — it answers 35 for `{2{32'd4}}` (the
                // value's minimal signed width) and never reached the override's 64.
                // 🆕 C ⓓ: a FILL override of an implicit, rangeless parameter has the
                // fill's own type — one unsigned bit (§5.7.1 in a self-determined
                // position, §6.20.2 for the parameter): `-G U='1` binds 1 with `$bits`
                // 1 in verilator (iverilog cannot spell the override) whatever the
                // default literal was, where the chain below sized it from the DEFAULT
                // and bound −1 at 32 bits. A declared type or range still wins.
                if matches!(p.ty, ast::ParamType::Implicit)
                    && p.dtype.range.is_none()
                    && ovr_fill.contains_key(p.name.name.as_str())
                {
                    Some((1, false))
                } else if matches!(p.ty, ast::ParamType::Implicit)
                    && p.dtype.range.is_none()
                    && ovr_bits.is_some()
                {
                    // §6.20.2 (§2 row 25, the wide channel): an UNTYPED, unranged
                    // parameter takes the range of its FINAL override value. A sized
                    // DEFAULT literal is not a declared type — `parameter UK = 128'h2`
                    // overridden with `64'hdead_beef_0000_1111` is 64 bits in both
                    // oracles, and `param_decl_width_declared_overridden` answered the
                    // default's 128 ahead of the override's own width (census: four
                    // bitwise-expression cells and the literal twin alike).
                    //
                    // The SIGN half is the declaration's when it wrote a keyword, exactly
                    // as on the operator arm below — §12.2.1: a sign SPECIFICATION with no
                    // range survives an override, only the RANGE comes from the override
                    // value. Without this the two arms answered one declaration two ways:
                    // `parameter signed R = 1` read `-91` through `#(.R(~8'h5A))` and
                    // `165` through `#(.R(8'hA5))`, where both oracles say `-91` for both
                    // (review round 2). Measured safe in the other direction too — with no
                    // keyword `#(.N(8'hA5))` and `#(.N(~8'h5A))` both stay unsigned (165)
                    // on both arms, and a signed override literal `#(.S(8'shA5))` was
                    // already right.
                    ovr_bits.map(|c| (c.width, c.signed || p.dtype.signed))
                } else if matches!(p.ty, ast::ParamType::Implicit)
                    && p.dtype.range.is_none()
                    && ovr_self_meta.is_some()
                {
                    // §6.20.2 (§2 row 25, the OPERATOR half): same rule as the arm
                    // above, for the tops the wide channel declines. `override_bits`
                    // folds a SELF-DETERMINED top (and an operator top only when its
                    // self-determined width is past 64 bits), so `~`, unary `-`/`+` and every ≤64-bit
                    // arithmetic binary arrived with no type and the `else` below
                    // answered the DEFAULT declaration's — `#(.P(~8'h5A))` onto
                    // `parameter P = 1` bound `ffffffa5` at 32 SIGNED bits where both
                    // oracles bind `a5` at 8 unsigned, and `#(.P(-64'd1))` bound 32 bits
                    // where the value needs 64.
                    //
                    // Third in the chain, not first, and that order is the measurement:
                    // a FILL states its own type (§5.7.1) and the WIDE channel is what
                    // every design binding through it reads today, so both keep
                    // precedence and this arm is byte-identical for them. The accept
                    // set — and why it declines every NAME — is on
                    // `Elaborator::override_self_meta`.
                    //
                    // ⚠️ The WIDTH comes from the override; the SIGN does not, when the
                    // declaration wrote one. §12.2.1 / §6.20.2: a parameter with a sign
                    // SPECIFICATION but no range keeps that sign and takes only the RANGE
                    // of the final override value. Taking both was measured (review round
                    // 1, soundness F1) to trade one silent-wrong for another on
                    // `parameter signed P = 1` + `#(.P(~8'h5A))`: PRE printed `-91` at a
                    // wrong 32 bits, this arm printed `165` at the right 8, and both
                    // oracles say `-91` at 8.
                    //
                    // Only the `signed` DIRECTION is taken here. `p.dtype.signed == false`
                    // means either `unsigned` was written or nothing was — a default, not
                    // a fact — so the `unsigned` twin (`parameter unsigned Q = 1` +
                    // `#(.Q(-8'sd91))`, both oracles `165`) keeps its pre-existing answer
                    // and is recorded in ROADMAP §2 ; `stated_unsigned` tells the two apart.
                    ovr_self_meta.map(|(w, sg)| (w, sg || p.dtype.signed))
                } else {
                    self.param_decl_width_declared_overridden(p)
                        .or_else(|| ovr_bits.map(|c| (c.width, c.signed)))
                        .or_else(|| self.param_decl_width(p))
                }
                .map(|(w, signed)| (w, signed && !stated_unsigned))
            };
            let pw = meta.map(|(w, _)| w);
            // A fill-literal override re-folds at THIS param's declared width.
            let ovr_fill_v = ovr_fill
                .get(p.name.name.as_str())
                .and_then(|(k, raw)| pw.and_then(|w| fill_to_i64(*k, raw, w)));
            // A fill override re-folded at THIS param's declared width wins over the
            // same override's parent-side fold, and is consulted INDEPENDENTLY of
            // `by_name`: the `-G` channel carries a fill with no i64 beside it, so
            // keying the decision on `by_name` membership — as this did — dropped it
            // and installed the declared default silently. `by_name` holding
            // `Some(None)` (written, did not fold) also falls through to the declared
            // default; the escalation above has already made that loud.
            let mut chosen_val: Option<i64> = ovr_fill_v
                .or_else(|| self_meta_binds.then_some(ovr_self_val).flatten())
                .or_else(|| ovr_by_name.get(p.name.name.as_str()).copied().flatten())
                // The declaration's own five steps (`value/chains.rs`), the untyped fill
                // asked only when the default binds.
                .or_else(|| self.param_decl_fold(p, meta, default_binds));
            // Wider than the i64 constant domain — see `wide_param_bits`. Reached
            // ONLY when the numeric fold above already declined, so a wide DECLARATION
            // whose value happens to fit (`localparam logic [255:0] K = 256'h1`) keeps
            // its integer identity and stays usable as a width, a bound and a
            // generate condition. Gating on the declared WIDTH instead took four
            // declaration scopes from correct to loud — the field doc claimed the
            // opposite ("the boundary is the VALUE, not the declared width") and the
            // code was the counterexample.
            // An override whose value is WIDER than the i64 channel: install it in the
            // wide side map, which is where a >64-bit parameter lives. Before this,
            // `-G K=128'hdead…` and `#(.K(128'h…))` could only be REFUSED — correctly,
            // since installing the low 64 bits would be a different design — so a
            // sweep over 128-bit keys had to go through a file instead.
            // ⚠️⚠️ The override AT THE DECLARED WIDTH — the whole silent lane the
            // aes_top round-34 census found, and the report named only its LOUD half.
            //
            // On `parameter logic [127:0] K = 128'hAAAA…`, `#(.K(-1))`, `#(.K(8'shFF))`
            // and `#(.K('1))` printed `0000000000000000ffffffffffffffff` where both
            // oracles print all ones: the i64 lane holds the value and ZERO-extends it
            // on a read past bit 63, so a sign that has to reach bit 127 is lost. The
            // old gate here only admitted an override whose LITERAL was already wider
            // than 64 bits, so every narrow one fell through to that lane.
            //
            // ⚠️ Extending needs the OVERRIDE's signedness, not the parameter's and not
            // the sign of the i64: `64'hFFFF_FFFF_FFFF_FFFF + 64'd0`, `-(64'sd1)` and
            // `32'd0 - 32'd1` fold to the same i64 and the oracles extend the first
            // with zeros and the other two with ones. That is what `ovr.signed` is for.
            //
            // ⚠️ And the result goes wide ONLY when it must. `#(.K(32'h5))` on the same
            // declaration resizes to 128 bits of which the top 64 are zero — the i64
            // lane reproduces that exactly, and a parameter parked in `wide_param_bits`
            // stops being usable as a width or a bound (measured: `logic [K-1:0]` went
            // correct → E3009 the moment a wide-literal override appeared). So the
            // install is keyed on "are there bits the i64 lane cannot carry", which
            // also repairs that pre-existing regression.
            if !default_binds {
                let cv = self.override_at_declared_width(
                    // ⚠️ On the row-25 OPERATOR lane the declaration has no type to
                    // resize to — `param_decl_width` answers the DEFAULT literal's,
                    // which is the very thing that lane exists to stop reading. It is
                    // not a spare opinion here: the read-back below OVERWRITES
                    // `chosen_val` with this resize, so passing the default's 32 threw
                    // the override's own 33/64-bit value away again after the meta
                    // chain had already got it right (`#(-33'd1)` bound `0ffffffff`
                    // for `1ffffffff`, `#(-64'd1)` `00000000ffffffff` for all ones —
                    // both oracles agree, and the width column looked FIXED while the
                    // value column was still wrong). `meta` is `ovr_self_meta` itself
                    // on that lane, so this is the same answer, not a second one.
                    //
                    // ⚠️ BRANCH PARITY: the SELF-DETERMINED lane (`ovr_bits`) has the
                    // identical hazard and was left on `param_decl_width` for two
                    // slices. `#(.P(33'h1_0000_0003))` onto `parameter P = 1` bound
                    // `3` at `$bits` 33 — the meta chain read the override's 33 and
                    // this resize then cut the value at the DEFAULT's 32 and
                    // overwrote `chosen_val` with it. The cut is the DEFAULT's width,
                    // not 32: on `parameter P = 8'd1` the same override binds `3` at
                    // 8, and on `parameter P = 40'd1` it is already right by accident
                    // (40 > 33). Both oracles bind `100000003` in every spelling.
                    //
                    // For ≤64 bits this is the IDENTITY where it fires: `meta` here IS
                    // `(c.width, c.signed || p.dtype.signed)` from the same `ovr_bits` that
                    // supplies `bits`, so `resize_bits(bits, c.width, c.width, ..)`
                    // returns its input. Where the DEFAULT was WIDER than the override
                    // (`#(.P(8'hFF))` on `parameter P = 64'd1`) the old path resized UP
                    // to 64 and `coerce_param_value_with` → `coerce_i64_to_width` then
                    // resized back to the meta width: the same i64 either way. Measured
                    // PRE = POST on all four of those cells.
                    if self_meta_binds || ovr_bits_binds {
                        meta
                    } else {
                        self.param_decl_width(p)
                    },
                    ovr_bits,
                    ovr_fill.get(p.name.name.as_str()),
                    chosen_val,
                    ovr.signed.get(p.name.name.as_str()).copied(),
                );
                if let Some(cv) = cv {
                    // ⚠️⚠️ AN UNKNOWN-PLANE GUARD BELONGS HERE AND CANNOT BE WRITTEN YET
                    // — built, measured, reverted (ROADMAP §2 row 15).
                    //
                    // The test below reads only the VALUE bits, so an override carrying
                    // x or z fits the i64 lane and its plane is dropped:
                    // `#(.K(8'b1010_010x))` binds `10100100` at exit 0 where both
                    // oracles keep the x, and `8'bzzzzz1z0` binds `11111110` because z's
                    // value bit is 1. Refusing with `bp_any_unknown` moves those five
                    // cells silent-wrong → loud, and the sibling `fill` arm twelve lines
                    // up already refuses the same way.
                    //
                    // ⚠️ It also refuses **76 cells that were CORRECT**. A 2-STATE
                    // declaration (`bit`/`byte`/`shortint`/`int`/`longint`) converts x
                    // and z to 0 on assignment, so dropping the plane IS that conversion
                    // and the i64 lane was exactly right — `parameter bit [7:0] K` with
                    // `#(.K(8'b1010_010x))` is `10100100` in vita and in iverilog.
                    // Review measured every channel, including `-G`.
                    //
                    // ⭐ So the guard needs "is this declaration 4-state", and THAT IS NOT
                    // IN THE AST: `hdl-parser/src/params.rs` computes `var_kind` for
                    // exactly these keywords and drops it, because `ParamDecl` has no
                    // such field — the same gap its own comment documents for the
                    // 1-bit-`logic` range. Recording it is an `hdl-ast` field and a
                    // SchemaHash re-pin, not a conditional here.
                    //
                    // ⚠️ The same field closes a sibling silent-wrong this arm cannot see
                    // either: on a 2-state declaration z must also become 0, and today it
                    // becomes 1.
                    if (64..cv.width as usize).any(|i| bp_get(&cv.bits, i).0) {
                        self.bind_wide_param_decl(p, default_binds, cv, ovr_typed);
                        return;
                    }
                    // Past 64 bits the i64 lane stands for its value EXTENDED by the
                    // declared sign — the rule `wide_disagreeing_value` tests on the
                    // default lane, and the one a read materializes by. A value that
                    // extension does not reproduce is not the override: bit 63 set in
                    // a POSITIVE value of a signed declaration (`#(.K(128'h8000_0000_
                    // 0000_0000))` onto `parameter signed [127:0] K`) bound
                    // `ffffffffffffffff8000000000000000` where both oracles bind the
                    // zero-extended value — it lives in the wide map.
                    //
                    // For a `[w-1:0]` declaration only: the wide map's selects read the
                    // stored bits positionally, which is the declared reading there and
                    // not for `[135:8]`, where moving the value would trade its i64
                    // twin's range-normalized selects for positional ones (ROADMAP §2,
                    // the >64-bit select bullet).
                    let zero_lsb = matches!(
                        self.wide_param_decl_range(p, default_binds, cv.width),
                        Some((0, _, false))
                    );
                    if cv.width > 64 && zero_lsb {
                        let low = cv.bits.val.first().copied().unwrap_or(0);
                        let back = resize_bits(
                            &ir::BitPacked {
                                val: vec![low],
                                unk: vec![0],
                            },
                            64,
                            cv.width,
                            cv.signed,
                        );
                        if (0..cv.width as usize)
                            .any(|i| bp_get(&back, i).0 != bp_get(&cv.bits, i).0)
                        {
                            self.bind_wide_param_decl(p, default_binds, cv, ovr_typed);
                            return;
                        }
                    }
                    // ⚠️⚠️ It fits the i64 lane — but `chosen_val` may not HOLD it.
                    // `#(.K({64'h0, 64'h5}))` folds to a 128-bit constant whose value
                    // is 5; the i64 walk declines the concatenation, so `by_name` is
                    // `Some(None)` and the chain fell through to `eval_param_init` on
                    // the DECLARED DEFAULT. Before the four-channel conjunction above
                    // that shape was loud; letting it fall through here would have
                    // traded that loud for a silent default — which is exactly the
                    // event this whole block exists to remove. The wide fold IS the
                    // override, so read it back.
                    chosen_val = Some(cv.bits.val.first().copied().unwrap_or(0) as i64);
                }
            }
            {
                // ⚠️⚠️ `p.value` is the DECLARED DEFAULT's expression, and this helper
                // asks *"do the two domains AGREE about it?"* — a question that only
                // means anything when the default is what binds. With an override in
                // flight the two are DIFFERENT expressions, so they disagree by
                // construction and this arm installed the DEFAULT and returned,
                // throwing the override away at `errors=0`.
                //
                // Measured on `parameter logic [127:0] K = 128'hAAAA…1111`:
                // `#(.K(5))`, `#(.K(32'hDEADBEEF))` and `#(.K(-1))` all printed the
                // default where both oracles print the override. NINETEEN cells,
                // every channel (`#()`, positional, `defparam`, `-G`, generate scope),
                // every storage class — the whole silent lane was this one call
                // folding the wrong expression.
                //
                // ⚠️ The flip is at declared width 65, not at the override's width: a
                // declaration of 64 or less never reaches here.
                let wide = if default_binds {
                    self.wide_disagreeing_value(&p.value, meta, chosen_val)
                } else {
                    None
                };
                if let Some(cv) = wide {
                    self.bind_wide_param_decl(p, default_binds, cv, ovr_typed);
                    return;
                }
            }
            // Unfoldable param value = LOUD error, never a silent 0 (P0-5);
            // 0 is only the post-error recovery value.
            let v = chosen_val.unwrap_or_else(|| {
                self.param_value_unfoldable("parameter", &p.name.name, &p.value, meta);
                0
            });
            let v = self.coerce_param_value_with(v, meta);
            let key = self.mint_key(&Decl::of(&p.name));
            // Before the value stands at the key: `parameter P = P` in a scope of its own reads an outer `P`.
            let typed = if default_binds {
                self.typed_const(p, meta)
            } else {
                let bound = meta.map(|(w, sg)| (const_wide::i64_bits(v, w, sg), w, sg));
                self.typed_override(p, bound, ovr_typed)
            };
            // Persistent copy for hierarchical reads (`dut.WIDTH`) — `self.params`
            // is restored after the instance, so the read side needs this.
            // DECL-ORDER (`bound/write.rs`): the hier copy, the meta, the range, the
            // value, the range bound, the guessed mark.
            let prev = self.bind_decl(
                &key,
                v,
                meta,
                // `default_binds` is the same flag `meta` was computed with a few lines up:
                // an overridden header parameter's initializer no longer supplies its width.
                // An OVERRIDE supplies one instead — that is what §6.20.2 says the range of
                // an untyped parameter is, and the wide channel is the only one carrying it.
                //
                // …and the wide channel is NOT the only channel carrying one. An operator
                // top (`#(.Q(~8'h5A))`) arrives through `ovr_self_meta` and a fill through
                // the fill arm; neither writes `ovr.bits`. While the literal arm of
                // `param_decl_width_opt` still answered on this lane those two were
                // covered by accident — the default literal's width happened to equal the
                // override's — and gating that arm off would have left them with NO range
                // at all, which is the same `narrow_param_bits` decline in the other
                // direction (measured: `mid #(parameter Q = 8'd1)` + `#(.Q(~8'h5A))`
                // forwarding `#(.P(~Q))`, correct at 8 today, would have dropped to 32).
                // `meta` is the one place every override channel has already agreed on a
                // width, so the range records exactly it — which is also the agreement
                // `narrow_param_bits` tests. Scoped to the untyped, unranged, overridden
                // lane: a declared range or type answers in `param_decl_range_opt` above,
                // and an UNFOLDABLE declared bound must keep declining rather than take a
                // width from the override.
                |me| {
                    let own_type = matches!(p.ty, ast::ParamType::Implicit)
                        && p.dtype.range.is_none()
                        && ovr.enum_cast.contains(p.name.name.as_str());
                    (!own_type)
                        .then(|| me.param_decl_range_opt(p, default_binds))
                        .flatten()
                        .or_else(|| {
                            (!default_binds)
                                .then(|| ovr.bits.get(p.name.name.as_str()))
                                .flatten()
                                .map(|c| (0, c.width, false))
                        })
                        .or_else(|| {
                            if default_binds
                                || !matches!(p.ty, ast::ParamType::Implicit)
                                || p.dtype.range.is_some()
                            {
                                return None;
                            }
                            meta.map(|(w, _)| (0, w, false))
                        })
                },
                // An override reached an UNTYPED declaration and no override channel typed
                // it: the meta recorded above is the default literal's, not the override's
                // (§6.20.2) — mark the type a guess so a consumer that must not extend by a
                // guessed sign declines. An override the WIDE channel (`ovr_bits`, the
                // self-determined width) or the OPERATOR channel (`override_self_meta`,
                // Table 11-21, with its value re-folded at that type) typed is not a guess:
                // marking it one sent `64'(-P)` over `#(.P(32'hF0F0F0F0))` onto an untyped
                // `parameter P = 5` down the pre-slice route, which computes at 32 bits and
                // zero-extends (`000000000f0f0f10`, both oracles `ffffffff0f0f0f10`).
                //
                // ⚠️ Except a SIGNED override onto a declaration with no `signed` keyword.
                // `p.dtype.signed` is false both for "no keyword" (the override's sign binds) and
                // for the `unsigned` keyword (§12.2.1: the keyword survives the override),
                // and the AST cannot tell them apart (ROADMAP §2 records the missing field),
                // so the recorded sign may be wrong there. Un-guessing that combination
                // fixed `64'(~(P + 32'd1))` over `#(.P(-3))` (`0000000000000001`, both
                // oracles `ffffffff00000001`) and, on `parameter unsigned P = 1` +
                // `#(.P(-8'sd91))`, turned the right `64'(P >> 1)` = `0000000000000052`
                // into `7fffffffffffffd2` — trading one silent-wrong for another. It stays
                // a guess until the declaration's own keyword is visible here.
                // …and a header-list SIBLING that is untyped and derives from a guessed one
                // (`#(parameter P = 5, parameter Q = P + 1)`) inherits the guess: its
                // value was folded from the guessed binding and its meta inferred from
                // that value. Typed declarations carry a declared type and are facts.
                // A FILL types the override too — one unsigned bit, the fill arm of the meta
                // chain above — so it is not a guess: the size-cast classifier then reads that
                // bit instead of taking the pre-slice route, which read `64'(-P)` over
                // `#(.P('1))` as `0000000000000001` where both oracles give all ones. Not onto
                // a `signed` keyword, whose fill the chain above still records unsigned (both
                // oracles bind the signed −1): that record is not a fact, so it stays a guess.
                |me| {
                    let fill_types = matches!(p.ty, ast::ParamType::Implicit)
                        && p.dtype.range.is_none()
                        && !p.dtype.signed
                        && ovr_fill.contains_key(p.name.name.as_str());
                    let typed_sign = if fill_types {
                        Some(false)
                    } else if ovr_bits_binds {
                        ovr_bits.map(|c| c.signed)
                    } else if self_meta_binds && ovr_self_val.is_some() {
                        ovr_self_meta.map(|(_, s)| s)
                    } else {
                        None
                    };
                    if default_binds {
                        return me.own_mark(p, typed);
                    }
                    // The type of an override over an enum cast is known: no guess where it is the
                    // recorded one.
                    let known = ovr.enum_cast.contains(p.name.name.as_str())
                        && typed.as_ref().map(|t| (t.1, t.2)) == meta;
                    let override_typed = known || typed_sign.is_some_and(|s| !s || p.dtype.signed);
                    TypeMark {
                        guess: matches!(p.ty, ast::ParamType::Implicit | ast::ParamType::Time)
                            && !override_typed,
                        ..me.typed_mark(p, typed)
                    }
                },
            );
            saved.push((key, prev));
        }
    }
}
