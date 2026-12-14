//! Data-driven scenarios: a fixture, ordered steps and expectations, run against the real content, scripts and map
//! on the tick-stepped [`TestWorld`]. Every run yields a timeline of `[tick/beat]` events that is identical for the
//! same scenario and seed.
//!
//! Format: see `server/tests/scenarios/*.toml`. Items, vars and objects are content keys; skills are `Skill` names.

use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use crate::world::player::ConnId;
use crate::world::scene::Scene;
use crate::world::{WorldConfig, WorldInput};
use serde::{Deserialize, Serialize};
use shared::constants::TICKS_PER_BEAT;
use shared::content::Content;
use shared::coords::TileCoord;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::skills::Skill;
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
    pub expects: Vec<Expect>,
}

fn one() -> u64 {
    1
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub at: [i32; 3],
    /// XP by skill name.
    #[serde(default)]
    pub skills: BTreeMap<Skill, u32>,
    /// Item key to count, placed in the first free slots in key order.
    #[serde(default)]
    pub items: BTreeMap<String, u32>,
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
    /// Use the first option of an object at a tile.
    Interact {
        object: String,
        at: [i32; 2],
    },
    Teleport {
        to: [i32; 3],
    },
    SetVar {
        var: String,
        value: i32,
    },
    /// Let `ticks` ticks pass.
    Wait {
        ticks: u32,
    },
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
        count: u32,
    },
    Xp {
        skill: Skill,
        at_least: u32,
    },
    /// The nth line (0-based) of the timeline contains this text.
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
    w: TestWorld,
    content: Content,
    scene: Scene,
    conn: ConnId,
    timeline: Vec<Event>,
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
                if let Some(line) = describe(&o.msg) {
                    self.log(line);
                }
                heard.push(o.msg);
            }
        }
        heard
    }

    fn send(&mut self, msg: ClientMessage) -> Vec<ServerMessage> {
        self.w.send(self.conn, msg);
        self.step(SETTLE_TICKS)
    }

    fn player(&self) -> crate::world::player::PlayerId {
        self.w.world.player_for(self.conn).expect("player joined")
    }

    fn snapshot(&self) -> crate::persist::snapshot::CharacterSnapshot {
        let saves = self.w.world.saves_for_all();
        saves
            .into_iter()
            .next()
            .expect("a save for the player")
            .snapshot
    }

    fn apply(&mut self, step: &Step) -> Result<(), String> {
        match step {
            Step::Talk { npc, picks } => {
                self.log(format!("STEP talk {npc}"));
                let entity = self
                    .scene
                    .npcs
                    .iter()
                    .position(|n| &n.name == npc)
                    .ok_or_else(|| format!("no NPC named `{npc}`"))?;
                let mut picks = picks.iter();
                let mut next = ClientMessage::InteractNpc {
                    entity: entity as u32 + 1,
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
            Step::Interact { object, at } => {
                self.log(format!("STEP interact {object} at {at:?}"));
                let id = self.key(object)?;
                self.send(ClientMessage::InteractObject {
                    object: id,
                    x: at[0],
                    y: at[1],
                    option: 0,
                    run: false,
                });
            }
            Step::Teleport { to } => {
                self.log(format!("STEP teleport {to:?}"));
                let id = self.player();
                self.w
                    .world
                    .teleport(id, TileCoord::new(to[0], to[1], to[2] as _));
                self.step(2);
            }
            Step::SetVar { var, value } => {
                self.log(format!("STEP set {var} = {value}"));
                let (id, player) = (self.key(var)?, self.player());
                self.w.world.set_var(player, id, *value, 0);
                self.step(2);
            }
            Step::Wait { ticks } => {
                self.log(format!("STEP wait {ticks}"));
                self.step(*ticks);
            }
        }
        Ok(())
    }

    fn check(&self, e: &Expect) -> Result<Option<String>, String> {
        let snap = self.snapshot();
        Ok(match e {
            Expect::Var { var, eq } => {
                let id = self.key(var)?;
                let got = snap.vars.iter().find(|v| v.0 == id).map_or(0, |v| v.1);
                (got != *eq).then(|| format!("{var}: expected {eq}, got {got}"))
            }
            Expect::Item { item, count } => {
                let id = self.key(item)?;
                let got: u32 = snap
                    .inventory
                    .iter()
                    .filter(|s| s.item == id)
                    .map(|s| s.count)
                    .sum();
                (got != *count).then(|| format!("{item}: expected {count}, got {got}"))
            }
            Expect::Xp { skill, at_least } => {
                let index = Skill::ALL.iter().position(|s| s == skill).unwrap() as u8;
                let got = snap
                    .skills
                    .iter()
                    .find(|s| s.0 == index)
                    .map_or(skill.start_xp(), |s| s.1);
                (got < *at_least).then(|| format!("{skill:?} xp: expected ≥ {at_least}, got {got}"))
            }
            Expect::Said { said } => {
                (!self.timeline.iter().any(|e| e.text.contains(said.as_str())))
                    .then(|| format!("nothing said `{said}`"))
            }
        })
    }
}

/// A timeline line for what the player is told, if it is worth recording.
fn describe(msg: &ServerMessage) -> Option<String> {
    match msg {
        ServerMessage::DialogueSay { text, .. } => Some(format!("SAY {text}")),
        ServerMessage::GameMessage { text, .. } => Some(format!("MSG {text}")),
        ServerMessage::Vars { values } => Some(format!("VARS {values:?}")),
        ServerMessage::Inventory { items } => Some(format!(
            "INV {}",
            items
                .iter()
                .map(|s| format!("{}x{}@{}", s.item, s.count, s.slot))
                .collect::<Vec<_>>()
                .join(" ")
        )),
        _ => None,
    }
}

/// Run one scenario against the content under `root`.
pub fn run(root: &Path, scenario: &Scenario) -> Result<Outcome, String> {
    let content = Content::load(root).map_err(|e| format!("{e:?}"))?;
    let map = shared::map::load_maps(root, &content.defs).map_err(|e| format!("{e:?}"))?;
    let scene = Scene::new(&content, &map);
    let host = ScriptHost::load(&read_sources(root).map_err(|e| format!("{e:?}"))?, &content)
        .map_err(|e| format!("{e:?}"))?;
    let at = scenario.start.at;
    let spawn = TileCoord::new(at[0], at[1], at[2] as _);
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn,
        seed: scenario.seed,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene.clone());
    w.world.set_scripts(host);

    let mut items = Vec::new();
    for (slot, (key, count)) in scenario.start.items.iter().enumerate() {
        let id = content
            .ids
            .id(key)
            .ok_or_else(|| format!("unknown content key `{key}`"))?;
        items.push((slot as u8, id, *count));
    }
    let skills: Vec<(u8, u32)> = scenario
        .start
        .skills
        .iter()
        .map(|(s, xp)| (Skill::ALL.iter().position(|a| a == s).unwrap() as u8, *xp))
        .collect();
    let mut vars = Vec::new();
    for (key, value) in &scenario.start.vars {
        let id = content
            .ids
            .id(key)
            .ok_or_else(|| format!("unknown content key `{key}`"))?;
        vars.push((id, *value));
    }
    let conn = w.join_carrying_with_skills(spawn, &items, &skills);
    if let Some(WorldInput::Join(_, profile)) = w.queued_last_mut() {
        profile.vars = vars;
    }
    let mut run = Run {
        w,
        content,
        scene,
        conn,
        timeline: Vec::new(),
    };
    run.step(1);
    for step in &scenario.steps {
        run.apply(step)?;
    }
    let mut failures = Vec::new();
    for e in &scenario.expects {
        if let Some(f) = run.check(e)? {
            failures.push(f);
        }
    }
    Ok(Outcome {
        name: scenario.name.clone(),
        snapshot: run.snapshot().to_json(),
        timeline: run.timeline,
        failures,
    })
}
