//! What players wear: moving things between the inventory and the gear slots, and what of it others can see.

use super::items::FULL;
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::equipment::GearSlot;
use shared::inventory::{ItemStack, MAX_STACK};
use shared::protocol::ServerMessage;

impl World {
    /// The item ids drawn on this player, in gear slot order.
    pub(super) fn looks_of(&self, player: &Player) -> Vec<u32> {
        GearSlot::ALL
            .into_iter()
            .filter(|slot| slot.shows())
            .filter_map(|slot| player.worn.get(slot.index()))
            .map(|stack| stack.item)
            .collect()
    }

    /// Wear what is in inventory slot `slot`. What was worn there takes its place, so this always fits.
    pub(super) fn equip(&mut self, id: PlayerId, slot: u8) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let slot = usize::from(slot);
        let Some(stack) = player.inventory.get(slot) else {
            return;
        };
        let Some(gear) = self.item_info.get(&stack.item).and_then(|i| i.wear) else {
            return;
        };
        player.inventory.take(slot);
        let mut old = player.worn.take(gear.index());
        // More of the same ammunition goes on the pile.
        let mut worn = stack;
        if let Some(same) = old.filter(|o| gear == GearSlot::Ammo && o.item == stack.item) {
            worn.count = same.count.saturating_add(stack.count).min(MAX_STACK);
            let over = same.count.saturating_add(stack.count) - worn.count;
            old = (over > 0).then_some(ItemStack {
                item: stack.item,
                count: over,
            });
        }
        player.worn.put(gear.index(), worn);
        let mut changes = vec![(stack.item, -i64::from(stack.count), "equip")];
        if let Some(old) = old {
            player.inventory.put(slot, old);
            changes.push((old.item, i64::from(old.count), "unequip"));
        }
        self.gear_changed(id, &changes);
    }

    /// Take off what is in gear slot `slot`, into the first free inventory slot.
    pub(super) fn unequip(&mut self, id: PlayerId, slot: u8, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(stack) = player.worn.get(usize::from(slot)) else {
            return;
        };
        let stackable = self.item_info.get(&stack.item).is_some_and(|i| i.stackable);
        if !player.inventory.add(stack.item, stack.count, stackable) {
            return out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: FULL.into(),
                    speaker: None,
                },
            });
        }
        player.worn.take(usize::from(slot));
        self.gear_changed(id, &[(stack.item, i64::from(stack.count), "unequip")]);
    }

    /// Save `id` now, with what moved. `count` is the change to what they carry.
    fn gear_changed(&mut self, id: PlayerId, changes: &[(u32, i64, &'static str)]) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        player.inventory_dirty = true;
        player.worn_dirty = true;
        let mut save = save_of(player);
        let (tick, character) = (self.tick, player.character_id);
        save.audit
            .extend(changes.iter().map(|&(item, count, reason)| AuditEntry {
                tick,
                character_id: Some(character),
                item,
                count,
                reason,
            }));
        self.saves.push(save);
    }
}
