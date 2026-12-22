//! What refers to a definition.

use super::DataDocument;
use crate::edited::read_folder;
use std::collections::BTreeMap;

/// A place that names a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    /// The definition that names it, if one does.
    pub key: Option<String>,
    pub file: String,
    /// The first line that does.
    pub line: u32,
    /// How many times this file or definition does.
    pub count: u32,
}

impl DataDocument {
    /// Everything that names `key`, definitions first, then map squares, then scripts.
    pub fn uses(&self, key: &str) -> Result<Vec<Use>, String> {
        let mut out = Vec::new();
        for (file, held) in self.held.files.iter().filter(|(f, _)| super::is_data(f)) {
            let Some(text) = &held.text else { continue };
            let mut found: BTreeMap<String, Use> = BTreeMap::new();
            let mut within = String::new();
            for (number, line) in (1u32..).zip(text.lines()) {
                if let Some(header) = line.strip_prefix('[') {
                    let name = header.trim_start_matches('[').split(']').next();
                    let parts = name.unwrap_or("").splitn(3, '.').take(2);
                    within = parts.collect::<Vec<_>>().join(".");
                }
                let count = mentions(line, key);
                if count > 0 && within != key {
                    let known = found.entry(within.clone()).or_insert(Use {
                        key: Some(within.clone()),
                        file: file.clone(),
                        line: number,
                        count: 0,
                    });
                    known.count += count;
                }
            }
            out.extend(found.into_values());
        }
        for (folder, extension) in [("maps", "toml"), ("scripts", "luau")] {
            let mut texts: BTreeMap<String, String> =
                read_folder(&self.held.root, folder, extension)?
                    .into_iter()
                    .collect();
            // As edited here, those that are.
            for (file, held) in self
                .held
                .files
                .iter()
                .filter(|(f, _)| f.starts_with(folder))
            {
                match &held.text {
                    Some(text) => texts.insert(file.clone(), text.clone()),
                    None => texts.remove(file),
                };
            }
            for (file, text) in texts {
                if file == crate::content::TYPINGS_FILE {
                    continue;
                }
                // Most name nothing of it: look at the whole before the lines.
                if mentions(&text, key) == 0 {
                    continue;
                }
                let lines = (1u32..).zip(text.lines());
                let mut lines = lines.filter(|(_, line)| mentions(line, key) > 0);
                let first = lines.next().map_or(1, |(number, _)| number);
                out.push(Use {
                    key: None,
                    count: mentions(&text, key),
                    line: first,
                    file,
                });
            }
        }
        Ok(out)
    }
}

impl DataDocument {
    /// Every tile a map puts `key` on, as `(x, y, level)`.
    pub fn places(&self, key: &str) -> Result<Vec<(i64, i64, i64)>, String> {
        let mut out = Vec::new();
        for (file, text) in read_folder(&self.held.root, "maps", "toml")? {
            if mentions(&text, key) == 0 {
                continue;
            }
            // `7_0.L1.toml` is a level up.
            let level = file.trim_end_matches(".toml").rsplit_once(".L");
            let level = level.and_then(|(_, l)| l.parse().ok()).unwrap_or(0);
            let Ok(map) = text.parse::<toml::Table>() else {
                continue;
            };
            let lists = map.values().filter_map(toml::Value::as_array);
            for entry in lists.flatten().filter_map(toml::Value::as_table) {
                let named = entry.get("key").and_then(toml::Value::as_str) == Some(key);
                let at = |axis: &str| entry.get(axis).and_then(toml::Value::as_integer);
                if let (true, Some(x), Some(y)) = (named, at("x"), at("y")) {
                    out.push((x, y, level));
                }
            }
        }
        Ok(out)
    }
}

/// How often `text` has `key` as a whole quoted string.
fn mentions(text: &str, key: &str) -> u32 {
    let quoted = text.match_indices(key).filter(|(at, _)| {
        let before = text[..*at].chars().next_back();
        let after = text[at + key.len()..].chars().next();
        matches!(before, Some('"' | '\'')) && before == after
    });
    u32::try_from(quoted.count()).unwrap_or(u32::MAX)
}
