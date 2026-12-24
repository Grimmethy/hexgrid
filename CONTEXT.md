# hexgrid context

hexgrid is a single hex grid library for every scale of the WorldForge simulation, usable from any engine.

## Planned crates

- **hexgrid** (core, this crate): `#![no_std]` with `alloc`. Provides the grid core and has no default dependencies.
- **hexgrid-wasm**: WebAssembly adapter for the core. Planned, not yet built.
- **hexgrid-godot**: Godot adapter for the core. Planned, not yet built.

Later milestones, not in this workspace yet: the optional `serde` dependency (the `serde` feature is currently an empty placeholder), and the two adapter crates above.

## Ownership

Terrain and influence values belong to the callers. The library stores and moves grid coordinates; it does not define what terrain or influence means.
