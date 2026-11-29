//! The second producer of §5.2 Q-LEXWALK's C-DECLS: a counting `serde::Serializer` run over a
//! body's derive-generated `Serialize` impl. It is not the record's descent: serde_derive's
//! traversal is generated from the type definitions and enters EVERY field, element and variant
//! payload (no key is skipped), so a statement or a declaration under a field the record's
//! descent does not enter is still met here.
//!
//! It counts STRUCTS named `NetVarDecl` / `DeclName` and the struct VARIANTS `Stmt::Block` /
//! `Stmt::Fork`, by the names serde hands it. Per declarator: its name (the `name` field of the
//! `Ident` that is `DeclName.name`), its `DeclName.span` (the key `span` at `DeclName`'s own depth,
//! not the `Ident`'s), and its carrier ; per carrier: its own `span` (serialized after its
//! `decls` / `stmts`, so chains are resolved when the traversal ends) and its parent carrier.

use super::*;
use serde::ser::{self, Serialize};

/// Count the declarators and carriers of `body`: (declarator name, `DeclName.span` lo, hi, the chain
/// key of its carrier) per declarator, and the chain key of every carrier ; a chain key is (fork,
/// lo, hi) per carrier, root first.
#[allow(clippy::type_complexity)] // two lists, one caller ; an alias would hide the `String` from H7's census
pub(crate) fn count_decls(body: &ast::Stmt) -> (Vec<(String, u32, u32, ChainKey)>, Vec<ChainKey>) {
    let mut c = Counter::default();
    body.serialize(&mut c).expect("the counter does not fail");
    let key = |mut ix: Option<usize>| -> ChainKey {
        let mut k = Vec::new();
        while let Some(i) = ix {
            let (fork, span, parent) = &c.carriers[i];
            let (lo, hi) = span.expect("a carrier's span is serialized");
            k.push((*fork, lo, hi));
            ix = *parent;
        }
        k.reverse();
        k
    };
    let rows = c
        .rows
        .iter()
        .map(|(name, span, carrier)| {
            let (lo, hi) = span.expect("a declarator's span is serialized");
            (name.clone(), lo, hi, key(*carrier))
        })
        .collect();
    let carriers = (0..c.carriers.len()).map(|i| key(Some(i))).collect();
    (rows, carriers)
}

/// A chain key: (fork, lo, hi) per carrier, root first.
type ChainKey = Vec<(bool, u32, u32)>;
/// A `Span` read as (lo, hi), once its `hi` is met.
type Lohi = Option<(u32, u32)>;

/// One compound frame of the traversal: the struct (or struct variant) it is, the field being
/// serialized, and the row / carrier it opened.
#[derive(Default)]
struct SerFrame {
    name: &'static str,
    key: &'static str,
    carrier: Option<usize>,
    row: Option<usize>,
}

#[derive(Default)]
struct Counter {
    frames: Vec<SerFrame>,
    /// (fork, own span, parent carrier)
    carriers: Vec<(bool, Lohi, Option<usize>)>,
    /// (name, `DeclName.span`, carrier)
    rows: Vec<(String, Lohi, Option<usize>)>,
    /// the `lo` of a `Span` being read, until its `hi`
    lo: Option<u32>,
}

#[derive(Debug)]
struct CountErr;
impl std::fmt::Display for CountErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("count error")
    }
}
impl std::error::Error for CountErr {}
impl ser::Error for CountErr {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        CountErr
    }
}

impl Counter {
    fn innermost_carrier(&self) -> Option<usize> {
        self.frames.iter().rev().find_map(|f| f.carrier)
    }
    /// The frame below the top, skipping sequence / option / tuple frames (named "").
    fn named_below(&self, depth: usize) -> Option<&SerFrame> {
        self.frames
            .iter()
            .rev()
            .filter(|f| !f.name.is_empty())
            .nth(depth)
    }
    fn open(&mut self, name: &'static str, fork: Option<bool>) {
        let mut f = SerFrame {
            name,
            ..SerFrame::default()
        };
        if let Some(fork) = fork {
            let parent = self.innermost_carrier();
            self.carriers.push((fork, None, parent));
            f.carrier = Some(self.carriers.len() - 1);
        }
        if name == "DeclName"
            && self
                .frames
                .iter()
                .rev()
                .find(|f| !f.name.is_empty())
                .is_some_and(|f| f.name == "NetVarDecl")
        {
            let carrier = self.innermost_carrier();
            self.rows.push((String::new(), None, carrier));
            f.row = Some(self.rows.len() - 1);
        }
        self.frames.push(f);
    }
    fn field<T: ?Sized + Serialize>(&mut self, key: &'static str, v: &T) -> Result<(), CountErr> {
        if let Some(top) = self.frames.last_mut() {
            top.key = key;
        }
        v.serialize(&mut *self)
    }
    fn str_leaf(&mut self, v: &str) {
        // the `name` of the `Ident` that is a `DeclName`'s `name`
        let (Some(top), Some(below)) = (self.named_below(0), self.named_below(1)) else {
            return;
        };
        if top.name == "Ident"
            && top.key == "name"
            && below.name == "DeclName"
            && below.key == "name"
        {
            if let Some(r) = below.row {
                self.rows[r].0 = v.to_string();
            }
        }
    }
    fn u32_leaf(&mut self, v: u32) {
        // the `lo` / `hi` of a `Span` that is the `span` field of a `DeclName` or a carrier
        let (Some(top), Some(below)) = (self.named_below(0), self.named_below(1)) else {
            return;
        };
        if top.name != "Span" || below.key != "span" {
            return;
        }
        let (row, carrier) = (below.row, below.carrier);
        let owner_is_decl = below.name == "DeclName";
        match top.key {
            "lo" => self.lo = Some(v),
            "hi" => {
                let lo = self.lo.take().expect("a Span's lo before its hi");
                if owner_is_decl {
                    if let Some(r) = row {
                        self.rows[r].1 = Some((lo, v));
                    }
                } else if let Some(c) = carrier {
                    self.carriers[c].1 = Some((lo, v));
                }
            }
            _ => {}
        }
    }
}

impl ser::Serializer for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    fn serialize_bool(self, _: bool) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i8(self, _: i8) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i16(self, _: i16) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i32(self, _: i32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i64(self, _: i64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_i128(self, _: i128) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u8(self, _: u8) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u16(self, _: u16) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u32(self, v: u32) -> Result<(), CountErr> {
        self.u32_leaf(v);
        Ok(())
    }
    fn serialize_u64(self, _: u64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_u128(self, _: u128) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_f32(self, _: f32) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_f64(self, _: f64) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_char(self, _: char) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_str(self, v: &str) -> Result<(), CountErr> {
        self.str_leaf(v);
        Ok(())
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_none(self) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
    ) -> Result<(), CountErr> {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        v.serialize(self)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, CountErr> {
        self.open("", None);
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, CountErr> {
        self.open("", None);
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, CountErr> {
        self.open("", None);
        Ok(self)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self, CountErr> {
        self.open("", None);
        Ok(self)
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, CountErr> {
        self.open("", None);
        Ok(self)
    }
    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Self, CountErr> {
        self.open(name, None);
        Ok(self)
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, CountErr> {
        let fork = match (name, variant) {
            ("Stmt", "Block") => Some(false),
            ("Stmt", "Fork") => Some(true),
            _ => None,
        };
        self.open(variant, fork);
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeTuple for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeTupleStruct for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeTupleVariant for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeMap for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), CountErr> {
        k.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), CountErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeStruct for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        self.field(key, v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
impl ser::SerializeStructVariant for &mut Counter {
    type Ok = ();
    type Error = CountErr;
    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        v: &T,
    ) -> Result<(), CountErr> {
        self.field(key, v)
    }
    fn end(self) -> Result<(), CountErr> {
        self.frames.pop();
        Ok(())
    }
}
