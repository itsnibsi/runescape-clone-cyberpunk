//! Fighting: who is hitting whom, the rolls, health, drops, and what death does. Players and NPCs are the same kind of
//! thing here, a [`Creature`] with a target, so any two can fight.
//!
//! Every roll comes from the world's seeded generator, in entity-id order. Content states swing speeds in beats.

use super::abilities::Bleed;
use super::interaction::{Action, Order, Target};
use super::interest::chebyshev;
use super::items::{PRIVATE_TICKS, PUBLIC_TICKS, tell};
use super::npc::Npc;
use super::player::{Player, PlayerId};
use super::runs::AttackState;
use super::scene::Fight;
use super::{Outbound, Rng, World, save_of};
use crate::persist::AuditEntry;
use crate::script::CombatStat;
use shared::combat::{
    ADRENALINE_ANSWER, ADRENALINE_AUTO, ADRENALINE_DRAIN, ADRENALINE_MAX, EAT_DELAY_BEATS,
    GLOBAL_COOLDOWN_BEATS, LATE_DODGE_TICKS, Levels, OPEN_BEATS, PARRY_TICKS, PARRY_WAIT_TICKS,
    UNARMED_SPEED_BEATS, max_health,
};
use shared::constants::{TICKS_PER_BEAT, TICKS_PER_BEAT_U32, step_ticks};
use shared::coords::TileCoord;
use shared::inventory::ItemStack;
use shared::numeric::{sat_u8, sat_u32_from_u64};
use shared::pathfinding::{find_path, find_path_avoiding, find_path_to};
use shared::protocol::{Effect, EntityMove, HitKind, Pace, ServerMessage};
use shared::reach::{Footprint, in_reach, line_of_fire};
use shared::stats::StatId;
use std::collections::BTreeMap;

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
    /// Damage taken from each player, by entity id, and from guards since it was last whole: whose kill it is.
    pub dealt: BTreeMap<u32, u32>,
    pub from_guards: u32,
    /// How many swings it has begun, for a script that does something every few.
    pub swings: u32,
    /// The blow it is winding up: it stands still for it.
    pub mark: Option<Mark>,
    /// The tick a wound-up blow came down on, and whether it can be parried.
    pub landing: Option<(u64, bool)>,
    /// Until this tick it reels: it does not act, and every blow on it lands (`combat.luau`).
    pub open_until: u64,
    /// Until this tick it turns blows aside.
    pub parry_until: u64,
    /// The first tick on which it may parry again.
    pub parry_ready: u64,
}

/// A blow being wound up.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: TileCoord,
    pub until: u64,
    /// How many tiles each way of `at` it takes in. Only a blow at one tile can be parried.
    pub reach: u32,
    /// Whom it is at.
    target: u32,
    /// They were under it and dodged at the last moment.
    slipped: bool,
}

impl Mark {
    fn covers(&self, at: TileCoord) -> bool {
        at.plane == self.at.plane && chebyshev(self.at, at) <= i64::from(self.reach)
    }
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
    WindUp {
        entity: u32,
        at: TileCoord,
        ticks: u32,
        reach: u8,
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

/// How many of its leashes from home a creature follows a player it is fighting.
const CHASE_LEASHES: i64 = 3;
/// How many combat styles there are; `combat.luau` says what each trains and adds.
const COMBAT_STYLES: usize = 4;
/// The default of `var.auto_retaliate`.
const RETALIATE_AT_FIRST: i32 = 1;
const NO_NAILS: &str = "You have no nails.";
const NOT_FOOD: &str = "You can't eat that.";
pub(super) const NO_FIGHTING: &str = "You can't fight here.";
/// Quiet beats before health starts to come back.
const QUIET_BEATS: u64 = 6;
/// Percent of maximum health that comes back each time, out in the world and in a safe zone: every [`REGEN_EVERY_BEATS`], or every beat in a safe zone.
const REGEN_PERCENT: u32 = 1;
const REGEN_EVERY_BEATS: u64 = 10;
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

    /// `id` winds up at the tile `target` is on: those who see it are told, and it stands still meanwhile.
    /// With `reach` it takes in that many tiles each way.
    pub(super) fn mark(&mut self, id: u32, target: u32, beats: u32, reach: u32) {
        let ticks = beats.saturating_mul(TICKS_PER_BEAT_U32);
        let until = self.tick + u64::from(ticks);
        let Some(at) = self.creature_pos(target) else {
            return;
        };
        if let Some(c) = self.creature_mut(id) {
            c.mark = Some(Mark {
                at,
                until,
                reach,
                target,
                slipped: false,
            });
            self.combat_events.push(Event::WindUp {
                entity: id,
                at,
                ticks,
                reach: u8::try_from(reach).unwrap_or(u8::MAX),
            });
        }
    }

    /// The wind-up is over: whether `target` is still where it lands. Whoever slipped out at the last moment has opened
    /// it.
    pub(super) fn on_mark(&mut self, id: u32, target: u32) -> bool {
        let tick = self.tick;
        let there = self.creature_pos(target);
        let Some(c) = self.creature_mut(id) else {
            return false;
        };
        let Some(mark) = c.mark.take() else {
            return false;
        };
        if there.is_some_and(|at| mark.covers(at)) {
            c.landing = Some((tick, mark.reach == 0));
            return true;
        }
        if mark.reach > 0 {
            // It comes down all the same, on whoever else is there.
            c.landing = Some((tick, false));
        }
        if mark.slipped && mark.target == target {
            self.open(id, target);
        }
        false
    }

    /// The players under the blow `id` is winding up, by id.
    pub(super) fn marked(&self, id: u32) -> Vec<u32> {
        let Some(mark) = self.creature(id).and_then(|c| c.mark) else {
            return Vec::new();
        };
        let under = self.players.values().filter(|p| mark.covers(p.pos));
        under.map(|p| p.id.0).collect()
    }

    /// Once a beat, a creature that mends itself does so in the middle of a fight too.
    fn stage_mending(&mut self) {
        if !self.tick.is_multiple_of(TICKS_PER_BEAT) {
            return;
        }
        let mut mended = Vec::new();
        for (&id, npc) in &mut self.npcs {
            let Some(fight) = npc.scene.life.fight.as_ref().filter(|f| f.mends > 0) else {
                continue;
            };
            let c = &mut npc.creature;
            if c.target.is_some() && c.health < fight.health {
                c.health = c.health.saturating_add(fight.mends).min(fight.health);
                mended.push(id);
            }
        }
        for id in mended {
            self.tell_health(id);
        }
    }

    /// `id` has been answered well by `by`: it reels, and they are the better for it.
    pub(super) fn open(&mut self, id: u32, by: u32) {
        let ticks = OPEN_BEATS * TICKS_PER_BEAT_U32;
        let tick = self.tick;
        let until = tick + u64::from(ticks);
        let Some(c) = self.creature_mut(id) else {
            return;
        };
        c.open_until = until;
        self.combat_events.push(Event::Effect {
            entity: id,
            effect: Effect::Open,
            ticks,
        });
        if let Some(player) = self.players.get_mut(&PlayerId(by)) {
            player.adrenaline = (player.adrenaline + ADRENALINE_ANSWER).min(ADRENALINE_MAX);
            player.last_ability = tick;
        }
    }

    /// Stage 1: a player spends a dodge. Out from under a blow about to land, it is a late one.
    pub(super) fn dodge(&mut self, id: PlayerId) {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if !player.steering.dodge() {
            return;
        }
        let at = player.pos;
        for npc in self.npcs.values_mut() {
            if let Some(mark) = npc.creature.mark.as_mut()
                && mark.target == id.0
                && mark.until.saturating_sub(tick) <= LATE_DODGE_TICKS
                && mark.covers(at)
            {
                mark.slipped = true;
            }
        }
    }

    /// Stage 1: a player gets ready to turn a blow, unless it is too soon after the last time. Either way they are told
    /// how long until they can again.
    pub(super) fn parry(&mut self, id: PlayerId) {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let c = &mut player.creature;
        if player.riding || tick < c.stunned_until {
            return;
        }
        if tick >= c.parry_ready {
            c.parry_until = tick + PARRY_TICKS;
            c.parry_ready = tick + PARRY_WAIT_TICKS;
            self.combat_events.push(Event::Effect {
                entity: id.0,
                effect: Effect::Parrying,
                ticks: sat_u32_from_u64(PARRY_TICKS),
            });
        }
        self.tell_parry(id);
    }

    fn tell_parry(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get(&id) {
            let left = player.creature.parry_ready.saturating_sub(self.tick);
            self.pending_out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::ParryWait {
                    ticks: sat_u32_from_u64(left),
                },
            });
        }
    }

    /// Whether `target` turns a blow `attacker` is landing now. An aimed blow that was wound up opens the attacker and
    /// gives the parry back; a wide one cannot be turned.
    fn parried(&mut self, attacker: u32, target: u32) -> bool {
        let tick = self.tick;
        let ready = self.creature(target).is_some_and(|c| tick < c.parry_until);
        if !ready {
            return false;
        }
        let wound_up = self
            .creature(attacker)
            .and_then(|c| c.landing)
            .filter(|&(at, _)| at == tick);
        match wound_up {
            Some((_, false)) => false,
            Some((_, true)) => {
                if let Some(c) = self.creature_mut(target) {
                    c.parry_ready = tick;
                }
                self.tell_parry(PlayerId(target));
                self.open(attacker, target);
                true
            }
            None => true,
        }
    }

    /// The blow being wound up will not come.
    pub(super) fn call_off(&mut self, id: u32) {
        if let Some(mark) = self.creature_mut(id).and_then(|c| c.mark.take()) {
            self.combat_events.push(Event::WindUp {
                entity: id,
                at: mark.at,
                ticks: 0,
                reach: 0,
            });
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
            // What the style adds. With a gun, one skill decides both how often and how hard.
            let adds = |what| self.style_bonus(PlayerId(id), stats.range, what);
            let [attack, strength, defence, faster, further] = [0, 1, 2, 3, 4].map(adds);
            if stats.range > 0 {
                stats.attack = levels.ranged.saturating_add(attack);
                stats.strength = stats.attack;
                stats.range = stats.range.saturating_add(further);
            } else {
                stats.attack = stats.attack.saturating_add(attack);
                stats.strength = stats.strength.saturating_add(strength);
            }
            stats.defence = stats.defence.saturating_add(defence);
            stats.speed = stats.speed.saturating_sub(faster).max(1);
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

    /// What the chosen style adds to `what`, as the `style_bonus` formula numbers it, with a weapon that shoots `range` tiles.
    fn style_bonus(&self, id: PlayerId, range: u8, what: i64) -> u8 {
        let style = self.combat_style.map_or(0, |var| self.var(id, var, 0));
        self.formula("style_bonus", &[style.into(), range.into(), what])
            .map_or(0, |n| u8::try_from(n).unwrap_or(0))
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
            CombatStat::Open => {
                u32::from(self.creature(id).is_some_and(|c| self.tick < c.open_until))
            }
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

    /// A gun's shot: for a player with one, take the ammunition and show it; false if there is none left, or nothing
    /// there any more to shoot at. Anyone else has nothing to spend.
    pub(super) fn take_shot(&mut self, attacker: u32, target: u32) -> bool {
        // A shot before this one in the same ability may have finished it.
        if self.creature(target).is_none() {
            return false;
        }
        if self.range_of(attacker) == 0 || !self.players.contains_key(&PlayerId(attacker)) {
            return true;
        }
        if !self.spend_ammo(PlayerId(attacker)) {
            return false;
        }
        self.combat_events.push(Event::Shot { attacker, target });
        true
    }

    /// A script's answer to a formula the engine needs now, `None` if none is bound or it fails (logged, quietly: the
    /// load already said which formulas nobody bound).
    pub(super) fn formula(&self, name: &str, args: &[i64]) -> Option<i64> {
        let scripts = self.scripts.as_ref()?;
        scripts
            .formula(name, args)
            .inspect_err(|why| tracing::debug!(formula = name, "{why}"))
            .ok()
    }

    /// How dangerous a character with these skills is, by the `combat_level` formula; 0 if no script answers.
    pub(super) fn combat_level_of(&self, skills: &[u32]) -> u32 {
        let l = Levels::from_xp(skills);
        let args = [l.attack, l.strength, l.defence, l.constitution, l.ranged].map(i64::from);
        let level = self.formula("combat_level", &args);
        level.map_or(0, |n| u32::try_from(n).unwrap_or(0))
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

    /// Whether `id` at `at` can lay hands on `target`. Corners count as soon as either of them steers: they sway over the
    /// edges of tiles, and a creature would step round them at each.
    fn within_arms(&self, id: u32, at: TileCoord, target: u32, there: &Footprint) -> bool {
        let map = self.map_between(id, target);
        let steers = |who: u32| (self.players.get(&PlayerId(who))).is_some_and(|p| p.steering.free);
        in_reach(map, at, there, false)
            || ((steers(id) || steers(target)) && Self::close_by(map, at, there))
    }

    /// Whether `id` can reach `target` from where it stands, with what it holds.
    pub(super) fn can_hit(&self, id: u32, at: TileCoord, target: u32, there: &Footprint) -> bool {
        match self.range_of(id) {
            0 => self.within_arms(id, at, target, there),
            range => line_of_fire(self.map_between(id, target), at, there, range),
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
        let beside = self.beside(npc.scene.when);
        let together = |when: Option<usize>| {
            let both = beside.as_ref().zip(when).and_then(|(b, w)| b.get(w));
            both.is_none_or(|both| *both)
        };
        // Asked first, and of everyone: a player's level is worked out by a script, which is not for the whole world.
        let sight = i64::from(fight.sight);
        let near = |at: TileCoord| at.plane == here.plane && chebyshev(here, at) <= sight;
        let candidates: Vec<(u32, TileCoord)> = if fight.guard {
            let hunts = |f: &Fight| f.sight > 0 && !f.guard;
            let creatures = self.npcs.iter();
            creatures
                .filter(|(_, n)| near(n.pos))
                .filter(|(_, n)| n.scene.life.fight.as_ref().is_some_and(hunts))
                .filter(|(_, n)| together(n.scene.when))
                .map(|(&other, n)| (other, n.pos))
                .collect()
        } else {
            let players = self.players.values();
            players
                .filter(|p| near(p.pos))
                .filter(|p| p.stage.shows(npc.scene.when))
                .filter(|p| self.combat_level_of(&p.skills) <= fight.level * 2)
                .map(|p| (p.id.0, p.pos))
                .collect()
        };
        let sees = |other: u32, there: TileCoord| {
            chebyshev(home, there) <= leash
                && !shared::zones::is_safe(&self.cfg.zones, there)
                && (there == here
                    || line_of_fire(
                        self.map_between(id, other),
                        here,
                        &footprint_of(there),
                        fight.sight,
                    ))
        };
        let seen = candidates
            .into_iter()
            .filter(|&(other, there)| sees(other, there));
        let nearest = seen.min_by_key(|&(other, there)| (chebyshev(here, there), other));
        if let Some((target, _)) = nearest {
            self.go_for(id, target);
        }
    }

    /// An NPC drops what it was doing and goes after `target`.
    fn go_for(&mut self, id: u32, target: u32) {
        if let Some(npc) = self.npcs.get_mut(&id) {
            npc.creature.target = Some(target);
            npc.path.clear();
            npc.linger = 0;
        }
    }

    /// `maker` is heard `tiles` off: every creature that starts fights and has nothing to fight comes for them, walls and
    /// levels or not, if it can walk to them within its leash. Never from or onto safe ground. Returns how many come.
    pub(super) fn noise(&mut self, maker: u32, tiles: u32) -> u32 {
        let Some(at) = self.players.get(&PlayerId(maker)).map(|p| p.pos) else {
            return 0;
        };
        if self.in_safe_zone(maker) {
            return 0;
        }
        let there = footprint_of(at);
        let hears = |&(&id, npc): &(&u32, &Npc)| {
            let Some(fight) = npc.scene.life.fight.as_ref() else {
                return false;
            };
            let leash = i64::from(fight.leash);
            let shown = self.players.get(&PlayerId(maker));
            fight.sight > 0
                && !fight.guard
                && npc.creature.target.is_none()
                && npc.pos.plane == at.plane
                && chebyshev(npc.pos, at) <= i64::from(tiles)
                && chebyshev(npc.scene.pos, npc.pos) <= leash
                && chebyshev(npc.scene.pos, at) <= leash
                && shown.is_some_and(|p| p.stage.shows(npc.scene.when))
                && !self.in_safe_zone(id)
                && {
                    let between = self.map_between(id, maker);
                    let reach = |t| in_reach(between, t, &there, false);
                    let way = find_path_to(self.map_for(id), npc.pos, at, reach);
                    reach(way.steps.last().copied().unwrap_or(npc.pos))
                }
        };
        let coming: Vec<u32> = self.npcs.iter().filter(hears).map(|(&id, _)| id).collect();
        for &id in &coming {
            self.go_for(id, maker);
        }
        u32::try_from(coming.len()).unwrap_or(u32::MAX)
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
        // How much it heals, and what it says, is a script's to say.
        self.raise_eat(id.0, &name, heal);
    }

    /// Stage 4: everyone with a target who is next to it and ready swings, in entity-id order.
    pub(super) fn stage_combat(&mut self) {
        let mut ids: Vec<u32> = self.players.keys().map(|p| p.0).collect();
        ids.extend(self.npcs.keys());
        ids.sort_unstable();
        self.stage_bleeds(&ids);
        self.stage_mending();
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
            if !self.can_hit(id, at, target, &there) {
                self.keep_up(id, target);
                continue;
            }
            if self
                .creature(id)
                .is_some_and(|c| self.tick < c.stunned_until.max(c.open_until))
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
        let slow = (self.tick).is_multiple_of(REGEN_EVERY_BEATS * TICKS_PER_BEAT);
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
            } else if slow {
                REGEN_PERCENT
            } else {
                continue;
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
        // Someone who steers is not dragged after their target. It is dropped once out of sight.
        if player.steering.free {
            if !player.known.contains(&target)
                && let Some(p) = self.players.get_mut(&PlayerId(id))
            {
                p.creature.target = None;
            }
            return;
        }
        if player.pending.is_none() && player.path.is_empty() {
            let action = Action {
                target: Target::Npc(target),
                option: sat_u8(option),
                using: None,
            };
            let run = player.run;
            let mut told = Vec::new();
            self.obey(PlayerId(id), Order::Act { action, run }, &mut told);
            self.pending_out.append(&mut told);
        }
    }

    /// An ordinary attack: the engine keeps the timer, the reach and the ammunition, and an `attack` handler decides the
    /// blow (`hp.strike`).
    fn swing(&mut self, attacker: u32, target: u32) {
        let Some(speed) = self.stats_of(attacker).map(|s| s.speed) else {
            return;
        };
        match self.attack_state(attacker) {
            AttackState::Ready => {}
            // The last one is still winding up, or this tick's time for scripts is spent: try again next tick.
            AttackState::Busy => return,
            AttackState::Deferred => return self.note_deferred(1),
            // No rule says how this one fights, so it does not.
            AttackState::Unbound => return,
        }
        self.commit(attacker, speed);
        if let Some(player) = self.players.get_mut(&PlayerId(attacker)) {
            player.adrenaline = (player.adrenaline + ADRENALINE_AUTO).min(ADRENALINE_MAX);
        }
        if !self.take_shot(attacker, target) {
            return;
        }
        self.raise_attack(attacker, target, "");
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

    /// Being hit is an answer: whoever was not fighting turns on the one who hit, leaving any work they were at. Someone who
    /// does not retaliate, is on their way somewhere, or has an empty gun, is not pulled into it.
    pub(super) fn provoke(&mut self, attacker: u32, target: u32) {
        if self.creature(target).is_none_or(|c| c.target.is_some()) || self.out_of_ammo(target) {
            return;
        }
        let id = PlayerId(target);
        if let Some(player) = self.players.get(&id) {
            if !player.path.is_empty() || player.pending.is_some() || !self.retaliates(id) {
                return;
            }
            self.end_work(id, "started");
        }
        if let Some(c) = self.creature_mut(target) {
            c.target = Some(attacker);
        }
    }

    fn retaliates(&self, id: PlayerId) -> bool {
        (self.auto_retaliate).is_none_or(|var| self.var(id, var, RETALIATE_AT_FIRST) != 0)
    }

    pub(super) fn set_auto_retaliate(&mut self, id: PlayerId, on: bool) {
        if let Some(var) = self.auto_retaliate {
            self.set_var(id, var, i32::from(on), RETALIATE_AT_FIRST);
        }
    }

    /// `raw` damage from `attacker` reaches `target`: what is taken off, the XP for it, and the end of whoever has
    /// nothing left.
    /// `kind` is how it was dealt; a guard that took something off makes an ordinary or sure blow `Guarded`.
    /// Returns the damage dealt.
    pub(super) fn hurt(&mut self, attacker: u32, target: u32, raw: u32, kind: HitKind) -> u32 {
        let tick = self.tick;
        let spared = self.players.get(&PlayerId(target)).is_some_and(|p| p.god);
        let (raw, kind) =
            if matches!(kind, HitKind::Hit | HitKind::Sure) && self.parried(attacker, target) {
                (0, HitKind::Parried)
            } else {
                (raw, kind)
            };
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
        // What a player's blows teach is a script's to say.
        if self.players.contains_key(&PlayerId(attacker)) {
            self.raise_deal(attacker, target, damage);
        }
        if left == damage {
            self.fell(attacker, target);
        } else {
            self.raise_hit(target, attacker, damage);
        }
        damage
    }

    /// Choose a combat style; a number that is no style is ignored.
    pub(super) fn set_combat_style(&mut self, id: PlayerId, style: u8) {
        if let Some(var) = self.combat_style
            && usize::from(style) < COMBAT_STYLES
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
        let fell_at = npc.pos;
        let mut credited = None;
        if let Some(fight) = npc.scene.life.fight.clone() {
            let whose = self.credited(&npc.creature, &fight, npc.pos);
            for &by in &whose {
                self.tally(PlayerId(by), self.record.felled);
            }
            if npc.creature.from_guards <= npc.creature.dealt_by_players() {
                self.share_out(&fight, &whose, npc.pos);
                credited = Some((whose, npc.scene.clone()));
            }
            // Nor does anything come back in a copy, while it stands.
            let spawned = self.spawned.remove(&victim) || fell_at.copy() != 0;
            let wait = u64::from(fight.respawn) * TICKS_PER_BEAT;
            npc.creature = Creature {
                health: fight.health,
                ..Creature::default()
            };
            npc.path.clear();
            npc.pos = npc.scene.pos;
            npc.busy = 0;
            // One made to order is gone for good.
            if spawned {
                self.timers.retain(|(id, _), _| *id != victim);
            } else {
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
        if let Some((whose, scene)) = credited {
            for by in whose {
                self.raise_fell(by, victim, &scene, fell_at);
            }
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

    pub(super) fn roll_drops(&mut self, fight: &Fight) -> Vec<ItemStack> {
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
        // Where they fell, before they are moved: what is lost, what it costs and what they are told is the script's.
        let (lines, mut told) = self.raise_death(id);
        self.tally(id, self.record.knocked_out);
        let fell = self.players.get(&id).map_or(self.cfg.spawn, |p| p.pos);
        let clinic = wake_at(&self.clinics_for(id), self.cfg.spawn, self.outside(fell));
        self.teleport(id, clinic);
        self.jumped.insert(id.0);
        self.end_work(id, "moved");
        if let Some(player) = self.players.get_mut(&id) {
            player.busy = 0;
            player.steering.displaced();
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
            self.pending_out.append(&mut told);
            // After the move, so the save has them at the clinic and the cache where they fell.
            let mut save = save_of(player);
            save.audit = lines;
            self.saves.push(save);
        }
        self.tell_health(id.0);
    }

    /// The clinics that are there for this player.
    fn clinics_for(&self, id: PlayerId) -> Vec<TileCoord> {
        let stage = self.players.get(&id).map(|p| &p.stage);
        let away: Vec<TileCoord> = self
            .npcs
            .values()
            .filter(|n| n.scene.when.is_some() && !stage.is_some_and(|s| s.shows(n.scene.when)))
            .map(|n| n.scene.pos)
            .collect();
        let clinics = self.cfg.clinics.iter().copied();
        clinics.filter(|at| !away.contains(at)).collect()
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
        // Someone who runs is chased further than a creature looks for trouble.
        let leash = if self.players.contains_key(&PlayerId(target)) {
            leash * CHASE_LEASHES
        } else {
            leash
        };
        if chebyshev(home, here) > leash || there.plane != here.plane {
            let way = find_path(self.map_for(id), here, home).steps;
            let npc = self.npcs.get_mut(&id)?;
            npc.creature.target = None;
            npc.path = way.into();
            return Some(None);
        }
        let rooted = npc.creature.mark.is_some_and(|m| self.tick < m.until)
            || self.tick < npc.creature.open_until;
        if rooted || self.within_arms(id, here, target, &there) {
            self.npcs.get_mut(&id)?.path.clear();
            return Some(None);
        }
        if !can_step {
            return Some(None);
        }
        let goal = TileCoord::new(there.x, there.y, there.plane);
        // The others in the pack are walls, so each takes its own side or waits behind.
        let crowded = self.crowded_for(id, npc.scene.size);
        let between = self.map_between(id, target);
        let reach = |t| in_reach(between, t, &there, false);
        let path = find_path_avoiding(self.map_for(id), here, goal, reach, crowded);
        let npc = self.npcs.get_mut(&id)?;
        let Some(&step) = path.steps.first() else {
            npc.busy = step_ticks(false);
            return Some(None);
        };
        // At a walk, so that whoever runs gets away.
        npc.pos = step;
        npc.path.clear();
        npc.busy = step_ticks(false);
        Some(Some(EntityMove {
            id,
            steps: vec![step],
            pace: Pace::Walk,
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
                let beside = npc.scene.when.and_then(|w| self.stages.beside.get(w));
                let map = beside.map_or(&self.collision, |map| &**map);
                let steps = find_path(map, npc.pos, npc.scene.pos).steps;
                npc.path = steps.into();
            }
        }
        if heal_now && npc.creature.target.is_none() && npc.creature.health < max {
            npc.creature.health = (npc.creature.health + (max / 10).max(1)).min(max);
            if npc.creature.health == max {
                npc.creature.dealt.clear();
                npc.creature.from_guards = 0;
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
            if self.crowded_at(r.id, r.npc.scene.size, r.npc.pos) {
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
                    Event::WindUp {
                        entity,
                        at,
                        ticks,
                        reach,
                    } if sees(entity) => {
                        if reach == 0 {
                            ServerMessage::WindUp { entity, at, ticks }
                        } else {
                            ServerMessage::WindUpWide {
                                entity,
                                at,
                                ticks,
                                reach,
                            }
                        }
                    }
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
                u64::from(c.dealt_by_players()) << 32 | u64::from(c.from_guards),
                // Whose blows they were.
                c.dealt.iter().fold(0, |all, (&id, &dealt)| {
                    (all ^ (u64::from(id) << 32 | u64::from(dealt))).wrapping_mul(0x0100_0000_01b3)
                }),
                c.bleed.map_or(0, |b| u64::from(b.left) << 32 | b.next),
            ]);
            // Nothing for who has never fought, so that recordings of peaceful work keep their digests.
            if c.swings > 0 {
                words.push(u64::from(c.swings) << 32 | c.mark.map_or(0, |m| m.until));
            }
            if c.open_until > 0 || c.parry_ready > 0 {
                words.extend([c.open_until, c.parry_until, c.parry_ready]);
            }
        }
        for r in &self.respawning {
            words.extend([r.at, u64::from(r.id)]);
        }
        words
    }
}
