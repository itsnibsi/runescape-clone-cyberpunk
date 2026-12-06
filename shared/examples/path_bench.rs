//! Worst-case timing for `find_path`. Run in release: `cargo run --release -p shared --example path_bench`.
//! Results are recorded in `docs/design/pathfinding.md`.

use shared::collision::{CollisionFlags, CollisionMap};
use shared::coords::TileCoord;
use shared::pathfinding::find_path;
use std::hint::black_box;
use std::time::Instant;

const ITERATIONS: usize = 1000;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn open_map() -> CollisionMap {
    let mut m = CollisionMap::new();
    for sx in -1..=1 {
        for sy in -1..=1 {
            m.load_square(sx, sy, 0);
        }
    }
    m
}

fn bench(name: &str, map: &CollisionMap, from: TileCoord, to: TileCoord) {
    let mut micros = Vec::with_capacity(ITERATIONS);
    let mut result = (0, false);
    for _ in 0..ITERATIONS {
        let start = Instant::now();
        let r = find_path(black_box(map), black_box(from), black_box(to));
        micros.push(start.elapsed().as_secs_f64() * 1e6);
        result = (r.steps.len(), r.reached);
    }
    micros.sort_by(|a, b| a.total_cmp(b));
    println!(
        "{name:<42} min {:>8.1} us  median {:>8.1} us  max {:>8.1} us  (path {} tiles, reached {})",
        micros[0],
        micros[ITERATIONS / 2],
        micros[ITERATIONS - 1],
        result.0,
        result.1
    );
}

fn main() {
    let from = t(32, 32);
    let open = open_map();
    bench("open, target 60 tiles away", &open, from, t(92, 32));
    bench("open, target 60 diagonal-ish", &open, from, t(92, 90));
    bench("open, target outside window", &open, from, t(500, 500));

    let mut pocket = open_map();
    for dx in -1..=1 {
        for dy in -1..=1 {
            pocket.add(t(80 + dx, 80 + dy), CollisionFlags::BLOCKED);
        }
    }
    bench(
        "sealed pocket target (full window)",
        &pocket,
        from,
        t(80, 80),
    );
}
