//! "Appears when": things and people that are only there at some stages of a player's progress. Maps are read from files
//! as the server reads them, with the shipped definitions; `var.crossing` stands in for progress.

use super::player::ConnId;
use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource};
use shared::content::Content;
use shared::map::{WorldMap, load_maps};
use shared::protocol::{ClientMessage, ServerMessage};
use std::path::PathBuf;
use std::sync::LazyLock;

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    Content::load(&root).unwrap()
});

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn id_of(key: &str) -> u32 {
    CONTENT.ids.id(key).unwrap()
}

/// `[[<kind>]]` of `key` at a tile while `var.crossing` is in `from..until`.
fn entry(
    kind: &str,
    key: &str,
    (x, y): (i32, i32),
    from: Option<i32>,
    until: Option<i32>,
) -> String {
    let bound = |name, n: Option<i32>| n.map_or(String::new(), |n| format!("{name} = {n}\n"));
    let rot = if kind == "object" { "rot = 0\n" } else { "" };
    format!(
        "[[{kind}]]\nkey = \"{kind}.{key}\"\nx = {x}\ny = {y}\n{rot}var = \"var.crossing\"\n{}{}",
        bound("from", from),
        bound("until", until)
    )
}

/// A corridor one tile wide along y = 20 from x 10 to 40, with a yard of 12 by 12 round its east end.
fn map(entries: &str) -> WorldMap {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("maps")).unwrap();
    let open = |x: i32, y: i32| {
        y == 20 && (10..=40).contains(&x) || (41..53).contains(&x) && (14..26).contains(&y)
    };
    let rows: Vec<String> = (0..64)
        .rev()
        .map(|y| {
            (0..64)
                .map(|x| if open(x, y) { 'd' } else { '.' })
                .collect()
        })
        .map(|row: String| format!("  \"{row}\",\n"))
        .collect();
    let text = format!(
        "version = 2\nsquare = {{ x = 0, y = 0 }}\nspawn = {{ x = 11, y = 20 }}\n{entries}\n[ground]\nrows = [\n{}]\n",
        rows.concat()
    );
    std::fs::write(dir.path().join("maps/0_0.toml"), text).unwrap();
    load_maps(dir.path(), &CONTENT.defs).unwrap_or_else(|e| panic!("{e:?}"))
}

fn settings(map: &WorldMap) -> WorldConfig {
    WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: map.spawn,
        ..WorldConfig::default()
    }
}

fn world(entries: &str) -> TestWorld {
    let map = map(entries);
    let scene = Scene::new(&CONTENT, &map);
    TestWorld::with_scene(settings(&map), map.collision, scene)
}

fn reach_stage(w: &mut TestWorld, c: ConnId, stage: i32) {
    let id = w.world.player_for(c).unwrap();
    w.world.set_var(id, id_of("var.crossing"), stage, 0);
}

fn walk(w: &mut TestWorld, c: ConnId, x: i32, y: i32) -> Vec<Outbound> {
    w.send(c, ClientMessage::WalkTo { x, y, run: true });
    w.beats(30)
}

fn npc_id(w: &TestWorld) -> u32 {
    *w.world.npcs.keys().next().unwrap()
}

/// The entities `c` was told have come into view and gone out of it.
fn seen(out: &[Outbound], c: ConnId) -> (Vec<u32>, Vec<u32>) {
    let mut all = (Vec::new(), Vec::new());
    for o in out.iter().filter(|o| o.conn == c) {
        if let ServerMessage::Visibility { entered, left, .. } = &o.msg {
            all.0.extend(entered.iter().map(|e| e.id));
            all.1.extend(left);
        }
    }
    all
}

#[test]
fn each_player_is_stopped_by_what_is_there_for_them() {
    let mut w = world(&entry("object", "crate", (15, 20), None, Some(2)));
    let (early, late) = (w.join(), w.join());
    w.step(1);
    reach_stage(&mut w, late, 2);
    w.step(1);
    walk(&mut w, early, 20, 20);
    walk(&mut w, late, 20, 20);
    assert_eq!(w.pos(early), t(14, 20), "the crate is still there for them");
    assert_eq!(w.pos(late), t(20, 20));
}

#[test]
fn a_saved_stage_counts_from_the_first_tick() {
    let mut w = world(&entry("object", "crate", (15, 20), None, Some(2)));
    let at = |c| t(c, 20);
    let on_it = w.join_with("Late", at(15), |p| {
        p.vars = vec![(id_of("var.crossing"), 2)];
    });
    let in_it = w.join_as("Early", at(15));
    w.step(1);
    assert_eq!(w.pos(on_it), at(15));
    assert_eq!(
        w.pos(in_it),
        at(11),
        "saved inside the crate: back to the spawn"
    );
}

#[test]
fn a_way_that_closes_stops_the_walk_and_moves_whoever_stands_there() {
    let mut w = world(&entry("object", "crate", (15, 20), Some(1), None));
    let (walker, stander) = (w.join(), w.join());
    w.step(1);
    walk(&mut w, stander, 15, 20);
    w.send(
        walker,
        ClientMessage::WalkTo {
            x: 20,
            y: 20,
            run: false,
        },
    );
    w.step(2);
    reach_stage(&mut w, walker, 1);
    reach_stage(&mut w, stander, 1);
    let out = w.beats(12);
    assert!(
        w.pos(walker).x < 15,
        "walked through it: {:?}",
        w.pos(walker)
    );
    assert_ne!(w.pos(stander), t(15, 20));
    let moved =
        |o: &Outbound| o.conn == stander && matches!(o.msg, ServerMessage::Teleported { .. });
    assert_eq!(out.iter().filter(|o| moved(o)).count(), 1);
}

#[test]
fn a_thing_can_only_be_used_while_it_is_there() {
    let mut w = world(&entry("object", "cookfire", (45, 20), Some(1), Some(3)));
    let c = w.join_as("Cook", t(42, 20));
    w.step(1);
    let mut cook = |stage| {
        reach_stage(&mut w, c, stage);
        let id = w.world.player_for(c).unwrap();
        w.world.teleport(id, t(42, 20));
        w.step(1);
        let msg = ClientMessage::InteractObject {
            object: id_of("object.cookfire"),
            x: 45,
            y: 20,
            option: 0,
            run: true,
        };
        w.send(c, msg);
        w.step(1);
        let going = w.world.players[&id].pending.is_some();
        w.beats(8);
        going
    };
    assert_eq!([0, 1, 2, 3].map(&mut cook), [false, true, true, false]);
}

#[test]
fn the_same_thing_may_stand_there_turned_another_way_later() {
    let bench = |rot, from, until| {
        let upright = entry("object", "workbench", (46, 20), from, until);
        upright.replace("rot = 0", &format!("rot = {rot}"))
    };
    let mut w = world(&(bench(0, None, Some(1)) + &bench(1, Some(1), None)));
    let c = w.join_as("Maker", t(46, 21));
    w.step(1);
    // Turned a quarter it lies along the column north of its anchor, which is where they stand.
    assert_eq!(w.pos(c), t(46, 21));
    reach_stage(&mut w, c, 1);
    w.step(1);
    assert_ne!(w.pos(c), t(46, 21));
    let id = w.world.player_for(c).unwrap();
    let key = (id_of("object.workbench"), 46, 20, 0);
    assert_eq!(w.world.object_for(id, key).unwrap().rot, 1);
}

#[test]
fn someone_who_moves_in_is_seen_only_by_those_who_got_that_far() {
    let mut w = world(&entry("npc", "clinic_medic", (45, 20), Some(1), Some(3)));
    let (early, late) = (w.join_as("A", t(43, 20)), w.join_as("B", t(43, 21)));
    let first = w.step(1);
    let mara = npc_id(&w);
    assert!(!seen(&first, early).0.contains(&mara));
    reach_stage(&mut w, late, 1);
    let out = w.step(1);
    assert!(seen(&out, late).0.contains(&mara));
    assert!(!seen(&out, early).0.contains(&mara));

    let talk = ClientMessage::InteractNpc {
        entity: mara,
        option: 0,
        run: true,
    };
    w.send(early, talk);
    w.step(1);
    let id = w.world.player_for(early).unwrap();
    assert!(w.world.players[&id].pending.is_none(), "spoke to nobody");

    reach_stage(&mut w, late, 3);
    assert!(seen(&w.step(1), late).1.contains(&mara), "she has moved on");
}

#[test]
fn a_creature_leaves_alone_those_it_is_not_there_for() {
    let mut w = world(&entry("npc", "feral_dog", (46, 20), Some(1), None));
    let (early, late) = (w.join_as("A", t(44, 20)), w.join_as("B", t(44, 22)));
    w.step(1);
    let dog = npc_id(&w);
    w.beats(10);
    assert_eq!(w.world.npcs[&dog].creature.target, None);
    reach_stage(&mut w, late, 1);
    w.beats(3);
    let target = w.world.player_for(late).unwrap();
    assert_eq!(w.world.npcs[&dog].creature.target, Some(target.0));

    // The fight is over for both as soon as it is gone.
    w.send(
        late,
        ClientMessage::InteractNpc {
            entity: dog,
            option: 0,
            run: true,
        },
    );
    w.beats(2);
    reach_stage(&mut w, late, 0);
    w.beats(2);
    assert_eq!(w.world.npcs[&dog].creature.target, None);
    assert_eq!(w.world.players[&target].creature.target, None);
    let _ = early;
}

#[test]
fn someone_who_moves_in_walks_where_the_rubble_was() {
    let rubble = entry("object", "crate", (45, 20), None, Some(1));
    let route =
        entry("npc", "clinic_medic", (44, 20), Some(1), None) + "route = [[45, 20], [46, 20]]\n";
    let mut w = world(&(rubble + &route));
    let _c = w.join();
    w.step(1);
    let mara = npc_id(&w);
    let mut places = BTreeSet::new();
    for _ in 0..600 {
        w.step(1);
        places.insert(w.world.npc_pos(mara).unwrap());
    }
    assert!(places.contains(&t(45, 20)), "{places:?}");
}

#[test]
fn nobody_wakes_at_a_clinic_that_is_not_there_for_them() {
    let medic = entry("npc", "clinic_medic", (45, 20), Some(1), None);
    let map = map(&medic);
    let scene = Scene::new(&CONTENT, &map);
    let cfg = WorldConfig {
        clinics: vec![t(45, 20)],
        ..settings(&map)
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    let (early, late) = (w.join_as("A", t(43, 20)), w.join_as("B", t(43, 21)));
    w.step(1);
    reach_stage(&mut w, late, 1);
    w.step(1);
    for (c, place) in [(early, t(11, 20)), (late, t(45, 20))] {
        let id = w.world.player_for(c).unwrap();
        w.world.knock_out(id);
        assert_eq!(w.pos(c), place);
    }
}

#[test]
fn a_cache_is_not_buried_under_what_has_been_built() {
    let mut w = world(&entry("object", "crate", (45, 20), Some(1), None));
    let c = w.join_as("A", t(45, 20));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.send(
        c,
        ClientMessage::Say {
            text: "::item scrap_steel 3".into(),
        },
    );
    w.step(1);
    w.world.knock_out(id);
    let cache = |w: &TestWorld| w.world.players[&id].cache.as_ref().map(|c| c.position);
    assert_eq!(cache(&w), Some(t(45, 20)));
    reach_stage(&mut w, c, 1);
    w.step(1);
    assert_ne!(cache(&w), Some(t(45, 20)));
    assert!(cache(&w).is_some());
}

#[test]
fn new_maps_under_a_running_world_keep_each_player_at_their_stage() {
    let mut w = world("");
    let (early, late) = (w.join(), w.join());
    w.step(1);
    reach_stage(&mut w, late, 2);
    w.step(1);
    let next = map(&entry("object", "crate", (15, 20), None, Some(2)));
    let scene = Scene::new(&CONTENT, &next);
    let cfg = settings(&next);
    w.world.apply_maps(next.collision, scene, cfg);
    walk(&mut w, early, 20, 20);
    walk(&mut w, late, 20, 20);
    assert_eq!((w.pos(early), w.pos(late)), (t(14, 20), t(20, 20)));
}

#[test]
fn a_conversation_is_not_cut_short_by_what_it_builds() {
    let medic =
        entry("npc", "clinic_medic", (46, 20), None, None).replace("var = \"var.crossing\"\n", "");
    let mut w = world(&(entry("object", "crate", (45, 20), Some(1), None) + &medic));
    let source = ScriptSource {
        name: "t".into(),
        code: "on_npc('npc.clinic_medic', 'Talk to', function() set_var('var.crossing', 1) say('Mind your feet.') say('There.') end)".into(),
    };
    w.world
        .set_scripts(ScriptHost::load(&[source], &CONTENT).unwrap());
    let c = w.join_as("A", t(45, 20));
    w.step(1);
    let entity = npc_id(&w);
    w.send(
        c,
        ClientMessage::InteractNpc {
            entity,
            option: 0,
            run: true,
        },
    );
    w.step(3);
    let id = w.world.player_for(c).unwrap();
    assert!(w.world.talks.contains_key(&id), "the talk ended");
    assert_eq!(w.pos(c), t(45, 20));
    w.send(
        c,
        ClientMessage::WalkTo {
            x: 44,
            y: 20,
            run: true,
        },
    );
    w.step(8);
    assert_eq!(w.pos(c), t(44, 20), "they can step out of it");
}

#[test]
fn a_world_with_nothing_conditional_shares_one_map() {
    let mut w = world("");
    let c = w.join();
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    assert!(w.world.players[&id].stage.map.is_none());
}

#[test]
fn players_at_the_same_stage_share_a_map() {
    let mut w = world(&entry("object", "crate", (15, 20), None, Some(2)));
    let (a, b, c) = (w.join(), w.join(), w.join());
    w.step(1);
    reach_stage(&mut w, c, 2);
    w.step(1);
    let map_of = |w: &TestWorld, c| {
        let id = w.world.player_for(c).unwrap();
        w.world.players[&id].stage.map.clone().unwrap()
    };
    assert!(std::sync::Arc::ptr_eq(&map_of(&w, a), &map_of(&w, b)));
    assert!(!std::sync::Arc::ptr_eq(&map_of(&w, a), &map_of(&w, c)));
}
