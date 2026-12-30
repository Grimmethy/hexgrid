# hexgrid: crates/hexgrid/src/

<!-- wiki-index:start -->
Back to the [[doc/index/hexgrid|repo map]].

## files

- `crates/hexgrid/src/hex.rs` -- A Rust source file defining the Hex struct and operations.
- `crates/hexgrid/src/layout.rs` -- A Rust source file converting between hex coordinates and pixels.
- `crates/hexgrid/src/lib.rs` -- It declares a no_std Rust hex grid library with modules, re-exports, and two tests.
- `crates/hexgrid/src/map.rs` -- Defines HexMap with dense and sparse backings, plus BoundsError and InsertError types.
- `crates/hexgrid/src/offset.rs` -- A Rust source file converting between hex and offset coordinates.
- `crates/hexgrid/src/path.rs` -- The file defines A* pathfinding and Dijkstra reachability functions with tests for a hex grid.
- `crates/hexgrid/src/sight.rs` -- It defines line-of-sight functions on a hex grid using axial coordinates and integer arithmetic with a fixed tie-break nudge.
<!-- wiki-index:end -->
