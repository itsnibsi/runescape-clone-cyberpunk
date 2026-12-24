//! Who is logged in right now. One character may be in the world once; a claim is taken during login and released
//! only after the tick thread has handed the character's final save to persistence (see `tick.rs`), so a quick
//! relogin always loads the fresh save.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct OnlineSet(Arc<Mutex<HashSet<String>>>);

/// Proof that `key` is logged in; releases it on drop.
#[derive(Debug)]
pub struct OnlineClaim {
    set: OnlineSet,
    key: String,
}

/// Why a claim was not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Already,
    Full,
}

impl OnlineSet {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.0.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// [`Self::claim`], unless `most` are in already.
    pub fn claim_one_of(&self, key: &str, most: usize) -> Result<OnlineClaim, Refused> {
        let mut set = self.lock();
        if set.contains(key) {
            return Err(Refused::Already);
        }
        if set.len() >= most {
            return Err(Refused::Full);
        }
        set.insert(key.to_string());
        Ok(OnlineClaim {
            set: self.clone(),
            key: key.to_string(),
        })
    }

    /// Atomically claim `key` (a canonical name key). `None` if it is already claimed.
    pub fn claim(&self, key: &str) -> Option<OnlineClaim> {
        self.lock().insert(key.to_string()).then(|| OnlineClaim {
            set: self.clone(),
            key: key.to_string(),
        })
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl std::fmt::Debug for OnlineSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OnlineSet({} online)", self.len())
    }
}

impl Drop for OnlineClaim {
    fn drop(&mut self) {
        self.set.lock().remove(&self.key);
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
