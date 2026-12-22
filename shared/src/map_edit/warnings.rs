//! What the server would accept and a player would not: ladders that lead nowhere, people nobody can walk up to, a
//! walled-in start.

use super::{Document, Key, Square};
use crate::climb::destination;
use crate::collision::{CollisionFlags, CollisionMap, FlagWindow};
use crate::content::{ObjectDef, ObjectShape};
use crate::coords::{Direction, TileCoord};
use crate::map::{EntryKind, Finding, Placement, footprint_of, object_flags};
use crate::pathfinding::find_path;
use crate::reach::{Footprint, across_counter, in_reach};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How far CI's smoke walks from the spawn, east and north.
const SMOKE_WALK: i32 = 3;

/// The ways between levels and what answers each: the other end's key, and the level it is on relative to this one.
fn partners(key: &str) -> Option<(&'static [&'static str], i16)> {
    Some(match key {
        "object.ladder_up" => (&["object.ladder_down", "object.manhole"], 1),
        "object.ladder_down" | "object.manhole" => (&["object.ladder_up"], -1),
        "object.stairs_up" => (&["object.stairs_down"], 1),
        "object.stairs_down" => (&["object.stairs_up"], -1),
        _ => return None,
    })
}

/// The tiles walked to so far on each level: a flat grid over what is looked at, which a flood fills far faster than a
/// set of coordinates.
struct Reached {
    levels: Vec<Grid>,
}

struct Grid {
    window: FlagWindow,
    origin: TileCoord,
    side: i32,
    seen: Vec<bool>,
}

impl Grid {
    fn index(&self, at: TileCoord) -> Option<usize> {
        let (dx, dy) = (at.x - self.origin.x, at.y - self.origin.y);
        let inside = at.plane == self.origin.plane
            && (0..self.side).contains(&dx)
            && (0..self.side).contains(&dy);
        usize::try_from(dy * self.side + dx).ok().filter(|_| inside)
    }
}

impl Reached {
    /// Nothing reached yet, over the squares of `keys`.
    fn over(collision: &CollisionMap, keys: impl Iterator<Item = Key>) -> Reached {
        let mut bounds: BTreeMap<i16, (i32, i32, i32, i32)> = BTreeMap::new();
        for (sx, sy, level) in keys {
            let b = bounds.entry(level).or_insert((sx, sy, sx, sy));
            *b = (b.0.min(sx), b.1.min(sy), b.2.max(sx), b.3.max(sy));
        }
        let levels = bounds
            .into_iter()
            .map(|(level, (west, south, east, north))| {
                let origin = TileCoord::new(west * super::SIZE, south * super::SIZE, level);
                let side = (east - west).max(north - south).saturating_add(1) * super::SIZE;
                let tiles = usize::try_from(side).map_or(0, |s| s * s);
                Grid {
                    window: collision.window(origin, side),
                    origin,
                    side,
                    seen: vec![false; tiles],
                }
            })
            .collect();
        Reached { levels }
    }

    fn contains(&self, at: TileCoord) -> bool {
        self.levels
            .iter()
            .any(|g| g.index(at).is_some_and(|i| g.seen[i]))
    }

    /// Grow with every tile that can be walked to from `seeds`.
    fn flood(&mut self, seeds: &[TileCoord]) {
        for grid in &mut self.levels {
            let mut queue: VecDeque<TileCoord> = VecDeque::new();
            for &seed in seeds {
                if let Some(i) = grid.index(seed)
                    && !std::mem::replace(&mut grid.seen[i], true)
                {
                    queue.push_back(seed);
                }
            }
            while let Some(at) = queue.pop_front() {
                for dir in Direction::ALL {
                    let next = at.offset(dir);
                    if let Some(i) = grid.index(next)
                        && !grid.seen[i]
                        && grid.window.can_step(at, dir)
                    {
                        grid.seen[i] = true;
                        queue.push_back(next);
                    }
                }
            }
        }
    }

    /// Whether someone standing on a reached tile can act on `target`.
    fn approachable(&self, collision: &CollisionMap, target: &Footprint) -> bool {
        (-1..=target.width).any(|dx| {
            (-1..=target.length).any(|dy| {
                let at = TileCoord::new(target.x + dx, target.y + dy, target.plane);
                self.contains(at) && in_reach(collision, at, target, true)
            })
        })
    }
}

fn about(
    (key, label): (Key, &str),
    code: &'static str,
    entry: (EntryKind, usize),
    what: &str,
    (x, y): (i32, i32),
    message: impl Into<String>,
) -> Finding {
    Finding {
        code,
        file: label.to_string(),
        key: Some(what.to_string()),
        message: format!("at {x}, {y}: {}", message.into()),
        square: Some(key),
        tile: Some((x, y)),
        entry: Some(entry),
    }
}

fn blocked(collision: &CollisionMap, at: TileCoord) -> bool {
    collision.get(at).contains(CollisionFlags::BLOCKED)
}

/// Where a ladder or staircase puts you.
fn arrival(object: &Placement, def: &ObjectDef) -> Option<TileCoord> {
    destination(
        &object.key,
        object.x,
        object.y,
        object.rot,
        object.plane,
        def.width,
        def.length,
    )
}

impl Document {
    /// Whether the other end of a way between levels is there.
    fn has_partner(&self, object: &Placement) -> bool {
        let Some((keys, step)) = partners(&object.key) else {
            return true;
        };
        let level = object.plane.saturating_add(step);
        let at = super::key_of((object.x, object.y), level);
        self.squares.get(&at).is_some_and(|square| {
            square.map.objects.iter().any(|o| {
                keys.contains(&o.key.as_str())
                    && (o.x, o.y, o.rot) == (object.x, object.y, object.rot)
            })
        })
    }

    /// The tiles of the looked-at squares that can be walked to from the spawn, a station, a way between levels, or
    /// from beyond what is looked at.
    fn walkable(
        &self,
        picked: &[(Key, String, &Square)],
        collision: &CollisionMap,
        spawn: Option<TileCoord>,
    ) -> Reached {
        let looked: BTreeSet<Key> = picked.iter().map(|(key, _, _)| *key).collect();
        let beyond = |x: i32, y: i32, level: i16| {
            let key = super::key_of((x, y), level);
            !looked.contains(&key) && self.squares.contains_key(&key)
        };
        let mut seeds: Vec<TileCoord> = spawn.into_iter().collect();
        for &((sx, sy, level), _, square) in picked {
            let (west, south) = (sx * super::SIZE, sy * super::SIZE);
            let last = super::SIZE - 1;
            for along in 0..super::SIZE {
                for (x, y, out_x, out_y) in [
                    (west, south + along, west - 1, south + along),
                    (west + last, south + along, west + last + 1, south + along),
                    (west + along, south, west + along, south - 1),
                    (west + along, south + last, west + along, south + last + 1),
                ] {
                    if beyond(out_x, out_y, level) {
                        seeds.push(TileCoord::new(x, y, level));
                    }
                }
            }
            for object in &square.map.objects {
                let station = self
                    .defs
                    .objects
                    .get(&object.key)
                    .is_some_and(|d| d.stop.is_some());
                if station {
                    let here = TileCoord::new(object.x, object.y, level);
                    seeds.extend(Direction::ALL.iter().map(|&d| here.offset(d)));
                }
            }
        }
        seeds.retain(|&t| !blocked(collision, t));
        let mut reached = Reached::over(collision, looked.iter().copied());
        reached.flood(&seeds);
        // Climb every way up or down whose foot has been reached, until no more are.
        let climbs: Vec<(Footprint, TileCoord)> = picked
            .iter()
            .flat_map(|(_, _, square)| &square.map.objects)
            .filter_map(|o| {
                let def = self.defs.objects.get(&o.key)?;
                let foot = Footprint::of_object(def, o.x, o.y, o.rot, o.plane);
                Some((foot, arrival(o, def)?))
            })
            .collect();
        loop {
            let arrivals: Vec<TileCoord> = climbs
                .iter()
                .filter(|(foot, to)| {
                    !reached.contains(*to)
                        && !blocked(collision, *to)
                        && reached.approachable(collision, foot)
                })
                .map(|(_, to)| *to)
                .collect();
            if arrivals.is_empty() {
                return reached;
            }
            reached.flood(&arrivals);
        }
    }

    /// The warnings about the squares at `targets`, with `picked` and `collision` covering them and their neighbours.
    pub(super) fn warnings(
        &self,
        picked: &[(Key, String, &Square)],
        targets: &BTreeSet<(i32, i32)>,
        mut collision: CollisionMap,
        spawn: Option<Key>,
    ) -> BTreeMap<(i32, i32), Vec<Finding>> {
        let spawn = spawn.and_then(|key| {
            let (x, y) = self.squares.get(&key)?.map.spawn?;
            Some((key, TileCoord::new(x, y, key.2)))
        });
        // What the story takes away does not wall anyone in.
        for (_, _, square) in picked {
            for object in &square.map.objects {
                let Some(def) = self.defs.objects.get(&object.key) else {
                    continue;
                };
                if def.cleared_by.is_some() {
                    for (x, y, level) in footprint_of(object, def, square.map.level) {
                        collision.remove(TileCoord::new(x, y, level), object_flags(object, def));
                    }
                }
            }
        }
        let reached = self.walkable(picked, &collision, spawn.map(|s| s.1));
        let counters: BTreeSet<(i32, i32)> = picked
            .iter()
            .flat_map(|(_, _, square)| &square.map.objects)
            .filter(|o| self.defs.objects.get(&o.key).is_some_and(|d| d.reach_over))
            .map(|o| (o.x, o.y))
            .collect();
        let near_enough = |target: &Footprint| {
            reached.approachable(&collision, target)
                || (-2..=target.width + 1).any(|dx| {
                    (-2..=target.length + 1).any(|dy| {
                        let at = TileCoord::new(target.x + dx, target.y + dy, target.plane);
                        reached.contains(at) && across_counter(&collision, &counters, at, target)
                    })
                })
        };

        let mut found: BTreeMap<(i32, i32), Vec<Finding>> = BTreeMap::new();
        for &(key, ref label, square) in picked {
            if !targets.contains(&(key.0, key.1)) {
                continue;
            }
            let out = found.entry((key.0, key.1)).or_default();
            let at = (key, label.as_str());
            for (index, object) in square.map.objects.iter().enumerate() {
                let Some(def) = self.defs.objects.get(&object.key) else {
                    continue;
                };
                let entry = (EntryKind::Object, index);
                let tile = (object.x, object.y);
                if !self.has_partner(object) {
                    let message = "there is no other end on the next level";
                    out.push(about(at, "no_partner", entry, &object.key, tile, message));
                }
                if let Some(to) = arrival(object, def)
                    && blocked(&collision, to)
                {
                    let message = format!("comes out on a blocked tile, {}, {}", to.x, to.y);
                    out.push(about(
                        at,
                        "blocked_arrival",
                        entry,
                        &object.key,
                        tile,
                        message,
                    ));
                }
                let usable = !def.options.is_empty() || def.data.contains_key("gather");
                let foot =
                    Footprint::of_object(def, object.x, object.y, object.rot, square.map.level);
                // A wall piece with a menu is used from the tiles on either side of it.
                let standing = def.shape == ObjectShape::Wall || !def.blocks_walk;
                let on = standing
                    && reached.contains(TileCoord::new(object.x, object.y, square.map.level));
                if usable && !on && !near_enough(&foot) {
                    let message = "nobody can walk up to it";
                    out.push(about(at, "unreachable", entry, &object.key, tile, message));
                }
            }
            for (index, npc) in square.map.npcs.iter().enumerate() {
                let Some(def) = self.defs.npcs.get(&npc.key) else {
                    continue;
                };
                let size = i32::from(def.size);
                let foot = Footprint {
                    x: npc.x,
                    y: npc.y,
                    width: size,
                    length: size,
                    plane: square.map.level,
                };
                if !def.in_water && !near_enough(&foot) {
                    let entry = (EntryKind::Npc, index);
                    let message = "nobody can walk up to them";
                    out.push(about(
                        at,
                        "unreachable",
                        entry,
                        &npc.key,
                        (npc.x, npc.y),
                        message,
                    ));
                }
            }
            if let Some((home, from)) = spawn
                && home == key
                && !blocked(&collision, from)
            {
                let east = TileCoord::new(from.x + SMOKE_WALK, from.y, from.plane);
                let north = TileCoord::new(from.x, from.y + SMOKE_WALK, from.plane);
                if [east, north]
                    .into_iter()
                    .any(|to| !find_path(&collision, from, to).reached)
                {
                    out.push(Finding {
                        code: "smoke_walk",
                        file: label.clone(),
                        key: None,
                        message: format!(
                            "the way {SMOKE_WALK} tiles east and north of the spawn, which CI walks, is blocked"
                        ),
                        square: Some(key),
                        tile: Some((from.x, from.y)),
                        entry: None,
                    });
                }
            }
        }
        found
    }
}
