//! Pure visibility rules: who sees whom, with hysteresis at the edge.

use shared::constants::{INTEREST_HYSTERESIS, INTEREST_RADIUS};
use shared::coords::TileCoord;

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
