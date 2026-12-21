//! The world: a pure, synchronous, deterministic state machine. See `docs/tech/tick-order.md`.
//!
//! No sockets, no tokio, no wall clock. The network layer turns messages into [`WorldInput`]s, calls
//! [`World::tick`] once per 600 ms and routes the returned [`Outbound`] messages.

mod abilities;
#[cfg(test)]
mod ability_tests;
#[cfg(test)]
mod aggression_tests;
mod arrival;
#[cfg(test)]
mod arrival_tests;
mod bank;
#[cfg(test)]
mod bank_tests;
#[cfg(test)]
mod bridge_tests;
mod cache;
#[cfg(test)]
mod cache_tests;
mod chat;
#[cfg(test)]
mod chat_tests;
#[cfg(test)]
mod climb_tests;
pub mod clock;
mod combat;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod command_tests;
#[cfg(test)]
mod conservation_tests;
mod crowd;
pub mod demo;
mod devplay;
#[cfg(test)]
mod devplay_tests;
mod devtools;
#[cfg(test)]
mod devtools_tests;
mod dialogue;
#[cfg(test)]
mod dialogue_tests;
#[cfg(test)]
mod energy_tests;
mod equipment;
#[cfg(test)]
mod equipment_tests;
#[cfg(test)]
mod facing_tests;
#[cfg(test)]
mod gather_tests;
#[cfg(test)]
mod implant_tests;
mod implants;
mod inspect;
pub mod interaction;
pub mod interest;
mod items;
#[cfg(test)]
mod items_tests;
#[cfg(test)]
mod jump_tests;
#[cfg(test)]
mod make_tests;
pub mod npc;
#[cfg(test)]
mod npc_tests;
pub mod player;
#[cfg(test)]
mod quest_tests;
#[cfg(test)]
mod ranged_tests;
mod ride;
#[cfg(test)]
mod ride_tests;
pub mod scene;
mod shop;
#[cfg(test)]
mod shop_tests;
mod skills;
#[cfg(test)]
mod skills_tests;
pub use crowd::GatherSpot;
mod spawn;
#[cfg(test)]
mod spawn_tests;
#[cfg(test)]
mod street_tests;
#[cfg(test)]
mod teleport_tests;
mod timers;
#[cfg(test)]
mod timers_tests;
#[cfg(test)]
mod timing_tests;
mod vars;
#[cfg(test)]
mod vars_tests;

use crate::persist::AuditEntry;
use crate::persist::SaveRequest;
use crate::persist::snapshot::CharacterSnapshot;
use crate::script::ScriptHost;
use interaction::{Order, Target};
use interest::{Change, EntityGrid, visibility_change};
use npc::{Npc, Rng};
use player::{ConnId, Jump, Player, PlayerId, PlayerProfile};
use scene::{ObjectKey, Scene, SceneNpc, SceneObject};
use shared::collision::{CollisionFlags, CollisionMap};
use shared::constants::{
    MAX_LAYOUT_BYTES, RUN_DRAIN_PER_BEAT, RUN_ENERGY_MAX, RUN_REGEN_PER_BEAT, TICKS_PER_BEAT,
    cart_step_ticks, ride_step_ticks, step_ticks,
};
use shared::content::AbilityDef;
use shared::coords::TileCoord;
use shared::equipment::GearSlot;
use shared::implant::{CHARGE_MAX, ImplantSlot};
use shared::inventory::{BANK_SLOTS, Container, INVENTORY_SLOTS, SlotItem};
use shared::numeric::sat_u32;
use shared::protocol::{
    ClientMessage, EntityKind, EntityMove, EntityState, ServerMessage, UseTarget,
};
use shared::skills::Skill;
use skills::Task;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Default cap on client messages handled per player per tick; the rest are dropped.
pub const DEFAULT_MAX_INTENTS_PER_TICK: usize = 4;

pub struct WorldConfig {
    pub spawn: TileCoord,
    /// Where a player who is knocked out may wake: the nearest of these, else the spawn.
    pub clinics: Vec<TileCoord>,
    /// Tile rectangles with a rule (`shared::zones`).
    pub zones: Vec<shared::zones::Zone>,
    pub max_intents_per_player_per_tick: usize,
    /// Every player is autosaved once per this many ticks, staggered by connection id. 0 disables autosave.
    pub autosave_ticks: u64,
    /// Seeds the world's randomness: the same seed and inputs give the same world.
    pub seed: u64,
    /// Allows `::` commands. Only ever set for a developer's own server.
    pub dev: bool,
    /// Where `::mark` keeps developer bookmarks (a dev server only); `None` keeps them in memory.
    pub marks_file: Option<std::path::PathBuf>,
}

/// Autosave interval from docs/design/persistence.md (60 s).
pub const DEFAULT_AUTOSAVE_TICKS: u64 = 100 * TICKS_PER_BEAT;
/// The longest notice of a jump (a minute); asking for more is shortened to it.
const MAX_JUMP_TICKS: u32 = 600;

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            spawn: TileCoord::new(32, 32, 0),
            clinics: Vec::new(),
            zones: Vec::new(),
            max_intents_per_player_per_tick: DEFAULT_MAX_INTENTS_PER_TICK,
            autosave_ticks: DEFAULT_AUTOSAVE_TICKS,
            seed: 1,
            dev: false,
            marks_file: None,
        }
    }
}

/// One entry of a tick's input queue, in arrival order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WorldInput {
    Join(ConnId, Box<PlayerProfile>),
    Intent(ConnId, ClientMessage),
    Leave(ConnId),
}

/// A message the world wants delivered to one connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outbound {
    pub conn: ConnId,
    pub msg: ServerMessage,
}

pub struct World {
    cfg: WorldConfig,
    tick: u64,
    collision: CollisionMap,
    players: BTreeMap<PlayerId, Player>,
    by_conn: BTreeMap<ConnId, PlayerId>,
    /// By entity id.
    npcs: BTreeMap<u32, Npc>,
    rng: Rng,
    objects: BTreeMap<ObjectKey, SceneObject>,
    /// Track the Line trams run on.
    rails: BTreeSet<(i32, i32, i16)>,
    /// Where they stop, and what each stop is called.
    stops: Vec<scene::LineStop>,
    stop_names: Vec<String>,
    arrival_shots: Vec<(TileCoord, TileCoord)>,
    /// Tiles that can be reached across.
    counters: BTreeSet<(i32, i32)>,
    /// Next entity id; players and NPCs share the space.
    next_player: u32,
    pathfinds_last_tick: u32,
    /// Time spent in each part of the tick, for `::trace stages`.
    clock: clock::StageClock,
    saves: Vec<SaveRequest>,
    /// Accepted this tick, not yet delivered.
    said: Vec<chat::Said>,
    item_info: BTreeMap<u32, scene::ItemInfo>,
    /// By ground id.
    ground: BTreeMap<u32, items::Lying>,
    next_ground: u32,
    spawns: Vec<items::Spawn>,
    /// Log lines that belong to no character's save.
    audit: Vec<AuditEntry>,
    /// By content id.
    shops: BTreeMap<u32, shop::Shop>,
    /// The shops that are buy-back counters, and how many times the usual price each asks.
    buy_backs: BTreeMap<u32, u32>,
    /// The item that shops take and pay.
    currency: u32,
    /// By content id.
    var_info: BTreeMap<u32, scene::VarInfo>,
    /// The variable holding a player's combat style.
    combat_style: Option<u32>,
    playtime: Option<u32>,
    record: scene::Record,
    /// By content id.
    recipes: BTreeMap<u32, scene::Recipe>,
    /// What levels open, for the message.
    unlocks: Vec<scene::Unlock>,
    scripts: Option<ScriptHost>,
    /// Reloaded scripts held back until no conversation is open.
    pending_scripts: Option<ScriptHost>,
    /// Counts script sets swapped in, from 1 for the first.
    script_revision: u32,
    /// Conversations under way.
    talks: BTreeMap<PlayerId, dialogue::Talk>,
    /// Whose conversation ended this tick without their asking.
    talks_closed: Vec<PlayerId>,
    /// Numbers the next dialogue line, so an old answer cannot fit a new one.
    next_line: u16,
    /// Someone asked for the scripts to be reread; the tick runner does it.
    reload_wanted: bool,
    /// Told to everyone on the next tick.
    notices: Vec<String>,
    /// Ticks left on each NPC timer, by entity id and timer name.
    timers: BTreeMap<(u32, String), u64>,
    /// NPCs that jumped somewhere else this tick, and so must not be seen to walk there.
    jumped: BTreeSet<u32>,
    /// What happened in fights this tick, told in stage 8.
    combat_events: Vec<combat::Event>,
    /// Messages made outside any stage that has an outbound list, sent with the fight's news.
    pending_out: Vec<Outbound>,
    /// NPCs that died and will be back.
    respawning: Vec<combat::Respawn>,
    /// By content id.
    abilities: BTreeMap<u32, AbilityDef>,
    /// What `::spawn` can make, by name.
    bestiary: BTreeMap<String, SceneNpc>,
    /// Entity ids of the NPCs it made.
    spawned: BTreeSet<u32>,
    /// `::mark` bookmarks, by name.
    marks: BTreeMap<String, TileCoord>,
    /// `::save` savestates when there is no folder to keep them in, by name.
    dev_states: BTreeMap<String, String>,
}

impl World {
    pub fn new(cfg: WorldConfig, collision: CollisionMap) -> World {
        World::with_scene(cfg, collision, Scene::default())
    }

    pub fn with_scene(cfg: WorldConfig, collision: CollisionMap, scene: Scene) -> World {
        let mut rng = Rng(cfg.seed);
        let marks = match &cfg.marks_file {
            Some(path) if cfg.dev => devtools::read_marks(path),
            _ => BTreeMap::new(),
        };
        let npcs: BTreeMap<u32, Npc> = (1..)
            .zip(scene.npcs)
            .map(|(id, npc)| (id, Npc::new(npc, &mut rng)))
            .collect();
        let shops = scene
            .shops
            .iter()
            .map(|(&id, stock)| {
                let keeper = scene_npc_keeping(&npcs, id);
                (id, shop::Shop::new(keeper, stock))
            })
            .collect();
        let spawns: Vec<items::Spawn> = scene
            .spawns
            .iter()
            .map(|s| items::Spawn {
                item: s.item,
                position: s.pos,
                back_at: None,
            })
            .collect();
        let mut world = World {
            cfg,
            tick: 0,
            collision,
            players: BTreeMap::new(),
            by_conn: BTreeMap::new(),
            next_player: sat_u32(npcs.len()).saturating_add(1),
            npcs,
            rng,
            objects: scene.objects,
            rails: scene.rails,
            stops: scene.stops,
            stop_names: scene.stop_names,
            arrival_shots: scene.arrival_shots,
            counters: scene.counters,
            pathfinds_last_tick: 0,
            clock: clock::StageClock::default(),
            saves: Vec::new(),
            said: Vec::new(),
            item_info: scene.items,
            ground: BTreeMap::new(),
            next_ground: 1,
            spawns,
            audit: Vec::new(),
            shops,
            buy_backs: scene.buy_backs.clone(),
            currency: scene.currency,
            var_info: scene.vars,
            combat_style: scene.combat_style,
            playtime: scene.playtime,
            record: scene.record,
            unlocks: scene.unlocks,
            recipes: scene.recipes,
            scripts: None,
            pending_scripts: None,
            script_revision: 0,
            talks: BTreeMap::new(),
            talks_closed: Vec::new(),
            next_line: 0,
            reload_wanted: false,
            notices: Vec::new(),
            timers: BTreeMap::new(),
            jumped: BTreeSet::new(),
            combat_events: Vec::new(),
            pending_out: Vec::new(),
            respawning: Vec::new(),
            abilities: scene.abilities,
            bestiary: scene.bestiary,
            spawned: BTreeSet::new(),
            marks,
            dev_states: BTreeMap::new(),
        };
        for index in 0..world.spawns.len() {
            world.lay_spawn(index);
        }
        world
    }

    /// Run one full tick over `inputs`, in stage order, and return the messages to send.
    ///
    /// Stages implemented so far: input queue, pending actions, movement, NPC AI, outbound sync. The full order is in
    /// `docs/tech/tick-order.md`.
    pub fn tick(&mut self, inputs: Vec<WorldInput>) -> Vec<Outbound> {
        self.tick += 1;
        self.clock.start();
        let mut out = Vec::new();
        for player in self.players.values_mut() {
            player.busy = player.busy.saturating_sub(1);
        }
        self.stage_input(inputs, &mut out);
        // Before anything can open a new conversation, or its window would be closed again.
        self.close_talks(&mut out);
        self.apply_pending_scripts();
        self.send_notices(&mut out);
        self.clock.lap(clock::INPUT);
        // Before work, so that nobody gets a turn at something that has just gone.
        self.stage_timers(&mut out);
        // Before new actions, so that work started this tick waits its whole turn.
        self.stage_work(&mut out);
        self.stage_actions(&mut out);
        self.stage_dialogue(&mut out);
        self.stage_jumps(&mut out);
        self.clock.lap(clock::INTERACTION);
        let mut moves = self.stage_movement();
        self.end_rides();
        self.stage_stations(&mut out);
        self.clock.lap(clock::MOVEMENT);
        self.stage_combat();
        self.clock.lap(clock::COMBAT);
        moves.extend(self.stage_npcs());
        self.clock.lap(clock::NPCS);
        self.stage_items();
        self.stage_caches();
        self.stage_respawns();
        self.stage_shops();
        self.stage_playtime();
        self.stage_autosave();
        self.clock.lap(clock::UPKEEP);
        // Before visibility changes, so that a death is seen by those who saw the fight.
        self.stage_combat_views(&mut out);
        self.stage_views(moves, &mut out);
        self.stage_item_views(&mut out);
        self.stage_cache_views(&mut out);
        self.stage_ability_views(&mut out);
        self.stage_implant_views(&mut out);
        self.stage_bank_views(&mut out);
        self.stage_shop_views(&mut out);
        self.stage_make_views(&mut out);
        self.stage_skill_views(&mut out);
        self.stage_var_views(&mut out);
        self.stage_chat(&mut out);
        self.clock.lap(clock::VIEWS);
        out
    }

    /// Stage 1: apply joins, leaves and intents in arrival order.
    ///
    /// Each connection gets at most `max_intents_per_player_per_tick` messages handled; the rest are dropped. Only a
    /// player's latest valid order is kept, and a single pathfind per player runs afterwards.
    fn stage_input(&mut self, inputs: Vec<WorldInput>, out: &mut Vec<Outbound>) {
        let mut handled: BTreeMap<ConnId, usize> = BTreeMap::new();
        let mut orders: BTreeMap<PlayerId, Order> = BTreeMap::new();
        // Heard after the orders, so that a press sent with an attack has a target.
        let mut presses: BTreeMap<PlayerId, u32> = BTreeMap::new();
        for input in inputs {
            match input {
                WorldInput::Join(conn, profile) => self.join(conn, *profile, out),
                WorldInput::Leave(conn) => {
                    if let Some(id) = self.by_conn.remove(&conn) {
                        if let Some(player) = self.players.remove(&id) {
                            self.saves.push(save_of(&player));
                        }
                        orders.remove(&id);
                        self.talks.remove(&id);
                    }
                }
                WorldInput::Intent(conn, msg) => {
                    let n = handled.entry(conn).or_insert(0);
                    *n += 1;
                    if *n > self.cfg.max_intents_per_player_per_tick {
                        tracing::debug!(?conn, "intent over per-tick cap dropped");
                        continue;
                    }
                    let Some(&id) = self.by_conn.get(&conn) else {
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
                        } else {
                            self.say(id, &text, out);
                        }
                    } else if let ClientMessage::MoveItem { from, to } = msg {
                        self.move_item(id, from, to);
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
                    } else if matches!(msg, ClientMessage::SkipArrival) {
                        self.skip_arrival(id);
                    } else if let ClientMessage::SetCombatStyle { style } = msg {
                        self.set_combat_style(id, style);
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
                        self.make_intent(id, &msg, out);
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
                self.obey(id, order);
            }
        }
        for (id, ability) in presses {
            self.press_ability(id, ability);
        }
    }

    fn join(&mut self, conn: ConnId, profile: PlayerProfile, out: &mut Vec<Outbound>) {
        if self.by_conn.contains_key(&conn) {
            return;
        }
        let id = PlayerId(self.next_player);
        self.next_player += 1;
        // A saved tile that is now blocked or off the loaded map must not strand the character.
        let pos = if self
            .collision
            .get(profile.position)
            .contains(CollisionFlags::BLOCKED)
        {
            tracing::warn!(character = profile.character_id, saved = ?profile.position, "saved position unusable; using spawn");
            self.cfg.spawn
        } else {
            profile.position
        };
        let arrival = profile.arrive.then(|| self.arrival()).flatten();
        let pos = arrival.as_ref().and_then(|a| a.start()).unwrap_or(pos);
        let layout = profile.layout.clone();
        let mut skills = Skill::ALL.map(Skill::start_xp);
        for (index, xp) in profile.skills {
            if let Some(held) = skills.get_mut(usize::from(index)) {
                // A damaged or hand-edited save cannot start a skill above the cap.
                *held = xp.min(shared::xp::MAX_XP);
            }
        }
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
                run_energy: profile.run_energy.min(RUN_ENERGY_MAX),
                layout: profile.layout,
                sent_energy: None,
                known: BTreeSet::new(),
                pending: None,
                chasing: None,
                busy: 0,
                ran: false,
                half_paid: false,
                endless_run: false,
                instant_move: false,
                god: false,
                played: 0,
                rested: 0,
                chat_ready: 0,
                inventory_dirty: !profile.inventory.is_empty(),
                inventory: Container::from_items(INVENTORY_SLOTS, &profile.inventory),
                ground_known: BTreeMap::new(),
                worn_dirty: !profile.worn.is_empty(),
                worn: Container::from_items(GearSlot::ALL.len(), &profile.worn),
                looks_sent: Vec::new(),
                bank: Container::from_items(BANK_SLOTS, &profile.bank),
                bank_open: false,
                bank_told_open: false,
                bank_dirty: false,
                shop: None,
                shop_told: None,
                station: None,
                station_told: None,
                vars: profile.vars.into_iter().collect(),
                skills_dirty: skills != Skill::ALL.map(Skill::start_xp),
                vars_dirty: self.synced_vars().collect(),
                skills,
                work: None,
                work_sent: None,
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
                implants: Container::from_items(ImplantSlot::ALL.len(), &profile.implants),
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
            },
        );
        self.start_health(id, profile.health);
        self.by_conn.insert(conn, id);
        if let Some(arrival) = arrival {
            self.board_cart(id, arrival);
        }
        out.push(Outbound {
            conn,
            msg: ServerMessage::Welcome {
                player_id: id.0,
                tick: self.tick,
                position: pos,
            },
        });
        if !layout.is_empty() {
            out.push(Outbound {
                conn,
                msg: ServerMessage::Layout { layout },
            });
        }
    }

    /// Stage 3, in player-id order: a player who has finished the last step takes the next tile of its path, which
    /// takes a beat walking and half a beat running. A running tile costs run energy and every full beat spent not
    /// running returns some. At zero the run stops until asked for again.
    fn stage_movement(&mut self) -> Vec<EntityMove> {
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

    /// Stages 6 and 8 for each recipient, in player-id order: update who it can see, then send what changed.
    ///
    /// `Visibility` (entered/left) goes first, then `Sync` with the moves of entities that were known before this
    /// tick and still are, plus the recipient's own move. An entity that enters is announced at its post-move
    /// position without a move; one that leaves is dropped without a move.
    fn stage_views(&mut self, moves: Vec<EntityMove>, out: &mut Vec<Outbound>) {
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
                let now = p.work.map(|w| w.at);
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
        let mut near = Vec::new();
        let mut changes: Vec<(Vec<u32>, Vec<EntityState>)> = Vec::with_capacity(self.players.len());
        for (&id, player) in &self.players {
            grid.near(player.pos, &mut near);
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
                            || visibility_change(true, player.pos, pos) == Change::Leave
                        {
                            left.push(k);
                        }
                    }
                    // Not known and near: enters if in range.
                    (_, _, Some((other, pos))) => {
                        seen.next();
                        if other != id.0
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
    fn entity_state(&self, other: u32, position: TileCoord) -> EntityState {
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

    /// Stage 7 (persistence flush scheduling): queue the periodic save of each player whose turn it is. A player's
    /// turn comes once per `autosave_ticks`, offset by its connection id so saves spread over the interval.
    fn stage_autosave(&mut self) {
        let every = self.cfg.autosave_ticks;
        if every == 0 {
            return;
        }
        for player in self.players.values() {
            if (self.tick + player.conn.0).is_multiple_of(every) {
                self.saves.push(save_of(player));
            }
        }
    }

    /// Saves queued since the last call (leaves and autosaves), oldest first. The tick runner hands them to the
    /// persistence actor; the world itself never does IO.
    pub fn drain_saves(&mut self) -> Vec<SaveRequest> {
        std::mem::take(&mut self.saves)
    }

    /// A save for every player in the world, for a clean shutdown.
    pub fn saves_for_all(&self) -> Vec<SaveRequest> {
        self.players.values().map(save_of).collect()
    }

    /// Log lines that no save carries, since the last call.
    pub fn drain_audit(&mut self) -> Vec<AuditEntry> {
        std::mem::take(&mut self.audit)
    }

    /// What a player carries.
    pub fn inventory(&self, id: PlayerId) -> Vec<SlotItem> {
        self.players
            .get(&id)
            .map(|p| p.inventory.items())
            .unwrap_or_default()
    }

    /// What a player wears, by gear slot.
    pub fn equipment(&self, id: PlayerId) -> Vec<SlotItem> {
        self.players
            .get(&id)
            .map(|p| p.worn.items())
            .unwrap_or_default()
    }

    pub fn spawn(&self) -> TileCoord {
        self.cfg.spawn
    }

    /// Whether this world was set up for development.
    /// Most messages one tick takes from one connection.
    pub fn intent_cap(&self) -> usize {
        self.cfg.max_intents_per_player_per_tick
    }

    /// Where the tick's time went since this was last asked, or `None` if no tick ran.
    pub fn take_stage_report(&mut self) -> Option<Vec<String>> {
        self.clock.report()
    }

    /// Microseconds each group of the latest tick took, in `clock::GROUPS` order. Wall-clock, never fed back into the
    /// simulation.
    pub fn last_tick_micros(&self) -> [u64; clock::GROUPS.len()] {
        self.clock.last_micros()
    }

    /// The seed this world's randomness started from.
    pub fn seed(&self) -> u64 {
        self.cfg.seed
    }

    pub fn is_dev(&self) -> bool {
        self.cfg.dev
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    pub fn player_for(&self, conn: ConnId) -> Option<PlayerId> {
        self.by_conn.get(&conn).copied()
    }

    pub fn player_pos(&self, id: PlayerId) -> Option<TileCoord> {
        self.players.get(&id).map(|p| p.pos)
    }

    /// Where the NPC with this entity id stands.
    pub fn npc_pos(&self, id: u32) -> Option<TileCoord> {
        self.npcs.get(&id).map(|n| n.pos)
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
        self.end_talk(id);
    }

    /// Where `::tele` and `::jump` are asked to go: a bookmark, `place:<name>`, an anchor, or `<x> <y> [level]` (of the
    /// level the player stands on unless given). `None` when the words make no sense.
    fn destination<'a>(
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
        if self.collision.get(at).contains(CollisionFlags::BLOCKED) {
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
    fn cancel_jump(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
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
    fn stage_jumps(&mut self, out: &mut Vec<Outbound>) {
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
        if self.collision.get(at).contains(CollisionFlags::BLOCKED)
            || !self.players.contains_key(&id)
        {
            return false;
        }
        self.teleport(id, at);
        self.jumped.insert(id.0);
        if let Some(player) = self.players.get_mut(&id) {
            player.work = None;
            player.busy = 0;
            player.chasing = None;
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Teleported { at },
            });
        }
        true
    }

    /// Set a player's run energy. Admin/test helper.
    pub fn set_run_energy(&mut self, id: PlayerId, energy: u16) {
        if let Some(p) = self.players.get_mut(&id) {
            p.run_energy = energy.min(RUN_ENERGY_MAX);
        }
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Pathfinds run during the most recent tick (diagnostics and the one-search-per-player bound).
    pub fn pathfinds_last_tick(&self) -> u32 {
        self.pathfinds_last_tick
    }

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
            h.u64(u64::from(p.run_energy));
            h.u64(p.busy);
            h.u64(u64::from(p.ran));
            h.u64(u64::from(p.half_paid));
            h.u64(p.rested);
            h.u64(p.chat_ready);
            h.u64(p.work.map_or(0, |w| w.wait));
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
            if let Some(Task::Make { recipe, left }) = p.work.map(|w| w.task) {
                h.u64(u64::from(recipe));
                h.u64(u64::from(left));
            }
        }
        for p in self.players.values() {
            for xp in p.skills {
                h.u64(u64::from(xp));
            }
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

/// The name of whoever keeps shop `id`, for its messages.
fn scene_npc_keeping(npcs: &BTreeMap<u32, Npc>, id: u32) -> String {
    let keeper = npcs.values().find(|n| n.scene.life.shop == Some(id));
    keeper.map_or_else(|| "The shop".to_string(), |n| n.scene.name.clone())
}

fn vars_of(player: &Player) -> Vec<(u32, i32)> {
    player
        .vars
        .iter()
        .map(|(&var, &value)| (var, value))
        .collect()
}

fn skills_of(player: &Player) -> Vec<(u8, u32)> {
    let all = (0..).zip(player.skills);
    // What differs from a new character's.
    all.filter(|&(i, xp)| xp != Skill::ALL[usize::from(i)].start_xp())
        .collect()
}

fn save_of(player: &Player) -> SaveRequest {
    SaveRequest {
        character_id: player.character_id,
        snapshot: CharacterSnapshot {
            // Saved on the way, they wake at the station they were going to.
            position: player.ride_to.unwrap_or(player.pos),
            run_energy: player.run_energy,
            layout: player.layout.clone(),
            inventory: player.inventory.items(),
            worn: player.worn.items(),
            bank: player.bank.items(),
            vars: vars_of(player),
            skills: skills_of(player),
            health: (player.creature.health < World::max_health_of(player))
                .then_some(player.creature.health),
            cache: player.cache.clone(),
            implants: player.implants.items(),
            charge: player.charge,
            known_stops: Some(player.known_stops.iter().copied().collect()),
            lost: player.lost.clone(),
        },
        audit: Vec::new(),
    }
}

struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf29ce484222325)
    }

    fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }

    fn tile(&mut self, t: TileCoord) {
        self.u64(u64::from(t.x.cast_unsigned()));
        self.u64(u64::from(t.y.cast_unsigned()));
        self.u64(u64::from(t.plane.cast_unsigned()));
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::demo::open_map;
    use super::*;
    use crate::harness::TestWorld;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use shared::collision::CollisionFlags;
    use shared::constants::MAX_LAYOUT_BYTES;
    use shared::protocol::{EntityMove, ServerMessage};

    fn t(x: i32, y: i32) -> TileCoord {
        TileCoord::new(x, y, 0)
    }

    const SPAWN: TileCoord = TileCoord::new(32, 32, 0);

    /// Moves reported to `conn` in this batch of outbound messages.
    fn syncs(out: &[Outbound], conn: ConnId) -> Vec<(u64, Vec<EntityMove>)> {
        out.iter()
            .filter(|o| o.conn == conn)
            .filter_map(|o| match &o.msg {
                ServerMessage::Sync { tick, moves } => Some((*tick, moves.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn join_sends_welcome_at_spawn() {
        let mut w = TestWorld::new();
        let c = w.join();
        let out = w.beats(1);
        let welcome = ServerMessage::Welcome {
            player_id: 1,
            tick: 1,
            position: SPAWN,
        };
        let health = ServerMessage::Health {
            entity: 1,
            current: 100,
            max: 100,
        };
        let energy = ServerMessage::RunEnergy { energy: 10_000 };
        let charge = ServerMessage::Charge { percent: 100 };
        let all = [welcome, health, energy, charge];
        assert_eq!(out, all.map(|msg| Outbound { conn: c, msg }));
        assert_eq!(w.pos(c), SPAWN);
    }

    #[test]
    fn walk_moves_one_tile_per_beat() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.walk(c, 41, 32, false);
        let mut last_tick = 0;
        for i in 1..=9 {
            let out = w.beat();
            assert_eq!(w.pos(c), t(32 + i, 32), "after {i} beats");
            let s = syncs(&out, c);
            assert_eq!(s.len(), 1, "one sync per step");
            assert!(s[0].0 > last_tick, "tick numbers increase");
            last_tick = s[0].0;
            assert_eq!(s[0].1.len(), 1);
            assert_eq!(s[0].1[0].steps, vec![t(32 + i, 32)]);
            assert!(!s[0].1[0].run);
        }
        assert!(syncs(&w.beats(3), c).is_empty(), "no sync once idle");
        assert_eq!(w.pos(c), t(41, 32));
    }

    #[test]
    fn running_moves_a_tile_every_half_beat() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.walk(c, 41, 32, true);
        for i in 1..=9 {
            let s = syncs(&w.step(3), c);
            assert_eq!(s.len(), 1, "after {i} half beats");
            assert_eq!(s[0].1[0].steps, vec![t(32 + i, 32)]);
            assert!(s[0].1[0].run);
        }
        assert!(syncs(&w.beats(1), c).is_empty());
    }

    #[test]
    fn intent_is_processed_the_tick_it_arrives() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.walk(c, 40, 32, false);
        w.beat();
        assert_eq!(w.pos(c), t(33, 32));
    }

    #[test]
    fn new_walkto_replaces_path_mid_walk() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.walk(c, 41, 32, false);
        w.beats(3);
        assert_eq!(w.pos(c), t(35, 32));
        w.walk(c, 35, 38, false);
        w.beats(6);
        assert_eq!(w.pos(c), t(35, 38));
    }

    #[test]
    fn last_walkto_wins_within_one_tick() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.walk(c, 50, 32, false);
        w.walk(c, 32, 50, false);
        w.walk(c, 32, 40, false);
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 1);
        w.beats(7);
        assert_eq!(w.pos(c), t(32, 40));
    }

    #[test]
    fn intents_over_cap_are_dropped() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        for i in 0..100 {
            w.walk(c, 32, 33 + i, false); // the 4th intent targets (32, 36)
        }
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 1);
        w.beats(20);
        assert_eq!(w.pos(c), t(32, 36));
    }

    #[test]
    fn cap_is_per_player() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        for i in 0..20 {
            w.walk(a, 32, 33 + i, false);
        }
        w.walk(b, 40, 32, false);
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 2);
        w.beats(10);
        assert_eq!(w.pos(b), t(40, 32));
    }

    #[test]
    fn walk_around_wall() {
        let mut map = open_map();
        for y in 30..=34 {
            map.add(t(35, y), CollisionFlags::BLOCKED);
        }
        let mut w = TestWorld::with_map(WorldConfig::default(), map);
        let c = w.join();
        w.beats(1);
        w.walk(c, 38, 32, false);
        for _ in 0..12 {
            w.beat();
            let p = w.pos(c);
            assert!(
                !(p.x == 35 && (30..=34).contains(&p.y)),
                "walked into the wall at {p:?}"
            );
        }
        assert_eq!(w.pos(c), t(38, 32));
    }

    #[test]
    fn walk_to_blocked_tile_stops_adjacent() {
        let mut map = open_map();
        map.add(t(38, 32), CollisionFlags::BLOCKED);
        let mut w = TestWorld::with_map(WorldConfig::default(), map);
        let c = w.join();
        w.beats(1);
        w.walk(c, 38, 32, false);
        w.beats(10);
        assert_eq!(w.pos(c), t(37, 32));
    }

    #[test]
    fn walk_to_extreme_coordinates_does_not_panic() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        for (x, y) in [
            (i32::MIN, i32::MIN),
            (i32::MAX, i32::MAX),
            (i32::MIN, i32::MAX),
            (-1_000_000, 5),
            (0, 0),
        ] {
            w.walk(c, x, y, true);
            w.beats(5);
            let p = w.pos(c);
            assert_eq!(p.plane, 0);
            assert!(
                !w.world.collision.get(p).contains(CollisionFlags::BLOCKED),
                "{p:?}"
            );
        }
    }

    #[test]
    fn walkto_before_join_is_ignored() {
        let mut w = TestWorld::new();
        let ghost = ConnId(99);
        w.walk(ghost, 40, 32, false);
        let out = w.beats(2);
        assert!(out.is_empty());
        assert_eq!(w.world.player_count(), 0);
    }

    #[test]
    fn non_walk_intents_are_ignored() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.send(c, ClientMessage::Ping { nonce: 1 });
        let out = w.beats(1);
        assert!(out.is_empty());
    }

    #[test]
    fn double_join_keeps_one_player() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.queued_join_again(c);
        w.beats(1);
        assert_eq!(w.world.player_count(), 1);
    }

    #[test]
    fn leave_removes_player_and_clears_path() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        w.leave(c);
        w.beats(1);
        assert_eq!(w.world.player_count(), 0);
        assert_eq!(w.world.player_for(c), None);
    }

    #[test]
    fn leave_mid_path_then_more_ticks() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        w.walk(a, 45, 32, false);
        w.walk(b, 32, 45, false);
        w.beats(2);
        w.leave(a);
        w.walk(a, 33, 33, false); // arrives after the leave in the same tick
        let out = w.beats(5);
        assert!(
            syncs(&out, a).is_empty(),
            "nothing is sent to a departed connection"
        );
        assert_eq!(w.world.player_count(), 1);
        assert_eq!(w.pos(b), t(32, 39));
    }

    #[test]
    fn players_walk_independently_and_see_each_others_moves() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        w.walk(a, 36, 32, false);
        w.walk(b, 32, 36, false);
        let out = w.beat();
        for conn in [a, b] {
            let s = syncs(&out, conn);
            assert_eq!(
                s[0].1.len(),
                2,
                "no interest filtering yet: both movers listed"
            );
            assert!(s[0].1[0].id < s[0].1[1].id, "ordered by player id");
        }
    }

    /// Scripted random play: same seed = same inputs.
    fn play(seed: u64, ticks: u32) -> u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut w = TestWorld::with_map(WorldConfig::default(), demo::demo_map());
        let conns = [w.join(), w.join(), w.join()];
        for _ in 0..ticks {
            for &c in &conns {
                if rng.random_range(0..4) == 0 {
                    let (x, y) = (rng.random_range(10..60), rng.random_range(10..60));
                    w.walk(c, x, y, rng.random_range(0..2) == 0);
                }
            }
            w.beat();
        }
        w.digest()
    }

    #[test]
    fn same_inputs_same_digest() {
        assert_eq!(play(42, 200), play(42, 200));
    }

    #[test]
    fn different_inputs_different_digest() {
        assert_ne!(play(42, 200), play(43, 200));
    }

    #[test]
    fn digest_changes_as_the_world_changes() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.beats(1);
        let before = w.digest();
        w.walk(c, 40, 32, false);
        w.beats(1);
        assert_ne!(before, w.digest());
    }

    // ---- interest management ----

    use shared::protocol::EntityState;

    /// `(entered, left)` of every `Visibility` message sent to `conn`, in order.
    fn visibility(out: &[Outbound], conn: ConnId) -> Vec<(Vec<EntityState>, Vec<u32>)> {
        out.iter()
            .filter(|o| o.conn == conn)
            .filter_map(|o| match &o.msg {
                ServerMessage::Visibility { entered, left, .. } => {
                    Some((entered.clone(), left.clone()))
                }
                _ => None,
            })
            .collect()
    }

    fn entered_ids(v: &[(Vec<EntityState>, Vec<u32>)]) -> Vec<u32> {
        v.iter().flat_map(|(e, _)| e.iter().map(|s| s.id)).collect()
    }

    fn left_ids(v: &[(Vec<EntityState>, Vec<u32>)]) -> Vec<u32> {
        v.iter().flat_map(|(_, l)| l.iter().copied()).collect()
    }

    /// Kinds of this conn's messages in send order: W(elcome), V(isibility), S(ync).
    fn kinds(out: &[Outbound], conn: ConnId) -> String {
        out.iter()
            .filter(|o| o.conn == conn)
            // Run energy, health and charge have their own tests.
            .filter(|o| {
                !matches!(
                    o.msg,
                    ServerMessage::RunEnergy { .. }
                        | ServerMessage::Health { .. }
                        | ServerMessage::Charge { .. }
                )
            })
            .map(|o| match o.msg {
                ServerMessage::Welcome { .. } => 'W',
                ServerMessage::Visibility { .. } => 'V',
                ServerMessage::Sync { .. } => 'S',
                _ => '?',
            })
            .collect()
    }

    #[test]
    fn join_next_to_existing_player_announces_both_ways_once() {
        let mut w = TestWorld::new();
        let a = w.join();
        w.beats(1);
        let b = w.join();
        let out = w.beat();
        assert_eq!(
            visibility(&out, a),
            vec![(
                vec![EntityState {
                    id: 2,
                    position: SPAWN,
                    kind: EntityKind::Player {
                        name: "Player 2".into()
                    },
                }],
                vec![]
            )]
        );
        assert_eq!(
            visibility(&out, b),
            vec![(
                vec![EntityState {
                    id: 1,
                    position: SPAWN,
                    kind: EntityKind::Player {
                        name: "Player 1".into()
                    },
                }],
                vec![]
            )]
        );
        assert!(
            visibility(&w.beats(5), a).is_empty(),
            "announced once, not every tick"
        );
    }

    #[test]
    fn join_far_away_is_silent() {
        let mut w = TestWorld::new();
        let a = w.join();
        w.beats(1);
        w.tele(a, 100, 32); // 68 tiles from the spawn
        let b = w.join();
        let out = w.beats(3);
        assert!(visibility(&out, a).is_empty());
        assert!(visibility(&out, b).is_empty());
    }

    #[test]
    fn nobody_is_told_about_themselves() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        let out = w.beats(3);
        assert_eq!(entered_ids(&visibility(&out, a)), vec![2]);
        assert_eq!(entered_ids(&visibility(&out, b)), vec![1]);
    }

    #[test]
    fn welcome_is_followed_by_visibility_with_players_already_in_range() {
        let mut w = TestWorld::new();
        let a = w.join();
        w.beats(1);
        let b = w.join();
        let out = w.beat();
        assert_eq!(kinds(&out, b), "WV");
        assert_eq!(kinds(&out, a), "V");
    }

    #[test]
    fn sync_lists_only_visible_movers_plus_own_move() {
        let mut w = TestWorld::new();
        let (a, b, c) = (w.join(), w.join(), w.join());
        w.beats(1);
        w.tele(c, 100, 32);
        w.beats(1); // visibility settles: C is out of A's and B's view
        w.walk(a, 36, 32, false);
        w.walk(b, 32, 36, false);
        w.walk(c, 100, 36, false);
        let out = w.beat();
        let ids = |conn| -> Vec<u32> {
            syncs(&out, conn)
                .into_iter()
                .flat_map(|s| s.1.into_iter().map(|m| m.id))
                .collect()
        };
        assert_eq!(ids(a), vec![1, 2]);
        assert_eq!(ids(b), vec![1, 2]);
        assert_eq!(ids(c), vec![3], "C sees only itself");
    }

    #[test]
    fn entering_entity_is_announced_at_its_post_move_position_without_a_move() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        w.tele(b, 75, 32); // 43 tiles east of A
        w.beats(1);
        w.walk(b, 65, 32, false);
        let mut out = w.beats(2); // B at 74 then 73: still out of range (42, 41)
        assert!(visibility(&out, a).is_empty());
        assert!(syncs(&out, a).is_empty(), "B's moves are invisible to A");
        out = w.beat(); // B reaches 72: distance 40, enters
        assert_eq!(
            visibility(&out, a),
            vec![(
                vec![EntityState {
                    id: 2,
                    position: t(72, 32),
                    kind: EntityKind::Player {
                        name: "Player 2".into()
                    },
                }],
                vec![]
            )]
        );
        assert!(
            syncs(&out, a).is_empty(),
            "the entering tick carries no move for B"
        );
        out = w.beat(); // B reaches 71
        let s = syncs(&out, a);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].1[0].steps, vec![t(71, 32)]);
        let _ = b;
    }

    #[test]
    fn leaving_entity_gets_a_left_and_no_move() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        w.tele(b, 72, 32); // 40 tiles away: known
        w.beats(1);
        w.walk(b, 85, 32, false);
        let out = w.beats(2); // 73 (41: kept), 74 (42: leaves)
        assert_eq!(left_ids(&visibility(&out, a)), vec![2]);
        let moves_for_b: usize = syncs(&out, a)
            .iter()
            .flat_map(|s| s.1.iter())
            .filter(|m| m.id == 2)
            .count();
        assert_eq!(
            moves_for_b, 1,
            "only the tick where B was still known carries its move (to 73)"
        );
        assert!(syncs(&w.beats(5), a).is_empty());
    }

    #[test]
    fn no_flapping_at_the_edge() {
        let mut w = TestWorld::new();
        let (a, b) = (w.join(), w.join());
        w.beats(1);
        w.tele(b, 100, 32); // start from "not known": B goes away first
        w.beats(1);
        w.tele(b, 72, 32); // 40 tiles: enters
        let mut all = w.beat();
        for i in 0..20 {
            w.tele(b, if i % 2 == 0 { 73 } else { 72 }, 32); // distance 41, 40, 41, ...
            all.extend(w.beat());
        }
        let v = visibility(&all, a);
        assert_eq!(entered_ids(&v), vec![2], "exactly one Entered");
        assert!(left_ids(&v).is_empty());
    }

    #[test]
    fn leave_while_visible_sends_left_to_every_observer() {
        let mut w = TestWorld::new();
        let (a, b, c) = (w.join(), w.join(), w.join());
        w.beats(2);
        w.leave(b);
        let out = w.beat();
        assert_eq!(left_ids(&visibility(&out, a)), vec![2]);
        assert_eq!(left_ids(&visibility(&out, c)), vec![2]);
        assert!(
            out.iter().all(|o| o.conn != b),
            "nothing goes to the departed connection"
        );
        assert!(visibility(&w.beats(5), a).is_empty(), "told once");
    }

    #[test]
    fn leave_while_not_visible_sends_nothing() {
        let mut w = TestWorld::new();
        let (a, b, c) = (w.join(), w.join(), w.join());
        w.beats(1);
        w.tele(c, 100, 32);
        w.beats(2);
        w.leave(b);
        let out = w.beat();
        assert_eq!(left_ids(&visibility(&out, a)), vec![2]);
        assert!(visibility(&out, c).is_empty());
    }

    #[test]
    fn digest_covers_known_sets() {
        // Same positions and tick count, different history: in X, A kept B in view as it sat 41 tiles away; in Y, B
        // arrived at 41 tiles after both were out of view, which is too far to enter.
        let build = |known: bool| {
            let mut w = TestWorld::new();
            let (a, b) = (w.join(), w.join());
            w.beats(1);
            if known {
                w.tele(b, 73, 32);
                w.beats(2);
            } else {
                w.tele(a, 150, 32);
                w.tele(b, 73, 32);
                w.beats(1);
                w.tele(a, 32, 32);
                w.beats(1);
            }
            w
        };
        let (x, y) = (build(true), build(false));
        for c in [ConnId(1), ConnId(2)] {
            assert_eq!(x.pos(c), y.pos(c));
        }
        assert_eq!(x.world.tick_count(), y.world.tick_count());
        assert_ne!(x.digest(), y.digest());
    }

    // ---- persistence: profiles, saves ----

    #[test]
    fn joining_player_appears_at_the_saved_position() {
        let mut w = TestWorld::new();
        let c = w.join_as("Mara Voss", t(45, 30));
        let out = w.beat();
        assert_eq!(w.pos(c), t(45, 30));
        assert!(out.iter().any(|o| matches!(
            o.msg,
            ServerMessage::Welcome { position, .. } if position == t(45, 30)
        )));
    }

    #[test]
    fn unusable_saved_positions_fall_back_to_the_spawn() {
        let mut w = TestWorld::with_map(WorldConfig::default(), demo::demo_map());
        let blocked = w.join_as("Blocked", t(40, 30)); // the demo fence
        let unloaded = w.join_as("Unloaded", t(100_000, 100_000));
        let other_plane = w.join_as("Roof", TileCoord::new(32, 32, 2)); // plane 2 is not loaded
        w.beat();
        for c in [blocked, unloaded, other_plane] {
            assert_eq!(w.pos(c), t(32, 32));
        }
    }

    #[test]
    fn characters_saved_off_the_exported_map_start_at_its_spawn() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let defs = shared::content::load_defs(&root).unwrap();
        let map = shared::map::load_maps(&root, &defs).ok().unwrap();
        let cfg = WorldConfig {
            spawn: map.spawn,
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_map(cfg, map.collision);
        // Far outside any map, as a save from the old endless grid could be.
        let wanderer = w.join_as("Wanderer", t(-1000, -1000));
        w.beat();
        assert_eq!(w.pos(wanderer), map.spawn);
    }

    #[test]
    fn leave_queues_exactly_one_save_with_the_last_position() {
        let mut w = TestWorld::new();
        let c = w.join_as("Bob Smith", t(32, 32));
        w.walk(c, 36, 32, false);
        w.beats(2);
        w.world.drain_saves();
        w.leave(c);
        w.beat();
        let saves = w.world.drain_saves();
        assert_eq!(saves.len(), 1);
        assert_eq!(saves[0].character_id, 1);
        assert_eq!(saves[0].snapshot.position, t(34, 32));
        assert!(w.world.drain_saves().is_empty(), "drained");
    }

    #[test]
    fn leaving_in_the_same_tick_as_a_walk_saves_the_pre_walk_position() {
        let mut w = TestWorld::new();
        let c = w.join_as("Bob Smith", t(32, 32));
        w.beat();
        w.world.drain_saves();
        w.walk(c, 40, 32, true);
        w.leave(c);
        w.beat();
        let saves = w.world.drain_saves();
        assert_eq!(saves.len(), 1);
        assert_eq!(saves[0].snapshot.position, t(32, 32));
    }

    #[test]
    fn autosave_saves_each_player_every_interval_one_per_tick() {
        let mut w = TestWorld::new();
        let conns: Vec<_> = (0..5)
            .map(|i| w.join_as(&format!("Char {i}"), t(32, 32)))
            .collect();
        let mut counts: BTreeMap<i64, u32> = BTreeMap::new();
        for _ in 0..3 * DEFAULT_AUTOSAVE_TICKS {
            w.step_one();
            let saves = w.world.drain_saves();
            assert!(
                saves.len() <= 1,
                "staggered: {} saves in tick {}",
                saves.len(),
                w.world.tick_count()
            );
            for s in saves {
                *counts.entry(s.character_id).or_default() += 1;
            }
        }
        assert_eq!(conns.len(), 5);
        assert_eq!(counts.len(), 5);
        assert!(counts.values().all(|&n| n == 3), "{counts:?}");
    }

    #[test]
    fn autosave_can_be_disabled_and_skips_players_who_left() {
        let cfg = WorldConfig {
            autosave_ticks: 0,
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_map(cfg, open_map());
        w.join();
        w.beats(500);
        assert!(w.world.drain_saves().is_empty());

        let mut w = TestWorld::new();
        let c = w.join();
        w.leave(c);
        w.beats(1);
        w.world.drain_saves();
        w.beats(300);
        assert!(
            w.world.drain_saves().is_empty(),
            "no autosaves for a player who left"
        );
    }

    fn layouts_sent(out: &[Outbound]) -> Vec<String> {
        out.iter()
            .filter_map(|o| match &o.msg {
                ServerMessage::Layout { layout } => Some(layout.clone()),
                _ => None,
            })
            .collect()
    }

    fn set_layout(w: &mut TestWorld, c: ConnId, text: &str) {
        w.send(
            c,
            ClientMessage::SetLayout {
                layout: text.into(),
            },
        );
    }

    fn saved_layout_on_leave(w: &mut TestWorld, c: ConnId) -> String {
        w.world.drain_saves();
        w.leave(c);
        w.step_one();
        w.world.drain_saves()[0].snapshot.layout.clone()
    }

    #[test]
    fn a_layout_is_saved_on_leave() {
        let mut w = TestWorld::new();
        let c = w.join();
        w.step_one();
        set_layout(&mut w, c, "mine");
        w.step_one();
        assert_eq!(saved_layout_on_leave(&mut w, c), "mine");
    }

    #[test]
    fn a_saved_layout_is_sent_after_welcome() {
        let mut w = TestWorld::new();
        let kept = w.join_with_layout("mine");
        let out = w.step_one();
        assert!(matches!(out[0].msg, ServerMessage::Welcome { .. }));
        assert_eq!(
            out[1],
            Outbound {
                conn: kept,
                msg: ServerMessage::Layout {
                    layout: "mine".into()
                }
            }
        );
        w.join();
        assert!(
            layouts_sent(&w.step_one()).is_empty(),
            "nothing to send for an empty layout"
        );
    }

    #[test]
    fn an_oversize_layout_is_ignored() {
        let mut w = TestWorld::new();
        let c = w.join_with_layout("old");
        w.step_one();
        set_layout(&mut w, c, &"x".repeat(MAX_LAYOUT_BYTES + 1));
        w.step_one();
        assert_eq!(saved_layout_on_leave(&mut w, c), "old");

        let c = w.join();
        w.step_one();
        let full = "x".repeat(MAX_LAYOUT_BYTES);
        set_layout(&mut w, c, &full);
        w.step_one();
        assert_eq!(saved_layout_on_leave(&mut w, c), full);
        assert_eq!(MAX_LAYOUT_BYTES, 8192);
    }

    #[test]
    fn saves_for_all_covers_every_player() {
        let mut w = TestWorld::new();
        w.join();
        w.join();
        w.beat();
        let mut ids: Vec<i64> = w
            .world
            .saves_for_all()
            .iter()
            .map(|s| s.character_id)
            .collect();
        ids.sort();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn digest_covers_character_id_and_name() {
        let build = |name: &str| {
            let mut w = TestWorld::new();
            w.join_as(name, t(32, 32));
            w.beat();
            w.digest()
        };
        assert_eq!(build("Alice"), build("Alice"));
        assert_ne!(build("Alice"), build("Alicf"));
    }

    #[test]
    fn visibility_announces_real_names() {
        let mut w = TestWorld::new();
        let a = w.join_as("Alice", t(32, 32));
        w.join_as("Bob Smith", t(33, 32));
        let out = w.beat();
        let v = visibility(&out, a);
        assert_eq!(
            v[0].0[0].kind,
            EntityKind::Player {
                name: "Bob Smith".into()
            }
        );
    }
}
