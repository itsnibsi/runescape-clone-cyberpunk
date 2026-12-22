//! Server scripts: they must load as the server will load them, and their typings must match the content.

use crate::diag::{Category, Diagnostic};
use server::script::{ScriptHost, TYPINGS_FILE, definitions, read_sources};
use shared::content::Content;
use std::fs;
use std::path::Path;

fn script(message: String) -> Diagnostic {
    Diagnostic::new(Category::Script, message)
}

/// `quests/crossing.luau:12: message` with its file and line apart.
fn placed(said: &str) -> Diagnostic {
    let apart = said.split_once(".luau:").and_then(|(file, rest)| {
        let (line, message) = rest.split_once(':')?;
        Some((file, line.parse().ok()?, message.trim()))
    });
    match apart {
        Some((file, line, message)) => {
            let mut one = script(message.into()).in_file(format!("scripts/server/{file}.luau"));
            one.line = Some(line);
            one
        }
        None => script(said.into()),
    }
}

pub fn problems(root: &Path, content: &Content) -> Vec<Diagnostic> {
    let sources = match read_sources(root) {
        Ok(sources) => sources,
        Err(e) => return vec![script(format!("scripts: cannot read: {e}"))],
    };
    if sources.is_empty() {
        return Vec::new();
    }
    let mut problems: Vec<Diagnostic> = ScriptHost::load(&sources, content)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|message| placed(&message))
        .collect();
    // A checkout may have changed the line ends.
    let written = fs::read_to_string(root.join(TYPINGS_FILE)).unwrap_or_default();
    if written.replace("\r\n", "\n") != definitions(content) {
        let message = "out of date; run with --write";
        problems.push(Diagnostic::new(Category::Typings, message).in_file(TYPINGS_FILE));
    }
    problems
}

/// Rewrite the typings, when there are scripts to type.
pub fn write_typings(root: &Path) -> Result<(), Vec<Diagnostic>> {
    let content = Content::load(root).map_err(crate::diag::from_errors)?;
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
    write().map_err(|e| {
        vec![Diagnostic::new(Category::Typings, format!("cannot write: {e}")).in_file(TYPINGS_FILE)]
    })
}
