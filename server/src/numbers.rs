//! How the server is doing, in numbers anyone running it can read (`--metrics`). Each is a relaxed atomic: writing one
//! costs the tick next to nothing, and nothing here is ever read by the world. Counts only, nobody's name or address.

use std::fmt::Write;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

/// Ticks in the minute the average and the worst are taken over.
const MINUTE: u64 = 60_000 / shared::constants::TICK_MS;

/// The numbers of this process.
pub static NUMBERS: Numbers = Numbers::new();

#[derive(Default)]
pub struct Numbers {
    started: AtomicI64,
    people: AtomicU64,
    queue: AtomicU64,
    ticks: AtomicU64,
    over_budget: AtomicU64,
    /// The minute being counted; only the tick thread writes these.
    counted: AtomicU64,
    sum_us: AtomicU64,
    worst_us: AtomicU64,
    /// The last whole minute.
    has_minute: AtomicBool,
    minute_average_us: AtomicU64,
    minute_worst_us: AtomicU64,
    unwritten: AtomicU64,
    sent: AtomicU64,
    received: AtomicU64,
    /// Unix seconds; 0 before the first.
    last_backup: AtomicI64,
    failed_backups: AtomicU64,
}

fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// Microseconds written as seconds.
fn seconds(us: u64) -> String {
    format!("{}.{:06}", us / 1_000_000, us % 1_000_000)
}

impl Numbers {
    pub const fn new() -> Self {
        Self {
            started: AtomicI64::new(0),
            people: AtomicU64::new(0),
            queue: AtomicU64::new(0),
            ticks: AtomicU64::new(0),
            over_budget: AtomicU64::new(0),
            counted: AtomicU64::new(0),
            sum_us: AtomicU64::new(0),
            worst_us: AtomicU64::new(0),
            has_minute: AtomicBool::new(false),
            minute_average_us: AtomicU64::new(0),
            minute_worst_us: AtomicU64::new(0),
            unwritten: AtomicU64::new(0),
            sent: AtomicU64::new(0),
            received: AtomicU64::new(0),
            last_backup: AtomicI64::new(0),
            failed_backups: AtomicU64::new(0),
        }
    }

    pub fn started(&self, now: i64) {
        self.started.store(now, Relaxed);
    }

    /// One tick ran: how long it took, what it should have taken at most, and who is in.
    pub fn tick(&self, took: Duration, budget: Duration, people: usize) {
        self.ticks.fetch_add(1, Relaxed);
        self.people.store(count(people), Relaxed);
        if took > budget {
            self.over_budget.fetch_add(1, Relaxed);
        }
        let us = u64::try_from(took.as_micros()).unwrap_or(u64::MAX);
        let sum = self.sum_us.load(Relaxed).saturating_add(us);
        let worst = self.worst_us.load(Relaxed).max(us);
        let counted = self.counted.load(Relaxed) + 1;
        if counted < MINUTE {
            self.sum_us.store(sum, Relaxed);
            self.worst_us.store(worst, Relaxed);
            self.counted.store(counted, Relaxed);
            return;
        }
        self.minute_average_us.store(sum / counted, Relaxed);
        self.minute_worst_us.store(worst, Relaxed);
        self.has_minute.store(true, Relaxed);
        self.sum_us.store(0, Relaxed);
        self.worst_us.store(0, Relaxed);
        self.counted.store(0, Relaxed);
    }

    /// How many wait to be let in. For the login queue of a full server.
    pub fn set_queue(&self, waiting: usize) {
        self.queue.store(count(waiting), Relaxed);
    }

    /// How many characters have a save not yet written.
    pub fn set_unwritten(&self, saves: usize) {
        self.unwritten.store(count(saves), Relaxed);
    }

    pub fn sent(&self, bytes: usize) {
        self.sent.fetch_add(count(bytes), Relaxed);
    }

    pub fn received(&self, bytes: usize) {
        self.received.fetch_add(count(bytes), Relaxed);
    }

    pub fn backup_done(&self, at: i64) {
        self.last_backup.store(at, Relaxed);
    }

    pub fn backup_failed(&self) {
        self.failed_backups.fetch_add(1, Relaxed);
    }

    /// The page, in Prometheus's text format.
    pub fn page(&self, now: i64) -> String {
        let mut page = String::new();
        let mut put = |name: &str, kind: &str, help: &str, value: String| {
            let name = format!("last_neon_{name}");
            // Writing to a string cannot fail.
            let _ = writeln!(
                page,
                "# HELP {name} {help}\n# TYPE {name} {kind}\n{name} {value}"
            );
        };
        let get = |a: &AtomicU64| a.load(Relaxed).to_string();
        put(
            "start_time_seconds",
            "gauge",
            "When the server started, in unix seconds.",
            self.started.load(Relaxed).to_string(),
        );
        put(
            "people_online",
            "gauge",
            "Characters in the world.",
            get(&self.people),
        );
        put(
            "login_queue",
            "gauge",
            "People waiting to be let in.",
            get(&self.queue),
        );
        put("ticks_total", "counter", "Ticks run.", get(&self.ticks));
        put(
            "ticks_over_budget_total",
            "counter",
            "Ticks that took longer than their budget.",
            get(&self.over_budget),
        );
        if self.has_minute.load(Relaxed) {
            put(
                "tick_average_seconds",
                "gauge",
                "Average tick duration over the last whole minute of ticks.",
                seconds(self.minute_average_us.load(Relaxed)),
            );
            put(
                "tick_worst_seconds",
                "gauge",
                "Longest tick in the last whole minute of ticks.",
                seconds(self.minute_worst_us.load(Relaxed)),
            );
        }
        put(
            "unwritten_saves",
            "gauge",
            "Characters with a save waiting to be written.",
            get(&self.unwritten),
        );
        put(
            "sent_bytes_total",
            "counter",
            "Bytes of game messages sent, before encryption.",
            get(&self.sent),
        );
        put(
            "received_bytes_total",
            "counter",
            "Bytes of game messages received, after decryption.",
            get(&self.received),
        );
        let last = self.last_backup.load(Relaxed);
        if last != 0 {
            put(
                "seconds_since_backup",
                "gauge",
                "Age of the last good backup.",
                now.saturating_sub(last).max(0).to_string(),
            );
        }
        put(
            "backup_failures_total",
            "counter",
            "Backups that failed.",
            get(&self.failed_backups),
        );
        page
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    fn value<'a>(page: &'a str, name: &str) -> Option<&'a str> {
        page.lines().find_map(|l| {
            l.strip_prefix("last_neon_")?
                .strip_prefix(name)?
                .strip_prefix(' ')
        })
    }

    #[test]
    fn a_new_server_has_no_minute_and_no_backup_to_report() {
        let page = Numbers::new().page(100);
        assert_eq!(value(&page, "people_online"), Some("0"));
        assert_eq!(value(&page, "login_queue"), Some("0"));
        for absent in [
            "tick_average_seconds",
            "tick_worst_seconds",
            "seconds_since_backup",
        ] {
            assert!(!page.contains(absent), "{absent}");
        }
    }

    #[test]
    fn ticks_are_averaged_over_a_whole_minute() {
        let n = Numbers::new();
        for tick in 0..MINUTE - 1 {
            n.tick(MS(if tick == 7 { 70 } else { 1 }), MS(50), 3);
        }
        assert_eq!(value(&n.page(0), "tick_average_seconds"), None);
        n.tick(MS(1), MS(50), 4);
        let page = n.page(0);
        assert_eq!(value(&page, "people_online"), Some("4"));
        assert_eq!(value(&page, "ticks_total"), Some("600"));
        assert_eq!(value(&page, "ticks_over_budget_total"), Some("1"));
        assert_eq!(value(&page, "tick_worst_seconds"), Some("0.070000"));
        assert_eq!(value(&page, "tick_average_seconds"), Some("0.001115"));
        // The next minute starts afresh, and until it is whole the last one stands.
        for _ in 0..MINUTE {
            assert_eq!(value(&n.page(0), "tick_worst_seconds"), Some("0.070000"));
            n.tick(MS(2), MS(50), 0);
        }
        assert_eq!(value(&n.page(0), "tick_worst_seconds"), Some("0.002000"));
    }

    #[test]
    fn the_rest_are_as_they_were_told() {
        let n = Numbers::new();
        n.started(50);
        n.set_queue(2);
        n.set_unwritten(5);
        n.sent(10);
        n.sent(20);
        n.received(7);
        n.backup_done(100);
        n.backup_failed();
        let page = n.page(160);
        for (name, is) in [
            ("start_time_seconds", "50"),
            ("login_queue", "2"),
            ("unwritten_saves", "5"),
            ("sent_bytes_total", "30"),
            ("received_bytes_total", "7"),
            ("seconds_since_backup", "60"),
            ("backup_failures_total", "1"),
        ] {
            assert_eq!(value(&page, name), Some(is), "{name}");
        }
    }
}
