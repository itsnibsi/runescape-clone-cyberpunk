//! Street tech (`scripts/server/objects/street_tech.luau`), run against the shipped content, scripts and map.

use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::content::Content;
use shared::protocol::{ClientMessage, ServerMessage};
use std::path::PathBuf;

/// A character at `at` with `scrip` coins uses the object standing on `(x, y)`; returns what they were told, and the
/// coins and ration bars they then carry.
fn use_object(at: (i32, i32), key: &str, x: i32, y: i32, scrip: u32) -> (Vec<String>, u32, u32) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    let scene = Scene::new(&content, &map);
    let host = ScriptHost::load(&read_sources(&root).unwrap(), &content).unwrap();
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    w.world.set_scripts(host);
    let id = |key: &str| content.ids.id(key).unwrap();
    let start = TileCoord::new(at.0, at.1, 0);
    let c = w.join_carrying(start, &[(0, id("item.scrip"), scrip)]);
    w.step(1);
    w.send(
        c,
        ClientMessage::InteractObject {
            object: id(key),
            x,
            y,
            option: 0,
            run: false,
        },
    );
    let told = w.step(12).into_iter().filter(|o| o.conn == c);
    let told = told
        .filter_map(|o| match o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text),
            _ => None,
        })
        .collect();
    let items = w.world.inventory(w.world.player_for(c).unwrap());
    let count = |key: &str| -> u32 {
        let id = id(key);
        items.iter().filter(|s| s.item == id).map(|s| s.count).sum()
    };
    (told, count("item.scrip"), count("item.ration_bar"))
}

/// The vending machine at the junction stands on (38, 36); the player starts south of it.
fn buy_with(scrip: u32) -> (u32, u32) {
    let (_, scrip, bars) = use_object((38, 35), "object.vending_machine", 38, 36, scrip);
    (scrip, bars)
}

#[test]
fn the_junction_terminal_says_where_things_are() {
    let (told, ..) = use_object((27, 35), "object.terminal", 27, 36, 0);
    assert!(
        told.iter()
            .any(|t| t.starts_with("BRAKEMAN'S CROSS NOTICES")),
        "{told:?}"
    );
}

#[test]
fn the_vending_machine_sells_a_ration_bar_for_eight() {
    assert_eq!(buy_with(10), (2, 1));
}

#[test]
fn the_vending_machine_gives_nothing_away() {
    assert_eq!(buy_with(7), (7, 0));
}
