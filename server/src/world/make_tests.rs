#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, Recipe, Scene, SceneObject, Unlock};
use super::skills_tests::changed;
use super::work_fixture::{id_of, shipped};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, ServerMessage, UseTarget};
use shared::reach::Footprint;
use shared::stats::StatId;
use shared::xp::xp_for_level;

// Content ids, so that the scripts know these things; `world` checks them against the content.
pub(super) const SCRAP: u32 = 2;
pub(super) const WIRE: u32 = 4;
pub(super) const SHIV: u32 = 25;
const TRAP: u32 = 15;
pub(super) const RAW: u32 = 18;
pub(super) const COOKED: u32 = 23;
pub(super) const BURNT: u32 = 21;
const JUNK: u32 = 8;
pub(super) const BENCH: u32 = 21;
pub(super) const FIRE: u32 = 17;
/// Recipes.
pub(super) const MAKE_SHIV: u32 = 5;
const MAKE_TRAP: u32 = 4;
pub(super) const COOK: u32 = 2;

pub(super) const FABRICATE: u32 = 4 * TICKS_PER_BEAT as u32;
pub(super) const COOKING: u32 = 3 * TICKS_PER_BEAT as u32;
pub(super) const ALL: u32 = u32::MAX;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// A bench east of (32, 32) and a fire west of it. Fish burns `burn` percent of the time at level 1, never from 11.
pub(super) fn world(burn: u8) -> TestWorld {
    let item = |name: &str| ItemInfo {
        name: name.into(),
        stackable: false,
        weight_g: 100,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    for (key, id) in [
        ("item.scrap_steel", SCRAP),
        ("item.copper_wire", WIRE),
        ("item.shiv", SHIV),
        ("item.eel_trap", TRAP),
        ("item.raw_eel", RAW),
        ("item.cooked_eel", COOKED),
        ("item.burnt_fish", BURNT),
        ("item.rag", JUNK),
        ("object.workbench", BENCH),
        ("object.cookfire", FIRE),
        ("recipe.shiv", MAKE_SHIV),
        ("recipe.eel_trap", MAKE_TRAP),
        ("recipe.cooked_eel", COOK),
    ] {
        assert_eq!(id_of(key), id, "{key}");
    }
    let station = |x, option: &str| SceneObject {
        when: None,
        also: Vec::new(),
        footprint: Footprint {
            x,
            y: 32,
            width: 1,
            length: 1,
            plane: 0,
        },
        rot: 0,
        standable: false,
        options: vec![option.into()],
        work: None,
    };
    let recipe = |key: &str, option: &str, station, inputs: &[(u32, u32)]| Recipe {
        key: key.into(),
        option: option.into(),
        station,
        inputs: inputs.to_vec(),
    };
    let scene = Scene {
        items: [
            (SCRAP, item("scrap_steel")),
            (WIRE, item("copper_wire")),
            (SHIV, item("shiv")),
            (TRAP, item("eel_trap")),
            (RAW, item("raw_eel")),
            (COOKED, item("cooked_eel")),
            (BURNT, item("burnt_fish")),
            (JUNK, item("junk")),
        ]
        .into(),
        objects: [
            ((BENCH, 33, 32, 0), station(33, "Fabricate")),
            ((FIRE, 31, 32, 0), station(31, "Cook")),
        ]
        .into(),
        recipes: [
            (
                MAKE_SHIV,
                recipe("recipe.shiv", "Fabricate", BENCH, &[(SCRAP, 1)]),
            ),
            (
                MAKE_TRAP,
                recipe(
                    "recipe.eel_trap",
                    "Fabricate",
                    BENCH,
                    &[(SCRAP, 1), (WIRE, 3)],
                ),
            ),
            (COOK, recipe("recipe.cooked_eel", "Cook", FIRE, &[(RAW, 1)])),
        ]
        .into(),
        unlocks: vec![Unlock {
            stat: StatId::FABRICATION,
            level: 5,
            name: "eel trap".into(),
        }],
        ..Scene::default()
    };
    let mut map = open_map();
    map.add(t(33, 32), CollisionFlags::BLOCKED);
    map.add(t(31, 32), CollisionFlags::BLOCKED);
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let data = |stat: &str, level: u8, station: &str, inputs: &str, output: &str, more: &str| {
        format!(
            "stat = \"{stat}\"\nlevel = {level}\nxp = 15\nstation = \"{station}\"\n\
             inputs = {{ {inputs} }}\noutput = \"{output}\"\n{more}"
        )
    };
    let burns = format!("burns = {{ item = \"item.burnt_fish\", chance = {burn}, stops = 11 }}");
    let scripts = shipped(&[
        (
            "recipe.shiv",
            data(
                "stat.fabrication",
                1,
                "object.workbench",
                "\"item.scrap_steel\" = 1",
                "item.shiv",
                "",
            ),
        ),
        (
            "recipe.eel_trap",
            data(
                "stat.fabrication",
                5,
                "object.workbench",
                "\"item.scrap_steel\" = 1, \"item.copper_wire\" = 3",
                "item.eel_trap",
                "",
            ),
        ),
        (
            "recipe.cooked_eel",
            data(
                "stat.cooking",
                1,
                "object.cookfire",
                "\"item.raw_eel\" = 1",
                "item.cooked_eel",
                &burns,
            ),
        ),
    ]);
    w.world.set_scripts_quietly(scripts, None);
    w
}

/// A player between the two, carrying one of each listed item per slot.
pub(super) fn carrying(w: &mut TestWorld, items: &[u32]) -> ConnId {
    let slots: Vec<(u8, u32, u32)> = (0..).zip(items).map(|(s, &i)| (s, i, 1)).collect();
    let c = w.join_carrying(t(32, 32), &slots);
    w.step(1);
    c
}

fn at_station(object: u32) -> ClientMessage {
    ClientMessage::InteractObject {
        object,
        x: if object == BENCH { 33 } else { 31 },
        y: 32,
        option: 0,
        run: false,
    }
}

/// Open the station's window.
pub(super) fn open(w: &mut TestWorld, conn: ConnId, object: u32) -> Vec<Outbound> {
    w.send(conn, at_station(object));
    w.step(1)
}

pub(super) fn make(w: &mut TestWorld, conn: ConnId, recipe: u32, amount: u32) -> Vec<Outbound> {
    w.send(conn, ClientMessage::Make { recipe, amount });
    w.step(1)
}

pub(super) fn held(w: &TestWorld, conn: ConnId, item: u32) -> usize {
    let id = w.world.player_for(conn).unwrap();
    let inventory = w.world.inventory(id);
    inventory.iter().filter(|s| s.item == item).count()
}

pub(super) fn texts(out: &[Outbound], conn: ConnId) -> Vec<String> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The window messages `conn` got: the station opened, or `None` for closed.
fn windows(out: &[Outbound], conn: ConnId) -> Vec<Option<u32>> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::MakeOpened { station } => Some(Some(station)),
            ServerMessage::MakeClosed => Some(None),
            _ => None,
        })
        .collect()
}

fn working(out: &[Outbound], conn: ConnId) -> Vec<Option<TileCoord>> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::Working { at, .. } => Some(at),
            _ => None,
        })
        .collect()
}

#[test]
fn the_option_opens_the_window_and_walking_closes_it() {
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP]);
    let out = open(&mut w, c, BENCH);
    assert_eq!(windows(&out, c), [Some(BENCH)]);
    assert_eq!(texts(&out, c), Vec::<String>::new());
    w.walk(c, 32, 35, false);
    assert_eq!(windows(&w.step(1), c), [None]);
    let out = make(&mut w, c, MAKE_SHIV, 1);
    assert_eq!((windows(&out, c), working(&out, c)), (vec![], vec![]));
}

#[test]
fn using_an_ingredient_opens_it_and_using_anything_else_does_not() {
    let mut w = world(0);
    let c = carrying(&mut w, &[JUNK, WIRE]);
    let use_on_bench = |slot| ClientMessage::UseItem {
        slot,
        on: UseTarget::Object {
            object: BENCH,
            x: 33,
            y: 32,
        },
        run: false,
    };
    w.send(c, use_on_bench(0));
    let out = w.step(1);
    assert_eq!(texts(&out, c), ["Nothing interesting happens."]);
    assert_eq!(windows(&out, c), []);
    w.send(c, use_on_bench(1));
    assert_eq!(windows(&w.step(1), c), [Some(BENCH)]);
}

#[test]
fn choosing_closes_the_window_and_one_is_made_each_turn_up_to_the_amount() {
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP, SCRAP, SCRAP]);
    open(&mut w, c, BENCH);
    w.world.drain_saves();
    let out = make(&mut w, c, MAKE_SHIV, 2);
    assert_eq!(windows(&out, c), [None]);
    assert_eq!(texts(&out, c), ["You start fabricating."]);
    assert_eq!(working(&out, c), [Some(t(33, 32))]);
    w.step(FABRICATE - 1);
    assert_eq!(held(&w, c, SHIV), 0, "not before the turn is up");
    let out = w.step(1);
    assert_eq!((held(&w, c, SHIV), held(&w, c, SCRAP)), (1, 2));
    assert_eq!(texts(&out, c), ["You make a shiv."]);
    let save = w.world.drain_saves().pop().unwrap();
    assert_eq!(changed(&save.snapshot().skills), [(1, 15)]);
    let lines: Vec<_> = save
        .audit
        .iter()
        .map(|a| (a.item, a.count, a.reason))
        .collect();
    assert_eq!(lines, [(SCRAP, -1, "craft"), (SHIV, 1, "craft")]);
    let out = w.step(FABRICATE);
    assert_eq!((held(&w, c, SHIV), held(&w, c, SCRAP)), (2, 1));
    assert_eq!(working(&out, c), [None]);
    w.step(2 * FABRICATE);
    assert_eq!(held(&w, c, SHIV), 2, "no more than asked");
}

#[test]
fn running_out_stops_it_and_says_so_only_if_a_number_was_asked_for() {
    for (amount, said) in [
        (ALL, vec!["You make a shiv."]),
        (
            5,
            vec!["You make a shiv.", "You don't have what you need for that."],
        ),
    ] {
        let mut w = world(0);
        let c = carrying(&mut w, &[SCRAP]);
        open(&mut w, c, BENCH);
        make(&mut w, c, MAKE_SHIV, amount);
        let out = w.step(FABRICATE);
        assert_eq!(texts(&out, c), said);
        assert_eq!(working(&out, c), [None]);
    }
}

#[test]
fn dropping_an_ingredient_stops_it_at_the_next_turn() {
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP]);
    open(&mut w, c, BENCH);
    make(&mut w, c, MAKE_SHIV, 1);
    w.send(c, ClientMessage::DropItem { slot: 0 });
    let out = w.step(FABRICATE);
    assert_eq!(texts(&out, c), ["You don't have what you need for that."]);
    assert_eq!((held(&w, c, SHIV), working(&out, c)), (0, vec![None]));
}

#[test]
fn a_refused_recipe_takes_nothing_and_leaves_the_window_open() {
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP, WIRE]);
    open(&mut w, c, BENCH);
    let out = make(&mut w, c, MAKE_TRAP, 1);
    assert_eq!(
        texts(&out, c),
        ["You need a Fabrication level of 5 to do that."]
    );
    assert_eq!((windows(&out, c), working(&out, c)), (vec![], vec![]));

    // Nonsense: a recipe of another station, none at all, and none of it.
    for (recipe, amount) in [(COOK, 1), (999, 1), (MAKE_SHIV, 0)] {
        let out = make(&mut w, c, recipe, amount);
        assert_eq!((texts(&out, c), windows(&out, c)), (vec![], vec![]));
    }
    w.step(2 * FABRICATE);
    assert_eq!((held(&w, c, SCRAP), held(&w, c, WIRE)), (1, 1));

    let mut w = world(0);
    let c = w.join_with_skills(&[(1, xp_for_level(5))]);
    w.step(1);
    open(&mut w, c, BENCH);
    let out = make(&mut w, c, MAKE_TRAP, 1);
    assert_eq!(texts(&out, c), ["You don't have what you need for that."]);
}

#[test]
fn a_recipe_takes_every_ingredient_in_the_count_it_asks_for() {
    let mut w = world(0);
    let c = w.join_with_skills(&[(1, xp_for_level(5))]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let player = w.world.players.get_mut(&id).unwrap();
    for item in [SCRAP, WIRE, WIRE, JUNK, WIRE, WIRE] {
        assert!(player.inventory.add(item, 1, false));
    }
    open(&mut w, c, BENCH);
    make(&mut w, c, MAKE_TRAP, 1);
    w.step(FABRICATE);
    let left = [SCRAP, WIRE, JUNK, TRAP].map(|item| held(&w, c, item));
    assert_eq!(left, [0, 1, 1, 1]);
}

#[test]
fn cooking_takes_three_beats_and_burning_gives_the_burnt_thing_and_no_xp() {
    let mut w = world(0);
    let c = carrying(&mut w, &[RAW]);
    open(&mut w, c, FIRE);
    let out = make(&mut w, c, COOK, 1);
    assert_eq!(texts(&out, c), ["You start cooking."]);
    w.step(COOKING - 1);
    assert_eq!(held(&w, c, COOKED), 0);
    assert_eq!(texts(&w.step(1), c), ["You cook an eel."]);
    assert_eq!(held(&w, c, COOKED), 1);

    let mut w = world(100);
    let c = carrying(&mut w, &[RAW]);
    open(&mut w, c, FIRE);
    make(&mut w, c, COOK, 1);
    w.world.drain_saves();
    let out = w.step(COOKING);
    assert_eq!(texts(&out, c), ["You burn the eel."]);
    assert_eq!((held(&w, c, BURNT), held(&w, c, COOKED)), (1, 0));
    let save = w.world.drain_saves().pop().unwrap();
    assert_eq!(changed(&save.snapshot().skills), []);
    let lines: Vec<_> = save.audit.iter().map(|a| (a.item, a.count)).collect();
    assert_eq!(lines, [(RAW, -1), (BURNT, 1)]);
}

#[test]
fn burning_falls_evenly_and_stops() {
    let scripts = shipped(&[]);
    let at = |level| scripts.formula("burn_chance", &[40, 15, level, 5]).unwrap();
    assert_eq!([at(5), at(10), at(14), at(15), at(99)], [40, 20, 4, 0, 0]);

    let mut w = world(100);
    let c = w.join_with_skills(&[(3, xp_for_level(11))]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let player = w.world.players.get_mut(&id).unwrap();
    assert!(player.inventory.add(RAW, 20, false));
    open(&mut w, c, FIRE);
    make(&mut w, c, COOK, ALL);
    w.step(20 * COOKING);
    assert_eq!((held(&w, c, COOKED), held(&w, c, BURNT)), (20, 0));
}

#[test]
fn clicking_the_station_again_stops_the_work_and_reopens_the_window() {
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP, SCRAP]);
    open(&mut w, c, BENCH);
    make(&mut w, c, MAKE_SHIV, ALL);
    let out = open(&mut w, c, BENCH);
    assert_eq!(windows(&out, c), [Some(BENCH)]);
    assert_eq!(working(&out, c), [None]);
    w.step(2 * FABRICATE);
    assert_eq!(held(&w, c, SHIV), 0);
}

#[test]
fn a_closed_window_makes_nothing_and_can_be_opened_again() {
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP]);
    open(&mut w, c, BENCH);
    w.send(c, ClientMessage::MakeClose);
    assert_eq!(windows(&w.step(1), c), [], "the client closed it itself");
    make(&mut w, c, MAKE_SHIV, 1);
    w.step(FABRICATE);
    assert_eq!(held(&w, c, SHIV), 0);
    assert_eq!(windows(&open(&mut w, c, BENCH), c), [Some(BENCH)]);
}

#[test]
fn a_level_up_names_what_can_now_be_made() {
    let mut w = world(0);
    let c = w.join_with_skills(&[(1, xp_for_level(5) - 1)]);
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let player = w.world.players.get_mut(&id).unwrap();
    assert!(player.inventory.add(SCRAP, 1, false));
    open(&mut w, c, BENCH);
    make(&mut w, c, MAKE_SHIV, 1);
    let out = w.step(FABRICATE);
    assert_eq!(
        texts(&out, c)[1..],
        ["Your Fabrication level is now 5. You can now make an eel trap."]
    );
}

#[test]
fn the_same_run_burns_the_same_things() {
    let run = || {
        let mut w = world(50);
        let c = carrying(&mut w, &[RAW; 20]);
        open(&mut w, c, FIRE);
        make(&mut w, c, COOK, ALL);
        w.step(20 * COOKING);
        (held(&w, c, BURNT), w.world.digest())
    };
    let (burnt, digest) = run();
    assert!(burnt > 0 && burnt < 20, "{burnt} of 20 burnt");
    assert_eq!(run(), (burnt, digest));
}

fn use_on(slot: u8, object: u32) -> ClientMessage {
    ClientMessage::UseItem {
        slot,
        on: UseTarget::Object {
            object,
            x: if object == BENCH { 33 } else { 31 },
            y: 32,
        },
        run: false,
    }
}

#[test]
fn using_the_only_one_of_something_with_one_use_there_makes_it_at_once() {
    let mut w = world(0);
    let c = carrying(&mut w, &[RAW]);
    w.send(c, use_on(0, FIRE));
    let out = w.step(1);
    assert_eq!(windows(&out, c), []);
    assert_eq!(texts(&out, c), ["You start cooking."]);
    assert_eq!(working(&out, c), [Some(t(31, 32))]);
    w.step(COOKING - 1);
    assert_eq!(held(&w, c, COOKED), 0, "no sooner than from the window");
    let out = w.step(1);
    assert_eq!((held(&w, c, COOKED), working(&out, c)), (1, vec![None]));
}

#[test]
fn with_a_choice_to_make_using_something_still_opens_the_window() {
    // Two of it: how many is a choice.
    let mut w = world(0);
    let c = carrying(&mut w, &[RAW, RAW]);
    w.send(c, use_on(0, FIRE));
    let out = w.step(1);
    assert_eq!(
        (windows(&out, c), working(&out, c)),
        (vec![Some(FIRE)], vec![])
    );

    // Two recipes take it: which is a choice, even if only one can be made now.
    let mut w = world(0);
    let c = carrying(&mut w, &[SCRAP]);
    w.send(c, use_on(0, BENCH));
    let out = w.step(1);
    assert_eq!(
        (windows(&out, c), working(&out, c)),
        (vec![Some(BENCH)], vec![])
    );
}

#[test]
fn using_the_only_one_of_something_that_cannot_be_made_yet_just_opens_the_window() {
    let mut w = world(0);
    let hard = "stat = \"stat.cooking\"\nlevel = 50\nxp = 1\nstation = \"object.cookfire\"\n\
                inputs = { \"item.raw_eel\" = 1 }\noutput = \"item.cooked_eel\"";
    let scripts = shipped(&[("recipe.cooked_eel", hard.into())]);
    w.world.set_scripts_quietly(scripts, None);
    let c = carrying(&mut w, &[RAW]);
    w.send(c, use_on(0, FIRE));
    let out = w.step(1);
    assert_eq!(
        (windows(&out, c), texts(&out, c), working(&out, c)),
        (vec![Some(FIRE)], vec![], vec![])
    );
    // Asked for from the window, it says why.
    let out = make(&mut w, c, COOK, 1);
    assert_eq!(
        texts(&out, c),
        ["You need a Cooking level of 50 to do that."]
    );
}
