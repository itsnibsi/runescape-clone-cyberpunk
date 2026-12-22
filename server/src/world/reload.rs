//! `::reload maps`: the maps as edited take the place of the running ones, and whatever did not change carries on.
//! Runs between two ticks, never inside one. What the content defines (items, creatures, shops) is not reread.

use super::combat::Respawn;
use super::interaction::Target;
use super::items::{Lying, Spawn};
use super::npc::Npc;
use super::player::PlayerId;
use super::scene::{ItemSpawn, Movement, ObjectKey, Scene, SceneNpc};
use super::{World, WorldConfig, scene_npc_keeping};
use shared::collision::{CollisionFlags, CollisionMap};
use shared::constants::TICKS_PER_BEAT;
use shared::coords::{Direction, TileCoord};
use std::collections::{BTreeMap, BTreeSet};

/// How far around a tile that is now blocked a free one is looked for, before giving up on staying near.
const NEARBY: i32 = 64;

impl World {
    /// Put new maps under a running world. `settings` gives the spawn, clinics and zones; the rest of it is ignored.
    ///
    /// Two placed creatures are the same one if they are of the same kind and have the same home.
    pub fn apply_maps(&mut self, collision: CollisionMap, scene: Scene, settings: WorldConfig) {
        self.collision = collision;
        self.cfg.spawn = settings.spawn;
        self.cfg.clinics = settings.clinics;
        self.cfg.zones = settings.zones;
        self.counters = scene.counters;
        self.arrival_shots = scene.arrival_shots;
        let line_changed = self.rails != scene.rails
            || self.stops != scene.stops
            || self.stop_names != scene.stop_names;
        self.rails = scene.rails;
        self.stops = scene.stops;
        self.stop_names = scene.stop_names;

        let old_objects = std::mem::replace(&mut self.objects, scene.objects);
        let lost_objects: BTreeSet<ObjectKey> = old_objects
            .iter()
            .filter(|(key, object)| self.objects.get(key) != Some(object))
            .map(|(&key, _)| key)
            .collect();
        let lost_npcs = self.replace_npcs(scene.npcs);
        self.forget(&lost_npcs, &lost_objects);
        self.name_keepers();
        self.replace_item_spawns(&scene.spawns);

        self.settle_npcs();
        self.settle_players(line_changed);
        self.stop_work_out_of_reach();
        self.settle_ground();
    }

    /// Match the placed creatures, alive or waiting to come back, with the new ones. Returns those that are gone.
    fn replace_npcs(&mut self, new: Vec<SceneNpc>) -> BTreeSet<u32> {
        let mut unmatched: BTreeMap<(u32, TileCoord), Vec<u32>> = BTreeMap::new();
        let alive = self.npcs.iter().map(|(&id, npc)| (id, npc));
        let dead = self.respawning.iter().map(|r| (r.id, &r.npc));
        // The ones made by `::spawn` are on no map, so they stay.
        for (id, npc) in alive
            .chain(dead)
            .filter(|(id, _)| !self.spawned.contains(id))
        {
            let place = (npc.scene.npc, npc.scene.pos);
            unmatched.entry(place).or_default().push(id);
        }
        let mut added = Vec::new();
        for scene in new {
            let same = unmatched
                .get_mut(&(scene.npc, scene.pos))
                .filter(|ids| !ids.is_empty())
                .map(|ids| ids.remove(0));
            match same {
                Some(id) => self.rewrite_npc(id, scene),
                None => added.push(scene),
            }
        }
        let gone: BTreeSet<u32> = unmatched.into_values().flatten().collect();
        self.npcs.retain(|id, _| !gone.contains(id));
        self.respawning.retain(|r| !gone.contains(&r.id));
        self.timers.retain(|(id, _), _| !gone.contains(id));
        self.runs.retain(|(owner, _), _| !gone.contains(owner));
        for scene in added {
            let id = self.next_player;
            self.next_player += 1;
            self.arm_new(id, scene.npc);
            self.npcs.insert(id, Npc::new(scene, &mut self.rng));
        }
        gone
    }

    /// Take over a creature's new entry on the map. Only the way it gets about can differ.
    fn rewrite_npc(&mut self, id: u32, scene: SceneNpc) {
        let npc = match self.npcs.get_mut(&id) {
            Some(npc) => npc,
            None => match self.respawning.iter_mut().find(|r| r.id == id) {
                Some(Respawn { npc, .. }) => npc,
                None => return,
            },
        };
        if npc.scene == scene {
            return;
        }
        npc.scene = scene;
        npc.stop = 0;
        npc.blocked = 0;
        npc.path.clear();
        // One that now stands still is where it was put: nothing would ever walk it back.
        if npc.scene.life.movement == Movement::Still && npc.pos != npc.scene.pos {
            npc.pos = npc.scene.pos;
            npc.busy = 0;
            self.jumped.insert(id);
        }
    }

    /// Set the script timers of a creature that has just been added.
    fn arm_new(&mut self, id: u32, kind: u32) {
        let Some(scripts) = self.scripts.as_ref() else {
            return;
        };
        for (name, (low, high)) in scripts.timers(kind) {
            let left = self.rng.between(low.into(), high.into()) * TICKS_PER_BEAT;
            self.timers.insert((id, name.to_string()), left);
        }
    }

    /// End everything aimed at something that is no longer there, or is not as it was.
    fn forget(&mut self, npcs: &BTreeSet<u32>, objects: &BTreeSet<ObjectKey>) {
        let gone = |target: Target| match target {
            Target::Npc(id) => npcs.contains(&id),
            Target::Object(key) => objects.contains(&key),
            Target::Ground(_) | Target::Cache(_) => false,
        };
        let ids: Vec<PlayerId> = self.players.keys().copied().collect();
        for id in ids {
            if self.working_at(id).is_some_and(gone) {
                self.end_work(id, "target_lost");
            }
            // A script of an object talks as the player and does not say which object it was.
            let talk_over = self.talks.get(&id).is_some_and(|talk| {
                npcs.contains(&talk.npc) || (talk.npc == id.0 && !objects.is_empty())
            });
            if talk_over {
                self.end_talk(id, "target_lost");
            }
            let Some(player) = self.players.get_mut(&id) else {
                continue;
            };
            if player.creature.target.is_some_and(|t| npcs.contains(&t)) {
                player.creature.target = None;
            }
            if player.pending.is_some_and(|a| gone(a.target)) {
                player.pending = None;
                player.chasing = None;
                player.path.clear();
            }
            // The bank does not say what it was opened at.
            if !npcs.is_empty() || !objects.is_empty() {
                player.bank_open = false;
            }
            if player.station.is_some_and(|key| objects.contains(&key)) {
                player.station = None;
            }
        }
        for npc in self.npcs.values_mut() {
            if npc.creature.target.is_some_and(|t| npcs.contains(&t)) {
                npc.creature.target = None;
            }
        }
    }

    /// Shops keep their stock. One whose keeper was taken away closes.
    fn name_keepers(&mut self) {
        for (&id, shelf) in &mut self.shops {
            // One who is dead for now still keeps it.
            let placed = self.npcs.values();
            let placed = placed.chain(self.respawning.iter().map(|r| &r.npc));
            shelf.set_keeper(scene_npc_keeping(placed, id));
        }
        let kept: BTreeSet<u32> = self
            .npcs
            .values()
            .chain(self.respawning.iter().map(|r| &r.npc))
            .filter_map(|npc| npc.scene.life.shop)
            .collect();
        for player in self.players.values_mut() {
            player.shop = player.shop.filter(|shop| kept.contains(shop));
        }
    }

    /// Item spawns that were there before keep lying, or stay due back; new ones are laid at once.
    fn replace_item_spawns(&mut self, new: &[ItemSpawn]) {
        let mut old: Vec<Option<Spawn>> = std::mem::take(&mut self.spawns)
            .into_iter()
            .map(Some)
            .collect();
        // Where each old spawn is in the new list.
        let mut moved: BTreeMap<usize, usize> = BTreeMap::new();
        let mut fresh = Vec::new();
        for (index, spawn) in new.iter().enumerate() {
            let same = old.iter().position(|o| {
                o.as_ref()
                    .is_some_and(|o| o.item == spawn.item && o.position == spawn.pos)
            });
            let kept = same.and_then(|was| {
                moved.insert(was, index);
                old[was].take()
            });
            if kept.is_none() {
                fresh.push(index);
            }
            self.spawns.push(kept.unwrap_or(Spawn {
                item: spawn.item,
                position: spawn.pos,
                back_at: None,
            }));
        }
        self.ground.retain(|_, lying| match lying.spawn {
            None => true,
            Some(was) => {
                lying.spawn = moved.get(&was).copied();
                lying.spawn.is_some()
            }
        });
        for index in fresh {
            self.lay_spawn(index);
        }
    }

    /// Creatures whose way or tile is now blocked. Homes and places were checked when the maps were read, and those in
    /// the water stand on tiles nobody can walk on.
    fn settle_npcs(&mut self) {
        for (&id, npc) in &mut self.npcs {
            if !walkable(&self.collision, npc.pos, npc.path.iter()) {
                npc.path.clear();
            }
            let home = npc.scene.pos;
            let to = match &npc.scene.life.movement {
                Movement::Places(places) if !places.contains(&npc.pos) => home,
                Movement::Places(_) => continue,
                _ if npc.pos != home && blocked(&self.collision, npc.pos) => {
                    nearest_free(&self.collision, npc.pos).unwrap_or(home)
                }
                _ => continue,
            };
            if to != npc.pos {
                npc.pos = to;
                npc.path.clear();
                npc.busy = 0;
                self.jumped.insert(id);
            }
        }
    }

    /// Players whose ride, way or tile is no longer there.
    fn settle_players(&mut self, line_changed: bool) {
        let mut out = Vec::new();
        let ids: Vec<PlayerId> = self.players.keys().copied().collect();
        for id in ids {
            let Some(player) = self.players.get_mut(&id) else {
                continue;
            };
            let to = if player.riding {
                let off = player.ride_to.unwrap_or(player.pos);
                if !line_changed && !blocked(&self.collision, off) {
                    continue;
                }
                off
            } else {
                if !walkable(&self.collision, player.pos, player.path.iter()) {
                    player.path.clear();
                    player.pending = None;
                    player.chasing = None;
                }
                if !blocked(&self.collision, player.pos) {
                    continue;
                }
                player.pos
            };
            let free = nearest_free(&self.collision, to).unwrap_or(self.cfg.spawn);
            self.move_player(id, free, &mut out);
        }
        self.pending_out.append(&mut out);
    }

    /// Work goes on by itself, so nothing else would notice a wall put in between or a creature sent home.
    fn stop_work_out_of_reach(&mut self) {
        let ids: Vec<PlayerId> = self.players.keys().copied().collect();
        for id in ids {
            if self.working_at(id).is_some_and(|at| !self.at_hand(id, at)) {
                self.end_work(id, "target_lost");
            }
        }
    }

    /// Things lying where nobody can reach them now, and what was left behind by someone knocked out.
    fn settle_ground(&mut self) {
        let buried: Vec<u32> = self
            .ground
            .iter()
            .filter(|(_, l)| l.spawn.is_none() && blocked(&self.collision, l.position))
            .map(|(&id, _)| id)
            .collect();
        for id in buried {
            let Some(lying) = self.ground.remove(&id) else {
                continue;
            };
            let position = nearest_free(&self.collision, lying.position).unwrap_or(self.cfg.spawn);
            // Under a new id: clients take a known one to lie where it always has.
            self.lay(Lying { position, ..lying });
        }
        for player in self.players.values_mut() {
            if let Some(cache) = player.cache.as_mut()
                && blocked(&self.collision, cache.position)
            {
                cache.position =
                    nearest_free(&self.collision, cache.position).unwrap_or(self.cfg.spawn);
                player.cache_dirty = true;
            }
        }
    }
}

fn blocked(map: &CollisionMap, at: TileCoord) -> bool {
    map.get(at).contains(CollisionFlags::BLOCKED)
}

/// Whether each step of a path can still be taken.
fn walkable<'a>(
    map: &CollisionMap,
    mut from: TileCoord,
    path: impl Iterator<Item = &'a TileCoord>,
) -> bool {
    for &to in path {
        let step = Direction::ALL
            .into_iter()
            .find(|&direction| from.offset(direction) == to);
        if !step.is_some_and(|direction| map.can_step(from, direction)) {
            return false;
        }
        from = to;
    }
    true
}

/// The free tile nearest to `from` on its level, itself included; ties go to the lower coordinates.
fn nearest_free(map: &CollisionMap, from: TileCoord) -> Option<TileCoord> {
    (0..=NEARBY).find_map(|ring| {
        (-ring..=ring)
            .flat_map(|dx| (-ring..=ring).map(move |dy| (dx, dy)))
            .filter(|(dx, dy)| dx.abs().max(dy.abs()) == ring)
            .map(|(dx, dy)| TileCoord::new(from.x + dx, from.y + dy, from.plane))
            .filter(|&at| !blocked(map, at))
            .min_by_key(|at| {
                let (dx, dy) = (at.x - from.x, at.y - from.y);
                (dx * dx + dy * dy, at.x, at.y)
            })
    })
}
