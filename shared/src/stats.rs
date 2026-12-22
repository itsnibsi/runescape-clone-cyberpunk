//! Stats: everything that levels. They are declared in `content/data/core/stats.toml`; the engine keeps experience per
//! stat and derives the level (`xp`). A [`StatId`] is a stat's place in that declaration, in the order of their `order`
//! field, so it is the same in the table, the save and the protocol.
//!
//! The associated constants below name the stats that Rust combat and skill code still reads. They go when those rules
//! become scripts (`docs/plans/2026-12-21-rework.md`, cuts 4 and 5); until then [`StatTable::new`] refuses content that
//! does not declare each of them where the constant says.

use crate::content::{DataValue, Defs, StatDef};

/// A stat's place in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StatId(pub u8);

impl StatId {
    pub const SALVAGING: StatId = StatId(0);
    pub const FABRICATION: StatId = StatId(1);
    pub const FISHING: StatId = StatId(2);
    pub const COOKING: StatId = StatId(3);
    pub const ATTACK: StatId = StatId(4);
    pub const STRENGTH: StatId = StatId(5);
    pub const DEFENCE: StatId = StatId(6);
    pub const CONSTITUTION: StatId = StatId(7);
    pub const RANGED: StatId = StatId(8);

    /// Where it sits in a character's list of XP.
    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// The declared stats, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatTable {
    /// Full keys (`stat.fishing`) with their definitions.
    stats: Vec<(String, StatDef)>,
}

impl StatTable {
    /// Whether a character levelled by one table can go on with the other: the same stats in the same places. Names and
    /// free fields may differ.
    pub fn fits(&self, other: &StatTable) -> bool {
        let shape = |table: &StatTable| -> Vec<(String, u8, u8, bool)> {
            let stats = table.stats.iter();
            stats
                .map(|(key, s)| (key.clone(), s.order, s.start_level, s.pool))
                .collect()
        };
        shape(self) == shape(other)
    }
}

/// The shipped stats.
impl Default for StatTable {
    fn default() -> StatTable {
        StatTable::shipped()
    }
}

impl StatTable {
    /// The stats the game ships with, read from `content/data/core/stats.toml` at build time: for a world built
    /// without content (tests, the simulation), so the table has one source.
    pub fn shipped() -> StatTable {
        #[derive(serde::Deserialize)]
        struct File {
            stat: std::collections::BTreeMap<String, StatDef>,
        }
        let text = include_str!("../../content/data/core/stats.toml");
        let named = toml::from_str::<File>(text)
            .map(|f| f.stat)
            .unwrap_or_default();
        let defs = Defs {
            stats: named
                .into_iter()
                .map(|(name, def)| (format!("stat.{name}"), def))
                .collect(),
            ..Defs::default()
        };
        // A broken shipped file is `content-check`'s to report; here it is an empty table.
        StatTable::new(&defs).unwrap_or(StatTable { stats: Vec::new() })
    }

    /// The stats of `defs` in the order of their ids. Fails when there are too many for a byte, or when one the engine
    /// still reads by name is missing or out of place.
    pub fn new(defs: &Defs) -> Result<StatTable, String> {
        let mut stats: Vec<(u8, String, StatDef)> = defs
            .stats
            .iter()
            .map(|(key, def)| (def.order, key.clone(), def.clone()))
            .collect();
        stats.sort_by_key(|(order, ..)| *order);
        if let Some(pair) = stats.windows(2).find(|w| w[0].0 == w[1].0) {
            return Err(format!(
                "{} and {} share order {}",
                pair[0].1, pair[1].1, pair[0].0
            ));
        }
        if stats.len() > usize::from(u8::MAX) {
            return Err(format!("{} stats: at most {}", stats.len(), u8::MAX));
        }
        let table = StatTable {
            stats: stats.into_iter().map(|(_, k, d)| (k, d)).collect(),
        };
        for (id, short) in [
            (StatId::SALVAGING, "salvaging"),
            (StatId::FABRICATION, "fabrication"),
            (StatId::FISHING, "fishing"),
            (StatId::COOKING, "cooking"),
            (StatId::ATTACK, "attack"),
            (StatId::STRENGTH, "strength"),
            (StatId::DEFENCE, "defence"),
            (StatId::CONSTITUTION, "constitution"),
            (StatId::RANGED, "ranged"),
        ] {
            if table.id_named(short) != Some(id) {
                return Err(format!(
                    "stat.{short} must be declared as stat number {} (the engine still reads it by place)",
                    id.index()
                ));
            }
        }
        Ok(table)
    }

    pub fn len(&self) -> usize {
        self.stats.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stats.is_empty()
    }

    /// Every stat, in order.
    pub fn ids(&self) -> impl Iterator<Item = StatId> + use<> {
        // `new` keeps the count within a byte.
        let count = u8::try_from(self.stats.len()).unwrap_or(u8::MAX);
        (0..count).map(StatId)
    }

    /// From the full key (`stat.fishing`).
    pub fn id(&self, key: &str) -> Option<StatId> {
        let at = self.stats.iter().position(|(k, _)| k == key)?;
        u8::try_from(at).ok().map(StatId)
    }

    /// From the short name content and commands use (`fishing`).
    pub fn id_named(&self, short: &str) -> Option<StatId> {
        let at = self
            .stats
            .iter()
            .position(|(k, _)| k.strip_prefix("stat.") == Some(short))?;
        u8::try_from(at).ok().map(StatId)
    }

    pub fn key(&self, id: StatId) -> Option<&str> {
        self.stats.get(id.index()).map(|(k, _)| k.as_str())
    }

    pub fn def(&self, id: StatId) -> Option<&StatDef> {
        self.stats.get(id.index()).map(|(_, d)| d)
    }

    /// As the player reads it.
    pub fn name(&self, id: StatId) -> &str {
        self.def(id).map_or("?", |d| d.name.as_str())
    }

    /// The XP a new character has.
    pub fn start_xp(&self, id: StatId) -> u32 {
        self.def(id)
            .map_or(0, |d| crate::xp::xp_for_level(d.start_level))
    }

    /// The XP of a new character in every stat.
    pub fn start_xp_all(&self) -> Vec<u32> {
        self.ids().map(|id| self.start_xp(id)).collect()
    }

    /// A whole number of the stat's `data` table.
    pub fn data_int(&self, id: StatId, field: &str) -> Option<i64> {
        match self.def(id)?.data.get(field)? {
            DataValue::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// A text of the stat's `data` table.
    pub fn data_text(&self, id: StatId, field: &str) -> Option<&str> {
        match self.def(id)?.data.get(field)? {
            DataValue::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Beats one turn of this stat's work takes (a swing, a cast, one thing made); 0 for stats that don't work in
    /// turns. The server waits this long and the Simulation Lab divides by it.
    pub fn turn_beats(&self, id: StatId) -> u64 {
        self.data_int(id, "turn_beats")
            .and_then(|n| u64::try_from(n).ok())
            .unwrap_or(0)
    }

    /// What a level-up says this stat's new things are for (`you can now <verb> ...`).
    pub fn unlock_verb(&self, id: StatId) -> &str {
        self.data_text(id, "verb").unwrap_or("use")
    }

    /// Whether what a level opens is named with an article (`a knife`) rather than bare.
    pub fn unlocks_counted(&self, id: StatId) -> bool {
        matches!(
            self.def(id).and_then(|d| d.data.get("counted")),
            Some(DataValue::Bool(true))
        )
    }

    /// The menu option of an object or NPC that gathers with this stat.
    pub fn gather_option(&self, id: StatId) -> Option<&str> {
        self.data_text(id, "gather")
    }

    /// The menu option of a station that makes things with this stat.
    pub fn make_option(&self, id: StatId) -> Option<&str> {
        self.data_text(id, "make")
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test code: a panic is the failure report"
    )]
    use super::*;
    use crate::content::Content;
    use std::path::PathBuf;

    fn shipped() -> Content {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
        Content::load(&root).unwrap()
    }

    #[test]
    fn the_shipped_stats_are_in_the_order_the_engine_names_them() {
        let content = shipped();
        let table = StatTable::new(&content.defs).unwrap();
        assert_eq!(table.len(), content.defs.stats.len());
        assert_eq!(table.name(StatId::CONSTITUTION), "Constitution");
        assert_eq!(table.id("stat.fishing"), Some(StatId::FISHING));
        assert_eq!(table.id_named("fishing"), Some(StatId::FISHING));
        assert_eq!(table.id_named("Fishing"), None);
        assert_eq!(table.id("stat.sailing"), None);
        let ids: Vec<usize> = table.ids().map(StatId::index).collect();
        assert_eq!(ids, (0..table.len()).collect::<Vec<_>>());
        // Saves and the protocol hold a skill by its number: `order` runs 0, 1, 2 ... with no gap.
        for id in table.ids() {
            assert_eq!(
                table.def(id).map(|d| usize::from(d.order)),
                Some(id.index()),
                "{:?}: take the next free `order`",
                table.key(id)
            );
        }
    }

    #[test]
    fn a_new_character_has_level_10_constitution_and_level_1_elsewhere() {
        let content = shipped();
        let table = StatTable::new(&content.defs).unwrap();
        let level = |id| crate::xp::level_for_xp(table.start_xp(id));
        assert_eq!(level(StatId::CONSTITUTION), 10);
        assert_eq!(level(StatId::ATTACK), 1);
        assert_eq!(table.start_xp_all().len(), table.len());
    }

    #[test]
    fn work_stats_say_how_long_a_turn_is_and_what_the_menu_calls_it() {
        let content = shipped();
        let table = StatTable::new(&content.defs).unwrap();
        assert_eq!(table.turn_beats(StatId::SALVAGING), 4);
        assert_eq!(table.turn_beats(StatId::COOKING), 3);
        assert_eq!(table.turn_beats(StatId::ATTACK), 0);
        assert_eq!(table.gather_option(StatId::FISHING), Some("Fish"));
        assert_eq!(table.make_option(StatId::COOKING), Some("Cook"));
        assert_eq!(table.make_option(StatId::FISHING), None);
    }

    #[test]
    fn the_built_in_table_is_the_shipped_file() {
        let content = shipped();
        let loaded = StatTable::new(&content.defs).unwrap();
        assert_eq!(StatTable::shipped(), loaded);
    }

    #[test]
    fn content_that_moves_a_named_stat_is_refused() {
        let content = shipped();
        let mut defs = content.defs;
        defs.stats.remove("stat.ranged");
        assert!(StatTable::new(&defs).unwrap_err().contains("ranged"));
    }
}
