//! §2 Scoping (subroutine block-locals): frame-slot reservation for a subroutine's
//! `begin…end` block-locals — split out of `frames_reserve.rs`, which is over the
//! 1000-line policy already.
//!
//! The one thing this file exists to get right: a block-local's frame slot is found by
//! its bare name under the current scope (`self.lex.at_cur(&decl.name.name)` probing
//! `self.symbols`, `reserve_block_local_decl`), so under one per-subroutine scope two
//! same-named sibling block-locals would coalesce onto ONE slot. They are reserved under
//! the declaring block's `$blk$<lo>` segment instead
//! — the same segments the Logic-phase `Stmt::Block` arm (`stmt_main.rs`) lowers the
//! block body in, reproduced by `block_local_scope_prefix` from the span chain
//! `collect_block_local_decls_spanned` carries.

use super::*;

impl Elaborator<'_> {
    pub(crate) fn reserve_frame_block_locals(
        &mut self,
        view: &crate::block_local::RoutineView,
        base_net: u32,
    ) -> u64 {
        let body = view.body;
        let mut decls = Vec::new();
        crate::block_local::collect_block_local_decls_spanned(body, &mut Vec::new(), &mut decls);
        // §5.2 row 72: a declaration under a timing control is refused
        // (`block_local/timed_task.rs`); it is still reserved, so its uses resolve and the
        // refusal is the one diagnostic.
        let timed = crate::block_local::timing_nested_decls(body);
        let mut auto_override = 0u64;
        for (chain, d) in &decls {
            // §2 Scoping (subroutine block-locals): a decl whose declaring block earned a
            // `$blk$` segment is reserved UNDER that segment, so two same-named sibling
            // block-locals stop coalescing onto one frame slot. A decl with no segment
            // takes the `None` arm, which is the pre-existing code verbatim.
            match self.block_local_scope_prefix(chain, d) {
                Some(seg) => {
                    let bits = self.with_scope_chain(&seg, |s| {
                        s.refuse_timing_block_local_hazard(view, &timed, d);
                        s.reserve_block_local_decl(d, base_net)
                    });
                    auto_override |= bits;
                }
                None => {
                    self.refuse_timing_block_local_hazard(view, &timed, d);
                    auto_override |= self.reserve_block_local_decl(d, base_net)
                }
            }
        }
        auto_override
    }

    /// One block-local declaration's frame slots, reserved under the CURRENT prefix.
    /// Returns the `automatic`-override bits for the slots it added.
    fn reserve_block_local_decl(&mut self, d: &ast::NetVarDecl, base_net: u32) -> u64 {
        let mut auto_override = 0u64;
        for decl in &d.names {
            if self.respell.no_slot(&decl.name) {
                continue;
            }
            let fq = self.lex.at_cur(&decl.name.name);
            if let Some(&existing) = self.symbols.get_at(&fq) {
                // EXT2-H guard: a block-local UNPACKED ARRAY that shadows a
                // same-named outer scalar coalesces onto that (shape-blind) net —
                // mark the coalesced net so an element write `y[k]=v` stays loud,
                // not a silent scalar bit-write.
                if !decl.unpacked.is_empty() {
                    self.frame_array_local
                        .insert(existing, decl.name.name.clone());
                }
                self.frame_coalesce(&Decl::of(&decl.name));
                continue; // coalesce with an already-reserved formal/local
            }
            let slot = self.nets.len() as u32 - base_net;
            self.reserve_frame_local_decl(
                &decl.name.name,
                &Decl::of(&decl.name),
                d,
                &decl.unpacked,
            );
            if d.lifetime == Some(true) && slot < 64 {
                auto_override |= 1u64 << slot;
            }
        }
        auto_override
    }
}
