//! The same answers as the Elementals game gives: flat tops, odd columns pushed down (its `get_tile_data_at_world_position` and `calculate_hex_position`).
use hexgrid::{offset::Offset, Layout};

/// What Elementals does, step by step, written out again from reading it.
fn elementals(x: f64, z: f64, size: f64) -> (i32, i32) {
    let q = x / (1.5 * size);
    let r = z / (3f64.sqrt() * size) - q * 0.5;
    let s = -q - r;
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }
    let (col, row) = (rq as i32, rr as i32);
    (col, row + (col - (col & 1)) / 2)
}

#[test]
fn a_point_is_in_the_same_tile() {
    let l = Layout::flat(1.5);
    let mut n = 0;
    for i in -200..200 {
        for j in -200..200 {
            let (x, z) = (f64::from(i) * 0.137 + 0.011, f64::from(j) * 0.151 + 0.007);
            assert_eq!(Offset::OddQ.of(l.pixel_to_hex((x, z))), elementals(x, z, 1.5), "{x} {z}");
            n += 1;
        }
    }
    assert_eq!(n, 160_000);
}

#[test]
fn a_tile_is_in_the_same_place() {
    let l = Layout::flat(1.5);
    for col in 0..42 {
        for row in 0..42 {
            let (x, z) = l.hex_to_pixel(Offset::OddQ.to_hex(col, row));
            let half = f64::from(col % 2) * 0.5;
            assert!((x - 1.5 * f64::from(col) * 1.5).abs() < 1e-9 && (z - 3f64.sqrt() * (f64::from(row) + half) * 1.5).abs() < 1e-9);
        }
    }
}
