//! Building the neon kits, and looking at the world they stand in.

use crate::godot;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

const SCRIPTS: &str = "tools/blender/neon";
/// What the kits share, not a kit itself.
const SHARED: &str = "nk";
/// A run stops at its first place after about this long; the tour itself takes some 3 s a place.
const LOOK_LIMIT_SECS: u64 = 240;

/// The kits there are, by name, sorted.
pub fn kits(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join(SCRIPTS))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_stem()?.to_str()?.to_owned();
            (path.extension()? == "py" && name != SHARED).then_some(name)
        })
        .collect();
    found.sort();
    found
}

fn changed(path: &Path) -> Option<SystemTime> {
    path.metadata().ok()?.modified().ok()
}

/// Runs a step and says how it went; its output is shown only when it fails.
fn step(what: &str, command: &mut Command) -> bool {
    match command.output() {
        // Blender reports a script that raised as a success, so the traceback is what tells.
        Ok(out)
            if out.status.success()
                && !String::from_utf8_lossy(&out.stderr).contains("Traceback") =>
        {
            println!("ok    {what}");
            true
        }
        Ok(out) => {
            let text = [out.stdout, out.stderr].concat();
            let text = String::from_utf8_lossy(&text);
            let lines: Vec<&str> = text.lines().collect();
            for line in &lines[lines.len().saturating_sub(25)..] {
                println!("  {line}");
            }
            println!("FAIL  {what}");
            false
        }
        Err(why) => {
            println!("FAIL  {what} (cannot start: {why})");
            false
        }
    }
}

/// `studio art neon [kit...]`: the signs if their script is newer than they are, then the kits, then Godot's import.
pub fn neon(root: &Path, asked: &[String]) -> bool {
    let all = kits(root);
    if let Some(unknown) = asked.iter().find(|name| !all.contains(name)) {
        println!(
            "FAIL  there is no kit `{unknown}`; there are: {}",
            all.join(", ")
        );
        return false;
    }
    let signs = root.join("client/models/neon/materials/signs.png");
    let script = root.join("tools/art/make_signs.py");
    if changed(&script) > changed(&signs)
        && !step(
            "signs",
            Command::new("python").arg(&script).current_dir(root),
        )
    {
        return false;
    }
    let blender = std::env::var("BLENDER").unwrap_or_else(|_| "blender".to_owned());
    let chosen = if asked.is_empty() { &all[..] } else { asked };
    for kit in chosen {
        let file = root.join(SCRIPTS).join(format!("{kit}.py"));
        let mut command = Command::new(&blender);
        command
            .args(["-b", "--python"])
            .arg(file)
            .arg("--")
            .current_dir(root);
        if !step(kit, &mut command) {
            return false;
        }
    }
    step(
        "import",
        Command::new(godot::godot_binary())
            .arg("--headless")
            .arg("--path")
            .arg(root.join("client"))
            .arg("--import"),
    )
}

/// The arguments of the photograph run: the sheet's path first, then which places.
fn look_args(sheet: &Path, asked: &[String]) -> Vec<String> {
    let mut args = vec![
        sheet.to_string_lossy().into_owned(),
        "--window=1600x900".to_owned(),
    ];
    let (flags, names): (Vec<&String>, Vec<&String>) =
        asked.iter().partition(|a| a.starts_with("--"));
    if !flags.iter().any(|f| f.starts_with("--tour=")) {
        args.push("--tour=world.txt".to_owned());
    }
    args.extend(flags.into_iter().cloned());
    if !names.is_empty() {
        let names: Vec<&str> = names.into_iter().map(String::as_str).collect();
        args.push(format!("--stops={}", names.join(",")));
    }
    args
}

/// `studio look [name...]`: a picture of each place, and one sheet of them all, in `target/look/`.
pub fn look(root: &Path, asked: &[String]) -> bool {
    let folder: PathBuf = root.join("target").join("look");
    if let Err(why) = std::fs::create_dir_all(&folder) {
        println!("FAIL  look (cannot make {}: {why})", folder.display());
        return false;
    }
    let outcome = godot::run(
        &godot::godot_binary(),
        root,
        godot::Mode::Shot,
        &look_args(&folder.join("sheet.png"), asked),
        Some(LOOK_LIMIT_SECS),
    );
    for line in &outcome.output {
        println!("{line}");
    }
    outcome.ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_choose_places_and_flags_pass_through() {
        let asked = ["market", "acres", "--tour=mine.txt"].map(str::to_owned);
        let args = look_args(Path::new("sheet.png"), &asked);
        assert_eq!(
            args,
            [
                "sheet.png",
                "--window=1600x900",
                "--tour=mine.txt",
                "--stops=market,acres"
            ]
        );
        assert!(look_args(Path::new("s.png"), &[]).contains(&"--tour=world.txt".to_owned()));
    }

    #[test]
    fn the_shared_pieces_are_not_a_kit() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let found = kits(&root);
        assert!(found.contains(&"street".to_owned()));
        assert!(!found.contains(&SHARED.to_owned()));
    }
}
