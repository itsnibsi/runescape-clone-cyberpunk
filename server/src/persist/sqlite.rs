//! SQLite implementation of the repositories. Parameterised queries only.

use super::offers::{OFFERS_SCHEMA, OffersSnapshot, StoredExchange, TradeRecord};
use super::snapshot::{CURRENT_SCHEMA, CharacterSnapshot};
use super::{
    Account, AccountRepo, AuditEntry, CharacterRepo, ExchangeRepo, LoadedCharacter, SaveRequest,
    StoreError,
};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use std::path::Path;
use std::time::Duration;

#[derive(Clone)]
pub struct SqliteStore {
    pool: SqlitePool,
}

impl SqliteStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Open (creating if missing) the database file at `path`, with WAL, a busy timeout and foreign keys, and run
    /// the migrations. `":memory:"` gives a private in-memory database.
    pub async fn open(path: &Path) -> Result<Self, StoreError> {
        let open_err = |source| StoreError::Open {
            path: path.to_path_buf(),
            source,
        };
        let memory = path.as_os_str() == ":memory:";
        let mut options = if memory {
            SqliteConnectOptions::new().in_memory(true)
        } else {
            SqliteConnectOptions::new()
                .filename(path)
                .create_if_missing(true)
                .journal_mode(SqliteJournalMode::Wal)
        };
        options = options
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let mut pool = SqlitePoolOptions::new().max_connections(1);
        if memory {
            // A dropped connection would take the database with it.
            pool = pool.idle_timeout(None).max_lifetime(None);
        } else {
            // Never without its connection for long: that is what shows a restore that the database is in use
            // (`backup::restore`).
            pool = pool.min_connections(1);
        }
        let pool = pool.connect_with(options).await.map_err(open_err)?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|e| open_err(e.into()))?;
        Ok(Self { pool })
    }
}

impl AccountRepo for SqliteStore {
    async fn find_or_create(
        &self,
        username: &str,
        key: &str,
        now: i64,
    ) -> Result<Account, StoreError> {
        let mut tx = self.pool.begin().await?;
        let existing: Option<(i64, String)> =
            sqlx::query_as("SELECT id, username FROM accounts WHERE username_key = ?")
                .bind(key)
                .fetch_optional(&mut *tx)
                .await?;
        let account = match existing {
            Some((id, username)) => {
                sqlx::query("UPDATE accounts SET last_login = ? WHERE id = ?")
                    .bind(now)
                    .bind(id)
                    .execute(&mut *tx)
                    .await?;
                Account { id, username }
            }
            None => {
                let id = sqlx::query(
                    "INSERT INTO accounts (username, username_key, created_at, last_login) VALUES (?, ?, ?, ?)",
                )
                .bind(username)
                .bind(key)
                .bind(now)
                .bind(now)
                .execute(&mut *tx)
                .await?
                .last_insert_rowid();
                Account {
                    id,
                    username: username.to_string(),
                }
            }
        };
        tx.commit().await?;
        Ok(account)
    }

    async fn password_hash(&self, key: &str) -> Result<Option<String>, StoreError> {
        let row: Option<(Option<String>,)> =
            sqlx::query_as("SELECT password_hash FROM accounts WHERE username_key = ?")
                .bind(key)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.and_then(|r| r.0))
    }

    async fn create_account(
        &self,
        username: &str,
        key: &str,
        password_hash: &str,
        now: i64,
    ) -> Result<bool, StoreError> {
        let done = sqlx::query(
            "INSERT INTO accounts (username, username_key, password_hash, created_at, last_login) \
             VALUES (?, ?, ?, ?, ?) ON CONFLICT (username_key) DO NOTHING",
        )
        .bind(username)
        .bind(key)
        .bind(password_hash)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected() == 1)
    }
}

impl CharacterRepo for SqliteStore {
    async fn load_or_create(
        &self,
        account: &Account,
        name: &str,
        key: &str,
        now: i64,
        spawn: CharacterSnapshot,
    ) -> Result<LoadedCharacter, StoreError> {
        let mut tx = self.pool.begin().await?;
        let row: Option<(i64, String, i64, String)> = sqlx::query_as(
            "SELECT id, name, schema_version, data FROM characters WHERE name_key = ?",
        )
        .bind(key)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some((id, name, version, data)) = row {
            let snapshot =
                CharacterSnapshot::from_stored(u32::try_from(version).unwrap_or(0), &data)
                    .map_err(|reason| StoreError::Unreadable {
                        character_id: id,
                        reason,
                    })?;
            return Ok(LoadedCharacter {
                id,
                name,
                snapshot,
                is_new: false,
            });
        }
        let id = sqlx::query(
            "INSERT INTO characters (account_id, name, name_key, schema_version, data, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(account.id)
        .bind(name)
        .bind(key)
        .bind(i64::from(CURRENT_SCHEMA))
        .bind(spawn.to_json())
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await?
        .last_insert_rowid();
        tx.commit().await?;
        Ok(LoadedCharacter {
            id,
            name: name.to_string(),
            snapshot: spawn,
            is_new: true,
        })
    }

    async fn save(
        &self,
        character_id: i64,
        snapshot: &CharacterSnapshot,
        audit: &[AuditEntry],
        now: i64,
    ) -> Result<(), StoreError> {
        let mut tx = self.pool.begin().await?;
        write_character(&mut tx, character_id, snapshot, audit, now).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn save_all(&self, saves: &[SaveRequest], now: i64) -> Result<(), StoreError> {
        // An early return drops the transaction, which rolls all of it back.
        let mut tx = self.pool.begin().await?;
        for save in saves {
            let id = save.character_id;
            if let Some(snapshot) = &save.snapshot {
                write_character(&mut tx, id, snapshot, &[], now).await?;
            }
            if let Some(offers) = &save.offers {
                write_offers(&mut tx, id, offers, now).await?;
            }
            log_trades(&mut tx, &save.trades, now).await?;
            log_items(&mut tx, &save.audit, now).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    async fn record(&self, audit: &[AuditEntry], now: i64) -> Result<(), StoreError> {
        let mut tx = self.pool.begin().await?;
        log_items(&mut tx, audit, now).await?;
        tx.commit().await?;
        Ok(())
    }
}

impl ExchangeRepo for SqliteStore {
    async fn load_exchange(&self, keep: u32) -> Result<StoredExchange, StoreError> {
        let rows: Vec<(i64, i64, String)> = sqlx::query_as(
            "SELECT character_id, schema_version, data FROM exchange_offers ORDER BY character_id",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut offers = Vec::new();
        for (character_id, version, data) in rows {
            let version = u32::try_from(version).unwrap_or(0);
            let stored = OffersSnapshot::from_stored(version, &data).map_err(|reason| {
                StoreError::UnreadableOffers {
                    character_id,
                    reason,
                }
            })?;
            offers.push((character_id, stored));
        }
        let trades: Vec<(i64, i64, i64)> = sqlx::query_as(
            "SELECT item, count, price FROM \
             (SELECT id, item, count, price, ROW_NUMBER() OVER (PARTITION BY item ORDER BY id DESC) AS age \
              FROM exchange_trades) WHERE age <= ? ORDER BY id",
        )
        .bind(i64::from(keep))
        .fetch_all(&self.pool)
        .await?;
        let whole = |n: i64| u32::try_from(n).unwrap_or(0);
        let trades = trades
            .into_iter()
            .map(|(item, count, price)| (whole(item), whole(count), whole(price)))
            .collect();
        Ok(StoredExchange { offers, trades })
    }
}

async fn write_offers(
    tx: &mut sqlx::SqliteConnection,
    character_id: i64,
    offers: &OffersSnapshot,
    now: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO exchange_offers (character_id, schema_version, data, updated_at) VALUES (?, ?, ?, ?) \
         ON CONFLICT (character_id) DO UPDATE SET schema_version = excluded.schema_version, \
         data = excluded.data, updated_at = excluded.updated_at",
    )
    .bind(character_id)
    .bind(i64::from(OFFERS_SCHEMA))
    .bind(offers.to_json())
    .bind(now)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

async fn log_trades(
    tx: &mut sqlx::SqliteConnection,
    trades: &[TradeRecord],
    now: i64,
) -> Result<(), sqlx::Error> {
    for trade in trades {
        sqlx::query(
            "INSERT INTO exchange_trades (at, tick, item, count, price, buyer_id, seller_id) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(now)
        .bind(shared::numeric::sat_i64(trade.tick))
        .bind(i64::from(trade.item))
        .bind(i64::from(trade.count))
        .bind(i64::from(trade.price))
        .bind(trade.buyer)
        .bind(trade.seller)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

async fn write_character(
    tx: &mut sqlx::SqliteConnection,
    character_id: i64,
    snapshot: &CharacterSnapshot,
    audit: &[AuditEntry],
    now: i64,
) -> Result<(), StoreError> {
    let done = sqlx::query(
        "UPDATE characters SET schema_version = ?, data = ?, updated_at = ? WHERE id = ?",
    )
    .bind(i64::from(CURRENT_SCHEMA))
    .bind(snapshot.to_json())
    .bind(now)
    .bind(character_id)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Err(StoreError::NoSuchCharacter(character_id));
    }
    log_items(tx, audit, now).await?;
    Ok(())
}

async fn log_items(
    tx: &mut sqlx::SqliteConnection,
    audit: &[AuditEntry],
    now: i64,
) -> Result<(), sqlx::Error> {
    for line in audit {
        sqlx::query(
            "INSERT INTO item_audit (at, tick, character_id, item, count, reason) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(now)
        .bind(shared::numeric::sat_i64(line.tick))
        .bind(line.character_id)
        .bind(i64::from(line.item))
        .bind(line.count)
        .bind(line.reason)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::offers::StoredBought;
    use shared::coords::TileCoord;
    use shared::names::{canonical_key, validate_name};

    fn at(x: i32) -> CharacterSnapshot {
        CharacterSnapshot {
            position: TileCoord::new(x, 32, 0),
            layout: String::new(),
            inventory: Vec::new(),
            worn: Vec::new(),
            bank: Vec::new(),
            implants: Vec::new(),
            charge: shared::implant::CHARGE_MAX,
            known_stops: Some(Vec::new()),
            lost: Vec::new(),
            ignored: Vec::new(),
            vars: Vec::new(),
            skills: Vec::new(),
            pools: Vec::new(),
            cache: None,
        }
    }

    async fn store() -> SqliteStore {
        SqliteStore::open(Path::new(":memory:")).await.unwrap()
    }

    async fn login(s: &SqliteStore, raw: &str, now: i64, spawn_x: i32) -> LoadedCharacter {
        let name = validate_name(raw).unwrap();
        let key = canonical_key(&name);
        let account = s.find_or_create(&name, &key, now).await.unwrap();
        s.load_or_create(&account, &name, &key, now, at(spawn_x))
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn account_is_created_once_and_variants_find_it() {
        let s = store().await;
        let a = s.find_or_create("Bob Smith", "bobsmith", 10).await.unwrap();
        let b = s.find_or_create("BOB_smith", "bobsmith", 20).await.unwrap();
        assert_eq!(a.id, b.id);
        assert_eq!(b.username, "Bob Smith", "first spelling wins");
        let last: (i64,) = sqlx::query_as("SELECT last_login FROM accounts WHERE id = ?")
            .bind(a.id)
            .fetch_one(s.pool())
            .await
            .unwrap();
        assert_eq!(last.0, 20);
        let other = s.find_or_create("Alice", "alice", 30).await.unwrap();
        assert_ne!(other.id, a.id);
    }

    #[tokio::test]
    async fn an_account_with_a_password_is_made_once() {
        let s = store().await;
        assert_eq!(s.password_hash("bob").await.unwrap(), None);
        assert!(s.create_account("Bob", "bob", "hash 1", 1).await.unwrap());
        assert!(!s.create_account("BOB", "bob", "hash 2", 2).await.unwrap());
        assert_eq!(
            s.password_hash("bob").await.unwrap().as_deref(),
            Some("hash 1")
        );
        // One from a local game has no password, and nobody can give it one by signing up.
        s.find_or_create("Al", "al", 3).await.unwrap();
        assert!(!s.create_account("Al", "al", "hash 3", 4).await.unwrap());
        assert_eq!(s.password_hash("al").await.unwrap(), None);
    }

    #[tokio::test]
    async fn new_character_starts_at_spawn_then_loads_saved_position() {
        let s = store().await;
        let first = login(&s, "Mara Voss", 100, 32).await;
        assert!(first.is_new);
        assert_eq!(first.snapshot, at(32));
        s.save(first.id, &at(45), &[], 200).await.unwrap();
        let again = login(&s, "mara_voss", 300, 99).await;
        assert!(!again.is_new);
        assert_eq!(again.id, first.id);
        assert_eq!(again.name, "Mara Voss");
        assert_eq!(
            again.snapshot,
            at(45),
            "spawn argument ignored for existing characters"
        );
        let (created, updated): (i64, i64) =
            sqlx::query_as("SELECT created_at, updated_at FROM characters WHERE id = ?")
                .bind(first.id)
                .fetch_one(s.pool())
                .await
                .unwrap();
        assert_eq!((created, updated), (100, 200));
    }

    #[tokio::test]
    async fn log_lines_are_written_with_the_save_or_not_at_all() {
        let s = store().await;
        let c = login(&s, "Mara Voss", 1, 32).await;
        let line = AuditEntry {
            tick: 7,
            character_id: Some(c.id),
            item: 3,
            count: -2,
            reason: "drop",
        };
        s.save(c.id, &at(1), std::slice::from_ref(&line), 2)
            .await
            .unwrap();
        assert!(
            s.save(999, &at(1), std::slice::from_ref(&line), 3)
                .await
                .is_err()
        );
        s.record(&[line], 4).await.unwrap();
        let rows: Vec<(i64, i64, i64, i64, i64, String)> = sqlx::query_as(
            "SELECT at, tick, character_id, item, count, reason FROM item_audit ORDER BY id",
        )
        .fetch_all(s.pool())
        .await
        .unwrap();
        let row = |at| (at, 7, c.id, 3, -2, "drop".to_string());
        assert_eq!(rows, [row(2), row(4)]);
    }

    #[tokio::test]
    async fn two_characters_cannot_share_a_name_key() {
        let s = store().await;
        let acct = s.find_or_create("Bob", "bob", 1).await.unwrap();
        s.load_or_create(&acct, "Bob", "bob", 1, at(1))
            .await
            .unwrap();
        let dup = sqlx::query(
            "INSERT INTO characters (account_id, name, name_key, schema_version, data, created_at, updated_at) \
             VALUES (?, 'BOB', 'bob', 1, '{}', 1, 1)",
        )
        .bind(acct.id)
        .execute(s.pool())
        .await;
        assert!(dup.is_err());
    }

    #[tokio::test]
    async fn saving_a_missing_character_is_an_error() {
        let s = store().await;
        assert!(matches!(
            s.save(12345, &at(1), &[], 1).await,
            Err(StoreError::NoSuchCharacter(12345))
        ));
    }

    #[tokio::test]
    async fn sql_metacharacters_are_plain_text() {
        let s = store().await;
        // Not a legal display name, but the repository must still treat any string as data.
        let evil = "Robert'); DROP TABLE characters;--";
        let acct = s.find_or_create(evil, "evilkey", 1).await.unwrap();
        let c = s
            .load_or_create(&acct, evil, "evilkey", 1, at(1))
            .await
            .unwrap();
        assert_eq!(c.name, evil);
        assert_eq!(
            login(&s, "Bob", 2, 5).await.snapshot,
            at(5),
            "tables still exist"
        );
    }

    async fn plant(s: &SqliteStore, version: i64, data: &str) -> (Account, i64) {
        let acct = s.find_or_create("Bob", "bob", 1).await.unwrap();
        let id = sqlx::query(
            "INSERT INTO characters (account_id, name, name_key, schema_version, data, created_at, updated_at) \
             VALUES (?, 'Bob', 'bob', ?, ?, 1, 1)",
        )
        .bind(acct.id)
        .bind(version)
        .bind(data)
        .execute(s.pool())
        .await
        .unwrap()
        .last_insert_rowid();
        (acct, id)
    }

    #[tokio::test]
    async fn unreadable_rows_are_refused_and_left_byte_for_byte_unchanged() {
        for (version, data) in [(1, "{corrupt"), (99, r#"{"future":true}"#), (0, "{}")] {
            let s = store().await;
            let (acct, id) = plant(&s, version, data).await;
            let err = s
                .load_or_create(&acct, "Bob", "bob", 50, at(1))
                .await
                .unwrap_err();
            assert!(
                matches!(err, StoreError::Unreadable { character_id, .. } if character_id == id),
                "{err:?}"
            );
            let row: (i64, String, i64) = sqlx::query_as(
                "SELECT schema_version, data, updated_at FROM characters WHERE id = ?",
            )
            .bind(id)
            .fetch_one(s.pool())
            .await
            .unwrap();
            assert_eq!(row, (version, data.to_string(), 1));
        }
    }

    #[tokio::test]
    async fn file_database_is_created_and_survives_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("game.db");
        let id = {
            let s = SqliteStore::open(&path).await.unwrap();
            let c = login(&s, "Bob", 1, 32).await;
            s.save(c.id, &at(77), &[], 2).await.unwrap();
            s.pool().close().await;
            c.id
        };
        assert!(path.exists());
        let s = SqliteStore::open(&path).await.unwrap();
        let c = login(&s, "bob", 3, 32).await;
        assert_eq!((c.id, c.snapshot), (id, at(77)));
    }

    #[tokio::test]
    async fn unopenable_path_reports_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("no_such_dir").join("game.db");
        let err = SqliteStore::open(&path).await.err().expect("must fail");
        assert!(matches!(err, StoreError::Open { .. }));
        assert!(err.to_string().contains("no_such_dir"), "{err}");
    }

    #[tokio::test]
    async fn offers_trades_and_their_log_lines_are_written_together_and_read_back() {
        let s = store().await;
        let c = login(&s, "Mara Voss", 1, 32).await;
        let trade = |count, price| TradeRecord {
            tick: 1,
            item: 7,
            count,
            price,
            buyer: c.id,
            seller: c.id,
        };
        let stored = OffersSnapshot {
            offers: Vec::new(),
            bought: vec![StoredBought {
                item: 7,
                count: 2,
                left: 600,
            }],
        };
        let save = SaveRequest {
            character_id: c.id,
            offers: Some(stored.clone()),
            trades: vec![trade(1, 10), trade(2, 20), trade(3, 30)],
            audit: vec![AuditEntry {
                tick: 1,
                character_id: None,
                item: 12,
                count: -1,
                reason: "exchange_tax",
            }],
            ..SaveRequest::default()
        };
        // Somebody who is not there takes the lot down with them.
        let nobody = SaveRequest {
            character_id: 999,
            offers: Some(OffersSnapshot::default()),
            ..SaveRequest::default()
        };
        assert!(s.save_all(&[save.clone(), nobody], 2).await.is_err());
        assert_eq!(s.load_exchange(2).await.unwrap(), StoredExchange::default());
        s.save_all(&[save], 3).await.unwrap();
        let read = s.load_exchange(2).await.unwrap();
        assert_eq!(read.offers, [(c.id, stored)]);
        assert_eq!(read.trades, [(7, 2, 20), (7, 3, 30)]);
        let (lines,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM item_audit")
            .fetch_one(s.pool())
            .await
            .unwrap();
        assert_eq!(lines, 1);
        // The character was not written.
        assert_eq!(login(&s, "Mara Voss", 4, 0).await.snapshot, at(32));
    }

    #[tokio::test]
    async fn unreadable_offers_are_refused_and_left_alone() {
        for (version, data) in [(1, "{corrupt"), (99, "{}"), (0, "{}")] {
            let s = store().await;
            let c = login(&s, "Bob", 1, 32).await;
            sqlx::query("INSERT INTO exchange_offers VALUES (?, ?, ?, 1)")
                .bind(c.id)
                .bind(version)
                .bind(data)
                .execute(s.pool())
                .await
                .unwrap();
            let err = s.load_exchange(1).await.unwrap_err();
            assert!(
                matches!(err, StoreError::UnreadableOffers { character_id, .. } if character_id == c.id),
                "{err:?}"
            );
        }
    }
}
