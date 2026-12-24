# hexgrid context

hexgrid is one hex grid library for every scale of the WorldForge simulation, usable from any engine.

## Planned crates

- **hexgrid** (core, crate `crates/hexgrid` in this workspace): `#![no_std]` with `alloc`. No default dependencies.
- **hexgrid-wasm**: WebAssembly adapter for the core. Planned, not yet built.
- **hexgrid-godot**: Godot adapter for the core. Planned, not yet built.

## Ownership

Terrain and influence values belong to the callers. The library stores and moves grid coordinates; it does not define what terrain or influence means.
