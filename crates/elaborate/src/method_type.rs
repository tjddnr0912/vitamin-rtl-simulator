//! The type of a call that has one by itself (`q.size()`, `s.len()`, `$clog2(x)`,
//! `$bits(x)` ..), for the AST walks that must know a width and a sign before the call is
//! lowered.

use super::*;

impl Elaborator<'_> {
    /// The width and sign of `e` when it is a call that has a type by itself: a method of
    /// an array or a string (IEEE 1800-2017 7.5.2, 7.9, 7.10.2, 6.16; a pop and a
    /// reduction without a `with` clause have the type of the elements, 7.12.3), a class
    /// method (its declared return type) or a system function ([`Self::syscall_type`]).
    /// `None` for every other expression.
    ///
    /// A callee is resolved as the lowering resolves it, in its order. The arguments do
    /// not matter: they are self-determined and the type is the callee's.
    pub(crate) fn call_type(&self, e: &ast::Expr) -> Option<(u32, bool)> {
        // a `case` that is read as before (`case_late`): a call was not typed then, the
        // three one-bit predicates were leaves
        if self.case_late {
            return self.syscall_type(e).filter(|&t| t == (1, false));
        }
        let which = match &e.kind {
            ast::ExprKind::Call { name, args } => {
                // As `lower_expr` asks: a class method before `inline_function`. (A `let`
                // comes first there, but no module's `let` is in scope in a class method.)
                // (A design without a class has no receiver to resolve.)
                if let Some((_, class, _)) = (!self.class_table.is_empty())
                    .then(|| self.class_call_target(name))
                    .flatten()
                {
                    let meth = &name.segments.last()?.name;
                    if let Some((_, m)) = self.class_method(&class, meth) {
                        return self.class_return_type(m);
                    }
                }
                let [recv, method] = name.segments.as_slice() else {
                    return None;
                };
                let u = crate::lexscope::Use::of(recv);
                let reduces = args.is_empty()
                    && matches!(&*method.name, "sum" | "product" | "and" | "or" | "xor");
                match self.dyn_handle_read(&u, name.span) {
                    Some((net, _)) if reduces || method.name.starts_with("pop_") => {
                        return self.vector_elem_type(net)
                    }
                    Some((_, kind)) => dyn_query_method(&method.name, kind)?,
                    None if reduces => match self.static_array_recv(&u, name.span) {
                        StaticArrayRecv::Integral(net, _) => return self.vector_elem_type(net),
                        _ => return None,
                    },
                    None if self.is_string_receiver(recv, name.span) => {
                        string_method_id(&method.name, args.len())?
                    }
                    None => return None,
                }
            }
            // A chained call lowers only on a string receiver ; any other is refused.
            ast::ExprKind::MethodCall { method, args, .. } => {
                string_method_id(&method.name, args.len())?
            }
            _ => return self.syscall_type(e),
        };
        method_is_int(which).then_some((32, true))
    }

    /// The declared type of what the method returns. `None` for a void or a real result (a
    /// string result is refused where the call is lowered). A class result is not recorded
    /// on the declaration: it reads as the one unsigned bit the lowered call has.
    fn class_return_type(&self, m: &crate::classes::ClassMethod) -> Option<(u32, bool)> {
        let f = m.func.as_ref()?;
        if matches!(f.ret_type, ast::ParamType::Real | ast::ParamType::Realtime) {
            return None;
        }
        let meta = self.func_metas.get(m.fid? as usize)?;
        Some((meta.ret_width.max(1), meta.ret_signed))
    }

    /// The type of a system function that does not take it from an operand, of a query that is
    /// folded to an `int` constant (IEEE 1800-2017 20.6.2, 20.7) and of `$countbits`, which is
    /// lowered to a sum of `int` terms (20.9). `None` for a real result, and for the other names
    /// `sysfunc_id` has no id for: those are refused where they stand or are read from a
    /// temporary.
    fn syscall_type(&self, e: &ast::Expr) -> Option<(u32, bool)> {
        let ast::ExprKind::SysCall { name, .. } = &e.kind else {
            return None;
        };
        let name = name.name.as_str();
        // `int` for every query (20.7: "The return type is integer"), also over a dimension
        // that is not there, where the value is x.
        if name == "$countbits"
            || ast::sysfn::folds_integer(name)
            || ast::sysfn::is_array_query_function(name)
        {
            return Some((32, true));
        }
        let which = ir::sysfunc_id(name)?;
        let real = ir::realness::real_math_arity(which).is_some()
            || matches!(
                which,
                ir::SysFuncId::Realtime | ir::SysFuncId::Itor | ir::SysFuncId::BitsToReal
            );
        ir::selfwidth::sysfunc_type(which).filter(|_| !real)
    }

    /// Width and sign of the elements of `net`, unless they are strings or reals.
    pub(crate) fn vector_elem_type(&self, net: u32) -> Option<(u32, bool)> {
        self.handle_elem_type(net).filter(|_| {
            !self.string_elem_dyn_nets.contains(&net) && !self.real_elem_dyn_nets.contains(&net)
        })
    }

    /// Is `recv` a name of this scope that a method is called on (an array, a string, a class
    /// object), and not an instance?
    pub(crate) fn is_local_receiver(&self, recv: &ast::Ident, at: ast::Span) -> bool {
        self.lookup_net_unshadowed(&recv.name, at).is_some() || self.is_string_receiver(recv, at)
    }

    /// Does `inline_function` read `recv.m(..)` as a method of a string: a string net, a
    /// string constant, a string formal or local?
    fn is_string_receiver(&self, recv: &ast::Ident, at: ast::Span) -> bool {
        let n = &recv.name;
        let route = self.bare_ident_route(&crate::lexscope::Use::of(recv), at);
        matches!(route, BareIdentRoute::Str(_))
            || self.formal_is_string(n)
            || self.string_handle(n, at).is_some()
    }
}

/// The query a dynamic-storage handle answers in an expression (`lower_dyn_method_expr`).
pub(crate) fn dyn_query_method(method: &str, kind: ir::NetKind) -> Option<ir::SysFuncId> {
    use ir::NetKind as K;
    match (method, kind) {
        ("size", _) => Some(ir::SysFuncId::DynSize),
        ("num", K::Assoc | K::AssocStr) => Some(ir::SysFuncId::AssocNum),
        ("exists", K::Assoc | K::AssocStr) => Some(ir::SysFuncId::AssocExists),
        _ => None,
    }
}

/// The string method `method` with `argc` arguments in an expression (IEEE 1800-2017 6.16).
pub(crate) fn string_method_id(method: &str, argc: usize) -> Option<ir::SysFuncId> {
    Some(match (method, argc) {
        ("len", 0) => ir::SysFuncId::StrLen,
        ("getc", 1) => ir::SysFuncId::StrGetC,
        ("substr", 2) => ir::SysFuncId::StrSubstr,
        ("toupper", 0) => ir::SysFuncId::StrToUpper,
        ("tolower", 0) => ir::SysFuncId::StrToLower,
        ("compare", 1) => ir::SysFuncId::StrCmp,
        ("atoi", 0) => ir::SysFuncId::StrAtoi,
        ("atohex", 0) => ir::SysFuncId::StrAtohex,
        ("atooct", 0) => ir::SysFuncId::StrAtooct,
        ("atobin", 0) => ir::SysFuncId::StrAtobin,
        ("atoreal", 0) => ir::SysFuncId::StrAtoreal,
        _ => return None,
    })
}

/// The methods whose result is an `int` (`value_shape` gives the lowered node 32 bits).
/// Not here: the element's type, a real, a string, and `getc`: it is a `byte`, which is
/// signed (IEEE 1800-2017 6.16.3, 6.11.3), and vita reads an unsigned one.
pub(crate) fn method_is_int(which: ir::SysFuncId) -> bool {
    use ir::SysFuncId as F;
    matches!(
        which,
        F::DynSize
            | F::AssocNum
            | F::AssocExists
            | F::StrLen
            | F::StrCmp
            | F::StrAtoi
            | F::StrAtohex
            | F::StrAtooct
            | F::StrAtobin
    )
}
