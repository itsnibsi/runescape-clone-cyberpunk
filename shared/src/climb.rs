//! Where a ladder, hatch, manhole or staircase puts you. The rule is played by `content/scripts/server/objects/climbing.luau`
//! (`move_to`); this mirror lets the tools follow levels without running scripts. A test in `server` compares the two on
//! the real map, so they cannot drift apart unnoticed.

use crate::coords::TileCoord;

/// The tile `steps` ahead of an anchor turned `rot` quarter turns (negative: behind it). Unturned, ahead is north.
fn ahead(x: i32, y: i32, rot: u8, steps: i32) -> (i32, i32) {
    let (dx, dy) = match rot % 4 {
        0 => (0, 1),
        1 => (-1, 0),
        2 => (0, -1),
        _ => (1, 0),
    };
    (x + dx * steps, y + dy * steps)
}

/// Where climbing `key` from the placement at `(x, y)` on `level` lands, if `key` is one of the ways between levels.
/// `length` is the definition's, before turning (the way a staircase runs).
pub fn destination(
    key: &str,
    x: i32,
    y: i32,
    rot: u8,
    level: i16,
    _width: u8,
    length: u8,
) -> Option<TileCoord> {
    // The script sees the turned footprint and picks the side that runs the way the stairs face: always the length.
    let run = i32::from(length);
    let (steps, to) = match key {
        "object.ladder_up" => (-1, level + 1),
        "object.ladder_down" | "object.manhole" | "object.stairs_down" => (-1, level - 1),
        "object.stairs_up" => (run, level + 1),
        _ => return None,
    };
    let (x, y) = ahead(x, y, rot, steps);
    Some(TileCoord::new(x, y, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ladders_come_out_in_front_of_the_one_at_the_other_end() {
        // Unturned, a ladder faces north, so you stand south of it.
        assert_eq!(
            destination("object.ladder_up", 10, 10, 0, 0, 1, 1),
            Some(TileCoord::new(10, 9, 1))
        );
        assert_eq!(
            destination("object.ladder_down", 10, 10, 1, 1, 1, 1),
            Some(TileCoord::new(11, 10, 0))
        );
    }

    #[test]
    fn stairs_up_come_out_past_the_top() {
        // 2 wide, 3 long, unturned: three tiles north of the anchor.
        assert_eq!(
            destination("object.stairs_up", 5, 5, 0, 0, 2, 3),
            Some(TileCoord::new(5, 8, 1))
        );
        // Turned a quarter, it climbs west, still three tiles.
        assert_eq!(
            destination("object.stairs_up", 5, 5, 1, 0, 2, 3),
            Some(TileCoord::new(2, 5, 1))
        );
        assert_eq!(
            destination("object.stairs_down", 5, 8, 0, 1, 2, 3),
            Some(TileCoord::new(5, 7, 0))
        );
    }

    #[test]
    fn other_things_go_nowhere() {
        assert_eq!(destination("object.crate", 1, 1, 0, 0, 1, 1), None);
    }
}
