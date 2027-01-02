//! The undo lanes U1-U8 (table in the head note of `bound/mod.rs`): the restores moved
//! verbatim from `params.rs` and `decl_scope.rs`, the instance-array prepass's
//! whole-map snapshot (U3, SIDE8), and the `match prev` put-backs the lanes spelled.

use crate::decl_scope::DeclKept;
use crate::*;

/// U3 (SIDE8): every map but `params`, cloned whole before the instance-array prepass
/// binds a child's header at the parent's prefix, and put back after it.
pub(crate) type SideSnap = (
    Keyed<ir::ConstVal>,
    Keyed<DeclRange>,
    Keyed<DeclRange>,
    Keyed<String>,
    Keyed<f64>,
    Keyed<(u32, bool)>,
    Keyed<i64>,
    Keyed<TypeMark>,
);

/// The declared range of a genvar (IEEE 1800-2017 27.4: a signed 32-bit integer).
pub(crate) const GENVAR_RANGE: DeclRange = (0, 32, false);

/// Everything the maps hold at one key: the constant that stands there. What binds a name for a time at
/// the key of a scope that is not its own (a loop's genvar, an enum label of a routine's body) takes the
/// whole entry out and gives the whole entry back. Of the mark `param_type_guessed` the guess is not given
/// back, as after every rebind: without it a size cast of the constant is lowered by its type.
#[derive(Clone, Default)]
pub(crate) struct ConstAt {
    value: Option<i64>,
    range: Option<DeclRange>,
    hier_range: Option<DeclRange>,
    meta: Option<(u32, bool)>,
    real: Option<f64>,
    string: Option<String>,
    wide: Option<ir::ConstVal>,
    array: Option<Vec<i64>>,
    array_meta: Option<crate::ArrayConstMeta>,
    mark: TypeMark,
}

impl ConstAt {
    /// A genvar with the value `v`, over `self`. Its width is a declared fact, and it hides a real
    /// constant ; a string and a > 64-bit constant stay in place under it.
    pub(crate) fn genvar_over(&self, v: i64) -> Self {
        ConstAt {
            value: Some(v),
            range: Some(GENVAR_RANGE),
            hier_range: Some(GENVAR_RANGE),
            meta: Some((32, true)),
            string: self.string.clone(),
            wide: self.wide.clone(),
            ..Self::default()
        }
    }
}

impl Elaborator<'_> {
    /// Take the constant at `k` out of the maps.
    pub(crate) fn take_const_at(&mut self, k: &NewKey) -> ConstAt {
        let mark = self.param_type_guessed.w().remove_new(k);
        ConstAt {
            mark: TypeMark {
                guess: false,
                ..mark.unwrap_or_default()
            },
            value: self.params.w().remove_new(k),
            range: self.param_range.w().remove_new(k),
            hier_range: self.hier_param_range.w().remove_new(k),
            meta: self.clear_meta(k),
            real: self.clear_real(k),
            string: self.str_param_raw.w().remove_new(k),
            wide: self.clear_wide_raw(k),
            array: self.array_const_vals.remove_new(k),
            array_meta: self.array_const_meta.remove_new(k),
        }
    }

    /// Put `c` at `k`, which [`Self::take_const_at`] left empty.
    pub(crate) fn put_const_at(&mut self, k: &NewKey, c: ConstAt) {
        if let Some(v) = c.value {
            self.params.w().insert_new(k.clone(), v);
        }
        if let Some(r) = c.range {
            self.param_range.w().insert_new(k.clone(), r);
        }
        if let Some(r) = c.hier_range {
            self.hier_param_range.w().insert_new(k.clone(), r);
        }
        if let Some(m) = c.meta {
            self.set_meta(k.clone(), m);
        }
        if let Some(r) = c.real {
            self.real_param_val.w().insert_new(k.clone(), r);
        }
        if let Some(t) = c.string {
            self.set_str(k.clone(), t);
        }
        if let Some(w) = c.wide {
            self.set_wide_raw(k.clone(), w);
        }
        if let Some(a) = c.array {
            self.array_const_vals.insert_new(k.clone(), a);
        }
        if let Some(m) = c.array_meta {
            self.array_const_meta.insert_new(k.clone(), m);
        }
        if c.mark != TypeMark::default() {
            self.mark_guessed(k.clone(), c.mark);
        }
    }

    /// U2: the constants that a routine's body labels stood over, the last taken first.
    pub(crate) fn put_consts_back(&mut self, taken: Vec<(NewKey, ConstAt)>) {
        for (k, c) in taken.into_iter().rev() {
            self.take_const_at(&k);
            self.put_const_at(&k, c);
        }
    }

    /// Restore the param map to the snapshot taken before this instance bound its
    /// params (so sibling instances of the same module re-bind cleanly).
    pub(crate) fn restore_params(&mut self, saved: Vec<(NewKey, Option<i64>)>) {
        for (k, prev) in saved.into_iter().rev() {
            // Through the funnel in both directions: the scope being unwound is dead,
            // and a range left behind for one of its keys would outlive the value it
            // describes.
            match prev {
                Some(v) => {
                    self.bind_param_value(k, v);
                }
                None => {
                    self.unbind_param(&k);
                }
            }
        }
    }

    /// Re-install the kept bindings after the unwind. Only `decl_probe_key` reads
    /// them: a module or generate prefix never starts with `$pkg$`, the outward walk
    /// stops at an instance boundary, and the one whole-map use of these tables (the
    /// instance-array prepass's clone and restore) puts them back verbatim.
    pub(crate) fn decl_keep_restore(&mut self, kept: Vec<DeclKept>) {
        for k in kept {
            if let Some(v) = k.value {
                self.params.w().insert_new(k.key.clone(), v);
            }
            if let Some(m) = k.meta {
                self.param_meta.w().insert_new(k.key.clone(), m);
            }
            if let Some(r) = k.real {
                self.real_param_val.w().insert_new(k.key.clone(), r);
            }
            if let Some(s) = k.string {
                self.str_param_raw.w().insert_new(k.key.clone(), s);
            }
            if let Some(w) = k.wide {
                self.wide_param_bits.w().insert_new(k.key.clone(), w);
            }
            if let Some(r) = k.range {
                self.param_range.w().insert_new(k.key, r);
            }
        }
    }

    /// U3: the eight maps the prepass puts back, in SIDE8's order.
    pub(crate) fn side_snapshot(&self) -> SideSnap {
        (
            self.wide_param_bits.snapshot(),
            self.param_range.snapshot(),
            self.hier_param_range.snapshot(),
            self.str_param_raw.snapshot(),
            self.real_param_val.snapshot(),
            self.param_meta.snapshot(),
            self.hier_params.snapshot(),
            self.param_type_guessed.snapshot(),
        )
    }

    /// U3: whole-map put-back of [`Self::side_snapshot`] (assigned in the same order).
    pub(crate) fn side_restore(&mut self, side: SideSnap) {
        (
            *self.wide_param_bits.w(),
            *self.param_range.w(),
            *self.hier_param_range.w(),
            *self.str_param_raw.w(),
            *self.real_param_val.w(),
            *self.param_meta.w(),
            *self.hier_params.w(),
            *self.param_type_guessed.w(),
        ) = side;
    }

    /// `param_meta` put back: `Some` re-inserts, `None` removes (U7, U8).
    pub(crate) fn put_back_meta(&mut self, k: NewKey, prev: Option<(u32, bool)>) {
        match prev {
            Some(m) => {
                self.param_meta.w().insert_new(k, m);
            }
            None => {
                self.param_meta.w().remove_new(&k);
            }
        }
    }

    /// `param_range` put back without the hierarchical twin (U7).
    pub(crate) fn put_back_range_raw(&mut self, k: NewKey, prev: Option<DeclRange>) {
        match prev {
            Some(r) => {
                self.param_range.w().insert_new(k, r);
            }
            None => {
                self.param_range.w().remove_new(&k);
            }
        }
    }

    /// `real_param_val` put back (U7).
    pub(crate) fn put_back_real(&mut self, k: NewKey, prev: Option<f64>) {
        match prev {
            Some(v) => {
                self.real_param_val.w().insert_new(k, v);
            }
            None => {
                self.real_param_val.w().remove_new(&k);
            }
        }
    }

    /// `str_param_raw` put back (U7).
    pub(crate) fn put_back_str(&mut self, k: NewKey, prev: Option<String>) {
        match prev {
            Some(v) => {
                self.str_param_raw.w().insert_new(k, v);
            }
            None => {
                self.str_param_raw.w().remove_new(&k);
            }
        }
    }

    /// `wide_param_bits` put back (U7).
    pub(crate) fn put_back_wide(&mut self, k: NewKey, prev: Option<ir::ConstVal>) {
        match prev {
            Some(cv) => {
                self.wide_param_bits.w().insert_new(k, cv);
            }
            None => {
                self.wide_param_bits.w().remove_new(&k);
            }
        }
    }
}
