//! "Appears when": what is there for each player at their stage of progress. A placed thing may have a condition on one
//! of the player's vars (`shared::stages`); what they see, can use and are stopped by follows it.
//!
//! Every player holds a snapshot, taken anew at one point of the tick (`stage_progress`), so that nothing appears or
//! vanishes halfway through one. NPCs keep clear of everything that can be there at any stage, except that one with a
//! condition of its own ignores what is never there together with it.

use super::interaction::Target;
use super::player::{Player, PlayerId};
use super::reload::{buried, nearest_free, walkable};
use super::scene::{ObjectKey, SceneObject};
use super::{Outbound, World};
use shared::collision::CollisionMap;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// What is there for one player.
#[derive(Clone, Default)]
pub struct Stage {
    /// For each condition of the maps, whether it holds.
    pub holding: Vec<bool>,
    /// What is in their way. `None` when nothing in the maps is conditional: then the world's own map does.
    pub map: Option<Arc<CollisionMap>>,
    /// Something may have been put up where they stand; to be looked at once nobody is talking to them.
    unsettled: bool,
}

impl std::fmt::Debug for Stage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Stage").field(&self.holding).finish()
    }
}

impl Stage {
    /// Whether what has this condition is there.
    pub fn shows(&self, when: Option<usize>) -> bool {
        when.is_none_or(|w| self.holding.get(w).copied().unwrap_or(false))
    }
}

impl World {
    /// Whether each condition holds for someone with these vars.
    fn holding<'a>(&'a self, vars: &'a BTreeMap<u32, i32>) -> impl Iterator<Item = bool> + 'a {
        let whens = self.stages.stages.whens().iter();
        whens
            .zip(&self.stages.vars)
            .map(|(when, (var, default))| when.holds(vars.get(var).copied().unwrap_or(*default)))
    }

    /// What is there for someone with these vars. Players at the same stage share one map.
    pub(super) fn stage_for(&self, vars: &BTreeMap<u32, i32>) -> Stage {
        let holding: Vec<bool> = self.holding(vars).collect();
        if holding.is_empty() {
            return Stage::default();
        }
        let same = self.players.values().map(|p| &p.stage);
        let shared = same
            .filter(|s| s.holding == holding)
            .find_map(|s| s.map.clone());
        let map = shared.unwrap_or_else(|| Arc::new(self.stages.stages.collision(&holding)));
        Stage {
            holding,
            map: Some(map),
            unsettled: false,
        }
    }

    /// What is in this player's way.
    pub(super) fn map_of<'a>(&'a self, player: &'a Player) -> &'a CollisionMap {
        player.stage.map.as_deref().unwrap_or(&self.collision)
    }

    /// What is in the way at every stage: for things lying about, which belong to no one stage.
    pub(super) fn map_always(&self) -> &CollisionMap {
        if self.stages.stages.whens().is_empty() {
            &self.collision
        } else {
            self.stages.stages.base()
        }
    }

    /// What is in the way of a player or an NPC.
    pub(super) fn map_for(&self, id: u32) -> &CollisionMap {
        if let Some(player) = self.players.get(&PlayerId(id)) {
            return self.map_of(player);
        }
        let when = self.npcs.get(&id).and_then(|n| n.scene.when);
        self.map_beside(when)
    }

    /// What is in the way of an NPC with this condition.
    pub(super) fn map_beside(&self, when: Option<usize>) -> &CollisionMap {
        when.and_then(|w| self.stages.beside.get(w))
            .map_or(&self.collision, |map| &**map)
    }

    /// What is between two that fight or see each other: as the player among them has it, so that neither can hit
    /// through what stops the other.
    pub(super) fn map_between(&self, one: u32, other: u32) -> &CollisionMap {
        let player = [one, other].into_iter().map(PlayerId);
        let player = player.filter_map(|id| self.players.get(&id)).next();
        player.map_or_else(|| self.map_for(one), |player| self.map_of(player))
    }

    /// Whether an NPC is there for a player. One that is no more counts as gone.
    pub(super) fn meets(&self, player: &Player, npc: u32) -> bool {
        self.npcs
            .get(&npc)
            .is_some_and(|n| player.stage.shows(n.scene.when))
    }

    /// An object as it stands for this player, if it does.
    pub(super) fn object_for(&self, id: PlayerId, key: ObjectKey) -> Option<&SceneObject> {
        let stage = &self.players.get(&id)?.stage;
        let first = self.objects.get(&key)?;
        std::iter::once(first)
            .chain(&first.also)
            .find(|object| stage.shows(object.when))
    }

    /// The first part of stage 8: whoever's vars have changed gets the world of their new stage, before anyone is told
    /// what they see.
    pub(super) fn stage_progress(&mut self) {
        if self.stages.stages.whens().is_empty() {
            return;
        }
        let due: Vec<(PlayerId, bool)> = self
            .players
            .values()
            .filter_map(|p| {
                let changed = !self.holding(&p.vars).eq(p.stage.holding.iter().copied());
                (changed || p.stage.unsettled).then_some((p.id, changed))
            })
            .collect();
        let mut out = Vec::new();
        for (id, changed) in due {
            if changed {
                self.enter_stage(id);
            }
            // Being moved ends a conversation, and with it the script that has just changed the stage.
            if self.talks.contains_key(&id) {
                continue;
            }
            self.settle_player(id, false, &mut out);
            if let Some(player) = self.players.get_mut(&id) {
                player.stage.unsettled = false;
            }
        }
        self.pending_out.append(&mut out);
    }

    /// Give a player the world of their vars, and drop what they were doing with things that are gone from it.
    fn enter_stage(&mut self, id: PlayerId) {
        let Some(stage) = self.players.get(&id).map(|p| self.stage_for(&p.vars)) else {
            return;
        };
        if let Some(player) = self.players.get_mut(&id) {
            player.stage = stage;
            player.stage.unsettled = true;
        }
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let map = self.map_of(player);
        let gone = player.pending.is_some_and(|action| match action.target {
            Target::Npc(npc) => !self.meets(player, npc),
            Target::Object(key) => self.object_for(id, key).is_none(),
            Target::Ground(_) | Target::Cache(_) => false,
        });
        let stop = gone || !walkable(map, player.pos, player.path.iter());
        let peace = player
            .creature
            .target
            .is_some_and(|npc| !self.meets(player, npc));
        let cache = player.cache.as_ref().map(|c| c.position);
        let dug_up = cache
            .filter(|&at| buried(map, at))
            .map(|at| nearest_free(map, at).unwrap_or(self.cfg.spawn));
        let strangers: BTreeSet<u32> = self
            .npcs
            .iter()
            .filter(|(_, n)| n.creature.target == Some(id.0) && !player.stage.shows(n.scene.when))
            .map(|(&npc, _)| npc)
            .collect();
        if let Some(player) = self.players.get_mut(&id) {
            if stop {
                player.path.clear();
                player.pending = None;
                player.chasing = None;
            }
            if peace {
                player.creature.target = None;
            }
            if let (Some(cache), Some(at)) = (player.cache.as_mut(), dug_up) {
                cache.position = at;
                player.cache_dirty = true;
            }
        }
        for npc in strangers {
            if let Some(npc) = self.npcs.get_mut(&npc) {
                npc.creature.target = None;
            }
        }
        if self.working_at(id).is_some_and(|at| !self.at_hand(id, at)) {
            self.end_work(id, "target_lost");
        }
    }

    /// Off a tile that is blocked for them now, or that their ride can no longer let them out on.
    pub(super) fn settle_player(
        &mut self,
        id: PlayerId,
        line_changed: bool,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let map = self.map_of(player);
        let stopped = !player.riding && !walkable(map, player.pos, player.path.iter());
        let to = if player.riding {
            let off = player.ride_to.unwrap_or(player.pos);
            (line_changed || buried(map, off)).then_some(off)
        } else {
            buried(map, player.pos).then_some(player.pos)
        };
        let free = to.map(|to| nearest_free(map, to).unwrap_or(self.cfg.spawn));
        if stopped && let Some(player) = self.players.get_mut(&id) {
            player.path.clear();
            player.pending = None;
            player.chasing = None;
        }
        if let Some(free) = free {
            self.move_player(id, free, out);
        }
    }

    /// New maps are in: everyone's stage is worked out from them.
    pub(super) fn restage(&mut self) {
        for player in self.players.values_mut() {
            player.stage = Stage::default();
        }
        let ids: Vec<PlayerId> = self.players.keys().copied().collect();
        for id in ids {
            let stage = self.players.get(&id).map(|p| self.stage_for(&p.vars));
            if let (Some(stage), Some(player)) = (stage, self.players.get_mut(&id)) {
                player.stage = stage;
            }
        }
    }

    /// Which conditions can hold together with that of NPC `id`; `None` when all can.
    pub(super) fn beside(&self, when: Option<usize>) -> Option<Vec<bool>> {
        when.map(|when| self.stages.stages.beside(when))
    }
}
