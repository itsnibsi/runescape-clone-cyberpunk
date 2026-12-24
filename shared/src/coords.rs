//! Tile coordinates and directions. +x is east, +y is north.

use crate::constants::{CHUNK_SIZE, MAP_SQUARE_SIZE};
use serde::{Deserialize, Serialize, Serializer};

/// Compass direction of a single step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Direction {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

impl Direction {
    pub const ALL: [Direction; 8] = [
        Direction::N,
        Direction::NE,
        Direction::E,
        Direction::SE,
        Direction::S,
        Direction::SW,
        Direction::W,
        Direction::NW,
    ];

    /// `(dx, dy)` of one step.
    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::N => (0, 1),
            Direction::NE => (1, 1),
            Direction::E => (1, 0),
            Direction::SE => (1, -1),
            Direction::S => (0, -1),
            Direction::SW => (-1, -1),
            Direction::W => (-1, 0),
            Direction::NW => (-1, 1),
        }
    }
}

/// A tile in the world: global x/y plus its level (`plane`): 0 is the ground, upper floors count up, below ground counts
/// down.
///
/// The server also keeps copies of a place for one group each: copy `n` is the same tiles `n * COPY_PLANES` planes up, so
/// that whatever tells planes apart tells copies apart. Collision is read from the real plane, and only that is ever
/// written or sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TileCoord {
    pub x: i32,
    pub y: i32,
    #[serde(serialize_with = "real_only")]
    pub plane: i16,
}

/// Planes between a place and its next copy: real levels run from -32 to 31.
pub const COPY_PLANES: i16 = 64;

/// The level a plane is on, whichever copy it belongs to.
pub const fn real_plane(plane: i16) -> i16 {
    let half = COPY_PLANES / 2;
    plane.wrapping_add(half).rem_euclid(COPY_PLANES) - half
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde's signature")]
fn real_only<S: Serializer>(plane: &i16, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_i16(real_plane(*plane))
}

impl TileCoord {
    pub const fn new(x: i32, y: i32, plane: i16) -> Self {
        Self { x, y, plane }
    }

    /// The same tile in the world everybody shares.
    pub const fn real(self) -> Self {
        Self::new(self.x, self.y, real_plane(self.plane))
    }

    /// Which copy of the place this is; 0 for the world everybody shares.
    pub const fn copy(self) -> i16 {
        self.plane
            .wrapping_add(COPY_PLANES / 2)
            .div_euclid(COPY_PLANES)
    }

    /// The same tile in copy `number`, which is at most 500.
    pub const fn in_copy(self, number: i16) -> Self {
        let plane = real_plane(self.plane).wrapping_add(number.wrapping_mul(COPY_PLANES));
        Self::new(self.x, self.y, plane)
    }

    /// The neighbouring tile one step in `dir`, same plane.
    pub fn offset(self, dir: Direction) -> Self {
        let (dx, dy) = dir.delta();
        Self::new(self.x + dx, self.y + dy, self.plane)
    }

    /// Map square index `(sx, sy)` (64x64 tiles each).
    pub fn map_square(self) -> (i32, i32) {
        let size = MAP_SQUARE_SIZE;
        (self.x.div_euclid(size), self.y.div_euclid(size))
    }

    /// Global chunk index `(cx, cy)` (8x8 tiles each).
    pub fn chunk(self) -> (i32, i32) {
        let size = CHUNK_SIZE;
        (self.x.div_euclid(size), self.y.div_euclid(size))
    }

    /// Position inside the map square, each in 0..64.
    pub fn local(self) -> (u8, u8) {
        // `rem_euclid` of a positive size is in 0..size, so it always fits a `u8`.
        let part = |v: i32| u8::try_from(v.rem_euclid(MAP_SQUARE_SIZE)).unwrap_or(0);
        (part(self.x), part(self.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_is_in_the_square_for_any_coordinate() {
        for v in [i32::MIN, -65, -64, -1, 0, 63, 64, i32::MAX] {
            let (lx, ly) = TileCoord::new(v, v, 0).local();
            assert!(lx < 64 && ly < 64, "{v}");
        }
        assert_eq!(TileCoord::new(-1, -64, 0).local(), (63, 0));
    }

    #[test]
    fn deltas_for_all_eight_directions() {
        use Direction::*;
        let expected = [
            (N, (0, 1)),
            (NE, (1, 1)),
            (E, (1, 0)),
            (SE, (1, -1)),
            (S, (0, -1)),
            (SW, (-1, -1)),
            (W, (-1, 0)),
            (NW, (-1, 1)),
        ];
        for (d, delta) in expected {
            assert_eq!(d.delta(), delta, "{d:?}");
        }
        assert_eq!(Direction::ALL.len(), 8);
    }

    #[test]
    fn a_copy_is_a_plane_of_its_own_and_is_never_written_down() {
        for plane in [-32, -1, 0, 8, 31] {
            let here = TileCoord::new(3, 4, plane);
            assert_eq!((here.copy(), here.real()), (0, here));
            for number in [1, 2, 500] {
                let there = here.in_copy(number);
                assert_ne!(there.plane, plane);
                assert_eq!((there.copy(), there.real()), (number, here));
                assert_eq!(there.in_copy(0), here);
                let sent = postcard::to_allocvec(&there).unwrap();
                assert_eq!(postcard::from_bytes::<TileCoord>(&sent).unwrap(), here);
            }
        }
    }

    #[test]
    fn offset_keeps_plane() {
        let t = TileCoord::new(10, 20, 2).offset(Direction::NE);
        assert_eq!(t, TileCoord::new(11, 21, 2));
    }

    #[test]
    fn map_square_and_local_floor_for_negatives() {
        let t = TileCoord::new(-1, -1, 0);
        assert_eq!(t.map_square(), (-1, -1));
        assert_eq!(t.local(), (63, 63));
        let t = TileCoord::new(-64, 64, 0);
        assert_eq!(t.map_square(), (-1, 1));
        assert_eq!(t.local(), (0, 0));
    }

    #[test]
    fn positive_map_square_boundaries() {
        assert_eq!(TileCoord::new(63, 0, 0).map_square(), (0, 0));
        assert_eq!(TileCoord::new(64, 0, 0).map_square(), (1, 0));
        assert_eq!(TileCoord::new(130, 5, 0).local(), (2, 5));
    }

    #[test]
    fn chunk_indices() {
        assert_eq!(TileCoord::new(7, 0, 0).chunk(), (0, 0));
        assert_eq!(TileCoord::new(8, 0, 0).chunk(), (1, 0));
        assert_eq!(TileCoord::new(-1, -9, 0).chunk(), (-1, -2));
        assert_eq!(CHUNK_SIZE, 8);
        assert_eq!(MAP_SQUARE_SIZE, 64);
    }
}
