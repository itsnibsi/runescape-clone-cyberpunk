//! Server scripts: sandboxed Luau that asks the world to do things and waits for the answer.
//!
//! A handler runs as a coroutine. Every API call (`prelude.luau`) yields a [`Request`]; the world carries it out and
//! resumes the script with an [`Answer`]. Scripts never touch the world themselves. See `docs/design/scripting.md`.

mod reload;
mod request;
#[cfg(test)]
mod tests;

pub use reload::{ReadMaps, Reloader};
pub use shared::content::{FORMULAS, Formula, TYPINGS_FILE, definitions};

use mlua::thread::ThreadStatus;
use mlua::{Function, Lua, MultiValue, Thread, Value, VmState};
use shared::content::{Content, DataValue, Kind, VarValue, did_you_mean};
use shared::stats::{StatId, StatTable};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Interrupts (roughly loop turns and calls) a script may use between one answer and its next request.
pub const BUDGET: u64 = 100_000;
/// For the whole VM.
pub const MEMORY_LIMIT: usize = 32 * 1024 * 1024;
pub const MAX_OPTIONS: usize = 5;
/// The most ticks one `wait_ticks` may ask for (a minute). Longer behaviour uses a timer or vars (ADR 0032).
pub const MAX_WAIT_TICKS: u32 = 600;
/// The most damage, healing or XP one call may name, and the widest range `random` takes.
pub const MAX_AMOUNT: u32 = 1_000_000;
/// Characters in one line, message or choice.
pub const MAX_TEXT: usize = 500;

/// Globals that reach outside the game or would make two runs differ.
const REMOVED: [&str; 8] = [
    "_G",
    "collectgarbage",
    "coroutine",
    "gcinfo",
    "getfenv",
    "loadstring",
    "os",
    "setfenv",
];

/// One thing a script can ask the world for, and the group it belongs to in ADR 0032 section 5. Adding a verb means a
/// row here, a line in `prelude.luau`, a line in `typings.rs` and an arm in `request.rs`; a test compares the four.
pub struct Verb {
    /// What the prelude yields and the parser matches.
    pub name: &'static str,
    /// How a script writes it: the same, or `hp.strike` for a verb in a namespace.
    pub lua: &'static str,
    pub group: &'static str,
}

/// Every verb the prelude yields.
pub const VERBS: &[Verb] = &[
    Verb {
        name: "say",
        lua: "say",
        group: "control",
    },
    Verb {
        name: "message",
        lua: "message",
        group: "control",
    },
    Verb {
        name: "wait_ticks",
        lua: "wait_ticks",
        group: "control",
    },
    Verb {
        name: "random",
        lua: "random",
        group: "control",
    },
    Verb {
        name: "animate",
        lua: "animate",
        group: "entity",
    },
    Verb {
        name: "exhaust",
        lua: "exhaust",
        group: "entity",
    },
    Verb {
        name: "exhausted",
        lua: "exhausted",
        group: "entity",
    },
    Verb {
        name: "options",
        lua: "options",
        group: "ui",
    },
    Verb {
        name: "has",
        lua: "has",
        group: "container",
    },
    Verb {
        name: "owns",
        lua: "owns",
        group: "container",
    },
    Verb {
        name: "exchange",
        lua: "exchange",
        group: "container",
    },
    Verb {
        name: "room",
        lua: "room",
        group: "container",
    },
    Verb {
        name: "fits",
        lua: "fits",
        group: "container",
    },
    Verb {
        name: "tool",
        lua: "tool",
        group: "container",
    },
    Verb {
        name: "trade",
        lua: "trade",
        group: "container",
    },
    Verb {
        name: "drop_pack",
        lua: "drop_pack",
        group: "container",
    },
    Verb {
        name: "bill",
        lua: "bill",
        group: "container",
    },
    Verb {
        name: "open_bank",
        lua: "open_bank",
        group: "ui",
    },
    Verb {
        name: "open_shop",
        lua: "open_shop",
        group: "ui",
    },
    Verb {
        name: "open_exchange",
        lua: "open_exchange",
        group: "ui",
    },
    Verb {
        name: "open_departures",
        lua: "open_departures",
        group: "ui",
    },
    Verb {
        name: "var",
        lua: "var",
        group: "var",
    },
    Verb {
        name: "set_var",
        lua: "set_var",
        group: "var",
    },
    Verb {
        name: "level_of",
        lua: "level_of",
        group: "stat",
    },
    Verb {
        name: "add_xp",
        lua: "add_xp",
        group: "stat",
    },
    Verb {
        name: "hp_get",
        lua: "hp.get",
        group: "stat",
    },
    Verb {
        name: "hp_max",
        lua: "hp.max",
        group: "stat",
    },
    Verb {
        name: "hp_heal",
        lua: "hp.heal",
        group: "stat",
    },
    Verb {
        name: "hp_strike",
        lua: "hp.strike",
        group: "stat",
    },
    Verb {
        name: "combat_stat",
        lua: "combat_stat",
        group: "stat",
    },
    Verb {
        name: "take_sure",
        lua: "take_sure",
        group: "stat",
    },
    Verb {
        name: "take_shot",
        lua: "take_shot",
        group: "stat",
    },
    Verb {
        name: "ability",
        lua: "ability",
        group: "stat",
    },
    Verb {
        name: "afflict",
        lua: "afflict",
        group: "stat",
    },
    Verb {
        name: "guard",
        lua: "guard",
        group: "stat",
    },
    Verb {
        name: "sure",
        lua: "sure",
        group: "stat",
    },
    Verb {
        name: "noise",
        lua: "noise",
        group: "entity",
    },
    Verb {
        name: "near",
        lua: "players_near",
        group: "entity",
    },
    Verb {
        name: "marked",
        lua: "players_marked",
        group: "entity",
    },
    Verb {
        name: "go_for",
        lua: "go_for",
        group: "entity",
    },
    Verb {
        name: "call_in",
        lua: "call_in",
        group: "entity",
    },
    Verb {
        name: "enter_instance",
        lua: "enter_instance",
        group: "entity",
    },
    Verb {
        name: "leave_instance",
        lua: "leave_instance",
        group: "entity",
    },
    Verb {
        name: "mark",
        lua: "mark",
        group: "entity",
    },
    Verb {
        name: "on_mark",
        lua: "on_mark",
        group: "entity",
    },
    Verb {
        name: "move_to",
        lua: "move_to",
        group: "entity",
    },
    Verb {
        name: "relocate",
        lua: "relocate",
        group: "entity",
    },
    Verb {
        name: "fit_implant",
        lua: "fit_implant",
        group: "implant",
    },
    Verb {
        name: "remove_implant",
        lua: "remove_implant",
        group: "implant",
    },
    Verb {
        name: "recharge",
        lua: "recharge",
        group: "implant",
    },
    Verb {
        name: "charge",
        lua: "charge",
        group: "implant",
    },
];

pub struct ScriptSource {
    /// Path under `scripts/server`, with `/`.
    pub name: String,
    pub code: String,
}

/// Every `.luau` file under `<content>/scripts/server`, in path order. No such folder means no scripts.
pub fn read_sources(content_dir: &Path) -> std::io::Result<Vec<ScriptSource>> {
    let root = content_dir.join("scripts/server");
    let mut sources = Vec::new();
    if root.is_dir() {
        read_folder(&root, "", &mut sources)?;
    }
    sources.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sources)
}

fn read_folder(dir: &Path, under: &str, out: &mut Vec<ScriptSource>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{under}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_folder(&entry.path(), &format!("{name}/"), out)?;
        } else if name.ends_with(".luau") {
            let code = std::fs::read_to_string(entry.path())?;
            out.push(ScriptSource { name, code });
        }
    }
    Ok(())
}

/// One choice a script offers. A locked one is shown with its reason and cannot be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub text: String,
    pub locked: Option<String>,
}

impl Choice {
    pub fn open(text: &str) -> Choice {
        Choice {
            text: text.into(),
            locked: None,
        }
    }
}

/// Something a script wants done. Items and vars are content ids.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    Say(String),
    Options(Vec<Choice>),
    Message(String),
    /// Pause for this many ticks, `1..=MAX_WAIT_TICKS`.
    Wait(u32),
    /// Whether one is owned anywhere: carried, worn, banked or waiting where they fell.
    Owns(u32),
    /// Whether at least `count` are in a container.
    Has {
        item: u32,
        count: u32,
        held: Held,
    },
    /// Whether the pack has room for one more of this item.
    Room(u32),
    /// Whether an `exchange` of these would go through; nothing changes.
    Fits {
        take: Vec<(u32, u32)>,
        give: Vec<(u32, u32)>,
        held: Held,
    },
    /// Whether the item is carried or worn: what a task needs in hand.
    Tool(u32),
    /// Show the run's owner at work on the run's target (the `Working` message), until the run ends.
    Animate,
    /// What the run is at has nothing left to give for this many ticks. Answered no if it is not a placed object.
    Exhaust(u32),
    /// Whether what the run is at has nothing left to give.
    Exhausted,
    /// Do the buy or sell the handler was raised for, at this price each, in this money: as many as fit. Answered
    /// with a word for what stopped it (see `prelude.luau`).
    Trade {
        price: u32,
        currency: u32,
    },
    /// In a `death` handler: leave everything carried in a cache where they fell, for this many ticks. Answered no if
    /// nothing was carried.
    DropPack(u32),
    /// In a `death` handler: take up to this much out of the bank. Answered with what was taken.
    Bill {
        amount: u32,
        currency: u32,
    },
    /// Open the player's bank window.
    OpenBank,
    /// Open the player's Exchange window. Answered no if the Exchange is shut.
    OpenExchange,
    /// Show the departures of the board they stand by. Answered no if there is none.
    OpenDepartures,
    /// Open a shop's window: this shop, or else the one kept by whoever is being talked to. Answered yes or no.
    OpenShop(Option<u32>),
    /// Take and give in one container, all of it or nothing; only plain rows (the pack, the bank).
    Exchange {
        take: Vec<(u32, u32)>,
        give: Vec<(u32, u32)>,
        held: Held,
    },
    Var {
        var: u32,
        default: i32,
    },
    SetVar {
        var: u32,
        value: i32,
        default: i32,
    },
    /// Fit one of this item from the inventory; answered yes or no.
    FitImplant(u32),
    /// Take this fitted item out into the inventory; answered yes or no.
    RemoveImplant(u32),
    /// Fill the implant charge; answered no if it was full.
    Recharge,
    /// The implant charge, answered with a number.
    Charge,
    /// The player's level in a stat, answered with a number.
    Level(StatId),
    /// Move the NPC whose timer this is to another of its places.
    Relocate,
    /// Hit points now of the creature with this entity id, answered with a number (0 if there is none).
    Hp(u32),
    MaxHp(u32),
    /// Give back up to `amount` hit points; answered with how many came back.
    Heal {
        target: u32,
        amount: u32,
    },
    /// The run's owner hits `target` for `amount` before what a guard takes off; answered with the damage dealt.
    Strike {
        target: u32,
        amount: u32,
        kind: StrikeKind,
    },
    /// One of the numbers an attack is made of, for a creature: levels, what its gear or kind adds, attack speed.
    CombatStat {
        target: u32,
        stat: CombatStat,
    },
    /// Whether the run's owner had a sure hit waiting; it is used up by asking.
    TakeSure,
    /// The owner winds up at the tile the target is on, and stands still for so many beats. `reach` more tiles each way are
    /// under it.
    Mark {
        target: u32,
        beats: u32,
        reach: u32,
    },
    /// Whether the target is still on the tile the owner wound up at.
    OnMark(u32),
    /// The `nth` player near the owner, nearest first; 0 past the last.
    Near {
        tiles: u32,
        nth: u32,
    },
    /// The `nth` player under the blow the owner is winding up; 0 past the last.
    Marked(u32),
    /// The owner turns on this player.
    GoFor(u32),
    /// So many of a creature appear by the owner, if it is in a copy of a place.
    CallIn {
        npc: String,
        amount: u32,
    },
    /// Into this instance, in the group's own copy.
    EnterInstance(String),
    LeaveInstance,
    /// Creatures that start fights, within this many tiles, come for the run's owner. Answered with how many.
    Noise(u32),
    /// The owner turns aside a share of what hits them for some beats.
    Guard {
        percent: u32,
        beats: u32,
    },
    /// The owner's next hit within this many beats cannot miss.
    Sure(u32),
    /// Fire one shot if the run's owner is a player with a gun: its ammunition is taken and the shot is shown.
    /// Answered yes if the blow may go on (always, for anyone without a gun), no if the gun is empty.
    TakeShot {
        target: u32,
    },
    /// One number of an ability (`ability(option, "accuracy")`), 0 if there is no such ability or number.
    AbilityStat {
        id: u32,
        field: AbilityField,
    },
    /// Put a bleed or a stun on `target`, as an ability's blow that landed does.
    Afflict {
        target: u32,
        kind: Affliction,
    },
    /// A whole number in `low..=high` from the world's seeded generator.
    Random {
        low: i32,
        high: i32,
    },
    /// Give the run's owner, a player, experience.
    AddXp {
        stat: StatId,
        amount: u32,
    },
    /// Stand the player on this tile at once, if it can be stood on; answered yes or no.
    MoveTo {
        x: i32,
        y: i32,
        level: i16,
    },
}

/// A number an attack is made of (`combat_stat(target, "attack")`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatStat {
    Attack,
    Strength,
    Defence,
    Accuracy,
    Damage,
    Armour,
    /// Beats between attacks.
    Speed,
    /// Percent added to the chance to hit.
    Boost,
    /// Tiles it shoots; 0 fights hand to hand.
    Range,
    /// 1 while it reels, open to blows.
    Open,
}

impl CombatStat {
    pub fn from_word(word: &str) -> Option<CombatStat> {
        Some(match word {
            "attack" => CombatStat::Attack,
            "strength" => CombatStat::Strength,
            "defence" => CombatStat::Defence,
            "accuracy" => CombatStat::Accuracy,
            "damage" => CombatStat::Damage,
            "armour" => CombatStat::Armour,
            "speed" => CombatStat::Speed,
            "boost" => CombatStat::Boost,
            "range" => CombatStat::Range,
            "open" => CombatStat::Open,
            _ => return None,
        })
    }
}

/// A number of an ability, for `ability(option, name, index)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityField {
    /// Added to the accuracy of its attacks.
    Accuracy,
    /// How many attacks it makes.
    Hits,
    /// Percent of the largest ordinary hit of attack `n`, counting from 1.
    Hit(u32),
    /// Percent of the largest hit that bleeds, and for how many beats; 0 if it does not bleed.
    BleedPercent,
    BleedBeats,
    /// Percent of a hit that a guard turns aside, and for how many beats; 0 if it does not guard.
    GuardPercent,
    GuardBeats,
    /// Percent of all hit points it gives back.
    Heal,
    /// Beats in which one hit cannot miss.
    Sure,
    /// Beats the target cannot attack for.
    Stun,
}

/// What a blow that landed leaves on its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affliction {
    /// `amount` hit points to come out over `beats`.
    Bleed {
        amount: u32,
        beats: u32,
    },
    Stun {
        beats: u32,
    },
}

/// How a blow is shown to those who see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrikeKind {
    Hit,
    Miss,
    Sure,
}

/// What a script is resumed with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nothing to report: start, or carry on.
    Go,
    Yes(bool),
    Number(i32),
    /// Which option, from 0.
    Choice(u8),
    Word(&'static str),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Ask(Request),
    Finished,
    /// The script is over and may not be resumed again.
    Failed(String),
}

/// An entity as a script sees it, a player or a creature (`{ id, kind, def, name, x, y, level }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptEntity {
    /// The entity id.
    pub id: u32,
    /// The NPC's content id; `None` for a player.
    pub def: Option<u32>,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub level: i16,
}

/// The events the engine raises on its own, as opposed to the options a player picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventKind {
    /// An attacker's attack timer is up.
    Attack,
    /// Damage landed and the one hit is still standing.
    Hit,
    /// A player's blow took hit points off, whether or not it felled the target.
    Deal,
    /// A player ate food.
    Eat,
    /// A player reached something to work at (`Salvage`, `Fish`).
    Work,
    /// A player asked for something to be made at a station (`Cook`, `Fabricate`). Its run is a work run.
    Make,
    /// A player asked a shop for something. Handled at once, not as a run.
    Buy,
    /// A player offered a shop something. Handled at once, not as a run.
    Sell,
    /// A creature went down, for the player its drops are for.
    Fell,
    /// A player's hit points ran out. Handled at once, where they fell, before they are moved.
    Death,
    /// A player used an ability that does something for themself. Handled at once.
    Ability,
}

impl EventKind {
    pub const fn word(self) -> &'static str {
        match self {
            EventKind::Attack => "attack",
            EventKind::Hit => "hit",
            EventKind::Deal => "deal",
            EventKind::Eat => "eat",
            EventKind::Work => "work",
            EventKind::Make => "make",
            EventKind::Buy => "buy",
            EventKind::Sell => "sell",
            EventKind::Fell => "fell",
            EventKind::Death => "death",
            EventKind::Ability => "ability",
        }
    }
}

/// One engine event with who is in it. The first entity owns the run: it is the one whose script it is.
#[derive(Clone, Copy, Debug)]
pub enum EngineEvent<'a> {
    Attack {
        attacker: &'a ScriptEntity,
        target: &'a ScriptEntity,
        /// The style or ability that is attacking; empty for an ordinary attack.
        option: &'a str,
        /// Which of the attacker's attacks this is, from 1.
        nth: u32,
    },
    Hit {
        target: &'a ScriptEntity,
        source: &'a ScriptEntity,
        amount: u32,
    },
    Deal {
        actor: &'a ScriptEntity,
        target: &'a ScriptEntity,
        amount: u32,
        /// The world tick, for rotating who gets the odd points of a split.
        tick: u64,
    },
    Fell {
        /// The player whose kill it is.
        actor: &'a ScriptEntity,
        /// What went down, as it was.
        target: &'a ScriptEntity,
    },
    Eat {
        actor: &'a ScriptEntity,
        /// What was eaten, as the player reads it.
        food: &'a str,
        /// Hit points the food gives.
        heal: u32,
    },
    Work {
        actor: &'a ScriptEntity,
        target: &'a WorkTarget,
        /// The option the player picked: `Salvage`, `Fish`...
        option: &'a str,
    },
    Make {
        actor: &'a ScriptEntity,
        station: &'a WorkTarget,
        /// The recipe's key, for `def`.
        recipe: &'a str,
        /// How many were asked for; `None` is as many as there are ingredients for.
        amount: Option<u32>,
        /// Asked for by using the only one of an ingredient on the station, with the window about to open: if it
        /// cannot be made, the window says why.
        direct: bool,
    },
    Trade {
        actor: &'a ScriptEntity,
        /// The player is selling; otherwise buying.
        selling: bool,
        shop: u32,
        keeper: &'a str,
        item: u32,
        /// How many were asked for; `None` is all of them.
        amount: Option<u32>,
        value: u32,
        tradeable: bool,
        /// How many the shelf has, or the counter holds for this player.
        stock: u32,
        /// Above 0 at a buy-back counter: how many times the usual price it asks.
        buy_back: u32,
    },
    Death {
        actor: &'a ScriptEntity,
    },
    Ability {
        actor: &'a ScriptEntity,
        /// The ability's number, as an attack's `option` is.
        option: &'a str,
    },
}

/// What a player is working at: a creature (a fishing spot), or a placed object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkTarget {
    Npc(ScriptEntity),
    Object { def: u32, placed: ScriptObject },
}

impl EngineEvent<'_> {
    pub fn kind(&self) -> EventKind {
        match self {
            EngineEvent::Attack { .. } => EventKind::Attack,
            EngineEvent::Hit { .. } => EventKind::Hit,
            EngineEvent::Deal { .. } => EventKind::Deal,
            EngineEvent::Fell { .. } => EventKind::Fell,
            EngineEvent::Eat { .. } => EventKind::Eat,
            EngineEvent::Work { .. } => EventKind::Work,
            EngineEvent::Make { .. } => EventKind::Make,
            EngineEvent::Trade { selling: false, .. } => EventKind::Buy,
            EngineEvent::Trade { selling: true, .. } => EventKind::Sell,
            EngineEvent::Death { .. } => EventKind::Death,
            EngineEvent::Ability { .. } => EventKind::Ability,
        }
    }

    /// Whose script it is.
    pub fn owner(&self) -> &ScriptEntity {
        match self {
            EngineEvent::Attack { attacker, .. } => attacker,
            EngineEvent::Hit { target, .. } => target,
            EngineEvent::Deal { actor, .. }
            | EngineEvent::Fell { actor, .. }
            | EngineEvent::Eat { actor, .. }
            | EngineEvent::Work { actor, .. }
            | EngineEvent::Make { actor, .. }
            | EngineEvent::Trade { actor, .. }
            | EngineEvent::Death { actor }
            | EngineEvent::Ability { actor, .. } => actor,
        }
    }
}

/// The placed object an object handler runs for (`object`): its anchor, level, quarter turns and the tiles it covers
/// once turned (`x`, `y` is then not always the south-west corner; see `Footprint::of_object`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptObject {
    pub x: i32,
    pub y: i32,
    pub level: i16,
    pub rot: u8,
    pub width: i32,
    pub length: i32,
}

/// One run of a handler.
#[derive(Debug)]
pub struct Script {
    thread: Thread,
    /// The event key it runs for (`npc:npc.mara:Talk to`), or `timer:...`.
    key: String,
    /// The handler's arguments, until it has started.
    player: Option<Vec<Value>>,
    /// The next number answered is a boolean var.
    boolean: bool,
}

impl Script {
    /// The event key this run answers.
    pub fn key(&self) -> &str {
        &self.key
    }
}

#[derive(Clone, Copy)]
struct Var {
    id: u32,
    default: i32,
    boolean: bool,
}

/// Which of a character's rows of slots a request looks in, by container key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Held {
    #[default]
    Inventory,
    Bank,
    Equipment,
    Implants,
}

impl Held {
    /// From a container key (`container.bank`).
    fn from_key(key: &str) -> Option<Held> {
        Some(match key {
            shared::containers::INVENTORY => Held::Inventory,
            shared::containers::BANK => Held::Bank,
            shared::containers::EQUIPMENT => Held::Equipment,
            shared::containers::IMPLANTS => Held::Implants,
            _ => return None,
        })
    }

    /// Whether its slots are plain, so that things can be put in it anywhere.
    pub fn is_plain(self) -> bool {
        matches!(self, Held::Inventory | Held::Bank)
    }
}

/// What the keys in scripts stand for.
struct Keys {
    items: BTreeMap<String, u32>,
    vars: BTreeMap<String, Var>,
    /// By full key (`stat.fishing`).
    stats: BTreeMap<String, StatId>,
    /// The keys of items and shops by content id, for events that name them.
    item_keys: BTreeMap<u32, String>,
    shop_keys: BTreeMap<u32, String>,
    /// The items that stack, so may be money.
    stacking: BTreeSet<u32>,
    /// Content id to key and display name, for the handles of NPCs and objects.
    named: BTreeMap<(&'static str, u32), (String, String)>,
}

impl Keys {
    fn new(content: &Content) -> Keys {
        let defs = &content.defs;
        let items = defs.items.keys();
        let items = items.filter_map(|key| Some((key.clone(), content.ids.id(key)?)));
        let by_id = |key: &String| Some((content.ids.id(key)?, key.clone()));
        let stacking = defs.items.iter().filter(|(_, d)| d.stackable);
        let stacking = stacking
            .filter_map(|(key, _)| content.ids.id(key))
            .collect();
        let item_keys = defs.items.keys().filter_map(by_id).collect();
        let shop_keys = defs.shops.keys().filter_map(by_id).collect();
        let vars = defs.vars.iter().filter_map(|(key, def)| {
            let (default, boolean) = match def.default {
                VarValue::Int(n) => (n, false),
                VarValue::Bool(b) => (i32::from(b), true),
            };
            let id = content.ids.id(key)?;
            let var = Var {
                id,
                default,
                boolean,
            };
            Some((key.clone(), var))
        });
        let table = StatTable::new(defs).unwrap_or_default();
        let stats = table
            .ids()
            .filter_map(|id| Some((table.key(id)?.to_string(), id)));
        let kinds = [(Kind::Npc, "npc"), (Kind::Object, "object")];
        let named = kinds
            .into_iter()
            .flat_map(|(kind, word)| defs.keys(kind).map(move |key| (word, key)));
        let named = named.filter_map(|(word, key)| {
            let (name, _) = defs.describe(key)?;
            let entry = (key.clone(), name.unwrap_or_default().to_string());
            Some(((word, content.ids.id(key)?), entry))
        });
        Keys {
            named: named.collect(),
            item_keys,
            shop_keys,
            stacking,
            items: items.collect(),
            vars: vars.collect(),
            stats: stats.collect(),
        }
    }
}

impl Keys {
    /// `npc:npc.mara:Talk to`.
    fn event_key(&self, kind: &'static str, def: u32, option: &str) -> String {
        let key = self.named.get(&(kind, def)).map_or("", |n| n.0.as_str());
        format!("{kind}:{key}:{option}")
    }
}

type Handlers = BTreeMap<(u32, String), Function>;

/// What `on_npc("*", ...)` and `on_object("*", ...)` are registered under: any kind of thing with that option.
const ANY: u32 = u32::MAX;

/// The handler for one option of one kind of thing: its own, then the one for any.
fn option_handler<'a>(handlers: &'a Handlers, def: u32, option: &str) -> Option<&'a Function> {
    let own = handlers.get(&(def, option.to_string()));
    own.or_else(|| handlers.get(&(ANY, option.to_string())))
}

/// The longest a timer may wait, in beats: about a day and a half.
const MAX_BEATS: u32 = 200_000;

/// A script number as a whole count of beats in `1..=MAX_BEATS`; NaN, fractions and out-of-range give `None`.
fn whole_beats(n: f64) -> Option<u32> {
    if !(n.fract() == 0.0 && (1.0..=f64::from(MAX_BEATS)).contains(&n)) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked above: a whole number in 1..=200_000"
    )]
    Some(n as u32)
}

struct Timer {
    /// Shortest and longest wait, in beats.
    beats: (u32, u32),
    run: Function,
}

/// What the files registered while loading.
#[derive(Default)]
struct Registry {
    options: Handlers,
    /// By object content id and option.
    objects: Handlers,
    /// By NPC content id and timer name.
    timers: BTreeMap<(u32, String), Timer>,
    /// Runs when the world ends a script that waits on its owner (`on_event("interrupt", ...)`).
    interrupt: Option<Function>,
    /// By name, from `FORMULAS`.
    formulas: BTreeMap<&'static str, Function>,
    /// By `attack:npc.dog`, `attack:player`, `hit:*`...: what the engine raises on its own.
    events: BTreeMap<String, Function>,
}

/// The loaded scripts and the VM they live in.
pub struct ScriptHost {
    lua: Lua,
    used: Arc<AtomicU64>,
    keys: Keys,
    registry: Registry,
    /// Interrupts each recent resume used, oldest first, for the Quest Lab; at most `KEPT_COSTS`.
    costs: Mutex<Vec<u64>>,
    /// What formulas answered, by formula and arguments: they are pure, so asking twice is asking once.
    answers: Mutex<BTreeMap<(&'static str, Vec<i64>), i64>>,
}

/// How many formula answers are remembered.
const KEPT_ANSWERS: usize = 4096;

/// How many resume costs are kept when nobody collects them.
const KEPT_COSTS: usize = 256;

impl ScriptHost {
    /// Run every file so that it registers its handlers. Each failing file is reported.
    pub fn load(sources: &[ScriptSource], content: &Content) -> Result<ScriptHost, Vec<String>> {
        let used = Arc::new(AtomicU64::new(0));
        // `Some` only while loading, which is the only time handlers can be registered.
        let registry = Arc::new(Mutex::new(Some(Registry::default())));
        let modules = Arc::new(Mutex::new(Modules::new(sources)));
        let lua = sandbox(content, &used, &registry, &modules).map_err(|e| vec![e.to_string()])?;
        let mut errors = Vec::new();
        for source in sources {
            let mut unknown = unknown_keys(&source.code, content);
            unknown.extend(unknown_calls(&lua, &source.code));
            unknown.sort();
            let clean = unknown.is_empty();
            let name = &source.name;
            errors.extend(
                unknown
                    .into_iter()
                    .map(|(line, what)| format!("{name}:{line}: {what}")),
            );
            // Shared modules run when a script requires them, once.
            if is_module(name) {
                continue;
            }
            used.store(0, Ordering::Relaxed);
            // One with unknown keys may fail for them alone: only what does not even parse is worth saying too.
            if let Err(e) = run_file(&lua, source)
                && (clean || matches!(e, mlua::Error::SyntaxError { .. }))
            {
                let said = load_error(source, &e);
                if !errors.contains(&said) {
                    errors.push(said);
                }
            }
        }
        let registry = registry.lock().ok().and_then(|mut r| r.take());
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(ScriptHost {
            lua,
            used,
            keys: Keys::new(content),
            registry: registry.unwrap_or_default(),
            costs: Mutex::new(Vec::new()),
            answers: Mutex::new(BTreeMap::new()),
        })
    }

    /// The interrupts each resume used since the last call, oldest first (of `BUDGET` allowed to each).
    pub fn take_costs(&self) -> Vec<u64> {
        self.costs
            .lock()
            .map(|mut c| std::mem::take(&mut *c))
            .unwrap_or_default()
    }

    pub fn handles(&self, npc: u32, option: &str) -> bool {
        option_handler(&self.registry.options, npc, option).is_some()
    }

    pub fn handles_object(&self, object: u32, option: &str) -> bool {
        option_handler(&self.registry.objects, object, option).is_some()
    }

    /// Whether a handler is bound to `interrupt`.
    pub fn has_interrupt(&self) -> bool {
        self.registry.interrupt.is_some()
    }

    /// A run of the handler for an NPC's option, not yet started. `entity` is the NPC's entity id.
    pub fn start(
        &self,
        npc: u32,
        entity: u32,
        option: &str,
        player: &ScriptEntity,
    ) -> Option<Script> {
        let handler = option_handler(&self.registry.options, npc, option)?;
        let key = self.keys.event_key("npc", npc, option);
        self.begin(handler, key, |lua| {
            let target = self.handle(lua, entity, "npc", npc)?;
            let event = lua.create_table()?;
            event.set("actor", self.actor(lua, player)?)?;
            event.set("target", target)?;
            event.set("option", option)?;
            event.set("key", self.keys.event_key("npc", npc, option))?;
            Ok(vec![Value::Table(event)])
        })
    }

    /// A run of the handler for an object's option, not yet started. A placed object has no entity id: its handle's
    /// `id` is 0 and its place is what names it.
    pub fn start_object(
        &self,
        object: u32,
        option: &str,
        player: &ScriptEntity,
        placed: &ScriptObject,
    ) -> Option<Script> {
        let handler = option_handler(&self.registry.objects, object, option)?;
        let key = self.keys.event_key("object", object, option);
        self.begin(handler, key.clone(), |lua| {
            let target = self.handle(lua, 0, "object", object)?;
            target.set("x", placed.x)?;
            target.set("y", placed.y)?;
            target.set("level", placed.level)?;
            target.set("rot", placed.rot)?;
            target.set("width", placed.width)?;
            target.set("length", placed.length)?;
            let event = lua.create_table()?;
            event.set("actor", self.actor(lua, player)?)?;
            event.set("target", target)?;
            event.set("option", option)?;
            event.set("key", key.as_str())?;
            Ok(vec![Value::Table(event)])
        })
    }

    /// A run of the interrupt handler for `ended`, which was stopped for `reason`; `None` when nothing is bound.
    pub fn start_interrupt(
        &self,
        ended_key: &str,
        player: &ScriptEntity,
        reason: &str,
    ) -> Option<Script> {
        let handler = self.registry.interrupt.as_ref()?;
        self.begin(handler, "interrupt".into(), |lua| {
            let event = lua.create_table()?;
            event.set("actor", self.actor(lua, player)?)?;
            event.set("reason", reason)?;
            event.set("key", ended_key)?;
            Ok(vec![Value::Table(event)])
        })
    }

    /// `{ id, kind, def, name }`: what a script holds of an NPC or object, never the thing itself.
    fn handle(
        &self,
        lua: &Lua,
        id: u32,
        kind: &'static str,
        def: u32,
    ) -> mlua::Result<mlua::Table> {
        let handle = lua.create_table()?;
        handle.set("id", id)?;
        handle.set("kind", kind)?;
        if let Some((key, name)) = self.keys.named.get(&(kind, def)) {
            handle.set("def", key.as_str())?;
            handle.set("name", name.as_str())?;
        }
        Ok(handle)
    }

    /// An entity's handle: `{ id, kind, def, name, x, y, level }`. A player's own handle (`owner`) also has methods
    /// that act on that player; a handle of anyone else names them and does nothing.
    fn entity(&self, lua: &Lua, entity: &ScriptEntity, owner: bool) -> mlua::Result<mlua::Table> {
        let handle = lua.create_table()?;
        handle.set("id", entity.id)?;
        handle.set(
            "kind",
            if entity.def.is_some() {
                "npc"
            } else {
                "player"
            },
        )?;
        handle.set("name", entity.name.as_str())?;
        handle.set("x", entity.x)?;
        handle.set("y", entity.y)?;
        handle.set("level", entity.level)?;
        if let Some(def) = entity.def
            && let Some((key, _)) = self.keys.named.get(&("npc", def))
        {
            handle.set("def", key.as_str())?;
        }
        if owner && entity.def.is_none() {
            let methods: Value = lua.globals().get("Actor")?;
            if let Value::Table(methods) = methods {
                let meta = lua.create_table()?;
                meta.set("__index", methods)?;
                handle.set_metatable(Some(meta))?;
            }
        }
        Ok(handle)
    }

    fn actor(&self, lua: &Lua, player: &ScriptEntity) -> mlua::Result<mlua::Table> {
        self.entity(lua, player, true)
    }

    /// The handler for `kind` of a creature, or of the player when `def` is `None`: the exact key, then `*`.
    fn event_handler(&self, kind: EventKind, def: Option<u32>) -> Option<&Function> {
        let events = &self.registry.events;
        if events.is_empty() {
            return None;
        }
        let who = self.event_who(def);
        events
            .get(&format!("{}:{who}", kind.word()))
            .or_else(|| events.get(&format!("{}:*", kind.word())))
    }

    /// The formulas no script bound, in vocabulary order. Shipped scripts must leave none.
    pub fn unbound_formulas(&self) -> Vec<&'static str> {
        let bound = &self.registry.formulas;
        let names = FORMULAS.iter().map(|f| f.name);
        names.filter(|name| !bound.contains_key(name)).collect()
    }

    /// Ask a formula for its answer, at once. It runs in a coroutine of its own under the usual budget; one that
    /// yields (a verb), returns something that is not a whole number or fails is an error.
    pub fn formula(&self, name: &str, args: &[i64]) -> Result<i64, String> {
        let spec = FORMULAS
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| format!("there is no formula {name}"))?;
        if args.len() != spec.args {
            return Err(format!("{name} takes {} numbers", spec.args));
        }
        let run = self
            .registry
            .formulas
            .get(spec.name)
            .ok_or_else(|| format!("formula {name} is not bound"))?;
        let asked = (spec.name, args.to_vec());
        if let Some(known) = self
            .answers
            .lock()
            .ok()
            .and_then(|a| a.get(&asked).copied())
        {
            return Ok(known);
        }
        let thread = self
            .lua
            .create_thread(run.clone())
            .map_err(|e| e.to_string())?;
        self.used.store(0, Ordering::Relaxed);
        let arguments: MultiValue = args.iter().map(|&n| Value::Integer(n)).collect();
        let result = thread.resume::<MultiValue>(arguments);
        if self.used.load(Ordering::Relaxed) > BUDGET {
            return Err("script budget exceeded".into());
        }
        let values = result.map_err(|e| e.to_string())?;
        if thread.status() == ThreadStatus::Resumable {
            return Err(format!("formula {name} cannot wait or ask"));
        }
        let mut values = values.into_iter();
        let (Some(answer), None) = (values.next(), values.next()) else {
            return Err(format!("formula {name} must return one whole number"));
        };
        let whole = match answer {
            Value::Integer(n) => Some(n),
            Value::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 =>
            {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "whole and below 1e15, which an i64 holds"
                )]
                Some(n as i64)
            }
            _ => None,
        };
        let answer = whole.ok_or_else(|| format!("formula {name} must return a whole number"))?;
        if let Ok(mut answers) = self.answers.lock() {
            // Levels and damage numbers come in a few thousand combinations; a runaway caller does not grow it.
            if answers.len() >= KEPT_ANSWERS {
                answers.clear();
            }
            answers.insert(asked, answer);
        }
        Ok(answer)
    }

    /// What an entity is called in an event key: its content key, or `player`.
    pub fn event_who(&self, def: Option<u32>) -> String {
        match def {
            None => "player".into(),
            Some(def) => self
                .keys
                .named
                .get(&("npc", def))
                .map_or_else(String::new, |n| n.0.clone()),
        }
    }

    /// What a work target is called in an event key: its content key.
    fn work_who(&self, target: &WorkTarget) -> String {
        let (kind, def) = match target {
            WorkTarget::Npc(npc) => ("npc", npc.def.unwrap_or(0)),
            WorkTarget::Object { def, .. } => ("object", *def),
        };
        let named = self.keys.named.get(&(kind, def));
        named.map_or_else(String::new, |n| n.0.clone())
    }

    /// The handler for `work` or `make` at this target: its own `<kind>:<key>`, then `<kind>:*`.
    fn work_handler(&self, kind: EventKind, target: &WorkTarget) -> Option<&Function> {
        let events = &self.registry.events;
        let own = events.get(&format!("{}:{}", kind.word(), self.work_who(target)));
        own.or_else(|| events.get(&format!("{}:*", kind.word())))
    }

    /// Whether a handler is bound to `kind` (`work` or `make`) at this target.
    pub fn has_work(&self, kind: EventKind, target: &WorkTarget) -> bool {
        self.work_handler(kind, target).is_some()
    }

    /// The handler for a buy or sell at this shop: its own `<kind>:<shop>`, then `<kind>:*`.
    fn trade_handler(&self, kind: EventKind, shop: u32) -> Option<&Function> {
        let events = &self.registry.events;
        let key = self.keys.shop_keys.get(&shop).map_or("", String::as_str);
        let own = events.get(&format!("{}:{key}", kind.word()));
        own.or_else(|| events.get(&format!("{}:*", kind.word())))
    }

    /// Whether a handler is bound to `kind` for this creature (`None` for a player).
    pub fn has_event(&self, kind: EventKind, def: Option<u32>) -> bool {
        self.event_handler(kind, def).is_some()
    }

    /// A run of the handler for an engine event, not yet started. `None` when nothing is bound to it.
    pub fn start_event(&self, event: &EngineEvent) -> Option<Script> {
        let owner = event.owner();
        let (handler, who) = match event {
            EngineEvent::Work { target, .. }
            | EngineEvent::Make {
                station: target, ..
            } => (
                self.work_handler(event.kind(), target)?,
                self.work_who(target),
            ),
            EngineEvent::Trade { shop, .. } => (
                self.trade_handler(event.kind(), *shop)?,
                self.keys.shop_keys.get(shop).cloned().unwrap_or_default(),
            ),
            // Bound to what went down, like work to what is worked at.
            EngineEvent::Fell { target, .. } => (
                self.event_handler(event.kind(), target.def)?,
                self.event_who(target.def),
            ),
            _ => (
                self.event_handler(event.kind(), owner.def)?,
                self.event_who(owner.def),
            ),
        };
        let key = format!("{}:{who}", event.kind().word());
        self.begin(handler, key.clone(), |lua| {
            let table = lua.create_table()?;
            table.set("key", key.as_str())?;
            match *event {
                EngineEvent::Attack {
                    attacker,
                    target,
                    option,
                    nth,
                } => {
                    table.set("nth", nth)?;
                    table.set("actor", self.entity(lua, attacker, true)?)?;
                    table.set("target", self.entity(lua, target, false)?)?;
                    table.set("option", option)?;
                }
                EngineEvent::Hit {
                    target,
                    source,
                    amount,
                } => {
                    table.set("target", self.entity(lua, target, true)?)?;
                    table.set("source", self.entity(lua, source, false)?)?;
                    table.set("amount", amount)?;
                }
                EngineEvent::Deal {
                    actor,
                    target,
                    amount,
                    tick,
                } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("target", self.entity(lua, target, false)?)?;
                    table.set("amount", amount)?;
                    table.set("tick", tick)?;
                }
                EngineEvent::Fell { actor, target } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("target", self.entity(lua, target, false)?)?;
                }
                EngineEvent::Eat { actor, food, heal } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("food", food)?;
                    table.set("heal", heal)?;
                }
                EngineEvent::Work {
                    actor,
                    target,
                    option,
                } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("target", self.work_target(lua, target)?)?;
                    table.set("option", option)?;
                }
                EngineEvent::Make {
                    actor,
                    station,
                    recipe,
                    amount,
                    direct,
                } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("target", self.work_target(lua, station)?)?;
                    table.set("recipe", recipe)?;
                    table.set("amount", amount)?;
                    table.set("direct", direct)?;
                }
                EngineEvent::Trade {
                    actor,
                    shop,
                    keeper,
                    item,
                    amount,
                    value,
                    tradeable,
                    stock,
                    buy_back,
                    selling: _,
                } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("shop", self.keys.shop_keys.get(&shop).map(String::as_str))?;
                    table.set("keeper", keeper)?;
                    table.set("item", self.keys.item_keys.get(&item).map(String::as_str))?;
                    table.set("amount", amount)?;
                    table.set("value", value)?;
                    table.set("tradeable", tradeable)?;
                    table.set("stock", stock)?;
                    table.set("buy_back", buy_back)?;
                }
                EngineEvent::Death { actor } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                }
                EngineEvent::Ability { actor, option } => {
                    table.set("actor", self.entity(lua, actor, true)?)?;
                    table.set("option", option)?;
                }
            }
            Ok(vec![Value::Table(table)])
        })
    }

    /// The handle of what is worked at.
    fn work_target(&self, lua: &Lua, target: &WorkTarget) -> mlua::Result<mlua::Table> {
        Ok(match target {
            WorkTarget::Npc(npc) => self.entity(lua, npc, false)?,
            WorkTarget::Object { def, placed } => {
                let handle = self.handle(lua, 0, "object", *def)?;
                handle.set("x", placed.x)?;
                handle.set("y", placed.y)?;
                handle.set("level", placed.level)?;
                handle.set("rot", placed.rot)?;
                handle.set("width", placed.width)?;
                handle.set("length", placed.length)?;
                handle
            }
        })
    }

    fn begin(
        &self,
        handler: &Function,
        key: String,
        arguments: impl FnOnce(&Lua) -> mlua::Result<Vec<Value>>,
    ) -> Option<Script> {
        let build = || -> mlua::Result<Script> {
            Ok(Script {
                thread: self.lua.create_thread(handler.clone())?,
                key,
                player: Some(arguments(&self.lua)?),
                boolean: false,
            })
        };
        build()
            .inspect_err(|e| tracing::error!(error = %e, "cannot start a script"))
            .ok()
    }

    /// The timers of a kind of NPC, in name order, with their shortest and longest wait in beats.
    pub fn timers(&self, npc: u32) -> impl Iterator<Item = (&str, (u32, u32))> {
        let from = (npc, String::new());
        let of_it = self.registry.timers.range(from..);
        let of_it = of_it.take_while(move |((id, _), _)| *id == npc);
        of_it.map(|((_, name), timer)| (name.as_str(), timer.beats))
    }

    pub fn interval(&self, npc: u32, name: &str) -> Option<(u32, u32)> {
        let timer = self.registry.timers.get(&(npc, name.to_string()))?;
        Some(timer.beats)
    }

    /// A run of a timer's handler, not yet started.
    pub fn start_timer(&self, npc: u32, name: &str) -> Option<Script> {
        let timer = self.registry.timers.get(&(npc, name.to_string()))?;
        let thread = self.lua.create_thread(timer.run.clone());
        let thread = thread
            .inspect_err(|e| tracing::error!(error = %e, "cannot start a script"))
            .ok()?;
        Some(Script {
            thread,
            key: format!(
                "timer:{}:{name}",
                self.keys
                    .named
                    .get(&("npc", npc))
                    .map_or("", |n| n.0.as_str())
            ),
            player: None,
            boolean: false,
        })
    }

    /// Run until the script next asks for something, ends or fails.
    pub fn resume(&self, script: &mut Script, answer: Answer) -> Step {
        let step = self.step(script, answer);
        if let Ok(mut costs) = self.costs.lock() {
            if costs.len() >= KEPT_COSTS {
                costs.remove(0);
            }
            costs.push(self.used.load(Ordering::Relaxed).min(BUDGET));
        }
        if let Step::Failed(_) = step {
            // Let go of whatever it was holding, so that a memory hog does not starve the next script.
            if let Ok(nothing) = self.lua.create_function(|_, ()| Ok(())) {
                let _ = script.thread.reset(nothing);
            }
            let _ = self.lua.gc_collect();
        }
        step
    }

    fn step(&self, script: &mut Script, answer: Answer) -> Step {
        self.used.store(0, Ordering::Relaxed);
        let arguments: Vec<Value> = match (script.player.take(), answer) {
            (Some(first), _) => first,
            (None, Answer::Go) => Vec::new(),
            (None, Answer::Yes(yes)) => vec![Value::Boolean(yes)],
            (None, Answer::Number(n)) if script.boolean => vec![Value::Boolean(n != 0)],
            (None, Answer::Number(n)) => vec![Value::Number(f64::from(n))],
            (None, Answer::Choice(n)) => vec![Value::Number(f64::from(n) + 1.0)],
            (None, Answer::Word(word)) => match self.lua.create_string(word) {
                Ok(word) => vec![Value::String(word)],
                Err(e) => return Step::Failed(e.to_string()),
            },
        };
        script.boolean = false;
        let arguments: MultiValue = arguments.into_iter().collect();
        let yielded = script.thread.resume::<MultiValue>(arguments);
        // `pcall` can swallow the interrupt's error, so the count is what decides.
        if self.used.load(Ordering::Relaxed) > BUDGET {
            return Step::Failed("script budget exceeded".into());
        }
        match yielded {
            Err(e) => Step::Failed(e.to_string()),
            Ok(_) if script.thread.status() != ThreadStatus::Resumable => Step::Finished,
            Ok(values) => match self.keys.request(values, &mut script.boolean) {
                Ok(request) => Step::Ask(request),
                Err(why) => Step::Failed(why),
            },
        }
    }
}

/// `on_npc` or `on_object`: register a handler for one option of one kind of thing, while loading.
fn option_registrar(
    lua: &Lua,
    name: &'static str,
    kinds: BTreeMap<String, (u32, Vec<String>)>,
    registry: Arc<Mutex<Option<Registry>>>,
    table: fn(&mut Registry) -> &mut Handlers,
) -> mlua::Result<Function> {
    lua.create_function(move |_, (key, option, run): (String, String, Function)| {
        let fail = |why: String| Err(mlua::Error::runtime(why));
        let (id, options) = match kinds.get(&key) {
            Some(known) => (&known.0, Some(&known.1)),
            None if key == "*" => (&ANY, None),
            None => return fail(format!("there is no {key}")),
        };
        if options.is_some_and(|options| !options.contains(&option)) {
            return fail(format!("{key} has no option {option:?}"));
        }
        let Ok(mut registry) = registry.lock() else {
            return fail("registry poisoned".into());
        };
        let Some(registry) = registry.as_mut() else {
            return fail(format!("{name} only works while loading"));
        };
        if table(registry).insert((*id, option.clone()), run).is_some() {
            return fail(format!("{key} {option:?} already has a handler"));
        }
        Ok(())
    })
}

/// `def(key)`: a read-only table holding `key`, `name` and the definition's `data` fields, for an item, NPC, object,
/// recipe or stat.
fn def_function(lua: &Lua, content: &Content) -> mlua::Result<Function> {
    let mut tables: BTreeMap<String, mlua::Table> = BTreeMap::new();
    let defs = &content.defs;
    let keys = [
        Kind::Item,
        Kind::Npc,
        Kind::Object,
        Kind::Recipe,
        Kind::Stat,
    ]
    .into_iter()
    .flat_map(|kind| defs.keys(kind));
    for key in keys {
        let Some((name, data)) = defs.describe(key) else {
            continue;
        };
        let table = lua.create_table()?;
        for (field, value) in data {
            table.set(field.as_str(), data_value(lua, value)?)?;
        }
        table.set("key", key.as_str())?;
        if let Some(name) = name {
            table.set("name", name)?;
        }
        table.set_readonly(true);
        tables.insert(key.clone(), table);
    }
    lua.create_function(move |_, key: Value| {
        let Value::String(key) = key else {
            return Err(mlua::Error::runtime(
                "def takes a key such as \"item.plank\"",
            ));
        };
        let key = key.to_string_lossy();
        tables.get(key.as_str()).cloned().ok_or_else(|| {
            mlua::Error::runtime(format!(
                "there is no {key} (def reads items, NPCs, objects, recipes and stats)"
            ))
        })
    })
}

/// A definition's data as a Lua value; tables are read-only all the way down.
fn data_value(lua: &Lua, value: &DataValue) -> mlua::Result<Value> {
    Ok(match value {
        DataValue::Bool(b) => Value::Boolean(*b),
        DataValue::Int(n) => Value::Integer(*n),
        DataValue::Text(s) => Value::String(lua.create_string(s)?),
        DataValue::List(items) => {
            let table = lua.create_table()?;
            for (i, item) in items.iter().enumerate() {
                table.set(i + 1, data_value(lua, item)?)?;
            }
            table.set_readonly(true);
            Value::Table(table)
        }
        DataValue::Table(fields) => {
            let table = lua.create_table()?;
            for (field, item) in fields {
                table.set(field.as_str(), data_value(lua, item)?)?;
            }
            table.set_readonly(true);
            Value::Table(table)
        }
    })
}

/// `all(kind)`: every key of a kind, in order (`all("item")`).
fn all_function(lua: &Lua, content: &Content) -> mlua::Result<Function> {
    let defs = content.defs.clone();
    lua.create_function(move |lua, kind: String| {
        let Some(kind) = Kind::from_prefix(&kind) else {
            return Err(mlua::Error::runtime(format!("there is no kind {kind}")));
        };
        lua.create_sequence_from(defs.keys(kind).map(String::as_str))
    })
}

fn sandbox(
    content: &Content,
    used: &Arc<AtomicU64>,
    registry: &Arc<Mutex<Option<Registry>>>,
    modules: &Arc<Mutex<Modules>>,
) -> mlua::Result<Lua> {
    let lua = Lua::new();
    lua.load(include_str!("prelude.luau"))
        .set_name("prelude.luau")
        .exec()?;
    let globals = lua.globals();
    for name in REMOVED {
        globals.set(name, Value::Nil)?;
    }
    // Stage.<quest>.<name>: the named values of each quest's var.
    let stage = lua.create_table()?;
    for (key, quest) in content
        .defs
        .quests
        .iter()
        .filter(|(_, q)| !q.stages.is_empty())
    {
        let names = lua.create_table()?;
        for (name, value) in &quest.stages {
            names.set(name.as_str(), *value)?;
        }
        stage.set(key.trim_start_matches("quest."), names)?;
    }
    globals.set("Stage", stage)?;
    globals.set("def", def_function(&lua, content)?)?;
    globals.set("all", all_function(&lua, content)?)?;
    let math: mlua::Table = globals.get("math")?;
    math.set("random", Value::Nil)?;
    math.set("randomseed", Value::Nil)?;

    // Every NPC's key, with its id and the options it offers.
    let npcs: BTreeMap<String, (u32, Vec<String>)> = content
        .defs
        .npcs
        .iter()
        .filter_map(|(key, def)| Some((key.clone(), (content.ids.id(key)?, def.options.clone()))))
        .collect();
    let ids: BTreeMap<String, u32> = npcs.iter().map(|(k, v)| (k.clone(), v.0)).collect();
    let timers = registry.clone();
    let on_npc_timer = lua.create_function(
        move |_, (key, name, beats, run): (String, String, Vec<f64>, Function)| {
            let fail = |why: String| Err(mlua::Error::runtime(why));
            let Some(&id) = ids.get(&key) else {
                return fail(format!("there is no {key}"));
            };
            if name.is_empty() {
                return fail("a timer needs a name".into());
            }
            let &[low, high] = beats.as_slice() else {
                return fail("a timer takes { shortest, longest } in beats".into());
            };
            let (Some(low_beats), Some(high_beats)) = (whole_beats(low), whole_beats(high)) else {
                return fail(format!("{low} to {high} beats is not a wait"));
            };
            if low_beats > high_beats {
                return fail(format!("{low} to {high} beats is not a wait"));
            }
            let Ok(mut registry) = timers.lock() else {
                return fail("registry poisoned".into());
            };
            let Some(registry) = registry.as_mut() else {
                return fail("on_npc_timer only works while loading".into());
            };
            let timer = Timer {
                beats: (low_beats, high_beats),
                run,
            };
            if registry.timers.insert((id, name.clone()), timer).is_some() {
                return fail(format!("{key} already has a timer {name:?}"));
            }
            Ok(())
        },
    )?;
    globals.set("on_npc_timer", on_npc_timer)?;

    let interrupts = registry.clone();
    let on_interrupt = lua.create_function(move |_, run: Function| {
        let fail = |why: &str| Err(mlua::Error::runtime(why));
        let Ok(mut registry) = interrupts.lock() else {
            return fail("registry poisoned");
        };
        let Some(registry) = registry.as_mut() else {
            return fail("on_event only works while loading");
        };
        if registry.interrupt.replace(run).is_some() {
            return fail("interrupt already has a handler");
        }
        Ok(())
    })?;
    globals.set("on_interrupt", on_interrupt)?;

    let formulas = registry.clone();
    let on_formula = lua.create_function(move |_, (name, run): (String, Function)| {
        let fail = |why: String| Err(mlua::Error::runtime(why));
        let Some(spec) = FORMULAS.iter().find(|f| f.name == name) else {
            return fail(format!("there is no formula {name}"));
        };
        let Ok(mut registry) = formulas.lock() else {
            return fail("registry poisoned".into());
        };
        let Some(registry) = registry.as_mut() else {
            return fail("on_formula only works while loading".into());
        };
        if registry.formulas.insert(spec.name, run).is_some() {
            return fail(format!("formula {name} is already bound"));
        }
        Ok(())
    })?;
    globals.set("on_formula", on_formula)?;

    let engine = registry.clone();
    let named: BTreeMap<String, ()> = npcs
        .keys()
        .chain(content.defs.objects.keys())
        .map(|k| (k.clone(), ()))
        .collect();
    let shops: Vec<String> = content.defs.shops.keys().cloned().collect();
    let on_engine_event =
        lua.create_function(move |_, (kind, who, run): (String, String, Function)| {
            let fail = |why: String| Err(mlua::Error::runtime(why));
            if kind == "work" {
                // Work is raised for what is worked at, not for who works.
                if who != "*" && !named.contains_key(&who) {
                    return fail(format!(
                        "work is for object.<key>, npc.<key> or *, not {who}"
                    ));
                }
            } else if kind == "make" {
                if who != "*" && !(who.starts_with("object.") && named.contains_key(&who)) {
                    return fail(format!("make is for object.<key> or *, not {who}"));
                }
            } else if kind == "buy" || kind == "sell" {
                if who != "*" && !shops.contains(&who) {
                    return fail(format!("{kind} is for shop.<key> or *, not {who}"));
                }
            } else if kind == "fell" && who == "player" {
                return fail("fell is for npc.<key> or *, not player".into());
            } else if kind == "death" || kind == "ability" {
                if who != "player" && who != "*" {
                    return fail(format!("{kind} is for player or *, not {who}"));
                }
            } else if who != "player" && who != "*" {
                if !who.starts_with("npc.") {
                    return fail(format!("{kind} is for npc.<key>, player or *, not {who}"));
                }
                if !named.contains_key(&who) {
                    return fail(format!("there is no {who}"));
                }
            }
            let Ok(mut registry) = engine.lock() else {
                return fail("registry poisoned".into());
            };
            let Some(registry) = registry.as_mut() else {
                return fail("on_event only works while loading".into());
            };
            if registry
                .events
                .insert(format!("{kind}:{who}"), run)
                .is_some()
            {
                return fail(format!("{kind}:{who} already has a handler"));
            }
            Ok(())
        })?;
    globals.set("on_engine_event", on_engine_event)?;

    let on_npc = option_registrar(&lua, "on_npc", npcs, registry.clone(), |r| &mut r.options)?;
    globals.set("on_npc", on_npc)?;
    let objects: BTreeMap<String, (u32, Vec<String>)> = content
        .defs
        .objects
        .iter()
        .filter_map(|(key, def)| Some((key.clone(), (content.ids.id(key)?, def.options.clone()))))
        .collect();
    let on_object = option_registrar(&lua, "on_object", objects, registry.clone(), |r| {
        &mut r.objects
    })?;
    globals.set("on_object", on_object)?;
    globals.set("require", require_function(&lua, modules.clone())?)?;

    lua.sandbox(true)?;
    lua.set_memory_limit(MEMORY_LIMIT)?;
    let used = used.clone();
    lua.set_interrupt(move |_| {
        if used.fetch_add(1, Ordering::Relaxed) >= BUDGET {
            Err(mlua::Error::runtime("script budget exceeded"))
        } else {
            Ok(VmState::Continue)
        }
    });
    Ok(lua)
}

/// Every quoted `item.`, `npc.`, `object.`, `shop.` or `var.` key in `code` that the content does not define, with its line.
/// Handlers only run when someone talks, and `luau-lsp` does not check table keys, so a misspelling would otherwise wait
/// for a player.
fn unknown_keys(code: &str, content: &Content) -> Vec<(usize, String)> {
    let defs = &content.defs;
    let mut out = Vec::new();
    for (at, quote) in code.match_indices(['"', '\'']) {
        let rest = &code[at + 1..];
        let Some(end) = rest.find(|c: char| !(c.is_ascii_alphanumeric() || "._".contains(c)))
        else {
            continue;
        };
        if !rest[end..].starts_with(quote) {
            continue;
        }
        let key = &rest[..end];
        let hint = match key.split_once('.') {
            Some((_, "")) | None => continue,
            Some(("item", _)) => missing(&defs.items, key),
            Some(("npc", _)) => missing(&defs.npcs, key),
            Some(("var", _)) => missing(&defs.vars, key),
            Some(("object", _)) => missing(&defs.objects, key),
            Some(("shop", _)) => missing(&defs.shops, key),
            Some(_) => continue,
        };
        if let Some(hint) = hint {
            let line = code[..at].matches('\n').count() + 1;
            out.push((line, format!("there is no {key}{hint}")));
        }
    }
    out
}

/// What `key` may have been meant to be, if `map` does not have it.
fn missing<T>(map: &BTreeMap<String, T>, key: &str) -> Option<String> {
    let there = map.contains_key(key);
    (!there).then(|| did_you_mean(key, map.keys().map(String::as_str)))
}

/// What Lua says of a script that does not load, as `file:line: message`: without the stack.
fn load_error(source: &ScriptSource, error: &mlua::Error) -> String {
    let text = error.to_string();
    let first = text.split("\nstack traceback").next().unwrap_or(&text);
    // `[string "name"]:7: message`, the innermost place being the first.
    let place = first.split_once("[string \"").and_then(|(_, rest)| {
        let (name, rest) = rest.split_once("\"]:")?;
        let (line, message) = rest.split_once(':')?;
        Some((name, line.parse::<usize>().ok()?, message.trim()))
    });
    let Some((name, line, message)) = place else {
        return format!("{}: {}", source.name, first.trim());
    };
    format!("{name}:{line}: {message}")
}

/// The names a script calls that neither it nor the engine has, with the line of the first call: a slip like `sya("Hi.")`,
/// which would otherwise show only when a player gets there. Sure rather than thorough: a name that is anything but called
/// or looked into anywhere in the file is taken to be known.
fn unknown_calls(lua: &Lua, code: &str) -> Vec<(usize, String)> {
    let code = without_words(code);
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    // Each name, where it is first, and whether it is only ever called or looked into.
    let mut names: BTreeMap<&str, (usize, bool)> = BTreeMap::new();
    let mut at = 0;
    while let Some(start) = code[at..].find(is_name).map(|i| at + i) {
        let end = code[start..].find(|c| !is_name(c));
        at = end.map_or(code.len(), |i| start + i);
        let (before, after) = (code[..start].trim_end(), code[at..].trim_start());
        let member = before.ends_with([':', '.']) && !before.ends_with("..");
        if member || code[start..].starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let looked_into = after.starts_with('.') && !after.starts_with("..");
        let used = (after.starts_with('(') || looked_into) && !before.ends_with("function");
        let seen = names.entry(&code[start..at]).or_insert((start, true));
        seen.1 &= used;
    }
    let globals = lua.globals();
    let given = |name: &str| !matches!(globals.get::<Value>(name), Ok(Value::Nil));
    let typings = include_str!("../../../shared/src/content/typings.rs");
    let functions = typings.split("function ").skip(1);
    let functions: Vec<&str> = functions.filter_map(|f| f.split('(').next()).collect();
    let mut out: Vec<(usize, String)> = names
        .into_iter()
        .filter(|(name, (_, used))| *used && !KEYWORDS.contains(name) && !given(name))
        .map(|(name, (start, _))| {
            let line = code[..start].matches('\n').count() + 1;
            let hint = did_you_mean(name, functions.iter().copied());
            (line, format!("there is no {name}{hint}"))
        })
        .collect();
    out.sort();
    out
}

/// Words that may stand before a bracket without being called.
const KEYWORDS: [&str; 13] = [
    "and", "do", "else", "elseif", "function", "if", "in", "not", "or", "return", "then", "until",
    "while",
];

/// `code` with its comments and the insides of its strings blanked out, every line where it was.
fn without_words(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(next) = rest.chars().next() {
        let comment = rest.strip_prefix("--");
        let long = comment.unwrap_or(rest).starts_with("[[");
        let end = if long {
            rest.find("]]").map(|i| i + 2)
        } else if comment.is_some() {
            rest.find('\n')
        } else if matches!(next, '"' | '\'' | '`') {
            let mut escaped = false;
            let close = rest.char_indices().skip(1).find(|(_, c)| {
                let closes = *c == next && !escaped;
                escaped = *c == '\\' && !escaped;
                closes
            });
            close.map(|(i, _)| i + 1)
        } else {
            out.push(next);
            rest = &rest[next.len_utf8()..];
            continue;
        };
        let (words, after) = rest.split_at(end.unwrap_or(rest.len()));
        // A string stays something: `f "x"` and `a = ""` keep their shape.
        out.push('"');
        out.extend(words.chars().filter(|c| *c == '\n'));
        rest = after;
    }
    out
}

/// Files under `shared/` are modules: `require("shared/name")` is the only way in.
fn is_module(name: &str) -> bool {
    name.starts_with("shared/")
}

/// The shared modules: their code, what they returned, and the ones being loaded right now.
struct Modules {
    code: BTreeMap<String, String>,
    loaded: BTreeMap<String, mlua::Table>,
    loading: Vec<String>,
}

impl Modules {
    fn new(sources: &[ScriptSource]) -> Modules {
        Modules {
            code: sources
                .iter()
                .filter(|s| is_module(&s.name))
                .map(|s| (s.name.clone(), s.code.clone()))
                .collect(),
            loaded: BTreeMap::new(),
            loading: Vec::new(),
        }
    }
}

/// `require("shared/name")`: runs the module once, with the same sandbox, and hands every caller the same frozen
/// table. Only names the content folder holds resolve, so a path cannot reach the disk, and a cycle is an error.
fn require_function(lua: &Lua, modules: Arc<Mutex<Modules>>) -> mlua::Result<Function> {
    lua.create_function(move |lua, name: String| {
        let fail = |why: String| Err(mlua::Error::runtime(why));
        // `luau-lsp` reads paths from the requiring file, so `../shared/x` is `shared/x` here too.
        let mut plain = name.as_str();
        while let Some(rest) = plain
            .strip_prefix("../")
            .or_else(|| plain.strip_prefix("./"))
        {
            plain = rest;
        }
        let file = format!("{plain}.luau");
        let (code, file) = {
            let Ok(mut modules) = modules.lock() else {
                return fail("modules poisoned".into());
            };
            if let Some(done) = modules.loaded.get(&file) {
                return Ok(done.clone());
            }
            if modules.loading.contains(&file) {
                let path = modules.loading.join(" -> ");
                return fail(format!("require cycle: {path} -> {file}"));
            }
            let Some(code) = modules.code.get(&file).cloned() else {
                return fail(format!("there is no module {name:?} (only shared/...)"));
            };
            modules.loading.push(file.clone());
            (code, file)
        };
        let ran = run_code(lua, &file, &code, true);
        let Ok(mut modules) = modules.lock() else {
            return fail("modules poisoned".into());
        };
        modules.loading.pop();
        let Value::Table(table) = ran? else {
            return fail(format!("{name} must return a table"));
        };
        table.set_readonly(true);
        modules.loaded.insert(file, table.clone());
        Ok(table)
    })
}

/// Run one file with globals of its own.
fn run_file(lua: &Lua, source: &ScriptSource) -> mlua::Result<()> {
    run_code(lua, &source.name, &source.code, false).map(drop)
}

fn run_code(lua: &Lua, name: &str, code: &str, module: bool) -> mlua::Result<Value> {
    let globals = lua.create_table()?;
    let fallback = lua.create_table()?;
    fallback.set("__index", lua.globals())?;
    globals.set_metatable(Some(fallback))?;
    let chunk = lua.load(code).set_name(name).set_environment(globals);
    if module {
        chunk.eval()
    } else {
        chunk.exec().map(|()| Value::Nil)
    }
}
