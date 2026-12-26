//! Pure visibility rules: who sees whom, with hysteresis at the edge.

use shared::constants::{INTEREST_HYSTERESIS, INTEREST_RADIUS};
use shared::coords::TileCoord;

/// Cells are 32 tiles on a side, so what one can see is in at most four cells along an axis and a search
/// scans at most about twice the tiles it keeps (64-tile cells scanned about three times the kept square).
const CELL_SHIFT: u32 = 5;

/// One entity for the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub id: u32,
    pub at: TileCoord,
    /// Moved without walking this tick: whoever saw it must be told anew.
    pub jumped: bool,
    pub player: bool,
    /// Only there at some stage, and under which condition.
    pub when: Option<usize>,
}

/// Entities bucketed by plane and cell, so that "who is near this tile" does not scan the whole world.
/// Buckets are one sorted directory searched by binary search: built fresh each tick, a hash map's
/// hashing and growth cost more than it saved, and a sorted directory searches in a few integer compares.
pub struct EntityGrid {
    /// `(cell, start, end)` runs into `at`, in ascending cell order.
    cells: Vec<((i16, i32, i32), u32, u32)>,
    /// Entity indices, grouped by cell.
    at: Vec<u32>,
}

/// The indices found near a tile, as bits: reading them back is in ascending order without sorting, which was most of
/// what a crowd cost.
#[derive(Default)]
pub struct Near {
    words: Vec<u64>,
}

impl Near {
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.words.iter().enumerate().flat_map(|(i, &word)| {
            let mut left = word;
            std::iter::from_fn(move || {
                if left == 0 {
                    return None;
                }
                let bit = left.trailing_zeros();
                left &= left - 1;
                Some(i * 64 + bit as usize)
            })
        })
    }
}

impl EntityGrid {
    /// `entities` in ascending id order; the grid holds indices into that slice.
    pub fn new(entities: &[Seen]) -> Self {
        let mut keyed: Vec<((i16, i32, i32), u32)> = entities
            .iter()
            .enumerate()
            .map(|(i, e)| {
                (
                    (e.at.plane, e.at.x >> CELL_SHIFT, e.at.y >> CELL_SHIFT),
                    shared::numeric::sat_u32(i),
                )
            })
            .collect();
        keyed.sort_unstable();
        let mut cells: Vec<((i16, i32, i32), u32, u32)> = Vec::new();
        let mut at: Vec<u32> = Vec::with_capacity(keyed.len());
        for (key, i) in keyed {
            match cells.last_mut() {
                Some((k, _, end)) if *k == key => *end += 1,
                _ => cells.push((
                    key,
                    shared::numeric::sat_u32(at.len()),
                    shared::numeric::sat_u32(at.len()) + 1,
                )),
            }
            at.push(i);
        }
        Self { cells, at }
    }

    /// Fill `out` with every entity within `INTEREST_RADIUS + INTEREST_HYSTERESIS` of `at` on its plane. `entities`
    /// is what the grid was made from.
    pub fn near(&self, entities: &[Seen], at: TileCoord, out: &mut Near) {
        out.words.clear();
        out.words.resize(entities.len().div_ceil(64), 0);
        let reach = INTEREST_RADIUS.saturating_add(INTEREST_HYSTERESIS);
        let (x0, x1) = (
            at.x.saturating_sub(reach) >> CELL_SHIFT,
            at.x.saturating_add(reach) >> CELL_SHIFT,
        );
        let (y0, y1) = (
            at.y.saturating_sub(reach) >> CELL_SHIFT,
            at.y.saturating_add(reach) >> CELL_SHIFT,
        );
        for cx in x0..=x1 {
            for cy in y0..=y1 {
                let key = (at.plane, cx, cy);
                let Ok(found) = self.cells.binary_search_by(|(k, _, _)| k.cmp(&key)) else {
                    continue;
                };
                let (_, start, end) = self.cells[found];
                for &i in &self.at[start as usize..end as usize] {
                    let i = i as usize;
                    if chebyshev(at, entities[i].at) <= i64::from(reach) {
                        out.words[i / 64] |= 1 << (i % 64);
                    }
                }
            }
        }
    }
}

/// How far players see each other, widest first: ordinarily the first, and one of the others in a crowd.
const CROWD_RADII: [i32; 6] = [INTEREST_RADIUS, 28, 20, 14, 10, 7];

/// How far a player who sees other players `now` tiles away should see them, with `distances` to those near, so that
/// about `most` are shown. It widens only when there is room to spare, or a crowd at the limit would flicker.
pub fn crowd_radius(now: i32, most: usize, distances: &[i64]) -> i32 {
    let fits = |radius: i32| {
        let most = if radius > now { most / 5 * 4 } else { most };
        let within = distances.iter().filter(|d| **d <= i64::from(radius));
        within.count() <= most
    };
    let [.., least] = CROWD_RADII;
    CROWD_RADII.into_iter().find(|&r| fits(r)).unwrap_or(least)
}

/// Entity ids in ascending order. A tree of them was slower to walk, and everyone's is walked every tick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdSet(Vec<u32>);

impl IdSet {
    pub fn contains(&self, id: &u32) -> bool {
        self.0.binary_search(id).is_ok()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, u32> {
        self.0.iter()
    }

    /// Take out `left` and put in `entered`, both in ascending order.
    pub fn update(&mut self, left: &[u32], entered: &[u32]) {
        if !left.is_empty() {
            // Both runs are in order: compact in place in one pass instead of a search per id.
            let mut write = 0;
            let mut gone = 0;
            for read in 0..self.0.len() {
                let id = self.0[read];
                while gone < left.len() && left[gone] < id {
                    gone += 1;
                }
                if gone < left.len() && left[gone] == id {
                    gone += 1;
                    continue;
                }
                self.0[write] = id;
                write += 1;
            }
            self.0.truncate(write);
        }
        if !entered.is_empty() {
            self.0.extend_from_slice(entered);
            // Two runs already in order, which this sort is made for.
            self.0.sort();
            self.0.dedup();
        }
    }
}

impl<'a> IntoIterator for &'a IdSet {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// What a recipient should do about one other entity this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Not known and in range: start tracking and announce it.
    Enter,
    /// Known and out of range (or on another plane): stop tracking and announce it.
    Leave,
    /// Known and still in range.
    Keep,
    /// Not known and out of range.
    None,
}

/// Chebyshev (king-move) distance between two tiles on the same plane.
pub fn chebyshev(a: TileCoord, b: TileCoord) -> i64 {
    let (dx, dy) = (
        (i64::from(a.x) - i64::from(b.x)).abs(),
        (i64::from(a.y) - i64::from(b.y)).abs(),
    );
    dx.max(dy)
}

/// Decide `observer`'s view of `other`. Entering needs distance <= `INTEREST_RADIUS`; a known entity is only
/// dropped beyond `INTEREST_RADIUS + INTEREST_HYSTERESIS`, so walking along the edge does not flap.
pub fn visibility_change(was_known: bool, observer: TileCoord, other: TileCoord) -> Change {
    if observer.plane != other.plane {
        return if was_known {
            Change::Leave
        } else {
            Change::None
        };
    }
    let d = chebyshev(observer, other);
    match (was_known, d) {
        (false, d) if d <= i64::from(INTEREST_RADIUS) => Change::Enter,
        (false, _) => Change::None,
        (true, d) if d > i64::from(INTEREST_RADIUS + INTEREST_HYSTERESIS) => Change::Leave,
        (true, _) => Change::Keep,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_finds_exactly_what_is_within_reach_in_id_order() {
        let tiles = [
            t(-70, 5),
            t(0, 0),
            t(41, -41),
            t(42, 0),
            t(64, 0),
            TileCoord::new(1, 1, 1),
            t(200, 200),
        ];
        // More than one word of bits.
        let seen: Vec<Seen> = (0..)
            .zip(tiles.iter().cycle().take(150))
            .map(|(id, &at)| Seen {
                id,
                at,
                jumped: false,
                player: false,
                when: None,
            })
            .collect();
        let mut near = Near::default();
        EntityGrid::new(&seen).near(&seen, t(0, 0), &mut near);
        let wanted: Vec<usize> = (0..150)
            .filter(|&i| {
                seen[i].at.plane == 0 && chebyshev(t(0, 0), seen[i].at) <= i64::from(R + 1)
            })
            .collect();
        assert!(!wanted.is_empty());
        assert_eq!(near.iter().collect::<Vec<_>>(), wanted);
    }

    #[test]
    fn a_crowd_is_seen_less_far_and_does_not_flicker() {
        // One person on every distance from 1 to 40, five times over.
        let crowd: Vec<i64> = (0..200).map(|i| i % 40 + 1).collect();
        assert_eq!(crowd_radius(R, 200, &crowd), R);
        assert_eq!(crowd_radius(R, 199, &crowd), 28, "140 of them");
        assert_eq!(crowd_radius(28, 200, &crowd), 28, "no room to spare yet");
        assert_eq!(crowd_radius(28, 250, &crowd), R);
        assert_eq!(crowd_radius(R, 3, &crowd), 7, "never less than this");
        assert_eq!(crowd_radius(7, 3, &[]), R);
    }

    #[test]
    fn an_id_set_stays_in_order() {
        let mut set = IdSet::default();
        set.update(&[], &[5, 9]);
        set.update(&[5], &[1, 7, 12]);
        assert_eq!(set.iter().copied().collect::<Vec<_>>(), [1, 7, 9, 12]);
        assert!(set.contains(&7) && !set.contains(&5));
        assert_eq!(set.len(), 4);
    }

    const R: i32 = INTEREST_RADIUS;

    fn t(x: i32, y: i32) -> TileCoord {
        TileCoord::new(x, y, 0)
    }

    #[test]
    fn chebyshev_is_the_larger_axis() {
        assert_eq!(chebyshev(t(0, 0), t(3, -7)), 7);
        assert_eq!(chebyshev(t(5, 5), t(5, 5)), 0);
        assert_eq!(
            chebyshev(t(i32::MIN, 0), t(i32::MAX, 0)),
            i64::from(u32::MAX)
        );
    }

    #[test]
    fn unknown_entities_enter_at_the_radius_not_beyond() {
        let o = t(0, 0);
        assert_eq!(visibility_change(false, o, t(R, 0)), Change::Enter);
        assert_eq!(visibility_change(false, o, t(R, R)), Change::Enter);
        assert_eq!(visibility_change(false, o, t(-R, 3)), Change::Enter);
        assert_eq!(visibility_change(false, o, t(R + 1, 0)), Change::None);
        assert_eq!(visibility_change(false, o, t(R + 1, R + 1)), Change::None);
    }

    #[test]
    fn known_entities_stay_until_past_the_hysteresis_band() {
        let o = t(0, 0);
        assert_eq!(visibility_change(true, o, t(R, 0)), Change::Keep);
        assert_eq!(visibility_change(true, o, t(R + 1, 0)), Change::Keep);
        assert_eq!(visibility_change(true, o, t(R + 2, 0)), Change::Leave);
        assert_eq!(visibility_change(true, o, t(0, -R - 2)), Change::Leave);
    }

    #[test]
    fn another_plane_is_never_visible() {
        let o = TileCoord::new(0, 0, 0);
        let up = TileCoord::new(0, 0, 1);
        assert_eq!(visibility_change(false, o, up), Change::None);
        assert_eq!(visibility_change(true, o, up), Change::Leave);
    }
}
