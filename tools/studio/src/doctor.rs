//! `studio doctor`: installed tool versions against the pins in `.github/workflows/ci.yml`.

use std::path::Path;
use std::process::{Command, Stdio};

/// The `KEY: "value"` lines of the first top-level `env:` block.
pub fn parse_env_block(text: &str) -> Vec<(String, String)> {
    let mut pins = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if !inside {
            inside = line.trim_end() == "env:";
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(char::is_whitespace) {
            break;
        }
        if let Some((key, value)) = line.trim().split_once(':') {
            pins.push((
                key.trim().to_string(),
                value.trim().trim_matches('"').to_string(),
            ));
        }
    }
    pins
}

/// The first dotted version number in a tool's `--version` output ("rustc 1.100.1 (abc)" gives "1.100.1").
pub fn extract_version(output: &str) -> Option<String> {
    output
        .split(|c: char| c.is_whitespace() || c == ':')
        .find_map(|token| {
            let token = token.strip_prefix('v').unwrap_or(token);
            if !token.starts_with(|c: char| c.is_ascii_digit()) {
                return None;
            }
            let version: String = token
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let version = version.trim_end_matches('.');
            version.contains('.').then(|| version.to_string())
        })
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Ok(String),
    Differs { found: String, pin: String },
    Unreadable,
    Missing,
}

pub fn judge(output: Option<&str>, pin: &str) -> Status {
    let pin = pin.strip_prefix('v').unwrap_or(pin);
    match output {
        None => Status::Missing,
        Some(text) => match extract_version(text) {
            None => Status::Unreadable,
            Some(found) if found == pin => Status::Ok(found),
            Some(found) => Status::Differs {
                found,
                pin: pin.to_string(),
            },
        },
    }
}

fn version_output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// Prints one line per tool. Returns true when `strict` and anything is not exactly the pin.
pub fn run(root: &Path, strict: bool) -> bool {
    let ci = root.join(".github").join("workflows").join("ci.yml");
    let Ok(text) = std::fs::read_to_string(&ci) else {
        println!("FAIL  doctor (cannot read {})", ci.display());
        return true;
    };
    let pins = parse_env_block(&text);
    let godot = crate::godot::godot_binary();
    let tools: [(&str, &str, &str, Vec<&str>); 6] = [
        ("rust", "RUST_VERSION", "rustc", vec!["--version"]),
        ("godot", "GODOT_VERSION", godot.as_str(), vec!["--version"]),
        (
            "nextest",
            "NEXTEST_VERSION",
            "cargo",
            vec!["nextest", "--version"],
        ),
        ("taplo", "TAPLO_VERSION", "taplo", vec!["--version"]),
        ("stylua", "STYLUA_VERSION", "stylua", vec!["--version"]),
        (
            "luau-lsp",
            "LUAU_LSP_VERSION",
            "luau-lsp",
            vec!["--version"],
        ),
    ];
    let mut unhappy = false;
    for (label, key, program, args) in tools {
        let Some((_, pin)) = pins.iter().find(|(k, _)| k == key) else {
            println!("warn  {label} (no {key} in ci.yml)");
            unhappy = true;
            continue;
        };
        let pin = pin.strip_prefix('v').unwrap_or(pin);
        let output = version_output(program, &args);
        let line = match judge(output.as_deref(), pin) {
            Status::Ok(v) => format!("ok    {label} {v}"),
            Status::Differs { found, pin } => {
                unhappy = true;
                format!("warn  {label} {found} (pin {pin})")
            }
            Status::Unreadable => {
                unhappy = true;
                format!("warn  {label} (version not readable, pin {pin})")
            }
            Status::Missing => {
                unhappy = true;
                format!("miss  {label} (pin {pin})")
            }
        };
        println!("{line}");
    }
    strict && unhappy
}

#[cfg(test)]
mod tests {
    use super::*;

    const CI: &str = "name: ci\non:\n  push:\n    branches: [main]\n\nenv:\n  CARGO_TERM_COLOR: always\n  RUST_VERSION: \"1.100.1\"\n  STYLUA_VERSION: \"v2.7.0\"\n\njobs:\n  rust:\n    env:\n      NOPE: \"1\"\n";

    #[test]
    fn reads_only_the_top_level_env_block() {
        let pins = parse_env_block(CI);
        assert_eq!(
            pins,
            vec![
                ("CARGO_TERM_COLOR".to_string(), "always".to_string()),
                ("RUST_VERSION".to_string(), "1.100.1".to_string()),
                ("STYLUA_VERSION".to_string(), "v2.7.0".to_string()),
            ]
        );
    }

    #[test]
    fn pulls_versions_out_of_real_tool_output() {
        let cases = [
            ("rustc 1.100.1 (abcdef 2026-11-01)", "1.100.1"),
            ("4.7.2.stable.official.0123abc", "4.7.2"),
            ("cargo-nextest 0.9.152 (abc 2026-01-01)", "0.9.152"),
            ("Luau LSP Client Version: 1.71.0", "1.71.0"),
            ("stylua 2.7.0", "2.7.0"),
            ("taplo 0.10.0", "0.10.0"),
            ("v2.7.0", "2.7.0"),
        ];
        for (text, want) in cases {
            assert_eq!(extract_version(text).as_deref(), Some(want), "{text}");
        }
        assert_eq!(extract_version("no numbers here"), None);
    }

    #[test]
    fn judges_against_the_pin() {
        assert_eq!(
            judge(Some("stylua 2.7.0"), "v2.7.0"),
            Status::Ok("2.7.0".to_string())
        );
        assert_eq!(
            judge(Some("4.7.2.stable"), "4.8"),
            Status::Differs {
                found: "4.7.2".to_string(),
                pin: "4.8".to_string()
            }
        );
        assert_eq!(judge(Some("gibberish"), "1.0.0"), Status::Unreadable);
        assert_eq!(judge(None, "1.0.0"), Status::Missing);
    }
}
