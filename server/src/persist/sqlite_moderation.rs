//! The SQLite side of [`ModerationRepo`].

use super::moderation::{
    InForce, ModerationRepo, Person, Rank, Report, Sanction, SanctionKind, Standing,
};
use super::{SqliteStore, StoreError};

async fn log_line(
    tx: &mut sqlx::SqliteConnection,
    by: &str,
    act: &str,
    target: &str,
    detail: &str,
    now: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO operator_log (at, by_name, act, target, detail) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(now)
    .bind(by)
    .bind(act)
    .bind(target)
    .bind(detail)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

impl ModerationRepo for SqliteStore {
    async fn person(&self, key: &str) -> Result<Option<Person>, StoreError> {
        let row: Option<(i64, String, i64, i64)> = sqlx::query_as(
            "SELECT id, username, rank, last_login FROM accounts WHERE username_key = ?",
        )
        .bind(key)
        .fetch_optional(self.pool())
        .await?;
        Ok(row.map(|(account_id, name, rank, last_login)| Person {
            account_id,
            name,
            rank: Rank::from_number(rank),
            last_login,
        }))
    }

    async fn standing(&self, key: &str, now: i64) -> Result<Standing, StoreError> {
        let Some(person) = self.person(key).await? else {
            return Ok(Standing::default());
        };
        let newest = |set: &'static str, lift: &'static str| async move {
            let row: Option<(String, Option<i64>, String)> = sqlx::query_as(
                "SELECT kind, until, why FROM sanctions WHERE account_id = ? AND kind IN (?, ?) \
                 ORDER BY id DESC LIMIT 1",
            )
            .bind(person.account_id)
            .bind(set)
            .bind(lift)
            .fetch_optional(self.pool())
            .await?;
            Ok::<_, StoreError>(row.and_then(|(kind, until, why)| {
                (kind == set && until.is_none_or(|u| u > now)).then_some(InForce { until, why })
            }))
        };
        Ok(Standing {
            rank: person.rank,
            ban: newest("ban", "unban").await?,
            mute: newest("mute", "unmute").await?,
        })
    }

    async fn set_rank(
        &self,
        key: &str,
        rank: Rank,
        by: &str,
        now: i64,
    ) -> Result<bool, StoreError> {
        let mut tx = self.pool().begin().await?;
        let done = sqlx::query("UPDATE accounts SET rank = ? WHERE username_key = ?")
            .bind(rank.number())
            .bind(key)
            .execute(&mut *tx)
            .await?;
        if done.rows_affected() == 0 {
            return Ok(false);
        }
        log_line(&mut tx, by, "rank", key, rank.word(), now).await?;
        tx.commit().await?;
        Ok(true)
    }

    async fn sanction(&self, person: &Person, line: &Sanction) -> Result<(), StoreError> {
        let mut tx = self.pool().begin().await?;
        sqlx::query(
            "INSERT INTO sanctions (account_id, kind, by_name, at, until, why) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(person.account_id)
        .bind(line.kind.word())
        .bind(&line.by_name)
        .bind(line.at)
        .bind(line.until)
        .bind(&line.why)
        .execute(&mut *tx)
        .await?;
        let detail = match line.until {
            Some(until) => format!("until {until}: {}", line.why),
            None => line.why.clone(),
        };
        let act = line.kind.word();
        log_line(&mut tx, &line.by_name, act, &person.name, &detail, line.at).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn record_of(&self, account_id: i64) -> Result<Vec<Sanction>, StoreError> {
        let rows: Vec<(String, String, i64, Option<i64>, String)> = sqlx::query_as(
            "SELECT kind, by_name, at, until, why FROM sanctions WHERE account_id = ? ORDER BY id",
        )
        .bind(account_id)
        .fetch_all(self.pool())
        .await?;
        Ok(rows
            .into_iter()
            .filter_map(|(kind, by_name, at, until, why)| {
                Some(Sanction {
                    kind: SanctionKind::from_word(&kind)?,
                    by_name,
                    at,
                    until,
                    why,
                })
            })
            .collect())
    }

    async fn file_report(
        &self,
        reporter: i64,
        reported: i64,
        words: &str,
        said: &[String],
        most: u32,
        now: i64,
    ) -> Result<bool, StoreError> {
        // One statement, so that the count and the insert cannot be taken apart.
        let done = sqlx::query(
            "INSERT INTO reports (at, reporter_id, reported_id, words, said) SELECT ?, ?, ?, ?, ? \
             WHERE (SELECT COUNT(*) FROM reports WHERE reporter_id = ? AND closed_at IS NULL) < ?",
        )
        .bind(now)
        .bind(reporter)
        .bind(reported)
        .bind(words)
        .bind(serde_json::to_string(said).unwrap_or_else(|_| "[]".into()))
        .bind(reporter)
        .bind(i64::from(most))
        .execute(self.pool())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    async fn open_reports(&self, limit: u32) -> Result<(Vec<Report>, u64), StoreError> {
        let (total,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM reports WHERE closed_at IS NULL")
                .fetch_one(self.pool())
                .await?;
        let rows: Vec<(i64, i64, String, String, String, String)> = sqlx::query_as(
            "SELECT r.id, r.at, a.username, b.username, r.words, r.said FROM reports r \
             JOIN accounts a ON a.id = r.reporter_id JOIN accounts b ON b.id = r.reported_id \
             WHERE r.closed_at IS NULL ORDER BY r.id LIMIT ?",
        )
        .bind(i64::from(limit))
        .fetch_all(self.pool())
        .await?;
        let reports = rows
            .into_iter()
            .map(|(id, at, reporter, reported, words, said)| Report {
                id,
                at,
                reporter,
                reported,
                words,
                said: serde_json::from_str(&said).unwrap_or_default(),
            })
            .collect();
        Ok((reports, u64::try_from(total).unwrap_or(0)))
    }

    async fn close_report(&self, id: i64, by: &str, now: i64) -> Result<bool, StoreError> {
        let mut tx = self.pool().begin().await?;
        let done = sqlx::query(
            "UPDATE reports SET closed_by = ?, closed_at = ? WHERE id = ? AND closed_at IS NULL",
        )
        .bind(by)
        .bind(now)
        .bind(id)
        .execute(&mut *tx)
        .await?;
        if done.rows_affected() == 0 {
            return Ok(false);
        }
        log_line(&mut tx, by, "close report", &format!("#{id}"), "", now).await?;
        tx.commit().await?;
        Ok(true)
    }

    async fn log_act(
        &self,
        by: &str,
        act: &str,
        target: &str,
        detail: &str,
        now: i64,
    ) -> Result<(), StoreError> {
        let mut tx = self.pool().begin().await?;
        log_line(&mut tx, by, act, target, detail, now).await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::AccountRepo;
    use std::path::Path;

    async fn with_people(names: &[&str]) -> SqliteStore {
        let s = SqliteStore::open(Path::new(":memory:")).await.unwrap();
        for name in names {
            let key = name.to_lowercase();
            assert!(s.create_account(name, &key, "hash", 1).await.unwrap());
        }
        s
    }

    fn line(kind: SanctionKind, at: i64, until: Option<i64>) -> Sanction {
        Sanction {
            kind,
            by_name: "Op".into(),
            at,
            until,
            why: "spam".into(),
        }
    }

    #[tokio::test]
    async fn a_ban_holds_until_it_runs_out_or_is_lifted_and_nothing_is_deleted() {
        let s = with_people(&["Jon"]).await;
        let jon = s.person("jon").await.unwrap().unwrap();
        assert_eq!(s.standing("jon", 5).await.unwrap(), Standing::default());
        let ban = line(SanctionKind::Ban, 10, Some(100));
        s.sanction(&jon, &ban).await.unwrap();
        let held = s.standing("jon", 99).await.unwrap().ban.unwrap();
        assert_eq!((held.left(99), held.why.as_str()), (Some(1), "spam"));
        assert_eq!(s.standing("jon", 100).await.unwrap().ban, None);
        s.sanction(&jon, &line(SanctionKind::Ban, 101, None))
            .await
            .unwrap();
        assert!(s.standing("jon", i64::MAX - 1).await.unwrap().ban.is_some());
        // A mute beside it is its own matter.
        s.sanction(&jon, &line(SanctionKind::Mute, 102, Some(500)))
            .await
            .unwrap();
        s.sanction(&jon, &line(SanctionKind::Unban, 103, None))
            .await
            .unwrap();
        let now = s.standing("jon", 104).await.unwrap();
        assert!(now.ban.is_none() && now.mute.is_some());
        assert_eq!(s.record_of(jon.account_id).await.unwrap().len(), 4);
        let (logged,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM operator_log WHERE by_name = 'Op'")
                .fetch_one(s.pool())
                .await
                .unwrap();
        assert_eq!(logged, 4);
    }

    #[tokio::test]
    async fn a_rank_is_given_only_to_an_account_that_is_there() {
        let s = with_people(&["Mara"]).await;
        assert!(!s.set_rank("jon", Rank::Operator, "cli", 1).await.unwrap());
        assert!(s.set_rank("mara", Rank::Moderator, "cli", 1).await.unwrap());
        assert_eq!(s.standing("mara", 2).await.unwrap().rank, Rank::Moderator);
        assert!(s.set_rank("mara", Rank::Player, "cli", 3).await.unwrap());
        assert_eq!(s.standing("mara", 4).await.unwrap().rank, Rank::Player);
        assert_eq!(Rank::from_number(9), Rank::Player);
    }

    #[tokio::test]
    async fn reports_wait_until_closed_and_one_person_cannot_pile_them_up() {
        let s = with_people(&["Mara", "Jon"]).await;
        let (a, b) = (
            s.person("mara").await.unwrap().unwrap(),
            s.person("jon").await.unwrap().unwrap(),
        );
        let said = ["[say] rude".to_string()];
        for n in 0..2 {
            assert!(
                s.file_report(a.account_id, b.account_id, "rude", &said, 2, n)
                    .await
                    .unwrap()
            );
        }
        assert!(
            !s.file_report(a.account_id, b.account_id, "again", &said, 2, 9)
                .await
                .unwrap()
        );
        let (open, total) = s.open_reports(1).await.unwrap();
        assert_eq!((total, open.len()), (2, 1));
        assert_eq!(open[0].reporter, "Mara");
        assert_eq!(open[0].reported, "Jon");
        assert_eq!(open[0].said, said);
        assert!(s.close_report(open[0].id, "Op", 10).await.unwrap());
        assert!(!s.close_report(open[0].id, "Op", 11).await.unwrap());
        assert_eq!(s.open_reports(9).await.unwrap().1, 1);
    }

    /// A database made before this feature opens, and everyone in it is a player.
    #[tokio::test]
    async fn an_older_database_still_opens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.db");
        {
            let options = sqlx::sqlite::SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true);
            let pool = sqlx::sqlite::SqlitePool::connect_with(options)
                .await
                .unwrap();
            let mut older = sqlx::migrate!("./migrations");
            older.migrations = older.migrations[..4].to_vec().into();
            older.run(&pool).await.unwrap();
            sqlx::query(
                "INSERT INTO accounts (username, username_key, created_at, last_login) VALUES ('Bo', 'bo', 1, 1)",
            )
            .execute(&pool)
            .await
            .unwrap();
            pool.close().await;
        }
        let s = SqliteStore::open(&path).await.unwrap();
        assert_eq!(s.person("bo").await.unwrap().unwrap().rank, Rank::Player);
    }
}
