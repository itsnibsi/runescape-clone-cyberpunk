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

/// The NPCs, ground items and objects with a menu that nobody can walk up to from the start or a Line station. Only the
/// start's own level is judged: other levels are joined by stairs and ladders this does not follow yet.
pub fn unreachable(map: &WorldMap, defs: &Defs) -> Vec<Diagnostic> {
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
    let reached = flood(&map.collision, &seeds);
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
}
