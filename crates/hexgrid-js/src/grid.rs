//! The pure half of the JavaScript wrapper: flat arrays and names in, core types out.
//!
//! Nothing here touches a wasm or JavaScript type, so the native tests reach every line.
//! Every check on caller input lives here, so the grid and the callback entry points share it.

use hexgrid::offset::Offset;
use hexgrid::{find_path, influence_map, visible_from, Falloff, Hex, Orientation, Path};

/// An offset convention by name: `odd-q`, `even-q`, `odd-r` or `even-r`.
pub fn parse_offset(name: &str) -> Result<Offset, String> {
    match name {
        "odd-q" => Ok(Offset::OddQ),
        "even-q" => Ok(Offset::EvenQ),
        "odd-r" => Ok(Offset::OddR),
        "even-r" => Ok(Offset::EvenR),
        other => Err(format!("unknown offset \"{other}\": use odd-q, even-q, odd-r or even-r")),
    }
}

/// A hex orientation by name: `pointy` or `flat`.
pub fn parse_orientation(name: &str) -> Result<Orientation, String> {
    match name {
        "pointy" => Ok(Orientation::PointyTop),
        "flat" => Ok(Orientation::FlatTop),
        other => Err(format!("unknown orientation \"{other}\": use pointy or flat")),
    }
}

/// A falloff curve by name: `step`, `linear` or `inverse-square`.
pub fn parse_falloff(name: &str) -> Result<Falloff, String> {
    match name {
        "step" => Ok(Falloff::Step),
        "linear" => Ok(Falloff::Linear),
        "inverse-square" => Ok(Falloff::InverseSquare),
        other => Err(format!("unknown falloff \"{other}\": use step, linear or inverse-square")),
    }
}

/// A rectangle of cells stored row by row: the cell at column `col`, row `row` is `cells[row * width + col]`.
/// Columns and rows are the offset coordinates of the given convention.
pub struct FlatGrid<'a, T> {
    cells: &'a [T],
    width: i32,
    height: i32,
    offset: Offset,
}

impl<'a, T: Copy> FlatGrid<'a, T> {
    /// Fails unless both sides are at least 1 and there is exactly one cell per column and row.
    pub fn new(cells: &'a [T], width: i32, height: i32, offset: Offset) -> Result<Self, String> {
        if width <= 0 || height <= 0 {
            return Err(format!("grid size {width}x{height} must be at least 1x1"));
        }
        let want = (width as usize).checked_mul(height as usize).ok_or_else(|| format!("grid size {width}x{height} is too large"))?;
        if cells.len() != want {
            return Err(format!("a {width}x{height} grid needs {want} cells, got {}", cells.len()));
        }
        Ok(Self { cells, width, height, offset })
    }

    /// The cell a hex falls on, or `None` outside the rectangle.
    pub fn get(&self, hex: Hex) -> Option<T> {
        let (col, row) = self.offset.of(hex);
        if col < 0 || row < 0 || col >= self.width || row >= self.height {
            return None;
        }
        self.cells.get(row as usize * self.width as usize + col as usize).copied()
    }
}

/// A grid cost: 0 or more is the cost of entering the hex, a negative number means blocked.
pub fn grid_cost(cell: i32) -> Option<u32> {
    u32::try_from(cell).ok()
}

/// The cheapest route over a flat cost grid. Hexes outside the grid are blocked, so the search always ends.
pub fn path_on_grid(start: Hex, goal: Hex, costs: &[i32], width: i32, height: i32, offset: Offset) -> Result<Option<Path>, String> {
    let grid = FlatGrid::new(costs, width, height, offset)?;
    // The cheapest passable cell keeps the A* estimate admissible whatever the caller's costs are.
    let min_cost = costs.iter().filter_map(|&c| grid_cost(c)).min().unwrap_or(0);
    Ok(find_path(start, goal, min_cost, |h| grid.get(h).and_then(grid_cost)))
}

/// The hexes seen from `origin` over a flat grid of blocking flags (non-zero blocks sight).
/// Hexes outside the grid block sight and are left out of the result; the origin is always in it.
pub fn visible_on_grid(origin: Hex, range: i32, blocking: &[u8], width: i32, height: i32, offset: Offset) -> Result<Vec<Hex>, String> {
    let grid = FlatGrid::new(blocking, width, height, offset)?;
    let seen = visible_from(origin, range, |h| grid.get(h).is_none_or(|b| b != 0));
    Ok(seen.into_iter().filter(|&h| h == origin || grid.get(h).is_some()).collect())
}

/// The cost a JavaScript callback returned. NaN, a negative number or infinity means blocked.
/// A fraction, or a whole number above `u32::MAX`, is an error rather than a silent rounding.
pub fn callback_cost(n: f64) -> Result<Option<u32>, String> {
    if n.is_nan() || n < 0.0 || n == f64::INFINITY {
        return Ok(None);
    }
    if n.fract() != 0.0 {
        return Err(format!("cost {n} is not a whole number"));
    }
    if n > f64::from(u32::MAX) {
        return Err(format!("cost {n} is larger than {}", u32::MAX));
    }
    Ok(Some(n as u32))
}

/// `[q0, r0, q1, r1, ...]`.
pub fn flatten(hexes: &[Hex]) -> Vec<i32> {
    hexes.iter().flat_map(|h| [h.q, h.r]).collect()
}

/// The influence map as `[q0, r0, value0, q1, r1, value1, ...]`. Every value fits a JavaScript number exactly.
pub fn influence_flat(center: Hex, radius: u32, falloff: Falloff, weights: &[u32]) -> Vec<f64> {
    influence_map(center, radius, falloff, weights).into_iter().flat_map(|(h, v)| [f64::from(h.q), f64::from(h.r), f64::from(v)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4x3 odd-r grid, all cost 1, with a wall on hex (1, 0).
    fn walled() -> Vec<i32> {
        let mut costs = vec![1; 12];
        let (col, row) = Offset::OddR.of(Hex::new(1, 0));
        costs[(row * 4 + col) as usize] = -1;
        costs
    }

    #[test]
    fn grid_path_matches_core_path_for_the_same_costs() {
        let (start, goal) = (Hex::new(0, 0), Hex::new(2, 0));
        let got = path_on_grid(start, goal, &walled(), 4, 3, Offset::OddR).unwrap().expect("a detour exists");
        // The same costs written as a plain core closure, without the flat grid.
        let core = find_path(start, goal, 1, |h| {
            let (col, row) = Offset::OddR.of(h);
            let inside = (0..4).contains(&col) && (0..3).contains(&row);
            (inside && h != Hex::new(1, 0)).then_some(1)
        })
        .expect("core finds the detour");
        assert_eq!(got, core);
        assert_eq!(got.cost, 3);
        assert_eq!(flatten(&got.hexes), [0, 0, 0, 1, 1, 1, 2, 0]);
    }

    #[test]
    fn wrong_length_or_size_is_an_error_not_a_panic() {
        assert!(path_on_grid(Hex::new(0, 0), Hex::new(1, 0), &[1; 11], 4, 3, Offset::OddR).unwrap_err().contains("needs 12 cells, got 11"));
        assert!(path_on_grid(Hex::new(0, 0), Hex::new(1, 0), &[], 0, 3, Offset::OddR).is_err());
        assert!(visible_on_grid(Hex::new(0, 0), 2, &[0; 5], 2, 2, Offset::OddQ).is_err());
        assert!(FlatGrid::new(&[0u8; 4], -2, -2, Offset::OddQ).is_err());
    }

    #[test]
    fn outside_the_grid_is_blocked() {
        let grid = FlatGrid::new(&[7; 4], 2, 2, Offset::OddR).unwrap();
        assert_eq!(grid.get(Hex::new(0, 0)), Some(7));
        assert_eq!(grid.get(Hex::new(-1, 0)), None);
        assert_eq!(grid.get(Hex::new(0, 2)), None);
        // The only route to (3, 0) on a 4x1 strip runs through the wall, so there is none.
        assert_eq!(path_on_grid(Hex::new(0, 0), Hex::new(3, 0), &[1, -1, 1, 1], 4, 1, Offset::OddR), Ok(None));
    }

    #[test]
    fn sight_stops_at_walls_and_stays_on_the_grid() {
        // A 1-row strip: (0,0) open, (1,0) wall, (2,0) open.
        let seen = visible_on_grid(Hex::new(0, 0), 2, &[0, 1, 0], 3, 1, Offset::OddR).unwrap();
        assert_eq!(seen, [Hex::new(0, 0), Hex::new(1, 0)]);
    }

    #[test]
    fn callback_costs_are_checked() {
        assert_eq!(callback_cost(2.0), Ok(Some(2)));
        assert_eq!(callback_cost(0.0), Ok(Some(0)));
        assert_eq!(callback_cost(-1.0), Ok(None));
        assert_eq!(callback_cost(f64::NAN), Ok(None));
        assert_eq!(callback_cost(f64::INFINITY), Ok(None));
        assert!(callback_cost(1.5).is_err());
        assert!(callback_cost(5e9).is_err());
    }

    #[test]
    fn names_parse_and_bad_names_fail() {
        assert_eq!(parse_offset("even-q"), Ok(Offset::EvenQ));
        assert_eq!(parse_orientation("flat"), Ok(Orientation::FlatTop));
        assert_eq!(parse_falloff("inverse-square"), Ok(Falloff::InverseSquare));
        assert!(parse_offset("odd").is_err());
        assert!(parse_orientation("square").is_err());
        assert!(parse_falloff("cubic").is_err());
    }

    #[test]
    fn influence_is_flattened_in_core_order() {
        let flat = influence_flat(Hex::new(0, 0), 1, Falloff::Step, &[10, 4]);
        assert_eq!(flat.len(), 7 * 3);
        assert_eq!(&flat[..3], &[0.0, 0.0, 10.0]);
        assert!(flat.chunks(3).skip(1).all(|c| c[2] == 4.0));
    }
}
