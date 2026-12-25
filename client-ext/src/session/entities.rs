//! The client's view of entities and how they are animated between server ticks.
//!
//! Pure data and math: no Godot types, no IO. Time is passed in as `Instant`s so tests can drive it.
//!
//! Positions are tile indices as `f32` (the renderer adds 0.5 to centre on the tile). The server position is
//! authoritative; this only decides how the entity *glides* there. A step is played from when its message arrives, over
//! 600 ms walking or 300 ms running; early steps queue behind the current motion, late ones start on
//! arrival, and a backlog beyond [`MAX_BACKLOG`] fast-forwards. An entity never moves backwards and never past its last
//! server position.

use super::ClientEvent;
use crate::numeric::tile_f32;
use shared::constants::{
    RIDE_STEP_TICKS, TICK_MS, TICKS_PER_BEAT, cart_step_ticks, ride_step_ticks,
};
use shared::coords::TileCoord;
use shared::protocol::Pace;
use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

/// Most animation time an entity may have queued; more fast-forwards to the newest steps.
pub const MAX_BACKLOG: Duration = Duration::from_millis(2 * TICKS_PER_BEAT * TICK_MS);

/// How long after a step ends it still counts as moving, so a slightly late next one does not read as a stop.
const MOTION_GRACE: Duration = Duration::from_millis(TICK_MS);

/// What an entity is visibly doing, for choosing its animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Standing,
    Walking,
    Running,
    /// On a Line drone: carried along, not walking.
    Riding,
}

struct Seg {
    to: (f32, f32),
    dur: Duration,
    run: bool,
    ride: bool,
}

struct Entity {
    /// Last server position (after every queued step).
    tile: TileCoord,
    /// Position at `start`, before the first queued segment.
    pos: (f32, f32),
    start: Instant,
    segs: VecDeque<Seg>,
    /// Newest tick applied to this entity; older or repeated ticks are ignored.
    last_tick: u64,
    /// On a Line tram: it is carried, not animated, at [`RIDE_STEP_TICKS`] a tile but for the pulling away and braking.
    riding: bool,
    /// Tiles of the ride taken, and in all (0 if not told: no easing).
    ride_taken: u32,
    ride_total: u32,
    /// The ride is the slow cart a new character arrives on.
    cart: bool,
}

fn xy(t: TileCoord) -> (f32, f32) {
    (tile_f32(t.x), tile_f32(t.y))
}

impl Entity {
    fn new(tile: TileCoord, tick: u64, now: Instant) -> Self {
        Entity {
            tile,
            pos: xy(tile),
            start: now,
            segs: VecDeque::new(),
            last_tick: tick,
            riding: false,
            ride_taken: 0,
            ride_total: 0,
            cart: false,
        }
    }

    fn total(&self) -> Duration {
        self.segs.iter().map(|s| s.dur).sum()
    }

    /// Drop segments that finished by `now`, folding them into `pos`/`start`.
    fn advance_to(&mut self, now: Instant) {
        while let Some(front) = self.segs.front() {
            if self.start + front.dur <= now {
                self.start += front.dur;
                self.pos = front.to;
                self.segs.pop_front();
            } else {
                break;
            }
        }
        if self.segs.is_empty() && self.start < now {
            self.start = now;
        }
    }

    fn queue_steps(&mut self, steps: &[TileCoord], pace: Pace, tick: u64, now: Instant) {
        if steps.is_empty() {
            return;
        }
        self.advance_to(now);
        if self.segs.is_empty() {
            self.start = now;
        }
        for &s in steps {
            let ms = if self.riding && self.ride_total > 0 {
                let ticks = if self.cart {
                    cart_step_ticks(self.ride_taken, self.ride_total)
                } else {
                    ride_step_ticks(self.ride_taken, self.ride_total)
                };
                self.ride_taken += 1;
                ticks * TICK_MS
            } else if self.riding {
                RIDE_STEP_TICKS * TICK_MS
            } else {
                pace.tile_ms()
            };
            let dur = Duration::from_millis(ms);
            self.segs.push_back(Seg {
                to: xy(s),
                dur,
                run: pace != Pace::Walk,
                ride: self.riding,
            });
        }
        self.tile = *steps.last().expect("non-empty");
        self.last_tick = tick;
        // Too far behind: skip ahead to the newest steps instead of replaying a long queue.
        let elapsed = now.saturating_duration_since(self.start);
        if self.total().saturating_sub(elapsed) > MAX_BACKLOG {
            while self.total() > MAX_BACKLOG && self.segs.len() > 1 {
                self.pos = self.segs.pop_front().expect("len > 1").to;
            }
            self.start = now;
        }
    }

    fn motion_at(&self, now: Instant) -> Motion {
        let of = |seg: &Seg| {
            if seg.ride {
                Motion::Riding
            } else if seg.run {
                Motion::Running
            } else {
                Motion::Walking
            }
        };
        let mut left = now.saturating_duration_since(self.start);
        for seg in &self.segs {
            if left < seg.dur {
                return of(seg);
            }
            left -= seg.dur;
        }
        // Past the last step by `left`.
        match self.segs.back() {
            Some(seg) if left < MOTION_GRACE => of(seg),
            _ => Motion::Standing,
        }
    }

    fn position_at(&self, now: Instant) -> (f32, f32) {
        let mut cur = self.pos;
        let mut left = now.saturating_duration_since(self.start);
        for seg in &self.segs {
            if left >= seg.dur {
                left -= seg.dur;
                cur = seg.to;
            } else {
                let f = left.as_secs_f32() / seg.dur.as_secs_f32();
                return (
                    cur.0 + (seg.to.0 - cur.0) * f,
                    cur.1 + (seg.to.1 - cur.1) * f,
                );
            }
        }
        cur
    }
}

/// Every entity this client currently knows about, including the player itself.
#[derive(Default)]
pub struct EntityTable {
    entities: BTreeMap<u32, Entity>,
    own: Option<u32>,
    tick: u64,
}

impl EntityTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Fold one event into the table; `now` is when it arrived.
    pub fn apply(&mut self, event: &ClientEvent, now: Instant) {
        match event {
            ClientEvent::Welcome {
                player_id,
                tick,
                position,
            } => {
                self.own = Some(*player_id);
                self.tick = self.tick.max(*tick);
                self.entities
                    .insert(*player_id, Entity::new(*position, *tick, now));
            }
            ClientEvent::Teleported { at } => {
                if let Some(own) = self.own {
                    self.entities.insert(own, Entity::new(*at, self.tick, now));
                }
            }
            ClientEvent::Entered { tick, entities } => {
                self.tick = self.tick.max(*tick);
                for e in entities {
                    self.entities
                        .insert(e.id, Entity::new(e.position, *tick, now));
                }
            }
            ClientEvent::Left { tick, ids } => {
                self.tick = self.tick.max(*tick);
                for id in ids.iter().filter(|id| Some(**id) != self.own) {
                    self.entities.remove(id);
                }
            }
            ClientEvent::Moved { tick, moves } => {
                self.tick = self.tick.max(*tick);
                for m in moves {
                    if let Some(e) = self.entities.get_mut(&m.id)
                        && *tick > e.last_tick
                    {
                        e.queue_steps(&m.steps, m.pace, *tick, now);
                    }
                }
            }
            ClientEvent::Riding { entity, on } => {
                if let Some(e) = self.entities.get_mut(entity) {
                    e.riding = *on;
                    if !*on {
                        e.ride_taken = 0;
                        e.ride_total = 0;
                        e.cart = false;
                    }
                }
            }
            ClientEvent::RideStarted {
                entity,
                steps,
                cart,
                ..
            } => {
                if let Some(e) = self.entities.get_mut(entity) {
                    e.cart = *cart;
                    e.ride_taken = 0;
                    e.ride_total = u32::from(*steps);
                }
            }
            ClientEvent::Message { .. }
            | ClientEvent::ChannelChat { .. }
            | ClientEvent::Chat { .. }
            | ClientEvent::Inventory(_)
            | ClientEvent::Equipment(_)
            | ClientEvent::Shot { .. }
            | ClientEvent::BankOpened(_)
            | ClientEvent::Bank(_)
            | ClientEvent::BankClosed
            | ClientEvent::ShopOpened { .. }
            | ClientEvent::Departures { .. }
            | ClientEvent::Departing { .. }
            | ClientEvent::Shop(_)
            | ClientEvent::ShopClosed
            | ClientEvent::Trade { .. }
            | ClientEvent::TradeClosed { .. }
            | ClientEvent::ExchangeOpened { .. }
            | ClientEvent::Exchange(_)
            | ClientEvent::ExchangeClosed
            | ClientEvent::ExchangePrices { .. }
            | ClientEvent::MakeOpened(_)
            | ClientEvent::MakeClosed
            | ClientEvent::DialogueSay { .. }
            | ClientEvent::DialogueOptions { .. }
            | ClientEvent::DialogueClosed
            | ClientEvent::Appearance { .. }
            | ClientEvent::Ground { .. }
            | ClientEvent::Implants(_)
            | ClientEvent::Stats(_)
            | ClientEvent::Vars(_)
            | ClientEvent::Health { .. }
            | ClientEvent::Hit { .. }
            | ClientEvent::XpGained { .. }
            | ClientEvent::WindUp { .. }
            | ClientEvent::Working { .. }
            | ClientEvent::Facing { .. }
            | ClientEvent::Cache(_)
            | ClientEvent::Exhausted { .. }
            | ClientEvent::Layout(_)
            | ClientEvent::Pong { .. }
            | ClientEvent::TickStats { .. }
            | ClientEvent::PutOff(_)
            | ClientEvent::Disconnected(_) => {}
        }
    }

    /// Where to draw entity `id` at `now`, in tile indices.
    pub fn position_at(&self, id: u32, now: Instant) -> Option<(f32, f32)> {
        self.entities.get(&id).map(|e| e.position_at(now))
    }

    /// What entity `id` is visibly doing at `now`.
    pub fn motion_at(&self, id: u32, now: Instant) -> Motion {
        self.entities
            .get(&id)
            .map_or(Motion::Standing, |e| e.motion_at(now))
    }

    /// The entity's last server position.
    pub fn tile_of(&self, id: u32) -> Option<TileCoord> {
        self.entities.get(&id).map(|e| e.tile)
    }

    pub fn ids(&self) -> Vec<u32> {
        self.entities.keys().copied().collect()
    }

    pub fn own_id(&self) -> Option<u32> {
        self.own
    }

    /// Newest server tick seen.
    pub fn tick(&self) -> u64 {
        self.tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use shared::protocol::{EntityKind, EntityMove, EntityState};

    const MS: fn(u64) -> Duration = Duration::from_millis;

    fn t(x: i32, y: i32) -> TileCoord {
        TileCoord::new(x, y, 0)
    }

    fn welcome(table: &mut EntityTable, t0: Instant) {
        table.apply(
            &ClientEvent::Welcome {
                player_id: 1,
                tick: 1,
                position: t(32, 32),
            },
            t0,
        );
    }

    #[test]
    fn a_single_running_tile_glides_in_half_a_beat() {
        let t0 = Instant::now();
        let mut table = EntityTable::new();
        table.apply(
            &ClientEvent::Welcome {
                player_id: 1,
                tick: 1,
                position: TileCoord::new(32, 32, 0),
            },
            t0,
        );
        moved(&mut table, 2, 1, &[TileCoord::new(33, 32, 0)], true, t0);
        assert_eq!(table.position_at(1, t0 + MS(150)), Some((32.5, 32.0)));
        assert_eq!(table.position_at(1, t0 + MS(300)), Some((33.0, 32.0)));
    }

    /// A player (id 1) at (32, 32) that has just been told of one step.
    fn stepped(run: bool, t0: Instant) -> EntityTable {
        let mut table = EntityTable::new();
        table.apply(
            &ClientEvent::Welcome {
                player_id: 1,
                tick: 1,
                position: TileCoord::new(32, 32, 0),
            },
            t0,
        );
        moved(&mut table, 2, 1, &[TileCoord::new(33, 32, 0)], run, t0);
        table
    }

    #[test]
    fn motion_follows_the_step_being_drawn() {
        let t0 = Instant::now();
        let walking = stepped(false, t0);
        assert_eq!(walking.motion_at(1, t0 + MS(300)), Motion::Walking);
        assert_eq!(walking.motion_at(1, t0 + MS(900)), Motion::Standing);
        let running = stepped(true, t0);
        assert_eq!(running.motion_at(1, t0 + MS(150)), Motion::Running);
        assert_eq!(running.motion_at(1, t0 + MS(600)), Motion::Standing);
        assert_eq!(running.motion_at(99, t0), Motion::Standing);
        // A rider's steps take one tick and are carried, not walked.
        let mut rider = EntityTable::new();
        rider.apply(
            &ClientEvent::Welcome {
                player_id: 1,
                tick: 1,
                position: TileCoord::new(32, 32, 0),
            },
            t0,
        );
        rider.apply(
            &ClientEvent::Riding {
                entity: 1,
                on: true,
            },
            t0,
        );
        moved(&mut rider, 2, 1, &[TileCoord::new(33, 32, 0)], true, t0);
        assert_eq!(rider.motion_at(1, t0 + MS(100)), Motion::Riding);
        assert_eq!(rider.position_at(1, t0 + MS(50)), Some((32.5, 32.0)));
        assert_eq!(rider.position_at(1, t0 + MS(100)), Some((33.0, 32.0)));
    }

    #[test]
    fn a_late_next_step_does_not_flicker_to_standing() {
        let t0 = Instant::now();
        let mut table = stepped(false, t0);
        assert_eq!(table.motion_at(1, t0 + MS(680)), Motion::Walking);
        moved(
            &mut table,
            8,
            1,
            &[TileCoord::new(34, 32, 0)],
            false,
            t0 + MS(690),
        );
        assert_eq!(table.motion_at(1, t0 + MS(700)), Motion::Walking);
    }

    fn moved(
        table: &mut EntityTable,
        tick: u64,
        id: u32,
        steps: &[TileCoord],
        run: bool,
        at: Instant,
    ) {
        table.apply(
            &ClientEvent::Moved {
                tick,
                moves: vec![EntityMove {
                    id,
                    steps: steps.to_vec(),
                    pace: Pace::of_run(run),
                }],
            },
            at,
        );
    }

    fn x_at(table: &EntityTable, at: Instant) -> f32 {
        table.position_at(1, at).unwrap().0
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn welcome_places_the_player_without_animation() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        assert_eq!(table.own_id(), Some(1));
        assert_eq!(table.tick(), 1);
        assert_eq!(table.position_at(1, t0), Some((32.0, 32.0)));
        assert_eq!(table.position_at(1, t0 + MS(5000)), Some((32.0, 32.0)));
        assert_eq!(table.position_at(99, t0), None);
    }

    #[test]
    fn a_teleport_places_the_player_at_once_even_mid_walk() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32), t(34, 32)], false, t0);
        table.apply(&ClientEvent::Teleported { at: t(10, 20) }, t0 + MS(100));
        assert_eq!(table.position_at(1, t0 + MS(100)), Some((10.0, 20.0)));
        assert_eq!(table.position_at(1, t0 + MS(5000)), Some((10.0, 20.0)));
        assert_eq!(table.own_id(), Some(1));
        moved(&mut table, 3, 1, &[t(11, 20)], false, t0 + MS(200));
        assert!(
            approx(x_at(&table, t0 + MS(800)), 11.0),
            "walking carries on from there"
        );
    }

    #[test]
    fn walk_interpolates_one_tile_per_tick() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32)], false, t0);
        assert!(approx(x_at(&table, t0), 32.0));
        assert!(approx(x_at(&table, t0 + MS(300)), 32.5));
        assert!(approx(x_at(&table, t0 + MS(600)), 33.0));
        assert!(
            approx(x_at(&table, t0 + MS(5000)), 33.0),
            "holds at the server position"
        );
        assert_eq!(table.tile_of(1), Some(t(33, 32)));
    }

    #[test]
    fn run_splits_two_tiles_into_two_halves() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32), t(34, 32)], true, t0);
        assert!(approx(x_at(&table, t0 + MS(150)), 32.5));
        assert!(approx(x_at(&table, t0 + MS(300)), 33.0));
        assert!(approx(x_at(&table, t0 + MS(450)), 33.5));
        assert!(approx(x_at(&table, t0 + MS(600)), 34.0));
    }

    #[test]
    fn diagonal_steps_move_both_axes() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 33)], false, t0);
        let (x, y) = table.position_at(1, t0 + MS(300)).unwrap();
        assert!(approx(x, 32.5) && approx(y, 32.5));
    }

    #[test]
    fn ticks_arriving_on_time_chain_smoothly() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32)], false, t0);
        moved(&mut table, 3, 1, &[t(34, 32)], false, t0 + MS(600));
        assert!(approx(x_at(&table, t0 + MS(900)), 33.5));
        assert!(approx(x_at(&table, t0 + MS(1200)), 34.0));
    }

    #[test]
    fn early_arrival_queues_behind_the_current_motion() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32)], false, t0);
        moved(&mut table, 3, 1, &[t(34, 32)], false, t0 + MS(300)); // 300 ms early
        assert!(
            approx(x_at(&table, t0 + MS(450)), 32.75),
            "first tick is not cut short"
        );
        assert!(
            approx(x_at(&table, t0 + MS(900)), 33.5),
            "second tick starts when the first ends"
        );
    }

    #[test]
    fn late_arrival_holds_position_then_resumes_without_going_back() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32)], false, t0);
        moved(&mut table, 3, 1, &[t(34, 32)], false, t0 + MS(1000)); // 400 ms late
        assert!(
            approx(x_at(&table, t0 + MS(800)), 33.0),
            "waits at the last server position"
        );
        assert!(approx(x_at(&table, t0 + MS(1300)), 33.5));
    }

    #[test]
    fn duplicate_and_old_ticks_are_ignored() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 5, 1, &[t(33, 32)], false, t0);
        moved(&mut table, 5, 1, &[t(40, 32)], false, t0 + MS(10));
        moved(&mut table, 4, 1, &[t(41, 32)], false, t0 + MS(20));
        assert_eq!(table.tile_of(1), Some(t(33, 32)));
        assert!(approx(x_at(&table, t0 + MS(5000)), 33.0));
    }

    #[test]
    fn tick_gap_glides_instead_of_teleporting() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 1, &[t(33, 32)], false, t0);
        moved(&mut table, 5, 1, &[t(36, 32)], false, t0 + MS(600)); // ticks 3-4 were lost
        assert!(
            approx(x_at(&table, t0 + MS(900)), 34.5),
            "covers the gap over the tick, no jump"
        );
        assert!(approx(x_at(&table, t0 + MS(1200)), 36.0));
    }

    #[test]
    fn a_burst_fast_forwards_but_never_backwards() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        for i in 0..10_i32 {
            moved(
                &mut table,
                2 + u64::from(i.unsigned_abs()),
                1,
                &[t(33 + i, 32)],
                false,
                t0,
            ); // ten ticks at once
        }
        let mut last = x_at(&table, t0);
        assert!(
            last > 33.0,
            "skipped ahead instead of replaying 6 s of walking"
        );
        for ms in (0..3000).step_by(20) {
            let x = x_at(&table, t0 + MS(ms));
            assert!(x >= last - 1e-4 && x <= 42.0 + 1e-4, "x={x} at {ms} ms");
            last = x;
        }
        assert!(
            approx(x_at(&table, t0 + MS(1300)), 42.0),
            "arrives within the backlog cap"
        );
    }

    #[test]
    fn entered_places_entity_without_animation_and_left_removes_it() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        table.apply(
            &ClientEvent::Entered {
                tick: 3,
                entities: vec![EntityState {
                    id: 2,
                    position: t(40, 33),
                    kind: EntityKind::Player { name: "Two".into() },
                }],
            },
            t0,
        );
        assert_eq!(table.position_at(2, t0), Some((40.0, 33.0)));
        assert_eq!(table.ids(), vec![1, 2]);
        moved(&mut table, 3, 2, &[t(41, 33)], false, t0 + MS(10)); // the entering tick's move is stale
        assert_eq!(table.tile_of(2), Some(t(40, 33)));
        moved(&mut table, 4, 2, &[t(41, 33)], false, t0 + MS(20));
        assert_eq!(table.tile_of(2), Some(t(41, 33)));
        table.apply(
            &ClientEvent::Left {
                tick: 5,
                ids: vec![2],
            },
            t0,
        );
        assert_eq!(table.ids(), vec![1]);
        assert_eq!(table.position_at(2, t0), None);
    }

    #[test]
    fn moves_for_unknown_entities_are_ignored_and_the_player_cannot_be_removed() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        moved(&mut table, 2, 77, &[t(1, 1)], false, t0);
        assert_eq!(table.ids(), vec![1]);
        table.apply(
            &ClientEvent::Left {
                tick: 2,
                ids: vec![1],
            },
            t0,
        );
        assert_eq!(table.ids(), vec![1], "a Left for yourself is ignored");
    }

    #[test]
    fn entering_again_overwrites_the_old_state() {
        let (mut table, t0) = (EntityTable::new(), Instant::now());
        welcome(&mut table, t0);
        let enter = |x: i32, tick: u64| ClientEvent::Entered {
            tick,
            entities: vec![EntityState {
                id: 2,
                position: t(x, 32),
                kind: EntityKind::Player { name: "Two".into() },
            }],
        };
        table.apply(&enter(40, 2), t0);
        moved(&mut table, 3, 2, &[t(41, 32)], false, t0);
        table.apply(&enter(50, 4), t0 + MS(100));
        assert_eq!(table.position_at(2, t0 + MS(100)), Some((50.0, 32.0)));
    }

    /// Straight walk east with seeded random arrival jitter and run/walk mix: the drawn x never decreases, never
    /// exceeds the newest server position, and ends on the target.
    #[test]
    fn jittery_walk_never_goes_backwards_or_overshoots() {
        for seed in 0..50 {
            let mut rng = StdRng::seed_from_u64(seed);
            let (mut table, t0) = (EntityTable::new(), Instant::now());
            welcome(&mut table, t0);
            let mut arrivals = Vec::new();
            let mut x = 32;
            let mut prev = 0i64;
            for k in 0..30u64 {
                let jitter = rng.random_range(-250i64..250);
                let at = (i64::try_from(k).unwrap() * 600 + jitter).max(prev);
                prev = at;
                let run = rng.random_range(0..2) == 0;
                let steps: Vec<TileCoord> = (0..if run { 2 } else { 1 })
                    .map(|_| {
                        x += 1;
                        t(x, 32)
                    })
                    .collect();
                arrivals.push((k + 2, steps, run, at));
            }
            let mut events = arrivals.iter().peekable();
            let mut last_x = 32.0f32;
            for ms in (0..24_000i64).step_by(10) {
                while let Some((tick, steps, run, at)) = events.peek() {
                    if *at > ms {
                        break;
                    }
                    moved(
                        &mut table,
                        *tick,
                        1,
                        steps,
                        *run,
                        t0 + MS(u64::try_from(*at).unwrap()),
                    );
                    events.next();
                }
                let now_x = x_at(&table, t0 + MS(u64::try_from(ms).unwrap()));
                let server_x = tile_f32(table.tile_of(1).unwrap().x);
                assert!(
                    now_x >= last_x - 1e-4,
                    "seed {seed}: went back {last_x} -> {now_x} at {ms} ms"
                );
                assert!(
                    now_x <= server_x + 1e-4,
                    "seed {seed}: overshoot {now_x} > {server_x}"
                );
                last_x = now_x;
            }
            assert!(
                approx(last_x, tile_f32(x)),
                "seed {seed}: ended at {last_x}, target {x}"
            );
        }
    }
}
