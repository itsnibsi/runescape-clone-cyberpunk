//! Making things at a station: the window, what stands in the way and the exchange of items. A turn takes the
//! ingredients and gives the result together or not at all; what a turn does is in the skill's module.

use super::super::items::{FULL, tell};
use super::super::player::PlayerId;
use super::super::scene::{ObjectKey, Recipe};
use super::super::{Outbound, World, save_of};
use super::work::{Task, Work};
use super::{cooking, fabrication};
use crate::persist::AuditEntry;
use shared::inventory::Container;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;

const NO_MATERIALS: &str = "You don't have what you need for that.";

impl World {
    /// Whether this station has anything to make with the skill behind `option`.
    pub(in crate::world) fn makes(&self, station: u32, option: &str) -> bool {
        self.recipes
            .values()
            .any(|r| r.station == station && self.stats.make_option(r.stat) == Some(option))
    }

    /// Whether the item in this slot goes into something made at this station.
    pub(in crate::world) fn is_ingredient(&self, id: PlayerId, slot: u8, station: u32) -> bool {
        let held = self.players.get(&id);
        let Some(held) = held.and_then(|p| p.inventory.get(usize::from(slot))) else {
            return false;
        };
        self.recipes
            .values()
            .any(|r| r.station == station && r.inputs.iter().any(|i| i.0 == held.item))
    }

    pub(in crate::world) fn open_make(&mut self, id: PlayerId, station: ObjectKey) {
        if let Some(player) = self.players.get_mut(&id) {
            player.station = Some(station);
        }
    }

    /// The item in this slot has been used on this station. Where that leaves nothing to choose (it is the only one
    /// carried, one recipe here takes it and that can be made now), make it. Otherwise open the window.
    pub(in crate::world) fn use_on_station(
        &mut self,
        id: PlayerId,
        slot: u8,
        station: ObjectKey,
        out: &mut Vec<Outbound>,
    ) {
        match self.only_use(id, slot, station.0) {
            Some(recipe) => self.start_making(id, station, recipe, 1, 0, out),
            None => self.open_make(id, station),
        }
    }

    fn only_use(&self, id: PlayerId, slot: u8, station: u32) -> Option<u32> {
        let inventory = &self.players.get(&id)?.inventory;
        let item = inventory.get(usize::from(slot))?.item;
        let carried: u32 = inventory
            .items()
            .into_iter()
            .filter(|s| s.item == item)
            .map(|s| s.count)
            .sum();
        let mut takes = self
            .recipes
            .iter()
            .filter(|(_, r)| r.station == station && r.inputs.iter().any(|i| i.0 == item));
        let (&recipe, wanted) = takes.next()?;
        let settled = carried == 1 && takes.next().is_none();
        (settled && self.make_problem(id, wanted).is_none()).then_some(recipe)
    }

    /// `Make` or `MakeClose`. Making is ignored unless the window of the recipe's station is open.
    pub(in crate::world) fn make_intent(
        &mut self,
        id: PlayerId,
        msg: &ClientMessage,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let ClientMessage::Make { recipe, amount } = *msg else {
            // The client has closed it already, so there is nothing to tell.
            player.station = None;
            player.station_told = None;
            return;
        };
        let (Some(station), 1..) = (player.station, amount) else {
            return;
        };
        if self
            .recipes
            .get(&recipe)
            .is_some_and(|r| r.station == station.0)
        {
            self.start_making(id, station, recipe, amount, 1, out);
        }
    }

    /// Set to work on `amount` of a recipe of this station, or say why not. `lead` is as for `Work::making`.
    fn start_making(
        &mut self,
        id: PlayerId,
        station: ObjectKey,
        recipe: u32,
        amount: u32,
        lead: u64,
        out: &mut Vec<Outbound>,
    ) {
        // A script that takes the making does it all: the checks, the turns and what comes of them.
        if self.raise_make(id, station, recipe, amount) {
            return;
        }
        let Some(wanted) = self.recipes.get(&recipe) else {
            return;
        };
        let skill = wanted.stat;
        let beats = self.stats.turn_beats(skill);
        let problem = self.make_problem(id, wanted);
        let Some(at) = self.nearest_tile(id, station) else {
            return;
        };
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if let Some(problem) = problem {
            return tell(player, problem, out);
        }
        let start = match skill {
            StatId::COOKING => cooking::START,
            _ => fabrication::START,
        };
        tell(player, start, out);
        player.station = None;
        player.work = Some(Work::making(station, at, recipe, amount, beats, lead));
    }

    /// Why `id` cannot make one of these now.
    pub(super) fn make_problem(&self, id: PlayerId, recipe: &Recipe) -> Option<String> {
        let player = self.players.get(&id)?;
        if self.level(id, recipe.stat) < recipe.level {
            let (name, level) = (self.stats.name(recipe.stat), recipe.level);
            return Some(format!("You need a {name} level of {level} to do that."));
        }
        let Some(without) = without_inputs(&player.inventory, recipe) else {
            return Some(NO_MATERIALS.into());
        };
        // Whatever comes out of it has to have somewhere to go.
        let burnt = recipe.burns.map(|b| (b.item, 1));
        let full = [Some((recipe.output, recipe.count)), burnt]
            .into_iter()
            .flatten()
            .any(|(item, count)| !without.clone().add(item, count, self.stacks(item)));
        full.then(|| FULL.into())
    }

    fn stacks(&self, item: u32) -> bool {
        self.item_info.get(&item).is_some_and(|i| i.stackable)
    }

    /// Take the ingredients, give `result` and the XP, and save it all at once. False if nothing changed.
    pub(super) fn craft(
        &mut self,
        id: PlayerId,
        recipe: &Recipe,
        result: u32,
        xp: u32,
        out: &mut Vec<Outbound>,
    ) -> bool {
        // What goes wrong over a fire comes out one at a time.
        let made = if result == recipe.output {
            recipe.count
        } else {
            1
        };
        let stackable = self.stacks(result);
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        let Some(mut after) = without_inputs(&player.inventory, recipe) else {
            return false;
        };
        if !after.add(result, made, stackable) {
            return false;
        }
        player.inventory = after;
        player.inventory_dirty = true;
        self.add_xp(id, recipe.stat, xp, out);
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let mut save = save_of(player);
        let used = recipe.inputs.iter().map(|&(item, n)| (item, -i64::from(n)));
        let (tick, character) = (self.tick, player.character_id);
        let given = (result, i64::from(made));
        save.audit
            .extend(used.chain([given]).map(|(item, count)| AuditEntry {
                tick,
                character_id: Some(character),
                item,
                count,
                reason: "craft",
            }));
        self.saves.push(save);
        if result == recipe.output {
            self.tally(id, self.record.made);
        }
        true
    }

    /// A turn's work on `recipe`. Returns whether to carry on, and counts down what is left to make.
    pub(super) fn make_turn(&mut self, id: PlayerId, recipe: u32, out: &mut Vec<Outbound>) -> bool {
        let Some(recipe) = self.recipes.get(&recipe).cloned() else {
            return false;
        };
        if let Some(problem) = self.make_problem(id, &recipe) {
            if let Some(player) = self.players.get(&id) {
                tell(player, problem, out);
            }
            return false;
        }
        let made = match recipe.stat {
            StatId::COOKING => self.cook_turn(id, &recipe, out),
            _ => self.fabricate_turn(id, &recipe, out),
        };
        if !made {
            return false;
        }
        let work = self.players.get_mut(&id).and_then(|p| p.work.as_mut());
        let Some(Work {
            task: Task::Make { left, .. },
            ..
        }) = work
        else {
            return false;
        };
        // Asking for all counts nothing down.
        let all = *left == u32::MAX;
        if !all {
            *left -= 1;
            if *left == 0 {
                return false;
            }
        }
        // Stop at once rather than a turn later. Running out is no surprise to someone who asked for all.
        let Some(problem) = self.make_problem(id, &recipe) else {
            return true;
        };
        if let Some(player) = self.players.get(&id)
            && !(all && problem == NO_MATERIALS)
        {
            tell(player, problem, out);
        }
        false
    }

    /// Stage 8: tell each player whose make window opened or was closed.
    pub(in crate::world) fn stage_make_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            if player.station == player.station_told {
                continue;
            }
            let msg = match player.station {
                Some((station, ..)) => ServerMessage::MakeOpened { station },
                None => ServerMessage::MakeClosed,
            };
            player.station_told = player.station;
            out.push(Outbound {
                conn: player.conn,
                msg,
            });
        }
    }
}

/// The inventory with one lot of the recipe's ingredients taken out, if they are all there.
fn without_inputs(inventory: &Container, recipe: &Recipe) -> Option<Container> {
    let mut after = inventory.clone();
    for &(item, count) in &recipe.inputs {
        let mut left = count;
        for slot in 0..inventory.size() {
            if after.get(slot).is_some_and(|s| s.item == item) {
                left -= after.remove(slot, left);
            }
        }
        if left > 0 {
            return None;
        }
    }
    Some(after)
}
