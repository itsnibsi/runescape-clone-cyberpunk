//! Ranks, sanctions, reports and the log of what was done with them: what a server others can join keeps about who may
//! act on whom. Times are unix seconds; the world never sees them.

use super::StoreError;
use std::future::Future;

/// How much an account may do to others. Only the server's command line gives one.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Rank {
    #[default]
    Player,
    /// May mute and kick.
    Moderator,
    /// May also ban, announce and save.
    Operator,
}

impl Rank {
    pub fn number(self) -> i64 {
        match self {
            Rank::Player => 0,
            Rank::Moderator => 1,
            Rank::Operator => 2,
        }
    }

    /// Anything unknown is a player: a damaged row never gives a power.
    pub fn from_number(n: i64) -> Rank {
        match n {
            1 => Rank::Moderator,
            2 => Rank::Operator,
            _ => Rank::Player,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Rank::Player => "player",
            Rank::Moderator => "moderator",
            Rank::Operator => "operator",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SanctionKind {
    Kick,
    Mute,
    Unmute,
    Ban,
    Unban,
}

impl SanctionKind {
    pub fn word(self) -> &'static str {
        match self {
            SanctionKind::Kick => "kick",
            SanctionKind::Mute => "mute",
            SanctionKind::Unmute => "unmute",
            SanctionKind::Ban => "ban",
            SanctionKind::Unban => "unban",
        }
    }

    pub fn from_word(word: &str) -> Option<SanctionKind> {
        [Self::Kick, Self::Mute, Self::Unmute, Self::Ban, Self::Unban]
            .into_iter()
            .find(|k| k.word() == word)
    }
}

/// One line of the record of an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sanction {
    pub kind: SanctionKind,
    pub by_name: String,
    pub at: i64,
    /// `None` with a mute or a ban: for ever.
    pub until: Option<i64>,
    pub why: String,
}

/// A mute or a ban that holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InForce {
    pub until: Option<i64>,
    pub why: String,
}

impl InForce {
    /// Seconds it still has to run at `now`; `None` for ever.
    pub fn left(&self, now: i64) -> Option<u64> {
        self.until
            .map(|until| u64::try_from(until.saturating_sub(now)).unwrap_or(0))
    }
}

/// What an account may do and what holds against it now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub rank: Rank,
    pub ban: Option<InForce>,
    pub mute: Option<InForce>,
}

/// An account as a moderator sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub account_id: i64,
    pub name: String,
    pub rank: Rank,
    pub last_login: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub id: i64,
    pub at: i64,
    pub reporter: String,
    pub reported: String,
    pub words: String,
    pub said: Vec<String>,
}

pub trait ModerationRepo {
    /// The account for a canonical name key.
    fn person(&self, key: &str) -> impl Future<Output = Result<Option<Person>, StoreError>> + Send;

    fn standing(
        &self,
        key: &str,
        now: i64,
    ) -> impl Future<Output = Result<Standing, StoreError>> + Send;

    /// Give or take a rank, and log it. `false` without such an account.
    fn set_rank(
        &self,
        key: &str,
        rank: Rank,
        by: &str,
        now: i64,
    ) -> impl Future<Output = Result<bool, StoreError>> + Send;

    /// Add a line to an account's record and the log, together.
    fn sanction(
        &self,
        person: &Person,
        line: &Sanction,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;

    /// An account's record, oldest first.
    fn record_of(
        &self,
        account_id: i64,
    ) -> impl Future<Output = Result<Vec<Sanction>, StoreError>> + Send;

    /// Keep a report, unless the reporter has `most` open already.
    fn file_report(
        &self,
        reporter: i64,
        reported: i64,
        words: &str,
        said: &[String],
        most: u32,
        now: i64,
    ) -> impl Future<Output = Result<bool, StoreError>> + Send;

    /// The oldest `limit` open reports, and how many are open in all.
    fn open_reports(
        &self,
        limit: u32,
    ) -> impl Future<Output = Result<(Vec<Report>, u64), StoreError>> + Send;

    /// `false` if there is no open report of that number.
    fn close_report(
        &self,
        id: i64,
        by: &str,
        now: i64,
    ) -> impl Future<Output = Result<bool, StoreError>> + Send;

    /// A line of the log for an act that changes nothing else.
    fn log_act(
        &self,
        by: &str,
        act: &str,
        target: &str,
        detail: &str,
        now: i64,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;
}

/// A stand-in store for a test keeps no record of its own: it passes all of this to the real one inside it.
#[cfg(test)]
macro_rules! forward_moderation {
    ($double:ty) => {
        impl $crate::persist::moderation::ModerationRepo for $double {
            async fn person(
                &self,
                key: &str,
            ) -> Result<Option<$crate::persist::moderation::Person>, $crate::persist::StoreError>
            {
                self.inner.person(key).await
            }
            async fn standing(
                &self,
                key: &str,
                now: i64,
            ) -> Result<$crate::persist::moderation::Standing, $crate::persist::StoreError> {
                self.inner.standing(key, now).await
            }
            async fn set_rank(
                &self,
                key: &str,
                rank: $crate::persist::moderation::Rank,
                by: &str,
                now: i64,
            ) -> Result<bool, $crate::persist::StoreError> {
                self.inner.set_rank(key, rank, by, now).await
            }
            async fn sanction(
                &self,
                person: &$crate::persist::moderation::Person,
                line: &$crate::persist::moderation::Sanction,
            ) -> Result<(), $crate::persist::StoreError> {
                self.inner.sanction(person, line).await
            }
            async fn record_of(
                &self,
                account_id: i64,
            ) -> Result<Vec<$crate::persist::moderation::Sanction>, $crate::persist::StoreError>
            {
                self.inner.record_of(account_id).await
            }
            async fn file_report(
                &self,
                reporter: i64,
                reported: i64,
                words: &str,
                said: &[String],
                most: u32,
                now: i64,
            ) -> Result<bool, $crate::persist::StoreError> {
                self.inner
                    .file_report(reporter, reported, words, said, most, now)
                    .await
            }
            async fn open_reports(
                &self,
                limit: u32,
            ) -> Result<
                (Vec<$crate::persist::moderation::Report>, u64),
                $crate::persist::StoreError,
            > {
                self.inner.open_reports(limit).await
            }
            async fn close_report(
                &self,
                id: i64,
                by: &str,
                now: i64,
            ) -> Result<bool, $crate::persist::StoreError> {
                self.inner.close_report(id, by, now).await
            }
            async fn log_act(
                &self,
                by: &str,
                act: &str,
                target: &str,
                detail: &str,
                now: i64,
            ) -> Result<(), $crate::persist::StoreError> {
                self.inner.log_act(by, act, target, detail, now).await
            }
        }
    };
}
#[cfg(test)]
pub(crate) use forward_moderation;
