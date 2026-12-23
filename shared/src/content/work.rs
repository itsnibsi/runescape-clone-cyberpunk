//! What the engine reads out of the free fields of work: `data.gather` on an object or NPC, and the whole `data` of a
//! recipe. The rules of gathering and making are scripts, which read the same fields with `def(key)`; the engine only
//! needs to know which option is work, what a station can be given, and what a level opens.

use super::{Data, DataValue, Defs};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

/// Something a skill takes from an object or NPC, again and again (`data.gather`).
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatherDef {
    /// Key of the stat it trains and needs the level of (`stat.fishing`).
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "stat")))]
    pub stat: String,
    /// Needed to try at all.
    pub level: u8,
    /// Gained for each one.
    pub xp: u32,
    /// Key of what comes out.
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub item: String,
    /// Key of what has to be carried or worn.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub tool: Option<String>,
    /// Percent chance a turn brings one, at `level` and 20 levels above it.
    pub chance: [u8; 2],
    /// How it runs out; without it, it never does.
    #[serde(default)]
    pub runs_dry: Option<RunsDryDef>,
    /// Ways to work it, by menu option, each with what it does differently. Without any, the skill's own option works it.
    #[serde(default)]
    pub ways: BTreeMap<String, WayDef>,
}

/// One way to work a thing. What it leaves out is as the thing says.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayDef {
    /// How many a success brings, 1 if left out. XP is for each.
    #[serde(default)]
    pub count: Option<u32>,
    /// Percent chance a turn brings any, at `level` and 20 levels above it.
    #[serde(default)]
    pub chance: Option<[u8; 2]>,
    /// Beats a turn takes, instead of the skill's.
    #[serde(default)]
    pub turn_beats: Option<u32>,
    /// How many tiles off a success is heard by creatures that start fights.
    #[serde(default)]
    pub noise: Option<u32>,
}

impl GatherDef {
    /// The menu options that set to work on it; `usual` is the skill's own.
    pub fn options(&self, usual: &str) -> Vec<String> {
        if self.ways.is_empty() {
            return vec![usual.to_string()];
        }
        self.ways.keys().cloned().collect()
    }
}

/// After each item there is one chance in `one_in` that the thing is picked clean, for everyone, for `beats`.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunsDryDef {
    pub one_in: u32,
    pub beats: u32,
}

/// Something made at a station out of other things: the `data` of a `recipe.*`. A script may read other fields of it
/// too, so those are left alone.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MakeDef {
    /// Key of the stat it trains and needs the level of (`stat.cooking`).
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "stat")))]
    pub stat: String,
    /// Needed to try at all.
    pub level: u8,
    /// Gained for each one made.
    pub xp: u32,
    /// Key of the object it is made at.
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "object")))]
    pub station: String,
    /// Item key to how many one takes.
    #[cfg_attr(feature = "schema", schemars(extend("x-keys" = "item")))]
    pub inputs: BTreeMap<String, u32>,
    /// Key of what comes out.
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub output: String,
    /// How many come out of one turn; more than one only of what stacks.
    #[serde(default = "one_made")]
    pub count: u32,
    /// What can go wrong over a fire.
    #[serde(default)]
    pub burns: Option<BurnDef>,
}

fn one_made() -> u32 {
    1
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BurnDef {
    /// Key of what is left.
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub item: String,
    /// Percent chance at the recipe's level, falling evenly to nothing at `stops`.
    pub chance: u8,
    pub stops: u8,
}

/// The free fields of an object or NPC as the schema describes them: the one the engine reads, and any others.
#[cfg(feature = "schema")]
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
pub(super) struct WorkData {
    /// It can be worked: its first option takes something from it, again and again.
    gather: Option<GatherDef>,
}

fn toml_value(value: &DataValue) -> toml::Value {
    match value {
        DataValue::Bool(b) => toml::Value::Boolean(*b),
        DataValue::Int(n) => toml::Value::Integer(*n),
        DataValue::Text(s) => toml::Value::String(s.clone()),
        DataValue::List(items) => toml::Value::Array(items.iter().map(toml_value).collect()),
        DataValue::Table(fields) => toml::Value::Table(toml_table(fields)),
    }
}

fn toml_table(data: &Data) -> toml::Table {
    let fields = data.iter();
    fields
        .map(|(name, value)| (name.clone(), toml_value(value)))
        .collect()
}

fn read<T: DeserializeOwned>(value: toml::Value) -> Result<T, String> {
    value
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string().trim_end().replace('\n', " "))
}

/// The gather in these free fields, if they hold one, or why it cannot be read.
pub fn gather_of(data: &Data) -> Option<Result<GatherDef, String>> {
    data.get("gather")
        .map(|value| read(toml_value(value)).map_err(|e| format!("data.gather: {e}")))
}

/// The recipe in a recipe's free fields, or why it cannot be read.
pub fn make_of(data: &Data) -> Result<MakeDef, String> {
    read(toml::Value::Table(toml_table(data)))
}

impl Defs {
    /// Everything that can be gathered from, objects first then NPCs, each in key order, with the options it offers.
    /// One that cannot be read is left out: loading reports it.
    pub fn gathers(&self) -> impl Iterator<Item = (&String, GatherDef, &[String])> {
        let objects = self.objects.iter();
        let objects = objects.map(|(key, def)| (key, &def.data, &def.options));
        let npcs = self.npcs.iter();
        let npcs = npcs.map(|(key, def)| (key, &def.data, &def.options));
        objects
            .chain(npcs)
            .filter_map(|(key, data, options)| Some((key, gather_of(data)?.ok()?, &options[..])))
    }

    /// Every recipe that can be read, in key order.
    pub fn makes(&self) -> impl Iterator<Item = (&String, MakeDef)> {
        self.recipes
            .iter()
            .filter_map(|(key, def)| Some((key, make_of(&def.data).ok()?)))
    }
}
