//! Whose kill it was, and who gets what it leaves (`docs/design/combat.md`, "Credit and loot"). A creature remembers what
//! each player did to it since it was last whole. When it falls, the group that did the most has it: a party, or somebody
//! alone. Who of that group counts is the `kill_credit` formula's to say.

use super::World;
use super::combat::Creature;
use super::interest::chebyshev;
use super::player::PlayerId;
use super::scene::Fight;
use shared::coords::TileCoord;
use std::collections::BTreeMap;

/// How far somebody on another floor is, for the formula.
const ANOTHER_FLOOR: i64 = 9999;

impl Creature {
    /// What all players together took off it since it was last whole.
    pub(super) fn dealt_by_players(&self) -> u32 {
        self.dealt.values().fold(0, |sum, d| sum.saturating_add(*d))
    }
}

impl World {
    /// Remember who hurt an NPC: a kill that was mostly a guard's work leaves nothing.
    pub(super) fn credit(&mut self, attacker: u32, target: u32, damage: u32) {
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
            let dealt = npc.creature.dealt.entry(attacker).or_default();
            *dealt = dealt.saturating_add(damage);
        } else if guard {
            npc.creature.from_guards = npc.creature.from_guards.saturating_add(damage);
        }
    }

    /// Whose kill `creature` was, in order of id: those who count in the group that hurt it most. Whoever has left the
    /// world is not among them. Somebody always is, if anybody of that group is still here.
    pub(super) fn credited(&self, creature: &Creature, fight: &Fight, at: TileCoord) -> Vec<u32> {
        let mut groups: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
        for (&id, &dealt) in &creature.dealt {
            if self.players.contains_key(&PlayerId(id)) {
                // A party goes by its lowest member, who is nobody else's group.
                let party = self.party_with(PlayerId(id));
                let group = party.iter().map(|m| m.0).min().unwrap_or(id);
                groups.entry(group).or_default().push((id, dealt));
            }
        }
        let sum = |group: &[(u32, u32)]| group.iter().map(|g| u64::from(g.1)).sum::<u64>();
        // Of two that did the same, the one that has been here longer.
        let Some(most) = groups
            .into_values()
            .rev()
            .max_by_key(|group| sum(group.as_slice()))
        else {
            return Vec::new();
        };
        let counts = |&&(id, dealt): &&(u32, u32)| {
            let tiles = self
                .players
                .get(&PlayerId(id))
                .filter(|p| p.pos.plane == at.plane)
                .map_or(ANOTHER_FLOOR, |p| chebyshev(p.pos, at));
            let args = [i64::from(dealt), i64::from(fight.health), tiles];
            self.formula("kill_credit", &args).is_none_or(|n| n > 0)
        };
        let counted: Vec<u32> = most.iter().filter(counts).map(|g| g.0).collect();
        if !counted.is_empty() {
            return counted;
        }
        // Everybody ran while it bled out: it is still somebody's.
        let best = most.iter().rev().max_by_key(|g| g.1);
        best.map(|g| g.0).into_iter().collect()
    }

    /// Lay what a creature leaves for those credited with it: a roll for each of them, or one that goes to them in turn.
    pub(super) fn share_out(&mut self, fight: &Fight, credited: &[u32], at: TileCoord) {
        let takers = if fight.each {
            credited.to_vec()
        } else {
            self.whose_turn(credited).into_iter().collect()
        };
        for id in takers {
            let owner = self.players.get(&PlayerId(id)).map(|p| p.character_id);
            for stack in self.roll_drops(fight) {
                self.lay_drop(at, stack, owner);
            }
        }
    }
}
