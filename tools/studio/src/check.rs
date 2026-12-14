//! `studio check` and `studio build`: run tools one step at a time, one line each, output only on failure.

use std::path::Path;
use std::process::{Command, Stdio};

pub struct Step {
    pub name: &'static str,
    pub program: &'static str,
    pub args: Vec<String>,
    /// Skipped (not failed) when the tool is not installed, unless `--ci`.
    pub optional: bool,
}

fn step(name: &'static str, program: &'static str, args: &[&str], optional: bool) -> Step {
    Step {
        name,
        program,
        args: args.iter().map(|a| (*a).to_string()).collect(),
        optional,
    }
}

pub fn check_steps() -> Vec<Step> {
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
        step(
            "content-check",
            "cargo",
            &["run", "-p", "content-check"],
            false,
        ),
        step("taplo", "taplo", &["fmt", "--check"], true),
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
    ]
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

/// Runs one step. Returns the lines to print and whether it counts as a failure.
pub fn run_step(root: &Path, step: &Step, ci: bool) -> (Vec<String>, bool) {
    if step.optional && !tool_present(step.program) {
        return if ci {
            (vec![format!("FAIL  {} (not installed)", step.name)], true)
        } else {
            (vec![format!("skip  {} (not installed)", step.name)], false)
        };
    }
    match Command::new(step.program)
        .args(&step.args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
    {
        Ok(out) if out.status.success() => (vec![format!("ok    {}", step.name)], false),
        Ok(out) => {
            let mut lines = vec![format!("FAIL  {}", step.name)];
            for text in [&out.stdout, &out.stderr] {
                lines.extend(String::from_utf8_lossy(text).lines().map(str::to_string));
            }
            (lines, true)
        }
        Err(error) => (
            vec![format!(
                "FAIL  {} (cannot start `{}`: {error})",
                step.name, step.program
            )],
            true,
        ),
    }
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
        let names: Vec<&str> = check_steps().iter().map(|s| s.name).collect();
        assert_eq!(
            names,
            [
                "fmt",
                "clippy",
                "test",
                "content-check",
                "taplo",
                "stylua",
                "luau-lsp"
            ]
        );
        assert!(check_steps().iter().take(4).all(|s| !s.optional));
        assert!(check_steps().iter().skip(4).all(|s| s.optional));
    }

    #[test]
    fn a_missing_optional_tool_skips_unless_ci() {
        let missing = Step {
            name: "ghost",
            program: "studio-no-such-tool",
            args: vec![],
            optional: true,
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
        };
        let (lines, bad) = run_step(Path::new("."), &missing, false);
        assert!(bad);
        assert!(lines[0].starts_with("FAIL  ghost (cannot start"));
    }
}
