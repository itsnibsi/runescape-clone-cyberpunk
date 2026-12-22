//! NPCs going about their business: walking, being stopped for a word, and talking.

use crate::harness::TestWorld;
use crate::world::demo::open_map;
use crate::world::interest::chebyshev;
use crate::world::npc::{LINGER_BEATS, SQUEEZE_TICKS};
use crate::world::player::ConnId;
use crate::world::scene::{Movement, NpcLife, Scene, SceneNpc};
use crate::world::{Outbound, WorldConfig};
use shared::collision::CollisionFlags;
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::protocol::{ClientMessage, ServerMessage};

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// An NPC of content id `kind`. Entity ids follow the order given to `world`, from 1.
fn npc(kind: u32, x: i32, y: i32, life: NpcLife) -> SceneNpc {
    SceneNpc {
        when: None,
        npc: kind,
        name: format!("Npc {kind}"),
        pos: t(x, y),
        size: 1,
        options: vec!["Talk to".into()],
        life,
    }
}

fn moving(movement: Movement) -> NpcLife {
    NpcLife {
        movement,
        ..NpcLife::default()
    }
}

fn saying(lines: &[&str]) -> NpcLife {
    NpcLife {
        says: lines.iter().map(|s| s.to_string()).collect(),
        ..NpcLife::default()
    }
}

fn world(npcs: Vec<SceneNpc>) -> TestWorld {
    let scene = Scene {
        npcs,
        ..Scene::default()
    };
    TestWorld::with_scene(WorldConfig::default(), open_map(), scene)
}

fn at(w: &TestWorld, id: u32) -> TileCoord {
    w.world.npc_pos(id).expect("npc exists")
}

fn answered(out: &[Outbound], conn: ConnId) -> bool {
    out.iter()
        .any(|o| o.conn == conn && matches!(o.msg, ServerMessage::GameMessage { .. }))
}

fn talk(entity: u32) -> ClientMessage {
    ClientMessage::InteractNpc {
        entity,
        option: 0,
        run: false,
    }
}

#[test]
fn a_wanderer_strolls_a_tile_a_beat_and_never_far() {
    let home = t(40, 40);
    let mut map = open_map();
    for y in 38..=42 {
        map.set(t(41, y), CollisionFlags::BLOCKED);
    }
    let scene = Scene {
        npcs: vec![npc(7, home.x, home.y, moving(Movement::Wander(3)))],
        ..Scene::default()
    };
    let mut w = TestWorld::with_scene(WorldConfig::default(), map, scene);
    let (mut last, mut moved_on, mut visited) = (home, 0, std::collections::BTreeSet::new());
    for tick in 1..=600 * TICKS_PER_BEAT {
        w.step_one();
        let here = at(&w, 1);
        assert!(chebyshev(home, here) <= 3, "{here:?}");
        assert!(
            !(here.x == 41 && (38..=42).contains(&here.y)),
            "walked into the wall"
        );
        if here != last {
            assert_eq!(chebyshev(last, here), 1);
            assert!(tick - moved_on >= TICKS_PER_BEAT, "too fast at tick {tick}");
            (last, moved_on) = (here, tick);
            visited.insert((here.x, here.y));
        }
    }
    assert!(visited.len() > 5, "{visited:?}");
}

#[test]
fn a_route_is_walked_in_order_round_and_round() {
    let (a, b) = (t(44, 40), t(44, 44));
    let mut w = world(vec![npc(7, 40, 40, moving(Movement::Route(vec![a, b])))]);
    let mut arrivals: Vec<TileCoord> = Vec::new();
    for _ in 0..400 {
        w.beat();
        let here = at(&w, 1);
        if (here == a || here == b) && arrivals.last() != Some(&here) {
            arrivals.push(here);
        }
    }
    assert_eq!(arrivals[..4], [a, b, a, b]);
}

#[test]
fn the_same_seed_gives_the_same_town() {
    let run = |seed: u64| {
        let scene = Scene {
            npcs: vec![
                npc(7, 40, 40, moving(Movement::Wander(4))),
                npc(8, 50, 40, moving(Movement::Wander(2))),
            ],
            ..Scene::default()
        };
        let cfg = WorldConfig {
            seed,
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_scene(cfg, open_map(), scene);
        w.beats(300);
        w.digest()
    };
    assert_eq!(run(5), run(5));
    assert_ne!(run(5), run(6));
}

#[test]
fn a_watcher_is_told_each_step() {
    let route = Movement::Route(vec![t(36, 38)]);
    let mut w = world(vec![npc(7, 36, 32, moving(route))]);
    let c = w.join();
    let mut seen = t(36, 32);
    for o in w.beats(60).into_iter().filter(|o| o.conn == c) {
        if let ServerMessage::Sync { moves, .. } = o.msg {
            for m in moves.iter().filter(|m| m.id == 1) {
                assert_eq!(chebyshev(seen, m.steps[0]), 1);
                seen = m.steps[0];
            }
        }
    }
    assert_eq!(seen, t(36, 38));
    assert_eq!(at(&w, 1), t(36, 38));
}

#[test]
fn talking_to_a_mover_follows_it_and_it_stops_for_you() {
    let route = Movement::Route(vec![t(48, 32), t(40, 32)]);
    let mut w = world(vec![npc(7, 40, 32, moving(route))]);
    let c = w.join();
    w.beats(1);
    w.send(c, talk(1));
    let mut ticks = 0;
    while !answered(&w.step_one(), c) {
        ticks += 1;
        assert!(ticks < 60 * TICKS_PER_BEAT, "never caught up");
    }
    let (me, them) = (w.pos(c), at(&w, 1));
    assert_eq!((me.x - them.x).abs() + (me.y - them.y).abs(), 1);
    for _ in 0..LINGER_BEATS - 1 {
        w.beat();
        assert_eq!(at(&w, 1), them, "left in the middle of the conversation");
    }
}

#[test]
fn two_players_can_address_the_same_npc() {
    let route = Movement::Route(vec![t(40, 36), t(40, 28)]);
    let mut w = world(vec![npc(7, 40, 32, moving(route))]);
    let a = w.join();
    let b = w.join_as("Second", t(44, 32));
    w.beats(1);
    w.send(a, talk(1));
    w.send(b, talk(1));
    let out = w.beats(60);
    assert!(answered(&out, a) && answered(&out, b));
}

/// `(text, speaker)` of every game message to `conn`.
fn said(out: &[Outbound], conn: ConnId) -> Vec<(String, Option<u32>)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, speaker } => Some((text.clone(), *speaker)),
            _ => None,
        })
        .collect()
}

#[test]
fn nobody_speaks_unprompted() {
    let mut w = world(vec![npc(7, 36, 32, saying(&["Late."]))]);
    let c = w.join();
    assert_eq!(said(&w.beats(400), c), vec![]);
}

#[test]
fn talking_goes_through_the_lines_in_turn_and_only_the_talker_hears() {
    let mut w = world(vec![npc(7, 33, 32, saying(&["One.", "Two."]))]);
    let c = w.join();
    let bystander = w.join_as("Bystander", t(30, 30));
    w.beats(1);
    for line in ["One.", "Two.", "One."] {
        w.send(c, talk(1));
        let out = w.beats(2);
        assert_eq!(said(&out, c), vec![(line.to_string(), Some(1))]);
        assert_eq!(said(&out, bystander), vec![]);
    }
}

#[test]
fn wanderers_never_share_a_tile() {
    let npcs = (0..6)
        .map(|i| npc(7, 40 + i % 3, 40 + i / 3, moving(Movement::Wander(2))))
        .collect();
    let mut w = world(npcs);
    for _ in 0..400 * TICKS_PER_BEAT {
        w.step_one();
        let tiles: std::collections::BTreeSet<_> =
            (1..=6).map(|id| (at(&w, id).x, at(&w, id).y)).collect();
        assert_eq!(tiles.len(), 6);
    }
}

#[test]
fn a_patroller_goes_round_somebody_standing_in_the_way() {
    let route = Movement::Route(vec![t(46, 40), t(40, 40)]);
    let mut w = world(vec![
        npc(7, 40, 40, moving(route)),
        npc(8, 43, 40, NpcLife::default()),
    ]);
    let mut arrived = false;
    for _ in 0..100 * TICKS_PER_BEAT {
        w.step_one();
        assert_ne!(at(&w, 1), t(43, 40));
        arrived |= at(&w, 1) == t(46, 40);
    }
    assert!(arrived);
}

#[test]
fn two_patrollers_head_on_both_get_past() {
    let (a, b) = (t(40, 40), t(48, 40));
    let mut w = world(vec![
        npc(7, a.x, a.y, moving(Movement::Route(vec![b, a]))),
        npc(8, b.x, b.y, moving(Movement::Route(vec![a, b]))),
    ]);
    let (mut one, mut two) = (false, false);
    for _ in 0..300 * TICKS_PER_BEAT {
        w.step_one();
        assert_ne!(at(&w, 1), at(&w, 2));
        one |= at(&w, 1) == b;
        two |= at(&w, 2) == a;
    }
    assert!(one && two);
}

#[test]
fn with_no_way_round_a_patroller_waits_and_then_squeezes_past() {
    let mut map = open_map();
    for x in 38..=48 {
        map.set(t(x, 39), CollisionFlags::BLOCKED);
        map.set(t(x, 41), CollisionFlags::BLOCKED);
    }
    map.set(t(38, 40), CollisionFlags::BLOCKED);
    map.set(t(48, 40), CollisionFlags::BLOCKED);
    let scene = Scene {
        npcs: vec![
            npc(7, 40, 40, moving(Movement::Route(vec![t(46, 40)]))),
            npc(8, 43, 40, NpcLife::default()),
        ],
        ..Scene::default()
    };
    let mut w = TestWorld::with_scene(WorldConfig::default(), map, scene);
    let (mut waited, mut arrived) = (0u64, false);
    for _ in 0..100 * TICKS_PER_BEAT {
        w.step_one();
        waited += u64::from(at(&w, 1) == t(42, 40));
        arrived |= at(&w, 1) == t(46, 40);
    }
    assert!(waited >= SQUEEZE_TICKS, "waited {waited}");
    assert!(arrived);
}

#[test]
fn rng_between_stays_in_range_even_at_the_extremes() {
    use crate::world::npc::Rng;
    let mut rng = Rng(7);
    for _ in 0..1000 {
        assert!((3..=9).contains(&rng.between(3, 9)));
        assert_eq!(rng.between(5, 5), 5);
        assert_eq!(
            rng.between(5, 2),
            5,
            "a backwards range gives the low end, not a panic"
        );
    }
    // The whole u64 range used to divide by zero.
    let _ = rng.between(0, u64::MAX);
    assert!(rng.between(u64::MAX - 1, u64::MAX) >= u64::MAX - 1);
}
