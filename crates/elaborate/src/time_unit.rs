//! The TIME UNIT a piece of source is counted in (IEEE 1800-2017 §3.14.2): the unit of
//! the module, program, package or interface that DECLARES it, not of the one that runs it.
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

use super::*;

/// Do two scopes of a design differ in time unit or precision?
pub(crate) fn scopes_differ(units: &BTreeMap<String, i8>, precs: &BTreeMap<String, i8>) -> bool {
    let mut pairs = units.iter().map(|(n, u)| (*u, precs.get(n).copied()));
    let first = pairs.next();
    pairs.any(|p| Some(p) != first)
}

impl Elaborator<'_> {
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
