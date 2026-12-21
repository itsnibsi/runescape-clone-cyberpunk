//! The Line trams: a ride along the rail from one stop to another at three times running speed, free of run energy.
//! A departures board lists the stops; `Ride` calls a tram, which pulls in, takes the rider the whole way (slower for
//! its first and last tiles), waits with its doors open, and lets them out on the platform. The rider takes no
//! orders from the call until they are out.

use super::player::PlayerId;
use super::scene::LineStop;
use super::*;
use shared::constants::{RIDE_ALIGHT_TICKS, RIDE_BOARD_TICKS};
use shared::protocol::Stop;
use std::collections::{HashSet, VecDeque};

/// The furthest, in tiles each way, a ride is searched for.
const REACH: i32 = 1536;
/// How near a departures board a rider must stand to call a tram.
const BOARD_REACH: i32 = 4;

const UNDER_WAY: &str = "The tram is on its way. Nothing to do but hold on.";
const NO_BOARD: &str = "Use a departures board to call a tram.";
const NOT_FOUND: &str =
    "You have not been to that stop. Walk there first; the tram only goes where you have been.";
const LINE_CUT: &str = "The board blinks at you. The line does not go that way.";

impl World {
    pub fn is_riding(&self, id: PlayerId) -> bool {
        self.players.get(&id).is_some_and(|p| p.riding)
    }

    pub fn run_energy(&self, id: PlayerId) -> u16 {
        self.players.get(&id).map_or(0, |p| p.run_energy)
    }

    /// The tiles of track from one stop's rail tile to another's, or none if the line is cut between them.
    fn line_between(&self, from: &LineStop, to: &LineStop) -> Vec<TileCoord> {
        let start = TileCoord::new(from.rail.0, from.rail.1, from.rail.2);
        let path = self.ride_path(start, to.rail.0, to.rail.1);
        if path.last() == Some(&TileCoord::new(to.rail.0, to.rail.1, to.rail.2)) {
            path
        } else {
            Vec::new()
        }
    }

    /// The board at this tile, as a stop.
    fn stop_at(&self, key: ObjectKey) -> Option<LineStop> {
        let board = (key.1, key.2, key.3);
        self.stops
            .iter()
            .find(|s| s.object == key.0 && s.board == board)
            .copied()
    }

    /// The nearest board within reach of this tile.
    fn board_near(&self, at: TileCoord) -> Option<LineStop> {
        self.stops
            .iter()
            .filter(|s| s.board.2 == at.plane)
            .filter(|s| {
                (s.board.0 - at.x).abs() <= BOARD_REACH && (s.board.1 - at.y).abs() <= BOARD_REACH
            })
            .min_by_key(|s| (s.board.0 - at.x).pow(2) + (s.board.1 - at.y).pow(2))
            .copied()
    }

    /// The player has opened a departures board: tell them where the line goes from it.
    pub(super) fn open_departures(
        &mut self,
        id: PlayerId,
        key: ObjectKey,
        out: &mut Vec<Outbound>,
    ) {
        let (Some(here), Some(conn)) = (self.stop_at(key), self.players.get(&id).map(|p| p.conn))
        else {
            return;
        };
        let known = self.players.get(&id).map(|p| &p.known_stops);
        let stops = self
            .stops
            .iter()
            .filter(|s| s.object != here.object)
            .filter_map(|s| {
                let distance = self.line_between(&here, s).len();
                (distance > 0).then(|| Stop {
                    object: s.object,
                    name: self.stop_names[s.name].clone(),
                    distance: u16::try_from(distance).unwrap_or(u16::MAX),
                    x: s.board.0,
                    y: s.board.1,
                    known: known.is_some_and(|k| k.contains(&s.object)),
                })
            })
            .collect();
        out.push(Outbound {
            conn,
            msg: ServerMessage::Departures {
                name: self.stop_names[here.name].clone(),
                x: here.board.0,
                y: here.board.1,
                stops,
            },
        });
    }

    /// Call a tram from the board they stand by to the stop whose board has this content id. Whether it set off; if not
    /// they are told why.
    pub(super) fn ride(&mut self, id: PlayerId, stop: u32, out: &mut Vec<Outbound>) -> bool {
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let conn = player.conn;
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
        let Some(here) = self.board_near(player.pos) else {
            return refuse(NO_BOARD);
        };
        let Some(there) = self
            .stops
            .iter()
            .find(|s| s.object == stop && s.object != here.object)
        else {
            return refuse(LINE_CUT);
        };
        if !player.known_stops.contains(&there.object) {
            return refuse(NOT_FOUND);
        }
        let line = self.line_between(&here, there);
        if line.is_empty() {
            return refuse(LINE_CUT);
        }
        // Aboard from the board's own rail tile, and off onto the platform tile between the board and the rail.
        let aboard = TileCoord::new(here.rail.0, here.rail.1, here.rail.2);
        let mut path = vec![aboard];
        path.extend(line);
        let off = TileCoord::new(
            there.board.0 + (there.rail.0 - there.board.0).signum(),
            there.board.1 + (there.rail.1 - there.board.1).signum(),
            there.board.2,
        );
        let name = self.stop_names[there.name].clone();
        self.pathfinds_last_tick += 1;
        let total = u32::try_from(path.len()).unwrap_or(u32::MAX);
        let ahead = path.get(1).copied().unwrap_or(aboard);
        if let Some(player) = self.players.get_mut(&id) {
            player.riding = true;
            player.ride_to = Some(off);
            player.ride_taken = 0;
            player.ride_total = total;
            player.ride_exit = 0;
            player.ride_announce = Some((
                aboard,
                ahead,
                name,
                u16::try_from(total).unwrap_or(u16::MAX),
            ));
            player.path = path.into();
            // The tram pulls in before anything moves.
            player.busy = RIDE_BOARD_TICKS;
            player.pending = None;
            player.chasing = None;
            player.bank_open = false;
            player.shop = None;
            player.station = None;
        }
        self.end_work(id, "moved");
        self.end_talk(id, "moved");
        true
    }

    /// Stage: a player on foot beside a departures board has found that stop; it is theirs to ride to from then on.
    pub(super) fn stage_stations(&mut self, out: &mut Vec<Outbound>) {
        let mut found = Vec::new();
        for player in self.players.values() {
            if player.riding {
                continue;
            }
            if let Some(stop) = self
                .board_near(player.pos)
                .filter(|s| !player.known_stops.contains(&s.object))
            {
                found.push((player.id, stop));
            }
        }
        for (id, stop) in found {
            let text = format!("Line station found: {}.", self.stop_names[stop.name]);
            if let Some(player) = self.players.get_mut(&id) {
                player.known_stops.insert(stop.object);
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::GameMessage {
                        text,
                        speaker: None,
                    },
                });
            }
        }
    }

    /// Riders that have reached the end of the line wait with the doors open, then step out onto the platform.
    pub(super) fn end_rides(&mut self) {
        self.next_legs();
        for player in self.players.values_mut() {
            if !player.riding || !player.path.is_empty() || player.busy != 0 {
                continue;
            }
            if player.ride_exit == 0 {
                player.ride_exit = RIDE_ALIGHT_TICKS;
            }
            player.ride_exit -= 1;
            if player.ride_exit == 0 {
                player.riding = false;
                player.cart = false;
                if let Some(off) = player.ride_to.take() {
                    player.path.push_back(off);
                }
            }
        }
    }

    /// The rail tiles from `from` to the one nearest `(x, y)`, .
    pub(super) fn ride_path(&self, from: TileCoord, x: i32, y: i32) -> Vec<TileCoord> {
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
