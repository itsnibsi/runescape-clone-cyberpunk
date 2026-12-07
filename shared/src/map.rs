//! Exported maps (`<content>/maps/*.toml`) and the collision they imply. See `docs/design/maps.md`.

use crate::collision::{CollisionFlags, CollisionMap};
use crate::constants::MAP_SQUARE_TILES;
use crate::content::{ContentError, Defs, ObjectShape};
use crate::coords::TileCoord;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Version of the export format the loader reads.
const FORMAT_VERSION: u32 = 1;
/// Furthest a coordinate may be from the origin, so sums cannot overflow.
const LIMIT: i32 = 1 << 20;

/// Every map, merged into what the server needs.
pub struct WorldMap {
    pub collision: CollisionMap,
    pub spawn: TileCoord,
    pub areas: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapFile {
    version: u32,
    #[serde(rename = "area")]
    _area: String,
    spawn: Option<Tile>,
    ground: Ground,
    #[serde(default, rename = "object")]
    objects: Vec<Placement>,
    #[serde(default, rename = "npc")]
    npcs: Vec<NpcSpawn>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tile {
    x: i32,
    y: i32,
}

/// `x`, `y` is the south-west tile; `rows` run from north to south.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ground {
    x: i32,
    y: i32,
    rows: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    key: String,
    x: i32,
    y: i32,
    /// Quarter turns counter-clockwise.
    rot: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NpcSpawn {
    key: String,
    x: i32,
    y: i32,
}

/// Load every `*.toml` under `content_root/maps`, reporting all problems at once.
pub fn load_maps(content_root: &Path, defs: &Defs) -> Result<WorldMap, Vec<ContentError>> {
    let mut errors = Vec::new();
    let files = read_files(&content_root.join("maps"), &mut errors);
    if files.is_empty() && errors.is_empty() {
        errors.push(error("maps", None, "no maps (export them from the editor)"));
    }

    // All ground first, so one map's void cannot erase another's floor.
    let mut ground: BTreeMap<(i32, i32), (CollisionFlags, usize)> = BTreeMap::new();
    for (index, (label, map)) in files.iter().enumerate() {
        add_ground(label, index, &map.ground, &files, &mut ground, &mut errors);
    }
    let mut collision = collision_of(&ground);

    let mut filled: BTreeSet<(i32, i32)> = BTreeSet::new();
    for (label, map) in &files {
        add_objects(
            label,
            map,
            defs,
            &ground,
            &mut collision,
            &mut filled,
            &mut errors,
        );
    }

    let blocked = |collision: &CollisionMap, x, y| {
        collision
            .get(TileCoord::new(x, y, 0))
            .contains(CollisionFlags::BLOCKED)
    };
    let mut spawn = None;
    for (label, map) in &files {
        if let Some(tile) = map.spawn {
            if spawn.replace(TileCoord::new(tile.x, tile.y, 0)).is_some() {
                errors.push(error(label, None, "more than one player spawn"));
            } else if blocked(&collision, tile.x, tile.y) {
                errors.push(error(label, None, "the player spawn is on a blocked tile"));
            }
        }
        for npc in &map.npcs {
            if !defs.npcs.contains_key(&npc.key) {
                errors.push(error(label, Some(&npc.key), "unknown npc"));
            } else if blocked(&collision, npc.x, npc.y) {
                errors.push(error(label, Some(&npc.key), "stands on a blocked tile"));
            }
        }
    }
    if spawn.is_none() && !files.is_empty() {
        errors.push(error("maps", None, "no player spawn in any map"));
    }

    match spawn {
        Some(spawn) if errors.is_empty() => Ok(WorldMap {
            collision,
            spawn,
            areas: files.len(),
        }),
        _ => Err(errors),
    }
}

fn error(file: &str, key: Option<&str>, message: impl Into<String>) -> ContentError {
    ContentError {
        file: file.to_string(),
        key: key.map(str::to_string),
        message: message.into(),
    }
}

/// Parsed maps with their labels, in file name order.
fn read_files(dir: &Path, errors: &mut Vec<ContentError>) -> Vec<(String, MapFile)> {
    let entries = match fs::read_dir(dir).and_then(|d| d.collect::<Result<Vec<_>, _>>()) {
        Ok(entries) => entries,
        Err(e) => {
            let message = format!("no maps: cannot read directory {}: {e}", dir.display());
            errors.push(error("maps", None, message));
            return Vec::new();
        }
    };
    let mut paths: Vec<_> = entries.into_iter().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let label = format!("maps/{name}");
        let parsed = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read: {e}"))
            .and_then(|text| {
                toml::from_str::<MapFile>(&text).map_err(|e| e.to_string().trim_end().to_string())
            });
        match parsed {
            Ok(map) if map.version != FORMAT_VERSION => {
                let message = format!("unsupported version {}", map.version);
                errors.push(error(&label, None, message));
            }
            Ok(map) => files.push((label, map)),
            Err(message) => errors.push(error(&label, None, message)),
        }
    }
    files
}

fn add_ground(
    label: &str,
    index: usize,
    area: &Ground,
    files: &[(String, MapFile)],
    ground: &mut BTreeMap<(i32, i32), (CollisionFlags, usize)>,
    errors: &mut Vec<ContentError>,
) {
    let width = area.rows.first().map_or(0, |r| r.chars().count());
    if area.rows.iter().any(|r| r.chars().count() != width) {
        return errors.push(error(label, None, "ground rows differ in length"));
    }
    let fits = |start: i32, len: usize| (-LIMIT..=LIMIT).contains(&start) && len <= LIMIT as usize;
    if !fits(area.x, width) || !fits(area.y, area.rows.len()) {
        return errors.push(error(label, None, "ground is out of range"));
    }
    let mut overlapped = None;
    for (dy, row) in area.rows.iter().rev().enumerate() {
        for (dx, surface) in row.chars().enumerate() {
            let flags = match surface {
                '.' => continue,
                'd' | 'g' | 'c' | 'm' => CollisionFlags::EMPTY,
                'w' => CollisionFlags::BLOCKED | CollisionFlags::WATER,
                other => {
                    let message = format!("unknown surface {other:?}");
                    return errors.push(error(label, None, message));
                }
            };
            let tile = (area.x + dx as i32, area.y + dy as i32);
            if let Some((_, other)) = ground.insert(tile, (flags, index)) {
                overlapped = Some(other);
            }
        }
    }
    if let Some(other) = overlapped {
        let message = format!("ground overlaps {}", files[other].0);
        errors.push(error(label, None, message));
    }
}

/// Every map square with any ground starts fully blocked; ground tiles then get their own flags.
fn collision_of(ground: &BTreeMap<(i32, i32), (CollisionFlags, usize)>) -> CollisionMap {
    let mut collision = CollisionMap::new();
    let size = MAP_SQUARE_TILES as i32;
    let squares: BTreeSet<(i32, i32)> = ground
        .keys()
        .map(|&(x, y)| TileCoord::new(x, y, 0).map_square())
        .collect();
    for (sx, sy) in squares {
        for x in sx * size..(sx + 1) * size {
            for y in sy * size..(sy + 1) * size {
                collision.set(TileCoord::new(x, y, 0), CollisionFlags::BLOCKED);
            }
        }
    }
    for (&(x, y), &(flags, _)) in ground {
        collision.set(TileCoord::new(x, y, 0), flags);
    }
    collision
}

fn add_objects(
    label: &str,
    map: &MapFile,
    defs: &Defs,
    ground: &BTreeMap<(i32, i32), (CollisionFlags, usize)>,
    collision: &mut CollisionMap,
    filled: &mut BTreeSet<(i32, i32)>,
    errors: &mut Vec<ContentError>,
) {
    let mut seen = BTreeSet::new();
    for object in &map.objects {
        let mut fail = |message: String| {
            let message = format!("at {}, {}: {message}", object.x, object.y);
            errors.push(error(label, Some(&object.key), message));
        };
        let Some(def) = defs.objects.get(&object.key) else {
            fail("unknown object".into());
            continue;
        };
        if object.rot > 3 {
            fail("rot must be 0 to 3".into());
            continue;
        }
        if !seen.insert((&object.key, object.x, object.y, object.rot)) {
            fail("placed twice".into());
            continue;
        }
        // Offsets east and north of the anchor, turned counter-clockwise about it.
        let tiles: Vec<(i32, i32)> = (0..i32::from(def.width))
            .flat_map(|dx| (0..i32::from(def.length)).map(move |dy| (dx, dy)))
            .map(|(dx, dy)| match object.rot {
                0 => (dx, dy),
                1 => (-dy, dx),
                2 => (-dx, -dy),
                _ => (dy, -dx),
            })
            .map(|(dx, dy)| (object.x.saturating_add(dx), object.y.saturating_add(dy)))
            .collect();
        if tiles.iter().any(|t| !ground.contains_key(t)) {
            fail("is off the ground".into());
            continue;
        }
        let mut flags = CollisionFlags::EMPTY;
        if def.blocks_walk {
            flags = flags
                | match def.shape {
                    ObjectShape::Solid => CollisionFlags::BLOCKED,
                    ObjectShape::Wall => match object.rot {
                        0 => CollisionFlags::WALL_N,
                        1 => CollisionFlags::WALL_W,
                        2 => CollisionFlags::WALL_S,
                        _ => CollisionFlags::WALL_E,
                    },
                };
            let solid = def.shape == ObjectShape::Solid;
            if solid && tiles.iter().any(|t| !filled.insert(*t)) {
                fail("overlaps another solid object".into());
            }
        }
        if def.blocks_projectiles {
            flags = flags | CollisionFlags::BLOCK_PROJECTILE;
        }
        for (x, y) in tiles {
            collision.add(TileCoord::new(x, y, 0), flags);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionFlags as F;
    use crate::content::load_defs;
    use std::fs;
    use tempfile::TempDir;

    const OBJECTS: &str = r#"
[object.heap]
name = "Heap"
examine = "x"
width = 2
length = 3
blocks_projectiles = true

[object.fence]
name = "Fence"
examine = "x"
shape = "wall"

[object.litter]
name = "Litter"
examine = "x"
blocks_walk = false

[npc.mara]
name = "Mara"
examine = "x"
"#;

    /// An 8x8 dirt square with its south-west tile at (10, 20), spawn at (11, 21), plus `extra`.
    fn yard(extra: &str) -> String {
        let rows = ["\"dddddddd\""; 8].join(", ");
        format!(
            "version = 1\narea = \"yard\"\nspawn = {{ x = 11, y = 21 }}\n\
             [ground]\nx = 10\ny = 20\nrows = [{rows}]\n{extra}"
        )
    }

    fn load(maps: &[(&str, &str)]) -> Result<WorldMap, Vec<ContentError>> {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("data")).unwrap();
        fs::create_dir_all(dir.path().join("maps")).unwrap();
        fs::write(dir.path().join("data/o.toml"), OBJECTS).unwrap();
        for (name, text) in maps {
            fs::write(dir.path().join("maps").join(name), text).unwrap();
        }
        load_maps(dir.path(), &load_defs(dir.path()).unwrap())
    }

    fn ok(extra: &str) -> WorldMap {
        match load(&[("yard.toml", &yard(extra))]) {
            Ok(map) => map,
            Err(e) => panic!("{e:?}"),
        }
    }

    fn errors(text: &str) -> String {
        match load(&[("yard.toml", text)]) {
            Ok(_) => panic!("loaded"),
            Err(e) => e
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    fn at(map: &WorldMap, x: i32, y: i32) -> F {
        map.collision.get(TileCoord::new(x, y, 0))
    }

    fn object(key: &str, x: i32, y: i32, rot: u8) -> String {
        format!("[[object]]\nkey = \"object.{key}\"\nx = {x}\ny = {y}\nrot = {rot}\n")
    }

    #[test]
    fn ground_is_open_and_the_rest_of_its_square_is_blocked() {
        let map = ok("");
        assert_eq!(map.spawn, TileCoord::new(11, 21, 0));
        assert_eq!(map.areas, 1);
        assert_eq!(at(&map, 10, 20), F::EMPTY);
        assert_eq!(at(&map, 17, 27), F::EMPTY);
        for (x, y) in [(9, 20), (18, 20), (10, 19), (10, 28), (0, 0), (63, 63)] {
            assert_eq!(at(&map, x, y), F::BLOCKED, "{x},{y}");
        }
    }

    #[test]
    fn rows_run_north_to_south_and_water_blocks() {
        let text = "version = 1\narea = \"a\"\nspawn = { x = 0, y = 0 }\n\
                    [ground]\nx = 0\ny = 0\nrows = [\"w.\", \"dg\"]\n";
        let map = load(&[("a.toml", text)]).ok().unwrap();
        assert_eq!(at(&map, 0, 1), F::BLOCKED | F::WATER);
        assert_eq!(at(&map, 1, 1), F::BLOCKED);
        assert_eq!(at(&map, 0, 0), F::EMPTY);
        assert_eq!(at(&map, 1, 0), F::EMPTY);
    }

    #[test]
    fn solid_footprint_turns_about_its_anchor() {
        // 2 wide (east) by 3 long (north), anchored at (14, 24).
        let expected: [(u8, [(i32, i32); 6]); 4] = [
            (
                0,
                [(14, 24), (15, 24), (14, 25), (15, 25), (14, 26), (15, 26)],
            ),
            (
                1,
                [(14, 24), (14, 25), (13, 24), (13, 25), (12, 24), (12, 25)],
            ),
            (
                2,
                [(14, 24), (13, 24), (14, 23), (13, 23), (14, 22), (13, 22)],
            ),
            (
                3,
                [(14, 24), (14, 23), (15, 24), (15, 23), (16, 24), (16, 23)],
            ),
        ];
        for (rot, tiles) in expected {
            let map = ok(&object("heap", 14, 24, rot));
            for x in 10..18 {
                for y in 20..28 {
                    let want = if tiles.contains(&(x, y)) {
                        F::BLOCKED | F::BLOCK_PROJECTILE
                    } else {
                        F::EMPTY
                    };
                    assert_eq!(at(&map, x, y), want, "rot {rot} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn wall_edge_turns_north_west_south_east() {
        for (rot, flag) in [
            (0, F::WALL_N),
            (1, F::WALL_W),
            (2, F::WALL_S),
            (3, F::WALL_E),
        ] {
            let map = ok(&object("fence", 14, 24, rot));
            assert_eq!(at(&map, 14, 24), flag, "rot {rot}");
        }
    }

    #[test]
    fn two_walls_may_share_a_tile_and_non_blocking_objects_add_nothing() {
        let extra =
            object("fence", 14, 24, 0) + &object("fence", 14, 24, 1) + &object("litter", 15, 24, 0);
        let map = ok(&extra);
        assert_eq!(at(&map, 14, 24), F::WALL_N | F::WALL_W);
        assert_eq!(at(&map, 15, 24), F::EMPTY);
    }

    #[test]
    fn placement_errors_name_the_file_and_the_thing() {
        let cases = [
            (
                object("nothing", 12, 22, 0),
                "object.nothing: at 12, 22: unknown object",
            ),
            (object("heap", 12, 22, 4), "rot must be 0 to 3"),
            (object("heap", 17, 27, 0), "off the ground"),
            (
                object("heap", 12, 22, 0) + &object("heap", 13, 22, 0),
                "overlaps",
            ),
            (
                object("fence", 12, 22, 0) + &object("fence", 12, 22, 0),
                "placed twice",
            ),
            (
                object("heap", 11, 21, 0),
                "player spawn is on a blocked tile",
            ),
            (
                "[[npc]]\nkey = \"npc.nobody\"\nx = 12\ny = 22\n".into(),
                "npc.nobody: unknown npc",
            ),
            (
                "[[npc]]\nkey = \"npc.mara\"\nx = 99\ny = 22\n".into(),
                "npc.mara: stands on a blocked tile",
            ),
        ];
        for (extra, want) in cases {
            let got = errors(&yard(&extra));
            assert!(
                got.contains("maps/yard.toml") && got.contains(want),
                "{want}: {got}"
            );
        }
    }

    #[test]
    fn file_errors_are_reported() {
        let cases = [
            (
                yard("").replace("version = 1", "version = 2"),
                "unsupported version",
            ),
            (yard("colour = 1\n"), "unknown field"),
            ("version = [".to_string(), "maps/yard.toml"),
            (
                yard("").replacen("\"dddddddd\"", "\"ddd\"", 1),
                "rows differ in length",
            ),
            (
                yard("").replacen("\"dddddddd\"", "\"dddddddz\"", 1),
                "unknown surface",
            ),
            (
                yard("").replace("spawn = { x = 11, y = 21 }\n", ""),
                "no player spawn",
            ),
        ];
        for (text, want) in cases {
            let got = errors(&text);
            assert!(got.contains(want), "{want}: {got}");
        }
    }

    #[test]
    fn no_maps_two_spawns_and_overlapping_areas_are_errors() {
        let none = load(&[]).err().unwrap();
        assert!(none[0].to_string().contains("no maps"), "{none:?}");
        let both = load(&[("a.toml", &yard("")), ("b.toml", &yard(""))])
            .err()
            .unwrap();
        let both = both
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(both.contains("more than one player spawn"), "{both}");
        assert!(both.contains("ground overlaps maps/a.toml"), "{both}");
    }

    #[test]
    fn a_wall_must_be_one_by_one() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("data")).unwrap();
        let text = "[object.long]\nname = \"a\"\nexamine = \"b\"\nshape = \"wall\"\nwidth = 2\n";
        fs::write(dir.path().join("data/o.toml"), text).unwrap();
        let got = load_defs(dir.path()).err().unwrap();
        assert!(got[0].to_string().contains("a wall is 1x1"), "{got:?}");
    }
}
