//! A dropped line to a server with accounts: what is worth trying again, how long to wait between tries, and how a
//! silent line is noticed. The server keeps the character meanwhile (`docs/plans/2026-12-24-running-a-realm.md`).

use super::signin::{Progress, SigningIn};
use super::{Account, ConnectOptions, DisconnectCause, PING_EVERY, SILENCE, Session, SessionError};
use shared::protocol::{DisconnectReason, LoginRejection};
use std::time::{Duration, Instant};

/// How long after the drop we stop trying.
pub const GIVE_UP_AFTER: Duration = Duration::from_secs(120);

pub const GAVE_UP: &str = "The line could not be got back within two minutes. Sign in again once your \
                           connection, or the server, is back.";

/// The wait before the next try, after `failed` of them in a row: at once, then 1, 2, 4, 8 and from then 10 s.
pub fn wait_before(failed: u32) -> Duration {
    Duration::from_secs(match failed {
        0 => 0,
        1..=4 => 1 << (failed - 1),
        _ => 10,
    })
}

/// Whether a connection that ended like this is one to get back. A reason from the server means that it meant to end
/// it, except a shutdown, which may be a restart.
pub fn worth_retrying(cause: &DisconnectCause) -> bool {
    match cause {
        DisconnectCause::Closed | DisconnectCause::Io(_) => true,
        DisconnectCause::Server(reason) => matches!(reason, DisconnectReason::ServerShutdown),
        DisconnectCause::Protocol(_) => false,
    }
}

/// Whether trying to sign in again can do no good after this.
pub fn is_final(why: &SessionError) -> bool {
    match why {
        SessionError::Io(_) | SessionError::Timeout => false,
        SessionError::Disconnected(reason) => !matches!(reason, DisconnectReason::ServerShutdown),
        SessionError::LoginRejected(refused) => !matches!(
            refused,
            LoginRejection::ServerBusy
                | LoginRejection::ServerFull
                | LoginRejection::AlreadyLoggedIn
        ),
        _ => true,
    }
}

/// How getting back in stands.
pub enum Step {
    Trying {
        left: Duration,
    },
    /// The server is full. No time limit while the line in the queue is alive.
    InLine {
        place: u32,
    },
    Back(Box<Session>),
    /// Given up, with the sentence to show.
    Over(String),
}

/// Trying to get back in, from the moment the line dropped. Holds the password, and is dropped as soon as it is over.
pub struct Retry {
    port: u16,
    account: Account,
    opts: ConnectOptions,
    dropped: Instant,
    failed: u32,
    next: Instant,
    trying: Option<SigningIn>,
    place: Option<u32>,
}

impl Retry {
    pub fn new(port: u16, mut account: Account, opts: ConnectOptions, now: Instant) -> Retry {
        account.create = false;
        Retry {
            port,
            account,
            opts,
            dropped: now,
            failed: 0,
            next: now,
            trying: None,
            place: None,
        }
    }

    /// Move it on. Call it every frame; it never blocks.
    pub fn poll(&mut self, now: Instant) -> Step {
        if let Some(trying) = &mut self.trying {
            match trying.poll() {
                Progress::Connecting => {}
                Progress::InLine(place) => self.place = Some(place),
                Progress::In(session) => return Step::Back(session),
                Progress::Failed(why) => {
                    self.trying = None;
                    self.place = None;
                    if is_final(&why) {
                        return Step::Over(why.sentence());
                    }
                    self.failed = self.failed.saturating_add(1);
                    self.next = now + wait_before(self.failed);
                }
            }
        }
        let left = (self.dropped + GIVE_UP_AFTER).saturating_duration_since(now);
        if let Some(place) = self.place {
            return Step::InLine { place };
        }
        if left.is_zero() {
            self.trying = None;
            return Step::Over(GAVE_UP.to_owned());
        }
        if self.trying.is_none() && now >= self.next {
            self.trying = Some(SigningIn::start(self.port, self.account.clone(), self.opts));
        }
        Step::Trying { left }
    }
}

/// Watches a line that may have died without either end being told.
pub struct Pulse {
    received: u64,
    heard_at: Instant,
    pinged_at: Instant,
    unanswered: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    Quiet,
    /// Ask the server to answer.
    Ping,
    Dead,
}

impl Pulse {
    pub fn new(now: Instant) -> Pulse {
        Pulse {
            received: 0,
            heard_at: now,
            pinged_at: now,
            unanswered: 0,
        }
    }

    /// With `received` bytes heard so far. Several pings have to go unanswered before the line is called dead, so that
    /// a game that stood still for a while does not take its own silence for the server's.
    pub fn beat(&mut self, received: u64, now: Instant) -> Beat {
        if received != self.received {
            self.received = received;
            self.heard_at = now;
            self.unanswered = 0;
        }
        if self.unanswered >= 3 && now.saturating_duration_since(self.heard_at) >= SILENCE {
            return Beat::Dead;
        }
        if now.saturating_duration_since(self.pinged_at) >= PING_EVERY {
            self.pinged_at = now;
            self.unanswered = self.unanswered.saturating_add(1);
            return Beat::Ping;
        }
        Beat::Quiet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waits_grow_to_ten_seconds_and_stay() {
        let waits: Vec<u64> = (0..8).map(|n| wait_before(n).as_secs()).collect();
        assert_eq!(waits, [0, 1, 2, 4, 8, 10, 10, 10]);
        assert_eq!(wait_before(u32::MAX).as_secs(), 10);
    }

    #[test]
    fn only_an_end_nobody_meant_is_tried_again() {
        assert!(worth_retrying(&DisconnectCause::Closed));
        assert!(worth_retrying(&DisconnectCause::Io("reset".into())));
        let said = |reason| worth_retrying(&DisconnectCause::Server(reason));
        assert!(said(DisconnectReason::ServerShutdown));
        assert!(!said(DisconnectReason::TakenOver));
        assert!(!said(DisconnectReason::ProtocolError));
        assert!(!said(DisconnectReason::VersionMismatch));
        assert!(!said(DisconnectReason::PutOff));
        assert!(!worth_retrying(&DisconnectCause::Protocol("junk".into())));
    }

    #[test]
    fn a_refusal_that_will_not_change_ends_it() {
        assert!(!is_final(&SessionError::Io("refused".into())));
        assert!(!is_final(&SessionError::Timeout));
        assert!(!is_final(&SessionError::LoginRejected(
            LoginRejection::ServerBusy
        )));
        assert!(is_final(&SessionError::LoginRejected(
            LoginRejection::BadCredentials
        )));
        assert!(is_final(&SessionError::MapsDiffer));
        assert!(is_final(&SessionError::VersionMismatch {
            server_version: 1
        }));
        assert!(is_final(&SessionError::Banned {
            seconds_left: None,
            why: "no".into()
        }));
    }

    #[test]
    fn a_silent_line_is_dead_after_twenty_seconds_and_an_answering_one_never() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let mut pulse = Pulse::new(start);
        let told: Vec<Beat> = (1..20).map(|s| pulse.beat(0, at(s))).collect();
        assert_eq!(told.iter().filter(|&&b| b == Beat::Ping).count(), 3);
        assert!(!told.contains(&Beat::Dead));
        assert_eq!(pulse.beat(0, at(20)), Beat::Dead);

        let mut answered = Pulse::new(start);
        for s in 1..200 {
            assert_ne!(answered.beat(s / 5, at(s)), Beat::Dead);
        }
        // A game that stood still for a minute has asked nothing yet.
        let mut stalled = Pulse::new(start);
        assert_eq!(stalled.beat(0, at(60)), Beat::Ping);
    }

    #[test]
    fn it_gives_up_two_minutes_from_the_drop() {
        let start = Instant::now();
        let account = Account {
            host: "127.0.0.1".into(),
            name: "Mara".into(),
            password: shared::protocol::Password("a long enough password".into()),
            create: true,
            extra_authority: None,
        };
        let mut retry = Retry::new(1, account, ConnectOptions::default(), start);
        assert!(!retry.account.create);
        assert!(matches!(
            retry.poll(start + GIVE_UP_AFTER),
            Step::Over(why) if why == GAVE_UP
        ));
    }
}
