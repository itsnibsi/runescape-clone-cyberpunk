//! World Doctor, first slice: everything a player can be sent to must be reachable on foot from where they start, or
//! from a Line station (the Line is how the far regions are reached).

use crate::diag::{Category, Diagnostic};
use shared::collision::CollisionMap;
use shared::content::Defs;
use shared::coords::{Direction, TileCoord};
use shared::map::WorldMap;
use std::collections::{HashSet, VecDeque};

/// Every tile that can be walked to from any of `seeds`.
fn flood(collision: &CollisionMap, seeds: &[TileCoord]) -> HashSet<TileCoord> {
    let mut seen: HashSet<TileCoord> = seeds.iter().copied().collect();
    let mut queue: VecDeque<TileCoord> = seeds.iter().copied().collect();
    while let Some(at) = queue.pop_front() {
        for dir in Direction::ALL {
            let next = at.offset(dir);
            if !seen.contains(&next) && collision.can_step(at, dir) {
                seen.insert(next);
                queue.push_back(next);
            }
        }
    }
    seen
}

/// Whether `reached` holds a tile on or touching the footprint of `size` tiles anchored at `at`.
fn touches(reached: &HashSet<TileCoord>, at: TileCoord, size: i32) -> bool {
    (-1..=size).any(|dx| {
        (-1..=size).any(|dy| reached.contains(&TileCoord::new(at.x + dx, at.y + dy, at.plane)))
    })
}

/// Where a player on the start's level can walk: the start, and every Line station's platform edge.
fn walkable_from_start(map: &WorldMap, defs: &Defs) -> HashSet<TileCoord> {
    let mut seeds = vec![map.spawn];
    for placed in &map.objects {
        let stop = defs
            .objects
            .get(&placed.key)
            .is_some_and(|o| o.stop.is_some());
        if stop && placed.plane == map.spawn.plane {
            let (x, y) = (placed.x, placed.y);
            seeds.extend(
                Direction::ALL
                    .iter()
                    .map(|d| TileCoord::new(x, y, placed.plane).offset(*d)),
            );
        }
    }
    seeds.retain(|t| {
        !map.collision
            .get(*t)
            .contains(shared::collision::CollisionFlags::BLOCKED)
    });
    flood(&map.collision, &seeds)
}

/// The NPCs, ground items and objects with a menu that nobody can walk up to from the start or a Line station. Only the
/// start's own level is judged: other levels are joined by stairs and ladders this does not follow yet.
pub fn unreachable(map: &WorldMap, defs: &Defs) -> Vec<Diagnostic> {
    let reached = walkable_from_start(map, defs);
    let level = map.spawn.plane;
    let mut out = Vec::new();
    let mut flag = |key: &str, x: i32, y: i32, what: &str| {
        out.push(
            Diagnostic::new(
                Category::World,
                format!(
                    "{what} at ({x}, {y}) cannot be reached on foot from the start or a station"
                ),
            )
            .for_key(key),
        );
    };
    for npc in map.npcs.iter().filter(|n| n.plane == level) {
        let swims = defs.npcs.get(&npc.key).is_some_and(|d| d.in_water);
        if !swims && !reached.contains(&TileCoord::new(npc.x, npc.y, npc.plane)) {
            flag(&npc.key, npc.x, npc.y, "npc");
        }
    }
    for item in map.items.iter().filter(|i| i.plane == level) {
        if !reached.contains(&TileCoord::new(item.x, item.y, item.plane)) {
            flag(&item.key, item.x, item.y, "item");
        }
    }
    for placed in map.objects.iter().filter(|o| o.plane == level) {
        let Some(def) = defs.objects.get(&placed.key) else {
            continue;
        };
        let size = i32::from(def.width.max(def.length));
        let usable = !def.options.is_empty() || def.gather.is_some();
        if usable
            && !touches(
                &reached,
                TileCoord::new(placed.x, placed.y, placed.plane),
                size,
            )
        {
            flag(&placed.key, placed.x, placed.y, "object");
        }
    }
    out
}

/// `root/anchors.toml` (no file means no anchors): a malformed file, and anchors nobody can stand on or walk to: on a
/// blocked tile, or (on the start's level) cut off from the start and the Line stations.
pub fn anchors(root: &std::path::Path, map: &WorldMap, defs: &Defs) -> Vec<Diagnostic> {
    let Ok(text) = std::fs::read_to_string(root.join("anchors.toml")) else {
        return Vec::new();
    };
    match shared::anchors::parse(&text) {
        Ok(list) => anchor_problems(map, defs, &list),
        Err(e) => vec![Diagnostic::new(Category::Syntax, e).in_file("anchors.toml")],
    }
}

fn anchor_problems(
    map: &WorldMap,
    defs: &Defs,
    list: &[shared::anchors::Anchor],
) -> Vec<Diagnostic> {
    let reached = walkable_from_start(map, defs);
    let mut out = Vec::new();
    for anchor in list {
        let at = anchor.tile();
        let problem = if map
            .collision
            .get(at)
            .contains(shared::collision::CollisionFlags::BLOCKED)
        {
            "is on a blocked tile"
        } else if !anchor.isolated && at.plane == map.spawn.plane && !reached.contains(&at) {
            "cannot be reached on foot from the start or a station"
        } else {
            continue;
        };
        out.push(
            Diagnostic::new(
                Category::World,
                format!("anchor at ({}, {}) {problem}", at.x, at.y),
            )
            .in_file("anchors.toml")
            .for_key(&anchor.key),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::collision::CollisionFlags;

    fn open_square() -> CollisionMap {
        let mut map = CollisionMap::new();
        map.load_square(0, 0, 0);
        map
    }

    #[test]
    fn a_walled_off_tile_is_not_reached() {
        let mut map = open_square();
        for x in 9..=11 {
            for y in 9..=11 {
                if (x, y) != (10, 10) {
                    map.add(TileCoord::new(x, y, 0), CollisionFlags::BLOCKED);
                }
            }
        }
        let reached = flood(&map, &[TileCoord::new(2, 2, 0)]);
        assert!(reached.contains(&TileCoord::new(8, 8, 0)));
        assert!(!reached.contains(&TileCoord::new(10, 10, 0)));
    }

    #[test]
    fn an_object_is_reached_from_beside_it() {
        let reached: HashSet<TileCoord> = [TileCoord::new(4, 5, 0)].into();
        assert!(touches(&reached, TileCoord::new(5, 5, 0), 1));
        assert!(!touches(&reached, TileCoord::new(8, 5, 0), 1));
    }

    fn fixture(collision: CollisionMap) -> WorldMap {
        WorldMap {
            collision,
            spawn: TileCoord::new(2, 2, 0),
            squares: 1,
            objects: Vec::new(),
            npcs: Vec::new(),
            items: Vec::new(),
            fingerprint: 0,
        }
    }

    fn anchor(key: &str, x: i32, y: i32, isolated: bool) -> shared::anchors::Anchor {
        shared::anchors::Anchor {
            key: key.to_string(),
            alias: None,
            x,
            y,
            level: 0,
            isolated,
            note: String::new(),
        }
    }

    #[test]
    fn anchors_on_walls_or_cut_off_are_found_unless_isolated() {
        let mut collision = open_square();
        collision.add(TileCoord::new(20, 20, 0), CollisionFlags::BLOCKED);
        for x in 29..=31 {
            for y in 29..=31 {
                if (x, y) != (30, 30) {
                    collision.add(TileCoord::new(x, y, 0), CollisionFlags::BLOCKED);
                }
            }
        }
        let map = fixture(collision);
        let list = [
            anchor("anchor.t.fine", 5, 5, false),
            anchor("anchor.t.wall", 20, 20, false),
            anchor("anchor.t.sealed", 30, 30, false),
            anchor("anchor.t.island", 30, 30, true),
        ];
        let found = anchor_problems(&map, &Defs::default(), &list);
        let keys: Vec<_> = found.iter().filter_map(|d| d.key.as_deref()).collect();
        assert_eq!(keys, ["anchor.t.wall", "anchor.t.sealed"]);
    }
}
