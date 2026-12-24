//! The variables a `fork` block declares itself, in an automatic task that runs in a frame.
//!
//! IEEE 1800-2017 9.3.2: each entry into the fork's scope initializes its variables, before the
//! fork starts a process.
//!
//! vita keeps ONE variable for every entry of the fork in one activation of the task, and for every
//! scope of the task that declares the name. So an entry gives it its initial value only where
//! nothing else can hold a value in it ([`started`]); elsewhere the declaration stays without
//! effect, with W3056.

use super::*;

/// The declarators (by offset) of the `fork` blocks of `task` that start where control enters the
/// fork: the name is declared once in the task, it is no unpacked array (its initial value is
/// refused in a frame's block, E3009), and no process of an entry before can still run. That is so
/// where the fork stands in no loop, or is a plain `join`. In a loop it needs an initial value: the
/// default of its type is not written again.
///
/// A fork in a process of a fork is refused (E3009) ; when it is not, a `join` in a loop that has
/// one, or stands in one, can overlap its next entry and must not be started here. A loop variable
/// needs no count: the parser gives each a name of its own.
pub(crate) fn started(task: &ast::TaskDef) -> BTreeSet<u32> {
    /// Every declarator of `s`, with whether it is a `fork` block's that may start.
    fn walk<'a>(s: &'a ast::Stmt, again: bool, out: &mut Vec<(&'a ast::DeclName, bool)>) {
        let (decls, fork) = match s {
            ast::Stmt::Block { decls, .. } => (&decls[..], None),
            ast::Stmt::Fork { decls, join, .. } => (&decls[..], Some(*join)),
            _ => (&[][..], None),
        };
        for n in decls.iter().flat_map(|d| &d.names) {
            let anew = fork == Some(ast::JoinKind::Join) && n.init.is_some();
            let starts = fork.is_some() && (!again || anew) && n.unpacked.is_empty();
            out.push((n, starts));
        }
        block_local::for_each_nested_stmt(s, |st, body| walk(st, again || body, out));
    }
    let mut decls = Vec::new();
    walk(&task.body, false, &mut decls);
    let mut names: Vec<&str> = decls.iter().map(|(n, _)| n.name.name.as_str()).collect();
    names.extend(task.ports.iter().map(|p| p.name.name.as_str()));
    let body = task.body_decls.iter().flat_map(|d| &d.names);
    names.extend(body.map(|n| n.name.name.as_str()));
    let once = |n: &str| names.iter().filter(|m| **m == n).count() == 1;
    let own = (decls.iter()).filter(|(n, starts)| *starts && once(&n.name.name));
    own.map(|(n, _)| n.name.span.lo).collect()
}

impl Elaborator<'_> {
    /// Start the variables of a `fork` block where control enters it, before its processes do.
    /// `false` where a declaration stays without effect.
    pub(crate) fn start_fork_locals(
        &mut self,
        b: &mut ProcessBuilder,
        decls: &[ast::NetVarDecl],
    ) -> bool {
        let mut all = true;
        for d in decls {
            let mut d = d.clone();
            let n = d.names.len();
            d.names
                .retain(|n| self.frame_fork_locals.contains(&n.name.span.lo));
            all &= d.names.len() == n;
            self.emit_frame_local_inits(b, std::slice::from_ref(&d));
        }
        all
    }
}
