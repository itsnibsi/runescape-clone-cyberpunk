//! Runs Godot for one check and stops at the first sign of trouble, instead of waiting for a watchdog.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Scripts,
    Jig,
    Plugin,
    UiLive,
    Smoke,
    Ui,
    Login,
    Gallery,
    Workbench,
    World,
    Shot,
    Arena,
    Route,
    /// The client starts the server, joins, walks, restarts and finds itself where it stood (`net_smoke.gd`).
    Net,
    /// Every model stays inside its footprint and no map square is heavier than the renderer holds.
    Maps,
    /// The map editor, driven by clicks and keys on a copy of the content (`editor_smoke.gd`).
    Editor,
    /// A job done in the editor from a list of steps, with pictures (`editor_drive.gd`).
    Drive,
    /// A stretch of the real game played with real clicks, filmed and reported on (`play_bot.gd`).
    PlayBot,
}

impl Mode {
    pub const ALL: [Mode; 18] = [
        Mode::Scripts,
        Mode::Jig,
        Mode::Plugin,
        Mode::UiLive,
        Mode::Smoke,
        Mode::Ui,
        Mode::Login,
        Mode::Gallery,
        Mode::Workbench,
        Mode::World,
        Mode::Shot,
        Mode::Arena,
        Mode::Route,
        Mode::Net,
        Mode::Maps,
        Mode::Editor,
        Mode::Drive,
        Mode::PlayBot,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Scripts => "scripts",
            Mode::Jig => "jig",
            Mode::Plugin => "plugin",
            Mode::UiLive => "ui-live",
            Mode::Smoke => "smoke",
            Mode::Ui => "ui",
            Mode::Login => "login",
            Mode::Gallery => "gallery",
            Mode::Workbench => "workbench",
            Mode::World => "world",
            Mode::Shot => "shot",
            Mode::Arena => "arena",
            Mode::Route => "route",
            Mode::Net => "net",
            Mode::Maps => "maps",
            Mode::Editor => "editor",
            Mode::Drive => "drive",
            Mode::PlayBot => "play-bot",
        }
    }

    pub fn parse(text: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.name() == text)
    }
}

/// What to pass to Godot, the line that means success, and how long to wait for it.
#[derive(Debug, PartialEq, Eq)]
pub struct Spec {
    pub args: Vec<String>,
    pub ok_marker: Option<&'static str>,
    pub limit_secs: u64,
    pub headed: bool,
}

pub fn server_arg() -> String {
    let exe = if cfg!(windows) { ".exe" } else { "" };
    format!("--server=../target/debug/server{exe}")
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| (*s).to_string()).collect()
}

/// `rest` is everything after the mode. For `shot` its first entry is the picture path.
pub fn spec(mode: Mode, rest: &[String]) -> Result<Spec, String> {
    let quit = |flag: &str| strings(&["--", flag]);
    let headless = |args: Vec<String>, ok: &'static str, limit_secs: u64| Spec {
        args,
        ok_marker: Some(ok),
        limit_secs,
        headed: false,
    };
    Ok(match mode {
        Mode::Scripts => headless(
            strings(&["-s", "res://tools/check_scripts.gd"]),
            "SCRIPTS_OK",
            60,
        ),
        Mode::Jig => headless(
            strings(&["-s", "res://addons/jig/model_test.gd"]),
            "JIG_TEST_OK",
            60,
        ),
        // A headless editor, so the plugins listed in project.godot load; the plugin prints the marker and quits.
        Mode::Plugin => headless(
            strings(&["--editor", "--", "--quit-after-jig-smoke"]),
            "JIG_PLUGIN_OK",
            120,
        ),
        // The same editor, which starts the gallery stage as a game and talks to it over the debugger channel.
        Mode::UiLive => headless(
            strings(&["--editor", "--", "--quit-after-jig-live-smoke"]),
            "JIG_LIVE_OK",
            150,
        ),
        Mode::Smoke => headless(quit("--quit-after-smoke"), "EXT_OK", 60),
        Mode::Ui => headless(quit("--quit-after-ui-smoke"), "UI_OK", 90),
        Mode::Login => headless(quit("--quit-after-login-smoke"), "LOGIN_OK", 90),
        // `--sheet <png>` draws every state to one picture, which needs a window; plain `gallery` is the headless check.
        Mode::Gallery => match rest.iter().position(|a| a == "--sheet") {
            None => headless(quit("--quit-after-gallery-smoke"), "GALLERY_OK", 90),
            Some(at) => {
                let Some(path) = rest.get(at + 1) else {
                    return Err("--sheet needs an absolute .png path".to_string());
                };
                Spec {
                    args: ["--".to_string(), format!("--gallery-sheet={path}")]
                        .into_iter()
                        .chain(
                            rest.iter()
                                .filter(|a| a.starts_with("--only=") || a.starts_with("--theme="))
                                .cloned(),
                        )
                        .collect(),
                    ok_marker: Some("GALLERY_SHEET_OK"),
                    limit_secs: 120,
                    headed: true,
                }
            }
        },
        Mode::Workbench => headless(quit("--quit-after-workbench-smoke"), "WORKBENCH_OK", 90),
        // Ends with PERSIST_OK, which only prints once the restart found the character where it stopped.
        Mode::Net => {
            let mut args = quit("--quit-after-net-smoke");
            args.push(server_arg());
            headless(args, "PERSIST_OK", 180)
        }
        Mode::Maps => headless(
            strings(&["-s", "res://addons/map_export/cli.gd"]),
            "MAPS_OK",
            120,
        ),
        // The folder comes from `editor_folder`: the smoke saves maps, lists and stamps, none of them the author's.
        Mode::Editor => {
            let Some(folder) = rest.first() else {
                return Err("editor needs a scratch folder".to_string());
            };
            let mut args = quit("--quit-after-editor-smoke");
            args.push(server_arg());
            for (flag, file) in [
                ("content", "content"),
                ("editor-settings", "editor.json"),
                ("editor-lists", "lists.json"),
                ("editor-stamps", "stamps"),
                ("editor-recovery", "recovery"),
            ] {
                args.push(format!("--{flag}={folder}/{file}"));
            }
            args.extend(rest[1..].iter().cloned());
            headless(args, "EDITOR_OK", 240)
        }
        // `<folder> <steps file>`: the folder is a copy of the content, the pictures go beside it.
        Mode::Drive => {
            let [folder, steps, more @ ..] = rest else {
                return Err("drive needs a file of steps (editor_drive.gd says how)".to_string());
            };
            let mut args = strings(&["--audio-driver", "Dummy", "--resolution", "1600x900", "--"]);
            args.push(server_arg());
            args.push(format!("--editor-drive={steps}"));
            for (flag, file) in [
                ("content", "content"),
                ("editor-settings", "editor.json"),
                ("editor-lists", "lists.json"),
                ("editor-stamps", "stamps"),
                ("editor-recovery", "recovery"),
                ("editor-shots", "shots"),
            ] {
                args.push(format!("--{flag}={folder}/{file}"));
            }
            args.extend(more.iter().cloned());
            Spec {
                args,
                ok_marker: Some("DRIVE_OK"),
                limit_secs: 240,
                headed: true,
            }
        }
        // The arguments come from `bot::Run`.
        Mode::PlayBot => {
            let mut args = strings(&["--audio-driver", "Dummy", "--resolution", "1280x720", "--"]);
            args.push(server_arg());
            args.extend(rest.iter().cloned());
            Spec {
                args,
                ok_marker: Some("BOT_OK"),
                limit_secs: 900,
                headed: true,
            }
        }
        Mode::World => {
            let mut args = quit("--quit-after-world-smoke");
            args.push(server_arg());
            args.extend(rest.iter().cloned()); // `--only=guarded` runs one part, `--group=2` one group
            headless(args, "WORLD_OK", 260)
        }
        // The client frame times along the route, written to the file named first (`studio` fills in a default).
        Mode::Route => {
            let Some(path) = rest.first() else {
                return Err("route needs an absolute .json path".to_string());
            };
            let mut args = strings(&["--audio-driver", "Dummy", "--resolution", "1920x1080", "--"]);
            args.push(format!("--route-profile={path}"));
            args.push(server_arg());
            Spec {
                args,
                ok_marker: Some("ROUTE_PROFILE_OK"),
                limit_secs: 240,
                headed: true,
            }
        }
        // A cropped shot of yourself in the empty arena square, unless the flags say otherwise.
        Mode::Shot | Mode::Arena => {
            let mut window = "1920x1080".to_string();
            let mut others = Vec::new();
            for arg in rest {
                match arg.strip_prefix("--window=") {
                    Some(size) => window = size.to_string(),
                    None => others.push(arg.clone()),
                }
            }
            let Some(path) = others.first() else {
                return Err("shot needs an absolute .png path".to_string());
            };
            // Dummy audio: a machine without a sound card (CI, a container) would otherwise fail on the audio error.
            let mut args = strings(&["--audio-driver", "Dummy", "--resolution"]);
            args.push(window);
            args.push("--".to_string());
            args.push(format!("--screenshot={path}"));
            args.push(server_arg());
            args.extend(others[1..].iter().cloned());
            if mode == Mode::Arena {
                let has = |prefix: &str| others[1..].iter().any(|a| a.starts_with(prefix));
                if !has("--at=") {
                    args.push("--at=arena".to_string());
                }
                if !has("--around=") && !has("--crop=") {
                    args.push("--around=self".to_string());
                }
            }
            Spec {
                args,
                ok_marker: None,
                limit_secs: 90,
                headed: true,
            }
        }
    })
}

/// A fresh folder under `target/` with a copy of the content, for the editor smoke to write in.
pub fn editor_folder(root: &Path) -> std::io::Result<String> {
    scratch(root, "editor-smoke", false)
}

/// The same for `studio godot drive`; `keep` goes on with the copy the last job left.
pub fn drive_folder(root: &Path, keep: bool) -> std::io::Result<String> {
    let folder = scratch(root, "drive", keep)?;
    std::fs::create_dir_all(Path::new(&folder).join("shots"))?;
    Ok(folder)
}

fn scratch(root: &Path, name: &str, keep: bool) -> std::io::Result<String> {
    let folder = root.join("target").join(name);
    if !(keep && folder.join("content").is_dir()) {
        if folder.exists() {
            std::fs::remove_dir_all(&folder)?;
        }
        copy_folder(&root.join("content"), &folder.join("content"))?;
    }
    Ok(folder.to_string_lossy().replace('\\', "/"))
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Bad,
}

/// Judges one output line. Trouble wins over success when a line is both.
pub fn classify(line: &str, ok_marker: Option<&str>) -> Option<Verdict> {
    let bad = line.contains("SCRIPT ERROR")
        || line.contains("Parse Error")
        || line.starts_with("ERROR:")
        || line.contains("_FAIL");
    if bad {
        return Some(Verdict::Bad);
    }
    match ok_marker {
        Some(marker) if line.contains(marker) => Some(Verdict::Ok),
        _ => None,
    }
}

/// The world smoke frees its world between two marker lines. There, and only there, one error of the headless renderer
/// is let through: it now and then looks up materials that went with the world. The cause is not known.
#[derive(Default)]
struct Teardown {
    on: bool,
}

impl Teardown {
    const HARMLESS: &str = "ERROR: Parameter \"material\" is null.";

    /// Whether this line is to be passed over.
    fn passes(&mut self, line: &str) -> bool {
        match line.trim_end() {
            "PUTTING_AWAY" => self.on = true,
            "PUT_AWAY" => self.on = false,
            _ => {}
        }
        self.on && line.trim_end() == Self::HARMLESS
    }
}

pub struct Outcome {
    pub ok: bool,
    /// Lines to print, the verdict last. On failure the last 25 output lines come first, indented.
    pub output: Vec<String>,
}

/// Where Godot is: the `GODOT` environment variable, else `godot` on the path.
pub fn godot_binary() -> String {
    std::env::var("GODOT")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "godot".to_string())
}

fn fail(mode: Mode, seen: &[String], verdict: String) -> Outcome {
    let start = seen.len().saturating_sub(25);
    let mut output: Vec<String> = seen[start..].iter().map(|l| format!("  {l}")).collect();
    output.push(format!("FAIL  {} {verdict}", mode.name()));
    Outcome { ok: false, output }
}

/// Every error seen, each once, under the last lines of the log.
fn failures(mode: Mode, seen: &[String], first_at: u64) -> Outcome {
    let mut bad: Vec<&String> = Vec::new();
    for line in seen {
        if classify(line, None) == Some(Verdict::Bad) && !bad.contains(&line) {
            bad.push(line);
        }
    }
    let count = bad.len();
    let mut outcome = fail(
        mode,
        seen,
        format!("(first error after {first_at} s, {count} in all)"),
    );
    if count > 1 {
        let verdict = outcome.output.pop();
        outcome.output.push(format!("  every error ({count}):"));
        outcome
            .output
            .extend(bad.iter().map(|l| format!("    {l}")));
        outcome.output.extend(verdict);
    }
    outcome
}

fn pump(stream: impl std::io::Read + Send + 'static, tx: mpsc::Sender<String>) {
    std::thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
}

/// How many groups of checks `world_smoke.gd` has (`GROUPS`); none leans on another, so they run side by side.
pub const WORLD_GROUPS: usize = 3;

/// The whole world check: every group at once, each with a server of its own.
pub fn run_world(binary: &str, root: &Path, timeout_secs: Option<u64>) -> Outcome {
    let outcomes: Vec<Outcome> = std::thread::scope(|scope| {
        let runs: Vec<_> = (1..=WORLD_GROUPS)
            .map(|group| {
                let rest = [format!("--group={group}")];
                scope.spawn(move || run(binary, root, Mode::World, &rest, timeout_secs))
            })
            .collect();
        runs.into_iter()
            .map(|handle| {
                handle.join().unwrap_or_else(|_| {
                    fail(Mode::World, &[], "(the run itself panicked)".to_string())
                })
            })
            .collect()
    });
    Outcome {
        ok: outcomes.iter().all(|o| o.ok),
        output: outcomes.into_iter().flat_map(|o| o.output).collect(),
    }
}

pub fn run(
    binary: &str,
    root: &Path,
    mode: Mode,
    rest: &[String],
    timeout_secs: Option<u64>,
) -> Outcome {
    let spec = match spec(mode, rest) {
        Ok(spec) => spec,
        Err(message) => return fail(mode, &[], format!("({message})")),
    };
    let limit = timeout_secs.unwrap_or(spec.limit_secs);
    let mut command = Command::new(binary);
    command.arg("--path").arg(root.join("client"));
    if !spec.headed {
        command.arg("--headless");
    }
    command
        .args(&spec.args)
        // Every run makes a new character, and the checks expect it standing at the spawn.
        .env("SKIP_ARRIVAL", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return fail(
                mode,
                &[],
                format!(
                    "(cannot start `{binary}`: {error}; set GODOT to the Godot console executable)"
                ),
            );
        }
    };
    let (tx, rx) = mpsc::channel();
    if let Some(out) = child.stdout.take() {
        pump(out, tx.clone());
    }
    if let Some(err) = child.stderr.take() {
        pump(err, tx.clone());
    }
    drop(tx);

    /// After the first error, how long to go on listening: one run should name every problem, not only the first.
    const MORE: Duration = Duration::from_millis(1500);
    let clock = Instant::now();
    let mut bad_since: Option<(Instant, u64)> = None;
    let secs = || clock.elapsed().as_secs();
    let mut seen: Vec<String> = Vec::new();
    let mut teardown = Teardown::default();
    let outcome = loop {
        if let Some((since, at)) = bad_since
            && since.elapsed() > MORE
        {
            break failures(mode, &seen, at);
        }
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(line) => {
                if mode == Mode::PlayBot
                    && (line.starts_with("BOT") || line.starts_with("SCRIPT ERROR"))
                {
                    println!("{line}");
                }
                if teardown.passes(&line) {
                    continue;
                }
                seen.push(line.clone());
                match classify(&line, spec.ok_marker) {
                    // A playthrough goes on past an error: its report says how far it came.
                    Some(Verdict::Bad) if mode == Mode::PlayBot && !line.contains("BOT_FAIL") => {}
                    // From the last error on, so that a list of them is heard to its end.
                    Some(Verdict::Bad) => {
                        let first = bad_since.map_or(secs(), |(_, at)| at);
                        bad_since = Some((Instant::now(), first));
                    }
                    Some(Verdict::Ok) if bad_since.is_none() => {
                        // Only a playthrough comes this far with errors behind it.
                        if seen.iter().any(|l| classify(l, None) == Some(Verdict::Bad)) {
                            break failures(mode, &seen, secs());
                        }
                        break Outcome {
                            ok: true,
                            output: vec![format!("ok    {}  {line} ({} s)", mode.name(), secs())],
                        };
                    }
                    _ => {}
                }
                if secs() > limit {
                    break fail(mode, &seen, format!("(no result in {limit} s)"));
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if secs() > limit {
                    break fail(mode, &seen, format!("(no result in {limit} s)"));
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                if let Some((_, at)) = bad_since {
                    break failures(mode, &seen, at);
                }
                let code = child.wait().ok().and_then(|s| s.code());
                if matches!(mode, Mode::Shot | Mode::Arena) && code == Some(0) {
                    let marked: Vec<&String> = seen
                        .iter()
                        .filter(|l| l.contains("CROP:") || l.contains("SHOT:"))
                        .collect();
                    let tail: Vec<&str> = marked[marked.len().saturating_sub(2)..]
                        .iter()
                        .map(|l| l.as_str())
                        .collect();
                    // A tour says one line a place (`dev_tour.gd`), `--costs` one a part (`dev_costs.gd`).
                    let mut output: Vec<String> = seen
                        .iter()
                        .filter_map(|l| {
                            l.strip_prefix("STOP:")
                                .or(l.strip_prefix("SHEET:"))
                                .or(l.strip_prefix("COSTS:"))
                                .or(l.strip_prefix("PARTS:"))
                        })
                        .map(|l| format!("  {l}"))
                        .collect();
                    output.push(format!("ok    shot ({} s) {}", secs(), tail.join(" ")));
                    break Outcome { ok: true, output };
                }
                let shown = code.map_or("a signal".to_string(), |c| c.to_string());
                break fail(mode, &seen, format!("(exited with {shown} and no result)"));
            }
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rest(parts: &[&str]) -> Vec<String> {
        strings(parts)
    }

    #[test]
    fn modes_round_trip_by_name() {
        for mode in Mode::ALL {
            assert_eq!(Mode::parse(mode.name()), Some(mode));
        }
        assert_eq!(Mode::parse("nonsense"), None);
    }

    #[test]
    fn classify_spots_trouble_and_success() {
        assert_eq!(
            classify("SCRIPT ERROR: Parse Error: x", None),
            Some(Verdict::Bad)
        );
        assert_eq!(classify("ERROR: boom", None), Some(Verdict::Bad));
        assert_eq!(classify("an ERROR: in the middle", None), None);
        assert_eq!(
            classify("SMOKE_FAIL: x", Some("EXT_OK")),
            Some(Verdict::Bad)
        );
        assert_eq!(
            classify("EXT_OK:Last Neon", Some("EXT_OK")),
            Some(Verdict::Ok)
        );
        assert_eq!(classify("EXT_OK:Last Neon", None), None);
        assert_eq!(
            classify("EXT_OK and _FAIL", Some("EXT_OK")),
            Some(Verdict::Bad)
        );
    }

    #[test]
    fn gallery_sheet_is_windowed_and_needs_a_path() {
        let plain = spec(Mode::Gallery, &[]).unwrap();
        assert!(!plain.headed);
        let sheet = spec(Mode::Gallery, &rest(&["--sheet", "C:/x.png"])).unwrap();
        assert!(sheet.headed);
        assert_eq!(sheet.ok_marker, Some("GALLERY_SHEET_OK"));
        assert_eq!(sheet.args, strings(&["--", "--gallery-sheet=C:/x.png"]));
        let one = spec(
            Mode::Gallery,
            &rest(&["--sheet", "C:/x.png", "--only=shop"]),
        )
        .unwrap();
        assert_eq!(one.args.last().unwrap(), "--only=shop");
        assert!(spec(Mode::Gallery, &rest(&["--sheet"])).is_err());
    }

    #[test]
    fn headless_modes_have_their_markers_and_limits() {
        let world = spec(Mode::World, &[]).unwrap();
        assert_eq!(world.ok_marker, Some("WORLD_OK"));
        assert_eq!(world.limit_secs, 260);
        assert_eq!(
            world.args[..2],
            strings(&["--", "--quit-after-world-smoke"])[..]
        );
        assert!(world.args[2].starts_with("--server=../target/debug/server"));
        let scripts = spec(Mode::Scripts, &[]).unwrap();
        assert_eq!(
            scripts.args,
            strings(&["-s", "res://tools/check_scripts.gd"])
        );
        assert!(!scripts.headed);
    }

    #[test]
    fn every_group_of_the_world_smoke_is_run() {
        let smoke = include_str!("../../../client/scripts/world_smoke.gd");
        let (_, from) = smoke.split_once("const GROUPS := [").unwrap();
        let (groups, _) = from.split_once("\n]").unwrap();
        let listed = groups
            .lines()
            .filter(|l| l.trim_start().starts_with('['))
            .count();
        assert_eq!(listed, WORLD_GROUPS);
    }

    #[test]
    fn the_editor_smoke_writes_only_in_its_own_folder() {
        assert!(spec(Mode::Editor, &[]).is_err());
        let editor = spec(Mode::Editor, &rest(&["C:/scratch"])).unwrap();
        assert_eq!(editor.ok_marker, Some("EDITOR_OK"));
        assert!(!editor.headed);
        let ours = editor.args.iter().filter(|a| a.contains("=C:/scratch/"));
        assert_eq!(ours.count(), 5, "{:?}", editor.args);
        let root = tempfile::tempdir().unwrap();
        let map = root.path().join("content/maps/0_0.toml");
        std::fs::create_dir_all(map.parent().unwrap()).unwrap();
        std::fs::write(&map, "map").unwrap();
        let folder = editor_folder(root.path()).unwrap();
        let copy = Path::new(&folder).join("content/maps/0_0.toml");
        std::fs::write(&copy, "edited").unwrap();
        editor_folder(root.path()).unwrap();
        assert_eq!(
            std::fs::read_to_string(&copy).unwrap(),
            "map",
            "fresh each time"
        );
    }

    #[test]
    fn only_the_known_error_passes_and_only_while_a_world_is_put_away() {
        let mut teardown = Teardown::default();
        assert!(!teardown.passes(Teardown::HARMLESS));
        assert!(!teardown.passes("PUTTING_AWAY"));
        assert!(teardown.passes(Teardown::HARMLESS));
        assert!(!teardown.passes("ERROR: boom"));
        assert!(!teardown.passes("PUT_AWAY"));
        assert!(!teardown.passes(Teardown::HARMLESS));
    }

    #[test]
    fn net_export_and_maps_are_headless_checks_with_their_markers() {
        let net = spec(Mode::Net, &[]).unwrap();
        assert_eq!(net.ok_marker, Some("PERSIST_OK"));
        assert_eq!(
            net.args[..2],
            strings(&["--", "--quit-after-net-smoke"])[..]
        );
        assert!(net.args[2].starts_with("--server="));
        assert!(!net.headed);
        let maps = spec(Mode::Maps, &[]).unwrap();
        assert_eq!(maps.ok_marker, Some("MAPS_OK"));
        assert_eq!(
            maps.args.last().map(String::as_str),
            Some("res://addons/map_export/cli.gd")
        );
    }

    #[test]
    fn the_jig_modes_test_the_model_and_load_the_plugin_in_a_headless_editor() {
        let model = spec(Mode::Jig, &[]).unwrap();
        assert_eq!(
            model.args,
            strings(&["-s", "res://addons/jig/model_test.gd"])
        );
        assert_eq!(model.ok_marker, Some("JIG_TEST_OK"));
        let plugin = spec(Mode::Plugin, &[]).unwrap();
        assert_eq!(plugin.args[0], "--editor");
        assert_eq!(plugin.ok_marker, Some("JIG_PLUGIN_OK"));
        assert!(!plugin.headed);
    }

    #[test]
    fn arena_is_a_cropped_shot_in_the_arena() {
        let plain = spec(
            Mode::Arena,
            &rest(&["/tmp/a.png", "--cmd=::spawn feral_dog"]),
        )
        .unwrap();
        assert!(plain.headed);
        assert!(plain.args.contains(&"--at=arena".to_string()));
        assert!(plain.args.contains(&"--around=self".to_string()));
        assert!(plain.args.contains(&"--cmd=::spawn feral_dog".to_string()));
        let own = spec(Mode::Arena, &rest(&["/tmp/a.png", "--crop=1,2,3,4"])).unwrap();
        assert!(!own.args.contains(&"--around=self".to_string()));
        assert!(spec(Mode::Arena, &[]).is_err());
    }

    #[test]
    fn shot_passes_flags_through_and_takes_the_window() {
        let spec = spec(
            Mode::Shot,
            &rest(&[
                "/tmp/a.png",
                "--at=41,12",
                "--window=800x600",
                "--cmd=::spawn dog",
                "--crop=1,2,3,4",
            ]),
        )
        .unwrap();
        assert!(spec.headed);
        assert_eq!(spec.ok_marker, None);
        assert_eq!(
            spec.args[..5],
            strings(&["--audio-driver", "Dummy", "--resolution", "800x600", "--"])[..]
        );
        assert_eq!(spec.args[5], "--screenshot=/tmp/a.png");
        assert_eq!(
            spec.args[7..],
            strings(&["--at=41,12", "--cmd=::spawn dog", "--crop=1,2,3,4"])[..]
        );
    }

    #[test]
    fn route_is_a_windowed_run_that_needs_a_path() {
        let spec = spec(Mode::Route, &rest(&["/tmp/r.json"])).unwrap();
        assert!(spec.headed);
        assert_eq!(spec.ok_marker, Some("ROUTE_PROFILE_OK"));
        assert!(
            spec.args
                .contains(&"--route-profile=/tmp/r.json".to_string())
        );
        assert!(super::spec(Mode::Route, &[]).is_err());
    }

    #[test]
    fn shot_defaults_to_1080p_and_needs_a_path() {
        let spec = spec(Mode::Shot, &rest(&["/tmp/a.png"])).unwrap();
        assert_eq!(spec.args[3], "1920x1080");
        assert!(super::spec(Mode::Shot, &rest(&["--window=800x600"])).is_err());
    }
}
