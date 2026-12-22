//! The crash-recovery journal: what a new document on the same content finds and gets back.

use super::testing::{all_text, content, dirt, four, object, open};
use super::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn with_recovery(dir: &TempDir, recovery: &Path) -> Document {
    let mut doc = open(dir);
    doc.set_recovery_dir(recovery);
    doc
}

fn folders(recovery: &Path, prefix: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(recovery) else {
        return Vec::new();
    };
    entries
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(prefix))
        .collect()
}

fn journal(recovery: &Path) -> PathBuf {
    let mut found = folders(recovery, "journal-");
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

fn zone() -> crate::zones::Zone {
    crate::zones::Zone {
        kind: crate::zones::ZoneKind::Safe,
        min: [1, 1],
        max: [4, 4],
    }
}

#[test]
fn a_new_document_gets_the_unsaved_work_back() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    assert!(doc.recovery().is_none());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    doc.place(&[object("heap", -9, 5, 0)]).unwrap();
    doc.create_region(
        Tiles {
            x: 3,
            y: 3,
            width: 1,
            length: 1,
        },
        0,
        'g',
    )
    .unwrap();
    doc.set_zone(None, Some(zone())).unwrap();
    let wanted = all_text(&doc);
    let (dirty, zones) = (doc.dirty(), doc.zones().clone());
    drop(doc);

    let mut again = with_recovery(&dir, recovery.path());
    let offered = again.recovery().unwrap();
    assert_eq!(offered.squares, dirty);
    assert!(offered.zones);
    assert!(!offered.stale);
    assert!(offered.when > 0);
    let delta = again.recover().unwrap();
    assert!(delta.zones);
    assert_eq!(delta.squares.len(), 3);
    assert_eq!(all_text(&again), wanted);
    assert_eq!(again.dirty(), dirty);
    assert_eq!(again.zones(), &zones);
    assert_eq!(again.undo_label(), "");
    assert!(again.recovery().is_none());

    // It survives a second crash, and saving it ends it.
    drop(again);
    let mut third = with_recovery(&dir, recovery.path());
    third.recover().unwrap();
    assert_eq!(all_text(&third), wanted);
    assert!(third.save(true).ok);
    assert!(with_recovery(&dir, recovery.path()).recovery().is_none());
    assert_eq!(all_text(&open(&dir)), wanted);
}

#[test]
fn undoing_to_clean_clears_it_and_redo_writes_it_again() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    doc.undo();
    assert!(folders(recovery.path(), "journal-").is_empty());
    doc.redo();
    assert_eq!(
        with_recovery(&dir, recovery.path())
            .recovery()
            .unwrap()
            .squares,
        vec![(0, 0, 0)]
    );
}

#[test]
fn an_open_step_is_journaled_when_it_is_committed() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.begin("stroke");
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    assert!(folders(recovery.path(), "journal-").is_empty());
    doc.commit();
    assert!(with_recovery(&dir, recovery.path()).recovery().is_some());
}

#[test]
fn only_the_squares_of_the_step_are_rewritten() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let first: Vec<PathBuf> = fs::read_dir(journal(recovery.path()))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| !p.ends_with("manifest.toml"))
        .collect();
    assert_eq!(first.len(), 1);
    let written = fs::metadata(&first[0]).unwrap().modified().unwrap();
    doc.place(&[object("crate", -5, 1, 0)]).unwrap();
    assert_eq!(
        fs::metadata(&first[0]).unwrap().modified().unwrap(),
        written
    );
    // What a step replaces is removed: one file a square, and the manifest.
    doc.place(&[object("crate", 2, 1, 0)]).unwrap();
    assert_eq!(fs::read_dir(journal(recovery.path())).unwrap().count(), 3);
}

#[test]
fn a_save_that_wrote_some_files_keeps_the_rest() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", -5, 1, 0), object("crate", 1, 1, 0)])
        .unwrap();
    // A folder where the temporary file goes: the second square cannot be written.
    fs::create_dir(dir.path().join("maps/0_0.tmp")).unwrap();
    let report = doc.save(true);
    assert!(!report.ok);
    assert_eq!(report.written, vec!["maps/-1_0.toml"]);
    let offered = with_recovery(&dir, recovery.path()).recovery().unwrap();
    assert_eq!(offered.squares, vec![(0, 0, 0)]);
}

#[test]
fn a_file_changed_since_is_stale_and_saving_conflicts() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let path = dir.path().join("maps/0_0.toml");
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    doc.set_zone(None, Some(zone())).unwrap();
    drop(doc);
    let theirs = dirt(0, 0, "spawn = { x = 41, y = 41 }\n", "");
    fs::write(&path, &theirs).unwrap();
    fs::write(dir.path().join("zones.toml"), "# theirs\n").unwrap();

    let mut doc = with_recovery(&dir, recovery.path());
    assert!(doc.recovery().unwrap().stale);
    doc.recover().unwrap();
    assert_eq!(doc.changed_on_disk(), vec![(0, 0, 0)]);
    let refused = doc.save(true);
    assert_eq!(refused.conflicts, vec!["maps/0_0.toml", "zones.toml"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);

    // Still stale after another crash.
    drop(doc);
    let mut doc = with_recovery(&dir, recovery.path());
    assert!(doc.recovery().unwrap().stale);
    doc.recover().unwrap();
    assert!(!doc.save(true).ok);
    // Taking the disk's version ends the conflict, zones too.
    doc.reload_from_disk(&doc.changed_on_disk()).unwrap();
    assert!(doc.dirty().is_empty());
    assert_eq!(doc.zones().header, "# theirs\n");
    assert!(doc.save(true).ok);
    assert!(folders(recovery.path(), "journal-").is_empty());
}

#[test]
fn saving_over_a_stale_square_backs_it_up_and_keeps_the_backup() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let path = dir.path().join("maps/0_0.toml");
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let ours = all_text(&doc);
    let theirs = dirt(0, 0, "spawn = { x = 41, y = 41 }\n", "");
    fs::write(&path, &theirs).unwrap();

    let mut doc = with_recovery(&dir, recovery.path());
    doc.recover().unwrap();
    let over = doc.save_over();
    assert!(over.ok, "{}", over.error);
    assert_eq!(all_text(&doc), ours);
    let backup = Path::new(&over.backup).join("maps/0_0.toml");
    assert_eq!(fs::read_to_string(&backup).unwrap(), theirs);
    // The journal is cleared and the backups are not.
    assert!(folders(recovery.path(), "journal-").is_empty());
    assert!(backup.exists());
    doc.place(&[object("crate", 2, 1, 0)]).unwrap();
    doc.undo();
    assert!(backup.exists());
}

#[test]
fn a_damaged_journal_reads_as_nothing() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let folder = journal(recovery.path());
    // A crash before the manifest leaves the earlier journal whole.
    fs::write(folder.join("0_0_0-ffffffffffffffff.toml"), "half").unwrap();
    assert!(with_recovery(&dir, recovery.path()).recovery().is_some());

    let manifest = fs::read_to_string(folder.join("manifest.toml")).unwrap();
    let file = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| !p.ends_with("manifest.toml") && !p.to_string_lossy().contains("ffff"))
        .unwrap();
    let text = fs::read_to_string(&file).unwrap();
    let is_nothing = || {
        let mut doc = with_recovery(&dir, recovery.path());
        assert!(doc.recovery().is_none());
        assert!(doc.recover().is_err());
        assert!(doc.dirty().is_empty());
    };
    fs::write(&file, &text[..text.len() / 2]).unwrap();
    is_nothing();
    fs::remove_file(&file).unwrap();
    is_nothing();
    fs::write(&file, &text).unwrap();
    fs::write(
        folder.join("manifest.toml"),
        &manifest[..manifest.len() / 2],
    )
    .unwrap();
    is_nothing();
    fs::remove_file(folder.join("manifest.toml")).unwrap();
    is_nothing();
}

#[test]
fn an_unanswered_journal_is_neither_overwritten_nor_deleted() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let left = all_text(&doc);
    drop(doc);
    let manifest = journal(recovery.path()).join("manifest.toml");
    let was = fs::read_to_string(&manifest).unwrap();

    // Opening, saving nothing and undoing nothing leave it alone.
    let mut doc = with_recovery(&dir, recovery.path());
    doc.set_recovery_dir(recovery.path());
    assert!(doc.save(false).ok);
    doc.undo();
    assert_eq!(fs::read_to_string(&manifest).unwrap(), was);

    // Edits move it aside, and it can still be had.
    doc.place(&[object("crate", -5, 1, 0)]).unwrap();
    let aside = folders(recovery.path(), "unanswered-");
    assert_eq!(aside.len(), 1);
    assert_eq!(
        fs::read_to_string(aside[0].join("manifest.toml")).unwrap(),
        was
    );
    doc.undo();
    assert!(folders(recovery.path(), "journal-").is_empty());
    assert!(aside[0].exists());
    doc.redo();
    doc.place(&[object("crate", 3, 1, 0)]).unwrap();
    let ours = doc.render((0, 0, 0)).unwrap();
    // The offered square replaces ours, which is backed up; the square it does not name stays.
    let delta = doc.recover().unwrap();
    let backup = Path::new(&delta.backup).join("maps/0_0.toml");
    assert_eq!(fs::read_to_string(backup).unwrap(), ours);
    assert!(
        all_text(&doc)
            .iter()
            .any(|t| left.contains(t) && t.0 == (0, 0, 0))
    );
    assert_eq!(doc.dirty(), vec![(-1, 0, 0), (0, 0, 0)]);
    assert!(folders(recovery.path(), "unanswered-").is_empty());
    let offered = with_recovery(&dir, recovery.path()).recovery().unwrap();
    assert_eq!(offered.squares, doc.dirty());
}

#[test]
fn discarding_removes_the_offered_journal_and_nothing_else() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let kept = recovery.path().join("disk-1/maps/0_0.toml");
    fs::create_dir_all(kept.parent().unwrap()).unwrap();
    fs::write(&kept, "kept").unwrap();

    let mut doc = with_recovery(&dir, recovery.path());
    doc.discard_recovery();
    assert!(doc.recovery().is_none());
    assert!(folders(recovery.path(), "journal-").is_empty());
    assert!(folders(recovery.path(), "unanswered-").is_empty());
    assert!(kept.exists());
}

#[test]
fn giving_up_changes_takes_back_squares_and_zones_and_keeps_a_copy() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    let before = all_text(&doc);
    // Zones alone count as unsaved too.
    doc.set_zone(None, Some(zone())).unwrap();
    assert!(doc.dirty().is_empty() && doc.zones_dirty());
    doc.discard_changes().unwrap();
    assert!(!doc.zones_dirty());

    doc.set_zone(None, Some(zone())).unwrap();
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let delta = doc.discard_changes().unwrap();
    assert!(doc.dirty().is_empty() && !doc.zones_dirty());
    assert_eq!(all_text(&doc), before);
    let kept = fs::read_to_string(Path::new(&delta.backup).join("maps/0_0.toml")).unwrap();
    assert!(kept.contains("crate"));
    let next = with_recovery(&dir, recovery.path());
    assert!(next.recovery().is_none(), "not offered as lost work");
}

#[test]
fn another_content_folder_has_its_own_journal() {
    let dir = four();
    let other = content(&[("0_0.toml", &dirt(0, 0, "spawn = { x = 4, y = 4 }\n", ""))]);
    let recovery = TempDir::new().unwrap();
    let mut doc = with_recovery(&dir, recovery.path());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let mut elsewhere = with_recovery(&other, recovery.path());
    assert!(elsewhere.recovery().is_none());
    elsewhere.place(&[object("crate", 2, 1, 0)]).unwrap();
    elsewhere.undo();
    assert!(with_recovery(&dir, recovery.path()).recovery().is_some());
}

#[test]
fn a_folder_that_cannot_be_written_does_not_stop_edits() {
    let dir = four();
    let holder = TempDir::new().unwrap();
    let not_a_folder = holder.path().join("file");
    fs::write(&not_a_folder, "x").unwrap();
    let mut doc = with_recovery(&dir, &not_a_folder);
    assert!(doc.take_journal_error().is_none());
    assert!(!doc.place(&[object("crate", 1, 1, 0)]).unwrap().is_empty());
    assert!(doc.take_journal_error().is_some());
    assert!(!doc.undo().is_empty());
    assert!(!doc.redo().is_empty());
}

/// The cost of the journal on the largest real square: `cargo test -p shared journal_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, not a check"]
fn journal_cost() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let recovery = TempDir::new().unwrap();
    let time = |journaled: bool| {
        let mut doc = Document::open(&root).unwrap();
        if journaled {
            doc.set_recovery_dir(recovery.path());
        }
        let mut times = Vec::new();
        for n in 0..100 {
            let started = std::time::Instant::now();
            // Never saved: the real content is only read.
            doc.place(&[object("crate", n % 60, 30, 0)]).unwrap();
            times.push(started.elapsed());
        }
        assert!(doc.take_journal_error().is_none());
        times.sort();
        (times[50], times[95])
    };
    eprintln!(
        "edit, median and 95th: {:?} without, {:?} with",
        time(false),
        time(true)
    );
}

/// The cost of the problem check after one edit, over the three fullest squares:
/// `cargo test -p shared problems_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a timing, not a check"]
fn problems_cost() {
    let content = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let mut doc = Document::open(&content).unwrap();
    doc.problems();
    let mut full: Vec<_> = doc
        .squares
        .iter()
        .map(|(&key, square)| (square.map.objects.len(), key))
        .collect();
    full.sort_unstable_by(|a, b| b.cmp(a));
    for &(count, key) in full.iter().take(3) {
        let mut took = Vec::new();
        for _ in 0..15 {
            doc.touched.insert(Tiles {
                x: key.0 * SIZE + 32,
                y: key.1 * SIZE + 32,
                width: 1,
                length: 1,
            });
            let started = std::time::Instant::now();
            doc.problems();
            took.push(started.elapsed());
        }
        took.sort_unstable();
        println!(
            "{key:?} with {count} objects: median {:?}, worst {:?}",
            took[7], took[14]
        );
    }
}
