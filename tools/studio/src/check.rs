//! `studio check` and `studio build`: run tools side by side, one line each as they finish, output only on failure.

use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Instant;

/// Steps run at once. Cargo's own lock makes the ones that build take turns; Godot runs use about two cores each.
const AT_ONCE: usize = 4;

pub struct Step {
    pub name: &'static str,
    pub program: &'static str,
    pub args: Vec<String>,
    /// Skipped (not failed) when the tool is not installed, unless `--ci`.
    pub optional: bool,
    /// Understands `--json` after `--` and then prints diagnostics (`content-check`).
    pub diagnostics: bool,
}

fn step(name: &'static str, program: &'static str, args: &[&str], optional: bool) -> Step {
    Step {
        name,
        program,
        args: args.iter().map(|a| (*a).to_string()).collect(),
        optional,
        diagnostics: false,
    }
}

/// `file:///D:/dir/file` or `file:///home/dir/file`, which is how taplo wants a schema on the command line.
pub fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    format!("file:///{}", text.trim_start_matches('/'))
}

pub fn check_steps(root: &Path) -> Vec<Step> {
    let schema = |file: &str| file_url(&root.join("content/schemas").join(file));
    vec![
        step("fmt", "cargo", &["fmt", "--all", "--", "--check"], false),
        step(
            "clippy",
            "cargo",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            false,
        ),
        test_step(&["--workspace".to_string()]),
        Step {
            diagnostics: true,
            ..step(
                "content-check",
                "cargo",
                &["run", "-q", "-p", "content-check"],
                false,
            )
        },
        taplo_step(root),
        // The schemas are made by content-check from the types that read the files; shape and spelling only.
        Step {
            args: [
                "check",
                "--schema",
                &schema("data.schema.json"),
                "content/data/**/*.toml",
            ]
            .map(String::from)
            .to_vec(),
            ..step("taplo-schema", "taplo", &[], true)
        },
        Step {
            args: [
                "check",
                "--schema",
                &schema("zones.schema.json"),
                "content/zones.toml",
            ]
            .map(String::from)
            .to_vec(),
            ..step("taplo-zones", "taplo", &[], true)
        },
        Step {
            args: [
                "check",
                "--schema",
                &schema("ui.schema.json"),
                "content/ui/**/*.toml",
            ]
            .map(String::from)
            .to_vec(),
            ..step("taplo-ui", "taplo", &[], true)
        },
        step(
            "stylua",
            "stylua",
            &["--check", "content/scripts/server"],
            true,
        ),
        step(
            "luau-lsp",
            "luau-lsp",
            &[
                "analyze",
                "--definitions=@server=content/scripts/types/server.d.luau",
                "content/scripts/server",
            ],
            true,
        ),
        // Advisories, licences, bans and sources for every dependency (`deny.toml`).
        step("deny", "cargo-deny", &["check"], true),
    ]
}

/// The tests of `packages` (`--workspace` or `-p x -p y`): with nextest if it is installed, which runs the test
/// programs side by side. The documentation holds no tests to run, so nothing is left out.
pub fn test_step(packages: &[String]) -> Step {
    let runner: &[&str] = if nextest_present() {
        &["nextest", "run", "--no-fail-fast"]
    } else {
        &["test", "--no-fail-fast"]
    };
    let mut made = step("test", "cargo", runner, false);
    made.args.extend(packages.iter().cloned());
    made
}

fn nextest_present() -> bool {
    use std::sync::OnceLock;
    static PRESENT: OnceLock<bool> = OnceLock::new();
    *PRESENT.get_or_init(|| tool_present("cargo-nextest"))
}

/// Given no files, taplo walks `target/` and every worktree before it leaves them out; so name the project's own.
/// Without git the walk is the fallback.
fn taplo_step(root: &Path) -> Step {
    let mut made = step("taplo", "taplo", &["fmt", "--check"], true);
    let listed = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "*.toml",
        ])
        .current_dir(root)
        .output();
    if let Ok(out) = listed
        && out.status.success()
    {
        made.args.extend(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                // Maps are written by the editor, in its own layout (`taplo.toml`).
                .filter(|f| !f.starts_with("content/maps/") && root.join(f).is_file())
                .map(str::to_string),
        );
    }
    made
}

/// What to do when a step fails, for those where one command or one file is the answer.
pub fn advice(name: &str) -> Option<&'static str> {
    Some(match name {
        "fmt" => "run `cargo fmt --all`",
        "clippy" => {
            "fix the lines above; `cargo clippy --fix --allow-dirty` does the mechanical ones"
        }
        "test" => "run one again with `cargo test -p <crate> <name>`",
        "content-check" => {
            "ids, typings or schemas out of date: `cargo run -p content-check -- --write`; anything else: the file and line above"
        }
        "taplo" => "run `taplo fmt <file>` on the files above",
        "taplo-schema" | "taplo-zones" | "taplo-ui" => {
            "the field above does not fit content/schemas; if you changed a Rust type, `cargo run -p content-check -- --write`"
        }
        "stylua" => "run `stylua content/scripts/server`",
        "luau-lsp" => {
            "fix the script lines above; after adding content, `cargo run -p content-check -- --write` first"
        }
        "deny" => "a dependency broke a rule in deny.toml; see the crate above",
        "build" => "fix the compile error above; the client checks were not run",
        _ => return None,
    })
}

/// `studio check --godot`: build what Godot loads, then every headless client check CI's `godot-smoke` job runs.
/// Needs Godot (`GODOT`, else `godot` on the path), so it is its own flag and not part of the default check. Every
/// step is required: asking for the client checks and silently skipping them is how they went stale unseen.
pub fn godot_steps() -> Vec<Step> {
    let mode = |name: &'static str| {
        step(
            name,
            "cargo",
            &["run", "-q", "-p", "studio", "--", "godot", name],
            false,
        )
    };
    // One step a group, so that no more clients run at once than the check allows.
    let world = |name: &'static str, group: &'static str| {
        step(
            name,
            "cargo",
            &["run", "-q", "-p", "studio", "--", "godot", "world", group],
            false,
        )
    };
    // The longest first, so that none of them is left to run alone at the end.
    let mut steps = build_steps();
    steps.extend([
        mode("scripts"),
        world("world 1", "--group=1"),
        world("world 2", "--group=2"),
        world("world 3", "--group=3"),
        mode("ui"),
        mode("editor"),
        mode("maps"),
        mode("net"),
        mode("workbench"),
        mode("gallery"),
        mode("login"),
        mode("smoke"),
        mode("jig"),
    ]);
    steps
}

/// The release server that `studio play --fast` starts the game with.
pub fn fast_server_steps() -> Vec<Step> {
    vec![step(
        "build-release-server",
        "cargo",
        &["build", "--release", "-p", "server"],
        false,
    )]
}

pub fn build_steps() -> Vec<Step> {
    vec![step(
        "build",
        "cargo",
        &["build", "-p", "server", "-p", "client-ext"],
        false,
    )]
}

pub fn tool_present(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// What happened when a step's program was started.
enum Exec {
    NotInstalled,
    CannotStart(String),
    Ran {
        ok: bool,
        stdout: String,
        stderr: String,
    },
}

fn execute(root: &Path, step: &Step, extra: &[&str]) -> Exec {
    if step.optional && !tool_present(step.program) {
        return Exec::NotInstalled;
    }
    match Command::new(step.program)
        .args(&step.args)
        .args(extra)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
    {
        Ok(out) => Exec::Ran {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        },
        Err(error) => Exec::CannotStart(format!("cannot start `{}`: {error}", step.program)),
    }
}

/// Runs one step. Returns the lines to print and whether it counts as a failure.
pub fn run_step(root: &Path, step: &Step, ci: bool) -> (Vec<String>, bool) {
    match execute(root, step, &[]) {
        Exec::NotInstalled if ci => (vec![format!("FAIL  {} (not installed)", step.name)], true),
        Exec::NotInstalled => (vec![format!("skip  {} (not installed)", step.name)], false),
        Exec::Ran { ok: true, .. } => (vec![format!("ok    {}", step.name)], false),
        Exec::Ran { stdout, stderr, .. } => {
            let mut lines = vec![format!("FAIL  {}", step.name)];
            for text in [&stdout, &stderr] {
                lines.extend(text.lines().map(str::to_string));
            }
            (lines, true)
        }
        Exec::CannotStart(why) => (vec![format!("FAIL  {} ({why})", step.name)], true),
    }
}

/// The `diagnostics` of a `content-check --json` document, if `stdout` is one.
pub fn diagnostics_of(stdout: &str) -> Option<Vec<Value>> {
    let document: Value = serde_json::from_str(stdout.trim()).ok()?;
    document.get("diagnostics")?.as_array().cloned()
}

/// The `counts` object of a clean `content-check --json` document, if `stdout` is one.
pub fn counts_of(stdout: &str) -> Option<Value> {
    let document: Value = serde_json::from_str(stdout.trim()).ok()?;
    document.get("counts").filter(|c| c.is_object()).cloned()
}

fn step_json(
    name: &str,
    status: &str,
    output: &[String],
    diagnostics: Option<Vec<Value>>,
) -> Value {
    let mut step = json!({ "name": name, "status": status, "output": output });
    if let Some(diagnostics) = diagnostics {
        step["diagnostics"] = Value::Array(diagnostics);
    }
    step
}

/// Runs one step for `--json`. Returns its entry and whether it counts as a failure.
pub fn run_step_json(root: &Path, step: &Step, ci: bool) -> (Value, bool) {
    let extra: &[&str] = if step.diagnostics {
        &["--", "--json"]
    } else {
        &[]
    };
    match execute(root, step, extra) {
        Exec::NotInstalled => {
            let output = [format!("{} is not installed", step.program)];
            let status = if ci { "fail" } else { "skip" };
            (step_json(step.name, status, &output, None), ci)
        }
        Exec::Ran {
            ok: true, stdout, ..
        } => {
            let mut entry = step_json(step.name, "ok", &[], None);
            if let Some(counts) = step.diagnostics.then(|| counts_of(&stdout)).flatten() {
                entry["counts"] = counts;
            }
            (entry, false)
        }
        Exec::Ran { stdout, stderr, .. } => {
            // A step that reports diagnostics only gets them when it got as far as printing them.
            let diagnostics = step.diagnostics.then(|| diagnostics_of(&stdout)).flatten();
            let output: Vec<String> = match diagnostics {
                Some(_) => Vec::new(),
                None => [&stdout, &stderr]
                    .iter()
                    .flat_map(|text| text.lines().map(str::to_string))
                    .collect(),
            };
            (step_json(step.name, "fail", &output, diagnostics), true)
        }
        Exec::CannotStart(why) => (step_json(step.name, "fail", &[why], None), true),
    }
}

/// Runs `steps` side by side, `AT_ONCE` at a time, and hands each result to `done` as it comes, on this thread. A step
/// called `build` is waited for first, and if it fails nothing else runs.
fn side_by_side<T: Send>(
    steps: &[Step],
    work: impl Fn(&Step) -> (T, bool) + Sync,
    mut done: impl FnMut(usize, T, bool, f32),
) -> bool {
    let timed = |step: &Step| {
        let began = Instant::now();
        let (result, bad) = work(step);
        (result, bad, began.elapsed().as_secs_f32())
    };
    let mut first = 0;
    if steps.first().is_some_and(|s| s.name == "build") {
        let (result, bad, secs) = timed(&steps[0]);
        done(0, result, bad, secs);
        if bad {
            return true;
        }
        first = 1;
    }
    let next = AtomicUsize::new(first);
    let mut failed = false;
    std::thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        for _ in 0..AT_ONCE.min(steps.len() - first) {
            let (tx, next, timed) = (tx.clone(), &next, &timed);
            scope.spawn(move || {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(step) = steps.get(at) else { break };
                    if tx.send((at, timed(step))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        for (at, (result, bad, secs)) in rx {
            failed |= bad;
            done(at, result, bad, secs);
        }
    });
    failed
}

/// Runs every step and prints one JSON document, its steps in their own order. Returns true when any failed.
pub fn run_all_json(root: &Path, steps: &[Step], ci: bool) -> bool {
    let mut entries: Vec<Option<Value>> = steps.iter().map(|_| None).collect();
    let failed = side_by_side(
        steps,
        |step| run_step_json(root, step, ci),
        |at, mut entry, bad, secs| {
            entry["seconds"] = json!(secs);
            if let (true, Some(what)) = (bad, advice(steps[at].name)) {
                entry["advice"] = json!(what);
            }
            entries[at] = Some(entry);
        },
    );
    let entries: Vec<Value> = entries.into_iter().flatten().collect();
    println!("{}", json!({ "ok": !failed, "steps": entries }));
    failed
}

/// Runs every step, printing each as it finishes. Returns true when any failed; those are named again at the end.
pub fn run_all(root: &Path, steps: &[Step], ci: bool) -> bool {
    let began = Instant::now();
    let mut bad_ones = Vec::new();
    let failed = side_by_side(
        steps,
        |step| run_step(root, step, ci),
        |at, lines, bad, secs| {
            for (i, line) in lines.iter().enumerate() {
                if i == 0 && !line.starts_with("skip") {
                    println!("{line}  ({secs:.1} s)");
                } else {
                    println!("{line}");
                }
            }
            if bad {
                bad_ones.push(steps[at].name);
                if let Some(what) = advice(steps[at].name) {
                    println!("  -> {what}");
                }
            }
        },
    );
    if steps.len() > 1 {
        let secs = began.elapsed().as_secs_f32();
        if failed {
            println!("FAILED in {secs:.0} s: {}", bad_ones.join(", "));
        } else {
            println!("all ok in {secs:.0} s");
        }
    }
    failed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_matches_the_old_script_and_ci() {
        let names: Vec<&str> = check_steps(Path::new(".")).iter().map(|s| s.name).collect();
        assert_eq!(
            names,
            [
                "fmt",
                "clippy",
                "test",
                "content-check",
                "taplo",
                "taplo-schema",
                "taplo-zones",
                "taplo-ui",
                "stylua",
                "luau-lsp",
                "deny"
            ]
        );
        assert!(
            check_steps(Path::new("."))
                .iter()
                .take(4)
                .all(|s| !s.optional)
        );
        assert!(
            check_steps(Path::new("."))
                .iter()
                .skip(4)
                .all(|s| s.optional)
        );
    }

    #[test]
    fn the_godot_check_builds_first_and_skips_nothing() {
        let steps = godot_steps();
        assert_eq!(steps[0].name, "build");
        let names: Vec<&str> = steps.iter().map(|s| s.name).collect();
        for needed in ["net", "maps", "scripts"] {
            assert!(names.contains(&needed), "{needed} is missing");
        }
        let groups = names.iter().filter(|n| n.starts_with("world ")).count();
        assert_eq!(groups, crate::godot::WORLD_GROUPS);
        assert!(steps.iter().all(|s| !s.optional));
    }

    #[test]
    fn every_step_runs_and_every_failure_is_counted() {
        let steps: Vec<Step> = ["a", "b", "c", "d", "e", "f"]
            .into_iter()
            .map(|name| step(name, "none", &[], false))
            .collect();
        let mut seen = Vec::new();
        let failed = side_by_side(
            &steps,
            |s| (s.name, s.name == "b" || s.name == "e"),
            |at, name, bad, _| seen.push((at, name, bad)),
        );
        seen.sort_unstable();
        assert!(failed);
        let bad: Vec<&str> = seen.iter().filter(|s| s.2).map(|s| s.1).collect();
        assert_eq!((seen.len(), bad), (6, vec!["b", "e"]));
    }

    #[test]
    fn nothing_runs_on_a_broken_build() {
        let steps = [
            step("build", "none", &[], false),
            step("ui", "none", &[], false),
        ];
        let mut seen = Vec::new();
        assert!(side_by_side(
            &steps,
            |s| (s.name, s.name == "build"),
            |_, name, _, _| seen.push(name),
        ));
        assert_eq!(seen, ["build"]);
    }

    #[test]
    fn a_missing_optional_tool_skips_unless_ci() {
        let missing = Step {
            name: "ghost",
            program: "studio-no-such-tool",
            args: vec![],
            optional: true,
            diagnostics: false,
        };
        let root = Path::new(".");
        assert_eq!(
            run_step(root, &missing, false),
            (vec!["skip  ghost (not installed)".to_string()], false)
        );
        assert_eq!(
            run_step(root, &missing, true),
            (vec!["FAIL  ghost (not installed)".to_string()], true)
        );
    }

    #[test]
    fn a_required_missing_tool_fails() {
        let missing = Step {
            name: "ghost",
            program: "studio-no-such-tool",
            args: vec![],
            optional: false,
            diagnostics: false,
        };
        let (lines, bad) = run_step(Path::new("."), &missing, false);
        assert!(bad);
        assert!(lines[0].starts_with("FAIL  ghost (cannot start"));
    }

    #[test]
    fn file_urls_work_for_windows_and_unix_paths() {
        assert_eq!(
            file_url(Path::new("D:\\Dev\\p\\x.json")),
            "file:///D:/Dev/p/x.json"
        );
        assert_eq!(
            file_url(Path::new("/home/p/x.json")),
            "file:///home/p/x.json"
        );
    }

    #[test]
    fn diagnostics_are_read_from_a_content_check_document() {
        let doc = r#"{"ok":false,"output":[],"diagnostics":[{"code":"LN-CONTENT-004","file":"data/a.toml"}]}"#;
        let found = diagnostics_of(doc).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0]["code"], "LN-CONTENT-004");
        assert_eq!(diagnostics_of("error: could not compile"), None);
        assert_eq!(diagnostics_of(r#"{"ok":true}"#), None);
    }

    #[test]
    fn counts_are_read_from_a_clean_content_check_document() {
        let doc = r#"{"ok":true,"output":[],"diagnostics":[],"counts":{"item":35,"npc":27}}"#;
        assert_eq!(counts_of(doc).unwrap()["item"], 35);
        assert_eq!(counts_of(r#"{"ok":true,"counts":3}"#), None);
        assert_eq!(counts_of(r#"{"ok":false,"diagnostics":[]}"#), None);
        assert_eq!(counts_of("not json"), None);
    }

    #[test]
    fn json_entries_for_skipped_and_failed_steps() {
        let missing = Step {
            name: "ghost",
            program: "studio-no-such-tool",
            args: vec![],
            optional: true,
            diagnostics: false,
        };
        let root = Path::new(".");
        let (entry, bad) = run_step_json(root, &missing, false);
        assert_eq!((entry["status"].as_str(), bad), (Some("skip"), false));
        let (entry, bad) = run_step_json(root, &missing, true);
        assert_eq!((entry["status"].as_str(), bad), (Some("fail"), true));
        let required = Step {
            optional: false,
            ..missing
        };
        let (entry, bad) = run_step_json(root, &required, false);
        assert_eq!((entry["status"].as_str(), bad), (Some("fail"), true));
        assert!(
            entry["output"][0]
                .as_str()
                .unwrap()
                .contains("cannot start")
        );
    }

    #[test]
    fn only_content_check_asks_for_diagnostics() {
        let with: Vec<&str> = check_steps(Path::new("."))
            .iter()
            .filter(|s| s.diagnostics)
            .map(|s| s.name)
            .collect();
        assert_eq!(with, ["content-check"]);
    }
}
