//! Runs: scripts the engine starts on its own for a creature, and the verbs they share with conversations. A swing
//! that has a handler becomes a run owned by the attacker; a blow that lands and leaves someone standing becomes a run
//! owned by the one hit (ADR 0032, cut 4). A run may wait with `wait_ticks`; the world ends it, running the
//! `interrupt` handler, when its owner is stunned or has lost its target.
//!
//! One run of a kind per owner at a time. A run raised while another is executing waits until that one has asked for
//! all it will this tick, and a chain of runs answering each other stops after `MAX_CHAIN` links.

use super::dialogue::MAX_REQUESTS;
use super::interaction::{Action, Target};
use super::player::PlayerId;
use super::scene::{ObjectKey, SceneNpc};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use crate::script::{
    Answer, EngineEvent, EventKind, Request, Script, ScriptEntity, ScriptObject, Step, StrikeKind,
    WorkTarget,
};
use shared::coords::TileCoord;
use shared::protocol::HitKind;

/// The most links in a chain of runs that start each other (a hit handler that strikes back, and so on).
pub(super) const MAX_CHAIN: u8 = 4;

/// A script of one entity's that may still be waiting.
#[derive(Debug)]
pub(super) struct Run {
    script: Script,
    /// The first tick it goes on at.
    wake: u64,
    /// Links in the chain that started it.
    depth: u8,
    /// Whom a swing is at, for noticing that the owner has turned away.
    target: u32,
    /// What work is at, for noticing that it is gone and that the same thing was asked for again.
    at: Option<Target>,
    /// A work run that makes things at a station, rather than gathering.
    making: bool,
    /// Which of the target's options set a gathering run going.
    option: Option<u8>,
}

/// What a work run has exchanged since it last waited: saved in one piece with the XP and vars it gave.
#[derive(Debug)]
pub(super) struct Turn {
    /// The audit's word for it.
    pub(super) reason: &'static str,
    pub(super) audit: Vec<AuditEntry>,
}

impl Run {
    pub(super) fn digest(&self, owner: u32, kind: EventKind) -> [u64; 4] {
        [
            u64::from(owner),
            kind as u64,
            self.wake,
            u64::from(self.target) | u64::from(self.depth) << 32,
        ]
    }
}

/// An event waiting for the run that raised it to finish asking. Who is in it is written down when it is raised:
/// the blow that raised it may have felled one of them by the time it starts.
#[derive(Clone, Debug)]
pub(super) enum Raised {
    Attack {
        attacker: ScriptEntity,
        target: ScriptEntity,
        option: String,
        /// Which of the attacker's swings this is, from 1.
        nth: u32,
    },
    Hit {
        target: ScriptEntity,
        source: ScriptEntity,
        amount: u32,
    },
    Deal {
        attacker: ScriptEntity,
        target: ScriptEntity,
        amount: u32,
        tick: u64,
    },
    Fell {
        actor: ScriptEntity,
        target: ScriptEntity,
    },
    Eat {
        actor: ScriptEntity,
        food: String,
        heal: u32,
    },
    Work {
        actor: ScriptEntity,
        target: WorkTarget,
        option: String,
        at: Target,
    },
    Make {
        actor: ScriptEntity,
        station: WorkTarget,
        recipe: String,
        amount: Option<u32>,
        direct: bool,
        at: Target,
    },
}

/// What a swing by this attacker does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AttackState {
    /// No handler: the engine's own swing.
    Unbound,
    /// A handler, and its last run is still winding up.
    Busy,
    /// A handler, and this tick's time for scripts is spent.
    Deferred,
    Ready,
}

impl World {
    /// An entity as scripts see it; `None` if it is not here.
    pub(super) fn script_entity(&self, id: u32) -> Option<ScriptEntity> {
        if let Some(player) = self.players.get(&PlayerId(id)) {
            return Some(ScriptEntity {
                id,
                def: None,
                name: player.name.clone(),
                x: player.pos.x,
                y: player.pos.y,
                level: player.pos.real().plane,
            });
        }
        let npc = self.npcs.get(&id)?;
        Some(ScriptEntity {
            id,
            def: Some(npc.scene.npc),
            name: npc.scene.name.clone(),
            x: npc.pos.x,
            y: npc.pos.y,
            level: npc.pos.real().plane,
        })
    }

    /// The content id of a creature, `None` for a player.
    fn def_of(&self, id: u32) -> Option<u32> {
        if self.players.contains_key(&PlayerId(id)) {
            None
        } else {
            self.npcs.get(&id).map(|n| n.scene.npc)
        }
    }

    pub(super) fn attack_state(&self, attacker: u32) -> AttackState {
        let Some(scripts) = self.scripts.as_ref() else {
            return AttackState::Unbound;
        };
        if !scripts.has_event(EventKind::Attack, self.def_of(attacker)) {
            AttackState::Unbound
        } else if self.runs.contains_key(&(attacker, EventKind::Attack)) {
            AttackState::Busy
        } else if self.script_over_budget() {
            AttackState::Deferred
        } else {
            AttackState::Ready
        }
    }

    /// Put off one script resume, to say so in the log at the end of the stage.
    pub(super) fn note_deferred(&mut self, count: u64) {
        if count > 0 {
            self.script_deferred += count;
            tracing::warn!(deferred = count, tick = self.tick, "script_deferred");
        }
    }

    /// Raise an attack. Only called with `attack_state` `Ready`.
    pub(super) fn raise_attack(&mut self, attacker: u32, target: u32, option: &str) {
        let (Some(attacker), Some(target)) =
            (self.script_entity(attacker), self.script_entity(target))
        else {
            return;
        };
        let nth = self.creature_mut(attacker.id).map_or(0, |c| {
            c.swings = c.swings.wrapping_add(1);
            c.swings
        });
        self.raise(Raised::Attack {
            attacker,
            target,
            nth,
            option: option.to_string(),
        });
    }

    /// Raise a hit, if anything is bound to it for the one hit.
    pub(super) fn raise_hit(&mut self, target: u32, source: u32, amount: u32) {
        let bound = self
            .scripts
            .as_ref()
            .is_some_and(|s| s.has_event(EventKind::Hit, self.def_of(target)));
        if let (true, Some(target), Some(source)) = (
            bound,
            self.script_entity(target),
            self.script_entity(source),
        ) {
            self.raise(Raised::Hit {
                target,
                source,
                amount,
            });
        }
    }

    /// Raise the damage a player dealt, for the XP it earns.
    pub(super) fn raise_deal(&mut self, attacker: u32, target: u32, amount: u32) {
        let (Some(attacker), Some(target)) =
            (self.script_entity(attacker), self.script_entity(target))
        else {
            return;
        };
        let tick = self.tick;
        self.raise(Raised::Deal {
            attacker,
            target,
            amount,
            tick,
        });
    }

    /// Raise the fall of `npc`, already taken out of the world, for the player whose kill it is. Nothing if they are
    /// not here.
    pub(super) fn raise_fell(&mut self, player: u32, id: u32, npc: &SceneNpc, at: TileCoord) {
        let Some(actor) = self.script_entity(player) else {
            return;
        };
        let target = ScriptEntity {
            id,
            def: Some(npc.npc),
            name: npc.name.clone(),
            x: at.x,
            y: at.y,
            level: at.real().plane,
        };
        self.raise(Raised::Fell { actor, target });
    }

    /// Raise a meal; the food is already gone from the pack.
    pub(super) fn raise_eat(&mut self, actor: u32, food: &str, heal: u32) {
        let Some(actor) = self.script_entity(actor) else {
            return;
        };
        self.raise(Raised::Eat {
            actor,
            food: food.to_string(),
            heal,
        });
    }

    /// What a script sees of a thing that is worked at.
    fn work_target(&self, id: PlayerId, at: Target) -> Option<WorkTarget> {
        match at {
            Target::Npc(npc) => self.script_entity(npc).map(WorkTarget::Npc),
            Target::Object(key) => self.object_for(id, key).map(|object| WorkTarget::Object {
                def: key.0,
                placed: ScriptObject {
                    x: key.1,
                    y: key.2,
                    level: key.3,
                    rot: object.rot,
                    width: object.footprint.width,
                    length: object.footprint.length,
                },
            }),
            Target::Ground(_) | Target::Cache(_) => None,
        }
    }

    /// The player has asked for `amount` of a recipe (`u32::MAX` is all) at this station: raise `make`, if a script is
    /// bound to it. `direct` is as for `EngineEvent::Make`.
    pub(super) fn raise_make(
        &mut self,
        id: PlayerId,
        station: ObjectKey,
        recipe: u32,
        amount: u32,
        direct: bool,
    ) {
        let at = Target::Object(station);
        let Some(target) = self.work_target(id, at) else {
            return;
        };
        let bound = self
            .scripts
            .as_ref()
            .is_some_and(|s| s.has_work(EventKind::Make, &target));
        let (Some(actor), Some(wanted), true) =
            (self.script_entity(id.0), self.recipes.get(&recipe), bound)
        else {
            return;
        };
        self.raise(Raised::Make {
            actor,
            station: target,
            recipe: wanted.key.clone(),
            amount: (amount != u32::MAX).then_some(amount),
            direct,
            at,
        });
    }

    /// The player has reached something to work at: raise `work`, if a script is bound to it.
    pub(super) fn raise_work(&mut self, id: PlayerId, at: Target, option: &str) {
        let target = self.work_target(id, at);
        let bound = target
            .as_ref()
            .zip(self.scripts.as_ref())
            .is_some_and(|(target, scripts)| scripts.has_work(EventKind::Work, target));
        let (Some(target), Some(actor), true) = (target, self.script_entity(id.0), bound) else {
            return;
        };
        self.raise(Raised::Work {
            actor,
            target,
            option: option.to_string(),
            at,
        });
    }

    /// What the player's work run is at, if they have one.
    pub(super) fn working_at(&self, id: PlayerId) -> Option<Target> {
        self.runs.get(&(id.0, EventKind::Work))?.at
    }

    /// Whether the player is gathering from what `action` is at by script already, and in the same way. Making is not
    /// counted: asking for the station again is how to choose something else.
    pub(super) fn gathering_so(&self, id: PlayerId, action: Action) -> bool {
        let run = self.runs.get(&(id.0, EventKind::Work));
        run.is_some_and(|run| {
            !run.making && run.at == Some(action.target) && run.option == Some(action.option)
        })
    }

    /// Stop whatever the player is working at; its `interrupt` handler is told why at the start of the next tick.
    /// Everything that takes a player away from their work comes here.
    pub(super) fn end_work(&mut self, id: PlayerId, reason: &'static str) {
        let Some(run) = self.runs.remove(&(id.0, EventKind::Work)) else {
            return;
        };
        self.interrupted
            .push((id, run.script.key().to_string(), reason));
        self.work_over(id.0);
    }

    /// A work run is over, however it ended: the player stops being shown at work.
    fn work_over(&mut self, owner: u32) {
        if let Some(player) = self.players.get_mut(&PlayerId(owner)) {
            player.animating = None;
        }
    }

    /// Show the owner of a work run at work on what it is at.
    fn animate(&mut self, owner: u32, at: Option<Target>) {
        let tile = at.and_then(|at| self.nearest_tile_of(PlayerId(owner), at));
        if let Some(player) = self.players.get_mut(&PlayerId(owner)) {
            player.animating = tile;
        }
    }

    /// Start it now, or when the run that is executing has finished asking.
    fn raise(&mut self, raised: Raised) {
        match self.run_depth {
            Some(depth) => self.raised.push_back((raised, depth + 1)),
            None => {
                self.run_depth = Some(0);
                self.begin(raised, 0);
                self.drain_raised();
                self.run_depth = None;
            }
        }
    }

    /// Start what the runs that have finished asking raised, which may raise more, up to the chain cap.
    fn drain_raised(&mut self) {
        while let Some((raised, depth)) = self.raised.pop_front() {
            if depth > MAX_CHAIN {
                self.chain_dropped += 1;
                continue;
            }
            self.run_depth = Some(depth);
            self.begin(raised, depth);
        }
    }

    /// Build the script for an event and run it until it waits or ends.
    fn begin(&mut self, raised: Raised, depth: u8) {
        let (kind, owner, other) = match &raised {
            Raised::Attack {
                attacker, target, ..
            } => (EventKind::Attack, attacker.id, target.id),
            Raised::Hit { target, source, .. } => (EventKind::Hit, target.id, source.id),
            Raised::Deal {
                attacker, target, ..
            } => (EventKind::Deal, attacker.id, target.id),
            Raised::Fell { actor, target } => (EventKind::Fell, actor.id, target.id),
            Raised::Eat { actor, .. } => (EventKind::Eat, actor.id, actor.id),
            // Making is work: one run of either at a time, ended by the same things.
            Raised::Work { actor, .. } | Raised::Make { actor, .. } => {
                (EventKind::Work, actor.id, actor.id)
            }
        };
        if self.runs.contains_key(&(owner, kind)) {
            return;
        }
        let Some(scripts) = self.scripts.as_ref() else {
            return;
        };
        let event = match &raised {
            Raised::Attack {
                attacker,
                target,
                option,
                nth,
            } => EngineEvent::Attack {
                attacker,
                target,
                option,
                nth: *nth,
            },
            Raised::Hit {
                target,
                source,
                amount,
            } => EngineEvent::Hit {
                target,
                source,
                amount: *amount,
            },
            Raised::Deal {
                attacker,
                target,
                amount,
                tick,
            } => EngineEvent::Deal {
                actor: attacker,
                target,
                amount: *amount,
                tick: *tick,
            },
            Raised::Fell { actor, target } => EngineEvent::Fell { actor, target },
            Raised::Eat { actor, food, heal } => EngineEvent::Eat {
                actor,
                food,
                heal: *heal,
            },
            Raised::Work {
                actor,
                target,
                option,
                ..
            } => EngineEvent::Work {
                actor,
                target,
                option,
            },
            Raised::Make {
                actor,
                station,
                recipe,
                amount,
                direct,
                ..
            } => EngineEvent::Make {
                actor,
                station,
                recipe,
                amount: *amount,
                direct: *direct,
            },
        };
        let Some(script) = scripts.start_event(&event) else {
            return;
        };
        self.script_runs += 1;
        let run = Run {
            script,
            wake: 0,
            depth,
            target: if kind == EventKind::Attack { other } else { 0 },
            at: match &raised {
                Raised::Work { at, .. } | Raised::Make { at, .. } => Some(*at),
                _ => None,
            },
            making: matches!(raised, Raised::Make { .. }),
            option: match &raised {
                Raised::Work { at, option, .. } => self.option_at(PlayerId(owner), *at, option),
                _ => None,
            },
        };
        self.resume_run((owner, kind), run);
        // The killing blow saved before what its scripts gave, so save again now that they have.
        if (kind == EventKind::Fell || kind == EventKind::Deal && self.creature(other).is_none())
            && let Some(player) = self.players.get(&PlayerId(owner))
        {
            self.saves.push(save_of(player));
        }
    }

    /// Run it until it waits (it is kept), ends or fails.
    fn resume_run(&mut self, key: (u32, EventKind), mut run: Run) {
        let (owner, kind) = key;
        let mut answer = Answer::Go;
        let mut out = Vec::new();
        let making = run.making;
        self.turn = (kind == EventKind::Work).then(|| Turn {
            reason: if making { "craft" } else { "gather" },
            audit: Vec::new(),
        });
        for _ in 0..MAX_REQUESTS {
            let Some(scripts) = self.scripts.as_ref() else {
                break;
            };
            let request = match scripts.resume(&mut run.script, answer) {
                Step::Ask(Request::Wait(ticks)) => {
                    run.wake = self.tick + u64::from(ticks);
                    self.runs.insert(key, run);
                    break;
                }
                Step::Ask(Request::Animate) => {
                    self.animate(owner, run.at);
                    // Setting to work closes the Make window; a refusal leaves it open.
                    if making && let Some(player) = self.players.get_mut(&PlayerId(owner)) {
                        player.station = None;
                    }
                    answer = Answer::Go;
                    continue;
                }
                Step::Ask(Request::Exhaust(ticks)) => {
                    answer = Answer::Yes(run.at.is_some_and(|at| self.exhaust(at, ticks)));
                    continue;
                }
                Step::Ask(Request::Exhausted) => {
                    answer = Answer::Yes(run.at.is_some_and(|at| self.is_exhausted(at)));
                    continue;
                }
                Step::Ask(request) => request,
                Step::Finished => break,
                Step::Failed(why) => {
                    tracing::error!(owner, event = kind.word(), "script ended: {why}");
                    break;
                }
            };
            let Some(next) = self.run_request(owner, request, &mut out) else {
                tracing::error!(
                    owner,
                    event = kind.word(),
                    "script ended: that request is not for a run"
                );
                break;
            };
            answer = next;
        }
        self.pending_out.extend(out);
        if let Some(turn) = self.turn.take()
            && !turn.audit.is_empty()
            && let Some(player) = self.players.get(&PlayerId(owner))
        {
            let mut save = save_of(player);
            save.audit = turn.audit;
            self.saves.push(save);
        }
        if kind == EventKind::Work && !self.runs.contains_key(&key) {
            self.work_over(owner);
        }
    }

    /// Everything a run may ask: the verbs of any entity, and for a player's own run the player's verbs.
    fn run_request(
        &mut self,
        owner: u32,
        request: Request,
        out: &mut Vec<Outbound>,
    ) -> Option<Answer> {
        if self.players.contains_key(&PlayerId(owner)) {
            self.simple_request(PlayerId(owner), request, out)
        } else {
            self.entity_request(owner, request).ok()
        }
    }

    /// The verbs any entity's script may use, a creature's included. Hands back what is not one of them.
    pub(super) fn entity_request(
        &mut self,
        owner: u32,
        request: Request,
    ) -> Result<Answer, Request> {
        Ok(match request {
            Request::Hp(id) => Answer::Number(count(self.creature(id).map_or(0, |c| c.health))),
            Request::MaxHp(id) => Answer::Number(count(self.max_health_for(id))),
            Request::Heal { target, amount } => {
                let max = self.max_health_for(target);
                let Some(c) = self.creature_mut(target) else {
                    return Ok(Answer::Number(0));
                };
                let healed = amount.min(max.saturating_sub(c.health));
                c.health += healed;
                if healed > 0 {
                    self.tell_health(target);
                }
                Answer::Number(count(healed))
            }
            Request::Strike {
                target,
                amount,
                kind,
            } => Answer::Number(count(self.script_strike(owner, target, amount, kind))),
            Request::CombatStat { target, stat } => {
                Answer::Number(count(self.combat_stat_of(target, stat)))
            }
            Request::TakeSure => Answer::Yes(self.take_sure(owner)),
            Request::Guard { percent, beats } => {
                self.guard(owner, percent, beats);
                Answer::Go
            }
            Request::Mark {
                target,
                beats,
                reach,
            } => {
                self.mark(owner, target, beats, reach);
                Answer::Go
            }
            Request::Near { tiles, nth } => {
                Answer::Number(nth_of(&self.people_near(owner, tiles), nth))
            }
            Request::Marked(nth) => Answer::Number(nth_of(&self.marked(owner), nth)),
            Request::GoFor(target) => {
                let here = self.players.contains_key(&PlayerId(target));
                let turned = self.npcs.get_mut(&owner).filter(|_| here);
                Answer::Yes(turned.map(|n| n.creature.target = Some(target)).is_some())
            }
            Request::CallIn { npc, amount } => {
                Answer::Number(count(self.call_in(owner, &npc, amount)))
            }
            Request::OnMark(target) => Answer::Yes(self.on_mark(owner, target)),
            Request::Noise(tiles) => Answer::Number(count(self.noise(owner, tiles))),
            Request::Sure(beats) => {
                let until = self.tick + u64::from(beats) * shared::constants::TICKS_PER_BEAT;
                if let Some(c) = self.creature_mut(owner) {
                    c.sure_until = until;
                }
                Answer::Go
            }
            Request::TakeShot { target } => Answer::Yes(self.take_shot(owner, target)),
            Request::AbilityStat { id, field } => {
                Answer::Number(count(self.ability_stat(id, field)))
            }
            Request::Afflict { target, kind } => {
                self.afflict(owner, target, kind);
                Answer::Go
            }
            Request::Random { low, high } => {
                let span = u64::try_from(i64::from(high) - i64::from(low)).unwrap_or(0);
                let drawn = i64::try_from(self.rng.between(0, span)).unwrap_or(0);
                Answer::Number(i32::try_from(i64::from(low) + drawn).unwrap_or(low))
            }
            other => return Err(other),
        })
    }

    /// `attacker` hits `target` for `amount`, as a swing's blow would: it counts as fighting, the target turns on
    /// the attacker if it was free to, and guards, XP and a fall follow. Returns the damage dealt.
    fn script_strike(&mut self, attacker: u32, target: u32, amount: u32, kind: StrikeKind) -> u32 {
        if self.creature(attacker).is_none() || self.creature(target).is_none() {
            return 0;
        }
        let tick = self.tick;
        if let Some(c) = self.creature_mut(attacker) {
            c.last_fight = tick;
        }
        self.provoke(attacker, target);
        let (raw, kind) = match kind {
            StrikeKind::Miss => (0, HitKind::Miss),
            StrikeKind::Hit => (amount, HitKind::Hit),
            StrikeKind::Sure => (amount, HitKind::Sure),
        };
        self.hurt(attacker, target, raw, kind)
    }

    /// Run an `interrupt` handler for a script of `owner`'s that was ended, to the end. It may not wait or ask.
    pub(super) fn run_interrupt_for(
        &mut self,
        owner: u32,
        key: &str,
        reason: &str,
        out: &mut Vec<Outbound>,
    ) {
        let (Some(entity), Some(scripts)) = (self.script_entity(owner), self.scripts.as_ref())
        else {
            return;
        };
        let Some(script) = scripts.start_interrupt(key, &entity, reason) else {
            return;
        };
        self.run_to_end(owner, script, key, out);
    }

    /// Run a handler the engine wants an answer from at once, to the end. It may not wait or ask the player.
    pub(super) fn run_to_end(
        &mut self,
        owner: u32,
        mut script: Script,
        key: &str,
        out: &mut Vec<Outbound>,
    ) {
        let mut answer = Answer::Go;
        for _ in 0..MAX_REQUESTS {
            let Some(scripts) = self.scripts.as_ref() else {
                return;
            };
            let request = match scripts.resume(&mut script, answer) {
                Step::Ask(request) => request,
                Step::Finished => return,
                Step::Failed(why) => {
                    tracing::error!(key, "handler ended: {why}");
                    return;
                }
            };
            let Some(next) = self.run_request(owner, request, out) else {
                tracing::error!(key, "handler ended: it cannot wait, ask or do that");
                return;
            };
            answer = next;
        }
    }

    /// Why a waiting run must end, if it must.
    fn run_ends(&self, owner: u32, kind: EventKind, run: &Run) -> Option<&'static str> {
        let Some(creature) = self.creature(owner) else {
            return Some("gone");
        };
        if kind == EventKind::Work {
            let lost = run
                .at
                .is_none_or(|at| self.nearest_tile_of(PlayerId(owner), at).is_none());
            return if lost {
                Some("target_lost")
            } else if creature.target.is_some() {
                Some("started")
            } else {
                None
            };
        }
        if kind != EventKind::Attack {
            return None;
        }
        if self.tick < creature.stunned_until {
            return Some("stunned");
        }
        let at_it = creature.target == Some(run.target) && self.creature(run.target).is_some();
        let safe = self.in_safe_zone(owner) || self.in_safe_zone(run.target);
        (!at_it || safe).then_some("target_lost")
    }

    /// Stage 2: end the runs that must end, then go on with those whose wait is over, in owner order, until the
    /// tick's time for scripts is spent. Those left over go first next tick.
    pub(super) fn stage_runs(&mut self) {
        let mut ending = Vec::new();
        for (&(owner, kind), run) in &self.runs {
            if let Some(reason) = self.run_ends(owner, kind, run) {
                ending.push(((owner, kind), reason));
            }
        }
        let mut out = Vec::new();
        for (key, reason) in ending {
            if let Some(run) = self.runs.remove(&key)
                && reason != "gone"
            {
                self.run_interrupt_for(key.0, run.script.key(), reason, &mut out);
            }
            match key.1 {
                EventKind::Work => self.work_over(key.0),
                EventKind::Attack => self.call_off(key.0),
                _ => {}
            }
        }
        self.pending_out.extend(out);
        let due: Vec<(u32, EventKind)> = self
            .runs
            .iter()
            .filter(|(_, run)| run.wake <= self.tick)
            .map(|(&key, _)| key)
            .collect();
        let mut deferred = 0;
        for key in due {
            if self.script_over_budget() {
                deferred += 1;
                continue;
            }
            let Some(run) = self.runs.remove(&key) else {
                continue;
            };
            self.script_runs += 1;
            self.run_depth = Some(run.depth);
            self.resume_run(key, run);
            self.drain_raised();
            self.run_depth = None;
        }
        self.note_deferred(deferred);
    }
}

/// A count as the `i32` scripts are answered with.
pub(super) fn count(n: u32) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// The `nth` of `ids`, from 1; 0 past the last, which is nobody's id.
fn nth_of(ids: &[u32], nth: u32) -> i32 {
    let at = usize::try_from(nth).unwrap_or(usize::MAX).saturating_sub(1);
    ids.get(at).map_or(0, |&id| count(id))
}
