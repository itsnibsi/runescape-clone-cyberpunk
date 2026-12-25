//! Validates `content/` and maintains its id lock. Exit codes: 0 fine, 1 problems found, 2 bad arguments.
#![forbid(unsafe_code)]

mod assets;
mod diag;
mod index;
mod layout;
mod quest;
mod schemas;
mod scripts;
mod semantic;
mod world;

use diag::{Category, Diagnostic, from_errors};
use shared::content::{Content, Defs, IdLock, Kind, LOCK_FILE, load_defs};
use shared::map::load_maps;
use shared::map_edit::{FileStyle, write_square};
use shared::ui::load_ui;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: content-check [--content <dir>] [--json] [--init | --write | --rename <old> <new> | --retire <key>]
  (no action)  validate the content and its ids
  --json       print one JSON document (ok, output, diagnostics with LN-CONTENT-* codes, counts) instead of text
  --world      only the world checks (reachability, ways between levels, anchors), with a summary: `studio world-doctor`
  --layout     town-planner lint of the built maps (slopes, track grade, overlaps, walled-off ground, pinch corridors, lamps); `--area x0,y0,x1,y1` limits it
  --index      print the content index (every definition, its file, and what refers to it) as JSON
  --quests     print one graph per quest (stages, script sites, advance edges) as JSON
  --init       create ids.lock (only when there is none)
  --write      give new keys their ids, rewrite the script typings and the schemas, tidy
               hand-edited maps, then check everything
  --rename     move an id to a renamed key (rename it in the data first)
  --retire     park the id of a removed key for good";

enum Action {
    Check,
    World,
    Layout(Option<(i32, i32, i32, i32)>),
    Index,
    Quests,
    Init,
    Write,
    Rename(String, String),
    Retire(String),
}

struct Options {
    root: PathBuf,
    action: Action,
    json: bool,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut root = PathBuf::from("content");
    let mut json = false;
    let mut action = None;
    let mut area = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        let next = match arg.as_str() {
            "--content" => {
                root = PathBuf::from(value()?);
                continue;
            }
            "--json" => {
                json = true;
                continue;
            }
            "--world" => Action::World,
            "--layout" => Action::Layout(None),
            "--area" => {
                area = Some(layout::parse_area(&value()?)?);
                continue;
            }
            "--index" => Action::Index,
            "--quests" => Action::Quests,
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
    if let (Some(Action::Layout(slot)), Some(a)) = (action.as_mut(), area) {
        *slot = Some(a);
    }
    Ok(Options {
        root,
        action: action.unwrap_or(Action::Check),
        json,
    })
}

fn main() -> ExitCode {
    let Options { root, action, json } = match parse_args(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let mut counts = None;
    let mut result = run(&root, action, &mut counts);
    if let Err(problems) = &mut result {
        diag::locate(&root, problems);
    }
    if json {
        let (ok, output, problems) = match &result {
            Ok(lines) => (true, lines.as_slice(), &[][..]),
            Err(problems) => (false, &[][..], problems.as_slice()),
        };
        let mut document = serde_json::json!({
            "ok": ok,
            "output": output,
            "diagnostics": problems.iter().map(Diagnostic::json).collect::<Vec<_>>(),
        });
        if let Some(counts) = counts.filter(|_| ok) {
            document["counts"] = counts;
        }
        println!("{document}");
        return if ok {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    match result {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            let left = unwritten(&root);
            if !left.is_empty() {
                println!("{} still to write:", left.len());
                for place in left {
                    println!("  {place}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(problems) => {
            // What to do is said once for a run of the same sort.
            for (at, problem) in problems.iter().enumerate() {
                eprintln!("{problem}");
                let next = problems.get(at + 1).map(|p| p.category);
                if next != Some(problem.category) {
                    eprintln!("  fix: {}", problem.category.action());
                }
            }
            let s = if problems.len() == 1 { "" } else { "s" };
            eprintln!("{} problem{s} in {}", problems.len(), root.display());
            ExitCode::FAILURE
        }
    }
}

/// Texts in data and scripts that still say TODO, as `file:line: text`. They work, so they stop nothing.
fn unwritten(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut folders = vec![root.join("data"), root.join("scripts/server")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            let file = path.strip_prefix(root).unwrap_or(&path).to_string_lossy();
            let file = file.replace('\\', "/");
            for (number, line) in (1..).zip(text.lines()) {
                if line.contains("\"TODO") {
                    out.push(format!("{file}:{number}: {}", line.trim()));
                }
            }
        }
    }
    out.sort();
    out
}

fn definitions(root: &Path) -> Result<Defs, Vec<Diagnostic>> {
    load_defs(root).map_err(from_errors)
}

fn lock_problem(message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(Category::Lock, message).in_file(LOCK_FILE)
}

fn read_lock(root: &Path) -> Result<IdLock, Vec<Diagnostic>> {
    let text = fs::read_to_string(root.join(LOCK_FILE))
        .map_err(|e| vec![lock_problem(format!("cannot read: {e}"))])?;
    IdLock::parse(&text).map_err(|errors| errors.iter().map(|e| lock_problem(e.clone())).collect())
}

/// Write every map square that a hand or a script edited the way the editor would, and say which.
fn tidy_maps(root: &Path) -> Result<Vec<String>, Vec<Diagnostic>> {
    let mut tidied = Vec::new();
    for map in shared::map::read_squares(root).map_err(from_errors)? {
        let name = shared::map::file_name_of(map.square.0, map.square.1, map.level);
        let path = root.join("maps").join(&name);
        let fail = |e: std::io::Error| vec![lock_problem(format!("maps/{name}: {e}"))];
        let text = fs::read_to_string(&path).map_err(fail)?;
        let written = write_square(&map, &FileStyle::of(&text));
        if written != text {
            fs::write(&path, written).map_err(fail)?;
            tidied.push(name);
        }
    }
    Ok(tidied)
}

/// Replace the lock in one step, so an interrupted run cannot leave half a file.
fn write_lock(root: &Path, lock: &IdLock) -> Result<(), Vec<Diagnostic>> {
    let temp = root.join(format!("{LOCK_FILE}.tmp"));
    fs::write(&temp, lock.to_text())
        .and_then(|()| fs::rename(&temp, root.join(LOCK_FILE)))
        .map_err(|e| vec![lock_problem(format!("cannot write: {e}"))])
}

/// The lines to print on success, or what is wrong. A clean check also leaves its `counts`
/// (definitions per kind, plus `map_square`) for `--json`.
fn run(
    root: &Path,
    action: Action,
    json_counts: &mut Option<serde_json::Value>,
) -> Result<Vec<String>, Vec<Diagnostic>> {
    let mut out = Vec::new();
    let prefixed = |message: String| vec![lock_problem(message)];
    match action {
        Action::Check => {
            let content = Content::load(root).map_err(from_errors)?;
            let map = load_maps(root, &content.defs).map_err(from_errors)?;
            let mut problems = scripts::problems(root, &content);
            if let Err(errors) = load_ui(root, &content.defs.containers) {
                problems.extend(from_errors(errors));
            }
            problems.extend(schemas::problems(root));
            if let Err(why) = shared::exchange::load(root) {
                problems.extend(prefixed(why));
            }
            problems.extend(assets::problems(root));
            problems.extend(assets::missing_models(root, &content.defs));
            problems.extend(semantic::icon_formats(root, &content.defs));
            problems.extend(semantic::recipe_cycles(&content.defs));
            problems.extend(world::instances(root, &map, &content.defs));
            problems.extend(world::broken_climbs(&map, &content.defs));
            problems.extend(world::anchors(root, &map, &content.defs));
            problems.extend(world::regions(root, &map));
            if !problems.is_empty() {
                return Err(problems);
            }
            let counts: Vec<String> = Kind::ALL
                .iter()
                .map(|k| format!("{} {}", content.defs.keys(*k).count(), k.prefix()))
                .collect();
            let mut by_kind = serde_json::Map::new();
            for kind in Kind::ALL {
                by_kind.insert(
                    kind.prefix().to_string(),
                    content.defs.keys(kind).count().into(),
                );
            }
            by_kind.insert("map_square".to_string(), map.squares.into());
            *json_counts = Some(by_kind.into());
            out.push(format!(
                "OK: {}, {} map square",
                counts.join(", "),
                map.squares
            ));
        }
        Action::World => {
            let content = Content::load(root).map_err(from_errors)?;
            let map = load_maps(root, &content.defs).map_err(from_errors)?;
            let mut problems = world::instances(root, &map, &content.defs);
            problems.extend(world::broken_climbs(&map, &content.defs));
            problems.extend(world::anchors(root, &map, &content.defs));
            problems.extend(world::regions(root, &map));
            if !problems.is_empty() {
                return Err(problems);
            }
            out.push(world::summary(&map, &content.defs));
        }
        Action::Layout(area) => {
            let content = Content::load(root).map_err(from_errors)?;
            let map = load_maps(root, &content.defs).map_err(from_errors)?;
            out.extend(layout::run(root, &map, &content.defs, area)?);
        }
        Action::Index => {
            let content = Content::load(root).map_err(from_errors)?;
            let index = index::build(root, &content)
                .map_err(|e| vec![Diagnostic::new(Category::Syntax, e)])?;
            out.push(index.to_string());
        }
        Action::Quests => {
            let content = Content::load(root).map_err(from_errors)?;
            let graph = quest::build(root, &content)
                .map_err(|e| vec![Diagnostic::new(Category::Syntax, e)])?;
            out.push(graph.to_string());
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
            out.extend(added.iter().map(|(key, id)| format!("{key} = {id}")));
            scripts::write_typings(root)?;
            schemas::write(root)?;
            let tidied = tidy_maps(root)?;
            out.extend(tidied.iter().map(|name| format!("tidied maps/{name}")));
            if matches!(action, Action::Init) {
                out.push(format!("OK: {} new id(s)", added.len()));
            } else {
                // Written is not the same as right: say OK only once everything has been checked.
                out.push(format!("{} new id(s)", added.len()));
                out.extend(run(root, Action::Check, json_counts)?);
            }
        }
        Action::Rename(old, new) => {
            let mut lock = read_lock(root)?;
            lock.rename(&definitions(root)?, &old, &new)
                .map_err(prefixed)?;
            write_lock(root, &lock)?;
            out.push(format!("OK: {old} is now {new}"));
        }
        Action::Retire(key) => {
            let mut lock = read_lock(root)?;
            lock.retire(&definitions(root)?, &key).map_err(prefixed)?;
            write_lock(root, &lock)?;
            out.push(format!("OK: retired {key}"));
        }
    }
    Ok(out)
}
