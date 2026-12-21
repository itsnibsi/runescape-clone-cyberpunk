//! The Make window of a station: what may be made there and asking for it. The making itself is a script
//! (`skills/make.luau`), raised as `make:<station>`.

use super::player::PlayerId;
use super::scene::ObjectKey;
use super::{Outbound, World};
use shared::protocol::{ClientMessage, ServerMessage};

impl World {
    /// Whether this station has anything to make with `option`.
    pub(in crate::world) fn makes(&self, station: u32, option: &str) -> bool {
        self.recipes
            .values()
            .any(|r| r.station == station && r.option == option)
    }

    /// Whether the item in this slot goes into something made at this station.
    pub(in crate::world) fn is_ingredient(&self, id: PlayerId, slot: u8, station: u32) -> bool {
        let held = self.players.get(&id);
        let Some(held) = held.and_then(|p| p.inventory.get(usize::from(slot))) else {
            return false;
        };
        self.recipes
            .values()
            .any(|r| r.station == station && r.inputs.iter().any(|i| i.0 == held.item))
    }

    pub(in crate::world) fn open_make(&mut self, id: PlayerId, station: ObjectKey) {
        if let Some(player) = self.players.get_mut(&id) {
            player.station = Some(station);
        }
    }

    /// The item in this slot has been used on this station. Where that leaves nothing to choose (it is the only one
    /// carried and one recipe here takes it), ask for it at once; the window stays open if it cannot be made.
    pub(in crate::world) fn use_on_station(&mut self, id: PlayerId, slot: u8, station: ObjectKey) {
        let only = self.only_use(id, slot, station.0);
        self.open_make(id, station);
        if let Some(recipe) = only {
            self.raise_make(id, station, recipe, 1, true);
        }
    }

    fn only_use(&self, id: PlayerId, slot: u8, station: u32) -> Option<u32> {
        let inventory = &self.players.get(&id)?.inventory;
        let item = inventory.get(usize::from(slot))?.item;
        let carried: u32 = inventory
            .items()
            .into_iter()
            .filter(|s| s.item == item)
            .map(|s| s.count)
            .sum();
        let mut takes = self
            .recipes
            .iter()
            .filter(|(_, r)| r.station == station && r.inputs.iter().any(|i| i.0 == item));
        let (&recipe, _) = takes.next()?;
        (carried == 1 && takes.next().is_none()).then_some(recipe)
    }

    /// `Make` or `MakeClose`. Making is ignored unless the window of the recipe's station is open.
    pub(in crate::world) fn make_intent(&mut self, id: PlayerId, msg: &ClientMessage) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let ClientMessage::Make { recipe, amount } = *msg else {
            // The client has closed it already, so there is nothing to tell.
            player.station = None;
            player.station_told = None;
            return;
        };
        let (Some(station), 1..) = (player.station, amount) else {
            return;
        };
        if self
            .recipes
            .get(&recipe)
            .is_some_and(|r| r.station == station.0)
        {
            self.raise_make(id, station, recipe, amount, false);
        }
    }

    /// Stage 8: tell each player whose make window opened or was closed.
    pub(in crate::world) fn stage_make_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            if player.station == player.station_told {
                continue;
            }
            let msg = match player.station {
                Some((station, ..)) => ServerMessage::MakeOpened { station },
                None => ServerMessage::MakeClosed,
            };
            player.station_told = player.station;
            out.push(Outbound {
                conn: player.conn,
                msg,
            });
        }
    }
}
