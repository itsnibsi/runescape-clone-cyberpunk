//! Developer commands for playing things through: finding names, resets, savestates, fighting and the world around
//! you. Dev server only (`World::command` refuses everything else). Anything that makes or unmakes items is audited
//! as `command`.

use super::combat::Creature;
use super::devtools::valid_mark;
use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use crate::persist::snapshot::{CURRENT_SCHEMA, CharacterSnapshot};
use shared::collision::CollisionFlags;
use shared::equipment::GearSlot;
use shared::implant::{CHARGE_MAX, ImplantSlot};
use shared::inventory::{BANK_SLOTS, Container, INVENTORY_SLOTS, SlotItem};
use shared::skills::Skill;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Most names of one kind `::find` lists.
const MOST_FOUND: usize = 25;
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
        if self
            .collision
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
        holds("inventory", &to.inventory, INVENTORY_SLOTS)?;
        holds("gear", &to.worn, GearSlot::ALL.len())?;
        holds("bank", &to.bank, BANK_SLOTS)?;
        holds("implants", &to.implants, ImplantSlot::ALL.len())?;
        let was = save_of(player).snapshot;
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
        if to.position == was.position {
            self.end_talk(id);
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
        player.work = None;
        player.busy = 0;
        player.bank_open = false;
        player.shop = None;
        player.station = None;
        player.inventory = Container::from_items(INVENTORY_SLOTS, &to.inventory);
        player.worn = Container::from_items(GearSlot::ALL.len(), &to.worn);
        player.bank = Container::from_items(BANK_SLOTS, &to.bank);
        player.implants = Container::from_items(ImplantSlot::ALL.len(), &to.implants);
        player.inventory_dirty = true;
        player.worn_dirty = true;
        player.bank_dirty = true;
        player.implants_dirty = true;
        player.cache = to.cache.clone();
        player.cache_dirty = true;
        player.lost = to.lost.clone();
        player.lost_told = Vec::new();
        player.charge = to.charge.min(CHARGE_MAX);
        player.charge_sent = None;
        player.run_energy = to.run_energy.min(shared::constants::RUN_ENERGY_MAX);
        player.sent_energy = None;
        player.known_stops = match &to.known_stops {
            Some(known) => known.iter().copied().collect(),
            None => all_stops,
        };
        player.vars = to.vars.iter().copied().collect();
        player.vars_dirty = synced.into_iter().collect();
        player.skills = Skill::ALL.map(Skill::start_xp);
        for &(index, xp) in &to.skills {
            if let Some(held) = player.skills.get_mut(usize::from(index)) {
                *held = xp;
            }
        }
        player.skills_dirty = true;
        let max = World::max_health_of(player);
        player.creature = Creature {
            health: to.health.map_or(max, |h| h.clamp(1, max)),
            ..Creature::default()
        };
        player.adrenaline = 0;
        player.queued = None;
        player.armed = None;
        player.queued_sent = None;
        player.cooldowns.clear();
        player.waits_dirty = true;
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
        let now = save_of(player).snapshot;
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
            to.health = None;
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
            to.run_energy = shared::constants::RUN_ENERGY_MAX;
            to.charge = CHARGE_MAX;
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
        let now = save_of(player).snapshot;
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
}
