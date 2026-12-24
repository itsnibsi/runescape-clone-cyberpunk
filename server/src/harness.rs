//! Tick-stepped test harness: drives a [`World`] for N ticks without sleeping or sockets.

use crate::script::{ScriptHost, read_sources};
use crate::world::demo::open_map;
use crate::world::player::{ConnId, PlayerProfile};
use crate::world::scene::Scene;
use crate::world::{Outbound, World, WorldConfig, WorldInput};
use shared::collision::CollisionMap;
use shared::constants::TICKS_PER_BEAT_U32;
use shared::content::Content;
use shared::coords::TileCoord;
use shared::inventory::SlotItem;
use shared::protocol::{ClientMessage, RecoveryCache};

/// The place of a worn slot in the shipped layout, for tests that wear things.
///
/// # Panics
/// On a name that is not a slot: a typo in a test.
#[must_use]
#[expect(clippy::unwrap_used, reason = "a typo in a test is the failure report")]
pub fn gear_slot(name: &str) -> usize {
    shared::containers::Layout::shipped()
        .gear_slot(name)
        .unwrap()
}

/// The place of an implant slot in the shipped layout.
///
/// # Panics
/// On a name that is not a slot.
#[must_use]
#[expect(clippy::unwrap_used, reason = "a typo in a test is the failure report")]
pub fn implant_slot(name: &str) -> usize {
    shared::containers::Layout::shipped()
        .implant_slot(name)
        .unwrap()
}

/// The shipped scripts of the game's rules (fighting, shops, banks, trams), and the content they are checked against, read
/// once.
fn combat_scripts() -> Option<(ScriptHost, Option<u32>)> {
    static CONTENT: std::sync::OnceLock<Option<Content>> = std::sync::OnceLock::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = CONTENT.get_or_init(|| Content::load(&root).ok()).as_ref()?;
    let sources = read_sources(&root).ok()?;
    let ours = |name: &str| {
        ["combat/", "shops/"].iter().any(|d| name.starts_with(d))
            || [
                "shared/combat.luau",
                "shared/prices.luau",
                "shared/tells.luau",
                "shared/words.luau",
                "objects/bank.luau",
                "objects/exchange.luau",
                "objects/trams.luau",
            ]
            .contains(&name)
    };
    let sources: Vec<_> = sources.into_iter().filter(|s| ours(&s.name)).collect();
    let host = ScriptHost::load(&sources, content).ok()?;
    Some((host, content.ids.id("var.combat_style")))
}

/// A test world plays by the game's rules, which are scripts: the shipped ones for fighting, shops, banks and trams, and only
/// those, so that the quests and conversations of the real world cannot answer an option a test scene happens to share
/// with them.
fn install_combat_scripts(world: &mut World) {
    if let Some((host, style)) = combat_scripts() {
        world.set_scripts_quietly(host, style);
    }
}

pub struct TestWorld {
    pub world: World,
    /// When set, keeps what each tick is given, as the tick runner does for `::trace capture`.
    pub recorder: Option<crate::repro::Recorder>,
    queued: Vec<WorldInput>,
    next_conn: u64,
    next_character: i64,
    spawn: TileCoord,
}

impl TestWorld {
    /// An already built world, such as one from `setup::build_world`.
    pub fn from_world(world: World) -> Self {
        let spawn = world.spawn();
        Self {
            world,
            recorder: None,
            queued: Vec::new(),
            next_conn: 1,
            next_character: 1,
            spawn,
        }
    }

    /// Open ground, default spawn `(32, 32, 0)`.
    pub fn new() -> Self {
        Self::with_map(WorldConfig::default(), open_map())
    }

    pub fn with_map(cfg: WorldConfig, map: CollisionMap) -> Self {
        Self::with_scene(cfg, map, Scene::default())
    }

    pub fn with_scene(cfg: WorldConfig, map: CollisionMap, scene: Scene) -> Self {
        let cfg_spawn = cfg.spawn;
        let mut world = World::with_scene(cfg, map, scene);
        install_combat_scripts(&mut world);
        Self {
            world,
            recorder: None,
            queued: Vec::new(),
            next_conn: 1,
            next_character: 1,
            spawn: cfg_spawn,
        }
    }

    /// Queue a join for the next tick and return the new connection's id.
    pub fn join(&mut self) -> ConnId {
        let conn = ConnId(self.next_conn);
        self.join_as(&format!("Player {}", conn.0), self.spawn)
    }

    /// Queue a join of a named character saved at `position`.
    pub fn join_as(&mut self, name: &str, position: TileCoord) -> ConnId {
        let conn = ConnId(self.next_conn);
        self.next_conn += 1;
        let character_id = self.next_character;
        self.next_character += 1;
        let profile = PlayerProfile {
            character_id,
            name: name.to_string(),
            position,
            layout: String::new(),
            inventory: Vec::new(),
            worn: Vec::new(),
            bank: Vec::new(),
            implants: Vec::new(),
            charge: shared::implant::CHARGE_MAX,
            known_stops: None,
            lost: Vec::new(),
            ignored: Vec::new(),
            vars: Vec::new(),
            skills: Vec::new(),
            pools: Vec::new(),
            cache: None,
            arrive: false,
            rank: crate::persist::moderation::Rank::Player,
            muted_until: None,
        };
        self.queued.push(WorldInput::Join(conn, Box::new(profile)));
        conn
    }

    /// Queue a join of a named character saved at `position`, with the rest of the save as `change` leaves it.
    pub fn join_with(
        &mut self,
        name: &str,
        position: TileCoord,
        change: impl FnOnce(&mut PlayerProfile),
    ) -> ConnId {
        let conn = self.join_as(name, position);
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            change(profile);
        }
        conn
    }

    /// Queue a join of a character entering the world for the first time.
    pub fn join_arriving(&mut self) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.arrive = true;
        }
        conn
    }

    /// Queue a join of a character who has walked to only these Line stops (by board id).
    pub fn join_knowing_stops(&mut self, stops: &[u32]) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.known_stops = Some(stops.to_vec());
        }
        conn
    }

    /// Queue a join of a character saved wearing `(gear slot, item)` pairs.
    pub fn join_wearing(&mut self, worn: &[(u8, u32)]) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            let worn = worn.iter().map(|&(slot, item)| SlotItem {
                slot,
                item,
                count: 1,
            });
            profile.worn = worn.collect();
        }
        conn
    }

    /// Queue a join of a character saved with `(implant slot, item)` pairs fitted and this charge.
    pub fn join_with_implants(&mut self, implants: &[(u8, u32)], charge: u8) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            let implants = implants.iter().map(|&(slot, item)| SlotItem {
                slot,
                item,
                count: 1,
            });
            profile.implants = implants.collect();
            profile.charge = charge;
        }
        conn
    }

    /// Queue a join at `position` of a character with `(slot, item, count)` already in the bank.
    pub fn join_banking(&mut self, position: TileCoord, bank: &[(u8, u32, u32)]) -> ConnId {
        let conn = self.join_as("Saver", position);
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            let bank = bank
                .iter()
                .map(|&(slot, item, count)| SlotItem { slot, item, count });
            profile.bank = bank.collect();
        }
        conn
    }

    /// Queue a join at `position` of a character already carrying `(slot, item, count)`.
    pub fn join_carrying(&mut self, position: TileCoord, items: &[(u8, u32, u32)]) -> ConnId {
        let conn = self.join_as("Carrier", position);
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            let items = items
                .iter()
                .map(|&(slot, item, count)| SlotItem { slot, item, count });
            profile.inventory = items.collect();
        }
        conn
    }

    /// Queue a join of a character saved with this much health.
    pub fn join_with_health(&mut self, health: u32) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.pools = vec![(
                shared::numeric::sat_u8(shared::stats::StatId::CONSTITUTION.index()),
                health,
            )];
        }
        conn
    }

    /// Queue a join of a character saved with a recovery cache.
    pub fn join_with_cache(&mut self, cache: RecoveryCache) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.cache = Some(cache);
        }
        conn
    }

    /// Queue a join of a character saved with these `(skill, xp)` pairs.
    pub fn join_with_skills(&mut self, skills: &[(u8, u32)]) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.skills = skills.to_vec();
        }
        conn
    }

    /// Queue a join at `position` carrying `items` with these `(skill, xp)` pairs.
    pub fn join_carrying_with_skills(
        &mut self,
        position: TileCoord,
        items: &[(u8, u32, u32)],
        skills: &[(u8, u32)],
    ) -> ConnId {
        let conn = self.join_carrying(position, items);
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.skills = skills.to_vec();
        }
        conn
    }

    /// Queue a join of a character saved with these `(var, value)` pairs.
    pub fn join_with_vars(&mut self, vars: &[(u32, i32)]) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.vars = vars.to_vec();
        }
        conn
    }

    /// Queue a join of a character carrying `(slot, item, count)` and saved with these `(var, value)` pairs.
    pub fn join_carrying_with_vars(
        &mut self,
        position: TileCoord,
        items: &[(u8, u32, u32)],
        vars: &[(u32, i32)],
    ) -> ConnId {
        let conn = self.join_carrying(position, items);
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.vars = vars.to_vec();
        }
        conn
    }

    /// Queue a join of a character saved with an interface `layout`.
    pub fn join_with_layout(&mut self, layout: &str) -> ConnId {
        let conn = self.join();
        if let Some(WorldInput::Join(_, profile)) = self.queued.last_mut() {
            profile.layout = layout.to_string();
        }
        conn
    }

    /// The most recently queued input, for adjusting a join before it runs.
    pub fn queued_last_mut(&mut self) -> Option<&mut WorldInput> {
        self.queued.last_mut()
    }

    /// Queue a second join for an existing connection (the world must ignore it).
    pub fn queued_join_again(&mut self, conn: ConnId) {
        let profile = PlayerProfile::guest(conn, self.spawn);
        self.queued.push(WorldInput::Join(conn, Box::new(profile)));
    }

    pub fn send(&mut self, conn: ConnId, msg: ClientMessage) {
        self.queued.push(WorldInput::Intent(conn, msg));
    }

    pub fn walk(&mut self, conn: ConnId, x: i32, y: i32, run: bool) {
        self.send(conn, ClientMessage::WalkTo { x, y, run });
    }

    pub fn leave(&mut self, conn: ConnId) {
        self.queued.push(WorldInput::Leave(conn));
    }

    /// The line of `conn` drops.
    pub fn lose(&mut self, conn: ConnId) {
        self.queued.push(WorldInput::Lost(conn));
    }

    /// Somebody signs in as `name`, who is in the world already. Returns the new connection's id.
    pub fn take_over(&mut self, name: &str) -> ConnId {
        let conn = ConnId(self.next_conn);
        self.next_conn += 1;
        let key = shared::names::canonical_key(name);
        let rank = crate::persist::moderation::Rank::Player;
        self.queued
            .push(WorldInput::TakeOver(conn, key, rank, None));
        conn
    }

    /// Queue what the desk has decided.
    pub fn order(&mut self, order: crate::world::orders::Order) {
        self.queued.push(WorldInput::Order(order));
    }

    /// Queue any input as it is.
    pub fn queue(&mut self, input: WorldInput) {
        self.queued.push(input);
    }

    /// Run one tick with everything queued so far.
    pub fn step_one(&mut self) -> Vec<Outbound> {
        let inputs = std::mem::take(&mut self.queued);
        if let Some(recorder) = &mut self.recorder {
            recorder.record(self.world.tick_count(), &inputs);
        }
        self.world.tick(inputs)
    }

    /// Run `n` ticks; queued inputs go into the first. Returns all outbound messages in order.
    pub fn step(&mut self, n: u32) -> Vec<Outbound> {
        (0..n).flat_map(|_| self.step_one()).collect()
    }

    /// Run one beat of ticks: the time a walked tile takes.
    pub fn beat(&mut self) -> Vec<Outbound> {
        self.beats(1)
    }

    pub fn beats(&mut self, n: u32) -> Vec<Outbound> {
        self.step(n * TICKS_PER_BEAT_U32)
    }

    /// Teleport an existing player (takes effect immediately, before the next tick).
    pub fn tele(&mut self, conn: ConnId, x: i32, y: i32) {
        let id = self
            .world
            .player_for(conn)
            .expect("connection has a player");
        self.world.teleport(id, TileCoord::new(x, y, 0));
    }

    pub fn pos(&self, conn: ConnId) -> TileCoord {
        let id = self
            .world
            .player_for(conn)
            .expect("connection has a player");
        self.world.player_pos(id).expect("player exists")
    }

    pub fn digest(&self) -> u64 {
        self.world.digest()
    }
}

impl Default for TestWorld {
    fn default() -> Self {
        Self::new()
    }
}
