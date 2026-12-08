//! Validates `content/` and maintains its id lock. Exit codes: 0 fine, 1 problems found, 2 bad arguments.

mod assets;
mod scripts;

use shared::content::{Content, ContentError, Defs, IdLock, Kind, LOCK_FILE, load_defs};
use shared::map::load_maps;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: content-check [--content <dir>] [--init | --write | --rename <old> <new> | --retire <key>]
  (no action)  validate the content and its ids
  --init       create ids.lock (only when there is none)
  --write      give new keys their ids and rewrite the script typings
  --rename     move an id to a renamed key (rename it in the data first)
  --retire     park the id of a removed key for good";

enum Action {
    Check,
    Init,
    Write,
    Rename(String, String),
    Retire(String),
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<(PathBuf, Action), String> {
    let mut root = PathBuf::from("content");
    let mut action = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        let next = match arg.as_str() {
            "--content" => {
                root = PathBuf::from(value()?);
                continue;
            }
            "--init" => Action::Init,
            "--write" => Action::Write,
            "--rename" => Action::Rename(value()?, value()?),
            "--retire" => Action::Retire(value()?),
            other => return Err(format!("unknown argument {other:?}")),
        };
        if action.replace(next).is_some() {
            return Err("only one action at a time".into());
        }
    }
    Ok((root, action.unwrap_or(Action::Check)))
}

fn main() -> ExitCode {
    let (root, action) = match parse_args(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&root, action) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            let s = if problems.len() == 1 { "" } else { "s" };
            eprintln!("{} problem{s} in {}", problems.len(), root.display());
            ExitCode::FAILURE
        }
    }
}

fn definitions(root: &Path) -> Result<Defs, Vec<String>> {
    load_defs(root).map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

fn read_lock(root: &Path) -> Result<IdLock, Vec<String>> {
    let text = fs::read_to_string(root.join(LOCK_FILE))
        .map_err(|e| vec![format!("{LOCK_FILE}: cannot read: {e}")])?;
    IdLock::parse(&text)
        .map_err(|errors| errors.iter().map(|e| format!("{LOCK_FILE}: {e}")).collect())
}

/// Replace the lock in one step, so an interrupted run cannot leave half a file.
fn write_lock(root: &Path, lock: &IdLock) -> Result<(), Vec<String>> {
    let temp = root.join(format!("{LOCK_FILE}.tmp"));
    fs::write(&temp, lock.to_text())
        .and_then(|()| fs::rename(&temp, root.join(LOCK_FILE)))
        .map_err(|e| vec![format!("{LOCK_FILE}: cannot write: {e}")])
}

fn run(root: &Path, action: Action) -> Result<(), Vec<String>> {
    let prefixed = |message: String| vec![format!("{LOCK_FILE}: {message}")];
    match action {
        Action::Check => {
            let messages = |errors: Vec<ContentError>| {
                errors.iter().map(ToString::to_string).collect::<Vec<_>>()
            };
            let content = Content::load(root).map_err(messages)?;
            let map = load_maps(root, &content.defs).map_err(messages)?;
            let mut problems = scripts::problems(root, &content);
            problems.extend(assets::problems(root));
            problems.extend(assets::missing_models(root, &content.defs));
            if !problems.is_empty() {
                return Err(problems);
            }
            let counts: Vec<String> = Kind::ALL
                .iter()
                .map(|k| format!("{} {}", content.defs.keys(*k).count(), k.prefix()))
                .collect();
            println!("OK: {}, {} map square", counts.join(", "), map.squares);
        }
        Action::Init | Action::Write => {
            let mut lock = if matches!(action, Action::Init) {
                if root.join(LOCK_FILE).exists() {
                    return Err(prefixed("already exists; use --write".into()));
                }
                IdLock::default()
            } else {
                read_lock(root)?
            };
            let added = lock
                .assign(&definitions(root)?)
                .map_err(|errors| errors.into_iter().flat_map(prefixed).collect::<Vec<_>>())?;
            write_lock(root, &lock)?;
            for (key, id) in &added {
                println!("{key} = {id}");
            }
            scripts::write_typings(root)?;
            println!("OK: {} new id(s)", added.len());
        }
        Action::Rename(old, new) => {
            let mut lock = read_lock(root)?;
            lock.rename(&definitions(root)?, &old, &new)
                .map_err(prefixed)?;
            write_lock(root, &lock)?;
            println!("OK: {old} is now {new}");
        }
        Action::Retire(key) => {
            let mut lock = read_lock(root)?;
            lock.retire(&definitions(root)?, &key).map_err(prefixed)?;
            write_lock(root, &lock)?;
            println!("OK: retired {key}");
        }
    }
    Ok(())
}
