use hexgrid::Hex;
use hexgrid_arena::{Arena, Ground, Options, Thing, SMALLEST};

fn many(mut check: impl FnMut(Arena)) {
    for seed in 0..60 {
        for radius in [SMALLEST, 14, 24] {
            check(Arena::new(Options { seed, radius, ..Options::default() }));
        }
    }
}
fn count(a: &Arena, thing: Thing) -> usize {
    a.tiles.iter().filter(|t| t.thing == thing).count()
}

#[test]
fn round_with_a_whole_wall() {
    many(|a| {
        let r = a.options.radius;
        assert_eq!(a.tiles.len() as i32, 3 * r * (r + 1) + 1);
        assert!(a.tiles.iter().all(|t| (t.ground == Ground::Stone) == (t.hex.distance(a.start) == r)));
        assert!(a.tiles.iter().all(|t| t.ground != Ground::Stone || t.thing == Thing::Nothing));
    });
    assert_eq!(Arena::new(Options { radius: 2, ..Options::default() }).options.radius, SMALLEST);
}

#[test]
fn a_farmstead_like_the_one_in_elementals() {
    many(|a| {
        assert_eq!((count(&a, Thing::Yard), count(&a, Thing::House), count(&a, Thing::Gate), count(&a, Thing::Scarecrow)), (10, 1, 1, 1));
        let yard: Vec<Hex> = a.tiles.iter().filter(|t| t.thing == Thing::Yard).map(|t| t.hex).collect();
        assert!(yard.contains(&a.start));
        for n in yard.iter().flat_map(|h| h.neighbours()) {
            assert!(matches!(a.tile(n).unwrap().thing, Thing::Yard | Thing::Fence | Thing::House | Thing::Gate), "a hole in the fence");
        }
        assert!(a.gate.distance(a.house) > 1);
    });
}

fn there_and_home(radius: i32, seeds: std::ops::Range<u32>) {
    for seed in seeds {
        let mut a = Arena::new(Options { seed, radius, ..Options::default() });
        assert_eq!(a.hovel.distance(a.start), a.options.radius - 3);
        let (door, start) = (a.door(), a.middle(a.start));
        assert!(a.clear(door, door, 0.2), "the door is blocked");
        for (from, to) in [(door, start), (start, door)] {
            let (mut p, mut w, mut steps) = (from, from, 0);
            while (p.0 - to.0).hypot(p.1 - to.1) > 0.2 {
                if steps % 4 == 0 {
                    w = a.way(p, to, 0.2);
                }
                let d = (w.0 - p.0).hypot(w.1 - p.1).max(1e-9);
                let go = d.min(0.05);
                p = a.walk(p, (p.0 + (w.0 - p.0) / d * go, p.1 + (w.1 - p.1) / d * go), 0.2);
                steps += 1;
                assert!(steps < 4000, "stuck at {p:?} seed {} radius {}", a.options.seed, a.options.radius);
            }
            assert!(f64::from(steps) * 0.05 < 2. * (from.0 - to.0).hypot(from.1 - to.1), "a silly detour");
        }
    }
}
#[test]
fn goblins_reach_you_and_get_home_small() {
    there_and_home(SMALLEST, 0..60);
}
#[test]
fn goblins_reach_you_and_get_home_middling() {
    there_and_home(14, 0..60);
}
#[test]
fn goblins_reach_you_and_get_home_large() {
    there_and_home(24, 0..30);
}
#[test]
fn goblins_reach_you_and_get_home_large_too() {
    there_and_home(24, 30..60);
}

#[test]
fn nothing_walks_through_the_wall_a_fence_or_a_house() {
    many(|a| {
        for i in 0..24 {
            let (s, c) = (f64::from(i) * 0.2618).sin_cos();
            let far = a.walk(a.middle(a.start), (c * 99., s * 99.), 0.2);
            let t = a.tile(hexgrid::Layout::flat(a.options.size).pixel_to_hex(far)).expect("got out");
            assert!(t.ground != Ground::Stone);
            let house = a.middle(a.house);
            assert!((far.0 - house.0).hypot(far.1 - house.1) > 1.1);
        }
        let (rail, start) = (a.rails[0], a.middle(a.start));
        let (p, q) = (a.middle(rail.0), a.middle(rail.1));
        let mid = ((p.0 + q.0) / 2., (p.1 + q.1) / 2.);
        assert!(!a.clear(start, (mid.0 * 2. - start.0, mid.1 * 2. - start.1), 0.2), "walked through a rail");
    });
}

#[test]
fn slopes_without_steps_and_flat_ground_to_build_on() {
    many(|a| {
        for t in &a.tiles {
            let (x, z) = a.middle(t.hex);
            assert!((a.ground((x, z)) - t.middle).abs() < 1e-9);
            if matches!(t.thing, Thing::Yard | Thing::House | Thing::Gate) {
                assert_eq!(t.middle, 0.);
            }
        }
        let mut last = a.ground((0., 0.));
        for i in 1..(a.options.radius * 100) {
            let now = a.ground((f64::from(i) * 0.012, f64::from(i) * 0.007));
            assert!((now - last).abs() < 0.03, "a step of {}", now - last);
            last = now;
        }
    });
    let flat = Arena::new(Options { hills: 0., ..Options::default() });
    assert!(flat.tiles.iter().all(|t| t.middle == 0. && t.corners == [0.; 6]));
}

#[test]
fn the_sliders_do_something_and_the_same_seed_is_the_same_arena() {
    let with = |f: fn(&mut Options)| {
        let mut o = Options { radius: 20, ..Options::default() };
        f(&mut o);
        Arena::new(o)
    };
    let dirt = |a: &Arena| a.tiles.iter().filter(|t| t.ground == Ground::Dirt).count();
    assert!(dirt(&with(|o| o.bare = 0.)) < dirt(&with(|o| o.bare = 0.4)));
    assert!(dirt(&with(|o| o.bare = 0.4)) < dirt(&with(|o| o.bare = 1.)));
    assert_eq!(count(&with(|o| o.trees = 0.), Thing::Tree), 0);
    assert!(count(&with(|o| o.trees = 0.3), Thing::Tree) > 3 * count(&with(|_| ()), Thing::Tree));
    assert_eq!(with(|_| ()).tiles, with(|_| ()).tiles);
    assert_ne!(with(|_| ()).tiles, with(|o| o.seed = 2).tiles);
}

#[test]
fn nobody_stands_half_inside_a_wall_or_a_house() {
    let a = Arena::new(Options { trees: 0., ..Options::default() });
    for t in a.tiles.iter().filter(|t| t.ground != Ground::Stone && matches!(t.thing, Thing::Nothing | Thing::Yard)) {
        for n in t.hex.neighbours().into_iter().filter_map(|h| a.tile(h)) {
            if n.ground == Ground::Stone || n.thing == Thing::House {
                let (c, at) = (a.middle(n.hex), a.walk(a.middle(t.hex), a.middle(n.hex), 0.2));
                assert!((at.0 - c.0).hypot(at.1 - c.1) > 1.1, "{at:?} is too close to {c:?}");
            }
        }
    }
    // a spot in the open tile, but closer to the wall than anybody is thin
    let wall = a.tiles.iter().find(|t| t.ground == Ground::Stone && t.hex.q > 0 && t.hex.r == 0).expect("a corner of the wall");
    let (c, inner) = (a.middle(wall.hex), a.middle(wall.hex + hexgrid::Hex::new(-1, 0)));
    let p = (c.0 + (inner.0 - c.0) * 0.55, c.1 + (inner.1 - c.1) * 0.55);
    assert!(!a.clear(p, p, 0.2));
}
