//! Places on the grid. Whole numbers only, so every machine gives the same answer.
use alloc::vec::Vec;
use core::ops::{Add, Mul, Sub};

/// One hex, in axial coordinates. The third cube coordinate is `s = -q - r`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
}

/// The six steps to a neighbour, each a sixth of a turn further round than the last.
pub const STEPS: [Hex; 6] = [Hex::new(1, 0), Hex::new(0, 1), Hex::new(-1, 1), Hex::new(-1, 0), Hex::new(0, -1), Hex::new(1, -1)];

impl Hex {
    pub const fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }

    pub const fn s(self) -> i32 {
        -self.q - self.r
    }

    /// How many steps from one hex to another.
    pub const fn distance(self, to: Hex) -> i32 {
        let (q, r) = (to.q - self.q, to.r - self.r);
        (q.abs() + r.abs() + (q + r).abs()) / 2
    }

    /// The neighbour in one of the six directions of [`STEPS`]; the number wraps round.
    pub const fn neighbour(self, direction: i32) -> Hex {
        let step = STEPS[direction.rem_euclid(6) as usize];
        Hex::new(self.q + step.q, self.r + step.r)
    }

    pub fn neighbours(self) -> [Hex; 6] {
        STEPS.map(|step| self + step)
    }

    /// Everything exactly `radius` steps away, in one walk round. Radius 0 is the hex itself.
    pub fn ring(self, radius: i32) -> Vec<Hex> {
        if radius <= 0 {
            return if radius == 0 { [self].to_vec() } else { Vec::new() };
        }
        let mut at = self + STEPS[4] * radius;
        let mut out = Vec::with_capacity(6 * radius as usize);
        for side in 0..6 {
            for _ in 0..radius {
                out.push(at);
                at = at.neighbour(side);
            }
        }
        out
    }

    /// Everything within `radius` steps, from the middle outwards.
    pub fn range(self, radius: i32) -> Vec<Hex> {
        (0..=radius).flat_map(|r| self.ring(r)).collect()
    }

    /// Turned round `centre` by so many sixths of a turn, the way [`STEPS`] goes.
    pub fn turned(self, centre: Hex, sixths: i32) -> Hex {
        let mut d = self - centre;
        for _ in 0..sixths.rem_euclid(6) {
            d = Hex::new(-d.r, -d.s());
        }
        centre + d
    }
}

impl Add for Hex {
    type Output = Hex;
    fn add(self, o: Hex) -> Hex {
        Hex::new(self.q + o.q, self.r + o.r)
    }
}

impl Sub for Hex {
    type Output = Hex;
    fn sub(self, o: Hex) -> Hex {
        Hex::new(self.q - o.q, self.r - o.r)
    }
}

impl Mul<i32> for Hex {
    type Output = Hex;
    fn mul(self, n: i32) -> Hex {
        Hex::new(self.q * n, self.r * n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_fair_and_never_beaten_by_a_detour() {
        let all = Hex::default().range(3);
        for &a in &all {
            assert_eq!(a.distance(a), 0);
            for &b in &all {
                assert_eq!(a.distance(b), b.distance(a));
                for &c in &all {
                    assert!(a.distance(c) <= a.distance(b) + b.distance(c));
                }
            }
        }
    }

    #[test]
    fn rings_and_ranges_have_the_right_size_and_no_repeats() {
        let c = Hex::new(4, -7);
        for r in 0..9 {
            let ring = c.ring(r);
            assert_eq!(ring.len() as i32, if r == 0 { 1 } else { 6 * r });
            assert!(ring.iter().all(|h| h.distance(c) == r));
            if r > 0 {
                assert!((0..ring.len()).all(|i| ring[i].distance(ring[(i + 1) % ring.len()]) == 1), "a ring is one walk round");
            }
            let mut range = c.range(r);
            range.sort();
            range.dedup();
            assert_eq!(range.len() as i32, 3 * r * (r + 1) + 1);
        }
        assert!(c.ring(-1).is_empty());
    }

    #[test]
    fn six_neighbours_one_step_away_and_directions_wrap() {
        let h = Hex::new(-2, 5);
        assert!(h.neighbours().iter().all(|n| n.distance(h) == 1));
        assert_eq!(h.neighbour(7), h.neighbour(1));
        assert_eq!(h.neighbour(-1), h.neighbour(5));
        assert!((0..6).all(|d| h.neighbour(d).turned(h, 1) == h.neighbour(d + 1)));
    }

    #[test]
    fn turning_six_times_changes_nothing() {
        let (c, h) = (Hex::new(1, 1), Hex::new(5, -3));
        assert_eq!(h.turned(c, 6), h);
        assert_eq!(h.turned(c, 2).turned(c, -2), h);
        assert_eq!(h.turned(c, 1).distance(c), h.distance(c));
    }
}
