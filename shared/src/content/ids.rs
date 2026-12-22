//! `<content>/ids.lock`: which numeric id each key has. Ids are never reused and never change.
//!
//! The file records the next free id of every kind, and live plus retired ids must be exactly `1..next`. A truncated
//! file, a lost line or a bad merge therefore fails to parse instead of being quietly refilled.

use super::{Defs, Kind};
use std::collections::BTreeMap;
use std::fmt::Write;

const VERSION: i64 = 1;

const HEADER: &str = "# Numeric content ids. Written by `content-check`; do not edit by hand.\n";

/// Active and retired ids, keyed by full key (`item.scrap_steel`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdLock {
    active: BTreeMap<String, u32>,
    retired: BTreeMap<String, u32>,
}

/// Entries of one kind, with the prefix stripped.
fn of_kind(map: &BTreeMap<String, u32>, kind: Kind) -> impl Iterator<Item = (&str, u32)> {
    map.iter().filter_map(move |(key, id)| {
        let (prefix, name) = key.split_once('.')?;
        (prefix == kind.prefix()).then_some((name, *id))
    })
}

impl IdLock {
    /// Parse the lock file, refusing anything that does not account for every id ever handed out.
    pub fn parse(text: &str) -> Result<IdLock, Vec<String>> {
        let mut table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| vec![e.to_string().trim_end().to_string()])?;
        match table.remove("version") {
            Some(toml::Value::Integer(VERSION)) => {}
            _ => return Err(vec![format!("expected `version = {VERSION}`")]),
        }
        let mut errors = Vec::new();
        let mut next = sub_table(&mut table, "next", &mut errors);
        let mut retired = sub_table(&mut table, "retired", &mut errors);
        let mut lock = IdLock::default();
        for kind in Kind::ALL {
            let prefix = kind.prefix();
            let live = sub_table(&mut table, prefix, &mut errors);
            let gone = sub_table(&mut retired, prefix, &mut errors);
            let mut owners: BTreeMap<u32, String> = BTreeMap::new();
            for (entries, is_live) in [(live, true), (gone, false)] {
                for (name, value) in entries {
                    let key = format!("{prefix}.{name}");
                    let id = value.as_integer().and_then(|n| u32::try_from(n).ok());
                    let Some(id) = id.filter(|id| *id > 0) else {
                        errors.push(format!("{key}: not a valid id"));
                        continue;
                    };
                    if let Some(other) = owners.insert(id, key.clone()) {
                        errors.push(format!("{other} and {key} both have id {id}"));
                    }
                    if lock.active.contains_key(&key) {
                        errors.push(format!("{key} is both live and retired"));
                    }
                    let map = if is_live {
                        &mut lock.active
                    } else {
                        &mut lock.retired
                    };
                    map.insert(key, id);
                }
            }
            let expected = match next.remove(prefix) {
                Some(value) => value.as_integer().unwrap_or(0),
                None => 1,
            };
            // Distinct ids from 1 up to `expected - 1`, none missing and none beyond.
            let count = i64::try_from(owners.len()).unwrap_or(i64::MAX);
            let highest = owners.keys().next_back().map_or(0, |id| i64::from(*id));
            if count != expected - 1 || highest != expected - 1 {
                errors.push(format!(
                    "{prefix}: ids do not run from 1 to next - 1 (next = {expected}, found {count}); \
                     restore the file from git"
                ));
            }
        }
        for stray in table.keys().chain(next.keys()).chain(retired.keys()) {
            errors.push(format!("unknown entry {stray:?}"));
        }
        if errors.is_empty() {
            Ok(lock)
        } else {
            Err(errors)
        }
    }

    /// The file's canonical text.
    pub fn to_text(&self) -> String {
        let mut text = format!("{HEADER}version = {VERSION}\n\n[next]\n");
        for kind in Kind::ALL {
            let next = self.next_id(kind);
            if next > 1 {
                let _ = writeln!(text, "{} = {next}", kind.prefix());
            }
        }
        for (table, map) in [("", &self.active), ("retired.", &self.retired)] {
            for kind in Kind::ALL {
                let mut entries = of_kind(map, kind).peekable();
                if entries.peek().is_none() {
                    continue;
                }
                let _ = writeln!(text, "\n[{table}{}]", kind.prefix());
                for (name, id) in entries {
                    let _ = writeln!(text, "{name} = {id}");
                }
            }
        }
        text
    }

    /// The id of a live key.
    pub fn id(&self, key: &str) -> Option<u32> {
        self.active.get(key).copied()
    }

    fn next_id(&self, kind: Kind) -> u32 {
        of_kind(&self.active, kind)
            .chain(of_kind(&self.retired, kind))
            .map(|(_, id)| id)
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Locked keys with no definition, and retired keys that are defined again.
    fn conflicts(&self, defs: &Defs) -> Vec<String> {
        let missing = self
            .active
            .keys()
            .filter(|k| !defs.contains(k))
            .map(|key| format!("{key} has an id but no definition; use --rename or --retire"));
        let revived =
            self.retired.keys().filter(|k| defs.contains(k)).map(|key| {
                format!("{key} was retired and cannot be used again; pick another name")
            });
        missing.chain(revived).collect()
    }

    fn unlocked<'a>(&'a self, defs: &'a Defs) -> impl Iterator<Item = (Kind, &'a String)> {
        Kind::ALL.into_iter().flat_map(move |kind| {
            defs.keys(kind)
                .filter(|k| !self.active.contains_key(*k) && !self.retired.contains_key(*k))
                .map(move |k| (kind, k))
        })
    }

    /// Everything that disagrees between the definitions and the lock.
    pub fn problems(&self, defs: &Defs) -> Vec<String> {
        let unlocked = self
            .unlocked(defs)
            .map(|(_, key)| format!("{key} has no id; run content-check --write"));
        self.conflicts(defs).into_iter().chain(unlocked).collect()
    }

    /// Give every new key an id and return those added. Fails, changing nothing, if a key has gone missing or a retired
    /// key is back.
    pub fn assign(&mut self, defs: &Defs) -> Result<Vec<(String, u32)>, Vec<String>> {
        let conflicts = self.conflicts(defs);
        if !conflicts.is_empty() {
            return Err(conflicts);
        }
        let new: Vec<(Kind, String)> = self
            .unlocked(defs)
            .map(|(kind, key)| (kind, key.clone()))
            .collect();
        let mut added = Vec::new();
        for (kind, key) in new {
            let id = self.next_id(kind);
            self.active.insert(key.clone(), id);
            added.push((key, id));
        }
        Ok(added)
    }

    /// Move `old`'s id to `new`.
    pub fn rename(&mut self, defs: &Defs, old: &str, new: &str) -> Result<(), String> {
        let kind = |key: &str| key.split_once('.').and_then(|(p, _)| Kind::from_prefix(p));
        if kind(old) != kind(new) {
            return Err(format!("{old} and {new} are different kinds"));
        }
        let Some(id) = self.id(old) else {
            return Err(format!("{old} has no id"));
        };
        if defs.contains(old) {
            return Err(format!(
                "{old} is still defined; rename it in the data first"
            ));
        }
        if !defs.contains(new) {
            return Err(format!("{new} is not defined"));
        }
        if self.active.contains_key(new) || self.retired.contains_key(new) {
            return Err(format!("{new} already has an id"));
        }
        self.active.remove(old);
        self.active.insert(new.to_string(), id);
        Ok(())
    }

    /// Whether a key was removed for good.
    pub fn is_retired(&self, key: &str) -> bool {
        self.retired.contains_key(key)
    }

    /// Give a retired key its id back: only for undoing a removal nobody has played with.
    pub fn restore(&mut self, key: &str) {
        if let Some(id) = self.retired.remove(key) {
            self.active.insert(key.to_string(), id);
        }
    }

    /// The live keys that are no longer defined.
    pub fn undefined(&self, defs: &Defs) -> Vec<String> {
        let keys = self.active.keys();
        keys.filter(|k| !defs.contains(k)).cloned().collect()
    }

    /// Park a removed key's id for good.
    pub fn retire(&mut self, defs: &Defs, key: &str) -> Result<(), String> {
        if defs.contains(key) {
            return Err(format!(
                "{key} is still defined; remove it from the data first"
            ));
        }
        let Some(id) = self.active.remove(key) else {
            return Err(format!("{key} has no id"));
        };
        self.retired.insert(key.to_string(), id);
        Ok(())
    }
}

/// Take the table called `name` out of `table`; absent is empty, any other type is an error.
fn sub_table(table: &mut toml::Table, name: &str, errors: &mut Vec<String>) -> toml::Table {
    match table.remove(name) {
        Some(toml::Value::Table(t)) => t,
        None => toml::Table::new(),
        Some(_) => {
            errors.push(format!("{name:?} should be a table"));
            toml::Table::new()
        }
    }
}
