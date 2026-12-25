//! Part of `World`: save. Split from `mod.rs` with no change in behaviour.

use super::*;
use shared::numeric::sat_u8;
use shared::stats::StatId;

impl World {
    /// Stage 7 (persistence flush scheduling): queue the periodic save of each player whose turn it is. A player's
    /// turn comes once per `autosave_ticks`, offset by its connection id so saves spread over the interval.
    pub(super) fn stage_autosave(&mut self) {
        let every = self.cfg.autosave_ticks;
        if every == 0 {
            return;
        }
        for player in self.players.values() {
            if (self.tick + player.conn.0).is_multiple_of(every) {
                self.saves.push(save_of(player));
            }
        }
    }

    /// Saves queued since the last call (leaves and autosaves), oldest first. The tick runner hands them to the
    /// persistence actor; the world itself never does IO.
    pub fn drain_saves(&mut self) -> Vec<SaveRequest> {
        std::mem::take(&mut self.saves)
    }

    /// A save for every player in the world, for a clean shutdown, and the offers of whoever has a buying limit
    /// running: only a save keeps how much of its window is left.
    pub fn saves_for_all(&self) -> Vec<SaveRequest> {
        let players = self.players.values().map(save_of);
        players.chain(self.saves_of_limits()).collect()
    }

    /// Log lines that no save carries, since the last call.
    pub fn drain_audit(&mut self) -> Vec<AuditEntry> {
        std::mem::take(&mut self.audit)
    }

    /// Border crossings waiting to be handed to another region.
    pub fn drain_handovers(&mut self) -> Vec<HandoverRequest> {
        std::mem::take(&mut self.handovers)
    }
}

pub(super) fn vars_of(player: &Player) -> Vec<(u32, i32)> {
    player
        .vars
        .iter()
        .map(|(&var, &value)| (var, value))
        .collect()
}

pub(super) fn skills_of(player: &Player) -> Vec<(u8, u32)> {
    (0..).zip(player.skills.iter().copied()).collect()
}

pub(super) fn save_of(player: &Player) -> SaveRequest {
    SaveRequest {
        character_id: player.character_id,
        snapshot: Some(snapshot_of(player)),
        ..SaveRequest::default()
    }
}

/// The character as it is now.
pub(super) fn snapshot_of(player: &Player) -> CharacterSnapshot {
    CharacterSnapshot {
        // Saved on the way, they wake at the station they were going to.
        position: player.ride_to.unwrap_or(player.pos),
        layout: player.layout.clone(),
        inventory: player.inventory.items(),
        worn: player.worn.items(),
        bank: player.bank.items(),
        vars: vars_of(player),
        skills: skills_of(player),
        pools: (player.creature.health < World::max_health_of(player))
            .then(|| (sat_u8(StatId::CONSTITUTION.index()), player.creature.health))
            .into_iter()
            .collect(),
        cache: player.cache.clone(),
        // Always empty now: fitted implants of old saves became worn gear when their owner last joined.
        implants: Vec::new(),
        known_stops: Some(player.known_stops.iter().copied().collect()),
        lost: player.lost.clone(),
        ignored: player.ignored.iter().cloned().collect(),
    }
}

/// Full profile for a region handover (position is the live position).
pub(super) fn profile_of(player: &Player) -> PlayerProfile {
    PlayerProfile {
        character_id: player.character_id,
        name: player.name.clone(),
        position: player.pos,
        layout: player.layout.clone(),
        inventory: player.inventory.items(),
        worn: player.worn.items(),
        bank: player.bank.items(),
        implants: Vec::new(),
        known_stops: Some(player.known_stops.iter().copied().collect()),
        lost: player.lost.clone(),
        ignored: player.ignored.iter().cloned().collect(),
        vars: vars_of(player),
        skills: skills_of(player),
        pools: (player.creature.health < World::max_health_of(player))
            .then(|| (sat_u8(StatId::CONSTITUTION.index()), player.creature.health))
            .into_iter()
            .collect(),
        cache: player.cache.clone(),
        arrive: false,
        rank: player.rank,
        muted_until: player.muted_until,
    }
}
