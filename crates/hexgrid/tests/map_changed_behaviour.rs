//! Behaviour of `HexMap` that the public API must keep: sparse inserts store
//! their value, and a dense map agrees with a sparse map on the same inserts.
//! Pure in-memory checks only: no I/O, no clock, no randomness.

use hexgrid::{Hex, HexMap};

#[test]
fn sparse_insert_stores_value_and_returns_the_replaced_one() {
    let mut map: HexMap<u32> = HexMap::sparse();
    assert_eq!(map.insert(Hex::new(3, -3), 7), Ok(None));
    assert_eq!(map.get(&Hex::new(3, -3)), Some(&7));
    assert!(map.contains(&Hex::new(3, -3)));
    assert_eq!(map.insert(Hex::new(3, -3), 8), Ok(Some(7)));
    assert_eq!(map.get(&Hex::new(3, -3)), Some(&8));
    assert_eq!(map.len(), 1);
}

#[test]
fn dense_and_sparse_hold_the_same_entry_for_the_same_insert() {
    let mut dense: HexMap<u32> = HexMap::dense_hexagon(1).unwrap();
    let mut sparse: HexMap<u32> = HexMap::sparse();
    assert_eq!(dense.insert(Hex::new(0, 0), 5), Ok(None));
    assert_eq!(sparse.insert(Hex::new(0, 0), 5), Ok(None));
    assert_eq!(dense.get(&Hex::new(0, 0)), sparse.get(&Hex::new(0, 0)));
    assert_eq!(dense.len(), sparse.len());
    assert_eq!(sparse.len(), 1);
}
