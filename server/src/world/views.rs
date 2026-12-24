//! Part of `World`: views. Split from `mod.rs` with no change in behaviour.

use super::interest::{chebyshev, crowd_radius};
use super::*;
use shared::constants::{INTEREST_HYSTERESIS, INTEREST_RADIUS};
use shared::protocol::Stride;

impl World {
    /// Stages 6 and 8 for each recipient, in player-id order: update who it can see, then send what changed.
    ///
    /// `Visibility` (entered/left) goes first, then `Sync` with the moves of entities that were known before this
    /// tick and still are, plus the recipient's own move. An entity that enters is announced at its post-move
    /// position without a move; one that leaves is dropped without a move.
    pub(super) fn stage_views(&mut self, moves: Vec<EntityMove>, out: &mut Vec<Outbound>) {
        // Everyone in the world by id (players and NPCs share the id space) and where they stand, behind a grid so that
        // each player only looks at what is near.
        let seen = |id: u32, at: TileCoord, player: bool, when: Option<usize>| Seen {
            id,
            at,
            jumped: self.jumped.contains(&id),
            player,
            when,
        };
        let mut entities: Vec<Seen> = self
            .players
            .values()
            .map(|p| seen(p.id.0, p.pos, true, None))
            .chain((self.npcs.iter()).map(|(&id, n)| seen(id, n.pos, false, n.scene.when)))
            .collect();
        entities.sort_unstable_by_key(|e| e.id);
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
        // Who each player stops and starts seeing, decided from the world as it is now, in ascending id order.
        let mut near = Near::default();
        let mut changes: Vec<(Vec<u32>, Vec<EntityState>, i32)> =
            Vec::with_capacity(self.players.len());
        for (&id, player) in &self.players {
            grid.near(&entities, player.pos, &mut near);
            let there = |e: &Seen| e.when.is_none() || player.stage.shows(e.when);
            // In a crowd only the nearest are shown, and whoever is in their party.
            let radius = match self.cfg.crowd {
                None => player.crowd_radius,
                Some(most) => {
                    let distances: Vec<i64> = (near.iter().map(|i| &entities[i]))
                        .filter(|e| e.player && e.id != id.0)
                        .map(|e| chebyshev(player.pos, e.at))
                        .collect();
                    crowd_radius(player.crowd_radius, most, &distances)
                }
            };
            let lost_in_it = |e: &Seen, band: i32| {
                e.player
                    && radius < INTEREST_RADIUS
                    && chebyshev(player.pos, e.at) > i64::from(radius + band)
                    && !self.in_party_with(id, e.id)
            };
            let mut known = player.known.iter().copied().peekable();
            let mut seen = near.iter().map(|i| entities[i]).peekable();
            let (mut left, mut entered) = (Vec::new(), Vec::new());
            loop {
                let (k, s) = (known.peek().copied(), seen.peek().copied());
                let order = match (k, s) {
                    (None, None) => break,
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (Some(k), Some(s)) => k.cmp(&s.id),
                };
                match (order, k, s) {
                    // Known but not near any more, or gone, or on another plane.
                    (Ordering::Less, Some(k), _) => {
                        known.next();
                        left.push(k);
                    }
                    // Known and near: stays unless it jumped or is beyond the hysteresis band.
                    (Ordering::Equal, Some(k), Some(e)) => {
                        known.next();
                        seen.next();
                        if e.jumped
                            || !there(&e)
                            || lost_in_it(&e, INTEREST_HYSTERESIS)
                            || visibility_change(true, player.pos, e.at) == Change::Leave
                        {
                            left.push(k);
                        }
                    }
                    // Not known and near: enters if in range.
                    (_, _, Some(e)) => {
                        seen.next();
                        if e.id != id.0
                            && there(&e)
                            && !lost_in_it(&e, 0)
                            && visibility_change(false, player.pos, e.at) == Change::Enter
                        {
                            entered.push(self.entity_state(e.id, e.at));
                        }
                    }
                    _ => break,
                }
            }
            changes.push((left, entered, radius));
        }
        // Everyone who steers themself, and whether they have moved or turned since onlookers were told.
        let strides: Vec<(Stride, bool)> = self
            .players
            .values()
            .filter(|p| p.steering.free || p.steering.strode)
            .filter_map(|p| {
                let stride = Stride {
                    id: p.id.0,
                    to: p.spot()?,
                    facing: p.steering.facing,
                };
                Some((stride, p.steering.strode))
            })
            .collect();
        for ((_, player), (left, entered, radius)) in self.players.iter_mut().zip(changes) {
            player.crowd_radius = radius;
            let id = player.id;
            player.known.update(&left, &[]);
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
            player.known.update(&[], &entered_ids);
            let strides: Vec<Stride> = (strides.iter())
                .filter(|(s, new)| *new && player.known.contains(&s.id))
                .chain((strides.iter()).filter(|(s, new)| !new && entered_ids.contains(&s.id)))
                .map(|(s, _)| *s)
                .collect();
            if !strides.is_empty() {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Strides { tick, strides },
                });
            }
            if let Some(seq) = player.steering.heard.take() {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Steered { seq },
                });
            }
        }
        for (id, player) in &mut self.players {
            player.looks_sent.clone_from(&looks[&id.0].0);
            player.work_sent = working[&id.0].0;
            player.ride_sent = riding[&id.0].0;
            player.ride_announce = None;
            player.steering.strode = false;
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
