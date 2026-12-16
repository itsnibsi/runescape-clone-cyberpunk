//! A new character's way into the world: aboard a cart from the west end of the track to the Line stop nearest the
//! spawn. It is a ride like a tram's (no orders taken, saved as already there), only slower and announced as a cart.

use super::player::PlayerId;
use super::*;
use shared::constants::CART_WAIT_TICKS;

/// How far west of the stop the end of the track is looked for.
const REACH: i32 = 640;
/// Less track than this is not worth a ride in.
const SHORTEST: usize = 8;

pub(super) struct Arrival {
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
            path,
            off: TileCoord::new(
                stop.board.0 + (stop.rail.0 - stop.board.0).signum(),
                stop.board.1 + (stop.rail.1 - stop.board.1).signum(),
                stop.board.2,
            ),
            name: self.stop_names[stop.name].clone(),
        })
    }

    /// Put a player who already stands at the start of `arrival` aboard the cart.
    pub(super) fn board_cart(&mut self, id: PlayerId, arrival: Arrival) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let mut path = arrival.path.into_iter();
        let Some(at) = path.next() else {
            return;
        };
        player.path = path.collect();
        let total = u32::try_from(player.path.len()).unwrap_or(u32::MAX);
        let ahead = player.path.front().copied().unwrap_or(at);
        player.riding = true;
        player.cart = true;
        player.ride_to = Some(arrival.off);
        player.ride_taken = 0;
        player.ride_total = total;
        player.ride_exit = 0;
        player.ride_announce = Some((
            at,
            ahead,
            arrival.name,
            u16::try_from(total).unwrap_or(u16::MAX),
        ));
        player.busy = CART_WAIT_TICKS;
        player.pending = None;
        player.work = None;
        player.chasing = None;
        player.bank_open = false;
        player.shop = None;
        player.station = None;
    }

    /// `::arrive`: ride in again as a new character does.
    pub(super) fn arrive_command(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(arrival) = self.arrival() else {
            if let Some(player) = self.players.get(&id) {
                items::tell(player, "There is no track to ride in on.", out);
            }
            return;
        };
        let Some(&at) = arrival.path.first() else {
            return;
        };
        if self.move_player(id, at, out) {
            self.board_cart(id, arrival);
        } else if let Some(player) = self.players.get(&id) {
            items::tell(player, "You cannot get to the end of the track.", out);
        }
    }
}

impl Arrival {
    pub(super) fn start(&self) -> Option<TileCoord> {
        self.path.first().copied()
    }
}
