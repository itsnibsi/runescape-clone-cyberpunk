//! Runs every scenario in `tests/scenarios/` against the shipped content, twice, and demands identical timelines
//! and final saves.

use server::scenario::{load_dir, run};
use std::path::PathBuf;

#[test]
fn every_scenario_passes_and_replays_identically() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../content");
    let scenarios = load_dir(&manifest.join("tests/scenarios")).expect("scenarios parse");
    assert!(!scenarios.is_empty());
    for s in &scenarios {
        let a = run(&root, s).unwrap_or_else(|e| panic!("{}: {e}", s.name));
        let b = run(&root, s).unwrap();
        assert!(
            a.passed(),
            "{}: {:?}\n{}",
            s.name,
            a.failures,
            a.timeline_text()
        );
        assert_eq!(
            a.timeline_text(),
            b.timeline_text(),
            "{}: timeline differs",
            s.name
        );
        assert_eq!(a.snapshot, b.snapshot, "{}: final save differs", s.name);
    }
}
