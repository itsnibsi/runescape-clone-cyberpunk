//! Part of `World`: movement. Split from `mod.rs` with no change in behaviour.

use super::*;

impl World {
    /// Stage 3, in player-id order: a player who has finished the last step takes the next tile of its path, which
    /// takes a beat walking and half a beat running. A running tile costs run energy and every full beat spent not
    /// running returns some. At zero the run stops until asked for again.
    pub(super) fn stage_movement(&mut self) -> Vec<EntityMove> {
        let mut moves = Vec::new();
        // What each half of a running beat costs each player with their load.
        let half = RUN_DRAIN_PER_BEAT / 2;
        let costs: BTreeMap<PlayerId, [u16; 2]> = self
            .players
            .values()
            .map(|p| {
                let both = [half, RUN_DRAIN_PER_BEAT - half];
                (p.id, both.map(|c| self.drain_with_load(p, c)))
            })
            .collect();
        for player in self.players.values_mut() {
            // `::snap`: the whole path in one tick, seen by onlookers as a jump.
            if player.instant_move
                && let Some(&last) = player.path.back()
            {
                player.path.clear();
                player.pos = last;
                player.busy = 0;
                self.jumped.insert(player.id.0);
                self.pending_out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Teleported { at: last },
                });
                continue;
            }
            if player.busy == 0
                && let Some(step) = player.path.pop_front()
            {
                // A tram always runs, and nothing pays for it.
                let running = player.riding || (player.run && player.run_energy > 0);
                player.busy = if player.riding {
                    let ticks = if player.cart {
                        cart_step_ticks(player.ride_taken, player.ride_total)
                    } else {
                        ride_step_ticks(player.ride_taken, player.ride_total)
                    };
                    player.ride_taken += 1;
                    ticks
                } else {
                    step_ticks(running)
                };
                player.ran = running && !player.riding;
                player.pos = step;
                if player.ran {
                    // The two tiles of a beat share its cost; the second takes the odd point.
                    let cost = costs[&player.id][usize::from(player.half_paid)];
                    player.half_paid = !player.half_paid;
                    if !player.endless_run {
                        player.run_energy = player.run_energy.saturating_sub(cost);
                    }
                    if player.run_energy == 0 {
                        player.run = false;
                    }
                }
                moves.push(EntityMove {
                    id: player.id.0,
                    steps: vec![step],
                    run: running,
                });
            }
            if player.busy > 0 && player.ran {
                player.rested = 0;
            } else {
                player.rested += 1;
                if player.rested == TICKS_PER_BEAT {
                    player.rested = 0;
                    player.run_energy =
                        (player.run_energy + RUN_REGEN_PER_BEAT).min(RUN_ENERGY_MAX);
                }
            }
        }
        moves
    }

    /// Move a player straight to `pos`, dropping its path. Admin/test helper (the `::tele` dev command will use it).
    pub fn teleport(&mut self, id: PlayerId, pos: TileCoord) {
        if let Some(p) = self.players.get_mut(&id) {
            p.pos = pos;
            p.path.clear();
            p.pending = None;
            p.riding = false;
            p.cart = false;
            p.ride_to = None;
            p.ride_announce = None;
            p.ride_shot = 0;
            p.ride_legs.clear();
            p.jump = None;
            p.bank_open = false;
            p.shop = None;
            p.station = None;
        }
        // Nobody carries on a conversation from across town.
        self.end_talk(id, "moved");
    }

    /// Where `::tele` and `::jump` are asked to go: a bookmark, `place:<name>`, an anchor, or `<x> <y> [level]` (of the
    /// level the player stands on unless given). `None` when the words make no sense.
    pub(super) fn destination<'a>(
        &self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
    ) -> Option<TileCoord> {
        let first = words.next();
        if let Some(&at) = first.and_then(|f| self.marks.get(f)) {
            return Some(at);
        }
        if let Some(first) = first.and_then(|f| f.strip_prefix("place:"))
            && let Some(anchor) = shared::anchors::find(first)
        {
            return Some(anchor.tile());
        }
        if let Some(anchor) = first.and_then(shared::anchors::find) {
            return Some(anchor.tile());
        }
        let x = first.and_then(|w| w.parse::<i32>().ok());
        let y = words.next().and_then(|w| w.parse::<i32>().ok());
        let level = words.next().map(|w| w.parse::<i16>().ok());
        let player = self.players.get(&id)?;
        let (Some(x), Some(y), None, Some(level)) =
            (x, y, words.next(), level.unwrap_or(Some(player.pos.plane)))
        else {
            return None;
        };
        Some(TileCoord::new(x, y, level))
    }

    /// `::tele <x> <y> [level]`: stand on that tile (of the same level unless given) at once. The player is told, onlookers see them gone for a
    /// tick and back, and whatever they were walking to or working at is dropped.
    pub(super) fn tele_command<'a>(
        &mut self,
        id: PlayerId,
        words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(at) = self.destination(id, words) else {
            if let Some(player) = self.players.get(&id) {
                items::tell(
                    player,
                    "Usage: ::tele <place>, or ::tele <x> <y> [level]",
                    out,
                );
            }
            return;
        };
        if !self.move_player(id, at, out)
            && let Some(player) = self.players.get(&id)
        {
            items::tell(player, "You cannot stand there.", out);
        }
    }

    /// `::jump <place> [in=<ticks>]` or `::jump <x> <y> [level] [in=<ticks>]`: the same move as `::tele`, announced
    /// `ticks` ticks ahead (a beat unless told) the way a clinic return or a metro will be, so that the client can build
    /// the place and play a departure first.
    pub(super) fn jump_command<'a>(
        &mut self,
        id: PlayerId,
        words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let usage = "Usage: ::jump <place>, or ::jump <x> <y> [level], then optionally in=<ticks>";
        let mut ticks = u32::try_from(TICKS_PER_BEAT).unwrap_or(6);
        let mut rest = Vec::new();
        let mut muddled = false;
        for word in words {
            match word.strip_prefix("in=") {
                Some(n) => match n.parse::<u32>() {
                    Ok(n) if n > 0 => ticks = n,
                    _ => muddled = true,
                },
                None => rest.push(word),
            }
        }
        let asked = rest.iter().copied();
        let at = if muddled {
            None
        } else {
            self.destination(id, asked)
        };
        let Some(at) = at else {
            if let Some(player) = self.players.get(&id) {
                items::tell(player, usage, out);
            }
            return;
        };
        if let Err(why) = self.begin_jump(id, at, ticks, out)
            && let Some(player) = self.players.get(&id)
        {
            items::tell(player, why, out);
        }
    }

    /// Announce a move to `at` and make it `ticks` ticks from now (at least one; a second replaces the first). Why not,
    /// when it cannot be made.
    pub(super) fn begin_jump(
        &mut self,
        id: PlayerId,
        at: TileCoord,
        ticks: u32,
        out: &mut Vec<Outbound>,
    ) -> Result<(), &'static str> {
        if self.is_riding(id) {
            return Err("You cannot jump while riding.");
        }
        if self.map_for(id.0).get(at).contains(CollisionFlags::BLOCKED) {
            return Err("You cannot stand there.");
        }
        let ticks = ticks.clamp(1, MAX_JUMP_TICKS);
        let due = self.tick + u64::from(ticks);
        let Some(player) = self.players.get_mut(&id) else {
            return Err("You are not in the world.");
        };
        player.jump = Some(Jump { to: at, due });
        out.push(Outbound {
            conn: player.conn,
            msg: ServerMessage::Departing { to: at, ticks },
        });
        Ok(())
    }

    /// Call off a jump that has been announced, and tell the client so.
    pub(super) fn cancel_jump(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        if let Some(player) = self.players.get_mut(&id)
            && player.jump.take().is_some()
        {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Departing {
                    to: player.pos,
                    ticks: 0,
                },
            });
        }
    }

    /// Stage 2: make the jumps that are due, in player-id order. One that can no longer be made (the tile has been
    /// blocked since) is called off and the player told.
    pub(super) fn stage_jumps(&mut self, out: &mut Vec<Outbound>) {
        let due: Vec<(PlayerId, TileCoord)> = self
            .players
            .values()
            .filter_map(|p| {
                p.jump
                    .filter(|jump| jump.due <= self.tick)
                    .map(|jump| (p.id, jump.to))
            })
            .collect();
        for (id, to) in due {
            if let Some(player) = self.players.get_mut(&id) {
                player.jump = None;
            }
            if !self.move_player(id, to, out)
                && let Some(player) = self.players.get(&id)
            {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Departing {
                        to: player.pos,
                        ticks: 0,
                    },
                });
                items::tell(player, "You cannot stand there.", out);
            }
        }
    }

    /// Stand a player on `at` at once, on any level, if it is a mapped tile that is not blocked. The player is told,
    /// onlookers see them gone for a tick (and back, if `at` is in sight), and whatever they were walking to or working
    /// at is dropped. Used by `::tele` and by scripts (`move_to`: ladders, stairs, trapdoors). Whether they moved.
    pub(super) fn move_player(
        &mut self,
        id: PlayerId,
        at: TileCoord,
        out: &mut Vec<Outbound>,
    ) -> bool {
        if self.map_for(id.0).get(at).contains(CollisionFlags::BLOCKED)
            || !self.players.contains_key(&id)
        {
            return false;
        }
        self.teleport(id, at);
        self.jumped.insert(id.0);
        self.end_work(id, "moved");
        if let Some(player) = self.players.get_mut(&id) {
            player.busy = 0;
            player.chasing = None;
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Teleported { at },
            });
        }
        true
    }
}
