//! NPCs going about their business: standing, wandering or walking a route, and talking where players can read it.
//!
//! Everything random comes from the world's seeded generator, drawn in entity-id order, so a seed and an input
//! sequence always give the same town. Content states times in beats; the world counts ticks.

use super::World;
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
/// Quiet between one NPC's remarks, shortest and longest.
pub const REMARK_BEATS: (u64, u64) = (40, 100);
/// Furthest apart two NPCs strike up an exchange.
const EXCHANGE_RADIUS: i64 = 5;
/// Between one line of an exchange and the next.
pub const LINE_BEATS: u64 = 5;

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
    fn between(&mut self, low: u64, high: u64) -> u64 {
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
    pub(super) remark_in: u64,
}

impl Npc {
    pub(super) fn new(scene: SceneNpc, rng: &mut Rng) -> Npc {
        Npc {
            pos: scene.pos,
            path: VecDeque::new(),
            busy: 0,
            // Staggered, so the town does not set off and speak all at once.
            pause: rng.ticks((1, PAUSE_BEATS.1)),
            stop: 0,
            linger: 0,
            remark_in: rng.ticks((5, REMARK_BEATS.0)),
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

    /// Choose the next walk.
    fn set_off(&mut self, collision: &CollisionMap, rng: &mut Rng) {
        match &self.scene.life.movement {
            Movement::Still => {}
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

/// An exchange under way.
#[derive(Clone, Debug)]
pub(super) struct Chat {
    /// Entity ids; the first starts and they take turns.
    pub(super) speakers: [u32; 2],
    pub(super) lines: Vec<String>,
    pub(super) next: usize,
    pub(super) wait: u64,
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

    fn chatting(&self, id: u32) -> bool {
        self.chats.iter().any(|c| c.speakers.contains(&id))
    }

    /// The NPC AI stage: speech first, then a step for everyone free to take one. Lines spoken land in `speech`.
    pub(super) fn stage_npcs(&mut self) -> Vec<EntityMove> {
        let ids: Vec<u32> = self.npcs.keys().copied().collect();
        let busy_with_player: Vec<u32> = ids
            .iter()
            .copied()
            .filter(|&id| self.addressed(id) || self.npcs[&id].linger > 0)
            .collect();
        self.chats
            .retain(|c| !c.speakers.iter().any(|s| busy_with_player.contains(s)));
        for &id in &ids {
            self.consider_speaking(id, busy_with_player.contains(&id));
        }
        self.advance_chats();

        let mut moves = Vec::new();
        for id in ids {
            let held = busy_with_player.contains(&id) || self.chatting(id);
            let Some(npc) = self.npcs.get_mut(&id) else {
                continue;
            };
            npc.busy = npc.busy.saturating_sub(1);
            npc.linger = npc.linger.saturating_sub(1);
            if held || npc.busy > 0 {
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

    /// When an NPC's quiet is over: start an exchange with a free neighbour, or make a remark.
    fn consider_speaking(&mut self, id: u32, occupied: bool) {
        let Some(npc) = self.npcs.get_mut(&id) else {
            return;
        };
        npc.remark_in = npc.remark_in.saturating_sub(1);
        if npc.remark_in > 0 {
            return;
        }
        npc.remark_in = self.rng.ticks(REMARK_BEATS);
        if occupied || self.chatting(id) {
            return;
        }
        let npc = &self.npcs[&id];
        let partners: Vec<(u32, usize)> = npc
            .scene
            .life
            .exchanges
            .iter()
            .enumerate()
            .filter_map(|(i, exchange)| {
                let partner = self.npcs.iter().find(|&(&other, them)| {
                    other != id
                        && them.scene.npc == exchange.with
                        && them.pos.plane == npc.pos.plane
                        && chebyshev(npc.pos, them.pos) <= EXCHANGE_RADIUS
                        && them.linger == 0
                        && !self.addressed(other)
                        && !self.chatting(other)
                });
                partner.map(|(&other, _)| (other, i))
            })
            .collect();
        let says = npc.scene.life.says.len() as u64;
        // With both to choose from, half the time each.
        if !partners.is_empty() && (says == 0 || self.rng.between(0, 1) == 0) {
            let (other, i) = partners[self.rng.between(0, partners.len() as u64 - 1) as usize];
            self.chats.push(Chat {
                speakers: [id, other],
                lines: self.npcs[&id].scene.life.exchanges[i].lines.clone(),
                next: 0,
                wait: 0,
            });
        } else if says > 0 {
            let line = self.rng.between(0, says - 1) as usize;
            self.speech
                .push((id, self.npcs[&id].scene.life.says[line].clone()));
        }
    }

    fn advance_chats(&mut self) {
        for chat in &mut self.chats {
            if chat.wait > 0 {
                chat.wait -= 1;
            }
            if chat.wait == 0
                && let Some(line) = chat.lines.get(chat.next)
            {
                self.speech
                    .push((chat.speakers[chat.next % 2], line.clone()));
                chat.next += 1;
                chat.wait = LINE_BEATS * TICKS_PER_BEAT;
            }
        }
        // The last line gets its moment before the two walk off.
        self.chats.retain(|c| c.next < c.lines.len() || c.wait > 1);
    }
}
