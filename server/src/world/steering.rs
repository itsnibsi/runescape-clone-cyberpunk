//! Part of `World`: players who steer themselves (ADR 0037). The client moves its own player at once and says where it
//! has got to; what is not to be believed is answered with `PutBack`.

use super::*;
use shared::coords::Direction;
use shared::reach::Footprint;
use shared::steer::{
    BUDGET_MOST, BUDGET_PER_TICK, DODGE_CHARGES, DODGE_PARTS, DODGE_REFILL_TICKS, Spot, open_way,
};

/// Most `Steer` messages one tick hears from one connection. They have a cap of their own, since a late bunch of them
/// is what a hiccup on the line looks like.
pub(super) const MAX_STEERS_PER_TICK: usize = 32;

/// What a player's steering leaves on them.
#[derive(Clone, Debug)]
pub struct Steering {
    /// They go where they steer: the server walks them nowhere of its own accord.
    pub free: bool,
    /// They walked off in the middle of a fight, and up to this tick they stay there and strike whoever comes in reach.
    /// 0 when they did not.
    pub(super) holds_until: u64,
    /// Where in their tile they stand. Read it with [`Player::spot`], which knows when it is out of date.
    pub(super) spot: Option<Spot>,
    /// Where they stood when they were last walked off by an order. A `Steer` from there was sent before they heard of it.
    pub(super) set_off: Option<Spot>,
    pub(super) facing: u8,
    /// `Teleported` and `PutBack` sent so far.
    pub(super) turn: u32,
    /// The newest `Steer` not yet answered.
    pub(super) heard: Option<u32>,
    /// How far they may go now, in parts of a tile.
    budget: i32,
    /// Dodges they have, and ticks towards the next.
    dodges: u8,
    refill: u64,
    /// The tick they last moved by steering.
    pub(super) moved: u64,
    /// Onlookers have not been told of the latest place or facing.
    pub(super) strode: bool,
}

impl Default for Steering {
    fn default() -> Self {
        Self {
            free: false,
            holds_until: 0,
            spot: None,
            set_off: None,
            facing: 0,
            turn: 0,
            heard: None,
            budget: BUDGET_MOST,
            dodges: DODGE_CHARGES,
            refill: 0,
            moved: 0,
            strode: false,
        }
    }
}

impl Steering {
    pub(super) fn rest(&mut self) {
        // What a dodge added stays until it is used.
        if self.budget < BUDGET_MOST {
            self.budget = (self.budget + BUDGET_PER_TICK).min(BUDGET_MOST);
        }
        if self.dodges < DODGE_CHARGES {
            self.refill += 1;
            if self.refill >= DODGE_REFILL_TICKS {
                self.refill = 0;
                self.dodges += 1;
            }
        }
    }

    /// Without a charge nothing happens: the steps that count on it are put back. Whether there was one.
    pub(super) fn dodge(&mut self) -> bool {
        if self.dodges == 0 {
            return false;
        }
        self.dodges -= 1;
        self.budget += DODGE_PARTS;
        true
    }

    /// They have been stood somewhere else, and are being told so: what they steered before hearing of it is void.
    pub(super) fn displaced(&mut self) {
        self.turn = self.turn.wrapping_add(1);
        self.free = false;
        self.holds_until = 0;
        self.spot = None;
        self.set_off = None;
    }
}

impl Player {
    /// Where they stand, to a part of a tile: the middle of it unless they steered there.
    pub(super) fn spot(&self) -> Option<Spot> {
        self.steering
            .spot
            .filter(|s| s.tile(self.pos.plane) == self.pos)
            .or_else(|| Spot::middle(self.pos))
    }
}

impl World {
    /// Where a player stands and what their next `Steer` has to be counted from, for the load test.
    pub fn steers_from(&self, id: PlayerId) -> Option<(Spot, u32)> {
        let player = self.players.get(&id)?;
        Some((player.spot()?, player.steering.turn))
    }

    /// Move a player to where they say they have steered, if they can have got there. It ends what walking off ends, but
    /// not a fight: an attack they were on their way to make is made as soon as they are in reach.
    pub(super) fn steer(
        &mut self,
        id: PlayerId,
        (seq, turn): (u32, u32),
        to: Spot,
        facing: u8,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        if turn != player.steering.turn {
            return;
        }
        let map = self.map_of(player);
        let (plane, walking) = (player.pos.plane, !player.path.is_empty());
        let from = player.spot();
        let still = from == Some(to) && !walking;
        let budget = player.steering.budget;
        let far = from.map_or(i64::MAX, |from| from.squared_to(to)).isqrt();
        let open =
            far <= i64::from(budget) && from.is_some_and(|from| open_way(map, plane, from, to));
        let attack = player.pending.and_then(|a| self.attacked_by(a));
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        player.steering.heard = Some(seq);
        // Carried along by a tram: heard, and nothing more.
        if player.riding {
            return;
        }
        // Turning on the spot, sent before they heard that they are being walked: no wish to stop.
        if player.steering.set_off == Some(to) && (walking || from != Some(to)) {
            return;
        }
        if player.steering.facing != facing {
            player.steering.facing = facing;
            player.steering.strode = true;
        }
        if still {
            return;
        }
        player.steering.set_off = None;
        player.path.clear();
        player.pending = None;
        player.chasing = None;
        player.busy = 0;
        if !open {
            let Some(from) = from else { return };
            player.steering.turn = player.steering.turn.wrapping_add(1);
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::PutBack { to: from },
            });
            return;
        }
        player.steering.budget = budget.saturating_sub(i32::try_from(far).unwrap_or(budget));
        player.steering.spot = Some(to);
        player.steering.free = true;
        player.steering.moved = self.tick;
        player.steering.strode = true;
        player.pos = to.tile(plane);
        player.bank_open = false;
        player.shop = None;
        player.exchange_open = false;
        player.station = None;
        self.cancel_jump(id, out);
        self.end_talk(id, "moved");
        self.end_work(id, "moved");
        if let Some(npc) = attack {
            self.start_fight(id, npc, out);
        }
    }

    /// Whether someone steering themself is as good as beside `there`: on it, or a step away in any direction. The engine
    /// does not walk them the last tile to stand square to it.
    pub(super) fn close_by(map: &CollisionMap, at: TileCoord, there: &Footprint) -> bool {
        let near = TileCoord::new(
            at.x.clamp(there.x, there.x + there.width - 1),
            at.y.clamp(there.y, there.y + there.length - 1),
            there.plane,
        );
        at == near
            || Direction::ALL
                .iter()
                .any(|&d| at.offset(d) == near && map.can_step(at, d))
    }
}
