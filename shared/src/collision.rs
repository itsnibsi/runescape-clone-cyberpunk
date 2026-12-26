//! Per-tile collision flags and RS-style step legality.
//!
//! Wall flags describe an edge of the tile that carries them: `WALL_N` is a wall on the north edge of that tile.
//! A wall between two tiles can be recorded on either side; both are honoured. Unloaded map squares count as
//! blocked.

use crate::constants::{MAP_SQUARE_SIZE, MAP_SQUARE_TILES};
use crate::coords::{Direction, TileCoord, real_plane};
use std::collections::HashMap;
use std::ops::BitOr;
use std::sync::Arc;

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

/// Sparse collision data: one 64x64 grid per (map square, plane), loaded on demand. A clone shares every grid until one
/// of the two writes to it, so a map that differs in a few tiles costs a few squares.
#[derive(Clone, Default)]
pub struct CollisionMap {
    squares: HashMap<(i32, i32, i16), Arc<[CollisionFlags]>>,
}

impl CollisionMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Make map square `(sx, sy)` on `plane` exist with empty flags (no-op if already loaded).
    pub fn load_square(&mut self, sx: i32, sy: i32, plane: i16) {
        self.square(sx, sy, plane);
    }

    fn square(&mut self, sx: i32, sy: i32, plane: i16) -> &mut [CollisionFlags] {
        Arc::make_mut(
            self.squares
                .entry((sx, sy, real_plane(plane)))
                .or_insert_with(|| vec![CollisionFlags::EMPTY; SQUARE_AREA].into()),
        )
    }

    /// Flags at `t`; [`CollisionFlags::BLOCKED`] if the square is not loaded.
    pub fn get(&self, t: TileCoord) -> CollisionFlags {
        let (sx, sy) = t.map_square();
        match self.squares.get(&(sx, sy, real_plane(t.plane))) {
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
        &mut self.square(sx, sy, t.plane)[index(t)]
    }

    /// Whether an entity standing on `from` may take one step in `dir`.
    ///
    /// Diagonals follow RS rules: both orthogonal routes around the corner must be open and no corner wall may sit
    /// on either tile, so entities never cut corners.
    pub fn can_step(&self, from: TileCoord, dir: Direction) -> bool {
        step_legal(self, from, dir)
    }

    /// Whether a wall lies on the edge crossed by one orthogonal step from `from`. Diagonals have no single edge
    /// and report `false`.
    pub fn wall_between(&self, from: TileCoord, dir: Direction) -> bool {
        wall_on_edge(self, from, dir)
    }

    /// Whether a shot crosses the edge of one orthogonal step from `from`: only a wall on a tile that stops
    /// projectiles stops it, so a fence is shot through and a shed wall is not.
    pub fn shot_crosses(&self, from: TileCoord, dir: Direction) -> bool {
        let Some((leave, enter)) = edge_flags(dir) else {
            return false;
        };
        let stops = |t: TileCoord, wall| {
            self.get(t)
                .contains(wall | CollisionFlags::BLOCK_PROJECTILE)
        };
        !stops(from, leave) && !stops(from.offset(dir), enter)
    }

    /// Copy the flags of the `size` x `size` tiles whose south-west corner is `origin` into a [`FlagWindow`].
    ///
    /// Copies whole row spans per map square instead of probing tile by tile, so one search pays a handful of
    /// hash lookups instead of one per neighbour test.
    pub fn window(&self, origin: TileCoord, size: i32) -> FlagWindow {
        self.window_with(origin, size, Vec::new())
    }

    /// [`CollisionMap::window`], reusing `flags`' allocation for the copy (its length is reset).
    pub fn window_with(
        &self,
        origin: TileCoord,
        size: i32,
        mut flags: Vec<CollisionFlags>,
    ) -> FlagWindow {
        let n = MAP_SQUARE_SIZE;
        // A negative size is an empty window, not a huge allocation.
        let size = size.max(0);
        // One extra ring of BLOCKED tiles all round, so that the neighbours of any tile inside can be read without
        // checking bounds (`FlagWindow::can_step`).
        let stride = size + 2;
        let stride_len = usize::try_from(stride).unwrap_or(0);
        flags.clear();
        flags.resize(stride_len * stride_len, CollisionFlags::BLOCKED);
        for y in 0..size {
            let ty = origin.y + y;
            let mut x = 0;
            while x < size {
                let tx = origin.x + x;
                let span_tiles = (n - tx.rem_euclid(n)).min(size - x);
                let span = usize::try_from(span_tiles).unwrap_or(1);
                let tile = TileCoord::new(tx, ty, origin.plane);
                let (sx, sy) = tile.map_square();
                if let Some(grid) = self.squares.get(&(sx, sy, real_plane(origin.plane))) {
                    let src = index(tile);
                    let dst = usize::try_from((y + 1) * stride + x + 1).unwrap_or(0);
                    flags[dst..dst + span].copy_from_slice(&grid[src..src + span]);
                }
                x += span_tiles.max(1);
            }
        }
        FlagWindow {
            origin,
            size,
            flags,
        }
    }
}

/// A snapshot of a square region of [`CollisionMap`] flags for fast repeated lookups. Tiles outside the region
/// read as [`CollisionFlags::BLOCKED`].
pub struct FlagWindow {
    origin: TileCoord,
    size: i32,
    /// Row-major with a border of one BLOCKED tile: `(size + 2)` flags per row.
    flags: Vec<CollisionFlags>,
}

impl FlagWindow {
    pub fn get(&self, t: TileCoord) -> CollisionFlags {
        let (dx, dy) = (t.x - self.origin.x, t.y - self.origin.y);
        if t.plane != self.origin.plane
            || !(0..self.size).contains(&dx)
            || !(0..self.size).contains(&dy)
        {
            return CollisionFlags::BLOCKED;
        }
        usize::try_from((dy + 1) * (self.size + 2) + dx + 1)
            .ok()
            .and_then(|i| self.flags.get(i).copied())
            .unwrap_or(CollisionFlags::BLOCKED)
    }

    /// The flags this window was copied into, for reuse by the next [`CollisionMap::window_with`].
    pub fn into_flags(self) -> Vec<CollisionFlags> {
        self.flags
    }

    /// [`FlagWindow::can_step`] for a tile given by its offsets from the window's origin, for searches
    /// that already track window coordinates instead of recomputing them from a tile each neighbour.
    pub(crate) fn can_step_at(&self, dx: i32, dy: i32, dir: Direction) -> bool {
        if !(0..self.size).contains(&dx) || !(0..self.size).contains(&dy) {
            return self.can_step(
                TileCoord::new(
                    self.origin.x.saturating_add(dx),
                    self.origin.y.saturating_add(dy),
                    self.origin.plane,
                ),
                dir,
            );
        }
        let row = self.size + 2;
        let (Ok(at), Ok(stride)) = (
            usize::try_from((dy + 1) * row + dx + 1),
            isize::try_from(row),
        ) else {
            return self.can_step(
                TileCoord::new(
                    self.origin.x.saturating_add(dx),
                    self.origin.y.saturating_add(dy),
                    self.origin.plane,
                ),
                dir,
            );
        };
        step_legal_at(&self.flags, stride, at, dir)
    }

    /// Same rules as [`CollisionMap::can_step`], evaluated on the snapshot.
    pub fn can_step(&self, from: TileCoord, dir: Direction) -> bool {
        let (dx, dy) = (from.x - self.origin.x, from.y - self.origin.y);
        if from.plane != self.origin.plane
            || !(0..self.size).contains(&dx)
            || !(0..self.size).contains(&dy)
        {
            return step_legal(self, from, dir);
        }
        let row = self.size + 2;
        let (Ok(at), Ok(stride)) = (
            usize::try_from((dy + 1) * row + dx + 1),
            isize::try_from(row),
        ) else {
            return step_legal(self, from, dir);
        };
        step_legal_at(&self.flags, stride, at, dir)
    }
}

/// [`step_legal`] on a bordered window: `at` is a tile inside it, so every tile within one step is in `flags`.
fn step_legal_at(flags: &[CollisionFlags], stride: isize, at: usize, dir: Direction) -> bool {
    use CollisionFlags as F;
    use Direction::*;
    // Direct indexing: the contract above puts every read inside `flags` (the border ring included).
    let flag = |i: usize| flags[i];
    let shift = |i: usize, d: Direction| {
        let (dx, dy) = d.delta();
        i.wrapping_add_signed(dx as isize + dy as isize * stride)
    };
    let ortho = |from: usize, d: Direction| {
        let to = flag(shift(from, d));
        if to.contains(F::BLOCKED) || to.contains(F::WATER) {
            return false;
        }
        match edge_flags(d) {
            Some((leave, enter)) => !flag(from).contains(leave) && !to.contains(enter),
            None => true,
        }
    };
    let diagonal = |v: Direction, h: Direction, corner_out: F, corner_in: F| {
        let (via_v, via_h) = (shift(at, v), shift(at, h));
        let to = shift(via_v, h);
        !flag(at).contains(corner_out)
            && !flag(to).contains(corner_in)
            && ortho(at, v)
            && ortho(via_v, h)
            && ortho(at, h)
            && ortho(via_h, v)
    };
    match dir {
        N | E | S | W => ortho(at, dir),
        NE => diagonal(N, E, F::WALL_NE, F::WALL_SW),
        SE => diagonal(S, E, F::WALL_SE, F::WALL_NW),
        SW => diagonal(S, W, F::WALL_SW, F::WALL_NE),
        NW => diagonal(N, W, F::WALL_NW, F::WALL_SE),
    }
}

/// Tile flag lookup shared by [`CollisionMap`] and [`FlagWindow`] so both use one set of step rules.
trait FlagSource {
    fn flags_at(&self, t: TileCoord) -> CollisionFlags;
}

impl FlagSource for CollisionMap {
    fn flags_at(&self, t: TileCoord) -> CollisionFlags {
        self.get(t)
    }
}

impl FlagSource for FlagWindow {
    fn flags_at(&self, t: TileCoord) -> CollisionFlags {
        self.get(t)
    }
}

fn step_legal(src: &impl FlagSource, from: TileCoord, dir: Direction) -> bool {
    use CollisionFlags as F;
    use Direction::*;
    match dir {
        N | E | S | W => step_orthogonal(src, from, dir),
        NE => step_diagonal(src, from, N, E, F::WALL_NE, F::WALL_SW),
        SE => step_diagonal(src, from, S, E, F::WALL_SE, F::WALL_NW),
        SW => step_diagonal(src, from, S, W, F::WALL_SW, F::WALL_NE),
        NW => step_diagonal(src, from, N, W, F::WALL_NW, F::WALL_SE),
    }
}

/// The wall flags of the edge an orthogonal step crosses: on the tile left and on the tile entered.
fn edge_flags(dir: Direction) -> Option<(CollisionFlags, CollisionFlags)> {
    use CollisionFlags as F;
    match dir {
        Direction::N => Some((F::WALL_N, F::WALL_S)),
        Direction::E => Some((F::WALL_E, F::WALL_W)),
        Direction::S => Some((F::WALL_S, F::WALL_N)),
        Direction::W => Some((F::WALL_W, F::WALL_E)),
        _ => None,
    }
}

/// A wall between two tiles may be recorded on either of them.
fn wall_on_edge(src: &impl FlagSource, from: TileCoord, dir: Direction) -> bool {
    let Some((leave, enter)) = edge_flags(dir) else {
        return false;
    };
    src.flags_at(from).contains(leave) || src.flags_at(from.offset(dir)).contains(enter)
}

fn step_orthogonal(src: &impl FlagSource, from: TileCoord, dir: Direction) -> bool {
    let to = src.flags_at(from.offset(dir));
    !to.contains(CollisionFlags::BLOCKED)
        && !to.contains(CollisionFlags::WATER)
        && !wall_on_edge(src, from, dir)
}

fn step_diagonal(
    src: &impl FlagSource,
    from: TileCoord,
    v: Direction,
    h: Direction,
    corner_out: CollisionFlags,
    corner_in: CollisionFlags,
) -> bool {
    let to = from.offset(v).offset(h);
    !src.flags_at(from).contains(corner_out)
        && !src.flags_at(to).contains(corner_in)
        && step_orthogonal(src, from, v)
        && step_orthogonal(src, from.offset(v), h)
        && step_orthogonal(src, from, h)
        && step_orthogonal(src, from.offset(h), v)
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
    fn a_clone_shares_until_written_and_never_writes_back() {
        let mut base = CollisionMap::new();
        let (near, far) = (TileCoord::new(1, 1, 0), TileCoord::new(70, 1, 0));
        base.load_square(0, 0, 0);
        base.load_square(1, 0, 0);
        let mut copy = base.clone();
        copy.add(near, CollisionFlags::BLOCKED);
        assert_eq!(base.get(near), CollisionFlags::EMPTY);
        assert_eq!(copy.get(near), CollisionFlags::BLOCKED);
        let shared = |m: &CollisionMap, t: TileCoord| {
            let (sx, sy) = t.map_square();
            Arc::as_ptr(&m.squares[&(sx, sy, 0)])
        };
        assert!(std::ptr::addr_eq(shared(&base, far), shared(&copy, far)));
        assert!(!std::ptr::addr_eq(shared(&base, near), shared(&copy, near)));
    }

    #[test]
    fn open_field_allows_all_eight_steps() {
        let m = open_map();
        for d in Direction::ALL {
            assert!(m.can_step(ORIGIN, d), "{d:?}");
        }
    }

    #[test]
    fn a_negative_window_is_empty_and_blocked() {
        let m = CollisionMap::default();
        let w = m.window(TileCoord::new(0, 0, 0), -5);
        assert!(
            w.get(TileCoord::new(0, 0, 0))
                .contains(CollisionFlags::BLOCKED)
        );
    }

    #[test]
    fn window_matches_get_and_can_step_across_square_borders() {
        let mut m = open_map();
        m.set(TileCoord::new(63, 5, 0), F::BLOCKED | F::WALL_N);
        m.set(TileCoord::new(64, 5, 0), F::WALL_W);
        m.set(TileCoord::new(-1, 7, 0), F::WATER);
        m.set(TileCoord::new(0, 8, 0), F::WALL_SE);
        // Spans three squares in x and two in y, partly beyond the loaded area.
        let origin = TileCoord::new(-70, -3, 0);
        let w = m.window(origin, 150);
        for y in -6..20 {
            for x in -75..140 {
                let t = TileCoord::new(x, y, 0);
                let inside =
                    (0..150).contains(&(x - origin.x)) && (0..150).contains(&(y - origin.y));
                let expect = if inside { m.get(t) } else { F::BLOCKED };
                assert_eq!(w.get(t), expect, "{x},{y}");
                if inside {
                    for d in Direction::ALL {
                        // The search only steps to tiles inside its window, so compare only those.
                        let to = t.offset(d);
                        if !(0..150).contains(&(to.x - origin.x))
                            || !(0..150).contains(&(to.y - origin.y))
                        {
                            continue;
                        }
                        assert_eq!(w.can_step(t, d), m.can_step(t, d), "{x},{y} {d:?}");
                    }
                }
            }
        }
        assert_eq!(w.get(TileCoord::new(10, 10, 1)), F::BLOCKED, "other plane");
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
