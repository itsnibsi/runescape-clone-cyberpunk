//! Conversations: running a script handler for a player and carrying out what it asks.

use super::items::tell;
use super::npc::LINGER_BEATS;
use super::player::{Player, PlayerId};
use super::runs::count;
use super::scene::ObjectKey;
use super::{Outbound, World, save_of};
use crate::persist::AuditEntry;
use crate::script::{Answer, Held, Request, Script, ScriptEntity, ScriptHost, ScriptObject, Step};
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::inventory::Container;
use shared::protocol::{ClientMessage, DialogueOption, ServerMessage};

/// Requests a script may make before it must wait for the player. Each resume has a fresh budget, so without this a
/// script could keep the tick for ever by asking.
pub(super) const MAX_REQUESTS: usize = 100;

/// How many scripts one tick may resume before the rest wait for the next (ADR 0032). A count and not a time, so that
/// the same world does the same thing on any machine.
pub(super) const SCRIPT_BUDGET: u32 = 500;

// The locked options of one choice are the bits of a `u8`.
const _: () = assert!(crate::script::MAX_OPTIONS <= 8);

/// What the player has been shown and must answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waiting {
    Line,
    /// Paused by `wait_ticks`; the script goes on at tick `wake` (see `Talk::wake`).
    Ticks,
    /// This many choices, of which those whose bit is set in `locked` (bit 0 is the first) cannot be chosen.
    Choice {
        count: usize,
        locked: u8,
    },
}

#[derive(Debug)]
pub(super) struct Talk {
    /// Entity id of who speaks: the NPC, or for an object's script the player.
    pub(super) npc: u32,
    script: Script,
    seq: u16,
    waiting: Waiting,
    /// The tick a `Waiting::Ticks` script goes on at.
    wake: u64,
    /// Arrived this tick; the script reads it in stage 2.
    answer: Option<Answer>,
}

impl Talk {
    pub(super) fn digest(&self) -> [u64; 3] {
        let waiting = match self.waiting {
            Waiting::Line => 0,
            Waiting::Ticks => (1 << 40) | (self.wake & 0xFFFF_FFFF),
            Waiting::Choice { count, locked } => count as u64 | u64::from(locked) << 8,
        };
        [u64::from(self.npc), u64::from(self.seq), waiting]
    }
}

impl World {
    /// Replace the scripts. Conversations under way belong to the old ones and end.
    pub fn set_scripts(&mut self, scripts: ScriptHost) {
        // The old scripts' conversations end without an interrupt: the handler would be a different script's.
        for id in std::mem::take(&mut self.talks).into_keys() {
            self.talks_closed.push(id);
        }
        // Scripts that leave a formula unbound (the shipped ones never do) leave the engine without that answer.
        for name in scripts.unbound_formulas() {
            tracing::debug!(formula = name, "no script binds this formula");
        }
        // A run belongs to the old scripts' VM too.
        self.runs.clear();
        self.raised.clear();
        for player in self.players.values_mut() {
            player.animating = None;
        }
        self.scripts = Some(scripts);
        self.script_revision += 1;
        self.arm_timers();
    }

    /// Install scripts without disturbing the world's dice (loading starts timers, which roll), for test worlds that
    /// get their rules from scripts but must replay the numbers they always had. A scene's combat style variable is
    /// moved to the id the scripts name it by, `style`.
    pub fn set_scripts_quietly(&mut self, scripts: ScriptHost, style: Option<u32>) {
        let dice = self.rng;
        self.set_scripts(scripts);
        self.rng = dice;
        if let (Some(old), Some(new)) = (self.combat_style, style)
            && let Some(info) = self.var_info.remove(&old)
        {
            self.var_info.insert(new, info);
            self.combat_style = Some(new);
        }
    }

    /// Which set of scripts is running: 1 for the first, one more at each swap.
    pub fn script_revision(&self) -> u32 {
        self.script_revision
    }

    /// What each script resume cost since the last call, in interrupts (see `ScriptHost::take_costs`).
    pub fn take_script_costs(&self) -> Vec<u64> {
        self.scripts
            .as_ref()
            .map(ScriptHost::take_costs)
            .unwrap_or_default()
    }

    /// Set how many scripts a tick may resume; one always runs.
    pub fn set_script_budget(&mut self, budget: u32) {
        self.script_budget = budget;
    }

    /// How many events were dropped for being too far down a chain of runs answering each other.
    pub fn script_chain_dropped(&self) -> u64 {
        self.chain_dropped
    }

    /// How many script resumes were put off to a later tick, since the world began.
    pub fn script_deferred(&self) -> u64 {
        self.script_deferred
    }

    /// Whether this tick has resumed its share of scripts. The first resume of a tick is never refused, so that even a
    /// budget of none lets one script a tick through.
    pub(super) fn script_over_budget(&self) -> bool {
        self.script_runs > 0 && self.script_runs >= self.script_budget
    }

    /// Whether `::reload` was used since the last call.
    pub fn take_reload_request(&mut self) -> bool {
        std::mem::take(&mut self.reload_wanted)
    }

    /// Scripts have been reread. Broken ones are reported and the old keep running.
    pub fn reload(&mut self, loaded: Result<ScriptHost, Vec<String>>) {
        match loaded {
            Ok(scripts) => {
                // Never swap code under a conversation: its coroutine belongs to the old scripts.
                if self.talks.is_empty() {
                    self.set_scripts(scripts);
                    tracing::info!("scripts reloaded");
                    self.notices.push("Scripts reloaded.".into());
                } else {
                    if self.pending_scripts.is_none() {
                        self.notices
                            .push("Scripts reload when open conversations end.".into());
                    }
                    self.pending_scripts = Some(scripts);
                }
            }
            Err(errors) => {
                for error in &errors {
                    tracing::error!("{error}");
                }
                let first = errors.first().map_or("unknown problem", String::as_str);
                self.notices.push(format!("Scripts not reloaded: {first}"));
            }
        }
    }

    /// Swap in scripts that were held back for a conversation, once none is open.
    pub(super) fn apply_pending_scripts(&mut self) {
        if self.talks.is_empty()
            && let Some(scripts) = self.pending_scripts.take()
        {
            self.set_scripts(scripts);
            tracing::info!("scripts reloaded");
            self.notices.push("Scripts reloaded.".into());
        }
    }

    pub(super) fn send_notices(&mut self, out: &mut Vec<Outbound>) {
        for text in std::mem::take(&mut self.notices) {
            for player in self.players.values() {
                tell(player, text.clone(), out);
            }
        }
    }

    /// Whether a script answers this option of the NPC with entity id `npc`.
    pub(super) fn scripted(&self, npc: u32, option: &str) -> bool {
        let kind = self.npcs.get(&npc).map(|n| n.scene.npc);
        kind.zip(self.scripts.as_ref())
            .is_some_and(|(kind, scripts)| scripts.handles(kind, option))
    }

    pub(super) fn start_talk(
        &mut self,
        id: PlayerId,
        npc: u32,
        option: &str,
        out: &mut Vec<Outbound>,
    ) {
        let (Some(player), Some(them), Some(scripts)) = (
            self.players.get(&id),
            self.npcs.get(&npc),
            self.scripts.as_ref(),
        ) else {
            return;
        };
        let Some(script) = scripts.start(them.scene.npc, npc, option, &script_player(id, player))
        else {
            return;
        };
        let talk = Talk {
            npc,
            script,
            seq: 0,
            waiting: Waiting::Line,
            wake: 0,
            answer: None,
        };
        self.run_talk(id, talk, Answer::Go, out);
    }

    /// Run the script for an option of a placed object, which the player has reached. Lines it says are the player's.
    pub(super) fn start_object_script(
        &mut self,
        id: PlayerId,
        key: ObjectKey,
        option: &str,
        out: &mut Vec<Outbound>,
    ) {
        let (Some(player), Some(object), Some(scripts)) = (
            self.players.get(&id),
            self.object_for(id, key),
            self.scripts.as_ref(),
        ) else {
            return;
        };
        let placed = ScriptObject {
            x: key.1,
            y: key.2,
            level: key.3,
            rot: object.rot,
            width: object.footprint.width,
            length: object.footprint.length,
        };
        let Some(script) = scripts.start_object(key.0, option, &script_player(id, player), &placed)
        else {
            return;
        };
        let talk = Talk {
            npc: id.0,
            script,
            seq: 0,
            waiting: Waiting::Line,
            wake: 0,
            answer: None,
        };
        self.run_talk(id, talk, Answer::Go, out);
    }

    /// End a conversation the player did not close themselves, and say why to the `interrupt` handler (`reason`:
    /// `moved`, `started`, `closed`).
    pub(super) fn end_talk(&mut self, id: PlayerId, reason: &'static str) {
        if let Some(talk) = self.talks.remove(&id) {
            self.talks_closed.push(id);
            self.interrupted
                .push((id, talk.script.key().to_string(), reason));
        }
    }

    /// Run the `interrupt` handler for each script the world ended since the last call. A handler may not wait or
    /// ask: it answers what happened and ends.
    pub(super) fn run_interrupts(&mut self, out: &mut Vec<Outbound>) {
        for (id, key, reason) in std::mem::take(&mut self.interrupted) {
            self.run_interrupt_for(id.0, &key, reason, out);
        }
    }

    pub(super) fn close_talks(&mut self, out: &mut Vec<Outbound>) {
        for id in std::mem::take(&mut self.talks_closed) {
            if let Some(player) = self.players.get(&id) {
                out.push(closed(player));
            }
        }
    }

    /// Stage 1. Only the first answer that fits what was shown counts.
    pub(super) fn dialogue_intent(&mut self, id: PlayerId, msg: &ClientMessage) {
        if *msg == ClientMessage::DialogueClose {
            if let Some(talk) = self.talks.remove(&id) {
                self.interrupted
                    .push((id, talk.script.key().to_string(), "closed"));
            }
            return;
        }
        let Some(talk) = self.talks.get_mut(&id) else {
            return;
        };
        let answer = match (msg, talk.waiting) {
            (&ClientMessage::DialogueContinue { seq }, Waiting::Line) if seq == talk.seq => {
                Answer::Go
            }
            (&ClientMessage::DialogueChoose { seq, option }, Waiting::Choice { count, locked })
                if seq == talk.seq && usize::from(option) < count && locked >> option & 1 == 0 =>
            {
                Answer::Choice(option)
            }
            _ => return,
        };
        talk.answer.get_or_insert(answer);
    }

    /// Stage 2, in player-id order: whoever is being talked to stays, and answered scripts go on.
    pub(super) fn stage_dialogue(&mut self, out: &mut Vec<Outbound>) {
        for talk in self.talks.values() {
            if let Some(npc) = self.npcs.get_mut(&talk.npc) {
                npc.linger = LINGER_BEATS * TICKS_PER_BEAT;
            }
        }
        let tick = self.tick;
        let answered: Vec<PlayerId> = self
            .talks
            .iter()
            .filter(|(_, talk)| {
                talk.answer.is_some() || (talk.waiting == Waiting::Ticks && talk.wake <= tick)
            })
            .map(|(&id, _)| id)
            .collect();
        let mut deferred = 0u64;
        for id in answered {
            // Left where it is: its answer or wake time is still due, so it goes first next tick.
            if self.script_over_budget() {
                deferred += 1;
                continue;
            }
            if let Some(mut talk) = self.talks.remove(&id) {
                let answer = talk.answer.take().unwrap_or(Answer::Go);
                self.script_runs += 1;
                self.run_talk(id, talk, answer, out);
            }
        }
        self.note_deferred(deferred);
    }

    /// Run a script until it shows the player something, keeping it, or ends.
    fn run_talk(
        &mut self,
        id: PlayerId,
        mut talk: Talk,
        mut answer: Answer,
        out: &mut Vec<Outbound>,
    ) {
        if let Some(npc) = self.npcs.get_mut(&talk.npc) {
            npc.linger = LINGER_BEATS * TICKS_PER_BEAT;
        }
        let mut failure = Some("asked for too much without waiting".to_string());
        for _ in 0..MAX_REQUESTS {
            let Some(scripts) = self.scripts.as_ref() else {
                return;
            };
            let request = match scripts.resume(&mut talk.script, answer) {
                Step::Ask(request) => request,
                Step::Finished => {
                    failure = None;
                    break;
                }
                Step::Failed(why) => {
                    failure = Some(why);
                    break;
                }
            };
            answer = match request {
                Request::Say(text) => {
                    return self.show(id, talk, Waiting::Line, out, |speaker, seq| {
                        ServerMessage::DialogueSay { speaker, seq, text }
                    });
                }
                Request::Options(options) => {
                    let locked = (0..options.len())
                        .filter(|&i| options[i].locked.is_some())
                        .fold(0u8, |mask, i| mask | 1 << i);
                    let waiting = Waiting::Choice {
                        count: options.len(),
                        locked,
                    };
                    return self.show(id, talk, waiting, out, |speaker, seq| {
                        ServerMessage::DialogueChoices {
                            speaker,
                            seq,
                            options: options
                                .into_iter()
                                .map(|c| DialogueOption {
                                    text: c.text,
                                    locked: c.locked,
                                })
                                .collect(),
                        }
                    });
                }
                Request::Wait(ticks) => {
                    talk.waiting = Waiting::Ticks;
                    talk.wake = self.tick + u64::from(ticks);
                    self.talks.insert(id, talk);
                    return;
                }
                Request::Relocate => {
                    failure = Some("relocate only works in an NPC timer".into());
                    break;
                }
                // Asked without a key: the shop of whoever is being talked to.
                Request::OpenShop(None) => {
                    let kept = self.npcs.get(&talk.npc).and_then(|n| n.scene.life.shop);
                    Answer::Yes(kept.is_some_and(|shop| self.open_shop(id, shop)))
                }
                other => match self.simple_request(id, other, out) {
                    Some(answer) => answer,
                    None => {
                        failure = Some("that request is not for a conversation".into());
                        break;
                    }
                },
            };
        }
        if let Some(why) = failure {
            tracing::error!(npc = talk.npc, "script ended: {why}");
        }
        if let Some(player) = self.players.get(&id) {
            out.push(closed(player));
        }
    }

    /// The requests that are answered at once, whoever runs the script. `None` for those that show, wait or belong
    /// elsewhere.
    pub(super) fn simple_request(
        &mut self,
        id: PlayerId,
        request: Request,
        out: &mut Vec<Outbound>,
    ) -> Option<Answer> {
        let request = match self.entity_request(id.0, request) {
            Ok(answer) => return Some(answer),
            Err(request) => request,
        };
        Some(match request {
            Request::AddXp { stat, amount } => {
                self.add_xp(id, stat, amount, out);
                Answer::Go
            }
            Request::Message(text) => {
                if let Some(player) = self.players.get(&id) {
                    tell(player, text, out);
                }
                Answer::Go
            }
            Request::Has { item, count, held } => Answer::Yes(
                self.players
                    .get(&id)
                    .is_some_and(|p| count_in(row(p, held), item) >= u64::from(count)),
            ),
            Request::Owns(item) => Answer::Yes(self.owns(id, item)),
            Request::Room(item) => Answer::Yes(self.has_room(id, item)),
            Request::Tool(item) => Answer::Yes(self.in_hand(id, item)),
            Request::Trade { price, currency } => Answer::Word(self.trade(id, price, currency)?),
            Request::DropPack(ticks) => Answer::Yes(self.drop_pack(id, ticks)?),
            Request::Bill { amount, currency } => {
                Answer::Number(count(self.bill(id, amount, currency)?))
            }
            Request::OpenDepartures => Answer::Yes(self.open_departures(id, out)),
            Request::OpenBank => {
                self.open_bank(id);
                Answer::Go
            }
            Request::OpenExchange => Answer::Yes(self.open_exchange(id, out)),
            Request::EnterInstance(key) => Answer::Word(self.enter_instance(id, &key, out)),
            Request::LeaveInstance => Answer::Yes(self.leave_instance(id, out)),
            Request::OpenShop(shop) => {
                Answer::Yes(shop.is_some_and(|shop| self.open_shop(id, shop)))
            }
            Request::Exchange { take, give, held } => {
                Answer::Yes(self.exchange(id, held, &take, &give))
            }
            Request::Fits { take, give, held } => {
                Answer::Yes(self.exchanged(id, held, &take, &give).is_some())
            }
            Request::Var { var, default } => Answer::Number(self.var(id, var, default)),
            Request::SetVar {
                var,
                value,
                default,
            } => {
                self.set_var(id, var, value, default);
                Answer::Go
            }
            Request::Level(skill) => Answer::Number(i32::from(self.level(id, skill))),
            Request::FitImplant(item) => Answer::Yes(self.fit_implant(id, item)),
            Request::RemoveImplant(item) => Answer::Yes(self.remove_implant(id, item)),
            Request::Recharge => Answer::Yes(self.recharge(id)),
            Request::Charge => {
                Answer::Number(self.players.get(&id).map_or(0, |p| i32::from(p.charge)))
            }
            Request::MoveTo { x, y, level } => {
                Answer::Yes(self.move_by_script(id, TileCoord::new(x, y, level), out))
            }
            Request::Say(_)
            | Request::Options(_)
            | Request::Wait(_)
            | Request::Animate
            | Request::Exhaust(_)
            | Request::Exhausted
            | Request::Relocate
            | Request::Hp(_)
            | Request::MaxHp(_)
            | Request::Heal { .. }
            | Request::Strike { .. }
            | Request::CombatStat { .. }
            | Request::TakeSure
            | Request::Guard { .. }
            | Request::Noise(_)
            | Request::Mark { .. }
            | Request::OnMark(_)
            | Request::Near { .. }
            | Request::Marked(_)
            | Request::GoFor(_)
            | Request::CallIn { .. }
            | Request::Sure(_)
            | Request::TakeShot { .. }
            | Request::AbilityStat { .. }
            | Request::Afflict { .. }
            | Request::Random { .. } => return None,
        })
    }

    fn show(
        &mut self,
        id: PlayerId,
        mut talk: Talk,
        waiting: Waiting,
        out: &mut Vec<Outbound>,
        message: impl FnOnce(u32, u16) -> ServerMessage,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        self.next_line = self.next_line.wrapping_add(1);
        talk.seq = self.next_line;
        talk.waiting = waiting;
        out.push(Outbound {
            conn: player.conn,
            msg: message(talk.npc, talk.seq),
        });
        self.talks.insert(id, talk);
    }

    fn owns(&self, id: PlayerId, item: u32) -> bool {
        let Some(p) = self.players.get(&id) else {
            return false;
        };
        let slots = [&p.inventory, &p.worn, &p.bank].map(Container::items);
        slots.iter().flatten().any(|s| s.item == item)
            || p.lost.iter().any(|s| s.item == item)
            || p.cache
                .as_ref()
                .is_some_and(|c| c.items.iter().any(|s| s.item == item))
    }

    /// Whether the pack can take one more of this item.
    fn has_room(&self, id: PlayerId, item: u32) -> bool {
        let stackable = self.item_info.get(&item).is_some_and(|i| i.stackable);
        self.players
            .get(&id)
            .is_some_and(|p| p.inventory.clone().add(item, 1, stackable))
    }

    /// Whether the item is carried or worn.
    fn in_hand(&self, id: PlayerId, item: u32) -> bool {
        let Some(p) = self.players.get(&id) else {
            return false;
        };
        let held = [&p.inventory, &p.worn].map(Container::items);
        held.iter().flatten().any(|s| s.item == item)
    }

    /// The row an exchange would leave, if it can happen at all.
    fn exchanged(
        &self,
        id: PlayerId,
        held: Held,
        take: &[(u32, u32)],
        give: &[(u32, u32)],
    ) -> Option<Container> {
        // The bank is one stack for each kind of thing (content is refused otherwise).
        let stacks_all = held == Held::Bank;
        let mut inventory = row(self.players.get(&id)?, held).clone();
        for &(item, count) in take {
            if count_in(&inventory, item) < u64::from(count) {
                return None;
            }
            let mut left = count;
            for slot in inventory.items() {
                if slot.item == item && left > 0 {
                    left -= inventory.remove(usize::from(slot.slot), left);
                }
            }
        }
        for &(item, count) in give {
            let stackable = stacks_all || self.item_info.get(&item).is_some_and(|i| i.stackable);
            if !inventory.add(item, count, stackable) {
                return None;
            }
        }
        Some(inventory)
    }

    /// Take and give for a script: all of it, or nothing. It is saved at once; in a work run, when the run next waits
    /// or ends, so that the items, the XP and the vars of a turn are saved together.
    fn exchange(
        &mut self,
        id: PlayerId,
        held: Held,
        take: &[(u32, u32)],
        give: &[(u32, u32)],
    ) -> bool {
        let Some(after) = self.exchanged(id, held, take, give) else {
            return false;
        };
        if take.is_empty() && give.is_empty() {
            return true;
        }
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        *row_mut(player, held) = after;
        match held {
            Held::Bank => player.bank_dirty = true,
            _ => player.inventory_dirty = true,
        }
        let (tick, character_id) = (self.tick, Some(player.character_id));
        let reason = self.turn.as_ref().map_or("script", |turn| turn.reason);
        let taken = take.iter().map(|&(item, n)| (item, -i64::from(n)));
        let given = give.iter().map(|&(item, n)| (item, i64::from(n)));
        let entries = taken.chain(given).map(|(item, count)| AuditEntry {
            tick,
            character_id,
            item,
            count,
            reason,
        });
        if let Some(turn) = self.turn.as_mut() {
            turn.audit.extend(entries);
        } else {
            let mut save = save_of(player);
            save.audit.extend(entries);
            self.saves.push(save);
        }
        true
    }
}

fn script_player(id: PlayerId, player: &Player) -> ScriptEntity {
    ScriptEntity {
        id: id.0,
        def: None,
        name: player.name.clone(),
        x: player.pos.x,
        y: player.pos.y,
        level: player.pos.real().plane,
    }
}

/// A row of slots a script names.
fn row(player: &Player, held: Held) -> &Container {
    match held {
        Held::Inventory => &player.inventory,
        Held::Bank => &player.bank,
        Held::Equipment => &player.worn,
        Held::Implants => &player.implants,
    }
}

fn row_mut(player: &mut Player, held: Held) -> &mut Container {
    match held {
        Held::Inventory => &mut player.inventory,
        Held::Bank => &mut player.bank,
        Held::Equipment => &mut player.worn,
        Held::Implants => &mut player.implants,
    }
}

fn count_in(inventory: &Container, item: u32) -> u64 {
    let slots = inventory.items();
    let of_it = slots.iter().filter(|s| s.item == item);
    of_it.map(|s| u64::from(s.count)).sum()
}

fn closed(player: &Player) -> Outbound {
    Outbound {
        conn: player.conn,
        msg: ServerMessage::DialogueClosed,
    }
}
