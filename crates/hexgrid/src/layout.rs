//! From places on the grid to places in the world and back. The only part of this library that uses fractions.
use crate::Hex;

const ROOT_3: f64 = 1.732_050_807_568_877_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    PointyTop,
    FlatTop,
}

/// `size` is from the middle of a hex to a corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub orientation: Orientation,
    pub size: f64,
    pub origin: (f64, f64),
}

impl Layout {
    pub const fn flat(size: f64) -> Self {
        Self { orientation: Orientation::FlatTop, size, origin: (0., 0.) }
    }

    /// The middle of a hex.
    pub fn hex_to_pixel(&self, h: Hex) -> (f64, f64) {
        let (q, r) = (f64::from(h.q), f64::from(h.r));
        let (x, y) = match self.orientation {
            Orientation::FlatTop => (1.5 * q, ROOT_3 * (r + q / 2.)),
            Orientation::PointyTop => (ROOT_3 * (q + r / 2.), 1.5 * r),
        };
        (self.origin.0 + x * self.size, self.origin.1 + y * self.size)
    }

    /// The hex a point is in.
    pub fn pixel_to_hex(&self, (x, y): (f64, f64)) -> Hex {
        let (x, y) = ((x - self.origin.0) / self.size, (y - self.origin.1) / self.size);
        match self.orientation {
            Orientation::FlatTop => round(x / 1.5, y / ROOT_3 - x / 3.),
            Orientation::PointyTop => round(x / ROOT_3 - y / 3., y / 1.5),
        }
    }

    /// Corner `i` of a hex; corners go round the same way as the neighbours, and corner `i` lies between neighbours `i - 1` and `i`.
    pub fn corner(&self, h: Hex, i: i32) -> (f64, f64) {
        let (a, b) = (self.hex_to_pixel(h.neighbour(i - 1)), self.hex_to_pixel(h.neighbour(i)));
        let c = self.hex_to_pixel(h);
        ((a.0 + b.0 + c.0) / 3., (a.1 + b.1 + c.1) / 3.)
    }
}

fn whole(v: f64) -> i32 {
    if v < 0. {
        (v - 0.5) as i32
    } else {
        (v + 0.5) as i32
    }
}

/// The nearest hex: round all three cube coordinates, then correct the one that moved most.
fn round(q: f64, r: f64) -> Hex {
    let s = -q - r;
    let (rq, rr, rs) = (whole(q), whole(r), whole(s));
    let off = |a: i32, b: f64| (f64::from(a) - b).abs();
    let (dq, dr, ds) = (off(rq, q), off(rr, r), off(rs, s));
    if dq > dr && dq > ds {
        Hex::new(-rr - rs, rr)
    } else if dr > ds {
        Hex::new(rq, -rq - rs)
    } else {
        Hex::new(rq, rr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_both_ways_up() {
        for orientation in [Orientation::FlatTop, Orientation::PointyTop] {
            let l = Layout { orientation, size: 1.7, origin: (3., -2.) };
            for h in Hex::default().range(8) {
                assert_eq!(l.pixel_to_hex(l.hex_to_pixel(h)), h);
            }
        }
    }

    #[test]
    fn corners_are_one_size_away_and_shared_with_the_neighbours() {
        for orientation in [Orientation::FlatTop, Orientation::PointyTop] {
            let l = Layout { orientation, size: 2., origin: (0., 0.) };
            let (h, near) = (Hex::new(2, -1), |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 1e-9);
            let c = l.hex_to_pixel(h);
            for i in 0..6 {
                let p = l.corner(h, i);
                assert!(((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2) - 4.).abs() < 1e-9);
                assert!((0..6).any(|j| near(l.corner(h.neighbour(i), j), p)));
                assert!((0..6).any(|j| near(l.corner(h.neighbour(i - 1), j), p)));
            }
        }
    }
}
