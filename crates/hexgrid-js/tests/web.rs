//! The exports run under a real JavaScript engine: `wasm-pack test --node crates/hexgrid-js`.
//! The expected values are the same as the native tests in `src/lib.rs` and `src/grid.rs`.
#![cfg(target_arch = "wasm32")]

use hexgrid_js::{distance, find_path_fn, find_path_grid, visible_from_fn, JsHex};
use js_sys::Function;
use wasm_bindgen_test::wasm_bindgen_test;

/// The detour round a wall on (1, 0), as the core finds it natively.
const DETOUR: [i32; 8] = [0, 0, 0, 1, 1, 1, 2, 0];

#[wasm_bindgen_test]
fn distance_matches_native() {
    let cases = [((0, 0), (3, 0), 3), ((1, -3), (-2, 1), 4), ((2, -1), (2, -1), 0), ((0, 0), (-2, -2), 4)];
    for ((aq, ar), (bq, br), want) in cases {
        assert_eq!(distance(aq, ar, bq, br), want);
        assert_eq!(JsHex::new(aq, ar).distance(&JsHex::new(bq, br)), want);
    }
}

#[wasm_bindgen_test]
fn grid_path_matches_native() {
    let mut costs = vec![1; 12];
    costs[1] = -1;
    let path = find_path_grid(&JsHex::new(0, 0), &JsHex::new(2, 0), &costs, 4, 3, "odd-r").unwrap().expect("a detour exists");
    assert_eq!(path.hexes(), DETOUR);
    assert_eq!(path.cost(), 3);
}

#[wasm_bindgen_test]
fn callback_path_matches_native() {
    // The same 4x3 odd-r map as the grid test, written as a JavaScript function.
    let cost = Function::new_with_args(
        "q, r",
        "const col = q + (r - (r & 1)) / 2; \
         if (col < 0 || col >= 4 || r < 0 || r >= 3) return null; \
         return (q === 1 && r === 0) ? -1 : 1;",
    );
    let path = find_path_fn(&JsHex::new(0, 0), &JsHex::new(2, 0), 1, &cost).unwrap().expect("a detour exists");
    assert_eq!(path.hexes(), DETOUR);
    assert_eq!(path.cost(), 3);
}

#[wasm_bindgen_test]
fn throwing_callbacks_become_errors() {
    let throws = Function::new_with_args("q, r", "throw new Error('no map here');");
    assert!(find_path_fn(&JsHex::new(0, 0), &JsHex::new(2, 0), 1, &throws).is_err());
    assert!(visible_from_fn(&JsHex::new(0, 0), 2, &throws).is_err());
    let not_a_number = Function::new_with_args("q, r", "return 'far';");
    assert!(find_path_fn(&JsHex::new(0, 0), &JsHex::new(2, 0), 1, &not_a_number).is_err());
}

#[wasm_bindgen_test]
fn wrong_length_grid_is_an_error() {
    assert!(find_path_grid(&JsHex::new(0, 0), &JsHex::new(2, 0), &[1; 11], 4, 3, "odd-r").is_err());
}
