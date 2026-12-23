//! §5.2 row 27: `$readmemb` / `$readmemh` into an associative array — elaborate's
//! half. The engine's half is `sim-engine` `builtins::readmem_assoc`.
//!
//! The memory argument naming a WHOLE associative array (local, or a cross-instance
//! name once it resolves) lowers to the marker
//! `SysFunc { ReadmemAssocTarget, [Signal { net, word: None }, Const k] }`, where
//! `k`'s width and sign are the key type the loader needs and the IR has no other
//! field for. The engine loads an associative array only from that shape, and no
//! element select lowers to it, so `$readmemh(f, mem[5])` keeps the fixed-memory
//! loader's "not a memory" warning (round-1 lens F1: a constant-index element
//! select is `Signal { net, word: Some(Const) }`, the shape round 1 used).
//!
//! Two targets are refused by name (E3009), each where the loader has no settled
//! reading:
//!
//! * a `[string]` key: a `$readmem` address is integral (verilator 5.052:
//!   `$readmemh address/key must be integral`);
//! * an element type that is not integral (a class handle, `string`, `real`, an
//!   unpacked struct, …): a `$readmem` word is an integral value (verilator 5.052:
//!   `$readmemh array values must be integral`). Positive set: only an array
//!   declared with an integral element kind is recorded (`assoc_integral_elem`).

use super::*;

/// An associative-array element kind a `$readmem*` word can be stored into: the
/// integral kinds. A class handle, `string`, `real`, `event` or virtual interface is
/// not; a net kind cannot be dynamic storage at all.
pub(crate) fn assoc_elem_kind_is_integral(kind: ast::NetVarKind) -> bool {
    use ast::NetVarKind::*;
    matches!(
        kind,
        Reg | Logic | Integer | Time | Bit | Byte | Shortint | Int | Longint
    )
}

impl Elaborator<'_> {
    /// The marker for `$readmem*`'s memory argument naming the associative array
    /// `net` (spelled `name` in the source), or `None` when the target is refused
    /// (reported here).
    pub(crate) fn readmem_assoc_marker(&mut self, net: u32, name: &str) -> Option<ir::Expr> {
        match self.nets.get(net as usize).map(|n| n.kind) {
            Some(ir::NetKind::Assoc) => {}
            _ => {
                self.error(
                    MsgCode::ElabUnsupported,
                    "`$readmemb`/`$readmemh` into an associative array with a `string` key: \
                     a `$readmem` address is integral",
                );
                return None;
            }
        }
        if !self.assoc_integral_elem.contains(&net) {
            self.error(
                MsgCode::ElabUnsupported,
                &format!(
                    "`$readmemb`/`$readmemh` into the associative array `{name}`, whose \
                     element type is not integral: a `$readmem` word is an integral value"
                ),
            );
            return None;
        }
        // A keyword or typed integral key carries its folded shape; `[time]` (no
        // folded shape, ROADMAP §2) is 64-bit unsigned.
        let (width, signed) = self
            .assoc_key_shapes
            .get(&net)
            .map_or((64, false), |k| (k.width, k.signed));
        let cid = self.intern_const(ir::ConstVal {
            width,
            signed,
            repr: ir::ConstRepr::Numeric,
            bits: ir::BitPacked {
                val: vec![0],
                unk: vec![0],
            },
        });
        let key = self.push_expr(ir::Expr::Const { val: cid });
        let sig = self.push_expr(ir::Expr::Signal { net, word: None });
        Some(ir::Expr::SysFunc {
            which: ir::SysFuncId::ReadmemAssocTarget,
            args: vec![sig, key],
        })
    }

    /// The local arm: `Some(eid)` when the `$readmem*` memory argument `e` names an
    /// associative array in scope (the marker, or a placeholder when refused),
    /// `None` for every other target, which the caller lowers as before.
    pub(crate) fn readmem_assoc_target(&mut self, e: &ast::Expr) -> Option<u32> {
        if let ast::ExprKind::Paren { inner } = &e.kind {
            return self.readmem_assoc_target(inner);
        }
        let net = self.whole_name_net(e)?;
        if !matches!(
            self.nets.get(net as usize).map(|n| n.kind),
            Some(ir::NetKind::Assoc | ir::NetKind::AssocStr)
        ) {
            return None;
        }
        let name = match &e.kind {
            ast::ExprKind::Ident(p) => p
                .segments
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
                .join("."),
            _ => String::new(),
        };
        match self.readmem_assoc_marker(net, &name) {
            Some(m) => Some(self.push_expr(m)),
            None => Some(self.placeholder_expr()),
        }
    }
}
