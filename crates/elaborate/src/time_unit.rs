//! The TIME UNIT a piece of source is counted in (IEEE 1800-2017 §3.14.2): the unit of
//! the module, program, package or interface that DECLARES it, not of the one that runs it.
//! A file-scope `bind` has none: its actuals are counted in the target instance's unit. A
//! class of the compilation unit is counted in that scope's (`enter_unit_scope`).
//!
//! The engine scales a `#delay`, `$time` / `$stime` / `$realtime` and `%t` by one pair of
//! multipliers per PROCESS. That is the declaring scope's pair for everything a process
//! says itself. A routine's body is another matter: it runs in whatever process calls it,
//! and a framed body is shared by callers of several units. So every construct lowered
//! inside a routine body carries its own pair:
//!
//! * `$time` / `$stime` / `$realtime`: the multiplier is the call's one operand
//!   ([`Elaborator::push_expr`] adds it, the source form has none);
//! * a delay amount and a `$sformatf`: a row of `expr_units`, by ExprId;
//! * a system task, for the `%t` it prints: a row of `stmt_units`, by StmtId.
//!
//! A design in which every scope has the same unit and precision needs none of it, and
//! gets none: its IR and its tables are what they would be without this module.
//!
//! A package or interface with no unit of its own (no `` `timescale `` before it) and the
//! compilation-unit scope are NOT in the unit map: their routines are lowered in the
//! importing scope's unit. The default unit is implementation-specific (§3.14.2.3).
//!
//! One kind of design has no unit of its own for any package, interface or class: one that
//! uses a time literal as a value in one of them ([`scopes_use_time_literals`]). Such a
//! literal folds to a whole number of units (`const_eval_in_scope`), so in the scope's own
//! unit `HALF = 5ns / 2` is 2, `100ns / HALF` 50 for 40, and a literal finer than the unit
//! none. Counted in global ticks, or in the unit of the module that calls, the ratio is right
//! more often, and `#(p::HALF)` in a module is not (§5.8 wants the real 2.5). A literal that
//! is a whole delay value (`#5ns`) is scaled exactly and does not count.

use super::*;
use hdl_ast::number::{UseWalk, Visit};

/// Do two scopes of a design differ in time unit or precision?
pub(crate) fn scopes_differ(units: &BTreeMap<String, i8>, precs: &BTreeMap<String, i8>) -> bool {
    let mut pairs = units.iter().map(|(n, u)| (*u, precs.get(n).copied()));
    let first = pairs.next();
    pairs.any(|p| Some(p) != first)
}

/// Is a time literal used as a value anywhere in a package, an interface or a class?
pub(crate) fn scopes_use_time_literals(unit: &mut ast::SourceUnit) -> bool {
    struct Found(bool);
    impl Visit for Found {
        fn ident(&mut self, _: &mut ast::Ident) {}
        fn time_lit(&mut self) {
            self.0 = true;
        }
    }
    let mut found = Found(false);
    for it in &mut unit.items {
        match it {
            ast::TopItem::Module(m) => (m.body.iter_mut())
                .filter(|i| matches!(i, ast::ModuleItem::Class(_)))
                .for_each(|i| i.walk_ids(&mut found)),
            it => it.walk_ids(&mut found),
        }
    }
    found.0
}

impl Elaborator<'_> {
    /// Take the unit from every package, interface and class: a package's constant and a class
    /// method count in global ticks, the rest in the unit of the module that uses it, and the
    /// tick is the finest precision of the modules alone.
    pub(crate) fn count_as_ticks(&mut self, unit: &ast::SourceUnit) {
        let mut cus: BTreeMap<u32, bool> = BTreeMap::new();
        for it in &unit.items {
            let (m, module) = match it {
                ast::TopItem::Module(m) => (m, true),
                ast::TopItem::Interface(m) | ast::TopItem::Package(m) => (m, false),
                _ => continue,
            };
            let n = &m.name.name;
            *(cus.entry(self.mod_cu.get(n).copied().unwrap_or(0))).or_default() |= module;
            if !module {
                self.mod_unit_exp.remove(n);
                self.mod_prec_exp.remove(n);
            }
        }
        // A compilation unit without a module has the default precision, 1 ns.
        let default = (cus.values().any(|m| !m)).then_some(-9);
        let precs = self.mod_prec_exp.values().copied().chain(default);
        self.global_prec_exp = precs.min().unwrap_or(-9);
        (self.cur_time_mult, self.cur_prec_mult) = (1, 1);
        self.units_differ = false;
        self.scopes_in_ticks = true;
    }

    /// What no design element encloses, and a package with no unit, is lowered counting in
    /// the finest precision of the MODULES: the global tick, unless a package or an
    /// interface is finer still.
    pub(crate) fn enter_unit_scope(&mut self, unit: &ast::SourceUnit) {
        let finest = unit.items.iter().filter_map(|it| match it {
            ast::TopItem::Module(m) => self.mod_prec_exp.get(&m.name.name).copied(),
            _ => None,
        });
        let up = finest.min().map_or(0, |p| p - self.global_prec_exp).max(0) as u32;
        (self.cur_time_mult, self.cur_prec_mult) = (10u64.pow(up.min(18)), 10u64.pow(up.min(18)));
    }

    /// Count in the unit of the design element `name` from here on; a name with no unit of
    /// its own changes nothing. The pair returned goes back through [`Self::restore_unit`].
    pub(crate) fn swap_unit(&mut self, name: &str) -> (u64, u64) {
        let saved = (self.cur_time_mult, self.cur_prec_mult);
        if self.mod_unit_exp.contains_key(name) {
            self.cur_time_mult = self.module_mult(name);
            self.cur_prec_mult = self.module_prec_mult(name);
        }
        saved
    }

    pub(crate) fn restore_unit(&mut self, saved: (u64, u64)) {
        (self.cur_time_mult, self.cur_prec_mult) = saved;
    }

    /// The pair a construct lowered here must carry, `None` where the process's own holds.
    pub(crate) fn carried_unit(&self) -> Option<(u64, u64)> {
        (self.units_differ && self.rtn_unit_depth > 0)
            .then_some((self.cur_time_mult, self.cur_prec_mult))
    }

    /// Give the delay amount `id` its row. An amount that is a formal's read is shared by
    /// the delays of one inlined body only, all in one unit.
    pub(crate) fn note_delay_unit(&mut self, id: u32) -> u32 {
        if let Some(unit) = self.carried_unit() {
            self.expr_units.insert(id, unit);
        }
        id
    }

    /// The operand that makes a clock read count in the carried unit.
    pub(crate) fn clock_unit_operand(&mut self, e: &mut ir::Expr) {
        let ir::Expr::SysFunc {
            which: ir::SysFuncId::Time | ir::SysFuncId::Stime | ir::SysFuncId::Realtime,
            args,
        } = e
        else {
            return;
        };
        if let (true, Some((mult, _))) = (args.is_empty(), self.carried_unit()) {
            args.push(self.const_u64_expr(mult));
        }
    }
}
