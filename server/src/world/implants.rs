//! Implants: moving them between the inventory and the implant slots, what a fitted one adds, and the charge its
//! ability spends. Only Dr. Lask fits them, through scripts.

use super::items::FULL;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::implant::{CHARGE_MAX, capacity};
use shared::protocol::ServerMessage;
use shared::stats::StatId;

const CHARGED: &str = "Your charge is full.";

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
        let limit = capacity(self.level(id, StatId::CONSTITUTION));
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let slot = implant.slot.index();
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

    /// Whether `item` is fitted.
    pub(super) fn has_fitted(&self, id: PlayerId, item: u32) -> bool {
        let player = self.players.get(&id);
        player.is_some_and(|p| p.implants.items().iter().any(|s| s.item == item))
    }

    /// Whether something fitted gives this ability.
    pub(super) fn gives_ability(&self, player: &Player, ability: u32) -> bool {
        player.implants.items().iter().any(|s| {
            let implant = self.item_info.get(&s.item).and_then(|i| i.implant);
            implant.is_some_and(|i| i.ability == Some(ability))
        })
    }

    /// What the fitted implants add to the chance to hit, in percent.
    pub(super) fn implant_boost(&self, player: &Player) -> u32 {
        let fitted = player.implants.items().into_iter();
        let boosts = fitted.filter_map(|s| Some(self.item_info.get(&s.item)?.implant?.accuracy));
        boosts.sum()
    }

    /// Fill the charge. `false` if it was full already.
    pub(super) fn recharge(&mut self, id: PlayerId) -> bool {
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        if player.charge >= CHARGE_MAX {
            return false;
        }
        player.charge = CHARGE_MAX;
        let save = save_of(player);
        self.saves.push(save);
        true
    }

    /// Spend the charge cell in an inventory slot. Never wasted on a full charge.
    pub(super) fn use_cell(&mut self, id: PlayerId, slot: u8, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(stack) = player.inventory.get(usize::from(slot)) else {
            return;
        };
        let restores = self.item_info.get(&stack.item).map_or(0, |i| i.charge);
        if restores == 0 {
            return;
        }
        if player.charge >= CHARGE_MAX {
            return out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: CHARGED.into(),
                    speaker: None,
                },
            });
        }
        player.inventory.remove(usize::from(slot), 1);
        player.charge = player.charge.saturating_add(restores).min(CHARGE_MAX);
        player.inventory_dirty = true;
        let mut save = save_of(player);
        save.audit.push(AuditEntry {
            tick,
            character_id: Some(player.character_id),
            item: stack.item,
            count: -1,
            reason: "charge",
        });
        self.saves.push(save);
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

    /// Stage 8: what is fitted and the charge, to whom they belong, when they change.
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
            if player.charge_sent != Some(player.charge) {
                player.charge_sent = Some(player.charge);
                out.push(Outbound {
                    conn,
                    msg: ServerMessage::Charge {
                        percent: player.charge,
                    },
                });
            }
        }
    }
}
