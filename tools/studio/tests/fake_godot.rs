//! Runs `godot::run` against a stand-in "Godot" that prints a scripted log.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use std::path::{Path, PathBuf};
use studio::godot::{Mode, run};

fn fake(dir: &Path, body_windows: &str, body_unix: &str) -> String {
    let (name, body) = if cfg!(windows) {
        ("fake.cmd", format!("@echo off\r\n{body_windows}\r\n"))
    } else {
        ("fake.sh", format!("#!/bin/sh\n{body_unix}\n"))
    };
    let path: PathBuf = dir.join(name);
    std::fs::write(&path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path.to_string_lossy().into_owned()
}

#[test]
fn success_marker_ends_the_run_ok() {
    let dir = tempfile::tempdir().unwrap();
    let bin = fake(
        dir.path(),
        "echo hello\r\necho UI_OK window layout",
        "echo hello\necho UI_OK window layout",
    );
    let outcome = run(&bin, dir.path(), Mode::Ui, &[], None);
    assert!(outcome.ok, "{:?}", outcome.output);
    assert_eq!(outcome.output.len(), 1);
    assert!(outcome.output[0].starts_with("ok    ui  UI_OK window layout ("));
}

#[test]
fn the_first_error_fails_with_the_log_so_far() {
    let dir = tempfile::tempdir().unwrap();
    let script = "echo loading\r\necho SCRIPT ERROR: Parse Error: nope\r\necho UI_OK too late";
    let unix = "echo loading\necho 'SCRIPT ERROR: Parse Error: nope'\necho UI_OK too late";
    let bin = fake(dir.path(), script, unix);
    let outcome = run(&bin, dir.path(), Mode::Ui, &[], None);
    assert!(!outcome.ok);
    let last = outcome.output.last().unwrap();
    assert!(last.starts_with("FAIL  ui (first error after"), "{last}");
    assert!(outcome.output.iter().any(|l| l == "  loading"));
    assert!(
        outcome
            .output
            .iter()
            .any(|l| l.starts_with("  SCRIPT ERROR"))
    );
}

#[test]
fn exiting_without_a_result_fails_with_the_exit_code() {
    let dir = tempfile::tempdir().unwrap();
    let bin = fake(
        dir.path(),
        "echo nothing useful\r\nexit /b 3",
        "echo nothing useful\nexit 3",
    );
    let outcome = run(&bin, dir.path(), Mode::Ui, &[], None);
    assert!(!outcome.ok);
    assert_eq!(
        outcome.output.last().unwrap(),
        "FAIL  ui (exited with 3 and no result)"
    );
}

#[test]
fn a_run_with_no_result_times_out() {
    let dir = tempfile::tempdir().unwrap();
    let bin = fake(dir.path(), "ping -n 6 127.0.0.1 >nul", "sleep 5");
    let outcome = run(&bin, dir.path(), Mode::Ui, &[], Some(1));
    assert!(!outcome.ok);
    assert_eq!(
        outcome.output.last().unwrap(),
        "FAIL  ui (no result in 1 s)"
    );
}

#[test]
fn shot_succeeds_on_exit_zero_and_reports_the_saved_size() {
    let dir = tempfile::tempdir().unwrap();
    let bin = fake(
        dir.path(),
        "echo SHOT: 1920x1080\r\necho CROP: 320x240",
        "echo 'SHOT: 1920x1080'\necho 'CROP: 320x240'",
    );
    let outcome = run(
        &bin,
        dir.path(),
        Mode::Shot,
        &["/tmp/a.png".to_string()],
        None,
    );
    assert!(outcome.ok, "{:?}", outcome.output);
    assert!(
        outcome.output[0].ends_with("SHOT: 1920x1080 CROP: 320x240"),
        "{}",
        outcome.output[0]
    );
}

#[test]
fn a_missing_godot_says_how_to_fix_it() {
    let dir = tempfile::tempdir().unwrap();
    let outcome = run("studio-no-such-godot", dir.path(), Mode::Scripts, &[], None);
    assert!(!outcome.ok);
    assert!(outcome.output.last().unwrap().contains("set GODOT"));
}

#[test]
fn every_problem_is_listed_not_only_the_first() {
    let dir = tempfile::tempdir().unwrap();
    let lines = ["one", "two", "one", "three"].map(|n| format!("echo MAPS_FAIL:{n}"));
    let bin = fake(dir.path(), &lines.join("\r\n"), &lines.join("\n"));
    let outcome = run(&bin, dir.path(), Mode::Maps, &[], None);
    assert!(!outcome.ok);
    for wanted in [
        "    MAPS_FAIL:one",
        "    MAPS_FAIL:two",
        "    MAPS_FAIL:three",
    ] {
        let times = outcome.output.iter().filter(|l| *l == wanted).count();
        assert_eq!(times, 1, "{:?}", outcome.output);
    }
    assert!(outcome.output.last().unwrap().contains("3 in all"));
}
