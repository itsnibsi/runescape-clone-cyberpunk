//! Making as the shipped script (cut 5, step 4): what it says, shows, gives, teaches and saves, and on which ticks,
//! held to what the Rust turn clock did before it was deleted.
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, Recipe, Scene, SceneObject, Unlock};
use super::work_fixture::{fingerprint, id_of, shipped};
use super::work_golden_tests::RECORDED_SKILLS;
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionFlags;
use shared::protocol::{ClientMessage, ServerMessage, UseTarget};
use shared::reach::Footprint;
use shared::stats::StatId;
use shared::xp::xp_for_level;
use std::fmt::Write as _;

const BENCH: u32 = 60_040;
const FIRE: u32 = 60_041;
// Stand-ins: the content's recipes of these ids, with their data written over.
const SHIV: u32 = 5;
const TRAP: u32 = 4;
const COOK: u32 = 2;
const OIL: u32 = 50;
const BAR: u32 = 51;
const ALL: u32 = u32::MAX;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// `(key, stacks)`.
const ITEMS: [(&str, bool); 10] = [
    ("item.scrap_steel", false),
    ("item.copper_wire", false),
    ("item.shiv", false),
    ("item.eel_trap", false),
    ("item.raw_eel", false),
    ("item.cooked_eel", false),
    ("item.burnt_fish", false),
    ("item.fish_oil", true),
    ("item.nails", true),
    ("item.pry_bar", false),
];

/// A bench east of (32, 32) and a fire west of it. Fish burns `burn` percent of the time at level 1, never from 11.
fn world(burn: u8) -> TestWorld {
    let items = ITEMS.map(|(key, stackable)| {
        let info = ItemInfo {
            name: key.trim_start_matches("item.").into(),
            stackable,
            weight_g: 100,
            wear: None,
            value: 1,
            tradeable: true,
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
        };
        (id_of(key), info)
    });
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
    // What the engine knows of a recipe, and the data its script reads.
    let mut fields = Vec::new();
    let mut recipe = |key: &'static str,
                      stat: &str,
                      level: u8,
                      station,
                      inputs: &[(&str, u32)],
                      output: &str,
                      more: &str| {
        let (option, at) = match station {
            BENCH => ("Fabricate", "object.workbench"),
            _ => ("Cook", "object.cookfire"),
        };
        let takes: Vec<String> = inputs
            .iter()
            .map(|(key, n)| format!("\"{key}\" = {n}"))
            .collect();
        let data = format!(
            "stat = \"{stat}\"\nlevel = {level}\nxp = 15\nstation = \"{at}\"\n\
             inputs = {{ {} }}\noutput = \"{output}\"\n{more}",
            takes.join(", ")
        );
        fields.push((key, data));
        Recipe {
            key: key.into(),
            option: option.into(),
            station,
            inputs: inputs.iter().map(|&(key, n)| (id_of(key), n)).collect(),
        }
    };
    let (cooking, fab) = ("stat.cooking", "stat.fabrication");
    let burns = format!("burns = {{ item = \"item.burnt_fish\", chance = {burn}, stops = 11 }}");
    let raw: &[(&str, u32)] = &[("item.raw_eel", 1)];
    let recipes = [
        (
            SHIV,
            recipe(
                "recipe.shiv",
                fab,
                1,
                BENCH,
                &[("item.scrap_steel", 1)],
                "item.shiv",
                "",
            ),
        ),
        (
            TRAP,
            recipe(
                "recipe.eel_trap",
                fab,
                5,
                BENCH,
                &[("item.scrap_steel", 1), ("item.copper_wire", 3)],
                "item.eel_trap",
                "",
            ),
        ),
        (
            COOK,
            recipe(
                "recipe.cooked_eel",
                cooking,
                1,
                FIRE,
                raw,
                "item.cooked_eel",
                &burns,
            ),
        ),
        (
            OIL,
            recipe(
                "recipe.fish_oil",
                cooking,
                1,
                FIRE,
                raw,
                "item.fish_oil",
                "count = 2",
            ),
        ),
        // Made from a stack, so a full pack has nowhere to put it.
        (
            BAR,
            recipe(
                "recipe.charge_cell",
                fab,
                1,
                BENCH,
                &[("item.nails", 1)],
                "item.pry_bar",
                "",
            ),
        ),
    ];
    for (id, key) in [
        (SHIV, "recipe.shiv"),
        (TRAP, "recipe.eel_trap"),
        (COOK, "recipe.cooked_eel"),
    ] {
        assert_eq!(id_of(key), id, "{key}");
    }
    let scene = Scene {
        items: items.into(),
        objects: [
            ((BENCH, 33, 32, 0), station(33, "Fabricate")),
            ((FIRE, 31, 32, 0), station(31, "Cook")),
        ]
        .into(),
        recipes: recipes.into(),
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
    w.world.set_scripts_quietly(shipped(&fields), None);
    w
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

fn make(recipe: u32, amount: u32) -> ClientMessage {
    ClientMessage::Make { recipe, amount }
}

/// One story: what is carried, the skills, the burn chance, and what is asked for on which tick.
struct Case {
    name: &'static str,
    carried: Vec<(&'static str, u32)>,
    skills: Vec<(u8, u32)>,
    burn: u8,
    orders: Vec<(u64, ClientMessage)>,
    ticks: u64,
}

/// Everything that can be seen or is kept of a case, a line a tick.
fn play(case: &Case) -> String {
    let mut w = world(case.burn);
    let slots: Vec<(u8, u32, u32)> = (0..)
        .zip(&case.carried)
        .map(|(slot, &(key, n))| (slot, id_of(key), n))
        .collect();
    let c: ConnId = w.join_carrying_with_skills(t(32, 32), &slots, &case.skills);
    w.step(1);
    w.world.drain_saves();
    let mut seen = String::new();
    for tick in 0..case.ticks {
        for (at, order) in &case.orders {
            if *at == tick {
                w.send(c, order.clone());
            }
        }
        for out in w.step(1).iter().filter(|o| o.conn == c) {
            match &out.msg {
                ServerMessage::GameMessage { text, .. } => writeln!(seen, "{tick}: {text}"),
                ServerMessage::MakeOpened { .. } => writeln!(seen, "{tick}: window"),
                ServerMessage::MakeClosed => writeln!(seen, "{tick}: window closed"),
                ServerMessage::Working { at, .. } => writeln!(seen, "{tick}: working {at:?}"),
                ServerMessage::XpGained { amount, .. } => writeln!(seen, "{tick}: xp {amount}"),
                _ => Ok(()),
            }
            .unwrap();
        }
        for save in w.world.drain_saves() {
            let audit: Vec<_> = save
                .audit
                .iter()
                .map(|a| (a.item, a.count, a.reason))
                .collect();
            if !audit.is_empty() {
                let mut skills = save.snapshot().skills.clone();
                skills.truncate(RECORDED_SKILLS);
                writeln!(
                    seen,
                    "{tick}: saved {audit:?} {:?} {:?}",
                    save.snapshot().inventory,
                    skills
                )
                .unwrap();
            }
        }
    }
    let id = w.world.player_for(c).unwrap();
    let record = w.world.var(id, id_of("var.record_made"), 0);
    writeln!(
        seen,
        "record {record} {:?}",
        w.world.players[&id].inventory.items()
    )
    .unwrap();
    seen
}

fn cases() -> Vec<Case> {
    let scrap = |n| vec![("item.scrap_steel", 1); n];
    let fish = |n| vec![("item.raw_eel", 1); n];
    let fab = StatId::FABRICATION.0;
    let cook = StatId::COOKING.0;
    let case = |name, carried, burn, orders: Vec<(u64, ClientMessage)>, ticks| Case {
        name,
        carried,
        skills: Vec::new(),
        burn,
        orders,
        ticks,
    };
    let bench = |recipe, amount| vec![(0, at_station(BENCH)), (2, make(recipe, amount))];
    let fire = |recipe, amount| vec![(0, at_station(FIRE)), (2, make(recipe, amount))];
    let mut trap = vec![("item.scrap_steel", 1); 2];
    trap.extend(vec![("item.copper_wire", 1); 6]);
    let mut full = vec![("item.shiv", 1); 27];
    full.push(("item.nails", 5));
    let mut cases = vec![
        case("a number of them", scrap(5), 0, bench(SHIV, 3), 120),
        case("all of them", scrap(4), 0, bench(SHIV, ALL), 130),
        case("more than there are", scrap(2), 0, bench(SHIV, 5), 70),
        case("too low a level", trap.clone(), 0, bench(TRAP, 1), 20),
        case("nothing to make from", scrap(1), 0, bench(OIL, 1), 20),
        case("burning half", fish(20), 50, fire(COOK, ALL), 400),
        case("burning all", fish(3), 100, fire(COOK, ALL), 70),
        case("two that stack", fish(3), 0, fire(OIL, ALL), 70),
        case("a full pack", full, 0, bench(BAR, 1), 20),
        case(
            "the only one, used on the bench",
            vec![("item.nails", 1)],
            0,
            vec![(0, use_on(0, BENCH))],
            40,
        ),
        case(
            "dropped before the turn",
            scrap(1),
            0,
            [
                bench(SHIV, 1),
                vec![(8, ClientMessage::DropItem { slot: 0 })],
            ]
            .concat(),
            50,
        ),
        case(
            "the station asked for again",
            scrap(3),
            0,
            [bench(SHIV, ALL), vec![(30, at_station(BENCH))]].concat(),
            90,
        ),
        case(
            "walking away",
            scrap(3),
            0,
            [
                bench(SHIV, ALL),
                vec![(
                    30,
                    ClientMessage::WalkTo {
                        x: 32,
                        y: 36,
                        run: false,
                    },
                )],
            ]
            .concat(),
            90,
        ),
    ];
    // Above the level a fish stops burning at, the die is still cast.
    let mut safe = case("too good to burn", fish(4), 40, fire(COOK, ALL), 90);
    safe.skills = vec![(cook, xp_for_level(11))];
    let mut opened = case(
        "a level that opens something",
        scrap(1),
        0,
        bench(SHIV, 1),
        40,
    );
    opened.skills = vec![(fab, xp_for_level(5) - 1)];
    let mut traps = case("two ingredients", trap, 0, bench(TRAP, ALL), 70);
    traps.skills = vec![(fab, xp_for_level(5))];
    cases.extend([safe, opened, traps]);
    cases
}

#[test]
fn the_make_script_does_what_the_rust_turn_clock_did() {
    let recorded: [(&str, u64); 16] = [
        ("a number of them", 0xa598_9c6c_41be_f383),
        ("all of them", 0x7ef0_24d1_179a_ba21),
        ("more than there are", 0xc815_5e80_cbe8_a1fb),
        ("too low a level", 0x0581_e390_73d7_e99f),
        ("nothing to make from", 0x423f_a876_ec3b_601a),
        ("burning half", 0x5af0_e2f1_babb_9889),
        ("burning all", 0xa22a_14ad_5974_2439),
        ("two that stack", 0xe7b9_c052_e6ae_15f5),
        ("a full pack", 0x1c95_6295_6d68_e025),
        ("the only one, used on the bench", 0x92d0_e67a_8751_3de8),
        ("dropped before the turn", 0xa920_48de_1bdd_ef8a),
        ("the station asked for again", 0xf822_03b8_66de_a14d),
        ("walking away", 0x3e9a_bda4_be44_f984),
        ("too good to burn", 0x73d5_7159_833b_a5ed),
        ("a level that opens something", 0x3b79_417b_a899_bd1a),
        ("two ingredients", 0x96ab_5365_eb7d_407a),
    ];
    let told: Vec<_> = cases()
        .iter()
        .map(|case| (case.name, fingerprint(&play(case))))
        .collect();
    assert_eq!(told, recorded);
}

/// So that the comparison above is not one of empty stories.
#[test]
fn the_stories_told_are_the_ones_meant() {
    let told = |name: &str| {
        let case = cases().into_iter().find(|c| c.name == name).unwrap();
        play(&case)
    };
    let says = |name: &str, line: &str| {
        let story = told(name);
        assert!(story.contains(line), "{name}: {line}\n{story}");
    };
    says("a number of them", "You start fabricating.");
    says("a number of them", "You make a shiv.");
    says("a number of them", "\"craft\"");
    says("more than there are", "You don't have what you need");
    says("too low a level", "level of 5 to do that.");
    says("burning half", "You burn the eel.");
    says("burning half", "You cook an eel.");
    says("two that stack", "You cook a fish oil.");
    says("a full pack", "Your inventory is full.");
    says("the only one, used on the bench", "You start fabricating.");
    says(
        "a level that opens something",
        "You can now make an eel trap.",
    );
    says("two ingredients", "You make an eel trap.");
}
