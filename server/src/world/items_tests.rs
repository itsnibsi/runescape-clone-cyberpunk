use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, ItemSpawn, Scene};
use super::*;
use crate::harness::TestWorld;
use shared::coords::TileCoord;
use shared::inventory::SlotItem;
use shared::protocol::{ClientMessage, GroundItem, ServerMessage, UseTarget};

const SCRAP: u32 = 11;
const SCRIP: u32 = 12;
const MINUTE: u32 = 600;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn scene(spawns: Vec<ItemSpawn>) -> Scene {
    let item = |name: &str, stackable, weight_g| ItemInfo {
        name: name.into(),
        stackable,
        weight_g,
        wear: None,
        value: 0,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    Scene {
        items: [
            (SCRAP, item("scrap_steel", false, 900)),
            (SCRIP, item("scrip", true, 0)),
        ]
        .into(),
        spawns,
        ..Scene::default()
    }
}

fn world_with(dev: bool, spawns: Vec<ItemSpawn>) -> TestWorld {
    let cfg = WorldConfig {
        dev,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene(spawns))
}

fn say(w: &mut TestWorld, conn: ConnId, text: &str) {
    w.send(conn, ClientMessage::Say { text: text.into() });
}

/// A player at `x` on row 32 who has been given `command`'s items.
fn joined(w: &mut TestWorld, x: i32, command: &str) -> ConnId {
    let c = w.join_as(&format!("P{x}"), t(x, 32));
    w.step(1);
    if !command.is_empty() {
        say(w, c, command);
        w.step(1);
    }
    c
}

fn slots(w: &TestWorld, conn: ConnId) -> Vec<(u8, u32, u32)> {
    let id = w.world.player_for(conn).unwrap();
    w.world
        .inventory(id)
        .iter()
        .map(|s: &SlotItem| (s.slot, s.item, s.count))
        .collect()
}

fn texts(out: &[Outbound], conn: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// What `conn` was told appeared and went.
fn ground(out: &[Outbound], conn: ConnId) -> (Vec<GroundItem>, Vec<u32>) {
    let mut seen = (Vec::new(), Vec::new());
    for o in out.iter().filter(|o| o.conn == conn) {
        if let ServerMessage::GroundItems { added, removed } = &o.msg {
            seen.0.extend(added.clone());
            seen.1.extend(removed.clone());
        }
    }
    seen
}

fn drop_item(w: &mut TestWorld, c: ConnId, slot: u8) -> Vec<Outbound> {
    w.send(c, ClientMessage::DropItem { slot });
    w.step(1)
}

fn pick_up(w: &mut TestWorld, c: ConnId, id: u32) -> Vec<Outbound> {
    w.send(
        c,
        ClientMessage::PickUp {
            ground: id,
            run: false,
        },
    );
    w.step(1)
}

#[test]
fn a_command_gives_items_and_the_client_is_told() {
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "");
    say(&mut w, c, "::item scrip 50");
    let out = w.step(1);
    let items = vec![SlotItem {
        slot: 0,
        item: SCRIP,
        count: 50,
    }];
    assert!(out.contains(&Outbound {
        conn: c,
        msg: ServerMessage::Inventory { items }
    }));
    say(&mut w, c, "::item scrap_steel 100");
    w.step(1);
    assert_eq!(slots(&w, c).len(), 28, "only as many as fit");
}

#[test]
fn silly_commands_do_no_harm() {
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "");
    for text in [
        "::item",
        "::item nothing",
        "::item scrip 0",
        "::item scrip -4",
        "::item scrip 99999999999",
        "::frobnicate",
    ] {
        say(&mut w, c, text);
        let out = w.step(1);
        assert_eq!(texts(&out, c).len(), 1, "{text}");
        assert!(slots(&w, c).is_empty(), "{text}");
    }
}

#[test]
fn commands_are_only_for_a_dev_server_and_are_never_chat() {
    let mut w = world_with(false, vec![]);
    let c = joined(&mut w, 32, "");
    say(&mut w, c, "::item scrip 5");
    let out = w.step(1);
    assert!(slots(&w, c).is_empty());
    assert!(
        !out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Chat { .. }))
    );
}

#[test]
fn items_move_between_slots() {
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "::item scrap_steel 1");
    w.send(c, ClientMessage::MoveItem { from: 0, to: 9 });
    w.step(1);
    assert_eq!(slots(&w, c), [(9, SCRAP, 1)]);
    w.send(c, ClientMessage::MoveItem { from: 0, to: 200 });
    w.step(1);
    assert_eq!(slots(&w, c), [(9, SCRAP, 1)]);
}

#[test]
fn every_move_is_answered_even_a_refused_one() {
    // The client shows a move before hearing back, so a refusal has to correct it.
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "::item scrap_steel 1");
    w.send(c, ClientMessage::MoveItem { from: 5, to: 6 });
    let out = w.step(1);
    let items = vec![SlotItem {
        slot: 0,
        item: SCRAP,
        count: 1,
    }];
    assert!(out.contains(&Outbound {
        conn: c,
        msg: ServerMessage::Inventory { items }
    }));
}

#[test]
fn a_dropped_item_is_private_then_public_then_gone() {
    let mut w = world_with(true, vec![]);
    let owner = joined(&mut w, 32, "::item scrap_steel 1");
    let other = joined(&mut w, 34, "");
    let out = drop_item(&mut w, owner, 0);
    assert!(slots(&w, owner).is_empty());
    let (added, _) = ground(&out, owner);
    assert_eq!((added[0].position, added[0].item), (t(32, 32), SCRAP));
    assert!(ground(&out, other).0.is_empty());
    let id = added[0].id;
    // Not even by asking.
    pick_up(&mut w, other, id);
    assert!(slots(&w, other).is_empty());
    let out = w.step(MINUTE);
    assert_eq!(ground(&out, other).0.len(), 1, "public after a minute");
    let out = w.step(2 * MINUTE);
    assert_eq!(ground(&out, other).1, [id]);
    assert_eq!(ground(&out, owner).1, [id]);
}

/// So that a crash cannot leave a dropped item with both of them.
#[test]
fn what_somebody_else_dropped_is_saved_with_their_drop() {
    let mut w = world_with(true, vec![]);
    let owner = joined(&mut w, 32, "::item scrap_steel 1");
    let other = joined(&mut w, 34, "");
    let mut swap = |by: ConnId, wait: u32| {
        let id = ground(&drop_item(&mut w, owner, 0), owner).0[0].id;
        w.step(wait);
        w.world.drain_saves();
        pick_up(&mut w, by, id);
        w.beats(5);
        let saves = w.world.drain_saves();
        let taken = saves.into_iter().find(|s| !s.audit.is_empty()).unwrap();
        assert_eq!(taken.audit[0].reason, "pickup");
        taken.with
    };
    assert_eq!(swap(owner, 1), None, "one's own needs nobody");
    let with = swap(other, MINUTE);
    let owner = w.world.player_for(owner).unwrap();
    assert_eq!(with, Some(w.world.players[&owner].character_id));
}

#[test]
fn picking_up_walks_there_and_walking_over_does_not() {
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "::item scrap_steel 1");
    let id = ground(&drop_item(&mut w, c, 0), c).0[0].id;
    w.walk(c, 36, 32, false);
    w.beats(5);
    w.walk(c, 29, 32, false);
    w.beats(8);
    assert!(slots(&w, c).is_empty(), "walking over it is not picking up");
    pick_up(&mut w, c, id);
    let out = w.beats(5);
    assert_eq!(w.pos(c), t(32, 32), "onto the tile itself");
    assert_eq!(slots(&w, c), [(0, SCRAP, 1)]);
    assert_eq!(ground(&out, c).1, [id]);
}

#[test]
fn two_reaching_at_once_one_gets_it() {
    let mut w = world_with(
        true,
        vec![ItemSpawn {
            item: SCRAP,
            pos: t(33, 32),
        }],
    );
    let a = joined(&mut w, 32, "");
    let b = joined(&mut w, 34, "");
    w.send(
        a,
        ClientMessage::PickUp {
            ground: 1,
            run: false,
        },
    );
    w.send(
        b,
        ClientMessage::PickUp {
            ground: 1,
            run: false,
        },
    );
    let out = w.beats(3);
    assert_eq!(slots(&w, a).len() + slots(&w, b).len(), 1);
    let told: Vec<String> = [texts(&out, a), texts(&out, b)].concat();
    assert_eq!(told, ["It's gone."]);
}

#[test]
fn a_full_inventory_leaves_the_item_but_a_stack_still_grows() {
    let mut w = world_with(
        true,
        vec![
            ItemSpawn {
                item: SCRAP,
                pos: t(32, 32),
            },
            ItemSpawn {
                item: SCRIP,
                pos: t(32, 32),
            },
        ],
    );
    let c = joined(&mut w, 32, "::item scrip 5");
    say(&mut w, c, "::item scrap_steel 27");
    w.step(1);
    let out = pick_up(&mut w, c, 1);
    assert_eq!(texts(&out, c), ["Your inventory is full."]);
    pick_up(&mut w, c, 2);
    assert_eq!(slots(&w, c)[0], (0, SCRIP, 6));
}

#[test]
fn drops_of_a_stackable_join_your_pile() {
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "::item scrip 5");
    let first = ground(&drop_item(&mut w, c, 0), c).0[0];
    say(&mut w, c, "::item scrip 3");
    w.step(1);
    let again = ground(&drop_item(&mut w, c, 0), c).0[0];
    assert_eq!((again.id, again.count), (first.id, 8));
}

#[test]
fn what_lies_in_the_yard_comes_back() {
    let mut w = world_with(
        false,
        vec![ItemSpawn {
            item: SCRAP,
            pos: t(32, 32),
        }],
    );
    let c = joined(&mut w, 32, "");
    pick_up(&mut w, c, 1);
    assert_eq!(slots(&w, c).len(), 1);
    assert!(ground(&w.step(MINUTE - 5), c).0.is_empty());
    let (added, _) = ground(&w.step(10), c);
    assert_eq!(added.len(), 1);
}

#[test]
fn ground_items_are_only_told_of_nearby() {
    let mut w = world_with(
        false,
        vec![ItemSpawn {
            item: SCRAP,
            pos: t(80, 32),
        }],
    );
    let c = w.join();
    assert!(ground(&w.step(1), c).0.is_empty());
    w.tele(c, 50, 32);
    assert_eq!(ground(&w.step(1), c).0.len(), 1);
    w.tele(c, 20, 32);
    assert_eq!(ground(&w.step(1), c).1, [1]);
}

#[test]
fn using_an_item_does_nothing_interesting_yet() {
    let mut w = world_with(
        true,
        vec![ItemSpawn {
            item: SCRIP,
            pos: t(35, 32),
        }],
    );
    let c = joined(&mut w, 32, "::item scrap_steel 2");
    for on in [UseTarget::Slot(1), UseTarget::Ground(1)] {
        w.send(
            c,
            ClientMessage::UseItem {
                slot: 0,
                on,
                run: false,
            },
        );
        let out = w.beats(6);
        assert_eq!(texts(&out, c), ["Nothing interesting happens."], "{on:?}");
    }
    assert_eq!(w.pos(c), t(35, 32), "walked up to it first");
    assert_eq!(slots(&w, c).len(), 2);
    w.send(
        c,
        ClientMessage::UseItem {
            slot: 7,
            on: UseTarget::Slot(0),
            run: false,
        },
    );
    assert!(
        texts(&w.step(1), c).is_empty(),
        "an empty slot cannot be used"
    );
}

#[test]
fn dropping_and_picking_up_save_at_once_with_their_log_line() {
    let mut w = world_with(true, vec![]);
    let c = joined(&mut w, 32, "::item scrap_steel 1");
    w.world.drain_saves();
    let id = ground(&drop_item(&mut w, c, 0), c).0[0].id;
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert!(saves[0].snapshot().inventory.is_empty());
    assert_eq!(
        (
            saves[0].audit[0].item,
            saves[0].audit[0].count,
            saves[0].audit[0].reason
        ),
        (SCRAP, -1, "drop")
    );
    pick_up(&mut w, c, id);
    let saves = w.world.drain_saves();
    assert_eq!(saves[0].snapshot().inventory.len(), 1);
    assert_eq!(
        (saves[0].audit[0].count, saves[0].audit[0].reason),
        (1, "pickup")
    );
    drop_item(&mut w, c, 0);
    w.step(3 * MINUTE);
    let log = w.world.drain_audit();
    assert_eq!((log[0].count, log[0].reason), (-1, "despawn"));
}
