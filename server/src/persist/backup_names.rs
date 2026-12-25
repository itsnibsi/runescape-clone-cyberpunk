//! What backups are called and which of them to delete. Pure: names in, names out, so that the one part of the server
//! that deletes files can be tested without any.

use std::collections::BTreeSet;

/// The newest backups kept, whenever they were made.
const NEWEST: usize = 24;
/// And the newest of each day, for this many days. Days are those that have a backup: time the server was off, or a
/// clock that jumped ahead, takes nothing away.
const DAYS: usize = 14;
/// The length of `20261225T013000Z`, and of the date it begins with.
const STAMP: usize = 16;
const DATE: usize = 8;

/// Unix seconds as `20261225T013000Z`. Names made this way sort by time.
pub fn stamp(unix: i64) -> String {
    let (days, time) = (unix.div_euclid(86_400), unix.rem_euclid(86_400));
    let (year, month, day) = date(days);
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}Z")
}

/// The calendar date `days` after 1970-01-01. Howard Hinnant's `civil_from_days`: the years are counted from March, so
/// that the leap day comes last.
fn date(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = (from_march + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The name of the backup of the database with `stem` made at `unix`.
pub fn file_name(stem: &str, unix: i64) -> String {
    format!("{stem}-{}.db", stamp(unix))
}

/// The stamp in `name`, if the whole of it is a backup of `stem`.
pub fn stamp_of<'a>(name: &'a str, stem: &str) -> Option<&'a str> {
    let stamp = name
        .strip_prefix(stem)?
        .strip_prefix('-')?
        .strip_suffix(".db")?;
    let bytes = stamp.as_bytes();
    let shaped = bytes.len() == STAMP
        && bytes.iter().enumerate().all(|(i, &b)| match i {
            8 => b == b'T',
            15 => b == b'Z',
            _ => b.is_ascii_digit(),
        });
    // All ASCII from here, so it can be cut anywhere.
    let within = |at: usize, from: u32, to: u32| {
        stamp[at..at + 2]
            .parse()
            .is_ok_and(|n: u32| (from..=to).contains(&n))
    };
    (shaped
        && within(4, 1, 12)
        && within(6, 1, 31)
        && within(9, 0, 23)
        && within(11, 0, 59)
        && within(13, 0, 59))
    .then_some(stamp)
}

/// Of `names` (a folder's listing), the backups of `stem` that are no longer kept, oldest first. Anything else in the
/// folder is never named, and neither is `just_made`, even if the clock has gone back since the others.
pub fn to_delete(names: &[String], stem: &str, just_made: &str) -> Vec<String> {
    let mut ours: Vec<(&str, &String)> = names
        .iter()
        .filter_map(|name| Some((stamp_of(name, stem)?, name)))
        .collect();
    // Newest first.
    ours.sort_unstable_by(|a, b| b.cmp(a));
    let mut days = BTreeSet::new();
    let mut gone: Vec<String> = ours
        .iter()
        .enumerate()
        .filter(|(at, (stamp, name))| {
            // The first of a day to come by is its newest.
            let daily = days.len() < DAYS && days.insert(&stamp[..DATE]);
            !(daily || *at < NEWEST || name.as_str() == just_made)
        })
        .map(|(_, (_, name))| (*name).clone())
        .collect();
    gone.reverse();
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-25 01:30:00 UTC.
    const CHRISTMAS: i64 = 1_798_162_200;
    const HOUR: i64 = 3600;
    const DAY: i64 = 24 * HOUR;

    fn names(times: impl IntoIterator<Item = i64>) -> Vec<String> {
        times.into_iter().map(|t| file_name("realm", t)).collect()
    }

    fn kept(all: &[String]) -> Vec<String> {
        let gone = to_delete(all, "realm", "");
        all.iter().filter(|n| !gone.contains(n)).cloned().collect()
    }

    #[test]
    fn a_stamp_is_the_utc_date_and_time() {
        assert_eq!(stamp(0), "19700101T000000Z");
        assert_eq!(stamp(CHRISTMAS), "20261225T013000Z");
        // The end of a leap February, and the second after it.
        assert_eq!(stamp(1_835_481_599), "20280229T235959Z");
        assert_eq!(stamp(1_835_481_600), "20280301T000000Z");
        assert_eq!(file_name("realm", CHRISTMAS), "realm-20261225T013000Z.db");
    }

    #[test]
    fn only_a_whole_name_of_ours_counts() {
        let of = |name| stamp_of(name, "realm");
        assert_eq!(of("realm-20261225T013000Z.db"), Some("20261225T013000Z"));
        for foreign in [
            "realm.db",
            "realm-.db",
            "realm-20261225T013000Z",
            "realm-20261225T013000Z.db.tmp",
            "realm-20261225T013000Z.db-wal",
            "realm-20261225T013000Z.db.bak",
            "realm-old-20261225T013000Z.db",
            "xrealm-20261225T013000Z.db",
            "Realm-20261225T013000Z.db",
            "other-20261225T013000Z.db",
            "realm-2026-12-25T013000.db",
            "realm-20261225T013000Z2.db",
            "realm-20261325T013000Z.db",
            "realm-20261225T253000Z.db",
            "realm-2026122aT013000Z.db",
            "realm-20261225X013000Z.db",
            "realm-ééééééééZ.db",
            "notes.txt",
        ] {
            assert_eq!(of(foreign), None, "{foreign}");
        }
        // A stem with a dash is its own.
        assert_eq!(stamp_of("a-b-20261225T013000Z.db", "a"), None);
        assert!(stamp_of("a-b-20261225T013000Z.db", "a-b").is_some());
    }

    #[test]
    fn the_newest_24_are_kept() {
        // Thirty within one day.
        let all = names((0..30).map(|i| CHRISTMAS + i * 60));
        assert_eq!(to_delete(&all, "realm", ""), all[..6].to_vec());
    }

    #[test]
    fn and_the_newest_of_each_of_14_days() {
        // Hourly for twenty days, ending at the last hour of a day.
        let start = CHRISTMAS - 90 * 60;
        let all = names((0..20 * 24).map(|h| start + h * HOUR));
        let left = kept(&all);
        // The last 24 hours, and the 23:00 of the 13 days before.
        assert_eq!(left.len(), 24 + 13);
        let daily = names((6..19).map(|d| start + d * DAY + 23 * HOUR));
        assert_eq!(left[..13], daily[..]);
        assert_eq!(left[13..], all[19 * 24..]);
    }

    #[test]
    fn days_with_no_backup_do_not_count_against_the_14() {
        // One a week: every one of the last 24 is kept, however old.
        let all = names((0..40).map(|w| CHRISTMAS + w * 7 * DAY));
        assert_eq!(kept(&all), all[16..].to_vec());
    }

    #[test]
    fn foreign_files_are_never_named() {
        let mut all = names((0..40).map(|i| CHRISTMAS + i));
        let foreign = [
            "realm.db",
            "realm-before-the-raid.db",
            "other-19990101T000000Z.db",
            "realm-19990101T000000Z.db.keep",
        ];
        all.extend(foreign.map(String::from));
        let gone = to_delete(&all, "realm", "");
        assert_eq!(gone.len(), 16);
        assert!(
            gone.iter().all(|n| !foreign.contains(&n.as_str())),
            "{gone:?}"
        );
    }

    #[test]
    fn the_one_just_made_stays_even_if_the_clock_went_back() {
        let mut all = names((0..30).map(|i| CHRISTMAS + i * 60));
        let made = file_name("realm", CHRISTMAS - 60);
        all.push(made.clone());
        let gone = to_delete(&all, "realm", &made);
        assert!(!gone.contains(&made));
        assert_eq!(gone.len(), 6);
    }

    #[test]
    fn a_listing_in_any_order_gives_the_same_answer() {
        let mut all = names((0..30).map(|i| CHRISTMAS + i * 60));
        all.reverse();
        let gone = to_delete(&all, "realm", "");
        assert_eq!(gone, names((0..6).map(|i| CHRISTMAS + i * 60)));
        assert!(to_delete(&[], "realm", "").is_empty());
    }
}
