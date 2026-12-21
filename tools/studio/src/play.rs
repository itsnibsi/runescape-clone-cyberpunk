//! `studio play`: build the server and the client extension, import assets, then start the game the way F5 does.
//! `studio edit`: open the Godot editor on the client project.

use std::path::Path;
use std::process::{Command, Stdio};

/// What Godot gets: the project, then the game's own arguments after `--` (the server path comes first so `rest` can override it).
pub fn godot_args(root: &Path, rest: &[String]) -> Vec<String> {
    let mut args = vec![
        "--path".to_string(),
        root.join("client").to_string_lossy().into_owned(),
        "--".to_string(),
        crate::godot::server_arg(),
    ];
    args.extend(rest.iter().cloned());
    args
}

/// What Godot gets to import assets and exit. Imports are not in git, so a model that arrived with a pull or a merge
/// draws as a pink box until this has run.
pub fn import_args(root: &Path) -> Vec<String> {
    vec![
        "--headless".to_string(),
        "--path".to_string(),
        root.join("client").to_string_lossy().into_owned(),
        "--import".to_string(),
    ]
}

/// Godot's first import in a fresh checkout does not write every `.import` file (a font then fails to load); a second
/// pass does. Running it twice costs seconds on an up-to-date project.
fn import(binary: &str, root: &Path) -> Result<(), String> {
    import_once(binary, root)?;
    import_once(binary, root)
}

fn import_once(binary: &str, root: &Path) -> Result<(), String> {
    let status = Command::new(binary)
        .args(import_args(root))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| {
            format!("cannot start `{binary}`: {error}; set GODOT to the Godot executable")
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "`{binary} --headless --path client --import` ended with {status}"
        ))
    }
}

/// What Godot gets to open the editor on the project.
pub fn editor_args(root: &Path) -> Vec<String> {
    vec![
        "--editor".to_string(),
        "--path".to_string(),
        root.join("client").to_string_lossy().into_owned(),
    ]
}

/// Starts Godot (`GODOT`, else `godot` on the path) and returns without waiting. True when it could not start.
pub fn edit(root: &Path, rest: &[String]) -> bool {
    let (chosen, _) = split_godot(rest);
    let binary = chosen.unwrap_or_else(crate::godot::godot_binary);
    match spawn(&binary, editor_args(root)) {
        Ok(()) => {
            println!("ok    edit (started {binary})");
            false
        }
        Err(message) => {
            println!("FAIL  edit ({message})");
            true
        }
    }
}

fn spawn(binary: &str, args: Vec<String>) -> Result<(), String> {
    Command::new(binary)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| {
            format!("cannot start `{binary}`: {error}; set GODOT to the Godot executable")
        })
}

/// Takes `--godot <exe>` out of the arguments (the editor says which Godot it is), leaving the game's own.
pub fn split_godot(rest: &[String]) -> (Option<String>, Vec<String>) {
    match rest.iter().position(|a| a == "--godot") {
        Some(at) if at + 1 < rest.len() => {
            let mut others = rest.to_vec();
            let binary = others.remove(at + 1);
            others.remove(at);
            (Some(binary), others)
        }
        _ => (None, rest.to_vec()),
    }
}

/// `--fast` takes the release server: it listens in about 0.16 s, where the debug one takes about 1.4 s to parse
/// content (measured 2026-12-21, `docs/tech/performance.md`). Returns whether it was asked for, and the other arguments.
pub fn split_fast(rest: &[String]) -> (bool, Vec<String>) {
    let fast = rest.iter().any(|a| a == "--fast");
    (
        fast,
        rest.iter().filter(|a| *a != "--fast").cloned().collect(),
    )
}

/// The `--server=` argument for the release server.
pub fn fast_server_arg() -> String {
    let exe = if cfg!(windows) { ".exe" } else { "" };
    format!("--server=../target/release/server{exe}")
}

/// Builds, then starts Godot and returns without waiting for it. True when something failed.
pub fn run(root: &Path, rest: &[String]) -> bool {
    let (chosen, rest) = split_godot(rest);
    let (fast, mut rest) = split_fast(&rest);
    if crate::check::run_all(root, &crate::check::build_steps(), false) {
        return true;
    }
    if fast {
        if crate::check::run_all(root, &crate::check::fast_server_steps(), false) {
            return true;
        }
        // The game's own arguments come after the debug server path, so this one wins.
        rest.insert(0, fast_server_arg());
    }
    let binary = chosen.unwrap_or_else(crate::godot::godot_binary);
    if let Err(message) = import(&binary, root) {
        println!("FAIL  import ({message})");
        return true;
    }
    println!("ok    import");
    match spawn(&binary, godot_args(root, &rest)) {
        Ok(()) => {
            println!("ok    play (started {binary})");
            false
        }
        Err(message) => {
            println!("FAIL  play ({message})");
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_editor_opens_on_the_client_project() {
        let args = editor_args(Path::new("/p"));
        assert_eq!(args[0], "--editor");
        assert_eq!(args[1], "--path");
        assert!(args[2].replace('\\', "/").ends_with("p/client"));
    }

    #[test]
    fn assets_are_imported_headless_in_the_client_project() {
        let args = import_args(Path::new("/p"));
        assert_eq!(args[0], "--headless");
        assert!(args[2].replace('\\', "/").ends_with("p/client"));
        assert_eq!(args[3], "--import");
    }

    #[test]
    fn fast_is_taken_out_of_the_game_arguments_and_points_at_the_release_server() {
        let (fast, others) = split_fast(&["--at=market".to_string(), "--fast".to_string()]);
        assert!(fast);
        assert_eq!(others, ["--at=market"]);
        assert!(!split_fast(&[]).0);
        assert!(fast_server_arg().starts_with("--server=../target/release/server"));
    }

    #[test]
    fn a_missing_godot_is_a_message_not_a_panic() {
        let why = spawn("studio-no-such-godot", vec![]).unwrap_err();
        assert!(why.contains("cannot start `studio-no-such-godot`"));
    }

    #[test]
    fn the_godot_option_is_taken_out_wherever_it_is() {
        let a = |parts: &[&str]| parts.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        assert_eq!(
            split_godot(&a(&["--name=ada", "--godot", "/g/godot", "--at=x"])),
            (Some("/g/godot".to_string()), a(&["--name=ada", "--at=x"]))
        );
        assert_eq!(split_godot(&a(&["--x"])), (None, a(&["--x"])));
        assert_eq!(split_godot(&a(&["--godot"])), (None, a(&["--godot"])));
    }

    #[test]
    fn the_game_gets_the_client_project_and_the_server_path_before_extra_arguments() {
        let args = godot_args(Path::new("/p"), &["--name=ada".to_string()]);
        assert_eq!(args[0], "--path");
        assert!(args[1].replace('\\', "/").ends_with("p/client"));
        assert_eq!(args[2], "--");
        assert!(args[3].starts_with("--server=../target/debug/server"));
        assert_eq!(args[4], "--name=ada");
        assert_eq!(args.len(), 5);
    }
}
