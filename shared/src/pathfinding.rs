//! BFS pathfinding with RS semantics.
//!
//! Walking is 1 tile per beat and running 2 (`constants::step_ticks`). When the target cannot be reached, the path leads to the explored
//! tile nearest to it. Entities are 1x1 for now.

use crate::collision::{CollisionFlags, CollisionMap};
use crate::coords::{Direction, TileCoord};
use crate::numeric::{sat_i32, sat_u32};
use std::cell::RefCell;

/// Search buffers reused across searches on this thread: a search otherwise allocates its parent,
/// depth, queue and window flags afresh (some 200 KB), dozens of times a tick. Holdings are reset
/// from the discovery order before the next search, so reuse cannot leak one search into another;
/// `goal`/`blocked` are asked while borrowed, so they must not search themselves.
struct SearchScratch {
    parent: Vec<u32>,
    depth: Vec<u32>,
    order: Vec<usize>,
    flags: Vec<CollisionFlags>,
}

thread_local! {
    static SEARCH_SCRATCH: RefCell<SearchScratch> = const {
        RefCell::new(SearchScratch {
            parent: Vec::new(),
            depth: Vec::new(),
            order: Vec::new(),
            flags: Vec::new(),
        })
    };
}

/// Edge length of the square search window centred on the start tile.
pub const SEARCH_SIZE: i32 = 128;

/// Outcome of [`find_path`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathResult {
    /// Tiles to walk through in order, excluding the start tile.
    pub steps: Vec<TileCoord>,
    /// `true` if the last step is the requested target (or the start already is the target).
    pub reached: bool,
}

/// Shortest 8-connected path from `from` to `to` over `map`, or the path to the reachable tile nearest `to`.
///
/// Nearest = smallest squared distance to `to`; ties go to the shorter path, then to the tile found first in a
/// fixed neighbour order, so results are deterministic. A target on another plane yields an empty,
/// unreached path.
pub fn find_path(map: &CollisionMap, from: TileCoord, to: TileCoord) -> PathResult {
    if from.plane != to.plane {
        return PathResult {
            steps: Vec::new(),
            reached: false,
        };
    }
    find_path_to(map, from, to, |tile| tile == to)
}

/// Shortest path from `from` to the closest tile for which `goal` holds; `reached` says whether one was found. With
/// none in the search window, the path leads to the reachable tile nearest `nearest_to`, ties broken as in
/// [`find_path`].
pub fn find_path_to(
    map: &CollisionMap,
    from: TileCoord,
    nearest_to: TileCoord,
    goal: impl Fn(TileCoord) -> bool,
) -> PathResult {
    find_path_avoiding(map, from, nearest_to, goal, |_| false)
}

/// As [`find_path_to`], but no step is taken onto a tile for which `blocked` holds: for obstacles that move, which
/// are not in the collision map. The start tile is never asked about.
pub fn find_path_avoiding(
    map: &CollisionMap,
    from: TileCoord,
    nearest_to: TileCoord,
    goal: impl Fn(TileCoord) -> bool,
    blocked: impl Fn(TileCoord) -> bool,
) -> PathResult {
    SEARCH_SCRATCH
        .with(|cell| find_path_inner(map, from, nearest_to, goal, blocked, &mut cell.borrow_mut()))
}

fn find_path_inner(
    map: &CollisionMap,
    from: TileCoord,
    nearest_to: TileCoord,
    goal: impl Fn(TileCoord) -> bool,
    blocked: impl Fn(TileCoord) -> bool,
    scratch: &mut SearchScratch,
) -> PathResult {
    let half = SEARCH_SIZE / 2;
    let (ox, oy) = (from.x - half, from.y - half);
    let width = usize::try_from(SEARCH_SIZE).unwrap_or(0);
    let SearchScratch {
        parent,
        depth,
        order,
        flags,
    } = scratch;
    if parent.len() != width * width || depth.len() != width * width {
        *parent = vec![u32::MAX; width * width];
        *depth = vec![0; width * width];
    }
    // Anything a search that panicked left behind (a finished search resets itself below).
    for &i in order.iter() {
        parent[i] = u32::MAX;
        depth[i] = 0;
    }
    order.clear();
    let window = map.window_with(
        TileCoord::new(ox, oy, from.plane),
        SEARCH_SIZE,
        std::mem::take(flags),
    );
    let index_of = |c: TileCoord| -> Option<usize> {
        // i64: `c` can come from an untrusted client, so `c.x - ox` must not overflow i32.
        let (dx, dy) = (
            i64::from(c.x) - i64::from(ox),
            i64::from(c.y) - i64::from(oy),
        );
        let range = 0..i64::from(SEARCH_SIZE);
        let inside = range.contains(&dx) && range.contains(&dy);
        if !inside {
            return None;
        }
        Some(usize::try_from(dy).ok()? * width + usize::try_from(dx).ok()?)
    };
    let tile_of =
        |i: usize| TileCoord::new(ox + sat_i32(i % width), oy + sat_i32(i / width), from.plane);

    // `parent[i]` is `u32::MAX` for undiscovered tiles and `i` itself for the start tile.
    let start = index_of(from).expect("start is the window centre");
    parent[start] = sat_u32(start);
    // Discovery order doubles as the BFS queue and the deterministic tie-break order.
    order.push(start);
    let mut head = 0;
    let mut found = goal(from).then_some(start);
    // Neighbours are worked out from the current tile's window coordinates: same tiles in the same
    // order as stepping tile by tile, without converting back and forth per neighbour.
    while found.is_none() && head < order.len() {
        let cur = order[head];
        head += 1;
        let (cx, cy) = (sat_i32(cur % width), sat_i32(cur / width));
        for dir in NEIGHBOUR_ORDER {
            let (dx, dy) = dir.delta();
            let (nx, ny) = (cx + dx, cy + dy);
            if nx < 0 || ny < 0 || nx >= SEARCH_SIZE || ny >= SEARCH_SIZE {
                continue;
            }
            let next = usize::try_from(ny).unwrap_or(0) * width + usize::try_from(nx).unwrap_or(0);
            if parent[next] != u32::MAX || !window.can_step_at(cx, cy, dir) {
                continue;
            }
            let next_tile =
                TileCoord::new(ox.saturating_add(nx), oy.saturating_add(ny), from.plane);
            if blocked(next_tile) {
                continue;
            }
            parent[next] = sat_u32(cur);
            depth[next] = depth[cur] + 1;
            order.push(next);
            if goal(next_tile) {
                found = Some(next);
                break;
            }
        }
    }

    let (end, reached) = if let Some(end) = found {
        (end, true)
    } else {
        // Nearest explored tile; `<` keeps the earliest-discovered of equal candidates.
        let mut best = start;
        let mut best_key = (dist2(from, nearest_to), 0);
        for &i in order.iter() {
            let key = (dist2(tile_of(i), nearest_to), depth[i]);
            if key < best_key {
                best = i;
                best_key = key;
            }
        }
        (best, false)
    };

    let mut steps = Vec::with_capacity(depth[end] as usize);
    let mut cur = end;
    while cur != start {
        steps.push(tile_of(cur));
        cur = parent[cur] as usize;
    }
    steps.reverse();
    let result = PathResult { steps, reached };
    for &i in order.iter() {
        parent[i] = u32::MAX;
        depth[i] = 0;
    }
    order.clear();
    *flags = window.into_flags();
    result
}

/// Fixed expansion order (W, E, S, N, then diagonals) so equal-length paths resolve identically every time.
const NEIGHBOUR_ORDER: [Direction; 8] = [
    Direction::W,
    Direction::E,
    Direction::S,
    Direction::N,
    Direction::SW,
    Direction::SE,
    Direction::NW,
    Direction::NE,
];

/// Squared distance; `i128` because coordinate differences near the `i32` limits square past `i64`.
fn dist2(a: TileCoord, b: TileCoord) -> i128 {
    let (dx, dy) = (
        i128::from(a.x) - i128::from(b.x),
        i128::from(a.y) - i128::from(b.y),
    );
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::{CollisionFlags as F, CollisionMap};
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use std::collections::HashMap;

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

    /// Every step is one legal move from the previous tile.
    fn assert_valid(map: &CollisionMap, from: TileCoord, steps: &[TileCoord]) {
        let mut cur = from;
        for &next in steps {
            let ok = Direction::ALL
                .iter()
                .any(|&d| cur.offset(d) == next && map.can_step(cur, d));
            assert!(ok, "illegal step {cur:?} -> {next:?}");
            cur = next;
        }
    }

    #[test]
    fn goal_search_takes_the_closest_matching_tile() {
        let m = open_map();
        let goal = |c: TileCoord| c == t(14, 10) || c == t(10, 13);
        let r = find_path_to(&m, t(10, 10), t(14, 10), goal);
        assert!(r.reached);
        assert_eq!(r.steps.last(), Some(&t(10, 13)), "three steps beat four");
    }

    #[test]
    fn goal_search_on_the_start_tile_needs_no_steps() {
        let m = open_map();
        let r = find_path_to(&m, t(10, 10), t(20, 20), |c| c == t(10, 10));
        assert!(r.reached && r.steps.is_empty());
    }

    #[test]
    fn goal_search_with_no_goal_goes_near_the_given_tile() {
        let m = open_map();
        let r = find_path_to(&m, t(10, 10), t(15, 10), |_| false);
        assert!(!r.reached);
        assert_eq!(r.steps.last(), Some(&t(15, 10)));
    }

    #[test]
    fn straight_line() {
        let m = open_map();
        let r = find_path(&m, t(10, 10), t(15, 10));
        assert!(r.reached);
        assert_eq!(r.steps.len(), 5);
        assert_eq!(r.steps[0], t(11, 10));
        assert_eq!(*r.steps.last().unwrap(), t(15, 10));
    }

    #[test]
    fn diagonal_is_one_step_per_tile() {
        let m = open_map();
        let r = find_path(&m, t(10, 10), t(13, 13));
        assert!(r.reached);
        assert_eq!(r.steps, vec![t(11, 11), t(12, 12), t(13, 13)]);
    }

    #[test]
    fn start_equals_target() {
        let m = open_map();
        let r = find_path(&m, t(10, 10), t(10, 10));
        assert!(r.reached);
        assert!(r.steps.is_empty());
    }

    #[test]
    fn walks_around_a_wall() {
        let mut m = open_map();
        for y in 5..=15 {
            m.set(t(12, y), F::BLOCKED);
        }
        let r = find_path(&m, t(10, 10), t(14, 10));
        assert!(r.reached);
        assert_valid(&m, t(10, 10), &r.steps);
        assert!(r.steps.len() > 4);
        assert!(!r.steps.contains(&t(12, 10)));
    }

    #[test]
    fn never_cuts_corners() {
        let mut m = open_map();
        m.set(t(11, 10), F::BLOCKED);
        m.set(t(10, 11), F::BLOCKED);
        let r = find_path(&m, t(10, 10), t(11, 11));
        assert!(r.reached);
        assert!(r.steps.len() > 1);
        assert_valid(&m, t(10, 10), &r.steps);
    }

    #[test]
    fn blocked_target_ends_on_nearest_adjacent_tile() {
        let mut m = open_map();
        m.set(t(15, 10), F::BLOCKED);
        let r = find_path(&m, t(10, 10), t(15, 10));
        assert!(!r.reached);
        assert_eq!(r.steps.len(), 4);
        assert_eq!(*r.steps.last().unwrap(), t(14, 10));
    }

    #[test]
    fn enclosed_target_walks_to_closest_reachable_tile() {
        let mut m = open_map();
        for i in 19..=23 {
            for (x, y) in [(i, 19), (i, 23), (19, i), (23, i)] {
                m.set(t(x, y), F::BLOCKED);
            }
        }
        let r = find_path(&m, t(10, 10), t(21, 21));
        assert!(!r.reached);
        assert_valid(&m, t(10, 10), &r.steps);
        assert_eq!(dist2(*r.steps.last().unwrap(), t(21, 21)), 9);
    }

    #[test]
    fn enclosed_start_does_not_move() {
        let mut m = open_map();
        for d in Direction::ALL {
            m.set(t(10, 10).offset(d), F::BLOCKED);
        }
        let r = find_path(&m, t(10, 10), t(20, 10));
        assert!(!r.reached);
        assert!(r.steps.is_empty());
    }

    #[test]
    fn other_plane_is_unreachable() {
        let m = open_map();
        let r = find_path(&m, t(10, 10), TileCoord::new(12, 10, 1));
        assert!(!r.reached);
        assert!(r.steps.is_empty());
    }

    #[test]
    fn target_outside_window_walks_to_window_edge() {
        let m = open_map();
        let r = find_path(&m, t(10, 10), t(500, 10));
        assert!(!r.reached);
        assert_eq!(*r.steps.last().unwrap(), t(10 + SEARCH_SIZE / 2 - 1, 10));
    }

    #[test]
    fn same_query_gives_same_answer() {
        let mut m = open_map();
        m.set(t(15, 10), F::BLOCKED);
        let a = find_path(&m, t(10, 10), t(15, 10));
        assert_eq!(a, find_path(&m, t(10, 10), t(15, 10)));
    }

    /// Independent reference: layered flood fill over the same legality rules and window.
    fn reference_distances(map: &CollisionMap, from: TileCoord) -> HashMap<TileCoord, usize> {
        let half = SEARCH_SIZE / 2;
        let inside = |c: TileCoord| {
            c.x >= from.x - half
                && c.x < from.x + half
                && c.y >= from.y - half
                && c.y < from.y + half
        };
        let mut dist = HashMap::from([(from, 0usize)]);
        let mut frontier = vec![from];
        let mut d = 0;
        while !frontier.is_empty() {
            d += 1;
            let mut next = Vec::new();
            for c in frontier {
                for dir in Direction::ALL {
                    let n = c.offset(dir);
                    if inside(n) && !dist.contains_key(&n) && map.can_step(c, dir) {
                        dist.insert(n, d);
                        next.push(n);
                    }
                }
            }
            frontier = next;
        }
        dist
    }

    #[test]
    fn seeded_random_maps_match_reference() {
        let walls = [
            F::WALL_N,
            F::WALL_E,
            F::WALL_S,
            F::WALL_W,
            F::WALL_NE,
            F::WALL_SE,
            F::WALL_SW,
            F::WALL_NW,
        ];
        let mut rng = StdRng::seed_from_u64(0x5EED_CAFE);
        for case in 0..200 {
            let mut m = CollisionMap::new();
            m.load_square(0, 0, 0);
            for x in 0..40 {
                for y in 0..40 {
                    if rng.random_bool(0.25) {
                        m.set(t(x, y), F::BLOCKED);
                    } else if rng.random_bool(0.10) {
                        m.set(t(x, y), walls[rng.random_range(0..walls.len())]);
                    }
                }
            }
            let from = t(rng.random_range(0..40), rng.random_range(0..40));
            m.set(from, F::EMPTY);
            let to = t(rng.random_range(0..40), rng.random_range(0..40));

            let dist = reference_distances(&m, from);
            let r = find_path(&m, from, to);
            assert_valid(&m, from, &r.steps);
            let end = r.steps.last().copied().unwrap_or(from);

            if let Some(&d) = dist.get(&to) {
                assert!(r.reached, "case {case}");
                assert_eq!(end, to, "case {case}");
                assert_eq!(r.steps.len(), d, "case {case}: not shortest");
            } else {
                assert!(!r.reached, "case {case}");
                let best = dist
                    .iter()
                    .map(|(&c, &d)| (dist2(c, to), d))
                    .min()
                    .expect("from is always in dist");
                assert_eq!(
                    (dist2(end, to), r.steps.len()),
                    best,
                    "case {case}: wrong fallback"
                );
            }
        }
    }

    #[test]
    fn extreme_target_coordinates_do_not_panic() {
        let map = open_map();
        let from = t(32, 32);
        for x in [i32::MIN, -1, 0, i32::MAX] {
            for y in [i32::MIN, 0, i32::MAX] {
                let r = find_path(&map, from, t(x, y));
                let outside = x.unsigned_abs() > 1000 || y.unsigned_abs() > 1000;
                assert_eq!(r.reached, !outside, "{x},{y}");
                assert_valid(&map, from, &r.steps);
            }
        }
    }
}
