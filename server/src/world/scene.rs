//! What stands on the map and can be acted on: NPCs and the objects that have options. Built once at startup from
//! the content and the exported maps; the world never reads files.

use shared::containers::Layout;
use shared::content::AbilityDef;
use shared::content::{Content, FightDef, GatherDef, GearDef, NpcDef, RecipeDef, VarValue};
use shared::coords::TileCoord;
use shared::map::WorldMap;
use shared::reach::Footprint;
use shared::shop::CURRENCY_KEY;
use shared::stats::{StatId, StatTable};
use std::collections::{BTreeMap, BTreeSet};

/// The content variable that holds a player's combat style.
const COMBAT_STYLE_KEY: &str = "var.combat_style";
/// The content variable that counts a character's minutes in the world.
const PLAYTIME_KEY: &str = "var.playtime";

/// The vars the engine counts a character's life in, where the content declares them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub gathered: Option<u32>,
    pub made: Option<u32>,
    pub felled: Option<u32>,
    pub knocked_out: Option<u32>,
}

/// How an NPC gets about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Movement {
    #[default]
    Still,
    /// At random, up to this many tiles from home.
    Wander(u8),
    /// To each stop in turn, round and round.
    Route(Vec<TileCoord>),
    /// Never walks; a script may move it between home and these.
    Places(Vec<TileCoord>),
}

/// What can be gathered from a thing; items are content ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gather {
    pub stat: StatId,
    pub level: u8,
    pub xp: u32,
    pub item: u32,
    pub tool: Option<u32>,
    /// Percent chance a turn, at `level` and well above it.
    pub chance: [u8; 2],
}

/// What is left when something burns, and how often; items are content ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Burn {
    pub item: u32,
    /// Percent chance at the recipe's level.
    pub chance: u8,
    /// The level from which nothing burns.
    pub stops: u8,
}

impl Burn {
    /// The percent chance at `level` of a recipe needing `needed`.
    pub fn chance_at(&self, level: u8, needed: u8) -> u32 {
        shared::skills::burn_chance(self.chance, self.stops, level, needed)
    }
}

/// Something made at a station; items and the station are content ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub stat: StatId,
    pub level: u8,
    pub xp: u32,
    pub station: u32,
    /// `(item, how many)`.
    pub inputs: Vec<(u32, u32)>,
    pub output: u32,
    /// How many one turn gives.
    pub count: u32,
    pub burns: Option<Burn>,
}

/// One line of a drop table; the item is a content id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drop {
    pub item: u32,
    pub count: [u32; 2],
    pub weight: u32,
}

/// How a creature fights and what it leaves behind, with items as content ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fight {
    pub health: u32,
    pub attack: u8,
    pub strength: u8,
    pub defence: u8,
    pub accuracy: u32,
    pub damage: u32,
    pub armour: u32,
    /// Beats between swings.
    pub speed: u8,
    /// Tiles from home it chases before giving up.
    pub leash: u8,
    /// Beats from dying to standing at home again.
    pub respawn: u32,
    /// Tiles it watches for someone to go for; 0 only fights back.
    pub sight: u8,
    /// Its combat level: players far above it are left alone.
    pub level: u32,
    /// It watches for creatures that start fights, not for players.
    pub guard: bool,
    pub always: Vec<Drop>,
    pub main: Vec<Drop>,
    /// Weight of the main table's "nothing".
    pub nothing: u32,
}

/// How an NPC gets about, what it has to say when spoken to, and what it sells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NpcLife {
    pub movement: Movement,
    pub says: Vec<String>,
    /// Content id of the shop it keeps.
    pub shop: Option<u32>,
    pub gather: Option<Gather>,
    pub fight: Option<Fight>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneNpc {
    /// Content id of the definition.
    pub npc: u32,
    pub name: String,
    /// South-west tile.
    pub pos: TileCoord,
    pub size: u8,
    pub options: Vec<String>,
    pub life: NpcLife,
}

impl SceneNpc {
    pub fn footprint(&self) -> Footprint {
        let size = i32::from(self.size);
        Footprint {
            x: self.pos.x,
            y: self.pos.y,
            width: size,
            length: size,
            plane: self.pos.plane,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneObject {
    pub footprint: Footprint,
    /// Quarter turns counter-clockwise, as placed.
    pub rot: u8,
    /// It does not block, so it can be used while standing on it.
    pub standable: bool,
    pub options: Vec<String>,
    pub gather: Option<Gather>,
}

/// Objects are found by content id, anchor x and y, and level.
pub type ObjectKey = (u32, i32, i32, i16);

/// What the world needs to know of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemInfo {
    /// The key without `item.`, as `::item` takes it.
    pub name: String,
    pub stackable: bool,
    pub weight_g: u32,
    /// Where it is worn, if it can be.
    /// The place in the worn container.
    pub wear: Option<usize>,
    /// In Scrip; what shop prices come from.
    pub value: u32,
    pub tradeable: bool,
    /// What it adds to a fight while worn.
    pub gear: Option<GearDef>,
    /// Health restored by eating it.
    pub heal: u32,
    pub implant: Option<Implant>,
    /// Implant charge restored by using it up.
    pub charge: u8,
}

/// What a fitted implant is to the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Implant {
    /// The place in the implant container.
    pub slot: usize,
    pub load: u8,
    /// Percent added to the chance to hit.
    pub accuracy: u32,
    /// By content id.
    pub ability: Option<u32>,
}

/// What the world needs to know of a script variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VarInfo {
    /// The key without `var.`, as `::var` takes it.
    pub name: String,
    pub default: i32,
    /// Sent to the client.
    pub sync: bool,
}

/// An item that lies somewhere and comes back after being picked up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemSpawn {
    pub item: u32,
    pub pos: TileCoord,
}

/// Something a level of a skill lets a character do, for the level-up message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlock {
    pub stat: StatId,
    pub level: u8,
    /// What it gets you, in plain words.
    pub name: String,
}

/// Where the Line tram stops: a departures board and the rail tile nearest to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineStop {
    /// Content id of the board object (its key's id).
    pub object: u32,
    pub board: (i32, i32, i16),
    pub rail: (i32, i32, i16),
    /// Index into `Scene::stop_names`.
    pub name: usize,
}

/// The shots of the ride in, from the anchors that mark them. The arrival leaves out any whose track is not there.
fn arrival_shots() -> Vec<(TileCoord, TileCoord)> {
    ["intro1", "intro2"]
        .into_iter()
        .filter_map(|name| {
            let from = shared::anchors::find(name)?.tile();
            let to = shared::anchors::find(&format!("{name}end"))?.tile();
            Some((from, to))
        })
        .collect()
}

/// How far from its board the tram's rail tile may be.
pub const STOP_REACH: i32 = 7;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    /// Tiles of track the Line trams run on, as `(x, y, level)`: `rail` objects that do not block walking.
    pub rails: BTreeSet<(i32, i32, i16)>,
    /// The Line's stops, by board.
    pub stops: Vec<LineStop>,
    /// Stretches of track, from and to, that a new character's ride in shows before it comes into town.
    pub arrival_shots: Vec<(TileCoord, TileCoord)>,
    pub stop_names: Vec<String>,
    pub npcs: Vec<SceneNpc>,
    pub objects: BTreeMap<ObjectKey, SceneObject>,
    /// Tiles of objects that can be reached across (`ObjectDef::reach_over`).
    pub counters: BTreeSet<(i32, i32)>,
    /// By content id.
    pub items: BTreeMap<u32, ItemInfo>,
    pub spawns: Vec<ItemSpawn>,
    /// Each shop's own lines as `(item, count)`, by content id.
    pub shops: BTreeMap<u32, Vec<(u32, u32)>>,
    /// The shops that are buy-back counters, and how many times the usual price each asks.
    pub buy_backs: BTreeMap<u32, u32>,
    /// The item that shops take and pay.
    pub currency: u32,
    /// By content id.
    pub vars: BTreeMap<u32, VarInfo>,
    /// The variable holding which combat style a player chose, if the content has it.
    pub combat_style: Option<u32>,
    /// The variable counting minutes played, if the content has it.
    pub playtime: Option<u32>,
    pub record: Record,
    /// Lowest levels first.
    pub unlocks: Vec<Unlock>,
    /// By content id.
    pub recipes: BTreeMap<u32, Recipe>,
    /// By content id.
    pub abilities: BTreeMap<u32, AbilityDef>,
    /// Every NPC that can stand on land, by key without `npc.`, for `::spawn`.
    pub bestiary: BTreeMap<String, SceneNpc>,
    /// What levels.
    pub stats: StatTable,
    /// How big the containers are and what their slots are called.
    pub layout: Layout,
}

impl Scene {
    /// `map` must have been loaded against `content`, so every key in it is known and has an id.
    pub fn new(content: &Content, map: &WorldMap) -> Scene {
        let stats = &StatTable::new(&content.defs).unwrap_or_default();
        let layout = Layout::new(&content.defs).unwrap_or_default();
        let npcs = map
            .npcs
            .iter()
            .filter_map(|spawn| {
                let def = content.defs.npcs.get(&spawn.key)?;
                let stops = spawn.route.iter();
                let stops = stops
                    .map(|&(x, y)| TileCoord::new(x, y, spawn.plane))
                    .collect();
                let movement = if def.in_water && !spawn.route.is_empty() {
                    Movement::Places(stops)
                } else if !spawn.route.is_empty() {
                    Movement::Route(stops)
                } else if spawn.wander > 0 {
                    Movement::Wander(spawn.wander)
                } else {
                    Movement::Still
                };
                let pos = TileCoord::new(spawn.x, spawn.y, spawn.plane);
                scene_npc(content, stats, &spawn.key, def, pos, movement)
            })
            .collect();
        let objects = map
            .objects
            .iter()
            .filter_map(|placed| {
                let def = content.defs.objects.get(&placed.key)?;
                if def.options.is_empty() {
                    return None;
                }
                let id = content.ids.id(&placed.key)?;
                let object = SceneObject {
                    footprint: Footprint::of_object(
                        def,
                        placed.x,
                        placed.y,
                        placed.rot,
                        placed.plane,
                    ),
                    rot: placed.rot,
                    standable: !def.blocks_walk,
                    options: def.options.clone(),
                    gather: gather(content, stats, def.gather.as_ref()),
                };
                Some(((id, placed.x, placed.y, placed.plane), object))
            })
            .collect();
        let rails: BTreeSet<(i32, i32, i16)> = map
            .objects
            .iter()
            .filter(|placed| {
                let def = content.defs.objects.get(&placed.key);
                def.is_some_and(|d| d.category == "rail" && !d.blocks_walk)
            })
            .flat_map(|placed| {
                let def = &content.defs.objects[&placed.key];
                let f = Footprint::of_object(def, placed.x, placed.y, placed.rot, placed.plane);
                (f.x..f.x + f.width)
                    .flat_map(move |x| (f.y..f.y + f.length).map(move |y| (x, y, placed.plane)))
            })
            .collect();
        let counters = map
            .objects
            .iter()
            .filter_map(|placed| {
                let def = content.defs.objects.get(&placed.key)?;
                def.reach_over.then(|| {
                    Footprint::of_object(def, placed.x, placed.y, placed.rot, placed.plane)
                })
            })
            .flat_map(|f| {
                (f.x..f.x + f.width).flat_map(move |x| (f.y..f.y + f.length).map(move |y| (x, y)))
            })
            .collect();
        let items = content
            .defs
            .items
            .iter()
            .filter_map(|(key, def)| {
                let info = ItemInfo {
                    name: key.trim_start_matches("item.").to_string(),
                    stackable: def.stackable,
                    weight_g: def.weight_g,
                    wear: def.wear.as_ref().and_then(|w| layout.gear_slot(&w.slot)),
                    value: def.value,
                    tradeable: def.tradeable,
                    gear: def.gear,
                    heal: def.heal,
                    implant: def.implant.as_ref().and_then(|i| {
                        Some(Implant {
                            slot: layout.implant_slot(&i.slot)?,
                            load: i.load,
                            accuracy: i.accuracy,
                            ability: i.ability.as_ref().and_then(|key| content.ids.id(key)),
                        })
                    }),
                    charge: def.charge,
                };
                Some((content.ids.id(key)?, info))
            })
            .collect();
        let spawns = map
            .items
            .iter()
            .filter_map(|spawn| {
                Some(ItemSpawn {
                    item: content.ids.id(&spawn.key)?,
                    pos: TileCoord::new(spawn.x, spawn.y, spawn.plane),
                })
            })
            .collect();
        let shops = content
            .defs
            .shops
            .iter()
            .filter_map(|(key, def)| {
                let stock = def.stock.iter();
                let lines = stock.filter_map(|l| Some((content.ids.id(&l.item)?, l.count)));
                Some((content.ids.id(key)?, lines.collect()))
            })
            .collect();
        let vars = content
            .defs
            .vars
            .iter()
            .filter_map(|(key, def)| {
                let info = VarInfo {
                    name: key.trim_start_matches("var.").to_string(),
                    default: match def.default {
                        VarValue::Int(n) => n,
                        VarValue::Bool(b) => i32::from(b),
                    },
                    sync: def.sync,
                };
                Some((content.ids.id(key)?, info))
            })
            .collect();
        let recipes: BTreeMap<u32, Recipe> = content
            .defs
            .recipes
            .iter()
            .filter_map(|(key, def)| Some((content.ids.id(key)?, recipe(content, stats, def)?)))
            .collect();
        let abilities: BTreeMap<u32, AbilityDef> = content
            .defs
            .abilities
            .iter()
            .filter_map(|(key, def)| Some((content.ids.id(key)?, def.clone())))
            .collect();
        let unlocks = content
            .defs
            .unlocks()
            .into_iter()
            .filter_map(|(stat, level, name)| {
                Some(Unlock {
                    stat: stats.id(&stat)?,
                    level,
                    name,
                })
            })
            .collect();
        let mut stop_names = Vec::new();
        let stops = map
            .objects
            .iter()
            .filter_map(|placed| {
                let def = content.defs.objects.get(&placed.key)?;
                let name = def.stop.clone()?;
                let board = (placed.x, placed.y, placed.plane);
                let rail = rails
                    .iter()
                    .filter(|r| r.2 == board.2)
                    .map(|&r| {
                        (
                            i64::from(r.0 - board.0).pow(2) + i64::from(r.1 - board.1).pow(2),
                            r,
                        )
                    })
                    .filter(|&(_, r)| {
                        (r.0 - board.0).abs() <= STOP_REACH && (r.1 - board.1).abs() <= STOP_REACH
                    })
                    .min()?
                    .1;
                stop_names.push(name);
                Some(LineStop {
                    object: content.ids.id(&placed.key)?,
                    board,
                    rail,
                    name: stop_names.len() - 1,
                })
            })
            .collect();
        Scene {
            rails,
            arrival_shots: arrival_shots(),
            stops,
            stop_names,
            unlocks,
            vars,
            combat_style: content.ids.id(COMBAT_STYLE_KEY),
            playtime: content.ids.id(PLAYTIME_KEY),
            record: Record {
                gathered: content.ids.id("var.record_gathered"),
                made: content.ids.id("var.record_made"),
                felled: content.ids.id("var.record_felled"),
                knocked_out: content.ids.id("var.record_knocked_out"),
            },
            shops,
            buy_backs: content
                .defs
                .shops
                .iter()
                .filter(|(_, def)| def.buy_back > 0)
                .filter_map(|(key, def)| Some((content.ids.id(key)?, def.buy_back)))
                .collect(),
            currency: content.ids.id(CURRENCY_KEY).unwrap_or_default(),
            npcs,
            objects,
            counters,
            items,
            spawns,
            recipes,
            abilities,
            bestiary: bestiary(content, stats),
            stats: stats.clone(),
            layout,
        }
    }
}

fn scene_npc(
    content: &Content,
    stats: &StatTable,
    key: &str,
    def: &NpcDef,
    pos: TileCoord,
    movement: Movement,
) -> Option<SceneNpc> {
    Some(SceneNpc {
        npc: content.ids.id(key)?,
        name: def.name.clone(),
        pos,
        size: def.size,
        options: def.options.clone(),
        life: NpcLife {
            movement,
            says: def.says.clone(),
            shop: def.shop.as_ref().and_then(|key| content.ids.id(key)),
            gather: gather(content, stats, def.gather.as_ref()),
            fight: def
                .fight
                .as_ref()
                .map(|f| fight(content, f, def.combat_level.unwrap_or(0))),
        },
    })
}

/// How far a spawned creature that fights roams from where it was made.
const SPAWNED_ROAM: u8 = 4;

/// Templates for `::spawn`. Their position is filled in when one is made.
fn bestiary(content: &Content, stats: &StatTable) -> BTreeMap<String, SceneNpc> {
    let defs = content.defs.npcs.iter().filter(|(_, def)| !def.in_water);
    defs.filter_map(|(key, def)| {
        let movement = if def.fight.is_some() {
            Movement::Wander(SPAWNED_ROAM)
        } else {
            Movement::Still
        };
        let npc = scene_npc(content, stats, key, def, TileCoord::new(0, 0, 0), movement)?;
        Some((key.strip_prefix("npc.")?.to_string(), npc))
    })
    .collect()
}

fn recipe(content: &Content, stats: &StatTable, def: &RecipeDef) -> Option<Recipe> {
    let id = |key: &String| content.ids.id(key);
    let inputs = def.inputs.iter();
    let burns = def.burns.as_ref().and_then(|b| {
        Some(Burn {
            item: id(&b.item)?,
            chance: b.chance,
            stops: b.stops,
        })
    });
    Some(Recipe {
        stat: stats.id(&def.stat)?,
        level: def.level,
        xp: def.xp,
        station: id(&def.station)?,
        inputs: inputs
            .map(|(key, &n)| Some((id(key)?, n)))
            .collect::<Option<_>>()?,
        output: id(&def.output)?,
        count: def.count,
        burns,
    })
}

fn fight(content: &Content, def: &FightDef, level: u32) -> Fight {
    let lines = |lines: &[shared::content::DropDef]| -> Vec<Drop> {
        lines
            .iter()
            .filter_map(|l| {
                Some(Drop {
                    item: content.ids.id(&l.item)?,
                    count: l.count,
                    weight: l.weight,
                })
            })
            .collect()
    };
    Fight {
        health: def.health,
        attack: def.attack,
        strength: def.strength,
        defence: def.defence,
        accuracy: def.accuracy,
        damage: def.damage,
        armour: def.armour,
        speed: def.speed,
        leash: def.leash,
        respawn: def.respawn,
        sight: def.sight,
        level,
        guard: def.guard,
        always: lines(&def.drops.always),
        main: lines(&def.drops.main),
        nothing: def.drops.nothing,
    }
}

fn gather(content: &Content, stats: &StatTable, def: Option<&GatherDef>) -> Option<Gather> {
    let def = def?;
    Some(Gather {
        stat: stats.id(&def.stat)?,
        level: def.level,
        xp: def.xp,
        item: content.ids.id(&def.item)?,
        tool: def.tool.as_ref().and_then(|key| content.ids.id(key)),
        chance: def.chance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::pathfinding::find_path_to;
    use shared::reach::in_reach;

    /// The shipped map's track runs unbroken between the Line's stops, the junction's to Pleasant Acres'.
    #[test]
    fn the_line_is_one_piece_between_the_stops() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
        let scene = Scene::new(&content, &map);
        let stop = |key: &str| {
            let id = content.ids.id(key).unwrap();
            scene.stops.iter().find(|s| s.object == id).unwrap().rail
        };
        let (west, y, level) = stop("object.station_junction");
        let (east, east_y, _) = stop("object.station_acres");
        assert_eq!(y, east_y, "on one line");
        for at in west..=east {
            assert!(scene.rails.contains(&(at, y, level)), "no track at {at}");
        }
        let (middle, ..) = stop("object.station_cokeworks");
        assert!((west..east).contains(&middle));
    }

    /// Pleasant Acres has a clinic and a bank of its own, and both can be walked up to from its tram stop.
    #[test]
    fn pleasant_acres_has_a_clinic_and_a_bank_within_reach_of_its_stop() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
        let scene = Scene::new(&content, &map);
        let mut clinics: Vec<_> = map
            .npcs
            .iter()
            .filter(|n| content.defs.npcs[&n.key].clinic)
            .map(|n| n.key.as_str())
            .collect();
        clinics.sort_unstable();
        assert_eq!(
            clinics,
            ["npc.acres_nurse", "npc.city_medic", "npc.clinic_medic"]
        );
        let clerk = scene.npcs.iter().find(|n| n.name == "Walt").unwrap();
        assert_eq!(clerk.options, ["Bank", "Talk to"]);
        let acres = content.ids.id("object.station_acres").unwrap();
        let from = scene.stops.iter().find(|s| s.object == acres).unwrap();
        let start = TileCoord::new(from.rail.0, from.rail.1 - 2, from.rail.2);
        for name in ["Walt", "Nurse Pruitt"] {
            let npc = scene.npcs.iter().find(|n| n.name == name).unwrap();
            let target = npc.footprint();
            let goal = TileCoord::new(target.x, target.y, target.plane);
            let found = find_path_to(&map.collision, start, goal, |at| {
                in_reach(&map.collision, at, &target, false)
            });
            assert!(found.reached, "{name} at {:?}", npc.pos);
        }
    }

    /// Each stall on the market square has a keeper who trades, and can be walked up to from the square.
    #[test]
    fn the_market_traders_trade_and_can_be_walked_up_to() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
        let scene = Scene::new(&content, &map);
        for name in ["Parts trader", "Food trader", "Cloth trader", "Tool trader"] {
            let npc = scene.npcs.iter().find(|n| n.name == name).unwrap();
            assert_eq!(npc.options, ["Trade"], "{name}");
            assert!(npc.life.shop.is_some(), "{name}");
            let target = npc.footprint();
            let goal = TileCoord::new(target.x, target.y, target.plane);
            let start = TileCoord::new(156, 21, 0);
            let found = find_path_to(&map.collision, start, goal, |at| {
                in_reach(&map.collision, at, &target, false)
            });
            assert!(found.reached, "{name} at {:?}", npc.pos);
        }
    }

    /// Buying a recipe's inputs off the shelves, making it and selling the result must never pay.
    #[test]
    fn nothing_made_from_shop_stock_sells_for_more_than_the_stock_cost() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        let stocked: BTreeSet<&str> = content
            .defs
            .shops
            .values()
            .flat_map(|shop| shop.stock.iter().map(|line| line.item.as_str()))
            .collect();
        for (key, recipe) in &content.defs.recipes {
            if !recipe.inputs.keys().all(|k| stocked.contains(k.as_str())) {
                continue;
            }
            let value = |k: &str| content.defs.items[k].value;
            let cost: u32 = recipe
                .inputs
                .iter()
                .map(|(k, n)| shared::shop::buy_price(value(k)) * *n)
                .sum();
            let pays = shared::shop::sell_price(value(&recipe.output)) * recipe.count;
            assert!(pays <= cost, "{key}: costs {cost}, sells for {pays}");
        }
    }

    /// The shipped content: the junction's people and heaps, all reachable from the player start.
    #[test]
    fn the_junction_has_its_people_and_heaps_all_reachable() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        let mut map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
        // The junction is its hand-made rectangle, x 0..96; the country round it has its own tests.
        // The canal bends below y 0 round the town, so the rectangle reaches down to it.
        let here = |x: i32, y: i32| (0..96).contains(&x) && (-12..64).contains(&y);
        map.npcs.retain(|n| here(n.x, n.y));
        map.objects.retain(|o| here(o.x, o.y));
        let scene = Scene::new(&content, &map);

        let mut names: Vec<&str> = scene.npcs.iter().map(|n| n.name.as_str()).collect();
        names.sort_unstable();
        let spots = ["Deep water", "Eel run", "Fishing spot"];
        let (water, people): (Vec<&str>, Vec<&str>) =
            names.iter().copied().partition(|n| spots.contains(n));
        assert_eq!(
            people,
            [
                "Bel",
                "Dr. Lask",
                "Feral dog",
                "Feral dog",
                "Fisher",
                "Hauler",
                "Hauler",
                "Mara",
                "Odile",
                "Ostrik",
                "Passenger",
                "Passenger",
                "Porter",
                "Shopper",
                "Townsperson",
                "Watcher",
                "Yard Guard",
                "Yard Guard"
            ]
        );
        assert_eq!(water.len(), 6, "two of each kind");
        for npc in &scene.npcs {
            if spots.contains(&npc.name.as_str()) {
                let places = match &npc.life.movement {
                    Movement::Places(places) => places.len(),
                    _ => 0,
                };
                assert_eq!(
                    places, 2,
                    "{} at {:?} has somewhere to go",
                    npc.name, npc.pos
                );
            }
        }
        let mara = scene.npcs.iter().find(|n| n.name == "Mara").unwrap();
        assert_eq!(
            mara.pos,
            crate::find::tile_of(&map, "npc.dockhand_mara").unwrap()
        );
        assert_eq!(mara.options, ["Talk to"]);
        assert_eq!(mara.npc, content.ids.id("npc.dockhand_mara").unwrap());
        let heap = content.ids.id("object.slag_heap").unwrap();
        assert_eq!(scene.objects.keys().filter(|k| k.0 == heap).count(), 3);
        assert_eq!(scene.objects.len(), 13, "only things with options");

        // Every rung of both making skills, at a station that stands in the world and offers it.
        let mut rungs = BTreeSet::new();
        for recipe in scene.recipes.values() {
            rungs.insert((recipe.stat, recipe.level));
            let option = scene.stats.make_option(recipe.stat).unwrap();
            assert!(
                scene
                    .objects
                    .iter()
                    .any(|(k, o)| k.0 == recipe.station && o.options.iter().any(|o| o == option)),
                "{recipe:?}"
            );
            // Only a fire burns things; not every dish does (tinned, oil, the capstone).
            assert!(recipe.burns.is_none() || recipe.stat == StatId::COOKING);
        }
        // The ladders (docs/design/progression-ladders.md): every level a recipe opens at.
        let fabrication = [
            1, 3, 5, 10, 12, 15, 20, 25, 30, 40, 50, 55, 60, 70, 80, 90, 99,
        ]
        .map(|level| (StatId::FABRICATION, level));
        let cooking = [
            1, 5, 10, 15, 20, 25, 30, 40, 45, 50, 60, 65, 70, 80, 85, 90, 99,
        ]
        .map(|level| (StatId::COOKING, level));
        let made = fabrication.into_iter().chain(cooking);
        assert_eq!(rungs, made.collect());
        let trap = &scene.recipes[&content.ids.id("recipe.eel_trap").unwrap()];
        let item = |key| content.ids.id(key).unwrap();
        let mut inputs = trap.inputs.clone();
        inputs.sort_unstable();
        let mut wanted = [(item("item.scrap_steel"), 1), (item("item.copper_wire"), 2)];
        wanted.sort_unstable();
        assert_eq!(
            (inputs, trap.output),
            (wanted.to_vec(), item("item.eel_trap"))
        );
        let opens = |skill, level| {
            let found = scene.unlocks.iter();
            let found = found.filter(|u| u.stat == skill && u.level == level);
            found.map(|u| u.name.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(opens(StatId::FABRICATION, 5), ["eel trap"]);
        assert_eq!(opens(StatId::COOKING, 15), ["mudcarp"]);

        // Every source of every gathering skill is out there with its tool to be had.
        let placed = scene.objects.values().filter_map(|o| o.gather);
        let swimming = scene.npcs.iter().filter_map(|n| n.life.gather);
        let found: BTreeSet<(StatId, u8)> =
            placed.chain(swimming).map(|g| (g.stat, g.level)).collect();
        let ladder = [StatId::SALVAGING, StatId::FISHING]
            .into_iter()
            .flat_map(|skill| [1, 5, 15].map(|level| (skill, level)));
        assert_eq!(found, ladder.collect());
        for key in ["item.pry_bar", "item.hand_line"] {
            let id = content.ids.id(key).unwrap();
            assert!(scene.spawns.iter().any(|s| s.item == id), "{key}");
        }
        for key in [
            "item.scrap_steel",
            "item.copper_wire",
            "item.raw_canal_fish",
        ] {
            let id = content.ids.id(key).unwrap();
            assert!(
                scene.spawns.iter().all(|s| s.item != id),
                "{key} is gathered now"
            );
        }

        // The bank: a window with the clerk behind it.
        let id = |key| content.ids.id(key).unwrap();
        let bankable = |key| scene.objects.keys().filter(|k| k.0 == id(key)).count();
        assert_eq!(bankable("object.teller_window"), 1);
        let odile = scene.npcs.iter().find(|n| n.name == "Odile").unwrap();
        assert_eq!(odile.options, ["Bank", "Talk to"]);
        let def = &content.defs.npcs["npc.bank_clerk_odile"];
        assert_eq!(
            def.facing,
            shared::content::Facing::East,
            "towards the counter"
        );
        let front = TileCoord::new(odile.pos.x + 2, odile.pos.y, 0);
        assert!(shared::reach::across_counter(
            &map.collision,
            &scene.counters,
            front,
            &odile.footprint()
        ));
        // Bel keeps the stall. Money is not something to find lying about, nor is what Bel sells for much.
        let bel = scene.npcs.iter().find(|n| n.name == "Bel").unwrap();
        assert_eq!(bel.options, ["Trade", "Talk to"]);
        let stall = bel.life.shop.unwrap();
        assert_eq!(scene.shops[&stall].len(), 10);
        assert_eq!(scene.currency, id("item.scrip"));
        for key in [
            "item.scrip",
            "item.hard_hat",
            "item.canvas_pack",
            "item.work_gloves",
            "item.pipe_wrench",
        ] {
            assert!(scene.spawns.iter().all(|s| s.item != id(key)), "{key}");
        }
        assert_eq!(
            scene.items[&id("item.empty_tin")].value,
            2,
            "Bel takes tins"
        );

        // Anyone saved inside the old stall can still walk out.
        let inside = TileCoord::new(20, 28, 0);
        assert!(find_path_to(&map.collision, inside, map.spawn, |at| at == map.spawn).reached);

        assert_eq!(map.spawn, shared::anchors::find("junction").unwrap().tile());
        let reachable = |target: Footprint, standable: bool| {
            let nearest = TileCoord::new(target.x, target.y, target.plane);
            find_path_to(&map.collision, map.spawn, nearest, |at| {
                in_reach(&map.collision, at, &target, standable)
            })
            .reached
        };
        for npc in &scene.npcs {
            assert!(
                reachable(npc.footprint(), false),
                "{} at {:?}",
                npc.name,
                npc.pos
            );
        }
        for (key, object) in &scene.objects {
            assert!(
                reachable(object.footprint, object.standable),
                "object at {key:?}"
            );
        }
    }
}
