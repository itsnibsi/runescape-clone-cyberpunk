//! Pure visibility rules: who sees whom, with hysteresis at the edge.

use shared::constants::{INTEREST_HYSTERESIS, INTEREST_RADIUS};
use shared::coords::TileCoord;
use std::collections::HashMap;

/// Cells are 64 tiles on a side: wider than the interest radius plus its band, so what one can see is in at most
/// three cells along an axis.
const CELL_SHIFT: u32 = 6;

/// Entities bucketed by plane and 64-tile cell, so that "who is near this tile" does not scan the whole world.
/// Only ever looked up by key, never iterated, so its hash order cannot reach the simulation.
pub struct EntityGrid {
    cells: HashMap<(i16, i32, i32), Vec<u32>>,
}

impl EntityGrid {
    /// `entities` as `(id, tile)` in ascending id order; the grid holds indices into that slice.
    pub fn new(entities: &[(u32, TileCoord)]) -> Self {
        let mut cells: HashMap<(i16, i32, i32), Vec<u32>> = HashMap::new();
        for (i, (_, at)) in entities.iter().enumerate() {
            cells
                .entry((at.plane, at.x >> CELL_SHIFT, at.y >> CELL_SHIFT))
                .or_default()
                .push(shared::numeric::sat_u32(i));
        }
        Self { cells }
    }

    /// Fill `out` with the indices, ascending, of every entity that may be within `INTEREST_RADIUS +
    /// INTEREST_HYSTERESIS` of `at` on its plane. A superset: callers still apply [`visibility_change`].
    pub fn near(&self, at: TileCoord, out: &mut Vec<u32>) {
        out.clear();
        let reach = INTEREST_RADIUS.saturating_add(INTEREST_HYSTERESIS);
        let (x0, x1) = (
            at.x.saturating_sub(reach) >> CELL_SHIFT,
            at.x.saturating_add(reach) >> CELL_SHIFT,
        );
        let (y0, y1) = (
            at.y.saturating_sub(reach) >> CELL_SHIFT,
            at.y.saturating_add(reach) >> CELL_SHIFT,
        );
        let mut cells = 0;
        for cx in x0..=x1 {
            for cy in y0..=y1 {
                if let Some(found) = self.cells.get(&(at.plane, cx, cy)) {
                    out.extend_from_slice(found);
                    cells += 1;
                }
            }
        }
        if cells > 1 {
            out.sort_unstable();
        }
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
    fn the_grid_finds_everything_within_reach_in_id_order() {
        let tiles = [
            (3, t(-70, 5)),
            (5, t(0, 0)),
            (8, t(41, -41)),
            (9, t(64, 0)),
            (12, TileCoord::new(1, 1, 1)),
            (20, t(200, 200)),
        ];
        let grid = EntityGrid::new(&tiles);
        let mut near = Vec::new();
        grid.near(t(0, 0), &mut near);
        for (i, (_, at)) in tiles.iter().enumerate() {
            let close = at.plane == 0 && chebyshev(t(0, 0), *at) <= i64::from(R + 1);
            assert!(
                !close || near.contains(&shared::numeric::sat_u32(i)),
                "{at:?} is missed"
            );
        }
        assert!(near.windows(2).all(|w| w[0] < w[1]));
        assert!(!near.contains(&4), "another plane is never near");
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
