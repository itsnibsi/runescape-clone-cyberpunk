//! The `death` event: a script says what falling costs, and only while somebody falls.

use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource};
use shared::content::Content;
use shared::protocol::ServerMessage;

fn content() -> Content {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    Content::load(&root).unwrap()
}

fn scripts(code: &str) -> Result<ScriptHost, Vec<String>> {
    let source = ScriptSource {
        name: "test.luau".into(),
        code: code.into(),
    };
    ScriptHost::load(&[source], &content())
}

/// Someone with ten Scrip in the pack, in a world that runs `code` alone.
fn world(code: &str) -> (TestWorld, ConnId, PlayerId, u32) {
    let scrip = content().ids.id("item.scrip").unwrap();
    let mut w = TestWorld::with_map(
        WorldConfig {
            autosave_ticks: 0,
            ..WorldConfig::default()
        },
        open_map(),
    );
    w.world.set_scripts(scripts(code).unwrap());
    let c = w.join_carrying(TileCoord::new(40, 32, 0), &[(0, scrip, 10)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.drain_saves();
    (w, c, id, scrip)
}

fn carried(w: &TestWorld, id: PlayerId) -> Vec<u32> {
    let items = w.world.players[&id].inventory.items();
    items.iter().map(|s| s.count).collect()
}

#[test]
fn with_no_handler_nothing_is_lost_and_they_still_wake() {
    let (mut w, c, id, _) = world("");
    w.world.knock_out(id);
    let out = w.step(1);
    assert_eq!(carried(&w, id), [10]);
    assert!(w.world.players[&id].cache.is_none());
    assert_eq!(w.pos(c), WorldConfig::default().spawn);
    let moved = |o: &Outbound| matches!(o.msg, ServerMessage::Teleported { .. });
    assert!(out.iter().any(moved));
}

#[test]
fn a_handler_that_fails_half_way_keeps_what_it_did_and_audits_it() {
    let (mut w, _, id, scrip) =
        world("on_event('death:player', function() drop_pack(50) error('no') end)");
    w.world.knock_out(id);
    assert!(carried(&w, id).is_empty());
    let cache = w.world.players[&id].cache.clone().unwrap();
    assert_eq!((cache.ticks_left, cache.items[0].count), (50, 10));
    let saves = w.world.drain_saves();
    let lines: Vec<_> = saves.iter().flat_map(|s| &s.audit).collect();
    assert_eq!(lines.len(), 1);
    assert_eq!((lines[0].item, lines[0].count), (scrip, -10));
}

#[test]
fn a_handler_that_strikes_its_owner_down_again_keeps_the_audit_whole() {
    let (mut w, _, id, scrip) = world(
        "on_event('death:player', function(e) drop_pack(50) hp.heal(e.actor.id, 5) hp.strike(e.actor.id, 1000) end)",
    );
    w.world.knock_out(id);
    let saves = w.world.drain_saves();
    let lines: Vec<_> = saves.iter().flat_map(|s| &s.audit).collect();
    assert_eq!(lines.len(), 1);
    assert_eq!((lines[0].item, lines[0].count), (scrip, -10));
    assert_eq!(
        w.world.players[&id].cache.as_ref().unwrap().items[0].count,
        10
    );
}

#[test]
fn a_pack_is_dropped_only_in_a_death() {
    let (mut w, _, id, _) = world("");
    assert_eq!(w.world.drop_pack(id, 50), None);
    assert_eq!(w.world.bill(id, 5, 1), None);
    w.world.knock_out(id);
    assert_eq!(w.world.drop_pack(id, 50), None);
    assert_eq!(carried(&w, id), [10]);
}

#[test]
fn death_and_ability_are_a_players() {
    for kind in ["death", "ability"] {
        assert!(scripts(&format!("on_event('{kind}:player', function() end)")).is_ok());
        assert!(scripts(&format!("on_event('{kind}:npc.mara', function() end)")).is_err());
    }
}
