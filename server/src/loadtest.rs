//! A repeatable load for the tick: N players and M extra creatures on the real content, doing seeded, realistic things
//! (walking, gathering, fighting, talking), with every tick timed per stage group. Used by `bench_tick` and by the
//! regression guard in `loadtest_tests`.
//!
//! Wall-clock time is read here and in `World`'s stage clock only to report it; nothing read from a clock ever feeds back
//! into the simulation, so the same [`Load`] always produces the same world (see [`Run::digest`]).

use crate::harness::TestWorld;
use crate::setup::build_world_with;
use crate::world::clock::GROUPS;
use crate::world::player::ConnId;
use shared::coords::TileCoord;
use shared::protocol::ClientMessage;
use std::path::Path;
use std::time::{Duration, Instant};

/// What to run.
#[derive(Clone, Debug)]
pub struct Load {
    pub players: usize,
    /// Creatures added on top of the ones the content places.
    pub npcs: usize,
    /// Ticks measured, after `warmup` ticks that are not.
    pub ticks: u32,
    pub warmup: u32,
    pub seed: u64,
    /// Players and added creatures are scattered over a square this many tiles on a side, around the Junction.
    pub area: i32,
    /// Chance in a hundred, per player per tick, of issuing a new order.
    pub activity: u64,
    /// Share in a hundred of the players who steer themselves, on the move every tick, on top of their orders.
    pub steering: u64,
    /// Run it as an online server does (`WorldConfig::online`).
    pub online: bool,
}

impl Default for Load {
    fn default() -> Self {
        Self {
            players: 50,
            npcs: 100,
            ticks: 200,
            warmup: 30,
            seed: 1,
            area: 120,
            activity: 10,
            steering: 0,
            online: false,
        }
    }
}

/// Mean and tail of a set of durations, in microseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub mean: u64,
    pub p95: u64,
    pub p99: u64,
    pub max: u64,
}

impl Stats {
    pub fn of(mut micros: Vec<u64>) -> Stats {
        if micros.is_empty() {
            return Stats::default();
        }
        micros.sort_unstable();
        let at = |per_cent: usize| micros[(micros.len() * per_cent / 100).min(micros.len() - 1)];
        Stats {
            mean: micros.iter().sum::<u64>() / micros.len() as u64,
            p95: at(95),
            p99: at(99),
            max: micros[micros.len() - 1],
        }
    }
}

/// The outcome of one [`run`].
#[derive(Clone, Debug)]
pub struct Run {
    pub load: Load,
    /// Creatures in the world while measuring (content plus added).
    pub npcs_total: usize,
    /// One entry per `world::clock::GROUPS` name.
    pub groups: Vec<(&'static str, Stats)>,
    /// `World::tick` as a whole.
    pub tick: Stats,
    /// Encoding every outbound message with the wire codec, as the network layer would.
    pub encode: Stats,
    pub messages_per_tick: u64,
    pub bytes_per_tick: u64,
    pub pathfinds_per_tick: u64,
    /// Hash of the world after the last tick: equal for equal loads.
    pub digest: u64,
    /// FNV-1a over every encoded outbound message of the measured ticks, in order: proves a change to the tick left
    /// what clients are sent untouched.
    pub out_hash: u64,
}

/// SplitMix64, kept apart from the world's own generator so the driver never touches the simulation's randomness.
struct Driver(u64);

impl Driver {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }

    fn offset(&mut self, radius: i32) -> i32 {
        let span = u64::from(radius.unsigned_abs()) * 2 + 1;
        let drawn = i64::try_from(self.below(span)).unwrap_or(0);
        i32::try_from(drawn - i64::from(radius)).unwrap_or(0)
    }

    /// A uniform index into a collection of `len` (0 when it is empty).
    fn index(&mut self, len: usize) -> usize {
        usize::try_from(self.below(len as u64)).unwrap_or(0)
    }
}

fn ok_micros(d: Duration) -> u64 {
    u64::try_from(d.as_micros()).unwrap_or(u64::MAX)
}

/// An open tile in the square around `centre`, or `None` after a fair number of tries.
fn open_tile(w: &TestWorld, d: &mut Driver, centre: TileCoord, area: i32) -> Option<TileCoord> {
    (0..64).find_map(|_| {
        let tile = TileCoord::new(
            centre.x + d.offset(area / 2),
            centre.y + d.offset(area / 2),
            centre.plane,
        );
        w.world.is_open(tile).then_some(tile)
    })
}

/// Build the world, populate it, and drive `load.ticks` measured ticks.
pub fn run(content: &Path, load: &Load) -> Result<Run, String> {
    let mut w = TestWorld::from_world(build_world_with(content, load.seed, true, load.online)?);
    let centre = shared::anchors::find("junction")
        .ok_or("no anchor junction")?
        .tile();
    let mut d = Driver(load.seed ^ 0xd1ce_5eed);
    let keys = w.world.bestiary_keys();
    let mut placed = 0;
    let mut tries = 0;
    while placed < load.npcs && !keys.is_empty() && tries < load.npcs * 20 {
        tries += 1;
        if let Some(at) = open_tile(&w, &mut d, centre, load.area) {
            let key = &keys[placed % keys.len()];
            placed += usize::from(w.world.add_npc(key, at));
        }
    }
    let mut conns: Vec<ConnId> = Vec::with_capacity(load.players);
    for i in 0..load.players {
        let at = open_tile(&w, &mut d, centre, load.area).unwrap_or(centre);
        conns.push(w.join_as(&format!("Load {i}"), at));
    }
    let npcs_total = w.world.npc_count();

    let mut per_group: Vec<Vec<u64>> = vec![Vec::new(); GROUPS.len()];
    let (mut ticks, mut encodes) = (Vec::new(), Vec::new());
    let (mut messages, mut bytes, mut pathfinds) = (0u64, 0u64, 0u64);
    let mut out_hash = 0xcbf2_9ce4_8422_2325u64;
    let mut headings = vec![0u8; conns.len()];
    for n in 0..load.warmup + load.ticks {
        for (i, &conn) in conns.iter().enumerate() {
            if (i as u64 * 37) % 100 < load.steering {
                steer(&mut w, &mut d, conn, n, &mut headings[i]);
            }
        }
        for &conn in &conns {
            if d.below(100) < load.activity {
                issue(&mut w, &mut d, conn, load.area);
            }
        }
        let started = Instant::now();
        let out = w.step_one();
        let took = started.elapsed();
        if n < load.warmup {
            continue;
        }
        let started = Instant::now();
        let mut size = 0u64;
        for o in &out {
            let bytes = shared::protocol::encode(&o.msg).unwrap_or_default();
            size += bytes.len() as u64;
            for b in o.conn.0.to_le_bytes().into_iter().chain(bytes) {
                out_hash = (out_hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            }
        }
        encodes.push(ok_micros(started.elapsed()));
        ticks.push(ok_micros(took));
        for (i, m) in w.world.last_tick_micros().into_iter().enumerate() {
            per_group[i].push(m);
        }
        messages += out.len() as u64;
        bytes += size;
        pathfinds += u64::from(w.world.pathfinds_last_tick());
    }
    let n = u64::from(load.ticks.max(1));
    Ok(Run {
        load: load.clone(),
        npcs_total,
        groups: GROUPS
            .iter()
            .copied()
            .zip(per_group.into_iter().map(Stats::of))
            .collect(),
        tick: Stats::of(ticks),
        encode: Stats::of(encodes),
        messages_per_tick: messages / n,
        bytes_per_tick: bytes / n,
        pathfinds_per_tick: pathfinds / n,
        digest: w.digest(),
        out_hash,
    })
}

/// One tick of running from `conn`: straight on, and now and then, or where the way is shut, another way.
fn steer(w: &mut TestWorld, d: &mut Driver, conn: ConnId, seq: u32, heading: &mut u8) {
    let Some((from, turn)) = (w.world.player_for(conn)).and_then(|id| w.world.steers_from(id))
    else {
        return;
    };
    let half = shared::steer::PARTS / 2;
    let ways = [(half, 0), (0, half), (-half, 0), (0, -half)];
    if d.below(20) == 0 {
        *heading = heading.wrapping_add(1);
    }
    let (x, y) = ways[usize::from(*heading) % ways.len()];
    let to = shared::steer::Spot {
        x: from.x + x,
        y: from.y + y,
    };
    let at = |s: shared::steer::Spot| s.tile(0);
    if at(to) != at(from) && !w.world.is_open(at(to)) {
        *heading = heading.wrapping_add(1);
        return;
    }
    let facing = heading.wrapping_mul(64);
    w.send(
        conn,
        ClientMessage::Steer {
            seq,
            turn,
            to,
            facing,
        },
    );
}

/// One realistic order from `conn`: mostly walking, then fighting, gathering and talking.
fn issue(w: &mut TestWorld, d: &mut Driver, conn: ConnId, area: i32) {
    let Some(id) = w.world.player_for(conn) else {
        return;
    };
    let Some(at) = w.world.player_pos(id) else {
        return;
    };
    let pick = d.below(100);
    let msg = if pick < 15 {
        ClientMessage::Say {
            text: format!("hello {}", d.below(1000)),
        }
    } else if pick < 35 {
        let near = w.world.npcs_near(at, 12, 8);
        if near.is_empty() {
            return;
        }
        ClientMessage::InteractNpc {
            entity: near[d.index(near.len())],
            option: 0,
            run: d.below(2) == 0,
        }
    } else if pick < 50 {
        let spots = w.world.gather_spots_near(at, 20, 8);
        if spots.is_empty() {
            return;
        }
        let (object, x, y) = spots[d.index(spots.len())];
        ClientMessage::InteractObject {
            object,
            x,
            y,
            option: 0,
            run: false,
        }
    } else {
        // Nobody clicks further than they can see.
        let reach = (area / 6).clamp(4, 20);
        ClientMessage::WalkTo {
            x: at.x + d.offset(reach),
            y: at.y + d.offset(reach),
            run: d.below(3) == 0,
        }
    };
    w.send(conn, msg);
}

/// A table of a run, for the terminal.
pub fn table(r: &Run) -> String {
    let mut s = format!(
        "players {:>4}  npcs {:>4}  ticks {}  seed {}  area {}\n{:<12}{:>9}{:>9}{:>9}{:>9}   (microseconds)\n",
        r.load.players,
        r.npcs_total,
        r.load.ticks,
        r.load.seed,
        r.load.area,
        "stage",
        "mean",
        "p95",
        "p99",
        "max"
    );
    let row = |name: &str, st: &Stats| {
        format!(
            "{name:<12}{:>9}{:>9}{:>9}{:>9}\n",
            st.mean, st.p95, st.p99, st.max
        )
    };
    for (name, st) in &r.groups {
        s += &row(name, st);
    }
    s += &row("TICK", &r.tick);
    s += &row("encode", &r.encode);
    s += &format!(
        "per tick: {} messages, {} bytes, {} pathfinds; digest {:016x} out {:016x}\n",
        r.messages_per_tick, r.bytes_per_tick, r.pathfinds_per_tick, r.digest, r.out_hash
    );
    s
}
