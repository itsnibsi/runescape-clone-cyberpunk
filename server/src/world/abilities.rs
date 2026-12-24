//! Abilities: a press, the wait for it to be usable, and what it does. Swings and damage are `combat`'s.

use super::combat::Event;
use super::interaction::{Action, Target};
use super::player::PlayerId;
use super::runs::AttackState;
use super::{Outbound, World};
use crate::script::{AbilityField, Affliction, EngineEvent};
use shared::combat::{
    ADRENALINE_BASIC_AUTO, ADRENALINE_MAX, AbilityKind, BLEED_EVERY_BEATS, GLOBAL_COOLDOWN_BEATS,
};
use shared::constants::{TICKS_PER_BEAT, TICKS_PER_BEAT_U32};
use shared::content::AbilityDef;
use shared::numeric::sat_u32_from_u64;
use shared::protocol::{Effect, HitKind, ServerMessage};
use shared::stats::StatId;

/// Damage still to come out of a creature.
#[derive(Clone, Copy, Debug)]
pub struct Bleed {
    /// Entity id of whoever cut, who gets the XP.
    pub by: u32,
    pub left: u32,
    /// How many more times it will bite.
    parts: u32,
    pub next: u64,
}

const NO_TARGET: &str = "You are not fighting anything.";
const NOT_READY: &str = "Not ready yet.";
const NEEDS_GUN: &str = "Needs a gun.";
const NOT_WITH_GUN: &str = "Not with a gun.";
const NOT_FITTED: &str = "You have nothing fitted that does that.";

/// As many as the bar has slots.
const MOST_AUTO: usize = 12;

const fn ticks(beats: u32) -> u64 {
    beats as u64 * TICKS_PER_BEAT
}

impl World {
    /// The NPC that carrying out `action` would start a fight with.
    pub(super) fn attacked_by(&self, action: Action) -> Option<u32> {
        let Target::Npc(id) = action.target else {
            return None;
        };
        let npc = self.npcs.get(&id)?;
        let option = npc.scene.options.get(usize::from(action.option))?;
        (option == "Attack" && npc.scene.life.fight.is_some()).then_some(id)
    }

    /// Whom `id` is fighting, or is on the way to fight.
    fn opponent(&self, id: PlayerId) -> Option<u32> {
        let player = self.players.get(&id)?;
        let coming = || player.pending.and_then(|a| self.attacked_by(a));
        player.creature.target.or_else(coming)
    }

    /// Whether `ability` has its adrenaline, and its own wait ends within a global cooldown from now.
    fn ready_soon(&self, id: PlayerId, ability: u32) -> bool {
        let (Some(player), Some(def)) = (self.players.get(&id), self.abilities.get(&ability))
        else {
            return false;
        };
        let ready = player.cooldowns.get(&ability).copied().unwrap_or(0);
        let soon = self.tick + ticks(u32::from(GLOBAL_COOLDOWN_BEATS));
        let implant = def.kind != AbilityKind::Implant
            || (self.gives_ability(player, ability) && player.charge >= def.charge);
        implant && self.suits(id, def) && player.adrenaline >= def.kind.cost() && ready <= soon
    }

    /// Whether what `id` holds can do this: a blow opened by Ranged needs a gun, any other needs there not to be one.
    fn suits(&self, id: PlayerId, def: &AbilityDef) -> bool {
        def.hits.is_empty()
            || (self.opened_by(def) == Some(StatId::RANGED)) == (self.range_of(id.0) > 0)
    }

    /// The stat whose level opens this ability.
    fn opened_by(&self, def: &AbilityDef) -> Option<StatId> {
        self.stats.id(def.stat.as_deref()?)
    }

    /// Stage 1: what `id` wants used by itself from now on.
    pub(super) fn set_auto_abilities(&mut self, id: PlayerId, mut abilities: Vec<u32>) {
        abilities.truncate(MOST_AUTO);
        abilities.retain(|a| self.abilities.contains_key(a));
        if let Some(player) = self.players.get_mut(&id) {
            player.auto = abilities;
        }
    }

    /// The first ability on auto that can take the place of the next swing. Only ones that hit, and none that spends
    /// adrenaline while something armed is saving up for it.
    fn auto_ability(&self, id: PlayerId) -> Option<u32> {
        let player = self.players.get(&id)?;
        if player.auto.is_empty() || self.opponent(id).is_none() {
            return None;
        }
        let due = self.tick.max(player.creature.ready_at);
        player.auto.iter().copied().find(|a| {
            let Some(def) = self.abilities.get(a) else {
                return false;
            };
            let unmet = self
                .opened_by(def)
                .is_some_and(|s| self.level(id, s) < def.level);
            let saving = player.armed.is_some() && def.kind.cost() > 0;
            let ready = player.cooldowns.get(a).copied().unwrap_or(0) <= due;
            !def.hits.is_empty()
                && def.kind != AbilityKind::Implant
                && !unmet
                && !saving
                && ready
                && self.ready_soon(id, *a)
        })
    }

    /// Stage 1: take a press, or say why not. Pressing what is already waiting calls it off.
    pub(super) fn press_ability(&mut self, id: PlayerId, ability: u32) {
        let Some(def) = self.abilities.get(&ability) else {
            return;
        };
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let waiting = [player.queued, player.armed].contains(&Some(ability));
        let soon = self.ready_soon(id, ability);
        let fighting = self.opponent(id).is_some();
        let implant = def.kind == AbilityKind::Implant;
        let unmet = self
            .opened_by(def)
            .filter(|&skill| self.level(id, skill) < def.level);
        let why = if waiting {
            None
        } else if let Some(skill) = unmet {
            Some(format!("Needs {} {}.", self.stats.name(skill), def.level))
        } else if !self.suits(id, def) {
            let gun = self.opened_by(def) == Some(StatId::RANGED);
            Some(if gun { NEEDS_GUN } else { NOT_WITH_GUN }.to_string())
        } else if implant && !self.gives_ability(player, ability) {
            Some(NOT_FITTED.to_string())
        } else if implant && player.charge < def.charge {
            Some(format!("Needs {}% charge.", def.charge))
        } else if !def.hits.is_empty() && !fighting {
            Some(NO_TARGET.to_string())
        } else if soon || fighting {
            None
        } else if player.adrenaline < def.kind.cost() {
            Some(format!("Needs {}% adrenaline.", def.kind.cost()))
        } else {
            Some(NOT_READY.to_string())
        };
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if let Some(why) = why {
            self.pending_out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::AbilityRefused { ability, why },
            });
            return;
        }
        // Told again even if nothing changes: the client has shown the press.
        player.queued_sent = None;
        if waiting {
            player.queued = player.queued.filter(|&a| a != ability);
            player.armed = player.armed.filter(|&a| a != ability);
        } else if soon {
            player.queued = Some(ability);
        } else {
            player.armed = Some(ability);
        }
    }

    /// The waiting ability that is to be used next: the armed one once it can be, else the queued one. While there is
    /// one, ordinary swings are held back for it.
    pub(super) fn chosen_ability(&self, id: PlayerId) -> Option<u32> {
        let player = self.players.get(&id)?;
        let waiting = [player.armed, player.queued].into_iter().flatten();
        let pressed = waiting.into_iter().find(|&a| self.ready_soon(id, a));
        pressed.or_else(|| self.auto_ability(id))
    }

    /// The chosen ability, if it can be used on this tick.
    fn usable(&self, id: PlayerId) -> Option<(u32, AbilityDef)> {
        let player = self.players.get(&id)?;
        let ability = self.chosen_ability(id)?;
        let ready = player.cooldowns.get(&ability).copied().unwrap_or(0);
        let waiting = self.tick < player.creature.ready_at.max(ready);
        let def = self.abilities.get(&ability)?;
        (!waiting).then(|| (ability, def.clone()))
    }

    /// Use a waiting ability that needs no target. Whether that was this creature's swing; an implant's is not.
    pub(super) fn use_self_ability(&mut self, id: u32) -> bool {
        let Some((ability, def)) = self.usable(PlayerId(id)) else {
            return false;
        };
        if !def.hits.is_empty() {
            return false;
        }
        self.use_ability(PlayerId(id), ability, &def, None);
        def.kind != AbilityKind::Implant
    }

    /// Use the waiting ability on `target`, which is in reach, if it is ready.
    pub(super) fn use_queued_ability(&mut self, id: u32, target: u32) {
        // The script that rolls its blows must be free to; if it is not (or its time this tick is spent) the ability
        // waits, whole, for the next tick instead of being spent on nothing.
        match self.attack_state(id) {
            AttackState::Ready => {}
            AttackState::Deferred => return self.note_deferred(1),
            AttackState::Busy | AttackState::Unbound => return,
        }
        if let Some((ability, def)) = self.usable(PlayerId(id)) {
            self.use_ability(PlayerId(id), ability, &def, Some(target));
        }
    }

    /// With no fight on, nothing stays armed, and what was meant for a target is dropped.
    pub(super) fn drop_stale_abilities(&mut self, id: u32) {
        let id = PlayerId(id);
        let Some(player) = self.players.get(&id) else {
            return;
        };
        if (player.queued.is_none() && player.armed.is_none()) || self.opponent(id).is_some() {
            return;
        }
        let keep = |a: Option<u32>| a.filter(|&a| !self.is_targeted(a) && self.ready_soon(id, a));
        let (queued, armed) = (keep(player.queued), keep(player.armed));
        if let Some(player) = self.players.get_mut(&id) {
            player.queued = queued;
            player.armed = armed;
        }
    }

    fn is_targeted(&self, ability: u32) -> bool {
        let def = self.abilities.get(&ability);
        def.is_some_and(|d| !d.hits.is_empty())
    }

    pub(super) fn drop_targeted_ability(&mut self, id: PlayerId) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let keep = |a: Option<u32>| a.filter(|&a| !self.is_targeted(a));
        let (queued, armed) = (keep(player.queued), keep(player.armed));
        if let Some(player) = self.players.get_mut(&id) {
            player.queued = queued;
            player.armed = armed;
        }
    }

    fn use_ability(&mut self, id: PlayerId, ability: u32, def: &AbilityDef, target: Option<u32>) {
        let Some(speed) = self.stats_of(id.0).map(|s| s.speed) else {
            return;
        };
        let tick = self.tick;
        let implant = def.kind == AbilityKind::Implant;
        if implant {
            // It starts the global cooldown and leaves the swing timer alone.
            if let Some(player) = self.players.get_mut(&id) {
                player.creature.ready_at = tick + ticks(u32::from(GLOBAL_COOLDOWN_BEATS));
                player.charge = player.charge.saturating_sub(def.charge);
                player.waits_dirty = true;
            }
        } else {
            self.commit(id.0, speed);
        }
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let pressed = [player.armed, player.queued].contains(&Some(ability));
        if player.armed == Some(ability) {
            player.armed = None;
        } else if player.queued == Some(ability) {
            player.queued = None;
        }
        player.last_ability = tick;
        // Choosing the moment builds more than leaving it to run by itself.
        player.adrenaline = if pressed || def.kind != AbilityKind::Basic {
            def.kind.after(player.adrenaline)
        } else {
            (player.adrenaline + ADRENALINE_BASIC_AUTO).min(ADRENALINE_MAX)
        };
        if def.cooldown > 0 {
            player.cooldowns.insert(ability, tick + ticks(def.cooldown));
        }
        if def.guard.is_some() || def.heal > 0 || def.sure > 0 {
            self.raise_ability(id, ability);
        }
        let Some(target) = target else {
            return;
        };
        let others = if def.around {
            self.foes_beside(id, target)
        } else {
            Vec::new()
        };
        // One script owns every blow, the bleed and the stun.
        self.raise_attack(id.0, target, &ability.to_string());
        for other in others {
            // The one before may have felled us, or be waiting still.
            if self.attack_state(id.0) == AttackState::Ready {
                self.raise_attack(id.0, other, &ability.to_string());
            }
        }
    }

    /// Everything but `target` that `id` could attack from where they stand, guards apart, in entity-id order.
    fn foes_beside(&self, id: PlayerId, target: u32) -> Vec<u32> {
        let Some(player) = self.players.get(&id) else {
            return Vec::new();
        };
        let foes = self.npcs.iter().filter(|&(&npc, n)| {
            let fights = n.scene.life.fight.as_ref().is_some_and(|f| !f.guard);
            npc != target
                && fights
                && n.scene.options.iter().any(|o| o == "Attack")
                && player.stage.shows(n.scene.when)
                && !self.in_safe_zone(npc)
                && self.can_hit(id.0, player.pos, npc, &n.footprint())
        });
        foes.map(|(&npc, _)| npc).collect()
    }

    /// Let the script do what an ability does for whoever used it, to the end and at once.
    fn raise_ability(&mut self, id: PlayerId, ability: u32) {
        let (Some(actor), Some(scripts)) = (self.script_entity(id.0), self.scripts.as_ref()) else {
            return;
        };
        let option = ability.to_string();
        let event = EngineEvent::Ability {
            actor: &actor,
            option: &option,
        };
        let Some(script) = scripts.start_event(&event) else {
            return;
        };
        self.script_runs += 1;
        let key = script.key().to_string();
        let mut out = Vec::new();
        self.run_to_end(id.0, script, &key, &mut out);
        self.pending_out.append(&mut out);
    }

    /// `entity` turns aside `percent` of what hits it for `beats`.
    pub(super) fn guard(&mut self, entity: u32, percent: u32, beats: u32) {
        let until = self.tick + ticks(beats);
        if let Some(c) = self.creature_mut(entity) {
            c.guarded_until = until;
            c.guard_percent = percent;
            self.show_effect(entity, Effect::Guarding, beats);
        }
    }

    /// What a script asks to know of an ability, 0 for what is not there.
    pub(super) fn ability_stat(&self, id: u32, field: AbilityField) -> u32 {
        let Some(def) = self.abilities.get(&id) else {
            return 0;
        };
        match field {
            AbilityField::Accuracy => def.accuracy,
            AbilityField::Hits => sat_u32_from_u64(def.hits.len() as u64),
            AbilityField::Hit(n) => def
                .hits
                .get((n as usize).saturating_sub(1))
                .copied()
                .unwrap_or(0),
            AbilityField::BleedPercent => def.bleed.map_or(0, |b| b.percent),
            AbilityField::BleedBeats => def.bleed.map_or(0, |b| b.beats),
            AbilityField::Stun => def.stun,
            AbilityField::GuardPercent => def.guard.map_or(0, |g| g.percent),
            AbilityField::GuardBeats => def.guard.map_or(0, |g| g.beats),
            AbilityField::Heal => def.heal,
            AbilityField::Sure => def.sure,
        }
    }

    /// A bleed or a stun left on `target` by `by`.
    pub(super) fn afflict(&mut self, by: u32, target: u32, kind: Affliction) {
        let tick = self.tick;
        match kind {
            Affliction::Bleed { amount, beats } => {
                let every = u32::from(BLEED_EVERY_BEATS);
                let bleed = Bleed {
                    by,
                    left: amount,
                    parts: (beats / every).max(1),
                    next: tick + ticks(every),
                };
                if let Some(c) = self.creature_mut(target) {
                    c.bleed = Some(bleed);
                    self.show_effect(target, Effect::Bleeding, beats);
                }
            }
            Affliction::Stun { beats } => {
                // Struck in the middle of winding up.
                if self.creature(target).is_some_and(|c| c.mark.is_some()) {
                    self.call_off(target);
                    self.open(target, by);
                }
                if let Some(c) = self.creature_mut(target) {
                    c.stunned_until = tick + ticks(beats);
                    self.show_effect(target, Effect::Stunned, beats);
                }
            }
        }
    }

    fn show_effect(&mut self, entity: u32, effect: Effect, beats: u32) {
        let ticks = beats.saturating_mul(TICKS_PER_BEAT_U32);
        self.combat_events.push(Event::Effect {
            entity,
            effect,
            ticks,
        });
    }

    /// Every bleed that is due bites, in entity-id order.
    pub(super) fn stage_bleeds(&mut self, ids: &[u32]) {
        let tick = self.tick;
        for &id in ids {
            let Some(c) = self.creature_mut(id) else {
                continue;
            };
            let Some(mut bleed) = c.bleed.filter(|b| tick >= b.next) else {
                continue;
            };
            let part = bleed.left.div_ceil(bleed.parts);
            bleed.left -= part;
            bleed.parts -= 1;
            bleed.next = tick + ticks(u32::from(BLEED_EVERY_BEATS));
            // A small one runs out of damage before it runs out of time.
            c.bleed = (bleed.parts > 0 && bleed.left > 0).then_some(bleed);
            self.hurt(bleed.by, id, part, HitKind::OverTime);
        }
    }

    /// Stage 8: adrenaline, the waits and what is waiting, to whom they belong.
    pub(super) fn stage_ability_views(&mut self, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        for player in self.players.values_mut() {
            let conn = player.conn;
            let mut tell = |msg| out.push(Outbound { conn, msg });
            if player.adrenaline_sent != Some(player.adrenaline) {
                player.adrenaline_sent = Some(player.adrenaline);
                tell(ServerMessage::Adrenaline {
                    percent: player.adrenaline,
                });
            }
            if std::mem::take(&mut player.waits_dirty) {
                player.cooldowns.retain(|_, ready| *ready > tick);
                let left = |at: u64| sat_u32_from_u64(at.saturating_sub(tick));
                tell(ServerMessage::Cooldowns {
                    global: left(player.creature.ready_at),
                    abilities: player
                        .cooldowns
                        .iter()
                        .map(|(&a, &t)| (a, left(t)))
                        .collect(),
                });
            }
            let waiting = (player.queued, player.armed);
            if player.queued_sent != Some(waiting) {
                player.queued_sent = Some(waiting);
                tell(ServerMessage::AbilityQueued {
                    next: waiting.0,
                    armed: waiting.1,
                });
            }
        }
    }
}
