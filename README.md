# hexgrid

One hex grid at every scale of the WorldForge simulation, usable with any engine.

Created by Feature Forge.

## What is here

- `crates/hexgrid`: places on the grid, columns and rows, and places in the world. No standard library needed. Gives the same tile as the [Elementals](https://github.com/Grimmethy/Elementals) game for the same point; a test checks 160,000 points.
- `crates/hexgrid-arena`: a round arena with a farmstead, a goblin hovel and a wall. The same seed always gives the same arena. Also the height of the ground, walking without going through things, and the way round them.
- `crates/hexgrid-wasm`: the arena for a web page, as plain functions without generated glue.
- `crates/hexgrid-js`: the core library for JavaScript through wasm-bindgen: hexes, distance, rings, offsets, layouts, lines, paths, line of sight and influence. See [its README](crates/hexgrid-js/README.md).

```
cargo test --workspace --release
cargo build --release --target wasm32-unknown-unknown -p hexgrid-wasm
wasm-pack build crates/hexgrid-js --target nodejs
wasm-pack test --node crates/hexgrid-js
```
