//! Finding things in the shipped maps by content key, so tests and scenarios say "beside Mara" and keep working when a
//! town is rebuilt around her.

use shared::coords::{Direction, TileCoord};
use shared::map::WorldMap;
use std::collections::{HashSet, VecDeque};

/// How far from the player spawn, in tiles each way, a place to stand is searched for.
const SEARCH: i32 = 640;

fn distance(a: TileCoord, x: i32, y: i32) -> i32 {
    (a.x - x).abs() + (a.y - y).abs()
}

/// Where the NPC or object with this key stands. Of several, the one nearest the player spawn.
pub fn tile_of(map: &WorldMap, key: &str) -> Result<TileCoord, String> {
    let npcs = map.npcs.iter().filter(|n| n.key == key);
    let objects = map.objects.iter().filter(|o| o.key == key);
    npcs.map(|n| (n.x, n.y, n.plane))
        .chain(objects.map(|o| (o.x, o.y, o.plane)))
        .min_by_key(|&(x, y, plane)| (plane != map.spawn.plane, distance(map.spawn, x, y), x, y))
        .map(|(x, y, plane)| TileCoord::new(x, y, plane))
        .ok_or_else(|| format!("nothing called `{key}` stands in the maps"))
}

/// The tile nearest the NPC or object with this key that can be walked to from the player spawn, other than its own.
/// Only searches the spawn's level.
pub fn beside(map: &WorldMap, key: &str) -> Result<TileCoord, String> {
    let target = tile_of(map, key)?;
    if target.plane != map.spawn.plane {
        return Err(format!("`{key}` is not on the level players start on"));
    }
    let mut seen = HashSet::from([map.spawn]);
    let mut queue = VecDeque::from([map.spawn]);
    let mut best: Option<(i32, i32, i32)> = None;
    while let Some(at) = queue.pop_front() {
        let away = distance(at, target.x, target.y);
        let found = (away, at.x, at.y);
        if away > 0 && best.is_none_or(|b| found < b) {
            best = Some(found);
            if away == 1 {
                break;
            }
        }
        for dir in Direction::ALL {
            let (dx, dy) = dir.delta();
            let next = TileCoord::new(at.x + dx, at.y + dy, at.plane);
            let near =
                (next.x - map.spawn.x).abs() <= SEARCH && (next.y - map.spawn.y).abs() <= SEARCH;
            if near && map.collision.can_step(at, dir) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    best.map(|(_, x, y)| TileCoord::new(x, y, target.plane))
        .ok_or_else(|| format!("nowhere to stand near `{key}`"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::content::Content;

    fn shipped() -> WorldMap {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        shared::map::load_maps(&root, &content.defs).ok().unwrap()
    }

    #[test]
    fn a_person_and_an_object_have_a_tile_to_stand_on_close_by() {
        let map = shipped();
        for key in [
            "npc.dockhand_mara",
            "object.workbench",
            "object.teller_window",
        ] {
            let at = beside(&map, key).unwrap();
            let it = tile_of(&map, key).unwrap();
            assert!(
                (1..=3).contains(&distance(at, it.x, it.y)),
                "{key}: {at:?} for {it:?}"
            );
        }
    }

    #[test]
    fn a_key_that_is_not_placed_says_so() {
        let error = beside(&shipped(), "npc.nobody_at_all").unwrap_err();
        assert!(error.contains("npc.nobody_at_all"), "{error}");
    }
}
