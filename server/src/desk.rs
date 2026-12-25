//! The desk: the database side of operators' commands and reports (`world/orders.rs` is the other). It reads who may do
//! what from the database again, writes the sanction and its line of the log, and only then tells the tick thread.
//! One act at a time, in the order they were asked.

use crate::persist::actor::unix_now;
use crate::persist::moderation::{Person, Rank, Report, Sanction, SanctionKind};
use crate::persist::{PersistError, PersistHandle};
use crate::tick::NetEvent;
use crate::world::orders::{Act, Deed, Order, span_words};
use shared::names::canonical_key;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// Acts waiting; more than this and the asker is told the server is busy.
const QUEUE: usize = 256;
/// Most open reports one person can have.
pub const OPEN_REPORTS_MOST: u32 = 5;
/// Reports shown by one `/reports`.
const REPORTS_SHOWN: usize = 5;
/// Lines of an account's record shown by one `/look`: the newest.
const RECORD_SHOWN: usize = 20;

/// Start the desk. It ends when the tick thread lets go of the sender, after finishing what it holds.
pub fn start(
    persist: PersistHandle,
    events: mpsc::Sender<NetEvent>,
) -> (mpsc::Sender<Act>, JoinHandle<()>) {
    let (tx, mut rx) = mpsc::channel(QUEUE);
    let task = tokio::spawn(async move {
        while let Some(act) = rx.recv().await {
            for order in carry_out(&persist, act).await {
                // Fails only once the server is stopping; what matters is written down.
                let _ = events.send(NetEvent::Order(order)).await;
            }
        }
    });
    (tx, task)
}

/// Do one act: check, write, and say what the world is to do about it.
pub async fn carry_out(persist: &PersistHandle, act: Act) -> Vec<Order> {
    let to = canonical_key(&act.by);
    match decide(persist, act).await {
        Ok((mut orders, lines)) => {
            if !lines.is_empty() {
                orders.push(Order::Tell { to, lines });
            }
            orders
        }
        Err(Failed::Refused(why)) => vec![Order::Tell {
            to,
            lines: vec![why],
        }],
        Err(Failed::Broken(e)) => {
            tracing::error!(error = %e, "an operator's act was not done");
            let lines = vec!["Not done: the server's records are not answering.".into()];
            vec![Order::Tell { to, lines }]
        }
    }
}

enum Failed {
    Refused(String),
    Broken(PersistError),
}

impl From<PersistError> for Failed {
    fn from(e: PersistError) -> Self {
        Failed::Broken(e)
    }
}

fn refused<T>(why: impl Into<String>) -> Result<T, Failed> {
    Err(Failed::Refused(why.into()))
}

/// What the world is to do, and what the asker is told.
type Decided = (Vec<Order>, Vec<String>);

/// The asker's account, if its rank is still enough.
async fn asker(persist: &PersistHandle, name: &str, needed: Rank) -> Result<Person, Failed> {
    match persist.person(name).await? {
        Some(person) if person.rank >= needed => Ok(person),
        _ => refused("You may not do that."),
    }
}

async fn account(persist: &PersistHandle, name: &str) -> Result<Person, Failed> {
    match persist.person(name).await? {
        Some(person) => Ok(person),
        None => refused(format!("There is no account called {name}.")),
    }
}

/// The account `by` means to act on. Nobody acts on themself, or on their own rank or above.
async fn target(persist: &PersistHandle, by: &Person, name: &str) -> Result<Person, Failed> {
    let them = account(persist, name).await?;
    if them.account_id == by.account_id {
        return refused("Not on yourself.");
    }
    if them.rank >= by.rank {
        let (name, rank) = (them.name, them.rank.word());
        let a = if them.rank == Rank::Operator {
            "an"
        } else {
            "a"
        };
        return refused(format!("{name} is {a} {rank}: that is not yours to do."));
    }
    Ok(them)
}

/// Write a sanction and its line of the log.
async fn write(
    persist: &PersistHandle,
    them: &Person,
    by: &Person,
    kind: SanctionKind,
    seconds: Option<u64>,
    why: &str,
) -> Result<(), Failed> {
    let now = unix_now();
    let line = Sanction {
        kind,
        by_name: by.name.clone(),
        at: now,
        until: seconds.map(|s| now.saturating_add(shared::numeric::sat_i64(s))),
        why: why.to_string(),
    };
    Ok(persist.sanction(them.clone(), line).await?)
}

fn lasting(seconds: Option<u64>) -> String {
    seconds.map_or("for good".into(), |s| format!("for {}", span_words(s)))
}

async fn decide(persist: &PersistHandle, act: Act) -> Result<Decided, Failed> {
    let needed = match act.deed {
        Deed::Report { .. } => Rank::Player,
        Deed::Ban { .. } | Deed::Unban { .. } | Deed::Announce { .. } | Deed::Save => {
            Rank::Operator
        }
        _ => Rank::Moderator,
    };
    // A moderator's count of waiting reports is not something anybody asked for: no refusal if they are one no longer.
    let by = match (&act.deed, asker(persist, &act.by, needed).await) {
        (Deed::Waiting, Err(Failed::Refused(_))) => return Ok((Vec::new(), Vec::new())),
        (_, found) => found?,
    };
    let one = |line: String| vec![line];
    Ok(match act.deed {
        Deed::Eject { whom, why } => {
            let them = target(persist, &by, &whom).await?;
            write(persist, &them, &by, SanctionKind::Kick, None, &why).await?;
            let whom = canonical_key(&them.name);
            let said = format!("{} is put off the server.", them.name);
            (vec![Order::Eject { whom, why }], one(said))
        }
        Deed::Mute { whom, seconds, why } => {
            let them = target(persist, &by, &whom).await?;
            write(persist, &them, &by, SanctionKind::Mute, seconds, &why).await?;
            let whom = canonical_key(&them.name);
            let said = format!("{} is muted {}.", them.name, lasting(seconds));
            (vec![Order::Mute { whom, seconds, why }], one(said))
        }
        Deed::Unmute { whom } => {
            let them = target(persist, &by, &whom).await?;
            if persist.standing(&them.name).await?.mute.is_none() {
                return refused(format!("{} is not muted.", them.name));
            }
            write(persist, &them, &by, SanctionKind::Unmute, None, "").await?;
            let whom = canonical_key(&them.name);
            let said = format!("{} may speak again.", them.name);
            (vec![Order::Unmute { whom }], one(said))
        }
        Deed::Ban { whom, seconds, why } => {
            let them = target(persist, &by, &whom).await?;
            write(persist, &them, &by, SanctionKind::Ban, seconds, &why).await?;
            let whom = canonical_key(&them.name);
            let said = format!("{} is banned {}.", them.name, lasting(seconds));
            (vec![Order::Ban { whom, seconds, why }], one(said))
        }
        Deed::Unban { whom } => {
            let them = target(persist, &by, &whom).await?;
            if persist.standing(&them.name).await?.ban.is_none() {
                return refused(format!("{} is not banned.", them.name));
            }
            write(persist, &them, &by, SanctionKind::Unban, None, "").await?;
            let whom = canonical_key(&them.name);
            let said = format!("The ban on {} is lifted.", them.name);
            (vec![Order::Unban { whom }], one(said))
        }
        Deed::Announce { text } => {
            let log = persist.log_act(by.name, "announce", String::new(), text.clone());
            log.await?;
            (vec![Order::Announce { text }], Vec::new())
        }
        Deed::Save => {
            let log = persist.log_act(by.name, "save", String::new(), String::new());
            log.await?;
            (vec![Order::SaveAll], one("Saving everyone.".into()))
        }
        Deed::Look { whom } => {
            let them = account(persist, &whom).await?;
            let log = persist.log_act(by.name, "look", them.name.clone(), String::new());
            log.await?;
            (Vec::new(), look(persist, &them).await?)
        }
        Deed::Reports => {
            let log = persist.log_act(by.name.clone(), "reports", String::new(), String::new());
            log.await?;
            (Vec::new(), reports(persist, &by).await?)
        }
        Deed::Close { number } => {
            let (open, _) = persist.open_reports(u32::MAX).await?;
            let about_them = |r: &Report| canonical_key(&r.reported) == canonical_key(&by.name);
            if open.iter().any(|r| r.id == number && about_them(r)) {
                return refused("That one is about you: somebody else has to close it.");
            }
            if !persist.close_report(number, by.name).await? {
                return refused(format!("There is no open report #{number}."));
            }
            (Vec::new(), one(format!("Report #{number} is closed.")))
        }
        Deed::Report { whom, words, said } => {
            let them = account(persist, &whom).await?;
            if them.account_id == by.account_id {
                return refused("That is you.");
            }
            let ids = (by.account_id, them.account_id);
            let kept = persist.file_report(ids, words, said, OPEN_REPORTS_MOST);
            if !kept.await? {
                return refused(format!(
                    "You have {OPEN_REPORTS_MOST} reports waiting already."
                ));
            }
            (Vec::new(), one("Thank you. Your report is kept.".into()))
        }
        Deed::Waiting => {
            let (_, waiting) = persist.open_reports(0).await?;
            let lines = match waiting {
                0 => Vec::new(),
                1 => one("1 report is waiting. /reports shows it.".into()),
                n => one(format!(
                    "{n} reports are waiting. /reports shows the oldest."
                )),
            };
            (Vec::new(), lines)
        }
    })
}

fn ago(at: i64) -> String {
    let seconds = u64::try_from(unix_now().saturating_sub(at)).unwrap_or(0);
    format!("{} ago", span_words(seconds))
}

async fn look(persist: &PersistHandle, them: &Person) -> Result<Vec<String>, Failed> {
    let standing = persist.standing(&them.name).await?;
    let record = persist.record_of(them.account_id).await?;
    let mut lines = vec![format!(
        "{}: {}. Last signed in {}.",
        them.name,
        them.rank.word(),
        ago(them.last_login)
    )];
    let now = unix_now();
    let holds = [("Muted", standing.mute), ("Banned", standing.ban)];
    for (word, held) in holds {
        if let Some(held) = held {
            lines.push(format!(
                "{word} now, {}.",
                match held.left(now) {
                    None => "for good".into(),
                    Some(s) => format!("for {} more", span_words(s)),
                }
            ));
        }
    }
    if record.is_empty() {
        lines.push("Nothing on record.".into());
    }
    let older = record.len().saturating_sub(RECORD_SHOWN);
    if older > 0 {
        lines.push(format!("{older} older lines are not shown."));
    }
    for line in &record[older..] {
        let mut text = format!("{}, {} by {}", line.kind.word(), ago(line.at), line.by_name);
        if matches!(line.kind, SanctionKind::Mute | SanctionKind::Ban) {
            let seconds = line
                .until
                .map(|until| u64::try_from(until.saturating_sub(line.at)).unwrap_or(0));
            text += &format!(", {}", lasting(seconds));
        }
        if !line.why.is_empty() {
            text += &format!(": {}", line.why);
        }
        lines.push(text);
    }
    Ok(lines)
}

/// The oldest open reports, without those about the asker: who made them is not theirs to know.
async fn reports(persist: &PersistHandle, by: &Person) -> Result<Vec<String>, Failed> {
    let (open, total) = persist.open_reports(u32::MAX).await?;
    let mine = canonical_key(&by.name);
    let shown = (open.iter())
        .filter(|r| canonical_key(&r.reported) != mine)
        .take(REPORTS_SHOWN);
    let mut lines = Vec::new();
    for report in shown {
        lines.push(format!(
            "#{}, {}: {} about {}: {}",
            report.id,
            ago(report.at),
            report.reporter,
            report.reported,
            report.words
        ));
        lines.extend(report.said.iter().map(|said| format!("    {said}")));
    }
    lines.push(match total {
        0 => "No reports are waiting.".into(),
        n => format!("{n} open in all. /close [number] when one is dealt with."),
    });
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persist::moderation::ModerationRepo;
    use crate::persist::{AccountRepo, Persistence, SqliteStore};
    use crate::world::player::ConnId;
    use std::path::Path;

    /// Opal the operator, May and Mo the moderators, Ann and Bo players.
    async fn desk() -> (SqliteStore, PersistHandle, Persistence) {
        let store = SqliteStore::open(Path::new(":memory:")).await.unwrap();
        for (name, rank) in [
            ("Opal", Rank::Operator),
            ("May", Rank::Moderator),
            ("Mo", Rank::Moderator),
            ("Ann", Rank::Player),
            ("Bo", Rank::Player),
        ] {
            let key = canonical_key(name);
            assert!(store.create_account(name, &key, "hash", 1).await.unwrap());
            assert!(store.set_rank(&key, rank, "cli", 1).await.unwrap());
        }
        let (handle, persistence) = Persistence::start(store.clone());
        (store, handle, persistence)
    }

    async fn ask(persist: &PersistHandle, by: &str, deed: Deed) -> Vec<Order> {
        let act = Act {
            conn: ConnId(1),
            by: by.into(),
            deed,
        };
        carry_out(persist, act).await
    }

    fn told(orders: &[Order]) -> String {
        let lines = |o: &Order| match o {
            Order::Tell { lines, .. } => lines.join("\n"),
            _ => String::new(),
        };
        orders.iter().map(lines).collect()
    }

    fn ban(whom: &str) -> Deed {
        Deed::Ban {
            whom: whom.into(),
            seconds: Some(600),
            why: "spam".into(),
        }
    }

    fn mute(whom: &str) -> Deed {
        Deed::Mute {
            whom: whom.into(),
            seconds: None,
            why: "spam".into(),
        }
    }

    async fn logged(store: &SqliteStore, by: &str) -> Vec<String> {
        let rows: Vec<(String,)> =
            sqlx::query_as("SELECT act FROM operator_log WHERE by_name = ? ORDER BY id")
                .bind(by)
                .fetch_all(store.pool())
                .await
                .unwrap();
        rows.into_iter().map(|(act,)| act).collect()
    }

    #[tokio::test]
    async fn rank_is_read_from_the_database_and_nobody_acts_upward() {
        let (store, persist, _keep) = desk().await;
        for (by, deed, said) in [
            ("May", ban("Ann"), "You may not do that."),
            ("Ann", mute("Bo"), "You may not do that."),
            (
                "May",
                mute("Opal"),
                "Opal is an operator: that is not yours to do.",
            ),
            (
                "May",
                mute("Mo"),
                "Mo is a moderator: that is not yours to do.",
            ),
            ("Opal", ban("Opal"), "Not on yourself."),
            ("Opal", ban("Nobody"), "There is no account called Nobody."),
        ] {
            let orders = ask(&persist, by, deed).await;
            assert_eq!(told(&orders), said);
            assert_eq!(orders.len(), 1, "{said}");
        }
        assert!(
            store
                .standing("ann", unix_now())
                .await
                .unwrap()
                .ban
                .is_none()
        );
        assert!(
            store
                .standing("opal", unix_now())
                .await
                .unwrap()
                .mute
                .is_none()
        );
        // Demoted since they signed in: the world's idea of it does not count.
        store.set_rank("may", Rank::Player, "cli", 2).await.unwrap();
        let orders = ask(&persist, "May", mute("Ann")).await;
        assert_eq!(told(&orders), "You may not do that.");
    }

    #[tokio::test]
    async fn a_sanction_is_written_and_logged_before_the_world_hears_of_it() {
        let (store, persist, _keep) = desk().await;
        let orders = ask(&persist, "Opal", ban("ann")).await;
        assert!(matches!(&orders[0], Order::Ban { whom, .. } if whom == "ann"));
        assert_eq!(told(&orders), "Ann is banned for 10 minutes.");
        assert!(
            store
                .standing("ann", unix_now())
                .await
                .unwrap()
                .ban
                .is_some()
        );
        let orders = ask(&persist, "Opal", Deed::Unban { whom: "Ann".into() }).await;
        assert_eq!(orders[0], Order::Unban { whom: "ann".into() });
        assert!(
            store
                .standing("ann", unix_now())
                .await
                .unwrap()
                .ban
                .is_none()
        );
        let orders = ask(&persist, "May", Deed::Unmute { whom: "Ann".into() }).await;
        assert_eq!(told(&orders), "Ann is not muted.");
        ask(&persist, "May", mute("Ann")).await;
        let eject = Deed::Eject {
            whom: "Ann".into(),
            why: "x".into(),
        };
        ask(&persist, "May", eject).await;
        let looked = told(&ask(&persist, "May", Deed::Look { whom: "Ann".into() }).await);
        assert!(looked.contains("Ann: player.") && looked.contains("Muted now, for good."));
        assert!(
            looked.contains("ban, 1 minute ago by Opal, for 10 minutes: spam"),
            "{looked}"
        );
        ask(&persist, "Opal", Deed::Announce { text: "hi".into() }).await;
        ask(&persist, "Opal", Deed::Save).await;
        ask(&persist, "Opal", Deed::Reports).await;
        assert_eq!(
            logged(&store, "Opal").await,
            ["ban", "unban", "announce", "save", "reports"]
        );
        assert_eq!(logged(&store, "May").await, ["mute", "kick", "look"]);
    }

    #[tokio::test]
    async fn reports_are_kept_up_to_five_counted_and_closed_by_somebody_else() {
        let (_store, persist, _keep) = desk().await;
        assert_eq!(ask(&persist, "May", Deed::Waiting).await, []);
        let report = |whom: &str| Deed::Report {
            whom: whom.into(),
            words: "rude".into(),
            said: vec!["[say] oi".into()],
        };
        for _ in 0..OPEN_REPORTS_MOST {
            let said = told(&ask(&persist, "Ann", report("May")).await);
            assert_eq!(said, "Thank you. Your report is kept.");
        }
        let said = told(&ask(&persist, "Ann", report("Bo")).await);
        assert_eq!(said, "You have 5 reports waiting already.");
        let waiting = told(&ask(&persist, "Mo", Deed::Waiting).await);
        assert!(waiting.starts_with("5 reports are waiting."), "{waiting}");
        let listed = told(&ask(&persist, "Mo", Deed::Reports).await);
        assert!(listed.contains("Ann about May: rude") && listed.contains("[say] oi"));
        let hers = told(&ask(&persist, "May", Deed::Reports).await);
        assert!(!hers.contains("Ann"), "not who reported her: {hers}");
        let close = Deed::Close { number: 1 };
        let said = told(&ask(&persist, "May", close.clone()).await);
        assert!(said.starts_with("That one is about you"), "{said}");
        assert_eq!(
            told(&ask(&persist, "Mo", close.clone()).await),
            "Report #1 is closed."
        );
        assert_eq!(
            told(&ask(&persist, "Mo", close).await),
            "There is no open report #1."
        );
    }
}
