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

/// One tool's verdict, for the text report and for `--json`.
#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub name: &'static str,
    pub pin: Option<String>,
    pub found: Option<String>,
    /// `ok`, `warn` (differs, unreadable or no pin in ci.yml) or `miss`.
    pub status: &'static str,
    pub line: String,
}

impl Row {
    pub fn unhappy(&self) -> bool {
        self.status != "ok"
    }
}

/// Judges one tool. `pin` is `None` when ci.yml has no entry for it.
pub fn row(label: &'static str, key: &str, pin: Option<&str>, output: Option<&str>) -> Row {
    let Some(pin) = pin else {
        return Row {
            name: label,
            pin: None,
            found: None,
            status: "warn",
            line: format!("warn  {label} (no {key} in ci.yml)"),
        };
    };
    let pin = pin.strip_prefix('v').unwrap_or(pin);
    let (status, found, line) = match judge(output, pin) {
        Status::Ok(v) => ("ok", Some(v.clone()), format!("ok    {label} {v}")),
        Status::Differs { found, pin } => (
            "warn",
            Some(found.clone()),
            format!("warn  {label} {found} (pin {pin})"),
        ),
        Status::Unreadable => (
            "warn",
            None,
            format!("warn  {label} (version not readable, pin {pin})"),
        ),
        Status::Missing => ("miss", None, format!("miss  {label} (pin {pin})")),
    };
    Row {
        name: label,
        pin: Some(pin.to_string()),
        found,
        status,
        line,
    }
}

/// `{ok, tools: [{name, pin, found, status}]}`; `ok` is true when every tool is exactly its pin.
pub fn rows_json(rows: &[Row]) -> serde_json::Value {
    serde_json::json!({
        "ok": rows.iter().all(|r| !r.unhappy()),
        "tools": rows.iter().map(|r| serde_json::json!({
            "name": r.name, "pin": r.pin, "found": r.found, "status": r.status,
        })).collect::<Vec<_>>(),
    })
}

/// Looks at every tool, or says why it cannot (ci.yml unreadable).
pub fn rows(root: &Path) -> Result<Vec<Row>, String> {
    let ci = root.join(".github").join("workflows").join("ci.yml");
    let text = std::fs::read_to_string(&ci).map_err(|_| format!("cannot read {}", ci.display()))?;
    let pins = parse_env_block(&text);
    let godot = crate::godot::godot_binary();
    let tools: [(&'static str, &str, &str, Vec<&str>); 7] = [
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
        (
            "cargo-deny",
            "DENY_VERSION",
            "cargo-deny",
            vec!["--version"],
        ),
    ];
    Ok(tools
        .into_iter()
        .map(|(label, key, program, args)| {
            let pin = pins.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
            row(label, key, pin, version_output(program, &args).as_deref())
        })
        .collect())
}

/// Prints one line per tool, or one JSON document with `json`. Returns true when `strict` and
/// anything is not exactly the pin, or when the pins cannot be read.
pub fn run(root: &Path, strict: bool, json: bool) -> bool {
    let rows = match rows(root) {
        Ok(rows) => rows,
        Err(why) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "ok": false, "error": why, "tools": [] })
                );
            } else {
                println!("FAIL  doctor ({why})");
            }
            return true;
        }
    };
    if json {
        println!("{}", rows_json(&rows));
    } else {
        for row in &rows {
            println!("{}", row.line);
        }
    }
    strict && rows.iter().any(Row::unhappy)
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

    #[test]
    fn rows_say_what_is_wrong_and_json_follows() {
        let ok = row(
            "stylua",
            "STYLUA_VERSION",
            Some("v2.7.0"),
            Some("stylua 2.7.0"),
        );
        assert_eq!((ok.status, ok.line.as_str()), ("ok", "ok    stylua 2.7.0"));
        let old = row("godot", "GODOT_VERSION", Some("4.8"), Some("4.7.2.stable"));
        assert_eq!(old.line, "warn  godot 4.7.2 (pin 4.8)");
        let gone = row("taplo", "TAPLO_VERSION", Some("0.10.0"), None);
        assert_eq!(
            (gone.status, gone.line.as_str()),
            ("miss", "miss  taplo (pin 0.10.0)")
        );
        let unpinned = row("rust", "RUST_VERSION", None, Some("rustc 1.100.1"));
        assert_eq!(unpinned.line, "warn  rust (no RUST_VERSION in ci.yml)");

        let all = rows_json(&[ok, old, gone]);
        assert_eq!(all["ok"], false);
        assert_eq!(all["tools"][0]["found"], "2.7.0");
        assert_eq!(all["tools"][1]["pin"], "4.8");
        assert_eq!(all["tools"][2]["status"], "miss");
        assert!(all["tools"][2]["found"].is_null());
        let fine = row("stylua", "K", Some("2.7.0"), Some("stylua 2.7.0"));
        assert_eq!(rows_json(&[fine])["ok"], true);
    }
}
