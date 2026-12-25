//! The definition types. Later steps add optional fields.

use crate::combat::AbilityKind;
use serde::Deserialize;
use std::collections::BTreeMap;

/// A kind of definition; also the first half of every key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Item,
    Npc,
    Object,
    Var,
    Varbit,
    Shop,
    Recipe,
    Quest,
    Ability,
    Stat,
    Container,
}

impl Kind {
    pub const ALL: [Kind; 11] = [
        Kind::Item,
        Kind::Npc,
        Kind::Object,
        Kind::Var,
        Kind::Varbit,
        Kind::Shop,
        Kind::Recipe,
        Kind::Quest,
        Kind::Ability,
        Kind::Stat,
        Kind::Container,
    ];

    pub fn prefix(self) -> &'static str {
        match self {
            Kind::Item => "item",
            Kind::Npc => "npc",
            Kind::Object => "object",
            Kind::Var => "var",
            Kind::Varbit => "varbit",
            Kind::Shop => "shop",
            Kind::Recipe => "recipe",
            Kind::Quest => "quest",
            Kind::Ability => "ability",
            Kind::Stat => "stat",
            Kind::Container => "container",
        }
    }

    pub fn from_prefix(prefix: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.prefix() == prefix)
    }
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub name: String,
    /// Anything else the scripts for this need to read, as `[<key>.data]`: whole numbers, flags, text, lists and tables.
    /// Read with `def(key).<field>`. The engine ignores it.
    #[serde(default)]
    pub data: Data,
    pub examine: String,
    /// In Scrip.
    #[serde(default)]
    pub value: u32,
    #[serde(default)]
    pub weight_g: u32,
    #[serde(default)]
    pub stackable: bool,
    #[serde(default)]
    pub tradeable: bool,
    /// The item's own options, the first being what a left click does. Use, Drop and Examine come with every item.
    #[serde(default)]
    pub actions: Vec<String>,
    #[serde(default)]
    pub wear: Option<WearDef>,
    /// Scene under `client/models/`, shown on the ground and rendered into the icon.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-file" = "model")))]
    pub model: String,
    /// What it adds to a fight while worn.
    #[serde(default)]
    pub gear: Option<GearDef>,
    /// Health restored by eating it; 0 for what cannot be eaten.
    #[serde(default)]
    pub heal: u32,
    /// Set for what can be fitted as an implant.
    #[serde(default)]
    pub implant: Option<ImplantDef>,
    /// Implant charge restored by using it up.
    #[serde(default)]
    pub charge: u8,
}

/// Where an implant goes and what it does there.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImplantDef {
    /// Name of a slot of `container.implants`.
    #[cfg_attr(feature = "schema", schemars(extend("x-slot" = "container.implants")))]
    pub slot: String,
    /// What it takes of the capacity.
    pub load: u8,
    /// Percent added to the chance to hit.
    #[serde(default)]
    pub accuracy: u32,
    /// The ability it gives while fitted.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "ability")))]
    pub ability: Option<String>,
}

/// Fighting stats of a worn item. Only the main hand has a `speed`, in beats, and a `range`: a weapon with one shoots
/// what is worn in the ammo slot, that many tiles.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearDef {
    #[serde(default)]
    pub accuracy: u32,
    #[serde(default)]
    pub damage: u32,
    #[serde(default)]
    pub armour: u32,
    #[serde(default)]
    pub speed: u8,
    #[serde(default)]
    pub range: u8,
}

/// How an NPC fights, and what it leaves behind.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FightDef {
    pub health: u32,
    pub attack: u8,
    pub strength: u8,
    pub defence: u8,
    #[serde(default)]
    pub accuracy: u32,
    #[serde(default)]
    pub damage: u32,
    #[serde(default)]
    pub armour: u32,
    /// Beats between swings.
    pub speed: u8,
    /// Tiles from home it will chase before giving up.
    pub leash: u8,
    /// Beats from dying to standing at home again.
    pub respawn: u32,
    /// Tiles it watches for someone to go for; 0 only fights back.
    #[serde(default)]
    pub sight: u8,
    /// It watches for creatures that start fights, not for players, and players cannot attack it.
    #[serde(default)]
    pub guard: bool,
    /// Everyone credited with it gets a roll of its drops of their own, instead of one that goes round.
    #[serde(default)]
    pub each: bool,
    /// Health it gets back every beat, even in the middle of a fight.
    #[serde(default)]
    pub mends: u32,
    #[serde(default)]
    pub drops: DropsDef,
}

/// Always everything in `always`; then one pick from `main` by weight, with `nothing` as a weight for no pick.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropsDef {
    #[serde(default)]
    pub always: Vec<DropDef>,
    #[serde(default)]
    pub main: Vec<DropDef>,
    #[serde(default)]
    pub nothing: u32,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropDef {
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub item: String,
    /// Fewest and most.
    #[serde(default = "one_one")]
    pub count: [u32; 2],
    /// Share of the main table.
    #[serde(default = "one_u32")]
    pub weight: u32,
}

fn one_one() -> [u32; 2] {
    [1, 1]
}

fn one_u32() -> u32 {
    1
}

/// Where an item is worn.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WearDef {
    /// Name of a slot of `container.equipment`.
    #[cfg_attr(feature = "schema", schemars(extend("x-slot" = "container.equipment")))]
    pub slot: String,
    /// Scene under `client/models/` drawn on the character; needed in the slots that show.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-file" = "model")))]
    pub model: String,
}

fn misc() -> String {
    "misc".to_string()
}

fn one() -> u8 {
    1
}

fn yes() -> bool {
    true
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcDef {
    pub name: String,
    /// Anything else the scripts for this need to read, as `[<key>.data]`: whole numbers, flags, text, lists and tables.
    /// Read with `def(key).<field>`. The engine ignores it.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "super::work::WorkData"))]
    pub data: Data,
    pub examine: String,
    /// Scene or glTF under `client/models/` with the clips `Idle`, `Walk` and `Run`.
    #[cfg_attr(feature = "schema", schemars(extend("x-file" = "model")))]
    pub model: String,
    #[serde(default)]
    pub combat_level: Option<u32>,
    /// Footprint edge in tiles.
    #[serde(default = "one")]
    pub size: u8,
    #[serde(default)]
    pub options: Vec<String>,
    /// What it says when spoken to, one line at a time.
    #[serde(default)]
    pub says: Vec<String>,
    /// Which way it stands until it walks somewhere or someone speaks to it.
    #[serde(default)]
    pub facing: Facing,
    /// Key of the shop it keeps, which its `Trade` option opens.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "shop")))]
    pub shop: Option<String>,
    /// It is in the water: it stands on a water tile and nowhere else.
    #[serde(default)]
    pub in_water: bool,
    /// It can be fought.
    #[serde(default)]
    pub fight: Option<FightDef>,
    /// A knocked-out player may wake where this one stands: the nearest such place is theirs.
    #[serde(default)]
    pub clinic: bool,
    /// Who they are in a word or two, under their name: `Bank`, `Clinic`.
    #[serde(default)]
    pub role: String,
}

/// Something made at a station out of other things. The engine knows it only as free fields; see `work::MakeDef` for
/// what it reads of them.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeDef {
    /// `[<key>.data]`: stat, level, xp, station, inputs, output, count and burns, and whatever else its script reads.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "super::work::MakeDef"))]
    pub data: Data,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopDef {
    /// The title of its window.
    pub name: String,
    /// Its own lines, in shelf order.
    #[serde(default)]
    pub stock: Vec<StockDef>,
    /// Above 0, this is a buy-back counter: its shelf is what is held for whoever is looking, at this many times the
    /// usual price, and it buys nothing.
    #[serde(default)]
    pub buy_back: u32,
    /// Beats each missing one of its own lines takes to come back.
    #[serde(default = "restock_beats")]
    pub restock_beats: u32,
    /// Beats each one over what it keeps stays before it is cleared away.
    #[serde(default = "clear_beats")]
    pub clear_beats: u32,
}

fn restock_beats() -> u32 {
    crate::shop::RESTOCK_BEATS
}

fn clear_beats() -> u32 {
    crate::shop::CLEAR_BEATS
}

/// One of a shop's own lines.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockDef {
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub item: String,
    /// How many the shelf holds when full.
    pub count: u32,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    North,
    East,
    #[default]
    South,
    West,
}

/// How an object occupies the grid.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ObjectShape {
    /// Fills its `width` x `length` footprint.
    #[default]
    Solid,
    /// Sits on one edge of a single tile.
    Wall,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectDef {
    /// With `examine`: what the player sees. An object with neither is scenery, with no menu.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub examine: Option<String>,
    /// Anything else the scripts for this need to read, as `[<key>.data]`: whole numbers, flags, text, lists and tables.
    /// Read with `def(key).<field>`. The engine ignores it.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "super::work::WorkData"))]
    pub data: Data,
    /// Scene or glTF under `client/models/`, built around the anchor tile.
    #[cfg_attr(feature = "schema", schemars(extend("x-file" = "model")))]
    pub model: String,
    /// Groups the map palette.
    #[serde(default = "misc")]
    pub category: String,
    #[serde(default = "one")]
    pub width: u8,
    #[serde(default = "one")]
    pub length: u8,
    #[serde(default)]
    pub shape: ObjectShape,
    #[serde(default = "yes")]
    pub blocks_walk: bool,
    #[serde(default)]
    pub blocks_projectiles: bool,
    #[serde(default)]
    pub options: Vec<String>,
    /// A counter: whoever stands straight behind it can be acted on from the other side.
    #[serde(default)]
    pub reach_over: bool,
    /// The object this is the left-handed form of: the map editor's mirror swaps the two. With the same `model` it is
    /// drawn as that one's mirror image; give it a model of its own where the image would read wrong, as a sign does.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "object")))]
    pub mirror_of: Option<String>,
    /// Stands over a hole left in the floor, as the head of a staircase does, so it needs no ground under it.
    #[serde(default)]
    pub opening: bool,
    /// The key of a synced var. Until it is set the object stands where it was placed; once it
    /// is, it is gone for that player: not drawn, and no longer in the way.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "var")))]
    pub cleared_by: Option<String>,
    /// A Line station's departures board: the name of the stop it stands at. The rail tile nearest to it is where the
    /// tram stops.
    #[serde(default)]
    pub stop: Option<String>,
}

/// A var's type together with its default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarValue {
    Int(i32),
    Bool(bool),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VarDef {
    pub default: VarValue,
    /// Sent to the client.
    pub sync: bool,
}

/// Bits `lsb..=msb` of an int var.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VarbitDef {
    /// Key of the int var that holds the bits.
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "var")))]
    pub var: String,
    pub lsb: u8,
    pub msb: u8,
}

impl VarbitDef {
    /// The field's bits, unshifted. `lsb <= msb <= 31` is guaranteed by validation.
    fn mask(&self) -> u32 {
        u32::MAX >> (31 - (self.msb - self.lsb))
    }

    /// The field's value inside `base`.
    pub fn read(&self, base: i32) -> u32 {
        (base.cast_unsigned() >> self.lsb) & self.mask()
    }

    /// `base` with the field replaced, or `None` if `field` does not fit.
    pub fn write(&self, base: i32, field: u32) -> Option<i32> {
        if field > self.mask() {
            return None;
        }
        let cleared = base.cast_unsigned() & !(self.mask() << self.lsb);
        Some((cleared | (field << self.lsb)).cast_signed())
    }
}

/// A quest as the client shows it: where to go next, by the value of the var its script drives.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestDef {
    pub name: String,
    /// A synced int var. Left out, it is `var.` and the quest's own name, declared for you.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "var")))]
    pub var: String,
    /// Names for the var's values, as `name = value`; typed as `Stage.<quest>.<name>` in scripts. When any are given,
    /// every value the log, steps and endings use must have one.
    #[serde(default)]
    pub stages: BTreeMap<String, i32>,
    /// Where it is, for the journal header.
    #[serde(default)]
    pub region: String,
    /// How hard, for the journal header.
    #[serde(default)]
    pub difficulty: String,
    /// How long, for the journal header.
    #[serde(default)]
    pub length: String,
    /// What it asks for first, as text, for the journal header.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Where to take it up, for the journal while the var is still 0.
    #[serde(default)]
    pub start: String,
    /// Who asked, for the journal.
    #[serde(default)]
    pub giver: String,
    /// Key of the NPC who gives it, who wears the new-quest mark until it is taken up.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "npc")))]
    pub npc: Option<String>,
    /// What has happened, for the journal: every line whose values hold the var's is shown, in order.
    #[serde(default)]
    pub log: Vec<QuestLogDef>,
    /// The first step that fits is the one shown.
    pub steps: Vec<QuestStepDef>,
    /// How it can end, for the quest-complete card: what is listed as the reward at each ending.
    #[serde(default)]
    pub done: Vec<QuestDoneDef>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestDoneDef {
    /// The var's values that are this ending: values with no step.
    pub at: Vec<i32>,
    /// The rewards shown, as text. The scripts grant the real things.
    #[serde(default)]
    pub rewards: Vec<String>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestLogDef {
    /// The var's values at which this has happened.
    pub at: Vec<i32>,
    pub text: String,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestStepDef {
    /// The var's values this step is for.
    pub at: Vec<i32>,
    /// Only while this item is carried.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "item")))]
    pub having: Option<String>,
    /// What to do, in a few words.
    pub text: String,
    /// Where, as `[x, y, level]`: the marker goes to the first on the player's level (a ladder or stairs on the way,
    /// when the goal is on another), else to the first.
    #[cfg_attr(feature = "schema", schemars(extend("x-places" = true)))]
    pub places: Vec<[i32; 3]>,
    /// Key of the NPC this step is waiting at, who wears the waiting mark meanwhile.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "npc")))]
    pub npc: Option<String>,
}

/// Something a fighter does on purpose, from the ability bar. `kind` says what it does to adrenaline; the rest are its
/// effects, from a fixed set.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityDef {
    pub name: String,
    /// What it does, for the ability book.
    pub description: String,
    pub kind: AbilityKind,
    /// The combat stat whose level opens it (`stat.attack`); none for what an implant gives.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-names" = "stat")))]
    pub stat: Option<String>,
    #[serde(default = "one")]
    pub level: u8,
    /// Its own wait, in beats, on top of the global one.
    #[serde(default)]
    pub cooldown: u32,
    /// One swing for each, as a percentage of the largest ordinary hit. Without any, it needs no target.
    #[serde(default)]
    pub hits: Vec<u32>,
    /// Added to the accuracy of its swings.
    #[serde(default)]
    pub accuracy: u32,
    #[serde(default)]
    pub bleed: Option<BleedDef>,
    /// Beats the target cannot swing for.
    #[serde(default)]
    pub stun: u32,
    #[serde(default)]
    pub guard: Option<GuardDef>,
    /// Percentage of maximum health restored.
    #[serde(default)]
    pub heal: u32,
    /// Percent of implant charge it spends.
    #[serde(default)]
    pub charge: u8,
    /// Beats within which the next hit cannot miss.
    #[serde(default)]
    pub sure: u32,
    /// Whether its blows fall on everything beside you that can be fought, not only the one you are at.
    #[serde(default)]
    pub around: bool,
}

/// Damage that follows a hit: `percent` of the largest ordinary hit, spread over `beats`.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BleedDef {
    pub percent: u32,
    pub beats: u32,
}

/// Damage taken is cut by `percent` for `beats`.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuardDef {
    pub percent: u32,
    pub beats: u32,
}

/// A value in a definition's `data` table. Whole numbers only: no fraction can differ between machines, and ratios are
/// written in parts per hundred or thousand.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum DataValue {
    Bool(bool),
    Int(i64),
    Text(String),
    List(Vec<DataValue>),
    Table(BTreeMap<String, DataValue>),
}

/// The free fields of a definition.
pub type Data = BTreeMap<String, DataValue>;

/// What a stat is: a number the engine keeps as experience and shows as a level (skills, hit points, anything levelled).
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatDef {
    pub name: String,
    /// Anything else the scripts for this need to read, as `[<key>.data]`: whole numbers, flags, text, lists and tables.
    /// Read with `def(key).<field>`. The engine ignores it.
    #[serde(default)]
    pub data: Data,
    /// Where it sits in the list: the stats are numbered in this order, lowest first, and no two share one.
    pub order: u8,
    /// The level a new character has, 1 to 99.
    #[serde(default = "one")]
    pub start_level: u8,
    /// Also has a current value, between nothing and the level (hit points). The engine tracks and saves it.
    #[serde(default)]
    pub pool: bool,
    /// Listed in the skills window.
    #[serde(default = "yes")]
    pub shown: bool,
    /// Which tab of the skills window it is in; empty for none.
    #[serde(default)]
    pub group: String,
}

/// How a container merges stacks.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stacking {
    /// Only items defined as stackable share a slot (an inventory).
    #[default]
    ByItem,
    /// Every item stacks, one slot per kind (a bank).
    All,
}

/// A row of item slots the engine keeps for a character: the pack, the bank, what is worn. Either `size` plain slots or
/// `slots`, one named slot each (an item says which name it fits).
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContainerDef {
    #[serde(default)]
    pub size: u8,
    #[serde(default)]
    pub slots: Vec<String>,
    /// For named slots: those whose item is drawn on the character, so that others are told of it.
    #[serde(default)]
    pub shown: Vec<String>,
    #[serde(default)]
    pub stacking: Stacking,
    /// Plain slots that never have a gap: when a stack runs out, what follows moves up.
    #[serde(default)]
    pub closes_gaps: bool,
    /// For named slots: those that hold a pile, so that more of the same goes on it (ammunition).
    #[serde(default)]
    pub piles: Vec<String>,
}

impl ContainerDef {
    pub fn slot_count(&self) -> usize {
        if self.slots.is_empty() {
            usize::from(self.size)
        } else {
            self.slots.len()
        }
    }

    /// The place of a named slot.
    pub fn slot_named(&self, name: &str) -> Option<usize> {
        self.slots.iter().position(|s| s == name)
    }

    /// Whether what is in slot `index` is drawn on the character.
    pub fn slot_shown(&self, index: usize) -> bool {
        self.slots
            .get(index)
            .is_some_and(|name| self.shown.contains(name))
    }
}

/// Every definition, by full key (`item.scrap_steel`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defs {
    pub items: BTreeMap<String, ItemDef>,
    pub npcs: BTreeMap<String, NpcDef>,
    pub objects: BTreeMap<String, ObjectDef>,
    pub vars: BTreeMap<String, VarDef>,
    pub varbits: BTreeMap<String, VarbitDef>,
    pub shops: BTreeMap<String, ShopDef>,
    pub recipes: BTreeMap<String, RecipeDef>,
    pub quests: BTreeMap<String, QuestDef>,
    pub abilities: BTreeMap<String, AbilityDef>,
    pub stats: BTreeMap<String, StatDef>,
    pub containers: BTreeMap<String, ContainerDef>,
}

impl Defs {
    /// The object that is the mirror image of `key`: the one it is `mirror_of`, or the one that is so of it.
    pub fn mirror_image(&self, key: &str) -> Option<&str> {
        if let Some(base) = &self.objects.get(key)?.mirror_of {
            return Some(base);
        }
        self.objects
            .iter()
            .find(|(_, def)| def.mirror_of.as_deref() == Some(key))
            .map(|(other, _)| other.as_str())
    }

    /// Whether `key` is drawn as the mirror image of its model.
    pub fn is_flipped(&self, key: &str) -> bool {
        let Some(def) = self.objects.get(key) else {
            return false;
        };
        def.mirror_of
            .as_ref()
            .and_then(|base| self.objects.get(base))
            .is_some_and(|base| base.model == def.model)
    }

    /// What levels open, as `(stat key, level, name)` in plain words, lowest levels first.
    pub fn unlocks(&self) -> Vec<(String, u8, String)> {
        let name = |key: &str| Some(self.items.get(key)?.name.to_lowercase());
        let mut found: Vec<(String, u8, String)> = self
            .gathers()
            .filter_map(|(_, g, _)| {
                // What is caught is raw only once it is out of the water.
                let name = name(&g.item)?;
                Some((
                    g.stat.clone(),
                    g.level,
                    name.trim_start_matches("raw ").to_string(),
                ))
            })
            .collect();
        let made = self.makes();
        found.extend(made.filter_map(|(_, r)| Some((r.stat.clone(), r.level, name(&r.output)?))));
        let abilities = self.abilities.values();
        found.extend(abilities.filter_map(|a| Some((a.stat.clone()?, a.level, a.name.clone()))));
        found.sort_by(|a, b| (a.1, &a.2).cmp(&(b.1, &b.2)));
        found.dedup();
        found
    }

    /// The keys of one kind, in order.
    pub fn keys(&self, kind: Kind) -> Box<dyn Iterator<Item = &String> + '_> {
        match kind {
            Kind::Item => Box::new(self.items.keys()),
            Kind::Npc => Box::new(self.npcs.keys()),
            Kind::Object => Box::new(self.objects.keys()),
            Kind::Var => Box::new(self.vars.keys()),
            Kind::Varbit => Box::new(self.varbits.keys()),
            Kind::Shop => Box::new(self.shops.keys()),
            Kind::Recipe => Box::new(self.recipes.keys()),
            Kind::Quest => Box::new(self.quests.keys()),
            Kind::Ability => Box::new(self.abilities.keys()),
            Kind::Stat => Box::new(self.stats.keys()),
            Kind::Container => Box::new(self.containers.keys()),
        }
    }

    /// A text of a stat's `data` table (`gather`, `make`), for the loader's checks.
    pub fn stat_text(&self, stat: &str, field: &str) -> Option<&str> {
        match self.stats.get(stat)?.data.get(field)? {
            DataValue::Text(text) => Some(text.as_str()),
            _ => None,
        }
    }

    /// The name and free data of an item, NPC, object or stat, for scripts' `def`; `None` for any other key.
    pub fn describe(&self, key: &str) -> Option<(Option<&str>, &Data)> {
        match Kind::from_prefix(key.split_once('.')?.0)? {
            Kind::Item => self
                .items
                .get(key)
                .map(|d| (Some(d.name.as_str()), &d.data)),
            Kind::Npc => self.npcs.get(key).map(|d| (Some(d.name.as_str()), &d.data)),
            Kind::Object => self.objects.get(key).map(|d| (d.name.as_deref(), &d.data)),
            Kind::Recipe => self.recipes.get(key).map(|d| (None, &d.data)),
            Kind::Stat => self
                .stats
                .get(key)
                .map(|d| (Some(d.name.as_str()), &d.data)),
            _ => None,
        }
    }

    pub fn contains(&self, key: &str) -> bool {
        Kind::ALL
            .into_iter()
            .any(|kind| self.keys(kind).any(|k| k == key))
    }
}
