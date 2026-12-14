//! Owner R8-3 (a), Q-NAMERES S1: a field marked `#[serde(skip)]` is not on the wire, so the
//! derived schema shape leaves it out — in every field position (struct named, struct
//! tuple, enum variant named, enum variant tuple) — and its type is not rendered or
//! registered (it needs no `SchemaShape`: `NoShape` below has none, so a derive that still
//! rendered it would not compile). Each pair below is a type with the skipped field and its
//! twin without it: their shapes must be equal. No tool oracle: serde's derive leaves a
//! skipped field out of `serialize_struct` / `serialize_tuple_struct` / the variant forms,
//! and postcard writes no length for a struct or tuple, so the twin's bytes are the wire.
use vita_artifact_derive::SchemaHash;
use vita_schema::SchemaShape;

#[allow(dead_code)]
#[derive(Default)]
pub struct NoShape(u32);

#[allow(dead_code)]
fn no_shape() -> NoShape {
    NoShape(7)
}

mod with {
    use super::*;

    #[derive(SchemaHash)]
    #[allow(dead_code)]
    pub struct Named {
        pub a: u32,
        #[serde(skip, default = "no_shape")]
        pub id: NoShape,
        pub b: Option<u8>,
    }

    #[derive(SchemaHash)]
    #[allow(dead_code)]
    pub struct Tuple(pub u32, #[serde(skip)] pub NoShape, pub u8);

    #[derive(SchemaHash)]
    #[allow(dead_code)]
    pub struct Newtype(pub u32, #[serde(skip)] pub NoShape);

    #[derive(SchemaHash)]
    #[allow(dead_code)]
    pub enum Variants {
        N {
            a: u32,
            #[serde(skip)]
            id: NoShape,
        },
        T(u8, #[serde(skip)] NoShape, bool),
        U,
    }
}

mod without {
    #[derive(vita_artifact_derive::SchemaHash)]
    #[allow(dead_code)]
    pub struct Named {
        pub a: u32,
        pub b: Option<u8>,
    }

    #[derive(vita_artifact_derive::SchemaHash)]
    #[allow(dead_code)]
    pub struct Tuple(pub u32, pub u8);

    #[derive(vita_artifact_derive::SchemaHash)]
    #[allow(dead_code)]
    pub struct Newtype(pub u32);

    #[derive(vita_artifact_derive::SchemaHash)]
    #[allow(dead_code)]
    pub enum Variants {
        N { a: u32 },
        T(u8, bool),
        U,
    }
}

#[test]
fn a_skipped_field_leaves_the_shape_in_every_position() {
    assert_eq!(
        with::Named::local_shape(),
        "repr=@#[]struct{#[]a:u32,#[]b:Option<u8>}"
    );
    assert_eq!(with::Named::local_shape(), without::Named::local_shape());
    assert_eq!(with::Tuple::local_shape(), "repr=@#[]tuple(#[]u32,#[]u8)");
    assert_eq!(with::Tuple::local_shape(), without::Tuple::local_shape());
    assert_eq!(with::Newtype::local_shape(), "repr=@#[]newtype(#[]u32)");
    assert_eq!(
        with::Newtype::local_shape(),
        without::Newtype::local_shape()
    );
    assert_eq!(
        with::Variants::local_shape(),
        "repr=@#[]enum{#[]N{#[]a:u32},#[]T(#[]u8,#[]bool),#[]U}"
    );
    assert_eq!(
        with::Variants::local_shape(),
        without::Variants::local_shape()
    );
}

#[test]
fn a_skipped_field_is_not_registered() {
    let mut reg = vita_schema::ShapeRegistry::new();
    with::Named::register(&mut reg);
    with::Variants::register(&mut reg);
    let mut reg2 = vita_schema::ShapeRegistry::new();
    without::Named::register(&mut reg2);
    without::Variants::register(&mut reg2);
    let a = reg.canonical_string();
    assert_eq!(a.lines().count(), 3, "{a}");
    assert!(!a.contains("NoShape"), "{a}");
    assert_eq!(
        a.replace("skip::with::", "skip::without::"),
        reg2.canonical_string()
    );
}
