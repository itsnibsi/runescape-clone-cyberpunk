//! Part of `World`: input. Split from `mod.rs` with no change in behaviour.

use super::exchange::book::NewOffer;
use super::*;

impl World {
    /// Stage 1: apply joins, leaves and intents in arrival order.
    ///
    /// Each connection gets at most `max_intents_per_player_per_tick` messages handled; the rest are dropped. Only a
    /// player's latest valid order is kept, and a single pathfind per player runs afterwards.
    pub(super) fn stage_input(&mut self, inputs: Vec<WorldInput>, out: &mut Vec<Outbound>) {
        let mut handled: BTreeMap<ConnId, usize> = BTreeMap::new();
        let mut steered: BTreeMap<ConnId, usize> = BTreeMap::new();
        let mut orders: BTreeMap<PlayerId, Order> = BTreeMap::new();
        // Heard after the orders, so that a press sent with an attack has a target.
        let mut presses: BTreeMap<PlayerId, u32> = BTreeMap::new();
        for input in inputs {
            match input {
                WorldInput::Join(conn, profile) => self.join(conn, *profile, out),
                WorldInput::Leave(conn) => {
                    if let Some(id) = self.line_ended(conn, true, out) {
                        orders.remove(&id);
                        presses.remove(&id);
                    }
                }
                WorldInput::Lost(conn) => {
                    if let Some(id) = self.line_ended(conn, false, out) {
                        orders.remove(&id);
                        presses.remove(&id);
                    }
                }
                WorldInput::TakeOver(conn, key, rank, muted_until) => {
                    if let Some(id) = self.take_over(conn, &key, (rank, muted_until), out) {
                        // Asked for by whoever had it before.
                        orders.remove(&id);
                        presses.remove(&id);
                    }
                }
                WorldInput::Order(order) => {
                    if let Some(id) = self.order(order, out) {
                        orders.remove(&id);
                        presses.remove(&id);
                    }
                }
                WorldInput::Intent(
                    conn,
                    ClientMessage::Steer {
                        seq,
                        turn,
                        to,
                        facing,
                    },
                ) => {
                    let n = steered.entry(conn).or_insert(0);
                    *n += 1;
                    if *n <= steering::MAX_STEERS_PER_TICK
                        && let Some(id) = self.at_the_keys(conn)
                    {
                        self.steer(id, (seq, turn), to, facing, out);
                    }
                }
                WorldInput::Intent(conn, msg) => {
                    let n = handled.entry(conn).or_insert(0);
                    *n += 1;
                    if *n > self.cfg.max_intents_per_player_per_tick {
                        tracing::debug!(?conn, "intent over per-tick cap dropped");
                        continue;
                    }
                    let Some(id) = self.at_the_keys(conn) else {
                        continue;
                    };
                    if let ClientMessage::SetLayout { layout } = msg {
                        if layout.len() <= MAX_LAYOUT_BYTES
                            && let Some(player) = self.players.get_mut(&id)
                        {
                            player.layout = layout;
                        }
                    } else if let ClientMessage::Say { text } = msg {
                        if text.starts_with("::") {
                            self.command(id, &text, out);
                        } else if text.trim_start().starts_with('/') {
                            self.social(id, &text, out);
                        } else {
                            self.say(id, &text, out);
                        }
                    } else if let ClientMessage::MoveItem { from, to } = msg {
                        self.move_item(id, from, to);
                    } else if let ClientMessage::TradeRequest { entity } = msg {
                        self.trade_request(id, entity, out);
                    } else if let ClientMessage::TradeOffer { slot, item, amount } = msg {
                        self.trade_move(id, (slot, item, amount), false, out);
                    } else if let ClientMessage::TradeWithdraw { slot, item, amount } = msg {
                        self.trade_move(id, (slot, item, amount), true, out);
                    } else if let ClientMessage::TradeAccept { revision } = msg {
                        self.trade_accept(id, revision, out);
                    } else if matches!(msg, ClientMessage::TradeDecline) {
                        self.trade_decline(id, out);
                    } else if let ClientMessage::ExchangePlace {
                        slot,
                        buying,
                        item,
                        amount,
                        price,
                    } = msg
                    {
                        let new = NewOffer {
                            slot,
                            buying,
                            item,
                            price,
                            quantity: amount,
                        };
                        self.exchange_place(id, new, out);
                    } else if let ClientMessage::ExchangeCancel { slot } = msg {
                        self.exchange_cancel(id, slot, out);
                    } else if let ClientMessage::ExchangeCollect { slot } = msg {
                        self.exchange_collect(id, slot, out);
                    } else if let ClientMessage::ExchangeAsk { item } = msg {
                        self.exchange_ask(id, item, out);
                    } else if matches!(msg, ClientMessage::ExchangeClose) {
                        self.exchange_close(id);
                    } else if let ClientMessage::DropItem { slot } = msg {
                        self.drop_item(id, slot);
                    } else if let ClientMessage::Equip { slot } = msg {
                        self.equip(id, slot);
                    } else if let ClientMessage::Eat { slot } = msg {
                        self.eat(id, slot, out);
                    } else if let ClientMessage::UseCell { slot } = msg {
                        self.use_cell(id, slot, out);
                    } else if let ClientMessage::UseAbility { ability } = msg {
                        presses.insert(id, ability);
                    } else if let ClientMessage::SetAutoAbilities { abilities } = msg {
                        self.set_auto_abilities(id, abilities);
                    } else if let ClientMessage::Ride { stop } = msg {
                        if self.ride(id, stop, out) {
                            self.cancel_jump(id, out);
                        }
                    } else if matches!(msg, ClientMessage::Dodge) {
                        self.dodge(id);
                    } else if matches!(msg, ClientMessage::Parry) {
                        self.parry(id);
                    } else if matches!(msg, ClientMessage::SkipArrival) {
                        self.skip_arrival(id);
                    } else if let ClientMessage::SetCombatStyle { style } = msg {
                        self.set_combat_style(id, style);
                    } else if let ClientMessage::SetAutoRetaliate { on } = msg {
                        self.set_auto_retaliate(id, on);
                    } else if let ClientMessage::Unequip { slot } = msg {
                        self.unequip(id, slot, out);
                    } else if matches!(
                        msg,
                        ClientMessage::Deposit { .. }
                            | ClientMessage::DepositWorn { .. }
                            | ClientMessage::DepositAll { .. }
                            | ClientMessage::Withdraw { .. }
                            | ClientMessage::BankMove { .. }
                            | ClientMessage::BankClose
                            | ClientMessage::BankEquip { .. }
                    ) {
                        self.bank_intent(id, &msg, out);
                    } else if matches!(
                        msg,
                        ClientMessage::Buy { .. }
                            | ClientMessage::Sell { .. }
                            | ClientMessage::ShopClose
                    ) {
                        self.shop_intent(id, &msg, out);
                    } else if matches!(msg, ClientMessage::Make { .. } | ClientMessage::MakeClose) {
                        self.make_intent(id, &msg);
                    } else if matches!(
                        msg,
                        ClientMessage::DialogueContinue { .. }
                            | ClientMessage::DialogueChoose { .. }
                            | ClientMessage::DialogueClose
                    ) {
                        self.dialogue_intent(id, &msg);
                    } else if let ClientMessage::UseItem {
                        slot,
                        on: UseTarget::Slot(other),
                        ..
                    } = msg
                    {
                        self.use_on_slot(id, slot, other, out);
                    } else if let ClientMessage::SetRun { run } = msg {
                        // An order still waiting from earlier in this tick would overwrite the switch.
                        if let Some(order) = orders.get_mut(&id) {
                            order.set_run(run);
                        } else if let Some(player) = self.players.get_mut(&id) {
                            player.run = run;
                        }
                    } else if let Some(order) = self.order_for(id, &msg) {
                        orders.insert(id, order);
                    }
                }
            }
        }
        self.pathfinds_last_tick = 0;
        for (id, order) in orders {
            if self.is_riding(id) {
                self.ride_order(id, out);
            } else {
                // Walking off, or setting about something, calls a jump off.
                self.cancel_jump(id, out);
                self.obey(id, order, out);
            }
        }
        for (id, ability) in presses {
            self.press_ability(id, ability);
        }
    }

    /// Who `conn` is playing. Nobody, for a character left standing: a message still on its way from somebody put off
    /// must not walk it out of a fight.
    fn at_the_keys(&self, conn: ConnId) -> Option<PlayerId> {
        let id = *self.by_conn.get(&conn)?;
        let away = self.players.get(&id).is_some_and(|p| p.away.is_some());
        (!away).then_some(id)
    }

    pub(super) fn join(&mut self, conn: ConnId, profile: PlayerProfile, out: &mut Vec<Outbound>) {
        if self.by_conn.contains_key(&conn) {
            return;
        }
        // The claim on the name rules this out (`online.rs`); two of one character must never be, whatever fails there.
        if self
            .players
            .values()
            .any(|p| p.character_id == profile.character_id)
        {
            tracing::error!(
                character = profile.character_id,
                "already in the world: join refused"
            );
            return;
        }
        let id = PlayerId(self.next_player);
        self.next_player += 1;
        // A saved tile that is now blocked or off the loaded map must not strand the character.
        let vars: BTreeMap<u32, i32> = profile.vars.iter().copied().collect();
        let stage = self.stage_for(&vars);
        // Nobody begins in a place that is one group's.
        let saved = self.outside(profile.position);
        let pos = if stage
            .map
            .as_deref()
            .unwrap_or(&self.collision)
            .get(saved)
            .contains(CollisionFlags::BLOCKED)
        {
            tracing::warn!(character = profile.character_id, saved = ?profile.position, "saved position unusable; using spawn");
            self.cfg.spawn
        } else {
            saved
        };
        let arrival = profile.arrive.then(|| self.arrival()).flatten();
        let pos = arrival.as_ref().and_then(|a| a.start()).unwrap_or(pos);
        let mut skills = self.stats.start_xp_all();
        for (index, xp) in profile.skills {
            if let Some(held) = skills.get_mut(usize::from(index)) {
                // A damaged or hand-edited save cannot start a skill above the cap.
                *held = xp.min(shared::xp::MAX_XP);
            }
        }
        self.social_joined(id, &profile.name);
        self.players.insert(
            id,
            Player {
                id,
                conn,
                character_id: profile.character_id,
                name: profile.name,
                pos,
                path: VecDeque::new(),
                run: false,
                layout: profile.layout,
                known: interest::IdSet::default(),
                crowd_radius: shared::constants::INTEREST_RADIUS,
                stage,
                pending: None,
                chasing: None,
                busy: 0,
                steering: steering::Steering::default(),
                instant_move: false,
                god: false,
                played: 0,
                chat_ready: 0,
                world_ready: 0,
                whispered_by: None,
                ignored: profile.ignored.into_iter().collect(),
                inventory_dirty: !profile.inventory.is_empty(),
                inventory: Container::from_items(self.layout.inventory, &profile.inventory),
                ground_known: BTreeMap::new(),
                worn_dirty: !profile.worn.is_empty(),
                worn: Container::from_items(self.layout.equipment.slot_count(), &profile.worn),
                looks_sent: Vec::new(),
                bank: Container::from_items(self.layout.bank, &profile.bank),
                exchange_open: false,
                exchange_told: false,
                bank_open: false,
                bank_told_open: false,
                bank_dirty: false,
                shop: None,
                shop_told: None,
                station: None,
                station_told: None,
                vars,
                skills_dirty: skills != self.stats.start_xp_all(),
                vars_dirty: self.synced_vars().collect(),
                skills,
                work_sent: None,
                animating: None,
                creature: combat::Creature::default(),
                adrenaline: 0,
                last_ability: 0,
                adrenaline_sent: Some(0),
                queued: None,
                armed: None,
                auto: Vec::new(),
                queued_sent: Some((None, None)),
                cooldowns: BTreeMap::new(),
                waits_dirty: false,
                implants_dirty: !profile.implants.is_empty(),
                implants: Container::from_items(
                    self.layout.implants.slot_count(),
                    &profile.implants,
                ),
                charge: profile.charge.min(CHARGE_MAX),
                lost: profile.lost.clone(),
                lost_told: Vec::new(),
                known_stops: match &profile.known_stops {
                    Some(known) => known.iter().copied().collect(),
                    None => self.stops.iter().map(|s| s.object).collect(),
                },
                charge_sent: None,
                cache_dirty: profile.cache.is_some(),
                cache: profile.cache,
                riding: false,
                cart: false,
                ride_to: None,
                ride_taken: 0,
                ride_total: 0,
                ride_exit: 0,
                ride_announce: None,
                ride_shot: 0,
                ride_legs: VecDeque::new(),
                jump: None,
                ride_sent: false,
                away: None,
                rank: profile.rank,
                muted_until: profile.muted_until,
            },
        );
        self.start_health(id, &profile.pools);
        self.by_conn.insert(conn, id);
        if let Some(arrival) = arrival {
            self.board_cart(id, arrival);
        }
        self.greet(id, out);
        self.orders_greet(id);
    }

    /// The first things a client is told: who and where it is.
    pub(super) fn greet(&self, id: PlayerId, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let conn = player.conn;
        out.push(Outbound {
            conn,
            msg: ServerMessage::Welcome {
                player_id: id.0,
                tick: self.tick,
                position: player.pos,
            },
        });
        if !player.layout.is_empty() {
            out.push(Outbound {
                conn,
                msg: ServerMessage::Layout {
                    layout: player.layout.clone(),
                },
            });
        }
        self.tell_exhausted(id, out);
    }
}
