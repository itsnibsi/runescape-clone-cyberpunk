//! A body pushed along every open way of the shipped maps: wherever the way ahead is open, steering must not catch on
//! anything (`shared::steer::slide`, ADR 0037).
#![allow(
    clippy::unwrap_used,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "test code: a panic is the failure report"
)]

use shared::collision::CollisionMap;
use shared::content::Content;
use shared::coords::{Direction, TileCoord};
use shared::steer::{RUN_SPEED, slide};
use std::collections::{BTreeSet, VecDeque};
use std::path::PathBuf;

/// One frame at 60 a second.
const FRAME: f32 = RUN_SPEED / 60.0;
const AHEAD: [Direction; 4] = [Direction::N, Direction::E, Direction::S, Direction::W];

#[test]
fn nobody_catches_on_anything_where_the_way_ahead_is_open() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let maps = shared::map::load_maps(&root, &content.defs).unwrap();
    let map = &maps.collision;
    // Everywhere that can be walked to from the square or from where anybody lives, on every level.
    let homes = maps.npcs.iter().map(|n| TileCoord::new(n.x, n.y, n.plane));
    let mut next: VecDeque<TileCoord> = homes.collect();
    next.push_back(maps.spawn);
    let mut seen: BTreeSet<TileCoord> = next.iter().copied().collect();
    while let Some(at) = next.pop_front() {
        for d in Direction::ALL {
            if map.can_step(at, d) && seen.insert(at.offset(d)) {
                next.push_back(at.offset(d));
            }
        }
    }
    // A run stays within two tiles of where it starts, so each lie of the land is walked once.
    let mut lies = BTreeSet::new();
    let mut starts = seen.iter().copied().collect::<Vec<_>>();
    starts.retain(|tile| {
        let near = (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y)));
        let lie: Vec<u32> = near
            .map(|(x, y)| {
                map.get(TileCoord::new(tile.x + x, tile.y + y, tile.plane))
                    .0
            })
            .collect();
        lies.insert(lie)
    });
    let stuck: Vec<String> = std::thread::scope(|threads| {
        let share = starts.len().div_ceil(6);
        let walkers: Vec<_> = starts
            .chunks(share)
            .map(|tiles| {
                threads.spawn(move || tiles.iter().flat_map(|&t| from(map, t)).collect::<Vec<_>>())
            })
            .collect();
        walkers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    println!(
        "{} tiles, {} lies, {} caught",
        seen.len(),
        lies.len(),
        stuck.len()
    );
    assert!(
        stuck.is_empty(),
        "{}",
        stuck[..stuck.len().min(40)].join("\n")
    );
}

fn from(map: &CollisionMap, tile: TileCoord) -> Vec<String> {
    let open = AHEAD.into_iter().filter(|&d| map.can_step(tile, d));
    open.flat_map(|d| [-35.0, -12.0, 0.0, 12.0, 35.0].map(|turned| (d, turned)))
        .filter_map(|(d, turned)| caught(map, tile, d, turned))
        .collect()
}

/// Run from the middle of `tile`, held `turned` degrees off `d`, for a tile and a half: where that stops although the way is open.
fn caught(map: &CollisionMap, tile: TileCoord, d: Direction, turned: f32) -> Option<String> {
    let (dx, dy) = d.delta();
    let (dx, dy) = (dx as f32, dy as f32);
    let (sin, cos) = turned.to_radians().sin_cos();
    let by = ((dx * cos + dy * sin) * FRAME, (dy * cos - dx * sin) * FRAME);
    let mut at = (tile.x as f32 + 0.5, tile.y as f32 + 0.5);
    for _ in 0..18 {
        let here = TileCoord::new(at.0.floor() as i32, at.1.floor() as i32, tile.plane);
        if !map.can_step(here, d) {
            return None;
        }
        let to = slide(map, tile.plane, at, by);
        if (to.0 - at.0) * dx + (to.1 - at.1) * dy < FRAME * 0.1 {
            return Some(format!("{at:?} going {d:?} {turned:+} from {tile:?}"));
        }
        at = to;
    }
    None
}
