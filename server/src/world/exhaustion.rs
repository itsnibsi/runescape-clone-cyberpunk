//! Placed objects that have nothing left to give for a while. Scripts say when (`exhaust`) and ask (`exhausted`); the
//! world counts the ticks down and tells every client. It is the world's state, not a player's, and is not saved: after
//! a restart everything is full.

use super::scene::ObjectKey;
use super::{Outbound, PlayerId, Target, World};
use shared::coords::TileCoord;
use shared::protocol::ServerMessage;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Exhaustion {
    /// What is empty, and the tick it is full again on.
    until: BTreeMap<ObjectKey, u64>,
    /// What changed since clients were last told.
    changed: BTreeSet<ObjectKey>,
}

fn named(key: ObjectKey) -> (u32, TileCoord) {
    (key.0, TileCoord::new(key.1, key.2, key.3))
}

impl World {
    /// Empty it for `ticks`; whether it is a thing that can be. Those working at it find out at their next turn.
    pub(super) fn exhaust(&mut self, at: Target, ticks: u32) -> bool {
        let Target::Object(key) = at else {
            return false;
        };
        let until = self.tick + u64::from(ticks);
        if self.exhaustion.until.insert(key, until).is_none() {
            self.exhaustion.changed.insert(key);
        }
        true
    }

    pub(super) fn is_exhausted(&self, at: Target) -> bool {
        matches!(at, Target::Object(key) if self.exhaustion.until.contains_key(&key))
    }

    /// With the timers: whatever has waited long enough is full again.
    pub(super) fn stage_exhaustion(&mut self) {
        let tick = self.tick;
        let due: Vec<ObjectKey> = self
            .exhaustion
            .until
            .iter()
            .filter(|&(_, &until)| until <= tick)
            .map(|(&key, _)| key)
            .collect();
        for key in due {
            self.exhaustion.until.remove(&key);
            self.exhaustion.changed.insert(key);
        }
    }

    /// Tell everyone what emptied or filled this tick.
    pub(super) fn stage_exhaustion_views(&mut self, out: &mut Vec<Outbound>) {
        if self.exhaustion.changed.is_empty() {
            return;
        }
        let (added, removed): (Vec<ObjectKey>, Vec<ObjectKey>) =
            std::mem::take(&mut self.exhaustion.changed)
                .into_iter()
                .partition(|key| self.exhaustion.until.contains_key(key));
        let added: Vec<_> = added.into_iter().map(named).collect();
        let removed: Vec<_> = removed.into_iter().map(named).collect();
        for player in self.players.values() {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Exhausted {
                    added: added.clone(),
                    removed: removed.clone(),
                },
            });
        }
    }

    /// Tell someone who has just joined what is empty.
    pub(super) fn tell_exhausted(&self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        if self.exhaustion.until.is_empty() {
            return;
        }
        out.push(Outbound {
            conn: player.conn,
            msg: ServerMessage::Exhausted {
                added: self.exhaustion.until.keys().copied().map(named).collect(),
                removed: Vec::new(),
            },
        });
    }
}
