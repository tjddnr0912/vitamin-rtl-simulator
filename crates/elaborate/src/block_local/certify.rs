//! §5.2 Q-LEXWALK's debug-only certifies: for every process and subroutine body of an instance's
//! module (enumerated by production's own `for_each_proc` / `for_each_subroutine_body`), the record
//! `lexscope::BodyDecls` is built and
//!   C-COLL x4 — each of the four lexical collectors, called here with arguments under which it
//!     keeps every declaration its descent meets, returns a view of the record, in order and by
//!     value ;
//!   C-DECLS — the record holds the declarators and carriers a derive-serde count of the same body
//!     (`decl_count`) meets.
//! A `false` is a panic with a constant message and the label (certify, enumerator, body ordinal,
//! body span). The driver takes no `self`: it reads no Elaborator state and writes none. Called
//! only under `cfg!(debug_assertions) && !self.had_error` (instance.rs, iface_inst.rs).
//!
//! §5.2 Q-SCOPEBIND B1-0 adds the same certifies on the package bodies a compute call is given
//! (`extra`) and on the body the on-demand feed adds (`fed`), and PA on the scoped set each compute
//! call returns (`certify_scoped_set`).

use super::*;
use crate::block_local_class::{for_each_proc, for_each_subroutine_body};
use crate::lexscope::BodyDecls;

impl Elaborator<'_> {
    /// Certify every process and subroutine body of `module` (see the module doc).
    pub(crate) fn certify_body_decls(module: &ast::ModuleDecl) {
        let mut ordinal = 0usize;
        for_each_proc(&module.body, &mut |p, _| {
            Self::certify_body(&p.body, "proc", ordinal);
            ordinal += 1;
        });
        let mut ordinal = 0usize;
        for_each_subroutine_body(&module.body, &mut |body, _| {
            Self::certify_body(body, "subroutine", ordinal);
            ordinal += 1;
        });
    }

    /// PA: every name the scoped set `map` gives a carrier (keyed by the carrier's span lo) has a
    /// row of that lo in the gather the same compute call returned (PA-C), and for each such row
    /// (lo, hi) a body the call was given declares the name on a carrier of that span (PA-R). The
    /// bodies are enumerated as the gather's feed enumerates them: the module's processes, its
    /// subroutines, then `refs`.
    pub(crate) fn certify_scoped_set(
        module: &ast::ModuleDecl,
        refs: &[&ast::Stmt],
        map: &BTreeMap<u32, std::collections::BTreeSet<String>>,
        gather: &ScopedGather,
    ) {
        let mut need: Vec<(&str, u32, u32, bool)> = Vec::new();
        for (lo, names) in map {
            for name in names {
                let before = need.len();
                for row in gather.per_name.get(name).into_iter().flatten() {
                    if row.0 == *lo {
                        need.push((name.as_str(), row.0, row.1, false));
                    }
                }
                assert!(
                    need.len() > before,
                    "Q-SCOPEBIND certify failed: PA-C (scoped carrier at {lo}: a name with no gather row)"
                );
            }
        }
        let mut mark = |body: &ast::Stmt| {
            let rec = BodyDecls::of(body);
            for n in need.iter_mut().filter(|n| !n.3) {
                n.3 = rec.declares_on(n.0, n.1, n.2);
            }
        };
        for_each_proc(&module.body, &mut |p, _| mark(&p.body));
        for_each_subroutine_body(&module.body, &mut |body, _| mark(body));
        for body in refs {
            mark(body);
        }
        for (_, lo, hi, met) in &need {
            assert!(
                *met,
                "Q-SCOPEBIND certify failed: PA-R (scoped carrier {lo}..{hi}: no body declares the name there)"
            );
        }
    }

    /// The five certifies on one body.
    pub(crate) fn certify_body(body: &ast::Stmt, enumerator: &str, ordinal: usize) {
        let rec = BodyDecls::of(body);
        let label = |certify: &str| {
            let sp = body.span();
            format!(
                "{certify} ({enumerator} body #{ordinal}, span {}..{})",
                sp.lo, sp.hi
            )
        };
        let mut spanned = Vec::new();
        collect_block_local_decls_spanned(body, &mut Vec::new(), &mut spanned);
        let mut nested = Vec::new();
        gather_nested_block_locals(body, false, &mut nested);
        let empty: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut auto = BTreeMap::new();
        Self::gather_auto_block_locals(body, &empty, true, &mut auto);
        let auto_rows: Vec<(&str, u32, u32)> = auto
            .iter()
            .flat_map(|(n, v)| v.iter().map(move |(lo, hi, _)| (n.as_str(), *lo, *hi)))
            .collect();
        let mut scopes = Vec::new();
        crate::pkg_scoped_frames::decl_scopes(body, &mut scopes);
        let (rows, carriers) = decl_count::count_decls(body);
        assert!(
            rec.agrees_spanned(&spanned),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL spanned")
        );
        assert!(
            rec.agrees_nested(&nested),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL nested")
        );
        assert!(
            rec.agrees_auto(&auto_rows),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL auto")
        );
        assert!(
            rec.agrees_scopes(&scopes),
            "Q-LEXWALK certify failed: {}",
            label("C-COLL scopes")
        );
        assert!(
            rec.agrees_total(&rows, &carriers),
            "Q-LEXWALK certify failed: {}",
            label("C-DECLS")
        );
    }
}
