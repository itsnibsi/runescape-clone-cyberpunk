//! The world: a pure, synchronous, deterministic state machine. See `docs/tech/tick-order.md`.
//!
//! No sockets, no tokio, no wall clock. The network layer turns messages into [`WorldInput`]s, calls
//! [`World::tick`] once per 600 ms and routes the returned [`Outbound`] messages.

pub mod demo;
pub mod player;

use player::{ConnId, Player, PlayerId};
use shared::collision::CollisionMap;
use shared::coords::TileCoord;
use shared::pathfinding::{advance, find_path};
use shared::protocol::{ClientMessage, EntityMove, ServerMessage};
use std::collections::{BTreeMap, VecDeque};

/// Default cap on client messages handled per player per tick; the rest are dropped.
pub const DEFAULT_MAX_INTENTS_PER_TICK: usize = 8;

pub struct WorldConfig {
    pub spawn: TileCoord,
    pub max_intents_per_player_per_tick: usize,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            spawn: TileCoord::new(32, 32, 0),
            max_intents_per_player_per_tick: DEFAULT_MAX_INTENTS_PER_TICK,
        }
    }
}

/// One entry of a tick's input queue, in arrival order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldInput {
    Join(ConnId),
    Intent(ConnId, ClientMessage),
    Leave(ConnId),
}

/// A message the world wants delivered to one connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outbound {
    pub conn: ConnId,
    pub msg: ServerMessage,
}

pub struct World {
    cfg: WorldConfig,
    tick: u64,
    collision: CollisionMap,
    players: BTreeMap<PlayerId, Player>,
    by_conn: BTreeMap<ConnId, PlayerId>,
    next_player: u32,
    pathfinds_last_tick: u32,
}

impl World {
    pub fn new(cfg: WorldConfig, collision: CollisionMap) -> World {
        World {
            cfg,
            tick: 0,
            collision,
            players: BTreeMap::new(),
            by_conn: BTreeMap::new(),
            next_player: 1,
            pathfinds_last_tick: 0,
        }
    }

    /// Run one full tick over `inputs`, in stage order, and return the messages to send.
    ///
    /// Stages implemented so far: input queue, movement, outbound sync. The full order is in
    /// `docs/tech/tick-order.md`.
    pub fn tick(&mut self, inputs: Vec<WorldInput>) -> Vec<Outbound> {
        self.tick += 1;
        let mut out = Vec::new();
        self.stage_input(inputs, &mut out);
        let moves = self.stage_movement();
        self.stage_sync(moves, &mut out);
        out
    }

    /// Stage 1: apply joins, leaves and intents in arrival order.
    ///
    /// Each connection gets at most `max_intents_per_player_per_tick` messages handled; the rest are dropped. A
    /// player's `WalkTo`s only record the latest target, and a single pathfind per player runs afterwards.
    fn stage_input(&mut self, inputs: Vec<WorldInput>, out: &mut Vec<Outbound>) {
        let mut handled: BTreeMap<ConnId, usize> = BTreeMap::new();
        let mut walk_targets: BTreeMap<PlayerId, (i32, i32, bool)> = BTreeMap::new();
        for input in inputs {
            match input {
                WorldInput::Join(conn) => self.join(conn, out),
                WorldInput::Leave(conn) => {
                    if let Some(id) = self.by_conn.remove(&conn) {
                        self.players.remove(&id);
                        walk_targets.remove(&id);
                    }
                }
                WorldInput::Intent(conn, msg) => {
                    let n = handled.entry(conn).or_insert(0);
                    *n += 1;
                    if *n > self.cfg.max_intents_per_player_per_tick {
                        tracing::debug!(?conn, "intent over per-tick cap dropped");
                        continue;
                    }
                    let (Some(&id), ClientMessage::WalkTo { x, y, run }) =
                        (self.by_conn.get(&conn), msg)
                    else {
                        continue;
                    };
                    walk_targets.insert(id, (x, y, run));
                }
            }
        }
        self.pathfinds_last_tick = 0;
        for (id, (x, y, run)) in walk_targets {
            let player = self
                .players
                .get_mut(&id)
                .expect("targets only for live players");
            // The plane always comes from the server's idea of the player, never from the client.
            let target = TileCoord::new(x, y, player.pos.plane);
            let result = find_path(&self.collision, player.pos, target);
            self.pathfinds_last_tick += 1;
            player.path = VecDeque::from(result.steps);
            player.run = run;
        }
    }

    fn join(&mut self, conn: ConnId, out: &mut Vec<Outbound>) {
        if self.by_conn.contains_key(&conn) {
            return;
        }
        let id = PlayerId(self.next_player);
        self.next_player += 1;
        let pos = self.cfg.spawn;
        self.players.insert(
            id,
            Player {
                id,
                conn,
                pos,
                path: VecDeque::new(),
                run: false,
            },
        );
        self.by_conn.insert(conn, id);
        out.push(Outbound {
            conn,
            msg: ServerMessage::Welcome {
                player_id: id.0,
                tick: self.tick,
                position: pos,
            },
        });
    }

    /// Stage 3: every player consumes 1 (walk) or 2 (run) tiles of its path, in player-id order.
    fn stage_movement(&mut self) -> Vec<EntityMove> {
        let mut moves = Vec::new();
        for player in self.players.values_mut() {
            let n = advance(player.path.make_contiguous(), player.run);
            if n == 0 {
                continue;
            }
            let steps: Vec<TileCoord> = player.path.drain(..n).collect();
            player.pos = *steps.last().expect("n > 0");
            moves.push(EntityMove {
                id: player.id.0,
                steps,
                run: player.run,
            });
        }
        moves
    }

    /// Stage 8: send this tick's movement to every connected player. No interest filtering yet.
    fn stage_sync(&self, moves: Vec<EntityMove>, out: &mut Vec<Outbound>) {
        if moves.is_empty() {
            return;
        }
        for player in self.players.values() {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Sync {
                    tick: self.tick,
                    moves: moves.clone(),
                },
            });
        }
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    pub fn player_for(&self, conn: ConnId) -> Option<PlayerId> {
        self.by_conn.get(&conn).copied()
    }

    pub fn player_pos(&self, id: PlayerId) -> Option<TileCoord> {
        self.players.get(&id).map(|p| p.pos)
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Pathfinds run during the most recent tick (diagnostics and the one-search-per-player bound).
    pub fn pathfinds_last_tick(&self) -> u32 {
        self.pathfinds_last_tick
    }

    /// Stable hash of the whole simulation state (FNV-1a; `std` hashers are not guaranteed stable).
    pub fn digest(&self) -> u64 {
        let mut h = Fnv::new();
        h.u64(self.tick);
        h.u64(self.next_player as u64);
        for p in self.players.values() {
            h.u64(p.id.0 as u64);
            h.u64(p.conn.0);
            h.tile(p.pos);
            h.u64(p.run as u64);
            h.u64(p.path.len() as u64);
            for &t in &p.path {
                h.tile(t);
            }
        }
        h.finish()
    }
}

struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }

    fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }

    fn tile(&mut self, t: TileCoord) {
        self.u64(t.x as u32 as u64);
        self.u64(t.y as u32 as u64);
        self.u64(t.plane as u64);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::demo::open_map;
    use super::*;
    use crate::harness::TestWorld;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use shared::collision::CollisionFlags;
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
        let out = w.step(1);
        assert_eq!(
            out,
            vec![Outbound {
                conn: c,
                msg: ServerMessage::Welcome {
                    player_id: 1,
                    tick: 1,
                    position: SPAWN
                }
            }]
        );
        assert_eq!(w.pos(c), SPAWN);
    }

    #[test]
    fn walk_moves_one_tile_per_tick() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.walk(c, 41, 32, false);
        let mut last_tick = 0;
        for i in 1..=9 {
            let out = w.step_one();
            assert_eq!(w.pos(c), t(32 + i, 32), "after {i} ticks");
            let s = syncs(&out, c);
            assert_eq!(s.len(), 1, "one sync per moving tick");
            assert!(s[0].0 > last_tick, "tick numbers increase");
            last_tick = s[0].0;
            assert_eq!(s[0].1.len(), 1);
            assert_eq!(s[0].1[0].steps, vec![t(32 + i, 32)]);
            assert!(!s[0].1[0].run);
        }
        assert!(syncs(&w.step(3), c).is_empty(), "no sync once idle");
        assert_eq!(w.pos(c), t(41, 32));
    }

    #[test]
    fn run_moves_two_tiles_per_tick() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.walk(c, 41, 32, true);
        let mut lens = Vec::new();
        for _ in 0..5 {
            let out = w.step_one();
            let s = syncs(&out, c);
            assert_eq!(s.len(), 1);
            assert!(s[0].1[0].run);
            lens.push(s[0].1[0].steps.len());
        }
        assert_eq!(lens, vec![2, 2, 2, 2, 1], "9 tiles in 5 ticks");
        assert_eq!(w.pos(c), t(41, 32));
        assert!(syncs(&w.step(1), c).is_empty());
    }

    #[test]
    fn intent_is_processed_the_tick_it_arrives() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.walk(c, 40, 32, false);
        w.step_one();
        assert_eq!(w.pos(c), t(33, 32));
    }

    #[test]
    fn new_walkto_replaces_path_mid_walk() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.walk(c, 41, 32, false);
        w.step(3);
        assert_eq!(w.pos(c), t(35, 32));
        w.walk(c, 35, 38, false);
        w.step(6);
        assert_eq!(w.pos(c), t(35, 38));
    }

    #[test]
    fn last_walkto_wins_within_one_tick() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.walk(c, 50, 32, false);
        w.walk(c, 32, 50, false);
        w.walk(c, 32, 40, false);
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 1);
        w.step(7);
        assert_eq!(w.pos(c), t(32, 40));
    }

    #[test]
    fn intents_over_cap_are_dropped() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        for i in 0..100 {
            w.walk(c, 32, 33 + i, false); // the 8th intent targets (32, 40)
        }
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 1);
        w.step(20);
        assert_eq!(w.pos(c), t(32, 40));
    }

    #[test]
    fn cap_is_per_player() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.step(1);
        for i in 0..20 {
            w.walk(a, 32, 33 + i, false);
        }
        w.walk(b, 40, 32, false);
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 2);
        w.step(10);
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
        w.step(1);
        w.walk(c, 38, 32, false);
        for _ in 0..12 {
            w.step_one();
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
        w.step(1);
        w.walk(c, 38, 32, false);
        w.step(10);
        assert_eq!(w.pos(c), t(37, 32));
    }

    #[test]
    fn walk_to_extreme_coordinates_does_not_panic() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        for (x, y) in [
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
            (i32::MIN, i32::MAX),
            (-1_000_000, 5),
            (0, 0),
        ] {
            w.walk(c, x, y, true);
            w.step(5);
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
        let out = w.step(2);
        assert!(out.is_empty());
        assert_eq!(w.world.player_count(), 0);
    }

    #[test]
    fn non_walk_intents_are_ignored() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.send(c, ClientMessage::Ping { nonce: 1 });
        let out = w.step(1);
        assert!(out.is_empty());
    }

    #[test]
    fn double_join_keeps_one_player() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.queued_join_again(c);
        w.step(1);
        assert_eq!(w.world.player_count(), 1);
    }

    #[test]
    fn leave_removes_player_and_clears_path() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step(1);
        w.leave(c);
        w.step(1);
        assert_eq!(w.world.player_count(), 0);
        assert_eq!(w.world.player_for(c), None);
    }

    #[test]
    fn leave_mid_path_then_more_ticks() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.step(1);
        w.walk(a, 45, 32, false);
        w.walk(b, 32, 45, false);
        w.step(2);
        w.leave(a);
        w.walk(a, 33, 33, false); // arrives after the leave in the same tick
        let out = w.step(5);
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
        w.step(1);
        w.walk(a, 36, 32, false);
        w.walk(b, 32, 36, false);
        let out = w.step_one();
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
        let mut w = TestWorld::with_map(WorldConfig::default(), super::demo::demo_map());
        let conns = [w.join(), w.join(), w.join()];
        for _ in 0..ticks {
            for &c in &conns {
                if rng.random_range(0..4) == 0 {
                    let (x, y) = (rng.random_range(10..60), rng.random_range(10..60));
                    w.walk(c, x, y, rng.random_range(0..2) == 0);
                }
            }
            w.step_one();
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
        w.step(1);
        let before = w.digest();
        w.walk(c, 40, 32, false);
        w.step(1);
        assert_ne!(before, w.digest());
    }
}
