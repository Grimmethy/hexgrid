//! What a web page calls. Numbers go in as arguments; anything longer comes back as a list of 32-bit fractions in the module's own memory:
//! the call returns how many there are and [`list`] says where they start. One arena at a time.
use hexgrid_arena::{Arena, Ground, Options, Thing};
use std::sync::{Mutex, MutexGuard};

struct State {
    arena: Option<Arena>,
    list: Vec<f32>,
}
static STATE: Mutex<State> = Mutex::new(State { arena: None, list: Vec::new() });

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Numbers for each tile: x, z, ground, thing, height in the middle, height of the six corners.
pub const TILE: usize = 11;

fn say(s: &mut State, items: &[f64]) -> usize {
    s.list = items.iter().map(|&v| v as f32).collect();
    items.len()
}

/// Build an arena and list its tiles.
#[no_mangle]
pub extern "C" fn make(radius: i32, seed: u32, size: f64, hills: f64, bare: f64, trees: f64) -> usize {
    let arena = Arena::new(Options { radius, seed, size, hills, bare, trees });
    let mut out = Vec::with_capacity(arena.tiles.len() * TILE);
    for t in &arena.tiles {
        let (x, z) = arena.middle(t.hex);
        let ground = [Ground::Grass, Ground::Dirt, Ground::Stone].iter().position(|g| *g == t.ground);
        let kinds = [Thing::Nothing, Thing::Yard, Thing::Fence, Thing::House, Thing::Gate, Thing::Scarecrow, Thing::Hovel, Thing::Doorstep, Thing::Tree];
        let thing = kinds.iter().position(|k| *k == t.thing);
        out.extend([x, z, ground.unwrap_or(0) as f64, thing.unwrap_or(0) as f64, t.middle]);
        out.extend(t.corners);
    }
    let mut s = state();
    s.arena = Some(arena);
    say(&mut s, &out)
}

/// Where the last list starts.
#[no_mangle]
pub extern "C" fn list() -> *const f32 {
    state().list.as_ptr()
}

/// The two ends of every rail: x, z, x, z.
#[no_mangle]
pub extern "C" fn rails() -> usize {
    let mut s = state();
    let out: Vec<f64> = s.arena.iter().flat_map(|a| a.rails.iter().flat_map(|r| [a.middle(r.0), a.middle(r.1)])).flat_map(|p| [p.0, p.1]).collect();
    say(&mut s, &out)
}

/// The door of the hovel, and the height of the land outside: x, z, y.
#[no_mangle]
pub extern "C" fn door() -> usize {
    let mut s = state();
    let out: Vec<f64> = s.arena.iter().flat_map(|a| [a.door().0, a.door().1, a.lowest()]).collect();
    say(&mut s, &out)
}

#[no_mangle]
pub extern "C" fn ground(x: f64, z: f64) -> f64 {
    state().arena.as_ref().map_or(0., |a| a.ground((x, z)))
}

/// Walk from one place towards another: x, z of where that ends.
#[no_mangle]
pub extern "C" fn walk(x: f64, z: f64, to_x: f64, to_z: f64, wide: f64) -> usize {
    let mut s = state();
    let p = s.arena.as_ref().map_or((to_x, to_z), |a| a.walk((x, z), (to_x, to_z), wide));
    say(&mut s, &[p.0, p.1])
}

/// Where to head now to get there: x, z.
#[no_mangle]
pub extern "C" fn way(x: f64, z: f64, to_x: f64, to_z: f64, wide: f64) -> usize {
    let mut s = state();
    let p = s.arena.as_mut().map_or((to_x, to_z), |a| a.way((x, z), (to_x, to_z), wide));
    say(&mut s, &[p.0, p.1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_gets_what_the_arena_says() {
        let a = Arena::new(Options { radius: 9, seed: 5, ..Options::default() });
        assert_eq!(make(9, 5, 1., 0.35, 0.2, 0.05), a.tiles.len() * TILE);
        let first: Vec<f32> = state().list[..TILE].to_vec();
        assert_eq!(first[..4], [0., 0., first[2], 1.]);
        assert_eq!(rails(), a.rails.len() * 4);
        assert_eq!(door(), 3);
        assert_eq!(state().list[0], a.door().0 as f32);
        assert_eq!(ground(4.2, -3.1), a.ground((4.2, -3.1)));
        assert_eq!(walk(0., 0., 99., 0., 0.2), 2);
        assert_eq!(state().list[0], a.walk((0., 0.), (99., 0.), 0.2).0 as f32);
        assert!(!list().is_null());
    }
}
