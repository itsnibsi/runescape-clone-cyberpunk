use std::process::ExitCode;
use studio::{check, doctor, find_root, godot};

const USAGE: &str = "usage:
  studio check [--ci] [--json]               fmt, clippy, tests, content-check, and the optional tool checks
  studio build                                build the server and the client extension
  studio doctor [--strict]                    installed tool versions against the pins in .github/workflows/ci.yml
  studio godot <mode> [args] [--timeout=N]    mode: scripts|smoke|ui|login|gallery|world|shot (shot <abs .png> [game args])";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(root) = find_root() else {
        eprintln!("studio: run it from inside the project folder");
        return ExitCode::from(2);
    };
    let flag = |name: &str| args[1..].iter().any(|a| a == name);
    let failed = match args.first().map(String::as_str) {
        Some("check") if flag("--json") => {
            check::run_all_json(&root, &check::check_steps(&root), flag("--ci"))
        }
        Some("check") => check::run_all(&root, &check::check_steps(&root), flag("--ci")),
        Some("build") => check::run_all(&root, &check::build_steps(), false),
        Some("doctor") => doctor::run(&root, flag("--strict")),
        Some("godot") => {
            let Some(mode) = args.get(1).and_then(|m| godot::Mode::parse(m)) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let mut timeout = None;
            let mut rest = Vec::new();
            for arg in &args[2..] {
                match arg.strip_prefix("--timeout=").map(str::parse::<u64>) {
                    Some(Ok(secs)) => timeout = Some(secs),
                    _ => rest.push(arg.clone()),
                }
            }
            let outcome = godot::run(&godot::godot_binary(), &root, mode, &rest, timeout);
            for line in &outcome.output {
                println!("{line}");
            }
            !outcome.ok
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    ExitCode::from(u8::from(failed))
}
