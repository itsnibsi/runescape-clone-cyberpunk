//! Persistence spike: SQLite pool + embedded migrations.
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

pub async fn open(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrates_in_memory_sqlite() {
        let pool = open("sqlite::memory:").await.unwrap();
        let row: (String,) =
            sqlx::query_as("SELECT value FROM schema_info WHERE key = 'created_by'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(row.0, "migration 0001");
    }
}
