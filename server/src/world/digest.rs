//! Part of `World`: digest. Split from `mod.rs` with no change in behaviour.

use super::*;

impl World {
    /// Stable hash of the whole simulation state (FNV-1a; `std` hashers are not guaranteed stable).
    pub fn digest(&self) -> u64 {
        let mut h = Fnv::new();
        h.u64(self.tick);
        h.u64(u64::from(self.next_line));
        h.u64(self.talks.len() as u64);
        for (id, talk) in &self.talks {
            h.u64(u64::from(id.0));
            for v in talk.digest() {
                h.u64(v);
            }
        }
        h.u64(self.runs.len() as u64);
        for (&(owner, kind), run) in &self.runs {
            for v in run.digest(owner, kind) {
                h.u64(v);
            }
        }
        h.u64(u64::from(self.next_player));
        h.u64(self.rng.0);
        h.u64(self.timers.len() as u64);
        for ((npc, name), &left) in &self.timers {
            h.u64(u64::from(*npc));
            h.u64(name.len() as u64);
            for b in name.bytes() {
                h.u64(u64::from(b));
            }
            h.u64(left);
        }
        for word in self.combat_digest() {
            h.u64(word);
        }
        for word in self.copies.digest() {
            h.u64(word);
        }
        for n in self.npcs.values() {
            h.tile(n.pos);
            for v in [n.busy, n.pause, n.stop as u64, n.linger, n.line as u64] {
                h.u64(v);
            }
            h.u64(n.path.len() as u64);
            for &t in &n.path {
                h.tile(t);
            }
        }
        for p in self.players.values() {
            h.u64(u64::from(p.id.0));
            h.u64(p.conn.0);
            h.u64(p.character_id.cast_unsigned());
            h.u64(p.name.len() as u64);
            for b in p.name.bytes() {
                h.u64(u64::from(b));
            }
            h.tile(p.pos);
            h.u64(u64::from(p.adrenaline));
            h.u64(u64::from(p.charge));
            for s in p.implants.items() {
                h.u64(u64::from(s.item));
            }
            h.u64(p.last_ability);
            h.u64(u64::from(p.queued.unwrap_or(0)));
            h.u64(u64::from(p.armed.unwrap_or(0)));
            for &ability in &p.auto {
                h.u64(u64::from(ability));
            }
            for (&ability, &ready) in &p.cooldowns {
                h.u64(u64::from(ability));
                h.u64(ready);
            }
            h.u64(u64::from(p.run));
            h.u64(u64::from(p.riding));
            h.u64(p.busy);
            if let Some(at) = p.steering.free.then(|| p.spot()).flatten() {
                h.u64(u64::from(at.x.cast_unsigned()));
                h.u64(u64::from(at.y.cast_unsigned()));
            }
            if p.steering.holds_until > 0 {
                h.u64(p.steering.holds_until);
            }
            h.u64(p.chat_ready);
            // Only when there is one, so that a world without operators hashes as it did.
            if let Some(until) = p.muted_until {
                h.u64(until);
            }
            if let Some(at) = p.animating {
                h.tile(at);
            }
            match p.pending {
                None => h.u64(0),
                Some(action) => {
                    let (kind, a, x, y, level) = match action.target {
                        Target::Npc(id) => (1, id, 0, 0, 0),
                        Target::Object((id, x, y, level)) => (2, id, x, y, level),
                        Target::Ground(id) => (3, id, 0, 0, 0),
                        Target::Cache(owner) => (4, owner.0, 0, 0, 0),
                    };
                    h.u64(action.using.map_or(0, |s| u64::from(s) + 1));
                    let level = u32::from(level.cast_unsigned());
                    for v in [
                        kind,
                        a,
                        x.cast_unsigned(),
                        y.cast_unsigned(),
                        level,
                        u32::from(action.option),
                    ] {
                        h.u64(u64::from(v));
                    }
                }
            }
            h.u64(p.known.len() as u64);
            for k in &p.known {
                h.u64(u64::from(*k));
            }
            h.u64(p.path.len() as u64);
            for &t in &p.path {
                h.tile(t);
            }
        }
        for p in self.players.values() {
            let carried = p.inventory.items();
            h.u64(carried.len() as u64); // so that carried and worn cannot be taken for each other
            for s in carried.into_iter().chain(p.worn.items()) {
                for v in [u32::from(s.slot), s.item, s.count] {
                    h.u64(u64::from(v));
                }
            }
            h.u64(p.vars.len() as u64);
            for (var, value) in vars_of(p) {
                h.u64(u64::from(var));
                h.u64(u64::from(value.cast_unsigned()));
            }
        }
        for p in self.players.values() {
            let banked = p.bank.items();
            h.u64(banked.len() as u64);
            h.u64(u64::from(p.bank_open));
            for s in banked {
                for v in [u32::from(s.slot), s.item, s.count] {
                    h.u64(u64::from(v));
                }
            }
        }
        for p in self.players.values() {
            h.u64(p.shop.map_or(0, u64::from));
        }
        for p in self.players.values() {
            let (station, x, y, level) = p.station.unwrap_or_default();
            for v in [
                station,
                x.cast_unsigned(),
                y.cast_unsigned(),
                u32::from(level.cast_unsigned()),
            ] {
                h.u64(u64::from(v));
            }
        }
        for p in self.players.values() {
            for &xp in &p.skills {
                h.u64(u64::from(xp));
            }
        }
        for word in self.trade_digest() {
            h.u64(word);
        }
        for word in self.exchange_digest() {
            h.u64(word);
        }
        for word in self.cache_digest() {
            h.u64(word);
        }
        for (&id, shop) in &self.shops {
            h.u64(u64::from(id));
            for v in shop.state() {
                h.u64(v);
            }
        }
        for (&id, lying) in &self.ground {
            h.u64(u64::from(id));
            h.tile(lying.position);
            h.u64(u64::from(lying.stack.item));
            h.u64(u64::from(lying.stack.count));
        }
        h.finish()
    }
}

pub(super) struct Fnv(u64);

impl Fnv {
    pub(super) fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }

    pub(super) fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }

    pub(super) fn tile(&mut self, t: TileCoord) {
        self.u64(u64::from(t.x.cast_unsigned()));
        self.u64(u64::from(t.y.cast_unsigned()));
        self.u64(u64::from(t.plane.cast_unsigned()));
    }

    pub(super) fn finish(&self) -> u64 {
        self.0
    }
}
