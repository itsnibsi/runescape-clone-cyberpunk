//! Server scripts: they must load as the server will load them, and their typings must match the content.

use server::script::{ScriptHost, TYPINGS_FILE, definitions, read_sources};
use shared::content::Content;
use std::fs;
use std::path::Path;

pub fn problems(root: &Path, content: &Content) -> Vec<String> {
    let sources = match read_sources(root) {
        Ok(sources) => sources,
        Err(e) => return vec![format!("scripts: cannot read: {e}")],
    };
    if sources.is_empty() {
        return Vec::new();
    }
    let mut problems = ScriptHost::load(&sources, content)
        .err()
        .unwrap_or_default();
    // A checkout may have changed the line ends.
    let written = fs::read_to_string(root.join(TYPINGS_FILE)).unwrap_or_default();
    if written.replace("\r\n", "\n") != definitions(content) {
        problems.push(format!("{TYPINGS_FILE}: out of date; run with --write"));
    }
    problems
}

/// Rewrite the typings, when there are scripts to type.
pub fn write_typings(root: &Path) -> Result<(), Vec<String>> {
    let content = Content::load(root)
        .map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
    if read_sources(root).is_ok_and(|sources| sources.is_empty()) {
        return Ok(());
    }
    let file = root.join(TYPINGS_FILE);
    let write = || -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&file, definitions(&content))
    };
    write().map_err(|e| vec![format!("{TYPINGS_FILE}: cannot write: {e}")])
}
