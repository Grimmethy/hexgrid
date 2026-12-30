//! One hex grid at every scale of the WorldForge simulation, usable with any engine.

#![no_std]

extern crate alloc;

pub mod hex;
pub mod influence;
pub mod layout;
pub mod map;
pub mod offset;
pub mod path;
pub mod sight;

pub use hex::Hex;
pub use influence::{hexes_in_influence, influence_map, influence_radius, Falloff};
pub use layout::{Layout, Orientation};
pub use map::{BoundsError, HexMap, InsertError};
pub use path::{find_path, reachable_within, Path};
pub use sight::{has_line_of_sight, line, visible_from};

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    #[test]
    fn alloc_vec_round_trip() {
        let values: Vec<u32> = [7].to_vec();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0], 7);
    }

    #[test]
    fn manifests_and_toolchain_match_merged_values() {
        let package = include_str!("../Cargo.toml");
        let toolchain = include_str!("../../../rust-toolchain.toml");
        assert!(package.contains("name = \"hexgrid\""));
        assert!(package.contains("version = \"0.1.0\""));
        assert!(package.contains("edition = \"2021\""));
        assert!(package.contains("license = \"MIT OR Apache-2.0\""));
        assert!(toolchain.contains("channel = \"stable\""));
    }
}
