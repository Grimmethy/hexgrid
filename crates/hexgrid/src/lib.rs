#![no_std]

extern crate alloc;

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    #[test]
    fn smoke_alloc_vec() {
        let mut v: Vec<u32> = Vec::new();
        v.push(1);
        v.push(2);
        assert_eq!(v.len(), 2);
    }
}
