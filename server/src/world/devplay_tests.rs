//! The developer commands for playing things through: finding names, resets, savestates, fighting and the world.

use super::scene::{ItemInfo, VarInfo};
use super::*;
use crate::harness::TestWorld;
use shared::protocol::{ClientMessage, ServerMessage};

const SCRIP: u32 = 7001;
const BAR: u32 = 7002;
const QUEST: u32 = 7003;

fn item(name: &str, stackable: bool) -> ItemInfo {
    ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 0,
        wear: None,
        value: 0,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    }
}

fn scene() -> Scene {
    let mut scene = Scene::default();
    scene.items.insert(SCRIP, item("scrip", true));
    scene.items.insert(BAR, item("pry_bar", false));
    scene.vars.insert(
        QUEST,
        VarInfo {
            name: "mara_errand".into(),
            default: 0,
            sync: true,
        },
    );
    scene
}

fn world_in(dir: Option<&std::path::Path>) -> (TestWorld, ConnId) {
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        marks_file: dir.map(|d| d.join("marks.toml")),
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, demo::open_map(), scene());
    let c = w.join();
    w.step(1);
    (w, c)
}

fn world() -> (TestWorld, ConnId) {
    world_in(None)
}

fn say(w: &mut TestWorld, c: ConnId, text: &str) -> Vec<String> {
    w.send(c, ClientMessage::Say { text: text.into() });
    w.step(2)
        .into_iter()
        .filter_map(|o| match o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

fn player(w: &TestWorld, c: ConnId) -> &Player {
    let id = w.world.player_for(c).unwrap();
    &w.world.players[&id]
}

#[test]
fn several_commands_on_one_line() {
    let (mut w, c) = world();
    say(
        &mut w,
        c,
        "::item scrip 5; ::item pry_bar ;::tele 40 41;::setlevel fishing 9; ::var mara_errand 3",
    );
    assert_eq!(player(&w, c).inventory.items().len(), 2);
    assert_eq!(w.pos(c), TileCoord::new(40, 41, 0));
    assert_eq!(player(&w, c).vars.get(&QUEST), Some(&3));
}

#[test]
fn find_names_what_holds_the_word() {
    let (mut w, c) = world();
    assert_eq!(say(&mut w, c, "::find pry"), ["Items: pry_bar"]);
    assert_eq!(say(&mut w, c, "::find MARA_ERR"), ["Vars: mara_errand"]);
    assert!(say(&mut w, c, "::find junction")[0].starts_with("Places: junction"));
    say(&mut w, c, "::mark zzspot");
    assert_eq!(say(&mut w, c, "::find zzspot"), ["Places: zzspot"]);
    assert_eq!(say(&mut w, c, "::find qqqqqq"), ["Nothing is called that."]);
    assert!(say(&mut w, c, "::find")[0].starts_with("Usage"));
}

#[test]
fn xp_is_listed_for_help_and_tab() {
    assert!(shared::commands::COMMANDS.iter().any(|c| c.0 == "::xp"));
}
