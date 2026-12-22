//! Whether something can be acted on from a tile: the rule behind "walk up to it first".
//!
//! A tile is in reach when it touches one side of the target's footprint (not a corner) with no wall between. A target
//! that does not block (litter, say) can also be reached while standing on it.

use crate::collision::{CollisionFlags, CollisionMap};
use crate::content::ObjectDef;
use crate::coords::{Direction, TileCoord};
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// The rectangle of tiles a target covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    /// South-west tile.
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub length: i32,
    pub plane: i16,
}

impl Footprint {
    /// The tiles an object covers when anchored at `(x, y)` and turned `rot` quarter turns counter-clockwise.
    pub fn of_object(def: &ObjectDef, x: i32, y: i32, rot: u8, plane: i16) -> Footprint {
        // Same turning as the collision derivation in `map`: offsets east and north of the anchor.
        let (w, l) = (i32::from(def.width), i32::from(def.length));
        let (x, y, width, length) = match rot % 4 {
            0 => (x, y, w, l),
            1 => (x - (l - 1), y, l, w),
            2 => (x - (w - 1), y - (l - 1), w, l),
            _ => (x, y - (w - 1), l, w),
        };
        Footprint {
            x,
            y,
            width,
            length,
            plane,
        }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.length).contains(&y)
    }
}

/// Whether someone standing on `at` can act on `target`. `standable` allows standing inside the footprint.
pub fn in_reach(map: &CollisionMap, at: TileCoord, target: &Footprint, standable: bool) -> bool {
    if at.plane != target.plane {
        return false;
    }
    if target.contains(at.x, at.y) {
        return standable;
    }
    use Direction::*;
    [N, E, S, W].into_iter().any(|dir| {
        let next = at.offset(dir);
        target.contains(next.x, next.y) && !map.wall_between(at, dir)
    })
}

/// Whether someone on `at` can shoot `target`: within `range` tiles of its nearest tile, not standing in it, and
/// with a clear line. The line takes every tile it touches; at a corner both ways round must be clear, so it reads the
/// same from either end.
pub fn line_of_fire(map: &CollisionMap, at: TileCoord, target: &Footprint, range: u8) -> bool {
    if at.plane != target.plane || target.contains(at.x, at.y) {
        return false;
    }
    let end = TileCoord::new(
        at.x.clamp(target.x, target.x + target.width - 1),
        at.y.clamp(target.y, target.y + target.length - 1),
        at.plane,
    );
    let (dx, dy) = (end.x - at.x, end.y - at.y);
    let (nx, ny) = (i64::from(dx.abs()), i64::from(dy.abs()));
    if nx.max(ny) > i64::from(range) {
        return false;
    }
    use Direction::*;
    let across = if dx > 0 { E } else { W };
    let up = if dy > 0 { N } else { S };
    let solid = CollisionFlags::BLOCKED | CollisionFlags::BLOCK_PROJECTILE;
    let step = |from: TileCoord, dir| {
        let next = from.offset(dir);
        map.shot_crosses(from, dir) && (next == end || !map.get(next).contains(solid))
    };
    let (mut tile, mut ix, mut iy) = (at, 0, 0);
    while ix < nx || iy < ny {
        // Which edge the line meets first: the next one across, the next one up, or both at a corner.
        let order = ((1 + 2 * ix) * ny).cmp(&((1 + 2 * iy) * nx));
        let clear = match order {
            Ordering::Less => step(tile, across),
            Ordering::Greater => step(tile, up),
            Ordering::Equal => {
                step(tile, across)
                    && step(tile.offset(across), up)
                    && step(tile, up)
                    && step(tile.offset(up), across)
            }
        };
        if !clear {
            return false;
        }
        if order != Ordering::Greater {
            tile = tile.offset(across);
            ix += 1;
        }
        if order != Ordering::Less {
            tile = tile.offset(up);
            iy += 1;
        }
    }
    true
}

/// Whether `target` is straight across a counter from `at`, with no wall on either side of it. `counters` are the
/// tiles of objects that serve this way, so someone can be spoken to over a sill they cannot be walked up to.
pub fn across_counter(
    map: &CollisionMap,
    counters: &BTreeSet<(i32, i32)>,
    at: TileCoord,
    target: &Footprint,
) -> bool {
    use Direction::*;
    at.plane == target.plane
        && [N, E, S, W].into_iter().any(|dir| {
            let counter = at.offset(dir);
            let beyond = counter.offset(dir);
            counters.contains(&(counter.x, counter.y))
                && target.contains(beyond.x, beyond.y)
                && !map.wall_between(at, dir)
                && !map.wall_between(counter, dir)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionFlags as F;

    #[test]
    fn a_shot_carries_to_its_range_and_no_further() {
        let m = open();
        assert!(line_of_fire(&m, t(10, 10), &one(17, 10), 7));
        assert!(line_of_fire(&m, t(10, 10), &one(17, 17), 7));
        assert!(!line_of_fire(&m, t(10, 10), &one(18, 10), 7));
        assert!(!line_of_fire(&m, t(10, 10), &one(10, 10), 7));
        assert!(!line_of_fire(
            &m,
            TileCoord::new(10, 10, 1),
            &one(12, 10),
            7
        ));
    }

    #[test]
    fn tall_things_stop_a_shot_and_low_ones_do_not() {
        for (flags, clear) in [
            (F::BLOCKED | F::BLOCK_PROJECTILE, false),
            (F::BLOCKED, true),
            (F::BLOCKED | F::WATER, true),
            (F::WALL_W | F::BLOCK_PROJECTILE, false),
            (F::WALL_E | F::BLOCK_PROJECTILE, false),
            (F::WALL_W, true),
            (F::WALL_N | F::BLOCK_PROJECTILE, true),
        ] {
            let mut m = open();
            m.add(t(13, 10), flags);
            assert_eq!(
                line_of_fire(&m, t(10, 10), &one(16, 10), 7),
                clear,
                "{flags:?}"
            );
            assert_eq!(
                line_of_fire(&m, t(16, 10), &one(10, 10), 7),
                clear,
                "{flags:?} back"
            );
        }
    }

    #[test]
    fn what_is_shot_at_does_not_hide_itself() {
        let mut m = open();
        m.add(t(13, 10), F::BLOCKED | F::BLOCK_PROJECTILE);
        assert!(line_of_fire(&m, t(10, 10), &one(13, 10), 7));
    }

    #[test]
    fn a_slanting_shot_reads_the_same_from_both_ends() {
        for bx in 9..=17 {
            for by in 9..=14 {
                let mut m = open();
                m.add(t(bx, by), F::BLOCKED | F::BLOCK_PROJECTILE);
                for end in [t(16, 13), t(14, 12), t(13, 13)] {
                    if [t(10, 10), end].contains(&t(bx, by)) {
                        continue;
                    }
                    assert_eq!(
                        line_of_fire(&m, t(10, 10), &one(end.x, end.y), 7),
                        line_of_fire(&m, end, &one(10, 10), 7),
                        "block {bx},{by} to {end:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_shot_does_not_slip_past_a_corner() {
        let mut m = open();
        m.add(t(11, 10), F::BLOCKED | F::BLOCK_PROJECTILE);
        assert!(!line_of_fire(&m, t(10, 10), &one(12, 12), 7));
    }

    fn t(x: i32, y: i32) -> TileCoord {
        TileCoord::new(x, y, 0)
    }

    fn open() -> CollisionMap {
        let mut m = CollisionMap::new();
        m.load_square(0, 0, 0);
        m
    }

    fn one(x: i32, y: i32) -> Footprint {
        Footprint {
            x,
            y,
            width: 1,
            length: 1,
            plane: 0,
        }
    }

    fn object(width: u8, length: u8) -> ObjectDef {
        ObjectDef {
            name: None,
            examine: None,
            model: "m".into(),
            category: "c".into(),
            width,
            length,
            shape: Default::default(),
            blocks_walk: true,
            blocks_projectiles: false,
            options: Vec::new(),
            reach_over: false,
            opening: false,
            mirror_of: None,
            cleared_by: None,
            stop: None,
            data: Default::default(),
        }
    }

    #[test]
    fn a_counter_is_reached_across_in_a_straight_line() {
        let mut m = open();
        m.add(t(10, 10), F::BLOCKED);
        let counters = BTreeSet::from([(10, 10)]);
        let clerk = one(9, 10);
        assert!(across_counter(&m, &counters, t(11, 10), &clerk));
        for not in [t(12, 10), t(11, 11), t(11, 9), t(10, 11)] {
            assert!(!across_counter(&m, &counters, not, &clerk), "{not:?}");
        }
        assert!(
            !across_counter(&m, &Default::default(), t(11, 10), &clerk),
            "an ordinary thing in the way does not serve"
        );
        let upstairs = TileCoord::new(11, 10, 1);
        assert!(!across_counter(&m, &counters, upstairs, &clerk));
    }

    #[test]
    fn a_wall_on_either_side_of_a_counter_stops_it() {
        let counters = BTreeSet::from([(10, 10)]);
        for (tile, wall) in [(t(11, 10), F::WALL_W), (t(10, 10), F::WALL_W)] {
            let mut m = open();
            m.add(tile, wall);
            assert!(
                !across_counter(&m, &counters, t(11, 10), &one(9, 10)),
                "{tile:?}"
            );
        }
    }

    #[test]
    fn footprint_follows_the_rotation_about_the_anchor() {
        let car = object(2, 4);
        let fp = |rot| Footprint::of_object(&car, 10, 10, rot, 0);
        let rect = |x, y, width, length| Footprint {
            x,
            y,
            width,
            length,
            plane: 0,
        };
        assert_eq!(fp(0), rect(10, 10, 2, 4));
        assert_eq!(fp(1), rect(7, 10, 4, 2));
        assert_eq!(fp(2), rect(9, 7, 2, 4));
        assert_eq!(fp(3), rect(10, 9, 4, 2));
    }

    #[test]
    fn sides_reach_but_corners_and_gaps_do_not() {
        let m = open();
        let heap = Footprint {
            x: 10,
            y: 10,
            width: 2,
            length: 2,
            plane: 0,
        };
        for side in [t(9, 10), t(9, 11), t(12, 10), t(10, 9), t(11, 12)] {
            assert!(in_reach(&m, side, &heap, false), "{side:?}");
        }
        for not in [t(9, 9), t(12, 12), t(8, 10), t(10, 10)] {
            assert!(!in_reach(&m, not, &heap, false), "{not:?}");
        }
    }

    #[test]
    fn standing_inside_counts_only_when_standable() {
        let m = open();
        assert!(in_reach(&m, t(10, 10), &one(10, 10), true));
        assert!(!in_reach(&m, t(10, 10), &one(10, 10), false));
    }

    #[test]
    fn a_wall_on_either_side_of_the_edge_stops_reach() {
        for (tile, wall) in [(t(9, 10), F::WALL_E), (t(10, 10), F::WALL_W)] {
            let mut m = open();
            m.add(tile, wall);
            assert!(!in_reach(&m, t(9, 10), &one(10, 10), false), "{wall:?}");
            assert!(in_reach(&m, t(11, 10), &one(10, 10), false));
        }
    }

    #[test]
    fn a_blocked_target_is_still_reachable_and_another_plane_is_not() {
        let mut m = open();
        m.add(t(10, 10), F::BLOCKED);
        assert!(in_reach(&m, t(10, 9), &one(10, 10), false));
        assert!(!in_reach(&m, TileCoord::new(10, 9, 1), &one(10, 10), false));
    }
}
