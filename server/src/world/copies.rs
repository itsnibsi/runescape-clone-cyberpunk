//! Copies: a place of its own for each group (`docs/design/maps.md`, "Instances"; ADR 0039). A copy is the real place on
//! a plane of its own (`TileCoord::in_copy`), so whatever compares planes keeps copies apart without knowing of them. What
//! is sent or saved carries the real plane. The creatures placed in an instance are nowhere until somebody goes in.

use super::items::Lying;
use super::npc::Npc;
use super::player::PlayerId;
use super::scene::SceneNpc;
use super::{Outbound, World};
use shared::coords::TileCoord;
use shared::instances::Instance;
use std::collections::{BTreeMap, BTreeSet};

/// The most copies at once, of all places together.
const MOST_COPIES: i16 = 200;
/// The most creatures one copy may be sent by `call_in`, living at once.
const MOST_CALLED: usize = 8;

#[derive(Debug, Default)]
pub struct Copies {
    /// Creatures placed in an instance, and which: what every new copy starts with.
    kept: Vec<(usize, SceneNpc)>,
    open: BTreeMap<i16, Copy>,
}

#[derive(Debug)]
struct Copy {
    /// Which of the instances.
    of: usize,
    /// The characters that have been in it, and may come back while it stands.
    let_in: BTreeSet<i64>,
}

impl Copies {
    /// Take the creatures that belong to an instance out of `npcs`.
    pub(super) fn keep(&mut self, npcs: &mut Vec<SceneNpc>, instances: &[Instance]) {
        self.kept.clear();
        npcs.retain(|npc| {
            let of = instances.iter().position(|i| i.contains(npc.pos));
            if let Some(of) = of {
                self.kept.push((of, npc.clone()));
            }
            of.is_none()
        });
    }

    pub(super) fn digest(&self) -> impl Iterator<Item = u64> + '_ {
        self.open.iter().flat_map(|(&number, copy)| {
            let who = copy.let_in.iter().map(|c| c.unsigned_abs());
            [u64::from(number.unsigned_abs()), copy.of as u64]
                .into_iter()
                .chain(who)
        })
    }
}

impl World {
    /// Outside, for whoever or whatever is at `at`: the door of the instance it is in, or `at` itself.
    pub(super) fn outside(&self, at: TileCoord) -> TileCoord {
        let of = self.cfg.instances.iter().find(|i| i.contains(at));
        of.map_or(at, Instance::outside)
    }

    /// The `enter_instance` verb: into the copy somebody of the party is in, or one they have been in themselves, or a new
    /// one. "ok", "full", or "shut" when there is no such place or no room for another copy.
    pub(super) fn enter_instance(
        &mut self,
        id: PlayerId,
        key: &str,
        out: &mut Vec<Outbound>,
    ) -> &'static str {
        let instances = &self.cfg.instances;
        let Some(of) = instances.iter().position(|i| i.key == key) else {
            return "shut";
        };
        let (entry, most) = (instances[of].inside(), instances[of].most);
        let Some(character) = self.players.get(&id).map(|p| p.character_id) else {
            return "shut";
        };
        let with = |other: PlayerId| {
            let at = self.players.get(&other)?.pos.copy();
            self.copies.open.get(&at).filter(|c| c.of == of)?;
            Some(at)
        };
        let party = self.party_with(id).iter().copied();
        let theirs = party.filter(|&m| m != id).find_map(with);
        let been = || {
            let mut open = self.copies.open.iter();
            open.find(|(_, c)| c.of == of && c.let_in.contains(&character))
                .map(|(&n, _)| n)
        };
        let number = match theirs.or_else(been) {
            Some(number) => {
                let inside = self.players.values().filter(|p| p.pos.copy() == number);
                if inside.count() >= usize::from(most) {
                    return "full";
                }
                number
            }
            None => match self.open_copy(of) {
                Some(number) => number,
                None => return "shut",
            },
        };
        if !self.move_player(id, entry.in_copy(number), out) {
            return "shut";
        }
        if let Some(copy) = self.copies.open.get_mut(&number) {
            copy.let_in.insert(character);
        }
        "ok"
    }

    /// The `leave_instance` verb. Whether they were in one.
    pub(super) fn leave_instance(&mut self, id: PlayerId, out: &mut Vec<Outbound>) -> bool {
        let Some(at) = self.players.get(&id).map(|p| p.pos) else {
            return false;
        };
        let door = self.outside(at);
        door != at && self.move_player(id, door, out)
    }

    /// The `move_to` verb: within the copy they are in, as long as it is within the place.
    pub(super) fn move_by_script(
        &mut self,
        id: PlayerId,
        to: TileCoord,
        out: &mut Vec<Outbound>,
    ) -> bool {
        let copy = self.players.get(&id).map_or(0, |p| p.pos.copy());
        let within = self.outside(to) != to;
        self.move_player(id, to.in_copy(if within { copy } else { 0 }), out)
    }

    fn open_copy(&mut self, of: usize) -> Option<i16> {
        let number = (1..=MOST_COPIES).find(|n| !self.copies.open.contains_key(n))?;
        let ours = self.copies.kept.iter().filter(|(o, _)| *o == of);
        let ours: Vec<SceneNpc> = ours.map(|(_, npc)| npc.clone()).collect();
        for npc in ours {
            let pos = npc.pos.in_copy(number);
            self.put_npc(SceneNpc { pos, ..npc });
        }
        self.copies.open.insert(
            number,
            Copy {
                of,
                let_in: BTreeSet::new(),
            },
        );
        Some(number)
    }

    /// Put a creature in the world that was not on the maps when it began.
    fn put_npc(&mut self, npc: SceneNpc) {
        let id = self.next_player;
        self.next_player += 1;
        self.arm_new(id, npc.npc);
        let npc = Npc::new(npc, &mut self.rng);
        self.npcs.insert(id, npc);
    }

    /// The `call_in` verb: `count` of a creature appear by `owner`, if it is in a copy. Returns how many came. They go when
    /// the copy does.
    pub(super) fn call_in(&mut self, owner: u32, npc: &str, count: u32) -> u32 {
        let Some(at) = self.npcs.get(&owner).map(|n| n.pos) else {
            return 0;
        };
        let Some(template) = self.bestiary.get(npc).cloned() else {
            return 0;
        };
        if at.copy() == 0 {
            return 0;
        }
        let mut came = 0;
        for _ in 0..count {
            let alike = |n: &&Npc| n.scene.npc == template.npc && n.pos.plane == at.plane;
            if self.npcs.values().filter(alike).count() >= MOST_CALLED {
                break;
            }
            let Some(pos) = self.room_for(&template, at) else {
                break;
            };
            self.put_npc(SceneNpc {
                pos,
                ..template.clone()
            });
            came += 1;
        }
        came
    }

    /// Stage 6: a copy with nobody in it and nothing lying in it is no more.
    pub(super) fn stage_copies(&mut self) {
        if self.copies.open.is_empty() {
            return;
        }
        let people = self.players.values().map(|p| p.pos.copy());
        let things = self.ground.values().map(|l| l.position.copy());
        let used: BTreeSet<i16> = people.chain(things).collect();
        let done = |n: &i16| !used.contains(n);
        let shut: Vec<i16> = self.copies.open.keys().copied().filter(done).collect();
        for number in shut {
            self.shut_copy(number);
        }
    }

    fn shut_copy(&mut self, number: i16) {
        self.copies.open.remove(&number);
        let inside = self.npcs.iter().filter(|(_, n)| n.pos.copy() == number);
        let gone: BTreeSet<u32> = inside.map(|(&id, _)| id).collect();
        self.npcs.retain(|id, _| !gone.contains(id));
        self.timers.retain(|(id, _), _| !gone.contains(id));
        self.runs.retain(|(owner, _), _| !gone.contains(owner));
    }

    /// The maps are about to be others: everybody and everything in a copy is put outside, and all of them end.
    pub(super) fn end_copies(&mut self) {
        let inside: Vec<(PlayerId, TileCoord)> = (self.players.values())
            .filter(|p| p.pos.copy() != 0)
            .map(|p| (p.id, self.outside(p.pos)))
            .collect();
        let mut out = std::mem::take(&mut self.pending_out);
        for (id, door) in inside {
            self.move_player(id, door, &mut out);
        }
        self.pending_out = out;
        let mut ground = std::mem::take(&mut self.ground);
        for lying in ground.values_mut() {
            let Lying { position, .. } = lying;
            *position = self.outside(*position);
        }
        self.ground = ground;
        let open: Vec<i16> = self.copies.open.keys().copied().collect();
        for number in open {
            self.shut_copy(number);
        }
    }

    /// Everybody within `tiles` of a creature on its plane, nearest first.
    pub(super) fn people_near(&self, id: u32, tiles: u32) -> Vec<u32> {
        let Some(at) = self.npcs.get(&id).map(|n| n.pos) else {
            return Vec::new();
        };
        let mut near: Vec<(i64, u32)> = (self.players.values())
            .filter(|p| p.pos.plane == at.plane)
            .map(|p| (super::interest::chebyshev(at, p.pos), p.id.0))
            .filter(|&(far, _)| far <= i64::from(tiles))
            .collect();
        near.sort_unstable();
        near.into_iter().map(|(_, id)| id).collect()
    }
}
