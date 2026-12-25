//! Developer commands for playing things through: finding names, resets, savestates, fighting and the world around
//! you. Dev server only (`World::command` refuses everything else). Anything that makes or unmakes items is audited
//! as `command`.

use super::combat::Creature;
use super::devtools::valid_mark;
use super::interaction::Target;
use super::interest::chebyshev;
use super::items::tell;
use super::player::PlayerId;
use super::save::snapshot_of;
use super::{Outbound, Rng, World, save_of};
use crate::persist::AuditEntry;
use crate::persist::snapshot::{CURRENT_SCHEMA, CharacterSnapshot};
use shared::collision::CollisionFlags;
use shared::coords::TileCoord;
use shared::inventory::{Container, SlotItem};
use shared::protocol::HitKind;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Most names of one kind `::find` lists.
const MOST_FOUND: usize = 25;
/// Most kills `::drops` rolls at once.
const MOST_ROLLS: u32 = 100_000;
/// The savestate every `::reset` and `::load` leaves behind.
const UNDO: &str = "undo";

/// How much of each item a character owns, wherever it is.
fn owned(snap: &CharacterSnapshot) -> BTreeMap<u32, i64> {
    let mut all: BTreeMap<u32, i64> = BTreeMap::new();
    let slots = [&snap.inventory, &snap.worn, &snap.bank, &snap.implants];
    let held = slots.into_iter().flatten().map(|s| (s.item, s.count));
    let cached = snap
        .cache
        .iter()
        .flat_map(|c| &c.items)
        .map(|s| (s.item, s.count));
    let lost = snap.lost.iter().map(|s| (s.item, s.count));
    for (item, count) in held.chain(cached).chain(lost) {
        *all.entry(item).or_default() += i64::from(count);
    }
    all
}

impl World {
    pub(super) fn dev_tell(&self, id: PlayerId, text: impl Into<String>, out: &mut Vec<Outbound>) {
        if let Some(player) = self.players.get(&id) {
            tell(player, text.into(), out);
        }
    }

    /// `::find <word>`: the item, creature, var and place names that hold the word.
    pub(super) fn find_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(word) = words.next().map(str::to_lowercase) else {
            return self.dev_tell(id, "Usage: ::find <word>", out);
        };
        let marks = self.marks.keys().map(String::as_str);
        let kinds: [(&str, Vec<&str>); 4] = [
            (
                "Items",
                self.item_info.values().map(|i| i.name.as_str()).collect(),
            ),
            (
                "Creatures",
                self.bestiary.keys().map(String::as_str).collect(),
            ),
            (
                "Vars",
                self.var_info.values().map(|v| v.name.as_str()).collect(),
            ),
            ("Places", marks.chain(shared::anchors::names()).collect()),
        ];
        let mut lines = Vec::new();
        for (kind, mut names) in kinds {
            names.retain(|n| n.contains(&word));
            names.sort_unstable();
            names.dedup();
            if names.is_empty() {
                continue;
            }
            let more = names.len().saturating_sub(MOST_FOUND);
            names.truncate(MOST_FOUND);
            let tail = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            lines.push(format!("{kind}: {}{tail}", names.join(", ")));
        }
        if lines.is_empty() {
            lines.push("Nothing is called that.".to_string());
        }
        for line in lines {
            self.dev_tell(id, line, out);
        }
    }

    /// Make `id`'s character be `to`, whatever they were in the middle of. All of it happens or, with a reason, none.
    fn become_character(
        &mut self,
        id: PlayerId,
        to: &CharacterSnapshot,
        out: &mut Vec<Outbound>,
    ) -> Result<(), String> {
        let Some(player) = self.players.get(&id) else {
            return Ok(());
        };
        if player.riding {
            return Err("you are on the Line; wait until you are off it".into());
        }
        let stage = self.stage_for(&to.vars.iter().copied().collect());
        if stage
            .map
            .as_deref()
            .unwrap_or(&self.collision)
            .get(to.position)
            .contains(CollisionFlags::BLOCKED)
        {
            return Err("nobody can stand where it was saved".into());
        }
        let holds = |what: &str, items: &[SlotItem], size: usize| {
            // A container drops what does not fit it, which here would be items lost without a word.
            if Container::from_items(size, items).items().len() == items.len() {
                Ok(())
            } else {
                Err(format!(
                    "its {what} has a slot that is empty, doubled or out of range"
                ))
            }
        };
        holds("inventory", &to.inventory, self.layout.inventory)?;
        holds("gear", &to.worn, self.layout.equipment.slot_count())?;
        holds("bank", &to.bank, self.layout.bank)?;
        // What an old savestate had fitted is worn gear now (see joining): where each would go, worked out
        // before the player is borrowed.
        let fitted: Vec<(u32, u32, Option<usize>, bool)> = to
            .implants
            .iter()
            .map(|s| {
                let info = self.item_info.get(&s.item);
                (
                    s.item,
                    s.count,
                    info.and_then(|i| i.wear),
                    info.is_some_and(|i| i.stackable),
                )
            })
            .collect();
        let was = snapshot_of(player);
        let (had, has) = (owned(&was), owned(to));
        if let Some(item) = has.keys().find(|i| !self.item_info.contains_key(i)) {
            return Err(format!("there is no item {item} any more"));
        }
        let items: BTreeSet<u32> = had.keys().chain(has.keys()).copied().collect();
        let audit: Vec<AuditEntry> = items
            .into_iter()
            .filter_map(|item| {
                let count = has.get(&item).unwrap_or(&0) - had.get(&item).unwrap_or(&0);
                (count != 0).then_some(AuditEntry {
                    tick: self.tick,
                    character_id: Some(player.character_id),
                    item,
                    count,
                    reason: "command",
                })
            })
            .collect();

        self.cancel_jump(id, out);
        self.end_work(id, "moved");
        if to.position == was.position {
            self.end_talk(id, "moved");
        } else {
            self.move_player(id, to.position, out);
        }
        for npc in self.npcs.values_mut() {
            if npc.creature.target == Some(id.0) {
                npc.creature.target = None;
            }
        }
        let synced: Vec<u32> = self.synced_vars().collect();
        let all_stops: BTreeSet<u32> = self.stops.iter().map(|s| s.object).collect();
        let Some(player) = self.players.get_mut(&id) else {
            return Ok(());
        };
        player.path.clear();
        player.pending = None;
        player.chasing = None;
        player.busy = 0;
        player.bank_open = false;
        player.shop = None;
        player.exchange_open = false;
        player.station = None;
        player.inventory = Container::from_items(self.layout.inventory, &to.inventory);
        player.worn = Container::from_items(self.layout.equipment.slot_count(), &to.worn);
        player.bank = Container::from_items(self.layout.bank, &to.bank);
        for (item, count, slot, stackable) in fitted {
            let free = slot.filter(|s| player.worn.get(*s).is_none());
            let placed = match free {
                Some(s) => player
                    .worn
                    .put(s, shared::inventory::ItemStack { item, count }),
                None => {
                    player.inventory.add(item, count, stackable)
                        || player.bank.add(item, count, true)
                }
            };
            if !placed {
                tracing::warn!(
                    item,
                    "a fitted implant from an old savestate had nowhere to go"
                );
            }
        }
        player.inventory_dirty = true;
        player.worn_dirty = true;
        player.bank_dirty = true;
        player.cache = to.cache.clone();
        player.cache_dirty = true;
        player.lost = to.lost.clone();
        player.lost_told = Vec::new();
        player.known_stops = match &to.known_stops {
            Some(known) => known.iter().copied().collect(),
            None => all_stops,
        };
        player.vars = to.vars.iter().copied().collect();
        player.stage = stage;
        player.vars_dirty = synced.into_iter().collect();
        player.skills = self.stats.start_xp_all();
        for &(index, xp) in &to.skills {
            if let Some(held) = player.skills.get_mut(usize::from(index)) {
                *held = xp.min(shared::xp::MAX_XP);
            }
        }
        player.skills_dirty = true;
        let max = World::max_health_of(player);
        player.creature = Creature {
            health: super::combat::hit_points(&to.pools).map_or(max, |h| h.clamp(1, max)),
            ..Creature::default()
        };
        let mut save = save_of(player);
        save.audit = audit;
        self.saves.push(save);
        self.tell_health(id.0);
        Ok(())
    }

    /// `::reset skills | items | quests | all`.
    pub(super) fn reset_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let now = snapshot_of(player);
        let mut to = now.clone();
        let scope = words.next().unwrap_or("");
        let (skills, items, quests) = match scope {
            "skills" => (true, false, false),
            "items" => (false, true, false),
            "quests" => (false, false, true),
            "all" => (true, true, true),
            _ => {
                return self.dev_tell(id, "Usage: ::reset skills | items | quests | all", out);
            }
        };
        if skills {
            to.skills.clear();
            to.pools.clear();
        }
        if items {
            to.inventory.clear();
            to.worn.clear();
            to.bank.clear();
            to.implants.clear();
            to.cache = None;
            to.lost.clear();
        }
        if quests {
            to.vars.clear();
        }
        if scope == "all" {
            to.position = self.cfg.spawn;
            to.known_stops = Some(Vec::new());
        }
        let text = self
            .write_state(UNDO, &now)
            .and_then(|()| self.become_character(id, &to, out))
            .map_or_else(
                |why| format!("Could not reset: {why}."),
                |()| format!("Reset {scope}. ::load undo takes it back."),
            );
        self.dev_tell(id, text, out);
    }

    /// Beside the bookmarks, if this server keeps those in a file.
    fn states_dir(&self) -> Option<PathBuf> {
        let marks = self.cfg.marks_file.as_ref()?;
        Some(marks.parent()?.join("states"))
    }

    fn write_state(&mut self, name: &str, snap: &CharacterSnapshot) -> Result<(), String> {
        let text = format!(
            r#"{{"schema":{CURRENT_SCHEMA},"character":{}}}"#,
            snap.to_json()
        );
        let Some(dir) = self.states_dir() else {
            self.dev_states.insert(name.to_string(), text);
            return Ok(());
        };
        // Written aside and moved into place, so that a failure leaves the old one whole.
        let aside = dir.join(format!("{name}.json.tmp"));
        std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&aside, text))
            .and_then(|()| std::fs::rename(&aside, dir.join(format!("{name}.json"))))
            .map_err(|e| format!("could not write the savestate: {e}"))
    }

    /// `Ok(None)` if there is no savestate of that name.
    fn read_state(&self, name: &str) -> Result<Option<CharacterSnapshot>, String> {
        let text = match self.states_dir() {
            None => match self.dev_states.get(name) {
                Some(text) => text.clone(),
                None => return Ok(None),
            },
            Some(dir) => match std::fs::read_to_string(dir.join(format!("{name}.json"))) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(e.to_string()),
            },
        };
        let file: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let schema = file["schema"].as_u64().and_then(|n| u32::try_from(n).ok());
        let schema = schema.ok_or("it does not say its schema")?;
        CharacterSnapshot::from_stored(schema, &file["character"].to_string())
            .map(Some)
            .map_err(|e| e.to_string())
    }

    fn state_names(&self) -> Vec<String> {
        let mut names: Vec<String> = match self.states_dir() {
            None => self.dev_states.keys().cloned().collect(),
            Some(dir) => std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|f| Some(f.file_name().to_str()?.strip_suffix(".json")?.to_string()))
                .collect(),
        };
        names.sort();
        names
    }

    /// `::save <name>`, `::load <name>`, `::saves`.
    pub(super) fn state_command<'a>(
        &mut self,
        id: PlayerId,
        command: &str,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let now = snapshot_of(player);
        let name = words.next().filter(|n| valid_mark(n));
        let text = match (command, name) {
            ("::saves", _) => {
                let names = self.state_names();
                if names.is_empty() {
                    "No savestates yet. ::save <name> makes one.".to_string()
                } else {
                    format!("Savestates: {}", names.join(", "))
                }
            }
            ("::save", Some(name)) => match self.write_state(name, &now) {
                Ok(()) => format!("Saved {name}. ::load {name} comes back to this."),
                Err(why) => format!("{why}."),
            },
            ("::load", Some(name)) => match self.read_state(name) {
                Ok(None) => format!("No savestate called {name}."),
                Err(why) => format!("Could not load {name}: {why}."),
                Ok(Some(mut to)) => {
                    // The windows are where they are now, whenever this was saved.
                    to.layout.clone_from(&now.layout);
                    // Undo is written only once the load has worked, so a refused one does not overwrite it.
                    match self.become_character(id, &to, out) {
                        Err(why) => format!("Could not load {name}: {why}."),
                        Ok(()) => match self.write_state(UNDO, &now) {
                            Ok(()) => format!("Loaded {name}. ::load undo takes it back."),
                            Err(why) => format!("Loaded {name}, but there is no undo: {why}."),
                        },
                    }
                }
            },
            _ => format!("Usage: {command} <name> (lowercase letters, digits, _ or -, up to 24)"),
        };
        self.dev_tell(id, text, out);
    }

    /// `::god`: take no damage, until you log out.
    pub(super) fn god_command(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        player.god = !player.god;
        let state = if player.god { "on" } else { "off" };
        tell(player, format!("God mode is {state}."), out);
    }

    /// `::kill`: what you are fighting, or walking over to, takes the rest of its health from you. The ordinary way
    /// down, so there is XP, a drop and a respawn.
    pub(super) fn kill_command(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let walking_to = player.pending.and_then(|a| match a.target {
            Target::Npc(npc) => Some(npc),
            _ => None,
        });
        let target = player.creature.target.or(walking_to).filter(|t| {
            let npc = self.npcs.get(t);
            npc.is_some_and(|n| n.scene.life.fight.is_some())
        });
        let Some(target) = target else {
            return self.dev_tell(id, "Attack something first.", out);
        };
        let Some(npc) = self.npcs.get_mut(&target) else {
            return;
        };
        let left = npc.creature.health;
        self.hurt(id.0, target, left, HitKind::Hit);
    }

    /// `::drops <creature> [kills]`: what that many kills would leave, as rates. Nothing is made, and the rolls are
    /// its own, so the world's stay where they were.
    pub(super) fn drops_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let usage = "Usage: ::drops <creature> [kills]";
        let Some(name) = words.next() else {
            return self.dev_tell(id, usage, out);
        };
        let kills = match words.next().map(str::parse::<u32>) {
            None => 1000,
            Some(Ok(n)) if n > 0 => n.min(MOST_ROLLS),
            Some(_) => return self.dev_tell(id, usage, out),
        };
        let Some(npc) = self.bestiary.get(name) else {
            return self.dev_tell(id, format!("No such creature: {name}"), out);
        };
        let Some(fight) = npc.life.fight.clone() else {
            return self.dev_tell(id, format!("{name} does not fight."), out);
        };
        // Item -> (kills that left any, how many in all).
        let mut seen: BTreeMap<u32, (u32, u64)> = BTreeMap::new();
        let mut rng = Rng(u64::from(kills));
        for _ in 0..kills {
            let mut this: BTreeMap<u32, u64> = BTreeMap::new();
            for stack in Self::roll_drops_with(&mut rng, &fight) {
                *this.entry(stack.item).or_default() += u64::from(stack.count);
            }
            for (item, count) in this {
                let line = seen.entry(item).or_default();
                line.0 += 1;
                line.1 += count;
            }
        }
        let mut lines: Vec<(u32, String)> = seen
            .into_iter()
            .map(|(item, (times, total))| {
                let name = self.item_info.get(&item).map_or("?", |i| i.name.as_str());
                let percent = f64::from(times) * 100.0 / f64::from(kills);
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "dev report of drop totals; a rounding error past 2^52 is irrelevant"
                )]
                let each = total as f64 / f64::from(times);
                (
                    times,
                    format!("{name}: {percent:.1}% of kills, {each:.1} at a time"),
                )
            })
            .collect();
        lines.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        self.dev_tell(id, format!("{name}, {kills} kills:"), out);
        if lines.is_empty() {
            self.dev_tell(id, "Nothing at all.", out);
        }
        for (_, line) in lines {
            self.dev_tell(id, line, out);
        }
    }

    /// `::goto <name>`: stand beside the nearest creature or person whose name holds the word.
    pub(super) fn goto_command<'a>(
        &mut self,
        id: PlayerId,
        words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let words: Vec<&str> = words.collect();
        let numbers: Vec<i32> = words.iter().filter_map(|w| w.parse().ok()).collect();
        if let (true, &[x, y, ref level @ ..]) = (numbers.len() == words.len(), &numbers[..]) {
            let plane = level.first().and_then(|l| i16::try_from(*l).ok());
            let at = TileCoord::new(x, y, plane.unwrap_or(0));
            if !self.move_player(id, at, out) {
                self.stand_beside(id, (at, 1, 1), &format!("{x}, {y}"), out);
            }
            return;
        }
        let word = words.join("_").to_lowercase();
        if word.is_empty() {
            return self.dev_tell(
                id,
                "Usage: ::goto <creature or person>, or ::goto <x> <y> [level]",
                out,
            );
        }
        let Some(here) = self.players.get(&id).map(|p| p.pos) else {
            return;
        };
        // A whole key is that one and no other: `::goto coke_cat`.
        let exact = self.bestiary.contains_key(&word);
        let kinds: BTreeSet<u32> = self
            .bestiary
            .iter()
            .filter(|(key, _)| {
                if exact {
                    **key == word
                } else {
                    key.contains(&word)
                }
            })
            .map(|(_, n)| n.npc)
            .collect();
        let nearest = self
            .npcs
            .iter()
            .filter(|(_, n)| {
                kinds.contains(&n.scene.npc)
                    || !exact
                        && n.scene
                            .name
                            .to_lowercase()
                            .replace(' ', "_")
                            .contains(&word)
            })
            .min_by_key(|(npc, n)| (n.pos.plane != here.plane, chebyshev(here, n.pos), **npc))
            .map(|(_, n)| (n.footprint(), n.scene.name.clone()));
        let Some((body, name)) = nearest else {
            return self.dev_tell(id, format!("Nobody called {word} is about."), out);
        };
        let at = TileCoord::new(body.x, body.y, body.plane);
        self.stand_beside(id, (at, body.width, body.length), &name, out);
    }

    /// Move to the nearest free tile around something `width` by `length` tiles, and say so.
    fn stand_beside(
        &mut self,
        id: PlayerId,
        (at, width, length): (TileCoord, i32, i32),
        name: &str,
        out: &mut Vec<Outbound>,
    ) {
        for ring in 1..=4 {
            for y in at.y - ring..at.y + length + ring {
                for x in at.x - ring..at.x + width + ring {
                    let inside =
                        (at.x..at.x + width).contains(&x) && (at.y..at.y + length).contains(&y);
                    if !inside && self.move_player(id, TileCoord::new(x, y, at.plane), out) {
                        return self.dev_tell(id, format!("You are beside {name}."), out);
                    }
                }
            }
        }
        self.dev_tell(id, format!("There is nowhere to stand near {name}."), out);
    }

    /// `::bank`: the bank, wherever you are.
    pub(super) fn bank_command(&mut self, id: PlayerId) {
        if let Some(player) = self.players.get_mut(&id) {
            player.bank_open = true;
            player.bank_told_open = false;
        }
    }

    /// `::stops`: know every Line stop.
    pub(super) fn stops_command(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let all: BTreeSet<u32> = self.stops.iter().map(|s| s.object).collect();
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let text = format!("You know all {} Line stops.", all.len());
        player.known_stops.extend(all);
        tell(player, text, out);
        self.saves.push(save_of(player));
    }

    /// `::respawn`: everything dead or picked up is back this tick.
    pub(super) fn respawn_command(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let tick = self.tick;
        for dead in &mut self.respawning {
            dead.at = tick;
        }
        let mut items = 0;
        for spawn in &mut self.spawns {
            if let Some(back) = &mut spawn.back_at {
                *back = tick;
                items += 1;
            }
        }
        let text = format!("Back: {} creatures, {items} items.", self.respawning.len());
        self.dev_tell(id, text, out);
    }
}
