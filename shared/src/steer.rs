//! Free movement: where someone steering themself may go (ADR 0037).
//!
//! The client moves its own player at once with [`slide`] and tells the server where they are; the server checks each
//! place with [`open_way`] and a budget of distance, and puts them back when it is not to be believed. Both read the same
//! [`CollisionMap`], so an honest client is never put back by a wall.

use crate::collision::{CollisionFlags, CollisionMap};
use crate::coords::{Direction, TileCoord};
use serde::{Deserialize, Serialize};

/// Parts of a tile that places are told in.
pub const PARTS: i32 = 256;
/// How fast one runs and backs away, in tiles a second.
pub const RUN_SPEED: f32 = 5.0;
pub const BACK_SPEED: f32 = 2.8;
/// Parts of a tile the budget grows by each tick: running speed and a tenth, for clocks that do not agree.
pub const BUDGET_PER_TICK: i32 = 141;
/// The most that is saved up, so that a late bunch of messages is still believed.
pub const BUDGET_MOST: i32 = BUDGET_PER_TICK * 12;
/// How far beyond running a dodge takes one, at most, in parts of a tile; how many there are to spend, and how many ticks
/// one takes to come back.
pub const DODGE_PARTS: i32 = 900;
pub const DODGE_CHARGES: u8 = 2;
pub const DODGE_REFILL_TICKS: u64 = 40;
/// Half the width of a person, in tiles.
pub const BODY: f32 = 0.3;

/// A place on a level, in parts of a tile from the south-west corner of tile (0, 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
}

impl Spot {
    /// The middle of a tile; `None` for one too far out to be told in parts.
    pub fn middle(tile: TileCoord) -> Option<Self> {
        let part = |t: i32| t.checked_mul(PARTS)?.checked_add(PARTS / 2);
        Some(Self {
            x: part(tile.x)?,
            y: part(tile.y)?,
        })
    }

    pub fn tile(self, plane: i16) -> TileCoord {
        TileCoord::new(self.x.div_euclid(PARTS), self.y.div_euclid(PARTS), plane)
    }

    /// The square of the distance to `other`, in parts.
    pub fn squared_to(self, other: Self) -> i64 {
        let (dx, dy) = (
            i64::from(self.x) - i64::from(other.x),
            i64::from(self.y) - i64::from(other.y),
        );
        dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy))
    }
}

/// Whether the straight line between two places crosses only edges that can be walked over. Lines longer than a few
/// tiles are refused unread: nobody goes that far between two messages.
pub fn open_way(map: &CollisionMap, plane: i16, from: Spot, to: Spot) -> bool {
    let (mut at, end) = (from.tile(plane), to.tile(plane));
    let (dx, dy) = (
        i64::from(to.x) - i64::from(from.x),
        i64::from(to.y) - i64::from(from.y),
    );
    if dx.abs().max(dy.abs()) > i64::from(PARTS) * 4 {
        return false;
    }
    let (east, north) = (dx > 0, dy > 0);
    let step_x = if east { Direction::E } else { Direction::W };
    let step_y = if north { Direction::N } else { Direction::S };
    // From the start to the edge of `tile` that lies ahead, along one axis.
    let ahead = |tile: i32, start: i32, forward: bool| {
        let edge = i64::from(tile) + i64::from(forward);
        (edge * i64::from(PARTS) - i64::from(start)).abs()
    };
    while at != end {
        let next = if at.x == end.x {
            step_y
        } else if at.y == end.y {
            step_x
        } else {
            // Which edge the line meets first, compared without dividing. Straight through a corner, either way round
            // that is open will do.
            let to_x = ahead(at.x, from.x, east) * dy.abs();
            let to_y = ahead(at.y, from.y, north) * dx.abs();
            match to_x.cmp(&to_y) {
                std::cmp::Ordering::Less => step_x,
                std::cmp::Ordering::Greater => step_y,
                std::cmp::Ordering::Equal if map.can_step(at, step_x) => step_x,
                std::cmp::Ordering::Equal => step_y,
            }
        };
        if !map.can_step(at, next) {
            return false;
        }
        at = at.offset(next);
    }
    true
}

/// Where someone at `from` ends up who moves by `by`, sliding along whatever is in the way. In tiles, a whole number
/// being the south-west corner of one.
pub fn slide(map: &CollisionMap, plane: i16, from: (f32, f32), by: (f32, f32)) -> (f32, f32) {
    /// Less than half a body, so nothing is stepped over.
    const STRIDE: f32 = 0.12;
    let far = by.0.hypot(by.1);
    if !far.is_finite() || far <= 0.0 {
        return from;
    }
    let mut left = far.min(4.0);
    let along = (by.0 / far, by.1 / far);
    let mut at = from;
    while left > 0.0 {
        let step = left.min(STRIDE);
        left -= step;
        let mut next = (at.0 + along.0 * step, at.1 + along.1 * step);
        // Twice: being pushed out of one side of a corner can push into the other.
        for _ in 0..2 {
            next = pushed_out(map, plane, at, next);
        }
        let open = spot_of(at)
            .zip(spot_of(next))
            .is_some_and(|(a, b)| open_way(map, plane, a, b));
        if !open {
            break;
        }
        at = next;
    }
    at
}

/// A place in tiles as parts, if it is one the world could have.
pub fn spot_of(at: (f32, f32)) -> Option<Spot> {
    Some(Spot {
        x: parts_of(at.0)?,
        y: parts_of(at.1)?,
    })
}

/// A place in parts as tiles.
#[expect(
    clippy::cast_precision_loss,
    reason = "tiles this far out are not on any map"
)]
pub fn tiles_of(spot: Spot) -> (f32, f32) {
    let parts = PARTS as f32;
    (spot.x as f32 / parts, spot.y as f32 / parts)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "the range is checked first"
)]
fn parts_of(v: f32) -> Option<i32> {
    let parts = (v * PARTS as f32).floor();
    (parts.abs() < 1.0e9).then_some(parts as i32)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the range is checked first"
)]
fn tile_at(at: (f32, f32), plane: i16) -> Option<TileCoord> {
    let ok = at.0.abs() < 1.0e6 && at.1.abs() < 1.0e6;
    ok.then(|| TileCoord::new(at.0.floor() as i32, at.1.floor() as i32, plane))
}

/// `next`, moved out of every solid tile and wall round the tile `from` is on that it would be less than a body from.
fn pushed_out(
    map: &CollisionMap,
    plane: i16,
    from: (f32, f32),
    mut next: (f32, f32),
) -> (f32, f32) {
    let Some(home) = tile_at(from, plane) else {
        return from;
    };
    for ox in -1..=1 {
        for oy in -1..=1 {
            let tile = TileCoord::new(home.x + ox, home.y + oy, plane);
            let flags = map.get(tile);
            let (x, y) = corner(tile);
            let solid =
                flags.contains(CollisionFlags::BLOCKED) || flags.contains(CollisionFlags::WATER);
            if solid && tile != home {
                next = clear_of(next, (x, y), (x + 1.0, y + 1.0));
            }
            // Each edge once: a wall may be kept on either tile, and `wall_between` reads both.
            if map.wall_between(tile, Direction::N) {
                next = clear_of(next, (x, y + 1.0), (x + 1.0, y + 1.0));
            }
            if map.wall_between(tile, Direction::E) {
                next = clear_of(next, (x + 1.0, y), (x + 1.0, y + 1.0));
            }
            if oy == -1 && map.wall_between(tile, Direction::S) {
                next = clear_of(next, (x, y), (x + 1.0, y));
            }
            if ox == -1 && map.wall_between(tile, Direction::W) {
                next = clear_of(next, (x, y), (x, y + 1.0));
            }
        }
    }
    next
}

#[expect(
    clippy::cast_precision_loss,
    reason = "`tile_at` has checked the range"
)]
fn corner(tile: TileCoord) -> (f32, f32) {
    (tile.x as f32, tile.y as f32)
}

/// `at`, moved straight away from the box `low` to `high` until it is a body from it.
fn clear_of(at: (f32, f32), low: (f32, f32), high: (f32, f32)) -> (f32, f32) {
    let near = (at.0.clamp(low.0, high.0), at.1.clamp(low.1, high.1));
    let away = (at.0 - near.0, at.1 - near.1);
    let gap = away.0.hypot(away.1);
    if gap >= BODY || gap <= f32::EPSILON {
        return at;
    }
    let out = BODY / gap;
    (near.0 + away.0 * out, near.1 + away.1 * out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open() -> CollisionMap {
        let mut map = CollisionMap::new();
        for sx in -1..=1 {
            for sy in -1..=1 {
                map.load_square(sx, sy, 0);
            }
        }
        map
    }

    fn spot(x: f32, y: f32) -> Spot {
        spot_of((x, y)).unwrap()
    }

    #[test]
    fn a_spot_knows_its_tile_west_of_nothing_too() {
        assert_eq!(spot(-0.5, 3.5).tile(0), TileCoord::new(-1, 3, 0));
        let tile = TileCoord::new(-7, 12, 2);
        assert_eq!(Spot::middle(tile).unwrap().tile(2), tile);
        assert_eq!(Spot::middle(TileCoord::new(i32::MAX, 0, 0)), None);
    }

    #[test]
    fn nothing_in_the_way_is_a_straight_line() {
        let (x, y) = slide(&open(), 0, (5.5, 5.5), (0.6, -0.8));
        assert!((x - 6.1).abs() < 0.01 && (y - 4.7).abs() < 0.01, "{x} {y}");
    }

    #[test]
    fn a_solid_tile_stops_a_body_short_and_is_slid_along() {
        let mut map = open();
        for y in 0..12 {
            map.add(TileCoord::new(7, y, 0), CollisionFlags::BLOCKED);
        }
        let (x, y) = slide(&map, 0, (6.0, 3.5), (2.0, 2.0));
        assert!((x - (7.0 - BODY)).abs() < 0.02, "{x}");
        assert!(y > 5.0, "slid along it: {y}");
    }

    #[test]
    fn a_wall_on_an_edge_stops_from_both_sides_whichever_tile_keeps_it() {
        for (tile, wall) in [
            (TileCoord::new(5, 5, 0), CollisionFlags::WALL_E),
            (TileCoord::new(6, 5, 0), CollisionFlags::WALL_W),
        ] {
            let mut map = open();
            map.add(tile, wall);
            assert!(slide(&map, 0, (5.5, 5.5), (2.0, 0.0)).0 < 5.71);
            assert!(slide(&map, 0, (6.5, 5.5), (-2.0, 0.0)).0 > 6.29);
            assert!(!open_way(&map, 0, spot(5.5, 5.5), spot(6.5, 5.5)));
            assert!(open_way(&map, 0, spot(5.5, 6.5), spot(6.5, 6.5)));
        }
    }

    #[test]
    fn water_and_unloaded_ground_are_not_walked_on() {
        let mut map = open();
        map.add(TileCoord::new(5, 6, 0), CollisionFlags::WATER);
        assert!(slide(&map, 0, (5.5, 5.5), (0.0, 1.0)).1 < 5.71);
        assert!(!open_way(&map, 0, spot(-63.5, 0.5), spot(-64.5, 0.5)));
        assert!(!open_way(&map, 1, spot(0.5, 0.5), spot(1.5, 0.5)));
    }

    #[test]
    fn two_solid_tiles_corner_to_corner_leave_no_way_between() {
        let mut map = open();
        map.add(TileCoord::new(6, 5, 0), CollisionFlags::BLOCKED);
        map.add(TileCoord::new(5, 6, 0), CollisionFlags::BLOCKED);
        assert!(!open_way(&map, 0, spot(5.5, 5.5), spot(6.5, 6.5)));
        let (x, y) = slide(&map, 0, (5.5, 5.5), (1.5, 1.5));
        assert!(x < 6.0 && y < 6.0, "{x} {y}");
    }

    #[test]
    fn a_long_way_is_not_believed() {
        assert!(!open_way(&open(), 0, spot(0.5, 0.5), spot(9.5, 0.5)));
        let ends = (Spot { x: i32::MIN, y: 0 }, Spot { x: i32::MAX, y: 0 });
        assert!(!open_way(&open(), 0, ends.0, ends.1));
    }

    /// What an honest client does is always believed: wander about among random solid tiles and walls, tell the place
    /// each tick, and every line between two of them is open and within the budget.
    #[test]
    fn whatever_slide_allows_the_server_believes() {
        use rand::rngs::StdRng;
        use rand::{RngExt, SeedableRng};
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..60 {
            let mut map = open();
            for _ in 0..220 {
                let tile = TileCoord::new(rng.random_range(-12..12), rng.random_range(-12..12), 0);
                let kinds = [
                    CollisionFlags::BLOCKED,
                    CollisionFlags::WALL_N,
                    CollisionFlags::WALL_E,
                    CollisionFlags::WATER,
                ];
                if tile != TileCoord::new(0, 0, 0) {
                    map.add(tile, kinds[rng.random_range(0..kinds.len())]);
                }
            }
            let mut at = (0.5, 0.5);
            let mut told = spot_of(at).unwrap();
            for _ in 0..80 {
                let way: f32 = rng.random_range(0.0..std::f32::consts::TAU);
                // Six frames to a tick.
                for _ in 0..6 {
                    let far = RUN_SPEED / 60.0;
                    at = slide(&map, 0, at, (way.cos() * far, way.sin() * far));
                }
                let now = spot_of(at).unwrap();
                assert!(open_way(&map, 0, told, now), "{told:?} to {now:?}");
                let budget = i64::from(BUDGET_PER_TICK);
                assert!(told.squared_to(now) <= budget * budget);
                told = now;
            }
        }
    }
}
