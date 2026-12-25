//! The JSON Schemas of the content files (`content/schemas/`), made from the types that read them.

use crate::diag::{Category, Diagnostic};
use shared::content::schema::{
    DATA_SCHEMA_FILE, REGIONS_SCHEMA_FILE, SCHEMA_DIR, UI_SCHEMA_FILE, ZONES_SCHEMA_FILE,
    data_schema, regions_schema, ui_schema, zones_schema,
};
use std::fs;
use std::path::Path;

fn files() -> [(String, String); 4] {
    [
        (format!("{SCHEMA_DIR}/{DATA_SCHEMA_FILE}"), data_schema()),
        (format!("{SCHEMA_DIR}/{ZONES_SCHEMA_FILE}"), zones_schema()),
        (
            format!("{SCHEMA_DIR}/{REGIONS_SCHEMA_FILE}"),
            regions_schema(),
        ),
        (format!("{SCHEMA_DIR}/{UI_SCHEMA_FILE}"), ui_schema()),
    ]
}

/// Out-of-date schemas. Only checked once a `schemas/` folder exists, as with the script typings.
pub fn problems(root: &Path) -> Vec<Diagnostic> {
    if !root.join(SCHEMA_DIR).is_dir() {
        return Vec::new();
    }
    files()
        .into_iter()
        .filter_map(|(file, wanted)| {
            // A checkout may have changed the line ends.
            let written = fs::read_to_string(root.join(&file)).unwrap_or_default();
            let current = written.replace("\r\n", "\n") == wanted;
            let message = "out of date; run with --write";
            (!current).then(|| Diagnostic::new(Category::Schema, message).in_file(file))
        })
        .collect()
}

pub fn write(root: &Path) -> Result<(), Vec<Diagnostic>> {
    let write = |file: &str, text: &str| -> std::io::Result<()> {
        let path = root.join(file);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, text)
    };
    let mut failed = Vec::new();
    for (file, text) in files() {
        if let Err(e) = write(&file, &text) {
            let message = format!("cannot write: {e}");
            failed.push(Diagnostic::new(Category::Schema, message).in_file(file));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed)
    }
}
