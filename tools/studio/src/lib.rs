//! `studio`: one cross-platform entry point for the checks developers and CI run.

pub mod check;
pub mod doctor;
pub mod godot;

use std::path::{Path, PathBuf};

/// The workspace root: the nearest parent of the current directory that holds `tools/studio`.
pub fn find_root() -> Option<PathBuf> {
    let start = std::env::current_dir().ok()?;
    start
        .ancestors()
        .find(|dir| is_root(dir))
        .map(Path::to_path_buf)
}

fn is_root(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file() && dir.join("tools").join("studio").is_dir()
}
