//! NPCs going about their business: standing, wandering or walking a route, and stopping for a word.
//!
//! Everything random comes from the world's seeded generator, drawn in entity-id order, so a seed and an input
//! sequence always give the same town. Content states times in beats; the world counts ticks.

use super::World;
use super::combat::Creature;
use super::interaction::Target;
use super::interest::chebyshev;
use super::scene::{Movement, SceneNpc};
use shared::collision::CollisionMap;
use shared::constants::{TICKS_PER_BEAT, step_ticks};
use shared::coords::TileCoord;
use shared::pathfinding::{SEARCH_SIZE, find_path, find_path_avoiding};
use shared::protocol::{EntityMove, Pace};
use shared::reach::Footprint;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// An NPC someone is coming to talk to stops once they are this close.
pub const NOTICE_RADIUS: i64 = 5;
/// How long it stays put after answering.
pub const LINGER_BEATS: u64 = 8;
/// Rest between one walk and the next, shortest and longest.
const PAUSE_BEATS: (u64, u64) = (4, 12);
/// How long a walker with no way round another NPC waits before it squeezes past.
pub const SQUEEZE_TICKS: u64 = 3 * TICKS_PER_BEAT;
/// SplitMix64: small, seedable and the same everywhere, which is all the world needs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rng(pub(super) u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in `low..=high`.
    pub(super) fn between(&mut self, low: u64, high: u64) -> u64 {
        // A span of the whole `u64` range saturates to `u64::MAX` values; `high < low` yields `low`.
        let span = high.saturating_sub(low).saturating_add(1);
        low + self.next() % span
    }

    fn ticks(&mut self, beats: (u64, u64)) -> u64 {
        self.between(beats.0, beats.1) * TICKS_PER_BEAT
    }

    fn offset(&mut self, radius: u8) -> i32 {
        i32::try_from(self.between(0, 2 * u64::from(radius))).unwrap_or(0) - i32::from(radius)
    }
}

#[derive(Clone, Debug)]
pub(super) struct Npc {
    /// The definition; `scene.pos` is home.
    pub(super) scene: SceneNpc,
    pub(super) pos: TileCoord,
    pub(super) path: VecDeque<TileCoord>,
    /// Ticks until the step under way is finished.
    pub(super) busy: u64,
    /// Ticks of rest before the next walk.
    pub(super) pause: u64,
    /// Which route stop comes next.
    pub(super) stop: usize,
    /// Ticks left standing with whoever just spoke to it.
    pub(super) linger: u64,
    /// Which of its lines it says next.
    pub(super) line: usize,
    /// Ticks it has stood waiting for another NPC to get out of its way.
    pub(super) blocked: u64,
    pub(super) creature: Creature,
}

impl Npc {
    pub(super) fn new(scene: SceneNpc, rng: &mut Rng) -> Npc {
        Npc {
            pos: scene.pos,
            path: VecDeque::new(),
            busy: 0,
            // Staggered, so the town does not set off all at once.
            pause: rng.ticks((1, PAUSE_BEATS.1)),
            stop: 0,
            linger: 0,
            line: 0,
            blocked: 0,
            creature: Creature {
                health: scene.life.fight.as_ref().map_or(0, |f| f.health),
                ..Creature::default()
            },
            scene,
        }
    }

    pub(super) fn footprint(&self) -> Footprint {
        let size = i32::from(self.scene.size);
        Footprint {
            x: self.pos.x,
            y: self.pos.y,
            width: size,
            length: size,
            plane: self.pos.plane,
        }
    }

    /// Its next line, going round them in order so none comes twice running.
    pub(super) fn speak(&mut self) -> Option<String> {
        let says = &self.scene.life.says;
        let line = says.get(self.line % says.len().max(1))?.clone();
        self.line = (self.line + 1) % says.len();
        Some(line)
    }

    /// Choose the next walk.
    fn set_off(&mut self, collision: &CollisionMap, rng: &mut Rng) {
        match &self.scene.life.movement {
            Movement::Still | Movement::Places(_) => {}
            Movement::Wander(radius) => {
                let home = self.scene.pos;
                let target = TileCoord::new(
                    home.x + rng.offset(*radius),
                    home.y + rng.offset(*radius),
                    home.plane,
                );
                let found = find_path(collision, self.pos, target);
                // A way round that strays too far is not a stroll; try somewhere else shortly.
                let near = |t: &TileCoord| chebyshev(home, *t) <= i64::from(*radius);
                if found.reached && !found.steps.is_empty() && found.steps.iter().all(near) {
                    self.path = found.steps.into();
                } else {
                    self.pause = TICKS_PER_BEAT;
                }
            }
            Movement::Route(stops) => {
                if let Some(&target) = stops.get(self.stop) {
                    self.path = find_path(collision, self.pos, target).steps.into();
                    self.stop = (self.stop + 1) % stops.len();
                    if self.path.is_empty() {
                        self.pause = rng.ticks(PAUSE_BEATS);
                    }
                }
            }
        }
    }
}

/// Places are this many tiles on a side, as a power of two.
const PLACE_SHIFT: u32 = 4;

/// The square a tile is in, whatever its level.
fn place(at: TileCoord) -> (i32, i32) {
    (at.x >> PLACE_SHIFT, at.y >> PLACE_SHIFT)
}

/// Where the NPCs stood when their stage began, by place, so that asking who is on a tile does not go through them all.
/// Only looked up by place, so its order cannot reach the simulation.
#[derive(Default)]
pub(super) struct Whereabouts {
    by_place: HashMap<(i32, i32), Vec<u32>>,
    /// The widest of them, in tiles.
    widest: i32,
}

impl Whereabouts {
    fn note(&mut self, npcs: &BTreeMap<u32, Npc>) {
        // Emptied, not dropped: the same places are filled again next tick.
        for ids in self.by_place.values_mut() {
            ids.clear();
        }
        self.widest = 1;
        for (&id, npc) in npcs {
            self.widest = self.widest.max(i32::from(npc.scene.size));
            self.by_place.entry(place(npc.pos)).or_default().push(id);
        }
    }

    /// Everyone who may now overlap a square of `size` tiles at `tile`: a stage moves nobody more than a tile.
    fn around(&self, tile: TileCoord, size: i32) -> impl Iterator<Item = u32> + '_ {
        let low = place(TileCoord::new(
            tile.x - self.widest,
            tile.y - self.widest,
            tile.plane,
        ));
        let high = place(TileCoord::new(tile.x + size, tile.y + size, tile.plane));
        (low.0..=high.0)
            .flat_map(move |x| (low.1..=high.1).map(move |y| (x, y)))
            .filter_map(|at| self.by_place.get(&at))
            .flatten()
            .copied()
    }
}

impl World {
    /// The NPCs that NPC `id` must not stand on: everyone but itself, and those never there at the same stage.
    fn in_the_way(&self, id: u32) -> impl Iterator<Item = &Npc> {
        let beside = self.beside(self.npcs.get(&id).and_then(|n| n.scene.when));
        let apart = move |when: Option<usize>| {
            let together = beside.as_ref().zip(when).and_then(|(b, w)| b.get(w));
            together.is_some_and(|together| !together)
        };
        self.npcs
            .iter()
            .filter(move |(other, npc)| **other != id && !apart(npc.scene.when))
            .map(|(_, npc)| npc)
    }

    /// Whether NPC `id`, `size` tiles wide, would overlap another NPC on `tile`. Right at any time; everyone
    /// walking asks `is_crowded` instead, and a search `crowded_for`.
    pub(super) fn crowded_at(&self, id: u32, size: u8, tile: TileCoord) -> bool {
        let size = i32::from(size);
        self.in_the_way(id).any(|npc| {
            let at = npc.footprint();
            at.plane == tile.plane
                && at.x < tile.x + size
                && tile.x < at.x + at.width
                && at.y < tile.y + size
                && tile.y < at.y + at.length
        })
    }

    /// Whether a tile is one where NPC `id`, `size` tiles wide, would overlap another NPC. The others are read once,
    /// so a search can ask about thousands of tiles.
    pub(super) fn crowded_for(&self, id: u32, size: u8) -> impl Fn(TileCoord) -> bool + use<> {
        let mut taken = BTreeSet::new();
        let from = self.npcs.get(&id).map(|n| n.pos);
        // Further away than a search looks, they are in nobody's way.
        let far =
            |npc: &Npc| from.is_some_and(|from| chebyshev(from, npc.pos) > i64::from(SEARCH_SIZE));
        for npc in self.in_the_way(id).filter(|npc| !far(npc)) {
            let at = npc.footprint();
            for x in at.x..at.x + at.width {
                for y in at.y..at.y + at.length {
                    taken.insert((at.plane, x, y));
                }
            }
        }
        let size = i32::from(size);
        move |t: TileCoord| {
            (t.x..t.x + size).any(|x| (t.y..t.y + size).any(|y| taken.contains(&(t.plane, x, y))))
        }
    }

    /// [`Self::crowded_at`] while NPCs are walking, by where they stood when that stage began.
    fn is_crowded(&self, id: u32, size: u8, tile: TileCoord) -> bool {
        let size = i32::from(size);
        let beside = self.beside(self.npcs.get(&id).and_then(|n| n.scene.when));
        self.whereabouts.around(tile, size).any(|other| {
            let Some(npc) = self.npcs.get(&other) else {
                return false;
            };
            let theirs = i32::from(npc.scene.size);
            npc.pos.plane == tile.plane
                && npc.pos.x < tile.x + size
                && tile.x < npc.pos.x + theirs
                && npc.pos.y < tile.y + size
                && tile.y < npc.pos.y + theirs
                && other != id
                && !(beside.as_ref().zip(npc.scene.when))
                    .and_then(|(b, w)| b.get(w))
                    .is_some_and(|together| !together)
        })
    }

    /// The tile NPC `id` walks onto now, if any: the next one on its path, a way round whoever is standing there, or
    /// with no way round nothing until it has waited long enough to squeeze past.
    fn walking_step(&mut self, id: u32) -> Option<TileCoord> {
        let npc = self.npcs.get(&id)?;
        let next = *npc.path.front()?;
        let size = npc.scene.size;
        if !self.is_crowded(id, size, next) {
            let npc = self.npcs.get_mut(&id)?;
            npc.blocked = 0;
            return npc.path.pop_front();
        }
        let (here, home, goal) = (npc.pos, npc.scene.pos, *npc.path.back()?);
        let strolling = matches!(npc.scene.life.movement,
            Movement::Wander(r) if chebyshev(home, here) <= i64::from(r));
        // A stroll is not worth a detour, and nobody can finish a walk on top of somebody.
        if strolling || npc.path.len() == 1 && self.is_crowded(id, size, goal) {
            let npc = self.npcs.get_mut(&id)?;
            npc.path.clear();
            npc.blocked = 0;
            npc.pause = TICKS_PER_BEAT;
            npc.busy = TICKS_PER_BEAT;
            return None;
        }
        let waited = npc.blocked;
        // Once a beat: a search that finds nothing covers the whole window.
        let round = waited.is_multiple_of(TICKS_PER_BEAT).then(|| {
            let crowded = self.crowded_for(id, size);
            find_path_avoiding(self.map_for(id), here, goal, |t| t == goal, crowded)
        });
        let npc = self.npcs.get_mut(&id)?;
        if let Some(found) = round.filter(|f| f.reached) {
            npc.path = found.steps.into();
        } else if waited < SQUEEZE_TICKS {
            npc.blocked += 1;
            return None;
        }
        npc.blocked = 0;
        npc.path.pop_front()
    }

    /// Whether a player on the way to talk to `id` has come close enough to be noticed.
    fn addressed(&self, id: u32) -> bool {
        let Some(npc) = self.npcs.get(&id) else {
            return false;
        };
        self.players.values().any(|p| {
            p.pending.is_some_and(|a| a.target == Target::Npc(id))
                && chebyshev(p.pos, npc.pos) <= NOTICE_RADIUS
        })
    }

    /// The NPC AI stage: a step for everyone free to take one.
    pub(super) fn stage_npcs(&mut self) -> Vec<EntityMove> {
        let ids: Vec<u32> = self.npcs.keys().copied().collect();
        let mut moves = Vec::new();
        self.whereabouts.note(&self.npcs);
        // Few are on anybody's mind, so only those are asked about closely.
        let wanted: BTreeSet<u32> = (self.players.values())
            .filter_map(|p| match p.pending?.target {
                Target::Npc(id) => Some(id),
                _ => None,
            })
            .collect();
        for id in ids {
            let held = wanted.contains(&id) && self.addressed(id);
            let Some(npc) = self.npcs.get_mut(&id) else {
                continue;
            };
            npc.busy = npc.busy.saturating_sub(1);
            let can_step = npc.busy == 0;
            self.look_around(id);
            if let Some(step) = self.fight_ai(id, can_step) {
                moves.extend(step);
                continue;
            }
            self.rest_ai(id);
            let Some(npc) = self.npcs.get_mut(&id) else {
                continue;
            };
            let lingering = npc.linger > 0;
            npc.linger = npc.linger.saturating_sub(1);
            if held || lingering || npc.busy > 0 {
                continue;
            }
            if !npc.path.is_empty() {
                let Some(step) = self.walking_step(id) else {
                    continue;
                };
                let Some(npc) = self.npcs.get_mut(&id) else {
                    continue;
                };
                npc.pos = step;
                npc.busy = step_ticks(false);
                if npc.path.is_empty() {
                    npc.pause = self.rng.ticks(PAUSE_BEATS);
                }
                moves.push(EntityMove {
                    id,
                    steps: vec![step],
                    pace: Pace::Walk,
                });
            } else if npc.pause > 0 {
                npc.pause -= 1;
            } else {
                let beside = npc.scene.when.and_then(|w| self.stages.beside.get(w));
                npc.set_off(beside.map_or(&self.collision, |map| &**map), &mut self.rng);
            }
        }
        moves
    }
}
