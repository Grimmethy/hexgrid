//! Influence radius and falloff curves.
//!
//! Pure functions only: the caller supplies the base weights and recomputes when its own
//! inputs change. Everything is integer fixed-point so every machine gives the same answer.
//! Who has influence, and why, is decided by the caller; this module knows only shapes and
//! distances.

use crate::hex::Hex;
use alloc::vec::Vec;

/// Fixed-point value meaning "full" (1.0). Factors and weights are scaled by this.
const FIXED_ONE: u32 = 1 << 16;

/// How a base weight shrinks with hex distance from the centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falloff {
    /// Full weight everywhere inside the radius, nothing beyond it.
    Step,
    /// Falls in a straight line from full at the centre to nothing at the edge.
    Linear,
    /// Full at the centre, then `1 / (1 + d * d)` of full at distance `d`.
    InverseSquare,
}

/// The influence radius: `base` widened by every modifier.
///
/// The total is saturating and never negative: it floors at 0 and caps at `u32::MAX`.
pub fn influence_radius(base: u32, modifiers: &[i32]) -> u32 {
    let total = modifiers.iter().fold(i64::from(base), |acc, &m| acc.saturating_add(i64::from(m)));
    total.clamp(0, i64::from(u32::MAX)) as u32
}

/// Every hex within `radius` steps of `center`, including `center` itself.
///
/// A radius of 0 returns only `center`. A radius above `i32::MAX` is treated as `i32::MAX`.
pub fn hexes_in_influence(center: Hex, radius: u32) -> Vec<Hex> {
    let r = i32::try_from(radius).unwrap_or(i32::MAX);
    center.range(r)
}

/// Weight of one hex in an influence map, as `(hex, value)` pairs in [`hexes_in_influence`] order.
///
/// `weights[d]` is the caller's base weight at hex distance `d` from `center`. A distance with
/// no entry in `weights` gets 0. The value is `weights[d] * factor / FIXED_ONE`, where `factor`
/// is the falloff at that distance, and it never exceeds the base weight, so it cannot wrap.
pub fn influence_map(center: Hex, radius: u32, falloff: Falloff, weights: &[u32]) -> Vec<(Hex, u32)> {
    hexes_in_influence(center, radius)
        .into_iter()
        .map(|hex| {
            let d = center.distance(hex) as u32;
            let w = weights.get(d as usize).copied().unwrap_or(0);
            let f = factor(falloff, d, radius);
            let value = (u64::from(w) * u64::from(f)) / u64::from(FIXED_ONE);
            (hex, value.min(u64::from(u32::MAX)) as u32)
        })
        .collect()
}

/// The falloff factor at `distance`, in `0..=FIXED_ONE`. Zero beyond `radius`.
fn factor(falloff: Falloff, distance: u32, radius: u32) -> u32 {
    if distance > radius {
        return 0;
    }
    match falloff {
        Falloff::Step => FIXED_ONE,
        Falloff::Linear => {
            if radius == 0 {
                FIXED_ONE
            } else {
                (u64::from(FIXED_ONE) * u64::from(radius - distance) / u64::from(radius)) as u32
            }
        }
        Falloff::InverseSquare => {
            let d = u64::from(distance);
            (u64::from(FIXED_ONE) / (1 + d * d)) as u32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: Hex = Hex::new(0, 0);

    #[test]
    fn radius_is_base_when_no_modifiers() {
        assert_eq!(influence_radius(3, &[]), 3);
    }

    #[test]
    fn negative_total_floors_at_zero() {
        assert_eq!(influence_radius(2, &[-5]), 0);
    }

    #[test]
    fn overflow_caps_at_u32_max() {
        assert_eq!(influence_radius(u32::MAX, &[i32::MAX, i32::MAX]), u32::MAX);
    }

    #[test]
    fn radius_zero_is_only_the_centre() {
        assert_eq!(hexes_in_influence(ORIGIN, 0), [ORIGIN].to_vec());
    }

    #[test]
    fn radius_one_is_seven_hexes() {
        assert_eq!(hexes_in_influence(ORIGIN, 1).len(), 7);
    }

    #[test]
    fn step_is_full_inside_and_zero_outside() {
        // radius 4: full at distances 0, 2 and 4; zero at distance 5.
        assert_eq!(factor(Falloff::Step, 0, 4), FIXED_ONE);
        assert_eq!(factor(Falloff::Step, 2, 4), FIXED_ONE);
        assert_eq!(factor(Falloff::Step, 4, 4), FIXED_ONE);
        assert_eq!(factor(Falloff::Step, 5, 4), 0);
    }

    #[test]
    fn linear_full_mid_and_edge() {
        // radius 4: 65536 * (4 - d) / 4. At d = 0 full, at d = 2 half, at d = 4 zero.
        assert_eq!(factor(Falloff::Linear, 0, 4), FIXED_ONE);
        assert_eq!(factor(Falloff::Linear, 2, 4), FIXED_ONE / 2);
        assert_eq!(factor(Falloff::Linear, 4, 4), 0);
        // radius 0 is full at the centre.
        assert_eq!(factor(Falloff::Linear, 0, 0), FIXED_ONE);
    }

    #[test]
    fn inverse_square_full_mid_and_edge() {
        // radius 4: 65536 / (1 + d*d). d = 0 gives 65536, d = 2 gives 65536 / 5 = 13107,
        // d = 4 gives 65536 / 17 = 3855.
        assert_eq!(factor(Falloff::InverseSquare, 0, 4), FIXED_ONE);
        assert_eq!(factor(Falloff::InverseSquare, 2, 4), 13107);
        assert_eq!(factor(Falloff::InverseSquare, 4, 4), 3855);
    }

    #[test]
    fn every_curve_never_increases_with_distance() {
        for falloff in [Falloff::Step, Falloff::Linear, Falloff::InverseSquare] {
            let mut last = u32::MAX;
            for d in 0..=6 {
                let f = factor(falloff, d, 4);
                assert!(f <= last, "{falloff:?} rose at distance {d}");
                last = f;
            }
        }
    }

    #[test]
    fn constant_weights_give_non_increasing_map() {
        let weights = [1000u32; 5];
        for falloff in [Falloff::Step, Falloff::Linear, Falloff::InverseSquare] {
            let map = influence_map(ORIGIN, 4, falloff, &weights);
            for (a, va) in &map {
                for (b, vb) in &map {
                    if ORIGIN.distance(*a) < ORIGIN.distance(*b) {
                        assert!(va >= vb, "{falloff:?} rose outward");
                    }
                }
            }
        }
    }

    #[test]
    fn saturates_at_u32_max_without_wrapping() {
        let map = influence_map(ORIGIN, 0, Falloff::Step, &[u32::MAX]);
        assert_eq!(map, [(ORIGIN, u32::MAX)].to_vec());
    }

    #[test]
    fn short_weights_give_zero_beyond_their_end() {
        // radius 2 with one weight entry: the centre gets it, the ring of distance 1 gets 0.
        let map = influence_map(ORIGIN, 2, Falloff::Step, &[10]);
        for (hex, value) in map {
            if hex == ORIGIN {
                assert_eq!(value, 10);
            } else {
                assert_eq!(value, 0);
            }
        }
    }
}
