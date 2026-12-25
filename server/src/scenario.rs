//! Data-driven scenarios: a fixture, ordered steps and expectations, run against the real content, scripts and map
//! on the tick-stepped [`TestWorld`]. Every run yields a timeline of `[tick/beat]` events that is identical for the
//! same scenario and seed.
//!
//! Format: see `server/tests/scenarios/*.toml`. Items, vars, objects and abilities are content keys; skills are
//! `StatId` names. Dev commands (`::item`, `::die`, ...) work through the `say` step because scenarios run a dev world.

use crate::harness::TestWorld;
use crate::persist::snapshot::CharacterSnapshot;
use crate::persist::sqlite::SqliteStore;
use crate::persist::{AccountRepo, CharacterRepo};
use crate::script::{ScriptHost, ScriptSource, read_sources};
use crate::world::player::{ConnId, PlayerId, PlayerProfile};
use crate::world::scene::Scene;
use crate::world::{WorldConfig, WorldInput};
use serde::{Deserialize, Serialize};
use shared::constants::TICKS_PER_BEAT;
use shared::content::Content;
use shared::coords::TileCoord;
use shared::numeric::{sat_u8, sat_u32};
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatTable;
use std::collections::BTreeMap;
use std::path::Path;

/// Ticks a single step is given to settle before the next begins.
const SETTLE_TICKS: u32 = 12;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "one")]
    pub seed: u64,
    pub start: Start,
    #[serde(default, rename = "step")]
    pub steps: Vec<Step>,
    #[serde(default, rename = "expect")]
    pub expects: Vec<Expectation>,
}

fn one() -> u64 {
    1
}

/// Whether a name is the key of something that stands in the maps rather than of an anchor.
fn is_placed_key(name: &str) -> bool {
    name.starts_with("npc.") || name.starts_with("object.")
}

/// Where a scenario's player starts.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum StartAt {
    Tile([i32; 3]),
    Anchor(String),
}

impl StartAt {
    pub fn tile(&self) -> Result<TileCoord, String> {
        match self {
            StartAt::Tile(at) => {
                let plane = i8::try_from(at[2]).map_err(|_| format!("bad plane {}", at[2]))?;
                Ok(TileCoord::new(at[0], at[1], i16::from(plane)))
            }
            StartAt::Anchor(name) => shared::anchors::find(name)
                .map(shared::anchors::Anchor::tile)
                .ok_or_else(|| format!("no anchor `{name}`")),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// `[x, y, level]`, the name of an anchor (`"junction.bank"`, `"acres"`), or the key of an NPC or object to start
    /// beside (`"npc.dockhand_mara"`). Prefer a key: it survives the town being rebuilt.
    pub at: StartAt,
    /// XP by skill name.
    #[serde(default)]
    pub skills: BTreeMap<String, u32>,
    /// Item key to count, placed in the first free slots in key order.
    #[serde(default)]
    pub items: BTreeMap<String, u32>,
    /// Var key to value.
    #[serde(default)]
    pub vars: BTreeMap<String, i32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    /// Talk to an NPC by name, answering each offered choice with the next of `picks`.
    Talk {
        npc: String,
        #[serde(default)]
        picks: Vec<u8>,
    },
    /// Click an NPC's option (the first by default), such as Fish or Attack, then let `wait` ticks pass.
    UseNpc {
        npc: String,
        #[serde(default)]
        option: u8,
        #[serde(default)]
        wait: u32,
    },
    /// Click an object's option (the first by default), then let `wait` ticks pass. Without `at`, the nearest one to
    /// the player spawn.
    Interact {
        object: String,
        #[serde(default)]
        at: Option<[i32; 2]>,
        #[serde(default)]
        option: u8,
        #[serde(default)]
        wait: u32,
    },
    Teleport {
        to: [i32; 3],
    },
    SetVar {
        var: String,
        value: i32,
    },
    /// Chat text or a dev command such as `::die`.
    Say {
        text: String,
    },
    /// Ask a station to make a recipe `amount` times (open the station with `interact` first).
    Make {
        recipe: String,
        #[serde(default = "one32")]
        amount: u32,
        #[serde(default)]
        wait: u32,
    },
    /// Call a tram to the stop whose board is this object, and let it ride.
    Ride {
        stop: String,
        #[serde(default)]
        wait: u32,
    },
    /// Put on or fit an item from the inventory.
    Equip {
        item: String,
    },
    Ability {
        ability: String,
    },
    /// Put everything of an item into the open bank (or `amount` of it).
    Deposit {
        item: String,
        amount: Option<u32>,
    },
    Withdraw {
        item: String,
        amount: u32,
    },
    RecoverCache,
    /// Log out and back in: the character is written to a real (in-memory) SQLite database and loaded from it.
    Relog,
    /// Let `ticks` ticks pass.
    Wait {
        ticks: u32,
    },
}

fn one32() -> u32 {
    1
}

/// An expectation, checked once `after` steps have run (default: after all of them).
#[derive(Debug, Clone, Deserialize)]
pub struct Expectation {
    pub after: Option<usize>,
    #[serde(flatten)]
    pub what: Expect,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Expect {
    Var {
        var: String,
        eq: i32,
    },
    Item {
        item: String,
        count: Option<u32>,
        at_least: Option<u32>,
    },
    Banked {
        banked: String,
        count: u32,
    },
    Worn {
        worn: String,
    },
    Xp {
        skill: String,
        at_least: u32,
    },
    Charge {
        charge: u8,
    },
    Cache {
        cache: bool,
    },
    Pos {
        pos: [i32; 2],
    },
    /// Some line of the timeline contains this text.
    Said {
        said: String,
    },
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub beat: u64,
    pub text: String,
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}/{}] {}", self.tick, self.beat, self.text)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    pub name: String,
    pub timeline: Vec<Event>,
    /// The player's final save, as the database would hold it.
    pub snapshot: String,
    /// Expectations that did not hold.
    pub failures: Vec<String>,
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }

    pub fn timeline_text(&self) -> String {
        let lines: Vec<String> = self.timeline.iter().map(Event::to_string).collect();
        lines.join("\n")
    }
}

pub fn parse(text: &str) -> Result<Scenario, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

/// Every `*.toml` scenario under `dir`, by file name.
pub fn load_dir(dir: &Path) -> Result<Vec<Scenario>, String> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            parse(&text).map_err(|e| format!("{}: {e}", p.display()))
        })
        .collect()
}

struct Run {
    /// Where the objects that steps name without a tile stand.
    placed: BTreeMap<String, TileCoord>,
    w: TestWorld,
    content: Content,
    scene: Scene,
    conn: ConnId,
    timeline: Vec<Event>,
    /// Var keys by content id, to read `VARS` lines.
    var_keys: BTreeMap<u32, String>,
    /// Opened on the first relog.
    db: Option<(tokio::runtime::Runtime, SqliteStore, i64)>,
}

impl Run {
    fn key(&self, key: &str) -> Result<u32, String> {
        self.content
            .ids
            .id(key)
            .ok_or_else(|| format!("unknown content key `{key}`"))
    }

    fn log(&mut self, text: String) {
        let tick = self.w.world.tick_count();
        self.timeline.push(Event {
            tick,
            beat: tick / TICKS_PER_BEAT,
            text,
        });
    }

    /// Step `n` ticks, logging what the player is told along the way.
    fn step(&mut self, n: u32) -> Vec<ServerMessage> {
        let mut heard = Vec::new();
        for _ in 0..n {
            let out = self.w.step_one();
            let conn = self.conn;
            for o in out.into_iter().filter(|o| o.conn == conn) {
                if let Some(line) = describe(&o.msg, &self.var_keys) {
                    self.log(line);
                }
                heard.push(o.msg);
            }
            // What each script resume cost, of the `BUDGET` interrupts it is allowed.
            let costs = self.w.world.take_script_costs();
            if let Some(most) = costs.iter().max() {
                let total: u64 = costs.iter().sum();
                let (runs, budget) = (costs.len(), crate::script::BUDGET);
                self.log(format!(
                    "SCRIPT {runs} resume(s), {total} interrupts, most {most}/{budget}"
                ));
            }
        }
        heard
    }

    fn send_for(&mut self, msg: ClientMessage, ticks: u32) -> Vec<ServerMessage> {
        self.w.send(self.conn, msg);
        self.step(ticks.max(1))
    }

    fn send(&mut self, msg: ClientMessage) -> Vec<ServerMessage> {
        self.send_for(msg, SETTLE_TICKS)
    }

    fn player(&self) -> PlayerId {
        self.w.world.player_for(self.conn).expect("player joined")
    }

    fn snapshot(&self) -> CharacterSnapshot {
        let saves = self.w.world.saves_for_all();
        saves
            .into_iter()
            .next()
            .and_then(|save| save.snapshot)
            .expect("a save for the player")
    }

    /// The entity of the NPC called `npc` standing nearest the player (several share a name).
    fn npc_entity(&self, npc: &str) -> Result<u32, String> {
        let here = self.snapshot().position;
        let dist = |p: TileCoord| (p.x - here.x).abs() + (p.y - here.y).abs();
        let (index, _) = self
            .scene
            .npcs
            .iter()
            .enumerate()
            .filter(|(_, n)| n.name == npc)
            .min_by_key(|(_, n)| dist(n.pos))
            .ok_or_else(|| format!("no NPC named `{npc}`"))?;
        Ok(sat_u32(index).saturating_add(1))
    }

    /// The slot in the inventory holding `item`.
    fn slot_of(&self, item: u32) -> Result<u8, String> {
        self.snapshot()
            .inventory
            .iter()
            .find(|s| s.item == item)
            .map(|s| s.slot)
            .ok_or_else(|| format!("item {item} is not in the inventory"))
    }

    fn relog(&mut self) -> Result<(), String> {
        let snapshot = self.snapshot();
        let name = "Scenario";
        if self.db.is_none() {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?;
            let store = rt
                .block_on(SqliteStore::open(Path::new(":memory:")))
                .map_err(|e| e.to_string())?;
            let id = rt
                .block_on(async {
                    let account = store.find_or_create(name, "scenario", 0).await?;
                    store
                        .load_or_create(&account, name, "scenario", 0, snapshot.clone())
                        .await
                })
                .map_err(|e| e.to_string())?
                .id;
            self.db = Some((rt, store, id));
        }
        let (rt, store, id) = self.db.as_ref().expect("opened above");
        let loaded = rt
            .block_on(async {
                store.save(*id, &snapshot, &[], 0).await?;
                let account = store.find_or_create(name, "scenario", 0).await?;
                store
                    .load_or_create(&account, name, "scenario", 0, snapshot.clone())
                    .await
            })
            .map_err(|e| e.to_string())?;
        self.log("RELOG saved and logged out".into());
        self.w.leave(self.conn);
        self.step(2);
        let c = loaded.snapshot;
        let conn = self.w.join_as(name, c.position);
        if let Some(WorldInput::Join(_, profile)) = self.w.queued_last_mut() {
            **profile = PlayerProfile {
                character_id: loaded.id,
                name: loaded.name,
                position: c.position,
                layout: c.layout,
                inventory: c.inventory,
                worn: c.worn,
                bank: c.bank,
                implants: c.implants,
                charge: c.charge,
                known_stops: c.known_stops,
                lost: c.lost,
                ignored: c.ignored,
                vars: c.vars,
                skills: c.skills,
                pools: c.pools,
                cache: c.cache,
                arrive: false,
                rank: Default::default(),
                muted_until: None,
            };
        }
        self.conn = conn;
        self.step(2);
        self.log("RELOG logged back in from the database".into());
        Ok(())
    }

    fn apply(&mut self, step: &Step) -> Result<(), String> {
        match step {
            Step::Talk { npc, picks } => {
                self.log(format!("STEP talk {npc}"));
                let entity = self.npc_entity(npc)?;
                let mut picks = picks.iter();
                let mut next = ClientMessage::InteractNpc {
                    entity,
                    option: 0,
                    run: false,
                };
                loop {
                    let heard = self.send(next);
                    let answer = heard.iter().rev().find_map(|m| match m {
                        ServerMessage::DialogueSay { seq, .. } => {
                            Some(ClientMessage::DialogueContinue { seq: *seq })
                        }
                        ServerMessage::DialogueChoices { seq, .. } => {
                            Some(ClientMessage::DialogueChoose {
                                seq: *seq,
                                option: *picks.next()?,
                            })
                        }
                        _ => None,
                    });
                    match answer {
                        Some(a) => next = a,
                        None => break,
                    }
                }
                if picks.next().is_some() {
                    return Err(format!("a pick for `{npc}` was never offered"));
                }
            }
            Step::UseNpc { npc, option, wait } => {
                self.log(format!("STEP use {npc} option {option}"));
                let entity = self.npc_entity(npc)?;
                let msg = ClientMessage::InteractNpc {
                    entity,
                    option: *option,
                    run: false,
                };
                self.send_for(msg, SETTLE_TICKS.max(*wait));
            }
            Step::Interact {
                object,
                at,
                option,
                wait,
            } => {
                let at = match at {
                    Some(at) => *at,
                    None => {
                        let tile = *self
                            .placed
                            .get(object)
                            .ok_or_else(|| format!("no `{object}` found"))?;
                        [tile.x, tile.y]
                    }
                };
                self.log(format!("STEP interact {object} at {at:?}"));
                let id = self.key(object)?;
                let msg = ClientMessage::InteractObject {
                    object: id,
                    x: at[0],
                    y: at[1],
                    option: *option,
                    run: false,
                };
                self.send_for(msg, SETTLE_TICKS.max(*wait));
            }
            Step::Teleport { to } => {
                self.log(format!("STEP teleport {to:?}"));
                let id = self.player();
                let plane = i8::try_from(to[2]).map_err(|_| format!("bad plane {}", to[2]))?;
                self.w
                    .world
                    .teleport(id, TileCoord::new(to[0], to[1], i16::from(plane)));
                self.step(2);
            }
            Step::SetVar { var, value } => {
                self.log(format!("STEP set {var} = {value}"));
                let (id, player) = (self.key(var)?, self.player());
                self.w.world.set_var(player, id, *value, 0);
                self.step(2);
            }
            Step::Say { text } => {
                self.log(format!("STEP say {text}"));
                self.send_for(ClientMessage::Say { text: text.clone() }, 3);
            }
            Step::Make {
                recipe,
                amount,
                wait,
            } => {
                self.log(format!("STEP make {amount} x {recipe}"));
                let recipe = self.key(recipe)?;
                let msg = ClientMessage::Make {
                    recipe,
                    amount: *amount,
                };
                self.send_for(msg, SETTLE_TICKS.max(*wait));
            }
            Step::Ride { stop, wait } => {
                self.log(format!("STEP ride to {stop}"));
                let stop = self.key(stop)?;
                self.send_for(ClientMessage::Ride { stop }, SETTLE_TICKS.max(*wait));
            }
            Step::Equip { item } => {
                self.log(format!("STEP equip {item}"));
                let slot = self.slot_of(self.key(item)?)?;
                self.send_for(ClientMessage::Equip { slot }, 3);
            }
            Step::Ability { ability } => {
                self.log(format!("STEP ability {ability}"));
                let ability = self.key(ability)?;
                self.send_for(ClientMessage::UseAbility { ability }, 3);
            }
            Step::Deposit { item, amount } => {
                self.log(format!("STEP deposit {item}"));
                let slot = self.slot_of(self.key(item)?)?;
                let amount = amount.unwrap_or(u32::MAX);
                self.send_for(ClientMessage::Deposit { slot, amount }, 3);
            }
            Step::Withdraw { item, amount } => {
                self.log(format!("STEP withdraw {amount} x {item}"));
                let id = self.key(item)?;
                let slot = self
                    .snapshot()
                    .bank
                    .iter()
                    .find(|s| s.item == id)
                    .map(|s| s.slot)
                    .ok_or_else(|| format!("{item} is not in the bank"))?;
                self.send_for(
                    ClientMessage::Withdraw {
                        slot,
                        item: id,
                        amount: *amount,
                    },
                    3,
                );
            }
            Step::RecoverCache => {
                self.log("STEP recover cache".into());
                self.send_for(ClientMessage::RecoverCache { run: true }, 60);
            }
            Step::Relog => self.relog()?,
            Step::Wait { ticks } => {
                self.log(format!("STEP wait {ticks}"));
                self.step(*ticks);
            }
        }
        Ok(())
    }

    fn check(&self, e: &Expect) -> Result<Option<String>, String> {
        let snap = self.snapshot();
        let held = |list: &[shared::inventory::SlotItem], id: u32| -> u32 {
            list.iter().filter(|s| s.item == id).map(|s| s.count).sum()
        };
        Ok(match e {
            Expect::Var { var, eq } => {
                let id = self.key(var)?;
                let got = snap.vars.iter().find(|v| v.0 == id).map_or(0, |v| v.1);
                (got != *eq).then(|| format!("{var}: expected {eq}, got {got}"))
            }
            Expect::Item {
                item,
                count,
                at_least,
            } => {
                let got = held(&snap.inventory, self.key(item)?);
                match (count, at_least) {
                    (Some(n), _) if got != *n => Some(format!("{item}: expected {n}, got {got}")),
                    (_, Some(n)) if got < *n => {
                        Some(format!("{item}: expected at least {n}, got {got}"))
                    }
                    (None, None) => Some(format!("{item}: expectation needs count or at_least")),
                    _ => None,
                }
            }
            Expect::Banked { banked, count } => {
                let got = held(&snap.bank, self.key(banked)?);
                (got != *count).then(|| format!("banked {banked}: expected {count}, got {got}"))
            }
            Expect::Worn { worn } => {
                let id = self.key(worn)?;
                let on = held(&snap.worn, id) + held(&snap.implants, id);
                (on == 0).then(|| format!("{worn} is not worn or fitted"))
            }
            Expect::Xp { skill, at_least } => {
                let stats = StatTable::new(&self.content.defs).unwrap_or_default();
                let stat = stats
                    .id_named(skill)
                    .ok_or_else(|| format!("unknown skill `{skill}`"))?;
                let index = sat_u8(stat.index());
                let got = snap
                    .skills
                    .iter()
                    .find(|s| s.0 == index)
                    .map_or(stats.start_xp(stat), |s| s.1);
                (got < *at_least)
                    .then(|| format!("{skill} xp: expected at least {at_least}, got {got}"))
            }
            Expect::Charge { charge } => (snap.charge != *charge)
                .then(|| format!("charge: expected {charge}, got {}", snap.charge)),
            Expect::Cache { cache } => (snap.cache.is_some() != *cache)
                .then(|| format!("recovery cache: expected {cache}, got {}", !cache)),
            Expect::Pos { pos } => {
                let at = snap.position;
                (at.x != pos[0] || at.y != pos[1])
                    .then(|| format!("position: expected {pos:?}, got ({}, {})", at.x, at.y))
            }
            Expect::Said { said } => {
                (!self.timeline.iter().any(|e| e.text.contains(said.as_str())))
                    .then(|| format!("nothing said `{said}`"))
            }
        })
    }
}

/// A timeline line for what the player is told, if it is worth recording.
fn describe(msg: &ServerMessage, var_keys: &BTreeMap<u32, String>) -> Option<String> {
    match msg {
        ServerMessage::DialogueSay { text, .. } => Some(format!("SAY {text}")),
        ServerMessage::GameMessage { text, .. } => Some(format!("MSG {text}")),
        ServerMessage::Vars { values } => {
            let named: Vec<String> = (values.iter())
                .map(|(id, v)| match var_keys.get(id) {
                    Some(key) => format!("{key}={v}"),
                    None => format!("#{id}={v}"),
                })
                .collect();
            Some(format!("VARS {}", named.join(" ")))
        }
        ServerMessage::Inventory { items } => Some(format!(
            "INV {}",
            items
                .iter()
                .map(|s| format!("{}x{}@{}", s.item, s.count, s.slot))
                .collect::<Vec<_>>()
                .join(" ")
        )),
        ServerMessage::Charge { percent } => Some(format!("CHARGE {percent}")),
        ServerMessage::CartStarted { to, steps, .. } => {
            Some(format!("CART to {to}, {steps} tiles"))
        }
        ServerMessage::RideStarted { to, steps, .. } => {
            Some(format!("RIDE to {to}, {steps} tiles"))
        }
        ServerMessage::BankOpened { .. } => Some("BANK opened".into()),
        ServerMessage::MakeOpened { .. } => Some("MAKE opened".into()),
        _ => None,
    }
}

/// The content folder as read, for any number of scenarios: reading it takes longer than most of them.
pub struct Loaded {
    content: Content,
    map: shared::map::WorldMap,
    sources: Vec<ScriptSource>,
}

impl Loaded {
    pub fn read(root: &Path) -> Result<Loaded, String> {
        let content = Content::load(root).map_err(|e| format!("{e:?}"))?;
        let map = shared::map::load_maps(root, &content.defs).map_err(|e| format!("{e:?}"))?;
        let sources = read_sources(root).map_err(|e| format!("{e:?}"))?;
        Ok(Loaded {
            content,
            map,
            sources,
        })
    }
}

/// Run one scenario against the content under `root`.
pub fn run(root: &Path, scenario: &Scenario) -> Result<Outcome, String> {
    run_on(&Loaded::read(root)?, scenario)
}

/// Run one scenario in a world of its own, made from content already read.
pub fn run_on(loaded: &Loaded, scenario: &Scenario) -> Result<Outcome, String> {
    let content = loaded.content.clone();
    let map = &loaded.map;
    let scene = Scene::new(&content, map);
    let host = ScriptHost::load(&loaded.sources, &content).map_err(|e| format!("{e:?}"))?;
    let spawn = match &scenario.start.at {
        StartAt::Anchor(key) if is_placed_key(key) => crate::find::beside(map, key)?,
        at => at.tile()?,
    };
    let mut placed = BTreeMap::new();
    for step in &scenario.steps {
        if let Step::Interact {
            object, at: None, ..
        } = step
        {
            placed.insert(object.clone(), crate::find::tile_of(map, object)?);
        }
    }
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn,
        seed: scenario.seed,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision.clone(), scene.clone());
    w.world.set_scripts(host);

    let key = |k: &str| {
        content
            .ids
            .id(k)
            .ok_or_else(|| format!("unknown content key `{k}`"))
    };
    let mut items = Vec::new();
    for (slot, (k, count)) in scenario.start.items.iter().enumerate() {
        items.push((sat_u8(slot), key(k)?, *count));
    }
    let stats = StatTable::new(&content.defs).unwrap_or_default();
    let mut skills: Vec<(u8, u32)> = Vec::new();
    for (name, xp) in &scenario.start.skills {
        let stat = stats
            .id_named(name)
            .ok_or_else(|| format!("unknown skill `{name}`"))?;
        skills.push((sat_u8(stat.index()), *xp));
    }
    let mut vars = Vec::new();
    for (k, value) in &scenario.start.vars {
        vars.push((key(k)?, *value));
    }
    let conn = w.join_carrying_with_skills(spawn, &items, &skills);
    if let Some(WorldInput::Join(_, profile)) = w.queued_last_mut() {
        profile.vars = vars;
    }
    let var_keys = (content.defs.vars.keys())
        .filter_map(|k| Some((content.ids.id(k)?, k.clone())))
        .collect();
    let mut run = Run {
        placed,
        w,
        content,
        scene,
        conn,
        timeline: Vec::new(),
        var_keys,
        db: None,
    };
    run.step(1);
    let mut failures = Vec::new();
    let mut check = |run: &mut Run, done: usize| -> Result<(), String> {
        let due = |e: &&Expectation| e.after.unwrap_or(scenario.steps.len()) == done;
        for e in scenario.expects.iter().filter(due) {
            if let Some(f) = run.check(&e.what)? {
                failures.push(format!("after step {done}: {f}"));
            }
        }
        Ok(())
    };
    check(&mut run, 0)?;
    for (i, step) in scenario.steps.iter().enumerate() {
        run.apply(step)?;
        check(&mut run, i + 1)?;
    }
    Ok(Outcome {
        name: scenario.name.clone(),
        snapshot: run.snapshot().to_json(),
        timeline: run.timeline,
        failures,
    })
}
