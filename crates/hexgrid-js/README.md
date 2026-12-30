# hexgrid-js

The `hexgrid` core for JavaScript and TypeScript, through wasm-bindgen.

`crates/hexgrid-wasm` is a different thing: it serves the arena page with plain exported
functions and no generated glue. This crate wraps the core library itself and comes with the
JavaScript glue and TypeScript types that wasm-bindgen generates. The core crate has no wasm
types in it; every binding lives here.

Every export is one synchronous call. Nothing runs in the background and nothing is kept
between calls.

## Build

Run these from inside `crates/hexgrid-js`. The crate is not a member of the root workspace, so the commands from the repo root do not apply to it.

With [wasm-pack](https://rustwasm.github.io/wasm-pack/):

```
wasm-pack build --target nodejs   # or --target web, --target bundler
```

Or with plain cargo plus the `wasm-bindgen` command-line tool (same version as the crate's
`wasm-bindgen` dependency in `Cargo.lock`):

```
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target nodejs --out-dir pkg target/wasm32-unknown-unknown/release/hexgrid_js.wasm
```

## Test

Native tests (the input checks and the wrappers that do not call JavaScript):

```
cargo test
```

The same distances and paths under a real JavaScript engine, including the callback inputs
(`tests/web.rs`, needs Node):

```
wasm-pack test --node
```

## Using it

```js
const { Hex, Layout, distance, line, findPathGrid, findPathFn, visibleFromGrid, visibleFromFn, influenceMap } = require("./pkg/hexgrid_js.js");

distance(0, 0, 3, 0);                       // 3
new Hex(1, -3).distance(new Hex(-2, 1));    // 4

// A 4x3 odd-r map, row by row; -1 is a wall.
const costs = new Int32Array([1, -1, 1, 1,  1, 1, 1, 1,  1, 1, 1, 1]);
const path = findPathGrid(new Hex(0, 0), new Hex(2, 0), costs, 4, 3, "odd-r");
path.hexes;  // Int32Array [0, 0, 0, 1, 1, 1, 2, 0]
path.cost;   // 3
```

- **Lists of hexes** come back as a flat `Int32Array` of `[q0, r0, q1, r1, ...]`.
- **`Hex`**: `q`, `r`, `s`, `distance`, `neighbour`, `neighbours`, `ring`, `range`, `equals`,
  `toOffset(offset)` and the static `Hex.fromOffset(col, row, offset)`.
- **Offsets** are named `odd-q`, `even-q`, `odd-r` or `even-r`.
- **`Layout(orientation, size, originX, originY)`**: `orientation` is `pointy` or `flat`;
  `hexToPixel(hex)` and `corner(hex, i)` give `[x, y]`; `pixelToHex(x, y)` gives a `Hex`.
- **`line(a, b)`**: the hexes on the straight line, both ends included.

### Grid inputs

`findPathGrid(start, goal, costs, width, height, offset)` and
`visibleFromGrid(origin, range, blocking, width, height, offset)` take a flat typed array of
exactly `width * height` cells, row by row, where the cell at column `col` and row `row` is
`cells[row * width + col]` in the named offset convention.

- `costs` is an `Int32Array`: 0 or more is the cost of entering the hex, negative is a wall.
- `blocking` is a `Uint8Array`: non-zero blocks sight.
- Everything outside the grid is blocked, so the search always ends, and hexes outside the
  grid are never returned by `visibleFromGrid`.
- A wrong array length or a size below 1x1 throws an `Error`.

### Callback inputs

`findPathFn(start, goal, minCost, cost)` calls `cost(q, r)` for each hex it tries to enter.
It returns a whole number of 0 or more; `null`, `undefined`, a negative number, NaN or
Infinity means blocked. `minCost` must be at most the smallest cost the callback returns
(1 for the usual case), or the route may not be the cheapest. The search covers every hex it
can reach, so the callback must block everything outside the map or an unreachable goal is
searched for forever.

`visibleFromFn(origin, range, blocks)` calls `blocks(q, r)`; a truthy answer blocks sight.

If a callback throws, or `cost` returns a fraction, a string or another non-number, the
hex counts as blocked, the callback is not called again, and the export throws that error
when the search ends.

Both path exports return `undefined` when there is no route.

### Influence

`influenceMap(center, radius, falloff, weights)` gives a `Float64Array` of
`[q0, r0, value0, q1, r1, value1, ...]`. `weights` is a `Uint32Array` where `weights[d]` is
the base weight at distance `d`, and `falloff` is `step`, `linear` or `inverse-square`.
