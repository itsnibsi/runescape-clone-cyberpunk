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
use shared::pathfinding::find_path;
use shared::protocol::EntityMove;
use shared::reach::Footprint;
use std::collections::VecDeque;

/// An NPC someone is coming to talk to stops once they are this close.
pub const NOTICE_RADIUS: i64 = 5;
/// How long it stays put after answering.
pub const LINGER_BEATS: u64 = 8;
/// Rest between one walk and the next, shortest and longest.
const PAUSE_BEATS: (u64, u64) = (4, 12);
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

    /// True this many times in a hundred.
    pub(super) fn percent(&mut self, chance: u32) -> bool {
        self.between(1, 100) <= u64::from(chance)
    }

    /// A number in `low..=high`.
    pub(super) fn between(&mut self, low: u64, high: u64) -> u64 {
        low + self.next() % (high - low + 1)
    }

    fn ticks(&mut self, beats: (u64, u64)) -> u64 {
        self.between(beats.0, beats.1) * TICKS_PER_BEAT
    }

    fn offset(&mut self, radius: u8) -> i32 {
        self.between(0, 2 * u64::from(radius)) as i32 - i32::from(radius)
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

impl World {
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
        for id in ids {
            let held = self.addressed(id);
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
            if let Some(step) = npc.path.pop_front() {
                npc.pos = step;
                npc.busy = step_ticks(false);
                if npc.path.is_empty() {
                    npc.pause = self.rng.ticks(PAUSE_BEATS);
                }
                moves.push(EntityMove {
                    id,
                    steps: vec![step],
                    run: false,
                });
            } else if npc.pause > 0 {
                npc.pause -= 1;
            } else {
                npc.set_off(&self.collision, &mut self.rng);
            }
        }
        moves
    }
}
