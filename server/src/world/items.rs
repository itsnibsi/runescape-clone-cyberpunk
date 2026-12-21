//! Items: what players carry, what lies on the ground, and moving between the two. Every move in or out of someone's
//! hands saves them at once with its audit line.

use super::interest::{Change, visibility_change};
use super::player::{Player, PlayerId};
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use shared::constants::RUN_ENERGY_MAX;
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::inventory::{INVENTORY_SLOTS, ItemStack, MAX_STACK};
use shared::numeric::sat_u32;
use shared::protocol::{GroundItem, ServerMessage};
use std::collections::BTreeMap;

/// A dropped item is only its dropper's for this long, then anyone's, then gone.
pub const PRIVATE_TICKS: u64 = 100 * TICKS_PER_BEAT;
pub const PUBLIC_TICKS: u64 = 200 * TICKS_PER_BEAT;
/// How long after being picked up a spawned item lies there again.
pub const RESPAWN_TICKS: u64 = 100 * TICKS_PER_BEAT;
/// Carrying this many grams would double what running costs.
const DOUBLING_WEIGHT_G: u64 = 63_000;

pub(super) const FULL: &str = "Your inventory is full.";
const GONE: &str = "It's gone.";

/// An item on the ground.
#[derive(Clone, Debug)]
pub(super) struct Lying {
    pub position: TileCoord,
    pub stack: ItemStack,
    /// The character it is private to, until `public_at`.
    pub(super) owner: Option<i64>,
    pub(super) public_at: u64,
    /// When a dropped item vanishes; spawned ones stay.
    pub(super) gone_at: Option<u64>,
    /// Which spawn put it there.
    pub(super) spawn: Option<usize>,
}

impl Lying {
    pub(super) fn visible_to(&self, player: &Player, tick: u64) -> bool {
        self.position.plane == player.pos.plane
            && (tick >= self.public_at || self.owner == Some(player.character_id))
    }
}

/// A place where an item keeps turning up.
#[derive(Clone, Debug)]
pub(super) struct Spawn {
    pub item: u32,
    pub position: TileCoord,
    /// Set while nothing lies there.
    pub back_at: Option<u64>,
}

pub(super) fn tell(player: &Player, text: impl Into<String>, out: &mut Vec<Outbound>) {
    out.push(Outbound {
        conn: player.conn,
        msg: ServerMessage::GameMessage {
            text: text.into(),
            speaker: None,
        },
    });
}

impl World {
    /// What running a stretch costing `cost` empty-handed costs with this player's load.
    pub(super) fn drain_with_load(&self, player: &Player, cost: u16) -> u16 {
        // Worn things weigh as much as carried ones.
        let carried: u64 = player
            .inventory
            .items()
            .into_iter()
            .chain(player.worn.items())
            .filter_map(|s| {
                let info = self.item_info.get(&s.item)?;
                Some(u64::from(info.weight_g) * u64::from(s.count))
            })
            .sum();
        let loaded = u64::from(cost).saturating_mul(DOUBLING_WEIGHT_G.saturating_add(carried));
        u16::try_from(loaded / DOUBLING_WEIGHT_G).unwrap_or(u16::MAX)
    }

    /// Save `id` now, with the line that says why their hands changed.
    pub(super) fn hands_changed(
        &mut self,
        id: PlayerId,
        item: u32,
        count: i64,
        reason: &'static str,
    ) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        player.inventory_dirty = true;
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

    /// Answered even when refused: the client has already shown the move.
    pub(super) fn move_item(&mut self, id: PlayerId, from: u8, to: u8) {
        if let Some(player) = self.players.get_mut(&id) {
            player
                .inventory
                .move_item(usize::from(from), usize::from(to));
            player.inventory_dirty = true;
        }
    }

    /// Put a slot's whole stack on the player's tile.
    pub(super) fn drop_item(&mut self, id: PlayerId, slot: u8) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let (position, owner) = (player.pos, player.character_id);
        let Some(stack) = player.inventory.take(usize::from(slot)) else {
            return;
        };
        let tick = self.tick;
        let public_at = tick + PRIVATE_TICKS;
        let gone_at = Some(public_at + PUBLIC_TICKS);
        let stackable = self.item_info.get(&stack.item).is_some_and(|i| i.stackable);
        // A stackable joins your own pile here, while it is still only yours.
        let pile = self.ground.values_mut().find(|l| {
            stackable
                && l.position == position
                && l.stack.item == stack.item
                && l.owner == Some(owner)
                && tick < l.public_at
                && l.stack.count <= MAX_STACK.saturating_sub(stack.count)
        });
        if let Some(pile) = pile {
            pile.stack.count += stack.count;
            pile.public_at = public_at;
            pile.gone_at = gone_at;
        } else {
            self.lay(Lying {
                position,
                stack,
                owner: Some(owner),
                public_at,
                gone_at,
                spawn: None,
            });
        }
        self.hands_changed(id, stack.item, -i64::from(stack.count), "drop");
    }

    /// Put a stack on the ground, the owner's alone until `public_at`, then anyone's for `public_for` more ticks.
    pub(super) fn lay_owned(
        &mut self,
        position: TileCoord,
        stack: ItemStack,
        owner: Option<i64>,
        public_at: u64,
        public_for: u64,
    ) {
        self.lay(Lying {
            position,
            stack,
            owner,
            public_at: if owner.is_some() { public_at } else { 0 },
            gone_at: Some(public_at + public_for),
            spawn: None,
        });
    }

    fn lay(&mut self, lying: Lying) {
        self.ground.insert(self.next_ground, lying);
        self.next_ground += 1;
    }

    /// The player has reached ground item `ground`, or found it gone.
    pub(super) fn pick_up(&mut self, id: PlayerId, ground: u32, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(lying) = self
            .ground
            .get(&ground)
            .filter(|l| l.visible_to(player, tick))
        else {
            return tell(player, GONE, out);
        };
        let (stack, spawn) = (lying.stack, lying.spawn);
        let stackable = self.item_info.get(&stack.item).is_some_and(|i| i.stackable);
        if !player.inventory.add(stack.item, stack.count, stackable) {
            return tell(player, FULL, out);
        }
        self.ground.remove(&ground);
        if let Some(from) = spawn.and_then(|i| self.spawns.get_mut(i)) {
            from.back_at = Some(tick + RESPAWN_TICKS);
        }
        let reason = if spawn.is_some() {
            "pickup_spawn"
        } else {
            "pickup"
        };
        self.hands_changed(id, stack.item, i64::from(stack.count), reason);
    }

    /// `::item <name> [count]`, `::var`, `::setlevel`, `::tele`, `::home`, `::run`, `::snap`, `::die`, `::spawn` and `::reload`, on a dev server.
    pub(super) fn command(&mut self, id: PlayerId, text: &str, out: &mut Vec<Outbound>) {
        for one in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            self.one_command(id, one, out);
        }
    }

    fn one_command(&mut self, id: PlayerId, text: &str, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if !self.cfg.dev {
            return tell(player, "Commands are not available here.", out);
        }
        let mut words = text.split_whitespace();
        match words.next() {
            Some("::item") => {}
            Some("::die") => return self.knock_out(id),
            Some("::spawn") => return self.spawn_command(id, words, out),
            Some("::clear") => return self.spawn_command(id, "clear".split(' '), out),
            Some("::hit") => return self.hit_command(id, words, out),
            Some("::hurt") => return self.health_command(id, true, words, out),
            Some("::heal") => return self.health_command(id, false, words, out),
            Some("::effect") => return self.effect_command(id, words, out),
            Some(c @ ("::mark" | "::marks" | "::unmark")) => {
                return self.mark_command(id, c, words, out);
            }
            Some("::help") => return self.help_command(id, words, out),
            Some("::find") => return self.find_command(id, words, out),
            Some("::reset") => return self.reset_command(id, words, out),
            Some("::god") => return self.god_command(id, out),
            Some("::kill") => return self.kill_command(id, out),
            Some("::drops") => return self.drops_command(id, words, out),
            Some("::goto") => return self.goto_command(id, words, out),
            Some("::bank") => return self.bank_command(id),
            Some("::stops") => return self.stops_command(id, out),
            Some("::respawn") => return self.respawn_command(id, out),
            Some(c @ ("::save" | "::load" | "::saves")) => {
                return self.state_command(id, c, words, out);
            }
            // The tick runner answers this one before the world sees it.
            Some("::tick") => return tell(player, "There is no tick loop to hold here.", out),
            Some("::trace") => return tell(player, "There is no tick loop to record here.", out),
            Some("::speed") => return tell(player, "There is no tick loop to hurry here.", out),
            Some("::var") => return self.var_command(id, words, out),
            Some("::adrenaline") => {
                let usage = "Usage: ::adrenaline <0-100>";
                let Some(Ok(to)) = words.next().map(str::parse::<u8>) else {
                    return tell(player, usage, out);
                };
                player.adrenaline = to.min(shared::combat::ADRENALINE_MAX);
                // It holds for a few beats before draining, as if from a fight.
                player.last_ability = self.tick;
                return;
            }
            Some("::setlevel") => return self.level_command(id, words, out),
            Some("::xp") => return self.xp_command(id, words, out),
            Some("::tele") => return self.tele_command(id, words, out),
            Some("::jump") => return self.jump_command(id, words, out),
            Some("::inspect") => return self.inspect_command(id, words, out),
            Some("::arrive") => return self.arrive_command(id, out),
            Some("::home") => {
                self.move_player(id, self.cfg.spawn, out);
                return;
            }
            Some("::run") => {
                player.endless_run = !player.endless_run;
                let state = if player.endless_run {
                    player.run_energy = RUN_ENERGY_MAX;
                    "on"
                } else {
                    "off"
                };
                return tell(player, format!("Endless run is {state}."), out);
            }
            Some("::snap") => {
                player.instant_move = !player.instant_move;
                let state = if player.instant_move { "on" } else { "off" };
                return tell(player, format!("Instant move is {state}."), out);
            }
            Some("::reload") => {
                self.reload_wanted = true;
                return;
            }
            _ => return tell(player, "Unknown command.", out),
        }
        let usage = "Usage: ::item <name> [count]";
        let Some(name) = words.next() else {
            return tell(player, usage, out);
        };
        let count = match words.next().map(str::parse::<u32>) {
            None => 1,
            Some(Ok(n)) if n > 0 && n <= MAX_STACK => n,
            Some(_) => return tell(player, usage, out),
        };
        let Some((&item, info)) = self.item_info.iter().find(|(_, i)| i.name == name) else {
            return tell(player, format!("No such item: {name}"), out);
        };
        // Of things that do not stack, as many as there is room for.
        let given = if info.stackable {
            count
        } else {
            let free = INVENTORY_SLOTS - player.inventory.items().len();
            count.min(sat_u32(free))
        };
        if !player.inventory.add(item, given, info.stackable) {
            return tell(player, FULL, out);
        }
        self.hands_changed(id, item, i64::from(given), "command");
    }

    /// Stage 6: dropped items time out and spawned ones come back.
    pub(super) fn stage_items(&mut self) {
        let tick = self.tick;
        let gone: Vec<u32> = self
            .ground
            .iter()
            .filter(|(_, l)| l.gone_at.is_some_and(|t| t <= tick))
            .map(|(&id, _)| id)
            .collect();
        for id in gone {
            if let Some(lying) = self.ground.remove(&id) {
                self.audit.push(AuditEntry {
                    tick,
                    character_id: None,
                    item: lying.stack.item,
                    count: -i64::from(lying.stack.count),
                    reason: "despawn",
                });
            }
        }
        for index in 0..self.spawns.len() {
            if self.spawns[index].back_at.is_some_and(|t| t <= tick) {
                self.spawns[index].back_at = None;
                self.lay_spawn(index);
            }
        }
    }

    pub(super) fn lay_spawn(&mut self, index: usize) {
        let spawn = &self.spawns[index];
        let lying = Lying {
            position: spawn.position,
            stack: ItemStack {
                item: spawn.item,
                count: 1,
            },
            owner: None,
            public_at: 0,
            gone_at: None,
            spawn: Some(index),
        };
        self.lay(lying);
    }

    /// Stage 8: each player's inventory if it changed, and what changed on the ground around them.
    pub(super) fn stage_item_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            if std::mem::take(&mut player.inventory_dirty) {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Inventory {
                        items: player.inventory.items(),
                    },
                });
            }
            if std::mem::take(&mut player.worn_dirty) {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Equipment {
                        items: player.worn.items(),
                    },
                });
            }
            let seen: BTreeMap<u32, &Lying> = self
                .ground
                .iter()
                .filter(|(id, l)| {
                    let known = player.ground_known.contains_key(id);
                    let change = visibility_change(known, player.pos, l.position);
                    l.visible_to(player, self.tick)
                        && (change == Change::Enter || (known && change != Change::Leave))
                })
                .map(|(&id, l)| (id, l))
                .collect();
            let added: Vec<GroundItem> = seen
                .iter()
                .filter(|(id, l)| player.ground_known.get(id) != Some(&l.stack.count))
                .map(|(&id, l)| GroundItem {
                    id,
                    position: l.position,
                    item: l.stack.item,
                    count: l.stack.count,
                })
                .collect();
            let removed: Vec<u32> = player
                .ground_known
                .keys()
                .filter(|id| !seen.contains_key(id))
                .copied()
                .collect();
            if added.is_empty() && removed.is_empty() {
                continue;
            }
            player.ground_known = seen.iter().map(|(&id, l)| (id, l.stack.count)).collect();
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GroundItems { added, removed },
            });
        }
    }
}
