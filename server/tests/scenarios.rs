//! Runs every scenario in `tests/scenarios/` against the shipped content, twice, and demands identical timelines
//! and final saves.

use server::scenario::{load_dir, run};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn every_scenario_passes_and_replays_identically() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../content");
    let scenarios = load_dir(&manifest.join("tests/scenarios")).expect("scenarios parse");
    assert!(!scenarios.is_empty());
    // Each scenario is its own world, so they run side by side: one thread per core, each taking the next one.
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::<String>::new());
    let workers = std::thread::available_parallelism().map_or(2, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(s) = scenarios.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if let Err(why) = check(&root, s) {
                        failures.lock().unwrap().push(why);
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// Passes, and twice over gives the same timeline and the same final save.
fn check(root: &std::path::Path, s: &server::scenario::Scenario) -> Result<(), String> {
    let a = run(root, s).map_err(|e| format!("{}: {e}", s.name))?;
    let b = run(root, s).map_err(|e| format!("{}: {e}", s.name))?;
    if !a.passed() {
        return Err(format!(
            "{}: {:?}\n{}",
            s.name,
            a.failures,
            a.timeline_text()
        ));
    }
    if a.timeline_text() != b.timeline_text() {
        return Err(format!("{}: timeline differs", s.name));
    }
    if a.snapshot != b.snapshot {
        return Err(format!("{}: final save differs", s.name));
    }
    Ok(())
}

#[test]
fn a_wrong_expectation_fails_and_unknown_keys_are_refused() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let wrong = server::scenario::parse(
        "name = \"w\"\n[start]\nat = [32, 32, 0]\n[[expect]]\nitem = \"item.scrip\"\nat_least = 1\n",
    )
    .unwrap();
    let outcome = run(&root, &wrong).unwrap();
    assert!(!outcome.passed());
    let unknown = server::scenario::parse(
        "name = \"u\"\n[start]\nat = [32, 32, 0]\n[[expect]]\nitem = \"item.nope\"\nat_least = 1\n",
    )
    .unwrap();
    assert!(run(&root, &unknown).is_err());
}
