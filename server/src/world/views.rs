//! Part of `World`: views. Split from `mod.rs` with no change in behaviour.

use super::*;

impl World {
    /// Stages 6 and 8 for each recipient, in player-id order: update who it can see, then send what changed.
    ///
    /// `Visibility` (entered/left) goes first, then `Sync` with the moves of entities that were known before this
    /// tick and still are, plus the recipient's own move. An entity that enters is announced at its post-move
    /// position without a move; one that leaves is dropped without a move.
    pub(super) fn stage_views(&mut self, moves: Vec<EntityMove>, out: &mut Vec<Outbound>) {
        // Everyone in the world by id (players and NPCs share the id space) and where they stand, behind a grid so that
        // each player only looks at what is near.
        let mut entities: Vec<(u32, TileCoord)> = self
            .players
            .values()
            .map(|p| (p.id.0, p.pos))
            .chain(self.npcs.iter().map(|(&id, n)| (id, n.pos)))
            .collect();
        entities.sort_unstable_by_key(|e| e.0);
        let grid = EntityGrid::new(&entities);
        // What shows on each player now, and who differs from what onlookers were last told.
        let looks: BTreeMap<u32, (Vec<u32>, bool)> = self
            .players
            .values()
            .map(|p| {
                let now = self.looks_of(p);
                let changed = now != p.looks_sent;
                (p.id.0, (now, changed))
            })
            .collect();
        // The same for what each is working at.
        let working: BTreeMap<u32, (Option<TileCoord>, bool)> = self
            .players
            .values()
            .map(|p| {
                let now = p.animating;
                (p.id.0, (now, now != p.work_sent))
            })
            .collect();
        // And whether each is on a handcar.
        let riding: BTreeMap<u32, (bool, bool)> = self
            .players
            .values()
            .map(|p| (p.id.0, (p.riding, p.riding != p.ride_sent)))
            .collect();
        // The tram called by each who has just set off.
        let started: BTreeMap<u32, ServerMessage> = self
            .players
            .values()
            .filter(|p| p.riding && p.riding != p.ride_sent)
            .filter_map(|p| {
                let (at, ahead, to, steps) = p.ride_announce.clone()?;
                let entity = p.id.0;
                let msg = if p.cart {
                    ServerMessage::CartStarted {
                        entity,
                        at,
                        ahead,
                        to,
                        steps,
                        shot: p.ride_shot,
                    }
                } else {
                    ServerMessage::RideStarted {
                        entity,
                        at,
                        ahead,
                        to,
                        steps,
                    }
                };
                Some((p.id.0, msg))
            })
            .collect();
        // Ids whose look, work or ride differs from what onlookers were last told, in id order.
        let looks_changed: Vec<u32> = looks
            .iter()
            .filter(|(_, v)| v.1)
            .map(|(&id, _)| id)
            .collect();
        let work_changed: Vec<u32> = working
            .iter()
            .filter(|(_, v)| v.1)
            .map(|(&id, _)| id)
            .collect();
        let ride_changed: Vec<u32> = riding
            .iter()
            .filter(|(_, v)| v.1)
            .map(|(&id, _)| id)
            .collect();
        let tick = self.tick;
        // The NPCs that are only there at some stage, and under which condition.
        let sometimes: BTreeMap<u32, Option<usize>> = self
            .npcs
            .iter()
            .filter(|(_, n)| n.scene.when.is_some())
            .map(|(&id, n)| (id, n.scene.when))
            .collect();
        // Who each player stops and starts seeing, decided from the world as it is now, in ascending id order.
        let mut near = Vec::new();
        let mut changes: Vec<(Vec<u32>, Vec<EntityState>)> = Vec::with_capacity(self.players.len());
        for (&id, player) in &self.players {
            grid.near(player.pos, &mut near);
            let there = |id: u32| {
                sometimes
                    .get(&id)
                    .is_none_or(|&when| player.stage.shows(when))
            };
            let mut known = player.known.iter().copied().peekable();
            let mut seen = near.iter().map(|&i| entities[i as usize]).peekable();
            let (mut left, mut entered) = (Vec::new(), Vec::new());
            loop {
                let (k, s) = (known.peek().copied(), seen.peek().copied());
                let order = match (k, s) {
                    (None, None) => break,
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (Some(k), Some((s, _))) => k.cmp(&s),
                };
                match (order, k, s) {
                    // Known but not near any more, or gone, or on another plane.
                    (Ordering::Less, Some(k), _) => {
                        known.next();
                        left.push(k);
                    }
                    // Known and near: stays unless it jumped or is beyond the hysteresis band.
                    (Ordering::Equal, Some(k), Some((_, pos))) => {
                        known.next();
                        seen.next();
                        if self.jumped.contains(&k)
                            || !there(k)
                            || visibility_change(true, player.pos, pos) == Change::Leave
                        {
                            left.push(k);
                        }
                    }
                    // Not known and near: enters if in range.
                    (_, _, Some((other, pos))) => {
                        seen.next();
                        if other != id.0
                            && there(other)
                            && visibility_change(false, player.pos, pos) == Change::Enter
                        {
                            entered.push(self.entity_state(other, pos));
                        }
                    }
                    _ => break,
                }
            }
            changes.push((left, entered));
        }
        for ((_, player), (left, entered)) in self.players.iter_mut().zip(changes) {
            let id = player.id;
            for gone in &left {
                player.known.remove(gone);
            }
            let seen_before = &player.known;
            // Someone arriving is described if they wear anything; someone already here when it changes.
            let arrived = entered.iter().map(|e| e.id).filter(|id| {
                let worn = looks.get(id);
                worn.is_some_and(|(worn, _)| !worn.is_empty())
            });
            let changed = looks_changed
                .iter()
                .copied()
                .filter(|id| seen_before.contains(id));
            let dressed: Vec<Outbound> = arrived
                .chain(changed)
                .map(|entity| Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Appearance {
                        entity,
                        worn: looks[&entity].0.clone(),
                    },
                })
                .collect();
            let busy = entered.iter().map(|e| e.id);
            let busy = busy.filter(|id| working.get(id).is_some_and(|w| w.0.is_some()));
            // Their own, and those of whoever they already saw, when it changes.
            let switched = work_changed
                .iter()
                .copied()
                .filter(|e| seen_before.contains(e))
                .chain(work_changed.binary_search(&id.0).ok().map(|_| id.0));
            let busy: Vec<u32> = busy.chain(switched).collect();
            let on_cars: Vec<Outbound> = entered
                .iter()
                .map(|e| e.id)
                .filter(|id| riding.get(id).is_some_and(|r| r.0))
                .chain(
                    ride_changed
                        .iter()
                        .copied()
                        .filter(|e| seen_before.contains(e))
                        .chain(ride_changed.binary_search(&id.0).ok().map(|_| id.0)),
                )
                .map(|entity| Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Riding {
                        entity,
                        on: riding[&entity].0,
                    },
                })
                .collect();
            let entered_ids: Vec<u32> = entered.iter().map(|e| e.id).collect();
            if !entered.is_empty() || !left.is_empty() {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Visibility {
                        tick,
                        entered,
                        left,
                    },
                });
            }
            out.extend(dressed);
            let calls = started
                .iter()
                .filter(|(e, _)| seen_before.contains(e))
                .map(|(_, msg)| msg)
                .chain(started.get(&id.0));
            out.extend(calls.map(|msg| Outbound {
                conn: player.conn,
                msg: msg.clone(),
            }));
            out.extend(on_cars);
            out.extend(busy.into_iter().map(|entity| Outbound {
                conn: player.conn,
                msg: ServerMessage::Working {
                    entity,
                    at: working[&entity].0,
                },
            }));
            let visible: Vec<EntityMove> = moves
                .iter()
                .filter(|m| m.id == id.0 || seen_before.contains(&m.id))
                .cloned()
                .collect();
            if !visible.is_empty() {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Sync {
                        tick,
                        moves: visible,
                    },
                });
            }
            player.known.extend(entered_ids);
            if player.sent_energy != Some(player.run_energy) {
                player.sent_energy = Some(player.run_energy);
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::RunEnergy {
                        energy: player.run_energy,
                    },
                });
            }
        }
        for (id, player) in &mut self.players {
            player.looks_sent.clone_from(&looks[&id.0].0);
            player.work_sent = working[&id.0].0;
            player.ride_sent = riding[&id.0].0;
            player.ride_announce = None;
        }
        self.jumped.clear();
    }

    /// How `other` (a player or creature id) at `position` is announced to someone who starts seeing it.
    pub(super) fn entity_state(&self, other: u32, position: TileCoord) -> EntityState {
        let kind = match self.players.get(&PlayerId(other)) {
            Some(p) => EntityKind::Player {
                name: p.name.clone(),
            },
            None => EntityKind::Npc {
                npc: self.npcs.get(&other).map_or(0, |n| n.scene.npc),
            },
        };
        EntityState {
            id: other,
            position,
            kind,
        }
    }
}
