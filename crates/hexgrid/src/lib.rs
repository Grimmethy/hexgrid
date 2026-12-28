//! One hex grid at every scale of the WorldForge simulation, usable with any engine.

#![no_std]

extern crate alloc;

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    #[test]
    fn alloc_vec_round_trip() {
        let mut values: Vec<u32> = Vec::new();
        values.push(7);
        assert_eq!(values.len(), 1);
        assert_eq!(values[0], 7);
    }
}
