//! Developer commands for looking at things: harmless splats, health, effects, bookmarks and `::help`. Dev server only
//! (`World::command` refuses everything else), and none of it touches a save: a splat is an event with no damage
//! behind it, health stays within 1 and the maximum, and bookmarks live in a file beside the database.

use super::combat::Event;
use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World};
use shared::commands::COMMANDS;
use shared::coords::TileCoord;
use shared::protocol::{Effect, HitKind};
use std::collections::BTreeMap;
use std::path::Path;

/// Longest effect asked for, in seconds.
const MOST_SECONDS: u32 = 600;
/// Most bookmarks kept, so a typo in a loop cannot fill the disk.
const MOST_MARKS: usize = 100;

/// A bookmark name: lowercase letters, digits, `_` or `-`, 1 to 24 characters.
pub(super) fn valid_mark(name: &str) -> bool {
    (1..=24).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// Read `marks.toml`: `[marks]` with `name = [x, y, level]`. Missing or broken files give none (a dev file, never fatal).
pub(super) fn read_marks(path: &Path) -> BTreeMap<String, TileCoord> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let Ok(root) = toml::from_str::<toml::Table>(&text) else {
        return BTreeMap::new();
    };
    let mut marks = BTreeMap::new();
    if let Some(toml::Value::Table(table)) = root.get("marks") {
        for (name, value) in table {
            let nums: Vec<i64> = value
                .as_array()
                .map(|a| a.iter().filter_map(toml::Value::as_integer).collect())
                .unwrap_or_default();
            if let [x, y, level] = nums[..]
                && valid_mark(name)
                && let (Ok(x), Ok(y), Ok(level)) =
                    (i32::try_from(x), i32::try_from(y), i16::try_from(level))
            {
                marks.insert(name.clone(), TileCoord::new(x, y, level));
            }
        }
    }
    marks
}

fn write_marks(path: &Path, marks: &BTreeMap<String, TileCoord>) {
    let mut text =
        String::from("# Written by ::mark. Developer bookmarks: name = [x, y, level].\n[marks]\n");
    for (name, at) in marks {
        text.push_str(&format!("{name} = [{}, {}, {}]\n", at.x, at.y, at.plane));
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(path, text) {
        tracing::warn!(error = %e, file = %path.display(), "could not write the bookmarks");
    }
}

fn hit_kind(word: &str) -> Option<HitKind> {
    Some(match word {
        "hit" => HitKind::Hit,
        "miss" => HitKind::Miss,
        "guarded" => HitKind::Guarded,
        "sure" => HitKind::Sure,
        "overtime" => HitKind::OverTime,
        _ => return None,
    })
}

fn effect_named(word: &str) -> Option<Effect> {
    Some(match word {
        "bleeding" => Effect::Bleeding,
        "stunned" => Effect::Stunned,
        "guarding" => Effect::Guarding,
        _ => return None,
    })
}

impl World {
    /// Whom a look-at-it command acts on: what the player is fighting, else the player.
    fn dev_subject(&self, id: PlayerId) -> u32 {
        self.players
            .get(&id)
            .and_then(|p| p.creature.target)
            .filter(|t| self.creature(*t).is_some())
            .unwrap_or(id.0)
    }

    /// `::hit <kind> [n]`: a splat of that kind on your target or you, with no damage behind it.
    pub(super) fn hit_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let usage = "Usage: ::hit <hit|miss|guarded|sure|overtime> [n]";
        let kind = words.next().and_then(hit_kind);
        let damage = match words.next().map(str::parse::<u32>) {
            None => Some(if kind == Some(HitKind::Miss) { 0 } else { 5 }),
            Some(Ok(n)) if n <= 9_999 => Some(n),
            Some(_) => None,
        };
        let (Some(kind), Some(damage)) = (kind, damage) else {
            if let Some(player) = self.players.get(&id) {
                tell(player, usage, out);
            }
            return;
        };
        let target = self.dev_subject(id);
        self.combat_events.push(Event::Hit {
            attacker: id.0,
            target,
            damage: if kind == HitKind::Miss { 0 } else { damage },
            kind,
        });
    }

    /// `::hurt <n>` loses health (never to 0: use `::die`), `::heal <n|full>` gains it.
    pub(super) fn health_command<'a>(
        &mut self,
        id: PlayerId,
        hurt: bool,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let word = words.next();
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let max = Self::max_health_of(player);
        let amount = match word {
            Some("full") if !hurt => Some(max),
            Some(w) => w.parse::<u32>().ok(),
            None => None,
        };
        let Some(amount) = amount else {
            let usage = if hurt {
                "Usage: ::hurt <n>"
            } else {
                "Usage: ::heal <n|full>"
            };
            return tell(player, usage, out);
        };
        let now = player.creature.health;
        player.creature.health = if hurt {
            now.saturating_sub(amount).max(1)
        } else {
            now.saturating_add(amount).min(max)
        };
        self.tell_health(id.0);
    }

    /// `::effect <bleeding|stunned|guarding> [seconds]` shows an effect on your target or you. Only shown: nothing is applied.
    pub(super) fn effect_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let effect = words.next().and_then(effect_named);
        let seconds = match words.next().map(str::parse::<u32>) {
            None => Some(6),
            Some(Ok(n)) if (1..=MOST_SECONDS).contains(&n) => Some(n),
            Some(_) => None,
        };
        let (Some(effect), Some(seconds)) = (effect, seconds) else {
            if let Some(player) = self.players.get(&id) {
                tell(
                    player,
                    "Usage: ::effect <bleeding|stunned|guarding> [seconds]",
                    out,
                );
            }
            return;
        };
        let entity = self.dev_subject(id);
        self.combat_events.push(Event::Effect {
            entity,
            effect,
            ticks: seconds * 10,
        });
    }

    /// `::mark <name>`, `::marks`, `::unmark <name>`.
    pub(super) fn mark_command<'a>(
        &mut self,
        id: PlayerId,
        command: &str,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let pos = player.pos;
        let name = words.next();
        let reply = match (command, name) {
            ("::marks", _) => {
                if self.marks.is_empty() {
                    "No marks yet. ::mark <name> saves where you stand.".to_string()
                } else {
                    let list: Vec<String> = self
                        .marks
                        .iter()
                        .map(|(n, at)| format!("{n} ({}, {}, {})", at.x, at.y, at.plane))
                        .collect();
                    format!("Marks: {}", list.join(", "))
                }
            }
            ("::mark", Some(n)) if valid_mark(n) => {
                if !self.marks.contains_key(n) && self.marks.len() >= MOST_MARKS {
                    "Too many marks: ::unmark some.".to_string()
                } else {
                    self.marks.insert(n.to_string(), pos);
                    self.save_marks();
                    format!("Marked {n} at {}, {}, {}.", pos.x, pos.y, pos.plane)
                }
            }
            ("::mark", _) => {
                "Usage: ::mark <name> (lowercase letters, digits, _ or -, up to 24)".to_string()
            }
            ("::unmark", Some(n)) => {
                if self.marks.remove(n).is_some() {
                    self.save_marks();
                    format!("Removed {n}.")
                } else {
                    format!("No such mark: {n}")
                }
            }
            _ => "Usage: ::unmark <name>".to_string(),
        };
        if let Some(player) = self.players.get(&id) {
            tell(player, reply, out);
        }
    }

    fn save_marks(&self) {
        if let Some(path) = &self.cfg.marks_file {
            write_marks(path, &self.marks);
        }
    }

    /// `::help [word]`: every command, or the ones whose name or text holds `word`. Built from `COMMANDS`.
    pub(super) fn help_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let word = words.next();
        let mut any = false;
        for (name, args, what) in COMMANDS {
            if word.is_some_and(|w| {
                let w = w.trim_start_matches("::");
                !name.contains(w) && !what.contains(w)
            }) {
                continue;
            }
            any = true;
            tell(player, format!("{name} {args}: {what}"), out);
        }
        if !any {
            tell(player, "No command matches that.", out);
        }
    }
}
