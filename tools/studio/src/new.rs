//! `studio new <kind> <name>`: starter content that already passes `content-check`, for the Jig Content Explorer.
//!
//! Definitions are appended to `data/<kind>s/unsorted.toml` (move them to a themed file when their place is clear). A
//! quest is a bundle: its data file, its script and a starter scenario.

use std::fs;
use std::path::{Path, PathBuf};

pub const KINDS: [&str; 5] = ["item", "npc", "object", "recipe", "quest"];

/// What was written, as paths relative to the project root.
pub fn create(root: &Path, kind: &str, name: &str) -> Result<Vec<String>, String> {
    if !KINDS.contains(&kind) {
        return Err(format!(
            "unknown kind {kind:?} (one of {})",
            KINDS.join(", ")
        ));
    }
    let valid = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !valid {
        return Err(format!(
            "{name:?} is not a key name: lowercase letters, digits and _, starting with a letter"
        ));
    }
    let content = root.join("content");
    let taken = defined_keys(&content.join("data"));
    let key = format!("{kind}.{name}");
    let mut clashes = vec![key];
    if kind == "quest" {
        clashes.push(format!("var.{name}"));
    }
    if let Some(clash) = clashes.iter().find(|k| taken.contains(k)) {
        return Err(format!("{clash} already exists"));
    }
    match kind {
        "recipe" => {
            if !taken.contains(&format!("item.{name}")) {
                return Err(format!(
                    "a recipe makes the item of the same name, and item.{name} does not exist: \
                     run `studio new item {name}` first"
                ));
            }
            append(&content.join("data/recipes/unsorted.toml"), &recipe(name))
        }
        "quest" => quest(root, name),
        _ => {
            let (text, folder) = match kind {
                "item" => (item(name), "items"),
                "npc" => (npc(name), "npcs"),
                _ => (object(name), "objects"),
            };
            append(&content.join(format!("data/{folder}/unsorted.toml")), &text)
        }
    }
    .map(|files| {
        files
            .iter()
            .map(|p| {
                p.strip_prefix(root)
                    .unwrap_or(p)
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect()
    })
}

fn item(name: &str) -> String {
    format!(
        "[item.{name}]\nname = \"New item\"\nexamine = \"TODO: one dry line.\"\nvalue = 0\nweight_g = 100\ntradeable = true\n"
    )
}

fn npc(name: &str) -> String {
    format!(
        "[npc.{name}]\nname = \"New person\"\nexamine = \"TODO: one dry line.\"\nmodel = \"characters/watcher.tscn\"\n\
         options = [\"Talk to\"]\nsays = [\"TODO: what they say.\"]\n"
    )
}

fn object(name: &str) -> String {
    format!(
        "[object.{name}]\nname = \"New object\"\nexamine = \"TODO: one dry line.\"\nmodel = \"crate.tscn\"\n"
    )
}

fn recipe(name: &str) -> String {
    format!(
        "[recipe.{name}.data]\nstat = \"stat.fabrication\"\nlevel = 1\nxp = 10\nstation = \"object.workbench\"\n\
         inputs = {{ \"item.scrap_steel\" = 1 }}\noutput = \"item.{name}\"\n"
    )
}

fn quest(root: &Path, name: &str) -> Result<Vec<PathBuf>, String> {
    let data = root.join(format!("content/data/quests/{name}.toml"));
    let script = root.join(format!("content/scripts/server/quests/{name}.luau"));
    let scenario = root.join(format!("server/tests/scenarios/{name}_starts.toml"));
    if let Some(file) = [&data, &script, &scenario].into_iter().find(|f| f.exists()) {
        return Err(format!("{} already exists", file.display()));
    }
    write(
        &data,
        &format!(
            "# TODO: what each value of var.{name} means: 0 not started, 1 started, 2 done.\n\
             [var.{name}]\ntype = \"int\"\nsync = true\n\n\
             [quest.{name}]\nname = \"New quest\"\nvar = \"var.{name}\"\nstart = \"TODO: where to take it up.\"\n\
             giver = \"TODO: who asked.\"\n\n\
             [[quest.{name}.log]]\nat = [1]\ntext = \"TODO: what has happened so far.\"\n\n\
             [[quest.{name}.steps]]\nat = [1]\ntext = \"TODO: what to do next\"\nplaces = [[32, 32, 0]]\n\n\
             [[quest.{name}.done]]\nat = [2]\nrewards = [\"TODO\"]\n"
        ),
    )?;
    write(
        &script,
        &format!(
            "-- TODO: the story of quest.{name}. var.{name}: 0 not started, 1 started, 2 done.\n\
             -- Register handlers with on_npc(\"npc.<key>\", \"Talk to\", function(event) ... end); `var`, `set_var`,\n\
             -- `say` and `options` are the usual tools (docs/design/scripting.md).\n"
        ),
    )?;
    write(
        &scenario,
        &format!(
            "name = \"{name}_starts\"\ndescription = \"A new character has not started {name}.\"\nseed = 1\n\n\
             [start]\nat = [32, 32, 0]\n\n[[step]]\ndo = \"wait\"\nticks = 6\n\n\
             [[expect]]\nvar = \"var.{name}\"\neq = 0\n"
        ),
    )?;
    Ok(vec![data, script, scenario])
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Add one definition to the end of a file, with a blank line before it when the file has something already.
fn append(path: &Path, text: &str) -> Result<Vec<PathBuf>, String> {
    let before = fs::read_to_string(path).unwrap_or_default();
    let gap = if before.is_empty() || before.ends_with("\n\n") {
        ""
    } else if before.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    write(path, &format!("{before}{gap}{text}"))?;
    Ok(vec![path.to_path_buf()])
}

/// Every `kind.name` that a table header in `dir` defines, the way the loader reads the files: a header names the kind
/// and the key, however deep the file is.
fn defined_keys(dir: &Path) -> Vec<String> {
    let mut keys = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return keys;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            keys.extend(defined_keys(&path));
        } else if path.extension().is_some_and(|e| e == "toml") {
            let text = fs::read_to_string(&path).unwrap_or_default();
            for line in text.lines() {
                let header = line.trim().trim_start_matches('[').trim_end_matches(']');
                let mut parts = header.split('.');
                if let (true, Some(kind), Some(name)) =
                    (line.trim().starts_with('['), parts.next(), parts.next())
                {
                    keys.push(format!("{kind}.{name}"));
                }
            }
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("content/data");
        fs::create_dir_all(data.join("items")).unwrap();
        fs::write(data.join("items/a.toml"), "[item.rag]\nname = \"Rag\"\n").unwrap();
        dir
    }

    #[test]
    fn a_definition_is_appended_after_what_is_there() {
        let dir = project();
        let files = create(dir.path(), "item", "gizmo").unwrap();
        assert_eq!(files, ["content/data/items/unsorted.toml"]);
        create(dir.path(), "item", "widget").unwrap();
        let text = fs::read_to_string(dir.path().join(&files[0])).unwrap();
        assert!(text.starts_with("[item.gizmo]\n"), "{text}");
        assert!(text.contains("\n\n[item.widget]\n"), "{text}");
    }

    #[test]
    fn a_taken_or_badly_spelled_name_is_refused() {
        let dir = project();
        assert_eq!(
            create(dir.path(), "item", "rag").unwrap_err(),
            "item.rag already exists"
        );
        assert!(
            create(dir.path(), "item", "Bad Name")
                .unwrap_err()
                .contains("not a key name")
        );
        assert!(
            create(dir.path(), "tree", "x")
                .unwrap_err()
                .contains("unknown kind")
        );
    }

    #[test]
    fn a_recipe_needs_its_item_first() {
        let dir = project();
        assert!(
            create(dir.path(), "recipe", "rag2")
                .unwrap_err()
                .contains("studio new item")
        );
        let files = create(dir.path(), "recipe", "rag").unwrap();
        assert_eq!(files, ["content/data/recipes/unsorted.toml"]);
    }

    #[test]
    fn a_quest_is_a_bundle_of_data_script_and_scenario() {
        let dir = project();
        let files = create(dir.path(), "quest", "lost_dog").unwrap();
        assert_eq!(
            files,
            [
                "content/data/quests/lost_dog.toml",
                "content/scripts/server/quests/lost_dog.luau",
                "server/tests/scenarios/lost_dog_starts.toml",
            ]
        );
        let data = fs::read_to_string(dir.path().join(&files[0])).unwrap();
        assert!(data.contains("[var.lost_dog]") && data.contains("[[quest.lost_dog.steps]]"));
        // Its var and key are taken now, in either spelling.
        assert_eq!(
            create(dir.path(), "quest", "lost_dog").unwrap_err(),
            "quest.lost_dog already exists"
        );
    }
}
