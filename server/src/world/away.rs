//! Players whose line has dropped, on a server others can join: the character stays a while, and whoever signs in as
//! the same account goes on where it stands. The player keeps their entity id throughout, so what was after them still
//! is, and there is never a second copy: nothing is loaded, only the connection changes.

use super::steering::Steering;
use super::*;
use crate::persist::moderation::Rank;
use shared::names::canonical_key;

/// How long a character waits for its player after the line drops (30 s).
pub const LINGER_TICKS: u64 = 300;
/// The longest a fight can keep an absent player's character in the world (5 min): some never end.
pub const LINGER_MOST_TICKS: u64 = 3000;

/// Nobody is playing this character just now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Away {
    pub since: u64,
    /// They meant to go, and only a fight keeps them.
    pub on_purpose: bool,
}

impl World {
    /// The connection is gone. On a player's own server, or on purpose and at peace, they leave at once.
    pub(super) fn line_ended(
        &mut self,
        conn: ConnId,
        on_purpose: bool,
        out: &mut Vec<Outbound>,
    ) -> Option<PlayerId> {
        let id = *self.by_conn.get(&conn)?;
        let player = self.players.get(&id)?;
        let stays = self.cfg.linger && (!on_purpose || self.in_a_fight(player));
        if !stays {
            self.take_out(id, out);
            return Some(id);
        }
        self.let_go(id, out);
        if let Some(player) = self.players.get_mut(&id) {
            player.away = Some(Away {
                // Put off while already away: the longest wait is not started over.
                since: player.away.map_or(self.tick, |a| a.since),
                on_purpose,
            });
            // Kept in case the server never gets to a clean end.
            self.saves.push(save_of(player));
        }
        Some(id)
    }

    /// Out of the world, with a last save.
    pub(super) fn take_out(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.remove(&id) else {
            return;
        };
        self.by_conn.remove(&player.conn);
        self.saves.push(save_of(&player));
        self.social_left(id, &player.name, out);
        self.trade_gone(id, "The trade is off: they have left.", out);
        self.talks.remove(&id);
    }

    /// End whatever needs somebody at the keys. A fight goes on.
    fn let_go(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        self.trade_gone(id, "The trade is off: somebody's line has dropped.", out);
        self.end_talk(id, "closed");
        self.end_work(id, "moved");
        let attack = (self.players.get(&id))
            .and_then(|p| p.pending)
            .and_then(|a| self.attacked_by(a));
        if let Some(player) = self.players.get_mut(&id) {
            if attack.is_none() {
                player.pending = None;
                player.chasing = None;
                player.path.clear();
            }
            player.bank_open = false;
            player.shop = None;
            player.exchange_open = false;
            player.station = None;
            player.queued = None;
            player.armed = None;
        }
    }

    /// Absent players go when their time is up and nothing is after them.
    pub(super) fn stage_away(&mut self, out: &mut Vec<Outbound>) {
        let away: Vec<(PlayerId, Away)> = (self.players.values())
            .filter_map(|p| Some((p.id, p.away?)))
            .collect();
        if away.is_empty() {
            return;
        }
        let hunted = self.hunted();
        for (id, away) in away {
            let waited = self.tick.saturating_sub(away.since);
            let pressed = (self.players.get(&id)).is_some_and(|p| self.under_attack(p, &hunted));
            let due = away.on_purpose || waited >= LINGER_TICKS;
            if waited >= LINGER_MOST_TICKS || (due && !pressed) {
                self.take_out(id, out);
            }
        }
    }

    /// Give the character called `key` to `conn`, and tell it everything a client has to know. Nothing happens if there
    /// is no such character in the world: it has to be loaded then.
    pub(super) fn take_over(
        &mut self,
        conn: ConnId,
        key: &str,
        (rank, muted_until): (Rank, Option<u64>),
        out: &mut Vec<Outbound>,
    ) -> Option<PlayerId> {
        if self.by_conn.contains_key(&conn) {
            return None;
        }
        let id = self.social_find(key)?;
        self.let_go(id, out);
        let old = self.players.get(&id)?.conn;
        // The new client's windows are shut already.
        self.talks_closed.retain(|&closed| closed != id);
        let synced: BTreeSet<u32> = self.synced_vars().collect();
        let player = self.players.get_mut(&id)?;
        player.conn = conn;
        player.away = None;
        // As this sign-in found them: either may have changed.
        player.rank = rank;
        player.muted_until = muted_until;
        // Everything the last client was told is untold.
        player.known = interest::IdSet::default();
        player.ground_known.clear();
        player.inventory_dirty = true;
        player.worn_dirty = true;
        player.skills_dirty = true;
        player.implants_dirty = true;
        player.cache_dirty = true;
        player.waits_dirty = true;
        player.vars_dirty = synced;
        player.charge_sent = None;
        player.adrenaline_sent = None;
        player.queued_sent = None;
        player.ride_sent = false;
        player.exchange_told = false;
        player.bank_told_open = false;
        player.bank_dirty = false;
        player.shop_told = None;
        player.station_told = None;
        player.lost_told = Vec::new();
        player.auto = Vec::new();
        player.steering.new_client();
        self.by_conn.remove(&old);
        self.by_conn.insert(conn, id);
        self.taken_over.push((old, conn));
        self.greet(id, out);
        // Said again for them alone: everyone else has seen it.
        if let Some(player) = self.players.get(&id) {
            out.push(Outbound {
                conn,
                msg: ServerMessage::Health {
                    entity: id.0,
                    current: player.creature.health,
                    max: World::max_health_of(player),
                },
            });
        }
        self.orders_greet(id);
        Some(id)
    }

    /// Connections that lost their character to another since the last call: `(old, new)`.
    pub fn drain_taken_over(&mut self) -> Vec<(ConnId, ConnId)> {
        std::mem::take(&mut self.taken_over)
    }

    /// Whether the character called `name` is in the world with nobody at the keys.
    pub fn is_away(&self, name: &str) -> bool {
        self.social_find(&canonical_key(name))
            .and_then(|id| self.players.get(&id))
            .is_some_and(|p| p.away.is_some())
    }
}

impl Steering {
    /// A new client counts `Teleported` and `PutBack` from nothing and starts in the middle of its tile. What dodging
    /// and running have used up stays used.
    fn new_client(&mut self) {
        self.displaced();
        self.turn = 0;
        self.heard = None;
        self.strode = true;
    }
}
