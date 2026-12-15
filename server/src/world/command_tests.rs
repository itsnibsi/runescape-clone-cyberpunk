//! The chat commands the help window lists.

use super::*;
use crate::harness::TestWorld;
use shared::commands::COMMANDS;
use shared::protocol::{ClientMessage, ServerMessage};

#[test]
fn every_listed_command_is_known_to_the_server() {
    for (name, ..) in COMMANDS {
        let cfg = WorldConfig {
            dev: true,
            autosave_ticks: 0,
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_map(cfg, demo::open_map());
        let c = w.join();
        w.step(1);
        w.send(c, ClientMessage::Say { text: name.into() });
        let unknown = w.step(2).iter().any(|o| {
            matches!(&o.msg, ServerMessage::GameMessage { text, .. } if text == "Unknown command.")
        });
        assert!(!unknown, "{name}");
    }
}

#[test]
fn the_arena_is_a_flat_empty_square_all_open_to_walk() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = shared::content::Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    for x in 0..64 {
        for y in 512..576 {
            let at = TileCoord::new(x, y, 0);
            assert!(
                map.collision.get(at) == CollisionFlags::EMPTY,
                "something at {x}, {y} in the arena"
            );
        }
    }
}

#[test]
fn every_anchor_can_be_stood_on_in_the_shipped_map() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = shared::content::Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    for anchor in shared::anchors::all() {
        let flags = map.collision.get(anchor.tile());
        assert!(
            !flags.contains(CollisionFlags::BLOCKED),
            "{} is on a blocked tile",
            anchor.key
        );
    }
}

#[test]
fn snap_puts_you_on_the_clicked_tile_in_one_tick() {
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_map(cfg, demo::open_map());
    let c = w.join();
    w.step(1);
    w.send(
        c,
        ClientMessage::Say {
            text: "::snap".into(),
        },
    );
    w.step(1);
    let from = w.pos(c);
    w.walk(c, from.x + 8, from.y, false);
    let out = w.step(2);
    assert_eq!(w.pos(c), TileCoord::new(from.x + 8, from.y, from.plane));
    assert!(
        out.iter()
            .any(|o| matches!(&o.msg, ServerMessage::Teleported { .. }))
    );
}

#[test]
fn endless_run_costs_nothing() {
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_map(cfg, demo::open_map());
    let c = w.join_with_energy(10);
    w.step(1);
    w.send(
        c,
        ClientMessage::Say {
            text: "::run".into(),
        },
    );
    w.step(1);
    let from = w.pos(c);
    w.walk(c, from.x + 8, from.y, true);
    let out = w.beats(6);
    assert_ne!(w.pos(c), from);
    let spent = out
        .iter()
        .any(|o| matches!(&o.msg, ServerMessage::RunEnergy { energy } if *energy < RUN_ENERGY_MAX));
    assert!(!spent);
}

#[test]
fn every_command_is_documented_for_the_developer() {
    let docs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../docs/tech");
    let text = ["godot-tools.md", "commands.md"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(docs.join(f)).ok())
        .collect::<String>();
    for (name, ..) in COMMANDS {
        assert!(
            text.contains(name),
            "{name} is in neither godot-tools.md nor commands.md"
        );
    }
}
