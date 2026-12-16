//! Developer commands for playing things through: finding names, resets, savestates, fighting and the world around
//! you. Dev server only (`World::command` refuses everything else). Anything that makes or unmakes items is audited
//! as `command`.

use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World};

/// Most names of one kind `::find` lists.
const MOST_FOUND: usize = 25;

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
}
