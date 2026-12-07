//! NPCs going about their business: walking, being stopped for a word, and talking.

use crate::harness::TestWorld;
use crate::world::demo::open_map;
use crate::world::interest::chebyshev;
use crate::world::npc::{LINE_BEATS, LINGER_BEATS, REMARK_BEATS};
use crate::world::player::ConnId;
use crate::world::scene::{Movement, NpcLife, Scene, SceneExchange, SceneNpc};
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

fn heard(out: &[Outbound], conn: ConnId) -> Vec<(u32, String)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::Overhead { entity, text } => Some((*entity, text.clone())),
            _ => None,
        })
        .collect()
}

/// Every line `conn` hears over `beats`, with the tick it came on.
fn listen(w: &mut TestWorld, conn: ConnId, beats: u64) -> Vec<(u64, u32, String)> {
    let mut lines = Vec::new();
    for _ in 0..beats * TICKS_PER_BEAT {
        let out = w.step_one();
        let tick = w.world.tick_count();
        lines.extend(heard(&out, conn).into_iter().map(|(e, s)| (tick, e, s)));
    }
    lines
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
                npc(8, 50, 40, saying(&["One.", "Two.", "Three."])),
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

#[test]
fn remarks_reach_only_those_who_see_the_speaker_and_are_not_constant() {
    let mut w = world(vec![npc(7, 36, 32, saying(&["Late."]))]);
    let near = w.join();
    let far = w.join_as("Far", t(100, 32));
    let mut lines = Vec::new();
    for _ in 0..400 * TICKS_PER_BEAT {
        let out = w.step_one();
        assert!(heard(&out, far).is_empty());
        let tick = w.world.tick_count();
        lines.extend(heard(&out, near).into_iter().map(|l| (tick, l)));
    }
    assert!(lines.len() >= 3, "{lines:?}");
    for (_, line) in &lines {
        assert_eq!(line, &(1, "Late.".to_string()));
    }
    for pair in lines.windows(2) {
        let beats = (pair[1].0 - pair[0].0) / TICKS_PER_BEAT;
        assert!(
            (REMARK_BEATS.0..=REMARK_BEATS.1).contains(&beats),
            "{beats}"
        );
    }
}

fn chatty() -> NpcLife {
    NpcLife {
        exchanges: vec![SceneExchange {
            with: 8,
            lines: vec!["Well?".into(), "No.".into(), "Right.".into()],
        }],
        ..NpcLife::default()
    }
}

#[test]
fn neighbours_hold_an_exchange_line_by_line() {
    let mut w = world(vec![
        npc(7, 36, 32, chatty()),
        npc(8, 38, 32, NpcLife::default()),
    ]);
    let c = w.join();
    let lines = listen(&mut w, c, 130);
    let said: Vec<(u32, &str)> = lines.iter().map(|l| (l.1, l.2.as_str())).collect();
    assert_eq!(said[..3], [(1, "Well?"), (2, "No."), (1, "Right.")]);
    assert_eq!(lines[1].0 - lines[0].0, LINE_BEATS * TICKS_PER_BEAT);
}

#[test]
fn nobody_shouts_an_exchange_across_the_town() {
    let mut life = chatty();
    life.says = vec!["Alone.".into()];
    let mut w = world(vec![
        npc(7, 36, 32, life),
        npc(8, 46, 32, NpcLife::default()),
    ]);
    let c = w.join();
    let lines = listen(&mut w, c, 400);
    assert!(
        !lines.is_empty() && lines.iter().all(|l| l.2 == "Alone."),
        "{lines:?}"
    );
}

#[test]
fn being_addressed_cuts_an_exchange_short() {
    let mut w = world(vec![
        npc(7, 33, 32, chatty()),
        npc(8, 35, 32, NpcLife::default()),
    ]);
    let c = w.join();
    let mut ticks = 0;
    while heard(&w.step_one(), c).is_empty() {
        ticks += 1;
        assert!(ticks < 200 * TICKS_PER_BEAT, "nobody spoke");
    }
    w.send(c, talk(1));
    assert!(listen(&mut w, c, 3 * LINE_BEATS).is_empty());
}
