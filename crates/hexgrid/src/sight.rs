//! Line of sight and field of view on the hex grid.
//!
//! Coordinates are the axial `Hex { q, r }` of [`crate::Hex`], with cube `s = -q - r`.
//!
//! [`line`] walks the cube lerp from `a` to `b` in exact integer arithmetic. When a
//! sample point falls exactly on the boundary between two hexes (a line grazing a
//! shared edge or corner), the tie is resolved by a fixed nudge: every sample point
//! is shifted by a tiny amount in the cube direction `(1, 2, -3)`, far smaller than
//! one hex. So a tie goes toward the hex that the nudge points at. The nudge is the
//! same for every call, so repeated calls give the same path.
//!
//! [`has_line_of_sight`] is symmetric by construction: it requires the walk `a -> b`
//! and the walk `b -> a` to both be clear of blockers. Endpoints never block themselves.
//! A blocker past the target does not hide it, because only the hexes strictly
//! between the two endpoints are checked.
//!
//! Everything here is a pure function of its arguments: no state, no I/O, no timers.

use alloc::vec::Vec;

use crate::Hex;

/// Tie-break nudge in cube coordinates `(q, r, s)`. It sums to zero, so the nudged
/// cube point still lies on the cube plane.
const NUDGE: [i64; 3] = [1, 2, -3];

/// Each nudge unit is `1 / (distance * NUDGE_SCALE)` of a hex. With a scale of 7 the
/// largest nudge (3 units) stays below half the smallest gap between a lerp point and
/// a rounding boundary (`1 / (2 * distance)`), so the nudge only ever decides exact ties.
const NUDGE_SCALE: i64 = 7;

fn cube(h: Hex) -> [i64; 3] {
    let (q, r) = (i64::from(h.q), i64::from(h.r));
    [q, r, -q - r]
}

fn from_cube(c: [i64; 3]) -> Hex {
    Hex::new(c[0] as i32, c[1] as i32)
}

/// The hexes a straight line from `a` to `b` passes through, inclusive of both ends.
///
/// The result has `a.distance(b) + 1` hexes, and each consecutive pair is adjacent.
/// When `a == b` it is just `[a]`. Ties on a shared edge or corner go toward the
/// direction of the nudge `(1, 2, -3)` described in the module docs.
pub fn line(a: Hex, b: Hex) -> Vec<Hex> {
    let steps = a.distance(b);
    if steps <= 0 {
        return [a].to_vec();
    }
    let n = i64::from(steps);
    let den = n * NUDGE_SCALE;
    let (ca, cb) = (cube(a), cube(b));
    let mut out = Vec::with_capacity(steps as usize + 1);
    for i in 0..=n {
        // Sample point `a + (b - a) * i / n`, scaled by `den`, plus the nudge.
        let scaled: [i64; 3] = core::array::from_fn(|k| (ca[k] * n + (cb[k] - ca[k]) * i) * NUDGE_SCALE + NUDGE[k]);
        // Round each axis to the nearest integer (halves rounded up).
        let mut rounded = scaled.map(|v| (2 * v + den).div_euclid(2 * den));
        let err: [i64; 3] = core::array::from_fn(|k| (scaled[k] - rounded[k] * den).abs());
        // The rounded axes may not sum to zero. Correct the axis with the largest
        // rounding error (first one wins on a tie).
        let total: i64 = rounded.iter().sum();
        let fix = (0..3).fold(0, |best, k| if err[k] > err[best] { k } else { best });
        rounded[fix] -= total;
        out.push(from_cube(rounded));
    }
    out
}

/// True when no hex strictly between `a` and `b` blocks sight.
///
/// The check is symmetric: it requires the walk `a -> b` and the walk `b -> a` to
/// both be clear. Endpoints never block themselves, so `a` and `b` are not checked.
/// When `a == b` the answer is always true.
pub fn has_line_of_sight(a: Hex, b: Hex, blocks_sight: impl Fn(Hex) -> bool) -> bool {
    if a == b {
        return true;
    }
    let clear = |from: Hex, to: Hex| {
        let path = line(from, to);
        path[1..path.len() - 1].iter().all(|&h| !blocks_sight(h))
    };
    clear(a, b) && clear(b, a)
}

/// Every hex within `range` steps of `origin` that the origin can see.
///
/// The origin is always included. A blocking hex at the edge of the field is still
/// visible, since it is an endpoint and does not block itself. The result is sorted
/// by distance from the origin, then by `q`, then by `r`, so the output is
/// deterministic. A `range` of 0 or less gives only the origin.
pub fn visible_from(origin: Hex, range: i32, blocks_sight: impl Fn(Hex) -> bool) -> Vec<Hex> {
    let mut out = Vec::new();
    out.push(origin);
    if range <= 0 {
        return out;
    }
    for hex in origin.range(range) {
        if hex != origin && has_line_of_sight(origin, hex, &blocks_sight) {
            out.push(hex);
        }
    }
    out.sort_by_key(|h| (origin.distance(*h), h.q, h.r));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: Hex) -> bool {
        false
    }

    fn sample_blocks(h: Hex) -> bool {
        (h.q * 3 + h.r * 5).rem_euclid(7) == 0 && (h.q, h.r) != (0, 0)
    }

    #[test]
    fn clear_field_line_has_distance_plus_one_hexes_and_adjacent_steps() {
        let all = Hex::default().range(3);
        for &a in &all {
            for &b in &all {
                let path = line(a, b);
                assert_eq!(path.len() as i32, a.distance(b) + 1);
                assert_eq!(path.first(), Some(&a));
                assert_eq!(path.last(), Some(&b));
                for pair in path.windows(2) {
                    assert_eq!(pair[0].distance(pair[1]), 1);
                }
            }
        }
    }

    #[test]
    fn grazing_tie_gives_the_same_line_every_call() {
        let a = Hex::new(0, 0);
        let b = Hex::new(2, -1);
        let first = line(a, b);
        assert_eq!(first, line(a, b));
        assert_eq!(first.len(), 3);
        assert!(first[1] == Hex::new(1, 0) || first[1] == Hex::new(1, -1));
    }

    #[test]
    fn blocker_between_origin_and_target_hides_it() {
        let origin = Hex::new(0, 0);
        let target = Hex::new(2, 0);
        assert!(has_line_of_sight(origin, target, none));
        assert!(!has_line_of_sight(origin, target, |h| h == Hex::new(1, 0)));
    }

    #[test]
    fn blocker_on_the_grazing_tie_hex_hides_it() {
        let a = Hex::new(0, 0);
        let b = Hex::new(2, -1);
        let mid = line(a, b)[1];
        assert!(!has_line_of_sight(a, b, |h| h == mid));
    }

    #[test]
    fn blocker_beside_the_line_does_not_hide_it() {
        // (1, 1) sits next to the path (0,0) -> (2,0) but is not on it.
        assert!(has_line_of_sight(Hex::new(0, 0), Hex::new(2, 0), |h| h == Hex::new(1, 1)));
    }

    #[test]
    fn blocker_behind_the_target_does_not_hide_it() {
        assert!(has_line_of_sight(Hex::new(0, 0), Hex::new(2, 0), |h| h == Hex::new(3, 0)));
    }

    #[test]
    fn blocked_endpoints_do_not_block_themselves() {
        let a = Hex::new(0, 0);
        let b = Hex::new(3, -1);
        assert!(has_line_of_sight(a, b, |h| h == a || h == b));
        assert!(has_line_of_sight(a, a, |_| true));
    }

    #[test]
    fn sight_is_symmetric_on_a_grid_of_cases() {
        let all = Hex::default().range(3);
        let mut blocked = 0;
        for &a in &all {
            for &b in &all {
                let forward = has_line_of_sight(a, b, sample_blocks);
                assert_eq!(forward, has_line_of_sight(b, a, sample_blocks));
                if !forward {
                    blocked += 1;
                }
            }
        }
        assert!(blocked > 0);
    }

    #[test]
    fn range_limit_holds_and_a_clear_field_sees_all_in_range() {
        let origin = Hex::new(-1, 2);
        let seen = visible_from(origin, 3, none);
        assert_eq!(seen.len(), origin.range(3).len());
        assert!(seen.iter().all(|h| h.distance(origin) <= 3));
        assert_eq!(visible_from(origin, 0, none), [origin].to_vec());
        assert_eq!(visible_from(origin, -2, none), [origin].to_vec());
    }

    #[test]
    fn origin_is_visible_even_when_every_neighbour_blocks() {
        let origin = Hex::new(0, 0);
        let seen = visible_from(origin, 2, |h| h.distance(origin) == 1);
        assert!(seen.contains(&origin));
        assert_eq!(seen.first(), Some(&origin));
    }
}
