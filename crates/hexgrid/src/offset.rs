//! Columns and rows, the way a map is often stored. "Odd" and "even" say which columns or rows are pushed half a hex along.
use crate::Hex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offset {
    OddQ,
    EvenQ,
    OddR,
    EvenR,
}

impl Offset {
    pub const fn to_hex(self, col: i32, row: i32) -> Hex {
        match self {
            Offset::OddQ => Hex::new(col, row - (col - (col & 1)) / 2),
            Offset::EvenQ => Hex::new(col, row - (col + (col & 1)) / 2),
            Offset::OddR => Hex::new(col - (row - (row & 1)) / 2, row),
            Offset::EvenR => Hex::new(col - (row + (row & 1)) / 2, row),
        }
    }

    /// Column and row.
    pub const fn of(self, h: Hex) -> (i32, i32) {
        match self {
            Offset::OddQ => (h.q, h.r + (h.q - (h.q & 1)) / 2),
            Offset::EvenQ => (h.q, h.r + (h.q + (h.q & 1)) / 2),
            Offset::OddR => (h.q + (h.r - (h.r & 1)) / 2, h.r),
            Offset::EvenR => (h.q + (h.r + (h.r & 1)) / 2, h.r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_for_every_kind_and_below_zero() {
        for kind in [Offset::OddQ, Offset::EvenQ, Offset::OddR, Offset::EvenR] {
            for col in -6..7 {
                for row in -6..7 {
                    assert_eq!(kind.of(kind.to_hex(col, row)), (col, row), "{kind:?}");
                }
            }
        }
    }

    #[test]
    fn pushed_along_the_right_way() {
        assert_eq!(Offset::OddQ.to_hex(1, 0), Hex::new(1, 0));
        assert_eq!(Offset::EvenQ.to_hex(1, 0), Hex::new(1, -1));
        assert_eq!(Offset::OddR.to_hex(0, 1), Hex::new(0, 1));
        assert_eq!(Offset::EvenR.to_hex(0, 1), Hex::new(-1, 1));
    }
}
