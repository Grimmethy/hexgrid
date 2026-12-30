//! A round arena on a hex grid. You start in a fenced farmstead in the middle; the goblins live in a hovel near the wall.
//! The recipe follows the arena of the Elementals game. The same options always give the same arena.
use hexgrid::{hex::STEPS, Hex, Layout};
use std::collections::{HashMap, VecDeque};

/// Everything that can be tried out. Lengths are in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    /// Steps from the middle to the wall.
    pub radius: i32,
    pub seed: u32,
    /// From the middle of a tile to its corner.
    pub size: f64,
    /// How much higher one level is than the next.
    pub hills: f64,
    /// How much of the ground is bare, from 0 to 1.
    pub bare: f64,
    /// The share of grass tiles with a tree.
    pub trees: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self { radius: 14, seed: 1, size: 1., hills: 0.35, bare: 0.2, trees: 0.05 }
    }
}

/// The smallest arena that has room for a yard and a hovel that is out of sight of it.
pub const SMALLEST: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Grass,
    Dirt,
    Stone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Nothing,
    Yard,
    Fence,
    House,
    Gate,
    Scarecrow,
    Hovel,
    /// Kept clear, so goblins can get out of the door.
    Doorstep,
    Tree,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub hex: Hex,
    pub ground: Ground,
    pub thing: Thing,
    pub level: i32,
    pub middle: f64,
    pub corners: [f64; 6],
}

type Point = (f64, f64);

pub struct Arena {
    pub options: Options,
    pub tiles: Vec<Tile>,
    pub start: Hex,
    pub house: Hex,
    pub gate: Hex,
    pub hovel: Hex,
    /// Pairs of neighbours with a fence between them.
    pub rails: Vec<(Hex, Hex)>,
    at: Places,
    layout: Layout,
    /// Tiles with something to bump into close by.
    busy: Vec<bool>,
    steps: Option<(Hex, HashMap<Hex, u32>)>,
}

/// Where each hex is in the list of tiles.
struct Places(i32, Vec<Option<usize>>);
impl Places {
    fn new(radius: i32, tiles: &[Tile]) -> Self {
        let mut p = Self(radius, vec![None; ((2 * radius + 1) * (2 * radius + 1)) as usize]);
        for (i, t) in tiles.iter().enumerate() {
            let n = p.number(t.hex).expect("inside the wall");
            p.1[n] = Some(i);
        }
        p
    }
    fn number(&self, h: Hex) -> Option<usize> {
        (h.q.abs() <= self.0 && h.r.abs() <= self.0).then(|| ((h.q + self.0) * (2 * self.0 + 1) + h.r + self.0) as usize)
    }
    fn get(&self, h: Hex) -> Option<usize> {
        self.1[self.number(h)?]
    }
    fn of(&self, h: Hex) -> usize {
        self.get(h).expect("inside the wall")
    }
}

/// A small dice box: the same seed always rolls the same.
struct Dice(u32);
impl Dice {
    fn roll(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        mix(self.0)
    }
    fn below(&mut self, n: usize) -> usize {
        self.roll() as usize % n
    }
    fn chance(&mut self) -> f64 {
        f64::from(self.roll()) / 4_294_967_296.
    }
}

fn mix(mut v: u32) -> u32 {
    v = (v ^ (v >> 16)).wrapping_mul(0x21f0_aaad);
    v = (v ^ (v >> 15)).wrapping_mul(0x735a_2d97);
    v ^ (v >> 15)
}

/// Rolling hills: smooth, between -1 and 1, 0 on every whole point.
fn hills(seed: u32, x: f64, y: f64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let slope = |i: f64, j: f64| {
        let v = mix(mix(seed ^ (i as i32 as u32).wrapping_mul(0x9e37_79b1)) ^ (j as i32 as u32).wrapping_mul(0x85eb_ca77));
        let (s, c) = (f64::from(v) / 4_294_967_296. * std::f64::consts::TAU).sin_cos();
        c * (x - i) + s * (y - j)
    };
    let ease = |t: f64| t * t * t * (t * (t * 6. - 15.) + 10.);
    let along = |a: f64, b: f64, t: f64| a + (b - a) * ease(t);
    let top = along(slope(x0, y0), slope(x0 + 1., y0), fx);
    let low = along(slope(x0, y0 + 1.), slope(x0 + 1., y0 + 1.), fx);
    (along(top, low, fy) * std::f64::consts::SQRT_2).clamp(-1., 1.)
}

const EVERY: f64 = 0.05;
const YARD: usize = 10;

impl Arena {
    pub fn new(options: Options) -> Self {
        let mut o = options;
        o.radius = o.radius.max(SMALLEST);
        let (mut dice, layout, start) = (Dice(o.seed), Layout::flat(o.size), Hex::default());
        let mut tiles: Vec<Tile> = start
            .range(o.radius)
            .into_iter()
            .map(|hex| {
                let (x, z) = Layout::flat(1.).hex_to_pixel(hex);
                let n = hills(o.seed, x / 1.5 * EVERY * 2. + 0.37, z / 1.5 * EVERY * 2. + 0.61);
                let ground = match hex.distance(start) == o.radius {
                    true => Ground::Stone,
                    false if n > 0.6 - o.bare * 1.6 => Ground::Dirt,
                    false => Ground::Grass,
                };
                Tile { hex, ground, thing: Thing::Nothing, level: ((n + 1.) * 3.).floor().clamp(0., 5.) as i32, middle: 0., corners: [0.; 6] }
            })
            .collect();
        let at = Places::new(o.radius, &tiles);

        // the yard grows from the middle, a little ragged
        let mut yard = vec![start];
        let mut i = 0;
        while yard.len() < YARD {
            let mut near = yard[i].neighbours();
            for k in (1..6).rev() {
                near.swap(k, dice.below(k + 1));
            }
            for n in near {
                if yard.len() < YARD && !yard.contains(&n) {
                    yard.push(n);
                }
            }
            i += 1;
        }
        let mut round: Vec<Hex> = Vec::new();
        for n in yard.iter().flat_map(|h| h.neighbours()) {
            if !yard.contains(&n) && !round.contains(&n) {
                round.push(n);
            }
        }
        // the hovel stands two steps from the wall, on any side; the gate faces it, so you see what comes
        let far = start.ring(o.radius - 3);
        let hovel = far[dice.below(far.len())];
        let to_wall = |h: Hex| {
            let (a, b) = (layout.hex_to_pixel(h), layout.hex_to_pixel(hovel));
            (a.0 - b.0).hypot(a.1 - b.1)
        };
        let gate = *round.iter().min_by(|a, b| to_wall(**a).total_cmp(&to_wall(**b))).expect("a yard has an edge");
        let walls: Vec<Hex> = round.iter().copied().filter(|h| h.distance(gate) > 1).collect();
        let house = walls[dice.below(walls.len())];
        let outside: Vec<Hex> = house.neighbours().into_iter().filter(|n| !yard.contains(n) && !round.contains(n)).collect();
        let scarecrow = outside[dice.below(outside.len())];

        let mut put = |h: Hex, thing: Thing| tiles[at.of(h)].thing = thing;
        yard.iter().for_each(|&h| put(h, Thing::Yard));
        round.iter().for_each(|&h| put(h, Thing::Fence));
        put(gate, Thing::Gate);
        put(house, Thing::House);
        put(scarecrow, Thing::Scarecrow);
        hovel.neighbours().into_iter().for_each(|h| put(h, Thing::Doorstep));
        put(hovel, Thing::Hovel);

        // flat ground to build on
        let (home, den) = (tiles[at.of(start)].level, tiles[at.of(hovel)].level);
        for t in &mut tiles {
            t.level = match t.thing {
                Thing::Yard | Thing::Fence | Thing::Gate | Thing::House | Thing::Scarecrow => home,
                Thing::Hovel | Thing::Doorstep => den,
                _ => t.level,
            } - home;
            t.middle = f64::from(t.level) * o.hills;
            if t.ground == Ground::Grass && t.thing == Thing::Nothing && dice.chance() < o.trees {
                t.thing = Thing::Tree;
            }
        }
        // slopes, not steps: a corner is as high as the tiles that meet there
        for i in 0..tiles.len() {
            for c in 0..6 {
                let around = [tiles[i].hex, tiles[i].hex.neighbour(c - 1), tiles[i].hex.neighbour(c)];
                let heights: Vec<f64> = around.iter().filter_map(|&h| at.get(h)).map(|j| tiles[j].middle).collect();
                tiles[i].corners[c as usize] = heights.iter().sum::<f64>() / heights.len() as f64;
            }
        }
        let fenced = |h: Hex| at.get(h).is_some_and(|i| matches!(tiles[i].thing, Thing::Fence | Thing::House));
        let rails = round.iter().flat_map(|&a| STEPS[..3].iter().map(move |&s| (a, a + s))).filter(|&(a, b)| fenced(a) && fenced(b)).collect();
        let mut arena = Self { options: o, tiles, start, house, gate, hovel, rails, at, layout, busy: Vec::new(), steps: None };
        let solid = |h: Hex| arena.tile(h).is_none_or(|t| arena.keeps(t) > 0.);
        arena.busy = arena.tiles.iter().map(|t| t.hex.range(2).into_iter().any(solid)).collect();
        arena
    }

    pub fn middle(&self, h: Hex) -> Point {
        self.layout.hex_to_pixel(h)
    }

    pub fn tile(&self, h: Hex) -> Option<&Tile> {
        self.at.get(h).map(|i| &self.tiles[i])
    }

    /// How high the ground is here. Outside the wall it is the height at the nearest edge of the map.
    pub fn ground(&self, p: Point) -> f64 {
        let h = self.layout.pixel_to_hex(p);
        let Some(t) = self.tile(h) else {
            return self.lowest();
        };
        let c = self.middle(h);
        let v = (p.0 - c.0, p.1 - c.1);
        for i in 0..6 {
            let (a, b) = (self.layout.corner(h, i), self.layout.corner(h, i + 1));
            let (a, b) = ((a.0 - c.0, a.1 - c.1), (b.0 - c.0, b.1 - c.1));
            let all = a.0 * b.1 - a.1 * b.0;
            let (fa, fb) = ((v.0 * b.1 - v.1 * b.0) / all, (a.0 * v.1 - a.1 * v.0) / all);
            if fa >= -1e-9 && fb >= -1e-9 {
                return t.middle + fa * (t.corners[i as usize] - t.middle) + fb * (t.corners[(i as usize + 1) % 6] - t.middle);
            }
        }
        t.middle
    }

    /// The height of the land outside, just below the lowest place inside.
    pub fn lowest(&self) -> f64 {
        self.tiles.iter().map(|t| t.middle).fold(f64::MAX, f64::min) - 0.15
    }

    /// How far a thing keeps you from its middle.
    fn keeps(&self, t: &Tile) -> f64 {
        let s = self.options.size;
        match (t.ground, t.thing) {
            (Ground::Stone, _) => 0.92 * s,
            (_, Thing::House) => 0.95 * s,
            (_, Thing::Hovel) => s,
            (_, Thing::Tree) => 0.2,
            (_, Thing::Scarecrow) => 0.16,
            (_, Thing::Fence) => 0.07,
            _ => 0.,
        }
    }

    /// The nearest free place to `p` for somebody this wide.
    fn pushed(&self, mut p: Point, wide: f64) -> Point {
        let here = self.layout.pixel_to_hex(p);
        if self.at.get(here).is_some_and(|i| !self.busy[i]) {
            return p;
        }
        for _ in 0..3 {
            for h in here.range(2) {
                if let Some(t) = self.tile(h) {
                    let keep = self.keeps(t);
                    if keep > 0. {
                        p = away(p, self.middle(h), keep + wide);
                    }
                }
            }
            for &(a, b) in &self.rails {
                if a.distance(here) < 3 {
                    p = away(p, nearest(self.middle(a), self.middle(b), p), 0.05 + wide);
                }
            }
        }
        p
    }

    /// Walk from one place towards another, in steps too short to jump a fence, and slide along what is in the way.
    pub fn walk(&self, from: Point, to: Point, wide: f64) -> Point {
        let far = (to.0 - from.0).hypot(to.1 - from.1);
        let n = (far / 0.1).ceil().max(1.);
        let mut p = from;
        for _ in 0..n as usize {
            p = self.pushed((p.0 + (to.0 - from.0) / n, p.1 + (to.1 - from.1) / n), wide);
        }
        p
    }

    /// Whether somebody this wide can go straight there.
    pub fn clear(&self, from: Point, to: Point, wide: f64) -> bool {
        let n = ((to.0 - from.0).hypot(to.1 - from.1) / 0.15).ceil().max(1.);
        (1..=n as usize).all(|i| {
            let p = (from.0 + (to.0 - from.0) * i as f64 / n, from.1 + (to.1 - from.1) * i as f64 / n);
            let q = self.pushed(p, wide);
            (p.0 - q.0).abs() + (p.1 - q.1).abs() < 1e-9
        })
    }

    fn open(&self, h: Hex) -> bool {
        self.tile(h)
            .is_some_and(|t| t.ground != Ground::Stone && !matches!(t.thing, Thing::Fence | Thing::House | Thing::Hovel | Thing::Tree | Thing::Scarecrow))
    }

    /// Where to head now, to get from one place to another round everything in between. The steps are counted once for each goal tile.
    pub fn way(&mut self, from: Point, to: Point, wide: f64) -> Point {
        if self.clear(from, to, wide) {
            return to;
        }
        let goal = self.layout.pixel_to_hex(to);
        if self.steps.as_ref().map(|s| s.0) != Some(goal) {
            let (mut steps, mut next) = (HashMap::from([(goal, 0)]), VecDeque::from([goal]));
            while let Some(h) = next.pop_front() {
                let n = steps[&h] + 1;
                for k in h.neighbours() {
                    if self.open(k) && !steps.contains_key(&k) {
                        steps.insert(k, n);
                        next.push_back(k);
                    }
                }
            }
            self.steps = Some((goal, steps));
        }
        let steps = &self.steps.as_ref().expect("just counted").1;
        let (mut h, mut best) = (self.layout.pixel_to_hex(from), None);
        for _ in 0..8 {
            let near = h.neighbours().into_iter().filter(|n| steps.contains_key(n));
            // the first step has to be on this side of the fence
            let first = near.clone().filter(|_| best.is_none()).filter(|&n| self.clear(from, self.middle(n), wide)).min_by_key(|n| (steps[n], *n));
            let Some(n) = first.or_else(|| near.min_by_key(|n| (steps[n], *n))) else { break };
            if best.is_some() && steps.get(&h).is_some_and(|s| *s <= steps[&n]) {
                break;
            }
            let p = self.middle(n);
            if best.is_some() && !self.clear(from, p, wide) {
                break;
            }
            (h, best) = (n, Some(p));
        }
        best.unwrap_or(to)
    }

    /// Just outside the hovel, on the side that faces the farmstead.
    pub fn door(&self) -> Point {
        let (c, s) = (self.middle(self.hovel), self.middle(self.start));
        let d = (s.0 - c.0).hypot(s.1 - c.1);
        (c.0 + (s.0 - c.0) / d * 1.45 * self.options.size, c.1 + (s.1 - c.1) / d * 1.45 * self.options.size)
    }
}

/// `p`, moved out to at least `keep` from `c`.
fn away(p: Point, c: Point, keep: f64) -> Point {
    let (dx, dz) = (p.0 - c.0, p.1 - c.1);
    let d = dx.hypot(dz);
    match d {
        _ if d >= keep => p,
        _ if d < 1e-6 => (c.0 + keep, c.1),
        _ => (c.0 + dx / d * keep, c.1 + dz / d * keep),
    }
}

/// The place nearest to `p` on the line from `a` to `b`.
fn nearest(a: Point, b: Point, p: Point) -> Point {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
    (a.0 + dx * t, a.1 + dz * t)
}
