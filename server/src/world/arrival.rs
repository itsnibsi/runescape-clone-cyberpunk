//! A new character's way into the world: aboard a cart from the west end of the track to the Line stop nearest the
//! spawn. It is a ride like a tram's (no orders taken, saved as already there), only slower and announced as a cart.
//! It can open with shots: stretches of the line elsewhere, ridden first as legs of the same ride, with a cut between.

use super::player::{Player, PlayerId};
use super::*;
use shared::constants::{CART_BRAKE_TILES, CART_WAIT_TICKS};

/// How far west of the stop the ride in begins, at most. The Line runs on to the Western Range, which would be a
/// very long ride.
const REACH: i32 = 60;
/// Less track than this is not worth a ride in.
const SHORTEST: usize = 8;

pub(super) struct Arrival {
    /// The shots it opens with, each from its first tile to its last.
    shots: Vec<Vec<TileCoord>>,
    /// From the end of the track to the stop's own rail tile.
    path: Vec<TileCoord>,
    off: TileCoord,
    name: String,
}

impl World {
    /// The ride in, if the line has a stop and enough track west of it.
    pub(super) fn arrival(&self) -> Option<Arrival> {
        let spawn = self.cfg.spawn;
        let stop = self
            .stops
            .iter()
            .filter(|s| s.board.2 == spawn.plane)
            .min_by_key(|s| (s.board.0 - spawn.x).pow(2) + (s.board.1 - spawn.y).pow(2))?;
        let rail = TileCoord::new(stop.rail.0, stop.rail.1, stop.rail.2);
        let mut path = self.ride_path(rail, rail.x - REACH, rail.y);
        if path.len() < SHORTEST {
            return None;
        }
        path.reverse();
        path.push(rail);
        Some(Arrival {
            shots: self.shots(),
            path,
            off: TileCoord::new(
                stop.board.0 + (stop.rail.0 - stop.board.0).signum(),
                stop.board.1 + (stop.rail.1 - stop.board.1).signum(),
                stop.board.2,
            ),
            name: self.stop_names[stop.name].clone(),
        })
    }

    /// The shots whose track is really there.
    fn shots(&self) -> Vec<Vec<TileCoord>> {
        self.arrival_shots
            .iter()
            .filter(|(from, _)| self.rails.contains(&(from.x, from.y, from.plane)))
            .filter_map(|&(from, to)| {
                let rest = self.ride_path(from, to.x, to.y);
                (rest.len() >= SHORTEST && rest.last() == Some(&to))
                    .then(|| std::iter::once(from).chain(rest).collect())
            })
            .collect()
    }

    /// Put a player who already stands at the start of `arrival` aboard the cart.
    pub(super) fn board_cart(&mut self, id: PlayerId, arrival: Arrival) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        player.ride_legs = arrival.shots.into_iter().chain([arrival.path]).collect();
        let Some(first) = player.ride_legs.pop_front() else {
            return;
        };
        player.riding = true;
        player.cart = true;
        player.ride_to = Some(arrival.off);
        player.ride_exit = 0;
        let shot = u8::from(!player.ride_legs.is_empty());
        start_leg(player, first, shot, arrival.name);
        player.pending = None;
        player.chasing = None;
        player.bank_open = false;
        player.shop = None;
        player.exchange_open = false;
        player.station = None;
        self.end_work(id, "moved");
    }

    /// Cut to the next leg of the ride in for everyone whose cart has reached the end of one.
    pub(super) fn next_legs(&mut self) {
        let due: Vec<PlayerId> = self
            .players
            .values()
            .filter(|p| p.cart && p.path.is_empty() && p.busy == 0 && !p.ride_legs.is_empty())
            .map(|p| p.id)
            .collect();
        for id in due {
            self.cut(id);
        }
    }

    /// Skip what is left of the shots. The ride into town is not skipped.
    pub(super) fn skip_arrival(&mut self, id: PlayerId) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(last) = player.ride_legs.pop_back() else {
            return;
        };
        player.ride_legs.clear();
        player.ride_legs.push_back(last);
        self.cut(id);
    }

    fn cut(&mut self, id: PlayerId) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(leg) = player.ride_legs.pop_front() else {
            return;
        };
        let Some(&at) = leg.first() else {
            return;
        };
        let shot = if player.ride_legs.is_empty() {
            0
        } else {
            player.ride_shot + 1
        };
        let name = self
            .stops
            .iter()
            .find(|s| Some(&TileCoord::new(s.rail.0, s.rail.1, s.rail.2)) == leg.last())
            .map(|s| self.stop_names[s.name].clone())
            .unwrap_or_default();
        start_leg(player, leg, shot, name);
        player.pos = at;
        // Announced again, as a ride that has just begun.
        player.ride_sent = false;
        player.steering.displaced();
        self.jumped.insert(id.0);
        self.pending_out.push(Outbound {
            conn: player.conn,
            msg: ServerMessage::Teleported { at },
        });
    }

    /// `::arrive`: ride in again as a new character does.
    pub(super) fn arrive_command(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(arrival) = self.arrival() else {
            if let Some(player) = self.players.get(&id) {
                items::tell(player, "There is no track to ride in on.", out);
            }
            return;
        };
        let Some(at) = arrival.start() else {
            return;
        };
        if self.move_player(id, at, out) {
            self.board_cart(id, arrival);
        } else if let Some(player) = self.players.get(&id) {
            items::tell(player, "You cannot get to the end of the track.", out);
        }
    }
}

/// Set `player` off along `leg`, whose first tile is where they stand, once the cart has stood its moment.
fn start_leg(player: &mut Player, leg: Vec<TileCoord>, shot: u8, name: String) {
    let mut path = leg.into_iter();
    let Some(at) = path.next() else {
        return;
    };
    player.path = path.collect();
    let tiles = u32::try_from(player.path.len()).unwrap_or(u32::MAX);
    // A shot is cut away from at full speed, so its braking is put past its end.
    let total = if shot == 0 {
        tiles
    } else {
        tiles.saturating_add(CART_BRAKE_TILES)
    };
    let ahead = player.path.front().copied().unwrap_or(at);
    player.ride_shot = shot;
    player.ride_taken = 0;
    player.ride_total = total;
    player.ride_announce = Some((at, ahead, name, u16::try_from(total).unwrap_or(u16::MAX)));
    player.busy = CART_WAIT_TICKS;
}

impl Arrival {
    pub(super) fn start(&self) -> Option<TileCoord> {
        self.shots.first().unwrap_or(&self.path).first().copied()
    }
}
