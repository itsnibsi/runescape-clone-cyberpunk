//! What a character is busy at: one thing at a time, a turn every few beats, until something else is asked for or it
//! cannot go on. Each skill's module decides what a turn does.

use super::super::interaction::Target;
use super::super::items::{FULL, tell};
use super::super::player::PlayerId;
use super::super::scene::Gather;
use super::super::{Outbound, World, save_of};
use super::{fishing, salvaging, with_article};
use crate::persist::AuditEntry;
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::skills::Skill;

/// Levels above the requirement at which a chance stops improving.
const CHANCE_SPAN: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Work {
    pub target: Target,
    /// Ticks until the next turn.
    pub wait: u64,
    /// The tile of the thing being worked at, for the animation.
    pub at: TileCoord,
}

fn turn_ticks(skill: Skill) -> u64 {
    let beats = match skill {
        Skill::Salvaging => salvaging::TURN_BEATS,
        Skill::Fishing => fishing::TURN_BEATS,
        // Not gathered; content is checked for this.
        Skill::Fabrication | Skill::Cooking => 1,
    };
    beats * TICKS_PER_BEAT
}

impl World {
    /// An item as it is spoken of: `raw_eel` is an eel.
    pub(super) fn spoken_name(&self, item: u32) -> String {
        let name = self.item_info.get(&item).map(|i| i.name.as_str());
        let name = name.unwrap_or("something");
        name.trim_start_matches("raw_").replace('_', " ")
    }

    /// Why `id` cannot gather this now.
    fn gather_problem(&self, id: PlayerId, gather: &Gather) -> Option<String> {
        let player = self.players.get(&id)?;
        if self.level(id, gather.skill) < gather.level {
            let (name, level) = (gather.skill.name(), gather.level);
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
        let problem = self.gather_problem(id, &gather);
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if let Some(problem) = problem {
            return tell(player, problem, out);
        }
        let start = match gather.skill {
            Skill::Fishing => fishing::START,
            _ => salvaging::START,
        };
        tell(player, start, out);
        player.work = Some(Work {
            target,
            wait: turn_ticks(gather.skill),
            at,
        });
    }

    /// Stage 2: a turn for everyone whose wait is over.
    pub(in crate::world) fn stage_work(&mut self, out: &mut Vec<Outbound>) {
        let mut due = Vec::new();
        for player in self.players.values_mut() {
            if let Some(work) = &mut player.work {
                work.wait -= 1;
                if work.wait == 0 {
                    due.push((player.id, work.target));
                }
            }
        }
        for (id, target) in due {
            let Some((gather, _)) = self.gatherable(id, target) else {
                self.stop_work(id);
                continue;
            };
            let problem = self.gather_problem(id, &gather);
            let carry_on = match problem {
                Some(problem) => {
                    if let Some(player) = self.players.get(&id) {
                        tell(player, problem, out);
                    }
                    false
                }
                None => match gather.skill {
                    Skill::Salvaging => self.salvage_turn(id, &gather, out),
                    Skill::Fishing => self.fish_turn(id, &gather, out),
                    Skill::Fabrication | Skill::Cooking => false,
                },
            };
            if !carry_on {
                self.stop_work(id);
            } else if let Some(work) = self.players.get_mut(&id).and_then(|p| p.work.as_mut()) {
                work.wait = turn_ticks(gather.skill);
            }
        }
    }

    fn stop_work(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.work = None;
        }
    }

    /// Whether this turn brings something, drawn from the world's generator.
    pub(super) fn roll_gather(&mut self, id: PlayerId, gather: &Gather) -> bool {
        let level = self.level(id, gather.skill);
        let above = u32::from(level.saturating_sub(gather.level)).min(CHANCE_SPAN);
        let [low, high] = gather.chance.map(u32::from);
        let chance = low + high.saturating_sub(low) * above / CHANCE_SPAN;
        self.rng.percent(chance)
    }

    /// Put what was got into the inventory with its XP, and save both at once. Returns whether there is room for more.
    pub(super) fn take_gathered(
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
        self.add_xp(id, gather.skill, gather.xp, out);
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
