//! Runs a repro bundle again: `replay <bundle.json> [--content <dir>]`. Exit code 0 if the world ends where it did.
#![forbid(unsafe_code)]

use server::repro::{Bundle, replay};
use server::setup::build_world;
use std::path::PathBuf;
use std::process::ExitCode;

fn run(args: &[String]) -> Result<String, String> {
    let file = args
        .iter()
        .find(|a| a.ends_with(".json"))
        .ok_or("usage: replay <bundle.json> [--content <dir>]")?;
    let content = args
        .iter()
        .position(|a| a == "--content")
        .and_then(|at| args.get(at + 1))
        .map_or_else(|| PathBuf::from("content"), PathBuf::from);
    let text = std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
    let bundle: Bundle = serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
    let world = build_world(&content, bundle.seed, bundle.dev)?;
    let digest = replay(&bundle, world)?;
    Ok(format!(
        "replayed {} ticks and {} inputs: same world (digest {digest:016x})",
        bundle.ticks,
        bundle.inputs.len()
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("replay: {why}");
            ExitCode::FAILURE
        }
    }
}
