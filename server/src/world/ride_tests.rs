//! The Line drones: a ride from one station to another along rail tiles, three times as fast as running, with no run
//! energy and no orders taken on the way. Run against the shipped content and scripts on a hand-built map: open ground,
//! a rail along y 24 from x 5 to 60, and a drone at each of the junction (12), the cokeworks (30) and Acres (50).

use super::player::ConnId;
use super::scene::{Scene, SceneObject};
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::collision::CollisionMap;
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
const JUNCTION: i32 = 12;
const COKEWORKS: i32 = 30;
const ACRES: i32 = 50;

struct Line {
    w: TestWorld,
    content: Content,
}

/// The line with a gap in the track just east of the cokeworks when `cut`.
fn line(cut: bool) -> Line {
    let content = Content::load(&root()).unwrap();
    let mut map = CollisionMap::new();
    map.load_square(0, 0, 0);
    let mut scene = Scene {
        currency: content.ids.id("item.scrip").unwrap(),
        ..Scene::default()
    };
    for x in 5..=60 {
        if !(cut && x == COKEWORKS + 4) {
            scene.rails.insert((x, RAIL_Y, 0));
        }
    }
    for (key, x) in [
        ("object.drone_junction", JUNCTION),
        ("object.drone_cokeworks", COKEWORKS),
        ("object.drone_acres", ACRES),
    ] {
        let def = content.defs.objects[key].clone();
        scene.objects.insert(
            (content.ids.id(key).unwrap(), x, RAIL_Y, 0),
            SceneObject {
                footprint: Footprint::of_object(&def, x, RAIL_Y, 0, 0),
                rot: 0,
                standable: !def.blocks_walk,
                options: def.options.clone(),
                gather: None,
            },
        );
    }
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: t(20, 20),
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map, scene);
    let host = ScriptHost::load(&read_sources(&root()).unwrap(), &content).unwrap();
    w.world.set_scripts(host);
    Line { w, content }
}

impl Line {
    /// Walk to the junction's drone and ask to ride; the menu is on screen afterwards. Everyone's messages since.
    fn ask(&mut self, c: ConnId) -> (u16, Vec<Outbound>) {
        let object = self.content.ids.id("object.drone_junction").unwrap();
        self.w.send(
            c,
            ClientMessage::InteractObject {
                object,
                x: JUNCTION,
                y: RAIL_Y,
                option: 0,
                run: true,
            },
        );
        let out = self.w.beats(12);
        let seq = out
            .iter()
            .filter(|o| o.conn == c)
            .find_map(|o| match o.msg {
                ServerMessage::DialogueOptions { seq, .. } => Some(seq),
                _ => None,
            })
            .expect("the ride menu");
        (seq, out)
    }

    /// Ask, then pick the nth destination (0 the cokeworks, 1 Acres, 2 stay).
    fn ride(&mut self, c: ConnId, pick: u8) -> Vec<Outbound> {
        let (seq, mut out) = self.ask(c);
        self.w
            .send(c, ClientMessage::DialogueChoose { seq, option: pick });
        out.extend(self.w.step(2));
        out
    }

    fn riding(&self, c: ConnId) -> bool {
        self.w.world.is_riding(self.w.world.player_for(c).unwrap())
    }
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
fn a_ride_takes_a_tile_a_tick_which_is_three_times_running_and_costs_no_energy() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    let id = l.w.world.player_for(rider).unwrap();
    l.w.world.set_run_energy(id, 0);
    l.ride(rider, 1);
    assert!(l.riding(rider));
    let start = l.w.pos(rider);
    assert!((JUNCTION..=JUNCTION + 2).contains(&start.x), "{start:?}");
    let mut seen = Vec::new();
    let mut energy = Vec::new();
    for _ in 0..(ACRES - JUNCTION) + 2 {
        l.w.step(1);
        seen.push(l.w.pos(rider));
        energy.push(l.w.world.run_energy(id));
    }
    assert!(seen.iter().all(|p| p.y == RAIL_Y), "never left the rail");
    assert!(
        seen.windows(2).all(|w| w[1].x - w[0].x <= 1),
        "no tile skipped"
    );
    assert_eq!(
        l.w.pos(rider),
        t(ACRES, RAIL_Y),
        "38 tiles at one tick each"
    );
    assert!(!l.riding(rider), "and the ride is over");
    assert!(energy.windows(2).all(|w| w[1] >= w[0]), "it cost nothing");
}

#[test]
fn onlookers_and_the_rider_are_told_when_it_starts_and_ends() {
    let mut l = line(false);
    let watcher = l.w.join_as("Watcher", t(14, 20));
    let rider = l.w.join();
    l.w.step(1);
    let id = l.w.world.player_for(rider).unwrap().0;
    let out = l.ride(rider, 0);
    assert_eq!(riding_told(&out, rider), [(id, true)]);
    assert_eq!(riding_told(&out, watcher), [(id, true)]);
    let out = l.w.beats(6);
    assert_eq!(
        riding_told(&out, rider),
        [(id, false)],
        "{:?}",
        l.w.pos(rider)
    );
    assert_eq!(l.w.pos(rider), t(COKEWORKS, RAIL_Y));
}

#[test]
fn staying_put_does_not_ride() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.ride(rider, 2);
    assert!(!l.riding(rider));
    assert!(l.w.pos(rider).x < JUNCTION + 2, "and went nowhere");
}

#[test]
fn a_rider_takes_no_orders_until_the_end_of_the_line() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.ride(rider, 1);
    l.w.walk(rider, 12, 20, true);
    let out = l.w.step(2);
    assert!(l.riding(rider));
    assert!(l.w.pos(rider).y == RAIL_Y, "the walk was ignored");
    assert!(!told(&out, rider).is_empty(), "and they were told");
    l.w.beats(10);
    assert_eq!(l.w.pos(rider), t(ACRES, RAIL_Y));
}

#[test]
fn a_cut_in_the_track_refuses_the_ride_and_says_so() {
    let mut l = line(true);
    let rider = l.w.join();
    l.w.step(1);
    let out = l.ride(rider, 1);
    assert!(!l.riding(rider));
    assert_eq!(l.w.pos(rider), t(JUNCTION, RAIL_Y));
    assert!(told(&out, rider).iter().any(|m| m.contains("line")));
    // The cokeworks is still on this side of the cut.
    l.ride(rider, 0);
    assert!(l.riding(rider));
}

#[test]
fn riding_to_where_you_already_are_is_refused() {
    let mut l = line(false);
    let rider = l.w.join_as("Here", t(JUNCTION, RAIL_Y));
    l.w.step(1);
    let id = l.w.world.player_for(rider).unwrap();
    let station = l.content.ids.id("object.drone_junction").unwrap();
    let mut out = Vec::new();
    assert!(!l.w.world.ride(id, station, &mut out));
    assert!(!l.riding(rider));
}

#[test]
fn a_save_made_on_the_way_is_made_at_the_station() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.ride(rider, 1);
    l.w.step(5);
    assert!(l.riding(rider));
    let save = l.w.world.saves_for_all().remove(0);
    assert_eq!(save.snapshot.position, t(ACRES, RAIL_Y));
}

#[test]
fn being_moved_ends_the_ride() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.ride(rider, 1);
    let id = l.w.world.player_for(rider).unwrap();
    l.w.world.teleport(id, t(20, 20));
    assert!(!l.riding(rider));
    l.w.beats(10);
    assert_eq!(
        l.w.pos(rider),
        t(20, 20),
        "and it does not go on without them"
    );
}

#[test]
fn the_ride_is_part_of_the_digest() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    let before = l.w.digest();
    l.ride(rider, 1);
    l.w.step(3);
    assert_ne!(before, l.w.digest());
}
