//! What a character is busy at: one thing at a time, a turn every few beats, until something else is asked for or it
//! cannot go on. Each skill's module decides what a turn does.

use super::super::interaction::Target;
use super::super::items::{FULL, tell};
use super::super::player::PlayerId;
use super::super::scene::{Gather, ObjectKey};
use super::super::{Outbound, World, save_of};
use super::{fishing, salvaging, with_article};
use crate::persist::AuditEntry;
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::skills::gather_chance;
use shared::stats::StatId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Work {
    pub target: Target,
    /// Ticks until the next turn.
    pub wait: u64,
    /// The tile of the thing being worked at, for the animation.
    pub at: TileCoord,
    pub task: Task,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    /// Taking what the target gives.
    Gather,
    /// Making `left` more of a recipe at the target; `u32::MAX` is as many as possible.
    Make { recipe: u32, left: u32 },
}

impl Work {
    /// `lead` is 1 when asked for during the input stage, so that this tick's turn of the clock does not count, and 0
    /// after the work stage.
    pub(super) fn making(
        station: ObjectKey,
        at: TileCoord,
        recipe: u32,
        left: u32,
        beats: u64,
        lead: u64,
    ) -> Work {
        Work {
            target: Target::Object(station),
            wait: beats * TICKS_PER_BEAT + lead,
            at,
            task: Task::Make { recipe, left },
        }
    }
}

impl World {
    /// Ticks one turn of this stat's work takes.
    fn turn_ticks(&self, stat: StatId) -> u64 {
        self.stats.turn_beats(stat) * TICKS_PER_BEAT
    }

    /// An item as it is spoken of: `raw_eel` and `cooked_eel` are both an eel.
    pub(super) fn spoken_name(&self, item: u32) -> String {
        let name = self.item_info.get(&item).map(|i| i.name.as_str());
        let name = name.unwrap_or("something");
        let name = name.trim_start_matches("raw_");
        name.trim_start_matches("cooked_").replace('_', " ")
    }

    /// Why `id` cannot gather this now.
    fn gather_problem(&self, id: PlayerId, gather: &Gather) -> Option<String> {
        let player = self.players.get(&id)?;
        if self.level(id, gather.stat) < gather.level {
            let (name, level) = (self.stats.name(gather.stat), gather.level);
            return Some(format!("You need a {name} level of {level} to do that."));
        }
        if let Some(tool) = gather.tool {
            let mut held = player.inventory.items();
            held.extend(player.worn.items());
            if !held.iter().any(|s| s.item == tool) {
                let tool = with_article(&self.spoken_name(tool));
                return Some(format!("You need {tool}."));
            }
        }
        let stackable = self
            .item_info
            .get(&gather.item)
            .is_some_and(|i| i.stackable);
        let room = player.inventory.clone().add(gather.item, 1, stackable);
        (!room).then(|| FULL.to_string())
    }

    /// The player has reached something to gather from.
    pub(in crate::world) fn start_work(
        &mut self,
        id: PlayerId,
        target: Target,
        out: &mut Vec<Outbound>,
    ) {
        let Some((gather, at)) = self.gatherable(id, target) else {
            return;
        };
        // A script that takes the work does it all: the checks, the turns and what comes of them.
        if let Some(option) = self.stats.gather_option(gather.stat).map(str::to_string)
            && self.raise_work(id, target, &option)
        {
            return;
        }
        let problem = self.gather_problem(id, &gather);
        let wait = self.turn_ticks(gather.stat);
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if let Some(problem) = problem {
            return tell(player, problem, out);
        }
        let start = match gather.stat {
            StatId::FISHING => fishing::START,
            _ => salvaging::START,
        };
        tell(player, start, out);
        player.work = Some(Work {
            target,
            wait,
            at,
            task: Task::Gather,
        });
    }

    /// Stage 2: a turn for everyone whose wait is over.
    pub(in crate::world) fn stage_work(&mut self, out: &mut Vec<Outbound>) {
        let mut due = Vec::new();
        for player in self.players.values_mut() {
            if let Some(work) = &mut player.work {
                work.wait -= 1;
                if work.wait == 0 {
                    due.push((player.id, work.target, work.task));
                }
            }
        }
        for (id, target, task) in due {
            let next = match task {
                Task::Gather => self.gather_turn(id, target, out),
                Task::Make { recipe, .. } => {
                    let stat = self.recipes.get(&recipe).map(|r| r.stat);
                    stat.filter(|_| self.make_turn(id, recipe, out))
                        .map(|stat| self.turn_ticks(stat))
                }
            };
            let Some(wait) = next else {
                self.stop_work(id);
                continue;
            };
            if let Some(work) = self.players.get_mut(&id).and_then(|p| p.work.as_mut()) {
                work.wait = wait;
            }
        }
    }

    /// One turn at a heap or spot. The wait before the next, or `None` to stop.
    fn gather_turn(
        &mut self,
        id: PlayerId,
        target: Target,
        out: &mut Vec<Outbound>,
    ) -> Option<u64> {
        let (gather, _) = self.gatherable(id, target)?;
        if let Some(problem) = self.gather_problem(id, &gather) {
            if let Some(player) = self.players.get(&id) {
                tell(player, problem, out);
            }
            return None;
        }
        let carry_on = match gather.stat {
            StatId::SALVAGING => self.salvage_turn(id, &gather, out),
            StatId::FISHING => self.fish_turn(id, &gather, out),
            _ => false,
        };
        carry_on.then(|| self.turn_ticks(gather.stat))
    }

    fn stop_work(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.work = None;
        }
    }

    /// For the Simulation Lab's cross-check: how many of `turns` turns of a gather with these numbers bring something
    /// to the first player in the world, each rolled as a real turn is. `None` if nobody is here.
    pub fn sample_gather(
        &mut self,
        skill: StatId,
        needed: u8,
        chance: [u8; 2],
        turns: u32,
    ) -> Option<u32> {
        let id = *self.players.keys().next()?;
        let gather = Gather {
            stat: skill,
            level: needed,
            xp: 0,
            item: 0,
            tool: None,
            chance,
        };
        Some(
            (0..turns)
                .filter(|_| self.roll_gather(id, &gather))
                .count()
                .try_into()
                .unwrap_or(u32::MAX),
        )
    }

    /// Whether this turn brings something, drawn from the world's generator.
    pub(super) fn roll_gather(&mut self, id: PlayerId, gather: &Gather) -> bool {
        let level = self.level(id, gather.stat);
        self.rng
            .percent(gather_chance(gather.chance, level, gather.level))
    }

    /// Put what was got into the inventory with its XP, and save both at once. Returns whether there is room for more.
    pub(in crate::world) fn take_gathered(
        &mut self,
        id: PlayerId,
        gather: &Gather,
        out: &mut Vec<Outbound>,
    ) -> bool {
        let stackable = self
            .item_info
            .get(&gather.item)
            .is_some_and(|i| i.stackable);
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        if !player.inventory.add(gather.item, 1, stackable) {
            return false;
        }
        player.inventory_dirty = true;
        self.add_xp(id, gather.stat, gather.xp, out);
        self.tally(id, self.record.gathered);
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let mut save = save_of(player);
        save.audit.push(AuditEntry {
            tick: self.tick,
            character_id: Some(player.character_id),
            item: gather.item,
            count: 1,
            reason: "gather",
        });
        self.saves.push(save);
        let room = player.inventory.clone().add(gather.item, 1, stackable);
        if !room {
            tell(player, FULL, out);
        }
        room
    }
}
