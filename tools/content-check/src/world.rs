//! World Doctor, first slice: everything a player can be sent to must be reachable on foot from where they start, or
//! from a Line station (the Line is how the far regions are reached). What is only there at some stage of a character's
//! progress ("appears when") is left out of the way: a door that goes away later closes nothing off for good.

use crate::diag::{Category, Diagnostic};
use shared::collision::CollisionMap;
use shared::content::Defs;
use shared::coords::{Direction, TileCoord};
use shared::map::WorldMap;
use shared::reach::{Footprint, in_reach};
use std::collections::{HashSet, VecDeque};

/// Grow `seen` with every tile that can be walked to from `seeds`.
fn flood_into(collision: &CollisionMap, seen: &mut HashSet<TileCoord>, seeds: &[TileCoord]) {
    let mut queue = VecDeque::new();
    for seed in seeds {
        if seen.insert(*seed) {
            queue.push_back(*seed);
        }
    }
    while let Some(at) = queue.pop_front() {
        for dir in Direction::ALL {
            let next = at.offset(dir);
            if !seen.contains(&next) && collision.can_step(at, dir) {
                seen.insert(next);
                queue.push_back(next);
            }
        }
    }
}

/// Every tile that can be walked to from any of `seeds`.
#[cfg(test)]
fn flood(collision: &CollisionMap, seeds: &[TileCoord]) -> HashSet<TileCoord> {
    let mut seen = HashSet::new();
    flood_into(collision, &mut seen, seeds);
    seen
}

fn standable(map: &WorldMap, at: TileCoord) -> bool {
    !map.stages
        .base()
        .get(at)
        .contains(shared::collision::CollisionFlags::BLOCKED)
}

/// Whether someone standing on a tile of `reached` can act on `target`.
fn approachable(map: &WorldMap, reached: &HashSet<TileCoord>, target: &Footprint) -> bool {
    (-1..=target.width).any(|dx| {
        (-1..=target.length).any(|dy| {
            let at = TileCoord::new(target.x + dx, target.y + dy, target.plane);
            reached.contains(&at) && in_reach(map.stages.base(), at, target, true)
        })
    })
}

/// The ladders, hatches, manholes and stairs (`category = "levels"`): where each is, and where it lands.
fn climbs<'a>(
    map: &'a WorldMap,
    defs: &'a Defs,
) -> impl Iterator<Item = (&'a shared::map::Placement, Footprint, Option<TileCoord>)> {
    map.objects.iter().filter_map(move |placed| {
        let def = defs.objects.get(&placed.key)?;
        if def.category != "levels" {
            return None;
        }
        let footprint = Footprint::of_object(def, placed.x, placed.y, placed.rot, placed.plane);
        let lands = shared::climb::destination(
            &placed.key,
            placed.x,
            placed.y,
            placed.rot,
            placed.plane,
            def.width,
            def.length,
        );
        Some((placed, footprint, lands))
    })
}

/// Where a player can walk: from the start and every Line station's platform edge, and on past any ladder or staircase
/// whose foot they can reach, to the level it leads to.
pub fn reachable(map: &WorldMap, defs: &Defs) -> HashSet<TileCoord> {
    let mut seeds = vec![map.spawn];
    for placed in &map.objects {
        let stop = defs
            .objects
            .get(&placed.key)
            .is_some_and(|o| o.stop.is_some());
        if stop && placed.plane == map.spawn.plane {
            let here = TileCoord::new(placed.x, placed.y, placed.plane);
            seeds.extend(Direction::ALL.iter().map(|d| here.offset(*d)));
        }
    }
    seeds.retain(|t| standable(map, *t));
    let mut reached = HashSet::new();
    flood_into(map.stages.base(), &mut reached, &seeds);
    let all: Vec<_> = climbs(map, defs).collect();
    let mut taken = vec![false; all.len()];
    loop {
        let mut arrivals = Vec::new();
        for (i, (_, footprint, lands)) in all.iter().enumerate() {
            if let Some(to) = lands
                && !taken[i]
                && standable(map, *to)
                && approachable(map, &reached, footprint)
            {
                taken[i] = true;
                arrivals.push(*to);
            }
        }
        if arrivals.is_empty() {
            return reached;
        }
        flood_into(map.stages.base(), &mut reached, &arrivals);
    }
}

/// The NPCs, ground items and objects with a menu that nobody can walk up to, on any level, starting from the start or
/// a Line station and following ladders and stairs. Walls count: a tile beside a counter, behind its window, is not in
/// reach of it.
pub fn unreachable(map: &WorldMap, defs: &Defs) -> Vec<Diagnostic> {
    let reached = reachable(map, defs);
    let mut out = Vec::new();
    let mut flag = |key: &str, x: i32, y: i32, level: i16, what: &str| {
        out.push(
            Diagnostic::new(
                Category::World,
                format!(
                    "{what} at ({x}, {y}, level {level}) cannot be reached on foot from the start or a station"
                ),
            )
            .for_key(key)
            .at_tile(x, y, level),
        );
    };
    for npc in &map.npcs {
        let Some(def) = defs.npcs.get(&npc.key) else {
            continue;
        };
        let size = i32::from(def.size);
        let footprint = Footprint {
            x: npc.x,
            y: npc.y,
            width: size,
            length: size,
            plane: npc.plane,
        };
        if !def.in_water && !approachable(map, &reached, &footprint) {
            flag(&npc.key, npc.x, npc.y, npc.plane, "npc");
        }
    }
    for item in &map.items {
        if !reached.contains(&TileCoord::new(item.x, item.y, item.plane)) {
            flag(&item.key, item.x, item.y, item.plane, "item");
        }
    }
    for placed in &map.objects {
        let Some(def) = defs.objects.get(&placed.key) else {
            continue;
        };
        let usable = !def.options.is_empty() || def.data.contains_key("gather");
        let footprint = Footprint::of_object(def, placed.x, placed.y, placed.rot, placed.plane);
        if usable && !approachable(map, &reached, &footprint) {
            flag(&placed.key, placed.x, placed.y, placed.plane, "object");
        }
    }
    out
}

/// `root/instances.toml`: places a group has to itself. The door must be reachable and the place closed all round, or people
/// would walk out of a copy into nothing. Its creatures are reached from its entry. Nothing in it may run dry: objects are the
/// same ones in every copy.
pub fn instances(root: &std::path::Path, map: &WorldMap, defs: &Defs) -> Vec<Diagnostic> {
    match shared::instances::load(root) {
        Ok(list) => instance_problems(map, defs, &list),
        Err(e) => {
            vec![Diagnostic::new(Category::Syntax, e).in_file(shared::instances::INSTANCES_FILE)]
        }
    }
}

fn instance_problems(
    map: &WorldMap,
    defs: &Defs,
    list: &[shared::instances::Instance],
) -> Vec<Diagnostic> {
    let reached = reachable(map, defs);
    let mut out = unreachable(map, defs);
    let mut found = Vec::new();
    for place in list {
        let mut flag = |at: TileCoord, problem: String| {
            found.push(
                Diagnostic::new(Category::World, problem)
                    .in_file(shared::instances::INSTANCES_FILE)
                    .for_key(&place.key)
                    .at_tile(at.x, at.y, at.plane),
            );
        };
        let (entry, door) = (place.inside(), place.outside());
        if !reached.contains(&door) {
            flag(door, "its door cannot be reached on foot".into());
        }
        if !standable(map, entry) {
            flag(entry, "its entry is on a blocked tile".into());
            continue;
        }
        let mut inside = HashSet::new();
        flood_into(map.stages.base(), &mut inside, &[entry]);
        if let Some(at) = inside.iter().find(|at| !place.contains(**at)) {
            flag(*at, "it is not closed: one can walk out of it here".into());
        }
        let within = |x, y, plane| place.contains(TileCoord::new(x, y, plane));
        let dry = |key: &str| {
            let def = defs.objects.get(key);
            def.is_some_and(|d| d.data.contains_key("gather"))
        };
        for object in &map.objects {
            if within(object.x, object.y, object.plane) && dry(&object.key) {
                let at = TileCoord::new(object.x, object.y, object.plane);
                flag(at, format!("{} would run dry in every copy", object.key));
            }
        }
        // What stands in it is walked to from its entry.
        let met = |d: &Diagnostic| {
            d.tile.is_some_and(|(x, y, plane)| {
                within(x, y, plane) && inside.contains(&TileCoord::new(x, y, plane))
            })
        };
        out.retain(|d| !met(d));
    }
    out.extend(found);
    out
}

/// Ways between levels that lead nowhere: no rule for where they land, or a landing that is walled up or off the map
/// (the game says "The way is blocked").
pub fn broken_climbs(map: &WorldMap, defs: &Defs) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (placed, _, lands) in climbs(map, defs) {
        let problem = match lands {
            None => "has no known landing: add its rule to shared::climb and the climbing script"
                .to_string(),
            Some(to) if !standable(map, to) => format!(
                "lands on a blocked tile ({}, {}, level {})",
                to.x, to.y, to.plane
            ),
            Some(_) => continue,
        };
        out.push(
            Diagnostic::new(
                Category::Climb,
                format!(
                    "at ({}, {}, level {}) {problem}",
                    placed.x, placed.y, placed.plane
                ),
            )
            .for_key(&placed.key)
            .at_tile(placed.x, placed.y, placed.plane),
        );
    }
    out
}

/// What the doctor looked at, for its summary line.
pub fn summary(map: &WorldMap, defs: &Defs) -> String {
    let reached = reachable(map, defs);
    let mut levels: Vec<i16> = reached.iter().map(|t| t.plane).collect();
    levels.sort_unstable();
    levels.dedup();
    format!(
        "world doctor: {} tiles walkable from the start on levels {levels:?}; looked at {} npcs, {} items, {} objects, {} ways between levels, {} anchors",
        reached.len(),
        map.npcs.len(),
        map.items.len(),
        map.objects.len(),
        climbs(map, defs).count(),
        shared::anchors::all().len(),
    )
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
    let reached = reachable(map, defs);
    let mut out = Vec::new();
    for anchor in list {
        let at = anchor.tile();
        let problem = if map
            .collision
            .get(at)
            .contains(shared::collision::CollisionFlags::BLOCKED)
        {
            "is on a blocked tile"
        } else if !anchor.isolated && !reached.contains(&at) {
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
            .for_key(&anchor.key)
            .at_tile(at.x, at.y, at.plane),
        );
    }
    out
}

/// Every map square belongs to exactly one region, and neighbouring regions actually meet.
pub fn regions(root: &std::path::Path, map: &WorldMap) -> Vec<Diagnostic> {
    let regions = match shared::regions::load(root) {
        Ok(r) => r,
        Err(e) => return vec![Diagnostic::new(Category::Reference, e)],
    };
    if regions.regions().is_empty() {
        return Vec::new();
    }
    let mut squares: Vec<(i32, i32)> = match shared::map::read_squares(root) {
        Ok(maps) => maps.into_iter().map(|m| m.square).collect(),
        Err(errors) => return crate::diag::from_errors(errors),
    };
    squares.sort();
    squares.dedup();

    let mut out: Vec<Diagnostic> = regions
        .coverage_problems(&squares)
        .into_iter()
        .map(|m| Diagnostic::new(Category::Reference, m).in_file(shared::regions::REGIONS_FILE))
        .collect();

    if regions.regions().len() > 1 {
        let mut has_border = std::collections::BTreeSet::<&str>::new();
        for &(sx, sy) in &squares {
            let Some(here) = regions.region_of(sx, sy) else {
                continue;
            };
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(other) = regions.region_of(sx + dx, sy + dy)
                    && other != here
                {
                    has_border.insert(here);
                    has_border.insert(other);
                }
            }
        }
        for r in regions.regions() {
            if !has_border.contains(r.id.as_str()) {
                out.push(
                    Diagnostic::new(
                        Category::Reference,
                        format!("region {:?} has no border with any other region", r.id),
                    )
                    .in_file(shared::regions::REGIONS_FILE),
                );
            }
        }
    }
    let _ = map; // regions are about square ownership, not walkability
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

    fn fixture(collision: CollisionMap) -> WorldMap {
        WorldMap {
            stages: shared::stages::Stages::new(collision.clone()),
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

    fn def(toml: &str) -> shared::content::ObjectDef {
        toml::from_str(toml).unwrap()
    }

    fn defs() -> Defs {
        let mut defs = Defs::default();
        let usable = "model = \"m.tscn\"\nname = \"Thing\"\nexamine = \"x\"\noptions = [\"Use\"]";
        defs.objects.insert("object.window".into(), def(usable));
        let ladder = "model = \"m.tscn\"\ncategory = \"levels\"\nname = \"Ladder\"\nexamine = \"x\"\noptions = [\"Climb-up\"]";
        defs.objects.insert("object.ladder_up".into(), def(ladder));
        defs
    }

    fn placed(key: &str, x: i32, y: i32, plane: i16) -> shared::map::Placement {
        shared::map::Placement {
            nudge: (0, 0),
            yaw: 0,
            scale: 100,
            var: None,
            from: None,
            until: None,
            key: key.to_string(),
            x,
            y,
            rot: 0,
            plane,
        }
    }

    fn keys(found: &[Diagnostic]) -> Vec<&str> {
        found.iter().filter_map(|d| d.key.as_deref()).collect()
    }

    #[test]
    fn a_counter_with_a_wall_between_it_and_every_neighbour_is_not_reached() {
        let mut collision = open_square();
        let at = TileCoord::new(10, 10, 0);
        collision.add(at, CollisionFlags::BLOCKED);
        collision.add(TileCoord::new(10, 9, 0), CollisionFlags::WALL_N);
        collision.add(TileCoord::new(10, 11, 0), CollisionFlags::WALL_S);
        collision.add(TileCoord::new(9, 10, 0), CollisionFlags::WALL_E);
        collision.add(TileCoord::new(11, 10, 0), CollisionFlags::WALL_W);
        let mut map = fixture(collision);
        map.objects.push(placed("object.window", 10, 10, 0));
        let found = unreachable(&map, &defs());
        assert_eq!(keys(&found), ["object.window"]);
        assert_eq!(found[0].tile, Some((10, 10, 0)));
        assert_eq!(found[0].json()["tile"], serde_json::json!([10, 10, 0]));
        // With one side open it is fine.
        map.collision
            .remove(TileCoord::new(10, 9, 0), CollisionFlags::WALL_N);
        map.stages = shared::stages::Stages::new(map.collision.clone());
        assert!(unreachable(&map, &defs()).is_empty());
    }

    #[test]
    fn a_door_that_goes_away_later_closes_nothing_off_but_a_wall_does() {
        // A thing walled in, but for one tile that is only blocked at some stage of a character's progress.
        let (mut collision, door) = (open_square(), TileCoord::new(10, 8, 0));
        for (x, y) in (8..=12).flat_map(|x| (8..=12).map(move |y| (x, y))) {
            let at = TileCoord::new(x, y, 0);
            if (x == 8 || x == 12 || y == 8 || y == 12) && at != door {
                collision.add(at, CollisionFlags::BLOCKED);
            }
        }
        let mut map = fixture(collision.clone());
        map.collision.add(door, CollisionFlags::BLOCKED);
        map.objects.push(placed("object.window", 10, 10, 0));
        assert!(unreachable(&map, &defs()).is_empty());
        collision.add(door, CollisionFlags::BLOCKED);
        map.stages = shared::stages::Stages::new(collision);
        assert_eq!(keys(&unreachable(&map, &defs())), ["object.window"]);
    }

    #[test]
    fn a_floor_up_a_ladder_is_reached_through_the_ladder() {
        let mut collision = open_square();
        collision.load_square(0, 0, 1);
        let mut map = fixture(collision);
        map.objects.push(placed("object.window", 12, 9, 1));
        // No way up yet.
        assert_eq!(keys(&unreachable(&map, &defs())), ["object.window"]);
        map.objects.push(placed("object.ladder_up", 10, 10, 0));
        assert!(unreachable(&map, &defs()).is_empty());
        assert!(broken_climbs(&map, &defs()).is_empty());
    }

    #[test]
    fn a_ladder_landing_on_a_wall_is_broken_and_leads_nowhere() {
        let mut collision = open_square();
        collision.load_square(0, 0, 1);
        collision.add(TileCoord::new(10, 9, 1), CollisionFlags::BLOCKED);
        let mut map = fixture(collision);
        map.objects.push(placed("object.window", 12, 9, 1));
        map.objects.push(placed("object.ladder_up", 10, 10, 0));
        assert_eq!(keys(&broken_climbs(&map, &defs())), ["object.ladder_up"]);
        assert_eq!(keys(&unreachable(&map, &defs())), ["object.window"]);
    }

    #[test]
    fn an_anchor_upstairs_counts_once_the_ladder_is_reachable() {
        let mut collision = open_square();
        collision.load_square(0, 0, 1);
        let mut map = fixture(collision);
        let mut up = anchor("anchor.t.up", 12, 9, false);
        up.level = 1;
        assert_eq!(
            keys(&anchor_problems(&map, &defs(), &[up.clone()])),
            ["anchor.t.up"]
        );
        map.objects.push(placed("object.ladder_up", 10, 10, 0));
        assert!(anchor_problems(&map, &defs(), &[up]).is_empty());
    }

    #[test]
    fn an_instance_is_closed_and_its_creatures_are_met_from_its_entry() {
        let mut collision = open_square();
        for (x, y) in (20..=30).flat_map(|x| (20..=30).map(move |y| (x, y))) {
            if x == 20 || x == 30 || y == 20 || y == 30 {
                collision.add(TileCoord::new(x, y, 0), CollisionFlags::BLOCKED);
            }
        }
        let mut map = fixture(collision.clone());
        map.objects.push(placed("object.window", 25, 25, 0));
        let text = "[[instance]]\nkey = \"instance.t\"\nmin = [21, 21]\nmax = [29, 29]\nentry = [22, 22]\ndoor = [22, 18, 0]\nmost = 5\n";
        let list = shared::instances::parse(text).unwrap();
        assert_eq!(
            keys(&instance_problems(&map, &defs(), &[])),
            ["object.window"]
        );
        assert!(instance_problems(&map, &defs(), &list).is_empty());
        collision.remove(TileCoord::new(20, 25, 0), CollisionFlags::BLOCKED);
        map.stages = shared::stages::Stages::new(collision);
        let found = instance_problems(&map, &defs(), &list);
        assert_eq!(keys(&found), ["instance.t"]);
    }
}
