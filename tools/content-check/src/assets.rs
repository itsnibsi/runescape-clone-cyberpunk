//! Every file under `client/assets/third_party/` must be listed in its `THIRD_PARTY.md` (docs/design/assets.md).

use crate::diag::{Category, Diagnostic};
use shared::content::Defs;
use std::fs;
use std::path::Path;

const LIST: &str = "THIRD_PARTY.md";
/// The listing as the repository names it.
const LIST_PATH: &str = "client/assets/third_party/THIRD_PARTY.md";

/// Problems with the third-party assets of the repository holding `content_root`. A tree without any is fine.
pub fn problems(content_root: &Path) -> Vec<Diagnostic> {
    let dir = content_root.join("../client/assets/third_party");
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut files = Vec::new();
    let assets = |message: String| Diagnostic::new(Category::Assets, message);
    if let Err(e) = collect(&dir, "", &mut files) {
        return vec![assets(format!("third-party assets: cannot read: {e}"))];
    }
    files.sort();
    let text = match fs::read_to_string(dir.join(LIST)) {
        Ok(text) => text,
        Err(_) if files.is_empty() => return Vec::new(),
        Err(e) => return vec![assets(format!("cannot read: {e}")).in_file(LIST_PATH)],
    };
    // The first column of each table row, in backticks. A folder ends in `/`.
    let listed: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix('|')?.trim_start().strip_prefix('`'))
        .filter_map(|rest| rest.split_once('`').map(|(path, _)| path))
        .collect();
    let covers = |entry: &str, file: &str| {
        file == entry || (entry.ends_with('/') && file.starts_with(entry))
    };
    let unlisted = files
        .iter()
        .filter(|file| !listed.iter().any(|entry| covers(entry, file)))
        .map(|file| assets(format!("{file}: not listed")).in_file(LIST_PATH));
    let missing = listed
        .iter()
        .filter(|entry| !files.iter().any(|file| covers(entry, file)))
        .map(|entry| assets(format!("{entry}: listed but missing")).in_file(LIST_PATH));
    unlisted.chain(missing).collect()
}

/// NPC and item models not in `client/models/` of the repository holding `content_root`, and items without an icon.
/// Object models are checked by `addons/map_export/model_check.gd`, which also measures them.
pub fn missing_models(content_root: &Path, defs: &Defs) -> Vec<Diagnostic> {
    let dir = content_root.join("../client/models");
    if !dir.is_dir() {
        return Vec::new();
    }
    let missing =
        |key: &str, message: String| Diagnostic::new(Category::Models, message).for_key(key);
    let missing_model = |key: &str, model: &str| {
        (!dir.join(model).is_file())
            .then(|| missing(key, format!("client/models/{model} does not exist")))
    };
    let mut problems: Vec<Diagnostic> = defs
        .npcs
        .iter()
        .filter_map(|(key, npc)| missing_model(key, &npc.model))
        .collect();
    for (key, item) in &defs.items {
        let worn = item.wear.as_ref().filter(|w| !w.model.is_empty());
        problems.extend(worn.and_then(|w| missing_model(key, &w.model)));
    }
    for (key, item) in defs.items.iter().filter(|(_, i)| !i.model.is_empty()) {
        problems.extend(missing_model(key, &item.model));
        let icon = format!("icons/{}.png", key.trim_start_matches("item."));
        if !content_root.join("../client").join(&icon).is_file() {
            problems.push(missing(
                key,
                format!("client/{icon} does not exist (render the icons)"),
            ));
        }
    }
    problems
}

/// Relative paths with `/`, leaving out the listing and the files Godot writes beside imports.
fn collect(dir: &Path, prefix: &str, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            collect(&entry.path(), &format!("{prefix}{name}/"), out)?;
        } else if !(name.ends_with(".import")
            || name.ends_with(".uid")
            || (prefix.is_empty() && name == LIST))
        {
            out.push(format!("{prefix}{name}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::content::load_defs;

    #[test]
    fn an_item_needs_the_model_it_names_and_an_icon() {
        let repo = std::env::temp_dir().join(format!("assets-{}", std::process::id()));
        let content = repo.join("content");
        fs::create_dir_all(content.join("data")).unwrap();
        fs::create_dir_all(repo.join("client/models")).unwrap();
        fs::create_dir_all(repo.join("client/icons")).unwrap();
        let item = "[item.rag]\nname = \"Rag\"\nexamine = \"E\"\nmodel = \"rag.tscn\"\n";
        fs::write(content.join("data/i.toml"), item).unwrap();
        let defs = load_defs(&content).unwrap();
        let missing = missing_models(&content, &defs);
        let lines: Vec<String> = missing.iter().map(ToString::to_string).collect();
        assert_eq!(
            lines,
            [
                "item.rag: client/models/rag.tscn does not exist",
                "item.rag: client/icons/rag.png does not exist (render the icons)",
            ]
        );
        fs::write(repo.join("client/models/rag.tscn"), "").unwrap();
        fs::write(repo.join("client/icons/rag.png"), "").unwrap();
        assert!(missing_models(&content, &defs).is_empty());

        let hat = format!(
            "{item}actions = [\"Wear\"]
wear = {{ slot = \"head\", model = \"worn.tscn\" }}
"
        );
        fs::write(content.join("data/i.toml"), hat).unwrap();
        let defs = load_defs(&content).unwrap();
        let lines: Vec<String> = missing_models(&content, &defs)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(lines, ["item.rag: client/models/worn.tscn does not exist"]);
        fs::remove_dir_all(repo).unwrap();
    }
}
