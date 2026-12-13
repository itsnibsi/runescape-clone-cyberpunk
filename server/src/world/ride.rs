//! The Line drones: a ride along the rail from one station to another at three times running speed, free of run
//! energy. The ride is the `ride()` of a station's script; while it lasts the rider takes no orders.

use super::player::PlayerId;
use super::*;
use std::collections::{HashSet, VecDeque};

/// The furthest, in tiles each way, a ride is searched for.
const REACH: i32 = 640;

const UNDER_WAY: &str = "The drone is under way. Nothing to do but hold on.";
const ALREADY_HERE: &str = "You are already at that station.";
const LINE_CUT: &str = "The drone sits there and thinks about it. The line does not go that way.";

impl World {
    pub fn is_riding(&self, id: PlayerId) -> bool {
        self.players.get(&id).is_some_and(|p| p.riding)
    }

    pub fn run_energy(&self, id: PlayerId) -> u16 {
        self.players.get(&id).map_or(0, |p| p.run_energy)
    }

    /// Set off for the station that is the placed object with this content id, from where they stand, which must be
    /// a rail tile. Whether they did; if not they are told why.
    pub(super) fn ride(&mut self, id: PlayerId, station: u32, out: &mut Vec<Outbound>) -> bool {
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let conn = player.conn;
        let from = player.pos;
        let mut refuse = |text: &str| {
            out.push(Outbound {
                conn,
                msg: ServerMessage::GameMessage {
                    text: text.into(),
                    speaker: None,
                },
            });
            false
        };
        if player.riding {
            return refuse(UNDER_WAY);
        }
        let Some(&(_, x, y, level)) = self.objects.keys().find(|k| k.0 == station) else {
            return refuse(LINE_CUT);
        };
        let to = TileCoord::new(x, y, level);
        if from == to {
            return refuse(ALREADY_HERE);
        }
        let path = if self.rails.contains(&(from.x, from.y, from.plane)) {
            self.ride_path(from, x, y)
        } else {
            Vec::new()
        };
        if path.last() != Some(&to) {
            return refuse(LINE_CUT);
        }
        self.pathfinds_last_tick += 1;
        if let Some(player) = self.players.get_mut(&id) {
            player.riding = true;
            player.ride_to = Some(to);
            player.path = path.into();
            player.pending = None;
            player.work = None;
            player.chasing = None;
            player.bank_open = false;
            player.shop = None;
            player.station = None;
        }
        true
    }

    /// Riders that have reached the end of the line step off.
    pub(super) fn end_rides(&mut self) {
        for player in self.players.values_mut() {
            if player.riding && player.path.is_empty() && player.busy == 0 {
                player.riding = false;
                player.ride_to = None;
            }
        }
    }

    /// The rail tiles from `from` to the one nearest `(x, y)`, .
    fn ride_path(&self, from: TileCoord, x: i32, y: i32) -> Vec<TileCoord> {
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

    /// A rider takes no orders until the end of the line.
    pub(super) fn ride_order(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        out.push(Outbound {
            conn: player.conn,
            msg: ServerMessage::GameMessage {
                text: UNDER_WAY.into(),
                speaker: None,
            },
        });
    }
}
