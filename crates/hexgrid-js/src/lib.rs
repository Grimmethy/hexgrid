//! The hexgrid core for JavaScript, through wasm-bindgen.
//!
//! Every export is one synchronous function call: no timers, no state kept between calls.
//! Lists of hexes come back as flat `Int32Array`s of `[q0, r0, q1, r1, ...]`.
//! Bad input (a wrong array length, an unknown name, a callback that throws) comes back as a
//! thrown JavaScript error, never a panic. The core crate stays free of wasm types; all the
//! input checks live in [`grid`], which native tests cover.

mod grid;

use core::cell::RefCell;

use hexgrid::{Hex, Layout, Path};
use js_sys::Function;
use wasm_bindgen::prelude::*;

/// A JavaScript error carrying `msg`.
fn fail(msg: &str) -> JsValue {
    JsError::new(msg).into()
}

/// One place on the grid, in axial coordinates.
#[wasm_bindgen(js_name = Hex)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsHex(Hex);

#[wasm_bindgen(js_class = Hex)]
impl JsHex {
    #[wasm_bindgen(constructor)]
    pub fn new(q: i32, r: i32) -> JsHex {
        JsHex(Hex::new(q, r))
    }

    #[wasm_bindgen(getter)]
    pub fn q(&self) -> i32 {
        self.0.q
    }

    #[wasm_bindgen(getter)]
    pub fn r(&self) -> i32 {
        self.0.r
    }

    #[wasm_bindgen(getter)]
    pub fn s(&self) -> i32 {
        self.0.s()
    }

    /// How many steps to `other`.
    pub fn distance(&self, other: &JsHex) -> i32 {
        self.0.distance(other.0)
    }

    /// The neighbour in direction `direction`; the number wraps round.
    pub fn neighbour(&self, direction: i32) -> JsHex {
        JsHex(self.0.neighbour(direction))
    }

    /// All six neighbours, flat.
    pub fn neighbours(&self) -> Vec<i32> {
        grid::flatten(&self.0.neighbours())
    }

    /// Everything exactly `radius` steps away, in one walk round, flat.
    pub fn ring(&self, radius: i32) -> Vec<i32> {
        grid::flatten(&self.0.ring(radius))
    }

    /// Everything within `radius` steps, from the middle outwards, flat.
    pub fn range(&self, radius: i32) -> Vec<i32> {
        grid::flatten(&self.0.range(radius))
    }

    pub fn equals(&self, other: &JsHex) -> bool {
        self.0 == other.0
    }

    /// `[col, row]` in the offset convention named by `offset` (`odd-q`, `even-q`, `odd-r`, `even-r`).
    #[wasm_bindgen(js_name = toOffset)]
    pub fn to_offset(&self, offset: &str) -> Result<Vec<i32>, JsValue> {
        let (col, row) = grid::parse_offset(offset).map_err(|e| fail(&e))?.of(self.0);
        Ok(vec![col, row])
    }

    /// The hex at column `col`, row `row` of the offset convention named by `offset`.
    #[wasm_bindgen(js_name = fromOffset)]
    pub fn from_offset(col: i32, row: i32, offset: &str) -> Result<JsHex, JsValue> {
        Ok(JsHex(grid::parse_offset(offset).map_err(|e| fail(&e))?.to_hex(col, row)))
    }
}

/// From hexes to points in the world and back.
#[wasm_bindgen(js_name = Layout)]
#[derive(Clone, Debug, PartialEq)]
pub struct JsLayout(Layout);

#[wasm_bindgen(js_class = Layout)]
impl JsLayout {
    /// `orientation` is `pointy` or `flat`; `size` is from the middle of a hex to a corner.
    #[wasm_bindgen(constructor)]
    pub fn new(orientation: &str, size: f64, origin_x: f64, origin_y: f64) -> Result<JsLayout, JsValue> {
        let orientation = grid::parse_orientation(orientation).map_err(|e| fail(&e))?;
        Ok(JsLayout(Layout { orientation, size, origin: (origin_x, origin_y) }))
    }

    /// `[x, y]` of the middle of a hex.
    #[wasm_bindgen(js_name = hexToPixel)]
    pub fn hex_to_pixel(&self, hex: &JsHex) -> Vec<f64> {
        let (x, y) = self.0.hex_to_pixel(hex.0);
        vec![x, y]
    }

    /// The hex the point `(x, y)` is in.
    #[wasm_bindgen(js_name = pixelToHex)]
    pub fn pixel_to_hex(&self, x: f64, y: f64) -> JsHex {
        JsHex(self.0.pixel_to_hex((x, y)))
    }

    /// `[x, y]` of corner `i` of a hex.
    pub fn corner(&self, hex: &JsHex, i: i32) -> Vec<f64> {
        let (x, y) = self.0.corner(hex.0, i);
        vec![x, y]
    }
}

/// A route from start to goal, both included, with its total cost.
#[wasm_bindgen(js_name = Path)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsPath {
    hexes: Vec<i32>,
    cost: u32,
}

#[wasm_bindgen(js_class = Path)]
impl JsPath {
    /// Every hex on the route, flat.
    #[wasm_bindgen(getter)]
    pub fn hexes(&self) -> Vec<i32> {
        self.hexes.clone()
    }

    /// The sum of the step costs of every hex entered after the start.
    #[wasm_bindgen(getter)]
    pub fn cost(&self) -> u32 {
        self.cost
    }
}

impl From<Path> for JsPath {
    fn from(path: Path) -> Self {
        JsPath { hexes: grid::flatten(&path.hexes), cost: path.cost }
    }
}

/// Steps between `(aq, ar)` and `(bq, br)`, without making `Hex` objects.
#[wasm_bindgen]
pub fn distance(aq: i32, ar: i32, bq: i32, br: i32) -> i32 {
    Hex::new(aq, ar).distance(Hex::new(bq, br))
}

/// The hexes on the straight line from `a` to `b`, both included, flat.
#[wasm_bindgen]
pub fn line(a: &JsHex, b: &JsHex) -> Vec<i32> {
    grid::flatten(&hexgrid::line(a.0, b.0))
}

/// The cheapest route over a flat cost grid, or `undefined` if there is none.
///
/// `costs` holds `width * height` cells row by row in the offset convention `offset`:
/// 0 or more is the cost of entering the hex, negative is blocked, outside the grid is blocked.
#[wasm_bindgen(js_name = findPathGrid)]
pub fn find_path_grid(start: &JsHex, goal: &JsHex, costs: &[i32], width: i32, height: i32, offset: &str) -> Result<Option<JsPath>, JsValue> {
    let offset = grid::parse_offset(offset).map_err(|e| fail(&e))?;
    let path = grid::path_on_grid(start.0, goal.0, costs, width, height, offset).map_err(|e| fail(&e))?;
    Ok(path.map(JsPath::from))
}

/// Records the first JavaScript error a callback raised; later calls are skipped.
struct FirstError(RefCell<Option<JsValue>>);

impl FirstError {
    fn new() -> Self {
        FirstError(RefCell::new(None))
    }

    fn is_set(&self) -> bool {
        self.0.borrow().is_some()
    }

    fn set(&self, error: JsValue) {
        let mut slot = self.0.borrow_mut();
        if slot.is_none() {
            *slot = Some(error);
        }
    }

    fn into_result<T>(self, value: T) -> Result<T, JsValue> {
        match self.0.into_inner() {
            Some(error) => Err(error),
            None => Ok(value),
        }
    }
}

/// Calls `f(q, r)`, or records why it could not.
fn call(f: &Function, hex: Hex, errors: &FirstError) -> Option<JsValue> {
    if errors.is_set() {
        return None;
    }
    match f.call2(&JsValue::NULL, &JsValue::from(hex.q), &JsValue::from(hex.r)) {
        Ok(value) => Some(value),
        Err(error) => {
            errors.set(error);
            None
        }
    }
}

/// The cheapest route where `cost(q, r)` gives the cost of entering each hex, or `undefined` if there is none.
///
/// `cost` returns a whole number of 0 or more; `null`, `undefined`, a negative number, NaN or
/// Infinity means blocked. `minCost` must be at most the smallest real cost (1 for the usual case).
/// The search covers every hex it can reach, so `cost` must block everything outside the map.
/// If `cost` throws or returns anything else, this throws that error once the search ends.
#[wasm_bindgen(js_name = findPathFn)]
pub fn find_path_fn(start: &JsHex, goal: &JsHex, min_cost: u32, cost: &Function) -> Result<Option<JsPath>, JsValue> {
    let errors = FirstError::new();
    let path = hexgrid::find_path(start.0, goal.0, min_cost, |h| {
        let value = call(cost, h, &errors)?;
        if value.is_null() || value.is_undefined() {
            return None;
        }
        let Some(n) = value.as_f64() else {
            errors.set(fail(&format!("cost({}, {}) returned something that is not a number", h.q, h.r)));
            return None;
        };
        grid::callback_cost(n).unwrap_or_else(|e| {
            errors.set(fail(&format!("cost({}, {}): {e}", h.q, h.r)));
            None
        })
    });
    errors.into_result(path.map(JsPath::from))
}

/// The hexes seen from `origin` within `range` steps over a flat grid of blocking flags, flat.
///
/// `blocking` holds `width * height` cells like `findPathGrid`; non-zero blocks sight.
/// Hexes outside the grid block sight and are not returned. The origin is always returned.
#[wasm_bindgen(js_name = visibleFromGrid)]
pub fn visible_from_grid(origin: &JsHex, range: i32, blocking: &[u8], width: i32, height: i32, offset: &str) -> Result<Vec<i32>, JsValue> {
    let offset = grid::parse_offset(offset).map_err(|e| fail(&e))?;
    let seen = grid::visible_on_grid(origin.0, range, blocking, width, height, offset).map_err(|e| fail(&e))?;
    Ok(grid::flatten(&seen))
}

/// The hexes seen from `origin` within `range` steps, where a truthy `blocks(q, r)` blocks sight, flat.
///
/// If `blocks` throws, this throws that error once the search ends.
#[wasm_bindgen(js_name = visibleFromFn)]
pub fn visible_from_fn(origin: &JsHex, range: i32, blocks: &Function) -> Result<Vec<i32>, JsValue> {
    let errors = FirstError::new();
    let seen = hexgrid::visible_from(origin.0, range, |h| call(blocks, h, &errors).is_none_or(|v| v.is_truthy()));
    errors.into_result(grid::flatten(&seen))
}

/// The influence around `center` as a flat `Float64Array` of `[q0, r0, value0, q1, r1, value1, ...]`.
///
/// `weights[d]` is the base weight at distance `d`; `falloff` is `step`, `linear` or `inverse-square`.
#[wasm_bindgen(js_name = influenceMap)]
pub fn influence_map(center: &JsHex, radius: u32, falloff: &str, weights: &[u32]) -> Result<Vec<f64>, JsValue> {
    let falloff = grid::parse_falloff(falloff).map_err(|e| fail(&e))?;
    Ok(grid::influence_flat(center.0, radius, falloff, weights))
}

#[cfg(test)]
mod tests {
    // Only the parts that never call into JavaScript run natively; tests/web.rs covers the rest under wasm.
    use super::*;

    #[test]
    fn distance_matches_the_core() {
        let cases = [((0, 0), (3, 0), 3), ((1, -3), (-2, 1), 4), ((2, -1), (2, -1), 0), ((0, 0), (-2, -2), 4)];
        for ((aq, ar), (bq, br), want) in cases {
            assert_eq!(Hex::new(aq, ar).distance(Hex::new(bq, br)), want);
            assert_eq!(distance(aq, ar, bq, br), want);
            assert_eq!(JsHex::new(aq, ar).distance(&JsHex::new(bq, br)), want);
        }
    }

    #[test]
    fn hex_methods_wrap_the_core() {
        let h = JsHex::new(2, -1);
        assert_eq!((h.q(), h.r(), h.s()), (2, -1, -1));
        assert_eq!(h.neighbour(6), h.neighbour(0));
        assert_eq!(h.neighbours(), grid::flatten(&Hex::new(2, -1).neighbours()));
        assert_eq!(h.ring(2).len(), 12 * 2);
        assert_eq!(h.range(1).len(), 7 * 2);
        assert!(h.equals(&JsHex::new(2, -1)));
        assert_eq!(JsHex::from_offset(3, 1, "odd-r").unwrap().to_offset("odd-r").unwrap(), [3, 1]);
        assert_eq!(line(&JsHex::new(0, 0), &JsHex::new(2, 0)), [0, 0, 1, 0, 2, 0]);
    }

    #[test]
    fn grid_path_export_matches_the_core() {
        let mut costs = vec![1; 12];
        costs[1] = -1; // hex (1, 0) on a 4x3 odd-r grid
        let path = find_path_grid(&JsHex::new(0, 0), &JsHex::new(2, 0), &costs, 4, 3, "odd-r").unwrap().expect("a detour exists");
        let core = hexgrid::find_path(Hex::new(0, 0), Hex::new(2, 0), 1, |h| {
            let (col, row) = hexgrid::offset::Offset::OddR.of(h);
            ((0..4).contains(&col) && (0..3).contains(&row) && h != Hex::new(1, 0)).then_some(1)
        })
        .unwrap();
        assert_eq!(path, JsPath::from(core));
        assert_eq!(path.hexes(), [0, 0, 0, 1, 1, 1, 2, 0]);
        assert_eq!(path.cost(), 3);
    }

    #[test]
    fn layout_round_trips() {
        let layout = JsLayout::new("pointy", 10.0, 5.0, -5.0).unwrap();
        let at = layout.hex_to_pixel(&JsHex::new(3, -2));
        assert_eq!(layout.pixel_to_hex(at[0], at[1]), JsHex::new(3, -2));
        assert_eq!(layout.corner(&JsHex::new(0, 0), 0).len(), 2);
    }

    #[test]
    fn influence_export_matches_the_core() {
        let flat = influence_map(&JsHex::new(1, 1), 2, "linear", &[90, 60, 30]).unwrap();
        let core = hexgrid::influence_map(Hex::new(1, 1), 2, hexgrid::Falloff::Linear, &[90, 60, 30]);
        assert_eq!(flat.len(), core.len() * 3);
        for (chunk, (h, v)) in flat.chunks(3).zip(core) {
            assert_eq!(chunk, [f64::from(h.q), f64::from(h.r), f64::from(v)]);
        }
    }
}
