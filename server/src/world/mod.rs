//! The world: a pure, synchronous, deterministic state machine. See `docs/tech/tick-order.md`.
//!
//! No sockets, no tokio, no wall clock. The network layer turns messages into [`WorldInput`]s, calls
//! [`World::tick`] once per 600 ms and routes the returned [`Outbound`] messages.

#[cfg(test)]
mod acceptance_tests;
#[cfg(test)]
mod aggression_tests;
mod arrival;
#[cfg(test)]
mod arrival_tests;
pub(crate) mod away;
#[cfg(test)]
mod away_tests;
#[cfg(test)]
mod bank_tests;
#[cfg(test)]
mod bounty_tests;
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
mod combat_balance_tests;
#[cfg(test)]
mod combat_golden_tests;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod command_tests;
#[cfg(test)]
mod conservation_tests;
mod copies;
#[cfg(test)]
mod copies_tests;
mod credit;
#[cfg(test)]
mod credit_tests;
mod crowd;
#[cfg(test)]
mod death_event_tests;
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
mod dig_tests;
mod equipment;
#[cfg(test)]
mod equipment_tests;
pub mod exchange;
#[cfg(test)]
mod exchange_tests;
mod exhaustion;
#[cfg(test)]
mod facing_tests;
#[cfg(test)]
mod gather_tests;
mod inspect;
pub mod interaction;
pub mod interest;
mod items;
#[cfg(test)]
mod items_tests;
#[cfg(test)]
mod jump_tests;
#[cfg(test)]
mod leg_tests;
#[cfg(test)]
mod make_script_tests;
#[cfg(test)]
mod make_tests;
#[cfg(test)]
mod noise_tests;
pub mod npc;
#[cfg(test)]
mod npc_tests;
pub mod orders;
#[cfg(test)]
mod orders_tests;
pub mod player;
#[cfg(test)]
mod quest_tests;
#[cfg(test)]
mod ranged_tests;
mod reload;
#[cfg(test)]
mod reload_tests;
mod ride;
#[cfg(test)]
mod ride_tests;
#[cfg(test)]
mod run_tests;
mod runs;
#[cfg(test)]
mod runs_tests;
pub mod scene;
mod shelf;
#[cfg(test)]
mod shop_tests;
#[cfg(test)]
mod shutters_tests;
mod skills;
#[cfg(test)]
mod skills_tests;
mod station;
#[cfg(test)]
mod superintendent_tests;
mod trade;
#[cfg(test)]
mod trade_golden_tests;
#[cfg(test)]
mod trade_tests;
#[cfg(test)]
mod wind_up_tests;
#[cfg(test)]
mod work_event_tests;
#[cfg(test)]
mod work_fixture;
#[cfg(test)]
mod work_golden_tests;
pub use crowd::GatherSpot;
mod digest;
mod input;
mod movement;
mod save;
mod social;
#[cfg(test)]
mod social_tests;
mod spawn;
#[cfg(test)]
mod spawn_tests;
mod stages;
#[cfg(test)]
mod stages_tests;
mod stored;
#[cfg(test)]
mod street_tests;
#[cfg(test)]
mod teleport_tests;
mod timers;
#[cfg(test)]
mod timers_tests;
#[cfg(test)]
mod timing_tests;
#[cfg(test)]
mod trade_event_tests;
mod vars;
use save::{save_of, vars_of};
#[cfg(test)]
mod core_tests;
#[cfg(test)]
mod vars_tests;
mod views;

use crate::persist::AuditEntry;
use crate::persist::SaveRequest;
use crate::persist::snapshot::CharacterSnapshot;
use crate::script::ScriptHost;
use interaction::{Order, Target};
use interest::{Change, EntityGrid, Near, Seen, visibility_change};
use npc::{Npc, Rng};
use player::{ConnId, Jump, Player, PlayerId, PlayerProfile};
use scene::{ObjectKey, Scene, SceneNpc, SceneObject};
use shared::collision::{CollisionFlags, CollisionMap};
use shared::constants::{
    MAX_LAYOUT_BYTES, TICKS_PER_BEAT, cart_step_ticks, ride_step_ticks, step_ticks,
};
use shared::coords::TileCoord;
use shared::inventory::{Container, SlotItem};
use shared::numeric::sat_u32;
use shared::protocol::{
    ClientMessage, EntityKind, EntityMove, EntityState, Pace, ServerMessage, UseTarget,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Default cap on client messages handled per player per tick; the rest are dropped.
pub const DEFAULT_MAX_INTENTS_PER_TICK: usize = 4;

#[derive(Clone)]
pub struct WorldConfig {
    pub spawn: TileCoord,
    /// Where a player who is knocked out may wake: the nearest of these, else the spawn.
    pub clinics: Vec<TileCoord>,
    /// Tile rectangles with a rule (`shared::zones`).
    pub zones: Vec<shared::zones::Zone>,
    /// Places each group has a copy of (`copies.rs`).
    pub instances: Vec<shared::instances::Instance>,
    /// The Exchange's numbers (`shared::exchange`); without them it is shut.
    pub exchange: Option<shared::exchange::Rules>,
    pub max_intents_per_player_per_tick: usize,
    /// Every player is autosaved once per this many ticks, staggered by connection id. 0 disables autosave.
    pub autosave_ticks: u64,
    /// Seeds the world's randomness: the same seed and inputs give the same world.
    pub seed: u64,
    /// Allows `::` commands. Only ever set for a developer's own server.
    pub dev: bool,
    /// Most other players shown to one: in a bigger crowd they see less far, and only the nearest. `None` is no limit.
    pub crowd: Option<usize>,
    /// A character stays a while when its player's line drops, and as long as it is in a fight.
    pub linger: bool,
    /// Operators' commands and `/report` (`orders.rs`).
    pub orders: bool,
    /// Where `::mark` keeps developer bookmarks (a dev server only); `None` keeps them in memory.
    pub marks_file: Option<std::path::PathBuf>,
}

/// Autosave interval from docs/design/persistence.md (60 s).
pub const DEFAULT_AUTOSAVE_TICKS: u64 = 100 * TICKS_PER_BEAT;
/// The longest notice of a jump (a minute); asking for more is shortened to it.
const MAX_JUMP_TICKS: u32 = 600;

/// Most players one player is shown on an online server.
pub const ONLINE_CROWD: usize = 200;

impl WorldConfig {
    /// The same world for many: see `crowd`.
    pub fn online(mut self) -> Self {
        self.crowd = Some(ONLINE_CROWD);
        self.linger = true;
        self.orders = true;
        self
    }
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            spawn: TileCoord::new(32, 32, 0),
            clinics: Vec::new(),
            zones: Vec::new(),
            instances: Vec::new(),
            exchange: None,
            max_intents_per_player_per_tick: DEFAULT_MAX_INTENTS_PER_TICK,
            autosave_ticks: DEFAULT_AUTOSAVE_TICKS,
            seed: 1,
            dev: false,
            crowd: None,
            linger: false,
            orders: false,
            marks_file: None,
        }
    }
}

/// One entry of a tick's input queue, in arrival order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WorldInput {
    Join(ConnId, Box<PlayerProfile>),
    Intent(ConnId, ClientMessage),
    /// They meant to go.
    Leave(ConnId),
    /// The line dropped, or they were cut off.
    Lost(ConnId),
    /// Somebody has signed in as the character of this canonical name, which is in the world already, with the rank and
    /// mute that sign-in found.
    TakeOver(
        ConnId,
        String,
        crate::persist::moderation::Rank,
        Option<u64>,
    ),
    /// From the desk: written down already.
    Order(orders::Order),
    /// Session moved to another region; drop local state without releasing the claim.
    HandoverAway(ConnId),
    /// Realm gate party mirror (member conn ids in leader-first order; empty = no party).
    PartySync(ConnId, Vec<u64>),
}

/// A message the world wants delivered to one connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outbound {
    pub conn: ConnId,
    pub msg: ServerMessage,
}

/// A player crossing a region border, ready to be handed to another region process.
#[derive(Clone, Debug)]
pub struct HandoverRequest {
    pub token: u64,
    pub session: u64,
    pub key: String,
    pub to_region: String,
    pub profile: PlayerProfile,
    pub rank: u8,
    pub mute_ticks: Option<u64>,
}

pub struct World {
    cfg: WorldConfig,
    tick: u64,
    /// With everything in it that is there at any stage; players go by their own (`stages.rs`).
    collision: CollisionMap,
    stages: scene::StageSet,
    players: BTreeMap<PlayerId, Player>,
    by_conn: BTreeMap<ConnId, PlayerId>,
    /// By entity id.
    npcs: BTreeMap<u32, Npc>,
    whereabouts: npc::Whereabouts,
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
    /// Names online, parties and invitations.
    social: social::Social,
    /// What waits for the desk, and what was said lately.
    orders: orders::Orders,
    /// Connections whose character another has taken over, old and new, for the tick runner.
    taken_over: Vec<(ConnId, ConnId)>,
    /// Requests to trade and trades under way.
    trades: trade::Trades,
    /// Everyone's offers and what things have gone for.
    exchange: exchange::Market,
    /// Accepted this tick, not yet delivered.
    said: Vec<chat::Said>,
    item_info: BTreeMap<u32, scene::ItemInfo>,
    /// What each item is called, by content id.
    item_titles: BTreeMap<u32, String>,
    /// By ground id.
    ground: BTreeMap<u32, items::Lying>,
    next_ground: u32,
    spawns: Vec<items::Spawn>,
    /// Log lines that belong to no character's save.
    audit: Vec<AuditEntry>,
    /// By content id.
    shops: BTreeMap<u32, shelf::Shelf>,
    /// The shops that are buy-back counters, and how many times the usual price each asks.
    buy_backs: BTreeMap<u32, u32>,
    /// The item that shops take and pay.
    currency: u32,
    /// The buy or sell a script is being asked about, until it has traded.
    trading: Option<shelf::Ask>,
    /// Who is being knocked out while their `death` handler runs, and the audit lines so far.
    dying: Option<(PlayerId, Vec<AuditEntry>)>,
    /// By content id.
    var_info: BTreeMap<u32, scene::VarInfo>,
    /// The variable holding a player's combat style.
    combat_style: Option<u32>,
    auto_retaliate: Option<u32>,
    playtime: Option<u32>,
    record: scene::Record,
    /// By content id.
    recipes: BTreeMap<u32, scene::Recipe>,
    /// What levels.
    stats: shared::stats::StatTable,
    /// How big the containers are and what their slots are called.
    layout: shared::containers::Layout,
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
    /// Scripts the world ended that an `interrupt` handler may still answer: who, the event key, why.
    interrupted: Vec<(PlayerId, String, &'static str)>,
    /// The exchanges of the work run that is executing, not yet saved.
    turn: Option<runs::Turn>,
    /// The most scripts one tick may resume (ADR 0032). One always runs.
    script_budget: u32,
    /// How many scripts this tick has resumed.
    script_runs: u32,
    /// Resumes put off to a later tick because the budget was spent, over the whole run.
    script_deferred: u64,
    /// Scripts the engine started for creatures that are still waiting, by owner and event.
    runs: BTreeMap<(u32, crate::script::EventKind), runs::Run>,
    /// Events raised while a run was executing, with their depth in the chain, to start when it has finished.
    raised: VecDeque<(runs::Raised, u8)>,
    /// The depth of the run that is executing, or `None` outside any.
    run_depth: Option<u8>,
    /// Events dropped for being too far down a chain of runs answering each other.
    chain_dropped: u64,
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
    /// Placed objects with nothing left to give for now.
    exhaustion: exhaustion::Exhaustion,
    /// What happened in fights this tick, told in stage 8.
    combat_events: Vec<combat::Event>,
    /// Messages made outside any stage that has an outbound list, sent with the fight's news.
    pending_out: Vec<Outbound>,
    /// NPCs that died and will be back.
    respawning: Vec<combat::Respawn>,
    /// By content id.
    /// What `::spawn` can make, by name.
    bestiary: BTreeMap<String, SceneNpc>,
    /// Entity ids of the NPCs it made.
    spawned: BTreeSet<u32>,
    copies: copies::Copies,
    /// `::mark` bookmarks, by name.
    marks: BTreeMap<String, TileCoord>,
    /// `::save` savestates when there is no folder to keep them in, by name.
    dev_states: BTreeMap<String, String>,
    /// Region this world process owns (None = single-process/local mode).
    region_id: Option<String>,
    regions: Option<shared::regions::RegionMap>,
    handovers: Vec<HandoverRequest>,
    handover_seen: BTreeSet<u64>,
    next_handover_token: u64,
    handover_tx: Option<std::sync::mpsc::SyncSender<HandoverRequest>>,
}

impl World {
    pub fn new(cfg: WorldConfig, collision: CollisionMap) -> World {
        World::with_scene(cfg, collision, Scene::default())
    }

    /// Mark this world as owning one region (online stage 5). Border crossings become handovers.
    pub fn set_region(&mut self, id: String, regions: shared::regions::RegionMap) {
        self.region_id = Some(id);
        self.regions = Some(regions);
    }

    /// Where to send border handovers (online stage 5).
    pub fn set_handover_tx(&mut self, tx: std::sync::mpsc::SyncSender<HandoverRequest>) {
        self.handover_tx = Some(tx);
    }

    pub fn with_scene(cfg: WorldConfig, collision: CollisionMap, mut scene: Scene) -> World {
        let mut rng = Rng(cfg.seed);
        let mut copies = copies::Copies::default();
        copies.keep(&mut scene.npcs, &cfg.instances);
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
                let keeper = scene_npc_keeping(npcs.values(), id);
                let times = scene.shop_times.get(&id).copied();
                (id, shelf::Shelf::new(keeper, stock, times))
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
            stages: scene.stages,
            players: BTreeMap::new(),
            by_conn: BTreeMap::new(),
            next_player: sat_u32(npcs.len()).saturating_add(1),
            npcs,
            whereabouts: npc::Whereabouts::default(),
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
            social: social::Social::default(),
            orders: Default::default(),
            taken_over: Vec::new(),
            trades: trade::Trades::default(),
            exchange: exchange::Market::default(),
            said: Vec::new(),
            item_info: scene.items,
            item_titles: scene.titles,
            ground: BTreeMap::new(),
            next_ground: 1,
            spawns,
            audit: Vec::new(),
            shops,
            buy_backs: scene.buy_backs.clone(),
            currency: scene.currency,
            trading: None,
            dying: None,
            var_info: scene.vars,
            combat_style: scene.combat_style,
            auto_retaliate: scene.auto_retaliate,
            playtime: scene.playtime,
            record: scene.record,
            stats: scene.stats,
            layout: scene.layout,
            unlocks: scene.unlocks,
            recipes: scene.recipes,
            scripts: None,
            pending_scripts: None,
            script_revision: 0,
            talks: BTreeMap::new(),
            talks_closed: Vec::new(),
            interrupted: Vec::new(),
            turn: None,
            script_budget: dialogue::SCRIPT_BUDGET,
            script_runs: 0,
            script_deferred: 0,
            runs: BTreeMap::new(),
            raised: VecDeque::new(),
            run_depth: None,
            chain_dropped: 0,
            next_line: 0,
            reload_wanted: false,
            notices: Vec::new(),
            timers: BTreeMap::new(),
            jumped: BTreeSet::new(),
            exhaustion: exhaustion::Exhaustion::default(),
            combat_events: Vec::new(),
            pending_out: Vec::new(),
            respawning: Vec::new(),
            bestiary: scene.bestiary,
            spawned: BTreeSet::new(),
            copies,
            marks,
            dev_states: BTreeMap::new(),
            region_id: None,
            regions: None,
            handovers: Vec::new(),
            handover_seen: BTreeSet::new(),
            next_handover_token: 1,
            handover_tx: None,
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
        self.script_runs = 0;
        let mut out = Vec::new();
        for player in self.players.values_mut() {
            player.busy = player.busy.saturating_sub(1);
        }
        self.stage_input(inputs, &mut out);
        // Before anything can open a new conversation, or its window would be closed again.
        self.close_talks(&mut out);
        self.run_interrupts(&mut out);
        self.apply_pending_scripts();
        self.send_notices(&mut out);
        self.clock.lap(clock::INPUT);
        // Before work, so that nobody gets a turn at something that has just gone.
        self.stage_exhaustion();
        self.stage_timers(&mut out);
        // Before new actions, so that work started this tick waits its whole turn.
        self.stage_actions(&mut out);
        self.stage_dialogue(&mut out);
        self.stage_runs();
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
        // After fights and feet, so that what happened this tick ends a trade this tick.
        self.stage_trades(&mut out);
        self.stage_items();
        // After the fights, before the saves.
        self.stage_away(&mut out);
        self.stage_forget();
        self.stage_caches();
        self.stage_respawns();
        self.stage_copies();
        self.stage_shops();
        self.stage_exchange(&mut out);
        self.stage_playtime();
        self.stage_autosave();
        self.clock.lap(clock::UPKEEP);
        // Before visibility changes, so that a death is seen by those who saw the fight.
        self.stage_progress();
        self.stage_combat_views(&mut out);
        self.stage_views(moves, &mut out);
        self.stage_item_views(&mut out);
        self.stage_exhaustion_views(&mut out);
        self.stage_cache_views(&mut out);
        self.stage_bank_views(&mut out);
        self.stage_shop_views(&mut out);
        self.stage_trade_views(&mut out);
        self.stage_exchange_views(&mut out);
        self.stage_make_views(&mut out);
        self.stage_skill_views(&mut out);
        self.stage_var_views(&mut out);
        self.stage_chat(&mut out);
        self.clock.lap(clock::VIEWS);
        out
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

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Pathfinds run during the most recent tick (diagnostics and the one-search-per-player bound).
    pub fn pathfinds_last_tick(&self) -> u32 {
        self.pathfinds_last_tick
    }
}

/// The name of whoever keeps shop `id`, for its messages.
fn scene_npc_keeping<'a>(npcs: impl IntoIterator<Item = &'a Npc>, id: u32) -> String {
    let keeper = npcs.into_iter().find(|n| n.scene.life.shop == Some(id));
    keeper.map_or_else(|| "The shop".to_string(), |n| n.scene.name.clone())
}
