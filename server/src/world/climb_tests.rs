//! Ladders and stairs: object options answered by `scripts/server/objects/climbing.luau`, which moves the player
//! between levels with `move_to`. Run against the shipped content and scripts, on a hand-built map.

use super::player::ConnId;
use super::scene::{Scene, SceneObject};
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::collision::{CollisionFlags, CollisionMap};
use shared::content::Content;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::Footprint;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

fn t(x: i32, y: i32, level: i16) -> TileCoord {
    TileCoord::new(x, y, level)
}

struct Place {
    w: TestWorld,
    content: Content,
}

/// The street (level 0), a cellar (-1) and a floor above (1), all open, with these objects placed:
/// `(key, x, y, level, rot)`.
fn place(objects: &[(&str, i32, i32, i16, u8)]) -> Place {
    let content = Content::load(&root()).unwrap();
    let mut map = CollisionMap::new();
    for level in [-1, 0, 1] {
        map.load_square(0, 0, level);
    }
    let mut scene = Scene::default();
    for &(key, x, y, level, rot) in objects {
        let def = &content.defs.objects[key];
        let footprint = Footprint::of_object(def, x, y, rot, level);
        for fx in footprint.x..footprint.x + footprint.width {
            for fy in footprint.y..footprint.y + footprint.length {
                map.add(t(fx, fy, level), CollisionFlags::BLOCKED);
            }
        }
        let object = SceneObject {
            when: None,
            also: Vec::new(),
            footprint,
            rot,
            standable: false,
            options: def.options.clone(),
            work: None,
        };
        scene
            .objects
            .insert((content.ids.id(key).unwrap(), x, y, level), object);
    }
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: t(20, 20, 0),
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let host = ScriptHost::load(&read_sources(&root()).unwrap(), &content).unwrap();
    w.world.set_scripts(host);
    Place { w, content }
}

impl Place {
    fn climb(&mut self, c: ConnId, key: &str, x: i32, y: i32) -> Vec<Outbound> {
        let object = self.content.ids.id(key).unwrap();
        self.w.send(
            c,
            ClientMessage::InteractObject {
                object,
                x,
                y,
                option: 0,
                run: true,
            },
        );
        self.w.beats(12)
    }
}

fn told(out: &[Outbound], c: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_hatch_takes_you_down_to_the_front_of_the_ladder_below_and_the_ladder_back_up() {
    let mut p = place(&[
        ("object.ladder_down", 24, 24, 0, 0),
        ("object.ladder_up", 24, 24, -1, 0),
    ]);
    let c = p.w.join();
    p.w.step(1);
    let out = p.climb(c, "object.ladder_down", 24, 24);
    assert_eq!(p.w.pos(c), t(24, 23, -1), "in front of the ladder, below");
    assert_eq!(told(&out, c), ["You climb down into the dark."]);
    p.climb(c, "object.ladder_up", 24, 24);
    assert_eq!(p.w.pos(c), t(24, 23, 0));
}

#[test]
fn stairs_turned_any_way_lead_out_past_the_top_and_back_to_the_foot() {
    // Quarter turns counter-clockwise: the stairs climb north, west, south, east. (Anchor, top exit, foot.)
    let cases = [
        (0, (30, 20), (30, 23), (30, 19)),
        (1, (30, 20), (27, 20), (31, 20)),
        (2, (30, 20), (30, 17), (30, 21)),
        (3, (30, 20), (33, 20), (29, 20)),
    ];
    for (rot, (x, y), top, foot) in cases {
        let mut p = place(&[
            ("object.stairs_up", x, y, 0, rot),
            ("object.stairs_down", x, y, 1, rot),
        ]);
        let c = p.w.join();
        p.w.step(1);
        p.climb(c, "object.stairs_up", x, y);
        assert_eq!(p.w.pos(c), t(top.0, top.1, 1), "up, turned {rot}");
        p.climb(c, "object.stairs_down", x, y);
        assert_eq!(p.w.pos(c), t(foot.0, foot.1, 0), "down, turned {rot}");
    }
}

#[test]
fn a_blocked_landing_keeps_you_where_you_are() {
    // Nothing is mapped below level -1, so a manhole in the cellar leads nowhere.
    let mut p = place(&[("object.manhole", 24, 24, -1, 0)]);
    let c = p.w.join();
    p.w.step(1);
    p.w.world
        .teleport(p.w.world.player_for(c).unwrap(), t(24, 22, -1));
    let out = p.climb(c, "object.manhole", 24, 24);
    assert_eq!(p.w.pos(c), t(24, 23, -1), "walked up to it and stayed");
    assert_eq!(told(&out, c), ["The way is blocked."]);
}

#[test]
fn the_tools_know_where_every_way_between_levels_lands() {
    // `shared::climb::destination` is the tools' copy of climbing.luau: they must agree, turned every way.
    for (key, level) in [
        ("object.ladder_up", 0),
        ("object.ladder_down", 0),
        ("object.manhole", 0),
        ("object.stairs_up", 0),
        ("object.stairs_down", 1),
    ] {
        for rot in 0..4u8 {
            let mut p = place(&[(key, 30, 30, level, rot)]);
            let def = p.content.defs.objects[key].clone();
            let c = p.w.join();
            p.w.step(1);
            let id = p.w.world.player_for(c).unwrap();
            p.w.world.teleport(id, t(30, 24, level));
            p.w.step(1);
            p.climb(c, key, 30, 30);
            let wanted = shared::climb::destination(key, 30, 30, rot, level, def.width, def.length);
            assert_eq!(Some(p.w.pos(c)), wanted, "{key} turned {rot}");
        }
    }
}
