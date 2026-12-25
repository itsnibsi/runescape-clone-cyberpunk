//! Implants: moving them between the inventory and the implant slots, what a fitted one adds (its load, its accuracy).
//! Only Dr. Lask fits them, through scripts.

use super::items::FULL;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::protocol::ServerMessage;
use shared::stats::StatId;

impl World {
    fn load_of(&self, player: &Player) -> u32 {
        let fitted = player.implants.items().into_iter();
        let loads = fitted.filter_map(|s| Some(self.item_info.get(&s.item)?.implant?.load));
        loads.map(u32::from).sum()
    }

    /// Fit one of `item` from the inventory. Needs a free slot of its kind and the capacity for its load.
    pub(super) fn fit_implant(&mut self, id: PlayerId, item: u32) -> bool {
        let Some(implant) = self.item_info.get(&item).and_then(|i| i.implant) else {
            return false;
        };
        let constitution = i64::from(self.level(id, StatId::CONSTITUTION));
        let limit = self.formula("implant_capacity", &[constitution]);
        let limit = limit.map_or(0, |n| u32::try_from(n).unwrap_or(0));
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let slot = implant.slot;
        let over = self.load_of(player) + u32::from(implant.load) > limit;
        let carried = player
            .inventory
            .items()
            .into_iter()
            .find(|s| s.item == item);
        let Some(carried) = carried.filter(|_| !over && player.implants.get(slot).is_none()) else {
            return false;
        };
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        let Some(stack) = player.inventory.take(usize::from(carried.slot)) else {
            return false;
        };
        player.implants.put(slot, stack);
        self.implants_changed(id, item, -1, "implant_fit");
        true
    }

    /// Take a fitted `item` out into the first free inventory slot.
    pub(super) fn remove_implant(&mut self, id: PlayerId, item: u32) -> bool {
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        let fitted = player.implants.items().into_iter().find(|s| s.item == item);
        let Some(fitted) = fitted else {
            return false;
        };
        if !player.inventory.add(item, 1, false) {
            self.pending_out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: FULL.into(),
                    speaker: None,
                },
            });
            return false;
        }
        player.implants.take(usize::from(fitted.slot));
        self.implants_changed(id, item, 1, "implant_remove");
        true
    }

    /// What the fitted implants add to the chance to hit, in percent.
    pub(super) fn implant_boost(&self, player: &Player) -> u32 {
        let fitted = player.implants.items().into_iter();
        let boosts = fitted.filter_map(|s| Some(self.item_info.get(&s.item)?.implant?.accuracy));
        boosts.sum()
    }

    /// Save `id` now, with the implant that moved.
    fn implants_changed(&mut self, id: PlayerId, item: u32, count: i64, reason: &'static str) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        player.inventory_dirty = true;
        player.implants_dirty = true;
        let mut save = save_of(player);
        save.audit.push(AuditEntry {
            tick: self.tick,
            character_id: Some(player.character_id),
            item,
            count,
            reason,
        });
        self.saves.push(save);
    }

    /// Stage 8: what is fitted, to whom it belongs, when it changes.
    pub(super) fn stage_implant_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            let conn = player.conn;
            if std::mem::take(&mut player.implants_dirty) {
                out.push(Outbound {
                    conn,
                    msg: ServerMessage::Implants {
                        items: player.implants.items(),
                    },
                });
            }
        }
    }
}
