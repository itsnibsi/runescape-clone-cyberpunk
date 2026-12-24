//! `content-check --index`: every definition with the file it lives in, and what refers to each key. The Content
//! Explorer in Jig reads this instead of parsing TOML itself.

use serde_json::{Value, json};
use server::script::read_sources;
use shared::content::{Content, Kind};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Bump when the shape changes, so the Explorer can refuse what it does not understand.
const VERSION: u32 = 1;

pub fn build(root: &Path, content: &Content) -> Result<Value, String> {
    let known: BTreeSet<&str> = Kind::ALL
        .iter()
        .flat_map(|kind| content.defs.keys(*kind).map(String::as_str))
        .collect();
    let mut files = Vec::new();
    find(&root.join("data"), "data", &mut files).map_err(|e| format!("cannot read data: {e}"))?;
    files.sort();

    let mut definitions = BTreeMap::new();
    let mut used_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (label, path) in &files {
        let text = fs::read_to_string(path).map_err(|e| format!("{label}: {e}"))?;
        let table: toml::Table = text
            .trim_start_matches('\u{feff}')
            .parse()
            .map_err(|e| format!("{label}: {e}"))?;
        for (prefix, entries) in &table {
            let toml::Value::Table(entries) = entries else {
                continue;
            };
            for (name, value) in entries {
                let key = format!("{prefix}.{name}");
                let label_of = value.get("name").and_then(toml::Value::as_str);
                let mut entry = json!({ "kind": prefix, "file": label });
                if let Some(label_of) = label_of {
                    entry["name"] = label_of.into();
                }
                if let Some(id) = content.ids.id(&key) {
                    entry["id"] = id.into();
                }
                definitions.insert(key.clone(), entry);
                let mut found = BTreeSet::new();
                mentions(value, &known, &mut found);
                for target in found.into_iter().filter(|t| *t != key) {
                    used_by.entry(target).or_default().insert(key.clone());
                }
            }
        }
    }
    // Placements: what the generated map squares put in the world.
    if let Ok(squares) = fs::read_dir(root.join("maps")) {
        for path in squares.flatten().map(|e| e.path()) {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if path.extension().is_none_or(|e| e != "toml") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|e| format!("{stem}: {e}"))?;
            let table: toml::Table = text.parse().map_err(|e| format!("maps/{stem}: {e}"))?;
            let mut found = BTreeSet::new();
            mentions(&toml::Value::Table(table), &known, &mut found);
            for target in found {
                used_by
                    .entry(target)
                    .or_default()
                    .insert(format!("map:{stem}"));
            }
        }
    }
    for source in read_sources(root).map_err(|e| format!("scripts: {e}"))? {
        let mut found = BTreeSet::new();
        quoted_keys(&source.code, &known, &mut found);
        for target in found {
            used_by
                .entry(target)
                .or_default()
                .insert(format!("script:{}", source.name));
        }
    }
    Ok(json!({
        "version": VERSION,
        "definitions": definitions,
        "used_by": used_by,
    }))
}

fn find(
    dir: &Path,
    label: &str,
    out: &mut Vec<(String, std::path::PathBuf)>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let child = format!(
            "{label}/{}",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        if path.is_dir() {
            find(&path, &child, out)?;
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push((child, path));
        }
    }
    Ok(())
}

/// Every known key that appears as a value, or as the key of a table (recipe inputs), anywhere in `value`.
fn mentions(value: &toml::Value, known: &BTreeSet<&str>, out: &mut BTreeSet<String>) {
    match value {
        toml::Value::String(s) if known.contains(s.as_str()) => {
            out.insert(s.clone());
        }
        toml::Value::Array(items) => items.iter().for_each(|v| mentions(v, known, out)),
        toml::Value::Table(table) => {
            for (k, v) in table {
                if known.contains(k.as_str()) {
                    out.insert(k.clone());
                }
                mentions(v, known, out);
            }
        }
        _ => {}
    }
}

/// Known keys written as a quoted string in script code.
pub(crate) fn quoted_keys(code: &str, known: &BTreeSet<&str>, out: &mut BTreeSet<String>) {
    for (at, quote) in code.match_indices(['"', '\'']) {
        let rest = &code[at + 1..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || "._".contains(c)))
            .unwrap_or(rest.len());
        if rest[end..].starts_with(quote) && known.contains(&rest[..end]) {
            out.insert(rest[..end].to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#"
[item.plank]
name = "Plank"
examine = "Wood."
model = "p.tscn"
[item.table]
name = "Table"
examine = "Flat."
model = "t.tscn"
[object.bench]
name = "Bench"
examine = "Sturdy."
model = "b.tscn"
options = ["Fabricate"]
[recipe.table.data]
stat = "stat.fabrication"
level = 1
xp = 5
station = "object.bench"
inputs = { "item.plank" = 2 }
output = "item.table"
"#;

    #[test]
    fn the_index_lists_where_things_are_and_what_uses_them() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("data/sub")).unwrap();
        fs::create_dir_all(dir.path().join("scripts/server/quests")).unwrap();
        fs::write(dir.path().join("data/sub/a.toml"), DATA).unwrap();
        // The engine reads nine stats by place, so a loadable content set declares them all.
        let stats = include_str!("../../../content/data/core/stats.toml");
        fs::write(dir.path().join("data/sub/stats.toml"), stats).unwrap();
        fs::create_dir_all(dir.path().join("maps")).unwrap();
        fs::write(
            dir.path().join("maps/0_0.toml"),
            "version = 2\n[[object]]\nkey = \"object.bench\"\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("scripts/server/quests/q.luau"),
            "give('item.plank')\ngive(\"item.nothing\")",
        )
        .unwrap();
        let lock = "version = 1\n[next]\nitem = 3\nnpc = 1\nobject = 2\nvar = 1\nrecipe = 2\nstat = 12\n\
                    [item]\nplank = 1\ntable = 2\n[object]\nbench = 1\n[recipe]\ntable = 1\n\
                    [stat]\nsalvaging = 1\nfabrication = 2\nfishing = 3\ncooking = 4\nattack = 5\nstrength = 6\n\
                    defence = 7\nconstitution = 8\nranged = 9\nexcavation = 10\nbounty_hunting = 11\n";
        fs::write(dir.path().join("ids.lock"), lock).unwrap();
        let content = Content::load(dir.path()).unwrap();
        let index = build(dir.path(), &content).unwrap();
        insta::assert_snapshot!(serde_json::to_string_pretty(&index).unwrap());
    }
}
