//! Excavation's hotspots, survey drone and sieve (`content/scripts/server/skills/dig.luau`), on the shipped content.
use super::gather_tests::{held, texts};
use super::player::{ConnId, PlayerId};
use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::content::{Content, DataValue};
use shared::protocol::{ClientMessage, ServerMessage};
use std::path::PathBuf;
use std::sync::LazyLock;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

static CONTENT: LazyLock<Content> = LazyLock::new(|| Content::load(&root()).unwrap());

fn id(key: &str) -> u32 {
    CONTENT.ids.id(key).unwrap()
}

const KIOSK: &str = "object.dig_kiosk";
/// Ticks of one turn.
const TURN: u32 = 24;

/// The shipped world without its people, and someone at the kiosks carrying `items`.
fn world(items: &[(&str, u32)]) -> (TestWorld, ConnId, PlayerId) {
    let map = shared::map::load_maps(&root(), &CONTENT.defs).ok().unwrap();
    let mut scene = Scene::new(&CONTENT, &map);
    scene.npcs.clear();
    let cfg = WorldConfig {
        autosave_ticks: 0,
        spawn: map.spawn,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    let host = ScriptHost::load(&read_sources(&root()).unwrap(), &CONTENT).unwrap();
    w.world.set_scripts_quietly(host, None);
    let slots: Vec<(u8, u32, u32)> = (0..)
        .zip(items)
        .map(|(slot, &(key, n))| (slot, id(key), n))
        .collect();
    let c = w.join_carrying(TileCoord::new(35, 52, 0), &slots);
    w.step(1);
    let player = w.world.player_for(c).unwrap();
    (w, c, player)
}

fn click(w: &mut TestWorld, c: ConnId, object: &str, at: (i32, i32)) {
    w.send(
        c,
        ClientMessage::InteractObject {
            object: id(object),
            x: at.0,
            y: at.1,
            option: 0,
            run: true,
        },
    );
}

/// The numbered spots of a hotspot kind, as its definition lists them.
fn places(key: &str) -> (i32, Vec<(i32, i32)>) {
    let DataValue::Table(dig) = &CONTENT.defs.objects[key].data["dig"] else {
        panic!("{key} has no data.dig");
    };
    let int = |v: &DataValue| match v {
        DataValue::Int(n) => i32::try_from(*n).unwrap(),
        other => panic!("{other:?}"),
    };
    let DataValue::List(list) = &dig["places"] else {
        panic!("{key} has no places");
    };
    let places = list.iter().map(|place| match place {
        DataValue::List(xy) => (int(&xy[0]), int(&xy[1])),
        other => panic!("{other:?}"),
    });
    (int(&dig["first"]), places.collect())
}

fn drone(w: &World, player: PlayerId) -> i32 {
    w.var(player, id("var.dig_drone"), 0)
}

/// The definitions say where the spots are; the maps say it too. They must agree, and each spot has its drone.
#[test]
fn every_dig_spot_is_on_the_map_with_its_own_drone() {
    let map = shared::map::load_maps(&root(), &CONTENT.defs).ok().unwrap();
    let mut numbers = Vec::new();
    for key in [KIOSK, "object.dig_office", "object.dig_server_room"] {
        let (first, mut listed) = places(key);
        for (number, &(x, y)) in (first..).zip(&listed) {
            numbers.push(number);
            let hovering = map.objects.iter().any(|o| {
                o.key == "object.survey_drone"
                    && (o.x, o.y) == (x, y)
                    && o.var.as_deref() == Some("var.dig_drone")
                    && (o.from, o.until) == (Some(number), Some(number + 1))
            });
            assert!(hovering, "no drone {number} over {key} at {x}, {y}");
        }
        let mut placed: Vec<_> = map
            .objects
            .iter()
            .filter(|o| o.key == key)
            .map(|o| (o.x, o.y))
            .collect();
        listed.sort_unstable();
        placed.sort_unstable();
        assert_eq!(placed, listed, "{key}");
    }
    let drones = map
        .objects
        .iter()
        .filter(|o| o.key == "object.survey_drone");
    assert_eq!(drones.count(), numbers.len());
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(numbers.len(), 9, "every spot has a number of its own");
}

#[test]
fn digging_uncovers_a_broken_find_with_materials_on_the_way() {
    let (mut w, c, player) = world(&[("item.site_brush", 1)]);
    let (_, spots) = places(KIOSK);
    click(&mut w, c, KIOSK, spots[0]);
    let out = w.step(TURN * 40);
    let said = texts(&out, c);
    let lifted = said
        .iter()
        .filter(|t| t.starts_with("You lift out"))
        .count();
    let finds =
        held(&w, c, id("item.cracked_handset")) + held(&w, c, id("item.jammed_ticket_printer"));
    assert!(
        (4..=8).contains(&finds),
        "{finds} finds in 40 turns: {said:?}"
    );
    assert_eq!(lifted, finds);
    assert!(held(&w, c, id("item.plastic_offcut")) >= 8, "{said:?}");
    let stat = w.world.stats.id("stat.excavation").unwrap();
    assert!(w.world.level(player, stat) >= 2, "each turn teaches");
}

#[test]
fn the_drone_goes_to_another_spot_and_digging_under_it_is_better() {
    let (mut w, c, player) = world(&[("item.site_brush", 1)]);
    let (first, spots) = places(KIOSK);
    let last = first + i32::try_from(spots.len()).unwrap();
    click(&mut w, c, KIOSK, spots[0]);
    while drone(&w.world, player) == 0 {
        w.step(1);
        assert!(w.world.tick < 400, "the drone never went up");
    }
    let went = drone(&w.world, player);
    assert!(
        (first + 1..last).contains(&went),
        "not over where I already am: {went}"
    );

    // Following it, turn by turn, raises the signal; staying away from it lets the signal fall.
    let signal = |w: &TestWorld| w.world.var(player, id("var.dig_signal"), 0);
    let mut best = 0;
    for _ in 0..60 {
        let over = usize::try_from(drone(&w.world, player) - first).unwrap();
        click(&mut w, c, KIOSK, spots[over]);
        w.step(TURN * 2);
        best = best.max(signal(&w));
        // Well before the pack is full, which would stop the digging.
        if best >= 40 {
            break;
        }
    }
    assert!(best >= 40, "{best}");
    for _ in 0..5 {
        let over = usize::try_from(drone(&w.world, player) - first).unwrap();
        let away = spots[(over + 1) % spots.len()];
        click(&mut w, c, KIOSK, away);
        w.step(TURN * 2);
    }
    assert_eq!(signal(&w), 0);
}

/// The better tool needs no brush beside it.
#[test]
fn a_pick_uncovers_more_a_turn_than_a_brush() {
    let after_a_turn = |tool: &str| {
        let (mut w, c, player) = world(&[(tool, 1)]);
        let progress = id("var.dig_kiosk");
        click(&mut w, c, KIOSK, places(KIOSK).1[0]);
        while w.world.var(player, progress, 0) == 0 {
            w.step(1);
            assert!(w.world.tick < 400, "{tool} does not dig");
        }
        w.world.var(player, progress, 0)
    };
    assert_eq!(after_a_turn("item.site_brush"), 10);
    assert_eq!(after_a_turn("item.site_pick"), 15);
    assert_eq!(after_a_turn("item.survey_pick"), 20);
}

#[test]
fn nothing_uncovered_is_lost_to_a_full_pack() {
    // The brush, then 27 things that do not stack: no room at all.
    let mut items = vec![("item.site_brush", 1)];
    items.extend([("item.shiv", 1); 27]);
    let (mut w, c, player) = world(&items);
    let progress = id("var.dig_kiosk");
    w.world.set_var(player, progress, 59, 0);
    let (_, spots) = places(KIOSK);
    click(&mut w, c, KIOSK, spots[0]);
    let out = w.step(TURN * 6);
    assert!(texts(&out, c).contains(&"Your inventory is full.".to_string()));
    assert_eq!(w.world.var(player, progress, 0), 59, "still as far along");
}

#[test]
fn no_brush_and_too_low_a_level_are_refused() {
    let (mut w, c, _) = world(&[]);
    click(&mut w, c, KIOSK, places(KIOSK).1[0]);
    let said = texts(&w.step(TURN * 6), c);
    assert_eq!(said, ["You need a site brush."]);
    // Level 5, from where a new character stands.
    w.tele(c, -13, 14);
    click(
        &mut w,
        c,
        "object.dig_office",
        places("object.dig_office").1[1],
    );
    let said = texts(&w.step(TURN * 6), c);
    assert_eq!(said, ["You need an Excavation level of 5 to do that."]);
}

#[test]
fn the_sieve_turns_ten_spoil_into_one_material_you_are_ready_for() {
    let (mut w, c, _) = world(&[("item.spoil", 34)]);
    let map = shared::map::load_maps(&root(), &CONTENT.defs).ok().unwrap();
    let sieve = map.objects.iter().find(|o| o.key == "object.spoil_sieve");
    let sieve = sieve.unwrap();
    click(&mut w, c, "object.spoil_sieve", (sieve.x, sieve.y));
    w.step(200);
    let stacks = w.world.inventory(w.world.player_for(c).unwrap());
    let count = |key: &str| -> u32 {
        let of = stacks.iter().filter(|s| s.item == id(key));
        of.map(|s| s.count).sum()
    };
    assert_eq!(count("item.spoil"), 4);
    assert_eq!(
        count("item.plastic_offcut"),
        3,
        "all a beginner can tell apart"
    );
    assert_eq!(count("item.circuit_shard") + count("item.glass_lens"), 0);
}

// ---- collectors ----

/// The shipped world with one collector left in it, and someone beside them carrying `items`.
fn beside(collector: &str, items: &[(&str, u32)]) -> (TestWorld, ConnId, PlayerId) {
    let map = shared::map::load_maps(&root(), &CONTENT.defs).ok().unwrap();
    let mut scene = Scene::new(&CONTENT, &map);
    let name = &CONTENT.defs.npcs[collector].name;
    scene.npcs.retain(|n| n.name == *name);
    assert_eq!(scene.npcs.len(), 1, "{collector} is placed once");
    let cfg = WorldConfig {
        autosave_ticks: 0,
        spawn: map.spawn,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    let host = ScriptHost::load(&read_sources(&root()).unwrap(), &CONTENT).unwrap();
    w.world.set_scripts_quietly(host, None);
    let slots: Vec<(u8, u32, u32)> = (0..)
        .zip(items)
        .map(|(slot, &(key, n))| (slot, id(key), n))
        .collect();
    let npc = map.npcs.iter().find(|n| n.key == collector).unwrap();
    let c = w.join_carrying(TileCoord::new(npc.x, npc.y + 1, 0), &slots);
    w.step(1);
    let player = w.world.player_for(c).unwrap();
    (w, c, player)
}

/// Talks to the only NPC there is, picking the choice that starts with each of `picks` in turn and going on past every
/// line. Returns the messages heard.
fn talk(w: &mut TestWorld, c: ConnId, picks: &[&str]) -> Vec<String> {
    let entity = *w.world.npcs.keys().next().unwrap();
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity,
            option: 0,
            run: false,
        },
    );
    let mut picks = picks.iter();
    let mut said = Vec::new();
    for _ in 0..30 {
        let out = w.step(3);
        said.extend(texts(&out, c));
        for msg in out.into_iter().filter(|o| o.conn == c).map(|o| o.msg) {
            match msg {
                ServerMessage::DialogueSay { seq, .. } => {
                    w.send(c, ClientMessage::DialogueContinue { seq });
                }
                ServerMessage::DialogueChoices { seq, options, .. } => {
                    let Some(pick) = picks.next() else {
                        return said;
                    };
                    let at = options.iter().position(|o| o.text.starts_with(pick));
                    let at = at.unwrap_or_else(|| panic!("no {pick:?} in {options:?}"));
                    let option = u8::try_from(at).unwrap();
                    w.send(c, ClientMessage::DialogueChoose { seq, option });
                }
                ServerMessage::DialogueClosed => {
                    assert_eq!(picks.len(), 0, "closed before every choice was made");
                    return said;
                }
                _ => {}
            }
        }
    }
    panic!("the conversation never ended: {said:?}");
}

fn count(w: &TestWorld, player: PlayerId, key: &str) -> u32 {
    let stacks = w.world.inventory(player);
    let of = stacks.iter().filter(|s| s.item == id(key));
    of.map(|s| s.count).sum()
}

const WEN: &str = "npc.collector_wen";
const CHIT: &str = "item.finders_chit";

#[test]
fn a_set_is_paid_piece_by_piece_once_each_and_then_starts_again() {
    let (mut w, c, player) = beside(
        WEN,
        &[("item.working_handset", 1), ("item.working_handset", 1)],
    );
    talk(
        &mut w,
        c,
        &["Closing Time (0 of 2)", "Hand over a working handset. (1"],
    );
    assert_eq!(count(&w, player, CHIT), 1);
    assert_eq!(
        count(&w, player, "item.working_handset"),
        1,
        "one is wanted"
    );

    // The second handset is not wanted while the printer is missing.
    let said = talk(&mut w, c, &["Closing Time (1 of 2)"]);
    assert_eq!(said, ["Closing Time still wants a working ticket printer."]);
    assert_eq!(count(&w, player, CHIT), 1);

    w.world.set_var(player, id("var.set_counter"), 2, 0);
    talk(
        &mut w,
        c,
        &["Closing Time (1 of 2)", "Hand over a working handset. (4"],
    );
    assert_eq!(count(&w, player, CHIT), 5, "the piece and the bonus");
    assert_eq!(count(&w, player, "item.working_handset"), 0);
    talk(&mut w, c, &["Closing Time (0 of 2)"]);
}

#[test]
fn a_whole_set_at_once_pays_everything_in_a_full_pack() {
    let mut items = vec![
        ("item.restored_memory_core", 1),
        ("item.running_cooling_fan", 1),
    ];
    items.extend([("item.shiv", 1); 26]);
    let (mut w, c, player) = beside("npc.collector_idris", &items);
    // Changing your mind costs nothing.
    talk(&mut w, c, &["Still Running (0 of 2)", "Not yet."]);
    assert_eq!(count(&w, player, "item.running_cooling_fan"), 1);
    assert_eq!(count(&w, player, CHIT), 0);

    talk(
        &mut w,
        c,
        &[
            "Still Running (0 of 2)",
            "Hand over a restored memory core and",
        ],
    );
    assert_eq!(count(&w, player, CHIT), 25);
    assert_eq!(count(&w, player, "item.restored_memory_core"), 0);
    assert_eq!(count(&w, player, "item.running_cooling_fan"), 0);
    let stat = w.world.stats.id("stat.excavation").unwrap();
    assert!(w.world.level(player, stat) >= 5, "500 XP");
}

#[test]
fn an_upgrade_is_paid_for_once_and_only_with_enough() {
    let steady = id("var.dig_steady");
    let (mut w, c, player) = beside(WEN, &[(CHIT, 20)]);
    talk(&mut w, c, &["What do chits buy", "Better receiver"]);
    assert_eq!(count(&w, player, CHIT), 20, "it costs 30");
    assert_eq!(w.world.var(player, id("var.dig_receiver"), 0), 0);
    talk(&mut w, c, &["What do chits buy", "Steady the drone"]);
    assert_eq!(count(&w, player, CHIT), 5);
    assert_eq!(w.world.var(player, steady, 0), 1);
}

#[test]
fn the_survey_pick_needs_room() {
    let mut items = vec![(CHIT, 61)];
    items.extend([("item.shiv", 1); 27]);
    let (mut w, c, player) = beside(WEN, &items);
    talk(&mut w, c, &["What do chits buy", "Survey pick"]);
    assert_eq!(count(&w, player, CHIT), 61, "nothing taken without room");

    let (mut w, c, player) = beside(WEN, &[(CHIT, 61)]);
    talk(&mut w, c, &["What do chits buy", "Survey pick"]);
    assert_eq!(count(&w, player, CHIT), 1);
    assert_eq!(count(&w, player, "item.survey_pick"), 1);
}
