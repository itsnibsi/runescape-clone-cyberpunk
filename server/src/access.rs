//! Who may come in, on a server open to others: passwords, and limits on what one address may ask for. A player's own
//! server on their own machine uses none of it (`Access::Local`). ADR 0036.
//!
//! Wall-clock time is used here; none of it reaches the world.

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// People in the world at once.
    pub players: usize,
    /// Open connections, those still logging in included.
    pub connections: usize,
    pub connections_per_address: usize,
    /// Wrong passwords from one address within `window`.
    pub failures: u32,
    /// New accounts from one address within `window`.
    pub sign_ups: u32,
    pub window: Duration,
    /// Messages a second one connection may send for long; `burst` is how many it may have saved up.
    pub messages_per_second: u32,
    pub burst: u32,
    /// Passwords hashed at the same time. Each takes a core and 19 MiB for some tens of milliseconds.
    pub hashing: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            players: 1000,
            connections: 1500,
            // A household or a small café behind one address.
            connections_per_address: 10,
            failures: 10,
            sign_ups: 5,
            window: Duration::from_secs(600),
            // The world takes at most 4 a tick, which is 40 a second.
            messages_per_second: 40,
            burst: 80,
            hashing: 4,
        }
    }
}

/// How a server lets people in.
#[derive(Clone)]
pub enum Access {
    /// A name is enough: the player's own machine.
    Local,
    Accounts(Arc<Gate>),
}

impl Access {
    pub fn accounts(limits: Limits) -> Access {
        Access::Accounts(Arc::new(Gate::new(limits)))
    }

    pub fn gate(&self) -> Option<&Arc<Gate>> {
        match self {
            Access::Local => None,
            Access::Accounts(gate) => Some(gate),
        }
    }
}

/// What an address did lately.
#[derive(Clone, Copy, Debug)]
struct Lately {
    since: Instant,
    failures: u32,
    sign_ups: u32,
}

#[derive(Default)]
struct Counts {
    open: usize,
    by_address: HashMap<IpAddr, usize>,
    lately: HashMap<IpAddr, Lately>,
}

pub struct Gate {
    limits: Limits,
    counts: Mutex<Counts>,
    hashing: Semaphore,
}

/// One open connection; gives its place back on drop.
pub struct Ticket {
    gate: Arc<Gate>,
    address: IpAddr,
}

/// What counts as one address: an IPv6 customer has a whole /64 to themselves.
fn household(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => {
            let mut octets = v6.octets();
            octets[8..].fill(0);
            IpAddr::from(octets)
        }
        v4 @ IpAddr::V4(_) => v4,
    }
}

impl Gate {
    pub fn new(limits: Limits) -> Gate {
        Gate {
            limits,
            counts: Mutex::default(),
            hashing: Semaphore::new(limits.hashing.max(1)),
        }
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    fn counts(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Room for one more connection from `address`, or `None`.
    pub fn admit(self: &Arc<Self>, address: IpAddr) -> Option<Ticket> {
        let address = household(address);
        let mut counts = self.counts();
        let theirs = counts.by_address.get(&address).copied().unwrap_or(0);
        if counts.open >= self.limits.connections || theirs >= self.limits.connections_per_address {
            return None;
        }
        counts.open += 1;
        counts.by_address.insert(address, theirs + 1);
        Some(Ticket {
            gate: self.clone(),
            address,
        })
    }

    /// Whether `address` may try a password (or, with `sign_up`, claim a name) now. The try is counted at once, so that
    /// many at the same time cannot all slip through; [`Self::forgive`] takes a good password's try back.
    pub fn may_try(&self, address: IpAddr, sign_up: bool, now: Instant) -> bool {
        let window = self.limits.window;
        let mut counts = self.counts();
        // What is over is forgotten once there is much of it, so strangers cannot fill the memory.
        if counts.lately.len() > 10_000 {
            counts
                .lately
                .retain(|_, l| now.saturating_duration_since(l.since) < window);
        }
        let fresh = Lately {
            since: now,
            failures: 0,
            sign_ups: 0,
        };
        let lately = counts.lately.entry(household(address)).or_insert(fresh);
        if now.saturating_duration_since(lately.since) >= window {
            *lately = fresh;
        }
        let (count, most) = if sign_up {
            (&mut lately.sign_ups, self.limits.sign_ups)
        } else {
            (&mut lately.failures, self.limits.failures)
        };
        if *count >= most {
            return false;
        }
        *count += 1;
        true
    }

    /// The password was right: that try does not count.
    pub fn forgive(&self, address: IpAddr) {
        if let Some(lately) = self.counts().lately.get_mut(&household(address)) {
            lately.failures = lately.failures.saturating_sub(1);
        }
    }

    /// The password as it is stored (Argon2id, a salt of its own). `None` if it could not be made.
    pub async fn hash(&self, password: String) -> Option<String> {
        let _turn = self.hashing.acquire().await.ok()?;
        tokio::task::spawn_blocking(move || {
            Argon2::default()
                .hash_password(password.as_bytes())
                .map(|hash: PasswordHash| hash.to_string())
                .ok()
        })
        .await
        .ok()?
    }

    /// Whether `password` is the one `stored` was made from.
    pub async fn matches(&self, password: String, stored: String) -> bool {
        let Ok(_turn) = self.hashing.acquire().await else {
            return false;
        };
        tokio::task::spawn_blocking(move || {
            PasswordHash::new(&stored).is_ok_and(|hash| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &hash)
                    .is_ok()
            })
        })
        .await
        .unwrap_or(false)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        let mut counts = self.gate.counts();
        counts.open = counts.open.saturating_sub(1);
        if let Some(theirs) = counts.by_address.get_mut(&self.address) {
            *theirs -= 1;
            if *theirs == 0 {
                counts.by_address.remove(&self.address);
            }
        }
    }
}

/// Holds one connection to its rate: a token a message, refilled over time.
pub struct Pace {
    per_second: f64,
    burst: f64,
    tokens: f64,
    at: Instant,
}

impl Pace {
    pub fn new(limits: &Limits, now: Instant) -> Pace {
        let burst = f64::from(limits.burst.max(1));
        Pace {
            per_second: f64::from(limits.messages_per_second.max(1)),
            burst,
            tokens: burst,
            at: now,
        }
    }

    /// Count one message at `now`; returns how long to stop reading, which leaves a flood in the sender's own socket.
    pub fn take(&mut self, now: Instant) -> Duration {
        let passed = now.saturating_duration_since(self.at).as_secs_f64();
        self.at = now;
        self.tokens = (self.tokens + passed * self.per_second).min(self.burst) - 1.0;
        if self.tokens >= 0.0 {
            Duration::ZERO
        } else {
            Duration::from_secs_f64(-self.tokens / self.per_second)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn gate(limits: Limits) -> Arc<Gate> {
        Arc::new(Gate::new(limits))
    }

    #[test]
    fn an_address_has_only_so_many_places_and_gets_them_back() {
        let g = gate(Limits {
            connections: 3,
            connections_per_address: 2,
            ..Limits::default()
        });
        let a = g.admit(ip("1.1.1.1")).expect("first");
        let _b = g.admit(ip("1.1.1.1")).expect("second");
        assert!(g.admit(ip("1.1.1.1")).is_none(), "a third from one address");
        assert!(
            g.admit(ip("::ffff:1.1.1.1")).is_none(),
            "the same address written another way"
        );
        let _c = g.admit(ip("2.2.2.2")).expect("someone else");
        assert!(g.admit(ip("3.3.3.3")).is_none(), "the house is full");
        drop(a);
        assert!(g.admit(ip("1.1.1.1")).is_some());
    }

    #[test]
    fn one_ipv6_customer_is_one_address() {
        assert_eq!(
            household(ip("2001:db8::1")),
            household(ip("2001:db8::ffff"))
        );
        assert_ne!(
            household(ip("2001:db8::1")),
            household(ip("2001:db8:0:1::1"))
        );
    }

    #[test]
    fn guessing_is_stopped_until_the_window_is_over() {
        let limits = Limits {
            failures: 2,
            sign_ups: 1,
            ..Limits::default()
        };
        let (g, here, now) = (gate(limits), ip("1.1.1.1"), Instant::now());
        assert!(g.may_try(here, false, now));
        g.forgive(here);
        assert!(g.may_try(here, false, now) && g.may_try(here, false, now));
        assert!(!g.may_try(here, false, now), "two wrong ones already");
        assert!(g.may_try(here, true, now) && !g.may_try(here, true, now));
        assert!(g.may_try(ip("2.2.2.2"), false, now));
        assert!(g.may_try(here, false, now + limits.window));
    }

    #[test]
    fn a_flood_is_slowed_and_ordinary_play_is_not() {
        let limits = Limits {
            messages_per_second: 10,
            burst: 5,
            ..Limits::default()
        };
        let start = Instant::now();
        let mut pace = Pace::new(&limits, start);
        assert!((0..5).all(|_| pace.take(start).is_zero()));
        assert_eq!(pace.take(start), Duration::from_millis(100));
        let mut steady = Pace::new(&limits, start);
        for i in 1..100 {
            assert!(
                steady
                    .take(start + Duration::from_millis(100) * i)
                    .is_zero()
            );
        }
    }

    #[tokio::test]
    async fn a_password_is_known_again_and_never_stored_as_it_is() {
        let g = gate(Limits::default());
        let stored = g.hash("correct horse".into()).await.expect("hashed");
        assert!(stored.starts_with("$argon2id$") && !stored.contains("correct"));
        assert_ne!(g.hash("correct horse".into()).await, Some(stored.clone()));
        assert!(g.matches("correct horse".into(), stored.clone()).await);
        assert!(!g.matches("wrong horse".into(), stored).await);
        assert!(!g.matches("correct horse".into(), "garbage".into()).await);
    }
}
