//! Edits of the land and what is built tile by tile: ground, height, walls, the spawn, squares and zones.

use super::change::{Change, Delta};
use super::ops::labelled;
use super::{Document, EditError, FileStyle, Key, SIZE, Thing, Tiles, cell, key_of};
use crate::map::{MapSquare, Placement, SQUARE_LIMIT, too_loose};
use crate::zones::Zone;
use std::collections::{BTreeMap, BTreeSet};

/// A surface for a tile.
pub(super) type Paint = ((i32, i32), char);
/// Tiles or corners, each with what to put there, by square.
type BySquare<T> = BTreeMap<Key, Vec<((i32, i32), T)>>;

/// The surface letters a tile can have; `.` is no ground.
pub const SURFACES: &str = ".dgcmapw";
/// How far a corner may be raised or lowered, in steps.
pub const MAX_HEIGHT: i16 = 400;
/// The most squares one region may add.
const MAX_REGION: i64 = 64;
/// The most tiles a wall line may be long.
const MAX_WALL: i32 = 192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeightMode {
    /// Raise or lower by the amount.
    Add,
    /// Set to the amount.
    Set,
    /// Move to the mean of the corner and its four neighbours.
    Smooth,
}

fn surface_of(surface: char) -> Result<char, EditError> {
    SURFACES
        .contains(surface)
        .then_some(surface)
        .ok_or_else(|| EditError::new(format!("unknown surface {surface:?}")))
}

impl Document {
    /// Change the surface of these tiles, grouped by square. Tiles with no square are passed over.
    pub(super) fn set_surfaces(
        &mut self,
        tiles: &[((i32, i32), char)],
        level: i16,
        done: &mut Vec<Change>,
    ) -> usize {
        let mut by_square: BySquare<char> = BTreeMap::new();
        for &(tile, surface) in tiles {
            by_square
                .entry(key_of(tile, level))
                .or_default()
                .push((tile, surface));
        }
        let mut found = 0;
        for (at, tiles) in by_square {
            let Some(square) = self.squares.get(&at) else {
                continue;
            };
            found += tiles.len();
            let before = square.map.rows.clone();
            let mut grid: Vec<Vec<char>> = before.iter().map(|r| r.chars().collect()).collect();
            for (tile, surface) in tiles {
                let (column, row) = cell(tile);
                if let Some(slot) = grid.get_mut(row).and_then(|r| r.get_mut(column)) {
                    *slot = surface;
                }
            }
            let after: Vec<String> = grid.into_iter().map(|r| r.into_iter().collect()).collect();
            if after != before {
                self.act(Change::Rows { at, before, after }, done);
            }
        }
        found
    }

    pub fn paint_ground(
        &mut self,
        tiles: &[(i32, i32)],
        level: i16,
        surface: char,
    ) -> Result<Delta, EditError> {
        let surface = surface_of(surface)?;
        let mirror = self.mirror;
        let tiles: Vec<_> = tiles
            .iter()
            .flat_map(|&tile| mirror.tiles(tile))
            .map(|tile| (tile, surface))
            .collect();
        self.edit(
            |_, _| "Paint ground".into(),
            |d, done| {
                if d.set_surfaces(&tiles, level, done) == 0 && !tiles.is_empty() {
                    return Err(EditError::new("there is no square there; create it first"));
                }
                Ok(())
            },
        )
    }

    /// Paint the ground of one surface connected to `tile`, within the squares next to its own.
    pub fn fill_ground(
        &mut self,
        tile: (i32, i32),
        level: i16,
        surface: char,
    ) -> Result<Delta, EditError> {
        let surface = surface_of(surface)?;
        self.require_square(tile, level)?;
        let from = self.ground_at(tile, level);
        let home = key_of(tile, level);
        let within = |(x, y): (i32, i32)| {
            let key = key_of((x, y), level);
            key.0.abs_diff(home.0) <= 1
                && key.1.abs_diff(home.1) <= 1
                && self.squares.contains_key(&key)
        };
        let mut seen = BTreeSet::new();
        // The mirrored starts too, where they are the same ground.
        let mut open: Vec<(i32, i32)> = self
            .mirror
            .tiles(tile)
            .into_iter()
            .filter(|&t| within(t) && self.ground_at(t, level) == from)
            .collect();
        while let Some((x, y)) = open.pop() {
            if !seen.insert((x, y)) {
                continue;
            }
            for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !seen.contains(&next) && within(next) && self.ground_at(next, level) == from {
                    open.push(next);
                }
            }
        }
        let tiles: Vec<_> = seen.into_iter().map(|t| (t, surface)).collect();
        self.edit(
            |_, _| "Fill ground".into(),
            |d, done| {
                if from != surface {
                    d.set_surfaces(&tiles, level, done);
                }
                Ok(())
            },
        )
    }

    pub fn paint_height(
        &mut self,
        corners: &[(i32, i32)],
        mode: HeightMode,
        amount: i16,
    ) -> Result<Delta, EditError> {
        let mirror = self.mirror;
        let corners: BTreeSet<(i32, i32)> =
            corners.iter().flat_map(|&c| mirror.corners(c)).collect();
        // All read before any is written, so that smoothing does not depend on the order.
        let targets: Vec<((i32, i32), i16)> = corners
            .into_iter()
            .map(|(x, y)| {
                let now = self.corner_height((x, y));
                let height = match mode {
                    HeightMode::Add => now.saturating_add(amount),
                    HeightMode::Set => amount,
                    HeightMode::Smooth => {
                        let around = [(x, y), (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
                        let present = around
                            .iter()
                            .filter(|&&c| self.squares.contains_key(&key_of(c, 0)));
                        let (sum, count) = present.fold((0i32, 0i32), |(sum, count), &c| {
                            (sum + i32::from(self.corner_height(c)), count + 1)
                        });
                        let mean = if count == 0 {
                            0
                        } else {
                            (sum * 2 + count).div_euclid(count * 2)
                        };
                        i16::try_from(mean).unwrap_or(now)
                    }
                };
                ((x, y), height.clamp(-MAX_HEIGHT, MAX_HEIGHT))
            })
            .collect();
        self.edit(
            |_, _| "Change height".into(),
            |d, done| {
                let mut by_square: BySquare<i16> = BTreeMap::new();
                for &(corner, height) in &targets {
                    by_square
                        .entry(key_of(corner, 0))
                        .or_default()
                        .push((corner, height));
                }
                if !by_square.is_empty() && by_square.keys().all(|k| !d.squares.contains_key(k)) {
                    return Err(EditError::new("there is no square there; create it first"));
                }
                let side = usize::try_from(SIZE).unwrap_or(0);
                for (at, corners) in by_square {
                    let Some(square) = d.squares.get(&at) else {
                        continue;
                    };
                    let before = square.map.heights.clone();
                    let mut after = if before.is_empty() {
                        vec![vec![0; side]; side]
                    } else {
                        before.clone()
                    };
                    for (corner, height) in corners {
                        let (column, row) = cell(corner);
                        if let Some(slot) = after.get_mut(row).and_then(|r| r.get_mut(column)) {
                            *slot = height;
                        }
                    }
                    if after.iter().flatten().all(|&h| h == 0) {
                        after.clear();
                    }
                    if after != before {
                        d.act(Change::Heights { at, before, after }, done);
                    }
                }
                Ok(())
            },
        )
    }

    /// A wall piece on the given side of `tile`, or the same edge seen from `other` if `tile` has no square.
    fn wall(
        &self,
        key: &str,
        (tile, rot): ((i32, i32), u8),
        other: ((i32, i32), u8),
        level: i16,
    ) -> Thing {
        let ((x, y), rot) = if self.squares.contains_key(&key_of(tile, level)) {
            (tile, rot)
        } else {
            other
        };
        Thing::Object(Placement {
            key: key.to_string(),
            x,
            y,
            rot,
            nudge: (0, 0),
            yaw: 0,
            scale: 100,
            var: None,
            from: None,
            until: None,
            plane: level,
        })
    }

    fn require_wall(&self, key: &str) -> Result<(), EditError> {
        let probe = self.wall(key, ((0, 0), 0), ((0, 0), 0), 0);
        if probe.is_wall(&self.defs) {
            Ok(())
        } else {
            Err(EditError::new(format!("{key:?} is not a wall piece")))
        }
    }

    /// Walls along the tile edges from one grid corner to another, straight east, west, north or south.
    pub fn wall_line(
        &mut self,
        key: &str,
        from: (i32, i32),
        to: (i32, i32),
        level: i16,
    ) -> Result<Delta, EditError> {
        self.require_wall(key)?;
        if from.0 != to.0 && from.1 != to.1 {
            return Err(EditError::new("a wall runs straight along the grid"));
        }
        let length = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1));
        if length > MAX_WALL.unsigned_abs() {
            return Err(EditError::new(format!(
                "a wall is at most {MAX_WALL} tiles long"
            )));
        }
        let (x, y) = from;
        // The wall belongs to the tile on the left of the way it is drawn.
        let pieces: Vec<Thing> = if from.1 == to.1 {
            (from.0.min(to.0)..from.0.max(to.0))
                .map(|x| {
                    let (north, south) = (((x, y), 2), ((x, y - 1), 0));
                    if to.0 > from.0 {
                        self.wall(key, north, south, level)
                    } else {
                        self.wall(key, south, north, level)
                    }
                })
                .collect()
        } else {
            (from.1.min(to.1)..from.1.max(to.1))
                .map(|y| {
                    let (west, east) = (((x - 1, y), 3), ((x, y), 1));
                    if to.1 > from.1 {
                        self.wall(key, west, east, level)
                    } else {
                        self.wall(key, east, west, level)
                    }
                })
                .collect()
        };
        self.edit(
            |_, _| "Build wall".into(),
            |d, done| d.add_things(&pieces, done),
        )
    }

    /// Walls all round a rectangle of tiles, facing in.
    pub fn wall_room(&mut self, key: &str, room: Tiles, level: i16) -> Result<Delta, EditError> {
        self.require_wall(key)?;
        if room.width < 1 || room.length < 1 || room.width > MAX_WALL || room.length > MAX_WALL {
            return Err(EditError::new(format!(
                "a room is 1 to {MAX_WALL} tiles a side"
            )));
        }
        let (west, south) = (room.x, room.y);
        let (east, north) = (west + room.width - 1, south + room.length - 1);
        let mut pieces = Vec::new();
        for x in west..=east {
            pieces.push(self.wall(key, ((x, south), 2), ((x, south - 1), 0), level));
            pieces.push(self.wall(key, ((x, north), 0), ((x, north + 1), 2), level));
        }
        for y in south..=north {
            pieces.push(self.wall(key, ((west, y), 1), ((west - 1, y), 3), level));
            pieces.push(self.wall(key, ((east, y), 3), ((east + 1, y), 1), level));
        }
        self.edit(
            |_, _| "Build room".into(),
            |d, done| d.add_things(&pieces, done),
        )
    }

    /// Put the world's one spawn here, taking it from wherever else it was.
    pub fn set_spawn(&mut self, tile: (i32, i32)) -> Result<Delta, EditError> {
        self.require_square(tile, 0)?;
        let home = key_of(tile, 0);
        self.edit(
            |_, _| "Move spawn".into(),
            |d, done| {
                let changes: Vec<Change> = d
                    .squares
                    .iter()
                    .filter_map(|(&at, square)| {
                        let before = square.map.spawn;
                        let after = (at == home).then_some(tile);
                        (before != after).then_some(Change::Spawn { at, before, after })
                    })
                    .collect();
                for change in changes {
                    d.act(change, done);
                }
                Ok(())
            },
        )
    }

    fn new_square(at: Key, surface: char) -> Change {
        let side = usize::try_from(SIZE).unwrap_or(0);
        let row: String = std::iter::repeat_n(surface, side).collect();
        let map = MapSquare {
            square: (at.0, at.1),
            level: at.2,
            spawn: None,
            rows: vec![row; side],
            heights: Vec::new(),
            objects: Vec::new(),
            npcs: Vec::new(),
            items: Vec::new(),
        };
        let square = super::Square {
            map,
            style: FileStyle::default(),
            uids: [Vec::new(), Vec::new(), Vec::new()],
        };
        Change::Create {
            at,
            square: Box::new(square),
        }
    }

    fn require_in_range((sx, sy, level): Key) -> Result<(), EditError> {
        let range = -SQUARE_LIMIT..=SQUARE_LIMIT;
        if range.contains(&sx) && range.contains(&sy) && level >= 0 {
            Ok(())
        } else {
            Err(EditError::new(format!(
                "square {sx}, {sy} at level {level} is out of range"
            )))
        }
    }

    /// An empty square: no ground until it is painted.
    pub fn create_square(&mut self, (sx, sy): (i32, i32), level: i16) -> Result<Delta, EditError> {
        let at = (sx, sy, level);
        Self::require_in_range(at)?;
        if self.squares.contains_key(&at) {
            return Err(EditError::new(format!(
                "square {sx}, {sy} at level {level} is there already"
            )));
        }
        self.edit(
            |_, _| "New square".into(),
            |d, done| {
                let change = Self::new_square(at, '.');
                d.act(change, done);
                Ok(())
            },
        )
    }

    /// Every missing square of a rectangle (in square coordinates), all of one surface.
    pub fn create_region(
        &mut self,
        area: Tiles,
        level: i16,
        surface: char,
    ) -> Result<Delta, EditError> {
        let surface = surface_of(surface)?;
        let count = i64::from(area.width.max(0)) * i64::from(area.length.max(0));
        if count == 0 || count > MAX_REGION {
            return Err(EditError::new(format!(
                "a region is 1 to {MAX_REGION} squares"
            )));
        }
        let mut wanted = Vec::new();
        for sy in area.y..area.y.saturating_add(area.length) {
            for sx in area.x..area.x.saturating_add(area.width) {
                let at = (sx, sy, level);
                Self::require_in_range(at)?;
                if !self.squares.contains_key(&at) {
                    wanted.push(at);
                }
            }
        }
        if wanted.is_empty() {
            return Err(EditError::new("every square there exists already"));
        }
        self.edit(
            |_, _| "New region".into(),
            |d, done| {
                for at in wanted {
                    let change = Self::new_square(at, surface);
                    d.act(change, done);
                }
                Ok(())
            },
        )
    }

    /// Add a zone (`index` `None`), change one, or remove it (`zone` `None`).
    pub fn set_zone(
        &mut self,
        index: Option<usize>,
        zone: Option<Zone>,
    ) -> Result<Delta, EditError> {
        let mut after = self.zones.clone();
        if let Some(zone) = &zone
            && (zone.min[0] > zone.max[0] || zone.min[1] > zone.max[1])
        {
            return Err(EditError::new("a zone's min is past its max"));
        }
        let missing = |i: usize| EditError::new(format!("there is no zone {i}"));
        let label = match (index, zone) {
            (None, Some(zone)) => {
                after.zones.push((String::new(), zone));
                "Add zone"
            }
            (Some(i), Some(zone)) => {
                after.zones.get_mut(i).ok_or_else(|| missing(i))?.1 = zone;
                "Change zone"
            }
            (Some(i), None) => {
                if i >= after.zones.len() {
                    return Err(missing(i));
                }
                after.zones.remove(i);
                "Remove zone"
            }
            (None, None) => return Err(EditError::new("no zone given")),
        };
        self.edit(
            |_, _| label.into(),
            |d, done| {
                let before = Box::new(d.zones.clone());
                if *before != after {
                    d.act(
                        Change::Zones {
                            before,
                            after: Box::new(after),
                        },
                        done,
                    );
                }
                Ok(())
            },
        )
    }

    /// Put `to` where `from` stands: the entries given, or all of them.
    pub fn replace_key(&mut self, from: &str, to: &str, uids: &[u32]) -> Result<Delta, EditError> {
        let kind = |key: &str| key.split_once('.').map(|(kind, _)| kind.to_string());
        if kind(from) != kind(to) {
            return Err(EditError::new(format!(
                "{from} and {to} are not the same kind of thing"
            )));
        }
        let uids: Vec<u32> = if uids.is_empty() {
            let mut all: Vec<u32> = self
                .squares
                .values()
                .flat_map(super::Square::things)
                .filter(|(_, thing)| thing.key() == from)
                .map(|(uid, _)| uid)
                .collect();
            all.sort_unstable();
            all
        } else {
            uids.to_vec()
        };
        let def = self.defs.objects.get(to).cloned();
        self.edit(labelled("Replace"), |d, done| {
            d.transform(&uids, done, |_, thing| {
                let mut out = thing.clone();
                if thing.key() != from {
                    return Ok(Some(out));
                }
                out.set_key(to);
                // Looseness the new piece may not have is taken off.
                if let (Thing::Object(o), Some(def)) = (&mut out, &def)
                    && too_loose(o, def).is_some()
                {
                    (o.nudge, o.yaw, o.scale) = ((0, 0), 0, 100);
                }
                Ok(Some(out))
            })
        })
    }
}
