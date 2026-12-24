//! `server --operator <name>` and its fellows: the only way a rank is given. It works on the database, so also beside a
//! running server, which reads ranks from there.

use crate::persist::SqliteStore;
use crate::persist::moderation::{ModerationRepo, Rank};
use shared::names::canonical_key;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Give the account called `name` (already validated) `rank`. Returns what to print.
pub async fn grant(db: &Path, name: &str, rank: Rank) -> Result<String, String> {
    if !db.is_file() {
        return Err(format!("no database at {}", db.display()));
    }
    let store = SqliteStore::open(db).await.map_err(|e| e.to_string())?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| shared::numeric::sat_i64(d.as_secs()));
    let given = store
        .set_rank(&canonical_key(name), rank, "command line", now)
        .await
        .map_err(|e| e.to_string())?;
    store.pool().close().await;
    if !given {
        // Made first, then ranked: or whoever signs up with the name later would get the rank.
        return Err(format!(
            "there is no account called {name}: make it by joining the server once, then run this again"
        ));
    }
    Ok(format!(
        "{name} is now {}",
        match rank {
            Rank::Player => "a player",
            Rank::Moderator => "a moderator",
            Rank::Operator => "an operator",
        }
    ))
}
