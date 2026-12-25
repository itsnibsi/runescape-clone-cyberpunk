//! `::reload maps` and `::reload data`: the maps and definitions as edited take the place of the running ones, and
//! whatever did not change carries on. Runs between two ticks, never inside one.

use super::combat::Respawn;
use super::interaction::Target;
use super::items::{Lying, Spawn};
use super::npc::Npc;
use super::player::PlayerId;
use super::scene::{ItemInfo, ItemSpawn, Movement, ObjectKey, Scene, SceneNpc};
use super::shelf::Shelf;
use super::{World, WorldConfig, scene_npc_keeping};
use shared::collision::{CollisionFlags, CollisionMap};
use shared::constants::TICKS_PER_BEAT;
use shared::coords::{Direction, TileCoord};
use std::collections::{BTreeMap, BTreeSet};

/// How far around a tile that is now blocked a free one is looked for, before giving up on staying near.
const NEARBY: i32 = 64;

impl World {
    /// Why definitions cannot be taken up by a running world: something characters hold, or are saved by, would no
    /// longer mean what it did.
    pub fn refuses_content(&self, scene: &Scene) -> Option<String> {
        if !self.stats.fits(&scene.stats) {
            return Some("the skills changed".into());
        }
        if self.layout != scene.layout {
            return Some("the containers changed".into());
        }
        for (id, old) in &self.item_info {
            let Some(new) = scene.items.get(id) else {
                return Some(format!("item.{} is gone", old.name));
            };
            let place = |i: &ItemInfo| (i.stackable, i.wear, i.implant.map(|m| m.slot));
            if place(old) != place(new) {
                let name = &new.name;
                return Some(format!("item.{name} stacks or is worn differently"));
            }
        }
        let gone = |id: &&u32| !scene.vars.contains_key(id);
        let var = self.var_info.keys().find(gone)?;
        Some(format!("var.{} is gone", self.var_info[var].name))
    }

    /// Take up edited definitions, with the maps read against them. Ask [`refuses_content`](Self::refuses_content)
    /// first. The scripts have to be loaded afresh too: they hold the definitions they started with.
    pub fn apply_content(
        &mut self,
        collision: CollisionMap,
        mut scene: Scene,
        settings: WorldConfig,
    ) {
        self.item_info = std::mem::take(&mut scene.items);
        self.item_titles = std::mem::take(&mut scene.titles);
        self.var_info = std::mem::take(&mut scene.vars);
        self.recipes = std::mem::take(&mut scene.recipes);
        self.abilities = std::mem::take(&mut scene.abilities);
        self.bestiary = std::mem::take(&mut scene.bestiary);
        self.unlocks = std::mem::take(&mut scene.unlocks);
        self.buy_backs = std::mem::take(&mut scene.buy_backs);
        self.stats = scene.stats.clone();
        self.currency = scene.currency;
        self.combat_style = scene.combat_style;
        self.auto_retaliate = scene.auto_retaliate;
        self.playtime = scene.playtime;
        self.record = scene.record;
        self.trading = None;
        self.shops.retain(|id, _| scene.shops.contains_key(id));
        for (&id, stock) in &scene.shops {
            let times = scene.shop_times.get(&id).copied();
            let fresh = Shelf::new(String::new(), stock, times);
            match self.shops.get_mut(&id) {
                Some(shelf) => shelf.restocked_as(fresh),
                None => {
                    self.shops.insert(id, fresh);
                }
            }
        }
        // This names the keepers and closes the shops nobody keeps.
        self.apply_maps(collision, scene, settings);
        self.retire_offers();
        for npc in self.npcs.values_mut() {
            let most = npc.scene.life.fight.as_ref().map_or(0, |f| f.health);
            npc.creature.health = npc.creature.health.min(most);
        }
    }

    /// Put new maps under a running world. `settings` gives the spawn, clinics and zones; the rest of it is ignored.
    ///
    /// Two placed creatures are the same one if they are of the same kind and have the same home.
    pub fn apply_maps(&mut self, collision: CollisionMap, mut scene: Scene, settings: WorldConfig) {
        self.end_copies();
        self.copies.keep(&mut scene.npcs, &settings.instances);
        self.collision = collision;
        self.stages = scene.stages;
        self.restage();
        self.cfg.spawn = settings.spawn;
        self.cfg.clinics = settings.clinics;
        self.cfg.zones = settings.zones;
        self.cfg.instances = settings.instances;
        self.cfg.exchange = settings.exchange;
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
    pub(super) fn arm_new(&mut self, id: u32, kind: u32) {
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
                player.exchange_open = false;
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
            let beside = npc.scene.when.and_then(|w| self.stages.beside.get(w));
            let map = beside.map_or(&self.collision, |map| &**map);
            if !walkable(map, npc.pos, npc.path.iter()) {
                npc.path.clear();
            }
            let home = npc.scene.pos;
            let to = match &npc.scene.life.movement {
                Movement::Places(places) if !places.contains(&npc.pos) => home,
                Movement::Places(_) => continue,
                _ if npc.pos != home && buried(map, npc.pos) => {
                    nearest_free(map, npc.pos).unwrap_or(home)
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
            self.settle_player(id, line_changed, &mut out);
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
        let lost: Vec<u32> = self
            .ground
            .iter()
            .filter(|(_, l)| l.spawn.is_none() && buried(self.map_always(), l.position))
            .map(|(&id, _)| id)
            .collect();
        for id in lost {
            let Some(lying) = self.ground.remove(&id) else {
                continue;
            };
            let position =
                nearest_free(self.map_always(), lying.position).unwrap_or(self.cfg.spawn);
            // Under a new id: clients take a known one to lie where it always has.
            self.lay(Lying { position, ..lying });
        }
        for player in self.players.values_mut() {
            let map = player.stage.map.as_deref().unwrap_or(&self.collision);
            if let Some(cache) = player.cache.as_mut()
                && buried(map, cache.position)
            {
                cache.position = nearest_free(map, cache.position).unwrap_or(self.cfg.spawn);
                player.cache_dirty = true;
            }
        }
    }
}

pub(super) fn buried(map: &CollisionMap, at: TileCoord) -> bool {
    map.get(at).contains(CollisionFlags::BLOCKED)
}

/// Whether each step of a path can still be taken.
pub(super) fn walkable<'a>(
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
pub(super) fn nearest_free(map: &CollisionMap, from: TileCoord) -> Option<TileCoord> {
    (0..=NEARBY).find_map(|ring| {
        (-ring..=ring)
            .flat_map(|dx| (-ring..=ring).map(move |dy| (dx, dy)))
            .filter(|(dx, dy)| dx.abs().max(dy.abs()) == ring)
            .map(|(dx, dy)| TileCoord::new(from.x + dx, from.y + dy, from.plane))
            .filter(|&at| !buried(map, at))
            .min_by_key(|at| {
                let (dx, dy) = (at.x - from.x, at.y - from.y);
                (dx * dx + dy * dy, at.x, at.y)
            })
    })
}
