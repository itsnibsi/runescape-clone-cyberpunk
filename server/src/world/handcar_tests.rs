//! The handcar: boarded from an object once the quest is done, ridden along rail tiles only at running speed with no
//! run energy, stopped by anything on the line whose var is not yet set. Run against the shipped content and scripts on
//! a hand-built map: open ground, a rail along y 24 from x 5 to 60, a handcar at (12, 24) and a wreck across 38..40.

use super::player::{ConnId, PlayerId};
use super::scene::{Scene, SceneObject, Stopper};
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

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

const RAIL_Y: i32 = 24;

struct Line {
    w: TestWorld,
    content: Content,
}

fn line() -> Line {
    let content = Content::load(&root()).unwrap();
    let mut map = CollisionMap::new();
    map.load_square(0, 0, 0);
    let mut scene = Scene {
        currency: content.ids.id("item.scrip").unwrap(),
        ..Scene::default()
    };
    for x in 5..=60 {
        scene.rails.insert((x, RAIL_Y, 0));
    }
    let handcar = content.defs.objects["object.handcar"].clone();
    let key = (content.ids.id("object.handcar").unwrap(), 12, RAIL_Y, 0);
    scene.objects.insert(
        key,
        SceneObject {
            footprint: Footprint::of_object(&handcar, 12, RAIL_Y, 0, 0),
            rot: 0,
            standable: !handcar.blocks_walk,
            options: handcar.options.clone(),
            gather: None,
        },
    );
    let wreck = content.defs.objects["object.line_wreck"].clone();
    let footprint = Footprint::of_object(&wreck, 38, RAIL_Y, 0, 0);
    let var = content
        .ids
        .id(wreck.cleared_by.as_deref().unwrap())
        .unwrap();
    scene.stoppers.push(Stopper { var, footprint });
    for fx in footprint.x..footprint.x + footprint.width {
        scene.rails.insert((fx, RAIL_Y, 0));
    }
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: t(20, 20),
        ..WorldConfig::default()
    };
    // The wreck is low enough to step over; it only stops the handcar.
    let _ = CollisionFlags::BLOCKED;
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let host = ScriptHost::load(&read_sources(&root()).unwrap(), &content).unwrap();
    w.world.set_scripts(host);
    Line { w, content }
}

impl Line {
    fn var(&self, key: &str, value: i32) -> (u32, i32) {
        (self.content.ids.id(key).unwrap(), value)
    }

    /// Join with these vars, then walk to the handcar and board it.
    fn rider(&mut self, vars: &[(&str, i32)]) -> ConnId {
        let vars: Vec<(u32, i32)> = vars.iter().map(|&(k, v)| self.var(k, v)).collect();
        let c = self.w.join_with_vars(&vars);
        self.w.step(1);
        self.board(c);
        c
    }

    fn board(&mut self, c: ConnId) -> Vec<Outbound> {
        let object = self.content.ids.id("object.handcar").unwrap();
        self.w.send(
            c,
            ClientMessage::InteractObject {
                object,
                x: 12,
                y: RAIL_Y,
                option: 0,
                run: true,
            },
        );
        self.w.beats(12)
    }

    fn riding(&self, c: ConnId) -> bool {
        let id = self.w.world.player_for(c).unwrap();
        self.w.world.is_riding(id)
    }
}

fn id_of(l: &Line, c: ConnId) -> PlayerId {
    l.w.world.player_for(c).unwrap()
}

fn riding_told(out: &[Outbound], to: ConnId) -> Vec<(u32, bool)> {
    out.iter()
        .filter(|o| o.conn == to)
        .filter_map(|o| match o.msg {
            ServerMessage::Riding { entity, on } => Some((entity, on)),
            _ => None,
        })
        .collect()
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
fn boarding_needs_the_quest() {
    let mut l = line();
    let c = l.rider(&[]);
    assert!(!l.riding(c));
    let c = l.rider(&[("var.handcar", 1)]);
    assert!(!l.riding(c), "asked, but the part is not fitted");
}

#[test]
fn the_part_in_hand_fits_the_handcar_and_boards_it() {
    let mut l = line();
    let part = l.content.ids.id("item.relay_contact").unwrap();
    let asked = l.var("var.handcar", 1);
    let c =
        l.w.join_carrying_with_vars(t(20, 20), &[(0, part, 1)], &[asked]);
    l.w.step(1);
    let out = l.board(c);
    let id = l.w.world.player_for(c).unwrap();
    assert!(l.riding(c), "{:?}", told(&out, c));
    assert!(l.w.world.inventory(id).is_empty(), "the part is used up");
    assert!(told(&out, c).iter().any(|m| m.contains("handcar")));
}

#[test]
fn a_finished_quest_boards_at_once_and_everyone_who_sees_is_told() {
    let mut l = line();
    let watcher = l.w.join_as("Watcher", t(14, 20));
    l.w.step(1);
    let c = l.content.ids.id("var.handcar").unwrap();
    let rider = l.w.join_with_vars(&[(c, 2)]);
    l.w.step(1);
    let id = l.w.world.player_for(rider).unwrap().0;
    let out = l.board(rider);
    assert!(l.riding(rider));
    assert_eq!(riding_told(&out, rider), [(id, true)]);
    assert_eq!(riding_told(&out, watcher), [(id, true)]);
    // Someone who comes into view later is told as well.
    let late = l.w.join_as("Late", t(14, 21));
    let out = l.w.step(2);
    assert_eq!(riding_told(&out, late), [(id, true)]);
}

#[test]
fn a_rider_walks_only_the_rail_and_half_again_as_fast_as_running_without_tiring() {
    let mut l = line();
    let rider = l.rider(&[("var.handcar", 2)]);
    let id = l.w.world.player_for(rider).unwrap();
    l.w.world.set_run_energy(id, 0);
    assert_eq!(l.w.pos(rider), t(12, RAIL_Y));
    // Off the line: the nearest rail tile to the click is where the ride ends.
    l.w.walk(rider, 30, 20, false);
    let mut seen = Vec::new();
    let mut energy = Vec::new();
    for _ in 0..(18 * 2 + 2) {
        l.w.step(1);
        seen.push(l.w.pos(rider));
        energy.push(l.w.world.run_energy(id_of(&l, rider)));
    }
    assert!(seen.iter().all(|p| p.y == RAIL_Y), "never left the rail");
    assert_eq!(l.w.pos(rider), t(30, RAIL_Y), "18 tiles at two ticks each");
    assert!(
        energy.windows(2).all(|w| w[1] >= w[0]),
        "and it cost nothing"
    );
}

#[test]
fn getting_off_lets_you_walk_anywhere_again_and_tells_onlookers() {
    let mut l = line();
    let watcher = l.w.join_as("Watcher", t(14, 20));
    let rider = l.rider(&[("var.handcar", 2)]);
    let id = l.w.world.player_for(rider).unwrap().0;
    l.w.send(rider, ClientMessage::GetOff);
    let out = l.w.step(1);
    assert!(!l.riding(rider));
    assert_eq!(riding_told(&out, watcher), [(id, false)]);
    l.w.walk(rider, 12, 20, true);
    l.w.beats(6);
    assert_eq!(l.w.pos(rider), t(12, 20));
}

#[test]
fn a_wreck_across_the_line_stops_the_handcar_until_its_var_is_set() {
    let mut l = line();
    let rider = l.rider(&[("var.handcar", 2)]);
    l.w.walk(rider, 50, RAIL_Y, true);
    l.w.beats(40);
    assert_eq!(l.w.pos(rider), t(37, RAIL_Y), "stopped short of the wreck");

    let mut l = line();
    let rider = l.rider(&[("var.handcar", 2), ("var.line_cleared", 1)]);
    l.w.walk(rider, 50, RAIL_Y, true);
    l.w.beats(40);
    assert_eq!(
        l.w.pos(rider),
        t(50, RAIL_Y),
        "cleared, it is no longer in the way"
    );
}

#[test]
fn a_rider_who_asks_for_anything_else_is_told_to_get_off_first() {
    let mut l = line();
    let rider = l.rider(&[("var.handcar", 2)]);
    let object = l.content.ids.id("object.handcar").unwrap();
    l.w.send(
        rider,
        ClientMessage::InteractObject {
            object,
            x: 12,
            y: RAIL_Y,
            option: 0,
            run: true,
        },
    );
    let out = l.w.step(2);
    assert!(l.riding(rider));
    assert!(told(&out, rider).iter().any(|m| m.contains("Get off")));
}

#[test]
fn being_moved_or_leaving_ends_the_ride() {
    let mut l = line();
    let rider = l.rider(&[("var.handcar", 2)]);
    let id = l.w.world.player_for(rider).unwrap();
    l.w.world.teleport(id, t(20, 20));
    assert!(!l.riding(rider), "a teleport ends it");

    let rider = l.rider(&[("var.handcar", 2)]);
    l.w.leave(rider);
    l.w.step(1);
    let again = l.w.join_as("Again", t(12, RAIL_Y));
    l.w.step(1);
    assert!(
        !l.riding(again),
        "a profile that was not riding does not ride"
    );
}

#[test]
fn a_ride_is_saved_and_resumed_on_the_rail_only() {
    let mut l = line();
    l.rider(&[("var.handcar", 2)]);
    let save = l.w.world.saves_for_all().remove(0);
    assert!(save.snapshot.riding);
    let pos = save.snapshot.position;

    // Logging in again on the same rail tile, they are riding and are told so.
    let again = l.w.join_as("Again", pos);
    l.w.queued_riding();
    let out = l.w.step(2);
    assert!(l.riding(again), "back on the handcar");
    assert!(riding_told(&out, again).contains(&(id_of(&l, again).0, true)));

    // Logging in on ground that is not rail, they are on foot.
    let off_rail = l.w.join_as("Off", t(20, 20));
    l.w.queued_riding();
    l.w.step(2);
    assert!(!l.riding(off_rail));
}

#[test]
fn the_ride_is_part_of_the_digest() {
    let mut l = line();
    let rider = l.rider(&[("var.handcar", 2)]);
    let on = l.w.digest();
    l.w.send(rider, ClientMessage::GetOff);
    l.w.step(1);
    assert_ne!(on, l.w.digest());
}

// The cargo bed.

const CARGO_ITEM: u32 = 100;

fn cargo_of(l: &Line, c: ConnId) -> Vec<(u32, u32)> {
    let id = id_of(l, c);
    l.w.world
        .cargo(id)
        .iter()
        .map(|s| (s.item, s.count))
        .collect()
}

fn carried_of(l: &Line, c: ConnId) -> Vec<(u32, u32)> {
    let id = id_of(l, c);
    l.w.world
        .inventory(id)
        .iter()
        .map(|s| (s.item, s.count))
        .collect()
}

impl Line {
    /// A rider carrying these `(slot, item, count)`.
    fn rider_carrying(&mut self, items: &[(u8, u32, u32)]) -> ConnId {
        let vars = [self.var("var.handcar", 2)];
        let c = self.w.join_carrying_with_vars(t(20, 20), items, &vars);
        self.w.step(1);
        self.board(c);
        c
    }

    fn opened(out: &[Outbound], c: ConnId) -> bool {
        out.iter()
            .any(|o| o.conn == c && matches!(o.msg, ServerMessage::CargoOpened { .. }))
    }
}

#[test]
fn a_rider_opens_the_bed_and_things_go_both_ways_with_an_audit() {
    let mut l = line();
    let rider = l.rider_carrying(&[(0, CARGO_ITEM, 5), (1, CARGO_ITEM + 1, 2)]);
    assert!(l.riding(rider));
    l.w.send(rider, ClientMessage::OpenCargo);
    let out = l.w.step(2);
    assert!(Line::opened(&out, rider));
    l.w.world.drain_saves();

    l.w.send(rider, ClientMessage::Deposit { slot: 0, amount: 3 });
    l.w.step(1);
    assert_eq!(cargo_of(&l, rider), vec![(CARGO_ITEM, 3)]);
    assert_eq!(
        carried_of(&l, rider),
        vec![(CARGO_ITEM, 2), (CARGO_ITEM + 1, 2)]
    );
    let saves = l.w.world.drain_saves();
    assert_eq!(saves.len(), 1, "a move saves at once");
    assert_eq!(saves[0].snapshot.cargo.len(), 1);
    let lines: Vec<_> = saves[0]
        .audit
        .iter()
        .map(|a| (a.item, a.count, a.reason))
        .collect();
    assert_eq!(lines, vec![(CARGO_ITEM, -3, "cargo_deposit")]);

    l.w.send(
        rider,
        ClientMessage::Withdraw {
            slot: 0,
            item: CARGO_ITEM,
            amount: u32::MAX,
        },
    );
    l.w.step(1);
    assert!(cargo_of(&l, rider).is_empty());
    let total: u32 = carried_of(&l, rider)
        .iter()
        .filter(|s| s.0 == CARGO_ITEM)
        .map(|s| s.1)
        .sum();
    assert_eq!(total, 5, "nothing lost or made");
    let saves = l.w.world.drain_saves();
    assert_eq!(
        saves[0]
            .audit
            .iter()
            .map(|a| (a.count, a.reason))
            .collect::<Vec<_>>(),
        vec![(3, "cargo_withdraw")]
    );
}

#[test]
fn the_bed_is_opened_only_riding_or_at_the_handcar() {
    let mut l = line();
    let vars = [l.var("var.handcar", 2)];
    let walker =
        l.w.join_carrying_with_vars(t(20, 20), &[(0, CARGO_ITEM, 5)], &vars);
    l.w.step(1);
    l.w.send(walker, ClientMessage::OpenCargo);
    let out = l.w.step(2);
    assert!(!Line::opened(&out, walker), "not riding");
    l.w.send(walker, ClientMessage::Deposit { slot: 0, amount: 5 });
    l.w.step(1);
    assert!(
        cargo_of(&l, walker).is_empty(),
        "and nothing goes in unopened"
    );

    let object = l.content.ids.id("object.handcar").unwrap();
    l.w.send(
        walker,
        ClientMessage::InteractObject {
            object,
            x: 12,
            y: RAIL_Y,
            option: 1,
            run: true,
        },
    );
    let out = l.w.beats(12);
    assert!(Line::opened(&out, walker), "the handcar's own Cargo option");
    assert!(!l.riding(walker), "which does not board it");
}

#[test]
fn getting_off_or_setting_off_closes_the_bed() {
    let mut l = line();
    let rider = l.rider_carrying(&[(0, CARGO_ITEM, 5)]);
    l.w.send(rider, ClientMessage::OpenCargo);
    l.w.step(2);
    l.w.send(rider, ClientMessage::GetOff);
    let out = l.w.step(2);
    assert!(
        out.iter()
            .any(|o| o.conn == rider && matches!(o.msg, ServerMessage::BankClosed))
    );
    l.w.send(rider, ClientMessage::Deposit { slot: 0, amount: 5 });
    l.w.step(1);
    assert!(cargo_of(&l, rider).is_empty());
}

#[test]
fn the_bed_holds_twelve_kinds_and_says_when_full() {
    let mut l = line();
    let items: Vec<(u8, u32, u32)> = (0..13u8)
        .map(|i| (i, CARGO_ITEM + u32::from(i), 1))
        .collect();
    let rider = l.rider_carrying(&items);
    l.w.send(rider, ClientMessage::OpenCargo);
    l.w.step(2);
    let mut said = Vec::new();
    for slot in 0..13u8 {
        l.w.send(rider, ClientMessage::Deposit { slot, amount: 1 });
        said.extend(told(&l.w.step(1), rider));
    }
    assert_eq!(cargo_of(&l, rider).len(), 12);
    assert_eq!(carried_of(&l, rider), vec![(CARGO_ITEM + 12, 1)]);
    assert!(said.iter().any(|m| m.contains("cargo bed is full")));
}

#[test]
fn scrip_and_worn_gear_stay_off_the_bed() {
    let mut l = line();
    let scrip = l.content.ids.id("item.scrip").unwrap();
    let rider = l.rider_carrying(&[(0, scrip, 40), (1, CARGO_ITEM, 1)]);
    l.w.send(rider, ClientMessage::OpenCargo);
    l.w.step(2);
    l.w.send(
        rider,
        ClientMessage::Deposit {
            slot: 0,
            amount: 40,
        },
    );
    let said = told(&l.w.step(1), rider);
    assert!(said.iter().any(|m| m.contains("Scrip")));
    l.w.send(rider, ClientMessage::DepositAll { worn: false });
    l.w.step(1);
    assert_eq!(
        cargo_of(&l, rider),
        vec![(CARGO_ITEM, 1)],
        "all but the Scrip"
    );
    assert_eq!(carried_of(&l, rider), vec![(scrip, 40)]);
    l.w.send(rider, ClientMessage::DepositAll { worn: true });
    l.w.send(rider, ClientMessage::DepositWorn { slot: 0 });
    l.w.send(
        rider,
        ClientMessage::BankEquip {
            slot: 0,
            item: CARGO_ITEM,
        },
    );
    l.w.step(1);
    assert_eq!(
        cargo_of(&l, rider),
        vec![(CARGO_ITEM, 1)],
        "nothing worn is touched"
    );
}

#[test]
fn the_bed_is_saved_and_part_of_the_digest() {
    let mut l = line();
    let rider = l.rider_carrying(&[(0, CARGO_ITEM, 5)]);
    let before = l.w.digest();
    l.w.send(rider, ClientMessage::OpenCargo);
    l.w.step(2);
    l.w.send(rider, ClientMessage::Deposit { slot: 0, amount: 5 });
    l.w.step(1);
    assert_ne!(before, l.w.digest());
    let save = l.w.world.saves_for_all().remove(0);
    assert_eq!(save.snapshot.cargo.len(), 1);
    assert_eq!(save.snapshot.cargo[0].count, 5);
}
