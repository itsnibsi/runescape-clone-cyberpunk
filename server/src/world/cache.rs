//! The recovery cache: what a knocked-out player was carrying, waiting where they fell. It is part of the character,
//! so bag and cache always change in one save. Its clock runs only while its owner is in the world.

use super::items::{FULL, tell};
use super::player::PlayerId;
use super::{Outbound, World, save_of};
use crate::persist::{AuditEntry, SaveRequest};
use shared::constants::TICKS_PER_BEAT;
use shared::inventory::{INVENTORY_SLOTS, ItemStack, MAX_STACK};
use shared::protocol::{RecoveryCache, ServerMessage};

/// Ten minutes in the world.
pub const CACHE_TICKS: u32 = (1000 * TICKS_PER_BEAT) as u32;
/// When the owner is warned: one minute left.
pub const CACHE_WARNING_TICKS: u32 = (100 * TICKS_PER_BEAT) as u32;

pub(super) const LEFT: &str =
    "Your things are in a recovery cache where you fell. You have ten minutes.";
const WARNING: &str = "Your recovery cache has one minute left.";
const LOST: &str = "Your recovery cache is gone, and everything in it.";
const RECOVERED: &str = "You take your things back.";
const SOME_LEFT: &str = "Your inventory is full. The rest is still in the cache.";

/// Add to a list of how much of each thing, starting another entry only if one would overflow.
fn gather(items: &mut Vec<ItemStack>, stack: ItemStack) {
    let same = items
        .iter_mut()
        .find(|s| s.item == stack.item && s.count <= MAX_STACK.saturating_sub(stack.count));
    match same {
        Some(held) => held.count += stack.count,
        None => items.push(stack),
    }
}

impl World {
    /// Move everything `id` carries into a cache on their tile, taking an earlier one's contents along. With nothing
    /// carried, an earlier cache stays as it is. Returns the audit lines for the save that records it.
    pub(super) fn leave_cache(&mut self, id: PlayerId) -> Vec<AuditEntry> {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return Vec::new();
        };
        let carried: Vec<ItemStack> = (0..INVENTORY_SLOTS)
            .filter_map(|slot| player.inventory.take(slot))
            .collect();
        if carried.is_empty() {
            return Vec::new();
        }
        let lines = carried
            .iter()
            .map(|s| AuditEntry {
                tick,
                character_id: Some(player.character_id),
                item: s.item,
                count: -i64::from(s.count),
                reason: "cache_store",
            })
            .collect();
        let mut items = Vec::new();
        let earlier = player.cache.take().map_or_else(Vec::new, |c| c.items);
        for stack in carried.into_iter().chain(earlier) {
            gather(&mut items, stack);
        }
        player.cache = Some(RecoveryCache {
            position: player.pos,
            items,
            ticks_left: CACHE_TICKS,
        });
        player.cache_dirty = true;
        player.inventory_dirty = true;
        lines
    }

    /// The player has reached their cache: take what fits.
    pub(super) fn recover_cache(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(mut cache) = player.cache.take() else {
            return;
        };
        let mut lines = Vec::new();
        let mut left = Vec::new();
        for stack in cache.items.drain(..) {
            let stackable = self.item_info.get(&stack.item).is_some_and(|i| i.stackable);
            let room = player.inventory.room_for(stack.item, stackable);
            let taken = stack.count.min(room);
            if taken > 0 && player.inventory.add(stack.item, taken, stackable) {
                lines.push(AuditEntry {
                    tick,
                    character_id: Some(player.character_id),
                    item: stack.item,
                    count: i64::from(taken),
                    reason: "cache_take",
                });
                if taken < stack.count {
                    left.push(ItemStack {
                        item: stack.item,
                        count: stack.count - taken,
                    });
                }
            } else {
                left.push(stack);
            }
        }
        let message = match (left.is_empty(), lines.is_empty()) {
            (true, _) => RECOVERED,
            (false, true) => FULL,
            (false, false) => SOME_LEFT,
        };
        if !left.is_empty() {
            cache.items = left;
            player.cache = Some(cache);
        }
        tell(player, message, out);
        if lines.is_empty() {
            return;
        }
        player.cache_dirty = true;
        player.inventory_dirty = true;
        let mut save = save_of(player);
        save.audit = lines;
        self.saves.push(save);
    }

    /// Stage 6: each cache's clock runs while its owner is here.
    pub(super) fn stage_caches(&mut self) {
        let tick = self.tick;
        let mut saves: Vec<SaveRequest> = Vec::new();
        for player in self.players.values_mut() {
            let Some(cache) = player.cache.as_mut() else {
                continue;
            };
            cache.ticks_left = cache.ticks_left.saturating_sub(1);
            if cache.ticks_left == CACHE_WARNING_TICKS {
                tell(player, WARNING, &mut self.pending_out);
                continue;
            }
            if cache.ticks_left > 0 {
                continue;
            }
            let Some(lost) = player.cache.take() else {
                continue;
            };
            player.cache_dirty = true;
            tell(player, LOST, &mut self.pending_out);
            let mut save = save_of(player);
            save.audit = lost
                .items
                .iter()
                .map(|s| AuditEntry {
                    tick,
                    character_id: Some(player.character_id),
                    item: s.item,
                    count: -i64::from(s.count),
                    reason: "cache_lost",
                })
                .collect();
            saves.push(save);
        }
        self.saves.append(&mut saves);
    }

    /// Stage 8: tell each owner whose cache changed.
    pub(super) fn stage_cache_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            if std::mem::take(&mut player.cache_dirty) {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::RecoveryCache {
                        cache: player.cache.clone(),
                    },
                });
            }
        }
    }

    pub(super) fn cache_digest(&self) -> Vec<u64> {
        let mut words = Vec::new();
        for cache in self.players.values().map(|p| p.cache.as_ref()) {
            let Some(cache) = cache else {
                words.push(0);
                continue;
            };
            let at = cache.position;
            words.extend([
                1,
                u64::from(at.x.cast_unsigned()),
                u64::from(at.y.cast_unsigned()),
                u64::from(at.plane.cast_unsigned()),
                u64::from(cache.ticks_left),
                cache.items.len() as u64,
            ]);
            for s in &cache.items {
                words.extend([u64::from(s.item), u64::from(s.count)]);
            }
        }
        words
    }
}
