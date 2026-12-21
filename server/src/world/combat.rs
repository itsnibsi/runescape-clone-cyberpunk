//! Fighting: who is hitting whom, the rolls, health, drops, and what death does. Players and NPCs are the same kind of
//! thing here, a [`Creature`] with a target, so any two can fight.
//!
//! Every roll comes from the world's seeded generator, in entity-id order. Content states swing speeds in beats.

use super::abilities::Bleed;
use super::cache::LEFT;
use super::interaction::{Action, Order, Target};
use super::interest::chebyshev;
use super::items::{PRIVATE_TICKS, PUBLIC_TICKS, tell};
use super::npc::Npc;
use super::player::{Player, PlayerId};
use super::runs::SwingState;
use super::scene::Fight;
use super::{Outbound, Rng, World, save_of};
use crate::persist::AuditEntry;
use crate::script::CombatStat;
use crate::script::EventKind;
use shared::combat::{
    ADRENALINE_AUTO, ADRENALINE_DRAIN, ADRENALINE_MAX, EAT_DELAY_BEATS, GLOBAL_COOLDOWN_BEATS,
    Levels, STYLES, UNARMED_SPEED_BEATS, combat_level, hit_chance_permille, max_health, max_hit,
    share, style_skills, xp_for_damage,
};
use shared::constants::{TICKS_PER_BEAT, step_ticks};
use shared::coords::TileCoord;
use shared::inventory::ItemStack;
use shared::numeric::{sat_u8, sat_u32, sat_u32_from_u64};
use shared::pathfinding::{find_path, find_path_avoiding};
use shared::protocol::{Effect, EntityMove, HitKind, ServerMessage};
use shared::reach::{Footprint, in_reach, line_of_fire};
use shared::stats::StatId;

/// What every fighter has: health, whom it is fighting, and when it may swing next.
#[derive(Clone, Debug, Default)]
pub struct Creature {
    pub health: u32,
    /// Entity id.
    pub target: Option<u32>,
    /// The first tick on which it may swing again. Changing target does not move it.
    pub next_swing: u64,
    /// The last tick on which it hit or was hit; health comes back only after a quiet while.
    pub last_fight: u64,
    /// The first tick on which an ability may be used: every swing starts the global cooldown.
    pub ready_at: u64,
    /// Until this tick it cannot swing.
    pub stunned_until: u64,
    /// Until this tick it takes `guard_percent` less damage.
    pub guarded_until: u64,
    pub guard_percent: u32,
    pub bleed: Option<Bleed>,
    /// Until this tick its next hit cannot miss.
    pub sure_until: u64,
    /// Damage taken from players and from guards since it was last whole, to say whose kill it is.
    pub from_players: u32,
    pub from_guards: u32,
    /// Entity id of the last player to hurt it.
    pub last_player: Option<u32>,
}

/// Something that happened in a fight, told to those who can see it once the tick is over.
#[derive(Clone, Copy, Debug)]
pub(super) enum Event {
    Hit {
        attacker: u32,
        target: u32,
        damage: u32,
        kind: HitKind,
    },
    Shot {
        attacker: u32,
        target: u32,
    },
    Health {
        entity: u32,
        current: u32,
        max: u32,
    },
    Effect {
        entity: u32,
        effect: Effect,
        ticks: u32,
    },
}

/// Where someone who fell at `from` wakes: the nearest clinic on their level, else the nearest on any, else `spawn`.
/// Ties go to the lower coordinates, so the same fall always has the same answer.
pub(super) fn wake_at(clinics: &[TileCoord], spawn: TileCoord, from: TileCoord) -> TileCoord {
    let key = |c: &TileCoord| {
        (
            c.plane != from.plane,
            chebyshev(*c, from),
            c.plane,
            c.x,
            c.y,
        )
    };
    clinics.iter().copied().min_by_key(key).unwrap_or(spawn)
}

/// A dead NPC, waiting to stand at home again.
#[derive(Clone, Debug)]
pub(super) struct Respawn {
    pub(super) at: u64,
    pub(super) id: u32,
    pub(super) npc: Npc,
}

/// What goes into a swing.
pub(super) struct Stats {
    attack: u8,
    pub(super) strength: u8,
    defence: u8,
    accuracy: u32,
    pub(super) damage: u32,
    armour: u32,
    pub(super) speed: u8,
    /// Percent added to the chance to hit.
    pub(super) boost: u32,
    /// How far it shoots; 0 fights hand to hand.
    pub(super) range: u8,
}

const NO_NAILS: &str = "You have no nails.";
const KNOCKED_OUT: &str = "You black out. You wake at the clinic.";
const NOT_FOOD: &str = "You can't eat that.";
pub(super) const NO_FIGHTING: &str = "You can't fight here.";
/// Quiet beats before health starts to come back.
const QUIET_BEATS: u64 = 6;
/// Percent of maximum health that comes back each beat, out in the world and in a safe zone.
const REGEN_PERCENT: u32 = 1;
const REGEN_PERCENT_SAFE: u32 = 10;

fn footprint_of(pos: TileCoord) -> Footprint {
    Footprint {
        x: pos.x,
        y: pos.y,
        width: 1,
        length: 1,
        plane: pos.plane,
    }
}

/// Scrip the clinic charges for each combat level of whoever it patches up.
const CLINIC_PER_LEVEL: u32 = 5;

/// The saved hit points among a character's pools: the pool of Constitution.
pub(super) fn hit_points(pools: &[(u8, u32)]) -> Option<u32> {
    let stat = sat_u8(StatId::CONSTITUTION.index());
    pools.iter().find(|p| p.0 == stat).map(|p| p.1)
}

impl World {
    /// Most health `player` can have.
    pub(super) fn max_health_of(player: &Player) -> u32 {
        max_health(Levels::from_xp(&player.skills).constitution)
    }

    pub(super) fn max_health_for(&self, id: u32) -> u32 {
        if let Some(player) = self.players.get(&PlayerId(id)) {
            Self::max_health_of(player)
        } else {
            let npc = self.npcs.get(&id);
            npc.and_then(|n| n.scene.life.fight.as_ref())
                .map_or(0, |f| f.health)
        }
    }

    pub(super) fn creature(&self, id: u32) -> Option<&Creature> {
        match self.players.get(&PlayerId(id)) {
            Some(p) => Some(&p.creature),
            None => self.npcs.get(&id).map(|n| &n.creature),
        }
    }

    pub(super) fn creature_mut(&mut self, id: u32) -> Option<&mut Creature> {
        if self.players.contains_key(&PlayerId(id)) {
            self.players.get_mut(&PlayerId(id)).map(|p| &mut p.creature)
        } else {
            self.npcs.get_mut(&id).map(|n| &mut n.creature)
        }
    }

    /// Where a creature stands, if it is in the world.
    fn creature_pos(&self, id: u32) -> Option<TileCoord> {
        match self.players.get(&PlayerId(id)) {
            Some(p) => Some(p.pos),
            None => self.npcs.get(&id).map(|n| n.pos),
        }
    }

    fn footprint_for(&self, id: u32) -> Option<Footprint> {
        match self.players.get(&PlayerId(id)) {
            Some(p) => Some(footprint_of(p.pos)),
            None => self.npcs.get(&id).map(Npc::footprint),
        }
    }

    pub(super) fn stats_of(&self, id: u32) -> Option<Stats> {
        if let Some(player) = self.players.get(&PlayerId(id)) {
            let levels = Levels::from_xp(&player.skills);
            let mut stats = Stats {
                attack: levels.attack,
                strength: levels.strength,
                defence: levels.defence,
                accuracy: 0,
                damage: 0,
                armour: 0,
                speed: UNARMED_SPEED_BEATS,
                boost: self.implant_boost(player),
                range: 0,
            };
            for slot in 0..self.layout.equipment.slot_count() {
                let worn = player.worn.get(slot);
                let gear = worn.and_then(|s| self.item_info.get(&s.item)?.gear);
                let Some(gear) = gear else { continue };
                stats.accuracy += gear.accuracy;
                stats.damage += gear.damage;
                stats.armour += gear.armour;
                if slot == self.layout.main_hand() && gear.speed > 0 {
                    stats.speed = gear.speed;
                    stats.range = gear.range;
                }
            }
            // With a gun, one skill decides both how often and how hard.
            if stats.range > 0 {
                stats.attack = levels.ranged;
                stats.strength = levels.ranged;
            }
            return Some(stats);
        }
        let fight = self.npcs.get(&id)?.scene.life.fight.as_ref()?;
        Some(Stats {
            attack: fight.attack,
            strength: fight.strength,
            defence: fight.defence,
            accuracy: fight.accuracy,
            damage: fight.damage,
            armour: fight.armour,
            speed: fight.speed,
            boost: 0,
            range: 0,
        })
    }

    /// One of the numbers a swing is made of; 0 if `id` is not a fighter.
    pub(super) fn combat_stat_of(&self, id: u32, stat: CombatStat) -> u32 {
        let Some(s) = self.stats_of(id) else {
            return 0;
        };
        match stat {
            CombatStat::Attack => u32::from(s.attack),
            CombatStat::Strength => u32::from(s.strength),
            CombatStat::Defence => u32::from(s.defence),
            CombatStat::Accuracy => s.accuracy,
            CombatStat::Damage => s.damage,
            CombatStat::Armour => s.armour,
            CombatStat::Speed => u32::from(s.speed),
            CombatStat::Boost => s.boost,
            CombatStat::Range => u32::from(s.range),
        }
    }

    /// Whether `id` had a hit that cannot miss waiting; asking uses it up.
    pub(super) fn take_sure(&mut self, id: u32) -> bool {
        let tick = self.tick;
        match self.creature_mut(id) {
            Some(c) if tick < c.sure_until => {
                c.sure_until = 0;
                true
            }
            _ => false,
        }
    }

    /// A gun's shot: for a player with one, take the ammunition and show it; false if there is none left. Anyone else
    /// has nothing to spend.
    pub(super) fn take_shot(&mut self, attacker: u32, target: u32) -> bool {
        if self.range_of(attacker) == 0 || !self.players.contains_key(&PlayerId(attacker)) {
            return true;
        }
        if !self.spend_ammo(PlayerId(attacker)) {
            return false;
        }
        self.combat_events.push(Event::Shot { attacker, target });
        true
    }

    /// How far `id` shoots; 0 if it fights hand to hand.
    pub(super) fn range_of(&self, id: u32) -> u8 {
        self.stats_of(id).map_or(0, |s| s.range)
    }

    /// Whether `id` is a player holding a gun with nothing to put in it.
    fn out_of_ammo(&self, id: u32) -> bool {
        let Some(player) = self.players.get(&PlayerId(id)) else {
            return false;
        };
        self.range_of(id) > 0 && player.worn.get(self.layout.ammo()).is_none()
    }

    /// Whether `id` can reach `target` from where it stands, with what it holds.
    fn can_hit(&self, id: u32, at: TileCoord, there: &Footprint) -> bool {
        match self.range_of(id) {
            0 => in_reach(&self.collision, at, there, false),
            range => line_of_fire(&self.collision, at, there, range),
        }
    }

    /// Drop the fight of a player with nothing to shoot, and say why.
    fn stop_for_ammo(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.creature.target = None;
            player.armed = None;
            player.queued = None;
            tell(player, NO_NAILS, &mut self.pending_out);
        }
    }

    /// One of what is in the ammo slot leaves with the shot. False if there was none.
    fn spend_ammo(&mut self, id: PlayerId) -> bool {
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        let slot = self.layout.ammo();
        let Some(held) = player.worn.get(slot) else {
            return false;
        };
        player.worn.remove(slot, 1);
        player.worn_dirty = true;
        let mut save = save_of(player);
        save.audit.push(AuditEntry {
            tick: self.tick,
            character_id: Some(player.character_id),
            item: held.item,
            count: -1,
            reason: "shot",
        });
        self.saves.push(save);
        true
    }

    pub(super) fn tell_health(&mut self, id: u32) {
        let (Some(creature), max) = (self.creature(id), self.max_health_for(id)) else {
            return;
        };
        let current = creature.health;
        self.combat_events.push(Event::Health {
            entity: id,
            current,
            max,
        });
    }

    /// A newly joined player's health, from what was saved.
    pub(super) fn start_health(&mut self, id: PlayerId, pools: &[(u8, u32)]) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let max = Self::max_health_of(player);
        player.creature.health = hit_points(pools).map_or(max, |h| h.clamp(1, max));
        self.tell_health(id.0);
    }

    /// `Attack` has been chosen on an NPC the player has reached.
    pub(super) fn start_fight(&mut self, id: PlayerId, npc: u32, out: &mut Vec<Outbound>) {
        let fights = self
            .npcs
            .get(&npc)
            .is_some_and(|n| n.scene.life.fight.is_some());
        if !fights {
            return;
        }
        let safe = self.in_safe_zone(id.0) || self.in_safe_zone(npc);
        let empty = self.out_of_ammo(id.0);
        if let Some(player) = self.players.get_mut(&id) {
            if safe {
                player.creature.target = None;
                return tell(player, NO_FIGHTING, out);
            }
            if empty {
                player.creature.target = None;
                return tell(player, NO_NAILS, out);
            }
            player.creature.target = Some(npc);
        }
    }

    /// An NPC that watches, and has nothing to fight, goes for the nearest it can see: a guard for creatures that start
    /// fights, anything else for players not too far above it. Only within its leash, and never on safe ground.
    pub(super) fn look_around(&mut self, id: u32) {
        let Some(npc) = self.npcs.get(&id) else {
            return;
        };
        let Some(fight) = npc.scene.life.fight.as_ref() else {
            return;
        };
        if fight.sight == 0 || npc.creature.target.is_some() {
            return;
        }
        let (home, here) = (npc.scene.pos, npc.pos);
        let leash = i64::from(fight.leash);
        if chebyshev(home, here) > leash || self.in_safe_zone(id) {
            return;
        }
        let candidates: Vec<(u32, TileCoord)> = if fight.guard {
            let hunts = |f: &Fight| f.sight > 0 && !f.guard;
            let creatures = self.npcs.iter();
            creatures
                .filter(|(_, n)| n.scene.life.fight.as_ref().is_some_and(hunts))
                .map(|(&other, n)| (other, n.pos))
                .collect()
        } else {
            let players = self.players.values();
            players
                .filter(|p| combat_level(Levels::from_xp(&p.skills)) <= fight.level * 2)
                .map(|p| (p.id.0, p.pos))
                .collect()
        };
        let sees = |there: TileCoord| {
            there.plane == here.plane
                && chebyshev(here, there) <= i64::from(fight.sight)
                && chebyshev(home, there) <= leash
                && !shared::zones::is_safe(&self.cfg.zones, there)
                && (there == here
                    || line_of_fire(&self.collision, here, &footprint_of(there), fight.sight))
        };
        let seen = candidates.into_iter().filter(|&(_, there)| sees(there));
        let nearest = seen.min_by_key(|&(other, there)| (chebyshev(here, there), other));
        if let Some((target, _)) = nearest
            && let Some(npc) = self.npcs.get_mut(&id)
        {
            npc.creature.target = Some(target);
            npc.path.clear();
            npc.linger = 0;
        }
    }

    pub(super) fn in_safe_zone(&self, id: u32) -> bool {
        self.creature_pos(id)
            .is_some_and(|at| shared::zones::is_safe(&self.cfg.zones, at))
    }

    /// Eat the food in an inventory slot.
    pub(super) fn eat(&mut self, id: PlayerId, slot: u8, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(stack) = player.inventory.get(usize::from(slot)) else {
            return;
        };
        let heal = self.item_info.get(&stack.item).map_or(0, |i| i.heal);
        if heal == 0 {
            return tell(player, NOT_FOOD, out);
        }
        // Eaten even when it does nothing: that is the player's own waste, but it still says so.
        player.inventory.remove(usize::from(slot), 1);
        let delay = u64::from(EAT_DELAY_BEATS) * TICKS_PER_BEAT;
        player.creature.next_swing = player.creature.next_swing.max(tick) + delay;
        player.creature.ready_at = player.creature.ready_at.max(tick) + delay;
        player.waits_dirty = true;
        let name = self
            .item_info
            .get(&stack.item)
            .map_or_else(|| "food".to_string(), |i| i.name.clone());
        self.hands_changed(id, stack.item, -1, "eat");
        if self.player_script(EventKind::Eat) {
            return self.raise_eat(id.0, &name, heal);
        }
        let max = self.max_health_for(id.0);
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let before = player.creature.health;
        player.creature.health = (before + heal).min(max);
        let healed = player.creature.health - before;
        let line = if healed > 0 {
            format!("You eat the {name}. It heals {healed}.")
        } else {
            format!("You eat the {name}.")
        };
        tell(player, line, out);
        if healed > 0 {
            self.tell_health(id.0);
        }
    }

    /// Stage 4: everyone with a target who is next to it and ready swings, in entity-id order.
    pub(super) fn stage_combat(&mut self) {
        let mut ids: Vec<u32> = self.players.keys().map(|p| p.0).collect();
        ids.extend(self.npcs.keys());
        ids.sort_unstable();
        self.stage_bleeds(&ids);
        for &id in &ids {
            self.drop_stale_abilities(id);
            if self.use_self_ability(id) {
                continue;
            }
            let Some(target) = self.creature(id).and_then(|c| c.target) else {
                continue;
            };
            // No fight survives a step into a safe zone, whoever walked.
            if self.in_safe_zone(id) || self.in_safe_zone(target) {
                if let Some(c) = self.creature_mut(id) {
                    c.target = None;
                }
                continue;
            }
            let (Some(at), Some(there)) = (self.creature_pos(id), self.footprint_for(target))
            else {
                if let Some(c) = self.creature_mut(id) {
                    c.target = None;
                }
                continue;
            };
            if self.out_of_ammo(id) {
                self.stop_for_ammo(PlayerId(id));
                continue;
            }
            if !self.can_hit(id, at, &there) {
                self.keep_up(id, target);
                continue;
            }
            if self
                .creature(id)
                .is_some_and(|c| self.tick < c.stunned_until)
            {
                continue;
            }
            // What is waiting takes the place of the next ordinary swing.
            if self.chosen_ability(PlayerId(id)).is_some() {
                self.use_queued_ability(id, target);
            } else if self.creature(id).is_some_and(|c| self.tick >= c.next_swing) {
                self.swing(id, target);
            }
        }
        self.regenerate();
    }

    /// Once a beat, a player who has been out of a fight for a while heals a little, a lot in a safe zone.
    fn regenerate(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_BEAT) {
            return;
        }
        let quiet_since = self.tick.saturating_sub(QUIET_BEATS * TICKS_PER_BEAT);
        let ids: Vec<PlayerId> = self.players.keys().copied().collect();
        for id in ids {
            let safe = self.in_safe_zone(id.0);
            let Some(player) = self.players.get_mut(&id) else {
                continue;
            };
            let max = Self::max_health_of(player);
            let c = &mut player.creature;
            if c.last_fight.max(player.last_ability) <= quiet_since {
                player.adrenaline = player.adrenaline.saturating_sub(ADRENALINE_DRAIN);
            }
            if c.health >= max || c.last_fight > quiet_since {
                continue;
            }
            let percent = if safe {
                REGEN_PERCENT_SAFE
            } else {
                REGEN_PERCENT
            };
            c.health = (c.health + (max * percent / 100).max(1)).min(max);
            self.tell_health(id.0);
        }
    }

    /// A player whose target has moved off goes after it again; an NPC does so in its own stage.
    fn keep_up(&mut self, id: u32, target: u32) {
        let Some(player) = self.players.get(&PlayerId(id)) else {
            return;
        };
        let option = self
            .npcs
            .get(&target)
            .and_then(|n| n.scene.options.iter().position(|o| o == "Attack"));
        let Some(option) = option else {
            if let Some(p) = self.players.get_mut(&PlayerId(id)) {
                p.creature.target = None;
            }
            return;
        };
        if player.pending.is_none() && player.path.is_empty() {
            let action = Action {
                target: Target::Npc(target),
                option: sat_u8(option),
                using: None,
            };
            let run = player.run;
            self.obey(PlayerId(id), Order::Act { action, run });
        }
    }

    /// An ordinary attack.
    fn swing(&mut self, attacker: u32, target: u32) {
        let Some(speed) = self.stats_of(attacker).map(|s| s.speed) else {
            return;
        };
        let scripted = match self.swing_state(attacker) {
            // The last one is still winding up, or this tick's time for scripts is spent: try again next tick.
            SwingState::Busy => return,
            SwingState::Deferred => return self.note_deferred(1),
            SwingState::Ready => true,
            SwingState::Unbound => false,
        };
        self.commit(attacker, speed);
        if let Some(player) = self.players.get_mut(&PlayerId(attacker)) {
            player.adrenaline = (player.adrenaline + ADRENALINE_AUTO).min(ADRENALINE_MAX);
        }
        if !scripted {
            self.strike(attacker, target, 100, 0);
            return;
        }
        // A handler decides the blow with `hp.strike`; the shot itself (and its ammunition) is still the engine's.
        if !self.take_shot(attacker, target) {
            return;
        }
        self.raise_swing(attacker, target, "");
    }

    /// `id` has just acted: the next swing and the next ability wait from now.
    pub(super) fn commit(&mut self, id: u32, speed: u8) {
        let tick = self.tick;
        if let Some(c) = self.creature_mut(id) {
            c.next_swing = tick + u64::from(speed) * TICKS_PER_BEAT;
            c.ready_at = tick + u64::from(GLOBAL_COOLDOWN_BEATS) * TICKS_PER_BEAT;
        }
        if let Some(player) = self.players.get_mut(&PlayerId(id)) {
            player.waits_dirty = true;
        }
    }

    /// One blow, at `power` percent of the largest ordinary hit and with `bonus` added to its accuracy. Whether it
    /// landed.
    pub(super) fn strike(&mut self, attacker: u32, target: u32, power: u32, bonus: u32) -> bool {
        let (Some(a), Some(d)) = (self.stats_of(attacker), self.stats_of(target)) else {
            return false;
        };
        let tick = self.tick;
        if a.range > 0 && self.players.contains_key(&PlayerId(attacker)) {
            if !self.spend_ammo(PlayerId(attacker)) {
                return false;
            }
            self.combat_events.push(Event::Shot { attacker, target });
        }
        if let Some(c) = self.creature_mut(attacker) {
            c.last_fight = tick;
        }
        let chance = hit_chance_permille(a.attack, a.accuracy + bonus, d.defence, d.armour);
        let chance = (chance * (100 + a.boost) / 100).min(1000);
        let sure = self.creature(attacker).is_some_and(|c| tick < c.sure_until);
        if sure && let Some(c) = self.creature_mut(attacker) {
            c.sure_until = 0;
        }
        // Rolled either way, so that what follows draws the same numbers.
        let landed = self.rng.between(1, 1000) <= u64::from(chance) || sure;
        let rolled = if landed {
            let most = max_hit(a.strength, a.damage) * power / 100;
            // A sure hit takes something off.
            let least = u64::from(sure && most > 0);
            sat_u32_from_u64(self.rng.between(least, u64::from(most)))
        } else {
            0
        };
        self.provoke(attacker, target);
        let kind = match (landed, sure) {
            (false, _) => HitKind::Miss,
            (true, true) => HitKind::Sure,
            (true, false) => HitKind::Hit,
        };
        self.hurt(attacker, target, rolled, kind);
        landed
    }

    /// Being hit is an answer: whoever was not fighting turns on the one who hit. Someone busy, or walking away, or
    /// with an empty gun, is not pulled into it.
    pub(super) fn provoke(&mut self, attacker: u32, target: u32) {
        let free = self
            .players
            .get(&PlayerId(target))
            .is_none_or(|p| p.work.is_none() && p.path.is_empty() && p.pending.is_none())
            && !self.out_of_ammo(target);
        if let Some(c) = self.creature_mut(target)
            && c.target.is_none()
            && free
        {
            c.target = Some(attacker);
        }
    }

    /// `raw` damage from `attacker` reaches `target`: what is taken off, the XP for it, and the end of whoever has
    /// nothing left.
    /// `kind` is how it was dealt; a guard that took something off makes an ordinary or sure blow `Guarded`.
    /// Returns the damage dealt.
    pub(super) fn hurt(&mut self, attacker: u32, target: u32, raw: u32, kind: HitKind) -> u32 {
        let tick = self.tick;
        let spared = self.players.get(&PlayerId(target)).is_some_and(|p| p.god);
        let Some(c) = self.creature_mut(target) else {
            return 0;
        };
        c.last_fight = tick;
        let guarded = tick < c.guarded_until;
        let after = if spared {
            0
        } else if guarded {
            (raw * (100 - c.guard_percent)).div_ceil(100)
        } else {
            raw
        };
        let kind = match kind {
            HitKind::Hit | HitKind::Sure if after < raw => HitKind::Guarded,
            other => other,
        };
        let raw = after;
        let left = c.health;
        let damage = raw.min(left);
        c.health -= damage;
        self.combat_events.push(Event::Hit {
            attacker,
            target,
            damage,
            kind,
        });
        if damage == 0 {
            return 0;
        }
        self.tell_health(target);
        self.credit(attacker, target, damage);
        let mut out = Vec::new();
        if self.players.contains_key(&PlayerId(attacker)) && self.player_script(EventKind::Deal) {
            self.raise_deal(attacker, target, damage);
        } else if self.players.contains_key(&PlayerId(attacker)) {
            let (style, constitution) = xp_for_damage(damage);
            let trained = self.combat_skills(PlayerId(attacker));
            let parts = sat_u32(trained.len()).max(1);
            let first = sat_u32_from_u64(self.tick % u64::from(parts));
            for (index, &skill) in (0..).zip(trained) {
                let part = share(style, parts, first, index);
                if part > 0 {
                    self.add_xp(PlayerId(attacker), skill, part, &mut out);
                }
            }
            self.add_xp(
                PlayerId(attacker),
                StatId::CONSTITUTION,
                constitution,
                &mut out,
            );
            self.pending_out.extend(out);
        }
        if left == damage {
            self.fell(attacker, target);
        } else {
            self.raise_hit(target, attacker, damage);
        }
        damage
    }

    /// Remember who hurt an NPC: a kill that was mostly a guard's work leaves nothing.
    fn credit(&mut self, attacker: u32, target: u32, damage: u32) {
        let player = self.players.contains_key(&PlayerId(attacker));
        let guard = self
            .npcs
            .get(&attacker)
            .and_then(|n| n.scene.life.fight.as_ref())
            .is_some_and(|f| f.guard);
        let Some(npc) = self.npcs.get_mut(&target) else {
            return;
        };
        if player {
            npc.creature.from_players += damage;
            npc.creature.last_player = Some(attacker);
        } else if guard {
            npc.creature.from_guards += damage;
        }
    }

    /// What this player's hits train.
    fn combat_skills(&self, id: PlayerId) -> &'static [StatId] {
        if self.range_of(id.0) > 0 {
            return &[StatId::RANGED];
        }
        style_skills(self.combat_style.map_or(0, |var| self.var(id, var, 0)))
    }

    /// Choose which skill hits train; a number that is no style is ignored.
    pub(super) fn set_combat_style(&mut self, id: PlayerId, style: u8) {
        if let Some(var) = self.combat_style
            && usize::from(style) < STYLES.len()
        {
            self.set_var(id, var, i32::from(style), 0);
        }
    }

    /// `victim` has no health left.
    pub(super) fn fell(&mut self, killer: u32, victim: u32) {
        for p in self.players.values_mut() {
            if p.creature.target == Some(victim) {
                p.creature.target = None;
            }
            // Nobody keeps walking to something that is gone.
            if p.pending.is_some_and(|a| a.target == Target::Npc(victim)) {
                p.pending = None;
                p.chasing = None;
                p.path.clear();
            }
        }
        for n in self.npcs.values_mut() {
            if n.creature.target == Some(victim) {
                n.creature.target = None;
            }
        }
        if self.players.contains_key(&PlayerId(victim)) {
            return self.knock_out(PlayerId(victim));
        }
        let Some(mut npc) = self.npcs.remove(&victim) else {
            return;
        };
        if let Some(fight) = npc.scene.life.fight.clone() {
            // The drop is the killer's, or the player's whom a guard helped out.
            let by = if self.players.contains_key(&PlayerId(killer)) {
                Some(killer)
            } else {
                npc.creature.last_player
            };
            let owner = by.and_then(|p| self.players.get(&PlayerId(p)).map(|p| p.character_id));
            if let Some(by) = by {
                self.tally(PlayerId(by), self.record.felled);
            }
            if npc.creature.from_guards <= npc.creature.from_players {
                for stack in self.roll_drops(&fight) {
                    self.lay_drop(npc.pos, stack, owner);
                }
            }
            let spawned = self.spawned.remove(&victim);
            let wait = u64::from(fight.respawn) * TICKS_PER_BEAT;
            npc.creature = Creature {
                health: fight.health,
                ..Creature::default()
            };
            npc.path.clear();
            npc.pos = npc.scene.pos;
            npc.busy = 0;
            // One made to order is gone for good.
            if !spawned {
                self.respawning.push(Respawn {
                    at: self.tick + wait,
                    id: victim,
                    npc,
                });
            }
        }
        if let Some(player) = self.players.get(&PlayerId(killer)) {
            self.saves.push(save_of(player));
        }
    }

    /// For the Simulation Lab's cross-check: what `kills` kills of the placed creature with content id `npc` leave,
    /// one list a kill, rolled by the world's own generator exactly as a real kill rolls them. `None` if no such
    /// creature that fights is placed.
    pub fn sample_drops(&mut self, npc: u32, kills: u32) -> Option<Vec<Vec<ItemStack>>> {
        let fight = self
            .npcs
            .values()
            .find(|n| n.scene.npc == npc)
            .and_then(|n| n.scene.life.fight.clone())?;
        Some((0..kills).map(|_| self.roll_drops(&fight)).collect())
    }

    fn roll_drops(&mut self, fight: &Fight) -> Vec<ItemStack> {
        Self::roll_drops_with(&mut self.rng, fight)
    }

    /// The always table, then one pick from the main table by weight.
    pub(super) fn roll_drops_with(rng: &mut Rng, fight: &Fight) -> Vec<ItemStack> {
        let mut stacks = Vec::new();
        for line in &fight.always {
            let count = rng.between(u64::from(line.count[0]), u64::from(line.count[1]));
            stacks.push(ItemStack {
                item: line.item,
                count: sat_u32_from_u64(count),
            });
        }
        let total: u64 =
            fight.main.iter().map(|l| u64::from(l.weight)).sum::<u64>() + u64::from(fight.nothing);
        if total > 0 {
            let mut pick = rng.between(1, total);
            for line in &fight.main {
                if pick <= u64::from(line.weight) {
                    let count = rng.between(u64::from(line.count[0]), u64::from(line.count[1]));
                    stacks.push(ItemStack {
                        item: line.item,
                        count: sat_u32_from_u64(count),
                    });
                    break;
                }
                pick -= u64::from(line.weight);
            }
        }
        stacks
    }

    /// A player has lost the fight: what they carried is left where they fell, and they wake at the clinic with full
    /// health.
    pub(super) fn knock_out(&mut self, id: PlayerId) {
        // Whoever was after them is done.
        for n in self.npcs.values_mut() {
            if n.creature.target == Some(id.0) {
                n.creature.target = None;
            }
        }
        let mut lines = self.leave_cache(id);
        let left_things = !lines.is_empty();
        let bill = self.clinic_bill(id);
        lines.extend(bill.clone());
        self.tally(id, self.record.knocked_out);
        let fell = self.players.get(&id).map_or(self.cfg.spawn, |p| p.pos);
        let clinic = wake_at(&self.cfg.clinics, self.cfg.spawn, fell);
        self.teleport(id, clinic);
        self.jumped.insert(id.0);
        if let Some(player) = self.players.get_mut(&id) {
            player.work = None;
            player.busy = 0;
            player.chasing = None;
            player.creature = Creature {
                health: Self::max_health_of(player),
                last_fight: player.creature.last_fight,
                next_swing: player.creature.next_swing,
                ready_at: player.creature.ready_at,
                ..Creature::default()
            };
            player.adrenaline = 0;
            player.queued = None;
            player.armed = None;
            self.pending_out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Teleported { at: clinic },
            });
            tell(player, KNOCKED_OUT, &mut self.pending_out);
            if left_things {
                tell(player, LEFT, &mut self.pending_out);
            }
            if let Some(bill) = &bill {
                player.bank_dirty = true;
                let text = format!("The clinic has billed you {} Scrip.", -bill.count);
                tell(player, text, &mut self.pending_out);
            }
            // After the move, so the save has them at the clinic and the cache where they fell.
            let mut save = save_of(player);
            save.audit = lines;
            self.saves.push(save);
        }
        self.tell_health(id.0);
    }

    /// What being patched up costs: so much a combat level, out of the bank, and never more than is in it.
    fn clinic_bill(&mut self, id: PlayerId) -> Option<AuditEntry> {
        let (tick, currency) = (self.tick, self.currency);
        let player = self.players.get_mut(&id)?;
        let due = CLINIC_PER_LEVEL * combat_level(Levels::from_xp(&player.skills));
        let slot = player
            .bank
            .items()
            .into_iter()
            .find(|s| s.item == currency)?
            .slot;
        let paid = player.bank.remove(usize::from(slot), due);
        player.bank.compact();
        (paid > 0).then_some(AuditEntry {
            tick,
            character_id: Some(player.character_id),
            item: currency,
            count: -i64::from(paid),
            reason: "clinic_bill",
        })
    }

    /// One NPC that has a target: give up if it has strayed from home, else close in. `None` if it is not fighting.
    pub(super) fn fight_ai(&mut self, id: u32, can_step: bool) -> Option<Option<EntityMove>> {
        let npc = self.npcs.get(&id)?;
        let target = npc.creature.target?;
        let leash = i64::from(npc.scene.life.fight.as_ref()?.leash);
        let (home, here) = (npc.scene.pos, npc.pos);
        let Some(there) = self.footprint_for(target) else {
            self.npcs.get_mut(&id)?.creature.target = None;
            return None;
        };
        if chebyshev(home, here) > leash || there.plane != here.plane {
            let npc = self.npcs.get_mut(&id)?;
            npc.creature.target = None;
            npc.path = find_path(&self.collision, here, home).steps.into();
            return Some(None);
        }
        if in_reach(&self.collision, here, &there, false) {
            self.npcs.get_mut(&id)?.path.clear();
            return Some(None);
        }
        if !can_step {
            return Some(None);
        }
        let goal = TileCoord::new(there.x, there.y, there.plane);
        // The others in the pack are walls, so each takes its own side or waits behind.
        let crowded = self.crowded_for(id, npc.scene.size);
        let reach = |t| in_reach(&self.collision, t, &there, false);
        let path = find_path_avoiding(&self.collision, here, goal, reach, crowded);
        let npc = self.npcs.get_mut(&id)?;
        let Some(&step) = path.steps.first() else {
            npc.busy = step_ticks(true);
            return Some(None);
        };
        npc.pos = step;
        npc.path.clear();
        npc.busy = step_ticks(true);
        Some(Some(EntityMove {
            id,
            steps: vec![step],
            run: true,
        }))
    }

    /// An NPC with nothing to fight heals, and walks home if it is out of its place.
    pub(super) fn rest_ai(&mut self, id: u32) {
        let heal_now = self.tick.is_multiple_of(TICKS_PER_BEAT);
        let Some(npc) = self.npcs.get_mut(&id) else {
            return;
        };
        let Some(fight) = npc.scene.life.fight.as_ref() else {
            return;
        };
        let max = fight.health;
        let radius = match npc.scene.life.movement {
            super::scene::Movement::Wander(r) => i64::from(r),
            _ => 0,
        };
        if npc.creature.target.is_none() && npc.path.is_empty() && npc.busy == 0 {
            let away = chebyshev(npc.scene.pos, npc.pos) > radius;
            if away {
                let steps = find_path(&self.collision, npc.pos, npc.scene.pos).steps;
                npc.path = steps.into();
            }
        }
        if heal_now && npc.creature.target.is_none() && npc.creature.health < max {
            npc.creature.health = (npc.creature.health + (max / 10).max(1)).min(max);
            if npc.creature.health == max {
                npc.creature.from_players = 0;
                npc.creature.from_guards = 0;
                npc.creature.last_player = None;
            }
            self.tell_health(id);
        }
    }

    /// Stage 6: the dead come back.
    pub(super) fn stage_respawns(&mut self) {
        let tick = self.tick;
        let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.respawning)
            .into_iter()
            .partition(|r| r.at <= tick);
        self.respawning = waiting;
        for r in due {
            // Nobody appears on top of somebody; it tries again next tick.
            if self.crowded_for(r.id, r.npc.scene.size)(r.npc.pos) {
                self.respawning.push(r);
            } else {
                self.npcs.insert(r.id, r.npc);
            }
        }
    }

    /// Tell everyone who can see them what happened this tick. Before visibility is updated, so a death is seen.
    pub(super) fn stage_combat_views(&mut self, out: &mut Vec<Outbound>) {
        out.append(&mut self.pending_out);
        let events = std::mem::take(&mut self.combat_events);
        for player in self.players.values() {
            let sees = |e: u32| e == player.id.0 || player.known.contains(&e);
            for event in &events {
                let msg = match *event {
                    Event::Hit {
                        attacker,
                        target,
                        damage,
                        kind,
                    } if sees(attacker) || sees(target) => ServerMessage::HitKinded {
                        attacker,
                        target,
                        damage,
                        kind,
                    },
                    Event::Shot { attacker, target } if sees(attacker) || sees(target) => {
                        ServerMessage::Shot { attacker, target }
                    }
                    Event::Health {
                        entity,
                        current,
                        max,
                    } if sees(entity) => ServerMessage::Health {
                        entity,
                        current,
                        max,
                    },
                    Event::Effect {
                        entity,
                        effect,
                        ticks,
                    } if sees(entity) => ServerMessage::Effect {
                        entity,
                        effect,
                        ticks,
                    },
                    _ => continue,
                };
                out.push(Outbound {
                    conn: player.conn,
                    msg,
                });
            }
        }
    }

    /// Items from a kill, lying where it fell, the killer's alone for a while.
    pub(super) fn lay_drop(&mut self, at: TileCoord, stack: ItemStack, owner: Option<i64>) {
        self.lay_owned(at, stack, owner, self.tick + PRIVATE_TICKS, PUBLIC_TICKS);
        self.audit.push(AuditEntry {
            tick: self.tick,
            character_id: owner,
            item: stack.item,
            count: i64::from(stack.count),
            reason: "npc_drop",
        });
    }

    /// What fighting adds to the world's digest.
    pub(super) fn combat_digest(&self) -> Vec<u64> {
        let mut words = Vec::new();
        let creatures = self.players.values().map(|p| &p.creature);
        for c in creatures.chain(self.npcs.values().map(|n| &n.creature)) {
            words.extend([
                u64::from(c.health),
                u64::from(c.target.unwrap_or(0)),
                c.next_swing,
                c.ready_at,
                c.stunned_until,
                c.guarded_until,
                c.sure_until,
                u64::from(c.from_players) << 32 | u64::from(c.from_guards),
                u64::from(c.last_player.unwrap_or(0)),
                c.bleed.map_or(0, |b| u64::from(b.left) << 32 | b.next),
            ]);
        }
        for r in &self.respawning {
            words.extend([r.at, u64::from(r.id)]);
        }
        words
    }
}
