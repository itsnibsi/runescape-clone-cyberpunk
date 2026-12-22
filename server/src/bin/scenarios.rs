//! Runs the scenario library: `scenarios [--json] [--verbose] [--content <dir>] [--dir <scenarios>] [name...]`.
//! Each scenario runs twice and must replay identically. Exit code 1 if any fails.
#![forbid(unsafe_code)]

use server::scenario::{Loaded, load_dir, run_on};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut json = false;
    let mut verbose = false;
    let mut content = PathBuf::from("content");
    let mut dir = PathBuf::from("server/tests/scenarios");
    let mut names = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--json" => json = true,
            "--verbose" => verbose = true,
            "--content" => content = args.next().map(PathBuf::from).unwrap_or(content),
            "--dir" => dir = args.next().map(PathBuf::from).unwrap_or(dir),
            name => names.push(name.to_string()),
        }
    }
    let scenarios = match load_dir(&dir) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("scenarios: {e}");
            return ExitCode::from(2);
        }
    };
    let loaded = match Loaded::read(&content) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("scenarios: {}: {e}", content.display());
            return ExitCode::from(2);
        }
    };
    let mut results = Vec::new();
    let mut failed = false;
    for s in scenarios
        .iter()
        .filter(|s| names.is_empty() || names.contains(&s.name))
    {
        let (mut failures, mut timeline) = (Vec::new(), String::new());
        let mut snapshot = String::new();
        match (run_on(&loaded, s), run_on(&loaded, s)) {
            (Ok(a), Ok(b)) => {
                failures = a.failures.clone();
                if a.timeline_text() != b.timeline_text() || a.snapshot != b.snapshot {
                    failures.push("replay differs: not deterministic".into());
                }
                timeline = a.timeline_text();
                snapshot = a.snapshot;
            }
            (Err(e), _) | (_, Err(e)) => failures.push(format!("could not run: {e}")),
        }
        failed |= !failures.is_empty();
        if !json {
            let status = if failures.is_empty() { "ok  " } else { "FAIL" };
            println!("{status}  {}", s.name);
            for f in &failures {
                println!("      {f}");
            }
            if verbose || !failures.is_empty() {
                for line in timeline.lines() {
                    println!("      {line}");
                }
            }
        }
        results.push(serde_json::json!({
            "name": s.name, "ok": failures.is_empty(), "failures": failures,
            "timeline": timeline.lines().collect::<Vec<_>>(), "snapshot": snapshot,
        }));
    }
    if json {
        let doc = serde_json::json!({ "ok": !failed, "scenarios": results });
        println!("{doc}");
    }
    ExitCode::from(u8::from(failed))
}
