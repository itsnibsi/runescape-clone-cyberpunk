//! Every file under `client/assets/third_party/` must be listed in its `THIRD_PARTY.md` (CLAUDE.md §8).

use shared::content::Defs;
use std::fs;
use std::path::Path;

const LIST: &str = "THIRD_PARTY.md";

/// Problems with the third-party assets of the repository holding `content_root`. A tree without any is fine.
pub fn problems(content_root: &Path) -> Vec<String> {
    let dir = content_root.join("../client/assets/third_party");
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut files = Vec::new();
    if let Err(e) = collect(&dir, "", &mut files) {
        return vec![format!("third-party assets: cannot read: {e}")];
    }
    files.sort();
    let text = match fs::read_to_string(dir.join(LIST)) {
        Ok(text) => text,
        Err(_) if files.is_empty() => return Vec::new(),
        Err(e) => return vec![format!("{LIST}: cannot read: {e}")],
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
        .map(|file| format!("{LIST}: {file}: not listed"));
    let missing = listed
        .iter()
        .filter(|entry| !files.iter().any(|file| covers(entry, file)))
        .map(|entry| format!("{LIST}: {entry}: listed but missing"));
    unlisted.chain(missing).collect()
}

/// NPCs whose model is not in `client/models/` of the repository holding `content_root`. Object models are checked by
/// the map exporter, which also measures them.
pub fn missing_models(content_root: &Path, defs: &Defs) -> Vec<String> {
    let dir = content_root.join("../client/models");
    if !dir.is_dir() {
        return Vec::new();
    }
    defs.npcs
        .iter()
        .filter(|(_, npc)| !dir.join(&npc.model).is_file())
        .map(|(key, npc)| format!("{key}: client/models/{} does not exist", npc.model))
        .collect()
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
