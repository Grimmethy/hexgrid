# hexgrid: crates/hexgrid/src/

<!-- wiki-index:start -->
Back to the [[doc/index/hexgrid|repo map]].

## files

- `crates/hexgrid/src/hex.rs` -- A Rust source file defining the Hex struct and operations.
- `crates/hexgrid/src/influence.rs` -- It defines influence radius, falloff curves, and an influence map for hex grids using fixed-point arithmetic.
- `crates/hexgrid/src/layout.rs` -- A Rust source file converting between hex coordinates and pixels.
- `crates/hexgrid/src/lib.rs` -- It declares a no_std Rust library with public modules and re-exports, plus two tests that check an allocation and include two config files.
- `crates/hexgrid/src/map.rs` -- A Rust module defining HexMap with dense and sparse backings, plus error types and column indexing.
- `crates/hexgrid/src/offset.rs` -- A Rust source file converting between hex and offset coordinates.
- `crates/hexgrid/src/path.rs` -- The file defines A* pathfinding and Dijkstra reachability functions with tests for a hex grid.
- `crates/hexgrid/src/sight.rs` -- It defines line-of-sight functions on a hex grid using axial coordinates and integer arithmetic with a fixed tie-break nudge.
<!-- wiki-index:end -->
