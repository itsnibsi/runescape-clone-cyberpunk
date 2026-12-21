//! Everything placed in a district stands sensibly against the shipped collision: every person and every thing with a
//! menu can be walked to from where you arrive, every prop and signal post is solid (nobody walks through a bench), and
//! no two stand in each other. Reads each `client/models/*/district.json` (format: `docs/design/maps.md`) and the maps.
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "test code: a panic is the failure report; metres to tiles"
)]

use serde_json::Value;
use shared::collision::CollisionFlags;
use shared::content::Content;
use shared::coords::{Direction, TileCoord};
use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;

/// Props closer than this, in metres, are standing in each other.
const TOO_CLOSE: f64 = 0.6;

struct District {
    name: String,
    json: Value,
}

fn districts(models: &std::path::Path) -> Vec<District> {
    let mut found = Vec::new();
    for dir in std::fs::read_dir(models).unwrap().flatten() {
        let file = dir.path().join("district.json");
        if file.is_file() {
            found.push(District {
                name: dir.file_name().to_string_lossy().into_owned(),
                json: serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap(),
            });
        }
    }
    found
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

/// The tile under a point of a district, given in its own metres (x east, z towards the south of its origin).
fn tile_of(district: &Value, x: f64, z: f64) -> TileCoord {
    let origin = district["origin"].as_array().unwrap();
    TileCoord::new(
        (num(&origin[0]) + x).floor() as i32,
        (num(&origin[1]) - z).floor() as i32,
        0,
    )
}

/// What stands in a district: its props and signal posts, as `(what, x, z)` in its metres.
fn props(district: &Value) -> Vec<(String, f64, f64)> {
    let mut found = Vec::new();
    for item in district["items"].as_array().unwrap() {
        // The kit's nodes are buildings and ground; props are single models with no node of a kit and no height.
        // Wall-hung and overhead pieces say `hang` and block nothing.
        if item.get("node").is_none()
            && item.get("hang").is_none()
            && item.get("up").is_none_or(|up| num(up) == 0.0)
        {
            let at = item["at"].as_array().unwrap();
            found.push((
                item["model"].as_str().unwrap().to_owned(),
                num(&at[0]),
                num(&at[1]),
            ));
        }
    }
    for post in district["life"]["posts"].as_array().into_iter().flatten() {
        found.push(("signal post".to_owned(), num(&post[0]), num(&post[2])));
    }
    found
}

#[test]
fn every_district_is_placed_sensibly() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let models = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../client/models");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).unwrap();
    let all = districts(&models);
    assert!(
        !all.is_empty(),
        "no district.json found under client/models"
    );
    let mut faults = Vec::new();
    for District { name, json } in &all {
        let west = json["west"].as_i64().unwrap() as i32;
        let north = json["north"].as_i64().unwrap() as i32;
        let size = json["size"].as_array().unwrap();
        let (width, height) = (
            size[0].as_i64().unwrap() as i32,
            size[1].as_i64().unwrap() as i32,
        );
        let inside =
            |x: i32, y: i32| x >= west && x < west + width && y <= north && y > north - height;

        // What you can walk to from where you arrive: a flood over the collision map.
        let arrival = json["arrival"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: no \"arrival\""));
        let start = TileCoord::new(
            arrival[0].as_i64().unwrap() as i32,
            arrival[1].as_i64().unwrap() as i32,
            0,
        );
        let mut reached = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some(at) = queue.pop_front() {
            for dir in Direction::ALL {
                let next = at.offset(dir);
                if inside(next.x, next.y)
                    && !reached.contains(&next)
                    && map.collision.can_step(at, dir)
                {
                    reached.insert(next);
                    queue.push_back(next);
                }
            }
        }
        assert!(
            reached.len() > 1000,
            "{name}: only {} tiles can be walked from the arrival {start:?}",
            reached.len()
        );
        let near = |x: i32, y: i32, reach: i32| {
            (-reach..=reach).any(|dx| {
                (-reach..=reach).any(|dy| reached.contains(&TileCoord::new(x + dx, y + dy, 0)))
            })
        };
        for npc in map.npcs.iter().filter(|n| inside(n.x, n.y)) {
            if !reached.contains(&TileCoord::new(npc.x, npc.y, 0)) {
                faults.push(format!(
                    "{name}: {} at ({}, {}) cannot be walked to from the arrival",
                    npc.key, npc.x, npc.y
                ));
            }
        }
        for object in map.objects.iter().filter(|o| inside(o.x, o.y)) {
            let def = content.defs.objects.get(&object.key);
            let Some(def) = def.filter(|d| !d.options.is_empty()) else {
                continue;
            };
            let reach = i32::from(def.width.max(def.length));
            if !near(object.x, object.y, reach) {
                faults.push(format!(
                    "{name}: {} at ({}, {}) has nowhere to be used from",
                    object.key, object.x, object.y
                ));
            }
        }

        // Props and posts are solid, and none stands in another.
        let stuff = props(json);
        for (what, x, z) in &stuff {
            let tile = tile_of(json, *x, *z);
            if inside(tile.x, tile.y) && !map.collision.get(tile).contains(CollisionFlags::BLOCKED)
            {
                faults.push(format!(
                    "{name}: {what} at ({}, {}) can be walked through",
                    tile.x, tile.y
                ));
            }
        }
        for (i, (a, ax, az)) in stuff.iter().enumerate() {
            for (b, bx, bz) in &stuff[i + 1..] {
                if (ax - bx).hypot(az - bz) < TOO_CLOSE {
                    faults.push(format!(
                        "{name}: {a} and {b} stand in each other at ({ax:.1}, {az:.1})"
                    ));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "{} placement fault(s):\n{}",
        faults.len(),
        faults.join("\n")
    );
}
