//! Persistence: repository traits, the snapshot format and the SQLite implementation (ADR 0006, once written).

pub mod actor;
pub mod backup;
pub mod backup_names;
pub mod moderation;
pub mod offers;
pub mod snapshot;
pub mod sqlite;
mod sqlite_moderation;

use offers::{OffersError, StoredExchange};
use snapshot::{CharacterSnapshot, SnapshotError};
use std::future::Future;
use std::path::PathBuf;

pub use actor::{ForwardMsg, PersistConfig, PersistError, PersistHandle, Persistence, SaveRequest};
pub use snapshot::CURRENT_SCHEMA;
pub use sqlite::SqliteStore;

/// One line of the item audit log.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AuditEntry {
    pub tick: u64,
    /// Whose hands it entered or left; none for what happens on the ground.
    pub character_id: Option<i64>,
    /// Content id.
    pub item: u32,
    /// Positive into hands, negative out of them or out of the world.
    pub count: i64,
    #[serde(skip_deserializing, default = "default_reason")]
    pub reason: &'static str,
}

fn default_reason() -> &'static str {
    "unknown"
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: i64,
    pub username: String,
}

/// A character as loaded for login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedCharacter {
    pub id: i64,
    /// The display name as first created (later logins may differ in case or separators).
    pub name: String,
    pub snapshot: CharacterSnapshot,
    pub is_new: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("cannot open database {path}: {source}")]
    Open { path: PathBuf, source: sqlx::Error },
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
    /// The stored character could not be read. The row has been left untouched.
    #[error("character {character_id} is unreadable: {reason}")]
    Unreadable {
        character_id: i64,
        reason: SnapshotError,
    },
    #[error("character {0} does not exist")]
    NoSuchCharacter(i64),
    /// A character's offers could not be read. The row has been left untouched.
    #[error("the Exchange offers of character {character_id} are unreadable: {reason}")]
    UnreadableOffers {
        character_id: i64,
        reason: OffersError,
    },
}

pub trait AccountRepo {
    /// The account for `key` (a canonical name key), created on first use. Records the login time.
    fn find_or_create(
        &self,
        username: &str,
        key: &str,
        now: i64,
    ) -> impl Future<Output = Result<Account, StoreError>> + Send;

    /// The stored password hash of the account for `key`; `None` without an account, or for one without a password.
    fn password_hash(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Option<String>, StoreError>> + Send;

    /// Make an account with a password. `false`, changing nothing, if the name is taken.
    fn create_account(
        &self,
        username: &str,
        key: &str,
        password_hash: &str,
        now: i64,
    ) -> impl Future<Output = Result<bool, StoreError>> + Send;
}

pub trait ExchangeRepo {
    /// Everyone's offers, and the last `keep` trades of each item.
    fn load_exchange(
        &self,
        keep: u32,
    ) -> impl Future<Output = Result<StoredExchange, StoreError>> + Send;
}

pub trait CharacterRepo {
    /// The character with `key`, or a new one holding `spawn` (`is_new`). An unreadable row is an error and is
    /// never overwritten.
    fn load_or_create(
        &self,
        account: &Account,
        name: &str,
        key: &str,
        now: i64,
        spawn: CharacterSnapshot,
    ) -> impl Future<Output = Result<LoadedCharacter, StoreError>> + Send;

    /// Write the snapshot and the log lines that explain it, together or not at all.
    fn save(
        &self,
        character_id: i64,
        snapshot: &CharacterSnapshot,
        audit: &[AuditEntry],
        now: i64,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;

    /// The same for several characters, with their offers and trades, in one transaction: all of them or none.
    fn save_all(
        &self,
        saves: &[SaveRequest],
        now: i64,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;

    /// Log lines that belong to no character's save.
    fn record(
        &self,
        audit: &[AuditEntry],
        now: i64,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
}
