//! A map keyed by [`Hex`]: dense (a fixed shape in a flat `Vec`) or sparse (a `BTreeMap`).
//! Both backings iterate in `Hex` order (by `q`, then `r`), so the same inserts always give the same sequence.
//! Every operation is a plain function call: no caching, no timers, no background work.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::fmt;
use core::ops::RangeInclusive;

use crate::hex::Hex;

/// A dense map could not be built: the shape is inverted, too big to count, or too big to allocate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundsError;

impl fmt::Display for BoundsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("dense map shape is invalid or too large")
    }
}

impl core::error::Error for BoundsError {}

/// An insert landed outside a dense map's bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertError {
    OutOfBounds(Hex),
}

impl fmt::Display for InsertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InsertError::OutOfBounds(hex) => write!(f, "hex ({}, {}) is outside the dense map bounds", hex.q, hex.r),
        }
    }
}

impl core::error::Error for InsertError {}

/// One q column of a dense map: r from `r_min` to `r_max` inclusive, stored from index `start`.
#[derive(Clone, Copy, Debug)]
struct Column {
    q: i32,
    r_min: i32,
    r_max: i32,
    start: usize,
}

#[derive(Clone, Debug)]
enum Backing<T> {
    Dense { columns: Vec<Column>, cells: Vec<Option<T>>, len: usize },
    Sparse(BTreeMap<Hex, T>),
}

/// A map from hexes to values, dense or sparse behind one API.
#[derive(Clone, Debug)]
pub struct HexMap<T> {
    backing: Backing<T>,
}

/// Column index of `hex` in a dense map, or `None` if it is outside the bounds.
fn dense_index(columns: &[Column], hex: Hex) -> Option<usize> {
    let i = columns.binary_search_by_key(&hex.q, |c| c.q).ok()?;
    let col = columns[i];
    if hex.r < col.r_min || hex.r > col.r_max {
        return None;
    }
    Some(col.start + (i64::from(hex.r) - i64::from(col.r_min)) as usize)
}

impl<T> HexMap<T> {
    /// An unbounded map: any hex may be inserted.
    pub fn sparse() -> Self {
        Self { backing: Backing::Sparse(BTreeMap::new()) }
    }

    /// A dense map covering every hex within `radius` steps of the origin.
    pub fn dense_hexagon(radius: i32) -> Result<Self, BoundsError> {
        if radius < 0 {
            return Err(BoundsError);
        }
        let big_r = i64::from(radius);
        let r = radius as u64;
        let total = r
            .checked_add(1)
            .and_then(|n| r.checked_mul(n))
            .and_then(|p| p.checked_mul(3))
            .and_then(|p| p.checked_add(1))
            .and_then(|p| usize::try_from(p).ok())
            .ok_or(BoundsError)?;
        let column_count = usize::try_from(2 * big_r + 1).map_err(|_| BoundsError)?;
        let spec = (-radius..=radius).map(move |q| {
            let q64 = i64::from(q);
            let r_min = (-big_r).max(-big_r - q64) as i32;
            let r_max = big_r.min(big_r - q64) as i32;
            (q, r_min, r_max)
        });
        Self::dense(spec, column_count, total)
    }

    /// A dense map covering the rectangle `q` x `r` (both ranges inclusive).
    pub fn dense_rect(q: RangeInclusive<i32>, r: RangeInclusive<i32>) -> Result<Self, BoundsError> {
        let (q0, q1) = (*q.start(), *q.end());
        let (r0, r1) = (*r.start(), *r.end());
        if q0 > q1 || r0 > r1 {
            return Err(BoundsError);
        }
        let width = u64::try_from(i64::from(q1) - i64::from(q0) + 1).map_err(|_| BoundsError)?;
        let height = u64::try_from(i64::from(r1) - i64::from(r0) + 1).map_err(|_| BoundsError)?;
        let total = width.checked_mul(height).and_then(|t| usize::try_from(t).ok()).ok_or(BoundsError)?;
        let column_count = usize::try_from(width).map_err(|_| BoundsError)?;
        Self::dense((q0..=q1).map(move |c| (c, r0, r1)), column_count, total)
    }

    /// Builds a dense map from its columns (ascending q), reserving memory fallibly.
    fn dense(spec: impl Iterator<Item = (i32, i32, i32)>, column_count: usize, total: usize) -> Result<Self, BoundsError> {
        let mut cells: Vec<Option<T>> = Vec::new();
        cells.try_reserve_exact(total).map_err(|_| BoundsError)?;
        let mut columns = Vec::new();
        columns.try_reserve_exact(column_count).map_err(|_| BoundsError)?;
        let mut start = 0usize;
        for (q, r_min, r_max) in spec {
            let height = usize::try_from(i64::from(r_max) - i64::from(r_min) + 1).map_err(|_| BoundsError)?;
            columns.push(Column { q, r_min, r_max, start });
            start = start.checked_add(height).ok_or(BoundsError)?;
        }
        if start != total {
            return Err(BoundsError);
        }
        cells.resize_with(total, || None);
        Ok(Self { backing: Backing::Dense { columns, cells, len: 0 } })
    }

    /// The value at `hex`, or `None` if it is empty or outside a dense map's bounds.
    pub fn get(&self, hex: &Hex) -> Option<&T> {
        match &self.backing {
            Backing::Dense { columns, cells, .. } => cells[dense_index(columns, *hex)?].as_ref(),
            Backing::Sparse(map) => map.get(hex),
        }
    }

    /// A mutable reference to the value at `hex`, or `None` if it is empty or outside a dense map's bounds.
    pub fn get_mut(&mut self, hex: &Hex) -> Option<&mut T> {
        match &mut self.backing {
            Backing::Dense { columns, cells, .. } => {
                let i = dense_index(columns, *hex)?;
                cells[i].as_mut()
            }
            Backing::Sparse(map) => map.get_mut(hex),
        }
    }

    /// Stores `value` at `hex` and returns the value it replaced. Dense maps reject hexes outside their bounds.
    pub fn insert(&mut self, hex: Hex, value: T) -> Result<Option<T>, InsertError> {
        match &mut self.backing {
            Backing::Dense { columns, cells, len } => {
                let i = dense_index(columns, hex).ok_or(InsertError::OutOfBounds(hex))?;
                let previous = cells[i].replace(value);
                if previous.is_none() {
                    *len += 1;
                }
                Ok(previous)
            }
            Backing::Sparse(map) => Ok(map.insert(hex, value)),
        }
    }

    /// Whether `hex` currently holds a value.
    pub fn contains(&self, hex: &Hex) -> bool {
        self.get(hex).is_some()
    }

    /// Every entry, in `Hex` order (by `q`, then `r`).
    pub fn iter(&self) -> Box<dyn Iterator<Item = (Hex, &T)> + '_> {
        match &self.backing {
            Backing::Dense { columns, cells, .. } => Box::new(columns.iter().flat_map(move |col| {
                (col.r_min..=col.r_max).filter_map(move |r| {
                    let i = col.start + (i64::from(r) - i64::from(col.r_min)) as usize;
                    cells[i].as_ref().map(|value| (Hex::new(col.q, r), value))
                })
            })),
            Backing::Sparse(map) => Box::new(map.iter().map(|(hex, value)| (*hex, value))),
        }
    }

    /// The number of entries currently held.
    pub fn len(&self) -> usize {
        match &self.backing {
            Backing::Dense { len, .. } => *len,
            Backing::Sparse(map) => map.len(),
        }
    }

    /// Whether the map holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The six neighbours of `hex` that currently hold a value, in the fixed direction order of `Hex::neighbours`.
    pub fn neighbours_in_map(&self, hex: &Hex) -> Vec<Hex> {
        hex.neighbours().into_iter().filter(|n| self.contains(n)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(map: &HexMap<u32>) -> Vec<Hex> {
        map.iter().map(|(hex, _)| hex).collect()
    }

    #[test]
    fn dense_out_of_bounds_get_is_none_and_insert_errors() {
        let mut map: HexMap<u32> = HexMap::dense_hexagon(1).unwrap();
        let outside = Hex::new(2, 0);
        let corner_outside = Hex::new(1, 1);
        assert_eq!(map.get(&outside), None);
        assert_eq!(map.get_mut(&outside), None);
        assert_eq!(map.insert(outside, 1), Err(InsertError::OutOfBounds(outside)));
        assert_eq!(map.insert(corner_outside, 1), Err(InsertError::OutOfBounds(corner_outside)));
        assert!(!map.contains(&outside));
        assert_eq!(map.len(), 0);
    }

    #[test]
    fn dense_rect_bounds_reject_each_side() {
        let mut map: HexMap<u32> = HexMap::dense_rect(0..=2, 0..=1).unwrap();
        for hex in [Hex::new(3, 0), Hex::new(0, 2), Hex::new(-1, 0), Hex::new(0, -1)] {
            assert_eq!(map.get(&hex), None);
            assert_eq!(map.insert(hex, 1), Err(InsertError::OutOfBounds(hex)));
        }
        assert_eq!(map.insert(Hex::new(2, 1), 5), Ok(None));
        assert_eq!(map.get(&Hex::new(2, 1)), Some(&5));
    }

    #[test]
    fn sparse_accepts_any_hex() {
        let mut map: HexMap<u32> = HexMap::sparse();
        assert_eq!(map.insert(Hex::new(1000, -1000), 3), Ok(None));
        assert_eq!(map.insert(Hex::new(1000, -1000), 4), Ok(Some(3)));
        assert_eq!(map.get(&Hex::new(1000, -1000)), Some(&4));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn iteration_is_in_hex_order_whatever_the_insert_order() {
        let hexes = Hex::default().range(2);
        let mut expected = hexes.clone();
        expected.sort();
        let mut dense_fwd: HexMap<u32> = HexMap::dense_hexagon(2).unwrap();
        let mut dense_rev: HexMap<u32> = HexMap::dense_hexagon(2).unwrap();
        let mut sparse_rev: HexMap<u32> = HexMap::sparse();
        for hex in &hexes {
            dense_fwd.insert(*hex, 0).unwrap();
        }
        for hex in hexes.iter().rev() {
            dense_rev.insert(*hex, 0).unwrap();
            sparse_rev.insert(*hex, 0).unwrap();
        }
        assert_eq!(keys(&dense_fwd), expected);
        assert_eq!(keys(&dense_rev), expected);
        assert_eq!(keys(&sparse_rev), expected);
        let first = keys(&sparse_rev);
        assert_eq!(first, keys(&sparse_rev));
    }

    #[test]
    fn dense_and_sparse_agree_on_the_same_inserts() {
        let mut dense: HexMap<u32> = HexMap::dense_hexagon(3).unwrap();
        let mut sparse: HexMap<u32> = HexMap::sparse();
        let inserted: Vec<Hex> = Hex::default().range(3).into_iter().step_by(3).collect();
        for (i, hex) in inserted.iter().enumerate() {
            assert_eq!(dense.insert(*hex, i as u32), Ok(None));
            assert_eq!(sparse.insert(*hex, i as u32), Ok(None));
        }
        assert_eq!(dense.len(), sparse.len());
        assert_eq!(dense.len(), inserted.len());
        let dense_seq: Vec<(Hex, u32)> = dense.iter().map(|(h, v)| (h, *v)).collect();
        let sparse_seq: Vec<(Hex, u32)> = sparse.iter().map(|(h, v)| (h, *v)).collect();
        assert_eq!(dense_seq, sparse_seq);
        for hex in Hex::default().range(4) {
            assert_eq!(dense.contains(&hex), sparse.contains(&hex));
            assert_eq!(dense.neighbours_in_map(&hex), sparse.neighbours_in_map(&hex));
        }
    }

    #[test]
    fn hexagon_edge_neighbours_stay_inside_the_map() {
        let mut map: HexMap<u32> = HexMap::dense_hexagon(1).unwrap();
        for hex in Hex::default().range(1) {
            map.insert(hex, 0).unwrap();
        }
        assert_eq!(map.neighbours_in_map(&Hex::new(1, 0)), [Hex::new(0, 1), Hex::new(0, 0), Hex::new(1, -1)].to_vec());
    }

    #[test]
    fn rect_corner_neighbours_stay_inside_the_map() {
        let mut map: HexMap<u32> = HexMap::dense_rect(0..=2, 0..=2).unwrap();
        for q in 0..=2 {
            for r in 0..=2 {
                map.insert(Hex::new(q, r), 0).unwrap();
            }
        }
        assert_eq!(map.neighbours_in_map(&Hex::new(0, 0)), [Hex::new(1, 0), Hex::new(0, 1)].to_vec());
    }

    #[test]
    fn oversized_or_negative_dense_shapes_return_bounds_error() {
        assert_eq!(HexMap::<u8>::dense_hexagon(i32::MAX).err(), Some(BoundsError));
        assert_eq!(HexMap::<u8>::dense_hexagon(-1).err(), Some(BoundsError));
        assert_eq!(HexMap::<u8>::dense_rect(0..=i32::MAX, i32::MIN..=i32::MAX).err(), Some(BoundsError));
        let (lo, hi) = (2, 1);
        assert_eq!(HexMap::<u8>::dense_rect(lo..=hi, 0..=0).err(), Some(BoundsError));
    }

    // Regression test: dense and sparse must agree on insert/get/contains for the same sequence.
    // This test fails if either container's behavior drifts from the other.
    #[test]
    fn dense_and_sparse_agree_on_insert_get_contains_sequence() {
        use alloc::vec;
        
        let mut dense: HexMap<i32> = HexMap::dense_hexagon(5).unwrap();
        let mut sparse: HexMap<i32> = HexMap::sparse();
        
        // Insert a mix of hexes: some inside hexagon radius, some outside
        let hexes_to_insert = vec![
            Hex::new(0, 0),
            Hex::new(1, 0),
            Hex::new(-1, 0),
            Hex::new(0, 1),
            Hex::new(0, -1),
            Hex::new(1, -1),
            Hex::new(-1, 1),
            Hex::new(2, 0),
            Hex::new(100, 100), // definitely outside dense hexagon
        ];
        
        for (i, hex) in hexes_to_insert.iter().enumerate() {
            let value = i as i32;
            let dense_result = dense.insert(*hex, value);
            let sparse_result = sparse.insert(*hex, value);
            
            // Dense rejects out-of-bounds, sparse accepts everything
            match dense_result {
                Ok(_) => assert_eq!(sparse_result, Ok(None)),
                Err(_) => assert!(sparse_result.is_ok()),
            }
        }
        
        // Verify both have the same entries (dense only has in-bounds ones)
        let dense_entries: Vec<(Hex, i32)> = dense.iter().map(|(h, v)| (h, *v)).collect();
        let sparse_entries: Vec<(Hex, i32)> = sparse.iter().map(|(h, v)| (h, *v)).collect();
        
        // Dense should only have the 8 in-bounds hexes (radius 5 hexagon has 91 cells, but we only inserted 8 in-bounds)
        // Actually, let me count: Hex::new(0,0), (1,0), (-1,0), (0,1), (0,-1), (1,-1), (-1,1), (2,0) are all within radius 5
        // (100,100) is outside
        assert_eq!(dense_entries.len(), 8);
        // Sparse should have all 9
        assert_eq!(sparse_entries.len(), 9);
        
        // The in-bounds entries should match
        for (hex, value) in &dense_entries {
            assert_eq!(sparse.get(hex), Some(value));
        }
        
        // Verify contains agrees for in-bounds hexes
        for hex in &hexes_to_insert[..8] {
            assert_eq!(dense.contains(hex), sparse.contains(hex));
        }
        
        // Verify out-of-bounds hex is not in dense but is in sparse
        let out_of_bounds = Hex::new(100, 100);
        assert!(!dense.contains(&out_of_bounds));
        assert!(sparse.contains(&out_of_bounds));
    }
}
