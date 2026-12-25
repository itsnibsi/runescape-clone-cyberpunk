//! Who is logged in right now. One character may be in the world once; a claim is taken during login and released
//! only after the tick thread has handed the character's final save to persistence (see `tick.rs`), so a quick
//! relogin always loads the fresh save.

use crate::numbers::NUMBERS;
use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Names {
    /// In the world, or on the way in or out.
    online: HashSet<String>,
    /// Waiting for a place, first come first in: a ticket number and who has it.
    waiting: VecDeque<(u64, String)>,
    next_ticket: u64,
}

#[derive(Clone, Default)]
pub struct OnlineSet(Arc<Mutex<Names>>);

/// Proof that `key` is logged in; releases it on drop.
#[derive(Debug)]
pub struct OnlineClaim {
    set: OnlineSet,
    key: String,
}

/// A place in the line of a full server; gives it up on drop.
#[derive(Debug)]
pub struct Place {
    set: OnlineSet,
    ticket: u64,
}

/// Why a claim was not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Already,
    Full,
}

impl OnlineSet {
    fn lock(&self) -> std::sync::MutexGuard<'_, Names> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// [`Self::claim`], unless `most` are in already, or others are waiting for the next place.
    pub fn claim_one_of(&self, key: &str, most: usize) -> Result<OnlineClaim, Refused> {
        let mut names = self.lock();
        if names.online.contains(key) {
            return Err(Refused::Already);
        }
        // Somebody who need not mind how full it is need not mind the line either.
        if most != usize::MAX && names.online.len().saturating_add(names.waiting.len()) >= most {
            return Err(Refused::Full);
        }
        names.online.insert(key.to_string());
        Ok(self.claimed(key))
    }

    fn claimed(&self, key: &str) -> OnlineClaim {
        OnlineClaim {
            set: self.clone(),
            key: key.to_string(),
        }
    }

    /// Atomically claim `key` (a canonical name key). `None` if it is already claimed.
    pub fn claim(&self, key: &str) -> Option<OnlineClaim> {
        self.claim_one_of(key, usize::MAX).ok()
    }

    /// Stand in line as `key`. Whoever stands there under that name already loses the place to this one.
    pub fn wait(&self, key: &str) -> Place {
        let mut names = self.lock();
        let ticket = names.next_ticket;
        names.next_ticket += 1;
        match names.waiting.iter_mut().find(|(_, who)| who == key) {
            Some(place) => place.0 = ticket,
            None => names.waiting.push_back((ticket, key.to_string())),
        }
        NUMBERS.set_queue(names.waiting.len());
        Place {
            set: self.clone(),
            ticket,
        }
    }

    /// How many stand in line.
    pub fn waiting(&self) -> usize {
        self.lock().waiting.len()
    }

    pub fn len(&self) -> usize {
        self.lock().online.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Place {
    /// From 1 for whoever is next; `None` if somebody else has the place now.
    pub fn number(&self) -> Option<usize> {
        let names = self.set.lock();
        let at = names.waiting.iter().position(|(t, _)| *t == self.ticket);
        at.map(|at| at + 1)
    }

    /// Go in, if there are as many places free as people up to here in the line.
    pub fn claim(&self, most: usize) -> Result<OnlineClaim, Refused> {
        let mut names = self.set.lock();
        let Some(at) = names.waiting.iter().position(|(t, _)| *t == self.ticket) else {
            return Err(Refused::Full);
        };
        if names.online.contains(&names.waiting[at].1) {
            return Err(Refused::Already);
        }
        if names.online.len().saturating_add(at) >= most {
            return Err(Refused::Full);
        }
        let Some((_, key)) = names.waiting.remove(at) else {
            return Err(Refused::Full);
        };
        NUMBERS.set_queue(names.waiting.len());
        names.online.insert(key.clone());
        Ok(self.set.claimed(&key))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut names = self.set.lock();
        names.waiting.retain(|(t, _)| *t != self.ticket);
        NUMBERS.set_queue(names.waiting.len());
    }
}

impl std::fmt::Debug for OnlineSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OnlineSet({} online)", self.len())
    }
}

impl Drop for OnlineClaim {
    fn drop(&mut self) {
        self.set.lock().online.remove(&self.key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_can_be_claimed_once_until_released() {
        let set = OnlineSet::default();
        let claim = set.claim("bob").expect("first claim");
        assert!(set.claim("bob").is_none());
        assert!(set.claim("alice").is_some());
        assert_eq!(set.len(), 1, "alice's claim was dropped at once");
        drop(claim);
        assert!(set.is_empty());
        assert!(set.claim("bob").is_some());
    }

    #[test]
    fn a_full_world_takes_nobody_until_somebody_leaves() {
        let set = OnlineSet::default();
        let bob = set.claim_one_of("bob", 1).expect("room");
        assert_eq!(set.claim_one_of("bob", 1).err(), Some(Refused::Already));
        assert_eq!(set.claim_one_of("al", 1).err(), Some(Refused::Full));
        drop(bob);
        assert!(set.claim_one_of("al", 1).is_ok());
    }

    #[test]
    fn a_full_world_lets_people_in_in_the_order_they_came() {
        let set = OnlineSet::default();
        let bob = set.claim_one_of("bob", 1).expect("room");
        let (al, cy) = (set.wait("al"), set.wait("cy"));
        assert_eq!((al.number(), cy.number()), (Some(1), Some(2)));
        assert_eq!(cy.claim(1).err(), Some(Refused::Full));
        drop(bob);
        assert_eq!(
            set.claim_one_of("dee", 1).err(),
            Some(Refused::Full),
            "no pushing in"
        );
        assert_eq!(cy.claim(1).err(), Some(Refused::Full), "al is first");
        let al_in = al.claim(1).expect("al's turn");
        drop(al);
        assert_eq!(cy.number(), Some(1));
        drop(al_in);
        assert!(cy.claim(1).is_ok());
        assert_eq!(set.waiting(), 0);
        assert!(set.claim_one_of("op", usize::MAX).is_ok());
    }

    #[test]
    fn a_second_sign_in_takes_the_place_in_line_and_leaving_gives_it_up() {
        let set = OnlineSet::default();
        let _bob = set.claim_one_of("bob", 1).expect("room");
        let (first, cy) = (set.wait("al"), set.wait("cy"));
        let second = set.wait("al");
        assert_eq!((first.number(), second.number()), (None, Some(1)));
        drop(first);
        assert_eq!(second.number(), Some(1), "the old one took nothing with it");
        drop(second);
        assert_eq!(cy.number(), Some(1));
    }

    #[test]
    fn racing_claims_have_exactly_one_winner() {
        for _ in 0..20 {
            let set = OnlineSet::default();
            let winners: Vec<_> = std::thread::scope(|s| {
                let handles: Vec<_> = (0..8).map(|_| s.spawn(|| set.claim("bob"))).collect();
                handles
                    .into_iter()
                    .filter_map(|h| h.join().unwrap())
                    .collect()
            });
            assert_eq!(winners.len(), 1);
        }
    }
}
