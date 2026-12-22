//! `studio check --changed`: only the checks the working tree's changes can affect.
//!
//! The full `studio check` stays the gate before a push and in CI; this is the quick loop while editing.

use crate::check::{Step, check_steps};
use std::path::Path;
use std::process::Command;

/// What a set of changed paths needs checking.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scope {
    /// Cargo packages to fmt, clippy and test; `whole` overrides it.
    pub packages: Vec<&'static str>,
    /// A workspace-wide file changed (root manifest, lock file, lint config): check every package.
    pub whole: bool,
    pub content: bool,
    /// Something under `content/` changed: run the tests that read the shipped content, even with no code change.
    pub content_tests: bool,
    pub toml: bool,
    pub data_schema: bool,
    pub zones: bool,
    pub ui: bool,
    pub luau: bool,
    pub gdscript: bool,
}

/// Packages by source folder, each with the packages that depend on it (dependents must still build).
const PACKAGES: &[(&str, &[&str])] = &[
    (
        "shared/",
        &["shared", "server", "client-ext", "content-check", "sim"],
    ),
    ("server/", &["server", "client-ext", "content-check", "sim"]),
    ("tools/sim/", &["sim"]),
    ("client-ext/", &["client-ext"]),
    ("tools/content-check/", &["content-check"]),
    ("tools/studio/", &["studio"]),
];

/// Files whose change can affect every package.
const WORKSPACE_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "clippy.toml",
    "rustfmt.toml",
    "rust-toolchain.toml",
];

/// Inputs of `content-check` outside `content/` (it checks licences, models and icons too).
const CONTENT_INPUTS: &[&str] = &[
    "content/",
    "shared/",
    "server/",
    "tools/content-check/",
    "client/assets/third_party/",
    "client/icons/",
    "client/models/",
];

/// The packages whose tests load the shipped `content/`.
const CONTENT_TEST_PACKAGES: &[&str] = &["content-check", "server", "shared", "sim"];

/// Works out the scope from repo-relative paths with forward slashes.
pub fn scope(paths: &[String]) -> Scope {
    let mut scope = Scope::default();
    for path in paths {
        let path = path.as_str();
        if WORKSPACE_FILES.contains(&path) || path.starts_with(".cargo/") {
            scope.whole = true;
        }
        for (dir, packages) in PACKAGES {
            if path.starts_with(dir) {
                for package in *packages {
                    if !scope.packages.contains(package) {
                        scope.packages.push(package);
                    }
                }
            }
        }
        scope.content |= CONTENT_INPUTS.iter().any(|dir| path.starts_with(dir));
        scope.content_tests |= path.starts_with("content/");
        scope.toml |= path.ends_with(".toml");
        scope.data_schema |=
            path.starts_with("content/data/") || path.starts_with("content/schemas/");
        scope.zones |= path == "content/zones.toml" || path == "content/schemas/zones.schema.json";
        scope.ui |= path.starts_with("content/ui/") || path == "content/schemas/ui.schema.json";
        scope.luau |= path.ends_with(".luau");
        scope.gdscript |= path.starts_with("client/")
            && (path.ends_with(".gd") || path.ends_with(".tscn") || path == "client/project.godot");
    }
    scope.packages.sort_unstable();
    scope
}

impl Scope {
    pub fn is_empty(&self) -> bool {
        !self.whole
            && self.packages.is_empty()
            && !self.content
            && !self.toml
            && !self.luau
            && !self.gdscript
    }
}

fn flags(packages: &[&str]) -> Vec<String> {
    packages
        .iter()
        .flat_map(|p| ["-p".to_string(), (*p).to_string()])
        .collect()
}

/// The steps for a scope, reusing the full check's steps so the two cannot drift apart. The quick ones come first, so
/// that a mistake in content is named before the tests have been built.
pub fn steps(root: &Path, scope: &Scope) -> Vec<Step> {
    let workspace = vec!["--workspace".to_string()];
    let packages = if scope.whole {
        workspace.clone()
    } else {
        flags(&scope.packages)
    };
    let mut tested = scope.packages.clone();
    if scope.content_tests {
        tested.extend(CONTENT_TEST_PACKAGES);
        tested.sort_unstable();
        tested.dedup();
    }
    let tested = if scope.whole {
        workspace
    } else {
        flags(&tested)
    };
    let rust = scope.whole || !scope.packages.is_empty();
    let mut steps = Vec::new();
    for step in check_steps(root) {
        let keep = match step.name {
            "fmt" | "clippy" => rust,
            "test" => rust || scope.content_tests,
            "content-check" => scope.content || scope.whole,
            "taplo" => scope.toml,
            "taplo-schema" => scope.data_schema,
            "taplo-zones" => scope.zones,
            "taplo-ui" => scope.ui,
            "stylua" | "luau-lsp" => {
                scope.luau || scope.content && scope.packages.contains(&"server")
            }
            // Advisories and licences follow the lock file, not the code.
            "deny" => scope.whole,
            _ => false,
        };
        if !keep {
            continue;
        }
        let args = match step.name {
            "fmt" => [
                vec!["fmt".to_string()],
                fmt_packages(scope),
                vec!["--".into(), "--check".into()],
            ]
            .concat(),
            "clippy" => [
                vec!["clippy".to_string()],
                packages.clone(),
                ["--all-targets", "--", "-D", "warnings"]
                    .map(String::from)
                    .to_vec(),
            ]
            .concat(),
            "test" => crate::check::test_step(&tested).args,
            _ => step.args.clone(),
        };
        steps.push(Step { args, ..step });
    }
    if scope.gdscript {
        steps.push(Step {
            name: "godot-scripts",
            program: "cargo",
            args: ["run", "-q", "-p", "studio", "--", "godot", "scripts"]
                .map(String::from)
                .to_vec(),
            optional: false,
            diagnostics: false,
        });
    }
    // Stable: the rest keep the order of the full check.
    steps.sort_by_key(|step| match step.name {
        "clippy" => 1,
        "test" => 2,
        _ => 0,
    });
    steps
}

/// `cargo fmt` takes `--all` or `-p`, not `--workspace`.
fn fmt_packages(scope: &Scope) -> Vec<String> {
    if scope.whole {
        return vec!["--all".to_string()];
    }
    scope
        .packages
        .iter()
        .flat_map(|p| ["-p".to_string(), (*p).to_string()])
        .collect()
}

/// Changed, added and untracked paths in the working tree against `HEAD`, repo-relative.
pub fn changed_paths(root: &Path) -> Result<Vec<String>, String> {
    let git = |args: &[&str]| -> Result<String, String> {
        let out = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|e| format!("cannot start git: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let mut paths: Vec<String> = git(&["diff", "--name-only", "HEAD"])?
        .lines()
        .chain(git(&["ls-files", "--others", "--exclude-standard"])?.lines())
        .map(str::to_string)
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(paths: &[&str]) -> Scope {
        scope(&paths.iter().map(|p| (*p).to_string()).collect::<Vec<_>>())
    }

    fn names(scope: &Scope) -> Vec<&'static str> {
        steps(Path::new("."), scope)
            .iter()
            .map(|s| s.name)
            .collect()
    }

    #[test]
    fn docs_only_needs_nothing() {
        let s = of(&["docs/STATUS.md", "CLAUDE.md", ".claude/rules/ui.md"]);
        assert!(s.is_empty());
        assert!(names(&s).is_empty());
    }

    #[test]
    fn shared_pulls_in_its_dependents_but_not_studio() {
        let s = of(&["shared/src/xp.rs"]);
        assert_eq!(
            s.packages,
            ["client-ext", "content-check", "server", "shared", "sim"]
        );
        assert!(s.content);
        assert_eq!(
            names(&s),
            [
                "fmt",
                "content-check",
                "stylua",
                "luau-lsp",
                "clippy",
                "test"
            ]
        );
    }

    #[test]
    fn studio_alone_is_just_its_rust_checks() {
        let s = of(&["tools/studio/src/main.rs"]);
        assert_eq!(s.packages, ["studio"]);
        assert_eq!(names(&s), ["fmt", "clippy", "test"]);
        let clippy = &steps(Path::new("."), &s)[1];
        let test = steps(Path::new("."), &s).remove(2);
        assert_eq!(test.args[test.args.len() - 2..], ["-p", "studio"]);
        assert_eq!(
            clippy.args,
            [
                "clippy",
                "-p",
                "studio",
                "--all-targets",
                "--",
                "-D",
                "warnings"
            ]
        );
        assert_eq!(
            steps(Path::new("."), &s)[0].args,
            ["fmt", "-p", "studio", "--", "--check"]
        );
    }

    #[test]
    fn the_lock_file_checks_everything() {
        let s = of(&["Cargo.lock"]);
        assert!(s.whole);
        let all = steps(Path::new("."), &s);
        assert_eq!(all[0].args, ["fmt", "--all", "--", "--check"]);
        assert_eq!(all.last().unwrap().args.last().unwrap(), "--workspace");
        assert!(names(&s).contains(&"content-check"));
    }

    #[test]
    fn content_data_runs_content_checks_and_the_tests_that_read_it() {
        let s = of(&["content/data/items/tools.toml"]);
        assert!(s.packages.is_empty());
        assert_eq!(
            names(&s),
            ["content-check", "taplo", "taplo-schema", "test"]
        );
        let test = steps(Path::new("."), &s).pop().unwrap().args.join(" ");
        assert!(
            test.ends_with("-p content-check -p server -p shared -p sim"),
            "{test}"
        );
    }

    #[test]
    fn interface_files_are_checked_against_their_schema() {
        let s = of(&["content/ui/bank.toml"]);
        assert_eq!(names(&s), ["content-check", "taplo", "taplo-ui", "test"]);
    }

    #[test]
    fn luau_and_gdscript_get_their_own_checks() {
        assert_eq!(
            names(&of(&["content/scripts/server/quests/crossing.luau"])),
            ["content-check", "stylua", "luau-lsp", "test"]
        );
        assert_eq!(
            names(&of(&["client/scripts/ui/bank.gd"])),
            ["godot-scripts"]
        );
        assert_eq!(names(&of(&["client/project.godot"])), ["godot-scripts"]);
    }

    #[test]
    fn the_simulation_is_checked() {
        assert_eq!(of(&["tools/sim/src/lib.rs"]).packages, ["sim"]);
    }

    #[test]
    fn client_icons_are_content_inputs() {
        assert_eq!(
            names(&of(&["client/icons/scrap_steel.png"])),
            ["content-check"]
        );
    }
}
