//! Shortest paths and travel range over the hex grid. Pure functions: every call stands alone and keeps no state.

use alloc::collections::{BTreeMap, BinaryHeap};
use alloc::vec::Vec;
use core::cmp::Reverse;

use crate::hex::Hex;

/// A route from one hex to another, with its total cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    /// Every hex on the route, from start to goal, both included.
    pub hexes: Vec<Hex>,
    /// The sum of the step costs of every hex entered after the start.
    pub cost: u32,
}

/// Heuristic: steps to the goal times `min_cost`, or `None` if it overflows `u32`.
fn heuristic(from: Hex, goal: Hex, min_cost: u32) -> Option<u32> {
    u32::try_from(from.distance(goal)).ok()?.checked_mul(min_cost)
}

/// Finds the cheapest route from `start` to `goal` using A*.
///
/// `cost` gives the cost of entering a hex; `None` means the hex is blocked. The start hex costs nothing.
/// Ties on the same estimate are broken by the fixed [`Hex`] order, so the same input always gives the same path.
///
/// The hex-distance heuristic is only admissible when `min_cost` is at most the smallest real step cost,
/// which is `1` for the standard case. Callers must pass a `min_cost` that meets this; it is not checked.
/// Returns `None` if the goal is blocked, unreachable, or a cost sum overflows `u32`.
pub fn find_path(start: Hex, goal: Hex, min_cost: u32, cost: impl Fn(Hex) -> Option<u32>) -> Option<Path> {
    cost(goal)?;
    let mut best: BTreeMap<Hex, u32> = BTreeMap::new();
    let mut came_from: BTreeMap<Hex, Hex> = BTreeMap::new();
    let mut open = BinaryHeap::new();
    best.insert(start, 0);
    open.push(Reverse((heuristic(start, goal, min_cost)?, start)));
    while let Some(Reverse((f, at))) = open.pop() {
        let Some(&g) = best.get(&at) else { continue };
        let Some(h) = heuristic(at, goal, min_cost) else { continue };
        if g.checked_add(h) != Some(f) {
            continue;
        }
        if at == goal {
            let mut hexes = Vec::new();
            let mut step = goal;
            hexes.push(step);
            while step != start {
                step = *came_from.get(&step)?;
                hexes.push(step);
            }
            hexes.reverse();
            return Some(Path { hexes, cost: g });
        }
        for next in at.neighbours() {
            let Some(step) = cost(next) else { continue };
            let Some(ng) = g.checked_add(step) else { continue };
            if best.get(&next).is_some_and(|&old| old <= ng) {
                continue;
            }
            let Some(nh) = heuristic(next, goal, min_cost) else { continue };
            let Some(nf) = ng.checked_add(nh) else { continue };
            best.insert(next, ng);
            came_from.insert(next, at);
            open.push(Reverse((nf, next)));
        }
    }
    None
}

/// Every hex reachable from `start` for a total cost of at most `budget` (flood fill, Dijkstra).
///
/// `start` is included at cost 0. `budget` is inclusive. Blocked hexes (`None`) are never entered.
/// The result is sorted by `(cost, hex)`, so the output is deterministic.
pub fn reachable_within(start: Hex, budget: u32, cost: impl Fn(Hex) -> Option<u32>) -> Vec<(Hex, u32)> {
    let mut best: BTreeMap<Hex, u32> = BTreeMap::new();
    let mut open = BinaryHeap::new();
    best.insert(start, 0);
    open.push(Reverse((0u32, start)));
    while let Some(Reverse((g, at))) = open.pop() {
        if best.get(&at) != Some(&g) {
            continue;
        }
        for next in at.neighbours() {
            let Some(step) = cost(next) else { continue };
            let Some(ng) = g.checked_add(step) else { continue };
            if ng > budget || best.get(&next).is_some_and(|&old| old <= ng) {
                continue;
            }
            best.insert(next, ng);
            open.push(Reverse((ng, next)));
        }
    }
    let mut out: Vec<(Hex, u32)> = best.into_iter().collect();
    out.sort_by_key(|&(hex, c)| (c, hex));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_line_is_the_direct_route() {
        let start = Hex::new(0, 0);
        let goal = Hex::new(3, 0);
        let path = find_path(start, goal, 1, |_| Some(1)).expect("open ground has a path");
        assert_eq!(path.cost, 3);
        assert_eq!(path.hexes.len(), 4);
        assert_eq!(path.hexes.first(), Some(&start));
        assert_eq!(path.hexes.last(), Some(&goal));
        assert!(path.hexes.windows(2).all(|w| w[0].distance(w[1]) == 1));
    }

    #[test]
    fn detour_round_an_obstacle() {
        let obstacle = Hex::new(1, 0);
        let path = find_path(Hex::new(0, 0), Hex::new(2, 0), 1, |h| if h == obstacle { None } else { Some(1) }).expect("a detour exists");
        assert_eq!(path.cost, 3);
        assert!(!path.hexes.contains(&obstacle));
        assert!(path.hexes.windows(2).all(|w| w[0].distance(w[1]) == 1));
    }

    #[test]
    fn unreachable_goal_returns_none() {
        let goal = Hex::new(2, 0);
        // The world is bounded to radius 4 (A* on an unbounded plane would never stop), and every
        // neighbour of the goal is blocked, so nothing can enter the goal.
        let walled = |h: Hex| {
            if h.distance(Hex::default()) > 4 || h.distance(goal) == 1 {
                None
            } else {
                Some(1)
            }
        };
        assert!(find_path(Hex::new(0, 0), goal, 1, walled).is_none());
        // A blocked goal itself is also unreachable.
        assert!(find_path(Hex::new(0, 0), goal, 1, |h| if h == goal { None } else { Some(1) }).is_none());
    }

    #[test]
    fn weighted_terrain_prefers_the_cheaper_longer_route() {
        // Direct route: enter (1,0) at 10, then (2,0) at 1, total 11.
        // Detour: (1,-1) at 1, (2,-1) at 1, (2,0) at 1, total 3.
        let cost = |h: Hex| Some(if h == Hex::new(1, 0) { 10 } else { 1 });
        let path = find_path(Hex::new(0, 0), Hex::new(2, 0), 1, cost).expect("a route exists");
        assert_eq!(path.cost, 3);
        assert!(!path.hexes.contains(&Hex::new(1, 0)));
        assert_eq!(path.hexes.len(), 4);
    }

    #[test]
    fn same_input_gives_identical_path() {
        let cost = |h: Hex| if h == Hex::new(1, 0) || h == Hex::new(0, 1) { None } else { Some(1) };
        let first = find_path(Hex::new(0, 0), Hex::new(4, -2), 1, cost);
        let second = find_path(Hex::new(0, 0), Hex::new(4, -2), 1, cost);
        assert!(first.is_some());
        assert_eq!(first, second);
    }

    #[test]
    fn reachable_within_respects_budget_and_costs() {
        let start = Hex::new(0, 0);
        let got = reachable_within(start, 2, |_| Some(1));
        let mut want: Vec<(Hex, u32)> = start.range(2).into_iter().map(|h| (h, start.distance(h) as u32)).collect();
        want.sort_by_key(|&(h, c)| (c, h));
        assert_eq!(got, want);
        assert_eq!(got.first(), Some(&(start, 0)));

        // Blocking one neighbour removes it, and the budget of 1 is inclusive.
        let blocked = Hex::new(1, 0);
        let near = reachable_within(start, 1, |h| if h == blocked { None } else { Some(1) });
        assert_eq!(near.len(), 6);
        assert!(!near.iter().any(|&(h, _)| h == blocked));
        assert!(near.iter().all(|&(_, c)| c <= 1));
    }
}
