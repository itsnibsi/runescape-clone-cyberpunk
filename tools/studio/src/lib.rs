//! `studio`: one cross-platform entry point for the checks developers and CI run.
#![forbid(unsafe_code)]

pub mod art;
pub mod bot;
pub mod changed;
pub mod check;
pub mod doctor;
pub mod godot;
pub mod new;
pub mod plans;
pub mod play;
pub mod route_client;

use std::path::{Path, PathBuf};

/// The workspace root: the nearest parent of the current directory that holds `tools/studio`.
pub fn find_root() -> Option<PathBuf> {
    find_root_from(&std::env::current_dir().ok()?)
}

/// The nearest parent of `start` (or `start` itself) that holds `tools/studio`.
pub fn find_root_from(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| is_root(dir))
        .map(Path::to_path_buf)
}

/// Takes a leading `--root <dir>` off the arguments. The Godot editor cannot set a child's working
/// directory, so it says where the project is instead. `Err` when the directory is missing.
pub fn split_root(args: &[String]) -> Result<(Option<PathBuf>, &[String]), String> {
    match args {
        [flag, dir, rest @ ..] if flag == "--root" => Ok((Some(PathBuf::from(dir)), rest)),
        [flag] if flag == "--root" => Err("--root needs a directory".to_string()),
        _ => Ok((None, args)),
    }
}

/// Whether `dir` itself is a project folder.
pub fn is_root(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file() && dir.join("tools").join("studio").is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn a_leading_root_flag_is_taken_off() {
        let a = args(&["--root", "/p", "check", "--json"]);
        let (root, rest) = split_root(&a).unwrap();
        assert_eq!(root, Some(PathBuf::from("/p")));
        assert_eq!(rest, &a[2..]);
        let b = args(&["check", "--root", "x"]);
        assert_eq!(split_root(&b).unwrap(), (None, &b[..]));
        assert!(split_root(&args(&["--root"])).is_err());
    }
}
