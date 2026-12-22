//! The Line trams: a departures board lists the stops, `Ride` calls a tram that pulls in, carries the rider the whole way
//! along the rail (slowly at each end, three times running speed between) and lets them out on the platform. Run on a
//! hand-built map: open ground, a rail along y 24 from x 5 to 60, and a board two tiles north of the rail at the
//! junction (12), the cokeworks (30) and Acres (50); then once against the shipped map and content.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]

use super::player::ConnId;
use super::scene::{LineStop, Scene, SceneObject};
use super::*;
use crate::harness::TestWorld;
use shared::collision::CollisionMap;
use shared::constants::{RIDE_ALIGHT_TICKS, RIDE_BOARD_TICKS, ride_step_ticks};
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
const BOARD_Y: i32 = 22;
const JUNCTION: i32 = 12;
const COKEWORKS: i32 = 30;
const ACRES: i32 = 50;
const STOPS: [(&str, &str, i32); 3] = [
    ("object.station_junction", "The junction", JUNCTION),
    ("object.station_cokeworks", "The cokeworks", COKEWORKS),
    ("object.station_acres", "Pleasant Acres", ACRES),
];

struct Line {
    w: TestWorld,
    content: Content,
}

/// The line with a gap in the track just east of the cokeworks when `cut`.
fn parts(cut: bool) -> (Content, CollisionMap, Scene) {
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
    for (name, (key, stop, x)) in STOPS.iter().enumerate() {
        let def = content.defs.objects[*key].clone();
        let object = content.ids.id(key).unwrap();
        scene.objects.insert(
            (object, *x, BOARD_Y, 0),
            SceneObject {
                when: None,
                also: Vec::new(),
                footprint: Footprint::of_object(&def, *x, BOARD_Y, 0, 0),
                rot: 0,
                standable: !def.blocks_walk,
                options: def.options.clone(),
                work: None,
            },
        );
        scene.stops.push(LineStop {
            object,
            board: (*x, BOARD_Y, 0),
            rail: (*x, RAIL_Y, 0),
            name,
        });
        scene.stop_names.push((*stop).into());
    }
    (content, map, scene)
}

fn line(cut: bool) -> Line {
    let (content, map, scene) = parts(cut);
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: t(JUNCTION + 1, BOARD_Y),
        ..WorldConfig::default()
    };
    Line {
        w: TestWorld::with_scene(cfg, map, scene),
        content,
    }
}

impl Line {
    fn board(&self, key: &str) -> u32 {
        self.content.ids.id(key).unwrap()
    }

    /// Read the junction's departures board.
    fn read(&mut self, c: ConnId) -> Vec<Outbound> {
        let object = self.board("object.station_junction");
        self.w.send(
            c,
            ClientMessage::InteractObject {
                object,
                x: JUNCTION,
                y: BOARD_Y,
                option: 0,
                run: true,
            },
        );
        self.w.beats(2)
    }

    fn ride(&mut self, c: ConnId, key: &str) -> Vec<Outbound> {
        let stop = self.board(key);
        self.w.send(c, ClientMessage::Ride { stop });
        self.w.step(1)
    }

    fn riding(&self, c: ConnId) -> bool {
        self.w.world.is_riding(self.w.world.player_for(c).unwrap())
    }
}

/// Someone on their way along the line when the maps are reloaded.
fn reloaded_on_the_way(cut: bool) -> (Line, ConnId, Vec<Outbound>) {
    let mut l = line(false);
    let c = l.w.join();
    l.w.step(1);
    l.ride(c, "object.station_acres");
    l.w.step(RIDE_BOARD_TICKS as u32 + 10);
    assert!(l.riding(c));
    let (_, map, scene) = parts(cut);
    let cfg = l.w.world.cfg.clone();
    l.w.world.apply_maps(map, scene, cfg);
    let out = l.w.step(1);
    (l, c, out)
}

#[test]
fn a_reload_that_changes_the_track_puts_the_rider_down_where_they_were_going() {
    let (l, c, out) = reloaded_on_the_way(true);
    assert!(!l.riding(c));
    let at = l.w.pos(c);
    assert_eq!((at.x, at.plane), (ACRES, 0));
    let told = ServerMessage::Teleported { at };
    assert!(out.iter().any(|o| o.conn == c && o.msg == told));
}

#[test]
fn a_reload_that_leaves_the_track_alone_leaves_the_ride_alone() {
    let (mut l, c, _) = reloaded_on_the_way(false);
    assert!(l.riding(c));
    l.w.beats(120);
    assert!(!l.riding(c));
    assert_eq!(l.w.pos(c).x, ACRES);
}

fn stops_of(out: &[Outbound], c: ConnId) -> Vec<(String, u16)> {
    out.iter()
        .filter(|o| o.conn == c)
        .find_map(|o| match &o.msg {
            ServerMessage::Departures { stops, .. } => {
                Some(stops.iter().map(|s| (s.name.clone(), s.distance)).collect())
            }
            _ => None,
        })
        .unwrap_or_default()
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

type Called = (TileCoord, TileCoord, String, u16);

fn started_told(out: &[Outbound], to: ConnId) -> Vec<Called> {
    out.iter()
        .filter(|o| o.conn == to)
        .filter_map(|o| match &o.msg {
            ServerMessage::RideStarted {
                at,
                ahead,
                to,
                steps,
                ..
            } => Some((*at, *ahead, to.clone(), *steps)),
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

/// Ticks a ride of `steps` tiles takes from the call to the last step landing.
fn ride_ticks(steps: u32) -> u64 {
    RIDE_BOARD_TICKS + (0..steps).map(|s| ride_step_ticks(s, steps)).sum::<u64>()
}

#[test]
fn the_board_lists_the_other_stops_with_their_distance_along_the_track() {
    let mut l = line(false);
    let c = l.w.join();
    l.w.step(1);
    let out = l.read(c);
    assert_eq!(
        stops_of(&out, c),
        [
            ("The cokeworks".to_string(), 18),
            ("Pleasant Acres".to_string(), 38)
        ]
    );
}

#[test]
fn a_stop_past_a_cut_in_the_track_is_left_off_the_list() {
    let mut l = line(true);
    let c = l.w.join();
    l.w.step(1);
    let out = l.read(c);
    assert_eq!(stops_of(&out, c), [("The cokeworks".to_string(), 18)]);
}

#[test]
fn a_ride_waits_for_the_tram_then_takes_the_eased_time_and_lets_you_out_on_the_platform() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.read(rider);
    let start = l.w.pos(rider);
    l.ride(rider, "object.station_acres");
    assert!(l.riding(rider));
    // The tram pulls in first: nobody moves until it has.
    l.w.step(RIDE_BOARD_TICKS as u32 - 3);
    assert_eq!(l.w.pos(rider), start, "still on the platform");
    // Then the ride: the hop aboard and the 38 tiles of track.
    let steps = 39;
    let mut trail = Vec::new();
    // (Eighteen ticks of the call and the wait have gone already.)
    for _ in 0..ride_ticks(steps) - (RIDE_BOARD_TICKS - 2) {
        l.w.step(1);
        trail.push(l.w.pos(rider));
    }
    assert_eq!(l.w.pos(rider), t(ACRES, RAIL_Y), "at the stop");
    assert!(trail.iter().all(|p| p.y == RAIL_Y || *p == start));
    assert!(
        l.riding(rider),
        "the doors are open and they are still aboard"
    );
    l.w.step(RIDE_ALIGHT_TICKS as u32 + 1);
    assert!(!l.riding(rider), "and then let out");
    l.w.beats(2);
    assert_eq!(
        l.w.pos(rider),
        t(ACRES, RAIL_Y - 1),
        "onto the platform, between the board and the rail"
    );
}

#[test]
fn the_ride_costs_no_run_energy() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    let id = l.w.world.player_for(rider).unwrap();
    l.w.world.set_run_energy(id, 5000);
    l.read(rider);
    let before = l.w.world.run_energy(id);
    l.ride(rider, "object.station_cokeworks");
    l.w.step(ride_ticks(19) as u32);
    assert!(l.w.world.run_energy(id) >= before);
}

#[test]
fn onlookers_and_the_rider_are_told_what_was_called_and_when_it_ends() {
    let mut l = line(false);
    let watcher = l.w.join_as("Watcher", t(JUNCTION + 3, BOARD_Y));
    let rider = l.w.join();
    l.w.step(1);
    let id = l.w.world.player_for(rider).unwrap().0;
    l.read(rider);
    let out = l.ride(rider, "object.station_cokeworks");
    let want = [(
        t(JUNCTION, RAIL_Y),
        t(JUNCTION + 1, RAIL_Y),
        "The cokeworks".to_string(),
        19,
    )];
    assert_eq!(started_told(&out, rider), want);
    assert_eq!(started_told(&out, watcher), want);
    assert_eq!(riding_told(&out, rider), [(id, true)]);
    assert_eq!(riding_told(&out, watcher), [(id, true)]);
    let out = l.w.beats(20);
    assert_eq!(riding_told(&out, rider), [(id, false)]);
    assert_eq!(riding_told(&out, watcher), [(id, false)]);
}

#[test]
fn a_rider_takes_no_orders_until_they_are_out() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.read(rider);
    l.ride(rider, "object.station_acres");
    l.w.step(30);
    l.w.walk(rider, 12, 20, true);
    let out = l.w.step(2);
    assert!(l.riding(rider));
    assert_eq!(l.w.pos(rider).y, RAIL_Y, "the walk was ignored");
    assert!(!told(&out, rider).is_empty(), "and they were told");
}

#[test]
fn calling_a_tram_away_from_any_board_is_refused() {
    let mut l = line(false);
    let rider = l.w.join_as("Far", t(20, 10));
    l.w.step(1);
    let out = l.ride(rider, "object.station_acres");
    assert!(!l.riding(rider));
    assert!(told(&out, rider).iter().any(|m| m.contains("board")));
}

#[test]
fn riding_to_where_you_are_or_past_a_cut_is_refused() {
    let mut l = line(true);
    let rider = l.w.join();
    l.w.step(1);
    let out = l.ride(rider, "object.station_junction");
    assert!(!l.riding(rider) && !told(&out, rider).is_empty());
    let out = l.ride(rider, "object.station_acres");
    assert!(!l.riding(rider) && !told(&out, rider).is_empty());
    l.ride(rider, "object.station_cokeworks");
    assert!(l.riding(rider), "the cokeworks is on this side of the cut");
}

#[test]
fn a_save_made_on_the_way_is_made_on_the_destination_platform() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.read(rider);
    l.ride(rider, "object.station_acres");
    l.w.step(30);
    assert!(l.riding(rider));
    let save = l.w.world.saves_for_all().remove(0);
    assert_eq!(save.snapshot.position, t(ACRES, RAIL_Y - 1));
}

#[test]
fn being_moved_ends_the_ride() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.read(rider);
    l.ride(rider, "object.station_acres");
    let id = l.w.world.player_for(rider).unwrap();
    l.w.world.teleport(id, t(20, 10));
    assert!(!l.riding(rider));
    l.w.beats(10);
    assert_eq!(
        l.w.pos(rider),
        t(20, 10),
        "and it does not go on without them"
    );
}

#[test]
fn the_ride_is_part_of_the_digest() {
    let mut l = line(false);
    let rider = l.w.join();
    l.w.step(1);
    l.read(rider);
    let before = l.w.digest();
    l.ride(rider, "object.station_acres");
    l.w.step(RIDE_BOARD_TICKS as u32 + 6);
    assert_ne!(before, l.w.digest());
}

/// The shipped map and content: from the junction's board you can ride to each other stop.
#[test]
fn the_shipped_stops_all_ride_to_each_other() {
    let content = Content::load(&root()).unwrap();
    let map = shared::map::load_maps(&root(), &content.defs).ok().unwrap();
    let scene = Scene::new(&content, &map);
    assert_eq!(scene.stops.len(), 7, "seven stops with a rail beside each");
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn: crate::find::beside(&map, "object.station_junction").unwrap(),
        ..WorldConfig::default()
    };
    let at = crate::find::tile_of(&map, "object.station_junction").unwrap();
    let mut w = TestWorld::with_scene(cfg, map.collision, scene);
    let c = w.join();
    w.step(1);
    let board = content.ids.id("object.station_junction").unwrap();
    w.send(
        c,
        ClientMessage::InteractObject {
            object: board,
            x: at.x,
            y: at.y,
            option: 0,
            run: true,
        },
    );
    let out = w.beats(3);
    let listed = stops_of(&out, c);
    let mut names: Vec<&str> = listed.iter().map(|s| s.0.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "Array Halt",
            "Grainhold",
            "Last Siding",
            "Pleasant Acres",
            "The City",
            "The cokeworks"
        ]
    );
    let acres = content.ids.id("object.station_acres").unwrap();
    w.send(c, ClientMessage::Ride { stop: acres });
    w.step(2);
    assert!(w.world.is_riding(w.world.player_for(c).unwrap()));
}

/// What the junction's board says about each stop's `known` flag, after reading it.
fn known_of(out: &[Outbound], c: ConnId) -> Vec<(String, bool)> {
    out.iter()
        .filter(|o| o.conn == c)
        .find_map(|o| match &o.msg {
            ServerMessage::Departures { stops, .. } => {
                Some(stops.iter().map(|s| (s.name.clone(), s.known)).collect())
            }
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn standing_by_a_board_on_foot_finds_that_stop_and_says_so() {
    let mut l = line(false);
    let c = l.w.join_knowing_stops(&[]);
    let out = l.w.step(2);
    assert_eq!(told(&out, c), ["Line station found: The junction."]);
    // Once only.
    assert!(told(&l.w.step(3), c).is_empty());
    let id = l.w.world.player_for(c).unwrap();
    let junction = l.board("object.station_junction");
    assert!(l.w.world.players[&id].known_stops.contains(&junction));
}

#[test]
fn a_stop_not_walked_to_is_listed_but_refused_and_a_found_one_rides() {
    let mut l = line(false);
    let cokeworks = l.board("object.station_cokeworks");
    let c = l.w.join_knowing_stops(&[]);
    l.w.step(1);
    let out = l.read(c);
    assert_eq!(
        known_of(&out, c),
        [
            ("The cokeworks".to_string(), false),
            ("Pleasant Acres".to_string(), false)
        ]
    );
    let out = l.ride(c, "object.station_cokeworks");
    assert!(!l.riding(c));
    assert!(told(&out, c)[0].contains("not been to that stop"));
    // Walk there (a guest who knows it already stands in for the walk).
    let d = l.w.join_knowing_stops(&[cokeworks]);
    l.w.step(1);
    l.read(d);
    l.ride(d, "object.station_cokeworks");
    assert!(l.riding(d));
}

#[test]
fn riding_past_a_board_finds_nothing_and_the_found_set_is_saved() {
    let mut l = line(false);
    let acres = l.board("object.station_acres");
    let junction = l.board("object.station_junction");
    let c = l.w.join_knowing_stops(&[acres]);
    l.w.step(1);
    l.read(c);
    l.ride(c, "object.station_acres");
    l.w.step(ride_ticks(39) as u32 - 5);
    let id = l.w.world.player_for(c).unwrap();
    // The cokeworks board is passed at speed: not found.
    let known = &l.w.world.players[&id].known_stops;
    assert!(!known.contains(&l.board("object.station_cokeworks")));
    assert!(known.contains(&junction) && known.contains(&acres));
}
