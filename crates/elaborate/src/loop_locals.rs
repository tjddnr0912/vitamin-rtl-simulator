//! A variable that a block inside a loop of a frame declares starts anew at each entry of the block.
//!
//! IEEE 1800-2017 6.21: "Variables declared in an automatic task, function, or block are local in scope,
//! default to the lifetime of the call or block, and are initialized on each entry to the call or block",
//! and a variable of a static task or function that is declared `automatic` has "the lifetime of the call
//! or block and [is] initialized on each entry to the call or block". Without an initial value that is the
//! default of its type (Table 6-7). A frame holds one slot for each such variable, so the block's entry
//! writes the default into it.
//!
//! A routine is taken whole or not at all. It stays as it is where a process of an earlier entry can
//! still use a slot: the write would change what that process reads.
use super::*;
use crate::inline_task_locals::{reads_before_write, reads_before_write_by};

/// The variables of the routine with the body `body` that start anew at an entry of their block, by the
/// offset of the declarator's name ; `auto` is the lifetime a declaration without one has. Empty where
/// the routine stays.
///
/// Asked before anything is lowered: a variable that only a call of its block writes first is in it, and
/// [`Elaborator::enter_frame_block`] writes nothing for it.
pub(crate) fn restarted(body: &ast::Stmt, auto: bool) -> BTreeSet<u32> {
    let mut found = Forecast {
        auto,
        busy: false,
        anew: BTreeSet::new(),
    };
    found.walk(body, false, false);
    if found.busy {
        found.anew.clear();
    }
    found.anew
}

struct Forecast {
    auto: bool,
    /// A process of an earlier entry can use the slot of an automatic variable that a looped block
    /// declares.
    busy: bool,
    anew: BTreeSet<u32>,
}

impl Forecast {
    /// `alive`: `s` stands in a process that can run on after its block has been entered again. In a
    /// static routine an arm of any fork may not touch the frame, so every fork counts there.
    fn walk(&mut self, s: &ast::Stmt, in_loop: bool, mut alive: bool) {
        if let ast::Stmt::Block { decls, stmts, .. } = s {
            if in_loop {
                for d in decls.iter().filter(|d| d.lifetime.unwrap_or(self.auto)) {
                    for n in &d.names {
                        self.busy |= alive || left_running(stmts, &n.name.name);
                        if n.init.is_none() && reads_before_write(decls, stmts, n) {
                            self.anew.insert(n.name.span.lo);
                        }
                    }
                }
            }
        } else if let ast::Stmt::Fork { join, .. } = s {
            alive |= !self.auto || in_loop && *join != ast::JoinKind::Join;
        }
        block_local::for_each_nested_stmt(s, |st, body| self.walk(st, in_loop || body, alive));
    }
}

/// Does a process that nobody waits for (`join_any`, `join_none`) name `name`?
fn left_running(stmts: &[ast::Stmt], name: &str) -> bool {
    let names = BTreeSet::from([name.to_string()]);
    stmts.iter().any(|st| {
        auto_calls::any_stmt(st, &mut |s| {
            matches!(s, ast::Stmt::Fork { join, .. } if *join != ast::JoinKind::Join)
                && auto_calls::mentions(s, &names)
        })
    })
}

impl Elaborator<'_> {
    /// What the declarations of a block of a frame's body do where control enters it: a variable that
    /// starts anew gets the default of its type, unless the block writes it whole before it can read it,
    /// and then the initial values run.
    pub(crate) fn enter_frame_block(
        &mut self,
        b: &mut ProcessBuilder,
        decls: &[ast::NetVarDecl],
        stmts: &[ast::Stmt],
    ) {
        if !self.frame_restarts.is_empty() {
            for d in decls {
                for n in d.names.iter().filter(|n| n.init.is_none()) {
                    let net = self.lookup_net_scoped(&crate::lexscope::Use::of(&n.name));
                    if net.is_some_and(|net| self.frame_restarts.contains(&net))
                        && !self.written_whole_first(decls, stmts, d, n)
                    {
                        self.default_auto_local(b, n);
                    }
                }
            }
        }
        self.emit_frame_local_inits(b, decls);
    }

    /// Is `n` written whole, by the statements and the calls they make, before the block can read it?
    fn written_whole_first(
        &mut self,
        decls: &[ast::NetVarDecl],
        stmts: &[ast::Stmt],
        d: &ast::NetVarDecl,
        n: &ast::DeclName,
    ) -> bool {
        let elements = self.fixed_elem_bounds(n);
        // The walk counts the bits of selects from 0: the width says something for a range that ends
        // at 0 alone.
        let width = if respell::from_zero(d.dtype.range.as_ref()) {
            self.decl_bit_width(d, n)
        } else {
            None
        };
        let writes = |callee: &ast::HierPath, args: &[ast::Expr], name: &str| {
            self.call_out_actual_writes(callee, args, name)
        };
        !reads_before_write_by(decls, stmts, n, &writes, (elements, width))
    }
}
