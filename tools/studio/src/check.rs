//! `studio check` and `studio build`: run tools one step at a time, one line each, output only on failure.

use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Stdio};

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
        step("test", "cargo", &["test", "--workspace"], false),
        Step {
            diagnostics: true,
            ..step(
                "content-check",
                "cargo",
                &["run", "-q", "-p", "content-check"],
                false,
            )
        },
        step("taplo", "taplo", &["fmt", "--check"], true),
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
    let mut steps = build_steps();
    steps.extend([
        mode("scripts"),
        mode("smoke"),
        mode("net"),
        mode("world"),
        mode("login"),
        mode("ui"),
        mode("workbench"),
        mode("gallery"),
        mode("jig"),
        mode("export"),
        mode("maps"),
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

/// Runs every step and prints one JSON document. Returns true when any failed.
pub fn run_all_json(root: &Path, steps: &[Step], ci: bool) -> bool {
    let mut failed = false;
    let mut entries = Vec::new();
    for step in steps {
        let (entry, bad) = run_step_json(root, step, ci);
        entries.push(entry);
        failed |= bad;
    }
    println!("{}", json!({ "ok": !failed, "steps": entries }));
    failed
}

/// Runs every step, printing as it goes. Returns true when any failed.
pub fn run_all(root: &Path, steps: &[Step], ci: bool) -> bool {
    let mut failed = false;
    for step in steps {
        let (lines, bad) = run_step(root, step, ci);
        for line in lines {
            println!("{line}");
        }
        failed |= bad;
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
        for needed in ["net", "world", "maps", "export", "scripts"] {
            assert!(names.contains(&needed), "{needed} is missing");
        }
        assert!(steps.iter().all(|s| !s.optional));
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
        let doc = r#"{"ok":false,"output":[],"diagnostics":[{"code":"RB-CONTENT-004","file":"data/a.toml"}]}"#;
        let found = diagnostics_of(doc).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0]["code"], "RB-CONTENT-004");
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
