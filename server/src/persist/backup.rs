//! Copies of the database made by the server itself, and putting one back.
//!
//! A copy is SQLite's own `VACUUM INTO`, on a connection of its own: the store's pool has one connection, and saves
//! would wait behind the copy. With WAL the copy only reads, so saves go on beside it. The copy is written under a
//! temporary name, opened and checked, and only then given its real name, so that every file with a real name is good.

use super::backup_names::{file_name, stamp, stamp_of, to_delete};
use crate::numbers::NUMBERS;
use crate::persist::actor::unix_now;
use sqlx::sqlite::{SqliteConnectOptions, SqliteLockingMode};
use sqlx::{ConnectOptions, Connection};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tracing::{error, info, warn};

/// What a temporary file's name ends with.
const TEMPORARY: &str = ".tmp";
/// What SQLite may leave beside a database.
const SIDECARS: [&str; 3] = ["-wal", "-shm", "-journal"];

#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("it cannot be read as a database: {0}")]
    Db(#[from] sqlx::Error),
    #[error("its integrity check failed: {0}")]
    Damaged(String),
}

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("the database path {0} has no file name that can be used")]
    Path(PathBuf),
    #[error("{what}: {source}")]
    Io {
        what: &'static str,
        source: io::Error,
    },
    #[error("copying the database failed: {0}")]
    Copy(sqlx::Error),
    #[error("the copy did not check out: {0}")]
    Check(#[from] CheckError),
}

#[derive(Debug, thiserror::Error)]
pub enum RestoreError {
    #[error("{0} is not a file")]
    NoBackup(PathBuf),
    #[error("{0} is the database itself")]
    Itself(PathBuf),
    #[error("{path} is no good: {source}")]
    Bad { path: PathBuf, source: CheckError },
    #[error("a server is running on {0}: stop it first")]
    InUse(PathBuf),
    #[error("{what}: {source}")]
    Io { what: String, source: io::Error },
}

/// `path` with `suffix` on the end of its name.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    PathBuf::from(name)
}

/// The folder the backups of `db` go in.
pub fn folder(db: &Path) -> PathBuf {
    match db.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join("backups"),
        _ => PathBuf::from("backups"),
    }
}

fn stem_of(db: &Path) -> Result<&str, BackupError> {
    (db.file_stem().and_then(|s| s.to_str())).ok_or_else(|| BackupError::Path(db.to_path_buf()))
}

fn io_error(what: &'static str) -> impl FnOnce(io::Error) -> BackupError {
    move |source| BackupError::Io { what, source }
}

/// Open the file read-only and see that it is a whole database of ours.
pub async fn check(path: &Path) -> Result<(), CheckError> {
    let mut conn = SqliteConnectOptions::new()
        .filename(path)
        .read_only(true)
        .connect()
        .await?;
    let checked = async {
        let found: Vec<(String,)> = sqlx::query_as("PRAGMA integrity_check")
            .fetch_all(&mut conn)
            .await?;
        if found.len() != 1 || found[0].0 != "ok" {
            let lines: Vec<String> = found.into_iter().take(5).map(|r| r.0).collect();
            return Err(CheckError::Damaged(lines.join("; ")));
        }
        for count in [
            "SELECT count(*) FROM accounts",
            "SELECT count(*) FROM characters",
        ] {
            let _: (i64,) = sqlx::query_as(count).fetch_one(&mut conn).await?;
        }
        Ok(())
    }
    .await;
    // Closed whatever was found, or Windows would not let the file be renamed.
    let closed = conn.close().await;
    checked?;
    Ok(closed?)
}

/// Remove what a server that died while copying left behind.
fn clear_leftovers(dir: &Path, stem: &str) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let whole = SIDECARS
            .iter()
            .find_map(|s| name.strip_suffix(s))
            .unwrap_or(name);
        if let Some(real) = whole.strip_suffix(TEMPORARY)
            && stamp_of(real, stem).is_some()
        {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// Write a consistent copy of the database at `db` to `to`, which must not be there yet.
async fn copy(db: &Path, to: &str) -> Result<(), sqlx::Error> {
    let mut conn = SqliteConnectOptions::new()
        .filename(db)
        .create_if_missing(false)
        .busy_timeout(Duration::from_secs(5))
        .connect()
        .await?;
    let done = sqlx::query("VACUUM INTO ?")
        .bind(to)
        .execute(&mut conn)
        .await;
    let closed = conn.close().await;
    done?;
    closed
}

/// Delete the backups no longer kept. A failure here spoils nothing and is only said.
fn prune(dir: &Path, stem: &str, just_made: &str) {
    let listed = fs::read_dir(dir).and_then(|entries| {
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry?;
            // Never a folder or a link, whatever it is called.
            if entry.file_type()?.is_file()
                && let Ok(name) = entry.file_name().into_string()
            {
                names.push(name);
            }
        }
        Ok(names)
    });
    let names = match listed {
        Ok(names) => names,
        Err(e) => return warn!(error = %e, "could not list the backups; none deleted"),
    };
    for name in to_delete(&names, stem, just_made) {
        if let Err(e) = fs::remove_file(dir.join(&name)) {
            warn!(%name, error = %e, "could not delete an old backup");
        }
    }
}

/// One backup of the database at `db`, made at `now`: copied, checked, named, and the old ones thinned out. On any
/// failure the older backups are as they were.
pub async fn back_up(db: &Path, now: i64) -> Result<PathBuf, BackupError> {
    let stem = stem_of(db)?;
    let dir = folder(db);
    fs::create_dir_all(&dir).map_err(io_error("cannot make the backups folder"))?;
    clear_leftovers(&dir, stem).map_err(io_error("cannot clear an unfinished backup"))?;
    let name = file_name(stem, now);
    let path = dir.join(&name);
    let temporary = beside(&path, TEMPORARY);
    let to = temporary
        .to_str()
        .ok_or_else(|| BackupError::Path(temporary.clone()))?;
    let made = async {
        copy(db, to).await.map_err(BackupError::Copy)?;
        check(&temporary).await?;
        // On the disk before it counts as a backup.
        File::options()
            .write(true)
            .open(&temporary)
            .and_then(|f| f.sync_all())
            .map_err(io_error("cannot write the backup to disk"))?;
        fs::rename(&temporary, &path).map_err(io_error("cannot name the backup"))
    }
    .await;
    if let Err(e) = made {
        if let Err(left) = fs::remove_file(&temporary)
            && left.kind() != io::ErrorKind::NotFound
        {
            warn!(error = %left, "could not remove the unfinished backup");
        }
        return Err(e);
    }
    prune(&dir, stem, &name);
    Ok(path)
}

/// How often backups are made.
#[derive(Clone, Copy, Debug)]
pub struct Every {
    pub interval: Duration,
    /// After a failure, this long until the next try.
    pub retry: Duration,
}

impl Default for Every {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(60 * 60),
            retry: Duration::from_secs(5 * 60),
        }
    }
}

/// The task that makes backups while a server runs.
pub struct Backups {
    stop: oneshot::Sender<()>,
    task: JoinHandle<()>,
}

/// Make one and record how it went. `true` if it is good.
async fn attempt(db: &Path) -> bool {
    let now = unix_now();
    match back_up(db, now).await {
        Ok(path) => {
            NUMBERS.backup_done(now);
            info!(path = %path.display(), "backup made");
            true
        }
        Err(e) => {
            NUMBERS.backup_failed();
            error!(error = %e, "backup failed; the older ones are untouched");
            false
        }
    }
}

impl Backups {
    /// One an interval from now, and so on.
    pub fn start(db: PathBuf, every: Every) -> Self {
        let (stop, mut stopped) = oneshot::channel();
        let task = tokio::spawn(async move {
            let mut wait = every.interval;
            loop {
                tokio::select! {
                    // Also when the sender is dropped.
                    _ = &mut stopped => break,
                    () = tokio::time::sleep(wait) => {
                        wait = if attempt(&db).await { every.interval } else { every.retry };
                    }
                }
            }
            attempt(&db).await;
        });
        Self { stop, task }
    }

    /// Make the last one and end. Call once the final saves are written.
    pub async fn finish(self) {
        let _ = self.stop.send(());
        if let Err(e) = self.task.await {
            error!(error = %e, "the backup task failed");
        }
    }
}

/// Held by whoever may change the database file: a running online server, or a restore. It is a lock of the operating
/// system on `<db>.lock`, which is let go when the process ends however it ends, so a crash cannot leave it stuck.
/// The file itself stays: removing it would let two processes lock two different files of the same name.
#[derive(Debug)]
pub struct DbLock(#[expect(dead_code, reason = "held for its lock")] File);

impl DbLock {
    /// `None` if another holds it.
    pub fn take(db: &Path) -> io::Result<Option<Self>> {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(beside(db, ".lock"))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Self(file))),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(e)) => Err(e),
        }
    }
}

/// Whether anything has the database open. A server without `--online` takes no lock file, but every connection to a
/// database in WAL mode keeps a shared lock on it, so asking for it all to ourselves fails while there is one.
async fn open_elsewhere(db: &Path) -> bool {
    let asked = async {
        let mut conn = SqliteConnectOptions::new()
            .filename(db)
            .create_if_missing(false)
            .locking_mode(SqliteLockingMode::Exclusive)
            .busy_timeout(Duration::from_millis(500))
            .connect()
            .await?;
        let got = sqlx::raw_sql("BEGIN EXCLUSIVE; COMMIT")
            .execute(&mut conn)
            .await;
        let closed = conn.close().await;
        got?;
        closed
    };
    match asked.await {
        Ok(()) => false,
        Err(sqlx::Error::Database(e)) if is_busy(e.code().as_deref()) => true,
        // A database too damaged to open is a reason to restore, not to refuse.
        Err(e) => {
            warn!(error = %e, "the present database cannot be opened; restoring over it");
            false
        }
    }
}

/// SQLite's `BUSY` or `LOCKED`, in any of their extended forms.
fn is_busy(code: Option<&str>) -> bool {
    matches!(
        code.and_then(|c| c.parse::<u32>().ok()).map(|c| c & 0xff),
        Some(5 | 6)
    )
}

/// Put the backup at `backup` in place of the database at `db`, moving what was there aside. Says what it did.
pub async fn restore(db: &Path, backup: &Path, now: i64) -> Result<String, RestoreError> {
    let failed = |what: String| move |source| RestoreError::Io { what, source };
    if !backup.is_file() {
        return Err(RestoreError::NoBackup(backup.to_path_buf()));
    }
    if db.exists()
        && fs::canonicalize(db).map_err(failed("cannot look at the database".into()))?
            == fs::canonicalize(backup).map_err(failed("cannot look at the backup".into()))?
    {
        return Err(RestoreError::Itself(db.to_path_buf()));
    }
    check(backup).await.map_err(|source| RestoreError::Bad {
        path: backup.to_path_buf(),
        source,
    })?;
    let in_use = || RestoreError::InUse(db.to_path_buf());
    // Asked before the lock file is made, so that refusing changes nothing.
    if db.is_file() && open_elsewhere(db).await {
        return Err(in_use());
    }
    let _lock = DbLock::take(db)
        .map_err(failed("cannot lock the database".into()))?
        .ok_or_else(in_use)?;

    let aside = beside(db, &format!(".before-restore-{}", stamp(now)));
    // The database and its journals move together, or SQLite would apply the old ones to the restored file.
    let moves: Vec<(PathBuf, PathBuf)> = std::iter::once("")
        .chain(SIDECARS)
        .map(|s| (beside(db, s), beside(&aside, s)))
        .filter(|(from, _)| from.exists())
        .collect();
    if let Some((_, to)) = moves.iter().find(|(_, to)| to.exists()) {
        let taken = io::Error::new(io::ErrorKind::AlreadyExists, "try again in a second");
        return Err(failed(format!("{} is already there", to.display()))(taken));
    }
    // Copied in full before anything is moved: a full disk changes nothing. By SQLite, not as a file, so that what a
    // database still has in its journal comes along.
    let incoming = beside(db, ".restoring");
    if let Err(e) = fs::remove_file(&incoming)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(failed("cannot clear an unfinished restore".into())(e));
    }
    let copied = async {
        let to = incoming
            .to_str()
            .ok_or_else(|| io::Error::other("the path is not text"))?;
        copy(backup, to).await.map_err(io::Error::other)?;
        File::options().write(true).open(&incoming)?.sync_all()
    }
    .await;
    if let Err(e) = copied {
        let _ = fs::remove_file(&incoming);
        return Err(failed("cannot copy the backup".into())(e));
    }
    for (from, to) in &moves {
        fs::rename(from, to).map_err(failed(format!(
            "cannot move {} to {}",
            from.display(),
            to.display()
        )))?;
    }
    fs::rename(&incoming, db).map_err(failed(format!(
        "cannot put {} at {}; the old database is at {}",
        incoming.display(),
        db.display(),
        aside.display()
    )))?;

    let old = if moves.is_empty() {
        "there was no database there before".to_string()
    } else {
        format!("the database that was there is now {}", aside.display())
    };
    Ok(format!(
        "restored {} from {}; {old}",
        db.display(),
        backup.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::{AccountRepo, SqliteStore};

    const NOW: i64 = 1_798_162_200;

    async fn store(db: &Path) -> SqliteStore {
        SqliteStore::open(db).await.unwrap()
    }

    async fn account(store: &SqliteStore, name: &str) {
        assert!(store.create_account(name, name, "hash", 0).await.unwrap());
    }

    async fn names_in(db: &Path) -> Vec<String> {
        let mut conn = SqliteConnectOptions::new()
            .filename(db)
            .read_only(true)
            .connect()
            .await
            .unwrap();
        let rows: Vec<(String,)> = sqlx::query_as("SELECT username FROM accounts ORDER BY id")
            .fetch_all(&mut conn)
            .await
            .unwrap();
        conn.close().await.unwrap();
        rows.into_iter().map(|r| r.0).collect()
    }

    fn listing(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[tokio::test]
    async fn a_backup_holds_what_the_database_held() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let store = store(&db).await;
        account(&store, "ann").await;
        let made = back_up(&db, NOW).await.unwrap();
        account(&store, "bob").await;
        assert_eq!(made, dir.path().join("backups/realm-20261225T013000Z.db"));
        assert_eq!(names_in(&made).await, ["ann"]);
        // Nothing but the backup: no temporary file and nothing beside it.
        assert_eq!(listing(&folder(&db)), ["realm-20261225T013000Z.db"]);
    }

    #[tokio::test]
    async fn saves_go_on_while_a_backup_is_made() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let store = store(&db).await;
        account(&store, "ann").await;
        // Enough that the copy takes a while.
        sqlx::raw_sql(
            "CREATE TABLE ballast (x BLOB); \
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000) \
             INSERT INTO ballast SELECT randomblob(2000) FROM n",
        )
        .execute(store.pool())
        .await
        .unwrap();
        let path = db.clone();
        let copying = tokio::spawn(async move { back_up(&path, NOW).await });
        let mut written = 0;
        while !copying.is_finished() {
            written += 1;
            account(&store, &format!("n{written}")).await;
        }
        let made = copying.await.unwrap().unwrap();
        // Were saves held up, only the one that waited would have got in.
        assert!(written > 3, "{written}");
        check(&made).await.unwrap();
    }

    #[tokio::test]
    async fn a_copy_that_does_not_check_out_is_thrown_away() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let good = store(&db).await;
        back_up(&db, NOW).await.unwrap();
        // Not one of ours any more: the check must refuse the copy.
        sqlx::raw_sql("PRAGMA foreign_keys = OFF; DROP TABLE characters")
            .execute(good.pool())
            .await
            .unwrap();
        let failed = back_up(&db, NOW + 3600).await;
        assert!(matches!(failed, Err(BackupError::Check(_))), "{failed:?}");
        assert_eq!(listing(&folder(&db)), ["realm-20261225T013000Z.db"]);
    }

    #[tokio::test]
    async fn a_folder_that_cannot_be_written_is_an_error_and_no_more() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let _store = store(&db).await;
        // A file where the folder should be.
        fs::write(folder(&db), "").unwrap();
        let failed = back_up(&db, NOW).await;
        assert!(matches!(failed, Err(BackupError::Io { .. })), "{failed:?}");
    }

    #[tokio::test]
    async fn what_a_crash_left_is_cleared_and_other_files_stay() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let _store = store(&db).await;
        let backups = folder(&db);
        fs::create_dir(&backups).unwrap();
        for name in [
            "realm-20260101T000000Z.db.tmp",
            "realm-20260101T000000Z.db.tmp-journal",
            "other-20260101T000000Z.db.tmp",
            "mine.tmp",
        ] {
            fs::write(backups.join(name), "half").unwrap();
        }
        back_up(&db, NOW).await.unwrap();
        assert_eq!(
            listing(&backups),
            [
                "mine.tmp",
                "other-20260101T000000Z.db.tmp",
                "realm-20261225T013000Z.db"
            ]
        );
    }

    #[tokio::test]
    async fn old_backups_are_thinned_out() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let _store = store(&db).await;
        for minute in 0..26 {
            back_up(&db, NOW + minute * 60).await.unwrap();
        }
        let left = listing(&folder(&db));
        assert_eq!(left.len(), 24);
        assert_eq!(left[0], file_name("realm", NOW + 120));
    }

    #[tokio::test]
    async fn the_task_tries_again_after_a_failure_and_makes_one_at_the_end() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let _store = store(&db).await;
        fs::write(folder(&db), "").unwrap();
        let every = Every {
            interval: Duration::from_millis(20),
            retry: Duration::from_millis(20),
        };
        let task = Backups::start(db.clone(), every);
        tokio::time::sleep(Duration::from_millis(100)).await;
        fs::remove_file(folder(&db)).unwrap();
        let patient = tokio::time::Instant::now() + Duration::from_secs(10);
        while !folder(&db).is_dir() || listing(&folder(&db)).is_empty() {
            assert!(tokio::time::Instant::now() < patient, "never tried again");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        task.finish().await;

        // With nothing due for an hour, stopping still makes one.
        let other = dir.path().join("other.db");
        let _other = store(&other).await;
        Backups::start(other.clone(), Every::default())
            .finish()
            .await;
        let of_other = listing(&folder(&other));
        assert_eq!(
            of_other.iter().filter(|n| n.starts_with("other-")).count(),
            1
        );
    }

    #[tokio::test]
    async fn restoring_puts_the_copy_in_place_and_keeps_the_old() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let open = store(&db).await;
        account(&open, "ann").await;
        let made = back_up(&db, NOW).await.unwrap();
        account(&open, "bob").await;
        open.pool().close().await;
        // As after a crash: journals beside the database. They go aside with it.
        fs::write(beside(&db, "-journal"), "").unwrap();

        let said = restore(&db, &made, NOW).await.unwrap();
        let aside = dir.path().join("realm.db.before-restore-20261225T013000Z");
        assert!(said.contains(&aside.display().to_string()), "{said}");
        assert!(!beside(&db, "-journal").exists());
        assert_eq!(names_in(&db).await, ["ann"]);
        let old = store(&aside).await;
        assert_eq!(names_in(&aside).await, ["ann", "bob"]);
        old.pool().close().await;
        assert!(made.is_file(), "the backup is copied, not moved");
    }

    #[tokio::test]
    async fn restoring_is_refused_while_the_database_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let open = store(&db).await;
        account(&open, "ann").await;
        let made = back_up(&db, NOW).await.unwrap();
        let before = listing(dir.path());
        // A server without `--online`: no lock file, only an idle connection.
        let refused = restore(&db, &made, NOW).await;
        assert!(
            matches!(refused, Err(RestoreError::InUse(_))),
            "{refused:?}"
        );
        assert_eq!(listing(dir.path()), before);
        open.pool().close().await;

        // An online server holds the lock even with the database closed.
        let lock = DbLock::take(&db).unwrap().unwrap();
        assert!(DbLock::take(&db).unwrap().is_none());
        let refused = restore(&db, &made, NOW).await;
        assert!(
            matches!(refused, Err(RestoreError::InUse(_))),
            "{refused:?}"
        );
        drop(lock);
        restore(&db, &made, NOW).await.unwrap();
    }

    #[tokio::test]
    async fn a_bad_backup_is_not_restored() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let open = store(&db).await;
        account(&open, "ann").await;
        open.pool().close().await;
        let bad = dir.path().join("bad.db");
        fs::write(&bad, "not a database at all, only some words").unwrap();
        let before = listing(dir.path());
        let refused = restore(&db, &bad, NOW).await;
        assert!(
            matches!(refused, Err(RestoreError::Bad { .. })),
            "{refused:?}"
        );
        let missing = restore(&db, &dir.path().join("none.db"), NOW).await;
        assert!(matches!(missing, Err(RestoreError::NoBackup(_))));
        let itself = restore(&db, &db, NOW).await;
        assert!(matches!(itself, Err(RestoreError::Itself(_))));
        assert_eq!(listing(dir.path()), before);
    }

    #[tokio::test]
    async fn what_is_still_in_a_journal_is_restored_too() {
        let dir = tempfile::tempdir().unwrap();
        let live = dir.path().join("live.db");
        let open = store(&live).await;
        account(&open, "ann").await;
        // As a database moved aside after a crash would be: its newest rows only in the journal.
        let left = dir.path().join("left.db");
        fs::copy(&live, &left).unwrap();
        fs::copy(beside(&live, "-wal"), beside(&left, "-wal")).unwrap();
        let db = dir.path().join("realm.db");
        restore(&db, &left, NOW).await.unwrap();
        assert_eq!(names_in(&db).await, ["ann"]);
        open.pool().close().await;
    }

    #[tokio::test]
    async fn a_damaged_database_can_still_be_restored_over() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let open = store(&db).await;
        account(&open, "ann").await;
        let made = back_up(&db, NOW).await.unwrap();
        open.pool().close().await;
        fs::write(
            &db,
            "scrambled beyond any use, and well past the header size",
        )
        .unwrap();
        restore(&db, &made, NOW).await.unwrap();
        assert_eq!(names_in(&db).await, ["ann"]);
    }
}
