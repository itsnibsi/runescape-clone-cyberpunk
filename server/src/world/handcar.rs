//! The handcar: a ride along rail tiles at running speed that costs no run energy. Boarding is a script's `board()`,
//! stepping off is the `GetOff` intent, and anything on the line that a var has not yet cleared stops it.

use super::interaction::Order;
use super::player::PlayerId;
use super::*;
use std::collections::{HashSet, VecDeque};

/// The furthest, in tiles each way, a ride is searched for.
const REACH: i32 = 640;

impl World {
    pub fn is_riding(&self, id: PlayerId) -> bool {
        self.players.get(&id).is_some_and(|p| p.riding)
    }

    pub fn run_energy(&self, id: PlayerId) -> u16 {
        self.players.get(&id).map_or(0, |p| p.run_energy)
    }

    /// Whether something on this tile stops a handcar for this player.
    fn stopped_at(&self, id: PlayerId, tile: (i32, i32, i16)) -> bool {
        let Some(player) = self.players.get(&id) else {
            return true;
        };
        self.stoppers.iter().any(|s| {
            let f = s.footprint;
            let inside = tile.2 == f.plane
                && (f.x..f.x + f.width).contains(&tile.0)
                && (f.y..f.y + f.length).contains(&tile.1);
            inside && player.vars.get(&s.var).copied().unwrap_or(0) == 0
        })
    }

    /// Climb on where they stand, which must be a rail tile. Whether they did.
    pub(super) fn board(&mut self, id: PlayerId) -> bool {
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let at = (player.pos.x, player.pos.y, player.pos.plane);
        if player.riding || !self.rails.contains(&at) {
            return false;
        }
        if let Some(player) = self.players.get_mut(&id) {
            player.riding = true;
            player.path.clear();
            player.pending = None;
            player.work = None;
            player.bank_open = false;
            player.shop = None;
            player.station = None;
        }
        true
    }

    /// A rider opens the cargo bed.
    pub(super) fn open_cargo_riding(&mut self, id: PlayerId) {
        if self.is_riding(id) {
            self.open_cargo(id);
        }
    }

    pub(super) fn get_off(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.riding = false;
            player.path.clear();
            // Off the handcar the bed is only reached at it.
            if player.bank_is_cargo {
                player.bank_open = false;
            }
        }
    }

    /// The rail tiles from `from` to the one nearest `(x, y)`, with nothing that stops the ride on the way.
    fn ride_path(&self, id: PlayerId, from: TileCoord, x: i32, y: i32) -> Vec<TileCoord> {
        let start = (from.x, from.y, from.plane);
        let mut parent: Vec<((i32, i32, i16), Option<usize>)> = vec![(start, None)];
        let mut seen: HashSet<(i32, i32, i16)> = HashSet::from([start]);
        let mut queue = VecDeque::from([0usize]);
        let nearness = |t: (i32, i32, i16)| {
            let (dx, dy) = (i64::from(t.0) - i64::from(x), i64::from(t.1) - i64::from(y));
            dx * dx + dy * dy
        };
        let mut best = (nearness(start), 0usize);
        while let Some(i) = queue.pop_front() {
            let (tile, _) = parent[i];
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (tile.0 + dx, tile.1 + dy, tile.2);
                if (next.0 - start.0).abs() > REACH
                    || (next.1 - start.1).abs() > REACH
                    || !self.rails.contains(&next)
                    || self.stopped_at(id, next)
                    || !seen.insert(next)
                {
                    continue;
                }
                parent.push((next, Some(i)));
                let n = parent.len() - 1;
                if nearness(next) < best.0 {
                    best = (nearness(next), n);
                }
                queue.push_back(n);
            }
        }
        let mut path = Vec::new();
        let mut at = Some(best.1);
        while let Some(i) = at {
            let (tile, up) = parent[i];
            if up.is_some() {
                path.push(TileCoord::new(tile.0, tile.1, tile.2));
            }
            at = up;
        }
        path.reverse();
        path
    }

    /// What a rider does with an order: a walk follows the rail, anything else waits until they get off.
    pub(super) fn ride_order(&mut self, id: PlayerId, order: Order, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        match order {
            Order::Walk { x, y, .. } => {
                let path = self.ride_path(id, player.pos, x, y);
                self.pathfinds_last_tick += 1;
                if let Some(player) = self.players.get_mut(&id) {
                    player.bank_open = false;
                    player.path = path.into();
                    player.pending = None;
                    player.chasing = None;
                }
            }
            Order::Act { .. } => out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: "Get off the handcar first.".into(),
                    speaker: None,
                },
            }),
        }
    }
}
