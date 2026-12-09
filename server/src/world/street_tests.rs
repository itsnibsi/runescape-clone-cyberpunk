//! Street tech (`scripts/server/common/street_tech.luau`), run against the shipped content, scripts and map.

use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::content::Content;
use shared::protocol::ClientMessage;
use std::path::PathBuf;

/// The vending machine at the junction stands on (38, 36); the player starts south of it.
fn buy_with(scrip: u32) -> (u32, u32) {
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
    let c = w.join_carrying(TileCoord::new(38, 35, 0), &[(0, id("item.scrip"), scrip)]);
    w.step(1);
    w.send(
        c,
        ClientMessage::InteractObject {
            object: id("object.vending_machine"),
            x: 38,
            y: 36,
            option: 0,
            run: false,
        },
    );
    w.step(12);
    let items = w.world.inventory(w.world.player_for(c).unwrap());
    let count = |key: &str| -> u32 {
        let id = id(key);
        items.iter().filter(|s| s.item == id).map(|s| s.count).sum()
    };
    (count("item.scrip"), count("item.ration_bar"))
}

#[test]
fn the_vending_machine_sells_a_ration_bar_for_eight() {
    assert_eq!(buy_with(10), (2, 1));
}

#[test]
fn the_vending_machine_gives_nothing_away() {
    assert_eq!(buy_with(7), (7, 0));
}
