//! Part of `World`: movement. Split from `mod.rs` with no change in behaviour.

use super::*;

impl World {
    /// Stage 3, in player-id order: a player who has finished the last step takes the next tile of its path, which
    /// takes a beat walking and half a beat running.
    pub(super) fn stage_movement(&mut self) -> Vec<EntityMove> {
        let mut moves = Vec::new();
        let mut handover_ids: Vec<(PlayerId, HandoverRequest, SaveRequest)> = Vec::new();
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
                if let (Some(_rid), Some(regions)) = (&self.region_id, &self.regions) {
                    let from = player.pos.map_square();
                    let to = step.map_square();
                    if let Some((_, to_region)) = regions.crossing(from.0, from.1, to.0, to.1) {
                        let to_region = to_region.to_owned();
                        let token = self.next_handover_token;
                        self.next_handover_token += 1;
                        if self.handover_seen.insert(token) {
                            let mut profile = save::profile_of(player);
                            // Land on the crossing tile in the target region.
                            profile.position = step;
                            profile.arrive = false;
                            let save = save_of(player);
                            handover_ids.push((
                                player.id,
                                HandoverRequest {
                                    token,
                                    session: player.conn.0,
                                    key: shared::names::canonical_key(&player.name),
                                    to_region,
                                    profile,
                                    rank: player.rank as u8,
                                    mute_ticks: player.muted_until,
                                },
                                save,
                            ));
                            player.path.clear();
                            player.pending = None;
                            continue;
                        }
                    }
                }
                // A tram always runs.
                let running = player.riding || player.run;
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
                player.pos = step;
                moves.push(EntityMove {
                    id: player.id.0,
                    steps: vec![step],
                    pace: Pace::of_run(running),
                });
            }
        }
        if !handover_ids.is_empty() {
            let mut out = std::mem::take(&mut self.pending_out);
            for (id, req, save) in handover_ids {
                let name = self
                    .players
                    .get(&id)
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                if let Some(player) = self.players.remove(&id) {
                    self.by_conn.remove(&player.conn);
                }
                self.social_left(id, &name, &mut out);
                self.trade_gone(id, "The trade is off: they have left.", &mut out);
                self.talks.remove(&id);
                // Belt-and-suspenders: persist snapshot before handover travels.
                self.saves.push(save);
                if let Some(tx) = &self.handover_tx {
                    let _ = tx.try_send(req.clone());
                }
                self.handovers.push(req);
            }
            self.pending_out = out;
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
            p.exchange_open = false;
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
