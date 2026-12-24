//! §5.2 Q-ESCATOM EA1 build round d (agy gem_diff2 F2-3): the birth door's rules at unit level, where no
//! design of the lane reaches them unmarked: over the 110 lane cells R1' met a present entry 6 times and
//! one R1 had not already marked 0 times (gc2, j2, sv1: R1 marked it in the same birth ; plan4_gc1,
//! premise4_gc1, sv3s: it was ambiguous before ; EA1f's scratch count). R1' is reached only by a generate
//! birth onto a present key (generate.rs `register_gen_func` / `register_gen_task`, which warn
//! "redeclared in this generate block") ; R1 marks every present entry born in another scope node or with
//! another origin first, so an unmarked one is a second generate birth of one key at one scope node.
use super::{birth_in, rtn_key_bound, BirthMode, RtnEntry, RtnKey, RtnOrigin};
use std::collections::{BTreeMap, BTreeSet};

fn entry(born: RtnOrigin, id: u32) -> RtnEntry<u8> {
    RtnEntry {
        def: 0,
        born,
        at: super::super::ScopeId(3),
        pkg: None,
        id,
        unit: None,
    }
}

/// R1': a generate Insert onto a present generate entry of the same scope node replaces it ;
/// the replaced entry's serial is marked, so a record read of it before the birth is TW-LATE.
#[test]
fn r1_prime_marks_the_replaced_entry() {
    let key = rtn_key_bound("f");
    let mut own: BTreeMap<RtnKey, RtnEntry<u8>> = BTreeMap::new();
    let mut other: BTreeMap<RtnKey, RtnEntry<u8>> = BTreeMap::new();
    let (mut marks, mut marked) = (0u32, BTreeSet::new());
    own.insert(key.clone(), entry(RtnOrigin::Gen, 0));
    let present = birth_in(
        &mut own,
        &mut other,
        &mut marks,
        &mut marked,
        key.clone(),
        entry(RtnOrigin::Gen, 1),
        BirthMode::Insert,
        false,
    );
    assert!(present, "the door returns PRE's same-table result");
    assert!(
        marked.contains(&0),
        "R1': the replaced entry's serial is marked"
    );
    assert!(own
        .get(&key)
        .is_some_and(|e| e.born == RtnOrigin::Ambiguous && e.id == 1));
}
