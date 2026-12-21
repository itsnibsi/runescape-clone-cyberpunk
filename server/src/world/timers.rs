//! NPC timers: scripts that run by themselves, now and then. The world holds the time left; a handler runs, asks for
//! what it wants and ends. See `docs/design/scripting.md` and ADR 0014.

use super::dialogue::MAX_REQUESTS;
use super::interaction::Target;
use super::interest::{Change, visibility_change};
use super::items::tell;
use super::scene::Movement;
use super::skills::fishing;
use super::{Outbound, World};
use crate::script::{Answer, Request, Script, Step};
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::stats::StatId;

impl World {
    /// Bring the timers in line with the loaded scripts. One that is already running keeps its time left, unless the
    /// new interval is shorter than that.
    pub(super) fn arm_timers(&mut self) {
        let mut old = std::mem::take(&mut self.timers);
        let Some(scripts) = self.scripts.as_ref() else {
            return;
        };
        for (&id, npc) in &self.npcs {
            for (name, (low, high)) in scripts.timers(npc.scene.npc) {
                let key = (id, name.to_string());
                let left = match old.remove(&key) {
                    Some(left) => left.min(u64::from(high) * TICKS_PER_BEAT),
                    None => self.rng.between(low.into(), high.into()) * TICKS_PER_BEAT,
                };
                self.timers.insert(key, left);
            }
        }
    }

    /// Stage 2: run what is due, in entity-id and then name order.
    pub(super) fn stage_timers(&mut self, out: &mut Vec<Outbound>) {
        let mut due = Vec::new();
        for (key, left) in &mut self.timers {
            *left -= 1;
            if *left == 0 {
                due.push(key.clone());
            }
        }
        let mut deferred = 0u64;
        for (id, name) in due {
            // Over budget: it fires on the next tick instead.
            if self.script_over_budget() {
                self.timers.insert((id, name), 1);
                deferred += 1;
                continue;
            }
            let (Some(npc), Some(scripts)) = (self.npcs.get(&id), self.scripts.as_ref()) else {
                continue;
            };
            let kind = npc.scene.npc;
            let Some((low, high)) = scripts.interval(kind, &name) else {
                continue;
            };
            let script = scripts.start_timer(kind, &name);
            // Set again before it runs, so that a failing script is tried again later.
            let next = self.rng.between(low.into(), high.into()) * TICKS_PER_BEAT;
            self.timers.insert((id, name.clone()), next);
            self.script_runs += 1;
            if let Some(script) = script
                && let Err(why) = self.run_timer(id, script, out)
            {
                tracing::error!(npc = id, timer = name, "script ended: {why}");
            }
        }
        self.note_deferred(deferred);
    }

    fn run_timer(
        &mut self,
        npc: u32,
        mut script: Script,
        out: &mut Vec<Outbound>,
    ) -> Result<(), String> {
        let mut answer = Answer::Go;
        for _ in 0..MAX_REQUESTS {
            let Some(scripts) = self.scripts.as_ref() else {
                return Ok(());
            };
            answer = match scripts.resume(&mut script, answer) {
                Step::Ask(Request::Relocate) => Answer::Yes(self.relocate(npc, out)),
                Step::Ask(_) => return Err("there is no player in a timer".into()),
                Step::Finished => return Ok(()),
                Step::Failed(why) => return Err(why),
            };
        }
        Err("asked for too much".into())
    }

    /// Move an NPC to another of its places that nobody is on. Whether it went.
    fn relocate(&mut self, id: u32, out: &mut Vec<Outbound>) -> bool {
        let Some(npc) = self.npcs.get(&id) else {
            return false;
        };
        let Movement::Places(places) = &npc.scene.life.movement else {
            return false;
        };
        let home = npc.scene.pos;
        let free: Vec<TileCoord> = std::iter::once(&home)
            .chain(places)
            .copied()
            .filter(|&place| self.npcs.values().all(|other| other.pos != place))
            .collect();
        if free.is_empty() {
            return false;
        }
        let last = u64::try_from(free.len() - 1).unwrap_or(0);
        let pick = usize::try_from(self.rng.between(0, last)).unwrap_or(0);
        let to = free[pick];
        let fishing = npc
            .scene
            .life
            .gather
            .is_some_and(|g| g.stat == StatId::FISHING);
        if let Some(npc) = self.npcs.get_mut(&id) {
            npc.pos = to;
        }
        self.jumped.insert(id);
        self.left_behind(id, to, fishing, out);
        true
    }

    /// Whoever was working at it stops; whoever was on the way gives up if it went out of sight.
    pub(super) fn left_behind(
        &mut self,
        npc: u32,
        to: TileCoord,
        fishing: bool,
        out: &mut Vec<Outbound>,
    ) {
        let target = Target::Npc(npc);
        let workers: Vec<super::player::PlayerId> = self
            .players
            .values()
            .filter(|p| {
                p.work.is_some_and(|w| w.target == target) || self.working_at(p.id) == Some(target)
            })
            .map(|p| p.id)
            .collect();
        for &id in &workers {
            self.end_work(id, "target_lost");
        }
        for player in self.players.values_mut() {
            if fishing && workers.contains(&player.id) {
                tell(player, fishing::MOVED, out);
            }
            if player.pending.is_some_and(|a| a.target == target)
                && visibility_change(true, player.pos, to) == Change::Leave
            {
                player.pending = None;
                player.path.clear();
            }
        }
    }
}
