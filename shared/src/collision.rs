//! Per-tile collision flags and RS-style step legality.
//!
//! Wall flags describe an edge of the tile that carries them: `WALL_N` is a wall on the north edge of that tile.
//! A wall between two tiles can be recorded on either side; both are honoured. Unloaded map squares count as
//! blocked.

use crate::constants::MAP_SQUARE_TILES;
use crate::coords::{Direction, TileCoord};
use std::collections::HashMap;
use std::ops::BitOr;

/// Bit set of per-tile collision properties.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CollisionFlags(pub u32);

impl CollisionFlags {
    pub const EMPTY: Self = Self(0);
    pub const BLOCKED: Self = Self(1 << 0);
    pub const WALL_N: Self = Self(1 << 1);
    pub const WALL_E: Self = Self(1 << 2);
    pub const WALL_S: Self = Self(1 << 3);
    pub const WALL_W: Self = Self(1 << 4);
    pub const WALL_NE: Self = Self(1 << 5);
    pub const WALL_SE: Self = Self(1 << 6);
    pub const WALL_SW: Self = Self(1 << 7);
    pub const WALL_NW: Self = Self(1 << 8);
    pub const BLOCK_PROJECTILE: Self = Self(1 << 9);
    pub const WATER: Self = Self(1 << 10);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for CollisionFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Sparse collision data: one 64x64 grid per (map square, plane), loaded on demand.
#[derive(Default)]
pub struct CollisionMap {
    squares: HashMap<(i32, i32, u8), Box<[CollisionFlags]>>,
}

impl CollisionMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Make map square `(sx, sy)` on `plane` exist with empty flags (no-op if already loaded).
    pub fn load_square(&mut self, sx: i32, sy: i32, plane: u8) {
        self.squares
            .entry((sx, sy, plane))
            .or_insert_with(|| vec![CollisionFlags::EMPTY; SQUARE_AREA].into_boxed_slice());
    }

    /// Flags at `t`; [`CollisionFlags::BLOCKED`] if the square is not loaded.
    pub fn get(&self, t: TileCoord) -> CollisionFlags {
        let (sx, sy) = t.map_square();
        match self.squares.get(&(sx, sy, t.plane)) {
            Some(grid) => grid[index(t)],
            None => CollisionFlags::BLOCKED,
        }
    }

    /// Overwrite the flags at `t`, loading its square if needed.
    pub fn set(&mut self, t: TileCoord, flags: CollisionFlags) {
        *self.slot(t) = flags;
    }

    /// OR `flags` into the tile at `t`, loading its square if needed.
    pub fn add(&mut self, t: TileCoord, flags: CollisionFlags) {
        let slot = self.slot(t);
        slot.0 |= flags.0;
    }

    /// Clear `flags` from the tile at `t`, loading its square if needed.
    pub fn remove(&mut self, t: TileCoord, flags: CollisionFlags) {
        let slot = self.slot(t);
        slot.0 &= !flags.0;
    }

    fn slot(&mut self, t: TileCoord) -> &mut CollisionFlags {
        let (sx, sy) = t.map_square();
        self.load_square(sx, sy, t.plane);
        let grid = self
            .squares
            .get_mut(&(sx, sy, t.plane))
            .expect("just loaded");
        &mut grid[index(t)]
    }

    /// Whether an entity standing on `from` may take one step in `dir`.
    ///
    /// Diagonals follow RS rules: both orthogonal routes around the corner must be open and no corner wall may sit
    /// on either tile, so entities never cut corners.
    pub fn can_step(&self, from: TileCoord, dir: Direction) -> bool {
        use Direction::*;
        match dir {
            N | E | S | W => self.can_step_orthogonal(from, dir),
            NE => {
                self.can_step_diagonal(from, N, E, CollisionFlags::WALL_NE, CollisionFlags::WALL_SW)
            }
            SE => {
                self.can_step_diagonal(from, S, E, CollisionFlags::WALL_SE, CollisionFlags::WALL_NW)
            }
            SW => {
                self.can_step_diagonal(from, S, W, CollisionFlags::WALL_SW, CollisionFlags::WALL_NE)
            }
            NW => {
                self.can_step_diagonal(from, N, W, CollisionFlags::WALL_NW, CollisionFlags::WALL_SE)
            }
        }
    }

    fn can_step_orthogonal(&self, from: TileCoord, dir: Direction) -> bool {
        let (leave, enter) = match dir {
            Direction::N => (CollisionFlags::WALL_N, CollisionFlags::WALL_S),
            Direction::E => (CollisionFlags::WALL_E, CollisionFlags::WALL_W),
            Direction::S => (CollisionFlags::WALL_S, CollisionFlags::WALL_N),
            Direction::W => (CollisionFlags::WALL_W, CollisionFlags::WALL_E),
            _ => unreachable!("orthogonal only"),
        };
        let to = self.get(from.offset(dir));
        !to.contains(CollisionFlags::BLOCKED)
            && !to.contains(CollisionFlags::WATER)
            && !to.contains(enter)
            && !self.get(from).contains(leave)
    }

    fn can_step_diagonal(
        &self,
        from: TileCoord,
        v: Direction,
        h: Direction,
        corner_out: CollisionFlags,
        corner_in: CollisionFlags,
    ) -> bool {
        let to = from.offset(v).offset(h);
        !self.get(from).contains(corner_out)
            && !self.get(to).contains(corner_in)
            && self.can_step_orthogonal(from, v)
            && self.can_step_orthogonal(from.offset(v), h)
            && self.can_step_orthogonal(from, h)
            && self.can_step_orthogonal(from.offset(h), v)
    }
}

const SQUARE_AREA: usize = (MAP_SQUARE_TILES * MAP_SQUARE_TILES) as usize;

fn index(t: TileCoord) -> usize {
    let (lx, ly) = t.local();
    ly as usize * MAP_SQUARE_TILES as usize + lx as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use CollisionFlags as F;
    use Direction::*;

    const ORIGIN: TileCoord = TileCoord::new(10, 10, 0);

    fn open_map() -> CollisionMap {
        let mut m = CollisionMap::new();
        for sx in -1..=1 {
            for sy in -1..=1 {
                m.load_square(sx, sy, 0);
            }
        }
        m
    }

    #[test]
    fn open_field_allows_all_eight_steps() {
        let m = open_map();
        for d in Direction::ALL {
            assert!(m.can_step(ORIGIN, d), "{d:?}");
        }
    }

    #[test]
    fn get_set_add_remove() {
        let mut m = open_map();
        assert_eq!(m.get(ORIGIN), F::EMPTY);
        m.set(ORIGIN, F::BLOCKED);
        assert_eq!(m.get(ORIGIN), F::BLOCKED);
        m.add(ORIGIN, F::WATER);
        assert!(m.get(ORIGIN).contains(F::BLOCKED | F::WATER));
        m.remove(ORIGIN, F::BLOCKED);
        assert_eq!(m.get(ORIGIN), F::WATER);
    }

    #[test]
    fn blocked_water_stop_entry_but_projectile_flag_does_not() {
        for flag in [F::BLOCKED, F::WATER] {
            let mut m = open_map();
            m.set(ORIGIN.offset(E), flag);
            assert!(!m.can_step(ORIGIN, E));
        }
        let mut m = open_map();
        m.set(ORIGIN.offset(E), F::BLOCK_PROJECTILE);
        assert!(m.can_step(ORIGIN, E));
    }

    #[test]
    fn wall_blocks_only_its_edge_from_both_sides() {
        // (direction of the wall edge on tile A, wall flag on A, opposite flag on the neighbour B)
        let cases = [
            (N, F::WALL_N, F::WALL_S, S),
            (E, F::WALL_E, F::WALL_W, W),
            (S, F::WALL_S, F::WALL_N, N),
            (W, F::WALL_W, F::WALL_E, E),
        ];
        for (dir, on_a, on_b, back) in cases {
            // wall recorded on A's side
            let mut m = open_map();
            m.set(ORIGIN, on_a);
            assert!(!m.can_step(ORIGIN, dir), "{dir:?} out of A");
            assert!(
                !m.can_step(ORIGIN.offset(dir), back),
                "{back:?} into A's wall"
            );
            // wall recorded on B's side
            let mut m = open_map();
            m.set(ORIGIN.offset(dir), on_b);
            assert!(!m.can_step(ORIGIN, dir), "{dir:?} into B's wall");
            assert!(!m.can_step(ORIGIN.offset(dir), back), "{back:?} out of B");
            // other directions are untouched
            for other in [N, E, S, W] {
                if other != dir {
                    assert!(m.can_step(ORIGIN, other), "{other:?} wrongly blocked");
                }
            }
        }
    }

    #[test]
    fn diagonal_blocked_by_either_orthogonal_neighbour() {
        let diagonals = [(NE, N, E), (SE, S, E), (SW, S, W), (NW, N, W)];
        for (diag, o1, o2) in diagonals {
            for blocker in [o1, o2] {
                let mut m = open_map();
                m.set(ORIGIN.offset(blocker), F::BLOCKED);
                assert!(
                    !m.can_step(ORIGIN, diag),
                    "{diag:?} with {blocker:?} blocked"
                );
            }
            let mut m = open_map();
            m.set(ORIGIN.offset(diag), F::BLOCKED);
            assert!(!m.can_step(ORIGIN, diag), "{diag:?} into blocked tile");
        }
    }

    #[test]
    fn diagonal_blocked_by_wall_on_either_orthogonal_route() {
        // Moving NE from A: via E then N, or via N then E.
        let mut m = open_map();
        m.set(ORIGIN.offset(E), F::WALL_N); // blocks E -> NE tile
        assert!(!m.can_step(ORIGIN, NE));
        let mut m = open_map();
        m.set(ORIGIN.offset(N), F::WALL_E); // blocks N -> NE tile
        assert!(!m.can_step(ORIGIN, NE));
        let mut m = open_map();
        m.set(ORIGIN, F::WALL_E); // blocks A -> E
        assert!(!m.can_step(ORIGIN, NE));
    }

    #[test]
    fn corner_walls_block_diagonals_only() {
        let mut m = open_map();
        m.set(ORIGIN, F::WALL_NE);
        assert!(!m.can_step(ORIGIN, NE));
        assert!(m.can_step(ORIGIN, N));
        assert!(m.can_step(ORIGIN, E));
        let mut m = open_map();
        m.set(ORIGIN.offset(NE), F::WALL_SW);
        assert!(!m.can_step(ORIGIN, NE));
        assert!(!m.can_step(ORIGIN.offset(NE), SW));
    }

    #[test]
    fn steps_cross_map_square_boundaries() {
        let m = open_map();
        let edge = TileCoord::new(63, 10, 0);
        assert!(m.can_step(edge, E));
        assert!(m.can_step(TileCoord::new(0, 0, 0), SW));
    }

    #[test]
    fn unloaded_squares_are_blocked() {
        let mut m = CollisionMap::new();
        m.load_square(0, 0, 0);
        assert_eq!(m.get(TileCoord::new(64, 0, 0)), F::BLOCKED);
        assert!(!m.can_step(TileCoord::new(63, 10, 0), E));
        assert!(!m.can_step(TileCoord::new(0, 0, 0), W));
    }

    #[test]
    fn planes_are_independent() {
        let mut m = open_map();
        m.load_square(0, 0, 1);
        m.set(ORIGIN.offset(E), F::BLOCKED);
        let upstairs = TileCoord::new(10, 10, 1);
        m.set(upstairs.offset(N), F::BLOCKED);
        assert!(!m.can_step(ORIGIN, E));
        assert!(m.can_step(ORIGIN, N));
        assert!(m.can_step(upstairs, E));
        assert!(!m.can_step(upstairs, N));
        assert_eq!(MAP_SQUARE_TILES, 64);
    }
}
