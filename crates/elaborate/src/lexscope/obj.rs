//! §5.2 Q-NETBIND U1: the scope object records beside the text interner. An object is keyed by
//! (parent object, scope text id, kind class) -- the kind class is the interner's own projection
//! (`Scopes::intern`'s `kind_read` and the segment kind), so two objects of one text split exactly
//! where EA1 marks a scope ambiguous: a parent disagreement (`mid \a ()` child `b` + `leaf \a.b ()`)
//! or a same-parent kind disagreement (a generate block `g` and an instance-array element `g[0]`,
//! both `top.g[0]`). A label object (a generate-for label, an instance array's name) has no scope
//! text: it is keyed by (parent object, name) and holds the index set its iterations / elements
//! added (empty for a 0-trip loop, IEEE 1800-2017 27.4). Records only: nothing outside the drain
//! reads an object (U1 is output-neutral). The key probe is a per-text chain (no hash): a text holds
//! one object on every design without a collision.
//!
//! NOT PROMISED: one object per IEEE 1800-2017 scope. The key is (parent object, PRE's scope text,
//! class), so an object is as split or as merged as the text the elaborator forms:
//! - 27.6: an unnamed generate block is named `genblk<n>` even where an explicit `genblk<n>`
//!   exists (IEEE: `genblk0<n>`), so the two blocks are one object (cells k1_genblk27_6,
//!   k2_genblk_loop27_6, k3_genblk_silent ; filed F-G276 to U3 HIER).
//! - 13.3: an inlined task's locals scope `$itask$..` stands in the scope that declares the task, but
//!   it is one object per calling scope where the task has variables of the call, and a package's or a
//!   `$unit`'s task has it under each CALL SITE's scope (cells k12_task_sites, k13_task_static ;
//!   U4 RTN's input).
//! - a construct the elaborator refuses records nothing (cell k7_iface_nest).

use super::{Atom, ScopeId, ScopeKind, SegKind};

/// One scope or label object (private to lexscope).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ObjId(u32);

/// The root object (the empty scope's), parent of definitions, packages and root instances.
pub(super) const ROOT: ObjId = ObjId(0);

/// The root object's key class (no kind read: the root is never opened, only re-entered).
const ROOT_CLASS: u8 = 3 << 3;

/// No object (a chain end).
const NIL: u32 = u32::MAX;

struct Obj {
    /// The scope text's id ; `None` for a label object.
    text: Option<ScopeId>,
    parent: ObjId,
    /// The key class (`class`) ; 0 for a label object.
    class: u8,
    /// A label object's own name (empty for a scope object).
    name: Atom,
    /// An instance object's definition name (IEEE 1800-2017 23.8 b).
    def: Option<Atom>,
    /// The label an iteration / element object belongs to.
    label: Option<ObjId>,
    /// A label object's index set, ascending, each once.
    idx: Vec<i64>,
    /// The next object of the same text (scope objects) / the next label of the same parent.
    next: u32,
    /// The first label object under this one.
    first_label: u32,
}

/// The kind class of a scope object's key: what a record answer reads of a scope's kind
/// (`walk_continues`, GenSingleton, FrameRoutine: `Scopes::intern`'s `kind_read`) and the segment's
/// producer kind.
pub(super) fn class(kind: ScopeKind, seg: SegKind) -> u8 {
    let k = u8::from(kind.walk_continues())
        | (u8::from(matches!(kind, ScopeKind::GenSingleton)) << 1)
        | (u8::from(matches!(kind, ScopeKind::FrameRoutine)) << 2);
    let s = match seg {
        SegKind::Atom => 0u8,
        SegKind::GenIdx => 1,
        SegKind::Mint => 2,
        SegKind::NoRec => 3,
    };
    k | (s << 3)
}

/// The object store.
pub(super) struct Objs {
    objs: Vec<Obj>,
    /// Per scope text id: the first object of that text (`NIL`: none).
    first_of_text: Vec<u32>,
}

impl ObjId {
    /// The id's number (the frame record's key, `decl.rs`).
    #[allow(dead_code)] // read by the debug record only (frame_dual.rs)
    pub(super) fn raw(self) -> u32 {
        self.0
    }
}

#[allow(dead_code)] // read by the debug record only (name_dual.rs)
impl Objs {
    /// The object around `o` (`None` at the root).
    pub(super) fn parent_of(&self, o: ObjId) -> Option<ObjId> {
        if o == ROOT {
            return None;
        }
        self.objs.get(o.0 as usize).map(|x| x.parent)
    }
    /// The scope text's id of object number `o` (the root's for a label object).
    pub(super) fn text_of(&self, o: u32) -> u32 {
        let t = self.objs.get(o as usize).and_then(|x| x.text.as_ref());
        t.map_or(0, |t| t.0)
    }
}

impl Objs {
    /// The store holding only the root object (text id 0, the empty scope).
    pub(super) fn new() -> Objs {
        let mut o = Objs {
            objs: Vec::new(),
            first_of_text: Vec::new(),
        };
        o.objs.push(Obj {
            text: Some(ScopeId(0)),
            parent: ROOT,
            class: ROOT_CLASS,
            name: Atom(String::new()),
            def: None,
            label: None,
            idx: Vec::new(),
            next: NIL,
            first_label: NIL,
        });
        o.first_of_text.push(0);
        o
    }

    /// The object (parent, text, class), found or opened ; `def` is recorded on it (an instance's
    /// definition name) unless it holds one.
    pub(super) fn obj_open(
        &mut self,
        parent: ObjId,
        text: &ScopeId,
        class: u8,
        def: Option<&str>,
    ) -> ObjId {
        let t = text.0 as usize;
        if self.first_of_text.len() <= t {
            self.first_of_text.resize(t + 1, NIL);
        }
        let mut at = self.first_of_text[t];
        let mut last = NIL;
        while at != NIL {
            let o = &mut self.objs[at as usize];
            if o.parent == parent && o.class == class {
                if let (None, Some(d)) = (&o.def, def) {
                    o.def = Some(Atom(d.to_string()));
                }
                return ObjId(at);
            }
            last = at;
            at = o.next;
        }
        let id = self.objs.len() as u32;
        self.objs.push(Obj {
            text: Some(text.clone()),
            parent,
            class,
            name: Atom(String::new()),
            def: def.map(|d| Atom(d.to_string())),
            label: None,
            idx: Vec::new(),
            next: NIL,
            first_label: NIL,
        });
        if last == NIL {
            self.first_of_text[t] = id;
        } else {
            self.objs[last as usize].next = id;
        }
        ObjId(id)
    }

    /// The label object `name` under `parent`, found or opened.
    pub(super) fn label_obj_open(&mut self, parent: ObjId, name: &str) -> ObjId {
        let mut at = self.objs[parent.0 as usize].first_label;
        let mut last = NIL;
        while at != NIL {
            let o = &self.objs[at as usize];
            if o.name.0 == name {
                return ObjId(at);
            }
            last = at;
            at = o.next;
        }
        let id = self.objs.len() as u32;
        self.objs.push(Obj {
            text: None,
            parent,
            class: 0,
            name: Atom(name.to_string()),
            def: None,
            label: None,
            idx: Vec::new(),
            next: NIL,
            first_label: NIL,
        });
        if last == NIL {
            self.objs[parent.0 as usize].first_label = id;
        } else {
            self.objs[last as usize].next = id;
        }
        ObjId(id)
    }

    /// Object `o` is the iteration / element `idx` of label `lab` (the index joins the label's set).
    pub(super) fn attach(&mut self, o: ObjId, lab: ObjId, idx: i64) {
        self.objs[o.0 as usize].label = Some(lab);
        let set = &mut self.objs[lab.0 as usize].idx;
        if let Err(p) = set.binary_search(&idx) {
            set.insert(p, idx);
        }
    }

    /// The drain's plain data (`names`: the interner's texts).
    pub(super) fn out(&self, names: &[String]) -> crate::escatom::ObjOut {
        let text_of = |o: &Obj| -> String {
            match &o.text {
                Some(t) => names[t.0 as usize].clone(),
                None => {
                    let p = &self.objs[o.parent.0 as usize];
                    let pt = p.text.as_ref().map(|t| names[t.0 as usize].as_str());
                    match pt {
                        Some("") | None => o.name.0.clone(),
                        Some(pt) => format!("{pt}.{}", o.name.0),
                    }
                }
            }
        };
        let mut multi = Vec::new();
        for (t, first) in self.first_of_text.iter().enumerate() {
            let mut n = 0u32;
            let mut at = *first;
            while at != NIL {
                n += 1;
                at = self.objs[at as usize].next;
            }
            if n > 1 {
                multi.push((names[t].clone(), n));
            }
        }
        let mut labels = Vec::new();
        let mut defs = Vec::new();
        for o in &self.objs {
            if o.text.is_none() {
                labels.push((text_of(o), o.idx.clone()));
            } else if let Some(d) = &o.def {
                defs.push((text_of(o), d.0.clone()));
            }
        }
        multi.sort();
        labels.sort();
        defs.sort();
        crate::escatom::ObjOut {
            objs: self.objs.len() as u32,
            multi,
            labels,
            defs,
        }
    }
}
