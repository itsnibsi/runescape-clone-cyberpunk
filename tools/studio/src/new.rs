//! `studio new <kind> <name> [--at x y]`: starter content that already passes `content-check`, for the Jig Content
//! Explorer and the command line.
//!
//! Definitions are appended to `data/<kind>s/unsorted.toml` (move them to a themed file when their place is clear);
//! shops, abilities and skills go into their one file. A quest is a bundle: its data file, its script and a starter
//! scenario. `--at` also stands the new thing on the map.

use std::fs;
use std::path::{Path, PathBuf};

pub const KINDS: [&str; 9] = [
    "item", "npc", "object", "resource", "recipe", "shop", "ability", "skill", "quest",
];

/// The kinds that stand in the world, so take `--at`.
const PLACED: [&str; 4] = ["npc", "object", "resource", "shop"];

/// The starter item's model; its icon is copied so that the new key has a picture until one is rendered.
const ITEM_MODEL: &str = "plank";

/// What was written, as paths relative to the project root. `at` is a world tile (level 0) to stand it on.
pub fn create(
    root: &Path,
    kind: &str,
    name: &str,
    at: Option<(i32, i32)>,
) -> Result<Vec<String>, String> {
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
    let clashes: Vec<String> = match kind {
        "resource" => vec![format!("object.{name}")],
        "skill" => vec![format!("stat.{name}")],
        "shop" => vec![format!("shop.{name}"), format!("npc.{name}")],
        "quest" => vec![format!("quest.{name}"), format!("var.{name}")],
        _ => vec![format!("{kind}.{name}")],
    };
    if let Some(clash) = clashes.iter().find(|k| taken.contains(k)) {
        return Err(format!("{clash} already exists"));
    }
    // Checked before anything is written: a failed `--at` must leave nothing behind.
    let map = match at {
        None => None,
        Some(_) if !PLACED.contains(&kind) => {
            return Err(format!(
                "--at places a thing in the world: {}",
                PLACED.join(", ")
            ));
        }
        Some((x, y)) => {
            let map = content.join(format!(
                "maps/{}_{}.toml",
                x.div_euclid(64),
                y.div_euclid(64)
            ));
            if !map.is_file() {
                return Err(format!("{x} {y} is off the map: no {}", map.display()));
            }
            Some((map, x, y))
        }
    };
    let data = |file: &str| content.join("data").join(file);
    let title = title(name);
    let mut files = match kind {
        "item" => {
            let mut files = append(&data("items/unsorted.toml"), &item(name, &title))?;
            files.extend(icon(root, name)?);
            files
        }
        "npc" => append(&data("npcs/unsorted.toml"), &npc(name, &title))?,
        "object" => append(&data("objects/unsorted.toml"), &object(name, &title))?,
        "resource" => append(&data("objects/unsorted.toml"), &resource(name, &title))?,
        "shop" => {
            let mut files = append(&data("shops.toml"), &shop(name, &title))?;
            files.extend(append(&data("npcs/unsorted.toml"), &keeper(name, &title))?);
            files
        }
        "ability" => append(&data("abilities.toml"), &ability(name, &title))?,
        "skill" => {
            let stats = data("core/stats.toml");
            let order = next_order(&stats)?;
            append(&stats, &skill(name, &title, order))?
        }
        "recipe" => {
            if !taken.contains(&format!("item.{name}")) {
                return Err(format!(
                    "a recipe makes the item of the same name, and item.{name} does not exist: \
                     run `studio new item {name}` first"
                ));
            }
            append(&data("recipes/unsorted.toml"), &recipe(name))?
        }
        _ => quest(root, name)?,
    };
    if let Some((map, x, y)) = map {
        let (table, key, extra) = match kind {
            "object" | "resource" => ("object", format!("object.{name}"), "rot = 0\n"),
            _ => ("npc", format!("npc.{name}"), ""),
        };
        files.extend(append(
            &map,
            &format!("[[{table}]]\nkey = \"{key}\"\nx = {x}\ny = {y}\n{extra}"),
        )?);
    }
    Ok(files
        .iter()
        .map(|p| {
            p.strip_prefix(root)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect())
}

/// What to do next with a new `kind`, one line each.
pub fn next_steps(kind: &str, name: &str, placed: bool) -> Vec<String> {
    let mut lines = Vec::new();
    if PLACED.contains(&kind) && !placed {
        lines.push(format!(
            "it stands nowhere yet: add it to a content/maps file, or make the next one with `--at x y`; \
             in game: {}",
            match kind {
                "object" | "resource" => "see docs/guides/README.md".to_string(),
                _ => format!("::spawn {name}"),
            }
        ));
    }
    match kind {
        "item" => lines.push(format!(
            "in game: ::item {name}. Its icon is a placeholder: docs/guides/item.md renders its own"
        )),
        "ability" => lines.push(
            "in game: it is in the ability book (docs/guides/ability.md has the fields)"
                .to_string(),
        ),
        "skill" => lines.push(format!(
            "give it something to do (docs/guides/gathering.md); in game: ::setlevel {name} 10"
        )),
        "recipe" => lines.push("in game: click a workbench".to_string()),
        _ => {}
    }
    lines.push("check: cargo run -q -p studio -- check --changed".to_string());
    lines
}

/// `lost_dog` as the player would read it.
fn title(name: &str) -> String {
    let spaced = name.replace('_', " ");
    let mut chars = spaced.chars();
    chars
        .next()
        .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
        .unwrap_or_default()
}

fn item(name: &str, title: &str) -> String {
    format!(
        "[item.{name}]\nname = \"{title}\"\nexamine = \"TODO: one dry line.\"\nmodel = \"neon/items/{ITEM_MODEL}.glb\"\n\
         value = 1\nweight_g = 100\ntradeable = true\n"
    )
}

/// The item's icon, unless one is there already or the client is not (a content-only tree).
fn icon(root: &Path, name: &str) -> Result<Option<PathBuf>, String> {
    let from = root.join(format!("client/icons/{ITEM_MODEL}.png"));
    let to = root.join(format!("client/icons/{name}.png"));
    if to.exists() || !from.is_file() {
        return Ok(None);
    }
    fs::copy(&from, &to).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(Some(to))
}

fn npc(name: &str, title: &str) -> String {
    format!(
        "[npc.{name}]\nname = \"{title}\"\nexamine = \"TODO: one dry line.\"\nmodel = \"characters/watcher.tscn\"\n\
         options = [\"Talk to\"]\nsays = [\"TODO: what they say.\"]\n"
    )
}

fn object(name: &str, title: &str) -> String {
    format!(
        "[object.{name}]\nname = \"{title}\"\nexamine = \"TODO: one dry line.\"\nmodel = \"crate.tscn\"\n"
    )
}

fn resource(name: &str, title: &str) -> String {
    format!(
        "[object.{name}]\nname = \"{title}\"\nexamine = \"TODO: one dry line.\"\nmodel = \"town/scrap_heap.tscn\"\n\
         category = \"salvage\"\nwidth = 2\nlength = 2\nblocks_projectiles = true\noptions = [\"Salvage\"]\n\
         data.gather = {{ stat = \"stat.salvaging\", level = 1, xp = 10, item = \"item.scrap_steel\", \
         tool = \"item.pry_bar\", chance = [60, 90] }}\n"
    )
}

fn shop(name: &str, title: &str) -> String {
    format!(
        "[shop.{name}]\nname = \"{title}\"\nstock = [{{ item = \"item.ration_bar\", count = 10 }}]\n"
    )
}

fn keeper(name: &str, title: &str) -> String {
    format!(
        "[npc.{name}]\nname = \"{title}\"\nexamine = \"TODO: one dry line.\"\nmodel = \"characters/worker.tscn\"\n\
         options = [\"Trade\", \"Talk to\"]\nshop = \"shop.{name}\"\nsays = [\"TODO: what they say.\"]\n"
    )
}

fn ability(name: &str, title: &str) -> String {
    format!(
        "[ability.{name}]\nname = \"{title}\"\ndescription = \"TODO: what it does.\"\nkind = \"basic\"\n\
         stat = \"stat.strength\"\nlevel = 1\ncooldown = 14\nhits = [100]\n"
    )
}

/// A gathering skill: the only sort that is data alone and needs nothing else to load.
fn skill(name: &str, title: &str, order: u32) -> String {
    format!(
        "[stat.{name}]\nname = \"{title}\"\norder = {order}\ngroup = \"gathering\"\n\
         data = {{ turn_beats = 4, gather = \"{title}\", start = \"You start work.\", got = \"You get {{a_item}}.\" }}\n"
    )
}

/// The first `order` after the ones taken in the stat file (XP is saved by it, so never reuse one).
fn next_order(stats: &Path) -> Result<u32, String> {
    let text = fs::read_to_string(stats).map_err(|e| format!("{}: {e}", stats.display()))?;
    let taken = text.lines().filter_map(|line| {
        let value = line.trim().strip_prefix("order")?.trim_start();
        value.strip_prefix('=')?.trim().parse::<u32>().ok()
    });
    Ok(taken.max().map_or(0, |n| n + 1))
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
        let files = create(dir.path(), "item", "gizmo", None).unwrap();
        assert_eq!(files, ["content/data/items/unsorted.toml"]);
        create(dir.path(), "item", "widget", None).unwrap();
        let text = fs::read_to_string(dir.path().join(&files[0])).unwrap();
        assert!(text.starts_with("[item.gizmo]\n"), "{text}");
        assert!(text.contains("\n\n[item.widget]\n"), "{text}");
    }

    #[test]
    fn a_taken_or_badly_spelled_name_is_refused() {
        let dir = project();
        assert_eq!(
            create(dir.path(), "item", "rag", None).unwrap_err(),
            "item.rag already exists"
        );
        assert!(
            create(dir.path(), "item", "Bad Name", None)
                .unwrap_err()
                .contains("not a key name")
        );
        assert!(
            create(dir.path(), "tree", "x", None)
                .unwrap_err()
                .contains("unknown kind")
        );
    }

    #[test]
    fn a_recipe_needs_its_item_first() {
        let dir = project();
        assert!(
            create(dir.path(), "recipe", "rag2", None)
                .unwrap_err()
                .contains("studio new item")
        );
        let files = create(dir.path(), "recipe", "rag", None).unwrap();
        assert_eq!(files, ["content/data/recipes/unsorted.toml"]);
    }

    #[test]
    fn a_quest_is_a_bundle_of_data_script_and_scenario() {
        let dir = project();
        let files = create(dir.path(), "quest", "lost_dog", None).unwrap();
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
            create(dir.path(), "quest", "lost_dog", None).unwrap_err(),
            "quest.lost_dog already exists"
        );
    }

    #[test]
    fn a_new_skill_takes_the_next_order_and_a_placed_thing_is_written_to_its_square() {
        let dir = project();
        let core = dir.path().join("content/data/core");
        fs::create_dir_all(&core).unwrap();
        fs::write(
            core.join("stats.toml"),
            "[stat.a]\norder = 0\n\n[stat.b]\norder = 8\n",
        )
        .unwrap();
        create(dir.path(), "skill", "brewing", None).unwrap();
        let text = fs::read_to_string(core.join("stats.toml")).unwrap();
        assert!(
            text.contains("[stat.brewing]\nname = \"Brewing\"\norder = 9\n"),
            "{text}"
        );

        let off = create(dir.path(), "npc", "far", Some((-70, 3))).unwrap_err();
        assert!(off.contains("-2_0.toml"), "{off}");
        assert!(
            !dir.path().join("content/data/npcs").exists(),
            "nothing written"
        );
        assert!(create(dir.path(), "item", "far", Some((1, 1))).is_err());

        let maps = dir.path().join("content/maps");
        fs::create_dir_all(&maps).unwrap();
        fs::write(maps.join("1_0.toml"), "version = 2\n").unwrap();
        let files = create(dir.path(), "resource", "slag", Some((70, 3))).unwrap();
        assert_eq!(files[1], "content/maps/1_0.toml");
        let map = fs::read_to_string(maps.join("1_0.toml")).unwrap();
        assert!(
            map.ends_with("[[object]]\nkey = \"object.slag\"\nx = 70\ny = 3\nrot = 0\n"),
            "{map}"
        );
    }

    #[test]
    fn a_new_item_has_a_model_and_an_icon() {
        let dir = project();
        fs::create_dir_all(dir.path().join("client/icons")).unwrap();
        fs::write(dir.path().join("client/icons/plank.png"), "png").unwrap();
        let files = create(dir.path(), "item", "gizmo", None).unwrap();
        assert_eq!(files[1], "client/icons/gizmo.png");
    }
}
