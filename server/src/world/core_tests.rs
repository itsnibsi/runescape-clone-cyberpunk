use super::demo::open_map;
use super::*;
use crate::harness::TestWorld;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use shared::collision::CollisionFlags;
use shared::constants::MAX_LAYOUT_BYTES;
use shared::protocol::{EntityMove, ServerMessage};

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

const SPAWN: TileCoord = TileCoord::new(32, 32, 0);

/// Moves reported to `conn` in this batch of outbound messages.
fn syncs(out: &[Outbound], conn: ConnId) -> Vec<(u64, Vec<EntityMove>)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::Sync { tick, moves } => Some((*tick, moves.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn join_sends_welcome_at_spawn() {
    let mut w = TestWorld::new();
    let c = w.join();
    let out = w.beats(1);
    let welcome = ServerMessage::Welcome {
        player_id: 1,
        tick: 1,
        position: SPAWN,
    };
    let health = ServerMessage::Health {
        entity: 1,
        current: 100,
        max: 100,
    };
    let energy = ServerMessage::RunEnergy { energy: 10_000 };
    let charge = ServerMessage::Charge { percent: 100 };
    let all = [welcome, health, energy, charge];
    assert_eq!(out, all.map(|msg| Outbound { conn: c, msg }));
    assert_eq!(w.pos(c), SPAWN);
}

#[test]
fn walk_moves_one_tile_per_beat() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.walk(c, 41, 32, false);
    let mut last_tick = 0;
    for i in 1..=9 {
        let out = w.beat();
        assert_eq!(w.pos(c), t(32 + i, 32), "after {i} beats");
        let s = syncs(&out, c);
        assert_eq!(s.len(), 1, "one sync per step");
        assert!(s[0].0 > last_tick, "tick numbers increase");
        last_tick = s[0].0;
        assert_eq!(s[0].1.len(), 1);
        assert_eq!(s[0].1[0].steps, vec![t(32 + i, 32)]);
        assert!(!s[0].1[0].run);
    }
    assert!(syncs(&w.beats(3), c).is_empty(), "no sync once idle");
    assert_eq!(w.pos(c), t(41, 32));
}

#[test]
fn running_moves_a_tile_every_half_beat() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.walk(c, 41, 32, true);
    for i in 1..=9 {
        let s = syncs(&w.step(3), c);
        assert_eq!(s.len(), 1, "after {i} half beats");
        assert_eq!(s[0].1[0].steps, vec![t(32 + i, 32)]);
        assert!(s[0].1[0].run);
    }
    assert!(syncs(&w.beats(1), c).is_empty());
}

#[test]
fn intent_is_processed_the_tick_it_arrives() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.walk(c, 40, 32, false);
    w.beat();
    assert_eq!(w.pos(c), t(33, 32));
}

#[test]
fn new_walkto_replaces_path_mid_walk() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.walk(c, 41, 32, false);
    w.beats(3);
    assert_eq!(w.pos(c), t(35, 32));
    w.walk(c, 35, 38, false);
    w.beats(6);
    assert_eq!(w.pos(c), t(35, 38));
}

#[test]
fn last_walkto_wins_within_one_tick() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.walk(c, 50, 32, false);
    w.walk(c, 32, 50, false);
    w.walk(c, 32, 40, false);
    w.step_one();
    assert_eq!(w.world.pathfinds_last_tick(), 1);
    w.beats(7);
    assert_eq!(w.pos(c), t(32, 40));
}

#[test]
fn intents_over_cap_are_dropped() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    for i in 0..100 {
        w.walk(c, 32, 33 + i, false); // the 4th intent targets (32, 36)
    }
    w.step_one();
    assert_eq!(w.world.pathfinds_last_tick(), 1);
    w.beats(20);
    assert_eq!(w.pos(c), t(32, 36));
}

#[test]
fn cap_is_per_player() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    w.beats(1);
    for i in 0..20 {
        w.walk(a, 32, 33 + i, false);
    }
    w.walk(b, 40, 32, false);
    w.step_one();
    assert_eq!(w.world.pathfinds_last_tick(), 2);
    w.beats(10);
    assert_eq!(w.pos(b), t(40, 32));
}

#[test]
fn walk_around_wall() {
    let mut map = open_map();
    for y in 30..=34 {
        map.add(t(35, y), CollisionFlags::BLOCKED);
    }
    let mut w = TestWorld::with_map(WorldConfig::default(), map);
    let c = w.join();
    w.beats(1);
    w.walk(c, 38, 32, false);
    for _ in 0..12 {
        w.beat();
        let p = w.pos(c);
        assert!(
            !(p.x == 35 && (30..=34).contains(&p.y)),
            "walked into the wall at {p:?}"
        );
    }
    assert_eq!(w.pos(c), t(38, 32));
}

#[test]
fn walk_to_blocked_tile_stops_adjacent() {
    let mut map = open_map();
    map.add(t(38, 32), CollisionFlags::BLOCKED);
    let mut w = TestWorld::with_map(WorldConfig::default(), map);
    let c = w.join();
    w.beats(1);
    w.walk(c, 38, 32, false);
    w.beats(10);
    assert_eq!(w.pos(c), t(37, 32));
}

#[test]
fn walk_to_extreme_coordinates_does_not_panic() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    for (x, y) in [
        (i32::MIN, i32::MIN),
        (i32::MAX, i32::MAX),
        (i32::MIN, i32::MAX),
        (-1_000_000, 5),
        (0, 0),
    ] {
        w.walk(c, x, y, true);
        w.beats(5);
        let p = w.pos(c);
        assert_eq!(p.plane, 0);
        assert!(
            !w.world.collision.get(p).contains(CollisionFlags::BLOCKED),
            "{p:?}"
        );
    }
}

#[test]
fn walkto_before_join_is_ignored() {
    let mut w = TestWorld::new();
    let ghost = ConnId(99);
    w.walk(ghost, 40, 32, false);
    let out = w.beats(2);
    assert!(out.is_empty());
    assert_eq!(w.world.player_count(), 0);
}

#[test]
fn non_walk_intents_are_ignored() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.send(c, ClientMessage::Ping { nonce: 1 });
    let out = w.beats(1);
    assert!(out.is_empty());
}

#[test]
fn double_join_keeps_one_player() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.queued_join_again(c);
    w.beats(1);
    assert_eq!(w.world.player_count(), 1);
}

#[test]
fn leave_removes_player_and_clears_path() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    w.leave(c);
    w.beats(1);
    assert_eq!(w.world.player_count(), 0);
    assert_eq!(w.world.player_for(c), None);
}

#[test]
fn leave_mid_path_then_more_ticks() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    w.beats(1);
    w.walk(a, 45, 32, false);
    w.walk(b, 32, 45, false);
    w.beats(2);
    w.leave(a);
    w.walk(a, 33, 33, false); // arrives after the leave in the same tick
    let out = w.beats(5);
    assert!(
        syncs(&out, a).is_empty(),
        "nothing is sent to a departed connection"
    );
    assert_eq!(w.world.player_count(), 1);
    assert_eq!(w.pos(b), t(32, 39));
}

#[test]
fn players_walk_independently_and_see_each_others_moves() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    w.beats(1);
    w.walk(a, 36, 32, false);
    w.walk(b, 32, 36, false);
    let out = w.beat();
    for conn in [a, b] {
        let s = syncs(&out, conn);
        assert_eq!(
            s[0].1.len(),
            2,
            "no interest filtering yet: both movers listed"
        );
        assert!(s[0].1[0].id < s[0].1[1].id, "ordered by player id");
    }
}

/// Scripted random play: same seed = same inputs.
fn play(seed: u64, ticks: u32) -> u64 {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut w = TestWorld::with_map(WorldConfig::default(), demo::demo_map());
    let conns = [w.join(), w.join(), w.join()];
    for _ in 0..ticks {
        for &c in &conns {
            if rng.random_range(0..4) == 0 {
                let (x, y) = (rng.random_range(10..60), rng.random_range(10..60));
                w.walk(c, x, y, rng.random_range(0..2) == 0);
            }
        }
        w.beat();
    }
    w.digest()
}

#[test]
fn same_inputs_same_digest() {
    assert_eq!(play(42, 200), play(42, 200));
}

#[test]
fn different_inputs_different_digest() {
    assert_ne!(play(42, 200), play(43, 200));
}

#[test]
fn digest_changes_as_the_world_changes() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.beats(1);
    let before = w.digest();
    w.walk(c, 40, 32, false);
    w.beats(1);
    assert_ne!(before, w.digest());
}

// ---- interest management ----

use shared::protocol::EntityState;

/// `(entered, left)` of every `Visibility` message sent to `conn`, in order.
fn visibility(out: &[Outbound], conn: ConnId) -> Vec<(Vec<EntityState>, Vec<u32>)> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match &o.msg {
            ServerMessage::Visibility { entered, left, .. } => {
                Some((entered.clone(), left.clone()))
            }
            _ => None,
        })
        .collect()
}

fn entered_ids(v: &[(Vec<EntityState>, Vec<u32>)]) -> Vec<u32> {
    v.iter().flat_map(|(e, _)| e.iter().map(|s| s.id)).collect()
}

fn left_ids(v: &[(Vec<EntityState>, Vec<u32>)]) -> Vec<u32> {
    v.iter().flat_map(|(_, l)| l.iter().copied()).collect()
}

/// Kinds of this conn's messages in send order: W(elcome), V(isibility), S(ync).
fn kinds(out: &[Outbound], conn: ConnId) -> String {
    out.iter()
        .filter(|o| o.conn == conn)
        // Run energy, health and charge have their own tests.
        .filter(|o| {
            !matches!(
                o.msg,
                ServerMessage::RunEnergy { .. }
                    | ServerMessage::Health { .. }
                    | ServerMessage::Charge { .. }
            )
        })
        .map(|o| match o.msg {
            ServerMessage::Welcome { .. } => 'W',
            ServerMessage::Visibility { .. } => 'V',
            ServerMessage::Sync { .. } => 'S',
            _ => '?',
        })
        .collect()
}

#[test]
fn join_next_to_existing_player_announces_both_ways_once() {
    let mut w = TestWorld::new();
    let a = w.join();
    w.beats(1);
    let b = w.join();
    let out = w.beat();
    assert_eq!(
        visibility(&out, a),
        vec![(
            vec![EntityState {
                id: 2,
                position: SPAWN,
                kind: EntityKind::Player {
                    name: "Player 2".into()
                },
            }],
            vec![]
        )]
    );
    assert_eq!(
        visibility(&out, b),
        vec![(
            vec![EntityState {
                id: 1,
                position: SPAWN,
                kind: EntityKind::Player {
                    name: "Player 1".into()
                },
            }],
            vec![]
        )]
    );
    assert!(
        visibility(&w.beats(5), a).is_empty(),
        "announced once, not every tick"
    );
}

#[test]
fn join_far_away_is_silent() {
    let mut w = TestWorld::new();
    let a = w.join();
    w.beats(1);
    w.tele(a, 100, 32); // 68 tiles from the spawn
    let b = w.join();
    let out = w.beats(3);
    assert!(visibility(&out, a).is_empty());
    assert!(visibility(&out, b).is_empty());
}

#[test]
fn nobody_is_told_about_themselves() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    let out = w.beats(3);
    assert_eq!(entered_ids(&visibility(&out, a)), vec![2]);
    assert_eq!(entered_ids(&visibility(&out, b)), vec![1]);
}

#[test]
fn welcome_is_followed_by_visibility_with_players_already_in_range() {
    let mut w = TestWorld::new();
    let a = w.join();
    w.beats(1);
    let b = w.join();
    let out = w.beat();
    assert_eq!(kinds(&out, b), "WV");
    assert_eq!(kinds(&out, a), "V");
}

#[test]
fn sync_lists_only_visible_movers_plus_own_move() {
    let mut w = TestWorld::new();
    let (a, b, c) = (w.join(), w.join(), w.join());
    w.beats(1);
    w.tele(c, 100, 32);
    w.beats(1); // visibility settles: C is out of A's and B's view
    w.walk(a, 36, 32, false);
    w.walk(b, 32, 36, false);
    w.walk(c, 100, 36, false);
    let out = w.beat();
    let ids = |conn| -> Vec<u32> {
        syncs(&out, conn)
            .into_iter()
            .flat_map(|s| s.1.into_iter().map(|m| m.id))
            .collect()
    };
    assert_eq!(ids(a), vec![1, 2]);
    assert_eq!(ids(b), vec![1, 2]);
    assert_eq!(ids(c), vec![3], "C sees only itself");
}

#[test]
fn entering_entity_is_announced_at_its_post_move_position_without_a_move() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    w.beats(1);
    w.tele(b, 75, 32); // 43 tiles east of A
    w.beats(1);
    w.walk(b, 65, 32, false);
    let mut out = w.beats(2); // B at 74 then 73: still out of range (42, 41)
    assert!(visibility(&out, a).is_empty());
    assert!(syncs(&out, a).is_empty(), "B's moves are invisible to A");
    out = w.beat(); // B reaches 72: distance 40, enters
    assert_eq!(
        visibility(&out, a),
        vec![(
            vec![EntityState {
                id: 2,
                position: t(72, 32),
                kind: EntityKind::Player {
                    name: "Player 2".into()
                },
            }],
            vec![]
        )]
    );
    assert!(
        syncs(&out, a).is_empty(),
        "the entering tick carries no move for B"
    );
    out = w.beat(); // B reaches 71
    let s = syncs(&out, a);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].1[0].steps, vec![t(71, 32)]);
    let _ = b;
}

#[test]
fn leaving_entity_gets_a_left_and_no_move() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    w.beats(1);
    w.tele(b, 72, 32); // 40 tiles away: known
    w.beats(1);
    w.walk(b, 85, 32, false);
    let out = w.beats(2); // 73 (41: kept), 74 (42: leaves)
    assert_eq!(left_ids(&visibility(&out, a)), vec![2]);
    let moves_for_b: usize = syncs(&out, a)
        .iter()
        .flat_map(|s| s.1.iter())
        .filter(|m| m.id == 2)
        .count();
    assert_eq!(
        moves_for_b, 1,
        "only the tick where B was still known carries its move (to 73)"
    );
    assert!(syncs(&w.beats(5), a).is_empty());
}

#[test]
fn no_flapping_at_the_edge() {
    let mut w = TestWorld::new();
    let (a, b) = (w.join(), w.join());
    w.beats(1);
    w.tele(b, 100, 32); // start from "not known": B goes away first
    w.beats(1);
    w.tele(b, 72, 32); // 40 tiles: enters
    let mut all = w.beat();
    for i in 0..20 {
        w.tele(b, if i % 2 == 0 { 73 } else { 72 }, 32); // distance 41, 40, 41, ...
        all.extend(w.beat());
    }
    let v = visibility(&all, a);
    assert_eq!(entered_ids(&v), vec![2], "exactly one Entered");
    assert!(left_ids(&v).is_empty());
}

#[test]
fn leave_while_visible_sends_left_to_every_observer() {
    let mut w = TestWorld::new();
    let (a, b, c) = (w.join(), w.join(), w.join());
    w.beats(2);
    w.leave(b);
    let out = w.beat();
    assert_eq!(left_ids(&visibility(&out, a)), vec![2]);
    assert_eq!(left_ids(&visibility(&out, c)), vec![2]);
    assert!(
        out.iter().all(|o| o.conn != b),
        "nothing goes to the departed connection"
    );
    assert!(visibility(&w.beats(5), a).is_empty(), "told once");
}

#[test]
fn leave_while_not_visible_sends_nothing() {
    let mut w = TestWorld::new();
    let (a, b, c) = (w.join(), w.join(), w.join());
    w.beats(1);
    w.tele(c, 100, 32);
    w.beats(2);
    w.leave(b);
    let out = w.beat();
    assert_eq!(left_ids(&visibility(&out, a)), vec![2]);
    assert!(visibility(&out, c).is_empty());
}

#[test]
fn digest_covers_known_sets() {
    // Same positions and tick count, different history: in X, A kept B in view as it sat 41 tiles away; in Y, B
    // arrived at 41 tiles after both were out of view, which is too far to enter.
    let build = |known: bool| {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        if known {
            w.tele(b, 73, 32);
            w.beats(2);
        } else {
            w.tele(a, 150, 32);
            w.tele(b, 73, 32);
            w.beats(1);
            w.tele(a, 32, 32);
            w.beats(1);
        }
        w
    };
    let (x, y) = (build(true), build(false));
    for c in [ConnId(1), ConnId(2)] {
        assert_eq!(x.pos(c), y.pos(c));
    }
    assert_eq!(x.world.tick_count(), y.world.tick_count());
    assert_ne!(x.digest(), y.digest());
}

// ---- persistence: profiles, saves ----

#[test]
fn joining_player_appears_at_the_saved_position() {
    let mut w = TestWorld::new();
    let c = w.join_as("Mara Voss", t(45, 30));
    let out = w.beat();
    assert_eq!(w.pos(c), t(45, 30));
    assert!(out.iter().any(|o| matches!(
        o.msg,
        ServerMessage::Welcome { position, .. } if position == t(45, 30)
    )));
}

#[test]
fn unusable_saved_positions_fall_back_to_the_spawn() {
    let mut w = TestWorld::with_map(WorldConfig::default(), demo::demo_map());
    let blocked = w.join_as("Blocked", t(40, 30)); // the demo fence
    let unloaded = w.join_as("Unloaded", t(100_000, 100_000));
    let other_plane = w.join_as("Roof", TileCoord::new(32, 32, 2)); // plane 2 is not loaded
    w.beat();
    for c in [blocked, unloaded, other_plane] {
        assert_eq!(w.pos(c), t(32, 32));
    }
}

#[test]
fn characters_saved_off_the_exported_map_start_at_its_spawn() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let defs = shared::content::load_defs(&root).unwrap();
    let map = shared::map::load_maps(&root, &defs).ok().unwrap();
    let cfg = WorldConfig {
        spawn: map.spawn,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_map(cfg, map.collision);
    // Far outside any map, as a save from the old endless grid could be.
    let wanderer = w.join_as("Wanderer", t(-1000, -1000));
    w.beat();
    assert_eq!(w.pos(wanderer), map.spawn);
}

#[test]
fn leave_queues_exactly_one_save_with_the_last_position() {
    let mut w = TestWorld::new();
    let c = w.join_as("Bob Smith", t(32, 32));
    w.walk(c, 36, 32, false);
    w.beats(2);
    w.world.drain_saves();
    w.leave(c);
    w.beat();
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].character_id, 1);
    assert_eq!(saves[0].snapshot.position, t(34, 32));
    assert!(w.world.drain_saves().is_empty(), "drained");
}

#[test]
fn leaving_in_the_same_tick_as_a_walk_saves_the_pre_walk_position() {
    let mut w = TestWorld::new();
    let c = w.join_as("Bob Smith", t(32, 32));
    w.beat();
    w.world.drain_saves();
    w.walk(c, 40, 32, true);
    w.leave(c);
    w.beat();
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0].snapshot.position, t(32, 32));
}

#[test]
fn autosave_saves_each_player_every_interval_one_per_tick() {
    let mut w = TestWorld::new();
    let conns: Vec<_> = (0..5)
        .map(|i| w.join_as(&format!("Char {i}"), t(32, 32)))
        .collect();
    let mut counts: BTreeMap<i64, u32> = BTreeMap::new();
    for _ in 0..3 * DEFAULT_AUTOSAVE_TICKS {
        w.step_one();
        let saves = w.world.drain_saves();
        assert!(
            saves.len() <= 1,
            "staggered: {} saves in tick {}",
            saves.len(),
            w.world.tick_count()
        );
        for s in saves {
            *counts.entry(s.character_id).or_default() += 1;
        }
    }
    assert_eq!(conns.len(), 5);
    assert_eq!(counts.len(), 5);
    assert!(counts.values().all(|&n| n == 3), "{counts:?}");
}

#[test]
fn autosave_can_be_disabled_and_skips_players_who_left() {
    let cfg = WorldConfig {
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_map(cfg, open_map());
    w.join();
    w.beats(500);
    assert!(w.world.drain_saves().is_empty());

    let mut w = TestWorld::new();
    let c = w.join();
    w.leave(c);
    w.beats(1);
    w.world.drain_saves();
    w.beats(300);
    assert!(
        w.world.drain_saves().is_empty(),
        "no autosaves for a player who left"
    );
}

fn layouts_sent(out: &[Outbound]) -> Vec<String> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::Layout { layout } => Some(layout.clone()),
            _ => None,
        })
        .collect()
}

fn set_layout(w: &mut TestWorld, c: ConnId, text: &str) {
    w.send(
        c,
        ClientMessage::SetLayout {
            layout: text.into(),
        },
    );
}

fn saved_layout_on_leave(w: &mut TestWorld, c: ConnId) -> String {
    w.world.drain_saves();
    w.leave(c);
    w.step_one();
    w.world.drain_saves()[0].snapshot.layout.clone()
}

#[test]
fn a_layout_is_saved_on_leave() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.step_one();
    set_layout(&mut w, c, "mine");
    w.step_one();
    assert_eq!(saved_layout_on_leave(&mut w, c), "mine");
}

#[test]
fn a_saved_layout_is_sent_after_welcome() {
    let mut w = TestWorld::new();
    let kept = w.join_with_layout("mine");
    let out = w.step_one();
    assert!(matches!(out[0].msg, ServerMessage::Welcome { .. }));
    assert_eq!(
        out[1],
        Outbound {
            conn: kept,
            msg: ServerMessage::Layout {
                layout: "mine".into()
            }
        }
    );
    w.join();
    assert!(
        layouts_sent(&w.step_one()).is_empty(),
        "nothing to send for an empty layout"
    );
}

#[test]
fn an_oversize_layout_is_ignored() {
    let mut w = TestWorld::new();
    let c = w.join_with_layout("old");
    w.step_one();
    set_layout(&mut w, c, &"x".repeat(MAX_LAYOUT_BYTES + 1));
    w.step_one();
    assert_eq!(saved_layout_on_leave(&mut w, c), "old");

    let c = w.join();
    w.step_one();
    let full = "x".repeat(MAX_LAYOUT_BYTES);
    set_layout(&mut w, c, &full);
    w.step_one();
    assert_eq!(saved_layout_on_leave(&mut w, c), full);
    assert_eq!(MAX_LAYOUT_BYTES, 8192);
}

#[test]
fn saves_for_all_covers_every_player() {
    let mut w = TestWorld::new();
    w.join();
    w.join();
    w.beat();
    let mut ids: Vec<i64> = w
        .world
        .saves_for_all()
        .iter()
        .map(|s| s.character_id)
        .collect();
    ids.sort();
    assert_eq!(ids, vec![1, 2]);
}

#[test]
fn digest_covers_character_id_and_name() {
    let build = |name: &str| {
        let mut w = TestWorld::new();
        w.join_as(name, t(32, 32));
        w.beat();
        w.digest()
    };
    assert_eq!(build("Alice"), build("Alice"));
    assert_ne!(build("Alice"), build("Alicf"));
}

#[test]
fn visibility_announces_real_names() {
    let mut w = TestWorld::new();
    let a = w.join_as("Alice", t(32, 32));
    w.join_as("Bob Smith", t(33, 32));
    let out = w.beat();
    let v = visibility(&out, a);
    assert_eq!(
        v[0].0[0].kind,
        EntityKind::Player {
            name: "Bob Smith".into()
        }
    );
}
